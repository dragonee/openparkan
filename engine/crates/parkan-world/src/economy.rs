//! A clan's ore and power: what each unit and building holds, every building's batteries and
//! efficiency, a mine's digging, the distribution step that shares ore and power out, and the
//! Ore and Energy rows the commander reads. See `docs/23-economy/`, "Mission 03's economy,
//! tick by tick".

use std::collections::{BTreeMap, BTreeSet, HashMap};

use parkan_formats::mission::{KIND_BUILDING, Mission, Value};
use parkan_formats::{control, gamedir, nres, profiles};
use parkan_sim::economy::{
    Battery, Dug, EFFICIENCY_POWER, LODE_REACH, MINE_MAX_ORE, Mine, ModuleRand, ORE_ROW_SCALE, POWER_TICK_MS,
    STEP_MS, STORAGE_MAX_ORE, ShiftJitter, WANT_FLOOR, share,
};
use serde::{Deserialize, Serialize};

use parkan_sim::behaviour::repair_switch;
use parkan_sim::damage::Life;
use parkan_sim::power::{self, Repair};

use crate::assembly::Assembly;
use crate::play::Play;
use crate::robot::ByTarget;

/// The mission properties a unit's ore is placed with.
pub const CURRENT_ORE: &str = "CurrentOre";
pub const MAXIMUM_ORE: &str = "MaximumOre";
/// The building Types the economy tells apart: a generator and the three bunkers give power;
/// a mine and a storage hold ore others draw (`Behavior.dll:0x10019e80`).
pub const GENERATOR: u32 = 0x8000_0002;
pub const MINE: u32 = 0x8000_0004;
pub const STORAGE: u32 = 0x8000_0008;
pub const BUNKERS: [u32; 3] = [0x8001_0000, 0x8002_0000, 0x8004_0000];
/// The two unit Types a mine's loading place and a storage's unloading place move ore with by
/// themselves (`Behavior.dll:0x100194db`).
pub const TRANSPORT: u32 = 0x0100_2000;
pub const BUILDER: u32 = 0x0100_4000;
/// The power tick's shift register's seed. The game seeds its two words once, as `Control.dll`
/// loads, from `ngiGetClocks` (`0x1000dc34`; `Ngi32.dll` ordinal 52, the processor's cycle
/// counter), so no two of its runs share one; a fixed seed keeps the engine's runs repeatable
/// (docs/23, "How often, and where it settles").
///
/// The distribution step's `rand()` is likewise the engine's alone. In the game 111 other sites
/// draw on `Behavior.dll`'s one stream, a building's own takt every 64 to 127 ms among them, so
/// between two steps it moves on by a count that frame timing sets: only the spread of the
/// step's 0 to 63 ms is the game's to keep, and one stream keeps it.
pub const JITTER_SEED: u32 = 0x2545_f491;
/// The efficiency component, `CICLS_` 26 (docs/23, "Efficiency is a building's size").
pub const EFFICIENCY_TYPE: i32 = 26;
// STAND-IN: docs/23-economy/evidence/power.md#how-often-and-where-it-settles --
// what is left of a mission's load once the clans' `Init` has run is as long as the machine takes,
// and nothing in the files holds it. A second stands for it: over the timer's 255 ms, so the first
// takt has its step.
/// What is left of a mission's load once the clans' `Init` has run, ms: the distributors' clock
/// starts there, so it is on the first step's `dt` whether a briefing follows or not.
const LOAD_REST_MS: f64 = 1000.0;
/// A building's takt timer's floor: 64 ms, its word 1 of 64 (`Behavior.dll:0x10003995`).
pub const TAKT_MS: f64 = 64.0;

/// The behaviour profile a building's Type picks (`Behavior.dll:0x10008a80`).
pub fn profile_of(type_word: u32) -> Option<&'static str> {
    Some(match type_word {
        GENERATOR => "prof_generator.var",
        MINE => "prof_mine.var",
        STORAGE => "prof_storage.var",
        0x8000_0010 => "prof_plant.var",
        0x8000_0040 => "prof_angar.var",
        0x8000_0080 => "prof_mast.var",
        0x8000_0100 => "prof_teleport.var",
        0x8000_0200 => "prof_mtp.var",
        0x8000_0400 => "prof_institute.var",
        0x8010_0000 | 0x8020_0000 => "prof_tower.var",
        t if BUNKERS.contains(&t) => "prof_bunker.var",
        _ => return None,
    })
}

