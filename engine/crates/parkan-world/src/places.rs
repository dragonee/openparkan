//! A building's places as `MBehaviour`'s place set ticks them (`Behavior.dll:0x10018ac0`): the
//! hall-way vertices with a place bit, each an upright cylinder about its vertex, whose
//! occupants are refreshed every 64–128 ms. Three acts ride on it: a dock charges, repairs and
//! rearms who stands in it, an in place puts a hero into the main teleport's chamber, and an
//! out place raises the teleport's clan's `Hero_Teleported`. See `docs/27-ownership.md`, "The
//! places", "What a dock gives" and "The main teleport".

use glam::Vec3;
use parkan_formats::control::{self, ACT_RESTART_EFFECT, ACT_START_EFFECT, Controller};
use parkan_formats::hallway::{self, HallWay, Vertex};
use parkan_formats::mission::{self, Mission};
use parkan_sim::behaviour::Dock;
use parkan_sim::damage::{Life, raise_life_share};
use parkan_sim::economy::ModuleRand;
use serde::{Deserialize, Serialize};

use crate::assembly::Assembly;
use crate::buildings::Child;
use crate::economy::{BUILDER, TRANSPORT};
use crate::play::{BUILDING_GENERATOR, Play, ROBOT_HERO};

/// A mine's loading place and a storage's unloading place (docs/27, "The places").
pub use parkan_formats::hallway::{PLACE_LOADING, PLACE_UNLOADING};
/// A unit's efficiency: its class-26 components' sum (`Behavior.dll:0x100198e0`), and class 26
/// is on buildings alone (docs/23, "Efficiency is a building's size"), so what a unit offers
/// a place, its efficiency times `Transfer_Ore_OffBoard`, is nothing.
pub const UNIT_KPD: f32 = 0.0;

/// The main teleport's in and out places, and the vertex an in place puts a hero on, which is
/// no place (docs/27, "The places").
pub const PLACE_TELEPORT_IN: u32 = 0x8000;
pub const PLACE_TELEPORT_OUT: u32 = 0x4000;
pub const TELEPORT_LANDING: u32 = 0x1_0000;
/// A dock: it charges, repairs and rearms who stands in it (`0x10019251`, docs/27, "The
/// places"). The bunkers, towers and the large ruin carry `0x620`, the factories `0x600`, and a
/// generator's and the Outpost's outdoor ones ride with [`GROUND_LEVEL`].
pub const PLACE_DOCK: u32 = 0x20 | 0x200 | 0x400;
/// The Outpost's `Type` (`fr_l_angar`, `BUILDING_HANGAR`, docs/27, "The places").
pub const BUILDING_OUTPOST: u32 = 0x8000_0040;
/// The buildings a refit's pick lists (`Behavior.dll:0x10015772`-`0x10015788`): the Outpost,
/// the factories and the generator, the three that carry a ground-level dock.
pub const REFIT_BUILDINGS: [u32; 3] = [BUILDING_OUTPOST, crate::play::BUILDING_PLANT, BUILDING_GENERATOR];
/// What a dock gives a second: a tenth of a full battery (`0x10019372`), of full life
/// (`0x10018100`) and of each gun's magazine and capacitor (`0x100181e0`). So a unit standing
/// in one is full in ten seconds, whatever it is (docs/27, "What a dock gives").
pub const DOCK_SHARE: f32 = 0.1;
/// How far the light a dock stands lit with reaches ([`Play::dock_lights`]): Part 4's hero
/// begins to redden 8.6 m out as he runs onto the valley Light Tower's dock, and a light falls
/// to nothing at its range, so it reaches a little past where its red first shows.
///
/// STAND-IN: docs/24-motion.md#a-dock-lights-whoever-stands-on-it--seen -- the reach is read
/// off one recording, not out of the game.
pub const DOCK_LIGHT_RANGE: f32 = 10.0;
/// The class that carries a place's work (docs/13, "A building's load group"): 24 records on 18
/// buildings, each on the node its place's second word names.
pub const WORK_CLASS: i32 = 25;
/// An item with no channel to time steps every 100 ms (`Control.dll:0x10020d72`).
const WORK_STEP_MS: f64 = 100.0;
/// A vertex is a place with a bit of either mask (`0x100189a7`–`0x100189b3`).
pub const PLACE_BITS: u32 = 0xf8;
pub const PLACE_BITS_HIGH: u32 = 0xc600;
/// A ground-level place is 10 across and 12 high rather than 5 and 3 (`0x100184f0`).
pub const GROUND_LEVEL: u32 = 0x1000_0000;
pub const RADIUS: f32 = 5.0;
pub const HEIGHT: f32 = 3.0;
pub const GROUND_RADIUS: f32 = 10.0;
pub const GROUND_HEIGHT: f32 = 12.0;
/// How far below its vertex a place reaches: the whole height at a pod or an out place, this
/// share of it at any other (`0x1001837a`, the float at `0x10059788`).
pub const BELOW_SHARE: f32 = 0.7;
/// The fastest an occupant of a teleport place may move (`+0x2c`).
pub const TELEPORT_SPEED_BOUND: f32 = 1000.0;
/// The fastest an occupant of any other place may move: a unit must stand still to be in a
/// dock or on a pod (`0x100184f0`, docs/27, "A unit must stand still to be in a place").
pub const SPEED_BOUND: f32 = 2.0;
/// The bits that make a place a teleport's, whose occupants may be moving (`0x1001851f`).
pub const TELEPORT_BITS: u32 = 0x7_c000;
/// The set's and each place's timer: 64 ms and a random share of 64 more (`0x10003749`,
/// `0x1004c550`).
pub const TIMER_MS: f64 = 64.0;

