//! A robot: its chassis walking, its turret aiming, its guns and its senses. The hero is
//! one, driven by the player's input; a friendly warbot is one driven by its orders.
//!
//! The chassis's controller drives a [`Walker`], and the turret's controller and control
//! points give its channels, its guns and, where it has one, its camera. See
//! `docs/24-motion/`, `docs/29-weapons/` and `docs/30-turrets/`.

use std::rc::Rc;

use anyhow::{Context, Result};
use glam::Vec3;
use parkan_formats::control::{
    self, CAMERA_TYPE, CHANNEL_UNDRIVEN, Channel, Component, Controller, EFFICIENCY_TYPE, ENGINE_TYPE,
    GUN_TYPE, MAST_TYPE, RADAR_PERIOD, RADAR_RANGE, RADAR_TYPE, SIMPLE_TYPE, TRIPLE_LEAN, TRIPLE_TOP_SPEED,
    TURRET_TYPE,
};
use parkan_formats::cpt::{self, ControlPoint};
use parkan_formats::mesh::{NO_PARENT, NO_SLOT};
use parkan_formats::mission::{Mission, Value};
use parkan_formats::pose::{IDENTITY, Pose, multiply, rotate};
use parkan_sim::behaviour::{Behaviour, Walk};
use parkan_sim::clock::Uptime;
use parkan_sim::damage::{GroundDamage, Life};
use parkan_sim::device::{Item, Motion};
use parkan_sim::effects::Frame;
use parkan_sim::ground::{Ground, up_bound};
use parkan_sim::guns::{Gun, Shot, Sight, TargetGate};
use parkan_sim::machine::Walker;
use parkan_sim::motion::Limits;
use parkan_sim::solid;
use parkan_sim::targeting::Radar;
use parkan_sim::turret::{ARM_FOLD, ARM_UNFOLD, BUILDER_TYPE, Rig, view};
use parkan_sim::walker::Trail;
use parkan_sim::wizard::Wizard;
use serde::{Deserialize, Serialize};

use crate::assembly::{Assembly, LoadedMesh, Part};
use crate::battle::{Battle, STARTS_SELECTED};
use crate::building_fx::On;

/// A unit without a radar senses 1 m (`Control.dll:0x1000e7fc`); every shipped radar
/// holds a scan 750 ms.
pub const NO_RADAR_RANGE: f32 = 1.0;
pub const NO_RADAR_PERIOD_MS: f32 = 750.0;
/// Machine steps one tick runs one at a time before it hands the rest to the machine.
const MAX_STEPS: usize = 2000;

/// The near plane the world is drawn with: every pass of the world puts its own over the camera's
/// (`Terrain.dll:0x1003d760`; docs/10, "A pass carries its own near plane, far plane and depth
/// range"), so the 3 that the briefing's and command mode's views are made with never clips.
pub const WORLD_NEAR: f32 = 0.5;

/// Where the camera stands and looks, in game space.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Eye {
    pub position: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
    /// The camera's values 2 and 0: the horizontal field of view, and the near plane.
    pub fov_x: f32,
    pub near: f32,
    /// Its value 1, the far plane: the fifth word of the block a camera's slot 6 keeps at
    /// `CCamera +0x13c`, beside the near at the fourth and the field at the sixth
    /// (`Terrain.dll:0x100848a0`). The sun's draw reaches half of it (docs/10, "The lens
    /// flare"); the frame is drawn without one.
    pub far: f32,
}

/// One external part of a robot: its mesh, the part it hangs from (or -1) and the node of
/// that part it hangs on.
#[derive(Clone, Serialize, Deserialize)]
pub struct RobotPart {
    /// The `objects.rlb` record the part is built from.
    pub record: String,
    #[serde(with = "crate::save::loaded")]
    pub mesh: Rc<LoadedMesh>,
    pub host: i32,
    pub node: i32,
}

/// A gun fitted as a part of its own (`e_gun_*` on a turret socket, docs/29): the part,
/// and its controller's channels and control points, which its barrels name; what its load
/// group creates and starts, and what its shot group does.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GunPart {
    pub part: usize,
    pub channels: Vec<Channel>,
    pub points: Vec<ControlPoint>,
    pub effects: Vec<GunEffect>,
    pub starts: Vec<EffectStart>,
    pub shot: Vec<ShotAct>,
    /// Whether its load group's effects are running.
    pub running: bool,
}

/// An effect a fitted gun's controller creates, under its record's id, on three of its control
/// points (action 4, `Control.dll:0x10002a8d`) or on a node of its mesh (action 3,
/// `0x10002972`): the 12 cannons' controllers hang their report on their points with their flash,
/// the 14 lasers', 4 tasers' and 5 flame throwers' a sound alone on a node. Its **node** is what a
/// time-mode-4 effect takes its time from: action 3's own, or the one action 4's first control
/// point hangs on (`0x10002ad8`–`0x10002b1b`), and an action 14 names another in its place
/// (`0x10003031`, docs/11, "Time mode 4 is a node's animation value"). A gun's barrel point
/// hangs on the node its barrel channel plays, so its flash and its report run through each
/// stroke: `L152mmMC`'s `gun_can152_fx` on node 3, which its barrel channel plays.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GunEffect {
    pub name: String,
    pub on: On,
    pub id: i32,
    pub node: i32,
}

/// An action-10 start: the id of the effect it restarts, and the time mode it restarts it in.
pub type EffectStart = (i32, Option<u32>);

/// What a gun's shot group does as a barrel starts its stroke (the section-5 group its gun
/// component names at `+0xc`, docs/29, "What a shot plays"): action 4 creates an effect on
/// three control points, as `L152mmMC`'s creates `smoke_gunf_m_gun`, and action 10 starts one
/// its load group created, as a laser's restarts its flash and its report.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ShotAct {
    Create(GunEffect),
    Start(EffectStart),
}

/// A fitted gun's load group, and the shot group its gun component `c` names.
fn gun_part_effects(
    ctl: &Controller,
    c: &Component,
    points: &[ControlPoint],
) -> (Vec<GunEffect>, Vec<EffectStart>, Vec<ShotAct>) {
    let node_of = |p: i32| usize::try_from(p).ok().and_then(|p| points.get(p)).map_or(-1, |p| p.nodes().0);
    let effect = |r: &control::Reference| {
        let [.., v4, v5, v6, v7, _] = r.values;
        let (on, node) = match r.action() {
            _ if r.resource.member.is_empty() => return None,
            control::ACT_EFFECT_POINTS => {
                (On::Points([v4, v5, v6].map(|v| usize::try_from(v).unwrap_or(0))), node_of(v4))
            }
            control::ACT_EFFECT_NODE => (On::Node(usize::try_from(v4).ok()?), v4),
            _ => return None,
        };
        Some(GunEffect { name: r.resource.member.clone(), on, id: v7, node })
    };
    let (mut effects, mut starts) = (Vec::new(), Vec::new());
    let load = ctl.group(control::ENTRY_LOAD);
    for r in control::run_group(&load, &[false; control::CONDITIONS]) {
        match r.action() {
            control::ACT_START_EFFECT => starts.push((r.values[4], u32::try_from(r.values[5]).ok())),
            _ => effects.extend(effect(r)),
        }
    }
    for r in load.iter().filter(|r| r.action() == control::ACT_EFFECT_TIME_POINT) {
        if let Some(e) = effects.iter_mut().find(|e| e.id == r.values[4]) {
            e.node = r.values[5];
        }
    }
    let shots = if c.group < 0 { Vec::new() } else { ctl.group_at(c.group) };
    let shot = control::run_group(&shots, &[false; control::CONDITIONS])
        .into_iter()
        .filter_map(|r| match r.action() {
            control::ACT_START_EFFECT => Some(ShotAct::Start((r.values[4], u32::try_from(r.values[5]).ok()))),
            _ => effect(r).map(ShotAct::Create),
        })
        .collect();
    (effects, starts, shot)
}

/// The profile whose chassis flies: `CanFly` without `WalkChassis` is on it alone of the
/// six (docs/24, "How the AI drives a machine").
pub const FLYING_PROFILE: &str = "chas_fly.var";

/// `.ndp` flags marking a node the left and the right running gear (docs/24, "Running gear").
pub const GEAR_LEFT: i32 = 0x20;
pub const GEAR_RIGHT: i32 = 0x40;
/// The ground's speed factor G: 1.0 on every shipped surface (docs/24, *measured*).
pub const GROUND_FACTOR: f32 = 1.0;

/// One node the machine's weight counts: which part and node, its density × level-0 volume,
/// its area, the mass of the devices on it, its `.ndp` flags, and whether it came with the root.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HeftNode {
    pub part: usize,
    pub node: usize,
    pub weight: f32,
    pub area: f32,
    pub volume: f32,
    /// Every device on this node, fitted parts' in their slots: the weigh adds a device's mass
    /// to its node's record (`Control.dll:0x1000fc31`), so it leaves with the node.
    pub devices: f32,
    pub flags: i32,
    pub root: bool,
}

/// What sets a machine's live limits (`Control.dll:0x1000fca0`, docs/24, "What sets the live
/// limits" and "Load"): its engines, its running gear and what it weighs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Heft {
    /// The root's authored payload (file +124), kg.
    pub payload: f32,
    /// Every merged node: the root's all, another part's all but its node 0 (docs/28).
    pub nodes: Vec<HeftNode>,
    /// Armour's weight over area: the fitted armour's value 0.
    pub per_area: f32,
    /// The mass of the devices on no node this list holds (record +0x1c): a part with no mesh
    /// to hang them on. *Measured*: none of the 6752 devices of the shipped assemblies names a
    /// node its model has not got, so this is for a design the data does not ship.
    pub devices: f32,
    /// Each engine's value 0 and the root node it sits on.
    pub engines: Vec<(f32, usize)>,
}

impl Heft {
    /// What a placed object that is no robot weighs, its parts as [`Assembly::parts`] lists
    /// them, the one on no host the root: a building, through the agent its `FORT` record names
    /// (docs/25, "Who the rule hides"), or a unit with no turret, a target dummy.
    pub fn weigh_placed(assembly: &mut Assembly, kind: u32, path: &str) -> Heft {
        let parts: Vec<RobotPart> = assembly
            .parts(kind, path)
            .into_iter()
            .filter_map(|p| {
                let mesh = assembly.mesh(&p.reference)?;
                Some(RobotPart { record: p.record, mesh, host: p.host, node: p.node })
            })
            .collect();
        let root = parts.iter().position(|p| p.host == -1).unwrap_or(0);
        Heft::weigh(assembly, path, &parts, root)
    }

    /// What the unit at `path` weighs, with `parts` its external parts in the robot's order and
    /// `root` the chassis among them.
    pub fn weigh(assembly: &mut Assembly, path: &str, parts: &[RobotPart], root: usize) -> Heft {
        let Some(unit) = assembly.unit(path) else { return Heft::default() };
        let mut weigher = crate::designs::Weigher::default();
        let Some(assembled) = weigher.assemble(assembly, &unit.components) else { return Heft::default() };
        let mut nodes = Vec::new();
        for (p, part) in parts.iter().enumerate() {
            let masses = weigher.node_masses(assembly, &part.record, p == root);
            for (n, m) in masses.iter().enumerate().filter(|(n, _)| p == root || *n != 0) {
                nodes.push(HeftNode {
                    part: p,
                    node: n,
                    weight: m.density * m.volume,
                    area: m.area,
                    volume: m.volume,
                    devices: 0.0,
                    flags: m.flags,
                    root: p == root,
                });
            }
        }
        // Parts come in the components' order, each external one with a mesh a part (`parts`).
        let mut next = 0;
        let part_of: Vec<Option<usize>> = unit
            .components
            .iter()
            .map(|c| {
                let hit = c.is_external()
                    && parts.get(next).is_some_and(|p| p.record.eq_ignore_ascii_case(&c.reference.member));
                hit.then(|| {
                    next += 1;
                    next - 1
                })
            })
            .collect();
        let hosts: Vec<(i32, i32)> = parts.iter().map(|p| (p.host, p.node)).collect();
        let mut loose = 0.0;
        for (device, &(component, node)) in assembled.devices.iter().zip(&assembled.homes) {
            let home =
                part_of.get(component).copied().flatten().and_then(|p| device_home(&hosts, root, p, node));
            match home
                .and_then(|(p, n)| nodes.iter_mut().find(|h: &&mut HeftNode| h.part == p && h.node == n))
            {
                Some(h) => h.devices += device.mass,
                None => loose += device.mass,
            }
        }
        let engines = assembled
            .devices
            .iter()
            .zip(&assembled.homes)
            .filter(|(d, _)| d.type_id == ENGINE_TYPE)
            .map(|(d, &(_, node))| (d.values[0], usize::try_from(node).unwrap_or(0)))
            .collect();
        Heft {
            payload: assembled.payload,
            nodes,
            per_area: assembled.of_type(crate::designs::ARMOUR_TYPE).last().map_or(0.0, |d| d.values[0]),
            devices: loose,
            engines,
        }
    }

