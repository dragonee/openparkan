//! What a gun does: the laser, the plasma rifle, the missiles, a battery's charge, armour
//! and the damage a round leaves.

use crate::common::*;
use parkan_formats::gamedir;

/// A round of an enemy's at the hero from ten metres off, heavy enough to kill it whole.
fn shoot_the_hero_dead(play: &mut parkan_world::play::Play) {
    let kind = play.hero.robot.rounds.iter().flatten().copied().next().expect("a round the hero's guns fire");
    let (centre, _) = play.battle.combat.hero.as_ref().unwrap().agent_sphere;
    let from = centre + 10.0 * play.hero.walker.body.forward();
    let enemy = play.robots[0].0;
    play.battle.combat.fire(kind, Some(enemy), from, centre - from, glam::Vec3::ZERO, 1.0e6, None).unwrap();
}

/// The hero shot dead has its next life update as any wreck has: the control tick asks after no
/// death on its way to it (`Control.dll:0x1000c7f5`) and deletes the unit only at its end, once the
/// controller's `+92` ms are up (`0x1000c93f`), which on the hero's is longer than the longest wait
/// between two updates (docs/13, "The life update, read through"). So the life its death took is
/// seen: it turns critical, block entry 6, and its own repair is switched off.
#[test]
#[ignore = "needs the game install"]
fn a_dead_hero_has_its_next_life_update_as_any_wreck() {
    use parkan_sim::combat::Event;

    let (mut play, _) = mission_01_play();
    let tick = 1000.0 / 60.0;
    for _ in 0..30 {
        play.tick(tick, [0.0; 2]);
    }
    let hero = play.battle.combat.hero_index();
    let burning =
        |play: &parkan_world::play::Play| play.battle.combat.hero.as_ref().unwrap().life_update.burning();
    assert!(!play.hero_dead() && !burning(&play), "whole, it is not critical");
    let lasts = play.hero.walker.controller.death_ms;
    assert!(lasts > 282, "its body outlasts the wait for an update: {lasts} ms");

    play.hero.pilot.switches.repair = true;
    shoot_the_hero_dead(&mut play);
    let (mut died, mut turned) = (None, None);
    for frame in 1..=120 {
        for event in play.tick(tick, [0.0; 2]) {
            match event {
                Event::Killed { target } if target == hero => died = Some(frame),
                Event::Critical { target, on: true } if target == hero => turned = Some(frame),
                _ => {}
            }
        }
    }
    let died = died.expect("the round kills it");
    assert!(play.hero_dead() && play.fallen.is_some(), "the world is drawn from over it");
    let turned = turned.expect("it has the update that sees its death");
    assert!((1..=18).contains(&(turned - died)), "at its next update: died at {died}, critical at {turned}");
    assert!(burning(&play) && !play.hero.pilot.switches.repair, "the update switched its repair off");
}

/// The dead hero's target list stops: its unit record's takt, which runs the list's, returns at
/// once for a record whose owner word is `0xfffe`, a dead unit's (`iron3d.dll:0x100756a8`), so an
/// enemy that comes by its body is not called out and is no target of its. The engine ran the list
/// on, and "enemy detected" was said over the mission's failure.
#[test]
#[ignore = "needs the game install"]
fn an_enemy_that_comes_by_a_dead_hero_is_not_called_out() {
    use parkan_world::progress::{Say, VOICE_ENEMY_DETECTED};

    let called_out = |dead: bool| {
        let (mut play, _) = mission_01_play();
        let enemy = play.units.iter().position(|u| u.name == "tut1_e1").expect("Mission 01's one enemy");
        let r = play.robots.iter().position(|(t, _)| *t == enemy).unwrap();
        play_for(&mut play, 2.0, |_| {});
        assert_eq!(play.targets.current, None, "nothing hostile is near");
        if dead {
            shoot_the_hero_dead(&mut play);
        }
        play_for(&mut play, 2.0, |_| {});
        assert_eq!(play.hero_dead(), dead);
        play.says.clear();

        let at = play.hero.walker.body.position + 40.0 * play.hero.walker.body.forward();
        put(&mut play.robots[r].1.walker, &play.ground, at);
        let voice = play.progression.as_ref().unwrap().sound(VOICE_ENEMY_DETECTED).unwrap();
        play_for(&mut play, 2.0, |_| {});
        (play.says.contains(&Say::Voice(voice)), play.targets.current == Some(enemy))
    };
    assert_eq!(called_out(false), (true, true), "a living hero's list finds it");
    assert_eq!(called_out(true), (false, false), "a dead one's does not");
}

/// The hero shot dead has its next power tick too, straight after the life update
/// (`Control.dll:0x1000c7fd`): nothing in it asks after a death (`0x1002d340`–`0x1002d4a3`), and
/// the battery, its node destroyed, gives nothing (`0x100229a0`), so its radar and its shield are
/// left no power. The engine stopped the dead hero's ticks, and both kept what they last had.
#[test]
#[ignore = "needs the game install"]
fn a_dead_heros_next_power_tick_leaves_its_radar_and_its_shield_nothing() {
    let (mut play, _) = mission_01_play();
    play_for(&mut play, 1.0, |_| {});
    let levels = |play: &parkan_world::play::Play| {
        let shield = play.battle.combat.hero.as_ref().unwrap().shield.as_ref().expect("a fight shield");
        (play.hero.robot.radar.level, shield.level)
    };
    assert_eq!(levels(&play), (1.0, 1.0), "whole, both are served in full");
    shoot_the_hero_dead(&mut play);
    // Past the round's flight and the longest wait for a tick, 281.25 ms.
    play_for(&mut play, 1.0, |_| {});
    assert!(play.hero_dead());
    assert_eq!(levels(&play), (0.0, 0.0));
}

/// A node going off as a blast reaches the hero as it reaches any unit (docs/26, "What such a
/// node's blast does"), and is dealt between the battle's frames, as the event of its stage is
/// played. The hero's lives stood in its target only during those frames, and it took nothing.
#[test]
#[ignore = "needs the game install"]
fn a_blast_between_the_battles_frames_hurts_the_hero() {
    use parkan_sim::combat::Event;
    use parkan_sim::damage::Life;

    let (mut play, _) = mission_01_play();
    play_for(&mut play, 0.5, |_| {});
    let hero = play.battle.combat.hero_index();
    let life = |play: &parkan_world::play::Play| -> f32 { play.hero_lives().map(Life::total).sum() };
    let whole = life(&play);
    if let Some(shield) = play.battle.combat.hero.as_mut().unwrap().shield.as_mut() {
        shield.fills = [0.0; 6];
    }
    let (centre, _) = play.battle.combat.hero.as_ref().unwrap().agent_sphere;
    let events = play.battle.combat.node_blast(0, 0, 0, centre, 10.0, 200.0);
    assert!(
        events.iter().any(|e| matches!(e, Event::Hurt { target, .. } if *target == hero)),
        "it is reached"
    );
    assert!(events.iter().any(|e| matches!(e, Event::Damaged { target, .. } if *target == hero)), "and hurt");
    assert!(life(&play) < whole);
}

#[test]
#[ignore = "needs the game install"]
fn the_heros_laser_kills_a_small_target_in_two_hits() {
    use glam::Vec3;
    use parkan_formats::mission;
    use parkan_sim::combat::Event;
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    let mut play = Play::load(&game, &m).unwrap().expect("Mission 01 has a hero");
    let hero_guns: Vec<bool> = play.hero.guns.iter().map(|g| g.selected).collect();
    assert_eq!(hero_guns, vec![true, false, true, false], "cannon and laser start selected (docs/29)");

    // Object 1 is an l_targ, r_h_01: node 0 has 500 hit points, and the Trgt clan is
    // the player's ally, so no level ratio.
    let object = 1;
    assert!(m.objects[object].path.to_ascii_lowercase().ends_with("l_targ.dat"));
    let t = play.battle.placed.iter().position(|p| p.object == object).unwrap();
    let life = play.battle.combat.targets[t].parts[0].life.as_ref().unwrap();
    assert_eq!(life.nodes[0].max, 500.0);

    // The first second drops it 3.20 m onto the ground (docs/24, "Holding the body on the
    // ground").
    play_for(&mut play, 1.0, |_| {});

    // Stand 30 m off it, facing it, on the ground its post stands on: not in Tut_1's
    // lake, whose bed lies far below.
    let centre = play.battle.combat.targets[t].centre;
    let base = m.objects[object].position[2];
    let at = (0..16)
        .map(|k| {
            let a = k as f32 * std::f32::consts::TAU / 16.0;
            centre + Vec3::new(a.cos(), a.sin(), 0.0) * 30.0
        })
        .find(|p| play.ground.below(p.x, p.y, 1000.0).is_some_and(|h| h.point.z > base - 9.0))
        .expect("somewhere level to stand");
    let facing = (centre - at).with_z(0.0).normalize();
    let w = &mut play.hero.walker;
    w.put(Vec3::new(at.x, at.y, centre.z + 20.0));
    w.body.yaw = (-facing.x).atan2(facing.y);
    w.follow_ground(&play.ground);
    w.from = (w.body.position, w.body.yaw);
    w.from_heading = w.body.yaw;
    play.tick(1000.0 / 60.0, [0.0; 2]);

    // Tilt the sight until it meets the target's node 0, the base whose death kills it.
    let pitch = play.hero.rig.pitch.unwrap();
    let meets = |play: &mut Play, value: f32| {
        play.hero.rig.values[pitch] = value;
        let (o, s) = play.hero.sight().unwrap();
        play.battle
            .combat
            .first_hit(&play.ground, None, o + s * 5.0, o + s * 200.0, 0.0)
            .is_some_and(|(strike, target, _)| target == Some(t) && strike.node == Some(0))
    };
    let hitting: Vec<f32> = (0..=100).map(|k| k as f32 / 100.0).filter(|&v| meets(&mut play, v)).collect();
    assert!(!hitting.is_empty(), "some pitch puts the sight on the target's base");
    let value = hitting[hitting.len() / 2];
    play.hero.rig.values[pitch] = value;
    play.hero.rig.aim[1] = 1.0 - value;

    // A unit answers for its material: the base's skin is class 5, so a strike on it plays
    // the `.exp`'s `mt` slot (docs/11-effects.md, "What an explosion plays").
    let (o, s) = play.hero.sight().unwrap();
    let (_, _, part) =
        play.battle.combat.first_hit(&play.ground, None, o + s * 5.0, o + s * 200.0, 0.0).unwrap();
    let struck = parkan_world::play::struck_wear(
        &play.battle.combat.targets[t].parts[part],
        &play.battle.placed[t].wears[part],
        o + s * 5.0,
        o + s * 200.0,
    )
    .expect("a wear entry");
    assert_eq!(play.materials.get(struck).map(|m| m.surface), Some(5), "{struck}");

    // The laser alone: key 1 deselects the cannon.
    play.hero.key("SCAN_W_1", true);
    play.hero.key("SCAN_LMOUSE", true);
    let mut damage = Vec::new();
    let mut killed_at = None;
    for tick in 0..90 {
        for e in play.tick(1000.0 / 60.0, [0.0; 2]) {
            match e {
                Event::Damaged { target, node, damage: d, .. } if target == t => damage.push((node, d)),
                Event::Killed { target } if target == t => killed_at = Some(tick),
                _ => {}
            }
        }
    }
    assert!(killed_at.is_some(), "killed; damage {damage:?}");
    assert_eq!(damage, vec![(0, 250.0), (0, 250.0)], "each laser hit is 249 + 1 on node 0");
    // Deleted once its controller's +92, 3000 ms, has passed (docs/26).
    play.hero.key("SCAN_LMOUSE", false);
    for _ in 0..200 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    assert_eq!(play.killed, vec![object]);
}

