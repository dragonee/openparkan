//! The *Customize controls* page: the commands of four sets with the key each has, and a new key
//! for the one picked. See `docs/43-shell.md`, "Customize controls".
//!
//! The page changes a copy of the keys; OK hands it out and Cancel drops it.

use super::{
    Act, Bar, Event, Focus, GAP, Icon, Key, Kind, LIST_ROWS, Page, Part, ROW, Row, SOUND_CLICK, Screen, Shell,
};
use crate::keys::own::is_held;
use crate::keys::words::Words;
use crate::keys::{Command, Keys};
use crate::keys::{
    OWN_LOOK_AROUND, OWN_PAGE_BUILDERS, OWN_PAGE_FACTORY, OWN_PAGE_RESEARCH, OWN_PAGE_TRANSPORTS,
    OWN_PAGE_UNITS, OWN_WALK_STRAIGHT, command,
};

/// One of the page's four sets of commands.
pub(crate) struct Set {
    /// Its icon's part, less its state.
    icon: &'static str,
    /// Its name's string, and its title's, which the help screen puts over the same set.
    name: (u32, &'static str),
    pub(crate) title: (u32, &'static str),
    pub(crate) commands: &'static [&'static str],
}

/// The sets, their icons left to right.
pub(crate) const SETS: [Set; 4] = [
    Set { icon: "hero_btn", name: (6230, "Human"), title: (6163, "HUMAN CONTROLS"), commands: HUMAN },
    Set { icon: "grbot_btn", name: (6231, "Warbots"), title: (6161, "WARBOT CONTROLS"), commands: WARBOTS },
    Set { icon: "flybot_btn", name: (6232, "HQ-mode"), title: (6162, "HQ-MODE CONTROLS"), commands: HQ },
    Set {
        icon: "othbot_btn",
        name: (6233, "Miscellaneous"),
        title: (6164, "MISCELLANEOUS CONTROLS"),
        commands: OTHER,
    },
];

/// The sets are the game's, `ui_hero.man`'s to `ui_other.man`'s in their order, less what the
/// engine does not answer and the mouse's movement, and with the engine's own commands.
const HUMAN: &[&str] = &[
    "CMD_OBJ_MOVE_LEFT",
    "CMD_OBJ_MOVE_RIGHT",
    "CMD_OBJ_MOVE_FORWARD",
    "CMD_OBJ_MOVE_BACKWARD",
    OWN_WALK_STRAIGHT,
];
const WARBOTS: &[&str] = &[
    "CMD_OBJ_MOVE_LEFT",
    "CMD_OBJ_MOVE_RIGHT",
    "CMD_OBJ_MOVE_FORWARD",
    "CMD_OBJ_MOVE_BACKWARD",
    "CMD_OBJ_MOVE_UP",
    "CMD_OBJ_MOVE_DOWN",
    "CMD_OBJ_TURN_LEFT",
    "CMD_OBJ_TURN_RIGHT",
    "CMD_TURRET_CENTER",
    OWN_WALK_STRAIGHT,
];
const HQ: &[&str] = &[
    "CMD_JAMES_HQ_MOVE_LEFT",
    "CMD_JAMES_HQ_MOVE_RIGHT",
    "CMD_JAMES_HQ_MOVE_FORWARD",
    "CMD_JAMES_HQ_MOVE_BACKWARD",
    "CMD_JAMES_HQ_MOVE_UP",
    "CMD_JAMES_HQ_MOVE_DOWN",
    "CMD_JAMES_BASE_ROTLEFT",
    "CMD_JAMES_BASE_ROTRIGHT",
    OWN_PAGE_UNITS,
    OWN_PAGE_TRANSPORTS,
    OWN_PAGE_BUILDERS,
    OWN_PAGE_RESEARCH,
    OWN_PAGE_FACTORY,
];
const OTHER: &[&str] = &[
    "CMD_OBJ_SPEED_MAX",
    "CMD_OBJ_SPEED_MORE",
    "CMD_OBJ_SPEED_LESS",
    "CMD_OBJ_STOP",
    OWN_LOOK_AROUND,
    "CMD_SELECT_ALL_WEAPON",
    "CMD_SELECT_WEAPON_1",
    "CMD_SELECT_WEAPON_2",
    "CMD_SELECT_WEAPON_3",
    "CMD_SELECT_WEAPON_4",
    "CMD_SELECT_WEAPON_5",
    "CMD_SELECT_WEAPON_6",
    "CMD_SELECT_WEAPON_7",
    "CMD_SELECT_WEAPON_8",
    "CMD_FIRE_SELECTED_CONT",
    "CMD_ENTER_STATE",
    "CMD_JAMES_SELECT_TARGET",
    "CMD_JAMES_SELECT_ENEMY",
    "CMD_JAMES_SELECT_FRIEND",
    "CMD_JAMES_AIM_TARGET",
    "CMD_JAMES_WINGMAN_MENU",
    "CMD_JAMES_AUTO_DRIVER",
    "CMD_JAMES_OUTER_CAMERA",
    "CMD_CAMOUFLAGE_WEAR",
    "CMD_REPAIRSYS_ON",
    "CMD_JAMES_ZOOM_MODE",
    "CMD_JAMES_SATELLITE_MAP",
    "CMD_CAMERA_INFRARED",
    "CMD_DEC_MAP_ALPHA",
    "CMD_INC_MAP_ALPHA",
    "CMD_HELP",
    "CMD_PAGER",
    "CMD_GAME_MENU",
    "CMD_JAMES_MISSION_OBJ",
    "CMD_QUICK_SAVE",
    "CMD_QUICK_LOAD",
];

/// What a control of the page does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Do {
    Set(usize),
    /// Wait for a key for that command.
    Ask(&'static str),
    Defaults,
    Keep,
    Drop,
}

/// One of the icons that pick a set.
#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    /// Its part's name, less its state.
    pub name: &'static str,
    pub on: bool,
    /// A command in the set has no key.
    pub alert: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Controls {
    /// The page can be gone to: there are keys to change.
    pub(super) open: bool,
    words: Words,
    /// The keys as they were come to and as the page has them.
    kept: Keys,
    keys: Keys,
    set: usize,
    /// The command whose new key is waited for.
    asked: Option<&'static str>,
    /// What became of the last one.
    said: Option<String>,
}

impl Controls {
    pub fn new(keys: Keys, words: Words) -> Controls {
        Controls { open: true, words, kept: keys.clone(), keys, ..Controls::default() }
    }

