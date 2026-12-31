//! How a machine moves: walking, strafing, slopes, what stops it, water and flight.

use crate::common::*;
use parkan_formats::gamedir;

/// The hero is taken as a level starts (`iron3d.dll:0x100a2a3c`), and the manual controller
/// sends its turret (0.5, 0.5, 0) (`World3D.dll:0x1000ee8e`): a pitch value of 0.5 on its
/// 1.92 rad channel is 24.4° up. So a mission opens looking up, the horizon 90% of the way down
/// the frame, as *Outflanking Maneuver* does at 74 s and *The Field Base* at 84 s.
#[test]
#[ignore = "needs the game install"]
fn a_mission_opens_with_the_heros_sight_24_degrees_up() {
    let (mut play, _) = mission_01_play();
    assert_eq!(play.hero.robot.rig.aim[1], 0.5);
    for _ in 0..60 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let look = play.eye().forward;
    let rise = look.z.atan2(look.truncate().length()).to_degrees();
    assert!((rise - 24.4).abs() < 2.5, "{rise}");
}

#[test]
#[ignore = "needs the game install"]
fn a_strafe_turns_the_hull_while_the_turret_holds_the_sight() {
    use parkan_formats::{landmesh, mission};
    use parkan_sim::ground::Ground;
    use parkan_world::{assembly::Assembly, hero::Hero};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    let mut assembly = Assembly::new(&game).unwrap();
    let (mut hero, _) = Hero::load(&mut assembly, &m).unwrap().expect("Mission 01 has a hero");
    let land = landmesh::load(&gamedir::resolve(&game, "DATA/MAPS/Tut_1/Land.msh").unwrap()).unwrap();
    let ground = Ground::new(land);
    let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    // The sight's heading against the unit's: the hull's yaw plus the turret's strafe
    // offset (docs/24, docs/30). A strafe turns the hull; the turret takes it back.
    let against_heading = |hero: &Hero| {
        let (_, sight) = hero.sight().expect("the hero's turret has a sight");
        wrap((-sight.x).atan2(sight.y) - hero.walker.drawn_heading(hero.time_ms))
    };
    let tick = 1000.0 / 60.0;
    hero.tick(tick, [0.0; 2], &ground, |_, _| true);
    let rest = against_heading(&hero);

    // Through the strafe turn and two run cycles past it: his torso turns against his body's
    // stride (docs/30, "The eye holds the heading"), and leaves under a degree where two states blend.
    hero.key("SCAN_A", true);
    let mut turned = 0.0_f32;
    for _ in 0..60 {
        hero.tick(tick, [0.0; 2], &ground, |_, _| true);
        let t = hero.time_ms;
        turned = turned.max(wrap(hero.walker.drawn(t).1 - hero.walker.drawn_heading(t)).abs());
        let off = wrap(against_heading(&hero) - rest);
        assert!(off.abs() < 0.017, "the sight drifted {off} rad from the heading at {t} ms");
    }
    assert!(turned > std::f32::consts::FRAC_PI_2 - 0.01, "the hull turned only {turned} rad off the heading");
}

#[test]
#[ignore = "needs the game install"]
fn backing_up_under_a_strafe_goes_back_to_the_strafes_side_while_the_sight_holds() {
    use parkan_formats::{landmesh, mission};
    use parkan_sim::ground::Ground;
    use parkan_world::{assembly::Assembly, hero::Hero};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    let land = landmesh::load(&gamedir::resolve(&game, "DATA/MAPS/Tut_1/Land.msh").unwrap()).unwrap();
    let ground = Ground::new(land);
    let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    let sight_heading = |hero: &Hero| {
        let (_, sight) = hero.sight().expect("the hero's turret has a sight");
        (-sight.x).atan2(sight.y)
    };
    // Where the hero goes with S and then a strafe key held, in degrees clockwise from where
    // its sight looked before (docs/24, "From input to motion"): the heading of its move over
    // the second and third seconds, the sight's drift from the start the most it got to.
    let walk = |strafe: &str| {
        let mut assembly = Assembly::new(&game).unwrap();
        let (mut hero, _) = Hero::load(&mut assembly, &m).unwrap().expect("Mission 01 has a hero");
        let tick = 1000.0 / 60.0;
        hero.tick(tick, [0.0; 2], &ground, |_, _| true);
        let ahead = sight_heading(&hero);
        hero.key("SCAN_S", true);
        hero.key(strafe, true);
        let (mut from, mut drift) = (hero.walker.drawn(hero.time_ms).0, 0.0_f32);
        for t in 0..180 {
            hero.tick(tick, [0.0; 2], &ground, |_, _| true);
            if t == 59 {
                from = hero.walker.drawn(hero.time_ms).0;
            }
            if t >= 60 {
                drift = drift.max(wrap(sight_heading(&hero) - ahead).abs());
            }
        }
        let moved = hero.walker.drawn(hero.time_ms).0 - from;
        let clockwise = -wrap((-moved.x).atan2(moved.y) - ahead).to_degrees();
        (clockwise.rem_euclid(360.0), moved.truncate().length(), drift)
    };
    let (left, left_moved, left_drift) = walk("SCAN_A");
    let (right, right_moved, right_drift) = walk("SCAN_D");
    assert!((left - 225.0).abs() < 12.0 && left_moved > 5.0, "S and A went {left} degrees, {left_moved} m");
    assert!(
        (right - 135.0).abs() < 12.0 && right_moved > 5.0,
        "S and D went {right} degrees, {right_moved} m"
    );
    assert!(left_drift < 0.2 && right_drift < 0.2, "the sight drifted {left_drift} and {right_drift} rad");
}

/// Walk the hero from `from` facing `yaw` for `seconds`, holding W; where it stood each tick.
fn walk(play: &mut parkan_world::play::Play, from: glam::Vec3, yaw: f32, seconds: usize) -> Vec<glam::Vec3> {
    let w = &mut play.hero.walker;
    w.put(from);
    w.body.yaw = yaw;
    w.follow_ground(&play.ground);
    w.from = (w.body.position, w.body.yaw);
    w.from_heading = w.body.yaw;
    play.hero.key("SCAN_W", true);
    let mut out = Vec::new();
    for _ in 0..(60 * seconds) {
        play.hero.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        out.push(play.hero.walker.drawn(play.hero.time_ms).0);
    }
    play.hero.key("SCAN_W", false);
    out
}

#[test]
#[ignore = "needs the game install"]
fn q_walks_the_hero_straight_on_and_off_and_a_strafe_or_a_walk_back_ends_it() {
    use glam::Vec3;

    let (mut play, _) = mission_01_play();
    let tick = |play: &mut parkan_world::play::Play, seconds: f32| {
        for _ in 0..(seconds * 60.0) as usize {
            play.update_input();
            play.tick(1000.0 / 60.0, [0.0; 2]);
        }
    };
    let at = |play: &parkan_world::play::Play| play.hero.walker.body.position;
    let start = at(&play);
    tick(&mut play, 0.5);

    // Q with no key held runs the hero as W does, and it keeps running with nothing held.
    play.key("SCAN_Q", true);
    play.key("SCAN_Q", false);
    tick(&mut play, 3.0);
    let ran = at(&play).truncate().distance(start.truncate());
    assert!(ran > 20.0, "it runs on its own: {ran:.1} m in 3 s");

    // Q again stops it.
    play.key("SCAN_Q", true);
    play.key("SCAN_Q", false);
    tick(&mut play, 1.0);
    let stopped = at(&play);
    tick(&mut play, 2.0);
    assert!(at(&play).truncate().distance(stopped.truncate()) < 1.0, "Q again stands it: {}", at(&play));

    // A strafe ends it: the hero stands once the key comes up, and stays standing.
    for key in ["SCAN_A", "SCAN_D", "SCAN_S"] {
        play.key("SCAN_Q", true);
        play.key("SCAN_Q", false);
        tick(&mut play, 1.0);
        play.key(key, true);
        tick(&mut play, 0.5);
        play.key(key, false);
        tick(&mut play, 0.5);
        let held = at(&play);
        tick(&mut play, 2.0);
        let after = at(&play).truncate().distance(held.truncate());
        assert!(after < 1.0, "{key} ends the walk: {after:.1} m more after it came up");
    }

    // Put back where it started, the hero on Q walks the way it faces.
    let heading = play.hero.walker.body.yaw;
    play.hero.walker.put(start);
    play.hero.walker.body.yaw = heading;
    play.key("SCAN_Q", true);
    play.key("SCAN_Q", false);
    tick(&mut play, 2.0);
    let went = at(&play) - start;
    let along = Vec3::new(-heading.sin(), heading.cos(), 0.0);
    assert!(went.truncate().dot(along.truncate()) > 0.9 * went.truncate().length(), "straight ahead: {went}");
    play.key("SCAN_Q", true);
    play.key("SCAN_Q", false);
}

#[test]
#[ignore = "needs the game install"]
fn the_hero_crosses_mission_01s_bridge_on_its_deck() {
    use glam::Vec3;
    let (mut play, _) = mission_01_play();
    // From the south bank, north along the bridge (docs/24, "Standing on a bridge").
    let path = walk(&mut play, Vec3::new(790.5, 540.0, 40.0), 0.0, 22);
    let over_gorge: Vec<&Vec3> = path.iter().filter(|p| (620.0..760.0).contains(&p.y)).collect();
    assert!(!over_gorge.is_empty(), "it reaches the gorge");
    let lowest = over_gorge.iter().map(|p| p.z).fold(f32::MAX, f32::min);
    assert!(lowest > 10.0, "on the deck the whole way over the gorge, not below {lowest}");
    assert!(path.last().unwrap().y > 800.0, "and off the far end: {}", path.last().unwrap());
}

