//! The cockpit HUD as `iron3d.dll` draws it on its 640 × 480 layout: the weapons list at the
//! top right, the message box at the top, and the target and own-unit panels in the bottom
//! corners. Each frame gives the HUD's art as painter batches, its `GAME_FONT` text, and the
//! views of units its panels hold. See `docs/35-hud/`.

pub mod commander;
pub mod designer;
pub mod escape;
pub mod factory;
pub mod game_menu;
pub mod help;
pub mod map;
pub mod markers;
pub mod messages;
pub mod objectives;
pub mod panels;
pub mod radar;
pub mod research;
pub mod tooltip;
pub mod weapons;
pub mod wingmen;

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;
use glam::Mat4;

use crate::hud::{Batch, Layer, Pages, Painter, Pin, Skin, Space};
use crate::play::Play;
use crate::text::{GameFont, TextRun};

/// A colour as the game gives one, `0xAARRGGBB`, as RGBA.
pub fn argb(c: u32) -> [f32; 4] {
    let byte = |s: u32| ((c >> s) & 0xFF) as f32 / 255.0;
    [byte(16), byte(8), byte(0), byte(24)]
}

pub const WHITE: u32 = 0xffff_ffff;

/// What a widget draws into: the painter, and the text it lays out in `GAME_FONT` and in
/// `MENU_FONT`.
pub struct Ink<'a> {
    pub painter: Painter,
    pub text: Vec<TextRun>,
    pub font: &'a GameFont,
    pub menu_runs: Vec<TextRun>,
    pub menu: &'a GameFont,
    /// How many runs of `text` and of `menu_runs` lie under [`Layer::OverWords`].
    pub under: [usize; 2],
}

impl Ink<'_> {
    /// From here on what is drawn goes over every word laid so far, and its own words over it.
    /// The game draws the interface in one order, words and pieces alike; the renderer lays the
    /// words after the pieces, but for this one step, which the satellite map and all that comes
    /// after it take over the panels.
    pub fn over_words(&mut self) {
        self.painter.layer = Layer::OverWords;
        self.under = [self.text.len(), self.menu_runs.len()];
    }

    /// `text` with its top left at the layout's `at`, under the painter's pin.
    pub fn text(&mut self, text: &str, at: [f32; 2], colour: u32) {
        let space = self.painter.space;
        self.text.push(TextRun {
            colour: argb(colour),
            scale: space.scale(),
            ..TextRun::new(text, space.ndc(at, self.painter.pin))
        });
    }

    /// `text` as [`Ink::text`] has it, its colour running down each glyph from the first of
    /// `colours` through the second, halfway, to the third at its foot.
    pub fn text_shaded(&mut self, text: &str, at: [f32; 2], colours: [u32; 3]) {
        self.text(text, at, colours[0]);
        if let Some(run) = self.text.last_mut() {
            run.shaded = Some([argb(colours[1]), argb(colours[2])]);
        }
    }

    /// `text` in `MENU_FONT` with its top left at the layout's `at`, under the painter's pin.
    pub fn menu_text(&mut self, text: &str, at: [f32; 2], colour: u32) {
        let space = self.painter.space;
        self.menu_runs.push(TextRun {
            colour: argb(colour),
            scale: space.scale(),
            ..TextRun::new(text, space.ndc(at, self.painter.pin))
        });
    }

    /// `text` in a compound piece's **text box** `width` wide from `x`, as the text box primitive
    /// (`iron3d.dll:0x10099f60`) puts it: [`box_left`].
    pub fn boxed(&mut self, text: &str, x: f32, width: f32, y: f32, colour: u32) {
        let left = box_left(x, width, self.font.advance(text));
        self.text(text, [left, y], colour);
    }

    /// `text` in a compound piece's **bar** `width` wide from `x`, as the bar primitive
    /// (`iron3d.dll:0x1009a380`) puts it: [`bar_left`].
    pub fn barred(&mut self, text: &str, x: f32, width: f32, y: f32, colour: u32) {
        let left = bar_left(x, width, self.font.advance(text));
        self.text(text, [left, y], colour);
    }

    /// `text` centred across `width` from `x` by the code that draws it itself, the gauges', the
    /// panels' and the designer's prompts': [`rounded_left`].
    pub fn centred(&mut self, text: &str, x: f32, width: f32, y: f32, colour: u32) {
        let left = rounded_left(x, width, self.font.advance(text));
        self.text(text, [left, y], colour);
    }

    /// `GAME_FONT`'s line step on the layout: its height, as the font's slot `+0x0c` answers
    /// it, and 2, rounded (`0x1007ff32`–`0x1007ff54`): one more than the glyph cell.
    pub fn line_step(&self) -> f32 {
        (self.font.height() + 2.0).round()
    }

    /// How far down a compound piece `tall` high its words start, as the two pen primitives
    /// that put words in one place them: the text box (`iron3d.dll:0x1009a02e`–`0x1009a0b0`)
    /// and the bar (`0x1009a452`–`0x1009a4cb`) take half of the piece's height less the font's
    /// height — slot `+0x0c`'s answer, one less than the cell — truncated, times the vertical
    /// scale and rounded. On the 19-high pieces of `ui/compaund.cfg` that is 6 at each screen
    /// size the game has a font for: (19 − 7) ÷ 2 on `gf_640`, and 5 × 1.25 and 4 × 1.6
    /// rounded on `gf_800` and `gf_1024` (docs/12, "Where a caller puts the next line").
    pub fn piece_down(&self, tall: f32) -> f32 {
        ((tall - self.font.height()) / 2.0).trunc()
    }
}

