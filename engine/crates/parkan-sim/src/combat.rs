//! Rounds in flight and what they strike: `docs/29-weapons/`, "The round's start"
//! and "How a round ends", and `docs/26-damage/`.
//!
//! A frame moves every round and spends its range, then runs the collision pass
//! once, then fires the range groups, then delivers the contacts
//! (`World3D.dll:0x10006bf0`).

use std::rc::Rc;

use glam::Vec3;
use parkan_formats::exp::{Explosion, HIT_AREA, HIT_DIRECT, HIT_SHIELDS};
use parkan_formats::mesh::Mesh;
use parkan_formats::pose::Pose;
use serde::{Deserialize, Serialize};

use crate::behaviour::{SERVICE_DEVICE_LIFE, SERVICE_GEAR, SERVICE_GUN_LIFE};
use crate::clock::Uptime;
use crate::damage::{Blow, Change, Life, blast, round_hit, share_loss};
use crate::ground::Ground;
use crate::hit::{ROUND_SKIPS_FACE, SIGHT_SKIPS_FACE, Strike, map_edge, swept_spheres};
use crate::machine::{STEP_MAX, STEP_MIN, VELOCITY_STEP_REACH};
use crate::shield::Shield;

/// A mode-0 round's sideways speed, in its own frame, bleeds off at this many m/s a
/// millisecond (`Control.dll:0x1000ceec`).
pub const SIDEWAYS_BLEED: f32 = 0.003;
/// The sight ray runs from 5 m out (`0x1002a768`) and its aim point is pushed out
/// to at least 100 m (`0x1002a7be`).
pub const SIGHT_FROM: f32 = 5.0;
pub const SIGHT_TO: f32 = 1_000_000.0;
pub const NEAREST_AIM: f32 = 100.0;

/// A guided round's class-17 seeker (docs/29-weapons/, "Guided rounds differ in how
/// hard they steer").
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Seeker {
    /// Value 0: the cone's half-angle, radians.
    pub cone: f32,
    /// Value 1: how far it follows a target, m.
    pub reach: f32,
    /// Value 2: the lock its gun waits, ms.
    pub lock_ms: f32,
}

/// What every round of one record shares.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RoundKind {
    pub name: String,
    /// The controller's top speed along y.
    pub top_speed: f32,
    /// Its top speed across its frame and up it, x and z of the same triple: 0 on 65 of the 66
    /// rounds, and 2 on `bp_b_04` (docs/29, "The round's start"). Nothing holds a round to
    /// either: it is only what a command pulls toward.
    pub side_speed: [f32; 2],
    /// The controller's first triple, x, y and z: the acceleration a command pulls each axis
    /// of the round's velocity at. A round's live block is its authored one, kind 9 being left
    /// out of the recompute that doubles it (`Control.dll:0x1000fca6`).
    pub acceleration: [f32; 3],
    /// The command its load group sets (block entry 0, action 12: `IControl` slot 3 with
    /// v4..v6 × 0.001, `0x100034ac`): (0, 1, 0) on the 14 missiles and rockets, nothing on the
    /// other 52 rounds (docs/29, "The round's start").
    pub command: [f32; 3],
    /// File +108.
    pub range: f32,
    /// The collision radius: the mesh's stream-2 header sphere times the object's
    /// largest scale, and a round is never scaled (docs/26, "The hit test").
    pub radius: f32,
    /// Node 0's hit points: a round dies from full health.
    pub hit_points: f32,
    /// Node 0's `.exp`, which goes off where the round is killed.
    pub hit: Option<Explosion>,
    /// The `.exp` block entry 4's action 27 names, at the end of the range.
    pub range_end: Option<Explosion>,
    pub seeker: Option<Seeker>,
    /// The controller's fourth triple: the most it turns about each axis, rad/s.
    pub turn_rate: [f32; 3],
    /// Its controller's mode: 3 falls under the world's gravity (docs/24, "Gravity").
    pub mode: i32,
    /// Its first state's fixed step, ms: what it flies by, cut so that speed × step is 5 m at most
    /// ([`Round::flown`]).
    #[serde(default)]
    pub step_ms: f32,
    /// Its controller's `+92`, ms: how long it lasts once node 0 is destroyed before
    /// `KillGameObject` deletes it (`Control.dll:0x100110b1`–`0x100110ce`, `0x1000d080`).
    pub lasts_ms: f32,
    /// Node 0's own sphere in the round's frame -- x across, y along its flight, z up -- its
    /// level-0 slot's through its rest pose: what a blast takes it by (interface `0x20` slot 3,
    /// `0x100100ea`). The header's sphere, [`RoundKind::radius`], on 63 of the 67 rounds.
    pub node_sphere: (Vec3, f32),
    /// Its other nodes, on the four rounds that have more than one: `ba_b_04` and `ba_b_05`, a
    /// body and six parts under a root, and the winged missiles `bm_b_04` and `bm_m_04`, three
    /// wings on node 0 (docs/26, "What a blast reaches").
    pub nodes: Vec<RoundNode>,
}

/// A node of a round past its node 0 (docs/26, "What a blast reaches"): its `.ndp` hit points
/// and blast, and its own sphere in the round's frame. Every one hangs under node 0, so the walk
/// from node 0 takes it when node 0 is destroyed (`0x10011130`), and its stage rising plays its
/// `.exp` and makes its hit, `ratio × damage + the life it lost`, in the `.exp`'s own radius, a
/// round's being absolute (`0x10011755`), about that sphere's centre.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RoundNode {
    pub hit_points: f32,
    pub blast: Option<Explosion>,
    pub centre: Vec3,
    /// Its own sphere's radius, which a blast takes it by (interface `0x20` slot 3).
    pub radius: f32,
    /// The node it hangs on, numbered as the mesh numbers them: 0 for node 0.
    pub parent: usize,
}

/// The most nodes a round has past its node 0: `ba_b_04`'s and `ba_b_05`'s seven.
pub const ROUND_OTHER_NODES: usize = 7;

impl RoundKind {
    /// The length of its state step at `speed`, ms: the state's own, cut so that speed × step is
    /// at most 5 m and held to 10 ms at the least (`Control.dll:0x1000550e`, `0x100057d6`).
    fn step_at(&self, speed: f32) -> f64 {
        let (step, speed) = (f64::from(self.step_ms), f64::from(speed));
        let reach = f64::from(VELOCITY_STEP_REACH) * 1000.0;
        let step = if speed * step > reach { reach / speed } else { step };
        step.clamp(f64::from(STEP_MIN) * 1000.0, f64::from(STEP_MAX) * 1000.0)
    }

    /// What a gun answers for the round it links (property `0x35`, kept at the gun's `+0x174`,
    /// `Control.dll:0x10029816`, `0x10013620` at a level ratio of 1): its nodes' hit points plus
    /// their explosions' damage (docs/14, "Ids 5 and 6 are damage a second"). A bullet's or a
    /// bolt's explosion does 1, and all the rest is its hit points.
    pub fn damage(&self) -> f32 {
        let blast = |e: &Option<Explosion>| e.as_ref().map_or(0.0, |e| e.damage);
        let others: f32 = self.nodes.iter().map(|n| n.hit_points + blast(&n.blast)).sum();
        self.hit_points + blast(&self.hit) + others
    }

    /// Whether it thrusts: a command set at load, which the gun finds non-zero as the round
    /// leaves (`Control.dll:0x1002a44f`) and hands back through `SetTangAccel` after the
    /// velocity, so the round is no longer in free flight (`0x100043d0`).
    pub fn thrusts(&self) -> bool {
        self.command != [0.0; 3]
    }

    /// Every explosion it can play: node 0's on a hit or a blast, its range end's, and its
    /// other nodes'.
    pub fn explosions(&self) -> impl Iterator<Item = &Explosion> {
        self.hit.iter().chain(&self.range_end).chain(self.nodes.iter().filter_map(|n| n.blast.as_ref()))
    }
}

/// The controller mode whose velocity integrator adds gravity (`0x10015879`).
pub const MODE_FALLING: i32 = 3;
/// The world's gravity (`Terrain.dll:0x10024c1a`).
pub const GRAVITY: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Round {
    /// Unique among the rounds a `Combat` has fired.
    pub id: u64,
    pub kind: usize,
    /// The target id of the robot that fired it, which it never strikes; `None` for the
    /// hero's, which never strikes the hero.
    pub owner: Option<usize>,
    pub previous: Vec3,
    pub position: Vec3,
    /// World velocity.
    pub velocity: Vec3,
    /// The round's own y, which it was created facing.
    pub forward: Vec3,
    pub remaining: f32,
    pub ratio: f32,
    /// Its node 0's life, which a shield sector it passes through takes from
    /// (`Control.dll:0x1000d1b4`).
    pub life: f32,
    /// The target its gun handed it (`0x1002a514`), which its seeker follows.
    pub target: Option<usize>,
    /// The node of that target the gun handed it with the id (`0x1002a514`, the gun's pair at
    /// `+0x108`): the player's target is handed with node 0 (`iron3d.dll:0x10091b0e`), an AI
    /// gun's with the part its fight module picked ([`Target::aim_part`]). The seeker steers
    /// at that node's own sphere (`Control.dll:0x100247c0`). `None` steers at [`Target::aim`].
    pub part: Option<(usize, usize)>,
    expired: bool,
    /// A blast took its node 0's life to 0 in flight: it went off there and then, its hit
    /// queued for its next step, and it flies on, hidden and out of the collision pass, until its
    /// range ends or its `+92` is up (docs/26, "What a blast reaches").
    pub blown: bool,
    /// Its blown node 0's hit, made at its next step about where node 0 was as it went off: the
    /// stage makes the hit there (`0x1001158a`) and queues it.
    owes: Option<Vec3>,
    /// Seconds left before a blown round is deleted.
    pub dying: Option<f32>,
    /// What blasts have taken from each of its other nodes, by [`RoundKind::nodes`].
    pub taken: [f32; ROUND_OTHER_NODES],
    /// The other nodes a blast knocked off, or that hang on one it did, a bit each by
    /// [`RoundKind::nodes`]: they never go off (docs/26, "What a blast reaches").
    pub knocked: u8,
    /// When its state step is up on the battle's clock, and how many milliseconds of flight a
    /// millisecond of that step is ([`Round::flown`]).
    #[serde(default)]
    step_ends_ms: f64,
    #[serde(default)]
    pace: f64,
}

impl Round {
    /// How many seconds the round flies from `from_ms` to `to_ms` on a computer on for `uptime`.
    ///
    /// A round is a machine: it plays a state by steps, and moves its velocity × the step's length
    /// in each, while the clock its next step waits for is a single and rounds the sum
    /// ([`Uptime::after`]). So on a computer long on it flies faster or slower than its speed, a
    /// laser's 10 ms being 8 of the clock's from 9.3 hours to 37.3.
    fn flown(&mut self, kind: &RoundKind, uptime: Uptime, from_ms: f64, to_ms: f64) -> f64 {
        if self.pace == 0.0 {
            self.step_ends_ms = from_ms;
        }
        let (mut at, mut flown) = (from_ms, 0.0);
        while at < to_ms {
            if self.step_ends_ms <= at {
                let step = kind.step_at(self.frame_speed());
                let begun = self.step_ends_ms;
                self.step_ends_ms = uptime.after(begun, step);
                self.pace = step / (self.step_ends_ms - begun);
            }
            let until = self.step_ends_ms.min(to_ms);
            flown += (until - at).max(0.0) * self.pace;
            at = until.max(at);
        }
        flown / 1000.0
    }

    /// The largest component of its velocity in its own frame, which cuts its step
    /// (`Control.dll:0x100054f5`-`0x10005525`).
    fn frame_speed(&self) -> f32 {
        let side = self.forward.cross(Vec3::Z).normalize_or(Vec3::X);
        let up = side.cross(self.forward).normalize_or(Vec3::Z);
        [self.forward, side, up].iter().fold(0.0, |most, axis| self.velocity.dot(*axis).abs().max(most))
    }
}

/// One mesh of a target, posed.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Part {
    pub mesh: Rc<Mesh>,
    /// Each node's world pose.
    pub nodes: Vec<Pose>,
    /// The object's uniform scale, which `nodes` carry in their translations.
    pub scale: f32,
    /// Its nodes' hit points; `None` where it takes no damage.
    pub life: Option<Life>,
    /// The earlier part and its node this part hangs on. In the game's one merged model a
    /// turret's or gun's own node 0 is not merged: that socket takes its place
    /// (`AniMesh.dll:0x1000a79d`, `Control.dll:0x10008c6a`, docs/28, "The order parts load
    /// in"), so the part's nodes go when the socket does.
    pub host: Option<(usize, usize)>,
    /// The triangles of the batches whose word carries 8, the portal quads: a segment passes
    /// them whatever their flags, as a mover does (docs/24, "The doorways are portal quads").
    /// Empty on a mesh that has none, which is every mesh but a building's.
    pub portals: Rc<Vec<bool>>,
}

impl Part {
    /// The level-0 slot node `node` draws and is struck through: its stage's variant's, or
    /// none once it is hidden (docs/26, "What a damaged node, a destroyed part and a dead
    /// unit draw").
    pub fn slot(&self, node: usize) -> Option<u16> {
        let n = self.mesh.nodes.get(node)?;
        let block = match self.life.as_ref().and_then(|l| l.nodes.get(node)) {
            Some(life) if life.hidden() => return None,
            Some(life) => life.block(),
            None => 0,
        };
        n.slot_index
            .get(block * parkan_formats::mesh::SLOTS_PER_VARIANT)
            .copied()
            .filter(|&s| s != parkan_formats::mesh::NO_SLOT)
    }

    /// A segment through the part as it stands, passing the triangles flagged `passes` and
    /// its portal quads.
    pub fn segment(&self, p0: Vec3, p1: Vec3, passes: u16) -> Option<Strike> {
        crate::hit::segment_mesh_skipping(
            &self.mesh,
            &self.nodes,
            self.scale,
            p0,
            p1,
            passes,
            |i| self.slot(i),
            |t| self.portals.get(t).copied().unwrap_or(false),
        )
    }
}

/// A component of an object's device manager: its class, and the node it sits on as a part
/// and a node of it (the record's `+4`, which the manager's query answers for id `0x200`,
/// docs/13, "The component record").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    pub class: i32,
    pub node: (usize, usize),
}

/// What a running-gear node weighs when the fight module picks the part to aim at
/// (`Behavior.dll:0x10025830`, the 7.5 at `0x10059978`).
pub const GEAR_WEIGHT: f32 = 7.5;

/// What a device of `class` weighs in that pick (the jump table at `0x100259c8` through the
/// byte map at `0x100259e8`): a deflector 30, a turret 20, a gun 15, an engine or a radar 14, a
/// power store 10, a fight shield 7, a repair system 3, anything else 1.
pub fn device_weight(class: i32) -> f32 {
    match class {
        21 => 30.0,
        1 => 20.0,
        2 => 15.0,
        5 | 8 => 14.0,
        19 => 10.0,
        9 => 7.0,
        15 => 3.0,
        _ => 1.0,
    }
}

/// An AI unit's line of fire is a sphere this thick, swept from end to end past each unit of
/// its own owner (`Behavior.dll:0x10024954`, into `0x10025c60`).
pub const LINE_RADIUS: f32 = 0.5;
/// A line shorter than this is clear though it meets a face flagged [`LINE_PASSES_FACE`]
/// (`0x100247aa`–`0x100247eb`, the 20 at `0x1005960c`).
pub const LINE_NEAR: f32 = 20.0;
pub const LINE_PASSES_FACE: u16 = 0x20;

/// Something a round can strike.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Target {
    pub parts: Vec<Part>,
    /// The bounding sphere the pass and the blasts test first.
    pub centre: Vec3,
    pub radius: f32,
    pub alive: bool,
    /// The object's placement.
    pub position: Vec3,
    /// The velocity its last step moved it at, property `0x27` (`Control.dll:0x1000deee`,
    /// docs/24, "What moves the body"): nothing for a building, a tree or a stone.
    #[serde(default)]
    pub velocity: Vec3,
    /// Its node sphere's centre in the world: interface `0x20` slot 3 asked by the default
    /// request with no node (docs/24, "Finding the ground"). A gate or a seeker with a target
    /// is always handed a node and asks that node's own sphere ([`Target::slot_sphere`],
    /// docs/29, "The part the AI aims at"); this is what one handed none falls back on.
    pub aim: Vec3,
    /// That sphere's radius, which the target panel's camera stands off by (docs/35, "The unit
    /// in the middle").
    pub aim_radius: f32,
    /// Its fight shield and deflector, where it has both; the bubble is
    /// [`Target::bubble_sphere`].
    pub shield: Option<Shield>,
    /// The agent's own sphere in the world, its centre and radius: its parts' stream-2 header
    /// spheres joined (`AniMesh.dll:0x10009510`), which interface `0x18` slot 9 hands out
    /// (`0x10014580`). The world's object pick asks for it (docs/42, "The object pick").
    pub agent_sphere: (Vec3, f32),
    /// A building's **construction sphere** in the world, `None` on anything else: the box
    /// round its ground plan's outer ring and the farthest corner + 5
    /// (`CBuilding::GetConstructionSphere`, `Terrain.dll:0x1005bd70`, `IBuilding` slot 15).
    /// It is the second sphere a building's collision object keeps
    /// (`Control.dll:0x1001ffb3`), and so a building's bubble ([`Target::bubble_sphere`]).
    pub construction: Option<(Vec3, f32)>,
    /// The height under which a building's own collision pass drops a round's bubble contact
    /// with it (`Control.dll:0x1001d846`): the lowest corner of its cut outer contour as the
    /// landscape's insertion laid it on the ground (`Terrain.dll:0x10010f55`-`0x10010f79`), handed
    /// to `IBasement` slot 6 (`0x10014654`) and read back through slot 7 (`0x10056aa0`). `None` on
    /// anything else, which no pass drops a contact for. Every round meets a building in the
    /// building's own pass, as its visitor (docs/24, "Walking into a building"), so this holds
    /// for every round a building's bubble stops.
    pub bubble_floor: Option<f32>,
    /// The level ratio its hit points were taken at (`+0x660`, docs/26, "The difficulty ratio"),
    /// by which one of its nodes going off as a blast multiplies the `.exp` damage
    /// (`Control.dll:0x10011794`).
    pub level_ratio: f32,
    /// Its device manager's components in its own order: the root's, then each fitted part's,
    /// an internal part standing in the slot it was fitted to.
    pub devices: Vec<Device>,
    /// The nodes whose `.ndp` flags carry `0x70`, a machine's running gear, in node order.
    pub gear: Vec<(usize, usize)>,
    /// Its control system's life update: its clock, its critical state and the burn.
    pub life_update: crate::critical::LifeUpdate,
}

impl Target {
    pub fn dead(&self) -> bool {
        self.parts.first().and_then(|p| p.life.as_ref()).is_some_and(|l| l.dead)
    }

    /// Part `p`'s life, `None` for a part that takes no damage.
    pub fn life(&self, p: usize) -> Option<&Life> {
        self.parts.get(p)?.life.as_ref()
    }

