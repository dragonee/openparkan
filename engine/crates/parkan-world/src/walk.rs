//! A unit's walker in the world: its task's walks planned by the search, their places cut into
//! points as the unit comes along them, over its building's floors and through its doors, and the
//! points its Wizard has passed kept account of. See `docs/24-motion/`, "How the AI drives a
//! machine" and "Dropping the points a unit has passed".

use glam::Vec3;
use parkan_formats::hallway::Gate;
use parkan_formats::mission::KIND_BUILDING;
use parkan_sim::behaviour::{Task, Walk};
use parkan_sim::orders::{self, Order, Target};
use parkan_sim::path::Refusal;
use parkan_sim::walker::{Machine, OnWay, Place, Takt, Ways};
use parkan_sim::wizard::walk_speed;

use crate::capture::xorshift;
use crate::play::{BUILDING_BRIDGE, CLASS_ANIMAL, Play, SPEED_MAXIMUM_FACTOR};
use crate::robot::ByTarget;

/// How far from a point passed a unit may stand before it plans again (`Behavior.dll:0x1003c82a`),
/// and the least it may while its place is on a building, where the bar is its node sphere's
/// radius (`0x1003c855`).
pub const OFF_TRACK: f32 = 10.0;
pub const OFF_TRACK_INSIDE: f32 = 2.5;

/// The world a trail of robot target `unit` asks about.
struct World<'a> {
    play: &'a mut Play,
    unit: usize,
    flyer: bool,
    /// Whether the unit's Type is `CLASS_ANIMAL` and nothing else, the walker's test for an
    /// animal's heights (`Behavior.dll:0x10040f52`, a `cmp`), which all 29 placed animals meet.
    animal: bool,
}

impl Ways for World<'_> {
    /// The walker's height for a point whose place does not keep its own (`Behavior.dll:0x10040f20`):
    /// the ground under it and 15, and for an animal 30 and up to 50 more ([`Play::flight_height`]).
    /// A walker's points are raised as a flyer's are, the call gated by the place's `+0x14` alone
    /// (`0x1003a726`, `0x1003ac3f`, `0x1003aefe`), so a tushkan's and a lobster's stand 45 to 95 m
    /// up too; a walker feels them only through its leg's direction and time, both taken in three
    /// dimensions (`0x1003a74b`-`0x1003a7f5`), `0x3030` zeroing its climb (docs/24, "A walking
    /// animal's points").
    fn height(&mut self, at: Vec3) -> f32 {
        self.play.flight_height(at.x, at.y, self.animal)
    }

    /// `MHallWay` slot 15 (`ArealMap.dll:0x10009cb0`): a door gate passes where its door stands
    /// open and still, or its node is gone ([`crate::buildings::Building::gate_passes`]).
    fn door(&mut self, building: usize, from: usize, to: usize) -> Option<bool> {
        let gates = self.play.link_gates(building, from, to)?;
        if gates == [Gate::Clear; 2] {
            return None;
        }
        let play = &*self.play;
        let doors = play.buildings.iter().find(|b| b.target == building);
        let part =
            |b: &crate::buildings::Building| play.battle.combat.targets.get(b.target)?.parts.get(b.part);
        let passes = |gate: Gate| match gate {
            Gate::Clear => true,
            Gate::Never => false,
            Gate::Door(node) => {
                doors.is_some_and(|b| part(b).is_some_and(|p| b.gate_passes(p, node as usize)))
            }
        };
        Some(passes(gates[0]) || (self.flyer && passes(gates[1])))
    }

    fn open(&mut self, building: usize, from: usize, to: usize) {
        let gates = self.play.link_gates(building, from, to).unwrap_or([Gate::Clear; 2]);
        if let Some(b) = self.play.buildings.iter_mut().find(|b| b.target == building) {
            for gate in gates {
                if let Gate::Door(node) = gate {
                    b.open_door(node as usize);
                }
            }
        }
    }

    /// A unit waits for its own clan's, unless its head task is the escape, order 20, which walks
    /// on over a vertex another holds (`Behavior.dll:0x10041068`-`0x10041089`: a holder of another
    /// clan is passed over, one of its own makes the check answer 1 for any head task but type
    /// `0x14`). A destroyed unit holds nothing, its walker emptied (`0x1003c540`, `0x100411e0`).
    fn held(&mut self, on: OnWay) -> bool {
        let play = &*self.play;
        let escaping =
            play.robots.of(self.unit).is_some_and(|r| matches!(r.behaviour.task(), Task::Leave { .. }));
        !escaping
            && play.robots.iter().any(|(t, r)| {
                *t != self.unit
                    && play.units[*t].clan == play.units[self.unit].clan
                    && play.battle.combat.targets.get(*t).is_some_and(|x| x.alive)
                    && r.trail.books(on)
            })
    }

    /// Any other unit's, whatever its clan (`0x10041154`-`0x10041168`).
    fn taken(&mut self, on: OnWay) -> bool {
        let play = &*self.play;
        play.robots.iter().any(|(t, r)| {
            *t != self.unit
                && play.battle.combat.targets.get(*t).is_some_and(|x| x.alive)
                && r.trail.books(on)
        })
    }

    fn vertex(&mut self, (building, vertex): OnWay) -> Option<Vec3> {
        self.play.hall_way_points(building)?.1.get(vertex).copied().flatten()
    }

    fn areal(&mut self, at: Vec3) -> Option<usize> {
        self.play.graph.as_ref()?.areal_at(at.x, at.y)
    }
}