    /// E and r, with `life(part, node)` a node's life over its maximum and whether it is gone.
    ///
    /// E is Σ engines' value 0 × their node's condition, times the mean of the two sides'
    /// running gear, each side its nodes' mean life, 1 with none (`0x10012a40`). r is the spare
    /// payload over the payload, 0 with no payload (docs/24, "What sets the live limits").
    pub fn factors(&self, root: usize, life: impl Fn(usize, usize) -> (f32, bool)) -> (f32, f32) {
        let side = |mask: i32| {
            let lives: Vec<f32> =
                self.nodes.iter().filter(|n| n.flags & mask != 0).map(|n| life(n.part, n.node).0).collect();
            if lives.is_empty() { 1.0 } else { lives.iter().sum::<f32>() / lives.len() as f32 }
        };
        let drive: f32 = self.engines.iter().map(|&(value, node)| value * life(root, node).0).sum();
        let e = drive * (side(GEAR_LEFT) + side(GEAR_RIGHT)) / 2.0;
        let r = if self.payload != 0.0 { self.load(&life).1 / self.payload } else { 0.0 };
        (e, r)
    }

    /// Everything a node's record holds at `+0x20` (`Control.dll:0x1000fac0`): its density x
    /// volume, armour's weight over its area and the mass of the devices on it.
    fn on_node(&self, n: &HeftNode) -> f32 {
        n.weight + self.per_area * n.area + n.devices
    }

    /// Each merged node's record `+0x20`, as (part, node, kg): what the knock-off sums for the
    /// part it sends flying (`Control.dll:0x10010760`).
    pub fn node_masses(&self) -> impl Iterator<Item = (usize, usize, f32)> + '_ {
        self.nodes.iter().map(|n| (n.part, n.node, self.on_node(n)))
    }

    /// Those masses laid into `lives`, one per part, where a life's are not yet: a node the weigh
    /// did not merge -- a fitted part's node 0, its socket standing in its place -- weighs 0.
    pub fn weigh_lives<'a>(&self, lives: impl Iterator<Item = (usize, &'a mut Life)>) {
        for (p, life) in lives {
            if life.masses.len() == life.nodes.len() {
                continue;
            }
            life.masses = vec![0.0; life.nodes.len()];
            for (_, n, kg) in self.node_masses().filter(|&(part, _, _)| part == p) {
                if let Some(m) = life.masses.get_mut(n) {
                    *m = kg;
                }
            }
        }
    }

    /// What the machine weighs, kg, and its spare payload (`+0x538`, `+0x4d8`).
    ///
    /// The weigh sets the spare at load: payload + the root's body − everything's weight, never
    /// below 0 (`0x1000fc51`), and counts every node whatever its state. A node's last stage
    /// then moves both by what its record holds (`0x10011920`, undone as it comes back): the
    /// total down by all of it, and the spare up by all of it, a root node's own density x
    /// volume excepted, which never counted against the payload. So a unit loaded past its
    /// payload has every kilo it loses to spend at once, from a spare of 0: 10 of the 382
    /// shipped assemblies (docs/24, "What sets the live limits").
    fn load(&self, life: impl Fn(usize, usize) -> (f32, bool)) -> (f32, f32) {
        let whole: f32 = self.devices + self.nodes.iter().map(|n| self.on_node(n)).sum::<f32>();
        let body: f32 = self.nodes.iter().filter(|n| n.root).map(|n| n.weight).sum();
        let (mut total, mut spare) = (whole, (self.payload + body - whole).max(0.0));
        for n in self.nodes.iter().filter(|n| life(n.part, n.node).1) {
            total -= self.on_node(n);
            spare += self.on_node(n) - if n.root { n.weight } else { 0.0 };
        }
        (total, spare)
    }

    /// The machine's mass, kg: control `+0x538`, which the weigh sums and property `0x7c`
    /// hands out (`Control.dll:0x1000e0ac`). A colliding pair shares its push by the squares
    /// of the two (docs/24, "Collision between objects").
    pub fn mass(&self, life: impl Fn(usize, usize) -> (f32, bool)) -> f32 {
        self.load(life).0
    }

    /// The three things a radar weighs (`Control.dll:0x1000dcc0`, docs/25, "What a target gives
    /// away"): the mass, the nodes' area × what the unit asks a second on channels 0, 2 and 5,
    /// and their volume × what it asks on channels 0, 3 and 4 (`0x1002d47a`, `0x1002d496`), each
    /// multiplied by 1 − its detection shield's value × the shield's life and level, and by
    /// 1 − value 3 while camouflage is on (`0x1002bd94`, `0x1002c088`), none below 0.
    /// `shield` is that life × level; a unit with no power has nothing to ask with.
    pub fn signature(
        &self,
        life: impl Fn(usize, usize) -> (f32, bool),
        power: Option<&crate::power::Power>,
        shield: f32,
    ) -> [f32; 3] {
        let mass = self.mass(&life);
        let Some(p) = power else { return [mass, 0.0, 0.0] };
        // A node its last stage has hidden has taken its area and volume with it (`0x10011a70`).
        let standing = || self.nodes.iter().filter(|n| !life(n.part, n.node).1);
        let area: f32 = standing().map(|n| n.area).sum();
        let volume: f32 = standing().map(|n| n.volume).sum();
        let electronics = area * (p.asks[0] + p.asks[2] + p.asks[5]);
        let drive = volume * (p.asks[0] + p.asks[3] + p.asks[4]);
        let camouflage = if p.camouflaged { (1.0 - p.cuts[3]).max(0.0) } else { 1.0 };
        let cut = |i: usize, signature: f32| signature * (1.0 - p.cuts[i] * shield).max(0.0) * camouflage;
        [cut(0, mass), cut(1, electronics), cut(2, drive)]
    }
}

