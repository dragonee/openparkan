//! The engine's own saved games (docs/17, "The engine's own saves"): a mission's play written to
//! a file and laid over that mission loaded afresh.
//!
//! **Everything a [`Play`] holds is in the file but what is said not to be.** Its types derive
//! serde's `Serialize` and `Deserialize`, so a field added to any of them is saved with no more
//! said, and one whose type cannot be saved does not compile. What is left out says so at the
//! field: `#[serde(with = "crate::save::…")]` names a module here, for the install's own data, which
//! the file must not hold and the fresh play hands over; `#[serde(skip)]` is on what is made again
//! -- the cut areals, what the effects are drawn with -- and on what the frame after a tick takes
//! away, the sounds and the words. Meshes and effects are named ([`parkan_formats::held`]).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::io::{Read, Write};
use std::path::Path;
use std::rc::Rc;

use parkan_formats::held::{self, HasMesh, Held};
use parkan_formats::mesh::Mesh;
use parkan_formats::objects::ResourceRef;
use parkan_formats::{gamedir, mission};
use parkan_sim::ground::Cut;
use parkan_sim::solid::{Solid, SolidFace};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::assembly::LoadedMesh;
use crate::play::Play;
use crate::progress::Sender;

/// Every message the game has shown, with whom it is from: the help screen's history
/// ([`crate::cockpit::help::Help::said`]), which is the cockpit's and not the play's.
pub type Said = Vec<(Sender, String)>;

/// What a save starts with, and the version of everything after it: a change to what a play holds
/// or what that means takes the next one, and no version reads another's. A field put in without
/// it leaves the saves before it refused all the same, their state having no such field; one that
/// comes to mean something else is this number's to tell.
pub const MAGIC: [u8; 8] = *b"OPARKSAV";
pub const VERSION: u32 = 3;
/// What the game's own saves start with (docs/17, "The header").
const GAMES_MAGIC: &[u8] = b"SLOT";
/// The check at the end: a SHA-256 of all before it.
const CHECK: usize = 32;
/// The deflate's level, the fastest: the game stands still while it is saved.
const LEVEL: u8 = 1;

/// What a save says of itself before its state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Head {
    /// The mission's directory, relative to the install, and the game level it is played at.
    pub mission: String,
    pub level: Option<usize>,
    /// What the player named it.
    pub name: String,
    /// When it was made, seconds after 1970 began.
    pub made: u64,
    /// The program that made it.
    pub program: String,
    /// What the state was made over ([`install`]).
    install: [u8; 32],
}

/// Why a file is not loaded, as the player is told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// No file, or none that can be read.
    Unread(String),
    /// Some other file, or a save of the game's own.
    NotASave,
    Games,
    /// Of another version of the format.
    Version(u32),
    /// Cut short, or not as it was written.
    Damaged,
    /// Made over a mission or an `objects.rlb` this install has not.
    Install,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refused::Unread(why) => write!(f, "The saved game cannot be read: {why}."),
            Refused::NotASave => f.write_str("The file is not a saved game."),
            Refused::Games => f.write_str("The original game's saves cannot be loaded."),
            Refused::Version(_) => f.write_str("The saved game is from another version of openparkan."),
            Refused::Damaged => f.write_str("The saved game is damaged."),
            Refused::Install => f.write_str("The saved game was made with other game files."),
        }
    }
}

impl std::error::Error for Refused {}

/// A save read and found whole, its state not looked at yet.
pub struct Save {
    pub head: Head,
    state: Vec<u8>,
}

/// What the state names: the meshes by archive and member, the effects by name, and the designs
/// put together in play, which no file of the install's is.
#[derive(Serialize, Deserialize)]
struct Named {
    meshes: Vec<(String, String)>,
    effects: Vec<String>,
    units: BTreeMap<String, Vec<u8>>,
}

