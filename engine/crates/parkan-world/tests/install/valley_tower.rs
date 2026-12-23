//! C02 M04's valley Light Tower, where the recording's hero is lost on the pod
//! ("Let's Play - Parkan: Iron Strategy, Part 4", 1313.48 s; docs/26, "What a blast reaches").

use crate::common::{campaign_play, object_target, play_for};
use parkan_formats::gamedir;

/// The valley tower, its turret shot off as the recording's was at 1290.75 s, and the hero
/// stood on its pod.
fn valley_tower_with_the_hero_on_its_pod() -> (parkan_world::play::Play, usize) {
    use parkan_formats::mission;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let tower = object_target(&play, &m, "mtow01.dat");
    play_for(&mut play, 6.0, |_| {});
    let (turret, socket) = play.machine(tower).and_then(|r| r.turret_life()).unwrap();
    play.battle.combat.targets[tower].parts[turret].life.as_mut().unwrap().lose(socket, 1.0e9);
    play_for(&mut play, 1.0, |_| {});
    assert!(play.stand_on_pod(tower));
    play_for(&mut play, 0.2, |_| {});
    (play, tower)
}

/// No round from the air comes within reach of the hero on the valley tower's pod: the pod room
/// lies 18 m under the valley floor, and a segment from 120 m out toward the hero's middle, from
/// every direction whose start is over the ground, meets the tower's roof over the room first,
/// 13 m over the hero and 12 m from its nearest vital node's sphere (docs/26, "What a blast
/// reaches"). The mission's widest unit blast is 3.5 m (`br_m_01`), so no round bursting on the
/// tower reaches the room, and none of these segments reaches the hero itself.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_valley_towers_pod_room_is_out_of_reach_of_every_round_from_the_air() {
    use glam::Vec3;

    let (play, _) = valley_tower_with_the_hero_on_its_pod();
    let hero_index = play.battle.combat.hero_index();
    let hero = play.battle.combat.hero.clone().unwrap();
    let middle = hero.agent_sphere.0;
    let vital: Vec<(Vec3, f32)> = hero
        .parts
        .iter()
        .enumerate()
        .flat_map(|(p, part)| (0..part.nodes.len()).map(move |n| (p, n)))
        .filter(|&(p, n)| play.hero.lives.get(p).and_then(|l| l.as_ref()).is_some_and(|l| l.vital[n]))
        .filter_map(|node| hero.slot_sphere(node))
        .filter(|&(_, r)| r > 0.0)
        .collect();
    assert!(vital.len() >= 15, "the hero's vital nodes: {}", vital.len());
    let (mut rays, mut nearest) = (0, f32::MAX);
    for az in (0..360).step_by(6) {
        for el in (0..=84).step_by(6) {
            let (a, e) = ((az as f32).to_radians(), (el as f32).to_radians());
            let from = middle + Vec3::new(e.cos() * a.cos(), e.cos() * a.sin(), e.sin()) * 120.0;
            if play.ground.landscape_top(from.x, from.y).is_some_and(|top| from.z <= top + 1.0) {
                continue;
            }
            rays += 1;
            let hit = play.battle.combat.first_hit(&play.ground, Some(hero_index), from, middle, 0.0);
            let (strike, _, _) =
                hit.unwrap_or_else(|| panic!("a round from az {az} el {el} reaches the hero"));
            let gap = vital.iter().map(|&(c, r)| c.distance(strike.point) - r).fold(f32::MAX, f32::min);
            nearest = nearest.min(gap);
        }
    }
    eprintln!("{rays} rays from the air, the nearest strike {nearest:.2} m from a vital node's sphere");
    assert!(rays > 400, "{rays}");
    assert!(nearest > 3.5 + 8.0, "a 3.5 m blast on the tower stays far from the hero: {nearest:.2}");
}