/// The hero's battery pays for what it runs (docs/23, "Bots spend power through the same code,
/// priced by part"): standing, its shield, deflector, detection shield and radar idle at 2.39 a
/// second of its 4,080; walking costs nothing more, every state of its chassis carrying an engine
/// factor of 0 (docs/24); camouflage adds its 0.3; G switches its repair system on, which heals its
/// nodes at 15 × its node's condition a second for 0.04 a point and 0.1 idle, and off again; and a
/// laser shot's 5.5 is drawn back into its capacitor from the battery, served after the rest. The
/// battery sits on node 0, and what it gives comes off its charge over its capacity × that node's
/// condition (`Control.dll:0x10022ab0`–`0x10022acf`): hurt, the same draws empty it faster.
#[test]
#[ignore = "needs the game install"]
fn the_heros_battery_pays_for_its_shield_repair_camouflage_and_laser_but_not_its_walking() {
    use parkan_formats::mission;
    use parkan_sim::damage::{Life, share_loss};
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    let mut play = Play::load(&game, &m).unwrap().expect("Mission 01 has a hero");
    let tick = |play: &mut Play, seconds: f32| {
        for _ in 0..(seconds * 60.0) as usize {
            play.update_input();
            play.tick(1000.0 / 60.0, [0.0; 2]);
        }
    };
    let power = play.hero.robot.power.clone().expect("the hero carries a battery");
    let (battery, _) = power.batteries[0];
    assert_eq!((power.batteries.len(), battery.capacity, battery.output), (1, 4080.0, 6.8));
    let spent = |play: &Play| (1.0 - play.battery(None).unwrap()) * 4080.0;
    // What it spends a second over `seconds`, timed by its own power ticks.
    let last = |play: &Play| play.hero.robot.power.as_ref().unwrap().last_ms;
    let rate = |play: &mut Play, seconds: f32| {
        let (before, from) = (spent(play), last(play));
        tick(play, seconds);
        (spent(play) - before) / ((last(play) - from) / 1000.0) as f32
    };
    // A key's press and release rows, for a class's state row.
    let press = |play: &mut Play, class: &str| {
        let key = play
            .hero
            .pilot
            .rows
            .iter()
            .find(|r| r.target == class && r.command == "MCMD_STATE")
            .unwrap()
            .key
            .clone();
        play.key(&key, true);
        play.update_input();
        play.key(&key, false);
    };

    tick(&mut play, 0.5);
    let idle = rate(&mut play, 10.0);
    assert!((idle - 2.39).abs() < 0.05, "standing, the idle draws: {idle} a second");
    let from = play.hero.walker.body.position;
    play.key("SCAN_W", true);
    let walking = rate(&mut play, 5.0);
    play.key("SCAN_W", false);
    assert!(play.hero.walker.body.position.distance(from) > 20.0, "the hero walks");
    assert!((walking - idle).abs() < 0.05, "walking costs nothing more: {walking} against {idle}");

    press(&mut play, "CICLS_DETECTSHIELD");
    assert!(play.hero.pilot.switches.camouflage);
    let camouflaged = rate(&mut play, 5.0);
    assert!((camouflaged - idle - 0.3).abs() < 0.05, "camouflage adds 0.3: {camouflaged}");
    press(&mut play, "CICLS_DETECTSHIELD");

    // Half its life gone from every node. The repair system sits on node 0, the first it heals,
    // so it starts at 7.5 points a second and speeds up with its node's condition: node 0's 190
    // grow by 15 ÷ 380 of themselves a second, 190 × (e^(150/380) − 1) ≈ 92 in ten seconds.
    let full: f32 = play.hero_lives().map(Life::full).sum();
    let total = |play: &Play| play.hero_lives().map(Life::total).sum::<f32>();
    let mut lives: Vec<&mut Life> = play.hero_lives_mut().collect();
    share_loss(&mut lives, full * 0.5);
    let hurt = total(&play);
    let unrepaired = rate(&mut play, 3.0);
    assert!((total(&play) - hurt).abs() < 1e-3, "nothing heals it while repair is off");
    // Node 0, the battery's, at half its life: the same idle draws cost it twice the charge.
    let node_0 = |play: &Play| {
        let n = &play.battle.combat.hero_life(0).unwrap().nodes[0];
        n.life / n.max
    };
    assert!((node_0(&play) - 0.5).abs() < 1e-3);
    assert!(
        (unrepaired - idle / 0.5).abs() < 0.1,
        "hurt, its idle costs it twice: {unrepaired} against {idle}"
    );
    press(&mut play, "CICLS_REPAIRSYS");
    assert!(play.hero.pilot.switches.repair, "G switches repair on");
    let before = total(&play);
    let c0 = node_0(&play);
    let repairing = rate(&mut play, 10.0);
    let c1 = node_0(&play);
    let healed = total(&play) - before;
    assert!((86.0..98.0).contains(&healed), "{healed} in 10 s");
    // Its points come at 15 × node 0's condition and the charge they cost is over the same
    // condition, so the repair costs 15 × 0.04 = 0.6 of charge a second however fast it heals;
    // the idle draws and the repair's 0.1 cost what they draw over the condition, which grows
    // from c0 to c1 as e^(15 t ÷ 380): on average (1 ÷ c0 − 1 ÷ c1) ÷ ln(c1 ÷ c0).
    let over = (1.0 / c0 - 1.0 / c1) / (c1 / c0).ln();
    let expected = 15.0 * 0.04 + (idle + 0.1) * over;
    assert!((repairing - expected).abs() < 0.1, "at 0.04 a point and 0.1: {repairing} against {expected}");
    press(&mut play, "CICLS_REPAIRSYS");
    assert!(!play.hero.pilot.switches.repair);
    let off = total(&play);
    tick(&mut play, 2.0);
    assert!((total(&play) - off).abs() < 1.0, "off again, it stops");

    // The laser alone, fired for three seconds: its capacitor spends 5.5 a shot and is refilled
    // from what the battery has left after the idle draws.
    play.key("SCAN_W_1", true);
    play.key("SCAN_W_1", false);
    tick(&mut play, 0.1);
    let selected: Vec<usize> =
        (0..play.hero.robot.guns.len()).filter(|&g| play.hero.robot.guns[g].selected).collect();
    assert_eq!(selected.len(), 1, "key 1 leaves the laser alone selected");
    let laser = selected[0];
    let capacitor = play.hero.robot.guns[laser].capacitor;
    play.key("SCAN_LMOUSE", true);
    let firing = rate(&mut play, 3.0);
    play.key("SCAN_LMOUSE", false);
    let drawn = play.hero.robot.guns[laser].charge;
    assert!(drawn < capacitor - 10.0, "its shots spend the capacitor: {drawn} of {capacitor}");
    assert!(
        firing > idle + 2.0 && firing <= 6.8 + 1e-3,
        "the battery refills it at up to its output: {firing}"
    );
    // Its battery's node, the hurt chassis's node 0, stands at 74%: it gives 4.9 a second, 2.5
    // of it past the idle draws.
    tick(&mut play, 15.0);
    let refilled = play.hero.robot.guns[laser].charge;
    assert!(
        (refilled - capacitor).abs() < 1e-3,
        "full again: {refilled} of {capacitor}, {drawn} after firing"
    );
    assert!(play.battery(None).unwrap() < 1.0 - (idle * 50.0) / 4080.0);
}

/// A *Tiny Tower*'s battery of −1 (docs/23, "A battery no capacity holds"): C01 M03's two
/// `12tower.dat`s carry the Small Tower chassis `R_B_06`'s −1 at 1,000 a second beside their
/// fitted `i_pws_b_03`, 31,000 at 34.5. The device manager's id 1 answers 1 as its walk meets the
/// −1 (`Control.dll:0x1002b46f`), so the panel's arc reads full whatever the fitted one holds; and
/// the −1 gives its 1,000 × its condition every power tick, held to no store (`0x100229f4`), and
/// is never drained (`0x10022a80`). So with the fitted one flat, the tower's shield, radar and
/// guns are served whole, where the fitted one alone would serve them nothing.
#[test]
#[ignore = "needs the game install"]
fn a_tiny_towers_minus_one_battery_reads_full_and_serves_it_with_its_fitted_battery_flat() {
    use parkan_formats::mission;
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C01_MISSION_03).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.03").unwrap();
    let mut play = Play::load(&game, &m).unwrap().expect("a hero");
    let towers: Vec<usize> = (0..play.robots.len())
        .filter(|&r| m.objects[play.battle.placed[play.robots[r].0].object].path.ends_with("12tower.dat"))
        .collect();
    assert_eq!(towers.len(), 2);
    for &r in &towers {
        let robot = &mut play.robots[r].1;
        let power = robot.power.as_mut().expect("a tower has power");
        let mut figures: Vec<(f32, f32)> =
            power.batteries.iter().map(|(b, _)| (b.capacity, b.output)).collect();
        figures.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(figures, [(-1.0, 1000.0), (31_000.0, 34.5)], "R_B_06's −1 beside the fitted battery");
        for (b, _) in power.batteries.iter_mut().filter(|(b, _)| b.capacity > 0.0) {
            b.charge = 0.0;
        }
        assert!(!robot.guns.is_empty());
        for g in &mut robot.guns {
            g.charge = 0.0;
        }
    }
    for &r in &towers {
        assert_eq!(play.battery(Some(play.robots[r].0)), Some(1.0), "the arc reads full");
    }
    play_for(&mut play, 1.0, |_| {});
    for &r in &towers {
        let (t, robot) = &play.robots[r];
        let power = robot.power.as_ref().unwrap();
        assert!(power.levels.iter().all(|&l| l == 1.0), "every channel served whole: {:?}", power.levels);
        assert!(robot.guns.iter().all(|g| g.charge > 0.0), "the guns' capacitors refill");
        let unbounded = power.batteries.iter().find(|(b, _)| b.capacity < 0.0).unwrap().0;
        assert_eq!(unbounded.charge, 1.0, "the −1 is never drained");
        assert_eq!(play.battery(Some(*t)), Some(1.0));
    }
}

