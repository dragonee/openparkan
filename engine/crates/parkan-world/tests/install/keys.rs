//! The keys, as the install's own files bind them.

use parkan_formats::{controls, gamedir};
use parkan_world::keys;

fn install() -> std::path::PathBuf {
    gamedir::find(None).expect("a Parkan install: set PARKAN_DIR")
}

/// The first key the engine's list has for each command, against the game's defaults, the files
/// its *Customize controls* restores: the same, but for the walk and the climb, whose keys there
/// are the second ones here, and for the three those make room for.
#[test]
#[ignore = "reads the original game: set PARKAN_DIR"]
fn the_engines_list_is_the_games_defaults_with_the_left_hand_on_the_letters() {
    let game = install();
    let mut differ = Vec::new();
    for file in ["ui_hero_d.man", "ui_bots_d.man", "ui_hq_d.man", "ui_other_d.man"] {
        let path = gamedir::resolve(&game, file).unwrap();
        for b in controls::bindings(&std::fs::read(path).unwrap(), file).unwrap() {
            let Some(c) = keys::command(&b.command) else { continue };
            if b.key.starts_with("SCAN_MOUSE") || c.keys[0] == b.key {
                continue;
            }
            assert_eq!(c.keys.get(1).is_some_and(|k| *k == b.key), c.name.starts_with("CMD_OBJ_MOVE_"));
            differ.push((b.command, b.key));
        }
    }
    differ.sort();
    differ.dedup();
    let differ: Vec<(&str, &str)> = differ.iter().map(|(c, k)| (c.as_str(), k.as_str())).collect();
    assert_eq!(
        differ,
        [
            ("CMD_JAMES_AUTO_DRIVER", "SCAN_A"),
            ("CMD_JAMES_SELECT_FRIEND", "SCAN_F"),
            ("CMD_OBJ_MOVE_BACKWARD", "SCAN_G_DOWN"),
            ("CMD_OBJ_MOVE_DOWN", "SCAN_G_PGDN"),
            ("CMD_OBJ_MOVE_FORWARD", "SCAN_G_UP"),
            ("CMD_OBJ_MOVE_LEFT", "SCAN_G_LEFT"),
            ("CMD_OBJ_MOVE_RIGHT", "SCAN_G_RIGHT"),
            ("CMD_OBJ_MOVE_UP", "SCAN_G_PGUP"),
            ("CMD_REPAIRSYS_ON", "SCAN_R"),
        ]
    );
}

