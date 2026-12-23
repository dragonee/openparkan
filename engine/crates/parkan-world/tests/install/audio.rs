//! What is heard: the hero's steps and breath, a door's sounds and a building's ambience.

use crate::common::*;

#[test]
#[ignore = "needs the game install"]
fn the_hero_sounds_its_steps_as_it_runs_and_its_arm_as_a_gun_is_put_away() {
    use parkan_sim::effects::CueKind;

    let (mut play, _) = mission_01_play();
    let tick = 1000.0 / 60.0;
    // The cannon's arm out first: it starts selected and unfolds.
    for _ in 0..120 {
        play.hero.update_input();
        play.tick(tick, [0.0; 2]);
    }
    play.cues.clear();
    play.hero.key("SCAN_W_1", true);
    play.hero.update_input();
    play.hero.key("SCAN_W_1", false);
    for _ in 0..60 {
        play.hero.update_input();
        play.tick(tick, [0.0; 2]);
    }
    let arm: Vec<String> =
        play.cues.iter().filter(|c| c.kind == CueKind::Once).map(|c| c.sound.to_ascii_lowercase()).collect();
    assert!(arm.iter().any(|s| s.starts_with("h_gh")), "deselecting the cannon sounds its arm: {arm:?}");

    play.cues.clear();
    play.hero.key("SCAN_W", true);
    for _ in 0..120 {
        play.hero.update_input();
        play.tick(tick, [0.0; 2]);
    }
    let steps = play.cues.iter().filter(|c| c.sound.to_ascii_lowercase().starts_with("step_h")).count();
    // docs/13: three steps a 0.405 s run cycle, and the first second starts up through
    // walk and transition states.
    assert!(steps >= 6, "{steps} steps in 2 s: {:?}", play.cues.iter().map(|c| &c.sound).collect::<Vec<_>>());
}

#[test]
#[ignore = "needs the game install"]
fn the_heros_breath_loops_once_while_its_steps_are_heard() {
    // docs/11, "How a sound is heard": the breath loops from the hero's first tick, started once
    // and never stopped, 3 m under its mouth.
    let (mut play, _) = mission_01_play();
    let tick = 1000.0 / 60.0;
    play.hero.key("SCAN_W", true);
    for _ in 0..300 {
        play.hero.update_input();
        play.tick(tick, [0.0; 2]);
    }
    let sounds: Vec<String> = play.cues.iter().map(|c| c.sound.to_ascii_lowercase()).collect();
    assert_eq!(sounds.iter().filter(|s| *s == "h_breath.wav").count(), 1, "{sounds:?}");
    assert!(sounds.iter().any(|s| s.starts_with("step_h")), "{sounds:?}");
    let breath =
        play.fx.instances.iter().filter(|(_, i)| i.effect.name.eq_ignore_ascii_case("hero_breath")).count();
    assert_eq!(breath, 1, "the breath's effect runs");
}

#[test]
#[ignore = "needs the game install"]
fn the_factorys_door_sounds_stand_on_their_nodes_origins_the_side_doors_30_8_m_from_the_door() {
    use glam::Vec3;
    use parkan_world::fx::Owner;

    let (mut play, _) = mission_02_play();
    let b = play.buildings.iter().position(|b| b.doors.len() == 3).expect("fr_b_plant's three doors");
    let t = play.buildings[b].target;
    let part_index = play.buildings[b].part;
    // `door_open_01` on each door's node, ids 8000, 8002 and 8004 (docs/13, "A building's
    // load group"). Each takes its node's world matrix as its frame, whose translation is the
    // node's own origin (`Effect.dll:0x1000625a`, `AniMesh.dll:0x10005320`), and their nodes'
    // origins stand 8 m and 30.8 m from the doors themselves.
    for (d, id) in [(0usize, 8000i32), (1, 8002), (2, 8004)] {
        let node = play.buildings[b].doors[d].nodes[0];
        let door = door_centre(&play, t, part_index, node);
        let origin = play.battle.combat.targets[t].parts[part_index].nodes[node].translation;
        let origin = Vec3::new(origin[0] as f32, origin[1] as f32, origin[2] as f32);
        let at: Vec<Vec3> = play.fx.owned(Owner::Building(t, id)).map(|i| i.frame.origin).collect();
        assert_eq!(at.len(), 1, "one open sound on door {d}");
        assert!(
            at[0].distance(origin) < 0.01,
            "door {d}'s sound stands on its node's origin: {at:?} against {origin}"
        );
        if d > 0 {
            assert!(
                (origin.distance(door) - 30.8).abs() < 0.5,
                "the side door's node origin is 30.8 m away: {origin} against {door}"
            );
        }
    }
}

