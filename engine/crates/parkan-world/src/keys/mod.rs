//! The commands the engine answers and the keys that run them, from the install's own files: the
//! tables a unit is driven by and `addition.man` (docs/14-controls.md, "The bindings" and "The
//! table"), the engine's second keys beside them and the player's own over both ([`own`]).
//! `CONTROLS.md` is the same list for a player.

use std::path::Path;

use parkan_formats::controls::{self, Action, Binding, NO_MODIFIER};
use parkan_formats::gamedir;

pub mod own;
pub mod words;

/// Where a command acts. A key may have one command in each, as the comma does: it turns a
/// warbot in the cockpit, and a building being placed in a command view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// On foot, aboard a warbot or at a building's guns, by the table the unit is driven by.
    Table,
    /// There too, by the game.
    Cockpit,
    /// A bunker's or an HQ's command view.
    View,
    Both,
}

impl Place {
    /// Whether a key of the one is a key of the other as well.
    fn meets(self, other: Place) -> bool {
        let view = |p: Place| p == Place::View;
        self == Place::Both || other == Place::Both || view(self) == view(other)
    }
}

/// A command the engine answers.
#[derive(Debug, PartialEq, Eq)]
pub struct Command {
    /// As `Command.dsc` names it, or `OWN_…`, the engine's own.
    pub name: &'static str,
    pub place: Place,
    /// What it does, as `CONTROLS.md` says it.
    pub what: &'static str,
}

/// The engine's own: the game has the key and no command for it, or neither.
pub const OWN_WALK_STRAIGHT: &str = parkan_sim::input::WALK_STRAIGHT;
pub const OWN_LOOK_AROUND: &str = "OWN_LOOK_AROUND";
pub const OWN_PAGE_UNITS: &str = "OWN_PAGE_UNITS";
pub const OWN_PAGE_TRANSPORTS: &str = "OWN_PAGE_TRANSPORTS";
pub const OWN_PAGE_BUILDERS: &str = "OWN_PAGE_BUILDERS";
pub const OWN_PAGE_RESEARCH: &str = "OWN_PAGE_RESEARCH";
pub const OWN_PAGE_FACTORY: &str = "OWN_PAGE_FACTORY";

/// Alt, either of them: `ScanCode.dsc` has none.
pub const ALT: &str = "SCAN_ALT";

const WEAPON: &str = "Weapon 1 to 8, on or off";

