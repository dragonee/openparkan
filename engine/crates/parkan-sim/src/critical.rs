//! A control system's life update (`Control.dll:0x10012a40`): when it runs, when it runs block
//! entries 6 and 7, the wreck's burn that follows, and the life fraction its owner's effects read
//! (docs/13-control.md, "Critical damage: block entries 6 and 7"; docs/26-damage.md, "Hit
//! points").
//!
//! Every control system but a round's runs it from its tick (`0x1000c7f5`): `LoadControlSystem`
//! makes a round's of its own class, whose tick never calls it (`0x10032290` → `0x10007330`,
//! slot 22 `0x1000cbb0`). An agent of kind 10, a tree or a stone, goes there and nowhere else
//! (`0x1000c294`), so a tree's entries run as a machine's do. The tick hands it the seconds since
//! the last (`0x1000c7e6`), and once critical the object **burns**: a tenth of the life it went
//! critical at a second, taken from its last node down (`0x10012c1c`–`0x10012c37`), so node 0 goes
//! last; and at each such update every repair system it carries is switched off
//! (`0x10012c4e`–`0x10012c97`).

use serde::{Deserialize, Serialize};

/// The share of the total life under which an agent of kind 10 is critical, and anything else's
/// (`Control.dll:0x1000fa82`–`0x1000faaf`, the constants written by `0x100063c5`, `0x100063cf`).
pub const SCENERY_MARK: f32 = 0.3;
pub const MARK: f32 = 0.2;

/// What the burn takes a second, as a share of the mark: `0x100424b0`, 0.1, which the static
/// initialiser writes (`0x100063d9`) and the burn alone reads (`0x10012c1c`).
pub const BURN: f32 = 0.1;

/// The wait between two life updates (`0x1000c74a`–`0x1000c7cc`): the 250 ms at `0x10042480`
/// (written at `0x10006364`), moved a quarter of itself about centre by the module's shift
/// register, so 218.75 to 281.25 ms ([`crate::economy::ShiftJitter`]).
pub const LIFE_UPDATE_MS: f64 = crate::economy::POWER_TICK_MS;

/// A register for the life updates' wait that two zero words would hold at −12.5% for ever:
/// the game seeds its own from the processor's clock (`0x1000dc34`).
pub const LIFE_JITTER_SEED: u32 = 0x6d2b_79f5;

/// The ticks the control's `+0xd4` is set to each frame its unit is drawn through its own
/// first-person view: `IControl` slot 8, `SetControlCalculationMode`, with 0
/// (`Control.dll:0x1000472a`, the 0x64).
pub const OWN_VIEW_TICKS: u32 = 100;

/// A control system's life update: its clock, its own state and whether it is a tree's or a
/// stone's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LifeUpdate {
    /// An agent of kind 10: critical under [`SCENERY_MARK`] of its total.
    pub scenery: bool,
    /// The mark and condition byte 14, once its first update has run.
    pub critical: Option<Critical>,
    /// When the last ran (`+0xec`) and when the next is due, ms; `None` until the first.
    clock: Option<(f64, f64)>,
    /// The control's `+0xd4`: the ticks it still runs the update at every tick
    /// ([`LifeUpdate::looked_out_of`]).
    #[serde(default)]
    own_view: u32,
}

impl LifeUpdate {
    pub fn new(scenery: bool) -> Self {
        Self { scenery, ..Self::default() }
    }

    /// The unit was drawn through its own first-person view: the agent's render calls `IControl`
    /// slot 8 with 0 each frame it draws the unit at level 4, which only the unit's own view
    /// gives (`AniMesh.dll:0x1001504a`–`0x1001505a`), and a building's render does the same for
    /// a camera of its own (`Terrain.dll:0x10058e3f`). That sets `+0xd4` to
    /// [`OWN_VIEW_TICKS`] (`Control.dll:0x1000472a`), and the tick takes one off it
    /// (`0x1000c843`). Nothing else writes the field (docs/28, "When the picture moves between
    /// steps").
    pub fn looked_out_of(&mut self) {
        self.own_view = OWN_VIEW_TICKS;
    }

    /// Whether the update, and the power tick with it, runs at every tick: while `+0xd4` is
    /// above 0 (`0x1000c7ce`).
    pub fn every_tick(&self) -> bool {
        self.own_view > 0
    }

    /// When the last update ran, ms.
    pub fn last_ms(&self) -> Option<f64> {
        self.clock.map(|(last, _)| last)
    }

