//! How the menus are drawn: a page's rows built from the parts `ui/shell_ctrls.cfg` names
//! (docs/43, "How a row is built"), and the loading screen.

use std::path::Path;

use anyhow::{Context, Result};

use super::credits;
use super::loading::Loading;
use super::{Bar, ENDING, Focus, ICON, Kind, PARTS, Part, RESOURCES, ROW_HEIGHT, Row, STUB, Screen, Shell};
use crate::cockpit::argb;
use crate::hud::{self, Batch, Blend, LAYOUT, Layer, Painter, Piece, Pin, Skin, Space};
use crate::text::{Align, GameFont, TextRun};

/// The parts' states: lit, as they are, and greyed out.
const LIT: usize = 0;
const PLAIN: usize = 1;
const GREY: usize = 2;
/// The words' colours in those states (`text_flash`).
const WORDS: [u32; 3] = [0xffff_ffff, 0xff64_ff64, 0xff64_6464];
const TITLE: u32 = WORDS[LIT];
/// A volume's bar, and how far it stays from the row's top and bottom (`0x10018599`).
const FILL: u32 = 0x8032_c832;
const FILL_INSET: f32 = 4.0;

/// Where a command's row is split for its key, how far from the split's and the lamp's edge the
/// words start, and the red of one that has none (`0x1001f782`, `0x1001f9b1`, `0x1001fad1`).
const KEY_SHARE: f32 = 0.65;
const KEY_INSET: f32 = 2.0;
const LOST: u32 = 0xffeb_3232;
/// How far under a page's icons its note is, the engine's own.
pub const NOTE_BELOW: f32 = 31.0;

const LAMP: [&str; 3] = ["lamp_highlight", "lamp_normal", "lamp_off"];
const LAMP_BARE: [&str; 3] = ["lamp1_highlight", "lamp1_normal", "lamp1_off"];
const TILE: [&str; 3] = ["tile_highlight", "tile", "tile_disabled"];
const TILE_BARE: [&str; 3] = ["tile_not_text_highlight", "tile_not_text", "tile_not_text_disabled"];
const STUBS: [&str; 3] = ["stub_on", "stub_normal", "stub_off"];
const ARROW_LEFT: [&str; 3] =
    ["arrow_left_on_selected", "arrow_left_off_active", "arrow_left_disable_active"];
const ARROW_RIGHT: [&str; 3] =
    ["arrow_right_on_selected", "arrow_right_off_active", "arrow_right_disable_active"];
const ICONS: [&str; 3] = ["_on_selected", "_off_active", "_disable_active"];

/// The loading screen (`0x10069c00`–`0x1006a1e3`): its words, its bar's blocks and frame, and
/// the list's first line, its place and what each line is darker by than the one before.
const LOADING_WORDS: u32 = 0xff64_ff64;
const LOADING_BLOCK: u32 = 0xff32_e132;
const LOADING_FRAME: u32 = 0xff32_ff32;
const BLOCKS: f32 = 8.0;
const LINES_AT: [f32; 2] = [5.0, 460.0];
const MOST_LINES: usize = 17;
const LINE_DARKER: u32 = 0x0002_0202;

/// The engine's own line in the corner: the end of its first line's top, and its colour.
const CORNER_AT: [f32; 2] = [590.0, 41.0];
const CORNER: u32 = 0xff46_a046;
/// The engine's own notice: the box's sides and foot, which are the background's screen's, how far
/// it stays from the page above it and its words from its edge, and the colours.
const NOTICE_X: [f32; 2] = [56.0, 586.0];
const NOTICE_FOOT: f32 = 438.0;
const NOTICE_GAP: f32 = 8.0;
const NOTICE_WORDS: u32 = 0xffff_dc8c;
const NOTICE_BOX: u32 = 0xd000_0000;

/// The font sizes `ui/menu_resources.cfg` has, by the screen they are for.
pub const FONT_SCREENS: [(u32, u32); 3] = [(640, 480), (800, 600), (1024, 768)];
/// The height the recording's menus were played at, with the largest font drawn as it is: on a
/// higher screen the words grow with the page.
const PLAYED_AT: f32 = 1440.0;

/// Where the 640 × 480 page goes on a screen: as large as fits and in the middle, or with
/// `stretch` over all of it as the game's does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub origin: [f32; 2],
    pub space: Space,
    pub screen: [f32; 2],
}

