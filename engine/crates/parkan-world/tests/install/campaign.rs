//! The campaign missions' own checks: who takes whom as an enemy, and an objective's end.

use crate::common::*;
use parkan_formats::gamedir;

/// The Arrival's first patrol walks its loop about (579, 381) within 150. The hero standing in
/// that ground is on both warbots' radars and hostile to their clan: they take it up and fire on
/// it, the hero being a target rounds strike like any unit (docs/26, "The hit test"), and its
/// shield's sectors meet their rounds first and flash (docs/26, "Shields").
#[test]
#[ignore = "needs the game install"]
fn c01_m02s_patrol_takes_on_the_hero_in_its_ground_and_the_heros_shield_meets_their_rounds() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::combat::Event;

    let mut play = campaign_play(gamedir::C01_MISSION_02);
    let hero = play.battle.combat.hero_index();
    let shield = play.battle.combat.hero.as_ref().and_then(|h| h.shield.clone()).expect("hero11 is shielded");
    // docs/26's measured figures for `hero11`: 1,850 a sector, 15 a second, 0.04 a point, 0.9.
    assert_eq!((shield.max, shield.recharge, shield.cost), (1850.0, 15.0, 0.04));
    assert!(shield.coefficients.iter().all(|&c| (c - 0.9).abs() < 1e-6));
    assert_eq!(shield.effect.to_ascii_lowercase(), "r_shield_b");

    let patrol: Vec<usize> =
        play.robots.iter().map(|(t, _)| *t).filter(|&t| [3, 4].contains(&play.units[t].logical_id)).collect();
    assert_eq!(patrol.len(), 2);
    assert!(play.stand_at(579.0, 330.0, 0.0));
    let (mut attacked, mut flashes, mut lowest) = (false, 0, 1.0_f32);
    // The patrol opens fire at 9 s, and a hero that stands still is dead at 18.7: its shield is what
    // the rounds meet until past 14.
    for _ in 0..(14 * 60) {
        for e in play.tick(1000.0 / 60.0, [0.0; 2]) {
            if matches!(e, Event::ShieldHit { target, .. } if target == hero) {
                flashes += 1;
            }
        }
        attacked |= play.robots.iter().any(|(t, r)| {
            patrol.contains(t)
                && matches!(r.behaviour.task(), Task::Attack { target: Some(id), .. } if id == play.hero_id)
        });
        let fills = play.battle.combat.hero.as_ref().unwrap().shield.as_ref().unwrap().fills;
        lowest = fills.into_iter().fold(lowest, f32::min);
    }
    assert!(attacked, "the patrol takes the hero up");
    assert!(flashes > 0 && lowest < 1.0, "its rounds meet the hero's shield: {flashes} flashes, {lowest}");
    assert!(
        play.fx
            .instances
            .iter()
            .any(|(o, _)| matches!(o, parkan_world::fx::Owner::Shield(t, _) if *t == hero)),
        "and the generator's effect plays on it"
    );
    assert!(!play.hero_dead());
}

/// Outflanking Maneuver's relation records name every clan but `player`. The loader files each
/// record under its name and leaves a clan no record names at 0 (docs/25, "Clan relations"), so
/// the enemy is hostile to the player both ways, its Small Tower fires on the hero once its radar
/// holds it, and its Small Bunker carries a shield from its deflector part.
#[test]
#[ignore = "needs the game install"]
fn c01_m03s_enemy_takes_the_player_as_hostile_though_no_relation_record_names_it() {
    use parkan_world::play::{MARK_HOSTILE, RELATION_HOSTILE};

    let mut play = campaign_play(gamedir::C01_MISSION_03);
    assert!(play.clans[1].relations.iter().all(|(name, _)| name != "player"));
    assert_eq!((play.relations[0][1], play.relations[1][0]), (RELATION_HOSTILE, RELATION_HOSTILE));
    assert!(play.hostile_to(Some(1), Some(0)) && play.hostile(Some(1)));
    assert_eq!(play.mark_colour(Some(1)), MARK_HOSTILE);

    let bunker = play.units.iter().position(|u| u.logical_id == -2147483645).expect("l_bunk1");
    let shield = play.battle.combat.targets[bunker].shield.clone().expect("the bunker's shield");
    assert_eq!((shield.max, shield.effect.to_ascii_lowercase().as_str()), (11_000.0, "r_shield_g"));
    assert!(shield.coefficients.iter().all(|&c| (c - 0.36).abs() < 1e-6), "{:?}", shield.coefficients);

    let tower = play.units.iter().position(|u| u.logical_id == 23).expect("the first 12tower");
    let e = play.robots.iter().position(|(t, _)| *t == tower).expect("the tower is a robot");
    assert!(play.stand_facing(tower, 150.0, 0.0));
    let hero = play.battle.combat.hero_index();
    let mut aimed = false;
    for _ in 0..(3 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        aimed |= play.robots[e].1.fire_target == Some(hero);
    }
    assert!(aimed, "the tower's fire control takes the hero");
    assert!(play.battle.combat.fired > 0, "and it fires");

    // The bunker's lobbed `bf_f_01` carries frame flag 8, so its distance scores 1 at any range
    // (`Behavior.dll:0x1001b9f0`): from 150 m, where a speed of 45 would score nothing, it fires.
    let mut play = campaign_play(gamedir::C01_MISSION_03);
    let hero = play.battle.combat.hero_index();
    let e = play.emplacements.iter().position(|(t, _)| *t == bunker).expect("the bunker carries guns");
    assert!(play.stand_facing(bunker, 150.0, 0.0));
    let at = play.hero.walker.body.position;
    let (mut shells, mut nearest, mut aimed) = (0, f32::MAX, false);
    // A shell takes about 3.7 s over 150 m on its arc.
    for _ in 0..(8 * 60) {
        aimed |= play.emplacements[e].1.fire_target == Some(hero);
        for event in play.tick(1000.0 / 60.0, [0.0; 2]) {
            if let parkan_sim::combat::Event::Ended { round, .. } = event
                && round.owner == Some(bunker)
            {
                shells += 1;
                nearest = nearest.min(round.position.distance(at));
            }
        }
    }
    assert!(shells > 0, "the bunker fires on the hero 150 m off");
    assert!(aimed, "at the hero");
    // Its guns hang on the turret as parts with no mount; their shells leave on the lower arc.
    assert!(nearest < 5.0, "and its shells come down on it: {nearest} m off");

    // With the engine's departure on, the hero standing on its pod, inside and below the lowest
    // its sight looks, is not fired on while the bunker is the enemy's; the pod takes it for the
    // player a few seconds in.
    let mut play = campaign_play(gamedir::C01_MISSION_03);
    play.building_fire_floor = true;
    assert!(play.stand_on_pod(bunker));
    let (mut shells, mut traced) = (0, false);
    while play.units[bunker].clan == Some(1) && play.hero.time_ms < 10_000.0 {
        traced |= play.emplacements[e].1.fire_target == Some(hero);
        shells += play.battle.combat.rounds.iter().filter(|r| r.owner == Some(bunker)).count();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    assert!(traced, "it traces the hero on its pod");
    assert_eq!(shells, 0, "and holds its fire on it");
    assert_eq!(play.units[bunker].clan, Some(play.player_clan), "the pod takes the bunker");
    assert!(!play.hero_dead());
}

/// A grazing medusa takes up no fight, but a hit tells it who fired, and it attacks that unit
/// whatever its radar holds (message `0x19`, docs/31, "A hit pulls a unit in"): shot by the hero
/// from off its pasture, it turns on the hero.
#[test]
#[ignore = "needs the game install"]
fn c01_m02s_medusa_shot_by_the_hero_turns_on_it() {
    use parkan_sim::behaviour::Task;
    use parkan_world::play::CLASS_ANIMAL;

    let mut play = campaign_play(gamedir::C01_MISSION_02);
    let medusa = play.units.iter().position(|u| u.type_word & CLASS_ANIMAL != 0).expect("a medusa");
    let r = play.robots.iter().position(|(t, _)| *t == medusa).expect("the medusa is a robot");
    let at = play.battle.combat.targets[medusa].position;
    assert!(play.stand_at(at.x + 60.0, at.y, 0.0));
    for _ in 0..60 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    assert!(
        matches!(play.robots[r].1.behaviour.task(), Task::Migrate { .. }),
        "grazing, it lets the hero be: {:?}",
        play.robots[r].1.behaviour.task()
    );

    // A laser of the hero's at the medusa's sphere.
    let kinds = &play.battle.combat.kinds;
    let kind = play
        .hero
        .rounds
        .iter()
        .flatten()
        .copied()
        .find(|&k| kinds[k].name.starts_with("bl_"))
        .expect("the hero's laser");
    let from = play.hero.collision_centre() + glam::Vec3::Z * 2.0;
    let at = play.battle.combat.targets[medusa].centre;
    play.battle.combat.fire(kind, None, from, at - from, glam::Vec3::ZERO, 1.0, None);
    let mut turned = false;
    for _ in 0..120 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        turned |= matches!(play.robots[r].1.behaviour.task(), Task::Attack { target: Some(id), .. } if id == play.hero_id);
    }
    assert!(turned, "shot, it attacks the hero: {:?}", play.robots[r].1.behaviour.task());

    // Its turret traces the hero as any turret does, from `TurretCenter` and `TurretDirect`: its
    // pitch channel, which names no point, is asked the hero's rise and tilts the `GP` node its
    // gun's barrel point hangs on, so the barrel looks at the hero's height (docs/34, "How its
    // gun aims"). Its yaw channel poses nothing; the body faces as it will.
    let mut off = Vec::new();
    for _ in 0..(5 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let robot = &play.robots[r].1;
        let Some((muzzle, barrel)) = robot.gun_muzzle(0, 0) else { continue };
        let want = play.hero.collision_centre() - muzzle;
        let rise = |d: glam::Vec3| d.z.atan2(d.truncate().length()).to_degrees();
        off.push(rise(barrel) - rise(want));
    }
    assert!(play.robots[r].1.rig.wanted.is_some(), "the trace asks its channels");
    off.sort_by(f32::total_cmp);
    let median = off[off.len() / 2];
    eprintln!(
        "the barrel's rise off the hero's: median {median:.1}°, {:.1}° to {:.1}°",
        off[0],
        off[off.len() - 1]
    );
    assert!(median.abs() < 3.0, "the barrel looks at the hero's height: {median:.1}° off");
}

/// A medusa's gun has no sight: its pitch channel names no point, so its shot does not converge
/// on what a sight meets and the round leaves along the barrel point's own direction
/// (`Control.dll:0x1002a302`-`0x1002a32b`), the way its body faces across the ground with `GP`
/// tilted to the hero's rise. Nothing but its walk turns that body (docs/34, "What turns an
/// animal's body"): the attack's points lie short of the hero along the line to it, up to 80 m
/// aside, or on the hero itself on 30% of an animal's picks. And it fires only while that has it
/// facing him within 31.8° across the ground (`Behavior.dll:0x10024f3f`), whatever its task: from
/// 60 m, where its walk soon has it facing past him, it may spit at nothing.
#[test]
#[ignore = "needs the game install"]
fn c01_m02s_medusa_spits_along_its_barrel_where_its_walk_has_turned_it() {
    use parkan_sim::behaviour::Task;
    use parkan_world::play::CLASS_ANIMAL;

    let mut play = campaign_play(gamedir::C01_MISSION_02);
    let medusa = play.units.iter().position(|u| u.type_word & CLASS_ANIMAL != 0).expect("a medusa");
    let r = play.robots.iter().position(|(t, _)| *t == medusa).expect("the medusa is a robot");
    let at = play.battle.combat.targets[medusa].position;
    assert!(play.stand_at(at.x + 120.0, at.y, 0.0));
    for _ in 0..60 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let kinds = &play.battle.combat.kinds;
    let kind = play
        .hero
        .rounds
        .iter()
        .flatten()
        .copied()
        .find(|&k| kinds[k].name.starts_with("bl_"))
        .expect("the hero's laser");
    let from = play.hero.collision_centre() + glam::Vec3::Z * 2.0;
    let at = play.battle.combat.targets[medusa].centre;
    play.battle.combat.fire(kind, None, from, at - from, glam::Vec3::ZERO, 1.0, None);

    // Its own gun's shot group runs on the effect its load group made (docs/13, "Who runs an
    // action 11"): action 10 plays `sht_anl_*` once through, and the action 11 beside it lets it
    // fall back into its own mode as that end passes.
    let own = |play: &mut parkan_world::play::Play| {
        let (_, i) = play
            .fx
            .instances
            .iter()
            .find(|(o, i)| o.target() == Some(medusa) && i.effect.name.starts_with("sht_anl"))
            .expect("made as it was placed");
        (i.mode, i.effect.header.mode, i.back_to_own)
    };
    let (rest, header, _) = own(&mut play);
    assert_eq!(rest, header, "at rest in its own mode");
    let (mut played, mut back) = (false, false);

    let mut seen = std::collections::HashSet::new();
    let (mut off_barrel, mut off_hero) = (Vec::new(), Vec::new());
    let across = |v: glam::Vec3| v.truncate().normalize_or_zero();
    // When it last faced him, and how long after that each round left.
    let (mut faced, mut late) = (f32::MIN, Vec::new());
    for n in 0..(30 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let now = n as f32 / 60.0;
        let body = &play.robots[r].1.walker.body;
        if across(body.forward()).dot(across(play.hero.collision_centre() - body.position)) > 0.85 {
            faced = now;
        }
        let (mode, _, asked) = own(&mut play);
        if mode == parkan_formats::fxid::TIME_ONCE {
            assert!(asked, "asked back as it is started");
            played = true;
        } else if played {
            assert_eq!(mode, header, "and back in its own");
            back = true;
        }
        if !matches!(play.robots[r].1.behaviour.task(), Task::Attack { .. }) {
            continue;
        }
        let Some((_, barrel)) = play.robots[r].1.gun_muzzle(0, 0) else { continue };
        let hero = play.hero.collision_centre();
        for round in play.battle.combat.rounds.iter().filter(|x| x.owner == Some(medusa)) {
            if seen.insert(round.id) {
                off_barrel.push(round.forward.angle_between(barrel).to_degrees());
                late.push(now - faced);
                off_hero
                    .push(across(round.forward).angle_to(across(hero - round.position)).abs().to_degrees());
            }
        }
    }
    assert!(off_barrel.len() >= 5, "it spits: {off_barrel:?}");
    assert!(played && back, "its shot group plays through and falls back");
    off_hero.sort_by(f32::total_cmp);
    eprintln!(
        "{} spits, the most off its barrel {:.2}°; across the ground off the hero a median {:.0}°, {:.0}° to {:.0}°",
        off_barrel.len(),
        off_barrel.iter().copied().fold(0.0, f32::max),
        off_hero[off_hero.len() / 2],
        off_hero[0],
        off_hero[off_hero.len() - 1]
    );
    assert!(off_barrel.iter().all(|&a| a < 2.0), "along its barrel: {off_barrel:?}");
    // 31.8° as the shot is asked: the order may wait out the gun's interval of 0.5 s, and the round
    // leaves half a stroke, 0.17 s, into the shot.
    assert!(late.iter().all(|&l| l < 0.7), "as it faces him or just after: {late:?}");
    assert!(off_hero[off_hero.len() / 2] < 31.8, "and at the hero: {off_hero:?}");
}

/// A mission gives what it places its condition: two units of the 296 start below their whole life,
/// one of the player's two `21swlk1` on C02 M01 at 0.98811 and his builder on C02 M03 at 0.96458.
/// The game writes the share as property `0x31` (`Control.dll:0x1000b382`), whose loss comes off the
/// last node first (`0x1000e9c2`). The other `21swlk1`, at 1, is the control. And one building of
/// the 167 is invulnerable, a Small Research Center of Multi.01 (docs/04, "What each property does").
#[test]
#[ignore = "needs the game install"]
fn a_mission_gives_its_objects_their_life_and_what_cannot_be_hurt() {
    use parkan_sim::damage::Life;

    let share = |play: &parkan_world::play::Play, id: i32| {
        let t = play.units.iter().position(|u| u.logical_id == id).unwrap();
        let lives: Vec<&Life> =
            play.battle.combat.targets[t].parts.iter().filter_map(|p| p.life.as_ref()).collect();
        let hurt: Vec<usize> = lives
            .iter()
            .flat_map(|l| l.nodes.iter())
            .enumerate()
            .filter(|(_, n)| n.life < n.max)
            .map(|(i, _)| i)
            .collect();
        let whole: f32 = lives.iter().map(|l| l.full()).sum();
        (lives.iter().map(|l| l.total()).sum::<f32>() / whole, hurt)
    };
    let monster = campaign_play(gamedir::C02_MISSION_01);
    let (nine, ten) = (share(&monster, 9), share(&monster, 10));
    eprintln!("C02 M01: {nine:?} {ten:?}");
    assert!((nine.0 - 0.988_111).abs() < 1e-4, "{nine:?}");
    assert_eq!(ten, (1.0, Vec::new()));
    assert!(!nine.1.contains(&0), "node 0 is the last to lose any");
    let key = campaign_play(gamedir::C02_MISSION_03);
    let builder = share(&key, 48);
    eprintln!("C02 M03: {builder:?}");
    assert!((builder.0 - 0.964_583).abs() < 1e-4, "{builder:?}");
    assert!(monster.battle.proof.is_empty() && key.battle.proof.is_empty());

    let multi = campaign_play("MISSIONS/Multi.01");
    let proof: Vec<&str> = multi.battle.proof.iter().map(|&t| multi.units[t].name.as_str()).collect();
    assert_eq!(proof, ["sinst01"]);
}

/// The Iron Monster's third objective, the enemy's heavy warbot destroyed: the player's script
/// ticks it once function 52 answers `ERROR` for logical id 22, the `21bwlk1`, which it does
/// only once the dead unit has been deleted; until then its owner word reads 65534 (docs/26, "A
/// dead unit is deleted"; docs/15, "65534 is a destroyed object's owner").
#[test]
#[ignore = "needs the game install"]
fn c02_m01s_heavy_warbot_objective_completes_once_the_dead_warbot_is_deleted() {
    let mut play = campaign_play(gamedir::C02_MISSION_01);
    let tick = 1000.0 / 60.0;
    let t = play.units.iter().position(|u| u.logical_id == 22).expect("the heavy warbot");
    assert!(play.battle.combat.targets[t].parts[0].life.is_some());
    let state =
        |play: &parkan_world::play::Play| play.progression.as_ref().unwrap().progress.objectives[2].state;
    for _ in 0..(5 * 60) {
        play.tick(tick, [0.0; 2]);
    }
    assert_eq!(state(&play), 0, "not yet");
    assert_eq!(play.progression.as_ref().unwrap().progress.owner(22), 1, "the enemy's");

    // Its base node destroyed: it dies on the next tick.
    let life = play.battle.combat.targets[t].parts[0].life.as_mut().unwrap();
    life.hit(0, f32::MAX / 4.0);
    play.tick(tick, [0.0; 2]);
    assert!(!play.battle.combat.targets[t].alive);
    assert_eq!(play.progression.as_ref().unwrap().progress.owner(22), 65534, "destroyed, not yet deleted");
    let lasts = play.battle.placed[t].death_ms;
    for _ in 0..((lasts / 1000.0).ceil() as usize * 60 + 5 * 60) {
        play.tick(tick, [0.0; 2]);
    }
    assert!(play.units[t].deleted, "deleted after its controller's {lasts} ms");
    assert_eq!(play.progression.as_ref().unwrap().progress.owner(22), u32::MAX, "no object answers id 22");
    assert_eq!(state(&play), 1, "the objective is complete");
}

/// C02 Mission 01's Factory is the enemy's, and building, when the hero takes it from its pod:
/// the build is dropped and the screen opens on the mission's prebuilt SWW-X Warrior with
/// nothing in production, as the recording shows at 9:36. While a build of the player's runs, a
/// recent project's button shows that design and the active project's the build, and the
/// screen opened again goes back to the build.
#[test]
#[ignore = "needs the game install"]
fn c02_m01s_captured_factory_drops_the_enemys_build_and_its_designs_can_be_looked_through_while_one_runs() {
    use parkan_world::cockpit::Cockpit;
    use parkan_world::cockpit::factory::Click;
    use parkan_world::hud::Pages;
    use parkan_world::play::{Mode, Play};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut play = campaign_play(gamedir::C02_MISSION_01);
    let plant = play.units.iter().position(|u| u.type_word == 0x8000_0010).expect("the enemy's Factory");
    let f = play.factories.iter().position(|f| f.target == plant).unwrap();
    let shown = |play: &Play| play.factories[f].shown().map(|p| p.name.clone()).unwrap_or_default();
    let building = |play: &Play| play.factories[f].build.as_ref().map(|b| b.project.name.clone());
    play_for(&mut play, 30.0, |_| {});
    assert!(building(&play).is_some(), "the enemy is building");

    let pages = Pages::open(&game).unwrap();
    let mut cockpit = Cockpit::open(&game, &pages, &play).unwrap();
    let update = |cockpit: &mut Cockpit, play: &mut Play| {
        let now = play.hero.time_ms;
        cockpit.update(play, now);
    };
    assert!(play.stand_on_pod(plant));
    play_for(&mut play, 6.0, |_| {});
    update(&mut cockpit, &mut play);
    assert_eq!(play.units[plant].clan, Some(play.player_clan));
    assert_eq!(play.mode(), Mode::Factory(plant));
    assert_eq!((building(&play), play.factories[f].batch), (None, false), "the enemy's build is dropped");
    assert!(shown(&play).starts_with("SWW-X"), "{}", shown(&play));

    // The player builds it, and accepts a second design while the build runs: the screen stays
    // open over the designer, so the new design stays shown.
    play.factory_click(plant, Click::Build);
    let made = building(&play).expect("production starts");
    let mut other = play.factories[f].projects[0].clone();
    other.name = "SWW-Y Warrior".to_owned();
    play.factories[f].accept(other);
    update(&mut cockpit, &mut play);
    assert_eq!(shown(&play), "SWW-Y Warrior");
    play.factory_click(plant, Click::Active);
    assert_eq!(shown(&play), made);
    play.factory_click(plant, Click::Recent(0));
    assert_eq!(shown(&play), "SWW-Y Warrior");
    play_for(&mut play, 1.0, |_| {});
    assert_eq!(building(&play).as_deref(), Some(made.as_str()), "the build runs on");

    // Left and opened again, the screen shows the build, the active project's button lit.
    play.factory_click(plant, Click::Exit);
    update(&mut cockpit, &mut play);
    assert_eq!(play.mode(), Mode::OnFoot);
    play.modes.push(Mode::Factory(plant));
    update(&mut cockpit, &mut play);
    assert_eq!((play.factories[f].selected, shown(&play)), (None, made));
}

#[test]
#[ignore = "needs the game install"]
fn c02_m03s_neutral_mine_holds_its_pod_still_while_it_opens_and_the_hero_on_it_captures() {
    use parkan_world::buildings::Phase;

    let mut play = campaign_play(gamedir::C02_MISSION_03);
    let mine = play
        .units
        .iter()
        .position(|u| u.type_word == 0x8000_0004 && u.clan == Some(2))
        .expect("the neutral mine");
    let b = play.buildings.iter().position(|x| x.target == mine).expect("it has a pod");
    let part = play.buildings[b].part;
    assert!(play.stand_on_pod(mine), "the hero stands on its pod");

    // Through the whole stroke the zone stays under the hero standing on it, and the pod opens.
    let (mut opened, mut left) = (false, 0);
    for tick in 0..(6 * 60) {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let centre = play.hero.collision_centre();
        let target = &play.battle.combat.targets[mine];
        if !play.buildings[b].in_zone(&target.parts[part], centre) {
            left += 1;
            if left == 1 {
                eprintln!("out of the zone from tick {tick}");
            }
        }
        opened |= play.buildings[b].pod.as_ref().is_some_and(|p| p.phase == Phase::Open);
    }
    assert_eq!(left, 0, "the zone stayed under the hero every tick");
    assert!(opened, "the pod opened");
    assert_eq!(play.units[mine].clan, Some(play.player_clan), "and it captured the mine");
}

/// C01 Mission 04's second bonus objective, the enemy base captured or destroyed, ends on
/// `fn31(1, CLASS_BUILDING)` reaching 0 (docs/34, "Function 31"). The enemy holds five
/// buildings, so it stands in progress while the mission starts and the objectives screen
/// opens; a count that walked the units alone would show it complete before the hero moves.
#[test]
#[ignore = "needs the game install"]
fn c01_m04s_enemy_base_objective_counts_the_buildings_the_enemy_still_holds() {
    use parkan_sim::behaviour::BUILDING_BIT;

    let mut play = campaign_play(gamedir::C01_MISSION_04);
    let base = i64::from(BUILDING_BIT);
    let p = play.progression.as_ref().unwrap();
    assert_eq!(p.objective_texts[3], "2. Capture or destroy the enemy base");
    assert_eq!(p.progress.robots(1, base), 5, "the enemy's bunker, generator, factory, hangar and teleport");
    assert_eq!(p.progress.robots(1, 0x0100_0000), 7, "and its robots are counted apart");

    // Ten seconds of the Mission handler, the hero standing still.
    for _ in 0..(10 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let p = play.progression.as_ref().unwrap();
    assert!(p.progress.objectives.iter().all(|o| o.state == 0), "every objective is still in progress");

    // The enemy's buildings taken and destroyed, the count falls to 0 at the enemy's next takt
    // and the objective ends.
    let enemy: Vec<i32> = p.progress.buildings.iter().filter(|b| b.clan == 1).map(|b| b.id).collect();
    let p = play.progression.as_mut().unwrap();
    p.progress.captured(enemy[0], 0);
    for id in &enemy[1..] {
        p.progress.destroyed(*id);
    }
    assert_eq!(p.progress.robots(1, base), 5, "still on the enemy's list until its takt walks it");
    p.progress.walk(1);
    assert_eq!(p.progress.robots(1, base), 0);
    p.run("Mission");
    assert_eq!(p.progress.objectives[3].state, 1, "the bonus objective is complete");
}

/// C03 Mission 02, *The Convoy*: the second enemy clan's script, `c3m2e2`, starts three timers in
/// its `Init` and its problem handler runs them on the clan's takt (docs/34, "The Convoy's two
/// raids"). Two of them send a warbot with winged SSMs at the player's Small Bunker — unit 15, a
/// Medium Wheel Chassis, at 622 − 300 × difficulty s, and unit 14, a Large Wheel Chassis, at
/// 1120 − 400 × difficulty, which goes on to the player's factory. Each raid says its message and
/// is latched behind its own flag, so it runs once: the script runs twice, and no more.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_enemy_raids_the_players_bunker_twice_on_its_own_timers() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::orders::{self, Target};
    use parkan_sim::progression::Notice;
    use parkan_world::progress::ScriptOrder;

    let (mut p, _) = campaign_progression(gamedir::C03_MISSION_02);
    let (bunker, plant) = (0x8000_0001_u32 as i32, 0x8000_0003_u32 as i32);
    assert_eq!(p.progress.owner(bunker), 0, "the Small Bunker is the player's");
    assert_eq!(p.progress.owner(plant), 0, "and so is the factory");
    let enemy = p.others.iter().position(|o| o.clan == 2).expect("Enm2 runs c3m2e2");
    // The `Init`s gave two orders and left the raiders waiting: the player's script shuts the
    // large arach (12) down, and `c3m2e2` sends unit 8 on patrol.
    let init: Vec<(i32, i32)> = p.orders.iter().map(|o| (o.id, o.order.code)).collect();
    assert_eq!(init, [(12, orders::SHUTDOWN), (8, orders::PATROL)]);
    p.orders.clear();

    // Twenty minutes of takts, the units standing where they were placed. Both enemy clans
    // plan as well, so their build orders are counted apart from the two raids. Nothing builds
    // here, so each factory has nothing doing by the takt after its order, its problem ends,
    // and it is let go with no order: a building's id is negative (`ai.dll:0x10003ea3`).
    let (mut raids, mut messages, mut builds) = (Vec::new(), Vec::new(), 0);
    let mut let_go: Vec<i32> = Vec::new();
    let planned = [orders::CONSTRUCT, parkan_sim::planner::RELEASE_ORDER];
    let mut now = 0.0;
    while now < 1_200_000.0 {
        now += 100.0;
        for notice in p.tick(now, |_| None) {
            if let Notice::Message { id, first: true } = notice {
                messages.push(id);
            }
        }
        if !p.orders.is_empty() {
            let given: Vec<ScriptOrder> = std::mem::take(&mut p.orders);
            builds += given.iter().filter(|o| o.order.code == orders::CONSTRUCT).count();
            for o in given.iter().filter(|o| o.order.code == parkan_sim::planner::RELEASE_ORDER) {
                assert_eq!((o.insert, o.order.target), (orders::INSERT_REPLACE, Target::NotDefined));
                let_go.push(o.id);
            }
            let given: Vec<ScriptOrder> =
                given.into_iter().filter(|o| !planned.contains(&o.order.code)).collect();
            if !given.is_empty() {
                raids.push((now / 1000.0, p.others[enemy].takt.clock(), given));
            }
        }
    }
    assert_eq!(raids.len(), 2, "two raids and no more: {raids:#?}");
    assert_eq!(messages, [0, 1], "each raid says its own message");
    assert!(builds > 0, "and the clans' planners ask their factories for warbots besides");
    // The two enemy clans' Large Factories are the one unit of each `PBM_ROBOT_NEEDED`, and
    // nothing else is let go here.
    assert!(let_go.is_empty(), "{let_go:?}");

    // `fDifficulty` stands at `varset.var`'s own 0.5, so the first timer is 472 s and the second
    // 920; the clock steps a flat 7 s a takt, and a timer is passed once the clock is above it.
    let (at, clock, orders) = &raids[0];
    assert_eq!(*clock, 476, "the first raid on the takt whose clock passes 472");
    assert!((469.0..537.0).contains(at), "which comes at {at} s, 68 takts of 7 to 8 s in");
    assert_eq!(orders.len(), 1);
    assert_eq!(orders[0].id, 15, "the Medium Wheel Chassis with two winged SSMs");
    assert_eq!(orders[0].insert, orders::INSERT_REPLACE);
    assert_eq!(orders[0].order.code, orders::ATTACK);
    assert_eq!(orders[0].order.target, Target::LogicId(bunker));
    assert!(
        matches!(Task::from_order(&orders[0].order), Task::Attack { target: Some(id), .. } if id == bunker)
    );

    let (at, clock, orders) = &raids[1];
    assert_eq!(*clock, 924, "and the second on the one that passes 920");
    assert!((917.0..1049.0).contains(at), "which comes at {at} s");
    // The bunker first, then the factory behind it; the player holds no mine, so the third order
    // the script would give is never built.
    let given: Vec<(i32, i32, u32, Target)> =
        orders.iter().map(|o| (o.id, o.order.code, o.insert, o.order.target)).collect();
    assert_eq!(
        given,
        [
            (14, orders::ATTACK, orders::INSERT_REPLACE, Target::LogicId(bunker)),
            (14, orders::ATTACK, orders::INSERT_TO_END, Target::LogicId(plant)),
        ]
    );
}

/// On the easy level, which both recordings of the mission play, `fDifficulty` is 0 and the
/// two raids come on the timers as `c3m2e2`'s `Init` writes them: 622 and 1120. The let's
/// play's Part 6 has the first warning at 12:44, the clock past 622, and the second at 22:32.
/// The enemy clans' units take half their hit points, the easy level's ratio.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_raids_come_at_622_and_1120_on_the_easy_level() {
    use parkan_sim::orders;
    use parkan_sim::progression::Notice;

    let (mut p, _) = campaign_progression_at(gamedir::C03_MISSION_02, 0);
    let enemy = p.others.iter().position(|o| o.clan == 2).expect("Enm2 runs c3m2e2");
    assert_eq!(p.others[enemy].script.float("fDifficulty"), Some(0.0), "easy is 0");
    p.orders.clear();
    let (mut raids, mut messages) = (Vec::new(), Vec::new());
    let mut now = 0.0;
    while now < 1_400_000.0 {
        now += 100.0;
        for notice in p.tick(now, |_| None) {
            if let Notice::Message { id, first: true } = notice {
                messages.push(id);
            }
        }
        // Both enemy clans' planners order builds on the same takts; the raid is the attack.
        let given = std::mem::take(&mut p.orders);
        if let Some(attack) = given.iter().find(|o| o.order.code == orders::ATTACK) {
            raids.push((p.others[enemy].takt.clock(), attack.id));
        }
    }
    // The clock steps 7 a takt, and a timer is passed once the clock is above it.
    assert_eq!(raids, [(623, 15), (1127, 14)], "unit 15 past 622, unit 14 past 1120");
    assert_eq!(messages, [0, 1], "each raid says its own message");

    let play = campaign_play_at(gamedir::C03_MISSION_02, Some(0));
    assert_eq!(play.ratio, 0.5, "the easy level's ratio, `Iron_3D.ini`'s `[LEVEL_RATIO] EASY`");
    assert_eq!(play.level, Some(0));
}

