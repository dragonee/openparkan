//! The wipe the menus open and close with (`iron3d.dll:0x1005bdf0`–`0x1005c2fe`, docs/43,
//! "The wipe"): black over the whole screen on a grid of eight by eight cells, sixteen steps of
//! alpha, swept from a side or a corner.
//!
//! The game paints the cells into a 32 × 32 texture and stretches it over the screen, so each
//! cell is flat but for a soft edge one texel wide.

/// The grid's side, and a cell's side in the texture's texels.
pub const CELLS: usize = 8;
const TEXELS: f32 = 4.0;
/// The steps from clear to black, the steps a row or a column starts after the one before it,
/// and how long a step lasts: the game takes one on the first frame more than 25 ms after the
/// last (`0x100e5e4c`), every other frame of a 60 Hz screen, as the recording has it.
const BLACK: i32 = 15;
const LAG: i32 = 2;
pub const STEP_MS: f64 = 1000.0 / 30.0;

/// Where a wipe starts: a side, or the corner between two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct From {
    /// From the top (`false`) or the bottom; `None` where every row goes at once.
    pub bottom: Option<bool>,
    /// From the left (`false`) or the right; `None` where every column goes at once.
    pub right: Option<bool>,
}

/// The eight the game picks between, in its order (`0x101044e8`).
pub const STARTS: [From; 8] = [
    From { bottom: Some(true), right: None },
    From { bottom: Some(false), right: None },
    From { bottom: None, right: Some(false) },
    From { bottom: None, right: Some(true) },
    From { bottom: Some(false), right: Some(false) },
    From { bottom: Some(false), right: Some(true) },
    From { bottom: Some(true), right: Some(false) },
    From { bottom: Some(true), right: Some(true) },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wipe {
    pub from: From,
    /// The screen goes to black, rather than coming out of it.
    pub closing: bool,
}

/// A rectangle of the screen, 0 to 1 across and down, and the black's alpha at its top left,
/// top right, bottom right and bottom left.
pub type Patch = ([f32; 4], [f32; 4]);

impl Wipe {
    /// The wipe a menu opens with, the `n`th of the eight.
    pub fn opening(n: usize) -> Wipe {
        Wipe { from: STARTS[n % STARTS.len()], closing: false }
    }

    /// The one it closes with: from the other side or corner, but a wipe from the top or the
    /// bottom alone goes the same way again (`0x1005c270`).
    pub fn closing(self) -> Wipe {
        let From { bottom, right } = self.from;
        let from = match right {
            Some(right) => From { bottom: bottom.map(|b| !b), right: Some(!right) },
            None => self.from,
        };
        Wipe { from, closing: true }
    }

    /// How many steps it takes (`0x1005c0e5`: until the value a lag past the last cell is the
    /// last).
    pub fn steps(&self) -> i32 {
        let side = CELLS as i32 * LAG;
        BLACK + self.from.bottom.map_or(0, |_| side - LAG) + self.from.right.map_or(0, |_| side)
    }

    /// Whether it is over `ms` after it started.
    pub fn over(&self, ms: f64) -> bool {
        ms >= f64::from(self.steps()) * STEP_MS
    }

    /// The black's alpha in the cell at `row` and `column`, `ms` after it started.
    pub fn alpha(&self, row: usize, column: usize, ms: f64) -> f32 {
        let turn = |n: usize, far: Option<bool>| match far {
            Some(far) => LAG * if far { CELLS - 1 - n } else { n } as i32,
            None => 0,
        };
        let step = (ms / STEP_MS).floor().clamp(0.0, f64::from(self.steps())) as i32;
        let done = (step - turn(row, self.from.bottom) - turn(column, self.from.right)).clamp(0, BLACK);
        let black = if self.closing { done } else { BLACK - done };
        black as f32 / BLACK as f32
    }

    /// The black over the screen, the clear parts left out.
    pub fn patches(&self, ms: f64) -> Vec<Patch> {
        // The texels' centres a cell is flat between, and the soft edges from one to the next.
        let side = CELLS as f32 * TEXELS;
        let mut cuts = vec![(0.0, 0)];
        for cell in 0..CELLS {
            let left = cell as f32 * TEXELS;
            if cell > 0 {
                cuts.push((left + 0.5, cell));
            }
            if cell + 1 < CELLS {
                cuts.push((left + TEXELS - 0.5, cell));
            }
        }
        cuts.push((side, CELLS - 1));
        let mut out = Vec::new();
        for y in cuts.windows(2) {
            for x in cuts.windows(2) {
                let at = |c: (f32, usize), r: (f32, usize)| self.alpha(r.1, c.1, ms);
                let alphas = [at(x[0], y[0]), at(x[1], y[0]), at(x[1], y[1]), at(x[0], y[1])];
                if alphas.iter().any(|&a| a > 0.0) {
                    out.push(([x[0].0, y[0].0, x[1].0, y[1].0].map(|t| t / side), alphas));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wipe_closes_from_its_corner_and_the_far_corner_goes_last() {
        // The one the recording of *The Prologue* starts with: from the bottom left.
        let wipe = Wipe { from: STARTS[6], closing: true };
        let (near, far) = ((CELLS - 1, 0), (0, CELLS - 1));
        assert_eq!(wipe.alpha(near.0, near.1, 0.0), 0.0);
        let half = f64::from(wipe.steps()) * STEP_MS / 2.0;
        assert_eq!(wipe.alpha(near.0, near.1, half), 1.0);
        assert_eq!(wipe.alpha(far.0, far.1, half), 0.0);
        let end = f64::from(wipe.steps()) * STEP_MS;
        assert!(wipe.over(end) && !wipe.over(end - 1.0));
        // 45 steps of two frames each.
        assert!((end - 1500.0).abs() < 1e-6);
        for row in 0..CELLS {
            for column in 0..CELLS {
                assert_eq!(wipe.alpha(row, column, end), 1.0);
            }
        }
    }

    #[test]
    fn a_wipe_opens_from_black_to_nothing_and_closes_from_the_other_side() {
        for n in 0..STARTS.len() {
            let open = Wipe::opening(n);
            assert_eq!(open.patches(0.0).iter().filter(|p| p.1 == [1.0; 4]).count(), 225, "{n}: all black");
            assert!(open.patches(f64::from(open.steps()) * STEP_MS).is_empty(), "{n}: all clear");
            let close = open.closing();
            assert!(close.closing);
            match open.from.right {
                Some(right) => assert_eq!(close.from.right, Some(!right)),
                None => assert_eq!(close.from, open.from),
            }
        }
    }

    #[test]
    fn the_patches_tile_the_screen() {
        let wipe = Wipe { from: STARTS[0], closing: false };
        let area: f32 = wipe.patches(0.0).iter().map(|([x0, y0, x1, y1], _)| (x1 - x0) * (y1 - y0)).sum();
        assert!((area - 1.0).abs() < 1e-5, "{area}");
    }
}