impl Fit {
    pub fn new(width: f32, height: f32, stretch: bool) -> Fit {
        let (w, h) = if stretch {
            (width, height)
        } else {
            let s = (width / LAYOUT[0]).min(height / LAYOUT[1]);
            (LAYOUT[0] * s, LAYOUT[1] * s)
        };
        let origin = [((width - w) / 2.0).round(), ((height - h) / 2.0).round()];
        Fit { origin, space: Space { width: w, height: h, stretch }, screen: [width, height] }
    }

    /// The page's point a screen pixel is at.
    pub fn layout(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        self.space.layout([x - self.origin[0], y - self.origin[1]], Pin::TOP_LEFT)
    }

    /// A page's point on the screen, in pixels and in normalised device coordinates.
    pub fn pixel(&self, at: [f32; 2]) -> [f32; 2] {
        let [x, y] = self.space.pixel(at, Pin::TOP_LEFT);
        [x + self.origin[0], y + self.origin[1]]
    }

    fn ndc(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [x / self.screen[0] * 2.0 - 1.0, 1.0 - y / self.screen[1] * 2.0]
    }

    /// Which of [`FONT_SCREENS`] the words come from, and the scale they are drawn at: the
    /// largest whose screen fits, as it is, as the game picks and draws them.
    pub fn font(&self) -> ((u32, u32), f32) {
        let height = self.space.height;
        let best = FONT_SCREENS.iter().rev().find(|f| f.1 as f32 <= height).copied();
        match best {
            Some(size @ (_, 768)) => (size, (height / PLAYED_AT).max(1.0)),
            Some(size) => (size, 1.0),
            None => (FONT_SCREENS[0], height / LAYOUT[1]),
        }
    }
}

/// The menus' parts and where the cursor's pictures are.
#[derive(Clone, Debug)]
pub struct Art {
    skin: Skin,
    pages: std::collections::BTreeMap<String, usize>,
}

impl Art {
    /// The menus' parts, and the pages they are cut from.
    pub fn open(game: &Path) -> Result<(Art, Vec<hud::Page>)> {
        let pages = hud::Pages::open_resources(game, RESOURCES, &["textures", "backgrounds"])?;
        let skin = Skin::open_files(game, &pages, &[PARTS])?;
        skin.get(TILE[PLAIN]).with_context(|| format!("{PARTS} has no {}", TILE[PLAIN]))?;
        Ok((Art { skin, pages: pages.names }, pages.pages))
    }
}

/// What a menu or the loading screen draws: its triangles, and its words in `MENU_FONT` and in
/// `GAME_FONT`.
#[derive(Clone, Debug, Default)]
pub struct Drawn {
    pub batches: Vec<Batch>,
    pub menu: Vec<TextRun>,
    pub game: Vec<TextRun>,
}

struct Pen<'a> {
    art: &'a Art,
    fit: Fit,
    painter: Painter,
    words: Vec<TextRun>,
    font: &'a GameFont,
    scale: f32,
}

/// A painter on the page with the screen black behind it.
fn painter(fit: &Fit) -> Painter {
    let mut painter = Painter::new(fit.space);
    painter.pin = Pin::TOP_LEFT;
    let ([x0, y0], [x1, y1]) = (fit.layout([0.0; 2]), fit.layout(fit.screen));
    painter.fill(Blend::Alpha, [x0, y0, x1 - x0, y1 - y0], [0.0, 0.0, 0.0, 1.0]);
    painter
}

/// What `painter` was given, moved to where the page is on the screen.
fn placed(painter: Painter, fit: &Fit) -> Vec<Batch> {
    let mut batches = painter.batches;
    for v in batches.iter_mut().flat_map(|b| &mut b.vertices) {
        v.position = [v.position[0] + fit.origin[0], v.position[1] + fit.origin[1]];
    }
    batches
}

