//! The six missions nobody had played here, each brought to its win: C03 M03 and M04, C04 M01 and
//! M02, C05 M01 and M02. Missions open one by one, so one that cannot be won shuts all after it.
//!
//! What is played goes by the player's own keys, mouse and orders, from where the mission starts
//! the hero: it walks, boards, drives and fires, takes a building at its pod and goes through a
//! teleport, and everybody else does as their scripts say. **One thing is only set up**: the hero,
//! the unit it drives and those named in [`Player::kept`] are made whole every tick. So these say
//! that nothing on the way to a win is missing, and nothing of how hard the way is. The ways are
//! a walker's search of the areal map, and where that has none, places a player sees for himself.
//!
//! **Looking a way up changes nothing.** The search draws on the walker random the AI walks by
//! (`Behavior.dll:0x10042c10`), and the harness puts it back after each of its own, as a player's
//! eyes on the map draw on nothing of the game's: so a step more or less in the harness leaves the
//! mission's own walks as they were. Which way the draws fall is still chance, and a plan that
//! wins on one stream may lose on the next: `PARKAN_WALK_SEED` starts the walker random elsewhere,
//! to play a plan on other draws than the play's own.
//!
//! The control is C01 M04, won here the same way and by a person before. What the same steps come
//! to where something on the way is missing is in the tests too: an arc walked under while a
//! generator is another clan's, and two missions lost as their scripts have it.

use crate::common::*;
use crate::mission_04::TELEPORT_CHAMBER_ROUTE;
use glam::{Vec2, Vec3};
use parkan_formats::gamedir;
use parkan_sim::behaviour::Task;
use parkan_sim::orders::{self, Order, Target};
use parkan_world::buildings::Phase;
use parkan_world::keys::Keys;
use parkan_world::play::{Mode, Play};

const TICK_MS: f64 = 1000.0 / 60.0;
/// How near its goal a walk that leads by it is left for a straight line.
const STEP_ACROSS: f32 = 12.0;

/// The logical id of a mission's building `n`.
const fn building(n: i32) -> i32 {
    i32::MIN | n
}

struct Player {
    play: Play,
    /// The way the hero went into the building it is in, for it to go out by.
    way_in: Vec<Vec3>,
    /// Units of the player's that are kept whole besides.
    kept: Vec<usize>,
}

impl Player {
    /// The mission at the medium level, a second in.
    fn new(mission: &str) -> Player {
        Player::at_level(mission, 1)
    }

    /// `PARKAN_WALK_SEED` starts the walker random elsewhere, to try a plan on other draws than the
    /// play's own: a plan that wins on one stream and loses on the next wins by chance.
    fn at_level(mission: &str, level: usize) -> Player {
        let mut play = campaign_play_at(mission, Some(level));
        if let Ok(seed) = std::env::var("PARKAN_WALK_SEED") {
            let seed = seed.parse().expect("PARKAN_WALK_SEED is a number");
            assert_ne!(seed, 0, "a xorshift from 0 stays there");
            play.walk_seed = seed;
        }
        // The engine's own keys, whatever the install or the player has made of them.
        play.set_keys(Keys::listed()).unwrap();
        let mut player = Player { play, way_in: Vec::new(), kept: Vec::new() };
        player.wait(1.0);
        player
    }

    /// `order` given to the player's own unit `t`.
    fn order(&mut self, t: usize, order: &Order) {
        let (_, robot) = self.play.robots.iter_mut().find(|(x, _)| *x == t).expect("a robot of his");
        robot.order = Some(*order);
        robot.behaviour.order(order);
    }

    fn task(&self, t: usize) -> Task {
        self.play.robots.iter().find(|(x, _)| *x == t).expect("a robot").1.behaviour.task()
    }

    fn by_id(&self, id: i32) -> usize {
        self.play.units.iter().position(|u| u.logical_id == id).unwrap_or_else(|| panic!("no object {id}"))
    }

    fn at(&self, t: usize) -> Vec3 {
        self.play.battle.combat.targets[t].position
    }

    fn alive(&self, t: usize) -> bool {
        self.play.battle.combat.targets[t].alive
    }

    /// What function 52 answers for logical id `id`.
    fn owner(&self, id: i32) -> u32 {
        self.play.progression.as_ref().unwrap().progress.owner(id)
    }

    fn objectives(&self) -> Vec<u8> {
        self.play.progression.as_ref().unwrap().progress.objectives.iter().map(|o| o.state).collect()
    }

    fn outcome(&self) -> Option<bool> {
        self.play.progression.as_ref().unwrap().progress.outcome
    }

    /// Where the unit in the player's hands stands.
    fn here(&self) -> Vec3 {
        self.play.driven().walker.body.position
    }

    fn off(&self, goal: Vec3) -> f32 {
        self.here().truncate().distance(goal.truncate())
    }

    fn mine(&self, t: usize) -> bool {
        self.play.units[t].clan == Some(self.play.player_clan)
    }

    fn say(&self, what: &str) {
        eprintln!(
            "{:6.1} s  {what}: at {:.0?}, objectives {:?}, outcome {:?}",
            self.play.hero.time_ms / 1000.0,
            self.here().to_array(),
            self.objectives(),
            self.outcome()
        );
    }

    /// A tick, the hero and the unit it drives made whole before it.
    fn tick(&mut self, mouse: [f32; 2]) {
        let play = &mut self.play;
        let driven = play.driven_target();
        let whole = |t: &usize| driven == Some(*t) || self.kept.contains(t);
        let combat = &mut play.battle.combat;
        let units = combat.targets.iter_mut().enumerate().filter(|(t, _)| whole(t)).map(|(_, t)| t);
        let lives = combat.hero.iter_mut().chain(units).flat_map(|t| t.lives_mut()).filter(|l| !l.dead);
        for node in lives.flat_map(|l| l.nodes.iter_mut()) {
            (node.life, node.max) = (1.0e9, 1.0e9);
        }
        play.update_input();
        play.tick(TICK_MS, mouse);
    }

    fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            self.tick([0.0; 2]);
        }
    }

    /// The mouse counts that bring the eye's sight round to `way`.
    fn aim(&self, way: Vec3) -> [f32; 2] {
        use std::f32::consts::{PI, TAU};
        let wrap = |a: f32| (a + PI).rem_euclid(TAU) - PI;
        let heading = |v: Vec3| (-v.x).atan2(v.y);
        let pitch = |v: Vec3| v.z.atan2(v.truncate().length());
        let look = self.play.eye().forward;
        let counts = |off: f32| (-off * 40.0).clamp(-25.0, 25.0);
        [counts(wrap(heading(way) - heading(look))), counts(pitch(way) - pitch(look))]
    }

    /// Whether a door by the hero is on its way open. It starts as he comes within its reach, and a
    /// person stands until it is: one who runs into the leaves as they slide is thrown off his way, and
    /// at times up onto the roof (docs/24, "A runner between two sliding leaves").
    fn door_opening(&self) -> bool {
        self.play.buildings.iter().any(|b| {
            let opening = b.doors.iter().filter(|d| d.phase == Phase::Opening).flat_map(|d| &d.nodes);
            let solid = &self.play.ground.solids[b.target];
            opening.into_iter().any(|n| {
                let leaf = solid.nodes.iter().find(|s| s.part == b.part && s.node == *n);
                leaf.is_some_and(|s| s.centre.distance(self.here()) < s.radius + 6.0)
            })
        })
    }

    /// W held along `route`, turned toward each point in turn, until `done` or the route's end; on
    /// foot let go while a door ahead opens.
    fn follow(&mut self, route: &[Vec3], seconds: usize, done: impl Fn(&Player) -> bool) -> bool {
        self.play.key("SCAN_W", true);
        let mut next = 0;
        let (mut finished, mut waiting) = (false, false);
        for _ in 0..seconds * 60 {
            let on_foot = self.play.mode() == Mode::OnFoot;
            while next < route.len() && self.off(route[next]) < if on_foot { 1.2 } else { 8.0 } {
                next += 1;
            }
            finished = done(self);
            if finished || next == route.len() {
                break;
            }
            let way = (route[next] - self.here()).with_z(0.0);
            if on_foot {
                let waits = self.door_opening();
                if waits != waiting {
                    self.play.key("SCAN_W", !waits);
                    waiting = waits;
                }
                self.play.hero.walker.body.yaw = (-way.x).atan2(way.y);
                self.tick([0.0; 2]);
            } else {
                let mouse = self.aim(way);
                self.tick(mouse);
            }
        }
        self.play.key("SCAN_W", false);
        finished
    }

    /// `search` run for a machine of the hero's size, standing nowhere in particular: the play
    /// searches for its robots alone, so one on the ground, live or wrecked, stands in.
    ///
    /// It leaves the play as it found it, the walker random with the rest. A search draws on that
    /// random for each link's cost (`Behavior.dll:0x10042c10`), and every walk the AI makes after
    /// it would go on other draws: what the player looks up is his own eyes on the map, which draw
    /// on nothing of the game's.
    fn searched<R>(&mut self, search: impl FnOnce(&mut Play, usize) -> Option<R>) -> Option<R> {
        let stands_in = |r: &parkan_world::robot::Robot| !r.flyer && r.trail.on.is_none();
        let i = self.play.robots.iter().position(|(_, r)| stands_in(r)).expect("a machine on the ground");
        let size = std::mem::replace(&mut self.play.robots[i].1.size_class, self.play.hero.size_class);
        let (t, seed) = (self.play.robots[i].0, self.play.walk_seed);
        let found = search(&mut self.play, t);
        (self.play.robots[i].1.size_class, self.play.walk_seed) = (size, seed);
        found
    }

    /// The areal map's way from where the player stands to `goal`.
    fn way(&mut self, goal: Vec3) -> Option<Vec<Vec3>> {
        let from = self.here();
        self.way_from(from, goal)
    }

    fn way_from(&mut self, from: Vec3, goal: Vec3) -> Option<Vec<Vec3>> {
        let found = self.searched(|play, t| play.walker_search(t, from, goal)?.ok())?;
        Some(found.into_iter().map(|p| p.position).collect())
    }

    /// The way from `from` into building `b`, to the place on its hall way nearest `goal`: its
    /// places, and the first of them that is inside.
    fn way_in(&mut self, b: usize, from: Vec3, goal: Vec3) -> Option<(Vec<Vec3>, usize)> {
        let found = self.searched(|play, t| play.search_in(t, b, from, goal)?.ok())?;
        let inside = found.iter().position(|p| p.on.is_some()).unwrap_or(0);
        Some((found.into_iter().map(|p| p.position).collect(), inside))
    }

    /// Out of the building the hero stands in, by the way it went in, or by the one another would
    /// come in to it.
    fn go_out(&mut self) {
        let mut out = std::mem::take(&mut self.way_in);
        let here = self.here();
        let inside = self.play.driven().walker.ground.and_then(|g| g.solid).map(|(b, _)| b);
        if out.is_empty()
            && let Some(b) = inside
        {
            let mut found = None;
            self.spot(here, 240.0, |p, at| {
                found = p.way_in(b, at, here);
                found.is_some()
            });
            out = found.map(|(way, _)| way).unwrap_or_default();
        }
        out.reverse();
        self.follow(&out, 60, |_| false);
        self.step_off();
    }

    /// Off the building the unit in the player's hands still stands on, straight at the nearest
    /// open ground about it, and the next nearest where that does not get it off. A walk straight at
    /// a point leaves it at times on a building's body outside its hall way, a roof or a ledge,
    /// where no search starts.
    fn step_off(&mut self) {
        let on = |p: &Player| p.play.driven().walker.ground.is_some_and(|g| g.solid.is_some());
        let here = self.here();
        let mut tried = Vec::new();
        while on(self) && tried.len() < 8 {
            let Some(at) = self.spot(here, 120.0, |_, at| !tried.contains(&at)) else { break };
            tried.push(at);
            self.follow(&[at], 15, |p| !on(p));
        }
    }

    /// The spot nearest `to`, within `reach`, where the areal map lets a machine walk and `ok`.
    fn spot(&mut self, to: Vec3, reach: f32, mut ok: impl FnMut(&mut Player, Vec3) -> bool) -> Option<Vec3> {
        let rings = (1..=12).flat_map(|r| {
            (0..r * 4).map(move |i| {
                let way = Vec2::from_angle(i as f32 / (r * 4) as f32 * std::f32::consts::TAU);
                way * r as f32 * reach / 12.0
            })
        });
        for off in std::iter::once(Vec2::ZERO).chain(rings) {
            let p = to + off.extend(0.0);
            let graph = self.play.graph.as_ref().expect("an areal map");
            if graph.usable(p.x, p.y) && !graph.in_footprint(p.x, p.y) && ok(self, p) {
                return Some(p);
            }
        }
        None
    }

    /// Straight to the nearest ground with a way to `goal`, for one who stands where no search
    /// starts.
    fn step_back(&mut self, goal: Vec3) {
        let here = self.here();
        if let Some(p) = self.spot(here, 64.0, |p, at| p.way_from(at, goal).is_some()) {
            self.follow(&[p], 10, |_| false);
        }
    }

    /// To within `near` of `goal`: by the areal map's way as near as one goes, and on from there
    /// straight, as a player walks where the map's machines do not.
    fn go(&mut self, goal: Vec3, near: f32, seconds: usize) -> bool {
        self.go_out();
        let mut back = Vec::new();
        let mut stepped = false;
        for turn in 0..seconds.div_ceil(20) {
            if self.off(goal) <= near {
                break;
            }
            let mut way = self.way(goal);
            // Near by, a player walks straight at it before he looks for a way round.
            if way.is_none() && turn == 0 && self.off(goal) < 120.0 {
                way = Some(vec![goal]);
            }
            if way.is_none() {
                self.step_back(goal);
                way = self.way(goal);
            }
            if way.is_none() {
                way = self.spot(goal, 240.0, |p, at| p.way(at).is_some()).and_then(|at| self.way(at));
                let way = way.get_or_insert_default();
                let last = way.last().copied();
                way.push(goal);
                back = last.into_iter().chain([goal]).collect();
            }
            let way = way.expect("one way or the other");
            // The map's way may lead by the goal and round to it, and a person who comes by it steps
            // across. Tried once, as something may stand between.
            let by = if stepped { near } else { near.max(STEP_ACROSS) };
            self.follow(&way, 20, |p| p.off(goal) <= by);
            if self.off(goal) > near && self.off(goal) <= by {
                stepped = true;
                self.follow(&[goal], 5, |p| p.off(goal) <= near);
            }
        }
        self.way_in = back;
        self.off(goal) <= near
    }

    /// Into route `r`, well inside its outline, for the script to find the hero there.
    fn go_into(&mut self, r: usize) -> bool {
        use parkan_sim::progression::contains;
        self.go_out();
        let outline = self.play.progression.as_ref().unwrap().progress.areals.outlines[r].clone();
        let centre = outline.iter().map(|&q| Vec3::from(q)).sum::<Vec3>() / outline.len() as f32;
        let within = move |p: Vec3| {
            [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                .iter()
                .all(|d| contains(&outline, p.x + d.x * 8.0, p.y + d.y * 8.0))
        };
        let goal = self.spot(centre, 150.0, |p, at| within(at) && p.way(at).is_some());
        self.go(goal.unwrap_or(centre), 8.0, 300)
    }

    /// Tab, until `t` is the target.
    fn pick(&mut self, t: usize) -> bool {
        for _ in 0..=self.play.targets.listed.len() {
            if self.play.targets.current == Some(t) {
                break;
            }
            self.play.targets.select_next();
        }
        self.play.targets.current == Some(t)
    }

    /// The fire button held on `t` until it is dead, for at most `seconds`. The sight starts on the
    /// middle of its sphere, where a hull can be open: from a pod, at a flyer hanging still at its
    /// door, every round goes by the one line through the gap. So a second of fire that does it no
    /// harm is walked on, a quarter of its radius down, aside and up in turn.
    fn fire(&mut self, t: usize, seconds: usize) -> bool {
        const WALKED: [[f32; 2]; 5] = [[0.0, 0.0], [0.0, -0.25], [0.25, 0.0], [0.0, 0.25], [-0.25, 0.0]];
        let life = |p: &Player| -> f32 {
            p.play.battle.combat.targets[t].lives().flat_map(|l| &l.nodes).map(|n| n.life).sum()
        };
        let (mut least, mut vain, mut spot) = (life(self), 0, 0);
        self.pick(t);
        self.play.key("SCAN_LMOUSE", true);
        for _ in 0..seconds * 60 {
            if !self.alive(t) {
                break;
            }
            let now = life(self);
            vain = if now < least { 0 } else { vain + 1 };
            least = least.min(now);
            if vain == 60 {
                (vain, spot) = (0, (spot + 1) % WALKED.len());
            }
            let target = &self.play.battle.combat.targets[t];
            let way = target.centre - self.play.eye().position;
            let [aside, up] = WALKED[spot].map(|share| share * target.radius);
            let mouse = self.aim(way + way.cross(Vec3::Z).normalize_or_zero() * aside + Vec3::Z * up);
            self.tick(mouse);
        }
        self.play.key("SCAN_LMOUSE", false);
        !self.alive(t)
    }

    /// After `t`, which drives on, and `seconds` of fire at it from within `near`: whether it is dead.
    /// The way to it is looked for again every 4 s, and he stops within `near` of where it is by then, where
    /// [`Self::hunt`] goes to where it was as he set out and may pass it on the road.
    fn chase(&mut self, t: usize, near: f32, seconds: usize) -> bool {
        for _ in 0..8 {
            let at = self.at(t);
            if !self.alive(t) || self.off(at) <= near {
                break;
            }
            match self.way(at) {
                Some(way) => {
                    self.follow(&way, 4, |p| p.off(p.at(t)) <= near);
                }
                None => {
                    self.go(at, near, 20);
                }
            }
        }
        self.step_off();
        self.fire(t, seconds)
    }

    /// After `t`, and fire at it from within `near`, until it is dead.
    fn hunt(&mut self, t: usize, near: f32, rounds: usize) -> bool {
        (0..rounds).any(|_| {
            let at = self.at(t);
            self.go(at, near, 30);
            // Not from a building's body: a stage its node takes, from his own fire or anyone's,
            // kills whoever stands on it (docs/26, "What hangs on a node goes with its stage").
            self.step_off();
            self.fire(t, 8)
        })
    }

    /// After `t` with the guns of the unit in the player's hands, sparing its batteries, which
    /// nothing fills on a bot but a dock and which its engines draw on before its guns (docs/23,
    /// "Bots spend power through the same code"): it drives only to come within `reach` of `t`,
    /// and holds the button only while `t` is within `reach` and the sight is on it, until `t`
    /// is dead or `seconds` have gone by. The sight leads `t` by the flight of the slowest round it
    /// still has: a rocket's 80 m/s is over a second to 85 m, where a flyer at 8 to 15 m/s is by
    /// then as many metres on. With its clips empty only its lasers are left, which land at once
    /// and carry 1000 m, so nothing is spared by coming nearer and it fires from where it stands.
    ///
    /// Eight seconds that did the target's body no harm with the button held for two of them were
    /// spent on what stands between, so it drives round for the next.
    fn spare(&mut self, t: usize, reach: f32, seconds: f64) -> bool {
        let end = self.play.hero.time_ms + seconds * 1000.0;
        let centre = |p: &Player| p.play.battle.combat.targets[t].centre;
        let body = |p: &Player| -> f32 {
            p.play.battle.combat.targets[t].lives().filter_map(|l| l.nodes.first()).map(|n| n.life).sum()
        };
        let mut vain = false;
        while self.alive(t) && self.play.hero.time_ms < end {
            let clips = self.play.driven().guns.iter().any(|g| g.magazine > 0 && g.rounds > 0);
            let reach = if clips { reach } else { 1000.0 };
            if vain || centre(self).distance(self.play.eye().position) > reach {
                let at = self.at(t);
                self.go(at, reach.min(100.0) * 0.6, 20);
            }
            self.pick(t);
            let life = body(self);
            let (mut held, mut fired) = (false, 0);
            let (mut was, mut drift) = (centre(self), Vec3::ZERO);
            for _ in 0..8 * 60 {
                if !self.alive(t) {
                    break;
                }
                let now = centre(self);
                drift = drift.lerp((now - was) * 60.0, 0.1);
                was = now;
                let loaded = self.play.driven().guns.iter().filter(|g| g.rounds != 0 && g.round_speed > 0.0);
                let slowest = loaded.map(|g| g.round_speed).fold(f32::MAX, f32::min);
                let way = now - self.play.eye().position;
                let way = way + drift * (way.length() / slowest);
                let sight = (self.play.battle.combat.targets[t].radius * 0.5 / way.length()).atan();
                let on = way.length() <= reach && self.play.eye().forward.angle_between(way) < sight;
                if on != held {
                    self.play.key("SCAN_LMOUSE", on);
                    held = on;
                }
                fired += usize::from(held);
                let mouse = self.aim(way);
                self.tick(mouse);
            }
            self.play.key("SCAN_LMOUSE", false);
            vain = fired >= 2 * 60 && body(self) >= life;
        }
        !self.alive(t)
    }

    /// On the pod of building `b`, just taken, where the hero is in the way of whoever comes to take
    /// it back, and fire on each that does: until the enemy has nobody small enough to send left,
    /// or none has come for two minutes.
    fn hold(&mut self, b: usize) -> bool {
        let mut quiet = 0;
        for _ in 0..300 {
            let small = |p: &Player, t: usize, size: u8| {
                matches!(size, 1 | 2) && p.alive(t) && p.play.hostile(p.play.units[t].clan)
            };
            let enemies = self.play.robots.iter().filter(|(t, r)| small(self, *t, r.size_class));
            let enemies: Vec<usize> = enemies.map(|(t, _)| *t).collect();
            if enemies.is_empty() || quiet >= 60 {
                break;
            }
            quiet += 1;
            if let Some(t) = enemies.into_iter().find(|&t| self.at(t).distance(self.here()) < 12.0) {
                // One over the roof is not to be had from under it.
                if self.fire(t, 20) {
                    quiet = 0;
                    self.say("shot one come to take it back");
                } else {
                    quiet += 10;
                }
            }
            self.wait(2.0);
        }
        self.mine(b)
    }

    /// After every enemy small enough to take a building, within `reach` of `at`, until none is left.
    fn clear(&mut self, at: Vec3, reach: f32) -> bool {
        for _ in 0..20 {
            let small = |p: &Player, t: usize, size: u8| {
                matches!(size, 1 | 2) && p.alive(t) && p.play.hostile(p.play.units[t].clan)
            };
            let near = |p: &Player, t: usize| p.at(t).truncate().distance(at.truncate());
            let enemies = self.play.robots.iter().filter(|(t, r)| small(self, *t, r.size_class));
            let next = enemies.map(|(t, _)| (*t, near(self, *t))).filter(|&(_, d)| d < reach);
            let Some((t, _)) = next.min_by(|a, b| a.1.total_cmp(&b.1)) else { return true };
            self.hunt(t, 80.0, 1);
        }
        false
    }

    /// After every enemy sent to take one of `buildings`, wherever it is: each small unit whose
    /// search names one of them, or the kind of building one of them is, is hunted down, until
    /// none has been sent for `quiet` seconds. A clan sends one of its own after a building it has
    /// lost, out of what patrols about its other buildings, some way off.
    fn hunt_capturers(&mut self, buildings: &[usize], quiet: f32) -> bool {
        use parkan_sim::behaviour::Search;
        let ids: Vec<i32> = buildings.iter().map(|&b| self.play.units[b].logical_id).collect();
        let kinds: Vec<u32> = buildings.iter().map(|&b| self.play.units[b].type_word).collect();
        let mut calm = 0.0;
        for _ in 0..200 {
            let small = |p: &Player, t: usize, size: u8| {
                matches!(size, 1 | 2) && p.alive(t) && p.play.hostile(p.play.units[t].clan)
            };
            let sent = |task: Task| match task {
                Task::Search { search: Search::Building(x), .. } => ids.contains(&x),
                Task::Search { search: Search::Capture(mask), .. } => kinds.iter().any(|&k| k & !mask == 0),
                _ => false,
            };
            let coming = self.play.robots.iter().filter(|(t, r)| small(self, *t, r.size_class));
            let coming = coming.filter(|(_, r)| sent(r.behaviour.task())).map(|(t, _)| *t);
            let here = self.here();
            let next =
                coming.min_by(|&a, &c| self.at(a).distance(here).total_cmp(&self.at(c).distance(here)));
            match next {
                Some(t) => {
                    self.hunt(t, 80.0, 3);
                    self.say("hunted one sent to take it back");
                    calm = 0.0;
                }
                None if calm >= quiet => return true,
                None => {
                    self.wait(2.0);
                    calm += 2.0;
                }
            }
        }
        false
    }

    /// To `t`'s side, pick it, and Enter: a neutral one is taken, and a large one boarded.
    fn enter(&mut self, t: usize) -> bool {
        let at = self.at(t);
        assert!(self.go(at, 14.0, 300), "the hero comes to {} and not to {at}", self.here());
        self.wait(1.0);
        assert!(self.pick(t), "{} is on the hero's list", self.play.units[t].name);
        press_enter(&mut self.play);
        self.mine(t)
    }

    /// Into building `b` and onto its pod, and stand there until `done`: by the search's way in, or
    /// from a spot outside that has one. Where it is `done` already the hero stays where it is: the
    /// way in is kept to go out by, and one it had not walked would have it go out from the pod it
    /// is not on, which from outside runs it up the building's ledges, to stand there for good.
    fn stand_on_pod(&mut self, b: usize, done: impl Fn(&Player) -> bool) -> bool {
        if done(self) {
            return true;
        }
        let parts = &self.play.battle.combat.targets[b].parts;
        let pod = self.play.buildings.iter().find(|x| x.target == b);
        let pod = pod.and_then(|x| x.pod_centre(&parts[x.part])).expect("a pod");
        for _ in 0..4 {
            self.go_out();
            let mut way = self.way_in(b, self.here(), pod);
            if way.is_none()
                && let Some(door) = self.spot(self.at(b), 150.0, |p, at| p.way_in(b, at, pod).is_some())
            {
                self.go(door, 2.0, 300);
                way = self.way_in(b, self.here(), pod);
            }
            let Some((way, inside)) = way else {
                self.say("no way in");
                continue;
            };
            self.follow(&way, 180, &done);
            self.way_in = way[inside.saturating_sub(1)..].to_vec();
            for _ in 0..12 * 60 {
                if done(self) {
                    return true;
                }
                self.tick([0.0; 2]);
            }
            self.say("not on the pod");
        }
        false
    }

    /// The driven flyer to within `near` of `to`, `above` over the higher of the ground under it and
    /// 40 m ahead.
    fn fly(&mut self, to: Vec3, near: f32, above: f32, seconds: usize) -> bool {
        let mut held = [false; 3];
        for _ in 0..seconds * 60 {
            let at = self.here();
            let way = (to - at).truncate();
            let there = way.length() <= near;
            let ground = |p: Vec2| self.play.ground.below(p.x, p.y, 1.0e5).map_or(0.0, |h| h.point.z);
            let want =
                ground(at.truncate()).max(ground(at.truncate() + way.normalize_or_zero() * 40.0)) + above;
            let keys = if there { [false; 3] } else { [true, at.z < want - 3.0, at.z > want + 3.0] };
            for (i, key) in ["SCAN_W", "SCAN_R", "SCAN_F"].into_iter().enumerate() {
                if held[i] != keys[i] {
                    self.play.key(key, keys[i]);
                }
            }
            held = keys;
            if there {
                return true;
            }
            let mouse = self.aim(way.extend(0.0));
            self.tick(mouse);
        }
        false
    }

    /// F held until the flyer is low enough to get out of, and out.
    fn set_down(&mut self) -> bool {
        self.play.key("SCAN_F", true);
        for _ in 0..40 {
            self.wait(0.5);
            if self.play.roll_back() {
                return self.play.mode() == Mode::OnFoot;
            }
        }
        false
    }

    /// A main teleport's hall way where `t` stands. Every one is `fr_m_mtp`, so a place read on
    /// Mission 04's is turned to this one's by two of its vertices.
    fn teleports_ways(&mut self, t: usize) -> (Vec<Vec3>, impl Fn([f32; 2]) -> Vec3 + Copy + use<>) {
        let points = |play: &mut Play, t: usize| -> Vec<Vec3> {
            let (_, points) = play.hall_way_points(t).expect("a hall way");
            points.into_iter().map(|p| p.expect("a vertex in the world")).collect()
        };
        let (mut other, m) = mission_04_play();
        let its = object_target(&other, &m, "mtp_m_n1.dat");
        let there = points(&mut other, its);
        let here = points(&mut self.play, t);
        let (a, b) = (there[3].truncate(), here[3].truncate());
        let turn = (here[12].truncate() - b).to_angle() - (there[12].truncate() - a).to_angle();
        let turned = move |p: [f32; 2]| (b + Vec2::from_angle(turn).rotate(Vec2::from(p) - a)).extend(0.0);
        for (i, (h, t)) in here.iter().zip(&there).enumerate() {
            let off = turned([t.x, t.y]).truncate().distance(h.truncate());
            assert!(off < 0.5, "vertex {i} is {off} m off Mission 04's");
        }
        (here, turned)
    }

    /// Up the stair of main teleport `t` to its pod, which no search finds (docs/34, "Mission 04"),
    /// and stand there until it is the player's.
    fn take_teleport(&mut self, t: usize) -> bool {
        let (ways, turned) = self.teleports_ways(t);
        // From in front of it, where Mission 04's hero comes down from its flyer too.
        let stair = [turned([1196.0, 1221.0]), ways[10], ways[11], ways[12]];
        self.go(stair[0], 3.0, 200);
        self.follow(&stair, 60, |p| p.mine(t));
        for _ in 0..10 * 60 {
            if self.mine(t) {
                break;
            }
            self.tick([0.0; 2]);
        }
        self.way_in = stair.to_vec();
        self.mine(t)
    }

    /// Under main teleport `t`'s arc, down to its chamber, and up that to its field: whether the
    /// mission is over.
    fn go_through(&mut self, t: usize) -> bool {
        let (ways, turned) = self.teleports_ways(t);
        // From either end of the arc to the place under it, the nearer one first.
        let mut ends = [[4, 5, 6], [9, 8, 7]].map(|e| e.map(|i| ways[i]));
        self.go_out();
        ends.sort_by(|a, b| self.off(a[0]).total_cmp(&self.off(b[0])));
        let floor = ways[3].z;
        let down = ends.iter().any(|end| {
            let before = end[0] + (end[0] - end[1]).normalize() * 12.0;
            self.go(before, 3.0, 60);
            self.follow(end, 20, |p| p.here().z < floor + 2.0)
        });
        if !down {
            self.say("the arc holds the hero up");
            return false;
        }
        self.wait(1.5);
        self.say("in the chamber");
        let chamber = TELEPORT_CHAMBER_ROUTE.map(turned);
        self.follow(&chamber, 30, |p| p.outcome().is_some())
    }

    /// Building `b` taken at its pod, if it is not the player's already.
    fn take(&mut self, b: usize) -> bool {
        self.stand_on_pod(b, |p| p.mine(b))
    }
}

