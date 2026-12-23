//! The player's target: the list the driven unit keeps from its radar's contacts, the
//! picks the keys make, and what the takt drops and picks by itself. See
//! `docs/25-sensors.md`, "The player's target".

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// A building's sphere counts at 0.4 of its radius in the right button's pick, anything
/// else's at 0.6 (`iron3d.dll:0x10091780`).
pub const AIM_BUILDING_SPHERE: f32 = 0.4;
pub const AIM_SPHERE: f32 = 0.6;

/// The cells the landscape keeps its objects in: the grid's corner, a cell's size, and how many
/// there are across and down (docs/25, "The order a scan finds things in").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cells {
    pub lo: [f32; 2],
    pub size: [f32; 2],
    pub count: [usize; 2],
}

impl Cells {
    /// The cell a point lies in, one past the grid's edge taken as the edge's
    /// (`Terrain.dll:0x1001ce5d`-`0x1001ceba`, `0x1001f4fa`-`0x1001f55a`).
    pub fn at(&self, p: [f32; 2]) -> [usize; 2] {
        [0, 1].map(|a| {
            let cell = if self.size[a] > 0.0 { (p[a] - self.lo[a]) / self.size[a] } else { 0.0 };
            // A cast to an unsigned number holds what is below 0 to 0.
            (cell.floor() as usize).min(self.count[a].saturating_sub(1))
        })
    }
}

/// Where the walk down the world's tree comes to an object: the first cell its sphere covers and
/// its turn in the cell's list, or, for one that stands on a building, the building's, and its own
/// turn on the building's list of what stands on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Filed {
    pub cell: [usize; 2],
    pub turn: u64,
    pub aboard: Option<u64>,
}

impl Filed {
    /// Its place in a walk over the cells from `low` on, column by column, which takes an object
    /// in the first cell it is met in (`Terrain.dll:0x1001cec0`-`0x1001d15a`).
    pub fn place(self, low: [usize; 2]) -> Self {
        Self { cell: [0, 1].map(|a| self.cell[a].max(low[a])), ..self }
    }
}

/// What the list knows of an object, by the caller's numbering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    /// The object's placement, and its bounding sphere.
    pub position: Vec3,
    pub centre: Vec3,
    pub radius: f32,
    pub alive: bool,
    pub building: bool,
    /// Its clan's relation word toward the unit's is 0, and its clan is not nature's.
    pub hostile: bool,
    /// Of the unit's own clan.
    pub friend: bool,
    /// Never listed: a hero of the player's clan, a bridge or a ruin (`0x10091c80`).
    pub unlisted: bool,
    /// What it gives away (properties `0x45`, `0x43` and `0x44`, docs/25, "What a target gives
    /// away"): its mass, its area × what it asks on channels 0, 2 and 5, and its volume × what
    /// it asks on channels 0, 3 and 4, each cut by its detection shield.
    pub signature: [f32; 3],
    /// Where a scan comes to it.
    pub filed: Filed,
}

/// The radar's answer, kept for its period (`Control.dll:0x10024390`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Radar {
    /// Value 3, m, and value 4, ms.
    pub range: f32,
    pub period_ms: f32,
    /// Values 0, 1 and 2: what it makes of each signature.
    pub sensitivity: [f32; 3],
    /// Its node's life over its maximum × its power level, which ids `0x300`-`0x302` multiply
    /// the sensitivities by; the owner keeps it from the node and the power tick.
    pub level: f32,
    /// Its node has no life left (slot 2, `0x10021820`), which the owner keeps from the node.
    pub broken: bool,
    contacts: Vec<usize>,
    next_ms: f64,
}

impl Radar {
    pub fn new(range: f32, period_ms: f32, sensitivity: [f32; 3]) -> Self {
        Self {
            range,
            period_ms,
            sensitivity,
            level: 1.0,
            broken: false,
            contacts: Vec::new(),
            next_ms: f64::NEG_INFINITY,
        }
    }

