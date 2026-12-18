//! The game menu, `CState` mode 7 (the screens' `+0x0c`, `iron3d.dll:0x10065500`): its title
//! and four buttons in a framed box over the dimmed, paused world, drawn in place of every
//! other screen; and its second page, the six slots a game is saved into. See
//! `docs/39-boarding.md`, "The game menu".

use std::cell::Cell;

use super::{Cockpit, Ink, WHITE, argb, messages};
use crate::hud::{Blend, Pin};
use crate::play::Play;
use crate::shell::EMPTY;

/// The box on the 640 × 480 layout (`0x10065550`–`0x1006556c`), its fill inside its frame
/// (`0x10065916`, `0x1009afa0`), and the dim over the whole screen under it (`0x100658dc`).
pub const RECT: [f32; 4] = [200.0, 150.0, 440.0, 330.0];
pub const FILL: u32 = 0xcc32_8032;
pub const DIM: u32 = 0x9900_0000;
/// The title bar (`0x10066840`): from (210, 160) `ending_text`, a text box 215 wide with 5085
/// *Game Menu* in white, and `ending_text` mirrored.
pub const TITLE_AT: [f32; 2] = [210.0, 160.0];
pub const TITLE_BOX: f32 = 215.0;
pub const STRING_TITLE: u32 = 5085;
/// The compound pieces' widths the rows step the pen by, and their height (`ui/compaund.cfg`).
pub const ENDING: f32 = 5.0;
pub const LAMP: f32 = 10.0;
pub const PIECE_TALL: f32 = 19.0;
/// A button's text: `#80ff80`, white under the cursor, grey `#808080` when disabled
/// (`0x10065e6e`–`0x10065ea3`).
pub const TEXT: u32 = 0xff80_ff80;
pub const TEXT_HOVERED: u32 = WHITE;
pub const TEXT_DISABLED: u32 = 0xff80_8080;

/// What a button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// 3080 *Resume game*: the stack rolled back (`0x10065a6f`).
    Resume,
    /// 3081 *Save game*: the menu grows to (200, 150)–(440, 420) and shows its six save slots
    /// (`0x10065a9d`, page 1).
    Save,
    /// 3082 *Load game*: the game exits with code 3 (`0x10065acd`), which the shell answers with
    /// its load-game screen (docs/34, "After the outcome").
    Load,
    /// 3083 *Quit game*: exit code 1 (`0x10065af0`), back to the shell's menus.
    Quit,
}

/// The four buttons (`0x10066360`): each a widget of its string on its rectangle, 25 apart
/// (`0x100670d0`), in the order they are laid out.
pub const BUTTONS: [(Button, u32, [f32; 4]); 4] = [
    (Button::Resume, 3080, [210.0, 210.0, 430.0, 235.0]),
    (Button::Save, 3081, [210.0, 235.0, 430.0, 260.0]),
    (Button::Load, 3082, [210.0, 260.0, 430.0, 285.0]),
    (Button::Quit, 3083, [210.0, 285.0, 430.0, 310.0]),
];

/// A widget's hit test (slot 5, `0x1009b740`): x0 ≤ x < x1 and y0 ≤ y < y1.
fn inside([x0, y0, x1, y1]: [f32; 4], [x, y]: [f32; 2]) -> bool {
    (x0..x1).contains(&x) && (y0..y1).contains(&y)
}

/// Whether `button` takes a click: *Save game* and *Load game* are disabled in a network game
/// and in the training campaign (the game's `+0xe4` and `+0xe6`, `0x10066786`–`0x100667b5`);
/// the engine plays no network game.
pub fn enabled(play: &Play, button: Button) -> bool {
    !(matches!(button, Button::Save | Button::Load) && play.training)
}

/// The button under `at`, on the layout pinned to the centre, whether or not it is enabled.
pub fn under(at: [f32; 2]) -> Option<Button> {
    BUTTONS.iter().find(|(_, _, rect)| inside(*rect, at)).map(|(b, ..)| *b)
}

