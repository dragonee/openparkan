//! The walker (`MWalker`): the places a walk passes, cut a few at a time into the timed points
//! its unit's Wizard follows, and the hall-way vertex the unit counts itself at. See
//! `docs/24-motion/`, "How the AI drives a machine", "A leg's time" and "The trajectory through
//! a building".

use std::collections::VecDeque;

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::wizard::{GROUND_POINT, MIN_WALK_SPEED, Point, STOP_AFTER_MS, Wizard};

/// The trajectory is grown to this many points ahead (`PathFind_MinPointInTrajectory`), in at
/// most [`GROW_TRIES`] tries a takt (`Behavior.dll:0x1003d51b`, `0x1003d537`).
pub const MIN_POINTS: usize = 3;
pub const GROW_TRIES: usize = 6;
/// A flyer's leg in the open is cut into `⌊d⌋ / 20` points when that is more than one, `d` its
/// length across the ground (`0x1003a5ea`-`0x1003a60d`). A machine whose chassis profile lacks
/// `CanFly` divides by 7777 there, so its legs are never cut.
pub const FLIGHT_POINT_SPACING: f32 = 20.0;
/// No point stands less than this after the one before it, in seconds (`0x100597e8`).
pub const MIN_STEP: f32 = 0.2;
/// Slower than this at the start of a leg, the machine turns on the spot first, and slower than
/// this at a vertex, it goes right onto it (`0x1003a84c`, `0x10040430`, `0x10040840`).
pub const AT_REST: f32 = 1.0;
/// How far short of a hall-way vertex its point stands, and how far past it the next leg's first
/// (the float at `0x10059fd8`).
pub const CORNER_CUT: f32 = 3.5;
/// A walk that ends comes with its last point twice more, 0.5 s on and 0.2 s after that
/// (`0x1003b1b6`-`0x1003b1f9`).
pub const SETTLE_MS: [f64; 2] = [500.0, 200.0];
/// Two points nearer than this are one ("two near points are equal", `0x1003a785`).
pub const SAME_POINT: f32 = 0.01;
/// A place within this of where the last leg ends, across the ground, is passed over
/// (`0x100390f0`).
pub const NEAR_PLACE: f32 = 3.0;
/// A hall-way vertex asked for by a unit already counted there, and this near it, is reached
/// (`0x1003ff0e`).
pub const ON_VERTEX: f32 = 1.0;
/// A flyer waiting at a door drops back over the vertex it counts itself at, 2 under it, when it
/// is more than 1.5 from the point 1 under it (`0x10040086`-`0x10040174`).
pub const DOOR_HOVER: (f32, f32, f32) = (1.0, 1.5, 2.0);
/// A walk planned again this near a place it was planned again at before goes round no corners.
///
/// DEPARTURE: docs/24-motion/evidence/driving.md#dropping-the-points-a-unit-has-passed -- the game
/// plans it as it did the first time, and by the read a unit whose plan turns it back shuttles
/// between two corners until a lucky draw lets it out.
pub const AGAIN_NEAR: f32 = 40.0;
/// The walker's two takt timers (behaviour `+0x938` and `+0x948`, both 7 and 7): the next is due
/// 7 × 64 ms on and a random byte × 7 × 64 ÷ 256 more.
pub const TAKT_MS: (f64, f64) = (448.0, 448.0);

/// A hall-way vertex: a building and a vertex of its hall way.
pub type OnWay = (usize, usize);

/// A place of a walk, as the global and the local path queue it (36 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub position: Vec3,
    /// The word `+0x14`: the place keeps its own height. Otherwise each point of a leg to it is
    /// raised over what lies under it, a walker's as a flyer's.
    pub level: bool,
    /// The word `+0x18`: the walk comes to rest here, as it does before a hall way's exit and on
    /// it (`0x10038570`).
    pub rest: bool,
    /// The hall-way vertex it is, `+0x1c` and `+0x20`.
    pub on: Option<OnWay>,
    /// The word `+0xc`: the areal the walk is in on its way here, the first of the step's two
    /// for a waypoint and for an exit's approach (`Behavior.dll:0x10036a2f`, `0x1003822c`), and
    /// the goal's own for the goal. None for a place the search did not give one.
    #[serde(default)]
    pub areal: Option<usize>,
    /// A point of the local path, which the generator queues itself as it takes the global
    /// queue's head (`Behavior.dll:0x10038e00`, the local queue `+0xfc`); the global queue's
    /// places are the others, and only they are asked whether a clan mate holds them.
    #[serde(default)]
    pub local: bool,
}

impl Place {
    /// A place on the ground.
    pub fn at(position: Vec3) -> Self {
        Self { position, level: false, rest: false, on: None, areal: None, local: false }
    }

    /// A vertex of a hall way.
    pub fn vertex(position: Vec3, on: OnWay) -> Self {
        Self { position, level: false, rest: false, on: Some(on), areal: None, local: false }
    }
}

/// A trajectory record: the point handed on, the hall-way vertex it stands for, and the vertex
/// whose corner it cuts (`+0x38`, set with the byte `+0x45`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Record {
    point: Point,
    on: Option<OnWay>,
    corner: Option<Vec3>,
}

/// The machine as the walker finds it (`0x10014bd0`): its place and velocity in the world, its
/// forward axis, and its live yaw rate (behaviour `+0x624`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Machine {
    pub position: Vec3,
    pub velocity: Vec3,
    pub forward: Vec3,
    pub turn_rate: f32,
    pub now_ms: f64,
}