/// One building in the distribution: its profile's figures, its efficiency and batteries,
/// what it draws now, and its mine.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Site {
    pub target: usize,
    pub type_word: u32,
    /// `Transfer_Power_Out`, `Use_Power`, `Use_Ore`, `Transfer_Ore_OffBoard` and
    /// `Transfer_Ore_OnBoard`.
    pub power_out: f32,
    pub use_power: f32,
    pub use_ore: f32,
    pub off_board: f32,
    pub on_board: f32,
    /// The class-26 value, the level the batteries serve it at, and the life left in its root
    /// node over the most: KPD is their product.
    pub efficiency: f32,
    pub level: f32,
    pub condition: f32,
    pub efficiency_node: Option<usize>,
    pub battery: Battery,
    /// The root node its batteries sit on, whose life over its maximum is their condition.
    /// *Measured*: all 182 batteries of the 74 building assemblies that carry any are on the
    /// root controller and each building's on one node, 0 on all but the two generators, 17.
    pub battery_node: Option<usize>,
    /// What a task at work set with `SetPowerUsage`.
    pub usage: f32,
    pub next_power_ms: f64,
    pub last_power_ms: f64,
    /// Its mine's order, once running, and whether it digs yet.
    pub mine: Option<Mine>,
    pub digging: bool,
    /// Its repair system, class 15 (the root's own, or the `i_rps_f` part fitted into its
    /// slot), and the root node it sits on.
    pub repair: Option<(Repair, Option<usize>)>,
    /// What the building's repair decision last sent it: every repair system ships switched
    /// off (`Control.dll:0x10022ae0`, docs/26).
    pub repairing: bool,
    /// When the building's takt timer next runs out, and when it last did.
    pub next_takt_ms: f64,
    pub last_takt_ms: f64,
    /// Whether it ran out this tick: the building's repair decision and its order's task run
    /// on it (`Behavior.dll:0x100054d4`), and how long it was since it last did.
    pub takt_due: bool,
    pub takt_dt: f32,
}

impl Site {
    /// The building's efficiency now: KPD.
    ///
    /// It is asked as `0x300`, so the value getter multiplies it by the level its batteries serve
    /// and by the life left in the efficiency part's node (`Control.dll:0x10021d00`).
    pub fn kpd(&self) -> f32 {
        self.efficiency * self.level * self.condition
    }
}

/// What the economy keeps.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Economy {
    /// Each unit's and building's ore held and its most, by target.
    pub ore: HashMap<usize, (f32, f32)>,
    pub sites: Vec<Site>,
    /// Each clan's next distribution step and its last, ms.
    pub steps: HashMap<i64, (f64, f64)>,
    /// Each clan's distributor totals at its last step: the power its generators gave over
    /// that step's own `dt`, `Transfer_Power_Out × dt`, and what its batteries lacked. Taken
    /// as they stand, not over `dt`, by the HUD's Energy row and function 3 (docs/23, "What the
    /// HUD shows"; docs/15, "What the functions do"), so a clan's share of the map's power moves
    /// as the clans' 192 to 255 ms steps fall.
    pub power: BTreeMap<i64, (f32, f32)>,
    /// Each transport's round, by target.
    pub rounds: HashMap<usize, crate::transport::Round>,
    /// A transport's and a builder's `Transfer_Ore_OnBoard` and `Transfer_Ore_OffBoard`, by
    /// Type, from their profiles once read.
    pub unit_rates: HashMap<u32, (f32, f32)>,
    /// `Behavior.dll`'s `rand()`, which the distribution step's timer draws on, and
    /// `Control.dll`'s shift register, which every controller's power tick draws on.
    pub step_rand: ModuleRand,
    pub jitter: ShiftJitter,
    /// The buildings' takt timers' `rand()`: a stream of their own, as the step has.
    pub takt_rand: ModuleRand,
}