/// The control for a unit in an interior taking no sunlight: Mission 01's bridge deck is a
/// building's face, so the hero on it hangs on the bridge, but on an `o*` node, whose stream-1
/// flags carry no bit 0, and the sun lights it (docs/11, "What a light does to a surface").
#[test]
#[ignore = "needs the game install"]
fn the_hero_on_mission_01s_bridge_deck_hangs_on_the_bridge_and_takes_the_sun() {
    use glam::Vec3;
    let (mut play, _) = mission_01_play();
    let w = &mut play.hero.walker;
    w.put(Vec3::new(790.5, 690.0, 40.0));
    w.follow_ground(&play.ground);
    w.from = (w.body.position, w.body.yaw);
    for _ in 0..30 {
        play.hero.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let (b, _) = play.hero.walker.ground.and_then(|h| h.solid).expect("on the bridge's deck");
    assert_eq!(play.units[b].kind, parkan_formats::mission::KIND_BUILDING);
    assert!(!play.sunless(None), "the deck is the bridge's exterior");
    assert_eq!(play.room_light(None), None, "and a bridge carries no lamps to light him");
}

/// What holds a machine the AI drives off a slope is where it is sent, not a brake (docs/24,
/// "Ground and slope"). The AI's own control path, from the order on: a warbot told to go from the
/// foot of Tut_1's 40 degree face to the plateau over it is routed by the walkable areals, every
/// point of its walk on ground under the cone but for what the areals themselves hold, with
/// nothing braking it; and it gets there.
#[test]
#[ignore = "needs the game install"]
fn the_ai_is_kept_off_a_face_past_the_cone_by_the_areals_it_walks_with_no_brake_on_it() {
    use glam::Vec3;
    use parkan_sim::orders::{self, Order, Target};
    use parkan_world::factory::Project;

    let (mut play, _) = mission_01_play();
    let graph = play.graph.clone().expect("Tut_1 has an areal map");
    let hit = play.ground.below(125.0, 1050.0, 1.0e5).expect("ground at (125, 1050)");
    let cone = 0.6f32.to_degrees();
    assert!(hit.normal.z.acos().to_degrees() > cone, "a face past the cone");
    assert!(!graph.usable(125.0, 1050.0), "on an areal no walker is sent to");
    // Two walkable places the straight line between which runs over ground past the cone, and
    // which the areals join.
    let open = |p: Vec3| graph.usable(p.x, p.y) && !graph.in_footprint(p.x, p.y);
    let steep = |play: &parkan_world::play::Play, a: Vec3, b: Vec3| {
        (0..=64).any(|s| {
            let p = a.lerp(b, s as f32 / 64.0);
            play.ground.below(p.x, p.y, 1.0e5).is_some_and(|h| h.normal.z.acos().to_degrees() > cone)
        })
    };
    let (lo, hi) = play.ground.bounds();
    let spot = |i: usize, j: usize| {
        Vec3::new(lo[0] + (hi[0] - lo[0]) * i as f32 / 48.0, lo[1] + (hi[1] - lo[1]) * j as f32 / 48.0, 0.0)
    };
    let spots: Vec<Vec3> =
        (1..48).flat_map(|i| (1..48).map(move |j| (i, j))).map(|(i, j)| spot(i, j)).collect();
    let spots: Vec<Vec3> = spots.into_iter().filter(|&p| open(p)).collect();
    let (foot, top) = spots
        .iter()
        .flat_map(|&a| spots.iter().map(move |&b| (a, b)))
        .find(|&(a, b)| {
            (60.0..300.0).contains(&a.distance(b))
                && steep(&play, a, b)
                && graph.route(a, b, &[], None, 2, &mut || 0.0).is_ok()
        })
        .expect("two places with a rise past the cone between them");

    let project = Project {
        path: "UNITS\\UNITS\\PREBLD\\tut3_p1.dat".into(),
        name: "SSW-X Warrior".into(),
        type_word: 0x0100_8000,
        chassis_size: 2,
        ore: 0.0,
        power: 0.0,
        lines: Vec::new(),
        sphere: None,
    };
    let t = play.spawn(&project, play.player_clan, foot, 0.0).expect("the SSW-X");
    fn walker(play: &parkan_world::play::Play, t: usize) -> &parkan_sim::machine::Walker {
        &play.robots.iter().find(|(rt, _)| *rt == t).unwrap().1.walker
    }
    assert_eq!(walker(&play, t).controller.mode, 2, "a chassis the brake would act on");
    let from = walker(&play, t).body.position;
    let order = Order { code: orders::GO, parameter: 0, target: Target::Place(top.to_array()) };
    let robot = &mut play.robots.iter_mut().find(|(rt, _)| *rt == t).unwrap().1;
    assert!(robot.behaviour.insert_order(&order, orders::INSERT_REPLACE));
    robot.order = Some(order);

    let (mut steep, mut ticks, mut reached) = (0, 0, None);
    for tick in 0..(180 * 60) {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let w = walker(&play, t);
        let p = w.body.position;
        ticks += 1;
        if w.body.ground_normal.z.acos().to_degrees() > cone {
            steep += 1;
        }
        if p.truncate().distance(top.truncate()) < 20.0 {
            reached = Some(tick as f32 / 60.0);
            break;
        }
    }
    eprintln!("{from} to {top}: {reached:?} s, {steep} of {ticks} ticks on a face past the cone");
    assert!(reached.is_some(), "it gets there, round the face");
    assert!((steep as f32) < ticks as f32 * 0.02, "and is on such a face for {steep} of {ticks} ticks");
}

/// A written velocity is not braked (`Control.dll:0x1001566b`, body `+0x1a8`), so the same chassis
/// that gets nowhere up a face past the cone under the player's keys walks up it under a Wizard's
/// point: that is the read, and why the areals have the holding of it.
#[test]
#[ignore = "needs the game install"]
fn a_slope_past_the_cone_holds_the_player_and_passes_a_written_velocity_over() {
    use glam::Vec3;
    let (mut play, _) = mission_01_play();
    assert_eq!(play.hero.walker.controller.mode, 2, "the hero's chassis is one that brakes");
    // A 40 degree face on Tut_1, past the mode-2 cone of 0.6 rad, and the way up it.
    let hit = play.ground.below(125.0, 1050.0, 1.0e5).expect("ground at (125, 1050)");
    let degrees = hit.normal.z.acos().to_degrees();
    assert!((39.0..41.0).contains(&degrees), "a {degrees} degree face");
    let up = -Vec3::new(hit.normal.x, hit.normal.y, 0.0).normalize();
    let yaw = up.y.atan2(up.x) - std::f32::consts::FRAC_PI_2;
    let from = hit.point + Vec3::new(0.0, 0.0, 20.0);

    let path = walk(&mut play, from, yaw, 6);
    let keyed = path.last().unwrap().truncate().distance(path[0].truncate());

    // The same chassis with the Wizard writing its top speed uphill, as a behaviour drives one.
    let top = play.hero.walker.limits.top_speed[1].abs();
    let w = &mut play.hero.walker;
    w.put(from);
    w.body.yaw = yaw;
    w.follow_ground(&play.ground);
    w.from = (w.body.position, w.body.yaw);
    let start = play.hero.walker.body.position;
    for _ in 0..(6 * 60) {
        let yaw = play.hero.walker.body.yaw;
        play.hero.walker.drive = Some(parkan_sim::wizard::Drive {
            velocity: Vec3::new(-yaw.sin(), yaw.cos(), 0.0) * top,
            heading: Some(yaw),
            spin: 0.0,
            flags: parkan_sim::wizard::GROUND_POINT,
            turn: glam::Quat::from_rotation_z(yaw),
        });
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let driven = play.hero.walker.body.position.truncate().distance(start.truncate());
    assert!(keyed < 2.0, "the player gets nowhere up it: {keyed} m in 6 s");
    assert!(driven > 20.0, "and a written velocity walks up it: {driven} m in 6 s");
}

#[test]
#[ignore = "needs the game install"]
fn a_stone_stops_the_hero_and_a_tree_turns_it_aside() {
    use glam::Vec3;
    let (mut play, m) = mission_01_play();
    // Object 2, s_stone_07 scaled, and object 12, s_tree_04 (docs/24, "Collision between objects").
    let stone = Vec3::from_array(m.objects[2].position) + Vec3::new(60.0, 0.0, 0.0);
    let path = walk(&mut play, stone + Vec3::new(0.0, -120.0, 40.0), 0.0, 15);
    let end = *path.last().unwrap();
    assert!(end.y < stone.y - 80.0, "held off the stone's face, not through it: {end}");
    let moved = path[path.len() - 60].distance(end);
    assert!(moved < 0.5, "and stopped there, {moved} in the last second");

    let tree = Vec3::from_array(m.objects[12].position);
    let path = walk(&mut play, tree + Vec3::new(0.0, -120.0, 40.0), 0.0, 15);
    let end = *path.last().unwrap();
    assert!(end.y > tree.y + 40.0, "past the tree: {end}");
    assert!((end.x - tree.x).abs() > 1.0, "turned aside by its trunk: {end}");
}

#[test]
#[ignore = "needs the game install"]
fn a_lake_bed_kills_the_hero_and_a_warbot_within_a_second() {
    use glam::Vec3;
    use parkan_sim::combat::Event;
    use parkan_sim::damage::Life;
    use parkan_world::play::Play;
    use parkan_world::progress::{
        STRING_MISSION_FAILED, STRING_PRESS_ESC, STRING_PRESS_L, STRING_PRESS_R, Say,
    };

    let (mut play, _) = mission_01_play();
    let tick = 1000.0 / 60.0;
    let lives = |play: &Play| -> f32 { play.hero_lives().map(Life::total).sum() };

    // On dry ground at the start, five seconds take nothing.
    let full = lives(&play);
    for _ in 0..300 {
        play.tick(tick, [0.0; 2]);
    }
    assert!(!play.hero_dead() && lives(&play) == full && full > 7000.0, "{full}");

    // Tut_1's lake east of the start: a `WATER_BOT` bed at -10.9 under water at -1.7
    // (docs/24, "Water and lava beds kill").
    let lake = Vec3::new(682.0, 667.0, 20.0);
    assert!(play.ground.water(lake.x, lake.y, 0.0).is_some_and(|z| (z + 1.73).abs() < 0.01));
    let bot = play.robots[0].0;
    put(&mut play.robots[0].1.walker, &play.ground, lake + Vec3::new(8.0, 0.0, 0.0));
    put(&mut play.hero.robot.walker, &play.ground, lake);
    play.says.clear();

    let (mut hero_died, mut bot_died) = (None, None);
    for k in 1..=90 {
        let events = play.tick(tick, [0.0; 2]);
        if play.hero_dead() && hero_died.is_none() {
            hero_died = Some(k as f32 / 60.0);
        }
        if events.iter().any(|e| matches!(e, Event::Killed { target } if *target == bot)) {
            bot_died = Some(k as f32 / 60.0);
        }
    }
    assert!(hero_died.is_some_and(|s| (0.2..=1.15).contains(&s)), "the hero dies in the lake: {hero_died:?}");
    assert!(bot_died.is_some_and(|s| s <= 1.15), "and the warbot: {bot_died:?}");
    assert!(!play.battle.combat.targets[bot].alive && lives(&play) == 0.0);
    // The hero's loss fails the mission: its panel's red title over Esc, R and L (docs/34).
    let panel = play.progression.as_ref().unwrap().panel().expect("an outcome");
    let strings = &play.progression.as_ref().unwrap().strings;
    assert_eq!((panel.won, &panel.title), (false, &strings[&STRING_MISSION_FAILED]));
    let lines = [STRING_PRESS_ESC, STRING_PRESS_R, STRING_PRESS_L].map(|id| strings[&id].clone());
    assert_eq!(panel.lines, lines);
    assert!(play.says.iter().any(|s| matches!(s, Say::Voice(_))), "VOICE_MISSION_FAIL: {:?}", play.says);

    let at = play.hero.walker.body.position;
    // View state 4 (docs/40): the world is drawn from the level's second camera, placed over
    // where the hero fell, 16 over the highest surface there, level, along the hero's own x
    // axis, with the command camera's field; in single play it does not move.
    let eye = play.eye();
    assert_eq!(play.fallen, Some(eye));
    assert!((eye.position.truncate() - at.truncate()).length() < 0.01, "{:?} over {at:?}", eye.position);
    let under = play.ground.below(at.x, at.y, 1.0e4).map_or(f32::MIN, |h| h.point.z);
    assert!(
        eye.position.z >= under + parkan_world::play::FALLEN_ABOVE - 1e-3,
        "{} over {under}",
        eye.position.z
    );
    let (_, yaw) = play.hero.walker.drawn(play.hero.time_ms);
    assert!((eye.forward - Vec3::new(yaw.cos(), yaw.sin(), 0.0)).length() < 1e-5, "{:?}", eye.forward);
    assert_eq!((eye.up, eye.fov_x), (Vec3::Z, parkan_world::command::FIELD));
    for _ in 0..60 {
        play.tick(tick, [0.0; 2]);
    }
    assert_eq!(play.hero.walker.body.position, at, "a dead hero stays where it died");
    assert_eq!(play.eye(), eye, "and the camera over it holds still");
}

/// The unit the player looks out of runs its life update and its power tick at every tick
/// (`Control.dll:0x1000c7ce`): its render sets the control's `+0xd4` to 100 each frame it draws
/// it through its own first-person view (`AniMesh.dll:0x1001505a`), and the tick counts it down.
/// So in Tut_1's lake the hero on foot loses life at every tick. Through the outer camera it is
/// drawn at a level of the shade's, never 4, and 100 ticks on it is back on the 218.75 to
/// 281.25 ms every other object keeps.
#[test]
#[ignore = "needs the game install"]
fn the_hero_looked_out_of_loses_life_in_a_lake_at_every_tick_and_through_the_outer_camera_does_not() {
    use glam::Vec3;
    use parkan_formats::controls::CMD_JAMES_OUTER_CAMERA;
    use parkan_sim::damage::Life;
    use parkan_world::play::Play;

    let tick = 1000.0 / 60.0;
    let hero = |play: &Play| -> f32 { play.hero_lives().map(Life::total).sum() };
    // The ticks of the 24 after the hero's first loss in the lake on which it lost life.
    let wade = |outer: bool| -> usize {
        let (mut play, _) = mission_01_play();
        if outer {
            let eye = play.eye();
            let view = parkan_world::play::View {
                eye: eye.position,
                look: eye.forward,
                view_proj: glam::Mat4::IDENTITY,
                shift: false,
            };
            assert!(play.command(CMD_JAMES_OUTER_CAMERA, &view));
        }
        for _ in 0..120 {
            play.tick(tick, [0.0; 2]);
        }
        assert_eq!(play.outer_shows(), outer);
        let hero_target = play.battle.combat.hero_index();
        assert_eq!(play.looked_out_of(), (!outer).then_some(hero_target));
        put(&mut play.hero.robot.walker, &play.ground, Vec3::new(682.0, 667.0, 20.0));
        let full = hero(&play);
        for _ in 0..60 {
            play.tick(tick, [0.0; 2]);
            if hero(&play) < full {
                break;
            }
        }
        assert!(hero(&play) < full, "the bed is read");
        let (mut was, mut lost) = (hero(&play), 0);
        for _ in 0..24 {
            play.tick(tick, [0.0; 2]);
            lost += usize::from(hero(&play) < was);
            was = hero(&play);
        }
        assert!(!play.hero_dead());
        lost
    };
    let looking = wade(false);
    assert!(looking >= 23, "looked out of, the hero loses at every tick: {looking} of 24");
    let outer = wade(true);
    assert!((1..=2).contains(&outer), "through the outer camera, every quarter second: {outer} of 24");
}

#[test]
#[ignore = "needs the game install"]
fn mission_01s_buoys_hold_the_hero_off_their_cones() {
    use glam::Vec3;
    let (_, m) = mission_01_play();
    // The five `s_tree_29` buoys; each cone reaches 1.94 from its axis (docs/24, "What a
    // buoy does to a walker"). What the pair pushes out of it is the hero's node sphere, 1.59
    // about a centre 0.17 behind its origin, not its 2.18 agent sphere (docs/24, "Collision
    // between objects"): the hero comes within 2.7 to 2.9 of the axis, where the larger sphere
    // kept it past 3.
    let buoys: Vec<usize> =
        (0..m.objects.len()).filter(|&i| m.objects[i].path.eq_ignore_ascii_case("s_tree_29")).collect();
    assert_eq!(buoys, vec![25, 26, 27, 29, 30]);
    for &buoy in &buoys {
        let b = Vec3::from_array(m.objects[buoy].position);
        let (mut play, _) = mission_01_play();
        let path = walk(&mut play, b + Vec3::new(0.0, -25.0, 40.0), 0.0, 20);
        let closest = path.iter().map(|p| p.truncate().distance(b.truncate())).fold(f32::MAX, f32::min);
        let eye = play.hero.eye().position.truncate().distance(b.truncate());
        // The eye leans up to 0.2 ahead of him with his torso, and stays out of the cone.
        assert!(closest > 2.6 && eye > 1.94, "buoy {buoy}: the hero came within {closest}, its eye {eye}");
    }
}

#[test]
#[ignore = "needs the game install"]
fn a_driven_flyers_hull_comes_round_under_its_turret_while_the_lock_holds_and_its_pitch_never_climbs() {
    use parkan_world::factory::Project;
    use std::f32::consts::{PI, TAU};

    const TICK: f64 = 1000.0 / 60.0;
    let wrap = |a: f32| (a + PI).rem_euclid(TAU) - PI;
    let heading = |f: glam::Vec3| (-f.x).atan2(f.y);

    let (mut play, _) = mission_02_play();
    let project = Project {
        path: "UNITS\\bld_unit_-2147483647.dat".to_owned(),
        name: "LFW-2 Warrior".into(),
        type_word: 0x0100_8000,
        chassis_size: 4,
        ore: 0.0,
        power: 0.0,
        lines: Vec::new(),
        sphere: None,
    };
    let hero_at = play.hero.walker.body.position;
    let t = play
        .spawn(&project, play.player_clan, hero_at + glam::Vec3::new(8.0, 0.0, 1.0), 0.0)
        .expect("the L-2f");
    for _ in 0..30 {
        play.tick(TICK, [0.0; 2]);
    }
    assert!(!play.robots.iter().find(|(rt, _)| *rt == t).unwrap().1.walker.body.turret_lock);
    assert!(play.board(t));
    // Taken at auto-driver level 0, the bot's turret lock is on; the hero never has one.
    assert!(play.driven().walker.body.turret_lock && !play.hero.walker.body.turret_lock);
    play.key("SCAN_R", true);
    for _ in 0..(2 * 60) {
        play.update_input();
        play.tick(TICK, [0.0; 2]);
    }
    play.key("SCAN_R", false);
    // It climbs with its nose up, and is level again a second after.
    let look = play.eye().forward.z.asin().to_degrees();
    assert!(look > -30.0, "its nose is up as it climbs: {look}");
    for _ in 0..(2 * 60) {
        play.update_input();
        play.tick(TICK, [0.0; 2]);
    }

    // Taken, its turret looks ahead at a pitch value of 0.5 (`World3D.dll:0x1000ee8e`), which on
    // this hung one is 35° under the level: the opening of the recording's cockpit, all ground.
    assert!((play.eye().forward.z + 35.0_f32.to_radians().sin()).abs() < 0.03, "{}", play.eye().forward);

    // Mouse Y tilts the sight down and back up, and the height holds.
    let z0 = play.driven().walker.body.position.z;
    let look0 = play.eye().forward.z;
    for (counts, ticks) in [(6.0, 60), (-6.0, 60)] {
        let mut lowest = f32::MAX;
        for _ in 0..ticks {
            play.update_input();
            play.tick(TICK, [0.0, counts]);
            lowest = lowest.min(play.eye().forward.z);
            let z = play.driven().walker.body.position.z;
            assert!((z - z0).abs() < 1e-3, "pitch moved the flyer from {z0} to {z}");
        }
        if counts > 0.0 {
            assert!(lowest < look0 - 0.35, "the sight tilted down: {look0} to {lowest}");
        }
    }

    // Mouse X right: the turret turns right at once, and the hull comes round under it,
    // each step turning no more than 0.7 of the live yaw rate over the step, while the turret
    // holds the heading it was given.
    let rate = play.driven().walker.limits.turn[2];
    let yaw0 = play.driven().walker.body.yaw;
    for _ in 0..3 {
        play.update_input();
        play.tick(TICK, [180.0, 0.0]);
    }
    let body = play.driven().walker.body;
    let aimed = wrap(body.yaw - (body.lead - 0.5) * TAU);
    assert!(wrap(aimed - yaw0) < -2.0, "a right turn of more than two radians: {yaw0} to {aimed}");
    let mut before = body.yaw;
    let mut bounded = 0;
    let mut at_bound = 0;
    for _ in 0..(3 * 60) {
        play.update_input();
        play.tick(TICK, [0.0; 2]);
        let w = &play.driven().walker;
        let step = wrap(w.body.yaw - before);
        before = w.body.yaw;
        assert!(step <= 1e-6, "the hull only turns right: {step}");
        if step != 0.0 {
            let most = 0.7 * rate * (w.machine.step_ms / 1000.0) as f32;
            assert!(-step <= most + 1e-4, "a step of {step} against {most}");
            bounded += 1;
            at_bound += usize::from(-step > most - 1e-4);
        }
        // Whatever the hull has done, the heading the turret was given holds.
        let heading_now = wrap(w.body.yaw - (w.body.lead - 0.5) * TAU);
        assert!(wrap(heading_now - aimed).abs() < 1e-3, "the turret's heading moved to {heading_now}");
    }
    // A gap of more than two radians takes two 250 ms steps, the first at the bound.
    assert!(at_bound >= 1 && bounded >= 2, "{at_bound} of {bounded} turning steps at the bound");
    let body = play.driven().walker.body;
    assert!((body.lead - 0.5).abs() < 1e-3, "the gap closed: {}", body.lead);
    assert!(wrap(body.yaw - aimed).abs() < 0.02, "the hull faces where the turret was aimed");
    let eye = play.eye();
    assert!(wrap(heading(eye.forward) - aimed).abs() < 0.05, "and the sight still looks there");
    // W now flies that way, and looking down on the way never takes it down.
    let a = play.driven().walker.body.position;
    play.key("SCAN_W", true);
    for _ in 0..60 {
        play.update_input();
        play.tick(TICK, [0.0, 3.0]);
    }
    play.key("SCAN_W", false);
    let b = play.driven().walker.body.position;
    assert!(wrap(heading(b - a) - aimed).abs() < 0.05, "flew along {} for {aimed}", heading(b - a));
    assert!(b.z >= a.z - 1e-3, "never down with the sight: {} to {}", a.z, b.z);

    // Keypad 5 lets the turret turn alone, and the spin key turns the hull at 0.7 of the rate.
    play.key("SCAN_G_5", true);
    assert!(!play.driven().walker.body.turret_lock);
    let yaw1 = play.driven().walker.body.yaw;
    for _ in 0..20 {
        play.update_input();
        play.tick(TICK, [12.0, 0.0]);
    }
    for _ in 0..60 {
        play.update_input();
        play.tick(TICK, [0.0; 2]);
    }
    assert!(wrap(play.driven().walker.body.yaw - yaw1).abs() < 1e-5, "unlocked, the hull stays");
    play.key("SCAN_COMMA", true);
    for _ in 0..30 {
        play.update_input();
        play.tick(TICK, [0.0; 2]);
    }
    play.key("SCAN_COMMA", false);
    let spun = wrap(play.driven().walker.body.yaw - yaw1);
    assert!(spun > 0.25 * rate && spun <= 0.7 * rate * 0.5 + 0.1, "a left spin of {spun} in 0.5 s");
    // Locked again, the hull swings round to the turret it left behind.
    play.key("SCAN_G_5", true);
    for _ in 0..(4 * 60) {
        play.update_input();
        play.tick(TICK, [0.0; 2]);
    }
    assert!((play.driven().walker.body.lead - 0.5).abs() < 1e-3);
    // Getting out lets the lock go.
    play.key("SCAN_F", true);
    for _ in 0..(8 * 60) {
        play.update_input();
        play.tick(TICK, [0.0; 2]);
    }
    play.key("SCAN_F", false);
    assert!(play.roll_back());
    let robot = &play.robots.iter().find(|(rt, _)| *rt == t).unwrap().1;
    assert!(!robot.walker.body.turret_lock && robot.walker.body.spin_set == [0.0; 3]);
}

/// Docs/24, "A flyer's height": the sight's pitch moves a driven flyer nowhere, and the ground
/// moves a low one, up alone. Mission 04's helicopter, boarded where it stands and held on W up
/// the valley's west side, is flown three times by the same input but for the mouse's Y: the sight
/// left alone, brought down and brought up. The three heights are one in every frame; it rises
/// only in a frame whose ground holds its sphere up (`Control.dll:0x1001b3c3`), with no vertical
/// velocity of its own, so the speed figure never leaves the level's; and it never comes down.
///
/// *Seen* in "Let's Play - Parkan: Iron Strategy, Part 3": the hero's LFW-2 crosses a ridge at
/// 17:32.0-17:34.5 with the altitude figure going 168, 172, 175, 178, 180, 182 at a speed figure
/// of 77, its level one -- held on R it reads 85 -- and the 182 stays as the ground falls away.
#[test]
#[ignore = "needs the game install"]
fn a_low_flyer_driven_up_a_slope_is_lifted_by_the_ground_alone_whatever_its_sight_does() {
    const TICK: f64 = 1000.0 / 60.0;

    let fly = |counts: f32| {
        let (mut play, m) = mission_04_play();
        let t = object_target(&play, &m, "tut4_f1.dat");
        let r = play.robots.iter().position(|(rt, _)| *rt == t).expect("the helicopter");
        play.units[t].clan = Some(play.player_clan);
        play.robots[r].1.walker.body.yaw = std::f32::consts::FRAC_PI_2;
        // The helicopter is tiny; boarding it stands in for taking it over from command mode.
        play.robots[r].1.size_class = 4;
        let at = play.robots[r].1.walker.body.position;
        play.hero.walker.put(at + glam::Vec3::new(5.0, 0.0, 0.0));
        for _ in 0..30 {
            play.update_input();
            play.tick(TICK, [0.0; 2]);
        }
        assert!(play.board(t));
        play.robots[r].1.walker.body.yaw = std::f32::consts::FRAC_PI_2;
        play.key("SCAN_W", true);
        // Each frame's height, the gap under its sphere, and its velocity's length.
        let mut run = Vec::new();
        for frame in 0..(16 * 60) {
            play.update_input();
            play.tick(TICK, [0.0, if frame < 120 { counts } else { 0.0 }]);
            let robot = play.driven();
            let w = &robot.walker;
            let centre = w.drawn(robot.time_ms).0 + w.drawn_turn(robot.time_ms) * w.centre;
            let under = w.ground.expect("ground under it").point.z;
            run.push((w.body.position.z, centre.z - under - w.radius, w.body.velocity));
        }
        (run, play.eye().forward.z)
    };
    let (level, sight) = fly(0.0);
    let (down, down_sight) = fly(4.0);
    let (up, up_sight) = fly(-4.0);
    assert!(down_sight < sight - 0.2 && up_sight > sight + 0.2, "{down_sight} {sight} {up_sight}");
    for (frame, ((a, b), c)) in level.iter().zip(&down).zip(&up).enumerate() {
        assert_eq!((a.0, a.0), (b.0, c.0), "the sight moved the flyer at frame {frame}");
    }
    let mut lifted = 0;
    for pair in level.windows(2) {
        let (before, now) = (pair[0], pair[1]);
        assert!(now.0 >= before.0 - 1e-4, "it came down from {} to {}", before.0, now.0);
        assert!(now.1 > -1e-3, "its sphere stands in the ground: {}", now.1);
        assert_eq!(now.2[2], 0.0, "it has no climb of its own");
        if now.0 > before.0 + 1e-4 {
            assert!(now.1 < 1e-3, "it rose with {} of air under it", now.1);
            lifted += 1;
        }
    }
    let rose = level.last().unwrap().0 - level[0].0;
    let free = level.iter().filter(|f| f.1 > 1.0).count();
    eprintln!(
        "the helicopter rose {rose:.1} m in {lifted} of {} frames, {free} of them over air",
        level.len()
    );
    assert!(rose > 20.0 && lifted > 60, "the slope lifts it: {rose} m in {lifted} frames");
    assert!(free > 10, "the ground falls away under it in {free} frames, and it stays up");
}

#[test]
#[ignore = "needs the game install"]
fn a_units_live_limits_come_from_its_engine_and_load_so_a_driven_hull_follows_its_turret_at_the_games_rate() {
    use parkan_world::factory::Project;
    use std::f32::consts::{PI, TAU};
    const TICK: f64 = 1000.0 / 60.0;
    let wrap = |a: f32| (a + PI).rem_euclid(TAU) - PI;

    // Mission 03's transport runs at 24 m/s, not its chassis's authored 33.3; the hero, its 10,000 t
    // payload all but spare, keeps 14 less 2 mm/s.
    let (play, m) = mission_03_play();
    let transport = object_target(&play, &m, "tut3_t.dat");
    let robot = &play.robots.iter().find(|(t, _)| *t == transport).unwrap().1;
    let top = robot.walker.limits.top_speed[1];
    assert!((top - 23.98).abs() < 0.01, "the transport's live top speed {top}");
    let hero = play.hero.walker.limits.top_speed[1];
    assert!((hero - 13.998).abs() < 1e-3, "the hero's {hero}");

    // Aboard, the hull comes round at 0.7 of the live yaw rate: docs/30's worked 1.89, 1.07 and
    // 1.32 rad/s on Mission 02's warbot, Mission 04's HQ and its helicopter.
    for (path, want) in [
        ("UNITS\\UNITS\\PREBLD\\tut2_f1.dat", 1.889),
        ("UNITS\\UNITS\\HQ\\tut4_hq.dat", 1.071),
        ("UNITS\\UNITS\\BATTLE\\tut4_f1.dat", 1.320),
    ] {
        let (mut play, _) = mission_02_play();
        let project = Project {
            path: path.to_owned(),
            name: String::new(),
            type_word: 0x0100_8000,
            chassis_size: 4,
            ore: 0.0,
            power: 0.0,
            lines: Vec::new(),
            sphere: None,
        };
        let at = play.hero.walker.body.position + glam::Vec3::new(12.0, 0.0, 3.0);
        let t = play.spawn(&project, play.player_clan, at, 0.0).unwrap();
        for _ in 0..30 {
            play.tick(TICK, [0.0; 2]);
        }
        let r = play.robots.iter().position(|(rt, _)| *rt == t).unwrap();
        // The helicopter is tiny; boarding it stands in for taking it over from command mode.
        play.robots[r].1.size_class = 4;
        assert!(play.board(t), "{path}");
        for _ in 0..3 {
            play.update_input();
            play.tick(TICK, [180.0, 0.0]);
        }
        let mut before = play.driven().walker.body.yaw;
        let mut rates = Vec::new();
        for _ in 0..60 {
            play.update_input();
            play.tick(TICK, [0.0; 2]);
            let w = &play.driven().walker;
            let step = wrap(w.body.yaw - before);
            before = w.body.yaw;
            if step != 0.0 {
                rates.push(step.abs() / (w.machine.step_ms as f32 / 1000.0));
            }
        }
        assert!(rates.len() >= 2 && (rates[0] - want).abs() < 0.005, "{path}: {rates:?} against {want}");

        // The engine's node at half its life halves the live yaw rate the tick after.
        let turn = play.driven().walker.limits.turn[2];
        let chassis = play.driven().chassis_part;
        let life = play.battle.combat.targets[t].parts[chassis].life.as_mut().unwrap();
        life.nodes[0].life = life.nodes[0].max / 2.0;
        play.tick(TICK, [0.0; 2]);
        let halved = play.driven().walker.limits.turn[2];
        assert!((halved - turn / 2.0).abs() < 1e-3, "{path}: {turn} to {halved}");
    }
}

/// A contact point sits on the node its first triple's second slot names; the third slot
/// is the node it dies with, a damage reference and not a frame (docs/24, "A contact point
/// sits on one node and dies with another"). A wheeled chassis authors its `weel_*` points
/// on the body, at the tyres, so its wheels land on the ground; posing them on the wheel
/// node instead drops them clear under the tyres and the whole bot visibly hovers.
#[test]
#[ignore = "needs the game install"]
fn c03_02s_wheeled_warbots_stand_on_their_tyres_their_contacts_being_authored_there() {
    use parkan_formats::control::CONTACT_SUPPORT;
    use parkan_sim::machine::Frames;

    let mut play = campaign_play("MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.02");
    play_for(&mut play, 1.0, |_| {});

    let mut heavies = 0;
    for (_, robot) in &play.robots {
        let w = &robot.walker;
        let Some(feet) = &w.feet else { continue };
        let record = &robot.parts[robot.chassis_part].record;
        if !record.starts_with("R_B_03") && !record.starts_with("R_M_04") {
            continue;
        }
        let state = &w.controller.states[w.machine.current];
        let last = Frames { a: state.pair_a[1], b: state.pair_b[1], weight: w.machine.q };
        let placed: Vec<glam::Vec3> = state
            .contacts
            .iter()
            .filter(|c| c.flags & CONTACT_SUPPORT != 0)
            .filter_map(|c| feet.place(c.point, last))
            .collect();
        assert!(!placed.is_empty(), "{record} has support contacts");

        // The tyres: the contacts sit on them, not under them. Posed on the wheel node
        // instead, R_B_03's lowest lands 2.23 below its own lowest vertex.
        let lowest = placed.iter().map(|p| p.z).fold(f32::MAX, f32::min);
        assert!((lowest - -w.base).abs() < 0.05, "{record} contacts at {lowest}, tyres at {}", -w.base);

        // And inside the hull, which is what the wrong node breaks most plainly: it threw
        // R_B_03's front-right contact out to x 6.24 on a hull 8.02 wide.
        let half_width = placed.iter().map(|p| p.x.abs()).fold(0.0, f32::max);
        assert!(half_width < 4.01, "{record} contact {half_width} off centre, hull half-width 4.01");

        if record == "R_B_03" {
            let p = w.body.position;
            let under = play.ground.below(p.x, p.y, p.z + w.sphere_radius).expect("ground below it");
            // Level ground puts it on its tyres; broken ground holds it at the highest
            // wheel, which measured up to 0.67 across the campaign, never the 2.23 the
            // wheel node's frame gave it everywhere.
            let clear = p.z - w.base - under.point.z;
            assert!((-0.1..1.0).contains(&clear), "{record} rides {clear} clear");
            heavies += 1;
        }
    }
    assert_eq!(heavies, 2, "Mission C03/02 stands two R_B_03");
}

/// A walker's feet ask for `CONTACT_PLACE` to be worked out from the state's own pose
/// (docs/24, "A walker's feet lie flat where the animation lays them"). The hero's
/// `r_h_02` authors none of its 210 contacts with `CONTACT_PLACE` and every one with
/// `CONTACT_PLACE_BY_POSE`; the pose gives it to 190 of them and withholds it from the 20
/// whose foot is on its side at the end of the step.
#[test]
#[ignore = "needs the game install"]
fn the_heros_feet_place_in_the_states_whose_last_pose_stands_them_up_and_not_in_the_rest() {
    use parkan_formats::control::{CONTACT_PLACE, CONTACT_PLACE_BY_POSE};
    use parkan_formats::{landmesh, mission};
    use parkan_sim::ground::Ground;
    use parkan_world::{assembly::Assembly, hero::Hero};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    let mut assembly = Assembly::new(&game).unwrap();
    let (mut hero, _) = Hero::load(&mut assembly, &m).unwrap().expect("Mission 01 has a hero");
    let land = landmesh::load(&gamedir::resolve(&game, "DATA/MAPS/Tut_1/Land.msh").unwrap()).unwrap();
    hero.tick(1000.0 / 60.0, [0.0; 2], &Ground::new(land), |_, _| true);

    let contacts: Vec<u32> =
        hero.walker.controller.states.iter().flat_map(|s| s.contacts.iter().map(|c| c.flags)).collect();
    assert_eq!(contacts.len(), 210, "r_h_02: two feet on 105 states");
    assert!(contacts.iter().all(|f| f & CONTACT_PLACE_BY_POSE != 0), "every one asks the pose");
    let placed = contacts.iter().filter(|f| *f & CONTACT_PLACE != 0).count();
    assert_eq!(placed, 190, "the pose stands 190 of the 210 up");
}

/// A contact whose flags carry `CONTACT_PLACE` lays the node it carries along the ground
/// under it (docs/28, "The belt lies along the ground"). Twelve contacts in the game do:
/// the four `weel_*` of each tracked chassis, whose carriers are the belt nodes. So a
/// Medium Track warbot parked across a slope tilts its four belts onto it and leaves its
/// hull where it stood.
#[test]
#[ignore = "needs the game install"]
fn a_tracked_warbots_belts_lie_along_the_ground_under_them_and_its_hull_does_not_move() {
    use parkan_formats::control::CONTACT_PLACE;
    use parkan_formats::pose::{Pose, multiply};
    use std::f32::consts::FRAC_PI_2;

    let mut play = campaign_play(gamedir::C01_MISSION_04);
    play_for(&mut play, 1.0, |_| {});
    let r = play
        .robots
        .iter()
        .position(|(_, rb)| rb.parts[rb.chassis_part].record.starts_with("R_M_04"))
        .expect("C01 Mission 04 places two Medium Track warbots");

    // The four contacts that ask for it, and the nodes they carry. The M-42t's `weel_*`
    // points all sit on node 0, the hull, and each carries a belt node of its own.
    let carriers: Vec<usize> = {
        let w = &play.robots[r].1.walker;
        let feet = w.feet.as_ref().expect("a tracked chassis has contact points");
        let placing: Vec<i32> = w.controller.states[w.machine.current]
            .contacts
            .iter()
            .filter(|c| c.flags & CONTACT_PLACE != 0)
            .map(|c| c.point)
            .collect();
        assert_eq!(placing.len(), 4, "the M-42t's four belts");
        assert!(placing.iter().all(|&p| feet.points[p as usize].nodes().0 == 0), "all on the hull");
        placing.iter().map(|&p| feet.carrier(p).unwrap()).collect()
    };
    let mut sorted = carriers.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 4, "four distinct belt nodes: {carriers:?}");
    assert!(!carriers.contains(&0), "none of them is the hull");

    // Somewhere sloped to park it: a face between 15 and 35 degrees off level.
    let ([lo_x, lo_y], [hi_x, hi_y]) = play.ground.bounds();
    let top = play.ground.world_box().1.z + 10.0;
    let mut slope = None;
    let mut x = lo_x + 20.0;
    while x < hi_x - 20.0 && slope.is_none() {
        let mut y = lo_y + 20.0;
        while y < hi_y - 20.0 {
            if let Some(hit) = play.ground.below(x, y, top)
                && (0.82..0.97).contains(&hit.normal.z)
            {
                slope = Some(glam::Vec3::new(x, y, hit.point.z));
                break;
            }
            y += 8.0;
        }
        x += 8.0;
    }
    let at = slope.expect("Mission 04's map has a slope");

    let turn_of = |robot: &mut parkan_world::robot::Robot, node: usize| {
        let tilted = robot.chassis_pose(node);
        let held = std::mem::take(&mut robot.walker.placed);
        let level = robot.chassis_pose(node);
        robot.walker.placed = held;
        let [w, i, j, k] = level.rotation;
        (tilted, level, multiply(tilted.rotation, [w, -i, -j, -k]))
    };

    for &yaw in &[0.0, FRAC_PI_2] {
        // Put there level, and read two frames on: the ground contact has laid the belts, and the
        // hull, which rights itself along the ground by the state step, still stands level.
        let now = {
            let (robots, ground) = (&mut play.robots, &play.ground);
            let robot = &mut robots[r].1;
            let w = &mut robot.walker;
            w.body.yaw = yaw;
            w.drive = None;
            (w.body.velocity, w.body.command, w.body.spin) = ([0.0; 3], [0.0; 3], [0.0; 3]);
            (w.body.tilt, w.from_tilt) = ([0.0; 2], [0.0; 2]);
            put(w, ground, at);
            let mut now = w.machine.clock_ms;
            for _ in 0..2 {
                now += 1000.0 / 60.0;
                w.advance(now, ground);
            }
            robot.time_ms = now;
            now
        };
        assert_eq!(play.robots[r].1.walker.placed.len(), 4, "four belts laid on the ground");

        let hull = play.robots[r].1.chassis_pose(0);
        let mut steepest = 0.0_f32;
        for (i, &node) in carriers.iter().enumerate() {
            // The ground under this contact, in the machine's own frame.
            let (axis, normal) = {
                let w = &play.robots[r].1.walker;
                let feet = w.feet.as_ref().unwrap();
                let state = &w.controller.states[w.machine.current];
                let (frames, turn) = (w.frames(now), w.drawn_turn(now));
                let point = state.contacts.iter().filter(|c| c.flags & CONTACT_PLACE != 0).nth(i).unwrap();
                let place = w.drawn(now).0 + turn * feet.place(point.point, frames).unwrap();
                let hit = play.ground.search(place, w.radius).on.expect("ground under a belt");
                (feet.axis(point.point, frames).unwrap(), turn.inverse() * hit.normal)
            };
            let robot = &mut play.robots[r].1;
            let (tilted, level, turn) = turn_of(robot, node);

            // The node stays where it stood -- only its attitude changes.
            for (a, b) in tilted.translation.iter().zip(level.translation) {
                assert!((a - b).abs() < 1e-9, "belt {node} moved: {tilted:?} against {level:?}");
            }
            // And the turn is the one that takes the contact's own axis onto the ground's
            // normal: the belt lies along the slope under it.
            let turned = Pose { translation: [0.0; 3], rotation: turn }.apply(axis.as_dvec3().to_array());
            let turned = glam::Vec3::new(turned[0] as f32, turned[1] as f32, turned[2] as f32);
            assert!((turned - normal).length() < 1e-4, "belt {node}: {turned:?} against {normal:?}");
            steepest = steepest.max(axis.dot(normal).clamp(-1.0, 1.0).acos().to_degrees());
        }
        eprintln!("yaw {yaw:.2}: a belt is turned up to {steepest:.1} degrees against the hull");
        assert!(steepest > 10.0, "the ground under the belts is only {steepest} degrees off level");
        // The hull is posed exactly as it was: no contact carries node 0.
        assert_eq!(play.robots[r].1.chassis_pose(0), hull);
    }
}

#[test]
#[ignore = "needs the game install"]
fn mission_04s_helicopter_rides_up_a_slope_on_its_body_sphere_with_its_eye_above_the_ground() {
    const TICK: f64 = 1000.0 / 60.0;
    let (mut play, _) = mission_04_play();
    let r = play.robots.iter().position(|(t, _)| play.units[*t].logical_id == 3).expect("tut4_f1");
    let t = play.robots[r].0;
    {
        let heli = &play.robots[r].1;
        // The body sphere: the agent's sphere's radius, the chassis's, the hung turret's and its
        // two guns' header spheres joined, 2.45, about the node sphere's centre, 0.52 below the
        // origin (docs/24, "Finding the ground").
        assert!((heli.walker.radius - 2.4456).abs() < 1e-3, "{}", heli.walker.radius);
        assert!((heli.walker.centre.z + 0.524).abs() < 1e-3, "{:?}", heli.walker.centre);
    }
    // Taken over as from command mode: the player's, boarded where it stands.
    play.units[t].clan = Some(play.player_clan);
    play.robots[r].1.size_class = 4;
    // On Standby, so that it is not given the escape off the non-walkable areal it stands over
    // (docs/24, "Walking out") before it is boarded.
    play.robots[r].1.behaviour.tasks = vec![parkan_sim::behaviour::Task::StayGround];
    let at = play.robots[r].1.walker.body.position;
    play.hero.walker.put(at + glam::Vec3::new(5.0, 0.0, 0.0));
    for _ in 0..30 {
        play.tick(TICK, [0.0; 2]);
    }
    assert!(play.board(t));
    // W toward the valley's west slope for 12 s at 14 m/s: the helicopter rides 57 m up it, and its
    // eye, 1.6 m under the origin in the hung turret, keeps 0.9 m or more over the ground. On the
    // chassis's own sphere it dipped 0.4 m under.
    let z0 = play.driven().walker.body.position.z;
    let mut lowest = f32::MAX;
    play.key("SCAN_W", true);
    for _ in 0..(12 * 60) {
        play.update_input();
        play.tick(TICK, [0.0, 1.0]);
        let eye = play.eye().position;
        let ground = play.ground.below(eye.x, eye.y, eye.z + 50.0).map_or(f32::MIN, |h| h.point.z);
        lowest = lowest.min(eye.z - ground);
    }
    play.key("SCAN_W", false);
    let climbed = play.driven().walker.body.position.z - z0;
    assert!(climbed > 50.0, "rode up {climbed}");
    assert!(lowest > 0.5, "the eye stays above the ground: at least {lowest}");
}

/// The Iron Monster's valley is cut by a canyon, and one bridge crosses it. The canyon floor
/// and walls are not walkable (their areals' first flag word is 0), so the walker's global path
/// from the south bank to the north goes over the bridge's deck, half to half, and a goal on the
/// canyon floor is refused. A warbot sent across keeps out of the canyon, where a straight walk
/// took it down before (docs/24, "The global path").
#[test]
#[ignore = "needs the game install"]
fn c02_m01s_warbots_cross_the_canyon_by_its_bridge_and_are_never_sent_down_into_it() {
    use glam::Vec3;
    use parkan_sim::orders::{self, Order, Target};
    use parkan_sim::path::{VERTEX_EXIT, VERTEX_JOIN};

    let mut play = campaign_play(gamedir::C02_MISSION_01);
    let graph = play.graph.clone().expect("KM_4 has an areal map");
    let north = Vec3::new(433.0, 780.0, 47.0);
    let floor = Vec3::new(427.0, 645.0, 18.0);
    assert!(graph.usable(502.0, 551.0) && graph.usable(north.x, north.y), "both banks are walkable");
    assert!(!graph.usable(floor.x, floor.y), "the canyon floor is not");

    // The bridge's two halves: an exit on walkable ground at either bank, and ends that join.
    let bridge = |play: &parkan_world::play::Play, t: usize| {
        play.units[t].type_word == parkan_world::play::BUILDING_BRIDGE
    };
    let ways = play.hall_ways(false);
    let ways: Vec<_> = ways.into_iter().filter(|&(b, _)| bridge(&play, b)).collect();
    assert_eq!(ways.len(), 2);
    let flagged = |w: &parkan_sim::path::Way, flag: u32| -> Vec<Vec3> {
        (0..w.points.len()).filter(|&v| w.flags[v] & flag != 0).map(|v| w.points[v]).collect()
    };
    for (_, way) in &ways {
        let exits = flagged(way, VERTEX_EXIT);
        assert!(exits.iter().any(|p| graph.usable(p.x, p.y)), "an exit on a bank: {exits:?}");
    }
    let (a, b) = (flagged(&ways[0].1, VERTEX_JOIN), flagged(&ways[1].1, VERTEX_JOIN));
    assert!(a.iter().any(|p| b.iter().any(|q| p.distance(*q) < 50.0)), "the halves join: {a:?} {b:?}");
    let deck: Vec<Vec3> = ways.iter().flat_map(|(_, w)| w.points.clone()).collect();

    // `21mwlk1`, logical id 24, stands on the south bank.
    let t = play.units.iter().position(|u| u.logical_id == 24).expect("unit 24");
    let at = |play: &parkan_world::play::Play| {
        play.robots.iter().find(|(rt, _)| *rt == t).expect("a robot").1.walker.body.position
    };
    let from = at(&play);
    assert!(from.y < 600.0 && graph.usable(from.x, from.y), "{from}");
    let legs = route(&mut play, t, from, north);
    assert_eq!(legs.last(), Some(&north));
    assert!(legs.iter().any(|p| deck.contains(p)), "over the bridge: {legs:?}");
    let mut start = from;
    for &end in &legs {
        if !(deck.contains(&start) && deck.contains(&end)) {
            for s in 0..=50 {
                let p = start.lerp(end, s as f32 / 50.0);
                assert!(graph.usable(p.x, p.y), "{p} off walkable ground, from {start} to {end}: {legs:?}");
            }
        }
        start = end;
    }
    assert!(route(&mut play, t, from, floor).is_empty(), "a goal on the canyon floor is refused");

    // Sent across, it walks over the deck and never down into the canyon, some 30 m below.
    let order = Order { code: orders::GO, parameter: 0, target: Target::Place(north.to_array()) };
    let robot = &mut play.robots.iter_mut().find(|(rt, _)| *rt == t).unwrap().1;
    assert!(robot.behaviour.insert_order(&order, orders::INSERT_REPLACE));
    robot.order = Some(order);
    let (mut lowest, mut crossed) = (f32::MAX, false);
    // A go that ends at a place stands a patrol about it, so where it is at the end is that
    // patrol's; what matters is that it got there.
    let mut reached = false;
    for _ in 0..(90 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let p = at(&play);
        lowest = lowest.min(p.z);
        crossed |= (620.0..700.0).contains(&p.y) && p.z > 55.0;
        reached |= p.truncate().distance(north.truncate()) < 30.0;
    }
    assert!(crossed, "over the deck");
    assert!(lowest > 35.0, "never below the banks: {lowest}");
    assert!(reached, "and on to its goal");
}

/// A place in a stone's box is no node of the search: a walk to one is refused, and a walker
/// standing in one walks out on its own once idle, at 7 m/s, past the box's nearest corner
/// (`Behavior.dll:0x1003e81d`, docs/24, "Walking out"). Then it can be sent anywhere again. A
/// walker shoved 30 m off its walk plans it again from where it stands (`0x1003f3a0`), where
/// without that it would make straight back for the next point on the old line.
#[test]
#[ignore = "needs the game install"]
fn c02_m02s_walker_is_refused_a_stones_box_walks_out_of_it_and_replans_when_shoved_off_its_walk() {
    use glam::Vec3;
    use parkan_sim::orders::{self, Order, Target};
    use parkan_world::play::Play;

    let mut play = campaign_play(gamedir::C02_MISSION_02);
    let graph = play.graph.clone().expect("Mission.02 has an areal map");
    let t = play.units.iter().position(|u| u.logical_id == 10).expect("unit 10");
    let at = |play: &Play| play.robots.iter().find(|(rt, _)| *rt == t).unwrap().1.walker.body.position;
    let middle = Vec3::new(997.0, 1010.0, 60.0);
    assert!(graph.usable(middle.x, middle.y) && graph.in_footprint(middle.x, middle.y));

    // Refused from outside, where the walkable word alone would let it go.
    let start = at(&play);
    assert!(!graph.in_footprint(start.x, start.y), "{start}");
    assert!(route(&mut play, t, start, middle).is_empty(), "a goal in a stone's box");

    // Put in the box under an order to stand still: it walks out all the same, and stays out.
    let order = Order { code: orders::STAYGROUND, parameter: 0, target: Target::NotDefined };
    {
        let Play { robots, ground, .. } = &mut play;
        let robot = &mut robots.iter_mut().find(|(rt, _)| *rt == t).unwrap().1;
        robot.behaviour.insert_order(&order, orders::INSERT_REPLACE);
        robot.order = Some(order);
        robot.trail.clear();
        put(&mut robot.walker, ground, middle);
    }
    let out = play.graph.as_ref().unwrap().leave_hole(middle).expect("a way out of the box");
    let mut left = None;
    for tick in 0..(60 * 60) {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let p = at(&play);
        if !graph.in_footprint(p.x, p.y) {
            left = Some(tick as f32 / 60.0);
            break;
        }
    }
    let left = left.unwrap_or_else(|| panic!("still in the box at {}, going for {out}", at(&play)));
    eprintln!("out of the box in {left} s, its point {out}");
    assert!(left > 0.1, "it takes a while");

    // Sent on, and shoved aside on the way.
    let from = at(&play);
    let goal = (1..200)
        .map(|k| from + Vec3::new(0.0, -2.0 * k as f32, 0.0))
        .rfind(|p| graph.usable(p.x, p.y) && !graph.in_footprint(p.x, p.y))
        .expect("somewhere to go");
    let order = Order { code: orders::GO, parameter: 0, target: Target::Place(goal.to_array()) };
    {
        let robot = &mut play.robots.iter_mut().find(|(rt, _)| *rt == t).unwrap().1;
        robot.behaviour.insert_order(&order, orders::INSERT_REPLACE);
        robot.order = Some(order);
    }
    for _ in 0..(4 * 60) {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let walk = play.robots.iter().find(|(rt, _)| *rt == t).unwrap().1.walk;
    assert!(walk.is_some(), "a walk held");
    let before = play.walk_seed;
    let shoved = at(&play) + Vec3::new(30.0, 0.0, 0.0);
    {
        let Play { robots, ground, .. } = &mut play;
        let robot = &mut robots.iter_mut().find(|(rt, _)| *rt == t).unwrap().1;
        put(&mut robot.walker, ground, shoved);
    }
    for _ in 0..(3 * 60) {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    // A plan draws from the search's random source: the walk was planned again.
    assert_ne!(play.walk_seed, before, "it plans again");
}

/// Every tree and stone a mission places cuts the areal map. The scenery is made as class 10
/// with the landscape for its parent (`iron3d.dll:0x100a4334`, `0x100a43e4`), so its attach
/// reaches the areal map's slot 3 (`Terrain.dll:0x1001f178`), and slot 3's gate is the module's
/// own `GetSystemArealMap` (`ArealMap.dll:0x10014580`), which answers once the landscape is in
/// the game: it keeps out nothing of kind 10. *Measured*: 401 placed over 29 missions, every one
/// naming a `STAT` record, and the engine cuts a footprint for each.
#[test]
#[ignore = "needs the game install"]
fn every_tree_and_stone_a_mission_places_is_cut_out_of_the_areal_map() {
    use parkan_formats::mission;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let root = game.join("MISSIONS");
    let with_data = |d: &std::path::Path| d.is_dir() && d.join("data.tma").exists();
    let mut dirs: Vec<_> =
        std::fs::read_dir(&root).unwrap().map(|e| e.unwrap().path()).filter(|d| with_data(d)).collect();
    for campaign in std::fs::read_dir(root.join("CAMPAIGN")).unwrap().map(|e| e.unwrap().path()) {
        if campaign.is_dir() {
            dirs.extend(
                std::fs::read_dir(&campaign).unwrap().map(|e| e.unwrap().path()).filter(|d| with_data(d)),
            );
        }
    }
    let (mut placed, mut cut, mut missions) = (0, 0, 0);
    for dir in &dirs {
        let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), &dir.display().to_string())
            .unwrap();
        let statics = m
            .objects
            .iter()
            .filter(|o| matches!(o.kind, mission::KIND_VEGETATION | mission::KIND_ROCK))
            .count();
        missions += 1;
        placed += statics;
        // The auto-demo has no hero to play, and places no scenery.
        let Some(mut play) = parkan_world::play::Play::load(&game, &m).unwrap() else {
            assert_eq!(statics, 0, "{}", dir.display());
            continue;
        };
        // A building's ring is a hole of the map's as well, one each.
        let rings = (0..play.units.len()).filter(|&t| !play.contour(t).is_empty()).count();
        let holes = play.graph.as_ref().map_or(0, |g| g.holes().len()) - rings;
        assert_eq!(holes, statics, "{}", dir.display());
        // Each is the box's four lower corners and no more, and what lies inside is out of reach:
        // all eight wound the ring twice, which leaves the ground under the box walkable.
        let graph = play.graph.as_ref();
        for (g, hole) in graph.into_iter().flat_map(|g| g.holes()[..statics].iter().map(move |h| (g, h))) {
            let m = hole.iter().sum::<glam::Vec2>() / hole.len() as f32;
            assert_eq!(hole.len(), 4, "{}", dir.display());
            assert!(g.in_footprint(m.x, m.y) || !g.usable(m.x, m.y), "{} {m}", dir.display());
        }
        cut += holes;
    }
    assert_eq!((missions, placed, cut), (29, 401, 401));
}

/// A destroyed building's ring stays cut out of the areals, and comes back whenever they are cut
/// again (docs/24, "A building is a static too"). Its contour is its behaviour's `+0x968`
/// (`Behavior.dll:0x1000a611`), which only its constructor and its construction sphere's phases
/// write; its death leaves its shell in the game queue under its id, and the rebuild of an areal a
/// later static breaks asks each static still filed on it for its contour afresh
/// (`ArealMap.dll:0x10011994`-`0x100119ec`), so the shell gives its ring again.
#[test]
#[ignore = "needs the game install"]
fn a_destroyed_buildings_ring_stays_cut_out_of_the_areals_however_often_they_are_cut_again() {
    let (mut play, m) = mission_04_play();
    let plant = object_target(&play, &m, "lplant01.dat");
    let ring = play.contour(plant);
    assert!(!ring.is_empty(), "the Large Factory files its ring");
    let middle = ring.iter().map(|p| p.truncate()).sum::<glam::Vec2>() / ring.len() as f32;
    let cut = |play: &parkan_world::play::Play| {
        let graph = play.graph.as_ref().expect("Tut_4 has an areal map");
        (graph.in_footprint(middle.x, middle.y), graph.holes().len())
    };
    let standing = cut(&play);
    assert!(standing.0, "cut out while it stands");

    let events = play.battle.combat.ground_loss(plant, f32::MAX / 4.0);
    assert!(!events.is_empty(), "it dies");
    play.battle.combat.targets[plant].alive = false;
    play.deaths.push((plant, 0.0));
    play_for(&mut play, 1.0, |_| {});
    assert_eq!(cut(&play), standing, "destroyed");
    // Cut again from what is filed, as a later static's filing rebuilds the areals it breaks.
    play.graph = None;
    play_for(&mut play, 0.1, |_| {});
    assert_eq!(cut(&play), standing, "and cut again");
}

/// A building killed while its construction sphere runs keeps the hole the sphere's phase had
/// (docs/24, "A building is a static too"). A new building files none for its first 30 s, then an
/// octagon round its sphere to the end, 41 s in (`Behavior.dll:0x10031375`, `0x10031744`). Its
/// death destroys no task of its own (`0x10004d76`-`0x10004d83`), so nothing writes the contour's
/// word again and nothing files it, and the hole is what it was.
#[test]
#[ignore = "needs the game install"]
fn a_building_killed_under_its_construction_sphere_leaves_the_hole_its_phase_had() {
    let (mut play, _) = mission_03_play();
    let run = |play: &mut parkan_world::play::Play, seconds: usize| {
        for _ in 0..(30 * seconds) {
            play.tick(1000.0 / 30.0, [0.0; 2]);
        }
    };
    let holes = |play: &parkan_world::play::Play| play.graph.as_ref().unwrap().holes().to_vec();
    let before = holes(&play).len();
    let (clan, now) = (play.player_clan, play.hero.time_ms);
    // Two towers begun at once, clear of each other.
    let mut towers = Vec::new();
    for k in 0..12 {
        let spot = glam::Vec3::new(1026.1 + 40.0 * k as f32, 942.7, 0.0);
        let at = spot.with_z(play.ground.below(spot.x, spot.y, 1.0e5).unwrap().point.z);
        towers.extend(play.create_building(clan, 0x8010_0000, at, 0.5, now).map(|t| (t, at)));
    }
    let [(early, there), (late, here), ..] = towers[..] else { panic!("two sites: {towers:?}") };
    let kill = |play: &mut parkan_world::play::Play, t: usize| {
        assert!(!play.battle.combat.ground_loss(t, f32::MAX / 4.0).is_empty(), "it dies");
        play.battle.combat.targets[t].alive = false;
    };
    run(&mut play, 10);
    kill(&mut play, early);
    run(&mut play, 22);
    let octagon = play.statics.contour(late).to_vec();
    assert_eq!(octagon.len(), 8, "its sphere is up");
    kill(&mut play, late);
    // Past the end of the sphere, and cut again as a later static's filing cuts them.
    run(&mut play, 11);
    for again in [false, true] {
        if again {
            play.graph = None;
            run(&mut play, 1);
        }
        let graph = play.graph.as_ref().unwrap();
        assert!(play.statics.contour(early).is_empty() && !graph.in_footprint(there.x, there.y));
        assert!(holes(&play).contains(&octagon) && graph.in_footprint(here.x, here.y));
        assert_eq!(holes(&play).len(), before + towers.len() - 1, "all but the first cut out");
    }
}

/// A felled tree's hole goes as the tree does: it lies the 5 s its controller gives it, and then
/// `DeleteGameObject` detaches it from the landscape (`World3D.dll:0x1000886c`), whose child handler
/// sends a tree or a stone to the areal map's `OnRemoveStatic` (`ArealMap.dll:0x1001f7b0`).
#[test]
#[ignore = "needs the game install"]
fn a_felled_trees_hole_is_taken_off_the_areals_as_it_leaves_the_world() {
    use parkan_formats::mission;

    let mut play = campaign_play(gamedir::C02_MISSION_02);
    let holes = |play: &parkan_world::play::Play| play.graph.as_ref().unwrap().holes().len();
    let before = holes(&play);
    // The hole of the first tree is the first of them, the trees and stones standing in the
    // targets' order.
    let tree = (0..play.units.len())
        .find(|&t| matches!(play.units[t].kind, mission::KIND_VEGETATION | mission::KIND_ROCK))
        .expect("a tree or a stone");
    let hole = play.graph.as_ref().unwrap().holes()[0].clone();
    assert!(!play.battle.combat.life_kill(tree).is_empty(), "it falls");
    let lies = play.battle.placed[tree].death_ms;
    assert_eq!(lies, 5000.0, "its controller's death time");
    play.deaths.push((tree, play.hero.time_ms + lies));
    play_for(&mut play, 4.0, |_| {});
    assert_eq!(holes(&play), before, "cut out while it lies");
    play_for(&mut play, 2.0, |_| {});
    assert!(play.units[tree].deleted, "gone");
    assert_eq!(holes(&play), before - 1, "and its hole with it");
    assert!(!play.graph.as_ref().unwrap().holes().contains(&hole));
}

/// Mission.02's laser walker, `mwlk1e`, logical id 10, patrols past `s_stone_07` in the middle of
/// the map, a stone whose box is some 69 by 56 m across on ground the areal map leaves walkable. The areal map
/// cuts each tree's and stone's footprint, its mesh's box's lower corners, out of the walkable
/// areals (`ArealMap.dll:0x10022580`), and the walker's path goes round it; on the areal map alone
/// its path crossed the stone, and the walker climbed at it and slid back for most of a minute.
#[test]
#[ignore = "needs the game install"]
fn c02_m02s_laser_walker_walks_round_the_central_stone_and_never_climbs_it() {
    use glam::{Vec2, Vec3};
    use parkan_formats::{arealmap, mission};

    let mut play = campaign_play(gamedir::C02_MISSION_02);
    let graph = play.graph.clone().expect("Mission.02 has an areal map");
    let stone = (0..play.units.len())
        .filter(|&t| play.units[t].kind == mission::KIND_ROCK)
        .any(|t| play.battle.combat.targets[t].position.truncate().distance(Vec2::new(1026.4, 1031.1)) < 1.0);
    assert!(stone, "the central stone");
    // Its mesh's box stands off its placement, to the south-west.
    let middle = Vec2::new(997.0, 1010.0);
    assert!(graph.usable(middle.x, middle.y), "on walkable ground");
    assert!(graph.in_footprint(middle.x, middle.y), "cut out of it");
    // How far inside a footprint `p` stands: the nearest ring about it with a point outside.
    let depth = |p: Vec3| {
        [0.0f32, 0.5, 1.0, 1.5, 2.0, 4.0, 8.0, 16.0, 32.0].into_iter().find(|&r| {
            (0..32).any(|k| {
                let a = k as f32 / 32.0 * std::f32::consts::TAU;
                !graph.in_footprint(p.x + r * a.cos(), p.y + r * a.sin())
            })
        })
    };
    let crosses = |from: Vec3, legs: &[Vec3]| {
        let mut start = from;
        legs.iter().any(|&end| {
            let inside = (0..=100).any(|s| {
                let p = start.lerp(end, s as f32 / 100.0);
                p.truncate().distance(middle) < 60.0 && depth(p) != Some(0.0)
            });
            start = end;
            inside
        })
    };

    let t = play.units.iter().position(|u| u.logical_id == 10).expect("unit 10");
    let at = |play: &parkan_world::play::Play| {
        play.robots.iter().find(|(rt, _)| *rt == t).expect("a robot").1.walker.body.position
    };
    let from = at(&play);
    let goal = Vec3::new(1048.0, 526.0, 0.0);
    let seed = play.walk_seed;
    let legs = route(&mut play, t, from, goal);
    assert!(!legs.is_empty() && !crosses(from, &legs), "round the stone: {legs:?}");
    let carved = play.graph.take();
    let game = gamedir::find(None).unwrap();
    let data = gamedir::resolve(&game, gamedir::C02_MISSION_02).unwrap().join("data.tma");
    let map_path = mission::parse(&std::fs::read(data).unwrap(), "Mission.02").unwrap().map_path;
    let dir = parkan_world::terrain::map_dir(&game, &map_path).unwrap();
    let land = arealmap::load(&gamedir::resolve(&dir, "Land.map").unwrap()).unwrap();
    play.graph = Some(parkan_sim::path::Graph::new(land));
    // The same draws as the search above, whatever it took of them: with them, and with seven
    // other seeds tried, the way on the uncut map runs over the stone.
    let after = std::mem::replace(&mut play.walk_seed, seed);
    let uncut = route(&mut play, t, from, goal);
    assert!(crosses(from, &uncut), "on the areal map alone, over it: {uncut:?}");
    play.graph = carved;
    play.walk_seed = after;

    // On its patrol it passes the stone within 25 s, never more than a stride's curve inside a
    // footprint.
    let tick = 1000.0 / 60.0;
    let mut deepest = 0.0f32;
    for _ in 0..25 {
        for _ in 0..60 {
            play.tick(tick, [0.0; 2]);
        }
        let p = at(&play);
        deepest = deepest.max(depth(p).unwrap_or(f32::MAX));
    }
    let end = at(&play);
    assert!(end.y < 950.0, "past the stone: {end}");
    assert!(deepest <= 1.5, "{deepest} m inside a footprint");
}

/// A piece of an areal a tree, a stone or a building broke is the game's sub-areal, and the search
/// measures it from the mean of the corners `GenerateSubAreal()` traces it by
/// (`ArealMap.dll:0x1000fe00`), or, where that mean lies outside it, from the first point drawn
/// about it that lies inside (`0x100134d0`, and every link pass, `0x10023eaf`-`0x100240f9`). Over
/// the 28 missions with a hero, 1589 sub-areals, 1041 of them an areal still in one piece; the
/// mean of 228 lies outside the piece, and each of those finds a point inside among the draws that
/// follow the map load's own (a sliver of 74 m² took none of the 300 when the draws began at 1 at
/// each cutting).
#[test]
#[ignore = "needs the game install"]
fn a_broken_areals_pieces_are_measured_from_the_corners_the_game_traces_them_by() {
    use parkan_formats::mission;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let root = game.join("MISSIONS");
    let with_data = |d: &std::path::Path| d.is_dir() && d.join("data.tma").exists();
    let mut dirs: Vec<_> =
        std::fs::read_dir(&root).unwrap().map(|e| e.unwrap().path()).filter(|d| with_data(d)).collect();
    for campaign in std::fs::read_dir(root.join("CAMPAIGN")).unwrap().map(|e| e.unwrap().path()) {
        if campaign.is_dir() {
            dirs.extend(
                std::fs::read_dir(&campaign).unwrap().map(|e| e.unwrap().path()).filter(|d| with_data(d)),
            );
        }
    }
    let inside = |outline: &[glam::Vec2], p: glam::Vec2| {
        let n = outline.len();
        (0..n).fold(false, |within, k| {
            let (a, b) = (outline[k], outline[(k + 1) % n]);
            within != ((a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y))
        })
    };
    let (mut missions, mut total, mut whole, mut drawn, mut missed) = (0, 0, 0, 0, 0);
    for dir in &dirs {
        let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), &dir.display().to_string())
            .unwrap();
        let Some(play) = parkan_world::play::Play::load(&game, &m).unwrap() else { continue };
        let graph = play.graph.as_ref().expect("a map");
        missions += 1;
        let subs = graph.sub_areals();
        for (a, outline, centre) in &subs {
            assert!(outline.len() >= 3, "{} areal {a}", dir.display());
            total += 1;
            whole += usize::from(subs.iter().filter(|s| s.0 == *a).count() == 1);
            let flat: Vec<glam::Vec2> = outline.iter().map(|p| p.truncate()).collect();
            let mean = outline.iter().copied().sum::<glam::Vec3>() / outline.len() as f32;
            if inside(&flat, mean.truncate()) {
                assert!(centre.distance(mean) < 1e-3, "{} areal {a}: {centre} against {mean}", dir.display());
            } else {
                drawn += 1;
                // A sliver no draw lands in keeps the mean.
                let kept = centre.distance(mean) < 1e-3;
                missed += usize::from(kept);
                assert!(kept || inside(&flat, centre.truncate()), "{} areal {a}: {centre}", dir.display());
                assert!((centre.truncate() - mean.truncate()).abs().max_element() <= 100.0);
                assert_eq!(centre.z, mean.z);
            }
        }
    }
    eprintln!("{missions} missions, {total} sub-areals, {whole} whole, {drawn} drawn, {missed} missed");
    assert_eq!((missions, total, whole, drawn, missed), (28, 1589, 1041, 228, 0));
}