/// Where the **text box** primitive puts words `words` wide in a box `width` wide from `x`: half
/// of the box less the words, the words taken over the horizontal scale, rounded by `fistp` to
/// the nearest and a half to even, and added to the pen (`iron3d.dll:0x1009a06c`–`0x1009a08b`).
/// The weapons list's key and rounds, the wingman lines' and order rows' numbers, the resource
/// rows' values, the page header, the order menu's strip, the satellite map's title, the help
/// screen's tabs and the game menu's title, slots and buttons go through it (docs/12, "Where a
/// line stands in a row").
pub fn box_left(x: f32, width: f32, words: f32) -> f32 {
    x + ((width - words) * 0.5).round_ties_even()
}

/// Where the **bar** primitive puts words `words` wide in a bar `width` wide from `x`: the bar's
/// width times the scale, rounded, less the words, halved by a signed shift after `cdq`, which
/// truncates toward zero, over the scale and rounded, which at the layout's scale of 1 leaves it
/// whole (`iron3d.dll:0x1009a491`–`0x1009a4ae`, `0x1009a5f7`–`0x1009a608`). So words wider than
/// the bar stand half the excess left of it, rounded toward the bar. The weapons list's names, the
/// wingman lines' names and their orders, the resource rows' labels, the factory panel's progress,
/// the research rows, the commander's unit, building and order rows and the line under its map go
/// through it.
pub fn bar_left(x: f32, width: f32, words: f32) -> f32 {
    x + ((width - words) * 0.5).trunc()
}

/// Where the code that centres its own words puts them: the whole place, x and half of the room
/// less the words, rounded by `fistp` to the nearest and a half to even. The altitude and speed
/// gauges (`0x1003f787`–`0x1003f799`, `0x1003fa19`–`0x1003fa2b`), the radar's range figure
/// (`0x100406b4`–`0x100406c6`), the panels' name, status and range (`0x100423a5`–`0x100423b5`,
/// `0x1004247c`–`0x1004248c`, `0x10042638`–`0x1004264a`) and the designer's prompts, 320 less half
/// the words rounded (`0x1004fd80`, `0x1004ff1c`, `0x100500bd`, `0x10050310`). Where `x` is even,
/// as at all but the range figure's 303, that is [`box_left`]'s place.
pub fn rounded_left(x: f32, width: f32, words: f32) -> f32 {
    (x + (width - words) * 0.5).round_ties_even()
}