/// Whether a hall-way vertex's flag word makes it a place.
pub fn is_place(flags: u32) -> bool {
    flags & (PLACE_BITS | PLACE_BITS_HIGH) != 0
}

/// How fast an occupant of a place with `flags` may move and still count (`0x100184f0`).
pub fn speed_bound(flags: u32) -> f32 {
    if flags & TELEPORT_BITS != 0 { TELEPORT_SPEED_BOUND } else { SPEED_BOUND }
}

/// The cylinder a place with `flags` stands in about its vertex (`0x100184f0`, `0x1001837a`):
/// how far across, how far above and how far below the vertex an object's origin may be.
pub fn extent(flags: u32) -> (f32, f32, f32) {
    let (radius, height) =
        if flags & GROUND_LEVEL != 0 { (GROUND_RADIUS, GROUND_HEIGHT) } else { (RADIUS, HEIGHT) };
    let below =
        if flags & (hallway::PLACE_POD | PLACE_TELEPORT_OUT) != 0 { height } else { height * BELOW_SHARE };
    (radius, height, below)
}

/// Whether a place with `flags` about the world point `vertex` holds an object whose origin is
/// `origin` (`0x10018310`, `0x10022c80`): the origin's projection onto the vertical segment
/// from below the vertex to the height above it falls between the segment's ends, and the
/// origin lies within the radius of it.
pub fn holds(vertex: Vec3, flags: u32, origin: Vec3) -> bool {
    let (radius, height, below) = extent(flags);
    let dz = origin.z - vertex.z;
    (-below..=height).contains(&dz) && origin.truncate().distance(vertex.truncate()) <= radius
}

/// One place: its vertex, its occupants when last refreshed, and when it refreshes next, and
/// whether anybody was at work there at its last tick.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub index: usize,
    pub vertex: Vertex,
    pub occupants: Vec<Child>,
    pub due_ms: f64,
    /// The byte at the place's `+0x38` (`Behavior.dll:0x10019772`): a dock charging, an ore
    /// place loading or unloading a transport, or an in place's teleport holding every generator.
    pub working: bool,
}

/// A class-25 item, which `MBehaviour`'s place set files and a place's work switches
/// (`Behavior.dll:0x100187af`, `0x10019809`). It is the base item, with no channel, so all its
/// update does is run the record's two groups as its word goes from 0 and back to it
/// (`Control.dll:0x10020951`, `0x10020931`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlacePart {
    /// The node its record names (`IItemManager` slot 12, `Control.dll:0x1002ed90`).
    pub node: i32,
    /// `(action, v4, v5)` of the records of its start group and its stop group, which on all 24
    /// are one action 10 in mode 2 and one action 11.
    started: Vec<(i32, i32, i32)>,
    stopped: Vec<(i32, i32, i32)>,
    /// Its switch word: 0x20 or 0.
    pub on: bool,
    /// The latch `+0x99`: its start group has run and its stop group has not.
    pub running: bool,
    step_ms: f64,
}

impl PlacePart {
    /// Every class-25 item of `controller`.
    pub fn of(controller: &Controller) -> Vec<PlacePart> {
        let records = |group: i32| -> Vec<(i32, i32, i32)> {
            let group = usize::try_from(group).ok();
            controller
                .references
                .iter()
                .filter(|r| Some(r.group) == group)
                .map(|r| (r.action(), r.values[4], r.values[5]))
                .collect()
        };
        controller
            .components
            .iter()
            .filter(|c| c.type_id == WORK_CLASS)
            .map(|c| PlacePart {
                node: c.node,
                started: records(c.started),
                stopped: records(c.stopped),
                on: false,
                running: false,
                step_ms: 0.0,
            })
            .collect()
    }

    /// The effects its start group starts, by id: a dock's glow, a mine's or a storage's, and the
    /// main teleport's field.
    pub fn glows(&self) -> impl Iterator<Item = i32> + '_ {
        self.started.iter().filter(|r| r.0 == ACT_START_EFFECT).map(|r| r.1)
    }

    /// The item's step at `now`, its node's life given: the records of the group it runs, if a
    /// step is due and the word has moved. A destroyed node's item counts as stopped
    /// (`Control.dll:0x10020912`, slot 2).
    fn step(&mut self, now: f64, alive: bool) -> &[(i32, i32, i32)] {
        if now < self.step_ms {
            return &[];
        }
        self.step_ms = now + WORK_STEP_MS;
        let working = self.on && alive;
        if working == self.running {
            return &[];
        }
        self.running = working;
        if working { &self.started } else { &self.stopped }
    }
}

