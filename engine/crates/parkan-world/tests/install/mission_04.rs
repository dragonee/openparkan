//! Mission 04's own run: its objectives, its teleport and its two ways to win.

use crate::common::*;
use parkan_formats::gamedir;

/// Mission 04's Main Teleport's hall way (docs/27, "What the building is"): from the third
/// exit (vertex 10) up the stair to the pod (12); from the arc's east end (4) to its in place
/// (6); and in the chamber from where the in place lands a hero (3) past 1 and 2 to the out
/// place (0), in the world. Between 1 and 2 the chamber's ramp climbs to a corner at (1151.0,
/// 1269.5) and the way straight on runs up the 45° side of the next step, a face without the
/// floor's flag: its push, made level, holds a walker off it, so the hero keeps to the ramp.
pub(crate) const TELEPORT_POD_ROUTE: [[f32; 2]; 3] = [[1189.4, 1226.7], [1186.5, 1229.9], [1178.3, 1238.9]];

pub(crate) const TELEPORT_ARC_ROUTE: [[f32; 2]; 2] = [[1178.7, 1288.7], [1155.1, 1267.2]];

pub(crate) const TELEPORT_CHAMBER_ROUTE: [[f32; 2]; 4] =
    [[1142.7, 1270.8], [1152.0, 1272.0], [1156.2, 1264.6], [1175.3, 1242.1]];

pub(crate) const TELEPORT_LANDING: [f32; 3] = [1126.305, 1254.558, 68.914];

