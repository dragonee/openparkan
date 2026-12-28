//! The effects a mission plays: templates from `effects.rlb`, and instances on
//! barrels, rounds and explosions. See `docs/11-effects.md`.

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

use anyhow::{Context, Result};
use glam::{Mat4, Vec3, Vec4};
use parkan_formats::exp::Explosion;
use parkan_formats::fxid::{self, Effect};
use parkan_formats::gamedir;
use parkan_formats::nres::Archive;
use parkan_sim::effects::{
    Arm, Cue, Frame, Instance, LEVEL_HIDDEN, Lens, PointLight, Rng, Sprite, debris_material,
};
use serde::{Deserialize, Serialize};

use crate::textures::{Animation, LERP_AMBIENT, Phase, TextureStore};

/// The surfaces an `.exp` names a slot for: slot surface + 1 plays on surface 0..10.
pub const SURFACES: u8 = 11;

/// Whose effect manager an explosion was made on: the exploding object's (`Control.dll:
/// 0x100117d9`, `0x100117f7`). Its lumps are drawn inside that object's draw and lit with the
/// list that draw gathered (docs/11, "Type 10 is a lump of geometry"); the engine's explosions
/// hang in the world, and this is what it keeps of the object for their lumps' light.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Exploded {
    /// The hero's own node.
    Hero,
    /// A node of target `t`, a unit's, a building's, a tree's or a stone's.
    Target(usize),
    /// A round, struck, run out or blown in the air.
    Round,
}

/// What an instance hangs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Owner {
    /// Placed once, in the world.
    World,
    /// One of a round's load-group effects: the round's id, and the record's id its groups
    /// name it by. It stays while the round is in the world, its flight over or not.
    Round(u64, i32),
    /// One of the hero turret's load-group effects, by its record's id.
    Turret(i32),
    /// One of the hero chassis's load-group effects on a node, by its record's id.
    Chassis(i32),
    /// One of a placed object's load-group effects, a building's, a tree's, a stone's or a
    /// unit's: its target, and its part's number × 0x10000 plus its record's id.
    Building(usize, i32),
    /// One of a fitted gun's load-group effects: the target, the gun, and its record's id.
    Gun(usize, usize, i32),
    /// An effect a fitted gun's shot group created as a stroke started: the target and the gun.
    Shot(usize, usize),
    /// A mineral lode's plume, by the lode's index.
    Lode(usize),
    /// One of the three instances of a target's shield effect a hit plays (`0x10025ca0`).
    Shield(usize, usize),
    /// The lightning object's one instance of its effect (`Terrain.dll:0x10071a8d`).
    Lightning,
}

impl Owner {
    /// The target the instance hangs on, where it hangs on one: a building's or a tree's own
    /// load group, and the guns and the shield fitted to a target, which are its agent's.
    pub fn target(self) -> Option<usize> {
        match self {
            Owner::Building(t, _) | Owner::Gun(t, _, _) | Owner::Shot(t, _) | Owner::Shield(t, _) => Some(t),
            _ => None,
        }
    }
}

/// Where an instance's node stands now ([`Fx::follow`]).
#[derive(Clone, Copy, Debug)]
pub struct Placing {
    pub frame: Frame,
    pub value: Option<f32>,
    pub gone: bool,
    pub damaged: bool,
}

/// The camera's six planes in the world, each facing in, its length 1 (the camera's `+0x1f0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planes(pub [Vec4; 6]);

impl Planes {
    /// The six of a view-projection whose depth runs 0 to 1, as the renderer's does.
    pub fn of(view_proj: Mat4) -> Planes {
        let (x, y, z, w) = (view_proj.row(0), view_proj.row(1), view_proj.row(2), view_proj.row(3));
        Planes([w + x, w - x, w + y, w - y, z, w - z].map(|p| p / p.truncate().length().max(f32::EPSILON)))
    }

    /// Whether a sphere is inside all six: nothing of it may lie at or past its own radius on
    /// the outer side of any (`AniMesh.dll:0x10014c3d`–`0x10014c70`).
    pub fn hold(&self, centre: Vec3, radius: f32) -> bool {
        self.0.iter().all(|p| p.truncate().dot(centre) + p.w > -radius)
    }
}

/// How far along the camera's forward axis the landscape's draw stands the four far corners of
/// its five points: group 0's pass 0's far plane, which `CBufferingCamera::GetFrustum` takes from
/// the prim buffer's layer (0, 0) (`Terrain.dll:0x100823e6`–`0x10082427`, `0x10032aa0`,
/// `0x10031bd0`), whatever the camera's own far.
pub const SIGHT_FAR: f32 = 700.0;
/// The same pass's near plane, the frustum's sixth plane.
pub const SIGHT_NEAR: f32 = 0.5;
/// The z a cell's box is given for the walk's test, whatever ground it holds
/// (`Terrain.dll:0x1001bf1e`–`0x1001c019`).
pub const CELL_Z: [f32; 2] = [-100.0, 500.0];

/// The landscape's own grid of cells: its origin, a cell's size and how many across and down,
/// as `CLandscape` keeps them (docs/03, "The file states the grid").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub lo: [f32; 2],
    pub cell: [f32; 2],
    pub size: [usize; 2],
}

impl Grid {
    /// The grid `land` states, one cell over the whole map where it states none.
    pub fn of(land: &parkan_formats::landmesh::LandMesh) -> Grid {
        let (lo, hi) = land.bounds();
        let own = land.cell_size();
        Grid {
            lo: [lo[0], lo[1]],
            cell: [0, 1].map(|a| if own[a] > 0.0 { own[a] } else { (hi[a] - lo[a]).max(1.0) }),
            size: [0, 1].map(|a| land.grid[a].max(1)),
        }
    }

    /// The cell `v` lies in on axis `a`, `floor((v − x0) ÷ cell)` held to the grid.
    fn index(&self, v: f32, a: usize) -> usize {
        (((v - self.lo[a]) / self.cell[a]).floor().max(0.0) as usize).min(self.size[a] - 1)
    }
}

