//! What a unit does with its orders: the task each order starts, the engagement that
//! pulls a unit into a fight between orders, the fire control that picks what its guns
//! point at, and when an AI gun fires. See `docs/31-packages/`, "What each package
//! does", "Between orders", "The fire control" and "The attack, tick by tick", and
//! `docs/29-weapons/`, "How the AI fires".

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::economy::ModuleRand;
use crate::orders::{self, Order, Target};

/// Follow me's radius: 20, unless the order's parameter lies strictly between 20 and 30
/// (`Behavior.dll:0x1002adab`).
pub const FOLLOW_RADIUS: f32 = 20.0;
/// A follower picks a new place once the leader is this much past the radius across the
/// ground, or this much past it above or below (`0x1002aed7`).
pub const FOLLOW_SLACK: f32 = 20.0;
pub const FOLLOW_SLACK_UP: f32 = 10.0;
/// It tries this many random spots in the square ±radius about the leader, this far above
/// the leader (`0x1002b067`).
pub const FOLLOW_TRIES: usize = 77;
pub const FOLLOW_LIFT: f32 = 5.0;
/// The follow task's two timers, (fixed, random) ms, as its constructor sets them
/// (`0x10033cf9`-`0x10033d1d`): how often it measures the way to its leader while its walker is
/// busy, and how long it keeps to a spot it has picked.
pub const FOLLOW_MEASURE_MS: (f64, f64) = (5000.0, 1000.0);
pub const FOLLOW_PICK_MS: (f64, f64) = (7000.0, 2000.0);
/// The engagement: a contact scores nothing beyond this (`0x10001010`), and a task whose
/// interrupt priority is below the bar is not pulled off (`0x100179c0`).
pub const ENGAGE_RANGE: f32 = 500.0;
pub const ENGAGE_BAR: f32 = 0.3;
/// Seek and destroy looks this far for an enemy (`0x100306f0`).
pub const SEEK_RANGE: f32 = 3000.0;
/// The warrior, builder and transport types a search hunts (`0x100e000`).
pub const HUNTED_TYPES: u32 = 0x0100_e000;
/// A search's rescans, (fixed, random) ms: capture, and the other modes (`0x100301b2`).
pub const CAPTURE_RESCAN_MS: (f64, f64) = (3000.0, 3000.0);
pub const SEARCH_RESCAN_MS: (f64, f64) = (15_000.0, 15_000.0);
/// Roaming tries this many points at least this far inside the map (`0x10030ed2`).
pub const ROAM_TRIES: usize = 150;
pub const ROAM_INSET: f32 = 100.0;
/// A capture with nothing to take retreats from the hostile robots within this of it, across
/// the ground (`0x10030c0a`, the 300 at `0x10059a88`), trying the distances from the first by the
/// step to under the last along the way away (`0x10030c7e`-`0x10030d18`).
pub const RETREAT_RANGE: f32 = 300.0;
pub const RETREAT_STEPS: (i32, i32, i32) = (50, 3, 300);
/// A capture skips bridges and main teleports (`0x10030859`).
pub const BRIDGE: u32 = 0x8000_1000;
pub const MAIN_TELEPORT: u32 = 0x8000_0200;
/// A capture's plan takes a generator at half its distance (`0x100308ac`).
pub const GENERATOR: u32 = 0x8000_0002;
/// The mine's, which a builder goes straight to the site of (`0x10028ff4`).
pub const MINE: u32 = 0x8000_0004;
/// The largest size class that may capture (`0x100301a9`), and the bit a building's logic id
/// and a capture's type mask carry.
pub const CAPTURE_SIZE_MAX: u8 = 2;
pub const BUILDING_BIT: u32 = 0x8000_0000;
/// The bit that makes a search by type one for minerals (`0x10030169`), whatever else the type
/// holds, and how near its lode across the ground it finds it (`0x10030535`).
pub const LODE_BIT: u32 = 0x1000_0000;
pub const LODE_FOUND_WITHIN: f32 = 10.0;
/// The attack (`0x10027580`): the band short of the target, the reach aside, the distance across
/// the ground to the target itself under which a pick fights (`0x10027841`-`0x10027897`), its
/// speeds while fighting, and its timers (fixed, random) ms.
pub const ATTACK_SHORT: (f32, f32) = (50.0, 50.0);
pub const ATTACK_ASIDE: f32 = 80.0;
pub const ATTACK_MAX_FIRE_DISTANCE: f32 = 200.0;
pub const ATTACK_SPEED: (f32, f32) = (0.7, 0.3);
pub const ATTACK_TIMER_MS: (f64, f64) = (8000.0, 8000.0);
/// An animal's attack timers (`0x10027091`-`0x100270c0`): fighting 5 s and up to 5 more, nearing
/// `Attack_Nearing_ChangeTrajectory`'s 4 and 4, not doubled as every other unit's are, ms.
pub const ATTACK_ANIMAL_FIGHTING_MS: (f64, f64) = (5000.0, 5000.0);
pub const ATTACK_ANIMAL_NEARING_MS: (f64, f64) = (4000.0, 4000.0);
/// The share of an animal's picks that take its target's own place for the point
/// (`0x100281c8`-`0x100281f4`).
pub const ATTACK_ANIMAL_STRAIGHT: f32 = 0.3;
/// A building target's points lie this far inside its sphere (`0x10027580`).
pub const ATTACK_BUILDING_INSIDE: (f32, f32) = (20.0, 5.0);
/// The attack's tries at a point.
pub const ATTACK_TRIES: usize = 77;
/// An attacker of a building picks its next point this near the last across the ground, if it has
/// not stopped before (`0x1002748b`-`0x100274df`).
pub const ATTACK_BUILDING_REACHED: f32 = 5.0;
/// An attacker goes right up to a unit it has fought for this long (`0x10027322`-`0x10027410`),
/// unless its last shot fell in that time: to the first of so many points its walker takes, up to so
/// far from its target on each axis, at its own speed.
pub const CLOSE_IN_AFTER_MS: f64 = 10_000.0;
pub const CLOSE_IN_TRIES: usize = 25;
pub const CLOSE_IN_REACH: f32 = 27.5;
/// Where an attacker goes that has been firing on the building its target stood in, once the target
/// is out of it (`0x10028036`-`0x10028116`): the first of so many points about the target its walker
/// takes, twice its own sphere's radius off and up to so far more.
pub const FLUSHED_TRIES: usize = 50;
pub const FLUSHED_REACH: f32 = 100.0;
/// `BUILDING_RUINE`: a unit standing in one takes up no attack on a unit outside it
/// (`0x1002718f`-`0x100271fa`).
pub const RUIN: u32 = 0x8000_2000;
/// The escape's rings of tries (`0x1002ba50`): so many points within so far of the unit along
/// each axis, each inside the map by the roaming inset and on a usable areal.
pub const LEAVE_RINGS: [(usize, f32); 4] = [(400, 150.0), (300, 300.0), (200, 400.0), (200, 1000.0)];
/// An escape from a building tries this many points, each this far beyond the building's
/// construction sphere and up to the second figure more (`0x1002c05f`-`0x1002c075`).
pub const LEAVE_OUT_TRIES: usize = 200;
pub const LEAVE_OUT: (f32, f32) = (20.0, 50.0);
/// The fight module's two bars (`0x10024e7a`–`0x10024ec5`), and the live forward top speed,
/// m/s, from which a machine that cannot fly takes the high one ([`fire_bar`]).
pub const FIRE_BAR_LOW: f32 = 0.45;
pub const FIRE_BAR_HIGH: f32 = 0.85;
pub const FIRE_BAR_SPEED: f32 = 0.5;

/// How squarely an animal's body must face its target for its gun to fire: the cosine of the
/// angle across the ground between its forward axis and the line to the target's origin, over
/// this (`0x10024f3f`), so within 31.8°. It is all an animal is asked: no score, no bar and no
/// free fire (`0x10024edf`).
pub const ANIMAL_AIM: f32 = 0.85;

/// The bar a gun's score must pass outside free fire (`0x10024e7a`–`0x10024ec5`): the low one
/// for a unit whose chassis can fly; otherwise the high one while its live forward top speed
/// (`MBehaviour+0x614`) is not below [`FIRE_BAR_SPEED`] or its Type carries the building bit,
/// and the low one when it is slower. So a building takes the high one, and a fixed tower,
/// authored at 0.2 m/s, or a machine shot down to a crawl, the low one.
pub fn fire_bar(flyer: bool, forward_top_speed: f32, type_word: u32) -> f32 {
    if flyer {
        FIRE_BAR_LOW
    } else if forward_top_speed >= FIRE_BAR_SPEED || type_word & BUILDING_BIT != 0 {
        FIRE_BAR_HIGH
    } else {
        FIRE_BAR_LOW
    }
}
/// The parameter of the escape a guard gives itself from the building it has captured
/// (`0x1002da85`), which the escape does not read (`0x1002ba10`).
pub const GUARD_LEAVE_PARAMETER: i32 = 100;
/// The base priority's limit, which a stopped unit hands the attack it takes up: this far
/// from where it stood (`0x1000193e`).
pub const STOP_LIMIT: f32 = 1000.0;
/// The patrol's compiled defaults (`Behavior.dll:0x10016250`): a place's speed figure and
/// radius, a building's radius and a unit's, and each kind's loop delays, (fixed, random) s.
/// A building's speed figure, 80, and a unit's, 1.0, both hold the walker at full speed.
pub const PATROL_PLACE_SPEED: f32 = 0.8;
pub const PATROL_PLACE_RADIUS: f32 = 60.0;
pub const PATROL_BUILDING_RADIUS: f32 = 30.0;
pub const PATROL_UNIT_RADIUS: f32 = 60.0;
pub const PATROL_PLACE_DELAY_S: (f64, f64) = (20.0, 10.0);
pub const PATROL_BUILDING_DELAY_S: (f64, f64) = (60.0, 60.0);
pub const PATROL_UNIT_DELAY_S: (f64, f64) = (5.0, 10.0);
/// A loop's points: a place's 15 and a unit's 3, and a 16-bit random % 5 more
/// (`0x1002de5f`, `0x1002e246`); each tried this many times inside the map less the
/// roaming inset, the last try kept (`0x1002df68`).
pub const PATROL_PLACE_POINTS: usize = 15;
pub const PATROL_UNIT_POINTS: usize = 3;
pub const PATROL_EXTRA_POINTS: u32 = 5;
pub const PATROL_TRIES: usize = 350;
/// The limit a patrol hands the attack it lets through, past its radius (jump table
/// `0x1002d374`): about a place, a building, a unit, and a unit's for a call for help as
/// radius × 1.3 + 78.
pub const PATROL_PLACE_LIMIT: f32 = 60.0;
pub const PATROL_BUILDING_LIMIT: f32 = 80.0;
pub const PATROL_UNIT_LIMIT: f32 = 60.0;
pub const PATROL_HELP_SCALE: f32 = 1.3;
pub const PATROL_HELP_LIMIT: f32 = 78.0;
/// A unit guard scores a contact by its distance from the unit × this (`0x10059968`).
pub const PATROL_UNIT_SHARE: f32 = 0.7;
/// The interrupt gate's pause between interrupts of any reason, (fixed, random) ms
/// (`0x1000388e`): it restarts each time the gate reaches it.
pub const INTERRUPT_PAUSE_MS: (f64, f64) = (2000.0, 3000.0);
/// An attack scores a contact by `1000 / (d + 10)` across the ground, nothing from this far
/// (`0x10026cd0`), and one an interrupt made turns to a contact it sees only for this many
/// times its own target's score (`0x10026bcf`), to a firer for any more.
pub const ATTACK_SWITCH_SCORE: f32 = 1000.0;
pub const ATTACK_SWITCH_RANGE: f32 = 700.0;
pub const ATTACK_SWITCH_BAR: f32 = 1.2;
/// A follower answers an engagement and a retaliation with a limit of `2 × radius + 20` about
/// its leader (`0x1002acd0`).
pub const FOLLOW_LIMIT_SLACK: f32 = 20.0;
/// Who a call for help goes out to (`Behavior.dll:0x1000c260`): each unit of the victim's clan
/// whose Type has no bit but these (`0x1000c27d`), strictly within this of it in three dimensions
/// (`0x10059630`).
pub const HELP_TYPES: u32 = 0x0100_8000;
pub const HELP_RANGE: f32 = 400.0;
/// A migrating animal's answer to a hit (`0x1002c640`), by where it and the firer stand
/// against its pasture, across the ground: the attack's time, s, and its circle past the outer
/// radius about the pasture's centre, `None` for no circle.
pub const MIGRATE_AWAY: (f64, Option<f32>) = (10.0, None);
pub const MIGRATE_FIRER_OUTSIDE: (f64, Option<f32>) = (20.0, Some(20.0));
pub const MIGRATE_FIRER_ON_PASTURE: (f64, Option<f32>) = (25.0, Some(80.0));
pub const MIGRATE_FIRER_INSIDE: (f64, Option<f32>) = (35.0, Some(100.0));
/// A migrating animal's answer to an engagement (`0x1002c6c9`), when it stands inside the outer
/// radius and the contact within it: the attack's time, s, and its circle past the outer
/// radius, for a contact inside the inner radius and for one on the rest of the pasture.
pub const MIGRATE_ENGAGE_INSIDE: (f64, f32) = (20.0, 80.0);
pub const MIGRATE_ENGAGE_ON_PASTURE: (f64, f32) = (10.0, 20.0);
/// The migrate task's own timers, (fixed, random) ms (`0x1002c9d0`): the long one, after which
/// it asks for its clan's pasture again, and the short one an idle animal waits at its point.
pub const MIGRATE_LONG_MS: (f64, f64) = (60_000.0, 120_000.0);
pub const MIGRATE_SHORT_MS: (f64, f64) = (5_000.0, 10_000.0);
/// A point's two offsets from the pasture's centre, each a random share of the inner radius
/// held to at least this (`0x100597e8`), both positive; and how many points it tries before
/// the walker takes one (`0x1002cc92`).
pub const MIGRATE_POINT_FLOOR: f32 = 0.2;
pub const MIGRATE_TRIES: usize = 50;
/// A clan's pasture timer (`ArealMap.dll:0x10022230`, the words 937 and 1875 at
/// `Behavior.dll:0x1002ab37`, `0x1002ab3d`, × 64 ms): (fixed, random) ms.
pub const PASTURE_TIMER_MS: (f64, f64) = (59_968.0, 120_000.0);

/// The go task's `Go_SpeedPercent`, and how near its place it is over (`0x1002b670`).
pub const GO_SPEED: f32 = 1.0;
pub const GO_ARRIVED: f32 = 30.0;
/// The patrol a go to a place leaves behind when it was the unit's only order: its radius
/// (`0x96`, `Behavior.dll:0x1002b8b0`).
pub const GO_PATROL_RADIUS: i32 = 150;
/// `Build_SpeedPercent` and `Transport_SpeedPercent` (`Behavior.dll:0x10016250`).
pub const BUILD_SPEED: f32 = 1.0;
pub const TRANSPORT_SPEED: f32 = 1.0;
/// `Building_Cost`: a builder holding this much ore sets off for its site, whatever the building
/// costs (`0x10029047`), and one holding less loads at a mine or a storage holding more than
/// [`ORE_SOURCE_COSTS`] times it (`0x100291d7`).
pub const BUILDING_COST: f32 = 100.0;
pub const ORE_SOURCE_COSTS: f32 = 1.5;
/// A transport turned away from a full storage walks aside at a quarter of its top speed, a
/// compiled 0.25 rather than `Transport_SpeedPercent` (`0x1003232a`, the float at `0x10059aa4`).
pub const TRANSPORT_ASIDE_SPEED: f32 = 0.25;

/// A refit (`M_Task_Reload`, docs/27, "What sends a bot to a dock"): it waits at its dock
/// until life, charge and ammunition are all over 98% (`0x1002ed3b`, the float at `0x10059aa0`).
pub const REFIT_FULL: f32 = 0.98;
/// How long a refit waits at its dock before it picks again and walks there again, unfilled
/// (`0x1002edae`, the 10 at `0x10059144`), and how long its walk off may run before, still on a
/// building, it draws another (`0x1002f038`, the 20 at `0x1005960c`).
pub const REFIT_WAIT_MS: f64 = 10_000.0;
pub const REFIT_LEAVE_WAIT_MS: f64 = 20_000.0;
/// Where a refitted unit walks off to (`0x1002ee9b`-`0x1002efcb`): the first of 100 points in the
/// square of half-width 100 about it the walker takes, then of 100 in one of half-width 300.
pub const REFIT_LEAVE: [(f32, usize); 2] = [(100.0, 100), (300.0, 100)];
/// What sends a bot to a dock on its own (`0x10017d50`, docs/27): it needs service
/// (`0x1001c700`, below), its charge is under half (`0x1001cbe0`), or more than 80% of its guns
/// are under 20% of their magazine (`0x1001ca40`), a gun that takes no clip counting as full.
///
/// It needs service with its life under half, under 90% for a building; with its running gear's
/// mean life under 0.6; with a turret or a gun under 0.2 of its own life; or with a turret, an
/// engine, a radar or a builder's beam under 0.3 of its own.
pub const SERVICE_LIFE: f32 = 0.5;
pub const SERVICE_BUILDING_LIFE: f32 = 0.9;
pub const SERVICE_GEAR: f32 = 0.6;
pub const SERVICE_GUN_LIFE: f32 = 0.2;
pub const SERVICE_DEVICE_LIFE: f32 = 0.3;
pub const SERVICE_CHARGE: f32 = 0.5;
pub const SERVICE_GUNS: f32 = 0.8;
pub const SERVICE_MAGAZINE: f32 = 0.2;
/// A capture answers 0 for a refit to a unit that needs no service and has its charge under half
/// and over this (`0x10030000`).
pub const CAPTURE_REFIT_CHARGE: f32 = 0.3;
/// The AI's repair decision (`0x10017c70`, docs/26, "What the AI does with the switch"): the
/// life it switches the repair system on below and off above, and the charge it needs to
/// switch on and falls back off at. The two lives are `Decision_RepairOn` and
/// `Decision_RepairOff` as every behaviour holds them: the difficulty block's compiled
/// defaults (`Behavior.dll:0x10019b90`), since nothing in the install names a `diff_*` profile
/// for the loader to replace them with (docs/26, "The difficulty ratio"). Nothing is over a
/// whole life, so the second never lets go: a unit's repair system stays on until its charge
/// falls away or a task starts.
pub const REPAIR_ON: f32 = 0.5;
pub const REPAIR_OFF: f32 = 1.0;
pub const REPAIR_CHARGE_ON: f32 = 0.3;
pub const REPAIR_CHARGE_OFF: f32 = 0.1;
/// When the AI camouflages its unit (`0x10017e70`, docs/25, "When the AI wears it"): a hostile
/// on its radar's list, none of them within [`CAMOUFLAGE_CLEAR`] across the ground (`0x10017f49`,
/// the float at `0x10059784`), and [`CAMOUFLAGE_QUIET_MS`] gone since its fire control last let
/// a gun fire (`0x10017fb8`).
pub const CAMOUFLAGE_CLEAR: f32 = 150.0;
pub const CAMOUFLAGE_QUIET_MS: f64 = 10_000.0;
/// The unit takt's timer and, asked as it runs out, the refit's and the engagement check's
/// (`+0x938` and `+0x958`, their words 7 and 7, 15 and 15, `0x100039ae`, `0x10003a05`), each in
/// units of 64 ms: the fixed part, and the random share over it.
pub const UNIT_TAKT: u32 = 7;
pub const UNIT_CHECK: u32 = 15;
/// The fire control's own timer between two picks of a target (`+0x39c`, its words 31 and 15,
/// `0x10023eee`, `0x10023ef4`), in the same units: 1.98 s and up to 0.96 more.
pub const FIRE_PICK: u32 = 31;
pub const FIRE_PICK_SHARE: u32 = 15;
const TIMER_UNIT_MS: f64 = 64.0;

/// Where an upgrade (`M_Task_Upgrade`, docs/32, "Upgrading a building") walks to, about the
/// building's construction sphere and across the ground (`0x100338a0`): a builder already
/// further out than the first of [`UPGRADE_HERE`] past the sphere and nearer than the second
/// stays where it is (the 20 and 70 at `0x1005960c`, `0x10059aa8`); otherwise it tries up to
/// [`UPGRADE_TRIES`] points, each at a random bearing over [`UPGRADE_TURN`] radians and
/// [`UPGRADE_RING`]`.0` plus up to [`UPGRADE_RING`]`.1` past the sphere (the 30 and 35 at
/// `0x10059768`, `0x10059a70`), and walks to the first its walker takes.
pub const UPGRADE_HERE: (f32, f32) = (20.0, 70.0);
pub const UPGRADE_RING: (f32, f32) = (30.0, 35.0);
pub const UPGRADE_TRIES: usize = 100;
/// The bearing's span, two turns (the float at `0x10059a4c`, 4 × 3.141598).
pub const UPGRADE_TURN: f32 = 12.566_392;

/// How far an upgrade has got (`+0x5c`, `0x100332e0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpgradeState {
    /// GoToBuild: walking to the point beside the building.
    Going,
    /// Standing beside it, for the play to start the sphere.
    Arrived,
    /// Waiting while the play walks the building up its scheme.
    Working,
}

/// Where a build task stands (`+0x5c`, `0x10028b80`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum BuildState {
    /// 0: given, and yet to choose between the site and a trip for ore (`0x10028ff0`).
    Start,
    /// 1, GoToStorage: walking to the ore place of its clan's mine or storage `holder`, by logic
    /// id (`+0x58`).
    ToOre { holder: i32 },
    /// 2, OreOnBoard: loading there until it holds the building's cost. `since_ms`: its last takt
    /// (`+0x50`).
    Loading { holder: i32, since_ms: f64 },
    /// 3, GoToBuild: walking to the site.
    Going,
    /// 4, Wait: at the site; the building is made on the takt after.
    Arrived,
}

/// What a hit has a unit ask its interrupt gate for (`0x100179c0`), by reason.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Ask {
    /// Reason 1, message `0x19` (`0x10018060`): an attack on the unit that fired, by logic id.
    Firer(i32),
    /// Reason 5, message `0x12d` (`0x10018030`): an attack on the hostile nearest the place where
    /// a unit of its clan was hit.
    Help(Vec3),
}

/// What the behaviour sees of another object.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub id: i32,
    pub position: Vec3,
    /// Its sphere's radius.
    pub radius: f32,
    pub type_word: u32,
    pub building: bool,
    /// Of the unit's own clan, and hostile to it (`0x1000d460`).
    pub own: bool,
    pub hostile: bool,
    /// On the unit's own radar list now (docs/25, "What the AI does with it"). A search
    /// looks over the clan's areal map, which lists whatever stands in an areal a unit's
    /// report has reached; only what the unit's own radar holds may be engaged or fired on.
    pub sensed: bool,
    /// What an engagement weighs it by; a building, which none takes up, is left at nothing.
    pub worth: Worth,
    /// The building a unit stands on or in, where that has a hall way.
    pub footing: Option<Footing>,
}

/// Where a unit stands on a building, as an attacker asks (`Behavior.dll:0x10028330`, which fills
/// the record `0x10014bd0` fills for the unit's own machine): the building its placement hangs on, by
/// logic id, and where the vertex of that building's hall way stands that is nearest it on the node
/// it is on (`MHallWay` slot 27), none where that node has no vertex.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footing {
    pub building: i32,
    pub vertex: Option<Vec3>,
}

/// The three figures of the clan areal map's record of an object that an engagement weighs a
/// contact by (`ArealMap.dll:0x10006e40`; docs/15, "What a strength is").
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Worth {
    /// The hit points it has left and those it would have whole, properties 38 and 54.
    pub left: f32,
    pub whole: f32,
    /// What its guns do a second, the damage of one round a shot (device query 6).
    pub rate: f32,
}

impl Worth {
    /// The score of a contact `d` off across the ground (`Behavior.dll:0x10001010`): 1 for an
    /// untouched one and towards 2 as it is shot apart, times how much gun a whole one brings,
    /// over the distance. So of two as far off the wounded and the well armed come first.
    pub fn score(&self, d: f32) -> f32 {
        let wounds = 2.0 - (self.left + 1.0) / (self.whole + 1.0);
        wounds * (self.rate * self.whole + 10.0) / (d + 10.0)
    }
}

/// A contact the fire control may take up: on the unit's radar list, hostile, and not a
/// building, which the radar module never lists (docs/25, "What the AI does with it").
fn engageable(s: &Seen) -> bool {
    s.sensed && s.hostile && !s.building
}

/// What an attack scores a contact `d` off ([`ATTACK_SWITCH_SCORE`]).
fn attack_score(d: f32) -> f32 {
    if d < ATTACK_SWITCH_RANGE { ATTACK_SWITCH_SCORE / (d + 10.0) } else { 0.0 }
}

/// The places of a building a capturer goes to (docs/31, "The capture, tick by tick"), in the
/// world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Places {
    pub id: i32,
    /// Standing, its construction sphere done (variable `0x202` not above 0).
    pub complete: bool,
    /// Its hall way's pod vertex (`0x40`), carried through its node.
    pub pod: Option<Vec3>,
    /// Its contour's vertices a flyer may land at (variable `0x203`, on areals whose flag word
    /// is not 0).
    pub contour: Vec<Vec3>,
}

/// A dock a refit may go to (docs/27, "Which dock a refit picks"), in the world: a hall-way
/// vertex that charges, repairs and rearms who stands in it. The world hands a unit one for
/// each Outpost, factory and generator of its clan or an ally's (`Behavior.dll:0x100156b0`),
/// that building's first ground-level dock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dock {
    /// The building's logic id.
    pub id: i32,
    /// Which of that building's places, as the world lists them.
    pub index: usize,
    /// Where it stands, its vertex carried into the world through its node.
    pub at: Vec3,
    /// Ground level (`0x10000000`): a place 10 across and 12 high, outside the building. The
    /// pick takes no other (`0x10023ccd`).
    pub ground_level: bool,
    /// The place's own cylinder about its vertex (`0x100184f0`): how far across, how far above
    /// and how far below a unit's origin may stand and still be in it.
    pub radius: f32,
    pub height: f32,
    pub below: f32,
    /// Of the unit's own clan, not an ally's: the walk to a dock ends at once at another clan's
    /// building, an ally's too (`0x1002ebe5`).
    pub own: bool,
    /// On a damaged node of more than one stage: the walk to it ends (`0x1002ec88`), and a
    /// flyer's second pick passes it over (`0x1002f31e`).
    pub damaged: bool,
    /// What the walker's own search costs to reach it from where the unit stands, the score the
    /// pick takes the least of (`0x100364a0`); `None` where it finds no way, or was not asked.
    pub reach: Option<f32>,
    /// For a flyer, the corner of the building's contour nearest it across the ground, where
    /// the second pick sends it before it walks in (`0x1002e960`).
    pub corner: Option<Vec3>,
}

impl Dock {
    /// Whether a unit whose origin is `at` stands in the place (`0x10018310`, docs/27, "Who
    /// stands in a place"), which is what the dock charges and what a refit waits in.
    pub fn holds(&self, at: Vec3) -> bool {
        let dz = at.z - self.at.z;
        (-self.below..=self.height).contains(&dz) && at.truncate().distance(self.at.truncate()) <= self.radius
    }
}

/// What a unit's own systems report to its behaviour: the life fraction over its whole control
/// system (property `0x31`); whether its running gear, a turret, a gun or a device is worn
/// enough to want service ([`crate::combat::Target::worn`]); its batteries' fill; the share of
/// its guns that are not under [`SERVICE_MAGAZINE`] of their magazine, which is all a refit asks
/// of its ammunition; and whether more than [`SERVICE_GUNS`] of them are (`0x1001ca40`). See
/// docs/27, "What sends a bot to a dock".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Condition {
    pub life: f32,
    pub worn: bool,
    pub charge: f32,
    pub ammo: f32,
    pub guns_dry: bool,
}

impl Default for Condition {
    fn default() -> Self {
        Self { life: 1.0, worn: false, charge: 1.0, ammo: 1.0, guns_dry: false }
    }
}

/// The AI's repair decision (`0x10017c70`, docs/26, "What the AI does with the switch"): the
/// repair system last switched `on` is switched on while the object needs service or its life
/// is under [`REPAIR_ON`], provided its charge is over [`REPAIR_CHARGE_ON`]; and off once it
/// needs none and its life is over [`REPAIR_OFF`], or whenever its charge falls under
/// [`REPAIR_CHARGE_OFF`]. A `building` needs service under 90% of its life.
pub fn repair_switch(on: bool, c: &Condition, building: bool) -> bool {
    let needs = c.needs_service(building);
    let mut on = on;
    if (needs || c.life < REPAIR_ON) && c.charge > REPAIR_CHARGE_ON {
        on = true;
    }
    if (!needs && c.life > REPAIR_OFF) || c.charge < REPAIR_CHARGE_OFF {
        on = false;
    }
    on
}

impl Condition {
    /// Whether the object needs service (`0x1001c700`), which is what switches its repair on:
    /// its life under half, or a building's under 90%, or something on it worn. Its charge and
    /// its ammunition are not asked.
    pub fn needs_service(&self, building: bool) -> bool {
        let bar = if building { SERVICE_BUILDING_LIFE } else { SERVICE_LIFE };
        self.life < bar || self.worn
    }

    /// Whether a unit wants a dock (`0x10017d50`): it needs service, its charge is under half, or
    /// its guns are mostly dry.
    pub fn wants_dock(&self) -> bool {
        self.needs_service(false) || self.charge < SERVICE_CHARGE || self.guns_dry
    }

    /// Whether a refit is over: life, charge and ammunition each over 98% (`0x1002ed3b`, a figure
    /// at 0.98 or under keeping it), the ammunition's the share of guns with a fifth of their
    /// magazine or more.
    pub fn refitted(&self) -> bool {
        self.life > REFIT_FULL && self.charge > REFIT_FULL && self.ammo > REFIT_FULL
    }
}

/// Whether a point lies on a usable areal, one a walker may be sent to (docs/24, "The global
/// path"; docs/31, "Where a search looks").
#[derive(Clone, Copy)]
pub struct Usable<'a>(pub &'a dyn Fn(f32, f32) -> bool);

fn anywhere(_: f32, _: f32) -> bool {
    true
}

impl Usable<'_> {
    /// Every point, as on a map with no areal map.
    pub const ANYWHERE: Usable<'static> = Usable(&anywhere);

    pub fn at(&self, p: Vec3) -> bool {
        (self.0)(p.x, p.y)
    }
}

impl std::fmt::Debug for Usable<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Usable")
    }
}

/// A mineral lode (`data.tma`'s trailer record, docs/31, "Mineral lodes").
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lode {
    pub position: Vec3,
    /// Already found, by whichever clan: the minerals search skips it.
    pub found: bool,
}

/// The ore a build goes by (docs/32, "Building a building"); all nothing for a unit that is not
/// building.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BuildOre {
    /// What the builder holds, below zero while it owes, and what its building costs.
    pub held: f32,
    pub cost: f32,
    /// What the mine or storage its task has picked holds, and whether it is still its clan's;
    /// `None` with none picked or the one picked gone.
    pub holder: Option<(f32, bool)>,
    /// The one to pick now, by logic id, and its ore place: the nearest of its clan's with more
    /// than [`ORE_SOURCE_COSTS`] times [`BUILDING_COST`].
    pub source: Option<(i32, Vec3)>,
}

/// What a takt has to go on.
#[derive(Clone, Copy, Debug)]
pub struct Senses<'a> {
    pub now_ms: f64,
    pub position: Vec3,
    /// Every live object but the unit, the clan's areal map being whole from its first
    /// tick (docs/31, "Where a search looks").
    pub seen: &'a [Seen],
    /// The buildings' places, for a capture; empty when the unit runs none.
    pub places: &'a [Places],
    /// The map's lodes, all of them, whatever the unit's clan has seen (docs/31, "Where a search
    /// looks").
    pub lodes: &'a [Lode],
    /// A builder's ore and where there is more, for a build.
    pub ore: BuildOre,
    /// Every dock a refit of this unit may pick, for a refit (docs/27, "Which dock a refit
    /// picks"), each weighed by its reach where the takt may pick one.
    pub docks: &'a [Dock],
    /// The building the unit stands on, by logic id: the object its placement hangs on, as the
    /// takt's record carries it at `+0x30` (`Behavior.dll:0x10014d00`). Only there does a task let
    /// its guns fire freely ([`Takt::fire_freely`]).
    pub on_building: Option<i32>,
    /// What its own systems report: what a refit waits for, and what sends it to a dock.
    pub condition: Condition,
    /// The unit's size class (`+0x30`, variable `0x201`), its own sphere's radius, and whether its
    /// chassis has `CanFly`.
    pub size_class: u8,
    pub radius: f32,
    pub flyer: bool,
    /// The map's extent in x and y.
    pub bounds: ([f32; 2], [f32; 2]),
    /// Where on the map a unit may be sent.
    pub usable: Usable<'a>,
    /// What the walker's `SetTarget` takes for a go to a point (`Behavior.dll:0x1003bad0`), which
    /// a refitted unit's walk off asks of each point it draws: an areal under it, a walkable one
    /// but for a flyer, a flyer counted at no building's vertex going straight, and anything else
    /// only once the global search finds its way there from where the unit counts itself
    /// (`0x1003bfdf`).
    pub takes: Usable<'a>,
    pub has_weapon: bool,
    /// Whether its builder's beam is whole: its first class-30 component's node has life left
    /// (`Behavior.dll:0x10029420`). A unit without one has none.
    pub has_beam: bool,
    /// It can move, as the factory that makes every interrupt's task asks (`0x10034510`): its
    /// live forward top speed is at least 0.5 and its behaviour's flag `0x800` is set. A gun
    /// tower has neither, so it takes up no fight, hit, call or refit and fires as it stands.
    pub mobile: bool,
    /// Whether the walker has nothing left to follow.
    pub walker_idle: bool,
    /// Whether it is on the last leg of its walk: no place left to cut into points, and fewer than
    /// two points left to pass (`0x1003ddc0`, `0x1003ddb0`).
    pub running_out: bool,
    /// The last walk asked for was one its walker takes nowhere (`MWalker::SetTarget` answering
    /// 0 with the walker not walking out, its `+0x164`).
    pub walk_refused: bool,
    /// Its walker's place is a vertex of a building's hall way (`MBehaviour` `+0x140` not −1).
    pub on_way: bool,
    /// A neutral clan's unit never engages on its own.
    pub neutral: bool,
    /// A building: it runs its fire control and no unit takt, so it takes up no engagement
    /// and its tasks do not move it (docs/31, "Which objects run a behaviour").
    pub building: bool,
    /// An animal: it takes up no engagement unless it migrates (`0x10017a1e`), and its default
    /// order is migrate.
    pub animal: bool,
    /// Where a migrating animal asks for its clan's pasture.
    pub pastures: Pastures<'a>,
    /// A building's construction sphere, which an upgrade's point is drawn about.
    pub spheres: Spheres<'a>,
    pub clearing: Clearing<'a>,
    /// The contours, by logic id, of the buildings its patrols draw a loop about
    /// ([`Behaviour::guards_about`]) and of the one its attack is kept out of
    /// ([`Behaviour::kept_out_of`]).
    pub rings: &'a [(i32, Vec<Vec3>)],
    /// What stands between the unit and its attack's target.
    pub between: Between<'a>,
}