/// One building's docks, ore places and teleport places: every place the tick acts on. A pod
/// and a creation node have no act in it (docs/27, "The places"), and a transport's arrival is
/// its walker's place, not a place's cylinder (docs/32, "Transporting ore").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Places {
    pub target: usize,
    pub part: usize,
    pub places: Vec<Place>,
    /// The building's class-25 items.
    pub parts: Vec<PlacePart>,
    /// The first vertex with `0x10000`, where an in place puts a hero.
    pub landing: Option<Vertex>,
    pub due_ms: f64,
    /// When the set last ticked, which is the game time a dock's give is measured over; none
    /// before its first tick.
    last_ms: Option<f64>,
    rand: ModuleRand,
}

impl Places {
    /// Mission object `object`, target `target`, if its root part's hall way has a dock or a
    /// teleport place.
    pub fn load(assembly: &mut Assembly, mission: &Mission, object: usize, target: usize) -> Option<Places> {
        let placed = mission.objects.get(object).filter(|o| o.kind == mission::KIND_BUILDING)?;
        let parts = assembly.parts(placed.kind, &placed.path);
        let (part, root) = parts.iter().enumerate().find(|(_, p)| p.host == -1)?;
        let blob =
            assembly.archive(&root.reference.library)?.read_name(&root.reference.member).ok()?.to_vec();
        let hall_way = hallway::parse(&blob, &root.reference.member).ok()?;
        let record = root.record.clone();
        let mut places = Self::of(&hall_way, target, part)?;
        let ctl = assembly.library.record_slot(assembly.library.get(&record), "ctl", 0)?;
        let controller = assembly.archive(&ctl.library)?.read_name(&ctl.member).ok()?;
        places.parts = PlacePart::of(&control::parse(controller, &ctl.member).ok()?);
        Some(places)
    }

    /// The docks and teleport places of `hall_way`, on part `part` of target `target`.
    pub fn of(hall_way: &HallWay, target: usize, part: usize) -> Option<Places> {
        let acts = PLACE_DOCK | PLACE_TELEPORT_IN | PLACE_TELEPORT_OUT | PLACE_LOADING | PLACE_UNLOADING;
        let places: Vec<Place> = hall_way
            .vertices
            .iter()
            .enumerate()
            .filter(|(_, v)| is_place(v.flags) && v.flags & acts != 0)
            .map(|(index, &vertex)| Place {
                index,
                vertex,
                occupants: Vec::new(),
                due_ms: 0.0,
                working: false,
            })
            .collect();
        if places.is_empty() {
            return None;
        }
        let landing =
            hall_way.vertices.iter().find(|v| v.flags & TELEPORT_LANDING == TELEPORT_LANDING).copied();
        Some(Places {
            target,
            part,
            places,
            parts: Vec::new(),
            landing,
            due_ms: 0.0,
            last_ms: None,
            rand: ModuleRand(1 + target as u32),
        })
    }

    /// The game time since the set last ticked, seconds, and `now` kept as its last.
    fn since(&mut self, now: f64) -> f32 {
        let dt = self.last_ms.map_or(0.0, |last| (now - last).max(0.0));
        self.last_ms = Some(now);
        (dt / 1000.0) as f32
    }

    /// The next timer's length: 64 ms and the low byte of a `rand()` draw times 64 over 256
    /// (`0x1004c569`), so 64 to 127 whole ms.
    ///
    /// Each set draws from a stream of its own where the game's whole module shares one. That
    /// stream starts at 1 with the process, is never seeded, saved or loaded, and steps with
    /// every frame's work, so the game itself lands on another place of it each run; what holds
    /// is the spread, 64 lengths alike, which this keeps. What its phase can move is when a
    /// unit's coming or going is noticed, by 254 ms and a frame at the most (docs/27, "Who
    /// stands in a place").
    fn period(&mut self) -> f64 {
        TIMER_MS + self.rand.timer_share_ms(1)
    }
}

/// Whether a timer due at `due` has run out at `now` (`Behavior.dll:0x1004c550`): once the
/// clock, whole ms, is past it and not at it (`0x1004c55e`), and at once where it was never set.
fn timer_out(now: f64, due: f64) -> bool {
    due == 0.0 || now.floor() > due
}

impl Play {
    /// Every building's teleport places, loaded once the play is.
    pub(crate) fn load_places(&mut self, mission: &Mission) {
        self.places = (0..self.battle.combat.targets.len())
            .filter_map(|t| Places::load(&mut self.assembly, mission, self.battle.objects[t], t))
            .collect();
    }

    /// The objects a place may hold: the hero on foot and every live unit, each with its
    /// origin and speed.
    fn place_candidates(&self) -> Vec<(Child, Vec3, f32)> {
        let mut out = Vec::new();
        let aboard = self.driving.as_ref().is_some_and(|d| !d.telepresence);
        if !self.hero.dead() && !aboard {
            let body = &self.hero.walker.body;
            out.push((Child::Hero, body.position, Vec3::from_array(body.velocity).length()));
        }
        for (t, robot) in &self.robots {
            if self.battle.combat.targets.get(*t).is_some_and(|x| x.alive) {
                let body = &robot.walker.body;
                out.push((Child::Robot(*t), body.position, Vec3::from_array(body.velocity).length()));
            }
        }
        out
    }