/// A placed object as the ground and the movers meet it, and its faces, which are in the world
/// and many: those that come out of its parts as they stand are left out and made again.
#[derive(Serialize, Deserialize)]
struct Standing {
    /// Without its faces where they are made.
    solid: Solid,
    faces: Faces,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Faces {
    Held,
    /// As a placed object's are made, with its materials.
    Placed,
    /// As a machine's are, without.
    Machine,
}

impl Faces {
    fn make(self, play: &Play, t: usize) -> Option<Vec<SolidFace>> {
        let target = play.battle.combat.targets.get(t)?;
        match self {
            Faces::Held => None,
            Faces::Placed => Some(play.building_solid(t).faces),
            Faces::Machine => {
                let (centre, radius) = (target.centre, target.radius);
                Some(Solid::from_parts(&target.parts, centre, radius, false, |_, _| None).faces)
            }
        }
    }
}

/// What of the ground is the state's: the placed objects, and the cuts.
#[derive(Serialize, Deserialize)]
struct Grounds {
    standing: Vec<Standing>,
    cuts: Vec<Cut>,
}

impl Grounds {
    fn of(play: &Play) -> Grounds {
        let standing = play.ground.solids.iter().enumerate().map(|(t, solid)| {
            let faces = [Faces::Placed, Faces::Machine]
                .into_iter()
                .find(|f| f.make(play, t).is_some_and(|made| made == solid.faces))
                .unwrap_or(Faces::Held);
            let held = if faces == Faces::Held { solid.faces.clone() } else { Vec::new() };
            // Every field is named, so that a new one is thought of here.
            let &Solid { centre, radius, ground, present, mass, faces: _, ref nodes } = solid;
            let solid = Solid { centre, radius, ground, present, mass, faces: held, nodes: nodes.clone() };
            Standing { solid, faces }
        });
        Grounds { standing: standing.collect(), cuts: play.ground.cuts().to_vec() }
    }