/// What a line from the unit's own place meets on its way to the place of the object of a logic id,
/// those two left out (`IWorld` slot 12, `Behavior.dll:0x10027bc8`): the landscape, a building, a
/// tree or a stone. `None` where it meets nothing, and otherwise whether what it met lets it by, as a
/// tree's leaves do a line under 20 m (`0x10027bf5`-`0x10027c36`).
#[derive(Clone, Copy)]
pub struct Between<'a>(pub &'a dyn Fn(i32) -> Option<bool>);

fn open(_: i32) -> Option<bool> {
    None
}

impl Between<'_> {
    pub const NOTHING: Between<'static> = Between(&open);
}

impl std::fmt::Debug for Between<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Between")
    }
}

/// A building's construction sphere in the world, by logic id, as `IBuilding` slot 15 answers
/// it asked with 2 (`Terrain.dll:0x1005c540`, `CBuilding::GetConstructionSphere`).
#[derive(Clone, Copy)]
pub struct Spheres<'a>(pub &'a dyn Fn(i32) -> Option<(Vec3, f32)>);

fn no_sphere(_: i32) -> Option<(Vec3, f32)> {
    None
}

impl Spheres<'_> {
    /// No building answers: each is taken by its own sphere.
    pub const NONE: Spheres<'static> = Spheres(&no_sphere);

    /// Building `id`'s construction sphere, or with none its own, `seen`'s.
    pub fn of(&self, seen: &Seen) -> (Vec3, f32) {
        (self.0)(seen.id).unwrap_or((seen.position, seen.radius))
    }
}

impl std::fmt::Debug for Spheres<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Spheres")
    }
}

/// Whether a building, by logic id, is clearing its ground as an escape from it asks: its variable
/// `0x205` reads 1 or `0x309`, the codes of a new building's and of an upgrade's clearing, or,
/// asked by a flyer, its `0x20c` reads 1, its construction sphere running.
#[derive(Clone, Copy)]
pub struct Clearing<'a>(pub &'a dyn Fn(i32) -> bool);

fn not_clearing(_: i32) -> bool {
    false
}

impl Clearing<'_> {
    pub const NONE: Clearing<'static> = Clearing(&not_clearing);
}

impl std::fmt::Debug for Clearing<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Clearing")
    }
}

/// A nature clan's zone an animal grazes in (docs/31, "Migrate: an animal's pasture").
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pasture {
    pub centre: Vec3,
    pub inner: f32,
    pub outer: f32,
}

/// The pasture the unit's clan grazes, as the system areal map answers a migrating animal
/// that asks for it (slot 47, `ArealMap.dll:0x10022230`). Asking may pick a new one, so the
/// task asks only when the game's does: as it starts and when its long timer runs out.
#[derive(Clone, Copy)]
pub struct Pastures<'a>(pub &'a dyn Fn() -> Option<Pasture>);

fn no_pasture() -> Option<Pasture> {
    None
}

impl Pastures<'_> {
    /// A clan with no zones, as every clan but a nature clan's is (docs/31).
    pub const NONE: Pastures<'static> = Pastures(&no_pasture);

    pub fn ask(&self) -> Option<Pasture> {
        (self.0)()
    }
}

impl std::fmt::Debug for Pastures<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Pastures")
    }
}

/// A clan's current pasture, as the system areal map keeps it (slot 47,
/// `ArealMap.dll:0x10022230`): it answers the same zone until the clan's timer runs out, then
/// picks one of the clan's zones at random — possibly the same again — and starts the timer
/// again; the first question picks at once. With no zones it answers none ("*** Migration Place
/// Error: Clan … has no MigrationAreals").
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ClanPasture {
    pub current: Option<usize>,
    pub until_ms: f64,
}

impl ClanPasture {
    /// The zone, of `count`, the clan grazes when asked at `now_ms`; `random` gives 0..1.
    ///
    /// STAND-IN: docs/31-packages/evidence/reactions.md#migrate-an-animals-pasture -- the areal
    /// map's `rand()` is not the play's: the pick and the timer's share take the random handed in.
    pub fn ask(&mut self, count: usize, now_ms: f64, mut random: impl FnMut() -> f32) -> Option<usize> {
        if count == 0 {
            return None;
        }
        if self.current.is_none() || now_ms >= self.until_ms {
            self.until_ms = now_ms + PASTURE_TIMER_MS.0 + PASTURE_TIMER_MS.1 * f64::from(random());
            self.current = Some(((random() * count as f32) as usize).min(count - 1));
        }
        self.current
    }
}

impl Senses<'_> {
    fn find(&self, id: i32) -> Option<&Seen> {
        self.seen.iter().find(|s| s.id == id)
    }

    /// The dock a refit goes to (`0x10023b60`), of those the world lists, by its reach: the least of what the walker's own search costs to reach each, the first listed
    /// winning a tie, and none the search finds no way to (`0x10023d98`-`0x10023dcc`, a cost
    /// under −0.7 passed over). The unit's size class is handed to the list and read by nothing
    /// (`0x10023cc6`): every unit, tiny or large, goes to a ground-level dock.
    pub fn dock(&self) -> Option<&Dock> {
        let mut best: Option<&Dock> = None;
        for d in self.docks {
            let Some(reach) = d.reach else { continue };
            if best.and_then(|b| b.reach).is_none_or(|b| reach < b) {
                best = Some(d);
            }
        }
        best
    }

    /// A flyer's second pick, once the first finds none (slot 15, `0x1002f1c0`): the dock
    /// nearest it across the ground, of one on no damaged node.
    pub fn dock_near(&self) -> Option<&Dock> {
        let across = |d: &Dock| d.at.truncate().distance(self.position.truncate());
        self.docks.iter().filter(|d| !d.damaged).min_by(|a, b| across(a).total_cmp(&across(b)))
    }

    /// The hostile warrior, builder or transport nearest `place` across the ground, strictly
    /// within [`SEEK_RANGE`] of it (`0x10001120`): what the clan's areal map holds, whatever the
    /// unit's own radar does. A hero, an HQ, an animal and a building are never it.
    fn hostile_near(&self, place: Vec3) -> Option<&Seen> {
        let off = |s: &Seen| s.position.truncate().distance(place.truncate());
        self.seen
            .iter()
            .filter(|s| s.hostile && !s.building && s.type_word & !HUNTED_TYPES == 0)
            .filter(|s| off(s) < SEEK_RANGE)
            .min_by(|a, b| off(a).total_cmp(&off(b)))
    }

    /// Whether the unit starts an attack on `target` from where it stands (`0x1002718f`-`0x100271fa`):
    /// one standing in a ruin starts one on a unit only where that stands in the same ruin.
    fn starts_on(&self, target: &Seen) -> bool {
        let ruin = self.on_building.filter(|&b| self.find(b).is_some_and(|b| b.type_word == RUIN));
        target.building || ruin.is_none_or(|b| target.footing.is_some_and(|f| f.building == b))
    }

    /// How far off `s` is across the ground, as every score measures it (`0x10020f70`).
    fn across(&self, s: &Seen) -> f32 {
        s.position.truncate().distance(self.position.truncate())
    }

    fn nearest(&self, pick: impl Fn(&Seen) -> bool, within: f32) -> Option<&Seen> {
        self.seen
            .iter()
            .filter(|s| pick(s) && s.position.distance(self.position) <= within)
            .min_by(|a, b| a.position.distance(self.position).total_cmp(&b.position.distance(self.position)))
    }
}

/// What a search looks for.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Search {
    /// Seek and destroy: the nearest hostile warrior, builder or transport.
    Enemies,
    /// Search and capture: the nearest building of the mask not the unit's own.
    Capture(u32),
    /// Capture building: one building, by logic id; done once it is the unit's clan's.
    Building(i32),
    /// Search minerals: the nearest lode of the map not yet found, by its number, once one is
    /// picked (`+0x70`); done once the unit stands by it.
    Minerals(Option<usize>),
}

/// What a patrol guards (slot 3, `0x1002d520`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Guarded {
    /// A place, `TARGET_BY_PLACE`, with its z as given.
    Place(Vec3),
    /// A building, by a logic id with bit 31.
    Building(i32),
    /// A unit, by any other logic id: of the patroller's own clan only.
    Unit(i32),
}

/// A task's limit (`+0x2c`, tested by slot 9, `0x10001660`): past `radius` from its centre,
/// in three dimensions, or past its time, the task is ended. A radius of 0 limits nothing.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Limit {
    pub centre: Limited,
    pub radius: f32,
    /// When it runs out, ms, stamped as the task starts.
    pub until_ms: Option<f64>,
}

/// Where a limit is measured from: a place, or a unit by logic id.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Limited {
    Place(Vec3),
    Unit(i32),
}

impl Limit {
    /// Whether a unit at `at` is past the limit; a named unit that is gone tests nothing.
    fn passed(&self, at: Vec3, senses: &Senses) -> bool {
        let centre = match self.centre {
            Limited::Place(p) => Some(p),
            Limited::Unit(id) => senses.find(id).map(|s| s.position),
        };
        (self.radius > 0.0 && centre.is_some_and(|c| at.distance(c) > self.radius))
            || self.until_ms.is_some_and(|t| senses.now_ms >= t)
    }

    /// Two limits taken together, the tighter of each winning.
    fn merged(self, other: Option<Limit>) -> Limit {
        let Some(other) = other else { return self };
        let radius = match (self.radius > 0.0, other.radius > 0.0) {
            (true, true) if other.radius < self.radius => other,
            (false, true) => other,
            _ => self,
        };
        let until_ms = match (self.until_ms, other.until_ms) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        Limit { until_ms, ..radius }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Task {
    /// No order: the unit stands, and engages on its own.
    Stop,
    /// Standby: clears the walker every takt, and is pulled into nothing.
    StayGround,
    /// Shutdown (order 19, vtable `0x10059eec`): its takt clears the walker and asks the fire
    /// control for nothing, and its priority is 0 for every reason (`0x10031b10`).
    Shutdown,
    /// Migrate (order 15, vtable `0x10059aac`), an animal's default order: it grazes its clan's
    /// pasture (`+0x60`), walking to a point on it and on to another once it has stood 5 to 15
    /// s, and asks for the pasture again when its long timer (`+0x58`) runs out. `short_ms` is
    /// the short timer (`+0x64`); `started` whether slot 6 has run, which it does again when an
    /// attack over it ends.
    Migrate { pasture: Option<Pasture>, long_ms: f64, short_ms: f64, started: bool },
    /// Patrol (order 4, vtable `0x10059d38`): a loop of points about what it guards, walked
    /// in turn and drawn afresh on its timer. `next_loop_ms` is `None` until the task
    /// starts, or starts again once an attack over it is dropped.
    Patrol { guarded: Guarded, radius: f32, speed: f32, index: usize, next_loop_ms: Option<f64> },
    /// Follow (order 22, vtable `0x10059dfc`): `measure_ms` is when it next measures with its
    /// walker busy (`+0x60`), `pick_ms` when it may next pick a spot (`+0x68`), and `refused` how
    /// many spots its walker has refused since one was last to be picked.
    Follow { leader: i32, radius: f32, measure_ms: f64, pick_ms: f64, refused: usize },
    /// Search (order 5, vtable `0x10059cf8`): `building` is the one picked (`+0x6c`),
    /// `landing` the landing flag (`+0x7c`, set once a flyer is to walk in), `next_ms` the
    /// rescan timer (`+0x74`) and `started` whether slot 6 has run.
    Search { search: Search, next_ms: f64, building: Option<i32>, landing: bool, started: bool },
    /// Refit (order 8, `M_Task_Reload`, vtable `0x10059be0`, which `ORDER_ROBOT_REPARE` builds
    /// too): a trip to a dock, a wait there until life, charge and ammunition are all over 98%,
    /// and a walk off. `dock` is the one picked at its start (`+0x64`), by building and index,
    /// `None` until it has started; `state` how far it has got (`+0x58`) and `since_ms` when it
    /// got there (the timer `+0x5c`).
    Reload { dock: Option<(i32, usize)>, state: Refit, since_ms: f64 },
    Attack {
        target: Option<i32>,
        fighting: bool,
        next_ms: f64,
        /// The limit the task beneath handed it, if any.
        limit: Option<Limit>,
        /// Given as an order (`+0x54` 1), which no interrupt switches.
        ordered: bool,
    },
    /// The escape (`ORDER_ROBOT_LEAVE`): off a building to open ground, ending when the
    /// walker has nothing left to do; its priority is 0 for every reason (`0x1002b9f0`). With a
    /// building's id for its target it is away from that building.
    Leave { from: Option<i32>, goal: Option<Vec3> },
    /// Route (order 2, vtable `0x10059e74`): to a place at `Go_SpeedPercent`, over within 30
    /// of it once the walker stops; interrupted only by reasons 3 and 4 (`0x1002b390`).
    Go { goal: Vec3, walking: bool },
    /// Build (order 7, `M_Task_Build`, vtable `0x10059c60`): to the site's origin, where the
    /// play makes the building of `type_word` at the placement `site` (x, y, z, turn).
    Build { type_word: u32, site: [f32; 4], state: BuildState },
    /// Upgrade (order 24, `M_Task_Upgrade`, vtable `0x10059c20`): a trip to a building of the
    /// unit's own clan, which the play then walks one step up its scheme (docs/32, "Upgrading a
    /// building"). The task holds the building by logic id, the point beside it the walker was
    /// sent to, and how far it has got; the play takes it up once it has arrived and ends it
    /// when the new building's sphere stops.
    Upgrade { building: i32, state: UpgradeState, goal: Option<Vec3> },
    /// Transport minerals (order 6, `M_Task_Transport`, vtable `0x10059ca8`): the play picks
    /// the mine and the storage and hands the task each place to walk to; the task tells it
    /// when it has arrived (docs/32, "Transporting ore"). `place`: the building the goal is a
    /// place of, by logic id (`0x10032f30`); with none the walk is the step aside from a full
    /// storage, at [`TRANSPORT_ASIDE_SPEED`].
    Transport { goal: Option<Vec3>, place: Option<i32>, going: bool, arrived: bool },
}

/// How far a refit has got (`M_Task_Reload`'s `+0x58`, its takt's jump table at `0x1002f1a4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refit {
    /// 1: walking to the dock (`0x1002ebad`).
    Walking,
    /// 2: at the dock, waiting to be full (`0x1002edab`).
    Docked,
    /// 3: walking off (`0x1002f010`).
    Leaving,
    /// 4: a flyer on its way to the corner of the building's contour (`0x1002eae8`).
    Landing,
}

impl Task {
    /// A refit not yet started.
    pub fn reload() -> Task {
        Task::Reload { dock: None, state: Refit::Walking, since_ms: 0.0 }
    }

    /// The interrupt priority for a refit, reason 3 (docs/31, "Between orders"): the base's,
    /// which lets one through while a dock is reachable (`0x100018a0`), except that a capture
    /// answers 0 to a unit that wants charge alone and still has over 0.3 of it (`0x10030000`),
    /// that a task that neither moves nor fights answers 0, and that an upgrade takes the base's
    /// until it has begun and answers 0 after (`0x10033200`).
    ///
    /// The capture's gate was meant to hold a unit that needs service too, down to 0.2 of its life,
    /// but it asks the charge only of one that does not, and else weighs what lay on the stack: the
    /// task's own address, which as a float is as good as 0 (docs/31, "What each task answers").
    fn refit_priority(&self, condition: Condition) -> f32 {
        match self {
            Task::StayGround | Task::Shutdown | Task::Leave { .. } | Task::Reload { .. } => 0.0,
            // One begun lets nothing through (`0x10033200`-`0x10033229`).
            Task::Upgrade { state, .. } if *state != UpgradeState::Going => 0.0,
            Task::Search { search: Search::Capture(_) | Search::Building(_), .. } => {
                let kept = !condition.needs_service(false)
                    && condition.charge < SERVICE_CHARGE
                    && condition.charge > CAPTURE_REFIT_CHARGE;
                if kept { 0.0 } else { 1.0 }
            }
            _ => 1.0,
        }
    }

    /// A search not yet started.
    pub fn search(search: Search) -> Task {
        Task::Search { search, next_ms: 0.0, building: None, landing: false, started: false }
    }

    /// Migrate not yet started: an animal's default order (docs/31, "Between orders").
    pub fn migrate() -> Task {
        Task::Migrate { pasture: None, long_ms: 0.0, short_ms: 0.0, started: false }
    }

    /// The task an order builds (the dispatcher's `INSERT_ORDER_REPLACE`).
    pub fn from_order(order: &Order) -> Task {
        Self::try_from_order(order).unwrap_or(Task::Stop)
    }

    /// The task an order builds, or `None` where its task refuses the target, as a patrol
    /// of anything but a place, a building or a unit does ("*** Task_Patrol has incorrect
    /// target").
    pub fn try_from_order(order: &Order) -> Option<Task> {
        Some(match (order.code, order.target) {
            (orders::SHUTDOWN, _) => Task::Shutdown,
            (orders::PATROL, target) => {
                // The radius is the kind's default unless the parameter is neither 0 nor −1.
                let p = order.parameter;
                let radius = |default: f32| if p == 0 || p == -1 { default } else { p as f32 };
                let (guarded, radius, speed) = match target {
                    Target::Place(at) => (
                        Guarded::Place(Vec3::from_array(at)),
                        radius(PATROL_PLACE_RADIUS),
                        PATROL_PLACE_SPEED,
                    ),
                    Target::LogicId(id) if id < 0 => {
                        (Guarded::Building(id), radius(PATROL_BUILDING_RADIUS), 1.0)
                    }
                    Target::LogicId(id) => (Guarded::Unit(id), radius(PATROL_UNIT_RADIUS), 1.0),
                    _ => return None,
                };
                Task::Patrol { guarded, radius, speed, index: 0, next_loop_ms: None }
            }
            (orders::STAYGROUND, _) => Task::StayGround,
            (orders::FOLLOW, Target::LogicId(leader)) => {
                let p = order.parameter as f32;
                let radius = if p > 20.0 && p < 30.0 { p } else { FOLLOW_RADIUS };
                Task::Follow { leader, radius, measure_ms: 0.0, pick_ms: 0.0, refused: 0 }
            }
            (orders::SEARCH, Target::TypeMask(mask)) if mask & LODE_BIT != 0 => {
                Task::search(Search::Minerals(None))
            }
            (orders::SEARCH, Target::TypeMask(mask)) => Task::search(Search::Capture(mask)),
            // A script's `ORDER_ROBOT_CAPTURE` builds the same search on one building (docs/31,
            // "The orders").
            (orders::SEARCH | orders::CAPTURE, Target::LogicId(id)) => Task::search(Search::Building(id)),
            (orders::SEARCH, _) => Task::search(Search::Enemies),
            (orders::RELOAD | orders::REPARE, _) => Task::reload(),
            (orders::LEAVE, Target::LogicId(id)) => Task::Leave { from: Some(id), goal: None },
            (orders::LEAVE, _) => Task::Leave { from: None, goal: None },
            (orders::ATTACK, Target::LogicId(id)) => {
                Task::Attack { target: Some(id), fighting: false, next_ms: 0.0, limit: None, ordered: true }
            }
            // With no target it takes the nearest as it starts, and one on a place is a go
            // (`0x10026f5c`, `0x10033dab`).
            (orders::ATTACK, Target::NotDefined | Target::Any) => {
                Task::Attack { target: None, fighting: false, next_ms: 0.0, limit: None, ordered: true }
            }
            (orders::GO | orders::ATTACK, Target::Place(at)) => {
                Task::Go { goal: Vec3::from_array(at), walking: false }
            }
            (orders::GO, _) => return None,
            // A `0x202` place becomes an unturned placement at it (`SetTarget`, `0x100285f0`).
            (orders::BUILD, Target::Placement(site)) => {
                Task::Build { type_word: order.parameter as u32, site, state: BuildState::Start }
            }
            (orders::BUILD, Target::Place([x, y, z])) => Task::Build {
                type_word: order.parameter as u32,
                site: [x, y, z, 0.0],
                state: BuildState::Start,
            },
            (orders::BUILD, _) => return None,
            // The upgrade takes a building of the unit's own clan by logic id (`0x100332e0`);
            // the play refuses one it cannot walk up its scheme before the order is given.
            (orders::UPGRADE, Target::LogicId(id)) => {
                Task::Upgrade { building: id, state: UpgradeState::Going, goal: None }
            }
            (orders::UPGRADE, _) => return None,
            // The transport ignores its target (`0x10031f70`).
            (orders::TRANSPORT, _) => {
                Task::Transport { goal: None, place: None, going: false, arrived: false }
            }
            _ => Task::Stop,
        })
    }
}

/// What the fire control points the guns at (`Behavior.dll:0x10023ff0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FireMode {
    None,
    /// Mode 1: the object it was given.
    Fixed(i32),
    /// Mode 2: the hostile contact nearest the unit, within 500.
    Nearest,
}

/// What the walker is told.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Walk {
    Keep,
    /// Its queues emptied: the machine holds.
    Clear,
    /// To a place, at a share of the unit's speed. A flyer's points are raised over what lies
    /// under them: the place's word `+0x14` is 0, which every task's walk but two builds
    /// (`Behavior.dll:0x1003a726`, docs/24, "A flyer's walk points").
    To(Vec3, f32),
    /// To a place at its own height, at a share of the unit's speed: the word `+0x14` is 1, and
    /// a flyer's points run along the straight line to it (`0x1003a6bc`-`0x1003a722`). Follow
    /// builds its spot so (`0x1002affc`).
    Level(Vec3, f32),
    /// Into the building of logic id `.0` to its pod at `.1`, at a share of the unit's speed
    /// (`MakeInsideDest`, `0x10001270`): the play routes the walk through its hall way.
    Inside(i32, Vec3, f32),
}

/// What a takt asks of the unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Takt {
    pub walk: Walk,
    /// The fire control's target, by logic id.
    pub target: Option<i32>,
    /// A go, attack or search task of a unit that stands on a building: every gun fires on its
    /// timer whatever its aim (`0x10024e58`). In the open the same task's guns wait for their
    /// score as any other's do (`0x10024de5`).
    pub fire_freely: bool,
}

/// What the running attack keeps besides its task, all of it set back as any task starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Assault {
    /// When it began to fight a unit it had been nearing (`+0x78`), or last went right up to it; 0
    /// while it nears one, or attacks a building.
    since_ms: f64,
    /// The building its target stood in at its last pick, by logic id (`+0x5c`).
    inside: Option<i32>,
    /// Its guns are on that building and not on its target (`+0x60`).
    besieging: bool,
    /// What it has asked its walker, which answers by the next takt.
    asked: Asked,
    /// Its walker's goal about a building it attacks (`+0xb8`).
    goal: Option<Vec3>,
    /// The speed its last pick asked for.
    speed: f32,
}

/// What an attack on a unit in a building has asked its walker for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum Asked {
    #[default]
    Nothing,
    /// The way in to its target.
    In,
    /// Nothing: an animal goes into no building (`0x10027a35`).
    Barred,
    /// A corner of the building's contour.
    Corner,
}

/// A unit's tasks, the last the one running, and its random source.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Behaviour {
    pub tasks: Vec<Task>,
    pub fire: FireMode,
    /// The running patrol's loop of points (`+0xa4`).
    pub patrol_loop: Vec<Vec3>,
    /// What the hits since its last takt have it ask for at the next, in the order they came:
    /// the first the gate lets through restarts its pause, which refuses the rest.
    pub asked: Vec<Ask>,
    /// When the interrupt gate next lets one through (`+0x5e0`).
    pub interrupt_ms: f64,
    /// What the AI's device manager last sent the unit's repair systems (`+0xaf`, `0x10019a80`):
    /// on, from its repair decision (`0x10017c70`), or off, from the decision or from any task's
    /// start (`0x10034930`). Asked for the same again it sends nothing, so what switched a system
    /// off since -- the wreck's burn (`Control.dll:0x10012c4e`), the player's key -- stands until
    /// it sends something else ([`Behaviour::take_repair`]).
    pub repair: bool,
    /// What was sent since the unit last took it ([`Behaviour::take_repair`]).
    repair_sent: Option<bool>,
    /// What it last had the device manager send the detection shields (`+0xae`, `0x10019a10`):
    /// their camouflage on (`0x1000`) or off (`0x2000`). Asked again it sends nothing, so what
    /// turned a shield's camouflage off since -- its own want of power, or the player -- stands.
    pub camouflage: bool,
    /// What was sent since the unit last took it ([`Behaviour::take_camouflage`]).
    camouflage_sent: Option<bool>,
    /// When its fire control last let a gun fire (`+0xb4`, `0x10025009`), 0 before the first.
    pub fired_ms: f64,
    /// When the unit takt and its check are next due (`+0x938`, `+0x958`), and the stream their
    /// shares are drawn from.
    takt_ms: f64,
    check_ms: f64,
    timers: ModuleRand,
    /// The fire control's target (`+0x3ac`), when it next picks one (`+0x39c`), and the stream its
    /// waits are drawn from ([`Behaviour::pick`]).
    #[serde(default)]
    picked: Option<i32>,
    #[serde(default)]
    pick_ms: f64,
    #[serde(default)]
    picks: ModuleRand,
    /// A shutdown started since the unit was last asked ([`Behaviour::take_fight_reset`]).
    #[serde(default)]
    fight_reset: bool,
    /// A capture's last plan walked in, so a walk refused since is that one.
    walked_in: bool,
    /// What the running attack keeps.
    #[serde(default)]
    assault: Assault,
    /// The lode its search found since the unit was last asked ([`Behaviour::take_found`]), which
    /// it is as each takt ends, so no save holds one.
    #[serde(skip)]
    found: Option<usize>,
    /// The ore a build took aboard since the unit was last asked ([`Behaviour::take_loaded`]),
    /// kept as `found` is.
    #[serde(skip)]
    loaded: Option<(i32, f32)>,
    seed: u32,
}

impl Behaviour {
    pub fn new(seed: u32) -> Self {
        Self {
            tasks: vec![Task::Stop],
            fire: FireMode::Nearest,
            patrol_loop: Vec::new(),
            asked: Vec::new(),
            interrupt_ms: 0.0,
            repair: false,
            repair_sent: None,
            camouflage: false,
            camouflage_sent: None,
            fired_ms: 0.0,
            takt_ms: 0.0,
            check_ms: 0.0,
            timers: ModuleRand(seed | 1),
            picked: None,
            pick_ms: 0.0,
            picks: ModuleRand(seed.rotate_left(16) | 1),
            fight_reset: false,
            walked_in: false,
            assault: Assault::default(),
            found: None,
            loaded: None,
            seed: seed | 1,
        }
    }

    /// A hit on the unit, or on one of its clan that calls it: it asks for the attack at its next
    /// takt. Delivered even when the hit does no damage.
    pub fn ask(&mut self, ask: Ask) {
        self.asked.push(ask);
    }

    /// An ask gated as it arrives, whether or not the unit's takt runs: the two messages' handlers
    /// (slots 67 and 68, `0x100064b0` and `0x100065a0`) go to the gate at once, so on a unit its
    /// takt does not run -- one the player drives at auto-driver level 0 -- the gate's pause
    /// restarts now and the attack it lets through waits on the stack until the takt runs again
    /// (docs/40, "What the AI does at levels 1 and 2").
    pub fn ask_now(&mut self, ask: Ask, senses: &Senses) {
        match ask {
            Ask::Firer(firer) => self.retaliate(firer, senses),
            Ask::Help(place) => self.help(place, senses),
        }
    }

    /// STAND-IN: docs/31-packages/evidence/orders.md#what-each-package-does -- the behaviour draws on
    /// its module's `rand()`, never seeded and stepped from 66 places (`Behavior.dll:0x1004ce3c`);
    /// here a 32-bit xorshift. 0..1.
    pub fn random(&mut self) -> f32 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    fn timer(&mut self, now_ms: f64, (fixed, random): (f64, f64)) -> f64 {
        now_ms + fixed + random * f64::from(self.random())
    }

    /// An order given to replace every task: whether it is let in ([`Behaviour::admits`]). One its
    /// task refuses leaves the unit with nothing to do.
    pub fn order(&mut self, order: &Order) -> bool {
        if !self.admits(order) {
            return false;
        }
        self.put(Task::from_order(order), orders::INSERT_REPLACE);
        true
    }

    /// Whether the running task lets an order in at all, which `MBehaviour::MakeNewOrder`
    /// (`0x10004280`) asks before it looks at the insert mode: a builder that has begun its upgrade
    /// takes none until that is done (`0x100044f6`, its state asked at `0x10033a60`), and one still
    /// on its way to it any but another upgrade (`0x10004415`-`0x10004449`).
    pub fn admits(&self, order: &Order) -> bool {
        match self.task() {
            Task::Upgrade { state, .. } => state == UpgradeState::Going && order.code != orders::UPGRADE,
            _ => true,
        }
    }

    /// `task` put in the list as `insert` says. While the unit is getting out of somewhere it goes
    /// to the end whatever its insert mode, and orders waiting behind the escape are taken out
    /// first (`0x10004546`-`0x10004565`): no order cuts an escape short, and one given after
    /// another takes its place. The walk takes out index 1, then 2, up to the count it began with,
    /// from a list that closes up behind it (`0x10010b90`), so of several it leaves every second;
    /// and with each taken out the escape starts again (`0x100179a1`).
    fn put(&mut self, task: Task, insert: u32) {
        if let Task::Leave { from, goal } = self.task() {
            self.tasks.pop();
            let waiting = self.orders_held();
            let first = self.tasks.len() - waiting;
            let mut left: Vec<Task> = self.tasks[first..].iter().rev().skip(1).step_by(2).copied().collect();
            left.reverse();
            self.tasks = vec![task];
            self.tasks.extend(left);
            self.tasks.push(Task::Leave { from, goal: goal.filter(|_| waiting == 0) });
            return;
        }
        // One put behind others waits its turn; put on an empty stack it starts
        // (`0x10017948`).
        let starts = insert != orders::INSERT_TO_END || self.orders_held() == 0;
        match insert {
            orders::INSERT_TO_START => self.tasks.push(task),
            orders::INSERT_TO_END => match self.tasks.first() {
                Some(Task::Stop) | None => {
                    if self.tasks.is_empty() {
                        self.tasks.push(task);
                    } else {
                        self.tasks[0] = task;
                    }
                }
                Some(_) => self.tasks.insert(0, task),
            },
            _ => self.tasks = vec![task],
        }
        if starts {
            self.task_started();
        }
    }

    /// Starting any task switches the unit's camouflage and its repair system off
    /// (`0x10034930`-`0x10034976`): one it is given, one it takes up itself, and the one beneath
    /// a task that ended (`0x10034b0f`). The next check and the next decision turn them back on
    /// if they are wanted.
    fn task_started(&mut self) {
        self.send_camouflage(false);
        self.send_repair(false);
        self.assault = Assault::default();
        self.fight_reset |= self.task() == Task::Shutdown;
    }

    /// An attack an interrupt makes on `target`, put on top and started. A start that fails takes it
    /// off again and leaves the task beneath as it was (`0x100349bc`), its camouflage and its repair
    /// system switched off all the same.
    fn take_up(&mut self, target: i32, limit: Option<Limit>, senses: &Senses) {
        if senses.find(target).is_some_and(|t| senses.starts_on(t)) {
            self.tasks.push(Task::Attack {
                target: Some(target),
                fighting: false,
                next_ms: 0.0,
                limit,
                ordered: false,
            });
            self.task_started();
        } else {
            self.send_camouflage(false);
            self.send_repair(false);
        }
    }

    /// Whether a shutdown has started since this was last asked: its start resets the fight module
    /// (`0x10031b51` → `0x10025070`), which takes the turret's target back.
    pub fn take_fight_reset(&mut self) -> bool {
        std::mem::take(&mut self.fight_reset)
    }

    /// The task on top ended, however it did, and the one beneath it starts (`0x10034930`): a
    /// patrol draws a fresh loop, migrate asks for its pasture and walks to a new point, and
    /// follow zeroes its two timers, so it measures at once (`0x1002ae00`). A build chooses again
    /// between its site and a trip for ore (`0x10028b15`): left where it was, with its walker idle
    /// after an escape or a fight, it would pass for one that had got there. An empty stack's own
    /// stop does not start (`0x10034b06`).
    fn beneath_started(&mut self) {
        match self.tasks.last_mut() {
            Some(Task::Patrol { next_loop_ms, .. }) => *next_loop_ms = None,
            Some(Task::Migrate { started, .. }) => *started = false,
            Some(Task::Follow { measure_ms, pick_ms, .. }) => (*measure_ms, *pick_ms) = (0.0, 0.0),
            // Its start picks a point at once (`0x10027241`).
            Some(Task::Attack { next_ms, .. }) => *next_ms = 0.0,
            Some(Task::Build { state, .. }) => *state = BuildState::Start,
            _ => {}
        }
        if self.orders_held() > 0 {
            self.task_started();
        }
    }

    /// The device manager's camouflage sender (`0x10019a10`): it sends only what it has not just
    /// sent.
    fn send_camouflage(&mut self, on: bool) {
        if self.camouflage != on {
            self.camouflage = on;
            self.camouflage_sent = Some(on);
        }
    }

    /// The state the detection shields were last sent since this was last asked, if any was.
    pub fn take_camouflage(&mut self) -> Option<bool> {
        self.camouflage_sent.take()
    }

    /// The device manager's repair sender (`0x10019a80`): it sends every class-15 component
    /// `CIS_SWITCHON` (`0x20`) or off only when that differs from what it last sent (`+0xaf`,
    /// written nowhere else but its constructor's 0, `0x100037c8`).
    fn send_repair(&mut self, on: bool) {
        if self.repair != on {
            self.repair = on;
            self.repair_sent = Some(on);
        }
    }