/// The valley tower's hull, node 0 of `fr_m_tower` (60,000 hit points, two stages), leaving its
/// first stage at half its life takes the whole tower with it (docs/26, "Hit points"): the walk
/// from a node whose stage rose hands every child minus its life (`Control.dll:0x100111df`), so
/// every other node with hit points goes, and the interior's nodes of 0 hit points copy the
/// stage and go, the pod room's floor and the pod the hero stands on among them. What is left,
/// the hull alone, is under a fifth of the tower, which then burns: a tenth a second of the life
/// it caught fire at, node 0 last. *Seen* in the recording's last second: the hull at about half
/// on the target panel at 1312 s and a building node's `Exp_frt.wav` in the tick the hero is lost.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_valley_tower_falls_to_its_hull_as_the_hull_passes_half_its_life() {
    let (mut play, tower) = valley_tower_with_the_hero_on_its_pod();
    let hull =
        |play: &parkan_world::play::Play| play.battle.combat.targets[tower].parts[0].life.clone().unwrap();
    // The share of its life the tower keeps, over all its parts, as the target panel's arc reads.
    let left = |play: &parkan_world::play::Play| {
        let (l, f) = play.battle.combat.targets[tower]
            .parts
            .iter()
            .filter_map(|p| p.life.as_ref())
            .fold((0.0, 0.0), |(l, f), life| (l + life.total(), f + life.full()));
        l / f
    };
    play.battle.combat.targets[tower].parts[0].life.as_mut().unwrap().lose(0, 29_800.0);
    play_for(&mut play, 0.5, |_| {});
    let before = left(&play);
    assert!(hull(&play).nodes[0].stage == 0 && !hull(&play).nodes[9].hidden(), "above half: standing");
    assert!((0.82..0.84).contains(&before), "the turret and 29,800 gone: {before:.3}");

    // A blast anywhere in the tower takes the hull whole, its sphere holding the whole building.
    play.battle.combat.targets[tower].parts[0].life.as_mut().unwrap().lose(0, 400.0);
    play_for(&mut play, 1.0 / 60.0, |_| {});
    let life = hull(&play);
    assert_eq!(life.nodes[0].stage, 1, "the hull at its damaged block");
    let standing: Vec<usize> =
        (1..life.nodes.len()).filter(|&n| life.nodes[n].max > 0.0 && !life.nodes[n].destroyed).collect();
    assert!(standing.is_empty(), "every node with hit points goes: {standing:?} stand");
    let deflector = play.battle.combat.targets[tower]
        .parts
        .iter()
        .find(|p| p.mesh.name.starts_with("u_tow_def"))
        .unwrap();
    assert!(
        deflector.life.as_ref().unwrap().nodes.iter().all(|n| n.destroyed),
        "the deflector on the hull's node 17 goes with its socket"
    );
    for (n, what) in [(9, "the pod room's floor"), (10, "the pod"), (11, "the pod's second node")] {
        assert!(life.nodes[n].hidden(), "{what}, node {n}, goes with it");
    }
    let after = left(&play);
    assert!(after < 0.2, "the hull alone is under a fifth: {before:.3} -> {after:.3}");

    // Under a fifth it burns out, node 0 last, in about ten seconds.
    let mut shell = None;
    for i in 0..(15 * 60) {
        play_for(&mut play, 1.0 / 60.0, |_| {});
        if hull(&play).nodes[0].destroyed {
            shell = Some(i as f32 / 60.0);
            break;
        }
    }
    let shell = shell.expect("the hull burns out");
    eprintln!("{before:.3} -> {after:.3}, a shell {shell:.1} s on");
    assert!((8.0..13.0).contains(&shell), "{shell:.1} s");
}

/// What hangs on a node goes with its stage (docs/26): the hero on the valley tower's pod is the
/// tower's child at the node of the face it stands on (`Terrain.dll:0x10026314`), one of the
/// interior's nodes of 0 hit points, and when the hull leaves its first stage those nodes copy
/// the step and each hands its children their kill (`Control.dll:0x100118ac` → `0x10011af0`,
/// `ILifeSystem` slot 7): the hero is lost in that tick, its shields full, as the recording's is
/// at 1313.48 s ("Let's Play - Parkan: Iron Strategy, Part 4"). A hit on the hull that moves no
/// stage hangs nobody.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_hero_on_the_valley_towers_pod_is_killed_as_the_hull_passes_half_its_life() {
    let (mut play, tower) = valley_tower_with_the_hero_on_its_pod();
    let joint = |play: &parkan_world::play::Play| {
        let (b, face) = play.hero.walker.ground?.solid?;
        let node = play.ground.solids.get(b)?.nodes.iter().find(|n| n.faces.contains(&face))?;
        Some((b, node.part, node.node))
    };
    let (b, part, node) = joint(&play).expect("the hero stands on the tower");
    assert_eq!((b, part), (tower, 0), "on the tower's own mesh");
    let life = play.battle.combat.targets[tower].parts[0].life.clone().unwrap();
    assert_eq!(life.nodes[node].max, 0.0, "node {node}, one of the interior's nodes of 0 hit points");

    play.battle.combat.targets[tower].parts[0].life.as_mut().unwrap().lose(0, 29_800.0);
    play_for(&mut play, 0.5, |_| {});
    assert!(!play.hero.dead(), "a hull worn without a step hangs nobody");
    let stage = play.battle.combat.targets[tower].parts[0].life.as_ref().unwrap().nodes[0].stage;
    assert_eq!(stage, 0);
    play.battle.combat.targets[tower].parts[0].life.as_mut().unwrap().lose(0, 100.0);
    play_for(&mut play, 1.0 / 60.0, |_| {});
    assert!(!play.hero.dead(), "nor does a hit that leaves the hull above half");

    play.battle.combat.targets[tower].parts[0].life.as_mut().unwrap().lose(0, 400.0);
    play_for(&mut play, 1.0 / 60.0, |_| {});
    let hull = play.battle.combat.targets[tower].parts[0].life.clone().unwrap();
    assert_eq!(hull.nodes[0].stage, 1, "the hull past half");
    assert!(hull.nodes[node].hidden(), "the node the hero stood on goes with it");
    assert!(play.hero.dead(), "and the hero hung on it is killed in that tick");
}