/// What the landscape's draw makes of its map's objects through one camera (docs/11, "Which draw
/// reaches a unit's own manager"). The camera hands it **five points**: the eye, its matrix's
/// fourth column, and the four corners of the far rectangle, [`SIGHT_FAR`] along its forward
/// axis and that times the tangent of half its field across, times the viewport's height over
/// its width up (`Terrain.dll:0x1008c3a9`–`0x1008c484`). The draw walks the cells of their
/// bounding rectangle across the ground, held to the grid, and no others; a cell is **seen**
/// unless all eight corners of its box lie outside one of the frustum's planes, the eye's own
/// without asking (`0x1001b9f1`–`0x1001c1b8`). An object is filed in every cell the square
/// about its sphere covers (`0x1001f40b`–`0x1001f537`): it is drawn if any of them is walked,
/// and seen if any of those is seen.
#[derive(Clone, Debug)]
pub struct Sight {
    grid: Grid,
    /// The walked rectangle's cells, first and last on each axis.
    from: [usize; 2],
    to: [usize; 2],
    /// Whether each of them is seen, row by row.
    seen: Vec<bool>,
    /// Whether each of them lies wholly inside the six planes: every corner of its box inside
    /// every plane, and never the eye's own, which is seen without asking (`0x1001c0c0`–
    /// `0x1001c19f`, the byte at `ebp − 0xe4`). The cell draw tests each face of any other
    /// seen cell against the planes (`0x1001c2e8`–`0x1001c315`, `CShade +0xca8`).
    inside: Vec<bool>,
    /// The six planes, each facing in.
    planes: Vec<(Vec3, f32)>,
}

impl Sight {
    /// The walk from `eye` with the far rectangle's four `corners`, in order round it.
    pub fn new(grid: Grid, eye: Vec3, corners: [Vec3; 4]) -> Sight {
        let points = [eye, corners[0], corners[1], corners[2], corners[3]];
        let from = [0, 1].map(|a| grid.index(points.iter().map(|p| p[a]).fold(f32::MAX, f32::min), a));
        let to = [0, 1].map(|a| grid.index(points.iter().map(|p| p[a]).fold(f32::MIN, f32::max), a));
        let far = corners.iter().copied().sum::<Vec3>() / 4.0;
        let forward = (far - eye).normalize_or(Vec3::X);
        // Each plane faces in: its normal and its offset, a point inside where n · p + d ≥ 0.
        let facing_in = |n: Vec3, at: Vec3| {
            let n = if n.dot(far - at) < 0.0 { -n } else { n };
            (n, -n.dot(at))
        };
        let mut planes = Vec::with_capacity(6);
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            planes.push(facing_in((a - eye).cross(b - eye).normalize_or_zero(), eye));
        }
        planes.push((-forward, forward.dot(far)));
        planes.push((forward, -forward.dot(eye + forward * SIGHT_NEAR)));
        let own = (grid.index(eye.x, 0), grid.index(eye.y, 1));
        let mut seen = Vec::new();
        let mut inside = Vec::new();
        for y in from[1]..=to[1] {
            for x in from[0]..=to[0] {
                let (lo, hi) = (
                    Vec3::new(
                        grid.lo[0] + x as f32 * grid.cell[0],
                        grid.lo[1] + y as f32 * grid.cell[1],
                        CELL_Z[0],
                    ),
                    Vec3::new(
                        grid.lo[0] + (x + 1) as f32 * grid.cell[0],
                        grid.lo[1] + (y + 1) as f32 * grid.cell[1],
                        CELL_Z[1],
                    ),
                );
                let corner = |k: usize| {
                    Vec3::new(
                        if k & 1 == 0 { lo.x } else { hi.x },
                        if k & 2 == 0 { lo.y } else { hi.y },
                        if k & 4 == 0 { lo.z } else { hi.z },
                    )
                };
                let past = |&(n, d): &(Vec3, f32)| (0..8).all(|k| n.dot(corner(k)) + d < 0.0);
                seen.push((x, y) == own || !planes.iter().any(past));
                let within = |&(n, d): &(Vec3, f32)| (0..8).all(|k| n.dot(corner(k)) + d >= 0.0);
                inside.push((x, y) != own && planes.iter().all(within));
            }
        }
        Sight { grid, from, to, seen, inside, planes }
    }

    /// Whether the landscape's cell draw, walking these cells through a scene camera, meets a
    /// liquid's face (`Terrain.dll:0x10044488`): it sets `CShade +0x1671` for a face of the
    /// water bit, `0x20000` of the face record's first dword (`0x10043bed`–`0x10043bf9`), that
    /// it draws -- in a seen cell, and where the cell is not wholly inside the planes, a face
    /// whose three corners do not all lie outside one of them (`0x100441c2`–`0x10044230`, the
    /// test `Ngi32.dll`'s `g_FastProc +0x60` makes, `0x10018c50`). A liquid's bed is passed over
    /// before it (`0x10043c43`). The frame's end moves the byte to `+0x1670` (`0x10046b40`), and
    /// the next frame's mirror draws only where it is set (`0x10042910`, `0x10083e20`).
    ///
    /// Each square's cell is asked at the level `chosen` draws it at, level 0 where it says none
    /// ([`crate::terrain::Levels::choose`]); on all 11 maps with water a square's two cells hold
    /// a liquid face alike, 2240 squares of 2240. A square's level-0 cell is `cells[x × down +
    /// y]` and its level-1 cell that plus the square count, as all 7488 shipped squares lie
    /// (docs/03-terrain.md, "When it draws").
    pub fn meets_liquid(&self, land: &parkan_formats::landmesh::LandMesh, chosen: &[u8]) -> bool {
        let down = self.grid.size[1];
        let squares = self.grid.size[0] * down;
        let across = self.to[0] - self.from[0] + 1;
        let corner = |v: u16| Vec3::from_array(land.positions[usize::from(v)]);
        let outside = |f: &parkan_formats::landmesh::Face| {
            self.planes.iter().any(|&(n, d)| f.vertices.iter().all(|&v| n.dot(corner(v)) + d < 0.0))
        };
        (self.from[1]..=self.to[1]).any(|y| {
            (self.from[0]..=self.to[0]).any(|x| {
                let k = (y - self.from[1]) * across + (x - self.from[0]);
                let square = x * down + y;
                let level = usize::from(chosen.get(square).copied().unwrap_or(0).min(1));
                let Some(cell) = self.seen[k].then(|| land.cells.get(square + level * squares)).flatten()
                else {
                    return false;
                };
                let run = usize::from(cell.first)..usize::from(cell.first) + usize::from(cell.count);
                land.faces.get(run).unwrap_or_default().iter().any(|f| {
                    f.is_water()
                        && f.flags & parkan_formats::landmesh::FLAGS_LIQUID_BED_BIT == 0
                        && (self.inside[k] || !outside(f))
                })
            })
        })
    }

    /// The walk through a camera that draws with `view_proj`, its depth 0 to 1 as the
    /// renderer's is, from `eye`: its far rectangle's corners are where its four corner rays
    /// stand [`SIGHT_FAR`] along its forward axis, whatever far plane `view_proj` has.
    pub fn through(grid: Grid, eye: Vec3, view_proj: Mat4) -> Sight {
        let inverse = view_proj.inverse();
        let ray = |x: f32, y: f32| (inverse.project_point3(Vec3::new(x, y, 1.0)) - eye).normalize_or(Vec3::X);
        let forward = ray(0.0, 0.0);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| {
            let r = ray(x, y);
            eye + r * (SIGHT_FAR / r.dot(forward).max(f32::EPSILON))
        });
        Sight::new(grid, eye, corners)
    }

    /// What the draw makes of an object whose sphere this is: `None` where it is in no cell
    /// the draw walks, so it is not drawn at all; else whether it is seen.
    pub fn sphere(&self, centre: Vec3, radius: f32) -> Option<bool> {
        let from = [0, 1].map(|a| self.grid.index(centre[a] - radius, a).max(self.from[a]));
        let to = [0, 1].map(|a| self.grid.index(centre[a] + radius, a).min(self.to[a]));
        if from[0] > to[0] || from[1] > to[1] {
            return None;
        }
        let across = self.to[0] - self.from[0] + 1;
        let seen = (from[1]..=to[1])
            .any(|y| (from[0]..=to[0]).any(|x| self.seen[(y - self.from[1]) * across + (x - self.from[0])]));
        Some(seen)
    }
}