impl Pen<'_> {
    /// `piece` from `x0` to `x1`, mirrored when that is to the left, and from `y0` to `y1`.
    ///
    /// The game's pieces are sampled from half a texel in to their far edge (`0x1008f830`), on
    /// a device whose pixels are sampled at their top left corners: the half pixel here is the
    /// difference.
    fn piece(&mut self, piece: Piece, [x0, y0, x1, y1]: [f32; 4]) {
        let [u, v, w, h] = piece.rect;
        let [sx, sy] = self.painter.space.scales();
        let (dx, dy) = (0.5 / sx, 0.5 / sy);
        let (u0, v0, u1, v1) = (u + 0.5, v + 0.5, u + w, v + h);
        self.painter.quad(
            Blend::Alpha,
            [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|[x, y]| [x + dx, y + dy]),
            [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
            Some(piece.page),
            [1.0; 4],
        );
    }

    /// The part of that name from `x0` to `x1` in the row at `y`.
    fn part(&mut self, name: &str, x0: f32, x1: f32, y: f32) {
        if let Some(piece) = self.art.skin.get(name) {
            self.piece(piece, [x0, y, x1, y + ROW_HEIGHT]);
        }
    }

    /// `name` and its mirror at the two ends of a row, the mirror a unit wider as the game's is.
    fn ends(&mut self, name: &str, [x0, x1]: [f32; 2], width: f32, y: f32) {
        self.part(name, x0, x0 + width, y);
        self.part(name, x1, x1 - width - 1.0, y);
    }

    /// `text` in the middle of the row at `y`.
    fn text(&mut self, text: &str, [x0, x1]: [f32; 2], y: f32, colour: u32) {
        self.text_at(text, (x0 + x1) / 2.0, Align::Centre, y, colour);
    }

    /// `text` in the row at `y`, its middle or its left end at `x`. A row puts its words down
    /// from its top by half the row's height less the font's, truncated, times the vertical
    /// scale and rounded, in the page's units (`iron3d.dll:0x10015eb9`–`0x10015ee5`, and the same
    /// in the other rows' draws, docs/12, "Where a caller puts the next line"): the height its
    /// slot `+0x0c` answers, in the font's own pixels. On a 640 × 480 screen that is the cell's
    /// middle; on the others it is up to 2.4 pixels above it. Where the words are drawn at a
    /// scale of their own, smaller than the smallest font or growing with the page above 1440
    /// pixels high (docs/43, "The video options"), sizes the game draws no font at, their cell
    /// keeps the row's middle.
    fn text_at(&mut self, text: &str, x: f32, align: Align, y: f32, colour: u32) {
        let [_, sy] = self.fit.space.scales();
        let down = if self.scale == 1.0 {
            (sy * ((ROW_HEIGHT - self.font.height()) / 2.0).trunc()).round()
        } else {
            (ROW_HEIGHT - (self.font.height() + 1.0) * self.scale / sy) / 2.0
        };
        let [x, top] = self.fit.pixel([x, y + down]);
        self.words.push(TextRun {
            colour: argb(colour),
            scale: self.scale,
            align,
            ..TextRun::new(text, self.fit.ndc([x.round(), top.round()]))
        });
    }

    fn background(&mut self, name: &str) {
        // Four quarters, each a whole page of 256 × 256 pressed into 256 × 240, and a side page
        // whose left half goes beside the upper two and its right half beside the lower
        // (`0x10027db0`).
        const WHOLE: [f32; 4] = [0.0, 0.0, 256.0, 256.0];
        let quarters = [
            ("lu", WHOLE, [0.0, 0.0, 256.0, 240.0]),
            ("ru", WHOLE, [256.0, 0.0, 512.0, 240.0]),
            ("ld", WHOLE, [0.0, 240.0, 256.0, 480.0]),
            ("rd", WHOLE, [256.0, 240.0, 512.0, 480.0]),
            ("side", [0.0, 0.0, 128.0, 256.0], [512.0, 0.0, 640.0, 240.0]),
            ("side", [128.0, 0.0, 128.0, 256.0], [512.0, 240.0, 640.0, 480.0]),
        ];
        for (part, rect, at) in quarters {
            if let Some(&page) = self.art.pages.get(&format!("{name}_{part}")) {
                self.piece(Piece { page: page as u16, rect, turns: 0 }, at);
            }
        }
    }

    /// The credits' rows from the page's top (`0x10021f80`).
    fn credits(&mut self, shell: &Shell) {
        let [x0, x1] = credits::SIDES.map(|x| self.fit.pixel([x, 0.0])[0].round());
        let top = self.fit.pixel([0.0, credits::TOP])[1].round();
        for (row, y) in shell.credits.shown() {
            let x = match row.align {
                Align::Left => x0,
                Align::Centre => ((x0 + x1) / 2.0).floor(),
                Align::Right => x1,
            };
            self.words.push(TextRun {
                colour: argb(row.colour),
                scale: self.scale,
                align: row.align,
                ..TextRun::new(&row.text, self.fit.ndc([x, (top + y as f32 * self.scale).round()]))
            });
        }
    }

    /// The two strips the credits' rows come out from under and go under, over them: each a page
    /// with its left half above its right one (`0x10010cc2`–`0x10010d53`).
    fn strips(&mut self) {
        for (part, y) in [("uu", 0.0), ("dd", 360.0)] {
            let Some(&page) = self.art.pages.get(&format!("Crdt_{part}")) else { continue };
            for n in [0.0, 1.0] {
                let rect = [0.0, 128.0 * n, 256.0, 128.0];
                self.piece(
                    Piece { page: page as u16, rect, turns: 0 },
                    [256.0 * n, y, 256.0 * (n + 1.0), y + 120.0],
                );
            }
        }
    }

    fn row(&mut self, row: &Row, x: [f32; 2], focus: Option<Part>, shell: &Shell) {
        let [x0, x1] = x;
        let y = row.y;
        let state = match (row.enabled, focus) {
            (false, _) => GREY,
            (true, Some(_)) => LIT,
            (true, None) => PLAIN,
        };
        let inner = [x0 + ENDING, x1 - ENDING];
        // The arrows' or the light's outer edges, and the tile between the stubs beside them.
        let icons = [inner[0], inner[1] - ICON - 1.0];
        let stubs = [inner[0] + ICON - 1.0, inner[1] - ICON];
        let tile = [stubs[0] + STUB - 1.0, stubs[1] - STUB];
        match &row.kind {
            Kind::Button => {
                // A button's lamps flash while the cursor is on it; the words stay lit.
                let lamps = if state == LIT && shell.dim(super::FLASH_MS) { PLAIN } else { state };
                self.ends(LAMP[lamps], x, ENDING, y);
                self.part(TILE[lamps], inner[0], inner[1], y);
            }
            Kind::Pick { left, right } | Kind::Level { left, right, .. } => {
                self.ends(LAMP_BARE[state], x, ENDING, y);
                let half = shell.dim(super::FLASH_MS / 2.0);
                let held = shell.pressed.is_some();
                let lit = |on: bool| if on { LIT } else { PLAIN };
                let [mut l, mut r] = match focus {
                    // With the cursor between them the arrows flash in turn; the one it is on is
                    // lit, and flashes twice as fast while it is held (`0x1001831e`–`0x10018361`).
                    Some(Part::Middle) => {
                        let dim = shell.dim(super::FLASH_MS);
                        [lit(dim), lit(!dim)]
                    }
                    Some(Part::Left) => [lit(!(held && half)), PLAIN],
                    Some(Part::Right) => [PLAIN, lit(!(held && half))],
                    Some(Part::Tab(_)) | None => [PLAIN; 2],
                };
                if left.is_none() {
                    l = GREY;
                }
                if right.is_none() {
                    r = GREY;
                }
                self.part(ARROW_LEFT[l], icons[0], icons[0] + ICON, y);
                self.part(ARROW_RIGHT[r], icons[1], icons[1] + ICON + 1.0, y);
                self.stubs(state, stubs, y);
                self.part(TILE[state], tile[0], tile[1], y);
                if let Kind::Level { share, .. } = row.kind {
                    let width = (share * (tile[1] - tile[0])).trunc();
                    let fill = [tile[0], y + FILL_INSET, width, ROW_HEIGHT - 2.0 * FILL_INSET];
                    self.painter.fill(Blend::Alpha, fill, argb(FILL));
                }
            }
            Kind::Check { on } => {
                self.ends(LAMP_BARE[state], x, ENDING, y);
                let dim = state == LIT && shell.dim(super::FLASH_MS);
                let light = match (row.enabled, on, dim) {
                    (false, ..) => "light_neytral",
                    (true, true, false) => "green_light_on",
                    (true, true, true) => "green_light_normal",
                    (true, false, false) => "red_light_normal",
                    (true, false, true) => "red_light_on",
                };
                self.part(light, icons[0], icons[0] + ICON, y);
                self.part(TILE_BARE[state], inner[1], icons[1], y);
                self.stubs(state, stubs, y);
                self.part(TILE[state], tile[0], tile[1], y);
            }
            Kind::Key { key, lost, asked } => {
                // Its lamps flash under the cursor as a button's do, and the whole row while the
                // key is waited for (`0x1001f660`).
                let dim = state == LIT && shell.dim(super::FLASH_MS);
                let waits = shell.flash(super::FLASH_MS / 2.0);
                let state = match asked {
                    true if waits => LIT,
                    true => PLAIN,
                    false => state,
                };
                let lamps = if dim && !asked { PLAIN } else { state };
                self.ends(LAMP[lamps], x, ENDING, y);
                let split = x0 + (KEY_SHARE * (x1 - x0)).trunc();
                self.part(TILE[lamps], inner[0], split - STUB, y);
                self.part(TILE[lamps], split + STUB, inner[1], y);
                self.part(STUBS[lamps], split, split - STUB - 1.0, y);
                self.part(STUBS[lamps], split, split + STUB, y);
                self.text_at(&row.text, inner[0] + KEY_INSET, Align::Left, y, WORDS[state]);
                let colour = if *lost { LOST } else { WORDS[state] };
                self.text_at(key, split + STUB + KEY_INSET, Align::Left, y, colour);
                return;
            }
            // The title is drawn with them ([`Pen::title`]).
            Kind::Tabs(_) => return,
        }
        self.text(&row.text, x, y, WORDS[state]);
    }

    /// The page's title, with the icons that pick a set of commands at its right end if it has
    /// them (`0x1001e8d0`).
    fn title(&mut self, page: &super::Page, focus: Option<Focus>, shell: &Shell) {
        let ([x0, x1], y) = (page.x, page.title_y);
        let tabs = page.rows.iter().find_map(|r| match &r.kind {
            Kind::Tabs(tabs) => Some(tabs),
            _ => None,
        });
        let Some(tabs) = tabs else {
            self.ends("title_ending_on", page.x, ENDING, y);
            self.part(TILE[LIT], x0 + ENDING, x1 - ENDING, y);
            return self.text(&page.title, page.x, y, TITLE);
        };
        self.part("title_ending_on", x0, x0 + ENDING, y);
        self.part("title_not_text_ending_on", x1, x1 - ENDING - 1.0, y);
        for (n, tab) in tabs.iter().enumerate() {
            let here = matches!(focus, Some(Focus::Row(_, Part::Tab(at))) if at == n);
            let state = match (here, tab.alert) {
                (true, _) => "selected",
                (false, true) => "alert",
                (false, false) => "active",
            };
            let on = if tab.on || here && shell.dim(super::FLASH_MS) { "on" } else { "off" };
            let x = page.tab_x(tabs.len(), n);
            // Two of them are 78 wide by the file, and the icon 34 of that as the others are.
            if let Some(mut piece) = self.art.skin.get(&format!("{}_{on}_{state}", tab.name)) {
                piece.rect[2] = piece.rect[2].min(ICON);
                self.piece(piece, [x, y, x + ICON, y + ROW_HEIGHT]);
            }
        }
        let end = page.tab_x(tabs.len(), 0);
        self.part(STUBS[LIT], end, end - STUB - 1.0, y);
        self.part(TILE[LIT], x0 + ENDING, end - STUB, y);
        self.text(&page.title, [x0 + ENDING, end - STUB], y, TITLE);
    }

    fn stubs(&mut self, state: usize, [left, right]: [f32; 2], y: f32) {
        self.part(STUBS[state], left, left + STUB, y);
        self.part(STUBS[state], right, right - STUB - 1.0, y);
    }

    /// The icons' row: its ends, the icons from each, and the blank between them.
    fn bar(&mut self, bar: &Bar, page: &super::Page, focus: Option<Focus>, shell: &Shell) {
        let y = bar.y;
        self.ends("title_not_text_ending_off", page.x, ENDING, y);
        let from = page.icon_x(false, bar.left.len());
        let to = page.icon_x(true, bar.right.len()) + ICON;
        self.part(TILE_BARE[PLAIN], from, to, y);
        for (right, icons) in [(false, &bar.left), (true, &bar.right)] {
            for (n, icon) in icons.iter().enumerate() {
                let on = focus == Some(Focus::Icon(right, n));
                let state = match (&icon.act, on) {
                    (None, _) => GREY,
                    (Some(_), true) if !shell.dim(super::FLASH_MS) => LIT,
                    _ => PLAIN,
                };
                let x = page.icon_x(right, n);
                self.part(&format!("{}{}", icon.name, ICONS[state]), x, x + ICON, y);
            }
        }
    }
}

