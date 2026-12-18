//! A mission's words and voices against the install: `cargo test -- --ignored`.

use parkan_formats::gamedir;
use parkan_world::resources::{self, Messages, Sounds};

/// A RIFF WAVE file whose declared size is the bytes it holds.
fn is_wave(bytes: &[u8]) -> bool {
    bytes.len() > 44
        && &bytes[..4] == b"RIFF"
        && &bytes[8..12] == b"WAVE"
        && u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize + 8 == bytes.len()
}

#[test]
#[ignore = "needs the game install"]
fn mission_01s_objectives_messages_and_sounds_resolve() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();

    // Three primary objectives and no bonus (docs/34, "Objectives and the end of a mission").
    let objectives = resources::objectives(&dir).unwrap();
    let texts: Vec<(&str, bool)> = objectives.iter().map(|o| (o.text.as_str(), o.exempt)).collect();
    assert_eq!(
        texts,
        [
            ("1. Destroy all the targets on the island", false),
            ("2. Capture the neutral warbots", false),
            ("3. Destroy the enemy warbot", false)
        ]
    );

    // Ids 0 to 21, skipping 6 (docs/21): the briefing's lines, then the script's.
    let messages = Messages::load(&game, &dir).unwrap();
    let ids: Vec<i64> = messages.0.iter().map(|m| m.index).collect();
    assert_eq!(ids, (0..=21).filter(|&i| i != 6).collect::<Vec<i64>>());
    let text = resources::text_resources(&game).unwrap();
    for m in &messages.0 {
        assert!(m.text.is_some(), "message {} has no text", m.index);
        let voice = m.voice.as_ref().unwrap_or_else(|| panic!("message {} has no voice", m.index));
        assert!(voice.library.ends_with("voices.lib"), "message {} speaks from {:?}", m.index, voice.library);
    }
    let welcome = messages.get(11).unwrap();
    assert_eq!((welcome.text_id.as_str(), welcome.text.as_deref()), ("T01_I01", text.get("T01_I01")));
    let voice = welcome.voice.as_ref().unwrap();
    assert!(voice.member.eq_ignore_ascii_case("T01_I01.wav"));
    assert!(is_wave(&voice.read().unwrap()), "T01_I01.wav is a whole WAVE file");

    // The game's own voices and words for a completion (docs/34).
    let sounds = Sounds::open(&game, &dir).unwrap();
    let done = sounds.get("VOICE_OBJ_COMPLETE").unwrap();
    assert!(done.member.eq_ignore_ascii_case("vc_obj_cpl.wav") && is_wave(&done.read().unwrap()));
    assert!(sounds.get("VOICE_MISSION_COMPLETE").unwrap().member.eq_ignore_ascii_case("vc_mis_cpl.wav"));
    let strings = resources::game_strings(&game).unwrap();
    assert_eq!(strings.get(&5040).map(String::as_str), Some("Objective is completed"));
    assert_eq!(strings.get(&6170).map(String::as_str), Some("Recieved message is already in history"));

    // The theme loops from sounds.lib; the variations are the day's birds and the night's frogs.
    let ambient = resources::ambient(&game, &dir).unwrap();
    let theme = ambient.theme.unwrap();
    assert!(theme.library.ends_with("sounds.lib") && theme.member.eq_ignore_ascii_case("atm_c1_lp.wav"));
    assert!(is_wave(&theme.read().unwrap()));
    assert_eq!((ambient.default.len(), ambient.day.len(), ambient.night.len()), (0, 5, 2));
    assert!(ambient.day.iter().chain(&ambient.night).all(|s| s.exists()));
}

/// Every mission directory in the install, campaign missions included: those with a
/// `data.tma`.
fn every_mission(game: &std::path::Path) -> Vec<std::path::PathBuf> {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.file_name().is_some_and(|n| n.eq_ignore_ascii_case("data.tma")) {
                out.push(dir.to_path_buf());
            }
        }
    }
    let mut out = Vec::new();
    walk(&gamedir::resolve(game, "MISSIONS").unwrap(), &mut out);
    out.sort();
    out
}

