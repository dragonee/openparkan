//! The help screen (`iron3d.dll:0x100672c0`, drawn by `0x10067bc0`): the mission's tips, the keys
//! and every message so far, on three pages over the paused world. F1 opens and closes it. See
//! `docs/35-hud.md`, "The help screen".
//!
//! Here it is drawn in the game menu's place, over the same paused world: whatever closes the
//! menu closes it.

use std::path::Path;
use std::time::Instant;

use parkan_formats::gamedir;

use super::commander::put;
use super::research::long_button;
use super::{Cockpit, Ink, WHITE, argb, messages};
use crate::hud::{Blend, Pin};
use crate::keys::words::Words;
use crate::keys::{Keys, command};
use crate::progress::Sender;
use crate::shell::controls::SETS;
use crate::text::{GameFont, TextRun, windows_1251};

/// The three pages, by their tabs from the left.
pub const MISSION: usize = 0;
pub const CONTROLS: usize = 1;
pub const HISTORY: usize = 2;

/// The tabs' strings and where each starts (`0x10067c73`), their text box's width, and all that
/// is drawn of one, which is its hit rectangle (`0x10067e30`).
const TABS: [(u32, f32); 3] = [(5087, 2.0), (5088, 199.0), (5090, 396.0)];
const TAB_BOX: f32 = 179.0;
const TAB_WIDE: f32 = 195.0;
/// The exit button (`0x10067e70`), and its tooltip, *Close*.
const EXIT: [f32; 4] = [593.0, 2.0, 638.0, 23.0];
const STRING_CLOSE: u32 = 6169;
/// The box (`0x10067f4a`), its fill, and where its lines go (`0x10068145`).
const BOX: [f32; 4] = [2.0, 24.0, 637.0, 454.0];
const FILL: u32 = 0xff00_4000;
const LINES: [f32; 4] = [15.0, 35.0, 637.0, 430.0];
/// The width a line wraps to. The game has 628 (`0x10068705`, `0x1006945a`), which is past the
/// box's frame; this is up to it.
const WRAP: f32 = 612.0;
/// The bottom row (`0x10067f9f`): its height, its blank's width and the two buttons that scroll.
const BOTTOM: f32 = 458.0;
const BLANK: f32 = 526.0;
const UP: [f32; 4] = [531.0, BOTTOM, 581.0, BOTTOM + TALL];
const DOWN: [f32; 4] = [581.0, BOTTOM, 631.0, BOTTOM + TALL];
/// `ui/compaund.cfg`'s pieces: the ends' widths and the height of all.
const ENDING: f32 = 5.0;
const LAMP: f32 = 10.0;
const TALL: f32 = 19.0;
/// A tab's words, and the two they turn between under the cursor (`0x10067db0`).
const TAB_WORDS: u32 = 0xff00_ff00;
const TAB_HOVERED: [u32; 2] = [0xffff_ffff, 0xff64_ff64];
const TITLE: u32 = 0xffff_ff00;
/// How long those take (`0x10067d34`), and a held button from one line to the next (`0x10068168`).
const BLINK_MS: u128 = 250;
const SCROLL_MS: u128 = 50;
/// The lines a step of the wheel scrolls (`0x10067b70`).
const WHEEL: usize = 2;
/// A line's step over the font's height, in hundredths: a message's and the tips', and a title's.
/// A pair of a command and its key steps 1.5 too (`0x1006bea0`, the 0x96).
const WIDE: f32 = 1.5;
const CLOSE: f32 = 1.0;
/// Where a pair's key stands: 250 right of where its command does, the page's own draw of a
/// pair (`0x1006c2c5`), so at x 265.
const KEY_AT: f32 = LINES[0] + 250.0;
/// The commands *FREQUENTLY USED KEYS* lists, in its order, each with its key in the play
/// bindings, `addition.man` (`0x10068a34`–`0x10068a86`): 749, 748 and 731.
const FREQUENT: [&str; 3] = [
    parkan_formats::controls::CMD_HELP,
    parkan_formats::controls::CMD_GAME_MENU,
    parkan_formats::controls::CMD_JAMES_MISSION_OBJ,
];
/// The line about saving and leaving, in a grey of its own (`0x10068b1d`).
const GREY: u32 = 0xffe6_e6e6;