/// Play on to the frame building `t`'s next power tick runs.
fn to_power_tick(play: &mut parkan_world::play::Play, t: usize) {
    let last = play.economy.site(t).unwrap().last_power_ms;
    while play.economy.site(t).unwrap().last_power_ms == last {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
}

/// A building's guns are served from its batteries on its power tick, the tick a unit runs
/// (docs/23, "Bots spend power through the same code"): Mission 03's Small Bunker carries the
/// bunkers' battery of −1, 15 a second on its root's node 0, and two `e_gun_fc_08`s of 0.1 a
/// capacitor. Emptied, the two are full again at its next tick, and the battery, which no
/// capacity holds, is never drained and reads full.
#[test]
#[ignore = "needs the game install"]
fn a_small_bunkers_guns_draw_on_its_minus_one_battery_which_is_never_drained() {
    let (mut play, _) = mission_03_play();
    let (bunker, _) = play.emplacements[0];
    let site = play.economy.site(bunker).expect("the bunker is a site").clone();
    assert_eq!((site.battery.capacity, site.battery.output, site.battery_node), (-1.0, 15.0, Some(0)));
    play_for(&mut play, 0.5, |_| {});
    for g in &mut play.emplacements[0].1.guns {
        g.charge = 0.0;
    }
    to_power_tick(&mut play, bunker);
    let charges: Vec<f32> = play.emplacements[0].1.guns.iter().map(|g| g.charge).collect();
    assert_eq!(charges, [0.1, 0.1], "a whole battery serves them in full");
    let site = play.economy.site(bunker).unwrap();
    assert_eq!((site.battery.charge, site.level), (1.0, 1.0), "never drained");
    assert_eq!(play.battery(Some(bunker)), Some(1.0));
}

/// A Light Tower's guns share what its batteries give with the rest of its draws, at one level
/// (`Control.dll:0x1002dca0`): C02 M04's `mtow02.dat` holds three fitted `i_pws_f_01`s, 8 each at
/// 500 a second, and two `e_gun_fc_01`s of 0.1. Held at 0.05% of full, with its clan's
/// distribution held off, its batteries give 24 × 0.0005 = 0.012 a tick; its efficiency takes
/// 0.01 a second of it first, and the two emptied capacitors, wanting 0.2, close the share of
/// their lack that the rest makes: about 5%, where a level of 1 would fill them.
#[test]
#[ignore = "needs the game install"]
fn a_light_towers_guns_on_a_flat_battery_close_the_share_of_their_lack_it_gives() {
    use parkan_formats::mission;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let tower = object_target(&play, &m, "mtow02.dat");
    let e = play.emplacements.iter().position(|(t, _)| *t == tower).expect("the tower carries guns");
    let site = play.economy.site(tower).expect("the tower is a site").clone();
    assert_eq!((site.battery.capacity, site.battery.output, site.repairing), (24.0, 1500.0, false));
    assert_eq!(play.emplacements[e].1.guns.iter().map(|g| g.capacitor).collect::<Vec<_>>(), [0.1, 0.1]);
    play_for(&mut play, 0.5, |_| {});
    if let Some(clan) = play.units[tower].clan {
        play.economy.steps.insert(clan, (f64::INFINITY, 0.0));
    }
    to_power_tick(&mut play, tower);
    play.economy.site_mut(tower).unwrap().battery.charge = 0.0005;
    for g in &mut play.emplacements[e].1.guns {
        g.charge = 0.0;
    }
    let from = play.economy.site(tower).unwrap().last_power_ms;
    to_power_tick(&mut play, tower);
    let step = ((play.economy.site(tower).unwrap().last_power_ms - from) / 1000.0) as f32;
    let given = 24.0 * 0.0005;
    let share = (given - 0.01 * step) / 0.2;
    for g in &play.emplacements[e].1.guns {
        assert!((g.charge - 0.1 * share).abs() < 1e-5, "{} against {}", g.charge, 0.1 * share);
    }
    let site = play.economy.site(tower).unwrap();
    assert!(site.battery.charge < 1e-6, "all it held is spent: {}", site.battery.charge);
}

#[test]
#[ignore = "needs the game install"]
fn the_hero_destroys_mission_01s_five_targets() {
    use glam::Vec3;
    use parkan_formats::mission;
    use parkan_sim::combat::Event;
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    let mut play = Play::load(&game, &m).unwrap().expect("Mission 01 has a hero");
    let dummies: Vec<usize> = m
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.path.to_ascii_lowercase().ends_with("targ.dat"))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(dummies.len(), 5);
    play.hero.key("SCAN_W_1", true); // the laser alone
    let pitch = play.hero.rig.pitch.unwrap();
    for &object in &dummies {
        let t = play.battle.placed.iter().position(|p| p.object == object).unwrap();
        let centre = play.battle.combat.targets[t].centre;
        let base = m.objects[object].position[2];
        let mut aimed = false;
        'stand: for k in 0..16 {
            let a = k as f32 * std::f32::consts::TAU / 16.0;
            let at = centre + Vec3::new(a.cos(), a.sin(), 0.0) * 30.0;
            if !play.ground.below(at.x, at.y, 1000.0).is_some_and(|h| h.point.z > base - 9.0) {
                continue;
            }
            let facing = (centre - at).with_z(0.0).normalize();
            let w = &mut play.hero.walker;
            w.put(Vec3::new(at.x, at.y, centre.z + 20.0));
            w.body.yaw = (-facing.x).atan2(facing.y);
            w.follow_ground(&play.ground);
            w.from = (w.body.position, w.body.yaw);
            w.from_heading = w.body.yaw;
            play.tick(1000.0 / 60.0, [0.0; 2]);
            for v in (0..=100).map(|s| s as f32 / 100.0) {
                play.hero.rig.values[pitch] = v;
                // The gun mounts follow the pitch (flag 8, and 0x40 copies them): settle them.
                for c in 0..play.hero.rig.channels.len() {
                    let flags = play.hero.rig.channels[c].flags;
                    if flags & 0x40 != 0 && c > 0 {
                        play.hero.rig.values[c] = play.hero.rig.values[c - 1];
                    } else if flags & 0x8 != 0 {
                        play.hero.rig.values[c] = v;
                    }
                }
                let (o, s) = play.hero.sight().unwrap();
                let hit = play.battle.combat.first_hit(&play.ground, None, o + s * 5.0, o + s * 200.0, 0.0);
                let on_base = |h: Option<(parkan_sim::hit::Strike, Option<usize>, usize)>| {
                    h.is_some_and(|(strike, target, _)| target == Some(t) && strike.node == Some(0))
                };
                if !on_base(hit) {
                    continue;
                }
                // The laser leaves its arm's muzzle, below and beside the sight: its line
                // to the aim point must be clear too.
                play.hero.rig.aim[1] = 1.0 - v;
                let laser = play.hero.guns[2].barrels[0].channel;
                let (muzzle, _) = play.hero.muzzle(laser).unwrap();
                let aim = play.battle.combat.aim_point(&play.ground, None, o, s).unwrap();
                let past = aim + (aim - muzzle).normalize() * 2.0;
                if on_base(play.battle.combat.first_hit(&play.ground, None, muzzle, past, 0.0)) {
                    aimed = true;
                    break 'stand;
                }
            }
        }
        assert!(aimed, "a stand with the sight on object {object}'s base");
        play.hero.key("SCAN_LMOUSE", true);
        let mut killed = false;
        for _ in 0..600 {
            let events = play.tick(1000.0 / 60.0, [0.0; 2]);
            if events.iter().any(|e| matches!(e, Event::Killed { target } if *target == t)) {
                killed = true;
                break;
            }
        }
        play.hero.key("SCAN_LMOUSE", false);
        assert!(killed, "object {object} dies within 10 s of fire");
    }
    // The big dummies are deleted five seconds after they die.
    for _ in 0..330 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let mut dead = play.killed.clone();
    dead.sort_unstable();
    assert_eq!(dead, dummies);
}

#[test]
#[ignore = "needs the game install"]
fn the_plasma_rifle_holds_its_fire_without_a_target_and_its_bolt_follows_one() {
    let (mut play, m) = mission_01_play();
    let tick = 1000.0 / 60.0;
    // The plasma rifle alone: 1 and 3 deselect the cannon and the laser, 2 selects it.
    for key in ["SCAN_W_1", "SCAN_W_3", "SCAN_W_2"] {
        play.hero.key(key, true);
        play.tick(tick, [0.0; 2]);
        play.hero.key(key, false);
    }
    let selected: Vec<bool> = play.hero.guns.iter().map(|g| g.selected).collect();
    assert_eq!(selected, vec![false, true, false, false]);
    // The fitted Small sensor module, not the turret's own radar slot (docs/25).
    assert_eq!((play.hero.radar.range, play.hero.radar.period_ms), (300.0, 750.0));
    assert!(play.hero.guns[1].gate.guided());
    play.hero.key("SCAN_LMOUSE", true);
    for _ in 0..180 {
        play.tick(tick, [0.0; 2]);
        assert!(play.battle.combat.rounds.is_empty(), "nothing on the radar at the start, so no bolt");
    }
    assert_eq!(play.targets.current, None);

    // 60 m off a dummy: the list's takt picks it, and the rifle fires once its 0.25 s lock
    // runs out, handing the bolt its target.
    let object = m
        .objects
        .iter()
        .position(|o| {
            o.path
                .to_ascii_lowercase()
                .to_ascii_lowercase()
                .ends_with(&std::env::var("TARG").unwrap_or("l_targ.dat".into()).to_ascii_lowercase())
        })
        .unwrap();
    let t = play.battle.placed.iter().position(|p| p.object == object).unwrap();
    stand_facing(&mut play, t, 60.0, 0.0);
    let mut fired = None;
    for _ in 0..180 {
        play.tick(tick, [0.0; 2]);
        if let Some(r) = play.battle.combat.rounds.first() {
            fired = Some(*r);
            break;
        }
    }
    assert!(play.targets.current.is_some(), "the takt picked a target");
    let round = fired.expect("a bolt leaves once a target is held");
    assert_eq!(round.target, play.targets.current);
    assert!(play.battle.combat.kinds[round.kind].seeker.is_some());
}

#[test]
#[ignore = "needs the game install"]
fn the_missiles_lock_draws_corners_closing_on_the_target_and_beeps_as_it_locks_and_once_locked() {
    use glam::{Mat4, Vec3};
    use parkan_sim::guns::LOCK_DRAWN;
    use parkan_world::cockpit::Cockpit;
    use parkan_world::cockpit::weapons::{TARGET_READY, TARGET_ZOOM, draws_lock, lock_edges, lock_point};
    use parkan_world::hud::{Pages, Space};
    use parkan_world::text::GameFont;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (mut play, m) = mission_01_play();
    let tick = 1000.0 / 60.0;
    // The plasma rifle's and the missiles' rounds are marked; the cannon's and the laser's not.
    let marked: Vec<bool> = play.hero.guns.iter().map(|g| g.round_flags == LOCK_DRAWN).collect();
    assert_eq!(marked, vec![false, true, false, true]);
    // The missiles alone.
    for key in ["SCAN_W_1", "SCAN_W_3", "SCAN_W_4"] {
        play.hero.key(key, true);
        play.tick(tick, [0.0; 2]);
        play.hero.key(key, false);
    }
    let pages = Pages::open(&game).unwrap();
    let mut cockpit = Cockpit::open(&game, &pages, &play).unwrap();
    let (font, menu) = (GameFont::ui(&game, "GAME_FONT").unwrap(), GameFont::ui(&game, "MENU_FONT").unwrap());
    let object = m.objects.iter().position(|o| o.path.to_ascii_lowercase().ends_with("l_targ.dat")).unwrap();
    let t = play.battle.placed.iter().position(|p| p.object == object).unwrap();
    stand_facing(&mut play, t, 60.0, 0.0);
    // The fire button stays up: the lock counts all the same.
    let (mut zooms, mut readies, mut shares) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..(6 * 60) {
        play.tick(tick, [0.0; 2]);
        let eye = play.hero.eye();
        let view_proj = Mat4::perspective_infinite_reverse_rh(1.0, 4.0 / 3.0, 0.5)
            * Mat4::look_to_rh(eye.position, eye.forward, Vec3::Z);
        let drawn = cockpit.draw(&play, Space::new(640.0, 480.0), &font, &menu, view_proj);
        let now = play.hero.time_ms;
        let gun = &play.hero.guns[3];
        let report = gun.lamp_report();
        shares.push((now, report, gun.lock_share, draws_lock(gun, report)));
        for sound in drawn.sounds {
            match sound {
                s if s == TARGET_ZOOM => zooms.push(now),
                s if s == TARGET_READY => readies.push(now),
                _ => {}
            }
        }
    }
    assert!(play.targets.current.is_some(), "the dummy is the target");
    // The corners close on the target record's `+4`, the object's origin, which the dummy's
    // sphere stands well above (`iron3d.dll:0x1009ce47`, `0x10075742`).
    let dummy = &play.battle.combat.targets[play.targets.current.unwrap()];
    // The body has settled 3.20 m under its placement, and its origin with it (docs/24, "Holding
    // the body on the ground").
    let origin = Vec3::from_array(m.objects[object].position) - Vec3::Z * 3.20;
    assert!(lock_point(dummy).distance(origin) < 0.01, "{:?} against {origin:?}", lock_point(dummy));
    assert!(dummy.centre.z - origin.z > 1.0, "the sphere's centre {:?}", dummy.centre);
    let drawn: Vec<_> = shares.iter().filter(|s| s.3).collect();
    let first = drawn.first().expect("the lock is drawn");
    assert_eq!(first.1, 1, "locking first");
    let locked = drawn.iter().find(|s| s.1 == 0).expect("then locked");
    assert!((locked.0 - first.0 - 4000.0).abs() < 100.0, "a 4 s lock: {first:?} to {locked:?}");
    assert_eq!(locked.2, 1.0, "the share run out to 1 as the lock runs out");
    // Beeps: TARGET_ZOOM a little over every 0.35 s while locking, TARGET_READY every 0.2 s on.
    let gaps = |v: &[f64]| v.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>();
    assert!(zooms.len() >= 10 && gaps(&zooms).iter().all(|g| (350.0..=370.0).contains(g)), "{zooms:?}");
    assert!(zooms.iter().all(|&z| z < locked.0) && readies.iter().all(|&r| r >= locked.0));
    assert!(readies.len() >= 5 && gaps(&readies).iter().all(|g| (200.0..=220.0).contains(g)), "{readies:?}");
    // The corners close from the HUD's edges onto 20 about the target.
    assert_eq!(lock_edges([320.0, 240.0], 0.0, 0.0), [30.0, 30.0, 630.0, 450.0]);
}

