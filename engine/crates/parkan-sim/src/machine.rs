//! A controller's animation states, played on the machine's own clock:
//! `docs/24-motion/`, "Playing a state".
//!
//! Each state step moves the clock on by the step's length, runs the attitude
//! and velocity integrators once with that length as dt, and moves the body by
//! its velocity or by the animation's root stride. So a walk plays one stride of
//! animation per stride of ground, and position advances in steps, not ticks.
//! Each tick the map edge keeps the body inside the world's box, and then, once the
//! collision pass has pushed it, the ground contact holds it on the ground.

use std::collections::VecDeque;
use std::rc::Rc;

use glam::{Quat, Vec3};
use parkan_formats::control::{
    CONTACT_PLACE, CONTACT_PLACE_BY_POSE, CONTACT_PLANTED, CONTACT_SUPPORT, Controller, FIRST_REQUEST,
    PLACE_AXIS_WITHIN, PLANTED_WITHIN, STATE_FIXED, STATE_GROUND_CONTACTS, STATE_JITTER, State,
    TRIPLE_SETTLE, UNLIMITED_USES,
};
use parkan_formats::cpt::ControlPoint;
use parkan_formats::mesh::Mesh;
use serde::{Deserialize, Serialize};

use crate::clock::Uptime;
use crate::ground::{Ground, Hit, Stood, contact_radius};
use crate::motion::{self, Body, GRAVITY, Limits, SLOPE_MODE};
use crate::wizard::Drive;

/// A step is held to 0.01–5 s (`0x100057d6`).
pub const STEP_MIN: f32 = 0.01;
pub const STEP_MAX: f32 = 5.0;
/// A velocity-driven state's fixed step is cut so speed × step ≤ 5 (`0x1000550e`).
pub const VELOCITY_STEP_REACH: f32 = 5.0;
/// A jittering state's step moves by up to ±12.5%: it gains step × `JITTER` × (r − 0.5)
/// with r the generator's word over 65536 (`0x100057de`-`0x1000584b`).
pub const JITTER: f32 = 0.25;
/// The jitter's draw is a 16-bit word over 65536 (`0x1003b374`).
const RANDOM_SCALE: f32 = 1.0 / 65536.0;
/// The blend weight eases from the last step's q over the first quarter.
pub const EASE: f32 = 4.0;
/// Steps one `advance` may run before it gives the clock up to the caller's time.
const MAX_STEPS: usize = 2000;

/// How far node 0, the body, travels over a state's two frame pairs, in the model's frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stride {
    pub a: Vec3,
    pub b: Vec3,
}

/// Every state's stride, measured through the mesh (`0x10019df0`).
pub fn strides(controller: &Controller, mesh: &Mesh) -> Vec<Stride> {
    let travel = |pair: [f32; 2]| {
        if mesh.nodes.is_empty() || pair[0] < 0.0 || pair[1] < 0.0 {
            return Vec3::ZERO;
        }
        let from = mesh.pose_at(0, f64::from(pair[0])).translation;
        let to = mesh.pose_at(0, f64::from(pair[1])).translation;
        Vec3::new((to[0] - from[0]) as f32, (to[1] - from[1]) as f32, (to[2] - from[2]) as f32)
    };
    controller.states.iter().map(|s| Stride { a: travel(s.pair_a), b: travel(s.pair_b) }).collect()
}

/// What a contact's [`CONTACT_PLACE_BY_POSE`] asks of the pass that measures the strides
/// (`0x10019df0`, `0x1001a331`): it sets [`CONTACT_PLACE`] on the contact where the state's
/// last pose stands its axis up, and clears it where it does not.
///
/// The machine does this each time it takes a state, on the copy of that state's record it
/// keeps at `+0x100` (`0x10007b99`, `0x10031982`); since the answer depends on nothing but
/// the state, the engine works it out once per state instead and writes it into the
/// controller's own records, which is what the rest of the machine reads.
///
/// *Measured*: 2410 of the install's 2634 contacts ask for it — every walking chassis's
/// feet — and 2217 of them stand up (docs/24-motion/, "A walker's feet lie flat where
/// the animation lays them").
fn place_by_pose(controller: &mut Controller, feet: &Feet) {
    let decided: Vec<Vec<bool>> = controller
        .states
        .iter()
        .map(|s| s.contacts.iter().map(|c| feet.stands_up(c.point, s)).collect())
        .collect();
    for (state, up) in controller.states.iter_mut().zip(&decided) {
        for (contact, &up) in state.contacts.iter_mut().zip(up) {
            if contact.flags & CONTACT_PLACE_BY_POSE == 0 {
                continue;
            }
            if up {
                contact.flags |= CONTACT_PLACE;
            } else {
                contact.flags &= !CONTACT_PLACE;
            }
        }
    }
}

/// The weight toward pair B of a state that is neither velocity-driven nor fixed in
/// length: q = p + (1 − p) × blend, p = (speed − lo) ÷ D held to 0–1 (`0x100057a3`).
pub fn blend_weight(state: &State, speed: f32) -> f32 {
    let on = |a: usize| state.flags & (1 << a) != 0;
    let (lo_box, hi_box) = state.velocity;
    let largest = |v: [f32; 3]| (0..3).filter(|&a| on(a)).fold(0.0_f32, |m, a| m.max(v[a].abs()));
    // STAND-IN: docs/24-motion/evidence/states.md#playing-a-state -- lo and D are read
    // over all three velocity axes, D as the largest ||max| − |min||; here both are taken
    // over the switched-on axes and D as the largest span (max − min). Every shipped
    // state that blends switches on all three axes, and where the two D differ its blend
    // base is 1, so the weight is the same.
    let lo = largest(lo_box).min(largest(hi_box));
    let d = (0..3).filter(|&a| on(a)).fold(0.0_f32, |m, a| m.max(hi_box[a] - lo_box[a]));
    let p = if d > 0.0 { ((speed - lo) / d).clamp(0.0, 1.0) } else { 1.0 };
    p + (1.0 - p) * state.blend
}

/// The clock, the queue and the step being played.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Machine {
    pub current: usize,
    pub queue: VecDeque<usize>,
    /// `+0xdc`: when the next step is due, in ms of game time.
    pub clock_ms: f64,
    pub step_start_ms: f64,
    pub step_ms: f64,
    /// This step's weight toward pair B, and the last step's.
    pub q: f32,
    pub q_prev: f32,
    /// The request code the controller holds (IControl slot 19,
    /// `docs/32-builder/`); a state with a code of its own applies only while it is this.
    /// The constructor's is [`FIRST_REQUEST`], 0 (`Control.dll:0x10006ecf`).
    pub request: i32,
    /// The jitter generator's two words, s0 in the low half and s1 in the high
    /// (`Control.dll:0x10042230`; [`Walker::random`]).
    seed: u32,
}

impl Machine {
    /// `ms` of the clock pass without the machine, which is out of the world: the step it was in
    /// goes on from where it was.
    pub fn stand(&mut self, ms: f64) {
        self.clock_ms += ms;
        self.step_start_ms += ms;
    }
}

/// What the mesh plays at an instant: frames on pairs A and B and the weight toward B.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frames {
    pub a: f32,
    pub b: f32,
    pub weight: f32,
}

/// The model a machine's contact points are placed on, and its control points.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Feet {
    pub mesh: Rc<Mesh>,
    pub points: Vec<ControlPoint>,
}

impl Feet {
    /// Where control point `point` stands in the model's frame with the mesh posed at
    /// `frames`, on the node its first triple's **second** slot names — the one the point
    /// sits on (docs/07, "a wheel's contact point rides on the body and dies with the
    /// wheel"). The third slot names the node the contact dies with, which the state's
    /// damage conditions read (docs/13), not a frame to place the point in. The pose walk
    /// leaves out node 0's travel ([`Mesh::walk_pose`]): the body's own move carries it.
    pub fn place(&self, point: i32, frames: Frames) -> Option<Vec3> {
        let p = self.points.get(usize::try_from(point).ok()?)?;
        let node = usize::try_from(p.nodes().0).ok().filter(|&n| n < self.mesh.nodes.len())?;
        let (a, b, w) = (f64::from(frames.a), f64::from(frames.b), f64::from(frames.weight));
        let pose = self.mesh.world_pose_by(node, |n| self.mesh.walk_pose(n, a, b, w));
        let at = pose.apply(p.position.map(f64::from));
        Some(Vec3::new(at[0] as f32, at[1] as f32, at[2] as f32))
    }

    /// The contact's own axis in the model's frame: the control point's vector turned by
    /// the pose of the node it sits on, the same pose [`Feet::place`] puts the point in.
    ///
    /// *Measured*: on all twelve contacts that ask for it the point sits on node 0 and its
    /// vector comes out along the model's up — `(0, −1, 0)` on the S-42t, whose root turns
    /// −90° about x, and `(0, 0, 1)` on the M-42t and the L-42t. So it is the direction the
    /// belt's ground normal is compared against.
    pub fn axis(&self, point: i32, frames: Frames) -> Option<Vec3> {
        let p = self.points.get(usize::try_from(point).ok()?)?;
        let node = usize::try_from(p.nodes().0).ok().filter(|&n| n < self.mesh.nodes.len())?;
        let (a, b, w) = (f64::from(frames.a), f64::from(frames.b), f64::from(frames.weight));
        let pose = self.mesh.world_pose_by(node, |n| self.mesh.walk_pose(n, a, b, w));
        let v = parkan_formats::pose::rotate(pose.rotation, p.direction.map(f64::from));
        let v = Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32);
        (v.length_squared() > 1e-12).then(|| v.normalize())
    }

    /// The node a contact lives and dies with, which is also the node it lays along the
    /// ground when its flags carry [`CONTACT_PLACE`] (the control point's third slot).
    pub fn carrier(&self, point: i32) -> Option<usize> {
        let p = self.points.get(usize::try_from(point).ok()?)?;
        usize::try_from(p.nodes().1).ok().filter(|&n| n < self.mesh.nodes.len())
    }

    /// Whether `state`'s last pose stands control point `point`'s own axis up
    /// (`0x1001a331`–`0x1001a364`): the axis at pair B's last frame with all of the weight
    /// on B, its z above 0 and within [`PLACE_AXIS_WITHIN`] of 1. That is what a contact's
    /// [`CONTACT_PLACE_BY_POSE`] asks, and the answer is [`CONTACT_PLACE`] for that state.
    ///
    /// The machine compares the posed vector as it comes, unnormalised, where [`Feet::axis`]
    /// hands it back normalised; every shipped control point's vector is unit length, so on
    /// all 2410 contacts that ask the two answers agree.
    pub fn stands_up(&self, point: i32, state: &State) -> bool {
        let b = state.pair_b[1];
        self.axis(point, Frames { a: b, b, weight: 1.0 })
            .is_some_and(|v| v.z > 0.0 && 1.0 - v.z < PLACE_AXIS_WITHIN)
    }

    /// Whether `state`'s last pose plants control point `point` (`0x1001a2d5`–`0x1001a328`):
    /// the mesh posed at pair B's last frame with all of the weight on B, the root's own
    /// height kept, puts the point within 0.1 of the height the live contact record holds.
    ///
    /// That height is the point's at **frame 0** (docs/13, "A footstep, end to end"): the
    /// attach poses the mesh itself before it reads the points, both pairs (0, 0) through
    /// `IAnimation` slot 26 and time and weight 0 through slot 25 (`0x10019e2c`,
    /// `0x10019e39`), whatever pose it held, and adds the root's own frame-0 travel back
    /// (slot 32, `0x10019e54`, `0x1001a01c`). Frame 0 is every shipped node's rest key, so
    /// this is the rest height too (1845 of 1845 nodes, *measured*).
    pub fn planted(&self, point: i32, state: &State) -> bool {
        let Some(p) = self.points.get(usize::try_from(point).unwrap_or(usize::MAX)) else { return false };
        let Some(node) = usize::try_from(p.nodes().0).ok().filter(|&n| n < self.mesh.nodes.len()) else {
            return false;
        };
        let b = f64::from(state.pair_b[1]);
        let height = |pose: parkan_formats::pose::Pose| pose.apply(p.position.map(f64::from))[2] as f32;
        let last = height(self.mesh.world_pose_by(node, |n| self.mesh.blended_pose(n, b, b, 1.0)));
        let loaded = height(self.mesh.world_pose_by(node, |n| self.mesh.blended_pose(n, 0.0, 0.0, 0.0)));
        (last - loaded).abs() <= PLANTED_WITHIN
    }
}