/// A raider lost before its timer gives no order, and the two raids answer that differently.
/// Function 15 answers 5 when no object answers the id (`ai.dll:0x10008376`). The first raid
/// tests its answer `!= 0`, so it plays message 0, I01, for a unit 15 that is no longer there; the
/// second tests each of its three `== 1`, so with unit 14 gone it stays silent (docs/34, "What the
/// scripts ask"). That, and a living unit 14 refused all three orders, function 15 answering 0, are
/// the ways the script leaves I02 unsaid with the player's bunker standing: "Let's Play - Parkan:
/// Iron Strategy, Part 6.5" (9SBZOCWv_vE) says I01 at 13:19 and nothing at about 22:18, when its
/// second timer falls, where Part 6 says I02 at 22:32.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_first_raid_warns_for_a_lost_raider_and_the_second_stays_silent() {
    use parkan_sim::progression::Notice;

    let (mut p, _) = campaign_progression_at(gamedir::C03_MISSION_02, 0);
    p.orders.clear();
    // Both raiders lost in the first minute, long before either timer.
    for id in [14, 15] {
        assert_eq!(p.progress.owner(id), 2, "unit {id} is Enemy 2's");
        p.progress.destroyed(id);
    }
    let (mut messages, mut raids) = (Vec::new(), Vec::new());
    let mut now = 0.0;
    while now < 1_400_000.0 {
        now += 100.0;
        for notice in p.tick(now, |_| None) {
            if let Notice::Message { id, first: true } = notice {
                messages.push(id);
            }
        }
        let given = std::mem::take(&mut p.orders);
        raids.extend(given.iter().filter(|o| o.order.code == parkan_sim::orders::ATTACK).map(|o| o.id));
    }
    assert!(raids.is_empty(), "no order reaches a unit that is gone: {raids:?}");
    assert_eq!(messages, [0], "I01 plays all the same, and I02 does not");
}

/// C03 Mission 02 played whole to its second timer on the easy level, which Part 6.5 plays, the
/// hero standing at his start and kept whole and the player's Small Bunker standing and his, as it
/// stands in the recording (docs/34, "The Convoy's two raids"). Nothing comes near unit 14 at its
/// post, 320 m from Enemy 2's factory: it lives, its live top speed never comes near the 0.5 m/s
/// below which its unit takt takes its leave to be ordered (`Behavior.dll:0x10004b25`), and at the takt
/// whose clock passes 1120 it is sent at the bunker, function 15 answering 1, so I02 is said.
/// Part 6.5's silence at about 22:18 then asks for something done to unit 14 by then: lost, where
/// function 15 answers 5, or its drive brought under 0.5 m/s, where it answers 0.
///
/// Left wholly alone the engine's bunker falls to the first raid and Enemy 2's first timer takes
/// the factory, and the second raid is silent a third way: none of its three `fn71` finds a target.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_second_raider_left_alone_takes_its_order_on_the_standing_bunker_and_warns() {
    use parkan_sim::behaviour::Task;

    let mut play = campaign_play_at(gamedir::C03_MISSION_02, Some(0));
    let raider = play.units.iter().position(|u| u.logical_id == 14).expect("unit 14");
    let bunker_id = i32::MIN | 1;
    let bunker = play.units.iter().position(|u| u.logical_id == bunker_id).expect("the Small Bunker");
    let enemy = play.progression.as_ref().unwrap().others.iter().position(|o| o.clan == 2).expect("Enm2");
    let state = |play: &parkan_world::play::Play| {
        let p = play.progression.as_ref().unwrap();
        let script = &p.others[enemy].script;
        (p.others[enemy].takt.clock(), script.dword("df1"), script.dword("dT6"))
    };
    let whole = |play: &mut parkan_world::play::Play| {
        let combat = &mut play.battle.combat;
        let kept = combat.targets[bunker].lives_mut();
        for l in combat.hero.iter_mut().flat_map(|h| h.lives_mut()).chain(kept).filter(|l| !l.dead) {
            for n in l.nodes.iter_mut() {
                (n.life, n.max) = (1.0e9, 1.0e9);
            }
        }
    };
    // And his: Enemy 2 sends two capturers at it in the last minute, whom its guns stop on 7
    // draws of 8 of the robots' streams. Where one gets to its pod the raid has nothing left
    // there to attack, so here neither gets within 60 m.
    let stop_capturers = |play: &mut parkan_world::play::Play| {
        let at = play.battle.combat.targets[bunker].position;
        let near = |&t: &usize| {
            t != raider
                && play.units[t].clan == Some(2)
                && play.battle.combat.targets[t].position.distance(at) < 60.0
        };
        let robots: Vec<usize> = play.robots.iter().map(|r| r.0).filter(near).collect();
        for t in robots {
            if let Some(life) = play.battle.combat.targets[t].parts[0].life.as_mut() {
                life.lose(0, 1.0e9);
            }
        }
    };
    let mut slowest = f32::MAX;
    let mut seconds = 0.0;
    while state(&play).1 != Some(1) {
        whole(&mut play);
        stop_capturers(&mut play);
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        seconds += 1.0 / 60.0;
        // Its contact's speed is reported from its first takts on.
        let p = play.progression.as_ref().unwrap();
        if let Some(c) = p.progress.contact(14).filter(|_| seconds > 30.0) {
            slowest = slowest.min(c.speed);
        }
        assert!(seconds < 1_400.0, "the second timer passed by now: {:?}", state(&play));
    }
    let (clock, _, answered) = state(&play);
    eprintln!(
        "the second raid at {seconds:.1} s, clock {clock}; unit 14's slowest live top {slowest:.2} m/s"
    );
    assert_eq!(clock, 1127, "the takt whose clock passes 1120");
    assert!(play.battle.combat.targets[raider].alive, "unit 14 lives");
    assert!(slowest > 10.0, "its leave to be ordered never in doubt: {slowest} m/s");
    assert_eq!(answered, Some(1), "function 15 answered 1, so I02 is said");
    // The order reaches its tasks after the progression's tick: a tick on, it is at the bunker,
    // which `fn71` found standing. The script's own `dT1` does not say so for long: a warbot wanted
    // in the same takt puts its design there (`PBM_ROBOT_NEEDED_Start`, node 14).
    play.tick(1000.0 / 60.0, [0.0; 2]);
    let task = play.robots.iter().find(|(t, _)| *t == raider).map(|(_, r)| r.behaviour.task());
    assert!(matches!(task, Some(Task::Attack { target: Some(id), .. }) if id == bunker_id), "{task:?}");
}

/// The other way Part 6.5 can have left I02 unsaid with unit 14 alive: its drive under 0.5 m/s.
/// Its unit takt then takes away its leave to be ordered, behaviour flag `0x800`
/// (`Behavior.dll:0x100052b0`), and `AddOrder` refuses it every order (`0x10004b25`); the second
/// raid tests each of its three answers `== 1`, so it says nothing (docs/34, "The Convoy's two
/// raids"). Here unit 14's engine is taken to a hundredth of its drive, which leaves every node
/// whole, and its timer is brought to the next takt with the player's bunker standing: `fn71`
/// finds the bunker as it would, function 15 answers 0, no order goes to the raider and no
/// message is said, and the raider lives. The control is the same run with its engine whole.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_second_raider_without_its_drive_is_refused_its_orders_and_the_raid_says_nothing() {
    const UNASKED: u32 = 77;
    for crippled in [true, false] {
        let mut play = campaign_play_at(gamedir::C03_MISSION_02, Some(0));
        let raider = play.units.iter().position(|u| u.logical_id == 14).expect("unit 14");
        let bunker = play.units.iter().position(|u| u.logical_id == i32::MIN | 1).expect("the bunker");
        let enemy = play.progression.as_ref().unwrap().others.iter().position(|o| o.clan == 2).expect("Enm2");
        if crippled {
            let robot = play.robots.iter_mut().find(|(t, _)| *t == raider).map(|(_, r)| r).expect("a robot");
            for (drive, _) in &mut robot.heft.engines {
                *drive *= 0.01;
            }
        }
        let mut timer_set = false;
        let mut seconds = 0.0;
        loop {
            play.update_input();
            play.tick(1000.0 / 60.0, [0.0; 2]);
            seconds += 1.0 / 60.0;
            let p = play.progression.as_mut().unwrap();
            let clock = p.others[enemy].takt.clock();
            // Twenty seconds in, the clan has taken unit 14's contact on its takts: bring the
            // second timer to the next one.
            // `dT5` is the raid's own, written by its function 15 calls alone: a mark in it shows
            // whether any was made.
            if !timer_set && seconds > 20.0 {
                p.others[enemy].script.set_dword("dTime2", clock);
                p.others[enemy].script.set_dword("dT5", UNASKED);
                timer_set = true;
            }
            if p.others[enemy].script.dword("df1") == Some(1) {
                break;
            }
            assert!(seconds < 60.0, "the second raid ran by now");
        }
        let p = play.progression.as_ref().unwrap();
        let script = &p.others[enemy].script;
        let (answered, said) = (script.dword("dT5"), script.dword("dT6"));
        let speed = p.progress.contact(14).map_or(f32::NAN, |c| c.speed);
        eprintln!("crippled {crippled}: unit 14's live top {speed:.2} m/s, fn15 {answered:?}, dT6 {said:?}");
        assert!(play.battle.combat.targets[bunker].alive, "the bunker stands for fn71 to find");
        assert_ne!(answered, Some(UNASKED), "function 15 was asked");
        assert!(play.battle.combat.targets[raider].alive, "unit 14 lives");
        if crippled {
            assert!(speed < 0.5 && p.progress.leave_lost(14), "{speed} m/s");
            assert_eq!(answered, Some(0), "AddOrder refuses it");
            assert_eq!(said, Some(0), "no order taken, so I02 is not said");
            let task = play.robots.iter().find(|(t, _)| *t == raider).map(|(_, r)| r.behaviour.task());
            assert!(!matches!(task, Some(parkan_sim::behaviour::Task::Attack { .. })), "{task:?}");
        } else {
            assert_eq!(answered, Some(1), "the control: its engine whole, the order is taken");
            assert_eq!(said, Some(1), "and I02 is said");
        }
    }
}

/// C03 Mission 02's bonus objective, the enemy's mobile forces destroyed: `c3m2p`'s `Mission`
/// completes it once `fn31(1, CLASS_ROBOT)` and `fn31(2, CLASS_ROBOT)` are both 0, and reopens
/// it with `OBJECTIVE_PROGRESS` when clan 1 has a robot again -- its node 60 asks Enemy 1's
/// count alone, so a unit Enemy 2 makes leaves it complete. The let's play's Part 6.5 shows
/// *"Objective is completed"* for it at 33:32. Played through the play itself: the six placed
/// warbots lost, the objective completes and says so; Enemy 2's factory makes units and it
/// stays; Enemy 1's makes one and it is in progress again, without a word.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_bonus_objective_completes_with_the_last_enemy_robot_and_reopens_at_enemy_1s_next() {
    use parkan_world::progress::Say;

    const ROBOTS: i64 = 0x0100_0000;
    let mut play = campaign_play_at(gamedir::C03_MISSION_02, Some(0));
    for _ in 0..(5 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    assert_eq!(play.progression.as_ref().unwrap().progress.objectives[3].state, 0);
    let robots: Vec<usize> = (0..play.units.len())
        .filter(|&t| matches!(play.units[t].clan, Some(1 | 2)) && play.robots.iter().any(|(r, _)| *r == t))
        .collect();
    assert_eq!(robots.len(), 6, "two of Enemy 1's and four of Enemy 2's are placed");
    for &t in &robots {
        let events = play.battle.combat.life_kill(t);
        play.pending_events.extend(events);
    }
    play.says.clear();
    let made = play.units.len();
    let (mut completed, mut reopened, mut held) = (None, None, false);
    for tick in 0..(120 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let p = play.progression.as_ref().unwrap();
        let state = p.progress.objectives[3].state;
        let (first, second) = (p.progress.robots(1, ROBOTS), p.progress.robots(2, ROBOTS));
        if completed.is_none() && state == 1 {
            completed = Some(tick);
            assert_eq!(play.units.len(), made, "before either factory has made another");
            assert!(
                play.says.iter().any(|s| matches!(s, Say::Text(_, t) if t == "Objective is completed")),
                "and the message box says so"
            );
            play.says.clear();
        }
        // Enemy 2's robots alone do not reopen it.
        held |= completed.is_some() && state == 1 && first == 0 && second > 0;
        if completed.is_some() && state == 0 {
            assert!(first > 0, "it reopens on Enemy 1's count");
            reopened = Some(tick);
            break;
        }
    }
    let completed = completed.expect("the bonus objective completed");
    // Each enemy clan's takt walks its list 7 to 8 s after the one before (`ai.dll:0x10005910`),
    // and the dead leave its count there; the `Mission` run after the later of the two, at most
    // 2 s on, completes it.
    assert!(completed < 10 * 60, "within one takt of each clan and one run: tick {completed}");
    assert!(held, "it stood complete while Enemy 2 alone had made a unit");
    reopened.expect("and it is in progress again once Enemy 1's factory has made one");
    assert!(
        !play.says.iter().any(|s| matches!(s, Say::Text(_, t) if t.starts_with("Objective"))),
        "`OBJECTIVE_PROGRESS` says nothing"
    );
    let p = play.progression.as_ref().unwrap();
    assert!(p.progress.objectives[..3].iter().all(|o| o.state == 0), "the primaries are untouched");
}

/// And the raid order reaches the warbot: given the attack its clan's script gives at the first
/// timer, unit 15 takes it up and drives at the player's bunker across the map (docs/31, "The
/// attack"), rather than standing where it was placed.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_raider_takes_up_the_attack_on_the_bunker_and_closes_on_it() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::orders::{self, Order, Target};
    use parkan_world::progress::ScriptOrder;

    let mut play = campaign_play(gamedir::C03_MISSION_02);
    let bunker = 0x8000_0001_u32 as i32;
    let raider = play.units.iter().position(|u| u.logical_id == 15).expect("the medium raider");
    let target = play.units.iter().position(|u| u.logical_id == bunker).expect("the player's bunker");
    let order = Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(bunker) };
    play.progression.as_mut().unwrap().orders.push(ScriptOrder {
        id: 15,
        order,
        insert: orders::INSERT_REPLACE,
    });

    let bunker_at = play.battle.combat.targets[target].position;
    let start = play.battle.combat.targets[raider].position.distance(bunker_at);
    for _ in 0..(30 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let (_, robot) = play.robots.iter().find(|(t, _)| *t == raider).expect("a robot");
    assert!(
        matches!(robot.behaviour.task(), Task::Attack { target: Some(id), .. } if id == bunker),
        "it is attacking the bunker, not {:?}",
        robot.behaviour.task()
    );
    let now = play.battle.combat.targets[raider].position.distance(bunker_at);
    eprintln!("the raider closed from {start:.0} to {now:.0} of the bunker in 30 s");
    assert!(now < start - 100.0, "it closed on the bunker: {start:.0} → {now:.0}");

    // And the clock behind the timers runs in a real play: four or five takts of 7 to 8 s in
    // half a minute, each stepping the enemy clan's seconds clock 7 on.
    let p = play.progression.as_ref().unwrap();
    let clock = p.others.iter().find(|o| o.clan == 2).expect("Enm2").takt.clock();
    assert!((28..=42).contains(&clock), "the enemy clan's clock reads {clock} after 30 s");
}

/// C03 Mission 02's raider lands its winged SSM on the player's bunker from afar, as the let's
/// play's Part 6 has it: the MWW-4 stands 345 to 292 m off and its missile strikes at 13:54. An
/// attack on a building holds the building as its fire target from the first pick (docs/31,
/// "Making a move"), so the guided gun's gate opens at 500 m and its 7 s lock runs out short of
/// 400; and a round of more than 10,000 is held for a building (docs/29, "How the AI fires"), so
/// the hero the raider passes on its way draws none.
///
/// What lets it fire from there is the line the fight module asks for (docs/29, "The line every
/// gun waits on"): from its turret's own sphere to the part of the bunker it aims at, which is
/// the deflector on the roof, 14.5 m over the bunker's origin -- a deflector weighs 30 in the
/// pick, the turret beside it 20 -- and stopped that part's radius short. The bunker's origin
/// lies under the lip of the plateau it is sunk in, and a line to it grazes the ground all the
/// way in to 106 m; the line to the deflector first clears as the raider tops a rise 423 m off.
/// The missile is handed the same part and steers at it.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_raider_lands_its_winged_ssm_on_the_bunker_from_afar_and_spends_none_on_the_hero() {
    use parkan_sim::combat::Event;
    use parkan_sim::orders::{self, Order, Target};
    use parkan_world::progress::ScriptOrder;

    let mut play = campaign_play(gamedir::C03_MISSION_02);
    let bunker_id = 0x8000_0001_u32 as i32;
    let raider = play.units.iter().position(|u| u.logical_id == 15).expect("the medium raider");
    let bunker = play.units.iter().position(|u| u.logical_id == bunker_id).expect("the player's bunker");
    let order = Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(bunker_id) };
    play.progression.as_mut().unwrap().orders.push(ScriptOrder {
        id: 15,
        order,
        insert: orders::INSERT_REPLACE,
    });
    let ssm = play.battle.combat.kinds.iter().position(|k| k.name.eq_ignore_ascii_case("bm_m_04")).unwrap();
    let bunker_at = play.battle.combat.targets[bunker].position;

    // The part the raider's fight module aims at: the bunker's deflector, the heaviest in the
    // pick, whose own sphere stands on the roof.
    let target = &play.battle.combat.targets[bunker];
    let part = target.aim_part().expect("the bunker has parts to aim at");
    assert!(target.devices.iter().any(|d| d.class == 21 && d.node == part), "its deflector: {part:?}");
    let (aimed_at, _) = target.slot_sphere(part).unwrap();
    assert!((aimed_at.z - bunker_at.z - 14.5).abs() < 0.5, "on the roof: {aimed_at} over {bunker_at}");

    let (mut fired, mut seen) = (Vec::new(), std::collections::BTreeSet::new());
    let (mut short, mut struck) = (0, None);
    for _ in 0..(90 * 60) {
        let events = play.tick(1000.0 / 60.0, [0.0; 2]);
        let from = play.battle.combat.targets[raider].position.distance(bunker_at);
        for r in play.battle.combat.rounds.iter().filter(|r| r.owner == Some(raider) && r.kind == ssm) {
            if seen.insert(r.id) {
                fired.push((r.target, r.part, from));
            }
        }
        for e in events {
            if let Event::Struck { round, target, point, .. } = e
                && round.owner == Some(raider)
                && round.kind == ssm
                && struck.is_none()
            {
                match target {
                    Some(t) if t == bunker => struck = Some((point, from)),
                    _ => short += 1,
                }
            }
        }
        if struck.is_some() {
            break;
        }
    }
    assert!(!fired.is_empty(), "the raider fired a winged SSM");
    assert!(fired.iter().all(|&(t, _, _)| t == Some(bunker)), "every one at the bunker: {fired:?}");
    assert!(fired.iter().all(|&(_, p, _)| p == Some(part)), "and handed its deflector: {fired:?}");
    let (_, _, from) = fired[0];
    let (point, at) = struck.expect("and one lands on the bunker");
    eprintln!(
        "the first leaves {from:.0} m off the bunker; one lands {:.1} m from the deflector's centre \
         with the raider {at:.0} m off, {short} having fallen short",
        point.distance(aimed_at)
    );
    // *Seen*, Part 6, on the bunker's own range readout: the pair leaves at 824.5 s with the
    // raider about 405 m off, nothing meets the rise, and it strikes at 834.2 s with the raider
    // about 290 m off (docs/29, "What the recording has of the raid"). The read lets the launch
    // fall anywhere in the waits after the 7 s lock and the line, so the draw of the behaviour's
    // stream decides it: over 24 draws the first leaves 410 to 432 m off.
    assert!(from > 400.0, "the first leaves {from:.0} m off the bunker");
    assert!(from < 445.0, "and not before the line clears: {from:.0} m");
    assert!(point.distance(aimed_at) < 5.0, "it lands on the part aimed at: {point} against {aimed_at}");
    // A winged SSM leaves at its shooter's velocity alone and thrusts to its 45 m/s along its
    // axis; across, only the bleed takes the shooter's swing off (`Control.dll:0x1002a467`,
    // `0x100153fa`; docs/29, "The round's start"). So a pair that leaves as the raider tops the
    // rise swinging may meet the rise, and the next pair lands. Which it is, is the draw's: over
    // 24 draws of the raider's stream (stepped on by 0 to 23 before the raid, measured
    // 2026-12-18 with the missions' and the weapons' rounds landed) the first pair lands on 8,
    // with the raider 270 to 289 m off on 7 of them, and loses one on 16, when the next lands with
    // it 160 to 293 m off. On the eighth, draw 17, the attack's point picked again 4.5 s after the
    // launch takes the raider back and holds it, and the pair lands with it 391 m off. The spans
    // are those draws', so a change that only moves the stream does not fail here. The
    // recording's one raid lost none and struck with the raider 290 m off, inside the first span.
    // It stood outside it, at 255 to 268 m, until the walker's points were timed as read (docs/24,
    // "A leg's points and their times"). A round held to its top speed, which this test once
    // pinned, was a misread of `0x100158c4`, which every round's state passes over.
    let span = if short == 0 { 262.0..306.0 } else { 153.0..300.0 };
    assert!(span.contains(&at), "with the raider {at:.0} m off, {short} lost, not {span:?}");
    assert!(short <= 2, "{short} met the rise");
}

/// A traced turret looks at its point (`Control.dll:0x10026e20`, docs/30, "What a trace does
/// with the point"): on every turret of C03 Mission 02's units and buildings but the animals',
/// the channels set to what the trace asks — the first value + the bearing from `TurretDirect`
/// about `TurretCenter`'s direction, and + the point's rise over the plane square to it, each ÷
/// its span — put the sight on a line from `TurretCenter` within half a degree of the point,
/// wherever the point stands within the pitch channel's reach: 0.09° at most over the eight. The
/// angles are taken from the turret's rest, not from where it looks, so what could be left is
/// the turret's own start, which is level within a degree (docs/30, "The yaw and pitch channels").
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_traced_turrets_look_at_their_point_from_their_rest() {
    let mut play = campaign_play(gamedir::C03_MISSION_02);
    let (mut turrets, mut animals, mut asked, mut worst) = (0, 0, 0, 0.0_f32);
    for (_, robot) in &mut play.robots {
        let (Some(yc), Some(pc)) = (robot.rig.yaw, robot.rig.pitch) else { continue };
        let point_of = |i: i32| usize::try_from(i).ok().and_then(|i| robot.point(i));
        let (Some((centre, up)), Some((ahead, _))) =
            (point_of(robot.rig.channels[yc].origin), point_of(robot.rig.channels[yc].point))
        else {
            continue;
        };
        // An animal's two yaw points stand in one place; how it aims is another question's.
        if (ahead - centre).length_squared() < 1e-8 {
            animals += 1;
            continue;
        }
        turrets += 1;
        let held = robot.rig.values.clone();
        let (right, ahead) = (up.any_orthonormal_vector(), up.any_orthonormal_vector().cross(up));
        for bearing in (0..12).map(|k| k as f32 * 30f32.to_radians()) {
            for rise in [-5f32, 0.0, 10.0, 30.0, 60.0].map(f32::to_radians) {
                let flat = right * bearing.cos() + ahead * bearing.sin();
                let point = centre + (flat * rise.cos() + up * rise.sin()) * 200.0;
                robot.rig.values.clone_from(&held);
                robot.aim_at(point);
                let wanted = robot.rig.wanted.expect("a trace asks both channels");
                if !(0.0..=1.0).contains(&wanted[1]) {
                    continue;
                }
                robot.rig.values[yc] = wanted[0].rem_euclid(1.0);
                robot.rig.values[pc] = wanted[1];
                let (origin, look) = robot.sight().unwrap();
                let off = look.angle_between(point - origin).to_degrees();
                asked += 1;
                worst = worst.max(off);
            }
        }
        robot.rig.values = held;
    }
    eprintln!(
        "{turrets} turrets and {animals} animals, {asked} points in reach, the sight at most {worst:.2}° off"
    );
    assert!(turrets >= 5 && asked >= 10 * turrets, "{turrets} turrets, {asked} points");
    assert!(worst < 0.5, "a sight {worst:.2}° off its point");
}

/// C03 Mission 02's raider outlives its own winged SSM. A hit names the object that fired it and
/// that object's nodes take nothing of it (`Control.dll:0x1000ed4e`, docs/26, "Whose hit it is,
/// and whom it spares"), so the 45 m, 60,000 blast of a `bm_m_04` the MWW-4 lands 25 m from
/// itself leaves every node of it whole; the same round out of another's gun, landed on the same
/// spot, destroys it. The test is one id against another, so who else stands in the blast is hurt
/// either way.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_raider_outlives_its_own_winged_ssm_at_25_m_and_not_anothers() {
    use parkan_sim::combat::Event;

    let land = |own: bool| {
        let mut play = campaign_play(gamedir::C03_MISSION_02);
        let raider = play.units.iter().position(|u| u.logical_id == 15).expect("the medium raider");
        let bunker =
            play.units.iter().position(|u| u.logical_id == 0x8000_0001_u32 as i32).expect("the bunker");
        let ssm = play.battle.combat.kinds.iter().position(|k| k.name.eq_ignore_ascii_case("bm_m_04"));
        let ssm = ssm.expect("the winged SSM is loaded with the raider's guns");
        let life = |play: &parkan_world::play::Play| -> f32 {
            let parts = &play.battle.combat.targets[raider].parts;
            parts.iter().filter_map(|p| p.life.as_ref()).map(|l| l.total()).sum()
        };
        let whole = life(&play);
        let at = play.battle.combat.targets[raider].position;
        let muzzle = glam::Vec3::new(at.x + 25.0, at.y, at.z + 40.0);
        let owner = if own { raider } else { bunker };
        play.battle.combat.fire(ssm, Some(owner), muzzle, -glam::Vec3::Z, glam::Vec3::ZERO, 1.0, None);
        let mut burst = None;
        for _ in 0..(3 * 60) {
            for e in play.tick(1000.0 / 60.0, [0.0; 2]) {
                if let Event::Struck { round, point, .. } = e
                    && round.kind == ssm
                {
                    burst = Some(point.distance(play.battle.combat.targets[raider].position));
                }
            }
        }
        (burst.expect("the missile lands"), play.battle.combat.targets[raider].alive, whole, life(&play))
    };

    let (from, alive, whole, left) = land(true);
    eprintln!("its own missile bursts {from:.1} m off: {left:.0} of {whole:.0} left");
    assert!((15.0..40.0).contains(&from), "inside its own 45 m blast, {from:.1} m off");
    assert!(alive && left >= whole, "no node of the firer is touched: {left} of {whole}");

    let (from, alive, whole, left) = land(false);
    eprintln!("another's bursts {from:.1} m off: {left:.0} of {whole:.0} left");
    assert!((15.0..40.0).contains(&from));
    assert!(!alive, "the same blast from another's gun destroys it: {left} of {whole}");
}

/// C03 Mission 02's raider is *"Dangerous!"* on the target panel, as the let's play's Part 6 shows
/// it at 13:44: its winged SSM launchers' round does 60,000, at least the 10,000 the panel asks
/// for (docs/35, "Name and status"). The enemy's tracked warbots carry nothing so heavy.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_raider_is_dangerous_and_a_tracked_warbot_is_not() {
    use parkan_world::cockpit::panels::dangerous;

    let play = campaign_play(gamedir::C03_MISSION_02);
    let unit = |id: i32| play.units.iter().position(|u| u.logical_id == id).expect("a placed unit");
    assert!(dangerous(&play, unit(15)), "the Medium Wheel Chassis with two winged SSMs");
    assert!(dangerous(&play, unit(14)), "the Large one with four");
    assert!(!dangerous(&play, unit(6)), "Enemy 1's tracked warbot");
}

/// C03 Mission 02's first objective, every generator captured, follows the player's count both
/// ways: `c3m2p` completes it on `fn34(BUILDING_GENERATOR) == 3` and calls `OBJECTIVE_PROGRESS`
/// when the count falls, which puts it back to open without a word (`iron3d.dll:0x10060e44`). The
/// let's play's Part 6 shows *"Objective is completed"* at 53:57 and, once Enemy 2 has taken its
/// generator back and the player retaken it, again at 59:17.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_generators_objective_reopens_when_one_is_lost_and_completes_again() {
    use parkan_sim::progression::{COMPLETE, Notice, OPEN};

    let (mut p, _) = campaign_progression(gamedir::C03_MISSION_02);
    let (enemy_1, enemy_2) = (0x8000_0004_u32 as i32, 0x8000_000a_u32 as i32);
    let completed = |n: &[Notice]| n.contains(&Notice::ObjectiveComplete { index: 0 });
    assert!(!completed(&p.run("Mission")), "the player holds one generator of three");

    p.progress.captured(enemy_1, 0);
    p.progress.captured(enemy_2, 0);
    assert!(completed(&p.run("Mission")), "all three are the player's");
    assert_eq!(p.progress.objectives[0].state, COMPLETE);

    // Enemy 2 takes its generator back. The player's list goes on naming it until the
    // player's own takt finds its owner word another clan's (`ai.dll:0x10003e40`), so the
    // `Mission` runs before that still count three.
    p.progress.captured(enemy_2, 2);
    p.run("Mission");
    assert_eq!(p.progress.objectives[0].state, COMPLETE, "counted until the player's takt");
    p.progress.walk(0);
    assert!(!completed(&p.run("Mission")));
    assert_eq!(p.progress.objectives[0].state, OPEN, "Enemy 2 has taken its generator back");

    // Retaken, it is filed on the player's list again at once, under a new entry.
    p.progress.captured(enemy_2, 0);
    assert!(completed(&p.run("Mission")), "and the player's retaking it completes it again");
}

/// C03 Mission 02 as the let's play's Part 6 has it at 13:54: the player at the Small Bunker's
/// guns is lost as the raider's winged SSM lands on the bunker, and the mission fails. Taking a
/// building's guns (mode 6) leaves the hero standing in the pod room (docs/27, "What the modes
/// show"); only boarding a bot takes it out of the world (docs/39, "Boarding"). So the missile's
/// 45 m blast on the bunker's roof reaches the hero under it.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_hero_at_the_bunkers_guns_is_lost_to_a_winged_ssm_on_the_roof() {
    use parkan_world::play::Mode;

    let mut play = campaign_play(gamedir::C03_MISSION_02);
    let bunker = play.units.iter().position(|u| u.logical_id == 0x8000_0001_u32 as i32).expect("the bunker");
    let raider = play.units.iter().position(|u| u.logical_id == 15).expect("the medium raider");
    assert!(play.stand_on_pod(bunker));
    play_for(&mut play, 1.0, |_| {});
    assert!(play.enter_manual(bunker), "the bunker's guns are open");
    assert_eq!(play.mode(), Mode::Manual(bunker));
    assert!(!play.hero_away(), "the hero stays in the pod room");
    assert!(play.battle.combat.hero.as_ref().is_some_and(|h| h.alive), "and can be struck there");

    // The raider's own round, `bm_m_04`, dropped on the roof straight above the pod.
    let kind = play.battle.combat.kinds.iter().position(|k| k.name.eq_ignore_ascii_case("bm_m_04"));
    let kind = kind.expect("the winged SSM is loaded with the raider's guns");
    let at = play.hero.walker.body.position;
    let muzzle = glam::Vec3::new(at.x, at.y, at.z + 45.0);
    play.battle.combat.fire(kind, Some(raider), muzzle, -glam::Vec3::Z, glam::Vec3::ZERO, 1.0, None);
    play_for(&mut play, 3.0, |_| {});
    assert!(play.hero_dead(), "the blast reached the hero in the pod room");
    assert_eq!(play.progression.as_ref().unwrap().progress.outcome, Some(false), "and the mission fails");
}

/// Mission 01's three clans hold the words its file gives them, and the clan brains' takt
/// keeps them there: each attitude drifts 0.0033 a takt toward its band's rest point and stops
/// (docs/25, "Clan relations"), so `Plr`'s hostility toward `Enm` climbs from 0.16665 to 0.2833
/// and never reaches the 1/3 edge. Only a hit moves a word, and only downwards: 42 hits inside
/// one 7-8 s takt take the player's clan's neutral word for `Trgt` to hostile, both ways.
/// C03 M02's three generators each carry `f_gener_ball` on `Sign_Type1`, the one control
/// point of the 690 named three times whose direction is not a unit long: (0, 0, 8.98), 30.8 m
/// over the building. Its two type-9 `laser_y_hit` blocks differ in their direction channels
/// alone, (−1, 0, 0) and (1, 0, 0), and a mode-2 sprite's pole is its direction: on a frame
/// whose first axis is the point's direction, straight up, one half hangs and the other
/// stands, a ball 2.02 m from its centre to each pole and 2.69 m to its rim
/// (docs/11, "A sprite's mode"; docs/13, "A frame about one direction").
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_generator_ball_is_two_half_spheres_one_hung_and_one_standing() {
    use parkan_formats::mission;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C03_MISSION_02).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.02").unwrap();
    let generators =
        m.objects.iter().filter(|o| o.path.to_ascii_lowercase().ends_with("gener01.dat")).count();
    assert_eq!(generators, 3);

    let mut play = campaign_play(gamedir::C03_MISSION_02);
    play_for(&mut play, 2.0, |_| {});
    let mut drawn = Vec::new();
    for (_, instance) in &play.fx.instances {
        instance.sprites(play.hero.time_ms, true, &mut drawn);
    }
    // The ball's halves among the lamps' own `laser_y_hit` domes, which are 0.15 m to the pole.
    let halves: Vec<_> = drawn
        .iter()
        .filter(|s| s.material.eq_ignore_ascii_case("laser_y_hit") && s.dome.is_some())
        .filter_map(|s| s.matrix.map(|m| (s.centre, m, s.dome.unwrap())))
        .filter(|(_, m, _)| m[2].length() > 1.0)
        .collect();
    assert_eq!(halves.len(), 2 * generators, "two halves a generator");
    let (pole, rim) = (0.3 * 8.984_529 * 0.75, 0.4 * 8.984_529 * 0.75);
    for (_, m, dome) in &halves {
        assert_eq!((dome.segments, dome.rings, dome.projected), (8, 3, true));
        assert!((m[2].length() - pole).abs() < 1e-3, "pole {}", m[2].length());
        assert!((m[2].z.abs() - pole).abs() < 1e-3, "the pole is upright: {:?}", m[2]);
        assert!((m[0].length() - rim).abs() < 1e-3 && (m[1].length() - rim).abs() < 1e-3, "rim {m:?}");
        assert!(m[0].z.abs() < 1e-3 && m[1].z.abs() < 1e-3, "the rim is level: {m:?}");
    }
    // At each generator one pole is down and the other up, about one centre.
    for (centre, m, _) in &halves {
        let twin = halves
            .iter()
            .find(|(c, n, _)| c.distance(*centre) < 1e-3 && (n[2] + m[2]).length() < 1e-3)
            .unwrap_or_else(|| panic!("no opposite half at {centre}"));
        assert!(twin.0.distance(*centre) < 1e-3);
    }
    assert_eq!(halves.iter().filter(|(_, m, _)| m[2].z > 0.0).count(), generators);
}