fn float(v: Value) -> f32 {
    match v {
        Value::Int(i) => i as f32,
        Value::Float(f) => f,
    }
}

impl Economy {
    /// Every placed object's `CurrentOre` of its `MaximumOre`, `objects` being the mission
    /// object each target is.
    pub fn new(mission: &Mission, objects: &[usize]) -> Economy {
        let ore = objects
            .iter()
            .enumerate()
            .filter_map(|(t, &o)| {
                let object = mission.objects.get(o)?;
                let most = object.property(MAXIMUM_ORE).map_or(0.0, |p| float(p.value));
                let held = object.property(CURRENT_ORE).map_or(0.0, |p| float(p.value));
                (most > 0.0 || held != 0.0).then_some((t, (held, most)))
            })
            .collect();
        Economy { ore, jitter: ShiftJitter::seeded(JITTER_SEED), ..Economy::default() }
    }

    /// The ore target `t` holds.
    pub fn held(&self, t: usize) -> f32 {
        self.ore.get(&t).map_or(0.0, |o| o.0)
    }

    /// The most target `t` holds.
    pub fn most(&self, t: usize) -> f32 {
        self.ore.get(&t).map_or(0.0, |o| o.1)
    }

    /// Take `amount` off what target `t` holds, going below zero as the property setter lets
    /// it (`Behavior.dll:0x100092c0`, docs/32, "Building a building").
    pub fn take_ore(&mut self, t: usize, amount: f32) {
        self.ore.entry(t).or_insert((0.0, 0.0)).0 -= amount;
    }

    /// Put `amount` into what target `t` holds.
    pub fn add_ore(&mut self, t: usize, amount: f32) {
        self.ore.entry(t).or_insert((0.0, 0.0)).0 += amount;
    }

    /// The site of building `t`.
    pub fn site(&self, t: usize) -> Option<&Site> {
        self.sites.iter().find(|s| s.target == t)
    }

    pub fn site_mut(&mut self, t: usize) -> Option<&mut Site> {
        self.sites.iter_mut().find(|s| s.target == t)
    }

    /// The next power tick's offset from 250 ms, from `Control.dll`'s shift register, which
    /// every controller's tick steps, a building's and a unit's alike (`0x1000c756`).
    pub(crate) fn power_jitter(&mut self) -> f64 {
        self.jitter.next_ms()
    }

    /// The distribution step's wait: 192 ms and `Behavior.dll`'s `rand()`'s share of 64 more
    /// (`0x10019e1b`, `0x1004c569`).
    pub(crate) fn step_wait(&mut self) -> f64 {
        STEP_MS + self.step_rand.timer_share_ms(1)
    }

    /// Move up to `amount` of ore from `from` to `to` (`Behavior.dll:0x100155f0`): no more than
    /// `from` holds, and, where `to` has a most, no more than its room. Returns what moved.
    pub fn transfer(&mut self, from: usize, to: usize, amount: f32) -> f32 {
        let held = self.held(from);
        let (to_held, to_most) = (self.held(to), self.most(to));
        let mut moved = amount.min(held);
        if to_most > 0.0 {
            moved = moved.min(to_most - to_held);
        }
        if moved <= 0.0 {
            return 0.0;
        }
        self.take_ore(from, moved);
        self.add_ore(to, moved);
        moved
    }

    /// A transport's or a builder's `Transfer_Ore_OnBoard` and `Transfer_Ore_OffBoard`, by its
    /// Type's profile (`Behavior.dll:0x10008a80`): `prof_trn` and `prof_bld`, 100 and 100 each.
    pub fn unit_rates(&mut self, assembly: &Assembly, type_word: u32) -> (f32, f32) {
        if let Some(&r) = self.unit_rates.get(&type_word) {
            return r;
        }
        let member = match type_word {
            TRANSPORT => "prof_trn.var",
            BUILDER => "prof_bld.var",
            _ => return (0.0, 0.0),
        };
        let vars = gamedir::resolve(&assembly.game, profiles::ARCHIVE)
            .and_then(|p| nres::Archive::open(&p).ok())
            .and_then(|a| a.read_name(member).ok().and_then(|d| profiles::parse(d, member).ok()));
        let figure = |name: &str| -> f32 {
            vars.as_ref().and_then(|v| v.iter().find(|v| v.name == name)).map_or(0.0, |v| v.value as f32)
        };
        let r = (figure("Transfer_Ore_OnBoard"), figure("Transfer_Ore_OffBoard"));
        self.unit_rates.insert(type_word, r);
        r
    }