    /// The state the repair systems were last sent since this was last asked, if any was: what
    /// each switches itself to.
    pub fn take_repair(&mut self) -> Option<bool> {
        self.repair_sent.take()
    }

    /// The lode a minerals search has found and ended on since this was last asked, by its number.
    pub fn take_found(&mut self) -> Option<usize> {
        self.found.take()
    }

    /// The ore a build has loaded since this was last asked: the mine or storage it is out of, by
    /// logic id, and how much.
    pub fn take_loaded(&mut self) -> Option<(i32, f32)> {
        self.loaded.take()
    }

    /// An order put in the list as `insert` says (`INSERT_ORDER_*`): replacing every task,
    /// before the running one, or after the rest. A stop at the bottom is the empty
    /// stack's own task, which an order to the end takes the place of. False when it is not let
    /// in ([`Behaviour::admits`]) or the task refuses its target, leaving the tasks as they were.
    pub fn insert_order(&mut self, order: &Order, insert: u32) -> bool {
        let Some(task) = Task::try_from_order(order).filter(|_| self.admits(order)) else { return false };
        self.put(task, insert);
        true
    }

    /// How many orders the unit's list holds (`IBehaviour` slot 4, `+0xa14`): its tasks, the
    /// running one among them, but the empty stack's own stop.
    pub fn orders_held(&self) -> usize {
        self.tasks.len() - usize::from(self.tasks.first() == Some(&Task::Stop))
    }

    /// The places the orders held name, the running one's first: every `GO`'s, and that of any
    /// other order on a place (`TARGET_BY_PLACE`), which the satellite map draws as a selected
    /// unit's route (`iron3d.dll:0x100778b5`-`0x100778d7`).
    pub fn places(&self) -> Vec<Vec3> {
        self.tasks
            .iter()
            .rev()
            .filter_map(|task| match *task {
                Task::Go { goal, .. } => Some(goal),
                Task::Patrol { guarded: Guarded::Place(at), .. } => Some(at),
                _ => None,
            })
            .collect()
    }

    /// The task running.
    pub fn task(&self) -> Task {
        self.tasks.last().copied().unwrap_or(Task::Stop)
    }

    /// One behaviour takt: the self-refit and the engagement, then the running task's takt; a
    /// task that ends or fails gives way to the one beneath it, and with none left the unit
    /// stops. The repair decision runs unless this takt sent the unit to a dock or into an
    /// attack (docs/26, "What the AI does with the switch").
    pub fn takt(&mut self, senses: &Senses) -> Takt {
        // Engaging (`0x10017e70`): the hostile contact the task scores best becomes an attack on
        // top, unless the clan is neutral or the task lets none through.
        // An animal's empty stack holds its default order, migrate (docs/31, "Between orders").
        if senses.animal && self.tasks.first() == Some(&Task::Stop) {
            self.tasks[0] = Task::migrate();
        }
        for ask in std::mem::take(&mut self.asked) {
            self.ask_now(ask, senses);
        }
        let refitting = self.self_refit(senses);
        let engaging = !refitting && self.check(senses);
        if !refitting && !engaging {
            self.repair_decision(senses);
        }
        for _ in 0..4 {
            match self.run(senses) {
                Some(takt) => {
                    // The stack's takt tests the task's limit after its takt (`0x10034a53`):
                    // an attack past it ends, and the task beneath starts again.
                    if let Task::Attack { limit: Some(limit), .. } = self.task()
                        && limit.passed(senses.position, senses)
                    {
                        self.tasks.pop();
                        self.beneath_started();
                    }
                    // The fire control does nothing for an animal whose walker is idle
                    // (`0x10024069`).
                    let target = if senses.animal && senses.walker_idle { None } else { self.pick(senses) };
                    // The task fires freely only on or in a building (`0x10024de5`).
                    let fire_freely = takt.fire_freely && senses.on_building.is_some();
                    return Takt { target, fire_freely, ..takt };
                }
                None => {
                    self.tasks.pop();
                    if self.tasks.is_empty() {
                        self.tasks.push(if senses.animal { Task::migrate() } else { Task::Stop });
                    }
                    self.beneath_started();
                }
            }
        }
        Takt { walk: Walk::Clear, target: self.pick(senses), fire_freely: false }
    }

    /// The target the fire control has this pass (`0x1002408f`-`0x100240fc`). It picks one by its
    /// mode only as a timer of its own runs out, 1.98 to 2.94 s after the last, and keeps it between:
    /// neither a contact that leaves the radar's list nor a task that asks for another mode or
    /// another target sooner takes it back. Each pass looks the one it has up again, so one that is
    /// dead or gone is no target from then on (`0x10024168`, `0x100241d1`).
    fn pick(&mut self, senses: &Senses) -> Option<i32> {
        if self.pick_ms == 0.0 || senses.now_ms > self.pick_ms {
            self.pick_ms = senses.now_ms
                + f64::from(FIRE_PICK) * TIMER_UNIT_MS
                + self.picks.timer_share_ms(FIRE_PICK_SHARE);
            self.picked = self.fire_target(senses);
        }
        self.picked.filter(|&id| senses.find(id).is_some())
    }

    /// The engagement (`0x10017e70`), inserted as a reason-0 task: whether one was taken up.
    /// An animal takes one up only while it migrates (`0x10017a1e`), and a unit that cannot move
    /// none.
    fn engage(&mut self, senses: &Senses) -> bool {
        let task = self.task();
        if (!senses.animal || matches!(task, Task::Migrate { .. }))
            && senses.has_weapon
            && let Some((enemy, limit)) = Self::engagement(task, senses)
            && self.interrupt_made(senses)
        {
            let limit = Self::attack_limit(task, limit, senses.now_ms);
            self.take_up(enemy, limit, senses);
            return true;
        }
        false
    }

    /// The self-refit (`0x10017d50`, docs/27, "What sends a bot to a dock"), inserted as a
    /// reason-3 task: a unit that wants a dock ([`Condition::wants_dock`]) sends itself to one,
    /// provided its task lets a refit through, the world lists a building whose dock it may pick
    /// (the base priority asks the pick's own list for one, `0x100018ff`, and asks no way to it),
    /// and the interrupt gate's pause has run out. A building, an animal, a neutral clan's unit
    /// and a unit that cannot move ask for none. Answers whether one was taken up.
    fn self_refit(&mut self, senses: &Senses) -> bool {
        let task = self.task();
        if senses.building
            || senses.animal
            || senses.neutral
            || !senses.condition.wants_dock()
            || task.refit_priority(senses.condition) <= ENGAGE_BAR
            || senses.docks.is_empty()
            || !self.interrupt_made(senses)
        {
            return false;
        }
        self.tasks.push(Task::reload());
        self.task_started();
        true
    }

    /// Whether this takt may pick a dock (`0x10023b60`), so that the world weighs each dock by
    /// its reach: a refit about to start, or one whose wait at its dock has run out and starts
    /// again, or a unit that wants a dock whose self-refit may go through
    /// ([`Behaviour::self_refit`]).
    pub fn may_pick_dock(&self, now_ms: f64, condition: Condition, animal: bool) -> bool {
        match self.task() {
            Task::Reload { dock: None, .. } => true,
            Task::Reload { state: Refit::Docked, since_ms, .. } => now_ms - since_ms > REFIT_WAIT_MS,
            task => {
                !animal
                    && condition.wants_dock()
                    && task.refit_priority(condition) > ENGAGE_BAR
                    && now_ms >= self.interrupt_ms
            }
        }
    }

    /// The engagement check (`0x10017e70`), made as its timer is found out by the unit takt's,
    /// whose own comes first (`0x1000514d`, `0x10005161`): its camouflage, then whether it takes
    /// up a fight. A building has no such takt, and a neutral clan's unit leaves the check before
    /// either (`0x10017e9c`).
    fn check(&mut self, senses: &Senses) -> bool {
        let now = senses.now_ms;
        if senses.building || !self.timer_out(now, UNIT_TAKT) || !self.timer_out(now, UNIT_CHECK) {
            return false;
        }
        if senses.neutral {
            return false;
        }
        self.check_camouflage(senses);
        self.engage(senses)
    }

    /// The check's camouflage (`0x10017ea5`-`0x10017fdd`, docs/25, "When the AI wears it"): on
    /// while its radar's list holds a hostile, none of them is within [`CAMOUFLAGE_CLEAR`] across
    /// the ground, and its guns have been silent [`CAMOUFLAGE_QUIET_MS`]; off otherwise.
    fn check_camouflage(&mut self, senses: &Senses) {
        let now = senses.now_ms;
        let across = |s: &Seen| s.position.truncate().distance(senses.position.truncate());
        let hostiles = || senses.seen.iter().filter(|s| engageable(s));
        let hide = hostiles().next().is_some()
            && !hostiles().any(|s| across(s) < CAMOUFLAGE_CLEAR)
            && now - self.fired_ms >= CAMOUFLAGE_QUIET_MS;
        self.send_camouflage(hide);
    }

    /// Whether the unit takt's timer ([`UNIT_TAKT`]) or its check's ([`UNIT_CHECK`]) has run out
    /// at `now`, setting it again where it has (`0x1004c550`): the module's randomised timer,
    /// out once the clock is past it, and at once the first time.
    fn timer_out(&mut self, now: f64, words: u32) -> bool {
        let due = if words == UNIT_TAKT { self.takt_ms } else { self.check_ms };
        if due != 0.0 && now <= due {
            return false;
        }
        let next = now + f64::from(words) * TIMER_UNIT_MS + self.timers.timer_share_ms(words);
        if words == UNIT_TAKT {
            self.takt_ms = next
        } else {
            self.check_ms = next
        }
        true
    }

    /// The AI's repair decision (`0x10017c70`, docs/26), as [`repair_switch`] makes it.
    fn repair_decision(&mut self, senses: &Senses) {
        self.send_repair(repair_switch(self.repair, &senses.condition, senses.building));
    }

    /// The interrupt gate's pause (step 7 of `0x100179c0`): whether it has run out, restarting
    /// it when it has.
    fn pause_passed(&mut self, now_ms: f64) -> bool {
        if now_ms < self.interrupt_ms {
            return false;
        }
        self.interrupt_ms = self.timer(now_ms, INTERRUPT_PAUSE_MS);
        true
    }

    /// The interrupt gate's last two steps, which every interrupt goes through: the pause, and
    /// the factory that makes its task, which makes none for a unit that cannot move
    /// (`0x10034510`). The pause restarts before the factory is asked (`0x10017aa0`).
    fn interrupt_made(&mut self, senses: &Senses) -> bool {
        self.pause_passed(senses.now_ms) && senses.mobile
    }

    /// A limit's time counted from `now_ms`, as the attack's start stamps it (`0x100349a8`).
    fn stamped(limit: Limit, now_ms: f64) -> Limit {
        Limit { until_ms: limit.until_ms.map(|t| now_ms + t), ..limit }
    }

    /// The limit an interrupt's attack runs under: what `task` answers the interrupt with, stamped
    /// now, and `task`'s own, the tighter of each winning (`0x10017ab5`-`0x10017b8a`).
    fn attack_limit(task: Task, answered: Option<Limit>, now_ms: f64) -> Option<Limit> {
        let own = match task {
            Task::Attack { limit, .. } => limit,
            _ => None,
        };
        answered.map(|l| Self::stamped(l, now_ms).merged(own)).or(own)
    }

    /// The attack on the unit that hurt it (reason 1, `0x10018060` through the gate
    /// `0x100179c0`): refused by an animal that is not migrating, a building, a neutral clan's
    /// unit, a task that answers 0.3 or less, the gate's pause, a unit that cannot move, or a firer
    /// that is gone, the unit itself or of its own clan, and by an unarmed unit. No radar, relation
    /// or distance is asked. The attack goes on top, its limit the task's answer merged with the
    /// task's own.
    fn retaliate(&mut self, firer: i32, senses: &Senses) {
        let task = self.task();
        if senses.building || senses.neutral || (senses.animal && !matches!(task, Task::Migrate { .. })) {
            return;
        }
        let Some((priority, limit)) = self.retaliation(task, firer, senses) else { return };
        if priority <= ENGAGE_BAR || !self.interrupt_made(senses) {
            return;
        }
        let Some(target) = senses.find(firer).filter(|s| !s.own) else { return };
        if !senses.has_weapon {
            return;
        }
        let limit = Self::attack_limit(task, limit, senses.now_ms);
        self.take_up(target.id, limit, senses);
    }

    /// The attack a call for help asks for (reason 5, `0x10018030` through the gate
    /// `0x100179c0`), a unit of its clan hit at `place`: refused as a hit's own is, by a task that
    /// answers 0, by the gate's pause, and by a unit that cannot move. What it goes for is the
    /// hostile warrior, builder or transport nearest `place`, or with none in reach of that the
    /// one nearest itself (`0x10027112`). A start with none to go for, or no weapon, fails: the
    /// task beneath runs on as it was, but the pause has restarted, and the camouflage and the
    /// repair system have been switched off as by any start (`0x1003494f`-`0x10034976`).
    fn help(&mut self, place: Vec3, senses: &Senses) {
        if senses.building || senses.neutral || senses.animal {
            return;
        }
        let Some(limit) = self.help_limit(senses) else { return };
        if !self.interrupt_made(senses) {
            return;
        }
        let target = senses.hostile_near(place).or_else(|| senses.hostile_near(senses.position));
        match target.filter(|_| senses.has_weapon) {
            Some(target) => self.take_up(target.id, limit, senses),
            None => self.task_started(),
        }
    }

    /// The limit the running task hands a call for help's attack (its slot 12 for reason 5),
    /// `None` where it answers the call 0. A stop and a seek and destroy answer 1 and set none, as
    /// the base priority does for any reason past 2 (`0x100018a0`); a patrol keeps it about what it
    /// guards, about a unit further than for a hit (`0x1002d2d5`); an armed follower as for a hit
    /// (`0x1002ace7`). Every attack answers 0 (`0x10026be0`), and so do all the rest.
    fn help_limit(&self, senses: &Senses) -> Option<Option<Limit>> {
        match self.task() {
            Task::Stop | Task::Search { search: Search::Enemies, .. } => Some(None),
            Task::Patrol { guarded, radius, .. } => {
                let about_unit = radius * PATROL_HELP_SCALE + PATROL_HELP_LIMIT;
                Self::patrol_limit(guarded, radius, about_unit, senses).map(Some)
            }
            Task::Follow { leader, radius, .. } if senses.has_weapon => {
                Some(Some(Self::follow_limit(leader, radius)))
            }
            _ => None,
        }
    }

    /// The limit a patrol of `guarded` within `radius` hands an attack: a place's or a building's
    /// radius and a slack about it, and about a unit `about_unit`. `None` with the building gone.
    fn patrol_limit(guarded: Guarded, radius: f32, about_unit: f32, senses: &Senses) -> Option<Limit> {
        let (centre, radius) = match guarded {
            Guarded::Place(p) => (Limited::Place(p), radius + PATROL_PLACE_LIMIT),
            Guarded::Building(id) => {
                (Limited::Place(senses.find(id)?.position), radius + PATROL_BUILDING_LIMIT)
            }
            Guarded::Unit(id) => (Limited::Unit(id), about_unit),
        };
        Some(Limit { centre, radius, until_ms: None })
    }

    /// The limit a follower hands an attack (`0x1002ad48`).
    fn follow_limit(leader: i32, radius: f32) -> Limit {
        let radius = 2.0 * radius + FOLLOW_LIMIT_SLACK;
        Limit { centre: Limited::Unit(leader), radius, until_ms: None }
    }

    /// What `task` answers a hit from `firer` with (its slot 12 for reason 1, and slot 13's
    /// limit), `None` for 0.
    fn retaliation(&self, task: Task, firer: i32, senses: &Senses) -> Option<(f32, Option<Limit>)> {
        let at = senses.position;
        // The base priority (`0x100018a0`): 1 wherever the firer is, 1000 about where the unit
        // stands.
        let base =
            Some((1.0, Some(Limit { centre: Limited::Place(at), radius: STOP_LIMIT, until_ms: None })));
        match task {
            // A migrating animal answers 1 wherever the firer is; its pasture limits the attack,
            // by where it and the firer stand across the ground (`0x1002c799`). With no pasture,
            // or a firer on the outer circle itself, it answers as the base does (`0x1002c8df`).
            Task::Migrate { pasture: Some(p), .. } => {
                let firer_at = senses.find(firer)?.position;
                let me = at.truncate().distance(p.centre.truncate());
                let d = firer_at.truncate().distance(p.centre.truncate());
                let (time, circle) = if me >= p.outer {
                    MIGRATE_AWAY
                } else if d > p.outer {
                    MIGRATE_FIRER_OUTSIDE
                } else if d < p.inner {
                    MIGRATE_FIRER_INSIDE
                } else if d < p.outer {
                    MIGRATE_FIRER_ON_PASTURE
                } else {
                    return base;
                };
                let limit = Limit {
                    centre: Limited::Place(p.centre),
                    radius: circle.map_or(0.0, |c| p.outer + c),
                    until_ms: Some(time * 1000.0),
                };
                Some((1.0, Some(limit)))
            }
            // The base priority, and the tasks that embed it.
            Task::Stop
            | Task::Migrate { pasture: None, .. }
            | Task::Search { search: Search::Enemies, .. } => base,
            // A patrol answers 1 wherever the firer is, limited about what it guards.
            Task::Patrol { guarded, radius, .. } => {
                let limit = Self::patrol_limit(guarded, radius, radius + PATROL_UNIT_LIMIT, senses)?;
                Some((1.0, Some(limit)))
            }
            Task::Follow { leader, radius, .. } if senses.has_weapon => {
                Some((1.0, Some(Self::follow_limit(leader, radius))))
            }
            // An attack an interrupt made takes a firer that scores above its own target.
            Task::Attack { target, ordered: false, .. } => {
                let score = |id: i32| senses.find(id).map_or(0.0, |s| attack_score(senses.across(s)));
                (score(firer) > target.map_or(0.0, score) && target != Some(firer)).then_some((1.0, None))
            }
            _ => None,
        }
    }

    /// The contact `task` lets an engagement take up, and the limit it hands the attack
    /// (`0x10017e70`): the hostile one its slot 13 scores best, the first of equals, where its
    /// slot 12 answers the engagement above [`ENGAGE_BAR`] (docs/31, "Between orders"). A task
    /// that answers it 0 takes up none.
    fn engagement(task: Task, senses: &Senses) -> Option<(i32, Option<Limit>)> {
        let best = |score: &dyn Fn(&Seen) -> f32| {
            let mut best = (None, 0.0);
            for s in senses.seen.iter().filter(|s| engageable(s)) {
                let score = score(s);
                if score > best.1 {
                    best = (Some(s), score);
                }
            }
            best.0
        };
        // The default score (`0x10001010`), which nothing from 500 off has.
        let default = |s: &Seen| {
            let d = senses.across(s);
            if d < ENGAGE_RANGE { s.worth.score(d) } else { 0.0 }
        };
        match task {
            // A patrol scores as the default does, but from what it guards and only strictly
            // inside its radius of it (`0x1002d4a1`), and limits the attack about the same.
            Task::Patrol { guarded, radius, .. } => {
                let (centre, share, about, slack) = match guarded {
                    Guarded::Place(p) => (p, 1.0, Limited::Place(p), PATROL_PLACE_LIMIT),
                    Guarded::Building(id) => {
                        let p = senses.find(id)?.position;
                        (p, 1.0, Limited::Place(p), PATROL_BUILDING_LIMIT)
                    }
                    Guarded::Unit(id) => {
                        (senses.find(id)?.position, PATROL_UNIT_SHARE, Limited::Unit(id), PATROL_UNIT_LIMIT)
                    }
                };
                let enemy = best(&|s| {
                    let d = s.position.truncate().distance(centre.truncate()) * share;
                    if d < radius { s.worth.score(d) } else { 0.0 }
                })?;
                Some((enemy.id, Some(Limit { centre: about, radius: radius + slack, until_ms: None })))
            }
            // Migrate scores a contact within the inner radius of its pasture's centre by
            // 1 / (d + 10), d across the ground (`0x1002c910`), so the one nearest the centre is
            // best; it lets it through while the animal stands inside the outer radius, for 20 s
            // within outer + 80, or 10 s within outer + 20 for one on the inner circle itself
            // (`0x1002c6c9`). With no pasture nothing scores.
            Task::Migrate { pasture, .. } => {
                let p = pasture?;
                let d = |s: &Seen| s.position.truncate().distance(p.centre.truncate());
                let enemy = best(&|s| if d(s) <= p.inner { 1.0 / (d(s) + 10.0) } else { 0.0 })?;
                if senses.position.truncate().distance(p.centre.truncate()) >= p.outer {
                    return None;
                }
                let (time, circle) =
                    if d(enemy) < p.inner { MIGRATE_ENGAGE_INSIDE } else { MIGRATE_ENGAGE_ON_PASTURE };
                let limit = Limit {
                    centre: Limited::Place(p.centre),
                    radius: p.outer + circle,
                    until_ms: Some(time * 1000.0),
                };
                Some((enemy.id, Some(limit)))
            }
            // A follower fights about its leader (`0x1002acd0`); an unarmed one does not, which
            // the attack's own start asks of every unit.
            Task::Follow { leader, radius, .. } => {
                Some((best(&default)?.id, Some(Self::follow_limit(leader, radius))))
            }
            // The base priority's limit: 1000 about where the unit stands (`0x100018a0`).
            Task::Stop | Task::Search { search: Search::Enemies, .. } => {
                let limit =
                    Limit { centre: Limited::Place(senses.position), radius: STOP_LIMIT, until_ms: None };
                Some((best(&default)?.id, Some(limit)))
            }
            // An attack an interrupt made turns to a contact that scores a fifth more than its
            // own target (`0x10026bcf`); one an order gave turns to none.
            Task::Attack { target, ordered: false, .. } => {
                let score = |s: &Seen| attack_score(senses.across(s));
                let enemy = best(&score)?;
                let now = target.and_then(|id| senses.find(id)).map_or(0.0, score);
                (score(enemy) > now * ATTACK_SWITCH_BAR).then_some((enemy.id, None))
            }
            _ => None,
        }
    }

    /// What the fire control picks by its mode (`0x100240a6`): the nearest hostile contact on the unit's own
    /// radar list, within 500 (docs/25, "What the AI does with it"). The radar module lists no
    /// buildings, so a picked target is always a unit's (docs/31, "Which objects run a
    /// behaviour"); a target an order names is taken whatever the radar holds.
    fn fire_target(&self, senses: &Senses) -> Option<i32> {
        match self.fire {
            FireMode::None => None,
            FireMode::Fixed(id) => senses.find(id).map(|s| s.id),
            FireMode::Nearest => senses.nearest(engageable, ENGAGE_RANGE).map(|s| s.id),
        }
    }

    /// A 16-bit random, as the patrol's point counts take one (`0x10066bfc`).
    ///
    /// STAND-IN: docs/31-packages/evidence/orders.md#what-each-package-does -- the pair of words starts
    /// from the processor's clock (`0x10014524`); here the same xorshift, its high bits.
    fn random16(&mut self) -> u32 {
        (self.random() * 65_536.0) as u32
    }

    /// The buildings, by logic id, whose contours a takt may draw a patrol's loop from: those of
    /// every patrol it holds, whether or not its timer is due, for a refit or an attack over it may
    /// end within the takt, and the patrol beneath then starts again and draws at once.
    pub fn guards_about(&self) -> Vec<i32> {
        let guarded = |t: &Task| match *t {
            Task::Patrol { guarded: Guarded::Building(id), .. } => Some(id),
            _ => None,
        };
        self.tasks.iter().filter_map(guarded).collect()
    }

    /// A patrol's loop about `centre` (`0x1002dd90`): a place's or a unit's 15 or 3 points
    /// and up to 4 more, each within the radius on x and y, inside the map less 100 and, but
    /// for a flyer's, on a usable areal, the last try kept; a building's points about it.
    fn draw_loop(&mut self, guarded: Guarded, centre: Vec3, radius: f32, senses: &Senses) -> Vec<Vec3> {
        let (lo, hi) = senses.bounds;
        let inside = |p: Vec3| {
            p.x > lo[0] + ROAM_INSET
                && p.x < hi[0] - ROAM_INSET
                && p.y > lo[1] + ROAM_INSET
                && p.y < hi[1] - ROAM_INSET
        };
        let count = match guarded {
            // Each vertex of the building's contour, pushed out from their mean by the block's 30
            // (`0x1002e041`-`0x1002e164`); with none the draw fails, and the patrol with it.
            Guarded::Building(id) => {
                let ring = senses.rings.iter().find(|r| r.0 == id).map_or(&[][..], |r| &r.1);
                let mean = ring.iter().sum::<Vec3>() / ring.len().max(1) as f32;
                let out = |&p: &Vec3| p + (p - mean).normalize_or_zero() * PATROL_BUILDING_RADIUS;
                return ring.iter().map(out).collect();
            }
            Guarded::Place(_) => PATROL_PLACE_POINTS,
            Guarded::Unit(_) => PATROL_UNIT_POINTS,
        } + (self.random16() % PATROL_EXTRA_POINTS) as usize;
        (0..count)
            .map(|_| {
                let mut point = centre;
                for _ in 0..PATROL_TRIES {
                    let (dx, dy) = (self.random() * 2.0 - 1.0, self.random() * 2.0 - 1.0);
                    point = centre + Vec3::new(dx * radius, dy * radius, 0.0);
                    if inside(point) && (senses.flyer || senses.usable.at(point)) {
                        break;
                    }
                }
                point
            })
            .collect()
    }