#[rustfmt::skip]
pub const COMMANDS: &[Command] = {
    use Place::{Both, Cockpit, Table, View};
    const fn c(name: &'static str, place: Place, what: &'static str) -> Command {
        Command { name, place, what }
    }
    &[
        c("CMD_OBJ_MOVE_FORWARD", Table, "Walk or drive forward"),
        c("CMD_OBJ_MOVE_BACKWARD", Table, "Walk or drive back"),
        c("CMD_OBJ_MOVE_LEFT", Table, "Sidestep left"),
        c("CMD_OBJ_MOVE_RIGHT", Table, "Sidestep right"),
        c(OWN_WALK_STRAIGHT, Table, "Walk straight on by yourself, and stop"),
        c("CMD_OBJ_SPEED_MORE", Table, "Faster, and keep that speed"),
        c("CMD_OBJ_SPEED_LESS", Table, "Slower, and then backwards"),
        c("CMD_OBJ_SPEED_MAX", Table, "Full speed ahead"),
        c("CMD_OBJ_STOP", Table, "Stop"),
        c(OWN_LOOK_AROUND, Table, "Look around with the mouse while held"),
        c("CMD_FIRE_SELECTED_CONT", Table, "Fire the weapons that are on"),
        c("CMD_SELECT_ALL_WEAPON", Table, "Every weapon on"),
        c("CMD_SELECT_WEAPON_1", Table, WEAPON),
        c("CMD_SELECT_WEAPON_2", Table, WEAPON),
        c("CMD_SELECT_WEAPON_3", Table, WEAPON),
        c("CMD_SELECT_WEAPON_4", Table, WEAPON),
        c("CMD_SELECT_WEAPON_5", Table, WEAPON),
        c("CMD_SELECT_WEAPON_6", Table, WEAPON),
        c("CMD_SELECT_WEAPON_7", Table, WEAPON),
        c("CMD_SELECT_WEAPON_8", Table, WEAPON),
        c("CMD_REPAIRSYS_ON", Table, "Repair system, on or off"),
        c("CMD_CAMOUFLAGE_WEAR", Table, "Camouflage, on or off"),
        c("CMD_CAMERA_INFRARED", Table, "Infrared, on or off"),
        c("CMD_JAMES_OUTER_CAMERA", Cockpit, "See yourself from outside; again for the next place"),
        c("CMD_ENTER_STATE", Cockpit, "Take a neutral warbot, or get into one of yours"),
        c("CMD_JAMES_AIM_TARGET", Cockpit, "Target what you are looking at"),
        c("CMD_JAMES_SELECT_TARGET", Cockpit, "Target the next unit on the radar"),
        c("CMD_JAMES_SELECT_ENEMY", Cockpit, "Target the next or nearest enemy"),
        c("CMD_JAMES_SELECT_FRIEND", Cockpit, "Target the next or nearest friend"),
        c("CMD_JAMES_WINGMAN_MENU", Cockpit, "Give your wingmen an order"),
        c("CMD_OBJ_TURN_LEFT", Table, "Turn the hull left, the turret lock off"),
        c("CMD_OBJ_TURN_RIGHT", Table, "Turn the hull right, the turret lock off"),
        c("CMD_TURRET_CENTER", Table, "Turret lock, on or off"),
        c("CMD_OBJ_MOVE_UP", Table, "Climb"),
        c("CMD_OBJ_MOVE_DOWN", Table, "Sink"),
        c("CMD_JAMES_AUTO_DRIVER", Cockpit, "Who drives"),
        c("CMD_JAMES_ZOOM_MODE", Both, "Zoom in and out"),
        c("CMD_JAMES_HQ_MOVE_FORWARD", View, "Camera forward"),
        c("CMD_JAMES_HQ_MOVE_BACKWARD", View, "Camera back"),
        c("CMD_JAMES_HQ_MOVE_LEFT", View, "Camera left"),
        c("CMD_JAMES_HQ_MOVE_RIGHT", View, "Camera right"),
        c("CMD_JAMES_HQ_MOVE_UP", View, "Camera up"),
        c("CMD_JAMES_HQ_MOVE_DOWN", View, "Camera down"),
        c("CMD_JAMES_BASE_ROTLEFT", View, "Turn the building you are placing left"),
        c("CMD_JAMES_BASE_ROTRIGHT", View, "Turn the building you are placing right"),
        c(OWN_PAGE_UNITS, View, "The page of warbots"),
        c(OWN_PAGE_TRANSPORTS, View, "The page of transports"),
        c(OWN_PAGE_BUILDERS, View, "The page of builders"),
        c(OWN_PAGE_RESEARCH, View, "The research centre's page"),
        c(OWN_PAGE_FACTORY, View, "The factory's page"),
        c("CMD_JAMES_SATELLITE_MAP", Both, "Satellite map"),
        c("CMD_INC_MAP_ALPHA", Both, "The map less see-through"),
        c("CMD_DEC_MAP_ALPHA", Both, "The map more see-through"),
        c("CMD_JAMES_MISSION_OBJ", Both, "Mission objectives"),
        c("CMD_PAGER", Both, "Hide the message at the top, or show it again"),
        c("CMD_GAME_MENU", Both, "Game menu"),
        c("CMD_QUICK_SAVE", Both, "Quick save"),
        c("CMD_QUICK_LOAD", Both, "Quick load"),
    ]
};

