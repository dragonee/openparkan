//! The AI's two aims, set against the recordings (docs/29, "The two aims, set against the
//! recordings"): a unit attacking in the open holds a gun whose score is short of its bar, an
//! animal spits only as its body faces its man, and then as fast as its gun lets it.

use super::common::*;
use super::towers::{hero_alone_against, tick_held, unit};
use glam::Vec3;
use parkan_formats::gamedir;
use parkan_sim::behaviour::Task;
use parkan_world::play::Play;

/// The hero's eyes over the ground at (x, y).
fn on_the_ground(play: &Play, x: f32, y: f32) -> Vec3 {
    Vec3::new(x, y, play.ground.below(x, y, 1.0e4).expect("ground").point.z + 1.7)
}

/// C04 M01's monster, `41_mons`, a flyer its script sends to attack the hero, comes in on him over
/// open ground with two launchers of 40 m/s, whose score passes a flyer's bar of 0.45 within 54 m,
/// and two plasma rifles, whose score is 1 at any range. In the recording ("Let's Play - Parkan:
/// Iron Strategy, Part 8", 3:32 to 3:37.4 and 4:22 to 4:28.6) it comes from 205 m to 54 firing its
/// plasma alone, twice, and its rockets are seen at 36 and 40 m. An attack that fired freely in
/// the open sent the first rocket from 150 to 207 m.
#[test]
#[ignore = "needs the game install"]
fn c04_m01s_monster_attacks_with_its_plasma_and_keeps_its_rockets_for_54_m() {
    // The monster's rounds on a hero who, once it is woken, stands where `stand` says given its
    // place and his: each by its member and how far off it was sent. And the ticks it attacks in.
    let fight = |seconds: usize, stand: &dyn Fn(&Play, Vec3, Vec3) -> Vec3| {
        let mut play = campaign_play_at("MISSIONS/CAMPAIGN/CAMPAIGN.04/Mission.01", Some(0));
        play.god_mode();
        let monster = unit(&play, 7);
        hero_alone_against(&mut play, &[monster]);
        // Where its script wakes it and sends it at him, for a second and a half.
        let mut at = on_the_ground(&play, 600.0, 700.0);
        let mut seen = std::collections::HashSet::new();
        let (mut sent, mut attacking) = (Vec::new(), 0);
        for n in 0..90 + seconds * 60 {
            if n >= 90 {
                at = stand(&play, play.battle.combat.targets[monster].position, at);
            }
            let had: std::collections::HashSet<u64> =
                play.battle.combat.rounds.iter().map(|r| r.id).collect();
            tick_held(&mut play, at, &mut seen);
            let off = play.battle.combat.targets[monster].position.distance(at);
            for r in play.battle.combat.rounds.iter().filter(|r| !had.contains(&r.id)) {
                if r.owner == Some(monster) {
                    sent.push((play.battle.combat.kinds[r.kind].name.clone(), off));
                }
            }
            let robot = &play.robots.iter().find(|r| r.0 == monster).unwrap().1;
            attacking += usize::from(matches!(robot.behaviour.task(), Task::Attack { .. }));
        }
        eprintln!("{attacking} ticks of attack, sent {sent:.0?}");
        (sent, attacking)
    };
    let (far, attacking) = fight(25, &|play, _, _| on_the_ground(play, 572.0, 630.0));
    assert!(attacking > 8 * 60, "it attacks him for {attacking} ticks");
    let of = |sent: &[(String, f32)], name: &str| -> Vec<f32> {
        sent.iter().filter(|s| s.0 == name).map(|s| s.1).collect()
    };
    let plasma = of(&far, "bp_b_01");
    assert!(plasma.len() > 4 && plasma[0] > 140.0, "its plasma goes from {plasma:?}");
    let rockets = of(&far, "br_b_02");
    assert!(rockets.is_empty(), "with a target, a line and no score for them: {rockets:?}");
    // The same launchers with him under it, where he stands until it is off.
    let (near, _) = fight(10, &|play, from, at| {
        if from.distance(at) > 45.0 { on_the_ground(play, from.x + 20.0, from.y) } else { at }
    });
    let rockets = of(&near, "br_b_02");
    assert!(!rockets.is_empty() && rockets.iter().all(|&d| d < 55.0), "{rockets:?}");
}