    /// The running task's takt; `None` when it ended or failed.
    fn run(&mut self, senses: &Senses) -> Option<Takt> {
        let now = senses.now_ms;
        let at = senses.position;
        let at_rest = |fire: FireMode, walk: Walk, me: &mut Self| {
            me.fire = fire;
            Some(Takt { walk, target: me.fire_target(senses), fire_freely: false })
        };
        match self.task() {
            // `Task_Stop` (vtable `0x100596ac`): its start and its takt each ask the fire control
            // for mode 2 and clear the walker (`0x10031db0`, `0x10031e10`, both through
            // `0x1003c540`, which leaves a walk out of a hole running), so a unit whose task ends
            // with nothing beneath holds where it is.
            Task::Stop => at_rest(FireMode::Nearest, Walk::Clear, self),
            // Migrate (its start `0x1002c9d0`, each tick `0x1002ca60`): the fire control asked
            // for nothing. As it starts and whenever its long timer runs out it asks for its
            // clan's pasture, walks to a new point of it and starts both timers again. Otherwise
            // the short timer starts again while the walker is busy, and once the walker is idle
            // and the short timer has run out the animal walks to a new point.
            Task::Migrate { pasture, long_ms, short_ms, started } => {
                let (mut pasture, mut long_ms, mut short_ms) = (pasture, long_ms, short_ms);
                let mut walk = Walk::Keep;
                if !started || now >= long_ms {
                    pasture = senses.pastures.ask();
                    long_ms = self.timer(now, MIGRATE_LONG_MS);
                    walk = self.graze(pasture, senses).map_or(Walk::Keep, |p| Walk::To(p, GO_SPEED));
                    short_ms = self.timer(now, MIGRATE_SHORT_MS);
                } else if !senses.walker_idle {
                    short_ms = self.timer(now, MIGRATE_SHORT_MS);
                } else if now >= short_ms {
                    walk = self.graze(pasture, senses).map_or(Walk::Keep, |p| Walk::To(p, GO_SPEED));
                }
                *self.tasks.last_mut()? = Task::Migrate { pasture, long_ms, short_ms, started: true };
                at_rest(FireMode::None, walk, self)
            }
            Task::StayGround => at_rest(FireMode::Nearest, Walk::Clear, self),
            Task::Shutdown => at_rest(FireMode::None, Walk::Clear, self),
            Task::Patrol { guarded, radius, speed, index, next_loop_ms } => {
                // A unit guarded must stand, of the patroller's own clan; a building must
                // stand ("PatrolUnit failed", "PatrolBuilding failed").
                let centre = match guarded {
                    Guarded::Place(p) => p,
                    Guarded::Building(id) => senses.find(id)?.position,
                    Guarded::Unit(id) => senses.find(id).filter(|s| s.own)?.position,
                };
                // The takts after its start ask first whether a small unit guards another clan's
                // building, and end the patrol: one that is the unit's only order gives it to the end
                // of its list a search on the building, an escape from it and this patrol again
                // (`0x1002d92a`-`0x1002db7f`).
                if let Guarded::Building(id) = guarded
                    && next_loop_ms.is_some()
                    && senses.size_class <= CAPTURE_SIZE_MAX
                    && senses.find(id).is_some_and(|b| !b.own)
                {
                    if self.orders_held() == 1 {
                        let after = [
                            (orders::SEARCH, 0),
                            (orders::LEAVE, GUARD_LEAVE_PARAMETER),
                            (orders::PATROL, radius as i32),
                        ];
                        for (code, parameter) in after {
                            let order = Order { code, parameter, target: Target::LogicId(id) };
                            self.insert_order(&order, orders::INSERT_TO_END);
                        }
                    }
                    return None;
                }
                self.fire = FireMode::Nearest;
                let (mut index, mut next) = (index, next_loop_ms);
                let mut walk = Walk::Keep;
                if next.is_none_or(|n| now >= n) {
                    // The start, and the loop's timer run out: a fresh loop, from its first point.
                    self.patrol_loop = self.draw_loop(guarded, centre, radius, senses);
                    let delay = match guarded {
                        Guarded::Place(_) => PATROL_PLACE_DELAY_S,
                        Guarded::Building(_) => PATROL_BUILDING_DELAY_S,
                        Guarded::Unit(_) => PATROL_UNIT_DELAY_S,
                    };
                    next = Some(self.timer(now, (delay.0 * 1000.0, delay.1 * 1000.0)));
                    index = 0;
                    walk = Walk::To(*self.patrol_loop.first()?, speed);
                } else if (senses.walker_idle
                    || (senses.running_out && matches!(guarded, Guarded::Building(_))))
                    && !self.patrol_loop.is_empty()
                {
                    index = (index + 1) % self.patrol_loop.len();
                    walk = Walk::To(self.patrol_loop[index], speed);
                }
                *self.tasks.last_mut()? = Task::Patrol { guarded, radius, speed, index, next_loop_ms: next };
                Some(Takt { walk, target: self.fire_target(senses), fire_freely: false })
            }
            // Refit (`M_Task_Reload`, docs/27, "Which dock a refit picks"): its start picks a
            // dock and walks there; its takt (`0x1002eaa0`) waits there until life, charge and
            // ammunition are all over 98%, walks off, and ends once the walk off is done.
            Task::Reload { dock: None, .. } => self.refit_start(senses),
            Task::Reload { dock: Some(key), state, since_ms } => {
                let found = senses.docks.iter().find(|d| (d.id, d.index) == key).copied();
                let (mut state, mut since_ms) = (state, since_ms);
                let mut walk = Walk::Keep;
                match state {
                    // On the way, the building is looked up every takt: gone, going up or of
                    // any clan but the unit's own -- an ally's too -- and the refit ends
                    // (`0x1002eb05`-`0x1002ec0e`, `0x1002ebca`-`0x1002ec2c`).
                    Refit::Landing | Refit::Walking => {
                        let found = found.filter(|d| d.own)?;
                        if state == Refit::Landing {
                            // A flyer at its corner walks in (`0x1002eb5b`).
                            if senses.walker_idle {
                                (state, since_ms) = (Refit::Walking, now);
                                walk = Walk::Inside(found.id, found.at, GO_SPEED);
                            }
                        } else if found.damaged {
                            // Its dock on a damaged node (`0x1002ec88`).
                            return None;
                        } else if senses.walker_idle
                            || (senses.condition.refitted() && senses.on_building == Some(found.id))
                        {
                            // There once the walker has nothing left to do, wherever it stopped,
                            // or full and standing on the building (`0x1002ed2e`, `0x1002ed7c`).
                            (state, since_ms) = (Refit::Docked, now);
                        }
                    }
                    Refit::Docked => {
                        // Ten seconds unfilled, and it starts again: a new pick, and the walk
                        // there (`0x1002edc2`, slot 6).
                        if now - since_ms > REFIT_WAIT_MS {
                            return self.refit_start(senses);
                        }
                        if senses.condition.refitted() {
                            // Full: it walks off, or stays where it is ("*** Error!!! Cannot
                            // leave ReXer", `0x1002efcd`) until its ten seconds are out.
                            if let Some(off) = self.refit_leave(senses) {
                                (state, since_ms) = (Refit::Leaving, now);
                                walk = Walk::To(off, GO_SPEED);
                            }
                        }
                    }
                    Refit::Leaving => {
                        // Done once the walk off is (`0x1002f020`); twenty seconds on and still
                        // on a building, it draws another point (`0x1002f04b`).
                        if senses.walker_idle {
                            return None;
                        }
                        if now - since_ms > REFIT_LEAVE_WAIT_MS && senses.on_building.is_some() {
                            since_ms = now;
                            if let Some(off) = self.refit_leave(senses) {
                                walk = Walk::To(off, GO_SPEED);
                            }
                        }
                    }
                }
                *self.tasks.last_mut()? = Task::Reload { dock: Some(key), state, since_ms };
                self.fire = FireMode::Nearest;
                Some(Takt { walk, target: self.fire_target(senses), fire_freely: false })
            }
            // Slot 7 (`0x1002ae20`). With its walker idle, or every 5 to 6 s, it measures: near
            // its leader, and off every building, it lets its walk be and may pick again at once;
            // further off, or with its place on a building, it picks a spot, no oftener than
            // every 7 to 9 s.
            Task::Follow { leader, radius, mut measure_ms, mut pick_ms, refused } => {
                let lead = *senses.find(leader).filter(|s| s.own)?;
                let mut walk = Walk::Keep;
                let again = senses.walk_refused && (1..FOLLOW_TRIES).contains(&refused);
                let mut tries = 0;
                let due = now > measure_ms;
                if senses.walker_idle || due || again {
                    if !senses.walker_idle && due {
                        measure_ms = self.timer(now, FOLLOW_MEASURE_MS);
                    }
                    let across = lead.position.truncate().distance(at.truncate());
                    let up = (lead.position.z - at.z).abs();
                    let left =
                        across >= radius + FOLLOW_SLACK || up > radius + FOLLOW_SLACK_UP || senses.on_way;
                    if !left {
                        pick_ms = 0.0;
                    } else if now > pick_ms || again {
                        pick_ms = self.timer(now, FOLLOW_PICK_MS);
                        // The first of 77 spots about the leader the walker takes (`0x1002b059`):
                        // one on ground it may be sent to, and found a way to, which it answers a
                        // takt later here. With none its queues are left empty.
                        walk = Walk::Clear;
                        tries = if again { refused } else { 0 };
                        while tries < FOLLOW_TRIES {
                            tries += 1;
                            let (dx, dy) = (self.random() * 2.0 - 1.0, self.random() * 2.0 - 1.0);
                            let spot = lead.position + Vec3::new(dx * radius, dy * radius, FOLLOW_LIFT);
                            if (senses.flyer && !senses.on_way) || senses.usable.at(spot) {
                                // The spot keeps its height, the leader's and 5 (`0x1002affc`):
                                // a flying follower is not raised 15 over the ground.
                                walk = Walk::Level(spot, 1.0);
                                break;
                            }
                        }
                    }
                }
                *self.tasks.last_mut()? = Task::Follow {
                    leader,
                    radius,
                    measure_ms,
                    pick_ms,
                    refused: tries.max(refused * usize::from(walk == Walk::Keep)),
                };
                self.fire = FireMode::Nearest;
                Some(Takt { walk, target: self.fire_target(senses), fire_freely: false })
            }
            Task::Search { search: Search::Enemies, next_ms, .. } => {
                let mut walk = Walk::Keep;
                if senses.walker_idle || now >= next_ms {
                    let goal = senses
                        .nearest(|s| s.hostile && s.type_word & !HUNTED_TYPES == 0 && !s.building, SEEK_RANGE)
                        .map(|s| s.position);
                    let goal = goal.unwrap_or_else(|| self.roam(senses, at));
                    walk = Walk::To(goal, 1.0);
                    let next = self.timer(now, SEARCH_RESCAN_MS);
                    *self.tasks.last_mut()? = Task::search(Search::Enemies);
                    if let Some(Task::Search { next_ms, started, .. }) = self.tasks.last_mut() {
                        (*next_ms, *started) = (next, true);
                    }
                }
                self.fire = FireMode::Nearest;
                Some(Takt { walk, target: self.fire_target(senses), fire_freely: true })
            }
            Task::Search { search: Search::Minerals(lode), next_ms, landing, started, .. } => {
                let walk = self.minerals_takt(lode, next_ms, landing, started, senses)?;
                self.fire = FireMode::Nearest;
                Some(Takt { walk, target: self.fire_target(senses), fire_freely: true })
            }
            Task::Search { search, next_ms, building, landing, started } => {
                let walk = self.capture_takt(search, next_ms, building, landing, started, senses)?;
                self.fire = FireMode::Nearest;
                Some(Takt { walk, target: self.fire_target(senses), fire_freely: true })
            }
            // The first point of the rings inside the map by 100 on a usable areal, or, away from
            // a building, the first its walker takes of 200 at a random angle 20 to 70 beyond the
            // building's construction sphere (`0x1002bfce`-`0x1002c0be`); with none the escape
            // fails ("Cannot Leave", "Cannot LeaveOut"), as it does with the building gone.
            Task::Leave { from, goal: None } => {
                let goal = match from {
                    Some(id) => {
                        let (centre, radius) = (senses.spheres.0)(id)?;
                        (0..LEAVE_OUT_TRIES).find_map(|_| {
                            let angle = self.random() * 2.0 * std::f32::consts::TAU;
                            let reach = radius + LEAVE_OUT.0 + self.random() * LEAVE_OUT.1;
                            let p = centre + Vec2::from_angle(angle).extend(0.0) * reach;
                            senses.usable.at(p).then_some(p.with_z(at.z))
                        })
                    }
                    None => self.leave_point(senses, at),
                }?;
                *self.tasks.last_mut()? = Task::Leave { from, goal: Some(goal) };
                self.fire = FireMode::None;
                Some(Takt { walk: Walk::To(goal, 1.0), target: None, fire_freely: false })
            }
            // Over once the walker has nothing left to do, but that an escape from a building
            // stands by while the building's sphere clears its ground (`0x1002c181`-`0x1002c201`).
            Task::Leave { from, goal: Some(_) } => {
                if senses.walker_idle && !from.is_some_and(|id| (senses.clearing.0)(id)) {
                    return None;
                }
                self.fire = FireMode::None;
                Some(Takt { walk: Walk::Keep, target: None, fire_freely: false })
            }
            Task::Go { goal, walking } => {
                // "Target is unreachable... Fail GoOrder" (`0x1002b5f9`-`0x1002b63b`).
                if walking && senses.walk_refused {
                    return None;
                }
                self.fire = FireMode::Nearest;
                let mut walk = Walk::Keep;
                if !walking {
                    walk = Walk::To(goal, GO_SPEED);
                } else if senses.walker_idle {
                    // The 30, and the 1.5 for an order naming an object, are measured across
                    // the ground: the length the go task compares them with (`0x1002b7d0`,
                    // `0x10020f70`) takes x and y alone.
                    if at.truncate().distance(goal.truncate()) <= GO_ARRIVED {
                        // Over at a place, a go that is the unit's only order appends a patrol
                        // of radius 150 about that place, to the end, and then ends
                        // (`Behavior.dll:0x1002b824`–`0x1002b8d7`: the task list's count,
                        // `IBehaviour` slot 4, is 1). So a group sent to one place spreads out,
                        // each unit on a loop of its own (docs/42, "Spreading a group").
                        if self.orders_held() == 1 {
                            let patrol = Order {
                                code: orders::PATROL,
                                parameter: GO_PATROL_RADIUS,
                                target: Target::Place(goal.to_array()),
                            };
                            self.insert_order(&patrol, orders::INSERT_TO_END);
                        }
                        return None;
                    }
                    walk = Walk::To(goal, GO_SPEED);
                }
                *self.tasks.last_mut()? = Task::Go { goal, walking: true };
                Some(Takt { walk, target: self.fire_target(senses), fire_freely: true })
            }
            Task::Build { type_word, site, state } => {
                // Its every takt asks for a whole beam first (`0x10028b80`, `0x10029420`).
                if !senses.has_beam {
                    return None;
                }
                // A walk its walker takes nowhere fails the build, and its order goes (`0x10028b33`,
                // `0x100349bc`): its idle walker is no arrival.
                if senses.walk_refused && matches!(state, BuildState::ToOre { .. } | BuildState::Going) {
                    return None;
                }
                self.fire = FireMode::Nearest;
                let (walk, state) = match state {
                    BuildState::Start | BuildState::ToOre { .. } | BuildState::Loading { .. } => {
                        self.build_ore_takt(type_word, site, state, senses)?
                    }
                    BuildState::Going if senses.walker_idle => (Walk::Clear, BuildState::Arrived),
                    BuildState::Going => (Walk::Keep, BuildState::Going),
                    BuildState::Arrived => (Walk::Clear, BuildState::Arrived),
                };
                *self.tasks.last_mut()? = Task::Build { type_word, site, state };
                Some(Takt { walk, target: self.fire_target(senses), fire_freely: false })
            }
            // The upgrade (docs/32): its start (`0x100333b0`) sends it beside the building
            // (`0x100338a0`), and fails with nowhere to go; its takt (`0x10033502`) counts it
            // there once its walker is done, wherever that leaves it. The play takes it from
            // there and ends the task when it is done. A building gone, lost to another clan or
            // no longer seen ends it ("dead, enemy or fully upgraded building").
            Task::Upgrade { building, state, goal } => {
                // Its clan is asked on the way alone (`0x10033478`).
                let kept = |s: &&Seen| s.building && (s.own || state == UpgradeState::Working);
                let it = *senses.find(building).filter(kept)?;
                let (mut state, mut goal) = (state, goal);
                let mut walk = Walk::Keep;
                if state == UpgradeState::Going {
                    match goal {
                        None => {
                            // The order is taken with a whole beam alone (`0x10033376`, `0x10033250`).
                            if !senses.has_beam {
                                return None;
                            }
                            let spot = self.beside(&it, senses)?;
                            if let Some(spot) = spot {
                                walk = Walk::To(spot, GO_SPEED);
                            }
                            goal = Some(spot.unwrap_or(at));
                        }
                        Some(_) if senses.walker_idle => state = UpgradeState::Arrived,
                        Some(_) => {}
                    }
                }
                *self.tasks.last_mut()? = Task::Upgrade { building, state, goal };
                self.fire = FireMode::Nearest;
                Some(Takt { walk, target: self.fire_target(senses), fire_freely: false })
            }
            Task::Transport { goal, place, going, arrived } => {
                self.fire = FireMode::Nearest;
                let go = |g| match place {
                    Some(id) => Walk::Inside(id, g, TRANSPORT_SPEED),
                    None => Walk::To(g, TRANSPORT_ASIDE_SPEED),
                };
                let (walk, going, arrived) = match goal {
                    Some(g) if !going && !arrived => (go(g), true, false),
                    Some(_) if going && senses.walker_idle => (Walk::Clear, false, true),
                    Some(_) if going => (Walk::Keep, true, false),
                    _ => (Walk::Clear, false, arrived),
                };
                *self.tasks.last_mut()? = Task::Transport { goal, place, going, arrived };
                Some(Takt { walk, target: self.fire_target(senses), fire_freely: false })
            }
            Task::Attack { target, fighting, next_ms, limit, ordered } => {
                // The start's test for a weapon passes over a task an order made (`0x10026fe3`,
                // its `+0x54`, which the factory sets at `0x1003441a`).
                if !ordered && !senses.has_weapon {
                    return None;
                }
                let id = match target {
                    Some(id) => id,
                    None => senses.nearest(|s| s.hostile, f32::MAX)?.id,
                };
                let victim = *senses.find(id)?;
                if next_ms == 0.0 && !senses.starts_on(&victim) {
                    return None;
                }
                // Between picks a unit that nears its target has its guns on whatever is nearest, and
                // one that fights has them on what the last pick settled (`0x100272c9`).
                self.fire = if fighting { FireMode::Fixed(self.aim(id)) } else { FireMode::Nearest };
                let (mut fighting, mut next) = (fighting, next_ms);
                let walk = match self.kept_out(id, senses)? {
                    Some(walk) => walk,
                    None => self.assail(&victim, &mut fighting, &mut next, senses)?,
                };
                *self.tasks.last_mut()? =
                    Task::Attack { target: Some(id), fighting, next_ms: next, limit, ordered };
                Some(Takt { walk, target: self.fire_target(senses), fire_freely: true })
            }
        }
    }

    /// What the running attack on `id` has its guns on: that, or the building it is kept out of.
    fn aim(&self, id: i32) -> i32 {
        self.assault.inside.filter(|_| self.assault.besieging).unwrap_or(id)
    }

    /// The building whose contour the running attack may want at its next takt: the one it has asked
    /// its walker the way into.
    pub fn kept_out_of(&self) -> Option<i32> {
        self.assault.inside.filter(|_| matches!(self.assault.asked, Asked::In | Asked::Barred))
    }

    /// An attack on a unit that stands in a building, once its walker has answered (`0x10027a24`):
    /// taken, it goes in. Kept out, as a medium or a large unit is by the hall way's gates and an animal
    /// always, it goes to a corner of the building's contour drawn at random, its guns on its target;
    /// but with a building of another clan's and something between the two, on the building itself
    /// (`0x10027c3c`). Where all that stands between lets a shot by it stays where it is. `Some(None)`
    /// where there is nothing to answer, and `None` where the corner is refused too, which ends the
    /// attack ("contour unreacheble").
    fn kept_out(&mut self, id: i32, senses: &Senses) -> Option<Option<Walk>> {
        let asked = std::mem::take(&mut self.assault.asked);
        let out = match asked {
            Asked::Nothing => false,
            Asked::Barred => true,
            Asked::Corner if senses.walk_refused => return None,
            Asked::In | Asked::Corner => senses.walk_refused,
        };
        let Some(building) = self.assault.inside.filter(|_| out) else {
            if asked == Asked::In {
                self.assault.besieging = false;
                self.fire = FireMode::Fixed(id);
            }
            return Some(None);
        };
        let own = senses.find(building).is_some_and(|b| b.own);
        match if own { None } else { (senses.between.0)(id) } {
            Some(true) => return Some(Some(Walk::Clear)),
            met => self.assault.besieging = met.is_some(),
        }
        self.fire = FireMode::Fixed(self.aim(id));
        let ring = senses.rings.iter().find(|r| r.0 == building).map_or(&[][..], |r| &r.1);
        // The draw is over one less than the corners, so the last comes only of a draw of 1.
        let k = (self.random() * ring.len().saturating_sub(1) as f32) as usize;
        let Some(&corner) = ring.get(k) else { return Some(Some(Walk::Clear)) };
        self.assault.asked = Asked::Corner;
        Some(Some(Walk::To(corner, self.assault.speed)))
    }

    /// Where the running attack on `victim` sends its unit (`0x10027250`, `0x10027580`), its phase and
    /// its next pick with it; `None` ends it, its target become its own clan's.
    fn assail(
        &mut self,
        victim: &Seen,
        fighting: &mut bool,
        next: &mut f64,
        senses: &Senses,
    ) -> Option<Walk> {
        let (now, at) = (senses.now_ms, senses.position);
        let wait = |fighting: bool| match (senses.animal, fighting) {
            (false, _) => ATTACK_TIMER_MS,
            (true, true) => ATTACK_ANIMAL_FIGHTING_MS,
            (true, false) => ATTACK_ANIMAL_NEARING_MS,
        };
        // Right up to its target. The two times are taken from each other unsigned, so a shot
        // before the fight began is as good as one late in it (`0x10027355`-`0x1002735f`).
        let Assault { since_ms, inside: was_inside, besieging, .. } = self.assault;
        let early = (0.0..=CLOSE_IN_AFTER_MS).contains(&(self.fired_ms - since_ms));
        let close = *fighting
            && since_ms != 0.0
            && was_inside.is_none()
            && now - since_ms > CLOSE_IN_AFTER_MS
            && !early;
        if close {
            self.assault.since_ms = now;
            *next = self.timer(now, wait(true));
            for _ in 0..CLOSE_IN_TRIES {
                let (dx, dy) = (self.random() * 2.0 - 1.0, self.random() * 2.0 - 1.0);
                let point = victim.position + Vec3::new(dx, dy, 0.0) * CLOSE_IN_REACH;
                if senses.usable.at(point) {
                    return Some(Walk::To(point, GO_SPEED));
                }
            }
        }
        let across = |p: Vec3| p.truncate().distance(at.truncate());
        let done = if victim.building {
            self.assault.goal.is_some_and(|goal| across(goal) < ATTACK_BUILDING_REACHED)
        } else {
            senses.running_out
        };
        if !(close || done || senses.walker_idle || now >= *next) {
            return Some(Walk::Keep);
        }
        if victim.own {
            return None;
        }
        if victim.building {
            // The first its walker takes (`0x10027580`); with none of them the move fails, which the
            // last stands for here. It is walked to at the unit's speed and never neared: the pick
            // clears the nearing flag (`+0x64`, `0x1002777d`), so the fire control holds the
            // building from the first pick on, at any distance.
            let r = victim.radius;
            let mut point = victim.position;
            for _ in 0..ATTACK_TRIES {
                let d = r - ATTACK_BUILDING_INSIDE.0
                    + self.random() * (ATTACK_BUILDING_INSIDE.0 - ATTACK_BUILDING_INSIDE.1);
                let a = self.random() * std::f32::consts::TAU;
                point = victim.position + Vec3::new(a.cos(), a.sin(), 0.0) * d.max(0.0);
                if senses.usable.at(point) {
                    break;
                }
            }
            *fighting = true;
            *next = self.timer(now, wait(true));
            self.assault = Assault { goal: Some(point), ..Assault::default() };
            self.fire = FireMode::Fixed(victim.id);
            return Some(Walk::To(point, 1.0));
        }
        let point = self.goal_point(victim, was_inside, besieging, senses);
        // A unit is fought within `Attack_MaxFireDistance` of the unit itself across the ground, not
        // of the point (`0x10027841`-`0x10027897`), and neared beyond it.
        let was_fighting = *fighting;
        *fighting = across(victim.position) < ATTACK_MAX_FIRE_DISTANCE;
        if !*fighting {
            self.assault.since_ms = 0.0;
        } else if !was_fighting {
            self.assault.since_ms = now;
        }
        let speed = if *fighting { ATTACK_SPEED.0 + self.random() * ATTACK_SPEED.1 } else { 1.0 };
        *next = self.timer(now, wait(*fighting));
        self.assault.speed = speed;
        // A target that stands in a building is gone in after, by the hall way, to the vertex nearest
        // it on its node (`0x1002794f`-`0x10027a1f`).
        if let Some(Footing { building, vertex: Some(vertex) }) = victim.footing {
            self.assault.inside = Some(building);
            self.assault.asked = if senses.animal { Asked::Barred } else { Asked::In };
            self.fire = FireMode::Fixed(self.aim(victim.id));
            return Some(if senses.animal { Walk::Clear } else { Walk::Inside(building, vertex, speed) });
        }
        (self.assault.inside, self.assault.besieging) = (None, false);
        // The pick asks for the target itself (`0x10027ebc`), an animal's too; from the next takt on
        // it is what the pick settled that asks (`0x100272c9`).
        self.fire = FireMode::Fixed(victim.id);
        Some(Walk::To(point, speed))
    }

    /// The point an attack's pick draws about a unit (`0x10027f80`): 50 to 100 m short of it and up to
    /// 80 to one side, or, on 30% of an animal's picks, the target's own place, its walk being the one
    /// thing that turns its body. If at the last pick the target stood in a building, `was_inside`, it
    /// is the target's own place, or, with the unit's guns on that building and itself not in it, a
    /// point about the target.
    fn goal_point(
        &mut self,
        victim: &Seen,
        was_inside: Option<i32>,
        besieging: bool,
        senses: &Senses,
    ) -> Vec3 {
        if let Some(building) = was_inside {
            if !besieging || senses.on_building == Some(building) {
                return victim.position;
            }
            for _ in 0..FLUSHED_TRIES {
                let bearing = self.random() * 2.0 * std::f32::consts::TAU;
                let off = 2.0 * senses.radius + self.random() * FLUSHED_REACH;
                let point = victim.position + Vec2::from_angle(bearing).extend(0.0) * off;
                if senses.usable.at(point) {
                    return point;
                }
            }
        }
        if senses.animal && self.random() < ATTACK_ANIMAL_STRAIGHT {
            return victim.position;
        }
        let toward = (victim.position - senses.position).with_z(0.0).normalize_or(Vec3::Y);
        let aside = Vec3::new(-toward.y, toward.x, 0.0);
        let short = ATTACK_SHORT.0 + self.random() * ATTACK_SHORT.1;
        victim.position - toward * short + aside * ((self.random() * 2.0 - 1.0) * ATTACK_ASIDE)
    }

    /// A point of `pasture` to graze at (`0x1002cba0`): its centre plus a random share of the
    /// inner radius along x and along y, each held to at least [`MIGRATE_POINT_FLOOR`], so it
    /// lies in the square off the centre's +x, +y side, at the centre's own height. The first
    /// of [`MIGRATE_TRIES`] the walker takes; none with no pasture.
    ///
    /// STAND-IN: docs/31-packages/evidence/reactions.md#migrate-an-animals-pasture -- the walker
    /// takes a point once the path search finds the way to it (`0x1003bfdf`); here the areal under
    /// it, as a flyer's by none.
    fn graze(&mut self, pasture: Option<Pasture>, senses: &Senses) -> Option<Vec3> {
        let p = pasture?;
        for _ in 0..MIGRATE_TRIES {
            let u = self.random().max(MIGRATE_POINT_FLOOR);
            let v = self.random().max(MIGRATE_POINT_FLOOR);
            let point = p.centre + Vec3::new(u * p.inner, v * p.inner, 0.0);
            if senses.flyer || senses.usable.at(point) {
                return Some(point);
            }
        }
        None
    }

    /// A refit's start (slot 6, `0x1002e800`): it picks a dock ([`Senses::dock`]) and walks there
    /// along the building's hall way (`0x10001ab0`, `MakeInsideDest` taking the same first
    /// ground-level dock). With none, a walker fails ("No Where to reX..."); a flyer picks again
    /// by distance alone ([`Senses::dock_near`]) and goes first to the corner of the building's
    /// contour nearest it, failing with none ("No Where to reX(for flyeing)...").
    fn refit_start(&mut self, senses: &Senses) -> Option<Takt> {
        let now = senses.now_ms;
        let (dock, state, walk) = match senses.dock() {
            Some(d) => (*d, Refit::Walking, Walk::Inside(d.id, d.at, GO_SPEED)),
            None if senses.flyer => {
                let d = *senses.dock_near()?;
                (d, Refit::Landing, Walk::To(d.corner.unwrap_or(d.at), GO_SPEED))
            }
            None => return None,
        };
        *self.tasks.last_mut()? = Task::Reload { dock: Some((dock.id, dock.index)), state, since_ms: now };
        self.fire = FireMode::Nearest;
        Some(Takt { walk, target: self.fire_target(senses), fire_freely: false })
    }

    /// Where a refitted unit walks off to (`0x1002ee9b`-`0x1002efcb`): the first point of
    /// [`REFIT_LEAVE`]'s two squares about it that the walker takes ([`Senses::takes`], the go
    /// `0x10001960` handing each to `SetTarget`); none from either.
    fn refit_leave(&mut self, senses: &Senses) -> Option<Vec3> {
        let at = senses.position;
        for (reach, tries) in REFIT_LEAVE {
            for _ in 0..tries {
                let (dx, dy) = (self.random() * 2.0 - 1.0, self.random() * 2.0 - 1.0);
                let p = at + Vec3::new(dx * reach, dy * reach, 0.0);
                if senses.takes.at(p) {
                    return Some(p);
                }
            }
        }
        None
    }

    /// Where an escape with no building to keep off goes: the first point of the rings about the
    /// unit inside the map by 100 and on an areal its walker takes (`0x1002ba78`-`0x1002bfae`).
    fn leave_point(&mut self, senses: &Senses, at: Vec3) -> Option<Vec3> {
        let (lo, hi) = senses.bounds;
        let inside = |p: Vec3| (0..2).all(|a| p[a] > lo[a] + ROAM_INSET && p[a] < hi[a] - ROAM_INSET);
        LEAVE_RINGS.into_iter().flat_map(|(tries, reach)| std::iter::repeat_n(reach, tries)).find_map(
            |reach| {
                let (dx, dy) = (self.random() * 2.0 - 1.0, self.random() * 2.0 - 1.0);
                let p = at + Vec3::new(dx * reach, dy * reach, 0.0);
                (inside(p) && senses.usable.at(p)).then_some(p)
            },
        )
    }

    /// The first of up to 150 random points at least 100 inside the map that lies on a usable
    /// areal (`0x10030ed2`); with none, the last point tried, which the go is handed all the
    /// same (`0x10030fcb`-`0x10030fff`) and the walker refuses, so the unit holds and its next
    /// plan roams again.
    fn roam(&mut self, senses: &Senses, at: Vec3) -> Vec3 {
        let (lo, hi) = senses.bounds;
        let pick = |me: &mut Self, a: usize| {
            let (from, to) = (lo[a] + ROAM_INSET, hi[a] - ROAM_INSET);
            if to > from { from + me.random() * (to - from) } else { (lo[a] + hi[a]) / 2.0 }
        };
        let mut point = at;
        for _ in 0..ROAM_TRIES {
            point = Vec3::new(pick(self, 0), pick(self, 1), at.z);
            if senses.usable.at(point) {
                break;
            }
        }
        point
    }

    /// A build's takt before it sets off for its site (docs/32, "Building a building"): the choice
    /// between the site and a trip for ore, the walk to the ore, and the loading. `None` when it
    /// has too little to build with and there is nowhere to load, which ends the task.
    fn build_ore_takt(
        &mut self,
        type_word: u32,
        site: [f32; 4],
        state: BuildState,
        senses: &Senses,
    ) -> Option<(Walk, BuildState)> {
        let BuildOre { held, cost, holder: picked, source } = senses.ore;
        let to_site = (Walk::To(Vec3::new(site[0], site[1], site[2]), BUILD_SPEED), BuildState::Going);
        // The chooser (`0x10028ff0`): a mine is never fetched for.
        let choose = || {
            if type_word == MINE || held >= BUILDING_COST {
                return Some(to_site);
            }
            source.map(|(holder, place)| {
                (Walk::Inside(holder, place, TRANSPORT_SPEED), BuildState::ToOre { holder })
            })
        };
        match (state, picked) {
            // Its walker done, wherever that leaves it, it loads from the next takt on
            // (`0x10028e28`).
            (BuildState::ToOre { holder }, Some((_, true))) => Some(if senses.walker_idle {
                (Walk::Clear, BuildState::Loading { holder, since_ms: senses.now_ms })
            } else {
                (Walk::Keep, state)
            }),
            // No more than the holder has nor than the building asks for (`0x10028c24`-`0x10028d3b`):
            // the builder's own `MaximumOre` is not looked at.
            (BuildState::Loading { holder, since_ms }, Some((there, _))) => {
                let rate = crate::economy::TRANSPORT_ORE_PER_SECOND;
                let load = (rate * ((senses.now_ms - since_ms) / 1000.0) as f32)
                    .min(there)
                    .min(cost - held)
                    .max(0.0);
                self.loaded = Some((holder, load));
                Some(if held + load >= cost {
                    to_site
                } else {
                    (Walk::Clear, BuildState::Loading { holder, since_ms: senses.now_ms })
                })
            }
            // Only starting, or its holder gone or, on the way there, another clan's: it chooses
            // again (`0x10028bfc`, `0x10028e46`).
            _ => choose(),
        }
    }

    /// A minerals search's takt (docs/31, "Search minerals"): its start (slot 6, `0x10030280`),
    /// then slot 7 (`0x10030300`). It plans again when its lode is found by another
    /// (`0x100303a5`), when its timer fires with no lode picked (`0x100303c9`), and when its walker
    /// comes idle more than [`LODE_FOUND_WITHIN`] from the lode; idle nearer than that it has found
    /// it, and ends. A flyer's first idle only sets the landing flag and plans the same walk again
    /// (`0x10030412`).
    fn minerals_takt(
        &mut self,
        lode: Option<usize>,
        next_ms: f64,
        landing: bool,
        started: bool,
        senses: &Senses,
    ) -> Option<Walk> {
        let (mut lode, mut next_ms, mut landing) = (lode, next_ms, landing);
        let picked = lode.and_then(|i| senses.lodes.get(i));
        let across = |l: &Lode| l.position.truncate().distance(senses.position.truncate());
        let plan = if !started {
            next_ms = self.timer(senses.now_ms, SEARCH_RESCAN_MS);
            landing = !senses.flyer;
            true
        } else if picked.is_some_and(|l| l.found) {
            true
        } else if picked.is_none() && senses.now_ms > next_ms {
            next_ms = self.timer(senses.now_ms, SEARCH_RESCAN_MS);
            true
        } else if !senses.walker_idle {
            false
        } else if landing && picked.is_some_and(|l| across(l) <= LODE_FOUND_WITHIN) {
            self.found = lode;
            return None;
        } else {
            landing = true;
            true
        };
        let mut walk = Walk::Keep;
        if plan {
            // Slot 15 (`0x1003070e`-`0x100307ea`): the nearest not found across the ground, the
            // first of equals, its z 0 as the game keeps every lode's; with none it roams.
            let unfound = senses.lodes.iter().enumerate().filter(|(_, l)| !l.found);
            lode = unfound.min_by(|(_, a), (_, b)| across(a).total_cmp(&across(b))).map(|(i, _)| i);
            let goal = match lode {
                Some(i) => senses.lodes[i].position.with_z(0.0),
                None => self.roam(senses, senses.position),
            };
            walk = Walk::To(goal, GO_SPEED);
        }
        *self.tasks.last_mut()? =
            Task::Search { search: Search::Minerals(lode), next_ms, building: None, landing, started: true };
        Some(walk)
    }

    /// A capture search's takt (docs/31, "The capture, tick by tick"): its start, then slot 7.
    /// `None` when it ends or refuses its target.
    fn capture_takt(
        &mut self,
        search: Search,
        next_ms: f64,
        building: Option<i32>,
        landing: bool,
        started: bool,
        senses: &Senses,
    ) -> Option<Walk> {
        let now = senses.now_ms;
        let (mut building, mut landing, mut next_ms) = (building, landing, next_ms);
        let walk = if !started {
            // Slot 3 (`0x10030110`): a logic id must be another clan's building, not a main
            // teleport, for a unit of size class 2 at most; a mask with the top bit wants the
            // same size. The timer is 15 s and up to 15, or 3 and up to 3 by type.
            let rescan = match search {
                Search::Building(id) => {
                    let b = senses.find(id)?;
                    if id as u32 & BUILDING_BIT == 0
                        || !b.building
                        || b.own
                        || b.type_word == MAIN_TELEPORT
                        || senses.size_class > CAPTURE_SIZE_MAX
                    {
                        return None;
                    }
                    building = Some(id);
                    SEARCH_RESCAN_MS
                }
                Search::Capture(mask) if mask & BUILDING_BIT != 0 => {
                    if senses.size_class > CAPTURE_SIZE_MAX {
                        return None;
                    }
                    CAPTURE_RESCAN_MS
                }
                _ => SEARCH_RESCAN_MS,
            };
            next_ms = self.timer(now, rescan);
            // Slot 6 (`0x10030280`): the landing flag from `CanFly`, then a plan.
            landing = !senses.flyer;
            self.plan_capture(search, &mut building, &mut landing, senses)
        } else {
            // Slot 7 (`0x10030300`): a building picked and gone or turned the unit's ends a
            // single building, and a search by type plans the next with the landing flag as it
            // stands (`0x1003036b`), so a flyer that has just taken one from its pod walks from
            // there into the next without landing at its corner; one still another clan's skips
            // the timer.
            let picked = building.map(|id| senses.find(id).filter(|b| !b.own).is_some());
            match picked {
                Some(false) => match search {
                    Search::Building(_) => return None,
                    _ => {
                        building = None;
                        self.plan_capture(search, &mut building, &mut landing, senses)
                    }
                },
                Some(true) if !senses.walker_idle => Walk::Keep,
                // A flyer at its corner sets the flag and walks in (`0x10030412`); one on the pod
                // asks again; a walk in refused sends a flyer to the corner, the flag cleared, and
                // anyone else to roam, within the one plan (`0x10030956`, `0x1003098b`).
                Some(true) => {
                    landing |= senses.flyer;
                    self.plan_capture(search, &mut building, &mut landing, senses)
                }
                None if now >= next_ms || senses.walker_idle => {
                    let rescan = if matches!(search, Search::Capture(m) if m & BUILDING_BIT != 0) {
                        CAPTURE_RESCAN_MS
                    } else {
                        SEARCH_RESCAN_MS
                    };
                    next_ms = self.timer(now, rescan);
                    self.plan_capture(search, &mut building, &mut landing, senses)
                }
                None => Walk::Keep,
            }
        };
        *self.tasks.last_mut()? = Task::Search { search, next_ms, building, landing, started: true };
        Some(walk)
    }

    /// A capture's plan (slot 15, `0x100306f0`): a search by type picks the nearest building of
    /// its mask no other clan's but another's, finished, no bridge or main teleport, across the
    /// ground with a generator at half; a walker, or a flyer to walk in, goes to its pod; a
    /// flyer first to its contour's nearest vertex; a search by type with nothing to take
    /// retreats ([`Behaviour::retreat`]); otherwise it roams.
    fn plan_capture(
        &mut self,
        search: Search,
        building: &mut Option<i32>,
        landing: &mut bool,
        senses: &Senses,
    ) -> Walk {
        let at = senses.position;
        if let Search::Capture(mask) = search {
            let finished = |id: i32| senses.places.iter().find(|p| p.id == id).is_none_or(|p| p.complete);
            let weight = |s: &Seen| {
                let d = s.position.truncate().distance(at.truncate());
                if s.type_word == GENERATOR { d / 2.0 } else { d }
            };
            *building = senses
                .seen
                .iter()
                .filter(|s| {
                    s.building
                        && !s.own
                        && s.type_word & !mask & 0x7fff_ffff == 0
                        && s.type_word != BRIDGE
                        && s.type_word != MAIN_TELEPORT
                        && finished(s.id)
                })
                .min_by(|a, b| weight(a).total_cmp(&weight(b)))
                .map(|s| s.id);
        }
        if let Some(id) = *building {
            let places = senses.places.iter().find(|p| p.id == id);
            // `MakeInsideDest` (`0x10001270`): a finished building with a pod, a small unit.
            let refused = senses.walk_refused && self.walked_in;
            self.walked_in = false;
            if (!senses.flyer || *landing) && !refused {
                let pod = places
                    .filter(|p| p.complete && senses.size_class <= CAPTURE_SIZE_MAX)
                    .and_then(|p| p.pod);
                if let Some(pod) = pod {
                    *landing = true;
                    self.walked_in = true;
                    return Walk::Inside(id, pod, GO_SPEED);
                }
            }
            if senses.flyer {
                *landing = false;
                let across = |p: &Vec3| p.truncate().distance(at.truncate());
                let corner =
                    places.and_then(|p| p.contour.iter().min_by(|a, b| across(a).total_cmp(&across(b))));
                if let Some(&corner) = corner {
                    return Walk::To(corner, GO_SPEED);
                }
            }
        }
        if matches!(search, Search::Capture(_))
            && building.is_none()
            && let Some(away) = Self::retreat(senses)
        {
            return Walk::To(away, GO_SPEED);
        }
        Walk::To(self.roam(senses, at), GO_SPEED)
    }

    /// A search by type with nothing to take (`0x10030afb`-`0x10030d20`, with `+0x5c` set, `+0x60`
    /// clear and `+0x6c` −1): it sums the offsets to the unit from each hostile warrior, builder
    /// and transport the clan knows within [`RETREAT_RANGE`] across the ground, takes that sum's
    /// direction across the ground (none where they cancel, `0x10021070`), and tries the points
    /// 50, 53, … 299 along it for the first on a usable areal. The point is that distance times
    /// the direction, and never added to the unit's position, so it lies within 300 of the map's
    /// corner (docs/31, "Where a search looks"). `None` where no point is usable.
    fn retreat(senses: &Senses) -> Option<Vec3> {
        let at = senses.position;
        let sum = senses
            .seen
            .iter()
            .filter(|s| s.hostile && !s.building && s.type_word & !HUNTED_TYPES == 0)
            .filter(|s| s.position.truncate().distance(at.truncate()) <= RETREAT_RANGE)
            .fold(glam::Vec2::ZERO, |sum, s| sum + (at - s.position).truncate());
        let way = sum.normalize_or_zero();
        let (first, step, end) = RETREAT_STEPS;
        (first..end)
            .step_by(step as usize)
            .map(|k| (way * k as f32).extend(0.0))
            .find(|&p| senses.usable.at(p))
    }