/// The keys the game has no file for: the engine's own walk straight on, the Shift the tables'
/// camera rows name, and Alt with a letter, which the game reads from the window itself
/// (docs/40-command-mode.md, "Input").
const IN_NO_FILE: [(&str, &str, &str); 7] = [
    (OWN_WALK_STRAIGHT, NO_MODIFIER, "SCAN_Q"),
    (OWN_LOOK_AROUND, NO_MODIFIER, "SCAN_LSHIFT"),
    (OWN_PAGE_UNITS, ALT, "SCAN_W"),
    (OWN_PAGE_TRANSPORTS, ALT, "SCAN_C"),
    (OWN_PAGE_BUILDERS, ALT, "SCAN_B"),
    (OWN_PAGE_RESEARCH, ALT, "SCAN_R"),
    (OWN_PAGE_FACTORY, ALT, "SCAN_P"),
];

/// The command of that name, if the engine answers it.
pub fn command(name: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|c| c.name == name)
}

/// The command a table's press row runs, by its trailing text (docs/14-controls.md, "The table").
/// Three rows' text is not the command's name: a weapon's has a placeholder for its number, the
/// camera's centre is told by axis and goes with the look key, and the turret lock's command is
/// `Command.dsc`'s *Turret to center*, which `ui_bots.man` has on its key.
fn command_of(row: &Action) -> Option<&'static Command> {
    let name = match row.note.as_str() {
        "SELECT_WEAPON_(n)" => format!("CMD_SELECT_WEAPON_{}", row.index),
        "TURRET_LOCK" => "CMD_TURRET_CENTER".to_owned(),
        text => format!("CMD_{text}"),
    };
    // The mouse's own movement is not a key, and turns and looks whatever is bound.
    command(&name).filter(|_| row.pressed && !matches!(row.key.as_str(), "SCAN_MOUSE_X" | "SCAN_MOUSE_Y"))
}

fn binding(command: &str, modifier: &str, key: &str) -> Binding {
    Binding { command: command.to_owned(), modifier: modifier.to_owned(), key: key.to_owned() }
}

/// Second keys, for a keyboard without a keypad and for a Mac, whose F7 and F8 are the music's
/// until Fn is held. The game binds none of them in any of its files, nor reads them itself.
///
/// DEPARTURE: docs/14-controls.md#the-keys-the-engine-has -- the game has the keypad and the F keys
/// alone. `--game-keys` plays with those.
const SECOND: [(&str, &str); 7] = [
    ("CMD_OBJ_SPEED_MORE", "SCAN_W_PLUS"),
    ("CMD_OBJ_SPEED_LESS", "SCAN_W_SUB"),
    ("CMD_OBJ_SPEED_MAX", "SCAN_BS"),
    ("CMD_OBJ_STOP", "SCAN_SLASH"),
    ("CMD_TURRET_CENTER", "SCAN_X"),
    ("CMD_QUICK_SAVE", "SCAN_K"),
    ("CMD_QUICK_LOAD", "SCAN_O"),
];

/// Whether two commands' places and chords are the same, so that one key would run both.
fn collide(a: &Binding, b: &Binding) -> bool {
    let meet = |a: &Command, b: &Command| a.place.meets(b.place);
    a.command != b.command
        && (&a.modifier, &a.key) == (&b.modifier, &b.key)
        && command(&a.command).zip(command(&b.command)).is_some_and(|(a, b)| meet(a, b))
}

/// The keys a mission is played with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    /// Every key that runs a command the engine answers, by the install's files and the engine's
    /// own.
    game: Vec<Binding>,
    /// The second keys, but any that the install's files have for something else.
    second: Vec<Binding>,
    /// The player's: a command in them has these keys and none of the others, and a key in them is
    /// no other command's.
    own: Vec<Binding>,
}

