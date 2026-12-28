//! The placed gun towers: how far off each kind opens fire (docs/29, "How far a gun tower
//! fires").

use super::common::*;
use glam::Vec3;
use parkan_formats::gamedir;
use parkan_sim::behaviour::Task;
use parkan_world::play::Play;

/// The `Type` of a mobile HQ.
const HQ: u32 = 0x0101_0000;

/// The target of the placed unit with logic id `id`.
pub fn unit(play: &Play, id: u32) -> usize {
    play.units.iter().position(|u| u.logical_id == id as i32).unwrap_or_else(|| panic!("unit {id:#x}"))
}

/// Every robot and armed building but `keep`, and but a mobile HQ, whose loss would end the
/// mission, left without a clan: it fights nobody, and the hero is the one hostile `keep` have
/// in reach.
pub fn hero_alone_against(play: &mut Play, keep: &[usize]) {
    let armed: Vec<usize> = play.robots.iter().chain(&play.emplacements).map(|r| r.0).collect();
    for t in armed {
        if !keep.contains(&t) && play.units[t].type_word != HQ {
            play.units[t].clan = None;
        }
    }
}

/// A tick at 60 Hz with the hero held at `at`, and the rounds in the air that `seen` has not:
/// each one's owner.
pub fn tick_held(play: &mut Play, at: Vec3, seen: &mut std::collections::HashSet<u64>) -> Vec<usize> {
    let walker = &mut play.hero.walker;
    walker.put(at);
    walker.body.fall_speed = 0.0;
    walker.from = (walker.body.position, walker.body.yaw);
    play.tick(1000.0 / 60.0, [0.0; 2]);
    let new = play.battle.combat.rounds.iter().filter(|r| seen.insert(r.id));
    new.filter_map(|r| r.owner).collect()
}

/// Where the hero stands at `t` on a recorded way of (seconds, x, y): on the ground there.
fn on_the_way(play: &Play, way: &[(f64, f32, f32)], t: f64) -> Vec3 {
    let i = way.partition_point(|w| w.0 <= t).clamp(1, way.len() - 1);
    let (a, b) = (way[i - 1], way[i]);
    let f = ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) as f32;
    let (x, y) = (a.1 + (b.1 - a.1) * f, a.2 + (b.2 - a.2) * f);
    Vec3::new(x, y, play.ground.below(x, y, 1.0e4).expect("ground").point.z + 1.7)
}

/// Outflanking Maneuver's two `12tower`s hold their fire on a hero in plain sight until he comes
/// within their bar's reach, about 267 m, and open there: the hero on the way the recording has
/// him, off its satellite map ("Let's Play - Parkan: Iron Strategy, Part 1", 19:16 to 19:30). In
/// the recording the second tower fires nothing for the 12 s he is its nearest hostile at 318 to
/// 267 m, and its muzzle first flashes at him at 19:28.2, about 254 m off (docs/29, "How far a
/// gun tower fires"). A tower that took up fights fired freely, from 318 m at once.
#[test]
#[ignore = "needs the game install"]
fn c01_m03s_gun_towers_hold_their_fire_past_267_m_on_the_recordings_own_way() {
    const WAY: &[(f64, f32, f32)] = &[
        (1149.5, 1212.0, 531.0),
        (1151.0, 1190.0, 537.0),
        (1153.0, 1172.0, 520.0),
        (1155.0, 1148.0, 508.0),
        (1157.0, 1124.0, 496.0),
        (1158.0, 1117.0, 490.0),
        (1161.0, 1113.0, 490.0),
        (1162.0, 1118.0, 485.0),
        (1163.0, 1117.0, 470.0),
        (1165.0, 1113.0, 472.0),
        (1166.0, 1119.0, 461.0),
        (1167.0, 1108.0, 462.0),
        (1168.0, 1096.0, 455.0),
        (1170.0, 1085.0, 449.0),
        (1172.0, 1066.0, 432.0),
    ];
    let mut play = campaign_play(gamedir::C01_MISSION_03);
    play.god_mode();
    let towers = [unit(&play, 23), unit(&play, 24)];
    hero_alone_against(&mut play, &towers);
    let mut seen = std::collections::HashSet::new();
    let mut opened = [None; 2];
    let mut held = [0; 2];
    for n in 0..(22 * 60) {
        let t = 1149.5 + f64::from(n) / 60.0;
        let at = on_the_way(&play, WAY, t);
        let fired = tick_held(&mut play, at, &mut seen);
        for (k, &tower) in towers.iter().enumerate() {
            let robot = &play.robots.iter().find(|r| r.0 == tower).unwrap().1;
            assert_eq!(robot.behaviour.task(), Task::Stop);
            let off = play.battle.combat.targets[tower].position.distance(play.hero.walker.body.position);
            if fired.contains(&tower) {
                opened[k].get_or_insert((t, off));
            } else if opened[k].is_none() && robot.fire_target.is_some() {
                held[k] += 1;
            }
        }
    }
    eprintln!("opened at {opened:?}, having held on him for {held:?} ticks");
    for (k, opened) in opened.into_iter().enumerate() {
        let (_, off) = opened.expect("each opens fire");
        assert!((240.0..268.5).contains(&off), "tower {k} opens at {off:.1} m");
    }
    // 1156.1 to 1167.2 s in the recording.
    assert!(held[1] > 11 * 60, "the second holds its fire on him for {} ticks", held[1]);
    assert!(opened[1].unwrap().0 > 1167.0, "{opened:?}");
}