#[test]
#[ignore = "needs the game install"]
fn mission_01s_relations_drift_within_their_bands_and_only_a_hit_moves_one() {
    use parkan_sim::relations::{LOW_EDGE, REST, SET};
    use parkan_world::play::{RELATION_HOSTILE, RELATION_NEUTRAL};

    let mut play = campaign_play(gamedir::MISSION_01);
    let names: Vec<&str> = play.clans.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, vec!["Plr", "Trgt", "Enm", "Ntrl"], "{names:?}");
    assert_eq!((play.relations[0][1], play.relations[1][0]), (RELATION_NEUTRAL, RELATION_NEUTRAL));
    assert_eq!((play.relations[0][2], play.relations[2][0]), (RELATION_HOSTILE, RELATION_HOSTILE));
    assert_eq!(play.attitudes.attitude(0, 2), Some(SET[RELATION_HOSTILE as usize]));

    // Twenty seconds is two or three takts of 7 to 8 s: the hostile attitude rises by 0.0033
    // each and the words stand, the drift never crossing a band's edge.
    let before = play.attitudes.attitude(0, 2).unwrap();
    for _ in 0..(20 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let after = play.attitudes.attitude(0, 2).unwrap();
    eprintln!("Plr toward Enm rose from {before} to {after} in 20 s");
    assert!(after > before && after < LOW_EDGE, "it rises toward {} but stops short", REST[0]);
    assert!((after - before - 3.0 * parkan_sim::relations::DRIFT).abs() < 2.0 * parkan_sim::relations::DRIFT);
    assert_eq!(play.relations[0][2], RELATION_HOSTILE);
    assert_eq!(play.relations[0][1], RELATION_NEUTRAL, "no drift crosses an edge");

    // 42 hits, each the 0.004 `Behavior.dll:0x1000658c` adds for one round, inside a takt.
    for _ in 0..42 {
        play.attitudes.hurt(0, 1);
    }
    for _ in 0..(9 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    assert_eq!(play.relations[0][1], RELATION_HOSTILE, "the player's clan turns on Trgt");
    assert_eq!(play.relations[1][0], RELATION_HOSTILE, "and Trgt hears of it");
    assert_eq!(
        play.progression.as_ref().unwrap().relations[0][1],
        RELATION_HOSTILE,
        "the scripts read the same word"
    );
}

/// C02 Mission 04's gorge is crossed on `e_bridge`, the *Enh Bridge BS-52/30*, placed as two
/// halves π apart whose 185.5 m decks meet in the middle — the shape docs/24 measured on
/// Mission 01's `m_bridge` ("Standing on a bridge"). Each half carries a flat end cap at the
/// join, and on this one alone that cap is flagged `0x20`, the bit its additive `B_A_BRIGE`
/// material carries, where the other three bridges flag theirs 4. Both are see-through to a
/// round. A mover's pair passes 4 and not `0x20`, and the hero walks the whole span all the
/// same: standing on the near half it is in that half's collision manager and is paired with it
/// alone, whose cap faces away, and by the time it stands on the far half that half's cap is
/// behind it. The cap ends at the deck's surface, but not under the node sphere the pair pushes
/// out, which reaches 0.20 below the deck the hero stands on (docs/24, "The cap where two
/// halves meet").
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_energy_bridge_halves_meet_and_the_hero_walks_over_the_join() {
    use parkan_formats::mission;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let bridges: Vec<&mission::Object> =
        m.objects.iter().filter(|o| o.path.to_ascii_lowercase().ends_with("e_bridge.dat")).collect();
    assert_eq!(bridges.len(), 2, "the mission places two halves");
    let (near, far) = (bridges[0], bridges[1]);
    let turn = (far.rotation - near.rotation - std::f32::consts::PI).abs();
    assert!(turn < 1e-5, "the halves stand pi apart: {turn}");
    // Model +y is the span; the two origins lie along it, 371.0 apart, so each deck is 185.5
    // long and they meet exactly.
    let along = glam::Vec2::new(-near.rotation.sin(), near.rotation.cos());
    let delta = glam::Vec2::new(far.position[0] - near.position[0], far.position[1] - near.position[1]);
    assert!(delta.perp_dot(along).abs() < 0.01, "the second half is straight on: {delta:?}");
    let span = delta.dot(along);
    assert!((span - 371.02).abs() < 0.05, "371 m between the origins: {span}");

    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let start = glam::Vec2::new(near.position[0], near.position[1]) + along * 3.0;
    assert!(play.stand_below(start.x, start.y, 170.0, near.rotation), "the hero stands on the deck");
    let on_deck = play.hero.walker.body.position.z;
    play.hero.key("SCAN_W", true);
    let (mut farthest, mut over) = (0.0f32, None);
    for tick in 0..(60 * 40) {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let at = play.hero.walker.body.position;
        let walked = (at.truncate() - glam::Vec2::new(near.position[0], near.position[1])).dot(along);
        farthest = farthest.max(walked);
        if over.is_none() && walked > span / 2.0 + 5.0 {
            over = Some((tick, at.z, play.hero.walker.ground.is_some_and(|g| g.solid.is_some())));
        }
    }
    let (tick, z, on_building) = over.unwrap_or_else(|| {
        panic!("it stopped {:.1} m along, short of the join at {:.1}", farthest, span / 2.0)
    });
    assert!(on_building, "past the join it stands on the far half's deck, not on the ground");
    assert!(z > on_deck, "the deck climbs from the bank: {z} against {on_deck}");
    assert!(farthest > span - 10.0, "and on to the far bank: {farthest:.1} of {span:.1}");
    eprintln!("over the join {:.1} s in, {farthest:.1} m along", tick as f32 / 60.0);
}

/// The same bridge's deck is five `f_brige_ray` sprites, each hung on a `RayD`/`RayW`/`RayH`
/// triple of control points whose direction lengths are the ray's depth, width and height
/// (docs/07, "CTPT — control points"). Those three directions are the frame's three axes, and
/// a sprite is drawn **through** that frame (docs/11, "A sprite is drawn through its frame"),
/// so a deck ray is a 150 m streak down the span and 1.93 m across seen from the bank, and a
/// 1.93 m flicker seen down the deck. The three deck rays hang on nodes 2, 3 and 4 of the
/// mesh, three spokes 120° apart on a circle of radius 20 about node 1, and the controller's
/// one channel turns node 1 a whole turn every ten seconds, so they sweep around the bridge's
/// own axis (docs/28, "What a device's value turns").
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_bridge_rays_run_the_span_and_sweep_around_the_decks_axis() {
    use parkan_formats::mission;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let near = m.objects.iter().find(|o| o.path.to_ascii_lowercase().ends_with("e_bridge.dat")).unwrap();
    let span = glam::Vec3::new(-near.rotation.sin(), near.rotation.cos(), 0.0);

    let mut play = campaign_play(gamedir::C02_MISSION_04);
    // Straight off the effect instances: a scene's own draw needs the texture store's looks,
    // which a headless play does not build.
    let rays = |play: &parkan_world::play::Play| {
        let mut drawn = Vec::new();
        for (_, instance) in &play.fx.instances {
            instance.sprites(play.hero.time_ms, true, &mut drawn);
        }
        drawn.retain(|s| s.material.eq_ignore_ascii_case("b_a_brige"));
        drawn
    };
    let first = rays(&play);
    assert_eq!(first.len(), 10, "five rays on each of the two halves");
    let mut deck = 0;
    for s in &first {
        let axes = s.frame.expect("each ray hangs on three distinct points");
        assert!((s.width - 1.932).abs() < 0.01 || (s.width - 0.6).abs() < 0.01, "width {}", s.width);
        // The first axis is the depth point's, which runs the deck's 150 m or a tower's 147.
        let depth = axes[0].length();
        assert!((depth - 150.0).abs() < 0.01 || (depth - 147.0).abs() < 0.01, "depth {depth}");
        if (depth - 150.0).abs() < 0.01 {
            deck += 1;
            let along = axes[0].normalize().dot(span).abs();
            assert!(along > 0.999, "a deck ray lies along the span: {along}");
        }
    }
    assert_eq!(deck, 6, "three deck rays on each half");

    // A third of a turn on, each spoke stands where the next one did, 120° round a circle of
    // radius 20 — a chord of 34.6 m.
    let at = |rays: &[parkan_sim::effects::Sprite]| -> Vec<glam::Vec3> {
        rays.iter()
            .filter(|s| s.frame.is_some_and(|a| (a[0].length() - 150.0).abs() < 0.01))
            .map(|s| s.centre)
            .collect()
    };
    // The arms carrying them turn with them, and the scene has to draw the bridge node by
    // node to show it, or the rays sweep round arms that stand still.
    let target = object_target(&play, &m, "e_bridge.dat");
    let half = play.buildings.iter().find(|b| b.target == target).expect("the half is a building");
    assert!(half.plays_nodes(), "and its items play its nodes");
    assert!(play.drawn_by_node(target), "so the scene draws it node by node");
    let arms = |play: &parkan_world::play::Play, t: usize| -> Vec<f64> {
        (2..5).map(|n| play.battle.combat.targets[t].parts[0].nodes[n].translation[2]).collect()
    };
    let arms_at_rest = arms(&play, target);

    let before = at(&first);
    while play.hero.time_ms < 10_000.0 / 3.0 {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let after = at(&rays(&play));
    let moved = before.iter().zip(&after).map(|(a, b)| a.distance(*b)).fold(f32::MAX, f32::min);
    assert!((moved - 34.64).abs() < 1.0, "a spoke carries its ray 120° round: {moved}");
    for b in &after {
        assert!(before.iter().any(|a| a.distance(*b) < 1.0), "onto the next spoke's place: {b}");
    }
    let swung = arms(&play, target).iter().zip(&arms_at_rest).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    assert!(swung > 20.0, "the arms swing with them: {swung:.1} m");
    eprintln!("the deck's three rays sweep {moved:.1} m a third of a turn, their arms {swung:.1} m");
}

/// C02 Mission 03's Large Factory, taken by a wheeled warbot the player drives himself.
///
/// The ground contact's lift is the largest rise over the flag-1 contacts, whatever its height
/// (docs/24, "Holding the body on the ground"). A wheel's own up pass had reached as far as the
/// agent sphere's r, so on the first ramp down past the factory's door the two rear wheels kept
/// finding the floor they had just left, 2.9 m above themselves, while the front two found the
/// ramp below: the lift took the larger and hoisted the machine back up the ramp, into the
/// structure over it, and the collision pass then put the whole move back where it started —
/// every tick, for good. The bound is the body sphere's r2 now.
#[test]
#[ignore = "needs the game install"]
fn c02_m03s_wheeled_warbot_drives_down_the_factorys_first_ramp_to_its_pod() {
    use parkan_formats::mission;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_03).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.03").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_03);
    let plant = object_target(&play, &m, "lplant01.dat");
    let bunker = object_target(&play, &m, "sbunk02.dat");

    // An SWW-X Warrior, the shipped wheeled design: chassis R_L_03 and two guns.
    let path = "UNITS\\UNITS\\PREBLD\\tut3_p2.dat".to_owned();
    let data = parkan_formats::gamedir::resolve(&play.assembly.game, &path)
        .and_then(|p| std::fs::read(p).ok())
        .expect("tut3_p2.dat");
    let project = parkan_world::factory::Project {
        path,
        name: String::new(),
        type_word: u32::from_le_bytes(data[4..8].try_into().unwrap()),
        chassis_size: 2,
        ore: 0.0,
        power: 0.0,
        lines: Vec::new(),
        sphere: None,
    };
    let origin = play.battle.combat.targets[plant].parts[0].nodes[0].translation;
    let origin = glam::Vec3::new(origin[0] as f32, origin[1] as f32, origin[2] as f32);
    let spot = clear_ground(&play, origin + glam::Vec3::new(70.0, 70.0, 0.0), glam::Vec3::new(2.0, 2.0, 0.0));
    let z = play.ground.below(spot.x, spot.y, 1.0e5).map_or(spot.z, |h| h.point.z);
    let clan = play.player_clan;
    let bot = play.spawn(&project, clan, spot.with_z(z + 1.0), 0.0).expect("a wheeled warbot");
    play.tick(1000.0 / 60.0, [0.0; 2]);

    // The way in the capture order would take, driven by hand instead of by the AI.
    let pod = play
        .capture_places()
        .into_iter()
        .find(|p| p.id == play.units[plant].logical_id)
        .and_then(|p| p.pod)
        .expect("the factory has a pod");
    let from = play.robots.iter().find(|(t, _)| *t == bot).unwrap().1.walker.body.position;
    let graph = play.graph.as_ref().expect("an areal map");
    assert!(graph.usable(from.x, from.y) && !graph.in_footprint(from.x, from.y), "clear of the ring: {from}");
    let way = way_in(&mut play, bot, plant, from, pod);
    let ramp = way.windows(2).position(|w| w[0].z - w[1].z > 4.0).expect("a ramp down on the way in");

    play.enter_command(bunker);
    assert!(play.telepresence(bot, 0), "the player takes the warbot over");
    play.key("SCAN_W", true);
    let (mut next, mut furthest) = (0, 0);
    for tick in 0..(120 * 60) {
        let (_, r) = play.robots.iter_mut().find(|(t, _)| *t == bot).unwrap();
        let at = r.walker.body.position;
        while next < way.len() && way[next].truncate().distance(at.truncate()) < 4.0 {
            next += 1;
            furthest = furthest.max(next);
        }
        if next == way.len() {
            eprintln!("on the pod {} s in, {:.1} m below the door", tick / 60, way[ramp].z - at.z);
            assert!(at.z < way[ramp].z - 4.0, "and it is down the ramp: {at}");
            return;
        }
        let to = way[next].truncate() - at.truncate();
        r.walker.body.yaw = (-to.x).atan2(to.y);
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let at = play.robots.iter().find(|(t, _)| *t == bot).unwrap().1.walker.body.position;
    panic!(
        "it never reached the pod: stopped at {at} on leg {furthest} of {}, the ramp down being leg {}",
        way.len(),
        ramp + 1
    );
}

/// The plateau's Light Tower on C02 Mission 04, `mtow02`, its pod driven at by the mission's own
/// medium tracked warbot, `24mtrk1`, the player driving it: its pair sphere, 4.38 about a centre
/// 1.46 over its floor, tops out 5.84 up, over the tower's waiting canopy, which hangs its ring of
/// twelve glass faces 5.62 m over the pad, and under the room's first face over the pad, 6.11
/// (docs/24, "A pod's canopy and a mover too tall for it"). The warbot is set down on the pod
/// room's floor 10 m out on the side the room is open to and driven straight at the pod.
///
/// Read, the canopy is a wall to a mover's pair: the faces are flagged `0x20`, which neither of
/// the pair's filters passes, and their batch's `0x102` is asked only by the hider test. A face
/// whose lower edge stands over the sphere's centre pushes from the edge's nearest point, out by
/// (r − D) h ÷ D and down by (r − D) s ÷ D (`AniMesh.dll:0x1000e900`, `0x1000eb70`); the machine
/// on the tower's floor takes a push that points down whole, its parent being a building
/// (`Control.dll:0x1000c9eb`), and its ground contact stands it back on its floor in the same
/// frame. So it is held only where the outward share meets its step. With the centre 4.16 under
/// the edge that share tops out at 0.027 m, where the warbot's step at full speed and 60 frames a
/// second is several times that: the canopy pushes it as it comes, and it slides under to the pod.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_medium_tracked_warbot_driven_at_a_light_towers_pod_slides_under_its_waiting_canopy() {
    use parkan_formats::mesh::BATCH_TWO_SIDED;
    use parkan_formats::mission;
    use parkan_sim::solid::{COLLISION_SKIPS_FACE, SEE_THROUGH_FACE, blocked, push};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let tower = object_target(&play, &m, "mtow02.dat");
    let hq = (0..play.units.len())
        .find(|&t| play.units[t].kind == parkan_formats::mission::KIND_BUILDING && t != tower)
        .expect("another building");
    let solid = play.ground.solids[tower].clone();
    let canopy: Vec<usize> = (0..solid.faces.len())
        .filter(|&f| {
            let face = &solid.faces[f];
            face.triangle_flags == SEE_THROUGH_FACE && face.batch_flags & BATCH_TWO_SIDED != 0
        })
        .collect();
    assert_eq!(canopy.len(), 12, "a ring of twelve");
    let corners: Vec<glam::Vec3> =
        canopy.iter().flat_map(|&f| [solid.faces[f].a, solid.faces[f].b, solid.faces[f].c]).collect();
    let centre = corners.iter().map(|p| p.truncate()).sum::<glam::Vec2>() / corners.len() as f32;
    let ring = corners.iter().map(|p| p.truncate().distance(centre)).fold(f32::MAX, f32::min);
    let edge = corners.iter().map(|p| p.z).fold(f32::MAX, f32::min);
    let pad = play.ground.below(centre.x, centre.y, edge).expect("the pad").point.z;
    assert!((edge - pad - 5.62).abs() < 0.05, "the ring waits 5.62 m over the pad: {}", edge - pad);
    // The tower without the canopy, and the canopy alone.
    let (mut rest, mut glass) = (solid.clone(), solid.clone());
    for (f, face) in solid.faces.iter().enumerate() {
        if canopy.contains(&f) {
            rest.faces[f].triangle_flags |= COLLISION_SKIPS_FACE;
        } else {
            glass.faces[f].triangle_flags |= COLLISION_SKIPS_FACE;
        }
        let _ = face;
    }
    // The way the room is open: the first of 16 headings with the pod room's floor 10 m out and
    // nothing but the canopy between there and the ring, either way, at 1.5 and 4 m over the pad.
    let out = (0..16)
        .map(|k| {
            let a = k as f32 * std::f32::consts::TAU / 16.0;
            glam::Vec2::new(a.cos(), a.sin())
        })
        .find(|d| {
            let set = centre + *d * 10.0;
            let floor = play.ground.below(set.x, set.y, pad + 6.0).map(|h| h.point.z);
            floor.is_some_and(|z| (z - pad).abs() < 3.0)
                && [1.5, 4.0].iter().all(|&up| {
                    let (from, to) = (set.extend(pad + up), (centre + *d * (ring - 0.5)).extend(pad + up));
                    !blocked(from, to, &rest) && !blocked(to, from, &rest)
                })
        })
        .expect("an open side");

    let path = "UNITS\\UNITS\\BATTLE\\24mtrk1.dat";
    let data = parkan_formats::gamedir::resolve(&play.assembly.game, path)
        .and_then(|p| std::fs::read(p).ok())
        .expect("24mtrk1.dat");
    let warbot = parkan_world::factory::Project {
        path: path.to_owned(),
        name: String::new(),
        type_word: u32::from_le_bytes(data[4..8].try_into().unwrap()),
        chassis_size: 3,
        ore: 0.0,
        power: 0.0,
        lines: Vec::new(),
        sphere: None,
    };
    let set = centre + out * 10.0;
    let floor = play.ground.below(set.x, set.y, pad + 6.0).unwrap().point.z;
    let clan = play.player_clan;
    let bot = play.spawn(&warbot, clan, set.extend(floor + 1.0), 0.0).expect("a medium tracked warbot");
    let index = play.robots.iter().position(|(t, _)| *t == bot).unwrap();
    put(&mut play.robots[index].1.walker, &play.ground, set.extend(floor + 3.0));
    play.tick(1000.0 / 60.0, [0.0; 2]);
    let stood = play.robots[index].1.walker.ground.map(|g| g.point.z);
    assert!(stood.is_some_and(|z| (z - floor).abs() < 0.5), "on the pod room's floor: {stood:?}");
    play.enter_command(hq);
    assert!(play.telepresence(bot, 0), "the player takes the warbot over");
    play.key("SCAN_W", true);
    // Driven at the pod: how far its sphere reaches over the ring's lower edge as its centre comes
    // within the ring and its radius of the ring's centre, and its top speed.
    let (mut nearest, mut over, mut speed) = (f32::MAX, f32::MIN, 0.0f32);
    for _ in 0..(10 * 60) {
        let r = &mut play.robots[index].1;
        let c = r.pair_centre();
        let d = c.truncate().distance(centre);
        nearest = nearest.min(d);
        if d < ring + r.pair.1 {
            over = over.max(c.z + r.pair.1 - edge);
        }
        speed = speed.max(glam::Vec3::from_array(r.walker.body.velocity).length());
        let to = centre - r.walker.body.position.truncate();
        r.walker.body.yaw = (-to.x).atan2(to.y);
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let r = &play.robots[index].1;
    let (radius, centre_up) = (r.pair.1, r.pair_centre().z - pad);
    // The canopy alone, against the pair standing on the pad short of one of its faces, at the
    // height over the face's plane where the outward share is greatest: what the push-out gives
    // is the read's, out by (r − D) h ÷ D and down by (r − D) s ÷ D.
    let face = solid.faces[canopy[0]];
    let s_under = edge - (pad + centre_up);
    let share = |h: f32| {
        let d = (s_under * s_under + h * h).sqrt();
        ((radius - d).max(0.0) * h / d, (radius - d).max(0.0) * s_under / d)
    };
    let h = (1..400).map(|k| k as f32 * 0.005).max_by(|a, b| share(*a).0.total_cmp(&share(*b).0)).unwrap();
    let low: Vec<glam::Vec3> =
        [face.a, face.b, face.c].into_iter().filter(|p| (p.z - edge).abs() < 0.01).collect();
    assert_eq!(low.len(), 2, "a face standing on its lower edge");
    let foot = (low[0] + low[1]) / 2.0;
    let at = foot + face.normal * h - glam::Vec3::Z * s_under;
    let p = push(at, at, radius, &glass, false, None);
    let (out, down) = share(h);
    eprintln!(
        "ring {ring:.2}, its edge {:.2} over the pad, the room's floor {:.2}; the pair {radius:.2} about a \
         centre {centre_up:.2} over the pad, {over:.2} over the edge at the ring; top speed {speed:.2}, \
         {:.3} a frame; the canopy's push at h {h:.2}: {p} against the read's out {out:.3}, down {down:.3}; \
         nearest {nearest:.2}",
        edge - pad,
        floor - pad,
        speed / 60.0
    );
    assert!(over > 0.0, "its sphere reaches over the ring's lower edge: {over}");
    assert!((p.dot(face.normal) - out).abs() < 1e-3 && (-p.z - down).abs() < 1e-3, "{p}");
    assert!(out < speed / 60.0, "the outward share at most {out} a frame, under its step");
    assert!(nearest < 1.0, "and it slides under the ring to the pod: {nearest}");
}

/// C02 Mission 03's Small Warehouse holds the warbot the mission is about, `22mwlk1`, logical
/// id 28: a medium walker placed standing on the warehouse's floor, its feet at 36.63 on the
/// floor face at 36.62, its origin 3.0 m over it.
///
/// The recording shows it upright on its legs, taller than the hero, in the briefing and in
/// play ("Let's Play - Parkan: Iron Strategy, Part 4", 1:43 and 15:13–15:15, every frame at
/// 60 fps). The warehouse's ceiling is 6.3–7.5 m over the floor. What the pair pushes out is the
/// walker's node sphere, 3.92 about a centre 0.62 under its origin, which tops out 6.34 up and
/// barely reaches the ceiling's lowest faces; and whatever a ceiling presses, the ground contact
/// lifts back in the same frame (docs/24, "Collision between objects"). Pushed out as its 5.87 m
/// agent sphere, with the contact before the push, it went down 2.85 m, its hull at the floor and
/// its legs through it.
#[test]
#[ignore = "needs the game install"]
fn c02_m03s_warehouse_warbot_is_drawn_on_its_legs_under_the_ceiling() {
    let mut play = campaign_play(gamedir::C02_MISSION_03);
    let t = (0..play.units.len()).find(|&t| play.units[t].logical_id == 28).expect("the warbot, id 28");
    fn robot(play: &parkan_world::play::Play, t: usize) -> &parkan_world::hero::Robot {
        &play.robots.iter().find(|(r, _)| *r == t).unwrap().1
    }
    let placed = robot(&play, t).walker.body.position;
    let floor = play.ground.below(placed.x, placed.y, placed.z).expect("the warehouse's floor").point.z;
    assert!((placed.z - floor - 3.04).abs() < 0.1, "placed standing: {} over {floor}", placed.z);
    let (mut drawn_lowest, mut posed_lowest, mut body_lowest) = (f32::MAX, f32::MAX, f32::MAX);
    for _ in 0..(10 * 60) {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let r = robot(&play, t);
        body_lowest = body_lowest.min(r.walker.body.position.z - floor);
        drawn_lowest = drawn_lowest.min(r.walker.drawn(r.time_ms).0.z - floor);
        // What the renderer draws: the chassis's root node as the tick posed it.
        let chassis = r.chassis_part;
        let root = play.battle.combat.targets[t].parts[chassis].nodes[0].translation[2] as f32;
        posed_lowest = posed_lowest.min(root - floor);
    }
    assert!(drawn_lowest > 2.9, "drawn {drawn_lowest:.2} m over its floor, its legs through it");
    assert!(posed_lowest > 2.9, "posed {posed_lowest:.2} m over its floor, its legs through it");
    // So is the body the simulation holds, in every frame: the contact comes after the push.
    assert!(body_lowest > 2.9, "its body is pressed to {body_lowest:.2} m over its floor");
    let at = robot(&play, t).walker.body.position;
    assert!(at.truncate().distance(placed.truncate()) < 3.0, "and it stays where it stood: {at}");
    eprintln!(
        "the warbot is drawn {drawn_lowest:.2} m over its floor at the lowest; its body is held {:.2}",
        at.z - floor
    );
}

/// A tower's gun mast stands in the ground until its class-29 item raises it.
///
/// Nothing files that item: `CBuilding` looks for doors and control pods and no other class
/// (`Terrain.dll:0x100583a2`), while the component factory puts **every** class it builds in
/// the controller's timed list (`Control.dll:0x1002d70a`), which the time driver steps. Left
/// unstepped, the Small Tower's `o07` node stays at the rest pose its mesh's frame 0 gives
/// it, 10.4 m below where frame 4 puts it — and the turret, guns, radar and deflector that
/// hang on nodes of that mast stay buried with it.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_tower_raises_its_gun_mast_out_of_the_ground_and_leaves_it_up() {
    use parkan_formats::mission;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let tower = object_target(&play, &m, "mtow01.dat");

    let building = play.buildings.iter().find(|b| b.target == tower).expect("the tower is a building");
    // Two items run by themselves: the second computer, which `CBuilding` never switches
    // (`Terrain.dll:0x1005858e`), turning its node 10 round for ever, and the mast.
    let nodes: Vec<Vec<i32>> =
        building.running.iter().map(|i| i.channels.iter().map(|c| c.node).collect()).collect();
    assert_eq!(nodes, vec![vec![10], vec![1, 2, 3, 13]], "node 10, and the arm's three nodes and the mast");

    // The mast (node 13) and everything standing on it: the turret is part 1.
    let z = |play: &parkan_world::play::Play, part: usize, node: usize| {
        play.battle.combat.targets[tower].parts[part].nodes[node].translation[2] as f32
    };
    let (mast, turret) = (z(&play, 0, 13), z(&play, 1, 0));
    while play.hero.time_ms < 6000.0 {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let up = z(&play, 0, 13) - mast;
    assert!((up - 10.37).abs() < 0.1, "frame 0 to frame 4 lifts the mast 10.4 m: {up}");
    let carried = z(&play, 1, 0) - turret;
    assert!((carried - up).abs() < 0.1, "and the turret rides it: {carried}");

    // It holds there: the record's word bounces, and the place set's first tick has replaced it
    // with 1, open and stop (`Behavior.dll:0x1001982b`, `buildings::started`).
    let held = z(&play, 0, 13);
    while play.hero.time_ms < 20_000.0 {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    assert!((z(&play, 0, 13) - held).abs() < 0.2, "the mast stays up: {}", z(&play, 0, 13));
    eprintln!("the mast rises {up:.2} m and holds");
}

/// A building's bubble is its **construction sphere**, not its agent's. The device manager's
/// slot 12 (`Control.dll:0x1002c500`) asks the control system's owner for `IBuilding` and hands
/// a building's slot 15 the question (`Terrain.dll:0x1005c540`,
/// `CBuilding::GetConstructionSphere`); the collision object keeps the answer as a building's
/// second sphere and a round is swept against that one (`Control.dll:0x1001ffb3`,
/// `0x1001d6cd`). On the Small Tower it is 46.71 about the middle of the box round its ground
/// plan's outer ring, (0, 5.27, 2.73) in the model: the ring's ten points, each taken at z 0,
/// lie up to 41.71 from there and the routine adds 5 (docs/24, "A building's second is its
/// construction sphere"). Its agent's sphere, the parts' header spheres joined, is another.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_light_towers_bubble_is_its_construction_sphere_and_a_round_stops_on_it() {
    use glam::Vec3;
    use parkan_formats::mission;
    use parkan_sim::combat::Event;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let tower = object_target(&play, &m, "mtow01.dat");
    let placed = m.objects.iter().find(|o| o.path.to_ascii_lowercase().ends_with("mtow01.dat")).unwrap();
    let (sin, cos) = placed.rotation.sin_cos();
    let model = Vec3::new(0.0, 5.27, 2.73);
    let expected = Vec3::from_array(placed.position)
        + Vec3::new(cos * model.x - sin * model.y, sin * model.x + cos * model.y, model.z);

    let target = &play.battle.combat.targets[tower];
    let (centre, radius) = target.bubble_sphere();
    assert!((radius - 46.71).abs() < 0.01, "the ring's reach and 5: {radius}");
    assert!(centre.distance(expected) < 0.05, "about the ground plan's middle: {centre} against {expected}");
    let (agent, agent_radius) = target.agent_sphere;
    assert!(agent.distance(centre) > 1.0 && (agent_radius - radius).abs() > 1.0, "not the agent's");
    assert!(target.shield.is_some(), "the tower carries a shield");

    // A laser bolt from 70 m straight over the centre stops on the bubble, 46.71 up, well over
    // the tower's hull and its raised mast.
    let laser = play.hero.robot.rounds[2].expect("the battle laser's round");
    let muzzle = centre + Vec3::Z * 70.0;
    play.battle.combat.fire(laser, None, muzzle, -Vec3::Z, Vec3::ZERO, 1.0, None).unwrap();
    let mut flash = None;
    for _ in 0..120 {
        for e in play.tick(1000.0 / 60.0, [0.0; 2]) {
            if let Event::ShieldHit { target: t, point } = e
                && t == tower
            {
                flash.get_or_insert(point);
            }
        }
    }
    let point = flash.expect("the round meets the tower's bubble");
    assert!(
        (point.distance(centre) - radius).abs() < 0.2,
        "on the sphere: {} from its centre",
        point.distance(centre)
    );
    eprintln!("bubble {radius:.2} about {centre}; the agent's sphere {agent_radius:.2} about {agent}");
}

/// A round a bubble stops plays its `.exp`'s **slot 11**, the `sh` surface's: its contact
/// record is the object, node −2 and the sector, with no face (`Control.dll:0x1000d23f`–
/// `0x1000d283`, the static `{0, −2, −1, −1, −1}` its initialiser `0x1000d8c0` writes), and the
/// damage stage gives such a record surface 10 (`0x10011487`, `0x1001150b`). Its axis is the
/// record's own vector, the unit vector from the bubble's centre to the hit that the sector pick
/// writes back (`0x1002c5da`–`0x1002c601`, `0x1002c84e`, `0x1002c9fd`). Every one of the 50
/// `.exp` that name a slot 11 plays there an effect throwing `NE_Plzm02_W`'s white stars
/// (docs/10, "Snow"); the hero's laser's `bl_h_01` plays `exp_Hsh_las`, where its slot 0 is
/// `exp_Hmt_las`. C02 Mission 04's Light Tower, its bubble struck 20 m off the top.
#[test]
#[ignore = "needs the game install"]
fn a_round_a_bubble_stops_plays_its_explosions_shield_slot_along_the_bubbles_normal() {
    use glam::Vec3;
    use parkan_formats::mission;
    use parkan_sim::combat::Event;
    use parkan_world::fx::Owner;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let tower = object_target(&play, &m, "mtow01.dat");
    let (centre, radius) = play.battle.combat.targets[tower].bubble_sphere();

    let laser = play.hero.robot.rounds[2].expect("the battle laser's round");
    let muzzle = centre + Vec3::new(20.0, 0.0, 70.0);
    play.battle.combat.fire(laser, None, muzzle, -Vec3::Z, Vec3::ZERO, 1.0, None).unwrap();
    let mut stopped = None;
    for _ in 0..120 {
        for e in play.tick(1000.0 / 60.0, [0.0; 2]) {
            if let Event::Struck { target: Some(t), node: None, point, .. } = e
                && t == tower
            {
                stopped.get_or_insert(point);
            }
        }
        if stopped.is_some() {
            break;
        }
    }
    let point = stopped.expect("the bubble stops the bolt");
    assert!((point.distance(centre) - radius).abs() < 0.2, "on the sphere: {}", point.distance(centre));
    let started: Vec<_> = play
        .fx
        .instances
        .iter()
        .filter(|(o, i)| *o == Owner::World && i.frame.origin.distance(point) < 0.5)
        .map(|(_, i)| i)
        .collect();
    let names: Vec<&str> = started.iter().map(|i| i.effect.name.as_str()).collect();
    assert_eq!(names, ["exp_Hsh_las"], "the shield slot, not slot 0's exp_Hmt_las");
    let normal = (point - centre).normalize();
    let axis = started[0].frame.axes[0].normalize();
    assert!(axis.dot(normal) > 0.999, "along the bubble's normal {normal}, not the bolt's way back: {axis}");

    // Its stream throws the stars: NE_Plzm02_W, 0.1 m growing to 0.5, within 5 m of the hit.
    for _ in 0..12 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let mut out = Vec::new();
    for (_, i) in play.fx.instances.iter().filter(|(_, i)| i.effect.name == "exp_Hsh_las") {
        i.sprites(play.hero.time_ms, true, &mut out);
    }
    let stars: Vec<_> = out.iter().filter(|s| s.material.eq_ignore_ascii_case("NE_Plzm02_W")).collect();
    assert!(!stars.is_empty(), "the white stars are drawn 0.2 s on");
    assert!(stars.iter().all(|s| s.centre.distance(point) < 5.0 * 3f32.sqrt() + 0.01), "{stars:?}");
    eprintln!("{} stars 0.2 s after the hit, the bubble's normal {normal}", stars.len());
}

/// A round a blast takes in the air plays its `.exp`'s **slot 11** too, standing on end. Its
/// contact record names no object: `{0, −2, −1, −1, −1}` and the vector (0, 0, 1), which its
/// collision object is made with (`Control.dll:0x1001f3ae`, `0x1001fa80`, `0x1001fdc0`) and every
/// collision pass puts back before it sweeps (`0x1001c0b4`–`0x1001c10f`); and the damage stage
/// gives a record with no object surface 10 (`0x1001147e`, `0x1001150b`). The hero's missile,
/// taken over the ground by another's 7 m, plays `exp_Hsh_mis`, not slot 0's `exp_Hst_mis`. *The
/// control* is the end of a range, which finds the same record: the plasma rifle's
/// `bp_h_01_end.exp` names no slot 11, as none of the 58 does, and plays slot 0's `pls_h_end`
/// along its flight, its placement 0.
#[test]
#[ignore = "needs the game install"]
fn a_round_a_blast_takes_in_the_air_plays_its_explosions_shield_slot_on_end() {
    use glam::Vec3;
    use parkan_sim::combat::Event;
    use parkan_world::fx::Owner;

    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let kind = |play: &parkan_world::play::Play, name: &str| {
        play.battle.combat.kinds.iter().position(|k| k.name.eq_ignore_ascii_case(name)).expect("the round")
    };
    let (missile, plasma) = (kind(&play, "bm_h_01"), kind(&play, "bp_h_01"));
    // Open ground near the hero, no unit within 20 m of it.
    let hero = play.eye().position;
    let struck = (0..256)
        .map(|k| (hero[0] + 20.0 * (k % 16 - 8) as f32, hero[1] + 20.0 * (k / 16 - 8) as f32))
        .filter_map(|(x, y)| Some(Vec3::new(x, y, play.ground.landscape_top(x, y)?)))
        .find(|p| play.battle.combat.targets.iter().all(|t| t.centre.distance(*p) > t.radius + 20.0))
        .expect("open ground");
    play.battle.combat.fire(missile, None, struck + Vec3::Z * 2.0, -Vec3::Z, Vec3::ZERO, 1.0, None).unwrap();
    play.battle.combat.fire(missile, None, struck + Vec3::Z * 4.0, Vec3::X, Vec3::ZERO, 1.0, None).unwrap();
    let mut blown = None;
    for _ in 0..20 {
        for e in play.tick(1000.0 / 60.0, [0.0; 2]) {
            if let Event::Blown { point, .. } = e {
                blown.get_or_insert(point);
            }
        }
        if blown.is_some() {
            break;
        }
    }
    let point = blown.expect("the first missile's blast takes the second");
    let started = |play: &parkan_world::play::Play, point: Vec3| -> Vec<(String, Vec3)> {
        play.fx
            .instances
            .iter()
            .filter(|(o, i)| *o == Owner::World && i.frame.origin.distance(point) < 0.05)
            .map(|(_, i)| (i.effect.name.clone(), i.frame.axes[0].normalize()))
            .collect()
    };
    let went = started(&play, point);
    assert_eq!(went.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["exp_Hsh_mis"], "slot 11");
    assert!(went[0].1.dot(Vec3::Z) > 0.999, "on end, not along its flight: {}", went[0].1);

    // The control: the plasma rifle's range out, 150 m on, up and toward the map's middle.
    let (lo, hi) = play.ground.bounds();
    let middle = Vec3::new((lo[0] + hi[0]) / 2.0 - struck.x, (lo[1] + hi[1]) / 2.0 - struck.y, 0.0);
    let aim = (middle.normalize() + Vec3::Z * 0.5).normalize();
    // The second missile's own blast, made at its next step, first.
    play.tick(1000.0 / 60.0, [0.0; 2]);
    let id = play.battle.combat.fire(plasma, None, struck + Vec3::Z * 4.0, aim, Vec3::ZERO, 1.0, None);
    id.expect("the plasma leaves");
    let mut out = None;
    for _ in 0..90 {
        for e in play.tick(1000.0 / 60.0, [0.0; 2]) {
            match e {
                Event::Exploded { kind, point, at_range: true, .. } if kind == plasma => {
                    out.get_or_insert(point);
                }
                Event::Struck { round, .. } | Event::Gone { round } if round.kind == plasma => {
                    panic!("it struck, or left the map, at {}", round.position)
                }
                _ => {}
            }
        }
        if out.is_some() {
            break;
        }
    }
    let went = started(&play, out.expect("its range ends in the air"));
    assert_eq!(went.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["pls_h_end"], "slot 0");
    assert!(went[0].1.dot(aim) > 0.999, "along its flight: {}", went[0].1);
}

/// C02 Mission 04's Light Towers, taken at their pods by the hero on foot. The pod's opening
/// for the player's own unit switches the view by the building's Type, and a medium or large
/// tower goes to state 6, its manual control, unless its first class-1 item, the turret, has
/// no life left (`iron3d.dll:0x10062bc0`, `0x10033e40`; docs/27, "Capture" and "What the modes
/// show"). The mode's handler hands the tower's guns to the player as a take hands a bot's
/// (docs/40, "What a bunker's guns do in command mode"). The recording's player is at the
/// valley tower's gun a second after *"Building is captured"*, shoots tanks with it and leaves
/// with Esc to the pod room ("Let's Play - Parkan: Iron Strategy, Part 4", 26:04–26:14.5), and
/// at the plateau tower's at 37:23.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_light_tower_taken_at_its_pod_hands_the_player_its_guns() {
    use parkan_formats::mission;
    use parkan_world::play::{Mode, Play};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let tower = object_target(&play, &m, "mtow02.dat");
    let player = play.player_clan;
    let tick = |play: &mut Play, mouse: [f32; 2]| {
        play.update_input();
        play.tick(1000.0 / 60.0, mouse);
    };
    fn aim(play: &Play, t: usize) -> [f32; 3] {
        play.emplacements.iter().find(|(e, _)| *e == t).expect("the tower carries guns").1.rig.aim
    }
    // The mast up first, as the recording's tower stood.
    for _ in 0..(6 * 60) {
        tick(&mut play, [0.0; 2]);
    }
    assert!(play.stand_on_pod(tower));
    tick(&mut play, [0.0; 2]);
    let hero_eye = play.eye().position;
    for _ in 0..(10 * 60) {
        tick(&mut play, [0.0; 2]);
        if play.units[tower].clan == Some(player) {
            break;
        }
    }
    assert_eq!(play.units[tower].clan, Some(player), "the pod takes the tower");
    assert_eq!(play.mode(), Mode::Manual(tower), "and opens its manual control");
    assert_eq!(play.driven_target(), Some(tower), "the view's own unit is the tower");
    let eye = play.eye().position;
    let top = play.battle.combat.targets[tower].position.z;
    assert!(eye.z > top + 10.0, "the eye is the turret's, up the mast: {eye} over the tower at {top}");
    assert!(eye.distance(hero_eye) > 10.0, "not the hero's: {eye} and {hero_eye}");

    // Its turret follows the mouse, as a boarded bot's does (`m1.tbl`: mouse X is the turret's
    // yaw, the table a tower's chassis names none of and the reader falls back to, docs/14).
    let mut before = aim(&play, tower);
    let mut turned = 0.0;
    for _ in 0..60 {
        tick(&mut play, [20.0, 0.0]);
        // Tick by tick, as the yaw wraps.
        let change = aim(&play, tower)[0] - before[0];
        turned += (change - change.round()).abs();
        before = aim(&play, tower);
    }
    assert!(turned > 0.2, "the mouse turns its turret: {turned}");

    // Z zooms its camera, the building record's own zoom in view state 6, stepped 0.1 a frame
    // to 0.2 by the building records' update, and slows the mouse to half (docs/30, "The zoom").
    let press = |play: &mut Play, command: &str| {
        let eye = play.own_eye();
        let view = parkan_world::play::View {
            eye: eye.position,
            look: eye.forward,
            view_proj: glam::Mat4::IDENTITY,
            shift: false,
        };
        play.command(command, &view);
    };
    let wide = play.eye().fov_x;
    press(&mut play, parkan_formats::controls::CMD_JAMES_ZOOM_MODE);
    for _ in 0..30 {
        tick(&mut play, [0.0; 2]);
    }
    let narrow = play.eye().fov_x;
    assert!((narrow - 0.2).abs() < 0.05, "Z zooms the tower's camera from {wide} to 0.2: {narrow}");
    assert!((play.driving.as_ref().unwrap().pilot.sensitivity - 0.5).abs() < 1e-6, "the mouse at half");
    press(&mut play, parkan_formats::controls::CMD_JAMES_ZOOM_MODE);
    for _ in 0..30 {
        tick(&mut play, [0.0; 2]);
    }
    assert!((play.eye().fov_x - wide).abs() < 0.05, "and back out: {}", play.eye().fov_x);

    // The button fires its guns, and each stroke of the cannon's barrel plays its report:
    // `L152mmMC`'s load group hangs `gun_can152_fx` on the barrel's point, in time mode 4 on the
    // node the barrel channel plays (docs/29, "What a shot plays").
    let rounds = |play: &Play| play.battle.combat.rounds.len();
    let (mut most, before) = (0, rounds(&play));
    play.cues.clear();
    play.key("SCAN_LMOUSE", true);
    for _ in 0..(3 * 60) {
        tick(&mut play, [0.0; 2]);
        most = most.max(rounds(&play));
    }
    play.key("SCAN_LMOUSE", false);
    assert!(most > before, "its guns fire at the button: {before} rounds, then at most {most}");
    let sounds: Vec<String> = play.cues.iter().map(|c| c.sound.to_ascii_lowercase()).collect();
    assert!(sounds.iter().any(|s| s.starts_with("gun_can")), "the cannon sounds as it fires: {sounds:?}");

    // Esc (`CMD_ROLLBACK_STATE`, 6 → 0) gives the guns back to its AI and the view to the hero,
    // still on the pod.
    assert!(play.roll_back());
    assert_eq!(play.mode(), Mode::OnFoot);
    assert_eq!(play.driven_target(), None);
    let back = play.eye().position;
    assert!(back.distance(hero_eye) < 1.0, "the hero's view again, on the pod: {back} and {hero_eye}");
    // Its AI picks a target of its own and looks at it; the mouse then turns nothing of it.
    for _ in 0..(2 * 60) {
        tick(&mut play, [0.0; 2]);
    }
    let still = aim(&play, tower);
    for _ in 0..60 {
        tick(&mut play, [20.0, 0.0]);
    }
    assert!((aim(&play, tower)[0] - still[0]).abs() < 0.2, "the mouse no longer turns it");

    // The valley tower with its turret shot off takes the hero's capture and opens nothing.
    // Its own repair would hand the turret its first points within a second, and the component
    // test asks only that it has some (docs/26, "Repair"), so here it has none to repair with.
    let valley = object_target(&play, &m, "mtow01.dat");
    play.economy.site_mut(valley).unwrap().repair = None;
    let turret = play.emplacements.iter().find(|(e, _)| *e == valley).unwrap().1.turret_part;
    play.battle.combat.targets[valley].parts[turret].life.as_mut().unwrap().hit(1, f32::MAX / 4.0);
    assert!(play.stand_on_pod(valley));
    for _ in 0..(10 * 60) {
        tick(&mut play, [0.0; 2]);
        if play.units[valley].clan == Some(player) {
            break;
        }
    }
    assert_eq!(play.units[valley].clan, Some(player), "the valley tower is taken");
    assert_eq!(play.mode(), Mode::OnFoot, "and, its turret gone, opens no manual control");
}

/// A building repairs itself (docs/26, "Repair"): its own repair system, switched on by its
/// takt's repair decision as it loses a turret or a gun, restores its rate a second to its nodes in
/// index order, each whole before the next takes a point, and a building's takes destroyed
/// nodes with the rest. So a tower whose turret is shot off rebuilds the turret first, then
/// one gun, then the other, as the player remembers C02 M04's plateau Light Tower doing: its
/// `mtow02` repairs 110 a second, its turret carries 3,506 and each `e_gun_fc_01` 6,000.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_light_tower_rebuilds_its_turret_and_then_its_guns_one_by_one() {
    use parkan_formats::mission;
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let tower = object_target(&play, &m, "mtow02.dat");
    let tick = |play: &mut Play| {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    };
    for _ in 0..(6 * 60) {
        tick(&mut play);
    }
    let (turret, socket) = play.machine(tower).and_then(|r| r.turret_life()).expect("a turret");
    let part = |play: &Play, p: usize| play.battle.combat.targets[tower].parts[p].life.clone().unwrap();
    let whole = |play: &Play, p: usize| part(play, p).nodes.iter().all(|n| n.life >= n.max);
    let gone = |play: &Play, p: usize| part(play, p).nodes.iter().all(|n| n.destroyed && n.hidden());
    let broken = |play: &Play| play.machine(tower).unwrap().guns.iter().filter(|g| g.broken).count();
    assert!(!play.economy.site(tower).unwrap().repairing, "whole, its repair system is off");

    // The turret shot off: its socket, what hangs on it and the guns it carries go with it.
    play.battle.combat.targets[tower].parts[turret].life.as_mut().unwrap().lose(socket, 1.0e9);
    for _ in 0..2 {
        tick(&mut play);
    }
    let guns = [2, 3];
    assert!(part(&play, turret).nodes[socket].hidden() && guns.iter().all(|&g| gone(&play, g)));
    assert!(broken(&play) >= 2, "its cannons silent");

    // All that is about 7% of the tower, over the 90% of its life a building's repair decision
    // asks for; but a turret or a gun under a fifth of its own turns it on by itself
    // (`Behavior.dll:0x1001c7d4`; docs/26, "C02 M04's two Light Towers").
    for _ in 0..30 {
        tick(&mut play);
    }
    assert!(play.economy.site(tower).unwrap().repairing, "93% of its life and no turret");
    assert!(gone(&play, guns[0]));

    // Each part whole in turn, the next untouched until then.
    let mut done: Vec<(usize, f64)> = Vec::new();
    let order = [turret, guns[0], guns[1]];
    for frame in 0..(200 * 60) {
        tick(&mut play);
        let t = f64::from(frame) / 60.0;
        let next = order[done.len()];
        if whole(&play, next) {
            done.push((next, t));
            if done.len() == order.len() {
                break;
            }
        }
        for &later in &order[done.len() + 1..] {
            assert!(gone(&play, later), "part {later} waits for part {next} at {t:.1} s");
        }
    }
    eprintln!("whole at {done:?}");
    assert_eq!(done.iter().map(|d| d.0).collect::<Vec<_>>(), order, "turret, then one gun, then the other");
    assert!(play.economy.site(tower).unwrap().repairing, "its repair system on");
    let (turret_s, gun_s) = (done[0].1, done[1].1 - done[0].1);
    assert!((25.0..45.0).contains(&turret_s), "3,506 at 110 a second: {turret_s:.1} s");
    assert!((45.0..70.0).contains(&gun_s), "6,000 at 110 a second: {gun_s:.1} s");
    assert!(!part(&play, turret).nodes[socket].hidden() && !gone(&play, guns[1]), "shown again");
    tick(&mut play);
    assert_eq!(broken(&play), 0, "and its guns fire again");
}