/// No unit the AI may send to take a building is too tall for a control pod's canopy. The capture
/// order is refused above size class 2 (`Behavior.dll:0x100301a9`, docs/27, "Capture"), and every
/// tiny and small robot the missions place on the ground, standing level, has the sphere the
/// collision pair pushes out top out 2.56 to 4.07 m over the ground: under the lowest edge a
/// waiting canopy hangs at, 5.48 m over its pad (docs/24, "A pod's canopy and a mover too tall
/// for it"). So whether the canopy keeps a unit out turns on the player driving a medium or large
/// one in, or on a way in that passes beside the hanging canopy, not on the AI's capturers.
#[test]
#[ignore = "needs the game install"]
fn every_tiny_and_small_robot_on_the_ground_passes_under_a_waiting_canopy() {
    use parkan_formats::mission;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let root = game.join("MISSIONS");
    let with_data = |d: &std::path::Path| d.is_dir() && d.join("data.tma").exists();
    let mut dirs: Vec<_> =
        std::fs::read_dir(&root).unwrap().map(|e| e.unwrap().path()).filter(|d| with_data(d)).collect();
    for campaign in std::fs::read_dir(root.join("CAMPAIGN")).unwrap().map(|e| e.unwrap().path()) {
        if campaign.is_dir() {
            dirs.extend(
                std::fs::read_dir(&campaign).unwrap().map(|e| e.unwrap().path()).filter(|d| with_data(d)),
            );
        }
    }
    // Each model's tops, lowest and highest over its placements, a second into the mission.
    let mut tops: std::collections::BTreeMap<String, (f32, f32)> = Default::default();
    for dir in &dirs {
        let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), &dir.display().to_string())
            .unwrap();
        let Some(mut play) = parkan_world::play::Play::load(&game, &m).unwrap() else { continue };
        play_for(&mut play, 1.0, |_| {});
        for (t, r) in &play.robots {
            let path = m.objects[play.battle.placed[*t].object].path.to_ascii_lowercase();
            let ground_robot = !r.flyer && !path.contains("\\animal\\") && !path.contains("\\hero\\");
            if r.size_class > 2 || !ground_robot {
                continue;
            }
            let c = r.pair_centre();
            let ground = play.ground.below(c.x, c.y, c.z + 50.0).expect("ground under it").point.z;
            let top = c.z - ground + r.pair.1;
            let e = tops.entry(path).or_insert((top, top));
            (e.0, e.1) = (e.0.min(top), e.1.max(top));
        }
    }
    let lowest = tops.values().map(|t| t.0).fold(f32::MAX, f32::min);
    let highest = tops.values().map(|t| t.1).fold(f32::MIN, f32::max);
    eprintln!("{} models, tops {lowest:.2} to {highest:.2} m", tops.len());
    assert_eq!(tops.len(), 27);
    assert!(highest < 4.2 && lowest > 2.5, "{tops:?}");
    assert!(highest < 5.48, "under every waiting canopy");
}