/// The menus this frame, `font` being `MENU_FONT` in the size [`Fit::font`] picks, and the
/// cursor's point on the page if it is on the screen.
pub fn shell(shell: &Shell, art: &Art, font: &GameFont, fit: Fit, cursor: Option<[f32; 2]>) -> Drawn {
    let page = shell.page();
    let scale = fit.font().1;
    let mut pen = Pen { art, fit, painter: painter(&fit), words: Vec::new(), font, scale };
    pen.background(page.background);
    let credits = shell.screen() == Screen::Credits;
    if credits {
        pen.credits(shell);
    } else {
        pen.title(&page, shell.focus(), shell);
    }
    for (n, row) in page.rows.iter().enumerate() {
        let focus = match shell.focus() {
            Some(Focus::Row(at, part)) if at == n => Some(part),
            _ => None,
        };
        pen.row(row, page.x, focus, shell);
    }
    if let Some(bar) = &page.bar {
        pen.bar(bar, &page, shell.focus(), shell);
        if let Some(note) = shell.note() {
            pen.text(&note, page.x, bar.y + NOTE_BELOW, TITLE);
        }
    }
    // The wipe is over the words, and the cursor over the wipe.
    pen.painter.layer = Layer::OverText;
    if credits {
        pen.strips();
    }
    let mut painter = pen.painter;
    let ([x0, y0], [x1, y1]) = (fit.layout([0.0; 2]), fit.layout(fit.screen));
    for ([left, top, right, bottom], alphas) in shell.patches() {
        let (x, y) = (|t: f32| x0 + t * (x1 - x0), |t: f32| y0 + t * (y1 - y0));
        painter.shaded(
            Blend::Alpha,
            [[x(left), y(top)], [x(right), y(top)], [x(right), y(bottom)], [x(left), y(bottom)]],
            alphas.map(|a| [0.0, 0.0, 0.0, a]),
        );
    }
    if let (Some(at), Some((offset, hot)), Some(&new_ui)) = (
        cursor.filter(|_| !credits),
        crate::pick::cursor_object(crate::pick::ARROW),
        art.pages.get("new_ui1"),
    ) {
        let side = crate::pick::CURSOR_SIDE;
        let phase = ((shell.now / crate::pick::CURSOR_PHASE_MS).floor() as i64).rem_euclid(4) as f32;
        let rect = [offset[0] + side * phase, offset[1], side, side];
        let at = [at[0] - hot[0], at[1] - hot[1]];
        let mut pen = Pen { art, fit, painter, words: Vec::new(), font, scale };
        pen.piece(Piece { page: new_ui as u16, rect, turns: 0 }, [at[0], at[1], at[0] + side, at[1] + side]);
        painter = pen.painter;
    }
    Drawn { batches: placed(painter, &fit), menu: pen.words, game: Vec::new() }
}