impl Play {
    /// What building `b`'s link between vertices `from` and `to` asks of its door, each way.
    fn link_gates(&mut self, b: usize, from: usize, to: usize) -> Option<[Gate; 2]> {
        let (h, _) = self.hall_way_points(b)?;
        let ends = |l: &&parkan_formats::hallway::Link| {
            let (a, c) = (l.start as usize, l.end as usize);
            (a, c) == (from, to) || (a, c) == (to, from)
        };
        h.links.iter().find(ends).map(parkan_formats::hallway::Link::gates)
    }

    /// Which of robot `r`'s takts this frame runs. In either a unit idle where no walk starts is
    /// walked out first (`0x1003dde0`); in a full one the points its Wizard has passed are looked
    /// at before that, and whether its walker is done is kept for its tasks.
    pub(crate) fn walk_due(&mut self, r: usize) -> Option<Takt> {
        let now = self.robots[r].1.time_ms;
        let Play { robots, walk_seed, .. } = self;
        let due = robots[r].1.trail.due(now, || xorshift(walk_seed))?;
        if due == Takt::Full {
            self.pass_points(r);
        }
        if let Some(refusal) = self.stands_in(r) {
            self.leave_ground(r, refusal);
        }
        if due == Takt::Full {
            let robot = &mut self.robots[r].1;
            robot.walk_done = robot.trail.idle();
            robot.walk_running_out = robot.trail.running_out();
            robot.task_takt_ms = Some(now);
        }
        Some(due)
    }

    /// The points robot `r`'s Wizard has passed since it last looked (`Behavior.dll:0x1003c5c0`),
    /// and the walk asked for while it was walking out, once it is out (`0x1003cf4a`).
    fn pass_points(&mut self, r: usize) {
        self.count_points(r);
        let robot = &mut self.robots[r].1;
        if robot.walking_out && robot.trail.idle() {
            robot.walking_out = false;
            if let Some(walk) = robot.walk_parked.take() {
                self.set_target(r, walk);
            }
        }
    }

    /// The last point passed becomes robot `r`'s walker's place. One passed too far from the machine is
    /// counted, and the walk is planned again by the next takt ([`Play::walk`]); a second counted
    /// before that puts the unit on its building's hall way first, "RESET PATH !!!"
    /// (`0x1003ca34`): the nearest vertex of the node it stands on, and never on a bridge.
    fn count_points(&mut self, r: usize) {
        let robot = &mut self.robots[r].1;
        let Some(passed) = robot.trail.pass(&robot.wizard) else { return };
        let bar = if passed.on_way { robot.pair.1.max(OFF_TRACK_INSIDE) } else { OFF_TRACK };
        let at = robot.walker.body.position;
        if passed.position.truncate().distance(at.truncate()) <= bar {
            robot.trail.off = 0;
            return;
        }
        robot.trail.off += 1;
        if robot.trail.off < 2 || robot.walking_out {
            return;
        }
        // It counts itself where it did before the points just passed (`0x1003c9a3`-`0x1003c9ec`),
        // unless a vertex takes it.
        robot.trail.on = passed.before;
        if let Some((b, part, node)) = self.standing_on(r)
            && self.units[b].type_word != BUILDING_BRIDGE
        {
            self.put_on_way(r, b, part, node);
        }
        if let Some(walk) = self.robots[r].1.walk {
            self.robots[r].1.trail.plan_again(at);
            self.set_target(r, walk);
        }
    }