/// What the cockpit draws this frame.
#[derive(Clone, Debug, Default)]
pub struct Drawn {
    pub batches: Vec<Batch>,
    /// In `GAME_FONT`, and in `MENU_FONT`.
    pub text: Vec<TextRun>,
    pub menu_text: Vec<TextRun>,
    /// How many of `text` and of `menu_text`, from their starts, [`Layer::OverWords`] covers.
    pub under: [usize; 2],
    pub views: Vec<panels::UnitView>,
    /// The designer's and the factory screen's model views.
    pub previews: Vec<designer::Preview>,
    /// The names of `ui/game_resources.cfg`'s voices to queue, and of its sounds to play now.
    pub voices: Vec<&'static str>,
    pub sounds: Vec<&'static str>,
}

/// The cockpit's art, words and what it keeps from frame to frame.
#[derive(Clone)]
pub struct Cockpit {
    pub skin: Skin,
    pub strings: BTreeMap<u32, String>,
    /// The first key of each command that has one, as the game calls it.
    keys: BTreeMap<&'static str, String>,
    pub messages: messages::MessageBox,
    pub help: help::Help,
    pub weapons: weapons::Latches,
    pub panels: panels::Panels,
    /// The `textures` resource's pages by name.
    pub pages: BTreeMap<String, u16>,
    /// The map's water level, which the altitude is measured from.
    pub water_level: f32,
    /// When the radar's sweep ring last started.
    pub ring_since_ms: f64,
    pub objectives: objectives::Screen,
    pub map: map::SatelliteMap,
    pub factory: factory::Screen,
    pub designer: designer::Screen,
    /// The commander panel of command mode.
    pub commander: commander::Panel,
    /// Each part's code in the player clan's research tree, by lower-case record name.
    pub gun_codes: BTreeMap<String, String>,
    /// The tooltip manager (`0x1009bbc0`).
    pub tip: tooltip::Tip,
    /// Whether the system's cursor is used, the display's slot 12: `Iron_3D.ini`'s
    /// `[CS] FORCE_SOFTWARE_CURSOR` read as 0, on a device that renders in a window (docs/42,
    /// "The cursor shows a state").
    pub system_cursor: bool,
    /// The game menu's save page, while it is up.
    pub saves: Option<game_menu::Page>,
    /// The real time in ms, which the carets blink by.
    pub clock_ms: f64,
}

/// Each part's code in the player clan's research tree, by lower-case part name: `IResearch`
/// slot 2 finds the first `TRFB` entry whose part name matches, case folded
/// (`MisLoad.dll:0x10002a40`), and slot 13 gives its item's short code (`0x10002e70`). No part
/// name is listed twice in any of the 29 shipped trees.
pub fn gun_codes(game: &Path, play: &Play) -> BTreeMap<String, String> {
    let tree =
        usize::try_from(play.player_clan).ok().and_then(|c| play.clans.get(c)).map(|c| c.behaviour.clone());
    let Some(tree) = tree.filter(|t| !t.is_empty()) else { return BTreeMap::new() };
    let Some(data) = parkan_formats::gamedir::resolve(game, &tree).and_then(|p| std::fs::read(p).ok()) else {
        return BTreeMap::new();
    };
    let Ok(tree) = parkan_formats::research::parse(&data, &tree) else { return BTreeMap::new() };
    let mut codes = BTreeMap::new();
    for (part, &item) in tree.part_ids.iter().zip(&tree.part_items) {
        if let Some(it) = tree.items.get(item) {
            codes.entry(part.to_ascii_lowercase()).or_insert_with(|| it.code.clone());
        }
    }
    codes
}