/// A left click at `at` (`0x10065a40`): the button it lands on if that button takes it.
/// *Resume game* and *Quit game* test no enabled flag.
pub fn click(play: &Play, at: [f32; 2]) -> Option<Button> {
    under(at).filter(|&button| enabled(play, button))
}

/// The save page (`0x100669a0`): the box grown downwards, *SELECT SLOT* (5086) in the title bar,
/// six slots 21 apart from y 202 (`0x10066bbe`–`0x10066ca8`), and *Save* (6212) and *Cancel*
/// (6213).
pub const PAGE_RECT: [f32; 4] = [200.0, 150.0, 440.0, 420.0];
pub const STRING_SELECT_SLOT: u32 = 5086;
pub const SLOTS: usize = 6;
pub const SAVE: (u32, [f32; 4]) = (6212, [210.0, 360.0, 430.0, 385.0]);
pub const CANCEL: (u32, [f32; 4]) = (6213, [210.0, 385.0, 430.0, 410.0]);
/// The most letters of a name that another is put after (`0x10065cb0`).
pub const NAME_LETTERS: usize = 16;
/// Where a name being typed stands in its field, 15 in and 4 down (`0x10066212`, `0x10066216`),
/// and its caret: a block from one past the name's width to six past it, from the name's top to the
/// font's height and one more below it (`0x100661d0`–`0x100661fe`: slot `+0x0c`'s answer and 1
/// over the vertical scale, rounded — the glyph cell), `0x80149614`, green at half strength with
/// its alpha kept (the GUI server's filled rectangle, `0x10066276`–`0x1006630b`, whose corners are
/// the quad's own).
const NAME_IN: [f32; 2] = [15.0, 4.0];
const CARET: [f32; 2] = [1.0, 6.0];
const CARET_COLOUR: u32 = 0x8014_9614;
/// The caret's half period, a slot's `+0x40`, 1.0 s from its constructor (`0x10066c67`).
pub const CARET_ON_MS: i64 = 1000;

/// Whether an open slot's caret shows at the game's time `now_ms`, its stamp `+0x3c` renewed as
/// the draw renews it (`0x10066221`–`0x10066352`): it shows while less than [`CARET_ON_MS`] has
/// passed since the stamp, by `getTimer`'s slot 3, and a draw that finds more than twice that
/// stamps it now. That timer runs on the game's clock (docs/35, "Not established"), which the
/// menu stops, so under the save page the caret does not blink: it shows from the draw after the
/// one that stamps it, and stays.
pub fn caret_shows(stamp: &Cell<i64>, now_ms: i64) -> bool {
    let since = now_ms - stamp.get();
    if since > 2 * CARET_ON_MS {
        stamp.set(now_ms);
    }
    since < CARET_ON_MS
}

/// Slot `n`'s rectangle.
pub fn slot_rect(n: usize) -> [f32; 4] {
    let y = 202.0 + 21.0 * n as f32;
    [210.0, y, 430.0, y + 21.0]
}

/// What the save page asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// Save the game into that slot under that name.
    Save(usize, String),
    /// Back to the menu's main page.
    Back,
}

/// The save page, while it is up: each slot's name, the one selected, and whether it is open for
/// typing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub names: [String; SLOTS],
    pub selected: Option<usize>,
    pub typing: bool,
    /// The game's time the caret was last stamped at ([`caret_shows`]); 0 at first, as the
    /// slot's constructor leaves it (`0x10066c4a`).
    pub caret: Cell<i64>,
    /// Why the last save asked for was not written: the title says that it was not, and this is
    /// under the box, until another is.
    pub failed: Option<String>,
}

/// What the title bar says then, where the game's writer says nothing.
pub const NOT_SAVED: &str = "The game was not saved";

impl Page {
    pub fn new(names: [String; SLOTS]) -> Page {
        Page { names, selected: None, typing: false, caret: Cell::new(0), failed: None }
    }

