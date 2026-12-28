//! The clock the game's machines go by: the computer's uptime, kept in a single
//! (`docs/24-motion.md`, "The state clock is a single").
//!
//! The queue hands every machine `timeGetTime`'s whole milliseconds, which count from the
//! computer's start, and the control system puts them into a **single** (`Control.dll:0x1000787a`).
//! What it keeps from there on is a sum in singles: a state's step, a gun's interval and a barrel's
//! stroke each add their length to the time they began and round to the nearest single
//! (`0x100058b4`, `0x1002a085`, `0x10022180`). Past 2^24 ms, 4.66 hours, a single holds every other
//! millisecond, then every fourth, and so on, so a step comes out longer or shorter than it is, by
//! the same each time, while what it does, it does whole.

use serde::{Deserialize, Serialize};

/// How long the computer had been on as a thing's own time stood at 0, in whole milliseconds.
///
/// STAND-IN: docs/24-motion.md#the-state-clock-is-a-single--read-measured-and-heard -- 0, a
/// computer just switched on, whose clock rounds nothing; `--uptime` asks for another's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Uptime(f64);

impl Uptime {
    pub fn new(ms: f64) -> Self {
        Self(ms.round().max(0.0))
    }

    /// Whether the clock is one just switched on, which rounds nothing.
    pub fn is_fresh(self) -> bool {
        self.0 == 0.0
    }

    /// What the clock says at `now`, on the thing's own time: `timeGetTime`'s last whole millisecond,
    /// put into a single. A fresh one says `now`.
    pub fn tells(self, now: f64) -> f64 {
        if self.is_fresh() { now } else { f64::from((self.0 + now).floor() as f32) - self.0 }
    }

    /// When a step of `ms` begun at `from` is up, on the thing's own time.
    ///
    /// DEPARTURE: docs/24-motion.md#the-state-clock-is-a-single--read-measured-and-heard -- where
    /// the clock is too coarse to hold the step the game's sum is the time it began at, and its loop
    /// over the steps due never ends. Here such a step takes the least the clock can move by.
    pub fn after(self, from: f64, ms: f64) -> f64 {
        if self.is_fresh() || ms <= 0.0 {
            return from + ms;
        }
        let start = (self.0 + from) as f32;
        let end = (f64::from(start) + ms) as f32;
        f64::from(if end > start { end } else { start.next_up() }) - self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: f64 = 3_600_000.0;

    /// What the game's own instructions make of a step, run in an emulator on made-up clocks with
    /// the processor in single precision (`Control.dll:0x10005893`-`0x100058c0`): the mean of 400
    /// steps running, by the hours the computer had been on. The control is the first row, where a
    /// single holds them as they are.
    #[test]
    fn a_step_is_rounded_as_the_games_sum_rounds_it() {
        for (hours, lengths) in [
            (3.0, [10.0, 34.0, 36.0, 50.0, 125.0]),
            (7.0, [10.0, 34.0, 36.0, 50.0, 124.0]),
            (12.0, [8.0, 32.0, 36.0, 48.0, 124.0]),
            (24.0, [8.0, 32.0, 32.0, 48.0, 128.0]),
            (50.0, [16.0, 32.0, 32.0, 48.0, 128.0]),
        ] {
            let on = Uptime::new(hours * HOUR + 1_234_567.0);
            for (step, held) in [10.0, 33.77, 35.714, 50.0, 125.0].into_iter().zip(lengths) {
                // The first goes by where on its grid the clock began, a tie falling to the even.
                let begun = on.after(on.after(0.0, 1.0), step);
                let end = (0..400).fold(begun, |t, _| on.after(t, step));
                assert_eq!((end - begun) / 400.0, held, "{step} ms after {hours} h");
            }
        }
    }

    /// A tick of 16.683 ms, a frame of the recordings' 60 a second, is 16 or 24 ms on a clock of 8
    /// (docs/11, "The clock is the machine's uptime, in a single"), and 0 or 32 on one of 32.
    #[test]
    fn a_tick_is_a_whole_number_of_the_clocks_steps() {
        for (hours, steps) in [(24.0, [16.0, 24.0]), (12.0, [16.0, 20.0]), (100.0, [0.0, 32.0])] {
            let on = Uptime::new(hours * HOUR);
            let ticks: Vec<f64> = (0..200)
                .map(|k| on.tells(f64::from(k + 1) * 16.683) - on.tells(f64::from(k) * 16.683))
                .collect();
            assert!(steps.iter().all(|s| ticks.contains(s)), "{hours} h: {ticks:?}");
            assert!(ticks.iter().all(|t| steps.contains(t)), "{hours} h: {ticks:?}");
        }
        assert_eq!(Uptime::default().tells(16.683), 16.683);
    }

    #[test]
    fn a_fresh_clock_adds_as_it_is_and_a_coarse_one_always_moves() {
        assert_eq!(Uptime::default().after(12_345.678, 33.77), 12_345.678 + 33.77);
        assert_eq!(Uptime::new(24.0 * HOUR).after(12_345.678, 0.0), 12_345.678);
        // 100 hours on, a single steps by 32 ms and 10 more are nothing to it: the game's loop has no
        // end there, and here the step takes one of the clock's.
        let on = Uptime::new(100.0 * HOUR);
        let t = on.after(0.0, 40.0);
        assert_eq!(on.after(t, 10.0) - t, 32.0);
    }
}