/// The player's order to unit `t` from a command view.
fn order(code: i32, parameter: i32, id: i32) -> Order {
    Order { code, parameter, target: Target::LogicId(id) }
}

/// *Interception*: its two transports destroyed on their road, and the third of the caravan, which
/// stands neutral by the enemy's generator, taken. The hero boards the tank beside it at the start
/// and shoots the transports from that, past their four escorts; each is gone once its wreck is
/// deleted, when function 52 answers `ERROR` for it.
#[test]
#[ignore = "needs the game install"]
fn c03_m03_is_won_by_the_tanks_fire_on_two_transports_and_the_heros_hand_on_the_third() {
    let mut p = Player::new("MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.03");
    let tank = p.by_id(3);
    assert!(p.enter(tank) && p.play.mode() == Mode::Driving(tank), "aboard the tank");
    // A place of the caravan's road, of the five `c3m3e` sends it to, where it comes nearest.
    let road = Vec3::new(1780.0, 1020.0, 0.0);
    p.go(road, 30.0, 200);
    // The tank waits on that place for a transport to come within 300 m of it or of the tank, goes
    // after the nearer such until it is destroyed, and then after the other wherever it is; rather than
    // driving out over the hills to meet the caravan, or taking the two in a fixed order. Sent
    // out at once, from 1,200 m off up the road, which way the tank was given and how far the
    // caravan had come turned on the walker's random draws, the harness's own searches among them
    // (`Behavior.dll:0x10042c10`): on one stream its driving left the way into a hole and onto
    // areal 953, which no link leaves and where every search refuses it, and it caught the
    // transports only at their road's end, the caravan through; on another it met them halfway.
    // Taken 6 first, transport 7 was already past the place on two streams in five and was
    // caught inside the route that counts it through.
    //
    // It follows the transport and closes to 25 m of it ([`Player::chase`]). Its hull takes six rounds: from
    // 16 m they were put into it in under 4 s, from 53 m, where most go by or into its other parts, in
    // 60. Sent to within 60 m of where the transport had been as it set out, the tank passed transport 7
    // at 24 m, was 90 s behind it, and lost 2 of 7 walk seeds with the second in route 0; so played it
    // wins all 7, the second destroyed by 298 s. A transport its hits
    // have crippled, its live top speed cut from 10.5 to 5.3 m/s, may come to rest short of a place on
    // its road; its walk from rest is one leg timed 2d ÷ (0 + v) (docs/24, "A leg's points and their
    // times"), whose written speed never reaches its moving states, and it creeps on at 0.25 m/s.
    let transports = [6, 7].map(|id| p.by_id(id));
    let near = |p: &Player, t: usize| {
        p.alive(t) && (p.at(t).truncate().distance(road.truncate()) < 300.0 || p.off(p.at(t)) < 300.0)
    };
    let mut first = None;
    for second in 0..600 {
        let off = |p: &Player, t: usize| p.off(p.at(t));
        first = transports
            .into_iter()
            .filter(|&t| near(&p, t))
            .min_by(|&a, &b| off(&p, a).total_cmp(&off(&p, b)));
        if first.is_some() {
            break;
        }
        if second == 0 {
            p.go(road, 30.0, 60);
        }
        p.wait(1.0);
    }
    let first = first.expect("a transport comes by");
    let then = transports.into_iter().find(|&t| t != first).unwrap();
    for transport in [first, then] {
        assert!(
            (0..60).any(|_| p.chase(transport, 25.0, 4)),
            "transport {}, at {}",
            p.play.units[transport].logical_id,
            p.at(transport)
        );
        p.say("a transport destroyed");
    }
    // The hunt reports a kill once its round ends, which may be after the wreck went.
    if p.owner(6) != u32::MAX || p.owner(7) != u32::MAX {
        assert_eq!(p.objectives(), [0, 0, 0], "not while a wreck still answers its id");
    }
    p.wait(20.0);
    assert_eq!((p.owner(6), p.owner(7)), (u32::MAX, u32::MAX), "both deleted");
    assert_eq!(p.objectives(), [1, 0, 0], "1. Intercept and destroy all Transports");
    assert!(p.play.roll_back() && p.play.mode() == Mode::OnFoot, "out of the tank");
    let third = p.by_id(13);
    assert!(p.enter(third), "the neutral transport is taken");
    p.wait(3.0);
    p.say("the third taken");
    assert_eq!((p.objectives(), p.outcome()), (vec![1, 1, 0], Some(true)));
}