/// A line of the engine's own in `GAME_FONT`, which no page of the game's has: in the top right of
/// the background's screen, above every page's title and clear of its art.
pub fn corner(text: &str, fit: Fit) -> TextRun {
    let [x, y] = fit.pixel(CORNER_AT);
    TextRun {
        colour: argb(CORNER),
        scale: fit.font().1,
        align: Align::Right,
        ..TextRun::new(text, fit.ndc([x.round(), y.round()]))
    }
}

/// What the engine has to tell the player, in `font`, which is `GAME_FONT` in the size [`Fit::font`]
/// picks: a box at the foot of the background's screen, under the rows of every page and the note
/// under its icons, with as many lines as there is room for.
pub fn notice(text: &str, page: &super::Page, font: &GameFont, fit: Fit) -> Drawn {
    let scale = fit.font().1;
    let [sx, sy] = fit.space.scales();
    let [x0, x1] = NOTICE_X;
    let under = page.bar.iter().map(|b| b.y + NOTE_BELOW);
    let last = page.rows.iter().map(|r| r.y).chain(under).fold(page.title_y, f32::max);
    let top = last + ROW_HEIGHT + NOTICE_GAP;
    let wrap = Some((x1 - x0 - 2.0 * NOTICE_GAP) * sx);
    let mut lines = font.lines(&TextRun { wrap, scale, ..TextRun::new(text, [0.0; 2]) });
    let step = font.line_height * scale / sy;
    let room = ((NOTICE_FOOT - top - 2.0 * NOTICE_GAP) / step).floor().max(1.0);
    lines.truncate(room as usize);
    let height = lines.len() as f32 * step + 2.0 * NOTICE_GAP;
    let y0 = NOTICE_FOOT - height;
    let mut painter = Painter::new(fit.space);
    painter.pin = Pin::TOP_LEFT;
    painter.fill(Blend::Alpha, [x0, y0, x1 - x0, height], argb(NOTICE_BOX));
    for edge in [[x0, y0, x1 - x0, 1.0], [x0, NOTICE_FOOT - 1.0, x1 - x0, 1.0]] {
        painter.fill(Blend::Alpha, edge, argb(CORNER));
    }
    let [x, y] = fit.pixel([x0 + NOTICE_GAP, y0 + NOTICE_GAP]);
    let words = TextRun {
        colour: argb(NOTICE_WORDS),
        scale,
        ..TextRun::new(lines.join("\n"), fit.ndc([x.round(), y.round()]))
    };
    Drawn { batches: placed(painter, &fit), menu: Vec::new(), game: vec![words] }
}

