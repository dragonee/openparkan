//! Transport minerals (order 6, `M_Task_Transport`): a transport's round between its clan's
//! nearest mine with a free loading place and its nearest storage, loading and unloading at
//! 100 a second. The task walks where the round sends it; the play picks the places and moves
//! the ore. See `docs/32-builder/`, "Transporting ore", and `docs/23-economy/`, "A
//! transport's round".

use std::collections::HashMap;

use glam::Vec3;
use parkan_formats::hallway::{self, PLACE_LOADING, PLACE_UNLOADING};
use parkan_sim::behaviour::Task;
use parkan_sim::economy::{TRANSPORT_MAX_ORE, TRANSPORT_ORE_PER_SECOND};
use serde::{Deserialize, Serialize};

use crate::capture::PLACE_EXIT;
use crate::economy::{MINE, STORAGE};
use crate::play::Play;
use crate::robot::ByTarget;

/// A storage with less than this free as the tick begins turns its transport aside, and one
/// waiting sets off again once it has more than this (`0x100322fd`, `0x10032681`).
pub const STORAGE_FULL: f32 = 0.1;
pub const STORAGE_ROOM: f32 = 0.5;
/// A transport turned aside tries this many points (`0x10032408`), each its mine's first exit
/// plus up to this either way on x and on y (`0x10032388`-`0x100323f6`, the 30 at `0x10059768`).
pub const ASIDE_TRIES: usize = 100;
pub const ASIDE_REACH: f32 = 30.0;

/// Where a transport's round stands (the task's states, `0x10032000`–`0x10032681`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Leg {
    /// 0: the route (`0x10032870`), standing while the building it would go to is building
    /// itself, its property `0x20c` reading 1 (`0x10032917`, `0x10032944`): its walker is
    /// cleared (`0x1003c540`) and the route is run again the next tick, with the mine and the
    /// storage it holds.
    Planning,
    /// 1: to the mine's loading place.
    ToMine,
    /// 2: loading.
    Loading,
    /// 3: to the storage's unloading place.
    ToStorage,
    /// 4: unloading.
    Unloading,
    /// 5: turned away by a full storage, waiting by its mine for room.
    Waiting,
}

/// One transport's round: its leg, its mine and its storage, and when its task's takt last ran
/// (the task's `+0x50`, `0x1003202a`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Round {
    pub leg: Leg,
    pub mine: usize,
    pub storage: usize,
    pub takt_ms: f64,
}

/// The mine and the storage of a round that has found none.
const NOWHERE: usize = usize::MAX;

/// `round` back in state 0, its mine and storage kept.
fn r_planning(round: Round) -> Round {
    Round { leg: Leg::Planning, ..round }
}

impl Play {
    /// A building's place with any bit of `flag` in its hall way, in the world.
    pub fn place_of(&mut self, t: usize, flag: u32) -> Option<Vec3> {
        let path = self.units.get(t)?.path.clone();
        let parts = self.assembly.parts(parkan_formats::mission::KIND_BUILDING, &path);
        let root = parts.iter().find(|p| p.host == -1)?.clone();
        let blob =
            self.assembly.archive(&root.reference.library)?.read_name(&root.reference.member).ok()?.to_vec();
        let vertex = *hallway::parse(&blob, &root.reference.member).ok()?.first(flag)?;
        let part = self.battle.combat.targets.get(t)?.parts.first()?;
        crate::factory::vertex_world(&vertex, part)
    }

    /// The live buildings of `clan` of exactly `type_word`, nearest `at` first, across the
    /// ground. The mine pick and the storage pick (`0x10032a00`, `0x10032c50`) pass over a
    /// building whose loading or unloading vertex hangs on a hidden node (`0x10032ad8`,
    /// `0x10032d28`), which a building going up is until its code-0 state shows it, 40 s in;
    /// neither reads its property `0x20c`, which the route asks of what they picked
    /// ([`Play::go_round`]).
    fn nearest_buildings(&self, clan: Option<i64>, type_word: u32, at: Vec3) -> Vec<usize> {
        let mut found: Vec<usize> = (0..self.units.len())
            .filter(|&t| self.units[t].clan == clan && self.units[t].type_word == type_word)
            .filter(|&t| self.battle.combat.targets.get(t).is_some_and(|x| x.alive) && self.shown(t))
            .collect();
        let d = |t: &usize| self.battle.combat.targets[*t].position.truncate().distance(at.truncate());
        found.sort_by(|a, b| d(a).total_cmp(&d(b)));
        found
    }