/// A machine on the ground: its controller, its body and its state clock.
#[derive(Clone, Serialize, Deserialize)]
pub struct Walker {
    pub controller: Controller,
    /// The transition costs as the loader scales them (`0x10001790`).
    pub costs: Vec<f32>,
    pub strides: Vec<Stride>,
    /// The machine's own model, whose node 0 a state not driven by velocity is drawn along
    /// ([`Walker::drawn`]); none for a machine made from its strides alone.
    pub mesh: Option<Rc<Mesh>>,
    pub limits: Limits,
    pub body: Body,
    pub machine: Machine,
    /// The body's position and yaw when the current step began, and its tilt. The machine keeps
    /// three matrices (`Control.dll:0x10015a50`): where its step began (body `+0xf0`), where it
    /// ends (`+0xb0`) and where it stands between them now (`+0x130`), which is the mesh's, and
    /// [`Body::position`] here. A push and the ground contact move all three.
    pub from: (Vec3, f32),
    /// How far the current step moves the body from where it began.
    pub travel: Vec3,
    pub from_tilt: [f32; 2],
    /// The lean when the current step began (body `+0x80`), which the posed body comes from to
    /// [`Body::lean`].
    pub from_lean: [f32; 3],
    /// The unit's heading when the current step began.
    pub from_heading: f32,
    /// The body sphere's centre in the model's frame, its radius as the ground contact
    /// holds it, and its radius whole, which the map edge insets the box by.
    pub centre: Vec3,
    pub radius: f32,
    pub sphere_radius: f32,
    /// r₂: the **node** sphere's own radius, which bounds the ground search's up pass
    /// (`0x1001a70a`), as the contact holds it: to 7.5 when it is under 20 and the unit's Type
    /// carries `0x1000000`, a robot's (`0x1001a51b`-`0x1001a58a`; [`crate::ground::up_bound`],
    /// which whoever sets the body sphere applies). *Measured*: r₂ differs from r on all 148
    /// units the missions place, r₂/r running 0.42 to 2.34.
    pub node_radius: f32,
    /// How far the origin stands above the model's lowest point.
    pub base: f32,
    /// The face the ground contact holds under the body sphere's centre (`+0xa4`), with the
    /// point in it the centre last dropped to (`+0x8c`): the next contact walks from it
    /// ([`Ground::find`]). What the machine hangs on is [`Walker::hung`], which is not always this.
    pub ground: Option<Hit>,
    /// The building the machine is a child of, by its solid, with the part and the node that are
    /// its joint there; `None` for the landscape's child ([`Walker::hang`]).
    #[serde(default)]
    pub hung: Option<(usize, usize, usize)>,
    /// The face each contact point holds, by its place in the state's contacts (the live
    /// record's `+0x40`, and its point's `+0x28`): each walks from its own, as the body does. The
    /// records are the machine's, not the state's: a state's take leaves them as they were, and
    /// only the attach clears them (`0x10019f20`, from `0x10007b99` and `0x10031982`).
    pub footholds: Vec<Option<Hit>>,
    /// Whether the slope brake may act (body `+0x1aa`): the body starts with it set
    /// (`Control.dll:0x100143c6`), and the ground contact sets it from each face it holds, clear
    /// on a face whose class carries 2 (`0x1001a9b4`-`0x1001a9be`) -- a building's walk-through
    /// floor, triangle flag 2 -- and set on any other.
    pub slope_brakes: bool,
    /// The contact points' model, where the controller has contacts and the object
    /// control points.
    pub feet: Option<Feet>,
    /// Per state, per contact: whether the state plants it (`0x1000`, set at load).
    pub planting: Vec<Vec<bool>>,
    /// Each contact's live planted byte (`+0x5a`), and the contacts that have landed
    /// since the caller last took them.
    pub planted: Vec<bool>,
    pub landed: Vec<usize>,
    /// What the ground contact leaves on a [`CONTACT_PLACE`] contact: the node it carries
    /// and the turn that lays that node along the ground under it, in the machine's own
    /// frame. The pose walk turns the node's world pose by it and leaves it where it was.
    pub placed: Vec<(usize, Quat)>,
    /// Each contact's ground gap along the hull's up, by its control point: the live record's
    /// `+0x54`, keyed by its `+0x24`, which a wheel's or a belt's suspension plays
    /// ([`crate::device::Motion::gaps`]). The ground contact writes it after the move, while the
    /// state carries bit `0x4`, and leaves it as it was otherwise (`0x1001b44b`-`0x1001b4a6`).
    pub gaps: Vec<(i32, f32)>,
    /// What the Wizard writes, when the AI drives: the velocity is taken as the machine's
    /// own, and the hull turns toward the heading.
    pub drive: Option<Drive>,
    /// What each step's move is multiplied by: 1, but for a god mode's hero. The states still
    /// play at the machine's own speed, so the one that applies is the one that would.
    pub stride_scale: f32,
    /// When [`Walker::advance`] last ran, which is the ground contact's dt for a caller that
    /// runs no collision pass between the two.
    advanced_ms: f64,
    /// The computer's uptime, which says how the state clock rounds the end of a step.
    #[serde(default)]
    pub uptime: Uptime,
}

/// One contact point as the ground contact has just looked at it.
struct Contact {
    flags: u32,
    point: i32,
    at: Vec3,
    stood: Stood,
}

impl Walker {
    /// A machine from its controller, its mesh and the object's control points.
    pub fn new(
        controller: Controller,
        mesh: &Mesh,
        points: &[ControlPoint],
        position: Vec3,
        yaw: f32,
    ) -> Self {
        let strides = strides(&controller, mesh);
        let (centre, sphere) = mesh.sphere.map_or((Vec3::ZERO, 1.0), |(c, r)| (Vec3::from_array(c), r));
        let base = -mesh.lowest().unwrap_or(0.0) as f32;
        let contacts = controller.states.iter().any(|s| !s.contacts.is_empty());
        let mut walker = Self::with_strides(controller, strides, contact_radius(sphere), base, position, yaw);
        let mesh = Rc::new(mesh.clone());
        walker.mesh = Some(Rc::clone(&mesh));
        walker.centre = centre;
        walker.sphere_radius = sphere;
        // A bare mesh has no merged model to work a node sphere out of; its own header
        // sphere stands in for r₂ until [`Walker::set_body_sphere`] is given one.
        walker.node_radius = sphere;
        if contacts && !points.is_empty() {
            let feet = Feet { mesh, points: points.to_vec() };
            walker.planting = walker
                .controller
                .states
                .iter()
                .map(|s| {
                    s.contacts
                        .iter()
                        .map(|c| c.flags & CONTACT_PLANTED != 0 || feet.planted(c.point, s))
                        .collect()
                })
                .collect();
            place_by_pose(&mut walker.controller, &feet);
            walker.feet = Some(feet);
        }
        walker
    }

    pub fn with_strides(
        controller: Controller,
        strides: Vec<Stride>,
        radius: f32,
        base: f32,
        position: Vec3,
        yaw: f32,
    ) -> Self {
        // G is 1.0 on every shipped material (docs/24, measured).
        // The controller alone knows no fitted engine and no load: its own engine slot and an
        // empty machine, r = 1. A robot puts its weighed limits in their place
        // (`parkan_world::robot::Heft`).
        let limits = Limits::live(&controller, motion::engine_drive(&controller), 1.0, 1.0);
        let body = Body::new(position, yaw);
        Self {
            costs: controller.live_costs(),
            controller,
            strides,
            mesh: None,
            limits,
            body,
            machine: Machine {
                // The constructor puts the state index at 0 (`Control.dll:0x10006d19`), and the
                // first attach copies the file's state 0 over the current one and queues it
                // (`0x1003194c`, `0x1003197e`). State 0 is an anchor in every controller, so the
                // first tick plans on it and drops that queue: at rest a robot's applies, and
                // is the first state played (docs/24, "The state a machine starts in").
                current: 0,
                queue: VecDeque::new(),
                clock_ms: 0.0,
                step_start_ms: 0.0,
                // `+0xf0`, the step's length the Wizard takes for its dt, is 1 ms from the
                // constructor (`Control.dll:0x10006d02`).
                step_ms: 1.0,
                q: 1.0,
                q_prev: 1.0,
                // The constructor's code is 0 (`Control.dll:0x10006ecf`), which is the code
                // a finished building's own state waits for (docs/32, "stop the ray").
                request: FIRST_REQUEST,
                // The game seeds its generator once, at load, from `ngiGetClocks`
                // (`0x10006330`); a fixed seed keeps the engine's runs repeatable.
                seed: 0x2545_F491,
            },
            from: (position, yaw),
            travel: Vec3::ZERO,
            from_tilt: [0.0; 2],
            from_lean: [0.0; 3],
            from_heading: yaw,
            centre: Vec3::ZERO,
            radius,
            sphere_radius: radius,
            node_radius: radius,
            base,
            ground: None,
            hung: None,
            footholds: Vec::new(),
            slope_brakes: true,
            feet: None,
            planting: Vec::new(),
            planted: Vec::new(),
            landed: Vec::new(),
            placed: Vec::new(),
            gaps: Vec::new(),
            drive: None,
            stride_scale: 1.0,
            advanced_ms: 0.0,
            uptime: Uptime::default(),
        }
    }

    /// A frame of a machine nothing pushes: [`Walker::run`] and then [`Walker::contact`], which
    /// the game has its collision pass between.
    pub fn advance(&mut self, t_ms: f64, ground: &Ground) {
        self.run(t_ms, ground);
        let dt = ((t_ms - self.advanced_ms) / 1000.0).max(0.0) as f32;
        self.advanced_ms = t_ms;
        self.contact(t_ms, dt, ground);
    }

    /// The machine's tick (message 1): every state step due by `t_ms`, then one pass of the map
    /// edge, which is the collision pass's.
    pub fn run(&mut self, t_ms: f64, ground: &Ground) {
        if self.controller.states.is_empty() {
            return;
        }
        let mut steps = 0;
        while t_ms >= self.machine.clock_ms && steps < MAX_STEPS {
            // 1. Only an anchor plans. 2. The next state comes off the queue; with
            // nothing queued nothing is taken, and the current state plays again.
            if self.controller.states[self.machine.current].anchor() {
                self.plan();
            }
            if let Some(next) = self.machine.queue.pop_front() {
                self.machine.current = next;
            }
            self.step();
            steps += 1;
        }
        if steps == MAX_STEPS {
            self.machine.clock_ms = t_ms;
        }
        self.body.position = self.drawn(t_ms).0;
        self.keep_inside(t_ms, ground);
    }

    /// `0x100051c0`: an anchor that still applies queues the cheapest cycle back to
    /// itself; otherwise the path to the cheapest other anchor that applies, and with none
    /// applying the cycle back to itself again.
    fn plan(&mut self) {
        // A driven machine's velocity is tested as the Wizard has just written it, not held to the
        // live top speed: the tick has the Wizard write (`0x1000c2d5`) before every plan
        // (`0x1000c2f6`), and the step that holds it (`0x10014624`, `0x100158f2`) comes after both
        // (docs/24, "A driven machine's step").
        let (v, s) = match self.drive {
            Some(d) => (d.in_frame(self.limits.top_speed), [0.0, 0.0, d.spin]),
            None => (self.body.velocity, self.body.spin),
        };
        let code = self.machine.request;
        let c = &self.controller;
        let current = self.machine.current;
        // STAND-IN: docs/24-motion/evidence/states.md#section-1-is-the-animation-state-graph
        // -- a state's contacts are read to need their nodes intact (0x100) or destroyed
        // (0x200), but node life is not modelled here: those conditions are taken as met.
        // `0x10005203`: an anchor that applies looks at no other.
        let best = if c.states[current].applies(v, s, code) {
            None
        } else {
            (0..c.states.len())
                .filter(|&j| j != current && c.states[j].anchor() && c.states[j].applies(v, s, code))
                .filter_map(|j| c.path_by(&self.costs, current, j).map(|(path, cost)| (j, path, cost)))
                .min_by(|a, b| a.2.total_cmp(&b.2))
        };
        // `0x1000531a`: with none to go to it is its own destination, the cycle back to itself
        // taking the place of whatever was queued (`0x10004f67`-`0x10004f77`).
        let (to, path) = match best {
            Some((to, path, _)) => (to, path),
            None => {
                (current, c.path_by(&self.costs, current, current).map_or_else(Vec::new, |(path, _)| path))
            }
        };
        // `0x100052fd`-`0x1000530f`, `0x10005350`-`0x10005360`: the destination anchor spends one
        // use, unless its count is unlimited or already 0.
        let uses = &mut self.controller.states[to].uses;
        if *uses != UNLIMITED_USES && *uses != 0 {
            *uses -= 1;
        }
        self.machine.queue = path.into();
    }