/// C02 M04's valley Light Tower, `mtow01`, weighed as the plateau's is (docs/26, "On C02 M04's
/// valley Light Tower"): its turret's 3,506, two `e_gun_fc_08` flamers of 8,000 and the radar dish
/// `e_gun_fs_14` of 8,000 hang on the turret's socket, 27,506 of the 329,509 the tower holds with
/// its deflector, so with all of it shot off the tower keeps 91.7%, and the plateau's `mtow02`
/// 92.8%. Both are over the 90% under which a building's life alone switches its repair on, and
/// both repair at once, for the turret that is gone (`Behavior.dll:0x1001c7d4`-`0x1001c985`). The
/// valley's 80 a second, against the plateau's 110, bring the turret back first and then the
/// first flamer.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_light_towers_repair_at_once_with_their_turrets_gone_and_over_90_percent_left() {
    use parkan_formats::mission;
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let tick = |play: &mut Play| {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    };
    for _ in 0..(6 * 60) {
        tick(&mut play);
    }
    let fraction = |play: &Play, t: usize| {
        let (l, f) = play.battle.combat.targets[t]
            .parts
            .iter()
            .filter_map(|p| p.life.as_ref())
            .fold((0.0, 0.0), |(l, f), life| (l + life.total(), f + life.full()));
        l / f
    };
    let mut kept = Vec::new();
    for name in ["mtow01.dat", "mtow02.dat"] {
        let tower = object_target(&play, &m, name);
        let full: f32 = play.battle.combat.targets[tower]
            .parts
            .iter()
            .filter_map(|p| p.life.as_ref())
            .map(|l| l.full())
            .sum();
        let (turret, socket) = play.machine(tower).and_then(|r| r.turret_life()).expect("a turret");
        play.battle.combat.targets[tower].parts[turret].life.as_mut().unwrap().lose(socket, 1.0e9);
        for _ in 0..30 {
            tick(&mut play);
        }
        kept.push((full, fraction(&play, tower)));
        assert!(play.economy.site(tower).unwrap().repairing, "{name}: its turret gone, its repair is on");
    }
    eprintln!("whole and kept: {kept:?}");
    assert!((kept[0].0 - 329_509.0).abs() < 2.0 && (kept[0].1 - 0.9165).abs() < 0.001, "{kept:?}");
    assert!((kept[1].0 - 325_509.0).abs() < 2.0 && (kept[1].1 - 0.9278).abs() < 0.001, "{kept:?}");

    // The valley tower's 80 a second bring the turret back in 44 s and the first flamer 100 s
    // after.
    let tower = object_target(&play, &m, "mtow01.dat");
    let (turret, _) = play.machine(tower).and_then(|r| r.turret_life()).unwrap();
    let whole = |play: &Play, p: usize| {
        play.battle.combat.targets[tower].parts[p]
            .life
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .all(|n| n.life >= n.max)
    };
    let (mut turret_s, mut gun_s) = (None, None);
    for frame in 0..(150 * 60) {
        tick(&mut play);
        let t = f64::from(frame) / 60.0;
        if turret_s.is_none() && whole(&play, turret) {
            turret_s = Some(t);
        }
        if turret_s.is_some() && whole(&play, turret + 1) {
            gun_s = Some(t);
            break;
        }
    }
    let (turret_s, gun_s) = (turret_s.expect("the turret back"), gun_s.expect("a flamer back"));
    eprintln!("the turret whole at {turret_s:.1} s, the first flamer at {gun_s:.1} s");
    assert!((38.0..50.0).contains(&turret_s), "3,506 at 80 a second: {turret_s:.1} s");
    assert!((90.0..112.0).contains(&(gun_s - turret_s)), "8,000 at 80 a second: {:.1} s", gun_s - turret_s);
}

/// A wheeled chassis rights its hull along the ground (docs/24, "The hull leans and rights
/// itself"): its states carry bits `0x30`, which stand the hull toward the averaged ground
/// normal by triple 5's share each step, and its contact points are placed through that pitch
/// and roll. Level, as the engine held every hull before, a small wheeled warrior sent at C02
/// M04's plateau Light Tower dipped its wheels under a floor overhanging the way down, was
/// lifted onto it and circled the entrance for good (reported from play, 2026-09-30); nose
/// down, it drives down the ramp to the pod 21 m below and takes the tower.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_small_wheeled_warrior_noses_down_the_plateau_towers_ramp_and_takes_it() {
    use parkan_formats::mission;
    use parkan_sim::orders::{CAPTURE, Order, Target};
    use parkan_world::factory::Project;
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let tower = object_target(&play, &m, "mtow02.dat");
    let id = play.units[tower].logical_id;
    let centre = play.battle.combat.targets[tower].position;
    let pod = play.capture_places().into_iter().find(|p| p.id == id).and_then(|p| p.pod).expect("its pod");
    let tick = |play: &mut Play| {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    };

    // The enemy's own small wheeled warrior, the player's here, 60 m north of the tower, whose
    // guns are taken off so that it lives to reach the pod.
    let path = "UNITS\\UNITS\\BATTLE\\24swele1.dat".to_owned();
    let data = gamedir::resolve(&game, &path).and_then(|p| std::fs::read(p).ok()).expect("24swele1.dat");
    let project = Project {
        path,
        name: String::new(),
        type_word: u32::from_le_bytes(data[4..8].try_into().unwrap()),
        chassis_size: 2,
        ore: 0.0,
        power: 0.0,
        lines: Vec::new(),
        sphere: None,
    };
    let spot = centre + glam::Vec3::new(0.0, 60.0, 0.0);
    let z = play.ground.below(spot.x, spot.y, 1.0e4).expect("ground north of the tower").point.z;
    let t = play.spawn(&project, play.player_clan, spot.with_z(z + 1.0), 0.0).expect("the warrior");
    play.emplacements.retain(|(e, _)| *e != tower);
    for _ in 0..60 {
        tick(&mut play);
    }
    let order = Order { code: CAPTURE, parameter: 0, target: Target::LogicId(id) };
    play.robots.iter_mut().find(|(rt, _)| *rt == t).unwrap().1.behaviour.order(&order);

    let (mut nosed, mut taken) = (0.0_f32, None);
    for s in 0..(120 * 60) {
        tick(&mut play);
        let body = &play.robots.iter().find(|(rt, _)| *rt == t).unwrap().1.walker.body;
        if body.position.z < pod.z + 15.0 {
            nosed = nosed.max(body.tilt[0]);
        }
        if play.units[tower].clan == Some(play.player_clan) {
            taken = Some(f64::from(s) / 60.0);
            break;
        }
    }
    let at = play.robots.iter().find(|(rt, _)| *rt == t).unwrap().1.walker.body.position;
    let taken = taken
        .unwrap_or_else(|| panic!("it never took the tower: at {at}, {:.1} from the pod", at.distance(pod)));
    assert!(nosed > 0.1, "nose down on the way down: {nosed:.3} rad");
    eprintln!("the tower taken {taken:.1} s after the order");
}

/// C02 Mission 03, *The Lost Key*: the enemy clan's planner, `c2m3e`'s, first takt. Its
/// `Problems0` counts its free minds and its factories and raises `PBM_ROBOT_NEEDED` for a
/// `ROBOT_BATTLEUNIT` by `SELECT_BEST_COMBAT`; the `_Start` pass finds the clan's
/// `BUILDING_PLANT` and hands it `ORDER_BUILDING_CONSTRUCT` to the end of its queue, with the
/// `SELECT_*` as the order's `TARGET_BY_NAME` (docs/15, "The planner", and docs/36,
/// "Production"). Its three `PBM_PLACE_PROTECT` raises put its warbots on patrol about the
/// places `Problems0` names, and `PBM_N_OPTIMAL_TRANSPORT` sends its transport out.
#[test]
#[ignore = "needs the game install"]
fn c02_m03s_enemy_planner_orders_its_factory_to_build_a_warbot() {
    use parkan_sim::orders;
    use parkan_sim::planner::{self, ROBOT_BATTLEUNIT, SELECT_BEST_COMBAT};
    use parkan_world::progress::ScriptOrder;

    let (mut p, _) = campaign_progression(gamedir::C02_MISSION_03);
    let enemy = 1_i64;
    let plant = -2147483608_i32;
    assert_eq!(p.progress.owner(plant), enemy as u32, "the enemy's Large Factory");
    let init: Vec<(i32, i32)> = std::mem::take(&mut p.orders).iter().map(|o| (o.id, o.order.code)).collect();
    assert_eq!(init, [(28, orders::SHUTDOWN)], "`Init` shuts one unit down and plans nothing");

    // One clan takt, which is the first thing after `Init` that plans anything.
    p.tick(100.0, |_| None);
    let given: Vec<ScriptOrder> = std::mem::take(&mut p.orders);
    let build = given.iter().find(|o| o.order.code == orders::CONSTRUCT).expect("a build order");
    assert_eq!(build.id, plant, "to its own Large Factory");
    assert_eq!(build.order.parameter as u32, ROBOT_BATTLEUNIT);
    assert_eq!(build.order.target, orders::Target::Select(SELECT_BEST_COMBAT));
    assert_eq!(build.insert, orders::INSERT_TO_END, "to the end of the factory's queue");

    // What the takt left standing: the build, the three places and the transport.
    let planner = p.planner_of(enemy).expect("the enemy runs a script");
    let mut codes: Vec<u32> = planner.standing().map(|(_, q)| q.code).collect();
    codes.sort_unstable();
    assert_eq!(codes, [4, 6, 11, 11, 11], "one transport, one robot wanted, its three places");
    let robot = planner.standing().find(|(_, q)| q.code == 6).expect("PBM_ROBOT_NEEDED").1;
    assert_eq!(robot.name, "PBM_ROBOT_NEEDED");
    assert_eq!((robot.life, robot.drain), (25, 24), "raised 25/24, so it stands two takts");
    assert_eq!(robot.p, [ROBOT_BATTLEUNIT, 0, SELECT_BEST_COMBAT]);
    assert_eq!(robot.state, planner::ST_SOLVING, "the factory took the order");
    // The factory is the problem's own critical unit, and its idling is what ends the problem.
    assert_eq!(robot.counted().collect::<Vec<_>>(), [plant]);
    assert!(planner.critical.contains(&plant), "function 6 marked it `UNIT_CRITICAL`");
    assert_eq!(
        robot.actions.iter().map(|a| (a.action, a.target)).collect::<Vec<_>>(),
        [(planner::ACTION_NOTHING_DOING, plant)]
    );

    // Its patrols went to its own warbots, at the places `Problems0` names.
    let patrols: Vec<[f32; 3]> = given
        .iter()
        .filter(|o| o.order.code == orders::PATROL)
        .filter_map(|o| match o.order.target {
            orders::Target::Place(at) => Some(at),
            _ => None,
        })
        .collect();
    assert!(!patrols.is_empty(), "the place-protect problems put warbots on patrol");
    let places = [[1301.0, 1077.0, 0.0], [265.0, 1079.0, 0.0], [265.0, 1540.0, 0.0]];
    assert!(patrols.iter().all(|at| places.contains(at)), "at the places `Problems0` names: {patrols:?}");
    assert!(given.iter().any(|o| o.order.code == orders::TRANSPORT), "and its transport goes out");
}

/// And the order reaches the factory: its own design store ranks the designs of the type
/// asked for and the factory builds one, until the clan's minds run out and it stands idle
/// (docs/23, "The bot limit is the clan's mind count").
///
/// The store holds every design in `UNITS\UNITS\AI\`, and the clan may build the ones whose
/// every part its tree has researched (`ai.dll:0x10010f90`): for `c2m3e.trf` that is **11 of
/// the 59 warriors**, and seven of them are the files named for this mission, `23_*`.
/// `SELECT_BEST_COMBAT` ranks those by the strength formula (`0x1001099d`), and on the medium
/// level the draw falls among the first five (`6 − 4·fDifficulty` is 4): two Medium Wheels, a
/// Small Wheel, a Small Walker and a Small Flyer. The store's own best, the winged-missile
/// carriers, are out of this clan's reach. Each costs its design's ore, which its one Small
/// Mine has to dig: only the first is free.
#[test]
#[ignore = "needs the game install"]
fn c02_m03s_enemy_factory_turns_out_the_designs_its_tree_has_researched_until_its_minds_run_out() {
    use parkan_sim::planner::SELECT_BEST_COMBAT;
    use parkan_world::play::CLASS_ROBOT;

    const WARRIOR: u32 = 0x0100_8000;
    let mut play = campaign_play_at(gamedir::C02_MISSION_03, Some(1));
    let tick = 1000.0 / 30.0;
    let enemy = 1_i64;
    let placed = play.units.len();
    let plant = play.units.iter().position(|u| u.logical_id == -2147483608).expect("its Large Factory");
    assert!(play.factories.iter().any(|f| f.target == plant), "which the play knows as a factory");

    // The minds it starts with to spare, and every one of its robots lost since, each of which
    // frees its mind for the factory (docs/23, "The bot limit is the clan's mind count").
    let spare = play.free_minds(enemy);
    assert_eq!(spare, 3, "three minds to spare at the start");
    let holds = |play: &parkan_world::play::Play, t: usize| {
        play.units[t].clan == Some(enemy) && play.units[t].type_word & CLASS_ROBOT != 0
    };
    let mut alive: Vec<usize> =
        (0..placed).filter(|&t| holds(&play, t) && play.battle.combat.targets[t].alive).collect();
    let mut lost: Vec<f32> = Vec::new();

    let mut made: Vec<(f32, u32, u8, String)> = Vec::new();
    for step in 0..(150 * 30) {
        play.tick(tick, [0.0; 2]);
        while placed + made.len() < play.units.len() {
            let t = placed + made.len();
            let u = &play.units[t];
            assert_eq!(u.clan, Some(enemy), "made for the enemy clan");
            let size = play.robots.iter().find(|(rt, _)| *rt == t).map_or(0, |(_, r)| r.size_class);
            let file = play.units[t].path.rsplit('\\').next().unwrap().to_ascii_lowercase();
            made.push((step as f32 / 30.0, u.type_word, size, file));
            alive.push(t);
        }
        alive.retain(|&t| {
            let live = play.battle.combat.targets[t].alive;
            if !live {
                lost.push(step as f32 / 30.0);
            }
            live
        });
    }
    // It builds until the minds run out: the three to spare, then one for each unit lost, and
    // each of those only after its loss. What its enemies kill along its patrols' routes is
    // their affair; a fourth warbot with no loss before it is the factory overrunning its limit.
    assert!(made.len() >= spare, "the three it has minds for: {made:?}");
    for (k, m) in made.iter().enumerate().skip(spare) {
        let freed = lost.get(k - spare);
        assert!(
            freed.is_some_and(|&at| at < m.0),
            "warbot {k} on a mind a loss freed: {made:?}, lost {lost:?}"
        );
    }
    // A build holds its reservation only until its clan's next takt, and the mind reads free again
    // while the factory works on (docs/23, "The bot limit is the clan's mind count"): so what is on
    // the slip is counted by the reservation and not by the factory being busy.
    let reserved = play.reserved.get(&enemy).copied().unwrap_or(0);
    assert_eq!(
        made.len() + reserved + play.free_minds(enemy),
        spare + lost.len(),
        "every mind freed is in a warbot, on the slip or still to come: {made:?}, lost {lost:?}"
    );
    assert!(made.iter().all(|m| m.1 & CLASS_ROBOT != 0), "every one a robot: {made:?}");
    // The free bot first, in the time a large factory takes over its chassis: 20 s for a small
    // one and 40 for a medium (docs/23, "Construction"). The two behind it are paid, and wait
    // on the mine's ore.
    let free = if made[0].2 == 3 { 35.0..50.0 } else { 15.0..30.0 };
    assert!(free.contains(&made[0].0), "the free one at {} s: {made:?}", made[0].0);
    assert!(made[1].0 > made[0].0 + 15.0, "and the paid ones dig for theirs: {made:?}");
    // With no loss in the last build's time the minds are all held and the factory stands idle.
    if lost.iter().all(|&at| at < 100.0) {
        assert_eq!(play.free_minds(enemy), 0, "the clan's minds are all held now: lost {lost:?}");
        let factory = play.factories.iter().find(|f| f.target == plant).unwrap();
        assert!(factory.idle(), "so the factory stands idle rather than queueing another");
    }

    let store = play.stores.get(&enemy).expect("the enemy's design store is loaded");
    assert!(store.designs.len() > 50, "the whole of UNITS\\UNITS\\AI: {}", store.designs.len());
    let ranked: Vec<String> =
        store.ranked(WARRIOR, SELECT_BEST_COMBAT).iter().map(|d| design_file(d)).collect();
    assert_eq!(ranked.len(), 11, "what c2m3e.trf has researched every part of: {ranked:?}");
    assert_eq!(ranked.iter().filter(|n| n.starts_with("23")).count(), 7, "{ranked:?}");
    let five = ["23_m2.dat", "23_m1.dat", "23_swhl1.dat", "23_swlk1.dat", "23_sfl1.dat"];
    assert_eq!(ranked[..5], five);
    assert!(made.iter().all(|m| five.contains(&m.3.as_str())), "each one of the five: {made:?}");
    let best = store.pick(WARRIOR, SELECT_BEST_COMBAT, 0).expect("a design");
    assert_eq!(best.chassis_size, 3, "the best combat design it may build is a Medium Wheel: {best:?}");
    assert!(best.ore > 100.0, "and it is not free: {} ore", best.ore);
}

/// One record of `preload.lda`, the design store as the game itself filled it: the file name,
/// the Type word, the size class, and the three floats at `+0x110`, `+0x114` and `+0x118`.
struct Preloaded {
    name: String,
    type_word: u32,
    size_class: u32,
    hit_points: f32,
    guns: f32,
    speed: f32,
}

