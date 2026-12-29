//! Mission progression: the routes a script tests as trigger areas, who stands in
//! them, how many robots each clan has, when the player clan's `Mission` handler
//! runs, and what its message and objective calls do. See `docs/34-progression/`.
//!
//! The script itself runs elsewhere; this answers its functions 30, 31, 32, 34 and 52,
//! finds function 15's unit, and keeps the state they read and write.

use std::collections::BTreeMap;

use glam::Vec3;
use parkan_formats::mission::Route;
use serde::{Deserialize, Serialize};

use crate::planner::Candidate;

/// `ai.dll:0x10001b80`: once the clock reaches the next-run time the `Mission` handler
/// runs, and the next-run time is set 2000 ms on.
pub const MISSION_PERIOD_MS: f64 = 2000.0;
/// The clan's takt, SuperAI slot 3 (`ai.dll:0x10001780`), which the game frame runs for every
/// clan: it comes 7000 + rand % 1000 ms after the last, adds 7 to the seconds clock function 59
/// reads (`+0x854`), and then runs the clan's problem handler. See
/// `docs/34-progression/`, "When the Mission handler runs".
pub const CLAN_TAKT_MS: f64 = 7000.0;
pub const CLAN_TAKT_RANDOM_MS: u32 = 1000;
pub const CLAN_TAKT_SECONDS: u32 = 7;
/// A unit reports its position once it has moved more than this by |dx| + |dy|
/// (`Behavior.dll:0x1000af70`).
pub const REPORT_MOVE: f32 = 5.0;
/// The object takt's timer, next = now + 31 × 64 + rand8 × 46 × 64 ÷ 256 ms, the share
/// truncated (the words at `Behavior.dll:0x100039c2`, the timer `0x1004c550`, whose stored
/// words count 64 ms each): 1984 to 4916 ms.
pub const TAKT_BASE: u32 = 31 * 64;
pub const TAKT_SPREAD: u32 = 46 * 64;

/// The wait the timer sets from a `rand8`, as the game works it out.
fn takt_wait(rand8: u8) -> f64 {
    f64::from(TAKT_BASE + u32::from(rand8) * TAKT_SPREAD / 256)
}

/// The first value a script hands function 30: the channel-0 cases of the mission
/// callback (`iron3d.dll:0x10060ce0`), named by `varset.var`'s `Messages` constants.
pub const SYSTEM_MESSAGE: i64 = 0;
pub const MESSAGE_INFO: i64 = 1;
pub const CLAN_HERO_KILLED: i64 = 2;
pub const OBJECTIVE_COMPLETE: i64 = 3;
pub const OBJECTIVE_FAILED: i64 = 4;
pub const OBJECTIVE_PROGRESS: i64 = 5;
/// `SYSTEM_MESSAGE`'s two outcomes.
pub const MISSION_FAILED: i64 = 0;
pub const MISSION_COMPLETE: i64 = 1;
/// `varset.var`'s `ERROR`: what a function answers when it has none.
pub const ERROR: u32 = 0xffff_ffff;
/// Function 52's answers besides a clan's index: a destroyed object's owner word
/// (`Behavior.dll:0x1000698d`), and `ERROR` when no object answers the id
/// (`ai.dll:0x1000e153`).
pub const DESTROYED_OWNER: u32 = 0xfffe;
pub const NO_OBJECT: u32 = ERROR;

/// Whether a route's outline holds the point (x, y): the crossing test
/// `ArealMap.dll:0x10017b90` makes. A ray from the point toward +x crosses the outline,
/// closed from its last point to its first, an odd number of times. An edge counts when
/// one end is at or above y and the other below, and it meets the ray at or right of x.
pub fn contains(outline: &[[f32; 3]], x: f32, y: f32) -> bool {
    let Some(last) = outline.last() else { return false };
    let mut inside = false;
    let (mut px, mut py) = (last[0], last[1]);
    for p in outline {
        let (cx, cy) = (p[0], p[1]);
        let right =
            (cx >= x && px >= x) || ((cx >= x) != (px >= x) && cx + (px - cx) * (y - cy) / (py - cy) >= x);
        if (cy >= y) != (py >= y) && right {
            inside = !inside;
        }
        (px, py) = (cx, cy);
    }
    inside
}

/// The system areal map's tactical areals: one per route, areal i taking the points of
/// the route whose id is i (`MisLoad.dll:0x10001380`), each with the logical ids last
/// reported inside it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Areals {
    pub outlines: Vec<Vec<[f32; 3]>>,
    pub lists: Vec<Vec<i32>>,
}

impl Areals {
    pub fn new(routes: &[Route]) -> Self {
        let outlines: Vec<Vec<[f32; 3]>> = (0..routes.len())
            .map(|i| routes.iter().find(|r| r.id as usize == i).map_or_else(Vec::new, |r| r.points.clone()))
            .collect();
        let lists = vec![Vec::new(); outlines.len()];
        Self { outlines, lists }
    }

    /// Slot 18's report (`ArealMap.dll:0x1001fb40`): `id` leaves every areal's list, then
    /// joins the list of each areal whose outline holds it.
    ///
    /// The behaviour then tells its notifier, message 6, once for each areal it stands in
    /// (`Behavior.dll:0x1000b0cf`-`0x1000b0f1`, slot 51 at `0x1000d580`): its clan's SuperAI
    /// writes the id into `dCurrentSender` and runs no handler for an event 6
    /// (`ai.dll:0x10005d7c`, the table `0x10005e34`), and the game's callback acts on 2 and
    /// `0x104` alone (`iron3d.dll:0x1007e776`-`0x1007e79e`). The scripts read `dCurrentSender`
    /// only in `Fort_Captured`, which the dispatcher runs straight after writing it, so the
    /// engine sends nothing (docs/34, "Who stands in a route").
    pub fn report(&mut self, id: i32, at: Vec3) {
        self.leave(id);
        for (outline, list) in self.outlines.iter().zip(&mut self.lists) {
            if contains(outline, at.x, at.y) {
                list.push(id);
            }
        }
    }

    pub fn leave(&mut self, id: i32) {
        for list in &mut self.lists {
            list.retain(|&i| i != id);
        }
    }

    /// Function 32 (`ai.dll:0x1000c446`): whether `id` is on areal `areal`'s list.
    pub fn holds(&self, areal: i64, id: i64) -> bool {
        usize::try_from(areal)
            .ok()
            .and_then(|a| self.lists.get(a))
            .is_some_and(|l| l.iter().any(|&i| i64::from(i) == id))
    }
}

/// What the strength formula adds to a unit's guns before it multiplies by its hit points
/// (`ai.dll:0x1000fc70`): an unarmed machine is still worth this much of itself.
pub const UNARMED_GUNS: f32 = 0.8;

/// A unit's strength (`ai.dll:0x1000fc70`): `(guns + 0.8) × hit_points × 1e-5`, where
/// `hit_points` is what the control system sums over the object's nodes, over what its armour
/// keeps of a small hit, plus its shield ([`hit_points`]), and `guns` the total the behaviour
/// recomputes over the unit's gun table ([`gun_worth`]).
///
/// The areal map's cached form and the live one take *different* hit points: what the clan
/// map caches for a contact is `ILifeSystem` property `0x26`, the life its nodes have **left**
/// plus the shield it has now, while the one-object form asks property `0x36`, the life they
/// could have plus the full shield (`Control.dll:0x1000e6c0`, `0x100138b0`). So a place is
/// held against you by what its defenders have left, and your own group is worth what it
/// would be at full.
pub fn strength(guns: f32, hit_points: f32) -> f32 {
    (guns + UNARMED_GUNS) * hit_points * 1e-5
}

/// What one gun adds to the total a strength multiplies (`Behavior.dll:0x1001ccb0`, over the
/// rows `0x1001b4b0` fills and `0x1001c1a0` refreshes): **the damage of the round its link
/// made ÷ its magazine × the rounds it has left**, and nothing for a magazine of 0. The row's
/// `+0x0c` is the gun's value 6 — its `+0x174`, the round's damage — taken once when the row
/// is filled; `+0x28` its magazine (query `0x800`) and `+0x3c` its rounds left (`0x700`), both
/// read as unsigned words. So an unlimited gun's −1 is 4,294,967,295 on both sides of the
/// division and it counts one round's damage whole, a full gun the same, and a gun that has
/// shot its magazine off counts nothing. The division comes first, in single precision.
pub fn gun_worth(damage: f32, magazine: i32, rounds: i32) -> f32 {
    let (magazine, rounds) = (magazine as u32 as f32, rounds as u32 as f32);
    if magazine > 0.0 { damage / magazine * rounds } else { 0.0 }
}