    /// The generator the jitter draws from (`Control.dll:0x100057de`-`0x1000582f`), a pair
    /// of 16-bit words held side by side in one dword: s0 takes (s0 << 1) xor s1, then s1
    /// takes (s1 >> 1) xor the new s0, and the new s1 over 65536 is the draw. The game
    /// seeds it once at load from `ngiGetClocks` (`0x10006330`, a static initialiser in the
    /// module's table at `0x1003e160`); all-zero is a fixed point, so an unseeded one would
    /// hand every jittering step the same −12.5%.
    fn random(&mut self) -> f32 {
        let (mut s0, mut s1) = (self.machine.seed as u16, (self.machine.seed >> 16) as u16);
        s0 = (s0 << 1) ^ s1;
        s1 = (s1 >> 1) ^ s0;
        self.machine.seed = u32::from(s0) | (u32::from(s1) << 16);
        f32::from(s1) * RANDOM_SCALE
    }

    /// `0x10005370`: one state step.
    fn step(&mut self) {
        let state = self.controller.states[self.machine.current].clone();
        let stride = self.strides.get(self.machine.current).copied().unwrap_or_default();
        self.machine.q_prev = self.machine.q;
        self.machine.q = 1.0;
        self.from = (self.from.0 + self.travel, self.body.yaw);
        self.travel = Vec3::ZERO;
        self.from_tilt = self.body.tilt;
        self.from_lean = self.body.lean;
        self.from_heading = self.body.heading();
        self.machine.step_start_ms = self.machine.clock_ms;

        // The velocity the Wizard has written is taken up as the step begins, held to the live top
        // speed on each axis, which only an object simulated elsewhere is spared
        // (`0x10014624`-`0x100146e8`); it stands as it is, with no pull toward the command
        // (`0x100153ec`-`0x100153f4`, body `+0x1a8`). What the step moves the body by is that
        // velocity in the state's own box, turned into the world by the hull as the step finds it,
        // before it turns (`0x10005406`, `0x10014726`, `0x10005914`).
        if let Some(d) = self.drive {
            self.body.velocity = d.in_frame(self.limits.top_speed);
        }
        let top = self.limits.top_speed;
        self.body.velocity =
            std::array::from_fn(|k| self.body.velocity[k].clamp(-top[k].abs(), top[k].abs()));
        let boxed = state.clamp_velocity(self.body.velocity);
        let world = self.body.to_world(Vec3::from_array(boxed));
        // The step's speed is the largest component of that velocity in the frame of the body as it
        // stands posed, lean and all (`0x1000541e`-`0x1000545b`, control `+0x2e4`). In ms and f64,
        // so a 50 ms step is 50 ms on the clock of a computer just switched on.
        let posed = motion::leaned(self.body.lean).inverse() * Vec3::from_array(boxed);
        let speed = f64::from(posed.abs().max_element());
        let mut step_ms = f64::from(state.length);
        if state.mode & STATE_FIXED == 0 {
            let reach = f64::from(VELOCITY_STEP_REACH) * 1000.0;
            if state.by_velocity() && step_ms > 0.0 && speed * step_ms > reach {
                step_ms = reach / speed;
            }
            if step_ms == 0.0 && speed > 1e-9 {
                if !state.by_velocity() {
                    self.machine.q = blend_weight(&state, speed as f32);
                }
                let q = self.machine.q;
                let travel = (1.0 - q) * stride.a.length() + q * stride.b.length();
                step_ms = f64::from(travel) * 1000.0 / speed;
            }
        }
        if state.mode & STATE_JITTER != 0 {
            step_ms += step_ms * f64::from(JITTER * (self.random() - 0.5));
        }
        let step_ms = step_ms.clamp(f64::from(STEP_MIN) * 1000.0, f64::from(STEP_MAX) * 1000.0);
        self.machine.step_ms = step_ms;
        // The clock rounds the sum and the step does not: `+0xf0`, the turn, the pull and the move
        // all take the length as it is (`0x100058ae`-`0x100058ba`).
        self.machine.clock_ms = self.uptime.after(self.machine.clock_ms, step_ms);
        if state.mode & STATE_FIXED != 0 {
            return;
        }
        let step = (step_ms / 1000.0) as f32;

        // The spin the Wizard writes is a fraction of the live yaw rate, the angle to the heading
        // over what that rate turns in the last step, held to ±1 (`Wizard.dll:0x100034c0`), and
        // the step turns the hull by it × the rate × its own length (`0x10014b56`), with no clamp
        // of its own: by the angle where this step is as long as the last (docs/24, "How the AI
        // drives a machine").
        let turned = match self.drive {
            Some(d) => [0.0, 0.0, d.spin * self.limits.turn[2].abs() * step],
            // `0x100147ff`: a normalised turn pending is paid out; without one the spin turns
            // the hull, and the turret lock sets it (docs/30, "The hull follows the turret").
            None if self.body.turn_pending => {
                motion::integrate_turn(&mut self.body.pending, &self.limits, step)
            }
            None => motion::integrate_spin(&mut self.body, &self.limits, step),
        };
        // `0x10014cf0`: the change in strafe angle is added to the step's turn after the
        // turn-rate clamp, so the hull swings by the whole change in one step.
        let change = self.body.strafe - self.body.strafe_previous;
        self.body.strafe_previous = self.body.strafe;
        self.body.strafe_change = change;
        self.body.yaw = wrap_angle(self.body.yaw + turned[2] + change);
        // STAND-IN: docs/24-motion/evidence/driving.md#how-the-ai-drives-a-machine -- `+0x1d4`
        // is the spin written, a fraction of the live rate and never a rate: `IControl` slot 4 is
        // its one writer but for the turret-led spin (`0x10004479`, `0x10014aef`), and the planner
        // (`0x100051e9`), a device's selector and an effect's time read it as it stands. A driven
        // machine's do; a commanded one's read the step's turn over its length, a rate.
        self.body.spin = self.drive.map_or(turned.map(|t| t / step), |d| [0.0, 0.0, d.spin]);
        self.body.right(state.mode, self.controller.triples[TRIPLE_SETTLE]);
        self.body.lean_by(state.lean, turned, &self.controller, &self.limits, step);
        let before = self.body.velocity;
        if self.drive.is_none() {
            motion::integrate_velocity(&mut self.body.velocity, self.body.command, &self.limits, step);
        }
        // The brake reads the ground normal the lift last averaged, whoever's faces the contacts
        // stood on (`0x100156c6`, body `+0x194`), and acts only while the body's gate is set
        // (`0x10015690`): not on a building's walk-through floors, its stairs and ramps among
        // them, which carry triangle flag 2 (docs/24, "Ground and slope").
        if self.controller.mode == SLOPE_MODE && self.slope_brakes {
            let along = self.body.to_world(Vec3::from_array(self.body.velocity));
            let normal = self.body.ground_normal;
            // `0x10015738`-`0x10015799`: the brake acts while (velocity x up) . (up x normal)
            // is not negative, which is the horizontal velocity having no component along the
            // normal's own horizontal part -- moving uphill, or exactly across the slope
            // (docs/24, "Ground and slope").
            // The brake is passed over while a velocity has been written since the command last
            // was (`0x1001566b`, body `+0x1a8`: `SetTangSpeed` sets it at `0x100044f1`, the
            // command's setter clears it at `0x1000442b`), so a machine the Wizard drives is never
            // braked. The walkable areals keep it off such faces (docs/24, "Ground and slope").
            if self.drive.is_none() && along.x * normal.x + along.y * normal.y <= 0.0 {
                let factor = motion::slope_factor(normal.z, self.controller.cone);
                motion::brake(&mut self.body.velocity, factor, &self.limits, step);
            }
        }

        self.body.gained = std::array::from_fn(|k| self.body.velocity[k] - before[k]);

        // A velocity-driven state moves by the velocity clamped into its own box
        // (`0x10001160`, `0x1001592b`); the integrated velocity itself is kept.
        let moved = if state.by_velocity() {
            world * step
        } else {
            let q = self.machine.q;
            self.body.to_world(stride.a * (1.0 - q) + stride.b * q)
        };
        self.travel = moved * self.stride_scale;
    }

    /// The ground contact's pass over the contacts (`0x1001b081`–`0x1001b0be`): a contact
    /// the state plants that was not planted lands, and runs its group; one the state
    /// does not plant is no longer planted. There is no ground distance in the test.
    ///
    /// STAND-IN: docs/13-control/evidence.md#section-1s-conditions-are-contacts
    /// -- node life is not modelled on the walker: every contact is intact.
    fn land(&mut self) {
        let current = self.machine.current;
        let contacts = self.controller.states[current].contacts.len();
        let Some(plants) = self.planting.get(current) else { return };
        self.planted.resize(contacts, false);
        for (i, &plants) in plants.iter().enumerate().take(contacts) {
            if plants && !self.planted[i] {
                self.planted[i] = true;
                self.landed.push(i);
            } else if !plants {
                self.planted[i] = false;
            }
        }
    }

    /// The ground contact (`0x1001a450`) and the lift it moves the body by
    /// (`0x10015d60`): docs/24-motion/, "Holding the body on the ground".
    ///
    /// It runs once a frame, on message `0x1c` (`0x1000cb98`), after the machine's tick, the
    /// collision pass and the push that ends it, with the frame's own length as its `dt`
    /// (`0x1001b41b`), and looks at the machine as the tick has just posed it for `t_ms`
    /// (`0x1000c737`): the body between its step's two ends, the contacts on the frames the mesh
    /// is playing.
    ///
    /// The body sphere's centre and each contact point find their ground, each from the face it
    /// held the frame before ([`Ground::find`]). In a state with bit `0x4` and
    /// contact points the lift is the largest gap from a flag-1 contact up to the ground
    /// under it, and the body falls under gravity until the fall would not stay above
    /// that lift; in any other state the sphere is only lifted out of the ground, by
    /// (ground − centre) + r while the ground lies less than r below. When the lift is
    /// taken the fall speed returns to 0 and the ground normal is taken ([`ground_normal`]). A
    /// point with no face under it has itself as its ground. The move shifts all three of the
    /// body's matrices, its step's two ends and where it is now (`0x10015e7f`-`0x10015f03`).
    pub fn contact(&mut self, t_ms: f64, dt: f32, ground: &Ground) {
        let Some(state) = self.controller.states.get(self.machine.current) else { return };
        let mode = state.mode;
        let (r, r2) = (self.radius, self.node_radius);
        let position = self.body.position;
        let turn = self.drawn_turn(t_ms);
        let frames = self.frames(t_ms);
        let centre = position + turn * self.centre;
        // The up pass takes a face only where it stands less than r₂ -- the node sphere's
        // own radius, not r -- above the centre (`0x1001a70a`), and a contact point's the same
        // (`0x1001ae12`; docs/24, "A contact's up pass reaches the node sphere's radius"): the
        // pass copies r₂ into the word its contacts are compared with (`0x1001acb8`).
        let body = ground.find(self.ground.as_ref(), centre, r2);
        let contacts: Vec<Contact> = match &self.feet {
            Some(feet) if mode & STATE_GROUND_CONTACTS != 0 => state
                .contacts
                .iter()
                .enumerate()
                .filter_map(|(i, c)| {
                    let at = position + turn * feet.place(c.point, frames)?;
                    let held = self.footholds.get(i).and_then(Option::as_ref);
                    Some(Contact { flags: c.flags, point: c.point, at, stood: ground.find(held, at, r2) })
                })
                .collect(),
            _ => Vec::new(),
        };
        self.ground = body.held;
        self.footholds = contacts.iter().map(|c| c.stood.held).collect();
        if let Some(h) = &body.held {
            self.slope_brakes = !ground.class_carries_2(h);
        }
        self.lay_belts(&contacts, frames, turn);
        let mut lifts =
            contacts.iter().filter(|c| c.flags & CONTACT_SUPPORT != 0).map(|c| c.ground().z - c.at.z);
        let lift = if mode & STATE_GROUND_CONTACTS == 0 {
            // Bit `0x4` clear (`0x1001b3c3`): the sphere is pushed out of the ground and
            // never pulled down. With no face under it the ground point is the centre
            // itself (`0x1001a86e`), so the gap is 0 and the lift is the whole r -- such a
            // sphere climbs by its own radius every frame.
            let gap = body.on.map_or(0.0, |h| h.point.z - centre.z);
            Some(if gap > -r { gap + r } else { 0.0 })
        } else if let Some(first) = lifts.next() {
            let lift = lifts.fold(first, f32::max);
            let fall = motion::fall(self.body.fall_speed, dt);
            if fall > lift {
                self.body.fall_speed -= GRAVITY * dt;
                self.shift(fall);
                None
            } else {
                Some(lift)
            }
        } else {
            // Bit `0x4` with no flag-1 contact: the lift vector the contact loop fills is
            // left at zero (`0x1001ab5d`), and the fall is not tried either (`0x10015d7b`).
            Some(0.0)
        };
        if let Some(lift) = lift {
            self.shift(lift);
            self.body.fall_speed = 0.0;
            self.body.ground_normal = ground_normal(&body, &contacts, turn * Vec3::Z);
        }
        // After the move, how far each contact's ground lies over the point along the hull's up,
        // from where the two were found before it (`0x1001b462`-`0x1001b49d`; the up is the body
        // matrix's third column, `0x1001aba7`).
        if mode & STATE_GROUND_CONTACTS != 0 && !contacts.is_empty() {
            let up = turn * Vec3::Z;
            self.gaps = contacts.iter().map(|c| (c.point, (c.ground() - c.at).dot(up))).collect();
        }
        self.land();
    }