    /// Whether an occupant's Type is a hero's (`0x10018d2a`), which both of a teleport's acts
    /// ask for; the hero itself always is.
    fn hero_type(&self, occupant: Child) -> bool {
        match occupant {
            Child::Hero => true,
            Child::Robot(r) => self.units.get(r).is_some_and(|u| u.type_word == ROBOT_HERO),
        }
    }

    /// The place set's tick for every building (`Behavior.dll:0x10018ac0`), at `now`.
    pub(crate) fn tick_places(&mut self, now: f64) {
        for i in 0..self.places.len() {
            self.step_place_parts(i, now);
            if !timer_out(now, self.places[i].due_ms) {
                continue;
            }
            let period = self.places[i].period();
            self.places[i].due_ms = now.floor() + period;
            let dt = self.places[i].since(now);
            let t = self.places[i].target;
            let Some(part) = self.battle.combat.targets.get(t).and_then(|x| x.parts.get(self.places[i].part))
            else {
                continue;
            };
            let points: Vec<Option<Vec3>> =
                self.places[i].places.iter().map(|p| crate::factory::vertex_world(&p.vertex, part)).collect();
            let landing = self.places[i].landing.and_then(|v| crate::factory::vertex_world(&v, part));
            let candidates = self.place_candidates();
            for (k, point) in points.into_iter().enumerate() {
                let Some(point) = point else { continue };
                if self.place_on_damaged_node(t, self.places[i].part, self.places[i].places[k].vertex.joint) {
                    continue;
                }
                if timer_out(now, self.places[i].places[k].due_ms) {
                    let period = self.places[i].period();
                    let place = &mut self.places[i].places[k];
                    place.due_ms = now.floor() + period;
                    let bound = speed_bound(place.vertex.flags);
                    place.occupants = candidates
                        .iter()
                        .filter(|(_, origin, speed)| {
                            *speed <= bound && holds(point, place.vertex.flags, *origin)
                        })
                        .map(|(c, _, _)| *c)
                        .collect();
                }
                let flags = self.places[i].places[k].vertex.flags;
                let mut working = flags & PLACE_TELEPORT_IN != 0 && self.teleport_powered(t);
                let count = self.places[i].places[k].occupants.len();
                for occupant in self.places[i].places[k].occupants.clone() {
                    if flags & PLACE_LOADING != 0 {
                        working |= self.ore_place(t, occupant, count, dt, true);
                    }
                    if flags & PLACE_UNLOADING != 0 {
                        working |= self.ore_place(t, occupant, count, dt, false);
                    }
                    if flags & PLACE_DOCK != 0 {
                        working |= self.dock(t, occupant, dt);
                    }
                    if flags & PLACE_TELEPORT_IN != 0 && self.teleport_in(t, occupant, landing) {
                        self.places[i].places[k].due_ms = 0.0;
                    }
                    if flags & PLACE_TELEPORT_OUT != 0 {
                        self.teleport_out(t, occupant);
                    }
                }
                self.place_at_work(i, k, working);
            }
        }
    }

    /// A place's byte, as it changes (`Behavior.dll:0x10019772`–`0x10019814`): every class-25
    /// item on the place's own node, or every one of the building's at an in place, is sent
    /// switch word `0x20`, or 0.
    fn place_at_work(&mut self, i: usize, k: usize, working: bool) {
        let set = &mut self.places[i];
        let place = &mut set.places[k];
        if place.working == working {
            return;
        }
        place.working = working;
        let (node, flags) = (place.vertex.joint, place.vertex.flags);
        for part in &mut set.parts {
            if part.node == node as i32 || flags & PLACE_TELEPORT_IN != 0 {
                part.on = working;
            }
        }
    }

    /// The building's class-25 items' update (`Control.dll:0x10020900`): what each one's group
    /// asks of the effects its load group made.
    fn step_place_parts(&mut self, i: usize, now: f64) {
        let t = self.places[i].target;
        let part = self.places[i].part;
        let life =
            self.battle.combat.targets.get(t).and_then(|x| x.parts.get(part)).and_then(|p| p.life.as_ref());
        let mut runs: Vec<(i32, i32, i32)> = Vec::new();
        for item in &mut self.places[i].parts {
            let alive = usize::try_from(item.node).is_ok_and(|n| crate::play::node_alive(life, n));
            runs.extend_from_slice(item.step(now, alive));
        }
        for (action, v4, v5) in runs {
            let owner = crate::fx::Owner::Building(t, v4);
            match action {
                ACT_START_EFFECT => self.fx.restart(owner, now, u32::try_from(v5).ok()),
                ACT_RESTART_EFFECT => self.fx.back_to_own(owner),
                _ => {}
            }
        }
    }

    /// Whether the tick passes a place over whole (`0x10018b55`-`0x10018b83`): its node's value,
    /// `IAnimation` slot 16, is not 0. Its occupants are not refreshed and nothing is done to them.
    fn place_on_damaged_node(&self, t: usize, part: usize, joint: u32) -> bool {
        let life =
            self.battle.combat.targets.get(t).and_then(|x| x.parts.get(part)).and_then(|p| p.life.as_ref());
        crate::capture::node_value(life, joint as usize) != 0
    }