impl Cockpit {
    /// The skin from `pages`, the game's strings, and each unit of `play` named.
    pub fn open(game: &Path, pages: &Pages, play: &Play) -> Result<Cockpit> {
        let strings = crate::resources::game_strings(game).unwrap_or_default();
        let panels = panels::Panels::new(play, &strings);
        let words = crate::keys::words::Words::open(game);
        let key = |c: &crate::keys::Command| Some((c.name, words.key_of(&play.assembly.keys, c.name)?));
        let mut help = help::Help::default();
        let string = |id: u32, own: &str| strings.get(&id).map_or(own, String::as_str).to_owned();
        help.set_keys(&play.assembly.keys, &words, string);
        Ok(Cockpit {
            help,
            skin: Skin::open(game, pages)?,
            strings,
            keys: crate::keys::COMMANDS.iter().filter_map(key).collect(),
            messages: messages::MessageBox::default(),
            weapons: weapons::Latches::default(),
            panels,
            pages: pages.names.iter().map(|(k, &v)| (k.clone(), v as u16)).collect(),
            water_level: play.ground.water_level(),
            ring_since_ms: 0.0,
            objectives: objectives::Screen::default(),
            factory: factory::Screen::default(),
            designer: designer::Screen::default(),
            commander: commander::Panel::default(),
            gun_codes: gun_codes(game, play),
            tip: tooltip::Tip::default(),
            system_cursor: !crate::settings::software_cursor(game),
            saves: None,
            clock_ms: 0.0,
            map: map::SatelliteMap::new(
                crate::settings::value(game, "CS", "MAP_ALPHA").and_then(|v| v.parse().ok()),
            ),
        })
    }

    pub fn string(&self, id: u32) -> &str {
        self.strings.get(&id).map_or("", String::as_str)
    }

    /// The game says `text`: the box at the top has it, and the help screen's history.
    ///
    /// A message heard before is a record of two texts (`iron3d.dll:0x10095347`-`0x10095447`):
    /// 6170 as it stands, the box's lines, and 6223 put through `sprintf` with the name of the
    /// key bound to 749 (`0x1009541e`), which the box takes as its footer (`0x1007fb24`). It is
    /// filed for the box alone: the help screen's history is given a line only for a message's
    /// first time (`0x10095559`, `0x1007f314`).
    pub fn say(&mut self, sender: crate::progress::Sender, text: String, now_ms: f64) {
        if text == self.string(crate::progress::STRING_IN_HISTORY) {
            let footer = self
                .key_of(parkan_formats::controls::CMD_HELP)
                .map(|key| self.string(messages::STRING_SEE_IT).replace("%s", key))
                .unwrap_or_default();
            self.messages.show_with_footer(sender, text, footer, now_ms);
            return;
        }
        self.remember(sender, &text);
        self.messages.show(sender, text, now_ms);
    }

    /// `text`, as [`Self::say`] has put it, goes into the help screen's history alone: what a save
    /// kept of it.
    pub fn remember(&mut self, sender: crate::progress::Sender, text: &str) {
        let count = self.strings.get(&6168).map_or("Message %d", String::as_str);
        let from = self.strings.get(&sender.header()).map_or("", String::as_str);
        self.help.add(count, from, sender, text);
    }

    /// The key `command` has, as the game calls it.
    pub fn key_of(&self, command: &str) -> Option<&str> {
        self.keys.get(command).map(String::as_str)
    }

    /// The cursor on the layout pinned by `pin`, while it is over the window.
    pub fn cursor_at(&self, space: Space, pin: Pin) -> Option<[f32; 2]> {
        self.commander.cursor.map(|c| space.layout(space.pixel(c, Pin::TOP_LEFT), pin))
    }

    /// The tooltip for this frame, drawn in `font`, `TOOL_FONT`, at `clock_ms` of real time:
    /// the timer runs after the interface pass unless the objectives screen is up
    /// (`0x10060c7e`), and gives the text last handed once the cursor has rested
    /// ([`tooltip::Tip::tick`]). Its box in [`crate::hud::Layer::Tip`], and its text.
    pub fn tooltip(&mut self, space: Space, font: &GameFont, clock_ms: f64) -> (Vec<Batch>, Vec<TextRun>) {
        let none = (Vec::new(), Vec::new());
        if self.objectives.up {
            return none;
        }
        let Some(cursor) = self.commander.cursor else { return none };
        let Some(string) = self.tip.tick(space.pixel(cursor, Pin::TOP_LEFT), clock_ms) else { return none };
        let text = self.string(string).to_owned();
        let below = if self.system_cursor { tooltip::BELOW_SYSTEM_CURSOR } else { tooltip::BELOW };
        let (batches, run) = tooltip::draw(space, cursor, &text, font, below);
        (batches, vec![run])
    }