/// The part and node a device of part `p` on its own node `node` hangs on in the merged model
/// (`Control.dll:0x10009081`, `0x10009090`), with `hosts` each part's host and the host's node
/// it attaches to: a root's stands as it is; another part's node 0 is merged away, so a device
/// on it hangs on the node that part attaches to, up the chain.
fn device_home(hosts: &[(i32, i32)], root: usize, p: usize, node: i32) -> Option<(usize, usize)> {
    let (mut p, mut node) = (p, node);
    while node == 0 && p != root {
        let &(host, on) = hosts.get(p)?;
        p = usize::try_from(host).ok()?;
        node = on;
    }
    Some((p, usize::try_from(node).ok()?))
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Robot {
    /// The mission object the robot is.
    pub object: usize,
    /// Every external part with a mesh, as the assembly lists them; the chassis and the
    /// turret among them.
    pub parts: Vec<RobotPart>,
    pub chassis_part: usize,
    pub turret_part: usize,
    /// The size class its chassis's name gives (docs/31): t 1, l and h 2, m 3, b 4, else 0.
    pub size_class: u8,
    /// The order it was last given, which its behaviour carries out.
    pub order: Option<parkan_sim::orders::Order>,
    pub walker: Walker,
    pub rig: Rig,
    #[serde(with = "crate::save::loaded")]
    pub chassis: Rc<LoadedMesh>,
    #[serde(with = "crate::save::loaded")]
    pub turret: Rc<LoadedMesh>,
    /// The chassis node the turret hangs from.
    pub socket: usize,
    /// The camera's position and direction points, where the turret has a camera.
    pub camera: Option<(ControlPoint, ControlPoint)>,
    /// The turret's controller and control points.
    pub turret_controller: Controller,
    pub points: Vec<ControlPoint>,
    /// The turret's guns, then the guns fitted as parts; the round kind each fires in its
    /// `Battle`; and for a fitted gun, its part.
    pub guns: Vec<Gun>,
    pub rounds: Vec<Option<usize>>,
    pub gun_parts: Vec<Option<GunPart>>,
    /// Each gun's node, as a part and a node of it: whose life decides whether it fires.
    pub gun_nodes: Vec<Option<(usize, usize)>>,
    /// The part and the node of its first class-30 component, a builder's beam.
    pub beam: Option<(usize, usize)>,
    /// Whether its chassis flies: its movement points keep every axis.
    pub flyer: bool,
    /// The points it follows, and what it does with its orders, when the AI drives it.
    pub wizard: Wizard,
    /// Whether the Wizard drives its machine: its takt runs before each state step's plan
    /// ([`Robot::walk`]).
    pub driven: bool,
    /// Its walker's queues, and the hall-way vertex it counts itself at.
    pub trail: Trail,
    /// Whether its walker had nothing left to do at its last full takt, which is when its tasks
    /// look (`Behavior.dll:0x1003dd80`).
    pub walk_done: bool,
    /// Whether it was on its last leg then ([`Trail::running_out`]).
    pub walk_running_out: bool,
    /// When its last full takt ran: the unit's timer (`+0x938`, `Behavior.dll:0x10005148`), on
    /// which alone its task stack's takt runs (`0x10005228`, `0x1000526d`, `0x10034a30`).
    pub task_takt_ms: Option<f64>,
    /// Whether the last walk it was told was refused.
    pub walk_refused: bool,
    /// The walk its walker holds, the goal and speed at `MWalker` `+0xb8` and `+0xdc`, which it
    /// plans again whenever a point passed lies too far off (docs/24, "Dropping the points").
    pub walk: Option<Walk>,
    /// Whether it is walking out of a hole or off a non-walkable areal, walker `+0x164`, and the
    /// walk asked for meanwhile, which waits until it is out (`Behavior.dll:0x1003bb97`).
    pub walking_out: bool,
    pub walk_parked: Option<Walk>,
    /// Its auto-driver level, the unit record's `+0x9c`: 0 as the record is bound
    /// (`iron3d.dll:0x10074dd2`), then what a unit page's drive button (`0x1008495a`), the Y
    /// key in modes 1 and 2 (`0x10075fc0`) or an HQ's 3 → 1 (`0x10063b20`) last wrote. A take
    /// reads it; letting go leaves it (docs/40, "Telepresence").
    pub auto_driver: u8,
    /// Whether the two `Wizard.dll` words a take at level 2 leaves alone are the player's:
    /// `+0x210`, the camera, radar and seeker, and `+0x214`, group 0 with the repair system. A
    /// take at level 0 or 1 writes them 3, a letting-go 1 (`0x100750a2`-`0x100750b9`,
    /// `0x10075131`).
    pub sensors_taken: bool,
    pub behaviour: Behaviour,
    /// Its repair systems' own state, class 15's property `0x600` (`Control.dll:0x10022c90`): what
    /// its AI's device manager last sent them ([`Behaviour::take_repair`]), what the player's key
    /// left them at, or off from the wreck's burn (`0x10012c4e`). Every one ships off.
    pub repair_on: bool,
    /// When each gun may next fire on the AI's timer, and the target its guns were given.
    pub next_shot_ms: Vec<f64>,
    pub fire_target: Option<usize>,
    /// The node of that target the fight module handed the turret with it, which the guns hand
    /// their rounds (`Behavior.dll:0x10024b1b`, `Control.dll:0x10028130`, `0x1002a514`); `None`
    /// while the player's target is the guns'.
    pub fire_part: Option<(usize, usize)>,
    /// The unit's one radar: its fitted radar part's, else its turret's (docs/25).
    pub radar: Radar,
    /// The radar slot's node, as a part and a node of it, which a fitted radar keeps (docs/28,
    /// "A fitted part takes over its slot").
    pub radar_node: Option<(usize, usize)>,
    /// A unit's batteries and what draws on them; `None` on a building, and on a unit with no
    /// battery.
    pub power: Option<crate::power::Power>,
    /// The collision sphere in the unit's frame: its centre and radius.
    pub collision: (Vec3, f32),
    /// The node sphere in the unit's frame ([`node_sphere`]): the centre the ground contact
    /// holds the body about, and the radius getting out of a bot reaches by.
    pub bound: (Vec3, f32),
    /// The radius of the agent's bounding cylinder ([`agent_cylinder`]), which the unit's record
    /// keeps at `+0x98` from its bind (`iron3d.dll:0x1007e5d6`): what the outer camera stands
    /// off by, where the right button's ray starts and an eighth of how far behind an HQ its
    /// command camera rides.
    pub cylinder: f32,
    /// The sphere the collision pair moves and pushes out of an obstacle's faces, in the unit's
    /// frame. A unit's collision object keeps two spheres: the agent's (`+0x38`, interface
    /// `0x18` slot 9) and, in a record of its own at `+0x54`, the node sphere (interface `0x20`
    /// slot 3 asked by the default request, `Control.dll:0x1001ff3a`-`0x1001ff9e`). The pass
    /// tests the first and the pair takes its mover from the second where the object has one
    /// (`0x1001dc9d`), its radius held to 7.5 on a robot ([`solid::pair_radius`]; docs/24,
    /// "Collision between objects").
    pub pair: (Vec3, f32),
    /// Where the guns' target stands, for their gates; the caller sets it each tick.
    pub target_point: Option<Vec3>,
    /// The machine's velocity over its last step, from the two poses either side.
    pub(crate) velocity: Vec3,
    /// Game time, ms.
    pub time_ms: f64,
    /// What the ground under it deals it, and when its life next updates.
    pub ground_damage: GroundDamage,
    /// The parts that move by themselves: the chassis controller's generic devices and
    /// radars, which pose chassis nodes, and the turret's, which drive its channels
    /// (docs/28-chassis/, "What a device's value turns").
    pub chassis_devices: Vec<Item>,
    pub turret_devices: Vec<Item>,
    /// What sets its live limits.
    pub heft: Heft,
    /// Its own camera's zoom (docs/30, "The zoom").
    pub zoom: crate::camera::Zoom,
}

/// A controller's items that drive channels and that nothing else steers: its generic
/// devices and its radars, and — on a building that carries guns — the efficiency and mast
/// classes a warbot never holds ([`crate::buildings::running_items`], which steps the same
/// records for a building with no guns at all).
pub fn devices(controller: &Controller) -> Vec<Item> {
    controller
        .components
        .iter()
        .enumerate()
        .filter(|(_, k)| {
            matches!(k.type_id, SIMPLE_TYPE | RADAR_TYPE | EFFICIENCY_TYPE | MAST_TYPE)
                && !k.entries.is_empty()
        })
        .map(|(i, k)| crate::buildings::started(Item::new(i, k, &controller.channels), k.type_id))
        .collect()
}

/// The agent's sphere in the object's own frame, from its parts' header spheres
/// (`AniMesh.dll:0x10009510`, docs/26): every part's, a building's or a unit's, their centres
/// weighted by their radii, and a radius reaching the farthest part's sphere. A part's is
/// carried by its mount at rest. Interface `0x18` slot 9 hands it out (`0x10014580`), and the
/// world's queries by sphere ask for it: the ground contact's radius, the command-mode object
/// pick (docs/42, "The object pick").
pub fn agent_sphere(assembly: &mut Assembly, parts: &[Part]) -> Option<(Vec3, f32)> {
    let f = |v: [f64; 3]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
    let spheres: Vec<(Vec3, f32)> = parts
        .iter()
        .filter_map(|p| {
            let (c, r) = assembly.mesh(&p.reference)?.mesh.sphere?;
            Some((f(p.pose.apply(c.map(f64::from))), r))
        })
        .collect();
    (!spheres.is_empty()).then(|| join_spheres(&spheres))
}

/// Spheres joined as `AniMesh.dll:0x10009510` joins them: the centres weighted by the radii,
/// and a radius reaching the farthest sphere.
fn join_spheres(spheres: &[(Vec3, f32)]) -> (Vec3, f32) {
    let weight: f32 = spheres.iter().map(|s| s.1).sum();
    let centre =
        if weight > 0.0 { spheres.iter().map(|s| s.0 * s.1).sum::<Vec3>() / weight } else { Vec3::ZERO };
    (centre, spheres.iter().map(|s| s.0.distance(centre) + s.1).fold(0.0, f32::max))
}

/// The agent's bounding cylinder in the object's own frame: the two ends of its axis and its
/// radius. `AniMesh.dll:0x10009510` works it out between the two spheres (`0x10009ac6`-
/// `0x10009e47`, into the mesh's `+0x134`, `+0x140` and `+0x14c`), from the box it has just
/// joined at `+0x54`:
///
/// - **The box** is every part's header box in one: the chassis's eight corners as they are,
///   a hung part's turned by its first own node and set down where the node it hangs on stands
///   (`0x10009967`-`0x10009a12`), and of them all the least and the greatest along each axis
///   (`0x1000c3b0`).
/// - **The cylinder** runs along the box's longest side -- z unless x or y is strictly longer,
///   and x over y where those two tie (`0x10009ae0`-`0x10009c09`) -- from the middle of one end
///   face to the middle of the other, and is as wide as half an end face's diagonal.
///
/// Interface `0x18` slot 12 hands the seven floats out (`0x100146a0`), and a record keeps the
/// last of them as it is bound, once the object and all its parts are in the game. It is the
/// rest pose's, as the two spheres are ([`node_sphere`]).
pub fn agent_cylinder(assembly: &mut Assembly, parts: &[Part]) -> Option<(Vec3, Vec3, f32)> {
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for part in parts {
        let Some(mesh) = assembly.mesh(&part.reference) else { continue };
        let Some(corners) = mesh.mesh.corners else { continue };
        // A part's own node 0 is left out of the merge and its node 1 hangs on the socket
        // (`0x1000a79d`, `0x1000a7dd`), so the socket's place is the mount's.
        let carried = (part.host >= 0).then(|| {
            let first = if mesh.mesh.nodes.len() > 1 { mesh.mesh.world_pose(1) } else { IDENTITY };
            Pose { translation: part.pose.translation, rotation: part.pose.compose(&first).rotation }
        });
        for corner in corners {
            let at = match &carried {
                Some(pose) => pose.apply(corner.map(f64::from)).map(|v| v as f32),
                None => corner,
            };
            lo = lo.min(Vec3::from_array(at));
            hi = hi.max(Vec3::from_array(at));
        }
    }
    (lo.x <= hi.x).then(|| cylinder_of_box(lo, hi))
}

/// The cylinder `AniMesh.dll:0x10009510` stands in a box ([`agent_cylinder`]): its far end, its
/// near end and its radius.
fn cylinder_of_box(lo: Vec3, hi: Vec3) -> (Vec3, Vec3, f32) {
    let side = hi - lo;
    let axis = if side.z >= side.x && side.z >= side.y {
        2
    } else if side.x >= side.y {
        0
    } else {
        1
    };
    let middle = (lo + hi) * 0.5;
    let (mut far, mut near, mut across) = (middle, middle, side);
    far[axis] = hi[axis];
    near[axis] = lo[axis];
    across[axis] = 0.0;
    (far, near, across.length() * 0.5)
}

/// The agent's node sphere, which interface `0x20` slot 3 hands out by default
/// (`AniMesh.dll:0x1000f5c8`, worked out at `0x10009e0a`; docs/24, "Finding the ground"): over
/// the merged model's exterior nodes, each node's **own sphere** -- the one its level-0 slot
/// keeps, `+0x20` and `+0x2c`, through the node's matrix -- joined as the parts' spheres are. A
/// node with no level-0 slot is a point at its origin. Each node is asked with the request at
/// `0x10026688`, whose fourth word its static initialiser sets to 1 (`0x1000c7c5`), so slot 3
/// answers the node alone (`0x1000f3c5`), node 0 as well as any other; a hung part's own node 0
/// is not in the merged model (`0x1000a79d`).
///
/// Worked out once, at the rest pose, as the game works it out for every unit in play:
/// `0x10009510` runs at the attach and at each part's load, both at frame 0, and again only
/// after a part is taken out of the agent's list, which the designer alone asks of its own
/// project (`iron3d.dll:0x10053a50`, `0x10053df0`, `0x10054210`; docs/24, "Finding the
/// ground").
pub fn node_sphere(assembly: &mut Assembly, parts: &[Part]) -> (Vec3, f32) {
    let f = |v: [f64; 3]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
    let mut spheres = Vec::new();
    for part in parts {
        let Some(mesh) = assembly.mesh(&part.reference) else { continue };
        for (n, node) in mesh.mesh.nodes.iter().enumerate().skip(usize::from(part.host >= 0)) {
            if node.is_interior() {
                continue;
            }
            let at = part.pose.compose(&mesh.mesh.world_pose(n));
            let slot = node.slot_index[0];
            let sphere = match mesh.mesh.slots.get(usize::from(slot)).filter(|_| slot != NO_SLOT) {
                None => (f(at.translation), 0.0),
                Some(s) => {
                    let [x, y, z, r] = s.sphere;
                    (f(at.apply([x, y, z].map(f64::from))), r)
                }
            };
            spheres.push(sphere);
        }
    }
    join_spheres(&spheres)
}

fn read_member(assembly: &mut Assembly, library: &str, member: &str) -> Result<Vec<u8>> {
    let archive = assembly.archive(library).with_context(|| format!("no archive {library}"))?;
    Ok(archive.read_name(member)?.to_vec())
}

pub(crate) fn controller(assembly: &mut Assembly, record: &str) -> Result<Option<Controller>> {
    // A building's FORT record names its controller through a mesh-less slot, as its mesh.
    let Some(slot) = assembly.library.record_slot(assembly.library.get(record), "ctl", 0) else {
        return Ok(None);
    };
    let data = read_member(assembly, &slot.library, &slot.member)?;
    Ok(Some(control::parse(&data, &slot.member)?))
}

/// A chassis's control points, which place its contacts: the feet (docs/24).
pub(crate) fn control_points(assembly: &mut Assembly, record: &str) -> Result<Vec<ControlPoint>> {
    let slot = assembly.library.get(record).and_then(|r| r.slot_with_suffix("cpt")).cloned();
    let Some(slot) = slot else { return Ok(Vec::new()) };
    Ok(cpt::parse(&read_member(assembly, &slot.library, &slot.member)?, &slot.member)?)
}

/// Whether a placed unit's Type carries the robot's bit, which both holds on the node sphere's
/// radius ask (`MBehaviour` `+0xafc` through interface `0x10` slot 14, `Control.dll:0x1001a55a`,
/// `0x1001df88`).
fn is_robot(placed: &parkan_formats::mission::Object) -> bool {
    placed.property("Type").is_some_and(|p| {
        let word = match p.value {
            Value::Int(v) => v as u32,
            Value::Float(v) => v as u32,
        };
        word & TYPE_ROBOT != 0
    })
}

/// Give `walker` the spheres the ground contact holds its body by, and answer with both: the
/// agent's sphere from its parts' header spheres ([`agent_sphere`]) -- the chassis's, the turret's
/// and each gun's -- whose radius it uses (`Control.dll:0x1001a487`), about the centre of the node
/// sphere ([`node_sphere`], `0x1001a518`; docs/24, "Finding the ground").
pub(crate) fn hold_by_spheres(
    assembly: &mut Assembly,
    parts: &[Part],
    placed: &parkan_formats::mission::Object,
    walker: &mut Walker,
) -> ((Vec3, f32), (Vec3, f32)) {
    let joined = agent_sphere(assembly, parts);
    let bound = node_sphere(assembly, parts);
    if let Some((_, radius)) = joined {
        walker.set_body_sphere(bound.0, radius, up_bound(bound.1, is_robot(placed)));
    }
    (joined.unwrap_or((Vec3::ZERO, 0.0)), bound)
}

/// A chassis record's size class: `R_H_02`'s letter after `R_` (`Behavior.dll:0x1000cee0`), t
/// 1, l or h 2, m 3, b 4, and 0 for anything else.
pub fn chassis_size(record: &str) -> u8 {
    match record.as_bytes().get(2).map(u8::to_ascii_lowercase) {
        Some(b't') => 1,
        Some(b'l' | b'h') => 2,
        Some(b'm') => 3,
        Some(b'b') => 4,
        _ => 0,
    }
}

/// What a unit is and carries, as the HUD shows it (docs/35-hud/, "The target panel and the
/// player's own unit").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Designation {
    /// 1–4, or 0 unknown.
    pub size_class: u8,
    /// Its chassis profile's `ChassisType`: 1 flying, 2 walking, 3 wheeled, 4 tracked; 0
    /// unknown.
    pub chassis_type: u8,
    /// A battery with a capacity.
    pub battery: bool,
    /// A battery whose capacity is below 0, the unlimited one the Small Tower chassis `R_B_06`
    /// carries unslotted. The device manager's id 2 answers the first such capacity, which is 0
    /// or less (`Control.dll:0x1002b519`-`0x1002b524`, stored at `0x1002b98c`); every other
    /// unit it answers the sum of its capacities when that is above 0, or not at all. A robot
    /// that answers 0 or less is a *Tiny Tower* ([`Designation::tiny_tower`]).
    pub negative_battery: bool,
    /// Both a fight shield and a deflector, as its target's shield asks.
    pub shielded: bool,
    pub repair: bool,
    pub detection_shield: bool,
}

/// The bit every robot's Type carries (`iron3d.dll:0x10075e0b`).
pub const TYPE_ROBOT: u32 = 0x0100_0000;