    /// Robot `r`'s walker after its task's tick: the walk the task asks for planned, or with none
    /// the one it holds planned again where a point was passed too far off (`0x1003f3a0`); its
    /// trajectory grown and handed to its Wizard, which writes the machine's drive before each of
    /// its state steps ([`crate::robot::Robot::advance`]). What is asked of a unit walking out of a
    /// hole or off a non-walkable areal (walker `+0x164`) waits until it is out.
    pub(crate) fn walk(&mut self, r: usize, walk: Walk, due: Option<Takt>) {
        let robot = &mut self.robots[r].1;
        let mut set = false;
        match walk {
            Walk::Keep => {}
            _ if robot.walking_out => {
                if walk != Walk::Clear {
                    (robot.walk, robot.walk_parked) = (Some(walk), Some(walk));
                }
            }
            Walk::Clear => {
                robot.walk = None;
                if !robot.trail.idle() {
                    robot.trail.clear();
                    set = true;
                }
            }
            _ => {
                robot.trail.anew();
                robot.walk = Some(walk);
                self.set_target(r, walk);
                set = true;
            }
        }
        if !set && due.is_some() && self.robots[r].1.trail.off > 0 && !self.robots[r].1.walking_out {
            match self.robots[r].1.walk {
                Some(walk) => {
                    let robot = &mut self.robots[r].1;
                    robot.trail.plan_again(robot.walker.body.position);
                    self.set_target(r, walk);
                }
                None => self.robots[r].1.trail.off = 0,
            }
        }
        if due == Some(Takt::Walker) {
            self.pass_points(r);
        }
        let (t, robot) = &mut self.robots[r];
        let (t, flyer) = (*t, robot.flyer);
        let animal = self.units[t].type_word & CLASS_ANIMAL != 0;
        // The walker's points and its stops are timed in whole milliseconds, as the Wizard's
        // clock is ([`parkan_sim::wizard::Wizard::takt`]).
        let now = robot.time_ms.round();
        let (at, forward) = (robot.walker.body.position, robot.walker.body.forward());
        if set || due.is_some() {
            let machine = Machine {
                position: at,
                // Property `0x27` (`Behavior.dll:0x10014ca9`): the speed the last step moved at, in
                // its state's box, not the one asked for.
                velocity: robot.velocity,
                forward,
                turn_rate: robot.walker.limits.turn[2].abs(),
                now_ms: now,
            };
            let (mut trail, mut wizard) =
                (std::mem::take(&mut robot.trail), std::mem::take(&mut robot.wizard));
            let heights = self.units[t].type_word == CLASS_ANIMAL;
            let mut world = World { play: self, unit: t, flyer, animal: heights };
            trail.takt(&mut wizard, &machine, flyer, animal, &mut world);
            let robot = &mut self.robots[r].1;
            (robot.trail, robot.wizard) = (trail, wizard);
        }
        self.robots[r].1.driven = true;
    }