/// C03 M02's small spider spits only with its body toward its man: in the recording ("Part 6",
/// 2:20 to 3:16) nine times in 56 s, none with its body more than about 50° off him, through turns
/// that hold it away from him for 13 s. Its round's seeker looks 45.8° either side, so an order
/// given as it faced him is held by the gun's gate while it turns away. A fight module that finds
/// no target for a pass leaves the guns their target (`Behavior.dll:0x100249fe`); one that took it
/// from them let the held order go, and the spit left with the body as much as 180° off.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_spider_spits_only_as_its_body_comes_round_to_its_man() {
    let mut play = campaign_play(gamedir::C03_MISSION_02);
    play.god_mode();
    let spider = unit(&play, 11);
    hero_alone_against(&mut play, &[spider]);
    let at = on_the_ground(&play, 277.0, 788.0);
    let mut seen = std::collections::HashSet::new();
    let (mut spits, mut away, mut held_away) = (Vec::new(), 0, 0);
    for n in 0..90 * 60 {
        let spat = tick_held(&mut play, at, &mut seen).contains(&spider);
        let robot = &play.robots.iter().find(|r| r.0 == spider).unwrap().1;
        let to = (play.hero.walker.body.position - robot.walker.body.position).truncate();
        // It walks through him now and then, and has no side to him there.
        if to.length() < 5.0 {
            continue;
        }
        let facing = robot.walker.body.forward().truncate().normalize_or_zero().dot(to.normalize());
        let off = facing.clamp(-1.0, 1.0).acos().to_degrees();
        if spat {
            spits.push((n as f32 / 60.0, off));
        }
        away += usize::from(off > 60.0);
        held_away += usize::from(off > 60.0 && robot.guns[0].state == parkan_sim::guns::SINGLE_FIGHT);
    }
    eprintln!("{spits:.1?}\naway for {away} ticks, an order held in {held_away}");
    assert!(spits.len() > 10, "{} spits", spits.len());
    assert!(away > 600 && held_away > 120, "it turns away from him, {away} ticks, {held_away} on an order");
    // The gate's 45.8°, and what the body turns in the half stroke before the round leaves.
    assert!(spits.iter().all(|s| s.1 < 70.0), "{spits:?}");
}