    fn set(&self) -> impl Iterator<Item = &'static Command> + use<> {
        SETS[self.set].commands.iter().filter_map(|name| command(name))
    }

    /// A command's keys, one after the other, or none.
    fn keys_of(&self, name: &str) -> Option<String> {
        let keys: Vec<String> = self.keys.of(name).map(|b| self.words.chord(b)).collect();
        (!keys.is_empty()).then(|| keys.join(", "))
    }

    /// The asked command has this key now, and what had it has not.
    fn give(&mut self, key: &str, modifier: Option<&str>) {
        let Some(c) = self.asked.take().and_then(command) else { return };
        // What goes on while its key is held has the key alone, whatever else is down.
        let modifier = modifier.filter(|_| !is_held(c));
        let had = match self.keys.give(c.name, modifier, key) {
            Ok(had) => had,
            Err(why) => return self.said = Some(why),
        };
        let key = self.keys_of(c.name).unwrap_or_default();
        self.said = had.first().and_then(|name| command(name)).map(|lost| {
            let left = self.keys_of(lost.name).unwrap_or("no key".to_owned());
            format!("{key} was for: {}. That has {left} now.", self.words.command(lost))
        });
    }
}

impl Shell {
    /// The keys the *Customize controls* page changes; until it is given them it is greyed out.
    pub fn set_controls(&mut self, keys: Keys, words: Words) {
        self.controls = Controls::new(keys, words);
    }

    /// Whether the next key or button is a command's new key, and for [`Shell::bind`].
    pub fn asks_for_a_key(&self) -> bool {
        self.screen == Screen::Controls && self.controls.asked.is_some()
    }

    /// The key or button that went down, with `modifier` held, for the command that waits for one.
    pub fn bind(&mut self, key: &str, modifier: Option<&str>) {
        self.controls.give(key, modifier);
        self.events.push(Event::Sound(SOUND_CLICK));
    }