/// `preload.lda` in the install's own directory, when the game has been run there: a count
/// and that many 0x124-byte records (`ai.dll:0x1001071b`–`0x10010765`, written every time a
/// clan loads its store). None on an install the game has not been played on.
fn preload_lda(game: &std::path::Path) -> Option<Vec<Preloaded>> {
    const RECORD: usize = 0x124;
    let data = std::fs::read(gamedir::resolve(game, "preload.lda")?).ok()?;
    let word = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap());
    let count = word(0) as usize;
    assert_eq!(data.len(), 4 + count * RECORD, "a count and that many records");
    let out = (0..count)
        .map(|i| {
            let at = 4 + i * RECORD;
            let path = &data[at..at + 0x104];
            let path = String::from_utf8_lossy(&path[..path.iter().position(|&b| b == 0).unwrap()]);
            Preloaded {
                name: path.rsplit('\\').next().unwrap().to_ascii_lowercase(),
                type_word: word(at + 0x108),
                size_class: word(at + 0x10c),
                hit_points: f32::from_bits(word(at + 0x110)),
                guns: f32::from_bits(word(at + 0x114)),
                speed: f32::from_bits(word(at + 0x118)),
            }
        })
        .collect();
    Some(out)
}

fn design_file(d: &parkan_world::factory::Design) -> String {
    d.project.path.rsplit('\\').next().unwrap().to_ascii_lowercase()
}

/// The two floats a strength multiplies, against the game's own. Each time a clan loads its
/// design store the game builds every scheme in `UNITS\UNITS\AI\` as a real object, reads it,
/// and writes the records out as `preload.lda` — looking for the file under the directory and
/// writing it beside the executable, so it is written every time and never read
/// (`ai.dll:0x100104e0`). On an install the game has been run on, the engine's store must hold
/// the same records in the same order: the Type and the size class of all of them, and for
/// every robot the life at full (property 54: the nodes' life over what the armour keeps, plus
/// the full shield) and the gun total (one round's damage a gun).
#[test]
#[ignore = "needs the game install"]
fn the_design_stores_figures_are_the_ones_the_game_wrote_into_preload_lda() {
    use parkan_world::factory::Store;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut play = campaign_play_at(gamedir::C03_MISSION_02, Some(0));
    let catalogue = play.research.catalogue(1).expect("Enm1's tree, c3m2e.trf");
    let store = Store::load(&game, &mut play.assembly, catalogue, 4).unwrap();
    let warriors = store.designs.iter().filter(|d| d.project.type_word == 0x0100_8000).count();
    assert_eq!(warriors, 59, "the 59 warrior designs of UNITS\\UNITS\\AI");

    let mut ranked: Vec<&parkan_world::factory::Design> =
        store.designs.iter().filter(|d| d.project.type_word == 0x0100_8000).collect();
    ranked.sort_by(|a, b| b.strength().total_cmp(&a.strength()));
    for (i, d) in ranked.iter().enumerate() {
        eprintln!(
            "{i:2} {:14} size {} hit points {:10.2} guns {:9.1} speed {:6.2} strength {:10.3} {}",
            design_file(d),
            d.size_class,
            d.hit_points,
            d.guns,
            d.speed,
            d.strength(),
            if d.researched { "researched" } else { "" }
        );
    }

    let Some(theirs) = preload_lda(&game) else {
        eprintln!("no preload.lda in this install: the game has not been run on it");
        return;
    };
    assert_eq!(theirs.len(), 77);
    // The order the game listed the directory in is the names' with their letters upper case.
    let robots: Vec<&Preloaded> = theirs.iter().filter(|r| r.type_word & 0x8000_0000 == 0).collect();
    assert_eq!(robots.len(), 70, "70 robots and 7 buildings");
    let order: Vec<String> = store.designs.iter().map(design_file).collect();
    let listed: Vec<String> = theirs.iter().map(|r| r.name.clone()).filter(|n| order.contains(n)).collect();
    assert_eq!(order, listed, "the store's order is the game's");
    let (mut worst_life, mut worst_speed) = (0.0_f32, 0.0_f32);
    for r in &robots {
        let d =
            store.designs.iter().find(|d| design_file(d) == r.name).unwrap_or_else(|| panic!("{}", r.name));
        assert_eq!(d.project.type_word, r.type_word, "{}", r.name);
        assert_eq!(u32::from(d.size_class), r.size_class, "{}", r.name);
        assert_eq!(d.guns, r.guns, "{}: one round's damage from each gun", r.name);
        worst_life = worst_life.max((d.hit_points - r.hit_points).abs() / r.hit_points);
        worst_speed = worst_speed.max((d.speed - r.speed).abs() / r.speed);
    }
    assert!(worst_life < 1e-6, "property 54 on all 70: the worst is {worst_life:e} off");
    // Property 145, the live top speed, is the constructor's own figure for the unit box.
    assert!(worst_speed < 1e-5, "property 145 on all 70: the worst is {worst_speed:e} off");
    eprintln!("the worst departures over the 70: life {worst_life:e}, speed {worst_speed:e}");
}

/// C03 Mission 02, *The Convoy*, on the easy level, as "Let's Play - Parkan: Iron Strategy,
/// Part 6" and "Part 6.5" play it. The recordings' target panel names two dozen of the enemy's
/// builds and every one is wheeled or tracked: *SWW* after *SWW* from one clan, and *MTW*,
/// *LTW* and *LWW* from the other. Neither is what a ranking of the whole store gives.
///
/// `Enm2`'s script asks `SELECT_SMALLEST`, which is the strongest design of a small chassis
/// the clan has researched — `23_swhl1`, a Small Wheel — and not the weakest in the store, an
/// unarmed small flyer. `Enm1`'s asks `SELECT_BEST_COMBAT` over a spread of 6, and its seven
/// are the six large tracked and wheeled designs its tree has researched and `m_stopper`, a
/// Medium Track; the store's own top seven, unresearched, would be the winged-missile
/// carriers.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_enemies_build_wheeled_and_tracked_warbots_on_the_easy_level() {
    use parkan_sim::planner::{SELECT_BEST_COMBAT, SELECT_SMALLEST};

    const WARRIOR: u32 = 0x0100_8000;
    let mut play = campaign_play_at(gamedir::C03_MISSION_02, Some(0));
    let placed = play.units.len();
    let tick = 1000.0 / 30.0;
    // (clan, design, size class, chassis type) of each unit made.
    let mut made: Vec<(i64, String, u8, u8)> = Vec::new();
    for _ in 0..(100 * 30) {
        play.tick(tick, [0.0; 2]);
        while placed + made.len() < play.units.len() {
            let t = placed + made.len();
            let u = &play.units[t];
            let file = play.units[t].path.rsplit('\\').next().unwrap().to_ascii_lowercase();
            made.push((u.clan.unwrap(), file, u.designation.size_class, u.designation.chassis_type));
        }
    }
    eprintln!("made: {made:?}");

    // What each clan may build: 44 of the 59 warrior designs, its tree's researched parts.
    for clan in [1_i64, 2] {
        let store = play.stores.get(&clan).unwrap_or_else(|| panic!("clan {clan}'s store"));
        let may = store.designs.iter().filter(|d| d.project.type_word == WARRIOR && d.researched).count();
        assert_eq!(may, 44, "clan {clan}");
    }

    // Enm2: one design every time, a small wheeled warbot.
    let enm2 = &play.stores[&2];
    for draw in 0..3 {
        let pick = enm2.pick(WARRIOR, SELECT_SMALLEST, draw).expect("a design");
        assert!(pick.path.to_ascii_lowercase().ends_with("23_swhl1.dat"), "{}", pick.path);
    }
    let first = made.iter().find(|m| m.0 == 2).expect("Enm2 builds within 100 s");
    assert_eq!((first.1.as_str(), first.2, first.3), ("23_swhl1.dat", 2, 3), "small, wheeled");
    assert!(made.iter().filter(|m| m.0 == 2).all(|m| m.1 == "23_swhl1.dat"), "{made:?}");

    // Enm1: the draw falls among seven, four large tracked, two large wheeled, one medium tracked.
    let enm1 = &play.stores[&1];
    let seven: Vec<String> =
        enm1.ranked(WARRIOR, SELECT_BEST_COMBAT).iter().take(7).map(|d| design_file(d)).collect();
    assert_eq!(
        seven,
        ["ai_lt_10.dat", "32_l2.dat", "ai_l2.dat", "ai_lt_21.dat", "32_l1.dat", "ai_l1.dat", "m_stopper.dat"]
    );
    let builds: Vec<&(i64, String, u8, u8)> = made.iter().filter(|m| m.0 == 1).collect();
    assert!(!builds.is_empty(), "Enm1 builds within 100 s");
    for b in builds {
        assert!(seven.contains(&b.1), "one of its seven: {b:?}");
        assert!(matches!(b.3, 3 | 4), "wheeled or tracked, never a walker or a flyer: {b:?}");
    }
    let stopper = enm1.designs.iter().find(|d| design_file(d) == "m_stopper.dat").unwrap();
    assert_eq!(stopper.size_class, 3, "a medium chassis, the recordings' MTW");
}

/// C03 Mission 02's `Enm1` on the planner's own terms, with nothing but its script running
/// (docs/15, "What ends a problem" and "The planner"). Its `PBM_ROBOT_NEEDED_Start` attaches
/// the factory as its problem's critical unit and files `ACTION_NOTHING_DOING` on it; nothing
/// builds here, so at the next takt the action has come true, the drain retires the problem
/// and lets the factory go, with no order, and `Problems0` raises the want afresh in that same
/// takt. Then the player takes `Enm1`'s generator: `Fort_Captured` raises
/// `PBM_BUILDING_INF_CAPTURE` at 0.8, the clan has no capturer — its two warbots are medium
/// — and that problem's handlers ask for a robot at 0.801 by `SELECT_FASTEST`. The raise
/// meets the standing 0.52 problem and **takes it over**, weight and `SELECT_*` both, and
/// `Problems0`'s own raise, now the lighter, no longer does anything to it.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_enemy_1s_robot_problem_ends_with_its_factory_idle_and_a_heavier_want_takes_it_over() {
    use parkan_sim::orders;
    use parkan_sim::planner::{self, SELECT_BEST_COMBAT, SELECT_FASTEST};
    use parkan_world::progress::Progression;

    let (mut p, _) = campaign_progression_at(gamedir::C03_MISSION_02, 0);
    let enm1 = 1_i64;
    let (plant, generator) = (0x8000_0014_u32 as i32, 0x8000_0004_u32 as i32);
    assert_eq!((p.progress.owner(plant), p.progress.owner(generator)), (1, 1), "both Enm1's");
    let mut now = 0.0;
    // The play refreshes every contact before each tick (`Play::refresh_contacts`); with nothing
    // building here the factory reads idle again, whatever build the last run started in it.
    let mut takt = |p: &mut Progression| {
        p.swept.clear();
        p.orders.clear();
        while !p.swept.contains(&enm1) {
            now += 100.0;
            p.progress.refresh(plant, parkan_sim::progression::Contact::default());
            p.tick(now, |_| None);
        }
    };
    let robot = |p: &Progression| {
        let found = p.planner_of(enm1).unwrap().standing().find(|(_, q)| q.code == 6);
        found.map(|(_, q)| q.clone()).expect("PBM_ROBOT_NEEDED")
    };
    let to_plant = |p: &Progression| -> Vec<i32> {
        p.orders.iter().filter(|o| o.id == plant).map(|o| o.order.code).collect()
    };

    takt(&mut p);
    let first = robot(&p);
    assert_eq!((first.weight, first.p[2], first.state), (0.52, SELECT_BEST_COMBAT, planner::ST_SOLVING));
    assert_eq!((first.counted().collect::<Vec<_>>(), first.life), (vec![plant], 25));
    assert_eq!(to_plant(&p), [orders::CONSTRUCT]);

    // The takt after: let go, with no order of its own, and ordered again. The record is a new
    // one.
    takt(&mut p);
    assert_eq!(to_plant(&p), [orders::CONSTRUCT]);
    assert_eq!(robot(&p).life, 25, "raised afresh, not the old one reloaded");

    // The generator changes hands, and its old owner's SuperAI is told.
    p.progress.captured(generator, 0);
    p.fort_captured(enm1, generator);
    takt(&mut p);
    let wanted = robot(&p);
    assert!((wanted.weight - 0.801).abs() < 1e-6, "0.8 and a thousandth: {}", wanted.weight);
    assert_eq!(wanted.p[2], SELECT_FASTEST, "the heavier want's own third parameter");
    let capture = p.planner_of(enm1).unwrap().standing().find(|(_, q)| q.code == 14).map(|(_, q)| q.clone());
    let capture = capture.expect("PBM_BUILDING_INF_CAPTURE");
    assert_eq!((capture.weight, capture.state, capture.drain), (0.8, planner::ST_SOLVING, 0));
    // It stands that way: `Problems0` goes on raising at 0.52 and is not heard.
    for _ in 0..5 {
        takt(&mut p);
        let still = robot(&p);
        assert!(still.weight > 0.8 && still.p[2] == SELECT_FASTEST, "{} {}", still.weight, still.p[2]);
    }
    // And nothing ends it. With no capturer `PBM_BUILDING_INF_CAPTURE_Start` sets `ST_SOLVING`
    // and returns before the two `fn27` calls at its end, and its `_Continue` files none: the
    // problem is raised 1 / 0 and holds no critical unit, so it has no action to come true, no
    // life to run out and no unit whose loss would end it. The generator back in the clan's
    // hands changes nothing, and the clan goes on asking for its fastest design.
    assert!(capture.actions.is_empty(), "{:?}", capture.actions);
    p.progress.captured(generator, enm1);
    for _ in 0..4 {
        takt(&mut p);
    }
    assert!(p.planner_of(enm1).unwrap().standing().any(|(_, q)| q.code == 14), "it stands");
    assert_eq!(robot(&p).p[2], SELECT_FASTEST);
}

/// What a problem's retiring gives its units (`ai.dll:0x100050f0`, `0x10003e80`): order 9,
/// replacing, to a robot; and nothing to a building, whose logical id carries the top bit and
/// which the routine's sign test passes over (`js` at `0x10003ea3`).
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_order_a_problem_lets_go_with_goes_to_its_robot_and_not_to_its_factory() {
    use parkan_sim::orders;
    use parkan_sim::planner::RELEASE_ORDER;

    let (mut p, _) = campaign_progression_at(gamedir::C03_MISSION_02, 0);
    let plant = 0x8000_0014_u32 as i32;
    let enm1 = p.others.iter().position(|o| o.clan == 1).expect("Enm1 runs c3m2e");
    let warbot = 6;
    assert_eq!(p.progress.owner(warbot), 1);
    p.orders.clear();

    // A problem holding the clan's warbot and its factory, retired.
    let planner = &mut p.others[enm1].planner;
    let slot = planner.raise("PBM_TEST", 99, 0.9, 1, 0, [1, 2, 3]);
    planner.running = Some(slot);
    planner.attach(warbot, Some(false));
    planner.attach(plant, Some(false));
    planner.running = None;
    planner.retire(slot);

    p.swept.clear();
    let mut now = 0.0;
    while !p.swept.contains(&1) {
        now += 100.0;
        p.tick(now, |_| None);
    }
    let given: Vec<(i32, i32)> = p
        .orders
        .iter()
        .filter(|o| o.order.code == RELEASE_ORDER)
        .inspect(|o| assert_eq!(o.insert, orders::INSERT_REPLACE))
        .map(|o| (o.id, o.order.code))
        .collect();
    assert_eq!(given, [(warbot, RELEASE_ORDER)], "the robot refits, and the factory is left alone");
}

/// The one way a factory is let go with a build under way, its problem's life running out under
/// it (docs/15, "What ends a problem"): no order reaches it, so the build runs on. The want raised
/// again makes a new problem, whose `_Start` gives order 12 to the end of the list
/// (`Behavior.dll:0x10017936`): the design is drawn then and waits behind the build, and starts as
/// that one completes.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_factory_let_go_under_a_build_keeps_it_and_takes_the_next_order_behind_it() {
    const PBM_ROBOT_NEEDED: u32 = 6;

    let mut play = campaign_play_at(gamedir::C03_MISSION_02, Some(0));
    let plant = 0x8000_0014_u32 as i32;
    let factory = |play: &parkan_world::play::Play| {
        play.factories.iter().position(|f| play.units[f.target].logical_id == plant).unwrap()
    };
    let tick = 1000.0 / 30.0;
    let mut steps = 0;
    while play.factories[factory(&play)].build.is_none() {
        play.update_input();
        play.tick(tick, [0.0; 2]);
        steps += 1;
        assert!(steps < 30 * 30, "Enm1's first build is begun on its first takt");
    }
    let first = play.factories[factory(&play)].build.as_ref().unwrap().project.path.clone();
    for _ in 0..(5 * 30) {
        play.update_input();
        play.tick(tick, [0.0; 2]);
    }
    let progress = play.factories[factory(&play)].progress();
    assert!(progress > 0.0, "the free bot's clock runs");

    // Its life runs out: the problem is retired under the build.
    let p = play.progression.as_mut().unwrap();
    let enm1 = p.others.iter().position(|o| o.clan == 1).unwrap();
    let planner = &mut p.others[enm1].planner;
    let slot = planner.standing().find(|(_, q)| q.code == PBM_ROBOT_NEEDED).map(|(s, _)| s).unwrap();
    planner.retire(slot);

    // The next takt raises the want again and starts it: the factory has its build still, and
    // the new order behind it.
    let mut queued = None;
    for _ in 0..(10 * 30) {
        play.update_input();
        play.tick(tick, [0.0; 2]);
        let f = &play.factories[factory(&play)];
        assert_eq!(f.build.as_ref().map(|b| b.project.path.as_str()), Some(first.as_str()));
        if let Some(q) = f.queue.first() {
            queued = Some(q.path.clone());
            break;
        }
    }
    let queued = queued.expect("the new problem's order waits behind the build");
    let f = &play.factories[factory(&play)];
    assert!(f.progress() > progress, "and the build has gone on");
    assert_eq!(f.queue.len(), 1);

    // It completes, and the order behind it starts, with the design drawn when it was given.
    let mut started = false;
    for _ in 0..(70 * 30) {
        play.update_input();
        play.tick(tick, [0.0; 2]);
        let f = &play.factories[factory(&play)];
        if f.queue.is_empty() {
            assert_eq!(f.build.as_ref().map(|b| b.project.path.as_str()), Some(queued.as_str()));
            started = true;
            break;
        }
    }
    assert!(started, "the first build completes within its 60 s");
}

/// C03 Mission 02's capture want run in play (docs/15, "What ends a problem"). The hero takes
/// `Enm1`'s generator as the mission opens, as the player of Part 6 does at 44:16. `Fort_Captured`
/// raises `PBM_BUILDING_INF_CAPTURE` 1 / 0; the clan has no capturer, so its handlers ask for a
/// robot at 0.801 by `SELECT_FASTEST`, and that stands. The factory draws a small flyer, and **it
/// is never made**: with no generator the mine's batteries are flat inside half a minute, a mine
/// under a KPD of 0.1 zeroes what it holds (`Behavior.dll:0x1002cff6`), `Enm1` keeps no storage,
/// and its factory's one free bot is spent. The build stands at no ore, and `ACTION_NOTHING_DOING`
/// is false, for as long as the mission runs. So neither recording names an `Enm1` flyer. The
/// control is the same clan with its generator: three more warbots in the same four minutes.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_capture_want_stands_and_its_flyer_is_drawn_and_never_built() {
    use parkan_sim::planner::SELECT_FASTEST;
    const PBM_ROBOT_NEEDED: u32 = 6;

    let (plant, generator, mine) = (0x8000_0014_u32 as i32, 0x8000_0004_u32 as i32, 0x8000_0006_u32 as i32);
    const CAPTURE: u32 = 14;
    let tick = 1000.0 / 30.0;
    let robots = |play: &parkan_world::play::Play| {
        play.robots.iter().filter(|(t, _)| play.units[*t].clan == Some(1)).count()
    };
    let run = |play: &mut parkan_world::play::Play, seconds: usize| {
        for _ in 0..(seconds * 30) {
            play.update_input();
            play.tick(tick, [0.0; 2]);
        }
    };

    // The control: left alone, the clan's factory goes on making warbots.
    let mut left = campaign_play_at(gamedir::C03_MISSION_02, Some(0));
    assert_eq!(robots(&left), 2, "it is placed with two");
    // The hero, which takes the generator after the wait, waits 150 m west of where it is
    // placed: some draws of the walkers' search bring one of clan 5's animals onto it there.
    let start = left.hero.walker.body.position;
    assert!(left.stand_at(start.x - 150.0, start.y, 0.0));
    run(&mut left, 240);
    assert!(left.battle.combat.hero.as_ref().is_some_and(|h| h.alive), "the hero lives to take it");
    assert_eq!(robots(&left), 6, "and fills its six minds: one free bot and three paid");
    // With no mind free its want is answered `ST_SOLVED` as it starts, so a capture now raises
    // no build at all: the capture problem stands alone.
    let t = left.units.iter().position(|u| u.logical_id == generator).unwrap();
    assert!(left.stand_on_pod(t));
    run(&mut left, 2);
    assert_eq!(left.units[t].clan, Some(0));
    let c = left.battle.combat.targets[t].position;
    assert!(left.stand_at(c.x + 60.0, c.y, 0.0));
    run(&mut left, 30);
    let codes = |play: &parkan_world::play::Play| -> Vec<u32> {
        let p = play.progression.as_ref().unwrap();
        p.planner_of(1).unwrap().standing().map(|(_, q)| q.code).collect()
    };
    assert_eq!(codes(&left), [CAPTURE], "no mind free: no robot problem stands");

    // Taken as the mission opens, while the free bot is in the factory.
    let mut play = campaign_play_at(gamedir::C03_MISSION_02, Some(0));
    let t = play.units.iter().position(|u| u.logical_id == generator).unwrap();
    assert!(play.stand_on_pod(t));
    run(&mut play, 2);
    assert_eq!(play.units[t].clan, Some(0), "the generator is the player's");
    let c = play.battle.combat.targets[t].position;
    assert!(play.stand_at(c.x + 60.0, c.y, 0.0));
    run(&mut play, 30);

    let p = play.progression.as_ref().unwrap();
    let q = p.planner_of(1).unwrap().standing().find(|(_, q)| q.code == CAPTURE).map(|(_, q)| q.clone());
    let q = q.expect("PBM_BUILDING_INF_CAPTURE");
    assert_eq!((q.life, q.drain), (1, 0));
    assert!(q.actions.is_empty(), "it returned ahead of its two `fn27`");
    let site = |play: &parkan_world::play::Play, id: i32| {
        let t = play.units.iter().position(|u| u.logical_id == id).unwrap();
        (play.economy.site(t).unwrap().level, play.economy.held(t))
    };
    assert_eq!(site(&play, mine), (0.0, 0.0), "the mine's batteries are flat and it holds nothing");

    // Four minutes on: one free bot made, a flyer in the factory, and it has no ore.
    run(&mut play, 240);
    assert_eq!(robots(&play), 3, "the two placed, and the free bot it had begun");
    let f = play.factories.iter().find(|f| play.units[f.target].logical_id == plant).unwrap();
    let build = f.build.as_ref().expect("a build stands in the factory");
    assert!(build.project.chassis_size <= 2, "the fastest designs are small: {}", build.project.path);
    assert_eq!(build.construct.ore, 0.0, "not a grain of ore reaches it");
    assert_eq!(f.progress(), 0.0);
    let p = play.progression.as_ref().unwrap();
    let standing = p.planner_of(1).unwrap();
    assert!(standing.standing().any(|(_, q)| q.code == CAPTURE), "the capture want stands");
    let want = standing.standing().find(|(_, q)| q.code == PBM_ROBOT_NEEDED).map(|(_, q)| q.clone());
    let want = want.expect("and so does the build it asked for");
    assert!(want.weight > 0.8 && want.p[2] == SELECT_FASTEST, "{} {}", want.weight, want.p[2]);
    assert_eq!(p.progress.owner(generator), 0, "and the generator stays the player's");
}

/// Function 11's second bar counts what was ever filed, and nothing lowers it (`ai.dll:0x1000194f`,
/// `0x1000c733`). `scream`'s `Problems0` asks it before `PBM_MINE_NEEDED`: Single.01's clan 1 is
/// placed with a mine, so it never raises one, even once the mine is gone; Single.02's clan 1 has
/// none filed, and asks at once (docs/15, "What the functions do").
#[test]
#[ignore = "needs the game install"]
fn a_clan_that_once_held_a_mine_never_asks_for_another() {
    const MINE: u32 = 0x8000_0004;
    let mine_wanted = |p: &parkan_world::progress::Progression| {
        p.planner_of(1).unwrap().standing().any(|(_, q)| q.name == "PBM_MINE_NEEDED")
    };
    let takts = |p: &mut parkan_world::progress::Progression, start: f64, n: usize| {
        let mut now = start;
        for _ in 0..n {
            p.swept.clear();
            while !p.swept.contains(&1) {
                now += 100.0;
                p.tick(now, |_| None);
            }
        }
        now
    };

    let (mut held, _) = campaign_progression_at("MISSIONS/Single.01", 0);
    assert_eq!(held.progress.filed(1, MINE), 1, "placed with one");
    let now = takts(&mut held, 0.0, 2);
    assert!(!mine_wanted(&held));
    let id = held.progress.buildings.iter().find(|b| b.clan == 1 && b.type_word == MINE).unwrap().id;
    held.progress.destroyed(id);
    held.progress.deleted(id);
    assert_eq!(held.progress.count_type(1, MINE), 1, "on the list until its clan's takt walks it");
    held.progress.walk(1);
    assert_eq!(held.progress.count_type(1, MINE), 0, "the mine is gone");
    assert_eq!(held.progress.filed(1, MINE), 1, "and the count stands");
    takts(&mut held, now, 3);
    assert!(!mine_wanted(&held), "and its clan does not ask for another");

    let (mut none, _) = campaign_progression_at("MISSIONS/Single.02", 0);
    assert_eq!(none.progress.filed(1, MINE), 0);
    takts(&mut none, 0.0, 1);
    assert!(mine_wanted(&none), "the control: a clan that never held one asks");
}

/// Function 37 measures a clan's own strength within 250 of each of its buildings (`ai.dll:
/// 0x1000cf9d`, the clan's own number handed to `0x10006130`), which is what `Problems0` sets
/// against `dBuildingProtectHits`, and `PBM_BUILDING_PROTECT_Start` then gathers only the
/// difference. So a guard keeps the want down, and an enemy about the building does nothing to
/// it, in either direction (docs/15, "What these functions measure"). A guard is units: the sum
/// walks the areal records' units and none of their buildings (`0x100061ab`), so a building's own
/// walls and guns keep no want down, and one that nobody stands by is held by 0.
#[test]
#[ignore = "needs the game install"]
fn c01_m03s_enemy_asks_to_protect_a_building_by_the_guard_it_has_and_not_by_who_is_against_it() {
    const PBM_BUILDING_PROTECT: &str = "PBM_BUILDING_PROTECT";
    let raised = |guard: f32, walls: f32, others: f32| {
        let (mut p, _) = campaign_progression_at(gamedir::C01_MISSION_03, 0);
        let clan = p.others.iter().find(|o| o.handlers.iter().any(|h| h == "PBM_BUILDING_PROTECT_Start"));
        let clan = clan.expect("c1m3e defines it").clan;
        let placed: Vec<(i32, i64, u32, [f32; 2])> = p.progress.objects().collect();
        for (n, (id, c, word, at)) in placed.into_iter().enumerate() {
            let building = word & 0x8000_0000 != 0;
            p.progress.set_strength(
                id,
                if c != clan {
                    others
                } else if building {
                    walls
                } else {
                    0.0
                },
            );
            if c == clan && building {
                let by_it = 900 + n as i32;
                p.progress.join(by_it, clan, 0x0100_8000, glam::Vec3::new(at[0] + 20.0, at[1], 0.0), 0.0);
                p.progress.set_strength(by_it, guard);
            }
        }
        let mut now = 0.0;
        p.swept.clear();
        while !p.swept.contains(&clan) {
            now += 100.0;
            p.tick(now, |_| None);
        }
        let planner = p.planner_of(clan).unwrap();
        planner.standing().find(|(_, q)| q.name == PBM_BUILDING_PROTECT).map(|(_, q)| q.p[2])
    };
    assert_eq!(raised(0.0, 0.0, 0.0), Some(0), "no guard: it asks, and says it has none");
    assert_eq!(raised(0.0, 0.0, 1e6), Some(0), "an enemy about adds nothing to the guard");
    assert_eq!(raised(0.0, 1e6, 0.0), Some(0), "nor does the building itself, whatever it is worth");
    assert_eq!(raised(1e6, 0.0, 0.0), None, "a guard past the 25 it wants: it does not ask");
    assert_eq!(raised(1e6, 0.0, 1e6), None, "and an enemy about does not make it");
}

/// And the capture: the player takes the enemy's Generator, the enemy's SuperAI runs
/// `Fort_Captured` for the building it has just lost — which raises `PBM_BUILDING_INF_CAPTURE`
/// at 0.7 plus what function 66 says a generator is worth — and its nearest capturer is sent
/// to take it back (docs/15, "What the functions do", and docs/27, "Capture").
#[test]
#[ignore = "needs the game install"]
fn c02_m03s_enemy_sends_a_warbot_to_take_its_generator_back() {
    use parkan_sim::orders;
    use parkan_sim::planner::{ACTION_CAPTURE_BUILDING, ACTION_DESTROY, ST_SOLVING};

    let mut play = campaign_play(gamedir::C02_MISSION_03);
    let tick = 1000.0 / 30.0;
    let enemy = 1_i64;
    let generator = play.units.iter().position(|u| u.logical_id == -2147483647).expect("the generator");
    assert_eq!(play.units[generator].type_word, 0x8000_0002, "a generator");
    assert_eq!(play.units[generator].clan, Some(enemy), "the enemy's");
    assert!(play.stand_on_pod(generator), "the hero stands on its pod");

    let (mut taken, mut ordered, mut back) = (None, None, None);
    for step in 0..(100 * 30) {
        play.update_input();
        play.tick(tick, [0.0; 2]);
        let at = step as f32 / 30.0;
        if taken.is_none() && play.units[generator].clan == Some(play.player_clan) {
            taken = Some(at);
            // The hero steps off, as a player does: a pod stays with the one standing on it
            // while it stays in the zone (docs/27, "Capture"), so an enemy on it beside the
            // hero would take nothing back.
            let c = play.battle.combat.targets[generator].position;
            assert!(play.stand_at(c.x + 60.0, c.y, 0.0), "ground beside the generator");
        }
        if taken.is_some() && ordered.is_none() {
            ordered = play
                .robots
                .iter()
                .find(|(t, r)| {
                    play.units[*t].clan == Some(enemy) && r.order.map(|o| o.code) == Some(orders::CAPTURE)
                })
                .map(|(t, _)| (at, play.units[*t].logical_id));
        }
        if taken.is_some() && back.is_none() && play.units[generator].clan == Some(enemy) {
            back = Some(at);
            break;
        }
    }
    let taken = taken.expect("the hero's pod fires and the generator changes hands");
    let (ordered_at, capturer) = ordered.expect("the enemy answers with a capture order");

    // The problem the event raised: weight 0.7 + 0.04, the generator as its first parameter,
    // and the two actions that end it — the building destroyed, or taken.
    let planner = play.progression.as_ref().unwrap().planner_of(enemy).unwrap();
    let problem = planner.standing().map(|(_, q)| q).find(|q| q.code == 14);
    if let Some(q) = problem {
        assert_eq!(q.name, "PBM_BUILDING_INF_CAPTURE");
        assert!((q.weight - 0.74).abs() < 1e-5, "0.7 + a generator's 0.04: {}", q.weight);
        assert_eq!(q.p[0] as i32, play.units[generator].logical_id);
        assert_eq!(q.state, ST_SOLVING);
        let mut actions: Vec<u32> = q.actions.iter().map(|a| a.action).collect();
        actions.sort_unstable();
        assert_eq!(actions, [ACTION_DESTROY, ACTION_CAPTURE_BUILDING]);
    }
    let back = back.expect("and its warbot walks in and takes the generator back");
    assert!(
        ordered_at > taken && back > ordered_at,
        "{taken} s taken, {ordered_at} s ordered, {back} s back"
    );
    eprintln!("taken at {taken:.1} s, unit {capturer} ordered at {ordered_at:.1} s, back at {back:.1} s");
}

/// The game level reaches the scripts. The SuperAI's constructor writes `fDifficulty` from a
/// six-float table indexed by `Iron_3D.ini`'s `[CS] GAME_LEVEL` — 0 easy, 1 medium, 2 hard
/// giving 0.0, 0.5 and 1.0 (`ai.dll:0x10005d00`) — and every difficulty branch the campaign's
/// scripts carry hangs off it. On C02 M03 `c2m3e`'s `Init` sets the design store's spread to
/// `6 − 4 × fDifficulty`, its `Problems0` gates the whole `PBM_BASE_DEFENCE` block on
/// `fDifficulty > 0`, and `dPlaceProtectHits` is `100 − 40 × fDifficulty`.
#[test]
#[ignore = "needs the game install"]
fn c02_m03s_enemy_reads_the_game_level_through_f_difficulty() {
    use parkan_formats::gamedir;
    use parkan_sim::planner;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let level = parkan_world::settings::game_level(&game);
    let difficulty = planner::difficulty(level);
    assert_eq!(planner::DIFFICULTY[..3], [0.0, 0.5, 1.0], "easy, medium, hard");

    let (p, _) = campaign_progression(gamedir::C02_MISSION_03);
    let enemy = p.others.iter().find(|o| o.clan == 1).expect("the enemy runs c2m3e");
    assert_eq!(enemy.script.float("fDifficulty"), Some(difficulty), "written before `Init` runs");
    // What `Init` made of it: `fn69(6 − 4 × fDifficulty)`, the draw's spread.
    let spread = (6.0 - 4.0 * difficulty) as u32;
    assert_eq!(enemy.planner.spread, spread, "the design spread at game level {level}");
    // And `dPlaceProtectHits`, which `Init` sets to 100 at difficulty 0 and 100 − 40·d above.
    let hits = enemy.script.dword("dPlaceProtectHits").expect("the variable");
    let expected = if difficulty <= 0.0 { 100 } else { (100.0 - 40.0 * difficulty) as u32 };
    assert_eq!(hits, expected);
}