    /// Whether a radar at `at` finds `target` now (`0x10024620`): it is alive, nearer than the
    /// range, and for any of the three, tried in the order mass, electronics, drive, sensitivity
    /// × life × level × signature × (1 − d²/R²) reaches 1. So a signature's reach stops short of
    /// the rim, R·√(1 − 1/(v·s)) out, and one whose v·s is 1 or less shows nowhere.
    pub fn sees(&self, at: Vec3, target: &Contact) -> bool {
        let d = target.position.distance(at);
        if self.broken || !target.alive || d >= self.range {
            return false;
        }
        let falloff = 1.0 - d * d / (self.range * self.range);
        self.sensitivity
            .iter()
            .zip(&target.signature)
            .any(|(sense, signature)| sense * self.level * signature * falloff >= 1.0)
    }

    /// What a new scan at `at` finds, less `own`, in the order it finds it: the world's walk goes
    /// over the landscape's `cells` its sphere's box covers, and through each one's list
    /// (docs/25, "The order a scan finds things in").
    fn find(&self, at: Vec3, own: Option<usize>, world: &[Contact], cells: &Cells) -> Vec<usize> {
        let low = cells.at([at.x - self.range, at.y - self.range]);
        let mut found: Vec<usize> =
            (0..world.len()).filter(|&i| Some(i) != own && self.sees(at, &world[i])).collect();
        found.sort_by_key(|&i| world[i].filed.place(low));
        found
    }

    /// The contacts of a radar at `at` by `now_ms`: none while its node is destroyed
    /// (`0x10024390` asks slot 2 first), the last answer while it is fresh, otherwise a new scan
    /// of the objects in [`Radar::sees`]' reach.
    pub fn scan(&mut self, now_ms: f64, at: Vec3, world: &[Contact], cells: &Cells) -> &[usize] {
        if self.broken {
            return &[];
        }
        if now_ms >= self.next_ms {
            self.next_ms = now_ms + f64::from(self.period_ms);
            self.contacts = self.find(at, None, world, cells);
        }
        &self.contacts
    }

    /// The object numbered `was` is numbered `now` from here on, in the answer kept.
    pub fn renumber(&mut self, was: usize, now: usize) {
        renumber(&mut self.contacts, was, now);
    }
}

fn renumber(contacts: &mut [usize], was: usize, now: usize) {
    contacts.iter_mut().filter(|i| **i == was).for_each(|i| *i = now);
}

/// What a unit record's target list last heard from its machine's radar, when nothing but the
/// list asks it: the radar keeps an answer for its period and for the class mask that asked
/// (`Control.dll:0x100243b3`-`0x100243cf`), and the list asks for units and buildings both
/// (`iron3d.dll:0x10090bd9`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Heard {
    pub contacts: Vec<usize>,
    next_ms: f64,
}

impl Default for Heard {
    fn default() -> Self {
        Self { contacts: Vec::new(), next_ms: f64::NEG_INFINITY }
    }
}

impl Heard {
    /// Whether the answer's period has run out, so that the next takt scans.
    pub fn due(&self, now_ms: f64) -> bool {
        now_ms >= self.next_ms
    }

    /// The list's takt on a machine at `at` with `radar`: nothing while the radar is broken, the
    /// last answer while it is fresh, else a new scan of `world`, less the machine itself, `own`.
    pub fn takt(
        &mut self,
        now_ms: f64,
        radar: &Radar,
        at: Vec3,
        own: usize,
        world: &[Contact],
        cells: &Cells,
    ) {
        if radar.broken {
            *self = Self::default();
        } else if self.due(now_ms) {
            self.next_ms = now_ms + f64::from(radar.period_ms);
            self.contacts = radar.find(at, Some(own), world, cells);
        }
    }

    /// The object numbered `was` is numbered `now` from here on, in the answer kept.
    pub fn renumber(&mut self, was: usize, now: usize) {
        renumber(&mut self.contacts, was, now);
    }
}

/// The distance across the ground, in x and y.
fn across(a: Vec3, b: Vec3) -> f32 {
    a.truncate().distance(b.truncate())
}

/// The driven unit's target list (`iron3d.dll`, the record's `+0x38`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TargetList {
    /// The listed contacts, in the radar's order.
    pub listed: Vec<usize>,
    /// The current target.
    pub current: Option<usize>,
    /// The last rebuild listed a hostile contact (`+0x20`).
    hostile_listed: bool,
}

/// What a list change asks the game to do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// The target changed: `TARGET_SELECTED`, and the guns relinked (`0x10090a70`).
    pub target: bool,
    /// A rebuild found a hostile after one that found none: `VOICE_ENEMY_DETECTED`.
    pub enemy_detected: bool,
}

