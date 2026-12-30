//! What the player sets in the menus and the missions they have won, kept in their own folder:
//! an `Iron_3D.ini` of the few keys the engine's menus set and a `MISSIONS/dispatcher.ini`, named
//! and laid out as the game's.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use parkan_formats::{gamedir, userdir};
use parkan_world::settings;
use parkan_world::shell::missions::{COMPLETE, DISPATCHER, Wins, key};
use parkan_world::shell::{Picture, Settings};

use crate::window::Size;

const SECTION: &str = "CS";
/// The game's own key for what its window is: 0 fullscreen, anything else a window
/// (`iron3d.dll:0x100a0939`).
const WINDOW_MODE: &str = "WINDOW_MODE";
/// And for its picture's size, which here is the window's when it is not fullscreen.
const WINDOW_SIZE: [&str; 2] = ["DISPLAY_WIDTH", "DISPLAY_HEIGHT"];

/// The player's own settings; for those never set, the install's game level and its music on or
/// off, and whole volumes.
///
/// DEPARTURE: docs/43-shell.md#the-audio-options -- the install's own volumes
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
    change(userdir::resolve(settings::FILE).as_deref(), |text| with(text, settings))
}

/// What the *Video options* keep; for the window, what the player has said of it ([`window`]).
pub fn picture(game: &Path) -> Picture {
    picture_from(&own(), |key| settings::value(game, SECTION, key))
}

fn picture_from(own: &str, install: impl Fn(&str) -> Option<String>) -> Picture {
    let on = |key: &str, default: bool| {
        let value = settings::value_in(own, SECTION, key).or_else(|| install(key));
        value.and_then(|v| v.trim().parse::<i64>().ok()).map_or(default, |v| v != 0)
    };
    let (default, (fullscreen, size)) = (Picture::default(), window_in(own));
    Picture {
        fullscreen: fullscreen.unwrap_or(default.fullscreen),
        window: size.unwrap_or(default.window),
        reflections: on("REFLECTIONS", default.reflections),
        embm: on("EMBM", default.embm),
        subtitles: on("SUBTITLES", default.subtitles),
    }
}

/// Which of the game's ways water reflects `picture` asks for: `REFLECTIONS` and `EMBM` as its
/// shade copies them, with no test of the device between (`Terrain.dll:0x10046d94`).
pub fn reflections(picture: &Picture) -> parkan_render::terrain::Reflections {
    use parkan_render::terrain::Reflections;
    match (picture.reflections, picture.embm) {
        (false, _) => Reflections::Off,
        (true, false) => Reflections::InFrame,
        (true, true) => Reflections::Shifted,
    }
}

/// Keep all of `picture`.
pub fn keep_picture(picture: &Picture) -> Result<()> {
    change(userdir::resolve(settings::FILE).as_deref(), |text| with_picture(text, picture))
}

fn with_picture(text: &str, p: &Picture) -> String {
    let text = with_window(text, Some(p.fullscreen), Some(p.window));
    [("REFLECTIONS", p.reflections), ("EMBM", p.embm), ("SUBTITLES", p.subtitles)]
        .iter()
        .fold(text, |text, &(key, on)| settings::with_value(&text, SECTION, key, if on { "1" } else { "0" }))
}

/// Whether the player has the window fullscreen, and its size when it is not; each `None` until
/// they have said. The install's are the original's, for the screen that was on.
pub fn window() -> (Option<bool>, Option<Size>) {
    window_in(&own())
}

fn window_in(own: &str) -> (Option<bool>, Option<Size>) {
    let number = |key: &str| settings::value_in(own, SECTION, key)?.trim().parse::<u32>().ok();
    let [width, height] = WINDOW_SIZE.map(number);
    (number(WINDOW_MODE).map(|mode| mode == 0), width.zip(height))
}

/// Keep whether the window is fullscreen, its size, or both.
pub fn keep_window(fullscreen: Option<bool>, size: Option<Size>) -> Result<()> {
    if fullscreen.is_none() && size.is_none() {
        return Ok(());
    }
    change(userdir::resolve(settings::FILE).as_deref(), |text| with_window(text, fullscreen, size))
}

fn with_window(text: &str, fullscreen: Option<bool>, size: Option<Size>) -> String {
    let mode = fullscreen.map(|on| (WINDOW_MODE, u32::from(!on)));
    let size = size.map(|(w, h)| [(WINDOW_SIZE[0], w), (WINDOW_SIZE[1], h)]);
    mode.into_iter().chain(size.into_iter().flatten()).fold(text.to_owned(), |text, (key, value)| {
        settings::with_value(&text, SECTION, key, &value.to_string())
    })
}

/// Write `path` again as `changed` has its text, or make it.
fn change(path: Option<&Path>, changed: impl Fn(&str) -> String) -> Result<()> {
    let path = path.context("the system names no folder to keep it in")?;
    let text = std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, changed(&text)).with_context(|| format!("cannot write {}", path.display()))
}