/// Ballen's Crossing: once the neutral HQ, logical id 11, is no longer its own clan's, a timer
/// runs, and when it is up the player's script says `C02M02_I01` and runs `script1` to
/// `script3` through function 57: three heavy warbots `create`d for `Enm2`, clan 4, which the
/// mission places no robot for. Each stands 2 over the ground at its x, y, on its clan's list
/// before the handler goes on, so the bonus objective, which the same run completes once
/// neither `Enm` nor `Enm2` has a robot, waits for them to fall (docs/15, "What the console's
/// `create`, `bcreate` and `death` do").
#[test]
#[ignore = "needs the game install"]
fn c02_m02s_reinforcements_are_created_for_enm2_on_its_list_before_the_bonus_objective_asks() {
    use parkan_world::play::{CLASS_ROBOT, PROBE_TOP, Play};

    let mut play = campaign_play(gamedir::C02_MISSION_02);
    let robots = |play: &Play, clan: i64| {
        play.progression.as_ref().unwrap().progress.robots(clan, i64::from(CLASS_ROBOT))
    };
    let bonus = |play: &Play| play.progression.as_ref().unwrap().progress.objectives[1].state;
    // `Enm`'s robots all destroyed first: the bonus then waits on `Enm2` alone.
    let kill = |play: &mut Play, t: usize| {
        play.battle.combat.targets[t].parts[0].life.as_mut().unwrap().hit(0, f32::MAX / 4.0);
    };
    let enemy: Vec<usize> = (0..play.units.len())
        .filter(|&t| play.units[t].clan == Some(1) && play.units[t].logical_id > 0)
        .collect();
    assert!(!enemy.is_empty());
    for &t in &enemy {
        kill(&mut play, t);
    }
    // The dead leave `Enm`'s count at its next takt, 7 to 8 s after the one before.
    play_for(&mut play, 9.0, |_| {});
    assert_eq!((robots(&play, 1), robots(&play, 4), bonus(&play)), (0, 0, 0), "the timer has not run");

    // The HQ taken: `fn52(11) != 2` starts the timer, at most 40 + 40 s on the easiest level.
    play.progression.as_mut().unwrap().progress.captured(11, 0);
    let units = play.units.len();
    let mut made = None;
    for tick in 0..(100 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        if play.units.len() > units {
            made = Some(tick);
            break;
        }
    }
    assert!(made.is_some(), "the reinforcements arrive");
    let new: Vec<usize> = (units..play.units.len()).collect();
    assert_eq!(new.len(), 3);
    let paths: Vec<String> = new.iter().map(|&t| play.units[t].path.clone()).collect();
    assert_eq!(paths, ["UNITS\\AUTO\\22lwhl1.dat", "UNITS\\AUTO\\22lwhl2.dat", "UNITS\\AUTO\\22ltrk1.dat"]);
    for (&t, (x, y)) in new.iter().zip([(918.0, 683.0), (919.0, 684.0), (917.0, 683.0)]) {
        assert_eq!(play.units[t].clan, Some(4));
        let at = play.battle.combat.targets[t].position;
        let ground = play.ground.below(x, y, PROBE_TOP).unwrap().point.z;
        assert_eq!((at.x, at.y), (x, y), "{paths:?}");
        assert!((at.z - (ground + 2.0)).abs() < 0.01, "{at} over {ground}");
    }
    assert_eq!(robots(&play, 4), 3, "on Enm2's list");
    assert_eq!(bonus(&play), 0, "the same run counted them");
    let ids: Vec<i32> = new.iter().map(|&t| play.units[t].logical_id).collect();
    assert!(ids.windows(2).all(|w| w[1] == w[0] + 1) && ids[0] > 17, "{ids:?}");

    // They fall: at `Enm2`'s next takt, 7 to 8 s on, they leave its count, and the run after
    // it completes the bonus objective.
    for &t in &new {
        kill(&mut play, t);
    }
    play_for(&mut play, 10.0, |_| {});
    assert_eq!((robots(&play, 4), bonus(&play)), (0, 1));
}

/// The Dead City: the hero in the ruins, route 0, completes objective 2 and runs `script1` to
/// `script5`. `death(1246, 1051, 100, 0)` fells the stone standing on the Teleport's site and
/// the one tree whose sphere reaches it, 140 off with a radius of 88, and no unit or building;
/// `bcreate(1246, 1051, 10, 0, teleport.dat, 0)` puts the player's Teleport there
/// finished, no construction sphere run, set down on the mean of its contour though the line
/// asks for z 10, 41 under the ground; and three `42_mtp` go to `Enm1` (docs/15, "What the
/// console's `create`, `bcreate` and `death` do").
#[test]
#[ignore = "needs the game install"]
fn c04_m02s_ruins_clear_the_teleports_ground_and_put_it_down_standing_for_the_player() {
    use parkan_formats::mission;

    let mut play = campaign_play(gamedir::C04_MISSION_02);
    let scenery: Vec<usize> = (0..play.units.len())
        .filter(|&t| matches!(play.units[t].kind, mission::KIND_VEGETATION | mission::KIND_ROCK))
        .collect();
    // The two by their name and place, near enough: they are set down along the slope, a metre or so
    // from where the file has them, and the mission has another `s_tree_44` far off.
    let named = |name: &str, x: f32, y: f32| {
        *scenery
            .iter()
            .find(|&&t| {
                let p = play.battle.combat.targets[t].position;
                play.units[t].name == name && (p.x - x).hypot(p.y - y) < 3.0
            })
            .expect(name)
    };
    let (stone, tree) = (named("s_stone_10", 1258.2, 1066.385), named("s_tree_44", 1210.032, 1185.813));
    let (units, buildings) = (play.units.len(), play.construction.placements.len());
    assert!(play.stand_at(380.0, 1360.0, 0.0), "the ruins");
    let mut made = false;
    for _ in 0..(10 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        if play.units.len() > units {
            made = true;
            break;
        }
    }
    assert!(made, "the ruins' objective runs the block");
    assert_eq!(play.progression.as_ref().unwrap().progress.objectives[2].state, 1);
    play_for(&mut play, 0.1, |_| {});

    // `death`: the stone on the site and the tree whose sphere reaches in; no other scenery.
    let felled: Vec<usize> =
        scenery.iter().copied().filter(|&t| !play.battle.combat.targets[t].alive).collect();
    assert_eq!(felled, [stone, tree]);
    assert!(
        play.battle.combat.targets[..units].iter().enumerate().all(|(t, x)| x.alive || scenery.contains(&t))
    );

    // `bcreate`: the Teleport, the player's, standing on the ground there and placed.
    let teleport = (units..play.units.len())
        .find(|&t| play.units[t].path.eq_ignore_ascii_case("UNITS\\AUTO\\teleport.dat"))
        .expect("the Teleport");
    assert_eq!(play.units[teleport].clan, Some(0));
    assert_eq!(play.construction.placements.len(), buildings + 1);
    assert!(play.placed(teleport) && play.construction.spheres.iter().all(|s| s.target != teleport));
    let at = play.battle.combat.targets[teleport].position;
    assert_eq!((at.x, at.y), (1246.0, 1051.0));
    // Its base on the mean of its cut contour, the origin 3.3 under the ground at 51.1, as
    // Tut_4's placed Main Teleport's stands 3.7 under its own; not left at 10.
    assert!((at.z - 47.82).abs() < 0.01, "{at}");
    let id = play.units[teleport].logical_id;
    assert!(id < 0, "a building's id carries the top bit: {id:#x}");
    assert_eq!(play.progression.as_ref().unwrap().progress.owner(id), 0);

    // `create` three times: `Enm1`'s mobile HQs.
    let hqs: Vec<usize> = (units..play.units.len())
        .filter(|&t| play.units[t].path.eq_ignore_ascii_case("UNITS\\AUTO\\42_mtp.dat"))
        .collect();
    assert_eq!(hqs.len(), 3);
    assert!(hqs.iter().all(|&t| play.units[t].clan == Some(1)));
}

/// What C04 Mission 02's `Enm2` researches, on its script's own terms (docs/16, "What function 41
/// does for a clan"): the cheapest open design by its research ore, whole, then the next, five
/// orders and 247.5 ore in all, and then function 41 answers 0 and gives none. 43 of the store's
/// 77 records come to 50. With nothing but the script running the centre has no order to be
/// busy with, so the problem retires each takt and asks again; the tree moves only as this test
/// moves it.
#[test]
#[ignore = "needs the game install"]
fn c04_m02s_enemy_orders_the_cheapest_design_it_can_research_five_times_and_then_no_more() {
    use parkan_sim::orders::Target;
    use parkan_sim::research::ORDER_RESEARCH_DESIGN;
    use parkan_world::progress::Progression;

    let (mut p, m) = campaign_progression_at(gamedir::C04_MISSION_02, 2);
    let enm2 = m.clans.iter().position(|c| c.name == "Enm2").unwrap() as i64;
    // Power to spare: short of it the clan wants a generator at 0.55, and with no unit to send
    // that want will not start, which ends the `_Start` pass ahead of the research at 0.52.
    p.set_power(enm2, 100.0);
    let mut now = 0.0;
    let mut ordered = |p: &mut Progression| {
        p.swept.clear();
        p.orders.clear();
        while !p.swept.contains(&enm2) {
            now += 100.0;
            p.tick(now, |_| None);
        }
        p.orders.iter().find(|o| o.order.code == ORDER_RESEARCH_DESIGN).map(|o| match o.order.target {
            Target::Select(record) => record as usize,
            other => panic!("{other:?}"),
        })
    };
    let may_build =
        |p: &Progression| p.desk(enm2).unwrap().book.records.iter().filter(|r| r.may_build).count();
    assert_eq!(may_build(&p), 43, "as the tree ships");

    let mut chain = Vec::new();
    let mut state = p.desk(enm2).unwrap().state.clone();
    let mut ore = 0.0;
    for _ in 0..5 {
        let record = (0..8).find_map(|_| ordered(&mut p)).expect("an order 16");
        let book = &p.desk(enm2).unwrap().book;
        let file = book.records[record].file.rsplit('\\').next().unwrap().to_owned();
        for item in book.technologies(record, &state) {
            ore += state.cost(item)[1];
            state.research(item);
        }
        chain.push(file);
        p.set_tree(enm2, &state);
    }
    assert_eq!(chain, ["32_l2.dat", "AI_LW_31.dat", "AI_LW_21.dat", "AI_LS_31.dat", "AI_LT_31.dat"]);
    assert_eq!(ore, 247.5);

    // The refresh that finds nothing open marks the last, and there is no order for it to give.
    assert_eq!((0..4).find_map(|_| ordered(&mut p)), None);
    assert_eq!(may_build(&p), 50);
    let book = &p.desk(enm2).unwrap().book;
    assert_eq!(book.next(), None);
    assert!(!book.everything, "27 records have a part out of the tree, so function 56 stays 0");
}

/// `Enm2` waits for `dTime3`: 600 s of its seconds clock on the easy level, which each takt steps
/// 7 on, and no order 16 before it.
#[test]
#[ignore = "needs the game install"]
fn c04_m02s_enemy_orders_no_research_before_600_s_on_the_easy_level() {
    use parkan_sim::research::ORDER_RESEARCH_DESIGN;

    let (mut p, m) = campaign_progression_at(gamedir::C04_MISSION_02, 0);
    let enm2 = m.clans.iter().position(|c| c.name == "Enm2").unwrap() as i64;
    p.set_power(enm2, 100.0);
    let mut now = 0.0;
    let mut takts = 0;
    let first = loop {
        p.swept.clear();
        p.orders.clear();
        while !p.swept.contains(&enm2) {
            now += 100.0;
            p.tick(now, |_| None);
        }
        takts += 1;
        if p.orders.iter().any(|o| o.order.code == ORDER_RESEARCH_DESIGN) {
            break takts;
        }
        assert!(takts < 120, "no order in {takts} takts");
    };
    assert!((85..=88).contains(&first), "at takt {first}");
}

/// Single.01's `Enemy` with its small centre, its small mine and its storage, in play: three
/// orders, 30 ore, and a clan that may build seven warriors and a spider at their head comes to
/// twelve and a Small Flyer at their head. The 15 ore of its second order come at what one takt a
/// step may take, 0.44 a second at the most, and not at the 2 a second its two holders give
/// (docs/16, "The ore a centre takes").
#[test]
#[ignore = "needs the game install"]
fn single_01s_enemy_researches_what_it_could_not_build_and_its_best_design_changes() {
    use parkan_sim::planner::SELECT_BEST_COMBAT;

    const WARRIOR: u32 = 0x0100_8000;
    let mut play = campaign_play_at("MISSIONS/Single.01", Some(2));
    let clan = play.clans.iter().position(|c| c.name == "Enemy").unwrap() as i64;
    let book =
        |play: &parkan_world::play::Play| play.progression.as_ref().unwrap().desk(clan).unwrap().book.clone();
    assert_eq!(book(&play).records.iter().filter(|r| r.may_build).count(), 9);
    assert!(book(&play).records[book(&play).next().unwrap()].file.ends_with("swelbld1.dat"));

    let researched = |play: &parkan_world::play::Play| -> Vec<usize> {
        let state = &play.research.clan(clan).unwrap().state;
        (0..state.len()).filter(|&i| state.researched(i)).collect()
    };
    let mut known = researched(&play);
    let mut found: Vec<(f32, Vec<String>)> = Vec::new();
    let mut first_best = None;
    let tick = 1000.0 / 30.0;
    for step in 0..(110 * 30) {
        play.tick(tick, [0.0; 2]);
        let now = researched(&play);
        if now != known {
            let tree = &play.research.clan(clan).unwrap().tree;
            let new =
                now.iter().filter(|i| !known.contains(i)).map(|&i| tree.items[i].name.clone()).collect();
            found.push((step as f32 / 30.0, new));
            known = now;
        }
        if first_best.is_none()
            && let Some(store) = play.stores.get(&clan)
        {
            first_best = store.ranked(WARRIOR, SELECT_BEST_COMBAT).first().map(|d| design_file(d));
        }
    }
    eprintln!("found: {found:?}");
    let names: Vec<&Vec<String>> = found.iter().map(|f| &f.1).collect();
    assert_eq!(names.len(), 3, "{found:?}");
    assert_eq!(names[0], &["Small Red Laser"]);
    assert_eq!(names[1], &["Small Flying Chs"]);
    assert!(
        names[2].contains(&"Small engine".to_owned()) && names[2].len() == 3,
        "with its two free: {found:?}"
    );
    let second = found[1].0 - found[0].0;
    assert!(second > 15.0 / 0.6, "15 ore in {second} s");

    let last = book(&play);
    assert_eq!(last.records.iter().filter(|r| r.may_build).count(), 16);
    assert_eq!(last.next(), None, "nothing is left to order");
    assert!(!last.everything, "61 records wait on a parent no design asks for");
    // None of the 16 has a winged missile's guns: function 65's 0 is what this clan sees.
    assert!(last.records.iter().filter(|r| r.may_build).all(|r| {
        !["lwing1.dat", "lwing2.dat", "mwelssm1.dat", "mwing1.dat"].iter().any(|n| r.file.ends_with(n))
    }));

    // Its store reads as the book marks: a tiny spider at the head before, a Small Flyer after.
    assert_eq!(first_best.as_deref(), Some("12spd1.dat"));
    let store = play.stores.get_mut(&clan).expect("its store is loaded");
    store.mark(&last);
    let ranked: Vec<String> =
        store.ranked(WARRIOR, SELECT_BEST_COMBAT).iter().map(|d| design_file(d)).collect();
    assert_eq!(ranked.len(), 12);
    assert_eq!(ranked[0], "23sfly1e.dat", "{ranked:?}");
}

/// C04 M02's `Enm2` on the hard level, in play with the hero idle: a design it researched is
/// built from (docs/16, "What function 41 does for a clan"), so long as it keeps its centre.
/// Function 41 runs again as each
/// research ends and marks what it finished: the Large Howitzer at about 275 s and `32_l2` with
/// it, then the Large Missile Lr and `AI_LW_31`, 14,878 at `SELECT_BEST_COMBAT`, at the head of
/// the ranking. Builds go on to the clan's eighth mind, some two minutes later, and stop there; a
/// mind freed, its next want's build is drawn from the new ranking, over the hard level's two at
/// its head.
#[test]
#[ignore = "needs the game install"]
fn c04_m02s_enemy_builds_from_the_ranking_its_research_moved_once_a_mind_is_free() {
    use parkan_sim::planner::SELECT_BEST_COMBAT;

    const WARRIOR: u32 = 0x0100_8000;
    let mut play = campaign_play_at(gamedir::C04_MISSION_02, Some(2));
    let clan = play.clans.iter().position(|c| c.name == "Enm2").unwrap() as i64;
    // `Enm1`'s two flyers told to guard its research centre would take it, and its research with it
    // (`c04_m02s_two_guards_take_their_allys_research_centre_as_the_mission_opens`): they stand down
    // once `Init` has given them the order.
    play.tick(1000.0 / 30.0, [0.0; 2]);
    for (t, robot) in play.robots.iter_mut() {
        if [2, 4].contains(&play.units[*t].logical_id) {
            robot.behaviour.tasks = vec![parkan_sim::behaviour::Task::Shutdown];
        }
    }
    let marked = |play: &parkan_world::play::Play, file: &str| {
        play.progression.as_ref().and_then(|p| p.desk(clan)).is_some_and(|d| d.book.may_build(file))
    };
    let robots = |play: &parkan_world::play::Play| -> Vec<usize> {
        (0..play.units.len())
            .filter(|&t| {
                play.units[t].clan == Some(clan)
                    && play.battle.combat.targets[t].alive
                    && play.robots.iter().any(|(r, _)| *r == t)
            })
            .collect()
    };
    let tick = 1000.0 / 30.0;
    let lw31 = "units\\units\\ai\\AI_LW_31.dat";
    assert!(!marked(&play, lw31) && !marked(&play, "units\\units\\ai\\32_l2.dat"));
    let mut seconds = 0.0;
    while !marked(&play, lw31) {
        play.tick(tick, [0.0; 2]);
        seconds += tick / 1000.0;
        assert!(seconds < 600.0, "its second research marked within ten minutes");
    }
    assert!(marked(&play, "units\\units\\ai\\32_l2.dat"), "the first research marked too");
    let building = |play: &parkan_world::play::Play| {
        play.factories.iter().any(|f| play.units[f.target].clan == Some(clan) && f.build.is_some())
    };
    while play.free_minds(clan) > 0 || building(&play) {
        play.tick(tick, [0.0; 2]);
        seconds += tick / 1000.0;
        assert!(seconds < 900.0, "every mind held within a quarter of an hour");
    }
    // Held for some four takts, with none lost to the war meanwhile.
    for _ in 0..(30 * 30) {
        play.tick(tick, [0.0; 2]);
        assert!(play.free_minds(clan) > 0 || !building(&play), "no build with every mind held");
    }

    // A mind freed: its next want builds, the store marked from the book as the order comes.
    let victim = robots(&play)[0];
    assert!(play.explode(victim));
    let mut started = None;
    for _ in 0..(60 * 30) {
        play.tick(tick, [0.0; 2]);
        if let Some(f) = play.factories.iter().find(|f| play.units[f.target].clan == Some(clan))
            && let Some(b) = f.build.as_ref()
        {
            started = Some(b.project.path.rsplit('\\').next().unwrap().to_ascii_lowercase());
            break;
        }
    }
    let started = started.expect("a build within a minute of the freed mind");
    let store = play.stores.get(&clan).expect("its store");
    let ranked: Vec<String> =
        store.ranked(WARRIOR, SELECT_BEST_COMBAT).iter().map(|d| design_file(d)).collect();
    assert_eq!(ranked[0], "ai_lw_31.dat", "the researched design heads it: {ranked:?}");
    assert!(ranked[..2].contains(&started), "{started} of the hard level's two: {ranked:?}");
}

/// *The Dead City*'s enemy defends its base against the hero on its generator's pod before it
/// sends anyone to take the generator back (docs/15, "The base radius"). Generator 14 stands 479
/// from clan 2's centre, the farthest of its buildings inside function 68's 600, so the base
/// radius is 579; function 47's 80 is a margin past it, and the hero on the pod is inside. So
/// the clan's first takt raises `PBM_BASE_DEFENCE` on him, at 1 for a hero, and with no battle
/// unit to hand wants the best combat design at a hair above that: its factory's one free bot. The
/// capture's own want, the fastest at 0.841, is a lighter raise of the same code and waits behind
/// it, and the build it then gets is a paid one of 15.1 ore, which the clan has none of. So no
/// capturer comes while the hero stands there; a warbot comes at him instead. That a landing walk
/// in that never gets there is never timed out is pinned on the task itself
/// (`behaviour::tests::a_landing_walk_in_that_never_gets_there_is_never_timed_out`).
#[test]
#[ignore = "needs the game install"]
fn c04_m02s_enemy_defends_its_base_against_the_hero_on_the_generators_pod_and_sends_no_capturer() {
    use parkan_sim::behaviour::{Search, Task};

    let mut play = campaign_play_at(gamedir::C04_MISSION_02, Some(1));
    let generator = play.units.iter().position(|u| u.logical_id == i32::MIN | 14).expect("generator 14");
    assert_eq!(play.units[generator].clan, Some(2));
    let whole = |play: &mut parkan_world::play::Play| {
        for l in play.hero_lives_mut().filter(|l| !l.dead) {
            for n in l.nodes.iter_mut() {
                (n.life, n.max) = (1.0e9, 1.0e9);
            }
        }
    };
    let tick = |play: &mut parkan_world::play::Play| {
        whole(play);
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    };
    assert!(play.stand_on_pod(generator));
    for _ in 0..(10 * 60) {
        tick(&mut play);
        if play.units[generator].clan == Some(play.player_clan) {
            break;
        }
    }
    assert_eq!(play.units[generator].clan, Some(play.player_clan), "taken from its pod");
    let (id, hero) = (play.units[generator].logical_id, play.hero_id);
    let planner =
        |play: &parkan_world::play::Play| play.progression.as_ref().unwrap().planner_of(2).unwrap().clone();
    let p = planner(&play);
    assert!((p.radius - 579.3).abs() < 0.1, "100 past the generator at 479: {}", p.radius);
    let defence = p.standing().find(|(_, q)| q.name == "PBM_BASE_DEFENCE").map(|(_, q)| (q.p[0], q.weight));
    assert_eq!(defence, Some((hero as u32, 1.0)), "the base defended against the hero, at 1");
    assert!(p.standing().any(|(_, q)| q.name == "PBM_BUILDING_INF_CAPTURE" && q.p[0] == id as u32));

    let landing = |play: &parkan_world::play::Play| {
        play.robots.iter().any(|(_, r)| {
            matches!(r.behaviour.task(), Task::Search { search: Search::Building(b), landing: true, .. } if b == id)
        })
    };
    let at_hero = |play: &parkan_world::play::Play| {
        play.robots.iter().any(|(t, r)| {
            play.units[*t].clan == Some(2)
                && matches!(r.behaviour.task(), Task::Attack { target: Some(h), .. } if h == hero)
        })
    };
    let mut attacked = None;
    for step in 0..(300 * 60) {
        tick(&mut play);
        assert!(!landing(&play), "no capturer lands, at {} s", step / 60);
        if attacked.is_none() && at_hero(&play) {
            attacked = Some(step / 60);
        }
    }
    let attacked = attacked.expect("the free bot built and sent at the hero");
    assert!(attacked < 120, "at him within two minutes: {attacked} s");
    let build =
        play.factories.iter().find(|f| play.units[f.target].clan == Some(2)).and_then(|f| f.build.clone());
    let build = build.expect("the capture's build under way");
    assert!(!build.construct.free && build.construct.ore == 0.0, "a paid build with no ore in it");
    assert_eq!(play.units[generator].clan, Some(play.player_clan), "and the generator is still the player's");
}

/// What a unit told to move and going nowhere looks like, and that none does (`standing_units`).
/// A building cuts no areal, so the walker's way may run straight across one, and planned again
/// from the wall it runs into it is the same way: before the way round the contour, C02 M03's
/// factory's second warbot, `23_swhl1`, stood against the factory's own wall at 13 to 15 m/s from
/// 80 s on, and a unit each on C01 M03 and C01 M04 against a wall of theirs.
fn assert_no_walker_stands(mut play: parkan_world::play::Play) {
    let found = standing_units(&mut play, 150.0);
    let walkers: Vec<_> =
        found.into_iter().filter(|(t, ..)| play.robots.iter().any(|(rt, r)| rt == t && !r.flyer)).collect();
    assert!(walkers.is_empty(), "walkers at speed going nowhere: {walkers:?}");
}

#[test]
#[ignore = "needs the game install"]
fn c02_m03s_walkers_go_round_their_factorys_walls_and_none_stands_at_speed() {
    assert_no_walker_stands(campaign_play_at(gamedir::C02_MISSION_03, Some(1)));
}

#[test]
#[ignore = "needs the game install"]
fn c01_m03s_walkers_go_round_their_buildings_and_none_stands_at_speed() {
    assert_no_walker_stands(campaign_play(gamedir::C01_MISSION_03));
}

#[test]
#[ignore = "needs the game install"]
fn c01_m04s_walkers_go_round_their_buildings_and_none_stands_at_speed() {
    assert_no_walker_stands(campaign_play(gamedir::C01_MISSION_04));
}

#[test]
#[ignore = "needs the game install"]
fn c02_m04s_walkers_go_round_their_buildings_and_none_stands_at_speed() {
    // Target 10 stood 85 s in a notch of building 5's steep faces, 4 m up its skirt, told 16 m/s,
    // until the walk's points were timed as read on 2026-12-13; it walks on now (docs/24, "What a
    // wall does to a walk").
    assert_no_walker_stands(campaign_play(gamedir::C02_MISSION_04));
}

/// The three units the measure still found on 2026-12-13, all on the migrate task: C02 M01's bird,
/// target 4, at (541, 228), and C02 M02's two tushkans, targets 19 and 20, at (651, 1568) and
/// (648, 1563). They stood under the engine's old account of an animal's walk, its points at the
/// walk's own height and no plan made again from a point passed far off: put back in place, the
/// same 150 s finds the same three, 31, 22 and 24 s at more than 5 m/s. With the walker's heights
/// and its replan, which test no Type (`Behavior.dll:0x10040f20`, `0x1003c804`-`0x1003c8d5`), the
/// bird flies on (docs/24, "What a wall does to a walk"). The tushkans walked on too while the
/// engine's Wizard sampled a frame ahead; sampling a state step ahead, as read, they stand in their
/// stand anchor with more than the 6 m/s their walk anchors top out at written, which no state of
/// theirs takes as read, and nothing else stands. That was asked where the play had ended until
/// 2026-12-24, when the call for help moved this walk to one whose target 20 stands from 20 to 56 s,
/// at (769, 1638), and is let go; it is asked while the unit stands now.
#[test]
#[ignore = "needs the game install"]
fn c02_m01s_bird_walks_on_and_c02_m02s_tushkans_stand_only_in_their_stand_anchor() {
    for mission in [gamedir::C02_MISSION_01, gamedir::C02_MISSION_02] {
        let mut play = campaign_play(mission);
        let found = standing_units(&mut play, 150.0);
        assert!(found.is_empty(), "{mission}: units at speed going nowhere: {found:?}");
    }
}

/// The walker raises a walking animal's points as it does a flyer's: its height call is gated by
/// the place's `+0x14` alone, with no `CanFly` test, and its animal's 30 and up to 50 more go to a
/// Type equal to `0x20000000` (`Behavior.dll:0x1003a726`, `0x10040f52`), which all 11 walking
/// animals the missions place carry. So every point the Wizard of C02 M03's three tushkans and of
/// C03 M02's two small lobsters holds in their first minute stands 45 to 95 m over the ground the
/// behaviour finds under it; `0x3030` keeps the climb out of what the machine is asked. C03 M02's
/// large lobster is given no walk in that minute.
#[test]
#[ignore = "needs the game install"]
fn c02_m03s_tushkans_and_c03_m02s_lobsters_walk_to_points_45_to_95_m_up() {
    use parkan_world::play::CLASS_ANIMAL;

    for (mission, count, walking) in [(gamedir::C02_MISSION_03, 3, 3), (gamedir::C03_MISSION_02, 3, 2)] {
        let mut play = campaign_play_at(mission, Some(0));
        let walkers: Vec<usize> = (0..play.robots.len())
            .filter(|&r| play.units[play.robots[r].0].type_word == CLASS_ANIMAL && !play.robots[r].1.flyer)
            .collect();
        assert_eq!(walkers.len(), count, "{mission}: its walking animals");
        let mut over: Vec<Vec<f32>> = vec![Vec::new(); walkers.len()];
        for tick in 0..60 * 60 {
            play.tick(1000.0 / 60.0, [0.0; 2]);
            if tick % 30 != 0 {
                continue;
            }
            for (k, &r) in walkers.iter().enumerate() {
                let points: Vec<glam::Vec3> = play.robots[r].1.wizard.points().map(|p| p.position).collect();
                over[k].extend(points.iter().map(|p| p.z - play.flight_ground(p.x, p.y)));
            }
        }
        let given = over.iter().filter(|h| !h.is_empty()).count();
        assert_eq!(given, walking, "{mission}: the walking animals given points in their first minute");
        for (k, heights) in over.iter().enumerate().filter(|(_, h)| !h.is_empty()) {
            let (low, high) = heights.iter().fold((f32::MAX, f32::MIN), |(l, h), &z| (l.min(z), h.max(z)));
            eprintln!("{mission}: animal {k}, {} points seen, {low:.1} to {high:.1} m up", heights.len());
            assert!(low >= 45.0 - 0.01 && high <= 95.0 + 0.01, "{mission}: animal {k}, {low} to {high} m up");
        }
    }
}