/// And lost as its script has it: with nobody in its way the caravan drives its five legs into
/// route 0, and 25 s after the first transport is there the mission has failed, message 2 said.
#[test]
#[ignore = "needs the game install"]
fn c03_m03_is_lost_once_the_caravan_is_through() {
    let mut p = Player::new("MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.03");
    let said = |p: &Player| p.play.progression.as_ref().unwrap().progress.played[&2];
    let arrived = (0..900).find(|_| {
        p.wait(1.0);
        said(&p)
    });
    p.say("the caravan is through");
    assert!(arrived.is_some() && p.outcome().is_none(), "a transport in route 0");
    let failed = (0..40).find(|_| {
        p.wait(1.0);
        p.outcome().is_some()
    });
    assert_eq!(p.outcome(), Some(false));
    // Its clock steps 7 s at a takt.
    assert!((18..=33).contains(&failed.unwrap()), "{failed:?} s after");
}

/// *Foggy Island*: the generator taken on foot, then the Teleport on the next island, which no
/// ground joins to the first. A neutral flyer stands on the shore between them: the hero takes it,
/// flies over, climbs to the Teleport's pod and goes through. The three small warbots at the
/// generator go first, as the enemy sends one of them to take it back.
#[test]
#[ignore = "needs the game install"]
fn c03_m04_is_won_by_the_generator_the_neutral_flyer_over_the_water_and_the_teleport() {
    let mut p = Player::new("MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.04");
    // From 30 m. From 54 m the hero's fire takes the second of them seven rounds where it took
    // one, and since the broken areals' pieces are measured from their traced corners (docs/24,
    // "Which points a sub-areal keeps") the walk leaves the hero 12 m further round, from where
    // twelve rounds of it never bring warbot 19 down.
    for id in [18, 19, 20] {
        let warbot = p.by_id(id);
        assert!(p.hunt(warbot, 30.0, 12), "warbot {id} of the generator's guard");
    }
    p.say("the guard destroyed");
    let generator = p.by_id(building(3));
    assert!(p.take(generator), "the generator");
    p.wait(3.0);
    assert_eq!(p.objectives(), [1, 0], "1. Capture the enemy Power Generator");

    // Along the shore, which the areal map has no way to and a player walks.
    let shore = [[1640.0, 1990.0], [1700.0, 1955.0], [1780.0, 1950.0], [1835.0, 1950.0]];
    let shore = shore.map(|[x, y]| Vec3::new(x, y, 0.0));
    assert!(p.go(shore[0], 4.0, 60), "to the shore");
    p.follow(&shore[1..], 60, |_| false);
    let flyer = p.by_id(17);
    assert!(p.enter(flyer) && p.play.mode() == Mode::Driving(flyer), "aboard the neutral flyer");
    assert!(p.fly(Vec3::new(1690.0, 1715.0, 0.0), 10.0, 25.0, 120), "over the water");
    assert!(p.set_down(), "and out of it");
    p.say("on the Teleport's island");

    let teleport = p.by_id(building(5));
    assert!(p.take_teleport(teleport), "the Teleport");
    assert!(p.go_through(teleport), "won at its field, the hero at {}", p.here());
    p.say("through");
    assert_eq!((p.objectives(), p.outcome()), (vec![1, 0], Some(true)), "by `Hero_Teleported` alone");
}