/// The hit points a strength multiplies (`Control.dll:0x100138b0`, properties 38 and 54): the
/// nodes' summed life **over the share of a small hit the armour keeps** — an armour that
/// keeps nothing answers `FLT_MAX` — **plus the shield**: device query 14 for the life left,
/// the sectors' mean fill × the deflector's six coefficients summed × the sector maximum, and
/// query 15 for the life at full, the same without the fill.
pub fn hit_points(life: f32, kept: Option<f32>, shield: f32) -> f32 {
    match kept {
        Some(0.0) => f32::MAX,
        Some(kept) => life / kept + shield,
        None => life + shield,
    }
}

/// The strength an object counts for until a caller prices it with
/// [`Progress::set_strength`]: one object, which is what this map used to count.
pub const UNPRICED: f32 = 1.0;

/// What the clan areal map refreshes on a contact record each time it fills one
/// (`ArealMap.dll:0x10006e40`): the two strengths, the size class and the live top speed. The
/// order is not the game's — the planner's function 50 asks the unit itself — and rides here
/// because this is the engine's one picture of a clan's units.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Contact {
    /// Its strength on what its nodes have **left**, which is what a place is held by.
    pub strength: f32,
    /// Its strength at **full**, which is what a group it joins is worth.
    pub full: f32,
    /// `IGameObject` property `0x201`.
    pub size_class: u8,
    /// `IControl` property 145.
    pub speed: f32,
    /// The order it is running, which function 50 looks for.
    pub order: Option<i32>,
    /// Whether its device manager answers id 2, the batteries' capacity, with 0 or less, which
    /// only a battery of negative capacity makes it do (`Control.dll:0x1002b519`): a robot on
    /// the Small Tower chassis `R_B_06`, a *Tiny Tower*. `MBehaviour::AddOrder` refuses such a
    /// unit every order (`Behavior.dll:0x10004aef`-`0x10004b15`).
    #[serde(default)]
    pub negative_battery: bool,
    /// Whether its unit takt has taken away its leave to be ordered, behaviour flag `0x800`:
    /// it does so once the live forward top speed it copies is under 0.5 m/s or not above its
    /// triple 2's forward (`Behavior.dll:0x10005295`-`0x100052b3`), and gives it back once the
    /// speed is up again (`0x100051e9`). The constructor sets it (`0x10003c95`), so a unit whose
    /// unit takt does not run keeps it. `MBehaviour::AddOrder` refuses a unit without it every
    /// order (`0x10004b25`), as it refuses a Tiny Tower (docs/24, "Flag `0x800` is the unit's
    /// leave to be ordered").
    #[serde(default)]
    pub leave_lost: bool,
    /// How far the upgrade it is on has come, if it is on one: begun, it is refused every order,
    /// and on the way to it another upgrade (`MBehaviour::MakeNewOrder`, `Behavior.dll:0x10004402`-
    /// `0x10004504`, [`crate::behaviour::Behaviour::admits`]).
    #[serde(default)]
    pub upgrade: Option<crate::behaviour::UpgradeState>,
}

impl Default for Contact {
    fn default() -> Self {
        Self {
            strength: UNPRICED,
            full: UNPRICED,
            size_class: 0,
            speed: 0.0,
            order: None,
            negative_battery: false,
            leave_lost: false,
            upgrade: None,
        }
    }
}

/// A unit with a logical id: its clan, its `Type` word, and its position reports.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    pub id: i32,
    pub clan: i64,
    pub type_word: u32,
    pub alive: bool,
    /// What the areal map last cached for it.
    pub contact: Contact,
    /// Where it last reported, and when its takt next runs, ms.
    reported: [f32; 2],
    next_takt_ms: f64,
}

/// One entry of a clan's SuperAI list (`+0x8c`, an `MArray` of 32-byte records): the object's
/// logical id at `+4` and its type word at `+8`, which are all functions 31 and 34 read of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub id: i32,
    pub type_word: u32,
}

impl Entry {
    /// What the clan's takt leaves in an entry whose object it finds gone or another clan's:
    /// −1 in both words (`ai.dll:0x10003ffc`–`0x10004003`). The list is never shortened.
    pub const LOST: Entry = Entry { id: -1, type_word: u32::MAX };

    /// Whether functions 31 and 34 count it at all: its id is not −1 (`0x1000c408`,
    /// `0x10009cd2`).
    pub fn listed(&self) -> bool {
        self.id != -1
    }
}

/// A placed object with a logical id that is not a unit: a building, whose owner function
/// 52 reads. It never reports, so where it was placed is where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Building {
    pub id: i32,
    pub clan: i64,
    pub type_word: u32,
    pub alive: bool,
    pub at: [f32; 2],
    pub contact: Contact,
}

/// A clan's SuperAI takt, slot 3 (`ai.dll:0x10001780`): when it next runs, and the seconds
/// clock function 59 reads and 60 tests.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClanTakt {
    next_ms: f64,
    clock_s: u32,
    seed: u32,
}

impl ClanTakt {
    /// A clan's takt, its clock starting at `start_s`. The SuperAI's constructor sets the clock
    /// from `timeGetTime` over 1000, so where it starts is arbitrary: only the difference
    /// between a time function 59 wrote and the clock counts.
    pub fn new(start_s: u32, seed: u32) -> Self {
        Self { next_ms: 0.0, clock_s: start_s, seed: seed | 1 }
    }

    /// The seconds clock (`+0x854`).
    pub fn clock(&self) -> u32 {
        self.clock_s
    }

    /// Whether the takt is due at `now_ms`, as the game frame asks every clan. A takt that runs
    /// steps the clock 7 s on and sets the next 7000 + rand % 1000 ms away; the caller then runs
    /// the clan's problem handler.
    ///
    /// STAND-IN: docs/34-progression/evidence/objectives.md#when-the-mission-handler-runs -- the takt's clock
    /// is taken as game milliseconds rather than `timeGetTime`, and its `rand` as the engine's
    /// own generator.
    /// A SuperAI built anew, as a load builds it, runs its first takt at the first frame: no
    /// constructor writes its deadline (`+0x860`, a 64-bit word), so it holds `ai.dll`'s debug
    /// heap fill, `0xcdcdcdcd` in each half, whose high half the takt reads as negative
    /// (`0x100017b0`-`0x100017ba`); and each object filed takes another 1.4 s off it
    /// (`0x10001a9d`-`0x10001abc`). The seconds clock comes back with the AI state.
    pub fn due_at_once(&mut self) {
        self.next_ms = 0.0;
    }

    pub fn due(&mut self, now_ms: f64) -> bool {
        if self.next_ms > now_ms {
            return false;
        }
        self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let wait = f64::from((self.seed >> 16) % CLAN_TAKT_RANDOM_MS);
        self.next_ms = now_ms + CLAN_TAKT_MS + wait;
        self.clock_s = self.clock_s.wrapping_add(CLAN_TAKT_SECONDS);
        true
    }
}

/// One objective: whether the completion test passes over it, and its state.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Objective {
    pub exempt: bool,
    pub state: u8,
}

/// An objective's states, the record's `+0xc` (docs/17): 0 open, 1 complete, −1 failed.
pub const OPEN: u8 = 0;
pub const COMPLETE: u8 = 1;
pub const FAILED: u8 = u8::MAX;

/// What a script's call to function 30 shows or plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Notice {
    /// `MESSAGE_INFO` (`iron3d.dll:0x100952d0`): the first time, the message's text goes
    /// into the history and its voice to the queue; any later time, only the history's
    /// "already in history" lines (strings 6170 and 6223).
    Message { id: i64, first: bool },
    /// An open objective completed: string 5040 and `VOICE_OBJ_COMPLETE`.
    ObjectiveComplete { index: usize },
    /// String 5041.
    ObjectiveFailed { index: usize },
    /// `VOICE_MISSION_COMPLETE`, and the outcome recorded.
    MissionComplete,
    /// `VOICE_MISSION_FAIL`, and the other outcome.
    MissionFailed,
}

/// The progression state a mission's player script reads and writes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    pub areals: Areals,
    pub units: Vec<Unit>,
    pub buildings: Vec<Building>,
    pub objectives: Vec<Objective>,
    /// Each `messages.cfg` id, and whether it has played.
    pub played: BTreeMap<i64, bool>,
    /// The outcome once one is recorded: true won.
    pub outcome: Option<bool>,
    /// A win ends the mission for good: no failure after it replaces it.
    ///
    /// DEPARTURE: docs/34-progression/evidence/objectives.md#after-the-outcome -- the game's
    /// failure tests the state word against lost alone, so it replaces a win, and its player
    /// plays on until Esc. Here a won mission takes the player's hands off, so it cannot be
    /// theirs to lose.
    pub win_is_final: bool,
    /// How many of each building type each clan has ever had filed on its list, the seven the
    /// SuperAI's event 2 counts among them (`ai.dll:0x1000194f`-`0x100019a9`): nothing lowers
    /// them.
    pub filed: BTreeMap<(i64, u32), u32>,
    /// Each clan's SuperAI list, what functions 31 and 34 count: every object the clan was
    /// ever told of, in the order it was filed, an entry the clan's takt has found lost
    /// reading [`Entry::LOST`] (docs/34, "Function 31").
    pub lists: BTreeMap<i64, Vec<Entry>>,
    next_mission_ms: f64,
    seed: u32,
}