    /// What the screens keep current every frame before they draw (`0x1008d5f0`): in command
    /// mode the column's update and the units the unit box shows rated.
    pub fn update(&mut self, play: &mut Play, now_ms: f64) {
        let command = play.mode().commands();
        // Entering command mode turns the panel to page 0 (`0x10063ca0`). The game menu over a
        // command view leaves its page as it was (`0x10064650`, `0x10064730`).
        if play.mode() != crate::play::Mode::GameMenu {
            if command && !self.commander.entered {
                self.commander.page = 0;
            }
            self.commander.entered = command;
            // A factory panel that opens, from its pod or on page 5, or turns to another plant,
            // shows the unit in production. The designer drawn over the screen keeps it open, so
            // a design accepted there stays shown.
            let open = factory::open(play, self.commander.page);
            if open != self.factory.open
                && let Some(t) = open
            {
                play.show_production(t);
            }
            self.factory.open = open;
        }
        let open =
            self.commander.page == 5 && (command || matches!(play.mode(), crate::play::Mode::Factory(_)));
        let (at_work, free) = (play.factory_at_work(), play.free_minds(play.player_clan));
        if self.commander.mind_voice.pass(now_ms, open, at_work, free, command) {
            play.say_sound(commander::VOICE_NO_CPU, true);
        }
        if command {
            self.commander.update(play, now_ms);
            let shown = play.selected_units();
            play.rate_units(&shown);
        }
        // The research panel, on page 4 or on a research centre's screen.
        let research = match play.mode() {
            crate::play::Mode::Factory(t) => {
                play.units.get(t).is_some_and(|u| u.type_word == crate::selection::RESEARCH_CENTRE)
            }
            _ => command && self.commander.page == 4,
        };
        self.commander.research.update(play, research);
    }