/// Words on a page, wrapped as they are drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Paragraph {
    pub text: String,
    /// What is in the second column.
    pub key: Option<String>,
    pub colour: u32,
    pub step: f32,
}

impl Paragraph {
    fn new(text: impl Into<String>, colour: u32, step: f32) -> Paragraph {
        Paragraph { text: text.into(), key: None, colour, step }
    }
}

/// What a click does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Close,
    Taken,
}

#[derive(Clone, Debug, Default)]
pub struct Help {
    up: bool,
    page: usize,
    /// Each page's first line shown.
    first: [usize; 3],
    /// The last line the page drawn last can start from.
    last: usize,
    /// To the end of the page as it is next drawn.
    to_end: bool,
    /// The scroll button held, and when it scrolls next.
    held: Option<(bool, Instant)>,
    mission: Vec<Paragraph>,
    controls: Vec<Paragraph>,
    history: Vec<Paragraph>,
    said: Vec<(Sender, String)>,
}

/// A mission's tips, `mistips.mis` (`0x10069310`): text with `<<br>>` for a new line, `<<color=R,G,B>>`
/// until `<</color>>`, and `<<interleave=N>>`, a line's step in hundredths of the font's height.
fn tips(data: &[u8]) -> Vec<Paragraph> {
    let text = windows_1251(data).replace(['\r', '\n'], "");
    let mut out = Vec::new();
    let (mut colours, mut step) = (vec![WHITE], CLOSE);
    let mut line = Paragraph::new("", WHITE, step);
    let mut rest = text.as_str();
    while !rest.is_empty() {
        let (words, tag, after) = match rest.split_once("<<") {
            Some((words, tail)) => {
                let (tag, after) = tail.split_once(">>").unwrap_or((tail, ""));
                (words, tag, after)
            }
            None => (rest, "", ""),
        };
        if !words.is_empty() {
            line.text.push_str(words);
            line.colour = colours.last().copied().unwrap_or(WHITE);
        }
        match tag.split_once('=') {
            Some(("color", rgb)) => {
                let byte = |c: &str| c.trim().parse::<u8>().unwrap_or(u8::MAX);
                colours.push(rgb.split(',').map(byte).fold(0xff, |c, b| c << 8 | u32::from(b)));
            }
            Some(("interleave", n)) => step = n.trim().parse().map_or(step, |n: f32| n / 100.0),
            None if tag == "/color" && colours.len() > 1 => {
                colours.pop();
            }
            None if tag == "br" => {
                line.step = step;
                out.push(std::mem::replace(&mut line, Paragraph::new("", WHITE, step)));
            }
            _ => {}
        }
        rest = after;
    }
    if !line.text.is_empty() {
        out.push(line);
    }
    out
}

