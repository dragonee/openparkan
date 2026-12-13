//! The commands the engine answers and the keys that run them, from the install's own files: the
//! tables a unit is driven by and `addition.man` (docs/14-controls.md, "The bindings" and "The
//! table"). `CONTROLS.md` is the same list for a player.

use std::path::Path;

use parkan_formats::controls::{self, Action, Binding, NO_MODIFIER};
use parkan_formats::gamedir;

/// Where a command acts. A key may have one command in each, as the comma does: it turns a
/// warbot in the cockpit, and a building being placed in a command view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// On foot, aboard a warbot or at a building's guns.
    Cockpit,
    /// A bunker's or an HQ's command view.
    View,
    Both,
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
pub const OWN_WALK_STRAIGHT: &str = "OWN_WALK_STRAIGHT";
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
    use Place::{Both, Cockpit, View};
    const fn c(name: &'static str, place: Place, what: &'static str) -> Command {
        Command { name, place, what }
    }
    &[
        c("CMD_OBJ_MOVE_FORWARD", Cockpit, "Walk or drive forward"),
        c("CMD_OBJ_MOVE_BACKWARD", Cockpit, "Walk or drive back"),
        c("CMD_OBJ_MOVE_LEFT", Cockpit, "Sidestep left"),
        c("CMD_OBJ_MOVE_RIGHT", Cockpit, "Sidestep right"),
        c(OWN_WALK_STRAIGHT, Cockpit, "Walk straight on by yourself, and stop"),
        c("CMD_OBJ_SPEED_MORE", Cockpit, "Faster, and keep that speed"),
        c("CMD_OBJ_SPEED_LESS", Cockpit, "Slower, and then backwards"),
        c("CMD_OBJ_SPEED_MAX", Cockpit, "Full speed ahead"),
        c("CMD_OBJ_STOP", Cockpit, "Stop"),
        c(OWN_LOOK_AROUND, Cockpit, "Look around with the mouse while held"),
        c("CMD_FIRE_SELECTED_CONT", Cockpit, "Fire the weapons that are on"),
        c("CMD_SELECT_ALL_WEAPON", Cockpit, "Every weapon on"),
        c("CMD_SELECT_WEAPON_1", Cockpit, WEAPON),
        c("CMD_SELECT_WEAPON_2", Cockpit, WEAPON),
        c("CMD_SELECT_WEAPON_3", Cockpit, WEAPON),
        c("CMD_SELECT_WEAPON_4", Cockpit, WEAPON),
        c("CMD_SELECT_WEAPON_5", Cockpit, WEAPON),
        c("CMD_SELECT_WEAPON_6", Cockpit, WEAPON),
        c("CMD_SELECT_WEAPON_7", Cockpit, WEAPON),
        c("CMD_SELECT_WEAPON_8", Cockpit, WEAPON),
        c("CMD_REPAIRSYS_ON", Cockpit, "Repair system, on or off"),
        c("CMD_CAMOUFLAGE_WEAR", Cockpit, "Camouflage, on or off"),
        c("CMD_CAMERA_INFRARED", Cockpit, "Infrared, on or off"),
        c("CMD_JAMES_OUTER_CAMERA", Cockpit, "See yourself from outside; again for the next place"),
        c("CMD_ENTER_STATE", Cockpit, "Take a neutral warbot, or get into one of yours"),
        c("CMD_JAMES_AIM_TARGET", Cockpit, "Target what you are looking at"),
        c("CMD_JAMES_SELECT_TARGET", Cockpit, "Target the next unit on the radar"),
        c("CMD_JAMES_SELECT_ENEMY", Cockpit, "Target the next or nearest enemy"),
        c("CMD_JAMES_SELECT_FRIEND", Cockpit, "Target the next or nearest friend"),
        c("CMD_JAMES_WINGMAN_MENU", Cockpit, "Give your wingmen an order"),
        c("CMD_OBJ_TURN_LEFT", Cockpit, "Turn the hull left, the turret lock off"),
        c("CMD_OBJ_TURN_RIGHT", Cockpit, "Turn the hull right, the turret lock off"),
        c("CMD_TURRET_CENTER", Cockpit, "Turret lock, on or off"),
        c("CMD_OBJ_MOVE_UP", Cockpit, "Climb"),
        c("CMD_OBJ_MOVE_DOWN", Cockpit, "Sink"),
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

/// Every key that runs a command the engine answers, by the install's files and the engine's own.
pub fn bound(game: &Path) -> Vec<Binding> {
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
    out
}

/// The keys a command can have, as `CONTROLS.md` names them; letters and digits are themselves.
const NAMES: &[(&str, &str)] = &[
    ("SCAN_W_SUB", "-"),
    ("SCAN_W_PLUS", "="),
    ("SCAN_BS", "Backspace"),
    ("SCAN_TAB", "Tab"),
    ("SCAN_LBRACKET", "["),
    ("SCAN_RBRACKET", "]"),
    ("SCAN_W_ENTER", "Enter"),
    ("SCAN_LCTRL", "Left Ctrl"),
    ("SCAN_SEMIDOT", ";"),
    ("SCAN_QUOTE", "'"),
    ("SCAN_TILDA", "~"),
    ("SCAN_LSHIFT", "Left Shift"),
    ("SCAN_BSLASH", "\\"),
    ("SCAN_COMMA", ","),
    ("SCAN_DOT", "."),
    ("SCAN_SLASH", "/"),
    ("SCAN_RSHIFT", "Right Shift"),
    ("SCAN_G_ASTERISK", "Keypad *"),
    ("SCAN_BLANK", "Space"),
    ("SCAN_CAPS", "Caps Lock"),
    ("SCAN_PAUSE", "Pause"),
    ("SCAN_SLOCK", "Scroll Lock"),
    ("SCAN_G_7", "Keypad 7"),
    ("SCAN_G_8", "Keypad 8"),
    ("SCAN_G_9", "Keypad 9"),
    ("SCAN_G_SUB", "Keypad -"),
    ("SCAN_G_4", "Keypad 4"),
    ("SCAN_G_5", "Keypad 5"),
    ("SCAN_G_6", "Keypad 6"),
    ("SCAN_G_PLUS", "Keypad +"),
    ("SCAN_G_1", "Keypad 1"),
    ("SCAN_G_2", "Keypad 2"),
    ("SCAN_G_3", "Keypad 3"),
    ("SCAN_G_0", "Keypad 0"),
    ("SCAN_W_DEL", "Keypad ."),
    ("SCAN_G_ENTER", "Keypad Enter"),
    ("SCAN_RCTRL", "Right Ctrl"),
    ("SCAN_G_INS", "Insert"),
    ("SCAN_G_HOME", "Home"),
    ("SCAN_G_PGUP", "Page Up"),
    ("SCAN_G_DEL", "Delete"),
    ("SCAN_G_END", "End"),
    ("SCAN_G_PGDN", "Page Down"),
    ("SCAN_G_UP", "Up"),
    ("SCAN_G_LEFT", "Left"),
    ("SCAN_G_DOWN", "Down"),
    ("SCAN_G_RIGHT", "Right"),
    ("SCAN_NUMLOCK", "Num Lock"),
    ("SCAN_G_SLASH", "Keypad /"),
    ("SCAN_LMOUSE", "Left mouse button"),
    ("SCAN_RMOUSE", "Right mouse button"),
    ("SCAN_MMOUSE", "Middle mouse button"),
    (ALT, "Alt"),
];

/// What a key is called, in words that are not the install's.
pub fn key_name(scan: &str) -> &str {
    if let Some((_, name)) = NAMES.iter().find(|(s, _)| *s == scan) {
        return name;
    }
    scan.strip_prefix("SCAN_W_").or_else(|| scan.strip_prefix("SCAN_")).unwrap_or(scan)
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
mod tests {
    use super::*;

    const PAGE: &str = include_str!("../../../../CONTROLS.md");

    #[test]
    fn every_command_the_engine_answers_is_in_the_keyboard_map() {
        for c in COMMANDS {
            assert!(row_of(PAGE, c).is_some(), "CONTROLS.md has no row | {} |", c.what);
        }
        for (name, modifier, key) in IN_NO_FILE {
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