    /// The end of the ground contact, which hangs the machine on the object of the face it holds, at
    /// the face's node (`Terrain.dll:0x10025fc0`; docs/24-motion/, "Finding the ground", step 7):
    /// `sphere` is the machine's own agent's sphere in the world, and `of` a solid's.
    ///
    /// It is hung only where its sphere lies wholly inside the object's: the centres no farther apart
    /// than the two radii differ (`0x100261fc`-`0x100262a7`). **Otherwise it stays on what it hung on**,
    /// and so it does with no face held. The landscape answers a sphere of 10,000 about the world's
    /// origin (`0x1001b6d0`), which holds everything on every shipped map. So a flyer coming in over a
    /// building from the open stays the landscape's child until it is down among the building's walls,
    /// and one that rises off a building is its child until the landscape is under it.
    pub fn hang(
        &mut self,
        (centre, radius): (Vec3, f32),
        ground: &Ground,
        of: impl Fn(usize) -> Option<(Vec3, f32)>,
    ) {
        // A building out of the world has no children.
        self.hung = self.hung.filter(|h| ground.solids.get(h.0).is_some_and(|s| s.present));
        let Some(hit) = self.ground else { return };
        let Some((b, face)) = hit.solid else {
            self.hung = None;
            return;
        };
        let Some((middle, reach)) = of(b) else { return };
        if (reach - radius).powi(2) < middle.distance_squared(centre) {
            return;
        }
        if let Some(n) = ground.solids[b].nodes.iter().find(|n| n.faces.contains(&face)) {
            self.hung = Some((b, n.part, n.node));
        }
    }

    /// Move the body up by `z`, its step's two ends alike.
    fn shift(&mut self, z: f32) {
        self.from.0.z += z;
        self.body.position.z += z;
    }

    /// Where the current step ends.
    pub fn step_end(&self) -> Vec3 {
        self.from.0 + self.travel
    }

    /// A [`CONTACT_PLACE`] contact lays its carrier node along the ground beneath it
    /// (`Control.dll:0x1001affd`): a tracked chassis's belt, which carries the flag as
    /// authored (docs/28-chassis/, "The belt lies along the ground"), and a walker's foot
    /// in the states where [`place_by_pose`] has given it the flag (docs/24-motion/, "A
    /// walker's feet lie flat where the animation lays them").
    ///
    /// The ground contact hands `IAnimation` slot 31 (`0x10005c90`) the contact's own axis
    /// and the ground normal it has just found; the slot builds the rotation that takes the
    /// first onto the second and leaves it on the node the contact carries, which the
    /// ground contact has marked with node mask `0x10` (`0x1001a3af`). The pose walk then
    /// turns that node's world pose by it and writes the translation back, so the node
    /// **tilts where it stands** and the hull above it does not move.
    ///
    /// STAND-IN: docs/28-chassis/evidence.md#the-belt-lies-along-the-ground --
    /// the slot keeps the previous turn beside the current one and the walk slerps the two
    /// by the mesh's pose-blend weight, and a contact whose node is dead is handed nulls,
    /// which leaves identity and lets the node relax back to level. Node life is not
    /// modelled on the walker (see [`Walker::land`]); the current turn is kept and used
    /// whole. On the twelve belts that costs nothing — each belongs to a velocity-driven
    /// state, whose weight never leaves 1 — but a walker's foot is laid in states that
    /// blend, so its tilt arrives a step sooner than the game's.
    fn lay_belts(&mut self, contacts: &[Contact], frames: Frames, turn: Quat) {
        let Some(feet) = self.feet.as_ref() else {
            self.placed.clear();
            return;
        };
        let level = turn.inverse();
        self.placed = contacts
            .iter()
            .filter(|c| c.flags & CONTACT_PLACE != 0)
            .filter_map(|c| {
                let node = feet.carrier(c.point)?;
                let axis = feet.axis(c.point, frames)?;
                // A point with no face under it is left level, as its own ground.
                let normal = level * c.normal();
                let normal = normal.try_normalize().unwrap_or(Vec3::Z);
                Some((node, Quat::from_rotation_arc(axis, normal)))
            })
            .collect();
    }

    /// `0x1001e650`, once a tick: the map edge's push on the body sphere, taken as a
    /// machine takes a push.
    pub fn keep_inside(&mut self, t_ms: f64, ground: &Ground) {
        let (lo, hi) = ground.world_box();
        let centre = self.body.position + self.drawn_turn(t_ms) * self.centre;
        self.take_push(motion::edge_push(centre, self.sphere_radius, lo, hi));
    }

    /// Whether the machine's collision flags carry 8, so a building's floors (triangle flag 2)
    /// push it too. The control sets them through the collision object's slot 5
    /// (`Control.dll:0x1001f670`, called at `0x10007bd0` as message 4 initialises the machine)
    /// from its current state's word: 8 unless the word carries 4. *Measured*: of the install's
    /// 206 controllers with states, none mixes states with and without bit 4 -- 99 carry it in
    /// every state, every walker and every wheeled and tracked chassis among them, and 107 in
    /// none: the nine flying chassis, two animals, the 30 buildings and the 66 rounds.
    pub fn keeps_floors(&self) -> bool {
        !self.controller.states.get(self.machine.current).is_some_and(|s| s.mode & STATE_GROUND_CONTACTS != 0)
    }

    /// Message `0x1b` (`0x1000c990`): a push moves the position, the velocity kept; in a
    /// state with bit `0x4` it is made horizontal, its length kept up to ×4. It is added to all
    /// three of the body's matrices (`0x1000cb6b`), its step's two ends among them.
    pub fn take_push(&mut self, push: Vec3) {
        let flat = self
            .controller
            .states
            .get(self.machine.current)
            .is_some_and(|s| s.mode & STATE_GROUND_CONTACTS != 0);
        // A machine whose parent is a building takes a push that points down whole
        // (`Control.dll:0x1000c9eb`, docs/24, "Collision between objects").
        let on_building = self.hung.is_some();
        let whole = !flat || (on_building && push.z <= 0.0);
        let push = if whole { push } else { motion::horizontal(push) };
        self.from.0 += push;
        self.body.position += push;
    }

    /// The body sphere as the ground contact takes it: the centre in the model's frame
    /// (`0x1001a518`, the agent's node sphere's), and the radius (`0x1001a487`, the agent's
    /// sphere's), held to 7.5 under 20 for the contact. `node_radius` is r₂ as the contact
    /// holds it ([`crate::ground::up_bound`]).
    pub fn set_body_sphere(&mut self, centre: Vec3, radius: f32, node_radius: f32) {
        self.centre = centre;
        self.sphere_radius = radius;
        self.radius = contact_radius(radius);
        self.node_radius = node_radius;
    }

    /// The body sphere's centre in the world, through the matrix the object is posed by at the
    /// step's end (`0x1000f5c8`), its lean with it.
    pub fn sphere_centre(&self) -> Vec3 {
        self.body.position + self.body.to_world(motion::leaned(self.body.lean) * self.centre)
    }

    /// Put the body at `at`, its step's two ends alike, as a teleport writes its matrix. The faces
    /// its ground contact holds are left as they were: nothing but the attach and the contact
    /// itself writes them in `Control.dll`, so the next contact walks from where the machine was,
    /// and searches once that walk fails.
    pub fn put(&mut self, at: Vec3) {
        self.body.position = at;
        self.from.0 = at;
        self.travel = Vec3::ZERO;
    }

    /// Stand the body on the ground at once, as a mission places a unit: its lowest
    /// point on the highest face below it, or up to the contact radius above it
    /// (docs/07-objects/, "The ground datum"). For setting a scene up; the ground
    /// contact holds it from the next step.
    pub fn follow_ground(&mut self, ground: &Ground) {
        let p = self.body.position;
        if let Some(hit) = ground.below(p.x, p.y, p.z - self.base + self.radius) {
            self.put(p.with_z(hit.point.z + self.base));
            self.body.fall_speed = 0.0;
            self.ground = Some(hit);
            self.footholds.clear();
        }
    }

    /// Where the body is drawn at `t_ms`: between the step's start and end by the phase
    /// (`0x10015a50`, handed the phase and the pose's weight then by `0x100059a0`).
    ///
    /// A state driven by velocity, bit `0x10000`, goes a straight share of the step's way
    /// (`0x10015af7`-`0x10015b5c`). Any other stands where node 0's own animation has carried
    /// it by the phase, turned as the hull is drawn turned (`0x10015b65`-`0x10015ca7`): its
    /// translation in the pose the mesh plays now (`AniMesh.dll:0x10005df0`, slot 32 of the
    /// mesh's interface, which poses node 0 whatever node it is asked) less where the step's
    /// frames start it, pair A's first frame and pair B's blended by the same weight (the
    /// state's `+0x68` and `+0x84`, measured with the strides at `0x10019df0`). At the step's
    /// end that is the stride the step moved the body by. So a walker's body rises and surges
    /// within its stride as its animation has it, and its planted feet stay where they stand.
    ///
    /// The game's takt runs the move (message 1), the collision pass, whose last act is to
    /// deliver the push (message `0x1b`, `Control.dll:0x1001c318`, the queue's slot 8, at once),
    /// and only then the ground contact (message `0x1c`, `World3D.dll:0x10006ce1`); each hands
    /// the mesh its matrix as it moves the body, and `stdRenderGame` comes after all three
    /// (`iron3d.dll:0x1005ea69`, `0x1005ed4e`). So a down push on a building is lifted back in the
    /// frame it lands in and is never drawn (docs/24, "Collision between objects").
    pub fn drawn(&self, t_ms: f64) -> (Vec3, f32) {
        let s = self.phase(t_ms);
        let position = match self.animated_travel(t_ms) {
            Some(travel) => self.from.0 + self.drawn_turn(t_ms) * travel * self.stride_scale,
            None => self.from.0 + self.travel * s,
        };
        let yaw = self.from.1 + wrap_angle(self.body.yaw - self.from.1) * s;
        (position, yaw)
    }

    /// How far node 0's own animation has carried it at `t_ms` since the step's frames began, in
    /// the machine's frame (`0x10015b65`-`0x10015ca7`): `None` for a state driven by velocity,
    /// which goes straight, and for a machine with no model to pose.
    fn animated_travel(&self, t_ms: f64) -> Option<Vec3> {
        let state = self.controller.states.get(self.machine.current)?;
        let mesh = self.mesh.as_deref().filter(|m| !m.nodes.is_empty())?;
        if state.by_velocity() {
            return None;
        }
        let at = |a: f32, b: f32, w: f32| {
            let t = mesh.blended_pose(0, f64::from(a), f64::from(b), f64::from(w)).translation;
            Vec3::new(t[0] as f32, t[1] as f32, t[2] as f32)
        };
        let now = self.frames(t_ms);
        let (a, b, w) = (state.pair_a[0], state.pair_b[0], now.weight);
        Some(at(now.a, now.b, w) - (at(a, b, 0.0) * (1.0 - w) + at(a, b, 1.0) * w))
    }