    /// A left click (`0x100656e0`): a slot is selected, and the selected one is opened for typing;
    /// *Save* saves into the one selected, if any is.
    pub fn click(&mut self, at: [f32; 2]) -> Option<Asked> {
        if let Some(slot) = (0..SLOTS).find(|&n| inside(slot_rect(n), at)) {
            self.typing = self.selected == Some(slot);
            self.selected = Some(slot);
            return None;
        }
        if inside(SAVE.1, at) {
            return self.save();
        }
        inside(CANCEL.1, at).then_some(Asked::Back)
    }

    fn save(&self) -> Option<Asked> {
        self.selected.map(|slot| Asked::Save(slot, self.names[slot].clone()))
    }

    /// A key-down's character while a slot is open (`0x10065be0`): a letter or a digit goes on the
    /// end of the name, backspace (`\u{8}`) takes one off, and Enter (`\r`) saves.
    pub fn key(&mut self, c: char) -> Option<Asked> {
        let slot = self.selected.filter(|_| self.typing)?;
        let name = &mut self.names[slot];
        match c {
            '\r' => return self.save(),
            '\u{8}' => {
                name.pop();
            }
            c if c.is_alphanumeric() && name.chars().count() < NAME_LETTERS => name.push(c),
            _ => {}
        }
        None
    }
}

/// The menu's draw (slot 9, `0x100658a0`): the whole screen dimmed, the box filled and framed,
/// then its page: the main one's title bar and four buttons (`0x10066840`), or the save page's.
pub fn draw(cockpit: &Cockpit, ink: &mut Ink, play: &Play) {
    let space = ink.painter.space;
    ink.painter.pin = Pin::TOP_LEFT;
    let [x0, y0] = space.layout([0.0, 0.0], Pin::TOP_LEFT);
    let [x1, y1] = space.layout([space.width, space.height], Pin::TOP_LEFT);
    ink.painter.fill(Blend::Alpha, [x0, y0, x1 - x0, y1 - y0], argb(DIM));
    ink.painter.pin = Pin::CENTRE;
    let rect = if cockpit.saves.is_some() { PAGE_RECT } else { RECT };
    let [bx0, by0, bx1, by1] = rect;
    let edge = messages::EDGE;
    ink.painter.fill(
        Blend::Alpha,
        [bx0 + edge, by0 + edge, bx1 - bx0 - 2.0 * edge, by1 - by0 - 2.0 * edge],
        argb(FILL),
    );
    messages::frame(cockpit, ink, rect);
    let cursor = cockpit.commander.cursor.map(|c| space.layout(space.pixel(c, Pin::TOP_LEFT), Pin::CENTRE));
    let hovered = |rect| cursor.is_some_and(|c| inside(rect, c));
    let Some(page) = &cockpit.saves else {
        bar(cockpit, ink, TITLE_AT, cockpit.string(STRING_TITLE), WHITE);
        for (b, string, rect) in BUTTONS {
            button(cockpit, ink, rect, cockpit.string(string), enabled(play, b), hovered(rect));
        }
        return;
    };
    if let Some(why) = &page.failed {
        ink.centred(why, 0.0, 640.0, PAGE_RECT[3] + ENDING, WHITE);
    }
    let title = if page.failed.is_some() { NOT_SAVED } else { cockpit.string(STRING_SELECT_SLOT) };
    bar(cockpit, ink, TITLE_AT, title, WHITE);
    for (n, name) in page.names.iter().enumerate() {
        let rect = slot_rect(n);
        let at = [rect[0], rect[1]];
        // A slot's colour is the cursor's alone (`0x100660ef`–`0x100660fb`): nothing marks the
        // one selected but its field, once a second click opens it.
        let colour = if hovered(rect) { TEXT_HOVERED } else { TEXT };
        if page.typing && page.selected == Some(n) {
            let caret = caret_shows(&page.caret, play.hero.time_ms as i64);
            field(cockpit, ink, at, name, colour, caret);
        } else {
            let name = if name.is_empty() { EMPTY } else { name };
            bar(cockpit, ink, at, name, colour);
        }
    }
    for (string, rect) in [SAVE, CANCEL] {
        button(cockpit, ink, rect, cockpit.string(string), true, hovered(rect));
    }
}