/// The route C02 M03's placed unit 7, id 33, takes from its start to the far end of its patrol
/// runs by the read past unit 16's gun at (885, 1398) on about half of its draws: each waypoint
/// stands where the straight line to the goal crosses the next areal's edge, so the walk keeps
/// close to that line, which passes some 20 m from there. So its death there is the search's draw
/// and the gun's, and not a route the walker should not have taken.
#[test]
#[ignore = "needs the game install"]
fn c02_m03s_patrol_to_its_far_end_keeps_to_the_straight_line_past_the_gun_that_kills_it() {
    let mut play = campaign_play_at(gamedir::C02_MISSION_03, Some(1));
    let from = play.battle.combat.targets[7].position;
    let goal = glam::Vec3::new(219.8, 1080.4, 0.0);
    let gun = glam::Vec2::new(885.5, 1397.7);
    const PLANS: usize = 1000;
    let (mut by, mut none) = (0, 0);
    for _ in 0..PLANS {
        let Some(Ok(legs)) = play.walker_search(7, from, goal) else {
            none += 1;
            continue;
        };
        let mut at = from.truncate();
        let near = legs.iter().any(|p| {
            let (a, d) = (at, p.position.truncate() - at);
            at = p.position.truncate();
            let s = ((gun - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
            (a + d * s).distance(gun) < 60.0
        });
        by += usize::from(near);
    }
    eprintln!("{by} of {PLANS} plans pass within 60 of the gun, {none} found no way");
    assert_eq!(none, 0);
    assert!(by * 3 > PLANS, "a good share of the plans run past it: {by} of {PLANS}");
}

/// C03 Mission 02's refit across the map, where the engine showed a standstill on 2026-10-01:
/// Enemy 2's small wheeled warbot hurt under half its life where that one stood, at (727, 950),
/// sends itself to a dock. The engine sent it to the nearest dock its size fitted, Enemy 1's
/// Large Factory's indoor one, which it now reaches. The game's pick lists Outposts, factories
/// and generators of the clan and its allies, takes their first ground-level dock whatever the
/// unit's size, and weighs each by what the walker's own search costs to reach it; and a walk to
/// another clan's building, an ally's too, ends at its first takt (docs/27, "Which dock a refit
/// picks"). So it heads only for ground-level docks of its own clan's, never stands a minute on
/// the way, and is refitted.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_hurt_enemy_2_warbot_refits_at_a_ground_level_dock_of_its_own_clan() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::damage::{Life, share_loss};
    use parkan_world::factory::Project;

    let mut play = campaign_play_at(gamedir::C03_MISSION_02, Some(0));
    assert!(play.allied_to(Some(2), Some(1)), "Enemy 2 is Enemy 1's ally");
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
    let (x, y) = (727.0, 950.0);
    let z = play.ground.below(x, y, 1e5).map_or(0.0, |h| h.point.z);
    let t = play.spawn(&project, 2, glam::Vec3::new(x, y, z + 2.0), 0.0).expect("an Enemy 2 warbot");
    for _ in 0..30 {
        play.tick(1000.0 / 30.0, [0.0; 2]);
    }
    let mut lives: Vec<&mut Life> =
        play.battle.combat.targets[t].parts.iter_mut().filter_map(|p| p.life.as_mut()).collect();
    let (left, full): (f32, f32) = lives.iter().fold((0.0, 0.0), |(l, f), x| (l + x.total(), f + x.full()));
    share_loss(&mut lives, left - full * 0.45);
    let life = |play: &parkan_world::play::Play| {
        let (l, f): (f32, f32) = play.battle.combat.targets[t]
            .parts
            .iter()
            .filter_map(|p| p.life.as_ref())
            .fold((0.0, 0.0), |(l, f), x| (l + x.total(), f + x.full()));
        l / f
    };

    // Sampled each second for ten minutes: every dock it heads for, and how far it moved over
    // each minute it spent on a refit with its walker busy.
    let mut picked = Vec::new();
    let mut track: std::collections::VecDeque<glam::Vec3> = Default::default();
    let mut held = None;
    let mut refitted = None;
    for s in 0..600 {
        for _ in 0..30 {
            play.tick(1000.0 / 30.0, [0.0; 2]);
        }
        let (_, r) = play.robots.iter().find(|(rt, _)| *rt == t).expect("still a robot");
        let at = r.walker.body.position;
        let task = r.behaviour.task();
        if let Task::Reload { dock: Some(key), .. } = task {
            let docks = play.docks_for(t);
            let ground_level = docks.iter().find(|d| (d.id, d.index) == key).map(|d| d.ground_level);
            if !picked.contains(&(key, ground_level)) {
                picked.push((key, ground_level));
            }
            track.push_back(at);
            if track.len() > 60 {
                track.pop_front();
                let moved = track.front().expect("sixty").distance(at);
                if moved < 1.0 && !r.trail.idle() && held.is_none() {
                    held = Some((s, at));
                }
            }
        } else {
            track.clear();
        }
        if life(&play) > 0.98 && !matches!(task, Task::Reload { .. }) {
            refitted = Some(s);
            break;
        }
    }
    eprintln!("docks headed for {picked:?}, refitted at {refitted:?} s");
    assert!(held.is_none(), "it stood a minute on its way, its walker busy: {held:?}");
    assert!(!picked.is_empty(), "it sent itself to a dock");
    for (key, ground_level) in &picked {
        assert_eq!(*ground_level, Some(true), "a ground-level dock, whatever its size: {key:?}");
        let b = play.units.iter().position(|u| u.logical_id == key.0).expect("the dock's building");
        assert_eq!(play.units[b].clan, Some(2), "one of its own clan's buildings: {key:?}");
    }
    assert!(refitted.is_some(), "and is refitted there within ten minutes: life {}", life(&play));
}

/// C01 Mission 02's briefing leaves its stop 5 along the way it came to it, holding z 140, and
/// turns into the bridge, as the recording's eye does ("Let's Play - Parkan: Iron Strategy, Part
/// 1", its places fitted to the bridge's four green sign lights, the edge's start at 365.13 s).
///
/// Both terms `iron3d.dll:0x10030a10` takes for the edge after a stop are the stop's camera less
/// itself (docs/21, "Every frame of the path, exactly"): with the stop after's in their place the
/// eye swung south-west and up to z 187, 40 to 80 m off these six places. As read it is 0.3 to
/// 4.6 m off them, about the spread of the recorded eyes, which the best Hermite misses by 1.3 m
/// rms.
#[test]
#[ignore = "needs the game install"]
fn c01_m02s_briefing_leaves_its_stop_5_along_the_way_it_came_as_the_recordings_eye_does() {
    use parkan_world::briefing::Briefing;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C01_MISSION_02).unwrap();
    let mut b = Briefing::open(&game, &dir).unwrap().expect("C01 M02 has a briefing");
    let start: f64 = b.flythrough.stops[..5].iter().map(|w| w.dwell + w.edge_time).sum();
    // The recording's seconds, the eye and the way it looks.
    let seen = [
        (368.38, [793.2, 155.0, 140.5], [-0.5575, 0.8265, -0.0782]),
        (368.93, [782.1, 163.3, 141.5], [-0.5934, 0.8017, -0.0713]),
        (369.48, [773.8, 171.6, 141.6], [-0.6249, 0.7782, -0.0633]),
        (370.82, [749.3, 192.5, 140.7], [-0.6725, 0.7386, -0.0469]),
        (371.40, [735.8, 201.1, 141.3], [-0.6808, 0.7311, -0.0441]),
        (371.98, [727.3, 210.6, 141.4], [-0.6947, 0.7181, -0.0411]),
    ];
    let mut t = 0.0;
    for (at, eye, look) in seen {
        let when = start + at - 365.13;
        while t < when {
            b.frame(t);
            t += 0.001;
        }
        let e = b.eye();
        let off = e.position.distance(glam::Vec3::from_array(eye));
        assert!(off < 6.0, "at {at} s the eye is {} and {off} m off", e.position);
        let turned = e.forward.angle_between(glam::Vec3::from_array(look)).to_degrees();
        assert!(turned < 1.0, "at {at} s it looks {turned} degrees aside");
    }
}

/// C02 Mission 04's briefing shows the enemy's Main Teleport at 49.5 s with its arch's field on
/// and its mast's head turning under its sparks, as the recording does ("Let's Play - Parkan:
/// Iron Strategy, Part 4", 16:18.5).
///
/// A briefing pauses the units alone (`iron3d.dll:0x100a1cb8` walks the queue's list of class 4),
/// so the teleport's places tick: its clan holds both generators, the byte goes up and the three
/// `f_teleport_on` loop (docs/13, "A building's load group"). The head is a part bolted to the
/// mast, `u_mtp_def_a_01`, whose own controller is merged into the building's: its class-21
/// component turns node 1 at half a turn a second, its load group makes two `deflector` sparks
/// and their hum, and the hum takes its time from the turn.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_briefing_shows_the_enemys_teleport_at_work_and_its_deflector_turning_under_its_sparks() {
    use parkan_formats::mission;
    use parkan_world::fx::Owner;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    let t = object_target(&play, &m, "mtp_m_n1.dat");
    play.paused = true;
    let units: Vec<glam::Vec3> = play.robots.iter().map(|(_, r)| r.walker.body.position).collect();
    play_for(&mut play, 2.0, |_| {});

    for id in 2000..=2002 {
        let field = play.fx.owned(Owner::Building(t, id)).next().expect("a field");
        assert_eq!((field.effect.name.as_str(), field.mode), ("f_teleport_on", 2), "the fields loop");
    }
    for ((_, r), before) in play.robots.iter().zip(&units) {
        assert!(r.walker.body.position.truncate().distance(before.truncate()) < 0.5, "the units stand");
    }

    // Part 1 is the deflector, its effects under its number × 0x10000.
    let part = 1;
    let key = |id: i32| Owner::Building(t, (part as i32) << 16 | id);
    for id in [0, 1] {
        let spark = play.fx.owned(key(id)).next().expect("a spark");
        assert_eq!(spark.effect.name, "deflector");
    }
    let spoke = |play: &mut parkan_world::play::Play| {
        let origin = play.battle.combat.targets[t].parts[part].nodes[1].translation;
        let spark = play.fx.owned(key(0)).next().unwrap().frame.origin;
        let hum = play.fx.owned(key(3)).next().expect("its hum");
        assert_eq!(hum.effect.name, "fort_defl_s");
        let out = spark.truncate() - glam::Vec2::new(origin[0] as f32, origin[1] as f32);
        (out, hum.value)
    };
    let (before, value) = spoke(&mut play);
    assert!(before.length() > 5.0, "on a vane, off the axis: {before}");
    play_for(&mut play, 1.0, |_| {});
    let (after, later) = spoke(&mut play);
    // Half a turn in a second: the spark stands across the axis from where it stood.
    assert!((before + after).length() < 0.3, "half a turn: {before} then {after}");
    assert!(((later - value).rem_euclid(1.0) - 0.5).abs() < 0.02, "and its hum with it: {value}, {later}");
}

/// The lamps burn by night (docs/11, "A lamp burns by night"): C02 M04 opens at 01:20 and its
/// sun's light passes 1.1 at 01:42, 14.3 s into the briefing, where the recording's lamps go out
/// between 13.7 and 14.0 s. The balls at the teleport arch's two tips stand at time 1 before it and
/// at 0 after, where only the lamp's own rim is drawn and no light given. What is raised by day
/// was not standing when the sun told everyone, so its own burn on.
#[test]
#[ignore = "needs the game install"]
fn c02_m04s_lamps_go_out_as_its_suns_light_passes_1_1_and_a_building_raised_by_day_keeps_its_own() {
    use parkan_formats::fxid::FX_HELD_BY_DAY;
    use parkan_formats::mission;
    use parkan_formats::mission::KIND_BUILDING;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C02_MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = campaign_play(gamedir::C02_MISSION_04);
    play.load_weather(&dir);
    let teleport = object_target(&play, &m, "mtp_m_n1.dat");
    play.paused = true;
    // How many of a target's lamps stand at their end and how many at 0.
    let lamps = |play: &parkan_world::play::Play, t: usize, names: &str| {
        let now = play.hero.time_ms;
        let of: Vec<f32> = play
            .fx
            .instances
            .iter()
            .filter(|(o, i)| o.target() == Some(t) && i.effect.header.flags & FX_HELD_BY_DAY != 0)
            .filter(|(_, i)| i.effect.name.starts_with(names))
            .map(|(_, i)| i.t(now))
            .collect();
        (of.iter().filter(|&&t| t == 1.0).count(), of.iter().filter(|&&t| t == 0.0).count())
    };
    play_for(&mut play, 13.9, |_| {});
    assert_eq!(lamps(&play, teleport, "f_balllight_r"), (2, 0), "before the turn");
    play_for(&mut play, 0.8, |_| {});
    assert_eq!(lamps(&play, teleport, "f_balllight_r"), (0, 2), "after it");
    let mut lights = Vec::new();
    for (o, i) in &play.fx.instances {
        if o.target() == Some(teleport) && i.effect.header.flags & FX_HELD_BY_DAY != 0 {
            i.lights(play.hero.time_ms, &mut lights);
        }
    }
    assert!(lights.is_empty(), "and no lamp of it gives light: {}", lights.len());

    // A second of one of the mission's own lamp-carrying buildings, stood up by day.
    let (first, lit) = (0..play.units.len())
        .filter(|&t| t != teleport && play.units[t].kind == KIND_BUILDING)
        .map(|t| (t, lamps(&play, t, "").1))
        .find(|&(_, n)| n > 0)
        .expect("a building with lamps, put out");
    let path = m.objects[play.battle.placed[first].object].path.clone();
    let type_word = play.units[first].type_word;
    let from = play.battle.combat.targets[teleport].position;
    let second = (0..32)
        .find_map(|i| {
            let way = glam::Vec2::from_angle(i as f32 * std::f32::consts::TAU / 8.0);
            let at = (from.truncate() + way * (150.0 + 100.0 * (i / 8) as f32)).extend(0.0);
            let at = at.with_z(play.ground.below(at.x, at.y, 1.0e5)?.point.z);
            play.stand_building(play.player_clan, type_word, &path, at, -1)
        })
        .expect("room for a second");
    play_for(&mut play, 1.5, |_| {});
    assert_eq!(lamps(&play, second, "").1, 0, "raised by day, none of its lamps is held");
    assert!(lamps(&play, second, "").0 > 0, "and they burn");
    assert_eq!(lamps(&play, first, "").1, lit, "as the first's are");
    assert_eq!(lamps(&play, teleport, "f_balllight_r"), (0, 2), "the teleport's still are");
}

/// The two placed L-2f flyers with the Large Battle Turret 4L1 that a let's play rides, flown as
/// its players fly them, by the figures the panel shows (`0x1003f900`, the velocity's length in
/// km/h): *Ballen's Crossing*'s `23lfly1` (Part 3, `UfyUzq8k2kY`, 17:30.0-17:37.0 level at 77 and
/// climbing at 85; its command page reads 77 kph at 18:11), and *Foggy Island*'s neutral
/// `3ffly1n`, taken by the hero's Enter (Part 7, `SClHxo5ydjQ`, 15:31.0-15:35.0 level at 42,
/// altitude 41 throughout; 15:35.5-15:36.5 climbing at 47, 41 to 49 in 1.5 s). Mission 04's own
/// design, the same chassis and turret with no gun, is never flown in a recording (docs/34,
/// "Mission 04, Teleport, end to end").
#[test]
#[ignore = "needs the game install"]
fn the_let_plays_l_2f_flyers_with_the_large_battle_turret_fly_level_and_climb_at_their_panels_figures() {
    use parkan_formats::mission::KIND_UNIT;
    const TICK: f64 = 1000.0 / 60.0;
    let speed = |play: &parkan_world::play::Play| {
        (glam::Vec3::from_array(play.driven().walker.body.velocity).length() * 3.6).round() as i32
    };
    let run = |play: &mut parkan_world::play::Play, seconds: f32| {
        for _ in 0..(seconds * 60.0) as usize {
            play.update_input();
            play.tick(TICK, [0.0; 2]);
        }
    };
    let mut measured = Vec::new();
    for (path, id, neutral) in
        [(gamedir::C02_MISSION_02, 2, false), ("MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.04", 17, true)]
    {
        let mut play = campaign_play(path);
        let t = play.units.iter().position(|u| u.logical_id == id && u.kind == KIND_UNIT).expect("the L-2f");
        let at = play.battle.combat.targets[t].position;
        assert!(play.stand_at(at.x + 8.0, at.y, 0.0));
        run(&mut play, 0.5);
        if neutral {
            play.targets.current = Some(t);
            assert!(play.enter(), "the hero's Enter takes the neutral flyer");
        }
        assert!(play.board(t), "boarded");
        // Up out of the ground's way, then on W and R, then W alone.
        play.key("SCAN_R", true);
        run(&mut play, 3.0);
        play.key("SCAN_W", true);
        run(&mut play, 4.0);
        let climbing = speed(&play);
        play.key("SCAN_R", false);
        run(&mut play, 2.0);
        measured.push((speed(&play), climbing));
    }
    assert_eq!(measured, vec![(77, 85), (42, 47)], "level and climbing, km/h");
}

/// The one large flyer on any recording on hand that its AI takes to a place: *Ballen's
/// Crossing*'s `23lfly1`, its 77 km/h, on the Route the let's play's player gives it (Part 3,
/// `UfyUzq8k2kY`, *[moving]* from 18:18; docs/34, "Mission 04, Teleport, end to end"). Its mark
/// on the satellite map, read at 6 frames a second and put back into the world by the map's
/// read rule (docs/35, "The satellite map", the side 1996.1 m), leaves (756.3, 1124.3) at
/// 1096.3 s and stands on the route's first point, (905.7, 1398.8), from 1113.4 s: 312 m in
/// 17.1 s, each end to a map pixel, 7.8 m, and a sixth of a second. Its middle 172 m, from
/// (796.1, 1202.3) to (881.1, 1352.0), take 9.0 s. The engine's go flies the same leg, from a
/// hover 10 m up, in the same time. The enemy's units the player had fought by then are out
/// of its way.
#[test]
#[ignore = "needs the game install"]
fn ballens_crossings_l_2f_flies_its_routes_first_leg_in_the_recordings_time() {
    use parkan_formats::mission::KIND_UNIT;
    use parkan_sim::orders::{GO, Order, Target};

    let mut play = campaign_play(gamedir::C02_MISSION_02);
    let t = play.units.iter().position(|u| u.logical_id == 2 && u.kind == KIND_UNIT).expect("the L-2f");
    let (start, goal) = (glam::Vec2::new(756.3, 1124.3), glam::Vec2::new(905.7, 1398.8));
    let (a, b) = (glam::Vec2::new(796.1, 1202.3), glam::Vec2::new(881.1, 1352.0));
    let player = play.player_clan;
    for u in 0..play.units.len() {
        if play.units[u].kind == KIND_UNIT && play.units[u].clan == Some(1) {
            play.units[u].clan = Some(player);
        }
    }
    let r = play.robots.iter().position(|(rt, _)| *rt == t).unwrap();
    let ground = |play: &parkan_world::play::Play, at: glam::Vec2| {
        play.ground.below(at.x, at.y, 1.0e5).expect("ground").point.z
    };
    let hover = start.extend(ground(&play, start) + 10.0);
    put(&mut play.robots[r].1.walker, &play.ground, hover);
    play_for(&mut play, 2.0, |_| {});
    play.select_unit_alone(t);
    play.dispatch(Order {
        code: GO,
        parameter: 0,
        target: Target::Place(goal.extend(ground(&play, goal)).to_array()),
    });
    let from = play.robots[r].1.walker.body.position.truncate();
    let along = (goal - start).normalize();
    let (mut moved, mut at_a, mut at_b, mut there) = (None, None, None, None);
    for tick in 1..=(60 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let now = tick as f32 / 60.0;
        let p = play.robots[r].1.walker.body.position.truncate();
        if moved.is_none() && p.distance(from) > 0.5 {
            moved = Some(now);
        }
        if at_a.is_none() && (p - a).dot(along) > 0.0 {
            at_a = Some(now);
        }
        if at_b.is_none() && (p - b).dot(along) > 0.0 {
            at_b = Some(now);
        }
        if p.distance(goal) < 4.0 {
            there = Some(now);
            break;
        }
    }
    let leg = there.expect("it gets there") - moved.unwrap();
    let middle = at_b.unwrap() - at_a.unwrap();
    assert!((leg - 17.1).abs() < 1.0, "the recording's 17.1 s: {leg}");
    assert!((middle - 9.0).abs() < 0.6, "the recording's 9.0 s: {middle}");
}

/// The same Route with C02 Mission 02's enemy left in place, as the twentieth round first flew
/// it and saw the L-2f "stop" some 100 m short (docs/34, "Mission 04, Teleport, end to end"). It
/// does not stop: it is shot down. Clan 1's three warbots on patrol by the route's start (`bl_m_01`,
/// 749 a shot) empty the shield sectors that face them, and the two `23tower`s that stand 100 m
/// from the route's first point, each with a 350 m radar and a homing `fm_h_01` of 2,500, fire as
/// it comes into their radar; the first missile lands on an emptied sector and takes the 1,236
/// left in node 0 at 14 s, 117.5 m short of the point. Its go walks to the end. Since its Wizard
/// samples a state step ahead, as read (docs/24, "How the AI drives a machine"), the missile that
/// brings it down does so at 17.3 s, 45.2 m short.
#[test]
#[ignore = "needs the game install"]
fn ballens_crossings_l_2f_on_its_route_past_the_enemy_is_shot_down_by_a_towers_missile() {
    use parkan_formats::mission::KIND_UNIT;
    use parkan_sim::behaviour::Task;
    use parkan_sim::orders::{GO, Order, Target};

    let mut play = campaign_play(gamedir::C02_MISSION_02);
    let t = play.units.iter().position(|u| u.logical_id == 2 && u.kind == KIND_UNIT).expect("the L-2f");
    let (start, goal) = (glam::Vec2::new(756.3, 1124.3), glam::Vec2::new(905.7, 1398.8));
    let towers: Vec<usize> = (0..play.units.len())
        .filter(|&u| play.units.get(u).is_some_and(|u| u.path.ends_with("23tower.dat")))
        .collect();
    assert_eq!(towers.len(), 2);
    for &u in &towers {
        assert_eq!(play.units[u].clan, Some(1));
        let d = play.battle.combat.targets[u].position.truncate().distance(goal);
        assert!((95.0..110.0).contains(&d), "a tower {d} m from the route's first point");
    }
    let r = play.robots.iter().position(|(rt, _)| *rt == t).unwrap();
    let ground = |play: &parkan_world::play::Play, at: glam::Vec2| {
        play.ground.below(at.x, at.y, 1.0e5).expect("ground").point.z
    };
    let hover = start.extend(ground(&play, start) + 10.0);
    put(&mut play.robots[r].1.walker, &play.ground, hover);
    play_for(&mut play, 2.0, |_| {});
    play.select_unit_alone(t);
    play.dispatch(Order {
        code: GO,
        parameter: 0,
        target: Target::Place(goal.extend(ground(&play, goal)).to_array()),
    });
    let mut aimed: Vec<(u64, usize, String)> = Vec::new();
    let mut down = None;
    for tick in 1..=(30 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        if !play.battle.combat.targets[t].alive {
            // The round that was on its way to it a tick ago and is gone now.
            let left: Vec<u64> = play.battle.combat.rounds.iter().map(|x| x.id).collect();
            let hit: Vec<_> = aimed.iter().filter(|(id, _, _)| !left.contains(id)).cloned().collect();
            let p = play.robots[r].1.walker.body.position.truncate();
            down = Some((tick as f32 / 60.0, p.distance(goal), hit));
            break;
        }
        let task = play.robots[r].1.behaviour.task();
        assert!(matches!(task, Task::Go { walking: true, .. }), "its go walks on: {task:?}");
        aimed = play
            .battle
            .combat
            .rounds
            .iter()
            .filter(|x| x.target == Some(t))
            .map(|x| (x.id, x.owner.unwrap_or(usize::MAX), play.battle.combat.kinds[x.kind].name.clone()))
            .collect();
    }
    let (at, short, hit) = down.expect("it is shot down on the way");
    assert!((10.0..20.0).contains(&at), "{at} s after the order");
    assert!((30.0..140.0).contains(&short), "{short} m short of the point");
    assert!(
        hit.iter().any(|(_, owner, name)| towers.contains(owner) && name == "fm_h_01"),
        "a tower's missile: {hit:?}"
    );
}

/// An animal's turret component is its chassis controller's own, and its channels pose that
/// mesh as any controller's do (docs/34, "The medusas"; docs/07, "A node can have its own
/// segment"): the part load gives each channel not flagged 4 its node's own segment
/// (`Control.dll:0x1000903c` → `0x10009950`), and the rest of the body plays its state. On C03
/// M01's small spiders, `a_l_04`, the bite's channel and the three it leads play the fangs
/// `Lfng1`, `Rfng1` and `Bfang` on frames 46 to 48 whatever the legs do, and the gun's point
/// `GunM_Y` rides `GPM` through `GPmn` and `Neck` as the state poses them.
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_spiders_bite_on_their_channels_own_segments_while_their_bodies_play_their_states() {
    let mut play = campaign_play(gamedir::C03_MISSION_01);
    let r = play
        .robots
        .iter()
        .position(|(t, _)| play.units[*t].path.to_ascii_lowercase().ends_with("s_arah.dat"))
        .expect("a small spider");
    play_for(&mut play, 2.0, |_| {});
    let robot = &mut play.robots[r].1;
    assert_eq!(robot.turret_part, robot.chassis_part, "its turret is its chassis's own");
    // The bite's barrel channel half way through its stroke, and the three that take its value.
    let bite = robot.rig.channels.iter().position(|c| c.node == 8 && c.first == 46.0).expect("the bite");
    for value in &mut robot.rig.values[bite..bite + 4] {
        *value = 0.5;
    }
    let robot = &play.robots[r].1;
    let mesh = &robot.chassis.mesh;
    let close = |a: &parkan_formats::pose::Pose, b: &parkan_formats::pose::Pose| {
        let p = a.apply([0.3, 0.7, 0.2]);
        let q = b.apply([0.3, 0.7, 0.2]);
        (0..3).all(|i| (p[i] - q[i]).abs() < 1e-4)
    };
    let f = robot.walker.frames(robot.time_ms);
    let (a, b, w) = (f64::from(f.a), f64::from(f.b), f64::from(f.weight));
    let mut moved = 0;
    for fang in [1, 2, 3] {
        let own = robot.chassis_pose(0).compose(&mesh.pose_at(fang, 47.0));
        assert!(close(&robot.chassis_pose(fang), &own), "fang {fang} on frame 47");
        let state = robot.chassis_pose(0).compose(&mesh.walk_pose(fang, a, b, w));
        moved += usize::from(!close(&own, &state));
    }
    assert!(moved > 0, "the state's frames would have posed the fangs elsewhere");
    // The gun's point through the body as the state poses it, `GPM` on its channel's frame.
    let gun = robot.points.iter().position(|p| p.name == "GunM_Y").expect("GunM_Y");
    let (at, _) = robot.point(gun).unwrap();
    let pose = robot.placement().compose(&robot.chassis_pose(7));
    let p = robot.points[gun].position.map(f64::from);
    let want = pose.apply(p);
    assert!((0..3).all(|i| (f64::from(at.to_array()[i]) - want[i]).abs() < 1e-3), "{at} against {want:?}");
}

/// Single.01's enemy runs `scream`, whose `Problems0` asks function 58 for its buildings to
/// upgrade one by one until it answers `ERROR`. Answered, the loop ends at once -- none of its
/// buildings' next steps is researched -- and the 23 nodes after it run: the first factory wanted
/// guarded, and, with fewer than three medium towers, a tower wanted, which its builder is sent
/// to put up on function 18's site, on the spiral about the base and 250 from every building.
/// The base radius is taken at the takt's head, 100 past the farthest building inside 700
/// (`ai.dll:0x10006700`). With every part researched, the control, the loop names buildings and
/// wants them upgraded (docs/15, "Function 58 walks the buildings to upgrade").
#[test]
#[ignore = "needs the game install"]
fn single_01s_enemy_gets_past_its_upgrade_loop_and_sends_a_builder_to_a_tower_site() {
    use parkan_formats::mission::KIND_BUILDING;

    const TOWER_MEDIUM: u32 = 0x8010_0000;
    const BUILD: i32 = 7;
    let first_takt = |full: bool| {
        let mut play = campaign_play_at("MISSIONS/Single.01", Some(1));
        play.research.full = full;
        play.tick(1000.0 / 30.0, [0.0; 2]);
        play
    };
    let play = first_takt(false);
    let clan = play.clans.iter().position(|c| c.name == "Enemy").unwrap() as i64;
    let p = play.progression.as_ref().unwrap();
    assert!(!p.unanswered.contains(&58) && !p.unanswered.contains(&18), "{:?}", p.unanswered);
    let planner = p.planner_of(clan).unwrap();
    let buildings: Vec<glam::Vec2> = (0..play.units.len())
        .filter(|&t| play.units[t].kind == KIND_BUILDING && play.units[t].logical_id != -1)
        .map(|t| play.battle.combat.targets[t].position.truncate())
        .collect();
    let base = glam::Vec2::from(planner.base);
    let own_far = (0..play.units.len())
        .filter(|&t| play.units[t].kind == KIND_BUILDING && play.units[t].clan == Some(clan))
        .map(|t| play.battle.combat.targets[t].position.truncate().distance(base))
        .filter(|&d| d < 700.0)
        .fold(0.0_f32, f32::max);
    assert!((planner.radius - (own_far + 100.0).min(700.0)).abs() < 0.01, "{} {own_far}", planner.radius);
    let wanted =
        |name: &str| planner.standing().filter(|(_, q)| q.name == name).map(|(_, q)| q.p).collect::<Vec<_>>();
    assert!(wanted("PBM_UPGRADE_NEEDED").is_empty());
    assert_eq!(wanted("PBM_BUILDING_PROTECT").len(), 1, "the 23 nodes after the loop ran");
    assert!(wanted("PBM_BUILDING_NEEDED").iter().any(|p| p[0] == TOWER_MEDIUM));

    let sent: Vec<glam::Vec2> = play
        .robots
        .iter()
        .filter(|(t, _)| play.units[*t].clan == Some(clan))
        .filter_map(|(_, r)| r.order)
        .filter(|o| o.code == BUILD && o.parameter as u32 == TOWER_MEDIUM)
        .filter_map(|o| match o.target {
            parkan_sim::orders::Target::Place([x, y, _]) => Some(glam::Vec2::new(x, y)),
            _ => None,
        })
        .collect();
    assert_eq!(sent.len(), 1, "one builder, sent to the site");
    let site = sent[0];
    assert!(buildings.iter().all(|b| b.distance(site) >= 250.0), "{site} near a building");
    let ring = (site.distance(base) / 150.0).round() * 150.0;
    assert!((site.distance(base) - ring).abs() < 2.0, "{site} on a ring about {base}");
    assert!(play.graph.as_ref().unwrap().usable(site.x, site.y));

    // The control: every part researched, and the loop names the buildings it may upgrade.
    let play = first_takt(true);
    let p = play.progression.as_ref().unwrap();
    let planner = p.planner_of(clan).unwrap();
    let upgrades: Vec<u32> =
        planner.standing().filter(|(_, q)| q.name == "PBM_UPGRADE_NEEDED").map(|(_, q)| q.p[0]).collect();
    assert!(!upgrades.is_empty(), "with every part researched the loop names some");
    assert!(upgrades.iter().all(|&id| p.upgradable.contains(&(id as i32))));
}

/// Function 40 (`ai.dll:0x1000d030`) gives `scream`'s `PBM_MINE_NEEDED_Start` the place its
/// clan's next mine goes. Single.02's two enemies are placed with no mine, ask for one on their
/// first takt, and are answered with the lode no mine claims nearest their base, as `ERROR`
/// with its x and y, which the handler reads as *build a mine there* and sends its builder to.
/// Answered 0, as the engine answered it before, the handler took the 0 for a mine's id and
/// raised a capture of object 0 above everything else it wanted, which never started, and its
/// builder stood (docs/15, "The place list").
#[test]
#[ignore = "needs the game install"]
fn single_02s_enemies_send_their_builders_to_the_free_lode_nearest_their_base() {
    const MINE: u32 = 0x8000_0004;
    const BUILD: i32 = 7;
    let mut play = campaign_play_at("MISSIONS/Single.02", Some(1));
    let scream: Vec<i64> = vec![1, 2];
    let mut sent: std::collections::BTreeMap<i64, glam::Vec2> = Default::default();
    for _ in 0..(30 * 20) {
        play.tick(1000.0 / 30.0, [0.0; 2]);
        for &clan in &scream {
            let order = play
                .robots
                .iter()
                .filter(|(t, _)| play.units[*t].clan == Some(clan))
                .filter_map(|(_, r)| r.order)
                .find(|o| o.code == BUILD && o.parameter as u32 == MINE);
            if let Some(parkan_sim::orders::Target::Place([x, y, _])) = order.map(|o| o.target) {
                sent.entry(clan).or_insert(glam::Vec2::new(x, y));
            }
        }
        if sent.len() == scream.len() {
            break;
        }
    }
    let p = play.progression.as_ref().unwrap();
    assert!(!p.unanswered.contains(&40), "{:?}", p.unanswered);
    for &clan in &scream {
        let planner = p.planner_of(clan).unwrap();
        let base = glam::Vec2::from(planner.base);
        let nearest = p
            .places
            .iter()
            .filter(|l| !l.claimed())
            .map(|l| glam::Vec2::from(l.at))
            .min_by(|a, b| a.distance(base).total_cmp(&b.distance(base)))
            .expect("a free lode");
        let at = *sent.get(&clan).unwrap_or_else(|| panic!("clan {clan}'s builder is sent to build a mine"));
        assert_eq!(at, nearest.trunc(), "clan {clan}: the lode nearest {base}");
        assert!(
            !planner.standing().any(|(_, q)| q.name == "PBM_BUILDING_CAPTURE" && q.p[0] == 0),
            "no capture of object 0"
        );
    }
}

/// C03 Mission 02's Light Tower, Enemy 2's `mtow02`, under the hero's fire from 262 m south of
/// it, where the recording's player stood shooting at it ("Let's Play - Parkan: Iron Strategy,
/// Part 6", 48:46, the target panel reading *"Light Tower"*, 262 m). Its fitted generator,
/// `o_fsh_f_01`, holds 11,000 a sector behind a 0.36 deflector, so the front sector stops 3,960,
/// and each hit on the bubble -- the tower's construction sphere, 46.71 about the middle of its
/// ground plan -- plays `r_shield_g` there (docs/26, "What a shield hit draws"): two green and
/// white half spheres 0.4 of the radius on the hit, and the `ENV_wave_G` quad, 2.4 to 2.5 of the
/// radius across, fading from 0.5 to 0.1 over the effect's 0.5 s.
///
/// The flash is drawn from the first hit. Its template is loaded with the play, so the looks the
/// first draw resolves are its; loaded at the hit, as it was, it had none until something else
/// had the looks resolved again, and its sprites were passed over: the recording's translucent
/// green dome, 350 px across on its 1280 at 1.3 rad, did not show.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_light_tower_flashes_its_green_shield_from_the_first_hit() {
    use parkan_formats::mission;
    use parkan_sim::combat::Event;
    use parkan_world::textures::TextureStore;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C03_MISSION_02).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.02").unwrap();
    let mut play = campaign_play_at(gamedir::C03_MISSION_02, Some(0));
    // The looks resolve as the window's first draw resolves them, before any hit.
    let mut store = TextureStore::open(&game).unwrap();
    play.fx.resolve_looks(&mut store).unwrap();
    let tower = object_target(&play, &m, "mtow02.dat");
    let (centre, radius) = play.battle.combat.targets[tower].bubble_sphere();
    let shield = play.battle.combat.targets[tower].shield.as_ref().expect("the tower's generator");
    assert_eq!((shield.effect.as_str(), shield.max), ("r_shield_g", 11_000.0));
    assert!((shield.strength(0) - 3960.0).abs() < 0.5, "{}", shield.strength(0));

    // The hero 262 m south, its sight brought down to level as a player brings it down.
    assert!(play.stand_at(629.0, 421.0, std::f32::consts::PI));
    let rig = &mut play.hero.robot.rig;
    if let Some(c) = rig.pitch {
        let level = rig.channels[c].initial;
        rig.values[c] = level;
        rig.aim[1] = if rig.upright { 1.0 - level } else { level };
    }
    play.update_input();
    play.tick(1000.0 / 60.0, [0.0; 2]);
    play.input_key("SCAN_LMOUSE", true);
    let mut hit = None;
    for _ in 0..(5 * 60) {
        play.update_input();
        for e in play.tick(1000.0 / 60.0, [0.0; 2]) {
            if let Event::ShieldHit { target, point } = e
                && target == tower
            {
                hit.get_or_insert(point);
            }
        }
        if hit.is_some() {
            break;
        }
    }
    let point = hit.expect("the hero's fire meets the tower's bubble");
    assert!((point.distance(centre) - radius).abs() < 0.5, "on the bubble: {}", point.distance(centre));
    play.update_input();
    play.tick(1000.0 / 60.0, [0.0; 2]);

    let eye = play.eye().position;
    let drawn = play.fx.sprites(play.hero.time_ms, eye, |_| true);
    let of = |name: &str| drawn.iter().find(|(_, s)| s.material.eq_ignore_ascii_case(name)).map(|(_, s)| s);
    let wave = of("ENV_wave_G").expect("the translucent dome is drawn at the first hit");
    assert!(of("NE_shield_g").is_some() && of("NE_shield_w").is_some(), "and the hemispheres on the hit");
    assert!(wave.centre.distance(centre) < 0.5, "the dome stands at the bubble's centre");
    let across = wave.width / radius;
    assert!((2.4..2.5).contains(&across), "2.4 to 2.5 of the radius across: {across}");
    assert!((0.1..=0.5).contains(&wave.alpha), "fading 0.5 to 0.1: {}", wave.alpha);
    eprintln!(
        "the hit {:.1} m from the hero, the dome {:.1} m across at {:.1} m, alpha {:.2}",
        point.distance(eye),
        wave.width,
        wave.centre.distance(eye),
        wave.alpha
    );
}