    fn put(self, play: &mut Play) {
        let mut made = Vec::new();
        for (t, Standing { mut solid, faces }) in self.standing.into_iter().enumerate() {
            if let Some(faces) = faces.make(play, t) {
                solid.faces = faces;
            }
            made.push(solid);
        }
        *play.ground.changes() = made;
        play.ground.set_cuts(self.cuts);
    }
}

/// A digest of what a state's numbers point into: the mission, the objects and the map.
fn install(game: &Path, dir: &str) -> Option<[u8; 32]> {
    let dir = gamedir::resolve(game, dir)?;
    let tma = std::fs::read(gamedir::resolve(&dir, "data.tma")?).ok()?;
    let map = mission::parse(&tma, "data.tma").ok()?.map_path;
    let map = crate::terrain::map_dir(game, &map).ok()?;
    let files = [(game, "objects.rlb"), (&map, "Land.msh"), (&map, "Land.map")];
    let mut all = Sha256::new();
    all.update(&tma);
    for (at, name) in files {
        let data = gamedir::resolve(at, name).and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
        all.update((data.len() as u64).to_le_bytes());
        all.update(&data);
    }
    Some(all.finalize().into())
}

impl HasMesh for LoadedMesh {
    fn mesh(&self) -> &Mesh {
        &self.mesh
    }
}

thread_local! {
    /// The meshes a state names, as [`loaded`] writes and reads them, and the play a load hands
    /// the modules below.
    static LOADED: RefCell<Vec<Rc<LoadedMesh>>> = RefCell::default();
    static FRESH: RefCell<Option<Play>> = RefCell::default();
}

/// `run` with the named meshes and effects at hand, and the fresh play on the way in.
fn at_hand<T>(
    meshes: Vec<Rc<LoadedMesh>>,
    effects: Vec<Rc<parkan_formats::fxid::Effect>>,
    fresh: Option<Play>,
    run: impl FnOnce() -> T,
) -> T {
    struct Gone;
    impl Drop for Gone {
        fn drop(&mut self) {
            LOADED.take();
            FRESH.take();
        }
    }
    let held = Held { meshes: meshes.iter().map(|m| m.clone() as Rc<dyn HasMesh>).collect(), effects };
    LOADED.set(meshes);
    FRESH.set(fresh);
    let _gone = Gone;
    held::with(held, run)
}

/// The state of `play`, whole, and what the game has `said`, as the file holds them.
pub fn state(play: &Play, said: &[(Sender, String)]) -> anyhow::Result<Vec<u8>> {
    let meshes = play.assembly.loaded();
    let effects = play.fx.templates();
    let named = Named {
        meshes: meshes.iter().map(|(key, _)| key.clone()).collect(),
        effects: effects.iter().map(|(name, _)| name.clone()).collect(),
        units: play.assembly.designs(),
    };
    let mut out = Vec::new();
    ciborium::into_writer(&named, &mut out)?;
    let meshes = meshes.into_iter().map(|(_, m)| m).collect();
    let effects = effects.into_iter().map(|(_, e)| e).collect();
    at_hand(meshes, effects, None, || ciborium::into_writer(play, &mut out))?;
    ciborium::into_writer(&Grounds::of(play), &mut out)?;
    ciborium::into_writer(said, &mut out)?;
    Ok(out)
}

/// The play `state` holds, laid over `fresh`, its mission loaded from the install. The state is as
/// it was written, so one that does not read was written by another program than this.
fn lay(mut state: &[u8], mut fresh: Play) -> Result<(Play, Said), Refused> {
    let unread = |e: ciborium::de::Error<std::io::Error>| {
        parkan_formats::fault!("the save's state does not read: {e}");
        Refused::Version(VERSION)
    };
    let named: Named = ciborium::from_reader(&mut state).map_err(unread)?;
    fresh.assembly.hold_designs(named.units);
    let mut meshes = Vec::new();
    for (library, member) in named.meshes {
        let reference = ResourceRef { library, member };
        meshes.push(fresh.assembly.mesh(&reference).ok_or(Refused::Install)?);
    }
    let mut effects = Vec::new();
    for name in &named.effects {
        effects.push(fresh.fx.template(name).ok_or(Refused::Install)?);
    }
    let read = || ciborium::from_reader::<Play, _>(&mut state);
    let mut play = at_hand(meshes, effects, Some(fresh), read).map_err(unread)?;
    ciborium::from_reader::<Grounds, _>(&mut state).map_err(unread)?.put(&mut play);
    play.graph = play.statics.cut();
    // DEPARTURE: docs/17-saves.md#the-engines-own-saves -- every behaviour keeps its tasks as they
    // stood, a build, a construction sphere and an upgrade half done among them, where the game's
    // load clears each task stack and gives the unit's orders again from the start, those three
    // passed over (`Behavior.dll:0x10004f81`-`0x10004fc7`).
    // The game's load builds every clan's SuperAI anew and files what stands with it again, so a
    // clan's list and function 11's counts forget what it lost before the save, its planner keeps
    // only the problems the save's AI state raises again, its base radius is taken afresh and its
    // takt runs at once (docs/15, "After a load the counts start again from what stands").
    if let Some(p) = play.progression.as_mut() {
        p.built_anew();
    }
    Ok((play, ciborium::from_reader(&mut state).map_err(unread)?))
}

impl Save {
    /// The save at `path`, if it is one, of this version, and whole.
    pub fn read(path: &Path) -> Result<Save, Refused> {
        let file = std::fs::read(path).map_err(|e| Refused::Unread(e.to_string()))?;
        let (head, at) = head(&file)?;
        let end = file.len().checked_sub(CHECK).filter(|&end| end >= at).ok_or(Refused::Damaged)?;
        if Sha256::digest(&file[..end])[..] != file[end..] {
            return Err(Refused::Damaged);
        }
        let state = miniz_oxide::inflate::decompress_to_vec(&file[at..end]).map_err(|_| Refused::Damaged)?;
        Ok(Save { head, state })
    }

    /// Whether it was made over what the install at `game` has, its mission above all.
    pub fn check(&self, game: &Path) -> Result<(), Refused> {
        let same = install(game, &self.head.mission) == Some(self.head.install);
        if same { Ok(()) } else { Err(Refused::Install) }
    }

    /// The play it holds as it stood, laid over `fresh`, which is its mission loaded at its level; and
    /// what the game had said.
    pub fn lay_over(&self, fresh: Play) -> Result<(Play, Said), Refused> {
        self.check(&fresh.assembly.game)?;
        lay(&self.state, fresh)
    }