impl Keys {
    /// The install's keys and no other.
    pub fn of_the_game(game: &Path) -> Keys {
        let mut out = Vec::new();
        let mut add = |b: Binding| {
            if command(&b.command).is_some() && !out.contains(&b) {
                out.push(b);
            }
        };
        let read = |name: &str| gamedir::resolve(game, name);
        for table in controls::TABLES {
            let rows = read(table).and_then(|p| controls::load(&p).map_err(|e| eprintln!("{e}")).ok());
            for row in rows.into_iter().flatten() {
                if let Some(c) = command_of(&row) {
                    add(binding(c.name, &row.modifier, &row.key));
                }
            }
        }
        let game_keys = read(controls::GAME_BINDINGS)
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| controls::bindings(&b, controls::GAME_BINDINGS).map_err(|e| eprintln!("{e}")).ok());
        for b in game_keys.into_iter().flatten() {
            add(b);
        }
        for (command, modifier, key) in IN_NO_FILE {
            add(binding(command, modifier, key));
        }
        Keys { game: out, ..Keys::default() }
    }

    /// The install's keys and the second ones.
    pub fn open(game: &Path) -> Keys {
        Keys::of_the_game(game).with_second()
    }

    fn with_second(mut self) -> Keys {
        let second = SECOND.iter().map(|(command, key)| binding(command, NO_MODIFIER, key));
        self.second = second.filter(|s| !self.game.iter().any(|b| collide(b, s))).collect();
        self
    }

    /// Whether the player's own keys leave one of the others as it is.
    fn stands(&self, b: &Binding) -> bool {
        !self.own.iter().any(|o| o.command == b.command || collide(o, b))
    }

    /// Every key in force.
    pub fn bound(&self) -> impl Iterator<Item = &Binding> {
        let others = self.game.iter().chain(&self.second).filter(|b| self.stands(b));
        others.chain(self.own.iter().filter(|b| b.key != NO_MODIFIER))
    }

    /// The keys in force for a command.
    pub fn of<'a>(&'a self, command: &'a str) -> impl Iterator<Item = &'a Binding> {
        self.bound().filter(move |b| b.command == command)
    }

    /// The command a key going down runs with the keys in `held` down, in a command `view` or in
    /// the cockpit, if it is not one of the unit's table: a chord whose modifier is held before
    /// one with none.
    pub fn command(&self, key: &str, held: impl Fn(&str) -> bool, view: bool) -> Option<&str> {
        let place = if view { Place::View } else { Place::Cockpit };
        let on_key: Vec<(&Binding, Place)> = self
            .bound()
            .filter(|b| b.key == key)
            .filter_map(|b| Some((b, command(&b.command)?.place)))
            .filter(|(_, p)| p.meets(place))
            .collect();
        let chord = |(b, _): &&(&Binding, Place)| b.modifier != NO_MODIFIER && held(&b.modifier);
        let chorded = on_key.iter().any(|b| chord(&b));
        on_key
            .iter()
            .filter(|b| if chorded { chord(b) } else { b.0.modifier == NO_MODIFIER })
            .find(|(_, p)| *p != Place::Table)
            .map(|(b, _)| b.command.as_str())
    }

    /// A unit's own `rows` as they are played: those of each command on each of its keys, and the
    /// engine's own walk straight on.
    pub fn table(&self, rows: Vec<Action>) -> Vec<Action> {
        let presses: Vec<(&Action, &Command)> =
            rows.iter().filter_map(|r| Some((r, command_of(r)?))).collect();
        // The mouse's rows belong to no command; with the look key held they are the camera's, and
        // its coming up centres it.
        let looks: Vec<&str> = self.of(OWN_LOOK_AROUND).map(|b| b.key.as_str()).collect();
        let mut out: Vec<Action> = Vec::new();
        for row in rows.iter().filter(|r| !presses.iter().any(|(p, _)| is_of(p, r))) {
            let with = |scan: &str, look: &str| if scan == LOOK { look.to_owned() } else { scan.to_owned() };
            if row.modifier != LOOK && row.key != LOOK {
                out.push(row.clone());
                continue;
            }
            out.extend(looks.iter().map(|look| Action {
                modifier: with(&row.modifier, look),
                key: with(&row.key, look),
                ..row.clone()
            }));
        }
        for (n, (first, c)) in presses.iter().enumerate() {
            if presses[..n].iter().any(|(_, before)| before.name == c.name) {
                continue;
            }
            // Its keys in this table, which need not be those it has in another.
            let here = presses.iter().filter(|(_, p)| p.name == c.name).map(|(r, _)| *r);
            let here: Vec<(&Action, Binding)> =
                here.map(|r| (r, binding(c.name, &r.modifier, &r.key))).collect();
            let own = self.second.iter().chain(&self.own).filter(|b| b.command == c.name);
            let others = own.filter(|b| b.key != NO_MODIFIER && !here.iter().any(|(_, h)| h == *b));
            let chords = here.iter().map(|(r, b)| (*r, b)).chain(others.map(|b| (*first, b)));
            for (press, b) in chords.filter(|(_, b)| self.own.contains(b) || self.stands(b)) {
                out.extend(rows.iter().filter(|r| is_of(press, r)).map(|r| Action {
                    modifier: b.modifier.clone(),
                    key: b.key.clone(),
                    ..r.clone()
                }));
            }
        }
        let row = |b: &Binding, command: &str| Action {
            device: "KEY".to_owned(),
            modifier: b.modifier.clone(),
            key: b.key.clone(),
            pressed: true,
            target: "CICLS_UNKNOWN".to_owned(),
            command: command.to_owned(),
            value: 0.0,
            index: 0,
            state: "0".to_owned(),
            ramp: 0.0,
            ramp_time: 0,
            note: b.command.clone(),
        };
        out.extend(self.of(OWN_WALK_STRAIGHT).map(|b| row(b, OWN_WALK_STRAIGHT)));
        // A chord of the game's keeps its key from the unit: a plain row is silent while a key
        // that another row pairs with its own is held (docs/14, "A chord with no row of its own").
        let chords = self.bound().filter(|b| b.modifier != NO_MODIFIER);
        let driving = |b: &&Binding| {
            command(&b.command).is_some_and(|c| matches!(c.place, Place::Cockpit | Place::Both))
        };
        out.extend(chords.filter(driving).map(|b| row(b, "MCMD_DUMMY")));
        out
    }
}