    /// Building `t` of `type_word` at `path` joins the distribution at `now`: its profile, its
    /// class-26 efficiency and its class-19 batteries, a mine's and a storage's most.
    ///
    /// The batteries are the root controller's slots with the parts fitted into them: an
    /// internal part re-parses the slot its attach field names (docs/28, "A fitted part takes
    /// over its slot"), so a building's `i_pws_f_*` parts, 8 held and 500 a second each, stand
    /// in its root's 5 to 10 held and 13 to 25 a second (docs/23, "A power shortage lowers
    /// efficiency"). A building's parts go through a robot's part loop whichever way it is made,
    /// the mission's through `ArealMap.dll`'s copy and a builder's through `Behavior.dll`'s, and
    /// its object hands the part message on to the agent it wraps (docs/23, "A building's
    /// batteries are the parts fitted into its slots").
    pub fn join_building(&mut self, assembly: &mut Assembly, t: usize, type_word: u32, path: &str, now: f64) {
        if self.site(t).is_some() {
            return;
        }
        let vars = profile_of(type_word).and_then(|member| {
            gamedir::resolve(&assembly.game, profiles::ARCHIVE)
                .and_then(|p| nres::Archive::open(&p).ok())
                .and_then(|a| a.read_name(member).ok().and_then(|d| profiles::parse(d, member).ok()))
        });
        let figure = |name: &str| -> f32 {
            vars.as_ref().and_then(|v| v.iter().find(|v| v.name == name)).map_or(0.0, |v| v.value as f32)
        };
        let (power_out, use_power, use_ore, off_board, on_board) = (
            figure("Transfer_Power_Out"),
            figure("Use_Power"),
            figure("Use_Ore"),
            figure("Transfer_Ore_OffBoard"),
            figure("Transfer_Ore_OnBoard"),
        );
        let (mut efficiency, mut capacity, mut output, mut repair) = (None, 0.0_f32, 0.0_f32, None);
        let mut battery_node = None;
        let controller = |assembly: &mut Assembly, record: &str| {
            let slot = assembly.library.record_slot(assembly.library.get(record), "ctl", 0)?;
            assembly
                .archive(&slot.library)
                .and_then(|a| a.read_name(&slot.member).ok())
                .and_then(|d| control::parse(d, &slot.member).ok())
        };
        if let Some(root) = assembly.records(path).into_iter().next()
            && let Some(c) = controller(assembly, &root)
        {
            let mut components = c.components;
            // Each part fitted into the root's controller takes over its slot with its first
            // record (docs/28): the class-19 slots take the `i_pws_f_*` parts.
            for (host, slot, record) in assembly.fitted(path) {
                if host != 0 {
                    continue;
                }
                let Some(part) = controller(assembly, &record).and_then(|p| p.components.into_iter().next())
                else {
                    continue;
                };
                if let Some(k) = components.get_mut(slot) {
                    *k = part;
                }
            }
            for k in &components {
                match k.type_id {
                    EFFICIENCY_TYPE => {
                        efficiency.get_or_insert((k.values[0], usize::try_from(k.node).ok()));
                    }
                    control::BATTERY_TYPE => {
                        // A battery with a negative capacity makes the whole building read full
                        // (`Control.dll:0x1002b42b`) and gives its output, held to no store.
                        // None ships beside a battery that has a capacity: the 17 buildings that
                        // carry one, 15 bunkers and 2 generators, carry it alone.
                        if k.values[control::BATTERY_CAPACITY] < 0.0 || capacity < 0.0 {
                            capacity = -1.0;
                        } else {
                            capacity += k.values[control::BATTERY_CAPACITY];
                        }
                        output += k.power;
                        battery_node = battery_node.or(usize::try_from(k.node).ok());
                    }
                    control::REPAIR_TYPE => {
                        let system = Repair {
                            rate: k.values[crate::power::REPAIR_RATE],
                            cost: k.values[crate::power::REPAIR_COST],
                            power: k.power,
                        };
                        repair.get_or_insert((system, usize::try_from(k.node).ok()));
                    }
                    _ => {}
                }
            }
        }
        let most = match type_word {
            MINE => MINE_MAX_ORE,
            STORAGE => STORAGE_MAX_ORE,
            _ => self.most(t),
        };
        let held = self.held(t);
        self.ore.insert(t, (held, most));
        let jitter = self.power_jitter();
        self.sites.push(Site {
            target: t,
            type_word,
            power_out,
            use_power,
            use_ore,
            off_board,
            on_board,
            efficiency: efficiency.map_or(1.0, |e| e.0),
            efficiency_node: efficiency.and_then(|e| e.1),
            condition: 1.0,
            level: 1.0,
            battery: Battery::new(capacity, output),
            battery_node,
            usage: 0.0,
            next_power_ms: now + POWER_TICK_MS + jitter,
            last_power_ms: now,
            mine: None,
            digging: false,
            repair,
            repairing: false,
            next_takt_ms: now,
            last_takt_ms: now,
            takt_due: false,
            takt_dt: 0.0,
        });
    }
}