    /// The light every dock stands lit with while its glow is at rest, reaching
    /// [`DOCK_LIGHT_RANGE`]: for each class-25 item on a dock's node, the light of each glow its
    /// start group starts, where that glow's own stands as its window opens and in its colour.
    /// On the 15 docks with a glow that is `f_recharge_r`'s, (3, 0.6, 0.6), kind 7 and so lighting
    /// everything, half its frame's first axis out from the `rech` points: 0.42 m from the
    /// valley tower's dock vertex and 0.5 m from the generator's indoor one. It burns whatever
    /// the building's clan and whoever stands there, as long as the building stands and the
    /// glow's node is there. A glow at work, started in a mode of its own, sweeps its own light
    /// as read, and this one gives way to it.
    ///
    /// STAND-IN: docs/24-motion.md#a-dock-lights-whoever-stands-on-it--seen -- the game is seen
    /// to light whoever stands on a dock steadily, with no glow drawn, none of its sound and the
    /// building neutral or an enemy's; the read gives a glow at rest no light
    /// (`Effect.dll:0x1000f6ab`, `0x10005cd1`, `0x10007a30`) and finds no other light there.
    pub fn dock_lights(&self) -> Vec<(crate::fx::Owner, parkan_sim::effects::PointLight)> {
        use crate::fx::Owner;
        let now = self.hero.time_ms;
        let (mut out, mut own) = (Vec::new(), Vec::new());
        for set in &self.places {
            if !self.battle.combat.targets.get(set.target).is_some_and(|x| x.alive) {
                continue;
            }
            let on_dock = |node: i32| {
                set.places.iter().any(|p| p.vertex.flags & PLACE_DOCK != 0 && p.vertex.joint as i32 == node)
            };
            for item in set.parts.iter().filter(|item| on_dock(item.node)) {
                for id in item.glows() {
                    let owner = Owner::Building(set.target, id);
                    for (_, glow) in self.fx.instances.iter().filter(|(o, _)| *o == owner) {
                        own.clear();
                        glow.lights(now, &mut own);
                        if glow.mode != glow.effect.header.mode || !own.is_empty() {
                            continue;
                        }
                        let mut lights = Vec::new();
                        glow.lights_at_opening(DOCK_LIGHT_RANGE, &mut lights);
                        out.extend(lights.into_iter().map(|l| (owner, l)));
                    }
                }
            }
        }
        out
    }

    /// Every dock a refit of unit `t` may pick (docs/27, "Which dock a refit picks"): one for
    /// each live, finished Outpost, factory or generator of the unit's clan or an ally's
    /// (`Behavior.dll:0x100156b0`), its first ground-level dock in the hall way's order, the
    /// vertex `MakeInsideDest` routes to as well (`ArealMap.dll:0x1000a7e0`, any bit of `0x620`
    /// and the ground-level bit, `0x10023ccd`, `0x10001357`). A bunker's, a tower's and the large
    /// ruin's docks, all indoors, serve whoever walks in and are never picked. Each is carried
    /// into the world, with whether it is the unit's own clan's and whether its node is damaged;
    /// what the walker's search would cost to reach it is not asked here ([`Play::dock_reach`]).
    pub fn docks_for(&self, t: usize) -> Vec<Dock> {
        let clan = self.units.get(t).and_then(|u| u.clan);
        let mut out = Vec::new();
        for set in &self.places {
            let b = set.target;
            if !self.battle.combat.targets.get(b).is_some_and(|x| x.alive) || self.building_itself(b) {
                continue;
            }
            if !REFIT_BUILDINGS.contains(&self.units.get(b).map_or(0, |u| u.type_word)) {
                continue;
            }
            let owner = self.units.get(b).and_then(|u| u.clan);
            let own = owner.is_some() && owner == clan;
            if !own && !self.allied_to(clan, owner) {
                continue;
            }
            let Some(part) = self.battle.combat.targets[b].parts.get(set.part) else { continue };
            let id = self.units[b].logical_id;
            let first = set
                .places
                .iter()
                .enumerate()
                .find(|(_, p)| p.vertex.flags & PLACE_DOCK != 0 && p.vertex.flags & GROUND_LEVEL != 0);
            let Some((index, place)) = first else { continue };
            let Some(at) = crate::factory::vertex_world(&place.vertex, part) else { continue };
            let (radius, height, below) = extent(place.vertex.flags);
            let damaged = self.place_on_damaged_node(b, set.part, place.vertex.joint);
            out.push(Dock {
                id,
                index,
                at,
                ground_level: true,
                radius,
                height,
                below,
                own,
                damaged,
                reach: None,
                corner: None,
            });
        }
        out
    }

    /// The docks [`Play::docks_for`] lists for robot target `t`, each with what a pick weighs
    /// it by (`Behavior.dll:0x10023b60`): the cost the walker's own search puts on the way from
    /// where `t` stands to it, `None` where it finds none ([`Play::reach_in`]); and, for a flyer,
    /// the corner of the building's contour nearest it across the ground, where the second
    /// pick sends it first (`0x1002e960`).
    pub fn dock_reach(&mut self, t: usize, docks: &mut [Dock]) {
        let Some(from) = self.robots.iter().find(|(rt, _)| *rt == t).map(|(_, r)| r.walker.body.position)
        else {
            return;
        };
        let flyer = self.flies(t);
        for d in docks.iter_mut() {
            let Some(b) =
                self.units.iter().position(|u| u.logical_id == d.id && u.kind == mission::KIND_BUILDING)
            else {
                continue;
            };
            d.reach = self.reach_in(t, b, from, d.at);
            if flyer {
                let across = |p: &Vec3| p.truncate().distance(from.truncate());
                d.corner = self.contour(b).into_iter().min_by(|a, c| across(a).total_cmp(&across(c)));
            }
        }
    }