    pub(super) fn controls_page(&self) -> Page {
        let c = &self.controls;
        let act = |a: Do| Some(Act::Keys(a));
        let all: Vec<&Command> = c.set().collect();
        let first = self.first.min(all.len().saturating_sub(LIST_ROWS));
        let top = 42.0;
        let mut rows: Vec<Row> = Vec::new();
        for (n, command) in all.iter().skip(first).take(LIST_ROWS).enumerate() {
            let key = c.keys_of(command.name);
            rows.push(Row {
                kind: Kind::Key {
                    lost: key.is_none(),
                    key: key.unwrap_or_else(|| self.word(6101, "< empty >")),
                    asked: c.asked == Some(command.name),
                },
                y: top + GAP + ROW * n as f32,
                text: c.words.command(command),
                act: act(Do::Ask(command.name)),
                enabled: true,
            });
        }
        let lost = |set: &Set| set.commands.iter().any(|name| c.keys.of(name).next().is_none());
        let tab = |(n, set): (usize, &Set)| Tab { name: set.icon, on: n == c.set, alert: lost(set) };
        let tabs = SETS.iter().enumerate().map(tab).collect();
        rows.push(Row { kind: Kind::Tabs(tabs), y: top, text: String::new(), act: None, enabled: true });
        let icon = |name, act| Icon { name, act };
        let bar = Bar {
            y: top + GAP + ROW * (LIST_ROWS as f32 - 1.0) + GAP,
            left: vec![
                icon("ok_button", act(Do::Keep)),
                icon("cancel_button", act(Do::Drop)),
                icon("setdef_button", act(Do::Defaults).filter(|_| c.keys.has_own())),
            ],
            right: vec![
                icon("scroll_up_button", (first > 0).then_some(Act::Scroll(-1))),
                icon("scroll_down_button", (first + LIST_ROWS < all.len()).then_some(Act::Scroll(1))),
            ],
        };
        let title = self.word(6121, "Customize controls");
        Page { background: "Opts", x: [42.0, 590.0], title, title_y: top, rows, bar: Some(bar) }
    }

    /// A line under the page: what is waited for, what the icon under the cursor does, what became
    /// of the last key, or else the set's title.
    pub fn note(&self) -> Option<String> {
        if self.screen != Screen::Controls {
            return None;
        }
        let c = &self.controls;
        if let Some(asked) = c.asked.and_then(command) {
            return Some(format!("Press a key for: {}. Esc leaves it as it is.", c.words.command(asked)));
        }
        let icon = match self.focus {
            Some(Focus::Row(_, Part::Tab(n))) => SETS.get(n).map(|s| s.name),
            Some(Focus::Icon(false, n)) => {
                [(6226, "Ok"), (6227, "Cancel"), (6229, "Restore defaults")].get(n).copied()
            }
            _ => None,
        };
        let title = SETS[c.set].title;
        let word = |(id, own): (u32, &str)| self.word(id, own);
        Some(icon.map(word).or_else(|| c.said.clone()).unwrap_or_else(|| word(title)))
    }

    pub(super) fn run_controls(&mut self, act: Do) {
        let c = &mut self.controls;
        c.asked = None;
        match act {
            Do::Set(set) => {
                c.set = set;
                c.said = None;
                self.first = 0;
            }
            Do::Ask(name) => c.asked = Some(name),
            Do::Defaults => {
                c.keys = c.keys.clone().with_own("").0;
                c.said = None;
            }
            Do::Keep => {
                c.kept = c.keys.clone();
                self.events.push(Event::KeepKeys(Box::new(c.keys.clone())));
                self.leave_controls();
            }
            Do::Drop => {
                c.keys = c.kept.clone();
                self.leave_controls();
            }
        }
    }

    fn leave_controls(&mut self) {
        (self.controls.set, self.controls.said) = (0, None);
        self.go(Screen::Options);
    }

    /// What a key does on the page that it does not on another, if it does: the arrows scroll the
    /// list at its ends and turn the sets, and Esc gives up waiting for a key.
    pub(super) fn controls_key(&mut self, key: Key) -> bool {
        if self.screen != Screen::Controls {
            return false;
        }
        let c = &mut self.controls;
        if c.asked.is_some() {
            if key == Key::Escape {
                c.asked = None;
                self.events.push(Event::Sound(SOUND_CLICK));
            }
            return true;
        }
        let (set, count) = (c.set, c.set().count());
        let row = match self.focus {
            Some(Focus::Row(n, Part::Middle)) => Some(n),
            _ => None,
        };
        match key {
            Key::Left | Key::Right => {
                let step = if key == Key::Left { SETS.len() - 1 } else { 1 };
                self.run_controls(Do::Set((set + step) % SETS.len()));
                self.events.push(Event::Sound(SOUND_CLICK));
                self.set_focus(Some(Focus::Row(0, Part::Middle)));
                true
            }
            Key::Up if row == Some(0) && self.first > 0 => {
                self.run(Act::Scroll(-1));
                true
            }
            Key::Down if row == Some(LIST_ROWS - 1) && self.first + LIST_ROWS < count => {
                self.run(Act::Scroll(1));
                true
            }
            _ => false,
        }
    }