impl Play {
    /// Every building standing joins the distribution (at the mission's start, and a building
    /// made since). A mine is given order 10 as it joins (`iron3d.dll:0x10032d30`); one placed
    /// by the mission digs at once, a built one once its construction sphere ends.
    pub fn join_sites(&mut self) {
        let now = self.hero.time_ms;
        for t in 0..self.units.len() {
            if self.units[t].kind != KIND_BUILDING || self.economy.site(t).is_some() {
                continue;
            }
            let path = self.units.get(t).map(|u| u.path.clone()).unwrap_or_default();
            let type_word = self.units[t].type_word;
            self.economy.join_building(&mut self.assembly, t, type_word, &path, now);
            if type_word == MINE {
                self.start_mine(t, !self.building_itself(t));
            }
            let site = self.economy.site(t).cloned();
            if let (Some(site), Some(f)) = (site, self.factories.iter_mut().find(|f| f.target == t)) {
                f.efficiency = site.efficiency;
                f.condition = site.condition;
                f.use_power = site.use_power;
            }
        }
    }

    /// Mine `t`'s order 10 (`M_Task_Mine`, `Behavior.dll:0x1002cd10`): the amounts of the lodes
    /// within 250 across the ground, each marked found; refused with none. It draws `Use_Power`
    /// from its start, and digs once `digging`.
    ///
    /// A built mine's order starts as it is made, under its sphere (docs/23, "Which order runs
    /// first on a built mine"): the game message 1 that `AddObjectToGame` ends with gives it
    /// (`World3D.dll:0x100082ea`, `iron3d.dll:0x10032e42`) before `CreateObjectFromScheme` puts
    /// order 18 at the head (`Behavior.dll:0x1001e05b`), so its start's draw runs from the
    /// making, and the stack runs only its head's takt (`0x10034a56`) until the sphere's task
    /// ends and it starts the mine's again (`0x10034b0f`).
    pub fn start_mine(&mut self, t: usize, digging: bool) {
        let Some(at) = self.battle.combat.targets.get(t).map(|x| x.position) else { return };
        let mut to_mine = 0.0;
        for (i, lode) in self.construction.lodes.iter().enumerate() {
            if lode.position.truncate().distance(at.truncate()) <= LODE_REACH {
                to_mine += lode.amount;
                if let Some(found) = self.commander.lodes.get_mut(i) {
                    found.found = true;
                }
            }
        }
        let Some(site) = self.economy.site_mut(t) else { return };
        site.mine = Mine::new(to_mine);
        if site.mine.is_some() {
            site.usage = site.use_power;
            site.digging = digging;
        }
    }