fn put(cockpit: &Cockpit, ink: &mut Ink, name: &str, rect: [f32; 4]) {
    if let Some(p) = cockpit.skin.get(name) {
        ink.painter.piece(p, rect, argb(WHITE));
    }
}

/// How far down a text's pen starts in a piece, as the text box primitive puts it.
fn down(ink: &Ink) -> f32 {
    ink.piece_down(PIECE_TALL)
}

/// A text box [`TITLE_BOX`] wide between its ends, its text in the middle: the title bar, and a
/// slot that is not being typed into (`0x10066090`).
fn bar(cockpit: &Cockpit, ink: &mut Ink, [x, y]: [f32; 2], text: &str, colour: u32) {
    put(cockpit, ink, "ccres_ending_text", [x, y, x + ENDING, y + PIECE_TALL]);
    let left = x + ENDING;
    put(cockpit, ink, "ccres_body_text", [left, y, left + TITLE_BOX, y + PIECE_TALL]);
    ink.centred(text, left, TITLE_BOX, y + down(ink), colour);
    // Direction 1: the end drawn back from the pen, mirrored.
    let pen = left + TITLE_BOX;
    put(cockpit, ink, "ccres_ending_text", [pen, y, pen - ENDING - 1.0, y + PIECE_TALL]);
}

/// A slot being typed into (`0x10066166`): the same between its ends and empty, its text from the
/// left in the slot's colour, and the caret after it when it shows.
fn field(cockpit: &Cockpit, ink: &mut Ink, [x, y]: [f32; 2], text: &str, colour: u32, caret: bool) {
    put(cockpit, ink, "ccres_ending_stub", [x, y, x + ENDING, y + PIECE_TALL]);
    let left = x + ENDING;
    put(cockpit, ink, "ccres_body_stub", [left, y, left + TITLE_BOX, y + PIECE_TALL]);
    let pen = left + TITLE_BOX;
    put(cockpit, ink, "ccres_ending_stub", [pen, y, pen - ENDING - 1.0, y + PIECE_TALL]);
    let at = [x + NAME_IN[0], y + NAME_IN[1]];
    ink.text(text, at, colour);
    if caret {
        let x = at[0] + ink.font.advance(text) + CARET[0];
        ink.painter.fill(
            Blend::Alpha,
            [x, at[1], CARET[1] - CARET[0], (ink.font.height() + 1.0).round()],
            argb(CARET_COLOUR),
        );
    }
}