/// The hero's way in at Interception's Light Tower as the recording has him ("Let's Play - Parkan:
/// Iron Strategy, Part 7", 9:16 to 9:27): off its satellite map to 9:20, and from 9:20.6 his place
/// solved at 60 frames a second from where the tower's stem and the generator's lamp stand in the
/// picture and the range on his panel. He covers 11 to 16 m/s, on a computer whose clock of 8 ms has
/// him cover 5.6% more than his speed (docs/24, "The state clock is a single"), now at the tower and
/// now round it, and straight on from 9:26.9.
const IN_AT_THE_LIGHT_TOWER: &[[f32; 2]] = &[
    [1134.0, 1964.0],
    [1114.0, 1977.0],
    [1085.6, 1993.7],
    [1077.3, 1998.2],
    [1073.9, 2004.3],
    [1069.6, 2006.6],
    [1066.3, 2014.6],
    [1062.3, 2022.0],
    [1059.9, 2030.5],
    [1055.0, 2036.6],
    [1050.7, 2042.7],
    [1047.6, 2049.6],
    [1039.8, 2053.1],
    [1038.1, 2057.2],
    [1035.1, 2060.2],
    [1030.7, 2060.8],
    [1016.0, 2060.0],
    [1000.0, 2061.0],
];

/// Interception's Light Tower, a building, holds its two `e_gun_fc_01` on a hero who runs across
/// it, and opens with both at once when he turns in: the recording's hero (above) has it silent
/// from 175 m to 121 on his panel, though at 146 m he is near enough for its bar of 0.85, and its
/// muzzles flash together at 9:27.33. A target's speed across the line takes √3 times itself over
/// the round's off the score (`Behavior.dll:0x10024422`, docs/29, "How the AI fires"). The cannon
/// tower beyond it, 394 to 282 m off, is silent throughout.
#[test]
#[ignore = "needs the game install"]
fn c03_m03s_light_tower_holds_its_fire_on_a_hero_who_runs_across_it() {
    let mut play = campaign_play(gamedir::C03_MISSION_03);
    // The cheat for his life alone: he runs at his own speed.
    play.god_mode();
    play.hero.walker.stride_scale = 1.0;
    let (light, tower) = (unit(&play, 0x8000_0007), unit(&play, 19));
    hero_alone_against(&mut play, &[light, tower]);
    let [x, y] = IN_AT_THE_LIGHT_TOWER[0];
    let start = Vec3::new(x, y, play.ground.below(x, y, 1.0e4).expect("ground").point.z);
    put(&mut play.hero.walker, &play.ground, start);
    let mut seen: std::collections::HashSet<u64> = play.battle.combat.rounds.iter().map(|r| r.id).collect();
    let aimed = std::cell::Cell::new(0);
    // The panel's own range, to the middle of the tower's node sphere (docs/35, "Distance").
    let opened = std::cell::Cell::new(None);
    let seen = std::cell::RefCell::new(&mut seen);
    walk_route(&mut play, &IN_AT_THE_LIGHT_TOWER[1..], 20, |play| {
        let new: Vec<_> =
            play.battle.combat.rounds.iter().filter(|r| seen.borrow_mut().insert(r.id)).collect();
        assert!(new.iter().all(|r| r.owner != Some(tower)), "the gun tower past its reach is silent");
        let at = play.hero.walker.body.position;
        let off = play.battle.combat.targets[light].aim.distance(at);
        let robot = &play.emplacements.iter().find(|r| r.0 == light).unwrap().1;
        aimed.set(aimed.get() + usize::from(robot.fire_target.is_some() && off < 175.0));
        let rounds = new.iter().filter(|r| r.owner == Some(light)).count();
        if rounds > 0 {
            opened.set(Some((off, rounds, at)));
        }
        rounds > 0
    });
    let (off, rounds, at) = opened.get().expect("the Light Tower fires");
    eprintln!("opens {off:.1} m off with {rounds} at {at}, {} ticks after 175 m", aimed.get());
    assert_eq!(rounds, 2, "both guns at once");
    assert!((110.0..130.0).contains(&off), "opens {off:.1} m off");
}