/// The water's mirror as an effect's test meets it: under `REFLECTION_SHIFTED` the frame's first
/// camera, and under `REFLECTION` the first after the sky's, so the one whose answer an instance
/// keeps for the rest of its manager's tick (docs/03-terrain.md, "A sprite that goes without the
/// depth test").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mirror {
    /// The scene's eye mirrored in the water plane.
    pub eye: Vec3,
    /// Its camera: the pyramid from that eye through the water box (`Terrain.dll:0x1008409c`,
    /// `0x10081f90`), or the scene's own reflected in the plane (`0x100842f8`).
    pub view_proj: glam::Mat4,
    /// That camera's planes, out to its far plane.
    pub planes: Planes,
    /// Its texture's square over the scene camera's field (`0x1001ff65`, `0x10083ee5`), or the
    /// screen's own.
    pub lens: Lens,
    /// The height of its clip plane, half a metre under the water: nothing below it is drawn
    /// (`0x10084426`).
    pub floor: f32,
    /// It is `REFLECTION`'s, drawn into the frame, whose object mask takes every class
    /// (`0x100814ed`-`0x10081542`).
    pub in_frame: bool,
}

impl Mirror {
    /// The mirror's far plane: its buffering camera's projection passes 700 (`0x10081a76`).
    pub const FAR: f32 = 700.0;

    /// Whether a sphere is inside the mirror's six planes, the far one with them.
    pub fn holds(&self, centre: Vec3, radius: f32) -> bool {
        // The depth is the clip's w: the height over the eye for the one that looks straight up.
        self.planes.hold(centre, radius) && self.view_proj.row(3).dot(centre.extend(1.0)) < Self::FAR + radius
    }
}

/// Whether `instance` draws, its owner seen or not. Only the instance's draw waits for the pass
/// its header's `0x800` asks for (`Effect.dll:0x10007d44`): an owner that is not seen hands its
/// manager a pass of 0 and the instance draws nothing. Its emitters are updated all the same,
/// by the manager's tick and every 100 ms, and a light and a sound do all their work there --
/// their draw slot is a bare `ret` (`0x100026f0`) -- so an unseen owner's lights stay lit and
/// its loops go on being played and moved, whatever the flag says (docs/11, "Which draw reaches
/// a unit's own manager"). Those are [`Fx`]'s other outputs, which do not ask this.
pub fn draws(instance: &Instance, owner_seen: bool) -> bool {
    instance.effect.header.flags & fxid::FX_PASS_ONLY == 0 || owner_seen
}

/// A material's look for sprites: its texture, the cell of it the entry takes, and its blend
/// mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub texture: Option<usize>,
    pub blend_mode: u8,
    /// The entry's ambient colour, 0..1 as the file gives it: the material's self-light.
    pub ambient: [f32; 3],
    /// `(u0, v0, du, dv)`: a sprite's corner (u, v) samples `u0 + u × du`, `v0 + v × dv`.
    pub cell: [f32; 4],
    /// The entry's diffuse and specular colours and its specular power, which a lump's first
    /// draw copies with the ambient and lights its corners by (`Effect.dll:0x1000be08`,
    /// docs/11, "Type 10 is a lump of geometry"). A sprite reads none of them.
    pub diffuse: [f32; 3],
    pub specular: [f32; 3],
    pub power: u8,
}

impl Look {
    fn of(p: &Phase, blend_mode: u8) -> Look {
        Look {
            texture: p.texture,
            blend_mode,
            ambient: p.ambient,
            cell: p.cell,
            diffuse: p.diffuse,
            specular: p.specular,
            power: p.power,
        }
    }
}

/// A lump's corner as its first draw lit it: the diffuse colour its texture is modulated by and
/// the specular added after, as the shade's lighter leaves them (docs/11, "Type 10 is a lump of
/// geometry").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LitCorner {
    pub diffuse: [f32; 3],
    pub specular: [f32; 3],
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Fx {
    #[serde(with = "crate::save::effects")]
    archive: Archive,
    #[serde(with = "crate::save::templates")]
    templates: HashMap<String, Option<Rc<Effect>>>,
    pub instances: Vec<(Owner, Instance)>,
    /// The manager's own state of the game's generator, and the seed it last handed out.
    rng: Rng,
    seed: u32,
    /// The number the next instance takes, and the loops its removals stopped.
    next_id: u64,
    stops: Vec<Cue>,
    #[serde(skip)]
    look_of: HashMap<String, MaterialLooks>,
    #[serde(skip)]
    pub looks: Vec<Look>,
    /// The shade's light template: material 0 of `system.rlb`'s `shade.wea` (`Terrain.dll:
    /// 0x100420c9`, `0x1004690b`), and its look once resolved.
    pub light_template: Option<String>,
    #[serde(skip)]
    pub light_look: Option<usize>,
    /// Materials an owner hands its explosions, which a type-10 block that names none may draw
    /// with ([`Fx::preload_materials`]).
    owner_materials: Vec<String>,
    /// Each lump's corners as its first draw lit them, by [`Sprite::lump`], facet by facet: the
    /// game asks the shade's lighter once and keeps what it answers (`Effect.dll:0x1000be5f`–
    /// `0x1000bead`), and its draw flags, `0x404`, do not ask again (`Terrain.dll:0x10028500`).
    /// Dropped with the instance.
    #[serde(skip)]
    pub lumps: HashMap<(u64, u32), Vec<[LitCorner; 3]>>,
    /// Each explosion's object, by its instance's number ([`Fx::explode`]).
    #[serde(default)]
    pub exploded: HashMap<u64, Exploded>,
    /// How long the machine had been on as the play began, in whole milliseconds: the game's clock
    /// counts from its start, and how coarse a single keeps it goes by that
    /// ([`Instance::update_after`]). The machines, the guns and the rounds go by it too
    /// ([`parkan_sim::clock::Uptime`]).
    ///
    /// STAND-IN: docs/11-effects.md#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen
    /// -- 0, a machine just switched on, whose clock steps by 1 ms; `--uptime` asks for another's.
    #[serde(default)]
    pub uptime_ms: f64,
}

