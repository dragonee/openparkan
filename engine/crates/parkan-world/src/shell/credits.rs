//! What *Credits* scrolls: `DATA/credits.txt`, cut into rows by its tags, and how far they have
//! climbed. See `docs/43-shell.md`, "What *Credits* scrolls".

use super::draw::Fit;
use crate::hud::LAYOUT;
use crate::text::{Align, GameFont};

/// The text, relative to the install (`iron3d.dll:0x10010727`).
pub const TEXT: &str = "DATA/credits.txt";
/// `credits_scroll_interval` of `ui/shell_ctrls.cfg`, in ms.
const SCROLL_MS: f64 = 20.0;
/// The text's sides, top and foot on the page (`0x10010c54`–`0x10010ca2`).
pub const SIDES: [f32; 2] = [42.0, 589.0];
pub const TOP: f32 = 20.0;
pub const FOOT: f32 = 460.0;
/// How wide a row can be, a share of the page's width (`0x10093464`).
const WRAP_SHARE: f32 = 0.98;
/// What a row is with no tag about it: white, at the left, a font's height from the next
/// (`0x10093509`–`0x1009351f`).
const PLAIN: u32 = 0xffff_ffff;
const INTERLEAVE: i32 = 100;

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub text: String,
    pub colour: u32,
    pub align: Align,
    /// From its top to the next one's, a percentage of the font's height.
    pub interleave: i32,
}