    /// `MWalker::SetTarget` (`0x1003bad0`) for robot `r`'s `walk`: its queues emptied, the speed
    /// held ([`walk_speed`]) and the way searched out. A flyer that counts itself at no building's
    /// vertex, bound for open ground, goes straight, and so does anyone on a map with no areal
    /// map. A goal refused leaves the queues empty, and the machine is stopped; a unit that stands
    /// where the search has no node walks out of it first, the walk waiting until it is out.
    fn set_target(&mut self, r: usize, walk: Walk) {
        let (t, robot) = &self.robots[r];
        let (t, at) = (*t, robot.walker.body.position);
        let (top, low) =
            (robot.walker.limits.top_speed[1].abs(), robot.walker.controller.triples[1][1].abs());
        // A goal carries the areal under itself (`0x1003bd8a`-`0x1003bdd7`).
        let straight =
            |goal: Vec3, level: bool, areal: Option<usize>| vec![Place { level, areal, ..Place::at(goal) }];
        // Walker `+0x28`, `CanFly` copied in (`0x1003bb94`), stays set only where no search runs
        // for a flyer, bound from open ground to open ground (`0x1003bfc4`-`0x1003bfcc`).
        let flyer = robot.flyer;
        let (found, share, given_straight) = match walk {
            Walk::Keep | Walk::Clear => return,
            Walk::To(goal, share) | Walk::Level(goal, share) => {
                let level = matches!(walk, Walk::Level(..));
                let areal = self.graph.as_ref().and_then(|g| g.areal_at(goal.x, goal.y));
                match self.walker_search(t, at, goal) {
                    Some(found) => (found, share, false),
                    None => (Ok(straight(goal, level, areal)), share, flyer),
                }
            }
            Walk::Inside(id, goal, share) => {
                let areal = self.graph.as_ref().and_then(|g| g.areal_at(goal.x, goal.y));
                let b = self.units.iter().position(|u| u.logical_id == id && u.kind == KIND_BUILDING);
                let found = b.and_then(|b| self.search_in(t, b, at, goal));
                (found.unwrap_or_else(|| Ok(straight(goal, true, areal))), share, false)
            }
        };
        let robot = &mut self.robots[r].1;
        robot.trail.straight = given_straight;
        (robot.walk_done, robot.walk_running_out, robot.walk_refused) = (false, false, false);
        match found {
            Ok(places) => {
                robot.trail.set(places, walk_speed(share * top, top, low, SPEED_MAXIMUM_FACTOR));
            }
            Err(refusal) => {
                robot.trail.clear();
                let out =
                    matches!(refusal, Refusal::Obstacle | Refusal::Stranded) && self.leave_ground(r, refusal);
                let robot = &mut self.robots[r].1;
                if out {
                    robot.walk_parked = Some(walk);
                } else {
                    robot.walk_refused = true;
                }
            }
        }
    }

    /// What robot `r`, idle and counted at no building's vertex, stands in that it is to walk out
    /// of, whatever its task but a shutdown (`0x1003dde0`), once it is able to move at all
    /// (`0x100051b0`-`0x100051d8`): a hole of the areals, or an areal no link leaves.
    fn stands_in(&self, r: usize) -> Option<Refusal> {
        let robot = &self.robots[r].1;
        let at = robot.walker.body.position;
        let (top, low) =
            (robot.walker.limits.top_speed[1].abs(), robot.walker.controller.triples[1][1].abs());
        let idle = robot.trail.idle()
            && robot.trail.on.is_none()
            && !robot.walking_out
            && top > 0.5
            && top > low
            && robot.behaviour.task() != Task::Shutdown;
        let graph = self.graph.as_ref().filter(|_| idle)?;
        if graph.in_footprint(at.x, at.y) {
            Some(Refusal::Obstacle)
        } else if graph.areal_at(at.x, at.y).is_some() && !graph.usable(at.x, at.y) {
            Some(Refusal::Stranded)
        } else {
            None
        }
    }

    /// Robot `r` sent straight out of what `refusal` says it stands in (docs/24, "Walking out"),
    /// walker `+0x164` set; false where there is no way out. A flyer over an areal no link leaves
    /// is given the escape instead, first in its list, and only with no order or a stop
    /// (`0x1003e15e`-`0x1003e252`): never an animal, which is made with the order to migrate.
    fn leave_ground(&mut self, r: usize, refusal: Refusal) -> bool {
        let (t, at) = (self.robots[r].0, self.robots[r].1.walker.body.position);
        if refusal == Refusal::Stranded && self.robots[r].1.flyer {
            let animal = self.units[t].type_word & CLASS_ANIMAL != 0;
            let behaviour = &mut self.robots[r].1.behaviour;
            if behaviour.task() == Task::Stop && !animal {
                let leave = Order { code: orders::LEAVE, parameter: 0, target: Target::NotDefined };
                behaviour.insert_order(&leave, orders::INSERT_TO_START);
            }
            return false;
        }
        let Some((out, speed)) = self.walk_out_of(t, at, refusal) else { return false };
        let areal = self.graph.as_ref().and_then(|g| g.areal_at(out.x, out.y));
        let robot = &mut self.robots[r].1;
        robot.trail.set([Place { areal, ..Place::at(out) }], speed);
        robot.walking_out = true;
        true
    }
}