impl Designation {
    /// Whether a unit of `type_word` so designed is a *Tiny Tower*: a robot whose device
    /// manager answers its id 2 with 0 or less (`iron3d.dll:0x10075e17`-`0x10075e40`), which
    /// only a battery of negative capacity makes it do. *Measured*: 17 of the 374 robot
    /// designs under `UNITS`, every one on `R_B_06`, and 28 of the 267 robots the missions
    /// place (docs/35, "Name and status").
    pub fn tiny_tower(&self, type_word: u32) -> bool {
        type_word & TYPE_ROBOT == TYPE_ROBOT && self.negative_battery
    }
}

/// A placed object's designation: its size class and chassis type from its chassis part, the
/// one hanging from nothing, and its equipment from every part's controller. `profiles` is
/// `behpsp.res`.
pub fn designation(
    assembly: &mut Assembly,
    profiles: Option<&parkan_formats::nres::Archive>,
    kind: u32,
    path: &str,
) -> Designation {
    let mut out = Designation::default();
    let mut deflector = false;
    for record in assembly.records(path) {
        let Some(c) = controller(assembly, &record).ok().flatten() else { continue };
        for k in &c.components {
            match k.type_id {
                control::BATTERY_TYPE if k.values[control::BATTERY_CAPACITY] > 0.0 => out.battery = true,
                control::BATTERY_TYPE if k.values[control::BATTERY_CAPACITY] < 0.0 => {
                    out.negative_battery = true;
                }
                control::FIGHT_SHIELD_TYPE => out.shielded = true,
                control::REPAIR_TYPE => out.repair = true,
                control::DETECT_SHIELD_TYPE => out.detection_shield = true,
                control::DEFLECTOR_TYPE => deflector = true,
                _ => {}
            }
        }
    }
    out.shielded &= deflector;
    let parts = assembly.parts(kind, path);
    let Some(chassis) = parts.iter().find(|p| p.host == -1) else { return out };
    let chassis_type = assembly
        .library
        .get(&chassis.record)
        .and_then(|r| r.slot_with_suffix("var"))
        .and_then(|slot| profiles?.read_name(&slot.member).ok())
        .and_then(|data| parkan_formats::profiles::parse(data, "var").ok())
        .and_then(|vars| vars.into_iter().find(|v| v.name == parkan_formats::profiles::CHASSIS_TYPE))
        .map_or(0, |v| v.value.clamp(0.0, 255.0) as u8);
    Designation { size_class: chassis_size(&chassis.record), chassis_type, ..out }
}

/// A list of machines, each with the target it is, by that target: [`crate::play::Play::robots`],
/// and [`crate::play::Play::emplacements`].
pub trait ByTarget {
    /// Target `t`'s machine, if it is on the list.
    fn of(&self, t: usize) -> Option<&Robot>;
    fn of_mut(&mut self, t: usize) -> Option<&mut Robot>;
    /// Where on the list it is.
    fn at(&self, t: usize) -> Option<usize>;
}

impl ByTarget for [(usize, Robot)] {
    fn of(&self, t: usize) -> Option<&Robot> {
        self.iter().find(|(rt, _)| *rt == t).map(|(_, robot)| robot)
    }

    fn of_mut(&mut self, t: usize) -> Option<&mut Robot> {
        self.iter_mut().find(|(rt, _)| *rt == t).map(|(_, robot)| robot)
    }

    fn at(&self, t: usize) -> Option<usize> {
        self.iter().position(|(rt, _)| *rt == t)
    }
}

impl Robot {
    /// `order` given to replace the unit's list, and kept as its own if the running task lets it in
    /// ([`parkan_sim::behaviour::Behaviour::admits`]); whether it did.
    pub fn take_order(&mut self, order: parkan_sim::orders::Order) -> bool {
        let taken = self.behaviour.order(&order);
        if taken {
            self.order = Some(order);
        }
        taken
    }

    /// Mission object `object` as a robot, if its chassis has a controller and one of the
    /// parts on it is a turret: a part whose controller has a camera (the hero's) or a
    /// turret component.
    pub fn load(assembly: &mut Assembly, mission: &Mission, object: usize) -> Result<Option<Robot>> {
        let Some(placed) = mission.objects.get(object) else { return Ok(None) };
        Self::load_placed(assembly, placed, object)
    }

    /// Placed object `placed`, numbered `object`, as a robot.
    pub fn load_placed(
        assembly: &mut Assembly,
        placed: &parkan_formats::mission::Object,
        object: usize,
    ) -> Result<Option<Robot>> {
        let parts: Vec<Part> = assembly.parts(placed.kind, &placed.path);
        let Some(chassis_part) = parts.iter().find(|p| p.host == -1).cloned() else { return Ok(None) };
        let Some(chassis) = assembly.mesh(&chassis_part.reference) else { return Ok(None) };
        let chassis_ctl = match controller(assembly, &chassis_part.record)? {
            Some(c) => c,
            // A building's frame is no machine: it stands on one still state, and its own
            // controller's doors and pod are the building's (docs/24, "Walking into a
            // building"). What it carries on a turret aims and fires as a unit's does.
            None if placed.kind == parkan_formats::mission::KIND_BUILDING => Controller {
                states: vec![control::State::default()],
                costs: vec![0.0],
                ..Controller::default()
            },
            None => return Ok(None),
        };

        let mut turret = None;
        for part in parts.iter().filter(|p| p.host == 0) {
            if let Some(c) = controller(assembly, &part.record)? {
                let camera = c.components.iter().any(|k| k.type_id == CAMERA_TYPE);
                let aims = c.components.iter().any(|k| k.type_id == TURRET_TYPE);
                if camera || (aims && turret.is_none()) {
                    turret = Some((part.clone(), c));
                    if camera {
                        break;
                    }
                }
            }
        }
        // An animal carries no turret part: its one controller holds the turret and the gun,
        // on its own mesh (docs/34, "The medusas"). Its channels pose that mesh as a turret
        // part's do theirs: each channel's node on its own segment, the rest of the body
        // playing its states ([`Robot::chassis_pose`]).
        let turret = turret.or_else(|| {
            chassis_ctl
                .components
                .iter()
                .any(|k| k.type_id == TURRET_TYPE)
                .then(|| (chassis_part.clone(), chassis_ctl.clone()))
        });
        let Some((turret_part, turret_ctl)) = turret else { return Ok(None) };
        let mut robot_parts = Vec::new();
        let (mut chassis_index, mut turret_index) = (0, 0);
        for part in &parts {
            let Some(mesh) = assembly.mesh(&part.reference) else { continue };
            if part.host == -1 && part.record == chassis_part.record {
                chassis_index = robot_parts.len();
            }
            if part.record == turret_part.record
                && part.host == turret_part.host
                && part.node == turret_part.node
            {
                turret_index = robot_parts.len();
            }
            robot_parts.push(RobotPart {
                record: part.record.clone(),
                mesh,
                host: part.host,
                node: part.node,
            });
        }
        let turret_mesh = assembly.mesh(&turret_part.reference).context("the turret mesh does not load")?;
        let points = match assembly
            .library
            .get(&turret_part.record)
            .and_then(|r| r.slot_with_suffix("cpt"))
            .cloned()
        {
            Some(slot) => cpt::parse(&read_member(assembly, &slot.library, &slot.member)?, "cpt")?,
            None => Vec::new(),
        };
        let rig = Rig::new(&turret_ctl);
        let point = |i: i32| usize::try_from(i).ok().and_then(|i| points.get(i)).cloned();
        let camera =
            rig.camera.map(|c| rig.channels[c]).and_then(|c| Some((point(c.origin)?, point(c.point)?)));

        let feet = control_points(assembly, &chassis_part.record)?;
        let position = Vec3::from_array(placed.position);
        let chassis_devices = devices(&chassis_ctl);
        let turret_devices = devices(&turret_ctl);
        let mut walker = Walker::new(chassis_ctl, &chassis.mesh, &feet, position, placed.rotation);
        let heft = Heft::weigh(assembly, &placed.path, &robot_parts, chassis_index);
        if placed.kind != parkan_formats::mission::KIND_BUILDING {
            let (e, r) = heft.factors(chassis_index, |_, _| (1.0, false));
            walker.limits = Limits::live(&walker.controller, e, r, GROUND_FACTOR);
        }

        // Only one radar counts: a fitted radar part takes over the turret's radar slot
        // (docs/25-sensors/, "A scan is a sphere, a falloff and three tests").
        let mut radar = None;
        for record in assembly.records(&placed.path) {
            let Some(c) = controller(assembly, &record).ok().flatten() else { continue };
            if let Some(r) = c.components.iter().find(|k| k.type_id == RADAR_TYPE)
                && (radar.is_none() || !record.eq_ignore_ascii_case(&turret_part.record))
            {
                radar = Some(Radar::new(
                    r.values[RADAR_RANGE],
                    r.values[RADAR_PERIOD],
                    [r.values[0], r.values[1], r.values[2]],
                ));
            }
        }
        let radar = radar.unwrap_or_else(|| Radar::new(NO_RADAR_RANGE, NO_RADAR_PERIOD_MS, [0.0; 3]));
        let slot = |c: &Controller| c.components.iter().find(|k| k.type_id == RADAR_TYPE).map(|k| k.node);
        let radar_node = match slot(&turret_ctl) {
            Some(n) => usize::try_from(n).ok().map(|n| (turret_index, n)),
            None => {
                slot(&walker.controller).and_then(|n| usize::try_from(n).ok()).map(|n| (chassis_index, n))
            }
        };

        let (collision, bound) = hold_by_spheres(assembly, &parts, placed, &mut walker);
        let cylinder = agent_cylinder(assembly, &parts).map_or(0.0, |(_, _, radius)| radius);
        let pair = (bound.0, solid::pair_radius(bound.1, is_robot(placed)));
        let power = (placed.kind == parkan_formats::mission::KIND_UNIT)
            .then(|| crate::power::Power::load(assembly, placed.kind, &placed.path))
            .flatten();
        let size_class = chassis_size(&chassis_part.record);
        let flyer = assembly
            .library
            .get(&chassis_part.record)
            .and_then(|r| r.slot_with_suffix("var"))
            .is_some_and(|v| v.member.eq_ignore_ascii_case(FLYING_PROFILE));
        Ok(Some(Robot {
            object,
            flyer,
            wizard: Wizard::default(),
            driven: false,
            trail: Trail::default(),
            walk_done: true,
            walk_running_out: true,
            task_takt_ms: None,
            walk_refused: false,
            walk: None,
            walking_out: false,
            walk_parked: None,
            auto_driver: 0,
            sensors_taken: false,
            behaviour: Behaviour::new((object as u32).wrapping_mul(2_654_435_761)),
            repair_on: false,
            next_shot_ms: Vec::new(),
            fire_target: None,
            fire_part: None,
            gun_parts: Vec::new(),
            gun_nodes: Vec::new(),
            beam: None,
            size_class,
            order: None,
            parts: robot_parts,
            chassis_part: chassis_index,
            turret_part: turret_index,
            walker,
            rig,
            chassis,
            turret: turret_mesh,
            socket: usize::try_from(turret_part.node).unwrap_or(0),
            camera,
            turret_controller: turret_ctl,
            points,
            guns: Vec::new(),
            rounds: Vec::new(),
            radar,
            radar_node,
            power,
            collision,
            bound,
            cylinder,
            pair,
            target_point: None,
            velocity: Vec3::ZERO,
            time_ms: 0.0,
            ground_damage: GroundDamage::default(),
            chassis_devices,
            turret_devices,
            heft,
            zoom: crate::camera::Zoom::default(),
        }))
    }

    /// Where the boarding test reads the turret's life (see [`turret_life_node`]): a part and
    /// a node of it, `None` for a unit with no class-1 component, which the test refuses.
    pub fn turret_life(&self) -> Option<(usize, usize)> {
        let socket = self
            .parts
            .get(self.turret_part)
            .and_then(|p| Some((usize::try_from(p.host).ok()?, usize::try_from(p.node).ok()?)));
        turret_life_node(
            &self.walker.controller,
            self.chassis_part,
            &self.turret_controller,
            self.turret_part,
            socket,
        )
    }

    /// The part whose research code names gun `i` in the weapons list (docs/35, "The weapons
    /// list"): the device's own part, the id it keeps at `+8` (`Control.dll:0x1002d7a5`) — a gun
    /// fitted as a part of its own, or else the part whose controller carries the gun, the
    /// turret's or an animal's chassis's. A clip fitted to a gun keeps the gun's id, since its
    /// re-parse (`0x1002d890`) leaves `+8` alone.
    pub fn gun_part(&self, i: usize) -> usize {
        match self.gun_parts.get(i) {
            Some(Some(g)) => g.part,
            _ => self.turret_part,
        }
    }