/// A big flyer may set off at a creep. The slow anchors of `42_mons`'s chassis hold it to 4 and
/// 5 m/s forward, and it leaves them only at a step whose written velocity is inside the fast one's
/// box, 5 to 30 forward and 15 either way up, as the Wizard writes it and before the live top speed
/// holds it (`Control.dll:0x1000c2d5`, `0x1000c2f6`). Riding 30 m over the ground its points stand
/// 15 over, it is soon asked for more than either, and it is a matter of where the steps fall
/// whether it is let go first (docs/24, "A driven machine's step").
///
/// The Dead City's monster (Part 9 of the let's play, jCwaTHDE8RM, its red cross on the satellite
/// map, a pixel of which is 6.6 m) takes 4.0 s over the first 20 m of its leg from (248, 1120)
/// toward (300, 325), and as long over those of the leg before it, from (599, 1449): 5 m/s, and
/// then 28.
#[test]
#[ignore = "needs the game install"]
fn c04_m02s_monster_may_creep_over_the_first_twenty_metres_of_a_leg_as_the_recordings_does() {
    use glam::{Vec2, Vec3};
    use parkan_sim::orders::{self, Order, Target};

    // The leg, and the yaw the last one leaves the hull at.
    let legs = [([248.0, 1120.0], [300.0, 325.0], 2.32), ([599.0, 1449.0], [250.0, 1119.0], 1.43)];
    for (from, to, yaw) in legs {
        let (from, to) = (Vec2::from_array(from), Vec2::from_array(to));
        let mut creeps = Vec::new();
        // Ten instants to be given the order at, a tenth of a second apart, against its 250 ms step.
        for k in 0..10 {
            let mut play = campaign_play_at(gamedir::C04_MISSION_02, Some(0));
            play.progression = None;
            let t = play.units.iter().position(|u| u.logical_id == 15).expect("42_mons");
            play.robots.retain(|(r, _)| *r == t);
            play.emplacements.clear();
            // It is placed 29.7 m over its ground, as its body sphere rests.
            let ground = play.ground.below(from.x, from.y, 1.0e4).expect("ground").point.z;
            let walker = &mut play.robots[0].1.walker;
            walker.put(from.extend(ground + 29.7));
            walker.body.yaw = yaw;
            walker.from = (walker.body.position, yaw);
            play_for(&mut play, 0.5 + 0.1 * k as f32, |_| {});
            let place = Target::Place(Vec3::new(to.x, to.y, 0.0).to_array());
            let order = Order { code: orders::GO, parameter: 0, target: place };
            let robot = &mut play.robots[0].1;
            assert!(robot.behaviour.insert_order(&order, orders::INSERT_REPLACE));
            robot.order = Some(order);
            let start = robot.walker.body.position.truncate();
            let way = (to - start).normalize();
            let (mut two, mut twenty_two, mut now) = (None, None, 0.0);
            while twenty_two.is_none() && now < 30.0 {
                play.tick(1000.0 / 60.0, [0.0; 2]);
                now += 1.0 / 60.0;
                let along = (play.robots[0].1.walker.body.position.truncate() - start).dot(way);
                two = two.or((along >= 2.0).then_some(now));
                twenty_two = twenty_two.or((along >= 22.0).then_some(now));
            }
            creeps.push(twenty_two.expect("20 m along") - two.unwrap());
        }
        eprintln!("from {from}: the first 20 m in {creeps:.2?} s");
        let held = creeps.iter().filter(|s| (3.7..4.3).contains(*s)).count();
        assert!(held >= 1, "none holds at 5 m/s all the way, 4.0 s: {creeps:.2?}");
        assert!(creeps.iter().any(|&s| s < 2.0), "and some are let go at once: {creeps:.2?}");
    }
}