/// The wear the shade's light template is material 0 of (`Terrain.dll:0x100420c9`).
pub const SHADE_ARCHIVE: &str = "system.rlb";
pub const SHADE_WEAR: &str = "shade.wea";

/// A material's looks for sprites: one per key of its track 0, in the track's own order, and
/// the track itself, which says which of them a sprite of a given age draws with. A material
/// with no track has the one look its first entry gives.
///
/// A track whose lerp mask carries the ambient (bit 1) has a second look per key, the same
/// texture and cell with a white ambient: the sprite then carries the glided ambient itself as
/// its [`Sprite::colour`], which the white look's ambient multiplies unchanged.
#[derive(Clone)]
struct MaterialLooks {
    keys: Vec<usize>,
    glides: Vec<usize>,
    animation: Option<Animation>,
}

impl MaterialLooks {
    /// The look a sprite whose phase is `phase` draws with, and what that look's ambient is
    /// multiplied by ([`Fx::sprite_look`]).
    fn at(&self, phase: f32) -> Option<(usize, [f32; 3])> {
        let Some(a) = &self.animation else { return Some((*self.keys.first()?, [1.0; 3])) };
        let t = a.time_of(phase);
        let k = a.key_at(t).0;
        match self.glides.get(k) {
            Some(&white) => Some((white, a.at(t).ambient)),
            None => Some((*self.keys.get(k)?, [1.0; 3])),
        }
    }
}

/// The name of `shade.wea`'s first material, where the install has one.
fn light_template(game: &Path) -> Option<String> {
    let path = gamedir::resolve(game, SHADE_ARCHIVE)?;
    let archive = Archive::open(&path).ok()?;
    let entry = archive.entries.iter().find(|e| e.name.eq_ignore_ascii_case(SHADE_WEAR))?;
    let wear = parkan_formats::wea::parse(archive.read(entry).ok()?);
    wear.materials.first().cloned()
}

fn key(name: &str) -> String {
    name.to_ascii_lowercase()
}

/// The device blend mode a type-10 lump draws in, whatever its material says: 0, opaque. The
/// lump's own draw writes it into the block it hands the shade (`Effect.dll:0x1000bdd5`, the
/// block at the particle's `+0x16c`, `+0x5c` of it), which nothing else writes, so 57 of the
/// 160 shipped blocks, whose `NE_Gibs_Aln` and `NE_Gibs_Anm` say 4, draw opaque as the other
/// 78 named do (docs/07, "How a material draws is in the archive directory").
pub const LUMP_BLEND_MODE: u8 = 0;

/// The key a material's looks are kept under: a lump's apart, for its blend mode is its own.
fn look_key(name: &str, lump: bool) -> String {
    if lump { format!("{}#lump", key(name)) } else { key(name) }
}

impl Fx {
    pub fn open(game: &Path) -> Result<Fx> {
        let path = gamedir::resolve(game, "effects.rlb").context("no effects.rlb")?;
        Ok(Fx {
            archive: Archive::open(&path)?,
            templates: HashMap::new(),
            instances: Vec::new(),
            rng: Rng::new(0x5EED_1234),
            seed: 1,
            next_id: 1,
            stops: Vec::new(),
            look_of: HashMap::new(),
            looks: Vec::new(),
            light_template: light_template(game),
            light_look: None,
            owner_materials: Vec::new(),
            lumps: HashMap::new(),
            exploded: HashMap::new(),
            uptime_ms: 0.0,
        })
    }

    /// The install's effects, and every one loaded so far by its name, in their order.
    pub(crate) fn archive(&self) -> &Archive {
        &self.archive
    }

    pub(crate) fn templates(&self) -> Vec<(String, Rc<Effect>)> {
        let loaded = self.templates.iter().filter_map(|(name, effect)| Some((name.clone(), effect.clone()?)));
        let mut loaded: Vec<_> = loaded.collect();
        loaded.sort_by(|a, b| a.0.cmp(&b.0));
        loaded
    }

    /// The point lights every instance drives at `now_ms`.
    pub fn lights(&self, now_ms: f64) -> Vec<PointLight> {
        self.owned_lights(now_ms).into_iter().map(|(_, light)| light).collect()
    }

    /// [`Self::lights`], each with what its instance hangs on: the agent whose light manager
    /// holds it, which an owner-only light lights alone.
    pub fn owned_lights(&self, now_ms: f64) -> Vec<(Owner, PointLight)> {
        let mut out = Vec::new();
        let mut buffer = Vec::new();
        for (owner, instance) in &self.instances {
            buffer.clear();
            instance.lights(now_ms, &mut buffer);
            out.extend(buffer.drain(..).map(|light| (*owner, light)));
        }
        out
    }

    /// An effect by name, loaded once.
    pub fn template(&mut self, name: &str) -> Option<Rc<Effect>> {
        let k = key(name);
        if let Some(found) = self.templates.get(&k) {
            return found.clone();
        }
        let loaded = self
            .archive
            .entries
            .iter()
            .find(|e| e.tag() == fxid::FXID_TAG && key(&e.name) == k)
            .and_then(|e| fxid::parse(self.archive.read(e).ok()?, &e.name).ok())
            .map(Rc::new);
        self.templates.insert(k, loaded.clone());
        loaded
    }

    /// Start `name` for `owner` on `frame`, `size` times its header's scale, in `mode` or
    /// its own. Returns whether the effect loaded.
    pub fn start(
        &mut self,
        owner: Owner,
        name: &str,
        frame: Frame,
        size: f32,
        now_ms: f64,
        mode: Option<u32>,
    ) -> bool {
        let Some(effect) = self.template(name) else { return false };
        // STAND-IN: docs/11-effects.md#the-generator--read-and-measured -- the game draws
        // from thirteen states shared by the whole of Effect.dll, seeded from the clock as
        // it loads, so what a particle gets depends on every draw every other effect in
        // the process has already made. Here the manager keeps one state of that same
        // generator and hands each instance a seed of its own, so a particle redrawn next
        // frame gets the number it had.
        self.seed = u32::from(self.rng.next16()) << 16 | u32::from(self.rng.next16());
        let mut instance = Instance::new(effect, frame, size, now_ms, mode, self.seed);
        instance.id = self.next_id;
        self.next_id += 1;
        self.instances.push((owner, instance));
        true
    }