    /// The live limits again (`0x1000fca0`), from each node's life: `life(part, node)` is its
    /// life over its maximum and whether it is gone. The game recomputes them the tick after a
    /// node is damaged and when one reaches or leaves its last stage; the same figures come of
    /// running it every tick.
    pub fn relimit(&mut self, life: impl Fn(usize, usize) -> (f32, bool)) {
        if self.heft.payload == 0.0 && self.heft.engines.is_empty() {
            return;
        }
        let (e, r) = self.heft.factors(self.chassis_part, life);
        self.walker.limits = Limits::live(&self.walker.controller, e, r, GROUND_FACTOR);
    }

    /// Fit the turret's guns: each class-2 component, the round its record names
    /// loaded into `battle`. A gun whose round's frame +116 carries 4 starts selected;
    /// on the hero the rest start deselected (`World3D.dll:0x1000ed20`). The n-th gun's
    /// arm, the n-th class-24 component, is sent `0x21` if its gun starts selected and
    /// `0x22` if not (`0x1000ef4e`, `0x1000ef9e`): the cannon's and the laser's unfold
    /// from folded.
    ///
    /// Each gun is read from the record it ends up with, in the assembly at `path`: a clip fitted
    /// to it re-parses it whole (docs/29, "A fitted clip becomes the gun's magazine"), so its
    /// rounds are the clip's, and so is its shot group (`+0xc`, read off the record at each shot,
    /// `Control.dll:0x1002a23c`), which every shipped clip leaves at none.
    pub fn arm(&mut self, battle: &mut Battle, assembly: &mut Assembly, path: &str) {
        self.guns.clear();
        self.rounds.clear();
        self.gun_parts.clear();
        self.gun_nodes.clear();
        self.beam = None;
        let guns = crate::shields::slots(assembly, parkan_formats::mission::KIND_UNIT, path, &[GUN_TYPE]);
        let fitted = |part: usize, i: usize, own: &Component| {
            guns.iter().find(|g| (g.0, g.1) == (part, i)).map_or_else(|| own.clone(), |g| g.2.clone())
        };
        let components = self.turret_controller.components.clone();
        for (i, c) in components.iter().enumerate().filter(|(_, c)| c.type_id == GUN_TYPE) {
            let c = &fitted(self.turret_part, i, c);
            let mut gun = Gun::new(i, c, &self.turret_controller.channels);
            let kind = self.fit(&mut gun, c, battle, assembly);
            gun.selected = kind.is_some_and(|k| battle.kinds[k].frame_flags & STARTS_SELECTED != 0);
            if let Some(arm) = self.rig.arms.get_mut(self.guns.len()) {
                arm.send(if gun.selected { ARM_UNFOLD } else { ARM_FOLD });
            }
            self.guns.push(gun);
            self.rounds.push(kind);
            self.gun_parts.push(None);
            self.gun_nodes.push(usize::try_from(c.node).ok().map(|n| (self.turret_part, n)));
        }
        // The guns fitted as parts of their own: each part's controller's class-2 component.
        for p in 0..self.parts.len() {
            if p == self.chassis_part || p == self.turret_part {
                continue;
            }
            let record = self.parts[p].record.clone();
            let Some(ctl) = controller(assembly, &record).ok().flatten() else { continue };
            let points = assembly
                .library
                .get(&record)
                .and_then(|r| r.slot_with_suffix("cpt"))
                .cloned()
                .and_then(|slot| read_member(assembly, &slot.library, &slot.member).ok().map(|b| (b, slot)))
                .and_then(|(b, slot)| cpt::parse(&b, &slot.member).ok())
                .unwrap_or_default();
            for (i, c) in ctl.components.iter().enumerate().filter(|(_, c)| c.type_id == GUN_TYPE) {
                let c = &fitted(p, i, c);
                let mut gun = Gun::new(i, c, &ctl.channels);
                let kind = self.fit(&mut gun, c, battle, assembly);
                // STAND-IN: docs/29-weapons/evidence/firing.md#a-gun-is-ready-once-its-arm-is-out
                // -- a gun fitted as a part is not given a mount here, so it keeps the 1 its
                // constructor sets (`Control.dll:0x100295b3`), which is what a gun with no
                // follower keeps for good; its barrels' recoil is not played. In the game a
                // fitted part's own follower joins the turret's list (`0x10009120`), so all
                // but 19 of the 1034 shipped guns are mounted and lifted, and none of the 19
                // lobs (docs/29, "A gun with no follower is ready from birth"). The lobbed
                // lift a mount would give is applied below.
                gun.ready = true;
                gun.selected = true;
                self.guns.push(gun);
                self.rounds.push(kind);
                let (effects, starts, shot) = gun_part_effects(&ctl, c, &points);
                self.gun_parts.push(Some(GunPart {
                    part: p,
                    channels: ctl.channels.clone(),
                    points: points.clone(),
                    effects,
                    starts,
                    shot,
                    running: false,
                }));
                self.gun_nodes.push(usize::try_from(c.node).ok().map(|n| (p, n)));
            }
        }
        self.next_shot_ms = vec![0.0; self.guns.len()];
        self.mount_guns(assembly);
    }

    /// Which guns stand on the turret's list (`0x10027170`): over the parts in the order they load,
    /// the n-th follower takes the n-th gun or builder's beam, and what is left over none. *Measured*,
    /// 19 of the 1,034 guns of the shipped assemblies are left over (docs/29, "A gun with no
    /// follower is ready from birth"): the three animals' that have no follower at all, the gun in a
    /// builder's battle slot and a builder module's second beam.
    fn mount_guns(&mut self, assembly: &mut Assembly) {
        let (mut followers, mut guns) = (0, Vec::new());
        for p in 0..self.parts.len() {
            let loaded;
            let ctl = if p == self.turret_part {
                &self.turret_controller
            } else {
                let Some(ctl) = controller(assembly, &self.parts[p].record.clone()).ok().flatten() else {
                    continue;
                };
                loaded = ctl;
                &loaded
            };
            let beam = ctl.components.iter().find(|c| c.type_id == BUILDER_TYPE);
            let node = beam.and_then(|c| usize::try_from(c.node).ok());
            self.beam = self.beam.or(node.map(|n| (p, n)));
            followers += ctl.channels.iter().filter(|c| parkan_sim::turret::follower(c)).count();
            let kinds = ctl.components.iter().enumerate();
            guns.extend(
                kinds.filter(|(_, c)| [GUN_TYPE, BUILDER_TYPE].contains(&c.type_id)).map(|(i, _)| (p, i)),
            );
        }
        for i in 0..self.guns.len() {
            let own = (self.gun_part(i), self.guns[i].component);
            self.guns[i].linked = guns.iter().position(|&g| g == own).is_none_or(|n| n < followers);
        }
    }

    /// A gun's round loaded into `battle`, and what the gun keeps of it: its top speed,
    /// whether it falls (`0x100297ef`), and values 8-10 from it, its range and a guided
    /// round's cone and lock.
    fn fit(
        &self,
        gun: &mut Gun,
        c: &Component,
        battle: &mut Battle,
        assembly: &mut Assembly,
    ) -> Option<usize> {
        let kind = battle.round_kind(assembly, &c.resource.member);
        gun.round_speed = kind.map_or(0.0, |k| battle.combat.kinds[k].top_speed);
        let frame = controller(assembly, &c.resource.member).ok().flatten();
        gun.falls = frame.as_ref().is_some_and(|r| r.mode != 0);
        gun.round_flags = frame.as_ref().map_or(0, |r| r.flags);
        gun.round_damage = kind.map_or(0.0, |k| battle.combat.kinds[k].damage());
        if let Some(k) = kind.map(|k| &battle.combat.kinds[k]) {
            gun.link(TargetGate::new(k.range, k.seeker.map(|s| (s.cone, s.reach, s.lock_ms))));
        }
        kind
    }

    /// Hand the turret's guns `target` (`iron3d.dll:0x10091a80`): the turret is in
    /// `CIS_MANUALCONTROL`, so only its guided guns take it (`Control.dll:0x10028164`), and
    /// every gun's lock starts again.
    pub fn relink(&mut self, target: Option<usize>) {
        self.fire_part = None;
        for g in &mut self.guns {
            g.relink(if g.gate.guided() { target } else { None });
        }
    }

    /// Have the unit's machine and its guns round their steps as the game's clock does, the
    /// computer having been on for `uptime_ms` as the unit's own time stood at 0 ([`Uptime`]).
    pub fn on_for(&mut self, uptime_ms: f64) {
        if self.walker.uptime.is_fresh() {
            self.walker.uptime = Uptime::new(uptime_ms);
        }
        for gun in &mut self.guns {
            gun.uptime = self.walker.uptime;
        }
    }

    /// The fight module's own hand-over (`Control.dll:0x100280d0`, `0x10028130`): every gun on the
    /// turret's list takes the turret's `target` and starts its lock again, but an unguided one on a
    /// turret still in `CIS_MANUALCONTROL` is given none (`0x10028164`). A unit's turret is out of that
    /// before its first target ([`Robot::reset_fight`]), so its unguided guns have their range gate from
    /// the first. A building's is not: nothing resets it once its turret is known, and the module hands
    /// a target over before it sets the state (`Behavior.dll:0x10024b1b`, `0x10024c51`), so its unguided
    /// guns get theirs with the second target, or with another part of the first.
    pub fn relink_for_fight(&mut self, target: Option<usize>) {
        let tracing = self.rig.tracing;
        for g in &mut self.guns {
            g.relink(target.filter(|_| tracing || g.gate.guided()));
        }
    }

    /// The fight module's reset (`Behavior.dll:0x10025070`): the turret handed no target, so it looks
    /// ahead until a pass finds it one, and put in `CIS_POINTTRACE`. The behaviour's mode set ends in it
    /// wherever it leaves the unit its fight (`0x10006fea`-`0x10007004`): as the unit's record is bound
    /// (`iron3d.dll:0x10074d8d`, every unit in single play), as the player lets it go or takes it at
    /// auto-driver level 2, all three through the Wizard's words (`Wizard.dll:0x100020d3`). So does a
    /// shutdown's start (`0x10031b51`). A turret with no gun is passed over (`0x100250ef`).
    pub fn reset_fight(&mut self) {
        self.fire_target = None;
        self.fire_part = None;
        self.target_point = None;
        self.guns.iter_mut().for_each(|g| g.relink(None));
        self.rig.tracing |= !self.guns.is_empty();
        self.rig.rest();
    }

    /// The first half of a tick: game time moves on, the machine's steps due by then run,
    /// and the turret takes the step's strafe offset.
    pub fn advance(&mut self, dt_ms: f64, ground: &Ground) {
        let seen = self.time_ms;
        self.time_ms += dt_ms;
        self.walk(seen, ground);
        self.rig.strafe = self.walker.strafe_offset(self.time_ms);
        // `Control.dll:0x10005b13`: while the turret lock holds, the control takt aims the
        // turret from the lead, so it keeps its heading as the hull comes round under it.
        let body = &self.walker.body;
        if body.turret_lock && !body.turn_pending {
            self.rig.aim[0] = parkan_sim::motion::led_aim(body, self.walker.phase(self.time_ms));
        }
    }

    /// The second half of a tick: the turret's takt (its channels, the arms, and each
    /// mount's gun's ready byte), then the guns. Returns the rounds that left, by gun.
    pub fn takt(&mut self, dt_ms: f64) -> Vec<(usize, Shot)> {
        if self.guns.iter().any(|g| g.falls)
            && let Some(up) = self.rig.yaw.and_then(|c| usize::try_from(self.rig.channels[c].origin).ok())
            && let Some((_, direction)) = self.point(up)
        {
            self.rig.center_up = direction.z;
        }
        self.rig.update((dt_ms / 1000.0) as f32, &mut self.guns);
        // What each gun's gate sees: the unit, its barrel point's direction, its target.
        let sights: Vec<Sight> = (0..self.guns.len())
            .map(|i| Sight {
                unit: self.walker.body.position,
                barrel: self.gun_muzzle(i, self.guns[i].current).map_or(Vec3::Y, |m| m.1),
                target: self.guns[i].target.and(self.target_point),
            })
            .collect();
        let mut shots = Vec::new();
        let traced = self.rig.traced;
        for (i, (g, sight)) in self.guns.iter_mut().zip(sights).enumerate() {
            g.sight = sight;
            if self.gun_parts.get(i).is_some_and(Option::is_some) {
                // A part's gun brings its own follower, so the turret's takt runs the same
                // mount step over it: ready while the point its turret traces lies within the
                // round's lower arc, and its round leaves on that arc
                // (docs/29, "A gun with no follower is ready from birth").
                g.ready = !g.falls
                    || traced.is_none_or(|to| {
                        parkan_sim::turret::lobbed_launch(g.round_speed, parkan_sim::turret::GRAVITY, to)
                            .is_some()
                    });
            }
            // The capacitor fills on the power tick alone, from the batteries: a unit's own
            // (`Play::tick_power`), a building's its site's (`Play::tick_economy`).
            shots.extend(g.tick(self.time_ms).into_iter().map(|s| (i, s)));
            if self.gun_parts.get(i).is_some_and(Option::is_some) {
                continue;
            }
            for b in &g.barrels {
                if let Some(v) = self.rig.values.get_mut(b.channel) {
                    *v = b.value(self.time_ms);
                }
            }
        }
        shots
    }