/// A piece of the text (`0x10092af0`).
#[derive(Debug, PartialEq)]
enum Token<'a> {
    /// The end of a line of the file, which counts for nothing.
    Newline,
    Tag(&'a str),
    Spaces(&'a str),
    Word(&'a str),
}

/// The piece `text` starts with, and how long it is with its brackets.
fn token(text: &str) -> (Token<'_>, usize) {
    if text.starts_with(['\n', '\r']) {
        return (Token::Newline, 1);
    }
    if let Some(inside) = text.strip_prefix("<<") {
        let end = inside.find(">>").unwrap_or(inside.len());
        return (Token::Tag(&inside[..end]), (end + 4).min(text.len()));
    }
    if text.starts_with(' ') {
        let end = text.find(|c| c != ' ').unwrap_or(text.len());
        return (Token::Spaces(&text[..end]), end);
    }
    let ends = [text.find([' ', '\n', '\r']), text.find("<<")];
    let end = ends.into_iter().flatten().min().unwrap_or(text.len());
    (Token::Word(&text[..end]), end)
}

/// `color`'s three numbers.
fn colour(value: &str) -> Option<u32> {
    let mut parts = value.split(',').map(|p| p.trim().parse::<u8>().ok());
    let mut next = || parts.next().flatten().map(u32::from);
    Some(0xff00_0000 | next()? << 16 | next()? << 8 | next()?)
}

/// `text` cut into rows no wider than `limit` by `advance` (`iron3d.dll:0x100933c0`): at each
/// `<<br>>`, and before a word there is no room for. A row takes the colour, the place and the
/// interleave in force as it starts, and what a tag inside it sets; a closing tag counts from the
/// next row on.
pub fn rows(text: &str, limit: f32, advance: impl Fn(&str) -> f32) -> Vec<Row> {
    let (mut colours, mut aligns, mut interleaves) = (vec![PLAIN], vec![Align::Left], vec![INTERLEAVE]);
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let mut row = Row {
            text: String::new(),
            colour: colours.last().copied().unwrap_or(PLAIN),
            align: aligns.last().copied().unwrap_or_default(),
            interleave: interleaves.last().copied().unwrap_or(INTERLEAVE),
        };
        let mut wide = 0.0;
        while !rest.is_empty() {
            let (piece, length) = token(rest);
            match piece {
                Token::Newline => {}
                Token::Tag(tag) => {
                    let (name, value) = tag.split_once('=').unwrap_or((tag, ""));
                    match name {
                        "br" => {
                            rest = &rest[length..];
                            break;
                        }
                        "color" => {
                            if let Some(c) = colour(value) {
                                row.colour = c;
                                colours.push(c);
                            }
                        }
                        "align" => {
                            row.align = match value {
                                "center" => Align::Centre,
                                "right" => Align::Right,
                                _ => Align::Left,
                            };
                            aligns.push(row.align);
                        }
                        "interleave" => {
                            if let Ok(n) = value.parse() {
                                row.interleave = n;
                                interleaves.push(n);
                            }
                        }
                        "/color" => drop(colours.pop()),
                        "/align" => drop(aligns.pop()),
                        "/interleave" => drop(interleaves.pop()),
                        _ => {}
                    }
                }
                Token::Spaces(_) if row.text.is_empty() => {}
                Token::Spaces(words) | Token::Word(words) => {
                    wide += advance(words);
                    if wide > limit && !row.text.is_empty() {
                        break;
                    }
                    row.text.push_str(words);
                }
            }
            rest = &rest[length..];
        }
        out.push(row);
    }
    out
}

/// The text and how far it has climbed.
#[derive(Clone, Debug, Default)]
pub struct Credits {
    text: String,
    /// Its rows and each one's height, for the screen they were cut for.
    rows: Vec<Row>,
    steps: Vec<i32>,
    fit: Option<Fit>,
    /// The first row that is drawn, and how far down its top is from the page's, in the font's
    /// own pixels: 0 or less.
    first: usize,
    down: i32,
    /// When it last climbed, in ms.
    last: f64,
}

impl Credits {
    pub fn new(text: String) -> Credits {
        Credits { text, ..Credits::default() }
    }

    /// There is something to scroll.
    pub fn any(&self) -> bool {
        !self.text.is_empty()
    }

    /// From the top, as each opening starts (`0x100105b0`).
    pub fn open(&mut self) {
        (self.first, self.down) = (0, 0);
    }

    /// The rows for a screen, `font` being the one [`Fit::font`] picks.
    pub fn lay(&mut self, font: &GameFont, fit: Fit) {
        if self.fit == Some(fit) {
            return;
        }
        let limit = WRAP_SHARE * LAYOUT[0] * fit.space.scales()[0] / fit.font().1;
        self.rows = rows(&self.text, limit, |t| font.advance(t));
        self.steps = self.rows.iter().map(|r| font.height() as i32 * r.interleave / 100).collect();
        self.fit = Some(fit);
    }

    /// The rows on the page, from its top to the one that starts last above its foot, each with
    /// its top's distance from the page's, in the font's pixels (`0x1006bb10`).
    pub fn shown(&self) -> impl Iterator<Item = (&Row, i32)> {
        let foot = self.fit.map_or(0.0, |f| (FOOT - TOP) * f.space.scales()[1] / f.font().1);
        let mut top = self.down;
        self.rows[self.first.min(self.rows.len())..]
            .iter()
            .zip(&self.steps[self.first.min(self.steps.len())..])
            .map(move |(row, step)| {
                let at = top;
                top += step;
                (row, at)
            })
            .take_while(move |(_, y)| (*y as f32) < foot)
    }

    /// A frame at `now`: whether the page stays (`0x10010d60`).
    ///
    /// The text climbs one pixel in a frame that comes more than the interval after the last
    /// that moved it, which at 60 frames a second is every other one. The page closes by itself
    /// as the last row comes in at its foot.
    pub fn frame(&mut self, now: f64) -> bool {
        if self.fit.is_none() {
            return true;
        }
        let past = self.rows.len().saturating_sub(self.shown().count());
        if now - self.last > SCROLL_MS {
            self.last = now;
            self.down -= 1;
            if self.steps.get(self.first).is_some_and(|step| self.down < -step) {
                self.down = 0;
                if self.first < past {
                    self.first += 1;
                }
            }
        }
        self.first < past
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten to a letter, whatever it is.
    fn cut(text: &str, limit: f32) -> Vec<Row> {
        rows(text, limit, |t| t.chars().count() as f32 * 10.0)
    }

    #[test]
    fn a_row_ends_at_a_br_and_where_a_word_has_no_room_and_nowhere_else() {
        let texts = |text, limit| cut(text, limit).into_iter().map(|r| r.text).collect::<Vec<_>>();
        assert_eq!(texts("one\r\n two<<br>><<br>>three", 1000.0), ["one two", "", "three"]);
        assert_eq!(texts("one two three", 80.0), ["one two ", "three"]);
        assert_eq!(texts("  indented", 1000.0), ["indented"], "spaces start no row");
        assert_eq!(texts("unbroken a", 50.0), ["unbroken", "a"], "a word wider than the row has its own");
    }

    /// A tag that opens counts on its own row; one that closes, from the next on.
    #[test]
    fn the_tags_set_their_row_and_the_ones_after() {
        let text = "<<align=center>><<color=255,190,0>>Title<</color>><<br>>\n<<interleave=150>>name<<br>>last<</align>><<br>>left";
        let got: Vec<_> =
            cut(text, 1000.0).into_iter().map(|r| (r.text, r.colour, r.align, r.interleave)).collect();
        let row = |text: &str, colour, align, interleave| (text.to_owned(), colour, align, interleave);
        assert_eq!(
            got,
            [
                row("Title", 0xffff_be00, Align::Centre, 100),
                row("name", PLAIN, Align::Centre, 150),
                row("last", PLAIN, Align::Centre, 150),
                row("left", PLAIN, Align::Left, 150),
            ]
        );
    }

    /// Rows of 16 on a page that shows 440: one pixel in every other frame at 60 a second, and it
    /// closes by itself as the last comes in at the foot.
    #[test]
    fn the_text_climbs_30_pixels_a_second_and_closes_with_its_last_row() {
        let count = 40;
        let row = Row { text: "a".into(), colour: PLAIN, align: Align::Left, interleave: 100 };
        let mut credits = Credits {
            text: "a".into(),
            rows: vec![row; count],
            steps: vec![16; count],
            fit: Some(Fit::new(LAYOUT[0], LAYOUT[1], false)),
            ..Credits::default()
        };
        let top = |c: &Credits| c.first as i32 * 16 - c.shown().next().map_or(0, |(_, y)| y);
        assert_eq!(credits.shown().map(|(_, y)| y).last(), Some(432), "28 rows start above the foot");
        let mut frames = 0;
        while credits.frame(1000.0 + f64::from(frames) * 1000.0 / 60.0) {
            frames += 1;
            if frames == 60 {
                assert!((29..=31).contains(&top(&credits)), "{}", top(&credits));
            }
            assert!(frames < 10_000, "it never closes");
        }
        let climbed = top(&credits);
        assert!((12 * 16 - 16..=12 * 16 + 16).contains(&climbed), "twelve rows stood below: {climbed}");
        credits.open();
        assert_eq!(top(&credits), 0, "and it opens at the top again");
    }
}