/// The keys that are neither the game's own nor its defaults are in none of its files, for
/// anything.
#[test]
#[ignore = "reads the original game: set PARKAN_DIR"]
fn the_game_binds_none_of_the_second_keys_to_anything() {
    let game = install();
    let second = keys::COMMANDS.iter().filter(|c| !c.name.starts_with("CMD_OBJ_MOVE_"));
    let second: Vec<&str> = second.flat_map(|c| c.keys[1..].iter().copied()).collect();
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

/// An install nobody has changed the keys in is played with the engine's list, and one somebody
/// has with theirs: its tables and `addition.man`.
#[test]
#[ignore = "reads the original game: set PARKAN_DIR"]
fn keys_changed_in_the_game_are_kept_and_unchanged_ones_are_the_engines() {
    let dir = std::env::temp_dir().join(format!("openparkan-keys-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let game = install();
    for name in ["hero.tbl", "m1.tbl", "m2.tbl", "addition.man"] {
        std::fs::copy(gamedir::resolve(&game, name).unwrap(), dir.join(name)).unwrap();
    }
    for set in ["ui_hero", "ui_bots", "ui_hq", "ui_other"] {
        let default = gamedir::resolve(&game, &format!("{set}_d.man")).unwrap();
        for name in [format!("{set}.man"), format!("{set}_d.man")] {
            std::fs::copy(&default, dir.join(name)).unwrap();
        }
    }
    let table = std::fs::read_to_string(dir.join("hero.tbl")).unwrap().replace("SCAN_W ", "SCAN_I ");
    std::fs::write(dir.join("hero.tbl"), table).unwrap();
    assert_eq!(keys::Keys::open(&dir), keys::Keys::listed(), "whatever the tables say");
    std::fs::write(dir.join("ui_hq.man"), "CMD_JAMES_HQ_MOVE_LEFT SCAN_NULL SCAN_J\n").unwrap();
    let theirs = keys::Keys::open(&dir);
    assert!(theirs.of("CMD_OBJ_MOVE_FORWARD").any(|b| b.key == "SCAN_I"));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The whole way from the key to the machine: `=` gives the hero the cruise the keypad's + does.
#[test]
#[ignore = "reads the original game: set PARKAN_DIR"]
fn the_second_keys_walk_the_hero_as_the_first_do() {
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
    let walk = cruise("SCAN_W", "SCAN_W");
    assert_eq!(cruise("SCAN_G_UP", "SCAN_G_UP"), walk);
}

/// The player's keys over the install's own tables: the hero walks with them, and with none of
/// what they took. A file nobody could mean leaves the hero walking with W.
#[test]
#[ignore = "reads the original game: set PARKAN_DIR"]
fn the_hero_walks_with_the_players_keys_and_a_broken_file_leaves_the_games() {
    let game = install();
    let walks = |own: &str, key: &str| {
        let (mut play, _) = super::common::mission_01_play();
        play.set_keys(keys::Keys::open(&game).with_own(own).0).unwrap();
        play.key(key, true);
        let down = play.hero.walker.body.command[1];
        play.key(key, false);
        (down, play.hero.walker.body.command[1])
    };
    let i = "CMD_OBJ_MOVE_FORWARD SCAN_NULL SCAN_I";
    assert_eq!(walks(i, "SCAN_I"), (1.0, 0.0));
    assert_eq!((walks(i, "SCAN_W"), walks(i, "SCAN_G_UP")), ((0.0, 0.0), (0.0, 0.0)));
    assert_eq!(walks("CMD_OBJ_MOVE_FORWARD\n[Keys]\nforward=up\n\u{fffd}", "SCAN_W"), (1.0, 0.0));
    assert_eq!(walks("", "SCAN_Q"), (1.0, 1.0), "the engine's own key goes on");
    assert_eq!(walks("OWN_WALK_STRAIGHT SCAN_NULL SCAN_CAPS", "SCAN_Q"), (0.0, 0.0));
}

#[test]
#[ignore = "reads the original game: set PARKAN_DIR"]
fn the_install_has_words_for_every_command_of_the_games_and_their_keys() {
    let game = install();
    let words = keys::words::Words::open(&game);
    let ours = keys::COMMANDS.iter().filter(|c| c.name.starts_with("CMD_") && words.command(c) == c.what);
    let ours: Vec<&str> = ours.map(|c| c.name).collect();
    assert_eq!(ours, ["CMD_OBJ_STOP", "CMD_QUICK_SAVE", "CMD_QUICK_LOAD"], "which are the game's words too");
    let key = |command: &str| words.key_of(&keys::Keys::open(&game), command);
    assert_eq!(key("CMD_JAMES_MISSION_OBJ").as_deref(), Some("F12"));
    assert_eq!(key("CMD_OBJ_SPEED_MORE").as_deref(), Some("Gray+"));
    assert_eq!(key(keys::OWN_PAGE_UNITS).as_deref(), Some("Alt+W"));
}

/// The box cuts a long message and names the key, and that key's screen has the whole of it, over
/// a world that stands still; Esc, which closes the game menu, closes it.
#[test]
#[ignore = "reads the original game: set PARKAN_DIR"]
fn a_long_message_is_whole_on_the_help_screen_its_box_says_to_open() {
    use parkan_world::cockpit::{Cockpit, help};
    use parkan_world::hud::{Pages, Space};
    use parkan_world::progress::Sender;
    use parkan_world::text::GameFont;

    let game = install();
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let (mut play, _) = super::common::mission_01_play();
    let mut cockpit = Cockpit::open(&game, &Pages::open(&game).unwrap(), &play).unwrap();
    cockpit.help.set_mission(&dir);
    let [font, menu] = ["GAME_FONT", "MENU_FONT"].map(|f| GameFont::ui(&game, f).unwrap());
    let words = |cockpit: &mut Cockpit, play: &parkan_world::play::Play| -> Vec<String> {
        let drawn = cockpit.draw(play, Space::new(640.0, 480.0), &font, &menu, glam::Mat4::IDENTITY);
        drawn.text.into_iter().map(|r| r.text).collect()
    };
    let long = "One two three four five six seven eight nine ten. ".repeat(12) + "The end.";
    cockpit.say(Sender::Training, long, play.hero.time_ms);
    let boxed = words(&mut cockpit, &play);
    assert!(boxed.contains(&"Press F1 to see more".to_owned()), "{boxed:?}");
    assert!(!boxed.iter().any(|l| l.contains("The end.")));

    // Seven more, so that the last is past the first screenful.
    for _ in 0..7 {
        let again = "One two three four five six seven eight nine ten. ".repeat(12);
        cockpit.say(Sender::System, again + "Again.", play.hero.time_ms);
    }
    assert!(play.game_menu());
    cockpit.help.open(true);
    let history = words(&mut cockpit, &play);
    assert!(history.contains(&"Message history".to_owned()));
    assert!(history.contains(&"Message 8 from: System".to_owned()), "its end is shown: {history:?}");
    cockpit.help.scroll(-1000);
    let history = words(&mut cockpit, &play);
    assert!(history.contains(&"Message 1 from: Training assistant".to_owned()));
    assert!(history.iter().any(|l| l.ends_with("The end.")));
    cockpit.help.open_on(help::CONTROLS);
    let controls = words(&mut cockpit, &play);
    for line in ["HUMAN CONTROLS", "Move forward", "W, Up", "To Save, Load or Quit use F3 key."] {
        assert!(controls.contains(&line.to_owned()), "no {line}: {controls:?}");
    }
    cockpit.help.open_on(help::MISSION);
    assert!(words(&mut cockpit, &play).contains(&"Line of Fire.".to_owned()));
    let before = play.hero.time_ms;
    play.tick(1000.0 / 60.0, [0.0; 2]);
    assert_eq!(play.hero.time_ms, before, "the world waits");
    assert!(play.roll_back());
    words(&mut cockpit, &play);
    assert!(!cockpit.help.is_up());
}

/// Every mission's tips are read to the end, with no tag left in them.
#[test]
#[ignore = "reads the original game: set PARKAN_DIR"]
fn every_missions_tips_are_read_and_no_tag_is_left_in_them() {
    use parkan_world::cockpit::help::Help;
    let missions = gamedir::resolve(&install(), "MISSIONS").unwrap();
    let campaigns = gamedir::resolve(&missions, "CAMPAIGN").unwrap();
    let folders = |dir: &std::path::Path| -> Vec<std::path::PathBuf> {
        std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_dir()).collect()
    };
    let mut all = folders(&missions);
    all.extend(folders(&campaigns).iter().flat_map(|c| folders(c)));
    all.retain(|dir| gamedir::resolve(dir, "data.tma").is_some());
    assert_eq!(all.len(), 29);
    let mut with = 0;
    for dir in all {
        let mut help = Help::default();
        help.set_mission(&dir);
        let tips = format!("{help:?}");
        assert!(!tips.contains("<<") && !tips.contains(">>"), "{}", dir.display());
        with += usize::from(!tips.contains("No mission tips"));
    }
    assert_eq!(with, 26);
}