/// The key the tables' camera rows name.
const LOOK: &str = "SCAN_LSHIFT";

/// Whether `row` is `press` or what its key coming up runs.
fn is_of(press: &Action, row: &Action) -> bool {
    let what = |a: &Action| (a.code(), a.class_id());
    let chord = |a: &Action, b: &Action| (&a.modifier, &a.key) == (&b.modifier, &b.key);
    row == press || !row.pressed && chord(row, press) && what(row) == what(press)
}

/// The keys a command can have, as `ScanCode.dsc` names them, and what `CONTROLS.md` calls them.
/// Esc is not among them, which always leads out, nor F11, which is the window's.
#[rustfmt::skip]
pub const KEYS: &[(&str, &str)] = &[
    ("SCAN_W_1", "1"), ("SCAN_W_2", "2"), ("SCAN_W_3", "3"), ("SCAN_W_4", "4"), ("SCAN_W_5", "5"),
    ("SCAN_W_6", "6"), ("SCAN_W_7", "7"), ("SCAN_W_8", "8"), ("SCAN_W_9", "9"), ("SCAN_W_0", "0"),
    ("SCAN_W_SUB", "-"), ("SCAN_W_PLUS", "="), ("SCAN_BS", "Backspace"), ("SCAN_TAB", "Tab"),
    ("SCAN_Q", "Q"), ("SCAN_W", "W"), ("SCAN_E", "E"), ("SCAN_R", "R"), ("SCAN_T", "T"),
    ("SCAN_Y", "Y"), ("SCAN_U", "U"), ("SCAN_I", "I"), ("SCAN_O", "O"), ("SCAN_P", "P"),
    ("SCAN_LBRACKET", "["), ("SCAN_RBRACKET", "]"), ("SCAN_W_ENTER", "Enter"),
    ("SCAN_LCTRL", "Left Ctrl"), ("SCAN_A", "A"), ("SCAN_S", "S"), ("SCAN_D", "D"), ("SCAN_F", "F"),
    ("SCAN_G", "G"), ("SCAN_H", "H"), ("SCAN_J", "J"), ("SCAN_K", "K"), ("SCAN_L", "L"),
    ("SCAN_SEMIDOT", ";"), ("SCAN_QUOTE", "'"), ("SCAN_TILDA", "~"), ("SCAN_LSHIFT", "Left Shift"),
    ("SCAN_BSLASH", "\\"), ("SCAN_Z", "Z"), ("SCAN_X", "X"), ("SCAN_C", "C"), ("SCAN_V", "V"),
    ("SCAN_B", "B"), ("SCAN_N", "N"), ("SCAN_M", "M"), ("SCAN_COMMA", ","), ("SCAN_DOT", "."),
    ("SCAN_SLASH", "/"), ("SCAN_RSHIFT", "Right Shift"), ("SCAN_G_ASTERISK", "Keypad *"),
    ("SCAN_BLANK", "Space"), ("SCAN_CAPS", "Caps Lock"), ("SCAN_F1", "F1"), ("SCAN_F2", "F2"),
    ("SCAN_F3", "F3"), ("SCAN_F4", "F4"), ("SCAN_F5", "F5"), ("SCAN_F6", "F6"), ("SCAN_F7", "F7"),
    ("SCAN_F8", "F8"), ("SCAN_F9", "F9"), ("SCAN_F10", "F10"), ("SCAN_PAUSE", "Pause"),
    ("SCAN_SLOCK", "Scroll Lock"), ("SCAN_G_7", "Keypad 7"), ("SCAN_G_8", "Keypad 8"),
    ("SCAN_G_9", "Keypad 9"), ("SCAN_G_SUB", "Keypad -"), ("SCAN_G_4", "Keypad 4"),
    ("SCAN_G_5", "Keypad 5"), ("SCAN_G_6", "Keypad 6"), ("SCAN_G_PLUS", "Keypad +"),
    ("SCAN_G_1", "Keypad 1"), ("SCAN_G_2", "Keypad 2"), ("SCAN_G_3", "Keypad 3"),
    ("SCAN_G_0", "Keypad 0"), ("SCAN_W_DEL", "Keypad ."), ("SCAN_F12", "F12"),
    ("SCAN_G_ENTER", "Keypad Enter"), ("SCAN_RCTRL", "Right Ctrl"), ("SCAN_G_INS", "Insert"),
    ("SCAN_G_HOME", "Home"), ("SCAN_G_PGUP", "Page Up"), ("SCAN_G_DEL", "Delete"),
    ("SCAN_G_END", "End"), ("SCAN_G_PGDN", "Page Down"), ("SCAN_G_UP", "Up"), ("SCAN_G_LEFT", "Left"),
    ("SCAN_G_DOWN", "Down"), ("SCAN_G_RIGHT", "Right"), ("SCAN_NUMLOCK", "Num Lock"),
    ("SCAN_G_SLASH", "Keypad /"), ("SCAN_LMOUSE", "Left mouse button"),
    ("SCAN_RMOUSE", "Right mouse button"), ("SCAN_MMOUSE", "Middle mouse button"), (ALT, "Alt"),
];

