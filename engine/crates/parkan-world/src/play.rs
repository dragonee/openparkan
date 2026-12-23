//! A mission played: the hero, the ground it walks on, the battle around it, the
//! effects it plays, the player's target and the mission's progression.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::rc::Rc;

use anyhow::{Context, Result};
use glam::{Mat4, Vec2, Vec3};
use parkan_formats::control::{
    ACT_EFFECT_NODE, ACT_EFFECT_OFF, ACT_EFFECT_ON, ACT_EFFECT_POINTS, ACT_EFFECT_TIME_POINT,
    ACT_RESTART_EFFECT, ACT_START_EFFECT, COND_BED, CONDITIONS, ENTRY_CRITICAL, ENTRY_LOAD, ENTRY_RECOVERED,
    ENTRY_SURFACES, SURFACES, TRIPLE_TOP_SPEED, TRIPLE_TURN, run_group,
};
use parkan_formats::controls::{
    CMD_ENTER_STATE, CMD_JAMES_AIM_TARGET, CMD_JAMES_OUTER_CAMERA, CMD_JAMES_SELECT_ENEMY,
    CMD_JAMES_SELECT_FRIEND, CMD_JAMES_SELECT_TARGET, CMD_JAMES_WINGMAN_MENU, CMD_JAMES_ZOOM_MODE,
};
use parkan_formats::exp::Explosion;
use parkan_formats::landmesh::FLAGS_LIQUID_BED_BIT;
use parkan_formats::materials::Library;
use parkan_formats::mesh::{NO_SLOT, SLOTS_PER_VARIANT};
use parkan_formats::mission::{
    self, Clan, KIND_BUILDING, KIND_ROCK, KIND_UNIT, KIND_VEGETATION, Mission, Value,
};
use parkan_formats::pose::{IDENTITY, Pose};
use parkan_formats::{arealmap, gamedir, landmesh};
use parkan_sim::behaviour::{
    Condition, Refit, SCORE_RAMP, SERVICE_GUNS, SERVICE_MAGAZINE, Search, Seen, Senses, Takt, Task, Usable,
    Worth, distance_score, fire_bar, fire_line, fire_wait_ms,
};
use parkan_sim::combat::{Event, Part, Round, RoundEnd, Target};
use parkan_sim::damage::{FLIGHT_MS, KNOCK_OFF_SPINS, KNOCK_OFF_TOP_SPEED, KNOCK_OFF_TOP_SPIN};
use parkan_sim::damage::{Life, touching};
use parkan_sim::effects::{Cue, Frame, Sprite};
use parkan_sim::ground::Ground;
use parkan_sim::guns::{Gun, SINGLE_FIGHT};
use parkan_sim::hit::ROUND_SKIPS_FACE;
use parkan_sim::machine::Walker;
use parkan_sim::motion::GRAVITY;
use parkan_sim::orders::{self, ACKNOWLEDGEMENTS, Digit, Picked, Selector, VoicePick};
use parkan_sim::path::Graph;
use parkan_sim::progression::Notice;
use parkan_sim::shield::Shield;
use parkan_sim::solid::{self, NO_CONTACT, Solid};
use parkan_sim::targeting::{Contact, TargetList};
use parkan_sim::weather::{BOLT_HEIGHT, BOLT_WIDTH, Fall};
use serde::{Deserialize, Serialize};

use crate::assembly::Assembly;
use crate::battle::{Battle, EffectCommand};
use crate::building_fx::BuildingEffects;
use crate::buildings::{Building, Child, Fired, Standing};
use crate::console::{self, Command};
use crate::dummy::Dummy;
use crate::factory::{Factory, Project, VOICE_UNIT_READY};
use crate::fx::{Fx, Owner};
use crate::hero::{Hero, Reach};
use crate::models::Objects;
use crate::progress::{
    Progression, STRING_VACANT_VEHICLE, Say, TARGET_SELECTED, VOICE_ENEMY_DETECTED, VOICE_UNIT_DETECTED,
};
use crate::robot::{Heft, Robot};
use crate::shell::loading::Step;
use crate::textures::TextureStore;
use crate::{settings, terrain};

/// `Type` words the target list leaves out: a hero of the player's clan, a bridge and a
/// ruin (`iron3d.dll:0x10091c80`).
pub const ROBOT_HERO: u32 = 0x0102_0000;
pub const BUILDING_BRIDGE: u32 = 0x8000_1000;
pub const BUILDING_RUINE: u32 = 0x8000_2000;
/// Enter takes a unit whose `Type` has no bit outside these (`iron3d.dll:0x10071fad`)
/// within 20 across the ground (`0x10071fe7`).
pub const CAPTURABLE_TYPES: u32 = 0x0103_e000;
pub const CAPTURE_REACH: f32 = 20.0;
/// How far over the highest surface under the fallen hero the level's second camera stands
/// (`0x100e5c8c`, docs/40, "View state 4").
pub const FALLEN_ABOVE: f32 = 16.0;
/// The campaign at list position 0, which the campaign screen starts in launch mode 4.
pub const TRAINING_CAMPAIGN: &str = "CAMPAIGN.00";
pub use parkan_formats::mission::{
    CLAN_NATURE, CLAN_NEUTRAL, RELATION_ALLIED, RELATION_HOSTILE, RELATION_NEUTRAL,
};
/// The colours a mark takes (`iron3d.dll:0x10065440`), r, g, b.
pub const MARK_OWN: [u8; 3] = [128, 128, 255];
pub const MARK_NATURE: [u8; 3] = [255, 255, 0];
pub const MARK_NEUTRAL_CLAN: [u8; 3] = [160, 160, 160];
pub const MARK_NEUTRAL: [u8; 3] = [255, 0, 255];
pub const MARK_ALLIED: [u8; 3] = [0, 255, 255];
pub const MARK_HOSTILE: [u8; 3] = [255, 0, 0];
pub const MARK_OTHER: [u8; 3] = [255, 255, 0];
/// A shield's effect instances, and the time mode a flash plays in (`0x10025ca0`).
pub const SHIELD_FLASHES: usize = 3;
pub const SHIELD_FLASH_MODE: u32 = parkan_formats::fxid::TIME_ONCE;
/// The surface a round's explosion plays on where its contact record names no face
/// (`Control.dll:0x1001147e`-`0x1001150b`), so the `.exp`'s slot 11, the `sh` tag's, whose effect
/// throws `NE_Plzm02_W`'s white stars on all 50 that name one (docs/10, "Snow"). A bubble that
/// stops a round leaves it the object, node -2 and the sector (`0x1000d23f`); one still in the air,
/// taken by a blast or out of range, keeps object 0, node -2, which the round is made with and
/// every collision pass puts back (`0x1001f3ae`, `0x1001c0bb`; docs/11, "What an explosion plays").
pub const NO_FACE_SURFACE: u8 = 10;
/// The `.exp` placement that turns an effect along the contact record's vector
/// (`Control.dll:0x10011704`).
const PLACE_CONTACT: i32 = 7;
/// How high a flyer's walk point stands over what lies under it (`Behavior.dll:0x10040f20`, the
/// float at `0x10059974`): a compiled 15, not the profile's `FlyNearLandHeight`, whose one
/// reader nothing calls (docs/24, "A flyer's walk points").
pub const FLIGHT_CLEARANCE: f32 = 15.0;
/// What the ground under a walk point is taken to be over a building, a tree or a stone: its top
/// face and this much more (`Behavior.dll:0x100148a5`, the float at `0x100595bc`).
pub const OVER_OBSTACLE: f32 = 100.0;
/// An animal's walk point stands this much higher again, and up to the spread more at random,
/// drawn for each point (`0x10040f52`-`0x10040f7c`: 30 and `rand()` ÷ 32767 × 50).
pub const ANIMAL_FLIGHT: f32 = 30.0;
pub const ANIMAL_FLIGHT_SPREAD: f32 = 50.0;
/// `Speed_MaximumFactor` as every behaviour holds it: the compiled default of the difficulty
/// block (`Behavior.dll:0x10019b90`), since the one load that would replace it, the profile
/// loader's kind 5 (`0x1000a2f4`), is handed a `diff_*` name by nothing in the install
/// (docs/26, "The difficulty ratio").
pub const SPEED_MAXIMUM_FACTOR: f32 = 1.0;
/// The channel a radar draws on (`Control.dll:0x1003ccc8`, docs/23).
const RADAR_CHANNEL: usize = 2;
/// A plant's `Type`: its pod opens the factory screen for the player (docs/27, "Capture").
pub const BUILDING_PLANT: u32 = 0x8000_0010;
/// A generator's `Type` (docs/27, "Capture").
pub const BUILDING_GENERATOR: u32 = 0x8000_0002;
/// The buildings whose opening selects the unit that took them in their place: the generator,
/// the mine, the storage and the Outpost (`iron3d.dll:0x10062708`).
pub const SELECTS_ITS_TAKER: [u32; 4] = [0x8000_0002, 0x8000_0004, 0x8000_0008, 0x8000_0040];
/// The three bunkers' `Type`s, whose pods open command mode (`iron3d.dll:0x10062779`).
pub const BUILDING_BUNKERS: [u32; 3] = [0x8001_0000, 0x8002_0000, 0x8004_0000];
/// The medium and large towers' `Type`s, whose pods open their manual control, mode 6
/// (`iron3d.dll:0x10062bc0`, docs/27, "Capture").
pub const TOWERS: [u32; 2] = [0x8010_0000, 0x8020_0000];
/// The System line an ownership change shows (`iron3d.dll:0x100a48a0`).
pub const STRING_BUILDING_CAPTURED: u32 = 5039;
/// What the player hears when a building changes hands: taken from a neutral or an ally,
/// taken from an enemy, and lost (`iron3d.dll:0x100a48a0`, docs/27).
pub const VOICE_NBUILD_CAPTURE: &str = "VOICE_NBUILD_CAPTURE";
pub const VOICE_EBUILD_CAPTURE: &str = "VOICE_EBUILD_CAPTURE";
pub const VOICE_BUILD_CAPTURE: &str = "VOICE_BUILD_CAPTURE";
pub const VOICE_SELECTED: &str = "VOICE_SELECTED";

/// A produced unit's object number: past every mission's objects, so no mission object is
/// taken for it.
pub const SPAWNED_OBJECTS: usize = 1 << 20;
/// How long a pressed *Explode!* waits before the unit's takt kills it (`[0x100e64ec]`, 0.6 s).
pub const EXPLODE_DELAY_MS: f64 = 600.0;
/// God mode's multipliers ([`Play::god_mode`]): the hero's speed, its hit points and its
/// rounds' damage.
pub const GOD_SPEED: f32 = 2.5;
pub const GOD_LIFE: f32 = 10.0;
pub const GOD_DAMAGE: f32 = 10.0;

/// `CLASS_ROBOT`: a Type word with this bit is a robot, which holds one of its clan's minds
/// (docs/23, "The bot limit is the clan's mind count").
pub const CLASS_ROBOT: u32 = 0x0100_0000;
/// `CLASS_ANIMAL`: an animal, which takes up no fight unless it migrates (docs/31, "Between
/// orders").
pub const CLASS_ANIMAL: u32 = 0x2000_0000;

/// A view mode on the interface's stack (docs/39-boarding.md, "The game view keeps a stack
/// of modes"): the hero on foot, or a building's screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    /// Mode 0.
    OnFoot,
    /// Mode 1 with the robot that is target `t`: the player drives it (docs/39); mode 2,
    /// telepresence, when the [`Driving`] says so (docs/40).
    Driving(usize),
    /// Mode 3 with the HQ unit that is target `t`: command mode, the camera riding with the
    /// unit (docs/40, "An HQ's command mode: mode 3").
    HqCommand(usize),
    /// Mode 4 with the bunker that is target `t`: command mode, the camera over the base
    /// (docs/40).
    Command(usize),
    /// Mode 5 with the building that is target `t`: its screen, a factory's (docs/36) or a
    /// research centre's, the commander panel turned to page 4 (docs/41).
    Factory(usize),
    /// Mode 6 with the tower or bunker that is target `t`: its manual control, the player at its
    /// guns as at a boarded bot's (docs/27, "What the modes show").
    Manual(usize),
    /// Mode 7: the game menu over the world, which stands still under it (docs/39, "The game
    /// menu").
    GameMenu,
}

impl Mode {
    /// A mode whose screens show the cursor: command mode, a building's screen and the game
    /// menu (docs/40, docs/36, docs/39).
    pub fn shows_cursor(self) -> bool {
        matches!(self, Mode::HqCommand(_) | Mode::Command(_) | Mode::Factory(_) | Mode::GameMenu)
    }

    /// A command view, an HQ's (mode 3) or a bunker's (mode 4): they share their screens,
    /// their panel and their input (`0x1008d51c`, docs/40).
    pub fn commands(self) -> bool {
        matches!(self, Mode::HqCommand(_) | Mode::Command(_))
    }
}

/// The bot the player has boarded, and the pilot its own input table drives it with.
#[derive(Clone, Serialize, Deserialize)]
pub struct Driving {
    pub target: usize,
    pub pilot: parkan_sim::input::Pilot,
    fire_held: bool,
    /// Taken from command mode (mode 2, telepresence): the hero stays where it stood, and
    /// leaving goes back to the command view.
    pub telepresence: bool,
}

/// The live forward top speed, m/s, under which a unit's takt takes away its leave to be
/// ordered (`Behavior.dll:0x100595c0`, docs/24).
pub const LEAVE_SPEED: f32 = 0.5;
/// `ORDER_ROBOT_UPGRADE`, which keeps a unit from being taken over (docs/40).
pub const ORDER_UPGRADE: i32 = 24;
/// A unit the hero boards: size class 4, a `b` chassis (docs/39, "Boarding").
pub const BOARDABLE_SIZE: u8 = 4;
/// Leaving tries eight places about the bot, π/4 apart from +x (`iron3d.dll:0x100633ce`); a
/// flyer must be less than this above the place's ground (`0x1006347c`); the hero is dropped
/// this far above the highest surface there (`0x100634e4`).
pub const LEAVE_PLACES: usize = 8;
/// Where the level's probe for the highest surface at an x, y starts looking down from: above
/// any map's ground.
pub const PROBE_TOP: f32 = 10_000.0;
pub const LEAVE_FLYER_HEIGHT: f32 = 10.0;
pub const LEAVE_DROP: f32 = 8.0;
/// "Risk area! Landing impossible." (`0x10063542`), and its voice.
pub const STRING_RISK_AREA: u32 = 6211;
pub const VOICE_RISK_AREA: &str = "VOICE_RISK_AREA";
pub const VOICE_SELECTED_B: &str = "VOICE_SELECTED_B";
/// The mission message `iron3d.dll` asks for when the player takes over a flyer
/// (`0x100638a7`, docs/34 "Mission 02").
pub const MESSAGE_FLYER_TAKEN: i64 = 100;

/// What a target is beside what a round strikes: its clan, its `Type` word, its logical id, its
/// name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    pub clan: Option<i64>,
    /// The clan it was placed or made in, whose count its name took (`0x10075eb2`). The
    /// record's bind names it once; a capture changes `clan` and not the name: *seen*, a
    /// captured MFW-1 keeps its name (docs/35, "Name and status").
    pub named_clan: Option<i64>,
    pub type_word: u32,
    pub logical_id: i32,
    /// Placed as a unit, a building, or scenery.
    pub kind: u32,
    /// A neutral unit has made itself the hero's target once (`+0x134`).
    pub announced: bool,
    /// What it is and carries, which the HUD shows.
    pub designation: crate::robot::Designation,
    /// Its name, for the wingman panel.
    pub name: String,
    /// Its `.dat`, as placed.
    pub path: String,
    /// Its object is gone from the world ([`Play::deleted`]).
    pub deleted: bool,
}

/// The file a path of the game's names, without its directories.
pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// Where the player looks from: for the right button's pick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub eye: Vec3,
    pub look: Vec3,
    pub view_proj: Mat4,
    /// Shift held, which the wingman selector reads.
    pub shift: bool,
}

/// What the wingman panel shows: each wingman's number, its target index and whether it is
/// chosen; whether the player is picking; and, while ordering, the order menu's rows, each
/// its string and whether it is enabled.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub wingmen: Vec<(usize, usize, bool)>,
    pub picking: bool,
    pub rows: Vec<(u32, bool)>,
}

/// Where a sphere is on screen under `view_proj`, in NDC, when it lies inside the six
/// planes of the view.
pub fn on_screen(view_proj: Mat4, centre: Vec3, radius: f32) -> Option<[f32; 2]> {
    let [r0, r1, r2, r3] = [0, 1, 2, 3].map(|i| view_proj.row(i));
    for plane in [r3 + r0, r3 - r0, r3 + r1, r3 - r1, r2, r3 - r2] {
        let n = plane.truncate();
        let length = n.length();
        if length > 1e-6 && (n.dot(centre) + plane.w) / length < -radius {
            return None;
        }
    }
    let clip = view_proj * centre.extend(1.0);
    (clip.w > 1e-6).then(|| [clip.x / clip.w, clip.y / clip.w])
}

/// A turret load-group effect: its name, the three control points it sits on, its id,
/// and the node whose channel value drives it (action 14).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurretEffect {
    pub name: String,
    pub points: [usize; 3],
    pub id: i32,
    pub driven_by: Option<usize>,
}

/// A chassis load-group effect on a node (action 3): its name, the node, its id.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NodeEffect {
    pub name: String,
    pub node: usize,
    pub id: i32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Play {
    pub hero: Hero,
    #[serde(with = "crate::save::ground")]
    pub ground: Ground,
    /// The map's areals cut for the walker's search, where the map has a `Land.map`.
    #[serde(skip)]
    pub graph: Option<Graph>,
    /// The footprints they are cut about.
    pub statics: crate::areals::Statics,
    pub battle: Battle,
    #[serde(with = "crate::save::assembly")]
    pub assembly: Assembly,
    pub fx: Fx,
    #[serde(with = "crate::save::materials")]
    pub materials: Library,
    pub turret_effects: Vec<TurretEffect>,
    pub chassis_effects: Vec<NodeEffect>,
    /// The control systems the frame's life updates turned, each critical or not: their load
    /// groups' block entries 6 and 7 run (docs/13, "Critical damage: block entries 6 and 7").
    pub critical_turns: Vec<(usize, bool)>,
    /// Mission objects that have died, not yet taken out of the drawing.
    pub killed: Vec<usize>,
    /// Buildings whose node 0 has died, their owner word `0xfffe` (docs/26, "Hit points").
    pub shells: BTreeSet<usize>,
    /// The clan each shell's `iron3d.dll` record still holds, its `+0x24` (docs/27, "What a pod
    /// does with a shell"): the one it had when it died, or the last to take it at its pod since.
    /// The owner word stays `0xfffe` whatever this says; the record's step signs the shell with it
    /// every frame (`0x10033072`), and the pod's callback compares a taker's clan with it
    /// (`0x100610c2`).
    pub shell_clans: BTreeMap<usize, i64>,
    /// Sounds started and not yet played.
    #[serde(skip)]
    pub cues: Vec<Cue>,
    /// Each target's clan, type and logical id.
    pub units: Vec<Unit>,
    /// What the hero is and carries, which its own panel shows.
    pub hero_designation: crate::robot::Designation,
    pub clans: Vec<Clan>,
    /// Each clan's relation word towards each clan, as the loader files them and the clan
    /// brains' takt leaves them: `attitudes` owns them and this is refreshed from it.
    pub relations: Vec<Vec<u32>>,
    /// The attitude behind each of those words, and the takt that re-reads one from the other
    /// (docs/25, "Clan relations").
    pub attitudes: parkan_sim::relations::Relations,
    /// Each shielded target's next effect instance, of three, and where each flash stands off
    /// its bubble's centre, which it follows.
    pub shield_flashes: HashMap<usize, usize>,
    /// The player's clan, and the hero's logical id.
    pub player_clan: i64,
    pub hero_id: i32,
    /// The driven unit's target list (docs/25).
    pub targets: TargetList,
    /// The mission's progression, once loaded (docs/34).
    pub progression: Option<Progression>,
    /// Every unit but the hero that is a robot, with the target it is in the battle.
    pub robots: Vec<(usize, Robot)>,
    /// Every building that carries guns on a turret, as a robot that does not move, with its
    /// target in the battle (docs/31, "Which objects run a behaviour").
    pub emplacements: Vec<(usize, Robot)>,
    /// Every unit with no turret, a target dummy, with its target in the battle.
    pub dummies: Vec<(usize, Dummy)>,
    /// What the target list of each of the player's clan's units, the hero's among them by
    /// [`Combat::hero_index`](parkan_sim::combat::Combat::hero_index), and gunned buildings
    /// last heard: the clan's id list (`+0x54`) is theirs together, emptied and filled again
    /// every pass of the game's loop (docs/35, "Which get a mark").
    pub heard: std::collections::BTreeMap<usize, parkan_sim::targeting::Heard>,
    /// What every other building and unit weighs, by target: a building through the agent its
    /// `FORT` record names, a target dummy as its chassis alone. A radar weighs their mass as
    /// any unit's (docs/25, "Who the rule hides").
    pub weights: BTreeMap<usize, Heft>,
    pub selector: Selector,
    voice_pick: VoicePick,
    /// Whether a captured bot is given Standby ([`Play::enter`]); off, as the game's.
    pub capture_standby: bool,
    /// Whether a building's guns hold their fire on a target below the lowest its turret's
    /// sight looks; off, as the game's.
    pub building_fire_floor: bool,
    /// God mode, a cheat the game does not have ([`Play::god_mode`]).
    pub god: bool,
    /// Knocked-off parts in flight.
    pub flights: Vec<Flight>,
    /// Rounds whose flight is over, where each stopped, and when each goes: a round stays its
    /// controller's `+92` ms, and its effects with it (docs/29, "A beam outlives its round").
    pub spent: Vec<(Round, f64)>,
    /// Each round's target point: who fired it (none for the hero) and the muzzle in that
    /// shooter's node-0 frame, which the round's bolt starts from.
    anchors: HashMap<u64, (Option<usize>, [f64; 3])>,
    /// Dead units and when each is deleted.
    pub deaths: Vec<(usize, f64)>,
    /// What a kill outside the frame's own steps set off, the console's `death`: handled with
    /// the next frame's events.
    pub pending_events: Vec<Event>,
    /// The units whose *Explode!* is pending, each with when it was pressed: the unit
    /// record's `+0x135` and `+0x12c` (docs/41, "Explode!").
    pub exploding: Vec<(usize, f64)>,
    /// The surface each unit last stood on, whose change runs a block entry
    /// (`Control.dll:0x1001ab1b`, `+0x1b0`).
    unit_surfaces: HashMap<usize, usize>,
    /// What the sun's draw last told the units and buildings, day or night, and the targets that
    /// stood when it told them day ([`Self::turn_lamps`]).
    sun_told: Option<bool>,
    daylit: BTreeSet<usize>,
    /// What the game says, not yet shown or played.
    #[serde(skip)]
    pub says: Vec<Say>,
    /// While a briefing plays, every unit but the hero is paused (property `0x20a`, set on the
    /// queue's list of class 4, `iron3d.dll:0x100a1cb8`) and the clan scripts wait; the
    /// buildings' behaviours run on (docs/21-briefing.md, "The world meanwhile").
    pub paused: bool,
    /// Once the hero is lost, the level's second camera the world is drawn from (view
    /// state 4, [`Play::fallen_eye`]).
    pub fallen: Option<crate::robot::Eye>,
    /// A mission of the training campaign, `CAMPAIGN.00`: the launch mode 4 the campaign
    /// screen writes for the campaign at list position 0, the game's `+0xe6` (docs/34, "The
    /// parameter block's modes").
    pub training: bool,
    /// The buildings with doors or a control pod.
    pub buildings: Vec<Building>,
    /// The interface's mode stack, its front last.
    pub modes: Vec<Mode>,
    /// The buildings the player has selected, by target.
    pub selected: Vec<usize>,
    /// The plants, and what each builds.
    pub factories: Vec<Factory>,
    /// Each clan's AI design store, loaded the first time its planner orders a build
    /// (docs/15, "Function 69 sets how sloppy the AI's design pick is").
    pub stores: HashMap<i64, crate::factory::Store>,
    /// The difficulty's level ratio a unit's hit points take (docs/26).
    pub ratio: f32,
    /// The game level the play was loaded at, where it is not `Iron_3D.ini`'s own: 0 easy,
    /// 1 medium, 2 hard. The clans' scripts take their `fDifficulty` from it.
    pub level: Option<usize>,
    /// How many units the play has made.
    pub spawned: usize,
    /// Units made since the drawing last caught up, by target.
    pub added: Vec<usize>,
    /// Targets whose clan changed since the drawing last caught up: each wears another
    /// insignia now ([`Play::insignia`]).
    pub reskinned: Vec<usize>,
    /// Every building's load-group effects, and the value each door-driven one last showed.
    pub building_effects: Vec<BuildingEffects>,
    /// Whether the guns placed with the mission have had their load groups run
    /// ([`Play::follow_gun_effects`]).
    pub gun_effects_made: bool,
    /// The viewport the effects' levels are asked through (docs/11, "An instance's level"):
    /// its width in pixels and its pixels to the radian. The window sets it as it draws; with
    /// none it is 1024 across the game's 1.7 rad.
    pub lens: parkan_sim::effects::Lens,
    /// Who holds which cell of the robots' shadows' page, and the square each was last drawn
    /// with (docs/07, "A robot casts a shadow on the ground under it"). A drawing's, kept out
    /// of a save: a loaded game draws every robot's again at once.
    #[serde(skip)]
    pub shadow_cells: parkan_sim::shadow::Cells,
    /// The bot the player drives, while the hero is aboard it.
    pub driving: Option<Driving>,
    /// Command mode's camera, kept between visits (docs/40).
    pub command: crate::command::Camera,
    /// The outer camera, and the mode it was turned on in: every change of mode from 0, 1 or 2
    /// turns it off (docs/30, "The outer camera").
    pub outer: crate::camera::Outer,
    outer_mode: Mode,
    /// `Iron_3D.ini`'s `MOUSE_SENS` × 0.01, the mouse filter's multiplier while nothing is
    /// zoomed.
    pub mouse_sensitivity: f32,
    /// The commander's selection, lodes and build marks (docs/41).
    pub commander: crate::selection::Commander,
    /// The schemes, sites and construction spheres (docs/32).
    pub construction: crate::construction::Construction,
    /// Ore and power (docs/23).
    pub economy: crate::economy::Economy,
    /// Each clan's research tree, and the research centres' queues (docs/16).
    pub research: crate::research::Research,
    /// The main teleports' places (docs/27, "The main teleport").
    pub places: Vec<crate::places::Places>,
    /// The units the hero's Enter took, which hold no mind (see [`Play::free_minds`]).
    pub mindless: Vec<usize>,
    /// Each clan's mind entries a build's start reserved (`Behavior.dll:0x1002a348`, written
    /// 0), which the clan's next takt frees again (`ai.dll:0x10006580`, see
    /// [`Play::free_minds`]).
    pub reserved: HashMap<i64, usize>,
    /// The mission's rain, snow and lightning, once loaded (docs/10, "The weather").
    pub weather: Option<crate::weather::Weather>,
    /// The walker's search's random source (docs/24, "The global path").
    pub walk_seed: u32,
    /// The random source an animal's flight heights draw from (docs/24, "A flyer's walk
    /// points"), kept apart from the search's so an animal's walk does not move anyone's route.
    pub flight_seed: u32,
    /// Each clan's current pasture, which its migrating animals ask for (docs/31, "Migrate:
    /// an animal's pasture").
    pub grazing: std::cell::RefCell<Grazing>,
    /// The doors each building's portal batches are tied to, as its mesh's load files them
    /// ([`parkan_sim::cells::doorways`]), worked out at its first draw; made again after a load.
    #[serde(skip)]
    pub doorways: std::cell::RefCell<HashMap<usize, std::rc::Rc<Vec<Vec<usize>>>>>,
    /// The lists each building's face query walks ([`parkan_sim::cells::Lists`]), worked out
    /// at the first pair that asks, by the mesh they were worked out from; made again after a
    /// load.
    #[serde(skip)]
    pub cell_lists: CellLists,
    /// What the buildings, their states and the trees stood at when the progression's lists of
    /// buildings to upgrade and lodes claimed were last counted ([`Play::refresh_building_lists`]);
    /// counted again after a load.
    #[serde(skip)]
    pub building_lists: Option<u64>,
}

/// Each clan's current pasture, as the system areal map keeps it for the clan's migrating
/// animals (slot 47, `ArealMap.dll:0x10022230`), and the random source its pick draws on.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Grazing {
    pub clans: Vec<parkan_sim::behaviour::ClanPasture>,
    seed: u32,
}

impl Default for Grazing {
    fn default() -> Self {
        Self { clans: Vec::new(), seed: 0x2545_f491 }
    }
}

/// The ground below the progression as function 18 asks it: the map's box, the areal map's
/// file records, and the landscape's height.
struct PlayLand<'a> {
    ground: &'a Ground,
    graph: Option<&'a Graph>,
}

impl crate::progress::Land for PlayLand<'_> {
    fn extent(&self) -> [f32; 2] {
        let (lo, hi) = self.ground.bounds();
        [hi[0] - lo[0], hi[1] - lo[1]]
    }

    fn walkable(&self, x: f32, y: f32) -> bool {
        self.graph.is_some_and(|g| g.usable(x, y))
    }

    /// The query from z 1000 along z, both ways, for the landscape's class 1 and nothing shut
    /// out: the nearer of its two answers, the water's sheet over a liquid's bed, which is the
    /// landscape's top.
    fn height(&self, x: f32, y: f32) -> f32 {
        self.ground.landscape_top(x, y).unwrap_or(0.0)
    }
}

impl Grazing {
    /// The pasture clan `clan`, whose zones are `zones`, grazes when one of its animals asks at
    /// `now_ms`.
    pub fn ask(
        &mut self,
        clan: usize,
        zones: &[parkan_sim::behaviour::Pasture],
        now_ms: f64,
    ) -> Option<parkan_sim::behaviour::Pasture> {
        if self.clans.len() <= clan {
            self.clans.resize(clan + 1, Default::default());
        }
        let seed = &mut self.seed;
        let random = || {
            *seed ^= *seed << 13;
            *seed ^= *seed >> 17;
            *seed ^= *seed << 5;
            (*seed >> 8) as f32 / (1u32 << 24) as f32
        };
        let i = self.clans[clan].ask(zones.len(), now_ms, random)?;
        zones.get(i).copied()
    }
}

/// A round about to leave a barrel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Launch {
    pub kind: usize,
    pub owner: Option<usize>,
    pub muzzle: Vec3,
    pub direction: Vec3,
    pub velocity: Vec3,
    pub target: Option<usize>,
    /// The node of the target the gun hands the round with it ([`Round::part`]).
    pub part: Option<(usize, usize)>,
}

/// The part the player's target is handed to a turret with (`iron3d.dll:0x10091b0e`): node 0,
/// the first part's root.
pub const PLAYERS_PART: (usize, usize) = (0, 0);

/// What a behaviour sees of an object: its target in the battle (the hero's number after the
/// targets), what it is, and its clan.
type Sighting = (Option<usize>, Seen, Option<i64>);

/// A landscape face's field-0 bit that takes the effects' lights: the shade's cell draw emulates
/// them on a face whose record carries it (`Terrain.dll:0x100444cb`–`0x10044507`). The record is
/// what the landscape's face query, interface 1 at `+0x13c` (slot 4, `0x1001a470`), answers: its
/// own block, whose `+0x3c` is the face record's first dword, field 0 low, copied at every ask
/// (`0x1001a52c`–`0x1001a531`). Field 0 carries it over its constant `0x600` on all 275882
/// shipped faces, and a footing's `0x300` carries it too (docs/11, "What a light does to a
/// surface").
pub const LANDSCAPE_LIT: u16 = 0x200;
/// How long before a mission's first frame its guns' load groups have run, ms: the once-through
/// ones, 14 lasers' and 4 tasers' sounds, last 1 s each, so they are over as the mission is first
/// seen. A gun made in play runs its group there and then.
pub const GUN_EFFECTS_MADE_BEFORE_MS: f64 = 1000.0;

/// The light template drawn over a face: its corners and their (u, v), the look it draws with,
/// the light's colour over its length and its alpha.
#[derive(Clone, Debug, PartialEq)]
pub struct LightDisc {
    pub look: usize,
    pub polygon: Vec<(Vec3, [f32; 2])>,
    pub tint: [f32; 3],
    pub alpha: f32,
}

/// Whom a light lights (`Terrain.dll:0x100479c0`): everything in its range, or its owner
/// alone -- the agent whose light manager holds it -- where it carries `0x80000000`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lit {
    Everything,
    /// A battle target: a building, a unit, a tree or a stone.
    Target(usize),
    Hero,
}

/// A point light as the shade's lighter takes it, and whom it lights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VertexLight {
    pub light: parkan_sim::effects::PointLight,
    pub lit: Lit,
}

/// What a building's rooms shine on a unit standing in them ([`Play::room_light`]): six
/// directional lights that light it alone and leave no highlight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoomLight {
    /// The way each travels in the world: both ways of the unit's own three axes.
    pub ways: [Vec3; 6],
    pub colours: [Vec3; 6],
}

/// The pass a light's item is filed in, group 1's layer 3: its near and far planes and its
/// depth range (docs/10, "A pass carries its own near plane, far plane and depth range").
pub const LIGHT_PASS: (f32, f32, f32, f32) = (0.5, 700.0, 0.1, 0.99);

/// A light item's corner moved along the eye ray so its depth in the item's pass falls by
/// 8/65535 of the buffer (`Terrain.dll:0x1002ec90`): toward `eye` by s = K₁ ÷ (K₁ + K₂ z), where
/// K₁ = 65535 n f (z₁ − z₀), K₂ = 8 (f − n) and z is the corner's depth from the eye, `w`.
pub fn light_nudge(eye: Vec3, corner: Vec3, w: f32) -> Vec3 {
    pass_nudge(eye, corner, w, 8.0)
}

/// A corner of an item in group 1's layers 1 to 4, whose pass is [`LIGHT_PASS`]'s, moved along
/// the eye ray so its depth falls by `steps`/65535 of the buffer (`Terrain.dll:0x1002ec90`): 8
/// for a light's disc, 16 for a robot's shadow (`0x100543bc`).
pub fn pass_nudge(eye: Vec3, corner: Vec3, w: f32, steps: f32) -> Vec3 {
    let (n, f, z0, z1) = LIGHT_PASS;
    let k1 = 65535.0 * n * f * (z1 - z0);
    let k2 = steps * (f - n);
    let s = k1 / (k1 + k2 * w.max(0.0));
    eye + (corner - eye) * s
}

/// The fire control's target, which is target `t`'s `robot`'s takt handed, reaches every gun:
/// an AI turret traces a point, so its unguided guns take it too (docs/29). Each gun fires
/// once its AI timer runs out and its score passes the bar its unit's Type `type_word` and
/// live speed set, or freely during a search or an attack (docs/29, "How the AI fires"). With
/// `floor`, a building's guns hold their fire on a target below the lowest its turret's sight
/// can look. `hero_lives` are the hero's nodes' lives, which its target does not hold between
/// the battle's frames.
#[allow(clippy::too_many_arguments)]
fn aim_and_fire(
    robot: &mut Robot,
    t: usize,
    type_word: u32,
    takt: &Takt,
    seen: &[Sighting],
    battle: &Battle,
    ground: &Ground,
    animal: bool,
    floor: bool,
) {
    let now = robot.time_ms;
    let at = robot.walker.body.position;
    let found = takt.target.and_then(|id| seen.iter().find(|(_, s, _)| s.id == id));
    let target = found.and_then(|(i, _, _)| *i);
    let building = found.is_some_and(|(_, s, _)| s.building);
    if target != robot.fire_target {
        robot.fire_target = target;
        for g in &mut robot.guns {
            g.relink(target);
        }
    }
    let Some(victim) = target.and_then(|i| battle.combat.target(i)) else {
        robot.target_point = None;
        robot.fire_part = None;
        robot.rig.traced = None;
        robot.rig.wanted = None;
        robot.rig.traced_x = None;
        return;
    };
    // The part of the target the fight module hands the turret with it (`0x100241f7`,
    // `0x10024b1b`), node 0 where none is picked (`Control.dll:0x100280d9`). The turret traces
    // that node's own sphere's centre (`0x10028c40`), the gun's gate measures to it
    // (`0x1002a8c0`) and the round's seeker steers at it (`0x100247c0`).
    let part = victim.aim_part().unwrap_or((0, 0));
    // The turret relinks its guns when the pair it is handed is not the one it holds, a new
    // node as much as a new target (`Control.dll:0x100280e7`–`0x10028126`), and a relink
    // starts every gun's lock again (`0x1002a160`).
    if robot.fire_part.is_some_and(|held| held != part) {
        for g in &mut robot.guns {
            g.relink(target);
        }
    }
    let (point, part_radius) = victim.slot_sphere(part).unwrap_or((victim.position, 0.0));
    // The target's outer radius, its variable `0x206` (`0x1000648c`, `0x1000cbe3`): from its
    // origin to its agent sphere's centre, and that sphere's radius.
    let reach = victim.agent_sphere.0.distance(victim.position) + victim.agent_sphere.1;
    robot.target_point = Some(point);
    robot.fire_part = Some(part);
    // STAND-IN: docs/29-weapons.md#the-lead-is-the-turrets-fastest-gun--read-and-measured -- the
    // turret traces the point where the target stands; the game's takes, at `0x10028933`, the
    // place where a target moving at its velocity meets a round at the turret's lead speed, its
    // fastest gun's round speed.
    robot.aim_at(point);
    // DEPARTURE: docs/29-weapons.md#how-the-ai-fires--read -- the read's floor stands about 4°
    // under the lowest a turret's pitch channel looks, where the gap its channel cannot close
    // first costs its θ ([`parkan_sim::turret::Rig::aim_theta`]); this one stands at that lowest.
    // A building's turret keeps tracing a target lower than that (−15° on the Small Bunker's),
    // but its guns hold their fire, so a unit that comes within about 40 m of a bunker, or
    // stands inside it, is not shot at by it.
    if floor && let (Some(lowest), Some((origin, _))) = (robot.lowest_sight(), robot.sight()) {
        let to = point - origin;
        if to.z.atan2(to.truncate().length()) < lowest {
            return;
        }
    }
    let turret_theta = robot.rig.aim_theta();
    // The distance and the height the scores take are between the two origins (`0x10024263`–
    // `0x10024381`): how far the unit stands from its target, and how far above it.
    let distance = at.distance(victim.position);
    let above = at.z - victim.position.z;
    // The line every gun waits on, worked out once a pass for the whole unit (`0x10024464`–
    // `0x10024989`), from the node its first turret sits on to the part it aims at. No round's
    // flags are asked: a guided or a lobbed round waits on it as any other does. Free fire
    // waits on it too (`0x10024df3`).
    let from = battle
        .combat
        .target(t)
        .zip(robot.turret_life())
        .and_then(|(me, node)| me.slot_sphere(node))
        .unwrap_or((at, 0.0));
    let (line_from, line_to) = fire_line(from, (point, part_radius));
    let owner = seen.iter().find(|(i, _, _)| *i == Some(t)).map(|(_, _, clan)| *clan);
    let clear = |battle: &Battle| {
        let solid = |id: usize| {
            id != t
                && Some(id) != target
                && matches!(
                    battle.placed.get(id).map(|p| p.kind),
                    Some(KIND_BUILDING | KIND_VEGETATION | KIND_ROCK)
                )
        };
        let allies = seen
            .iter()
            .filter(|(_, s, clan)| !s.building && owner == Some(*clan))
            .filter_map(|(i, _, _)| *i)
            .filter(|&i| i != t);
        battle.combat.fire_line_clear(ground, line_from, line_to, solid, allies)
    };
    let mut line: Option<bool> = None;
    let mut line_clear = || *line.get_or_insert_with(|| clear(battle));
    // Free fire is for a clear line (`0x10024de5`–`0x10024df9`): with the line blocked the
    // factors and the bar are worked out as outside the task.
    let free = takt.fire_freely && line_clear();
    // The bar by what the unit is and how fast it may go now (`0x10024e7a`–`0x10024ec5`): the
    // live forward top speed is the limited one, which damage lowers.
    let bar = if free { 0.0 } else { fire_bar(robot.flyer, robot.walker.limits.top_speed[1], type_word) };
    for g in 0..robot.guns.len() {
        let gun = &robot.guns[g];
        // Heavy rounds are held back: a gun whose round does more than 10,000 fires only at a
        // building, an id of class 3 (`Behavior.dll:0x10024d02`–`0x10024d3e`), in free fire too.
        if gun.round_damage > parkan_sim::guns::HEAVY_ROUND && !building {
            continue;
        }
        let score = if free {
            0.5
        } else {
            // The two factors, each 1 − θ × d ÷ R (`0x10024cea`, `0x10024db4`). The turret's θ
            // is its share of the aim's ([`Rig::aim_theta`]). The gun's comes of its report
            // (`0x10024d54`): 0 gives 0, 1 gives what is left of its lock × π, and anything else
            // π, so a gun in its stroke, waiting out its interval, short of charge, not ready,
            // past its range or off its barrel has no score to pass (docs/29). An animal's gun
            // takes no factor of its own (`0x10024d9e`).
            let turret = 1.0 - turret_theta * distance / reach.max(1.0);
            let theta = match gun.lamp_report() {
                0 => 0.0,
                1 if gun.gate.lock_s > 0.0 => {
                    (gun.lock.max(0.0) / gun.gate.lock_s).min(1.0) * std::f32::consts::PI
                }
                1 => 0.0,
                _ => std::f32::consts::PI,
            };
            let own = if animal { 1.0 } else { 1.0 - theta * distance / reach.max(1.0) };
            if turret <= 0.0 || own <= 0.0 {
                continue;
            }
            let ramp = if animal { 0.0 } else { SCORE_RAMP };
            distance_score(distance, above, gun.round_speed, gun.round_flags, ramp) * turret * own
        };
        // A score must pass the bar, not reach it (`0x10024f13`–`0x10024f1e`).
        if score <= bar {
            continue;
        }
        // The gun's timer is asked only now, and asking it once it has run out sets it again
        // (`0x10024f52`, `0x1004c550`) -- before the line is looked at (`0x10024f69`). So a
        // gun whose line is blocked does not fire the moment it clears: it looks again when
        // its next wait is up.
        if now <= robot.next_shot_ms[g] && robot.next_shot_ms[g] != 0.0 {
            continue;
        }
        let magazine = gun.magazine;
        robot.next_shot_ms[g] = now + fire_wait_ms(magazine, robot.behaviour.random());
        if !line_clear() {
            continue;
        }
        robot.guns[g].set_state(SINGLE_FIGHT);
        // What the engagement check's camouflage waits out (`0x10025009`).
        robot.behaviour.fired_ms = now;
    }
}

/// A target's nodes where `robot` stands this tick, and its centre amid their level-0
/// spheres.
fn pose_target(robot: &Robot, target: &mut Target) {
    let place = robot.placement();
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for (p, part) in target.parts.iter_mut().enumerate() {
        for n in 0..part.nodes.len() {
            part.nodes[n] = place.compose(&robot.part_pose(p, n));
            let Some(slot) = part.mesh.slots.get(usize::from(part.mesh.nodes[n].slot_index[0])) else {
                continue;
            };
            let [cx, cy, cz, r] = slot.sphere;
            let c = part.nodes[n].apply([cx, cy, cz].map(f64::from));
            let c = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
            lo = lo.min(c - Vec3::splat(r));
            hi = hi.max(c + Vec3::splat(r));
        }
    }
    if lo.x <= hi.x {
        target.centre = (lo + hi) / 2.0;
    }
    target.position = robot.walker.body.position;
    let aim = place.apply(robot.bound.0.to_array().map(f64::from));
    target.aim = Vec3::new(aim[0] as f32, aim[1] as f32, aim[2] as f32);
    target.aim_radius = robot.bound.1;
    target.agent_sphere = (robot.collision_centre(), robot.collision.1);
}

/// The hero as the battle strikes it: each of its parts, posed by [`pose_target`], its sphere
/// over their level-0 spheres as a placed unit's is, and its `lives`, by part.
fn hero_target(
    hero: &Hero,
    lives: Vec<Option<Life>>,
    shield: Option<parkan_sim::shield::Shield>,
    devices: Vec<(usize, i32, usize)>,
    gear: Vec<(usize, usize)>,
) -> Target {
    let parts: Vec<Part> = hero
        .parts
        .iter()
        .zip(lives.into_iter().chain(std::iter::repeat(None)))
        .map(|(part, life)| Part {
            mesh: Rc::new(part.mesh.mesh.clone()),
            nodes: vec![parkan_formats::pose::IDENTITY; part.mesh.mesh.nodes.len()],
            scale: 1.0,
            life,
            portals: Rc::default(),
            host: usize::try_from(part.host).ok().zip(usize::try_from(part.node).ok()),
        })
        .collect();
    let devices = crate::battle::devices_of(devices, Some, |p| parts.get(p).and_then(|x| x.host));
    let mut target = Target {
        parts,
        centre: Vec3::ZERO,
        radius: 0.0,
        alive: true,
        position: hero.walker.body.position,
        aim: hero.walker.body.position,
        aim_radius: 0.0,
        shield,
        agent_sphere: (hero.walker.body.position, 0.0),
        construction: None,
        bubble_floor: None,
        // The player's own, at 1 (`crate::battle::object_ratio`).
        level_ratio: 1.0,
        devices,
        gear,
        life_update: parkan_sim::critical::LifeUpdate::new(false),
    };
    pose_target(&hero.robot, &mut target);
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for part in &target.parts {
        for (n, node) in part.nodes.iter().enumerate() {
            let Some(slot) = part.mesh.slots.get(usize::from(part.mesh.nodes[n].slot_index[0])) else {
                continue;
            };
            let [cx, cy, cz, r] = slot.sphere;
            let c = node.apply([cx, cy, cz].map(f64::from));
            let c = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
            lo = lo.min(c - Vec3::splat(r));
            hi = hi.max(c + Vec3::splat(r));
        }
    }
    if lo.x <= hi.x {
        target.radius = (hi - lo).length() / 2.0;
    }
    target
}

/// Whether part `p` of `robot` is its turret or hangs from it, however far down.
fn carried_by_turret(robot: &Robot, p: usize) -> bool {
    let mut part = p;
    for _ in 0..robot.parts.len() {
        if part == robot.turret_part {
            return true;
        }
        match robot.parts.get(part).and_then(|x| usize::try_from(x.host).ok()) {
            Some(host) if host != part => part = host,
            _ => return false,
        }
    }
    false
}

/// The rounds `shots` send from `robot`'s barrels, `owner` being its target in the battle.
/// `0x1002a34c`: a gun on a turret aims a mode-0 round at what the sight meets, and with no
/// hit leaves it its barrel's direction. The player's guns and its wingmen's carry no level
/// ratio: property 180 goes to hostile units only.
fn launches(
    robot: &Robot,
    owner: Option<usize>,
    shots: &[(usize, parkan_sim::guns::Shot)],
    battle: &Battle,
    ground: &Ground,
) -> Vec<Launch> {
    shots
        .iter()
        .filter_map(|&(g, shot)| {
            let kind = (*robot.rounds.get(g)?)?;
            let (muzzle, barrel) = robot.gun_muzzle(g, shot.barrel)?;
            let falls = robot.guns.get(g).is_some_and(|gun| gun.falls);
            // The sight's convergence is for a mode-0 round: a lobbed one leaves along its
            // barrel, which its mount has raised (`0x1002a34c`). A gun whose turret's pitch
            // channel has no point, the tushkan's, the bird's and the medusa's, is handed none
            // (`Control.dll:0x10028130`), so its round leaves along its barrel point's own
            // direction too (`0x1002a302`-`0x1002a32b`): on the node the pitch channel tilts to
            // the traced point's rise (`0x10027826`-`0x10027933`), the way the body faces, which
            // only its walk turns (docs/34, "What turns an animal's body").
            let aim = match robot.sight() {
                Some((o, s)) if !falls => battle.combat.aim_point(ground, owner, o, s),
                _ => None,
            };
            let lobbed = if owner.is_some() { robot.lobbed_launch(g, muzzle) } else { None };
            let target = robot.guns.get(g)?.target;
            Some(Launch {
                kind,
                owner,
                muzzle,
                direction: lobbed.unwrap_or_else(|| aim.map_or(barrel, |p| p - muzzle)),
                velocity: robot.world_velocity(),
                target,
                // The gun's pair is its turret's (`Control.dll:0x10028183`), which the fight
                // module wrote with the part it aims at, and the player's target with part 0.
                part: target
                    .map(|_| robot.fire_part.filter(|_| target == robot.fire_target).unwrap_or(PLAYERS_PART)),
            })
        })
        .collect()
}

/// A knocked-off part in flight (`Control.dll:0x100102a0`, its 0x88-byte record in the list at
/// `+0x568`): the node knocked off, and it and the nodes it carries at their poses when it left;
/// when it left, when it was last moved and when its flight ends; the turn the knock-off gave it,
/// about an axis through a point off the node's origin, and how far it has turned; its velocity
/// and how far it has moved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flight {
    pub target: usize,
    pub part: usize,
    pub node: usize,
    pub start_ms: f64,
    /// The record's `+0`, the time it was last moved, and `+0x6c`, its end.
    pub last_ms: f64,
    pub end_ms: f64,
    /// The node's pose as it left (`+0x24`), which every pose of the flight is made from.
    pub origin: Pose,
    /// `+0x18`: the middle of the box round it and what stood under it, less the node's origin,
    /// in the world as the knock-off measured it and turned about in the node's own frame.
    pub pivot: Vec3,
    /// `+0xc`, `+8`, `+0x68` and `+4`: the axis, rad/ms, whether it turns at all, and the angle.
    pub axis: Vec3,
    pub spin: f32,
    pub turning: bool,
    pub angle: f32,
    /// `+0x7c` and `+0x70`: m/ms, and the world's metres.
    pub velocity: Vec3,
    pub moved: Vec3,
    /// Whether the flight is over: its time, or the ground under its sphere.
    pub landed: bool,
    pub base: Vec<(usize, Pose)>,
}

impl Flight {
    /// The flight the knock-off gives node `node` of `part` of `target`, posed at `origin` and
    /// measured by the box whose middle is `centre`, as `launch` took it (docs/26, "How a
    /// knocked-off part flies"; [`Play::knock_off`]). It carries nothing until its nodes are put in.
    pub fn launched(
        target: usize,
        part: usize,
        node: usize,
        now: f64,
        origin: Pose,
        centre: Vec3,
        launch: &parkan_sim::damage::Launch,
    ) -> Self {
        let at = Vec3::from_array(origin.translation.map(|v| v as f32));
        let hit = Vec3::from_array(launch.blow.at);
        let away = (centre - hit).normalize_or_zero();
        let push = launch.blow.push(launch.mass);
        let along = launch.blow.along.map_or((at - hit).normalize_or_zero(), Vec3::from_array);
        let turn = (along * push).cross(away);
        let spin = turn.length().min(KNOCK_OFF_TOP_SPIN);
        Flight {
            target,
            part,
            node,
            start_ms: now,
            last_ms: now,
            end_ms: now + FLIGHT_MS,
            origin,
            pivot: centre - at,
            axis: turn.normalize_or_zero(),
            spin,
            turning: spin > KNOCK_OFF_SPINS,
            angle: 0.0,
            velocity: away * push.min(KNOCK_OFF_TOP_SPEED),
            moved: Vec3::ZERO,
            landed: false,
            base: Vec::new(),
        }
    }

    /// The flight moved to `now` (`Control.dll:0x1001320e`-`0x100133fe`), and the node's pose
    /// there: turned by its spin × the milliseconds since it was last moved, its velocity's z
    /// lowered by the world's gravity × those milliseconds × 1e-6 and then added to how far it has
    /// moved, the pose it left with turned about the pivot in its own frame and moved in the
    /// world's.
    pub fn advance(&mut self, now: f64) -> Pose {
        let dt = (now - self.last_ms).max(0.0) as f32;
        self.last_ms = now;
        if self.turning {
            self.angle += self.spin * dt;
        }
        self.velocity.z -= GRAVITY * dt * 1e-6;
        self.moved += self.velocity * dt;
        self.pose()
    }

    /// The node's pose as the flight has it now. The game turns by the matrix `g_FastProc`'s
    /// `+0x38` makes of (cos, sin × axis) of half the angle (`0x100141c0`), which is the transpose
    /// of the right-handed one: the same four numbers turn the other way here (docs/07, "Node
    /// poses").
    pub fn pose(&self) -> Pose {
        let half = f64::from(-self.angle) / 2.0;
        let (sin, cos) = (half.sin(), half.cos());
        let [x, y, z] = self.axis.to_array().map(|v| f64::from(v) * sin);
        let turn = Pose { translation: [0.0; 3], rotation: [cos, x, y, z] };
        let pivot = self.pivot.to_array().map(f64::from);
        let about = Pose { translation: pivot, rotation: IDENTITY.rotation }
            .compose(&turn)
            .compose(&Pose { translation: pivot.map(|v| -v), rotation: IDENTITY.rotation });
        let moved = Pose { translation: self.moved.to_array().map(f64::from), rotation: IDENTITY.rotation };
        moved.compose(&self.origin).compose(&about)
    }
}

/// The middle of the box the knock-off measures a part by (`Control.dll:0x10010760`): its node's
/// level-0 slot box in its current variant, through the node's pose (interface `0x20` slot 4,
/// `AniMesh.dll:0x1000f760`), grown by the boxes of the nodes under it that still stood, each
/// grown in turn by its own. A node with none keeps its own eight corners, so the middle is its
/// box's; one with some starts from two opposite corners of its own and takes in all eight of each
/// box under it, the box round them then standing for its eight. A node with no such slot is its
/// origin.
fn flight_box_centre(part: &parkan_sim::combat::Part, standing: &[usize], parents: &[Option<usize>]) -> Vec3 {
    fn corners(part: &parkan_sim::combat::Part, node: usize) -> [Vec3; 8] {
        let pose = part.nodes.get(node).copied().unwrap_or(IDENTITY);
        let Some(slot) = part.slot(node).and_then(|s| part.mesh.slots.get(usize::from(s))) else {
            return [Vec3::from_array(pose.translation.map(|v| v as f32)); 8];
        };
        let (lo, hi) = (slot.aabb_min, slot.aabb_max);
        std::array::from_fn(|i| {
            let pick = |a: usize| if i >> a & 1 == 0 { lo[a] } else { hi[a] };
            let c = pose.apply([0, 1, 2].map(|a| f64::from(pick(a) * part.scale)));
            Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32)
        })
    }
    fn grown(
        part: &parkan_sim::combat::Part,
        node: usize,
        standing: &[usize],
        parents: &[Option<usize>],
    ) -> [Vec3; 8] {
        let own = corners(part, node);
        let under: Vec<usize> =
            standing.iter().copied().filter(|&c| parents.get(c) == Some(&Some(node))).collect();
        if under.is_empty() {
            return own;
        }
        let (mut lo, mut hi) = (own[0], own[7]);
        for c in under {
            for corner in grown(part, c, standing, parents) {
                (lo, hi) = (lo.min(corner), hi.max(corner));
            }
        }
        std::array::from_fn(|i| {
            Vec3::new([lo.x, hi.x][i & 1], [lo.y, hi.y][i >> 1 & 1], [lo.z, hi.z][i >> 2 & 1])
        })
    }
    let Some(&node) = standing.first() else { return Vec3::ZERO };
    let box_ = grown(part, node, standing, parents);
    (box_[0] + box_[7]) * 0.5
}

/// A round's own frame: y along its flight, z up, x to its side.
fn round_axes(r: &Round) -> [Vec3; 3] {
    let y = r.forward;
    let x = y.cross(Vec3::Z).normalize_or(Vec3::X);
    [x, y, x.cross(y)]
}

/// The wear entry a segment from `p0` to `p1` strikes on `part`: the struck triangle's
/// batch, in its node's level-0 slot, names it by its material byte
/// (`docs/11-effects.md`, "What an explosion plays").
///
/// The **wear base** the material byte is ORed with (`AniMesh.dll:0x100135c8`) is the
/// mesh's wear list in the material manager, shifted into the high 16 bits
/// (`0x1000a726`), and the manager splits a material id back into that list and an index
/// into it (`World3D.dll:0x10003697`). So the byte alone indexes the model's own wear,
/// which is what this does (docs/11, "A node's wear base").
pub fn struck_wear<'a>(part: &Part, wear: &'a [String], p0: Vec3, p1: Vec3) -> Option<&'a str> {
    let strike = part.segment(p0, p1, ROUND_SKIPS_FACE)?;
    let slot = part.mesh.slots.get(usize::from(part.slot(strike.node?)?))?;
    let first = usize::from(slot.first_batch);
    let batches = part.mesh.batches.get(first..first + usize::from(slot.batch_count))?;
    let batch = batches.iter().find(|b| {
        let (from, count) = b.triangles();
        (from..from + count).contains(&strike.triangle.unwrap_or(usize::MAX))
    })?;
    wear.get(usize::from(batch.material & 0xFF)).map(String::as_str)
}

/// One of a mover's spheres over this frame's move: where its centre started, where the move
/// left it, and its radius.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sweep {
    from: Vec3,
    to: Vec3,
    radius: f32,
}

/// The push a unit takes this frame (docs/24, "Collision between objects"), against the
/// level-0 faces of every placed object whose sphere it meets, its own solid `mover` excepted.
/// Each obstacle sees the end the ones before it have already moved, as the pass reads B's end
/// with its push so far.
///
/// **A unit's collision object keeps two spheres, and they do different work.** The pass
/// decides which pairs go on by the agent's sphere, `agent` -- the parts' header spheres
/// joined, entry `+0x18` (`Control.dll:0x1001c1ff`-`0x1001c219`). The pair then moves and
/// pushes out the object's second sphere, `pair` -- a unit's node sphere, the record at entry
/// `+0x34` (`0x1001dc9d`-`0x1001dcb0`), its radius held to 7.5 on a robot (`0x1001df8f`): the
/// segment the faces stop is that sphere's centre's, and it is that sphere the push-out is
/// handed. A large walker's agent sphere, over its hull, turret and guns, is 12.8 to 14.3 in
/// radius; its node sphere, held, is 7.5, which is what lets it through a Large Factory's
/// 22 m door.
///
/// A building's faces push every unit on it or near it, the one it stands on included,
/// through the building's own pass (docs/24, "Walking into a building"), and an open door's
/// faces let it by.
///
/// **A mover standing on a building meets that building and no other** (`stands_on`). The
/// face it stands on makes it the building's child, and its collision object then leaves the
/// world's manager for the building's own (message 21's event 6, `Control.dll:0x1001f585`,
/// `0x1001fe40`). The world's pass pairs its own members, and lists a mover as a building's
/// visitor only out of such a pair (`0x1001c1da`-`0x1001c24f`, `0x1001c500`), so a mover that
/// is no longer one of them is listed with nobody: it is handed to the building it stands on,
/// with no swept test (`0x1001c1ae`), and to the units that building's pass holds. Another
/// building, a tree and a stone carry no contact record, pair with nothing by themselves
/// (`0x1001c1e9`-`0x1001c1f5`) and are never brought into that pass. So a mover on one half
/// of a bridge is not paired with the other, whose end cap faces it, and once its centre is
/// over the far deck that cap is behind it. *Measured* on C02 Mission 04's energy bridge,
/// whose cap is a wall to a mover: paired with every building and pushed out as its agent's
/// sphere, which rests on the deck, the hero stops 183.8 m along, 1.7 short of the join; on
/// its own half alone it crosses, and so it does as its node sphere, which rides 0.59 over the
/// deck and the cap (docs/24, "The cap where two halves meet").
///
/// **The push is shared by mass squared** (`Control.dll:0x1001e0db`): with a contact record on
/// both sides, the mover takes P x m_obstacle^2 / (m_obstacle^2 + m_mover^2) of what the pair
/// makes, so the lighter side gives way. A building, a tree and a stone have no record, carry
/// no mass here, and the mover takes the whole push against them (`0x1001e05f`).
///
/// The game works one push out per pair and moves both sides by opposite shares of it; the
/// engine runs each unit as the mover in its own turn, so each side takes its own share of
/// the push the other's faces make.
///
/// A mover whose collision flags carry 8 is pushed by a building's floors too (`keeps_floors`,
/// [`parkan_sim::machine::Machine::keeps_floors`]).
#[allow(clippy::too_many_arguments)]
fn collision_push(
    solids: &[Solid],
    buildings: Buildings,
    agent: Sweep,
    pair: Sweep,
    mover: Option<usize>,
    stands_on: Option<usize>,
    mover_mass: f32,
    keeps_floors: bool,
) -> Vec3 {
    let mut total = Vec3::ZERO;
    for (i, obstacle) in solids.iter().enumerate() {
        if !obstacle.present || mover == Some(i) {
            continue;
        }
        // On a building: that building whatever the spheres say, the units as ever, and
        // nothing else that has no contact record of its own.
        let own = stands_on == Some(i);
        if stands_on.is_some() && !own && obstacle.mass <= 0.0 {
            continue;
        }
        if !own
            && parkan_sim::hit::swept_spheres(
                (agent.from, agent.to + total),
                agent.radius,
                (obstacle.centre, obstacle.centre),
                obstacle.radius,
            )
            .is_none()
        {
            continue;
        }
        let walk = buildings.walk(i);
        let walk = walk.as_ref().map(|(lists, part)| (&**lists, *part));
        total += solid::push(pair.from, pair.to + total, pair.radius, obstacle, keeps_floors, walk)
            * share(obstacle.mass, mover_mass);
    }
    total
}

/// Each building's lists of cells, by target, with the mesh they were worked out from.
pub type CellLists = std::cell::RefCell<HashMap<usize, (usize, std::rc::Rc<parkan_sim::cells::Lists>)>>;

/// What a pair needs of the buildings to walk their cells (docs/28, "A building's faces are met
/// cell by cell"): the targets, whose part 0 is a building's own mesh as it stands, the units,
/// which say which targets are buildings, and the lists worked out so far.
#[derive(Clone, Copy)]
struct Buildings<'a> {
    targets: &'a [parkan_sim::combat::Target],
    units: &'a [Unit],
    lists: &'a CellLists,
}

impl<'a> Buildings<'a> {
    /// Target `i`'s part 0 and its lists, where it is a building: its pair's segment is
    /// `CBuilding`'s own face query, the cell walk.
    fn walk(
        &self,
        i: usize,
    ) -> Option<(std::rc::Rc<parkan_sim::cells::Lists>, &'a parkan_sim::combat::Part)> {
        if self.units.get(i)?.kind != KIND_BUILDING {
            return None;
        }
        let part = self.targets.get(i)?.parts.first()?;
        let mesh = std::rc::Rc::as_ptr(&part.mesh) as usize;
        let mut lists = self.lists.borrow_mut();
        let entry = lists
            .entry(i)
            .or_insert_with(|| (mesh, std::rc::Rc::new(parkan_sim::cells::Lists::new(&part.mesh))));
        if entry.0 != mesh {
            *entry = (mesh, std::rc::Rc::new(parkan_sim::cells::Lists::new(&part.mesh)));
        }
        Some((entry.1.clone(), part))
    }
}

/// What of a pair's push the mover takes: the obstacle's mass squared over the two squared,
/// and the whole of it where either side has no mass, which is where either has no contact
/// record (`Control.dll:0x1001e05f`, `0x1001e0db`).
fn share(obstacle_mass: f32, mover_mass: f32) -> f32 {
    if obstacle_mass <= 0.0 || mover_mass <= 0.0 {
        return 1.0;
    }
    let (a, b) = (obstacle_mass * obstacle_mass, mover_mass * mover_mass);
    a / (a + b)
}

/// The ground each tree and stone stands on, as the areal map cuts it out of the walkable
/// areals (`ArealMap.dll:0x1000f660`): the four lower corners of its mesh's box, in the box's
/// order, placed and scaled as the object is.
fn scenery_footprints(mission: &Mission, battle: &Battle) -> Vec<Vec<Vec2>> {
    battle
        .placed
        .iter()
        .filter(|p| matches!(p.kind, KIND_VEGETATION | KIND_ROCK))
        .filter_map(|p| {
            let object = &mission.objects[p.object];
            let corners = p.meshes.first()?.mesh.corners?;
            let scale = object.placed_scale();
            let (sin, cos) = object.rotation.sin_cos();
            let at = Vec2::new(object.position[0], object.position[1]);
            Some(
                // The other four stand over these (`mesh::Mesh::corners`).
                corners
                    .iter()
                    .take(4)
                    .map(|c| {
                        let (x, y) = (c[0] * scale, c[1] * scale);
                        at + Vec2::new(cos * x - sin * y, sin * x + cos * y)
                    })
                    .collect(),
            )
        })
        .collect()
}

impl Play {
    /// The mission's hero armed, its map's ground, every other object a target, and the
    /// effects they can play loaded.
    pub fn load(game: &Path, mission: &Mission) -> Result<Option<Play>> {
        Play::load_at(game, mission, None)
    }

    /// Play with `keys` from now on.
    pub fn set_keys(&mut self, keys: crate::keys::Keys) -> Result<()> {
        self.assembly.keys = keys;
        let chassis = self.hero.robot.parts[self.hero.robot.chassis_part].record.clone();
        self.hero.pilot = Hero::pilot_for(&mut self.assembly, &chassis)?;
        Ok(())
    }

    /// [`Play::load`] at game level `level` rather than `Iron_3D.ini`'s `GAME_LEVEL`.
    pub fn load_at(game: &Path, mission: &Mission, level: Option<usize>) -> Result<Option<Play>> {
        Play::load_telling(game, mission, level, &mut |_| {})
    }

    /// [`Play::load_at`], telling each step of the loading screen's as it is done.
    pub fn load_telling(
        game: &Path,
        mission: &Mission,
        level: Option<usize>,
        tell: &mut dyn FnMut(Step),
    ) -> Result<Option<Play>> {
        let mut assembly = Assembly::new(game)?;
        let Some((mut hero, hero_lives)) = Hero::load(&mut assembly, mission)? else { return Ok(None) };
        let dir = terrain::map_dir(game, &mission.map_path)?;
        let land = landmesh::load(&gamedir::resolve(&dir, "Land.msh").context("the map has no Land.msh")?)?;
        let areals = match gamedir::resolve(&dir, "Land.map").map(|p| arealmap::load(&p)) {
            Some(Ok(map)) => Some(map),
            Some(Err(e)) => return Err(e.into()),
            None => None,
        };
        tell(Step::World);
        let ratio = level.map_or_else(|| settings::level_ratio(game), |l| settings::level_ratio_at(game, l));
        let mut battle = Battle::load(&mut assembly, mission, Some(hero.object), ratio)?;
        let statics = crate::areals::Statics::new(areals, scenery_footprints(mission, &battle));
        hero.arm(&mut battle, &mut assembly);
        // The player's own hero is never given the level ratio (docs/26).
        let hero_shield =
            crate::shields::load(&mut assembly, KIND_UNIT, &mission.objects[hero.object].path, 1.0);
        let hero_path = &mission.objects[hero.object].path;
        let hero_devices = crate::shields::devices(&mut assembly, KIND_UNIT, hero_path);
        let hero_gear = crate::battle::gear(&mut assembly, KIND_UNIT, hero_path);
        battle.combat.hero = Some(hero_target(&hero, hero_lives, hero_shield, hero_devices, hero_gear));
        tell(Step::Buildings);
        let mut robots = Vec::new();
        let mut emplacements = Vec::new();
        let mut dummies = Vec::new();
        let mut weights = BTreeMap::new();
        for t in 0..battle.placed.len() {
            let o = battle.placed[t].object;
            let placed = &mission.objects[o];
            if placed.kind == KIND_UNIT
                && let Some(mut robot) = Robot::load(&mut assembly, mission, o)?
            {
                robot.arm(&mut battle, &mut assembly);
                robots.push((t, robot));
                continue;
            } else if placed.kind == KIND_BUILDING
                && let Some(mut robot) = Robot::load(&mut assembly, mission, o)?
            {
                robot.arm(&mut battle, &mut assembly);
                if !robot.guns.is_empty() {
                    emplacements.push((t, robot));
                    continue;
                }
            }
            if placed.kind == KIND_UNIT
                && let Some(dummy) = Dummy::load(&mut assembly, placed)?
            {
                dummies.push((t, dummy));
            }
            if matches!(placed.kind, KIND_UNIT | KIND_BUILDING) {
                weights.insert(t, Heft::weigh_placed(&mut assembly, placed.kind, &placed.path));
            }
        }
        tell(Step::Warbots);
        let materials = Library::open(&gamedir::resolve(game, "Material.lib").context("no Material.lib")?)?;

        let mut fx = Fx::open(game)?;
        let load = hero.turret_controller.group(ENTRY_LOAD);
        let mut turret_effects: Vec<TurretEffect> = load
            .iter()
            .filter(|r| r.action() == ACT_EFFECT_POINTS && !r.resource.member.is_empty())
            .map(|r| TurretEffect {
                name: r.resource.member.clone(),
                points: [4, 5, 6].map(|k| usize::try_from(r.values[k]).unwrap_or(0)),
                id: r.values[7],
                driven_by: None,
            })
            .collect();
        for r in load.iter().filter(|r| r.action() == ACT_EFFECT_TIME_POINT) {
            if let Some(e) = turret_effects.iter_mut().find(|e| e.id == r.values[4]) {
                e.driven_by = usize::try_from(r.values[5]).ok();
            }
        }
        for e in &turret_effects {
            fx.template(&e.name);
        }
        // The chassis's load group puts effects on its nodes: the hero's steps on its feet
        // (docs/13, "A footstep, end to end"). The chassis is the part whose first node is 0.
        let chassis_effects: Vec<NodeEffect> = hero
            .walker
            .controller
            .group(ENTRY_LOAD)
            .iter()
            .filter(|r| r.action() == ACT_EFFECT_NODE && !r.resource.member.is_empty())
            .filter_map(|r| {
                Some(NodeEffect {
                    name: r.resource.member.clone(),
                    node: usize::try_from(r.values[4]).ok()?,
                    id: r.values[7],
                })
            })
            .collect();
        for k in &battle.kinds {
            for e in &k.effects {
                fx.template(&e.name);
            }
        }
        for kind in &battle.combat.kinds {
            for e in kind.explosions() {
                fx.preload_explosion(e);
            }
        }
        for e in battle.placed.iter().flat_map(|p| &p.explosions).flatten().flatten() {
            fx.preload_explosion(e);
        }
        fx.preload_shields(&battle.combat);
        tell(Step::Effects);
        let number = |v: Value| match v {
            Value::Int(i) => i64::from(i),
            Value::Float(f) => f as i64,
        };
        let profiles = gamedir::resolve(game, parkan_formats::profiles::ARCHIVE)
            .and_then(|p| parkan_formats::nres::Archive::open(&p).ok());
        let hero_designation = {
            let object = &mission.objects[hero.object];
            crate::robot::designation(&mut assembly, profiles.as_ref(), object.kind, &object.path)
        };
        let mut units = Vec::new();
        for p in &battle.placed {
            let object = &mission.objects[p.object];
            let designation = if object.kind == KIND_UNIT {
                crate::robot::designation(&mut assembly, profiles.as_ref(), object.kind, &object.path)
            } else {
                Default::default()
            };
            units.push(Unit {
                clan: object.clan_id(),
                named_clan: object.clan_id(),
                type_word: object.property("Type").map_or(0, |p| number(p.value)) as u32,
                logical_id: object.logical_id,
                kind: object.kind,
                announced: false,
                designation,
                name: if object.name.is_empty() {
                    file_name(&object.path).to_owned()
                } else {
                    object.name.clone()
                },
                path: object.path.clone(),
                deleted: false,
            });
        }
        let mut buildings: Vec<Building> = (0..battle.combat.targets.len())
            .filter_map(|t| Building::load(&mut assembly, mission, battle.placed[t].object, t))
            .collect();
        for b in &mut buildings {
            if let Some(part) = battle.combat.targets.get(b.target).and_then(|t| t.parts.get(b.part)) {
                b.place_zone(part);
            }
            // A building stands as its items hold it, not as its mesh rests ([`Building::pose`]),
            // and its faces below are taken from there.
            if let Some(target) = battle.combat.targets.get_mut(b.target) {
                b.pose(&mut target.parts, |_| false);
            }
        }
        // Every target's faces, for the ground a building gives and the collision pass.
        let mut ground = Ground::new(land);
        let cuts = crate::basement::footings(&mut assembly, mission, &ground.land)
            .into_iter()
            .map(crate::basement::cut)
            .collect();
        ground.set_cuts(cuts);
        // Each placed building's lowest contour corner, the height its own collision pass
        // drops a bubble contact under ([`Target::bubble_floor`]).
        for (t, p) in battle.placed.iter().enumerate() {
            let object = &mission.objects[p.object];
            if object.kind != KIND_BUILDING {
                continue;
            }
            if let Some((inner, outer)) = crate::basement::plan(&mut assembly, &object.path) {
                battle.combat.targets[t].bubble_floor = crate::basement::lowest_contour(
                    &ground.land,
                    &inner,
                    &outer,
                    object.position,
                    object.rotation,
                );
            }
        }
        let materials_for = |t: usize, part: usize, material: u16| {
            let name = battle.placed.get(t)?.wears.get(part)?.get(usize::from(material & 0xFF))?;
            materials.get(name).map(|m| (m.surface, m.damage_rate))
        };
        ground.solids = battle
            .combat
            .targets
            .iter()
            .enumerate()
            .map(|(t, target)| {
                let building = mission.objects[battle.placed[t].object].kind == KIND_BUILDING;
                Solid::from_parts(&target.parts, target.centre, target.radius, building, |part, material| {
                    materials_for(t, part, material)
                })
            })
            .collect();
        // The hero's own faces carry its mass, so a unit that meets it shares the push by the
        // squares of the two (docs/24, "Collision between objects"). Every other unit's is set
        // as its solid is refreshed each frame.
        if let Some(t) = battle.placed.iter().position(|p| p.object == hero.object)
            && let Some(s) = ground.solids.get_mut(t)
        {
            s.mass = hero.heft.mass(|p, n| node_share(battle.combat.hero_life(p), n));
        }
        let player_clan = mission.objects[hero.object].clan_id().unwrap_or(0);
        let hero_id = mission.objects[hero.object].logical_id;
        let target_count = battle.combat.targets.len();
        let factories: Vec<Factory> = (0..target_count)
            .filter_map(|t| Factory::load(&mut assembly, mission, battle.placed[t].object, t))
            .collect();
        let building_effects: Vec<BuildingEffects> = (0..target_count)
            .flat_map(|t| BuildingEffects::load(&mut assembly, mission, battle.placed[t].object, t))
            .collect();
        let battle_objects: Vec<usize> = battle.placed.iter().map(|p| p.object).collect();
        let mut play = Play {
            hero,
            ground,
            graph: None,
            statics,
            battle,
            assembly,
            fx,
            materials,
            turret_effects,
            chassis_effects,
            critical_turns: Vec::new(),
            killed: Vec::new(),
            shells: Default::default(),
            shell_clans: Default::default(),
            cues: Vec::new(),
            units,
            hero_designation,
            clans: mission.clans.clone(),
            relations: mission::relation_words(&mission.clans),
            attitudes: parkan_sim::relations::Relations::new(&mission::relation_words(&mission.clans)),
            shield_flashes: HashMap::new(),
            player_clan,
            hero_id,
            targets: TargetList::default(),
            progression: None,
            unit_surfaces: HashMap::new(),
            sun_told: None,
            daylit: BTreeSet::new(),
            says: Vec::new(),
            heard: std::collections::BTreeMap::new(),
            paused: false,
            fallen: None,
            training: false,
            selector: Selector::default(),
            voice_pick: VoicePick::default(),
            capture_standby: false,
            building_fire_floor: false,
            god: false,
            flights: Vec::new(),
            spent: Vec::new(),
            anchors: HashMap::new(),
            deaths: Vec::new(),
            pending_events: Vec::new(),
            exploding: Vec::new(),
            robots,
            emplacements,
            dummies,
            weights,
            buildings,
            modes: vec![Mode::OnFoot],
            selected: Vec::new(),
            factories,
            stores: HashMap::new(),
            ratio,
            level,
            spawned: 0,
            added: Vec::new(),
            reskinned: Vec::new(),
            building_effects,
            gun_effects_made: false,
            lens: parkan_sim::effects::Lens::default(),
            shadow_cells: parkan_sim::shadow::Cells::default(),
            driving: None,
            command: crate::command::Camera::default(),
            outer: crate::camera::Outer::default(),
            outer_mode: Mode::OnFoot,
            mouse_sensitivity: crate::hero::mouse_sensitivity(game) * parkan_sim::input::SENSITIVITY_SCALE,
            commander: crate::selection::Commander::new(mission),
            construction: crate::construction::Construction::new(mission, &battle_objects),
            economy: crate::economy::Economy::new(mission, &battle_objects),
            research: crate::research::Research::default(),
            places: Vec::new(),
            mindless: Vec::new(),
            reserved: HashMap::new(),
            weather: None,
            walk_seed: 0x2545_f491,
            flight_seed: 0x9e37_79b9,
            grazing: std::cell::RefCell::default(),
            doorways: std::cell::RefCell::default(),
            cell_lists: CellLists::default(),
            building_lists: None,
        };
        play.cut_areals();
        play.research = crate::research::Research::load(game, mission, &battle_objects, &play.units);
        play.load_places(mission);
        for i in 0..play.turret_effects.len() {
            let e = play.turret_effects[i].clone();
            let frame = play.turret_frame(&e);
            // The hero's breath among them, which sounds as read, 3 m under its mouth at a third
            // of whole (docs/11, "How a sound is heard").
            play.fx.start(Owner::Turret(e.id), &e.name, frame, 1.0, 0.0, None);
        }
        for e in play.chassis_effects.clone() {
            let (at, y) = play.hero.chassis_point(e.node);
            play.fx.start(Owner::Chassis(e.id), &e.name, Frame::along(at, y, 1.0), 1.0, 0.0, None);
        }
        play.start_building_effects();
        play.join_sites();
        play.hero_taken();
        play.pose_hero();
        Ok(Some(play))
    }

    /// Every placed object's load groups as it is placed (docs/13, "A building's load group").
    fn start_building_effects(&mut self) {
        for b in std::mem::take(&mut self.building_effects) {
            self.start_load_group(&b, 0.0);
            self.building_effects.push(b);
        }
    }

    /// One load group as its part is loaded: its action-3 and action-4 effects on its nodes and
    /// control points, each in its own time mode, then action 10's starts by id. Action 5's, the
    /// construction sphere, is left to construction.
    pub(crate) fn start_load_group(&mut self, b: &BuildingEffects, now: f64) {
        let Some(part) = self.battle.combat.targets.get(b.target).and_then(|t| t.parts.get(b.part)) else {
            return;
        };
        for e in &b.effects {
            if let Some(frame) = b.frame(part, e.on) {
                self.fx.start(Owner::Building(b.target, e.id), &e.name, frame, 1.0, now, None);
            }
        }
        for &(id, mode) in &b.starts {
            self.fx.restart(Owner::Building(b.target, id), now, Some(mode));
        }
    }

    /// The material track target `t`'s mesh draws on, which picks a cell of an insignia sheet:
    /// `B_LBL_01` on a building, `R_LBL_01` on a robot's chassis and turret (docs/07, "Who
    /// picks an object mesh's material track").
    ///
    /// It is its clan's sign, which a single-player game makes the clan's index
    /// (`iron3d.dll:0x100a2407`). Each game frame a building's record (`0x10033072`) and a
    /// unit's (`0x10075727`) write it from the clan the record holds, so a capture changes it
    /// with the owner. Scenery has no such record and keeps the control system's 0.
    ///
    /// The game gives the clans their signs on a fresh start alone (`0x100a1f90`). A loaded
    /// save sets none, so there every clan keeps the 0 its record is made with (`0x10038c70`)
    /// and every emblem is the arrow, as a recording shows (docs/07, "In a network game, and
    /// after a load"). This keeps the clan's index across a load.
    ///
    /// A shell's record goes on stepping with the clan it holds, which its death leaves alone and
    /// a taker at its pod replaces ([`Play::shell_clans`]), though its owner word reads `0xfffe`.
    pub fn insignia(&self, t: usize) -> usize {
        let clan = self
            .units
            .get(t)
            .filter(|u| matches!(u.kind, KIND_UNIT | KIND_BUILDING))
            .and_then(|u| u.clan.or_else(|| self.shell_clans.get(&t).copied()));
        clan.and_then(|c| usize::try_from(c).ok()).unwrap_or(0)
    }

    /// The material the hero's machine draws every batch in ([`Play::camouflage_of`]).
    pub fn camouflage(&self) -> Option<&str> {
        self.camouflage_of(None)
    }

    /// Whether the detection shield of machine `t`, or of the hero for `None`, has its camouflage
    /// on: the state the AI or the player last turned it to, unless it ran out of power since.
    pub fn camouflaged(&self, t: Option<usize>) -> bool {
        match t {
            None => self.hero.pilot.switches.camouflage,
            Some(t) => match self.driving.as_ref().filter(|d| d.target == t) {
                Some(d) => d.pilot.switches.camouflage,
                None => self.machine(t).and_then(|r| r.power.as_ref()).is_some_and(|p| p.camouflaged),
            },
        }
    }

    /// The material machine `t`, or the hero for `None`, draws every batch in while its
    /// camouflage is on: that of the face its ground search holds under it, or `None` with the
    /// camouflage off or no face held, when it draws in its own (docs/07, "What a camouflaged
    /// machine wears"). A flyer's is the face under it in flight.
    ///
    /// The ground contact hands the mesh the face it holds while the detection shield's state
    /// reads `0x1000` (`Control.dll:0x1001a923`-`0x1001a95d`), and the mesh takes the
    /// material the world answers for that face (`AniMesh.dll:0x100059b8`,
    /// `Terrain.dll:0x10024e31`): on the landscape the face's **first**, `Land1.wea` at its low
    /// byte (`0x1002025c`, `0x1001add0`), and never the second laid over it; on a building's
    /// floor or a bridge the struck batch's own, in that object's wear
    /// (`AniMesh.dll:0x100135c8`).
    pub fn camouflage_of(&self, t: Option<usize>) -> Option<&str> {
        if !self.camouflaged(t) {
            return None;
        }
        let walker = match t {
            None => &self.hero.walker,
            Some(t) => &self.machine(t)?.walker,
        };
        let hit = walker.ground?;
        match (hit.solid, hit.face) {
            (Some((s, f)), _) => {
                let (part, material) = self.ground.solids.get(s)?.faces.get(f)?.skin?;
                let wear = self.battle.placed.get(s)?.wears.get(usize::from(part))?;
                wear.get(usize::from(material & 0xFF)).map(String::as_str)
            }
            (None, Some(f)) => {
                let land = &self.ground.land;
                land.layer1.get(usize::from(land.faces.get(f)?.tex1)).map(String::as_str)
            }
            // A face the insertion laid that is no piece of a map face is one of the footing's,
            // which it stamps with layer-1 slot 0 (`Terrain.dll:0x1000d9c4`).
            (None, None) if hit.laid.is_some() => self
                .ground
                .land
                .layer1
                .get(usize::from(crate::basement::FOUNDATION_LAYER))
                .map(String::as_str),
            (None, None) => None,
        }
    }

    /// Whether machine `t`, or the hero for `None`, takes neither of the sun's two lights (docs/11,
    /// "What a light does to a surface"). Standing on a building's face makes it the building's
    /// child at the face's node (`Terrain.dll:0x10025fc0`; the face record's `+4` is the node the
    /// walk-face visitor found it on, `AniMesh.dll:0x1000d1d2`), and the attach (message 21, event
    /// 6) sets the agent's byte `+0x200` from bit 0 of that node's stream-1 flags, asked of the
    /// parent's mesh through `IAnimation` slot 29 (`0x10007300`-`0x10007367`, `0x10005b40`); the
    /// mesh's draw then has the shade pass over the sky's light manager. Bit 0 is the interior:
    /// 273 of the install's 1845 nodes, all `i*` nodes of 21 `fortif.rlb` buildings (*measured*).
    pub fn sunless(&self, t: Option<usize>) -> bool {
        let robot: Option<&Robot> = match t {
            None => Some(&self.hero),
            Some(t) => self.machine(t),
        };
        let floor = robot.and_then(|r| self.floor_of(r));
        floor.and_then(|(part, node)| part.mesh.nodes.get(node)).is_some_and(|n| n.is_interior())
    }

    /// The building's part and node whose face a machine stands on, which makes it that
    /// building's child there; `None` on the landscape and off the ground.
    fn floor_of(&self, robot: &Robot) -> Option<(&Part, usize)> {
        let (b, face) = robot.walker.ground?.solid?;
        let node = self.ground.solids.get(b)?.nodes.iter().find(|n| n.faces.contains(&face))?;
        Some((self.battle.combat.targets.get(b)?.parts.get(node.part)?, node.node))
    }

    /// What the building machine `t`, or the hero for `None`, stands on shines on it (docs/24,
    /// "A building's rooms light whoever stands in them"): the colours of six directional
    /// lights of its own. `None` on the landscape, and on what carries no area lights: a bridge, or
    /// a building without an interior.
    ///
    /// Each draw of a unit's mesh asks its parent (`AniMesh.dll:0x1000b480`), which is the
    /// building it stands on, whatever node of it and whatever its clan. The unit's middle is
    /// its node sphere's ([`crate::robot::node_sphere`]; the request at `0x10026528` is the
    /// default one), its axes are its own matrix's, and the building answers for the whole mesh
    /// the node is of (`0x10011260`), each area light through its node's matrix as posed.
    pub fn room_light(&self, t: Option<usize>) -> Option<RoomLight> {
        use parkan_sim::room_light::{Patch, WAYS, gather};
        let robot: &Robot = match t {
            None => &self.hero,
            Some(t) => self.machine(t)?,
        };
        let (part, _) = self.floor_of(robot)?;
        if part.mesh.room_lights.is_empty() {
            return None;
        }
        let turn = robot.walker.drawn_turn(robot.time_ms);
        let ways = WAYS.map(|w| turn * w);
        let patches = part.mesh.room_lights.iter().filter_map(|l| {
            let matrix = crate::models::pose_matrix(part.nodes.get(l.node)?);
            Some(Patch {
                position: matrix.transform_point3(Vec3::from_array(l.position)),
                normal: matrix.transform_vector3(Vec3::from_array(l.normal)),
                colour: Vec3::from_array(l.colour),
                area: l.area,
            })
        });
        Some(RoomLight { ways, colours: gather(patches, robot.bound_centre(), ways) })
    }

    /// Whether target `t` is drawn node by node -- each node at its own pose and its own damage
    /// stage -- rather than as one model built whole at its placement.
    ///
    /// A target that takes damage is (docs/26, "What a damaged node, a destroyed part and a
    /// dead unit draw"), and so is a building whose own items play its nodes.
    pub fn drawn_by_node(&self, t: usize) -> bool {
        self.battle.combat.targets.get(t).is_some_and(|x| x.parts.iter().any(|p| p.life.is_some()))
            || self.buildings.iter().any(|b| b.target == t && b.plays_nodes())
    }

    /// Which nodes of building `t` are drawn for an eye at `eye` with a field of `field` radians
    /// across, part by part: its own mesh's cell by cell through its portals
    /// ([`parkan_sim::cells::drawn`], docs/24, "A building is drawn cell by cell through its
    /// portals"), and a part hung on it, a deflector's, with the node it hangs on, in whose walk
    /// the game's one merged model visits it. `None` for anything that is not a building with
    /// cells, which is drawn whole.
    ///
    /// The eye counts as inside the building within the agent's sphere, on a camera whose parent
    /// is a unit (`Terrain.dll:0x10058ff6`, `0x10059122`-`0x1005915b`), which `unit_camera` says
    /// ([`Play::camera_on_a_unit`]).
    ///
    /// A doorway the building's load tied to doors ([`parkan_sim::cells::doorways`]) is passed
    /// over, its room unnamed, while every one of them is shut, whole and shown: the door's
    /// channel at 0 (`Control.dll:0x10021c9a`-`0x10021cd0` sets the node's `0x20` then), the
    /// node's stage 0 and its flag 1 clear (`AniMesh.dll:0x100135d4`-`0x10013647`).
    pub fn drawn_cells(&self, t: usize, eye: Vec3, field: f32, unit_camera: bool) -> Option<Vec<Vec<bool>>> {
        if self.units.get(t)?.kind != KIND_BUILDING {
            return None;
        }
        let target = self.battle.combat.targets.get(t)?;
        let building = target.parts.first()?;
        let cell = parkan_formats::mesh::NODE_CELL;
        if !building.mesh.nodes.iter().skip(1).any(|n| n.flags & cell != 0) {
            return None;
        }
        let far = crate::models::PORTAL_FIELD * crate::models::PORTAL_FAR_DIST / field.max(1e-3);
        let (centre, radius) = target.agent_sphere;
        let inside = unit_camera && eye.distance_squared(centre) <= radius * radius;
        let ties = self
            .doorways
            .borrow_mut()
            .entry(t)
            .or_insert_with(|| std::rc::Rc::new(parkan_sim::cells::doorways(&building.mesh)))
            .clone();
        let doors = self.buildings.iter().find(|b| b.target == t && b.part == 0);
        let door_shut = |node: usize| {
            let held = doors
                .into_iter()
                .flat_map(|b| &b.doors)
                .flat_map(|d| d.item.channels.iter().zip(&d.item.now));
            let mut values =
                held.filter(|(c, _)| usize::try_from(c.node).ok() == Some(node)).map(|(_, &v)| v);
            // The filing's switch word 2 leaves a door's item holding 0 (docs/24, "Walking into a
            // building"), where an item not yet stepped here keeps the parser's −1.
            let shut = values.next().is_some_and(|v| v <= 0.0);
            let whole = building
                .life
                .as_ref()
                .and_then(|l| l.nodes.get(node))
                .is_none_or(|l| l.block() == 0 && !l.hidden());
            shut && whole
        };
        let shut =
            |b: usize| ties.get(b).is_some_and(|ns| !ns.is_empty() && ns.iter().all(|&n| door_shut(n)));
        let mut drawn = vec![parkan_sim::cells::drawn(building, eye, far, inside, &shut)];
        for part in &target.parts[1..] {
            let hung = part.host.and_then(|(p, n)| drawn.get(p)?.get(n).copied()).unwrap_or(true);
            drawn.push(vec![hung; part.mesh.nodes.len()]);
        }
        Some(drawn)
    }

    /// Every building whose node 0 died this frame becomes a shell (docs/26, "Hit points"): its
    /// owner word reads `0xfffe` (`Control.dll:0x10011098`), which is no clan's index and which
    /// nothing writes over (`0x1000f1f0`), so it is **nobody's**. Its clan goes, and with it its
    /// behaviour's takt, which sets its killed flag and returns at once from then on
    /// (`Behavior.dll:0x10004d65`, `0x10004d54`): no repair decision, no production, no radar
    /// and no fire control. Function 52 answers `0xfffe` for it, and the interface passes it over
    /// ([`Play::contacts`], the picks). Its control system goes on, and the shell stays in the
    /// world and in the collision pass: the death path stops for a building before its death time
    /// and its leaving the collision manager (`0x100110ab`).
    fn mark_shells(&mut self) {
        for t in 0..self.battle.combat.targets.len() {
            let building = self.units.get(t).is_some_and(|u| u.kind == KIND_BUILDING);
            if !building || self.shells.contains(&t) || !self.battle.combat.targets[t].marked() {
                continue;
            }
            self.shells.insert(t);
            // The record keeps the clan it held: nothing in `iron3d.dll` writes `0xfffe` into its
            // `+0x24` (docs/27, "What a pod does with a shell").
            if let Some(clan) = self.units[t].clan {
                self.shell_clans.insert(t, clan);
            }
            self.units[t].clan = None;
            let id = self.units[t].logical_id;
            if let Some(p) = self.progression.as_mut() {
                p.progress.destroyed(id);
            }
        }
    }

    /// The wreck's burn switched target `t`'s repair systems off (`Control.dll:0x10012c4e`–
    /// `0x10012c97`: property `0x600` sent 0, `CIS_SWITCHOFF`, to every class-15 device, through
    /// the class's own setter, `0x10022c90`). The hero's and a driven unit's switch is the device's
    /// own word, which the player's key toggles, so it reads off from here until the key is pressed
    /// again. An AI unit's device is its own word too: its device manager sends a state only when
    /// it differs from the last it sent (`Behavior.dll:0x10019a80`, `+0xaf`), so once the unit
    /// recovers its repair stays off until the manager sends again -- off at its next task's
    /// start (`0x10034930`), and on at the first decision after that which asks for it. A
    /// building's device is off while it burns ([`Play::tick_economy`]), and a building has no
    /// dock to recover in.
    fn repair_switched_off(&mut self, t: usize) {
        if t == self.battle.combat.hero_index() {
            self.hero.pilot.switches.repair = false;
        }
        if let Some(d) = self.driving.as_mut().filter(|d| d.target == t) {
            d.pilot.switches.repair = false;
        }
        if let Some((_, robot)) = self.robots.iter_mut().find(|(rt, _)| *rt == t) {
            robot.repair_on = false;
        }
    }

    /// Each control system's life update as it bears on its effects (docs/13, "Critical damage:
    /// block entries 6 and 7"): every effect its load group made reads its owner's life fraction,
    /// property `0x31`, which a time-mode-14 fire runs on (`Effect.dll:0x10005f2d`); and as the
    /// frame's life updates turn the owner critical block entry 6 runs, and as they turn it back
    /// entry 7, each over the condition bytes with byte 14 as it stood before
    /// ([`Play::life_updates`]). A tree's and the hero's switch on the fires their load groups
    /// made switched off -- `tree_flame`, `smoke_fr_01` -- and switch them off again.
    fn critical_damage(&mut self) {
        use parkan_formats::control::COND_CRITICAL;
        use parkan_sim::critical::life_fraction;
        let turns = std::mem::take(&mut self.critical_turns);
        let turned = |t: usize| turns.iter().rev().find(|(x, _)| *x == t).map(|&(_, on)| on);
        let mut switches: Vec<(Owner, bool)> = Vec::new();
        for i in 0..self.building_effects.len() {
            let t = self.building_effects[i].target;
            let Some(target) = self.battle.combat.targets.get(t) else { continue };
            let (total, full) = target.life_totals();
            if full <= 0.0 {
                continue;
            }
            let b = &self.building_effects[i];
            let fraction = life_fraction(total, full);
            for e in &b.effects {
                for instance in self.fx.owned(Owner::Building(t, e.id)) {
                    instance.life = fraction;
                }
            }
            let Some(on) = turned(t) else { continue };
            let mut conditions = [false; CONDITIONS];
            conditions[COND_CRITICAL] = !on;
            let group = if on { &b.critical } else { &b.recovered };
            switches.extend(
                crate::building_fx::switches(group, &conditions)
                    .into_iter()
                    .map(|(id, on)| (Owner::Building(t, crate::building_fx::key(b.part, id)), on)),
            );
        }
        let (total, full) =
            self.hero_lives().fold((0.0f32, 0.0f32), |(t, f), l| (t + l.total(), f + l.full()));
        if full > 0.0 {
            let fraction = life_fraction(total, full);
            for e in &self.chassis_effects {
                for instance in self.fx.owned(Owner::Chassis(e.id)) {
                    instance.life = fraction;
                }
            }
            if let Some(on) = turned(self.battle.combat.hero_index()) {
                let mut conditions = self.ground_conditions();
                conditions[COND_CRITICAL] = !on;
                let entry = if on { ENTRY_CRITICAL } else { ENTRY_RECOVERED };
                let group: Vec<parkan_formats::control::Reference> =
                    self.hero.walker.controller.group(entry).into_iter().cloned().collect();
                switches.extend(
                    crate::building_fx::switches(&group, &conditions)
                        .into_iter()
                        .map(|(id, on)| (Owner::Chassis(id), on)),
                );
            }
        }
        for (owner, on) in switches {
            self.fx.switch(owner, on);
        }
    }

    /// A placed object's load-group effects follow the nodes they hang on. One on a node an item
    /// plays, a door's, a deflector's or a barrel's, reads the item's channel value, as time
    /// modes 4, 16 and 17 read a node's animation value (docs/11, "Effect time t"), and one whose
    /// node is gone or damaged is put out until it is whole ([`Instance::point_lost`]). A unit's
    /// read its speed and its spin over its controller's own two triples (`Effect.dll:0x10005d56`,
    /// `0x10005e2e`), which its dust and its engines run on.
    ///
    /// [`Instance::point_lost`]: parkan_sim::effects::Instance::point_lost
    fn follow_building_effects(&mut self) {
        use crate::fx::Placing;

        let mut places: HashMap<(usize, i32), Placing> = HashMap::new();
        let robots: HashMap<usize, &Robot> = self.robots.iter().map(|(t, r)| (*t, r)).collect();
        for b in &self.building_effects {
            let Some(part) = self.battle.combat.targets.get(b.target).and_then(|t| t.parts.get(b.part))
            else {
                continue;
            };
            let items = self.buildings.iter().find(|d| d.target == b.target);
            let life = part.life.as_ref();
            for e in &b.effects {
                let (Some(frame), Some(node)) = (b.frame(part, e.on), b.node(e.on)) else { continue };
                let timed = e.timed_by.unwrap_or(node);
                let value = items
                    .and_then(|d| d.node_value(b.part, timed))
                    .or_else(|| robots.get(&b.target)?.node_value(b.part, timed))
                    .map(|v| v.clamp(0.0, 1.0));
                let gone = life.and_then(|l| l.nodes.get(node)).is_some_and(|n| n.hidden() || n.flying());
                let damaged = crate::capture::node_value(life, node) != 0;
                places.insert((b.target, e.id), Placing { frame, value, gone, damaged });
            }
        }
        self.fx.follow(|owner, _| match owner {
            Owner::Building(t, id) => places.get(&(t, id)).copied(),
            _ => None,
        });
        let ratio = |v: [f32; 3], top: [f32; 3]| {
            let (v, top) = (Vec3::from_array(v).length(), Vec3::from_array(top).length());
            if top > 0.0 { v / top } else { 0.0 }
        };
        for (owner, instance) in &mut self.fx.instances {
            let Some(robot) = owner.target().and_then(|t| robots.get(&t)) else { continue };
            let (body, frame) = (&robot.walker.body, &robot.walker.controller);
            instance.speed = ratio(body.velocity, frame.triples[TRIPLE_TOP_SPEED]);
            instance.spin = ratio(body.spin, frame.triples[TRIPLE_TURN]);
        }
    }

    /// The sun's draw tells every unit and building when its light crosses 1.1, message 6 with 23
    /// for day and 24 for night (`Terrain.dll:0x1007e77b`–`0x1007e7a0`, `0x1007d7e0`, which walks
    /// the queue's lists 4 and 3), and once at its first draw. The effect manager of each keeps it,
    /// and a lamp's effect time stands at 0 by day (docs/11, "A lamp burns by night"). Only what
    /// stands at the turn hears it, so a building raised by day keeps its lamps lit until the next.
    fn turn_lamps(&mut self) {
        let Some(by_day) = self.weather.as_ref().map(|w| w.by_day(self.hero.time_ms)) else { return };
        if self.sun_told != Some(by_day) {
            self.sun_told = Some(by_day);
            self.daylit.clear();
            if by_day {
                let told = |k: u32| matches!(k, KIND_UNIT | KIND_BUILDING);
                self.daylit.extend((0..self.units.len()).filter(|&t| told(self.units[t].kind)));
            }
        }
        for (owner, instance) in &mut self.fx.instances {
            instance.by_day = owner.target().is_some_and(|t| self.daylit.contains(&t));
        }
    }

    /// What a unit's controller asks of its effects as it goes (docs/13, "A unit's load groups"):
    /// each contact that landed runs its group, and a change of the surface under it runs the
    /// block entry of the new one, 10 plus its id (`Control.dll:0x1001ab39`–`0x1001ab4d`). Action
    /// 10 starts an effect in the record's time mode and 11 lets it fall back into its own; a
    /// wheeled or tracked chassis's `dust_*` are held at time 0 on stone by the first and given
    /// back to its speed on sand and grass by the second (docs/24, "The eleven surface groups
    /// switch the dust").
    fn step_unit_groups(&mut self, now: f64) {
        let mut asks: Vec<(usize, i32, i32, i32)> = Vec::new();
        for r in 0..self.robots.len() {
            let t = self.robots[r].0;
            let landed = std::mem::take(&mut self.robots[r].1.walker.landed);
            if !self.battle.combat.targets.get(t).is_some_and(|x| x.alive) {
                continue;
            }
            let walker = &self.robots[r].1.walker;
            let conditions = self.conditions_on(walker.ground);
            let surface = conditions[..SURFACES].iter().position(|&on| on);
            let mut groups = Vec::new();
            if let Some(state) = walker.controller.states.get(walker.machine.current) {
                for c in landed {
                    if let Some(contact) = state.contacts.get(c).filter(|c| c.group >= 0) {
                        groups.push(walker.controller.group_at(contact.group));
                    }
                }
            }
            if surface.is_some() && self.unit_surfaces.get(&t).copied() != surface {
                groups.push(walker.controller.group(ENTRY_SURFACES + surface.unwrap_or(0)));
            }
            for group in groups {
                for x in run_group(&group, &conditions) {
                    asks.push((t, x.action(), x.values[4], x.values[5]));
                }
            }
            if let Some(s) = surface {
                self.unit_surfaces.insert(t, s);
            }
        }
        for (t, action, id, mode) in asks {
            self.ask_effect(Owner::Building(t, id), action, mode, now);
        }
    }

    /// One record of a group run on the effects `owner` holds: 10, 11, 18 or 19.
    fn ask_effect(&mut self, owner: Owner, action: i32, mode: i32, now: f64) {
        match action {
            ACT_START_EFFECT => self.fx.restart(owner, now, u32::try_from(mode).ok()),
            ACT_RESTART_EFFECT => self.fx.back_to_own(owner),
            ACT_EFFECT_ON => self.fx.switch(owner, true),
            ACT_EFFECT_OFF => self.fx.switch(owner, false),
            _ => {}
        }
    }

    /// Each fitted gun's effects (docs/29, "What a shot plays"): its load group's, created and
    /// started the first time the gun is seen, follow their control points or their node, and a
    /// time-mode-4 one reads the value of the barrel channel that plays its node, so a cannon's flash and
    /// its report run through each stroke; as a barrel starts its stroke the gun's shot group
    /// runs. A deleted unit's go with it (`World3D.dll!KillGameObject`).
    fn follow_gun_effects(&mut self, now: f64) {
        let Play { robots, emplacements, fx, units, battle, gun_effects_made, .. } = self;
        // A gun built into a turret or a body runs its shot group on the effects that part's own
        // load group made: an animal's `sht_anl_03` and `_04` is started and let fall at once.
        let mut asks: Vec<(Owner, i32, i32)> = Vec::new();
        for (t, robot) in robots.iter_mut().chain(emplacements.iter_mut()) {
            let t = *t;
            if units.get(t).is_some_and(|u| u.deleted) || battle.combat.targets.get(t).is_none() {
                if robot.gun_parts.iter().flatten().any(|f| f.running) {
                    fx.retain(|o, _| !matches!(o, Owner::Gun(x, _, _) | Owner::Shot(x, _) if *x == t));
                    robot.gun_parts.iter_mut().flatten().for_each(|f| f.running = false);
                }
                continue;
            }
            for g in 0..robot.guns.len() {
                let strokes = std::mem::take(&mut robot.guns[g].stroked).len();
                let Some(Some(fitted)) = robot.gun_parts.get(g) else {
                    if strokes > 0 {
                        asks.extend(robot.built_in_shot(g).into_iter().map(|(action, id, mode)| {
                            (Owner::Building(t, crate::building_fx::key(robot.turret_part, id)), action, mode)
                        }));
                    }
                    continue;
                };
                // An effect whose points or node the gun's part does not carry is not made.
                let frame = |e: &crate::robot::GunEffect| robot.fitted_frame(g, e.on);
                if !fitted.running {
                    // An effect runs in its own mode from its making, and a laser's report is in
                    // mode 1, once through. The game makes a mission's before its first frame,
                    // behind the loading screen, where that run is over before anything is heard:
                    // no recording has one as its mission starts.
                    let made = if *gun_effects_made { now } else { now - GUN_EFFECTS_MADE_BEFORE_MS };
                    for e in &fitted.effects {
                        if let Some(frame) = frame(e) {
                            fx.start(Owner::Gun(t, g, e.id), &e.name, frame, 1.0, made, None);
                        }
                    }
                    for &(id, mode) in &fitted.starts {
                        fx.restart(Owner::Gun(t, g, id), now, mode);
                    }
                }
                for e in &fitted.effects {
                    let value = robot.guns[g]
                        .barrels
                        .iter()
                        .find(|b| fitted.channels.get(b.channel).is_some_and(|c| c.node == e.node))
                        .map_or(0.0, |b| b.value(robot.time_ms));
                    let Some(frame) = frame(e) else { continue };
                    for instance in fx.owned(Owner::Gun(t, g, e.id)) {
                        instance.frame = frame;
                        instance.value = value;
                    }
                }
                for _ in 0..strokes {
                    for act in &fitted.shot {
                        match act {
                            crate::robot::ShotAct::Create(e) => {
                                if let Some(frame) = frame(e) {
                                    fx.start(Owner::Shot(t, g), &e.name, frame, 1.0, now, None);
                                }
                            }
                            &crate::robot::ShotAct::Start((id, mode)) => {
                                fx.restart(Owner::Gun(t, g, id), now, mode)
                            }
                        }
                    }
                }
                if let Some(Some(fitted)) = robot.gun_parts.get_mut(g) {
                    fitted.running = true;
                }
            }
        }
        *gun_effects_made = true;
        for g in &mut self.hero.guns {
            g.stroked.clear();
        }
        for (owner, action, mode) in asks {
            self.ask_effect(owner, action, mode, now);
        }
    }

    /// Load the mission's weather from its directory's `sky.ske` and `sky.wea`, and the
    /// effects its lightning plays, so their looks resolve with the rest
    /// ([`Play::draw_rounds`]).
    pub fn load_weather(&mut self, mission_dir: &Path) {
        self.weather = crate::weather::Weather::load(mission_dir);
        for effect in self.weather.as_ref().map(|w| w.bolt_effects()).unwrap_or_default() {
            self.fx.template(&effect);
        }
    }

    /// The lightning's update (`Terrain.dll:0x10071cb0`): a strike puts its effect at a point
    /// drawn over the map's box, [`BOLT_HEIGHT`] ÷ 2 above the ground there, in a frame 40 ×
    /// 40 × 600 that is mirrored across one time in two, started in time mode 1 and switched
    /// on (`0x10071d70`). The object keeps one instance of the effect, so the last strike's
    /// goes as this one's is made. It calls nothing else: a bolt hurts nothing. The flash is
    /// the effect's own light, which the effects' lights carry like any other (docs/11, "What
    /// a light does to a surface").
    ///
    /// The ground is [`Ground::strike_floor`]'s: the face nearest the map box's floor of
    /// everything standing at the point, which over a lake is the bed. Where nothing answers,
    /// the game's query leaves its record's height unwritten; no point of the shipped
    /// landscapes lacks a face (0 of 118800 lattice points, docs/10, "Lightning"), and here the
    /// box's floor stands for it.
    fn lightning(&mut self, now_ms: f64) {
        let (lo, hi) = self.ground.bounds();
        let Some((strike, effect)) = self.weather.as_mut().and_then(|w| w.strike(now_ms, lo, hi)) else {
            return;
        };
        let ground =
            self.ground.strike_floor(strike.x, strike.y).unwrap_or_else(|| self.ground.world_box().0.z);
        let across = if strike.mirrored { -Vec3::Y } else { Vec3::Y };
        let frame = Frame {
            origin: Vec3::new(strike.x, strike.y, ground + BOLT_HEIGHT * 0.5),
            axes: [Vec3::X * BOLT_WIDTH, across * BOLT_WIDTH, Vec3::Z * BOLT_HEIGHT],
            points: true,
        };
        self.fx.remove(Owner::Lightning);
        self.fx.start(Owner::Lightning, &effect, frame, 1.0, now_ms, Some(parkan_formats::fxid::TIME_ONCE));
    }

    /// This frame's rain and snow through `view`, updated to now as the game's draw updates
    /// them (docs/10, "The weather").
    pub fn weather_specks(&mut self, view: &parkan_sim::weather::View) -> Vec<crate::weather::Drawn> {
        let now = self.hero.time_ms;
        self.weather.as_mut().map(|w| w.specks(now, view)).unwrap_or_default()
    }

    /// The rain's background sound and its volume in decibels, while it rains.
    pub fn rain_sound(&self) -> Option<(String, f32)> {
        self.weather.as_ref().and_then(|w| w.rain_sound(self.hero.time_ms))
    }

    /// Load the mission's progression from `mission_dir`: its player clan's script, its
    /// messages and objectives, and the designs its `mission.cfg` prebuilds.
    pub fn load_progression(&mut self, game: &Path, mission_dir: &Path, mission: &Mission) -> Result<()> {
        self.training = mission_dir
            .parent()
            .and_then(|c| c.file_name())
            .is_some_and(|c| c.to_string_lossy().eq_ignore_ascii_case(TRAINING_CAMPAIGN));
        let level = self.level.unwrap_or_else(|| settings::game_level(game));
        self.progression = Some(Progression::load(game, mission_dir, mission, self.hero.object, level)?);
        crate::factory::prebuild(self, game, mission_dir).context("the prebuilt designs")?;
        // What the clans' `Init` handlers ordered: Mission 03's enemy patrol shut down.
        self.deliver_orders();
        self.run_console();
        Ok(())
    }

    /// Stand the hero `distance` from target `target` on level ground, facing it: the first of
    /// sixteen places about it, from `around` radians, whose ground is no more than 9 below the
    /// target's. False where there is none.
    pub fn stand_facing(&mut self, target: usize, distance: f32, around: f32) -> bool {
        let Some(at_target) = self.battle.combat.targets.get(target).map(|t| t.position) else {
            return false;
        };
        let Some(at) = (0..16)
            .map(|k| around + k as f32 * std::f32::consts::TAU / 16.0)
            .map(|a| at_target + Vec3::new(a.cos(), a.sin(), 0.0) * distance)
            .find(|p| self.ground.below(p.x, p.y, 1000.0).is_some_and(|h| h.point.z > at_target.z - 9.0))
        else {
            return false;
        };
        let facing = (at_target - at).with_z(0.0).normalize();
        self.place_hero(Vec3::new(at.x, at.y, at_target.z + 20.0), (-facing.x).atan2(facing.y));
        true
    }

    /// Stand the hero on the highest ground or building floor at (x, y), turned to `yaw`.
    /// False where there is none.
    pub fn stand_at(&mut self, x: f32, y: f32, yaw: f32) -> bool {
        self.stand_below(x, y, 10_000.0, yaw)
    }

    /// Stand the hero on the highest ground or building floor at (x, y) at or below `top`,
    /// turned to `yaw`: a buried room under the landscape, as a main teleport's chamber.
    pub fn stand_below(&mut self, x: f32, y: f32, top: f32, yaw: f32) -> bool {
        let Some(hit) = self.ground.below(x, y, top) else { return false };
        self.place_hero(Vec3::new(x, y, hit.point.z + 2.0), yaw);
        true
    }

    /// Stand the hero on the control pod of the building that is target `t`, from above its
    /// centre. False when it has none.
    pub fn stand_on_pod(&mut self, t: usize) -> bool {
        let Some(b) = self.buildings.iter().find(|b| b.target == t) else { return false };
        let Some(part) = self.battle.combat.targets.get(t).and_then(|x| x.parts.get(b.part)) else {
            return false;
        };
        let Some(centre) = b.pod_centre(part) else { return false };
        let heights = b.zone_heights(part);
        let yaw = self.hero.walker.body.yaw;
        self.place_hero(centre + Vec3::Z * 4.0, yaw);
        // A pod room whose floor stands higher over the node's centre, as the main teleport's
        // does, is stood on from under the top of the zone's box.
        if let Some((low, high)) = heights
            && !(low..high).contains(&self.hero.collision_centre().z)
            && let Some(hit) = self.ground.below(centre.x, centre.y, high - 0.5)
        {
            self.place_hero(Vec3::new(centre.x, centre.y, hit.point.z + 2.0), yaw);
        }
        true
    }

    fn place_hero(&mut self, at: Vec3, yaw: f32) {
        let w = &mut self.hero.walker;
        w.put(at);
        w.body.yaw = yaw;
        w.follow_ground(&self.ground);
        w.from = (w.body.position, w.body.yaw);
        w.from_heading = w.body.yaw;
        // The battle strikes the hero where it now stands.
        self.pose_hero();
    }

    /// Whether clan `other` is hostile to the player's: another clan, not nature's, toward
    /// which the player's clan's relation word is 0 (`iron3d.dll:0x10039440`).
    pub fn hostile(&self, other: Option<i64>) -> bool {
        self.hostile_to(Some(self.player_clan), other)
    }

    /// Clan `us`'s relation word towards clan `other`, as the loader filed it.
    pub fn word(&self, us: i64, other: i64) -> Option<u32> {
        let (us, other) = (usize::try_from(us).ok()?, usize::try_from(other).ok()?);
        self.relations.get(us)?.get(other).copied()
    }

    /// Whether clan `other` is hostile to clan `us`, by `us`'s relation word toward it.
    pub fn hostile_to(&self, us: Option<i64>, other: Option<i64>) -> bool {
        let Some(us) = us else { return false };
        let Some(other) = other.filter(|&c| c != us) else { return false };
        let Some(them) = self.clan(other) else { return false };
        them.kind != CLAN_NATURE && self.word(us, other) == Some(RELATION_HOSTILE)
    }

    /// Whether a unit of clan `us` takes clan `other`'s objects as hostile, the behaviour's
    /// own test (`Behavior.dll:0x1000d460`, docs/31, "Where a search looks"): never its own
    /// clan; nothing for a neutral clan's unit and everything for a nature clan's; otherwise
    /// the relation word.
    pub fn behaviour_hostile(&self, us: Option<i64>, other: Option<i64>) -> bool {
        let Some(us) = us else { return false };
        let Some(other) = other.filter(|&c| c != us) else { return false };
        match self.clan(us).map(|c| c.kind) {
            Some(CLAN_NEUTRAL) | None => false,
            Some(CLAN_NATURE) => true,
            _ => self.word(us, other) == Some(RELATION_HOSTILE),
        }
    }

    /// Whether clan `other` is an ally of clan `us`, by `us`'s relation word toward it, which a
    /// dock asks before it charges an occupant (`Behavior.dll:0x10019318`).
    pub fn allied_to(&self, us: Option<i64>, other: Option<i64>) -> bool {
        let Some(us) = us else { return false };
        let Some(other) = other.filter(|&c| c != us) else { return false };
        self.word(us, other) == Some(RELATION_ALLIED)
    }

    /// Whether robot `t` has lost its leave to be ordered, behaviour flag `0x800`. Its unit takt
    /// (slot 56, `Behavior.dll:0x10005110`) keeps the flag: set while the live forward top speed
    /// it copies is at least 0.5 m/s and above its triple 2's forward (`0x100051e9`), cleared
    /// once that fails (`0x100052b0`). The constructor sets it (`0x10003c95`), so a robot whose
    /// unit takt does not run keeps it: the hero, whose takt bit is forced off; a bot the player
    /// drives at auto-driver level 0 (`iron3d.dll:0x10074ff0`); and a neutral clan's, which runs
    /// no takt at all (`Behavior.dll:0x10005070`; docs/26, "When the decision runs").
    fn leave_lost(&self, t: usize) -> bool {
        let Some((_, robot)) = self.robots.iter().find(|(rt, _)| *rt == t) else { return false };
        let Some(unit) = self.units.get(t) else { return false };
        let driven = self.driving.as_ref().is_some_and(|d| d.target == t) && robot.auto_driver == 0;
        if unit.type_word == ROBOT_HERO || driven || !self.thinks(unit.clan) {
            return false;
        }
        let (top, floor) = (robot.walker.limits.top_speed[1], robot.walker.controller.triples[1][1]);
        top < LEAVE_SPEED || top <= floor
    }

    /// Whether clan `clan`'s objects run their behaviour: every clan's but a neutral one's,
    /// which runs no radar, takt or fire control (`Behavior.dll:0x10005070`, docs/31, "Which
    /// objects run a behaviour").
    pub fn thinks(&self, clan: Option<i64>) -> bool {
        clan.and_then(|c| self.clan(c)).is_some_and(|c| c.kind != CLAN_NEUTRAL)
    }

    /// The colour the game marks an object of clan `clan` in, seen by the player's clan
    /// (`iron3d.dll:0x10065440`, docs/25, "How the game colours what it marks"): the
    /// player's own light blue, a nature clan yellow, a neutral clan grey whatever its
    /// words, then by the marked clan's word towards the player's: 1 magenta, 2 cyan, 0
    /// red, any other yellow.
    pub fn mark_colour(&self, clan: Option<i64>) -> [u8; 3] {
        let Some(clan) = clan else { return MARK_OTHER };
        if clan == self.player_clan {
            return MARK_OWN;
        }
        let Some(them) = self.clan(clan) else { return MARK_OTHER };
        match them.kind {
            CLAN_NATURE => MARK_NATURE,
            CLAN_NEUTRAL => MARK_NEUTRAL_CLAN,
            _ => match self.word(clan, self.player_clan) {
                Some(RELATION_NEUTRAL) => MARK_NEUTRAL,
                Some(RELATION_ALLIED) => MARK_ALLIED,
                Some(RELATION_HOSTILE) => MARK_HOSTILE,
                _ => MARK_OTHER,
            },
        }
    }

    fn clan(&self, clan: i64) -> Option<&Clan> {
        usize::try_from(clan).ok().and_then(|c| self.clans.get(c))
    }

    /// What the target list knows of every target.
    ///
    /// Trees and rocks are never among the contacts: the list asks its radar for world classes
    /// 3 and 4, buildings and units, alone (mask `0x18`, `iron3d.dll:0x10090bd9`), and a
    /// `STAT` agent is class 10 (`AniMesh.dll:0x1000317f`-`0x100031c5`; docs/25, "The player's
    /// target").
    pub fn contacts(&self) -> Vec<Contact> {
        let signatures = self.signatures();
        self.battle
            .combat
            .targets
            .iter()
            .zip(&self.units)
            .enumerate()
            .map(|(i, (t, u))| {
                let friend = u.clan == Some(self.player_clan);
                Contact {
                    // Scenery alone is weighed by nobody, and is never a contact anyway.
                    signature: signatures.get(&i).copied().unwrap_or([0.0; 3]),
                    position: t.position,
                    centre: t.centre,
                    radius: t.radius,
                    // An object whose owner word reads `0xfffe` is never detected (docs/25,
                    // "A scan is a sphere, a falloff and three tests"), nor listed.
                    alive: t.alive && !t.marked() && !matches!(u.kind, KIND_VEGETATION | KIND_ROCK),
                    building: u.kind == KIND_BUILDING,
                    hostile: self.hostile(u.clan),
                    friend,
                    unlisted: (friend && u.type_word == ROBOT_HERO)
                        || u.type_word == BUILDING_BRIDGE
                        || u.type_word == BUILDING_RUINE,
                }
            })
            .collect()
    }

    /// What every robot, emplacement, building and dummy gives away now, by target (docs/25,
    /// "What a target gives away").
    ///
    /// A building's is weighed through its agent (docs/25, "Who the rule hides"). Its other two
    /// are left at 0: they come of a power tick openparkan runs for a building's site, not its
    /// device list, and its mass alone, 75.8 million kg at the least, shows it to all but
    /// 1.3 × 10⁻⁷ of a radar part's range, so neither could show it a millimetre further. A
    /// dummy asks for nothing standing, its one device an engine, so its mass is all it gives.
    fn signatures(&self) -> HashMap<usize, [f32; 3]> {
        let life_of = |t: usize| {
            let target = self.battle.combat.targets.get(t);
            move |p: usize, n: usize| {
                node_share(target.and_then(|x| x.parts.get(p)).and_then(|x| x.life.as_ref()), n)
            }
        };
        let machines = self.robots.iter().chain(&self.emplacements).map(|(t, r)| {
            let life = life_of(*t);
            let shield = detect_shield_share(r.power.as_ref(), life);
            (*t, r.heft.signature(life, r.power.as_ref(), shield))
        });
        let weighed = self.weights.iter().map(|(&t, heft)| (t, heft.signature(life_of(t), None, 0.0)));
        machines.chain(weighed).collect()
    }

    /// A new target: `TARGET_SELECTED`, and the guided guns take it (`0x10090a70`).
    fn target_changed(&mut self) {
        let current = self.targets.current;
        self.gunner_mut().relink(current);
        if let Some(s) = self.progression.as_ref().and_then(|p| p.sound(TARGET_SELECTED)) {
            self.says.push(Say::Sound(s));
        }
    }

    fn say_sound(&mut self, name: &str, voice: bool) {
        if let Some(s) = self.progression.as_ref().and_then(|p| p.sound(name)) {
            self.says.push(if voice { Say::Voice(s) } else { Say::Sound(s) });
        }
    }

    /// The target lists' takts on the player's clan's own machines: every live unit's record
    /// runs its list's takt every pass (`iron3d.dll:0x1007d7c8` → `0x1007572d`), every
    /// building's too (`0x100333fc`), of which only a bunker and a tower carry a radar; and each
    /// adds what it lists to its clan's (`0x10090da8`). The hero's goes on aboard a bot, from
    /// where its own control has set its object down by then ([`Play::hero_set_down`]): the
    /// records' walk comes after the calculation and before the frame's write (`0x1005eaae`).
    ///
    /// STAND-IN: docs/35-hud.md#the-panel-in-the-cockpit--read-and-seen -- a unit its AI runs is
    /// asked by two callers for two class masks, and each ask throws the other's answer away
    /// (`Control.dll:0x100243c9`), so its list is also made again at the AI's own asks, every
    /// 0.45 to 1.9 s by the game's random stream: here every list holds its 750 ms out.
    fn hear(&mut self) {
        let now = self.hero.time_ms;
        let hero = self.battle.combat.hero_index();
        let mut heard = std::mem::take(&mut self.heard);
        let mut asked: Vec<(usize, Vec3, &parkan_sim::targeting::Radar)> = self
            .robots
            .iter()
            .chain(&self.emplacements)
            .filter(|(t, _)| {
                self.units[*t].clan == Some(self.player_clan)
                    && self.battle.combat.targets.get(*t).is_some_and(|x| x.alive)
            })
            .map(|(t, r)| (*t, r.walker.body.position, &r.radar))
            .collect();
        if !self.hero_dead() {
            asked.push((hero, self.hero_set_down(), &self.hero.radar));
        }
        heard.retain(|t, _| asked.iter().any(|(a, ..)| a == t));
        // The world is only gathered for a tick that scans it.
        let due = asked.iter().any(|(t, ..)| heard.get(t).is_none_or(|h| h.due(now)));
        let world = if due { self.radar_world() } else { Vec::new() };
        for (t, at, radar) in asked {
            heard.entry(t).or_default().takt(now, radar, at, t, &world);
        }
        self.heard = heard;
    }

    /// The target list's takt on the hero, and the neutral units that make themselves its
    /// target (`iron3d.dll:0x100757ad`). A dead hero has none: its unit record's takt returns at
    /// once for the owner word `0xfffe` (`0x100756a8`).
    fn update_targets(&mut self) {
        let driven = self.driven_target();
        if driven.is_none() && self.hero_dead() {
            return;
        }
        let mut world = self.contacts();
        if let Some(c) = driven.and_then(|t| world.get_mut(t)) {
            // The driven bot is not its own contact.
            c.alive = false;
        }
        let unit = self.driven().walker.body.position;
        let range = self.driven().radar.range;
        let now = self.hero.time_ms;
        let radar = match driven
            .and_then(|t| self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(rt, _)| *rt == t))
        {
            Some((_, robot)) => &mut robot.radar,
            None => &mut self.hero.radar,
        };
        let contacts = radar.scan(now, unit, &world).to_vec();
        let changes = self.targets.takt(unit, range, &contacts, &world);
        if changes.target {
            self.target_changed();
        }
        if changes.enemy_detected {
            self.say_sound(VOICE_ENEMY_DETECTED, true);
        }
        for (i, seen) in world.iter().enumerate() {
            let u = &self.units[i];
            let neutral = u.clan.and_then(|c| self.clan(c)).is_some_and(|c| c.kind == CLAN_NEUTRAL);
            if u.announced || !neutral || u.kind != KIND_UNIT || !seen.alive {
                continue;
            }
            if seen.position.truncate().distance(unit.truncate()) <= range {
                self.units[i].announced = true;
                if self.targets.set(Some(i)) {
                    self.target_changed();
                }
                if let Some(text) =
                    self.progression.as_ref().and_then(|p| p.strings.get(&STRING_VACANT_VEHICLE))
                {
                    self.says.push(Say::Text(crate::progress::Sender::System, text.clone()));
                }
                self.say_sound(VOICE_UNIT_DETECTED, true);
            }
        }
        // The player's target is handed with part 0 (`iron3d.dll:0x10091b0e`), and the gate
        // measures to that node's own sphere's centre (`Control.dll:0x1002a8c0`).
        let point = self
            .targets
            .current
            .filter(|&t| world.get(t).is_some())
            .and_then(|t| self.battle.combat.target(t))
            .map(|x| x.slot_sphere(PLAYERS_PART).map_or(x.aim, |(centre, _)| centre));
        self.gunner_mut().target_point = point;
    }

    /// One of `iron3d.dll`'s commands (`0x10071cd0`), the player looking from `view`.
    /// Returns whether it was one this answers.
    ///
    /// The right button's ray starts the driven unit's record's `+0x98` along the view's
    /// middle ([`Play::record_bound`], `0x1009135e`), and its first choice keeps the record's
    /// `+0x94` clear of the unit, its node sphere's radius (`0x100917a2`; docs/25, "The
    /// player's target").
    pub fn command(&mut self, command: &str, view: &View) -> bool {
        let world = self.contacts();
        // Every pick is on the unit the player drives, its place and its sensor range
        // (docs/25, "Each takt, on the unit the player drives"), so a bot taken by telepresence
        // or boarded picks with its own list, not with the hero's where it stands.
        let unit = self.driven().walker.body.position;
        let changed = match command {
            CMD_JAMES_SELECT_TARGET => self.targets.select_next(),
            CMD_JAMES_SELECT_ENEMY => self.targets.select_nearest(unit, &world, |c| c.hostile),
            CMD_JAMES_SELECT_FRIEND => self.targets.select_nearest(unit, &world, |c| c.friend),
            CMD_JAMES_AIM_TARGET => {
                let driven = self.driven();
                let (start, margin, range) = (driven.cylinder, driven.bound.1, driven.radar.range);
                self.targets.aim(unit, view.eye, view.look, start, margin, range, &world, |c, r| {
                    on_screen(view.view_proj, c, r)
                })
            }
            CMD_ENTER_STATE => {
                self.enter_or_board();
                false
            }
            // `0x10075fc0`, only with mode 1 or 2 at the front (`0x1007263f`-`0x10072648`): the
            // driven unit's record steps its level 0, 1, 2 and round, and the unit is taken again
            // at the new level (`0x10074ff0` with 1). On foot nothing steps.
            parkan_formats::controls::CMD_JAMES_AUTO_DRIVER => {
                if matches!(self.mode(), Mode::Driving(_))
                    && let Some(t) = self.driving.as_ref().map(|d| d.target)
                    && let Some(r) = self.robots.iter().position(|(rt, _)| *rt == t)
                {
                    let robot = &mut self.robots[r].1;
                    robot.auto_driver = (robot.auto_driver + 1) % 3;
                    let raised = robot.auto_driver == 1;
                    if robot.auto_driver != 0 {
                        robot.walker.body.command = [0.0; 3];
                    }
                    self.take_as_level(r);
                    if raised {
                        clear_orders(&mut self.robots[r].1);
                        self.escape_on_release(t);
                    }
                }
                false
            }
            // In view states 1 and 6, the driven unit's camera and a tower's in its manual
            // control: the outer camera's view lets Z be (`0x10072428`, docs/30, "The zoom").
            CMD_JAMES_ZOOM_MODE => {
                if !self.outer.on()
                    && matches!(self.mode(), Mode::OnFoot | Mode::Driving(_) | Mode::Manual(_))
                {
                    let robot = self.driven_mut();
                    let widest = robot.rig.camera_values[2];
                    robot.zoom.toggle(widest);
                }
                false
            }
            CMD_JAMES_OUTER_CAMERA => {
                self.press_outer();
                false
            }
            CMD_JAMES_WINGMAN_MENU => {
                self.wingman_menu(view.shift);
                false
            }
            _ => return false,
        };
        if changed {
            self.target_changed();
        }
        true
    }

    /// The wingmen (`iron3d.dll:0x10091f20`, docs/31, "Who can be a wingman"): the robots of
    /// the player's clan on the driven unit's radar, in the radar's order, as indices into
    /// `robots`.
    pub fn wingmen(&self) -> Vec<usize> {
        self.targets
            .listed
            .iter()
            .filter(|&&t| self.units.get(t).is_some_and(|u| u.clan == Some(self.player_clan)))
            .filter_map(|&t| self.robots.iter().position(|(rt, _)| *rt == t))
            .filter(|&r| self.battle.combat.targets.get(self.robots[r].0).is_some_and(|t| t.alive))
            .collect()
    }

    /// The wingmen chosen in the selector, by target. Its choice is by place in the wingman
    /// list (`+0xc`, docs/31, "The selector's three states"), which the list turns into units.
    pub fn chosen_wingmen(&self) -> Vec<usize> {
        let wingmen = self.wingmen();
        self.selector
            .chosen
            .iter()
            .filter_map(|&i| wingmen.get(i))
            .filter_map(|&r| self.robots.get(r).map(|(t, _)| *t))
            .collect()
    }

    /// The hero's current target as the wingman menu's rows test it.
    fn picked(&self) -> Option<Picked> {
        let t = self.targets.current?;
        let u = self.units.get(t)?;
        Some(Picked {
            logic_id: u.logical_id,
            building: u.kind == KIND_BUILDING,
            type_word: u.type_word,
            own_clan: u.clan == Some(self.player_clan),
        })
    }

    /// An ordered unit of size class `class` acknowledges, never with the voice it gave last
    /// (`0x1008e840`, docs/31, "The wingman menu from first person").
    pub fn acknowledge(&mut self, class: u8) {
        let name = format!("{}{}", ACKNOWLEDGEMENTS[self.voice_pick.pick()], orders::voice_suffix(class));
        self.say_sound(&name, true);
    }

    /// A key the window hands the play past a command view's own (`iron3d.dll:0x100a0e30`).
    ///
    /// The game's window routine hands every message to the driven unit's table first
    /// (`World3D.dll`'s `UpdateManualEventsList`, at `0x100a0e6a`, in view states 1, 3 and 6) and
    /// only then to its listeners (`0x100a0eb8`), whose key-down handler gives a digit to the
    /// open wingman selector (`0x100710fa`). Neither takes it back from the other, so a digit
    /// that picks a wingman or an order also runs the table's row for it; on every shipped table
    /// that is `MCMD_SELECT`, whose gate the selector shuts while it is open
    /// ([`Play::selector_moved`]).
    pub fn input_key(&mut self, scan: &str, pressed: bool) {
        if matches!(self.mode(), Mode::OnFoot | Mode::Driving(_) | Mode::Manual(_)) {
            self.key(scan, pressed);
        }
        let digit = scan
            .strip_prefix("SCAN_W_")
            .and_then(|d| d.parse::<usize>().ok())
            .filter(|d| (1..=9).contains(d));
        if let Some(n) = digit
            && pressed
            && self.selector.state != orders::State::Off
        {
            self.wingman_digit(n);
        }
    }

    /// The tilde's 740 to the wingman selector (`iron3d.dll:0x100724fe`, `0x1006db40`), and
    /// Esc's while the menu is up.
    pub fn wingman_menu(&mut self, shift: bool) {
        let (wingmen, was) = (self.wingmen().len(), self.selector.state);
        self.selector.tilde(shift, wingmen);
        self.selector_moved(was);
    }

    /// The selector's state has moved on from `was`. Opening, to picking or ordering, it calls
    /// the driven unit's manual controller (its record's `+0x50`, interface `0x19`) slot 8 with
    /// 0, which shuts its gun selection (`iron3d.dll:0x1006dbee`, `0x1006dc25`); closing, slot 7
    /// with 0, which opens it two input updates on (`0x1006db83`, `0x1006e2b4`).
    fn selector_moved(&mut self, was: orders::State) {
        let now = self.selector.state;
        if now == was {
            return;
        }
        let pilot = match self.driving.as_mut() {
            Some(d) => &mut d.pilot,
            None => &mut self.hero.pilot,
        };
        if now == orders::State::Off {
            pilot.open_selects_soon();
        } else {
            pilot.shut_selects();
        }
    }

    /// A digit key while the selector is open (`iron3d.dll:0x100710fa`); whether it was taken.
    /// Ordering, digit n gives row n to the chosen wingmen, closes the menu and the last one
    /// acknowledges (`0x1006df80`, `0x10079230`, `0x1008e840`).
    pub fn wingman_digit(&mut self, n: usize) -> bool {
        let wingmen = self.wingmen();
        let chosen: Vec<usize> =
            self.selector.chosen.iter().filter_map(|&i| wingmen.get(i).copied()).collect();
        match self.selector.digit(n, wingmen.len()) {
            Digit::Passed => false,
            Digit::Taken => true,
            Digit::Row(row) => {
                let capturers = chosen.iter().all(|&r| matches!(self.robots[r].1.size_class, 1 | 2));
                let target = self.picked();
                if !chosen.is_empty()
                    && orders::enabled(row, target, capturers)
                    && let Some(order) = orders::order_for(row, self.driven_id(), target)
                {
                    for &r in &chosen {
                        self.robots[r].1.order = Some(order);
                        self.robots[r].1.behaviour.order(&order);
                    }
                    self.selector.close();
                    self.selector_moved(orders::State::Ordering);
                    let class = chosen.last().map_or(0, |&r| self.robots[r].1.size_class);
                    self.acknowledge(class);
                }
                true
            }
        }
    }

    /// What the wingman panel shows now (`0x100432f0`, `0x1007aaa0`): a line for every
    /// wingman, with the selector off too, and none without one.
    pub fn panel(&self) -> Option<Panel> {
        let wingmen = self.wingmen();
        if wingmen.is_empty() {
            return None;
        }
        let lines = wingmen
            .iter()
            .enumerate()
            .take(16)
            .map(|(i, &r)| (i + 1, self.robots[r].0, self.selector.chosen.contains(&i)))
            .collect();
        let rows = if self.selector.state == orders::State::Ordering {
            let chosen: Vec<usize> =
                self.selector.chosen.iter().filter_map(|&i| wingmen.get(i).copied()).collect();
            let capturers = chosen.iter().all(|&r| matches!(self.robots[r].1.size_class, 1 | 2));
            orders::ROWS
                .iter()
                .enumerate()
                .map(|(i, row)| (row.string, orders::enabled(i, self.picked(), capturers)))
                .collect()
        } else {
            Vec::new()
        };
        Some(Panel { wingmen: lines, picking: self.selector.state == orders::State::Picking, rows })
    }

    /// `CMD_ENTER_STATE` (`iron3d.dll:0x10071f08`, docs/27): the hero's target, a unit
    /// within 20 across the ground, is captured into the player's clan when its clan is
    /// neutral. Boarding it, and a unit of the player's own, is [`Play::board`]'s.
    pub fn enter(&mut self) -> bool {
        let Some(t) = self.targets.current else { return false };
        let u = &self.units[t];
        let position = self.battle.combat.targets[t].position;
        let neutral = u.clan.and_then(|c| self.clan(c)).is_some_and(|c| c.kind == CLAN_NEUTRAL);
        let near = position.truncate().distance(self.hero.walker.body.position.truncate()) <= CAPTURE_REACH;
        if u.kind != KIND_UNIT || u.type_word & !CAPTURABLE_TYPES != 0 || !near || !neutral {
            return false;
        }
        let logical_id = u.logical_id;
        self.units[t].clan = Some(self.player_clan);
        self.reskinned.push(t);
        self.mindless.push(t);
        if let Some(p) = self.progression.as_mut() {
            p.progress.captured(logical_id, self.player_clan);
        }
        // A unit the hero does not then board answers with its acknowledgement (`0x10072054`).
        if !self.boardable(t)
            && let Some(class) = self.robots.iter().find(|(rt, _)| *rt == t).map(|(_, r)| r.size_class)
        {
            self.acknowledge(class);
        }
        // DEPARTURE: docs/27-ownership.md#a-neutral-unit-is-taken-by-the-hero--read-and-measured
        // -- the game's capture changes only the unit's clan, SuperAI and areal map and gives
        // it no order, so it engages a hostile within 500 on its own; with
        // `capture_standby` it is given Standby, and holds until the player orders it.
        if self.capture_standby
            && let Some((_, robot)) = self.robots.iter_mut().find(|(rt, _)| *rt == t)
        {
            let standby =
                orders::Order { code: orders::STAYGROUND, parameter: 0, target: orders::Target::NotDefined };
            robot.order = Some(standby);
            robot.behaviour.order(&standby);
        }
        true
    }

    /// The materials of every owner whose explosion can play a lump that names none, which it
    /// then wears (docs/11, "Type 10 is a lump of geometry"): list 0 of a target's, the hero's
    /// and a round's own material manager.
    fn preload_owner_materials(&mut self) {
        let mut lists: Vec<Rc<[String]>> = Vec::new();
        for t in 0..self.battle.placed.len() {
            let plays =
                self.battle.placed[t].explosions.iter().flatten().flatten().cloned().collect::<Vec<_>>();
            if plays.iter().any(|e| self.fx.plays_nameless_lump(e)) {
                lists.extend(self.owner_materials(t));
            }
        }
        let hero: Vec<Explosion> = self.hero.blasts.iter().flatten().flatten().cloned().collect();
        if hero.iter().any(|e| self.fx.plays_nameless_lump(e)) {
            lists.extend(self.hero_materials());
        }
        for k in 0..self.battle.combat.kinds.len() {
            let kind = &self.battle.combat.kinds[k];
            let plays: Vec<Explosion> = kind.explosions().cloned().collect();
            if plays.iter().any(|e| self.fx.plays_nameless_lump(e)) {
                lists.extend(self.battle.kinds.get(k).map(|l| l.wear.clone()));
            }
        }
        for list in &lists {
            self.fx.preload_materials(list.iter());
        }
    }

    /// Target `t`'s own materials as its manager's material manager holds them: list 0, its first
    /// part's wear (docs/11, "What an explosion plays").
    fn owner_materials(&self, t: usize) -> Option<Rc<[String]>> {
        self.battle.placed.get(t)?.wears.first().map(|w| w.clone().into())
    }

    /// The hero's own materials, its first part's wear.
    fn hero_materials(&self) -> Option<Rc<[String]>> {
        self.hero.parts.first().map(|p| p.mesh.wear.materials.clone().into())
    }

    /// Nothing is drawn of the play any more: the rounds have no instances, the effects no
    /// looks, and no unit waits to be drawn, for [`Self::draw_rounds`] to start over with other
    /// objects and another store.
    pub fn undraw(&mut self) {
        self.battle.pools.iter_mut().for_each(Vec::clear);
        self.battle.node_pools.iter_mut().for_each(Vec::clear);
        self.fx.forget_looks();
        if let Some(weather) = self.weather.as_mut() {
            weather.looks = [None; 2];
        }
        self.added.clear();
        self.reskinned.clear();
        self.killed.clear();
    }

    /// Give the rounds models and pooled instances among `objects`, and resolve the
    /// effects' looks in `store`.
    pub fn draw_rounds(&mut self, store: &mut TextureStore, objects: &mut Objects) -> Result<()> {
        self.preload_owner_materials();
        self.fx.resolve_looks(store)?;
        if let Some(weather) = self.weather.as_mut() {
            for (i, fall) in [Fall::Snow, Fall::Rain].into_iter().enumerate() {
                if let Some(material) = weather.material(fall).map(str::to_owned) {
                    weather.looks[i] = self.fx.material_look(store, &material).ok();
                }
            }
        }
        self.battle.draw_rounds(&mut self.assembly, store, objects)
    }

    fn turret_frame(&self, e: &TurretEffect) -> Frame {
        let at = |i: usize| self.hero.point(i).unwrap_or((Vec3::ZERO, Vec3::Y));
        Frame::from_points([at(e.points[0]), at(e.points[1]), at(e.points[2])])
    }

    /// The ground's surface id under a strike's face (`Control.dll:0x100114fd`).
    fn surface(&self, face: usize) -> Option<u8> {
        let land = &self.ground.land;
        let name = land.layer1.get(usize::from(land.faces.get(face)?.tex1))?;
        self.materials.get(name).map(|m| m.surface)
    }

    /// The class of the material `round` struck on part `part` of target `target`: an
    /// agent with no outer object answers for its own material, so a strike on a unit
    /// plays the slot for the struck batch's material class (`docs/11-effects.md`, "What
    /// an explosion plays"). Scenery is built by the same agent loader with no outer
    /// object (`docs/22-settings.md`), and answers the same way.
    ///
    /// **A building answers the same way too.** Its agent forwards every query but `0x15`
    /// to the `CBuilding` that aggregates it (`AniMesh.dll:0x10001320`), and `CBuilding`
    /// answers only ids 0, 6, `0x11`, `0x17` and `0x18` itself and hands the rest —
    /// `0xd`, the material manager, among them — straight back to the agent's own table
    /// (`Terrain.dll:0x10057c20`, its default case at `0x10057cf6`;
    /// `AniMesh.dll:0x100012d0`).
    fn struck_class(&self, target: usize, part: usize, round: &Round, point: Vec3) -> Option<u8> {
        self.class_struck_by(target, part, round.previous, point + round.forward * 0.01)
    }

    /// [`Play::struck_class`] for a plain segment: the material class a ray from `p0` to
    /// `p1` strikes on part `part` of `target`, whatever kind of thing that target is.
    pub fn class_struck_by(&self, target: usize, part: usize, p0: Vec3, p1: Vec3) -> Option<u8> {
        let p = self.battle.combat.target(target)?.parts.get(part)?;
        let wear = match self.battle.placed.get(target) {
            Some(placed) => placed.wears.get(part)?,
            None => &self.hero.parts.get(part)?.mesh.wear.materials,
        };
        let name = struck_wear(p, wear, p0, p1)?;
        self.materials.get(name).map(|m| m.surface)
    }

    /// One tick: the hero, then every round that left one of its barrels, then the
    /// battle's frame, then the effects.
    pub fn tick(&mut self, dt_ms: f64, mouse: [f32; 2]) -> Vec<Event> {
        // The game menu pauses the game (`0x100656c0` → `0x1005f620` with 1: the game's `+0xe8`
        // and `World3D`'s game time stopped): the game frame is skipped whole (`0x1005ea7f`).
        if self.mode() == Mode::GameMenu {
            return Vec::new();
        }
        let over = self.over();
        if over {
            self.release_keys();
        }
        let mouse = if over { [0.0; 2] } else { mouse };
        self.sync_sensitivity();
        self.update_targets();
        self.hear();
        self.refresh_present();
        self.cut_areals();
        self.tick_robots(dt_ms, mouse);
        self.tick_dummies(dt_ms);
        self.tend_modes();
        let shots = if self.hero_dead() || self.hero_away() {
            self.hero.time_ms += dt_ms;
            // Out of the world it plays no step, and has none to make up for once it is back.
            if !self.hero_dead() {
                self.hero.robot.walker.machine.stand(dt_ms);
            }
            Vec::new()
        } else {
            // While the player drives a unit or a building's guns, the mouse is theirs and the
            // hero stands with its keys let go (`enter_manual`, the takeover).
            let mouse = if self.driving.is_some() { [0.0; 2] } else { mouse };
            let from = (self.hero.collision_centre(), self.hero.pair_centre());
            let combat = &self.battle.combat;
            let shots = self.hero.tick(dt_ms, mouse, &self.ground, |p, n| node_alive(combat.hero_life(p), n));
            self.hero.relimit(|p, n| node_share(combat.hero_life(p), n));
            self.collide(from);
            self.hero.robot.contact(dt_ms, &self.ground);
            self.footsteps();
            shots
        };
        self.pose_hero();
        let now = self.hero.time_ms;
        if !self.paused {
            self.takt_relations(now);
        }
        // A briefing pauses the units alone, so the buildings' own behaviours go on under it:
        // their doors, their places, their takts (docs/21, "The world meanwhile").
        self.tick_buildings(now);
        self.tick_places(now);
        self.tick_economy(now);
        if !self.paused {
            self.tick_factories(dt_ms);
            self.tick_research(now);
            self.check_research();
        }
        let mut events = std::mem::take(&mut self.pending_events);
        self.read_ground_rates();
        events.extend(self.tick_explosions(now));
        if !self.paused {
            events.extend(self.tick_construction(now));
        }
        let launches = launches(&self.hero.robot, None, &shots, &self.battle, &self.ground);
        self.launch(launches, now);
        self.tick_power();
        self.power_shields();
        self.weigh_lives();
        events.extend(self.life_updates(now));
        events.extend(self.battle.combat.tick((dt_ms / 1000.0) as f32, &self.ground));
        let staged = self.battle.combat.takt_lives(now);
        let crushed = self.kill_hung_on(&staged);
        events.extend(staged);
        events.extend(crushed);
        let hero_index = self.battle.combat.hero_index();
        for e in &events {
            self.effects_for(e, now);
            match *e {
                // A hit naming a building's node opens its door there (docs/24, "A shot opens a
                // door").
                Event::Struck { round, target: Some(t), part, node: Some(n), point } => {
                    let reach = self.battle.combat.kinds.get(round.kind).and_then(|k| k.hit.as_ref());
                    let reach = reach.filter(|x| x.kind == parkan_formats::exp::HIT_AREA).map(|x| x.radius);
                    let targets = &self.battle.combat.targets;
                    crate::buildings::open_shot_doors(
                        &mut self.buildings,
                        targets,
                        (t, part, n),
                        point,
                        reach,
                    );
                }
                Event::KnockedOff { target, part, node } => self.knock_off(target, part, node, now),
                Event::Staged { target, .. }
                | Event::Hidden { target, .. }
                | Event::Restored { target, .. } => self.rebuild_solid(target),
                Event::Killed { target } if target == hero_index => self.hero_lost(),
                Event::Hurt { target, owner } => self.hurt(target, owner),
                Event::ShieldHit { target, point } => self.shield_flash(target, point, now),
                Event::Killed { target } => {
                    self.deaths
                        .push((target, now + self.battle.placed.get(target).map_or(0.0, |p| p.death_ms)));
                }
                Event::Ended { round, end } => self.spend(round, end, now),
                // KillGameObject takes the round's effect manager and every effect on it.
                Event::Deleted { round } => {
                    self.anchors.remove(&round.id);
                }
                Event::Critical { target, on } => self.critical_turns.push((target, on)),
                Event::Burnt { target } => self.repair_switched_off(target),
                _ => {}
            }
        }
        self.mark_shells();
        self.fly(now);
        // `World3D.dll!KillGameObject` once a dead unit's time is up (`Control.dll:0x1000c977`).
        let (due, waiting): (Vec<_>, Vec<_>) = self.deaths.iter().partition(|(_, at)| now >= *at);
        self.deaths = waiting;
        for (target, _) in due {
            self.units[target].deleted = true;
            // A round it fired that is still in the air is worth nothing from here on.
            self.battle.combat.gone.insert(target);
            self.flights.retain(|f| f.target != target);
            // A tree's, a stone's or a unit's load groups go with it, as a building's do
            // (`remove_building`).
            let kind = self.units.get(target).map(|u| u.kind);
            if matches!(kind, Some(KIND_VEGETATION | KIND_ROCK | KIND_UNIT)) {
                self.building_effects.retain(|b| b.target != target);
                self.fx.retain(|o, _| !matches!(o, Owner::Building(t, _) if *t == target));
            }
            self.killed.push(self.battle.placed[target].object);
            // No object answers a deleted unit's id any more: function 52 gives `ERROR`.
            if let (Some(unit), Some(p)) = (self.units.get(target), self.progression.as_mut()) {
                p.progress.deleted(unit.logical_id);
            }
        }
        // Turret effects follow their points and the channels that drive them.
        for i in 0..self.turret_effects.len() {
            let e = self.turret_effects[i].clone();
            let frame = self.turret_frame(&e);
            let value = e.driven_by.and_then(|node| {
                let c = self.hero.rig.channels.iter().position(|c| c.node == node as i32)?;
                self.hero.rig.values.get(c).copied()
            });
            for instance in self.fx.owned(Owner::Turret(e.id)) {
                instance.frame = frame;
                instance.value = value.unwrap_or(0.0);
            }
        }
        self.step_unit_groups(now);
        self.turn_lamps();
        self.follow_building_effects();
        self.critical_damage();
        self.follow_gun_effects(now);
        self.follow_shield_flashes();
        self.tick_views();
        self.look_out();
        // Flight effects follow their rounds. A round whose flight is over stays where it
        // stopped until its `+92` is up, and its effects go with it. Time modes 5–15 read the
        // round's speed over its top speed: the plasma bolt's and the missile's trails. Every
        // manager tick hands the effects the muzzle, carried with the shooter's node 0
        // (`Effect.dll:0x10003e16`), and a bolt starts there.
        let anchors = &mut self.anchors;
        self.spent.retain(|(r, gone)| {
            let stays = now < *gone;
            if !stays {
                anchors.remove(&r.id);
            }
            stays
        });
        let flying = self.battle.combat.rounds.iter().map(|r| {
            let top = self.battle.combat.kinds[r.kind].top_speed;
            (*r, if top > 0.0 { r.velocity.length() / top } else { 0.0 })
        });
        let rounds: Vec<(Round, f32)> = flying.chain(self.spent.iter().map(|(r, _)| (*r, 0.0))).collect();
        for (r, speed) in &rounds {
            let placed: Vec<(i32, Frame)> = self.battle.kinds[r.kind]
                .effects
                .iter()
                .map(|e| (e.id, self.round_frame(r, e.points)))
                .collect();
            let start = self.anchors.get(&r.id).and_then(|&(owner, local)| {
                let at = self.node_zero(owner)?.apply(local);
                Some(Vec3::new(at[0] as f32, at[1] as f32, at[2] as f32))
            });
            for (id, frame) in placed {
                for instance in self.fx.owned(Owner::Round(r.id, id)) {
                    instance.frame = frame;
                    instance.speed = *speed;
                    if let Some(at) = start.filter(|_| instance.takes_target_point()) {
                        instance.start_point = at;
                    }
                }
            }
        }
        self.fx.retain(|o, _| match o {
            Owner::Round(id, _) => rounds.iter().any(|(r, _)| r.id == *id),
            _ => true,
        });
        self.lode_plumes(now);
        self.lightning(now);
        let cues = self.fx.cues(now);
        self.cues.extend(cues);
        // An effect on a building answers the building's world class, 3, and takes the
        // building's arm of the level; trees and stones, which run their load groups as
        // buildings do, answer scenery's 10 with the units, the rounds and the landscape.
        let buildings: Vec<bool> = self.units.iter().map(|u| u.kind == KIND_BUILDING).collect();
        self.fx.set_arms(|owner| owner.target().is_some_and(|t| buildings.get(t).copied().unwrap_or(false)));
        self.fx.tick(now);
        for e in &events {
            if let Event::Killed { target } = e
                && let Some(unit) = self.units.get(*target)
                && let Some(p) = self.progression.as_mut()
            {
                p.progress.destroyed(unit.logical_id);
            }
        }
        // A won or lost mission plays on under its panel (docs/34, "After the outcome"). No
        // `Mission` handler or clan takt runs in the briefing's state 5.
        if !self.paused {
            self.progress();
            self.deliver_orders();
            self.run_console();
        }
        events
    }

    /// A destroyed part knocked off (docs/26, "How a knocked-off part flies"): it and the nodes
    /// it carries fly from where they stand, as the knock-off launches them
    /// (`Control.dll:0x100102a0`):
    ///
    /// - the **push**, `s` = the hit's damage × 0.08 over the mass of the node and what still
    ///   stood under it, held to 1 or more (`0x10010760`, `0x10010405`), m/ms;
    /// - the **velocity**, `s` held to 0.03 along the way from the hit's centre to the middle of
    ///   the box round the node and what stood under it (`0x100103eb`, `0x10010655`);
    /// - the **turn**, about the cross of `u` with that way, `u` the push along the hit's own
    ///   axis for a direct hit and along the way from the hit's centre to the node's origin for a
    ///   blast (`0x1001044c`-`0x100104cf`), its length held to 0.01 rad/ms (`0x100104f5`-
    ///   `0x10010595`); under 1e-4 it does not turn (`0x100105d2`);
    /// - the **pivot**, the box's middle less the node's origin (`0x10010433`).
    fn knock_off(&mut self, target: usize, part: usize, node: usize, now: f64) {
        let Some(t) = self.battle.combat.targets.get(target) else { return };
        let Some(p) = t.parts.get(part) else { return };
        let Some(life) = p.life.as_ref() else { return };
        let Some(launch) = life.launches.iter().find(|l| l.node == node) else { return };
        let mut carried = vec![node];
        let mut k = 0;
        while k < carried.len() {
            let n = carried[k];
            carried.extend((0..life.parents.len()).filter(|&c| life.parents[c] == Some(n)));
            k += 1;
        }
        let centre = flight_box_centre(p, &launch.standing, &life.parents);
        let base = carried.into_iter().map(|n| (n, p.nodes[n])).collect();
        let flight = Flight::launched(target, part, node, now, p.nodes[node], centre, launch);
        self.flights.push(Flight { base, ..flight });
    }

    /// Every flying part moved to `now` (`Control.dll:0x100131da`-`0x100135b6`), the
    /// controller's tick of the unit it came off: it turns by its spin × the milliseconds since it
    /// was last moved; its velocity's z loses the world's gravity × those milliseconds × 1e-6
    /// (`0x100133a2`), and it moves by the velocity so lowered (`0x10013a10`). Its matrix is
    /// the one it left with, turned about the pivot in its own frame and moved in the world's
    /// (`0x10013298`-`0x100133f5`), and the nodes it carries hang off it. Its flight ends at its
    /// end time (`0x10013494`) or once the bottom of its own sphere at its new place is under the
    /// ground [`Ground::flight_floor`] finds (`0x100134c1`-`0x100134d9`). While the unit it came
    /// off is dead, its deletion waits for the last of its parts in the air to come down, and
    /// its controller's `+92` after that (`0x100135bb`-`0x10013607`).
    fn fly(&mut self, now: f64) {
        self.flights.retain(|f| !f.landed);
        for f in &mut self.flights {
            let posed = f.advance(now);
            let flight = posed.compose(&f.origin.invert());
            let Some(part) =
                self.battle.combat.targets.get_mut(f.target).and_then(|t| t.parts.get_mut(f.part))
            else {
                continue;
            };
            for (n, base) in &f.base {
                if let Some(pose) = part.nodes.get_mut(*n) {
                    *pose = flight.compose(base);
                }
            }
            let sphere = part.slot(f.node).and_then(|s| part.mesh.slots.get(usize::from(s))).map(|s| {
                let c =
                    posed.apply([s.sphere[0], s.sphere[1], s.sphere[2]].map(|v| f64::from(v * part.scale)));
                (Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32), s.sphere[3] * part.scale)
            });
            let (centre, radius) =
                sphere.unwrap_or((Vec3::from_array(posed.translation.map(|v| v as f32)), 0.0));
            let grounded = self.ground.flight_floor(centre).is_some_and(|z| centre.z - radius < z);
            if now >= f.end_ms || grounded {
                f.landed = true;
                if let Some(life) = part.life.as_mut() {
                    life.end_flight(f.node, now);
                }
            }
        }
        for (target, at) in &mut self.deaths {
            let delay = self.battle.placed.get(*target).map_or(0.0, |p| p.death_ms);
            let last = self
                .flights
                .iter()
                .filter(|f| f.target == *target && !f.landed)
                .map(|f| f.end_ms)
                .reduce(f64::max);
            if let Some(end) = last {
                *at = at.max(end + delay);
            }
        }
    }

    /// A placed object's faces again, once its nodes' blocks or visibility changed; a robot's
    /// are rebuilt every tick.
    pub(crate) fn rebuild_solid(&mut self, t: usize) {
        if self.robots.iter().any(|(rt, _)| *rt == t) || t >= self.battle.combat.targets.len() {
            return;
        }
        let mut solid = self.building_solid(t);
        if let Some(b) = self.buildings.iter().find(|b| b.target == t) {
            for node in solid.nodes.iter_mut().filter(|n| n.part == b.part) {
                node.open = b.open_door_node(node.node);
            }
        }
        let Some(s) = self.ground.solids.get_mut(t) else { return };
        let solid = Solid { present: s.present, mass: s.mass, ..solid };
        let old = std::mem::replace(s, solid);
        let new = &self.ground.solids[t];
        // What stands on it holds its floor by the face's index, which another node's stage moves.
        if old.nodes.iter().map(|n| &n.faces).ne(new.nodes.iter().map(|n| &n.faces)) {
            let walkers = self.robots.iter_mut().map(|(_, r)| &mut r.walker);
            for w in walkers.chain([&mut self.hero.robot.walker]) {
                let held = w.ground.iter_mut().chain(w.footholds.iter_mut().flatten());
                for (_, f) in held.filter_map(|h| h.solid.as_mut()).filter(|(b, _)| *b == t) {
                    *f = new.face_from(&old, *f).unwrap_or(*f);
                }
            }
        }
    }

    /// Target `t`'s faces, built afresh from its parts as they stand.
    pub fn building_solid(&self, t: usize) -> Solid {
        let target = &self.battle.combat.targets[t];
        let placed = self.battle.placed.get(t);
        let building = placed.is_some_and(|p| p.kind == KIND_BUILDING);
        let materials = &self.materials;
        Solid::from_parts(&target.parts, target.centre, target.radius, building, |part, material| {
            let name = placed?.wears.get(part)?.get(usize::from(material & 0xFF))?;
            materials.get(name).map(|m| (m.surface, m.damage_rate))
        })
    }

    /// Target `t`'s machine: a robot's, or the one a building that carries guns keeps for its
    /// turret ([`Play::emplacements`]).
    pub fn machine(&self, t: usize) -> Option<&Robot> {
        self.robots.iter().chain(&self.emplacements).find(|(rt, _)| *rt == t).map(|(_, r)| r)
    }

    /// Target `t`'s machine, to change.
    pub fn machine_mut(&mut self, t: usize) -> Option<&mut Robot> {
        self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(rt, _)| *rt == t).map(|(_, r)| r)
    }

    /// The mode at the front of the interface's stack.
    pub fn mode(&self) -> Mode {
        self.modes.last().copied().unwrap_or(Mode::OnFoot)
    }

    /// The mode the world is viewed in: the front, or under the game menu the mode below it,
    /// whose view state the menu keeps (`0x100645e0`–`0x10064680` set none but 2 for a
    /// command view, which it was already).
    pub fn view_mode(&self) -> Mode {
        self.modes.iter().rev().copied().find(|m| *m != Mode::GameMenu).unwrap_or(Mode::OnFoot)
    }

    /// `CMD_GAME_MENU` (748, F3, `0x10072359`), the commander column's Game menu button
    /// (`0x10084674`) and Esc on foot: while the mission is played, and not while a building is
    /// being placed (cursor state 8), mode 7 is pushed, or with the menu up the stack is rolled
    /// back, closing it. Into 7 from on foot or a driven unit (`0x100645e0`, `0x10064620`) the
    /// unit's manual controller is switched off and the keyboard cleared; from a command view
    /// (`0x10064650`) only the menu shows. Showing it pauses the game.
    pub fn game_menu(&mut self) -> bool {
        if self.progression.as_ref().is_some_and(|p| p.progress.outcome.is_some())
            || self.commander.ghost.is_some()
        {
            return false;
        }
        if self.mode() == Mode::GameMenu {
            return self.roll_back();
        }
        if matches!(self.mode(), Mode::OnFoot | Mode::Driving(_) | Mode::Manual(_)) {
            self.release_keys();
        }
        self.modes.push(Mode::GameMenu);
        true
    }

    /// What the game frame does to the stack when a mode's unit or building will not bear it
    /// (docs/39, "What the frame rolls back"), in its order:
    ///
    /// 1. A unit's record gone (`0x1007d6e0` → `0x10062830`): its mode at the front is rolled
    ///    back, through any below that names it too.
    /// 2. The bot the hero boarded, gone or its turret's body shot to nothing though the bot goes
    ///    on (`0x1005eab3`-`0x1005eacf`): back to mode 0, through any command view or
    ///    telepresence standing on it, the hero put out beside it untested.
    /// 3. At the frame's end the driven unit, in telepresence and in an HQ's view, once its
    ///    turret's body has no life (`0x1005ecc6`-`0x1005ecdb`): one mode back.
    /// 4. The view's building, in a bunker's view and at a tower's guns
    ///    (`0x1005ece0`-`0x1005ed37`): one mode back once it is building itself, its turret has no
    ///    life, it is destroyed, or it is another clan's.
    ///
    /// DEPARTURE: docs/39-boarding.md#what-the-frame-rolls-back--read -- the game's first step
    /// tests each place of the stack once as it counts, so telepresence beneath its own unit's
    /// command view is passed over as the view above it goes: the front is left naming a record
    /// already freed, no unit driven and the dead HQ's own camera drawn, until Esc. Here both go.
    /// And a right click that drops the selection in a command view clears what steps 3 and 4
    /// ask (`0x1008fbfc`, `0x1008fc45`), which are asked here whether it did or not.
    fn tend_modes(&mut self) {
        // A building's screen opened from telepresence leaves the view's unit the one driven, and
        // front mode 5 is among those its loss rolls back (`0x100755ad`); the unit's own mode
        // below goes with it, as the stack's removal finds it at the front (`0x100628f1`).
        let lost = match self.mode() {
            Mode::Driving(_) | Mode::HqCommand(_) => self.gone(self.mode()),
            Mode::Factory(_) => self.screen_over().is_some_and(|u| self.gone(Mode::Driving(u))),
            _ => false,
        };
        if lost {
            self.roll_back();
        }
        if let Some(t) = self.aboard()
            && !self.component_sound(t)
        {
            self.roll_back_to_foot();
        }
        let holds = match self.mode() {
            Mode::Driving(t) | Mode::HqCommand(t) => self.component_sound(t),
            Mode::Command(b) | Mode::Manual(b) => {
                self.manual_open(b)
                    && !self.building_itself(b)
                    && self.units.get(b).is_some_and(|u| u.clan == Some(self.player_clan))
            }
            _ => true,
        };
        if !holds {
            self.roll_back();
        }
    }

    /// Whether a mode's unit or building is lost: its owner word `0xfffe`.
    fn gone(&self, mode: Mode) -> bool {
        match mode {
            Mode::Driving(t) | Mode::HqCommand(t) | Mode::Command(t) | Mode::Factory(t) | Mode::Manual(t) => {
                !self.battle.combat.targets.get(t).is_some_and(|x| x.alive)
            }
            Mode::OnFoot | Mode::GameMenu => false,
        }
    }

    /// Roll the stack back one mode (`0x10062ff0`), and on past every mode whose unit or
    /// building is gone, the record's byte `+0xc` (`0x10063115`). The bottom mode stays; false
    /// when nothing was rolled back, as when leaving a bot is refused.
    pub fn roll_back(&mut self) -> bool {
        let mut depth = self.modes.len();
        let rolled = self.roll_back_one();
        while self.modes.len() < depth && self.gone(self.mode()) {
            depth = self.modes.len();
            self.roll_back_one();
        }
        rolled
    }

    /// The stack rolled back until mode `at` is its front (`0x10062ce0`), as a push of a mode
    /// already on it does in place of pushing (`0x10062a40`).
    fn roll_back_to(&mut self, at: usize) {
        while self.modes.len() > at + 1 {
            let depth = self.modes.len();
            if !self.roll_back() || self.modes.len() >= depth {
                break;
            }
        }
    }

    /// One mode's own way back: a building's screen gives the hero back to the player.
    fn roll_back_one(&mut self) -> bool {
        if self.modes.len() <= 1 {
            return false;
        }
        match self.mode() {
            // Mode 7 → below (`0x100646b0`, `0x10064700`, `0x10064730`, `0x10064770`): the menu
            // hidden and the game going on; the driven unit's controller back, and the keyboard
            // cleared but into a command view, which clears the left button's press instead.
            Mode::GameMenu => {
                self.modes.pop();
                self.release_keys();
                return true;
            }
            // Telepresence stands above the bottom two places, which only boarding fills: it ends
            // the same whether the unit is driven or was let go by a screen over it.
            Mode::Driving(_) if self.modes.len() > 2 => return self.end_telepresence(),
            Mode::Driving(_) => return self.leave(),
            // Mode 6 → 0 (`0x100640ab`): the tower's guns back to its AI (slot 9, mask `0x20`,
            // 1, and message (6, 7, 0)) and the hero the player's again, where it stood; or
            // 6 → 2 (`0x100643b0`), the unit the guns were opened from taken again at the level
            // its record holds.
            Mode::Manual(_) => {
                self.let_go();
                self.modes.pop();
                self.hero.release_keys();
                self.take_back();
                return true;
            }
            // Mode 5 → 0 (`0x100644b0`): the hero taken back where it stands; or 5 → 2
            // (`0x10064570`), the unit the screen was opened over selected alone and taken again.
            Mode::Factory(_) => {
                self.modes.pop();
                self.hero.release_keys();
                if let Mode::Driving(u) = self.mode()
                    && !self.gone(Mode::Driving(u))
                {
                    self.select_unit_alone(u);
                }
                self.take_back();
                return true;
            }
            // Mode 3 → 1 (`0x10063ad0`): the HQ selected and taken back at auto-driver level 0
            // with the camera let go; 3 → 2 (`0x10063b40`), the same back into the telepresence
            // the view was opened from, at the level its record holds; or 3 → 4 (`0x10064880`,
            // which leaves the selection) and 3 → 3 (`0x10064900`), the command view below.
            Mode::HqCommand(_) => {
                self.modes.pop();
                self.command.leave();
                self.command.release();
                let boarded = self.modes.len() == 2;
                match self.mode() {
                    Mode::Driving(t) => {
                        self.select_unit_alone(t);
                        if boarded && let Some((_, robot)) = self.robots.iter_mut().find(|(rt, _)| *rt == t) {
                            robot.auto_driver = 0;
                        }
                        self.take(t, !boarded);
                    }
                    Mode::Command(b) => {
                        let at = self.battle.combat.targets.get(b).map_or(Vec3::ZERO, |x| x.position);
                        self.command.enter(at);
                    }
                    Mode::HqCommand(h) => {
                        self.select_unit_alone(h);
                        self.ride(h);
                    }
                    _ => {}
                }
                return true;
            }
            // Mode 4 → 0 (`0x10063d60`): the hero is taken back where it stands, the selection
            // cleared, and the camera let go of its bunker; or 4 → 3, back to an HQ's view
            // (`0x100647e0`); or 4 → 2 (`0x10063e90`), back to the unit whose telepresence
            // reached this bunker's pod, selected alone and taken again.
            Mode::Command(_) => {
                self.selected.clear();
                self.command.leave();
                self.command.release();
                self.hero.release_keys();
                self.modes.pop();
                match self.mode() {
                    Mode::HqCommand(h) => {
                        self.select_unit_alone(h);
                        self.ride(h);
                    }
                    Mode::Driving(u) if !self.gone(Mode::Driving(u)) => {
                        self.select_unit_alone(u);
                        self.take_back();
                    }
                    Mode::OnFoot => self.hero_taken(),
                    _ => {}
                }
                return true;
            }
            _ => {}
        }
        self.modes.pop();
        true
    }

    /// Whether the game may be saved: not in the training campaign (`+0xe6`), and only while the
    /// mission is being played, the state word at 4 (F7's two tests, `iron3d.dll:0x1007267f`, the
    /// first of them the game menu's *Save game* too; docs/14, "Quick save and quick load").
    /// Neither the menu nor a command view refuses it. A load asks for the first alone, so it can
    /// be made over the outcome's panel.
    pub fn may_save(&self) -> bool {
        let over = self.progression.as_ref().is_some_and(|p| p.progress.outcome.is_some());
        !self.training && !over
    }

    /// A play that was saved, to be played on from, its interface as the game's load leaves it
    /// (docs/17, "Loading"), with nothing held and the sounds that played started again.
    ///
    /// The one thing the game's save keeps of the stack is the bot the hero boarded from foot: the
    /// unit of its first mode-1 record, by logical id (`iron3d.dll:0x10063130`). Its load reads it
    /// back (`0x10063260`) and, the stack made afresh at mode 0, boards that bot again
    /// (`0x10062bc0` with mode 1, `0x100a357a`). So every other mode goes -- a command view,
    /// telepresence, a building's screen, the game menu, and the cockpit of a unit driven from a
    /// command view -- and a save made in a bunker's command view loads on foot in the bunker, as
    /// the let's play's Part 6 has it, while one made aboard a bot loads aboard it.
    pub fn resumed(mut self) -> Play {
        match self.aboard() {
            Some(t) => {
                self.roll_back_to(1);
                self.board_again(t);
            }
            None => self.roll_back_to_foot(),
        }
        self.release_keys();
        self.fx.sound_anew();
        self
    }

    /// The boarding a load makes (mode 0 → 1, `0x100637c0`, from `0x100a357a`) of bot `t`, which
    /// the hero rides in already: the bot selected alone with `VOICE_SELECTED_B`, for a record the
    /// load has just made is not selected (its constructor clears `+0x80`, `0x1007e271`), and taken
    /// at the auto-driver level such a record starts at, 0 in single play (`0x10074dcf`).
    fn board_again(&mut self, t: usize) {
        if self.aboard() != Some(t) {
            return;
        }
        if let Some((_, robot)) = self.robots.iter_mut().find(|(rt, _)| *rt == t) {
            robot.auto_driver = 0;
        }
        if !self.take(t, false) {
            return;
        }
        self.commander.units = vec![t];
        self.selected.clear();
        self.say_sound(VOICE_SELECTED_B, true);
    }

    /// The hero button (`0x10062ce0` with 0): the stack rolled back to mode 0 a mode at a
    /// time, so from an HQ's view through its cockpit to the hero put down beside it. A step
    /// that is refused, as leaving a bot over a risk area is, stops it there.
    pub fn roll_back_to_foot(&mut self) {
        while self.modes.len() > 1 {
            let depth = self.modes.len();
            if !self.roll_back() || self.modes.len() >= depth {
                break;
            }
        }
    }

    /// Whether target `t` is an HQ unit: a robot whose turret carries the HQ flag (`IsHQ`,
    /// `0x10076f50`, docs/30).
    pub fn is_hq(&self, t: usize) -> bool {
        self.robots.iter().any(|(rt, r)| *rt == t && r.rig.hq)
    }

    /// The unit the hero rides in: the bot boarded from on foot, mode 1 at the bottom of the
    /// stack, whatever command view or telepresence stands on it.
    pub fn aboard(&self) -> Option<usize> {
        match self.modes[..] {
            [Mode::OnFoot, Mode::Driving(t), ..] => Some(t),
            _ => None,
        }
    }

    /// Whether the hero is out of the world: aboard a bot. Only boarding detaches its object
    /// (mode 0 → 1, `0x100637ed`, docs/39, "Boarding"). A unit driven from a command view (mode
    /// 2) or a building's guns (mode 6, docs/27, "What the modes show") leave it standing in
    /// the room where it was, where it can still be struck.
    pub fn hero_away(&self) -> bool {
        self.aboard().is_some()
    }

    /// Where the hero's own behaviour reports it to the routes (docs/39, "What becomes of the
    /// hero"). On foot, or driving a unit from a bunker's view, it is where the hero stands.
    /// Aboard, it is the place the game frame gives the hero's object every frame
    /// (`iron3d.dll:0x1005ead6`–`0x1005eb39`): the boarded bot's world matrix with its y lowered
    /// by the bot record's `+0x94`, its node sphere's radius, whatever command view or
    /// telepresence stands on the bot.
    pub fn hero_place(&self) -> Vec3 {
        match self.aboard().and_then(|t| self.robots.iter().find(|(rt, _)| *rt == t)) {
            Some((_, bot)) => bot.walker.body.position - Vec3::new(0.0, bot.bound.1, 0.0),
            None => self.hero.walker.body.position,
        }
    }

    /// Where the hero's object stands from its own control's tick to the frame's next write,
    /// aboard: the reader that comes in between is the unit records' walk, the hero's own target
    /// list (docs/39, "What else reads the boarded hero's place"). On foot, [`Play::hero_place`].
    ///
    /// Its control is still ticked aboard, still or not (`Control.dll:0x1000bcf0`, gated only by
    /// its 1 ms step and its started byte `+0xe0`), and an object with no parent takes the
    /// parentless placement (`0x1000c27a`-`0x1000c28f` → `0x10018800`): the body is let down along
    /// world up by the mean height of its contact points over the faces the ground search finds
    /// under them (`0x100195a0`), and the object handed the result (`0x100194e7`) with no
    /// `PlaceObjectOnWorldFace`, which waits for a parent (`0x100194f8`). So x and y are the
    /// frame's, and the hero stands on the ground under them, as high over it as its contacts
    /// held it when it boarded.
    pub fn hero_set_down(&self) -> Vec3 {
        let frame = self.hero_place();
        if self.aboard().is_none() {
            return frame;
        }
        let own = self.hero.walker.body.position;
        let height = self.ground.below(own.x, own.y, own.z).map_or(0.0, |g| own.z - g.point.z);
        self.ground
            .below(frame.x, frame.y, frame.z)
            .map_or(frame, |g| Vec3::new(frame.x, frame.y, g.point.z + height))
    }

    /// Whether unit `t` passes the component test (`iron3d.dll:0x10076d30`, docs/39,
    /// "Boarding"): it is still there, and its first class-1 component's node, a fitted
    /// turret's body, has life left.
    fn component_sound(&self, t: usize) -> bool {
        let Some((_, robot)) = self.robots.iter().find(|(rt, _)| *rt == t) else { return false };
        self.battle.combat.targets.get(t).is_some_and(|x| x.alive && turret_alive(robot, x))
    }

    /// The view's own unit (`+0xaec`): the one the player drives, else the one a building's
    /// screen was opened over from telepresence ([`Play::screen_over`]), else the one the hero
    /// rides in, whose place and radar the target list takes.
    pub fn driven_target(&self) -> Option<usize> {
        self.driving.as_ref().map(|d| d.target).or_else(|| self.screen_over()).or_else(|| self.aboard())
    }

    /// The logical id of the view's own unit, its record's `+0x34`: the bot the player drives,
    /// else the hero. It is the id Follow me names (docs/31, "The orders").
    pub fn driven_id(&self) -> i32 {
        self.driven_target().and_then(|t| self.units.get(t)).map_or(self.hero_id, |u| u.logical_id)
    }

    /// Mode 3 with HQ unit `t` pushed: from its cockpit (1 → 3, `0x10063a20`), from
    /// telepresence aboard it (2 → 3), from a bunker's view (4 → 3, `0x100647e0`) or from
    /// another HQ's (3 → 3, `0x10064900`). The HQ is let go to its AI and
    /// selected, and the camera is placed on it facing north and rides with it. A unit that is
    /// not an HQ is refused (`0x10062c2e`).
    ///
    /// An HQ whose view is on the stack already is rolled back to (`0x10062a40`), so Enter in
    /// telepresence begun from the HQ's own view ends the telepresence. Begun from a bunker's,
    /// the view goes on top of it, and Esc comes back to the telepresence (docs/40, "Enter in
    /// telepresence aboard an HQ").
    pub fn enter_hq_command(&mut self, t: usize) -> bool {
        if !self.is_hq(t) || !self.battle.combat.targets.get(t).is_some_and(|x| x.alive) {
            return false;
        }
        if let Some(at) = self.modes.iter().position(|m| *m == Mode::HqCommand(t)) {
            self.roll_back_to(at);
            return true;
        }
        match self.mode() {
            Mode::Driving(d) if d == t => self.let_go(),
            Mode::Command(_) | Mode::HqCommand(_) => {}
            _ => return false,
        }
        self.select_unit_alone(t);
        self.ride(t);
        self.modes.push(Mode::HqCommand(t));
        true
    }

    /// The command camera placed on unit `t` and riding with it from distance 0.
    fn ride(&mut self, t: usize) {
        let (Some(target), Some(reach)) = (self.battle.combat.targets.get(t), self.ride_reach(t)) else {
            return;
        };
        self.command.ride(crate::command::Follow { at: target.position, reach });
    }

    /// How far back the command camera settles from HQ unit `t`: 8 × its record's `+0x98`
    /// (`0x100382e2`, [`Play::record_bound`]), 53.2 m on Mission 04's HQ.
    pub fn ride_reach(&self, t: usize) -> Option<f32> {
        self.machine(t).map(|_| crate::command::REACH_TIMES * self.record_bound(Some(t)))
    }

    /// The float a unit's record keeps at `+0x98` from its bind (`iron3d.dll:0x1007e5c8`-
    /// `0x1007e5d6`), `unit`'s or the hero's: the radius of its agent's bounding cylinder
    /// ([`crate::robot::agent_cylinder`]), half the diagonal of its joined box's end face --
    /// 1.449 m on Mission 01's hero, 6.649 on Mission 04's HQ. Three things read it: the outer
    /// camera stands off by it (`0x10038799`), an HQ's command camera rides 8 of it behind
    /// (`0x100382e2`) and the right button's ray starts it out along the view (`0x1009135e`;
    /// docs/40, "r, the unit record's `+0x98`").
    pub fn record_bound(&self, unit: Option<usize>) -> f32 {
        unit.and_then(|t| self.machine(t)).unwrap_or(&self.hero.robot).cylinder
    }

    /// The hero taken (`0x10074ff0` with 1, mask `0xfff`, word 3), as leaving a bot or a tower
    /// does and as each level does at its start (`0x100a2a3c`, `0x100a355f`, `0x100a3d9d`): its
    /// turret goes to the player and so looks ahead with its pitch value at 0.5, which on its
    /// 1.92 rad channel is 24.4° up ([`parkan_sim::turret::Rig::hand_over`], docs/30).
    fn hero_taken(&mut self) {
        let body = &mut self.hero.robot.walker.body;
        body.lead = self.hero.robot.rig.hand_over(body.lead);
    }

    /// Whoever a building's screen, its guns or another bunker's view hands back to, once it has
    /// been rolled back from: the hero, taken where it stands (5 → 0 and 6 → 0, `0x100644ce`,
    /// `0x10064098`), or the unit driven from a command view, taken again at the level its
    /// record holds (5 → 2, 6 → 2 and 4 → 2, `0x10064593`, `0x100643c9`, `0x10063ee1`).
    fn take_back(&mut self) {
        match self.mode() {
            Mode::OnFoot => self.hero_taken(),
            Mode::Driving(u) if self.modes.len() > 2 && !self.gone(Mode::Driving(u)) => {
                self.take(u, true);
            }
            _ => {}
        }
    }

    /// The driven unit let go (`0x10074ff0` with 0), back to its AI: its held keys dropped and
    /// its command cleared. Its record keeps its level; the Wizard's words go to the AI, the
    /// sensors' among them (`0x10075131`).
    fn let_go(&mut self) {
        if let Some(mut d) = self.driving.take()
            && let Some(robot) = self.machine_mut(d.target)
        {
            let reach = Reach::of(robot.auto_driver, robot.sensors_taken);
            crate::hero::drive_input(robot, &mut d.pilot, true, reach);
            robot.walker.body.command = [0.0; 3];
            robot.sensors_taken = false;
            // Its detection shield and its repair systems keep the state the player left them
            // in, whatever its device manager last sent.
            if let Some(power) = robot.power.as_mut() {
                power.camouflaged = d.pilot.switches.camouflage;
            }
            robot.repair_on = d.pilot.switches.repair;
            let_go(robot);
            // Back to its fire control, which picks its own target; the hero's guns take the
            // player's again.
            robot.relink(None);
            robot.target_point = None;
            let current = self.targets.current;
            self.hero.relink(current);
            // Its movement goes back to the AI where the player had it: the orders go, and on a
            // building the escape comes.
            if !reach.ai_moves() {
                if let Some((_, unit)) = self.robots.iter_mut().find(|(rt, _)| *rt == d.target) {
                    clear_orders(unit);
                }
                self.escape_on_release(d.target);
            }
        }
    }

    /// Unit `t` taken by the player (`0x10074ff0` with 1) at the auto-driver level its record
    /// holds ([`Robot::auto_driver`], `0x10075027`): driven by its own input table's pilot, as
    /// far as the level reaches ([`Reach`]), with every held key let go and its walk cleared;
    /// its turret lock set at level 0 alone. Its repair system keeps the state it had, which
    /// for a unit its AI ran is what its repair decision last sent, and its detection shield
    /// its camouflage. Pushes no mode.
    fn take(&mut self, t: usize, telepresence: bool) -> bool {
        let Some(r) = self.robots.iter().position(|(rt, _)| *rt == t) else { return false };
        let chassis = self.robots[r].1.parts[self.robots[r].1.chassis_part].record.clone();
        let Ok(mut pilot) = crate::hero::Hero::pilot_for(&mut self.assembly, &chassis) else { return false };
        pilot.switches.repair = self.robots[r].1.repair_on;
        pilot.switches.camouflage = self.robots[r].1.power.as_ref().is_some_and(|p| p.camouflaged);
        self.hero.release_keys();
        self.robots[r].1.trail.clear();
        self.take_as_level(r);
        self.driving = Some(Driving { target: t, pilot, fire_held: false, telepresence });
        true
    }

    /// Robot `r` taken at the level its record reads (`0x10074ff0` with 1), as a take and each
    /// step of the level do: its turret lock set at level 0 alone (property 179, `0x100750fd`),
    /// the AI's drive dropped where the player moves it, and its guided guns given the player's
    /// target -- or at level 2, where the fight module aims, their own. A take at level 0 or 1
    /// writes the sensors' words the player's; one at 2 leaves them (`0x100750a2`-`0x100750b9`).
    fn take_as_level(&mut self, r: usize) {
        let current = self.targets.current;
        let robot = &mut self.robots[r].1;
        let level = robot.auto_driver.min(2);
        robot.auto_driver = level;
        if level < 2 {
            robot.sensors_taken = true;
        }
        let reach = Reach::of(level, robot.sensors_taken);
        // Flag `0x10` off: its walker's place is where it stands, at no vertex (`0x10006860`).
        if !reach.ai_moves() {
            robot.walker.drive = None;
            clear_orders(robot);
            robot.trail.put(None);
        }
        take_over(robot, reach == Reach::Whole, !reach.ai_fights());
        robot.fire_target = None;
        robot.relink(if reach.ai_fights() { None } else { current });
    }

    /// The auto-driver level of the unit the player drives, its record's `+0x9c`, which the
    /// indicators show; the hero's is 0, as its bind and the briefing's end leave it
    /// (`0x10074dd2`, `0x1005e7f8`), and nothing steps it on foot.
    pub fn auto_driver(&self) -> u8 {
        self.driving.as_ref().and_then(|d| self.machine(d.target)).map_or(0, |r| r.auto_driver)
    }

    /// What the player's input reaches of the unit it drives ([`Reach`]): the whole hero on
    /// foot.
    pub fn reach(&self) -> Reach {
        self.driving
            .as_ref()
            .and_then(|d| self.machine(d.target))
            .map_or(Reach::Whole, |r| Reach::of(r.auto_driver, r.sensors_taken))
    }

    /// Mode 0 → 4 with the bunker that is target `t` (`0x10063ca0`): the bunker selected, the
    /// hero let go where it stands, the keys cleared, and the camera held around the bunker
    /// and placed over it facing north. A bunker already on the stack is rolled back to
    /// rather than pushed again (`0x10062a40`), which from the telepresence taken in its own
    /// view ends it.
    ///
    /// From telepresence, another bunker's pod (2 → 4, `0x10063f30`, the cell Esc takes back to
    /// the view below): the unit driven let go and the units let go of, the camera held around
    /// this bunker where it stands and not placed over it, so it is seen from where the player
    /// last left the command camera. From a bot boarded on foot the table has no way in.
    pub fn enter_command(&mut self, t: usize) {
        if let Some(at) = self.modes.iter().position(|m| *m == Mode::Command(t)) {
            self.roll_back_to(at);
            return;
        }
        if self.telepresent() {
            self.let_go();
            self.commander.units.clear();
            let at = self.battle.combat.targets.get(t).map_or(Vec3::ZERO, |x| x.position);
            self.command.hold(at);
            self.modes.push(Mode::Command(t));
            return;
        }
        if self.aboard().is_some() && matches!(self.mode(), Mode::Driving(_)) {
            return;
        }
        self.hero.release_keys();
        self.selected.clear();
        self.selected.push(t);
        let at = self.battle.combat.targets.get(t).map_or(Vec3::ZERO, |x| x.position);
        self.command.enter(at);
        self.modes.push(Mode::Command(t));
    }

    /// Whether building `t` can be taken into its manual control (`0x10033e40`, docs/27, "What
    /// `0x10033e40` refuses on a tower"): it still stands, and its first class-1 item, its
    /// turret, has life left. The commander panel's *Manual* button is grey and inert while it
    /// cannot (docs/41, "The building pages, 5 to 8").
    pub fn manual_open(&self, t: usize) -> bool {
        let Some(robot) = self.machine(t) else { return false };
        self.battle.combat.targets.get(t).is_some_and(|x| x.alive && turret_alive(robot, x))
    }

    /// Mode 6 with the tower or bunker that is target `t` (`iron3d.dll:0x10063fd0` from mode 0,
    /// `0x10064310` from telepresence, and the handlers from the command views, 3 and 4;
    /// docs/27, "What the modes show"): its manual control, which a tower's pod opens and the
    /// commander panel's *Manual* button on a bunker's or a tower's row (`0x10086256`, docs/41).
    /// It is refused while the building's first class-1 item, its turret, has no life left
    /// (`0x10033e40`), or once it is destroyed. The outer camera goes off and the hero is handed
    /// back where it stands, its keys let go, or from telepresence the unit driven is let go to
    /// its AI and the units let go of (`0x10064337`, `0x10064349`); the building's guns go to the
    /// player: its Wizard's word for the turret and guns the player's (slot 9, mask `0x20`, 3)
    /// and the take's message (6, 7, 1), so it is driven as a boarded bot is at level 0 (docs/40,
    /// "What a bunker's guns do in command mode"), from the input table the reader falls back to
    /// ([`crate::hero::DEFAULT_TABLE`]). The player's target goes to its guns. Mode 6 goes on top
    /// of the mode it came from, so Esc rolls back to the command view or the telepresence it was
    /// taken from. A building already on the stack is rolled back to. The game menu's cell into
    /// 6 is its way back to the guns it was opened over (`0x10064770`), which the menu's own
    /// rollback is.
    pub fn enter_manual(&mut self, t: usize) -> bool {
        let type_word = self.units.get(t).map_or(0, |u| u.type_word);
        if !TOWERS.contains(&type_word) && !crate::economy::BUNKERS.contains(&type_word) {
            return false;
        }
        if let Some(at) = self.modes.iter().position(|m| *m == Mode::Manual(t)) {
            self.roll_back_to(at);
            return true;
        }
        if !self.manual_open(t) {
            return false;
        }
        let Some(robot) = self.machine(t) else { return false };
        let telepresent = self.telepresent();
        if !telepresent && !matches!(self.mode(), Mode::OnFoot | Mode::Command(_) | Mode::HqCommand(_)) {
            return false;
        }
        let chassis = robot.parts[robot.chassis_part].record.clone();
        let Ok(pilot) = crate::hero::Hero::pilot_for(&mut self.assembly, &chassis) else { return false };
        if telepresent {
            self.commander.units.clear();
            self.let_go();
        }
        self.outer.off();
        self.hero.release_keys();
        let current = self.targets.current;
        let Some(robot) = self.machine_mut(t) else { return false };
        robot.wizard.clear();
        robot.auto_driver = 0;
        robot.sensors_taken = true;
        take_over(robot, true, true);
        robot.fire_target = None;
        robot.relink(current);
        self.driving = Some(Driving { target: t, pilot, fire_held: false, telepresence: false });
        self.modes.push(Mode::Manual(t));
        true
    }

    /// A game command's key going down or up in command mode (`0x10071cd0`, `0x10072740`):
    /// the camera's moves and zoom. True when the command is command mode's.
    pub fn command_key(&mut self, command: &str, down: bool) -> bool {
        use crate::command::Move;
        use parkan_formats::controls::*;
        // The cases test the view state, which the game menu leaves at 2 over a command view
        // (`0x10064650`): its keys still set and clear the camera's flags there.
        if !self.view_mode().commands() {
            return false;
        }
        let key = match command {
            CMD_JAMES_HQ_MOVE_LEFT => Move::Left,
            CMD_JAMES_HQ_MOVE_RIGHT => Move::Right,
            CMD_JAMES_HQ_MOVE_FORWARD => Move::Forward,
            CMD_JAMES_HQ_MOVE_BACKWARD => Move::Backward,
            CMD_JAMES_HQ_MOVE_UP => Move::Up,
            CMD_JAMES_HQ_MOVE_DOWN => Move::Down,
            CMD_JAMES_ZOOM_MODE => {
                if down {
                    self.command.toggle_zoom();
                }
                return true;
            }
            CMD_JAMES_BASE_ROTLEFT | CMD_JAMES_BASE_ROTRIGHT => {
                if down {
                    self.turn_ghost(command == CMD_JAMES_BASE_ROTLEFT);
                }
                return true;
            }
            _ => return false,
        };
        self.command.key(key, down);
        true
    }

    /// Command mode's camera this frame, at `now` real seconds with the cursor against
    /// `edges` (docs/40, "The camera"): held over the highest landscape or building surface,
    /// and in an HQ's view riding with the HQ where it now stands.
    pub fn command_frame(&mut self, now: f64, edges: crate::command::Edges) {
        match self.mode() {
            Mode::HqCommand(t) => {
                if let Some(at) = self.battle.combat.targets.get(t).map(|x| x.position) {
                    self.command.follow_to(at);
                }
            }
            Mode::Command(_) => {}
            _ => return,
        }
        let (_, hi) = self.ground.bounds();
        let ground = &self.ground;
        self.command
            .update(now, edges, hi[0].min(hi[1]), |x, y| ground.below(x, y, 1.0e5).map(|h| h.point.z));
    }

    /// The view's own unit: the bot the player drives or the hero rides in, or the hero.
    pub fn driven(&self) -> &Robot {
        self.driven_target().and_then(|d| self.machine(d)).unwrap_or(&self.hero.robot)
    }

    /// The unit whose guns take the player's target: the target list is the driven unit's, and
    /// `iron3d.dll:0x10091a80` hands its target to that unit's turret — the bot the player
    /// drives, else the hero.
    fn gunner_mut(&mut self) -> &mut Robot {
        let driven = self.driving.as_ref().map(|d| d.target);
        let found = driven
            .and_then(|d| self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(t, _)| *t == d));
        match found {
            Some((_, r)) => r,
            None => &mut self.hero.robot,
        }
    }

    /// The view's own unit, to change.
    fn driven_mut(&mut self) -> &mut Robot {
        let driven = self.driven_target();
        let found = driven
            .and_then(|d| self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(t, _)| *t == d));
        match found {
            Some((_, r)) => r,
            None => &mut self.hero.robot,
        }
    }

    /// The eye the world is drawn from: command mode's camera, the outer camera, or the driven
    /// unit's.
    pub fn eye(&self) -> crate::robot::Eye {
        // View state 4, once the hero is lost, replaces whatever view was up (`0x100a4e50`).
        if let Some(fallen) = self.fallen {
            return fallen;
        }
        let own = self.own_eye();
        if !self.outer_shows() {
            return own;
        }
        // The outer camera's line (mask `0x41a`, `0x208`) meets what a round's (`0x41e`, `0x208`)
        // does but class 2, a `WPNS` agent, which no shipped object is (docs/30, "What the outer
        // camera's line meets"): the ground, and every live target but the unit looked at.
        let unit = self.outer.unit.flatten();
        let meets = |from, to| {
            self.battle
                .combat
                .first_hit(&self.ground, unit, from, to, 0.0)
                .map(|(s, _, _)| (s.point, s.normal))
        };
        self.outer.place(&own, self.record_bound(unit), meets)
    }

    /// The driven unit's own eye, or command mode's camera: what the right button picks along.
    pub fn own_eye(&self) -> crate::robot::Eye {
        if self.view_mode().commands() {
            return self.command.eye();
        }
        self.driven().eye().unwrap_or_else(|| self.hero.eye())
    }

    /// Whether the camera the world is drawn through hangs on a unit, which alone lets a building
    /// count it inside (`Terrain.dll:0x10058ef8`-`0x10058ff9`: its parent, `IGameObject` slot 3,
    /// answering class 4). The cockpit's is a component of its unit (`Control.dll:0x10023910`, made
    /// under the control's object), and the outer camera is attached to the unit it follows
    /// (`iron3d.dll:0x100389c8`). A building's own camera, at a tower's or a bunker's guns, is made
    /// under the building, class 3 (`Control.dll:0x100238c3` tells it so); and the command view's
    /// two and the briefing's are made under the level's `+0xae0` (`iron3d.dll:0x10036db1`,
    /// `0x10031527`), the landscape (`0x100a2327`), class 1 (`Terrain.dll:0x1001f140`), which
    /// nothing moves them from: none of them counts as inside. The briefing's is the caller's to
    /// leave out.
    pub fn camera_on_a_unit(&self) -> bool {
        if self.fallen.is_some() {
            return false;
        }
        if self.outer_shows() {
            return self
                .outer
                .unit
                .flatten()
                .is_none_or(|t| self.units.get(t).is_some_and(|u| u.kind != KIND_BUILDING));
        }
        !matches!(self.view_mode(), Mode::HqCommand(_) | Mode::Command(_) | Mode::Manual(_))
    }

    /// Whether the outer camera makes the view: turned on, in the mode it was turned on in.
    pub fn outer_shows(&self) -> bool {
        self.outer.on() && self.view_mode() == self.outer_mode
    }

    /// Whether the world is drawn through the infrared: the view's flag `0x20`, which the
    /// unit's camera turns on the state rows N sends (`Control.dll:0x10023a00`) and
    /// `CCamera::Render` hands the shader component for the length of its own render
    /// (`Terrain.dll:0x10084514`-`0x1008456a`; docs/10, "The colour filter is the camera's
    /// infrared").
    pub fn infrared(&self) -> bool {
        self.driving.as_ref().map_or(self.hero.pilot.switches, |d| d.pilot.switches).infrared
    }

    /// Whether a camera at `eye` stands in a room of a building, where the rain and the snow
    /// are not drawn: the building's draw asks it of every camera inside its sphere
    /// ([`parkan_sim::solid::in_a_room`]).
    pub fn in_a_room(&self, eye: Vec3) -> bool {
        self.battle.combat.targets.iter().zip(&self.ground.solids).any(|(target, solid)| {
            solid.ground
                && solid.present
                && eye.distance_squared(target.centre) <= target.radius * target.radius
                && parkan_sim::solid::in_a_room(&target.parts, eye)
        })
    }

    /// `CMD_JAMES_OUTER_CAMERA` (`0x10072244`): in modes 0, 1 and 2, on the driven unit
    /// (`0x10038b30`).
    fn press_outer(&mut self) {
        if !matches!(self.mode(), Mode::OnFoot | Mode::Driving(_)) {
            return;
        }
        let unit = self.driven_target();
        let flyer = self.driven().flyer;
        self.outer_mode = self.mode();
        self.outer.press(unit, flyer, self.hero.time_ms);
    }

    /// A game frame's views (`0x1007d6e0`, `0x10038720`): the zoom of every unit of the player's
    /// clan steps, and of every building of it with a camera, a tower's gun (`0x1007db30` →
    /// `0x10033417`); the outer camera moves, or is turned off when its mode is left or its unit
    /// lost, and the mouse filter takes the zoomed multiplier while the view is zoomed
    /// (`0x100a4fc0`).
    ///
    /// STAND-IN: docs/30-turrets.md#not-established -- how often the game frame runs, which
    /// paces the zoom's steps and the outer camera's ease: once a 60 Hz tick.
    fn tick_views(&mut self) {
        let widest = self.hero.rig.camera_values[2];
        self.hero.zoom.step(widest);
        let player = Some(self.player_clan);
        for (t, robot) in self.robots.iter_mut().chain(self.emplacements.iter_mut()) {
            if self.units.get(*t).is_some_and(|u| u.clan == player) {
                let widest = robot.rig.camera_values[2];
                robot.zoom.step(widest);
            }
        }
        if self.outer.on() {
            let lost = self
                .outer
                .unit
                .flatten()
                .is_some_and(|t| !self.battle.combat.targets.get(t).is_some_and(|x| x.alive));
            if self.mode() != self.outer_mode || lost {
                self.outer.off();
            }
            self.outer.update(self.hero.time_ms);
        }
    }

    /// The mouse filter's multiplier, as `0x100a4fc0` hands it on at each change of view: 0.5
    /// while the driven unit's own view is zoomed, else `MOUSE_SENS` × 0.01.
    fn sync_sensitivity(&mut self) {
        let zoomed = !self.outer_shows() && self.driven().zoom.on;
        let s = if zoomed { crate::camera::ZOOMED_SENSITIVITY } else { self.mouse_sensitivity };
        match self.driving.as_mut() {
            Some(d) => d.pilot.sensitivity = s,
            None => self.hero.pilot.sensitivity = s,
        }
    }

    /// A key or button to the unit the player drives.
    pub fn key(&mut self, scan: &str, pressed: bool) {
        if pressed && self.over() {
            return;
        }
        let reach = self.reach();
        match self.driving.as_mut() {
            Some(d) => {
                if let Some((_, robot)) =
                    self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(t, _)| *t == d.target)
                {
                    crate::hero::drive_key(robot, &mut d.pilot, scan, pressed, reach);
                }
            }
            None => self.hero.key(scan, pressed),
        }
    }

    /// Every key and button held on the unit the player drives comes up, as the game lets
    /// them go when its window is left (`stdSetApplicationState`, docs/14, "Leaving the
    /// window lets every key up").
    pub fn release_keys(&mut self) {
        let reach = self.reach();
        match self.driving.as_mut() {
            Some(d) => {
                if let Some((_, robot)) =
                    self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(t, _)| *t == d.target)
                {
                    crate::hero::drive_input(robot, &mut d.pilot, true, reach);
                }
            }
            None => self.hero.release_keys(),
        }
    }

    /// The input update of the unit the player drives.
    pub fn update_input(&mut self) {
        let reach = self.reach();
        match self.driving.as_mut() {
            Some(d) => {
                if let Some((_, robot)) =
                    self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(t, _)| *t == d.target)
                {
                    crate::hero::drive_input(robot, &mut d.pilot, false, reach);
                }
            }
            None => self.hero.update_input(),
        }
    }

    /// Whether Enter boards target `t` (`iron3d.dll:0x10071ff8`, `0x10076d30`, docs/39,
    /// "Boarding"): a unit of the player's clan, of size class 4, whose turret still has life
    /// (the node its first class-1 component names, a fitted turret's body), less than 20 away
    /// across the ground, while the player is on foot.
    pub fn boardable(&self, t: usize) -> bool {
        let Some(u) = self.units.get(t) else { return false };
        let Some((_, robot)) = self.robots.iter().find(|(rt, _)| *rt == t) else { return false };
        let Some(target) = self.battle.combat.targets.get(t) else { return false };
        let turret_alive = turret_alive(robot, target);
        let near = robot.walker.body.position.truncate().distance(self.hero.walker.body.position.truncate())
            < CAPTURE_REACH;
        self.mode() == Mode::OnFoot
            && u.kind == KIND_UNIT
            && u.clan == Some(self.player_clan)
            && robot.size_class == BOARDABLE_SIZE
            && target.alive
            && turret_alive
            && near
    }

    /// Board target `t` (`0x100720e8`): the hero leaves the world, the bot is selected with
    /// `VOICE_SELECTED_B`, the player takes it at the auto-driver level its record holds -- 0
    /// unless a unit page's drive button or the Y key left it another (mode 0 → 1,
    /// `0x100637c0`, writes none) -- with every held key let go, and a flyer taken over asks
    /// for the mission's message 100.
    pub fn board(&mut self, t: usize) -> bool {
        if !self.boardable(t) || !self.take(t, false) {
            return false;
        }
        let flyer = self.robots.iter().any(|(rt, r)| *rt == t && r.flyer);
        self.modes.push(Mode::Driving(t));
        // The bot is selected alone, which lets a building go, and its voice says so unless it
        // was selected already (`0x1007d0a0`).
        let was = self.commander.units.contains(&t);
        self.commander.units = vec![t];
        self.selected.clear();
        if !was {
            self.say_sound(VOICE_SELECTED_B, true);
        }
        if flyer && let Some(p) = self.progression.as_mut() {
            let notices = p.progress.call(parkan_sim::progression::MESSAGE_INFO, MESSAGE_FLYER_TAKEN);
            for n in &notices {
                let says = p.say(n);
                self.says.extend(says);
            }
        }
        true
    }

    /// Telepresence (mode 4 → 2, `0x10063e90`): from command mode the player takes unit `t` at
    /// auto-driver level `level`: the selection is the unit alone, the unit taken with every
    /// held key let go, the camera let go of its bunker, and the unit's view drawn. A unit that
    /// is not the player's, cannot be boarded, or is upgrading is refused (`0x10076d30`).
    /// At level 1 the unit's AI walks it and the player has its turret and guns; at level 2
    /// the AI has it whole and the player rides along ([`Reach`], docs/40, "Telepresence").
    /// The button writes the level into the unit's record before the push (`0x1008495a`), and
    /// the record keeps it once the unit is let go.
    pub fn telepresence(&mut self, t: usize, level: u8) -> bool {
        if !self.mode().commands() || !self.can_take(t) {
            return false;
        }
        if let Some((_, robot)) = self.robots.iter_mut().find(|(rt, _)| *rt == t) {
            robot.auto_driver = level.min(2);
        }
        // Telepresence in it on the stack already, under its own HQ view, is rolled back to
        // (`0x10062a40`), the unit taken at the level just written.
        if let Some(at) = self.modes.iter().skip(2).position(|m| *m == Mode::Driving(t)) {
            self.roll_back_to(at + 2);
            return true;
        }
        if !self.take(t, true) {
            return false;
        }
        self.select_unit_alone(t);
        self.command.leave();
        self.modes.push(Mode::Driving(t));
        true
    }

    /// Whether unit `t` can be taken over from command mode (`0x10076d30`, docs/39): the
    /// player's live unit with a turret whose node lives, not upgrading. Unlike boarding, any
    /// size will do.
    pub fn can_take(&self, t: usize) -> bool {
        let Some(u) = self.units.get(t) else { return false };
        let Some((_, robot)) = self.robots.iter().find(|(rt, _)| *rt == t) else { return false };
        let Some(target) = self.battle.combat.targets.get(t) else { return false };
        u.kind == KIND_UNIT
            && u.clan == Some(self.player_clan)
            && target.alive
            && turret_alive(robot, target)
            && robot.order.is_none_or(|o| o.code != ORDER_UPGRADE)
    }

    /// *Explode!* on unit `t` (`0x10075fa0`): unless one is pending, the press is stamped, and
    /// 0.6 s later the unit's takt kills it ([`Play::tick_explosions`]).
    pub fn explode(&mut self, t: usize) -> bool {
        if self.explode_pending(t) {
            return false;
        }
        self.exploding.push((t, self.hero.time_ms));
        true
    }

    /// Whether unit `t`'s *Explode!* is pending: its button is `_on` and its icon grey
    /// meanwhile (`0x10085890`).
    pub fn explode_pending(&self, t: usize) -> bool {
        self.exploding.iter().any(|&(e, _)| e == t)
    }

    /// Each pending *Explode!* more than 0.6 s old, at the top of its unit record's takt
    /// (`0x100756bf`–`0x100756f6`): the mark cleared and the unit killed through its life
    /// system's slot 7 ([`parkan_sim::combat::Combat::life_kill`]), which refuses an invulnerable
    /// one ([`Play::invulnerable`]).
    /// `getTimer`, which times the 0.6 s, runs on the game's clock (`0x1005cc1d`; docs/35).
    fn tick_explosions(&mut self, now: f64) -> Vec<Event> {
        let (due, waiting): (Vec<_>, Vec<_>) =
            self.exploding.iter().partition(|&&(_, at)| now - at > EXPLODE_DELAY_MS);
        self.exploding = waiting;
        let mut events = Vec::new();
        for (t, _) in due {
            if !self.invulnerable(t) {
                events.extend(self.battle.combat.life_kill(t));
            }
        }
        events
    }

    /// Every unit hanging on a node whose stage changed in this takt, killed through its life
    /// system's slot 7 (docs/26, "What hangs on a node goes with its stage"). A unit standing on
    /// a building's face is the building's child at that face's node: `PlaceObjectOnWorldFace`
    /// attaches it at the face record's node (`Terrain.dll:0x10026314`), which `SetParent` keeps
    /// as its joint (`AniMesh.dll:0x10017560`). Every change of a node's stage in play, a rise or
    /// a fall, asks the object's children for those whose joint is that node and hands each its
    /// kill (`Control.dll:0x100118ac` → `0x10011af0`): node 0 takes the unit's whole life past its
    /// shield and armour (`0x1000eb70`), unless it is invulnerable. So a hull leaving its first
    /// stage kills whoever stands on its interior, whose nodes copy the hull's stage.
    fn kill_hung_on(&mut self, changes: &[Event]) -> Vec<Event> {
        let changed: Vec<(usize, usize, usize)> = changes
            .iter()
            .filter_map(|e| match *e {
                Event::Staged { target, part, node } | Event::Restored { target, part, node } => {
                    Some((target, part, node))
                }
                _ => None,
            })
            .collect();
        if changed.is_empty() {
            return Vec::new();
        }
        let ground = &self.ground;
        let joint = |walker: &parkan_sim::machine::Walker| -> Option<(usize, usize, usize)> {
            let (b, face) = walker.ground?.solid?;
            let node = ground.solids.get(b)?.nodes.iter().find(|n| n.faces.contains(&face))?;
            Some((b, node.part, node.node))
        };
        let hung = |walker: &parkan_sim::machine::Walker| joint(walker).is_some_and(|j| changed.contains(&j));
        let mut doomed: Vec<usize> = self
            .robots
            .iter()
            .filter(|(_, r)| hung(&r.walker))
            .map(|(t, _)| *t)
            .filter(|&t| !self.invulnerable(t))
            .collect();
        if !self.hero_away() && hung(&self.hero.walker) {
            doomed.push(self.battle.combat.hero_index());
        }
        doomed.into_iter().flat_map(|t| self.battle.combat.life_kill(t)).collect()
    }

    /// Mode 2 → 4 (`0x10063f30`): the unit let go, the selection cleared, and the camera held
    /// around its bunker again where the player left it; or 2 → 3 (`0x10063bf0`), the selection
    /// left as it is and the camera placed on the HQ again and pulled back out from it.
    fn end_telepresence(&mut self) -> bool {
        self.let_go();
        if matches!(self.mode(), Mode::Driving(_)) {
            self.modes.pop();
        }
        match self.mode() {
            Mode::Command(b) => {
                self.clear_selection();
                let at = self.battle.combat.targets.get(b).map_or(Vec3::ZERO, |x| x.position);
                self.command.hold(at);
            }
            Mode::HqCommand(h) => self.ride(h),
            _ => {}
        }
        true
    }

    /// Leave the boarded bot (`0x10063350`, `0x100638c0`, docs/39, "Leaving"): the first of
    /// eight places about it, both node spheres' radii out, with landscape under it that is not
    /// water, and for a flyer less than 10 below it, takes the hero 8 above the highest surface
    /// there, heading as [`leave_yaw`] reads. With none, "Risk area! Landing impossible." and the
    /// player stays aboard.
    pub fn leave(&mut self) -> bool {
        let Some(d) = self.driving.as_ref() else { return false };
        let t = d.target;
        let Some((_, robot)) = self.robots.iter().find(|(rt, _)| *rt == t) else { return false };
        let at = robot.walker.body.position;
        let r = robot.bound.1 + self.hero.bound.1;
        let flyer = robot.flyer;
        let place = if self.component_sound(t) {
            (0..LEAVE_PLACES).find_map(|i| {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let p = at + Vec3::new(a.cos(), a.sin(), 0.0) * r;
                let face = self.ground.query(Vec3::new(p.x, p.y, at.z), false)?;
                let land = self.ground.land.faces.get(face.face?)?;
                let wet = land.is_water() || land.flags & FLAGS_LIQUID_BED_BIT != 0;
                if wet || (flyer && at.z - face.point.z >= LEAVE_FLYER_HEIGHT) {
                    return None;
                }
                Some(p)
            })
        } else {
            // A bot the component test refuses -- gone, or its turret's body at no life -- puts
            // the hero at (x − 1, y − 1), untested (`0x100634ad`).
            Some(at - Vec3::new(1.0, 1.0, 0.0))
        };
        let Some(place) = place else {
            if let Some(text) =
                self.progression.as_ref().and_then(|p| p.strings.get(&STRING_RISK_AREA)).cloned()
            {
                self.says.push(Say::Text(crate::progress::Sender::System, text));
            }
            self.say_sound(VOICE_RISK_AREA, true);
            return false;
        };
        let top = self.ground.below(place.x, place.y, 10_000.0).map_or(place.z, |h| h.point.z);
        let yaw = leave_yaw(place, at);
        self.let_go();
        self.hero_taken();
        if let Some(at) = self.modes.iter().rposition(|m| *m == Mode::Driving(t)) {
            self.modes.truncate(at);
        }
        self.hero.walker.body.velocity = [0.0; 3];
        self.place_hero(Vec3::new(place.x, place.y, top + LEAVE_DROP), yaw);
        self.hero.release_keys();
        true
    }

    /// Enter (`CMD_ENTER_STATE`, `0x10071f08`). On foot, a neutral unit is captured and then,
    /// as one of the player's own is, boarded if the hero can board it (`0x100720e8`). Aboard
    /// an HQ, or in telepresence aboard one, it opens the HQ's command view (`0x100720f2`,
    /// `0x10071f43`); aboard any other bot it does nothing.
    fn enter_or_board(&mut self) -> bool {
        match self.mode() {
            Mode::OnFoot => {}
            Mode::Driving(t) => return self.enter_hq_command(t),
            _ => return false,
        }
        let captured = self.enter();
        let Some(t) = self.targets.current else { return captured };
        self.board(t) || captured
    }

    /// Every building's doors and pod for this tick, with the units standing on it (a unit
    /// whose ground is the building's face is its child, docs/24): a door or pod that moved
    /// poses its nodes and rebuilds its faces, and a pod that fires runs the capture.
    fn tick_buildings(&mut self, now: f64) {
        let mut children: Vec<(usize, Standing)> = Vec::new();
        // The hero stays in the world but aboard a bot, which alone detaches its object (mode 0
        // → 1, `0x100637ed`): from a command view, a telepresence, a building's screen or its
        // guns it stands where it stood, on the building it stood on.
        if !self.hero_dead()
            && !self.hero_away()
            && let Some((s, _)) = self.hero.walker.ground.and_then(|h| h.solid)
        {
            children.push((
                s,
                Standing {
                    child: Child::Hero,
                    position: self.hero.walker.body.position,
                    centre: self.hero.collision_centre(),
                    radius: self.hero.collision.1,
                },
            ));
        }
        for (t, robot) in &self.robots {
            if let Some((s, _)) = robot.walker.ground.and_then(|h| h.solid)
                && self.battle.combat.targets.get(*t).is_some_and(|x| x.alive)
            {
                children.push((
                    s,
                    Standing {
                        child: Child::Robot(*t),
                        position: robot.walker.body.position,
                        centre: robot.collision_centre(),
                        radius: robot.collision.1,
                    },
                ));
            }
        }
        let mut moved = Vec::new();
        let mut fired = Vec::new();
        let Play { buildings, emplacements, battle, ground, .. } = self;
        for b in buildings.iter_mut() {
            let standing: Vec<Standing> =
                children.iter().filter(|(s, _)| *s == b.target).map(|(_, c)| *c).collect();
            let Some(target) = battle.combat.targets.get_mut(b.target) else { continue };
            let Some(part) = target.parts.get(b.part) else { continue };
            let phases: Vec<_> = b.doors.iter().map(|d| d.phase).collect();
            let (changed, turned, fire) = b.tick(now, part, &standing);
            let parts = &target.parts;
            let turned =
                turned | b.turn_fitted(now, |p, n| node_alive(parts.get(p).and_then(|x| x.life.as_ref()), n));
            if changed || turned {
                // An emplacement's turret poses itself and everything hanging on it each
                // tick, aimed, and runs before this ([`tick_emplacements`]), so a building
                // leaves those where they are rather than put them back on their socket.
                let robot = emplacements.iter().find(|(t, _)| *t == b.target).map(|(_, r)| r);
                b.pose(&mut target.parts, |p| robot.is_some_and(|r| carried_by_turret(r, p)));
            }
            // A door's and a pod's channels bring the whole solid round, doors open and all; a
            // running item's only move the faces of the nodes it turns. The game's own faces
            // follow them both alike (docs/28, "Every component is stepped").
            if changed || b.doors.iter().map(|d| d.phase).ne(phases) {
                moved.push(b.target);
            } else if turned && let Some(solid) = ground.solids.get_mut(b.target) {
                solid.follow(&target.parts);
            }
            fired.extend(fire);
        }
        for t in moved {
            self.rebuild_solid(t);
        }
        for f in fired {
            self.pod_fired(f);
        }
    }

    /// A pod's firing (`iron3d.dll:0x10061050`): a building of another clan changes owner,
    /// with string 5039 and its voice (`0x100a48a0`); then, for the player's own unit, the
    /// building opens (`0x10062630`): selected, and its screen or its view.
    ///
    /// The clan compared is the building's record's, `+0x24` (`0x100610ad`), and a shell's still
    /// holds the clan it had (docs/27, "What a pod does with a shell"): were its pod to fire, its
    /// old clan's own unit would only open it, and another's take the record, sign and file it
    /// and be told so, while `MBehaviour::Capture` writes the owner word through the setter that
    /// refuses to write over `0xfffe` (`Behavior.dll:0x10008f7b`, `Control.dll:0x1000f1f0`). It
    /// never does: the pod's node copies the fraction of a hull the shell has lost, and its item
    /// does not step ([`crate::buildings::Building::tick`]).
    fn pod_fired(&mut self, fired: Fired) {
        let t = fired.target;
        let taker = match fired.child {
            Child::Hero => Some(self.player_clan),
            Child::Robot(r) => self.units.get(r).and_then(|u| u.clan),
        };
        let Some(taker) = taker else { return };
        let shell = self.shells.contains(&t);
        let owner = if shell { self.shell_clans.get(&t).copied() } else { self.units[t].clan };
        if owner != Some(taker) {
            if shell {
                self.shell_clans.insert(t, taker);
            } else {
                self.units[t].clan = Some(taker);
            }
            self.reskinned.push(t);
            // A plant stops what it was making for its old owner, who gets the mind its start
            // reserved back; `MBehaviour::Capture` empties the order list and the task stack
            // (`Behavior.dll:0x10008f11`, `0x10008f26`), and the new owner's panel opens on its
            // recent projects (*seen*, docs/36, "For an engine").
            if let Some(f) = self.factories.iter_mut().find(|f| f.target == t)
                && f.abort()
                && let Some(old) = owner
            {
                self.release_mind(old);
            }
            // A research centre's queue goes with the same emptying: its tasks are destroyed,
            // and what they researched keeps its progress in the old owner's tree (docs/16, "A
            // centre captured, upgraded or destroyed").
            self.drop_research(t);
            if let Some(p) = self.progression.as_mut() {
                let id = self.units[t].logical_id;
                p.progress.captured(id, taker);
                // The old clan's SuperAI runs `Fort_Captured` for what it has just lost
                // (docs/27, "Teleport out", for the dispatcher): `c2m3e` answers by raising
                // `PBM_BUILDING_INF_CAPTURE` to take it back.
                if let Some(old) = owner {
                    let notices = p.fort_captured(old, id);
                    let says: Vec<Say> = notices.iter().flat_map(|n| p.say(n)).collect();
                    self.says.extend(says);
                }
            }
            let old = owner.and_then(|c| self.clan(c));
            let word = owner.and_then(|c| self.word(c, taker));
            let said =
                crate::capture::announcement(self.player_clan, taker, owner, old.map(|c| c.kind), word);
            if let Some(p) = self.progression.as_ref() {
                if said.text
                    && let Some(text) = p.strings.get(&STRING_BUILDING_CAPTURED)
                {
                    self.says.push(Say::Text(crate::progress::Sender::System, text.clone()));
                }
                self.says.extend(said.voice.and_then(|v| p.sound(v)).map(Say::Voice));
            }
        }
        // The opening acts for the player's own unit: a hero, or a unit whose record carries
        // `+0xa2`, which the player drives at level 0 or 1 (`0x10062687`-`0x100626ab`). Whatever
        // the building's Type, it is **selected alone** first, with its voice unless it was
        // already (`0x1007db80` at `0x100626ba`), so a main teleport is too, though the switch on
        // the Type that follows opens nothing for it (`0x100626f2`, docs/27, "Taking it").
        let driver = match fired.child {
            Child::Hero => None,
            Child::Robot(r) if self.player_drives(r) => Some(r),
            Child::Robot(_) => return,
        };
        if taker != self.player_clan {
            return;
        }
        self.select_building(t);
        let type_word = self.units[t].type_word;
        // A generator, mine, storage or Outpost then selects the unit that took it (`0x10062732`),
        // which a hero refuses (`0x1007d0d4`).
        if SELECTS_ITS_TAKER.contains(&type_word) {
            if let Some(r) = driver {
                self.select_unit_alone(r);
            }
            return;
        }
        // The rest switch the mode (`0x10062bc0`) from the one at the front: the hero's from mode
        // 0, a unit's from telepresence, mode 2, whose row of the table has the same three cells
        // (docs/27, "What the modes show"). Mode 1, a bot boarded on foot, has none of them
        // (`0x10104b18`), and nothing opens over it.
        if driver.is_some() && !self.telepresent() {
            return;
        }
        // A plant's pod opens its screen, and a research centre's the research page
        // (`0x10062756`).
        if type_word == BUILDING_PLANT || type_word == crate::selection::RESEARCH_CENTRE {
            self.open_screen(t);
        } else if BUILDING_BUNKERS.contains(&type_word) {
            self.enter_command(t);
        } else if TOWERS.contains(&type_word) {
            self.enter_manual(t);
        }
    }

    /// Whether unit `t`'s record carries `+0xa2`, which the pod's opening asks
    /// (`iron3d.dll:0x1006268b`): the player drives it, at level 0 or 1. A take sets it at those
    /// levels and clears it at level 2 (`0x100750c9`, `0x10075092`), and letting go clears it
    /// (`0x10075148`; docs/40, "Telepresence: mode 2").
    pub fn player_drives(&self, t: usize) -> bool {
        self.driving.as_ref().is_some_and(|d| d.target == t)
            && self.robots.iter().any(|(rt, r)| *rt == t && r.auto_driver < 2)
    }

    /// Mode 5 with building `t` pushed, its screen: a plant's, the factory screen, or a research
    /// centre's, the research page (docs/27, "What the modes show"). From on foot (`0x10064430`)
    /// the hero is let go where it stands. From telepresence (`0x10064520`) the unit driven is
    /// let go to its AI and stays the view's own unit, as nothing there writes `+0xaec`, so the
    /// screen goes over its view ([`Play::screen_over`]). Either way the outer camera goes off.
    /// From any other mode the table has no way in.
    fn open_screen(&mut self, t: usize) -> bool {
        match self.mode() {
            Mode::OnFoot => self.hero.release_keys(),
            Mode::Driving(_) if self.telepresent() => self.let_go(),
            _ => return false,
        }
        self.outer.off();
        self.modes.push(Mode::Factory(t));
        true
    }

    /// Whether the front of the stack is a unit driven from a command view, mode 2: a
    /// [`Mode::Driving`] above the bottom two places, which only boarding fills.
    fn telepresent(&self) -> bool {
        matches!(self.mode(), Mode::Driving(_)) && self.driving.as_ref().is_some_and(|d| d.telepresence)
    }

    /// The unit a building's screen was opened over from telepresence, the view's own unit
    /// still (`0x10064520` writes no `+0xaec`): the [`Mode::Driving`] under the screen.
    pub fn screen_over(&self) -> Option<usize> {
        match self.modes[..] {
            [_, _, .., Mode::Driving(u), Mode::Factory(_)] => Some(u),
            _ => None,
        }
    }

    /// Clan `clan`'s minds not held: its mission's count less every live robot of the clan
    /// (the hero among them) and every reservation a build's start made that the clan's takt
    /// has not yet swept (docs/23, "The bot limit is the clan's mind count"). Every robot a
    /// mission places takes one as it is made (`iron3d.dll:0x100774d1`,
    /// `ArealMap.dll:0x100152ba`), the hero too, and a unit the hero's Enter took holds none:
    /// `Capture` on a unit takes no mind (`Behavior.dll:0x10009051`), so Mission 04's HQ is
    /// the one of its three that holds none. A build holds its reservation only until the
    /// clan's next takt, which frees every entry naming no object (`ai.dll:0x10006580`), so
    /// Mission 03's figure reads 3 while the first build collects its power and 4 again
    /// from 221.5 s.
    pub fn free_minds(&self, clan: i64) -> usize {
        let minds =
            usize::try_from(clan).ok().and_then(|c| self.clans.get(c)).map_or(0, |c| c.minds as usize);
        let robots = self
            .units
            .iter()
            .zip(&self.battle.combat.targets)
            .enumerate()
            .filter(|(t, (u, target))| {
                u.clan == Some(clan)
                    && u.type_word & CLASS_ROBOT != 0
                    && target.alive
                    && !self.mindless.contains(t)
            })
            .count();
        let hero = usize::from(clan == self.player_clan && !self.hero_dead());
        let reserved = self.reserved.get(&clan).copied().unwrap_or(0);
        minds.saturating_sub(robots + hero + reserved)
    }

    /// Start factory `f`'s shown project, in batch or not, as its panel's buttons do: nothing
    /// without a free mind, and a start reserves one.
    ///
    /// The panel gives the order replacing (`iron3d.dll:0x10087181`) and reads nothing of the
    /// building's sphere, but a factory whose construction sphere runs is headed by order 18,
    /// and `MakeNewOrder` refuses it any other (`Behavior.dll:0x100044ab`-`0x100044dd`): the
    /// panel then clears its file and its batch word (`0x1008718c`-`0x1008722a`).
    pub fn start_factory(&mut self, f: usize, batch: bool) -> bool {
        let Some(t) = self.factories.get(f).map(|f| f.target) else { return false };
        if self.building_itself(t) {
            self.factories[f].batch = false;
            return false;
        }
        let clan = self.units.get(t).and_then(|u| u.clan).unwrap_or(self.player_clan);
        let free = self.free_minds(clan);
        let researched = self.factories[f].shown().is_some_and(|p| self.technology(clan, &p.path));
        let started = self.factories[f].start(batch, free, researched);
        if started {
            self.reserve_mind(clan);
        }
        started
    }

    /// Whether clan `clan`'s tree has researched every part of the design at `path`, which a
    /// factory asks of a paid bot as its build starts (`Behavior.dll:0x1002a11c`): a design
    /// that will not open, or a clan with no tree, has not.
    fn technology(&self, clan: i64, path: &str) -> bool {
        let parts = self.assembly.records(path);
        !parts.is_empty()
            && self.research.catalogue(clan).is_some_and(|c| crate::factory::researched(&c, &parts))
    }

    /// A build of clan `clan` started: it takes a free entry and marks it reserved
    /// (`Behavior.dll:0x1002a348`, and `0x1002a0bb` for a free bot).
    fn reserve_mind(&mut self, clan: i64) {
        *self.reserved.entry(clan).or_default() += 1;
    }

    /// A build of clan `clan` completed (`0x1002a7e5`) or was aborted (`0x10029983`): the
    /// clan's first reserved entry is freed, whichever build reserved it, if the takt has not
    /// freed it already.
    pub(crate) fn release_mind(&mut self, clan: i64) {
        if let Some(n) = self.reserved.get_mut(&clan) {
            *n = n.saturating_sub(1);
        }
    }

    /// A click on the factory screen of the plant that is target `target` (docs/36, "What the
    /// controls do").
    pub fn factory_click(&mut self, target: usize, click: crate::cockpit::factory::Click) {
        use crate::cockpit::factory::Click;
        let clan = self.units.get(target).and_then(|u| u.clan).unwrap_or(self.player_clan);
        let Some(i) = self.factories.iter().position(|f| f.target == target) else { return };
        match click {
            Click::Exit => {
                self.roll_back();
            }
            Click::Build | Click::Batch => {
                let batch = click == Click::Batch;
                if self.factories[i].idle() {
                    self.start_factory(i, batch);
                } else if self.factories[i].stop(batch) {
                    self.release_mind(clan);
                }
            }
            Click::Recent(r) => self.factories[i].selected = Some(r),
            Click::Active => self.factories[i].selected = None,
            // The designer opens from the screen (docs/37), which the cockpit keeps.
            Click::Constructor => {}
        }
    }

    /// Every factory's build whose building's takt is due (docs/16, "How often a building's takt
    /// runs"): a bot that completes appears at its creation vertex, of the factory's clan, and
    /// is given the escape (docs/36, "Production").
    fn tick_factories(&mut self, dt_ms: f64) {
        for f in 0..self.factories.len() {
            // The build takes what the distribution brought, and asks the next step for its
            // request (docs/23, "Ore reaches the factory"); it draws `Use_Power` while its
            // power is still to collect.
            let t = self.factories[f].target;
            let dt = match self.economy.site(t) {
                Some(site) if site.takt_due => site.takt_dt,
                Some(_) => continue,
                None => (dt_ms / 1000.0) as f32,
            };
            let mut held = self.economy.held(t);
            let project = self.factories[f].takt(dt, &mut held);
            let request = self.factories[f].build.as_ref().map_or(0.0, |b| b.request);
            self.economy.ore.insert(t, (held, request));
            let drawing = self.factories[f].drawing_power();
            if let Some(site) = self.economy.site_mut(t) {
                site.usage = if drawing { site.use_power } else { 0.0 };
            }
            let Some(project) = project else { continue };
            let factory = &self.factories[f];
            let t = factory.target;
            let clan = self.units[t].clan.unwrap_or(self.player_clan);
            let place = factory.creation.as_ref().and_then(|v| {
                let part = self.battle.combat.targets.get(t)?.parts.first()?;
                crate::factory::vertex_world(v, part)
            });
            let Some(at) = place.or_else(|| self.battle.combat.targets.get(t).map(|x| x.position)) else {
                continue;
            };
            // The completion frees the clan's first reserved entry and the bot then claims a
            // free one; with none free it is not made at all ("No free Mind...
            // CreateObjectFromScheme failed", `Behavior.dll:0x1001d4a6`), and the build is
            // over all the same.
            self.release_mind(clan);
            let made = if self.free_minds(clan) > 0 { self.spawn(&project, clan, at, 0.0) } else { None };
            if let Some(unit) = made {
                // The bot is made at the factory's creation vertex, inside it (docs/36, "The
                // bot appears"), and the creator hands its walker that vertex for its place
                // (variable 0x801, `Behavior.dll:0x1001e153`, docs/31, "The escape"), so the
                // escape's walk starts along the hall way. Without it the escape's straight
                // line would run into a wall.
                let creation = self.factories[f].creation;
                let vertex = self
                    .hall_way_points(t)
                    .and_then(|(h, _)| h.vertices.iter().position(|v| Some(*v) == creation));
                if let Some((_, robot)) = self.robots.iter_mut().find(|(rt, _)| *rt == unit) {
                    robot.trail.put(vertex.filter(|_| place.is_some()).map(|v| (t, v)));
                    let leave = orders::Order {
                        code: orders::LEAVE,
                        parameter: 0,
                        target: orders::Target::NotDefined,
                    };
                    robot.order = Some(leave);
                    robot.behaviour.order(&leave);
                }
                if clan == self.player_clan
                    && let Some(v) = self.progression.as_ref().and_then(|p| p.sound(VOICE_UNIT_READY))
                {
                    self.says.push(Say::Voice(v));
                }
            }
            let free = self.free_minds(clan);
            let researched = self.technology(clan, &project.path);
            let factory = &mut self.factories[f];
            // A batch starts the design it has just made again, whatever the panel shows.
            let restarted = factory.batch && {
                factory.batch = false;
                factory.start_project(project, true, free, researched)
            };
            factory.settle();
            if restarted {
                self.reserve_mind(clan);
            }
            self.next_in_queue(f, clan);
        }
    }

    /// The next order on an idle factory's list (`Behavior.dll:0x10034930`): one its start
    /// refuses is over at once, and the one behind it starts (docs/23, "retry, drop or queue").
    fn next_in_queue(&mut self, f: usize, clan: i64) {
        while self.factories[f].idle() && !self.factories[f].queue.is_empty() {
            let project = self.factories[f].queue.remove(0);
            let free = self.free_minds(clan);
            let researched = self.technology(clan, &project.path);
            if self.factories[f].start_project(project, false, free, researched) {
                self.reserve_mind(clan);
            }
        }
    }

    /// The factory screen of the plant that is target `target` opens, from its pod or on the
    /// commander's page 5: it shows the unit in production, when there is one.
    pub fn show_production(&mut self, target: usize) {
        if let Some(f) = self.factories.iter_mut().find(|f| f.target == target) {
            f.show_production();
        }
    }

    /// Make a unit of `project`'s design for clan `clan` at `at`, turned to `yaw`
    /// (`CreateObjectFromScheme`, `Behavior.dll:0x1001d180`): a new target, robot, clan
    /// unit and name, joining its clan's list. Its target, or none when its design does not
    /// load as a robot.
    pub fn spawn(&mut self, project: &Project, clan: i64, at: Vec3, yaw: f32) -> Option<usize> {
        self.make_unit(&project.path, Some(&project.name), project.type_word, clan, at, yaw, None)
    }

    /// Make the unit at `path` of `type_word` for clan `clan` at `at`, turned to `yaw`: a new
    /// target, robot, clan unit and name. `name` is a design's, numbered by its clan as a built
    /// bot is; without one the unit takes its file's name, as a placed unit with none does.
    /// `logical_id` is the id its clan's list has it under already; without one it takes the
    /// next and joins the list.
    #[allow(clippy::too_many_arguments)]
    fn make_unit(
        &mut self,
        path: &str,
        name: Option<&str>,
        type_word: u32,
        clan: i64,
        at: Vec3,
        yaw: f32,
        logical_id: Option<i32>,
    ) -> Option<usize> {
        let filed = logical_id.is_some();
        let logical_id = logical_id.unwrap_or_else(|| {
            crate::progress::next_ids(self.units.iter().map(|u| u.logical_id).chain([self.hero_id])).0
        });
        let property = |name: &str, value: Value| mission::Property {
            name: name.to_owned(),
            kind: 0,
            value,
            minimum: value,
            maximum: value,
        };
        let placed = mission::Object {
            kind: KIND_UNIT,
            path: path.to_owned(),
            unknown_q: 0,
            logical_id,
            position: at.to_array(),
            pad: [0; 2],
            rotation: yaw,
            scale: [1.0; 3],
            name: String::new(),
            tail: (0, 0, 0, 0),
            properties: vec![
                property("ClanID", Value::Int(clan as i32)),
                property("Type", Value::Int(type_word as i32)),
            ],
        };
        let index = SPAWNED_OBJECTS + self.spawned;
        let mut robot = Robot::load_placed(&mut self.assembly, &placed, index).ok().flatten()?;
        let t = self.battle.add(
            &mut self.assembly,
            &self.clans,
            &placed,
            index,
            Some(self.player_clan),
            self.ratio,
        )?;
        robot.arm(&mut self.battle, &mut self.assembly);
        for k in &self.battle.kinds {
            for e in &k.effects {
                self.fx.template(&e.name);
            }
        }
        for kind in &self.battle.combat.kinds {
            for e in kind.explosions() {
                self.fx.preload_explosion(e);
            }
        }
        self.fx.preload_shields(&self.battle.combat);
        let profiles = gamedir::resolve(&self.assembly.game, parkan_formats::profiles::ARCHIVE)
            .and_then(|p| parkan_formats::nres::Archive::open(&p).ok());
        let designation =
            crate::robot::designation(&mut self.assembly, profiles.as_ref(), KIND_UNIT, &placed.path);
        // A built bot is numbered by its clan: one more than the units the clan had named,
        // the hero among them (`0x10075d50`, docs/38, "The name").
        let named = self.units.iter().filter(|u| u.named_clan == Some(clan) && u.kind == KIND_UNIT).count()
            + 1
            + usize::from(clan == self.player_clan);
        let name = match name {
            Some(design) => design.replacen("-X ", &format!("-{named} "), 1),
            None => file_name(path).to_owned(),
        };
        self.enrol(
            t,
            Unit {
                clan: Some(clan),
                named_clan: Some(clan),
                type_word,
                logical_id,
                kind: KIND_UNIT,
                announced: false,
                designation,
                name,
                path: placed.path.clone(),
                deleted: false,
            },
        );
        self.robots.push((t, robot));
        for b in BuildingEffects::of_placed(&mut self.assembly, KIND_UNIT, &placed.path, t) {
            self.start_load_group(&b, self.hero.time_ms);
            self.building_effects.push(b);
        }
        if !filed && let Some(p) = self.progression.as_mut() {
            p.progress.join(logical_id, clan, type_word, at, self.hero.time_ms);
        }
        Some(t)
    }

    /// Target `t`, which [`Battle::add`] has just made in play, is `unit`: its record and its
    /// faces, which with the battle's own are all that is kept for every target, and its place
    /// among those the drawing has yet to take up.
    pub(crate) fn enrol(&mut self, t: usize, unit: Unit) {
        debug_assert_eq!((t, t), (self.units.len(), self.ground.solids.len()));
        let target = &self.battle.combat.targets[t];
        let building = unit.kind == KIND_BUILDING;
        let solid = Solid::from_parts(&target.parts, target.centre, target.radius, building, |_, _| None);
        self.ground.solids.push(solid);
        self.units.push(unit);
        self.spawned += 1;
        self.added.push(t);
    }

    /// Whether target `t`'s object is gone from the world (`World3D.dll!KillGameObject`): a dead
    /// unit's once its time is up, a building's once it is taken away.
    pub fn deleted(&self, t: usize) -> bool {
        self.units.get(t).is_some_and(|u| u.deleted)
    }

    /// The ground's rate a machine's ground contact reads (docs/24, "Holding the body on
    /// the ground", step 5): a face's material's, when the body sphere touches the ground
    /// point; a liquid bed's, when the water over it lies less than r below the sphere's
    /// centre. `None` when nothing is read, and the machine keeps the rate it had.
    fn ground_rate(&self, walker: &Walker) -> Option<f32> {
        let hit = walker.ground?;
        let centre = walker.sphere_centre();
        let r = walker.radius;
        match (hit.face, hit.solid) {
            (Some(f), _) => {
                let land = &self.ground.land;
                let face = land.faces.get(f)?;
                let read = if face.flags & FLAGS_LIQUID_BED_BIT != 0 {
                    self.ground.water(centre.x, centre.y, centre.z).is_some_and(|z| centre.z - z < r)
                } else {
                    touching(hit.point, centre, r)
                };
                let name = land.layer1.get(usize::from(face.tex1))?;
                read.then(|| self.materials.get(name).map(|m| m.damage_rate)).flatten()
            }
            (None, Some((s, f))) => touching(hit.point, centre, r)
                .then(|| self.ground.solids.get(s)?.faces.get(f).map(|face| face.damage_rate))
                .flatten(),
            _ => None,
        }
    }

    /// What every unit's ground contact reads this frame (docs/24, "Water and lava beds kill"):
    /// the rate its life update spends next. A machine touching no face keeps the last it read.
    fn read_ground_rates(&mut self) {
        for r in 0..self.robots.len() {
            if let Some(rate) = self.ground_rate(&self.robots[r].1.walker) {
                self.robots[r].1.ground_damage.read(rate);
            }
        }
        if let Some(rate) = self.ground_rate(&self.hero.walker) {
            self.hero.ground_damage.read(rate);
        }
    }

    /// Every control system's life update that is due ([`parkan_sim::combat::Combat::life_updates`],
    /// docs/13, "The life update, read through"): a unit's ground loss, the critical test and the
    /// wreck's burn. The hero out of the world runs none, as its power tick spends nothing. A dead
    /// one runs its own as any object does: the control tick asks after no death on its way there,
    /// and only at its end holds the death time against the clock (`Control.dll:0x1000c7f5`,
    /// `0x1000c93f`).
    ///
    /// STAND-IN: docs/13-control.md#critical-damage-block-entries-6-and-7--read-and-measured -- the
    /// game runs a control system's life update and its power tick one after the other on one clock
    /// (`Control.dll:0x1000c7f5`, `0x1000c7fd`); here each keeps a clock of its own at the same pace,
    /// and both run at every tick for the unit the player looks out of ([`Play::look_out`]).
    fn life_updates(&mut self, now: f64) -> Vec<Event> {
        let hero = self.battle.combat.hero_index();
        let mut rates = vec![0.0f32; hero + 1];
        for (t, robot) in &self.robots {
            if let Some(r) = rates.get_mut(*t) {
                *r = robot.ground_damage.rate;
            }
        }
        rates[hero] = self.hero.ground_damage.rate;
        let away = self.hero_away();
        let still: Vec<bool> =
            (0..=hero).map(|t| if t == hero { away } else { self.invulnerable(t) }).collect();
        let ground = |t: usize| rates.get(t).copied().unwrap_or(0.0);
        let invulnerable = |t: usize| still.get(t).copied().unwrap_or(false);
        self.battle.combat.life_updates(now, self.paused, &ground, &invulnerable)
    }

    /// The unit the world is drawn through the first-person view of: the hero on foot, the bot
    /// the player drives or rides in telepresence, or the tower or bunker at whose guns they sit
    /// (mode 6), whose camera is one of the building's own. None through the outer camera, a
    /// command view, a building's screen, the briefing's camera or the one over a fallen hero
    /// (docs/28, "When the picture moves between steps").
    pub fn looked_out_of(&self) -> Option<usize> {
        if self.paused || self.fallen.is_some() || self.outer_shows() {
            return None;
        }
        match self.view_mode() {
            Mode::OnFoot => (!self.hero_dead() && !self.hero_away()).then(|| self.battle.combat.hero_index()),
            Mode::Driving(t) | Mode::Manual(t) => Some(t),
            _ => None,
        }
    }

    /// The frame's draw through that view: the unit's render sets its control's `+0xd4` to 100
    /// (`AniMesh.dll:0x1001505a`; a building's, `Terrain.dll:0x10058e3f`), so its life update and
    /// its power tick run at every tick from the next on, and for 100 ticks after the view
    /// leaves it ([`parkan_sim::critical::LifeUpdate::looked_out_of`]). The draw follows the
    /// game frame's tick, so it is done here at the tick's end.
    fn look_out(&mut self) {
        let Some(t) = self.looked_out_of() else { return };
        if let Some(target) = self.battle.combat.target_mut(t) {
            target.life_update.looked_out_of();
        }
    }

    /// The loss of the player's clan's hero fails the mission (`iron3d.dll:0x10075619`), and
    /// the world is drawn from then on from the level's second camera placed over where the
    /// hero stood (`0x10075612` → `0x100a4e50`, view state 4): [`Play::fallen_eye`].
    fn hero_lost(&mut self) {
        self.fallen = Some(self.fallen_eye());
        if let Some(p) = self.progression.as_mut()
            && p.progress.fail()
        {
            let says = p.say(&Notice::MissionFailed);
            self.says.extend(says);
        }
    }

    /// Whether the mission is won and out of the player's hands: until Esc the world plays on
    /// under the panel, and takes no key and no mouse of theirs.
    ///
    /// DEPARTURE: docs/34-progression.md#after-the-outcome--read-and-measured -- in the game the
    /// player goes on driving under the panel, and can walk back out of the teleport they have
    /// just won by.
    pub fn over(&self) -> bool {
        self.progression.as_ref().is_some_and(|p| p.progress.over())
    }

    /// The level's second camera (`+0x68`) as the hero's loss places it (`0x100a4e50`): the
    /// hero's world matrix handed to its view whole, but for its height, which is 16 over the
    /// highest surface at the hero's x, y the level's query finds with mask `0x41a` -- the
    /// landscape, a building, scenery or a unit (`0x100a14d0` with 1, 1, 1; `0x100e5c8c`). The
    /// view looks along the matrix's first column (docs/40, "The frame"), the hero's own x
    /// axis: level, to its right-hand side. It is made with the command camera's field, 1.04,
    /// and near plane, 3 (`0x100a29c8`). Its update runs only in a network game or with the
    /// level's `+0xaf5` set (`0x10037a70`), so in single play it holds still.
    pub fn fallen_eye(&self) -> crate::robot::Eye {
        let (at, yaw) = self.hero.walker.drawn(self.hero.time_ms);
        let top = at.with_z(at.z + 10_000.0);
        let bottom = at.with_z(at.z - 10_000.0);
        let under = self
            .battle
            .combat
            .first_hit(&self.ground, None, top, bottom, 0.0)
            .map(|(s, _, _)| s.point.z)
            .or_else(|| self.ground.below(at.x, at.y, 10_000.0).map(|h| h.point.z))
            .unwrap_or(at.z);
        crate::robot::Eye {
            position: Vec3::new(at.x, at.y, under + FALLEN_ABOVE),
            forward: Vec3::new(yaw.cos(), yaw.sin(), 0.0),
            up: Vec3::Z,
            fov_x: crate::command::FIELD,
            near: crate::command::NEAR,
            far: crate::command::FAR,
        }
    }

    /// A node of the hero's destroyed: its explosion at its sphere's centre, as a placed
    /// unit's node plays its own (docs/26).
    fn hero_node_blast(&mut self, p: usize, n: usize, now: f64) {
        let Some(Some(exp)) = self.hero.blasts.get(p).and_then(|b| b.get(n)).cloned() else { return };
        let mesh = self.hero.parts[p].mesh.clone();
        let Some(slot) = mesh.mesh.slots.get(usize::from(mesh.mesh.nodes[n].slot_index[0])) else { return };
        let node = self.hero.placement().compose(&self.hero.part_pose(p, n));
        let wear = self.hero_materials();
        self.node_blast(&exp, &node, slot.sphere, 1.0, now, wear, crate::fx::Exploded::Hero);
    }

    /// The hero's target follows the hero: its nodes where it stands, struck while it is alive
    /// and in the world.
    fn pose_hero(&mut self) {
        let alive = !self.hero_dead() && !self.hero_away();
        let Some(target) = self.battle.combat.hero.as_mut() else { return };
        pose_target(&self.hero.robot, target);
        target.alive = alive;
    }

    /// Each building's shield's power level for the frame: the share its batteries serve it at
    /// (docs/23). A unit's is set on its own power tick ([`Play::tick_power`]).
    ///
    /// STAND-IN: docs/26-damage.md#power--read -- a building's shield and deflector draws are not
    /// taken from its batteries, which serve its efficiency, its repair system and its guns.
    fn power_shields(&mut self) {
        for t in 0..self.battle.combat.targets.len() {
            let Some(level) = self.economy.site(t).map(|site| site.level) else { continue };
            if let Some(shield) = self.battle.combat.targets[t].shield.as_mut() {
                shield.level = level;
            }
        }
    }

    /// Every unit's power tick that is due (`Control.dll:0x1002d340`, docs/23, "Bots spend power
    /// through the same code, priced by part"): the hero's, with its own switches, and each
    /// robot's, with the switches of the player driving it. A tick whose power no longer covers
    /// the detection shield's plain draw turns its camouflage off, on the player's switch too
    /// ([`crate::power::Power::tick`]). The unit the player looks out of has one at every tick,
    /// as its life update does ([`Play::look_out`]).
    fn tick_power(&mut self) {
        let jitter = |p: &mut Play| p.economy.power_jitter();
        // A paused world and a hero out of the world keep their tick's clock moving and spend
        // nothing, so no tick afterwards pays for the gap. A dead hero has its ticks as it has its
        // life updates, which they follow at once (`0x1000c7fd`): its battery's node destroyed,
        // they leave its radar and its shield no power.
        let hero_runs = !self.paused && !self.hero_away();
        let j = jitter(self);
        let hero_every = self.battle.combat.hero.as_ref().is_some_and(|h| h.life_update.every_tick());
        if let Some(mut power) = self.hero.robot.power.take() {
            if let Some(dt) = power.due(self.hero.robot.time_ms, j, hero_every)
                && hero_runs
            {
                let share = self.hero.robot.engine_share();
                let switches = self.hero.pilot.switches;
                if let Some(Target { parts, shield, .. }) = self.battle.combat.hero.as_mut() {
                    let mut lives: Vec<Option<&mut Life>> =
                        parts.iter_mut().map(|p| p.life.as_mut()).collect();
                    let guns = &mut self.hero.robot.guns;
                    power.tick(dt, &mut lives, shield.as_mut(), guns, share, switches);
                }
                self.hero.pilot.switches.camouflage = power.camouflaged;
                let life = self
                    .hero
                    .robot
                    .radar_node
                    .map_or(1.0, |(p, n)| node_share(self.battle.combat.hero_life(p), n).0);
                self.hero.robot.radar.level = life * power.levels[RADAR_CHANNEL];
            }
            self.hero.robot.power = Some(power);
        }
        for r in 0..self.robots.len() {
            let j = jitter(self);
            let Play { robots, battle, driving, paused, .. } = self;
            let (t, robot) = &mut robots[r];
            let Some(mut power) = robot.power.take() else { continue };
            let every = battle.combat.targets.get(*t).is_some_and(|x| x.life_update.every_tick());
            if let Some(dt) = power.due(robot.time_ms, j, every)
                && !*paused
                && let Some(target) = battle.combat.targets.get_mut(*t).filter(|x| x.alive)
            {
                let share = robot.engine_share();
                // A bot the player drives spends on the player's switches; one left to itself
                // spends on its repair systems' own state (docs/26, "What the AI does with the
                // switch") and on its detection shield as it stands.
                // While it burns, its every life update switches its repair system off
                // (`Control.dll:0x10012c4e`), and its power tick, which follows at once, finds it
                // off (`0x1000c7fd`) ([`Play::repair_switched_off`]).
                let burning = target.life_update.burning();
                let pilot = driving.as_mut().filter(|d| d.target == *t).map(|d| &mut d.pilot);
                let mut switches = pilot.as_ref().map_or(
                    parkan_sim::input::Switches {
                        repair: robot.repair_on,
                        camouflage: power.camouflaged,
                        infrared: false,
                    },
                    |p| p.switches,
                );
                switches.repair &= !burning;
                let Target { parts, shield, .. } = target;
                let mut lives: Vec<Option<&mut Life>> = parts.iter_mut().map(|p| p.life.as_mut()).collect();
                power.tick(dt, &mut lives, shield.as_mut(), &mut robot.guns, share, switches);
                if let Some(pilot) = pilot {
                    pilot.switches.camouflage = power.camouflaged;
                }
                let life = robot
                    .radar_node
                    .map_or(1.0, |(p, n)| node_share(parts.get(p).and_then(|part| part.life.as_ref()), n).0);
                robot.radar.level = life * power.levels[RADAR_CHANNEL];
            }
            robot.power = Some(power);
        }
    }

    /// What unit `t`'s own systems report to its behaviour (docs/27, "What sends a bot to a
    /// dock"): its life fraction over its whole control system (property `0x31`), its
    /// batteries' fill, the rounds its guns have left over their magazines, and whether more
    /// than [`SERVICE_GUNS`] of them are under [`SERVICE_MAGAZINE`] of theirs. A unit with no
    /// battery reports a full one, and a gun of unlimited rounds counts as full. A building
    /// reports its own batteries, and its guns if it carries any.
    pub(crate) fn condition(&self, t: usize) -> Condition {
        let (life, full) = self.battle.combat.targets.get(t).map_or((0.0, 0.0), |x| {
            x.parts
                .iter()
                .filter_map(|p| p.life.as_ref())
                .fold((0.0, 0.0), |(l, f), life| (l + life.total(), f + life.full()))
        });
        let life = if full > 0.0 { life / full } else { 1.0 };
        // A building's charge is its batteries' (docs/23), whether or not it carries guns.
        let charge = self.battery(Some(t)).unwrap_or(1.0);
        let Some(robot) = self.machine(t) else {
            return Condition { life, charge, ..Condition::default() };
        };
        let counted: Vec<&parkan_sim::guns::Gun> = robot.guns.iter().filter(|g| g.magazine > 0).collect();
        let dry = counted.iter().filter(|g| (g.rounds as f32) < SERVICE_MAGAZINE * g.magazine as f32).count();
        let (rounds, magazines) =
            counted.iter().fold((0.0, 0.0), |(r, m), g| (r + g.rounds as f32, m + g.magazine as f32));
        Condition {
            life,
            charge,
            ammo: if magazines > 0.0 { rounds / magazines } else { 1.0 },
            guns_dry: !counted.is_empty() && dry as f32 > SERVICE_GUNS * counted.len() as f32,
        }
    }

    /// The batteries' fill of unit `unit`, or of the hero for `None`: a unit's power, else a
    /// building's batteries; `None` for what holds none.
    pub fn battery(&self, unit: Option<usize>) -> Option<f32> {
        let Some(t) = unit else { return self.hero.robot.power.as_ref().map(crate::power::Power::fill) };
        self.robots
            .iter()
            .find(|(rt, _)| *rt == t)
            .and_then(|(_, r)| r.power.as_ref().map(crate::power::Power::fill))
            .or_else(|| self.economy.site(t).map(|site| site.battery.charge))
    }

    /// A hit on target `t` from the round's `owner` (message `0x19`): a robot's behaviour asks
    /// for an attack on the unit that fired, and, unless the victim is a hero, its clan's
    /// SuperAI takes 0.004 off its attitude toward the firer's clan (`0x1000658c`, docs/25,
    /// "Clan relations"). A building does nothing (`0x100064b0`). A unit the player drives is
    /// hurt as any other: the handler asks nothing of the Wizard's words or of the flags a take
    /// sets, only the editor's bit, the mirror's property `0x208` and the building bit
    /// (`0x100064f2`-`0x1000651f`), so at levels 1 and 2, where its takt runs, it turns on the
    /// firer (docs/40, "Telepresence").
    ///
    /// The hit is gated as it arrives (`0x100179c0`). A unit whose takt runs asks at its next
    /// one, a frame on; the unit the player drives at level 0, whose takt does not run, is
    /// gated here and now, and the attack the gate lets through waits on its stack for the
    /// letting-go (docs/40, "What the AI does at levels 1 and 2").
    ///
    /// STAND-IN: docs/31-packages.md#a-hit-pulls-a-unit-in--read -- the call for help to the
    /// clan's warriors within 400 is not modelled.
    pub fn hurt(&mut self, t: usize, owner: Option<usize>) {
        let firer = match owner {
            None => self.hero_id,
            Some(o) => match self.units.get(o) {
                Some(u) => u.logical_id,
                None => return,
            },
        };
        let Some(r) = self.robots.iter().position(|(rt, _)| *rt == t) else { return };
        let driven = self.driving.as_ref().is_some_and(|d| d.target == t);
        if driven && !self.reach().ai_moves() {
            let others = self.seen_by(t, &self.seen(), &[]);
            let condition = self.condition(t);
            let bounds = self.ground.bounds();
            let graph = &self.graph;
            let usable = |x: f32, y: f32| graph.as_ref().is_none_or(|g| g.usable(x, y));
            let animal = self.units[t].type_word & CLASS_ANIMAL != 0;
            let robot = &mut self.robots[r].1;
            let now = robot.time_ms;
            let senses = Senses {
                now_ms: now,
                position: robot.walker.body.position,
                seen: &others,
                places: &[],
                docks: &[],
                on_building: None,
                condition,
                size_class: robot.size_class,
                flyer: robot.flyer,
                bounds,
                usable: Usable(&usable),
                takes: Usable(&usable),
                has_weapon: !robot.guns.is_empty(),
                walker_idle: robot.walk_done,
                walk_refused: robot.walk_refused,
                on_way: robot.trail.on.is_some(),
                neutral: false,
                building: false,
                animal,
                pastures: parkan_sim::behaviour::Pastures::NONE,
                spheres: parkan_sim::behaviour::Spheres::NONE,
                clearing: parkan_sim::behaviour::Clearing::NONE,
            };
            robot.behaviour.hurt_now(firer, &senses);
        } else {
            self.robots[r].1.behaviour.hurt(firer);
        }
        self.resent(t, owner);
    }

    /// The attitude a hit costs: the victim's clan toward the firer's. The slot 67 handler
    /// skips a building and a hero (`Type` `0x1020000`, `Behavior.dll:0x1000656c`), and it is
    /// the firer's object's owner word that names the clan (`0x10006587`), so a round whose
    /// firer is gone takes nothing.
    fn resent(&mut self, victim: usize, owner: Option<usize>) {
        let them = match owner {
            None => Some(self.player_clan),
            Some(o) => self.units.get(o).and_then(|u| u.clan),
        };
        let Some(us) = self.units.get(victim).filter(|u| u.type_word != parkan_formats::research::TYPE_HERO)
        else {
            return;
        };
        let (Some(us), Some(them)) = (us.clan, them) else { return };
        if let (Ok(us), Ok(them)) = (usize::try_from(us), usize::try_from(them)) {
            self.attitudes.hurt(us, them);
        }
    }

    /// Every clan brain whose 7-8 s takt is due (`ai.dll:0x100017f0` -> `0x10005f30`): it
    /// applies what the hits added and reads each relation word off its attitude again.
    fn takt_relations(&mut self, now_ms: f64) {
        if !self.attitudes.takt(now_ms) {
            return;
        }
        self.relations = self.attitudes.words();
        if let Some(p) = self.progression.as_mut() {
            p.relations = self.relations.clone();
        }
    }

    /// The clan of animal `t` and its zones, the pastures the areal map hands the clan's
    /// migrating animals (`IMission` slot 8 → areal map slot 35, docs/31).
    fn zones(&self, t: usize) -> (Option<usize>, Vec<parkan_sim::behaviour::Pasture>) {
        let Some(c) = self.units.get(t).and_then(|u| u.clan) else { return (None, Vec::new()) };
        let zones = self.clan(c).map_or_else(Vec::new, |clan| {
            clan.zones
                .iter()
                .map(|z| parkan_sim::behaviour::Pasture {
                    centre: Vec3::from_array(z.position),
                    inner: z.inner,
                    outer: z.outer,
                })
                .collect()
        });
        (usize::try_from(c).ok(), zones)
    }

    /// A hit met target `t`'s shield (`0x1002c83e`, played at `0x10025ca0`): the generator's
    /// effect at the bubble's centre, its first axis toward the hit, sized by the bubble's
    /// radius, in time mode 1, on the next of its three instances, the fourth restarting the
    /// first.
    ///
    /// STAND-IN: docs/26-damage.md#what-a-shield-hit-draws--read-and-measured -- the flash is
    /// placed on node 0 and so turns with the unit; here it keeps its direction and follows
    /// the bubble's centre.
    fn shield_flash(&mut self, t: usize, point: Vec3, now: f64) {
        let Some(target) = self.battle.combat.target(t) else { return };
        let Some(shield) = target.shield.as_ref().filter(|s| !s.effect.is_empty()) else { return };
        // The bubble the sector pick took the hit's direction from (`Control.dll:0x1002c5cf`):
        // a building's construction sphere, a unit's agent sphere.
        let (name, (centre, radius)) = (shield.effect.clone(), target.bubble_sphere());
        let slot = self.shield_flashes.entry(t).or_insert(0);
        let owner = Owner::Shield(t, *slot);
        *slot = (*slot + 1) % SHIELD_FLASHES;
        self.fx.retain(|o, _| *o != owner);
        let frame = Frame::along(centre, point - centre, radius);
        self.fx.start(owner, &name, frame, 1.0, now, Some(SHIELD_FLASH_MODE));
    }

    /// Every shield flash stands at its bubble's centre as the unit moves.
    fn follow_shield_flashes(&mut self) {
        let centres: Vec<(usize, Vec3)> = self
            .shield_flashes
            .keys()
            .filter_map(|&t| Some((t, self.battle.combat.target(t)?.bubble_sphere().0)))
            .collect();
        for (t, centre) in centres {
            for k in 0..SHIELD_FLASHES {
                for instance in self.fx.owned(Owner::Shield(t, k)) {
                    instance.frame.origin = centre;
                }
            }
        }
    }

    /// Every life's node masses laid in from its object's weigh where they are not yet: a robot's
    /// and a gunned building's from the machine's, any other building's and a dummy's from what it
    /// weighs, the hero's from its own (docs/24, "What a node's last stage takes out of the load").
    /// The knock-off sums them (docs/26, "How a knocked-off part flies").
    fn weigh_lives(&mut self) {
        let Play { robots, emplacements, weights, battle, hero, .. } = self;
        fn lives(parts: &mut [parkan_sim::combat::Part]) -> impl Iterator<Item = (usize, &mut Life)> {
            parts.iter_mut().enumerate().filter_map(|(p, part)| Some((p, part.life.as_mut()?)))
        }
        for (t, robot) in robots.iter().chain(emplacements.iter()) {
            if let Some(target) = battle.combat.targets.get_mut(*t) {
                robot.heft.weigh_lives(lives(&mut target.parts));
            }
        }
        for (t, heft) in weights.iter() {
            if let Some(target) = battle.combat.targets.get_mut(*t) {
                heft.weigh_lives(lives(&mut target.parts));
            }
        }
        if let Some(target) = battle.combat.hero.as_mut() {
            hero.robot.heft.weigh_lives(lives(&mut target.parts));
        }
    }

    /// The lives of the hero's parts, which are its target's as any unit's are.
    pub fn hero_lives(&self) -> impl Iterator<Item = &Life> + Clone {
        self.battle.combat.hero.iter().flat_map(Target::lives)
    }

    pub fn hero_lives_mut(&mut self) -> impl Iterator<Item = &mut Life> {
        self.battle.combat.hero.iter_mut().flat_map(Target::lives_mut)
    }

    /// Whether the hero is dead: its chassis's node 0, or a vital node, destroyed.
    pub fn hero_dead(&self) -> bool {
        self.battle.combat.hero.as_ref().is_some_and(Target::dead)
    }

    /// The condition bytes the ground gives (`Control.dll:0x10002790`, `0x1001ab2d`): byte i
    /// set for the surface id i under the body, then byte 7 the face's liquid-bed flag.
    fn ground_conditions(&self) -> [bool; CONDITIONS] {
        self.conditions_on(self.hero.walker.ground)
    }

    /// [`Self::ground_conditions`] for a machine whose ground contact holds `ground`.
    fn conditions_on(&self, ground: Option<parkan_sim::ground::Hit>) -> [bool; CONDITIONS] {
        let mut out = [false; CONDITIONS];
        if let Some(hit) = ground {
            let surface = match (hit.face, hit.solid) {
                (Some(f), _) => self.surface(f),
                (None, Some((s, f))) => self.ground.solids.get(s).and_then(|s| s.faces.get(f)?.surface),
                _ => None,
            };
            if let Some(s) = surface.map(usize::from).filter(|&s| s <= 10) {
                out[s] = true;
            }
            out[COND_BED] = hit
                .face
                .and_then(|f| self.ground.land.faces.get(f))
                .is_some_and(|f| f.flags & FLAGS_LIQUID_BED_BIT != 0);
        }
        out
    }

    /// What every robot's behaviour sees: each live unit and building, and the hero, with
    /// its target in the battle and its clan. `own` and `hostile` are the player's clan's;
    /// [`Play::seen_by`] turns them to another's.
    fn seen(&self) -> Vec<Sighting> {
        let mut seen: Vec<Sighting> = self
            .battle
            .combat
            .targets
            .iter()
            .zip(&self.units)
            .enumerate()
            .filter(|(_, (t, u))| t.alive && matches!(u.kind, KIND_UNIT | KIND_BUILDING))
            .map(|(i, (t, u))| {
                // No engagement takes up a building, so none is weighed.
                let worth = if u.kind == KIND_UNIT {
                    let lives = t.parts.iter().filter_map(|p| p.life.as_ref());
                    worth(lives, t.shield.as_ref(), self.machine(i))
                } else {
                    Worth::default()
                };
                let s = Seen {
                    id: u.logical_id,
                    position: t.position,
                    radius: t.radius,
                    type_word: u.type_word,
                    building: u.kind == KIND_BUILDING,
                    own: u.clan == Some(self.player_clan),
                    hostile: self.hostile(u.clan),
                    sensed: false,
                    worth,
                };
                (Some(i), s, u.clan)
            })
            .collect();
        if !self.hero_dead() && !self.hero_away() {
            let index = self.battle.combat.hero_index();
            let hero = Seen {
                id: self.hero_id,
                position: self.hero.walker.body.position,
                radius: self.hero.collision.1,
                type_word: ROBOT_HERO,
                building: false,
                own: true,
                hostile: false,
                sensed: false,
                worth: worth(
                    self.hero_lives(),
                    self.battle.combat.hero.as_ref().and_then(|h| h.shield.as_ref()),
                    Some(&self.hero.robot),
                ),
            };
            seen.push((Some(index), hero, Some(self.player_clan)));
        }
        seen
    }

    /// What target `t` sees of `seen`: everything but itself, each of its own clan or
    /// hostile to it by the behaviour's test (`0x1000d460`), and marked with whether its own
    /// radar list holds it, `sensed` naming the ids that list carries. The radar module drops
    /// a contact of a nature or neutral clan from both its lists (`0x10023240`), so neither is
    /// hostile.
    ///
    /// STAND-IN: docs/25-sensors.md#what-the-ai-does-with-it--read -- the radar module reads its
    /// machine's list on a timer of its own, every 0.45 to 1.9 s, into lists it keeps between;
    /// here the list is read afresh each takt.
    fn seen_by(&self, t: usize, seen: &[Sighting], sensed: &[i32]) -> Vec<Seen> {
        let (id, clan) = (self.units[t].logical_id, self.units[t].clan);
        seen.iter()
            .filter(|(_, s, _)| s.id != id)
            .map(|&(_, s, c)| Seen {
                own: clan.is_some() && c == clan,
                hostile: self.behaviour_hostile(clan, c)
                    && c.and_then(|c| self.clan(c))
                        .is_some_and(|c| !matches!(c.kind, CLAN_NATURE | CLAN_NEUTRAL)),
                sensed: sensed.contains(&s.id),
                ..s
            })
            .collect()
    }

    /// Every object a radar may find, by the same numbering `contacts` uses with the hero
    /// after the targets, so a kept answer stays good as units die. A radar's sphere is a walk
    /// down the world's tree from its root (`Terrain.dll:0x10025f40` → `0x10025d10`, which
    /// recurses over each object's children, slot 15), so a hero aboard a bot, whose object
    /// boarding took out of the tree, is no contact of any radar's, at the bot or where it
    /// boarded; the bot it rides is (docs/39, "What becomes of the hero").
    pub fn radar_world(&self) -> Vec<Contact> {
        let mut world = self.contacts();
        let hero = &self.hero;
        let life = |p: usize, n: usize| node_share(self.battle.combat.hero_life(p), n);
        let shield = detect_shield_share(hero.robot.power.as_ref(), life);
        world.push(Contact {
            signature: hero.robot.heft.signature(life, hero.robot.power.as_ref(), shield),
            position: hero.walker.body.position,
            centre: hero.collision_centre(),
            radius: hero.collision.1,
            alive: !self.hero_dead() && !self.hero_away(),
            building: false,
            hostile: false,
            friend: true,
            unlisted: true,
        });
        world
    }

    /// The logical id of a `radar_world` entry.
    fn radar_id(&self, i: usize) -> Option<i32> {
        match self.units.get(i) {
            Some(u) => Some(u.logical_id),
            None => (i == self.units.len()).then_some(self.hero_id),
        }
    }

    /// Every standing dummy's tick: its ground contact rests it on the ground, and its target in
    /// the battle and its faces go with it.
    ///
    /// STAND-IN: docs/24-motion.md#collision-between-objects--read -- the collision pass is not
    /// run for it, so nothing that walks into one pushes it.
    fn tick_dummies(&mut self, dt_ms: f64) {
        let mut moved = Vec::new();
        for (t, dummy) in &mut self.dummies {
            let Some(target) = self.battle.combat.targets.get_mut(*t).filter(|t| t.alive) else { continue };
            let by = dummy.advance(dt_ms, &self.ground);
            if by != Vec3::ZERO {
                target.shift(by);
                moved.push(*t);
            }
        }
        for t in moved {
            self.rebuild_solid(t);
        }
    }

    /// The ids on unit `r`'s radar list now (docs/25, "What the AI does with it"): the
    /// behaviour's radar module re-reads its machine's radar list, whose scan holds for the
    /// radar's period. A unit with no radar senses 1 m and so lists nothing, and picks no
    /// target of its own.
    fn radar_ids(&mut self, robot: usize, emplacement: bool, world: &[Contact]) -> Vec<i32> {
        let list = if emplacement { &mut self.emplacements } else { &mut self.robots };
        let Some((_, unit)) = list.get_mut(robot) else { return Vec::new() };
        let (now, at) = (unit.time_ms, unit.walker.body.position);
        let contacts = unit.radar.scan(now, at, world).to_vec();
        contacts.iter().filter_map(|&i| self.radar_id(i)).collect()
    }

    /// Every other robot's tick: a robot of a clan that thinks, the enemy's too, runs its
    /// behaviour, which moves it through its Wizard and aims and fires its guns; then its
    /// machine and its turret, and its target in the battle and its faces follow where it
    /// stands. Then every building that carries guns.
    fn tick_robots(&mut self, dt_ms: f64, mouse: [f32; 2]) {
        let seen = self.seen();
        let world = self.radar_world();
        let mut fired = Vec::new();
        for r in 0..self.robots.len() {
            let t = self.robots[r].0;
            if !self.battle.combat.targets.get(t).is_some_and(|target| target.alive) {
                continue;
            }
            // A unit the player drives keeps what its auto-driver level leaves the AI: its walk
            // at levels 1 and 2, and its aim and fire at 2.
            let driven = self.driving.as_ref().is_some_and(|d| d.target == t);
            let reach = if driven { self.reach() } else { Reach::Nothing };
            if !self.paused && reach.ai_moves() && self.thinks(self.units[t].clan) {
                self.behave(r, &seen, &world, reach.ai_fights());
            }
            // What its device manager sent the repair systems, by the repair decision or by a
            // task's start (`Behavior.dll:0x10019a80`), turns their own state. The decision runs
            // in the unit's takt, which flag `0x10` lets run at levels 1 and 2 as for a unit
            // nobody drives, and it goes through no word of the Wizard's: the behaviour takes no
            // component's bits (`0x100067c1` returns for any but -1). So the switch the player
            // drives with turns under it too (docs/26, "What the AI does with the switch").
            let (t, robot) = &mut self.robots[r];
            if let Some(on) = robot.behaviour.take_repair() {
                robot.repair_on = on;
                if let Some(d) = self.driving.as_mut().filter(|d| d.target == *t) {
                    d.pilot.switches.repair = on;
                }
            }
            // What its device manager sent the detection shields, by the check or by a task's
            // start (`0x10019a10`), turns their own state, the player's switch on a unit driven
            // (docs/25, "When the AI wears it").
            if let Some(on) = robot.behaviour.take_camouflage() {
                if let Some(power) = robot.power.as_mut() {
                    power.camouflaged = on;
                }
                if let Some(d) = self.driving.as_mut().filter(|d| d.target == *t) {
                    d.pilot.switches.camouflage = on;
                }
            }
            let target = &mut self.battle.combat.targets[*t];
            let from = (robot.collision_centre(), robot.pair_centre());
            robot
                .check_devices(|p, n| node_alive(target.parts.get(p).and_then(|part| part.life.as_ref()), n));
            let shots = match self.driving.as_mut().filter(|d| d.target == *t) {
                Some(d) => crate::hero::drive(
                    robot,
                    &mut d.pilot,
                    &mut d.fire_held,
                    dt_ms,
                    mouse,
                    &self.ground,
                    reach,
                ),
                None => {
                    robot.advance(dt_ms, &self.ground);
                    robot.takt(dt_ms)
                }
            };
            // The collision pass, after the move: a unit is a mover like the hero, so a building's
            // walls hold it in until a door opens for it.
            let mass = robot
                .heft
                .mass(|p, n| node_share(target.parts.get(p).and_then(|part| part.life.as_ref()), n));
            // A flyer's collision flags carry 8, its states all lacking bit 4, so a building's
            // floors push it as they push no walker, and whole (docs/24, "The ground inside a
            // building"). A floor it rests on or is made on only touches it: the pair pushes out
            // the node sphere held to 7.5, and the ground contact rests the body the agent
            // sphere's radius, held the same, over the face. Its way to a pod under a floor is
            // the hall way's, as a walker's is (`Behavior.dll:0x1003fde0`), through the doorways
            // and down the stairs and ramps, so no floor stands across it: Mission 04's
            // helicopter takes the same hall-way vertices at the same times to the Large
            // Factory's pod with the floors and without them.
            let keeps_floors = robot.walker.keeps_floors();
            let buildings = Buildings {
                targets: &self.battle.combat.targets,
                units: &self.units,
                lists: &self.cell_lists,
            };
            let push = collision_push(
                &self.ground.solids,
                buildings,
                Sweep { from: from.0, to: robot.collision_centre(), radius: robot.collision.1 },
                Sweep { from: from.1, to: robot.pair_centre(), radius: robot.pair.1 },
                Some(*t),
                robot.walker.ground.and_then(|h| h.solid).map(|s| s.0),
                mass,
                keeps_floors,
            );
            if push.length_squared() >= NO_CONTACT {
                robot.walker.take_push(push);
            }
            let target = &mut self.battle.combat.targets[*t];
            robot.contact(dt_ms, &self.ground);
            robot.turn_devices(|p, n| node_alive(target.parts.get(p).and_then(|part| part.life.as_ref()), n));
            robot.relimit(|p, n| node_share(target.parts.get(p).and_then(|part| part.life.as_ref()), n));
            if !shots.is_empty() {
                fired.push((r, shots));
            }
            pose_target(robot, target);
            if let Some(solid) = self.ground.solids.get_mut(*t) {
                *solid = Solid {
                    mass,
                    ..Solid::from_parts(&target.parts, target.centre, target.radius, false, |_, _| None)
                };
            }
        }
        for (r, shots) in fired {
            let (t, robot) = &self.robots[r];
            let launched = launches(robot, Some(*t), &shots, &self.battle, &self.ground);
            let now = robot.time_ms;
            self.launch(launched, now);
        }
        self.tick_emplacements(dt_ms, &seen, &world, mouse);
    }

    /// Every building that carries guns on a turret: its game time moves on; while its clan
    /// thinks, its behaviour's fire control picks its target, its turret traces it and its
    /// guns fire as an AI unit's do -- or, in its manual control, the player's mouse turns its
    /// turret and the player's keys fire its guns; then its turret's and guns' takt, and the
    /// turret and what hangs on it are posed where they aim. A building does not move: no
    /// machine steps, and its faces stay as placed.
    fn tick_emplacements(&mut self, dt_ms: f64, seen: &[Sighting], world: &[Contact], mouse: [f32; 2]) {
        let mut fired = Vec::new();
        for e in 0..self.emplacements.len() {
            let t = self.emplacements[e].0;
            if !self.battle.combat.targets.get(t).is_some_and(|target| target.alive) {
                continue;
            }
            self.emplacements[e].1.time_ms += dt_ms;
            if let Some(d) = self.driving.as_mut().filter(|d| d.target == t) {
                crate::hero::drive_guns(&mut self.emplacements[e].1, &mut d.pilot, &mut d.fire_held, mouse);
            } else if self.thinks(self.units[t].clan) {
                let sensed = self.radar_ids(e, true, world);
                let others = self.seen_by(t, seen, &sensed);
                let type_word = self.units[t].type_word;
                let Play { emplacements, battle, ground, building_fire_floor, graph, .. } = self;
                let robot = &mut emplacements[e].1;
                let usable = |x: f32, y: f32| graph.as_ref().is_none_or(|g| g.usable(x, y));
                let senses = Senses {
                    now_ms: robot.time_ms,
                    position: robot.walker.body.position,
                    seen: &others,
                    places: &[],
                    docks: &[],
                    on_building: None,
                    condition: Condition::default(),
                    size_class: robot.size_class,
                    flyer: robot.flyer,
                    bounds: ground.bounds(),
                    usable: Usable(&usable),
                    takes: Usable(&usable),
                    has_weapon: !robot.guns.is_empty(),
                    walker_idle: true,
                    walk_refused: false,
                    on_way: false,
                    neutral: false,
                    building: true,
                    animal: false,
                    pastures: parkan_sim::behaviour::Pastures::NONE,
                    spheres: parkan_sim::behaviour::Spheres::NONE,
                    clearing: parkan_sim::behaviour::Clearing::NONE,
                };
                let takt = robot.behaviour.takt(&senses);
                aim_and_fire(robot, t, type_word, &takt, seen, battle, ground, false, *building_fire_floor);
            }
            let (t, robot) = &mut self.emplacements[e];
            let target = &self.battle.combat.targets[*t];
            robot
                .check_devices(|p, n| node_alive(target.parts.get(p).and_then(|part| part.life.as_ref()), n));
            // A tower's mast is a chassis item like a warbot's rotors, so its turret, guns and
            // radar ride it: `chassis_pose` takes a node's frame from the items that drive it.
            robot.turn_devices(|p, n| node_alive(target.parts.get(p).and_then(|part| part.life.as_ref()), n));
            let shots = robot.takt(dt_ms);
            if !shots.is_empty() {
                fired.push((e, shots));
            }
            let place = robot.placement();
            let target = &mut self.battle.combat.targets[*t];
            for (p, part) in target.parts.iter_mut().enumerate() {
                if carried_by_turret(robot, p) {
                    for n in 0..part.nodes.len() {
                        part.nodes[n] = place.compose(&robot.part_pose(p, n));
                    }
                }
            }
        }
        for (e, shots) in fired {
            let (t, robot) = &self.emplacements[e];
            let launched = launches(robot, Some(*t), &shots, &self.battle, &self.ground);
            let now = robot.time_ms;
            self.launch(launched, now);
        }
    }

    /// Hand every order the scripts gave to its unit (function 15): a robot, or a building
    /// that carries guns, puts it in its list as its insert mode says (docs/34, "Mission
    /// 03").
    fn deliver_orders(&mut self) {
        let Some(p) = self.progression.as_mut() else { return };
        for o in std::mem::take(&mut p.orders) {
            let Some(t) = self.units.iter().position(|u| u.logical_id == o.id) else { continue };
            // A building whose construction sphere runs takes no order but another 18
            // (`MBehaviour::MakeNewOrder`, `Behavior.dll:0x100044ab`-`0x100044dd`).
            if self.building_itself(t) && o.order.code != orders::SHOW_UPGRADE {
                continue;
            }
            // A build order goes to the factory building, not to a machine's task stack.
            if o.order.code == orders::CONSTRUCT {
                if let orders::Target::Select(mode) = o.order.target {
                    self.ai_build(t, o.order.parameter as u32, mode, o.insert);
                }
                continue;
            }
            // A clan's function 41 goes to the research centre.
            if o.order.code == parkan_sim::research::ORDER_RESEARCH_DESIGN {
                if let orders::Target::Select(record) = o.order.target {
                    self.order_design_research(t, record as usize);
                }
                continue;
            }
            let robot = self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(rt, _)| *rt == t);
            if let Some((_, robot)) = robot
                && robot.behaviour.insert_order(&o.order, o.insert)
            {
                robot.order = Some(o.order);
            }
        }
    }

    /// Carry out what function 57 ran (docs/15, "What the console's `create`, `bcreate` and
    /// `death` do"), each object made under the id its clan's list has it under already. One
    /// the engine cannot make is taken off the list again.
    fn run_console(&mut self) {
        let Some(p) = self.progression.as_mut() else { return };
        for call in std::mem::take(&mut p.console) {
            let path = |file: &str| format!("{}{file}", console::UNITS_AUTO);
            let made = match call.command {
                Command::Create { x, y, heading, clan, ref file } => {
                    let (x, y) = (x as f32, y as f32);
                    // The level's probe for the landscape and the buildings (`0x100a14d0`, mask
                    // `0xa`), 0 where it finds nothing, and 2 over that.
                    let ground = self.ground.below(x, y, PROBE_TOP).map_or(0.0, |h| h.point.z);
                    let at = Vec3::new(x, y, ground + console::CREATE_LIFT);
                    let clan = i64::from(clan);
                    self.make_unit(&path(file), None, call.type_word, clan, at, heading as f32, Some(call.id))
                }
                Command::BCreate { x, y, z, clan, ref file } => {
                    let at = Vec3::new(x as f32, y as f32, z as f32);
                    self.stand_building(i64::from(clan), call.type_word, &path(file), at, call.id)
                }
                Command::Death { x, y, radius } => {
                    let events = self.death(x as f32, y as f32, radius as f32);
                    self.pending_events.extend(events);
                    continue;
                }
            };
            if made.is_none()
                && let Some(p) = self.progression.as_mut()
            {
                p.progress.destroyed(call.id);
                p.progress.deleted(call.id);
            }
        }
    }

    /// A clan's `ORDER_BUILDING_CONSTRUCT` at the factory that is target `t` (docs/36,
    /// "Production"): its own design store picks a design of the robot type the order's
    /// parameter names, ranked by the `SELECT_*` its target carries and drawn over function
    /// 69's spread, and the factory starts it. The store is loaded on the first such order,
    /// priced against that clan's own research tree. The designs the clan may build are what its
    /// desk last marked: the game marks them as function 43 loads the store and again each time
    /// function 41 asks for a research (docs/15, "What the store holds"), and not at a pick.
    ///
    /// All nine scripts order to the end of the list. Behind a running build the order waits
    /// its turn (`Behavior.dll:0x10017936`), its design drawn now and its budgets and mind
    /// taken as it starts: that is how a problem whose life ran out under a build meets its
    /// successor (docs/15, "What ends a problem").
    fn ai_build(&mut self, t: usize, type_word: u32, mode: u32, insert: u32) -> bool {
        let Some(f) = self.factories.iter().position(|f| f.target == t) else { return false };
        let Some(clan) = self.units[t].clan else { return false };
        if !self.factories[f].idle() && insert != orders::INSERT_TO_END {
            return false;
        }
        if !self.stores.contains_key(&clan) {
            let grade = usize::from(self.factories[f].size);
            let Some(catalogue) = self.research.catalogue(clan) else { return false };
            let game = self.assembly.game.clone();
            let store =
                crate::factory::Store::load(&game, &mut self.assembly, catalogue, grade).unwrap_or_default();
            self.stores.insert(clan, store);
        }
        if let (Some(desk), Some(store)) =
            (self.progression.as_ref().and_then(|p| p.desk(clan)), self.stores.get_mut(&clan))
        {
            store.mark(&desk.book);
        }
        // `SELECT_SMALLEST` makes no draw at all (`ai.dll:0x10010aab`).
        let draw = if mode == parkan_sim::planner::SELECT_SMALLEST {
            0
        } else {
            self.progression.as_mut().map_or(0, |p| p.draw(clan))
        };
        let Some(project) = self.stores.get(&clan).and_then(|s| s.pick(type_word, mode, draw)).cloned()
        else {
            return false;
        };
        if !self.factories[f].idle() {
            self.factories[f].queue.push(project);
            return true;
        }
        let free = self.free_minds(clan);
        let researched = self.technology(clan, &project.path);
        let started = self.factories[f].start_project(project, false, free, researched);
        if started {
            self.reserve_mind(clan);
        }
        started
    }

    /// One robot's behaviour takt (docs/31): its task's walk handed to the walker, which
    /// cuts it into points the Wizard follows; the fire control's target handed to its
    /// guns and traced by its turret; and each gun let fire once its AI timer runs out and
    /// its score clears the bar, or freely during a search or an attack (docs/29, "How the
    /// AI fires"). Without `fights` -- behaviour flags `0x20` and `0x40` off, a unit the player
    /// drives at auto-driver level 1 -- the fight module does not run and only the walk does.
    fn behave(&mut self, r: usize, seen: &[Sighting], world: &[Contact], fights: bool) {
        let t = self.robots[r].0;
        self.escape_off_building(r);
        self.escape_too_long(r);
        let due = self.walk_due(r);
        let sensed = self.radar_ids(r, false, world);
        let others = self.seen_by(t, seen, &sensed);
        let type_word = self.units[t].type_word;
        let animal = type_word & CLASS_ANIMAL != 0;
        let (clan, zones) = if animal { self.zones(t) } else { (None, Vec::new()) };
        let bounds = self.ground.bounds();
        let capturing = matches!(
            self.robots[r].1.behaviour.task(),
            Task::Search { search: Search::Capture(_) | Search::Building(_), .. }
        );
        let places = if capturing { self.capture_places() } else { Vec::new() };
        // The docks are only wanted by a refit, and by a unit that needs service and so may
        // send itself to one (docs/27, "What sends a bot to a dock"); and each is weighed by
        // what the walker's search costs to reach it only where this takt may pick one.
        let condition = self.condition(t);
        let refitting = matches!(self.robots[r].1.behaviour.task(), Task::Reload { .. });
        let mut docks =
            if refitting || condition.needs_service(false) { self.docks_for(t) } else { Vec::new() };
        let picking = {
            let robot = &self.robots[r].1;
            robot.behaviour.may_pick_dock(robot.time_ms, condition, animal)
        };
        if picking && !docks.is_empty() {
            self.dock_reach(t, &mut docks);
        }
        let on_building = self.standing_on(r).map(|(b, _, _)| self.units[b].logical_id);
        // A refit at its dock or walking off asks `SetTarget` of the points it draws: the search's
        // ground, laid out only then (docs/27, "Which dock a refit picks").
        let leaving = matches!(
            self.robots[r].1.behaviour.task(),
            Task::Reload { state: Refit::Docked | Refit::Leaving, .. }
        );
        let over = if leaving { self.search_over(t) } else { None };
        // What the walker takes: an areal it may be sent to, and for a walk the search plans, no
        // hole in it (docs/24, "A goal in a hole").
        let (graph, robot) = (&self.graph, &self.robots[r].1);
        let straight = robot.flyer && robot.trail.on.is_none();
        let usable = |x: f32, y: f32| {
            graph.as_ref().is_none_or(|g| g.usable(x, y) && (straight || !g.in_footprint(x, y)))
        };
        // `SetTarget`'s answer (`Behavior.dll:0x1003bad0`): a flyer going straight takes any point
        // over an areal, and anything else one the global search finds its way to from where it
        // counts itself (`0x1003bfdf`), its random factor drawn from a copy of the play's own.
        let from = robot.walker.body.position;
        let seed = self.walk_seed;
        let takes = |x: f32, y: f32| {
            let Some(g) = graph.as_ref() else { return true };
            if straight {
                return g.areal_at(x, y).is_some();
            }
            let Some(o) = over.as_ref() else { return usable(x, y) };
            let mut draw = seed;
            let goal = Vec3::new(x, y, from.z);
            let mut random = || crate::capture::xorshift(&mut draw);
            g.route(from, goal, &o.ways, o.on, o.size, &mut random).is_ok()
        };
        let grazing = &self.grazing;
        // A building's construction sphere, which an upgrade's point is drawn about (`IBuilding`
        // slot 15, docs/32, "Upgrading a building").
        let (units, targets) = (&self.units, &self.battle.combat.targets);
        let sphere = |id: i32| {
            let b = units.iter().position(|u| u.logical_id == id && u.kind == KIND_BUILDING)?;
            targets.get(b)?.construction
        };
        let running = &self.construction.spheres;
        let flyer = robot.flyer;
        let clearing = |id: i32| {
            running
                .iter()
                .any(|s| units.get(s.target).is_some_and(|u| u.logical_id == id) && (flyer || s.clears()))
        };
        let (_, robot) = &mut self.robots[r];
        let now = robot.time_ms;
        let ask = || clan.and_then(|c| grazing.borrow_mut().ask(c, &zones, now));
        let at = robot.walker.body.position;
        let senses = Senses {
            now_ms: now,
            position: at,
            seen: &others,
            places: &places,
            docks: &docks,
            on_building,
            condition,
            size_class: robot.size_class,
            flyer: robot.flyer,
            bounds,
            usable: Usable(&usable),
            takes: Usable(&takes),
            has_weapon: !robot.guns.is_empty(),
            walker_idle: robot.walk_done,
            walk_refused: robot.walk_refused,
            on_way: robot.trail.on.is_some(),
            neutral: false,
            building: false,
            animal,
            pastures: parkan_sim::behaviour::Pastures(&ask),
            spheres: parkan_sim::behaviour::Spheres(&sphere),
            clearing: parkan_sim::behaviour::Clearing(&clearing),
        };
        let takt = robot.behaviour.takt(&senses);
        self.walk(r, takt.walk, due);
        let robot = &mut self.robots[r].1;
        if fights {
            aim_and_fire(robot, t, type_word, &takt, seen, &self.battle, &self.ground, animal, false);
        }
    }

    /// The height a flyer's walk point at `(x, y)` is given (`Behavior.dll:0x10040f20`): the
    /// ground under it as the behaviour sees it ([`Play::flight_ground`]) and 15, and for an
    /// animal 30 more and up to 50 more again, drawn afresh for the point.
    pub fn flight_height(&mut self, x: f32, y: f32, animal: bool) -> f32 {
        let mut z = self.flight_ground(x, y) + FLIGHT_CLEARANCE;
        if animal {
            z += ANIMAL_FLIGHT + ANIMAL_FLIGHT_SPREAD * self.walk_draw();
        }
        z
    }

    /// The ground under `(x, y)` as the behaviour's ground routine answers it
    /// (`Behavior.dll:0x100146b0`): straight down from above the world, the top face of a
    /// building, a tree or a stone there and 100 more (classes 3 and 10, `0x10014723`, and
    /// `0x100148a5`); failing that the landscape's, water's sheet and all, at the point, then
    /// 0.1 off in x, then in x and y (`0x10014779`-`0x100147f6`); failing that 0.
    pub fn flight_ground(&self, x: f32, y: f32) -> f32 {
        let units = &self.units;
        let obstacle = |i: usize| {
            units.get(i).is_some_and(|u| matches!(u.kind, KIND_BUILDING | KIND_VEGETATION | KIND_ROCK))
        };
        if let Some(top) = self.ground.solid_top(x, y, obstacle) {
            return top + OVER_OBSTACLE;
        }
        [(0.0, 0.0), (0.1, 0.0), (0.1, 0.1)]
            .into_iter()
            .find_map(|(dx, dy)| self.ground.landscape_top(x + dx, y + dy))
            .unwrap_or(0.0)
    }

    /// A draw from 0 to 1 for an animal's flight height, the engine's stand-in for the
    /// `rand()` the walker draws from.
    fn walk_draw(&mut self) -> f32 {
        let mut x = self.flight_seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.flight_seed = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    /// The unit takt's escape (`Behavior.dll:0x10005408`, docs/31, "The escape"): a unit with
    /// no order but its stop, standing on a live building that is not a ruin, is given the
    /// escape, replacing; unless the node it stands on reads a non-zero value
    /// (`0x1000539a`-`0x100053a7`), which only a node of more than one stage can.
    fn escape_off_building(&mut self, r: usize) {
        let Some((b, part, node)) = self.standing_on(r) else { return };
        let robot = &self.robots[r].1;
        if robot.behaviour.task() != Task::Stop
            || self.units.get(b).is_none_or(|u| u.type_word == BUILDING_RUINE)
            || !self.battle.combat.targets.get(b).is_some_and(|x| x.alive)
        {
            return;
        }
        let life = self.battle.combat.targets[b].parts.get(part).and_then(|p| p.life.as_ref());
        if crate::capture::node_value(life, node) != 0 {
            return;
        }
        let leave = orders::Order { code: orders::LEAVE, parameter: 0, target: orders::Target::NotDefined };
        let robot = &mut self.robots[r].1;
        robot.order = Some(leave);
        robot.behaviour.order(&leave);
    }

    /// God mode, the engine's own cheat: the hero walks [`GOD_SPEED`] times as fast, has
    /// [`GOD_LIFE`] times the hit points on every node, and its rounds do [`GOD_DAMAGE`] times
    /// the damage.
    pub fn god_mode(&mut self) {
        if self.god {
            return;
        }
        self.god = true;
        self.hero.walker.stride_scale = GOD_SPEED;
        for node in self.hero_lives_mut().flat_map(|l| l.nodes.iter_mut()) {
            node.life *= GOD_LIFE;
            node.max *= GOD_LIFE;
        }
    }

    /// Rounds leaving their barrels: each round, and its load group's flight effects.
    fn launch(&mut self, launched: Vec<Launch>, now: f64) {
        for l in launched {
            // The hero's own guns launch with no owner.
            let ratio = if self.god && l.owner.is_none() { GOD_DAMAGE } else { 1.0 };
            if let Some(id) =
                self.battle.combat.fire(l.kind, l.owner, l.muzzle, l.direction, l.velocity, ratio, l.target)
            {
                // The round's load group creates its flight effects at spawn, and the gun hands its
                // effect manager the muzzle on the shooter's node 0 (`Control.dll:0x1002a56d`).
                self.battle.combat.rounds.last_mut().expect("just fired").part = l.part;
                let round = *self.battle.combat.rounds.last().expect("just fired");
                for e in self.battle.kinds[l.kind].effects.clone() {
                    let frame = self.round_frame(&round, e.points);
                    self.fx.start(Owner::Round(id, e.id), &e.name, frame, 1.0, now, None);
                }
                if let Some(node) = self.node_zero(l.owner) {
                    let local = node.invert().apply(l.muzzle.to_array().map(f64::from));
                    self.anchors.insert(id, (l.owner, local));
                }
            }
        }
    }

    /// A placed object's faces are in the world while its target is alive (docs/26), and a
    /// building made in play's once its controller has placed it.
    fn refresh_present(&mut self) {
        for (i, target) in self.battle.combat.targets.iter().enumerate() {
            let placed = !self.construction.unplaced.contains_key(&i);
            if let Some(s) = self.ground.solids.get_mut(i) {
                s.present = target.alive && placed;
            }
        }
    }

    /// The collision pass for the hero (docs/24, "Collision between objects"), after its
    /// move and before its ground contact; `from` is where its agent sphere's centre and its pair
    /// sphere's stood before the move.
    fn collide(&mut self, from: (Vec3, Vec3)) {
        let combat = &self.battle.combat;
        let mass = self.hero.heft.mass(|p, n| node_share(combat.hero_life(p), n));
        let buildings =
            Buildings { targets: &self.battle.combat.targets, units: &self.units, lists: &self.cell_lists };
        let push = collision_push(
            &self.ground.solids,
            buildings,
            Sweep { from: from.0, to: self.hero.collision_centre(), radius: self.hero.collision.1 },
            Sweep { from: from.1, to: self.hero.pair_centre(), radius: self.hero.pair.1 },
            None,
            self.hero.walker.ground.and_then(|h| h.solid).map(|s| s.0),
            mass,
            self.hero.walker.keeps_floors(),
        );
        if push.length_squared() >= NO_CONTACT {
            self.hero.walker.take_push(push);
        }
    }

    /// The chassis's node effects follow their nodes, and each foot that landed runs its
    /// contact's group over the ground's condition bytes: action 10 restarts its step
    /// effect in the record's time mode (docs/13, "A footstep, end to end").
    fn footsteps(&mut self) {
        let now = self.hero.time_ms;
        for e in self.chassis_effects.clone() {
            let (at, y) = self.hero.chassis_point(e.node);
            for instance in self.fx.owned(Owner::Chassis(e.id)) {
                instance.frame = Frame::along(at, y, 1.0);
            }
        }
        let landed = std::mem::take(&mut self.hero.walker.landed);
        if landed.is_empty() {
            return;
        }
        let conditions = self.ground_conditions();
        let controller = &self.hero.walker.controller;
        let Some(state) = controller.states.get(self.hero.walker.machine.current) else { return };
        let mut starts = Vec::new();
        for c in landed {
            let Some(contact) = state.contacts.get(c).filter(|c| c.group >= 0) else { continue };
            let records = controller.group_at(contact.group);
            for r in run_group(&records, &conditions) {
                if r.action() == ACT_START_EFFECT {
                    starts.push((r.values[4], u32::try_from(r.values[5]).ok()));
                }
            }
        }
        for (id, mode) in starts {
            self.fx.restart(Owner::Chassis(id), now, mode);
        }
    }

    /// What the clan areal map caches for every object it holds, refreshed as the game
    /// refreshes a contact record (`ArealMap.dll:0x10006e40`, docs/15, "What a strength is"):
    /// the strength on the life its nodes have left and the one on the life they could have,
    /// its size class, its live top speed and the order it is running.
    ///
    /// The hit points are [`hit_points_of`]'s. The gun total is `MBehaviour`'s own (`Behavior.dll:0x1001ccb0`): each
    /// gun's round's damage ÷ its magazine × its rounds left, so a unit prices lower as it
    /// shoots its magazines off and an unlimited gun always counts one round. A gun shot off
    /// still counts: the sum reads the damage the row took when it was filled, and what a dead
    /// gun's node zeroes is the refreshed copy beside it (`0x1001c376`). Both figures are
    /// *measured* on the design store's records, which are filled by the same two questions
    /// (docs/15, "What a strength is").
    ///
    /// A building is priced like any other object: its id carries the top bit, and only an
    /// object with no id at all, −1, is on no clan's map.
    fn refresh_contacts(&mut self) {
        use parkan_sim::progression::gun_worth;

        let mut contacts: Vec<(i32, parkan_sim::progression::Contact)> = Vec::new();
        for (t, unit) in self.units.iter().enumerate() {
            if unit.logical_id == -1 {
                continue;
            }
            let (left, full) = self.battle.combat.targets.get(t).map_or((0.0, 0.0), |x| {
                hit_points_of(x.parts.iter().filter_map(|p| p.life.as_ref()), x.shield.as_ref())
            });
            let robot = self.robots.iter().chain(&self.emplacements).find(|(rt, _)| *rt == t);
            let factory = self.factories.iter().find(|f| f.target == t);
            let guns: f32 = robot.map_or(0.0, |(_, r)| {
                r.guns.iter().map(|g| gun_worth(g.round_damage, g.magazine, g.rounds)).sum()
            });
            contacts.push((
                unit.logical_id,
                parkan_sim::progression::Contact {
                    strength: parkan_sim::progression::strength(guns, left),
                    full: parkan_sim::progression::strength(guns, full),
                    size_class: robot.map_or(0, |(_, r)| r.size_class),
                    speed: robot.map_or(0.0, |(_, r)| r.walker.limits.top_speed[1]),
                    // A building whose construction sphere runs is headed by the sphere's order
                    // 18, given to the start of its list (`Behavior.dll:0x1001e02c`) or, for an
                    // upgrade, replacing it (`0x100335df`).
                    order: self
                        .building_itself(t)
                        .then_some(orders::SHOW_UPGRADE)
                        .or_else(|| robot.and_then(|(_, r)| r.order.map(|o| o.code)))
                        .or_else(|| factory.filter(|f| !f.idle()).map(|_| orders::CONSTRUCT))
                        .or_else(|| self.centre_order(t)),
                    negative_battery: unit.designation.negative_battery,
                    leave_lost: self.leave_lost(t),
                },
            ));
        }
        let clans: Vec<i64> = (0..self.clans.len() as i64).collect();
        let free: Vec<(usize, usize)> = clans
            .iter()
            .map(|&c| (self.free_minds(c), self.reserved.get(&c).copied().unwrap_or(0)))
            .collect();
        let spare: Vec<f32> =
            clans.iter().map(|c| self.economy.power.get(c).map_or(0.0, |&(out, lack)| out - lack)).collect();
        let Some(p) = self.progression.as_mut() else { return };
        for (id, contact) in contacts {
            p.progress.refresh(id, contact);
        }
        for ((clan, (free, reserved)), spare) in clans.into_iter().zip(free).zip(spare) {
            p.set_free_minds(clan, free, reserved);
            p.set_power(clan, spare);
        }
    }

    /// The two lists of buildings the progression keeps beside its contacts, counted again
    /// whenever a building, its state or a clan's tree has changed since the last count
    /// (docs/15, "Function 58 walks the buildings to upgrade" and "Function 18 puts a building
    /// site on a spiral about the base"):
    ///
    /// - the buildings function 58 may name, by `ai.dll:0x100068b0`'s tests but the first: not
    ///   of a Type it refuses, alive (an owner word not `0xfffe`), no construction sphere
    ///   running (property `0x20c`), a level below its scheme's top, and every part of the
    ///   scheme's next `.dat` researched in the owner's tree -- the tree of the clan whose list
    ///   asks, once its takt has walked its list;
    /// - the design store's place list (`0x10010e40`): every lode in the mission's order, and
    ///   whether a mine standing, of any clan, claims it -- one in the lode's own areal whose x
    ///   lies within 150 of the lode's. The routine tests x twice and y never
    ///   (`0x10010f0c`-`0x10010f4c`).
    fn refresh_building_lists(&mut self) {
        use std::hash::{Hash, Hasher};

        if self.progression.is_none() {
            return;
        }
        let standing = |play: &Play, t: usize| {
            play.battle.combat.targets.get(t).is_some_and(|x| x.alive) && !play.shells.contains(&t)
        };
        let buildings: Vec<usize> = (0..self.units.len())
            .filter(|&t| self.units[t].kind == KIND_BUILDING && self.units[t].logical_id != -1)
            .collect();
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.research.version.hash(&mut h);
        for &t in &buildings {
            let u = &self.units[t];
            (t, u.logical_id, u.clan, u.type_word, standing(self, t), self.building_itself(t)).hash(&mut h);
            u.path.hash(&mut h);
        }
        let signature = h.finish();
        if self.building_lists == Some(signature) {
            return;
        }
        self.building_lists = Some(signature);

        let game = self.assembly.game.clone();
        let mut trees: HashMap<i64, Option<crate::designs::Catalogue>> = HashMap::new();
        let mut upgradable = BTreeSet::new();
        for &t in &buildings {
            let (id, clan, type_word) =
                (self.units[t].logical_id, self.units[t].clan, self.units[t].type_word);
            let Some(clan) = clan else { continue };
            if crate::progress::NEVER_UPGRADED_BY_AI.contains(&type_word)
                || !standing(self, t)
                || self.building_itself(t)
            {
                continue;
            }
            let Some(next) = self.upgrade_model(t) else { continue };
            let tree = trees.entry(clan).or_insert_with(|| self.research.catalogue(clan));
            if crate::selection::researched_building(&game, tree.as_ref(), &next) {
                upgradable.insert(id);
            }
        }

        let areal = |x: f32, y: f32| self.graph.as_ref().and_then(|g| g.areal_at(x, y));
        let mines: Vec<([f32; 2], Option<usize>, crate::progress::Claim)> = buildings
            .iter()
            .filter(|&&t| self.units[t].type_word == crate::progress::BUILDING_MINE && standing(self, t))
            .filter_map(|&t| {
                let at = self.battle.combat.targets.get(t).map(|x| [x.position.x, x.position.y])?;
                let owner = self.units[t].clan.unwrap_or(-1);
                Some((
                    at,
                    areal(at[0], at[1]),
                    crate::progress::Claim { owner, mine: self.units[t].logical_id },
                ))
            })
            .collect();
        // The last mine in reach claims the place, the walk going on past the first
        // (`ai.dll:0x10010f60`); the engine's order of buildings stands in for the snapshot's.
        let places = self
            .construction
            .lodes
            .iter()
            .map(|l| {
                let at = [l.position.x, l.position.y];
                let home = areal(at[0], at[1]);
                let claim = mines
                    .iter()
                    .filter(|&&(m, a, _)| {
                        home.is_some()
                            && a == home
                            && m[0] - crate::progress::CLAIM_REACH <= at[0]
                            && f64::from(m[0]) + f64::from(crate::progress::CLAIM_REACH) >= f64::from(at[0])
                    })
                    .map(|&(_, _, claim)| claim)
                    .next_back();
                crate::progress::Place { at, claim }
            })
            .collect();
        if let Some(p) = self.progression.as_mut() {
            p.upgradable = upgradable;
            p.places = places;
        }
    }

    /// The progression's takts and handler, and what they say.
    fn progress(&mut self) {
        if self.progression.is_none() {
            return;
        }
        self.refresh_contacts();
        self.refresh_building_lists();
        self.sync_desks();
        let mut at: HashMap<i32, Vec3> = self
            .units
            .iter()
            .zip(&self.battle.combat.targets)
            .map(|(u, t)| (u.logical_id, t.position))
            .collect();
        // Aboard, the hero is reported from where the game frame puts its object: the boarded
        // bot's place less its node sphere's radius in y (docs/39, "What becomes of the hero").
        at.insert(self.hero_id, self.hero_place());
        let now = self.hero.time_ms;
        let ids = crate::progress::next_ids(self.units.iter().map(|u| u.logical_id).chain([self.hero_id]));
        let land = PlayLand { ground: &self.ground, graph: self.graph.as_ref() };
        let Some(p) = self.progression.as_mut() else { return };
        p.next_ids = ids;
        let notices = p.tick_on(now, |id| at.get(&id).copied(), Some(&land));
        // A clan's takt freed its reservations (`ai.dll:0x10006580`).
        for clan in std::mem::take(&mut p.swept) {
            self.reserved.remove(&clan);
        }
        let Some(p) = self.progression.as_ref() else { return };
        for n in &notices {
            let says = p.say(n);
            self.says.extend(says);
        }
    }

    /// A round's flight is over (docs/29, "A beam outlives its round"): its hit, edge or range
    /// group runs on its effects, and it stays where it stopped for its controller's `+92` ms.
    fn spend(&mut self, round: Round, end: RoundEnd, now: f64) {
        let Some(kind) = self.battle.kinds.get(round.kind) else { return };
        // A round a blast destroyed already has its death time, set as it died.
        let gone = now + round.dying.map_or(kind.death_ms, |left| f64::from(left.max(0.0)) * 1000.0);
        for command in kind.ends[end as usize].clone() {
            match command {
                EffectCommand::Start(id, mode) => {
                    self.fx.restart(Owner::Round(round.id, id), now, Some(mode))
                }
                EffectCommand::Switch(id, on) => self.fx.switch(Owner::Round(round.id, id), on),
                EffectCommand::Delete(id) => self.fx.remove(Owner::Round(round.id, id)),
            }
        }
        self.spent.push((round, gone));
    }

    /// Node 0 of the unit that fired a round, in the world: the hero's for `None`, else the
    /// robot's whose target `owner` is.
    /// It is the matrix `AniMesh` slot `0x10` hands the effect manager for its argument 2: the
    /// node record's `+0x20`, the unit's placement and the node as posed (docs/29, "Not
    /// established").
    fn node_zero(&self, owner: Option<usize>) -> Option<Pose> {
        let robot = match owner {
            None => &self.hero.robot,
            Some(t) => &self.robots.iter().find(|(r, _)| *r == t)?.1,
        };
        Some(robot.placement().compose(&robot.chassis_pose(0)))
    }

    /// A round's control points in the world, as action 4's frame.
    fn round_frame(&self, r: &Round, points: [usize; 3]) -> Frame {
        let axes = round_axes(r);
        let world = |v: [f32; 3]| axes[0] * v[0] + axes[1] * v[1] + axes[2] * v[2];
        let at = |i: usize| {
            self.battle.kinds[r.kind]
                .points
                .get(i)
                .map_or((r.position, Vec3::Y), |p| (r.position + world(p.position), world(p.direction)))
        };
        Frame::from_points([at(points[0]), at(points[1]), at(points[2])])
    }

    /// What an event plays: a round's explosion where it struck or ran out, and a
    /// destroyed node's own.
    fn effects_for(&mut self, e: &Event, now: f64) {
        match e {
            Event::Struck { round, target, part, node, point } => {
                let kind = &self.battle.combat.kinds[round.kind];
                let Some(exp) = kind.hit.clone() else { return };
                let (surface, axis) = match (target, node) {
                    // A round a bubble stopped: its contact record is the object, node −2 and
                    // the sector, with no face (`Control.dll:0x1000d23f`–`0x1000d283`), which
                    // the damage stage gives surface 10 (`0x10011487`, `0x1001150b`), the
                    // `.exp`'s slot 11; and placement 7 turns it along the record's own vector,
                    // the unit vector from the bubble's centre to the hit the sector pick writes
                    // back (`0x1002c5da`–`0x1002c601`, `0x1002c84e`, `0x1002c9fd`).
                    (Some(t), None) => {
                        let centre = self.battle.combat.target(*t).map(|x| x.bubble_sphere().0);
                        let normal =
                            centre.map_or(-round.forward, |c| (*point - c).normalize_or(-round.forward));
                        (Some(NO_FACE_SURFACE), normal)
                    }
                    (None, _) => {
                        let face = self.ground.segment(round.previous, *point + round.forward * 0.01);
                        // A footing's faces are in no mesh, so they name no surface and the
                        // explosion stands on end, as it does on level ground.
                        let hit = face.and_then(|s| s.triangle);
                        let surface = hit.and_then(|t| self.surface(t));
                        let normal =
                            hit.map_or(Vec3::Z, |t| Vec3::from_array(self.ground.land.faces[t].normal));
                        (surface, normal)
                    }
                    (Some(t), Some(_)) => (self.struck_class(*t, *part, round, *point), -round.forward),
                };
                // Placement 7 turns the effect to the struck face; a round's `.exp` radius is its size.
                // Its lumps that name no material wear the round's own.
                let wear = self.battle.kinds.get(round.kind).map(|k| k.wear.clone());
                self.fx.explode(&exp, surface, Frame::along(*point, axis, 1.0), exp.radius, now, wear);
            }
            Event::Exploded { kind, point, forward, at_range: true } => {
                if let Some(exp) = self.battle.combat.kinds[*kind].range_end.clone() {
                    self.explode_in_the_air(&exp, *kind, *point, *forward, now);
                }
            }
            // A round a blast destroyed in the air: its node 0's `.exp` where that node is
            // (docs/26, "What a blast reaches").
            Event::Blown { round, point } => {
                if let Some(exp) = self.battle.combat.kinds[round.kind].hit.clone() {
                    self.explode_in_the_air(&exp, round.kind, *point, round.forward, now);
                }
            }
            // One of the other nodes of a round of more than one, its own `.exp`.
            Event::NodeWent { round, node, point } => {
                let nodes = &self.battle.combat.kinds[round.kind].nodes;
                if let Some(exp) = nodes.get(node - 1).and_then(|n| n.blast.clone()) {
                    self.explode_in_the_air(&exp, round.kind, *point, round.forward, now);
                }
            }
            Event::Staged { target, part, node } if *target == self.battle.combat.hero_index() => {
                self.hero_node_blast(*part, *node, now);
            }
            // A node's stage rising plays its `.exp` at its sphere's centre (docs/26).
            Event::Staged { target, part, node } => {
                let Some(Some(exp)) = self
                    .battle
                    .placed
                    .get(*target)
                    .and_then(|p| p.explosions.get(*part))
                    .and_then(|p| p.get(*node))
                    .cloned()
                else {
                    return;
                };
                let p = &self.battle.combat.targets[*target].parts[*part];
                let block = p.life.as_ref().and_then(|l| l.nodes.get(*node)).map_or(0, |l| l.block());
                let slots = p.mesh.nodes[*node].slot_index;
                let slot = [slots[block * SLOTS_PER_VARIANT], slots[0]].into_iter().find(|&s| s != NO_SLOT);
                let Some(slot) = slot.and_then(|s| p.mesh.slots.get(usize::from(s))) else { return };
                let (pose, sphere, scale) = (p.nodes[*node], slot.sphere, p.scale);
                let lost = p.life.as_ref().and_then(|l| l.nodes.get(*node)).map_or(0.0, |n| n.lost);
                let wear = self.owner_materials(*target);
                self.node_blast(&exp, &pose, sphere, scale, now, wear, crate::fx::Exploded::Target(*target));
                // A blast `.exp` is a hit as a round's is (`0x10011794`): `ratio × damage + the life
                // lost since the last stage check`, in its radius times the node's sphere's, about
                // that sphere's centre. Queued, as the game queues it on the object, for the next
                // frame. Only `o_tur_la_06`'s node 1 names one outside the rounds, on no shipped
                // design (docs/26, "Whose hit it is, and whom it spares").
                if exp.kind == parkan_formats::exp::HIT_AREA {
                    let [cx, cy, cz, r] = sphere;
                    let c = pose.apply([cx, cy, cz].map(|v| f64::from(v * scale)));
                    let centre = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
                    let ratio = self.battle.combat.targets[*target].level_ratio;
                    let events = self.battle.combat.node_blast(
                        *target,
                        *part,
                        *node,
                        centre,
                        exp.radius * r * scale,
                        ratio * exp.damage + lost,
                    );
                    self.pending_events.extend(events);
                }
            }
            _ => {}
        }
    }

    /// The `.exp` of a round that struck nothing, out of range or taken by a blast, at `point`: its
    /// contact record names no object and holds the world's up, (0, 0, 1), as every collision pass
    /// leaves it (`Control.dll:0x1001c0b4`-`0x1001c10f`). So it plays [`NO_FACE_SURFACE`]'s slot,
    /// or slot 0 where that is unset; and it stands on end under [`PLACE_CONTACT`], and under
    /// placement 0 lies along the round's second axis, the way it flies.
    fn explode_in_the_air(&mut self, exp: &Explosion, kind: usize, point: Vec3, forward: Vec3, now: f64) {
        let wear = self.battle.kinds.get(kind).map(|k| k.wear.clone());
        let axis = if exp.placement == PLACE_CONTACT { Vec3::Z } else { forward };
        self.fx.explode(exp, Some(NO_FACE_SURFACE), Frame::along(point, axis, 1.0), exp.radius, now, wear);
    }

    /// A destroyed node's explosion, on the node posed at `node` with its slot's `sphere`.
    /// Placement 0 is the node's second axis; a node's size is the radius × its sphere's. It is
    /// made on the object's own manager, so its lumps are lit by that object's draw (`by`).
    #[allow(clippy::too_many_arguments)]
    fn node_blast(
        &mut self,
        exp: &Explosion,
        node: &Pose,
        sphere: [f32; 4],
        scale: f32,
        now: f64,
        owner: Option<Rc<[String]>>,
        by: crate::fx::Exploded,
    ) {
        let [cx, cy, cz, r] = sphere;
        let c = node.apply([cx, cy, cz].map(|v| f64::from(v * scale)));
        let centre = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
        let y = parkan_formats::pose::rotate(node.rotation, [0.0, 1.0, 0.0]);
        let axis = Vec3::new(y[0] as f32, y[1] as f32, y[2] as f32);
        if let Some(id) =
            self.fx.explode(exp, None, Frame::along(centre, axis, 1.0), exp.radius * r * scale, now, owner)
        {
            self.fx.exploded.insert(id, by);
        }
    }

    /// The effects' point lights drawn on the landscape this frame (`Terrain.dll:0x1002a130`,
    /// docs/11, "What a light does to a surface"): for each light the shade emulates -- a point
    /// light, not owner-only, not flagged `0x20000000`, its range above 0 -- the light template
    /// over every drawn landscape face within its range, clipped to the face. Each comes with the
    /// template's look, the light's colour over its own length, and a quarter of that length,
    /// held at 2, as its alpha (`0x1002adb4`–`0x1002ae41`). `view` places a corner's depth, the
    /// vertex nudge taking it toward `eye` ([`light_nudge`]).
    ///
    /// No object takes the template: a mesh batch would need `0x800` in its batch word, which is
    /// the file's own -- the mesh hands the shade the stream-13 record's first dword out of a
    /// read-only view of the archive, or-ing in `0x20` alone (`AniMesh.dll:0x100134d0`) -- and 0
    /// of the 15153 shipped batches carry it. What lights an object is the shade's vertex
    /// lighter ([`Self::vertex_lights`]).
    ///
    /// The gate is face field 0's `0x200` ([`LANDSCAPE_LIT`]): the record the cell draw tests
    /// is the landscape's face query's own, which copies the face record's first dword into its
    /// `+0x3c` at every ask (`Terrain.dll:0x1001a52c`–`0x1001a531`). Every shipped face carries
    /// it, and so does every face a building's insertion lays, the footing's `0x300` among them
    /// (`0x1000d9d8`): the footing's band takes the disc as the ground does.
    ///
    /// STAND-IN: docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured -- the
    /// game draws the disc on the pieces of a cut face left outside a building's outer contour,
    /// which keep the face's own flags (docs/03, "What a basement face wears"); here a face whose
    /// centre is cut away is passed over whole, and one whose centre is not is drawn whole.
    pub fn light_discs(&self, eye: Vec3, view: Mat4) -> Vec<LightDisc> {
        use parkan_formats::landmesh::FLAGS_LIQUID_BED_BIT;
        use parkan_sim::effects::{LIGHT_NOT_EMULATED, LIGHT_OWNER_ONLY, light_disc};
        let Some(look) = self.fx.light_look else { return Vec::new() };
        let land = &self.ground.land;
        let mut out = Vec::new();
        for light in self.fx.lights(self.hero.time_ms) {
            if light.flags & (LIGHT_NOT_EMULATED | LIGHT_OWNER_ONLY) != 0 || light.range <= 0.0 {
                continue;
            }
            let length = light.colour.length();
            if length <= 0.0 {
                continue;
            }
            let tint = (light.colour / length).to_array();
            let alpha = 0.25 * length.min(2.0);
            let (p, r) = (light.position, light.range);
            for f in self.ground.faces_in([p.x - r, p.y - r], [p.x + r, p.y + r]) {
                let face = &land.faces[f];
                if face.flags & LANDSCAPE_LIT == 0 || face.flags & FLAGS_LIQUID_BED_BIT != 0 {
                    continue;
                }
                let tri = face.vertices.map(|v| Vec3::from_array(land.positions[usize::from(v)]));
                let centre = (tri[0] + tri[1] + tri[2]) / 3.0;
                if self.ground.cut(centre.x, centre.y) {
                    continue;
                }
                let polygon: Vec<(Vec3, [f32; 2])> = light_disc(tri, p, r)
                    .into_iter()
                    .map(|(q, uv)| (light_nudge(eye, q, (view * q.extend(1.0)).w), uv))
                    .collect();
                if polygon.len() >= 3 {
                    out.push(LightDisc { look, polygon, tint, alpha });
                }
            }
            // The footings' faces, flags `0x300`, within the light's box.
            for tri in self.ground.cuts().iter().flat_map(|c| &c.faces) {
                let (lo, hi) = (tri[0].min(tri[1]).min(tri[2]), tri[0].max(tri[1]).max(tri[2]));
                if lo.x > p.x + r || hi.x < p.x - r || lo.y > p.y + r || hi.y < p.y - r {
                    continue;
                }
                let polygon: Vec<(Vec3, [f32; 2])> = light_disc(*tri, p, r)
                    .into_iter()
                    .map(|(q, uv)| (light_nudge(eye, q, (view * q.extend(1.0)).w), uv))
                    .collect();
                if polygon.len() >= 3 {
                    out.push(LightDisc { look, polygon, tint, alpha });
                }
            }
        }
        out
    }

    /// The effects' point lights the vertices are lit with this frame (docs/11, "What a light
    /// does to a surface"): every draw item, an object's batch or a landscape cell's, carries
    /// the lights the shade gathered for it (`Terrain.dll:0x100457c5`, `0x1004482a`), and the
    /// item's render hands them, with its material, to the shade's own lighter
    /// (`0x1002ff31`–`0x1002ffa1`, `CShade::ShadeIndexedStrided` at `0x1004df70`). The gather
    /// (`0x100479c0`) keeps a point light whose range is not 0 and whose sphere meets the
    /// object's, an owner-only one (`0x80000000`) only on its owner. **`0x20000000` is not
    /// asked**: the lamps, the generator's ball and `mineglow` light as any other, and only
    /// the landscape's emulation passes them over.
    ///
    /// Each light comes with whom it lights. An owner-only light whose owner draws nothing a
    /// light could find here is left out. What a building's rooms shine on a unit in them is
    /// none of these: it is six lights of the unit's own ([`Play::room_light`]).
    ///
    /// STAND-IN: docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured -- a
    /// unit's parts are agents with a light manager each, and a round is one too; here an
    /// owner-only light on a unit's gun lights the whole unit, and one on a round lights nothing.
    pub fn vertex_lights(&self) -> Vec<VertexLight> {
        use crate::fx::Owner;
        use parkan_sim::effects::LIGHT_OWNER_ONLY;
        self.fx
            .owned_lights(self.hero.time_ms)
            .into_iter()
            .filter_map(|(owner, light)| {
                let lit = if light.flags & LIGHT_OWNER_ONLY == 0 {
                    Lit::Everything
                } else {
                    match owner {
                        Owner::Building(t, _)
                        | Owner::Gun(t, _, _)
                        | Owner::Shot(t, _)
                        | Owner::Shield(t, _) => Lit::Target(t),
                        Owner::Turret(_) | Owner::Chassis(_) => Lit::Hero,
                        // The lightning's effect hangs in the landscape's own manager
                        // (`Terrain.dll:0x10071a8d`); `env_lightning`'s light is kind 7, which
                        // is not owner-only, so it lights everything above.
                        Owner::World | Owner::Round(..) | Owner::Lode(_) | Owner::Lightning => return None,
                    }
                };
                Some(VertexLight { light, lit })
            })
            .collect()
    }

    /// Every effect sprite at the current time, as seen from `eye`: an instance that tests
    /// its point casts a ray to it from the eye, and nothing struck is in view
    /// (`docs/11-effects.md`, "Bit 8 and the tested point").
    ///
    /// The game tests **once per manager tick** -- the interval its next-test time is
    /// built from, `Effect.dll:0x10026a7c`, is 0 and nothing in the module writes it --
    /// which is what a test per frame here comes to; and the ray is the **sight ray's**
    /// query, which excludes no face class, so a lake surface hides what is behind it
    /// (docs/11, "How often the point is tested, and what the ray meets").
    ///
    /// Each instance is drawn at the **level** the shade answers for it through
    /// [`Play::lens`] (docs/11, "An instance's level"): not at all once it is under 4 pixels
    /// on the screen, or under 10 on a building, and with fewer of its bursts' and streams'
    /// particles from 70 pixels down, or 120.
    ///
    /// Every owner counts as seen here; [`Play::sprites_through`] is the same through a camera.
    pub fn sprites(&self, eye: Vec3) -> Vec<(usize, Sprite)> {
        self.fx.sprites_seen(
            self.hero.time_ms,
            eye,
            self.lens,
            |_, _, point| self.point_in_view(eye, point),
            |_, _| Some(true),
        )
    }

    /// [`Play::sprites`] through the camera `view_proj` draws with: an effect with `0x800`
    /// draws only while its owner is seen, and an owner in no cell the landscape's draw walks
    /// draws none (docs/11, "Which draw reaches a unit's own manager").
    pub fn sprites_through(&self, eye: Vec3, view_proj: glam::Mat4) -> Vec<(usize, Sprite)> {
        self.sprites_after_mirror(eye, view_proj, None, |_| false)
    }

    /// [`Play::sprites_through`] in a frame the water's mirror draws first, as it does under
    /// `REFLECTION_SHIFTED` (docs/03-terrain.md, "When it draws"). An instance keeps its test's
    /// answer for the rest of its manager's tick, and the first camera to draw it after the
    /// tick asks (`Effect.dll:0x10007ea1`–`0x10007f92`); between the two draws `sendEndOfRender`
    /// lets the managers' eyes go and keeps the answers (`Terrain.dll:0x1008445c`,
    /// `Effect.dll:0x10004d50`). So an instance the mirror draws is answered from the mirror's
    /// eye, for the scene too: one in a manager whose owner `mirrors` -- the landscape's, the
    /// atmosphere's, a building's, a tree's or a stone's, the classes 1, 3, 7 and 10 its object
    /// mask takes (`0x10081544`) -- whose owner the mirror sees, which stands inside the
    /// mirror's planes and is big enough there to draw (`0x10007e0a`–`0x10007e7b`). A beacon
    /// whose line from the mirrored eye meets the water sheet is lost from both
    /// (docs/03-terrain.md, "A sprite that goes without the depth test").
    pub fn sprites_after_mirror(
        &self,
        eye: Vec3,
        view_proj: glam::Mat4,
        mirror: Option<&crate::fx::Mirror>,
        mirrors: impl Fn(Owner) -> bool,
    ) -> Vec<(usize, Sprite)> {
        let planes = crate::fx::Planes::of(view_proj);
        let sight = crate::fx::Sight::through(crate::fx::Grid::of(&self.ground.land), eye, view_proj);
        self.fx.sprites_seen(
            self.hero.time_ms,
            eye,
            self.lens,
            |owner, instance, point| self.point_seen(owner, instance, point, eye, mirror, &mirrors),
            |owner, instance| self.owner_seen(owner, instance, &planes, &sight),
        )
    }

    /// The levels each effect instance is drawn at in a frame drawn from `eye` through
    /// `view_proj` after `mirror`, in [`crate::fx::Fx::instances`]' order, for
    /// [`crate::fx::Fx::drawn`]: the mirror's draw first, where it draws the instance, and then
    /// the scene's.
    ///
    /// The instance's draw reaches its emitters, which step its bursts' fall and turn its lumps,
    /// only where its owner's manager draws it -- the pass its header's `0x800` waits for, and
    /// an owner the landscape's draw walks -- where its sphere is inside the drawing camera's six
    /// planes, and at a level under 8 (`Effect.dll:0x10007d44`, `0x10007e0a`–`0x10007e7b`). The
    /// mirror draws it where [`Play::point_seen`] asks from the mirror's eye.
    pub fn effects_drawn(
        &self,
        eye: Vec3,
        view_proj: glam::Mat4,
        mirror: Option<&crate::fx::Mirror>,
        mirrors: impl Fn(Owner) -> bool,
    ) -> Vec<Vec<u32>> {
        use parkan_sim::effects::LEVEL_HIDDEN;
        let now = self.hero.time_ms;
        let planes = crate::fx::Planes::of(view_proj);
        let sight = crate::fx::Sight::through(crate::fx::Grid::of(&self.ground.land), eye, view_proj);
        self.fx
            .instances
            .iter()
            .map(|(owner, instance)| {
                let mut levels = Vec::new();
                let Some(sphere) = instance.sphere(now) else { return levels };
                if let Some(m) = mirror
                    && mirrors(*owner)
                    && self.mirror_sees(*owner, instance, &m.planes)
                    && m.holds(sphere.0, sphere.1)
                {
                    let level = instance.level(now, m.eye, m.lens);
                    if level < LEVEL_HIDDEN {
                        levels.push(level);
                    }
                }
                let pass = self.owner_seen(*owner, instance, &planes, &sight);
                if pass.is_some_and(|pass| crate::fx::draws(instance, pass))
                    && planes.hold(sphere.0, sphere.1)
                {
                    let level = instance.level(now, eye, self.lens);
                    if level < LEVEL_HIDDEN {
                        levels.push(level);
                    }
                }
                levels
            })
            .collect()
    }

    /// Whether `instance`'s tested `point` counts as in view in a frame drawn from `eye` after
    /// `mirror` ([`Play::sprites_after_mirror`]): asked from the mirror's eye where the mirror
    /// draws the instance, and from `eye` where it does not.
    pub fn point_seen(
        &self,
        owner: Owner,
        instance: &parkan_sim::effects::Instance,
        point: Vec3,
        eye: Vec3,
        mirror: Option<&crate::fx::Mirror>,
        mirrors: &impl Fn(Owner) -> bool,
    ) -> bool {
        let now = self.hero.time_ms;
        let from = match mirror {
            Some(m)
                if mirrors(owner)
                    && self.mirror_sees(owner, instance, &m.planes)
                    && instance.sphere(now).is_some_and(|(centre, radius)| m.holds(centre, radius))
                    && instance.level(now, m.eye, m.lens) < parkan_sim::effects::LEVEL_HIDDEN =>
            {
                m.eye
            }
            _ => eye,
        };
        self.point_in_view(from, point)
    }

    /// Whether the water's mirror hands `owner`'s manager a pass of 1 through its `planes`: the
    /// landscape's and the atmosphere's always do, and a mesh's asks its agent's sphere
    /// (`AniMesh.dll:0x10014c70`). The mirror's own walk of the landscape's cells is not taken.
    fn mirror_sees(
        &self,
        owner: Owner,
        instance: &parkan_sim::effects::Instance,
        planes: &crate::fx::Planes,
    ) -> bool {
        match owner {
            Owner::World | Owner::Lightning | Owner::Lode(_) | Owner::Turret(_) | Owner::Chassis(_) => true,
            Owner::Round(..) => planes.hold(instance.frame.origin, 0.0),
            Owner::Building(t, _) | Owner::Gun(t, _, _) | Owner::Shot(t, _) | Owner::Shield(t, _) => {
                self.battle.combat.targets.get(t).is_none_or(|target| {
                    let (centre, radius) = target.agent_sphere;
                    planes.hold(centre, radius)
                })
            }
        }
    }

    /// Whether an effect's tested point is in view from `eye`: the segment the sight ray's query
    /// is given starts **one unit out from the eye towards the point** (`Effect.dll:0x10007ee1`–
    /// `0x10007f4f`, the direction made unit by `g_FastProc`'s `+0x34`) and ends on the point
    /// itself, with no margin at either end.
    ///
    /// A lamp whose header leaves its point at its own place, as 21 of the 114 effects with
    /// `0x400` do, may have it on the very face it stands on, and the last bits of a float then
    /// say which side: the Main Teleport's two `f_balllight_r` sit on the vertices at its arch's
    /// tips (docs/11, "How often the point is tested, and what the ray meets").
    fn point_in_view(&self, eye: Vec3, point: Vec3) -> bool {
        let from = eye + (point - eye).normalize_or_zero();
        self.battle.combat.clear_line(&self.ground, from, point)
    }

    /// Whether `owner` hands its manager a pass of 1 through `planes`, or `None` where the
    /// landscape's draw through `sight` does not draw it at all.
    ///
    /// The landscape's and the atmosphere's managers always do (`Terrain.dll:0x1001c921`,
    /// `0x10070cd5`). An object of the map is drawn only from a cell the landscape's draw walks,
    /// and with the flag 1 that makes the pass 0 unless one of them is seen
    /// (`Terrain.dll:0x1001c89d`–`0x1001c900`); a seen mesh's asks its agent's sphere, which a
    /// building culls with too (`AniMesh.dll:0x10014c70`, `Terrain.dll:0x10058c5e`). The hero's
    /// own stands around the camera in its own view and in front of it in the outer, so it is
    /// seen in both. A round is taken at its own place, the sphere of a mesh that small, and is
    /// drawn wherever it is: every object of class 9 goes into the draw's map, unseen
    /// (`0x1001be21`–`0x1001bed2`), and is seen from a seen cell like any other.
    fn owner_seen(
        &self,
        owner: Owner,
        instance: &parkan_sim::effects::Instance,
        planes: &crate::fx::Planes,
        sight: &crate::fx::Sight,
    ) -> Option<bool> {
        match owner {
            Owner::World | Owner::Lightning | Owner::Lode(_) | Owner::Turret(_) | Owner::Chassis(_) => {
                Some(true)
            }
            Owner::Round(..) => {
                let at = instance.frame.origin;
                Some(sight.sphere(at, 0.0) == Some(true) && planes.hold(at, 0.0))
            }
            Owner::Building(t, _) | Owner::Gun(t, _, _) | Owner::Shot(t, _) | Owner::Shield(t, _) => {
                let Some(target) = self.battle.combat.targets.get(t) else { return Some(true) };
                let (centre, radius) = target.agent_sphere;
                sight.sphere(centre, radius).map(|seen| seen && planes.hold(centre, radius))
            }
        }
    }
}

/// Whether node `node` of a part with this life still has life; a part that takes no
/// damage always does.
pub fn node_alive(life: Option<&parkan_sim::damage::Life>, node: usize) -> bool {
    life.and_then(|l| l.nodes.get(node)).is_none_or(|l| !l.destroyed)
}

/// The yaw the hero leaves a bot at `bot` with, put out at `place` (`iron3d.dll:0x10063699`,
/// docs/39, "Leaving"). With F the unit vector from the place to the bot across the ground, the
/// game writes the rows (−F × z, place x), (−F, place y), (z, place z) and hands the matrix to the
/// hero's control system as it is (`Control.dll:0x10004690`) and to its object as its world
/// matrix (`IGameObject` slot 7, kind 2). A unit's forward axis is that matrix's y column, as
/// the own panel's camera reads it (`0x1004186f`), which is (F.x, −F.y): the hero faces the bot
/// from the places due +x and −x of it, faces away from those due +y and −y, and stands
/// side-on at the four between.
pub fn leave_yaw(place: Vec3, bot: Vec3) -> f32 {
    let f = (bot - place).with_z(0.0).normalize_or(Vec3::Y);
    // The engine's yaw turns +y to (−sin, cos): facing (F.x, −F.y).
    (-f.x).atan2(-f.y)
}

/// The component test's turret half (`iron3d.dll:0x10076d30`): `robot`, which is `target` in
/// the battle, has a class-1 component and the node it names has life left — its property
/// `0x52`, that node's life over its maximum, above 0 (docs/39, "Boarding").
fn turret_alive(robot: &Robot, target: &Target) -> bool {
    robot.turret_life().is_some_and(|(p, n)| node_alive(target.parts.get(p).and_then(|x| x.life.as_ref()), n))
}

/// A node's condition, its life over its maximum (docs/23, "What a value id is"), and whether
/// its last stage has hidden it, which is what takes it out of the load (`0x10011920`): a part
/// still in the air has not been yet, and a building's never-hidden shell never is. A part that
/// takes no damage is whole.
pub fn node_share(life: Option<&parkan_sim::damage::Life>, node: usize) -> (f32, bool) {
    match life.and_then(|l| l.nodes.get(node)) {
        Some(l) if l.max > 0.0 => ((l.life / l.max).clamp(0.0, 1.0), l.hidden()),
        Some(l) => (if l.destroyed { 0.0 } else { l.fraction() }, l.hidden()),
        None => (1.0, false),
    }
}

/// The hit points an object has left and those it would have whole, properties 38 and 54
/// (`Control.dll:0x100138b0`): its nodes' life over the share of a small hit its armour keeps,
/// plus its shield, as it stands or full. One control system holds every part's nodes, so the one
/// armour covers them.
fn hit_points_of<'a>(lives: impl Iterator<Item = &'a Life> + Clone, shield: Option<&Shield>) -> (f32, f32) {
    use parkan_sim::progression::hit_points;
    let (left, full) = lives.clone().fold((0.0, 0.0), |(l, f), life| (l + life.total(), f + life.full()));
    let kept = lives.clone().find_map(|l| l.armour).map(|a| a.0);
    let (held, held_full) = shield.map_or((0.0, 0.0), |s| (s.held(), s.held_full()));
    (hit_points(left, kept, held), hit_points(full, kept, held_full))
}

/// What the clan areal map's record of a unit has an engagement weigh it by.
fn worth<'a>(
    lives: impl Iterator<Item = &'a Life> + Clone,
    shield: Option<&Shield>,
    machine: Option<&Robot>,
) -> Worth {
    let (left, whole) = hit_points_of(lives, shield);
    let rate = machine.map_or(0.0, |m| m.guns.iter().map(Gun::damage_a_second).sum());
    Worth { left, whole, rate }
}

/// What a detection shield's cuts are multiplied by (`Control.dll:0x1002bd94`): its node's life
/// over its maximum × its level, the level of channel 5 it draws on.
fn detect_shield_share(
    power: Option<&crate::power::Power>,
    life: impl Fn(usize, usize) -> (f32, bool),
) -> f32 {
    let Some(p) = power else { return 1.0 };
    let node = p.detection.and_then(|(_, _, node)| node);
    node.map_or(1.0, |(part, n)| life(part, n).0) * p.levels[5]
}

/// A unit handed to the player (`iron3d.dll:0x10074ff0`): its turret lock, property 179, is
/// set at auto-driver level 0 (`0x100750fd`) and clear otherwise (docs/30, "The hull follows
/// the turret"). `turret` says whether the take gives the player its turret, as levels 0 and 1
/// do and 2 does not: the turret then looks ahead with its pitch value at 0.5, and the setter
/// that tells it so is what moves the lead ([`parkan_sim::turret::Rig::hand_over`]). The AI's
/// aiming never reached the lead (`0x1002874d` writes past the setter), so a turret that was
/// tracing a point hands the lead that point's world x, and the hull swings by it.
fn take_over(robot: &mut Robot, lock: bool, turret: bool) {
    robot.rig.traced = None;
    if turret {
        robot.walker.body.lead = robot.rig.hand_over(robot.walker.body.lead);
    }
    robot.walker.body.turret_lock = lock;
}

/// A unit's order list and task stack emptied, as its behaviour's mode setter empties them each
/// time its movement flag `0x10` turns over (`Behavior.dll:0x1000689f`-`0x100068b4`): as the
/// player takes it at level 0, and as that player lets go of it or raises the level to 1. So it
/// reads *no order* from the moment it is boarded until it is ordered again (docs/40, "A take
/// empties the order list").
fn clear_orders(robot: &mut Robot) {
    robot.behaviour.tasks = vec![Task::Stop];
    robot.order = None;
}

/// A unit let go (control message 7 with 0, `Control.dll:0x10031a38`): the turret lock is off,
/// and nothing in the message writes the spin (`0x10031a58` clears the strafe angle alone). The
/// same message sets the Wizard's mode to 0, so it follows from its next takt (`Wizard.dll:
/// 0x10003c4a`), and with its points cleared by the take it holds: a segment from the hull's own
/// forward axis to itself, whose spin is 0 (`0x10002ee1`-`0x10002f2d`, `0x100034c0`). So what
/// the unit keeps is the last step's spin for as long as its next takt takes, and the engine,
/// whose let-go runs between the takts, writes that 0 itself.
fn let_go(robot: &mut Robot) {
    let body = &mut robot.walker.body;
    body.turret_lock = false;
    body.spin_set = [0.0; 3];
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use parkan_formats::mesh::{Batch, Mesh, NO_SLOT, Node, Slot};
    use parkan_formats::pose::IDENTITY;

    use super::*;

    /// One node facing -y at y = 5: a left triangle in batch 0 and a right one in batch 1,
    /// whose material byte is 2 with the high byte set.
    fn panel() -> Part {
        let batch = |material: u16, first: u16| Batch {
            flags: 0,
            material,
            flag: 0,
            room: parkan_formats::mesh::NO_ROOM,
            first_index: first * 3,
            index_count: 3,
            first_vertex: 0,
            vertex_count: 4,
        };
        let mesh = Mesh {
            name: "panel".into(),
            positions: vec![[-2.0, 5.0, -1.0], [0.0, 5.0, -1.0], [0.0, 5.0, 1.0], [2.0, 5.0, -1.0]],
            normals: Vec::new(),
            uv: Vec::new(),
            lightmap_uv: Vec::new(),
            triangles: vec![[0, 1, 2], [1, 3, 2]],
            nodes: vec![Node {
                name: "panel".into(),
                flags: 0,
                parent: 0xFFFF,
                anim_start: 0xFFFF,
                fallback_key: 0,
                slot_index: std::array::from_fn(|k| if k == 0 { 0 } else { NO_SLOT }),
            }],
            slots: vec![Slot {
                first_triangle: 0,
                triangle_count: 2,
                first_batch: 0,
                batch_count: 2,
                aabb_min: [0.0; 3],
                aabb_max: [0.0; 3],
                sphere: [0.0; 4],
                area: 0.0,
                volume: 0.0,
            }],
            batches: vec![batch(0, 0), batch(0xFF02, 1)],
            face_two_sided: Vec::new(),
            face_flags: vec![0, 0],
            face_normals: vec![[0.0, -1.0, 0.0]; 2],
            face_links: Vec::new(),
            keys: Vec::new(),
            frame_map: Vec::new(),
            frame_count: 0,
            sphere: None,
            corners: None,
            room_lights: Vec::new(),
        };
        Part {
            mesh: Rc::new(mesh),
            nodes: vec![IDENTITY],
            scale: 1.0,
            life: None,
            portals: Rc::default(),
            host: None,
        }
    }

    /// The knock-off's launch (`Control.dll:0x100102a0`) and the flight update
    /// (`0x100131da`-`0x100133fe`), docs/26, "How a knocked-off part flies".
    #[test]
    fn a_knocked_off_part_leaves_at_the_hits_push_over_its_mass_and_turns_about_its_boxs_middle() {
        use parkan_sim::damage::{Blow, Launch};
        let launch = |at: [f32; 3], damage: f32, mass: f32| Launch {
            node: 1,
            blow: Blow { at, along: None, damage },
            mass,
            standing: vec![1],
        };
        let origin = Pose { translation: [10.0, 0.0, 5.0], rotation: IDENTITY.rotation };
        // A blast 4 m under and 3 m back of a 500 kg part whose box's middle stands 1 m off its
        // origin: 2,000 × 0.08 ÷ 500 = 0.32 m/ms, held to 0.03, from the blast to the middle.
        let centre = Vec3::new(11.0, 0.0, 5.0);
        let f = Flight::launched(0, 0, 1, 100.0, origin, centre, &launch([8.0, 0.0, 1.0], 2000.0, 500.0));
        let away = (centre - Vec3::new(8.0, 0.0, 1.0)).normalize();
        assert!((f.velocity - away * 0.03).length() < 1e-7, "{}", f.velocity);
        assert_eq!((f.pivot, f.end_ms), (Vec3::new(1.0, 0.0, 0.0), 3100.0));
        // The turn: the push along the blast-to-origin way crossed with the blast-to-middle way,
        // 0.32 × sin of the angle between them, held to 0.01 rad/ms.
        let u = (Vec3::new(10.0, 0.0, 5.0) - Vec3::new(8.0, 0.0, 1.0)).normalize() * 0.32;
        let turn = u.cross(away);
        assert!(f.turning && (f.spin - turn.length().min(0.01)).abs() < 1e-7, "{}", f.spin);
        assert!((f.axis - turn.normalize()).length() < 1e-6 && f.axis.y.abs() > 0.99);

        // A light hit on a heavy part: 150 × 0.08 ÷ 6,000 = 0.002 m/ms, 2 m/s, and a hit straight
        // through the middle's way gives no turn at all.
        let f = Flight::launched(
            0,
            0,
            1,
            0.0,
            origin,
            Vec3::new(10.0, 0.0, 5.0),
            &launch([10.0, -3.0, 5.0], 150.0, 6000.0),
        );
        assert!((f.velocity - Vec3::new(0.0, 0.002, 0.0)).length() < 1e-7);
        assert!(!f.turning && f.spin < 1e-9);

        // Each update: the velocity's z loses g × dt × 1e-6, then it moves by the velocity, so
        // after a second of 60 steps it has fallen 10 × (1 + 2 + ... + 60) × (1/60)² m.
        let mut f = f;
        let step = 1000.0 / 60.0;
        for k in 1..=60 {
            f.advance(f64::from(k) * step);
        }
        let fallen = 10.0 * (60.0 * 61.0 / 2.0) * (step as f32 / 1000.0).powi(2);
        assert!((f.velocity.z + 0.01).abs() < 1e-6, "10 m/s down after a second: {}", f.velocity.z);
        assert!((f.moved.z + fallen).abs() < 1e-3 && (f.moved.y - 2.0).abs() < 1e-3, "{}", f.moved);
        let p = f.pose().translation;
        assert!((p[1] - 2.0).abs() < 1e-3 && (p[2] - 5.0 + f64::from(fallen)).abs() < 1e-3, "{p:?}");

        // Turning with no velocity, the pivot stands still and the origin goes round it.
        let mut f = Flight::launched(
            0,
            0,
            1,
            0.0,
            origin,
            Vec3::new(11.0, 0.0, 5.0),
            &launch([8.0, 0.0, 1.0], 2000.0, 500.0),
        );
        f.velocity = Vec3::ZERO;
        let quarter = std::f32::consts::FRAC_PI_2 / f.spin;
        f.velocity.z = GRAVITY * quarter * 1e-6;
        f.advance(f64::from(quarter));
        let pose = f.pose();
        let pivot = pose.apply([1.0, 0.0, 0.0]);
        assert!(
            (Vec3::from_array(pivot.map(|v| v as f32)) - Vec3::new(11.0, 0.0, 5.0)).length() < 1e-3,
            "{pivot:?}"
        );
        let o = Vec3::from_array(pose.translation.map(|v| v as f32));
        assert!(
            (o.distance(Vec3::new(11.0, 0.0, 5.0)) - 1.0).abs() < 1e-3 && (o.x - 11.0).abs() < 1e-3,
            "{o}"
        );
    }

    /// `0x100118cd`-`0x100118e2`: only the last stage's hiding takes a node out of the load, so a
    /// part still flying off and a building's shell, both at 0 life, keep their weight.
    #[test]
    fn only_a_node_its_last_stage_has_hidden_leaves_the_load() {
        use parkan_sim::damage::Life;
        let mut life = Life::new(&[], vec![None, Some(0), Some(0)], vec![false; 3], 1.0, 1.0)
            .staged(&[1, 1, 1], &[false, false, true]);
        for n in &mut life.nodes {
            n.max = 100.0;
            n.life = 100.0;
        }
        assert_eq!(node_share(Some(&life), 1), (1.0, false));
        // At 0 life it is knocked off, and flies for three seconds.
        let blow = parkan_sim::damage::Blow { at: [0.0; 3], along: None, damage: 100.0 };
        life.strike(1, 100.0, blow);
        life.takt(0.0);
        assert_eq!(node_share(Some(&life), 1), (0.0, false), "in the air");
        life.takt(1.0e9);
        assert_eq!(node_share(Some(&life), 1), (0.0, true), "down, and hidden");
        // A shell at 0 life is never hidden.
        life.lose(2, 100.0);
        life.takt(1.0e9);
        assert_eq!(node_share(Some(&life), 2), (0.0, false), "the shell stays");
    }

    /// `iron3d.dll:0x10063699`: the hero put out of a bot faces (F.x, −F.y), F the unit vector
    /// from its place to the bot: towards the bot from the places due ±x of it, away from it at
    /// those due ±y, and side-on between.
    #[test]
    fn the_hero_put_out_of_a_bot_faces_the_mirror_of_the_bot_about_x() {
        let bot = Vec3::new(100.0, 200.0, 160.0);
        let facing = |i: usize| {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            let place = bot + Vec3::new(a.cos(), a.sin(), 0.0) * 13.43;
            let body = parkan_sim::motion::Body::new(place, leave_yaw(place, bot));
            let toward = (bot - place).with_z(0.0).normalize();
            (body.forward(), toward)
        };
        for i in [0, 4] {
            let (forward, toward) = facing(i);
            assert!(forward.distance(toward) < 1e-5, "place {i}: {forward} faces the bot {toward}");
        }
        for i in [2, 6] {
            let (forward, toward) = facing(i);
            assert!(forward.distance(-toward) < 1e-5, "place {i}: {forward} faces away from {toward}");
        }
        for i in [1, 3, 5, 7] {
            let (forward, toward) = facing(i);
            assert!(forward.dot(toward).abs() < 1e-5, "place {i}: {forward} side-on to {toward}");
            assert!((forward - Vec3::new(toward.x, -toward.y, 0.0)).length() < 1e-5);
        }
    }

    #[test]
    fn a_strike_names_the_wear_entry_of_the_batch_it_struck() {
        let wear: Vec<String> = ["B_SKIN", "B_GLASS", "R_H_01"].map(String::from).into();
        let part = panel();
        let at = |x: f32| struck_wear(&part, &wear, Vec3::new(x, 0.0, -0.5), Vec3::new(x, 10.0, -0.5));
        assert_eq!(at(-1.0), Some("B_SKIN"));
        assert_eq!(at(1.0), Some("R_H_01"), "the material byte's low byte indexes the wear");
        assert_eq!(at(5.0), None, "a miss");
    }

    /// `Control.dll:0x1001e05f`, `0x1001e0db`: a pair with a contact record on both sides
    /// shares its push by the squares of the two masses, and one with a record on one side
    /// takes it whole. Mission 01's hero weighs 3,300 kg, its enemy `tut1_e1` 3,239 and the
    /// neutral flyer `tut1_mf1` 25,699 (*measured*, docs/24).
    #[test]
    fn a_pair_of_units_shares_its_push_by_mass_squared_and_a_tree_gives_it_whole() {
        assert_eq!(share(0.0, 3300.0), 1.0, "a tree, a stone or a building carries no mass");
        assert_eq!(share(3300.0, 0.0), 1.0, "and neither does what has no contact record");
        let even = share(3239.0, 3300.0);
        assert!((even - 0.4907).abs() < 5e-4, "{even}");
        let shoved = share(25699.0, 3300.0);
        assert!((shoved - 0.9835).abs() < 5e-4, "the hero gives way to the flyer: {shoved}");
        let held = share(3300.0, 25699.0);
        assert!((held - 0.0165).abs() < 5e-4, "and the flyer barely moves: {held}");
        assert!((shoved + held - 1.0).abs() < 1e-6, "the two shares are one push");
    }

    /// A wall across x = 0 facing +x, 30 high, with a doorway through it from y = -11.1 to
    /// 11.1: the Large Factory's west door is 22.2 wide.
    fn doorway() -> Solid {
        use parkan_sim::solid::{SolidFace, SolidNode};

        let face = |a, b, c| SolidFace {
            a,
            b,
            c,
            normal: Vec3::X,
            triangle_flags: 0,
            batch_flags: 0,
            surface: None,
            damage_rate: 0.0,
            skin: None,
            links: [parkan_sim::solid::NO_LINK; 3],
        };
        let mut faces = Vec::new();
        for (lo, hi) in [(-40.0, -11.1), (11.1, 40.0)] {
            let (a, b, c, d) = (
                Vec3::new(0.0, lo, 0.0),
                Vec3::new(0.0, hi, 0.0),
                Vec3::new(0.0, hi, 30.0),
                Vec3::new(0.0, lo, 30.0),
            );
            faces.extend([face(a, b, c), face(a, c, d)]);
        }
        let (centre, radius) = (Vec3::new(0.0, 0.0, 15.0), 45.0);
        let nodes = vec![SolidNode {
            centre,
            radius,
            faces: 0..faces.len(),
            part: 0,
            node: 0,
            open: false,
            pose: None,
        }];
        Solid { centre, radius, ground: true, present: true, mass: 0.0, faces, nodes }
    }

    /// `Control.dll:0x1001dc9d`, `0x1001df8f`: the pass finds its pairs by the agent's sphere
    /// and the pair pushes out the node sphere, held to 7.5 on a robot. The LSW-3 Warrior the
    /// AI builds on *The Convoy* (`AI_LS_10.dat`) has an agent sphere of 13.72 and a node sphere
    /// of 9.59: standing in a doorway 22.2 wide, 6 m from the wall, its agent sphere reaches
    /// both jambs, 12.6 off, and what the pair pushes out reaches neither.
    #[test]
    fn a_pair_pushes_out_the_node_sphere_held_to_seven_and_a_half_not_the_agents() {
        let lists = CellLists::default();
        let none = Buildings { targets: &[], units: &[], lists: &lists };
        let solids = [doorway()];
        let at = Vec3::new(6.0, 0.0, 5.0);
        let sweep = |radius| Sweep { from: at, to: at, radius };
        let pushed =
            |pair: f32| collision_push(&solids, none, sweep(13.72), sweep(pair), None, None, 40_000.0, false);
        assert_eq!(solid::pair_radius(9.59, true), 7.5);
        assert_eq!(pushed(solid::pair_radius(9.59, true)), Vec3::ZERO, "the held node sphere passes");
        let agent = pushed(13.72);
        assert!(agent.x > 1.0 && agent.y.abs() < 1e-3, "the agent's would be pushed back in: {agent}");
        // An animal's node sphere goes whole, and a robot's is held however large it is.
        assert_eq!(solid::pair_radius(29.57, false), 29.57);
        assert_eq!(solid::pair_radius(41.47, true), 7.5);
        assert_eq!(solid::pair_radius(1.59, true), 1.59);
        // The pass's own test is the agent's sphere: a mover whose agent sphere is clear of the
        // obstacle's is never paired with it, whatever its other sphere would meet.
        let far = Vec3::new(70.0, 0.0, 15.0);
        let clear = Sweep { from: far, to: far, radius: 13.72 };
        let inside = Sweep { from: Vec3::new(3.0, 20.0, 5.0), to: Vec3::new(3.0, 20.0, 5.0), radius: 7.5 };
        assert_eq!(collision_push(&solids, none, clear, inside, None, None, 40_000.0, false), Vec3::ZERO);
        assert!(collision_push(&solids, none, inside, inside, None, None, 40_000.0, false).x > 1.0);
    }

    /// `Control.dll:0x1001f585`, `0x1001c1da`-`0x1001c24f`: a mover standing on a building has
    /// left the world's collision manager for that building's, and the world's pass, which is
    /// what lists a mover with a building, pairs its own members alone. So on a building a
    /// mover meets that building, with no swept test, and no other building, tree or stone;
    /// the units it still meets, which that building's pass holds.
    #[test]
    fn a_mover_standing_on_a_building_is_paired_with_that_building_alone() {
        let lists = CellLists::default();
        let none = Buildings { targets: &[], units: &[], lists: &lists };
        // Two walls 2 apart, both facing the mover at x = 3: either pushes it out to x = 7.5.
        let (near, mut far) = (doorway(), doorway());
        far.faces.iter_mut().for_each(|f| {
            for v in [&mut f.a, &mut f.b, &mut f.c] {
                v.x += 2.0;
            }
        });
        let mut unit = doorway();
        unit.mass = 40_000.0;
        unit.faces.iter_mut().for_each(|f| {
            for v in [&mut f.a, &mut f.b, &mut f.c] {
                v.x += 2.0;
            }
        });
        let at = Vec3::new(3.0, 20.0, 5.0);
        let sweep = Sweep { from: at, to: at, radius: 7.5 };
        let pushed =
            |solids: &[Solid], on| collision_push(solids, none, sweep, sweep, None, on, 40_000.0, false).x;
        let both = [near.clone(), far.clone()];
        // On the landscape it meets both: the farther wall has the last word, 4.5 + 2.
        assert!((pushed(&both, None) - 6.5).abs() < 1e-3, "{}", pushed(&both, None));
        // On the near one it meets the near one alone, and on the far one the far one alone.
        assert!((pushed(&both, Some(0)) - 4.5).abs() < 1e-3, "{}", pushed(&both, Some(0)));
        assert!((pushed(&both, Some(1)) - 6.5).abs() < 1e-3, "{}", pushed(&both, Some(1)));
        // The building it stands on needs no meeting of spheres: it is the pass's own context.
        let mut small = near.clone();
        small.radius = 0.5;
        small.centre = Vec3::new(0.0, -300.0, 0.0);
        assert_eq!(pushed(std::slice::from_ref(&small), None), 0.0, "out of its sphere, on the landscape");
        assert!((pushed(std::slice::from_ref(&small), Some(0)) - 4.5).abs() < 1e-3);
        // A unit is a member or a visitor of that pass like the mover: it is met as ever, by
        // half the push where the two weigh the same.
        let with_unit = [near, unit];
        assert!((pushed(&with_unit, Some(0)) - (4.5 + 1.0)).abs() < 1e-3, "{}", pushed(&with_unit, Some(0)));
    }
}