    /// The seconds since the last update if one is due at `now_ms` (`0x1000c7c1`–`0x1000c7e6`):
    /// once [`LIFE_UPDATE_MS`] and `jitter` have passed since the last, or at every tick while
    /// [`LifeUpdate::every_tick`] (`0x1000c7ce`). Each call is one tick of the control's, which
    /// counts `+0xd4` down (`0x1000c838`–`0x1000c843`). The first call starts the clock.
    pub fn due(&mut self, now_ms: f64, jitter: f64) -> Option<f32> {
        let every = self.every_tick();
        self.own_view = self.own_view.saturating_sub(1);
        let Some((last, next)) = self.clock else {
            self.clock = Some((now_ms, now_ms + LIFE_UPDATE_MS + jitter));
            return None;
        };
        if now_ms < next && !every {
            return None;
        }
        self.clock = Some((now_ms, now_ms + LIFE_UPDATE_MS + jitter));
        Some(((now_ms - last) * 0.001).max(0.0) as f32)
    }

    /// Whether condition byte 14 is set: the object is critical, and burns at its every update.
    pub fn burning(&self) -> bool {
        self.critical.is_some_and(|c| c.on)
    }

    /// The update's critical test and its burn over a control system of `full` life with `total`
    /// left, `seconds` after the last (`0x10012a83`–`0x10012c37`): `None` where no life has
    /// changed since the last (`+0x598`, `0x10012a83`), which is also every update after the
    /// burn has taken the last of it.
    pub fn run(&mut self, total: f32, full: f32, gear: Option<(f32, usize)>, seconds: f32) -> Option<Ran> {
        let scenery = self.scenery;
        let state = self.critical.get_or_insert_with(|| Critical::new(full, scenery));
        if total == state.seen {
            return None;
        }
        let turn = state.update(total, gear);
        let burn = state.on.then(|| burn(state.mark, seconds));
        Some(Ran { turn, burn })
    }
}

/// What one update that ran did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ran {
    /// Entry 6 or entry 7, where the object turned.
    pub turn: Option<Turn>,
    /// While critical: the loss the burn takes from the last node down, and every repair system
    /// the object carries is switched off, property `0x600` sent 0, `CIS_SWITCHOFF`, through the
    /// class's own setter (`0x10012c4e`–`0x10012c97`, the repair system's slot 3 `0x10022c90`).
    pub burn: Option<f32>,
}

/// What the burn takes at one update: [`BURN`] × the mark × the seconds (`0x10012c1c`–`0x10012c32`).
pub fn burn(mark: f32, seconds: f32) -> f32 {
    BURN * mark * seconds
}

/// What a life update did to the state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// It became critical: block entry 6 runs, then condition byte 14 is set (`0x10012bfb`).
    Critical,
    /// It is critical no more: block entry 7 runs, then the byte is cleared (`0x10012b12`).
    Recovered,
}

/// The life update's own state: the mark at `+0x594` and condition byte 14 (`+0x386`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Critical {
    /// Under it the machine is critical. The load makes it a share of the total (`0x1000fa82`)
    /// and becoming critical moves it to the life left then (`0x10012c09`–`0x10012c16`).
    pub mark: f32,
    /// Condition byte 14.
    pub on: bool,
    /// The life left the last update saw: the update runs only after the life changed, under
    /// the control system's byte `+0x598` (`0x10012a83`).
    seen: f32,
}

impl Critical {
    /// A control system just loaded with `full` life in all, an agent of kind 10 or not.
    pub fn new(full: f32, scenery: bool) -> Self {
        Self { mark: full * if scenery { SCENERY_MARK } else { MARK }, on: false, seen: full }
    }

    /// One life update with `total` life left (`Control.dll:0x10012a40`). `gear` is the running
    /// gear's life fractions summed and how many nodes carry it (`.ndp` flags `0x70`); with two or
    /// more, the machine is critical when the sum is half their number less one or under
    /// (`0x10012ab2`–`0x10012b04`), and otherwise when its life left is under the mark
    /// (`0x10012bdc`–`0x10012bed`).
    pub fn update(&mut self, total: f32, gear: Option<(f32, usize)>) -> Option<Turn> {
        if total == self.seen {
            return None;
        }
        self.seen = total;
        let critical = match gear {
            Some((sum, n)) if n > 1 => sum <= n as f32 * 0.5 - 1.0,
            _ => total < self.mark,
        };
        match (critical, self.on) {
            (true, false) => {
                self.on = true;
                self.mark = total;
                Some(Turn::Critical)
            }
            (false, true) => {
                self.on = false;
                Some(Turn::Recovered)
            }
            _ => None,
        }
    }
}