/// A medusa hit from 235 m spits as fast as its gun lets it, 0.83 s apart: its magazine is unlimited,
/// and the fight module reads that −1 as an unsigned number, so 30 ÷ it is no wait
/// (`Behavior.dll:0x1001b561`). And it spits from there though its round, and so its gun's range
/// gate, reaches 200 m: no follower of its controller's takes the gun, so it is not on the turret's
/// list, the one a relink goes through (`Control.dll:0x100272a6`, `0x10028130`), and it never has a
/// target to measure to, its first or any other. In the recording of Training Mission 2
/// (VUOXXTEuxeQ, 3:21.45 to 3:30.6) one spits 12 times in 9.1 s, from about 285 m to 200. In the 8 s
/// here it spits 7 times from 2.4 s on, as its fire control picks him; with a gate none.
#[test]
#[ignore = "needs the game install"]
fn c01_m03s_medusa_spits_as_fast_as_its_gun_lets_it_and_past_its_rounds_range() {
    let mut play = campaign_play_at(gamedir::C01_MISSION_03, Some(0));
    play.god_mode();
    let medusa = unit(&play, 4);
    hero_alone_against(&mut play, &[medusa]);
    let from = play.battle.combat.targets[medusa].position;
    let at = on_the_ground(&play, from.x - 235.0, from.y);
    let mut seen = std::collections::HashSet::new();
    for _ in 0..40 {
        tick_held(&mut play, at, &mut seen);
    }
    let kinds = &play.battle.combat.kinds;
    let mut laser = play.hero.rounds.iter().flatten().copied();
    let laser = laser.find(|&k| kinds[k].name.starts_with("bl_")).expect("the hero's laser");
    let eye = play.hero.collision_centre() + Vec3::Z * 2.0;
    let line = play.battle.combat.targets[medusa].centre - eye;
    play.battle.combat.fire(laser, None, eye, line, Vec3::ZERO, 1.0, None);
    let mut spits = Vec::new();
    for n in 0..8 * 60 {
        if tick_held(&mut play, at, &mut seen).contains(&medusa) {
            let off = play.battle.combat.targets[medusa].position.distance(at);
            spits.push((n as f32 / 60.0, off));
        }
    }
    eprintln!("{spits:.2?}");
    // Its fire control picks him as its own timer runs out, up to 2.94 s after the hit.
    assert!(spits[0].0 < 3.4, "{spits:?}");
    assert!(spits.len() >= 6 && spits.iter().all(|s| s.1 > 205.0), "from past its gate: {spits:?}");
    let gaps: Vec<f32> = spits.windows(2).map(|w| w[1].0 - w[0].0).collect();
    assert!(gaps.iter().all(|g| (0.80..0.95).contains(g)), "its stroke and its interval: {gaps:?}");
    // Its gun has no target to measure to, and no hand-over gives it one.
    let robot = &mut play.robots.iter_mut().find(|r| r.0 == medusa).unwrap().1;
    assert!(robot.rig.tracing && robot.fire_target.is_some() && robot.guns[0].target.is_none());
    robot.relink_for_fight(robot.fire_target);
    assert!(robot.guns[0].target.is_none(), "a gun off its turret's list is given no target");
}

/// How far off `to` robot `r`'s turret looks, across the ground, in degrees.
fn off_the_point(play: &Play, t: usize, to: Vec3) -> f32 {
    let robot = &play.robots.iter().find(|r| r.0 == t).expect("a robot").1;
    let (origin, look) = robot.sight().expect("a turret");
    look.truncate().angle_to((to - origin).truncate()).to_degrees().abs()
}

