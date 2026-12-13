//! The keys, as the install's own files bind them.

use parkan_formats::{controls, gamedir};
use parkan_world::keys;

#[test]
#[ignore = "reads the original game: set PARKAN_DIR"]
fn every_key_the_install_binds_to_a_command_the_engine_answers_is_in_the_keyboard_map() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let page = include_str!("../../../../../CONTROLS.md");
    let keys = keys::Keys::open(&game);
    for b in keys.bound() {
        let command = keys::command(&b.command).unwrap();
        let row = keys::row_of(page, command).unwrap();
        let chord = format!("`{}`", keys::chord_name(b));
        assert!(row.contains(&chord), "CONTROLS.md has not {chord} for {}: {row}", b.command);
    }
    for c in keys::COMMANDS {
        assert!(keys.bound().any(|b| b.command == c.name), "nothing runs {}", c.name);
    }
}

/// "Collides with nothing the game binds": in none of its twelve binding files, the defaults
/// nobody plays with among them, nor in a table.
#[test]
#[ignore = "reads the original game: set PARKAN_DIR"]
fn the_game_binds_none_of_the_second_keys_to_anything() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let first: Vec<_> = keys::Keys::of_the_game(&game).bound().cloned().collect();
    let all = keys::Keys::open(&game);
    let second: Vec<&str> = all.bound().filter(|b| !first.contains(b)).map(|b| b.key.as_str()).collect();
    assert_eq!(second.len(), 7, "{second:?}");
    let mut files = 0;
    for entry in std::fs::read_dir(&game).unwrap() {
        let path = entry.unwrap().path();
        let keys: Vec<String> = match path.extension().and_then(|e| e.to_str()) {
            Some("man") => {
                let read = controls::bindings(&std::fs::read(&path).unwrap(), "man").unwrap();
                read.into_iter().map(|b| b.key).collect()
            }
            Some("tbl") => controls::load(&path).unwrap().into_iter().map(|r| r.key).collect(),
            _ => continue,
        };
        files += 1;
        for key in keys {
            assert!(!second.contains(&key.as_str()), "{} has {key}", path.display());
        }
    }
    assert_eq!(files, 15);
}

/// The whole way from the key to the machine: `=` gives the hero the cruise the keypad's + does.
#[test]
#[ignore = "reads the original game: set PARKAN_DIR"]
fn the_second_cruise_keys_walk_the_hero_as_the_keypads_do() {
    let cruise = |more: &str, stop: &str| {
        let (mut play, _) = super::common::mission_01_play();
        play.key(more, true);
        for _ in 0..120 {
            play.update_input();
            play.tick(1000.0 / 60.0, [0.0; 2]);
        }
        play.key(more, false);
        let walking = play.hero.walker.body.command[1];
        play.key(stop, true);
        (walking, play.hero.walker.body.command[1])
    };
    let keypad = cruise("SCAN_G_PLUS", "SCAN_G_SLASH");
    assert!(keypad.0 > 0.1 && keypad.1 == 0.0, "{keypad:?}");
    assert_eq!(cruise("SCAN_W_PLUS", "SCAN_SLASH"), keypad);
}