    /// Where an upgrade of building `it` goes (`0x100338a0`), about its construction sphere
    /// and across the ground: `Some(None)` for a builder already between the two of
    /// [`UPGRADE_HERE`] past the sphere, which takes no walk; otherwise the first of
    /// [`UPGRADE_TRIES`] points that the walker takes, each at a random bearing and
    /// [`UPGRADE_RING`] past the sphere; and `None` when it takes none, which fails the task's
    /// start (*"\*\*\* Error!!! Cannot find place where to upgrade"*, `0x10033a11`).
    ///
    /// The draws are the behaviour's random source and the walker's taking a point is its areal
    /// alone, the stand-ins [`Self::random`] and [`Self::graze`] name.
    fn beside(&mut self, it: &Seen, senses: &Senses) -> Option<Option<Vec3>> {
        let (centre, r) = senses.spheres.of(it);
        let off = senses.position.truncate().distance(centre.truncate());
        if off > r + UPGRADE_HERE.0 && off < r + UPGRADE_HERE.1 {
            return Some(None);
        }
        for _ in 0..UPGRADE_TRIES {
            let a = self.random() * UPGRADE_TURN;
            let reach = self.random() * UPGRADE_RING.1 + r + UPGRADE_RING.0;
            let spot = centre + Vec3::new(a.cos(), a.sin(), 0.0) * reach;
            if senses.flyer || senses.usable.at(spot) {
                return Some(Some(spot));
            }
        }
        None
    }
}

/// A round frame's flags (`+116`) the distance score skips the distance for: bit `0x10` scores
/// 1.1, bit 8 1.0 (`0x1001b9f0`).
pub const SCORE_FLAG_ANYWHERE_HIGH: i32 = 0x10;
pub const SCORE_FLAG_ANYWHERE: i32 = 0x8;
pub const SCORE_ANYWHERE_HIGH: f32 = 1.1;
/// The ramp a score rises over from 0: 5 m, and none for an animal (`+0x44`, `0x1001b5e0`).
pub const SCORE_RAMP: f32 = 5.0;

/// The share of its sphere's radius an AI unit's line of fire starts out from the centre
/// (`Behavior.dll:0x10024512`, the 0.7 at `0x10059968`).
pub const LINE_FROM: f32 = 0.7;

/// The two ends of the line an AI unit must have clear before any of its guns fires
/// (`Behavior.dll:0x10024464`–`0x1002468b`). `from` is the sphere of the node its first turret
/// sits on, and `to` the sphere of the target's node the fight module aims at, each the
/// node's own as interface `0x20` slot 3 answers it for one node (`0x10016100`, `0x10016050`).
/// The line runs between the centres, started [`LINE_FROM`] of the first radius out and
/// stopped the whole of the second short — unless those two lengths together reach the
/// distance between the centres, when it runs centre to centre.
pub fn fire_line(from: (Vec3, f32), to: (Vec3, f32)) -> (Vec3, Vec3) {
    let (mut a, mut b) = (from.0, to.0);
    let out = from.1 * LINE_FROM;
    if out + to.1 < a.distance(b) {
        a += (b - a).normalize_or_zero() * out;
        b -= (b - a).normalize_or_zero() * to.1;
    }
    (a, b)
}

/// What a target's motion takes off an unguided round's score, in m/s: √3 times its speed across
/// the line from the unit, the part of its `velocity` (property `0x27`, its last step's) along
/// the horizontal square to the line between the two origins (`Behavior.dll:0x10024385`–
/// `0x10024422`). One that stands, or comes straight on, takes nothing off. It is written over
/// the unit's height above its target, which the module works out first (`0x10024381`) and uses
/// for the line's direction alone.
pub fn crossing(unit: Vec3, target: Vec3, velocity: Vec3) -> f32 {
    let line = (unit - target).normalize_or_zero();
    3.0_f32.sqrt() * line.cross(Vec3::Z).dot(velocity).abs()
}

/// The fight module's distance score (`0x1001b9f0`): for a round whose frame flags carry bit
/// `0x10`, 1.1, and bit 8, 1.0, wherever the target stands; otherwise 0 to 1 over the first
/// `ramp` m, 1 out to (v + 1) ÷ 2, 0 at 2 (v + 1), times 1 − `crossing` ÷ v, what the target's
/// motion takes off ([`crossing`]).
pub fn distance_score(distance: f32, crossing: f32, round_speed: f32, flags: i32, ramp: f32) -> f32 {
    if flags & SCORE_FLAG_ANYWHERE_HIGH != 0 {
        return SCORE_ANYWHERE_HIGH;
    }
    if flags & SCORE_FLAG_ANYWHERE != 0 {
        return 1.0;
    }
    let v = round_speed.max(1e-3);
    let (hold, gone) = ((v + 1.0) / 2.0, 2.0 * (v + 1.0));
    let score = if distance < ramp {
        distance / ramp
    } else if distance <= hold {
        1.0
    } else if distance < gone {
        (gone - distance) / (gone - hold)
    } else {
        0.0
    };
    score * (1.0 - crossing / v)
}