/// *Brute Force*: three monsters of three clans, each shut down until the hero walks into its
/// route. With all three awake `c4m1p`'s handler of the game's level sets them on one another, and
/// on the hero once the others are gone. They fight it out until one is left, and the hero finishes
/// that one from the neutral warbot near his landing.
///
/// Two may be left, and neither able to end the other: on easy on the play's own seed the Transformer
/// had lost all eight guns by the second minute and the flyer both its plasma guns, and what it had
/// left, rockets of 40 m/s, scores too low against anything that walks to be fired but now and then. They
/// circled one another for thirteen minutes unhurt. So the hero waits for one, or for a minute in
/// which none has lost anything, and sees to whatever is left, the weakest first.
///
/// The one left has been `41_mons`, a flyer, on every level and every walk seed tried. With its
/// Wizard sampling a state step ahead, as read (docs/24, "How the AI drives a machine"), it keeps
/// moving between its points as it circles the warbot, at heights of 42 to 173 m. Its one node
/// whose death kills it is its body, node 0, 83,000 whole; none is flagged vital, and its turret,
/// radar, deflector, rockets and four guns hang under the body, in the way of fire from below.
///
/// The warbot's fire is what runs out. Its two launchers hold 18 rockets each and its two cannons 60
/// shells, their clips' (docs/29), and its two lasers fire from capacitors that its battery fills,
/// which nothing on a bot fills but a dock and which its engines draw on first (docs/23, "Bots spend
/// power through the same code"). So the warbot drives only to come within 100 m of the monster, and
/// fires only while it is within 100 m and the sight is on it ([`Player::spare`]). Driven back to a set distance every round and
/// firing 8 s each time, it was spent at round 29 on hard on walk seed 777, the body at 16,569,
/// 21,000 of what hit gone into the parts under it; and the plan won hard on 5 of 7 walk seeds,
/// and only from 50 m, not 40 or 60. Spared, the body takes nearly every hit, the capacitors
/// still hold charge as it falls, and all three levels are won on the play's own walk seed and on
/// seeds 1, 2, 3, 777, 12345 and 3735928559 (`PARKAN_WALK_SEED`), 21 of 21. That was with 200 shells
/// a cannon; with its clips' 60 it won 19, for two reasons: its rockets passed where the flyer had
/// been, and once its clips were empty it held its lasers for as long as the flyer kept 100 m off.
/// With the sight led and the lasers let go it won 20. The one it lost was hard on seed 3, the
/// battery flat with 6,929 of the body's 83,000 left; a player would get out and end it on foot.
/// Since a turret's nodes play the body's frames and a clan's first power is its whole briefing's,
/// it won 19: hard on seed 3 with them, and not on 1 or 12345; and 20 once a driven machine's planner
/// tested what its Wizard asks for, the play's own seed lost on hard. That one put 195
/// of the 719 rounds that struck anything into `s_stone_11`, between the two of them, until its
/// battery no longer filled a laser. It drives round what it does no harm through, as a player would,
/// and won all 21 (2026-12-24). It lost hard on 3735928559 once a machine's lean steered it, and since a gun
/// with no magazine waits for nothing it wins 20 again, hard on seed 3 lost (2026-12-28).
/// Since the fire control picks on its timer it wins 19 with the hero stepping in as above, hard on 3735928559 and medium on
/// 12345 lost, the flyer's body at 20,577 and 2,366 behind a hill the warbot found no way round.
fn brute_force(level: usize) {
    let mut p = Player::at_level("MISSIONS/CAMPAIGN/CAMPAIGN.04/Mission.01", level);
    let monsters = [9, 7, 5].map(|id| p.by_id(id));
    let idle = |p: &Player, t: usize| matches!(p.task(t), Task::Shutdown);
    for (route, &monster) in monsters.iter().enumerate() {
        assert!(idle(&p, monster), "{} waits", p.play.units[monster].name);
        assert!(p.go_into(route), "into route {route}, at {}", p.here());
        p.wait(6.0);
        assert!(!idle(&p, monster), "{} wakes", p.play.units[monster].name);
    }
    // Those still standing, the weakest first.
    let left = |p: &Player| {
        let life = |t: usize| p.play.battle.combat.targets[t].life_totals().0;
        let mut up: Vec<_> = monsters.into_iter().filter(|&t| p.alive(t)).map(|t| (t, life(t))).collect();
        up.sort_by(|a, b| a.1.total_cmp(&b.1));
        up
    };
    // Until one is left, or a minute goes by in which none of them has lost anything.
    let (mut before, mut quiet) = (left(&p), 0);
    let fought = (0..60).any(|_| {
        p.wait(10.0);
        let now = left(&p);
        let hurt = now.iter().any(|(t, l)| before.iter().any(|(b, was)| b == t && l < was));
        quiet = if hurt || now.len() < before.len() { 0 } else { quiet + 1 };
        before = now;
        before.len() == 1 || quiet == 6
    });
    assert!(fought && before.len() < 3, "still standing at level {level}: {before:?}");
    p.say("the others destroyed by one another, or as good as disarmed");
    assert_eq!(p.outcome(), None);
    let warbot = p.by_id(11);
    assert!(p.enter(warbot) && p.play.mode() == Mode::Driving(warbot), "aboard the neutral warbot");
    for (last, _) in before {
        let held = p.spare(last, 100.0, 1500.0);
        let body = p.play.battle.combat.targets[last].lives().next().map(|l| l.nodes[0].life);
        assert!(held, "one that was left, at {}, its body at {body:?}", p.at(last));
    }
    p.wait(15.0);
    p.say("the last destroyed");
    assert_eq!((p.objectives(), p.outcome()), (vec![1], Some(true)));
}