impl Progress {
    /// The progression of a mission with `routes`, the objectives' exempt flags in script
    /// order, and `messages.cfg`'s ids. Nothing stands in a route until units join.
    pub fn new(routes: &[Route], exempt: &[bool], messages: impl IntoIterator<Item = i64>) -> Self {
        Self {
            areals: Areals::new(routes),
            units: Vec::new(),
            buildings: Vec::new(),
            objectives: exempt.iter().map(|&exempt| Objective { exempt, state: 0 }).collect(),
            played: messages.into_iter().map(|id| (id, false)).collect(),
            outcome: None,
            win_is_final: true,
            filed: BTreeMap::new(),
            lists: BTreeMap::new(),
            next_mission_ms: 0.0,
            seed: 1,
        }
    }

    /// File object `id` of `type_word` on clan `clan`'s list, as SuperAI slot 4's events 1 and
    /// 2 do: not again while an entry of the clan's still names it (`0x100018d5`), so true when
    /// it is new. An entry the takt has found lost names no id, and an object filed again
    /// after that takes a new one.
    fn file(&mut self, clan: i64, id: i32, type_word: u32) -> bool {
        let list = self.lists.entry(clan).or_default();
        if list.iter().any(|e| e.id == id) {
            return false;
        }
        list.push(Entry { id, type_word });
        true
    }

    /// The head of clan `clan`'s takt (`ai.dll:0x10005910`, from slot 3 at `0x1000182d`):
    /// every entry of its list that names an id is looked up by it through the clan areal
    /// map's slot 7, and one whose object is gone, or whose owner word is no longer the clan's
    /// number, is **lost** (`0x10003e40`, `0x10003fc0`): −1 goes into its id and its type
    /// word. A dead object's owner word is 65534 and a captured one's its taker's, so this is
    /// where a destroyed or captured object leaves its clan's count, at the clan's first takt
    /// after it went; until then functions 31 and 34 go on counting it.
    pub fn walk(&mut self, clan: i64) {
        let Some(list) = self.lists.get(&clan) else { return };
        let lost: Vec<usize> = list
            .iter()
            .enumerate()
            .filter(|(_, e)| e.listed() && i64::from(self.owner(e.id)) != clan)
            .map(|(i, _)| i)
            .collect();
        let list = self.lists.get_mut(&clan).expect("looked up above");
        for i in lost {
            list[i] = Entry::LOST;
        }
    }

    /// The object takt's `rand8`: the low byte of `Behavior.dll`'s own `rand()`
    /// (`0x1004ce3c`), the CRT's linear generator. Its state (`0x10063c1c`) is 1 in the
    /// file and nothing else writes it, so no `srand` ever moves it: one deterministic
    /// stream, shared by every timer in that module.
    fn rand8(&mut self) -> u8 {
        self.seed = self.seed.wrapping_mul(0x0003_43fd).wrapping_add(0x0026_9ec3);
        (self.seed >> 16) as u8
    }

    /// A unit joins its clan's list, and reports once as its id is attached
    /// (`Behavior.dll:0x10005f91`, `iron3d.dll:0x10077511`). Its takt's next-run word starts
    /// at 0 (`0x100039bc`) and the timer fires on a 0 (`0x1004c550`), so the first object
    /// takt it is given runs, and only the timers after that are spaced.
    pub fn join(&mut self, id: i32, clan: i64, type_word: u32, at: Vec3, now_ms: f64) {
        let _ = now_ms;
        self.areals.report(id, at);
        self.file(clan, id, type_word);
        self.units.push(Unit {
            id,
            clan,
            type_word,
            alive: true,
            contact: Contact::default(),
            reported: [at.x, at.y],
            next_takt_ms: 0.0,
        });
    }

    /// Refresh what the areal map caches for the object with logical id `id`
    /// (`ArealMap.dll:0x10006fe2`). Until a caller does, an object counts [`UNPRICED`] and
    /// stands at size class 0 and speed 0.
    pub fn refresh(&mut self, id: i32, contact: Contact) {
        for u in self.units.iter_mut().filter(|u| u.id == id) {
            u.contact = contact;
        }
        for b in self.buildings.iter_mut().filter(|b| b.id == id) {
            b.contact = contact;
        }
    }

    /// Price an object alone, leaving the rest of its contact as it stands.
    pub fn set_strength(&mut self, id: i32, strength: f32) {
        for u in self.units.iter_mut().filter(|u| u.id == id) {
            u.contact.strength = strength;
            u.contact.full = strength;
        }
        for b in self.buildings.iter_mut().filter(|b| b.id == id) {
            b.contact.strength = strength;
            b.contact.full = strength;
        }
    }

    /// Run every unit's object takt that is due by `now_ms`, with `position` giving where
    /// a unit stands. A unit that has moved more than 5 by |dx| + |dy| since its last
    /// report reports again (`Behavior.dll:0x1000af70`).
    ///
    /// STAND-IN: docs/34-progression/evidence/objectives.md#who-stands-in-a-route -- a report also goes
    /// when the unit's navigation areal changes; the progression is not handed the areals the
    /// play keeps, so only the move sends one.
    pub fn takt(&mut self, now_ms: f64, position: impl Fn(i32) -> Option<Vec3>) {
        for i in 0..self.units.len() {
            if !self.units[i].alive || self.units[i].next_takt_ms > now_ms {
                continue;
            }
            let wait = takt_wait(self.rand8());
            let u = &mut self.units[i];
            u.next_takt_ms = now_ms + wait;
            let Some(at) = position(u.id) else { continue };
            if (at.x - u.reported[0]).abs() + (at.y - u.reported[1]).abs() > REPORT_MOVE {
                u.reported = [at.x, at.y];
                let id = u.id;
                self.areals.report(id, at);
            }
        }
    }

    /// Whether the `Mission` handler runs now (`ai.dll:0x10001b80`); if it does, the next
    /// run is 2000 ms on.
    ///
    /// STAND-IN: docs/34-progression/evidence/objectives.md#when-the-mission-handler-runs -- the game
    /// times it by `timeGetTime`, real time; the engine by game time.
    pub fn mission_due(&mut self, now_ms: f64) -> bool {
        if self.next_mission_ms > now_ms {
            return false;
        }
        self.next_mission_ms = now_ms + MISSION_PERIOD_MS;
        true
    }

    /// Function 31 (`ai.dll:0x1000c2fd`): how many entries of clan `clan`'s list name an id
    /// and have a type sharing a bit with `mask`.
    ///
    /// It walks the clan's SuperAI's own list (`+0x8c`), the one function 34 counts by type,
    /// where slot 4's event 2 files a building beside the units (`0x10001880`), so
    /// `CLASS_BUILDING` counts a clan's buildings: four campaign missions end a bonus
    /// objective, the enemy base captured or destroyed, on that count reaching 0. An object
    /// destroyed or captured leaves the count at its clan's next takt ([`Progress::walk`]).
    pub fn robots(&self, clan: i64, mask: i64) -> usize {
        self.list(clan).filter(|e| i64::from(e.type_word) & mask != 0).count()
    }