#[test]
#[ignore = "needs the game install"]
fn a_laser_beam_stands_from_the_muzzle_three_quarters_of_a_second_after_its_round_stops() {
    use parkan_sim::effects::Sprite;
    use parkan_world::fx::Owner;

    let (mut play, m) = mission_01_play();
    let tick = 1000.0 / 60.0;
    // The laser alone: 1 deselects the cannon. Gun 2 is the laser.
    play.hero.key("SCAN_W_1", true);
    play.tick(tick, [0.0; 2]);
    play.hero.key("SCAN_W_1", false);
    let object = m.objects.iter().position(|o| o.path.to_ascii_lowercase().ends_with("l_targ.dat")).unwrap();
    let t = play.battle.placed.iter().position(|p| p.object == object).unwrap();
    stand_facing(&mut play, t, 60.0, 0.0);
    play.hero.key("SCAN_LMOUSE", true);
    let mut stopped = None;
    for _ in 0..240 {
        play.tick(tick, [0.0; 2]);
        if let Some((r, _)) = play.spent.first() {
            stopped = Some((*r, play.hero.time_ms));
            break;
        }
    }
    play.hero.key("SCAN_LMOUSE", false);
    let (round, at) = stopped.expect("a laser round stops within 4 s");
    assert_eq!(play.battle.kinds[round.kind].record.to_ascii_lowercase(), "bl_h_01");
    assert_eq!(play.battle.kinds[round.kind].death_ms, 3000.0);

    // The round's bolt effect, `hero_laser_bullet`, and what it draws at `now`.
    let beam = |play: &parkan_world::play::Play, now: f64| -> Option<Vec<Sprite>> {
        let (_, i) = play.fx.instances.iter().find(|(o, _)| *o == Owner::Round(round.id, 0))?;
        let mut out = Vec::new();
        i.sprites(now, true, &mut out);
        Some(out)
    };
    let muzzle = |play: &parkan_world::play::Play| play.hero.gun_muzzle(2, 0).expect("the laser's muzzle").0;
    let ends = |sprites: &[Sprite]| {
        let first = &sprites[0];
        let last = sprites.last().unwrap();
        (first.centre - first.along / 2.0, last.centre + last.along / 2.0)
    };

    // As it stops the beam is whole: from the muzzle to where the round stopped.
    let now = beam(&play, at).expect("the bolt outlives its round's flight");
    assert!(!now.is_empty() && now.iter().all(|s| s.lengthwise && (s.alpha - 1.0).abs() < 1e-3));
    let (from, to) = ends(&now);
    assert!((from - muzzle(&play)).length() < 0.5, "starts at the muzzle: {from} against {}", muzzle(&play));
    assert!((to - round.position).length() < 1e-3, "ends where the round stopped");
    assert!((round.position - play.battle.combat.targets[t].centre).length() < 10.0, "on the dummy");

    // Its start rides on the hero: stood 10 m nearer, the beam starts at the muzzle there.
    stand_facing(&mut play, t, 50.0, 0.0);
    while play.hero.time_ms < at + 375.0 {
        play.tick(tick, [0.0; 2]);
    }
    let half = beam(&play, play.hero.time_ms).expect("still there");
    let fade = 1.0 - ((play.hero.time_ms - at) / 750.0) as f32;
    assert!(half.iter().all(|s| (s.alpha - fade).abs() < 1e-3), "{} against {fade}", half[0].alpha);
    let (from, to) = ends(&half);
    assert!((from - muzzle(&play)).length() < 0.5, "{from} against {}", muzzle(&play));
    assert!((to - round.position).length() < 1e-3);

    // Out at 0.75 s, and gone with the round at 3 s.
    while play.hero.time_ms < at + 750.0 {
        play.tick(tick, [0.0; 2]);
    }
    assert_eq!(beam(&play, play.hero.time_ms).map(|s| s.len()), Some(0), "a fade of 0 draws nothing");
    while play.hero.time_ms < at + 3000.0 + tick {
        play.tick(tick, [0.0; 2]);
    }
    assert!(beam(&play, play.hero.time_ms).is_none(), "the round and its effects are deleted");
    assert!(play.spent.iter().all(|(r, _)| r.id != round.id));
}

#[test]
#[ignore = "needs the game install"]
fn a_dummys_part_is_damaged_at_half_knocked_off_at_nothing_and_its_base_takes_the_rest() {
    use parkan_sim::combat::Event;
    use parkan_world::play::Play;

    let (mut play, m) = mission_01_play();
    let tick = 1000.0 / 60.0;
    let target_of =
        |play: &Play, object: usize| play.battle.placed.iter().position(|p| p.object == object).unwrap();
    // Object 1, an `l_targ` on `r_h_01`: base ASbs, ASd1 and ASd2 on it, ASd3 on ASd2
    // (docs/26, "What the shipped files give").
    assert!(m.objects[1].path.to_ascii_lowercase().ends_with("l_targ.dat"));
    let t = target_of(&play, 1);
    let big = target_of(&play, 31);
    assert_eq!((play.battle.placed[t].death_ms, play.battle.placed[big].death_ms), (3000.0, 5000.0));
    let life = |play: &Play| play.battle.combat.targets[t].parts[0].life.clone().unwrap();
    assert_eq!(life(&play).nodes.iter().map(|n| n.stages).collect::<Vec<_>>(), vec![1, 2, 2, 2]);
    let hit = |play: &mut Play, node: usize, damage: f32| {
        play.battle.combat.targets[t].parts[0].life.as_mut().unwrap().hit(node, damage);
        play.tick(tick, [0.0; 2])
    };
    let has = |events: &[Event], want: &dyn Fn(&Event) -> bool| events.iter().any(want);

    // Half its life: the damaged block, and its explosion.
    let sprites = play.fx.instances.len();
    let events = hit(&mut play, 1, 400.0);
    assert!(has(&events, &|e| matches!(e, Event::Staged { target, node: 1, .. } if *target == t)));
    assert_eq!(life(&play).nodes[1].block(), 1);
    assert!(play.fx.instances.len() > sprites, "explode_aim_S plays");

    // Nothing left: a light bullet's 150 from 2 m before it knocks it off (docs/26, "How a
    // knocked-off part flies"). It leaves along the way from the hit to its box's middle at the
    // hit × 0.08 over its mass, at most 30 m/s; it flies, drawn, until its sphere meets the
    // ground or its three seconds are up, then explodes and goes.
    let (centre, _) = play.battle.combat.targets[t].slot_sphere((0, 1)).unwrap();
    let blow = parkan_sim::damage::Blow {
        at: (centre - glam::Vec3::Y * 2.0).to_array(),
        along: Some([0.0, 1.0, 0.0]),
        damage: 150.0,
    };
    let mass = life(&play).masses[1];
    assert!(mass > 0.0, "the weigh laid its mass in: {mass}");
    play.battle.combat.targets[t].parts[0].life.as_mut().unwrap().strike(1, 400.0, blow);
    let events = play.tick(tick, [0.0; 2]);
    assert!(has(&events, &|e| matches!(e, Event::KnockedOff { target, node: 1, .. } if *target == t)));
    let flight = play.flights.iter().find(|f| f.target == t && f.node == 1).expect("in the air").clone();
    // 840 kg: 0.0143 m/ms, 14 m/s, along +y; the hit's own axis lies along the same way, so it
    // does not turn.
    let speed = (150.0 * 0.08 / mass.max(1.0)).min(0.03);
    assert!(
        (flight.velocity.length() - speed).abs() < 1e-6,
        "{} m/ms, not {speed}",
        flight.velocity.length()
    );
    assert!(flight.velocity.y > 0.99 * speed, "it leaves away from the hit: {}", flight.velocity);
    assert!(!flight.turning);
    let mut gone_at = None;
    for k in 1..=200 {
        let events = play.tick(tick, [0.0; 2]);
        if has(&events, &|e| matches!(e, Event::Hidden { target, node: 1, .. } if *target == t)) {
            gone_at = Some(k);
            break;
        }
    }
    let seconds = gone_at.map(|k| k as f32 / 60.0);
    assert!(seconds.is_some_and(|s| s <= 3.05), "gone once it lands, or its time is up: {seconds:?}");
    assert!(life(&play).nodes[1].hidden());
    assert!(play.battle.combat.targets[t].alive, "the rest stands");
    assert!(!play.ground.solids[t].faces.is_empty());

    // The base: every part still standing goes with it, and the unit is deleted 3 s on.
    let (_, radius) = play.battle.combat.targets[t].slot_sphere((0, 0)).unwrap();
    let events = hit(&mut play, 0, 500.0);
    assert!(has(&events, &|e| matches!(e, Event::Killed { target } if *target == t)));
    // Its blast is `aim_exp_S` at the `.exp`'s 5.5 times the base's own 3.23 m sphere, so its light
    // leaves at (2, 1, 0) over 6 × 17.8 m: the light on the island at 147.73 s of Line of Fire's
    // recording (docs/11, "What a light does to a surface").
    assert!((radius - 3.2314).abs() < 1e-3, "{radius}");
    let light = play
        .fx
        .instances
        .iter()
        .filter(|(_, i)| (i.scale - 5.5 * radius).abs() < 1e-3)
        .find_map(|(_, i)| {
            let mut lights = Vec::new();
            i.lights(i.start_ms + 1.0, &mut lights);
            lights.first().copied()
        })
        .expect("the base's blast is lit");
    assert!((light.colour - glam::Vec3::new(2.0, 1.0, 0.0)).length() < 0.01, "{}", light.colour);
    assert!((light.range - 6.0 * 5.5 * radius).abs() < 0.5, "{} m", light.range);
    play.tick(tick, [0.0; 2]);
    assert!([0, 2, 3].iter().all(|&n| life(&play).nodes[n].hidden()), "{:?}", life(&play).nodes);
    assert!(play.ground.solids[t].faces.is_empty(), "nothing left to collide with");
    assert!(!play.units[t].deleted);
    for _ in 0..185 {
        play.tick(tick, [0.0; 2]);
    }
    assert!(play.units[t].deleted && play.killed.contains(&1));
}