#[test]
#[ignore = "needs the game install"]
fn c04_m01_is_won_as_its_monsters_fight_and_the_neutral_warbot_ends_the_last_on_easy() {
    brute_force(0);
}

#[test]
#[ignore = "needs the game install"]
fn c04_m01_is_won_as_its_monsters_fight_and_the_neutral_warbot_ends_the_last_on_medium() {
    brute_force(1);
}

#[test]
#[ignore = "needs the game install"]
fn c04_m01_is_won_as_its_monsters_fight_and_the_neutral_warbot_ends_the_last_on_hard() {
    brute_force(2);
}

/// *The Dead City*: the small flyer sent from the bunker's command view takes the research centre
/// on its plateau, which no ground reaches; the hero walks to the ruins, whose route has the
/// Teleport put down, and to the enemy's generator. What could take that back is hunted down about
/// it first, as the arc sends nobody down while a generator is another clan's. The flyer is made
/// whole every tick with the hero: the centre's two guards shoot it down on its way.
///
/// It may not stay his. Those two are `Enm1`'s, told to guard their ally's centre, and a small unit guards
/// another clan's building by taking it (docs/31, "What each package does"): once as the mission
/// opens, and again whenever it is lost. The player's script opens the objective again as the
/// centre goes (`c4m2p`'s `Mission`), and asks nothing of it for the win, which is the Teleport's alone.
///
/// The hunt is wide. Each time a generator changes hands clan 2 sends one of the SFW Warriors that
/// patrol about its other buildings, 150 to 450 m off, after it on a capture search. Once the drawn
/// stride came in (docs/24, "Collision between objects") the run went so that one retook generator
/// 14 during the hero's 76 s walk to the arc on all five tries, and the arc sends nobody down while a
/// generator is another clan's. So besides clearing the ground about the generator the hero hunts
/// down, wherever they are, those sent after either generator, takes back what they took first,
/// and sets off only once nobody has been sent for half a minute.
///
/// The view is left as soon as the flyer has its order, and the bunker with it: `c4m2e1`'s monster
/// comes for the bunker from 60 s on, and once its bombs bring the bunker down the view is lost
/// with it, and whoever stands on it then, the hero made whole or not
/// ([`c04_m02s_monster_brings_the_bunker_down_and_its_command_view_with_it`]).
///
/// Won on the play's own walk seed and on 1, 2, 3, 777, 12345 and 3735928559 (`PARKAN_WALK_SEED`,
/// 2026-12-31).
#[test]
#[ignore = "needs the game install"]
fn c04_m02_is_won_by_the_flyers_capture_the_ruins_the_generator_and_the_teleport_they_raise() {
    let mut p = Player::new(gamedir::C04_MISSION_02);
    let [bunker, centre, generator] = [1, 6, 14].map(|n| p.by_id(building(n)));
    // The arc's power asks for every generator on the map: the player's own, and the enemy's.
    let generators: Vec<usize> = (0..p.play.units.len())
        .filter(|&g| p.play.units[g].type_word == parkan_world::play::BUILDING_GENERATOR)
        .collect();
    assert!(generators.len() == 2 && generators.contains(&generator), "{generators:?}");
    assert!(p.stand_on_pod(bunker, |p| p.play.mode() == Mode::Command(bunker)), "the bunker's view");
    let flyer = p.by_id(10);
    p.kept.push(flyer);
    p.play.select_unit_alone(flyer);
    p.play.dispatch(order(orders::CAPTURE, 0, building(6)));
    // Out of the view and off the bunker as soon as the flyer has its order: the monster's bombs
    // bring the bunker down from some 140 s in, whoever stands on it then killed with the node it
    // stands on (docs/26, "What hangs on a node"), and the ramps of its broken body and its closed
    // hall way keep in whoever is still inside.
    assert!(p.play.roll_back() && p.play.mode() == Mode::OnFoot, "out of the bunker's view");
    p.go_out();
    let off = p.play.hero.walker.ground.and_then(|g| g.solid).is_none_or(|(b, _)| b != bunker);
    assert!(off, "off the bunker, at {}", p.here());
    let taken = (0..300).any(|_| {
        p.wait(1.0);
        p.mine(centre)
    });
    assert!(taken, "the research centre, the flyer at {}", p.at(flyer));
    // The script marks it on its own takt, which may come some seconds after the take.
    for _ in 0..15 {
        if p.objectives()[0] == 1 {
            break;
        }
        p.wait(1.0);
    }
    p.say("the research centre taken");
    assert_eq!(p.objectives(), [1, 0, 0, 0, 0], "1. Capture the enemy's Research Center");

    assert!(p.go_into(0), "to the ruins, at {}", p.here());
    p.wait(6.0);
    // The centre may be `Enm1`'s by now, and its objective open again: see above.
    assert_eq!(p.objectives()[1..], [0, 1, 0, 0], "3. Explore the ruins of the dead city");
    let teleport = p.play.units.iter().position(|u| u.name == "teleport.dat").expect("the ruins raise it");
    assert!(p.mine(teleport) && p.alive(teleport), "the player's, and standing");

    // Under its arc before the generator is his, nothing happens.
    assert!(!p.go_through(teleport) && p.outcome().is_none(), "the arc has no power yet");
    assert!(p.take(generator), "the generator");
    p.say("the generator taken");
    // What is small enough to take it back is hunted down about it, and whoever is sent after
    // either generator wherever it is, and the hero goes for the arc once nobody has been sent for
    // half a minute; whoever comes meanwhile has him begin again.
    let won = (0..5).any(|_| {
        p.clear(p.at(generator), 250.0);
        p.say("nobody by it to take it back");
        assert!(p.take(generator), "the generator again");
        // Each time a generator changes hands the enemy sends one more after it: hunted down, and
        // the generator taken again if it got there first, until none comes.
        for _ in 0..4 {
            p.hunt_capturers(&generators, 30.0);
            if generators.iter().all(|&g| p.mine(g)) {
                break;
            }
            for &g in &generators {
                if !p.mine(g) {
                    assert!(p.take(g), "generator {g} once more");
                }
            }
        }
        p.say("nobody on the way to either generator");
        assert!(p.take(generator), "the generator, still his");
        p.go_through(teleport)
    });
    assert!(won, "at its field, the hero at {}", p.here());
    p.say("through");
    assert_eq!((&p.objectives()[1..], p.outcome()), (&[1, 1, 0, 0][..], Some(true)));
}