    /// The go command (`0x100327b0`, the route `0x10032870`): the nearest mine of the
    /// transport's clan whose loading place no other transport holds, and the nearest storage;
    /// with ore aboard, to the storage, else to the mine. `None` with either missing, which the
    /// route answers 0 to (`0x100328cd`-`0x100328d8`).
    fn plan_round(&self, t: usize, rounds: &HashMap<usize, Round>) -> Option<Round> {
        let clan = self.units.get(t)?.clan;
        let at = self.battle.combat.targets.get(t)?.position;
        let mine = self.nearest_buildings(clan, MINE, at).into_iter().find(|&m| {
            !rounds.iter().any(|(&other, r)| other != t && r.mine == m && r.leg == Leg::Loading)
        })?;
        let storage = *self.nearest_buildings(clan, STORAGE, at).first()?;
        let leg = if self.economy.held(t) > 0.0 { Leg::ToStorage } else { Leg::ToMine };
        Some(Round { leg, mine, storage, takt_ms: 0.0 })
    }

    /// Every transport whose task's takt runs this tick on its round.
    ///
    /// The task's takt is its unit's full takt, which runs on the unit's timer alone, every 448
    /// to 896 ms (`Behavior.dll:0x10005148`, the stack's takt at `0x10005228` and `0x1000526d`),
    /// and it moves 100 a second of the time since its last (`0x1003200e`-`0x1003202d`, the
    /// task's `+0x50`). So a transport whose walker is done is put to its loading or unloading at
    /// the next full takt (`0x1003252c`), and the ore starts to move at the one after.
    pub fn tick_transports(&mut self) {
        let mut rounds = std::mem::take(&mut self.economy.rounds);
        let transports: Vec<(usize, Option<f64>)> = self
            .robots
            .iter()
            .filter(|(t, r)| {
                self.battle.combat.targets.get(*t).is_some_and(|x| x.alive)
                    && matches!(r.behaviour.task(), Task::Transport { .. })
            })
            .map(|(t, r)| (*t, r.task_takt_ms))
            .collect();
        rounds.retain(|t, _| transports.iter().any(|(rt, _)| rt == t));
        for (t, takt_ms) in transports {
            let Some(now) = takt_ms.filter(|&now| rounds.get(&t).is_none_or(|r| r.takt_ms != now)) else {
                continue;
            };
            // With no turret it works at nothing: the takt puts it in state 0 and leaves its walk
            // alone, and the route it runs from there answers that it cannot until the turret has a
            // fifth of its life again (`0x1003204f`, `0x10032601`, `0x10032892`).
            if self.battle.combat.targets[t].without_turret() {
                if let Some(r) = rounds.get(&t).copied() {
                    rounds.insert(t, Round { takt_ms: now, ..r_planning(r) });
                }
                continue;
            }
            let dt = rounds.get(&t).map_or(0.0, |r| ((now - r.takt_ms) / 1000.0) as f32);
            // A destroyed one has no clan (its owner word 0xfffe, `0x10014b70`).
            let alive = |b: usize| {
                self.battle.combat.targets.get(b).is_some_and(|x| x.alive) && self.units[b].clan.is_some()
            };
            let round = match rounds.get(&t).copied() {
                // One walking to a mine or a storage that has become another clan's ends its task
                // ("Task Ended", `0x100324ad`, `0x100325b7`).
                Some(r)
                    if matches!(r.leg, Leg::ToMine | Leg::ToStorage)
                        && alive(Self::bound_for(r))
                        && self.units[Self::bound_for(r)].clan != self.units[t].clan =>
                {
                    self.end_transport(t);
                    rounds.remove(&t);
                    continue;
                }
                Some(r) if alive(r.mine) && alive(r.storage) => r,
                // So does one waiting for room with either gone (`0x100326a0`, `0x100326d9`).
                Some(r) if r.leg == Leg::Waiting => {
                    self.end_transport(t);
                    rounds.remove(&t);
                    continue;
                }
                // Any other plans again, and with no mine or no storage to be had it keeps its order
                // and asks again at each takt (`0x10031fdd`-`0x10031ff8`, `0x10032434`-`0x10032441`).
                _ => match self.plan_round(t, &rounds) {
                    Some(r) => self.go_round(t, r),
                    None => {
                        let none =
                            Round { leg: Leg::Planning, mine: NOWHERE, storage: NOWHERE, takt_ms: now };
                        rounds.insert(t, none);
                        continue;
                    }
                },
            };
            // State 0 runs the route again with the mine and the storage it holds; states 1 and 3
            // ask the building they walk to for `0x20c` each tick and, while it reads 1, clear the
            // walker and go back to state 0 (`0x100324d3`, `0x100325dd`).
            let round = match round.leg {
                Leg::Planning => {
                    let leg = if self.economy.held(t) > 0.0 { Leg::ToStorage } else { Leg::ToMine };
                    let r = Round { leg, ..round };
                    if self.building_itself(Self::bound_for(r)) { r_planning(r) } else { self.go_round(t, r) }
                }
                Leg::ToMine | Leg::ToStorage if self.building_itself(Self::bound_for(round)) => {
                    self.hold_transport(t);
                    r_planning(round)
                }
                _ => round,
            };
            if round.leg == Leg::Planning {
                rounds.insert(t, Round { takt_ms: now, ..round });
                continue;
            }
            let arrived = matches!(self.task_of(t), Some(Task::Transport { arrived: true, .. }));
            let most = match self.economy.most(t) {
                m if m > 0.0 => m,
                _ => TRANSPORT_MAX_ORE,
            };
            let held = self.economy.held(t);
            let next = match round.leg {
                Leg::ToMine if arrived => Leg::Loading,
                // At the unloading place it unloads (state 3 to 4, `0x1003264e`); the tick of
                // unloading asks whether there is room.
                Leg::ToStorage if arrived => Leg::Unloading,
                // Loading (`0x10032000`): 100 a second, no more than the mine holds or there is
                // room for; whichever runs out ends it.
                Leg::Loading => {
                    let mine_held = self.economy.held(round.mine).max(0.0);
                    let load = (TRANSPORT_ORE_PER_SECOND * dt).min(mine_held).min((most - held).max(0.0));
                    self.economy.take_ore(round.mine, load);
                    self.economy.add_ore(t, load);
                    if most - (held + load) <= 0.0 || mine_held - load <= 0.0 {
                        Leg::ToStorage
                    } else {
                        Leg::Loading
                    }
                }
                // Unloading (`0x100321a4`): 100 a second while the storage has room; empty or
                // full, back to the mine. A storage with less than 0.1 free as the tick began
                // turns it aside (`0x100322fd`).
                Leg::Unloading => {
                    let (s_held, s_most) =
                        self.economy.ore.get(&round.storage).copied().unwrap_or((0.0, 0.0));
                    let room = s_most - s_held;
                    let unload = (TRANSPORT_ORE_PER_SECOND * dt).min(held.max(0.0)).min(room.max(0.0));
                    self.economy.take_ore(t, unload);
                    self.economy.add_ore(round.storage, unload);
                    if room < STORAGE_FULL {
                        Leg::Waiting
                    } else if held - unload <= 0.0 || room - unload <= 0.0 {
                        Leg::ToMine
                    } else {
                        Leg::Unloading
                    }
                }
                Leg::Waiting => {
                    let (s_held, s_most) =
                        self.economy.ore.get(&round.storage).copied().unwrap_or((0.0, 0.0));
                    let clan = self.units[t].clan;
                    let theirs =
                        self.units[round.storage].clan != clan || self.units[round.mine].clan != clan;
                    if !theirs && s_most - s_held > STORAGE_ROOM { Leg::ToMine } else { Leg::Waiting }
                }
                leg => leg,
            };
            let mut round = Round { leg: next, ..round };
            if next != rounds.get(&t).map_or(next, |r| r.leg) {
                match next {
                    // The go command picks the mine and the storage afresh.
                    Leg::ToMine => {
                        round =
                            self.plan_round(t, &rounds).map_or(round, |r| Round { leg: Leg::ToMine, ..r });
                        round = self.go_round(t, round);
                    }
                    Leg::ToStorage => round = self.go_round(t, round),
                    // Turned aside: to the first point about its mine's first exit the walker
                    // takes, and with none straight back to the mine, as a tick that filled the
                    // storage goes (`0x10032415`, `0x10032734`).
                    Leg::Waiting => match self.step_aside(t, round) {
                        Some(point) => self.send_aside(t, point),
                        None => {
                            round = self
                                .plan_round(t, &rounds)
                                .map_or(round, |r| Round { leg: Leg::ToMine, ..r });
                            round = self.go_round(t, Round { leg: Leg::ToMine, ..round });
                        }
                    },
                    Leg::Planning | Leg::Loading | Leg::Unloading => self.hold_transport(t),
                }
            }
            rounds.insert(t, Round { takt_ms: now, ..round });
        }
        self.economy.rounds = rounds;
    }