#[test]
#[ignore = "needs the game install"]
fn a_small_bunker_taken_by_the_player_turns_its_flamers_on_an_enemy_holds_them_close_in_and_a_neutral_one_does_not()
 {
    let (mut play, _) = mission_03_play();
    // The engine's departure: a building holds its fire below its turret's reach.
    play.building_fire_floor = true;
    let (bunker, _) = play.emplacements[0];
    assert_eq!(play.units[bunker].clan, Some(2), "the Small Bunker starts neutral");
    assert_eq!(play.emplacements[0].1.guns.len(), 2, "two HFTB");
    let lowest = play.emplacements[0].1.lowest_sight().expect("a pitch channel");
    assert!((lowest.to_degrees() + 15.0).abs() < 0.1, "its sight looks down to 15°: {}", lowest.to_degrees());
    // An enemy flyer, shut down, held 5 m over the ground east of the bunker. The flame's frame
    // flags carry 8, so its distance scores 1 wherever the target stands (docs/29, "How the AI
    // fires").
    let flyer = play.robots.iter().position(|(t, _)| play.units[*t].logical_id == 3).unwrap();
    let flyer_target = play.robots[flyer].0;
    let base = play.battle.combat.targets[bunker].position;
    let hold = |p: &mut parkan_world::play::Play, off: f32, fired: &mut usize, aimed: &mut bool| {
        let at = base + glam::Vec3::new(off, 0.0, 0.0);
        let ground = p.ground.below(at.x, at.y, 1.0e5).map_or(at.z, |h| h.point.z);
        p.robots[flyer].1.walker.put(at.with_z(ground + 5.0));
        *fired += p.battle.combat.rounds.iter().filter(|r| r.owner == Some(bunker)).count();
        *aimed |= p.emplacements[0].1.fire_target == Some(flyer_target);
    };
    let (mut fired, mut aimed) = (0, false);
    play_for(&mut play, 6.0, |p| hold(p, 80.0, &mut fired, &mut aimed));
    assert_eq!(fired, 0, "a neutral clan's bunker runs no fire control");
    assert_eq!(play.emplacements[0].1.fire_target, None);
    assert!(!aimed);

    // Taken, as its pod's capture changes its clan (docs/27), it aims. At its door, 20 m out and
    // below the lowest its sight looks, it holds its fire. The flyer is there before the capture:
    // a turret within 16° of yaw and 4° of pitch has all its θ, and at 80 m it would fire at once.
    play_for(&mut play, 0.1, |p| hold(p, 20.0, &mut fired, &mut aimed));
    play.units[bunker].clan = Some(play.player_clan);
    play_for(&mut play, 6.0, |p| hold(p, 20.0, &mut fired, &mut aimed));
    assert!(aimed, "it traces the flyer at its door");
    assert_eq!(fired, 0, "and holds its fire on it");
    // 80 m out it fires.
    aimed = false;
    play_for(&mut play, 6.0, |p| hold(p, 80.0, &mut fired, &mut aimed));
    assert!(fired > 0, "the player's bunker fires at the enemy");
    assert!(aimed, "on the flyer");
}

/// A bunker's guns are its AI's throughout command mode (docs/40, "Between command views"):
/// every object made is sent the Wizard's AI mode (`World3D.dll:0x1000a064`), mode 0 → 4 sends
/// the bunker nothing, and the pair 4 → 4 and 4 → 2 send the bunker left -- its guns' word
/// to the AI and message (6, 7, 0) -- only says so again. Only a tower entered for manual
/// control (mode 6) is handed to the player. So the Small Bunker fires on the enemy while it is
/// the command view's building, while a unit is driven from it, and after it is left.
#[test]
#[ignore = "needs the game install"]
fn a_small_bunker_fires_on_its_own_while_it_is_the_command_views_building_and_after_it_is_left() {
    let (mut play, m) = mission_03_play();
    play.building_fire_floor = true;
    let (bunker, _) = play.emplacements[0];
    play.units[bunker].clan = Some(play.player_clan);
    let flyer = play.robots.iter().position(|(t, _)| play.units[*t].logical_id == 3).unwrap();
    let flyer_target = play.robots[flyer].0;
    let base = play.battle.combat.targets[bunker].position;
    // The enemy's flyer held 5 m up, 80 m east of the bunker, and made too tough to fall, so
    // the flamers have a target all along.
    for part in &mut play.battle.combat.targets[flyer_target].parts {
        for node in part.life.iter_mut().flat_map(|l| l.nodes.iter_mut()) {
            node.max *= 1.0e6;
            node.life = node.max;
        }
    }
    let rounds = |p: &mut parkan_world::play::Play, seconds: f32| {
        let mut ids = std::collections::BTreeSet::new();
        play_for(p, seconds, |p| {
            let at = base + glam::Vec3::new(80.0, 0.0, 0.0);
            let ground = p.ground.below(at.x, at.y, 1.0e5).map_or(at.z, |h| h.point.z);
            p.robots[flyer].1.walker.put(at.with_z(ground + 5.0));
            ids.extend(p.battle.combat.rounds.iter().filter(|r| r.owner == Some(bunker)).map(|r| r.id));
        });
        assert!(p.battle.combat.targets[flyer_target].alive, "the flyer stands");
        ids.len()
    };
    play.enter_command(bunker);
    assert_eq!(play.mode(), parkan_world::play::Mode::Command(bunker));
    assert!(rounds(&mut play, 6.0) > 0, "the command view's own bunker fires on the enemy");
    // A warbot taken over from the bunker's view (4 → 2).
    let project = play.factories[0].projects[0].clone();
    let at = glam::Vec3::new(1700.0, 300.0, 0.0);
    let at = at.with_z(play.ground.below(at.x, at.y, 1.0e4).map_or(0.0, |h| h.point.z) + 1.0);
    let bot = play.spawn(&project, play.player_clan, at, 0.0).unwrap();
    play.tick(1000.0 / 60.0, [0.0; 2]);
    assert!(play.telepresence(bot, 0));
    assert!(rounds(&mut play, 6.0) > 0, "the bunker left for telepresence fires on its own");
    // Back to the view (2 → 4), and out of command mode (4 → 0).
    assert!(play.roll_back());
    assert!(play.roll_back());
    assert_eq!(play.mode(), parkan_world::play::Mode::OnFoot);
    assert!(rounds(&mut play, 6.0) > 0, "and after command mode is left");
    let _ = m;
}

/// The bar a building's guns must pass, and what the Small Bunker's flamers score on a flyer
/// hovering where a flyer's walk points are, 15 m over the ground (docs/29, "How the AI fires").
/// A building takes 0.85, its Type carrying the building bit; it takes no self-task, so it is
/// never in free fire and the bar is what it fires by. Its flame (`bf_f_01`, frame flags 12)
/// scores 1 at any distance and however the flyer moves, both being only for a round without bit
/// 8 or `0x10`. So once its turret has settled on the flyer both aim factors are 1, the score
/// passes the bar, and it fires on a hovering flyer as on one near its own ground level.
#[test]
#[ignore = "needs the game install"]
fn a_small_bunkers_flamers_pass_a_buildings_bar_on_a_flyer_hovering_15_m_up() {
    use parkan_sim::behaviour::{FIRE_BAR_HIGH, Task, distance_score, fire_bar};
    use std::collections::BTreeSet;

    let (mut play, _) = mission_03_play();
    let (bunker, _) = play.emplacements[0];
    let type_word = play.units[bunker].type_word;
    assert_eq!(type_word, 0x8001_0000, "the Small Bunker");
    // How far up and down its sight looks, at the two ends of its pitch channel.
    let robot = &mut play.emplacements[0].1;
    let pitch = robot.rig.pitch.expect("a pitch channel");
    let reach: Vec<f32> = [0.0, 1.0]
        .into_iter()
        .map(|v| {
            robot.rig.values[pitch] = v;
            let (_, d) = robot.sight().expect("a sight");
            d.z.atan2(d.truncate().length()).to_degrees()
        })
        .collect();
    let highest = reach.iter().copied().fold(f32::MIN, f32::max);
    eprintln!("its sight looks from {:.1} to {:.1} deg", reach[0], reach[1]);
    let robot = &play.emplacements[0].1;
    let bar = fire_bar(robot.flyer, robot.walker.limits.top_speed[1], type_word);
    assert_eq!(bar, FIRE_BAR_HIGH, "a building's bar is 0.85");
    // Its flamers' round carries bit 8, and scores 1 whatever the distance and the crossing.
    assert_eq!(robot.guns.len(), 2);
    for g in &robot.guns {
        assert_eq!(g.round_flags & 8, 8, "the flame's frame flags: {}", g.round_flags);
        assert_eq!(distance_score(80.0, 15.0, g.round_speed, g.round_flags, 5.0), 1.0);
        assert_eq!(distance_score(300.0, 60.0, g.round_speed, g.round_flags, 5.0), 1.0);
    }

    // The enemy's flyer held `up` m over the ground `off` m east of the player's bunker for 6 s:
    // the flamers' rounds, by id, whether the bunker traces the flyer, and how far over its
    // sight the flyer stands.
    let hover = |off: f32, up: f32| {
        let (mut play, _) = mission_03_play();
        play.units[bunker].clan = Some(play.player_clan);
        let flyer = play.robots.iter().position(|(t, _)| play.units[*t].logical_id == 3).unwrap();
        let flyer_target = play.robots[flyer].0;
        assert!(play.robots[flyer].1.flyer, "the enemy's unit 3 flies");
        let base = play.battle.combat.targets[bunker].position;
        let (mut rounds, mut aimed, mut rise) = (BTreeSet::new(), false, f32::NAN);
        play_for(&mut play, 6.0, |p| {
            let at = base + glam::Vec3::new(off, 0.0, 0.0);
            let ground = p.ground.below(at.x, at.y, 1.0e5).map_or(at.z, |h| h.point.z);
            p.robots[flyer].1.walker.put(at.with_z(ground + up));
            rounds.extend(p.battle.combat.rounds.iter().filter(|r| r.owner == Some(bunker)).map(|r| r.id));
            aimed |= p.emplacements[0].1.fire_target == Some(flyer_target);
            if let Some((origin, _)) = p.emplacements[0].1.sight() {
                let d = p.robots[flyer].1.walker.body.position - origin;
                rise = d.z.atan2(d.truncate().length()).to_degrees();
            }
            let task = p.emplacements[0].1.behaviour.task();
            assert!(!matches!(task, Task::Attack { .. } | Task::Search { .. } | Task::Go { .. }), "{task:?}");
        });
        (rounds.len(), aimed, rise)
    };
    for (off, up) in [(80.0, 15.0), (40.0, 15.0), (80.0, 40.0)] {
        let (rounds, aimed, rise) = hover(off, up);
        eprintln!("{off} m out, {up} m up: {rise:.1} deg over the sight, traced {aimed}, {rounds} rounds");
        assert!(rise > 0.0 && rise < highest, "{off} m out the flyer is {rise:.1}° over the sight");
        assert!(aimed, "{off} m out it traces the flyer");
        assert!(rounds > 0, "{off} m out and {rise:.1}° up, its flamers fire on the flyer");
    }
}