/// What the long run above asks of the arc alone: *The Dead City*'s teleport, raised by the
/// ruins, puts the hero down on its landing as he walks under its arc once every generator on the
/// map is his (docs/27, "Teleport in"), here generator 2, his from the start, and generator 14,
/// handed over rather than taken, and the hero stood before an end of the arc rather than walked
/// there. The long run's hero is held up at the arc only while clan 2's small flyers have taken 14
/// back on his way there.
#[test]
#[ignore = "needs the game install"]
fn c04_m02s_raised_arc_puts_the_hero_down_once_every_generator_is_his() {
    use parkan_world::play::BUILDING_GENERATOR;
    let mut p = Player::new(gamedir::C04_MISSION_02);
    assert!(p.go_into(0), "to the ruins, at {}", p.here());
    p.wait(6.0);
    let teleport = p.play.units.iter().position(|u| u.name == "teleport.dat").expect("the ruins raise it");
    let player = p.play.player_clan;
    let generators: Vec<usize> =
        (0..p.play.units.len()).filter(|&g| p.play.units[g].type_word == BUILDING_GENERATOR).collect();
    assert_eq!(generators, [2, 14]);
    for &g in &generators {
        p.play.units[g].clan = Some(player);
    }
    let (ways, _) = p.teleports_ways(teleport);
    let floor = ways[3].z;
    // Stood on the ground 12 m before an end of the arc: the walk there is the long run's.
    let end = [4, 5, 6].map(|i| ways[i]);
    let before = end[0] + (end[0] - end[1]).normalize() * 12.0;
    assert!(p.play.stand_below(before.x, before.y, before.z + 20.0, 0.0), "ground before the arc");
    p.wait(0.5);
    assert!(p.follow(&end, 20, |p| p.here().z < floor + 2.0), "held up at {}", p.here());
    assert!(p.here().distance(ways[3]) < 0.05, "on the landing, vertex 3: {}", p.here());
}

/// *The Dead City*'s monster raid, and what it does to a bunker's command view. `c4m2e1`'s
/// `Problems0` sends the monster, logical id 15, once its 60 s timer is up, by (1467, 1309) and
/// (1528, 855) and onto `CLASS_BUILDING|1`, the player's bunker; `C04M02_I01` warns of it. Its
/// `bp_b_02` bombs, 120,000 across 45 m, take the bunker's 60,000 at a blow, the bunker becomes
/// nobody's, and the frame's end rolls its command view back, as it does a bunker's view once the
/// building is destroyed (`iron3d.dll:0x1005ece0`-`0x1005ed37`, docs/39, "What the frame rolls
/// back"). The hero on the pod goes with it, made whole or not: the pod stands on the pod room's
/// interior, which copies the hull's stage, and a node whose stage changes kills every unit hung at
/// it (docs/26, "What hangs on a node"), so the mission fails. The recording's (Part 9 of the let's
/// play) falls about 156 s in. It fell at 137 to 143 until the planner tested the velocity the
/// Wizard asks for, which holds the monster to 4 and 5 m/s for some seconds at a leg's start; its
/// flight takes longer since, and the bunker falls at 143 to 153 over 16 frame rates (docs/24, "A driven
/// machine's step"), and at 151 to 163 over six walk seeds (2026-12-31). On the seventh, 3735928559, it does
/// not come in time to be seen here: the monster is thrown off the Large Factory it climbs over, its two
/// legs end there, and it makes straight for the bunker (docs/24, "A runner between two sliding leaves").
#[test]
#[ignore = "needs the game install"]
fn c04_m02s_monster_brings_the_bunker_down_and_its_command_view_with_it() {
    let mut p = Player::new(gamedir::C04_MISSION_02);
    let bunker = p.by_id(building(1));
    assert!(p.stand_on_pod(bunker, |p| p.play.mode() == Mode::Command(bunker)), "the bunker's view");
    let monster = p.by_id(15);
    assert_eq!(p.play.units[monster].name, "42_mons");
    let sent = (0..180).any(|_| {
        p.wait(1.0);
        matches!(p.task(monster), Task::Attack { target: Some(id), ordered: true, .. } if id == building(1))
    });
    assert!(sent, "{:?} at {}", p.task(monster), p.at(monster));
    p.say("the monster sent onto the bunker");
    assert_eq!(p.play.mode(), Mode::Command(bunker), "the view stands while the bunker does");
    let lost = (0..60).any(|_| {
        p.wait(0.5);
        p.play.mode() != Mode::Command(bunker)
    });
    p.say("the view lost");
    assert!(lost, "the bunker standing, the monster at {}", p.at(monster));
    assert_eq!(p.owner(building(1)), 65534, "the bunker is nobody's");
    assert_eq!(p.play.mode(), Mode::OnFoot);
    assert!(p.play.hero_dead() && p.outcome() == Some(false), "the hero on its pod lost with it");
    let seconds = p.play.hero.time_ms / 1000.0;
    assert!((130.0..165.0).contains(&seconds), "{seconds} s against the recording's 156");
}