/// A building's ambience hums on: the load group starts `f_bunk_sfx` and its like in time
/// mode 2 over a one-second duration, and their loops run over the whole of *t*, so the wrap
/// at the end of each period must not stop and start them again (docs/11, "Type 2 is a
/// sound"). Mission 03 starts the hero among four bunkers, three computers, a store and a
/// generator, which restarted once a second.
#[test]
#[ignore = "needs the game install"]
fn mission_03s_building_ambiences_start_once_and_are_never_stopped() {
    use parkan_sim::effects::CueKind;

    let (mut play, _) = mission_03_play();
    let mut started: std::collections::BTreeMap<String, usize> = Default::default();
    let mut stopped = Vec::new();
    for _ in 0..(30 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        for c in play.cues.drain(..) {
            let sound = c.sound.to_ascii_lowercase();
            match c.kind {
                CueKind::Loop => *started.entry(sound).or_default() += 1,
                CueKind::Stop => stopped.push(sound),
                _ => {}
            }
        }
    }
    assert_eq!(
        (started.get("f_bunk.wav"), started.get("f_comp.wav"), started.get("f_gener.wav")),
        (Some(&4), Some(&3), Some(&1)),
        "one start each in 30 s: {started:?}"
    );
    assert!(stopped.is_empty(), "and none stopped: {stopped:?}");
}

/// What Mission 01 starts over `seconds` with the hero driven and `held` down, the mouse moved by
/// `mouse` a tick: the play's own sounds, the cockpit's and its voices, by name, each with how many
/// times. Each is one the window would start; a sound that plays on is not told again.
fn started(
    play: &mut parkan_world::play::Play,
    seconds: f32,
    held: &[&str],
    mouse: [f32; 2],
) -> std::collections::BTreeMap<String, usize> {
    use parkan_sim::effects::CueKind;
    use parkan_world::cockpit::Cockpit;
    use parkan_world::hud::{Pages, Space};
    use parkan_world::text::GameFont;

    let game = play.assembly.game.clone();
    let mut cockpit = Cockpit::open(&game, &Pages::open(&game).unwrap(), play).unwrap();
    let fonts = (GameFont::ui(&game, "GAME_FONT").unwrap(), GameFont::ui(&game, "MENU_FONT").unwrap());
    cockpit.ring_since_ms = play.hero.time_ms;
    let mut out: std::collections::BTreeMap<String, usize> = Default::default();
    for scan in held {
        play.key(scan, true);
    }
    for _ in 0..(seconds * 60.0) as usize {
        play.update_input();
        play.tick(1000.0 / 60.0, mouse);
        let now = play.hero.time_ms;
        cockpit.update(play, now);
        let drawn = cockpit.draw(play, Space::new(640.0, 480.0), &fonts.0, &fonts.1, glam::Mat4::IDENTITY);
        let effects = play.cues.drain(..).filter(|c| c.kind != CueKind::Move);
        let effects: Vec<String> =
            effects.map(|c| format!("{:?} {}", c.kind, c.sound.to_ascii_lowercase())).collect();
        let cockpits = drawn.sounds.iter().chain(&drawn.voices).map(|name| format!("cockpit {name}"));
        for name in effects.into_iter().chain(cockpits) {
            *out.entry(name).or_default() += 1;
        }
    }
    for scan in held {
        play.key(scan, false);
    }
    out
}