/// The valley tower repairs from the tick its life falls under 90%, and too slowly for the
/// recording to show it (docs/26, "On C02 M04's two Light Towers"). Its turret and its deflector
/// gone and its hull brought down step by step as the target panel's colour has it from 1291.25
/// to 1313 s, it switches its repair on at its next takt (`Behavior.dll:0x100054e4`) and gives
/// node 0 its 80 a second times the hull's own share (`Control.dll:0x10021d20`): some 1,300 hit
/// points in the 22 s, 0.4% of the tower, one row of the life arc's 94 at most, and no more than
/// 0.0023 of the hull between two hits, half a level of the panel's 255.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_valley_tower_repairs_its_hull_under_90_percent_by_less_than_the_panel_shows() {
    use parkan_formats::mission;

    /// The hull's life as the panel's colour gives it, from each time on.
    const SEEN: [(f32, f32); 17] = [
        (1291.25, 0.934),
        (1293.0, 0.920),
        (1294.5, 0.859),
        (1295.5, 0.834),
        (1296.75, 0.794),
        (1298.5, 0.764),
        (1299.75, 0.744),
        (1300.5, 0.729),
        (1301.5, 0.710),
        (1303.25, 0.672),
        (1305.5, 0.655),
        (1308.0, 0.616),
        (1310.0, 0.582),
        (1311.0, 0.573),
        (1311.75, 0.543),
        (1312.25, 0.5245),
        (1313.0, 0.516),
    ];
    const HULL: f32 = 60_000.0;
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let tower = object_target(&play, &m, "mtow01.dat");
    play_for(&mut play, 6.0, |_| {});
    let (turret, socket) = play.machine(tower).and_then(|r| r.turret_life()).unwrap();
    let total = |play: &parkan_world::play::Play| {
        let lives = || play.battle.combat.targets[tower].parts.iter().filter_map(|p| p.life.as_ref());
        lives().map(|l| l.total()).sum::<f32>() / lives().map(|l| l.full()).sum::<f32>()
    };
    let hull = |play: &parkan_world::play::Play| {
        play.battle.combat.targets[tower].parts[0].life.as_ref().unwrap().nodes[0].life
    };
    play.battle.combat.targets[tower].parts[turret].life.as_mut().unwrap().lose(socket, 1.0e9);
    play_for(&mut play, 1.0, |_| {});
    assert!(!play.economy.site(tower).unwrap().repairing, "{:.3} of its life left", total(&play));
    let deflector = play.battle.combat.targets[tower]
        .parts
        .iter()
        .position(|p| p.life.as_ref().is_some_and(|l| (l.full() - 12_001.0).abs() < 1.0))
        .expect("a deflector of 12,001");
    let life = play.battle.combat.targets[tower].parts[deflector].life.as_mut().unwrap();
    for n in 0..life.nodes.len() {
        life.lose(n, 1.0e9);
    }

    let (mut taken, mut widest, mut rows) = (0.0, 0.0f32, 0);
    let row = |share: f32| 94 * (100 - (100.0 * share).round() as i32) / 100;
    for (k, &(from, share)) in SEEN.iter().enumerate() {
        let loss = (1.0 - share) * HULL - taken;
        play.battle.combat.targets[tower].parts[0].life.as_mut().unwrap().lose(0, loss);
        taken += loss;
        let until = SEEN.get(k + 1).map_or(1313.48, |next| next.0);
        if k == 0 {
            play_for(&mut play, 0.25, |_| {});
            assert!(play.economy.site(tower).unwrap().repairing, "on at {:.3} of its life", total(&play));
        }
        let before = hull(&play);
        play_for(&mut play, until - from - if k == 0 { 0.25 } else { 0.0 }, |_| {});
        widest = widest.max((hull(&play) - before) / HULL);
        let mended = hull(&play) - (HULL - taken);
        let full: f32 = mended / 329_509.0;
        rows = rows.max(row(total(&play) - full) - row(total(&play)));
    }
    let mended = hull(&play) - (HULL - taken);
    eprintln!("{mended:.0} hit points mended, {widest:.4} of the hull at most between hits, {rows} rows");
    assert!((1_100.0..1_400.0).contains(&mended), "80 a second by the hull's share: {mended:.0}");
    assert!(widest < 0.0025 && rows <= 1, "{widest:.4} of the hull, {rows} rows of the arc");
}