/// An AI gun's wait before its next shot (`0x1001b5ec`): 30 ÷ the magazine s plus up to
/// as much again for a magazine of more than 2, otherwise 0.5 s plus up to 1.5; `random`
/// 0..1.
///
/// The magazine is read as an **unsigned** number (`0x1001b561`-`0x1001b571`, its high word put
/// to 0 before the load), so an unlimited one, −1, is 4,294,967,295 and waits nothing: a gun with
/// no magazine fires as fast as its stroke and its interval let it. *Seen*: C00 M02's medusa spits
/// every 0.83 s (docs/29-weapons/, "How the AI fires").
pub fn fire_wait_ms(magazine: i32, random: f32) -> f64 {
    let magazine = magazine as u32;
    let seconds = if magazine > 2 {
        let base = 30.0 / magazine as f32;
        base + random * base
    } else {
        0.5 + random * 1.5
    };
    f64::from(seconds) * 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(id: i32, x: f32, y: f32) -> Seen {
        Seen {
            id,
            position: Vec3::new(x, y, 0.0),
            radius: 3.0,
            type_word: 0x0100_8000,
            building: false,
            own: false,
            hostile: false,
            sensed: true,
            worth: Worth::default(),
            footing: None,
        }
    }

    fn senses<'a>(seen: &'a [Seen], now_ms: f64, at: Vec3, idle: bool) -> Senses<'a> {
        Senses {
            now_ms,
            position: at,
            seen,
            places: &[],
            lodes: &[],
            ore: BuildOre::default(),
            docks: &[],
            on_building: None,
            condition: Condition::default(),
            size_class: 2,
            radius: 3.0,
            flyer: false,
            bounds: ([0.0; 2], [2000.0; 2]),
            usable: Usable::ANYWHERE,
            takes: Usable::ANYWHERE,
            has_weapon: true,
            has_beam: true,
            mobile: true,
            walker_idle: idle,
            running_out: idle,
            walk_refused: false,
            on_way: false,
            neutral: false,
            building: false,
            animal: false,
            pastures: Pastures::NONE,
            spheres: Spheres::NONE,
            clearing: Clearing::NONE,
            rings: &[],
            between: Between::NOTHING,
        }
    }

    const WARRIOR: u32 = 0x0100_8000;

    fn place_patrol(x: f32, y: f32) -> Order {
        Order { code: orders::PATROL, parameter: 0, target: Target::Place([x, y, 0.0]) }
    }

    /// A tiny or small unit told to guard another clan's building captures it first, leaves it and
    /// guards it again, where that is its only order (`0x1002d92a`-`0x1002db7f`); with another
    /// waiting its patrol just ends, and a medium unit goes round the building as any guard does.
    #[test]
    fn a_small_guard_of_another_clans_building_takes_it_leaves_it_and_guards_it_again() {
        let id = -2_147_483_642;
        let ring =
            vec![Vec3::new(80.0, 80.0, 0.0), Vec3::new(120.0, 80.0, 0.0), Vec3::new(100.0, 120.0, 0.0)];
        let centre = Seen { building: true, type_word: 0x8000_0400, radius: 30.0, ..unit(id, 100.0, 100.0) };
        let pod = Vec3::new(100.0, 100.0, 5.0);
        let places = [Places { id, complete: true, pod: Some(pod), contour: ring.clone() }];
        let rings = [(id, ring)];
        let guard = Order { code: orders::PATROL, parameter: 45, target: Target::LogicId(id) };
        let takt = |b: &mut Behaviour, size_class: u8, own: bool, now: f64| {
            let seen = [Seen { own, ..centre }];
            let sphere = |_: i32| Some((centre.position, 40.0));
            let s = senses(&seen, now, Vec3::ZERO, true);
            b.takt(&Senses { size_class, places: &places, rings: &rings, spheres: Spheres(&sphere), ..s })
        };

        let mut small = Behaviour::new(5);
        small.order(&guard);
        assert!(matches!(takt(&mut small, 2, false, 0.0).walk, Walk::To(..)), "its start walks its loop");
        let t = takt(&mut small, 2, false, 500.0);
        assert_eq!(t.walk, Walk::Inside(id, pod, GO_SPEED), "and its first takt sends it to the pod");
        let is = |t: &Task| match *t {
            Task::Search { search: Search::Building(b), .. } => (orders::SEARCH, b, 0.0),
            Task::Leave { from: Some(b), .. } => (orders::LEAVE, b, 0.0),
            Task::Patrol { guarded: Guarded::Building(b), radius, .. } => (orders::PATROL, b, radius),
            ref other => panic!("{other:?}"),
        };
        let queue = |b: &Behaviour| b.tasks.iter().rev().map(is).collect::<Vec<_>>();
        assert_eq!(
            queue(&small),
            [(orders::SEARCH, id, 0.0), (orders::LEAVE, id, 0.0), (orders::PATROL, id, 45.0)]
        );
        // The building taken, it walks out of it and goes round it.
        takt(&mut small, 2, true, 1000.0);
        assert_eq!(queue(&small), [(orders::LEAVE, id, 0.0), (orders::PATROL, id, 45.0)]);
        takt(&mut small, 2, true, 1500.0);
        takt(&mut small, 2, true, 2000.0);
        assert_eq!(queue(&small), [(orders::PATROL, id, 45.0)]);

        let mut busy = Behaviour::new(5);
        busy.order(&guard);
        busy.insert_order(&place_patrol(500.0, 500.0), orders::INSERT_TO_END);
        takt(&mut busy, 2, false, 0.0);
        takt(&mut busy, 2, false, 500.0);
        assert!(
            matches!(busy.tasks[..], [Task::Patrol { guarded: Guarded::Place(_), .. }]),
            "{:?}",
            busy.tasks
        );

        let mut medium = Behaviour::new(5);
        medium.order(&guard);
        for k in 0..4 {
            takt(&mut medium, 3, false, f64::from(k) * 500.0);
        }
        assert_eq!(queue(&medium), [(orders::PATROL, id, 45.0)]);
    }

    fn attack(id: i32) -> Order {
        Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(id) }
    }

    /// A unit that has fought its target for 10 s goes right up to it, within 27.5 m on each axis,
    /// unless its last shot fell in those 10 s (`0x10027322`-`0x10027410`): having fired later, or not
    /// at all since the fight began, and never while it nears it.
    #[test]
    fn an_attacker_goes_right_up_to_a_unit_it_has_fought_for_10_s() {
        let close = |shots: &[f64], x: f32| {
            let enemy = [Seen { hostile: true, ..unit(7, x, 0.0) }];
            let mut b = Behaviour::new(3);
            b.order(&attack(7));
            let mut at = Vec::new();
            for k in 1..=300 {
                let now = f64::from(k) * 100.0;
                if shots.contains(&now) {
                    b.fired_ms = now;
                }
                let walk = b.takt(&senses(&enemy, now, Vec3::ZERO, false)).walk;
                if let Walk::To(p, speed) = walk
                    && (p - enemy[0].position).abs().max_element() <= CLOSE_IN_REACH
                {
                    assert_eq!(speed, GO_SPEED);
                    at.push(now);
                }
            }
            at
        };
        assert_eq!(close(&[], 150.0), [10_200.0, 20_300.0], "never fired since it came within range");
        assert_eq!(close(&[5000.0], 150.0), [], "its last shot early in the fight");
        assert_eq!(close(&[5000.0, 15_000.0], 150.0), [15_000.0], "its last shot late in it");
        assert_eq!(close(&[], 400.0), [], "nearing");
    }

    /// The way into a building an attacker takes after a unit that stands in it, its walker's answer
    /// and what the attacker does when it is kept out (`0x1002794f`-`0x10027ee9`).
    #[test]
    fn an_attacker_follows_a_unit_into_a_building_or_fires_on_the_building_that_keeps_it_out() {
        let (hall, vertex) = (-9, Vec3::new(100.0, 2.0, 3.0));
        let footing = Some(Footing { building: hall, vertex: Some(vertex) });
        let enemy = Seen { hostile: true, footing, ..unit(7, 100.0, 0.0) };
        let building = |own: bool| Seen { building: true, own, radius: 40.0, ..unit(hall, 100.0, 0.0) };
        let ring = [Vec3::new(60.0, -40.0, 0.0), Vec3::new(140.0, -40.0, 0.0), Vec3::new(100.0, 40.0, 0.0)];
        let rings = [(hall, ring.to_vec())];
        let run = |own: bool, met: Option<bool>, refused: bool| {
            let seen = [enemy, building(own)];
            let mut b = Behaviour::new(3);
            b.order(&attack(7));
            let t = b.takt(&senses(&seen, 100.0, Vec3::ZERO, true));
            assert!(matches!(t.walk, Walk::Inside(b, p, s) if (b, p) == (hall, vertex) && s >= 0.7), "{t:?}");
            assert_eq!(b.kept_out_of(), Some(hall));
            let between = |_: i32| met;
            let after = |walk_refused: bool, now: f64| Senses {
                walk_refused,
                rings: &rings,
                between: Between(&between),
                ..senses(&seen, now, Vec3::ZERO, false)
            };
            let t = b.takt(&after(refused, 200.0));
            (t.walk, b.fire, b.takt(&after(false, 300.0)).walk, b)
        };
        let corner = |w: Walk| matches!(w, Walk::To(p, _) if ring[..2].contains(&p));
        let (walk, fire, then, _) = run(false, Some(false), false);
        assert_eq!((walk, fire, then), (Walk::Keep, FireMode::Fixed(7), Walk::Keep), "taken, it goes in");
        let (walk, fire, then, _) = run(false, Some(false), true);
        assert!(corner(walk) && fire == FireMode::Fixed(hall) && then == Walk::Keep, "{walk:?} {fire:?}");
        let (walk, fire, ..) = run(false, None, true);
        assert!(corner(walk) && fire == FireMode::Fixed(7), "nothing between: {walk:?} {fire:?}");
        let (walk, fire, ..) = run(true, Some(false), true);
        assert!(corner(walk) && fire == FireMode::Fixed(7), "its own clan's: {walk:?} {fire:?}");
        let (walk, fire, ..) = run(false, Some(true), true);
        assert_eq!((walk, fire), (Walk::Clear, FireMode::Fixed(7)), "leaves alone between");
        // A corner refused too ends the attack.
        let (.., mut b) = run(false, Some(false), true);
        b.assault.asked = Asked::Corner;
        b.takt(&Senses { walk_refused: true, ..senses(&[enemy, building(false)], 400.0, Vec3::ZERO, false) });
        assert_eq!(b.task(), Task::Stop);

        // Out of the building again, it is gone for where it stands, or, by a unit that was firing on
        // the building, about it: twice its own sphere off and up to 100 m more.
        let out = [Seen { footing: None, ..enemy }];
        for besieged in [false, true] {
            let (.., mut b) = run(false, Some(false), besieged);
            let t = b.takt(&senses(&out, 30_000.0, Vec3::ZERO, true));
            let Walk::To(p, _) = t.walk else { panic!("{t:?}") };
            let off = p.distance(enemy.position);
            assert!(if besieged { (6.0..=106.0).contains(&off) } else { off == 0.0 }, "{off}");
            assert_eq!(b.fire, FireMode::Fixed(7));
        }

        // An animal goes in to nobody.
        let seen = [enemy, building(false)];
        let mut medusa = Behaviour::new(3);
        medusa.order(&attack(7));
        let animal = Senses { animal: true, rings: &rings, ..senses(&seen, 100.0, Vec3::ZERO, true) };
        assert_eq!(medusa.takt(&animal).walk, Walk::Clear);
        assert!(corner(medusa.takt(&Senses { now_ms: 200.0, walker_idle: false, ..animal }).walk));
    }

    /// A unit in a ruin starts an attack only on a unit in the same ruin, whoever gave it, and on any
    /// building (`0x1002718f`-`0x100271fa`).
    #[test]
    fn a_unit_in_a_ruin_attacks_no_unit_outside_it() {
        let ruin = Seen { building: true, type_word: RUIN, ..unit(-3, 0.0, 0.0) };
        let within = |building: i32| Some(Footing { building, vertex: None });
        let attacks = |on_building: Option<i32>, footing: Option<Footing>, ordered: bool| {
            let seen = [ruin, Seen { hostile: true, footing, ..unit(7, 60.0, 0.0) }];
            let mut b = Behaviour::new(3);
            if ordered {
                b.order(&attack(7));
            }
            (1..40).any(|k| {
                b.takt(&Senses { on_building, ..senses(&seen, f64::from(k) * 100.0, Vec3::ZERO, true) });
                matches!(b.task(), Task::Attack { .. })
            })
        };
        for ordered in [false, true] {
            assert!(attacks(None, None, ordered));
            assert!(attacks(Some(-3), within(-3), ordered));
            assert!(!attacks(Some(-3), None, ordered));
            assert!(!attacks(Some(-3), within(-4), ordered));
        }
    }

    /// An attack ends at the pick that finds its target its own clan's (`0x100275fb`-`0x10027601`).
    #[test]
    fn an_attack_on_a_building_ends_once_its_clan_has_taken_it() {
        let mut bunker = Seen { building: true, hostile: true, radius: 50.0, ..unit(-9, 600.0, 0.0) };
        let mut b = Behaviour::new(3);
        b.order(&attack(-9));
        b.takt(&senses(&[bunker], 0.0, Vec3::ZERO, true));
        assert!(matches!(b.task(), Task::Attack { .. }));
        (bunker.own, bunker.hostile) = (true, false);
        b.takt(&senses(&[bunker], 500.0, Vec3::ZERO, true));
        assert_eq!(b.task(), Task::Stop);
    }

    /// The camouflage a run of takts leaves sent, `seen` standing still, from `from` s to `to`.
    fn cloak(b: &mut Behaviour, seen: &[Seen], from: f64, to: f64) -> bool {
        let mut ms = from * 1000.0;
        while ms <= to * 1000.0 {
            b.takt(&senses(seen, ms, Vec3::ZERO, true));
            ms += 50.0;
        }
        b.camouflage
    }

    #[test]
    fn a_unit_hides_while_every_hostile_it_sees_is_past_150_and_its_guns_have_been_still_10_seconds() {
        let far = Seen { hostile: true, sensed: true, ..unit(9, 200.0, 0.0) };
        let near = Seen { position: Vec3::new(149.0, 0.0, 40.0), ..far };
        // Standing by, so that no contact becomes an attack, whose start would turn it off.
        let stands_by = || {
            let mut b = Behaviour::new(3);
            b.insert_order(
                &Order { code: orders::STAYGROUND, parameter: 0, target: Target::NotDefined },
                orders::INSERT_REPLACE,
            );
            b
        };
        // Its fire control's time starts at 0, so nothing hides in a mission's first 10 s; after
        // them the check comes every 0.96 to 1.9 s, on the unit takt's timer's 0.45 to 0.9.
        let mut b = stands_by();
        assert!(!cloak(&mut b, &[far], 0.0, 9.9));
        assert!(cloak(&mut b, &[far], 9.95, 13.0));
        assert_eq!(b.take_camouflage(), Some(true));
        // Asked the same again it sends nothing, so what turned the shield off since stands.
        assert!(cloak(&mut b, &[far], 13.0, 20.0));
        assert_eq!(b.take_camouflage(), None);
        // One within 150 across the ground shows it, whatever its height, and so does losing
        // the last of them from the radar; a hostile building is on no list.
        assert!(!cloak(&mut b, &[far, near], 20.0, 23.0));
        assert_eq!(b.take_camouflage(), Some(false));
        assert!(cloak(&mut b, &[far], 23.0, 26.0));
        assert!(!cloak(&mut b, &[Seen { sensed: false, ..far }], 26.0, 29.0));
        assert!(!cloak(&mut b, &[Seen { building: true, ..far }], 29.0, 32.0));
        // A shot shows it for ten seconds.
        assert!(cloak(&mut b, &[far], 32.0, 35.0));
        b.fired_ms = 35_000.0;
        assert!(!cloak(&mut b, &[far], 35.0, 44.9));
        assert!(cloak(&mut b, &[far], 45.0, 48.0));
        // A new task's start shows it at once, and one behind it does not.
        let stop = Order { code: orders::STAYGROUND, parameter: 0, target: Target::NotDefined };
        assert!(b.insert_order(&stop, orders::INSERT_TO_END) && b.camouflage);
        assert!(b.insert_order(&stop, orders::INSERT_TO_START) && !b.camouflage);
        // A neutral clan's unit leaves the check before it, and a building has none.
        for which in [|s: &mut Senses| s.neutral = true, |s: &mut Senses| s.building = true] {
            let mut b = stands_by();
            for k in 0..400 {
                let seen = [far];
                let mut s = senses(&seen, f64::from(k) * 50.0, Vec3::ZERO, true);
                which(&mut s);
                b.takt(&s);
            }
            assert!(!b.camouflage);
        }
    }

    #[test]
    fn a_unit_fights_shown_until_its_attack_has_run_ten_silent_seconds_out_of_150() {
        // Idle, it takes the contact up at its check, and the attack's start turns off what the
        // check had just turned on (`0x10017fdd`, `0x10017bcf`); the attack running, the next
        // check hides it again.
        let far = Seen { hostile: true, sensed: true, ..unit(9, 200.0, 0.0) };
        let mut b = Behaviour::new(3);
        b.takt(&senses(&[far], 20_000.0, Vec3::ZERO, true));
        assert!(matches!(b.task(), Task::Attack { .. }) && !b.camouflage);
        assert!(cloak(&mut b, &[far], 20.05, 23.0));
    }

    #[test]
    fn a_shut_down_unit_neither_moves_aims_nor_takes_up_a_fight() {
        let enemy = Seen { hostile: true, ..unit(9, 100.0, 0.0) };
        let mut b = Behaviour::new(3);
        assert!(
            b.insert_order(&Order { code: orders::SHUTDOWN, parameter: 0, target: Target::NotDefined }, 3)
        );
        let t = b.takt(&senses(&[enemy], 0.0, Vec3::ZERO, true));
        assert_eq!((t.walk, t.target, b.task()), (Walk::Clear, None, Task::Shutdown));
        assert!(b.take_fight_reset() && !b.take_fight_reset(), "its start resets the fight module, once");
    }

    #[test]
    fn a_unit_with_no_order_holds_where_it_is_and_still_aims_at_the_nearest_hostile() {
        // `Task_Stop`'s takt clears the walker and asks for fire mode 2 (`0x10031e10`): a task
        // ending over an empty stack leaves the unit standing, not walking out its last walk.
        let far = Seen { hostile: true, ..unit(9, 600.0, 0.0) };
        let mut b = Behaviour::new(3);
        let t = b.takt(&senses(&[far], 0.0, Vec3::ZERO, false));
        assert_eq!((t.walk, b.task(), b.fire), (Walk::Clear, Task::Stop, FireMode::Nearest));
        // An attack that ends over it: the next takt holds.
        b.tasks.push(Task::Attack {
            target: Some(77),
            fighting: false,
            next_ms: 0.0,
            limit: None,
            ordered: false,
        });
        let t = b.takt(&senses(&[far], 100.0, Vec3::ZERO, false));
        assert_eq!((t.walk, b.task()), (Walk::Clear, Task::Stop), "its target gone, it holds");
    }

    #[test]
    fn a_place_patrol_walks_a_loop_of_15_to_19_points_within_its_radius_at_0_8_and_redraws_it_on_its_timer() {
        let mut b = Behaviour::new(21);
        assert!(b.insert_order(&place_patrol(1124.0, 783.0), 3));
        let t = b.takt(&senses(&[], 0.0, Vec3::new(1800.0, 1800.0, 250.0), true));
        let Walk::To(first, share) = t.walk else { panic!("{t:?}") };
        assert_eq!(share, PATROL_PLACE_SPEED);
        assert!((15..=19).contains(&b.patrol_loop.len()), "{}", b.patrol_loop.len());
        assert!(
            b.patrol_loop
                .iter()
                .all(|p| (p.x - 1124.0).abs() <= 60.0 && (p.y - 783.0).abs() <= 60.0 && p.z == 0.0)
        );
        assert_eq!(first, b.patrol_loop[0]);
        assert_eq!(t.target, None);
        // Busy, it keeps on; idle, it moves on to the next point.
        let busy = b.takt(&senses(&[], 1000.0, first, false));
        assert_eq!(busy.walk, Walk::Keep);
        let next = b.takt(&senses(&[], 2000.0, first, true));
        assert_eq!(next.walk, Walk::To(b.patrol_loop[1], PATROL_PLACE_SPEED));
        // Past 30 s a fresh loop is always due.
        let old = b.patrol_loop.clone();
        let fresh = b.takt(&senses(&[], 31_000.0, first, false));
        assert!(matches!(fresh.walk, Walk::To(..)) && b.patrol_loop != old);
        // A guard of a unit of another clan fails.
        let mut guard = Behaviour::new(4);
        guard.order(&Order { code: orders::PATROL, parameter: 0, target: Target::LogicId(7) });
        guard.takt(&senses(&[unit(7, 10.0, 0.0)], 0.0, Vec3::ZERO, true));
        assert_eq!(guard.task(), Task::Stop);
        assert!(
            !Behaviour::new(1)
                .insert_order(&Order { code: orders::PATROL, parameter: 0, target: Target::Any }, 3)
        );
    }

    /// A patrol about a building goes round its contour, a point for each vertex, 30 out from it
    /// (`0x1002e041`-`0x1002e164`); a building with no contour ends it.
    #[test]
    fn a_patrol_about_a_building_goes_round_its_contour_30_out() {
        let plant = Seen { building: true, own: true, radius: 60.0, ..unit(-5, 100.0, 100.0) };
        let seen = [plant];
        // An oblong 80 by 20 about the building.
        let corner = |x: f32, y: f32| Vec3::new(100.0 + x, 100.0 + y, 0.0);
        let ring = vec![corner(40.0, 10.0), corner(-40.0, 10.0), corner(-40.0, -10.0), corner(40.0, -10.0)];
        let rings = [(-5, ring.clone())];
        let order = Order { code: orders::PATROL, parameter: 0, target: Target::LogicId(-5) };
        let mut b = Behaviour::new(3);
        b.order(&order);
        assert_eq!(b.guards_about(), [-5]);
        b.takt(&Senses { rings: &rings, ..senses(&seen, 0.0, Vec3::ZERO, true) });
        assert_eq!(b.patrol_loop.len(), 4);
        for (p, v) in b.patrol_loop.iter().zip(&ring) {
            assert!((p.distance(*v) - 30.0).abs() < 1e-3, "{p} from {v}");
            assert!((p.distance(plant.position) - v.distance(plant.position) - 30.0).abs() < 1e-3, "outward");
        }
        // An attack over it that ends in mid-loop starts it again within the takt, and it draws a
        // fresh loop from the contour, though its timer is not due.
        b.tasks.push(Task::Attack {
            target: Some(7),
            fighting: false,
            next_ms: 0.0,
            limit: None,
            ordered: false,
        });
        assert_eq!(b.guards_about(), [-5], "with the attack over it");
        let rings: Vec<_> = b.guards_about().into_iter().map(|id| (id, ring.clone())).collect();
        b.takt(&Senses { rings: &rings, ..senses(&seen, 1.0, Vec3::ZERO, true) });
        assert!(matches!(b.task(), Task::Patrol { .. }), "its target gone, it guards on: {:?}", b.task());
        let mut none = Behaviour::new(3);
        none.order(&order);
        none.takt(&senses(&seen, 0.0, Vec3::ZERO, true));
        assert!(!matches!(none.task(), Task::Patrol { .. }), "{:?}", none.task());
    }

    /// A build ends, and an upgrade is not begun, once the builder's beam is shot off
    /// (`0x10029420`, `0x10033250`).
    #[test]
    fn a_builder_without_its_beam_drops_a_build_and_takes_no_upgrade() {
        let plant = Seen { building: true, own: true, radius: 60.0, ..unit(-5, 100.0, 100.0) };
        let seen = [plant];
        let going = Task::Build { type_word: 4, site: [0.0; 4], state: BuildState::Going };
        let upgrade = Order { code: orders::UPGRADE, parameter: 0, target: Target::LogicId(-5) };
        for has_beam in [true, false] {
            let s = Senses { has_beam, ..senses(&seen, 0.0, Vec3::ZERO, false) };
            let mut b = Behaviour::new(3);
            b.tasks.push(going);
            b.takt(&s);
            assert_eq!(matches!(b.task(), Task::Build { .. }), has_beam);
            let mut u = Behaviour::new(3);
            u.order(&upgrade);
            u.takt(&s);
            assert_eq!(matches!(u.task(), Task::Upgrade { .. }), has_beam);
        }
    }

    #[test]
    fn a_patrol_fights_only_inside_its_ground_and_drops_an_attack_that_strays_past_radius_plus_60() {
        let place = Vec3::new(1000.0, 1000.0, 0.0);
        let mut b = Behaviour::new(8);
        b.order(&Order { code: orders::PATROL, parameter: 0, target: Target::Place(place.to_array()) });
        // An enemy 61 m from the place, however near the patroller, is not taken up.
        let outside = Seen { hostile: true, ..unit(5, 1061.0, 1000.0) };
        let t = b.takt(&senses(&[outside], 0.0, Vec3::new(1060.0, 1000.0, 0.0), true));
        assert!(matches!(b.task(), Task::Patrol { .. }));
        assert_eq!(t.target, Some(5), "its guns still aim at the nearest within 500");
        let inside = Seen { hostile: true, ..unit(6, 1030.0, 1000.0) };
        b.takt(&senses(&[inside], 1000.0, Vec3::new(1030.0, 1000.0, 0.0), true));
        assert!(matches!(
            b.task(),
            Task::Attack { target: Some(6), limit: Some(Limit { radius: 120.0, .. }), .. }
        ));
        // Past 120 m of the place (in 3D) the attack ends and the patrol draws afresh.
        b.takt(&senses(&[inside], 2000.0, Vec3::new(1000.0, 1000.0, 121.0), true));
        assert!(matches!(b.task(), Task::Patrol { next_loop_ms: None, .. }), "{:?}", b.task());
    }

    #[test]
    fn a_stopped_unit_limits_its_attack_to_1000_from_where_it_stood_and_buildings_and_animals_take_up_none() {
        let enemy = Seen { hostile: true, ..unit(9, 300.0, 0.0) };
        let mut b = Behaviour::new(3);
        b.takt(&senses(&[enemy], 0.0, Vec3::ZERO, true));
        assert!(matches!(b.task(), Task::Attack { limit: Some(Limit { radius: 1000.0, .. }), .. }));

        let mut bunker = Behaviour::new(3);
        let t = bunker.takt(&Senses { building: true, ..senses(&[enemy], 0.0, Vec3::ZERO, true) });
        assert_eq!((bunker.task(), t.target), (Task::Stop, Some(9)), "a building only aims and fires");
        let hall = Seen { building: true, hostile: true, ..unit(4, 10.0, 0.0) };
        let t = bunker.takt(&Senses { building: true, ..senses(&[hall], 0.0, Vec3::ZERO, true) });
        assert_eq!(t.target, None, "the radar lists no buildings");

        // An animal of a clan with no pasture migrates on the spot: nothing scores, and it
        // asks its fire control for nothing.
        let mut medusa = Behaviour::new(3);
        let t = medusa.takt(&Senses { animal: true, ..senses(&[enemy], 0.0, Vec3::ZERO, true) });
        assert!(
            matches!(medusa.task(), Task::Migrate { pasture: None, started: true, .. }),
            "{:?}",
            medusa.task()
        );
        assert_eq!((t.walk, t.target), (Walk::Keep, None));
    }

    /// An attack on a building never nears: the pick clears the nearing flag (`0x1002777d`), so
    /// the fire control holds the building from 600 m off and the unit walks at its own speed.
    /// A unit target is neared, the fire control on the nearest contact, until a pick finds it
    /// within 200. C03 M02's raider fires its winged SSM on the player's bunker from 300 m in
    /// the let's play's Part 6 (13:52).
    #[test]
    fn an_attack_holds_its_building_from_afar_and_nears_a_unit() {
        let bunker = Seen { building: true, hostile: true, radius: 50.0, ..unit(9, 600.0, 0.0) };
        let mut b = Behaviour::new(3);
        b.order(&Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(9) });
        let t = b.takt(&senses(&[bunker], 0.0, Vec3::ZERO, true));
        assert_eq!(t.target, Some(9), "the building is the fire control's at 600 m");
        assert!(matches!(t.walk, Walk::To(_, speed) if speed == 1.0), "{:?}", t.walk);
        let t = b.takt(&senses(&[bunker], 1000.0, Vec3::ZERO, false));
        assert_eq!(t.target, Some(9), "and between picks");

        let enemy = Seen { hostile: true, ..unit(7, 600.0, 0.0) };
        let mut a = Behaviour::new(3);
        a.order(&Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(7) });
        a.takt(&senses(&[enemy], 0.0, Vec3::ZERO, true));
        let t = a.takt(&senses(&[enemy], 1000.0, Vec3::ZERO, false));
        assert_eq!(t.target, Some(7), "its start asked for the unit itself, and the fire control has picked");
        let t = a.takt(&senses(&[enemy], 3000.0, Vec3::ZERO, false));
        assert_eq!(t.target, None, "a unit 600 m off is neared, and nothing hostile is within 500");
    }

    /// An attack's start tests for a weapon unless an order made the task (`0x10026fe3`), and nothing
    /// after the start does: an unarmed unit sent at an enemy goes and circles it as an armed one
    /// would, a script's or the player's order alike, and is done once it is gone. Of itself it takes
    /// up no attack.
    #[test]
    fn an_unarmed_unit_attacks_when_ordered_and_never_of_itself() {
        let enemy = Seen { hostile: true, ..unit(7, 400.0, 0.0) };
        fn unarmed(seen: &[Seen], now: f64, x: f32) -> Senses<'_> {
            Senses { has_weapon: false, ..senses(seen, now, Vec3::new(x, 0.0, 0.0), true) }
        }
        let seen = [enemy];
        let mut b = Behaviour::new(3);
        for k in 0..100 {
            b.takt(&unarmed(&seen, f64::from(k) * 100.0, 0.0));
            assert!(!matches!(b.task(), Task::Attack { .. }), "of itself");
        }
        b.order(&Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(7) });
        let near = |walk: Walk| match walk {
            Walk::To(p, _) => (50.0..150.0).contains(&p.distance(enemy.position)),
            _ => false,
        };
        let t = b.takt(&unarmed(&seen, 10_000.0, 0.0));
        assert!(near(t.walk), "it sets out for its target: {:?}", t.walk);
        let t = b.takt(&unarmed(&seen, 40_000.0, 330.0));
        assert!(near(t.walk), "and goes round it: {:?}", t.walk);
        assert!(matches!(b.task(), Task::Attack { target: Some(7), fighting: true, .. }), "{:?}", b.task());
        b.takt(&unarmed(&[], 41_000.0, 330.0));
        assert!(!matches!(b.task(), Task::Attack { .. }), "done with its target");
    }

    /// The fire control picks a target only as a timer of its own runs out, 1.98 to 2.94 s after the
    /// last (`Behavior.dll:0x1002408f`), so a unit goes on with the one it has for up to that long
    /// once its radar has dropped it, and looks up from it to a nearer one as late. Dead or gone it is
    /// no target at once (`0x100241d1`). The module's own code, run in an emulator, hands a lost target
    /// over for up to 2.7 s more over 300 losses, 1.2 s in the mean.
    #[test]
    fn a_unit_keeps_the_target_its_fire_control_picked_until_the_next_pick() {
        let enemy = |sensed: bool| Seen { hostile: true, sensed, ..unit(7, 300.0, 0.0) };
        let nearer = Seen { hostile: true, ..unit(8, 0.0, 60.0) };
        let (mut least, mut most) = (f64::MAX, 0.0f64);
        for seed in 1..=60 {
            let mut b = Behaviour::new(seed);
            let mut held = |seen: &[Seen], now: f64| {
                // A building's behaviour, which takes up no attack of its own.
                b.takt(&Senses { building: true, ..senses(seen, now, Vec3::ZERO, true) }).target
            };
            assert_eq!(held(&[enemy(true)], 1.0), Some(7));
            // Lost to its radar, and a nearer one there instead.
            let mut now = 20.0;
            while held(&[enemy(false), nearer], now) == Some(7) {
                now += 20.0;
            }
            (least, most) = (least.min(now), most.max(now));
            assert_eq!(held(&[enemy(false)], now + 20.0), None, "seed {seed}: the nearer one is gone");
        }
        assert!(
            (1984.0..2100.0).contains(&least) && (2800.0..2965.0).contains(&most),
            "{least} to {most} ms"
        );
    }

    /// What a pick weighs against `Attack_MaxFireDistance` is the way to the target
    /// (`Behavior.dll:0x10027841`-`0x10027897`), not to the point it has just drawn 50 to 100 short
    /// of it: 230 m off, every such point lies within 200 of the unit, and it nears all the same, at
    /// its whole speed and with its fire control on whatever hostile is nearest. An animal's pick is
    /// the same, and what it settled holds until the next one, wherever the two have got to.
    #[test]
    fn an_attack_nears_until_its_target_itself_is_within_200() {
        let enemy = |x: f32| Seen { hostile: true, ..unit(7, x, 0.0) };
        let nearer = Seen { hostile: true, ..unit(8, 0.0, 60.0) };
        for animal in [false, true] {
            for seed in 1..=40 {
                let takt = |a: &mut Behaviour, seen: &[Seen], now: f64, idle: bool| {
                    a.takt(&Senses { animal, ..senses(seen, now, Vec3::ZERO, idle) })
                };
                let mut a = Behaviour::new(seed);
                a.order(&Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(7) });
                let t = takt(&mut a, &[enemy(230.0), nearer], 0.0, true);
                let Walk::To(point, speed) = t.walk else { panic!("{t:?}") };
                assert!(point.length() < 200.0 || point == enemy(230.0).position, "{point}");
                assert_eq!(speed, 1.0, "seed {seed}: 230 m off its target it nears");
                assert!(matches!(a.task(), Task::Attack { fighting: false, .. }), "{:?}", a.task());
                // Between picks: the contact 60 m off, though its own target has come to 150. The
                // fire control's own pick comes within 2.94 s.
                let t = takt(&mut a, &[enemy(150.0), nearer], 3000.0, false);
                assert_eq!(t.target, Some(8), "seed {seed}");
                // The next pick finds it at 190 and fights it, out to 230 again until the one after.
                let t = takt(&mut a, &[enemy(190.0), nearer], 3100.0, true);
                assert!(matches!(t.walk, Walk::To(_, s) if (0.7..=1.0).contains(&s)), "{t:?}");
                assert!(matches!(a.task(), Task::Attack { fighting: true, .. }), "{:?}", a.task());
                let t = takt(&mut a, &[enemy(230.0), nearer], 6100.0, false);
                assert_eq!(t.target, Some(7), "seed {seed}");
            }
        }
    }

    #[test]
    fn a_grazing_medusa_hit_from_off_its_pasture_attacks_the_firer_for_20_s_within_outer_plus_20() {
        // Mission 02's western pasture: outer 50, inner 20. The hero fires from 150 m off it, far
        // past the radar's reach of the test's world, which retaliation does not ask.
        let pasture = Pasture { centre: Vec3::new(0.0, 0.0, 0.0), inner: 20.0, outer: 50.0 };
        let ask = || Some(pasture);
        let hero = Seen { sensed: false, ..unit(11, 200.0, 0.0) };
        let medusa = |at: Vec3, idle: bool| Senses {
            animal: true,
            flyer: true,
            pastures: Pastures(&ask),
            ..senses(std::slice::from_ref(&hero), 1000.0, at, idle)
        };
        let mut b = Behaviour::new(5);
        b.takt(&medusa(Vec3::new(8.0, 0.0, 11.0), true));
        assert!(matches!(b.task(), Task::Migrate { started: true, .. }), "grazing, it takes up nothing");
        b.ask(Ask::Firer(11));
        let t = b.takt(&medusa(Vec3::new(8.0, 0.0, 11.0), false));
        let Task::Attack { target: Some(11), limit: Some(limit), ordered: false, .. } = b.task() else {
            panic!("{:?}", b.task())
        };
        assert_eq!(limit.radius, 70.0);
        assert_eq!(limit.until_ms, Some(21_000.0));
        assert!(matches!(t.walk, Walk::To(..)), "it goes for the firer");
        // An attacking animal takes no other interrupt.
        let other = Seen { sensed: false, ..unit(12, 30.0, 0.0) };
        b.ask(Ask::Firer(12));
        b.takt(&Senses { seen: &[hero, other], now_ms: 9000.0, ..medusa(Vec3::new(20.0, 0.0, 11.0), false) });
        assert!(matches!(b.task(), Task::Attack { target: Some(11), .. }), "{:?}", b.task());
        // Past 70 m of the pasture's centre the attack is dropped, and migrate starts again: it
        // asks for its pasture and walks back onto it.
        b.takt(&Senses { now_ms: 9500.0, ..medusa(Vec3::new(75.0, 0.0, 11.0), false) });
        assert!(matches!(b.task(), Task::Migrate { started: false, .. }), "{:?}", b.task());
        let t = b.takt(&Senses { now_ms: 9600.0, ..medusa(Vec3::new(75.0, 0.0, 11.0), false) });
        assert!(matches!(t.walk, Walk::To(p, GO_SPEED) if p.x <= 20.0 && p.y <= 20.0), "{t:?}");

        // Hit from inside the inner circle: 35 s, outer + 100.
        let near = Seen { sensed: false, ..unit(11, 10.0, 0.0) };
        let grazing = || {
            let mut b = Behaviour::new(5);
            b.takt(&Senses { now_ms: 0.0, ..medusa(Vec3::new(8.0, 0.0, 11.0), true) });
            b
        };
        let mut b = grazing();
        b.ask(Ask::Firer(11));
        b.takt(&Senses { seen: std::slice::from_ref(&near), ..medusa(Vec3::new(8.0, 0.0, 11.0), false) });
        assert!(matches!(
            b.task(),
            Task::Attack { limit: Some(Limit { radius: 150.0, until_ms: Some(36_000.0), .. }), .. }
        ));

        // Standing off its pasture, it goes for the firer for 10 s, held by no circle.
        let mut b = grazing();
        b.ask(Ask::Firer(11));
        b.takt(&Senses { seen: std::slice::from_ref(&near), ..medusa(Vec3::new(60.0, 0.0, 11.0), false) });
        assert!(matches!(
            b.task(),
            Task::Attack { limit: Some(Limit { radius: 0.0, until_ms: Some(11_000.0), .. }), .. }
        ));

        // With no pasture it answers a hit as a stopped unit does: 1000 about where it stands.
        let mut b = Behaviour::new(5);
        b.ask(Ask::Firer(11));
        b.takt(&Senses {
            pastures: Pastures::NONE,
            seen: std::slice::from_ref(&near),
            ..medusa(Vec3::new(8.0, 0.0, 11.0), false)
        });
        assert!(matches!(
            b.task(),
            Task::Attack { limit: Some(Limit { radius: 1000.0, until_ms: None, .. }), .. }
        ));
    }

    /// Migrate (docs/31, "Migrate: an animal's pasture"): Mission 02's western pasture, centre
    /// (915.1, 990.0) at 198.8, inner 20 and outer 50.
    #[test]
    fn a_grazing_medusa_walks_its_pasture_point_to_point_and_asks_for_it_again_on_its_long_timer() {
        let pasture = Pasture { centre: Vec3::new(915.1, 990.0, 198.8), inner: 20.0, outer: 50.0 };
        let asked = std::cell::Cell::new(0);
        let ask = || {
            asked.set(asked.get() + 1);
            Some(pasture)
        };
        let medusa = |now: f64, idle: bool| Senses {
            animal: true,
            flyer: true,
            pastures: Pastures(&ask),
            ..senses(&[], now, Vec3::new(924.3, 987.4, 215.0), idle)
        };
        let on_pasture = |walk: Walk| match walk {
            Walk::To(p, share) => {
                let (dx, dy) = (p.x - pasture.centre.x, p.y - pasture.centre.y);
                share == GO_SPEED
                    && (4.0..=20.0).contains(&dx)
                    && (4.0..=20.0).contains(&dy)
                    && p.z == pasture.centre.z
            }
            _ => false,
        };
        let mut b = Behaviour::new(9);
        // Its start: the pasture asked, a point in the square off the centre's +x, +y side at
        // 0.2 to 1 inner radius, at the centre's height, and no target.
        let t = b.takt(&medusa(0.0, true));
        assert!(on_pasture(t.walk), "{t:?}");
        assert_eq!((t.target, asked.get()), (None, 1));
        let Task::Migrate { long_ms, .. } = b.task() else { panic!("{:?}", b.task()) };
        assert!((60_000.0..=180_000.0).contains(&long_ms), "{long_ms}");
        // On its way, the short timer keeps starting again; arrived, it stands 5 to 15 s.
        assert_eq!(b.takt(&medusa(1000.0, false)).walk, Walk::Keep);
        let Task::Migrate { short_ms, .. } = b.task() else { panic!() };
        assert!((6000.0..=16_000.0).contains(&short_ms), "{short_ms}");
        assert_eq!(b.takt(&medusa(2000.0, true)).walk, Walk::Keep, "standing");
        let t = b.takt(&medusa(16_500.0, true));
        assert!(on_pasture(t.walk), "{t:?}");
        assert_eq!(asked.get(), 1, "the pasture is asked for only at the start and on the long timer");
        // Past its long timer it asks again, whatever the walker is doing.
        let t = b.takt(&medusa(180_500.0, false));
        assert!(on_pasture(t.walk), "{t:?}");
        assert_eq!(asked.get(), 2);
    }

    #[test]
    fn a_migrating_medusa_takes_up_a_contact_inside_its_inner_circle_while_it_stands_inside_the_outer() {
        let pasture = Pasture { centre: Vec3::ZERO, inner: 20.0, outer: 50.0 };
        let ask = || Some(pasture);
        let at = |x: f32| Vec3::new(x, 0.0, 15.0);
        let medusa = |seen: &[Seen], now: f64, x: f32| {
            let mut b = Behaviour::new(4);
            b.takt(&Senses {
                animal: true,
                flyer: true,
                pastures: Pastures(&ask),
                ..senses(&[], 0.0, at(x), false)
            });
            b.takt(&Senses {
                animal: true,
                flyer: true,
                pastures: Pastures(&ask),
                ..senses(seen, now, at(x), false)
            });
            b.task()
        };
        let hero = |x: f32| Seen { hostile: true, ..unit(1, x, 0.0) };
        // Inside the inner circle while the medusa grazes the pasture: 20 s within outer + 80.
        assert!(matches!(
            medusa(&[hero(-10.0)], 3000.0, 30.0),
            Task::Attack {
                target: Some(1),
                limit: Some(Limit { radius: 130.0, until_ms: Some(23_000.0), .. }),
                ..
            }
        ));
        // On the rest of the pasture, or with the medusa off it, nothing is taken up.
        assert!(matches!(medusa(&[hero(-25.0)], 3000.0, 30.0), Task::Migrate { .. }));
        assert!(matches!(medusa(&[hero(-10.0)], 3000.0, 55.0), Task::Migrate { .. }));
        // Of two inside, the one nearer the centre scores more.
        let near = Seen { hostile: true, ..unit(2, 5.0, 0.0) };
        assert!(matches!(medusa(&[hero(-15.0), near], 3000.0, 30.0), Task::Attack { target: Some(2), .. }));
    }

    #[test]
    fn a_clan_grazes_one_pasture_until_its_timer_runs_out_and_then_picks_again() {
        let mut clan = ClanPasture::default();
        assert_eq!(clan.ask(0, 0.0, || 0.5), None, "a clan with no zones has no pasture");
        // The first question picks at once; the timer is 59.968 s and up to 120 more.
        assert_eq!(clan.ask(2, 1000.0, || 0.5), Some(1));
        assert_eq!(clan.until_ms, 1000.0 + 59_968.0 + 60_000.0);
        assert_eq!(clan.ask(2, 100_000.0, || 0.25), Some(1), "the same until the timer runs out");
        assert_eq!(clan.ask(2, 121_000.0, || 0.25), Some(0), "then a pick at random");
        assert_eq!(clan.until_ms, 121_000.0 + 59_968.0 + 30_000.0);
    }

    #[test]
    fn a_hit_pulls_a_patrol_into_an_attack_on_a_firer_past_its_radar_and_radius_once_the_gate_pauses() {
        let firer = Seen { sensed: false, ..unit(11, 600.0, 0.0) };
        let mut b = Behaviour::new(2);
        b.order(&place_patrol(0.0, 0.0));
        b.takt(&senses(std::slice::from_ref(&firer), 0.0, Vec3::ZERO, true));
        assert!(matches!(b.task(), Task::Patrol { .. }), "not hostile and not on its radar: no engagement");
        b.ask(Ask::Firer(11));
        b.takt(&senses(std::slice::from_ref(&firer), 100.0, Vec3::ZERO, true));
        assert!(
            matches!(
                b.task(),
                Task::Attack { target: Some(11), limit: Some(Limit { radius: 120.0, .. }), .. }
            ),
            "{:?}",
            b.task()
        );
        // A friend's round is not answered, and nor is anything while the gate pauses.
        let mut b = Behaviour::new(2);
        let own = Seen { own: true, ..firer };
        b.ask(Ask::Firer(11));
        b.takt(&senses(std::slice::from_ref(&own), 0.0, Vec3::ZERO, true));
        assert_eq!(b.task(), Task::Stop);
        b.ask(Ask::Firer(11));
        b.takt(&senses(std::slice::from_ref(&firer), 1000.0, Vec3::ZERO, true));
        assert_eq!(b.task(), Task::Stop, "the gate paused at the first hit");
        b.ask(Ask::Firer(11));
        b.takt(&senses(std::slice::from_ref(&firer), 5000.0, Vec3::ZERO, true));
        assert!(matches!(b.task(), Task::Attack { target: Some(11), .. }));
        // A standing-by or shut-down unit answers nothing.
        let mut b = Behaviour::new(2);
        b.order(&Order { code: orders::STAYGROUND, parameter: 0, target: Target::NotDefined });
        b.ask(Ask::Firer(11));
        b.takt(&senses(std::slice::from_ref(&firer), 0.0, Vec3::ZERO, true));
        assert_eq!(b.task(), Task::StayGround);
    }

    #[test]
    fn an_order_to_the_end_waits_behind_the_running_one_and_takes_the_empty_stacks_place() {
        let mut b = Behaviour::new(1);
        assert!(b.insert_order(&place_patrol(500.0, 500.0), orders::INSERT_TO_END));
        assert_eq!(b.tasks.len(), 1);
        let standby = Order { code: orders::STAYGROUND, parameter: 0, target: Target::NotDefined };
        assert!(b.insert_order(&standby, orders::INSERT_TO_END));
        assert!(matches!(b.task(), Task::Patrol { .. }) && b.tasks[0] == Task::StayGround);
        assert!(b.insert_order(&standby, orders::INSERT_REPLACE));
        assert_eq!(b.tasks, vec![Task::StayGround]);
    }

    #[test]
    fn follow_me_picks_a_spot_about_its_leader_only_once_it_is_left_behind() {
        let leader = Seen { own: true, ..unit(1, 100.0, 100.0) };
        let order = Order { code: orders::FOLLOW, parameter: 50, target: Target::LogicId(1) };
        assert_eq!(
            Task::from_order(&order),
            Task::Follow { leader: 1, radius: 20.0, measure_ms: 0.0, pick_ms: 0.0, refused: 0 }
        );
        let mut b = Behaviour::new(7);
        b.order(&order);
        let near = b.takt(&senses(&[leader], 0.0, Vec3::new(130.0, 100.0, 0.0), true));
        assert_eq!(near.walk, Walk::Keep, "30 off is within 20 + 20");
        let far = b.takt(&senses(&[leader], 2000.0, Vec3::new(200.0, 100.0, 0.0), true));
        // The spot is the leader's height and 5, and keeps it (`0x1002affc`): a flyer is not
        // raised over the ground to it as it is to every other task's place.
        let Walk::Level(spot, share) = far.walk else { panic!("{far:?}") };
        assert!((spot.x - 100.0).abs() <= 20.0 && (spot.y - 100.0).abs() <= 20.0 && spot.z == 5.0);
        assert_eq!(share, 1.0);
        // It keeps to the spot for 7 to 9 s, idle or not (`+0x68`), and then picks again.
        let seen = [leader];
        let behind = |ms: f64, idle: bool| senses(&seen, ms, Vec3::new(200.0, 100.0, 0.0), idle);
        assert_eq!(b.takt(&behind(8900.0, true)).walk, Walk::Keep, "6.9 s on");
        // It takes the first spot on usable ground, and with none of its 77 it holds.
        let east = |x: f32, _: f32| x > 110.0;
        let t = b.takt(&Senses { usable: Usable(&east), ..behind(11_100.0, true) });
        assert!(matches!(t.walk, Walk::Level(spot, _) if spot.x > 110.0), "{t:?}");
        let nowhere = |_: f32, _: f32| false;
        let t = b.takt(&Senses { usable: Usable(&nowhere), ..behind(20_200.0, true) });
        assert_eq!(t.walk, Walk::Clear);
        let flies = b.takt(&Senses { usable: Usable(&nowhere), flyer: true, ..behind(29_300.0, true) });
        assert!(matches!(flies.walk, Walk::Level(..)), "a flyer's spot needs no walkable areal");
        // One its walker finds no way to is passed over for the next at once.
        let t = b.takt(&Senses { walk_refused: true, ..behind(29_400.0, true) });
        assert!(matches!(t.walk, Walk::Level(..)), "{t:?}");
        // Near its leader it lets its walk be and may pick at once when left behind again; but
        // on a building's hall way it picks however near it is (`0x1002af1f`).
        let near = |ms: f64| senses(&seen, ms, Vec3::new(130.0, 100.0, 0.0), true);
        assert_eq!(b.takt(&near(30_000.0)).walk, Walk::Keep);
        assert!(matches!(b.takt(&Senses { on_way: true, ..near(30_100.0) }).walk, Walk::Level(..)));
        let gone = Seen { own: false, ..leader };
        b.takt(&senses(&[gone], 31_000.0, Vec3::ZERO, true));
        assert_eq!(b.task(), Task::Stop, "a leader of another clan ends the follow");
    }

    #[test]
    fn an_armed_follower_takes_up_a_fight_of_its_own_within_60_m_of_its_leader() {
        let leader = Seen { own: true, ..unit(1, 0.0, 0.0) };
        let enemy = Seen { hostile: true, ..unit(9, 200.0, 0.0) };
        let follow = Order { code: orders::FOLLOW, parameter: 50, target: Target::LogicId(1) };
        let at = Vec3::new(20.0, 0.0, 0.0);
        let mut b = Behaviour::new(7);
        b.order(&follow);
        b.takt(&senses(&[leader, enemy], 0.0, at, true));
        let limit = Limit { centre: Limited::Unit(1), radius: 60.0, until_ms: None };
        assert!(
            matches!(b.task(), Task::Attack { target: Some(9), ordered: false, limit: Some(l), .. } if l == limit),
            "{:?}",
            b.task()
        );
        // 61 m from its leader it lets the enemy go and follows again.
        b.takt(&senses(&[leader, enemy], 500.0, Vec3::new(61.0, 0.0, 0.0), true));
        assert!(matches!(b.task(), Task::Follow { leader: 1, .. }), "{:?}", b.task());
        // An unarmed one follows on.
        let mut b = Behaviour::new(7);
        b.order(&follow);
        b.takt(&Senses { has_weapon: false, ..senses(&[leader, enemy], 0.0, at, true) });
        assert!(matches!(b.task(), Task::Follow { .. }));
    }

    #[test]
    fn a_follower_turns_back_to_its_leader_at_once_as_its_fight_ends() {
        let leader = Seen { own: true, ..unit(1, 0.0, 0.0) };
        let enemy = Seen { hostile: true, ..unit(9, 300.0, 0.0) };
        let back = |t: &Takt| matches!(t.walk, Walk::Level(spot, _) if spot.x.abs() <= 20.0);
        let mut b = Behaviour::new(7);
        b.order(&Order { code: orders::FOLLOW, parameter: 50, target: Target::LogicId(1) });
        // Left behind it picks a spot, and by its own timers picks no other for 7 s.
        let t = b.takt(&senses(&[leader], 1000.0, Vec3::new(100.0, 0.0, 0.0), true));
        assert!(back(&t), "{t:?}");
        b.takt(&senses(&[leader, enemy], 3000.0, Vec3::new(40.0, 0.0, 0.0), false));
        assert!(matches!(b.task(), Task::Attack { target: Some(9), .. }), "{:?}", b.task());
        // Past its limit, or its enemy gone, follow starts again and measures at once, however
        // busy its walk (`0x1002ae00`).
        let away = Vec3::new(61.0, 0.0, 0.0);
        let mut gone = b.clone();
        b.takt(&senses(&[leader, enemy], 3500.0, away, false));
        assert!(back(&b.takt(&senses(&[leader, enemy], 3516.0, away, false))), "past its limit");
        assert!(back(&gone.takt(&senses(&[leader], 3500.0, away, false))), "its enemy gone");
    }

    #[test]
    fn an_engagement_takes_the_contact_that_scores_best_and_not_the_nearest() {
        let whole = Worth { left: 8000.0, whole: 8000.0, rate: 100.0 };
        let hostile = |id: i32, x: f32, worth: Worth| Seen { hostile: true, worth, ..unit(id, x, 0.0) };
        let taken = |seen: &[Seen]| {
            let mut b = Behaviour::new(3);
            b.takt(&senses(seen, 0.0, Vec3::ZERO, true));
            match b.task() {
                Task::Attack { target, .. } => target,
                _ => None,
            }
        };
        // (2 - 1) x (100 x 8000 + 10) / (190 + 10).
        assert!((whole.score(190.0) - 4000.05).abs() < 0.01, "{}", whole.score(190.0));
        assert_eq!(
            taken(&[hostile(5, 100.0, whole), hostile(6, 150.0, whole)]),
            Some(5),
            "alike: the nearer"
        );
        // One at a tenth of its life scores 1.9 times what it did whole.
        let hurt = Worth { left: 800.0, ..whole };
        assert_eq!(taken(&[hostile(5, 100.0, whole), hostile(6, 190.0, hurt)]), Some(6), "the wounded");
        assert_eq!(taken(&[hostile(5, 100.0, whole), hostile(6, 210.0, hurt)]), Some(5));
        // A transport brings no gun, and scores 10 over its distance.
        let unarmed = Worth { rate: 0.0, ..whole };
        assert_eq!(taken(&[hostile(5, 20.0, unarmed), hostile(6, 480.0, whole)]), Some(6), "the armed");
        assert_eq!(taken(&[hostile(5, 20.0, unarmed), hostile(6, 500.0, whole)]), Some(5), "0 from 500");
    }

    #[test]
    fn an_attack_the_unit_made_itself_turns_to_a_contact_that_scores_a_fifth_more_and_an_ordered_one_never() {
        let hostile = |id: i32, x: f32| Seen { hostile: true, ..unit(id, x, 0.0) };
        let target = |b: &Behaviour| match b.task() {
            Task::Attack { target, .. } => target,
            _ => None,
        };
        let mut b = Behaviour::new(3);
        b.takt(&senses(&[hostile(5, 110.0)], 0.0, Vec3::ZERO, true));
        assert_eq!(target(&b), Some(5));
        // Each scores 1000 / (d + 10), so to beat 110 m by a fifth takes under 120 / 1.2 - 10 = 90.
        b.takt(&senses(&[hostile(5, 110.0), hostile(6, 91.0)], 6000.0, Vec3::ZERO, true));
        assert_eq!(target(&b), Some(5), "not a fifth better");
        b.takt(&senses(&[hostile(5, 110.0), hostile(6, 89.0)], 12_000.0, Vec3::ZERO, true));
        assert_eq!(target(&b), Some(6));
        // With that one gone it goes back to the first.
        b.takt(&senses(&[hostile(5, 110.0)], 12_500.0, Vec3::ZERO, true));
        assert_eq!(target(&b), Some(5));
        let mut ordered = Behaviour::new(3);
        ordered.order(&Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(5) });
        ordered.takt(&senses(&[hostile(5, 110.0), hostile(6, 20.0)], 0.0, Vec3::ZERO, true));
        assert_eq!(target(&ordered), Some(5));
    }

    #[test]
    fn standby_holds_and_is_never_pulled_into_a_fight_but_a_stopped_unit_is() {
        let enemy = Seen { hostile: true, ..unit(9, 300.0, 0.0) };
        let mut b = Behaviour::new(3);
        b.order(&Order { code: orders::STAYGROUND, parameter: 0, target: Target::NotDefined });
        let t = b.takt(&senses(&[enemy], 0.0, Vec3::ZERO, true));
        assert_eq!(
            (t.walk, t.target, b.task()),
            (Walk::Clear, Some(9), Task::StayGround),
            "its guns still aim"
        );
        let mut idle = Behaviour::new(3);
        let t = idle.takt(&senses(&[enemy], 0.0, Vec3::ZERO, true));
        assert!(matches!(idle.task(), Task::Attack { target: Some(9), .. }));
        let Walk::To(point, _) = t.walk else { panic!("{t:?}") };
        assert!(
            (200.0..=250.0).contains(&point.x) && point.y.abs() <= 80.0,
            "50–100 short, up to 80 aside: {point}"
        );
        assert!(!t.fire_freely, "in the open its guns wait for their score");
        // The target dies: the attack ends and the unit stops again.
        idle.takt(&senses(&[], 1000.0, Vec3::ZERO, true));
        assert_eq!(idle.task(), Task::Stop);
    }

    /// The fight module drops its bar for a go, an attack and a search (`0x10024dfb`-`0x10024e58`)
    /// only where the unit's record names the building it hangs on (`0x10024de5`): the logic id of
    /// its parent, kept if it is a building's (`0x10014d03`-`0x10014d11`).
    #[test]
    fn a_go_an_attack_and_a_search_fire_freely_on_a_building_alone_and_a_stop_nowhere() {
        let enemy = Seen { hostile: true, ..unit(9, 150.0, 0.0) };
        let go = Order { code: orders::GO, parameter: 0, target: Target::Place([500.0, 0.0, 0.0]) };
        let search = Order { code: orders::SEARCH, parameter: 2, target: Target::NotDefined };
        let attack = Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(9) };
        let hold = Order { code: orders::STAYGROUND, parameter: 0, target: Target::NotDefined };
        for (order, frees) in [(go, true), (search, true), (attack, true), (hold, false)] {
            for on_building in [None, Some(-2)] {
                let mut b = Behaviour::new(3);
                assert!(b.order(&order), "{order:?}");
                let t = b.takt(&Senses { on_building, ..senses(&[enemy], 0.0, Vec3::ZERO, true) });
                assert_eq!(t.fire_freely, frees && on_building.is_some(), "{order:?} on {on_building:?}");
            }
        }
    }

    #[test]
    fn an_animal_goes_straight_at_its_target_on_three_picks_in_ten_and_re_picks_sooner() {
        let near = Seen { hostile: true, ..unit(9, 150.0, 0.0) };
        let far = Seen { hostile: true, ..unit(9, 400.0, 0.0) };
        let mut b = Behaviour::new(7);
        b.order(&Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(9) });
        let (mut straight, mut picks) = (0, 0);
        let mut now = 0.0;
        for _ in 0..2000 {
            let t = b.takt(&Senses { animal: true, ..senses(&[near], now, Vec3::ZERO, true) });
            let Walk::To(point, _) = t.walk else { panic!("{t:?}") };
            picks += 1;
            if point == near.position {
                straight += 1;
            } else {
                assert!(
                    (50.0..=100.0).contains(&point.x) && point.y.abs() <= 80.0,
                    "50–100 short, up to 80 aside: {point}"
                );
            }
            // Within 200 of its target it fights, and picks again 5 to 10 s on.
            let Task::Attack { fighting: true, next_ms, .. } = b.task() else { panic!("{:?}", b.task()) };
            assert!((now + 5000.0..=now + 10_000.0).contains(&next_ms), "{}", next_ms - now);
            now += 100.0;
        }
        let share = straight as f32 / picks as f32;
        assert!((0.27..0.33).contains(&share), "{straight} of {picks}");
        // Beyond 200 of its target it nears, and picks again 4 to 8 s on.
        let mut b = Behaviour::new(7);
        b.order(&Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(9) });
        for k in 0..200 {
            let now = f64::from(k) * 100.0;
            b.takt(&Senses { animal: true, ..senses(&[far], now, Vec3::ZERO, true) });
            let Task::Attack { fighting: false, next_ms, .. } = b.task() else { panic!("{:?}", b.task()) };
            assert!((now + 4000.0..=now + 8000.0).contains(&next_ms), "{}", next_ms - now);
        }
        // Any other unit's timer is 8 to 16 s whichever it does.
        let mut other = Behaviour::new(7);
        other.order(&Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(9) });
        other.takt(&senses(&[far], 0.0, Vec3::ZERO, true));
        let Task::Attack { next_ms, .. } = other.task() else { panic!() };
        assert!((8000.0..=16_000.0).contains(&next_ms), "{next_ms}");
    }

    fn capturer<'a>(seen: &'a [Seen], places: &'a [Places], at: Vec3, idle: bool) -> Senses<'a> {
        Senses { places, size_class: 1, flyer: true, ..senses(seen, 0.0, at, idle) }
    }

    #[test]
    fn a_capture_takes_a_generator_at_half_distance_lands_a_flyer_at_its_corner_then_walks_it_in() {
        let building =
            |id: i32, x: f32, type_word: u32| Seen { building: true, type_word, ..unit(id, x, 0.0) };
        let generator = building(-2_147_483_643, 500.0, GENERATOR);
        let plant = building(-2_147_483_646, 300.0, 0x8000_0010);
        let teleport = building(-2_147_483_647, 100.0, MAIN_TELEPORT);
        let own = Seen { own: true, ..building(-2_147_483_644, 50.0, 0x8000_0400) };
        let places = |id: i32, x: f32| Places {
            id,
            complete: true,
            pod: Some(Vec3::new(x, 0.0, 1.0)),
            contour: vec![Vec3::new(x - 30.0, 5.0, 0.0), Vec3::new(x + 30.0, 5.0, 0.0)],
        };
        let all = [places(generator.id, 500.0), places(plant.id, 300.0), places(teleport.id, 100.0)];
        let seen = [generator, plant, teleport, own];
        let search =
            Order { code: orders::SEARCH, parameter: 0, target: Target::TypeMask(orders::CAPTURE_TYPES) };

        let mut b = Behaviour::new(7);
        b.order(&search);
        // The generator's 500 counts as 250: nearer than the plant, and the teleport and the
        // unit's own building are never picked. A flyer first makes for the nearest corner.
        let t = b.takt(&capturer(&seen, &all, Vec3::ZERO, true));
        assert_eq!(t.walk, Walk::To(Vec3::new(470.0, 5.0, 0.0), GO_SPEED));
        assert!(
            matches!(b.task(), Task::Search { building: Some(id), landing: false, .. } if id == generator.id)
        );
        assert_eq!(b.takt(&capturer(&seen, &all, Vec3::new(200.0, 0.0, 0.0), false)).walk, Walk::Keep);
        // Idle at its corner it sets the flag and walks in, and asks again while waiting.
        let inside = Walk::Inside(generator.id, Vec3::new(500.0, 0.0, 1.0), GO_SPEED);
        assert_eq!(b.takt(&capturer(&seen, &all, Vec3::new(470.0, 5.0, 0.0), true)).walk, inside);
        assert!(matches!(b.task(), Task::Search { landing: true, .. }));
        assert_eq!(b.takt(&capturer(&seen, &all, Vec3::new(500.0, 0.0, 1.0), true)).walk, inside);
        // Taken, the search by type goes on to the plant with the flag as it stands
        // (`0x1003036b`): straight from the one pod to the other, with no landing between, as the
        // recording's helicopter goes from Mission 04's factory to its research centre.
        let taken = [Seen { own: true, ..generator }, plant, teleport, own];
        let on = Walk::Inside(plant.id, Vec3::new(300.0, 0.0, 1.0), GO_SPEED);
        let pod = Vec3::new(500.0, 0.0, 1.0);
        assert_eq!(b.takt(&capturer(&taken, &all, pod, false)).walk, on);
        // That walk refused, it clears the flag and lands first after all (`0x1003098b`).
        let t = b.takt(&Senses { walk_refused: true, ..capturer(&taken, &all, pod, true) });
        assert_eq!(t.walk, Walk::To(Vec3::new(330.0, 5.0, 0.0), GO_SPEED));
        assert!(matches!(b.task(), Task::Search { landing: false, .. }));

        // A walker goes straight in.
        let mut walker = Behaviour::new(3);
        walker.order(&search);
        assert_eq!(
            walker.takt(&Senses { flyer: false, ..capturer(&seen, &all, Vec3::ZERO, true) }).walk,
            inside
        );

        // One building: never a main teleport or the unit's own, never for a unit bigger than 2;
        // it ends once the building is the unit's clan's.
        for (id, size) in [(teleport.id, 1), (own.id, 1), (plant.id, 3)] {
            let mut one = Behaviour::new(5);
            one.order(&Order { code: orders::CAPTURE, parameter: 0, target: Target::LogicId(id) });
            one.takt(&Senses { size_class: size, ..capturer(&seen, &all, Vec3::ZERO, true) });
            assert_eq!(one.task(), Task::Stop, "{id} size {size}");
        }
        let mut one = Behaviour::new(5);
        one.order(&Order { code: orders::SEARCH, parameter: 0, target: Target::LogicId(plant.id) });
        let t = one.takt(&capturer(&seen, &all, Vec3::ZERO, true));
        assert_eq!(t.walk, Walk::To(Vec3::new(270.0, 5.0, 0.0), GO_SPEED));
        let taken = [Seen { own: true, ..plant }];
        one.takt(&capturer(&taken, &all, Vec3::new(300.0, 0.0, 1.0), true));
        assert_eq!(one.task(), Task::Stop);
    }

    /// Nothing times a walk in out (docs/31, "Each tick"): a flyer sent after one building that
    /// has landed and walks in, and whose way onto the pod is stood in, keeps its landing flag
    /// and walks in again each time its walker comes idle short of the pod -- ten minutes of
    /// takts and on -- until the building is its clan's, or gone (`0x10030362`, `0x1003098b`).
    #[test]
    fn a_landing_walk_in_that_never_gets_there_is_never_timed_out() {
        let generator = Seen { building: true, type_word: GENERATOR, ..unit(-2_147_483_634, 500.0, 0.0) };
        let all = [Places {
            id: generator.id,
            complete: true,
            pod: Some(Vec3::new(500.0, 0.0, 1.0)),
            contour: vec![Vec3::new(470.0, 5.0, 0.0), Vec3::new(530.0, 5.0, 0.0)],
        }];
        let seen = [generator];
        let at = |now_ms: f64, x: f32, idle: bool| Senses {
            now_ms,
            ..capturer(&seen, &all, Vec3::new(x, 0.0, 1.0), idle)
        };
        let mut b = Behaviour::new(5);
        b.order(&Order { code: orders::CAPTURE, parameter: 0, target: Target::LogicId(generator.id) });
        assert_eq!(b.takt(&at(0.0, 0.0, true)).walk, Walk::To(Vec3::new(470.0, 5.0, 0.0), GO_SPEED));
        let inside = Walk::Inside(generator.id, Vec3::new(500.0, 0.0, 1.0), GO_SPEED);
        assert_eq!(b.takt(&at(1000.0, 470.0, true)).walk, inside);
        // Six metres short of the pod, its walker busy and then idle, turn about, for ten
        // minutes of the unit's takts: it holds its walk, and plans the same walk in again.
        let mut now = 1000.0;
        while now < 600_000.0 {
            now += 300.0;
            let idle = (now as u64 / 300).is_multiple_of(2);
            let walk = b.takt(&at(now, 494.0, idle)).walk;
            assert_eq!(walk, if idle { inside } else { Walk::Keep }, "at {now} ms");
            assert!(matches!(b.task(), Task::Search { landing: true, .. }), "still landing at {now} ms");
        }
        // Taken by its clan at last, the search ends.
        let taken = [Seen { own: true, ..generator }];
        b.takt(&Senses { now_ms: now + 300.0, ..capturer(&taken, &all, Vec3::new(494.0, 0.0, 1.0), true) });
        assert_eq!(b.task(), Task::Stop);
    }

    /// Search minerals (`0x100306f0`, `0x10030300`): to the nearest lode not found across the
    /// ground, past any building or hostile it knows; on to the next should another find it
    /// first; found within 10 of it once its walker stops, and over. With none left it roams, and
    /// it never makes off from a hostile as a capture with nothing to take does.
    #[test]
    fn search_minerals_walks_to_the_nearest_lode_not_found_and_ends_within_10_of_it() {
        let lode = |x: f32, found: bool| Lode { position: Vec3::new(x, 0.0, 37.0), found };
        let lodes = [lode(100.0, true), lode(900.0, false), lode(500.0, false)];
        let plant = Seen { building: true, type_word: 0x8000_0010, ..unit(-9, 60.0, 0.0) };
        let hostile = Seen { hostile: true, ..unit(5, 80.0, 0.0) };
        let seen = [plant, hostile];
        let at = |now_ms: f64, x: f32, idle: bool| senses(&seen, now_ms, Vec3::new(x, 0.0, 2.0), idle);
        let order =
            Order { code: orders::SEARCH, parameter: 0, target: Target::TypeMask(crate::hq::MINERALS) };
        let to = |x: f32| Walk::To(Vec3::new(x, 0.0, 0.0), GO_SPEED);

        let mut b = Behaviour::new(7);
        b.order(&order);
        assert_eq!(b.takt(&Senses { lodes: &lodes, ..at(0.0, 0.0, true) }).walk, to(500.0));
        // Neither its timer nor the hostile by it turns it aside while it walks.
        let t = b.takt(&Senses { lodes: &lodes, ..at(60_000.0, 200.0, false) });
        assert_eq!((t.walk, b.tasks.len()), (Walk::Keep, 1));
        // Another finds that lode: on to the next at once.
        let mut fewer = lodes;
        fewer[2].found = true;
        assert_eq!(b.takt(&Senses { lodes: &fewer, ..at(61_000.0, 300.0, false) }).walk, to(900.0));
        // Stopped short it walks on; passing within 10 finds nothing; stopped there finds it.
        assert_eq!(b.takt(&Senses { lodes: &fewer, ..at(62_000.0, 889.0, true) }).walk, to(900.0));
        assert_eq!(b.takt(&Senses { lodes: &fewer, ..at(63_000.0, 895.0, false) }).walk, Walk::Keep);
        assert_eq!(b.take_found(), None);
        b.takt(&Senses { lodes: &fewer, ..at(64_000.0, 890.0, true) });
        assert_eq!((b.take_found(), b.take_found(), b.task()), (Some(1), None, Task::Stop));

        // A flyer over its lode plans once more before it finds it (`0x10030412`).
        let mut flyer = Behaviour::new(7);
        flyer.order(&order);
        let over = |now_ms: f64| Senses { lodes: &lodes, flyer: true, ..at(now_ms, 499.0, true) };
        assert_eq!(flyer.takt(&over(0.0)).walk, to(500.0));
        assert_eq!((flyer.takt(&over(1000.0)).walk, flyer.take_found()), (to(500.0), None));
        flyer.takt(&over(2000.0));
        assert_eq!(flyer.take_found(), Some(2));

        // With every lode found it roams, inside the map by 100.
        let mut idle = Behaviour::new(3);
        idle.order(&order);
        let Walk::To(p, _) = idle.takt(&at(0.0, 0.0, true)).walk else { panic!() };
        assert!((100.0..=1900.0).contains(&p.x) && (100.0..=1900.0).contains(&p.y), "roams: {p}");
        assert!(matches!(idle.task(), Task::Search { search: Search::Minerals(None), .. }));
    }

    #[test]
    fn seek_and_destroy_walks_to_the_nearest_enemy_and_otherwise_roams_and_refit_fails() {
        let far_enemy = Seen { hostile: true, ..unit(5, 1500.0, 0.0) };
        let mut b = Behaviour::new(11);
        b.order(&Order { code: orders::SEARCH, parameter: 0, target: Target::Any });
        let t = b.takt(&senses(&[far_enemy], 0.0, Vec3::ZERO, true));
        assert_eq!(t.walk, Walk::To(far_enemy.position, 1.0));
        let t = b.takt(&senses(&[], 20_000.0, Vec3::ZERO, true));
        let Walk::To(p, _) = t.walk else { panic!() };
        assert!((100.0..=1900.0).contains(&p.x) && (100.0..=1900.0).contains(&p.y), "roams: {p}");

        let mut capture = Behaviour::new(2);
        capture.order(&Order {
            code: orders::SEARCH,
            parameter: 0,
            target: Target::TypeMask(orders::CAPTURE_TYPES),
        });
        let bridge = Seen { building: true, type_word: BRIDGE, ..unit(3, 50.0, 0.0) };
        let t = capture.takt(&senses(&[bridge], 0.0, Vec3::ZERO, true));
        assert!(matches!(t.walk, Walk::To(p, _) if p != bridge.position), "a bridge is never captured");

        let mut refit = Behaviour::new(5);
        refit.order(&Order { code: orders::RELOAD, parameter: 0, target: Target::NotDefined });
        refit.takt(&senses(&[], 0.0, Vec3::ZERO, true));
        assert_eq!(refit.task(), Task::Stop, "with no dock a refit fails at its start");
    }

    /// A building's first ground-level dock, of the unit's own clan unless `own` is false, at x,
    /// reached at `reach` by the walker's search.
    fn dock(id: i32, x: f32, own: bool, reach: Option<f32>) -> Dock {
        Dock {
            id,
            index: 0,
            at: Vec3::new(x, 0.0, 0.0),
            ground_level: true,
            radius: 10.0,
            height: 12.0,
            below: 8.4,
            own,
            damaged: false,
            reach,
            corner: None,
        }
    }

    #[test]
    fn a_refit_picks_the_dock_its_walk_costs_least_waits_there_walks_off_and_ends() {
        // The Outpost at 100, the search's way to it dear; a generator at 300 the cheapest; an
        // ally's factory at 50 with no way to it.
        let docks = [
            dock(-1, 100.0, true, Some(500.0)),
            dock(-2, 300.0, true, Some(200.0)),
            dock(-3, 50.0, false, None),
        ];
        let hurt = Condition { life: 0.4, charge: 0.5, ammo: 0.5, ..Condition::default() };
        let refitting = |now: f64, x: f32, size: u8, idle: bool, condition: Condition| Senses {
            docks: &docks,
            condition,
            size_class: size,
            ..senses(&[], now, Vec3::new(x, 0.0, 0.0), idle)
        };
        let order = Order { code: orders::RELOAD, parameter: 0, target: Target::NotDefined };

        // Tiny or large, the least reach wins, though it lies farthest: the size is read by nothing.
        for size in [1, 2, 4] {
            let mut b = Behaviour::new(5);
            b.order(&order);
            let t = b.takt(&refitting(0.0, 0.0, size, true, hurt));
            assert_eq!(t.walk, Walk::Inside(-2, docks[1].at, GO_SPEED), "size {size}");
            assert!(matches!(b.task(), Task::Reload { dock: Some((-2, 0)), state: Refit::Walking, .. }));
        }
        let mut b = Behaviour::new(5);
        b.order(&order);
        b.takt(&refitting(0.0, 0.0, 2, true, hurt));
        // On the way it keeps the walk; there once the walker has nothing left, wherever it is.
        assert_eq!(b.takt(&refitting(100.0, 150.0, 2, false, hurt)).walk, Walk::Keep);
        b.takt(&refitting(200.0, 250.0, 2, true, hurt));
        assert!(
            matches!(b.task(), Task::Reload { state: Refit::Docked, since_ms: 200.0, .. }),
            "{:?}",
            b.task()
        );
        // Waiting, it holds; full, it walks off to a point within 100 of it, and is done once that
        // walk is.
        assert_eq!(b.takt(&refitting(5_000.0, 300.0, 2, true, hurt)).walk, Walk::Keep);
        let t = b.takt(&refitting(6_000.0, 300.0, 2, true, Condition::default()));
        let Walk::To(off, _) = t.walk else { panic!("{:?}", t.walk) };
        assert!((off.x - 300.0).abs() <= 100.0 && off.y.abs() <= 100.0, "walks off to {off}");
        assert!(matches!(b.task(), Task::Reload { state: Refit::Leaving, .. }));
        assert_eq!(b.takt(&refitting(7_000.0, 310.0, 2, false, Condition::default())).walk, Walk::Keep);
        b.takt(&refitting(8_000.0, 320.0, 2, true, Condition::default()));
        assert_eq!(b.task(), Task::Stop, "the walk off done, the refit is over");

        // It walks off only to a point the go takes (`SetTarget`, `0x1003bfdf`): with the search
        // finding its way only west of x 250, a point there, from the second square if need be;
        // with none, it waits on at the dock ("*** Error!!! Cannot leave ReXer").
        for (west, square) in [(250.0, 100.0), (110.0, 300.0)] {
            let reachable = |x: f32, _: f32| x < west;
            let mut b = Behaviour::new(5);
            b.order(&order);
            b.takt(&refitting(0.0, 0.0, 2, true, hurt));
            b.takt(&refitting(200.0, 300.0, 2, true, hurt));
            let full = Senses {
                takes: Usable(&reachable),
                ..refitting(6_000.0, 300.0, 2, true, Condition::default())
            };
            let Walk::To(off, _) = b.takt(&full).walk else { panic!("west of {west}") };
            assert!(off.x < west && (off.x - 300.0).abs() <= square, "walks off to {off}");
        }
        let never = |_: f32, _: f32| false;
        let mut b = Behaviour::new(5);
        b.order(&order);
        b.takt(&refitting(0.0, 0.0, 2, true, hurt));
        b.takt(&refitting(200.0, 300.0, 2, true, hurt));
        let full =
            Senses { takes: Usable(&never), ..refitting(6_000.0, 300.0, 2, true, Condition::default()) };
        assert_eq!(b.takt(&full).walk, Walk::Keep);
        assert!(matches!(b.task(), Task::Reload { state: Refit::Docked, .. }), "{:?}", b.task());

        // Ten seconds unfilled at the dock, it picks again and walks there again.
        let mut b = Behaviour::new(5);
        b.order(&order);
        b.takt(&refitting(0.0, 0.0, 2, true, hurt));
        b.takt(&refitting(1_000.0, 290.0, 2, true, hurt));
        assert_eq!(b.takt(&refitting(10_900.0, 290.0, 2, true, hurt)).walk, Walk::Keep);
        let t = b.takt(&refitting(11_100.0, 290.0, 2, true, hurt));
        assert_eq!(t.walk, Walk::Inside(-2, docks[1].at, GO_SPEED));
        assert!(matches!(b.task(), Task::Reload { state: Refit::Walking, since_ms: 11_100.0, .. }));

        // A dock that has gone, or turned damaged, ends the walk to it.
        let mut b = Behaviour::new(5);
        b.order(&order);
        b.takt(&refitting(0.0, 0.0, 2, false, hurt));
        b.takt(&Senses { docks: &[], condition: hurt, ..senses(&[], 0.0, Vec3::ZERO, false) });
        assert_eq!(b.task(), Task::Stop);
        let damaged = [Dock { damaged: true, ..docks[1] }];
        let mut b = Behaviour::new(5);
        b.order(&order);
        b.takt(&Senses { docks: &damaged, condition: hurt, ..senses(&[], 0.0, Vec3::ZERO, false) });
        b.takt(&Senses { docks: &damaged, condition: hurt, ..senses(&[], 0.0, Vec3::ZERO, false) });
        assert_eq!(b.task(), Task::Stop, "its dock on a damaged node");
    }

    #[test]
    fn a_refit_picked_at_an_allys_dock_ends_at_its_first_takt_and_one_with_no_way_fails() {
        let hurt = Condition { life: 0.4, ..Condition::default() };
        let order = Order { code: orders::RELOAD, parameter: 0, target: Target::NotDefined };
        // The ally's factory the cheapest: picked, and the walk's first takt ends the refit.
        let docks = [dock(-1, 300.0, true, Some(900.0)), dock(-3, 50.0, false, Some(100.0))];
        let mut b = Behaviour::new(5);
        b.order(&order);
        let t = b.takt(&Senses { docks: &docks, condition: hurt, ..senses(&[], 0.0, Vec3::ZERO, true) });
        assert_eq!(t.walk, Walk::Inside(-3, docks[1].at, GO_SPEED), "an ally's dock is picked");
        b.takt(&Senses { docks: &docks, condition: hurt, ..senses(&[], 100.0, Vec3::ZERO, false) });
        assert_eq!(b.task(), Task::Stop, "and the refit ends at once: another clan's building");

        // No way to any dock: a walker fails at its start ("No Where to reX...").
        let docks = [dock(-1, 300.0, true, None), dock(-2, 60.0, true, None)];
        let mut b = Behaviour::new(5);
        b.order(&order);
        b.takt(&Senses { docks: &docks, condition: hurt, ..senses(&[], 0.0, Vec3::ZERO, true) });
        assert_eq!(b.task(), Task::Stop);
        // A flyer picks again by distance across the ground, and goes to the building's corner
        // first; there, it walks in.
        let corner = Vec3::new(40.0, 20.0, 0.0);
        let docks =
            [dock(-1, 300.0, true, None), Dock { corner: Some(corner), ..dock(-2, 60.0, true, None) }];
        let flying = |now: f64, idle: bool| Senses {
            docks: &docks,
            condition: hurt,
            flyer: true,
            ..senses(&[], now, Vec3::ZERO, idle)
        };
        let mut b = Behaviour::new(5);
        b.order(&order);
        assert_eq!(b.takt(&flying(0.0, true)).walk, Walk::To(corner, GO_SPEED));
        assert!(matches!(b.task(), Task::Reload { dock: Some((-2, 0)), state: Refit::Landing, .. }));
        assert_eq!(b.takt(&flying(100.0, false)).walk, Walk::Keep);
        assert_eq!(b.takt(&flying(200.0, true)).walk, Walk::Inside(-2, docks[1].at, GO_SPEED));
        assert!(matches!(b.task(), Task::Reload { state: Refit::Walking, .. }));
    }

    #[test]
    fn a_unit_that_needs_service_sends_itself_to_a_dock_and_repairs_itself_while_it_is_scratched() {
        let docks = [dock(-1, 100.0, true, Some(100.0))];
        let of = |condition: Condition| Senses {
            docks: &docks,
            condition,
            ..senses(&[], 0.0, Vec3::new(0.0, 0.0, 0.0), true)
        };
        let scratched = Condition { life: 0.7, ..Condition::default() };

        // Only scratched: it needs no service and is over `Decision_RepairOn`'s 0.5, so its
        // repair system stays off, and it stays on its order.
        let mut b = Behaviour::new(3);
        b.order(&Order { code: orders::STAYGROUND, parameter: 0, target: Target::NotDefined });
        b.takt(&of(scratched));
        assert_eq!(b.task(), Task::StayGround);
        assert!(!b.repair, "0.7 of its life is over the 0.5 that switches it on");
        // Under half its life it switches it on, and repaired whole it keeps it on: nothing is
        // over `Decision_RepairOff`'s 1. A flat battery switches it off whatever.
        b.takt(&of(Condition { life: 0.45, ..Condition::default() }));
        assert!(b.repair, "under 0.5 the repair decision switches it on");
        b.takt(&of(Condition { life: 1.0, ..Condition::default() }));
        assert!(b.repair, "a whole life is not over 1");
        b.takt(&of(Condition { life: 0.7, charge: 0.05, ..Condition::default() }));
        assert!(!b.repair, "under a tenth of a battery nothing is repaired");

        // Under half its life it sends itself to a dock, and standby is not interrupted.
        let hurt = Condition { life: 0.4, ..Condition::default() };
        let mut b = Behaviour::new(3);
        b.order(&Order { code: orders::STAYGROUND, parameter: 0, target: Target::NotDefined });
        b.takt(&of(hurt));
        assert_eq!(b.task(), Task::StayGround, "standby answers 0 for a refit");
        let mut b = Behaviour::new(3);
        b.order(&Order { code: orders::GO, parameter: 0, target: Target::Place([500.0, 0.0, 0.0]) });
        b.takt(&of(hurt));
        assert!(matches!(b.task(), Task::Reload { .. }), "a route lets a refit through: {:?}", b.task());
        // Guns mostly dry send it too, and starting the trip turns its repair system off.
        let mut b = Behaviour::new(3);
        b.order(&Order { code: orders::SEARCH, parameter: 0, target: Target::Any });
        b.takt(&of(Condition { guns_dry: true, ..Condition::default() }));
        assert!(matches!(b.task(), Task::Reload { .. }));
        assert!(!b.repair);
        // With no dock in the world it stays on its order.
        let mut b = Behaviour::new(3);
        b.order(&Order { code: orders::SEARCH, parameter: 0, target: Target::Any });
        b.takt(&Senses { condition: hurt, ..senses(&[], 0.0, Vec3::ZERO, true) });
        assert!(matches!(b.task(), Task::Search { .. }));
    }

    /// The repair decision (`0x10017c70`) asks the life and the wear (`0x1001c700`) and neither
    /// the charge nor the guns, which send a unit to a dock alone; a capture refuses a refit only
    /// to a unit that wants charge alone and has over 0.3 of it (`0x10030000`).
    #[test]
    fn a_worn_part_switches_repair_on_and_an_empty_gun_or_battery_only_sends_to_a_dock() {
        let whole = Condition::default();
        let worn = Condition { worn: true, ..whole };
        let dry = Condition { guns_dry: true, ..whole };
        let flat = Condition { charge: 0.4, ..whole };
        let on = |c: &Condition, building: bool| repair_switch(false, c, building);
        assert!(on(&worn, true) && on(&worn, false), "a tower at 92% with its turret shot off");
        assert!(!on(&dry, false) && !on(&flat, false) && !on(&whole, true));
        assert!(!on(&Condition { charge: 0.25, ..worn }, true), "with the battery to do it");
        for c in [worn, dry, flat] {
            assert!(c.wants_dock(), "{c:?}");
        }
        assert!(!whole.wants_dock());

        let capture = Task::search(Search::Building(-5));
        let hurt = Condition { life: 0.45, ..whole };
        let hurt_and_flat = Condition { charge: 0.4, ..hurt };
        for (c, lets) in [(worn, 1.0), (hurt, 1.0), (hurt_and_flat, 1.0), (flat, 0.0), (dry, 1.0)] {
            assert_eq!(capture.refit_priority(c), lets, "{c:?}");
        }
        assert_eq!(capture.refit_priority(Condition { charge: 0.3, ..whole }), 1.0);
    }

    #[test]
    fn a_repair_system_the_burn_switched_off_comes_on_again_only_after_the_next_task_starts() {
        // `0x10019a80` sends only what differs from its latch `+0xaf`, which nothing but its
        // constructor and itself writes; every task's start sends off (`0x10034930`).
        let of = |life: f32| Senses {
            condition: Condition { life, ..Condition::default() },
            ..senses(&[], 0.0, Vec3::ZERO, true)
        };
        let mut b = Behaviour::new(3);
        b.order(&Order { code: orders::STAYGROUND, parameter: 0, target: Target::NotDefined });
        assert_eq!(b.take_repair(), None, "the latch starts off, and off is not sent again");
        b.takt(&of(0.4));
        assert_eq!(b.take_repair(), Some(true), "under half its life the decision sends on");
        // The burn switches the device itself off; the decision still asks for on, which the
        // latch holds already, so nothing is sent, however long the unit stays under half.
        for _ in 0..5 {
            b.takt(&of(0.4));
            assert_eq!(b.take_repair(), None);
        }
        // A task's start sends off and clears the latch, and the next decision sends on.
        b.order(&Order { code: orders::STAYGROUND, parameter: 0, target: Target::NotDefined });
        assert_eq!(b.take_repair(), Some(false));
        b.takt(&of(0.4));
        assert_eq!(b.take_repair(), Some(true));
        // Over half its life after a start, nothing asks for it: it stays off.
        b.order(&Order { code: orders::STAYGROUND, parameter: 0, target: Target::NotDefined });
        assert_eq!(b.take_repair(), Some(false));
        b.takt(&of(0.9));
        assert_eq!(b.take_repair(), None);
    }

    #[test]
    fn an_escape_from_a_building_goes_20_to_70_beyond_its_construction_sphere_and_waits_it_out() {
        // `0x1002bfce`-`0x1002c0c9`: about the sphere `IBuilding` slot 15 answers, not the unit.
        let (centre, radius) = (Vec3::new(900.0, 700.0, 10.0), 60.0);
        let sphere = move |id: i32| (id == -7).then_some((centre, radius));
        let order = Order { code: orders::LEAVE, parameter: 0, target: Target::LogicId(-7) };
        let at = Vec3::new(905.0, 705.0, 3.0);
        for seed in 1..200 {
            let mut b = Behaviour::new(seed);
            b.order(&order);
            let t = b.takt(&Senses { spheres: Spheres(&sphere), ..senses(&[], 0.0, at, true) });
            let Walk::To(p, _) = t.walk else { panic!("{t:?}") };
            let d = p.truncate().distance(centre.truncate()) - radius;
            assert!((20.0..=70.0).contains(&d), "{d} beyond the sphere");
        }
        // There, it stands by while the building clears its ground, and then it is over.
        let clearing = |id: i32| id == -7;
        let mut b = Behaviour::new(1);
        b.order(&order);
        let there = |idle: bool| Senses { spheres: Spheres(&sphere), ..senses(&[], 0.0, at, idle) };
        b.takt(&there(true));
        b.takt(&Senses { clearing: Clearing(&clearing), ..there(true) });
        assert!(matches!(b.task(), Task::Leave { from: Some(-7), .. }));
        b.takt(&there(true));
        assert_eq!(b.task(), Task::Stop);
        // With the building gone there is nothing to keep off: "Cannot LeaveOut".
        let mut gone = Behaviour::new(1);
        gone.order(&order);
        gone.takt(&senses(&[], 0.0, at, true));
        assert_eq!(gone.task(), Task::Stop);
    }

    #[test]
    fn a_go_its_walker_finds_no_way_to_fails_at_once() {
        // "Target is unreachable... Fail GoOrder" (`0x1002b631`).
        let order = Order { code: orders::GO, parameter: 0, target: Target::Place([500.0, 0.0, 0.0]) };
        let mut b = Behaviour::new(1);
        b.order(&order);
        assert!(matches!(b.takt(&senses(&[], 0.0, Vec3::ZERO, true)).walk, Walk::To(..)));
        b.takt(&Senses { walk_refused: true, ..senses(&[], 16.0, Vec3::ZERO, false) });
        assert_eq!(b.task(), Task::Stop);
    }

    #[test]
    fn roaming_patrol_and_escape_points_lie_on_usable_areals_but_a_flyers_patrol_points_need_not() {
        // Only the strip x < 300 is usable.
        let west = |x: f32, _: f32| x < 300.0;
        let usable =
            Senses { usable: Usable(&west), ..senses(&[], 20_000.0, Vec3::new(1000.0, 1000.0, 0.0), true) };
        let mut seek = Behaviour::new(11);
        seek.order(&Order { code: orders::SEARCH, parameter: 0, target: Target::Any });
        let Walk::To(p, _) = seek.takt(&usable).walk else { panic!() };
        assert!(p.x < 300.0 && p.x > 100.0, "roams onto usable ground: {p}");

        let mut walker = Behaviour::new(21);
        walker.order(&place_patrol(300.0, 1000.0));
        walker.takt(&Senses { now_ms: 0.0, ..usable });
        assert!(walker.patrol_loop.iter().all(|p| p.x < 300.0), "{:?}", walker.patrol_loop);
        let mut flyer = Behaviour::new(21);
        flyer.order(&place_patrol(300.0, 1000.0));
        flyer.takt(&Senses { now_ms: 0.0, flyer: true, ..usable });
        assert!(flyer.patrol_loop.iter().any(|p| p.x >= 300.0), "{:?}", flyer.patrol_loop);

        // The escape looks out to 1,000 for usable ground, and fails with none.
        let mut leave = Behaviour::new(4);
        leave.order(&Order { code: orders::LEAVE, parameter: 0, target: Target::NotDefined });
        let Walk::To(p, _) = leave.takt(&usable).walk else { panic!() };
        assert!(p.x < 300.0 && (p.x - 1000.0).abs() <= 1000.0, "{p}");
        let nowhere = |_: f32, _: f32| false;
        let mut stuck = Behaviour::new(4);
        stuck.order(&Order { code: orders::LEAVE, parameter: 0, target: Target::NotDefined });
        stuck.takt(&Senses { usable: Usable(&nowhere), ..usable });
        assert_eq!(stuck.task(), Task::Stop, "Cannot Leave");

        // A roam with no usable point among its 150 walks to the last one tried all the same,
        // somewhere inside the map less 100, which the walker then refuses.
        let mut lost = Behaviour::new(11);
        lost.order(&Order { code: orders::SEARCH, parameter: 0, target: Target::Any });
        let Walk::To(p, _) = lost.takt(&Senses { usable: Usable(&nowhere), ..usable }).walk else { panic!() };
        assert!((100.0..=1900.0).contains(&p.x) && (100.0..=1900.0).contains(&p.y), "the last tried: {p}");
    }

    #[test]
    fn a_capture_with_nothing_to_take_retreats_along_the_way_away_from_its_hostiles_from_the_maps_corner() {
        // Only a strip by the map's corner is usable: x from 70 to 80 along y = 0.
        let corner = |x: f32, y: f32| (70.0..=80.0).contains(&x) && y.abs() < 1.0;
        let order =
            Order { code: orders::SEARCH, parameter: 0, target: Target::TypeMask(orders::CAPTURE_TYPES) };
        // A hostile warrior 30 to the unit's west: the way away is +x, and 71 along it is the
        // first point on usable ground, never added to where the unit stands.
        let hostile = Seen { hostile: true, ..unit(9, 970.0, 1000.0) };
        let seen = [hostile];
        let at = Vec3::new(1000.0, 1000.0, 0.0);
        let mut b = Behaviour::new(2);
        b.order(&order);
        let t = b.takt(&Senses { usable: Usable(&corner), ..senses(&seen, 0.0, at, true) });
        assert_eq!(t.walk, Walk::To(Vec3::new(71.0, 0.0, 0.0), GO_SPEED));
        // One beyond 300 is no reason to retreat; with no direction, the corner itself is tried,
        // and off usable ground the unit roams.
        let far = [Seen { hostile: true, ..unit(9, 600.0, 1000.0) }];
        let mut b = Behaviour::new(2);
        b.order(&order);
        let t = b.takt(&Senses { usable: Usable(&corner), ..senses(&far, 0.0, at, true) });
        let Walk::To(p, _) = t.walk else { panic!("{t:?}") };
        assert!(p.x > 100.0 && p.y > 100.0, "roams: {p}");
    }

    #[test]
    fn a_go_walks_to_its_place_and_is_over_within_30_once_the_walker_stops() {
        let order = Order { code: orders::GO, parameter: 0, target: Target::Place([500.0, 0.0, 0.0]) };
        let mut b = Behaviour::new(2);
        assert!(b.insert_order(&order, orders::INSERT_REPLACE));
        let t = b.takt(&senses(&[], 0.0, Vec3::ZERO, true));
        assert_eq!((t.walk, t.fire_freely), (Walk::To(Vec3::new(500.0, 0.0, 0.0), 1.0), false));
        assert_eq!(b.takt(&senses(&[], 100.0, Vec3::new(100.0, 0.0, 0.0), false)).walk, Walk::Keep);
        // Stopped short, it sets off again; stopped within 30, it is over, and being the only
        // order it leaves a patrol of radius 150 about its place.
        assert!(matches!(b.takt(&senses(&[], 200.0, Vec3::new(400.0, 0.0, 0.0), true)).walk, Walk::To(..)));
        b.takt(&senses(&[], 300.0, Vec3::new(475.0, 0.0, 9.0), true));
        assert!(
            matches!(
                b.task(),
                Task::Patrol { guarded: Guarded::Place(at), radius: 150.0, .. } if at == Vec3::new(500.0, 0.0, 0.0)
            ),
            "{:?}",
            b.tasks
        );
        assert_eq!(b.tasks.len(), 1);
        // An enemy in reach does not pull it off its way.
        let enemy = Seen { hostile: true, ..unit(9, 50.0, 0.0) };
        let mut c = Behaviour::new(2);
        c.order(&order);
        c.takt(&senses(&[enemy], 0.0, Vec3::ZERO, true));
        assert!(matches!(c.task(), Task::Go { .. }));
    }

    /// Over at a place, a go that is the unit's only order appends a patrol of radius 150 about
    /// the place (`Behavior.dll:0x1002b83b`–`0x1002b8d7`), so a group sent to one place spreads
    /// out, each unit on its own loop; a go with another order behind it leaves nothing, and a
    /// route's last go does.
    #[test]
    fn a_lone_go_ends_in_a_patrol_of_150_about_its_place_and_one_with_another_behind_does_not() {
        let go = |x: f32| Order { code: orders::GO, parameter: 0, target: Target::Place([x, 0.0, 0.0]) };
        let mut b = Behaviour::new(5);
        assert!(b.insert_order(&go(100.0), orders::INSERT_REPLACE));
        assert!(b.insert_order(&go(300.0), orders::INSERT_TO_END));
        assert_eq!(b.orders_held(), 2);
        b.takt(&senses(&[], 0.0, Vec3::ZERO, true));
        b.takt(&senses(&[], 100.0, Vec3::new(90.0, 0.0, 0.0), true));
        assert!(matches!(b.task(), Task::Go { goal, .. } if goal.x == 300.0), "the next go: {:?}", b.tasks);
        assert_eq!(b.orders_held(), 1);
        b.takt(&senses(&[], 200.0, Vec3::new(295.0, 0.0, 0.0), true));
        let Task::Patrol { guarded: Guarded::Place(at), radius, .. } = b.task() else {
            panic!("{:?}", b.tasks)
        };
        assert_eq!((at, radius), (Vec3::new(300.0, 0.0, 0.0), 150.0));
        // Its loop is drawn about the place, within 150 on each axis.
        let t = b.takt(&senses(&[], 300.0, Vec3::new(295.0, 0.0, 0.0), true));
        let Walk::To(first, _) = t.walk else { panic!("{t:?}") };
        assert!((first.x - 300.0).abs() <= 150.0 && first.y.abs() <= 150.0, "{first}");
        // The empty stack's own stop is no order: a go put first on it is still the only one.
        let mut c = Behaviour::new(6);
        assert!(c.insert_order(&go(100.0), orders::INSERT_TO_START));
        assert_eq!((c.tasks.len(), c.orders_held()), (2, 1));
    }

    #[test]
    fn a_build_walks_to_its_site_and_waits_there_for_the_play() {
        let order = Order {
            code: orders::BUILD,
            parameter: 0x8000_0004_u32 as i32,
            target: Target::Placement([1026.0, 942.0, 81.0, 0.5]),
        };
        let mut b = Behaviour::new(2);
        b.order(&order);
        let t = b.takt(&senses(&[], 0.0, Vec3::ZERO, true));
        assert_eq!(t.walk, Walk::To(Vec3::new(1026.0, 942.0, 81.0), 1.0));
        b.takt(&senses(&[], 100.0, Vec3::ZERO, false));
        assert!(matches!(b.task(), Task::Build { state: BuildState::Going, .. }));
        b.takt(&senses(&[], 200.0, Vec3::ZERO, true));
        assert_eq!(
            b.task(),
            Task::Build {
                type_word: 0x8000_0004,
                site: [1026.0, 942.0, 81.0, 0.5],
                state: BuildState::Arrived
            }
        );
    }

    /// A builder's trip for ore (`0x10028b80`, `0x10028ff0`): none with 100 aboard or for a mine;
    /// else to its clan's holder, 100 a second there from the takt after it arrives until it holds
    /// the building's whole cost, what it owed made good, and on to the site.
    #[test]
    fn a_build_with_under_100_ore_aboard_loads_its_buildings_cost_on_the_way() {
        const STORAGE: u32 = 0x8000_0008;
        let build = |type_word: u32| Order {
            code: orders::BUILD,
            parameter: type_word as i32,
            target: Target::Placement([900.0, 0.0, 0.0, 0.5]),
        };
        let site = Walk::To(Vec3::new(900.0, 0.0, 0.0), 1.0);
        let place = Vec3::new(300.0, 0.0, 0.0);
        let inside = Walk::Inside(-7, place, 1.0);
        let at =
            |now_ms: f64, idle: bool, ore: BuildOre| Senses { ore, ..senses(&[], now_ms, Vec3::ZERO, idle) };
        let owing = BuildOre { held: -340.0, cost: 670.0, holder: None, source: Some((-7, place)) };
        let given = |type_word: u32, ore: BuildOre| {
            let mut b = Behaviour::new(2);
            b.order(&build(type_word));
            let walk = b.takt(&at(0.0, true, ore)).walk;
            (b, walk)
        };
        let state = |b: &Behaviour| match b.task() {
            Task::Build { state, .. } => Some(state),
            _ => None,
        };

        assert_eq!(given(STORAGE, BuildOre { held: 100.0, ..owing }).1, site, "100 is enough to set off");
        assert_eq!(given(MINE, owing).1, site, "a mine is never fetched for");
        let (b, walk) = given(STORAGE, BuildOre { source: None, ..owing });
        assert_eq!((walk, b.task()), (Walk::Clear, Task::Stop), "nowhere to load: it cannot run");
        assert_eq!(given(STORAGE, BuildOre { held: 99.0, ..owing }).1, inside);

        let (mut b, walk) = given(STORAGE, owing);
        assert_eq!((walk, state(&b)), (inside, Some(BuildState::ToOre { holder: -7 })));
        let picked = |held: f32, there: f32| BuildOre { held, holder: Some((there, true)), ..owing };
        assert_eq!(b.takt(&at(500.0, false, picked(-340.0, 500.0))).walk, Walk::Keep);
        b.takt(&at(1000.0, true, picked(-340.0, 500.0)));
        assert_eq!(
            (state(&b), b.take_loaded()),
            (Some(BuildState::Loading { holder: -7, since_ms: 1000.0 }), None)
        );
        b.takt(&at(1500.0, true, picked(-340.0, 500.0)));
        assert_eq!((b.take_loaded(), b.take_loaded()), (Some((-7, 50.0)), None));
        // No more than the holder has, and with none there it waits for more.
        b.takt(&at(2500.0, true, picked(-290.0, 20.0)));
        assert_eq!(b.take_loaded(), Some((-7, 20.0)));
        b.takt(&at(3500.0, true, picked(-270.0, 0.0)));
        assert_eq!(
            (b.take_loaded(), state(&b)),
            (Some((-7, 0.0)), Some(BuildState::Loading { holder: -7, since_ms: 3500.0 }))
        );
        // The last of it, no more than the cost, and off to the site in the same takt.
        let t = b.takt(&at(4500.0, true, picked(640.0, 500.0)));
        assert_eq!((b.take_loaded(), t.walk, state(&b)), (Some((-7, 30.0)), site, Some(BuildState::Going)));
    }

    /// The holder lost on the way sends it to the next (`0x10028e46`); a task over the build ending
    /// starts the build again (`0x10034930`), wherever it was; and a walk refused ends it.
    #[test]
    fn a_build_picks_again_with_its_holder_lost_or_after_an_escape_and_ends_with_its_walk_refused() {
        let order = Order {
            code: orders::BUILD,
            parameter: 0x8000_0008_u32 as i32,
            target: Target::Placement([900.0, 0.0, 0.0, 0.5]),
        };
        let source = |id: i32| Some((id, Vec3::new(300.0, 0.0, 0.0)));
        let ore = BuildOre { held: 0.0, cost: 670.0, holder: None, source: source(-7) };
        let at =
            |now_ms: f64, idle: bool, ore: BuildOre| Senses { ore, ..senses(&[], now_ms, Vec3::ZERO, idle) };
        let to_ore = |b: &Behaviour, id: i32| matches!(b.task(), Task::Build { state: BuildState::ToOre { holder }, .. } if holder == id);
        let mut b = Behaviour::new(2);
        b.order(&order);
        b.takt(&at(0.0, true, ore));
        assert!(to_ore(&b, -7));
        for lost in [None, Some((500.0, false))] {
            let next = BuildOre { holder: lost, source: source(-8), ..ore };
            assert!(matches!(b.takt(&at(500.0, false, next)).walk, Walk::Inside(-8, ..)));
            assert!(to_ore(&b, -8));
        }

        // Going to its site with its ore aboard, sent off a building; the walker idle as that ends.
        let full = BuildOre { held: 670.0, source: None, ..ore };
        let mut b = Behaviour::new(2);
        b.order(&order);
        b.takt(&at(0.0, true, full));
        b.tasks.push(Task::Leave { from: None, goal: Some(Vec3::Y) });
        let t = b.takt(&at(1000.0, true, full));
        assert_eq!(t.walk, Walk::To(Vec3::new(900.0, 0.0, 0.0), 1.0), "it sets off again");
        assert!(matches!(b.task(), Task::Build { state: BuildState::Going, .. }), "{:?}", b.task());
        b.takt(&Senses { walk_refused: true, ..at(2000.0, true, full) });
        assert_eq!(b.task(), Task::Stop, "no way to its site: the order is over, and nothing is built");
    }

    /// `MBehaviour::MakeNewOrder` asks the running task before the insert mode. A builder at its
    /// upgrade refuses everything (`0x100044f6`); one on its way there, another upgrade alone
    /// (`0x10004415`).
    #[test]
    fn a_builder_at_its_upgrade_takes_no_order_and_one_on_its_way_to_it_any_but_another_upgrade() {
        use orders::{INSERT_REPLACE, INSERT_TO_END, INSERT_TO_START};
        let go = Order { code: orders::GO, parameter: 0, target: Target::Place([5.0, 0.0, 0.0]) };
        let at = |state: UpgradeState| Task::Upgrade { building: 40, state, goal: None };
        for insert in [INSERT_REPLACE, INSERT_TO_START, INSERT_TO_END] {
            for state in [UpgradeState::Arrived, UpgradeState::Working] {
                let mut b = Behaviour::new(3);
                b.tasks = vec![at(state)];
                for order in [go, upgrade(41)] {
                    assert!(!b.insert_order(&order, insert) && !b.order(&order), "{state:?}, {order:?}");
                    assert_eq!(b.tasks, [at(state)]);
                }
            }
            let mut b = Behaviour::new(3);
            b.tasks = vec![at(UpgradeState::Going)];
            assert!(!b.insert_order(&upgrade(41), insert) && !b.order(&upgrade(41)));
            assert_eq!(b.tasks, [at(UpgradeState::Going)]);
            assert!(b.insert_order(&go, insert));
        }
        let mut b = Behaviour::new(3);
        b.tasks = vec![at(UpgradeState::Going)];
        assert!(b.order(&go) && matches!(b.tasks[..], [Task::Go { .. }]), "sent elsewhere on its way");
    }

    /// An escape is run to its end (`0x10004546`): an order given over it waits behind it, whatever
    /// its insert mode, in the place of the one waiting there, and of several waiting in the place
    /// of the first, the third and so on.
    #[test]
    fn an_order_given_over_an_escape_waits_for_its_end_in_the_place_of_the_one_waiting() {
        let to = |x: f32| Order { code: orders::GO, parameter: 0, target: Target::Place([x, 0.0, 0.0]) };
        let go = |x: f32| Task::from_order(&to(x));
        let leave = |goal: Option<Vec3>| Task::Leave { from: Some(-7), goal };
        for insert in [orders::INSERT_REPLACE, orders::INSERT_TO_START, orders::INSERT_TO_END] {
            for idle in [vec![], vec![Task::Stop]] {
                let mut b = Behaviour::new(3);
                b.tasks = idle;
                b.tasks.push(leave(Some(Vec3::Y)));
                assert!(b.insert_order(&to(1.0), insert));
                assert_eq!(b.tasks, [go(1.0), leave(Some(Vec3::Y))], "it goes on as it was");
                assert!(b.insert_order(&to(2.0), insert));
                assert_eq!(b.tasks, [go(2.0), leave(None)], "and starts again, the first taken out");
            }
            let mut b = Behaviour::new(3);
            b.tasks = vec![go(4.0), go(3.0), go(2.0), go(1.0), leave(Some(Vec3::Y))];
            assert!(b.insert_order(&to(9.0), insert));
            assert_eq!(b.tasks, [go(9.0), go(4.0), go(2.0), leave(None)]);
        }
    }

    #[test]
    fn a_transport_walks_where_the_play_sends_it_and_says_when_it_is_there() {
        let mut b = Behaviour::new(2);
        b.order(&Order { code: orders::TRANSPORT, parameter: -1, target: Target::NotDefined });
        assert_eq!(b.takt(&senses(&[], 0.0, Vec3::ZERO, true)).walk, Walk::Clear);
        *b.tasks.last_mut().unwrap() =
            Task::Transport { goal: Some(Vec3::X), place: Some(-5), going: false, arrived: false };
        assert_eq!(b.takt(&senses(&[], 10.0, Vec3::ZERO, true)).walk, Walk::Inside(-5, Vec3::X, 1.0));
        b.takt(&senses(&[], 20.0, Vec3::X, true));
        assert_eq!(
            b.task(),
            Task::Transport { goal: Some(Vec3::X), place: Some(-5), going: false, arrived: true }
        );
        // Stepping aside from a full storage, at a quarter of its top speed (`0x1003232a`).
        *b.tasks.last_mut().unwrap() =
            Task::Transport { goal: Some(Vec3::Y), place: None, going: false, arrived: false };
        assert_eq!(b.takt(&senses(&[], 30.0, Vec3::X, true)).walk, Walk::To(Vec3::Y, 0.25));
    }

    /// A building of the unit's own clan at `(x, y)`, its sphere `radius` about it.
    fn own_building(id: i32, x: f32, y: f32, radius: f32) -> Seen {
        Seen { building: true, own: true, radius, ..unit(id, x, y) }
    }

    fn upgrade(id: i32) -> Order {
        Order { code: orders::UPGRADE, parameter: 0, target: Target::LogicId(id) }
    }

    #[test]
    fn an_upgrade_walks_to_a_point_30_to_65_past_the_sphere_and_is_there_once_its_walker_is_done() {
        let hall = own_building(40, 500.0, 500.0, 50.0);
        let from = Vec3::new(500.0, 300.0, 0.0);
        let mut seen = Vec::new();
        for seed in 1..60 {
            let mut b = Behaviour::new(seed);
            b.order(&upgrade(40));
            let t = b.takt(&senses(&[hall], 0.0, from, true));
            let Walk::To(p, speed) = t.walk else { panic!("{:?}", t.walk) };
            assert_eq!(speed, GO_SPEED, "Go_SpeedPercent, the patrol block's +0x34");
            let d = p.truncate().distance(hall.position.truncate());
            assert!((80.0..=115.0).contains(&d), "r + 30 + up to 35: {d}");
            seen.push(d);
            // Standing on the point is not arriving: the walker's being done is.
            b.takt(&senses(&[hall], 100.0, p, false));
            assert!(matches!(b.task(), Task::Upgrade { state: UpgradeState::Going, .. }), "{:?}", b.task());
            let t = b.takt(&senses(&[hall], 200.0, from, true));
            assert!(matches!(b.task(), Task::Upgrade { state: UpgradeState::Arrived, .. }), "{:?}", b.task());
            assert_eq!(t.walk, Walk::Keep, "wherever its walk ended");
        }
        // The draw spreads over the band, not one ring.
        let (lo, hi) = seen.iter().fold((f32::MAX, f32::MIN), |(a, b), &d| (a.min(d), b.max(d)));
        assert!(lo < 90.0 && hi > 105.0, "{lo}..{hi}");
    }

    #[test]
    fn a_builder_already_between_20_and_70_past_the_sphere_takes_no_walk_for_its_upgrade() {
        let hall = own_building(40, 500.0, 500.0, 50.0);
        // Across the ground: its height over the building does not count (`0x10020f70`).
        for (d, walks) in
            [(70.0, true), (70.5, false), (95.0, false), (119.5, false), (120.0, true), (300.0, true)]
        {
            let at = Vec3::new(500.0 + d, 500.0, 40.0);
            let mut b = Behaviour::new(3);
            b.order(&upgrade(40));
            let t = b.takt(&senses(&[hall], 0.0, at, true));
            assert_eq!(matches!(t.walk, Walk::To(..)), walks, "{d}: {:?}", t.walk);
            if !walks {
                b.takt(&senses(&[hall], 100.0, at, true));
                assert!(matches!(b.task(), Task::Upgrade { state: UpgradeState::Arrived, .. }), "{d}");
            }
        }
    }

    #[test]
    fn an_upgrades_point_is_drawn_about_the_buildings_construction_sphere() {
        // The building's own sphere at (500, 500), r 50; its construction sphere 200 east, r 10.
        let hall = own_building(40, 500.0, 500.0, 50.0);
        let sphere = |id: i32| (id == 40).then_some((Vec3::new(700.0, 500.0, 7.0), 10.0));
        for seed in 1..30 {
            let mut b = Behaviour::new(seed);
            b.order(&upgrade(40));
            let s = Senses {
                spheres: Spheres(&sphere),
                ..senses(std::slice::from_ref(&hall), 0.0, Vec3::new(500.0, 300.0, 0.0), true)
            };
            let Walk::To(p, _) = b.takt(&s).walk else { panic!() };
            let d = p.truncate().distance(glam::Vec2::new(700.0, 500.0));
            assert!((40.0..=75.0).contains(&d), "{d}");
        }
        // And the builder standing 30 past it stays.
        let mut b = Behaviour::new(1);
        b.order(&upgrade(40));
        let s = Senses {
            spheres: Spheres(&sphere),
            ..senses(std::slice::from_ref(&hall), 0.0, Vec3::new(740.0, 500.0, 0.0), true)
        };
        assert_eq!(b.takt(&s).walk, Walk::Keep);
    }

    #[test]
    fn an_upgrade_with_no_point_its_walker_takes_in_100_tries_ends_as_it_starts() {
        let hall = own_building(40, 500.0, 500.0, 50.0);
        let tries = std::cell::Cell::new(0);
        let nowhere = |_: f32, _: f32| {
            tries.set(tries.get() + 1);
            false
        };
        let mut b = Behaviour::new(3);
        b.order(&upgrade(40));
        let t = b.takt(&Senses {
            usable: Usable(&nowhere),
            ..senses(&[hall], 0.0, Vec3::new(500.0, 300.0, 0.0), true)
        });
        assert_eq!(tries.get(), 100, "\"*** Error!!! Cannot find place where to upgrade\"");
        assert_eq!(b.task(), Task::Stop);
        assert!(!matches!(t.walk, Walk::To(..)), "{:?}", t.walk);
    }

    #[test]
    fn a_gun_scores_fully_out_to_half_its_round_speed_and_waits_by_its_magazine() {
        assert_eq!(distance_score(2.5, 0.0, 350.0, 4, SCORE_RAMP), 0.5);
        assert_eq!(distance_score(2.5, 0.0, 350.0, 4, 0.0), 1.0, "an animal's has no ramp");
        assert_eq!(distance_score(175.0, 0.0, 350.0, 4, SCORE_RAMP), 1.0);
        assert!((distance_score(438.75, 0.0, 350.0, 4, SCORE_RAMP) - 0.5).abs() < 1e-3);
        assert_eq!(distance_score(702.0, 0.0, 350.0, 4, SCORE_RAMP), 0.0);
        // The Small Bunker's lobbed `bf_f_01` (flags 12) and a missile (16) score at any range.
        assert_eq!(distance_score(180.0, 10.0, 45.0, 12, SCORE_RAMP), 1.0);
        assert_eq!(distance_score(900.0, 0.0, 80.0, 16, SCORE_RAMP), 1.1);
        assert_eq!(fire_wait_ms(2, 0.0), 500.0);
        assert!(fire_wait_ms(-1, 1.0) < 1e-3, "a gun with no magazine waits nothing");
        assert_eq!(fire_wait_ms(10, 1.0), 6000.0);
        // What the target's motion takes off is over the round's speed: 35 of a 350 m/s round's is
        // a tenth.
        assert!((distance_score(100.0, 35.0, 350.0, 4, SCORE_RAMP) - 0.9).abs() < 1e-6);
    }

    /// Only a target's motion across the line comes off a gun's score, √3 times it, whichever way
    /// it goes (`Behavior.dll:0x10024385`–`0x10024422`): a hero running round a 200 m/s cannon at
    /// 14 m/s keeps 0.879 of it, one who stands, comes straight on or falls keeps it all, and
    /// neither the unit's height over him nor his over it counts.
    #[test]
    fn a_target_that_crosses_the_line_scores_less_and_one_over_or_under_the_gun_as_much() {
        let (gun, at) = (Vec3::ZERO, Vec3::new(100.0, 0.0, 0.0));
        for run in [Vec3::Y * 14.0, Vec3::NEG_Y * 14.0, Vec3::new(9.0, 14.0, -3.0)] {
            assert!((crossing(gun, at, run) - 24.249).abs() < 1e-3, "{run}");
        }
        let across = crossing(gun, at, Vec3::Y * 14.0);
        assert!((distance_score(100.0, across, 200.0, 4, SCORE_RAMP) - 0.8788).abs() < 1e-3);
        for still in [Vec3::ZERO, Vec3::NEG_X * 14.0, Vec3::X * 14.0, Vec3::NEG_Z * 14.0] {
            for up in [-40.0, 0.0, 40.0] {
                assert!(crossing(gun, at + Vec3::Z * up, still) < 1e-3, "{still} {up}");
            }
        }
    }

    /// The line an AI unit asks for runs from 0.7 of its turret's sphere's radius out of the
    /// centre to the whole radius short of the aimed part's centre (`0x10024512`–`0x1002468b`).
    #[test]
    fn the_fire_line_starts_out_of_the_turrets_sphere_and_stops_short_of_the_parts() {
        let turret = (Vec3::new(0.0, 0.0, 2.0), 2.0);
        let part = (Vec3::new(100.0, 0.0, 2.0), 3.0);
        let (a, b) = fire_line(turret, part);
        assert!((a - Vec3::new(1.4, 0.0, 2.0)).length() < 1e-5, "{a}");
        assert!((b - Vec3::new(97.0, 0.0, 2.0)).length() < 1e-5, "{b}");
        // It keeps its direction: up a slope both ends move along it.
        let (a, b) = fire_line((Vec3::ZERO, 10.0), (Vec3::new(30.0, 0.0, 40.0), 5.0));
        assert!(
            (a - Vec3::new(4.2, 0.0, 5.6)).length() < 1e-4
                && (b - Vec3::new(27.0, 0.0, 36.0)).length() < 1e-4
        );
        // Spheres that reach each other leave the line centre to centre: 0.7 × 10 + 5 against 12.
        assert_eq!(
            fire_line((Vec3::ZERO, 10.0), (Vec3::new(12.0, 0.0, 0.0), 5.0)).1,
            Vec3::new(12.0, 0.0, 0.0)
        );
        assert_eq!(fire_line((Vec3::ZERO, 10.0), (Vec3::new(12.0, 0.0, 0.0), 5.0)).0, Vec3::ZERO);
        // And a unit with no turret, or a node with no slot, is a point.
        assert_eq!(fire_line((Vec3::ZERO, 0.0), (Vec3::X * 50.0, 0.0)), (Vec3::ZERO, Vec3::X * 50.0));
    }

    #[test]
    fn a_flyer_or_a_machine_below_half_a_metre_a_second_clears_the_low_bar_and_a_building_the_high() {
        const WARBOT: u32 = 0x0100_0000;
        const BUNKER: u32 = 0x8001_0000;
        // A flyer clears 0.45 at any speed.
        assert_eq!(fire_bar(true, 30.0, WARBOT), FIRE_BAR_LOW);
        // A walker at speed clears 0.85, from exactly 0.5 m/s up.
        assert_eq!(fire_bar(false, 12.0, WARBOT), FIRE_BAR_HIGH);
        assert_eq!(fire_bar(false, FIRE_BAR_SPEED, WARBOT), FIRE_BAR_HIGH);
        // A fixed tower, authored at 0.2 m/s, and a machine shot down to a crawl clear 0.45.
        assert_eq!(fire_bar(false, 0.2, WARBOT), FIRE_BAR_LOW);
        assert_eq!(fire_bar(false, 0.0, WARBOT), FIRE_BAR_LOW);
        // A building has no speed, and its Type puts it at 0.85.
        assert_eq!(fire_bar(false, 0.0, BUNKER), FIRE_BAR_HIGH);
    }

    #[test]
    fn a_hit_gated_at_once_puts_its_attack_on_the_stack_and_restarts_the_pause_before_any_takt() {
        let firer = unit(11, 300.0, 0.0);
        let other = unit(12, 200.0, 0.0);
        let seen = [firer, other];
        let mut b = Behaviour::new(7);
        // A stopped unit, its takt not running: the gate lets the first hit through at once.
        b.ask_now(Ask::Firer(11), &senses(&seen, 5000.0, Vec3::ZERO, true));
        assert!(b.asked.is_empty(), "nothing is left for a takt to answer");
        assert!(matches!(b.task(), Task::Attack { target: Some(11), ordered: false, .. }), "{:?}", b.task());
        let paused_until = b.interrupt_ms;
        assert!(
            (7000.0..=10_000.0).contains(&paused_until),
            "2 s plus up to 3 s from the hit: {paused_until}"
        );
        // A second firer's hit inside the pause is refused, and the pause is not restarted.
        b.ask_now(Ask::Firer(12), &senses(&seen, 5500.0, Vec3::ZERO, true));
        assert_eq!(b.tasks.len(), 2, "{:?}", b.tasks);
        assert!(matches!(b.task(), Task::Attack { target: Some(11), .. }));
        assert_eq!(b.interrupt_ms, paused_until);
    }

    /// The factory that makes every interrupt's task makes none for a unit that cannot move
    /// (`0x10034510`), so a gun tower takes up no hostile it sees, no unit that hits it and no
    /// refit. The gate's pause is asked and restarted before the factory (`0x10017aa0`), and the
    /// fire control points at the nearest hostile all the same.
    #[test]
    fn a_unit_that_cannot_move_takes_up_nothing_and_points_its_guns_at_the_nearest_hostile() {
        let enemy = Seen { hostile: true, ..unit(11, 200.0, 0.0) };
        let seen = [enemy];
        let docks = [dock(-1, 50.0, true, Some(40.0))];
        let hurt = Condition { life: 0.4, ..Condition::default() };
        let tower = |now: f64, hurts: bool| Senses {
            mobile: false,
            docks: if hurts { &docks } else { &[] },
            condition: if hurts { hurt } else { Condition::default() },
            ..senses(&seen, now, Vec3::ZERO, true)
        };
        let mut b = Behaviour::new(7);
        let mut takt = b.takt(&tower(1000.0, false));
        assert!(b.interrupt_ms > 1000.0, "the engagement restarts the pause: {}", b.interrupt_ms);
        for n in 0..600 {
            takt = b.takt(&tower(1050.0 + n as f64 * 50.0, false));
            assert_eq!(b.task(), Task::Stop, "no engagement");
        }
        assert_eq!((takt.target, takt.fire_freely), (Some(11), false), "it fires by its bar");
        let mut b = Behaviour::new(7);
        b.ask_now(Ask::Firer(11), &tower(5000.0, false));
        assert_eq!(b.task(), Task::Stop, "no attack on the unit that hit it");
        assert!((7000.0..=10_000.0).contains(&b.interrupt_ms), "{}", b.interrupt_ms);
        let mut b = Behaviour::new(7);
        b.takt(&Senses { seen: &[], ..tower(1000.0, true) });
        assert_eq!(b.task(), Task::Stop, "no refit");
        assert!(b.interrupt_ms > 1000.0, "{}", b.interrupt_ms);
    }

    /// A unit its own blast reaches is sent message `0x19` naming itself
    /// (`Control.dll:0x1000ebdf`, before the firer test). The handler asks for the attack on that
    /// id all the same (`Behavior.dll:0x10006560`), and the gate restarts its pause
    /// (`0x10017aa0`-`0x10017ab0`) before it refuses a target that is the unit itself: no attack,
    /// and a real firer's hit inside the next 2 to 5 s is refused too.
    #[test]
    fn a_hit_naming_the_unit_itself_takes_no_attack_and_restarts_the_pause() {
        let firer = unit(11, 300.0, 0.0);
        let seen = [firer];
        let mut b = Behaviour::new(7);
        b.ask_now(Ask::Firer(5), &senses(&seen, 5000.0, Vec3::ZERO, true));
        assert_eq!(b.task(), Task::Stop, "it turns on nothing");
        assert!((7000.0..=10_000.0).contains(&b.interrupt_ms), "{}", b.interrupt_ms);
        b.ask_now(Ask::Firer(11), &senses(&seen, 6000.0, Vec3::ZERO, true));
        assert_eq!(b.task(), Task::Stop, "the real firer's hit falls inside the pause");
    }

    /// A call for help (message `0x12d`, reason 5, `0x10018030`) sends each warrior that takes it
    /// at the hostile warrior, builder or transport nearest the place where the caller was hit
    /// (`0x10001120`), never at a hero, an HQ or a building, however near; and each task answers it
    /// its own way (slot 12), the attack held to the limit that task gives.
    #[test]
    fn a_call_for_help_goes_for_the_hostile_nearest_the_unit_hit_and_never_for_a_hero() {
        const HERO: u32 = 0x0102_0000;
        const HQ: u32 = 0x0101_0000;
        const TRANSPORT: u32 = 0x0100_2000;
        let place = Vec3::new(300.0, 0.0, 0.0);
        let hostile = |id, x, type_word| Seen { hostile: true, sensed: false, type_word, ..unit(id, x, 0.0) };
        let hero = hostile(1, 310.0, HERO);
        let hq = hostile(2, 290.0, HQ);
        let bunker = Seen { building: true, ..hostile(3, 300.0, 0x8001_0000) };
        let friend = Seen { hostile: false, own: true, ..hostile(4, 305.0, WARRIOR) };
        let near = hostile(5, 380.0, TRANSPORT);
        let nearer_the_called = hostile(6, 60.0, WARRIOR);
        let seen = [hero, hq, bunker, friend, near, nearer_the_called];
        let called = |b: &mut Behaviour, seen: &[Seen]| {
            b.ask(Ask::Help(place));
            b.takt(&senses(seen, 1000.0, Vec3::ZERO, true));
            b.task()
        };
        // A stopped unit: 80 off the place against 240, though 380 from itself, and no limit.
        let mut b = Behaviour::new(3);
        assert!(
            matches!(
                called(&mut b, &seen),
                Task::Attack { target: Some(5), limit: None, ordered: false, .. }
            ),
            "{:?}",
            b.task()
        );
        // Its attack answers the next call 0, whatever stands by it.
        let pause = b.interrupt_ms;
        b.ask(Ask::Help(Vec3::ZERO));
        b.takt(&senses(&seen, 20_000.0, Vec3::ZERO, false));
        assert!(matches!(b.task(), Task::Attack { target: Some(5), .. }), "{:?}", b.task());
        assert_eq!(b.interrupt_ms, pause, "refused before the pause is asked");

        // Against a lone hero it finds nothing: the task goes on, but the gate has paused and the
        // failed start has switched its repair system off.
        let mut b = Behaviour::new(3);
        b.repair = true;
        assert_eq!(called(&mut b, &[hero, hq, bunker, friend]), Task::Stop);
        assert!((3000.0..=6000.0).contains(&b.interrupt_ms), "{}", b.interrupt_ms);
        assert_eq!(b.take_repair(), Some(false));
        b.ask(Ask::Help(place));
        b.takt(&senses(&seen, 2500.0, Vec3::ZERO, true));
        assert_eq!(b.task(), Task::Stop, "nothing is taken while the gate pauses");

        // Nothing within 3,000 of the place, but one within 3,000 of the unit called: that one.
        let mut b = Behaviour::new(3);
        b.ask(Ask::Help(Vec3::new(3500.0, 0.0, 0.0)));
        b.takt(&senses(&[hostile(7, 400.0, WARRIOR)], 1000.0, Vec3::ZERO, true));
        assert!(matches!(b.task(), Task::Attack { target: Some(7), .. }), "{:?}", b.task());

        // A unit that cannot move pauses its gate and takes nothing.
        let mut b = Behaviour::new(3);
        b.ask(Ask::Help(place));
        b.takt(&Senses { mobile: false, ..senses(&seen, 1000.0, Vec3::ZERO, true) });
        assert_eq!(b.task(), Task::Stop);
        assert!(b.interrupt_ms >= 3000.0, "{}", b.interrupt_ms);
    }

    /// What each task answers a call for help (slot 12, reason 5): a patrol 1, about what it guards
    /// (`0x1002d2d5`), past a hit's own circle where it guards a unit; an armed follower 1 about its
    /// leader; a go and a standby 0 (`0x1002b39f`, `0x10031c80`).
    #[test]
    fn a_patrol_and_a_follower_answer_a_call_for_help_within_their_own_circles() {
        let guarded = Seen { own: true, ..unit(9, 10.0, 0.0) };
        let home = Seen { building: true, own: true, ..unit(-9, 0.0, 10.0) };
        let enemy = Seen { hostile: true, sensed: false, ..unit(5, 380.0, 0.0) };
        let seen = [guarded, home, enemy];
        let limit = |order: Order| {
            let mut b = Behaviour::new(3);
            assert!(b.order(&order));
            b.ask(Ask::Help(Vec3::new(300.0, 0.0, 0.0)));
            b.takt(&senses(&seen, 1000.0, Vec3::ZERO, true));
            match b.task() {
                Task::Attack { target: Some(5), limit: Some(l), .. } => Some((l.centre, l.radius)),
                Task::Attack { .. } => panic!("{:?}", b.task()),
                _ => None,
            }
        };
        let order = |code, parameter, target| Order { code, parameter, target };
        assert_eq!(limit(place_patrol(20.0, 0.0)), Some((Limited::Place(Vec3::new(20.0, 0.0, 0.0)), 120.0)));
        assert_eq!(
            limit(order(orders::PATROL, 150, Target::LogicId(-9))),
            Some((Limited::Place(home.position), 230.0))
        );
        assert_eq!(
            limit(order(orders::PATROL, 100, Target::LogicId(9))),
            Some((Limited::Unit(9), 208.0)),
            "100 x 1.3 + 78, where a hit's is 160"
        );
        let Some((Limited::Unit(9), radius)) = limit(order(orders::FOLLOW, 60, Target::LogicId(9))) else {
            panic!("a follower answers about its leader")
        };
        assert_eq!(radius, 60.0, "2 x 20 + 20");
        assert_eq!(limit(order(orders::GO, 0, Target::Place([900.0, 0.0, 0.0]))), None);
        assert_eq!(limit(order(orders::STAYGROUND, 0, Target::NotDefined)), None);
    }

    /// The asks of one takt are gated in the order they came: the first let through restarts the
    /// pause, which refuses the rest.
    #[test]
    fn of_a_hit_and_a_call_in_one_takt_the_first_is_answered() {
        let firer = unit(11, 300.0, 0.0);
        let enemy = Seen { hostile: true, sensed: false, ..unit(5, 380.0, 0.0) };
        let first = |asks: [Ask; 2]| {
            let mut b = Behaviour::new(3);
            asks.into_iter().for_each(|a| b.ask(a));
            b.takt(&senses(&[firer, enemy], 1000.0, Vec3::ZERO, true));
            let Task::Attack { target, .. } = b.task() else { panic!("{:?}", b.task()) };
            target
        };
        let (hit, call) = (Ask::Firer(11), Ask::Help(Vec3::new(300.0, 0.0, 0.0)));
        assert_eq!(first([hit, call]), Some(11));
        assert_eq!(first([call, hit]), Some(5));
    }
}