/// *The Last Gate*, up to the generator's last capturer: the hero comes down from its hill, takes
/// the generator and stays on the pod, where he is in the way of whoever comes to take it back. The
/// enemy sends its three small flyers for it one after the other, each as the last is lost. On the
/// play's own seed and `PARKAN_WALK_SEED` 1, 2, 3, 777, 12345 and 3735928559 the mission is won from
/// here, and lost as its script has it, on all seven (2026-12-28, since the monster no longer goes down
/// with the stage it breaks). Before, 12345 was not won: the monster had the generator down as he
/// came to the ruin, which is a race he can lose.
fn the_last_gate() -> Player {
    let mut p = Player::new("MISSIONS/CAMPAIGN/CAMPAIGN.05/Mission.01");
    let generator = p.by_id(building(5));
    assert!(p.take(generator), "the generator, the hero at {}", p.here());
    p.wait(3.0);
    assert_eq!(p.objectives(), [1, 0], "1. Capture the enemy Power Generator");
    assert!(p.hold(generator), "and held");
    assert!(![10, 18, 19].iter().any(|&id| p.alive(p.by_id(id))), "its three small flyers shot down");
    p.say("no capturer left");
    p
}

/// The large ruin's hall way as the hero walks it: in from the south, round the ring on the
/// ground's level, down the western ramp to the undamaged floor, and to the field at its end.
const RUIN_WAY: [usize; 23] =
    [63, 62, 61, 60, 55, 43, 58, 44, 45, 46, 47, 57, 35, 36, 37, 38, 24, 25, 26, 30, 31, 21, 22];

/// *The Last Gate* won: with the generator held, the field in the ruin's undamaged floor, its
/// teleport-out place, ends the mission, both objectives done.
#[test]
#[ignore = "needs the game install"]
fn c05_m01_is_won_by_holding_the_generator_and_walking_down_into_the_ruin_to_its_field() {
    let mut p = the_last_gate();
    let ruin = p.by_id(building(1));
    let (_, points) = p.play.hall_way_points(ruin).expect("its hall way");
    let way = RUIN_WAY.map(|v| points[v].expect("a vertex in the world"));
    p.go(way[0], 3.0, 200);
    p.say("by the ruin");
    assert!(p.mine(p.by_id(building(5))), "`c5m1p`'s `Hero_Teleported` asks for the generator");
    assert!(p.follow(&way, 120, |p| p.outcome().is_some()), "to the field, at {}", p.here());
    p.say("at the field");
    assert_eq!((p.objectives(), p.outcome()), (vec![1, 1], Some(true)));
}

/// And lost as its script has it. With no capturer left the enemy draws off, its monster comes to
/// stand over the middle of the map, and `mission.cfg` makes the player three transformers; 150 s on
/// the monster is ordered onto the generator, and with that destroyed the mission fails.
///
/// A player who means to lose **keeps the transformers back, and calls them back.** Shut down as they
/// are made, they are sent off again some seconds on: `c5m1p`'s `PBM_BASE_DEFENCE_Start` puts every
/// battle unit he has on patrol, once, in place of what it was told. Left to it they shoot at the
/// monster all the while.
///
/// Until 2026-12-28 he had to save before the monster came as well, and load when it went down with the
/// generator standing: the engine hung a flyer on the building under it at any height, so its own bomb
/// was the monster's end in 3 plays of 7. It hangs there only inside the building's sphere (docs/26,
/// "What hangs on a node goes with its stage"), and its own bombs do not take it now
/// (`campaign::c05_m01s_monster_bombs_the_generator_down_from_over_it_and_is_whole`).
#[test]
#[ignore = "needs the game install"]
fn c05_m01_is_lost_with_its_generator_to_the_monster_the_enemy_sends_once_its_capturers_are_gone() {
    let mut p = the_last_gate();
    let units = p.play.units.len();
    let made = (0..40).any(|_| {
        p.wait(5.0);
        p.play.units.len() == units + 3
    });
    p.say("reinforced");
    assert!(made && (units..units + 3).all(|t| p.mine(t)), "three transformers");
    let (monster, generator) = (p.by_id(25), p.by_id(building(5)));
    let kept_back = |p: &mut Player, seconds: f32| {
        for t in units..units + 3 {
            if p.alive(t) && p.task(t) != Task::Shutdown {
                p.order(t, &Order { code: orders::SHUTDOWN, parameter: 0, target: Target::NotDefined });
            }
        }
        p.wait(seconds);
    };
    let sent = (0..30).any(|_| {
        kept_back(&mut p, 2.0);
        matches!(p.task(monster), Task::Attack { target: Some(id), .. } if id == building(5))
    });
    assert!(sent, "{:?}", p.task(monster));
    // Out of the generator, which does not fall on him.
    p.go_out();
    for _ in 0..300 {
        kept_back(&mut p, 1.0);
        if p.outcome().is_some() || !p.alive(monster) {
            break;
        }
    }
    let over = p.at(monster) - p.at(generator);
    assert!(p.outcome().is_some() || p.alive(monster), "the monster lost first, {over} from the generator");
    p.say("the generator destroyed");
    assert_eq!(p.owner(building(5)), 65534, "{:x}", p.owner(building(5)));
    assert_eq!(p.outcome(), Some(false));
}

/// *The Epilogue* is its briefing alone and is won as that ends (`iron3d.dll:0x1005ea08`, docs/34,
/// "After the outcome"), as *The Prologue* is: it plays to its end, its lines said, and the
/// mission has nothing in it that could hold the win back.
#[test]
#[ignore = "needs the game install"]
fn c05_m02_is_its_briefing_alone_which_plays_to_its_end() {
    use parkan_world::briefing::{self, Briefing};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    for (mission, voices) in
        [("MISSIONS/CAMPAIGN/CAMPAIGN.05/Mission.02", 5), ("MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.01", 7)]
    {
        let dir = gamedir::resolve(&game, mission).unwrap();
        assert!(briefing::alone(&dir), "{mission}");
        let mut b = Briefing::open(&game, &dir).unwrap().expect("a briefing");
        let (mut said, mut ticks) = (0, 0);
        while !b.finished() && ticks < 600 * 60 {
            ticks += 1;
            said += b.frame(f64::from(ticks) / 60.0).len();
            assert!(b.eye().position.is_finite() && b.eye().forward.is_finite(), "{mission} at {ticks}");
        }
        eprintln!("{mission}: {said} voices over {:.1} s", f64::from(ticks) / 60.0);
        assert!(b.finished(), "{mission} plays on past ten minutes");
        assert_eq!(said, voices, "{mission}: {said} voices");
    }
}

/// The control: C01 M04, *Unstable Equilibrium*, won by the same hand, as a person has won it here
/// -- both generators, the Teleport at its pod, and through.
#[test]
#[ignore = "needs the game install"]
fn the_control_c01_m04_is_won_by_the_same_hand() {
    let mut p = Player::new(gamedir::C01_MISSION_04);
    let teleport = p.play.units.iter().position(|u| u.name == "mtp_m_n1").expect("its Teleport");
    let generators: Vec<usize> =
        (0..p.play.units.len()).filter(|&t| p.play.units[t].type_word == 0x8000_0002).collect();
    for &t in &generators {
        if !p.mine(t) {
            assert!(p.take(t), "the generator at {}", p.at(t));
            p.say("a generator");
        }
    }
    assert!(p.take_teleport(teleport), "the Teleport, the hero at {}", p.here());
    // While he is at the Teleport an enemy may take a generator back, as on the play's own seed, and with
    // one gone the arc holds him up. He takes it again, and goes back under the arc: 7 walk seeds of 7.
    let through = (0..4).any(|_| {
        for &t in &generators {
            if !p.mine(t) && p.take(t) {
                p.say("a generator taken again");
            }
        }
        p.go_through(teleport)
    });
    assert!(through, "at its field, at {}", p.here());
    assert_eq!(p.outcome(), Some(true));
}