/// What a key is called, in words that are not the install's.
pub fn key_name(scan: &str) -> &str {
    KEYS.iter().find(|(s, _)| *s == scan).map_or(scan, |&(_, name)| name)
}

/// What a key or a chord is called: `W`, `Alt+W`.
pub fn chord_name(b: &Binding) -> String {
    match b.modifier.as_str() {
        NO_MODIFIER => key_name(&b.key).to_owned(),
        modifier => format!("{}+{}", key_name(modifier), key_name(&b.key)),
    }
}

/// The row of the table in `page`, a `CONTROLS.md`, that says what `command` does and its keys.
pub fn row_of<'a>(page: &'a str, command: &Command) -> Option<&'a str> {
    page.lines().find_map(|l| l.strip_prefix("| ")?.strip_prefix(command.what)?.strip_prefix(" |"))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    const PAGE: &str = include_str!("../../../../../CONTROLS.md");

    #[test]
    fn every_command_the_engine_answers_is_in_the_keyboard_map() {
        for c in COMMANDS {
            assert!(row_of(PAGE, c).is_some(), "CONTROLS.md has no row | {} |", c.what);
        }
        let second = SECOND.map(|(name, key)| (name, NO_MODIFIER, key));
        for (name, modifier, key) in IN_NO_FILE.into_iter().chain(second) {
            let row = row_of(PAGE, command(name).unwrap()).unwrap();
            let chord = format!("`{}`", chord_name(&binding(name, modifier, key)));
            assert!(row.contains(&chord), "CONTROLS.md has not {chord} for {name}");
        }
    }

    #[test]
    fn a_rows_text_is_the_command_it_runs() {
        let row = |text: &str| controls::parse(text.as_bytes(), "t").unwrap().remove(0);
        let name = |text: &str| command_of(&row(text)).map(|c| c.name);
        let weapon = "KEY SCAN_NULL SCAN_W_3 1 CICLS_MULTIGUN MCMD_SELECT 0.0 3 0 0.0 0 // SELECT_WEAPON_(n)";
        assert_eq!(name(weapon), Some("CMD_SELECT_WEAPON_3"));
        let lock = "KEY SCAN_NULL SCAN_G_5 1 CICLS_TURRET MCMD_LOCK 0.5 1 MAN_NOTWRAP 0.0 0 // TURRET_LOCK";
        assert_eq!(name(lock), Some("CMD_TURRET_CENTER"));
        let stop = "KEY SCAN_NULL SCAN_W 0 CICLS_UNKNOWN MCMD_WALK_F 0.0 0 0 0.0 0 // stop robot forward";
        assert_eq!(name(stop), None);
        let turn = "MOUSE SCAN_NULL SCAN_MOUSE_X 1 CICLS_UNKNOWN MCMD_ANGLE_Z 0.15 0 MAN_WRAP 0.0 0 // OBJ_TURN_LEFT";
        assert_eq!(name(turn), None, "the mouse is no key");
    }

    const M2: &str = "\
KEY SCAN_NULL SCAN_W 1 CICLS_UNKNOWN MCMD_WALK_F 1.0 0 0 0.0 0 // OBJ_MOVE_FORWARD
KEY SCAN_NULL SCAN_W 0 CICLS_UNKNOWN MCMD_WALK_F 0.0 0 0 0.0 0 // stop robot forward
KEY SCAN_NULL SCAN_G_PLUS 1 CICLS_UNKNOWN MCMD_FORWARD 1.0 0 0 0.05 1000 // OBJ_SPEED_MORE
KEY SCAN_NULL SCAN_G_5 1 CICLS_TURRET MCMD_LOCK 0.5 1 MAN_NOTWRAP 0.0 0 // TURRET_LOCK
KEY SCAN_NULL SCAN_COMMA 1 CICLS_UNKNOWN MCMD_ROTATE_Z 0.7 0 0 0.0 0 // OBJ_TURN_LEFT
KEY SCAN_NULL SCAN_COMMA 0 CICLS_UNKNOWN MCMD_ROTATE_Z 0.0 0 0 0.0 0 // stop turn left
MOUSE SCAN_NULL SCAN_MOUSE_X 1 CICLS_TURRET MCMD_ANGLE_X 0.15 1 MAN_WRAP 0.0 0 // TURRET_LEFT
MOUSE SCAN_LSHIFT SCAN_MOUSE_X 1 CICLS_CAMERA MCMD_ANGLE_X 0.1 1 MAN_WRAP 0.0 0 // CAMERA_LEFT
KEY SCAN_NULL SCAN_LSHIFT 0 CICLS_CAMERA MCMD_ANGLE_X 0.5 1 MAN_NOTWRAP 0.0 0 // CAMERA_CENTER(y)
";

    pub fn m2() -> Vec<Action> {
        controls::parse(M2.as_bytes(), "m2.tbl").unwrap()
    }

    /// The keys of `M2` and of `more`, as an install of those files would have them.
    pub fn keys(more: &[(&str, &str, &str)]) -> Keys {
        let table = m2().into_iter().filter_map(|r| Some(binding(command_of(&r)?.name, &r.modifier, &r.key)));
        let more = more.iter().map(|(c, m, k)| binding(c, m, k));
        let look = [binding(OWN_LOOK_AROUND, NO_MODIFIER, LOOK)];
        Keys { game: table.chain(more).chain(look).collect(), ..Keys::default() }.with_second()
    }

    #[test]
    fn a_second_key_runs_what_the_first_does_and_the_first_still_does() {
        let rows = keys(&[]).table(m2());
        let on = |key: &str| -> Vec<&Action> { rows.iter().filter(|r| r.key == key).collect() };
        for (first, second) in [("SCAN_G_PLUS", "SCAN_W_PLUS"), ("SCAN_G_5", "SCAN_X")] {
            let (first, second) = (on(first), on(second));
            assert_eq!((first.len(), second.len()), (1, 1));
            assert_eq!(Action { key: first[0].key.clone(), ..second[0].clone() }, *first[0]);
        }
        assert!(m2().iter().all(|r| rows.contains(r)), "the table's own rows are as they were");
        assert_eq!(rows.len(), m2().len() + 2, "a command the table has not is not added to it");
    }

    #[test]
    fn a_key_the_install_has_for_something_else_is_no_second_key() {
        let quick = ["CMD_QUICK_SAVE", "CMD_QUICK_LOAD"].map(|c| (c, NO_MODIFIER, "SCAN_F7"));
        let map = [("CMD_JAMES_SATELLITE_MAP", NO_MODIFIER, "SCAN_K")];
        let keys = keys(&[&quick[..], &map[..]].concat());
        let runs = |key: &str| keys.command(key, |_| false, false);
        assert_eq!(runs("SCAN_K"), Some("CMD_JAMES_SATELLITE_MAP"));
        assert_eq!(runs("SCAN_O"), Some("CMD_QUICK_LOAD"), "the other still is");
    }

    #[test]
    fn a_key_runs_the_command_of_where_it_is_pressed_and_a_held_modifiers_first() {
        let keys = keys(&[
            ("CMD_JAMES_BASE_ROTLEFT", NO_MODIFIER, "SCAN_COMMA"),
            ("CMD_JAMES_OUTER_CAMERA", NO_MODIFIER, "SCAN_C"),
            (OWN_PAGE_TRANSPORTS, ALT, "SCAN_C"),
        ]);
        let none = |_: &str| false;
        assert_eq!(keys.command("SCAN_COMMA", none, true), Some("CMD_JAMES_BASE_ROTLEFT"));
        assert_eq!(keys.command("SCAN_COMMA", none, false), None, "the warbot's own table has it");
        let alt = |m: &str| m == ALT;
        assert_eq!(keys.command("SCAN_C", alt, true), Some(OWN_PAGE_TRANSPORTS));
        assert_eq!(keys.command("SCAN_C", none, true), None);
        assert_eq!(keys.command("SCAN_C", alt, false), Some("CMD_JAMES_OUTER_CAMERA"));
    }

    #[test]
    fn a_key_is_named_as_it_is_engraved() {
        let name = |modifier: &str, key: &str| chord_name(&binding("", modifier, key));
        assert_eq!(name(NO_MODIFIER, "SCAN_W"), "W");
        assert_eq!(name(NO_MODIFIER, "SCAN_W_7"), "7");
        assert_eq!(name(NO_MODIFIER, "SCAN_F12"), "F12");
        assert_eq!(name(NO_MODIFIER, "SCAN_G_PLUS"), "Keypad +");
        assert_eq!(name(ALT, "SCAN_W"), "Alt+W");
    }
}