/// A turret holds its target by its number and asks the object where it is at every takt
/// (`Control.dll:0x10028640`), so once its unit has lost him it goes on following the man himself and
/// not the place he was last in reach; no clan is asked, and no distance. It looks ahead again when the
/// trace has no point: the part it holds destroyed (`0x1002871e`), its target dead (`0x100286c4`), though
/// it keeps the pair, or gone from the world, when it lets that go too (`0x10028684`). In an emulator the
/// same code keeps the point within a millimetre of the target's led place for 400 takts after the last
/// hand-over, up to 371 m from where it was handed over last.
#[test]
#[ignore = "needs the game install"]
fn a_gun_towers_turret_follows_the_target_itself_out_of_its_reach_and_looks_ahead_once_it_is_dead() {
    let mut play = campaign_play_at(gamedir::C01_MISSION_03, Some(0));
    play.god_mode();
    let tower = unit(&play, 23);
    hero_alone_against(&mut play, &[tower]);
    let from = play.battle.combat.targets[tower].position;
    let hero = play.battle.combat.hero_index();
    let mut seen = std::collections::HashSet::new();
    let man = |play: &Play| play.hero.walker.body.position;
    let of = |play: &Play| play.robots.iter().position(|r| r.0 == tower).unwrap();
    let r = of(&play);
    let near = on_the_ground(&play, from.x - 150.0, from.y);
    for _ in 0..6 * 60 {
        tick_held(&mut play, near, &mut seen);
    }
    let him = man(&play);
    assert_eq!(play.robots[r].1.fire_target, Some(hero));
    assert!(off_the_point(&play, tower, him) < 2.0, "in reach it looks at him");
    let ahead = {
        let mut still = play.robots[r].1.rig.clone();
        still.rest();
        still.aim
    };
    // Out of its reach on two sides of it, one after the other: it has him on no list and follows.
    for (x, y) in [(-300.0, 650.0), (150.0, 750.0)] {
        let far = on_the_ground(&play, from.x + x, from.y + y);
        for _ in 0..12 * 60 {
            tick_held(&mut play, far, &mut seen);
        }
        let him = man(&play);
        assert_eq!(play.robots[r].1.fire_target, Some(hero), "it holds him");
        assert!(off_the_point(&play, tower, near) > 40.0, "not where it lost him");
        assert!(off_the_point(&play, tower, him) < 2.0, "{:?}", off_the_point(&play, tower, him));
    }

    // Another object, a unit of no clan that no radar of the tower's lists.
    let other = play.robots.iter().map(|r| r.0).find(|&t| {
        t != tower && play.units[t].clan.is_none() && play.battle.combat.targets[t].aim_part().is_some()
    });
    let other = other.expect("another unit");
    let part = play.battle.combat.targets[other].aim_part().unwrap();
    let far = man(&play);
    let robot = &mut play.robots[r].1;
    (robot.fire_target, robot.fire_part) = (Some(other), Some(part));
    robot.relink_for_fight(Some(other));
    let settle = |play: &mut Play, seen: &mut std::collections::HashSet<u64>| {
        for _ in 0..12 * 60 {
            tick_held(play, far, seen);
        }
    };
    settle(&mut play, &mut seen);
    let there = play.battle.combat.targets[other].slot_sphere(part).unwrap().0;
    assert!(off_the_point(&play, tower, there) < 2.0, "of no clan, it is traced");
    assert_ne!(play.robots[r].1.rig.aim, ahead);

    // The part it holds destroyed.
    let life = play.battle.combat.targets[other].parts[part.0].life.as_mut().unwrap();
    let was = life.clone();
    life.nodes[part.1].destroyed = true;
    tick_held(&mut play, far, &mut seen);
    let robot = &play.robots[r].1;
    assert_eq!((robot.rig.aim, robot.rig.wanted, robot.fire_target), (ahead, None, Some(other)));
    play.battle.combat.targets[other].parts[part.0].life = Some(was);
    tick_held(&mut play, far, &mut seen);
    assert_ne!(play.robots[r].1.rig.aim, ahead, "whole again it is traced again");

    // The target dead: kept, but not looked at, until its object is taken out of the world.
    play.battle.combat.targets[other].parts[0].life.as_mut().unwrap().hit(0, f32::MAX / 4.0);
    tick_held(&mut play, far, &mut seen);
    assert!(play.battle.combat.targets[other].dead());
    let robot = &play.robots[r].1;
    assert_eq!((robot.rig.aim, robot.fire_target), (ahead, Some(other)), "dead, it is not traced");
    play.battle.combat.gone.insert(other);
    tick_held(&mut play, far, &mut seen);
    let robot = &play.robots[r].1;
    assert_eq!((robot.rig.aim, robot.fire_target), (ahead, None), "gone, it is let go");
    assert!(robot.guns.iter().all(|g| g.target.is_none()));
}