impl Help {
    /// The keys, as the game's page lists them (`0x10068960`): under *FREQUENTLY USED KEYS* a
    /// pair for each of help, the game menu and the objectives, and the line that names the
    /// menu's key for saving and leaving; then the four sets of *Customize controls* under their
    /// titles. A title and the blank after it are yellow, and each part ends in blank lines, the
    /// game's lines of five spaces: three after the pairs and four after the grey line and after
    /// each set.
    ///
    /// STAND-IN: docs/35-hud.md#the-help-screen--read -- a set holds the engine's commands of
    /// *Customize controls* with every key each has, chords named whole. The game's holds every
    /// binding of the set's `.man` file in its order, one pair each, with the binding's key alone
    /// (`0x1006903d`–`0x10069094`, `0x1003b0d0`).
    pub fn set_keys(&mut self, keys: &Keys, words: &Words, string: impl Fn(u32, &str) -> String) {
        let title = |id: u32, own: &str| Paragraph::new(string(id, own), TITLE, CLOSE);
        let blank = |colour: u32| Paragraph::new("", colour, CLOSE);
        let blanks = |n: usize, colour: u32| std::iter::repeat_with(move || blank(colour)).take(n);
        let pair = |c: &crate::keys::Command, key: String| Paragraph {
            key: Some(key),
            ..Paragraph::new(words.command(c), WHITE, WIDE)
        };
        let menu = words.key_of(keys, parkan_formats::controls::CMD_GAME_MENU).unwrap_or("Esc".to_owned());
        let leave = string(6210, "To Save, Load or Quit use %s key.").replace("%s", &menu);
        self.controls = vec![title(6209, "FREQUENTLY USED KEYS"), blank(TITLE)];
        for c in FREQUENT.iter().filter_map(|name| command(name)) {
            self.controls.push(pair(c, words.key_of(keys, c.name).unwrap_or_default()));
        }
        self.controls.extend(blanks(3, WHITE));
        self.controls.push(Paragraph::new(leave, GREY, CLOSE));
        self.controls.extend(blanks(4, WHITE));
        for set in &SETS {
            self.controls.extend([title(set.title.0, set.title.1), blank(TITLE)]);
            for c in set.commands.iter().filter_map(|name| command(name)) {
                let key: Vec<String> = keys.of(c.name).map(|b| words.chord(b)).collect();
                let key = if key.is_empty() { string(6101, "< empty >") } else { key.join(", ") };
                self.controls.push(pair(c, key));
            }
            self.controls.extend(blanks(4, TITLE));
        }
    }

    /// The mission's tips, or the line the game has for none (`0x1006950f`).
    pub fn set_mission(&mut self, mission_dir: &Path) {
        let data = gamedir::resolve(mission_dir, "mistips.mis").and_then(|p| std::fs::read(p).ok());
        self.mission = tips(&data.unwrap_or_default());
        if self.mission.iter().all(|p| p.text.trim().is_empty()) {
            self.mission = vec![Paragraph::new("No mission tips", TITLE, CLOSE)];
        }
    }

    /// A message goes into the history (`0x1007f060`, `0x10068480`): a line of its number and whom
    /// it is from, and its words. `count` and `from` are 6168 and the sender's string.
    pub fn add(&mut self, count: &str, from: &str, sender: Sender, text: &str) {
        self.said.push((sender, text.to_owned()));
        let head = format!("{} {from}", count.replace("%d", &self.said.len().to_string()));
        self.history.extend([
            Paragraph::new(head, TITLE, WIDE),
            Paragraph::new(text, WHITE, WIDE),
            Paragraph::new("", WHITE, WIDE),
        ]);
    }

    /// The history's messages, each with whom it is from, as a save keeps them.
    pub fn said(&self) -> &[(Sender, String)] {
        &self.said
    }

    pub fn is_up(&self) -> bool {
        self.up
    }

    /// The screen goes up (`0x10067820`) on the page it was last on.
    ///
    /// DEPARTURE: docs/35-hud.md#the-help-screen--read -- with `asked`, a message in the box at the
    /// top, it goes up on the end of the history, which the box says to press the key for. The
    /// game's goes up on the last page there too, the mission's at first.
    pub fn open(&mut self, asked: bool) {
        self.up = true;
        self.held = None;
        if asked {
            self.turn(HISTORY);
            self.to_end = true;
        }
    }

    /// Up on `page`, at its start.
    pub fn open_on(&mut self, page: usize) {
        self.open(false);
        self.turn(page.min(HISTORY));
    }

    pub fn close(&mut self) {
        self.up = false;
        self.held = None;
    }

    fn turn(&mut self, page: usize) {
        self.page = page;
        self.held = None;
        self.to_end = false;
    }