/// The loading screen, `menu` and `game` being `MENU_FONT` and `GAME_FONT` in the size
/// [`Fit::font`] picks.
pub fn loading(loading: &Loading, menu: &GameFont, game: &GameFont, fit: Fit) -> Drawn {
    let scale = fit.font().1;
    let mut painter = painter(&fit);
    let [sx, sy] = fit.space.scales();
    // In pixels of the page from here: a flat box, or a line of text's top left.
    let mut fill = |x0: f32, y0: f32, x1: f32, y1: f32, colour: u32| {
        painter.fill(Blend::Alpha, [x0 / sx, y0 / sy, (x1 - x0) / sx, (y1 - y0) / sy], argb(colour));
    };
    let run = |text: &str, [x, y]: [f32; 2], colour: u32| TextRun {
        colour: argb(colour),
        scale,
        ..TextRun::new(text, fit.ndc([(x + fit.origin[0]).round(), (y + fit.origin[1]).round()]))
    };
    let (width, height) = (fit.space.width, fit.space.height);
    // The bar is as wide as its words and 8 more, rounded up past a multiple of 8 so that its
    // eight blocks are whole.
    let words = menu.advance(&loading.title);
    let block = ((words + BLOCKS) / BLOCKS).floor() + 1.0;
    let wide = block * BLOCKS * scale;
    let (left, top) = (((width - wide) / 2.0).round(), (height / 2.0).round());
    let bottom = top + (height / 30.0).round();
    let reach = left + wide * loading.share.clamp(0.0, 1.0);
    let mut x = left;
    while x + 0.5 < reach {
        fill(x, top, x + (block - 2.0) * scale, bottom, LOADING_BLOCK);
        x += block * scale;
    }
    let (gap, line) = (3.0 * scale, scale.round().max(1.0));
    let (x0, y0, x1, y1) = (left - gap, top - gap, left + wide + gap - scale, bottom + gap - scale);
    fill(x0, y0, x1, y0 + line, LOADING_FRAME);
    fill(x0, y1 - line, x1, y1, LOADING_FRAME);
    fill(x0, y0, x0 + line, y1, LOADING_FRAME);
    fill(x1 - line, y0, x1, y1, LOADING_FRAME);
    let title_at = [(width - words * scale) / 2.0, top - (menu.height() + 7.0) * scale];
    let title = run(&loading.title, title_at, LOADING_WORDS);
    // The last lines, one under another to the list's foot, each a little darker.
    let step = ((game.height() + 2.0) * scale / sy).round();
    let shown = &loading.lines[loading.lines.len().saturating_sub(MOST_LINES)..];
    let first = LINES_AT[1] - step * shown.len() as f32;
    let lines = shown
        .iter()
        .enumerate()
        .map(|(n, text)| {
            let at = [LINES_AT[0] * sx, (first + step * n as f32) * sy];
            run(text, at, LOADING_WORDS - LINE_DARKER * n as u32)
        })
        .collect();
    Drawn { batches: placed(painter, &fit), menu: vec![title], game: lines }
}