    /// The lives of its parts that take damage.
    pub fn lives(&self) -> impl Iterator<Item = &Life> + Clone {
        self.parts.iter().filter_map(|p| p.life.as_ref())
    }

    pub fn lives_mut(&mut self) -> impl Iterator<Item = &mut Life> {
        self.parts.iter_mut().filter_map(|p| p.life.as_mut())
    }

    /// Carry it `by`, whole: where its nodes stand and every sphere about them.
    pub fn shift(&mut self, by: Vec3) {
        for node in self.parts.iter_mut().flat_map(|p| &mut p.nodes) {
            for (at, by) in node.translation.iter_mut().zip(by.to_array()) {
                *at += f64::from(by);
            }
        }
        for at in [&mut self.position, &mut self.centre, &mut self.aim, &mut self.agent_sphere.0] {
            *at += by;
        }
    }

    /// Carry it by the motion `by`, turn and all: its nodes and every sphere about them.
    pub fn carry(&mut self, by: &Pose) {
        for node in self.parts.iter_mut().flat_map(|p| &mut p.nodes) {
            *node = by.compose(node);
        }
        for at in [&mut self.position, &mut self.centre, &mut self.aim, &mut self.agent_sphere.0] {
            *at = Vec3::from_array(by.apply(at.to_array().map(f64::from)).map(|c| c as f32));
        }
    }

    /// The owner word reads `0xfffe` (`Control.dll:0x10011098`): node 0 or a vital node of its
    /// first part is destroyed. A unit so marked is dead; a building is a shell.
    pub fn marked(&self) -> bool {
        self.parts.first().and_then(|p| p.life.as_ref()).is_some_and(|l| l.marked)
    }

    /// Its control system's nodes in its own order (`+0x55c`), as (part, node): each part's after
    /// the parts before it, a fitted part's node 0 left out, its socket standing in its place
    /// (`Control.dll:0x10008c6a`, docs/28, "The order parts load in"). A part that takes no
    /// damage has none.
    pub fn life_order(&self) -> Vec<(usize, usize)> {
        let mut order = Vec::new();
        for (p, part) in self.parts.iter().enumerate() {
            let Some(life) = part.life.as_ref() else { continue };
            let first = usize::from(part.host.is_some());
            order.extend((first..life.nodes.len()).map(|n| (p, n)));
        }
        order
    }

    /// The life its control system has left and the life it was loaded with, over
    /// [`Target::life_order`]'s nodes (`+0x590`, `+0x58c`).
    pub fn life_totals(&self) -> (f32, f32) {
        self.life_order()
            .into_iter()
            .filter_map(|(p, n)| self.parts.get(p)?.life.as_ref()?.nodes.get(n))
            .fold((0.0, 0.0), |(l, f), n| (l + n.life, f + n.max))
    }

    /// Its running gear's life fractions summed, and how many nodes carry it
    /// (`0x10012ab2`–`0x10012ad4`).
    pub fn gear_share(&self) -> (f32, usize) {
        (self.gear.iter().map(|&node| self.condition(node)).sum(), self.gear.len())
    }

    /// The object's turn: its first node's, as placed.
    pub fn rotation(&self) -> glam::Quat {
        let Some(pose) = self.parts.first().and_then(|p| p.nodes.first()) else {
            return glam::Quat::IDENTITY;
        };
        let [w, x, y, z] = pose.rotation.map(|v| v as f32);
        glam::Quat::from_xyzw(x, y, z, w).normalize()
    }

    /// The share of its life node `node` of part `part` keeps: a device's condition, the node's
    /// life fraction ([`crate::damage::NodeLife::fraction`]). A node that takes no damage is whole.
    pub fn condition(&self, (part, node): (usize, usize)) -> f32 {
        let Some(n) = self.parts.get(part).and_then(|p| p.life.as_ref()).and_then(|l| l.nodes.get(node))
        else {
            return 1.0;
        };
        if n.destroyed { 0.0 } else { n.fraction().clamp(0.0, 1.0) }
    }

    /// Whether something it goes or fights by is worn enough to need service, whatever life the
    /// whole of it has left (`Behavior.dll:0x1001c7d4`-`0x1001c985`, docs/27, "What sends a bot
    /// to a dock"): its running gear's mean life under [`SERVICE_GEAR`], where it has any; a
    /// turret or a gun under [`SERVICE_GUN_LIFE`] of its node's; or a turret, an engine, a radar
    /// or a builder's beam under [`SERVICE_DEVICE_LIFE`].
    pub fn worn(&self) -> bool {
        let (gear, n) = self.gear_share();
        n > 0 && gear / (n as f32) < SERVICE_GEAR
            || self.devices.iter().any(|d| {
                let bar = match d.class {
                    2 => SERVICE_GUN_LIFE,
                    1 | 5 | 8 | 30 => SERVICE_DEVICE_LIFE,
                    _ => return false,
                };
                self.condition(d.node) < bar
            })
    }

    /// Whether it has no turret to work with (`Behavior.dll:0x1001c9a0`), which a transport's
    /// round asks at every takt: none fitted, or one under [`SERVICE_GUN_LIFE`] of its life.
    pub fn without_turret(&self) -> bool {
        let mut turrets = self.devices.iter().filter(|d| d.class == 1).peekable();
        turrets.peek().is_none() || turrets.any(|d| self.condition(d.node) < SERVICE_GUN_LIFE)
    }

    /// One node's own sphere in the world: what interface `0x20` slot 3 answers a request whose
    /// fourth word is 1 (`AniMesh.dll:0x1000f3c5`) -- the sphere of the node's level-0 slot in
    /// its current variant, through the node's matrix, or the node's origin with no radius
    /// where it has no such slot (`0x1000f40e`). The turret, the gun's gate, the seeker and the
    /// fight module's line all ask it of the node they are handed.
    pub fn slot_sphere(&self, (part, node): (usize, usize)) -> Option<(Vec3, f32)> {
        let p = self.parts.get(part)?;
        let pose = p.nodes.get(node)?;
        let Some(slot) = p.slot(node).and_then(|s| p.mesh.slots.get(usize::from(s))) else {
            return Some((vec(pose.translation), 0.0));
        };
        let [cx, cy, cz, r] = slot.sphere;
        let centre = pose.apply([cx, cy, cz].map(|v| f64::from(v * p.scale)));
        Some((vec(centre), r * p.scale))
    }

    /// The part of it an AI unit aims at (`Behavior.dll:0x10025830`), the node the fight module
    /// hands the turret with the target (`0x10024b1b`, `0x10024f8f`): the heaviest of its
    /// running-gear nodes and its devices that still has life, each weighing its class's
    /// figure × (2 − its node's share of life), so a damaged part outweighs a whole one of
    /// its class. Both lists are walked from the last, and only a greater weight takes the
    /// pick, so among equals the last listed keeps it. `None` where nothing has life, which
    /// the callers take as node 0.
    pub fn aim_part(&self) -> Option<(usize, usize)> {
        let mut best: Option<((usize, usize), f32)> = None;
        let gear = self.gear.iter().rev().map(|&node| (node, GEAR_WEIGHT));
        let devices = self.devices.iter().rev().map(|d| (d.node, device_weight(d.class)));
        for (node, weight) in gear.chain(devices) {
            let share = self.condition(node);
            if share <= 0.0 {
                continue;
            }
            let score = (2.0 - share) * weight;
            if score > best.map_or(0.0, |(_, b)| b) {
                best = Some((node, score));
            }
        }
        best.map(|(node, _)| node)
    }

    /// Where a seeker handed `part` steers (`Control.dll:0x100247c0`): at that node's own
    /// sphere's centre while the node has life, then at node 0's, and nowhere once node 0's is
    /// gone.
    pub fn seeker_point(&self, part: (usize, usize)) -> Option<Vec3> {
        let node = if self.condition(part) > 0.0 { part } else { (0, 0) };
        (self.condition(node) > 0.0).then(|| self.slot_sphere(node)).flatten().map(|(c, _)| c)
    }

    /// Its shield's bubble while it is up.
    fn bubble(&self) -> Option<&Shield> {
        self.shield.as_ref().filter(|s| self.alive && s.up())
    }

    /// The sphere its bubble is, a centre and a radius in the world: what its device manager's
    /// slot 12 writes out when it is asked with 2 (`Control.dll:0x1002c500`). The routine asks
    /// the control system's owner for `IBuilding`, interface `0x17`; a building answers and
    /// its slot 15 gives the **construction sphere** (`Terrain.dll:0x1005c540`), and anything
    /// else falls to interface `0x18` slot 9, the **agent's sphere** (`0x1002c537`). The same
    /// call answers in `al` whether the bubble is up ([`Shield::up`]), and the sphere is
    /// written either way.
    ///
    /// Three things ask it: the collision object, which keeps it as a building's second
    /// sphere and sweeps a round against that one where it sweeps a unit's first, its agent
    /// sphere (`0x1001ffb3`, `0x1001d6cd`); a blast's shield step, for the bubble it must
    /// cross from outside (`0x1000ff6a`); and the sector pick, for the centre the sector is
    /// told from and the flash stands at, sized by its radius (`0x1002c5cf`).
    pub fn bubble_sphere(&self) -> (Vec3, f32) {
        self.construction.unwrap_or(self.agent_sphere)
    }
}

/// What a round's explosion names (`0x10011479`, `0x1000d23f`): a node it struck, with the
/// struck face's normal, a shield sector of the object whose bubble stopped it, or nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Struck {
    Nothing,
    Node(usize, usize, usize, Vec3),
    Bubble(usize, usize),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Event {
    /// A round struck a target's node, the ground (`target` `None`), or a target's bubble, which
    /// stopped it (`node` `None`; `part` 0).
    Struck { round: Round, target: Option<usize>, part: usize, node: Option<usize>, point: Vec3 },
    /// An explosion went off: a round's on a hit, or its range end's.
    /// `forward` is the round's own y, the axis a placement-0 effect goes off along.
    Exploded { kind: usize, point: Vec3, forward: Vec3, at_range: bool },
    /// Damage landed on a node, and whether it destroyed it.
    Damaged { target: usize, part: usize, node: usize, damage: f32, destroyed: bool },
    /// A node's stage rose: its explosion plays (docs/26, "What a damaged node, a destroyed
    /// part and a dead unit draw").
    Staged { target: usize, part: usize, node: usize },
    /// A node reached its last stage and is gone from the world.
    Hidden { target: usize, part: usize, node: usize },
    /// A destroyed part was knocked off, and flies from now.
    KnockedOff { target: usize, part: usize, node: usize },
    /// A node's stage fell as it gained life back, and it is in the world again if its last
    /// stage had hidden it.
    Restored { target: usize, part: usize, node: usize },
    /// A target died.
    Killed { target: usize },
    /// A hit reached a target, whatever it did to it (`0x1000ebdf`, `0x1000d1ed`): its
    /// behaviour learns who fired, `owner` as a round names it.
    Hurt { target: usize, owner: Option<usize> },
    /// A hit met a shield sector with strength left: the generator's effect plays at the
    /// bubble, turned toward `point` (`Control.dll:0x1002c83e`).
    ShieldHit { target: usize, point: Vec3 },
    /// A round left the map, with no explosion.
    Gone { round: Round },
    /// A round's flight is over, `round.position` where it stopped: `end` names the block
    /// entry whose group runs. None of the three deletes it at once: it stays its controller's
    /// `+92` ms (docs/29-weapons/, "A beam outlives its round").
    Ended { round: Round, end: RoundEnd },
    /// A round a blast took in the air has flown its `+92` ms since and is deleted where it is,
    /// with every effect on it (`Control.dll:0x1000d080`–`0x1000d0af`), no block entry having run.
    Deleted { round: Round },
    /// A blast took a round's node 0 in the air: its `.exp` plays at `point`, its node's sphere,
    /// there and then (`0x1000edce` → `0x10011220`), its hit made at the round's next step.
    Blown { round: Round, point: Vec3 },
    /// Node `node` of a round of more than one went off, the walk from its node 0 taking it:
    /// its own `.exp` plays at `point`, its sphere's centre.
    NodeWent { round: Round, node: usize, point: Vec3 },
    /// A control system's life update turned it: critical (`on`), when block entry 6 runs and
    /// condition byte 14 is set, or critical no more, when entry 7 runs and the byte is cleared
    /// (`Control.dll:0x10012bfb`, `0x10012b12`).
    Critical { target: usize, on: bool },
    /// A life update found it critical and burnt it, switching every repair system it carries
    /// off (`0x10012c4e`–`0x10012c97`).
    Burnt { target: usize },
}

/// How a round's flight ended: the block entry whose group runs (`docs/29-weapons/`, "How
/// a round ends").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoundEnd {
    /// Entry 2, a hit.
    Hit,
    /// Entry 3, the map's edge.
    Edge,
    /// Entry 4, the end of its range.
    Range,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Combat {
    pub kinds: Vec<RoundKind>,
    pub rounds: Vec<Round>,
    pub targets: Vec<Target>,
    /// The player's hero, which is no placed object's target but is struck like one:
    /// numbered after the targets ([`Combat::hero_index`]), as the radar numbers it.
    pub hero: Option<Target>,
    pub fired: u64,
    /// Targets not in the world yet, which no round strikes and nothing sees: a building its
    /// controller has not placed in the landscape. A building made in play is hidden (node
    /// flag 1) for the same 40 s, and every segment query passes a hidden node over
    /// (`AniMesh.dll:0x10010dc0`, docs/26, "What a hidden node is left out of"); the
    /// command-mode pick, which asks for its sphere alone, still meets it, and so does a blast,
    /// which takes each node by its sphere and never asks the flag.
    pub absent: std::collections::BTreeSet<usize>,
    /// Targets whose object is deleted, `World3D.dll!KillGameObject` once a dead unit's time is
    /// up: no object answers their id, so a round one of them fired is worth nothing where it
    /// goes off (`Control.dll:0x10011783`, docs/26, "Whose hit it is, and whom it spares").
    pub gone: std::collections::BTreeSet<usize>,
    /// Targets that are invulnerable, property 162 (`Control.dll` `+0x5b0`): a hit tells one who
    /// fired and spends its shield, and reaches none of its nodes (`0x1000ed40`-`0x1000ed48`).
    #[serde(default)]
    pub invulnerable: std::collections::BTreeSet<usize>,
    /// The blasts that went off in a step's collision pass, for the rounds still in the air:
    /// each centre, radius and damage, and the round it was.
    pub bursts: Vec<(Vec3, f32, f32, u64)>,
    /// Rounds whose node 0 went off, whose other nodes go off at the next step, the walk from
    /// node 0 taking them (`0x10013136`): each round where it went, and whether their effects
    /// have played.
    pub walks: Vec<(Round, bool)>,
    /// The shift register the life updates' wait is jittered by (`0x10043228`).
    pub life_jitter: crate::economy::ShiftJitter,
    /// The computer's uptime, which says how fast a round flies for its speed ([`Round::flown`]),
    /// and the battle's own time, ms, which a computer just switched on has no use for.
    #[serde(default)]
    pub uptime: Uptime,
    #[serde(default)]
    pub clock_ms: f64,
}

/// Part `p`'s socket, as the walk from node 0 treats the node standing in for the part's node 0
/// (`0x10011130`): once the socket is destroyed, or its stage rose in this takt (`rose`, by
/// part), the part's node 0 is destroyed, so its own walk takes every node below it. A turret
/// shot off takes its guns and its radar with it.
///
/// STAND-IN: docs/26-damage/evidence/wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw
/// -- in the game the socket stands for the part's node 0 and its knocked-off flight carries
/// the part's nodes; the engine keeps a life per part, so the part's node 0 is destroyed where
/// it stands and its nodes explode and go there, not in the air.
fn follow_socket(target: &mut Target, p: usize, rose: &[Vec<usize>]) {
    let Some((h, socket)) = target.parts[p].host.filter(|&(h, _)| h < p) else { return };
    let host = target.parts[h].life.as_ref().and_then(|l| l.nodes.get(socket));
    if !host.is_some_and(|n| n.destroyed) && !rose[h].contains(&socket) {
        return;
    }
    let Some(life) = target.parts[p].life.as_mut() else { return };
    let Some(root) = life.nodes.first().filter(|n| !n.destroyed) else { return };
    let all = root.life;
    life.lose(0, all);
}

/// A unit dead (`0x10011098`): out of the fight, and every part goes with node 0, which
/// takes the unit's whole life so the walk takes every node below it (`0x10011105`). It is
/// a vital node's death that makes this do work on the part it happened in: the hero and
/// the two monster chassis die when a leg segment goes, and node 0 is then taken with it
/// (docs/26, "What the loader takes from the mesh").
///
/// STAND-IN: docs/26-damage/evidence/wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw
/// -- a unit's life system holds the nodes of all its models under one root; the engine
/// keeps a life per part, so a dead unit's other parts' roots are destroyed with it, and a
/// part's root has no parent to be knocked off from.
fn kill(target: &mut Target) {
    target.alive = false;
    for part in target.parts.iter_mut() {
        let Some(life) = part.life.as_mut() else { continue };
        for root in 0..life.nodes.len() {
            if life.parents[root].is_none() {
                let all = life.nodes[root].life;
                life.lose(root, all);
            }
        }
    }
}

/// One tick of a seeker's steering (`Control.dll:0x100247c0`, `0x1000cd0a`). The seeker
/// answers while the target is within its reach and inside its cone. Its heading, in
/// the round's frame, gives two angles, of z against y and of x against y, a quarter
/// turn when the target is abeam. Each is asked for within the tick and held to the
/// turn rate about its axis.
///
/// The two become the round's spin (`IControl` slot 4, `0x10004440`, written at `0x1000cea8`),
/// which the step turns its frame by (`0x10014e43`). The velocity is kept in that frame
/// (control `+0x1c8`) and turned into the world by the frame each step starts with
/// (`0x10014610`, `0x10014756`), so **it turns with the round**: docs/29, "Guided rounds differ
/// in how hard they steer".
fn steer(r: &mut Round, seeker: Seeker, turn: [f32; 3], target: Vec3, dt: f32) {
    let to = target - r.position;
    let distance = to.length();
    if dt <= 0.0
        || distance <= 0.0
        || distance > seeker.reach
        || r.forward.dot(to / distance) < seeker.cone.cos()
    {
        return;
    }
    let side = r.forward.cross(Vec3::Z).normalize_or(Vec3::X);
    let up = side.cross(r.forward).normalize_or(Vec3::Z);
    let (x, y, z) = (to.dot(side), to.dot(r.forward), to.dot(up));
    let angle = |a: f32| if y == 0.0 { std::f32::consts::FRAC_PI_2.copysign(a) } else { (a / y).atan() };
    let pitch = (angle(z) / dt).clamp(-turn[0], turn[0]) * dt;
    let yaw = (-angle(x) / dt).clamp(-turn[2], turn[2]) * dt;
    let q = glam::Quat::from_axis_angle(up, yaw) * glam::Quat::from_axis_angle(side, pitch);
    r.forward = (q * r.forward).normalize_or(r.forward);
    r.velocity = q * r.velocity;
}

