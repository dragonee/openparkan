//! What the player sets in the menus and the missions they have won, kept in their own folder:
//! an `Iron_3D.ini` of the few keys the engine's menus set and a `MISSIONS/dispatcher.ini`, named
//! and laid out as the game's.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use parkan_formats::{gamedir, userdir};
use parkan_world::settings;
use parkan_world::shell::Settings;
use parkan_world::shell::missions::{COMPLETE, DISPATCHER, Wins, key};

const SECTION: &str = "CS";
/// The game's own key for what its window is: 0 fullscreen, anything else a window
/// (`iron3d.dll:0x100a0939`).
const WINDOW_MODE: &str = "WINDOW_MODE";

/// The player's own settings; for those never set, the install's game level and its music on or
/// off, and whole volumes.
///
/// DEPARTURE: docs/43-shell.md#the-audio-options--read-and-seen -- the install's own volumes
/// are not taken: they are what the original was last turned to on that machine, against its
/// system's mixer, and this engine plays at the level its files have until the player turns it
/// down here.
pub fn load(game: &Path) -> Settings {
    from(&own(), |key| settings::value(game, SECTION, key))
}

/// The player's own ini, empty without one.
fn own() -> String {
    let own = userdir::resolve(settings::FILE).and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
    String::from_utf8_lossy(&own).into_owned()
}

fn from(own: &str, install: impl Fn(&str) -> Option<String>) -> Settings {
    let number = |v: Option<String>| v.and_then(|v| v.trim().parse::<i64>().ok());
    let set = |key: &str| number(settings::value_in(own, SECTION, key));
    let volume = |key: &str| set(key).map_or(100, |v| v.clamp(0, 100) as u8);
    let or_install = |key: &str, default: i64| set(key).or_else(|| number(install(key))).unwrap_or(default);
    Settings {
        level: or_install("GAME_LEVEL", 1).clamp(0, 2) as usize,
        sounds: volume("SFX_VOLUME"),
        music: volume("CD_VOLUME"),
        play_music: or_install("PLAY_CD_MUSIC", 1) != 0,
    }
}

/// `text`, an ini, with `settings` in it.
fn with(text: &str, s: &Settings) -> String {
    let keys = [
        ("GAME_LEVEL", s.level.to_string()),
        ("SFX_VOLUME", s.sounds.to_string()),
        ("CD_VOLUME", s.music.to_string()),
        ("PLAY_CD_MUSIC", u8::from(s.play_music).to_string()),
    ];
    keys.iter().fold(text.to_owned(), |text, (key, value)| settings::with_value(&text, SECTION, key, value))
}

/// Keep `settings` in the player's folder, its other lines as they were.
pub fn keep(settings: &Settings) -> Result<()> {
    change(userdir::resolve(settings::FILE), |text| with(text, settings))
}

/// Whether the player has the window fullscreen; `None` until they have said.
pub fn fullscreen() -> Option<bool> {
    fullscreen_in(&own())
}

fn fullscreen_in(own: &str) -> Option<bool> {
    let mode = settings::value_in(own, SECTION, WINDOW_MODE)?;
    Some(mode.trim().parse::<i64>().ok()? == 0)
}

/// Keep whether the window is fullscreen.
pub fn keep_fullscreen(on: bool) -> Result<()> {
    change(userdir::resolve(settings::FILE), |text| with_fullscreen(text, on))
}

fn with_fullscreen(text: &str, on: bool) -> String {
    settings::with_value(text, SECTION, WINDOW_MODE, if on { "0" } else { "1" })
}

/// Write `path` again as `changed` has its text, or make it.
fn change(path: Option<PathBuf>, changed: impl Fn(&str) -> String) -> Result<()> {
    let path = path.context("the system names no folder to keep it in")?;
    let text = std::fs::read(&path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, changed(&text)).with_context(|| format!("cannot write {}", path.display()))
}

/// Where wins are kept.
///
/// DEPARTURE: docs/43-shell.md#which-missions-are-open--read -- the game keeps them in the
/// install's own file, which the engine neither writes nor reads: an install need not be writable,
/// and what is in it is how far somebody has come in the game. With `in_game` it is that file.
fn dispatcher(game: &Path, in_game: bool) -> Option<PathBuf> {
    if in_game {
        gamedir::resolve(game, DISPATCHER).or_else(|| Some(game.join(DISPATCHER)))
    } else {
        userdir::resolve(DISPATCHER)
    }
}

/// The missions won so far.
pub fn wins(game: &Path, in_game: bool) -> Wins {
    let text = dispatcher(game, in_game).and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
    Wins::of(&String::from_utf8_lossy(&text))
}

/// The mission at `mission` is won: keep that.
pub fn keep_win(game: &Path, in_game: bool, mission: &str) -> Result<()> {
    change(dispatcher(game, in_game), |text| settings::with_value(text, COMPLETE, &key(mission), "1"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_win_is_kept_beside_the_others_in_the_folder_it_is_told_to() {
        let game = std::env::temp_dir().join(format!("openparkan-wins-{}", std::process::id()));
        let missions = ["MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01", "MISSIONS/Single.02"];
        assert_eq!(wins(&game, true), Wins::default(), "none, with no file");
        let mut all = Wins::default();
        for mission in missions {
            keep_win(&game, true, mission).unwrap();
            all.add(mission);
            assert_eq!(wins(&game, true), all);
        }
        // Once more changes nothing.
        let text = || std::fs::read_to_string(game.join(DISPATCHER)).unwrap();
        let before = text();
        keep_win(&game, true, missions[0]).unwrap();
        assert_eq!(text(), before);
        std::fs::remove_dir_all(&game).unwrap();
    }

    #[test]
    fn what_is_kept_is_what_is_loaded_and_the_rest_comes_from_the_install() {
        let install = |key: &str| match key {
            "GAME_LEVEL" => Some("0".to_owned()),
            "SFX_VOLUME" | "CD_VOLUME" => Some("12".to_owned()),
            _ => None,
        };
        let fresh = from("", install);
        assert_eq!(fresh, Settings { level: 0, sounds: 100, music: 100, play_music: true });
        let set = Settings { level: 2, sounds: 40, music: 0, play_music: false };
        assert_eq!(from(&with("", &set), install), set);
        assert_eq!(from(&with(&with("[TEMP]\nA=1\n", &fresh), &set), install), set);
    }

    #[test]
    fn fullscreen_is_kept_under_the_games_own_key_and_asked_for_until_it_is_set() {
        assert_eq!(fullscreen_in(""), None);
        assert_eq!(fullscreen_in("[CS]\nWINDOW_MODE=\n"), None);
        for on in [false, true] {
            assert_eq!(fullscreen_in(&with_fullscreen("[CS]\nGAME_LEVEL=1\n", on)), Some(on));
        }
        assert_eq!(with_fullscreen("[CS]\nWINDOW_MODE=1\n", true), "[CS]\nWINDOW_MODE=0\n");
    }
}