    /// Tab, and the right and the left arrow (`0x10067950`): the next page, or the one before.
    pub fn next(&mut self, back: bool) {
        self.turn((self.page + if back { 2 } else { 1 }) % 3);
    }

    /// `by` lines down, or up.
    pub fn scroll(&mut self, by: isize) {
        self.first[self.page] = self.first[self.page].saturating_add_signed(by).min(self.last);
    }

    /// `steps` of the wheel, down being more.
    pub fn wheel(&mut self, steps: isize) {
        self.scroll(steps * WHEEL as isize);
    }

    /// The left button went down at a point of the layout pinned to the middle (`0x10067a20`).
    pub fn click(&mut self, at: [f32; 2]) -> Click {
        if inside(EXIT, at) {
            return Click::Close;
        }
        if let Some(page) = (0..TABS.len()).find(|&n| inside(tab(n), at)) {
            self.turn(page);
        }
        for (rect, down) in [(UP, false), (DOWN, true)] {
            if inside(rect, at) {
                self.scroll(if down { 1 } else { -1 });
                self.held = Some((down, Instant::now()));
            }
        }
        Click::Taken
    }

    /// It came up.
    pub fn release(&mut self) {
        self.held = None;
    }

    fn page(&self) -> &[Paragraph] {
        match self.page {
            MISSION => &self.mission,
            CONTROLS => &self.controls,
            _ => &self.history,
        }
    }
}

fn inside([x0, y0, x1, y1]: [f32; 4], [x, y]: [f32; 2]) -> bool {
    (x0..x1).contains(&x) && (y0..y1).contains(&y)
}

fn tab(n: usize) -> [f32; 4] {
    let x = TABS[n].1;
    [x, 2.0, x + TAB_WIDE, 23.0]
}

/// A paragraph's lines, as many as it wraps to.
fn wrapped(font: &GameFont, p: &Paragraph) -> Vec<String> {
    font.lines(&TextRun { wrap: Some(WRAP), ..TextRun::new(p.text.as_str(), [0.0; 2]) })
}