/// A round's own frame as a matrix from its axes to the world: x across, y along its flight
/// (it is made facing it, `0x1002a387`), z up, as its model is drawn.
pub fn round_frame(r: &Round) -> glam::Mat3 {
    let y = r.forward;
    let x = y.cross(Vec3::Z).normalize_or(Vec3::X);
    glam::Mat3::from_cols(x, y, x.cross(y))
}

/// World xyz to the f64 poses use.
fn arr(v: Vec3) -> [f64; 3] {
    [f64::from(v.x), f64::from(v.y), f64::from(v.z)]
}

fn vec(v: [f64; 3]) -> Vec3 {
    Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

impl Combat {
    /// The hero's number among the targets: the one after the last.
    pub fn hero_index(&self) -> usize {
        self.targets.len()
    }

    /// The hero's part `p`'s life ([`Target::life`]).
    pub fn hero_life(&self, p: usize) -> Option<&Life> {
        self.hero.as_ref()?.life(p)
    }

    /// Target `t`, the hero's number giving the hero.
    pub fn target(&self, t: usize) -> Option<&Target> {
        match t.cmp(&self.targets.len()) {
            std::cmp::Ordering::Less => self.targets.get(t),
            std::cmp::Ordering::Equal => self.hero.as_ref(),
            std::cmp::Ordering::Greater => None,
        }
    }

    pub fn target_mut(&mut self, t: usize) -> Option<&mut Target> {
        match t.cmp(&self.targets.len()) {
            std::cmp::Ordering::Less => self.targets.get_mut(t),
            std::cmp::Ordering::Equal => self.hero.as_mut(),
            std::cmp::Ordering::Greater => None,
        }
    }

    /// Every control system's life update that is due at `now_ms` (`Control.dll:0x10012a40`, from
    /// the control tick at `0x1000c7f5`; docs/13, "The life update, read through"), each the
    /// seconds since its last:
    ///
    /// 1. an object `invulnerable` says is runs none of it (`+0x5b0`, `0x10012a47`);
    /// 2. a unit's ground deals it `ground(t)` a second, shared over its nodes, before anything
    ///    else (`0x10012a53`–`0x10012a7e`; docs/24, "Water and lava beds kill");
    /// 3. with no life changed since the last, nothing more (`0x10012a83`);
    /// 4. the critical test, block entry 6 as it turns critical and 7 as it recovers
    ///    ([`crate::critical::Critical::update`]);
    /// 5. **the wreck's burn**, while critical: a tenth of the life it went critical at a second,
    ///    taken from its last node down so node 0 goes last ([`crate::damage::loss_from_last`]),
    ///    and every repair system it carries switched off.
    ///
    /// The stages the losses raise follow at the next [`Combat::takt_lives`]. While a briefing
    /// plays every object but the hero is paused (property `0x20a`, docs/21): `paused` keeps their
    /// clocks moving and does nothing else.
    pub fn life_updates(
        &mut self,
        now_ms: f64,
        paused: bool,
        ground: &dyn Fn(usize) -> f32,
        invulnerable: &dyn Fn(usize) -> bool,
    ) -> Vec<Event> {
        if self.life_jitter == crate::economy::ShiftJitter::default() {
            self.life_jitter = crate::economy::ShiftJitter::seeded(crate::critical::LIFE_JITTER_SEED);
        }
        let mut events = Vec::new();
        let hero = self.hero_index();
        for t in 0..=self.targets.len() {
            if self.absent.contains(&t) || self.gone.contains(&t) {
                continue;
            }
            let jitter = self.life_jitter.next_ms();
            let Some(target) = self.target_mut(t) else { continue };
            let Some(seconds) = target.life_update.due(now_ms, jitter) else { continue };
            if (paused && t != hero) || invulnerable(t) || !target.parts.iter().any(|p| p.life.is_some()) {
                continue;
            }
            let rate = ground(t);
            if rate > 0.0 && target.alive {
                events.extend(self.ground_loss(t, rate * seconds));
            }
            let Some(target) = self.target_mut(t) else { continue };
            let (total, full) = target.life_totals();
            let gear = Some(target.gear_share());
            let Some(ran) = target.life_update.run(total, full, gear, seconds) else { continue };
            if let Some(turn) = ran.turn {
                events.push(Event::Critical { target: t, on: turn == crate::critical::Turn::Critical });
            }
            let Some(loss) = ran.burn else { continue };
            events.push(Event::Burnt { target: t });
            events.extend(self.burn(t, loss));
        }
        events
    }

    /// The wreck's burn on target `t`: `loss` from its last node down, as damage events.
    fn burn(&mut self, t: usize, loss: f32) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(target) = self.target_mut(t) else { return events };
        let order = target.life_order();
        let was_dead = target.dead();
        let before: Vec<f32> =
            target.parts.iter().map(|p| p.life.as_ref().map_or(0.0, Life::total)).collect();
        let mut lives: Vec<&mut Life> = Vec::new();
        let mut index = vec![usize::MAX; target.parts.len()];
        for (p, part) in target.parts.iter_mut().enumerate() {
            if let Some(life) = part.life.as_mut() {
                index[p] = lives.len();
                lives.push(life);
            }
        }
        let order: Vec<(usize, usize)> = order.into_iter().map(|(p, n)| (index[p], n)).collect();
        let destroyed = crate::damage::loss_from_last(&mut lives, &order, loss);
        drop(lives);
        for (p, part) in target.parts.iter().enumerate() {
            let Some(life) = part.life.as_ref() else { continue };
            let damage = before[p] - life.total();
            if damage > 0.0 {
                let gone = destroyed.iter().any(|&(l, _)| l == index[p]);
                events.push(Event::Damaged { target: t, part: p, node: 0, damage, destroyed: gone });
            }
        }
        if !was_dead && target.dead() {
            kill(target);
            events.push(Event::Killed { target: t });
        }
        events
    }

    /// Target `t`'s life put at `share` of its whole, property `0x31` with less than it has
    /// (`Control.dll:0x1000e9b0`-`0x1000e9c2`): the node update with its first flag set, so the
    /// loss comes off its last node first, as the burn's does ([`crate::damage::loss_from_last`]).
    pub fn lower_life(&mut self, t: usize, share: f32) -> Vec<Event> {
        let Some(target) = self.target_mut(t) else { return Vec::new() };
        let lives = || target.parts.iter().filter_map(|p| p.life.as_ref());
        let (left, whole) = lives().fold((0.0, 0.0), |(l, w), x| (l + x.total(), w + x.full()));
        let loss = left - whole * share;
        if loss > 0.0 { self.burn(t, loss) } else { Vec::new() }
    }

    /// Every target by its number, the hero last.
    pub fn every(&self) -> impl Iterator<Item = (usize, &Target)> {
        self.targets.iter().chain(self.hero.as_ref()).enumerate().filter(|(t, _)| !self.absent.contains(t))
    }

    /// A round leaves a muzzle (`0x1002a387`): facing `direction` with z up, with its gun's
    /// `target`. A round that sets no command leaves at its top speed plus the shooter's world
    /// velocity, in free flight; one that thrusts leaves at the shooter's velocity alone and is
    /// handed its command after it (`0x1002a467`-`0x1002a4eb`).
    #[allow(clippy::too_many_arguments)]
    pub fn fire(
        &mut self,
        kind: usize,
        owner: Option<usize>,
        muzzle: Vec3,
        direction: Vec3,
        shooter_velocity: Vec3,
        ratio: f32,
        target: Option<usize>,
    ) -> Option<u64> {
        let k = self.kinds.get(kind)?;
        let forward = direction.normalize_or(Vec3::Y);
        self.fired += 1;
        self.rounds.push(Round {
            id: self.fired,
            kind,
            owner,
            previous: muzzle,
            position: muzzle,
            velocity: if k.thrusts() { shooter_velocity } else { forward * k.top_speed + shooter_velocity },
            forward,
            remaining: k.range,
            ratio,
            life: ratio * k.hit_points,
            target,
            part: None,
            expired: false,
            blown: false,
            owes: None,
            dying: None,
            taken: [0.0; ROUND_OTHER_NODES],
            knocked: 0,
            step_ends_ms: 0.0,
            pace: 0.0,
        });
        Some(self.fired)
    }

    /// The nearest thing a round's segment meets: the ground, or a live target other
    /// than `skip` (the hero, for `None`), passing the triangles a round passes. Returns the
    /// strike and the target struck.
    pub fn first_hit(
        &self,
        ground: &Ground,
        skip: Option<usize>,
        p0: Vec3,
        p1: Vec3,
        radius: f32,
    ) -> Option<(Strike, Option<usize>, usize)> {
        self.nearest(ground, skip, p0, p1, radius, ROUND_SKIPS_FACE)
    }

    /// Whether a clear line runs from `p0` to `p1`: the query an effect's view test makes.
    ///
    /// It goes into `IWorld` slot 7, the **sight ray's** own entry
    /// (`Effect.dll:0x10007f7f`), with a record that excludes no face class at all, so
    /// unlike a round's ground query it stops on a lake's surface; its one excluded world
    /// flag is on 0 of the 275882 shipped faces (docs/11, "How often the point is tested,
    /// and what the ray meets"). Nor does it leave out any object: units are in its class mask
    /// `0x41a`, and the hero is one, so a point inside the hero's own body is out of view.
    pub fn clear_line(&self, ground: &Ground, p0: Vec3, p1: Vec3) -> bool {
        self.nearest_among(ground, p0, p1, 0.0, SIGHT_SKIPS_FACE, true, |_| true).is_none()
    }

    /// [`Combat::first_hit`], passing the triangles whose flags meet `passes`.
    fn nearest(
        &self,
        ground: &Ground,
        skip: Option<usize>,
        p0: Vec3,
        p1: Vec3,
        radius: f32,
        passes: u16,
    ) -> Option<(Strike, Option<usize>, usize)> {
        self.nearest_over(ground, skip, p0, p1, radius, passes, false)
    }

    /// [`Combat::nearest`], with `water` taking the water surface as ground too.
    #[allow(clippy::too_many_arguments)]
    fn nearest_over(
        &self,
        ground: &Ground,
        skip: Option<usize>,
        p0: Vec3,
        p1: Vec3,
        radius: f32,
        passes: u16,
        water: bool,
    ) -> Option<(Strike, Option<usize>, usize)> {
        let skip = skip.unwrap_or(self.hero_index());
        self.nearest_among(ground, p0, p1, radius, passes, water, |id| id != skip)
    }

    /// [`Combat::nearest_over`] among the live targets `visit` admits.
    #[allow(clippy::too_many_arguments)]
    fn nearest_among(
        &self,
        ground: &Ground,
        p0: Vec3,
        p1: Vec3,
        radius: f32,
        passes: u16,
        water: bool,
        visit: impl Fn(usize) -> bool,
    ) -> Option<(Strike, Option<usize>, usize)> {
        let ray = if water { ground.segment_including_water(p0, p1) } else { ground.segment(p0, p1) };
        let mut best: Option<(Strike, Option<usize>, usize)> = ray.map(|s| (s, None, 0));
        for (id, target) in self.every() {
            if !target.alive || !visit(id) {
                continue;
            }
            let still = (target.centre, target.centre);
            if swept_spheres(still, target.radius, (p0, p1), radius).is_none() {
                continue;
            }
            for (p, part) in target.parts.iter().enumerate() {
                if let Some(s) = part.segment(p0, p1, passes)
                    && best.as_ref().is_none_or(|(b, _, _)| s.d2 < b.d2)
                {
                    best = Some((s, Some(id), p));
                }
            }
        }
        best
    }

    /// Whether an AI unit's line of fire from `p0` to `p1` is clear (`Behavior.dll:0x10024464`–
    /// `0x10024989`), the ends being [`crate::behaviour::fire_line`]'s.
    ///
    /// The line goes into `IWorld` slot 12 (`Terrain.dll:0x10025540`), the segment query that
    /// leaves out the objects whose ids it is handed: the firing unit and its target. Its record
    /// is `[0x40a, 0, 0, 0, 0, 8, 0, 0]` (`0x10024470`–`0x100244bc`): classes 1, 3 and 10 -- the
    /// landscape, buildings and scenery, and no unit -- with no triangle passed and no face
    /// class excluded, so a lake's sheet stops it as it stops the sight. `solid` says which
    /// targets are of those classes. Whatever it meets blocks the line, but for a face flagged
    /// [`LINE_PASSES_FACE`] met by a line under [`LINE_NEAR`] long.
    ///
    /// With nothing met, each unit in `allies` -- the units of the firing unit's owner, itself
    /// left out (`0x10024802`–`0x1002497b`) -- blocks it when a sphere of [`LINE_RADIUS`] swept
    /// along the line touches its agent sphere (`0x10025c60`).
    pub fn fire_line_clear(
        &self,
        ground: &Ground,
        p0: Vec3,
        p1: Vec3,
        solid: impl Fn(usize) -> bool,
        allies: impl IntoIterator<Item = usize>,
    ) -> bool {
        if let Some(lets_by) = self.line_meets(ground, p0, p1, solid) {
            return lets_by;
        }
        // `0x10025d79`: a line with no length to speak of sweeps nothing.
        let sweeps = (p1 - p0).length_squared() >= 0.001;
        !allies.into_iter().filter_map(|id| self.target(id)).any(|ally| {
            let (centre, radius) = ally.agent_sphere;
            let inside = p0.distance_squared(centre) < (LINE_RADIUS + radius).powi(2);
            inside || (sweeps && swept_spheres((p0, p1), LINE_RADIUS, (centre, centre), radius).is_some())
        })
    }

    /// What a line from `p0` to `p1` meets, by the query above (`IWorld` slot 12) over the
    /// landscape and the targets `solid` takes: `None` for nothing, and otherwise whether what it met
    /// lets it by, a face flagged [`LINE_PASSES_FACE`] on a line under [`LINE_NEAR`]. An attack asks
    /// it between itself and a target in a building too (`Behavior.dll:0x10027bc8`-`0x10027c36`).
    pub fn line_meets(
        &self,
        ground: &Ground,
        p0: Vec3,
        p1: Vec3,
        solid: impl Fn(usize) -> bool,
    ) -> Option<bool> {
        let (strike, struck, part) =
            self.nearest_among(ground, p0, p1, 0.0, SIGHT_SKIPS_FACE, true, solid)?;
        let flags = struck
            .and_then(|id| self.target(id))
            .and_then(|t| t.parts.get(part))
            .zip(strike.triangle)
            .and_then(|(p, t)| p.mesh.face_flags.get(t).copied());
        Some(flags.is_some_and(|f| f & LINE_PASSES_FACE != 0) && p0.distance(p1) < LINE_NEAR)
    }

    /// The sight's aim point (`0x1002a610`): the first thing the ray from `origin` along
    /// `direction` meets, pushed out to at least 100 m; `None` when it meets nothing.
    /// The ray asks for every class and passes no triangle (`0x1002adc0`), so it can stop
    /// on leaves a round flies through.
    ///
    /// **The landscape is the first object the ray walks** (*read*): `IWorld` slot 7 takes
    /// the world's root (`Terrain.dll:0x10024feb`) and the root is the landscape --
    /// `CLightning::Init` panics "Root object is not a landscape" unless its class is 1
    /// (`0x10071c41`) -- the walk admits an object whose `1 << class` meets the query's
    /// mask (`0x1002510f`, the table of `1 << N` at `0x1009a5f0`), which `0xfff` does, and
    /// the landscape's interface `0x18` slot 6 is `GetFirstIntersectedFace`
    /// (`0x1001a202`, vtable `0x1009a3f8`). The ray excludes no face, so unlike a round it
    /// stops on a lake's surface.
    pub fn aim_point(
        &self,
        ground: &Ground,
        owner: Option<usize>,
        origin: Vec3,
        direction: Vec3,
    ) -> Option<Vec3> {
        let s = direction.normalize_or(Vec3::Y);
        // The ray to 1,000,000 m is cut at the map box's far corner: nothing lies beyond.
        let (lo, hi) = ground.bounds();
        let reach = Vec3::new(hi[0] - lo[0], hi[1] - lo[1], 0.0).length() + 2.0 * NEAREST_AIM;
        let (p0, p1) = (origin + s * SIGHT_FROM, origin + s * reach.min(SIGHT_TO));
        let (strike, _, _) = self.nearest_over(ground, owner, p0, p1, 0.0, SIGHT_SKIPS_FACE, true)?;
        let mut point = strike.point;
        if (point - origin).length() < NEAREST_AIM {
            point = origin + s * NEAREST_AIM;
        }
        Some(point)
    }

    /// A round's velocity over `dt` seconds, and the move it makes along it, spending its range.
    ///
    /// The velocity is kept in the round's own frame (control `+0x1c8`), so what the steering
    /// turns, it turns ([`steer`]). Every round's state carries `0x40000`, which passes over the
    /// clamp to the top speed both where the step turns the velocity into the world
    /// (`Control.dll:0x1001461e`) and at the integrator's end (`0x100158c4`): nothing holds a round
    /// to its top. A round that thrusts is pulled on each axis toward its command × its top at its
    /// acceleration, and stops there (`0x100153fa`-`0x10015626`); one in free flight is not pulled
    /// at all (`0x100153f4`). A mode-0 round's x and z then bleed (`0x1000ceec`).
    pub fn fly(k: &RoundKind, r: &mut Round, dt: f32) {
        if k.mode == MODE_FALLING {
            // A lobbed round falls, and turns along its flight.
            r.velocity.z -= GRAVITY * dt;
            r.forward = r.velocity.normalize_or(r.forward);
        } else {
            let side = r.forward.cross(Vec3::Z).normalize_or(Vec3::X);
            let up = side.cross(r.forward).normalize_or(Vec3::Z);
            let bleed = SIDEWAYS_BLEED * dt * 1000.0;
            let toward_zero = |v: f32| if v.abs() <= bleed { 0.0 } else { v - bleed.copysign(v) };
            let (mut along, mut x, mut z) =
                (r.velocity.dot(r.forward), r.velocity.dot(side), r.velocity.dot(up));
            if k.thrusts() {
                let toward = |v: f32, target: f32, step: f32| {
                    if (target - v).abs() <= step { target } else { v + step.copysign(target - v) }
                };
                let [ax, ay, az] = k.acceleration.map(|a| a * dt);
                let [sx, sz] = k.side_speed;
                along = toward(along, k.command[1] * k.top_speed, ay);
                x = toward(x, k.command[0] * sx, ax);
                z = toward(z, k.command[2] * sz, az);
            }
            r.velocity = r.forward * along + side * toward_zero(x) + up * toward_zero(z);
        }
        r.previous = r.position;
        let moved = r.velocity * dt;
        let length = moved.length();
        if length >= r.remaining {
            // Clamped at the range end (`0x1000cfd0`).
            r.position += moved * (r.remaining / length.max(f32::MIN_POSITIVE));
            r.remaining = 0.0;
            r.expired = true;
        } else {
            r.position += moved;
            r.remaining -= length;
        }
    }

    /// One frame of `dt` seconds.
    pub fn tick(&mut self, dt: f32, ground: &Ground) -> Vec<Event> {
        let mut events = Vec::new();
        // The power tick's shields: each device's condition from its node, then the charge.
        for target in self.targets.iter_mut().chain(self.hero.as_mut()) {
            if !target.alive {
                continue;
            }
            let (Some(sn), Some(dn)) = (
                target.shield.as_ref().map(|s| s.shield_node),
                target.shield.as_ref().map(|s| s.deflector_node),
            ) else {
                continue;
            };
            let (sc, dc) = (sn.map_or(1.0, |n| target.condition(n)), dn.map_or(1.0, |n| target.condition(n)));
            if let Some(shield) = target.shield.as_mut() {
                shield.shield_condition = sc;
                shield.deflector_condition = dc;
                shield.tick(dt);
            }
        }
        // The walk from node 0 of every round whose node 0 went off at the last step: its other
        // nodes go off, each its own blast about its own sphere (`0x10013136`, `0x10011130`).
        // One a blast knocked off stays flying and never takes its stage (`0x10011306`), and the
        // walk passes it over; a node a blast left standing goes for the life it has left.
        for (r, played) in std::mem::take(&mut self.walks) {
            let k = self.kinds[r.kind].clone();
            for (n, node) in k.nodes.iter().enumerate() {
                if r.knocked & (1 << n) != 0 {
                    continue;
                }
                let point = r.position + round_frame(&r) * node.centre;
                if !played {
                    events.push(Event::NodeWent { round: r, node: n + 1, point });
                }
                if let Some(e) = &node.blast {
                    let lost =
                        if r.ratio > 0.0 { r.taken.get(n).copied().unwrap_or(0.0) / r.ratio } else { 0.0 };
                    let own = RoundKind { hit_points: node.hit_points - lost, ..k.clone() };
                    self.explode(e, &own, &r, point, Struck::Nothing, &mut events);
                }
            }
        }
        // A blown round's tick goes on (`0x1000cbb0`): its queue walk makes its node 0's hit
        // (`0x1000cf70`), and nothing stops its body.
        for r in &mut self.rounds {
            if let Some(left) = r.dying.as_mut() {
                *left -= dt;
            }
        }
        let owed: Vec<(Round, Vec3)> = self.rounds.iter().filter_map(|r| Some((*r, r.owes?))).collect();
        for (r, point) in owed {
            let k = self.kinds[r.kind].clone();
            if let Some(e) = &k.hit {
                self.explode(e, &k, &r, point, Struck::Nothing, &mut events);
            }
        }
        for r in &mut self.rounds {
            r.owes = None;
        }
        // Message 1: every round moves and spends its range (`0x1000cbb0`), a guided one
        // turning toward its target first (`0x1000ccc5`).
        let (targets, hero) = (&self.targets, self.hero.as_ref());
        let target_at = |t: usize| if t == targets.len() { hero } else { targets.get(t) };
        let (uptime, from_ms) = (self.uptime, self.clock_ms);
        self.clock_ms += f64::from(dt) * 1000.0;
        for r in &mut self.rounds {
            let k = &self.kinds[r.kind];
            let dt = if uptime.is_fresh() { dt } else { r.flown(k, uptime, from_ms, self.clock_ms) as f32 };
            if let Some(seeker) = k.seeker
                && let Some(target) = r.target.and_then(target_at).filter(|t| t.alive)
            {
                let point = match r.part {
                    Some(part) => target.seeker_point(part),
                    None => Some(target.aim),
                };
                if let Some(point) = point {
                    // The turn comes down with the speed along its axis over its top
                    // (`Control.dll:0x1000ce6c`-`0x1000ce98`).
                    let along = r.velocity.dot(r.forward);
                    let share = if k.top_speed > 0.0 { (along / k.top_speed).abs() } else { 1.0 };
                    steer(r, seeker, k.turn_rate.map(|t| t * share), point, dt);
                }
            }
            Self::fly(k, r, dt);
        }

        // The collision pass, and the range groups before the contacts are delivered.
        let (lo, hi) = ground.bounds();
        let (zlo, zhi) = ground.land.bounds();
        let box_lo = Vec3::new(lo[0], lo[1], zlo[2]);
        let box_hi = Vec3::new(hi[0], hi[1], zhi[2] * 2.0);
        let rounds = std::mem::take(&mut self.rounds);
        let mut flying = Vec::with_capacity(rounds.len());
        for r in rounds {
            let k = self.kinds[r.kind].clone();
            // A round a blast destroyed in the air left its collision manager as it died (message
            // `0x15` with 7, `0x10011098`-`0x100110ee`, `0x1001f567` -> `0x1001fea0`): no contact,
            // no bubble and no map edge. It is deleted when its `+92` is up (`0x1000d080`), or its
            // range ends first and block entry 4 runs, its action 27 finding node 0 out of life
            // and so playing and dealing nothing.
            if r.blown {
                if r.expired {
                    events.push(Event::Ended { round: r, end: RoundEnd::Range });
                } else if r.dying.is_some_and(|left| left <= 0.0) {
                    events.push(Event::Deleted { round: r });
                } else {
                    flying.push(r);
                }
                continue;
            }
            if r.expired {
                events.push(Event::Exploded {
                    kind: r.kind,
                    point: r.position,
                    forward: r.forward,
                    at_range: true,
                });
                if let Some(e) = &k.range_end {
                    self.explode(e, &k, &r, r.position, Struck::Nothing, &mut events);
                }
                if k.range_end.is_some() && !k.nodes.is_empty() {
                    self.walks.push((r, false));
                }
                events.push(Event::Ended { round: r, end: RoundEnd::Range });
                continue;
            }
            let hit = self.first_hit(ground, r.owner, r.previous, r.position, k.radius);
            let edge = map_edge(box_lo, box_hi, r.previous, r.position);
            // The bubbles it meets nearer than its face or the edge (`0x1000d0c0`): each sector
            // with strength flashes; a round with more life than the strength passes, emptying
            // the sector, and otherwise it stops on the bubble.
            let nearest = hit.as_ref().map_or(f32::MAX, |h| h.0.d2).min(edge.map_or(f32::MAX, |e| e.1));
            let mut r = r;
            let mut stopped = None;
            for (t, point, _) in self.bubble_contacts(&r, k.radius, nearest) {
                let Some(target) = self.target_mut(t) else { continue };
                let (centre, rotation) = (target.bubble_sphere().0, target.rotation());
                let Some(shield) = target.shield.as_mut() else { continue };
                let s = Shield::sector_of(centre, rotation, point);
                let strength = shield.strength(s);
                if strength > 0.0 {
                    events.push(Event::ShieldHit { target: t, point });
                }
                if r.life > strength {
                    shield.empty(s);
                    r.life -= strength;
                    events.push(Event::Hurt { target: t, owner: r.owner });
                } else {
                    stopped = Some((t, s, point));
                    break;
                }
            }
            if let Some((t, s, point)) = stopped {
                let mut struck = r;
                struck.position = point;
                events.push(Event::Struck { round: struck, target: Some(t), part: 0, node: None, point });
                events.push(Event::Exploded { kind: r.kind, point, forward: r.forward, at_range: false });
                if let Some(e) = &k.hit {
                    self.explode(e, &k, &r, point, Struck::Bubble(t, s), &mut events);
                }
                if !k.nodes.is_empty() {
                    self.walks.push((struck, false));
                }
                events.push(Event::Ended { round: struck, end: RoundEnd::Hit });
                continue;
            }
            match (hit, edge) {
                (Some((strike, target, part)), e) if e.is_none_or(|(_, d2)| strike.d2 <= d2) => {
                    let mut struck = r;
                    struck.position = strike.point;
                    events.push(Event::Struck {
                        round: struck,
                        target,
                        part,
                        node: strike.node,
                        point: strike.point,
                    });
                    events.push(Event::Exploded {
                        kind: r.kind,
                        point: strike.point,
                        forward: r.forward,
                        at_range: false,
                    });
                    if let Some(e) = &k.hit {
                        let direct = target
                            .zip(strike.node)
                            .map_or(Struck::Nothing, |(t, n)| Struck::Node(t, part, n, strike.normal));
                        self.explode(e, &k, &r, strike.point, direct, &mut events);
                    }
                    if !k.nodes.is_empty() {
                        self.walks.push((struck, false));
                    }
                    events.push(Event::Ended { round: struck, end: RoundEnd::Hit });
                }
                (_, Some((point, _))) => {
                    let mut gone = r;
                    gone.position = point;
                    events.push(Event::Gone { round: gone });
                    events.push(Event::Ended { round: gone, end: RoundEnd::Edge });
                }
                _ => flying.push(r),
            }
        }
        self.rounds = flying;
        for (point, radius, damage, from) in std::mem::take(&mut self.bursts) {
            events.extend(self.blast_rounds(point, radius, damage, Some(from)));
        }
        events
    }

    /// A blast on the rounds in the air (`0x10012e82`, `Terrain.dll:0x1001cc70`): a round is the
    /// landscape's child from its making (`World3D.dll:0x10007d56`, the parent the gun names,
    /// `Control.dll:0x1002a37f`), filed in the landscape's object grid as it moves
    /// (`Terrain.dll:0x1001f57d`), and the blast's mask `0x61c` carries its class 9, so the
    /// gather takes every round whose sphere meets the blast's. Each of its nodes then takes the
    /// falloff by its own sphere ([`RoundKind::node_sphere`], [`RoundNode::radius`]), in order,
    /// passing over one destroyed or whose parent is (`0x10010052`-`0x1001008d`). The round that
    /// was the blast is passed over.
    ///
    /// Node 0 whose life that ends dies where it is, in the blast's own queue walk: the life
    /// system's slot 8 runs the walk from node 0 once a life has changed (`0x1000edba`-
    /// `0x1000edce`), so node 0's stage rises and its `.exp` plays there and then, its hit queued
    /// on the round for its own next tick (`0x1000cf70`), and every other node it has goes off
    /// with it in the same walk. Its death sets its death time and takes it out of its collision
    /// manager (`0x100110b1`-`0x100110ee`); no block entry runs.
    ///
    /// Another node whose life it ends is **knocked off** (`0x1000ed91`): a round's node has a
    /// parent and the round is no building, and its push, the blast's damage × 0.08 over a mass
    /// of at most 0.81 kg held to 1 (*measured*: density 1.0 on all 24 of the four rounds' nodes,
    /// level-0 volumes summing to 0.81 at most), is never under the 1e-5 that keeps one on. But a
    /// round's tick runs no flight update (`0x1000cbb0`; `0x10013180`'s one caller is the
    /// controller tick, `0x1000c833`), so the flight never ends: the node stays flying, its stage
    /// skipped (`0x10011306`), and every node under it is carried (`0x100111bd`) and skipped too.
    /// None of them goes off, now or when node 0 does: the walk leaves a flying node's mark
    /// (`0x100111ae`).
    ///
    /// A knocked-off node of a round is never hidden, so it is drawn riding on with the round
    /// after node 0 has gone off, which the world's [`Round::knocked`] gives its draw (the mesh
    /// draw skips a node on its own flag 1 alone, `AniMesh.dll:0x10014e57`).
    fn blast_rounds(&mut self, point: Vec3, radius: f32, damage: f32, from: Option<u64>) -> Vec<Event> {
        let mut events = Vec::new();
        for i in 0..self.rounds.len() {
            let r = self.rounds[i];
            if Some(r.id) == from || r.blown || r.life <= 0.0 {
                continue;
            }
            let Some(k) = self.kinds.get(r.kind) else { continue };
            let frame = round_frame(&r);
            let (centre, size) = k.node_sphere;
            let at = r.position + frame * centre;
            let mut r = r;
            r.life -= blast(damage, radius, size, at.distance(point));
            for (n, node) in k.nodes.iter().enumerate().take(ROUND_OTHER_NODES) {
                let destroyed = |r: &Round, m: usize| match m {
                    0 => r.life <= 0.0,
                    m => k.nodes.get(m - 1).is_some_and(|x| r.taken[m - 1] >= x.hit_points * r.ratio),
                };
                if destroyed(&r, n + 1) || destroyed(&r, node.parent) {
                    continue;
                }
                let taken =
                    blast(damage, radius, node.radius, (r.position + frame * node.centre).distance(point));
                if taken <= 0.0 {
                    continue;
                }
                r.taken[n] += taken;
                if destroyed(&r, n + 1) {
                    // It and everything under it.
                    r.knocked |= 1 << n;
                    for (c, _) in k.nodes.iter().enumerate().take(ROUND_OTHER_NODES) {
                        let mut up = k.nodes[c].parent;
                        while up != 0 && up <= k.nodes.len() {
                            if up == n + 1 {
                                r.knocked |= 1 << c;
                                break;
                            }
                            up = k.nodes[up - 1].parent;
                        }
                    }
                }
            }
            let lasts = k.lasts_ms / 1000.0;
            let many = !k.nodes.is_empty();
            self.rounds[i] = r;
            if r.life > 0.0 {
                continue;
            }
            let r = &mut self.rounds[i];
            r.blown = true;
            r.owes = Some(at);
            r.dying = Some(lasts);
            events.push(Event::Blown { round: *r, point: at });
            if many {
                let r = *r;
                for (n, node) in self.kinds[r.kind].nodes.iter().enumerate() {
                    if r.knocked & (1 << n) == 0 {
                        let point = r.position + round_frame(&r) * node.centre;
                        events.push(Event::NodeWent { round: r, node: n + 1, point });
                    }
                }
                self.walks.push((r, true));
            }
        }
        events
    }

    /// Node `node` of part `part` of target `t` going off as a blast, its stage having risen
    /// (`Control.dll:0x10011220`, the hit made at `0x100113e0`–`0x100117c0`): `damage` in
    /// `radius` about `point`, the node's own sphere's centre. The queue walk takes the object's
    /// own nodes through the falloff alone -- no shield, no invulnerability, no firer test --
    /// passing over the node that went off, a destroyed node and one whose parent is destroyed
    /// (`0x10012f3b`–`0x10012f59`, `0x10010052`–`0x1001008d`); then everything else in reach as
    /// any blast, the object passed over by its id and named the firer
    /// (`0x10012f63`–`0x10012f85`, `0x10011766`), and the rounds in the air.
    pub fn node_blast(
        &mut self,
        t: usize,
        part: usize,
        node: usize,
        point: Vec3,
        radius: f32,
        damage: f32,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        if damage <= 0.0 {
            return events;
        }
        self.falloff(t, point, radius, damage, Some((part, node)), &mut events);
        let owner = (t != self.hero_index()).then_some(t);
        self.blast_area(point, radius, damage, t, owner, Some(t), Struck::Nothing, &mut events);
        events.extend(self.blast_rounds(point, radius, damage, None));
        events
    }

    /// The falloff on every node of target `t` but `skip` (`0x10010030`): a node takes the blast
    /// by its own sphere, and nothing where it is destroyed or its parent is.
    fn falloff(
        &mut self,
        t: usize,
        point: Vec3,
        radius: f32,
        damage: f32,
        skip: Option<(usize, usize)>,
        events: &mut Vec<Event>,
    ) {
        let parts = self.target(t).map_or(0, |x| x.parts.len());
        for p in 0..parts {
            let Some(part) = self.target(t).and_then(|x| x.parts.get(p)) else { continue };
            let spheres: Vec<(usize, f32)> = part
                .mesh
                .nodes
                .iter()
                .enumerate()
                .filter(|&(n, _)| Some((p, n)) != skip)
                .filter(|&(n, _)| {
                    part.life.as_ref().is_none_or(|l| {
                        let gone = |i: usize| l.nodes.get(i).is_some_and(|x| x.destroyed);
                        !gone(n) && !l.parents.get(n).copied().flatten().is_some_and(gone)
                    })
                })
                .filter_map(|(n, _)| {
                    let slot = part.mesh.slots.get(usize::from(part.slot(n)?))?;
                    let [cx, cy, cz, r] = slot.sphere;
                    let local = Vec3::new(cx, cy, cz) * part.scale;
                    let centre = vec(part.nodes.get(n)?.apply(arr(local)));
                    let r = r * part.scale;
                    Some((n, blast(damage, radius, r, (centre - point).length())))
                })
                .filter(|&(_, d)| d > 0.0)
                .collect();
            for (n, d) in spheres {
                self.damage(t, p, n, d, events);
            }
        }
        // Then every destroyed node is offered to the knock-off with the hit, the blast's whole
        // damage about its centre (`0x1000ed83`-`0x1000edba`; the queue walk's own,
        // `0x10012fce`).
        let blow = Blow { at: point.to_array(), along: None, damage };
        if let Some(target) = self.target_mut(t) {
            for life in target.parts.iter_mut().filter_map(|p| p.life.as_mut()) {
                life.offer_destroyed(blow);
            }
        }
    }

    /// A blast on every target in reach but `skip`, the object that went off (`0x1000ebc0` on
    /// each object the gather takes): it is told who fired, its shield stops what it can, and
    /// what is left reaches its nodes unless it is the firer.
    #[allow(clippy::too_many_arguments)]
    fn blast_area(
        &mut self,
        point: Vec3,
        radius: f32,
        damage: f32,
        firer: usize,
        owner: Option<usize>,
        skip: Option<usize>,
        struck: Struck,
        events: &mut Vec<Event>,
    ) {
        for t in 0..=self.targets.len() {
            if Some(t) == skip {
                continue;
            }
            let Some(target) = self.target(t) else { continue };
            if !target.alive || (target.centre - point).length() >= target.radius + radius {
                continue;
            }
            events.push(Event::Hurt { target: t, owner });
            let carried = match struck {
                Struck::Bubble(b, s) if b == t => Some(s),
                _ => None,
            };
            let damage = self.shield_step(t, point, radius, carried, damage, events);
            if damage <= 0.0 || t == firer || self.invulnerable.contains(&t) {
                continue;
            }
            self.falloff(t, point, radius, damage, None, events);
        }
    }

    /// The bubbles a round meets over its move, nearer than `within` (squared): each live
    /// target's but its owner's, nearest first. A building's own pass drops a contact whose point
    /// lies below its [`Target::bubble_floor`]: the drop compares that height with the point's z
    /// and clears the contact's flag 4 when the height is the greater (`Control.dll:0x1001d846`-
    /// `0x1001d85b`), so the half of the sphere under the building's ground meets nothing.
    fn bubble_contacts(&self, r: &Round, radius: f32, within: f32) -> Vec<(usize, Vec3, f32)> {
        let skip = r.owner.unwrap_or(self.hero_index());
        let mut contacts: Vec<(usize, Vec3, f32)> = self
            .every()
            .filter(|&(t, target)| t != skip && target.bubble().is_some())
            .filter_map(|(t, target)| {
                let (centre, bubble) = target.bubble_sphere();
                let (point, d2) = crate::shield::contact(r.previous, r.position, radius, centre, bubble)?;
                let dropped = target.bubble_floor.is_some_and(|floor| floor > point.z);
                (d2 < within && !dropped).then_some((t, point, d2))
            })
            .collect();
        contacts.sort_by(|a, b| a.2.total_cmp(&b.2));
        contacts
    }

    /// A hit's shield step on target `t` (`0x1000ff00`): a hit carrying a sector takes it, and
    /// any other is given one where its sphere of `radius` about `point` crosses the bubble
    /// from outside; a sector with strength flashes, and stops what it can. Returns the damage
    /// left.
    fn shield_step(
        &mut self,
        t: usize,
        point: Vec3,
        radius: f32,
        carried: Option<usize>,
        damage: f32,
        events: &mut Vec<Event>,
    ) -> f32 {
        let Some(target) = self.target_mut(t) else { return damage };
        if target.bubble().is_none() {
            return damage;
        }
        let ((centre, r), rotation) = (target.bubble_sphere(), target.rotation());
        let d = (point - centre).length();
        let Some(s) =
            carried.or_else(|| (r < d && d < r + radius).then(|| Shield::sector_of(centre, rotation, point)))
        else {
            return damage;
        };
        let Some(shield) = target.shield.as_mut() else { return damage };
        if carried.is_none() && shield.strength(s) > 0.0 {
            events.push(Event::ShieldHit { target: t, point });
        }
        damage - shield.absorb(s, damage)
    }

    /// A round's `.exp` going off (`0x1000ebc0`): kind 2 on the node struck, kind 3 a
    /// blast over every node in reach, each for `ratio × (hit points + damage)`, and kind 4
    /// on shields alone. A shield first stops what it can: all that is left of a round
    /// stopped by a bubble is spent, and what is left of a blast goes on to the nodes.
    ///
    /// The hit carries the id of the object that fired the round, the whole robot or building
    /// its gun is on (`+0x18`, property `0x7f`, `0x10011766`). **Its nodes take nothing of
    /// it**: the object whose id that is leaves after the shield step and before its first
    /// node (`0x1000ed4e`, and `0x1000ee0c` for the node a direct hit names), so a blast spares
    /// the unit that fired it, every node of it, while its shield pays for it as anyone's does
    /// and it is told of the hit like the rest. No clan is asked: a blast hurts the firer's own
    /// side. And a hit whose firer answers no id any more is worth 0 (`0x10011783`), which the
    /// queue passes over whole (`0x10012f0b`): nothing is hurt and nobody is told.
    fn explode(
        &mut self,
        e: &Explosion,
        kind: &RoundKind,
        round: &Round,
        point: Vec3,
        struck: Struck,
        events: &mut Vec<Event>,
    ) {
        if round.owner.is_some_and(|o| self.gone.contains(&o)) {
            return;
        }
        let firer = round.owner.unwrap_or(self.hero_index());
        let damage = round_hit(round.ratio, kind.hit_points, e.damage);
        let carried = |t: usize| match struck {
            Struck::Bubble(b, s) if b == t => Some(s),
            _ => None,
        };
        let hurt = |t: usize| Event::Hurt { target: t, owner: round.owner };
        match e.kind {
            HIT_DIRECT => match struck {
                Struck::Node(t, p, n, normal) => {
                    events.push(hurt(t));
                    if t != firer && !self.invulnerable.contains(&t) {
                        // The hit's own axis is what its `.exp`'s placement picks off the round's
                        // node (`0x100115e3`): its second axis, the round's flight, for placement
                        // 0, and the struck face's vector for 7, which the engine takes for the
                        // face's normal. *Measured*: 25 and 29 of the 54 kind-2 `.exp`, and no
                        // other placement.
                        let along = if e.placement == 7 { normal } else { round.forward };
                        let blow = Blow { at: point.to_array(), along: Some(along.to_array()), damage };
                        self.damage(t, p, n, damage, events);
                        if let Some(life) = self.target_mut(t).and_then(|x| x.parts.get_mut(p)?.life.as_mut())
                        {
                            life.offer(n, blow);
                        }
                    }
                }
                Struck::Bubble(t, s) => {
                    events.push(hurt(t));
                    self.shield_step(t, point, e.radius, Some(s), damage, events);
                }
                Struck::Nothing => {}
            },
            HIT_SHIELDS => {
                for t in 0..=self.targets.len() {
                    let Some(target) = self.target(t) else { continue };
                    if !target.alive || (target.centre - point).length() >= target.radius + e.radius {
                        continue;
                    }
                    events.push(hurt(t));
                    self.shield_step(t, point, e.radius, carried(t), damage, events);
                }
            }
            HIT_AREA => {
                self.blast_area(point, e.radius, damage, firer, round.owner, None, struck, events);
                // The rounds still in the air take it once the step's pass is over.
                self.bursts.push((point, e.radius, damage, round.id));
            }
            _ => {}
        }
    }

    /// What a unit's ground deals it in a life update (docs/24, "Water and lava beds kill"):
    /// `loss` shared over the nodes of every part that takes damage, as a hit's events.
    pub fn ground_loss(&mut self, t: usize, loss: f32) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(target) = self.target_mut(t).filter(|t| t.alive) else { return events };
        let (parts, mut lives): (Vec<usize>, Vec<&mut Life>) = target
            .parts
            .iter_mut()
            .enumerate()
            .filter_map(|(p, part)| Some((p, part.life.as_mut()?)))
            .unzip();
        let before: Vec<f32> = lives.iter().map(|l| l.total()).collect();
        let gone = share_loss(&mut lives, loss);
        for (i, destroyed) in gone.into_iter().enumerate() {
            let damage = before[i] - lives[i].total();
            if damage > 0.0 {
                let destroyed = !destroyed.is_empty();
                events.push(Event::Damaged { target: t, part: parts[i], node: 0, damage, destroyed });
            }
        }
        if target.dead() {
            target.alive = false;
            events.push(Event::Killed { target: t });
        }
        events
    }

    /// `ILifeSystem` slot 7, the kill (`Control.dll:0x1000eb70`): node 0 loses the object's
    /// whole maximum, every node's summed, through `0x10010f30` past the armour, so the object
    /// dies and the stages that rise play their explosions at the next takt. The slot does
    /// nothing to an object whose invulnerability byte (`+0x5ac`) is set; the caller asks that.
    pub fn life_kill(&mut self, t: usize) -> Vec<Event> {
        let mut events = Vec::new();
        let Some(target) = self.target_mut(t).filter(|t| t.alive) else { return events };
        let whole: f32 = target.parts.iter().filter_map(|p| p.life.as_ref()).map(Life::full).sum();
        let Some(life) = target.parts.first_mut().and_then(|p| p.life.as_mut()) else { return events };
        let was_dead = life.dead;
        let destroyed = life.lose(0, whole);
        let now_dead = life.dead;
        events.push(Event::Damaged { target: t, part: 0, node: 0, damage: whole, destroyed });
        if now_dead && !was_dead {
            kill(target);
            events.push(Event::Killed { target: t });
        }
        events
    }

    /// Every target's lives after the tick's hits, at `now_ms` ([`Life::takt`]): the stages
    /// that rose, the nodes hidden and the parts knocked off, as events.
    pub fn takt_lives(&mut self, now_ms: f64) -> Vec<Event> {
        let mut events = Vec::new();
        for (t, target) in self.targets.iter_mut().chain(self.hero.as_mut()).enumerate() {
            // A death by any other way than a round, the ground's loss say.
            if target.alive && target.dead() {
                kill(target);
                events.push(Event::Killed { target: t });
            }
            // Parts load after their hosts, so a socket's walk has run before its part's.
            let mut rose: Vec<Vec<usize>> = vec![Vec::new(); target.parts.len()];
            for p in 0..target.parts.len() {
                follow_socket(target, p, &rose);
                let Some(life) = target.parts[p].life.as_mut() else { continue };
                for change in life.takt(now_ms) {
                    events.push(match change {
                        Change::Staged(node) => {
                            rose[p].push(node);
                            Event::Staged { target: t, part: p, node }
                        }
                        Change::Hidden(node) => Event::Hidden { target: t, part: p, node },
                        Change::KnockedOff(node) => Event::KnockedOff { target: t, part: p, node },
                        Change::Restored(node) => Event::Restored { target: t, part: p, node },
                    });
                }
            }
        }
        events
    }

    fn damage(&mut self, t: usize, p: usize, n: usize, damage: f32, events: &mut Vec<Event>) {
        let Some(target) = self.target_mut(t) else { return };
        let Some(life) = target.parts.get_mut(p).and_then(|part| part.life.as_mut()) else { return };
        let was_dead = life.dead;
        let destroyed = life.hit(n, damage);
        let now_dead = life.dead;
        events.push(Event::Damaged { target: t, part: p, node: n, damage, destroyed });
        if now_dead && !was_dead && p == 0 {
            kill(target);
            events.push(Event::Killed { target: t });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::damage::Life;
    use crate::ground::tests::floor;
    use parkan_formats::mesh::{NO_SLOT, Node, Slot};
    use parkan_formats::ndp::NodeDamage;
    use parkan_formats::objects::ResourceRef;
    use parkan_formats::pose::IDENTITY;

    fn explosion(kind: i32, damage: f32, radius: f32) -> Explosion {
        Explosion { kind, damage, radius, values: [1.0; 2], placement: 7, slots: Vec::new() }
    }

    /// A post: one node, a square facing -y at y = 0 from x -1 to 1, z 0 to 2.
    fn post(at: Vec3, hit_points: f32) -> Target {
        let mesh = Mesh {
            name: "post".into(),
            positions: vec![[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 2.0], [-1.0, 0.0, 2.0]],
            normals: Vec::new(),
            uv: Vec::new(),
            lightmap_uv: Vec::new(),
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            nodes: vec![Node {
                name: "post".into(),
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
                batch_count: 0,
                aabb_min: [-1.0, 0.0, 0.0],
                aabb_max: [1.0, 0.0, 2.0],
                sphere: [0.0, 0.0, 1.0, 1.5],
                area: 0.0,
                volume: 0.0,
            }],
            batches: Vec::new(),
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
        let table = vec![NodeDamage {
            flags: 0,
            durability: hit_points,
            density: 0.0,
            explosion: ResourceRef::default(),
        }];
        let life = Life::new(&table, vec![None], vec![false], 1.0, 1.0);
        let pose = Pose { translation: [f64::from(at.x), f64::from(at.y), f64::from(at.z)], ..IDENTITY };
        Target {
            parts: vec![Part {
                mesh: Rc::new(mesh),
                nodes: vec![pose],
                scale: 1.0,
                life: Some(life),
                portals: Rc::default(),
                host: None,
            }],
            centre: at + Vec3::Z,
            radius: 1.5,
            alive: true,
            position: at,
            velocity: Vec3::ZERO,
            aim: at,
            aim_radius: 1.5,
            shield: None,
            agent_sphere: (at + Vec3::Z, 1.5),
            construction: None,
            bubble_floor: None,
            level_ratio: 1.0,
            devices: Vec::new(),
            gear: Vec::new(),
            life_update: crate::critical::LifeUpdate::default(),
        }
    }

    fn laser() -> RoundKind {
        RoundKind {
            name: "bl_h_01".into(),
            top_speed: 10_000.0,
            range: 1000.0,
            radius: 0.12,
            hit_points: 249.0,
            hit: Some(explosion(HIT_DIRECT, 1.0, 1.0)),
            range_end: Some(explosion(HIT_DIRECT, 1.0, 1.0)),
            ..RoundKind::default()
        }
    }

    /// A post behind a small warbot's shield: 350 a sector at 0.7.
    fn shielded_post() -> Target {
        let mut post = post(Vec3::new(20.0, 30.0, 0.0), 500.0);
        post.shield = Some(Shield::new(350.0, 0.0, 0.03, [0.7; crate::shield::SECTORS]));
        post
    }

    fn damage_of(events: &[Event]) -> Vec<f32> {
        events
            .iter()
            .filter_map(|e| if let Event::Damaged { damage, .. } = e { Some(*damage) } else { None })
            .collect()
    }

    /// A unit of three parts: a body whose node 1 is a turret's socket, the turret, whose node
    /// 1 carries a gun, and the gun.
    fn turret_unit() -> Target {
        let part = |points: &[f32], parents: Vec<Option<usize>>, host: Option<(usize, usize)>| {
            let mut p = post(Vec3::ZERO, 1.0).parts.remove(0);
            let table: Vec<NodeDamage> = points
                .iter()
                .map(|&d| NodeDamage {
                    flags: 0,
                    durability: d,
                    density: 0.0,
                    explosion: ResourceRef::default(),
                })
                .collect();
            let vital = vec![false; parents.len()];
            p.life = Some(Life::new(&table, parents, vital, 1.0, 1.0));
            p.host = host;
            p
        };
        let mut unit = post(Vec3::ZERO, 1.0);
        unit.parts = vec![
            part(&[500.0, 1.0], vec![None, Some(0)], None),
            part(&[1.0, 270.0, 1.0], vec![None, Some(0), Some(1)], Some((0, 1))),
            part(&[150.0, 150.0], vec![None, Some(0)], Some((1, 2))),
        ];
        unit
    }

    #[test]
    fn a_turret_shot_off_its_body_takes_its_gun_and_a_gun_its_nodes() {
        let mut c = Combat::default();
        c.targets.push(turret_unit());
        let life = |c: &Combat, p: usize| c.targets[0].parts[p].life.clone().unwrap();
        // The turret's main node destroyed: its socket for the gun goes with it in the turret's
        // walk, and the gun's nodes in the gun's, in the same takt.
        c.targets[0].parts[1].life.as_mut().unwrap().hit(1, 270.0);
        c.takt_lives(0.0);
        assert!(life(&c, 1).nodes[2].destroyed);
        assert!(life(&c, 2).nodes.iter().all(|n| n.destroyed && n.hidden()), "{:?}", life(&c, 2).nodes);
        assert!(!life(&c, 0).nodes[1].destroyed && c.targets[0].alive, "the body stands");

        // The body's socket destroyed: the turret goes, and its gun through it.
        let mut c = Combat::default();
        c.targets.push(turret_unit());
        c.targets[0].parts[0].life.as_mut().unwrap().hit(1, 1.0);
        c.takt_lives(0.0);
        assert!(life(&c, 1).nodes.iter().all(|n| n.destroyed));
        assert!(life(&c, 2).nodes.iter().all(|n| n.destroyed));

        // A gun shot off leaves the turret whole.
        let mut c = Combat::default();
        c.targets.push(turret_unit());
        c.targets[0].parts[2].life.as_mut().unwrap().hit(1, 150.0);
        c.takt_lives(0.0);
        assert!(life(&c, 1).nodes.iter().all(|n| !n.destroyed));
    }

    /// A building shaped as a generator: node 0 of one hit point, which nothing aimed reaches,
    /// under parts of hundreds of thousands (docs/26, "Hit points").
    fn generator() -> Target {
        let mut g = turret_unit();
        let table: Vec<NodeDamage> = [1.0, 500_000.0, 400_000.0, 300_000.0]
            .iter()
            .map(|&d| NodeDamage { flags: 0, durability: d, density: 0.0, explosion: ResourceRef::default() })
            .collect();
        let mut life = Life::new(&table, vec![None, Some(0), Some(0), Some(0)], vec![false; 4], 1.0, 1.0);
        life.building = true;
        g.parts.truncate(1);
        g.parts[0].life = Some(life);
        g
    }

    /// Life updates every frame of `dt` ms until `until` ms, from `from`; the events they made.
    fn updates(c: &mut Combat, from: f64, until: f64, dt: f64) -> Vec<(f64, Event)> {
        let mut out = Vec::new();
        let mut now = from;
        while now <= until {
            out.extend(c.life_updates(now, false, &|_| 0.0, &|_| false).into_iter().map(|e| (now, e)));
            c.takt_lives(now);
            now += dt;
        }
        out
    }

    /// Under a fifth of its total a building goes critical, and from then on burns a tenth of the
    /// life it went critical at a second from its last node down, at its life updates' pace of
    /// 218.75 to 281.25 ms; node 0 goes last, and the building is marked, a shell, about ten
    /// seconds on (`Control.dll:0x10012bdc`–`0x10012c37`, `0x10010d87`–`0x10010e07`).
    #[test]
    fn a_generator_brought_under_a_fifth_of_its_life_burns_out_in_ten_seconds_node_0_last() {
        let mut c = Combat::default();
        c.targets.push(generator());
        // The clocks start, and nothing changes while the life stands.
        assert!(updates(&mut c, 0.0, 2000.0, 10.0).is_empty());
        // Its parts shot down to 0.19 of its 1,200,001: under the mark of 240,000.2.
        let life = c.targets[0].parts[0].life.as_mut().unwrap();
        life.lose(1, 500_000.0);
        life.lose(2, 400_000.0);
        life.lose(3, 72_000.0);
        let (left, full) = c.targets[0].life_totals();
        assert!((left / full - 0.19).abs() < 1e-3);
        let events = updates(&mut c, 2010.0, 20_000.0, 10.0);
        let at = |f: &dyn Fn(&Event) -> bool| {
            events.iter().filter(|(_, e)| f(e)).map(|(t, _)| *t).collect::<Vec<_>>()
        };
        let critical = at(&|e| matches!(e, Event::Critical { on: true, .. }));
        assert_eq!(critical.len(), 1, "entry 6 runs once");
        assert!((2010.0..=2300.0).contains(&critical[0]), "at the first update after the loss: {critical:?}");
        assert!(at(&|e| matches!(e, Event::Critical { on: false, .. })).is_empty(), "it never recovers");
        // Each update after the turn burns, and switches its repair off.
        let burnt = at(&|e| matches!(e, Event::Burnt { .. }));
        let gaps: Vec<f64> = burnt.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(gaps.iter().all(|g| (210.0..=290.0).contains(g)), "{gaps:?}");
        let life = c.targets[0].parts[0].life.clone().unwrap();
        assert!(life.nodes.iter().all(|n| n.destroyed), "{:?}", life.nodes);
        assert!(life.marked && !life.dead && c.targets[0].alive, "a shell, not a dead unit");
        // Node 0 went last, ten seconds on: the turn's own update burns the seconds since the one
        // before it.
        let out = c.targets[0].life_update.critical.unwrap();
        assert!((out.mark - 0.19 * full).abs() < 1.0, "the mark moved to the life it went critical at");
        let last = *burnt.last().unwrap();
        assert!((9_700.0..=10_300.0).contains(&(last - critical[0])), "{}", last - critical[0]);
        // The burn's last update is the one that took node 0: no update runs after it.
        assert!(updates(&mut c, 20_010.0, 25_000.0, 10.0).is_empty());
    }

    /// The burn is held off by nothing but life given back over the mark: an invulnerable object
    /// runs no update (`+0x5b0`, `0x10012a47`), and one whose life rises over the life it went
    /// critical at recovers, entry 7 running (`0x10012b0a`–`0x10012b20`).
    #[test]
    fn an_invulnerable_object_does_not_burn_and_life_given_back_over_the_mark_puts_it_out() {
        let mut c = Combat::default();
        c.targets.push(generator());
        updates(&mut c, 0.0, 500.0, 10.0);
        let life = c.targets[0].parts[0].life.as_mut().unwrap();
        life.lose(1, 500_000.0);
        life.lose(2, 400_000.0);
        life.lose(3, 100_000.0);
        let mut now = 510.0;
        let mut seen = Vec::new();
        while now < 3000.0 {
            seen.extend(c.life_updates(now, false, &|_| 0.0, &|_| true));
            now += 10.0;
        }
        assert!(seen.is_empty(), "invulnerable: {seen:?}");
        let events = updates(&mut c, 3000.0, 4000.0, 10.0);
        assert!(events.iter().any(|(_, e)| matches!(e, Event::Critical { on: true, .. })));
        let mark = c.targets[0].life_update.critical.unwrap().mark;
        // A dock's tenth of the whole a second is more than the burn's tenth of the mark.
        let life = c.targets[0].parts[0].life.as_mut().unwrap();
        life.gain(1, mark);
        let events = updates(&mut c, 4010.0, 4400.0, 10.0);
        assert!(events.iter().any(|(_, e)| matches!(e, Event::Critical { on: false, .. })), "{events:?}");
        assert!(!c.targets[0].life_update.burning());
    }

    #[test]
    fn the_life_systems_kill_takes_node_0_past_the_armour_and_the_unit_with_it() {
        let mut c = Combat::default();
        c.targets.push(turret_unit());
        // Armour that would leave a hit next to nothing.
        c.targets[0].parts[0].life.as_mut().unwrap().armour = Some((1.0e6, 1.0e6));
        let events = c.life_kill(0);
        assert_eq!(damage_of(&events), vec![1073.0], "every node's maximum, summed");
        assert!(events.contains(&Event::Killed { target: 0 }));
        assert!(!c.targets[0].alive);
        let body = c.targets[0].parts[0].life.clone().unwrap();
        assert!(body.dead && body.nodes[0].destroyed);
        assert!(c.targets[0].parts.iter().all(|p| p.life.as_ref().unwrap().nodes[0].destroyed));
        assert!(c.life_kill(0).is_empty(), "a dead unit is not killed again");
    }

    #[test]
    fn a_bubble_stops_a_round_it_outlives_and_flashes_and_a_stronger_round_empties_the_sector_and_goes_on() {
        let g = floor();
        let bullet = RoundKind { name: "bb_t_01".into(), hit_points: 99.0, ..laser() };
        let mut c =
            Combat { kinds: vec![bullet, laser()], targets: vec![shielded_post()], ..Default::default() };
        let muzzle = Vec3::new(20.0, 5.0, 1.0);
        let back = crate::shield::BACK;

        // A bullet of 100 against the back sector's 245: stopped on the bubble, its 100 taken
        // from the sector, nothing from the post.
        c.fire(0, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        let events = c.tick(1.0 / 60.0, &g);
        assert!(damage_of(&events).is_empty(), "{events:?}");
        assert_eq!(events.iter().filter(|e| matches!(e, Event::ShieldHit { target: 0, .. })).count(), 1);
        let ended = events
            .iter()
            .find_map(|e| if let Event::Ended { round, .. } = e { Some(round.position) } else { None });
        assert!((ended.unwrap().y - 28.5).abs() < 1e-3, "on the bubble's surface: {ended:?}");
        let shield = c.targets[0].shield.clone().unwrap();
        assert!((shield.fills[back] * 350.0 - (350.0 - 100.0 / 0.7)).abs() < 0.05, "{:?}", shield.fills);
        assert_eq!(shield.fills[crate::shield::FRONT], 1.0);

        // A laser of 249 life outlives the 145 left: it flashes, empties the sector and strikes.
        c.fire(1, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        let events = c.tick(1.0 / 60.0, &g);
        assert!(events.iter().any(|e| matches!(e, Event::ShieldHit { .. })));
        assert_eq!(damage_of(&events), vec![250.0]);
        assert_eq!(c.targets[0].shield.as_ref().unwrap().fills[back], 0.0);

        // A spent sector still meets a round, but has nothing to flash or to stop.
        c.fire(1, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        let events = c.tick(1.0 / 60.0, &g);
        assert!(!events.iter().any(|e| matches!(e, Event::ShieldHit { .. })));
        assert_eq!(damage_of(&events), vec![250.0]);
    }

    /// `Control.dll:0x1002c500`, `0x1001d6cd`: a unit's bubble is its agent's sphere and a
    /// building's its construction sphere, which the round is swept against in the agent
    /// sphere's place.
    #[test]
    fn a_buildings_bubble_is_its_construction_sphere_and_a_units_its_agents() {
        let g = floor();
        let bullet = RoundKind { name: "bb_t_01".into(), hit_points: 99.0, ..laser() };
        let mut unit = shielded_post();
        // The bounding sphere the pass tests first is another matter, and does not decide it.
        unit.centre = Vec3::new(20.0, 30.0, 40.0);
        unit.radius = 60.0;
        assert_eq!(unit.bubble_sphere(), (Vec3::new(20.0, 30.0, 1.0), 1.5));
        let mut building = shielded_post();
        building.construction = Some((Vec3::new(20.0, 30.0, 0.0), 10.0));
        assert_eq!(building.bubble_sphere(), (Vec3::new(20.0, 30.0, 0.0), 10.0));

        let ended = |target: Target| {
            let mut c = Combat { kinds: vec![bullet.clone()], targets: vec![target], ..Default::default() };
            c.fire(0, None, Vec3::new(20.0, 5.0, 1.0), Vec3::Y, Vec3::ZERO, 1.0, None);
            let events = c.tick(1.0 / 60.0, &g);
            assert_eq!(events.iter().filter(|e| matches!(e, Event::ShieldHit { target: 0, .. })).count(), 1);
            events
                .iter()
                .find_map(|e| if let Event::Ended { round, .. } = e { Some(round.position) } else { None })
                .expect("the round stops on the bubble")
        };
        // The unit's bubble is 1.5 about its agent sphere's centre: met at y 28.5.
        assert!((ended(unit).y - 28.5).abs() < 1e-3);
        // The building's is 10 about its ground plan's middle, a metre under the round's line:
        // met √(10² − 1²) short of it.
        let at = ended(building);
        assert!((at.y - (30.0 - 99.0_f32.sqrt())).abs() < 0.02, "{at}");
    }

    /// `Control.dll:0x1001d846`-`0x1001d85b`: a building's own pass drops a bubble contact whose
    /// point lies under the building's lowest contour corner, the float `IBasement` slot 7 reads
    /// back (`Terrain.dll:0x10056aa0`). A round under it goes through the sphere's lower half to
    /// the building; one over it stops on the bubble.
    #[test]
    fn a_buildings_bubble_takes_no_round_under_its_lowest_contour_corner() {
        let g = floor();
        let bullet = RoundKind { name: "bb_t_01".into(), hit_points: 99.0, ..laser() };
        let mut building = shielded_post();
        building.construction = Some((Vec3::new(20.0, 30.0, 0.0), 10.0));
        building.bubble_floor = Some(0.5);
        let run = |z: f32| {
            let mut c =
                Combat { kinds: vec![bullet.clone()], targets: vec![building.clone()], ..Default::default() };
            c.fire(0, None, Vec3::new(20.0, 5.0, z), Vec3::Y, Vec3::ZERO, 1.0, None);
            c.tick(1.0 / 60.0, &g)
        };
        // At 1 m the round meets the sphere 1 m up, over the floor: a shield hit.
        assert!(run(1.0).iter().any(|e| matches!(e, Event::ShieldHit { target: 0, .. })));
        // At 0.25 m it meets it under the floor: no contact, and it goes on to the post.
        let under = run(0.25);
        assert!(!under.iter().any(|e| matches!(e, Event::ShieldHit { .. })), "{under:?}");
        assert!(under.iter().any(|e| matches!(e, Event::Struck { target: Some(0), .. })), "{under:?}");
    }

    #[test]
    fn a_blast_crossing_the_bubble_is_stopped_first_and_one_inside_it_meets_no_shield() {
        let g = floor();
        // A round whose range ends 5 m short of the post's centre, in a blast of 10.
        let shell = |damage: f32| RoundKind {
            name: "shell".into(),
            top_speed: 1200.0,
            range: 20.0,
            radius: 0.1,
            hit_points: 0.0,
            hit: None,
            range_end: Some(explosion(HIT_AREA, damage, 10.0)),
            ..RoundKind::default()
        };
        let mut c = Combat {
            kinds: vec![shell(200.0), shell(1000.0)],
            targets: vec![shielded_post()],
            ..Default::default()
        };
        let muzzle = Vec3::new(20.0, 5.0, 1.0);
        c.fire(0, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        let events = c.tick(1.0 / 60.0, &g);
        assert!(events.iter().any(|e| matches!(e, Event::ShieldHit { .. })), "{events:?}");
        assert!(damage_of(&events).is_empty(), "200 stopped whole: {events:?}");

        // 1000 against the 102.9 the back sector has left: the rest reaches the node whole.
        let left = c.targets[0].shield.as_ref().unwrap().strength(crate::shield::BACK);
        c.fire(1, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        let events = c.tick(1.0 / 60.0, &g);
        let damage = damage_of(&events);
        assert_eq!(damage.len(), 1);
        assert!((damage[0] - (1000.0 - left)).abs() < 0.05, "{damage:?} with {left} left");

        // Fired from inside the bubble, the same blast goes off inside it: no shield.
        let mut c =
            Combat { kinds: vec![shell(200.0)], targets: vec![shielded_post()], ..Default::default() };
        c.kinds[0].range = 0.5;
        c.fire(0, None, Vec3::new(20.0, 29.0, 1.0), Vec3::Y, Vec3::ZERO, 1.0, None);
        let events = c.tick(1.0 / 60.0, &g);
        assert!(!events.iter().any(|e| matches!(e, Event::ShieldHit { .. })));
        assert_eq!(damage_of(&events), vec![200.0]);
    }

    /// A building going up is hidden (node flag 1) and out of the landscape, and a round passes
    /// through it (`AniMesh.dll:0x10010dc0`); but a blast takes each node by its own sphere,
    /// interface `0x20` slot 3 asked for one node (`Control.dll:0x100100ea`, the request's fourth
    /// word 1 at `0x100126f5`), whose one-node path reads the node's slot and matrix and never its
    /// flag word (`AniMesh.dll:0x1000f3c5`-`0x1000f56f`). So the blast hurts it as it would a
    /// building standing.
    #[test]
    fn a_blast_hurts_a_building_going_up_that_a_round_passes_through() {
        let g = floor();
        let shell = RoundKind {
            name: "shell".into(),
            top_speed: 1200.0,
            range: 20.0,
            radius: 0.1,
            hit_points: 0.0,
            hit: Some(explosion(HIT_AREA, 300.0, 10.0)),
            range_end: Some(explosion(HIT_AREA, 300.0, 10.0)),
            ..RoundKind::default()
        };
        let mut c = Combat {
            kinds: vec![laser(), shell],
            targets: vec![post(Vec3::new(20.0, 30.0, 0.0), 5000.0)],
            ..Default::default()
        };
        c.absent.insert(0);
        let muzzle = Vec3::new(20.0, 5.0, 1.0);
        c.fire(0, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        let events = c.tick(1.0 / 60.0, &g);
        assert!(!events.iter().any(|e| matches!(e, Event::Struck { target: Some(_), .. })), "{events:?}");
        assert!(damage_of(&events).is_empty());
        c.fire(1, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        let events = c.tick(1.0 / 60.0, &g);
        assert_eq!(damage_of(&events), vec![300.0], "the whole blast, the node's sphere inside it");
    }

    /// A round in the air is the landscape's child and filed in its object grid
    /// (`World3D.dll:0x10007d56`, `Terrain.dll:0x1001f57d`), and a blast's mask `0x61c` carries
    /// its class 9: a blast takes a missile flying through it, whose life it ends. The missile goes
    /// off there and then, in the blast's own walk (`0x1000edce`), its hit made at its next step
    /// (`0x1000cf70`); and it is dead, out of its collision manager, with no block entry run: it
    /// flies on, hidden, until its `+92` is up and it is deleted (`0x1000d080`).
    #[test]
    fn a_blast_sets_off_a_missile_flying_through_it_which_flies_on_dead_until_its_time_is_up() {
        let g = floor();
        let shell = RoundKind {
            name: "shell".into(),
            top_speed: 1200.0,
            range: 20.0,
            radius: 0.1,
            hit_points: 9.0,
            hit: None,
            range_end: Some(explosion(HIT_AREA, 1000.0, 10.0)),
            ..RoundKind::default()
        };
        let missile = RoundKind {
            name: "bm_l_01".into(),
            top_speed: 6.0,
            range: 1000.0,
            radius: 0.3,
            node_sphere: (Vec3::ZERO, 0.3),
            hit_points: 149.0,
            hit: Some(explosion(HIT_AREA, 500.0, 50.0)),
            range_end: None,
            lasts_ms: 1000.0,
            ..RoundKind::default()
        };
        let run = |shoot: bool| {
            let mut c = Combat { kinds: vec![shell.clone(), missile.clone()], ..Default::default() };
            // A post 20 m off the missile's line, inside its own 50 m and outside the shell's 10.
            c.targets.push(post(Vec3::new(40.0, 20.0, 2.0), 10_000.0));
            c.fire(1, None, Vec3::new(20.0, 20.0, 3.0), Vec3::Y, Vec3::ZERO, 1.0, None);
            if shoot {
                c.fire(0, None, Vec3::new(20.0, 5.0, 3.0), Vec3::Y, Vec3::ZERO, 1.0, None);
            }
            let first = c.tick(1.0 / 60.0, &g);
            let second = c.tick(1.0 / 60.0, &g);
            (c, first, second)
        };
        // Alone, it flies on.
        let (c, first, second) = run(false);
        assert_eq!(c.rounds.len(), 1, "{first:?} {second:?}");
        assert!(!c.rounds[0].blown);
        // The shell's 1,000 in 10 m goes off 5 m from it: its 149 are gone, and it goes off at
        // once where its node is, its hit landing at the next step.
        let (mut c, first, second) = run(true);
        let goes = first.iter().find_map(|e| match e {
            Event::Blown { round, point } if round.kind == 1 => Some(*point),
            _ => None,
        });
        assert!(goes.is_some_and(|p| (p.y - 20.1).abs() < 0.05), "{first:?}");
        let post_hit =
            |events: &[Event]| events.iter().any(|e| matches!(e, Event::Damaged { target: 0, .. }));
        assert!(!post_hit(&first) && post_hit(&second), "its hit at the next step: {second:?}");
        // No block entry: it is not ended, and flies on dead, out of the pass.
        let ended = |events: &[Event]| {
            events.iter().any(|e| matches!(e, Event::Ended { round, .. } if round.kind == 1))
        };
        assert!(!ended(&first) && !ended(&second));
        assert_eq!(c.rounds.len(), 1);
        assert!(c.rounds[0].blown && c.rounds[0].position.y > 20.15, "it moved on: {:?}", c.rounds[0]);
        // Its `+92` of a second up, it is deleted where it is, with no end run.
        let mut later = Vec::new();
        for _ in 0..60 {
            later.extend(c.tick(1.0 / 60.0, &g));
        }
        assert!(c.rounds.is_empty());
        assert!(later.iter().any(|e| matches!(e, Event::Deleted { round } if round.kind == 1)), "{later:?}");
        assert!(!ended(&later) && !post_hit(&later), "nothing more goes off");
    }

    /// A round of more than one node goes off node by node: node 0's blast where it struck, and
    /// at the next step the walk from node 0 takes its others, each its own blast about its own
    /// sphere (`0x1000eb95`, `0x10011220`; `0x10013136`). A winged missile's three wings each deal
    /// their `.exp` and their own hit points, as node 0 does.
    #[test]
    fn a_winged_missiles_wings_go_off_a_step_after_its_node_0() {
        let g = floor();
        let wing = |x: f32| RoundNode {
            hit_points: 5000.0,
            blast: Some(explosion(HIT_AREA, 20_000.0, 60.0)),
            centre: Vec3::new(x, 0.0, 0.0),
            radius: 0.3,
            parent: 0,
        };
        let missile = RoundKind {
            name: "bm_b_04".into(),
            top_speed: 100.0,
            range: 1000.0,
            radius: 1.4,
            node_sphere: (Vec3::ZERO, 1.4),
            hit_points: 5000.0,
            hit: Some(explosion(HIT_AREA, 20_000.0, 60.0)),
            lasts_ms: 5000.0,
            nodes: vec![wing(-1.0), wing(1.0), wing(0.0)],
            ..RoundKind::default()
        };
        let mut c = Combat { kinds: vec![missile], ..Default::default() };
        c.targets.push(post(Vec3::new(20.0, 22.0, 0.0), 1.0e9));
        c.fire(0, None, Vec3::new(20.0, 21.0, 1.0), Vec3::Y, Vec3::ZERO, 1.0, None);
        let first = c.tick(1.0 / 60.0, &g);
        assert!(first.iter().any(|e| matches!(e, Event::Ended { end: RoundEnd::Hit, .. })), "{first:?}");
        assert_eq!(damage_of(&first), vec![25_000.0], "node 0: its 20,000 and its 5,000");
        let second = c.tick(1.0 / 60.0, &g);
        let went: Vec<usize> = second
            .iter()
            .filter_map(|e| if let Event::NodeWent { node, .. } = e { Some(*node) } else { None })
            .collect();
        assert_eq!(went, vec![1, 2, 3]);
        assert_eq!(damage_of(&second), vec![25_000.0; 3], "each wing its own");
        assert!(c.tick(1.0 / 60.0, &g).is_empty(), "and nothing more");
    }

    /// A blast takes a round's other nodes by their own spheres, in order, passing one whose parent
    /// it has destroyed (`0x10010052`-`0x1001008d`, `0x100100ea`). One whose life it ends while
    /// node 0 stands is knocked off, and a round's tick runs no flight update, so it and what
    /// hangs on it never go off: not now, and not when node 0 does (`0x10011306`, `0x100111ae`).
    #[test]
    fn a_blast_that_ends_a_rounds_other_node_while_node_0_stands_knocks_it_off_for_good() {
        let g = floor();
        let node = |x: f32, parent: usize, hit_points: f32| RoundNode {
            hit_points,
            blast: Some(explosion(HIT_AREA, 10.0, 15.0)),
            centre: Vec3::new(x, 0.0, 0.0),
            radius: 0.2,
            parent,
        };
        // `ba_b_04`'s shape: a root of 10 with a sphere 0.058 about its origin, a body of 690 under
        // it, and parts of 10 under the body; here the body and two parts, one 1.5 m to its right.
        let bomb = RoundKind {
            name: "ba_b_04".into(),
            top_speed: 6.0,
            range: 1000.0,
            radius: 2.0,
            node_sphere: (Vec3::ZERO, 0.058),
            hit_points: 10.0,
            hit: Some(explosion(HIT_AREA, 10.0, 15.0)),
            lasts_ms: 3000.0,
            nodes: vec![node(0.0, 0, 690.0), node(1.5, 1, 10.0), node(-1.5, 1, 10.0)],
            ..RoundKind::default()
        };
        // A blast of 5 in 1 m centred 2.2 m to the bomb's right: the right part's sphere, 0.7 m
        // off, lies wholly in it; the root's and the body's, 2.2 m off, do not reach it.
        let shell = RoundKind {
            name: "shell".into(),
            top_speed: 1200.0,
            range: 20.0,
            radius: 0.1,
            hit_points: 4.0,
            range_end: Some(explosion(HIT_AREA, 1.0, 1.0)),
            ..RoundKind::default()
        };
        let mut c = Combat { kinds: vec![shell, bomb], ..Default::default() };
        c.fire(1, None, Vec3::new(20.0, 20.0, 3.0), Vec3::Y, Vec3::ZERO, 1.0, None);
        let at = c.rounds[0].position + round_frame(&c.rounds[0]) * Vec3::new(2.2, 0.0, 0.0);
        let events = c.blast_rounds(at, 1.0, 5.0, None);
        assert!(events.is_empty(), "node 0 stands: {events:?}");
        let r = c.rounds[0];
        assert_eq!((r.life, r.taken[0], r.taken[1], r.taken[2]), (10.0, 0.0, 5.0, 0.0));
        let events = c.blast_rounds(at, 1.0, 5.0, None);
        assert!(events.is_empty());
        let r = c.rounds[0];
        assert_eq!((r.taken[1], r.knocked), (10.0, 0b010), "the right part, knocked off");
        // Node 0 dies at its next blast, the body passed over as its parent is gone: what was
        // knocked off does not go off with it.
        let root = c.rounds[0].position;
        let events = c.blast_rounds(root, 0.5, 50.0, None);
        let went: Vec<usize> = events
            .iter()
            .filter_map(|e| if let Event::NodeWent { node, .. } = e { Some(*node) } else { None })
            .collect();
        assert!(c.rounds[0].blown && c.rounds[0].taken[0] == 0.0);
        assert_eq!(went, vec![1, 3], "the body and the left part go, the knocked-off right part not");
        let next = c.tick(1.0 / 60.0, &g);
        assert!(next.iter().all(|e| !matches!(e, Event::NodeWent { node: 2, .. })), "{next:?}");

        // A blast that ends the body knocks it off, and the parts under it with it.
        let mut c = Combat { kinds: c.kinds.clone(), ..Default::default() };
        c.fire(1, None, Vec3::new(20.0, 20.0, 3.0), Vec3::Y, Vec3::ZERO, 1.0, None);
        c.rounds[0].taken[0] = 689.0;
        // 0.4 m over the middle, 0.3 m wide: the body's 0.2 m sphere takes 300 × (0.1 ÷ 0.6)³,
        // 1.4, and the root's 0.058 m nothing.
        let body = c.rounds[0].position + Vec3::new(0.0, 0.0, 0.4);
        c.blast_rounds(body, 0.3, 300.0, None);
        assert_eq!((c.rounds[0].life, c.rounds[0].knocked), (10.0, 0b111), "the body and both parts");
    }

    /// A node whose `.exp` is a blast goes off as one when its stage rises (`0x10011794`): its
    /// own object's other nodes take it through the falloff alone, its shield passing it, and
    /// everything else in reach as any blast, the object being the firer and told nothing.
    #[test]
    fn a_nodes_own_blast_hurts_its_other_nodes_past_its_shield_and_its_neighbours() {
        let mut exploding = shielded_post();
        let second = exploding.parts[0].clone();
        exploding.parts.push(second);
        let mut c = Combat {
            targets: vec![
                exploding,
                post(Vec3::new(24.0, 30.0, 0.0), 5000.0),
                post(Vec3::new(60.0, 30.0, 0.0), 1.0),
            ],
            ..Default::default()
        };
        let events = c.node_blast(0, 0, 0, Vec3::new(20.0, 30.0, 1.0), 10.0, 300.0);
        let damaged: Vec<(usize, usize, usize, f32)> = events
            .iter()
            .filter_map(|e| match e {
                Event::Damaged { target, part, node, damage, .. } => Some((*target, *part, *node, *damage)),
                _ => None,
            })
            .collect();
        assert_eq!(damaged, vec![(0, 1, 0, 300.0), (1, 0, 0, 300.0)], "{events:?}");
        assert!(!events.iter().any(|e| matches!(e, Event::ShieldHit { .. })), "its own shield passes it");
        assert!(events.contains(&Event::Hurt { target: 1, owner: Some(0) }));
        assert!(!events.iter().any(|e| matches!(e, Event::Hurt { target: 0, .. })), "it is not told");
        assert_eq!(c.targets[0].shield.as_ref().unwrap().fills, [1.0; crate::shield::SECTORS]);
    }

    #[test]
    fn two_laser_hits_kill_a_five_hundred_point_post_and_nothing_tunnels() {
        let g = floor();
        let mut c = Combat {
            kinds: vec![laser()],
            rounds: Vec::new(),
            fired: 0,
            hero: None,
            targets: vec![post(Vec3::new(20.0, 30.0, 0.0), 500.0)],
            absent: Default::default(),
            gone: Default::default(),
            invulnerable: Default::default(),
            bursts: Vec::new(),
            walks: Vec::new(),
            ..Default::default()
        };
        let muzzle = Vec3::new(20.0, 5.0, 1.0);
        for shot in 0..2 {
            c.fire(0, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
            let events = c.tick(1.0 / 60.0, &g);
            assert!(c.rounds.is_empty(), "the round ended in its first frame");
            let damage: Vec<f32> = events
                .iter()
                .filter_map(|e| if let Event::Damaged { damage, .. } = e { Some(*damage) } else { None })
                .collect();
            assert_eq!(damage, vec![250.0]);
            assert_eq!(events.iter().any(|e| matches!(e, Event::Killed { target: 0 })), shot == 1);
            // Its flight ends where it struck the post's face, and the hit group runs.
            let ended: Vec<_> = events
                .iter()
                .filter_map(|e| {
                    if let Event::Ended { round, end } = e { Some((round.position, *end)) } else { None }
                })
                .collect();
            assert_eq!(ended.len(), 1, "{events:?}");
            assert_eq!(ended[0].1, RoundEnd::Hit);
            assert!((ended[0].0.y - 30.0).abs() < 1e-3, "{:?}", ended[0].0);
        }
        let life = c.targets[0].parts[0].life.as_ref().unwrap();
        assert!(life.dead && !c.targets[0].alive);
        // Dead, it no longer stops a round: this one runs to the map's edge.
        c.fire(0, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        let events = c.tick(1.0 / 60.0, &g);
        assert!(events.iter().any(|e| matches!(e, Event::Gone { .. })), "{events:?}");
        assert!(events.iter().any(|e| matches!(e, Event::Ended { end: RoundEnd::Edge, .. })), "{events:?}");
    }

    #[test]
    fn the_sight_stops_on_a_face_a_round_flies_through() {
        let g = floor();
        let mut c = Combat { kinds: vec![laser()], ..Default::default() };
        // A flagged post 110 m out, like a tree's leaves, and a plain one behind it.
        let mut leaves = post(Vec3::new(20.0, 120.0, 0.0), 500.0);
        let mesh = Rc::make_mut(&mut leaves.parts[0].mesh);
        mesh.face_flags = vec![crate::hit::ROUND_SKIPS_FACE; 2];
        c.targets = vec![leaves, post(Vec3::new(20.0, 140.0, 0.0), 500.0)];
        let origin = Vec3::new(20.0, 10.0, 1.0);
        let aim = c.aim_point(&g, None, origin, Vec3::Y).unwrap();
        assert!((aim - Vec3::new(20.0, 120.0, 1.0)).length() < 1e-3, "{aim}");
        let (_, target, _) = c.first_hit(&g, None, origin, origin + Vec3::Y * 200.0, 0.0).unwrap();
        assert_eq!(target, Some(1), "the round passes the flagged faces");
        // Nearer than 100 m, the aim point is pushed out along the ray.
        c.targets[0] = post(Vec3::new(20.0, 50.0, 0.0), 500.0);
        let aim = c.aim_point(&g, None, origin, Vec3::Y).unwrap();
        assert!((aim - Vec3::new(20.0, 110.0, 1.0)).length() < 1e-3, "{aim}");
    }

    #[test]
    fn a_seeker_turns_its_round_onto_a_target_in_its_cone_at_its_turn_rate() {
        let g = floor();
        let missile = RoundKind {
            name: "bm_h_01".into(),
            top_speed: 70.0,
            range: 350.0,
            radius: 0.4,
            hit_points: 200.0,
            seeker: Some(Seeker { cone: 0.85, reach: 500.0, lock_ms: 4000.0 }),
            turn_rate: [1.4, 1.4, 1.4],
            ..RoundKind::default()
        };
        // A target 30 degrees right of the launch line and one 60 degrees left, beyond the cone.
        let right = post(Vec3::new(10.0 + 150.0 * 0.5, 10.0 + 150.0 * 0.866, 30.0), 5000.0);
        let wide = post(Vec3::new(10.0 - 150.0 * 0.866, 10.0 + 150.0 * 0.5, 30.0), 5000.0);
        let mut c = Combat { kinds: vec![missile], targets: vec![right, wide], ..Default::default() };
        let from = Vec3::new(10.0, 10.0, 30.0);
        c.fire(0, None, from, Vec3::Y, Vec3::ZERO, 1.0, Some(0));
        c.fire(0, None, from, Vec3::Y, Vec3::ZERO, 1.0, Some(1));
        c.fire(0, None, from, Vec3::Y, Vec3::ZERO, 1.0, None);
        let dt = 1.0 / 60.0;
        c.tick(dt, &g);
        let turned = c.rounds[0].forward.angle_between(Vec3::Y);
        assert!((turned - 1.4 * dt).abs() < 1e-3, "one tick turns {turned} rad, at most the rate");
        assert!(c.rounds[0].forward.x > 0.0, "toward the right");
        assert!(
            (c.rounds[0].velocity.normalize() - c.rounds[0].forward).length() < 1e-4,
            "its velocity turns too"
        );
        assert_eq!(c.rounds[1].forward, Vec3::Y, "outside the cone the seeker gives no heading");
        assert_eq!(c.rounds[2].forward, Vec3::Y, "with no target it flies straight");

        // Past the test floor's edge: the steering alone, a second of it.
        let mut r = c.rounds[0];
        let (seeker, turn, at) = (c.kinds[0].seeker.unwrap(), c.kinds[0].turn_rate, c.targets[0].aim);
        for _ in 0..60 {
            steer(&mut r, seeker, turn, at, dt);
            r.position += r.velocity * dt;
        }
        assert!(r.forward.dot((at - r.position).normalize()) > 0.999, "on the target after a second");
    }

    #[test]
    fn a_missile_blasts_at_the_end_of_its_range_and_its_owner_is_never_struck() {
        let g = floor();
        let missile = RoundKind {
            name: "bm_h_01".into(),
            top_speed: 70.0,
            range: 10.0,
            radius: 0.4,
            hit_points: 200.0,
            hit: Some(explosion(HIT_AREA, 170.0, 7.0)),
            range_end: Some(explosion(HIT_AREA, 200.0, 10.0)),
            ..RoundKind::default()
        };
        let mut c = Combat {
            kinds: vec![missile],
            rounds: Vec::new(),
            fired: 0,
            hero: None,
            targets: vec![post(Vec3::new(20.0, 16.0, 0.0), 5000.0), post(Vec3::new(20.0, 12.0, 0.0), 5000.0)],
            absent: Default::default(),
            gone: Default::default(),
            invulnerable: Default::default(),
            bursts: Vec::new(),
            walks: Vec::new(),
            ..Default::default()
        };
        // Fired by the nearer post, from inside it: it passes its owner and flies on.
        c.fire(0, Some(1), Vec3::new(20.0, 11.0, 1.0), Vec3::Y, Vec3::ZERO, 1.0, None);
        let mut events = Vec::new();
        for _ in 0..20 {
            events.extend(c.tick(1.0 / 60.0, &g));
        }
        let struck: Vec<_> = events.iter().filter(|e| matches!(e, Event::Struck { .. })).collect();
        assert_eq!(struck.len(), 1, "{events:?}");
        assert!(matches!(struck[0], Event::Struck { target: Some(0), .. }));
        // The hit blast reaches both posts' spheres: 370 wholly on the first, and nothing on
        // the post that fired it, 4 m off in a blast of 7, which is told of the hit all the same.
        let on = |t: usize| {
            events.iter().filter_map(move |e| match e {
                Event::Damaged { target, damage, .. } if *target == t => Some(*damage),
                _ => None,
            })
        };
        assert_eq!(on(0).collect::<Vec<_>>(), vec![370.0]);
        assert_eq!(on(1).count(), 0, "the firer's nodes take nothing: {events:?}");
        assert!(events.contains(&Event::Hurt { target: 1, owner: Some(1) }));
    }

    /// The firer test is one id against another (`Control.dll:0x1000ed4e`): the object that
    /// fired is spared, and the post beside it, whoever's it is, is not. The shield step comes
    /// before the test, so the firer's own sector pays for its blast.
    #[test]
    fn a_blast_spares_the_nodes_of_the_object_that_fired_it_and_of_no_other_and_its_shield_pays() {
        let g = floor();
        // A round whose range ends 5 m short of the post's centre, in a blast of 10.
        let shell = RoundKind {
            name: "shell".into(),
            top_speed: 1200.0,
            range: 20.0,
            radius: 0.1,
            hit_points: 0.0,
            hit: None,
            range_end: Some(explosion(HIT_AREA, 1000.0, 10.0)),
            ..RoundKind::default()
        };
        let far = post(Vec3::new(200.0, 200.0, 0.0), 500.0);
        let muzzle = Vec3::new(20.0, 5.0, 1.0);
        let back = crate::shield::BACK;

        // Fired by the far post: the shielded one's sector stops what it holds and the rest
        // reaches its node.
        let mut c = Combat {
            kinds: vec![shell.clone()],
            targets: vec![shielded_post(), far.clone()],
            ..Default::default()
        };
        let held = c.targets[0].shield.as_ref().unwrap().strength(back);
        c.fire(0, Some(1), muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        let events = c.tick(1.0 / 60.0, &g);
        let damage = damage_of(&events);
        assert_eq!(damage.len(), 1, "{events:?}");
        assert!((damage[0] - (1000.0 - held)).abs() < 0.05, "{damage:?} past {held}");

        // Fired by the shielded post itself: the sector is spent just the same, and no node
        // of the post is touched.
        let mut c = Combat { kinds: vec![shell], targets: vec![shielded_post(), far], ..Default::default() };
        c.fire(0, Some(0), muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        let events = c.tick(1.0 / 60.0, &g);
        assert!(damage_of(&events).is_empty(), "{events:?}");
        assert!(events.iter().any(|e| matches!(e, Event::ShieldHit { target: 0, .. })));
        assert_eq!(c.targets[0].shield.as_ref().unwrap().fills[back], 0.0, "its own sector paid");
        assert!(events.contains(&Event::Hurt { target: 0, owner: Some(0) }), "and it is told");
        let whole = c.targets[0].parts[0].life.as_ref().unwrap();
        assert_eq!(whole.nodes[0].life, whole.nodes[0].max);
    }

    /// An invulnerable target (`Control.dll:0x1000ed40`) is told of a hit and its shield pays for
    /// it, a blast's or a direct one, and none of its nodes is touched; once it is not, it is hurt.
    #[test]
    fn an_invulnerable_target_is_told_of_a_hit_and_loses_no_life() {
        let g = floor();
        for (kind, hit) in [(HIT_DIRECT, true), (HIT_AREA, true), (HIT_AREA, false)] {
            let boom = Some(explosion(kind, 200.0, 10.0));
            let shell = RoundKind {
                name: "shell".into(),
                top_speed: 1200.0,
                range: if hit { 100.0 } else { 20.0 },
                radius: 0.1,
                hit_points: 0.0,
                hit: boom.clone().filter(|_| hit),
                range_end: boom.filter(|_| !hit),
                ..RoundKind::default()
            };
            let mut c = Combat {
                kinds: vec![shell],
                targets: vec![post(Vec3::new(20.0, 30.0, 0.0), 500.0)],
                ..Default::default()
            };
            c.invulnerable.insert(0);
            for hurts in [false, true] {
                c.fire(0, None, Vec3::new(20.0, 5.0, 1.0), Vec3::Y, Vec3::ZERO, 1.0, None);
                let events: Vec<Event> = (0..4).flat_map(|_| c.tick(1.0 / 60.0, &g)).collect();
                assert!(events.contains(&Event::Hurt { target: 0, owner: None }), "{kind} {hit}: {events:?}");
                assert_eq!(!damage_of(&events).is_empty(), hurts, "{kind} {hit}: {events:?}");
                c.invulnerable.clear();
            }
        }
    }

    /// A hit is worth `ratio × .exp damage + lost life` only while the object that fired it
    /// answers its id (`Control.dll:0x10011783`); otherwise 0, and the queue passes a hit of 0
    /// over before it hurts or tells anyone (`0x10012f0b`). The explosion is still seen.
    #[test]
    fn a_round_whose_firer_is_deleted_goes_off_for_nothing() {
        let g = floor();
        let missile = RoundKind {
            name: "bm_h_01".into(),
            top_speed: 70.0,
            range: 100.0,
            radius: 0.4,
            hit_points: 200.0,
            hit: Some(explosion(HIT_AREA, 170.0, 7.0)),
            range_end: Some(explosion(HIT_AREA, 200.0, 10.0)),
            ..RoundKind::default()
        };
        let posts =
            vec![post(Vec3::new(20.0, 16.0, 0.0), 5000.0), post(Vec3::new(200.0, 200.0, 0.0), 5000.0)];
        let run = |gone: bool| {
            let mut c = Combat { kinds: vec![missile.clone()], targets: posts.clone(), ..Default::default() };
            c.fire(0, Some(1), Vec3::new(20.0, 11.0, 1.0), Vec3::Y, Vec3::ZERO, 1.0, None);
            if gone {
                // Dead and, its time up, deleted, with its round in the air.
                c.targets[1].alive = false;
                c.gone.insert(1);
            }
            let mut events = Vec::new();
            for _ in 0..20 {
                events.extend(c.tick(1.0 / 60.0, &g));
            }
            events
        };
        let live = run(false);
        assert_eq!(damage_of(&live), vec![370.0]);
        assert!(live.contains(&Event::Hurt { target: 0, owner: Some(1) }));

        let dud = run(true);
        assert!(dud.iter().any(|e| matches!(e, Event::Struck { target: Some(0), .. })), "{dud:?}");
        assert!(dud.iter().any(|e| matches!(e, Event::Exploded { at_range: false, .. })));
        assert!(damage_of(&dud).is_empty(), "{dud:?}");
        assert!(!dud.iter().any(|e| matches!(e, Event::Hurt { .. })), "nobody is told");
    }

    #[test]
    fn a_round_that_runs_out_ends_where_its_range_does() {
        let g = floor();
        let short = RoundKind { range: 40.0, ..laser() };
        let mut c = Combat { kinds: vec![short], ..Default::default() };
        let muzzle = Vec3::new(20.0, 5.0, 1.0);
        c.fire(0, None, muzzle, Vec3::Y, Vec3::ZERO, 1.0, None);
        let events = c.tick(1.0 / 60.0, &g);
        let ended: Vec<_> = events
            .iter()
            .filter_map(
                |e| if let Event::Ended { round, end } = e { Some((round.position, *end)) } else { None },
            )
            .collect();
        assert_eq!(ended.len(), 1, "{events:?}");
        assert_eq!(ended[0].1, RoundEnd::Range);
        assert!((ended[0].0 - (muzzle + Vec3::Y * 40.0)).length() < 1e-3, "{:?}", ended[0].0);
    }

    /// An effect's view test is the sight ray's query, so the water sheet hides a point
    /// under it where a round's query goes through to the bed (docs/11, "How often the
    /// point is tested, and what the ray meets").
    #[test]
    fn an_effects_view_test_is_stopped_by_water_where_a_rounds_query_is_not() {
        let g = floor();
        let c = Combat::default();
        // The floor's first half carries a sheet at z 5; look down at a point under it.
        let eye = Vec3::new(10.0, 10.0, 30.0);
        let under = Vec3::new(10.0, 10.0, 2.0);
        assert!(!c.clear_line(&g, eye, under), "the sheet hides it");
        assert!(c.first_hit(&g, None, eye, under, 0.0).is_none(), "a round's query passes the same sheet");
        // Over the sheet, nothing is in the way either way.
        let over = Vec3::new(10.0, 10.0, 8.0);
        assert!(c.clear_line(&g, eye, over));
        assert!(c.first_hit(&g, None, eye, over, 0.0).is_none());
    }

    /// The view test names no object to leave out, so the hero is met by it as any unit is, where a
    /// round of the hero's own goes through.
    #[test]
    fn an_effects_view_test_is_stopped_by_the_hero() {
        let g = floor();
        let mut c = Combat { hero: Some(post(Vec3::new(30.0, 10.0, 6.0), 100.0)), ..Default::default() };
        let (eye, behind) = (Vec3::new(30.0, 4.0, 7.0), Vec3::new(30.0, 11.0, 7.0));
        assert!(!c.clear_line(&g, eye, behind), "the hero stands in it");
        assert!(c.first_hit(&g, None, eye, behind, 0.0).is_none(), "the hero's own round goes on");
        c.hero = None;
        assert!(c.clear_line(&g, eye, behind));
    }

    /// The fight module's line is the world's query over the landscape, buildings and scenery,
    /// the firing unit and its target left out, and then a sweep past the firer's own units
    /// (docs/29, "The line every gun waits on").
    #[test]
    fn an_ai_units_line_is_blocked_by_ground_buildings_and_its_own_units_and_by_no_other_unit() {
        let g = floor();
        // The floor's dry half, a post standing across the line 18 m along it.
        let c = Combat { targets: vec![post(Vec3::new(10.0, 30.0, 0.0), 500.0)], ..Default::default() };
        let (a, b) = (Vec3::new(10.0, 12.0, 1.0), Vec3::new(10.0, 38.0, 1.0));
        let (nothing, no_one) = (|_: usize| false, [0usize; 0]);
        assert!(!c.fire_line_clear(&g, a, b, |_| true, no_one), "a building or a tree stops it");
        assert!(c.fire_line_clear(&g, a, b, nothing, no_one), "a unit does not: class 4 is not asked");

        // One of the firer's own units, by its agent sphere of 1.5 about (10, 30, 1) and the
        // line's own half metre: on the line, 1.9 m beside it, and 2.1 m beside it.
        assert!(!c.fire_line_clear(&g, a, b, nothing, [0]));
        let beside = |x: f32| (Vec3::new(10.0 + x, 12.0, 1.0), Vec3::new(10.0 + x, 38.0, 1.0));
        let (a1, b1) = beside(1.9);
        assert!(!c.fire_line_clear(&g, a1, b1, nothing, [0]));
        let (a2, b2) = beside(2.1);
        assert!(c.fire_line_clear(&g, a2, b2, nothing, [0]));
        // Past the line's end or behind its start it is not in the way; about the start it is.
        assert!(c.fire_line_clear(&g, a, Vec3::new(10.0, 27.0, 1.0), nothing, [0]), "short of it");
        assert!(c.fire_line_clear(&g, Vec3::new(10.0, 33.0, 1.0), b, nothing, [0]), "behind the start");
        assert!(!c.fire_line_clear(&g, Vec3::new(10.0, 31.0, 1.0), b, nothing, [0]), "the start inside it");

        // The landscape, and a lake's sheet as the sight meets it.
        assert!(!c.fire_line_clear(&g, a, Vec3::new(10.0, 38.0, -1.0), nothing, no_one), "into the floor");
        let (over, under) = (Vec3::new(30.0, 10.0, 8.0), Vec3::new(30.0, 12.0, 2.0));
        assert!(!c.fire_line_clear(&g, over, under, nothing, no_one), "through the water's sheet");
    }

    /// A face flagged `0x20` does not block a line under 20 m long (`0x100247aa`–`0x100247eb`).
    #[test]
    fn a_line_under_twenty_metres_passes_a_face_flagged_0x20_and_a_longer_one_does_not() {
        let g = floor();
        let leaves = |flags: u16| {
            let mut t = post(Vec3::new(10.0, 30.0, 0.0), 500.0);
            let mut mesh = (*t.parts[0].mesh).clone();
            mesh.face_flags = vec![flags; 2];
            t.parts[0].mesh = Rc::new(mesh);
            Combat { targets: vec![t], ..Default::default() }
        };
        let far = (Vec3::new(10.0, 12.0, 1.0), Vec3::new(10.0, 38.0, 1.0));
        let near = (Vec3::new(10.0, 25.0, 1.0), Vec3::new(10.0, 35.0, 1.0));
        let no_one = [0usize; 0];
        let c = leaves(LINE_PASSES_FACE);
        assert!(c.fire_line_clear(&g, near.0, near.1, |_| true, no_one), "10 m through a flagged face");
        assert!(!c.fire_line_clear(&g, far.0, far.1, |_| true, no_one), "26 m through the same face");
        let c = leaves(0x4);
        assert!(
            !c.fire_line_clear(&g, near.0, near.1, |_| true, no_one),
            "another flag blocks, however near"
        );
    }

    /// The part an AI unit aims at (`Behavior.dll:0x10025830`): the heaviest live device or gear
    /// node, a damaged one outweighing a whole one of its class, the last listed among equals.
    #[test]
    fn the_part_aimed_at_is_the_heaviest_with_life_and_a_damaged_one_weighs_more() {
        // A body (node 1 a wheel), a turret on it (node 1 its body, node 2 its deflector) and a
        // gun on the turret.
        let mut unit = turret_unit();
        unit.gear = vec![(0, 1)];
        unit.devices = vec![
            Device { class: 5, node: (0, 0) },
            Device { class: 1, node: (1, 1) },
            Device { class: 21, node: (1, 2) },
            Device { class: 2, node: (2, 1) },
        ];
        let lose = |unit: &mut Target, (p, n): (usize, usize), damage: f32| {
            unit.parts[p].life.as_mut().unwrap().lose(n, damage);
        };
        assert_eq!(unit.aim_part(), Some((1, 2)), "the deflector, 30 against the turret's 20");
        lose(&mut unit, (1, 2), 1.0);
        assert_eq!(unit.aim_part(), Some((1, 1)), "a part with no life left is passed over: the turret");
        // The gun at 60% weighs 15 × 1.4 = 21, over the whole turret's 20.
        lose(&mut unit, (2, 1), 60.0);
        assert_eq!(unit.aim_part(), Some((2, 1)));
        // The turret at half weighs 30.
        lose(&mut unit, (1, 1), 135.0);
        assert_eq!(unit.aim_part(), Some((1, 1)));

        // Among equals the last listed keeps the pick, and gear weighs 7.5 under an engine's 14.
        let mut unit = turret_unit();
        unit.devices = vec![Device { class: 2, node: (2, 0) }, Device { class: 2, node: (2, 1) }];
        assert_eq!(unit.aim_part(), Some((2, 1)));
        unit.devices.reverse();
        assert_eq!(unit.aim_part(), Some((2, 0)));
        unit.devices = vec![Device { class: 5, node: (0, 0) }];
        unit.gear = vec![(0, 1)];
        assert_eq!(unit.aim_part(), Some((0, 0)));
        unit.devices.clear();
        assert_eq!(unit.aim_part(), Some((0, 1)), "the wheel, with no device listed");
        unit.gear.clear();
        assert_eq!(unit.aim_part(), None, "nothing to pick: the callers take node 0");
        assert_eq!(
            [21, 1, 2, 5, 8, 19, 9, 15, 3].map(device_weight),
            [30., 20., 15., 14., 14., 10., 7., 3., 1.]
        );
    }

    /// `0x1001c700`, past the life of the whole: a gun wants service under a fifth of its own, a
    /// turret, an engine, a radar or a builder's beam under three tenths, the running gear with a
    /// mean under 0.6, and nothing else a unit carries does. `0x1001c9a0`: a transport has no
    /// turret to work with under a fifth of its life, or with none fitted.
    #[test]
    fn a_worn_gun_turret_engine_radar_or_running_gear_wants_service_and_no_other_device_does() {
        let left = |class: i32, share: f32| {
            let mut unit = turret_unit();
            unit.devices = vec![Device { class, node: (1, 1) }];
            unit.gear.clear();
            let full = unit.life(1).unwrap().nodes[1].max;
            unit.parts[1].life.as_mut().unwrap().lose(1, full * (1.0 - share));
            unit
        };
        let bar = |class: i32| [0.15, 0.25, 0.35].map(|share| left(class, share).worn());
        assert_eq!(bar(2), [true, false, false], "a gun: a fifth");
        for class in [1, 5, 8, 30] {
            assert_eq!(bar(class), [true, true, false], "class {class}: three tenths");
        }
        for class in [3, 9, 13, 15, 19, 21] {
            assert_eq!(bar(class), [false; 3], "class {class} is not asked");
        }
        assert!(!left(1, 0.25).without_turret(), "a quarter left still loads ore");
        assert!(left(1, 0.15).without_turret());
        assert!(left(2, 1.0).without_turret(), "none fitted");

        // Two nodes of gear: one gone leaves the mean at a half, one at a quarter leaves 0.625.
        let mut unit = turret_unit();
        unit.devices.clear();
        unit.gear = vec![(1, 1), (0, 0)];
        let full = unit.life(1).unwrap().nodes[1].max;
        unit.parts[1].life.as_mut().unwrap().lose(1, full * 0.75);
        assert!(!unit.worn(), "a mean of 0.625");
        unit.parts[1].life.as_mut().unwrap().lose(1, full);
        assert!(unit.worn(), "a mean of a half");
        unit.gear.clear();
        assert!(!unit.worn(), "a machine with no running gear is not asked for it");
    }

    /// A node's own sphere is its level-0 slot's through its matrix, and a seeker handed a part
    /// steers at that sphere's centre, not at the object's node sphere.
    #[test]
    fn a_seeker_handed_a_part_steers_at_that_nodes_own_sphere() {
        let g = floor();
        let missile = RoundKind {
            name: "bm_m_04".into(),
            top_speed: 45.0,
            range: 700.0,
            radius: 0.4,
            hit_points: 200.0,
            seeker: Some(Seeker { cone: 0.7, reach: 500.0, lock_ms: 7000.0 }),
            turn_rate: [0.5, 0.5, 0.5],
            ..RoundKind::default()
        };
        // A post dead ahead whose node sphere's centre is put well to the left of it.
        let mut ahead = post(Vec3::new(10.0, 110.0, 29.0), 5000.0);
        assert_eq!(ahead.slot_sphere((0, 0)), Some((Vec3::new(10.0, 110.0, 30.0), 1.5)));
        ahead.aim = Vec3::new(-40.0, 110.0, 30.0);
        let mut c = Combat { kinds: vec![missile], targets: vec![ahead], ..Default::default() };
        let from = Vec3::new(10.0, 10.0, 30.0);
        c.fire(0, None, from, Vec3::Y, Vec3::ZERO, 1.0, Some(0));
        c.fire(0, None, from, Vec3::Y, Vec3::ZERO, 1.0, Some(0));
        c.rounds[1].part = Some((0, 0));
        c.tick(1.0 / 60.0, &g);
        assert!(c.rounds[0].forward.x < -1e-3, "with no part it turns toward the node sphere");
        assert!(c.rounds[1].forward.x.abs() < 1e-5, "with the part it flies on at the node's own");
        // Its part's life gone it has node 0 to fall back on, and with node 0's gone nothing.
        assert_eq!(c.targets[0].seeker_point((0, 0)), Some(Vec3::new(10.0, 110.0, 30.0)));
        c.targets[0].parts[0].life.as_mut().unwrap().lose(0, 5000.0);
        assert_eq!(c.targets[0].seeker_point((0, 0)), None);
    }

    #[test]
    fn a_rounds_sideways_speed_bleeds_off_and_its_forward_speed_stays() {
        let g = floor();
        let mut c = Combat { kinds: vec![laser()], ..Default::default() };
        c.kinds[0].top_speed = 10.0;
        c.kinds[0].side_speed = [2.0, 2.0];
        c.fire(0, None, Vec3::new(10.0, 10.0, 30.0), Vec3::Y, Vec3::new(2.0, 0.0, 0.0), 1.0, None);
        c.tick(0.5, &g);
        let v = c.rounds[0].velocity;
        assert!((v.x - 0.5).abs() < 1e-4 && (v.y - 10.0).abs() < 1e-4, "{v}");
    }

    /// Every round's state carries `0x40000`, which passes over the clamp to the top speed
    /// (`Control.dll:0x100158c4`), and a round that sets no command is in free flight, which
    /// nothing pulls: a bolt keeps what its shooter's speed added along its axis, and loses what
    /// it added across only to the bleed.
    #[test]
    fn a_round_in_free_flight_keeps_its_shooters_speed_along_its_axis() {
        let g = floor();
        let mut c = Combat { kinds: vec![laser()], ..Default::default() };
        c.kinds[0].top_speed = 45.0;
        c.fire(0, None, Vec3::new(10.0, 10.0, 30.0), Vec3::Y, Vec3::new(2.0, 12.0, 0.0), 1.0, None);
        c.tick(0.25, &g);
        let v = c.rounds[0].velocity;
        assert!((v.y - 57.0).abs() < 1e-3, "45 and the shooter's 12: {v}");
        assert!((v.x - 1.25).abs() < 1e-3, "2 across, less 0.75 in a quarter second: {v}");
    }

    /// A battle on a computer on for `hours` with one round of `speed` just fired, its state's step
    /// `step_ms` long.
    fn fired_after(hours: f64, speed: f32, step_ms: f32) -> Combat {
        let mut c = Combat { uptime: Uptime::new(hours * 3_600_000.0), ..Default::default() };
        c.kinds = vec![RoundKind { top_speed: speed, step_ms, ..laser() }];
        c.fire(0, None, Vec3::new(10.0, 5.0, 30.0), Vec3::Y, Vec3::ZERO, 1.0, None);
        c
    }

    /// A round's step is 5 m of its flight, or its state's own where that is less, held to 10 ms at
    /// the least, and it moves by the whole of it while the clock takes the nearest single
    /// (docs/24, "The state clock is a single"): a laser's 10 ms and a 250 m/s shell's 20 are 8
    /// and 16 of a clock a day old, so both fly a quarter faster, and a 350 m/s bullet's 14.3 are
    /// 16. The control is the computer on for three hours, whose clock holds every millisecond.
    #[test]
    fn a_round_flies_by_the_clocks_steps_and_not_by_its_speed_alone() {
        for (speed, step_ms, hours, share) in [
            (10_000.0, 250.0, 3.0, 1.0),
            (10_000.0, 250.0, 7.0, 1.0),
            (10_000.0, 250.0, 12.0, 1.25),
            (10_000.0, 250.0, 24.0, 1.25),
            (10_000.0, 250.0, 50.0, 0.625),
            (250.0, 250.0, 3.0, 1.0),
            (250.0, 250.0, 24.0, 1.25),
            (350.0, 250.0, 24.0, 0.893),
            (100.0, 25.0, 24.0, 1.042),
        ] {
            let c = fired_after(hours, speed, step_ms);
            let mut r = c.rounds[0];
            let at = |tick: u32| f64::from(tick) * 1000.0 / 60.0;
            let flown: f64 =
                (0..120).map(|k| r.flown(&c.kinds[0], c.uptime, at(k), at(k + 1))).sum::<f64>() / 2.0;
            assert!((flown - share).abs() < 0.01, "{speed} m/s after {hours} h: {flown}");
        }
        // Through the battle's own tick: a missile of 45 m/s, whose 50 ms are 48.
        let g = floor();
        let flown = [0.0, 24.0].map(|hours| {
            let mut c = fired_after(hours, 45.0, 50.0);
            (0..30).for_each(|_| drop(c.tick(1.0 / 60.0, &g)));
            c.rounds[0].position.y - 5.0
        });
        assert!((flown[0] - 22.5).abs() < 0.01 && (flown[1] - 23.4).abs() < 0.1, "{flown:?}");
    }

    /// A winged SSM (`bm_m_04`) sets its command at load, (0, 1, 0), so it leaves at its
    /// shooter's velocity alone and its 10 m/s² takes it to 45 along its axis, which it then
    /// holds; across, its acceleration is 0, and only the bleed takes the shooter's swing off.
    /// From 405 m with a raider closing at 12.7 that is about 10.2 s, where the recording has
    /// 9.7 and a launch at 45 would take 9.0 (docs/29, "The round's start"). That computer's clock
    /// is not the difference: it went by 2 ms, which holds the missile's step of 50 whole (docs/24).
    #[test]
    fn a_missile_leaves_at_its_shooters_speed_and_thrusts_to_its_top_along_its_axis() {
        let g = floor();
        let ssm = RoundKind {
            name: "bm_m_04".into(),
            top_speed: 45.0,
            range: 700.0,
            radius: 0.4,
            acceleration: [0.0, 10.0, 0.0],
            command: [0.0, 1.0, 0.0],
            ..RoundKind::default()
        };
        let mut c = Combat { kinds: vec![ssm], ..Default::default() };
        let from = Vec3::new(10.0, 10.0, 30.0);
        c.fire(0, None, from, Vec3::Y, Vec3::new(3.0, 12.0, 0.0), 1.0, None);
        assert_eq!(c.rounds[0].velocity, Vec3::new(3.0, 12.0, 0.0), "the shooter's velocity alone");
        c.tick(0.5, &g);
        let v = c.rounds[0].velocity;
        assert!((v.y - 17.0).abs() < 1e-3 && (v.x - 1.5).abs() < 1e-3, "{v}");
        // Free of the floor's edge, flown out to 405 m.
        let mut r = c.rounds[0];
        r.position = from;
        r.velocity = Vec3::new(0.0, 12.7, 0.0);
        r.remaining = 1.0e6;
        c.rounds = vec![r];
        let dt = 1.0 / 60.0;
        let mut t = 0.0;
        let mut ticks = 0;
        while c.rounds[0].position.y - from.y < 405.0 && ticks < 60 * 30 {
            let mut round = c.rounds[0];
            let k = c.kinds[0].clone();
            Combat::fly(&k, &mut round, dt);
            c.rounds[0] = round;
            t += dt;
            ticks += 1;
        }
        assert!((c.rounds[0].velocity.y - 45.0).abs() < 1e-3, "held at its top");
        assert!((10.0..10.4).contains(&t), "405 m in {t} s");
    }
}
