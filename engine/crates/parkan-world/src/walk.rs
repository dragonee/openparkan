//! A unit's walker in the world: its task's walks planned by the search, their places cut into
//! points as the unit comes along them, over its building's floors and through its doors, and the
//! points its Wizard has passed kept account of. See `docs/24-motion.md`, "How the AI drives a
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
use crate::play::{BUILDING_BRIDGE, CLASS_ANIMAL, FLIGHT_CLEARANCE, Play, SPEED_MAXIMUM_FACTOR};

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
    animal: bool,
}

impl Ways for World<'_> {
    /// STAND-IN: docs/24-motion.md#a-flyers-walk-points--read-and-measured -- the walker stands an
    /// animal's points 30 to 80 m higher still (`0x10040f52`-`0x10040f7c`,
    /// [`Play::flight_height`]), which carries Mission 02's grazing medusas 5.6 m up in two
    /// minutes, and a fought one 30 to 50 m up to graze on in the air, the Wizard's descent
    /// fitting no moving state; the player remembers the game's staying where they hover until
    /// provoked, never flying (2026-09-22), and what holds them is not read. An animal's points
    /// keep the walk's own height, at least 15 over the ground under them, as every flyer's did
    /// before the read.
    fn height(&mut self, at: Vec3) -> f32 {
        if self.animal {
            let floor = self.play.ground.below(at.x, at.y, 10_000.0).map_or(at.z, |h| h.point.z);
            return at.z.max(floor + FLIGHT_CLEARANCE);
        }
        self.play.flight_height(at.x, at.y, false)
    }

    fn door(&mut self, building: usize, from: usize, to: usize) -> Option<bool> {
        let gates = self.play.link_gates(building, from, to)?;
        if gates == [Gate::Clear; 2] {
            return None;
        }
        let doors = self.play.buildings.iter().find(|b| b.target == building);
        let passes = |gate: Gate| match gate {
            Gate::Clear => true,
            Gate::Never => false,
            Gate::Door(node) => doors.is_some_and(|b| b.open_door_node(node as usize)),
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

    /// Only an escaping unit waits, and only for its own clan's (`Behavior.dll:0x10041060`,
    /// `0x10041086`): anyone else walks on over a vertex another holds.
    fn held(&mut self, on: OnWay) -> bool {
        let play = &*self.play;
        let escaping = play
            .robots
            .iter()
            .any(|(t, r)| *t == self.unit && matches!(r.behaviour.task(), Task::Leave { .. }));
        escaping
            && play.robots.iter().any(|(t, r)| {
                *t != self.unit
                    && play.units[*t].clan == play.units[self.unit].clan
                    && play.battle.combat.targets.get(*t).is_some_and(|x| x.alive)
                    && r.trail.books(on)
            })
    }

    fn vertex(&mut self, (building, vertex): OnWay) -> Option<Vec3> {
        self.play.hall_way_points(building)?.1.get(vertex).copied().flatten()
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
    ///
    /// An animal does not plan again, under the stand-in that holds its height (docs/24, "A
    /// flyer's walk points").
    fn count_points(&mut self, r: usize) {
        let (t, robot) = &mut self.robots[r];
        let Some(passed) = robot.trail.pass(&robot.wizard) else { return };
        let bar = if passed.on_way { robot.pair.1.max(OFF_TRACK_INSIDE) } else { OFF_TRACK };
        let at = robot.walker.body.position;
        if passed.position.truncate().distance(at.truncate()) <= bar
            || self.units[*t].type_word & CLASS_ANIMAL != 0
        {
            robot.trail.off = 0;
            return;
        }
        robot.trail.off += 1;
        if robot.trail.off < 2 || robot.walking_out {
            return;
        }
        if let Some((b, part, node)) = self.standing_on(r)
            && self.units[b].type_word != BUILDING_BRIDGE
        {
            self.put_on_way(r, b, part, node);
        }
        if let Some(walk) = self.robots[r].1.walk {
            self.set_target(r, walk);
        }
    }

    /// Robot `r`'s walker after its task's tick: the walk the task asks for planned, or with none
    /// the one it holds planned again where a point was passed too far off (`0x1003f3a0`); its
    /// trajectory grown and handed to its Wizard; and the Wizard's takt, which writes the
    /// machine's drive. What is asked of a unit walking out of a hole or off a non-walkable areal
    /// (walker `+0x164`) waits until it is out.
    pub(crate) fn walk(&mut self, r: usize, walk: Walk, due: Option<Takt>, dt_ms: f64) {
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
                robot.walk = Some(walk);
                self.set_target(r, walk);
                set = true;
            }
        }
        if !set && due.is_some() && self.robots[r].1.trail.off > 0 && !self.robots[r].1.walking_out {
            match self.robots[r].1.walk {
                Some(walk) => self.set_target(r, walk),
                None => self.robots[r].1.trail.off = 0,
            }
        }
        if due == Some(Takt::Walker) {
            self.pass_points(r);
        }
        let (t, robot) = &mut self.robots[r];
        let (t, flyer) = (*t, robot.flyer);
        let animal = self.units[t].type_word & CLASS_ANIMAL != 0;
        let (now, at, forward) = (robot.time_ms, robot.walker.body.position, robot.walker.body.forward());
        if set || due.is_some() {
            let machine = Machine {
                position: at,
                velocity: robot.walker.body.to_world(Vec3::from_array(robot.walker.body.velocity)),
                forward,
                turn_rate: robot.walker.limits.turn[2].abs(),
                now_ms: now,
            };
            let (mut trail, mut wizard) =
                (std::mem::take(&mut robot.trail), std::mem::take(&mut robot.wizard));
            let mut world = World { play: self, unit: t, flyer, animal };
            trail.takt(&mut wizard, &machine, flyer, animal, &mut world);
            let robot = &mut self.robots[r].1;
            (robot.trail, robot.wizard) = (trail, wizard);
        }
        let robot = &mut self.robots[r].1;
        robot.walker.drive = Some(robot.wizard.takt(now, at, forward, dt_ms));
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
        let straight = |goal: Vec3, level: bool| vec![Place { level, ..Place::at(goal) }];
        let (found, share) = match walk {
            Walk::Keep | Walk::Clear => return,
            Walk::To(goal, share) | Walk::Level(goal, share) => {
                let level = matches!(walk, Walk::Level(..));
                let found = self.walker_search(t, at, goal).unwrap_or_else(|| Ok(straight(goal, level)));
                (found, share)
            }
            Walk::Inside(id, goal, share) => {
                let b = self.units.iter().position(|u| u.logical_id == id && u.kind == KIND_BUILDING);
                let found = b.and_then(|b| self.search_in(t, b, at, goal));
                (found.unwrap_or_else(|| Ok(straight(goal, true))), share)
            }
        };
        let robot = &mut self.robots[r].1;
        (robot.walk_done, robot.walk_refused) = (false, false);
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
        let robot = &mut self.robots[r].1;
        robot.trail.set([Place::at(out)], speed);
        robot.walking_out = true;
        true
    }
}