    /// The economy's tick at `now`: every building's takt and power tick that is due, the mines'
    /// takt, each transport's task takt that has run, and every clan's distribution step that is due.
    pub fn tick_economy(&mut self, now: f64) {
        self.join_sites();
        // What is left of each building's efficiency part, asked with its KPD wherever that is.
        for site in &mut self.economy.sites {
            let root = self.battle.combat.targets.get(site.target).and_then(|x| x.parts.first());
            let life = root.and_then(|p| p.life.as_ref());
            site.condition = site.efficiency_node.map_or(1.0, |n| crate::play::node_share(life, n).0);
        }
        self.building_takts(now);
        // A building's power tick (`Control.dll:0x1002d340`), the tick a unit runs: its batteries
        // give at their node's condition; its efficiency component draws 0.01 and its usage a
        // second, first, and KPD's level is what they serve; then, on channel 0, its repair
        // system what [`Repair::want`] says, and its points go to the building's nodes,
        // destroyed ones and all (docs/26, "Repair"); and on channel 4 its guns, each what its
        // capacitor lacks (`0x10029a40`), all at one level (`0x1002dca0`).
        for i in 0..self.economy.sites.len() {
            if now < self.economy.sites[i].next_power_ms {
                continue;
            }
            let jitter = self.economy.power_jitter();
            let Play { economy, battle, emplacements, .. } = self;
            let site = &mut economy.sites[i];
            let step = ((now - site.last_power_ms) / 1000.0) as f32;
            site.last_power_ms = now;
            site.next_power_ms = now + POWER_TICK_MS + jitter;
            let target = battle.combat.targets.get_mut(site.target);
            let root = target.as_ref().and_then(|x| x.parts.first()).and_then(|p| p.life.as_ref());
            let condition = site.battery_node.map_or(1.0, |n| crate::play::node_share(root, n).0);
            let mut wants = vec![(EFFICIENCY_POWER + site.usage) * step];
            // The repair system, with its node's condition and the building's own lives.
            let mut repair = None;
            if let (Some((system, node)), Some(target)) = (site.repair, target.filter(|x| x.alive)) {
                // A building that burns has its repair switched off at every life update, which
                // its power tick follows (`Control.dll:0x10012c4e`, `0x1000c7fd`).
                let on = site.repairing && !target.life_update.burning();
                let root = target.parts.first().and_then(|p| p.life.as_ref());
                let condition = node.map_or(1.0, |n| crate::play::node_share(root, n).0);
                let lives: Vec<&mut Life> = target.parts.iter_mut().filter_map(|p| p.life.as_mut()).collect();
                let lack = power::lack(lives.iter().map(|l| &**l), true);
                wants.push(system.want(on, step, condition, lack));
                repair = Some((system, on, condition, lack, lives));
            }
            let guns = emplacements.of_mut(site.target).map(|r| &mut r.guns);
            if let Some(guns) = &guns {
                wants.push(guns.iter().map(|g| g.want(step)).sum());
            }
            let (levels, _) = site.battery.serve(&wants, step, condition);
            site.level = levels[0];
            if let Some((system, on, condition, lack, mut lives)) = repair {
                let points = system.points(on, levels[1], step, condition, lack);
                power::restore(&mut lives, points, true);
            }
            if let (Some(guns), Some(&level)) = (guns, levels.last()) {
                for g in guns.iter_mut() {
                    g.serve(level, step);
                }
            }
        }
        for f in &mut self.factories {
            if let Some(site) = self.economy.sites.iter().find(|s| s.target == f.target) {
                (f.level, f.condition) = (site.level, site.condition);
            }
        }
        self.tick_mines();
        let clans: BTreeSet<i64> =
            self.economy.sites.iter().filter_map(|s| self.units.get(s.target).and_then(|u| u.clan)).collect();
        self.start_distributors(&clans, now);
        // While a briefing plays the units are paused and no clan takt runs, and a clan's
        // distribution is the head of its takt (`ai.dll:0x1000178f`, docs/21, "The world
        // meanwhile").
        if self.paused {
            return;
        }
        self.tick_transports();
        for clan in clans {
            let (next, last) = *self.economy.steps.entry(clan).or_insert((now, now));
            if now < next {
                continue;
            }
            let wait = self.economy.step_wait();
            self.economy.steps.insert(clan, (now + wait, now));
            self.distribute(clan, ((now - last) / 1000.0) as f32);
        }
    }