/// The second raid of The Dead City's monster loses no time past the stones on its first leg. A
/// flyer's points stand over a placed stone at its model's own size, whatever it is placed at
/// (docs/24, "Finding the ground"): `s_stone_12`, at 0.7, holds them up some 50 m past the edge one
/// sees, and the monster is over the hillside beyond by then and dives for no hole. And its lean
/// turns the climb asked of it into speed ahead (docs/24, "The hull leans and rights itself").
///
/// The recording (Part 9 of the let's play, jCwaTHDE8RM, the red cross on the satellite map, a
/// pixel of which is 7 m) takes 1.8 s from 262 to 302 m along and 24.0 from 60 to 440. The
/// engine took 3.6 to 6.8 and 29.8 at the median of 200 draws with neither.
#[test]
#[ignore = "needs the game install"]
fn c04_m02s_monster_passes_the_second_stones_far_edge_in_the_recordings_time() {
    use glam::{Vec2, Vec3};
    use parkan_sim::orders::{self, Order, Target};

    let (from, to) = (Vec2::new(599.0, 1449.0), Vec2::new(250.0, 1119.0));
    let way = (to - from).normalize();
    let (mut edge, mut leg) = (Vec::new(), Vec::new());
    for draw in 0..15 {
        let mut play = campaign_play_at(gamedir::C04_MISSION_02, Some(0));
        play.progression = None;
        let t = play.units.iter().position(|u| u.logical_id == 15).expect("42_mons");
        play.robots.retain(|(r, _)| *r == t);
        play.emplacements.clear();
        play.walk_seed = (draw + 1) * 7919;
        if draw == 0 {
            // `s_stone_12`'s top is 100 m under a point 290 m along, where nothing of it is drawn.
            let at = from + way * 290.0;
            let hill = play.ground.landscape_top(at.x, at.y).expect("a hillside");
            let over = play.flight_ground(at.x, at.y) - hill;
            assert!((100.0..120.0).contains(&over), "{over} over the hillside");
        }
        let ground = play.ground.below(from.x, from.y, 1.0e4).expect("ground").point.z;
        let walker = &mut play.robots[0].1.walker;
        walker.put(from.extend(ground + 29.7));
        walker.body.yaw = 1.43;
        walker.from = (walker.body.position, 1.43);
        play_for(&mut play, 0.5 + 0.07 * draw as f32, |_| {});
        let place = Target::Place(Vec3::new(to.x, to.y, 0.0).to_array());
        let order = Order { code: orders::GO, parameter: 0, target: place };
        let robot = &mut play.robots[0].1;
        assert!(robot.behaviour.insert_order(&order, orders::INSERT_REPLACE));
        robot.order = Some(order);
        let (mut marks, mut now) = (Vec::new(), 0.0);
        for mark in [60.0, 262.0, 302.0, 440.0] {
            while (play.robots[0].1.walker.body.position.truncate() - from).dot(way) < mark {
                assert!(now < 70.0, "draw {draw} is not {mark} m along in 70 s");
                play.tick(1000.0 / 60.0, [0.0; 2]);
                now += 1.0 / 60.0;
            }
            marks.push(now);
        }
        edge.push(marks[2] - marks[1]);
        leg.push(marks[3] - marks[0]);
    }
    edge.sort_by(f32::total_cmp);
    leg.sort_by(f32::total_cmp);
    eprintln!("262 to 302 m in {edge:.1?} s, 60 to 440 in {leg:.1?}");
    assert!((edge[7] - 1.8).abs() < 0.5, "the recording's 1.8 s: {edge:.1?}");
    assert!((leg[7] - 24.0).abs() < 3.0 && leg[0] < 25.0, "the recording's 24.0 s: {leg:.1?}");
}

