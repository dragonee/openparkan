//! The keys, as the install's own files bind them.

use parkan_formats::gamedir;
use parkan_world::keys;

#[test]
#[ignore = "reads the original game: set PARKAN_DIR"]
fn every_key_the_install_binds_to_a_command_the_engine_answers_is_in_the_keyboard_map() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let page = include_str!("../../../../../CONTROLS.md");
    let bound = keys::bound(&game);
    for b in &bound {
        let command = keys::command(&b.command).unwrap();
        let row = keys::row_of(page, command).unwrap();
        let chord = format!("`{}`", keys::chord_name(b));
        assert!(row.contains(&chord), "CONTROLS.md has not {chord} for {}: {row}", b.command);
    }
    for c in keys::COMMANDS {
        assert!(bound.iter().any(|b| b.command == c.name), "nothing runs {}", c.name);
    }
}