    /// The engines' share of their power figure now (`Control.dll:0x100265c0`, docs/24, "The
    /// engine factor is the state's"): the largest component of the machine's velocity over the
    /// largest of its top speed, times the current state's factor, which is 0 on every state of
    /// the hero's chassis.
    pub fn engine_share(&self) -> f32 {
        let w = &self.walker;
        let largest = |v: [f32; 3]| v.iter().fold(0.0_f32, |m, x| m.max(x.abs()));
        let top = largest(w.controller.triples[TRIPLE_TOP_SPEED]);
        let factor = w.controller.states.get(w.machine.current).map_or(0.0, |s| s.engine);
        if top > 0.0 { largest(w.body.velocity) / top * factor } else { 0.0 }
    }

    /// The guns and the radar as their nodes stand, `alive` saying whether node `node` of part
    /// `part` still has life: a device whose node is destroyed does nothing (slot 2,
    /// `Control.dll:0x10021820`). A gun starts no stroke (`0x10029cc3`) and the radar answers
    /// no scan (`0x10024390`, docs/25).
    pub fn check_devices(&mut self, alive: impl Fn(usize, usize) -> bool) {
        for (g, node) in self.guns.iter_mut().zip(&self.gun_nodes) {
            g.broken = node.is_some_and(|(p, n)| !alive(p, n));
        }
        self.radar.broken = self.radar_node.is_some_and(|(p, n)| !alive(p, n));
    }

    /// The parts that move by themselves, at the current game time: each item's steps due,
    /// its channels played, and the turret's written into its channel values. `alive`
    /// says whether node `node` of part `part` still has life (slot 2, `0x10021820`).
    pub fn turn_devices(&mut self, alive: impl Fn(usize, usize) -> bool) {
        let body = &self.walker.body;
        // The contacts are the chassis's, and so are the control points their gaps are keyed
        // by; *measured*, all 24 devices with byte 0 = 1 sit on a chassis, a wheel's or a belt's
        // suspension each (docs/28, "A wheel rides its contact's gap").
        let motion = Motion {
            spin: body.spin,
            lean: std::array::from_fn(|k| match self.walker.controller.triples[TRIPLE_LEAN][k] {
                0.0 => 0.0,
                most => body.lean[k] / most,
            }),
            velocity: body.velocity,
            top: self.walker.controller.triples[TRIPLE_TOP_SPEED],
            gaps: &self.walker.gaps,
        };
        let node = |c: &Controller, d: &Item| usize::try_from(c.components[d.component].node).ok();
        for d in &mut self.chassis_devices {
            let live = node(&self.walker.controller, d).is_none_or(|n| alive(self.chassis_part, n));
            d.tick(self.time_ms, &motion, live);
        }
        let motion = Motion { gaps: &[], ..motion };
        for d in &mut self.turret_devices {
            let live = node(&self.turret_controller, d).is_none_or(|n| alive(self.turret_part, n));
            d.tick(self.time_ms, &motion, live);
            for (&e, &v) in d.entries.iter().zip(&d.now) {
                if let Some(value) = self.rig.values.get_mut(e) {
                    *value = v;
                }
            }
        }
    }

    /// The animation value of node `node` of part `part`, `IAnimation` slot 9's: what the device
    /// or the barrel of a built-in gun that plays it last gave it.
    pub fn node_value(&self, part: usize, node: usize) -> Option<f32> {
        let of = |devices: &[Item]| {
            devices
                .iter()
                .flat_map(|d| d.channels.iter().zip(&d.now))
                .find(|(c, _)| c.node == node as i32)
                .map(|(_, &v)| v)
        };
        let devices = if part == self.chassis_part { of(&self.chassis_devices) } else { None };
        let devices =
            devices.or_else(|| (part == self.turret_part).then(|| of(&self.turret_devices)).flatten());
        devices.or_else(|| {
            let built_in =
                |g: &usize| part == self.turret_part && matches!(self.gun_parts.get(*g), Some(None));
            (0..self.guns.len()).filter(built_in).flat_map(|g| &self.guns[g].barrels).find_map(|b| {
                let channel = self.turret_controller.channels.get(b.channel)?;
                (channel.node == node as i32).then(|| b.value(self.time_ms))
            })
        })
    }

    /// The records of gun `g`'s shot group, where the gun is built into the turret's controller:
    /// each its action, v4 and v5.
    pub fn built_in_shot(&self, g: usize) -> Vec<(i32, i32, i32)> {
        let guns = self.turret_controller.components.iter().filter(|c| c.type_id == GUN_TYPE);
        let Some(group) = guns.map(|c| c.group).nth(g).filter(|&group| group >= 0) else {
            return Vec::new();
        };
        control::run_group(&self.turret_controller.group_at(group), &[false; control::CONDITIONS])
            .into_iter()
            .map(|r| (r.action(), r.values[4], r.values[5]))
            .collect()
    }

    /// The frame a chassis node plays where one of its devices drives it: the first driven
    /// channel on that node that has frames.
    pub fn device_frame(&self, node: usize) -> Option<f32> {
        self.chassis_devices
            .iter()
            .flat_map(|d| d.channels.iter().zip(&d.now))
            .find(|(c, _)| c.node == node as i32 && c.flags & CHANNEL_UNDRIVEN == 0 && c.first >= 0.0)
            .map(|(c, &v)| c.frame(v))
    }

    /// Where the material of node `node` of part `part` stands, 0..1, when a device plays it
    /// instead of posing the node: the first `CHANNEL_MATERIAL` channel on that node.
    ///
    /// A tracked chassis's belt is the only thing that carries it. The channel spans no
    /// frames and its device is the skid-steering one, so the value runs with the track's
    /// own speed and holds where it is while the unit stands (docs/28-chassis/, "The belt
    /// is a material a channel plays").
    pub fn material_phase(&self, part: usize, node: usize) -> Option<f32> {
        let devices = if part == self.chassis_part {
            &self.chassis_devices
        } else if part == self.turret_part {
            &self.turret_devices
        } else {
            return None;
        };
        devices
            .iter()
            .flat_map(|d| d.channels.iter().zip(&d.now))
            .find(|(c, _)| c.node == node as i32 && c.flags & control::CHANNEL_MATERIAL != 0)
            .map(|(_, &v)| v)
    }

    /// Run the machine's steps due by now one at a time, handing the camera each step's
    /// jolt: (previous − current velocity) ÷ the step in seconds, the velocity from the
    /// poses either side of the step (`Control.dll:0x1000c6e7`, docs/30, "The camera shake").
    fn walk(&mut self, mut seen: f64, ground: &Ground) {
        let w = &mut self.walker;
        for _ in 0..MAX_STEPS {
            if w.controller.states.is_empty() || self.time_ms < w.machine.clock_ms {
                break;
            }
            let due = w.machine.clock_ms;
            if self.driven {
                // The machine's tick runs the Wizard's takt before every plan, at the step's own
                // time (`Control.dll:0x1000c2d5`), with the hull as it was last posed, at the last
                // frame's end or the last step's start (`0x10005a85`). Its dt is the length of the
                // step last begun, property 101 (`0x1000e1d4`), not the frame's (docs/24, "A driven
                // machine's step").
                let turn = w.drawn_turn(seen);
                let (step_ms, rate) = (w.machine.step_ms, w.limits.turn[2].abs());
                w.drive = Some(self.wizard.takt(due, w.body.position, turn, step_ms, rate));
                seen = due;
            }
            w.run(due, ground);
            let step = (w.machine.step_ms / 1000.0) as f32;
            if step > 0.0 {
                let velocity = w.travel / step;
                self.rig.shake.jolt((self.velocity - velocity) / step, w.machine.step_start_ms / 1000.0);
                self.velocity = velocity;
            }
        }
        w.run(self.time_ms, ground);
    }

    /// The end of a tick, once the collision pass has pushed the machine: its ground contact
    /// ([`parkan_sim::machine::Walker::contact`]), with the frame's own length.
    pub fn contact(&mut self, dt_ms: f64, ground: &Ground) {
        self.walker.contact(self.time_ms, (dt_ms / 1000.0) as f32, ground);
    }

    /// The robot's world velocity.
    pub fn world_velocity(&self) -> Vec3 {
        self.walker.body.to_world(Vec3::from_array(self.walker.body.velocity))
    }

    /// A turret control point in the world: its position and direction.
    pub fn point(&self, index: usize) -> Option<(Vec3, Vec3)> {
        let p = self.points.get(index)?;
        let (position, _) = self.walker.drawn(self.time_ms);
        let heading = self.walker.drawn_turn(self.time_ms);
        let pose = self.turret_node(&self.mount(), usize::try_from(p.nodes().0).ok()?);
        let f = |v: [f64; 3]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
        let at = f(pose.apply(p.position.map(f64::from)));
        let dir = f(rotate(pose.rotation, p.direction.map(f64::from)));
        Some((position + heading * at, heading * dir))
    }

    /// The lowest the turret's sight can look, radians above the horizontal (negative below):
    /// its pitch channel at either end of its span. `None` without a sight or a pitch channel.
    pub fn lowest_sight(&mut self) -> Option<f32> {
        let c = self.rig.pitch?;
        let now = self.rig.values[c];
        let mut lowest = None::<f32>;
        for end in [0.0, 1.0] {
            self.rig.values[c] = end;
            if let Some((_, d)) = self.sight() {
                let rise = d.z.atan2(d.truncate().length());
                lowest = Some(lowest.map_or(rise, |l| l.min(rise)));
            }
        }
        self.rig.values[c] = now;
        lowest
    }

    /// The sight a turret hands its guns (`0x10028130`): the yaw channel's second point
    /// and the pitch channel's point, `TurretCenter` and `TargetDirect`.
    pub fn sight(&self) -> Option<(Vec3, Vec3)> {
        let ch = |c: Option<usize>| c.and_then(|c| self.rig.channels.get(c));
        let origin = self.point(usize::try_from(ch(self.rig.yaw)?.origin).ok()?)?.0;
        let direction = self.point(usize::try_from(ch(self.rig.pitch)?.point).ok()?)?.1;
        Some((origin, direction))
    }

    /// A barrel's muzzle (`0x1002a302`): its channel's control point, in the world.
    pub fn muzzle(&self, channel: usize) -> Option<(Vec3, Vec3)> {
        self.point(usize::try_from(self.rig.channels.get(channel)?.point).ok()?)
    }

    /// The direction a lobbed round of gun `gun`, fitted as a part, leaves its muzzle at to land
    /// on the point its turret traces: the lower arc from the muzzle at its round's speed. `None`
    /// for any other gun, for no traced point, or out of the round's reach.
    pub fn lobbed_launch(&self, gun: usize, muzzle: Vec3) -> Option<Vec3> {
        let g = self.guns.get(gun).filter(|g| g.falls)?;
        self.gun_parts.get(gun)?.as_ref()?;
        let target = self.target_point?;
        self.rig.traced?;
        parkan_sim::turret::lobbed_launch(g.round_speed, parkan_sim::turret::GRAVITY, target - muzzle)
    }

    /// Barrel `barrel` of gun `gun`'s muzzle in the world: a turret gun's through the
    /// turret's channels, a fitted gun's through its own part's control point.
    pub fn gun_muzzle(&self, gun: usize, barrel: usize) -> Option<(Vec3, Vec3)> {
        let barrel = self.guns.get(gun)?.barrels.get(barrel)?;
        let Some(Some(fitted)) = self.gun_parts.get(gun) else { return self.muzzle(barrel.channel) };
        self.fitted_point(gun, usize::try_from(fitted.channels.get(barrel.channel)?.point).ok()?)
    }

    /// Control point `i` of fitted gun `gun`'s own part in the world, as its node is posed now:
    /// where it is and its direction.
    pub fn fitted_point(&self, gun: usize, i: usize) -> Option<(Vec3, Vec3)> {
        let Some(Some(fitted)) = self.gun_parts.get(gun) else { return None };
        let point = fitted.points.get(i)?;
        let (position, _) = self.walker.drawn(self.time_ms);
        let heading = self.walker.drawn_turn(self.time_ms);
        let pose = self.part_pose(fitted.part, usize::try_from(point.nodes().0).unwrap_or(0));
        let f = |v: [f64; 3]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
        let at = f(pose.apply(point.position.map(f64::from)));
        let dir = f(rotate(pose.rotation, point.direction.map(f64::from)));
        Some((position + heading * at, heading * dir))
    }

