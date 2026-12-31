//! A small warbot's capture, the world's side: the places a capture search goes to — a
//! building's contour and its pod — the ways into a building and out of it along its hall way,
//! and what the player hears when a building changes owner. See `docs/31-packages/`, "The
//! capture, tick by tick", and `docs/27-ownership/`, "Capture".

use std::collections::HashMap;
use std::rc::Rc;

use glam::{Vec2, Vec3};
use parkan_formats::hallway::{self, HallWay, LINK_FLYER_ONLY, LINK_SHUT, Link, PLACE_POD};
use parkan_formats::mission::KIND_BUILDING;
use parkan_sim::behaviour::{Footing, Places, Task};
use parkan_sim::orders::{self, Order};
use parkan_sim::path::{ESCAPE_SPEED, ESCAPE_SPEED_ANIMAL, LEAVE_SPEED, Refusal, Way};
use parkan_sim::walker::{OnWay, Place};
use serde::{Deserialize, Serialize};

use crate::construction::{Contour, placed};
use crate::play::{
    CLAN_NEUTRAL, Play, RELATION_HOSTILE, RELATION_NEUTRAL, VOICE_BUILD_CAPTURE, VOICE_EBUILD_CAPTURE,
    VOICE_NBUILD_CAPTURE,
};
use crate::robot::ByTarget;
use crate::selection::building_size;

/// A hall way's exit: flag 1 (docs/24, "The way to the pod").
pub const PLACE_EXIT: u32 = 0x1;
/// The contour while a construction sphere runs: eight points on a circle of the sphere's
/// radius ÷ cos(π/8) + 20 (`0x1000a611`).
pub const OCTAGON_MARGIN: f32 = 20.0;
/// The buildings' hall ways by path, and when each escape began.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Ways {
    hall_ways: HashMap<String, Rc<HallWay>>,
    /// A unit's target, while it escapes: when its escape began, and none for one from a named
    /// building, which has no 20-second check.
    pub leaving: HashMap<usize, Option<f64>>,
}

/// How long an escape with no target walks on a building before it is put on the building's
/// hall way (the float at `Behavior.dll:0x1005960c`, tested at `0x1002c222`).
pub const LEAVE_TOO_LONG_MS: f64 = 20_000.0;

/// What the walker's search for a unit runs over: every building's hall way with its target, the
/// one the unit counts itself at, and its size class ([`Play::search_over`]).
pub(crate) struct Over {
    buildings: Vec<usize>,
    pub(crate) ways: Vec<Way>,
    pub(crate) on: Option<OnWay>,
    pub(crate) size: u8,
}

impl Over {
    /// Building `b`'s way, and its vertex nearest `goal`.
    fn vertex_near(&self, b: usize, goal: Vec3) -> Option<OnWay> {
        let way = self.buildings.iter().position(|&x| x == b)?;
        let points = &self.ways[way].points;
        let near = |v: &usize| points[*v].distance(goal);
        Some((way, (0..points.len()).min_by(|a, b| near(a).total_cmp(&near(b)))?))
    }

    /// `places` with each way's index made its building's target.
    fn named(&self, places: Vec<Place>) -> Vec<Place> {
        let name = |(w, v): OnWay| (self.buildings[w], v);
        places.into_iter().map(|p| Place { on: p.on.map(name), ..p }).collect()
    }
}

/// `IAnimation` slot 16 for a node (`AniMesh.dll:0x100057f0`): its stage held below its count, 0
/// on a node with a single stage however hurt it is, and on a node no life knows of.
pub fn node_value(life: Option<&parkan_sim::damage::Life>, node: usize) -> usize {
    life.and_then(|l| l.nodes.get(node)).map_or(0, parkan_sim::damage::NodeLife::block)
}

