//! What the game calls its keys and its commands: `ScanCode.dsc` and `Command.dsc`
//! (docs/14-controls.md, "The descriptors").

use std::collections::BTreeMap;
use std::path::Path;

use parkan_formats::controls::{Binding, NO_MODIFIER};
use parkan_formats::cursor::latin1;
use parkan_formats::gamedir;

use super::{
    Command, Keys, OWN_LOOK_AROUND, OWN_PAGE_BUILDERS, OWN_PAGE_FACTORY, OWN_PAGE_RESEARCH,
    OWN_PAGE_TRANSPORTS, OWN_PAGE_UNITS, OWN_WALK_STRAIGHT, key_name,
};

/// The engine's own commands, as short as the game's are.
const OWN: [(&str, &str); 7] = [
    (OWN_WALK_STRAIGHT, "Walk straight on/off"),
    (OWN_LOOK_AROUND, "Look around with mouse"),
    (OWN_PAGE_UNITS, "Page of warbots"),
    (OWN_PAGE_TRANSPORTS, "Page of transports"),
    (OWN_PAGE_BUILDERS, "Page of builders"),
    (OWN_PAGE_RESEARCH, "Page of research"),
    (OWN_PAGE_FACTORY, "Page of factory"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    keys: BTreeMap<String, String>,
    commands: BTreeMap<String, String>,
}

/// A descriptor's names, each with its words: a name, blanks, and the rest of the line.
fn descriptor(text: &str) -> BTreeMap<String, String> {
    let line = |l: &str| {
        let (name, words) = l.trim().split_once(char::is_whitespace)?;
        Some((name.to_owned(), words.trim().to_owned()))
    };
    text.lines().filter_map(line).collect()
}

impl Words {
    /// The install's words, and none for a file it has not.
    pub fn open(game: &Path) -> Words {
        let read = |name: &str| {
            let data = gamedir::resolve(game, name).and_then(|p| std::fs::read(p).ok());
            descriptor(&latin1(&data.unwrap_or_default()))
        };
        Words { keys: read("ScanCode.dsc"), commands: read("Command.dsc") }
    }

    /// A key or a chord: `F12`, `Alt+W`.
    pub fn chord(&self, b: &Binding) -> String {
        let key = |scan: &str| self.keys.get(scan).map_or(key_name(scan), String::as_str).to_owned();
        match b.modifier.as_str() {
            NO_MODIFIER => key(&b.key),
            modifier => format!("{}+{}", key(modifier), key(&b.key)),
        }
    }

    /// The first key `command` has, if it has one, as the game puts it into *Press %s to close*.
    pub fn key_of(&self, keys: &Keys, command: &str) -> Option<String> {
        keys.of(command).next().map(|b| self.chord(b))
    }

    /// A command, the engine's own in the engine's words.
    pub fn command(&self, c: &Command) -> String {
        let own = || OWN.iter().find(|(name, _)| *name == c.name).map_or(c.what, |&(_, words)| words);
        self.commands.get(c.name).map_or_else(own, String::as_str).to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keys::{ALT, binding, command};

    #[test]
    fn a_key_and_a_command_are_in_the_installs_words_or_else_the_engines() {
        let words = Words {
            keys: descriptor("        SCAN_NULL       \r\n        SCAN_G_PGUP     PgUp\r\n"),
            commands: descriptor("\tCMD_QUICK_SAVE \t\t\tQuick save\r\n\r\n"),
        };
        assert_eq!(words.chord(&binding("", NO_MODIFIER, "SCAN_G_PGUP")), "PgUp");
        assert_eq!(words.chord(&binding("", ALT, "SCAN_G_PGDN")), "Alt+Page Down");
        assert_eq!(words.command(command("CMD_QUICK_SAVE").unwrap()), "Quick save");
        let own = command(crate::keys::OWN_PAGE_FACTORY).unwrap();
        assert_eq!(words.command(own), "Page of factory");
        let no_words = command("CMD_PAGER").unwrap();
        assert_eq!(words.command(no_words), no_words.what);
    }
}