/// Where wins are kept.
///
/// DEPARTURE: docs/43-shell.md#which-missions-are-open -- the game keeps them in the
/// install's own file, which the engine neither writes nor reads: an install need not be writable,
/// and what is in it is how far somebody has come in the game. With `in_game` it is that file.
pub fn dispatcher(game: &Path, in_game: bool) -> Option<PathBuf> {
    if in_game {
        gamedir::resolve(game, DISPATCHER).or_else(|| Some(game.join(DISPATCHER)))
    } else {
        userdir::resolve(DISPATCHER)
    }
}

/// The missions won so far, as the [`dispatcher`] at `file` has them.
pub fn wins(file: Option<&Path>) -> Wins {
    let text = file.and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
    Wins::of(&String::from_utf8_lossy(&text))
}

/// The mission at `mission` is won: keep that in the [`dispatcher`] at `file`.
pub fn keep_win(file: Option<&Path>, mission: &str) -> Result<()> {
    change(file, |text| settings::with_value(text, COMPLETE, &key(mission), "1"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_win_is_kept_beside_the_others_in_the_folder_it_is_told_to() {
        let game = std::env::temp_dir().join(format!("openparkan-wins-{}", std::process::id()));
        let file = dispatcher(&game, true);
        let file = file.as_deref();
        let missions = ["MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01", "MISSIONS/Single.02"];
        assert_eq!(wins(file), Wins::default(), "none, with no file");
        let mut all = Wins::default();
        for mission in missions {
            keep_win(file, mission).unwrap();
            all.add(mission);
            assert_eq!(wins(file), all);
        }
        // Once more changes nothing.
        let text = || std::fs::read_to_string(game.join(DISPATCHER)).unwrap();
        let before = text();
        keep_win(file, missions[0]).unwrap();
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
    fn the_picture_is_the_players_then_the_installs_then_the_games_own_default() {
        let install = |key: &str| match key {
            "REFLECTIONS" => Some("1".to_owned()),
            // The original's screen is not this window's.
            "WINDOW_MODE" => Some("0".to_owned()),
            "DISPLAY_WIDTH" | "DISPLAY_HEIGHT" => Some("1024".to_owned()),
            _ => None,
        };
        assert_eq!(picture_from("", |_| None), Picture::default());
        assert_eq!(picture_from("", install), Picture { reflections: true, ..Picture::default() });
        let set = Picture {
            fullscreen: true,
            window: (1366, 768),
            reflections: false,
            embm: true,
            subtitles: false,
        };
        assert_eq!(picture_from(&with_picture("[CS]\nGAME_LEVEL=1\n", &set), install), set);
    }

    /// `REFLECTIONS` and `EMBM` pick among the game's three ways of drawing a liquid, and a key the
    /// ini has no line for is 0: without `EMBM` the mirror is in the frame, and without
    /// `REFLECTIONS` there is none.
    #[test]
    fn the_inis_two_keys_pick_how_water_reflects() {
        use parkan_render::terrain::Reflections;
        for (ini, way) in [
            ("[CS]\nREFLECTIONS=1\nEMBM=1\n", Reflections::Shifted),
            ("[CS]\nREFLECTIONS=1\nEMBM=0\n", Reflections::InFrame),
            ("[CS]\nREFLECTIONS=1\n", Reflections::InFrame),
            ("[CS]\nREFLECTIONS=0\nEMBM=1\n", Reflections::Off),
            ("[CS]\nEMBM=1\n", Reflections::Off),
            ("", Reflections::Off),
        ] {
            assert_eq!(reflections(&picture_from(ini, |_| None)), way, "{ini}");
        }
    }

    #[test]
    fn the_window_is_kept_under_the_games_own_keys_and_nothing_is_said_of_it_until_it_is() {
        assert_eq!(window_in(""), (None, None));
        assert_eq!(window_in("[CS]\nWINDOW_MODE=\nDISPLAY_WIDTH=800\n"), (None, None));
        let size = Some((1366, 768));
        for on in [false, true] {
            let text = with_window("[CS]\nGAME_LEVEL=1\n", Some(on), size);
            assert_eq!(window_in(&text), (Some(on), size));
            assert_eq!(window_in(&with_window(&text, Some(!on), None)), (Some(!on), size));
            assert_eq!(window_in(&with_window(&text, None, Some((800, 600)))), (Some(on), Some((800, 600))));
        }
        let text = "[CS]\nDISPLAY_WIDTH=1920\nDISPLAY_HEIGHT=1080\nWINDOW_MODE=1\n";
        let kept = "[CS]\nDISPLAY_WIDTH=640\nDISPLAY_HEIGHT=480\nWINDOW_MODE=0\n";
        assert_eq!(with_window(text, Some(true), Some((640, 480))), kept);
    }
}