    /// Restart every instance `owner` holds at `now_ms`, in `mode` or its own (action 10).
    pub fn restart(&mut self, owner: Owner, now_ms: f64, mode: Option<u32>) {
        for i in self.owned(owner) {
            let length = i.end_ms - i.start_ms;
            i.start_ms = now_ms;
            i.end_ms = now_ms + length;
            i.mode = mode.unwrap_or(i.effect.header.mode);
        }
    }

    /// Ask every instance `owner` holds back into its header's own mode once its end has passed
    /// (action 11).
    pub fn back_to_own(&mut self, owner: Owner) {
        for i in self.owned(owner) {
            i.back_to_own = true;
        }
    }

    /// Switch every instance `owner` holds on or off (actions 18 and 19): one switched off
    /// neither updates, draws nor sounds, and its loops stop.
    pub fn switch(&mut self, owner: Owner, on: bool) {
        let mut stops = Vec::new();
        for i in self.owned(owner) {
            if i.on && !on {
                stops.extend(i.silence());
            }
            i.on = on;
        }
        self.stops.extend(stops);
    }

    /// Hide an instance whose node is gone, or show it again, stopping its loops as it goes
    /// ([`Instance::point_lost`]).
    fn hide(stops: &mut Vec<Cue>, instance: &mut Instance, hidden: bool) {
        if hidden && !instance.hidden {
            stops.extend(instance.silence());
        }
        instance.hidden = hidden;
    }

    /// Every instance whose owner `place` answers for, put where its node stands now: its frame,
    /// the value of the channel that plays the node, if one does, and whether the node is gone
    /// or damaged.
    pub fn follow(&mut self, place: impl Fn(Owner, &Instance) -> Option<Placing>) {
        let mut stops = Vec::new();
        for (owner, instance) in &mut self.instances {
            let Some(at) = place(*owner, instance) else { continue };
            instance.frame = at.frame;
            if let Some(v) = at.value {
                instance.value = crate::building_fx::monotone(instance.mode, instance.value, v);
            }
            let lost = instance.point_lost(at.gone, at.damaged);
            Self::hide(&mut stops, instance, lost);
        }
        self.stops.extend(stops);
    }

    /// Keep the instances `keep` says, silencing the loops of the rest.
    pub fn retain(&mut self, mut keep: impl FnMut(&Owner, &Instance) -> bool) {
        let mut stops = Vec::new();
        self.instances.retain_mut(|(o, i)| {
            let kept = keep(o, i);
            if !kept {
                stops.extend(i.silence());
            }
            kept
        });
        self.stops.extend(stops);
        if !self.lumps.is_empty() || !self.exploded.is_empty() {
            let live: std::collections::HashSet<u64> = self.instances.iter().map(|(_, i)| i.id).collect();
            self.lumps.retain(|(id, _), _| live.contains(id));
            self.exploded.retain(|id, _| live.contains(id));
        }
    }

    /// The effect an `.exp` plays on `surface` (`Control.dll:0x100117d0`): slot surface + 1
    /// for surface 0..10, and slot 0 when that is unset or does not load.
    ///
    /// `owner` is the exploding object's own materials: a node's damage stage makes the effect on
    /// the object's own manager (`Control.dll:0x100117d9`), whose material manager is the
    /// object's (`Effect.dll:0x10003fbc`), so a lump that names no material wears one of them.
    /// The instance's number comes back, where one started, for [`Self::exploded`].
    pub fn explode(
        &mut self,
        e: &Explosion,
        surface: Option<u8>,
        frame: Frame,
        size: f32,
        now_ms: f64,
        owner: Option<Rc<[String]>>,
    ) -> Option<u64> {
        let by_surface = surface.filter(|&s| s < SURFACES).and_then(|s| e.slots.get(usize::from(s) + 1));
        let started = match by_surface.filter(|r| !r.member.is_empty()) {
            Some(slot) => self.start(Owner::World, &slot.member.clone(), frame, size, now_ms, None),
            None => false,
        } || match e.slots.first().filter(|r| !r.member.is_empty()) {
            Some(slot) => self.start(Owner::World, &slot.member.clone(), frame, size, now_ms, None),
            None => false,
        };
        if started && let Some((_, instance)) = self.instances.last_mut() {
            instance.owner_materials = owner;
            return Some(instance.id);
        }
        None
    }

    /// Whether an `.exp` can play a type-10 block that names no material.
    pub fn plays_nameless_lump(&mut self, e: &Explosion) -> bool {
        let names: Vec<String> =
            e.slots.iter().filter(|r| !r.member.is_empty()).map(|r| r.member.clone()).collect();
        names.iter().any(|name| {
            self.template(name)
                .is_some_and(|fx| fx.emitters.iter().any(|em| em.kind == 10 && em.resource.member.is_empty()))
        })
    }