/// The ambient variations' night is the atmosphere's interface 3, slot 6 (docs/34, "Ambient
/// sound"): no `SUN` body up, or the main light's colour not over 1.1 (`Terrain.dll:0x10070710`),
/// the lamps' own test. Over the 17 missions that gather `DAY_` and `NIGHT_` names, each second
/// of one whole cycle, that is night on 69,583 of 107,640 seconds where "no body is up", the
/// engine's stand-in, was on 58,662: the 10,921 between, on 16 of the 17, are 6,023 with the
/// moon up and 4,898 with the sun up and its light not yet or no longer over 1.1, which the
/// stand-in filled from the `DAY_` list. Only C01 Mission 01's never differs.
#[test]
#[ignore = "needs the game install"]
fn the_ambient_night_is_no_body_up_or_a_light_not_over_1_1() {
    use parkan_sim::sky;
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (mut missions, mut seconds, mut night, mut dark) = (0, 0usize, 0usize, 0usize);
    let mut moonlit = 0usize;
    let mut differ: Vec<(String, usize)> = Vec::new();
    for dir in every_mission(&game) {
        let ambient = resources::ambient(&game, &dir).unwrap();
        if ambient.day.is_empty() && ambient.night.is_empty() {
            continue;
        }
        let path = gamedir::resolve(&dir, "sky.ske").expect("every mission has a sky");
        let a =
            parkan_formats::sky::parse(&std::fs::read(&path).unwrap(), &path.display().to_string()).unwrap();
        missions += 1;
        let cycle = sky::cycle_seconds(&a) as usize;
        let mut here = 0;
        for s in 0..cycle {
            let t = s as f64;
            let up = sky::bodies_up(&a, t);
            let is_night = sky::night(&a, t);
            seconds += 1;
            night += usize::from(is_night);
            dark += usize::from(up.is_empty());
            if is_night != up.is_empty() {
                here += 1;
                moonlit += usize::from(up.contains(&sky::Body::Moon));
            }
        }
        if here > 0 {
            differ.push((dir.strip_prefix(&game).unwrap().display().to_string(), here));
        }
    }
    assert_eq!(missions, 17, "the missions with DAY_ and NIGHT_ names");
    assert_eq!((seconds, night, dark), (107_640, 69_583, 58_662), "{differ:?}");
    // Night as read is never day by the stand-in's test the other way round: all it adds is the
    // moon's time and the sun's dim ends.
    assert_eq!((night - dark, moonlit), (10_921, 6_023));
    assert_eq!(differ.len(), 16, "{differ:?}");
    assert!(!differ.iter().any(|(m, _)| m.ends_with("CAMPAIGN.01/Mission.01")), "{differ:?}");
}

/// Which of two descriptors binding one sound name the game plays (docs/34, "Messages"): the
/// resource manager asks its sound list from the head, `ui/game_resources.cfg` first and the
/// mission's `mission.cfg` after it (`services.dll:0x1000a520`, `iron3d.dll:0x1005c887`,
/// `0x1005f7fd`). The order decides nothing in the install: no name a mission's sound
/// descriptors bind is bound by `ui/game_resources.cfg` or twice in its own file. The control is
/// the two interface files, which bind three names alike.
#[test]
#[ignore = "needs the game install"]
fn no_sound_name_of_a_mission_is_bound_twice() {
    use std::collections::BTreeMap;
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    // Each sound descriptor's names, a name written twice in one descriptor taken once (its
    // second line, `map[name] = sound`, docs/20): (descriptor, name, library, member).
    let names = |path: Option<std::path::PathBuf>| -> Vec<(usize, String, String, String)> {
        let Some(path) = path.filter(|p| p.is_file()) else { return Vec::new() };
        let blocks = parkan_formats::cfg::parse(&std::fs::read(&path).unwrap());
        let mut out = Vec::new();
        let sounds = parkan_formats::resources::descriptors(&blocks)
            .into_iter()
            .filter(|d| d.type_id.is_some_and(|t| resources::SOUND_TYPES.contains(&t)));
        for (i, d) in sounds.enumerate() {
            let mut own: BTreeMap<String, String> = BTreeMap::new();
            for (k, v) in d.bindings {
                own.insert(k.to_lowercase(), v.to_lowercase());
            }
            out.extend(own.into_iter().map(|(k, v)| (i, k, d.library.to_lowercase(), v)));
        }
        out
    };
    let ui: BTreeMap<String, (String, String)> = names(gamedir::resolve(&game, "ui/game_resources.cfg"))
        .into_iter()
        .map(|(_, k, l, v)| (k, (l, v)))
        .collect();
    let menu = names(gamedir::resolve(&game, "ui/menu_resources.cfg"));
    let both: Vec<_> = menu.iter().filter(|(_, k, _, _)| ui.contains_key(k)).collect();
    assert_eq!((ui.len(), menu.len(), both.len()), (56, 7, 3), "{both:?}");
    assert!(both.iter().all(|(_, k, l, v)| ui[k] == (l.clone(), v.clone())), "bound alike: {both:?}");
    let (mut missions, mut bound, mut twice) = (0, 0, 0);
    for dir in every_mission(&game) {
        let own = names(gamedir::resolve(&dir, "mission.cfg"));
        missions += 1;
        bound += own.len();
        let mut seen = std::collections::BTreeSet::new();
        for (_, k, _, _) in &own {
            twice += usize::from(ui.contains_key(k)) + usize::from(!seen.insert(k.clone()));
        }
    }
    assert_eq!(missions, 29);
    assert_eq!((bound, twice), (415, 0));
}