/// What holds that fire is his running and not where he is: 135 m from the Light Tower, inside
/// the 145.7 m its bar of 0.85 is passed at, a hero who stands is fired on, and one who runs
/// round it at 14 m/s is not.
#[test]
#[ignore = "needs the game install"]
fn a_light_tower_fires_on_a_hero_who_stands_and_not_on_one_who_runs_round_it() {
    const RING: f32 = 135.0;
    let fired = |runs: bool| {
        let mut play = campaign_play(gamedir::C03_MISSION_03);
        play.god_mode();
        play.hero.walker.stride_scale = 1.0;
        let light = unit(&play, 0x8000_0007);
        hero_alone_against(&mut play, &[light]);
        let from = play.battle.combat.targets[light].position;
        let on = from + Vec3::X * RING;
        let start = on.with_z(play.ground.below(on.x, on.y, 1.0e4).expect("ground").point.z);
        put(&mut play.hero.walker, &play.ground, start);
        play.hero.key("SCAN_W", runs);
        // The tower takes no notice of him for the second he takes to get going.
        let clan = play.units[light].clan.take();
        for n in 0..(60 * 5) {
            if n == 60 {
                play.units[light].clan = clan;
            }
            let here = (play.hero.walker.body.position - from).with_z(0.0);
            // Along the ring to the south, over even ground, and back on to it.
            let way = here.cross(Vec3::Z).normalize() - here.normalize() * (here.length() - RING) * 0.1;
            play.hero.walker.body.yaw = (-way.x).atan2(way.y);
            play.update_input();
            play.tick(1000.0 / 60.0, [0.0; 2]);
            assert!((here.length() - RING).abs() < 5.0, "he is {:.1} m off", here.length());
            if play.battle.combat.rounds.iter().any(|r| r.owner == Some(light)) {
                return Some(n);
            }
        }
        let robot = &play.emplacements.iter().find(|r| r.0 == light).unwrap().1;
        assert!(robot.fire_target.is_some(), "the tower has him as its target");
        None
    };
    assert!(fired(false).is_some(), "it fires on a hero who stands {RING} m off");
    assert_eq!(fired(true), None, "and holds its fire on one who runs round it");
}