    /// The frame an effect of fitted gun `gun` hangs on now, or `None` where the gun's part does
    /// not carry what it names: its three control points', or its node's own origin and axis, as
    /// a building's ([`crate::building_fx::BuildingEffects::frame`]).
    pub fn fitted_frame(&self, gun: usize, on: On) -> Option<Frame> {
        match on {
            On::Points(points) => {
                let [a, b, c] = points.map(|i| self.fitted_point(gun, i));
                Some(Frame::from_points([a?, b?, c?]))
            }
            On::Node(node) => {
                let Some(Some(fitted)) = self.gun_parts.get(gun) else { return None };
                self.parts.get(fitted.part)?.mesh.mesh.nodes.get(node)?;
                let (position, _) = self.walker.drawn(self.time_ms);
                let heading = self.walker.drawn_turn(self.time_ms);
                let pose = self.part_pose(fitted.part, node);
                let f = |v: [f64; 3]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
                let axis = f(rotate(pose.rotation, [0.0, 1.0, 0.0]));
                Some(Frame::along(position + heading * f(pose.translation), heading * axis, 1.0))
            }
        }
    }

    /// The turret put in `CIS_POINTTRACE` on `point` (`0x10024c51`): its yaw and pitch
    /// targets set so the sight looks at it.
    ///
    /// The turret asks each channel for its first value + an angle ÷ its span
    /// ([`parkan_sim::turret::trace_values`], `0x100275e8`, `0x10027933`, the angle
    /// `0x10026e20`): the yaw's about `TurretCenter`'s direction from `TurretDirect` to the
    /// point, the pitch's the point's rise above the plane square to that direction through
    /// `TurretCenter`. Both points are the yaw channel's, taken as the turret stands before the
    /// step, and nothing else is fetched: the pitch channel's own point, which an animal's but a
    /// spider's lacks, is the sight's alone (`0x10027826`-`0x10027933`). It keeps the point itself
    /// as its target (`0x1002874d`), which no setter sees. The values asked are not held to the
    /// channels' ends, which only the step does.
    ///
    /// A spider's `TurretDirect` stands on its `TurretCenter`, so the first point cut square to
    /// the axis is nothing, which every build of `g_FastProc`'s normalise leaves nothing
    /// (`Ngi32.dll:0x100246b0`, `0x1001bd10`, `0x1001fdd0`, `0x1001d7b0`, `0x1001d7f0`): the
    /// angle is the acos of a zero dot, π/2, and positive, the cross being nothing. So its yaw
    /// is asked 0.5708 of a turn whatever the point, on a channel that poses nothing
    /// (docs/34-progression/, "How its gun aims").
    pub fn aim_at(&mut self, point: Vec3) {
        self.rig.tracing = true;
        let (Some(yc), Some(pc)) = (self.rig.yaw, self.rig.pitch) else { return };
        let (yaw, pitch) = (self.rig.channels[yc], self.rig.channels[pc]);
        let index = |i: i32| usize::try_from(i).ok();
        let (Some((centre, up)), Some((ahead, _))) =
            (index(yaw.origin).and_then(|i| self.point(i)), index(yaw.point).and_then(|i| self.point(i)))
        else {
            return;
        };
        self.rig.traced = Some(point - centre);
        self.rig.traced_x = Some(point.x);
        let wanted = parkan_sim::turret::trace_values(&yaw, &pitch, centre, up, ahead, point);
        for (axis, channel) in [yaw, pitch].into_iter().enumerate() {
            let v = wanted[axis];
            let v = if channel.flags & control::CHANNEL_WRAP != 0 {
                v.rem_euclid(1.0)
            } else {
                v.clamp(0.0, 1.0)
            };
            self.rig.aim[axis] = if self.rig.upright { 1.0 - v } else { v };
        }
        self.rig.wanted = Some(wanted);
    }

    /// A chassis node's pose in the unit's frame, the chassis playing its frames as the
    /// pose walk does ([`parkan_formats::mesh::Mesh::walk_pose`]), and then — on a node a
    /// `CONTACT_PLACE` contact carries — the tracked chassis's twelve belts, and a walker's
    /// feet in the states whose pose stands them up — turned to lie along the ground under
    /// it and put back where it stood ([`parkan_sim::machine::Walker::placed`],
    /// docs/28-chassis/, "The belt lies along the ground"; docs/24-motion/, "A walker's
    /// feet lie flat where the animation lays them"). The turn goes on the world side, so it
    /// does not reach the node's own children; every one of the twelve belts is a leaf.
    ///
    /// A turret component on the chassis's own controller, an animal's, is that controller's
    /// like any other: the part load gives each channel not flagged 4 its node's own segment
    /// (`Control.dll:0x1000903c` → `0x10009950`), which plays the channel's frame whatever
    /// state the rest of the body is in (docs/07, "A node can have its own segment").
    pub fn chassis_pose(&self, node: usize) -> Pose {
        let f = self.walker.frames(self.time_ms);
        let chassis = &self.chassis.mesh;
        let (a, b, w) = (f64::from(f.a), f64::from(f.b), f64::from(f.weight));
        let own = self.turret_part == self.chassis_part;
        let pose = chassis.world_pose_by(node, |n| {
            if let Some(frame) = self.device_frame(n).or_else(|| own.then(|| self.rig.frame_of(n)).flatten())
            {
                return chassis.pose_at(n, f64::from(frame));
            }
            chassis.walk_pose(n, a, b, w)
        });
        match self.walker.placed.iter().find(|&&(n, _)| n == node) {
            Some(&(_, turn)) => {
                let t = turn.to_array();
                let turn = [f64::from(t[3]), f64::from(t[0]), f64::from(t[1]), f64::from(t[2])];
                Pose { translation: pose.translation, rotation: multiply(turn, pose.rotation) }
            }
            None => pose,
        }
    }

    /// The collision sphere's centre in the world, through the mesh's matrix as the last tick,
    /// push or ground contact left it: the collision object asks for it as message 1 reaches the
    /// agent, before the machine's tick (`Control.dll:0x1001fec0`), and again after it, as message
    /// `0x1c` (`0x10020010`, both from `AniMesh.dll:0x10001410`-`0x1000145f`).
    pub fn collision_centre(&self) -> Vec3 {
        self.walker.drawn(self.time_ms).0 + self.walker.drawn_turn(self.time_ms) * self.collision.0
    }

    /// The node sphere's centre ([`Robot::bound`]) in the world.
    pub fn bound_centre(&self) -> Vec3 {
        self.walker.drawn(self.time_ms).0 + self.walker.drawn_turn(self.time_ms) * self.bound.0
    }

    /// The centre of the sphere the collision pair moves ([`Robot::pair`]), in the world.
    pub fn pair_centre(&self) -> Vec3 {
        self.walker.drawn(self.time_ms).0 + self.walker.drawn_turn(self.time_ms) * self.pair.0
    }

    /// A chassis node in the world: where it is and its second axis.
    pub fn chassis_point(&self, node: usize) -> (Vec3, Vec3) {
        let (position, _) = self.walker.drawn(self.time_ms);
        let heading = self.walker.drawn_turn(self.time_ms);
        let pose = self.chassis_pose(node);
        let f = |v: [f64; 3]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
        let at = f(pose.apply([0.0; 3]));
        let y = f(rotate(pose.rotation, [0.0, 1.0, 0.0]));
        (position + heading * at, heading * y)
    }

    /// The turret's pose in the unit's frame, with the chassis playing its frames.
    pub fn mount(&self) -> Pose {
        self.chassis_pose(self.socket).compose(&self.turret.mesh.root_pose().invert())
    }

    /// Node `node` of part `part` posed in the unit's frame: the chassis playing its frames,
    /// the turret its channels, and any other part hanging at rest on its host's node as
    /// the assembly mounts it.
    pub fn part_pose(&self, part: usize, node: usize) -> Pose {
        if part == self.chassis_part {
            return self.chassis_pose(node);
        }
        if part == self.turret_part {
            return self.turret_node(&self.mount(), node);
        }
        let Some(p) = self.parts.get(part) else { return parkan_formats::pose::IDENTITY };
        let own = p.mesh.mesh.world_pose(node);
        match (usize::try_from(p.host), usize::try_from(p.node)) {
            (Ok(host), Ok(socket)) if host < part => {
                self.part_pose(host, socket).compose(&p.mesh.mesh.root_pose().invert()).compose(&own)
            }
            _ => own,
        }
    }

    /// Where the robot is drawn now: its position and its hull's turn as a placement.
    pub fn placement(&self) -> Pose {
        let (position, _) = self.walker.drawn(self.time_ms);
        let q = self.walker.drawn_turn(self.time_ms);
        Pose {
            translation: position.to_array().map(f64::from),
            rotation: [q.w, q.x, q.y, q.z].map(f64::from),
        }
    }

    /// A turret node's pose in the unit's frame. A turret component on the chassis's own
    /// controller poses the chassis itself, its channels' nodes on their own segments and every
    /// other node playing the body's state ([`Robot::chassis_pose`]).
    ///
    /// A mounted turret's nodes play the body's state as well: the attach merges its mesh into
    /// the unit's, all but its root (`AniMesh.dll:0x1000a719`), and the pose walk gives every
    /// merged node that no channel took a segment for the state's two frames and weight
    /// (`0x10008cdd`–`0x10008d1d`, docs/07, "How the engine plays it"). It is what folds the
    /// Transformer's arms, whose 102 frames are its chassis's, and what keeps the hero's sight
    /// still: his torso turns 10° against each 10° his body yaws in its stride (docs/30, "The eye
    /// holds the heading while the body turns under it").
    pub fn turret_node(&self, mount: &Pose, node: usize) -> Pose {
        if self.turret_part == self.chassis_part {
            return self.chassis_pose(node);
        }
        let mesh = &self.turret.mesh;
        let f = self.walker.frames(self.time_ms);
        let (a, b, w) = (f64::from(f.a), f64::from(f.b), f64::from(f.weight));
        let local = |n: usize| match self.rig.frame_of(n) {
            Some(frame) => mesh.pose_at(n, f64::from(frame)),
            None if mesh.nodes[n].parent == NO_PARENT => mesh.local_pose(n),
            None => mesh.blended_pose(n, a, b, w),
        };
        mount.compose(&mesh.world_pose_by(node, local))
    }

    /// The way the camera looks in the unit's own frame: the first column of the placement the
    /// camera component writes into its camera object as property 0, the placement in its
    /// parent object (`Control.dll:0x10023879`, `0x10023896`; `Terrain.dll:0x1008aeae`), which
    /// the reticle's dot is placed by (`iron3d.dll:0x10042f20`, docs/35, "The reticle"): the
    /// eye's look, free look and all, turned back by the unit's own turn.
    pub fn look_in_frame(&self) -> Option<Vec3> {
        let eye = self.eye()?;
        Some(self.walker.drawn_turn(self.time_ms).inverse() * eye.forward)
    }

    /// The first-person eye (`Control.dll:0x100234c0`): `CameraCenter`'s position plus
    /// the shake, `TargetDirect`'s vector for the look and `CameraCenter`'s own vector
    /// for the up, turned by free look ([`view`]), with the field its zoom has reached.
    pub fn eye(&self) -> Option<Eye> {
        let (eye_point, look_point) = self.camera.as_ref()?;
        let (position, _) = self.walker.drawn(self.time_ms);
        let heading = self.walker.drawn_turn(self.time_ms);
        let mount = self.mount();
        let node = |p: &ControlPoint| usize::try_from(p.nodes().0).unwrap_or(0);
        let at = self.turret_node(&mount, node(eye_point));
        let look = self.turret_node(&mount, node(look_point));
        let f = |v: [f64; 3]| Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
        let eye = f(at.apply(eye_point.position.map(f64::from)));
        let forward = f(rotate(look.rotation, look_point.direction.map(f64::from)));
        let up = f(rotate(at.rotation, eye_point.direction.map(f64::from)));
        let (forward, up) = view(heading * forward, heading * up, self.rig.look);
        let values = self.rig.camera_values;
        Some(Eye {
            position: position + heading * eye + self.rig.shake.eye(self.time_ms / 1000.0),
            forward,
            up,
            fov_x: self.zoom.field(values[2]),
            near: values[0],
            far: values[1],
        })
    }
}