fn tick_for(play: &mut parkan_world::play::Play, seconds: f32) {
    for _ in 0..(seconds * 60.0) as usize {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
}

#[test]
#[ignore = "needs the game install"]
fn mission_04_lists_six_objectives_under_a_repeated_key_and_greets_the_hero_in_route_0() {
    let (mut play, _) = mission_04_play();
    let p = play.progression.as_ref().unwrap();
    let texts = &p.objective_texts;
    assert_eq!(texts.len(), 6, "{texts:?}");
    assert!(texts[3].starts_with("4. Develop") && texts[4].starts_with("5.") && texts[5].starts_with("6."));
    assert!(p.progress.objectives.iter().all(|o| !o.exempt && o.state == 0));
    tick_for(&mut play, 3.0);
    let p = play.progression.as_ref().unwrap();
    assert!(p.progress.played[&9], "T04_I01, the hero in route 0");
    assert!(!p.progress.played[&17] && !p.progress.played[&16]);
}

#[test]
#[ignore = "needs the game install"]
fn mission_04s_hero_climbs_the_teleports_stair_and_its_pod_takes_and_selects_it_opening_nothing() {
    use parkan_world::play::Mode;
    use parkan_world::progress::{Say, Sender};

    let (mut play, m) = mission_04_play();
    let t = object_target(&play, &m, "mtp_m_n1.dat");
    assert_eq!(play.units[t].clan, Some(1), "neutral");
    // The factory selected, as its screen leaves it: its icon on the map is white.
    let plant = object_target(&play, &m, "lplant01.dat");
    play.units[plant].clan = Some(play.player_clan);
    play.select_building(plant);
    // The route messages share one latch, which a run finding the hero in no route opens: out of
    // route 0 for longer than a takt's report and a Mission run take, then outside the third
    // exit, in route 1.
    assert!(play.stand_at(700.0, 700.0, 0.0));
    tick_for(&mut play, 8.0);
    assert!(!play.progression.as_ref().unwrap().progress.areals.holds(0, i64::from(play.hero_id)));
    assert!(play.stand_at(1193.4, 1222.3, 0.74));
    let player = play.player_clan;
    let (_, arrived, next, captured) =
        walk_route(&mut play, &TELEPORT_POD_ROUTE, 30, |p| p.units[t].clan == Some(player));
    let at = play.hero.walker.body.position;
    let arrived = arrived.unwrap_or_else(|| panic!("stopped before vertex {next} of the stair, at {at}"));
    let captured = captured.expect("the pod fired");
    assert!((at.z - 101.6 - 1.4).abs() < 0.5, "on the pod room's floor: {at}");
    let wait = (captured as f32 - arrived as f32) / 60.0;
    assert!((1.0..3.0).contains(&wait), "the pod fired {wait:.2} s after the hero reached it");
    assert!(
        play.says
            .iter()
            .any(|s| matches!(s, Say::Text(Sender::System, text) if text == "Building is captured")),
        "{:?}",
        play.says
    );
    // A main teleport opens no screen (`0x100626f2`), but the opening selects it alone first, as
    // it does every building (`0x100626ba`): in the recording its icon turns white and the
    // factory's light blue on one frame, at 410.43 s.
    assert_eq!(play.mode(), Mode::OnFoot);
    assert_eq!(play.selected, [t]);
    let voice = play.progression.as_ref().unwrap().sound("VOICE_SELECTED").expect("its voice");
    assert_eq!(play.says.iter().filter(|s| **s == Say::Voice(voice.clone())).count(), 2, "both selections");
    tick_for(&mut play, 3.0);
    let p = play.progression.as_ref().unwrap();
    assert_eq!(p.progress.objectives[4].state, 1, "5. Find and capture the Teleport");
    assert!(p.progress.played[&14], "T04_I06");
    assert!(p.progress.played[&17], "T04_H03, the hero in route 1: {:?}", p.progress.played);
    assert_eq!(p.progress.objectives[5].state, 0, "6. is never completed");
    assert_eq!(p.progress.outcome, None, "the capture wins nothing");
}

#[test]
#[ignore = "needs the game install"]
fn standing_on_the_main_teleports_pod_puts_the_hero_on_its_room_floor_over_the_node_and_it_fires() {
    let (mut play, m) = mission_04_play();
    let t = object_target(&play, &m, "mtp_m_n1.dat");
    // The pod room's floor stands 4.4 over the computer node's centre.
    assert!(play.stand_on_pod(t));
    tick_for(&mut play, 4.0);
    let at = play.hero.walker.body.position;
    assert!((at.z - 101.6 - 1.4).abs() < 0.5, "on the pod room's floor: {at}");
    assert_eq!(play.units[t].clan, Some(play.player_clan));
}

/// A unit standing in a building's interior takes no sunlight (docs/11, "What a light does to a
/// surface"). Standing on a face makes it the building's child at the face's node, and the attach
/// sets the agent's byte `+0x200` from bit 0 of that node's stream-1 flags
/// (`AniMesh.dll:0x10007300`-`0x10007367`), under which the mesh's draw has the shade pass over
/// the sky's light manager. Bit 0 is the interior: the `i*` nodes. The landscape the hero starts
/// on is no mesh's, and a building's `o*` node carries no bit 0: the main teleport's pod floor,
/// `o09_0_m1o1`, is one.
#[test]
#[ignore = "needs the game install"]
fn the_hero_on_a_buildings_interior_floor_takes_no_sunlight_and_on_its_pod_floor_does() {
    use parkan_formats::mesh::NODE_INTERIOR;
    let (mut play, m) = mission_04_play();
    tick_for(&mut play, 1.0);
    assert!(!play.sunless(None), "on the landscape");
    let t = object_target(&play, &m, "mtp_m_n1.dat");
    assert!(play.stand_on_pod(t));
    tick_for(&mut play, 4.0);
    let (b, _) = play.hero.walker.ground.and_then(|h| h.solid).expect("on a building's floor");
    assert_eq!(b, t, "the teleport's");
    assert!(!play.sunless(None), "the pod floor is an exterior node");
    // The level floor of an interior node, wide enough to stand on, in any building of the map.
    let floor = play
        .ground
        .solids
        .iter()
        .enumerate()
        .filter(|(b, s)| s.ground && play.units[*b].kind == parkan_formats::mission::KIND_BUILDING)
        .flat_map(|(b, s)| s.nodes.iter().map(move |n| (b, n)))
        .filter(|(b, n)| {
            play.battle.combat.targets[*b].parts[n.part].mesh.nodes[n.node].flags & NODE_INTERIOR != 0
        })
        .flat_map(|(b, n)| n.faces.clone().map(move |f| (b, f)))
        .find(|&(b, f)| {
            let face = &play.ground.solids[b].faces[f];
            let area = (face.b - face.a).cross(face.c - face.a).length() / 2.0;
            face.normal.z > 0.99 && area > 20.0
        })
        .expect("an interior floor");
    let face = play.ground.solids[floor.0].faces[floor.1];
    let centre = (face.a + face.b + face.c) / 3.0;
    assert!(play.stand_below(centre.x, centre.y, centre.z + 1.0, 0.0));
    tick_for(&mut play, 1.0);
    let (b, _) = play.hero.walker.ground.and_then(|h| h.solid).expect("on the floor");
    assert_eq!(b, floor.0);
    assert!(play.sunless(None), "an interior node's floor");
}

#[test]
#[ignore = "needs the game install"]
fn mission_04s_teleport_arc_sends_the_hero_down_only_while_the_player_holds_it_and_every_generator() {
    let (mut play, m) = mission_04_play();
    let t = object_target(&play, &m, "mtp_m_n1.dat");
    let generator = object_target(&play, &m, "gener01.dat");
    let player = play.player_clan;
    assert_eq!(play.units[generator].clan, Some(player), "Mission 04's one generator");
    // A neutral teleport's three fields stand at their own mode 0, drawing nothing.
    let fields = |play: &mut parkan_world::play::Play| -> Vec<u32> {
        (2000..=2002)
            .map(|id| play.fx.owned(parkan_world::fx::Owner::Building(t, id)).next().expect("a field").mode)
            .collect()
    };
    tick_for(&mut play, 1.0);
    assert_eq!(fields(&mut play), [0, 0, 0]);
    // Under the arc of a neutral teleport nothing happens.
    assert!(play.stand_at(1184.0, 1293.5, 0.84));
    let (_, arrived, _, sent) =
        walk_route(&mut play, &TELEPORT_ARC_ROUTE, 20, |p| p.hero.walker.body.position.z < 90.0);
    assert!(arrived.is_some() && sent.is_none(), "{}", play.hero.walker.body.position);
    // The player's teleport beside a generator of another clan: still nothing.
    play.units[t].clan = Some(player);
    play.units[generator].clan = Some(1);
    tick_for(&mut play, 1.0);
    assert!(play.hero.walker.body.position.z > 100.0);
    assert_eq!(fields(&mut play), [0, 0, 0], "no power");
    // Every generator the player's: the next place tick puts the hero on the landing vertex,
    // turned as it was.
    play.units[generator].clan = Some(player);
    let yaw = play.hero.walker.body.yaw;
    let mut ticks = 0;
    while play.hero.walker.body.position.z > 90.0 && ticks < 60 {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        ticks += 1;
    }
    let at = play.hero.walker.body.position;
    assert!(ticks <= 9, "moved {ticks} ticks after the generator came back, to {at}");
    assert!(at.distance(glam::Vec3::from_array(TELEPORT_LANDING)) < 0.05, "on vertex 3: {at}");
    assert!((play.hero.walker.body.yaw - yaw).abs() < 1e-4, "turned as it was");
    // It drops to the chamber's floor under the landscape.
    tick_for(&mut play, 1.5);
    let ground = play.hero.walker.ground.expect("on a floor");
    assert!(ground.solid.is_some_and(|(s, _)| s == t), "the teleport's own floor: {ground:?}");
    assert!((ground.point.z - 65.6).abs() < 1.0, "the chamber's floor: {ground:?}");
    // The in places' byte has switched every class-25 item the building has, whoever stands
    // where: all three fields loop, the one on `o01`, which no place's node names, among them
    // (docs/13, "A building's load group").
    assert_eq!(fields(&mut play), [2, 2, 2], "powered");
    play.units[generator].clan = Some(1);
    tick_for(&mut play, 4.0);
    assert_eq!(fields(&mut play), [0, 0, 0], "and off again once the generator is lost");
}

/// A generator burnt out shuts its teleport for good (docs/27, "Teleport in"). Shot under a
/// fifth of its life it burns its last part first and node 0 last, ten seconds on, and its owner
/// word reads `0xfffe`; its shell stays in queue 3, and the in place's walk, which compares every
/// generator's word with the hero's, ends at it: the arc sends nobody down and the in places'
/// byte, the same walk, puts the fields out. The word is one-way, so the hero on the shell's pod
/// gives it back to nobody.
#[test]
#[ignore = "needs the game install"]
fn mission_04s_teleport_shuts_for_good_once_its_one_generator_has_burnt_out() {
    let (mut play, m) = mission_04_play();
    let t = object_target(&play, &m, "mtp_m_n1.dat");
    let generator = object_target(&play, &m, "gener01.dat");
    let player = play.player_clan;
    assert_eq!(play.units[generator].clan, Some(player), "Mission 04's one generator");
    play.units[t].clan = Some(player);
    let fields = |play: &mut parkan_world::play::Play| -> Vec<u32> {
        (2000..=2002)
            .map(|id| play.fx.owned(parkan_world::fx::Owner::Building(t, id)).next().expect("a field").mode)
            .collect()
    };
    tick_for(&mut play, 2.0);
    assert_eq!(fields(&mut play), [2, 2, 2], "powered while the player holds the generator");

    // Its parts shot down from the first, node 0 left, to 0.19 of the whole.
    let (_, full) = play.battle.combat.targets[generator].life_totals();
    let order = play.battle.combat.targets[generator].life_order();
    let mut left = play.battle.combat.targets[generator].life_totals().0;
    for &(p, n) in order.iter().skip(1) {
        let life = play.battle.combat.targets[generator].parts[p].life.as_ref().unwrap().nodes[n].life;
        let take = (left - 0.19 * full).min(life);
        if take <= 0.0 {
            continue;
        }
        play.battle.combat.targets[generator].parts[p].life.as_mut().unwrap().lose(n, take);
        left -= take;
    }
    tick_for(&mut play, 12.0);
    let shell = &play.battle.combat.targets[generator];
    assert!(shell.alive && shell.marked(), "burnt out, a shell");
    assert_eq!(play.units[generator].clan, None, "nobody's");
    assert_eq!(fields(&mut play), [0, 0, 0], "the fields out");

    // Under the arc nothing happens.
    assert!(play.stand_at(1184.0, 1293.5, 0.84));
    let (_, arrived, _, sent) =
        walk_route(&mut play, &TELEPORT_ARC_ROUTE, 20, |p| p.hero.walker.body.position.z < 90.0);
    assert!(arrived.is_some() && sent.is_none(), "{}", play.hero.walker.body.position);

    // The hero on the shell's pod: still nobody's power, and still shut.
    assert!(play.stand_on_pod(generator));
    tick_for(&mut play, 5.0);
    assert!(play.battle.combat.targets[generator].marked());
    assert!(play.stand_at(1184.0, 1293.5, 0.84));
    let (_, arrived, _, sent) =
        walk_route(&mut play, &TELEPORT_ARC_ROUTE, 20, |p| p.hero.walker.body.position.z < 90.0);
    assert!(arrived.is_some() && sent.is_none(), "for good: {}", play.hero.walker.body.position);
    assert_eq!(fields(&mut play), [0, 0, 0]);
}

#[test]
#[ignore = "needs the game install"]
fn mission_04_is_won_once_as_the_hero_walks_up_the_teleports_chamber_to_its_field() {
    use parkan_world::progress::{Say, VOICE_MISSION_COMPLETE};

    let (mut play, m) = mission_04_play();
    let t = object_target(&play, &m, "mtp_m_n1.dat");
    let player = play.player_clan;
    play.units[t].clan = Some(player);
    let [x, y, z] = TELEPORT_LANDING;
    assert!(play.stand_below(x, y, z, 0.79), "the chamber under the landscape");
    let (_, _, next, won) = walk_route(&mut play, &TELEPORT_CHAMBER_ROUTE, 20, |p| {
        p.progression.as_ref().unwrap().progress.outcome.is_some()
    });
    let won =
        won.unwrap_or_else(|| panic!("heading for point {next}, at {}", play.hero.walker.body.position));
    // The recording's hero reaches the field 4.6 s after the chamber: 68.8 m, less the place's 5.
    let seconds = won as f32 / 60.0;
    eprintln!("won {seconds:.2} s up the chamber");
    assert!((3.5..7.0).contains(&seconds), "won {seconds:.2} s up the chamber");
    play.hero.key("SCAN_W", false);
    let p = play.progression.as_ref().unwrap();
    assert_eq!(p.progress.outcome, Some(true));
    assert_eq!(p.progress.objectives[5].state, 0, "won with the sixth objective open");
    assert!(p.panel().is_some_and(|panel| panel.won));
    let voice = p.sound(VOICE_MISSION_COMPLETE).expect("its voice");
    let wins = |says: &[Say]| says.iter().filter(|s| **s == Say::Voice(voice.clone())).count();
    assert_eq!(wins(&play.says), 1);
    // Standing on at the field raises the handler each place tick; a repeated outcome is silent.
    tick_for(&mut play, 2.0);
    assert_eq!(wins(&play.says), 1);
}

/// Turns the driven bot's turret toward `to` with mouse counts, as a player does, so that its
/// hull comes round under it; W flies it on while it is farther than `near`, and R and F hold it
/// `above` over the higher of the ground below and 40 m ahead. Whether it got there.
fn fly_to(
    play: &mut parkan_world::play::Play,
    to: glam::Vec2,
    near: f32,
    above: f32,
    seconds: usize,
) -> bool {
    fly_at(play, to, near, 3.0, seconds, |play, way| {
        let at = play.driven().walker.body.position.truncate();
        let ground = |p: glam::Vec2| play.ground.below(p.x, p.y, 1.0e5).map_or(0.0, |h| h.point.z);
        ground(at).max(ground(at + way.normalize_or_zero() * 40.0)) + above
    })
}

/// [`fly_to`] at the height `height` asks, the way left given, R and F pressed once it is more
/// than `slack` off.
fn fly_at(
    play: &mut parkan_world::play::Play,
    to: glam::Vec2,
    near: f32,
    slack: f32,
    seconds: usize,
    height: impl Fn(&parkan_world::play::Play, glam::Vec2) -> f32,
) -> bool {
    use std::f32::consts::{PI, TAU};
    let wrap = |a: f32| (a + PI).rem_euclid(TAU) - PI;
    let heading = |v: glam::Vec2| (-v.x).atan2(v.y);
    let mut held = [false; 3];
    let mut there = false;
    for _ in 0..(seconds * 60) {
        let body = play.driven().walker.body.position;
        let way = to - body.truncate();
        there = way.length() <= near;
        let want = height(play, way);
        let keys = [!there, body.z < want - slack, body.z > want + slack];
        for (i, key) in ["SCAN_W", "SCAN_R", "SCAN_F"].into_iter().enumerate() {
            if held[i] != keys[i] {
                play.key(key, keys[i]);
            }
        }
        held = keys;
        if there {
            break;
        }
        let look = play.eye().forward.truncate();
        let counts = (-wrap(heading(way) - heading(look)) * 40.0).clamp(-25.0, 25.0);
        play.update_input();
        play.tick(1000.0 / 60.0, [counts, 0.0]);
    }
    for (i, key) in ["SCAN_W", "SCAN_R", "SCAN_F"].into_iter().enumerate() {
        if held[i] {
            play.key(key, false);
        }
    }
    there
}

#[test]
#[ignore = "needs the game install"]
fn mission_04_is_won_by_the_hq_the_helicopters_captures_research_a_large_flyer_and_the_teleport() {
    use parkan_world::cockpit::Cockpit;
    use parkan_world::cockpit::factory::Click;
    use parkan_world::hud::Pages;
    use parkan_world::play::Mode;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (mut play, m, hq) = mission_04_aboard_the_hq();
    let player = play.player_clan;
    let heli = object_target(&play, &m, "tut4_f1.dat");
    let plant = object_target(&play, &m, "lplant01.dat");
    let centre = object_target(&play, &m, "einst01.dat");
    let teleport = object_target(&play, &m, "mtp_m_n1.dat");
    let objectives = |p: &parkan_world::play::Play| {
        p.progression.as_ref().unwrap().progress.objectives.iter().map(|o| o.state).collect::<Vec<_>>()
    };
    let seconds = |p: &parkan_world::play::Play| (p.hero.time_ms / 1000.0) as f32;
    let tick = 1.0 / 60.0;

    // One Enter took and boarded the HQ; a second, aboard, opens its command view.
    assert_eq!(play.mode(), Mode::Driving(hq));
    command_frames(&mut play, 60, |_| {});
    press_enter(&mut play);
    assert_eq!(play.mode(), Mode::HqCommand(hq));
    // The Mission handler, every 2 s, completes the first objective.
    command_frames(&mut play, 150, |_| {});
    assert_eq!(objectives(&play)[0], 1, "1. Capture the mobile HQ");

    // The Battle units page gives the helicopter Search and capture: the Large Factory, then the
    // Research Center.
    play.commander.units = vec![heli];
    play.select_unit_alone(heli);
    play.hq_command(2).expect("Search and capture");
    // The hall-way vertices of the factory it counts itself at, in turn, until the factory is
    // taken.
    let mut way: Vec<usize> = Vec::new();
    // Its opening escape comes first, over within a minute (`play_out_escape`), and the two captures
    // about 165 s after it. The recording's own times for them are pinned from its own start in
    // `squad`.
    for _ in 0..(240 * 60) {
        command_frames(&mut play, 1, |_| {});
        if play.units[plant].clan != Some(player) {
            let on = play.robots.iter().find(|(t, _)| *t == heli).unwrap().1.trail.on;
            if let Some((_, v)) = on.filter(|(b, _)| *b == plant)
                && way.last() != Some(&v)
            {
                way.push(v);
            }
        }
        if play.units[centre].clan == Some(player) {
            break;
        }
    }
    assert_eq!(play.units[plant].clan, Some(player), "the factory is taken");
    // A flyer's way to a pod under a floor is the hall way's, as a walker's (docs/24, "The ground
    // inside a building"): the recording's helicopter goes in by exit 67 at 152 s, and the engine's
    // takes the walker's whole way from it, through the side door and down the stairs and the ramp,
    // the same vertices at the same times whether the floors push it or not.
    assert!(
        [67, 65, 58, 59, 37, 36, 6, 25, 35, 28, 31].iter().all(|v| way.contains(v)),
        "in by exit 67, the side door, the stairs and the ramp: {way:?}"
    );
    assert_eq!(play.units[centre].clan, Some(player), "the research centre is taken");
    play_for(&mut play, 2.5, |_| {});
    assert_eq!(objectives(&play)[1..3], [1, 1]);
    eprintln!("both taken {:.1} s in", seconds(&play));

    // The one row, the Large Battle Turret, researched free in 5 s.
    let rows = play.research_rows();
    assert_eq!(rows.len(), 1);
    assert!(play.order_research(rows[0]));
    play_for(&mut play, 6.0, |_| {});
    assert!(play.research_rows().is_empty(), "researched");

    // The factory's designer: the L-2f with the turret, accepted and built free in a minute.
    let pages = Pages::open(&game).unwrap();
    let mut cockpit = Cockpit::open(&game, &pages, &play).unwrap();
    cockpit.designer.open(&mut play, plant, &cockpit.strings).unwrap();
    for part in ["R_B_02", "e_tur_bb_01"] {
        let session = cockpit.designer.session.as_mut().unwrap();
        assert!(session.fit_part(part, &mut play.assembly, &cockpit.strings), "{part} fits");
    }
    cockpit.designer.click(&mut play, [213.0, 462.0], &cockpit.strings);
    let f = play.factories.iter().position(|f| f.target == plant).unwrap();
    play.factories[f].selected = Some(play.factories[f].projects.len() - 1);
    assert_eq!(play.free_minds(player), 1, "the recording's one free mind");
    play.factory_click(plant, Click::Build);
    assert!(play.factories[f].build.is_some(), "the build starts");
    let before: Vec<usize> = play.robots.iter().map(|(t, _)| *t).collect();
    let mut flyer = None;
    for _ in 0..(70 * 60) {
        play_for(&mut play, tick, |_| {});
        flyer = play.robots.iter().map(|(t, _)| *t).find(|t| !before.contains(t));
        if flyer.is_some() {
            break;
        }
    }
    let flyer = flyer.expect("the large flyer is built");
    play_for(&mut play, 3.0, |_| {});
    assert_eq!(objectives(&play)[3], 1, "4. Develop and build a large flying warbot");

    // A route given while it still counts itself on the factory would be searched over the areals,
    // which no way joins to the HQ's valley, and fail ("Target is unreachable... Fail GoOrder",
    // `Behavior.dll:0x1002b631`): the player lets its escape take it off first.
    let trail =
        |play: &parkan_world::play::Play| play.robots.iter().find(|(t, _)| *t == flyer).unwrap().1.trail.on;
    assert!(trail(&play).is_some(), "made on the factory's hall way");
    let off = (0..60).any(|_| {
        play_for(&mut play, 1.0, |_| {});
        trail(&play).is_none()
    });
    assert!(off, "its escape takes it off the factory");

    // Routed to the HQ; the player leaves the view and the HQ, walks over and boards the flyer.
    let at = play.battle.combat.targets[hq].position;
    play.select_unit_alone(flyer);
    play.dispatch(parkan_sim::orders::Order {
        code: parkan_sim::orders::GO,
        parameter: 0,
        target: parkan_sim::orders::Target::Place(at.to_array()),
    });
    let by_hq = (0..150).any(|_| {
        play_for(&mut play, 1.0, |_| {});
        play.battle.combat.targets[flyer].position.truncate().distance(at.truncate()) < 30.0
    });
    assert!(by_hq, "the flyer comes to the HQ: {}", play.battle.combat.targets[flyer].position);
    // Over there, the go, its only order, leaves a patrol of radius 150 about the HQ (docs/42,
    // "Spreading a group"): the player stands it by to board it.
    play.dispatch(parkan_sim::orders::Order {
        code: parkan_sim::orders::STAYGROUND,
        parameter: 0,
        target: parkan_sim::orders::Target::NotDefined,
    });
    play.roll_back_to_foot();
    assert_eq!(play.mode(), Mode::OnFoot);
    play_for(&mut play, 3.0, |_| {});
    play.hero.key("SCAN_W", true);
    for _ in 0..(30 * 60) {
        let to =
            play.battle.combat.targets[flyer].position.truncate() - play.hero.walker.body.position.truncate();
        if to.length() < 12.0 {
            break;
        }
        play.hero.walker.body.yaw = (-to.x).atan2(to.y);
        play_for(&mut play, tick, |_| {});
    }
    play.hero.key("SCAN_W", false);
    play_for(&mut play, 1.0, |_| {});
    for _ in 0..=play.targets.listed.len() {
        if play.targets.current == Some(flyer) {
            break;
        }
        play.targets.select_next();
    }
    press_enter(&mut play);
    assert_eq!(play.mode(), Mode::Driving(flyer), "aboard the flyer");

    // Flown up onto the Teleport's plateau, set down with F, and left.
    assert!(fly_to(&mut play, glam::Vec2::new(1200.0, 1210.0), 15.0, 30.0, 240), "over the plateau");
    play.key("SCAN_F", true);
    let mut out = false;
    for _ in 0..(20 * 60) {
        play_for(&mut play, tick, |_| {});
        let body = play.driven().walker.body.position;
        let ground = play.ground.below(body.x, body.y, 1.0e5).map_or(0.0, |h| h.point.z);
        if body.z - ground < 11.0 {
            play.key("SCAN_F", false);
            play_for(&mut play, 0.5, |_| {});
            out = play.roll_back();
            if out {
                break;
            }
            play.key("SCAN_F", true);
        }
    }
    assert!(out && play.mode() == Mode::OnFoot, "out by the Teleport");

    // The hero climbs the stair and takes the Teleport's pod: the fifth objective, no win yet.
    let mut stair = vec![[1193.4, 1222.3]];
    stair.extend(TELEPORT_POD_ROUTE);
    let (_, _, _, taken) = walk_route(&mut play, &stair, 60, |p| p.units[teleport].clan == Some(player));
    assert!(taken.is_some(), "the Teleport is taken, the hero at {}", play.hero.walker.body.position);
    play_for(&mut play, 3.0, |_| {});
    assert_eq!(objectives(&play)[4], 1, "5. Find and capture the Teleport");
    assert_eq!(play.progression.as_ref().unwrap().progress.outcome, None);

    // Back down the stair, round its east side to the arc, dropped into the chamber, and up it to
    // the field: the mission is won with the sixth objective open.
    let round = [
        [1186.5, 1229.9],
        [1189.4, 1226.7],
        [1196.0, 1221.0],
        [1204.0, 1236.0],
        [1204.0, 1292.0],
        [1184.0, 1293.5],
    ];
    let mut arc = round.to_vec();
    arc.extend(TELEPORT_ARC_ROUTE);
    let (_, _, _, dropped) = walk_route(&mut play, &arc, 90, |p| p.hero.walker.body.position.z < 90.0);
    assert!(dropped.is_some(), "the arc sends the hero down, at {}", play.hero.walker.body.position);
    play_for(&mut play, 1.5, |_| {});
    let (_, _, _, won) = walk_route(&mut play, &TELEPORT_CHAMBER_ROUTE, 30, |p| {
        p.progression.as_ref().unwrap().progress.outcome.is_some()
    });
    assert!(won.is_some(), "up the chamber, at {}", play.hero.walker.body.position);
    // W is still held, and the hero stops where it has won.
    play_for(&mut play, 1.0, |_| {});
    let stopped = play.hero.walker.body.position;
    play_for(&mut play, 2.0, |_| {});
    let drift = play.hero.walker.body.position.truncate().distance(stopped.truncate());
    assert!(drift < 0.1, "the hero walks on {drift:.1} m after the win");
    let p = play.progression.as_ref().unwrap();
    assert_eq!(p.progress.outcome, Some(true));
    assert_eq!(objectives(&play), [1, 1, 1, 1, 1, 0]);
    eprintln!("won {:.1} s in", seconds(&play));
}

/// An order given over an escape starts as that ends, and sees what it needs from its first takt.
/// Search and capture, clicked as the mission starts, found no building there was to take as the
/// helicopter's escape ended, and sent it to a random point, 900 off by the Teleport, before it
/// turned back for the factory it had picked.
#[test]
#[ignore = "needs the game install"]
fn mission_04s_helicopter_ordered_as_it_escapes_goes_for_the_factory_once_it_is_out() {
    use parkan_sim::behaviour::Task;
    let (mut play, m) = mission_04_play();
    let heli = object_target(&play, &m, "tut4_f1.dat");
    play_for(&mut play, 3.0, |_| {});
    play.select_unit_alone(heli);
    play.hq_command(2).expect("Search and capture");
    let tasks = play.machine(heli).unwrap().behaviour.tasks.clone();
    assert!(matches!(tasks[..], [Task::Search { .. }, Task::Leave { .. }]), "it waits: {tasks:?}");
    play_out_escape(&mut play, heli);
    assert!(matches!(play.machine(heli).unwrap().behaviour.task(), Task::Search { building: Some(_), .. }));
    // The corner of the factory a flyer from there goes to (docs/31, "Mission 04").
    let corner = glam::Vec2::new(734.3, 892.0);
    let mut nearest = f32::MAX;
    play_for(&mut play, 90.0, |p| {
        nearest = nearest.min(p.battle.combat.targets[heli].position.truncate().distance(corner));
    });
    assert!(nearest < 20.0, "it comes no nearer the factory's corner than {nearest}");
}

/// The helicopter's opening escape has it over the Small Generator's roof as its 20 s run out, on a
/// node with no hall-way vertex to put it on. The game's asks this in the unit's own takt and starts the
/// escape over in the same breath, so its walker is not idle at the walk-out check beside it
/// (`Behavior.dll:0x10005228`, `0x1002c5df`, `0x1000523a`; docs/31, "The teleport"): it flies on to a
/// new point. Asked every frame, with the walk emptied first, it was taken for idle in the
/// generator's hole and walked out of it at 7 m/s for half a minute, and was 114 to 126 s about it.
/// It is 120 m up by then, far out of the generator's sphere, and hangs yet on the node it was last over
/// inside it (docs/31, "The escape"); hung on the one under it, it was put down on the hall way on 98
/// draws of 150.
#[test]
#[ignore = "needs the game install"]
fn mission_04s_helicopter_left_over_a_roof_flies_on_and_does_not_walk_out_of_the_hole() {
    use parkan_sim::behaviour::Task;
    let mut left_in_the_air = 0;
    for seed in [7919, 31676, 150461, 205894] {
        let (mut play, m) = mission_04_play();
        let heli = object_target(&play, &m, "tut4_f1.dat");
        play.walk_seed = seed;
        let (mut began, mut over, mut goal, mut at) = (false, None, None, glam::Vec3::ZERO);
        for i in 0..120 * 60 {
            play.tick(1000.0 / 60.0, [0.0; 2]);
            let robot = play.machine(heli).unwrap();
            let now = robot.walker.body.position;
            if let Task::Leave { goal: Some(g), .. } = robot.behaviour.task() {
                began = true;
                // Started over from where it was, not put on a vertex.
                if goal.replace(g).is_some_and(|old| old != g) && now.distance(at) < 5.0 {
                    left_in_the_air += 1;
                }
            } else if began {
                over = Some(i as f32 / 60.0);
                break;
            }
            assert!(!robot.walking_out, "seed {seed}: walking out {:.1} s in", i as f32 / 60.0);
            at = now;
        }
        let over = over.expect("its escape ends");
        eprintln!("seed {seed}: the escape is over at {over:.1} s");
        // 41.0 to 46.5 s over 150 seeds.
        assert!((35.0..60.0).contains(&over), "seed {seed}: over at {over:.1} s");
    }
    assert_eq!(left_in_the_air, 4, "each left where it was at its first asking, and once");
}

/// The Teleport is the player's to take: no order sends a unit for it (reported from play,
/// 2026-12-13, as a small warbot on Search and capture going back and forth on the middle plateau).
/// Two reads, each enough alone. Search and capture skips a main teleport (`Behavior.dll:0x10030859`,
/// docs/31, "What each package does"), so with the factory and the research centre taken it roams,
/// drawing a new point every 3 to 6 s. And the three levels are three pieces of the navigation map,
/// which no way joins, so a walker is refused the climb whoever orders it; only the keys, which ask
/// the map nothing, take one up, as the recording's hero goes up on foot. A flyer sent up there goes.
#[test]
#[ignore = "needs the game install"]
fn mission_04s_teleport_is_never_search_and_captures_and_no_way_on_the_ground_climbs_to_it() {
    use parkan_sim::behaviour::Task;

    let (mut play, m, _) = mission_04_aboard_the_hq();
    let player = play.player_clan;
    let heli = object_target(&play, &m, "tut4_f1.dat");
    let teleport = object_target(&play, &m, "mtp_m_n1.dat");
    let centre = object_target(&play, &m, "einst01.dat");
    let spot = |play: &parkan_world::play::Play, x: f32, y: f32| {
        glam::Vec3::new(x, y, play.ground.below(x, y, 1.0e5).map_or(0.0, |h| h.point.z))
    };
    let (middle, upper) = (spot(&play, 890.0, 1000.0), spot(&play, 1200.0, 1210.0));
    {
        let graph = play.graph.as_ref().unwrap();
        assert!(graph.usable(middle.x, middle.y) && graph.usable(upper.x, upper.y), "both walkable");
        let way = |a, b| graph.route(a, b, &[], None, 2, &mut || 0.0).is_ok();
        assert!(!way(middle, upper) && !way(upper, middle), "and no way between them");
        // The control: over the middle plateau itself there is one.
        assert!(way(middle, spot(&play, 780.0, 900.0)), "the middle plateau joins up");
    }

    command_frames(&mut play, 60, |_| {});
    press_enter(&mut play);
    play.commander.units = vec![heli];
    play.select_unit_alone(heli);
    play.hq_command(2).expect("Search and capture");
    // As long as its opening escape may keep it, and the two captures (`play_out_escape`).
    let taken = (0..240).any(|_| {
        command_frames(&mut play, 60, |_| {});
        play.units[centre].clan == Some(player)
    });
    assert!(taken, "the research centre is taken");
    for _ in 0..60 {
        command_frames(&mut play, 60, |_| {});
        let robot = &play.robots.iter().find(|(t, _)| *t == heli).unwrap().1;
        match robot.behaviour.tasks.last() {
            Some(Task::Search { building, .. }) => assert_eq!(*building, None, "nothing left to pick"),
            other => panic!("still searching: {other:?}"),
        }
    }
    assert_ne!(play.units[teleport].clan, Some(player));

    // Sent there, it flies up.
    play.select_unit_alone(heli);
    play.dispatch(parkan_sim::orders::Order {
        code: parkan_sim::orders::GO,
        parameter: 0,
        target: parkan_sim::orders::Target::Place(upper.to_array()),
    });
    let up = (0..90).any(|_| {
        command_frames(&mut play, 60, |_| {});
        play.battle.combat.targets[heli].position.truncate().distance(upper.truncate()) < 20.0
    });
    assert!(up, "the helicopter at {}", play.battle.combat.targets[heli].position);
}

/// Whether a unit the player drives can take the teleport (docs/27, "Taking it"): nothing the pod
/// asks is the hero's. The building looks for any object standing on it whose sphere's centre is
/// in the first computer's zone (`Terrain.dll:0x10059d80`), and the callback compares the two
/// clans alone (`iron3d.dll:0x100610c2`), so the helicopter, driven from the HQ's command view
/// and flown by the keys in by the stair's door, takes it for the player: a tiny machine whose
/// node sphere, 1.81 across its radius, goes through a door a sphere of 3.17 does.
#[test]
#[ignore = "needs the game install"]
fn mission_04s_helicopter_driven_from_the_hq_flies_in_at_the_teleports_door_and_takes_it() {
    use parkan_world::play::Mode;
    use parkan_world::progress::{Say, Sender};

    let (mut play, m, hq) = mission_04_aboard_the_hq();
    let player = play.player_clan;
    let heli = object_target(&play, &m, "tut4_f1.dat");
    let t = object_target(&play, &m, "mtp_m_n1.dat");
    command_frames(&mut play, 60, |_| {});
    press_enter(&mut play);
    assert_eq!(play.mode(), Mode::HqCommand(hq));
    assert!(play.telepresence(heli, 0), "the unit page's drive button");
    // Over the plateau before the stair, where the way from the HQ's comes up.
    {
        let (_, robot) = play.robots.iter_mut().find(|(r, _)| *r == heli).unwrap();
        robot.walker.put(glam::Vec3::new(1215.0, 1198.0, 112.0));
        robot.walker.from = (robot.walker.body.position, robot.walker.body.yaw);
        assert!(robot.pair.1 < 3.17 && robot.size_class == 1, "{} {}", robot.pair.1, robot.size_class);
    }
    // In by the third exit's door at the hall way's height, the vertices' own.
    let by_the_stair = |p: [f32; 2]| glam::Vec2::from_array(p);
    let mut route = vec![[1197.0, 1218.3]];
    route.extend(TELEPORT_POD_ROUTE);
    for p in route {
        fly_at(&mut play, by_the_stair(p), 2.5, 0.5, 20, |_, _| 104.2);
        if play.units[t].clan == Some(player) {
            break;
        }
    }
    for _ in 0..(6 * 60) {
        if play.units[t].clan == Some(player) {
            break;
        }
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let at = play.driven().walker.body.position;
    assert_eq!(play.units[t].clan, Some(player), "taken, the helicopter at {at}");
    assert!(at.truncate().distance(by_the_stair(TELEPORT_POD_ROUTE[2])) < 6.0, "in the pod room: {at}");
    assert!((101.6..112.0).contains(&at.z), "between its floor and its roof: {at}");
    assert!(
        play.says
            .iter()
            .any(|s| matches!(s, Say::Text(Sender::System, text) if text == "Building is captured")),
        "{:?}",
        play.says
    );
    // It opens no screen: the player still flies the helicopter.
    assert_eq!(play.mode(), Mode::Driving(heli));
    // The script asks whose the teleport is and not who took it: the fifth objective and its
    // message, and no win, which only the hero's going through gives.
    tick_for(&mut play, 3.0);
    let p = play.progression.as_ref().unwrap();
    assert_eq!(p.progress.objectives[4].state, 1, "5. Find and capture the Teleport");
    assert!(p.progress.played[&14], "T04_I06");
    assert_eq!(p.progress.outcome, None);
}

/// Which machines get in at the teleport's door (docs/27, "Taking it"). At the narrowest of the
/// way in, model y -42, the widest sphere that stands clear of every face a mover does not pass
/// is 3.17 m across its radius, and a machine is paired with a building as its node sphere: every
/// tiny and small machine under `UNITS/UNITS` that is no animal goes through but the monster
/// `41_mons`, whose one body on a small chassis is 15.4 and held to 7.5, and no medium or large
/// one does.
#[test]
#[ignore = "needs the game install"]
fn the_teleports_door_lets_in_every_tiny_and_small_machine_and_no_medium_or_large_one() {
    use parkan_formats::mission::{KIND_UNIT, Object};
    use parkan_sim::solid::{COLLISION_SKIPS_BATCH, COLLISION_SKIPS_FACE};

    let (mut play, m) = mission_04_play();
    let t = object_target(&play, &m, "mtp_m_n1.dat");
    let walls: Vec<[glam::Vec3; 3]> = play.ground.solids[t]
        .faces
        .iter()
        .filter(|f| {
            f.triangle_flags & COLLISION_SKIPS_FACE == 0 && f.batch_flags & COLLISION_SKIPS_BATCH == 0
        })
        .map(|f| [f.a, f.b, f.c])
        .collect();
    let nearest = |p: glam::Vec3, [a, b, c]: [glam::Vec3; 3]| {
        let edge = |a: glam::Vec3, b: glam::Vec3| {
            let ab = b - a;
            p.distance(a + ab * ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0))
        };
        let n = (b - a).cross(c - a).normalize_or_zero();
        let q = p - n * (p - a).dot(n);
        let inside = [(a, b), (b, c), (c, a)].iter().all(|(a, b)| (*b - *a).cross(q - *a).dot(n) >= 0.0);
        if inside { p.distance(q) } else { edge(a, b).min(edge(b, c)).min(edge(c, a)) }
    };
    // Mission 04 stands it at (1153.67, 1265.86, 96.29), turned 0.739.
    let (sin, cos) = 0.739_f32.sin_cos();
    let mut widest = 0.0_f32;
    for x in (-24..=24).map(|k| k as f32 * 0.125) {
        for z in (56..=96).map(|k| k as f32 * 0.125) {
            let y = -42.0;
            let p = glam::Vec3::new(1153.67 + cos * x - sin * y, 1265.86 + sin * x + cos * y, 96.29 + z);
            widest = widest.max(walls.iter().map(|&f| nearest(p, f)).fold(f32::MAX, f32::min));
        }
    }
    assert!((3.1..3.25).contains(&widest), "{widest}");

    let like: Object = m.objects.iter().find(|o| o.kind == KIND_UNIT).unwrap().clone();
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut folders = vec![game.join("UNITS/UNITS")];
    let mut counts = [[0usize; 2]; 5];
    while let Some(folder) = folders.pop() {
        for path in std::fs::read_dir(folder).unwrap().flatten().map(|e| e.path()) {
            let name = path.strip_prefix(&game).unwrap().to_string_lossy().replace('/', "\\").to_lowercase();
            if path.is_dir() {
                folders.push(path);
            } else if name.ends_with(".dat") && !name.contains("\\animal\\") {
                let placed = Object { path: name, ..like.clone() };
                let robot = parkan_world::robot::Robot::load_placed(&mut play.assembly, &placed, 0);
                if let Some(robot) = robot.unwrap() {
                    counts[usize::from(robot.size_class)][usize::from(robot.pair.1 < widest)] += 1;
                }
            }
        }
    }
    // Kept out, let in, by size class: none, tiny, small, medium, large.
    assert_eq!(counts, [[3, 0], [0, 21], [1, 135], [75, 0], [86, 0]]);
}

/// Function 32 of the helicopter's id, 3, or the hero's, 2, in route 2 says message 16,
/// `T04_H02`, the Field Research Center (docs/34, "Mission 04"): each has its own latch, so each
/// asks for it as it comes in, and only the first asking plays it -- the other's is told it is
/// already in the history. Nothing else in the route asks. *Seen*: 236 to 237 s, as the
/// helicopter comes to the Research Center.
#[test]
#[ignore = "needs the game install"]
fn mission_04s_research_center_message_plays_once_for_the_helicopter_or_the_hero_in_route_2_and_no_other() {
    use glam::Vec3;
    use parkan_sim::progression::contains;
    use parkan_world::play::Play;
    use parkan_world::progress::{STRING_IN_HISTORY, Say};

    let (mut play, m) = mission_04_play();
    let heli = object_target(&play, &m, "tut4_f1.dat");
    let hq = object_target(&play, &m, "tut4_hq.dat");
    let p = play.progression.as_ref().unwrap();
    let line = p.messages.get(16).and_then(|m| m.text.clone()).expect("T04_H02");
    let again = p.strings[&STRING_IN_HISTORY].clone();
    assert!(line.contains("Research Center"), "{line}");
    let route = m.routes.iter().find(|r| r.id == 2).unwrap().points.clone();
    // West of the centre, on the plateau in route 2, and 55 m further out, in no route.
    let on = |play: &Play, x: f32, y: f32| {
        Vec3::new(x, y, play.ground.below(x, y, 10_000.0).map_or(0.0, |h| h.point.z))
    };
    let inside = on(&play, 885.0, 840.0);
    let outside = on(&play, 830.0, 840.0);
    assert!(contains(&route, inside.x, inside.y));
    assert!(!m.routes.iter().any(|r| contains(&r.points, outside.x, outside.y)));
    let hold = |play: &mut Play, t: usize, at: Vec3, seconds: usize| {
        for _ in 0..(seconds * 60) {
            let unit = &mut play.robots.iter_mut().find(|(rt, _)| *rt == t).unwrap().1;
            unit.walker.put(at);
            unit.walker.body.velocity = [0.0; 3];
            play.tick(1000.0 / 60.0, [0.0; 2]);
        }
    };
    let walk_in = |play: &mut Play| {
        put(&mut play.hero.walker, &play.ground, outside);
        play_for(play, 8.0, |_| {});
        play.hero.walker.body.yaw = -std::f32::consts::FRAC_PI_2;
        play.hero.key("SCAN_W", true);
        for _ in 0..(60 * 60) {
            play_for(play, 1.0 / 60.0, |_| {});
            if play.hero.walker.body.position.x > inside.x {
                break;
            }
        }
        play.hero.key("SCAN_W", false);
        let at = play.hero.walker.body.position;
        assert!(contains(&route, at.x, at.y), "the hero walked in: {at}");
        play_for(play, 8.0, |_| {});
    };
    // How often the line played, and how often it was said to be in the history already.
    let said = |play: &mut Play| {
        let count = |t: &str| play.says.iter().filter(|s| matches!(s, Say::Text(_, x) if x == t)).count();
        let out = (count(&line), count(&again), play.progression.as_ref().unwrap().progress.played[&16]);
        play.says.clear();
        out
    };

    // The HQ, the player's, and a unit made in play stand in the route: nothing.
    play.units[hq].clan = Some(play.player_clan);
    let project = parkan_world::factory::Project {
        path: m.objects[play.battle.placed[heli].object].path.clone(),
        name: "TFW-2 Warrior".into(),
        type_word: play.units[heli].type_word,
        chassis_size: 1,
        ore: 0.0,
        power: 0.0,
        lines: Vec::new(),
        sphere: None,
    };
    let built = play.spawn(&project, play.player_clan, inside + Vec3::Z * 12.0, 0.0).expect("a second one");
    hold(&mut play, heli, outside + Vec3::Z * 10.0, 2);
    for _ in 0..8 {
        hold(&mut play, hq, inside + Vec3::Z * 3.0, 1);
    }
    let at = play.battle.combat.targets[built].position;
    assert!(contains(&route, at.x, at.y), "the one made in play is in the route: {at}");
    assert_eq!(said(&mut play), (0, 0, false), "the HQ and a built unit play nothing");

    // The helicopter comes in: it plays, and does not again while it stays or comes back.
    let over = Vec3::Z * 10.0;
    hold(&mut play, heli, inside + over, 8);
    assert_eq!(said(&mut play), (1, 0, true), "the helicopter's");
    hold(&mut play, heli, inside + over, 8);
    assert_eq!(said(&mut play), (0, 0, true), "its latch holds while it stays");
    // The hero walks in after it: told it is in the history, and not played again.
    walk_in(&mut play);
    assert_eq!(said(&mut play), (0, 1, true), "the hero's, after the helicopter's");

    // The hero first: it plays for the hero, and the helicopter after is told the same.
    let (mut play, _) = mission_04_play();
    hold(&mut play, heli, outside + over, 2);
    walk_in(&mut play);
    assert_eq!(said(&mut play), (1, 0, true), "the hero's");
    hold(&mut play, heli, inside + over, 8);
    assert_eq!(said(&mut play), (0, 1, true), "the helicopter's, after the hero's");
}

/// Mission 04's HQ runs its own controllers' load groups as a building does its own (docs/13, "A
/// unit's load groups"): two red and two white lamps and its turret's radar light burn on it, its
/// damage smoke waits switched off, and the two streams of dust at each side of its wheels go by
/// the ground. On stone the surface's group holds them at time 0 (action 10 in mode 0); on sand
/// and grass its other group, the four action-11 records of `r_b_03.ctl`'s, gives them back to
/// their own mode 15, the unit's speed over its top speed, and they run once it moves (docs/24,
/// "The eleven surface groups switch the dust").
#[test]
#[ignore = "needs the game install"]
fn mission_04s_hq_burns_its_lamps_and_raises_its_dust_on_sand_and_grass_and_none_on_stone() {
    use parkan_formats::fxid::{TIME_MANUAL, TIME_MOTION};
    use parkan_world::fx::Owner;

    let (mut play, m) = mission_04_play();
    let t = object_target(&play, &m, "tut4_hq.dat");
    tick_for(&mut play, 1.0);
    let mut held: Vec<(String, bool)> = play
        .fx
        .instances
        .iter()
        .filter(|(o, _)| matches!(o, Owner::Building(x, _) if *x == t))
        .map(|(_, i)| (i.effect.name.clone(), i.on))
        .collect();
    held.sort();
    let count = |name: &str| held.iter().filter(|(n, on)| n == name && *on).count();
    assert_eq!((count("rb_smalllight_r"), count("rb_smalllight_w"), count("rb_radarlight_0")), (2, 2, 1));
    assert_eq!((count("eng_rb_03"), count("dust_02"), count("smoke_fr_01")), (1, 4, 0), "{held:?}");
    let centre = play.battle.combat.targets[t].centre;
    let (_, lamp) = play
        .fx
        .instances
        .iter()
        .find(|(o, i)| matches!(o, Owner::Building(x, _) if *x == t) && i.effect.name == "rb_smalllight_w")
        .unwrap();
    assert!(lamp.frame.origin.distance(centre) < 12.0, "on its hull: {}", lamp.frame.origin);

    // The nearest wide level faces of either kind, and the modes its dust stands in there.
    let r = play.robots.iter().position(|(x, _)| *x == t).unwrap();
    let land = play.ground.land.clone();
    let face_of = |play: &parkan_world::play::Play, sandy: bool| {
        let at = play.robots[r].1.walker.body.position;
        land.faces
            .iter()
            .filter(|f| f.normal[2] > 0.97)
            .filter_map(|f| {
                let name = land.layer1.get(usize::from(f.tex1))?;
                let surface = play.materials.get(name)?.surface;
                ([0, 2].contains(&surface) == sandy && surface <= 10).then(|| {
                    f.vertices
                        .iter()
                        .map(|&v| glam::Vec3::from_array(land.positions[usize::from(v)]))
                        .sum::<glam::Vec3>()
                        / 3.0
                })
            })
            .filter(|c| play.ground.below(c.x, c.y, 1.0e4).is_some_and(|h| (h.point.z - c.z).abs() < 0.1))
            .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
            .expect("a face of that kind")
    };
    for sandy in [true, false, true] {
        let to = face_of(&play, sandy);
        play.robots[r].1.walker.put(to + glam::Vec3::Z * 3.0);
        tick_for(&mut play, 1.0);
        let modes: Vec<u32> =
            (6..=9).map(|id| play.fx.owned(Owner::Building(t, id)).next().unwrap().mode).collect();
        let want = if sandy { TIME_MOTION } else { TIME_MANUAL };
        assert_eq!(modes, [want; 4], "{} at {to}", if sandy { "sand or grass" } else { "stone" });
    }
}

/// A won mission is out of the player's hands (a departure, docs/34, "After the outcome"): what is
/// held comes up, the mouse turns nothing and no key is taken, so nobody walks on out of the
/// teleport under *"Press 'Esc' to continue"*; and the hero, who cannot get away any more, does not
/// lose it by falling. With `--play-on` all of it is as the game has it, and a loss leaves the
/// player's hands alone either way.
#[test]
#[ignore = "needs the game install"]
fn a_won_mission_takes_no_key_and_no_mouse_and_stays_won() {
    let run = |outcome: Option<bool>, last: bool| {
        let mut play = campaign_play(gamedir::MISSION_01);
        play.progression.as_mut().unwrap().progress.win_is_final = last;
        play_for(&mut play, 1.0, |_| {});
        play.key("SCAN_W", true);
        play_for(&mut play, 1.0, |_| {});
        play.progression.as_mut().unwrap().progress.outcome = outcome;
        play_for(&mut play, 1.0, |_| {});
        let body =
            |play: &parkan_world::play::Play| (play.hero.walker.body.position.truncate(), play.eye().forward);
        let (at, look) = body(&play);
        // Pressed again, and the mouse moved.
        play.key("SCAN_W", false);
        play.key("SCAN_W", true);
        for _ in 0..60 {
            play.update_input();
            play.tick(1000.0 / 60.0, [8.0, 0.0]);
        }
        let (there, looks) = body(&play);
        (there.distance(at), look.angle_between(looks))
    };
    for (outcome, last) in [(None, true), (Some(false), true), (Some(true), false)] {
        let (walked, turned) = run(outcome, last);
        assert!(walked > 2.0 && turned > 0.2, "{outcome:?}, final {last}: {walked:.2} m, {turned:.2} rad");
    }
    let (walked, turned) = run(Some(true), true);
    assert!(walked < 0.05 && turned < 0.01, "won: {walked:.2} m, {turned:.2} rad");

    // Into the lake east of the start, whose bed kills (docs/24, "Water and lava beds kill").
    let fallen = |last: bool| {
        let mut play = campaign_play(gamedir::MISSION_01);
        let progress = &mut play.progression.as_mut().unwrap().progress;
        (progress.win_is_final, progress.outcome) = (last, Some(true));
        put(&mut play.hero.robot.walker, &play.ground, glam::Vec3::new(682.0, 667.0, 20.0));
        play_for(&mut play, 2.0, |_| {});
        assert!(play.hero_dead() && play.fallen.is_some(), "the hero falls");
        play.progression.as_ref().unwrap().progress.outcome
    };
    assert_eq!(fallen(true), Some(true), "the win stands");
    assert_eq!(fallen(false), Some(false), "as the game has it, it does not");
}