    /// Materials an owner may hand its explosions, to be given looks with the effects' own.
    pub fn preload_materials<'a>(&mut self, names: impl IntoIterator<Item = &'a String>) {
        for name in names {
            if !self.owner_materials.iter().any(|m| m.eq_ignore_ascii_case(name)) {
                self.owner_materials.push(name.clone());
            }
        }
    }

    /// Load the flash each shield in `combat` plays when a hit meets it, the generator's own
    /// resource (docs/26, "What a shield hit draws"), so that its materials' looks resolve with
    /// the rest. A template first loaded at the hit has no look until the next
    /// [`Fx::resolve_looks`], and its sprites are passed over: the flash drew nothing.
    pub fn preload_shields(&mut self, combat: &parkan_sim::combat::Combat) {
        let flashes: Vec<String> = combat
            .targets
            .iter()
            .chain(combat.hero.iter())
            .filter_map(|t| t.shield.as_ref())
            .filter(|s| !s.effect.is_empty())
            .map(|s| s.effect.clone())
            .collect();
        for name in flashes {
            self.template(&name);
        }
    }

    /// Load every effect an `.exp` can play.
    pub fn preload_explosion(&mut self, e: &Explosion) {
        for slot in &e.slots {
            if !slot.member.is_empty() {
                self.template(&slot.member);
            }
        }
    }

    /// The index `look` draws with, kept once: the same texture, cell and colours from two
    /// materials share it, so one draw covers both.
    fn look_index(&mut self, look: Look) -> usize {
        match self.looks.iter().position(|kept| *kept == look) {
            Some(i) => i,
            None => {
                self.looks.push(look);
                self.looks.len() - 1
            }
        }
    }

    /// The look `material`'s first key draws with, for a draw that is no effect's: the rain's
    /// and the snow's (docs/10, "The weather").
    pub fn material_look(&mut self, store: &mut TextureStore, material: &str) -> Result<usize> {
        let look = store.look(material)?;
        let p = look.still;
        Ok(self.look_index(Look::of(&p, look.blend_mode)))
    }

    /// Every sound effect still running starts its loops again at its next cues: whoever heard
    /// them start is gone, as a load's are.
    pub fn sound_anew(&mut self) {
        for (_, instance) in &mut self.instances {
            instance.sound_anew();
        }
    }

    /// Forget every look, for another store to resolve.
    pub fn forget_looks(&mut self) {
        self.look_of.clear();
        self.looks.clear();
        self.light_look = None;
    }

    /// Resolve the looks of every loaded effect's materials through `store`, so their
    /// textures upload with the world's. A material's track 0 gives one look per key, which
    /// [`Self::sprites`] picks between by the sprite's own age.
    pub fn resolve_looks(&mut self, store: &mut TextureStore) -> Result<()> {
        if self.light_look.is_none()
            && let Some(name) = self.light_template.clone()
        {
            let look = store.look(&name)?;
            let p = look.still;
            self.light_look = Some(self.look_index(Look::of(&p, look.blend_mode)));
        }
        let materials: Vec<(String, bool)> = self
            .templates
            .values()
            .flatten()
            .flat_map(|t| t.emitters.iter())
            .filter(|e| e.kind != fxid::EMITTER_SOUND && (e.kind == 10 || !e.resource.member.is_empty()))
            .map(|e| {
                if e.kind == 10 {
                    (debris_material(e, None, 0).to_string(), true)
                } else {
                    (e.resource.member.clone(), false)
                }
            })
            .collect();
        // The materials owners hand their explosions are worn by lumps alone, and an owner's
        // material that does not load leaves its lumps the effects' own.
        let owners: Vec<String> = self.owner_materials.clone();
        let owned = owners.into_iter().map(|m| (m, true, true));
        for (m, lump, owned) in materials.into_iter().map(|(m, lump)| (m, lump, false)).chain(owned) {
            if self.look_of.contains_key(&look_key(&m, lump)) {
                continue;
            }
            let look = match store.look(&m) {
                Ok(look) => look,
                Err(_) if owned => continue,
                Err(e) => return Err(e),
            };
            let blend_mode = if lump { LUMP_BLEND_MODE } else { look.blend_mode };
            let phases: Vec<Phase> = match &look.animation {
                Some(a) => a.keys.iter().map(|(phase, _)| *phase).collect(),
                None => vec![look.still],
            };
            let keys = phases.iter().map(|p| self.look_index(Look::of(p, blend_mode))).collect();
            let glides = match &look.animation {
                Some(a) if a.mask & LERP_AMBIENT != 0 => phases
                    .iter()
                    .map(|p| self.look_index(Look { ambient: [1.0; 3], ..Look::of(p, blend_mode) }))
                    .collect(),
                _ => Vec::new(),
            };
            self.look_of
                .insert(look_key(&m, lump), MaterialLooks { keys, glides, animation: look.animation });
        }
        Ok(())
    }

    /// The look `material` draws at `phase`, where the sprite's own phase stands in its
    /// track: the draw hands that fraction to the material manager's `GetMaterialPhase`
    /// (vtable slot 5, `World3D.dll:0x10003680`), which multiplies it by the track's whole
    /// length and takes the keys that bracket it (docs/11, "A phase is where its material's
    /// animation stands"). So a sprite runs its animation over its **window**, not at the
    /// track's own key rate, and a phase that runs past 1 plays it over again.
    /// `smoke_fr_02`'s puff leaves a chimney on `fire_smoke`'s early, orange cells and is
    /// on its later, black ones as it ages, as the recording's plumes are.
    ///
    /// The key's entry gives the texture and the cell, whole: `GetMaterialPhase` hands back a
    /// block whose texture and cell are key *i*'s (`World3D.dll:0x1000392f`–`0x10003960`), the
    /// shade builds the item's material from it as it does a mesh batch's
    /// (`Terrain.dll:0x10029aa0`, the cell to the item's `+0xc0`), and `RenderVB` sets that cell on the
    /// texture for every item it draws (`0x100301f6`). The colours in the block are the
    /// masked lerp toward the next key (`0x1000392a`), and of them a sprite shows the ambient
    /// (docs/11, "How an effect sprite is coloured"): a track whose mask carries the ambient
    /// gives the sprite its glided ambient as [`Sprite::colour`] and the key's white look; any
    /// other gives the key's own look and white. The returned colour is that multiplier.
    fn sprite_look(&self, sprite: &Sprite) -> Option<(usize, [f32; 3])> {
        self.look_of.get(&look_key(&sprite.material, !sprite.facets.is_empty()))?.at(sprite.phase)
    }

    /// `sprite` with the look it draws with, its colour set to the multiplier that look takes.
    fn looked(&self, mut sprite: Sprite) -> Option<(usize, Sprite)> {
        let (look, colour) = self.sprite_look(&sprite)?;
        sprite.colour = colour;
        Some((look, sprite))
    }

    /// Forget every instance `owner` holds.
    pub fn remove(&mut self, owner: Owner) {
        self.retain(|o, _| *o != owner);
    }

    /// Every instance `owner` holds.
    pub fn owned(&mut self, owner: Owner) -> impl Iterator<Item = &mut Instance> {
        self.instances.iter_mut().filter(move |(o, _)| *o == owner).map(|(_, i)| i)
    }

    /// Put every instance on the arm of the shade's level its owner's class takes
    /// (docs/11, "An instance's level"): `building` says whether an owner is a building,
    /// class 3; everything else an effect hangs on -- a unit, a round, scenery, the landscape
    /// -- takes the robot's arm.
    pub fn set_arms(&mut self, building: impl Fn(Owner) -> bool) {
        for (owner, instance) in &mut self.instances {
            instance.arm = if building(*owner) { Arm::Building } else { Arm::Robot };
        }
    }

    /// [`Fx::sprites`] through `lens`: each instance at the level the shade answers for its
    /// sphere seen from `eye` (`Effect.dll:0x10007e6d`, `Terrain.dll:0x10047fe0`), which the
    /// manager's draw asks afresh each time. At 8 or over nothing of it is drawn; under that
    /// the level thins its bursts and streams and picks its domes' detail.
    ///
    /// `owner_seen` is the pass an instance's owner hands its manager ([`draws`]), or `None`
    /// where the owner is not drawn at all, being in no cell the landscape's draw walks
    /// ([`Sight`]): then none of its sprites is, with the pass or without. Each instance the draw
    /// reaches with the pass, or draws at a level under 8, has its update's gate opened for the
    /// next pass ([`Instance::mark_drawn`]).
    pub fn sprites_seen(
        &self,
        now_ms: f64,
        eye: Vec3,
        lens: Lens,
        in_view: impl Fn(Owner, &Instance, Vec3) -> bool,
        owner_seen: impl Fn(Owner, &Instance) -> Option<bool>,
    ) -> Vec<(usize, Sprite)> {
        let mut out = Vec::new();
        let mut buffer = Vec::new();
        for (owner, instance) in &self.instances {
            let Some(pass) = owner_seen(*owner, instance) else { continue };
            if !instance.on || !draws(instance, pass) {
                continue;
            }
            let level = instance.level(now_ms, eye, lens);
            // The draw reached it, and opens its update's gate for the next pass: with the pass
            // argument at once, and without it once its level lets it draw (`Effect.dll:
            // 0x10007de5`, `0x10007e8e`).
            if pass || level < LEVEL_HIDDEN {
                instance.mark_drawn();
            }
            if level >= LEVEL_HIDDEN {
                continue;
            }
            buffer.clear();
            let seen = instance.test_point().is_none_or(|point| in_view(*owner, instance, point));
            instance.sprites_at(now_ms, Some(eye), seen, level, &mut buffer);
            out.extend(buffer.drain(..).filter_map(|s| self.looked(s)));
        }
        out
    }

    /// Each instance has been drawn at the levels `drawn` holds for it, in [`Self::instances`]'
    /// order ([`crate::play::Play::effects_drawn`]): its bursts fall and its lumps turn by those
    /// draws ([`Instance::drawn_at`]). An instance with none, or past the list, was not drawn.
    pub fn drawn(&mut self, now_ms: f64, drawn: &[Vec<u32>]) {
        for (k, (_, instance)) in self.instances.iter_mut().enumerate() {
            instance.drawn_at(now_ms, drawn.get(k).map_or(&[], Vec::as_slice));
        }
    }

    /// Every sound an instance starts by `now_ms`.
    pub fn cues(&mut self, now_ms: f64) -> Vec<Cue> {
        let mut out = std::mem::take(&mut self.stops);
        out.extend(self.instances.iter_mut().flat_map(|(_, i)| i.cues(now_ms)));
        out
    }

    /// Update every instance at `now_ms`, once their owners have placed them, and drop
    /// the instances that have run their course.
    ///
    /// The game updates an effect that is being drawn on every pass -- its manager's draw and
    /// its own each open the 100 ms gate behind them -- as every instance here updates on
    /// every tick the caller runs (docs/11, "Who hands a manager its time"). Its jitters alone
    /// ask the gate -- a light's five draws and header flag 1's on *t* -- which
    /// [`Fx::sprites_seen`] opens as it draws them.
    ///
    /// STAND-IN: docs/11-effects.md#who-hands-a-manager-its-time--read-and-seen -- an effect
    /// that is not being drawn updates once 100 ms have passed since its last update
    /// (`Effect.dll:0x10003e5a`, `0x100081a7`); here the rest of it updates on every tick.
    pub fn tick(&mut self, now_ms: f64) {
        for (_, instance) in &mut self.instances {
            instance.update_after(self.uptime_ms, now_ms);
        }
        self.retain(|_, i| !i.finished(now_ms));
    }

    /// What every instance draws at `now_ms`, with the index of its material's look.
    /// `in_view` says whether a point is in view from the camera, for the instances
    /// that test one.
    ///
    pub fn sprites(&self, now_ms: f64, eye: Vec3, in_view: impl Fn(Vec3) -> bool) -> Vec<(usize, Sprite)> {
        let mut out = Vec::new();
        let mut buffer = Vec::new();
        for (_, instance) in &self.instances {
            buffer.clear();
            // Every owner hands the pass here, so every instance it reaches is drawn.
            instance.mark_drawn();
            instance.sprites_from(now_ms, Some(eye), instance.test_point().is_none_or(&in_view), &mut buffer);
            out.extend(buffer.drain(..).filter_map(|s| self.looked(s)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parkan_formats::fxid::{Emitter, Header};
    use parkan_formats::objects::ResourceRef;

    fn instance(flags: u32) -> Instance {
        // A light: its window 0 to 1 at +8 and +12, and the rest at its zeros.
        let mut body = vec![0u8; 256];
        body[0] = 1;
        body[4] = 1;
        body[12..16].copy_from_slice(&1.0f32.to_le_bytes());
        let light = Emitter {
            kind: 1,
            word: 1,
            resource: ResourceRef { library: String::new(), member: String::new() },
            body,
        };
        let effect = Effect {
            name: "t".into(),
            header: Header {
                count: 1,
                mode: 1,
                duration: 1.0,
                jitter: 0.0,
                flags,
                gate: 0,
                offset: [0.0; 3],
                point: [0.0; 3],
                scale: [1.0; 3],
            },
            emitters: vec![light],
        };
        Instance::new(Rc::new(effect), Frame::along(Vec3::ZERO, Vec3::X, 1.0), 1.0, 0.0, None, 1)
    }

    /// `TOK41_RAY`'s first two keys, 50 ms apart and its mask 1, the ambient's: a sprite takes
    /// the key's texture and cell whole, and its colour glides toward the next key's as the
    /// fetch's lerp moves it (`World3D.dll:0x1000392a`); a track without the ambient in its
    /// mask leaves the key's own look, whole.
    #[test]
    fn a_sprite_takes_its_keys_cell_and_the_ambient_its_track_glides_to() {
        use crate::textures::{LERP_AMBIENT, TRACK_LOOP};
        let key =
            |ambient: [f32; 3], cell: f32| Phase { ambient, cell: [cell, 0.0, 0.5, 1.0], ..Phase::PLAIN };
        let (first, second) =
            ([220.0, 200.0, 255.0].map(|c| c / 255.0), [230.0, 190.0, 255.0].map(|c| c / 255.0));
        let animation = |mask| Animation {
            mode: TRACK_LOOP,
            mask,
            keys: vec![(key(first, 0.0), 50.0), (key(second, 0.5), 100.0)],
        };
        let gliding =
            MaterialLooks { keys: vec![0, 1], glides: vec![2, 3], animation: Some(animation(LERP_AMBIENT)) };
        let (look, colour) = gliding.at(0.25).expect("a look");
        assert_eq!(look, 2, "key 0's white look at 25 ms of 100");
        let halfway: [f32; 3] = std::array::from_fn(|c| first[c] + (second[c] - first[c]) * 0.5);
        assert!(
            colour.iter().zip(halfway).all(|(a, b)| (a - b).abs() < 1e-6),
            "{colour:?} against {halfway:?}"
        );
        assert_eq!(gliding.at(0.75).expect("a look").0, 3, "key 1's at 75 ms");
        let stepping = MaterialLooks { keys: vec![0, 1], glides: Vec::new(), animation: Some(animation(0)) };
        assert_eq!(stepping.at(0.25), Some((0, [1.0; 3])), "the key's own look, its colour whole");
        let still = MaterialLooks { keys: vec![7], glides: Vec::new(), animation: None };
        assert_eq!(still.at(0.9), Some((7, [1.0; 3])));
    }

    #[test]
    fn an_unseen_owner_draws_none_of_its_0x800_effects_and_its_others_draw_as_ever() {
        let (waits, plain) = (instance(fxid::FX_PASS_ONLY), instance(0));
        assert!(draws(&waits, true) && !draws(&waits, false));
        assert!(draws(&plain, true) && draws(&plain, false));
    }

    #[test]
    fn a_sphere_is_seen_while_any_of_it_is_inside_all_six_planes() {
        // Looking along +x from the origin, a quarter turn wide, out to 100.
        let view = Mat4::look_at_rh(Vec3::ZERO, Vec3::X, Vec3::Z);
        let projection = Mat4::perspective_rh(std::f32::consts::FRAC_PI_2, 1.0, 0.5, 100.0);
        let planes = Planes::of(projection * view);
        assert!(planes.hold(Vec3::new(10.0, 0.0, 0.0), 0.0), "straight ahead");
        assert!(!planes.hold(Vec3::new(-10.0, 0.0, 0.0), 1.0), "behind the eye");
        assert!(!planes.hold(Vec3::new(10.0, 20.0, 0.0), 1.0), "off to the side");
        assert!(planes.hold(Vec3::new(10.0, 20.0, 0.0), 8.0), "off to the side, but it reaches in");
        assert!(!planes.hold(Vec3::new(200.0, 0.0, 0.0), 1.0), "past the far plane");
        assert!(planes.hold(Vec3::new(-0.1, 0.0, 0.0), 1.0), "the eye inside its own unit's sphere");
    }

    #[test]
    fn the_landscape_walks_the_cells_its_five_points_span_and_sees_those_its_planes_reach() {
        // A 16 x 16 grid of 100 m cells; the hero's field, 1.3, on a 4:3 view, looking along +x
        // from the middle of cell (8, 8). The far corners stand 700 along whatever far plane the
        // projection has.
        let grid = Grid { lo: [0.0, 0.0], cell: [100.0, 100.0], size: [16, 16] };
        let eye = Vec3::new(850.0, 850.0, 30.0);
        let view = Mat4::look_at_rh(eye, eye + Vec3::X, Vec3::Z);
        let field_y = 2.0 * (0.65f32.tan() * 0.75).atan();
        let sight = Sight::through(grid, eye, Mat4::perspective_rh(field_y, 4.0 / 3.0, 0.1, 100.0) * view);
        assert_eq!((sight.from, sight.to), ([8, 3], [15, 13]), "x to the map's edge, y 850 ± 532");
        assert_eq!(sight.sphere(Vec3::new(1250.0, 850.0, 40.0), 10.0), Some(true), "ahead");
        assert_eq!(sight.sphere(Vec3::new(450.0, 850.0, 40.0), 10.0), None, "behind: not drawn at all");
        assert_eq!(
            sight.sphere(Vec3::new(950.0, 1350.0, 40.0), 10.0),
            Some(false),
            "in the rectangle, but its cell wholly past the left plane"
        );
        assert_eq!(
            sight.sphere(Vec3::new(1150.0, 1350.0, 40.0), 300.0),
            Some(true),
            "one of its cells is seen"
        );
        assert_eq!(
            sight.sphere(Vec3::new(810.0, 850.0, 40.0), 1.0),
            Some(true),
            "behind, in the eye's own cell"
        );
        assert_eq!(sight.sphere(Vec3::new(780.0, 850.0, 40.0), 1.0), None, "behind, a cell further");
    }

    /// Two 100 m squares side by side along x, ground in the first and, in the second, a
    /// water face over half of it, or only a sliver at its far edge.
    fn two_squares(sliver: bool) -> parkan_formats::landmesh::LandMesh {
        use parkan_formats::landmesh::{Cell, Face, LandMesh};
        let mut positions = vec![[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [100.0, 100.0, 0.0], [0.0, 100.0, 0.0]];
        positions.extend(match sliver {
            false => [[100.0, 0.0, 0.0], [200.0, 100.0, 0.0], [100.0, 100.0, 0.0]],
            true => [[180.0, 1.0, 0.0], [199.0, 1.0, 0.0], [199.0, 5.0, 0.0]],
        });
        let face = |vertices: [u16; 3], surface: u16| Face {
            vertices,
            adjacency: [0xFFFF; 3],
            flags: 0,
            surface,
            tex1: 0,
            tex2: 0xFF,
            normal: [0.0, 0.0, 1.0],
            edge_twins: 0,
        };
        let n = positions.len();
        LandMesh {
            normals: vec![[0.0, 0.0, 1.0]; n],
            uv1: vec![[0.0; 2]; n],
            uv2: vec![[0.0; 2]; n],
            blend: vec![1.0; n],
            positions,
            faces: vec![face([0, 1, 2], 0), face([4, 5, 6], parkan_formats::landmesh::SURFACE_WATER_BIT)],
            // Level 0's two cells, then level 1's, empty.
            cells: vec![
                Cell { first: 0, count: 1 },
                Cell { first: 1, count: 1 },
                Cell { first: 2, count: 0 },
                Cell { first: 2, count: 0 },
            ],
            grid: [2, 1],
            layer1: vec!["ground".into()],
            layer2: vec![],
        }
    }

    #[test]
    fn the_mirror_is_due_where_the_scene_drew_a_liquids_face_in_the_frame_before() {
        let grid = Grid { lo: [0.0, 0.0], cell: [100.0, 100.0], size: [2, 1] };
        let looking = |land: &parkan_formats::landmesh::LandMesh, eye: Vec3, toward: Vec3| {
            let view = Mat4::look_at_rh(eye, eye + toward, Vec3::Z);
            let projection = Mat4::perspective_rh(std::f32::consts::FRAC_PI_2, 1.0, 0.5, 700.0);
            Sight::through(grid, eye, projection * view).meets_liquid(land, &[])
        };
        let lake = two_squares(false);
        let eye = Vec3::new(50.0, 50.0, 10.0);
        assert!(looking(&lake, eye, Vec3::X), "the lake ahead");
        assert!(!looking(&lake, eye, -Vec3::X), "the lake behind, its cell not walked");
        // Looking along +y from near the first square's bottom edge, the second square's box
        // reaches into the view and is seen, but the sliver of water at its far corner lies
        // wholly past the right-hand plane: the cell draw's own test passes over it.
        let edge = Vec3::new(50.0, 10.0, 5.0);
        assert!(!looking(&two_squares(true), edge, Vec3::Y), "the sliver behind the right plane");
        assert!(looking(&lake, edge, Vec3::Y), "the whole lake reaches into the view");
    }
}