    /// The wheel over the page's list, `by` rows down.
    pub fn wheel(&mut self, by: i32) {
        if self.screen == Screen::Controls && !self.asks_for_a_key() {
            let most = self.controls.set().count().saturating_sub(LIST_ROWS);
            self.first = self.first.saturating_add_signed(by as isize).min(most);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::super::missions::{Missions, Wins};
    use super::super::{SOUND_CHECK, SOUND_START, Settings, Video};
    use super::*;
    use crate::keys::{ALT, COMMANDS};

    /// The page, over the engine's own keys.
    fn page() -> Shell {
        let none = Missions { campaigns: Vec::new(), singles: Vec::new(), wins: Wins::default() };
        let settings = Settings { level: 1, sounds: 50, music: 1, play_music: true };
        let mut shell = Shell::new(BTreeMap::new(), none, settings, Video::default(), None, 0, 0.0);
        assert!(!shell.controls.open);
        shell.set_controls(Keys::listed(), Words::default());
        shell.go(Screen::Controls);
        assert_eq!(shell.frame(5000.0), [Event::Sound(SOUND_START)]);
        shell
    }

    /// The rows on the page, each with its key and whether that is red.
    fn rows(shell: &Shell) -> Vec<(String, String, bool)> {
        let key = |r: Row| match r.kind {
            Kind::Key { key, lost, .. } => Some((r.text, key, lost)),
            _ => None,
        };
        shell.page().rows.into_iter().filter_map(key).collect()
    }

    fn click(shell: &mut Shell, at: [f32; 2]) {
        shell.cursor(at);
        shell.button(at, true);
        shell.button(at, false);
    }

    /// The middle of the `n`th row, and of one of the icons under the list and beside the title.
    fn row(n: usize) -> [f32; 2] {
        [300.0, 73.0 + 28.0 * n as f32 + 12.0]
    }
    const OK: [f32; 2] = [117.0, 256.0];
    const CANCEL: [f32; 2] = [150.0, 256.0];
    const DEFAULTS: [f32; 2] = [183.0, 256.0];
    const DOWN: [f32; 2] = [481.0, 256.0];
    fn set(n: usize) -> [f32; 2] {
        [590.0 - 58.0 - 34.0 * (4 - n) as f32 + 17.0, 54.0]
    }

    #[test]
    fn every_command_a_key_can_run_is_in_a_set_and_the_walk_in_two() {
        let all: BTreeSet<&str> = SETS.iter().flat_map(|s| s.commands.iter().copied()).collect();
        assert_eq!(all, COMMANDS.iter().map(|c| c.name).collect());
        for set in SETS.iter().map(|s| s.commands) {
            assert_eq!(set.iter().collect::<BTreeSet<_>>().len(), set.len(), "none twice in a set");
        }
    }

    #[test]
    fn a_row_picked_takes_the_next_key_and_what_had_it_shows_that_it_has_none() {
        let mut shell = page();
        assert_eq!(rows(&shell)[2].1, "W, Up");
        click(&mut shell, set(3));
        // The map is the twenty-seventh of its set: the wheel and the arrow come to it.
        shell.wheel(24);
        click(&mut shell, DOWN);
        assert_eq!(rows(&shell)[1], ("Satellite map".to_owned(), "M".to_owned(), false));
        click(&mut shell, row(1));
        assert!(shell.asks_for_a_key());
        assert_eq!(shell.note().unwrap(), "Press a key for: Satellite map. Esc leaves it as it is.");
        // The mouse on its way to its button lights nothing else meanwhile.
        shell.cursor(row(2));
        assert_eq!(shell.focus(), Some(Focus::Row(1, Part::Middle)));
        shell.bind("SCAN_W", None);
        assert!(!shell.asks_for_a_key());
        assert_eq!(rows(&shell)[1].1, "W");
        assert_eq!(shell.note().unwrap(), "W was for: Walk or drive forward. That has Up now.");
        click(&mut shell, row(1));
        shell.bind("SCAN_COMMA", None);
        let lost = "Turn the hull left, the turret lock off";
        assert_eq!(shell.note().unwrap(), format!(", was for: {lost}. That has no key now."));
        let page = shell.page();
        let Kind::Tabs(tabs) = &page.rows.last().unwrap().kind else { panic!("no sets") };
        assert_eq!((tabs[0].alert, tabs[1].alert, tabs[3].on), (false, true, true));
        click(&mut shell, set(0));
        assert_eq!(rows(&shell)[2].1, "W, Up", "which is the walk's again");
        click(&mut shell, set(1));
        shell.wheel(4);
        assert_eq!(rows(&shell)[2], (lost.to_owned(), "< empty >".to_owned(), true), "in red");
        // Esc gives up asking and stays on the page.
        click(&mut shell, row(2));
        shell.key(Key::Escape);
        assert_eq!((shell.asks_for_a_key(), shell.screen()), (false, Screen::Controls));
        assert!(rows(&shell)[2].2);
    }

    #[test]
    fn ok_keeps_the_keys_cancel_drops_them_and_the_defaults_come_back() {
        let mut shell = page();
        let give = |shell: &mut Shell, key: &str| {
            click(shell, row(2));
            shell.bind(key, None);
        };
        let kept = |shell: &mut Shell| {
            shell.frame(6000.0).into_iter().find_map(|e| match e {
                Event::KeepKeys(keys) => Some(keys),
                _ => None,
            })
        };
        assert_eq!(shell.page().bar.unwrap().left[2].act, None, "nothing to restore yet");
        give(&mut shell, "SCAN_G_UP");
        click(&mut shell, CANCEL);
        assert_eq!((shell.screen(), kept(&mut shell)), (Screen::Options, None));
        shell.go(Screen::Controls);
        assert_eq!(rows(&shell)[2].1, "W, Up");
        give(&mut shell, "SCAN_I");
        click(&mut shell, OK);
        assert_eq!(shell.screen(), Screen::Options);
        let keys = kept(&mut shell).unwrap();
        assert!(keys.own_text().ends_with("\nCMD_OBJ_MOVE_FORWARD SCAN_NULL SCAN_I\n"));
        shell.go(Screen::Controls);
        click(&mut shell, DEFAULTS);
        assert_eq!(rows(&shell)[2].1, "W, Up");
        click(&mut shell, OK);
        assert!(!kept(&mut shell).unwrap().has_own());
        // Esc is Cancel.
        shell.go(Screen::Controls);
        give(&mut shell, "SCAN_G_UP");
        shell.key(Key::Escape);
        assert_eq!((shell.screen(), kept(&mut shell)), (Screen::Options, None));
    }

    #[test]
    fn the_keys_work_the_page_too() {
        let mut shell = page();
        let mut press = |key: Key, times: usize| {
            (0..times).for_each(|_| shell.key(key));
            (rows(&shell), shell.focus())
        };
        assert_eq!(press(Key::Right, 1).0[4].0, "Climb", "the warbots' set");
        assert_eq!(press(Key::Left, 2).0[0].0, "Full speed ahead", "and round to the last");
        // Down the list to its end, which scrolls, and then to the icons.
        let (at_end, focus) = press(Key::Down, OTHER.len() - 1);
        assert_eq!((at_end[5].0.as_str(), focus), ("Quick load", Some(Focus::Row(5, Part::Middle))));
        assert_eq!(press(Key::Down, 1).1, Some(Focus::Icon(false, 0)));
        press(Key::Up, 2);
        press(Key::Enter, 1);
        assert!(shell.asks_for_a_key());
        // Alt goes with a key where the command does not last as long as it, and is no key alone.
        shell.bind("SCAN_J", Some(ALT));
        assert_eq!(rows(&shell)[4].1, "Alt+J", "the quick save, one above the last");
        shell.key(Key::Enter);
        shell.bind(ALT, None);
        assert_eq!(rows(&shell)[4].1, "Alt+J");
        assert_eq!(shell.note().unwrap(), "no command can have the key SCAN_ALT");
        let sounds = shell.frame(7000.0);
        assert!(!sounds.contains(&Event::Sound(SOUND_CHECK)) && sounds.contains(&Event::Sound(SOUND_CLICK)));
    }
}