    /// The building a round's leg walks to: its storage on the way to the storage, else its mine.
    fn bound_for(round: Round) -> usize {
        if round.leg == Leg::ToStorage { round.storage } else { round.mine }
    }

    /// The route's last step (`0x10032870`): the building the leg walks to is asked for its
    /// property `0x20c`, and while it reads 1, its sphere still running, the transport stands
    /// in state 0 with its walker cleared (`0x10032917`–`0x1003296c`) rather than picking
    /// another; otherwise it is sent on its way.
    fn go_round(&mut self, t: usize, round: Round) -> Round {
        if self.building_itself(Self::bound_for(round)) {
            self.hold_transport(t);
            return r_planning(round);
        }
        self.send(t, round);
        round
    }

    fn task_of(&self, t: usize) -> Option<Task> {
        self.robots.of(t).map(|r| r.behaviour.task())
    }

    /// Hand transport `t`'s task the place its round's leg walks to.
    fn send(&mut self, t: usize, round: Round) {
        let building = Some(self.units[Self::bound_for(round)].logical_id);
        let place = match round.leg {
            Leg::ToMine => self.place_of(round.mine, PLACE_LOADING).or_else(|| self.position_of(round.mine)),
            Leg::ToStorage => {
                self.place_of(round.storage, PLACE_UNLOADING).or_else(|| self.position_of(round.storage))
            }
            _ => None,
        };
        if let Some(robot) = self.robots.of_mut(t)
            && let Some(task) = robot.behaviour.tasks.last_mut()
            && matches!(task, Task::Transport { .. })
        {
            *task = Task::Transport { goal: place, place: building, going: false, arrived: false };
        }
    }