/// What the walker asks the world while it cuts a leg.
pub trait Ways {
    /// The height a point over `at` is given ([`Place::level`] false).
    fn height(&mut self, at: Vec3) -> f32;
    /// Whether the link from vertex `from` to vertex `to` of building `building` can be walked
    /// now: none where it names no door, else whether its door stands open and still, which a
    /// door whose node is gone always does (`ArealMap.dll:0x10009b40`).
    fn door(&mut self, building: usize, from: usize, to: usize) -> Option<bool>;
    /// Open the door that link names (`MHallWay` slot 16).
    fn open(&mut self, building: usize, from: usize, to: usize);
    /// Whether a unit this one waits for holds vertex `on`: one of its own clan, for a unit whose
    /// head task is not the escape (`0x10041068`-`0x10041089`).
    fn held(&mut self, on: OnWay) -> bool;
    /// Whether any other unit holds vertex `on`, which `LockNextPath` then books not
    /// (`0x10041154`-`0x10041168`).
    fn taken(&mut self, on: OnWay) -> bool;
    /// Where vertex `on` stands.
    fn vertex(&mut self, on: OnWay) -> Option<Vec3>;
    /// The areal the areal map finds under `at` (slot `0xc0`, `0x1003d540`-`0x1003d63f`).
    fn areal(&mut self, at: Vec3) -> Option<usize>;
}

/// How long a leg takes, in seconds (`0x1003b290`, inlined at every point): twice its length over
/// the speeds at its ends, or 2 m/s, and the turn at the live rate.
pub fn leg_seconds(speeds: f32, length: f32, angle: f32, turn_rate: f32) -> f32 {
    let walk = if length > 0.0 { 2.0 / speeds.max(MIN_WALK_SPEED) * length } else { 0.0 };
    let turn = if turn_rate > 0.0 { angle / turn_rate } else { 0.0 };
    (walk + turn).max(MIN_STEP)
}

/// How long a turn on the spot takes: twice what the live rate would (`0x1003a989`,
/// `0x10040539`).
fn turn_seconds(angle: f32, turn_rate: f32) -> f32 {
    if turn_rate > 0.0 { (2.0 / turn_rate * angle).max(MIN_STEP) } else { MIN_STEP }
}

/// The angle between two directions across the ground (`0x100212a0`), 0 where either has none.
fn angle(a: Vec3, b: Vec3) -> f32 {
    let (a, b) = (a.truncate(), b.truncate());
    if a.length() * b.length() <= 1e-6 { 0.0 } else { a.angle_to(b).abs() }
}

fn later(time_ms: f64, seconds: f32) -> f64 {
    time_ms + (f64::from(seconds) * 1000.0).trunc()
}

/// A unit's walk, its walker's queues: the places still ahead, and the trajectory cut from them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Trail {
    places: VecDeque<Place>,
    records: VecDeque<Record>,
    /// The hall-way vertex the unit counts itself at, walker `+0x88` and `+0x8c`: the last point
    /// passed's. The search sets out from it (docs/24, "How a unit's place comes onto a
    /// building").
    pub on: Option<OnWay>,
    /// The walk's speed, `+0xdc`.
    speed: f32,
    /// Whether the queues were emptied since the last takt, `+0xb4`.
    emptied: bool,
    /// How many times running a point was passed too far off with no new plan between, `+0x2c`.
    pub off: u32,
    /// When each takt timer is due: the unit's full takt, and the walker's own between.
    due: [f64; 2],
    /// Walker `+0x28`: the walk was given straight, `CanFly` copied in and left set by
    /// `MWalker::SetTarget` for a flyer bound from open ground to open ground
    /// (`Behavior.dll:0x1003bb94`, `0x1003bfcc`, `0x10036915`). The local path's pass-over asks
    /// this, not `CanFly`: a flyer whose walk was searched has it clear, and is a walker to it.
    #[serde(default)]
    pub straight: bool,
    /// The hall-way vertices the unit holds (`MHallWay` slots 9 and 10, the holder each vertex
    /// keeps): booked as a run from a hall-way head, each only where no other holds it
    /// (`LockNextPath`, `0x100410c0`), and given back as the dropper passes it (`0x1003c654`,
    /// `0x1003c706`-`0x1003c785`) and all together as the walk is set afresh, the unit's place
    /// written or the queues emptied (`0x100411e0`).
    #[serde(default)]
    holds: Vec<OnWay>,
    /// How many of the places the generator has moved into the local queue (`+0xfc`, its count
    /// `+0x100`), to be cut one a try. The rest are the global queue's (`+0xe8`), each with the
    /// [`Place::local`] ones it will queue before itself.
    #[serde(default)]
    queued: usize,
    /// Where this walk was planned again for a point passed too far off, since its task gave it.
    /// Not saved: a walk taken up from a save may go round once more.
    #[serde(skip)]
    again: Vec<Vec2>,
    /// Whether it was last planned again within [`AGAIN_NEAR`] of one of them: that plan leaves out
    /// the walks round a piece's corners ([`crate::path::Graph::route_by`]).
    #[serde(skip)]
    pub onward: bool,
}

/// The points the Wizard has passed since the walker last looked: where the last of them stood,
/// whether it or the one held before it is on a building, and that one, which a reset counts the
/// unit at again (`Behavior.dll:0x1003c65c`, `0x1003c9a3`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passed {
    pub position: Vec3,
    pub on_way: bool,
    pub before: Option<OnWay>,
}

/// Which takt a frame runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takt {
    /// The unit's own: the walker's bookkeeping, the task's tick and the walker's takt.
    Full,
    /// The walker's alone (`0x100052c5`).
    Walker,
}

impl Trail {
    /// Nothing left to do: no place, no point (`0x1003dd80`).
    pub fn idle(&self) -> bool {
        self.places.is_empty() && self.records.is_empty()
    }