    /// Start every clan's distributor, on the play's first tick alone. The game starts it as the
    /// mission loads, before the briefing: SuperAI slot 5, which runs `Init`, calls the
    /// distributor's tick first (`ai.dll:0x10001af9`), and that first tick only stamps its clock,
    /// draws its timer and clears its totals (`Behavior.dll:0x1001add4`–`0x1001ade8`). The next
    /// is at the head of the clan's first takt, as the briefing ends, so **the first step's `dt`
    /// is all the time since `Init`**, and function 3 answers a clan's first takt with the whole
    /// of the power its generators gave meanwhile (docs/23, "How often, and where it settles").
    fn start_distributors(&mut self, clans: &BTreeSet<i64>, now: f64) {
        if !self.economy.steps.is_empty() {
            return;
        }
        for &clan in clans {
            let since = now - LOAD_REST_MS;
            let wait = self.economy.step_wait();
            self.economy.steps.insert(clan, (since + wait, since));
        }
    }

    /// Each building's takt that is due, on its timer's 64 to 127 ms (`Behavior.dll:0x100054d4`,
    /// the words 1 and 1 at `+0x930`), which is tested once a frame: its repair decision
    /// (`0x10017c70`), a building needing service under 90% of its life (docs/26, "What the AI
    /// does with the switch"), and its order's task (`0x100054fd`, docs/16, "How often a
    /// building's takt runs"). A neutral clan's buildings run no takt (`0x10005070`).
    fn building_takts(&mut self, now: f64) {
        for i in 0..self.economy.sites.len() {
            self.economy.sites[i].takt_due = false;
            if now < self.economy.sites[i].next_takt_ms {
                continue;
            }
            let wait = TAKT_MS + self.economy.takt_rand.timer_share_ms(1);
            let t = self.economy.sites[i].target;
            let site = &mut self.economy.sites[i];
            site.next_takt_ms = now + wait;
            site.takt_dt = ((now - site.last_takt_ms) / 1000.0) as f32;
            site.last_takt_ms = now;
            let standing = self.battle.combat.targets.get(t).is_some_and(|x| x.alive);
            if !standing || !self.thinks(self.units.get(t).and_then(|u| u.clan)) {
                continue;
            }
            self.economy.sites[i].takt_due = true;
            if self.economy.sites[i].repair.is_none() {
                continue;
            }
            let condition = self.condition(t);
            let site = &mut self.economy.sites[i];
            site.repairing = repair_switch(site.repairing, &condition, true);
        }
    }

    /// Every mine's takt that is due (`0x1002cf60`): while its order digs, its running total
    /// written over what it holds; with all ore mined the order ends and its draw stops.
    fn tick_mines(&mut self) {
        for i in 0..self.economy.sites.len() {
            let site = &self.economy.sites[i];
            let t = site.target;
            if !site.takt_due || !site.digging {
                continue;
            }
            let dt = site.takt_dt;
            // A building with no `Use_Power` digs at a KPD of 1.
            let kpd = if site.use_power > 0.0 { site.kpd() } else { 1.0 };
            let most = self.economy.most(t);
            let site = &mut self.economy.sites[i];
            let Some(mine) = site.mine.as_mut() else { continue };
            match mine.takt(dt, kpd, most) {
                Dug::Digging(held) => self.economy.ore.entry(t).or_insert((0.0, most)).0 = held,
                // "All Ore mined...": the last dig is banked before the task ends.
                Dug::AllMined(held) => {
                    self.economy.ore.entry(t).or_insert((0.0, most)).0 = held;
                    site.mine = None;
                    site.digging = false;
                    site.usage = 0.0;
                }
                Dug::Spent => {
                    site.mine = None;
                    site.digging = false;
                    site.usage = 0.0;
                }
            }
        }
    }