/// *There is additional unnecessary sound being played on repeat when hero is selected*, the player
/// noted on Mission 01. Two sounds repeat with the hero in hand and nothing else going on. The
/// radar's ping, every 1.5 s, is the game's, found in the recording at multiples of 1.51 s (docs/35,
/// "The sweep ring and its ping"), and is there aboard a bot too. The other was the hero's alone:
/// its breath, `H_breath.wav` looped whole 0.6 m from the eye, which was silent from 2026-09-15 to
/// 2026-12-18; read, it stands 3 m under the mouth at a third of whole, and it sounds so since the
/// player chose the read (docs/11, "How a sound is heard"). Standing, turning and looking about the
/// hero starts the ping and nothing more, its breath one loop started as it comes in, and walking
/// its steps.
#[test]
#[ignore = "needs the game install"]
fn mission_01s_hero_repeats_no_sound_but_the_radars_ping_and_its_steps() {
    let hero = || {
        let (mut play, _) = mission_01_play();
        // Its first two guns' arms come out, and it lands.
        play_for(&mut play, 3.0, |_| {});
        play.cues.clear();
        play
    };
    let ping = |n: usize| std::collections::BTreeMap::from([("cockpit RADAR".to_owned(), n)]);
    for (what, mouse) in [("standing", [0.0, 0.0]), ("turning", [4.0, 0.0]), ("looking down", [0.0, 1.0])] {
        let heard = started(&mut hero(), 60.0, &[], mouse);
        // 60 s of a ring that starts again on the first tick past its 1.5 s.
        assert!((38..=40).contains(&heard["cockpit RADAR"]), "{what}: {heard:?}");
        assert_eq!(heard, ping(heard["cockpit RADAR"]), "{what}");
    }
    let walked = started(&mut hero(), 5.0, &["SCAN_W"], [0.0; 2]);
    let others = walked.keys().filter(|k| !k.starts_with("Once step_h") && *k != "cockpit RADAR");
    assert_eq!(others.count(), 0, "walking: {walked:?}");

    // The same ear hears the breath start as the hero comes in, and never again.
    let (mut play, _) = mission_01_play();
    let heard = started(&mut play, 60.0, &[], [0.0; 2]);
    assert_eq!(heard.get("Loop h_breath.wav"), Some(&1), "one loop, never stopped: {heard:?}");
    assert!(!heard.contains_key("Stop h_breath.wav"), "{heard:?}");
}

/// The hero's breath stands where its block puts it, (0, −3, 0) on its frame of the turret's
/// `H_eff_d`, `_w` and `_h`, whose second axis is the turret's up: 3 m under the mouth and some
/// 3.2 m from the eye, past its near distance of 1 and inside its far of 4, so Direct3D Sound's
/// law has it at about a third of whole (docs/11, "How a sound is heard"). It stood on the
/// frame's origin here before, 0.6 m from the eye and whole, and was kept silent.
#[test]
#[ignore = "needs the game install"]
fn mission_01s_heros_breath_stands_3_m_under_its_mouth_past_its_near_distance() {
    use parkan_sim::effects::CueKind;

    let (mut play, _) = mission_01_play();
    play_for(&mut play, 3.0, |_| {});
    let is_breath = |i: &parkan_sim::effects::Instance| i.effect.name.eq_ignore_ascii_case("hero_breath");
    let breath: Vec<_> = play.cues.iter().filter(|c| c.sound.eq_ignore_ascii_case("h_breath.wav")).collect();
    assert_eq!(breath.len(), 1, "one loop started: {breath:?}");
    let cue = breath[0].clone();
    assert_eq!(cue.kind, CueKind::Loop);
    // Where the loop is told it stands now, the hero landed and still.
    play.cues.clear();
    play_for(&mut play, 0.5, |_| {});
    let eye = play.hero.eye().position;
    let mouth = play.fx.instances.iter().find(|(_, i)| is_breath(i)).expect("the breath runs").1.frame.origin;
    let b = play
        .cues
        .iter()
        .rev()
        .find(|c| c.kind == CueKind::Move && c.key == cue.key)
        .expect("it plays")
        .position;
    // Down the torso, which leans 10° as he stands (docs/30, "Aiming and the camera").
    let down = mouth - b;
    let lean = down.truncate().length().atan2(down.z).to_degrees();
    assert!((down.length() - 3.0).abs() < 0.01 && (lean - 10.0).abs() < 0.5, "{b} under {mouth}, {lean}");
    let d = b.distance(eye);
    assert!(
        cue.near < d && d < cue.far && (3.0..3.5).contains(&d),
        "{d} m from the eye, {} to {}",
        cue.near,
        cue.far
    );
}