/// *Ballen's Crossing*'s L-2f banks into a turn as the let's play's does (Part 3, `UfyUzq8k2kY`,
/// 17:34.35 to 17:35.6). The panel's picture of the machine there rolls top to the left as the
/// player turns it left, from level to 22 degrees in half a second and 23 at the most, and comes
/// back at 45 a second: its chassis's share of triple 6 for the turn, taken up at the live turn rate
/// (docs/24, "The hull leans and rights itself").
#[test]
#[ignore = "needs the game install"]
fn ballens_crossings_l_2f_banks_into_a_turn_as_the_recordings_does() {
    use glam::Vec3;
    use parkan_formats::mission::KIND_UNIT;

    let mut play = campaign_play(gamedir::C02_MISSION_02);
    let t = play.units.iter().position(|u| u.logical_id == 2 && u.kind == KIND_UNIT).expect("the L-2f");
    let at = play.battle.combat.targets[t].position;
    assert!(play.stand_at(at.x + 8.0, at.y, 0.0));
    play_for(&mut play, 0.5, |_| {});
    assert!(play.board(t), "boarded");
    play.key("SCAN_R", true);
    play_for(&mut play, 3.0, |_| {});
    play.key("SCAN_R", false);
    play.key("SCAN_W", true);
    play_for(&mut play, 2.0, |_| {});
    // The roll of the machine as it is posed: its own x above the level, top to the left.
    let roll = |play: &parkan_world::play::Play| {
        let r = play.driven();
        (r.walker.drawn_turn(r.time_ms) * Vec3::X).z.asin().to_degrees()
    };
    assert!(roll(&play).abs() < 0.1, "level as it flies straight");
    let yaw = play.driven().walker.body.yaw;
    let mut rolls = Vec::new();
    for tick in 0..120 {
        play.update_input();
        play.tick(1000.0 / 60.0, [if tick < 9 { -34.0 } else { 0.0 }, 0.0]);
        rolls.push(roll(&play));
    }
    let turned = (play.driven().walker.body.yaw - yaw).rem_euclid(std::f32::consts::TAU).to_degrees();
    let most = rolls.iter().copied().fold(f32::MIN, f32::max);
    let top = rolls.iter().position(|&r| r == most).unwrap();
    // From 18 degrees back to 5.
    let past = |r: f32| top + rolls[top..].iter().position(|&x| x < r).expect("it levels again");
    let rate = (rolls[past(18.0)] - rolls[past(5.0)]) / ((past(5.0) - past(18.0)) as f32 / 60.0);
    eprintln!("turned {turned:.0} left, rolled {most:.1} at {top} ticks, back at {rate:.1} a second");
    assert!((60.0..180.0).contains(&turned), "a left turn: {turned}");
    assert!((most - 23.0).abs() < 3.0, "the recording's 23 degrees: {most}");
    assert!((rate - 45.0).abs() < 4.0, "the recording's 45 a second: {rate}");
    assert!(rolls.iter().all(|&r| r > -1.0), "never out of the turn: {rolls:.0?}");
}

