//! The player's own keys: a file of the game's `.man` layout, a command, a key held with it and a
//! key to a line, with `//` before a comment.
//!
//! It is read a line at a time. One that cannot be is passed over and said, and the rest stand, so
//! no file leaves the player without keys.

use super::{ALT, Command, KEYS, Keys, Place, binding, collide, command, key_name};
use parkan_formats::controls::{Binding, NO_MODIFIER};

/// Its name in the player's own folder. The game has no file of that name.
pub const FILE: &str = "keys.man";

const HEAD: &str = "\
// Your own keys for openparkan, over the game's. Delete this file to have the game's again.
//
// A line is a command, a key to hold with it or SCAN_NULL, and the key. A command in this file
// has the keys it has here and none of its others; SCAN_NULL for the key leaves it without one.
// CONTROLS.md, which comes with openparkan, says more.
";

/// Whether a command acts for as long as its key is held, which a chord's two keys coming up one
/// after the other would leave it doing.
pub fn is_held(c: &Command) -> bool {
    c.place == Place::Table || c.name.starts_with("CMD_JAMES_HQ_MOVE_")
}

/// Why a line's command cannot have its key, if it cannot.
fn refused(b: &Binding) -> Option<String> {
    let known = |scan: &str| KEYS.iter().any(|(s, _)| *s == scan);
    let Some(c) = command(&b.command) else {
        return Some(format!("openparkan has no command {}", b.command));
    };
    match (b.modifier.as_str(), b.key.as_str()) {
        (NO_MODIFIER, NO_MODIFIER) => None,
        (_, key) if !known(key) || key == ALT => Some(format!("no command can have the key {key}")),
        (NO_MODIFIER, _) => None,
        (modifier, _) if !known(modifier) => Some(format!("{modifier} is no key to hold")),
        _ if is_held(c) => Some(format!("{} cannot have a key held with its own", b.command)),
        (ALT, "SCAN_W_ENTER" | "SCAN_G_ENTER") => Some("Alt and Enter are the window's".to_owned()),
        _ => None,
    }
}