/// `MHallWay` slot 27 (`ArealMap.dll:0x1000be50`): of the vertices on node `joint`, whatever their
/// flags, the one nearest `at` in all three axes. None when no vertex is on it.
pub fn nearest_on_joint(h: &HallWay, points: &[Option<Vec3>], joint: usize, at: Vec3) -> Option<usize> {
    h.vertices
        .iter()
        .enumerate()
        .filter(|(_, v)| v.joint as usize == joint)
        .filter_map(|(i, _)| Some((i, points.get(i).copied().flatten()?.distance(at))))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// What a change of owner says to the player (`0x100a48a0`): with the player's clan the taker,
/// string 5039 and a voice by the old clan — a neutral clan's, or one whose word towards the
/// taker is 1, `VOICE_NBUILD_CAPTURE`; 0, `VOICE_EBUILD_CAPTURE`; any other,
/// `VOICE_BUILD_CAPTURE`. With the player's clan the loser, `VOICE_BUILD_CAPTURE` alone. With
/// neither, nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Announcement {
    pub text: bool,
    pub voice: Option<&'static str>,
}

/// The announcement for a building of `old` taken by `taker`, the player's clan being
/// `player`; `old_kind` is the old clan's type and `word` its relation word towards the taker.
pub fn announcement(
    player: i64,
    taker: i64,
    old: Option<i64>,
    old_kind: Option<u32>,
    word: Option<u32>,
) -> Announcement {
    if taker == player {
        let voice = if old_kind.is_none_or(|k| k == CLAN_NEUTRAL) || word == Some(RELATION_NEUTRAL) {
            VOICE_NBUILD_CAPTURE
        } else if word == Some(RELATION_HOSTILE) {
            VOICE_EBUILD_CAPTURE
        } else {
            VOICE_BUILD_CAPTURE
        };
        Announcement { text: true, voice: Some(voice) }
    } else if old == Some(player) {
        Announcement { text: false, voice: Some(VOICE_BUILD_CAPTURE) }
    } else {
        Announcement { text: false, voice: None }
    }
}

/// Whether a unit crosses hall-way link `link`: never one flagged [`LINK_SHUT`], and one flagged
/// [`LINK_FLYER_ONLY`] only if it flies (`Behavior.dll:0x10042c90`, `0x10036934`; docs/24, "The
/// hall-way gates"). *Measured*: the Large Factory's east exit and its upper west exit join its
/// inside only across four such links, so a walker's one way to its pod is the low west door.
pub fn crosses(link: &Link, flyer: bool) -> bool {
    let flags = link.flags();
    flags & LINK_SHUT == 0 && (flyer || flags & LINK_FLYER_ONLY == 0)
}