    /// [`Self::lay_over`], to be played on from ([`Play::resumed`]), by the controls the player has
    /// now, whatever they were as it was saved.
    pub fn resume(&self, fresh: Play) -> Result<(Play, Said), Refused> {
        let (own, sensitivity) = (fresh.hero.pilot.clone(), fresh.mouse_sensitivity);
        let (play, said) = self.lay_over(fresh)?;
        let mut play = play.resumed();
        play.hero.pilot.take_controls(&own);
        play.mouse_sensitivity = sensitivity;
        Ok((play, said))
    }
}

/// What the save at `path` says of itself; its state is not looked at.
pub fn peek(path: &Path) -> Result<Head, Refused> {
    let unread = |e: std::io::Error| Refused::Unread(e.to_string());
    let mut start = Vec::new();
    std::fs::File::open(path).map_err(unread)?.take(1 << 16).read_to_end(&mut start).map_err(unread)?;
    head(&start).map(|(head, _)| head)
}

/// A file's head, and where its state starts.
fn head(file: &[u8]) -> Result<(Head, usize), Refused> {
    let word = |at: usize| {
        let bytes = file.get(at..at + 4).ok_or(Refused::Damaged)?;
        Ok(u32::from_le_bytes(bytes.try_into().expect("4 bytes")))
    };
    if file.starts_with(GAMES_MAGIC) {
        return Err(Refused::Games);
    }
    if !file.starts_with(&MAGIC) {
        return Err(if MAGIC.starts_with(file) { Refused::Damaged } else { Refused::NotASave });
    }
    let version = word(8)?;
    if version != VERSION {
        return Err(Refused::Version(version));
    }
    let end = 16usize.saturating_add(word(12)? as usize);
    let head = file.get(16..end).ok_or(Refused::Damaged)?;
    Ok((ciborium::from_reader(head).map_err(|_| Refused::Damaged)?, end))
}

/// Write `play`, of the mission in `dir`, and what the game has `said` in it to `path` under `name`.
/// The file that was there stands until the new one is whole beside it and on the disk, and is then
/// replaced by it at once.
pub fn write(
    path: &Path,
    play: &Play,
    said: &[(Sender, String)],
    dir: &str,
    name: &str,
) -> anyhow::Result<()> {
    use anyhow::Context;
    let made = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let head = Head {
        mission: dir.to_owned(),
        level: play.level,
        name: name.to_owned(),
        made,
        program: format!("openparkan {}", env!("CARGO_PKG_VERSION")),
        install: install(&play.assembly.game, dir).context("the mission's files are gone")?,
    };
    let mut packed = Vec::new();
    ciborium::into_writer(&head, &mut packed)?;
    let mut file = Vec::new();
    file.extend(MAGIC);
    file.extend(VERSION.to_le_bytes());
    file.extend(u32::try_from(packed.len())?.to_le_bytes());
    file.extend(packed);
    file.extend(miniz_oxide::deflate::compress_to_vec(&state(play, said)?, LEVEL));
    let check = Sha256::digest(&file);
    file.extend(check);
    replace(path, &file).with_context(|| format!("cannot write {}", path.display()))
}

fn replace(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let beside = path.with_extension("new");
    let written = std::fs::File::create(&beside).and_then(|mut file| {
        file.write_all(bytes)?;
        file.sync_all()
    });
    written.and_then(|()| std::fs::rename(&beside, path)).inspect_err(|_| {
        let _ = std::fs::remove_file(&beside);
    })
}

/// A field the file leaves out: written as nothing, and read back as what the fresh play has.
macro_rules! from_fresh {
    ($(#[$doc:meta])* $name:ident: $type:ty = $of:expr) => {
        $(#[$doc])*
        pub(crate) mod $name {
            use super::*;
            use serde::de::Error;

            pub fn serialize<S: serde::Serializer>(_: &$type, to: S) -> Result<S::Ok, S::Error> {
                to.serialize_unit()
            }

            pub fn deserialize<'de, D: serde::Deserializer<'de>>(from: D) -> Result<$type, D::Error> {
                <()>::deserialize(from)?;
                let of: fn(&mut Play) -> Option<$type> = $of;
                let found = FRESH.with_borrow_mut(|fresh| fresh.as_mut().and_then(of));
                found.ok_or_else(|| D::Error::custom(concat!("the mission has no ", stringify!($name))))
            }
        }
    };
}

from_fresh! {
    /// The install's archives, with the designs and the meshes the state names.
    assembly: crate::assembly::Assembly = |p| Some(p.assembly.clone())
}
from_fresh! {
    /// The map's ground: its placed objects' faces and its cuts are the state's own part
    /// ([`Standing`]).
    ground: parkan_sim::ground::Ground = |p| Some(p.ground.clone())
}
from_fresh!(areals: Option<parkan_sim::path::Graph> = |p| Some(p.statics.land.clone()));
from_fresh!(scenery: Vec<Vec<glam::Vec2>> = |p| Some(p.statics.scenery.clone()));
from_fresh!(materials: parkan_formats::materials::Library = |p| Some(p.materials.clone()));
from_fresh!(effects: parkan_formats::nres::Archive = |p| Some(p.fx.archive().clone()));
from_fresh!(atmosphere: parkan_formats::sky::Atmosphere = |p| p.weather.as_ref().map(|w| w.atmosphere.clone()));
from_fresh!(messages: crate::resources::Messages = |p| p.progression.as_ref().map(|p| p.messages.clone()));
from_fresh!(sounds: crate::resources::Sounds = |p| p.progression.as_ref().map(|p| p.sounds.clone()));
from_fresh!(strings: BTreeMap<u32, String> = |p| p.progression.as_ref().map(|p| p.strings.clone()));

/// The effects by name: those the state names, loaded over the fresh play's.
pub(crate) mod templates {
    use super::*;
    use parkan_formats::fxid::Effect;
    use std::collections::HashMap;

    type Templates = HashMap<String, Option<Rc<Effect>>>;

    pub fn serialize<S: serde::Serializer>(_: &Templates, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_unit()
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Templates, D::Error> {
        <()>::deserialize(from)?;
        let loaded = FRESH.with_borrow(|fresh| fresh.as_ref().map(|p| p.fx.templates()));
        Ok(loaded.unwrap_or_default().into_iter().map(|(name, effect)| (name, Some(effect))).collect())
    }
}

/// A construction sphere's phases, by their place among the three lists there are.
pub(crate) mod phases {
    use super::*;
    use crate::construction::{NEW_BUILDING, Phase, UPGRADED, UPGRADING};
    use serde::de::Error as _;
    use serde::ser::Error as _;

    const ALL: [&[Phase]; 3] = [&NEW_BUILDING, &UPGRADING, &UPGRADED];

    pub fn serialize<S: serde::Serializer>(phases: &&'static [Phase], to: S) -> Result<S::Ok, S::Error> {
        let at = ALL.iter().position(|p| p == phases).ok_or_else(|| S::Error::custom("phases of no list"))?;
        (at as u8).serialize(to)
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(from: D) -> Result<&'static [Phase], D::Error> {
        let at = usize::from(u8::deserialize(from)?);
        ALL.get(at).copied().ok_or_else(|| D::Error::custom(format!("no phases {at}")))
    }
}

/// An `Rc<LoadedMesh>` as its number among the meshes the state names.
pub(crate) mod loaded {
    use super::*;
    use serde::de::Error as _;
    use serde::ser::Error as _;

    pub fn serialize<S: serde::Serializer>(mesh: &Rc<LoadedMesh>, to: S) -> Result<S::Ok, S::Error> {
        let at = LOADED.with_borrow(|all| all.iter().position(|m| Rc::ptr_eq(m, mesh)));
        let at = at.ok_or_else(|| S::Error::custom("a mesh no assembly loaded"))?;
        (at as u32).serialize(to)
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Rc<LoadedMesh>, D::Error> {
        let at = u32::deserialize(from)? as usize;
        LOADED
            .with_borrow(|all| all.get(at).cloned())
            .ok_or_else(|| D::Error::custom(format!("no mesh {at}")))
    }
}

/// Each target's parts' meshes, so named.
pub(crate) mod loaded_parts {
    use super::*;

    #[derive(Serialize, Deserialize)]
    #[serde(transparent)]
    struct One(#[serde(with = "loaded")] Rc<LoadedMesh>);

    pub fn serialize<S: serde::Serializer>(all: &[Vec<Rc<LoadedMesh>>], to: S) -> Result<S::Ok, S::Error> {
        let all: Vec<Vec<One>> = all.iter().map(|t| t.iter().cloned().map(One).collect()).collect();
        all.serialize(to)
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(
        from: D,
    ) -> Result<Vec<Vec<Rc<LoadedMesh>>>, D::Error> {
        let all = Vec::<Vec<One>>::deserialize(from)?;
        Ok(all.into_iter().map(|t| t.into_iter().map(|One(m)| m).collect()).collect())
    }
}