/// How far off each kind of placed gun tower opens fire, the hero held still in the air 20 m above
/// it and in line: the cannon by the bar of 0.45, 266.3 m at any height; a missile and a laser,
/// whose scores pass it anywhere, as soon as the tower has him as its target, within 500 m and
/// where its own radar finds a hero on foot, 0.9685 of its range (339 m for `23tower`'s 350, 484
/// for a 500); the flame gun once its round can be lobbed that far. None takes up a fight.
#[test]
#[ignore = "needs the game install"]
fn each_kind_of_gun_tower_opens_fire_at_its_guns_own_reach() {
    const C03_M04: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.04";
    // The mission, the tower, and the distances it holds its fire at and opens at.
    let kinds = [
        ("12tower", gamedir::C01_MISSION_03, 24, 270.0, 262.0),
        ("31towcan", gamedir::C03_MISSION_01, 3, 270.0, 262.0),
        ("33tower", gamedir::C03_MISSION_03, 19, 270.0, 262.0),
        ("33towcan", C03_M04, 11, 270.0, 262.0),
        ("23tower", gamedir::C02_MISSION_02, 19, 345.0, 330.0),
        ("31towm", gamedir::C03_MISSION_01, 7, 490.0, 478.0),
        ("33towmis", C03_M04, 13, 490.0, 478.0),
        ("42towm", gamedir::C04_MISSION_02, 23, 505.0, 495.0),
        ("33towlas", C03_M04, 10, 505.0, 495.0),
        ("m7_tow", "MISSIONS/Multi.05", 29, 345.0, 330.0),
        ("33towflm", C03_M04, 21, 195.0, 175.0),
    ];
    for (name, mission, id, silent, opens) in kinds {
        let mut play = campaign_play(mission);
        play.god_mode();
        let tower = unit(&play, id);
        hero_alone_against(&mut play, &[tower]);
        let from = play.battle.combat.targets[tower].position;
        // The first of 32 bearings with the ground, the buildings and the scenery out of the way.
        let at = |a: f32, d: f32| {
            let flat = (d * d - 400.0_f32).sqrt();
            from + Vec3::new(a.cos() * flat, a.sin() * flat, 20.0)
        };
        let units: Vec<usize> =
            play.robots.iter().map(|r| r.0).chain([play.battle.combat.hero_index()]).collect();
        let clear = |a: f32| {
            // From anywhere up the tower's mast.
            [2.0, 6.0, 12.0].iter().all(|&up| {
                let start = from + (at(a, silent) - from).normalize() * 15.0 + Vec3::Z * up;
                let solid = |id: usize| !units.contains(&id);
                [silent, opens]
                    .iter()
                    .all(|&d| play.battle.combat.fire_line_clear(&play.ground, start, at(a, d), solid, []))
            })
        };
        let bearing = (0..32).map(|k| k as f32 * std::f32::consts::TAU / 32.0).find(|&a| clear(a));
        let bearing = bearing.unwrap_or_else(|| panic!("{name}: no clear bearing"));
        let mut seen = std::collections::HashSet::new();
        let mut opened = |play: &mut Play, d: f32, seconds: usize| {
            (0..seconds * 60).find(|_| tick_held(play, at(bearing, d), &mut seen).contains(&tower))
        };
        assert_eq!(opened(&mut play, silent, 6), None, "{name} holds its fire {silent} m off");
        let first = opened(&mut play, opens, 15);
        let robot = &play.robots.iter().find(|r| r.0 == tower).unwrap().1;
        let aim = (robot.fire_target, robot.rig.aim_theta(), robot.guns[0].lamp_report());
        let first = first.unwrap_or_else(|| panic!("{name} opens fire {opens} m off: {aim:?}"));
        eprintln!(
            "{name}: silent for 6 s at {silent} m, opens {:.1} s after at {opens} m",
            first as f32 / 60.0
        );
        assert!(!play.hero_dead());
        let robot = &play.robots.iter().find(|r| r.0 == tower).unwrap().1;
        assert_eq!(robot.behaviour.task(), Task::Stop, "{name}");
    }
}