/// The walker search's random draw, 0..1, off the play's own 32-bit xorshift in `seed`.
pub(crate) fn xorshift(seed: &mut u32) -> f32 {
    let mut x = *seed;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *seed = x;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

impl Play {
    /// Target `t`'s hall way, read once for its path.
    fn hall_way(&mut self, t: usize) -> Option<Rc<HallWay>> {
        let path = self.units.get(t)?.path.to_ascii_lowercase();
        if let Some(h) = self.construction.ways.hall_ways.get(&path) {
            return Some(h.clone());
        }
        let parts = self.assembly.parts(KIND_BUILDING, &path);
        let root = parts.iter().find(|p| p.host == -1)?.clone();
        let blob =
            self.assembly.archive(&root.reference.library)?.read_name(&root.reference.member).ok()?.to_vec();
        let h = Rc::new(hallway::parse(&blob, &root.reference.member).unwrap_or_default());
        self.construction.ways.hall_ways.insert(path, h.clone());
        Some(h)
    }

    /// Target `t`'s hall-way vertices in the world, through their nodes' poses.
    pub fn hall_way_points(&mut self, t: usize) -> Option<(Rc<HallWay>, Vec<Option<Vec3>>)> {
        let h = self.hall_way(t)?;
        let part = self.battle.combat.targets.get(t)?.parts.first()?;
        let points = h.vertices.iter().map(|v| crate::factory::vertex_world(v, part)).collect();
        Some((h, points))
    }

    /// Building `t`'s contour in the world (variable `0x203`, `0x1000a611`): its `.bas` outer
    /// ring placed where it stands, or, from the phase of its construction sphere that asks for
    /// it, eight points on a circle of the sphere's radius ÷ cos(π/8) + 20 about it, or none
    /// ([`Sphere::contour`](crate::construction::Sphere::contour)). Each point stands on the
    /// ground under it.
    pub fn contour(&mut self, t: usize) -> Vec<Vec3> {
        let points = self.contour_flat(t);
        points
            .into_iter()
            .map(|p| p.extend(self.ground.below(p.x, p.y, 1.0e5).map_or(0.0, |h| h.point.z)))
            .collect()
    }

    /// [`Play::contour`] across the ground, as the areal map cuts it.
    pub(crate) fn contour_flat(&mut self, t: usize) -> Vec<Vec2> {
        let sphere = self.construction.spheres.iter().find(|s| s.target == t);
        match sphere.map_or(Contour::Ring, crate::construction::Sphere::contour) {
            Contour::Nothing => return Vec::new(),
            Contour::Octagon => {
                let sphere = sphere.expect("an octagon is a sphere's");
                let (centre, r) =
                    (sphere.centre, sphere.radius / (std::f32::consts::PI / 8.0).cos() + OCTAGON_MARGIN);
                return (0..8)
                    .map(|k| centre.truncate() + Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4) * r)
                    .collect();
            }
            Contour::Ring => {}
        }
        let Some(&(at, yaw)) = self.construction.placements.get(&t) else { return Vec::new() };
        let Some(path) = self.units.get(t).map(|u| u.path.clone()) else { return Vec::new() };
        self.plan(&path).outer.iter().map(|p| Vec2::from(placed([p[0], p[1]], at, yaw))).collect()
    }

    /// Every live building's places for a capture search: whether it is finished, its pod and
    /// the contour vertices a flyer may land at, those on an areal whose first flag word is set
    /// (on a map with no areal map, those over ground above any water).
    pub fn capture_places(&mut self) -> Vec<Places> {
        let buildings: Vec<usize> = (0..self.units.len())
            .filter(|&t| {
                self.units[t].kind == KIND_BUILDING
                    && self.battle.combat.targets.get(t).is_some_and(|x| x.alive)
            })
            .collect();
        buildings
            .into_iter()
            .map(|t| {
                let pod = self.hall_way_points(t).and_then(|(h, points)| {
                    h.vertices.iter().position(|v| v.flags & PLACE_POD != 0).and_then(|i| points[i])
                });
                let contour = self
                    .contour(t)
                    .into_iter()
                    .filter(|p| match &self.graph {
                        Some(graph) => graph.usable(p.x, p.y),
                        None => self.ground.water(p.x, p.y, p.z).is_none_or(|w| w <= p.z),
                    })
                    .collect();
                Places { id: self.units[t].logical_id, complete: !self.building_itself(t), pod, contour }
            })
            .collect()
    }

    /// Every live building's hall way in the world, with its target, as the walker's search links
    /// it for a unit that does or does not fly. All of them are in it: a building is a static of
    /// the areal map, and as its behaviour files it the ground under every one of its exits is
    /// linked in, and every building's exits out (docs/24, "Who relinks a hall way").
    pub fn hall_ways(&mut self, flyer: bool) -> Vec<(usize, Way)> {
        let standing: Vec<usize> = (0..self.units.len())
            .filter(|&t| {
                self.units[t].kind == KIND_BUILDING
                    && self.battle.combat.targets.get(t).is_some_and(|x| x.alive)
            })
            .collect();
        standing.into_iter().filter_map(|t| Some((t, self.way_of(t, flyer)?))).collect()
    }

    /// Building `t`'s hall way in the world as the search links it for a unit that does or does
    /// not fly: each vertex's point, the links it may cross, and each vertex's first link whoever
    /// may cross it. None for a building with no hall way.
    fn way_of(&mut self, t: usize, flyer: bool) -> Option<Way> {
        let (h, points) = self.hall_way_points(t)?;
        let points: Vec<Vec3> = points.into_iter().collect::<Option<_>>()?;
        if points.is_empty() {
            return None;
        }
        let mut first = vec![None; points.len()];
        for link in &h.links {
            let (a, b) = (link.start as usize, link.end as usize);
            first[a] = first[a].or(Some(b));
            first[b] = first[b].or(Some(a));
        }
        let root = self.assembly.records(self.units.get(t).map_or("", |u| &u.path));
        let size = root.first().map_or(0, |r| building_size(r)) as u8;
        // The hall way is the building's body's, part 0.
        let life = self.battle.combat.targets.get(t).and_then(|x| x.parts.first()?.life.as_ref());
        let damaged =
            |joint: u32| life.and_then(|l| l.nodes.get(joint as usize)).is_some_and(|n| n.block() != 0);
        Some(Way {
            closed: h.vertices.iter().map(|v| damaged(v.joint)).collect(),
            points,
            flags: h.vertices.iter().map(|v| v.flags).collect(),
            links: h
                .links
                .iter()
                .filter(|l| crosses(l, flyer))
                .map(|l| (l.start as usize, l.end as usize))
                .collect(),
            first,
            size,
        })
    }

    /// The walk out of what `refusal` says robot target `t` at `from` stands in, and the walk's
    /// own speed, whatever the unit's (docs/24, "Walking out"). A flyer leaves a hole as a walker
    /// does and is never stranded.
    pub(crate) fn walk_out_of(&mut self, t: usize, from: Vec3, refusal: Refusal) -> Option<(Vec3, f32)> {
        let animal = self.units[t].type_word & crate::play::CLASS_ANIMAL != 0;
        let Play { graph, walk_seed, .. } = self;
        let graph = graph.as_ref()?;
        if refusal == Refusal::Obstacle {
            return Some((graph.leave_hole(from)?, LEAVE_SPEED));
        }
        let speed = if animal { ESCAPE_SPEED_ANIMAL } else { ESCAPE_SPEED };
        Some((graph.escape(from, animal, &mut || xorshift(walk_seed))?, speed))
    }

    /// What the search for robot target `t` runs over; none where no search runs, for want of an
    /// areal map or of a robot there.
    pub(crate) fn search_over(&mut self, t: usize) -> Option<Over> {
        let robot = self.robots.of(t)?;
        let (held, size, flyer) = (robot.trail.on, robot.size_class, robot.flyer);
        self.graph.as_ref()?;
        let (buildings, ways): (Vec<usize>, Vec<Way>) = self.hall_ways(flyer).into_iter().unzip();
        let on = held.and_then(|(b, v)| Some((buildings.iter().position(|&x| x == b)?, v)));
        Some(Over { buildings, ways, on, size })
    }

    /// The walker's global search for robot target `t` from `from` to `goal` on the ground
    /// (`MWorldGraph`, docs/24, "The global path"): the places of its walk, or why it refuses.
    /// `None` where no search runs: `t` is no robot, the map has no areal map, or it flies and
    /// counts itself at no building's vertex (`Behavior.dll:0x1003bfc4`), and so goes straight.
    ///
    /// STAND-IN: docs/24-motion/evidence/routes.md#the-global-path -- the game's `rand()` is not followed:
    /// a 32-bit xorshift of the play's own.
    pub fn walker_search(&mut self, t: usize, from: Vec3, goal: Vec3) -> Option<Result<Vec<Place>, Refusal>> {
        let robot = self.robots.of(t)?;
        if robot.flyer && robot.trail.on.is_none() {
            return None;
        }
        let corners = !robot.trail.onward;
        let over = self.search_over(t)?;
        let Play { graph, walk_seed, .. } = self;
        let random = &mut || xorshift(walk_seed);
        let found = graph.as_ref()?.route_by(from, goal, &over.ways, over.on, over.size, corners, random);
        Some(found.map(|places| over.named(places)))
    }

    /// The search's way for robot target `t` from `from` into building `b`, to the hall-way
    /// vertex nearest `goal`, over the areals and every hall way together, each vertex's gate
    /// and link flags as they stand for it (docs/24, "How a walk joins a hall way"); or why there
    /// is none. `None` where no search runs.
    pub fn search_in(
        &mut self,
        t: usize,
        b: usize,
        from: Vec3,
        goal: Vec3,
    ) -> Option<Result<Vec<Place>, Refusal>> {
        let corners = !self.robots.of(t).is_some_and(|r| r.trail.onward);
        let over = self.search_over(t)?;
        let Some((way, vertex)) = over.vertex_near(b, goal) else { return Some(Err(Refusal::Goal)) };
        let Play { graph, walk_seed, .. } = self;
        let random = &mut || xorshift(walk_seed);
        let (ways, on, size) = (&over.ways, over.on, over.size);
        let found = graph.as_ref()?.route_into_by(from, way, vertex, ways, on, size, corners, random);
        Some(found.map(|places| over.named(places)))
    }

    /// What the search's way for robot target `t` from `from` into building `b`, to the
    /// hall-way vertex nearest `goal`, costs (`Behavior.dll:0x100364a0`): the goal's cost so far
    /// as the search reaches it, the same search [`Play::search_in`] walks, gated for the unit's
    /// own size and `CanFly` as the pick sets the graph's two words (`0x1003660c`,
    /// `0x10036625`). `None` where it finds no way, or no search runs.
    pub fn reach_in(&mut self, t: usize, b: usize, from: Vec3, goal: Vec3) -> Option<f32> {
        let over = self.search_over(t)?;
        let (way, vertex) = over.vertex_near(b, goal)?;
        let Play { graph, walk_seed, .. } = self;
        let random = &mut || xorshift(walk_seed);
        graph.as_ref()?.cost_into(from, way, vertex, &over.ways, over.on, over.size, random).ok()
    }

    /// The building a robot hangs on and its part and node, its parent and its joint (docs/31, "The
    /// node test"): what the ground contact last hung it on ([`parkan_sim::machine::Walker::hang`]).
    pub(crate) fn standing_on(&self, r: usize) -> Option<(usize, usize, usize)> {
        self.joint_under(&self.robots.get(r)?.1.walker)
    }

    /// The building a walker hangs on, its part and its node.
    pub(crate) fn joint_under(&self, walker: &parkan_sim::machine::Walker) -> Option<(usize, usize, usize)> {
        walker.hung.filter(|h| self.units.get(h.0).is_some_and(|u| u.kind == KIND_BUILDING))
    }

    /// Where the unit at `at` stands on the building its placement hangs on, `hung`, as an attacker
    /// asks (`Behavior.dll:0x10028330`): the building and the vertex of its hall way nearest it on
    /// its node. None on a building with no hall way.
    pub(crate) fn footing(&mut self, hung: (usize, usize, usize), at: Vec3) -> Option<Footing> {
        let (b, part, joint) = hung;
        let (h, points) = self.hall_way_points(b).filter(|(h, _)| !h.vertices.is_empty())?;
        let vertex = (part == 0).then(|| nearest_on_joint(&h, &points, joint, at)).flatten();
        Some(Footing { building: self.units[b].logical_id, vertex: vertex.and_then(|v| points[v]) })
    }

    /// Robot `r` put on the vertex of building `b`'s hall way nearest it on node `joint` of its
    /// root part (`Behavior.dll:0x1002c41f`, `0x10006c8d`), as the "Teleport to" in its log says:
    /// its translation written, its walk cleared, and the vertex in its walker's place
    /// (`0x1003c3d0`). False where no vertex is on that node, and it stays.
    pub(crate) fn put_on_way(&mut self, r: usize, b: usize, part: usize, joint: usize) -> bool {
        let at = self.robots[r].1.walker.body.position;
        let Some((h, points)) = self.hall_way_points(b) else { return false };
        let vertex = (part == 0).then(|| nearest_on_joint(&h, &points, joint, at)).flatten();
        let Some(point) = vertex.and_then(|v| points[v]) else { return false };
        let robot = &mut self.robots[r].1;
        let w = &mut robot.walker;
        w.put(point);
        robot.trail.put(vertex.map(|v| (b, v)));
        (robot.walk_done, robot.walk_running_out) = (true, true);
        true
    }

    /// The takt of an escape with no target (`Behavior.dll:0x1002c216`-`0x1002c5df`): one that has
    /// walked for more than 20 s and still stands on a building is put on the building's hall
    /// way where it can be ("LEAVE IS TOO !!!"), and starts over from where it then is. Asked only
    /// as the unit's own takt runs, `ticks` (`0x10005228`), and after its walk-out check: the start is
    /// called in the same breath (`0x1002c5df`), so a unit left in the air is not idle at the check
    /// beside it and flies on to its new point, where one found idle over a building's hole of the
    /// areals would walk out of it.
    pub(crate) fn escape_too_long(&mut self, r: usize, ticks: bool) {
        let t = self.robots[r].0;
        let robot = &self.robots[r].1;
        if !matches!(robot.behaviour.task(), Task::Leave { .. }) {
            self.construction.ways.leaving.remove(&t);
            return;
        }
        let now = robot.time_ms;
        let idle = robot.trail.idle();
        let since = *self.construction.ways.leaving.entry(t).or_insert(Some(now));
        if !ticks || idle || since.is_none_or(|s| now - s <= LEAVE_TOO_LONG_MS) {
            return;
        }
        let Some((b, part, node)) = self.standing_on(r) else { return };
        self.put_on_way(r, b, part, node);
        self.construction.ways.leaving.insert(t, Some(now));
        let robot = &mut self.robots[r].1;
        robot.trail.clear();
        if let Some(task) = robot.behaviour.tasks.last_mut() {
            *task = Task::Leave { from: None, goal: None };
        }
    }

    /// A unit's behaviour flag `0x10` switched back on, as the player lets go of it or raises its
    /// auto-driver level from 0 (`Behavior.dll:0x10006c8d`-`0x10006f48`): standing on a building
    /// it is put on the building's hall way and given an escape from that building, first; where
    /// no vertex is on its node it is given nothing.
    pub fn escape_on_release(&mut self, t: usize) {
        let Some(r) = self.robots.at(t) else { return };
        // On the landscape its walker's place is where it stands, at no vertex (`0x100069fa`).
        let Some((b, part, node)) = self.standing_on(r) else {
            self.robots[r].1.trail.put(None);
            return;
        };
        if !self.put_on_way(r, b, part, node) {
            return;
        }
        let id = self.units[b].logical_id;
        let leave = Order { code: orders::LEAVE, parameter: 0, target: orders::Target::LogicId(id) };
        self.robots[r].1.behaviour.insert_order(&leave, orders::INSERT_TO_START);
        self.construction.ways.leaving.insert(t, None);
    }

    /// Whether robot target `t` flies, and so may cross a hall-way link only a flyer crosses.
    pub(crate) fn flies(&self, t: usize) -> bool {
        self.robots.of(t).is_some_and(|r| r.flyer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_vertex_is_asked_of_the_units_own_joint_in_all_three_axes() {
        let v =
            |x: f32, joint: u32| parkan_formats::hallway::Vertex { position: [x, 0.0, 0.0], flags: 0, joint };
        let h = HallWay { vertices: vec![v(0.0, 1), v(5.0, 2), v(9.0, 2)], links: Vec::new() };
        let points: Vec<Option<Vec3>> = vec![
            Some(Vec3::new(1.0, 0.0, 0.0)),
            Some(Vec3::new(5.0, 0.0, 9.0)),
            Some(Vec3::new(9.0, 0.0, 0.0)),
        ];
        let at = Vec3::new(1.0, 0.0, 0.0);
        assert_eq!(nearest_on_joint(&h, &points, 1, at), Some(0));
        // The nearer across the ground stands 9 up, so the farther one wins; vertex 0 is off the joint.
        assert_eq!(nearest_on_joint(&h, &points, 2, at), Some(2));
        assert_eq!(nearest_on_joint(&h, &points, 3, at), None, "no vertex on that node");
    }

    #[test]
    fn a_nodes_value_is_its_stage_held_below_its_count() {
        use parkan_sim::damage::Life;
        let mut life = Life::new(&[], vec![None, Some(0)], vec![false, false], 1.0, 1.0).staged(&[1, 3], &[]);
        assert_eq!(node_value(Some(&life), 1), 0, "whole");
        life.nodes[1].stage = 2;
        assert_eq!(node_value(Some(&life), 1), 2, "hurt");
        life.nodes[1].stage = 3;
        assert_eq!(node_value(Some(&life), 1), 2, "gone: held below 3");
        life.nodes[0].stage = 1;
        assert_eq!(node_value(Some(&life), 0), 0, "a node of one stage reads whole, even gone");
        assert_eq!(node_value(None, 0), 0, "no life");
        assert_eq!(node_value(Some(&life), u32::MAX as usize), 0, "the place word's no node");
    }
    use crate::play::RELATION_ALLIED;
    use parkan_formats::hallway::Link;

    #[test]
    fn the_player_gaining_a_building_hears_it_by_the_old_clan_and_losing_one_hears_the_voice_alone() {
        let neutral = announcement(0, 0, Some(1), Some(CLAN_NEUTRAL), Some(RELATION_HOSTILE));
        assert_eq!(neutral, Announcement { text: true, voice: Some(VOICE_NBUILD_CAPTURE) });
        let word_1 = announcement(0, 0, Some(1), Some(2), Some(RELATION_NEUTRAL));
        assert_eq!(word_1.voice, Some(VOICE_NBUILD_CAPTURE));
        let enemy = announcement(0, 0, Some(1), Some(2), Some(RELATION_HOSTILE));
        assert_eq!(enemy.voice, Some(VOICE_EBUILD_CAPTURE));
        let ally = announcement(0, 0, Some(1), Some(1), Some(RELATION_ALLIED));
        assert_eq!(ally, Announcement { text: true, voice: Some(VOICE_BUILD_CAPTURE) });
        let lost = announcement(0, 1, Some(0), Some(1), Some(RELATION_HOSTILE));
        assert_eq!(lost, Announcement { text: false, voice: Some(VOICE_BUILD_CAPTURE) });
        assert_eq!(announcement(0, 1, Some(2), Some(2), None), Announcement { text: false, voice: None });
    }

    #[test]
    fn a_walker_crosses_no_link_only_a_flyer_may_and_nothing_crosses_a_shut_one() {
        // A link whose tail's word 1 is zero and word 5 is not is a flyer's
        // (`ArealMap.dll:0x1000a274`, docs/24, "The hall-way gates"), as the two to each of the
        // Large Factory's upper doors are.
        let open = [0xffff_ffff; 8];
        let mut flyers = open;
        flyers[1] = 0;
        let mut shut = flyers;
        shut[5] = 0;
        let link = |tail: [u32; 8]| Link { start: 0, end: 1, tail };
        assert!(crosses(&link(open), true) && crosses(&link(open), false));
        assert!(crosses(&link(flyers), true) && !crosses(&link(flyers), false));
        assert!(!crosses(&link(shut), true) && !crosses(&link(shut), false));
    }
}