/// A unit's turret is in `CIS_POINTTRACE` before it has a target at all: the bind of its record sends
/// the Wizard's words (`iron3d.dll:0x10074d8d`), and the mode set they end in resets its fight module
/// (`Behavior.dll:0x10007004`, `0x1002519e`). So the first hand-over gives its unguided guns their target
/// and with it their range gate (`Control.dll:0x10028164`). C02 M01's flamer, `21mwlk1`, whose
/// score is 1 at any distance and whose arc reaches 250 m, fires no farther than its round's 170: with
/// its turret not reset it sent 22 flames in 12 s at a hero 205 m off. A building's turret is not reset
/// so, and its first target leaves its guns with none.
#[test]
#[ignore = "needs the game install"]
fn a_units_unguided_guns_have_their_range_on_its_first_target_and_a_buildings_do_not() {
    let mut play = campaign_play_at(gamedir::C02_MISSION_01, Some(0));
    play.god_mode();
    let flamer = unit(&play, 24);
    hero_alone_against(&mut play, &[flamer]);
    let r = play.robots.iter().position(|r| r.0 == flamer).unwrap();
    assert!(play.robots[r].1.rig.tracing && play.robots[r].1.fire_target.is_none());
    let mut seen = std::collections::HashSet::new();
    // He stands 205 m east of it as it patrols, in plain sight, and then 100 west.
    let mut stand = |play: &mut Play, off: f32, seconds: usize| {
        let (mut shots, mut held) = (0, 0);
        for _ in 0..seconds * 60 {
            let it = play.battle.combat.targets[flamer].position;
            let at = on_the_ground(play, it.x + off, it.y);
            shots += tick_held(play, at, &mut seen).iter().filter(|&&t| t == flamer).count();
            held += usize::from(play.robots[r].1.fire_target.is_some());
        }
        (shots, held)
    };
    let (far, held) = stand(&mut play, 205.0, 12);
    let robot = &play.robots[r].1;
    assert!(robot.guns.iter().all(|g| g.linked && g.target == robot.fire_target && g.gate.range == 170.0));
    assert!(held > 8 * 60, "it has him as its target for {held} ticks");
    assert_eq!(far, 0, "at 205 m its first target is past its guns' range");
    let (near, _) = stand(&mut play, -100.0, 20);
    assert!(near > 3, "and at 100 m it is not: {near} flames");

    let mut play = campaign_play(gamedir::C01_MISSION_03);
    let bunker = unit(&play, 0x8000_0003);
    let e = play.emplacements.iter().position(|e| e.0 == bunker).expect("the bunker carries guns");
    assert!(!play.emplacements[e].1.rig.tracing);
    assert!(play.stand_facing(bunker, 150.0, 0.0));
    let mut n = 0;
    while play.emplacements[e].1.fire_target.is_none() && n < 600 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        n += 1;
    }
    let guns = &play.emplacements[e].1.guns;
    assert!(guns.iter().any(|g| !g.gate.guided()));
    assert!(guns.iter().all(|g| g.target.is_some() == g.gate.guided()), "its first target leaves them none");
}

/// A bot let go goes back to its fire control through the fight module's reset (`0x10025070`): its turret
/// is handed no target and looks ahead, not where the player left it. And while the man rides in it his own
/// object still answers its number and rides along (docs/39, "What becomes of the hero"), so what traces
/// him follows him there.
#[test]
#[ignore = "needs the game install"]
fn a_bot_let_go_looks_ahead_and_the_man_aboard_it_is_where_it_is() {
    use parkan_world::factory::Project;
    let mut play = campaign_play_at(gamedir::C01_MISSION_02, Some(0));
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
    let at = play.hero.walker.body.position + Vec3::new(8.0, 0.0, 1.0);
    let bot = play.spawn(&project, play.player_clan, at, 0.0).expect("the L-2f");
    let tick = |play: &mut Play, n: usize, mouse: [f32; 2]| {
        for _ in 0..n {
            play.update_input();
            play.tick(1000.0 / 60.0, mouse);
        }
    };
    tick(&mut play, 30, [0.0; 2]);
    let r = play.robots.iter().position(|r| r.0 == bot).unwrap();
    assert!(play.board(bot));
    let left = play.hero.walker.body.position;
    play.robots[r].1.walker.put(left + Vec3::new(0.0, 120.0, 30.0));
    tick(&mut play, 1, [0.0; 2]);
    let man = play.battle.combat.hero.as_ref().unwrap();
    assert!(!man.alive && man.position.distance(play.hero_place()) < 0.01, "{}", man.position);
    assert!(man.position.distance(left) > 90.0);
    play.robots[r].1.walker.put(left + Vec3::new(8.0, 0.0, 1.0));
    tick(&mut play, 30, [0.0; 2]);
    play.robots[r].1.rig.aim = [0.8, 0.7, 0.0];
    assert!(play.roll_back(), "it gets out beside the bot");
    let robot = &play.robots[r].1;
    let mut ahead = robot.rig.clone();
    ahead.rest();
    assert_eq!((robot.fire_target, robot.rig.tracing), (None, true));
    assert!(robot.rig.aim == ahead.aim && ahead.aim[..2] != [0.8, 0.7], "{:?}", robot.rig.aim);
}