impl TargetList {
    /// Set the target, and whether it changed.
    pub fn set(&mut self, target: Option<usize>) -> bool {
        let changed = self.current != target;
        self.current = target;
        changed
    }

    /// The object numbered `was` is numbered `now` from here on, listed or the target, which is
    /// no change of target.
    pub fn renumber(&mut self, was: usize, now: usize) {
        renumber(&mut self.listed, was, now);
        renumber(self.current.as_mut_slice(), was, now);
    }

    /// The list's takt on the unit the player drives (`0x10090bb0`): rebuild from
    /// `contacts` (`0x10091b90`), drop a target that is dead or out of `range` across the
    /// ground, and pick one when there is none: the nearest hostile, else the nearest
    /// friend, else the nearest listed (`0x10090c28`–`0x10090d13`).
    pub fn takt(&mut self, unit: Vec3, range: f32, contacts: &[usize], world: &[Contact]) -> Changes {
        let mut out = Changes::default();
        self.listed =
            contacts.iter().copied().filter(|&i| world.get(i).is_some_and(|c| !c.unlisted)).collect();
        let hostile = self.listed.iter().any(|&i| world[i].hostile);
        out.enemy_detected = hostile && !self.hostile_listed;
        self.hostile_listed = hostile;

        let before = self.current;
        if let Some(t) = self.current
            && world.get(t).is_none_or(|c| !c.alive || across(c.position, unit) > range)
        {
            self.current = None;
        }
        if self.listed.is_empty() {
            self.current = None;
        } else if self.current.is_none() {
            self.current = self
                .nearest(unit, world, |c| c.hostile)
                .or_else(|| self.nearest(unit, world, |c| c.friend))
                .or_else(|| self.nearest(unit, world, |_| true));
        }
        out.target = self.current != before;
        out
    }

    fn nearest(&self, unit: Vec3, world: &[Contact], pick: impl Fn(&Contact) -> bool) -> Option<usize> {
        self.listed
            .iter()
            .copied()
            .filter(|&i| pick(&world[i]))
            .min_by(|&a, &b| across(world[a].position, unit).total_cmp(&across(world[b].position, unit)))
    }

    /// `CMD_JAMES_SELECT_TARGET` (`0x10090dc0`): the listed entry after the target,
    /// wrapping; the first when the target is not listed.
    pub fn select_next(&mut self) -> bool {
        let Some(&first) = self.listed.first() else { return false };
        let next = match self.current.and_then(|t| self.listed.iter().position(|&i| i == t)) {
            Some(at) => self.listed[(at + 1) % self.listed.len()],
            None => first,
        };
        self.set(Some(next))
    }

    /// `CMD_JAMES_SELECT_ENEMY` (`0x10090e30`) with `pick` hostile, or
    /// `CMD_JAMES_SELECT_FRIEND` (`0x10091070`) with it the unit's own clan: with such a
    /// target, the next such in list order, wrapping; otherwise the nearest such across
    /// the ground. Nothing found leaves the target.
    pub fn select_nearest(&mut self, unit: Vec3, world: &[Contact], pick: impl Fn(&Contact) -> bool) -> bool {
        let of_kind: Vec<usize> = self.listed.iter().copied().filter(|&i| pick(&world[i])).collect();
        let next = match self.current.and_then(|t| of_kind.iter().position(|&i| i == t)) {
            Some(at) => of_kind.get((at + 1) % of_kind.len()).copied(),
            None => self.nearest(unit, world, &pick),
        };
        match next {
            Some(n) => self.set(Some(n)),
            None => false,
        }
    }