/// Outflanking Maneuver's units wear the armour fitted into their chassis's slot, and every hit on
/// any node of theirs passes through it (docs/26, "Armour"): the hero and the enemy's `12wel2`
/// warbots `i_arm_l_02`, the helicopters `i_arm_t_df`, the tower `i_arm_b_05`. A laser bolt of 250
/// takes 165 off a `12wel2`'s hull of 224, so it stands after one bolt where it fell to one before.
#[test]
#[ignore = "needs the game install"]
fn c01_m03s_units_wear_their_fitted_armour_on_every_node_and_it_cuts_a_laser_bolt_by_a_third() {
    use parkan_formats::mission;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C01_MISSION_03).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.03").unwrap();
    let mut play = parkan_world::play::Play::load(&game, &m).unwrap().expect("a hero");

    let near = |a: Option<(f32, f32)>, b: (f32, f32)| {
        a.is_some_and(|a| (a.0 - b.0).abs() < 1e-5 && (a.1 - b.1).abs() < 1e-7)
    };
    let light = (0.62362, 0.00014);
    assert!(play.hero_lives().all(|l| near(l.armour, light)), "the hero's i_arm_l_02 on every part");
    let of = |path: &str| {
        let placed = &play.battle.placed;
        (0..placed.len())
            .filter(|&t| m.objects[placed[t].object].path.eq_ignore_ascii_case(path))
            .collect::<Vec<_>>()
    };
    for (path, armour) in [
        ("UNITS\\UNITS\\BATTLE\\12wel2.dat", light),
        ("UNITS\\UNITS\\BATTLE\\12hel1.dat", (0.85425, 0.00008)),
        ("UNITS\\UNITS\\BATTLE\\12tower.dat", (0.21893, 0.00028)),
    ] {
        let targets = of(path);
        assert!(!targets.is_empty(), "{path} is placed");
        for t in targets {
            let lives: Vec<_> =
                play.battle.combat.targets[t].parts.iter().filter_map(|p| p.life.as_ref()).collect();
            assert!(
                lives.len() > 1 && lives.iter().all(|l| near(l.armour, armour)),
                "{path}: {:?}",
                lives[0].armour
            );
        }
    }

    // An enemy `12wel2`'s hull: 320 hit points at MEDIUM's level ratio of 0.7.
    let wel = *of("UNITS\\UNITS\\BATTLE\\12wel2.dat")
        .iter()
        .find(|&&t| m.objects[play.battle.placed[t].object].clan_id() == Some(1))
        .expect("an enemy 12wel2");
    let hull = play.battle.combat.targets[wel].parts[0].life.as_mut().unwrap();
    assert!((hull.nodes[0].max - 224.0).abs() < 0.01);
    let bolt = play
        .battle
        .combat
        .kinds
        .iter()
        .find(|k| k.name.eq_ignore_ascii_case("bl_h_01"))
        .map(|k| k.hit_points + k.hit.as_ref().unwrap().damage);
    assert_eq!(bolt, Some(250.0), "the hero's laser bolt");
    assert!(!hull.hit(0, 250.0), "one bolt leaves the hull standing");
    assert!(
        (hull.nodes[0].life - (224.0 - (0.62362 * 250.0 + 0.00014 * 250.0 * 250.0))).abs() < 0.05,
        "{}",
        hull.nodes[0].life
    );
    assert!(hull.hit(0, 250.0), "and a second destroys it");
}

/// A turret shot off takes what hangs on it: in the game's one merged model a gun part's node 0
/// is the turret's socket, so the walk from the turret's main node down destroys the socket and
/// the gun's nodes below it (docs/26, "Children go with their parent"), and a gun whose node has
/// no life starts no stroke (`Control.dll:0x10029cc3`), nor a radar a scan. Outflanking
/// Maneuver's first `12tower`, firing on the hero from 150 m, falls silent once its turret goes;
/// an enemy `12wel2` shot through one gun keeps firing the other two.
#[test]
#[ignore = "needs the game install"]
fn c01_m03s_tower_whose_turret_is_shot_off_loses_its_gun_and_radar_and_fires_no_more() {
    let mut play = campaign_play(gamedir::C01_MISSION_03);
    let tower = play.units.iter().position(|u| u.logical_id == 23).expect("the first 12tower");
    let e = play.robots.iter().position(|(t, _)| *t == tower).expect("the tower is a robot");
    // The rounds the tower has in the air, by id.
    let rounds = |play: &parkan_world::play::Play| -> Vec<u64> {
        play.battle.combat.rounds.iter().filter(|r| r.owner == Some(tower)).map(|r| r.id).collect()
    };
    assert!(play.stand_facing(tower, 150.0, 0.0));
    let mut seen = std::collections::HashSet::new();
    for _ in 0..(5 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        seen.extend(rounds(&play));
    }
    assert!(!seen.is_empty(), "the tower fires on the hero");

    // The turret's main node `TTur` destroyed where it stands.
    let robot = &play.robots[e].1;
    let turret = robot.turret_part;
    let gun_part = robot.gun_parts.iter().flatten().next().expect("the tower's gun is a part").part;
    assert_eq!(play.battle.combat.targets[tower].parts[gun_part].host, Some((turret, 5)), "on `Base_gun`");
    assert!(robot.radar_node.is_some_and(|(p, _)| p == turret), "{:?}", robot.radar_node);
    play.battle.combat.targets[tower].parts[turret].life.as_mut().unwrap().lose(1, 1.0e9);
    // A stroke under way may still send its round in the first frames.
    for _ in 0..30 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        seen.extend(rounds(&play));
    }
    let mut after = Vec::new();
    for _ in 0..(8 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        after.extend(rounds(&play).into_iter().filter(|id| !seen.contains(id)));
    }
    let target = &play.battle.combat.targets[tower];
    assert!(target.alive, "the tower's base stands");
    let gun = target.parts[gun_part].life.as_ref().unwrap();
    assert!(
        gun.nodes.iter().all(|n| n.destroyed && n.hidden()),
        "the gun goes with its socket: {:?}",
        gun.nodes
    );
    let robot = &play.robots[e].1;
    assert!(robot.guns.iter().all(|g| g.broken) && robot.radar.broken);
    assert!(after.is_empty(), "and the tower fires no more: {after:?}");

    // An enemy `12wel2` with one gun part shot through: that gun is broken, the others are not.
    let mut play = campaign_play(gamedir::C01_MISSION_03);
    let (r, (wel, robot)) = play
        .robots
        .iter()
        .enumerate()
        .find(|(_, (t, robot))| {
            robot.gun_parts.iter().flatten().count() == 3 && play.units[*t].clan == Some(1)
        })
        .map(|(r, (t, robot))| (r, (*t, robot)))
        .expect("an enemy warbot with three gun parts");
    let shot = robot.gun_parts.iter().flatten().next().unwrap().part;
    play.battle.combat.targets[wel].parts[shot].life.as_mut().unwrap().lose(1, 1.0e9);
    for _ in 0..3 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let robot = &play.robots[r].1;
    let broken: Vec<bool> = robot
        .gun_parts
        .iter()
        .zip(&robot.guns)
        .filter_map(|(p, g)| p.as_ref().map(|p| (p.part == shot) == g.broken))
        .collect();
    assert!(broken.iter().all(|&b| b), "only the gun shot through is broken: {broken:?}");
    assert!(!robot.radar.broken);
}

/// Ballen's Crossing: the hero boards the neutral HQ, whose two `LWML2M` winged missiles
/// (round `bm_m_04`: range 700, a seeker of 500 reach, a 0.7 rad cone and a 7 s lock) are the
/// only guns that reach the enemy towers on the hill. The target list is the driven unit's,
/// and its target goes to the driven unit's guns (`iron3d.dll:0x10091a80`): from 380 m, looking
/// at a tower, the missiles lock on and fire, where they kept reporting out of range because
/// the hero's own guns took the target. They steer at the centre of the own sphere of the node
/// the player's target is handed with, node 0 (`iron3d.dll:0x10091b0e`,
/// `Control.dll:0x100248b6`) -- the tower's chassis's root, a sphere of 3.21 about its origin and
/// 3.89 m under its node sphere's centre -- and bring it down.
#[test]
#[ignore = "needs the game install"]
fn c02_m02s_hq_driven_by_the_hero_locks_its_winged_missiles_on_a_tower_and_brings_it_down() {
    use parkan_formats::controls::CMD_JAMES_SELECT_TARGET;
    use parkan_sim::guns::GATE_CLEAR;
    use parkan_world::play::Play;

    let mut play = campaign_play(gamedir::C02_MISSION_02);
    let tick = 1000.0 / 60.0;
    let hq = play.units.iter().position(|u| u.logical_id == 11).expect("the HQ");
    let tower = play.units.iter().position(|u| u.logical_id == 20).expect("a tower");
    stand_facing(&mut play, hq, 12.0, 0.0);
    play.tick(tick, [0.0; 2]);
    for _ in 0..=play.targets.listed.len() {
        if play.targets.current == Some(hq) {
            break;
        }
        play.targets.select_next();
    }
    assert_eq!(play.targets.current, Some(hq));
    press_enter(&mut play);
    assert!(play.driving.as_ref().is_some_and(|d| d.target == hq), "aboard the HQ");

    // The HQ 380 m north-east of the tower on the high ground, facing it: inside its own radar's
    // 400 and its missiles' 500, outside both towers' radar's 350, and with nothing of the hill
    // between it and the tower's middle. Toward the tower from the HQ's own start the hill's
    // crest hides it: a winged missile flies straight at its target, and meets the crest.
    let aim = play.battle.combat.targets[tower].aim;
    // The player's target is handed with node 0, whose own sphere the gate measures to and
    // the seeker steers at.
    let (steered_at, radius) = play.battle.combat.targets[tower].slot_sphere((0, 0)).unwrap();
    let origin = play.battle.combat.targets[tower].position;
    eprintln!(
        "the tower's node 0's own sphere, radius {radius:.2}: {:.2} m over its origin and {:.2} m \
         under its node sphere's centre",
        steered_at.z - origin.z,
        aim.z - steered_at.z
    );
    let way = -glam::Vec2::new(30f32.to_radians().cos(), 30f32.to_radians().sin());
    {
        let Play { robots, ground, .. } = &mut play;
        let robot = &mut robots.iter_mut().find(|(t, _)| *t == hq).unwrap().1;
        robot.walker.body.yaw = (-way.x).atan2(way.y);
        put(&mut robot.walker, ground, (aim.truncate() - way * 380.0).extend(aim.z + 150.0));
    }
    for _ in 0..30 {
        play.tick(tick, [0.0; 2]);
    }
    // Tab, as the player picks it.
    for _ in 0..=play.targets.listed.len() {
        if play.targets.current == Some(tower) {
            break;
        }
        let eye = play.eye();
        let view = parkan_world::play::View {
            eye: eye.position,
            look: eye.forward,
            view_proj: glam::Mat4::IDENTITY,
            shift: false,
        };
        play.command(CMD_JAMES_SELECT_TARGET, &view);
    }
    assert_eq!(play.targets.current, Some(tower), "the tower is on the HQ's radar");
    let reports = |play: &Play| play.driven().guns.iter().map(|g| g.report).collect::<Vec<_>>();
    for _ in 0..60 {
        play.tick(tick, [0.0; 2]);
    }
    let at = play.driven().walker.body.position;
    assert!((at.truncate().distance(aim.truncate()) - 380.0).abs() < 5.0, "{at}");
    assert!(play.driven().guns.iter().all(|g| g.target == Some(tower)), "the HQ's missiles take the target");
    assert_eq!(reports(&play), vec![GATE_CLEAR; 2], "in range and on the barrel, locking");
    assert!(play.hero.guns.iter().all(|g| g.target != Some(tower)), "not the hero's own guns");

    // Held on it, the lock runs out and the button sends the missiles off at it.
    let selected: Vec<usize> =
        (0..play.driven().guns.len()).filter(|&i| play.driven().guns[i].selected).collect();
    assert!(!selected.is_empty(), "a missile rack is selected");
    for _ in 0..(8 * 60) {
        play.tick(tick, [0.0; 2]);
    }
    let before: Vec<i32> = play.driven().guns.iter().map(|g| g.rounds).collect();
    let life = |play: &Play| {
        play.battle.combat.targets[tower]
            .parts
            .iter()
            .filter_map(|p| p.life.as_ref())
            .map(|l| l.total())
            .sum::<f32>()
    };
    let whole = life(&play);
    play.driving.as_mut().unwrap().pilot.fire = true;
    let mut fired = false;
    for _ in 0..(3 * 60) {
        play.tick(tick, [0.0; 2]);
        fired |= play.battle.combat.rounds.iter().any(|r| r.target == Some(tower));
    }
    play.driving.as_mut().unwrap().pilot.fire = false;
    let after: Vec<i32> = play.driven().guns.iter().map(|g| g.rounds).collect();
    assert!(
        fired && after.iter().sum::<i32>() < before.iter().sum::<i32>(),
        "a missile leaves for the tower: {before:?} -> {after:?}"
    );
    // They fly the 380 m in under 9 s, and each does 60,000 where the tower holds 16,452.
    for _ in 0..(15 * 60) {
        play.tick(tick, [0.0; 2]);
    }
    assert!(!play.battle.combat.targets[tower].alive, "the tower falls: {whole} -> {}", life(&play));
}