/// A button, a pen row from its rectangle's corner (`0x10065e10`): `lamp_text_ending`, `_pressed`
/// under the cursor, a `body_text` box its width less 10 wide with its string centred, and the
/// lamp mirrored.
fn button(
    cockpit: &Cockpit,
    ink: &mut Ink,
    [x, y, x1, _]: [f32; 4],
    text: &str,
    enabled: bool,
    hovered: bool,
) {
    let colour = match (enabled, hovered) {
        (false, _) => TEXT_DISABLED,
        (true, true) => TEXT_HOVERED,
        (true, false) => TEXT,
    };
    let lamp = format!("ccres_lamp_text_ending_{}", if hovered { "pressed" } else { "normal" });
    put(cockpit, ink, &lamp, [x, y, x + LAMP, y + PIECE_TALL]);
    let (left, width) = (x + LAMP, x1 - x - LAMP);
    put(cockpit, ink, "ccres_body_text", [left, y, left + width, y + PIECE_TALL]);
    ink.centred(text, left, width, y + down(ink), colour);
    let pen = left + width;
    put(cockpit, ink, &lamp, [pen, y, pen - LAMP - 1.0, y + PIECE_TALL]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_buttons_stand_25_apart_inside_the_box_and_meet_their_rows() {
        for (i, (_, _, [x0, y0, x1, y1])) in BUTTONS.iter().enumerate() {
            assert_eq!((*x0, *x1), (210.0, 430.0));
            assert_eq!(*y0, 210.0 + 25.0 * i as f32);
            assert_eq!(y1 - y0, 25.0);
            assert!(*y1 <= RECT[3]);
        }
        assert_eq!(under([210.0, 210.0]), Some(Button::Resume));
        assert_eq!(under([429.9, 234.9]), Some(Button::Resume));
        assert_eq!(under([300.0, 235.0]), Some(Button::Save), "the rectangle is half open");
        assert_eq!(under([300.0, 310.0]), None);
        assert_eq!(under([209.0, 220.0]), None);
    }

    /// A click selects a slot and a second opens it; a name takes letters and digits after what
    /// is there already, up to the sixteenth, and Enter and *Save* save into it.
    #[test]
    fn a_slot_is_selected_then_opened_then_typed_into_and_saved() {
        let mut page =
            Page::new(std::array::from_fn(|n| if n == 2 { "bunker".to_owned() } else { String::new() }));
        assert_eq!(page.click([300.0, 370.0]), None, "Save with no slot selected");
        assert_eq!(page.key('x'), None);
        assert_eq!(page.click([300.0, 250.0]), None);
        assert_eq!((page.selected, page.typing), (Some(2), false));
        assert_eq!(page.key('x'), None);
        assert_eq!(page.names[2], "bunker", "not open yet");
        assert_eq!(page.click([300.0, 250.0]), None);
        assert!(page.typing);
        for c in "\u{8} 2-a".chars() {
            assert_eq!(page.key(c), None);
        }
        assert_eq!(page.names[2], "bunke2a");
        assert_eq!(page.key('\r'), Some(Asked::Save(2, "bunke2a".to_owned())));
        for _ in 0..20 {
            page.key('z');
        }
        assert_eq!(page.names[2].len(), NAME_LETTERS);
        page.click([300.0, 203.0]);
        assert_eq!((page.selected, page.typing), (Some(0), false), "another slot is only selected");
        assert_eq!(page.click([300.0, 370.0]), Some(Asked::Save(0, String::new())));
        assert_eq!(page.click([300.0, 390.0]), Some(Asked::Back));
        assert_eq!(page.click([300.0, 340.0]), None, "nothing between the slots and the buttons");
    }

    /// The caret shows for its first second after its stamp, and a draw more than two seconds on
    /// stamps it again: with the game's clock running it is on a second and off a second or a
    /// little more. Under the menu that clock stands, so the caret is stamped at the first draw and
    /// shows steadily from the next.
    #[test]
    fn the_caret_shows_a_second_in_two_and_holds_still_while_the_game_does() {
        let stamp = Cell::new(0);
        let at = 95_000;
        assert!(!caret_shows(&stamp, at), "the first draw stamps it and shows nothing");
        assert_eq!(stamp.get(), at);
        for _ in 0..600 {
            assert!(caret_shows(&stamp, at), "the clock stands, and so does the caret");
        }
        assert!(caret_shows(&stamp, at + 999));
        assert!(!caret_shows(&stamp, at + 1000));
        assert!(!caret_shows(&stamp, at + 2000));
        assert_eq!(stamp.get(), at, "two seconds and not more: no stamp");
        assert!(!caret_shows(&stamp, at + 2001));
        assert_eq!(stamp.get(), at + 2001);
        assert!(caret_shows(&stamp, at + 2017));
        // Stamped between one and two seconds before the menu stopped the clock, it shows
        // nothing for as long as the page is up.
        let stamp = Cell::new(at);
        for _ in 0..600 {
            assert!(!caret_shows(&stamp, at + 1500));
        }
    }
}