    /// The hull's turn drawn at `t_ms`: its drawn yaw, its pitch and roll and its lean, blended
    /// from the step's start as the position is (docs/24, "The hull leans and rights itself"). It
    /// is the matrix the control hands the object (`0x10015cab`-`0x10015d42`, `0x10005a85`), so all
    /// that hangs on the machine and all that asks where it stands has the lean with it.
    pub fn drawn_turn(&self, t_ms: f64) -> glam::Quat {
        let s = self.phase(t_ms);
        let yaw = self.from.1 + wrap_angle(self.body.yaw - self.from.1) * s;
        let tilt = [0, 1].map(|i| self.from_tilt[i] + (self.body.tilt[i] - self.from_tilt[i]) * s);
        let lean = motion::leaned(self.from_lean).slerp(motion::leaned(self.body.lean), s);
        glam::Quat::from_rotation_z(yaw) * motion::tilted(tilt) * lean
    }

    /// The unit's heading drawn at `t_ms`: the drawn hull's yaw plus the turret's strafe
    /// offset then, which is the heading at the step's start plus the phase's share of
    /// the hull's own turn.
    pub fn drawn_heading(&self, t_ms: f64) -> f32 {
        self.from_heading + wrap_angle(self.body.heading() - self.from_heading) * self.phase(t_ms)
    }

    /// The strafe offset the turret is handed at `t_ms`, in radians (`0x10005ab8`).
    pub fn strafe_offset(&self, t_ms: f64) -> f32 {
        self.body.strafe_offset(self.phase(t_ms))
    }

    /// The step's phase at `t_ms`, 0 to 1.
    pub fn phase(&self, t_ms: f64) -> f32 {
        let m = &self.machine;
        if m.step_ms <= 0.0 { 1.0 } else { ((t_ms - m.step_start_ms) / m.step_ms).clamp(0.0, 1.0) as f32 }
    }

    /// What the mesh plays at `t_ms` (`0x100059a0`).
    pub fn frames(&self, t_ms: f64) -> Frames {
        let s = self.phase(t_ms);
        let state = &self.controller.states[self.machine.current];
        let u = (EASE * s).min(1.0);
        Frames {
            a: state.pair_a[0] + s * (state.pair_a[1] - state.pair_a[0]),
            b: state.pair_b[0] + s * (state.pair_b[1] - state.pair_b[0]),
            weight: (1.0 - u) * self.machine.q_prev + u * self.machine.q,
        }
    }
}

impl Contact {
    /// The point dropped onto the ground found under it: itself where there is none
    /// (`0x1001af72`).
    fn ground(&self) -> Vec3 {
        self.stood.on.map_or(self.at, |h| h.point)
    }

    /// That ground's normal: world up where there is none (`0x10046428`, `0x1001bfa0`).
    fn normal(&self) -> Vec3 {
        self.stood.on.map_or(Vec3::Z, |h| h.normal)
    }
}

/// The normal the contact leaves the body to be righted toward and braked by (body `+0x194`,
/// `0x1001b0d9`-`0x1001b3b3`). With two contacts or fewer it is the mean of the body sphere's
/// own and every flag-1 contact's, over their count plus one (`0x1001b0ea`); a point with no
/// face under it keeps the default, world up, and counts like any other.
///
/// With more than two (`0x1001b11a`) it is the hull's own up, turned as the ground under the
/// contacts is turned from the contacts: `up + G − C` made unit, where C is the normal of the
/// polygon the contact points make in their order and G that of their ground points, each
/// worked out edge by edge and turned to the mean's side.
fn ground_normal(body: &Stood, contacts: &[Contact], up: Vec3) -> Vec3 {
    let supports = contacts.iter().filter(|c| c.flags & CONTACT_SUPPORT != 0);
    let (sum, count) = supports
        .fold((body.on.map_or(Vec3::Z, |h| h.normal), 1.0_f32), |(sum, n), c| (sum + c.normal(), n + 1.0));
    let mean = sum / count;
    if contacts.len() <= 2 {
        return mean;
    }
    let polygon = |at: &dyn Fn(&Contact) -> Vec3| {
        let n: Vec3 = (0..contacts.len())
            .map(|i| {
                let (p, q) = (at(&contacts[i]), at(&contacts[(i + 1) % contacts.len()]));
                Vec3::new((p.y - q.y) * (p.z + q.z), (p.z - q.z) * (p.x + q.x), (p.x - q.x) * (p.y + q.y))
            })
            .sum();
        let side = mean.dot(n);
        if side == 0.0 { Vec3::ZERO } else { (n * side.signum()).normalize_or_zero() }
    };
    (up + polygon(&|c| c.ground()) - polygon(&|c| c.at)).normalize_or(mean)
}