/// A tree and a stone are agents like any other: their `STAT` record names a `.ndp` and a
/// `.ctl`, the agent loader gives them a control system and so a life system, and the
/// control tick rescales every node's life by the placement scale's three factors
/// multiplied (docs/26, "Vegetation and rock carry node life").
#[test]
#[ignore = "needs the game install"]
fn mission_01s_trees_and_stones_carry_node_life_at_their_placement_scale_cubed() {
    use parkan_formats::mission::{KIND_ROCK, KIND_VEGETATION};
    use parkan_sim::combat::Event;

    let (mut play, m) = mission_01_play();
    let tick = 1000.0 / 60.0;
    let target_of = |object: usize| play.battle.placed.iter().position(|p| p.object == object).unwrap();
    let maxima = |t: usize| {
        play.battle.combat.targets[t].parts[0]
            .life
            .as_ref()
            .map(|l| l.nodes.iter().map(|n| n.max).collect::<Vec<_>>())
    };

    let scenery: Vec<usize> =
        (0..m.objects.len()).filter(|&i| matches!(m.objects[i].kind, KIND_VEGETATION | KIND_ROCK)).collect();
    assert_eq!(scenery.len(), 22, "Mission 01 places 11 s_tree_04, 5 s_tree_29 and 6 stones");
    assert!(scenery.iter().all(|&i| maxima(target_of(i)).is_some()), "every one of them has life");

    // `s_stone_07` is one node of 500,000; object 3 stands at scale 20, so 8,000 times it.
    let stone = target_of(3);
    assert_eq!(m.objects[3].placed_scale(), 20.0);
    assert_eq!(maxima(stone), Some(vec![500_000.0 * 8_000.0]));
    // `s_tree_04` is a trunk of 3,000 and ten leaves of 1; object 15 stands at scale 3.
    let tree = target_of(15);
    assert_eq!(m.objects[15].placed_scale(), 3.0);
    assert_eq!(maxima(tree), Some([81_000.0].into_iter().chain([27.0; 10]).collect::<Vec<_>>()));
    // `s_tree_29` stands at 1: three nodes of 28,000, untouched by a scale.
    assert_eq!(maxima(target_of(25)), Some(vec![28_000.0; 3]));

    // Its controller's +92 is 5,000 ms on 79 of the 81 scenery records, and it is agent
    // kind 10, not a building: node 0's death kills it and it is deleted five seconds on.
    assert_eq!(play.battle.placed[tree].death_ms, 5000.0);
    play.battle.combat.targets[tree].parts[0].life.as_mut().unwrap().hit(0, 81_000.0);
    let events = play.tick(tick, [0.0; 2]);
    assert!(events.iter().any(|e| matches!(e, Event::Killed { target } if *target == tree)));
    assert!(!play.battle.combat.targets[tree].alive && play.ground.solids[tree].faces.is_empty());
    for _ in 0..(6 * 60) {
        play.tick(tick, [0.0; 2]);
    }
    assert!(play.units[tree].deleted && play.killed.contains(&15), "the felled tree is removed");
}

/// A **building** answers for a strike's material exactly as a unit does: its agent
/// forwards every interface query but `0x15` to the `CBuilding` that aggregates it
/// (`AniMesh.dll:0x10001320`), and `CBuilding` answers only ids 0, 6, `0x11`, `0x17` and
/// `0x18` itself and hands the rest -- `0xd`, the material manager, among them -- back to
/// the agent's own table (`Terrain.dll:0x10057c20`, `0x10057cf6`). So a round that strikes
/// a bridge picks the slot of the struck batch's material class, not slot 0.
///
/// *Measured* over `fortif.rlb`: 898 of its 34 building models' 1034 wear materials are
/// class 5, so a strike on a building is the same sparks-on-metal a strike on a bot is
/// (docs/11-effects.md, "What an explosion plays").
#[test]
#[ignore = "needs the game install"]
fn a_strike_on_mission_01s_bridge_plays_the_machine_surface_a_strike_on_a_unit_does() {
    use glam::Vec3;
    use parkan_formats::mission::KIND_BUILDING;

    let (play, _) = mission_01_play();
    let buildings: Vec<usize> = (0..play.battle.combat.targets.len())
        .filter(|&t| play.battle.placed.get(t).is_some_and(|p| p.kind == KIND_BUILDING))
        .collect();
    assert_eq!(buildings.len(), 2, "Mission 01 places the two halves of a bridge");

    // Drop a ray on each part from 300 m up: what it strikes names a wear entry, and the
    // material that entry names carries the class the `.exp` slot is picked by.
    let mut classes = Vec::new();
    for t in buildings {
        let centre = play.battle.combat.targets[t].centre;
        for (part, p) in play.battle.combat.targets[t].parts.iter().enumerate() {
            let Some(wear) = play.battle.placed.get(t).and_then(|p| p.wears.get(part)) else { continue };
            for step in 0..24 {
                let k = step as f32 / 24.0;
                let over = centre + Vec3::new((k * 19.0).sin() * 6.0, (k * 23.0).cos() * 6.0, 300.0);
                let under = Vec3::new(over.x, over.y, centre.z - 300.0);
                if parkan_world::play::struck_wear(p, wear, over, under).is_some() {
                    // The query a strike makes, which no longer turns a building away.
                    classes.push(play.class_struck_by(t, part, over, under));
                }
            }
        }
    }
    assert!(!classes.is_empty(), "some ray goes through the bridge");
    assert!(
        classes.iter().all(|c| *c == Some(5)),
        "every strike on the bridge is the machine surface: {classes:?}"
    );
}

#[test]
#[ignore = "needs the game install"]
fn god_mode_makes_the_hero_two_and_a_half_times_as_fast_ten_times_as_tough_and_its_rounds_ten_times_as_strong()
 {
    use parkan_formats::mission;
    use parkan_world::play::{GOD_DAMAGE, GOD_LIFE, GOD_SPEED, Play};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    // Three seconds with W held, across the ground.
    let walked = |god: bool| {
        let mut play = Play::load(&game, &m).unwrap().unwrap();
        if god {
            play.god_mode();
        }
        let from = play.hero.walker.body.position;
        play.hero.key("SCAN_W", true);
        for _ in 0..180 {
            play.tick(1000.0 / 60.0, [0.0; 2]);
        }
        (play.hero.walker.body.position - from).truncate().length()
    };
    let (plain, god) = (walked(false), walked(true));
    assert!(plain > 20.0, "{plain}");
    assert!((god / plain - GOD_SPEED).abs() < 0.2, "{plain} then {god}");

    let mut play = Play::load(&game, &m).unwrap().expect("Mission 01 has a hero");
    let full = |play: &Play| -> f32 { play.hero_lives().map(|l| l.total()).sum() };
    let before = full(&play);
    play.god_mode();
    play.god_mode();
    assert!((full(&play) - before * GOD_LIFE).abs() < 1e-3 * before, "once, however often it is asked");
    // The hero's rounds, which carry no owner, leave at ten times the ratio.
    let mut ratios = Vec::new();
    play.hero.key("SCAN_LMOUSE", true);
    for _ in 0..120 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        ratios.extend(play.battle.combat.rounds.iter().filter(|r| r.owner.is_none()).map(|r| r.ratio));
    }
    assert!(!ratios.is_empty(), "the hero fires");
    assert!(ratios.iter().all(|&r| r == GOD_DAMAGE), "{ratios:?}");
}

/// The four rounds of more than one node, and what their others are (docs/26, "What a blast
/// reaches"): `ba_b_04` and `ba_b_05` a body and six parts under a root of 10 hit points, each
/// part a blast of 10; the winged missiles `bm_b_04` and `bm_m_04` three wings on node 0, each of
/// 5,000 and a blast of 20,000 or 10,000 in 60 or 45 m, the walk from node 0 setting them off a
/// step after it. So a winged missile deals four blasts, the 100,000 and 60,000 the stat panel
/// sums (docs/29). A round of one node takes a blast by its header's sphere, which is that node's
/// slot sphere on all 63 of them; on the hero's missile it is the 0.121 m one.
#[test]
#[ignore = "needs the game install"]
fn the_winged_missiles_and_two_shells_go_off_node_by_node_and_a_one_node_round_by_its_header_sphere() {
    let (mut play, _) = mission_01_play();
    let mut kind = |name: &str| {
        let k = play.battle.round_kind(&mut play.assembly, name).unwrap_or_else(|| panic!("{name}"));
        play.battle.combat.kinds[k].clone()
    };
    for (name, others, body) in [("ba_b_04", 7, 690.0), ("ba_b_05", 7, 890.0)] {
        let k = kind(name);
        assert_eq!(k.nodes.len(), others, "{name}");
        assert_eq!(k.hit_points, 10.0, "{name}'s root");
        assert_eq!(k.nodes[0].hit_points, body, "{name}'s body");
        assert!(k.nodes[1..].iter().all(|n| n.hit_points == 10.0), "{name}'s parts");
        assert!(k.nodes.iter().all(|n| n.blast.as_ref().is_some_and(|e| e.damage == 10.0)), "{name}");
        assert!((k.node_sphere.1 - 0.0583).abs() < 1e-3, "{name}'s root's own sphere: {:?}", k.node_sphere);
        // The body hangs on the root and the parts on the body, each with a sphere of its own
        // that a blast takes it by.
        let parents: Vec<usize> = k.nodes.iter().map(|n| n.parent).collect();
        assert_eq!(parents, vec![0, 1, 1, 1, 1, 1, 1], "{name}");
        assert!(k.nodes.iter().all(|n| n.radius > 0.0), "{name}");
    }
    for (name, damage, radius) in [("bm_b_04", 20_000.0, 60.0), ("bm_m_04", 10_000.0, 45.0)] {
        let k = kind(name);
        assert_eq!(k.nodes.len(), 3, "{name}'s wings");
        let blasts: Vec<(f32, f32, f32)> = std::iter::once((k.hit_points, k.hit.as_ref().unwrap()))
            .chain(k.nodes.iter().map(|n| (n.hit_points, n.blast.as_ref().unwrap())))
            .map(|(hp, e)| (hp, e.damage, e.radius))
            .collect();
        assert_eq!(blasts, vec![(5000.0, damage, radius); 4], "{name}");
        let total: f32 = blasts.iter().map(|(hp, d, _)| hp + d).sum();
        assert_eq!(total, 4.0 * (damage + 5000.0), "{name}: the stat panel's figure");
        assert!(k.nodes.iter().all(|n| n.centre.length() > 0.05), "{name}'s wings stand off its centre");
        assert!(k.nodes.iter().all(|n| n.parent == 0 && n.radius > 0.0), "{name}'s wings hang on node 0");
    }
    let hero_missile = kind("bm_h_01");
    assert!(hero_missile.nodes.is_empty());
    assert!((hero_missile.node_sphere.1 - hero_missile.radius).abs() < 1e-6);
}