    /// `CMD_JAMES_AIM_TARGET` (`0x100911f0`): a pick along the middle of the view, from
    /// `eye` along `look`, from `start` out to `range`. The candidates are the listed
    /// objects but the target that `visible` places on screen (in NDC). The first choice
    /// is the one nearest the ray's start that the ray passes through, its sphere taken at
    /// 0.4 or 0.6, with its centre ahead within the ray and farther from `unit` than that
    /// radius plus `margin`; otherwise the one whose centre is nearest the screen's middle.
    /// The result, or none, is the target.
    #[allow(clippy::too_many_arguments)]
    pub fn aim(
        &mut self,
        unit: Vec3,
        eye: Vec3,
        look: Vec3,
        start: f32,
        margin: f32,
        range: f32,
        world: &[Contact],
        visible: impl Fn(Vec3, f32) -> Option<[f32; 2]>,
    ) -> bool {
        if range <= start {
            return false;
        }
        let look = look.normalize_or(Vec3::Y);
        let from = eye + look * start;
        let length = range - start;
        let candidates: Vec<(usize, [f32; 2])> = self
            .listed
            .iter()
            .copied()
            .filter(|&i| Some(i) != self.current)
            .filter_map(|i| visible(world[i].centre, world[i].radius).map(|ndc| (i, ndc)))
            .collect();
        let through = candidates
            .iter()
            .map(|&(i, _)| i)
            .filter(|&i| {
                let c = &world[i];
                let r = c.radius * if c.building { AIM_BUILDING_SPHERE } else { AIM_SPHERE };
                let along = (c.centre - from).dot(look);
                let off = (c.centre - (from + look * along)).length();
                (0.0..=length).contains(&along) && off <= r && c.centre.distance(unit) > r + margin
            })
            .min_by(|&a, &b| world[a].centre.distance(from).total_cmp(&world[b].centre.distance(from)));
        let nearest_middle = || {
            candidates
                .iter()
                .min_by(|a, b| (a.1[0].hypot(a.1[1])).total_cmp(&b.1[0].hypot(b.1[1])))
                .map(|&(i, _)| i)
        };
        let pick = through.or_else(nearest_middle);
        self.set(pick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(x: f32, y: f32, hostile: bool, friend: bool) -> Contact {
        let position = Vec3::new(x, y, 0.0);
        Contact {
            position,
            centre: position + Vec3::Z * 3.0,
            radius: 4.0,
            alive: true,
            building: false,
            hostile,
            friend,
            unlisted: false,
            signature: [1.0e6; 3],
            filed: Filed::default(),
        }
    }

    const CELLS: Cells = Cells { lo: [0.0; 2], size: [100.0; 2], count: [16; 2] };

    /// The fitted radar parts' sensitivities (docs/25, "A radar is five values").
    const PART: [f32; 3] = [0.05, 0.7, 25.0];

    #[test]
    fn a_signature_shows_to_its_own_share_of_the_range_and_one_too_faint_nowhere() {
        // A T-2 with its shield on, at rest: 2,522.5 kg × 0.1 is 12.6 against the part's 0.05,
        // seen to 0.9595 of the range and no further (docs/25, "Who the rule hides").
        let mut radar = Radar::new(250.0, 750.0, PART);
        let mut helicopter = unit(0.0, 239.0, false, false);
        helicopter.signature = [252.25, 0.0, 0.0];
        assert!(radar.sees(Vec3::ZERO, &helicopter));
        helicopter.position.y = 241.0;
        assert!(!radar.sees(Vec3::ZERO, &helicopter), "the rim is hidden, though it is in range");
        // Any of the three will do: 25 × 1 sees it nearly as far as the range.
        helicopter.signature = [0.0, 0.0, 1.0];
        assert!(radar.sees(Vec3::ZERO, &helicopter));
        // At 1 or less a signature is seen nowhere, and camouflage can take all three there.
        helicopter.signature = [19.0, 1.0, 0.03];
        helicopter.position.y = 1.0;
        assert!(!radar.sees(Vec3::ZERO, &helicopter));
        // A worn or starved radar is scaled by its node's life and its power level.
        helicopter.signature = [252.25, 0.0, 0.0];
        helicopter.position.y = 230.0;
        assert!(radar.sees(Vec3::ZERO, &helicopter));
        radar.level = 0.4;
        assert!(!radar.sees(Vec3::ZERO, &helicopter), "0.4 × 12.6 is seen to 0.895 of the range");
        radar.level = 0.0;
        helicopter.position.y = 1.0;
        assert!(!radar.sees(Vec3::ZERO, &helicopter), "with no power it finds nothing");
    }

    #[test]
    fn the_radar_sees_live_objects_within_range_and_holds_its_answer_for_its_period() {
        let mut world = vec![unit(0.0, 100.0, false, false), unit(0.0, 400.0, true, false)];
        let mut radar = Radar::new(300.0, 750.0, PART);
        assert_eq!(radar.scan(0.0, Vec3::ZERO, &world, &CELLS), &[0]);
        world[1].position.y = 200.0;
        assert_eq!(radar.scan(700.0, Vec3::ZERO, &world, &CELLS), &[0], "still the last answer");
        assert_eq!(radar.scan(750.0, Vec3::ZERO, &world, &CELLS), &[0, 1]);
        world[0].alive = false;
        assert_eq!(radar.scan(1500.0, Vec3::ZERO, &world, &CELLS), &[1]);
        radar.broken = true;
        assert!(
            radar.scan(3000.0, Vec3::ZERO, &world, &CELLS).is_empty(),
            "a radar whose node is destroyed sees nothing"
        );
    }

    #[test]
    fn a_scan_finds_the_cells_in_columns_and_each_cells_objects_by_their_turn() {
        let filed = |cell: [usize; 2], turn: u64, aboard: Option<u64>| Contact {
            filed: Filed { cell, turn, aboard },
            ..unit(850.0, 850.0, false, false)
        };
        let world = [
            filed([8, 8], 9, None),
            filed([8, 8], 4, None),
            filed([8, 7], 11, None),
            filed([7, 9], 12, None),
            // A building, found first of its cell, and the two on it, the later one first.
            filed([8, 8], 1, None),
            filed([8, 8], 1, Some(20)),
            filed([8, 8], 1, Some(15)),
        ];
        let from = |range: f32| {
            let mut radar = Radar::new(range, 750.0, PART);
            radar.scan(0.0, Vec3::new(850.0, 850.0, 0.0), &world, &CELLS).to_vec()
        };
        assert_eq!(from(300.0), [3, 2, 4, 6, 5, 1, 0]);
        // The sphere's box starts at column 8, row 8: what reaches in from before it is met there.
        assert_eq!(from(40.0), [4, 6, 5, 1, 0, 2, 3]);
    }

    #[test]
    fn the_takt_picks_the_nearest_hostile_then_friend_then_anything_and_drops_what_is_gone() {
        let mut world = vec![
            unit(0.0, 50.0, false, false),
            unit(0.0, 120.0, true, false),
            unit(0.0, 90.0, true, false),
            unit(0.0, 30.0, false, true),
        ];
        let mut list = TargetList::default();
        let changes = list.takt(Vec3::ZERO, 300.0, &[0, 1, 2, 3], &world);
        assert_eq!(list.current, Some(2), "the nearest hostile");
        assert!(changes.target && changes.enemy_detected);
        assert!(!list.takt(Vec3::ZERO, 300.0, &[0, 1, 2, 3], &world).enemy_detected, "only on the first");

        world[2].alive = false;
        list.takt(Vec3::ZERO, 300.0, &[0, 1, 3], &world);
        assert_eq!(list.current, Some(1));
        world[1].alive = false;
        list.takt(Vec3::ZERO, 300.0, &[0, 3], &world);
        assert_eq!(list.current, Some(3), "then the nearest friend");
        // Out of range across the ground: dropped. While the radar still lists it, it is
        // the nearest friend again; once the radar drops it, the nearest listed is taken.
        world[3].position = Vec3::new(0.0, 350.0, 0.0);
        assert!(!list.takt(Vec3::ZERO, 300.0, &[0, 3], &world).target);
        assert_eq!(list.current, Some(3));
        list.takt(Vec3::ZERO, 300.0, &[0], &world);
        assert_eq!(list.current, Some(0));
        list.takt(Vec3::ZERO, 300.0, &[], &world);
        assert_eq!(list.current, None, "an empty list leaves no target");
    }

    #[test]
    fn tab_steps_through_the_list_and_e_through_the_hostiles() {
        let world = vec![
            unit(0.0, 50.0, false, false),
            unit(0.0, 120.0, true, false),
            unit(0.0, 90.0, true, false),
            Contact { unlisted: true, ..unit(0.0, 10.0, false, true) },
        ];
        let mut list = TargetList::default();
        list.takt(Vec3::ZERO, 300.0, &[0, 1, 2, 3], &world);
        assert_eq!(list.listed, vec![0, 1, 2], "a hero of the player's clan is never listed");
        list.set(Some(0));
        assert!(list.select_next() && list.current == Some(1));
        list.select_next();
        list.select_next();
        assert_eq!(list.current, Some(0), "wrapping");
        list.select_nearest(Vec3::ZERO, &world, |c| c.hostile);
        assert_eq!(list.current, Some(2), "not hostile: the nearest hostile");
        list.select_nearest(Vec3::ZERO, &world, |c| c.hostile);
        assert_eq!(list.current, Some(1), "hostile: the next in list order");
        assert!(!list.select_nearest(Vec3::ZERO, &world, |c| c.friend), "no friend listed");
        assert_eq!(list.current, Some(1));
    }

    #[test]
    fn the_right_button_takes_what_the_view_passes_through_then_what_is_nearest_the_middle() {
        let world = vec![
            unit(0.0, 100.0, false, false),
            unit(2.0, 60.0, false, false),
            unit(30.0, 80.0, true, false),
        ];
        let mut list = TargetList::default();
        list.takt(Vec3::ZERO, 300.0, &[0, 1, 2], &world);
        list.set(None);
        let eye = Vec3::new(0.0, 0.0, 3.0);
        // A simple screen: x and z over y.
        let visible = |c: Vec3, _r: f32| (c.y > 0.0).then(|| [(c.x - eye.x) / c.y, (c.z - eye.z) / c.y]);
        assert!(list.aim(Vec3::ZERO, eye, Vec3::Y, 0.0, 0.0, 300.0, &world, visible));
        assert_eq!(list.current, Some(1), "2 m off the line, inside 0.6 of its 4 m sphere, and nearest");
        list.aim(Vec3::ZERO, eye, Vec3::Y, 0.0, 0.0, 300.0, &world, visible);
        assert_eq!(list.current, Some(0), "pressed again: the next along the line");
        // Looking away from everything: the one nearest the middle of the screen.
        let right = Vec3::new(1.0, 1.0, 0.0);
        list.aim(Vec3::ZERO, eye, right, 0.0, 0.0, 300.0, &world, visible);
        assert_eq!(list.current, Some(1), "nearest the middle of those on screen, the target excepted");
        let nothing = |_: Vec3, _: f32| None;
        list.aim(Vec3::ZERO, eye, Vec3::Y, 0.0, 0.0, 300.0, &world, nothing);
        assert_eq!(list.current, None, "nothing on screen clears it");
    }

    #[test]
    fn the_right_buttons_ray_starts_out_along_the_view_and_its_first_choice_keeps_clear_of_the_unit() {
        // docs/25, "The player's target": the ray starts the record's `+0x98` out
        // (`iron3d.dll:0x1009135e`), and a first choice's centre is farther from the unit than
        // its shrunken radius plus the record's `+0x94` (`0x100917a2`).
        let world = vec![unit(2.0, 6.0, false, false), unit(0.5, 100.0, false, false)];
        let eye = Vec3::new(0.0, 0.0, 3.0);
        let visible = |c: Vec3, _r: f32| (c.y > 0.0).then(|| [(c.x - eye.x) / c.y, (c.z - eye.z) / c.y]);
        let fresh = || {
            let mut list = TargetList::default();
            list.takt(Vec3::ZERO, 300.0, &[0, 1], &world);
            list.set(None);
            list
        };
        let mut list = fresh();
        list.aim(Vec3::ZERO, eye, Vec3::Y, 0.0, 0.0, 300.0, &world, visible);
        assert_eq!(list.current, Some(0), "from the eye itself, the near one the ray passes through");
        // Started 8 m out, the near one's centre lies behind the start.
        let mut list = fresh();
        list.aim(Vec3::ZERO, eye, Vec3::Y, 8.0, 0.0, 300.0, &world, visible);
        assert_eq!(list.current, Some(1));
        // Its centre is 7 from the unit and its sphere 2.4 at 0.6: a margin of 4.6 or more
        // passes it over.
        let mut list = fresh();
        list.aim(Vec3::ZERO, eye, Vec3::Y, 0.0, 4.5, 300.0, &world, visible);
        assert_eq!(list.current, Some(0));
        let mut list = fresh();
        list.aim(Vec3::ZERO, eye, Vec3::Y, 0.0, 4.7, 300.0, &world, visible);
        assert_eq!(list.current, Some(1));
        // A range that does not reach past the start: nothing happens, and the target stays.
        assert!(!list.aim(Vec3::ZERO, eye, Vec3::Y, 8.0, 0.0, 8.0, &world, visible));
        assert_eq!(list.current, Some(1));
    }
}