    /// The HUD for `play` on `space` at its hero's clock, `view_proj` its main camera, laid
    /// out in `font` (`GAME_FONT`) and `menu` (`MENU_FONT`). While the objectives screen is up
    /// it alone is drawn (`0x1008d3ac`); otherwise the widgets, the satellite map over them,
    /// and the message box.
    pub fn draw(
        &mut self,
        play: &Play,
        space: Space,
        font: &GameFont,
        menu: &GameFont,
        view_proj: Mat4,
    ) -> Drawn {
        let now_ms = play.hero.time_ms;
        self.tip.clear();
        let mut ink = Ink {
            painter: Painter::new(space),
            text: Vec::new(),
            font,
            menu_runs: Vec::new(),
            menu,
            under: [0; 2],
        };
        // The game menu, while it is up, is drawn and nothing else (`0x1008d211`), with the
        // cursor shown: `ARROW`, the pick answering nothing while the menu is up (`0x1008dafb`).
        if play.mode() != crate::play::Mode::GameMenu {
            self.help.close();
            self.saves = None;
        } else {
            match self.help.is_up() {
                true => help::draw(self, &mut ink),
                false => game_menu::draw(self, &mut ink, play),
            }
            commander::cursor(self, &mut ink, crate::pick::ARROW, now_ms);
            return Drawn {
                batches: ink.painter.batches,
                text: ink.text,
                menu_text: ink.menu_runs,
                under: ink.under,
                ..Drawn::default()
            };
        }
        self.saves = None;
        if objectives::draw(self, &mut ink, play, now_ms) {
            return Drawn { batches: ink.painter.batches, menu_text: ink.menu_runs, ..Drawn::default() };
        }
        // A building's screen in place of the HUD, with the satellite map and the message box
        // (`0x1008d444`).
        if let crate::play::Mode::Factory(t) = play.mode() {
            // The warbot designer, while it is up, is drawn and nothing else (`0x1008d444`).
            let previews = if self.designer.is_open() {
                designer::draw(self, &mut ink, play, now_ms)
            } else if play.units.get(t).is_some_and(|u| u.type_word == crate::selection::RESEARCH_CENTRE) {
                research::screen(self, &mut ink, play, now_ms)
            } else {
                factory::draw(self, &mut ink, play, t, now_ms)
            };
            // Mode 5 shows the cursor (`0x1008d4f1`, over the designer `0x1008d457`), and in
            // view state 1 it is always `ARROW` (docs/36, "The cursor in mode 5").
            commander::cursor(self, &mut ink, crate::pick::ARROW, now_ms);
            return Drawn {
                batches: ink.painter.batches,
                text: ink.text,
                menu_text: ink.menu_runs,
                under: ink.under,
                previews,
                ..Drawn::default()
            };
        }
        if play.mode().commands() {
            if self.designer.is_open() {
                let previews = designer::draw(self, &mut ink, play, now_ms);
                // The pick answers kind 0 while the designer is up: `ARROW` (`0x1008dae5`).
                commander::cursor(self, &mut ink, crate::pick::ARROW, now_ms);
                return Drawn {
                    batches: ink.painter.batches,
                    text: ink.text,
                    menu_text: ink.menu_runs,
                    under: ink.under,
                    previews,
                    ..Drawn::default()
                };
            }
            let previews = commander::draw(self, &mut ink, play, now_ms, view_proj);
            return Drawn {
                batches: ink.painter.batches,
                text: ink.text,
                menu_text: ink.menu_runs,
                under: ink.under,
                previews,
                ..Drawn::default()
            };
        }
        let mut voices = Vec::new();
        let water_level = self.water_level;
        let mut sounds = radar::draw(self, &mut ink, play, water_level);
        let views = panels::draw(self, &mut ink, play, view_proj, now_ms);
        sounds.extend(weapons::locks(self, &mut ink, play, view_proj));
        ink.painter.pin = Pin::TOP_RIGHT;
        if !self.map.open {
            voices.extend(weapons::draw(self, &mut ink, play));
        }
        radar::reticle(self, &mut ink, play);
        wingmen::draw(self, &mut ink, play);
        ink.over_words();
        map::draw(self, &mut ink, play, now_ms);
        ink.painter.pin = Pin::TOP;
        messages::draw(self, &mut ink, now_ms);
        voices.extend(self.panels.voices(play, now_ms));
        Drawn {
            batches: ink.painter.batches,
            text: ink.text,
            menu_text: ink.menu_runs,
            under: ink.under,
            views,
            previews: Vec::new(),
            voices,
            sounds,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_box_rounds_its_half_difference_to_even_and_a_bar_truncates_it() {
        // A box 12 wide: words 5 wide leave 3.5, which goes to 4; 7 wide leave 2.5, which goes
        // to 2 (`iron3d.dll:0x1009a08b`, `fistp` to the nearest and a half to even).
        assert_eq!(box_left(623.0, 12.0, 5.0), 627.0);
        assert_eq!(box_left(623.0, 12.0, 7.0), 625.0);
        // The bar's `cdq`, `sub`, `sar` keeps 3 of 3.5 and 1 of 1.5.
        assert_eq!(bar_left(400.0, 120.0, 113.0), 403.0);
        assert_eq!(bar_left(400.0, 120.0, 117.0), 401.0);
        // Words wider than the bar: −1.5 truncates toward the bar, to −1, where the floor of
        // the whole place would have been 2 left.
        assert_eq!(bar_left(400.0, 120.0, 123.0), 399.0);
        assert_eq!(box_left(400.0, 120.0, 123.0), 398.0);
    }

    #[test]
    fn a_gauge_rounds_the_whole_place_so_an_odd_x_turns_a_half_the_other_way() {
        // The altitude's 226 is even: the same as a box's.
        for words in 0..40 {
            let w = words as f32;
            assert_eq!(rounded_left(226.0, 28.0, w), box_left(226.0, 28.0, w));
        }
        // The range figure's 303 is odd: 37 less 6 is 15.5 from 303, 318.5, which goes to 318,
        // where a box from 303 would put 303 + 16.
        assert_eq!(rounded_left(303.0, 37.0, 6.0), 318.0);
        assert_eq!(box_left(303.0, 37.0, 6.0), 319.0);
        // The designer's prompt: 320 less half the words, rounded to even.
        assert_eq!(rounded_left(0.0, 640.0, 101.0), 270.0);
        assert_eq!(rounded_left(0.0, 640.0, 103.0), 268.0);
    }
}