/// A bot's laser is heard as it fires (docs/29, "What a shot plays"): the 14 lasers, 4 tasers and
/// 5 flame throwers hang their one sound on a node of the gun (action 3), where the cannons hang
/// theirs on its control points (action 4). Mission 04's helicopter carries two Tiny Lasers, each
/// shot of which starts `gun_las_01_sfx`. *Seen*: that sound is in the let's play's Part 4 76
/// times, and in none of the recordings as a mission starts.
#[test]
#[ignore = "needs the game install"]
fn a_bots_laser_sounds_with_each_shot_and_not_as_the_mission_starts() {
    let (mut play, m, hq) = mission_04_aboard_the_hq();
    let heli = object_target(&play, &m, "tut4_f1.dat");
    press_enter(&mut play);
    assert_eq!(play.mode(), parkan_world::play::Mode::HqCommand(hq));
    let lasers = |play: &parkan_world::play::Play| {
        play.cues.iter().filter(|c| c.sound.to_ascii_lowercase().starts_with("gun_las")).count()
    };
    command_frames(&mut play, 3 * 60, |_| {});
    assert_eq!(lasers(&play), 0, "nothing has fired yet");
    // Taken over and fired by the button, as the player does.
    assert!(play.telepresence(heli, 0));
    command_frames(&mut play, 60, |_| {});
    play.cues.clear();
    play.key("SCAN_LMOUSE", true);
    let mut shots = 0;
    for _ in 0..(4 * 60) {
        play.update_input();
        for e in play.tick(1000.0 / 60.0, [0.0; 2]) {
            shots += usize::from(matches!(e, parkan_sim::combat::Event::Ended { .. }));
        }
    }
    play.key("SCAN_LMOUSE", false);
    let heard = lasers(&play);
    // Two guns at 1.43 shots a second, less what the battery will not bear.
    assert!(shots >= 6, "its guns fire at the button: {shots} shots");
    // Each shot sounds twice, 0.38 s apart: the effect is folded (header flag 0x20), so its time
    // passes the trigger going up, and at its crest of exactly 1 is taken as 0 and passes it again.
    // *Seen*: 21 such pairs, 0.37 to 0.40 s apart, in the let's play's Parts 2 and 4.
    assert!((2 * shots - 2..=2 * shots).contains(&heard), "{heard} heard of {shots} shots");
    let at = play.battle.combat.targets[heli].position;
    let far = play.cues.iter().filter(|c| c.sound.starts_with("gun_las")).map(|c| c.position.distance(at));
    assert!(far.fold(0.0, f32::max) < 6.0, "from the gun itself");
}

/// A round's node a blast knocked off stays drawn once node 0 has gone off, riding with the
/// round at its own pose (docs/26, "What a blast reaches"). The walk from node 0 leaves a flying
/// node as it is (`Control.dll:0x100111ae`), the mesh draw skips a node on its own flag 1 alone
/// (`AniMesh.dll:0x10014e57`, `0x100150a2`), and the pose walk carries every node with its
/// parent whenever the round moves (`0x10009153`-`0x1000925a`). C03 Mission 02's raider fires the
/// winged SSM `bm_m_04`, node 0 and three wings.
#[test]
#[ignore = "needs the game install"]
fn a_blown_rounds_knocked_off_wing_is_drawn_riding_on_with_it_and_nothing_else_of_it() {
    use glam::{Mat4, Vec3};
    use parkan_world::models::Objects;
    use parkan_world::textures::TextureStore;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut play = campaign_play(gamedir::C03_MISSION_02);
    let ssm = play.battle.combat.kinds.iter().position(|k| k.name.eq_ignore_ascii_case("bm_m_04"));
    let ssm = ssm.expect("the winged SSM is loaded with the raider's guns");
    assert_eq!(play.battle.combat.kinds[ssm].nodes.len(), 3, "three wings");
    let mut store = TextureStore::open(&game).unwrap();
    let mut objects = Objects { models: Vec::new(), instances: Vec::new(), placed: Vec::new() };
    play.draw_rounds(&mut store, &mut objects).unwrap();
    let pools = &play.battle.node_pools[ssm];
    assert_eq!(pools.iter().map(|p| p.node).collect::<Vec<_>>(), vec![1, 2, 3], "a pool a wing");

    let at = play.battle.combat.targets[0].position + Vec3::new(0.0, 0.0, 300.0);
    play.battle.combat.fire(ssm, None, at, Vec3::X, Vec3::ZERO, 1.0, None).expect("fired");
    let shown = |play: &parkan_world::play::Play| -> Vec<(usize, Mat4)> {
        play.battle.round_instances().into_iter().filter(|i| i.2).map(|i| (i.0, i.1)).collect()
    };
    let whole = shown(&play);
    assert_eq!(whole.len(), 1, "in flight it is one model");
    assert!(play.battle.pools[ssm].contains(&whole[0].0));

    // Its second wing knocked off by an earlier blast, and node 0 gone off since.
    let r = play.battle.combat.rounds.iter_mut().find(|r| r.kind == ssm).unwrap();
    r.knocked = 0b010;
    r.blown = true;
    let wing = play.battle.node_pools[ssm].iter().find(|p| p.node == 2).unwrap().clone();
    let drawn = shown(&play);
    assert_eq!(drawn.len(), 1, "only the wing: {drawn:?}");
    assert!(wing.instances.contains(&drawn[0].0), "from the wing's own pool");
    let before = drawn[0].1.transform_point3(Vec3::ZERO);
    let round = play.battle.combat.rounds.iter().find(|r| r.kind == ssm).unwrap();
    let x = round.forward.cross(Vec3::Z).normalize();
    let frame = Mat4::from_cols(
        x.extend(0.0),
        round.forward.extend(0.0),
        x.cross(round.forward).extend(0.0),
        round.position.extend(1.0),
    );
    assert!(drawn[0].1.abs_diff_eq(frame * wing.rest, 1e-4), "at its rest pose on the round");

    // The round flies on, and the wing with it: a missile thrusts from its shooter's velocity, 0
    // here, at 10 m/s², so 20 m in 2 s.
    for _ in 0..120 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let after = shown(&play);
    assert_eq!(after.len(), 1);
    let moved = after[0].1.transform_point3(Vec3::ZERO).distance(before);
    assert!(moved > 5.0, "it rides on with the round: {moved:.1} m");

    // Nothing knocked off, a blown round shows nothing.
    play.battle.combat.rounds.iter_mut().find(|r| r.kind == ssm).unwrap().knocked = 0;
    assert!(shown(&play).is_empty());
}

#[test]
#[ignore = "needs the game install"]
fn the_weapons_lists_keys_and_rounds_stand_where_the_text_box_rounds_them_and_its_names_where_the_bar_truncates()
 {
    use glam::Mat4;
    use parkan_world::cockpit::{Cockpit, bar_left, box_left};
    use parkan_world::hud::{Pages, Space};
    use parkan_world::text::GameFont;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (play, _) = mission_01_play();
    let pages = Pages::open(&game).unwrap();
    let mut cockpit = Cockpit::open(&game, &pages, &play).unwrap();
    let (font, menu) = (GameFont::ui(&game, "GAME_FONT").unwrap(), GameFont::ui(&game, "MENU_FONT").unwrap());
    let drawn = cockpit.draw(&play, Space::new(640.0, 480.0), &font, &menu, Mat4::IDENTITY);
    // Each row of the list at the top right, from x 640 leftwards: a key in a text box 12 wide
    // from 623, the rounds in one 24 wide from 580, and the name in a bar 120 wide from 445
    // (`iron3d.dll:0x1009d4f6`, `0x1009d552`, `0x1009d59b`).
    let runs: Vec<(String, f32)> = drawn
        .text
        .iter()
        .map(|r| (r.text.clone(), (r.anchor[0] + 1.0) * 320.0, (1.0 - r.anchor[1]) * 240.0))
        .filter(|&(_, x, y)| y < 76.0 && x > 400.0)
        .map(|(t, x, _)| (t, x))
        .collect();
    let at = |t: &str| runs.iter().filter(|r| r.0 == t).map(|r| r.1).collect::<Vec<_>>();
    // The keys, 4, 6, 7 and 6 wide in GAME_FONT: 4, 3, 2.5 and 3 in, the half going to the
    // even 2.
    assert_eq!([at("1"), at("2"), at("3"), at("4")].concat(), vec![627.0, 626.0, 625.0, 626.0]);
    // The rounds. The missiles' "   4", 21 wide, leave 1.5, which the box rounds to 2: 582,
    // where truncating it put it at 581. The cannon's " 500", 26 wide, stands out a unit left.
    assert_eq!(at(" 500"), vec![579.0]);
    assert_eq!(at(" 150"), vec![580.0]);
    assert_eq!(at("INF"), vec![584.0]);
    assert_eq!(at("   4"), vec![582.0]);
    assert_eq!(at("   4")[0], box_left(580.0, 24.0, font.advance("   4")));
    // The names truncate: AWB MISSILE, 69 wide, leaves 25.5 and stands 25 in.
    assert_eq!(at("OUT OF RANGE"), vec![466.0, 466.0]);
    assert_eq!(at("PLASMA RIFLE LS"), vec![458.0]);
    assert_eq!(at("AWB MISSILE"), vec![470.0]);
    assert_eq!(at("AWB MISSILE")[0], bar_left(445.0, 120.0, font.advance("AWB MISSILE")));
}

/// A clip fitted to a gun is the gun's record from then on, whole (docs/29, "A fitted clip becomes
/// the gun's magazine"). So C04 M01's vacant *LWW-1 Warrior* holds 18 rockets and 60 shells a gun,
/// as "Let's Play - Parkan: Iron Strategy, Part 8 "Brute Force"" (Q5lESz4E-dw) shows it at 4:17.8,
/// and its cannons, whose clips name no shot group, leave no smoke over their barrels (4:54.5).
/// The sleeping *LSW-1*'s cannons without a clip keep theirs, and its one with a clip has none.
#[test]
#[ignore = "needs the game install"]
fn a_warbots_guns_hold_what_their_clips_do_and_a_clipped_cannon_leaves_no_smoke() {
    use parkan_world::fx::Owner;
    use parkan_world::play::Play;
    use parkan_world::robot::ShotAct;

    const MISSION: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.04/Mission.01";
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, MISSION).unwrap();
    let m =
        parkan_formats::mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    let mut play = campaign_play(MISSION);
    let magazines = |play: &Play, t: usize| -> Vec<(i32, i32)> {
        play.machine(t).unwrap().guns.iter().map(|g| (g.magazine, g.rounds)).collect()
    };
    let smokes = |play: &Play, t: usize| -> Vec<bool> {
        let guns = play.machine(t).unwrap().gun_parts.iter();
        guns.map(|g| {
            let shot = g.as_ref().map(|g| g.shot.as_slice()).unwrap_or_default();
            shot.iter().any(|a| matches!(a, ShotAct::Create(e) if e.name.starts_with("smoke_gunf")))
        })
        .collect()
    };
    let wheeled = object_target(&play, &m, "41_l_whl.dat");
    let held = [18, 18, 60, 60, -1, -1].map(|n| (n, n));
    assert_eq!(magazines(&play, wheeled), held, "18 rockets, 60 shells and two lasers without end");
    assert_eq!(smokes(&play, wheeled), [false; 6]);

    let walker = object_target(&play, &m, "41_trans.dat");
    let clipped: Vec<bool> = magazines(&play, walker).iter().map(|&(magazine, _)| magazine > 0).collect();
    assert_eq!(clipped.iter().filter(|&&c| c).count(), 1, "one of its guns is fed by a clip: {clipped:?}");
    let smoking = smokes(&play, walker);
    assert!(smoking.iter().any(|&s| s), "its cannons without a clip smoke: {smoking:?}");
    assert!(clipped.iter().zip(&smoking).all(|(&c, &s)| !(c && s)), "{clipped:?} {smoking:?}");

    // And as it fires: its rounds leave, and no effect of a shot's own hangs over a barrel.
    play_for(&mut play, 0.5, |_| {});
    play.units[wheeled].clan = Some(play.player_clan);
    stand_facing(&mut play, wheeled, 12.0, 0.0);
    assert!(play.board(wheeled), "the hero drives it");
    play.key("SCAN_LMOUSE", true);
    let mut shot_effects = 0;
    for _ in 0..180 {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        shot_effects += (0..6).map(|g| play.fx.owned(Owner::Shot(wheeled, g)).count()).sum::<usize>();
    }
    let left = magazines(&play, wheeled);
    assert!(left[2].1 < 60 && left[3].1 < 60, "both cannons have fired: {left:?}");
    assert_eq!(shot_effects, 0, "no smoke stands before the driver");
}