/// Every machine, every gun and the battle go by the computer's uptime through the play, and on one
/// just switched on, the default, by none: the hero with W held covers 5.6% more ground in the same
/// two seconds on a computer on for a day, whose state clock takes his twelve steps of 32.8 to
/// 34.8 ms for 32 each (docs/24, "The state clock is a single").
#[test]
#[ignore = "needs the game install"]
fn the_hero_runs_faster_on_a_computer_on_for_a_day() {
    let run = |hours: f64| {
        let (mut play, _) = mission_01_play();
        assert_eq!(play.fx.uptime_ms, 0.0, "the default is a computer just switched on");
        play.fx.uptime_ms = hours * 3_600_000.0;
        play.hero.key("SCAN_W", true);
        play_for(&mut play, 1.0, |_| {});
        let fresh = play.hero.walker.uptime.is_fresh()
            && play.battle.combat.uptime.is_fresh()
            && (play.robots.iter().chain(&play.emplacements))
                .all(|(_, r)| r.walker.uptime.is_fresh() && r.guns.iter().all(|g| g.uptime.is_fresh()));
        let coarse = !play.battle.combat.uptime.is_fresh()
            && (play.robots.iter().chain(&play.emplacements))
                .all(|(_, r)| !r.walker.uptime.is_fresh() && r.guns.iter().all(|g| !g.uptime.is_fresh()));
        assert_eq!((fresh, coarse), (hours == 0.0, hours != 0.0));
        let mut far = 0.0;
        let mut at = play.hero.walker.body.position.truncate();
        play_for(&mut play, 2.0, |play| {
            let now = play.hero.walker.body.position.truncate();
            far += now.distance(at);
            at = now;
        });
        far
    };
    let (fresh, day) = (run(0.0), run(24.0));
    let ratio = day / fresh;
    assert!((fresh - 28.0).abs() < 0.6, "14 m/s: {fresh} m in two seconds");
    assert!((1.04..1.07).contains(&ratio), "{day} m against {fresh}");
}