/// Property `0x31`, the life fraction a time-mode-14 effect reads (`Effect.dll:0x10005f2d`): the
/// control system's life left over its life at load, `+0x590 ÷ +0x58c` (`Control.dll:0x1000df55`).
/// 1 where it has none.
pub fn life_fraction(total: f32, full: f32) -> f32 {
    if full > 0.0 { total / full } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tree of 100 is critical under 30, a machine under 20; the mark then moves to the life
    /// left, so the next loss keeps it critical and a gain back over it ends it.
    #[test]
    fn a_tree_is_critical_under_three_tenths_and_a_machine_under_two() {
        let mut tree = Critical::new(100.0, true);
        assert_eq!(tree.update(31.0, None), None, "over 30");
        assert_eq!(tree.update(29.0, None), Some(Turn::Critical));
        assert_eq!(tree.mark, 29.0, "the mark moves to the life left as it goes critical");
        assert_eq!(tree.update(20.0, None), None, "still critical, entry 6 not run again");
        assert_eq!(tree.update(25.0, None), None, "under the mark");
        assert_eq!(tree.update(29.5, None), Some(Turn::Recovered), "over the moved mark");

        let mut machine = Critical::new(100.0, false);
        assert_eq!(machine.update(25.0, None), None, "a machine at 25 is not");
        assert_eq!(machine.update(19.0, None), Some(Turn::Critical));
    }

    /// The update runs only on a change of life: at the life it went critical with, with
    /// nothing lost since, it does not end.
    #[test]
    fn nothing_turns_while_the_life_stands() {
        let mut tree = Critical::new(100.0, true);
        assert_eq!(tree.update(10.0, None), Some(Turn::Critical));
        assert_eq!(tree.update(10.0, None), None, "the life has not changed");
        assert!(tree.on);
    }

    /// With two or more nodes of running gear the gear decides: their life fractions summed to
    /// half their number less one, and the total is not asked. One node of gear does not count.
    #[test]
    fn running_gear_decides_where_there_are_two_nodes_of_it() {
        let mut walker = Critical::new(100.0, false);
        assert_eq!(walker.update(10.0, Some((0.5, 2))), None, "a leg left: not critical at 10");
        assert_eq!(walker.update(90.0, Some((0.0, 2))), Some(Turn::Critical), "both legs gone at 90");
        let mut one = Critical::new(100.0, false);
        assert_eq!(one.update(10.0, Some((1.0, 1))), Some(Turn::Critical), "one node: the total");
    }

    /// A unit drawn through its own first-person view runs its update at every tick, each with
    /// the seconds since the one before, and for 100 ticks after the view leaves it; then it
    /// waits its 218.75 to 281.25 ms again (`Control.dll:0x1000c7ce`, `0x1000c843`).
    #[test]
    fn the_unit_looked_out_of_updates_at_every_tick_and_100_ticks_after() {
        let tick = 1000.0 / 60.0;
        let mut u = LifeUpdate::new(false);
        assert_eq!(u.due(0.0, 0.0), None, "the first call starts the clock");
        let ran = |u: &mut LifeUpdate, from: usize, n: usize, look: bool| -> Vec<usize> {
            (from..from + n)
                .filter(|&k| {
                    let due = u.due(k as f64 * tick, 0.0);
                    if look {
                        u.looked_out_of();
                    }
                    due.is_some()
                })
                .collect()
        };
        assert_eq!(ran(&mut u, 1, 30, false), vec![15, 30], "every 250 ms unwatched");
        u.looked_out_of();
        assert_eq!(ran(&mut u, 31, 30, true), (31..61).collect::<Vec<_>>(), "every tick watched");
        assert!((u.due(61.0 * tick, 0.0).unwrap() - tick as f32 / 1000.0).abs() < 1e-6, "a tick's seconds");
        assert_eq!(ran(&mut u, 62, 99, false).len(), 99, "the countdown runs on for 100 ticks in all");
        assert!(!u.every_tick());
        assert_eq!(ran(&mut u, 161, 30, false), vec![175, 190], "then 250 ms from the last");
    }

    #[test]
    fn the_life_fraction_is_the_life_left_over_the_life_at_load() {
        assert_eq!(life_fraction(25.0, 100.0), 0.25);
        assert_eq!(life_fraction(0.0, 0.0), 1.0);
    }
}
