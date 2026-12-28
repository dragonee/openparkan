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
/// gate, reaches 200 m: the module hands the turret its first target before it puts it in
/// `CIS_POINTTRACE` (`0x10024b1b`, `0x10024c51`), and a relink in `CIS_MANUALCONTROL` gives an
/// unguided gun none (`Control.dll:0x10028164`). In the recording of Training Mission 2
/// (VUOXXTEuxeQ, 3:21.45 to 3:30.6) one spits 12 times in 9.1 s, from about 285 m to 200. In the 8 s
/// here it spits 10 times; with a wait of 0.5 to 2 s it did 5, and with the gate from the start none.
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
    assert!(spits.len() >= 8 && spits.iter().all(|s| s.1 > 205.0), "from past its gate: {spits:?}");
    let gaps: Vec<f32> = spits.windows(2).map(|w| w[1].0 - w[0].0).collect();
    assert!(gaps.iter().all(|g| (0.80..0.95).contains(g)), "its stroke and its interval: {gaps:?}");
    // Its gun has no target to measure to, and gets one with the next hand-over.
    let robot = &mut play.robots.iter_mut().find(|r| r.0 == medusa).unwrap().1;
    assert!(robot.fire_target.is_some() && robot.guns[0].target.is_none());
    robot.relink_for_fight(robot.fire_target);
    assert!(robot.guns[0].target.is_some(), "in CIS_POINTTRACE an unguided gun has its target");
}