/// An angle brought into −π..π.
pub fn wrap_angle(a: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    a - tau * ((a + std::f32::consts::PI) / tau).floor()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ground::tests::quads;
    use parkan_formats::control::{Contact, NO_EDGE, STATE_ANCHOR, STATE_BY_VELOCITY, TRIPLE_ACCELERATION};
    use parkan_formats::mesh::{Key, NO_PARENT, NO_SLOT, Node};
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

    const ALL_AXES: u32 = 0b111;
    const DT: f64 = 1000.0 / 60.0;

    /// A 1000 m level field at 0, and a post at 1000..1001 standing 100 high, so the
    /// world's box has a top well above the field.
    fn field() -> Ground {
        quads(&[
            [[0.0, 0.0, 0.0], [1000.0, 0.0, 0.0], [1000.0, 1000.0, 0.0], [0.0, 1000.0, 0.0]],
            [[1000.0, 0.0, 100.0], [1001.0, 0.0, 100.0], [1001.0, 1.0, 100.0], [1000.0, 1.0, 100.0]],
        ])
    }

    fn stand() -> State {
        State {
            flags: ALL_AXES,
            mode: STATE_ANCHOR,
            velocity: ([-0.5, -2.0, -0.5], [0.5, 2.0, 0.5]),
            pair_a: [2.0, 2.0],
            pair_b: [2.0, 2.0],
            blend: 1.0,
            length: 50.0,
            ..Default::default()
        }
    }

    /// Standing (anchor, |vy| ≤ 2, 50 ms) and walking (anchor, velocity-driven,
    /// vy 2 to 14.5, 0.5 of stride a step), each cycling on itself; the sphere, radius
    /// 2 about the origin, is only lifted out of the ground.
    fn walker(position: Vec3, yaw: f32) -> Walker {
        let walk = State {
            flags: ALL_AXES,
            mode: STATE_ANCHOR | STATE_BY_VELOCITY,
            velocity: ([-0.5, 2.0, -0.5], [0.5, 14.5, 0.5]),
            pair_a: [2.0, 2.0],
            pair_b: [5.0, 6.0],
            blend: 1.0,
            ..Default::default()
        };
        let mut c = crate::motion::tests::hero();
        c.states = vec![stand(), walk];
        c.costs = vec![0.0, 1.0, 1.0, 0.0];
        assert!(c.costs.iter().all(|&x| x < NO_EDGE));
        let strides = vec![Stride::default(), Stride { a: Vec3::ZERO, b: Vec3::new(0.0, 0.5, 0.0) }];
        Walker::with_strides(c, strides, 2.0, 0.0, position, yaw)
    }

    #[test]
    fn the_planner_spends_a_states_use_count_and_stops_choosing_it_at_zero() {
        // `0x100052fd`-`0x1000530f`: the destination anchor pays one use, and at 0 the
        // state no longer applies (`0x10001132`). Every finite count in the install is 30,
        // 20 or 10, and every one of them is on an anchor.
        let g = field();
        let mut w = walker(Vec3::new(500.0, 500.0, 2.0), 0.0);
        w.controller.states[1].uses = 2;
        // Already walking, so the walk anchor applies and standing does not.
        w.body.velocity = [0.0, 10.0, 0.0];
        w.advance(0.0, &g);
        assert_eq!((w.machine.current, w.controller.states[1].uses), (1, 1));
        // Back to standing, then forward again: the walk's second and last use.
        w.machine.current = 0;
        w.advance(w.machine.clock_ms, &g);
        assert_eq!((w.machine.current, w.controller.states[1].uses), (1, 0));
        w.machine.current = 0;
        w.advance(w.machine.clock_ms, &g);
        assert_eq!(w.machine.current, 0, "the walk is spent, so it is no longer chosen");
        w.controller.states[1].uses = UNLIMITED_USES;
        w.body.velocity = [0.0, 10.0, 0.0];
        w.advance(w.machine.clock_ms, &g);
        assert_eq!(w.machine.current, 1, "an unlimited count is never spent");
        assert_eq!(w.controller.states[1].uses, UNLIMITED_USES);
    }

    #[test]
    fn the_jitter_draws_from_the_games_own_pair_of_words() {
        // `0x100057de`-`0x1000582f`: s0 = (s0 << 1) ^ s1, then s1 = (s1 >> 1) ^ s0, and
        // the draw is the new s1 over 65536. Worked by hand from seed 1 | (2 << 16):
        // s0 = 2 ^ 2 = 0, s1 = 1 ^ 0 = 1, so the first draw is 1/65536.
        let mut w = walker(Vec3::ZERO, 0.0);
        w.machine.seed = 1 | (2 << 16);
        assert_eq!(w.random(), 1.0 / 65536.0);
        assert_eq!(w.machine.seed, 1 << 16);
        // All-zero is a fixed point, which is why the game seeds from the clock: an
        // unseeded generator would hand every jittering step the same -12.5%.
        w.machine.seed = 0;
        assert_eq!((w.random(), w.machine.seed), (0.0, 0));
        // Whatever it draws, a jittering step stays within 12.5%.
        w.machine.seed = 0x2545_F491;
        for _ in 0..1000 {
            let r = w.random();
            assert!((0.0..1.0).contains(&r) && (JITTER * (r - 0.5)).abs() <= 0.125);
        }
    }

    /// A 30° ramp rising along +y, 200 long, as a building's face with the given triangle
    /// flags standing over a field.
    fn ramp(triangle_flags: u16) -> Ground {
        let mut g = field();
        let rise = 30f32.to_radians().tan();
        let (a, b, c, d) = (
            Vec3::new(400.0, 400.0, 0.0),
            Vec3::new(600.0, 400.0, 0.0),
            Vec3::new(600.0, 600.0, 200.0 * rise),
            Vec3::new(400.0, 600.0, 200.0 * rise),
        );
        let normal = (b - a).cross(c - a).normalize();
        let face = |a, b, c| crate::solid::SolidFace {
            a,
            b,
            c,
            normal,
            triangle_flags,
            batch_flags: 0,
            surface: None,
            damage_rate: 0.0,
            skin: None,
            links: [crate::solid::NO_LINK; 3],
        };
        g.solids.push(crate::solid::Solid {
            centre: Vec3::new(500.0, 500.0, 100.0 * rise),
            radius: 160.0,
            ground: true,
            present: true,
            mass: 0.0,
            faces: vec![face(a, b, c), face(a, c, d)],
            nodes: vec![crate::solid::SolidNode {
                centre: Vec3::new(500.0, 500.0, 100.0 * rise),
                radius: 160.0,
                faces: 0..2,
                part: 0,
                node: 0,
                open: false,
                pose: None,
                scale: 1.0,
            }],
        });
        g
    }

    #[test]
    fn a_machine_hangs_on_a_building_only_inside_its_sphere_and_stays_on_what_it_hung_on() {
        // `Terrain.dll:0x100261fc`-`0x100262ae`, run in an emulator on 4000 made-up pairs: hung just
        // where the centres are nearer than the radii differ, and otherwise left as it was.
        let g = ramp(0);
        let middle = g.solids[0].centre;
        let (small, big, bigger) = (2.0, 100.0, 200.0);
        let mut w = walker(middle, 0.0);
        let mut at = |up: f32, r: f32| {
            w.put(middle + Vec3::Z * up);
            w.contact(0.0, 0.016, &g);
            assert_eq!(w.ground.and_then(|h| h.solid).map(|s| s.0), Some(0), "the face, {up} up");
            w.hang((middle + Vec3::Z * up, r), &g, |b| g.solids.get(b).map(|s| (s.centre, s.radius)));
            w.hung
        };
        let on = Some((0, 0, 0));
        // In from the open: over it, not on it, until it is down inside its 160.
        assert_eq!(at(170.0, small), None);
        assert_eq!(at(158.5, small), None);
        assert_eq!(at(157.5, small), on);
        // And up again it is the building's still, with nothing else under it.
        assert_eq!(at(400.0, small), on);
        // Off the building it is the landscape's.
        let mut w = walker(Vec3::new(100.0, 100.0, 2.0), 0.0);
        w.hung = on;
        w.contact(0.0, 0.016, &g);
        w.hang((w.body.position, small), &g, |b| g.solids.get(b).map(|s| (s.centre, s.radius)));
        assert_eq!(w.hung, None);
        // A big one has less room, and one wider than the building as much as it is wider by.
        let mut hung = |up: f32, r: f32| {
            (w.hung, w.ground) = (None, None);
            w.put(middle + Vec3::Z * up);
            w.contact(0.0, 0.016, &g);
            w.hang((middle + Vec3::Z * up, r), &g, |b| g.solids.get(b).map(|s| (s.centre, s.radius)));
            w.hung
        };
        assert_eq!([hung(59.0, big), hung(61.0, big)], [on, None]);
        assert_eq!([hung(39.0, bigger), hung(41.0, bigger)], [on, None]);
    }

    #[test]
    fn the_slope_brake_holds_a_climber_on_a_buildings_face_unless_it_is_a_walk_through_floor() {
        // `Control.dll:0x10015690`: the brake acts only while the body's `+0x1aa` is set, and
        // the ground contact sets it from the class of the face it holds, clear on class 2
        // (`0x1001a9b4`-`0x1001a9be`) -- a building's floor, triangle flag 2. A 30° climb is
        // past the hero's 0.6 rad cone's full speed (2 (cos 30° − cos 0.6) ÷ (1 − cos 0.6),
        // 0.47), so a face without the flag slows it and a floor does not.
        let climbed = |flags: u16| {
            let g = ramp(flags);
            let mut w = walker(Vec3::new(500.0, 420.0, 20.0), 0.0);
            w.follow_ground(&g);
            let start = w.body.position.y;
            w.body.command = [0.0, 1.0, 0.0];
            for frame in 0..=180 {
                w.advance(f64::from(frame) * DT, &g);
            }
            (w.body.position.y - start, w.slope_brakes)
        };
        let (floor, floor_brakes) = climbed(2);
        let (face, face_brakes) = climbed(0);
        assert!(!floor_brakes && face_brakes);
        assert!(floor > 35.0, "a walk-through floor lets it climb at speed: {floor} m in 3 s");
        assert!(face < 0.6 * floor, "any other face brakes it: {face} m against {floor}");
    }

    #[test]
    fn holding_forward_walks_at_the_top_speed_one_stride_a_step() {
        let g = field();
        let mut w = walker(Vec3::new(500.0, 500.0, 2.0), 0.0);
        w.body.command = [0.0, 1.0, 0.0];
        w.advance(1000.0, &g);
        assert_eq!(w.machine.current, 1);
        assert_eq!(w.body.velocity, [0.0, 14.0, 0.0]);
        assert!((w.machine.step_ms - 500.0 / 14.0).abs() < 1e-3, "{}", w.machine.step_ms);
        assert_eq!(w.body.position.z, 2.0, "the sphere rests on the ground");
        assert!(w.body.position.y > 500.0 + 10.0, "{}", w.body.position.y);
        w.body.command = [0.0; 3];
        w.advance(3000.0, &g);
        assert_eq!(w.machine.current, 0);
        assert_eq!(w.body.velocity, [0.0; 3]);
    }

    #[test]
    fn a_velocity_driven_step_moves_by_the_velocity_clamped_into_its_box() {
        let g = field();
        let mut w = walker(Vec3::new(500.0, 500.0, 2.0), 0.0);
        w.controller.states[1].velocity.1[1] = 10.0;
        w.machine.current = 1;
        w.body.velocity = [0.0, 14.0, 0.0];
        w.body.command = [0.0, 1.0, 0.0];
        w.advance(0.0, &g);
        let step = (w.machine.step_ms / 1000.0) as f32;
        assert!((w.step_end().y - 500.0 - 10.0 * step).abs() < 1e-4, "{}", w.step_end());
        assert_eq!(w.body.position.y, 500.0, "the step has just begun");
        assert_eq!(w.body.velocity, [0.0, 14.0, 0.0], "the integrated velocity is kept");
    }

    #[test]
    fn a_written_velocity_stands_as_it_is_but_for_the_live_top_speed_on_each_axis() {
        // `Control.dll:0x100153ec`-`0x100153f4` and `0x100158d0`-`0x100158f2`: no pull toward the
        // command and no acceleration, and the clamp. A point given too late to be reached asks for
        // any speed at all; without the clamp Mission 04's helicopter went 20 m through a wall.
        let g = field();
        let written = |velocity: Vec3| {
            let mut w = walker(Vec3::new(500.0, 500.0, 2.0), 0.0);
            w.machine.current = 1;
            let turn = Quat::from_rotation_z(w.body.yaw);
            w.drive = Some(Drive { velocity, heading: None, spin: 0.0, flags: 0, turn });
            w.advance(0.0, &g);
            (w.body.velocity, w.limits.top_speed)
        };
        let (_, top) = written(Vec3::ZERO);
        let slow = Vec3::new(0.0, top[1] / 2.0, 0.0);
        assert_eq!(written(slow).0, slow.to_array(), "reached within the one step");
        let (v, _) = written(Vec3::new(-80.0, 80.0, -36.0));
        assert_eq!(v, [-top[0].abs(), top[1].abs(), -top[2].abs()]);
    }

    /// A machine at `yaw` in state 0 of the first `n` of three anchors: a slow one, |vy| ≤ 4 for
    /// 250 ms, a between one, vy 4 to 5 for 750 ms, and a fast one, vy 5 to 30, reached through the
    /// second, every box 15 high either way and 0.5 across, as `r_b_07.ctl`'s; the live top speed
    /// is 4, 28 and 14, and the live turn rate 2 rad/s.
    fn big_flyer(n: usize, yaw: f32) -> Walker {
        let anchor = |low: f32, high: f32, length: f32| State {
            flags: ALL_AXES,
            mode: STATE_ANCHOR | STATE_BY_VELOCITY,
            velocity: ([-0.5, low, -15.0], [0.5, high, 15.0]),
            blend: 1.0,
            length,
            ..Default::default()
        };
        let mut c = crate::motion::tests::hero();
        c.states = vec![anchor(-4.0, 4.0, 250.0), anchor(4.0, 5.0, 750.0), anchor(5.0, 30.0, 0.0)];
        c.states.truncate(n);
        // `table[to][from]`: 0 from itself and 1, 1 from 0 and 2, 2 from itself and 1.
        let none = NO_EDGE;
        let table = [[1.0, 1.0, none], [1.0, none, 1.0], [none, 1.0, 1.0]];
        c.costs = table[..n].iter().flat_map(|row| row[..n].to_vec()).collect();
        let mut w =
            Walker::with_strides(c, vec![Stride::default(); n], 2.0, 0.0, Vec3::new(500.0, 500.0, 60.0), yaw);
        w.limits.top_speed = [4.0, 28.0, 14.0];
        w.limits.turn = [2.0; 3];
        w
    }

    /// The Wizard writes a velocity in the frame of the machine as it stands posed, its lean with
    /// it (`Wizard.dll:0x10001dc0`, `0x10003750`), and the step turns it back by the hull without
    /// the lean (`Control.dll:0x10014726`): a flyer nose up in a climb has some of the climb asked
    /// of it as speed ahead, and climbs the slower for it.
    #[test]
    fn a_leaning_flyer_gets_part_of_the_climb_its_wizard_asks_for_as_speed_ahead() {
        let g = field();
        let went = |lean: f32| {
            let mut w = walker(Vec3::new(500.0, 500.0, 50.0), FRAC_PI_2);
            for s in &mut w.controller.states {
                s.velocity = ([-100.0; 3], [100.0; 3]);
            }
            w.controller.triples[parkan_formats::control::TRIPLE_TOP_SPEED] = [30.0; 3];
            w.limits.top_speed = [30.0; 3];
            w.machine.current = 1;
            (w.body.lean, w.from_lean) = ([lean, 0.0, 0.0], [lean, 0.0, 0.0]);
            let asked = Vec3::new(-10.0, 0.0, 10.0);
            w.drive =
                Some(Drive { velocity: asked, heading: None, spin: 0.0, flags: 0, turn: w.drawn_turn(0.0) });
            w.advance(0.0, &g);
            w.body.to_world(Vec3::from_array(w.body.velocity))
        };
        let level = went(0.0);
        assert!((level - Vec3::new(-10.0, 0.0, 10.0)).length() < 1e-4, "level, as asked: {level}");
        let (s, c) = 0.2_f32.sin_cos();
        let up = went(-0.2);
        let want = Vec3::new(-10.0 * (c + s), 0.0, 10.0 * (c - s));
        assert!((up - want).length() < 1e-4, "nose up by 0.2: {up}, not {want}");
    }

    fn written(velocity: Vec3, yaw: f32) -> Option<Drive> {
        let turn = Quat::from_rotation_z(yaw);
        Some(Drive { velocity, heading: None, spin: 0.0, flags: 0, turn })
    }

    #[test]
    fn a_driven_machine_plans_on_the_velocity_as_written_not_as_the_live_top_speed_holds_it() {
        // `Control.dll:0x1000c2d5`, `0x1000c2f6`, `0x1000c38c`: the Wizard writes, the planner
        // tests the boxes, and only then the step holds what was written to the live top speed.
        let g = field();
        let mut w = big_flyer(3, 0.0);
        w.drive = written(Vec3::new(0.0, 26.0, -20.0), 0.0);
        for i in 0..4 {
            w.run(250.0 * f64::from(i), &g);
            assert_eq!(w.machine.current, 0, "asked down at 20 it stays in its slow anchor");
            assert_eq!(w.machine.step_ms, 250.0, "a step cut for the 14 it moves at, not the 26 asked");
            assert_eq!(w.body.velocity, [0.0, 26.0, -14.0], "held to the live top speed");
            assert!((w.travel - Vec3::new(0.0, 1.0, -3.5)).length() < 1e-5, "4 forward and 14 down");
        }
        w.drive = written(Vec3::new(0.0, 26.0, -14.9), 0.0);
        w.run(1000.0, &g);
        assert_eq!(w.machine.current, 1, "inside the fast anchor's box, on the way to it");
        w.drive = written(Vec3::new(0.0, 31.0, 0.0), 0.0);
        w.run(w.machine.clock_ms, &g);
        assert_ne!(w.machine.current, 2, "past 30 forward it fits none, whatever was queued");
        w.drive = written(Vec3::new(0.0, 29.0, 0.0), 0.0);
        for _ in 0..2 {
            w.run(w.machine.clock_ms, &g);
        }
        assert_eq!(w.machine.current, 2);
    }

    #[test]
    fn an_anchor_with_none_to_go_to_plays_its_own_cycle_in_place_of_what_was_queued() {
        // `0x1000531a`, and the queue cleared first at `0x10004f77`.
        let g = field();
        let mut w = big_flyer(3, 0.0);
        w.machine.current = 1;
        w.machine.queue = vec![2].into();
        w.drive = written(Vec3::new(0.0, 40.0, 0.0), 0.0);
        w.run(0.0, &g);
        assert_eq!((w.machine.current, w.machine.queue.as_slices().0), (0, &[1][..]), "1's way back to 1");
    }

    #[test]
    fn a_step_moves_along_the_hull_as_it_finds_it_and_turns_it_after() {
        // `0x100145b0`, `0x10014726` and `0x100058c0`: the hull's matrix is copied as the step
        // begins, the velocity goes into the world by the copy, and then the hull turns.
        let g = field();
        let mut w = big_flyer(1, 0.0);
        w.controller.states[0].velocity = ([-30.0; 3], [30.0; 3]);
        let spin = 0.5;
        w.drive = written(Vec3::new(0.0, 10.0, 0.0), 0.0).map(|d| Drive { spin, ..d });
        w.run(0.0, &g);
        assert!((w.travel - Vec3::new(0.0, 2.5, 0.0)).length() < 1e-5, "{}", w.travel);
        assert!((w.body.yaw - 0.5 * w.limits.turn[2] * 0.25).abs() < 1e-6, "{}", w.body.yaw);
        assert_eq!(w.body.spin, [0.0, 0.0, 0.5], "a fraction of the live rate, as written");
        // What the Wizard writes is in the frame of the hull it saw, and goes on along the hull as
        // it now stands.
        let yaw = w.body.yaw;
        w.drive = written(Vec3::new(0.0, 10.0, 0.0), 0.0);
        w.run(w.machine.clock_ms, &g);
        assert!((w.travel - Vec3::new(-yaw.sin(), yaw.cos(), 0.0) * 2.5).length() < 1e-5, "{}", w.travel);
    }

    #[test]
    fn only_an_anchor_plans_and_with_nothing_queued_the_state_plays_again() {
        let g = field();
        let mut w = walker(Vec3::new(500.0, 500.0, 2.0), 0.0);
        w.controller.states[1].mode = STATE_BY_VELOCITY;
        w.machine.current = 1;
        w.advance(500.0, &g);
        assert_eq!(w.machine.current, 1, "a state between anchors does not plan");
        assert!(w.machine.queue.is_empty());
        w.machine.current = 0;
        w.advance(1000.0, &g);
        assert_eq!(w.machine.current, 0, "standing still applies: its cycle");
    }

    #[test]
    fn a_state_waiting_for_a_request_code_applies_once_the_controller_holds_it() {
        let g = field();
        let mut w = walker(Vec3::new(500.0, 500.0, 2.0), 0.0);
        // Standing needs 5 m/s, which it never has; the other anchor waits for code 6.
        w.controller.states[0].velocity = ([-0.5, 5.0, -0.5], [0.5, 6.0, 0.5]);
        w.controller.states[1] = State { request: 6, ..stand() };
        w.advance(500.0, &g);
        assert_eq!(w.machine.current, 0);
        w.machine.request = 6;
        w.advance(1000.0, &g);
        assert_eq!(w.machine.current, 1);
    }

    #[test]
    fn a_pending_turn_turns_the_body_during_steps() {
        let g = field();
        let mut w = walker(Vec3::new(500.0, 500.0, 2.0), 0.0);
        w.body.pending[2] = 0.75;
        w.body.turn_pending = true;
        w.advance(500.0, &g);
        assert!((w.body.yaw - FRAC_PI_2).abs() < 1e-4, "{}", w.body.yaw);
        assert!((w.body.pending[2] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn the_hull_takes_the_whole_strafe_change_after_the_turn_clamp_and_the_turret_eases_it_back() {
        let g = field();
        let mut w = walker(Vec3::new(500.0, 500.0, 2.0), 0.0);
        w.limits.turn = [0.1; 3];
        w.body.pending[2] = 0.75;
        w.body.turn_pending = true;
        w.body.strafe = FRAC_PI_2;
        w.advance(0.0, &g);
        // One 50 ms step: the pending quarter turn pays out 0.005, the strafe all of it.
        assert!((w.body.yaw - (FRAC_PI_2 + 0.005)).abs() < 1e-5, "{}", w.body.yaw);
        assert_eq!((w.body.strafe_previous, w.body.strafe_change), (FRAC_PI_2, FRAC_PI_2));
        assert!((w.body.heading() - 0.005).abs() < 1e-5);
        let start = w.machine.step_start_ms;
        assert_eq!(w.strafe_offset(start), 0.0, "the turret still faces ahead as the step begins");
        assert!((w.strafe_offset(start + 25.0) + FRAC_PI_4).abs() < 1e-5);
        assert_eq!(w.strafe_offset(start + 50.0), -FRAC_PI_2);
        // The hull drawn at any phase plus the offset is the heading eased by the turn alone.
        let (_, yaw) = w.drawn(start + 25.0);
        assert!((yaw + w.strafe_offset(start + 25.0) - w.drawn_heading(start + 25.0)).abs() < 1e-5);
        // The next step has no change: the offset is the whole angle, held.
        w.advance(50.0, &g);
        assert_eq!(w.body.strafe_change, 0.0);
        assert_eq!(w.strafe_offset(w.machine.step_start_ms), -FRAC_PI_2);
    }

    #[test]
    fn a_body_without_contacts_is_lifted_out_of_the_ground_and_never_falls() {
        let g = field();
        let mut sunk = walker(Vec3::new(500.0, 500.0, 0.5), 0.0);
        sunk.advance(0.0, &g);
        assert_eq!(sunk.body.position.z, 2.0, "lifted by (ground - centre) + r");
        let mut high = walker(Vec3::new(500.0, 500.0, 5.0), 0.0);
        high.advance(3000.0, &g);
        assert_eq!(high.body.position.z, 5.0);
    }

    /// A body, node 0, whose frame 1 lunges it 5 forward and 0.2 up, and a leg hung from
    /// it that frame 1 lifts 0.3, with a control point 1 below each.
    fn legs() -> (Mesh, Vec<ControlPoint>) {
        let node = |parent: u16, anim_start: u16| Node {
            name: String::new(),
            flags: 0,
            parent,
            anim_start,
            fallback_key: 4,
            slot_index: [NO_SLOT; 15],
        };
        let key =
            |time: f32, translation: [f32; 3]| Key { translation, time, rotation: [1.0, 0.0, 0.0, 0.0] };
        let mesh = Mesh {
            name: "legs".into(),
            positions: Vec::new(),
            normals: Vec::new(),
            uv: Vec::new(),
            lightmap_uv: Vec::new(),
            triangles: Vec::new(),
            nodes: vec![node(NO_PARENT, 0), node(0, 2)],
            slots: Vec::new(),
            batches: Vec::new(),
            face_two_sided: Vec::new(),
            face_flags: Vec::new(),
            face_normals: Vec::new(),
            face_links: Vec::new(),
            keys: vec![
                key(0.0, [0.0; 3]),
                key(1.0, [0.0, 5.0, 0.2]),
                key(0.0, [0.0; 3]),
                key(1.0, [0.0, 0.0, 0.3]),
                key(0.0, [0.0; 3]),
            ],
            frame_map: vec![0, 1, 2, 3],
            frame_count: 2,
            sphere: None,
            corners: None,
            room_lights: Vec::new(),
        };
        let point = |node: u32| ControlPoint {
            name: String::new(),
            a: [0.0, f32::from_bits(node), f32::from_bits(node)],
            position: [0.0, 0.0, -1.0],
            direction: [0.0, 0.0, 1.0],
        };
        (mesh, vec![point(0), point(1)])
    }

    /// Standing on two contacts in 50 ms steps, the mesh posed at frame 1, which lifts
    /// the second leg.
    fn on_legs(z: f32, flags: [u32; 2]) -> Walker {
        let (mesh, points) = legs();
        let mut c = crate::motion::tests::hero();
        c.counts[1] = 2;
        let contact = |point: i32, flags: u32| Contact { point, flags, group: -1 };
        c.states = vec![State {
            mode: STATE_ANCHOR | STATE_GROUND_CONTACTS,
            pair_a: [1.0, 1.0],
            pair_b: [1.0, 1.0],
            contacts: vec![contact(0, flags[0]), contact(1, flags[1])],
            ..stand()
        }];
        c.costs = vec![0.0];
        Walker::new(c, &mesh, &points, Vec3::new(500.0, 500.0, z), 0.0)
    }

    /// A body, node 0, whose frames 0, 1 and 2 carry it 0, 1 and 2 forward, and frame 1 a
    /// metre up besides: a hop in the middle of its stride.
    fn hop() -> Mesh {
        let (mut mesh, _) = legs();
        let key =
            |time: f32, translation: [f32; 3]| Key { translation, time, rotation: [1.0, 0.0, 0.0, 0.0] };
        mesh.keys = vec![
            key(0.0, [0.0; 3]),
            key(1.0, [0.0, 1.0, 1.0]),
            key(2.0, [0.0, 2.0, 0.0]),
            key(2.0, [0.0, 2.0, 0.0]),
        ];
        mesh.nodes.truncate(1);
        mesh.nodes[0].fallback_key = 3;
        mesh.frame_map = vec![0, 1, 2];
        mesh.frame_count = 3;
        mesh
    }

    /// One anchor playing frames 0 to 2 in a 1000 ms step, moved by its stride or by its
    /// velocity.
    fn hopping(mode: u32) -> Walker {
        let mut c = crate::motion::tests::hero();
        c.counts[1] = 0;
        c.states = vec![State { pair_a: [0.0, 2.0], pair_b: [0.0, 2.0], length: 1000.0, mode, ..stand() }];
        c.costs = vec![0.0];
        Walker::new(c, &hop(), &[], Vec3::new(500.0, 500.0, 10.0), 0.0)
    }

    #[test]
    fn a_stride_is_drawn_where_node_0s_own_animation_has_got_to_and_a_velocity_state_straight() {
        // `Control.dll:0x10015b65`-`0x10015ca7`: a state without `0x10000` is put where node 0's
        // own animated travel has got to at the phase, from where the step's frames start it.
        let g = field();
        let mut w = hopping(STATE_ANCHOR);
        w.run(0.0, &g);
        let from = w.from.0;
        assert_eq!(w.step_end() - from, Vec3::new(0.0, 2.0, 0.0), "the step moves by the stride");
        let (mid, _) = w.drawn(500.0);
        assert!((mid - (from + Vec3::new(0.0, 1.0, 1.0))).length() < 1e-5, "halfway it is up the hop: {mid}");
        let (end, _) = w.drawn(1000.0);
        assert!((end - w.step_end()).length() < 1e-5, "and at the step's end where the step puts it");
        // `0x10015af7`-`0x10015b5c`: one driven by velocity goes a straight share of the way.
        let mut v = hopping(STATE_ANCHOR | STATE_BY_VELOCITY);
        v.run(0.0, &g);
        assert_eq!(v.drawn(500.0).0, v.from.0 + (v.step_end() - v.from.0) * 0.5);
    }

    #[test]
    fn a_body_on_contacts_falls_under_gravity_until_one_lands() {
        let g = field();
        let mut w = on_legs(3.0, [CONTACT_SUPPORT; 2]);
        w.run(0.0, &g);
        assert_eq!(w.body.position.z, 3.0, "a state step moves nothing down");
        w.contact(0.0, 0.05, &g);
        assert!((w.body.position.z - (3.0 - 0.0125)).abs() < 1e-6, "{}", w.body.position.z);
        assert!((w.body.fall_speed + 0.5).abs() < 1e-6);
        // `0x1001b41b`: the fall's length is the frame's, and a frame in which no state step is
        // due still runs the contact; both ends of the step go down with the body.
        w.run(49.0, &g);
        w.contact(49.0, 0.05, &g);
        assert!((w.body.position.z - (3.0 - 0.0125 - 0.0375)).abs() < 1e-5);
        assert_eq!(w.from.0.z, w.body.position.z);
        w.advance(2000.0, &g);
        // The body's point lands 1 below the origin, its lunge left out; the lifted leg
        // is 0.3 short.
        assert!((w.body.position.z - 1.0).abs() < 1e-5, "{}", w.body.position.z);
        let feet = w.feet.as_ref().unwrap();
        let last = Frames { a: 1.0, b: 1.0, weight: 1.0 };
        assert_eq!(feet.place(0, last), Some(Vec3::new(0.0, 0.0, -1.0)));
        assert_eq!(feet.place(1, last), Some(Vec3::new(0.0, 0.0, -0.7)));
        assert_eq!(w.body.fall_speed, 0.0);
        assert_eq!(w.body.ground_normal, Vec3::Z);
        w.advance(4000.0, &g);
        assert!((w.body.position.z - 1.0).abs() < 1e-5, "it stays");
    }

    #[test]
    fn only_a_flag_one_contact_holds_the_body_up_and_a_sunken_one_lifts_it() {
        let g = field();
        let mut w = on_legs(1.0, [0, CONTACT_SUPPORT]);
        w.advance(2000.0, &g);
        assert!((w.body.position.z - 0.7).abs() < 1e-5, "the lifted leg lands: {}", w.body.position.z);
        let mut sunk = on_legs(0.2, [CONTACT_SUPPORT; 2]);
        sunk.advance(0.0, &g);
        assert!((sunk.body.position.z - 1.0).abs() < 1e-5, "{}", sunk.body.position.z);
    }

    /// A contact that sits on the body and carries the second node, as every tracked
    /// chassis's `weel_*` does: the point's own axis is the model's up.
    fn on_a_belt(flags: u32, yaw: f32) -> Walker {
        let (mesh, _) = legs();
        let mut c = crate::motion::tests::hero();
        c.counts[1] = 1;
        c.states = vec![State {
            mode: STATE_ANCHOR | STATE_GROUND_CONTACTS,
            pair_a: [1.0, 1.0],
            pair_b: [1.0, 1.0],
            contacts: vec![Contact { point: 0, flags, group: -1 }],
            ..stand()
        }];
        c.costs = vec![0.0];
        let point = ControlPoint {
            name: String::new(),
            a: [0.0, f32::from_bits(0), f32::from_bits(1)],
            position: [0.0, 0.0, -1.0],
            direction: [0.0, 0.0, 1.0],
        };
        Walker::new(c, &mesh, &[point], Vec3::new(500.0, 500.0, 3.0), yaw)
    }

    #[test]
    fn a_flag_two_contact_lays_its_carrier_node_along_the_ground_and_a_flag_one_one_does_not() {
        // A 1000 m field rising 100 in x: 5.71 degrees, normal (-0.0995, 0, 0.995).
        let g =
            quads(&[[[0.0, 0.0, 0.0], [1000.0, 0.0, 100.0], [1000.0, 1000.0, 100.0], [0.0, 1000.0, 0.0]]]);
        let slope = Vec3::new(-100.0, 0.0, 1000.0).normalize();

        let mut plain = on_a_belt(CONTACT_SUPPORT, 0.0);
        plain.advance(2000.0, &g);
        assert!(plain.placed.is_empty(), "flag 1 alone leaves the node level");

        let mut belt = on_a_belt(CONTACT_SUPPORT | CONTACT_PLACE, 0.0);
        belt.advance(2000.0, &g);
        assert_eq!(belt.placed.len(), 1);
        let (node, turn) = belt.placed[0];
        assert_eq!(node, 1, "the node the point carries, not the one it sits on");
        assert!((turn * Vec3::Z - slope).length() < 1e-5, "{:?}", turn * Vec3::Z);

        // The turn is kept in the machine's own frame, so a bot facing another way tilts
        // the same amount about its own axis.
        let mut turned = on_a_belt(CONTACT_SUPPORT | CONTACT_PLACE, FRAC_PI_2);
        turned.advance(2000.0, &g);
        let (_, about) = turned.placed[0];
        let want = Quat::from_rotation_z(-FRAC_PI_2) * slope;
        assert!((about * Vec3::Z - want).length() < 1e-5, "{:?}", about * Vec3::Z);
        let angle = |q: Quat| (q * Vec3::Z).dot(Vec3::Z).acos().to_degrees();
        assert!((angle(turn) - angle(about)).abs() < 1e-4);
        assert!((angle(turn) - 5.71).abs() < 0.01, "{}", angle(turn));
    }

    /// `0x1001b11a`-`0x1001b3b3`: four wheels on four level steps of a slope leave the plane
    /// through the steps as the ground normal, where the faces' own average is straight up; and
    /// two feet keep the average.
    #[test]
    fn with_more_than_two_contacts_the_ground_normal_is_the_plane_under_them_and_not_the_faces_average() {
        let contact = |x: f32, y: f32| {
            let on = Hit {
                face: Some(0),
                laid: None,
                solid: None,
                point: Vec3::new(x, y, 0.25 * x),
                normal: Vec3::Z,
            };
            super::Contact {
                flags: CONTACT_SUPPORT,
                point: 0,
                at: Vec3::new(x, y, 0.0),
                stood: Stood { on: Some(on), held: Some(on) },
            }
        };
        let body = Stood { on: None, held: None };
        let wheels = [contact(1.0, 2.0), contact(1.0, -2.0), contact(-1.0, -2.0), contact(-1.0, 2.0)];
        let slope = Vec3::new(-0.25, 0.0, 1.0).normalize();
        let n = ground_normal(&body, &wheels, Vec3::Z);
        assert!((n - slope).length() < 1e-5, "{n} against {slope}");
        // The other way round the hull, as a walker's feet are listed, it is the same.
        let feet = wheels.into_iter().rev().collect::<Vec<_>>();
        assert!((ground_normal(&body, &feet, Vec3::Z) - slope).length() < 1e-5);
        assert_eq!(ground_normal(&body, &feet[..2], Vec3::Z), Vec3::Z, "a hero's two feet");
    }

    /// One node whose animation rolls it about x: frame 0 upright, frame 1 by 10 degrees,
    /// frame 2 by 30. A control point on it carries its own axis, the model's up.
    fn a_rolling_foot() -> (Mesh, Vec<ControlPoint>) {
        let roll = |degrees: f32| {
            let half = (degrees.to_radians() / 2.0) as f64;
            Key { translation: [0.0; 3], time: 0.0, rotation: [half.cos(), half.sin(), 0.0, 0.0] }
        };
        let keys: Vec<Key> = [0.0, 10.0, 30.0, 0.0]
            .iter()
            .enumerate()
            .map(|(i, &d)| Key { time: i.min(2) as f32, ..roll(d) })
            .collect();
        let mesh = Mesh {
            name: "foot".into(),
            positions: Vec::new(),
            normals: Vec::new(),
            uv: Vec::new(),
            lightmap_uv: Vec::new(),
            triangles: Vec::new(),
            nodes: vec![Node {
                name: String::new(),
                flags: 0,
                parent: NO_PARENT,
                anim_start: 0,
                fallback_key: 3,
                slot_index: [NO_SLOT; 15],
            }],
            slots: Vec::new(),
            batches: Vec::new(),
            face_two_sided: Vec::new(),
            face_flags: Vec::new(),
            face_normals: Vec::new(),
            face_links: Vec::new(),
            keys,
            frame_map: vec![0, 1, 2],
            frame_count: 3,
            sphere: None,
            corners: None,
            room_lights: Vec::new(),
        };
        let point = ControlPoint {
            name: String::new(),
            a: [0.0, f32::from_bits(0), f32::from_bits(0)],
            position: [0.0, 0.0, -1.0],
            direction: [0.0, 0.0, 1.0],
        };
        (mesh, vec![point])
    }

    /// A machine whose three states end on frames 0, 1 and 2 of [`a_rolling_foot`], each
    /// with one contact carrying `flags`.
    fn on_a_rolling_foot(flags: u32) -> Walker {
        let (mesh, points) = a_rolling_foot();
        let mut c = crate::motion::tests::hero();
        c.counts[1] = 1;
        c.states = (0..3)
            .map(|frame| State {
                mode: STATE_ANCHOR | STATE_GROUND_CONTACTS,
                pair_a: [frame as f32, frame as f32],
                pair_b: [frame as f32, frame as f32],
                contacts: vec![Contact { point: 0, flags, group: -1 }],
                ..stand()
            })
            .collect();
        c.costs = vec![0.0; 9];
        Walker::new(c, &mesh, &points, Vec3::new(500.0, 500.0, 3.0), 0.0)
    }

    /// `Control.dll:0x1001a331`: a contact with `CONTACT_PLACE_BY_POSE` places in the
    /// states whose last pose stands its axis within 0.05 of the model's up, and not in
    /// the ones that lean it away. That is how a walker's feet come to lie flat on the
    /// ground: 2410 of the install's 2634 contacts ask for it and none of them is
    /// authored with `CONTACT_PLACE`.
    #[test]
    fn a_contact_places_only_in_the_states_whose_last_pose_stands_its_axis_up() {
        let asked = on_a_rolling_foot(CONTACT_SUPPORT | CONTACT_PLACE_BY_POSE);
        let places: Vec<bool> =
            asked.controller.states.iter().map(|s| s.contacts[0].flags & CONTACT_PLACE != 0).collect();
        // cos 10 degrees is 0.985, within 0.05 of 1; cos 30 is 0.866 and is not.
        assert_eq!(places, [true, true, false]);

        // The control: without the flag the pose decides nothing, either way.
        let plain = on_a_rolling_foot(CONTACT_SUPPORT);
        assert!(plain.controller.states.iter().all(|s| s.contacts[0].flags & CONTACT_PLACE == 0));
        let authored = on_a_rolling_foot(CONTACT_SUPPORT | CONTACT_PLACE);
        assert!(authored.controller.states.iter().all(|s| s.contacts[0].flags & CONTACT_PLACE != 0));
    }

    /// And the flag the pose sets reaches the ground contact: on a slope the foot's node
    /// is laid along it in the states that place and left alone in the one that does not.
    #[test]
    fn a_foot_the_pose_places_is_laid_along_the_ground_and_one_it_does_not_is_left_alone() {
        let g =
            quads(&[[[0.0, 0.0, 0.0], [1000.0, 0.0, 100.0], [1000.0, 1000.0, 100.0], [0.0, 1000.0, 0.0]]]);
        let slope = Vec3::new(-100.0, 0.0, 1000.0).normalize();
        let mut w = on_a_rolling_foot(CONTACT_SUPPORT | CONTACT_PLACE_BY_POSE);
        w.machine.current = 0;
        w.advance(0.0, &g);
        assert_eq!(w.placed.len(), 1, "state 0's pose stands the axis up");
        assert!((w.placed[0].1 * Vec3::Z - slope).length() < 1e-5);
        w.machine.current = 2;
        w.advance(w.machine.clock_ms + 1.0, &g);
        assert!(w.placed.is_empty(), "state 2 leans the foot 30 degrees: it is not placed");
    }

    #[test]
    fn a_belt_on_level_ground_and_one_over_nothing_are_not_turned_at_all() {
        let mut level = on_a_belt(CONTACT_SUPPORT | CONTACT_PLACE, 0.4);
        level.advance(2000.0, &field());
        assert!((level.placed[0].1.angle_between(Quat::IDENTITY)).abs() < 1e-6);
        // Off the mesh there is no face: the node stays as it stood.
        let off = quads(&[[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 10.0, 0.0], [0.0, 10.0, 0.0]]]);
        let mut away = on_a_belt(CONTACT_SUPPORT | CONTACT_PLACE, 0.0);
        away.advance(2000.0, &off);
        assert!((away.placed[0].1.angle_between(Quat::IDENTITY)).abs() < 1e-6);
    }

    #[test]
    fn the_map_edge_keeps_the_body_inside_and_a_body_on_contacts_takes_its_push_flat() {
        let g = field();
        // The box runs to x 1001, so the side inset by 2 is at 999: 4 back and the band's 3.
        let mut w = walker(Vec3::new(1003.0, 500.0, 2.0), 0.0);
        w.keep_inside(0.0, &g);
        assert!((w.body.position.x - 996.0).abs() < 1e-4, "{}", w.body.position.x);
        // 150 is 50 above the box's top: 30 back down and the band's 3.
        let mut flyer = walker(Vec3::new(500.0, 500.0, 150.0), 0.0);
        flyer.keep_inside(0.0, &g);
        assert!((flyer.body.position.z - 117.0).abs() < 1e-4, "{}", flyer.body.position.z);
        let mut legs = on_legs(150.0, [CONTACT_SUPPORT; 2]);
        legs.keep_inside(0.0, &g);
        assert_eq!(legs.body.position, Vec3::new(500.0, 500.0, 150.0), "a push straight down is dropped");
    }

    #[test]
    fn walking_into_the_map_edge_stops_inside_its_band() {
        let g = field();
        let facing_east = -FRAC_PI_2;
        let mut w = walker(Vec3::new(850.0, 500.0, 2.0), facing_east);
        w.body.command = [0.0, 1.0, 0.0];
        let mut t = 0.0;
        while t < 20_000.0 {
            t += DT;
            w.advance(t, &g);
        }
        // 60 passes a second: the band's push matches 14 m/s some 6 m into it.
        let x = w.body.position.x;
        assert!(x > 999.0 - 80.0 && x < 999.0 - 70.0, "{x}");
    }

    #[test]
    fn between_steps_the_body_and_the_blend_are_interpolated() {
        let g = field();
        let mut w = walker(Vec3::new(500.0, 500.0, 2.0), 0.0);
        w.body.command = [0.0, 1.0, 0.0];
        w.advance(1000.0, &g);
        let mid = w.machine.step_start_ms + w.machine.step_ms / 2.0;
        let (p, _) = w.drawn(mid);
        assert!((p - (w.from.0 + w.step_end()) / 2.0).length() < 1e-4);
        w.run(mid, &g);
        assert_eq!(w.body.position, p, "where it stands now");
        let f = w.frames(mid);
        assert_eq!((f.a, f.b, f.weight), (2.0, 5.5, 1.0));
        assert_eq!(w.limits.acceleration[1], 2.0 * w.controller.triples[TRIPLE_ACCELERATION][1]);
    }

    #[test]
    fn a_blended_state_weighs_toward_b_as_speed_passes_its_box() {
        let s = State {
            flags: ALL_AXES,
            velocity: ([-0.5, 6.0, -0.5], [0.5, 14.0, 0.5]),
            blend: 0.6,
            ..Default::default()
        };
        assert_eq!(blend_weight(&s, 6.0), 0.6);
        assert_eq!(blend_weight(&s, 14.0), 1.0);
        assert!((blend_weight(&s, 10.0) - 0.8).abs() < 1e-6);
    }
}