/// The screen, over everything.
pub fn draw(cockpit: &mut Cockpit, ink: &mut Ink) {
    let space = ink.painter.space;
    ink.painter.pin = Pin::TOP_LEFT;
    let [x0, y0] = space.layout([0.0, 0.0], Pin::TOP_LEFT);
    let [x1, y1] = space.layout([space.width, space.height], Pin::TOP_LEFT);
    ink.painter.fill(Blend::Alpha, [x0, y0, x1 - x0, y1 - y0], argb(0xff00_0000));
    ink.painter.pin = Pin::CENTRE;
    let cursor = cockpit.cursor_at(space, Pin::CENTRE);
    let here = |rect: [f32; 4]| cursor.is_some_and(|at| inside(rect, at));
    let lit = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .is_ok_and(|t| (t.as_millis() / BLINK_MS).is_multiple_of(2));
    let down = ((TALL - ink.font.line_height.round()) / 2.0).floor();

    for (n, (string, x)) in TABS.into_iter().enumerate() {
        let y = tab(n)[1];
        let (look, colour) = match (n == cockpit.help.page, here(tab(n))) {
            (true, _) => ("pressed", WHITE),
            (false, true) => (if lit { "pressed" } else { "normal" }, TAB_HOVERED[usize::from(!lit)]),
            (false, false) => ("normal", TAB_WORDS),
        };
        let lamp = format!("ccres_lamp_text_ending_{look}");
        put(cockpit, ink, &lamp, [x, y, x + LAMP, y + TALL], WHITE);
        let left = x + LAMP;
        put(cockpit, ink, "ccres_body_text", [left, y, left + TAB_BOX, y + TALL], WHITE);
        let words = cockpit.string(string).to_owned();
        ink.centred(&words, left, TAB_BOX, y + down, colour);
        let pen = left + TAB_BOX + ENDING;
        put(cockpit, ink, &lamp, [pen, y, pen - LAMP - 1.0, y + TALL], WHITE);
    }
    let [x, y, ..] = EXIT;
    let look = if here(EXIT) { "pressed" } else { "normal" };
    put(cockpit, ink, &format!("ccres_lamp_text_ending_{look}"), [x, y, x + LAMP, y + TALL], WHITE);
    let button = x + LAMP;
    put(cockpit, ink, &format!("ccres_exit_button_{look}"), [button, y, button + 35.0, y + TALL], WHITE);
    put(cockpit, ink, "exit_icon", [button + 15.0, y + 3.0, button + 28.0, y + 16.0], WHITE);
    cockpit.tip.hand(EXIT, cursor, STRING_CLOSE);

    let [x0, y0, x1, y1] = BOX;
    let edge = messages::EDGE;
    let within = [x0 + edge, y0 + edge, x1 - x0 - 2.0 * edge, y1 - y0 - 2.0 * edge];
    ink.painter.fill(Blend::Alpha, within, argb(FILL));
    messages::frame(cockpit, ink, BOX);
    lines(cockpit, ink);

    let (y, end) = (BOTTOM, BOTTOM + TALL);
    put(cockpit, ink, "ccres_ending_stub", [0.0, y, ENDING, end], WHITE);
    put(cockpit, ink, "ccres_body_stub", [ENDING, y, ENDING + BLANK, end], WHITE);
    let help = &cockpit.help;
    let (first, held) = (help.first[help.page], help.held.map(|(down, _)| down));
    for (rect, icon, can, way) in
        [(UP, "scroll_up_icon", first > 0, false), (DOWN, "scroll_down_icon", first < help.last, true)]
    {
        let variant = match (can, here(rect)) {
            (false, _) => 0,
            (true, true) if held == Some(way) || lit => 2,
            (true, _) => 1,
        };
        long_button(cockpit, ink, [rect[0], rect[2]], y, icon, variant);
    }
    let pen = DOWN[2] + ENDING;
    put(cockpit, ink, "ccres_ending_stub", [pen, y, pen - ENDING - 1.0, end], WHITE);
}