impl Keys {
    /// These keys with the player's own `text` over them, and what is wrong with it. A key that
    /// two of its lines have is the first one's.
    pub fn with_own(mut self, text: &str) -> (Keys, Vec<String>) {
        self.own.clear();
        let mut wrong = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let fields: Vec<&str> = line.split("//").next().unwrap_or("").split_whitespace().collect();
            let b = match fields[..] {
                [] => continue,
                [command, modifier, key] => binding(command, modifier, key),
                _ => {
                    wrong.push(format!("line {}: not a command, a key to hold and a key", n + 1));
                    continue;
                }
            };
            let taken = self.own.iter().find(|o| collide(o, &b));
            let other = |o: &Binding| format!("{} has {} already", o.command, key_name(&o.key));
            match refused(&b).or_else(|| taken.map(other)) {
                Some(why) => wrong.push(format!("line {}: {why}", n + 1)),
                None if self.own.contains(&b) => {}
                None => self.own.push(b),
            }
        }
        (self, wrong)
    }

    /// `command` has `key`, with `modifier` held if there is one, and no other, as the player's
    /// own. The commands that had it have it no more; one of the player's own keys it had is gone,
    /// so that it has the game's again if they are free. What it was taken from, or why not.
    pub fn give(&mut self, command: &str, modifier: Option<&str>, key: &str) -> Result<Vec<String>, String> {
        let b = binding(command, modifier.unwrap_or(NO_MODIFIER), key);
        if let Some(why) = refused(&b) {
            return Err(why);
        }
        let had = self.bound().filter(|o| collide(o, &b)).map(|o| o.command.clone()).collect();
        self.own.retain(|o| o.command != command && !collide(o, &b));
        // Nothing to say where that is what it has anyhow.
        if !self.of(command).eq([&b]) {
            self.own.push(b);
        }
        Ok(had)
    }

    /// The file that says the player's own keys.
    pub fn own_text(&self) -> String {
        let line = |b: &Binding| format!("{} {} {}\n", b.command, b.modifier, b.key);
        HEAD.to_owned() + &self.own.iter().map(line).collect::<String>()
    }

    /// Whether the player has any keys of their own.
    pub fn has_own(&self) -> bool {
        !self.own.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{keys, m2};
    use super::super::{OWN_LOOK_AROUND, OWN_PAGE_UNITS, OWN_WALK_STRAIGHT};
    use super::*;
    use parkan_formats::controls::Action;
    use parkan_sim::input::{Hands, Pilot};
    use parkan_sim::motion::Body;

    const FORWARD: &str = "CMD_OBJ_MOVE_FORWARD";
    const MAP: (&str, &str, &str) = ("CMD_JAMES_SATELLITE_MAP", NO_MODIFIER, "SCAN_M");
    const SAVE: (&str, &str, &str) = ("CMD_QUICK_SAVE", NO_MODIFIER, "SCAN_F7");

    fn chords<'a>(k: &'a Keys, command: &str) -> Vec<&'a str> {
        k.bound().filter(|b| b.command == command).map(|b| b.key.as_str()).collect()
    }

    #[test]
    fn a_command_has_the_players_keys_and_none_of_its_own_and_the_rest_keep_theirs() {
        let text = "// mine\n\nCMD_OBJ_MOVE_FORWARD SCAN_NULL SCAN_G_UP // an arrow\n\
                    CMD_OBJ_MOVE_FORWARD SCAN_NULL SCAN_I\nCMD_QUICK_SAVE SCAN_NULL SCAN_NULL\n";
        let (k, wrong) = keys(&[SAVE, MAP]).with_own(text);
        assert_eq!(wrong, Vec::<String>::new());
        assert_eq!(chords(&k, FORWARD), ["SCAN_G_UP", "SCAN_I"]);
        assert_eq!(chords(&k, "CMD_QUICK_SAVE"), [""; 0], "left without a key");
        assert_eq!(chords(&k, "CMD_JAMES_SATELLITE_MAP"), ["SCAN_M"]);
        assert_eq!(k.clone().with_own(&k.own_text()).0, k, "the file it writes says the same");
        assert_eq!(k.with_own("").0, keys(&[SAVE, MAP]), "and without one all is as it was");
    }

    #[test]
    fn the_players_key_is_taken_from_what_had_it() {
        // K was the quick save's second key, and W the walk's first.
        let (k, wrong) = keys(&[SAVE, MAP])
            .with_own("CMD_JAMES_SATELLITE_MAP SCAN_NULL SCAN_K\nCMD_OBJ_TURN_LEFT SCAN_NULL SCAN_W");
        assert!(wrong.is_empty());
        assert_eq!(k.command("SCAN_K", |_| false, false), Some(MAP.0));
        assert_eq!(chords(&k, "CMD_QUICK_SAVE"), ["SCAN_F7"]);
        assert_eq!(chords(&k, FORWARD), ["SCAN_G_UP"]);
        let rows = k.table(m2());
        let on_w: Vec<&str> = rows.iter().filter(|r| r.key == "SCAN_W").map(|r| &r.command[..]).collect();
        assert_eq!(on_w, ["MCMD_ROTATE_Z", "MCMD_ROTATE_Z"], "down and up, and no walk");
    }

    #[test]
    fn a_line_that_cannot_be_is_said_and_passed_over_and_the_rest_stand() {
        let text = "CMD_OBJ_MOVE_FORWARD SCAN_NULL SCAN_G_UP\n\
                    CMD_FLY SCAN_NULL SCAN_V\n\
                    CMD_JAMES_SATELLITE_MAP SCAN_NULL SCAN_PROPELLER\n\
                    CMD_JAMES_SATELLITE_MAP SCAN_M\n\
                    CMD_JAMES_SATELLITE_MAP SCAN_NULL SCAN_ESC\n\
                    CMD_JAMES_SATELLITE_MAP SCAN_ALT SCAN_W_ENTER\n\
                    CMD_OBJ_MOVE_BACKWARD SCAN_ALT SCAN_B\n\
                    CMD_OBJ_TURN_LEFT SCAN_NULL SCAN_G_UP\n";
        let (k, wrong) = keys(&[MAP]).with_own(text);
        let lines: Vec<&str> = wrong.iter().map(|w| w.split(':').next().unwrap()).collect();
        assert_eq!(lines, ["line 2", "line 3", "line 4", "line 5", "line 6", "line 7", "line 8"]);
        assert_eq!(wrong[6], "line 8: CMD_OBJ_MOVE_FORWARD has Up already");
        assert_eq!(chords(&k, FORWARD), ["SCAN_G_UP"], "the first to have the key has it");
        assert_eq!(chords(&k, "CMD_OBJ_TURN_LEFT"), ["SCAN_COMMA"]);
        assert_eq!(chords(&k, MAP.0), ["SCAN_M"], "a command no line of which is good keeps its own");
        let junk: String = (0u8..=255).map(char::from).collect();
        assert_eq!(keys(&[MAP]).with_own(&junk).0, keys(&[MAP]));
    }

    #[test]
    fn a_key_given_is_the_commands_only_one_and_is_gone_from_what_had_it() {
        const TURN: &str = "CMD_OBJ_TURN_LEFT";
        let mut k = keys(&[SAVE, MAP]);
        assert_eq!(k.give(MAP.0, None, "SCAN_COMMA").unwrap(), [TURN]);
        assert_eq!((chords(&k, MAP.0), chords(&k, TURN)), (vec!["SCAN_COMMA"], vec![]));
        // The map's own comma is taken in its turn, and M is the map's again.
        assert_eq!(k.give("CMD_QUICK_SAVE", None, "SCAN_COMMA").unwrap(), [MAP.0]);
        assert_eq!(chords(&k, MAP.0), ["SCAN_M"]);
        assert_eq!(chords(&k, "CMD_QUICK_SAVE"), ["SCAN_COMMA"]);
        // And the turn's, as it was: the save has both of its own, and there is nothing to keep.
        assert_eq!(k.give(TURN, None, "SCAN_COMMA").unwrap(), ["CMD_QUICK_SAVE"]);
        assert_eq!(k, keys(&[SAVE, MAP]));
        for (modifier, key) in [(None, "SCAN_ESC"), (None, ALT), (Some(ALT), "SCAN_W_ENTER")] {
            assert!(k.give(MAP.0, modifier, key).is_err(), "{key}");
        }
        assert_eq!(k, keys(&[SAVE, MAP]));
    }

    #[test]
    fn the_example_in_the_keyboard_map_is_read_whole() {
        let page = include_str!("../../../../../CONTROLS.md");
        let example = page.split("```").nth(1).unwrap();
        let (k, wrong) = keys(&[MAP]).with_own(example);
        assert_eq!(wrong, Vec::<String>::new());
        assert_eq!((k.own.len(), chords(&k, MAP.0)), (4, vec!["SCAN_J", "SCAN_M"]));
        for c in super::super::COMMANDS.iter().filter(|c| c.name.starts_with("OWN_")) {
            assert!(page.contains(c.name), "CONTROLS.md does not name {}", c.name);
        }
    }

    #[test]
    fn a_units_table_follows_the_players_keys() {
        let text = "CMD_OBJ_MOVE_FORWARD SCAN_NULL SCAN_G_UP\nOWN_LOOK_AROUND SCAN_NULL SCAN_RCTRL\n\
                    OWN_WALK_STRAIGHT SCAN_NULL SCAN_V\nCMD_JAMES_SATELLITE_MAP SCAN_ALT SCAN_COMMA";
        let (k, wrong) = keys(&[MAP]).with_own(text);
        assert!(wrong.is_empty());
        let rows = k.table(m2());
        let find = |key: &str, pressed: bool| -> Vec<&Action> {
            rows.iter().filter(|r| r.key == key && r.pressed == pressed).collect()
        };
        assert_eq!(find("SCAN_G_UP", true)[0].value, 1.0);
        assert_eq!(find("SCAN_G_UP", false)[0].value, 0.0, "the walk stops as its new key comes up");
        assert!(find("SCAN_W", true).is_empty() && find("SCAN_W", false).is_empty());
        let mouse: Vec<&str> = find("SCAN_MOUSE_X", true).iter().map(|r| r.modifier.as_str()).collect();
        assert_eq!(mouse, [NO_MODIFIER, "SCAN_RCTRL"], "the mouse looks round with the new key held");
        assert!(find("SCAN_LSHIFT", false).is_empty());
        assert_eq!(find("SCAN_RCTRL", false)[0].command, "MCMD_ANGLE_X", "and its coming up centres");
        assert_eq!(find("SCAN_V", true)[0].command, OWN_WALK_STRAIGHT);
        // Alt and the comma open the map and do not turn the hull.
        let comma: Vec<_> = find("SCAN_COMMA", true).iter().map(|r| (&r.modifier[..], r.code())).collect();
        assert_eq!(comma, [(NO_MODIFIER, 4), (ALT, 0)]);
        assert_eq!(k.command("SCAN_COMMA", |m| m == ALT, false), Some(MAP.0));

        let mut body = Body::new(glam::Vec3::ZERO, 0.0);
        let mut pilot = Pilot::new(rows, 100.0);
        let mut spin = |keys: &[(&str, bool)]| {
            let mut hands = Hands { body: &mut body, turret: &mut [0.5; 3], camera: &mut [0.5; 3] };
            keys.iter().for_each(|&(key, down)| pilot.key(key, down, &mut hands));
            body.spin_set[2]
        };
        assert_eq!(spin(&[(ALT, true), ("SCAN_COMMA", true)]), 0.0);
        assert_eq!(spin(&[("SCAN_COMMA", false), (ALT, false), ("SCAN_COMMA", true)]), 0.7);
        assert_eq!(spin(&[(ALT, true), ("SCAN_COMMA", false)]), 0.0, "Alt after it does not hold it down");
    }

    #[test]
    fn a_second_key_in_another_place_is_no_collision() {
        let (k, wrong) =
            keys(&[(OWN_PAGE_UNITS, ALT, "SCAN_W"), (OWN_LOOK_AROUND, NO_MODIFIER, "SCAN_LSHIFT")])
                .with_own("OWN_PAGE_UNITS SCAN_NULL SCAN_W");
        assert!(wrong.is_empty());
        assert_eq!(k.command("SCAN_W", |_| false, true), Some(OWN_PAGE_UNITS));
        assert_eq!(chords(&k, FORWARD)[0], "SCAN_W", "W walks, and turns the page in a command view");
    }
}