    /// The ore a mine's loading place (`0x8`, "Mined", `Behavior.dll:0x10019482`) or a
    /// storage's unloading place (`0x10`, "Stored", `0x100195b8`) moves by itself, over `dt`
    /// seconds, for one of its `count` occupants: a transport or a builder of the building's
    /// clan whose property `0x208` is 0 -- set only while an object is not simulated here, so
    /// always 0 in single play (docs/23, "The ore a place moves by itself"). Each such
    /// occupant's share is `dt / count` of a rate a second (`0x10019588`, `0x100196d4`):
    ///
    /// - at a loading place, the building gives: the smaller of its efficiency times its
    ///   `Transfer_Ore_OffBoard` and the unit's `Transfer_Ore_OnBoard`, 1 a second at a small
    ///   mine;
    /// - at an unloading place, a transport gives: the smaller of the storage's
    ///   `Transfer_Ore_OnBoard` and the transport's efficiency times its
    ///   `Transfer_Ore_OffBoard`, which is nothing ([`UNIT_KPD`]);
    /// - and a builder there is given, as at a loading place ("Stored ???").
    ///
    /// Moved as `0x100155f0` moves it: no more than the giver holds or the taker has room for.
    fn ore_place(&mut self, t: usize, occupant: Child, count: usize, dt: f32, loading: bool) -> bool {
        let Child::Robot(r) = occupant else { return false };
        let Some(Some(clan)) = self.occupant_clan(occupant) else { return false };
        if !self.battle.combat.targets.get(t).is_some_and(|x| x.alive)
            || self.units.get(t).and_then(|u| u.clan) != Some(clan)
        {
            return false;
        }
        let type_word = self.units.get(r).map_or(0, |u| u.type_word);
        if type_word != TRANSPORT && type_word != BUILDER {
            return false;
        }
        let Some(site) = self.economy.site(t) else { return true };
        let (gives, takes) = (site.kpd() * site.off_board, site.on_board);
        let (on_board, off_board) = self.economy.unit_rates(&self.assembly, type_word);
        let share = dt / count.max(1) as f32;
        if loading || type_word == BUILDER {
            self.economy.transfer(t, r, share * gives.min(on_board));
        } else {
            self.economy.transfer(r, t, share * takes.min(UNIT_KPD * off_board));
        }
        true
    }

    /// The clan of a place's occupant, and whether it is still there to act on.
    fn occupant_clan(&self, occupant: Child) -> Option<Option<i64>> {
        match occupant {
            Child::Hero => (!self.hero.dead()).then_some(Some(self.player_clan)),
            Child::Robot(r) => self
                .battle
                .combat
                .targets
                .get(r)
                .filter(|x| x.alive)
                .map(|_| self.units.get(r).and_then(|u| u.clan)),
        }
    }

    /// A dock (`0x10019251`): every unit standing in it that belongs to the building's clan or
    /// an ally (`0x10019318`) gains, over `dt` seconds, [`DOCK_SHARE`] a second of a full
    /// battery (`0x10019372`), of its full life, destroyed parts restored with it, and of its
    /// fight shield's mean sector fill (`0x10018100`), and of each of its guns' magazine and
    /// capacitor (`0x100181e0`). See docs/27, "What a dock gives". Returns whether this occupant
    /// is one it serves, which sets the place's byte (`0x10019348`) whether or not it lacks
    /// anything.
    ///
    /// STAND-IN: docs/27-ownership.md#what-a-dock-gives--read -- every part the unit has in the
    /// air is taken out of it here, where the game drops each one's flight as its own node is
    /// restored (`Control.dll:0x10011220`).
    fn dock(&mut self, t: usize, occupant: Child, dt: f32) -> bool {
        let Some(Some(clan)) = self.occupant_clan(occupant) else { return false };
        if !self.battle.combat.targets.get(t).is_some_and(|x| x.alive) {
            return false;
        }
        let owner = self.units.get(t).and_then(|u| u.clan);
        if owner != Some(clan) && !self.allied_to(owner, Some(clan)) {
            return false;
        }
        let share = DOCK_SHARE * dt;
        match occupant {
            Child::Hero => {
                let mut lives: Vec<&mut Life> = self.hero.lives.iter_mut().flatten().collect();
                raise_life_share(&mut lives, share);
                if let Some(shield) = self.battle.combat.hero.as_mut().and_then(|h| h.shield.as_mut()) {
                    shield.dock(share);
                }
                if let Some(power) = self.hero.robot.power.as_mut() {
                    power.set_fill(power.fill() + share);
                }
                for g in &mut self.hero.robot.guns {
                    g.rearm(share);
                }
            }
            Child::Robot(r) => {
                if let Some(target) = self.battle.combat.targets.get_mut(r) {
                    let mut lives: Vec<&mut Life> =
                        target.parts.iter_mut().filter_map(|p| p.life.as_mut()).collect();
                    raise_life_share(&mut lives, share);
                    if let Some(shield) = target.shield.as_mut() {
                        shield.dock(share);
                    }
                }
                self.flights.retain(|f| f.target != r);
                if let Some((_, robot)) = self.robots.iter_mut().find(|(rt, _)| *rt == r) {
                    for g in &mut robot.guns {
                        g.rearm(share);
                    }
                    if let Some(power) = robot.power.as_mut() {
                        power.set_fill(power.fill() + share);
                    }
                }
            }
        }
        true
    }