    /// The entries of clan `clan`'s list that name an id.
    fn list(&self, clan: i64) -> impl Iterator<Item = &Entry> + '_ {
        self.lists.get(&clan).into_iter().flatten().filter(|e| e.listed())
    }

    /// A building with a logical id, owned by clan `clan`, of `type_word`, standing at `at`. A
    /// building is on its clan's SuperAI list too (`ai.dll:0x10001880`, docs/34, "Mission 03").
    pub fn place_building(&mut self, id: i32, clan: i64, type_word: u32, at: Vec3) {
        if self.file(clan, id, type_word) {
            *self.filed.entry((clan, type_word)).or_default() += 1;
        }
        // What an upgrade makes stands under the id of the building it replaces.
        self.buildings.retain(|b| b.id != id);
        self.buildings.push(Building {
            id,
            clan,
            type_word,
            alive: true,
            at: [at.x, at.y],
            contact: Contact::default(),
        });
    }

    /// Function 34 (`ai.dll:0x10009c30`): how many entries of clan `clan`'s own list, units
    /// and buildings, have exactly the type `type_word` and a logical id.
    pub fn count_type(&self, clan: i64, type_word: u32) -> usize {
        self.list(clan).filter(|e| e.type_word == type_word).count()
    }

    /// Every object the areal map holds, alive: its logical id, its clan, its type word and
    /// where it last reported (a building, where it was placed).
    pub fn objects(&self) -> impl Iterator<Item = (i32, i64, u32, [f32; 2])> + '_ {
        let units = self.units.iter().filter(|u| u.alive).map(|u| (u.id, u.clan, u.type_word, u.reported));
        let buildings = self.buildings.iter().filter(|b| b.alive).map(|b| (b.id, b.clan, b.type_word, b.at));
        units.chain(buildings)
    }

    /// Every object alive with its contact record: what a clan's picks and groups read.
    pub fn contacts(&self) -> impl Iterator<Item = Candidate> + '_ {
        let unit = |u: &Unit| Candidate {
            id: u.id,
            clan: u.clan,
            type_word: u.type_word,
            at: u.reported,
            full: u.contact.full,
            size_class: u.contact.size_class,
            speed: u.contact.speed,
            order: u.contact.order,
        };
        let building = |b: &Building| Candidate {
            id: b.id,
            clan: b.clan,
            type_word: b.type_word,
            at: b.at,
            full: b.contact.full,
            size_class: b.contact.size_class,
            speed: b.contact.speed,
            order: b.contact.order,
        };
        let units = self.units.iter().filter(|u| u.alive).map(unit);
        units.chain(self.buildings.iter().filter(|b| b.alive).map(building))
    }

    /// Clan `clan`'s own objects, units and buildings, which is the list functions 13, 14, 25
    /// and 38 pick from — the SuperAI's own (`+0x8c`).
    pub fn own(&self, clan: i64) -> Vec<Candidate> {
        self.contacts().filter(|c| c.clan == clan).collect()
    }

    /// The object with logical id `id`, alive.
    pub fn contact(&self, id: i32) -> Option<Candidate> {
        self.contacts().find(|c| c.id == id)
    }

    /// Whether the unit of logical id `id` carries a battery of negative capacity
    /// ([`Contact::negative_battery`]).
    pub fn negative_battery(&self, id: i32) -> bool {
        self.units.iter().any(|u| u.id == id && u.contact.negative_battery)
    }

    /// Whether the unit of logical id `id` has lost its leave to be ordered
    /// ([`Contact::leave_lost`]).
    pub fn leave_lost(&self, id: i32) -> bool {
        self.units.iter().any(|u| u.id == id && u.contact.leave_lost)
    }

    /// How far the upgrade unit `id` is on has come, if it is on one ([`Contact::upgrade`]).
    pub fn upgrade(&self, id: i32) -> Option<crate::behaviour::UpgradeState> {
        self.units.iter().find(|u| u.id == id).and_then(|u| u.contact.upgrade)
    }

    /// The order now at the head of the list of the object of logical id `id`: an order that
    /// starts at once is its head from the call that gave it (`MBehaviour::MakeNewOrder`,
    /// `Behavior.dll:0x10004280`), before the play next refreshes the contact.
    pub fn set_order(&mut self, id: i32, order: i32) {
        for u in self.units.iter_mut().filter(|u| u.id == id) {
            u.contact.order = Some(order);
        }
        for b in self.buildings.iter_mut().filter(|b| b.id == id) {
            b.contact.order = Some(order);
        }
    }

    /// The strength standing within `radius` of (x, y): `ai.dll:0x10006130` sums it over the
    /// **units** the areal map holds inside that circle, and asked for no clan in particular it
    /// counts the enemy's alone — how strongly a place is held against the clan asking. A building
    /// counts for nothing, its guns, its shield and its life alike: of the two lists each areal's
    /// record hands out, the sum walks the one at `+0xc` and `+0x10`, the units'
    /// (`0x100061ab`, `0x100061ca`), and never the buildings' at `+4` and `+8` (docs/15, "What a
    /// place is held by").
    ///
    /// The formula is [`strength`], over the life each unit has left and its guns as the
    /// play last refreshed them ([`Progress::refresh`]); a unit no caller has priced counts
    /// [`UNPRICED`].
    pub fn strength_near(&self, hostile: impl Fn(i64) -> bool, x: f32, y: f32, radius: f32) -> f32 {
        let near = |at: [f32; 2]| (at[0] - x).hypot(at[1] - y) < radius;
        self.units
            .iter()
            .filter(|u| u.alive && hostile(u.clan) && near(u.reported))
            .map(|u| u.contact.strength)
            .sum()
    }

    /// Function 71 (`ai.dll:0x1000f12e`): of the enemy buildings (`0x1000f28d`) whose type word is
    /// exactly `type_word`, the one the least enemy strength stands within `radius` of — the least
    /// defended — and that strength. `hostile` is the clan table's own test: another clan the
    /// running clan's relation word gives 0. `None` where no object answers, which the caller
    /// reads as `ERROR`. Functions 35, 36, 37, 40 and 64 pick by the same score.
    pub fn enemy_of_type(
        &self,
        hostile: impl Fn(i64) -> bool,
        type_word: u32,
        radius: f32,
    ) -> Option<(i32, f32)> {
        self.buildings
            .iter()
            .filter(|b| b.alive && b.type_word == type_word && hostile(b.clan))
            .map(|b| (b.id, self.strength_near(&hostile, b.at[0], b.at[1], radius)))
            // The first of an equal pair is kept: the game's own loop takes a candidate only
            // when it is strictly below the best so far.
            .reduce(|best, one| if one.1 < best.1 { one } else { best })
    }

    /// Where the object with logical id `id` stands, as `ai.dll:0x100062d0` asks it through
    /// the clan areal map's slot 7: any object that answers, a destroyed building's shell
    /// among them, which is never deleted; `None` when none does.
    pub fn place_of(&self, id: i32) -> Option<[f32; 2]> {
        let unit = self.units.iter().find(|u| u.id == id).map(|u| u.reported);
        unit.or_else(|| self.buildings.iter().find(|b| b.id == id).map(|b| b.at))
    }

    /// Whether any unit or building answers logical id `id`, as function 15 finds its unit
    /// through the clan areal map's slot 7 (`ai.dll:0x1000835e`).
    pub fn knows(&self, id: i32) -> bool {
        self.units.iter().any(|u| u.id == id && u.alive)
            || self.buildings.iter().any(|b| b.id == id && b.alive)
    }

    /// Function 52 (`ai.dll:0x1000e0e4`): the owner word of the object with logical id `id`,
    /// a clan's index; 65534 once it is destroyed; `ERROR` when no object answers the id
    /// (docs/34, "What the scripts ask").
    pub fn owner(&self, id: i32) -> u32 {
        let found = self
            .units
            .iter()
            .map(|u| (u.id, u.clan, u.alive))
            .chain(self.buildings.iter().map(|b| (b.id, b.clan, b.alive)));
        match found.into_iter().find(|&(i, _, _)| i == id) {
            Some((_, _, false)) => DESTROYED_OWNER,
            Some((_, clan, true)) => clan as u32,
            None => NO_OBJECT,
        }
    }

    /// A dead unit deleted, its controller's `+92` ms after it died
    /// (`World3D.dll!KillGameObject`, docs/26, "A dead unit is deleted"): no object answers its
    /// id any more, and function 52 gives `ERROR`. A building is never deleted; its shell
    /// stays, and its owner word reads 65534.
    ///
    /// The deletion is what takes it off the route lists (docs/34, "Who stands in a route"):
    /// `DeleteGameObject` ends in the object's `delete` (`World3D.dll:0x1000888e`), whose
    /// destructor releases the behaviour (`AniMesh.dll:0x100011de`), and the release hands the
    /// logical id to the system areal map's slot 16 (`Behavior.dll:0x100057fd`), which reports
    /// it through slot 18 with no position -- out of every tactical areal's list and into none
    /// (`ArealMap.dll:0x10020e3c`-`0x10020e42`, `0x1001fc15`) -- and drops the id.
    pub fn deleted(&mut self, id: i32) {
        self.units.retain(|u| u.id != id);
        self.areals.leave(id);
    }

    /// A unit or building destroyed: its owner word reads 65534 from now on, so its clan's next
    /// takt finds it lost ([`Progress::walk`]); until then functions 31 and 34 count it.
    ///
    /// It stays on every route list it was last reported on until it is deleted
    /// ([`Progress::deleted`]): it reports no more, and nothing on the death path asks the areal
    /// map (`Behavior.dll:0x10004d65`-`0x10004df4`).
    pub fn destroyed(&mut self, id: i32) {
        for u in self.units.iter_mut().filter(|u| u.id == id) {
            u.alive = false;
        }
        for b in self.buildings.iter_mut().filter(|b| b.id == id) {
            b.alive = false;
        }
    }

    /// A unit or building captured into `clan`: its owner word is the taker's, and the taker's
    /// list has it at once — a building's record files it as slot 4's event 2
    /// (`iron3d.dll:0x10032ffa`), the hero's Enter a neutral unit as event 1 (`0x1007204d`).
    /// The old clan is told nothing that takes it off: it goes on counting the object until its
    /// own next takt finds the owner word another clan's ([`Progress::walk`]).
    pub fn captured(&mut self, id: i32, clan: i64) {
        let mut taken = None;
        for u in self.units.iter_mut().filter(|u| u.id == id) {
            u.clan = clan;
            taken = Some((u.type_word, false));
        }
        for b in self.buildings.iter_mut().filter(|b| b.id == id) {
            b.clan = clan;
            taken = Some((b.type_word, true));
        }
        // Event 2 steps the new clan's count of the type as it files the building
        // (`0x1000194f`); one its list still names, its own building given back before its takt
        // found it lost, is not filed again (`0x100018d5`) and is not counted twice.
        if let Some((type_word, building)) = taken
            && self.file(clan, id, type_word)
            && building
        {
            *self.filed.entry((clan, type_word)).or_default() += 1;
        }
    }

    /// How many buildings of `type_word` clan `clan` has ever had filed on its list.
    pub fn filed(&self, clan: i64, type_word: u32) -> u32 {
        self.filed.get(&(clan, type_word)).copied().unwrap_or(0)
    }

    /// What a load does to the lists and the counts [`Progress::filed`] keeps (docs/15, "After a
    /// load the counts start again from what stands"): every clan's SuperAI is built anew, its
    /// list empty and its counts zeroed by the brain's constructor (`ai.dll:0x100057ff`,
    /// `0x10005814`-`0x10005838`), and the saved world comes back through game message 1 after
    /// it, the landscape first: each building whose owner word is not `0xfffe` is filed with its
    /// owner as event 2 (`iron3d.dll:0x100603cb`-`0x10060418`; its record's first step files it
    /// a second time, which is turned away), and each unit as event 1 (`0x10060531`-
    /// `0x1006058d`, a destroyed unit not being saved). So each list holds what the clan has
    /// standing and nothing it lost, and each count starts again at what stands.
    ///
    /// STAND-IN: docs/15-behaviour/evidence/functions.md#what-else-a-superai-built-anew-starts-from
    /// -- the game files them in the order the saved world gives them back, its tree walked
    /// parent before child, which the engine's own saves do not keep: the list keeps its order,
    /// less what is gone, and what stands of the clan's and was not on it comes after.
    pub fn file_standing_again(&mut self) {
        self.filed.clear();
        for b in self.buildings.iter().filter(|b| b.alive && b.clan >= 0) {
            *self.filed.entry((b.clan, b.type_word)).or_default() += 1;
        }
        let standing: Vec<(i64, i32, u32)> = self
            .buildings
            .iter()
            .filter(|b| b.alive && b.clan >= 0)
            .map(|b| (b.clan, b.id, b.type_word))
            .chain(self.units.iter().filter(|u| u.alive && u.clan >= 0).map(|u| (u.clan, u.id, u.type_word)))
            .collect();
        let stands = |clan: i64, id: i32| standing.iter().any(|&(c, i, _)| c == clan && i == id);
        let mut lists = BTreeMap::new();
        for (&clan, list) in &self.lists {
            let kept: Vec<Entry> =
                list.iter().filter(|e| e.listed() && stands(clan, e.id)).copied().collect();
            lists.insert(clan, kept);
        }
        for &(clan, id, type_word) in &standing {
            let list: &mut Vec<Entry> = lists.entry(clan).or_default();
            if !list.iter().any(|e| e.id == id) {
                list.push(Entry { id, type_word });
            }
        }
        self.lists = lists;
    }

    /// Whether object `id` names an entry on clan `clan`'s list.
    pub fn on_list(&self, clan: i64, id: i32) -> bool {
        self.list(clan).any(|e| e.id == id)
    }

    /// The objective a script's value names, with its index, when it is on the list.
    fn objective(&mut self, value: i64) -> Option<(usize, &mut Objective)> {
        let index = usize::try_from(value).ok()?;
        self.objectives.get_mut(index).map(|o| (index, o))
    }

    /// Function 30 on channel 0 (`iron3d.dll:0x10060ce0`): `kind` and `value` as the
    /// script hands them.
    pub fn call(&mut self, kind: i64, value: i64) -> Vec<Notice> {
        let mut out = Vec::new();
        match kind {
            MESSAGE_INFO => {
                if let Some(played) = self.played.get_mut(&value) {
                    out.push(Notice::Message { id: value, first: !*played });
                    *played = true;
                }
            }
            SYSTEM_MESSAGE => self.system(value, &mut out),
            // The three objective kinds work the objective's state word (`+0xc`, through
            // `0x1006b440` and `0x1006b450`). Nothing bounds the index in the game; past the
            // list the engine changes nothing.
            OBJECTIVE_COMPLETE => {
                // An open objective, state 0, completes (`0x10060e74`, `0x10060e89`): a failed
                // one stays failed. The completion test follows every call, open or not
                // (`0x10060f5e`, `0x1006b130`).
                if let Some((index, o)) = self.objective(value)
                    && o.state == OPEN
                {
                    o.state = COMPLETE;
                    out.push(Notice::ObjectiveComplete { index });
                }
                if self.objectives.iter().all(|o| o.exempt || o.state == COMPLETE) {
                    self.system(MISSION_COMPLETE, &mut out);
                }
            }
            // One not failed already shows string 5041 and fails (`0x10060f8c`, `0x10060ffd`).
            OBJECTIVE_FAILED => {
                if let Some((index, o)) = self.objective(value)
                    && o.state != FAILED
                {
                    o.state = FAILED;
                    out.push(Notice::ObjectiveFailed { index });
                }
            }
            // One complete or failed goes back to open, without a word and without the
            // completion test (`0x10060e44`–`0x10060e5c`): a script uncompletes an objective
            // whose count has fallen back.
            OBJECTIVE_PROGRESS => {
                if let Some((_, o)) = self.objective(value) {
                    o.state = OPEN;
                }
            }
            // `CLAN_HERO_KILLED` does nothing in this build (docs/21).
            _ => {}
        }
        out
    }

    /// `SYSTEM_MESSAGE` (`0x10060d9f`): an outcome already recorded does nothing again. The
    /// complete tests the state word against won (`0x10060d8c`) and the failure against lost
    /// (`0x10060de9`), so either replaces the other (docs/34, "After the outcome"); a hero
    /// standing at a teleport's out place raises the win every place tick.
    fn system(&mut self, value: i64, out: &mut Vec<Notice>) {
        match value {
            MISSION_COMPLETE if self.outcome != Some(true) => {
                self.outcome = Some(true);
                out.push(Notice::MissionComplete);
            }
            MISSION_FAILED if self.fail() => out.push(Notice::MissionFailed),
            _ => {}
        }
    }

    /// The mission is lost, if it was not already, and a win did not end it
    /// ([`Progress::win_is_final`]): whether it is so from now on.
    pub fn fail(&mut self) -> bool {
        let lost = self.outcome != Some(false) && !self.over();
        if lost {
            self.outcome = Some(false);
        }
        lost
    }

    /// Whether the mission is won for good: nothing more of it is the player's.
    pub fn over(&self) -> bool {
        self.outcome == Some(true) && self.win_is_final
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A load forgets what a clan lost: the counts start again from the buildings it holds
    /// standing, a destroyed one's shell and one taken from it among the forgotten.
    #[test]
    fn a_load_counts_the_buildings_standing_again() {
        const MINE: u32 = 0x8000_0004;
        const TOWER: u32 = 0x8010_0000;
        let mut p = Progress::new(&[], &[], []);
        let id = |n: u32| (0x8000_0000 | n) as i32;
        p.place_building(id(1), 1, MINE, Vec3::ZERO);
        for n in 2..5 {
            p.place_building(id(n), 1, TOWER, Vec3::ZERO);
        }
        p.destroyed(id(1));
        p.destroyed(id(2));
        p.captured(id(3), 0);
        assert_eq!((p.filed(1, MINE), p.filed(1, TOWER), p.filed(0, TOWER)), (1, 3, 1));
        p.file_standing_again();
        assert_eq!((p.filed(1, MINE), p.filed(1, TOWER), p.filed(0, TOWER)), (0, 1, 1));
    }

    /// A load files with each clan what it holds standing and nothing else: an entry its takt
    /// found lost, a destroyed object its takt has not walked yet and one taken from it go, and
    /// one taken into it is there once (`iron3d.dll:0x100603cb`-`0x1006058d`).
    #[test]
    fn a_load_files_with_each_clan_what_it_holds_standing() {
        const TOWER: u32 = 0x8010_0000;
        const WARBOT: u32 = 0x0100_8000;
        let mut p = Progress::new(&[], &[], []);
        let id = |n: u32| (0x8000_0000 | n) as i32;
        for n in 1..5 {
            p.place_building(id(n), 1, TOWER, Vec3::ZERO);
        }
        p.join(7, 1, WARBOT, Vec3::ZERO, 0.0);
        p.join(8, 1, WARBOT, Vec3::ZERO, 0.0);
        p.join(9, 0, WARBOT, Vec3::ZERO, 0.0);
        p.destroyed(id(1));
        p.walk(1);
        p.destroyed(id(2));
        p.destroyed(8);
        p.captured(id(3), 0);
        p.captured(9, 1);
        assert_eq!(p.lists[&1].len(), 7, "one lost, and six that name an id");
        p.file_standing_again();
        let ids = |clan: i64| p.lists[&clan].iter().map(|e| e.id).collect::<Vec<_>>();
        assert_eq!(ids(1), vec![id(4), 7, 9]);
        assert_eq!(ids(0), vec![id(3)]);
        assert!(p.on_list(1, 9) && !p.on_list(0, 9));
    }

    #[test]
    fn function_52_answers_a_buildings_clan_its_destroyed_word_or_error() {
        let mut p = Progress::new(&[], &[], []);
        let factory = 0x8000_0001_u32 as i32;
        p.place_building(factory, 2, 0x8000_0010, Vec3::ZERO);
        p.join(1, 0, 0x0102_0000, Vec3::ZERO, 0.0);
        assert_eq!((p.owner(factory), p.owner(1)), (2, 0));
        p.captured(factory, 0);
        assert_eq!(p.owner(factory), 0);
        p.destroyed(factory);
        assert_eq!(p.owner(factory), DESTROYED_OWNER);
        assert_eq!(p.owner(0x8000_0003_u32 as i32), NO_OBJECT);
        // A dead unit reads 65534 until it is deleted, and then nothing answers its id; a
        // building's shell is never deleted.
        p.destroyed(1);
        assert_eq!(p.owner(1), DESTROYED_OWNER);
        p.deleted(1);
        p.deleted(factory);
        assert_eq!((p.owner(1), p.owner(factory)), (NO_OBJECT, DESTROYED_OWNER));
    }

    #[test]
    fn function_34_counts_a_clans_own_units_and_buildings_of_exactly_one_type() {
        let mut p = Progress::new(&[], &[], []);
        let mine = 0x8000_0004_u32;
        p.place_building(0x8000_0009_u32 as i32, 0, mine, Vec3::ZERO);
        p.place_building(0x8000_000a_u32 as i32, 1, mine, Vec3::ZERO);
        p.place_building(0x8000_000b_u32 as i32, 0, 0x8000_0008, Vec3::ZERO);
        p.join(1, 0, 0x0102_0000, Vec3::ZERO, 0.0);
        assert_eq!(p.count_type(0, mine), 1);
        assert_eq!(p.count_type(0, 0x8000_0000), 0, "the type is compared whole");
        assert_eq!(p.count_type(0, 0x0102_0000), 1);
        assert!(p.knows(1) && p.knows(0x8000_000a_u32 as i32) && !p.knows(3));
    }

    fn square(id: u32, x0: f32, y0: f32, side: f32) -> Route {
        let points =
            vec![[x0, y0, 0.0], [x0 + side, y0, 0.0], [x0 + side, y0 + side, 0.0], [x0, y0 + side, 0.0]];
        Route { id, points }
    }

    #[test]
    fn the_crossing_test_holds_inside_points_and_counts_the_low_edges() {
        let r = square(0, 0.0, 0.0, 10.0);
        assert!(contains(&r.points, 5.0, 5.0));
        assert!(!contains(&r.points, 15.0, 5.0));
        assert!(!contains(&r.points, 5.0, -1.0));
        // An end at or above y and the other below: on the bottom edge's y both ends of
        // each side are at or above it, so nothing counts; on the top edge's the sides do.
        assert!(!contains(&r.points, 5.0, 0.0));
        assert!(contains(&r.points, 5.0, 10.0));
        // A concave outline: an L.
        let l = [
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 4.0, 0.0],
            [4.0, 4.0, 0.0],
            [4.0, 10.0, 0.0],
            [0.0, 10.0, 0.0],
        ];
        assert!(contains(&l, 2.0, 8.0) && contains(&l, 8.0, 2.0));
        assert!(!contains(&l, 8.0, 8.0));
        assert!(!contains(&[], 0.0, 0.0));
    }

    #[test]
    fn areal_i_is_the_route_with_id_i_and_a_report_moves_an_id_between_lists() {
        let routes = [square(1, 100.0, 0.0, 10.0), square(0, 0.0, 0.0, 10.0)];
        let mut a = Areals::new(&routes);
        a.report(7, Vec3::new(5.0, 5.0, 0.0));
        assert!(a.holds(0, 7) && !a.holds(1, 7));
        a.report(7, Vec3::new(105.0, 5.0, 0.0));
        assert!(!a.holds(0, 7) && a.holds(1, 7));
        assert!(!a.holds(2, 7) && !a.holds(-1, 7));
    }

    /// A dead unit reports no more and stays on the list it was last reported on, so function 32
    /// still finds it there, until its deletion reports it through slot 18 with no position
    /// (docs/34, "Who stands in a route").
    #[test]
    fn a_dead_unit_stays_in_its_route_until_it_is_deleted() {
        let mut p = Progress::new(&[square(0, 0.0, 0.0, 10.0)], &[], []);
        p.join(4, 3, 0x0108_0000, Vec3::new(-20.0, 5.0, 0.0), 0.0);
        p.takt(0.0, |_| Some(Vec3::new(5.0, 5.0, 0.0)));
        assert!(p.areals.holds(0, 4));
        p.destroyed(4);
        p.takt(100_000.0, |_| Some(Vec3::new(50.0, 50.0, 0.0)));
        assert!(p.areals.holds(0, 4), "dead, it neither reports nor leaves");
        p.deleted(4);
        assert!(!p.areals.holds(0, 4), "deleted, it leaves every list");
    }

    #[test]
    fn a_unit_reports_on_its_takt_only_once_it_has_moved_more_than_five() {
        let mut p = Progress::new(&[square(0, 0.0, 0.0, 10.0)], &[], []);
        p.join(1, 0, 0x0102_0000, Vec3::new(-2.0, 5.0, 0.0), 0.0);
        assert!(!p.areals.holds(0, 1));
        // Inside by 4 by |dx| + |dy|: not reported, however long it waits.
        p.takt(10_000.0, |_| Some(Vec3::new(2.0, 5.0, 0.0)));
        assert!(!p.areals.holds(0, 1));
        // A takt comes 1984 to 4916 ms after the last.
        let next = p.units[0].next_takt_ms;
        assert!((11_984.0..=14_916.0).contains(&next), "next {next}");
        p.takt(next - 1.0, |_| Some(Vec3::new(4.0, 5.0, 0.0)));
        assert!(!p.areals.holds(0, 1), "not yet due");
        p.takt(next, |_| Some(Vec3::new(4.0, 5.0, 0.0)));
        assert!(p.areals.holds(0, 1), "moved 6");
    }

    #[test]
    fn a_units_first_takt_runs_at_once_and_the_ones_after_it_are_two_to_five_seconds_apart() {
        let mut p = Progress::new(&[square(0, 0.0, 0.0, 10.0)], &[], []);
        p.join(1, 0, 0x0102_0000, Vec3::new(-20.0, 5.0, 0.0), 9_000.0);
        assert_eq!(p.units[0].next_takt_ms, 0.0, "the timer's word starts at 0");
        // The first takt runs however long after the unit joined, and reports the move.
        p.takt(9_000.0, |_| Some(Vec3::new(5.0, 5.0, 0.0)));
        assert!(p.areals.holds(0, 1), "the first takt reports");
        let mut at = 9_000.0;
        for _ in 0..200 {
            let next = p.units[0].next_takt_ms;
            let wait = next - at;
            assert!((1984.0..=4916.0).contains(&wait), "wait {wait}");
            at = next;
            p.takt(next, |_| Some(Vec3::new(5.0, 5.0, 0.0)));
        }
    }

    #[test]
    fn the_object_takts_rand8_is_the_crts_own_from_a_seed_of_one() {
        // `rand()` seeded 1 gives 41, 18467, 6334, 26500, ...; rand8 is each one's low byte.
        let mut p = Progress::new(&[], &[], []);
        let drawn: Vec<u8> = (0..4).map(|_| p.rand8()).collect();
        assert_eq!(drawn, vec![41u8, (18467 & 0xff) as u8, (6334 & 0xff) as u8, (26500 & 0xff) as u8]);
    }

    #[test]
    fn the_mission_handler_runs_at_once_then_every_two_seconds() {
        let mut p = Progress::new(&[], &[], []);
        assert!(p.mission_due(0.0));
        assert!(!p.mission_due(1999.0));
        assert!(p.mission_due(2000.0));
        assert!(!p.mission_due(3000.0));
    }

    #[test]
    fn robots_count_by_clan_and_mask_and_follow_deaths_and_captures() {
        let mut p = Progress::new(&[], &[], []);
        let robot = 0x0100_0000;
        p.join(1, 0, 0x0102_0000, Vec3::ZERO, 0.0);
        p.join(13, 3, 0x0108_0000, Vec3::ZERO, 0.0);
        p.join(8, 3, 0x0108_0000, Vec3::ZERO, 0.0);
        p.join(40, 3, 0x0000_0001, Vec3::ZERO, 0.0);
        assert_eq!((p.robots(0, robot), p.robots(3, robot)), (1, 2));
        p.captured(13, 0);
        p.destroyed(8);
        // The taker counts its capture at once; the clan that lost both goes on counting them
        // until its own takt walks its list.
        assert_eq!((p.robots(0, robot), p.robots(3, robot)), (2, 2));
        p.walk(0);
        assert_eq!((p.robots(0, robot), p.robots(3, robot)), (2, 2), "another clan's takt");
        p.walk(3);
        assert_eq!((p.robots(0, robot), p.robots(3, robot)), (2, 0));
    }

    #[test]
    fn a_clans_takt_marks_lost_what_is_gone_or_another_clans_and_never_shortens_its_list() {
        let robot = 0x0100_0000;
        let mut p = Progress::new(&[], &[], []);
        p.join(1, 0, 0x0102_0000, Vec3::ZERO, 0.0);
        p.join(5, 1, 0x0108_0000, Vec3::ZERO, 0.0);
        p.join(6, 1, 0x0108_0000, Vec3::ZERO, 0.0);
        p.join(7, 1, 0x0108_0000, Vec3::ZERO, 0.0);
        // A dead unit's owner word is 65534; a deleted one answers nothing; a captured one is
        // its taker's. The walk finds all three lost, and leaves the one still its own.
        p.destroyed(5);
        p.destroyed(6);
        p.deleted(6);
        p.captured(7, 0);
        p.walk(1);
        let lost = Entry::LOST;
        assert_eq!(p.lists[&1], vec![lost, lost, lost]);
        assert_eq!(p.robots(1, robot), 0);
        // Given back, the unit is filed again under a new entry, its old one staying lost.
        p.captured(7, 1);
        assert_eq!(p.lists[&1].len(), 4);
        assert_eq!(p.robots(1, robot), 1);
        // The taker's own entry still names it until the taker's takt.
        assert_eq!(p.robots(0, robot), 2);
        p.walk(0);
        assert_eq!(p.robots(0, robot), 1, "the hero alone");
    }

    #[test]
    fn a_building_given_back_before_the_takt_is_not_filed_twice() {
        let generator = 0x8000_0002;
        let id = 0x8000_0007_u32 as i32;
        let mut p = Progress::new(&[], &[], []);
        p.place_building(id, 2, generator, Vec3::ZERO);
        assert_eq!(p.filed(2, generator), 1);
        // Taken and taken back between two of clan 2's takts: clan 2's entry still names it,
        // so the return files nothing and steps nothing.
        p.captured(id, 0);
        p.captured(id, 2);
        assert_eq!((p.filed(0, generator), p.filed(2, generator)), (1, 1));
        assert_eq!(p.lists[&2].len(), 1);
        // Taken again, and clan 2's takt finds it lost before it comes back: a new entry, and
        // the count stepped.
        p.captured(id, 0);
        p.walk(2);
        assert_eq!(p.count_type(2, generator), 0);
        p.captured(id, 2);
        assert_eq!((p.filed(2, generator), p.lists[&2].len(), p.count_type(2, generator)), (2, 2, 1));
    }

    #[test]
    fn function_31_counts_the_buildings_on_the_clans_list_too() {
        // C01 Mission 04's base: the enemy's bunker, generator and factory, none of them a
        // robot, all of them `CLASS_BUILDING`. Its bonus objective waits for the count to
        // reach 0, so a clan that still holds a building is never done.
        let (robot, building) = (0x0100_0000, 0x8000_0000_u32 as i64);
        let mut p = Progress::new(&[], &[], []);
        p.place_building(0x8000_0006_u32 as i32, 1, 0x8001_0000, Vec3::ZERO);
        p.place_building(0x8000_0007_u32 as i32, 1, 0x8000_0002, Vec3::ZERO);
        p.place_building(0x8000_0008_u32 as i32, 1, 0x8000_0010, Vec3::ZERO);
        p.join(24, 1, 0x0108_0000, Vec3::ZERO, 0.0);
        assert_eq!((p.robots(1, building), p.robots(1, robot)), (3, 1));
        // Captured and destroyed buildings both leave their clan's count at its next takt, as
        // either way of taking the base completes the objective.
        p.captured(0x8000_0006_u32 as i32, 0);
        p.destroyed(0x8000_0007_u32 as i32);
        p.walk(1);
        assert_eq!((p.robots(1, building), p.robots(0, building)), (1, 1));
        p.destroyed(0x8000_0008_u32 as i32);
        assert_eq!(p.robots(1, building), 1, "until the takt");
        p.walk(1);
        assert_eq!(p.robots(1, building), 0);
    }

    #[test]
    fn a_clans_takt_comes_every_seven_seconds_and_its_clock_follows() {
        let mut t = ClanTakt::new(0, 1);
        assert!(t.due(0.0), "the first takt runs at once");
        assert_eq!(t.clock(), CLAN_TAKT_SECONDS);
        assert!(!t.due(CLAN_TAKT_MS - 1.0));
        // Every later takt comes 7000 to 7999 ms after the one before, and steps the clock a
        // flat 7 s however long it waited.
        let mut last = 0.0_f64;
        for step in 2..200_u32 {
            let mut now = last;
            while !t.due(now) {
                now += 1.0;
            }
            let wait = now - last;
            let window = CLAN_TAKT_MS..CLAN_TAKT_MS + f64::from(CLAN_TAKT_RANDOM_MS);
            assert!(window.contains(&wait), "takt {step} waited {wait} ms");
            assert_eq!(t.clock(), step * CLAN_TAKT_SECONDS);
            last = now;
        }
    }

    #[test]
    fn function_71_takes_the_enemy_of_a_type_with_the_least_held_against_it() {
        // C03 Mission 02's shape: the player's Small Bunker and two factories against the
        // enemy's own factory, which is of the same type but not an enemy's.
        let (bunker, plant) = (0x8001_0000, 0x8000_0010);
        let mut p = Progress::new(&[], &[], []);
        p.place_building(0x8000_0001_u32 as i32, 0, bunker, Vec3::new(381.9, 1199.1, 0.0));
        p.place_building(0x8000_0003_u32 as i32, 0, plant, Vec3::new(508.9, 1390.9, 0.0));
        p.place_building(0x8000_0005_u32 as i32, 0, plant, Vec3::new(20.0, 20.0, 0.0));
        p.place_building(0x8000_0009_u32 as i32, 2, plant, Vec3::new(1213.5, 175.1, 0.0));
        // Two of the player's warbots stand by its first factory and one of the clan's own by
        // its second, which counts for nothing: the strength is what is held against us.
        p.join(6, 0, 0x0100_8000, Vec3::new(520.0, 1400.0, 0.0), 0.0);
        p.join(7, 0, 0x0100_8000, Vec3::new(560.0, 1380.0, 0.0), 0.0);
        p.join(9, 2, 0x0100_8000, Vec3::new(40.0, 30.0, 0.0), 0.0);
        let hostile = |clan: i64| clan == 0;
        assert_eq!(
            p.enemy_of_type(hostile, bunker, 100.0),
            Some((0x8000_0001_u32 as i32, 0.0)),
            "the bunker is the only one of its type an enemy holds, and stands alone"
        );
        assert_eq!(
            p.enemy_of_type(hostile, plant, 100.0),
            Some((0x8000_0005_u32 as i32, 0.0)),
            "of the two factories the player holds, the one nothing guards"
        );
        assert_eq!(p.enemy_of_type(hostile, 0x8000_0002, 100.0), None, "no enemy generator");
        // Its own factory is never a candidate, and a destroyed bunker leaves the map.
        assert_eq!(
            p.enemy_of_type(|clan| clan == 2, plant, 100.0).map(|(id, _)| id),
            Some(0x8000_0009_u32 as i32)
        );
        p.destroyed(0x8000_0001_u32 as i32);
        assert_eq!(p.enemy_of_type(hostile, bunker, 100.0), None);
    }

    #[test]
    fn a_strength_is_the_guns_plus_a_fifth_over_the_hit_points() {
        // `ai.dll:0x1000fc70`: 7362 hit points and no gun are worth 0.0589.
        assert!((strength(0.0, 7362.0) - 0.058_896).abs() < 1e-6);
        // The 0.8 is a fifth of the way to a gun total of 4: an unarmed machine is not nothing.
        assert!((strength(4.0, 7362.0) / strength(0.0, 7362.0) - 6.0).abs() < 1e-5);
        assert_eq!(strength(0.0, 0.0), 0.0, "a wreck with no life left holds nothing");
    }

    #[test]
    fn a_gun_is_worth_its_rounds_damage_over_its_magazine_times_the_rounds_left() {
        // `Behavior.dll:0x1001ccb0`. `41mtrk1`'s two guns throw 500 a round from clips of 60,
        // and the game's own figure for the pair is 999.99994: the division comes first.
        assert_eq!(gun_worth(500.0, 60, 60) + gun_worth(500.0, 60, 60), 999.999_94);
        assert_eq!(gun_worth(500.0, 60, 30), 249.999_98, "half the clip shot off");
        assert_eq!(gun_worth(500.0, 60, 0), 0.0, "and all of it");
        // An unlimited gun's −1 is read unsigned on both sides, so it counts one round whole.
        assert_eq!(gun_worth(235.0, -1, -1), 235.0);
        assert_eq!(gun_worth(235.0, 0, 0), 0.0, "a magazine of 0 is passed over");
    }

    #[test]
    fn hit_points_are_the_life_over_what_the_armour_keeps_plus_the_shield() {
        // `Control.dll:0x100138b0`, on the game's own figure for `speed_c1`: 1,314 points of
        // nodes under an armour that keeps 0.7389 of a small hit, and a 1,500-point shield
        // behind a deflector of six 0.7s.
        let kept = 1314.0 / (8078.25 - 6300.0);
        assert!((hit_points(1314.0, Some(kept), 6.0 * 0.7 * 1500.0) - 8078.25).abs() < 1e-2);
        assert_eq!(hit_points(1314.0, None, 0.0), 1314.0, "no armour and no shield: the nodes' own");
        assert_eq!(hit_points(1314.0, Some(0.0), 6300.0), f32::MAX, "an armour that keeps nothing");
    }

    /// A place is held by the units about it and by no building (`ai.dll:0x100061ab`).
    #[test]
    fn a_priced_unit_holds_its_strength_an_unpriced_one_holds_itself_and_a_building_holds_nothing() {
        let bunker = 0x8000_0001_u32 as i32;
        let mut p = Progress::new(&[], &[], []);
        p.place_building(bunker, 0, 0x8001_0000, Vec3::ZERO);
        let hostile = |clan: i64| clan == 0;
        assert_eq!(p.strength_near(hostile, 0.0, 0.0, 100.0), 0.0, "a bunker nobody stands by");
        p.join(6, 0, 0x0100_8000, Vec3::new(10.0, 0.0, 0.0), 0.0);
        p.join(7, 0, 0x0100_8000, Vec3::new(20.0, 0.0, 0.0), 0.0);
        assert_eq!(p.strength_near(hostile, 0.0, 0.0, 100.0), 2.0, "two units, neither priced");
        // A large bunker sums 66010 hit points and the hero 7362; unarmed, that is 0.528 and
        // 0.0589 ([23-economy.md] has neither, these are the `.ndp` sums docs/15 measures).
        p.set_strength(bunker, strength(0.0, 66010.0));
        p.set_strength(6, strength(0.0, 7362.0));
        p.set_strength(7, strength(0.0, 7362.0));
        let held = p.strength_near(hostile, 0.0, 0.0, 100.0);
        assert!((held - 2.0 * strength(0.0, 7362.0)).abs() < 1e-6, "{held}");
        // Out of the circle it holds nothing, and a destroyed object holds nothing either.
        assert_eq!(p.strength_near(hostile, 400.0, 0.0, 100.0), 0.0);
        p.destroyed(6);
        let left = p.strength_near(hostile, 0.0, 0.0, 100.0);
        assert!((left - strength(0.0, 7362.0)).abs() < 1e-6, "{left}");
    }

    #[test]
    fn a_message_plays_once_then_only_says_it_is_in_the_history() {
        let mut p = Progress::new(&[], &[], [11, 14]);
        assert_eq!(p.call(MESSAGE_INFO, 11), vec![Notice::Message { id: 11, first: true }]);
        assert_eq!(p.call(MESSAGE_INFO, 11), vec![Notice::Message { id: 11, first: false }]);
        assert!(p.call(MESSAGE_INFO, 99).is_empty(), "no such message");
    }

    #[test]
    fn the_mission_is_won_when_the_last_primary_objective_completes() {
        let mut p = Progress::new(&[], &[false, false, true], []);
        assert_eq!(p.call(OBJECTIVE_COMPLETE, 1), vec![Notice::ObjectiveComplete { index: 1 }]);
        assert_eq!(p.call(OBJECTIVE_COMPLETE, 1), vec![], "already complete");
        assert_eq!(p.outcome, None);
        // The bonus objective, exempt, never holds it back.
        assert_eq!(
            p.call(OBJECTIVE_COMPLETE, 0),
            vec![Notice::ObjectiveComplete { index: 0 }, Notice::MissionComplete]
        );
        assert_eq!(p.outcome, Some(true));
        // The test follows every call, but a repeated outcome does nothing.
        assert_eq!(p.call(OBJECTIVE_COMPLETE, 0), vec![]);
        assert_eq!(p.call(SYSTEM_MESSAGE, MISSION_COMPLETE), vec![]);
        // A win is final here, and by the game's own rule a failure after it replaces it, and a
        // win after that replaces the failure.
        assert!(p.over());
        assert_eq!(p.call(SYSTEM_MESSAGE, MISSION_FAILED), vec![]);
        assert_eq!(p.outcome, Some(true));
        p.win_is_final = false;
        assert!(!p.over());
        assert_eq!(p.call(SYSTEM_MESSAGE, MISSION_FAILED), vec![Notice::MissionFailed]);
        assert_eq!(p.call(SYSTEM_MESSAGE, MISSION_FAILED), vec![]);
        assert_eq!(p.outcome, Some(false));
        assert_eq!(p.call(OBJECTIVE_COMPLETE, 9), vec![Notice::MissionComplete]);
        assert_eq!(p.outcome, Some(true));
    }

    /// `c3m2p` uncompletes its generators objective when the count falls from three and
    /// completes it again when it comes back, and the let's play's Part 6 shows *"Objective is
    /// completed"* a second time (59:17).
    #[test]
    fn progress_reopens_an_objective_without_a_word_and_a_failed_one_stays_failed() {
        let mut p = Progress::new(&[], &[false, false], []);
        assert_eq!(p.call(OBJECTIVE_COMPLETE, 0), vec![Notice::ObjectiveComplete { index: 0 }]);
        assert_eq!(p.call(OBJECTIVE_PROGRESS, 0), vec![], "reopened, silently");
        assert_eq!(p.objectives[0].state, OPEN);
        assert_eq!(
            p.call(OBJECTIVE_COMPLETE, 0),
            vec![Notice::ObjectiveComplete { index: 0 }],
            "and shown again"
        );
        // A failure shows once and holds against a completion; progress reopens it too.
        assert_eq!(p.call(OBJECTIVE_FAILED, 1), vec![Notice::ObjectiveFailed { index: 1 }]);
        assert_eq!(p.call(OBJECTIVE_FAILED, 1), vec![]);
        assert_eq!(p.call(OBJECTIVE_COMPLETE, 1), vec![]);
        assert_eq!(p.objectives[1].state, FAILED);
        p.call(OBJECTIVE_PROGRESS, 1);
        assert_eq!(
            p.call(OBJECTIVE_COMPLETE, 1),
            vec![Notice::ObjectiveComplete { index: 1 }, Notice::MissionComplete]
        );
        // Past the list nothing changes.
        assert_eq!(p.call(OBJECTIVE_PROGRESS, 7), vec![]);
    }
}