    /// Clan `clan`'s distribution step over `dt` seconds (`Behavior.dll:0x10019e80`): its
    /// generators' power tops every other building's batteries up by the same share of what
    /// they lack, and its mines' and storages' ore goes to every other building by the same
    /// share of what it asks, each holder giving of its offer, `min(held, dt × KPD ×
    /// off-board)`, in proportion (`0x1001a8c6`).
    fn distribute(&mut self, clan: i64, dt: f32) {
        let own: Vec<usize> = (0..self.economy.sites.len())
            .filter(|&i| {
                let t = self.economy.sites[i].target;
                self.units.get(t).and_then(|u| u.clan) == Some(clan)
                    && self.battle.combat.targets.get(t).is_some_and(|x| x.alive)
            })
            .collect();
        let gives = |s: &Site| s.type_word == GENERATOR || BUNKERS.contains(&s.type_word);
        let holds = |s: &Site| s.type_word == MINE || s.type_word == STORAGE;
        // Power: a generator is set straight to full and gives; the rest ask for their lack.
        let (mut available, mut lack) = (0.0, 0.0);
        for &i in &own {
            let s = &self.economy.sites[i];
            if gives(s) {
                available += s.power_out * dt;
            } else {
                lack += s.battery.lack();
            }
        }
        let power_share = share(available, lack);
        for &i in &own {
            if !gives(&self.economy.sites[i]) {
                self.economy.sites[i].battery.top_up(power_share);
            }
        }
        self.economy.power.insert(clan, (available, lack));
        // Ore.
        let mut offers = Vec::new();
        let mut wants = Vec::new();
        let mut fills = Vec::new();
        for &i in &own {
            let s = &self.economy.sites[i];
            let (held, most) = self.economy.ore.get(&s.target).copied().unwrap_or((0.0, 0.0));
            if holds(s) {
                let offer = held.max(0.0).min(dt * s.kpd() * s.off_board);
                if offer > 0.0 {
                    offers.push((s.target, offer));
                }
            } else if most - held >= WANT_FLOOR {
                wants.push((s.target, most - held));
            } else {
                // Short of the floor it is set straight to its most, ore that no holder gives
                // (`0x1001a26b`): the last hundredth of a research, whose request is what is
                // missing.
                fills.push((s.target, most));
            }
        }
        for (t, most) in fills {
            self.economy.ore.insert(t, (most, most));
        }
        let offered: f32 = offers.iter().map(|o| o.1).sum();
        let asked: f32 = wants.iter().map(|w| w.1).sum();
        let given = share(offered, asked);
        let received: f32 = wants.iter().map(|w| w.1 * given).sum();
        let take = if offered > 0.0 { (received / offered).min(1.0) } else { 0.0 };
        for (t, want) in wants {
            self.economy.add_ore(t, want * given);
        }
        for (t, offer) in offers {
            self.economy.take_ore(t, offer * take);
        }
    }

    /// The Ore and Energy rows' targets for clan `clan`, whole percentages
    /// (`iron3d.dll:0x1006d8f0`): the ore its mines and storages hold over 4,500, and its power
    /// out less its batteries' lack over every clan's power out, each clan's totals those of
    /// its own last step.
    pub fn resource_rows(&self, clan: i64) -> [i32; 2] {
        let ore: f32 = self
            .economy
            .sites
            .iter()
            .filter(|s| s.type_word == MINE || s.type_word == STORAGE)
            .filter(|s| self.units.get(s.target).and_then(|u| u.clan) == Some(clan))
            .filter(|s| self.battle.combat.targets.get(s.target).is_some_and(|x| x.alive))
            .map(|s| self.economy.held(s.target).max(0.0))
            .sum();
        let all: f32 = self.economy.power.values().map(|p| p.0).sum();
        let (out, lack) = self.economy.power.get(&clan).copied().unwrap_or((0.0, 0.0));
        let energy = if all > 0.0 { ((out - lack) / all).clamp(0.0, 1.0) } else { 0.0 };
        let percent = |v: f32| (v.clamp(0.0, 1.0) * 100.0).round() as i32;
        [percent(ore / ORE_ROW_SCALE), percent(energy)]
    }
}