    /// An in place (`0x10018c84`–`0x10019132`): a hero of the teleport's owner, while that owner
    /// holds every generator on the map and at least one, is put on the landing vertex, its
    /// rotation and speed kept, nothing played. True when it was moved.
    ///
    /// The game also asks that property `0x208`, a network mirror's flag by its neighbours, be
    /// 0; in single play it is.
    fn teleport_in(&mut self, t: usize, occupant: Child, landing: Option<Vec3>) -> bool {
        let Some(Some(clan)) = self.occupant_clan(occupant).filter(|_| self.hero_type(occupant)) else {
            return false;
        };
        let teleport_alive = self.battle.combat.targets.get(t).is_some_and(|x| x.alive);
        if !teleport_alive || self.units.get(t).and_then(|u| u.clan) != Some(clan) {
            return false;
        }
        if !self.holds_every_generator(clan) {
            return false;
        }
        let Some(at) = landing else { return false };
        match occupant {
            Child::Hero => self.hero.walker.put(at),
            Child::Robot(r) => {
                if let Some((_, robot)) = self.robots.iter_mut().find(|(rt, _)| *rt == r) {
                    robot.walker.put(at);
                }
            }
        }
        true
    }

    /// Whether `clan` holds every generator on the map, and at least one.
    fn holds_every_generator(&self, clan: i64) -> bool {
        // Queue 3 holds a generator until it is deleted, and one that dies is only marked: its
        // owner word reads 0xfffe, nobody's, and ends the walk (docs/27, "Teleport in").
        let generators: Vec<Option<i64>> = self
            .units
            .iter()
            .zip(&self.battle.combat.targets)
            .enumerate()
            .filter(|(g, (u, _))| {
                u.type_word == BUILDING_GENERATOR && !self.deleted.get(*g).is_some_and(|d| *d)
            })
            .map(|(_, (u, x))| {
                let marked = x.parts.first().and_then(|p| p.life.as_ref()).is_some_and(|l| l.marked);
                if x.alive && !marked { u.clan } else { None }
            })
            .collect();
        every_generator_held(&generators, clan)
    }

    /// An in place's byte (`0x10018bb7`–`0x10018c6c`): its teleport's clan is not neutral and
    /// holds every generator, whoever stands there or nobody.
    fn teleport_powered(&self, t: usize) -> bool {
        self.units
            .get(t)
            .and_then(|u| u.clan)
            .is_some_and(|c| self.thinks(Some(c)) && self.holds_every_generator(c))
    }

    /// An out place (`0x10019158`–`0x1001923e`): a hero, whatever its clan, raises its
    /// teleport's clan's `Hero_Teleported` on every tick it stays (`0x1000c7d0`).
    fn teleport_out(&mut self, t: usize, occupant: Child) {
        if !self.hero_type(occupant) || !matches!(self.occupant_clan(occupant), Some(Some(_))) {
            return;
        }
        let Some(clan) = self.units.get(t).and_then(|u| u.clan) else { return };
        let Some(p) = self.progression.as_mut() else { return };
        let notices = p.hero_teleported(clan);
        for n in &notices {
            let says = p.say(n);
            self.says.extend(says);
        }
    }
}