    /// On its last leg: no place left, and fewer than two points left to pass (`0x1003ddc0`,
    /// `0x1003ddb0`). A walk that ends at rest has its last point three times over
    /// (`0x1003b1a2`-`0x1003b1f9`), so its walker is here only as it comes to rest.
    pub fn running_out(&self) -> bool {
        self.places.is_empty() && self.records.len() < 2
    }

    /// The places still to be cut into points.
    pub fn places(&self) -> impl Iterator<Item = &Place> {
        self.places.iter()
    }

    /// Whether the unit holds hall-way vertex `on` (`MHallWay` slot 9 answers its id).
    pub fn books(&self, on: OnWay) -> bool {
        self.holds.contains(&on)
    }

    /// The vertices of the places the generator asks after, from the global queue's head: its
    /// next two places and the run of hall-way places after them (`0x10040f90`, `0x100410c0`:
    /// the loop goes on while a place has a building, or while it is one of the first two).
    pub fn run_ahead(&self) -> impl Iterator<Item = OnWay> + '_ {
        self.places
            .iter()
            .filter(|p| !p.local)
            .enumerate()
            .take_while(|(k, p)| *k < 2 || p.on.is_some())
            .filter_map(|(_, p)| p.on)
    }

    /// Which takt is due at `now_ms` (`0x10005148`, `0x100052cb`): the unit's, else the walker's,
    /// each on its own timer, `random` giving 0..1 for the byte that spreads it.
    pub fn due(&mut self, now_ms: f64, mut random: impl FnMut() -> f32) -> Option<Takt> {
        let due = |k: usize| self.due[k] == 0.0 || now_ms > self.due[k];
        let (takt, k) = [(Takt::Full, 0), (Takt::Walker, 1)].into_iter().find(|&(_, k)| due(k))?;
        self.due[k] = now_ms + TAKT_MS.0 + TAKT_MS.1 * f64::from(random());
        Some(takt)
    }

    /// A walk through `places` at `speed` (`MWalker::SetTarget`, the queues and the trajectory
    /// emptied first): its next takt stops the machine and starts it afresh, at once.
    pub fn set(&mut self, places: impl IntoIterator<Item = Place>, speed: f32) {
        // Everything it holds is given back first (`0x100411e0`, called at `0x1003bc5d`; and from
        // the clear, `0x1003c57e`, and the place written, `0x1003c4e6`, which come here too).
        self.holds.clear();
        self.places = places.into_iter().collect();
        self.records.clear();
        self.queued = 0;
        self.speed = speed;
        self.emptied = true;
        self.off = 0;
        self.due[0] = 0.0;
    }

    /// A new walk is given: what is remembered of the last one's plans goes.
    pub fn anew(&mut self) {
        self.again.clear();
        self.onward = false;
    }

    /// The walk in hand is about to be planned again from `at`, a point passed too far off.
    pub fn plan_again(&mut self, at: Vec3) {
        let at = at.truncate();
        self.onward = self.again.iter().any(|p| p.distance(at) <= AGAIN_NEAR);
        self.again.push(at);
    }

    /// The queues emptied (`0x1003c540`, and a goal refused): the machine is stopped.
    pub fn clear(&mut self) {
        self.set([], self.speed);
    }

    /// The unit's place written outright (`0x1003c3d0`), and the queues emptied.
    pub fn put(&mut self, on: Option<OnWay>) {
        self.on = on;
        self.clear();
    }

    /// Drop the points `wizard` has passed (`0x1003c5c0`): the last of them becomes where the
    /// unit counts itself. None when none was.
    pub fn pass(&mut self, wizard: &Wizard) -> Option<Passed> {
        // The place it was holding goes back first (`0x1003c654`), then each place of the stretch
        // dropped (`0x1003c706`-`0x1003c785`).
        if let Some(on) = self.on {
            self.holds.retain(|&h| h != on);
        }
        let n = self.records.len().checked_sub(wizard.held()).filter(|&n| n > 0)?;
        let last = self.records[n - 1];
        let before = self.on;
        let on_way = last.on.is_some() || before.is_some();
        self.on = last.on;
        let dropped: Vec<OnWay> = self.records.drain(..n).filter_map(|r| r.on).collect();
        self.holds.retain(|h| !dropped.contains(h));
        Some(Passed { position: last.point.position, on_way, before })
    }

    /// The walker's takt (`0x1003d280`) after [`Trail::pass`]: a walk just set stops the
    /// machine, the trajectory is grown to three points, and what the Wizard does not hold yet
    /// is handed to it. With nothing left at all it is told to stop where it stands, half its
    /// velocity on, a second later (`0x1003d7f0`).
    pub fn takt(
        &mut self,
        wizard: &mut Wizard,
        machine: &Machine,
        flyer: bool,
        animal: bool,
        ways: &mut dyn Ways,
    ) {
        let flags = if flyer { 0 } else { GROUND_POINT };
        let stop = Point {
            position: machine.position + machine.velocity * 0.5,
            velocity: Vec3::ZERO,
            heading: machine.forward,
            time_ms: machine.now_ms + STOP_AFTER_MS,
            flags: flags | 1,
        };
        if std::mem::take(&mut self.emptied) {
            if wizard.held() > 0 {
                wizard.clear();
            }
            wizard.stop_at(stop);
        }
        // Each try either cuts one place of the local queue into points or, with that queue empty,
        // runs the generator, which moves the global queue's head into it (`0x1003d6b7`-
        // `0x1003d722`): a place on open ground takes two, and one passed over takes one for nothing.
        for _ in 0..GROW_TRIES {
            if self.records.len() >= MIN_POINTS || self.places.is_empty() {
                break;
            }
            let went_on = if self.queued > 0 {
                self.cut(machine, flyer, animal, ways)
            } else {
                self.generate(machine, ways)
            };
            if !went_on {
                break;
            }
        }
        if wizard.held() == 0 && self.idle() {
            wizard.stop_at(stop);
        }
        let held = wizard.held();
        wizard
            .give(self.records.iter().skip(held).map(|r| Point { flags: r.point.flags | flags, ..r.point }));
    }

    /// Where the next leg starts: the trajectory's last record, or with none the machine.
    fn end(&self, machine: &Machine) -> Record {
        self.records.back().copied().unwrap_or(Record {
            point: Point {
                position: machine.position,
                velocity: machine.velocity,
                heading: machine.forward,
                time_ms: machine.now_ms,
                flags: 0,
            },
            on: self.on,
            corner: None,
        })
    }

    /// The local path's generator (`0x10038e00`): the global queue's head moved into the local
    /// queue behind the points that lead to it, false where the unit has to wait. It first asks
    /// whether a unit it waits for ([`Ways::held`]) holds one of the next two places or of the run
    /// of hall-way places after them, and queues nothing while one does (`0x10040f90`, asked at
    /// `0x10038ea8` and `0x1003a418`). With a head on a hall way, or a start, it then books that run
    /// for itself, each vertex no other unit holds (`LockNextPath`, `0x1003a423`;
    /// `0x10041152`-`0x100411b7`).
    ///
    /// A walker's place in another areal than the one the areal map finds under the leg's start
    /// is walked to as it is (`0x10038ed7`-`0x10038f3c`); one in that areal, and any of a walk
    /// given straight, `+0x28` set, is passed over within 3 m of the last point queued, or of the
    /// start, across the ground: it is dropped, its rest handed to that point
    /// (`0x100390a3`-`0x100390fd`, `0x1003a1f0`-`0x1003a23f`), and the try is spent all the same. A
    /// waypoint and an exit's approach carry the areal the walk is in on its way to them, the
    /// step's first, so a walker passes over one so near in its own areal; the goal carries the
    /// areal under itself, which `MWalker::SetTarget` and `AppendTarget` ask the areal map for
    /// (`0x1003bd8a`-`0x1003bdd7`, `0x1003c215`-`0x1003c259`), so a walker passes over its last
    /// place so near only where the leg starts in the same areal.
    fn generate(&mut self, machine: &Machine, ways: &mut dyn Ways) -> bool {
        let ahead: Vec<OnWay> = self.run_ahead().collect();
        if ahead.iter().any(|&v| ways.held(v)) {
            return false;
        }
        let Some(head) = self.places.iter().position(|p| !p.local) else {
            self.queued = self.places.len();
            return self.queued > 0;
        };
        let (place, from) = (self.places[head], self.end(machine));
        self.queued = head + 1;
        if place.on.is_some() || from.on.is_some() {
            for v in ahead {
                if !self.holds.contains(&v) && !ways.taken(v) {
                    self.holds.push(v);
                }
            }
            return true;
        }
        let last = head.checked_sub(1).map(|k| self.places[k].position);
        let start = last.unwrap_or(from.point.position);
        let near = (place.position - start).truncate().length() <= NEAR_PLACE;
        if near && (self.straight || place.areal.is_some() && ways.areal(start) == place.areal) {
            self.places.remove(head);
            self.queued = head;
            if let Some(k) = head.checked_sub(1) {
                self.places[k].rest |= place.rest;
            }
        }
        true
    }

    /// The local queue's head cut into points (`0x1003a480`), false where it has to wait, for a
    /// door.
    fn cut(&mut self, machine: &Machine, flyer: bool, animal: bool, ways: &mut dyn Ways) -> bool {
        let place = self.places[0];
        let from = self.end(machine);
        // The walk ends at rest, an animal's in its stride (`0x1003d675`-`0x1003d69c`).
        let last = self.places.len() == 1 && !animal;
        let end = if last || place.rest { 0.0 } else { self.speed };
        let before = (self.places.len(), self.records.len());
        if let Some(on) = place.on {
            self.hall_leg(&from, &place, on, end, machine.turn_rate, flyer, ways);
        } else {
            self.open_leg(&from, &place, end, machine.turn_rate, flyer, ways);
            self.places.pop_front();
        }
        self.queued -= before.0 - self.places.len();
        (self.places.len(), self.records.len()) != before
    }

    fn push(&mut self, point: Point, on: Option<OnWay>, corner: Option<Vec3>) {
        self.records.push_back(Record { point, on, corner });
    }

    /// A leg in the open (`0x1003a480`): a flyer's cut every 20 across the ground, each point
    /// raised unless the place keeps its own height, and timed over the straight line from the
    /// last. A cut leg turns on the spot first from rest, and its first point is timed with the
    /// turn; a leg of one point, as every walker's is, has neither.
    fn open_leg(
        &mut self,
        from: &Record,
        place: &Place,
        end: f32,
        turn_rate: f32,
        flyer: bool,
        ways: &mut dyn Ways,
    ) {
        let (start, speed) = (from.point.position, self.speed);
        let span = place.position - start;
        let cuts = if flyer { (span.truncate().length().floor() / FLIGHT_POINT_SPACING) as usize } else { 1 };
        let (mut at, mut time) = (start, from.point.time_ms);
        let mut raised = |p: Vec3| if place.level { p } else { p.with_z(ways.height(p)) };
        for k in 1..cuts {
            let to = raised(start + span * (k as f32 / cuts as f32));
            let leg = to - at;
            if leg.length() <= SAME_POINT {
                continue;
            }
            let (direction, mut entry, mut turn) = (leg.normalize(), speed, 0.0);
            if k == 1 {
                entry = from.point.velocity.length();
                turn = angle(from.point.heading, direction);
                if entry < AT_REST {
                    time = later(time, turn_seconds(turn, turn_rate));
                    let turned = Point {
                        position: start,
                        velocity: Vec3::ZERO,
                        heading: direction,
                        time_ms: time,
                        flags: 1,
                    };
                    self.push(turned, from.on, None);
                }
            }
            time = later(time, leg_seconds(entry + speed, leg.length(), turn, turn_rate));
            let velocity = direction * speed;
            self.push(
                Point { position: to, velocity, heading: velocity, time_ms: time, flags: 0 },
                None,
                None,
            );
            at = to;
        }
        let to = raised(place.position);
        let leg = to - at;
        if leg.length() <= SAME_POINT {
            return;
        }
        let direction = leg.normalize();
        time = later(time, leg_seconds(end + speed, leg.length(), 0.0, turn_rate));
        let velocity = direction * end;
        let heading = if end > 0.0 { velocity } else { direction };
        let point = Point { position: to, velocity, heading, time_ms: time, flags: 0 };
        self.push(point, None, None);
        if end < 0.1 {
            for settle in SETTLE_MS {
                time += settle;
                self.push(Point { time_ms: time, ..point }, None, None);
            }
        }
    }

    /// A leg to a hall-way vertex (`0x1003fde0`, "TrajectoryInBuilding"), at the vertex's own
    /// height. From rest it turns on the spot first. A vertex walked through at speed is rounded:
    /// its point stands 3.5 short of it and the next leg's first 3.5 past it, 7 m timed at the
    /// walk's speed, and the leg between is timed from vertex to vertex. A link with a door is
    /// not planned over while any point is still ahead: the unit comes to a stand short of it,
    /// and goes on once the door stands open, which it opens itself.
    #[allow(clippy::too_many_arguments)]
    fn hall_leg(
        &mut self,
        from: &Record,
        place: &Place,
        on: OnWay,
        end: f32,
        turn_rate: f32,
        flyer: bool,
        ways: &mut dyn Ways,
    ) {
        let (vertex, speed) = (place.position, self.speed);
        let mut leg = vertex - from.point.position;
        if let Some((building, last)) = from.on.filter(|(b, _)| *b == on.0) {
            if last == on.1 {
                if leg.length() < ON_VERTEX {
                    self.places.pop_front();
                    return;
                }
            } else if let Some(open) = ways.door(building, last, on.1)
                && !(self.records.is_empty() && open)
            {
                if self.records.is_empty() {
                    ways.open(building, last, on.1);
                    if flyer && let Some(vertex) = ways.vertex((building, last)) {
                        self.hover(from, vertex);
                    }
                }
                return;
            }
        }
        let mut time = from.point.time_ms;
        let mut turn = angle(from.point.heading, leg);
        if from.point.velocity.length() < AT_REST {
            time = later(time, turn_seconds(turn, turn_rate));
            let turned = Point {
                position: from.point.position,
                velocity: Vec3::ZERO,
                heading: leg.normalize_or_zero(),
                time_ms: time,
                flags: 1,
            };
            self.push(turned, from.on, None);
            turn = 0.0;
        }
        if let Some(corner) = from.corner {
            leg = vertex - corner;
            let direction = leg.normalize_or_zero();
            time = later(time, leg_seconds(2.0 * speed, 2.0 * CORNER_CUT, 0.0, turn_rate));
            let past = Point {
                position: corner + direction * CORNER_CUT,
                velocity: direction * speed,
                heading: direction,
                time_ms: time,
                flags: 1,
            };
            self.push(past, from.on, None);
            turn = 0.0;
        }
        let direction = leg.normalize_or_zero();
        time = later(time, leg_seconds(end + speed, leg.length(), turn, turn_rate));
        let through = end >= AT_REST;
        let position = if through { vertex - direction * CORNER_CUT } else { vertex };
        let point =
            Point { position, velocity: direction * end, heading: direction, time_ms: time, flags: 0 };
        self.push(point, Some(on), through.then_some(vertex));
        self.places.pop_front();
    }

    /// A flyer waiting at a door (`0x10040086`-`0x10040304`): back over `vertex`, the one it
    /// counts itself at, 2 under it and at rest, unless it is there already. Its heading is the
    /// way from there to where it is.
    fn hover(&mut self, from: &Record, vertex: Vec3) {
        let (under, near, at) = DOOR_HOVER;
        let off = from.point.position - (vertex - Vec3::Z * under);
        if off.length() <= near {
            return;
        }
        let point = Point {
            position: vertex - Vec3::Z * at,
            velocity: Vec3::ZERO,
            heading: off.normalize_or_zero(),
            time_ms: later(from.point.time_ms, leg_seconds(self.speed, off.length(), 0.0, 0.0)),
            flags: 0,
        };
        self.push(point, from.on, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A walk planned again where it was before is one that turns its unit back; one planned again
    /// further on, or a new walk, is planned as the first was.
    #[test]
    fn a_walk_planned_again_near_where_it_was_before_goes_round_no_corners() {
        let mut trail = Trail::default();
        let mut onward = |x: f32| {
            trail.plan_again(Vec3::new(x, 0.0, 5.0));
            trail.onward
        };
        assert!(!onward(0.0), "the first time");
        assert!(!onward(100.0), "further on");
        assert!(onward(100.0 + AGAIN_NEAR), "near the second");
        assert!(onward(-30.0), "near the first");
        assert!(!onward(300.0), "well past them");
        trail.anew();
        trail.plan_again(Vec3::ZERO);
        assert!(!trail.onward, "a new walk");
    }

    /// A world whose points stand 15 up, with one door, on the link from vertex 1 to vertex 2 of
    /// building 7.
    #[derive(Default)]
    struct World {
        open: bool,
        asked: usize,
        held: Option<OnWay>,
        taken: Option<OnWay>,
    }

    impl Ways for World {
        fn height(&mut self, _: Vec3) -> f32 {
            15.0
        }
        fn door(&mut self, building: usize, from: usize, to: usize) -> Option<bool> {
            ((building, from, to) == (7, 1, 2)).then_some(self.open)
        }
        fn open(&mut self, _: usize, _: usize, _: usize) {
            self.asked += 1;
        }
        fn held(&mut self, on: OnWay) -> bool {
            self.held == Some(on)
        }
        fn taken(&mut self, on: OnWay) -> bool {
            self.taken == Some(on) || self.held == Some(on)
        }
        fn vertex(&mut self, on: OnWay) -> Option<Vec3> {
            Some(Vec3::new(0.0, 10.0 * on.1 as f32, 15.0))
        }
        fn areal(&mut self, at: Vec3) -> Option<usize> {
            Some(usize::from(at.x >= 100.0))
        }
    }

    const RATE: f32 = 2.0;

    /// A machine at rest at `at`, facing along `forward`.
    fn machine(at: Vec3, forward: Vec3, now_ms: f64) -> Machine {
        Machine { position: at, velocity: Vec3::ZERO, forward, turn_rate: RATE, now_ms }
    }

    /// The records `walker` cuts in one takt of `machine`.
    fn cut(walker: &mut Trail, machine: &Machine, flyer: bool, world: &mut World) -> Vec<Point> {
        walker.takt(&mut Wizard::default(), machine, flyer, false, world);
        walker.records.iter().map(|r| r.point).collect()
    }

    #[test]
    fn a_walkers_leg_is_one_point_and_its_walk_ends_at_rest_and_settles() {
        // `Behavior.dll:0x1003a60f`, `0x1003aeee`: one point at each place, at the walk's speed
        // but for the last, which takes 2 × its length over the speeds at its ends.
        let mut w = Trail::default();
        w.set([Vec3::new(0.0, 40.0, 0.0), Vec3::new(30.0, 40.0, 0.0)].map(Place::at), 10.0);
        let from = machine(Vec3::new(0.0, 0.0, 15.0), Vec3::X, 1000.0);
        let points = cut(&mut w, &from, false, &mut World::default());
        assert_eq!(points.len(), 4, "{points:?}");
        // No turn on the spot and no turn in its time, though it faces a quarter off.
        assert_eq!((points[0].position, points[0].time_ms), (Vec3::new(0.0, 40.0, 15.0), 5000.0));
        assert_eq!((points[0].velocity, points[0].heading), (Vec3::Y * 10.0, Vec3::Y * 10.0));
        assert_eq!((points[1].position, points[1].time_ms), (Vec3::new(30.0, 40.0, 15.0), 11_000.0));
        assert_eq!((points[1].velocity, points[1].heading), (Vec3::ZERO, Vec3::X));
        assert_eq!([points[2].time_ms, points[3].time_ms], [11_500.0, 11_700.0]);
        assert!(points[2].position == points[1].position && points[3].position == points[1].position);
        // An animal's ends in its stride.
        let mut w = Trail::default();
        w.set([Place::at(Vec3::new(0.0, 40.0, 0.0))], 10.0);
        w.takt(&mut Wizard::default(), &from, true, true, &mut World::default());
        assert_eq!(w.records.back().unwrap().point.velocity, Vec3::Y * 10.0);
    }

    #[test]
    fn a_flyers_leg_is_cut_every_twenty_metres_and_from_rest_it_turns_on_the_spot_first() {
        // `Behavior.dll:0x1003a5ea`-`0x1003a60d`: ⌊d⌋ ÷ 20 points for a leg d across, the last
        // on its end; a climb adds nothing to d.
        let mut w = Trail::default();
        let from = machine(Vec3::new(0.0, 0.0, 15.0), Vec3::X, 0.0);
        w.set([Vec3::new(0.0, 65.9, 99.0), Vec3::new(50.0, 65.9, 0.0)].map(Place::at), 10.0);
        let points = cut(&mut w, &from, true, &mut World::default());
        assert_eq!(points.len(), 4, "{points:?}");
        // A quarter turn at 2 rad/s: twice its time on the spot, then its time again in the leg.
        let quarter = f64::from(std::f32::consts::FRAC_PI_2);
        assert_eq!((points[0].position, points[0].heading, points[0].flags), (from.position, Vec3::Y, 1));
        assert!((points[0].time_ms - quarter * 1000.0).abs() < 1.0, "{points:?}");
        let third = 65.9f64 / 3.0;
        assert!((points[1].position - Vec3::new(0.0, third as f32, 15.0)).length() < 1e-3);
        // From rest the first third takes twice its time at the walk's speed.
        assert!((points[1].time_ms - quarter * 1500.0 - third * 200.0).abs() < 2.0, "{points:?}");
        assert!((points[2].time_ms - points[1].time_ms - third * 100.0).abs() < 2.0);
        assert!(points[1..].iter().all(|p| p.velocity == Vec3::Y * 10.0 && p.flags == 0), "{points:?}");
        // One or none is the end alone, and a level place keeps its own height.
        let mut w = Trail::default();
        w.set([Place { level: true, ..Place::at(Vec3::new(0.0, 39.9, 80.0)) }], 10.0);
        let points = cut(&mut w, &from, true, &mut World::default());
        assert_eq!((points.len(), points[0].position), (3, Vec3::new(0.0, 39.9, 80.0)));
    }

    #[test]
    fn a_walker_passes_over_a_place_within_three_metres_in_the_areal_it_carries_and_a_straight_walk_any() {
        // `Behavior.dll:0x10038ed7`-`0x10038f3c`, `0x100390a3`-`0x100390fd`: the world's areal 0
        // lies under x < 100. A waypoint 2 m on that carries the areal the machine stands in is
        // passed over; one that carries the next areal is walked to, a flyer's too where its walk
        // was searched; any 2 m on is passed over on a walk given straight, walker `+0x28` set.
        let from = machine(Vec3::new(0.0, 0.0, 15.0), Vec3::Y, 0.0);
        let near = |areal| Place { areal: Some(areal), ..Place::at(Vec3::new(0.0, 2.0, 0.0)) };
        let goal = Place::at(Vec3::new(0.0, 40.0, 0.0));
        for (areal, flyer, straight, kept) in [
            (0, false, false, false),
            (1, false, false, true),
            (1, true, false, true),
            (1, true, true, false),
        ] {
            let mut w = Trail::default();
            w.set([near(areal), goal], 10.0);
            w.straight = straight;
            let points = cut(&mut w, &from, flyer, &mut World::default());
            let at_near = points.iter().any(|p| p.position.truncate() == glam::Vec2::new(0.0, 2.0));
            assert_eq!(at_near, kept, "areal {areal}, flyer {flyer}, straight {straight}: {points:?}");
        }
        // The walk's last place, the goal, carries the areal under itself: within 3 m it is passed
        // over in the areal the machine stands in, and walked to in another.
        for (areal, kept) in [(0, false), (1, true)] {
            let mut w = Trail::default();
            w.set([near(areal)], 10.0);
            let points = cut(&mut w, &from, false, &mut World::default());
            let at_near = points.iter().any(|p| p.position.truncate() == glam::Vec2::new(0.0, 2.0));
            assert_eq!(at_near, kept, "the goal in areal {areal}: {points:?}");
        }
    }

    /// Building 7's vertices 0 to 3, 10 apart up +y.
    fn vertices() -> Vec<Place> {
        (0..4).map(|v| Place::vertex(Vec3::new(0.0, 10.0 * v as f32, 15.0), (7, v))).collect()
    }

    #[test]
    fn a_takt_grows_the_trajectory_in_six_tries_two_a_place_and_one_for_a_place_passed_over() {
        // `Behavior.dll:0x1003d534`-`0x1003d53a`: each try cuts the local queue's head, or with
        // that queue empty runs the generator (`0x1003d6b7`-`0x1003d722`), which answers 1 for a
        // head it drops as well (`0x1003a453`). So three places are what a takt has tries for, and
        // one within 3 m of the last on the way costs the third point.
        let from = machine(Vec3::new(0.0, 0.0, 15.0), Vec3::X, 0.0);
        let place = |x: f32| Place { areal: Some(0), ..Place::at(Vec3::new(x, 0.0, 0.0)) };
        let points = |xs: &[f32]| {
            let mut w = Trail::default();
            w.set(xs.iter().map(|&x| place(x)), 10.0);
            let ends: Vec<f32> =
                cut(&mut w, &from, false, &mut World::default()).iter().map(|p| p.position.x).collect();
            (ends, w.places.len())
        };
        assert_eq!(points(&[20.0, 40.0, 60.0, 80.0]), (vec![20.0, 40.0, 60.0], 1));
        assert_eq!(points(&[20.0, 22.0, 60.0, 80.0]), (vec![20.0, 60.0], 1), "the last one queued, not cut");
        // A place the walk rests at, dropped behind a point of the local path, leaves its rest to
        // that point (`0x1003a207`-`0x1003a227`), and the walk's last leaves it the end.
        let near = Place { local: true, ..place(20.0) };
        let mut w = Trail::default();
        w.set([near, Place { rest: true, ..place(22.0) }, place(60.0)], 10.0);
        let rest = cut(&mut w, &from, false, &mut World::default());
        assert_eq!((rest[0].position.x, rest[0].velocity), (20.0, Vec3::ZERO));
        w.set([near, place(22.0)], 10.0);
        let end = cut(&mut w, &from, false, &mut World::default());
        assert_eq!((end[0].position.x, end[0].velocity, end.len()), (20.0, Vec3::ZERO, 3));
    }

    #[test]
    fn a_way_through_a_building_rounds_its_vertices_and_is_timed_from_one_to_the_next() {
        // `Behavior.dll:0x1003fde0`, counted at vertex 2 and bound on to 3, 4 and 5.
        let mut w = Trail { on: Some((7, 2)), ..Trail::default() };
        let at = |v: usize, x: f32, y: f32| Place::vertex(Vec3::new(x, y, 15.0), (7, v));
        w.set([at(3, 0.0, 20.0), at(4, 20.0, 20.0), at(5, 20.0, 60.0)], 10.0);
        let from = machine(Vec3::new(0.0, 0.0, 15.0), Vec3::Y, 0.0);
        let points = cut(&mut w, &from, true, &mut World::default());
        // A turn on the spot of nothing, then vertex 3 cut 3.5 short, then 3.5 past it, 0.7 s on
        // for the 7 m between, and vertex 4 cut the same.
        let want = [(0.0, 0.0, 200.0), (0.0, 16.5, 2200.0), (3.5, 20.0, 2900.0), (16.5, 20.0, 4900.0)];
        assert_eq!(points.len(), want.len(), "{points:?}");
        for (p, (x, y, t)) in points.iter().zip(want) {
            assert!((p.position - Vec3::new(x, y, 15.0)).length() < 1e-3, "{points:?}");
            assert!((p.time_ms - t).abs() < 2.0, "{points:?}");
        }
        assert_eq!((points[1].velocity, points[2].velocity), (Vec3::Y * 10.0, Vec3::X * 10.0));
        assert_eq!(w.records[2].on, Some((7, 3)), "still counted at the vertex it rounds");
        assert_eq!(w.records[3].on, Some((7, 4)));
        // At the vertex it is asked for already there is nothing to walk (`0x1003ff0e`).
        let mut w = Trail { on: Some((7, 3)), ..Trail::default() };
        w.set([at(3, 0.0, 20.0)], 10.0);
        let there = machine(Vec3::new(0.0, 19.5, 15.0), Vec3::Y, 0.0);
        assert!(cut(&mut w, &there, true, &mut World::default()).is_empty() && w.idle());
    }

    #[test]
    fn a_unit_stands_short_of_a_shut_door_with_its_points_run_out_and_opens_it() {
        let mut world = World::default();
        let mut wizard = Wizard::default();
        let mut w = Trail { on: Some((7, 0)), ..Trail::default() };
        w.set(vertices().into_iter().skip(1), 10.0);
        let dt = 1000.0 / 60.0;
        let (mut at, mut t, mut opened) = (Vec3::new(0.0, 0.0, 15.0), 0.0, None);
        while !w.idle() && t < 30_000.0 {
            let drive = wizard.takt(t, at, glam::Quat::IDENTITY, dt, RATE);
            at += drive.velocity * (dt / 1000.0) as f32;
            w.pass(&wizard);
            let here = Machine { velocity: drive.velocity, ..machine(at, Vec3::Y, t) };
            w.takt(&mut wizard, &here, false, false, &mut world);
            if world.asked > 0 && opened.is_none() {
                assert!(w.records.is_empty(), "asked only with nothing ahead");
                assert!((at.y - 6.5).abs() < 1.0, "short of vertex 1: {at}");
                assert_eq!(w.on, Some((7, 1)), "and counted there");
                opened = Some(t);
            }
            if opened.is_some_and(|o| t > o + 2500.0) {
                world.open = true;
            }
            if !world.open {
                assert!(at.y < 8.0, "it waits: {at}");
            }
            t += dt;
        }
        assert!(w.idle() && (at.y - 30.0).abs() < 0.5, "through and at vertex 3: {at} at {t}");
        // A unit waits where one it waits for holds a vertex ahead (`0x10040f90`).
        let mut w = Trail { on: Some((7, 2)), ..Trail::default() };
        w.set(vertices().into_iter().skip(3), 10.0);
        let mut taken = World { held: Some((7, 3)), ..World::default() };
        assert!(cut(&mut w, &machine(at, Vec3::Y, 0.0), false, &mut taken).is_empty() && !w.idle());
    }

    #[test]
    fn a_walker_books_the_run_from_a_hall_way_head_and_gives_each_vertex_back_as_it_passes_it() {
        // Two places on the ground and then building 7's vertices 1 to 3. From the ground the
        // walker books nothing; once the global queue's head is a vertex it books the run ahead
        // (`LockNextPath`, `0x1003a423`), each only where no other unit holds it, and the dropper
        // hands each back as the Wizard passes it (`0x1003c706`-`0x1003c785`).
        let ground = |y: f32| Place::at(Vec3::new(0.0, y, 15.0));
        let mut w = Trail::default();
        w.set(
            [ground(-30.0), ground(-20.0), ground(-10.0), vertices()[1], vertices()[2], vertices()[3]],
            10.0,
        );
        let mut world = World { taken: Some((7, 3)), ..World::default() };
        let start = machine(Vec3::new(0.0, -40.0, 15.0), Vec3::Y, 0.0);
        w.takt(&mut Wizard::default(), &start, false, false, &mut world);
        assert!(w.holds.is_empty(), "nothing booked from the ground: {:?}", w.holds);
        assert!(w.generate(&start, &mut world));
        w.cut(&start, false, false, &mut world);
        assert_eq!(w.holds, [(7, 1), (7, 2)], "the run but the vertex another holds");
        // The Wizard past the first vertex's point: it goes back, the second stays held.
        let first = w.records.iter().position(|r| r.on == Some((7, 1))).expect("cut");
        let mut ahead = Wizard::default();
        ahead.give(w.records.iter().skip(first + 1).map(|r| r.point));
        let passed = w.pass(&ahead).expect("points passed");
        assert_eq!(w.holds, [(7, 2)]);
        // It counts itself there, and a reset would have it where it was (`0x1003c9a3`): the ground.
        assert_eq!((w.on, passed.before), (Some((7, 1)), None));
        // A walk set afresh gives everything back (`0x100411e0`, from `SetTarget` at `0x1003bc5d`).
        w.set([ground(0.0)], 10.0);
        assert!(w.holds.is_empty());
    }

    #[test]
    fn a_walker_waits_for_its_clan_mates_vertex_among_its_next_two_places_but_not_its_local_points() {
        // The generator's first test asks the global queue's next two places and the hall-way
        // run after them (`0x10040f90`, `0x10038ea8`): a vertex two global places on stops it,
        // whatever local points lie before them, and one three places on does not.
        let ground = |y: f32| Place::at(Vec3::new(0.0, y, 15.0));
        let local = |y: f32| Place { local: true, ..ground(y) };
        let held = || World { held: Some((7, 3)), ..World::default() };
        let start = machine(Vec3::new(0.0, -40.0, 15.0), Vec3::Y, 0.0);
        let mut w = Trail::default();
        w.set([ground(-30.0), local(-25.0), local(-15.0), vertices()[3]], 10.0);
        assert!(cut(&mut w, &start, false, &mut held()).is_empty() && !w.idle());
        let mut w = Trail::default();
        w.set([ground(-30.0), ground(-20.0), ground(-10.0), vertices()[3]], 10.0);
        assert!(!cut(&mut w, &start, false, &mut held()).is_empty());
    }
}