/// Where a unit's first class-1 component reads its life (`iron3d.dll:0x10076d30`, docs/39,
/// "Boarding"): the part and the node it names, given the chassis's controller and the turret
/// part's, and the socket the turret part hangs on. Property `0x52` of that component is its
/// node's life over its maximum: interface `0x202` slot 3 answers it with `IDeviceManager`'s
/// value `0x400` (`Control.dll:0x1002e68c`), which asks `ILifeSystem` slot 3 for id 1 of the
/// node the device keeps at `+4` (`0x1002bc3c`). Parts load chassis first, so a chassis with a
/// turret component of its own answers before a fitted turret; and a fitted part's node 0 is
/// the socket it hangs on (`0x10009081`), so a component naming it reads its host's node. All
/// 58 turret controllers in `turrets.rlb` name node 1, the turret's body.
pub fn turret_life_node(
    chassis: &Controller,
    chassis_part: usize,
    turret: &Controller,
    turret_part: usize,
    socket: Option<(usize, usize)>,
) -> Option<(usize, usize)> {
    let first = |c: &Controller| {
        c.components.iter().find(|k| k.type_id == TURRET_TYPE).and_then(|k| usize::try_from(k.node).ok())
    };
    if let Some(n) = first(chassis) {
        return Some((chassis_part, n));
    }
    match first(turret)? {
        0 if turret_part != chassis_part => socket,
        n => Some((turret_part, n)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_turret(node: i32) -> Controller {
        let turret = Component {
            type_id: TURRET_TYPE,
            resource: Default::default(),
            index: None,
            entries: Vec::new(),
            label: String::new(),
            values: [0.0; 16],
            power: 0.0,
            node,
            mass: 0.0,
            flags: 0,
            group: -1,
            started: -1,
            stopped: -1,
            weights: [0.0; 2],
        };
        Controller { components: vec![turret], ..Controller::default() }
    }

    #[test]
    fn a_unit_gives_away_its_mass_its_asks_and_what_its_shield_and_camouflage_leave() {
        let node = HeftNode {
            part: 0,
            node: 0,
            weight: 100.0,
            area: 5.0,
            volume: 2.0,
            devices: 0.0,
            flags: 0,
            root: true,
        };
        let heft = Heft { nodes: vec![node], devices: 900.0, ..Heft::default() };
        let mut power = crate::power::Power {
            batteries: Vec::new(),
            repair: None,
            engines: Vec::new(),
            detection: None,
            cuts: [0.75, 0.5, 0.25, 0.5],
            camouflaged: false,
            asks: [1.0, 0.0, 2.0, 3.0, 4.0, 5.0],
            levels: [1.0; 6],
            devices: Vec::new(),
            next_ms: 0.0,
            last_ms: 0.0,
        };
        let whole = |_: usize, _: usize| (1.0, false);
        assert_eq!(heft.signature(whole, None, 1.0), [1000.0, 0.0, 0.0], "with no power it asks nothing");
        // Electronics is channels 0, 2 and 5 over the area; drive 0, 3 and 4 over the volume.
        assert_eq!(
            heft.signature(whole, Some(&power), 0.0),
            [1000.0, 40.0, 16.0],
            "a dead shield cuts nothing"
        );
        assert_eq!(heft.signature(whole, Some(&power), 1.0), [250.0, 20.0, 12.0]);
        power.camouflaged = true;
        assert_eq!(
            heft.signature(whole, Some(&power), 1.0),
            [125.0, 10.0, 6.0],
            "all three again by value 3"
        );
    }

    #[test]
    fn the_boarding_test_reads_the_life_of_the_node_the_first_turret_component_names() {
        let bare = Controller::default();
        // A fitted turret names its own node 1, its body, as every shipped one does.
        assert_eq!(turret_life_node(&bare, 0, &with_turret(1), 2, Some((0, 5))), Some((2, 1)));
        // Its node 0 would be the socket on the host it hangs from.
        assert_eq!(turret_life_node(&bare, 0, &with_turret(0), 2, Some((0, 5))), Some((0, 5)));
        // A chassis's own turret component loads first: an animal's, or `r_l_06`'s.
        assert_eq!(turret_life_node(&with_turret(0), 0, &with_turret(0), 0, None), Some((0, 0)));
        assert_eq!(turret_life_node(&with_turret(1), 0, &with_turret(1), 2, Some((0, 5))), Some((0, 1)));
        // No class-1 component: refused.
        assert_eq!(turret_life_node(&bare, 0, &bare, 2, Some((0, 5))), None);
    }

    fn node(part: usize, node: usize, weight: f32, area: f32, flags: i32) -> HeftNode {
        HeftNode { part, node, weight, area, volume: 0.0, devices: 0.0, flags, root: part == 0 }
    }

    #[test]
    fn a_nodes_last_stage_takes_the_devices_on_it_out_of_the_load() {
        // The heft below with its 1,500 kg of devices on nodes: 900 on the turret's node 1,
        // 600 on the chassis's node 2.
        let mut h = heft();
        h.devices = 0.0;
        h.nodes[3].devices = 900.0;
        h.nodes[2].devices = 600.0;
        let whole = |_: usize, _: usize| (1.0, false);
        assert_eq!(h.mass(whole), 3500.0, "the same total as with them loose");
        assert!((h.factors(0, whole).1 - 0.375).abs() < 1e-6);
        // The turret's node gone: its 500, its 100 of armour and the 900 on it.
        let turret = |p: usize, n: usize| (1.0, (p, n) == (1, 1));
        assert_eq!(h.mass(turret), 2000.0);
        assert!((h.factors(0, turret).1 - (1500.0 + 1500.0) / 4000.0).abs() < 1e-6);
        // A root node gone: its weight leaves the total and not the spare, which never paid
        // for it; its armour and the 600 on it come back to the spare.
        let wheel = |p: usize, n: usize| (1.0, (p, n) == (0, 2));
        assert_eq!(h.mass(wheel), 3500.0 - 200.0 - 100.0 - 600.0);
        assert!((h.factors(0, wheel).1 - (1500.0 + 700.0) / 4000.0).abs() < 1e-6);
    }

    #[test]
    fn a_hidden_nodes_area_and_volume_leave_what_a_radar_weighs() {
        // `0x10011a70`, `0x10011a80`: with no power to ask with only the mass shows, so ask with a
        // draw of 1 on the first channel, which both figures count.
        let mut h = heft();
        h.nodes[3].volume = 10.0;
        h.nodes[0].volume = 30.0;
        let power = crate::power::Power {
            batteries: Vec::new(),
            repair: None,
            engines: Vec::new(),
            detection: None,
            cuts: [0.0; 4],
            camouflaged: false,
            asks: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            levels: [1.0; 6],
            devices: Vec::new(),
            next_ms: 0.0,
            last_ms: 0.0,
        };
        let whole = h.signature(|_, _| (1.0, false), Some(&power), 0.0);
        assert_eq!((whole[1], whole[2]), (250.0, 40.0));
        let gone = h.signature(|p, n| (1.0, (p, n) == (1, 1)), Some(&power), 0.0);
        assert_eq!((gone[1], gone[2]), (200.0, 30.0));
        assert_eq!(gone[0], whole[0] - 600.0, "its 500 and its 100 of armour");
    }

    #[test]
    fn an_overloaded_units_spare_counts_from_the_0_it_was_held_to() {
        // `0x1000fc51` holds the spare to 0 at the weigh, and `0x10011920` adds to it from there.
        let mut h = heft();
        h.nodes[3].devices = 9000.0;
        h.devices = 0.0;
        let whole = |_: usize, _: usize| (1.0, false);
        assert_eq!(h.factors(0, whole).1, 0.0);
        // A leg gone: 100 of its armour alone comes back, though the unit is still 6,000 over.
        let leg = |p: usize, n: usize| (1.0, (p, n) == (0, 1));
        assert!((h.factors(0, leg).1 - 100.0 / 4000.0).abs() < 1e-6);
    }

    #[test]
    fn a_device_on_a_parts_node_0_hangs_on_the_node_that_part_attaches_to() {
        // The chassis, a turret on its node 7, a gun on the turret's node 3.
        let hosts = [(-1, -1), (0, 7), (1, 3)];
        assert_eq!(device_home(&hosts, 0, 0, 0), Some((0, 0)), "the root's own node 0 stands");
        assert_eq!(device_home(&hosts, 0, 1, 2), Some((1, 2)));
        assert_eq!(device_home(&hosts, 0, 1, 0), Some((0, 7)));
        assert_eq!(device_home(&hosts, 0, 2, 0), Some((1, 3)));
    }

    /// A chassis of 1,000 kg body over nodes 0–2, the gear on 1 (left) and 2 (right), a turret
    /// part whose node 1 weighs 500, armour of 2 kg a unit of area, 1,500 kg of devices, a
    /// payload of 4,000 and an engine of drive 0.8 on node 0.
    fn heft() -> Heft {
        Heft {
            payload: 4000.0,
            nodes: vec![
                node(0, 0, 600.0, 100.0, 0),
                node(0, 1, 200.0, 50.0, GEAR_LEFT),
                node(0, 2, 200.0, 50.0, GEAR_RIGHT),
                node(1, 1, 500.0, 50.0, 0),
            ],
            per_area: 2.0,
            devices: 1500.0,
            engines: vec![(0.8, 0)],
        }
    }

    #[test]
    fn the_live_factors_are_the_engines_condition_the_gear_and_the_spare_payload() {
        let h = heft();
        let (e, r) = h.factors(0, |_, _| (1.0, false));
        // Total 1,500 + 1,500 of nodes + 2 × 250 of armour = 3,500; spare 4,000 + 1,000 − 3,500.
        assert!((e - 0.8).abs() < 1e-6, "{e}");
        assert!((r - 0.375).abs() < 1e-6, "{r}");
        // The engine's node at half life halves E; the left gear at 0 halves it again.
        let (e, _) = h.factors(0, |p, n| (if (p, n) == (0, 0) { 0.5 } else { 1.0 }, false));
        assert!((e - 0.4).abs() < 1e-6, "{e}");
        let (e, _) = h.factors(0, |p, n| (if (p, n) == (0, 1) { 0.0 } else { 1.0 }, false));
        assert!((e - 0.4).abs() < 1e-6, "{e}");
        // The turret's node gone takes its 500 kg and its 100 of armour out: spare 2,100.
        let (_, r) = h.factors(0, |p, n| (1.0, (p, n) == (1, 1)));
        assert!((r - 0.525).abs() < 1e-6, "{r}");
        // A root node gone leaves the spare as it was, but for its armour.
        let (_, r) = h.factors(0, |p, n| (1.0, (p, n) == (0, 0)));
        assert!((r - (1700.0 / 4000.0)).abs() < 1e-6, "{r}");
        // Overloaded, the spare is 0; with no payload, r is 0.
        let heavy = Heft { devices: 9000.0, ..heft() };
        assert_eq!(heavy.factors(0, |_, _| (1.0, false)).1, 0.0);
        assert_eq!(Heft { payload: 0.0, ..heft() }.factors(0, |_, _| (1.0, false)).1, 0.0);
        // No gear nodes count as both sides whole.
        let bare = Heft { nodes: vec![node(0, 0, 600.0, 0.0, 0)], ..heft() };
        assert!((bare.factors(0, |_, _| (1.0, false)).0 - 0.8).abs() < 1e-6);
    }

    #[test]
    fn a_boxs_cylinder_lies_along_its_longest_side_and_is_half_an_end_faces_diagonal_across() {
        // `AniMesh.dll:0x10009ae0`-`0x10009e47`: z unless x or y is strictly longer, x over y on
        // a tie; the ends are the middles of the two end faces.
        let lo = Vec3::new(-1.0, -2.0, -3.0);
        let (far, near, r) = cylinder_of_box(lo, Vec3::new(2.0, 2.0, 5.0));
        assert_eq!((far, near), (Vec3::new(0.5, 0.0, 5.0), Vec3::new(0.5, 0.0, -3.0)));
        assert_eq!(r, 2.5, "half of the hypotenuse of 3 and 4");
        let (far, near, r) = cylinder_of_box(lo, Vec3::new(11.0, 2.0, 0.0));
        assert_eq!((far, near), (Vec3::new(11.0, 0.0, -1.5), Vec3::new(-1.0, 0.0, -1.5)));
        assert_eq!(r, 2.5, "x is the longest: 4 by 3 across");
        let (far, near, r) = cylinder_of_box(lo, Vec3::new(2.0, 10.0, 1.0));
        assert_eq!((far, near), (Vec3::new(0.5, 10.0, -1.0), Vec3::new(0.5, -2.0, -1.0)));
        assert_eq!(r, 2.5, "y is the longest: 3 by 4 across");
        // Ties: a cube stands on z, and x and y level over a shorter z lie along x.
        assert_eq!(cylinder_of_box(Vec3::ZERO, Vec3::splat(2.0)).0, Vec3::new(1.0, 1.0, 2.0));
        assert_eq!(cylinder_of_box(Vec3::ZERO, Vec3::new(2.0, 2.0, 1.0)).0, Vec3::new(2.0, 1.0, 0.5));
    }
}