/// The in place's power walk (`0x10018d9d`-`0x10018dee`) over each generator still in queue 3,
/// by its owner, `None` for one whose word reads `0xfffe`: another's owner ends it, and at least
/// one must be `clan`'s.
fn every_generator_held(generators: &[Option<i64>], clan: i64) -> bool {
    !generators.is_empty() && generators.iter().all(|c| *c == Some(clan))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertex(flags: u32) -> Vertex {
        Vertex { position: [0.0; 3], flags, joint: 0 }
    }

    #[test]
    fn a_place_is_an_upright_cylinder_deeper_below_a_pod_or_an_out_place() {
        let v = Vec3::new(10.0, 20.0, 5.0);
        assert!(holds(v, PLACE_TELEPORT_IN, Vec3::new(14.9, 20.0, 5.0)));
        assert!(!holds(v, PLACE_TELEPORT_IN, Vec3::new(15.1, 20.0, 5.0)), "past the radius");
        assert!(holds(v, PLACE_TELEPORT_IN, Vec3::new(10.0, 20.0, 8.0)));
        assert!(!holds(v, PLACE_TELEPORT_IN, Vec3::new(10.0, 20.0, 8.1)), "above the height");
        assert!(holds(v, PLACE_TELEPORT_IN, Vec3::new(10.0, 20.0, 2.9)), "2.1 below an in place");
        assert!(!holds(v, PLACE_TELEPORT_IN, Vec3::new(10.0, 20.0, 2.8)));
        assert!(holds(v, PLACE_TELEPORT_OUT, Vec3::new(10.0, 20.0, 2.0)), "3 below an out place");
        assert!(!holds(v, PLACE_TELEPORT_OUT, Vec3::new(10.0, 20.0, 1.9)));
        let ground = PLACE_TELEPORT_IN | GROUND_LEVEL;
        assert!(holds(v, ground, Vec3::new(19.9, 20.0, 17.0)), "10 across and 12 up at ground level");
        assert!(!holds(v, ground, Vec3::new(10.0, 20.0, -3.5)), "8.4 below");
    }

    /// What the timers' stream can move: on a frame every ms, a place's occupants are refreshed
    /// at a tick of its set, 65 to 254 ms after the last time, wherever the stream stands, and
    /// 144 on the mean.
    #[test]
    fn a_places_occupants_are_refreshed_within_254_ms_whatever_the_stream() {
        let hall = HallWay { vertices: vec![vertex(PLACE_TELEPORT_IN)], links: Vec::new() };
        for seed in [0, 1, 77, 9001] {
            let mut set = Places::of(&hall, seed, 0).unwrap();
            let (mut last, mut gaps) = (None, Vec::new());
            for now in (1..2_000_000).map(f64::from) {
                if !timer_out(now, set.due_ms) {
                    continue;
                }
                set.due_ms = now + set.period();
                if timer_out(now, set.places[0].due_ms) {
                    set.places[0].due_ms = now + set.period();
                    gaps.extend(last.map(|l: f64| now - l));
                    last = Some(now);
                }
            }
            let (least, most) = gaps.iter().fold((f64::MAX, 0.0_f64), |(a, b), &g| (a.min(g), b.max(g)));
            assert!((65.0..=254.0).contains(&least) && most <= 254.0, "{least} to {most}");
            let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
            assert!((mean - 144.0).abs() < 2.0, "{mean}");
        }
    }

    #[test]
    fn a_dock_and_a_teleport_place_are_kept_and_the_landing_needs_its_bit() {
        let hall = HallWay {
            vertices: vec![
                vertex(hallway::PLACE_POD),
                vertex(PLACE_TELEPORT_IN),
                vertex(TELEPORT_LANDING),
                vertex(PLACE_TELEPORT_OUT),
                vertex(0),
                // The Outpost's ground-level dock, and a bunker's indoor one.
                vertex(0x1000_0620),
                vertex(0x620),
            ],
            links: Vec::new(),
        };
        let p = Places::of(&hall, 7, 0).expect("a dock and the teleport places");
        assert_eq!(p.places.iter().map(|x| x.index).collect::<Vec<_>>(), [1, 3, 5, 6]);
        assert_eq!(p.landing.map(|v| v.flags), Some(TELEPORT_LANDING));
        assert!(!is_place(TELEPORT_LANDING), "the landing is no place");
        let pods = HallWay { vertices: vec![vertex(hallway::PLACE_POD)], links: Vec::new() };
        assert!(Places::of(&pods, 0, 0).is_none());
    }

    #[test]
    fn only_a_teleports_place_holds_an_occupant_that_is_moving() {
        assert_eq!(speed_bound(PLACE_DOCK), SPEED_BOUND);
        assert_eq!(speed_bound(hallway::PLACE_POD), SPEED_BOUND);
        assert_eq!(speed_bound(PLACE_TELEPORT_IN), TELEPORT_SPEED_BOUND);
        assert_eq!(speed_bound(PLACE_TELEPORT_OUT), TELEPORT_SPEED_BOUND);
        assert_eq!(speed_bound(0x1000_0620), SPEED_BOUND, "a ground-level dock stands still too");
    }

    #[test]
    fn the_set_measures_a_docks_give_over_the_time_since_it_last_ticked() {
        let mut p =
            Places::of(&HallWay { vertices: vec![vertex(0x620)], links: Vec::new() }, 3, 0).expect("a dock");
        assert_eq!(p.since(1000.0), 0.0, "nothing before its first tick");
        assert_eq!(p.since(1100.0), 0.1);
        assert_eq!(p.since(1164.0), 0.064);
    }

    #[test]
    fn the_timer_runs_64_to_127_whole_ms() {
        let mut p =
            Places::of(&HallWay { vertices: vec![vertex(PLACE_TELEPORT_IN)], links: Vec::new() }, 3, 0)
                .expect("a place");
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..4000 {
            let ms = p.period();
            assert_eq!(ms.fract(), 0.0, "{ms}");
            seen.insert(ms as u32);
        }
        assert_eq!(seen.first(), Some(&64));
        assert_eq!(seen.last(), Some(&127));
        assert_eq!(seen.len(), 64);
    }

    #[test]
    fn a_dead_generator_stays_in_the_queue_and_ends_the_power_walk() {
        let (mine, theirs) = (1, 2);
        assert!(every_generator_held(&[Some(mine), Some(mine)], mine));
        assert!(!every_generator_held(&[], mine), "at least one");
        assert!(!every_generator_held(&[Some(mine), Some(theirs)], mine));
        assert!(!every_generator_held(&[Some(mine), None], mine), "a word of 0xfffe is nobody's");
    }
}