/// A dock's room lights whoever stands in it red, steadily and whatever the building's clan (docs/24,
/// "A building's rooms light whoever stands in them"). C02 M04's valley Light Tower is the Enemy's,
/// and Part 4's hero stands on its indoor dock with his cockpit red from 21:46.3 to 21:49.8 and no
/// buzz of the dock's glow; The Field Base's generator is no clan of the player's either. The light is
/// the room's own: the 1146 area lights the meshes carry in stream 20, a red floor and a red ceiling
/// of 119 m2 in the tower's dock room and of 92 m2 in the generator's, green ones in their pods'. On
/// the dock a face turned up or down takes more red than the 7 its knee ends at and next to no green, a
/// second and a half on the same; 8 m out it is 2 to 3; a warbot there takes it as the hero does; and
/// the tower's pod room lights green.
#[test]
#[ignore = "needs the game install"]
fn a_dock_room_lights_whoever_stands_in_it_red_steadily_and_whatever_its_clan() {
    use glam::Vec3;
    use parkan_formats::mission;
    use parkan_world::places::{GROUND_LEVEL, PLACE_DOCK};
    use parkan_world::play::RoomLight;

    /// What the six give a face turned to `normal`.
    fn on(light: &RoomLight, normal: Vec3) -> Vec3 {
        light.ways.iter().zip(&light.colours).map(|(w, c)| *c * (-w.dot(normal)).max(0.0)).sum()
    }
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    for (path, name, building) in [
        (gamedir::C02_MISSION_04, "Mission.04", "mtow01.dat"),
        ("MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.03", "Mission.03", "gener01.dat"),
    ] {
        let dir = gamedir::resolve(&game, path).unwrap();
        let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), name).unwrap();
        let mut play = campaign_play(path);
        let t = object_target(&play, &m, building);
        assert_ne!(play.units[t].clan, Some(play.player_clan), "{building}: not the player's");
        play_for(&mut play, 0.5, |_| {});
        assert_eq!(play.room_light(None), None, "{building}: nothing on the landscape");

        // The indoor dock: the one place with a dock's bits and no ground level.
        let set = play.places.iter().find(|s| s.target == t).expect("a building with places");
        let dock = set
            .places
            .iter()
            .find(|p| p.vertex.flags & PLACE_DOCK != 0 && p.vertex.flags & GROUND_LEVEL == 0)
            .expect("an indoor dock");
        let part = &play.battle.combat.targets[t].parts[set.part];
        let at = parkan_world::factory::vertex_world(&dock.vertex, part).unwrap();
        assert!(play.stand_below(at.x, at.y, at.z + 1.0, 0.0));
        play_for(&mut play, 1.0, |_| {});
        let (b, _) = play.hero.walker.ground.and_then(|h| h.solid).expect("on a floor");
        assert_eq!(b, t, "{building}: on its floor");
        let docked = play.room_light(None).expect("the room's light");
        for (side, normal) in [("up", Vec3::Z), ("down", Vec3::NEG_Z)] {
            let got = on(&docked, normal);
            assert!(got.x > 7.0 && got.y.max(got.z) < got.x / 50.0, "{building}, facing {side}: {got}");
        }
        play_for(&mut play, 1.5, |_| {});
        let later = play.room_light(None).expect("the room's light");
        for (a, b) in docked.colours.iter().zip(&later.colours) {
            assert!((*a - *b).length() < 0.01 * a.length().max(1.0), "{building}: steady, {a} then {b}");
        }

        // A warbot on the dock, which the hero has left for the ground.
        let clan = play.player_clan;
        let path = "UNITS\\UNITS\\BATTLE\\24mtrk1.dat";
        let data = parkan_formats::gamedir::resolve(&play.assembly.game, path)
            .and_then(|p| std::fs::read(p).ok())
            .expect("24mtrk1.dat");
        let warbot = parkan_world::factory::Project {
            path: path.to_owned(),
            name: String::new(),
            type_word: u32::from_le_bytes(data[4..8].try_into().unwrap()),
            chassis_size: 3,
            ore: 0.0,
            power: 0.0,
            lines: Vec::new(),
            sphere: None,
        };
        let eight = play.ground.below(at.x + 8.0, at.y, at.z + 1.0).map(|h| h.point);
        if building == "mtow01.dat" {
            let eight = eight.expect("the corridor's floor");
            assert!(play.stand_below(eight.x, eight.y, eight.z + 1.0, 0.0));
            play_for(&mut play, 0.5, |_| {});
            let to_dock = on(&play.room_light(None).expect("still the room's"), Vec3::NEG_X);
            assert!((2.0..3.5).contains(&to_dock.x), "8 m out, facing the dock: {to_dock}");
            assert!(play.stand_on_pod(t));
            play_for(&mut play, 1.0, |_| {});
            let up = on(&play.room_light(None).expect("the pod room's"), Vec3::NEG_Z);
            assert!(up.y > 7.0 && up.x < up.y, "the pod room's floor is green: {up}");
        }
        let bot = play.spawn(&warbot, clan, at, 0.0).expect("a medium tracked warbot");
        let index = play.robots.iter().position(|(r, _)| *r == bot).unwrap();
        put(&mut play.robots[index].1.walker, &play.ground, at);
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let light = play.room_light(Some(bot)).expect("a warbot's too");
        let got = on(&light, Vec3::NEG_Z);
        assert!(got.x > 7.0 && got.y.max(got.z) < got.x / 50.0, "{building}, a warbot: {got}");
        eprintln!(
            "{building}: up {:.1}, down {:.1}, a warbot's down {got:.1}",
            on(&docked, Vec3::Z),
            on(&docked, Vec3::NEG_Z)
        );
    }
}

/// *The Dead City*'s enemy has power to spare at its first takt, and so builds warbots of its best
/// combat designs, on the ground, where "Let's Play - Parkan: Iron Strategy, Part 9 "Dead City""
/// (jCwaTHDE8RM) shows two new ones by about 120 s and its map none but ground units. Its
/// distributor's first step is over all the time since `Init`, the briefing's included (docs/23,
/// "How often, and where it settles"); over none, function 3 answers 0, `Problems0` takes that for a
/// shortage at its 0.2, and the clan spends its minds on the fastest designs, seven unarmed flyers by
/// 64 s.
#[test]
#[ignore = "needs the game install"]
fn c04_m02s_enemy_has_power_to_spare_from_its_first_takt_and_builds_for_the_ground() {
    let mut play = campaign_play_at(gamedir::C04_MISSION_02, Some(0));
    let clan = play.clans.iter().position(|c| c.name == "Enm2").unwrap() as i64;
    let placed = play.units.len();
    let tick = 1000.0 / 30.0;
    play.tick(tick, [0.0; 2]);
    let (out, lack) = play.economy.power[&clan];
    assert!(out - lack > 0.2, "function 3 at the first takt: {out} given, {lack} asked");
    for _ in 0..(135 * 30) {
        play.tick(tick, [0.0; 2]);
    }
    let built: Vec<&str> =
        play.units[placed..].iter().filter(|u| u.clan == Some(clan)).map(|u| u.name.as_str()).collect();
    assert!((2..=4).contains(&built.len()), "the recording's pace: {built:?}");
    // A name's second letter is its chassis: F flies.
    assert!(built.iter().all(|name| name.as_bytes()[1] != b'F'), "ground units alone: {built:?}");
}

/// A briefing's length is in that first step's `dt`: paused under it, no clan is given anything, and
/// the takt that follows has what its generators gave all the while.
#[test]
#[ignore = "needs the game install"]
fn a_clans_first_distribution_step_is_over_its_whole_briefing() {
    let mut play = campaign_play(gamedir::C04_MISSION_02);
    let tick = 1000.0 / 60.0;
    let given = |play: &parkan_world::play::Play| play.economy.power.values().map(|p| p.0).sum::<f32>();
    play.paused = true;
    for _ in 0..(20 * 60) {
        play.tick(tick, [0.0; 2]);
    }
    assert_eq!(given(&play), 0.0, "no step under the briefing");
    play.paused = false;
    play.tick(tick, [0.0; 2]);
    let first = given(&play);
    for _ in 0..60 {
        play.tick(tick, [0.0; 2]);
    }
    // 20 s of briefing and the second the load has left, against a step of 192 to 255 ms.
    let ratio = first / given(&play);
    assert!((21.0 / 0.28..21.1 / 0.19).contains(&ratio), "the first step gave {ratio} times a later one");
}

/// The briefing's camera closes on the hero until it slides out of the frame, and draws it whole to
/// the end ("Let's Play - Parkan: Iron Strategy, Part 8 "Brute Force"", Q5lESz4E-dw, 1:00.2–1:01.8,
/// 25.6 to 27.2 s into C04 M01's briefing): the passes that draw the world put a near plane of 0.5
/// over the 3 the view is made with (docs/21, "What it sees").
#[test]
#[ignore = "needs the game install"]
fn c04_m01s_briefing_closes_on_the_hero_without_cutting_it_open() {
    use parkan_world::briefing::Briefing;

    const MISSION: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.04/Mission.01";
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, MISSION).unwrap();
    let play = campaign_play(MISSION);
    let (centre, _) = play.battle.combat.hero.as_ref().unwrap().agent_sphere;
    let mut b = Briefing::open(&game, &dir).unwrap().expect("C04 M01 has a briefing");
    let mut nearest = f32::MAX;
    for i in 0..(27 * 60) {
        b.frame(f64::from(i) / 60.0);
        let eye = b.eye();
        let to = centre - eye.position;
        let ahead = to.dot(eye.forward);
        // Whether the hero's middle is inside the frame across.
        let across = to.dot(eye.forward.cross(eye.up)).abs();
        if i > 25 * 60 && ahead > 0.0 && across < ahead * (eye.fov_x / 2.0).tan() {
            nearest = nearest.min(ahead);
            assert!(ahead - 1.0 > eye.near, "cut {ahead:.2} m ahead at {:.2} s", f64::from(i) / 60.0);
        }
    }
    assert!(nearest < 4.0, "the camera comes within the view's own 3 of it: {nearest}");
}

/// *The Epilogue*'s last subtitle has an id `TextRes` holds no string for after it, which leaves it
/// on the screen, and then an empty one, which takes it down: "Let's Play - Parkan: Iron Strategy,
/// Part 10" has it from 60.9 to 77.6 s of the briefing (docs/21, "What it says, and in
/// whose voice").
#[test]
#[ignore = "needs the game install"]
fn the_epilogues_last_subtitle_stays_through_a_stop_whose_id_has_no_string() {
    use parkan_world::briefing::Briefing;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, C05_MISSION_02).unwrap();
    let mut b = Briefing::open(&game, &dir).unwrap().expect("The Epilogue has a briefing");
    let (mut t, mut changes, mut last) = (0.0, Vec::new(), String::new());
    while !b.finished() && t < 200.0 {
        b.frame(t);
        if b.subtitle() != last {
            last = b.subtitle().to_owned();
            changes.push((t, last.clone()));
        }
        t += 1.0 / 60.0;
    }
    let up = changes.iter().position(|(_, s)| s.contains("we've lost your signal")).expect("its last words");
    assert!((changes[up].0 - 60.9).abs() < 0.3, "{:?}", changes[up]);
    let (down, next) = &changes[up + 1];
    assert!(next.is_empty() && (down - 77.6).abs() < 0.3, "{down} {next:?}");
}

/// The lamp 45 m over *The Epilogue*'s ground lays its disc under the landscape's face 1699 by 7 mm
/// and level with 1698's: with the vertex nudge the ground hides it on 1699 to some 16 m from the
/// eye, where the recording has a dark wedge, and nowhere on 1698 (docs/11, "The disc's plane is
/// off by the normalise's error").
#[test]
#[ignore = "needs the game install"]
fn the_epilogues_lamp_leaves_one_face_of_the_ground_dark_near_the_eye() {
    use glam::{Mat4, Vec3};
    use parkan_world::briefing::Briefing;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut play = campaign_play(C05_MISSION_02);
    let dir = gamedir::resolve(&game, C05_MISSION_02).unwrap();
    let mut b = Briefing::open(&game, &dir).unwrap().unwrap();
    let mut store = parkan_world::textures::TextureStore::open(&game).unwrap();
    play.paused = true;
    for frame in 0..=(13 * 60) {
        b.frame(f64::from(frame) / 60.0);
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    play.fx.resolve_looks(&mut store).unwrap();
    let eye = b.eye();
    let view = Mat4::perspective_rh(0.8, 4.0 / 3.0, 0.5, 700.0)
        * Mat4::look_to_rh(eye.position, eye.forward, eye.up);
    let discs = play.light_discs(eye.position, view, &Default::default(), eye.fov_x);
    // How much nearer than the ground, or further, the disc of `face` is on the ray to `at`.
    let nearer = |face: usize, at: Vec3| -> f32 {
        let tri = play.ground.land.faces[face]
            .vertices
            .map(|v| Vec3::from(play.ground.land.positions[usize::from(v)]));
        let disc = discs
            .iter()
            .find(|d| {
                d.polygon.len() == 3
                    && d.polygon.iter().all(|(p, _)| tri.iter().any(|c| c.distance(*p) < 0.5))
            })
            .unwrap_or_else(|| panic!("face {face} has a disc"));
        let [p, q, r] = [0, 1, 2].map(|k| disc.polygon[k].0);
        let (n, ray) = ((q - p).cross(r - p), at - eye.position);
        1.0 - n.dot(p - eye.position) / n.dot(ray)
    };
    // From the corner the two faces share, before the eye, back toward it: on either side of
    // their edge.
    let tip = Vec3::new(499.025, 249.513, 102.1177);
    let (dark, lit) = (Vec3::new(-0.75, -0.66, 0.0), Vec3::new(-0.31, -0.95, 0.0));
    for back in [12.0, 14.0, 16.0, 18.0] {
        let at = tip + dark * back;
        assert!(nearer(1699, at) < 0.0, "hidden {back} m back, {} m off", at.distance(eye.position));
    }
    for back in [1.0, 3.0, 5.0] {
        let at = tip + dark * back;
        assert!(nearer(1699, at) > 0.0, "shown {back} m back, {} m off", at.distance(eye.position));
    }
    for back in [1.0, 5.0, 10.0, 15.0, 20.0] {
        assert!(nearer(1698, tip + lit * back) > 0.0, "the next face shows all of its own, {back} m back");
    }
}

/// The hero stands in *The Last Gate*'s briefing with their breath running at their mouth. Its
/// tested point is inside their own body, which hides it from the camera, so the puff keeps the
/// depth test and stays in the body (docs/11, "Bit 8 and the tested point").
#[test]
#[ignore = "needs the game install"]
fn the_heros_breath_is_not_drawn_through_them_in_the_last_gates_briefing() {
    use parkan_world::briefing::Briefing;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mission = "MISSIONS/CAMPAIGN/CAMPAIGN.05/Mission.01";
    let mut play = campaign_play(mission);
    let mut b = Briefing::open(&game, &gamedir::resolve(&game, mission).unwrap()).unwrap().unwrap();
    play.paused = true;
    play.lens = parkan_sim::effects::Lens::new(1024.0, 1.04);
    let mut store = parkan_world::textures::TextureStore::open(&game).unwrap();
    let mut puffs = 0;
    for frame in 0..=(15 * 60) {
        b.frame(f64::from(frame) / 60.0);
        play.tick(1000.0 / 60.0, [0.0; 2]);
        // An effect gives off nothing while nobody draws it, so every frame is.
        if frame < 12 * 60 {
            continue;
        }
        play.fx.resolve_looks(&mut store).unwrap();
        let breath =
            play.fx.instances.iter().find(|(_, i)| i.effect.name.eq_ignore_ascii_case("hero_breath"));
        let mouth = breath.expect("the breath runs").1.frame.origin;
        let near: Vec<_> = play
            .sprites(b.eye().position)
            .into_iter()
            .map(|(_, s)| s)
            .filter(|s| s.centre.distance(mouth) < 3.0)
            .collect();
        puffs += near.len();
        assert!(near.iter().all(|s| !s.overlay), "{frame}: {near:?}");
    }
    assert!(puffs > 0, "it breathes out");
}

/// *The Last Gate*'s generator with nothing near it: the play, the generator, and the flyer of
/// logical id `id`, everything else that flies or walks out of the battle.
fn the_last_gates_generator_and(id: i32) -> (parkan_world::play::Play, usize, usize) {
    let mut play = campaign_play("MISSIONS/CAMPAIGN/CAMPAIGN.05/Mission.01");
    let by_id = |id: i32| play.units.iter().position(|u| u.logical_id == id).unwrap();
    let (generator, flyer) = (by_id(i32::MIN | 5), by_id(id));
    for t in play.robots.iter().map(|r| r.0).filter(|&t| t != flyer).collect::<Vec<_>>() {
        play.battle.combat.targets[t].alive = false;
    }
    (play, generator, flyer)
}

/// Who goes with a building's stage is who hangs on it, and a flyer over it does only down inside its
/// sphere (docs/26, "What hangs on a node goes with its stage"; `Terrain.dll:0x100261fc`-`0x100262ae`).
/// The generator's is 56.9 about a point 16.2 up. The enemy's small flyer, 2.6, hangs on it 40 m up and
/// dies as the node under it is broken; 80 m up it flies on. The monster is 43.3 itself: over the
/// very middle it has 13.6 to spare, and at 80 m up it is nobody's but the landscape's.
#[test]
#[ignore = "needs the game install"]
fn a_flyer_goes_with_the_generators_stage_down_inside_its_sphere_and_flies_on_over_it() {
    use glam::Vec3;

    // The flyer, how high its sphere's centre is put over the generator's own origin, and its fate.
    for (id, up, goes) in [(10, 40.0, true), (10, 80.0, false), (25, 80.0, false)] {
        let (mut play, generator, flyer) = the_last_gates_generator_and(id);
        let (middle, radius) = play.battle.combat.targets[generator].agent_sphere;
        let origin = play.battle.combat.targets[generator].position;
        assert!(
            (radius - 56.95).abs() < 0.01 && (middle.z - origin.z - 16.18).abs() < 0.01,
            "{middle} {radius}"
        );
        let robot = play.robots.iter_mut().find(|(t, _)| *t == flyer).map(|(_, r)| r).unwrap();
        assert!(robot.walker.keeps_floors(), "it flies");
        let own = robot.collision.1;
        assert!((own - if id == 25 { 43.31 } else { 2.62 }).abs() < 0.05, "{own}");
        robot.walker.put(origin + Vec3::new(0.0, 0.0, up) - robot.collision.0);
        play_for(&mut play, 1.0 / 60.0, |_| {});
        let walker = &play.robots.iter().find(|(t, _)| *t == flyer).unwrap().1.walker;
        let (under, face) = walker.ground.and_then(|h| h.solid).expect("a face of the generator under it");
        assert_eq!(under, generator, "at any height it holds the face under it");
        let node = play.ground.solids[under].nodes.iter().find(|n| n.faces.contains(&face)).unwrap();
        let joint = (generator, node.part, node.node);
        assert_eq!(walker.hung, goes.then_some(joint), "{id} at {up}");

        // The hull that node is of, or copies, broken to its next stage.
        let life = play.battle.combat.targets[generator].parts[joint.1].life.as_mut().unwrap();
        let stage = life.nodes[joint.2].stage;
        let broken: Vec<usize> = (1..life.nodes.len()).filter(|&n| life.nodes[n].max > 1.0).collect();
        for n in broken {
            life.lose(n, 0.7 * life.nodes[n].max);
        }
        play_for(&mut play, 1.0 / 60.0, |_| {});
        let life = play.battle.combat.targets[generator].parts[joint.1].life.as_ref().unwrap();
        assert!(life.nodes[joint.2].stage > stage, "the node under it left its stage");
        assert_eq!(play.battle.combat.targets[flyer].alive, !goes, "{id} at {up}");
    }
}

/// So *The Last Gate*'s monster outlives the generator it bombs, from over it, with nobody shooting at
/// it. Started 85 m over its middle, or 20 aside, it is over the very node its own bomb takes a
/// stage off, which until 2026-12-28 was its end, whole.
#[test]
#[ignore = "needs the game install"]
fn c05_m01s_monster_bombs_the_generator_down_from_over_it_and_is_whole() {
    use glam::Vec3;
    use parkan_sim::combat::Event;
    use parkan_sim::orders::{self, Order, Target};

    let mut broken_under_it = 0;
    for aside in [0.0, 20.0, -20.0] {
        let (mut play, generator, monster) = the_last_gates_generator_and(25);
        play_for(&mut play, 1.0, |_| {});
        play.units[generator].clan = Some(play.player_clan);
        let origin = play.battle.combat.targets[generator].position;
        let robot = play.robots.iter_mut().find(|(t, _)| *t == monster).map(|(_, r)| r).unwrap();
        robot.walker.put(origin + Vec3::new(0.0, aside, 85.0));
        let order = Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(i32::MIN | 5) };
        robot.order = Some(order);
        robot.behaviour.order(&order);
        let down = (0..60 * 60).any(|_| {
            let events = play.tick(1000.0 / 60.0, [0.0; 2]);
            assert!(play.battle.combat.targets[monster].alive, "lost over the generator, {aside} aside");
            // The part and node of the generator whose face is under it, held however high it is.
            let walker = &play.robots.iter().find(|(t, _)| *t == monster).unwrap().1.walker;
            let under = walker.ground.and_then(|h| h.solid).filter(|&(b, _)| b == generator);
            let nodes = &play.ground.solids[generator].nodes;
            let under = under.and_then(|(_, face)| nodes.iter().find(|n| n.faces.contains(&face)));
            broken_under_it += events
                .iter()
                .filter(|e| {
                    matches!(e, Event::Staged { target, part, node }
                        if *target == generator && under.is_some_and(|n| (n.part, n.node) == (*part, *node)))
                })
                .count();
            play.progression.as_ref().unwrap().progress.owner(i32::MIN | 5) == 65534
        });
        assert!(down, "the generator destroyed");
        let (left, full) = play.battle.combat.targets[monster].life_totals();
        assert!(left > 0.99 * full, "{left} of {full}");
    }
    assert!(broken_under_it > 0, "no stage went under it, so nothing was tried");
}

const C05_MISSION_02: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.05/Mission.02";

/// A unit's guns count by property 6, each its round's own hit points and its explosion's damage
/// (docs/14, "Ids 5 and 6 are damage a second"; docs/15, "What a strength is"): a 37 mm shell is
/// 100, 99 of them its hit points, so a tiny spider with two such guns is worth 8.3, among the 7.6 to
/// 11.3 of the store's tiny designs. Priced by the explosion alone it was worth 0.12, and Outflanking
/// Maneuver's first guard, which asks for 25, took every free warbot there was: the two at
/// the bunker left it at once, where the recording has one still there 1:57 into play ("Let's Play -
/// Parkan: Iron Strategy, Part 1", 9_rcJkRzgZQ, 13:07).
#[test]
#[ignore = "needs the game install"]
fn c01_m03s_first_guard_is_sized_by_what_the_guns_do_and_leaves_the_bunkers_two() {
    let mut play = campaign_play_at(gamedir::C01_MISSION_03, Some(1));
    play.god_mode();
    let unit = |play: &parkan_world::play::Play, id: i32| {
        play.units.iter().position(|u| u.logical_id == id && u.clan == Some(1)).expect("an enemy warbot")
    };
    let guards = [13, 14].map(|id| unit(&play, id));
    for &t in &guards {
        let guns: Vec<f32> = play.machine(t).unwrap().guns.iter().map(|g| g.round_damage).collect();
        assert_eq!(guns, [100.0, 100.0], "two 37 mm guns");
    }
    let stands = |play: &parkan_world::play::Play, t: usize| play.machine(t).unwrap().walker.body.position;
    let posts = guards.map(|t| stands(&play, t));
    for _ in 0..20 * 60 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let own = play.progression.as_ref().unwrap().progress.own(1);
    for id in [11, 12, 13, 14, 17] {
        let worth = own.iter().find(|c| c.id == id).expect("on the clan's map").full;
        assert!((7.6..11.3).contains(&worth), "spider {id} is worth {worth}");
    }
    for (t, post) in guards.into_iter().zip(posts) {
        let gone = stands(&play, t).distance(post);
        assert!(gone < 5.0, "{} is {gone:.0} m off its post by the bunker at 20 s", play.units[t].name);
    }
    let planner = play.progression.as_ref().unwrap().planner_of(1).unwrap();
    let (_, guard) = planner.standing().find(|(_, q)| q.name == "PBM_BUILDING_PROTECT").expect("a guard");
    let mut sent: Vec<i32> = guard.units.iter().flatten().copied().collect();
    sent.sort();
    assert_eq!(sent, [10, 11, 12, 17], "the four others are the guard");
}

/// A place is held by the units about it and by no building (`ai.dll:0x100061ab`), so *Outflanking
/// Maneuver*'s enemy, `c1m3e`, sees its Generator held by nobody, asks for the whole 25 for it and
/// sends the four free warbots nearest; and once they are there the least guarded is the bunker,
/// which is asked for too, and its two spiders are its guard. Counting the buildings, the Generator
/// held itself with 19 and the bunker itself with thousands: the bunker was never asked for, and
/// TSW-6 and TSW-7 went off to the Generator, a kilometre away. Over 30 walk seeds TSW-6 is within
/// 250 m of the bunker at 1:52 in 28, and was in none. The let's play's Part 1 has TSW-6
/// about 90 m from the bunker at 1:52 into play ("Let's Play - Parkan: Iron Strategy, Part 1",
/// 9_rcJkRzgZQ, 13:06 to 13:11), 164 m from where it was placed.
#[test]
#[ignore = "needs the game install"]
fn c01_m03s_generator_is_held_by_nobody_and_tsw_6_is_the_bunkers_own_guard() {
    use parkan_sim::behaviour::{Guarded, Task};
    const GENERATOR: i32 = 0x8000_0001_u32 as i32;
    const BUNKER: i32 = 0x8000_0003_u32 as i32;

    let mut play = campaign_play_at(gamedir::C01_MISSION_03, Some(1));
    play.god_mode();
    let by_id = |play: &parkan_world::play::Play, id: i32| {
        play.units.iter().position(|u| u.logical_id == id && u.clan == Some(1)).expect("the enemy's")
    };
    let (bunker, tsw_6) = (by_id(&play, BUNKER), by_id(&play, 13));
    // What each building the enemy asks to protect was held by as it asked, the first time.
    let mut asked: Vec<(i32, u32)> = Vec::new();
    for _ in 0..112 * 60 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let planner = play.progression.as_ref().unwrap().planner_of(1).unwrap();
        for (_, q) in planner.standing().filter(|(_, q)| q.name == "PBM_BUILDING_PROTECT") {
            if !asked.iter().any(|a| a.0 == q.p[0] as i32) {
                asked.push((q.p[0] as i32, q.p[2]));
            }
        }
    }
    assert_eq!(asked[0], (GENERATOR, 0), "the Generator first, held by nobody");
    assert!(asked.iter().any(|a| a.0 == BUNKER && a.1 < 25), "and the bunker, held by its two: {asked:x?}");
    let Task::Patrol { guarded, radius, .. } = play.machine(tsw_6).unwrap().behaviour.task() else {
        panic!("TSW-6 patrols");
    };
    assert_eq!((guarded, radius), (Guarded::Building(BUNKER), 150.0), "TSW-6 patrols about the bunker");
    let at = |t: usize| play.battle.combat.targets[t].position.truncate();
    let off = at(tsw_6).distance(at(bunker));
    assert!(off < 250.0, "and is by it at 1:52: {off:.0} m");
}

/// A unit that is hit calls every warrior of its clan within 400 of it (`Behavior.dll:
/// 0x1000c260`), and each goes for the hostile warrior, builder or transport nearest the unit that
/// was hit (`0x10001120`): never for the hero who fired, but for the wingman beside him. The let's
/// play's Part 1 shows it on *Outflanking Maneuver* (9_rcJkRzgZQ): the hero's first laser hits
/// TSW-4 at 11:37, near (600, 531), and by 11:56 the wheeled SWW-2 and the flyer SFW-1, which no
/// script orders, have left the towers' gate, 345 and 383 m from there, and are 270 m on their way,
/// 150 m from the player's own SWW-2.
#[test]
#[ignore = "needs the game install"]
fn c01_m03s_units_at_the_gate_answer_a_hit_400_m_off_and_go_for_the_wingman_and_not_the_hero() {
    use parkan_sim::behaviour::Task;
    use parkan_world::play::Play;

    let mut play = campaign_play_at(gamedir::C01_MISSION_03, Some(1));
    play.god_mode();
    let clans = play.clans.len();
    assert!(clans == 5 && play.player_clan == 0, "the player's clan is the first of five");
    let by_id = |play: &Play, id: i32| play.units.iter().position(|u| u.logical_id == id).unwrap();
    let [wingman, flyer, wheeled, spider, bunkers, tower] = [3, 7, 8, 11, 13, 23].map(|id| by_id(&play, id));
    let tick = |play: &mut Play, n: usize| {
        for _ in 0..n {
            play.tick(1000.0 / 60.0, [0.0; 2]);
        }
    };
    let target = |play: &Play, t: usize| {
        play.machine(t).unwrap().behaviour.tasks.iter().find_map(|x| match x {
            Task::Attack { target, limit, .. } => Some((*target, limit.is_some())),
            _ => None,
        })
    };
    tick(&mut play, 60);
    for t in [wingman, flyer, wheeled, bunkers, tower] {
        assert_eq!(target(&play, t), None, "{} has no fight of its own yet", play.units[t].name);
    }
    // The hero hit calls his own: the wingman goes for the hostile nearest him, 369 m off.
    let hero = play.battle.combat.hero_index();
    play.hurt(hero, Some(wheeled));
    tick(&mut play, 1);
    assert_eq!(target(&play, wingman), Some((Some(10), false)), "not the one that fired");
    // TSW-4 on its way to the factory, where the recording has it when it is first hit.
    let ground = play.ground.below(600.0, 531.0, 10_000.0).unwrap().point;
    let i = play.robots.iter().position(|(t, _)| *t == spider).unwrap();
    put(&mut play.robots[i].1.walker, &play.ground, ground + glam::Vec3::Z);
    tick(&mut play, 1);
    play.hurt(spider, None);
    tick(&mut play, 1);
    let nearest = Some((Some(play.units[wingman].logical_id), false));
    assert_eq!(target(&play, wheeled), nearest, "the wheeled one, 345 m off, with no limit");
    assert_eq!(target(&play, flyer), nearest, "and the flyer, 383 m off");
    assert_eq!(target(&play, tower), None, "the tower, 331 m off, cannot move and takes no attack");
    assert_eq!(target(&play, bunkers), None, "the bunker's spider, 613 m off, hears nothing");
}

/// *The Dead City*'s script tells two small flyers of `Enm1`, units 2 and 4, to guard the Small
/// Research Center of its ally `Enm2` (`c4m2e1`'s `Init`), and a small unit told to guard another
/// clan's building takes it first (docs/31, "Guard"): each has the capture, the way out and the
/// guard again to do, makes for the centre's nearest corner and not for a point of the open map, and
/// one of them takes it. The hero, idle, sees none of it from his bunker.
#[test]
#[ignore = "needs the game install"]
fn c04_m02s_two_guards_take_their_allys_research_centre_as_the_mission_opens() {
    use parkan_sim::behaviour::{Guarded, Search, Task, Walk};

    let mut play = campaign_play_at(gamedir::C04_MISSION_02, Some(2));
    let id = i32::MIN | 6;
    let centre = play.units.iter().position(|u| u.logical_id == id).expect("the research centre");
    let clan = |play: &parkan_world::play::Play, name: &str| {
        play.clans.iter().position(|c| c.name == name).map(|c| c as i64)
    };
    assert_eq!(play.units[centre].clan, clan(&play, "Enm2"));
    let contour = play.contour(centre);
    let robot = |play: &parkan_world::play::Play, unit: i32| {
        play.robots.iter().position(|(t, _)| play.units[*t].logical_id == unit).expect("a guard")
    };
    for _ in 0..4 {
        play.tick(1000.0 / 30.0, [0.0; 2]);
    }
    for unit in [2, 4] {
        let robot = &play.robots[robot(&play, unit)].1;
        let tasks: Vec<_> = robot.behaviour.tasks.iter().rev().collect();
        assert!(
            matches!(
                tasks[..],
                [
                    Task::Search { search: Search::Building(a), .. },
                    Task::Leave { from: Some(b), .. },
                    Task::Patrol { guarded: Guarded::Building(c), .. },
                ] if [*a, *b, *c] == [id; 3]
            ),
            "{unit}: {tasks:?}"
        );
        assert!(
            matches!(robot.walk, Some(Walk::To(p, _)) if contour.contains(&p)),
            "{unit} makes for a corner of it: {:?}",
            robot.walk
        );
    }
    let taken = (0..120 * 30).position(|_| {
        play.tick(1000.0 / 30.0, [0.0; 2]);
        play.units[centre].clan == clan(&play, "Enm1")
    });
    eprintln!("taken after {:?} s", taken.map(|n| n / 30));
    assert!(taken.is_some(), "in two minutes");
}