/// The page's lines from its first on, as many as the box has room for.
fn lines(cockpit: &mut Cockpit, ink: &mut Ink) {
    let help = &mut cockpit.help;
    if let Some((down, since)) = help.held
        && since.elapsed().as_millis() >= SCROLL_MS
    {
        help.held = Some((down, Instant::now()));
        help.scroll(if down { 1 } else { -1 });
    }
    let font = ink.font;
    let all: Vec<(String, &Paragraph, bool)> = help
        .page()
        .iter()
        .flat_map(|p| wrapped(font, p).into_iter().enumerate().map(move |(n, l)| (l, p, n == 0)))
        .collect();
    let [left, top, _, bottom] = LINES;
    let room = bottom - top;
    let step = |p: &Paragraph| (font.height() * p.step).floor();
    // The last line a page can start from has all after it in the box.
    let mut tall = 0.0;
    let fit = all.iter().rev().take_while(|(_, p, _)| {
        tall += step(p);
        tall <= room
    });
    let last = all.len() - fit.count();
    let first = if help.to_end { last } else { help.first[help.page].min(last) };
    let mut y = top;
    for (line, p, starts) in &all[first..] {
        if y + step(p) > bottom {
            break;
        }
        // A pair's words go a line and a pixel down its step (`0x1006c27a`–`0x1006c2a6`: the
        // font's height and 1 over the screen's scale), where a line of words starts at the top.
        match p.key.as_ref() {
            Some(key) if *starts => {
                let down = y + font.line_height;
                ink.text(line, [left, down], p.colour);
                ink.text(key, [KEY_AT, down], p.colour);
            }
            _ => ink.text(line, [left, y], p.colour),
        }
        y += step(p);
    }
    if all.is_empty() {
        let none = cockpit.string(6167).to_owned();
        ink.text(&none, [left, top], TITLE);
    }
    let help = &mut cockpit.help;
    (help.last, help.to_end) = (last, false);
    let page = help.page;
    help.first[page] = first;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tips_are_lines_of_the_colour_their_tags_give() {
        let data = b"<<interleave=150>>\r\n<<color=255,255,255>>\r\n<<br>>\r\n<<color=255,0,0>>\r\n\
                     Mission name: \r\n<<br>>\r\n<</color>>\r\nLine of Fire.\r\n<<br>>";
        let line = |text: &str, colour: u32| Paragraph::new(text, colour, 1.5);
        let wanted =
            [line("", WHITE), line("Mission name: ", 0xffff_0000), line("Line of Fire.", 0xffff_ffff)];
        assert_eq!(tips(data), wanted);
        assert_eq!(tips(b""), []);
        assert_eq!(
            tips(b"a < b <<br>><</color>>c <<")[..],
            [Paragraph::new("a < b ", WHITE, 1.0), Paragraph::new("c ", WHITE, 1.0)]
        );
    }

    /// The *Controls* page opens on the three keys the game calls frequently used, help, the
    /// game menu and the objectives, each with its key at x 265, and the grey line that names
    /// the menu's key (`iron3d.dll:0x10068960`, `0x1006c250`).
    #[test]
    fn the_frequently_used_keys_are_help_the_menu_and_the_objectives_with_their_keys_at_265() {
        assert_eq!(KEY_AT, 265.0);
        let mut help = Help::default();
        let words = Words::default();
        help.set_keys(&Keys::listed(), &words, |_, own| own.to_owned());
        let pairs: Vec<(&str, Option<&str>)> =
            help.controls[..7].iter().map(|p| (p.text.as_str(), p.key.as_deref())).collect();
        let what = |name: &str| command(name).unwrap().what;
        assert_eq!(
            pairs,
            [
                ("FREQUENTLY USED KEYS", None),
                ("", None),
                (what("CMD_HELP"), Some("F1")),
                (what("CMD_GAME_MENU"), Some("F3")),
                (what("CMD_JAMES_MISSION_OBJ"), Some("F12")),
                ("", None),
                ("", None),
            ]
        );
        assert!(help.controls[2..5].iter().all(|p| p.step == WIDE && p.colour == WHITE));
        let leave = &help.controls[8];
        assert_eq!((leave.text.as_str(), leave.colour), ("To Save, Load or Quit use F3 key.", GREY));
        assert!(help.controls[9..13].iter().all(|p| p.text.is_empty()));
        assert_eq!(help.controls[13].text, "HUMAN CONTROLS");
    }

    #[test]
    fn the_tabs_the_arrows_and_the_exit_work_it_and_a_message_asks_for_the_history() {
        let mut help = Help::default();
        help.open(false);
        assert_eq!((help.is_up(), help.page), (true, MISSION));
        assert_eq!(help.click([300.0, 10.0]), Click::Taken);
        assert_eq!(help.page, CONTROLS);
        help.next(false);
        assert_eq!(help.page, HISTORY);
        help.next(false);
        assert_eq!(help.page, MISSION);
        help.next(true);
        assert_eq!(help.page, HISTORY);
        help.last = 5;
        help.wheel(2);
        assert_eq!(help.first, [0, 0, 4]);
        help.click([600.0, 465.0]);
        help.click([600.0, 465.0]);
        assert_eq!(help.first, [0, 0, 5], "and no further");
        help.click([540.0, 465.0]);
        assert_eq!(help.first, [0, 0, 4]);
        assert_eq!(help.click([610.0, 10.0]), Click::Close);
        help.close();
        help.turn(MISSION);
        help.open(true);
        assert_eq!((help.page, help.to_end), (HISTORY, true));
        // The history is no shorter for the box having gone.
        help.add("Message %d", "from: System", Sender::System, "Game saved...");
        help.add("Message %d", "from: System", Sender::System, "Game saved...");
        assert_eq!(help.history[3].text, "Message 2 from: System");
    }
}