    /// Transport `t` stands at its place while it loads, unloads or waits.
    fn hold_transport(&mut self, t: usize) {
        if let Some(robot) = self.robots.of_mut(t)
            && let Some(task @ Task::Transport { .. }) = robot.behaviour.tasks.last_mut()
        {
            *task = Task::Transport { goal: None, place: None, going: false, arrived: false };
        }
    }

    /// Where transport `t`, turned away by a full storage, steps aside to (`0x1003230e`): up to
    /// [`ASIDE_TRIES`] points, each its round's **mine's** first exit -- the hall way's first
    /// vertex with flag 1, as `GetBestVertexOfType` answers the mine pick (`0x10032baa`) -- plus
    /// a random share of [`ASIDE_REACH`] either way on x and then on y, at the exit's height; the
    /// first the walker takes. `None` with none taken, or with no exit to draw about.
    ///
    /// The draws are the behaviour's random source and the walker's taking a point is the
    /// engine's search, the stand-ins `Behaviour::random` and [`Play::walker_search`] carry.
    fn step_aside(&mut self, t: usize, round: Round) -> Option<Vec3> {
        let exit = self.place_of(round.mine, PLACE_EXIT)?;
        let from = self.battle.combat.targets.get(t)?.position;
        let r = self.robots.at(t)?;
        for _ in 0..ASIDE_TRIES {
            let behaviour = &mut self.robots[r].1.behaviour;
            let dx = (behaviour.random() * 2.0 - 1.0) * ASIDE_REACH;
            let dy = (behaviour.random() * 2.0 - 1.0) * ASIDE_REACH;
            let point = exit + Vec3::new(dx, dy, 0.0);
            if self.walker_takes(t, from, point) {
                return Some(point);
            }
        }
        None
    }

    /// Whether the walker takes `goal` for robot target `t` at `from` (`MWalker::SetTarget`'s
    /// answer, docs/24, "Where a walker may be sent"): a way found to it, or for a flyer, or on a
    /// map with no areal map, an areal under it.
    fn walker_takes(&mut self, t: usize, from: Vec3, goal: Vec3) -> bool {
        match self.walker_search(t, from, goal) {
            Some(way) => way.is_ok(),
            None => self.graph.as_ref().is_none_or(|g| g.areal_at(goal.x, goal.y).is_some()),
        }
    }

    /// Hand transport `t`'s task the point it steps aside to, walked at a quarter of its speed.
    fn send_aside(&mut self, t: usize, point: Vec3) {
        if let Some(robot) = self.robots.of_mut(t)
            && let Some(task @ Task::Transport { .. }) = robot.behaviour.tasks.last_mut()
        {
            *task = Task::Transport { goal: Some(point), place: None, going: false, arrived: false };
        }
    }

    fn position_of(&self, t: usize) -> Option<Vec3> {
        self.battle.combat.targets.get(t).map(|x| x.position)
    }

    fn end_transport(&mut self, t: usize) {
        if let Some(robot) = self.robots.of_mut(t) {
            robot.behaviour.tasks = vec![Task::Stop];
            robot.order = None;
        }
    }
}
