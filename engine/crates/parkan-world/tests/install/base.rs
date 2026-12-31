//! A base at work: factories and their doors, research, the builder, a mine, its ore and
//! the outpost.

use crate::common::*;
use parkan_formats::gamedir;

#[test]
#[ignore = "needs the game install"]
fn mission_02s_factory_pod_captures_the_factory_and_opens_its_screen() {
    use parkan_world::play::Mode;
    use parkan_world::progress::{Say, Sender};

    let (mut play, _) = mission_02_play();
    // The pod, node 25 of fr_b_plant, over the pod room's floor 12.4 below the entrance
    // (docs/24, "Walking into a building").
    let w = &mut play.hero.walker;
    w.put(glam::Vec3::new(391.28, 740.08, 146.0));
    w.follow_ground(&play.ground);
    w.from = (w.body.position, w.body.yaw);
    let factory = play.buildings.iter().position(|b| b.doors.len() == 3).unwrap();
    let t = play.buildings[factory].target;
    let (mut tick, mut says) = (0, Vec::new());
    while play.mode() == Mode::OnFoot && tick < 600 {
        play.hero.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        says.append(&mut play.says);
        tick += 1;
    }
    eprintln!(
        "hero at {:?} on {:?}",
        play.hero.walker.body.position,
        play.hero.walker.ground.and_then(|h| h.solid)
    );
    // It opens in 4.5 s at a rate of 0.2, and fires then (docs/27's table).
    let seconds = tick as f32 / 60.0;
    assert!((4.4..4.8).contains(&seconds), "the pod fired at {seconds} s");
    assert_eq!(play.mode(), Mode::Factory(t));
    assert_eq!(play.units[t].clan, Some(play.player_clan));
    assert!(
        says.iter().any(|s| matches!(s, Say::Text(Sender::System, text) if text == "Building is captured")),
        "{says:?}"
    );
    let p = play.progression.as_mut().unwrap();
    assert_eq!(p.progress.owner(0x8000_0001_u32 as i32), 0);
}

/// Mission 02's Large Factory, `fr_b_plant`, and the target it is: its pod room's nodes of 0 hit
/// points copy their hull's stage and fraction (docs/26, "Hit points").
fn mission_02s_factory() -> (parkan_world::play::Play, usize, usize) {
    let (play, _) = mission_02_play();
    let factory = play.buildings.iter().position(|b| b.doors.len() == 3).unwrap();
    let t = play.buildings[factory].target;
    (play, factory, t)
}

/// One of the 58 nodes of 0 hit points that hold up nodes with hit points: the Large Factory's
/// floor `i06`, node 2, under its hull `o01`, node 1, of two stages, and over its front door
/// `i05`, node 3, of 10,000. A hit on it takes nothing (`Control.dll:0x10010fbf`), nor does the
/// hull's loss while over half its life; at its damaged block the floor copies its stage, its last, is hidden and
/// takes the door with it, while the pod room under the other hull `o03`, node 9, stands.
#[test]
#[ignore = "needs the game install"]
fn mission_02s_factory_floor_of_no_hit_points_takes_no_hit_and_goes_with_the_hull_it_copies() {
    let (mut play, _, t) = mission_02s_factory();
    let tick = |play: &mut parkan_world::play::Play| play.tick(1000.0 / 60.0, [0.0; 2]);
    let life = play.battle.combat.targets[t].parts[0].life.as_mut().expect("it takes damage");
    let door = life.nodes[3].max;
    assert_eq!((life.nodes[2].max, life.nodes[1].stages, life.nodes[2].stages), (0.0, 2, 1));
    assert!(door > 0.0 && life.nodes[2].status & 0xc == 0xc, "{:?}", life.nodes[2]);
    assert!(!life.hit(2, 1.0e9), "a hit on the floor takes nothing");
    let most = life.nodes[1].max * 0.45;
    life.lose(1, most);
    tick(&mut play);
    let life = play.battle.combat.targets[t].parts[0].life.as_mut().unwrap();
    assert!(!life.nodes[2].hidden() && !life.nodes[2].destroyed && life.nodes[3].life == door);

    let more = life.nodes[1].max * 0.1;
    life.lose(1, more);
    tick(&mut play);
    let life = play.battle.combat.targets[t].parts[0].life.as_ref().unwrap();
    assert_eq!(life.nodes[1].stage, 1, "the hull at its damaged block");
    assert!(life.nodes[2].hidden() && !life.nodes[2].destroyed, "the floor hidden, not destroyed");
    assert!(life.nodes[3].destroyed && life.nodes[3].hidden(), "and its door gone");
    assert!(!life.nodes[25].hidden() && life.nodes[25].fraction() == 1.0, "the pod room stands");
    assert!(!play.shells.contains(&t));
}

/// The same factory a shell, its node 0 taken as the burn takes it last: the walk takes every
/// hull node with it, and the pod room, copying `o03`'s stage and fraction, goes too. The pod's
/// node reads the hull's fraction of 0, so its item does not step (`Control.dll:0x10020900`,
/// `0x10021820`) and never opens: the hero where the pod was is never taken in (docs/27, "What a
/// pod does with a shell"), and the shell stays nobody's, its record the clan it burnt out as.
#[test]
#[ignore = "needs the game install"]
fn mission_02s_shell_never_opens_its_pod() {
    use parkan_world::play::Mode;
    use parkan_world::progress::Say;

    let (mut play, factory, t) = mission_02s_factory();
    let clan = play.units[t].clan;
    let life = play.battle.combat.targets[t].parts[0].life.as_mut().expect("it takes damage");
    assert!(life.hit(0, 1.0e9), "node 0, of one hit point, taken");
    play.tick(1000.0 / 60.0, [0.0; 2]);
    assert!(play.shells.contains(&t) && play.units[t].clan.is_none(), "a shell, nobody's");
    let life = play.battle.combat.targets[t].parts[0].life.as_ref().unwrap();
    assert!(life.nodes[9].destroyed && !life.nodes[9].hidden(), "the hull, never hidden");
    for n in [17, 19, 23, 25] {
        assert!(life.nodes[n].hidden() && life.nodes[n].fraction() == 0.0, "node {n}: {:?}", life.nodes[n]);
    }
    play.says.clear();
    let w = &mut play.hero.walker;
    w.put(glam::Vec3::new(391.28, 740.08, 146.0));
    w.follow_ground(&play.ground);
    w.from = (w.body.position, w.body.yaw);
    let mut says = Vec::new();
    for _ in 0..600 {
        play.hero.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        says.append(&mut play.says);
        assert_eq!(play.mode(), Mode::OnFoot);
    }
    let pod = play.buildings[factory].pod.as_ref().unwrap();
    assert!(!pod.fired && pod.item.now.iter().all(|&v| v <= 0.0), "{pod:?}");
    assert!(
        !says.iter().any(|s| matches!(s, Say::Text(_, text) if text == "Building is captured")),
        "{says:?}"
    );
    assert_eq!((play.units[t].clan, play.shell_clans.get(&t).copied()), (None, clan));
}

/// A mine's running parts: its class-26 record turns the rotors from its hull `o01`, of hit points,
/// and its second computer wraps on a node of 0 hit points that copies the same hull's fraction;
/// each item asks its node before it steps (`Control.dll:0x10021820`). So a mine made a shell,
/// whose walk takes the hull, stops both where they stood (docs/26, "Hit points").
#[test]
#[ignore = "needs the game install"]
fn c02_m03s_mine_made_a_shell_stops_its_rotors() {
    let mut play = campaign_play("MISSIONS/CAMPAIGN/CAMPAIGN.02/Mission.03");
    let b = play
        .buildings
        .iter()
        .position(|b| b.running.iter().any(|i| b.controller().components[i.component].type_id == 26))
        .expect("a mine with rotors");
    let t = play.buildings[b].target;
    let values = |play: &parkan_world::play::Play| -> Vec<f32> {
        play.buildings[b].running.iter().flat_map(|i| i.now.iter().copied()).collect()
    };
    let before = values(&play);
    play_for(&mut play, 0.5, |_| {});
    assert_ne!(values(&play), before, "the rotors turn");
    let life = play.battle.combat.targets[t].parts[0].life.as_mut().expect("it takes damage");
    assert!(life.hit(0, 1.0e9));
    // Each plays out the step it was in, and holds where that ends.
    play_for(&mut play, 3.0, |_| {});
    assert!(play.shells.contains(&t));
    let stopped = values(&play);
    play_for(&mut play, 2.0, |_| {});
    assert_eq!(values(&play), stopped, "the rotors stand");
}

/// Mode 5 shows the cursor as command mode does, and in view state 1 the pick answers
/// nothing, so it is `ARROW`, drawn last over the screen's text and over the designer's too.
/// The designer's opening replaces the view's flag word, the infrared's `0x20` with it
/// (docs/36, "The cursor in mode 5", "The designer does not pause the world").
#[test]
#[ignore = "needs the game install"]
fn the_factory_screen_and_its_designer_draw_the_arrow_last_and_the_designer_puts_out_the_night_sight() {
    use glam::Mat4;
    use parkan_world::cockpit::Cockpit;
    use parkan_world::hud::{Layer, Pages, Space};
    use parkan_world::play::Mode;
    use parkan_world::text::GameFont;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (mut play, _) = mission_02_play();
    let factory = play.buildings.iter().position(|b| b.doors.len() == 3).unwrap();
    let t = play.buildings[factory].target;
    play.units[t].clan = Some(play.player_clan);
    play.modes.push(Mode::Factory(t));
    let pages = Pages::open(&game).unwrap();
    let mut cockpit = Cockpit::open(&game, &pages, &play).unwrap();
    let (font, menu) = (GameFont::ui(&game, "GAME_FONT").unwrap(), GameFont::ui(&game, "MENU_FONT").unwrap());
    let arrow_page = *cockpit.pages.get("new_ui1").expect("the cursors' page");
    // Left over from command mode: the screen's own pick decides, not this.
    cockpit.commander.cursor_state = 2;
    cockpit.commander.cursor = Some([200.0, 100.0]);
    let last_is_the_arrow = |drawn: &parkan_world::cockpit::Drawn| {
        let top: Vec<_> = drawn.batches.iter().filter(|b| b.layer == Layer::OverText).collect();
        let last = drawn.batches.last().unwrap();
        top.len() == 1
            && last.layer == Layer::OverText
            && last.vertices.len() == 6
            && last.vertices.iter().all(|v| v.page == Some(arrow_page) && v.uv[1] <= 16.0)
    };
    cockpit.update(&mut play, 0.0);
    let drawn = cockpit.draw(&play, Space::new(640.0, 480.0), &font, &menu, Mat4::IDENTITY);
    assert!(!drawn.text.is_empty(), "the screen's words");
    assert!(last_is_the_arrow(&drawn), "the factory screen ends in ARROW's quad on new_ui1's top row");

    play.hero.pilot.switches.infrared = true;
    cockpit.designer.open(&mut play, t, &cockpit.strings).unwrap();
    assert!(!play.hero.pilot.switches.infrared, "the designer's 9 leaves no 0x20 in the hero's view");
    let drawn = cockpit.draw(&play, Space::new(640.0, 480.0), &font, &menu, Mat4::IDENTITY);
    assert!(last_is_the_arrow(&drawn), "over the designer too");
}

#[test]
#[ignore = "needs the game install"]
fn mission_02s_factory_door_opens_for_the_hero_on_its_forecourt_and_shuts_after_it_leaves() {
    use parkan_world::buildings::Phase;

    let (mut play, _) = mission_02_play();
    assert!(play.stand_at(395.8, 915.0, 3.117), "north of the entrance, facing it");
    let b = play.buildings.iter().position(|b| b.doors.len() == 3).expect("fr_b_plant's three doors");
    let t = play.buildings[b].target;
    let node = play.buildings[b].doors[0].nodes[0];
    let z0 = play.battle.combat.targets[t].parts[play.buildings[b].part].nodes[node].translation[2];
    play.hero.key("SCAN_W", true);
    let (mut held_at, mut open_at) = (None, None);
    for tick in 0..400 {
        play.hero.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let d = &play.buildings[b].doors[0];
        if d.held && held_at.is_none() {
            held_at = Some(tick);
            assert_eq!(
                play.hero.walker.ground.and_then(|h| h.solid).map(|s| s.0),
                Some(t),
                "on the forecourt"
            );
        }
        if d.phase == Phase::Open && open_at.is_none() {
            open_at = Some(tick);
        }
    }
    // A rate of 0.4 opens in 2.5 s, its word clearing at 0.9 / 0.4 = 2.25 s after the first
    // step starts, which waits up to 100 ms.
    let (held, open) = (held_at.expect("the hero holds the door"), open_at.expect("the door opens"));
    let seconds = (open - held) as f32 / 60.0;
    assert!((2.2..2.45).contains(&seconds), "open {seconds} s after it was held");
    let z1 = play.battle.combat.targets[t].parts[play.buildings[b].part].nodes[node].translation[2];
    assert!(z0 - z1 > 10.0, "the entrance door sinks: {z0} to {z1}");
    // Walked back out, it closes 5 s after it opened.
    play.hero.key("SCAN_W", false);
    assert!(play.stand_at(395.8, 940.0, 0.0));
    let mut shut_at = None;
    for tick in 0..900 {
        play.hero.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        if play.buildings[b].doors[0].phase == Phase::Shut && shut_at.is_none() {
            shut_at = Some(tick);
        }
    }
    assert!(shut_at.is_some(), "the door shuts once free");
}

#[test]
#[ignore = "needs the game install"]
fn mission_02s_factory_builds_a_free_warbot_which_leaves_by_the_front_door_and_completes_the_objective() {
    use parkan_world::factory::Project;

    let (mut play, _) = mission_02_play();
    let game = gamedir::find(None).unwrap();
    let path = "UNITS\\bld_unit_-2147483647.dat";
    let data =
        std::fs::read(gamedir::resolve(&game, path).expect("the install's design for Tut_2's factory"))
            .unwrap();
    let type_word = u32::from_le_bytes(data[4..8].try_into().unwrap());
    let f =
        play.factories.iter().position(|f| f.logic_id == 0x8000_0001_u32 as i32).expect("the Large Factory");
    assert_eq!((play.factories[f].size, play.factories[f].free_bots), (4, 100));
    let project = Project {
        path: path.to_owned(),
        name: "LFW-2 Warrior".into(),
        type_word,
        chassis_size: 4,
        ore: 411.0,
        power: 226.5,
        lines: Vec::new(),
        sphere: None,
    };
    let t = play.factories[f].target;
    play.units[t].clan = Some(play.player_clan);
    play.factories[f].accept(project);
    let free = play.free_minds(play.player_clan);
    assert_eq!(free, 1, "two minds, the hero holds one");
    assert!(play.start_factory(f, true));
    assert_eq!(play.free_minds(play.player_clan), 0);
    let robots = play.robots.len();
    let mut ticks = 0;
    while play.robots.len() == robots && ticks < 70 * 60 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        ticks += 1;
    }
    let seconds = ticks as f32 / 60.0;
    assert!((59.9..60.2).contains(&seconds), "built in {seconds} s");
    let (unit, robot) = play.robots.last().unwrap();
    assert_eq!(play.units[*unit].clan, Some(play.player_clan));
    let (at, flyer) = (robot.walker.body.position, robot.flyer);
    assert!((at.truncate() - glam::Vec2::new(393.75, 854.91)).length() < 1.0, "at the creation vertex: {at}");
    assert!(matches!(robot.behaviour.task(), parkan_sim::behaviour::Task::Leave { .. }));

    // The escape is routed out along the factory's own paths (docs/31, "The escape"): the
    // hall way from the creation vertex north through the front door, at world y 854.9,
    // 873.4 just inside the door, and 885.4 on the forecourt outside it.
    let bot = play.robots.len() - 1;
    // A flyer made on a building counts itself at its creation vertex, so its walk is searched as
    // a walker's is, and the vertex it stands at is no point of it.
    assert!(flyer);
    let way = play.walker_search(*unit, at, glam::Vec3::new(496.2, 864.5, 154.0)).expect("a search runs");
    let way = way.expect("a way out");
    let ys: Vec<f32> = way.iter().filter(|p| p.on.is_some()).map(|p| p.position.y).collect();
    assert!(ys.len() == 4 && ys[2] > 885.0, "out through the front door: {way:?}");

    // Walking it: the front door (node 3) opens for the bot as it nears it, no shot fired,
    // and its leaf holds the bot inside while it stands in its way (docs/24, "Walking into a
    // building"). The doorway stands at about y 876. The leaf sinks into the floor, 15.4 m in
    // 2.5 s, and pushes from wherever it has got to: the flyer's sphere, 7.5 about a centre 8 m
    // over the floor, goes over it once its top is under that centre, a quarter of a second
    // before the building counts the door open. Its 12.26 m agent sphere, which the pair once
    // pushed out, reached the lintel and both jambs and was held until the faces went.
    const DOORWAY_Y: f32 = 876.0;
    let door = |play: &parkan_world::play::Play| {
        play.buildings.iter().find(|b| b.target == t).expect("the factory's doors").doors[0].phase
    };
    let leaf_top = |play: &parkan_world::play::Play| {
        let node = play.buildings.iter().find(|b| b.target == t).unwrap().doors[0].nodes[0];
        let solid = &play.ground.solids[t];
        let leaf = solid.nodes.iter().find(|n| n.part == 0 && n.node == node).expect("the leaf's faces");
        solid.faces[leaf.faces.clone()].iter().flat_map(|f| [f.a.z, f.b.z, f.c.z]).fold(f32::MIN, f32::max)
    };
    let mut opening_at = None;
    let mut opened_at = None;
    let mut out_at = None;
    for tick in 0..(12 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let phase = door(&play);
        let robot = &play.robots[bot].1;
        // Where its mesh stands, between its step's ends, as the pass and the push see it.
        let at = robot.walker.drawn(robot.time_ms).0;
        if phase == parkan_world::buildings::Phase::Opening && opening_at.is_none() {
            opening_at = Some((tick as f32 / 60.0, at.y));
        }
        if phase == parkan_world::buildings::Phase::Open && opened_at.is_none() {
            opened_at = Some(tick as f32 / 60.0);
        }
        if opened_at.is_none() && at.y >= DOORWAY_Y {
            let (top, centre) = (leaf_top(&play), robot.pair_centre().z);
            assert!(
                phase == parkan_world::buildings::Phase::Opening && top < centre - 3.0,
                "the leaf holds it in while it stands in its way: {at} at tick {tick}, its sphere's \
                 centre at {centre} and the leaf's top at {top}"
            );
        }
        if out_at.is_none() && at.y > DOORWAY_Y && robot.walker.ground.and_then(|h| h.solid).is_none() {
            out_at = Some(tick as f32 / 60.0);
        }
    }
    // The door starts opening once the bot's sphere reaches the leaf's capsule, which runs
    // across the doorway at mid-height 7.7 wide (`IJointMesh` slot 5, docs/24, "Walking into a
    // building"): not from the creation vertex 21 m in, as the leaf's 13.5 sphere had it, but
    // a few metres on. The door is rate 0.4, and the building sees it open at 0.9 / rate,
    // 2.25 s later (docs/27, "Capture"). The link through the door is planned only once it is open
    // and the bot's points have run out (`Behavior.dll:0x1003fde0`; docs/24, "A leg inside a
    // building, and its doors"), so the bot starts through it from rest, and is back on the
    // landscape within six seconds.
    let (opening, from_y) = opening_at.expect("the front door starts opening for the bot");
    let opened = opened_at.expect("the front door opens for the bot");
    let out = out_at.expect("the bot walks out onto the landscape");
    assert!(opening > 0.0 && from_y > 855.5, "held from {from_y} at {opening} s, not the creation vertex");
    assert!(
        (2.2..2.4).contains(&(opened - opening)),
        "the door opens {} s after it starts",
        opened - opening
    );
    assert!(out > opened && out - opened < 6.0, "out {out} s after the door opened at {opened} s");

    assert_eq!(play.factories[f].free_bots, 99);
    // Batch starts no second bot: no mind is free.
    assert!(play.factories[f].build.is_none());
    // "Build a warbot" completes on a Mission run: Plr robots = 2 (docs/34, "Mission 02").
    for _ in 0..(3 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let p = play.progression.as_ref().unwrap();
    assert_eq!(p.progress.objectives[1].state, 1, "{:?}", p.progress.objectives);
}

/// *The Convoy*'s Enemy 1 builds large walkers in its Large Factory at (1064, 670): on the easy
/// level the first is an LSW-3 Warrior, `AI_LS_10.dat` on `R_B_01`, a minute in. Its agent sphere
/// -- hull, turret and guns -- is 13.72 across a door 22.2 wide, and the pair that pushed that
/// sphere out of the hall's walls held the walker at the door for the whole mission, its Leave
/// given again every 10 to 20 s.
///
/// The pair pushes out the collision object's second sphere, a unit's node sphere, held to 7.5
/// on a robot (`Control.dll:0x1001dc9d`, `0x1001df8f`; docs/24, "Collision between objects"):
/// the walker's is 9.59 about a centre 0.3 over its origin, and at 7.5 it clears both jambs
/// and the lintel 15.4 up.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_large_walker_walks_out_of_the_large_factory_it_is_made_in() {
    use parkan_world::buildings::Phase;
    use parkan_world::factory::Project;

    let mut play = campaign_play(gamedir::C03_MISSION_02);
    let f = play
        .factories
        .iter()
        .position(|f| {
            let at = play.battle.combat.targets[f.target].position.truncate();
            at.distance(glam::Vec2::new(1064.0, 670.0)) < 20.0
        })
        .expect("Enemy 1's Large Factory");
    let plant = play.factories[f].target;
    assert_eq!((play.units[plant].clan, play.factories[f].size), (Some(1), 4));

    let path = "UNITS\\UNITS\\AI\\AI_LS_10.dat".to_owned();
    let data = gamedir::resolve(&play.assembly.game, &path)
        .and_then(|p| std::fs::read(p).ok())
        .expect("AI_LS_10.dat");
    let project = Project {
        path,
        name: "LSW-X Warrior".into(),
        type_word: u32::from_le_bytes(data[4..8].try_into().unwrap()),
        chassis_size: 4,
        ore: 0.0,
        power: 0.0,
        lines: Vec::new(),
        sphere: None,
    };
    play.factories[f].build = None;
    // The clan's tree has not researched a walker; the test asks only what the door lets out.
    assert!(play.factories[f].start_project(project, false, 1, true));
    let centre = play.battle.combat.targets[plant].position.truncate();
    let before = play.robots.len();
    let mut bot = None;
    for _ in 0..(70 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        bot = (before..play.robots.len()).find(|&r| {
            let robot = &play.robots[r].1;
            robot.size_class == 4 && robot.walker.body.position.truncate().distance(centre) < 120.0
        });
        if bot.is_some() {
            break;
        }
    }
    let bot = bot.expect("the factory makes the walker");
    let robot = &play.robots[bot].1;
    let made = robot.walker.body.position;
    assert!((robot.collision.1 - 13.72).abs() < 0.01, "its agent sphere: {:?}", robot.collision);
    assert!((robot.bound.1 - 9.578).abs() < 0.01, "its node sphere: {:?}", robot.bound);
    assert_eq!(robot.pair, (robot.bound.0, 7.5), "what the pair pushes out");

    let door = |play: &parkan_world::play::Play| {
        play.buildings.iter().find(|b| b.target == plant).expect("the factory's doors").doors[0].phase
    };
    let (mut opened, mut out) = (None, None);
    for tick in 0..(60 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        if opened.is_none() && door(&play) == Phase::Open {
            opened = Some(tick as f32 / 60.0);
        }
        let robot = &play.robots[bot].1;
        let at = robot.walker.body.position;
        if tick == 0 {
            let on = robot.walker.ground.and_then(|h| h.solid).map(|s| s.0);
            assert_eq!(on, Some(plant), "made on the hall's floor");
        }
        if robot.walker.ground.is_some_and(|h| h.solid.is_none()) && at.distance(made) > 60.0 {
            out = Some((tick as f32 / 60.0, at));
            break;
        }
    }
    let opened = opened.expect("the hall's door opens for it");
    let at = play.robots[bot].1.walker.body.position;
    let (seconds, at) = out.unwrap_or_else(|| {
        panic!(
            "it never left: a minute on it stands at {at}, {:.1} m from where it was made",
            at.distance(made)
        )
    });
    eprintln!("the door open {opened:.1} s in; on open ground at {at}, 60 m off, {seconds:.1} s in");
}

/// What a warbot ordered to take Mission 02's Large Factory from the west met at its west side
/// door `i21`, node 16, of 5,000 hit points.
#[derive(Debug)]
struct WestDoor {
    /// Whether the door's channel ever moved, and whether the building ever counted it open.
    moved: bool,
    opened: bool,
    /// The seconds from the warbot's first coming within 3 m of the gate's outer vertex, 65,
    /// to its first passing the leaf, at world x 367.
    at_gate: Option<f32>,
    /// When the factory was the player's, in seconds.
    taken: Option<f32>,
}

/// An SSW-X of the player's set down west of Mission 02's Large Factory and ordered to capture
/// it, with the west side door's node first shot to 0 where `dead`. Its way in runs the hall way's
/// link 65-58, which names the door with mask 1 (docs/24, "The way to the pod").
fn capture_by_the_west_door(dead: bool) -> WestDoor {
    use parkan_sim::orders::{CAPTURE, Order, Target};
    use parkan_world::factory::Project;

    let (mut play, factory, t) = mission_02s_factory();
    let id = play.units[t].logical_id;
    let west = play.buildings[factory].doors.iter().position(|d| d.nodes == [16]).expect("the west door i21");
    let pod = play.capture_places().into_iter().find(|p| p.id == id).and_then(|p| p.pod).expect("its pod");
    if dead {
        let life = play.battle.combat.targets[t].parts[0].life.as_mut().expect("it takes damage");
        assert!(life.hit(16, 1.0e9), "the door's 5,000 hit points taken");
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let life = play.battle.combat.targets[t].parts[0].life.as_ref().unwrap();
        assert!(life.nodes[16].destroyed && life.nodes[16].hidden(), "the door gone: {:?}", life.nodes[16]);
        assert!(!play.shells.contains(&t) && play.battle.combat.targets[t].alive, "the factory stands");
    }
    let project = Project {
        path: "UNITS\\UNITS\\PREBLD\\tut3_p1.dat".into(),
        name: "SSW-X Warrior".into(),
        type_word: 0x0100_4000,
        chassis_size: 2,
        ore: 0.0,
        power: 0.0,
        lines: Vec::new(),
        sphere: None,
    };
    let spot = clear_ground(&play, glam::Vec3::new(310.0, 790.0, 160.0), glam::Vec3::new(-2.0, 0.0, 0.0));
    let z = play.ground.below(spot.x, spot.y, 1.0e5).map_or(spot.z, |h| h.point.z);
    let unit = play.spawn(&project, play.player_clan, spot.with_z(z + 1.0), 0.0).expect("the SSW-X");
    for _ in 0..60 {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let at = |play: &parkan_world::play::Play| {
        play.robots.iter().find(|(r, _)| *r == unit).unwrap().1.walker.body.position
    };
    let from = at(&play);
    let way = way_in(&mut play, unit, t, from, pod);
    let (outer, inner) = (glam::Vec2::new(363.75, 789.39), glam::Vec2::new(369.87, 789.24));
    let near = |p: &glam::Vec3, v: glam::Vec2| p.truncate().distance(v) < 0.5;
    let through = way.windows(2).any(|w| near(&w[0], outer) && near(&w[1], inner));
    assert!(through, "the way in runs 65-58, through the west door: {way:?}");

    let order = Order { code: CAPTURE, parameter: 0, target: Target::LogicId(id) };
    play.robots.iter_mut().find(|(r, _)| *r == unit).unwrap().1.behaviour.order(&order);
    let door = |play: &parkan_world::play::Play| play.buildings[factory].doors[west].clone();
    let rest = door(&play).item.now;
    let (mut moved, mut opened, mut came, mut passed, mut taken) = (false, false, None, None, None);
    for tick in 0..(90 * 60) {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let (d, p, s) = (door(&play), at(&play), tick as f32 / 60.0);
        moved |= d.item.now != rest;
        opened |= d.phase == parkan_world::buildings::Phase::Open;
        if came.is_none() && p.truncate().distance(outer) < 3.0 {
            came = Some(s);
        }
        if came.is_some() && passed.is_none() && p.x > 367.0 {
            passed = Some(s);
        }
        if play.units[t].clan == Some(play.player_clan) {
            taken = Some(s);
            break;
        }
    }
    WestDoor { moved, opened, at_gate: came.zip(passed).map(|(c, p)| p - c), taken }
}

/// A door whose node is gone stays as it stood, and a link through it is open at once (docs/24,
/// "A leg inside a building, and its doors"). The item update does nothing while the door's node's
/// life fraction reads 0 (`Control.dll:0x10020900`, `0x10021820`), and the hall way's door test
/// takes an item whose node reads 0 as still at its open end (`ArealMap.dll:0x10009b9c`-
/// `0x10009bc2`), so the warbot routed through it does not wait for it. With the door whole, the
/// control, the warbot comes to the gate, the door opens for it in 2.25 s and it waits on that.
#[test]
#[ignore = "needs the game install"]
fn a_warbot_taking_mission_02s_factory_goes_straight_through_the_west_door_whose_node_is_gone() {
    let whole = capture_by_the_west_door(false);
    let gone = capture_by_the_west_door(true);
    eprintln!("whole: {whole:?}\ngone: {gone:?}");
    assert!(whole.moved && whole.opened && whole.taken.is_some(), "the whole door opens for it: {whole:?}");
    assert!(!gone.moved && !gone.opened, "the door whose node is gone stays as it stood: {gone:?}");
    assert!(gone.taken.is_some(), "and the factory is taken through it: {gone:?}");
    let (waited, went) = (whole.at_gate.unwrap(), gone.at_gate.unwrap());
    assert!(went < waited - 1.5, "it does not wait at the gate: {went} s against {waited} s");
}

#[test]
#[ignore = "needs the game install"]
fn a_shot_at_mission_02s_factory_door_passes_the_black_doorway_in_front_of_it_and_opens_it() {
    use glam::Vec3;
    use parkan_sim::combat::Event;
    use parkan_world::buildings::Phase;

    let (mut play, _) = mission_02_play();
    let b = play.buildings.iter().position(|b| b.doors.len() == 3).expect("fr_b_plant's three doors");
    let t = play.buildings[b].target;
    let part_index = play.buildings[b].part;
    let node = play.buildings[b].doors[0].nodes[0];
    // The entrance door `i05` stands between two black `DEFAULT` quads, one on the outer node
    // `o01` and one in the hall (docs/24, "The doorways are black quads"). A round passes
    // them, as a walker does, and strikes the door.
    let door = door_centre(&play, t, part_index, node);
    // Fired from inside the factory's bubble, so that the shot meets no shield on its way: the
    // bubble is the building's construction sphere, 118.8 about its ground plan's middle
    // (docs/24, "A building's second is its construction sphere"), which reaches 36.5 m out in
    // front of this door.
    let muzzle = Vec3::new(door.x, door.y + 30.0, door.z);
    let (bubble, reach) = play.battle.combat.targets[t].bubble_sphere();
    assert!((reach - 118.82).abs() < 0.01, "the Large Factory's construction sphere: {reach}");
    assert!(muzzle.distance(bubble) < reach && (muzzle + Vec3::Y * 10.0).distance(bubble) > reach);
    let (strike, struck, _) =
        play.battle.combat.first_hit(&play.ground, None, muzzle, door, 0.0).expect("a line to the door");
    assert_eq!((strike.node, struck), (Some(node), Some(t)), "the round reaches the door");
    let laser = play.hero.robot.rounds[2].expect("the battle laser's round");
    let direction = (door - muzzle).normalize();
    play.battle.combat.fire(laser, None, muzzle, direction, Vec3::ZERO, 1.0, None).unwrap();
    let mut struck_at = None;
    let mut open_at = None;
    for tick in 0..(60 * 15) {
        for e in play.tick(1000.0 / 60.0, [0.0; 2]) {
            if matches!(e, Event::Struck { target: Some(x), node: Some(n), .. } if x == t && n == node) {
                struck_at.get_or_insert(tick);
            }
        }
        if play.buildings[b].doors[0].phase == Phase::Open {
            open_at.get_or_insert(tick);
        }
    }
    let struck = struck_at.expect("the round strikes the door, not the doorway quad");
    let open = open_at.expect("the door opens");
    assert!(open > struck, "the shot opened it: struck {struck}, open {open}");
}

#[test]
#[ignore = "needs the game install"]
fn mission_02s_outpost_charges_repairs_rearms_and_shields_the_hero_standing_on_its_dock() {
    use parkan_sim::damage::{Life, share_loss};
    use parkan_world::cockpit::panels::life_share;
    use parkan_world::places::PLACE_DOCK;

    let (mut play, _) = mission_02_play();
    let tick = |play: &mut parkan_world::play::Play, seconds: f32| {
        for _ in 0..(seconds * 60.0) as usize {
            play.update_input();
            play.tick(1000.0 / 60.0, [0.0; 2]);
        }
    };
    // Half the hero's life gone, its shield half spent, one sector wholly, and its first gun
    // empty.
    let hurt = |play: &mut parkan_world::play::Play| {
        let full: f32 = play.hero_lives().map(Life::full).sum();
        let mut lives: Vec<&mut Life> = play.hero_lives_mut().collect();
        let left: f32 = lives.iter().map(|l| l.total()).sum();
        share_loss(&mut lives, left - full * 0.5);
        play.hero.guns[0].rounds = 0;
        let shield = play.battle.combat.hero.as_mut().and_then(|h| h.shield.as_mut()).unwrap();
        shield.fills = [0.0, 1.0, 0.5, 0.5, 0.5, 0.5];
    };
    let life = |play: &parkan_world::play::Play| life_share(play.hero_lives());
    let shield = |play: &parkan_world::play::Play| {
        play.battle.combat.hero.as_ref().and_then(|h| h.shield.as_ref()).unwrap().mean_fill()
    };
    // What `hero`'s generator recharges by itself in a second, as a mean fill: 15 of 6 × 1,850.
    let recharge = 15.0 / (6.0 * 1850.0);

    tick(&mut play, 0.5);
    // `fr_l_angar`'s one place is its ground-level dock (docs/27, "The places"): 10 across, 12
    // up and 8.4 down about its vertex, so the hero stands on it from the ground outside.
    let outpost = play.buildings.iter().find(|b| b.doors.is_empty()).unwrap().target;
    let set = play.places.iter().find(|p| p.target == outpost).expect("the Outpost's places");
    assert_eq!(set.places.len(), 1);
    let vertex = set.places[0].vertex;
    assert_eq!(vertex.flags, 0x1000_0620, "a ground-level dock and no pod bit");
    assert!(vertex.flags & PLACE_DOCK != 0);
    let part = &play.battle.combat.targets[outpost].parts[set.part];
    let dock = parkan_world::factory::vertex_world(&vertex, part).expect("the dock's world point");

    // A neutral Outpost charges nobody.
    let away = play.hero.walker.body.position;
    hurt(&mut play);
    let magazine = play.hero.guns[0].magazine;
    assert!(magazine > 0, "the hero's first gun holds a clip");
    put(&mut play.hero.walker, &play.ground, dock);
    tick(&mut play, 2.0);
    assert_ne!(play.units[outpost].clan, Some(play.player_clan));
    assert!((life(&play) - 0.5).abs() < 1e-3, "no charge from another clan's dock: {}", life(&play));
    assert_eq!(play.hero.guns[0].rounds, 0);
    assert!(shield(&play) < 0.5 + 2.5 * recharge, "the shield only recharges itself: {}", shield(&play));

    // Taken, and the hero hurt again away from it.
    assert!(play.stand_on_pod(outpost));
    tick(&mut play, 6.0);
    assert_eq!(play.units[outpost].clan, Some(play.player_clan));
    put(&mut play.hero.walker, &play.ground, away);
    tick(&mut play, 0.5);
    hurt(&mut play);

    // On the dock: a tenth of full life, of the shield's mean fill and of the magazine a second,
    // full in ten seconds.
    play.cues.clear();
    put(&mut play.hero.walker, &play.ground, dock);
    tick(&mut play, 2.0);
    let after = life(&play);
    assert!((after - 0.7).abs() < 0.01, "a tenth of full life a second: {after}");
    let shielded = shield(&play);
    assert!((shielded - 0.7).abs() < 0.01 + 2.0 * recharge, "a tenth of the shield a second: {shielded}");
    // A tenth of the magazine a second less what each tick's rounding down drops: 93 of 100.
    let rounds = play.hero.guns[0].rounds;
    assert!((85..=100).contains(&rounds), "a tenth of a magazine of {magazine} a second: {rounds}");
    tick(&mut play, 9.0);
    assert_eq!(life(&play), 1.0, "full in ten seconds, whatever it is");
    assert_eq!(play.hero.guns[0].rounds, magazine);
    assert!(shield(&play) > 0.9999, "every sector full, the spent one too: {}", shield(&play));

    // The dock's glow runs while it charges, with `f_recharge.wav` in it (docs/13).
    let charged: Vec<String> = play.cues.iter().map(|c| c.sound.to_ascii_lowercase()).collect();
    assert!(charged.iter().any(|s| s == "f_recharge.wav"), "the charging sound: {charged:?}");
    // The class-25 item on the dock's own node runs it, by the record's action 10 in mode 2.
    let set = play.places.iter().find(|p| p.target == outpost).unwrap();
    assert!(set.places[0].working);
    let item =
        set.parts.iter().find(|p| p.node == set.places[0].vertex.joint as i32).expect("the dock's item");
    assert!(item.on && item.running);
    let owner = parkan_world::fx::Owner::Building(outpost, 2000);
    let (_, glow) = play.fx.instances.iter().find(|(o, _)| *o == owner).expect("its glow runs");
    assert!(glow.effect.name.eq_ignore_ascii_case("f_recharge_r"), "{}", glow.effect.name);
    assert!(glow.on && glow.mode == parkan_formats::fxid::TIME_LOOP);
    // It hangs on the field's own `Rech_*` points, which size it to the ground-level dock's
    // cylinder: 10 across and 12 up.
    let axes = glow.frame.axes.map(glam::Vec3::length);
    assert!((14.0..17.0).contains(&axes[0]), "{axes:?} up the field");
    assert!((10.0..13.0).contains(&axes[1]) && (10.0..13.0).contains(&axes[2]), "{axes:?} across it");
    assert!(glow.frame.origin.distance(dock) < 4.0, "over the dock: {} to {dock}", glow.frame.origin);

    // Stepped off it, the charge stops within a place's own 64-128 ms timer, and the glow with
    // it.
    hurt(&mut play);
    put(&mut play.hero.walker, &play.ground, away);
    tick(&mut play, 0.5);
    let off = life(&play);
    play.cues.clear();
    tick(&mut play, 3.0);
    assert_eq!(life(&play), off, "off the dock: {off}");
    let quiet: Vec<String> = play.cues.iter().map(|c| c.sound.to_ascii_lowercase()).collect();
    assert!(!quiet.iter().any(|s| s == "f_recharge.wav"), "the glow is quiet again: {quiet:?}");
    // Action 11 has put it back in its own mode 0, where *t* stays 0: no window of the four is
    // open, so nothing draws, and it is still on, as a load group left it.
    let (_, glow) = play.fx.instances.iter().find(|(o, _)| *o == owner).unwrap();
    assert!(glow.on && glow.mode == glow.effect.header.mode && glow.effect.header.mode == 0);
    assert_eq!(glow.t(play.hero.time_ms), 0.0);
}

#[test]
#[ignore = "needs the game install"]
fn mission_03s_large_factory_starts_with_its_two_prebuilt_designs_the_last_named_first() {
    let (play, m) = mission_03_play();
    let t = object_target(&play, &m, "lplant01.dat");
    let f = play.factories.iter().find(|f| f.target == t).expect("the Large Factory");
    // docs/23, "What `prebuild` does", priced from `tut3_pl.trf`.
    let shown: Vec<(&str, &str, String, String, &[String])> = f
        .projects
        .iter()
        .map(|p| {
            (
                p.path.as_str(),
                p.name.as_str(),
                format!("{:.1}", p.ore),
                format!("{:.1}", p.power),
                &p.lines[..],
            )
        })
        .collect();
    let lines = |l: [&str; 5]| l.map(str::to_owned).to_vec();
    let (p2, p1) = (
        lines(["6 / 2 t", "64 kph", "7 %", "8 %", "300 m"]),
        lines(["7 / 0 t", "43 kph", "8 %", "18 %", "300 m"]),
    );
    assert_eq!(
        shown,
        vec![
            ("units\\units\\prebld\\tut3_p2.dat", "SWW-X Warrior", "118.6".into(), "63.7".into(), &p2[..]),
            ("units\\units\\prebld\\tut3_p1.dat", "SSW-X Warrior", "125.6".into(), "72.7".into(), &p1[..]),
        ]
    );
    assert_eq!(f.selected, Some(0));
    assert!(f.projects.iter().all(|p| p.chassis_size == 2 && p.sphere.is_some()));
}

#[test]
#[ignore = "needs the game install"]
fn a_laser_round_on_mission_03s_bunker_door_opens_it_and_it_shuts_again_once_free() {
    use glam::Vec3;
    use parkan_sim::combat::Event;
    use parkan_world::buildings::Phase;

    let (mut play, m) = mission_03_play();
    let t = object_target(&play, &m, "sbunk01.dat");
    let b = play.buildings.iter().position(|b| b.target == t).unwrap();
    // One door, `i03`, on node 9 at a rate of 0.25 (docs/24, "A shot opens a door").
    assert_eq!(play.buildings[b].doors.len(), 1);
    assert_eq!(play.buildings[b].doors[0].nodes, vec![9]);
    let part = &play.battle.combat.targets[t].parts[play.buildings[b].part];
    let slot = &part.mesh.slots[usize::from(part.mesh.nodes[9].slot_index[0])];
    let [cx, cy, cz, _] = slot.sphere;
    let c = part.nodes[9].apply([cx, cy, cz].map(|v| f64::from(v * part.scale)));
    let door = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
    let z0 = part.nodes[9].translation[2];
    // A muzzle 15 m from the door's middle, the hero far away: the first heading whose line to
    // the door meets the door before anything else.
    let muzzle = (0..32)
        .map(|k| k as f32 * std::f32::consts::TAU / 32.0)
        .flat_map(|a| [0.0, 2.0, 4.0].map(|dz| door + Vec3::new(a.cos(), a.sin(), 0.0) * 15.0 + Vec3::Z * dz))
        .find(|&p| {
            play.battle
                .combat
                .first_hit(&play.ground, None, p, door, 0.0)
                .is_some_and(|(s, x, _)| x == Some(t) && s.node == Some(9))
        })
        .expect("a line to the door");
    let direction = (door - muzzle).normalize();
    let laser = play.hero.robot.rounds[2].expect("the battle laser's round");
    play.battle.combat.fire(laser, None, muzzle, direction, Vec3::ZERO, 1.0, None).unwrap();
    let (mut struck_at, mut open_at, mut shut_at) = (None, None, None);
    for tick in 0..(60 * 20) {
        for e in play.tick(1000.0 / 60.0, [0.0; 2]) {
            if matches!(e, Event::Struck { target: Some(x), node: Some(9), .. } if x == t) {
                struck_at.get_or_insert(tick);
            }
        }
        let d = &play.buildings[b].doors[0];
        assert!(!d.held, "nothing holds the door");
        match d.phase {
            Phase::Open => {
                open_at.get_or_insert(tick);
            }
            Phase::Shut if open_at.is_some() => {
                shut_at.get_or_insert(tick);
            }
            _ => {}
        }
        if open_at == Some(tick) {
            let z1 = play.battle.combat.targets[t].parts[play.buildings[b].part].nodes[9].translation[2];
            assert!(z0 - z1 > 5.0, "the door lowers its 5.76 m: {z0} to {z1}");
        }
    }
    let struck = struck_at.expect("the round strikes the door");
    let open = open_at.expect("the door opens");
    // A rate of 0.25: the building sees it open 3.6 s after the first step, which waits up
    // to 100 ms.
    let seconds = (open - struck) as f32 / 60.0;
    assert!((3.55..3.8).contains(&seconds), "open {seconds} s after the hit");
    let shut = shut_at.expect("the door shuts once free");
    let closed = (shut - open) as f32 / 60.0;
    assert!((5.0..10.0).contains(&closed), "shut {closed} s after it opened");
}

/// The Small Generator's south doorway is two sliding leaves, `i32` and `i31`, each a class-12
/// door of its own on nodes 13 and 14, whose faces carry triangle flags 0 rather than the door
/// face's `0x10`. The hit's opener matches a component's node, property `0x200`
/// (`Control.dll:0x1002bc1f`), against the struck face's, and asks nothing of the face: a round
/// strikes a leaf, and opens that leaf and not the other (docs/24, "A shot opens a door").
#[test]
#[ignore = "needs the game install"]
fn a_laser_round_on_one_of_mission_03s_generator_leaves_opens_that_leaf_alone() {
    use glam::Vec3;
    use parkan_sim::combat::Event;
    use parkan_world::buildings::Phase;

    let (mut play, m) = mission_03_play();
    let t = object_target(&play, &m, "gener01.dat");
    let b = play.buildings.iter().position(|b| b.target == t).unwrap();
    let nodes: Vec<Vec<usize>> = play.buildings[b].doors.iter().map(|d| d.nodes.clone()).collect();
    assert_eq!(nodes, vec![vec![13], vec![14], vec![10], vec![11]], "four leaves, two a doorway");
    let components = play.buildings[b].controller().components.clone();
    for d in &play.buildings[b].doors {
        assert_eq!(components[d.item.component].node, d.nodes[0] as i32, "the record's node is the leaf's");
    }
    let part = play.buildings[b].part;
    let leaf = door_centre(&play, t, part, 13);
    let muzzle = (0..32)
        .map(|k| k as f32 * std::f32::consts::TAU / 32.0)
        .flat_map(|a| [0.0, 2.0, 4.0].map(|dz| leaf + Vec3::new(a.cos(), a.sin(), 0.0) * 12.0 + Vec3::Z * dz))
        .find(|&p| {
            play.battle
                .combat
                .first_hit(&play.ground, None, p, leaf, 0.0)
                .is_some_and(|(s, x, _)| x == Some(t) && s.node == Some(13))
        })
        .expect("a line to the leaf");
    let direction = (leaf - muzzle).normalize();
    let laser = play.hero.robot.rounds[2].expect("the battle laser's round");
    play.battle.combat.fire(laser, None, muzzle, direction, Vec3::ZERO, 1.0, None).unwrap();
    let (mut struck, mut opened) = (false, false);
    for _ in 0..(60 * 3) {
        for e in play.tick(1000.0 / 60.0, [0.0; 2]) {
            struck |= matches!(e, Event::Struck { target: Some(x), node: Some(13), .. } if x == t);
        }
        let d = &play.buildings[b].doors;
        opened |= matches!(d[0].phase, Phase::Opening | Phase::Open);
        assert_eq!(d[1].phase, Phase::Shut, "the other leaf stays shut");
    }
    assert!(struck, "the round strikes the leaf, its faces flagged 0");
    assert!(opened, "and the leaf opens");
}

#[test]
#[ignore = "needs the game install"]
fn c03_m01s_builder_upgrades_the_captured_factory_to_the_medium_one_its_clan_has_researched() {
    use parkan_formats::mission::{KIND_BUILDING, KIND_UNIT};
    use parkan_sim::behaviour::{Task, UpgradeState};
    use parkan_world::cockpit::commander::Panel;

    let mut play = campaign_play(gamedir::C03_MISSION_01);
    // This is a test of the upgrade, and the builder works 180 m from a building the enemy's
    // planner sets a warbot to patrol at 150: where the patrol has brought it by the time the
    // sphere starts turns on how every AI unit steers, and once it has shot the builder dead
    // 42 s in. The progression goes, so no clan plans.
    play.progression = None;
    let player = play.player_clan;
    // The neutral clan's Small Factory, bunker and builder, as capturing them would leave them.
    let of = |play: &parkan_world::play::Play, kind: u32, which: u32| {
        (0..play.units.len())
            .find(|&t| {
                play.units[t].kind == which
                    && play.units[t].type_word == kind
                    && play.units[t].clan == Some(2)
            })
            .unwrap_or_else(|| panic!("the neutral clan's 0x{kind:08x}"))
    };
    let factory = of(&play, 0x8000_0010, KIND_BUILDING);
    let bunker = of(&play, 0x8001_0000, KIND_BUILDING);
    let builder = of(&play, 0x0100_4000, KIND_UNIT);
    assert!(play.units[factory].path.to_ascii_lowercase().contains("splant01"), "the small one");
    for t in [factory, bunker, builder] {
        play.units[t].clan = Some(player);
    }
    let stood = play.battle.combat.targets[factory].position;
    let id = play.units[factory].logical_id;

    // The builders page offers Upgrade Factory (19) and no Build row: this mission's tree has
    // the Medium Factory researched and none of the seven first buildings.
    play.enter_command(bunker);
    let mut panel = Panel::default();
    panel.update(&mut play, 0.0);
    panel.turn(&mut play, 3, 0.0);
    assert_eq!(play.selected_units(), vec![builder]);
    assert_eq!(panel.menu, vec![0, 1, 2, 3, 6, 7, 19], "{:?}", panel.menu);
    assert_eq!(play.upgrade_target(0x8000_0010), Some(factory));
    assert_eq!(play.hq_command(19), Some(parkan_sim::hq::Act::Upgrade(0x8000_0010)));
    let task = |play: &parkan_world::play::Play| {
        play.robots.iter().find(|(t, _)| *t == builder).unwrap().1.behaviour.task()
    };
    assert!(
        matches!(task(&play), Task::Upgrade { building, state: UpgradeState::Going, .. } if building == id),
        "{:?}",
        task(&play)
    );
    assert!(play.roll_back(), "out of command mode");

    // It walks to the factory and stands beside it, and the factory's own sphere starts.
    let run = |play: &mut parkan_world::play::Play, seconds: usize| {
        for _ in 0..(60 * seconds) {
            play.update_input();
            play.tick(1000.0 / 60.0, [0.0; 2]);
        }
    };
    // Its start draws a point 30 to 65 past the factory's construction sphere, across the ground
    // (`0x100338a0`).
    let (centre, r) = play.battle.combat.targets[factory].construction.expect("the factory's sphere");
    let past = |p: glam::Vec3| p.truncate().distance(centre.truncate()) - r;
    play.tick(1000.0 / 60.0, [0.0; 2]);
    let Task::Upgrade { goal: Some(goal), .. } = task(&play) else { panic!("{:?}", task(&play)) };
    assert!((30.0..=65.0).contains(&past(goal)), "{} past the sphere of {r}", past(goal));
    let mut working = None;
    for s in 0..90 {
        run(&mut play, 1);
        if matches!(task(&play), Task::Upgrade { state: UpgradeState::Working, .. }) {
            working = Some(s);
            break;
        }
    }
    let arrived = working.unwrap_or_else(|| panic!("it never reached the factory: {:?}", task(&play)));
    assert!(play.construction.spheres.iter().any(|s| s.target == factory), "the factory's sphere runs");
    // It stands where its walk ended, beside the sphere.
    let off = past(play.battle.combat.targets[builder].position);
    assert!((20.0..70.0).contains(&off), "{off} past the sphere of {r}");

    // 50 s on, the small factory goes and the scheme's next stands where it did, the player's.
    for _ in 0..90 {
        run(&mut play, 1);
        if !matches!(task(&play), Task::Upgrade { .. }) {
            break;
        }
    }
    assert!(!matches!(task(&play), Task::Upgrade { .. }), "the builder is let go: {:?}", task(&play));
    // It stood through the old factory's kill every 250 ms from 26 s and the new one's:
    // invulnerable while it upgrades, which the kill's life-system slot 7 respects.
    assert!(play.battle.combat.targets[builder].alive, "the builder lives");
    assert!(
        !play.battle.combat.targets[factory].alive && play.units[factory].deleted,
        "the small one is gone"
    );
    let made = (0..play.units.len())
        .find(|&t| {
            play.units[t].kind == KIND_BUILDING
                && play.units[t].clan == Some(player)
                && play.units[t].path.to_ascii_lowercase().contains("mplant01")
        })
        .expect("the Medium Factory stands");
    let at = play.battle.combat.targets[made].position;
    assert!(at.truncate().distance(stood.truncate()) < 1.0, "where the small one stood: {at} to {stood}");
    assert_eq!(play.units[made].type_word, 0x8000_0010);
    assert!(play.buildings.iter().any(|b| b.target == made), "with its doors and pod");
    eprintln!("beside the factory {arrived} s in");

    // The row is gone: the Large Factory above it is not researched in this mission's tree.
    play.enter_command(bunker);
    let mut panel = Panel::default();
    panel.update(&mut play, 0.0);
    panel.turn(&mut play, 3, 0.0);
    assert!(!panel.menu.contains(&19), "no Upgrade Factory left: {:?}", panel.menu);
}

/// C03 M01 with the neutral clan's factory and builder made the player's, and the builder at the
/// factory's upgrade: the play, the builder and the factory.
fn an_upgrade_begun() -> (parkan_world::play::Play, usize, usize) {
    use parkan_formats::mission::{KIND_BUILDING, KIND_UNIT};
    let mut play = campaign_play(gamedir::C03_MISSION_01);
    play.progression = None;
    let of = |play: &parkan_world::play::Play, word: u32, kind: u32| {
        let is = |u: &parkan_world::play::Unit| u.kind == kind && u.type_word == word && u.clan == Some(2);
        play.units.iter().position(is).unwrap_or_else(|| panic!("the neutral clan's 0x{word:08x}"))
    };
    let factory = of(&play, 0x8000_0010, KIND_BUILDING);
    let builder = of(&play, 0x0100_4000, KIND_UNIT);
    for t in [factory, builder] {
        play.units[t].clan = Some(play.player_clan);
    }
    play.select_unit_alone(builder);
    assert!(play.can_take(builder), "its buttons are lit before");
    assert!(play.hq_command(19).is_some(), "Upgrade Factory");
    for _ in 0..90 {
        if upgrading(&play, builder) {
            return (play, builder, factory);
        }
        seconds(&mut play, 1);
    }
    panic!("it never begins: {:?}", play.machine(builder).unwrap().behaviour.task());
}

fn seconds(play: &mut parkan_world::play::Play, n: usize) {
    for _ in 0..(30 * n) {
        play.tick(1000.0 / 30.0, [0.0; 2]);
    }
}

fn upgrading(play: &parkan_world::play::Play, builder: usize) -> bool {
    use parkan_sim::behaviour::{Task, UpgradeState};
    matches!(
        play.machine(builder).unwrap().behaviour.task(),
        Task::Upgrade { state: UpgradeState::Working, .. }
    )
}

/// The Medium Factory an upgrade has just made, the last target there is.
fn medium_factory(play: &parkan_world::play::Play) -> usize {
    let made = play.units.len() - 1;
    let path = play.units[made].path.to_ascii_lowercase();
    assert!(path.contains("mplant01"), "the Medium Factory stands: {path}");
    made
}

/// A builder that has begun an upgrade takes no order until it is done
/// (`MBehaviour::MakeNewOrder`, `Behavior.dll:0x100044f6`, `0x10033a60`), so the building is never
/// left in its dome; and the building it makes keeps the old one's logic id (`0x1003371a`), by which
/// the builder's task finds it, waits its sphere out and ends. The engine let the builder go off to
/// anything else: the factory was left under the dome for good, offered for an upgrade again. And
/// an upgrade that did end left the builder's order standing, so that its Manual, Gunner and
/// Automatic buttons stayed grey.
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_builder_takes_no_order_while_it_upgrades_and_can_be_taken_over_once_it_has() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::orders::{GO, Order, Target};

    let (mut play, builder, factory) = an_upgrade_begun();
    let id = play.units[factory].logical_id;
    let task = |play: &parkan_world::play::Play| play.machine(builder).unwrap().behaviour.task();
    assert!(!play.can_take(builder), "its buttons are grey while it upgrades");

    // 35 s in, the dome up, it is sent off somewhere else, as a Route and as Standby are given.
    seconds(&mut play, 35);
    assert!(play.battle.combat.invulnerable.contains(&builder), "nothing hurts it (`0x1003356f`)");
    let away = play.battle.combat.targets[builder].position + glam::Vec3::new(60.0, 0.0, 0.0);
    let go = Order { code: GO, parameter: 0, target: Target::Place(away.to_array()) };
    play.dispatch(go);
    assert!(play.hq_command(0).is_some(), "Standby");
    seconds(&mut play, 1);
    assert!(upgrading(&play, builder), "it goes on with the upgrade: {:?}", task(&play));
    assert!(play.building_itself(factory), "and the factory's sphere with it");
    assert!(!play.hq_rows().contains(&19), "so it is not offered again: {:?}", play.hq_rows());

    // The swap 50 s in, and 4 s more of the new factory's own sphere.
    seconds(&mut play, 16);
    let made = medium_factory(&play);
    assert_eq!(play.units[made].logical_id, id, "under the old one's id");
    assert!(upgrading(&play, builder) && play.building_itself(made), "the builder waits its sphere out");
    seconds(&mut play, 4);
    assert!(!play.building_itself(made));
    assert_eq!(task(&play), Task::Stop, "the builder is done");
    assert!(!play.battle.combat.invulnerable.contains(&builder));
    assert!(play.can_take(builder), "and its buttons are lit again");
    play.dispatch(go);
    assert!(matches!(task(&play), Task::Go { .. }), "and it takes orders: {:?}", task(&play));
}

/// An upgraded building has its own ring for a hole and nothing else. The old one is filed last with
/// the octagon round its sphere, 25 s in, and is deleted at the swap with nobody told; its id
/// answers nothing any more, so each areal the new one's filings cut again is cut without it
/// (`ArealMap.dll:0x10011994`, `0x1000f788`; docs/24, "A building is a static too"). The engine
/// kept the octagon for good, and with it every exit of the new building under a hole.
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_factory_leaves_no_hole_of_the_old_one_once_it_is_upgraded() {
    let holes = |play: &parkan_world::play::Play| play.graph.as_ref().unwrap().holes().to_vec();
    let (mut play, _, factory) = an_upgrade_begun();
    let before = holes(&play).len();
    assert_eq!(play.contour(factory).len(), play.statics.contour(factory).len(), "its ring");
    seconds(&mut play, 30);
    assert_eq!(play.statics.contour(factory).len(), 8, "the octagon round its sphere");
    seconds(&mut play, 30);
    let made = medium_factory(&play);
    assert!(!play.building_itself(made), "the new one is done");
    assert_eq!(holes(&play).len(), before, "one hole for one factory");
    let ring = play.statics.contour(made).to_vec();
    assert!(ring.len() != 8 && holes(&play).contains(&ring), "the new one's ring");
    let ways = play.hall_ways(false);
    let (_, way) = ways.iter().find(|(t, _)| *t == made).expect("its hall way");
    let graph = play.graph.as_ref().unwrap();
    let exits = || way.points.iter().zip(&way.flags).filter(|(_, f)| **f & 1 != 0).map(|(p, _)| p);
    let open = exits().filter(|p| graph.usable(p.x, p.y) && !graph.in_footprint(p.x, p.y)).count();
    assert!(open > 0 && open * 2 > exits().count(), "{open} of {} exits on open ground", exits().count());
}

/// A builder dead with its upgrade half done has the new building made at once
/// (`Behavior.dll:0x10033655`): the old one is not left in its dome.
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_factory_is_made_at_once_when_its_builder_dies_at_the_upgrade() {
    use parkan_world::construction::DOME;
    use parkan_world::fx::Owner;
    let (mut play, builder, factory) = an_upgrade_begun();
    seconds(&mut play, 20);
    assert!(play.fx.owned(Owner::Building(factory, DOME)).next().is_some(), "the dome is up");
    let targets = play.units.len();
    play.battle.combat.life_kill(builder);
    seconds(&mut play, 1);
    assert_eq!(play.units.len(), targets + 1);
    let made = medium_factory(&play);
    assert!(play.fx.owned(Owner::Building(factory, DOME)).next().is_none(), "the old one's dome is gone");
    seconds(&mut play, 5);
    assert!(play.battle.combat.targets[made].alive && !play.building_itself(made));
}

/// A game saved while the engine still let a builder leave its upgrade can hold a factory left in
/// its dome, with no sphere running, and a builder whose order still reads *Upgrade*. Upgrading the
/// factory again takes the dome away with the old building, and the builder can be taken over.
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_factory_left_in_its_dome_by_an_older_save_is_freed_by_upgrading_it_again() {
    use parkan_sim::behaviour::Task;
    use parkan_world::construction::DOME;
    use parkan_world::fx::Owner;
    let (mut play, builder, factory) = an_upgrade_begun();
    seconds(&mut play, 36);
    // As the engine left it.
    play.construction.upgrades.clear();
    play.construction.spheres.retain(|s| s.target != factory);
    play.machine_mut(builder).unwrap().behaviour.tasks = vec![Task::Stop];
    seconds(&mut play, 30);
    assert!(play.fx.owned(Owner::Building(factory, DOME)).next().is_some(), "the dome stays up");
    assert!(play.can_take(builder), "the builder's buttons go by what it is at");

    play.select_unit_alone(builder);
    assert!(play.hq_command(19).is_some(), "it is offered again");
    for _ in 0..90 {
        if upgrading(&play, builder) {
            break;
        }
        seconds(&mut play, 1);
    }
    seconds(&mut play, 56);
    let made = medium_factory(&play);
    assert!(play.fx.owned(Owner::Building(factory, DOME)).next().is_none(), "the dome went with it");
    assert!(play.battle.combat.targets[made].alive && !play.building_itself(made));
    assert!(play.battle.combat.targets[builder].alive && play.can_take(builder));
}

/// A builder already 20 to 70 past the building's construction sphere takes no walk for its
/// upgrade: the task's start leaves it there and its first takt finds its walker done
/// (`Behavior.dll:0x1003393d`-`0x10033975`, docs/32, "The point beside the building").
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_builder_already_beside_the_factorys_sphere_upgrades_it_where_it_stands() {
    use parkan_formats::mission::{KIND_BUILDING, KIND_UNIT};
    use parkan_sim::behaviour::{Task, UpgradeState};
    use parkan_sim::orders::{Order, Target, UPGRADE};

    let mut play = campaign_play(gamedir::C03_MISSION_01);
    play.progression = None;
    let player = play.player_clan;
    let of = |play: &parkan_world::play::Play, kind: u32, which: u32| {
        (0..play.units.len())
            .find(|&t| {
                play.units[t].kind == which
                    && play.units[t].type_word == kind
                    && play.units[t].clan == Some(2)
            })
            .unwrap_or_else(|| panic!("the neutral clan's 0x{kind:08x}"))
    };
    let factory = of(&play, 0x8000_0010, KIND_BUILDING);
    let builder = of(&play, 0x0100_4000, KIND_UNIT);
    for t in [factory, builder] {
        play.units[t].clan = Some(player);
    }
    // 40 past the factory's construction sphere, on the first bearing whose ground is walkable.
    let (centre, r) = play.battle.combat.targets[factory].construction.expect("the factory's sphere");
    let graph = play.graph.as_ref().expect("an areal map");
    let at = (0..64)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 64.0;
            centre.truncate() + glam::Vec2::new(a.cos(), a.sin()) * (r + 40.0)
        })
        .find(|p| graph.usable(p.x, p.y) && !graph.in_footprint(p.x, p.y))
        .expect("walkable ground beside the factory");
    let at = at.extend(play.ground.below(at.x, at.y, 1.0e5).unwrap().point.z + 1.0);
    let index = play.robots.iter().position(|(t, _)| *t == builder).unwrap();
    play.robots[index].1.walker.put(at);
    for _ in 0..60 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let stood = play.battle.combat.targets[builder].position;

    let order =
        Order { code: UPGRADE, parameter: 0, target: Target::LogicId(play.units[factory].logical_id) };
    let robot = &mut play.robots[index].1;
    robot.order = Some(order);
    robot.behaviour.order(&order);
    for _ in 0..30 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let task = play.robots[index].1.behaviour.task();
    assert!(matches!(task, Task::Upgrade { state: UpgradeState::Working, .. }), "{task:?}");
    let moved = play.battle.combat.targets[builder].position.truncate().distance(stood.truncate());
    assert!(moved < 1.0, "it stays where it stood: {moved} m");
    assert!(play.construction.spheres.iter().any(|s| s.target == factory), "the factory's sphere runs");
}

/// A click on an Upgrade row sends each builder to the nearest building of the row's Type it
/// would take (`iron3d.dll:0x10078f60`), not to the first the row test found.
#[test]
#[ignore = "needs the game install"]
fn an_upgrade_row_sends_each_builder_to_the_nearest_building_it_would_take() {
    use parkan_formats::mission::{KIND_BUILDING, KIND_UNIT};

    let mut play = campaign_play("MISSIONS/Single.01");
    play.progression = None;
    let player = play.player_clan;
    let stores: Vec<usize> = (0..play.units.len())
        .filter(|&t| {
            play.units[t].kind == KIND_BUILDING
                && play.units[t].path.to_ascii_lowercase().contains("sstore01")
        })
        .collect();
    assert_eq!(stores.len(), 2, "Single.01's two Small Warehouses");
    for &t in &stores {
        play.units[t].clan = Some(player);
    }
    let kind = play.units[stores[0]].type_word;
    // Neither's Medium Warehouse is researched in this mission's tree, so no row is offered.
    assert_eq!(play.upgradable(kind), Vec::<usize>::new(), "the entry above is researched whole, or nothing");
    // With `FULL_RESEARCH_TREE` every part is offered.
    play.research.full = true;
    assert_eq!(play.upgradable(kind), stores, "both would be taken, in the level's order");
    assert_eq!(play.upgrade_target(kind), Some(stores[0]), "the row is offered on the first");
    // A builder of the player's beside the second.
    let builder = (0..play.units.len())
        .find(|&t| play.units[t].kind == KIND_UNIT && play.units[t].type_word == 0x0100_4000)
        .expect("a builder");
    play.units[builder].clan = Some(player);
    let near = play.battle.combat.targets[stores[1]].position + glam::Vec3::new(10.0, 0.0, 0.0);
    play.battle.combat.targets[builder].position = near;
    assert_eq!(play.upgrade_target_for(kind, builder), Some(stores[1]));
    let far = play.battle.combat.targets[stores[0]].position + glam::Vec3::new(10.0, 0.0, 0.0);
    play.battle.combat.targets[builder].position = far;
    assert_eq!(play.upgrade_target_for(kind, builder), Some(stores[0]));
}

#[test]
#[ignore = "needs the game install"]
fn mission_03s_builders_page_selects_the_builder_and_offers_build_mine_and_standby_stands_it_by() {
    use parkan_world::cockpit::commander::Panel;
    use parkan_world::play::Mode;

    let (mut play, m) = mission_03_play();
    let bunker = object_target(&play, &m, "sbunk01.dat");
    let builder = object_target(&play, &m, "tut3_b.dat");
    let transport = object_target(&play, &m, "tut3_t.dat");
    // As the bunker's capture leaves it.
    play.units[bunker].clan = Some(play.player_clan);
    play.enter_command(bunker);
    assert_eq!(play.mode(), Mode::Command(bunker));
    let mut panel = Panel::default();
    panel.update(&mut play, 0.0);
    // Builders and transports are enabled, battle units and the research centre not
    // (docs/41, "What enables a button").
    let enabled = |p: &Panel, page: u8| {
        parkan_world::cockpit::commander::COLUMN.iter().zip(p.enabled).any(|(item, on)| {
            on && matches!(item, parkan_world::cockpit::commander::Item::Button { control: parkan_world::cockpit::commander::Control::Page(n), .. } if *n == page)
        })
    };
    assert!(enabled(&panel, 3) && enabled(&panel, 2) && enabled(&panel, 5) && enabled(&panel, 7));
    assert!(!enabled(&panel, 1) && !enabled(&panel, 4) && !enabled(&panel, 6));
    panel.turn(&mut play, 3, 0.0);
    assert_eq!(play.selected_units(), vec![builder]);
    // Standby, Route, Search and capture, Seek and destroy, Guard, Refit, Build Mine.
    assert_eq!(panel.menu, vec![0, 1, 2, 3, 6, 7, 10]);
    panel.turn(&mut play, 2, 0.0);
    assert_eq!(play.selected_units(), vec![transport]);
    assert!(panel.menu.contains(&8) && !panel.menu.contains(&10), "{:?}", panel.menu);
    // A row with no pick gives its order at once.
    assert_eq!(
        play.hq_command(0),
        Some(parkan_sim::hq::Act::Order(parkan_sim::orders::Order {
            code: parkan_sim::orders::STAYGROUND,
            parameter: 0,
            target: parkan_sim::orders::Target::NotDefined,
        }))
    );
    let robot = &play.robots.iter().find(|(t, _)| *t == transport).unwrap().1;
    assert_eq!(robot.behaviour.task(), parkan_sim::behaviour::Task::StayGround);
    // Its box's lines, rated from its design.
    play.rate_units(&[builder]);
    let lines = play.unit_lines(builder).expect("the builder rates");
    assert_eq!(lines[4], "250 m", "{lines:?}");
}

/// The model under the cursor is each building without what of it is underground: nothing under
/// its ground plan's inner ring, which the ground comes up to once it stands, and all that is over
/// it (docs/32, "The model under the cursor"). Every one but the Outpost had some.
#[test]
#[ignore = "needs the game install"]
fn a_building_being_placed_shows_nothing_of_it_underground() {
    use parkan_formats::mission::KIND_BUILDING;

    let (mut play, _) = mission_03_play();
    let mut store = parkan_world::textures::TextureStore::open(&play.assembly.game).unwrap();
    // The rings' heights in the models' own frames, in the Build rows' order.
    let rings = [3.030, 0.0, 0.0, 0.0, -0.046, 2.726, -6.989];
    let mut buried = Vec::new();
    for (type_word, ring) in parkan_sim::hq::BUILD_TYPES.into_iter().zip(rings) {
        let path = play.placement_model(type_word).unwrap();
        let whole = parkan_world::models::build_model(&mut play.assembly, &mut store, KIND_BUILDING, &path);
        let whole = whole.unwrap().unwrap();
        let placed = play.placement_shape(&mut store, &path).unwrap().unwrap();
        assert!((placed.lowest() - ring).abs() < 0.015, "{path}: down to {}, not {ring}", placed.lowest());
        let top = |m: &parkan_world::models::Model| {
            m.vertices.iter().map(|v| v.position[2]).fold(f32::MIN, f32::max)
        };
        assert_eq!(top(&placed), top(&whole), "{path}");
        buried.push(whole.lowest() < ring - 1.0);
    }
    assert_eq!(buried, [true, true, true, false, true, true, true]);
}

#[test]
#[ignore = "needs the game install"]
fn in_command_mode_a_click_selects_the_builder_sends_it_and_build_mine_places_a_ghost_green_at_the_lode() {
    use parkan_world::pick::{Aim, PickMode, cursor_state};

    let (mut play, m) = mission_03_play();
    let bunker = object_target(&play, &m, "sbunk01.dat");
    let builder = object_target(&play, &m, "tut3_b.dat");
    play.units[bunker].clan = Some(play.player_clan);
    play.enter_command(bunker);
    play.command_frame(0.0, parkan_world::command::Edges::default());
    let eye = play.eye().position;
    let at = |p: glam::Vec3| Aim::Ray { eye, direction: (p - eye).normalize() };
    // Nothing selected: the builder is the player's own, kind 7, the PICK cursor.
    let centre = play.battle.combat.targets[builder].centre;
    let pick = play.pick(at(centre));
    assert_eq!((pick.kind, pick.object), (7, Some(builder)));
    assert_eq!(cursor_state(pick.kind), 2);
    assert_eq!(play.click_world(pick), Some((3, false)));
    assert_eq!(play.selected_units(), vec![builder]);
    // Ground ahead of it, with the builder selected: a Go, the PLACE cursor.
    let ground = play.battle.combat.targets[builder].position + glam::Vec3::new(30.0, 0.0, 0.0);
    let pick = play.pick(at(ground));
    assert_eq!(pick.kind, 1, "{pick:?}");
    assert_eq!(cursor_state(pick.kind), 3);
    play.click_world(pick);
    let robot = &play.robots.iter().find(|(t, _)| *t == builder).unwrap().1;
    assert_eq!(robot.order.map(|o| o.code), Some(parkan_sim::hq::GO));
    // Build Mine: pick mode 6, the ghost red away from the lode and green on it.
    assert!(!play.open_pick(parkan_sim::hq::Act::Build(0x8000_0004)));
    assert_eq!(play.commander.pick_mode, PickMode::PlaceFm);
    let lode = play.commander.lodes[0].position;
    let lode_ground = play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point;
    play.update_ghost(at(lode_ground + glam::Vec3::new(60.0, 0.0, 0.0)));
    assert!(!play.commander.ghost.as_ref().unwrap().valid, "no lode within 20");
    play.update_ghost(at(lode_ground));
    let ghost = play.commander.ghost.clone().unwrap();
    assert!(ghost.valid && ghost.path.to_ascii_lowercase().ends_with("smine01.dat"), "{ghost:?}");
    assert!(play.turn_ghost(true));
    assert!((play.commander.ghost.as_ref().unwrap().yaw - 0.05).abs() < 1e-6);
    // `.` held: the key-down and each repeat after it turn it again (docs/32, "Turning it").
    for _ in 0..4 {
        assert!(play.command_key(parkan_formats::controls::CMD_JAMES_BASE_ROTRIGHT, true));
    }
    assert!((play.commander.ghost.as_ref().unwrap().yaw + 0.15).abs() < 1e-6);
    assert!(play.commit_placement());
    assert_eq!(play.commander.pick_mode, PickMode::Free);
    let robot = &play.robots.iter().find(|(t, _)| *t == builder).unwrap().1;
    assert_eq!(robot.order.map(|o| (o.code, o.parameter as u32)), Some((parkan_sim::hq::BUILD, 0x8000_0004)));
    // A second placement put away with the right button says so.
    play.open_pick(parkan_sim::hq::Act::Build(0x8000_0004));
    play.says.clear();
    play.right_click(3, false);
    assert!(play.commander.ghost.is_none() && play.commander.pick_mode == PickMode::Free);
    assert!(play.says.iter().any(
        |s| matches!(s, parkan_world::progress::Say::Text(_, t) if t == "Building was cancelled by user")
    ));
    // A band over the map about the builder takes it again, alone of the clan's units there.
    play.clear_selection();
    let b = play.battle.combat.targets[builder].position;
    play.band_select(
        [[b.x - 10.0, b.y - 10.0], [b.x + 10.0, b.y + 10.0]],
        parkan_world::pick::BandSpace::Map,
    );
    assert_eq!(play.selected_units(), vec![builder]);
}

#[test]
#[ignore = "needs the game install"]
fn mission_03s_builder_puts_a_mine_on_the_lode_that_counts_at_once_and_runs_its_41_second_sphere() {
    use parkan_sim::behaviour::Task;
    use parkan_world::construction::BUILDING_MINE;
    use parkan_world::progress::Say;

    let (mut play, m) = mission_03_play();
    let builder = object_target(&play, &m, "tut3_b.dat");
    let plant = object_target(&play, &m, "lplant01.dat");
    // The lode (docs/32, "Mission 03's mine").
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    assert_eq!(play.placement_model(BUILDING_MINE).as_deref(), Some("UNITS\\BUILDS\\MINE\\smine01.dat"));
    assert!(play.placement_valid(Some(builder), BUILDING_MINE, at, 0.0), "on the lode");
    assert!(!play.placement_valid(Some(builder), BUILDING_MINE, at + glam::Vec3::X * 100.0, 0.0), "no lode");
    let factory = play.battle.combat.targets[plant].position;
    assert!(!play.placement_valid(Some(builder), 0x8000_0008, factory, 0.0), "over the Large Factory");
    assert!(play.placement_valid(Some(builder), 0x8000_0008, at, 0.0), "a storage needs no lode");
    // The mine costs 540 by `tut3_pl.trf`, and tut3_b holds 200.
    assert_eq!(play.building_ore(BUILDING_MINE), Some(540.0));
    assert_eq!(play.economy.held(builder), 200.0);
    assert!(play.order_build(builder, BUILDING_MINE, at, 0.3));

    let targets = play.battle.combat.targets.len();
    let mut made = None;
    let mut seconds = 0.0;
    let mut says = Vec::new();
    while made.is_none() && seconds < 60.0 {
        play_for(&mut play, 0.5, |_| {});
        seconds += 0.5;
        says.append(&mut play.says);
        if play.battle.combat.targets.len() > targets {
            made = Some(targets);
        }
    }
    let mine = made.expect("the builder puts the mine up within a minute");
    let near = play.robots.iter().find(|(t, _)| *t == builder).unwrap().1.walker.body.position;
    assert!(near.truncate().distance(at.truncate()) < 30.0, "the builder stands on the site: {near}");
    assert_eq!(play.units[mine].type_word, BUILDING_MINE);
    assert_eq!(play.units[mine].clan, Some(play.player_clan));
    assert_eq!(play.economy.held(builder), -340.0, "it goes into debt");
    // Function 34 counts it from the moment it exists (docs/34).
    let p = play.progression.as_ref().unwrap();
    assert_eq!(p.progress.count_type(play.player_clan, BUILDING_MINE), 1);
    assert!(play.building_itself(mine));
    // The sphere sends the builder out once its sign's 5 s are up.
    play_for(&mut play, 6.0, |_| {});
    let task = play.robots.iter().find(|(t, _)| *t == builder).unwrap().1.behaviour.task();
    assert!(matches!(task, Task::Leave { .. } | Task::Stop), "{task:?}");
    // Objective 3 completes on the Mission handler's next run, with its messages.
    play_for(&mut play, 3.0, |p| says.append(&mut p.says));
    let p = play.progression.as_ref().unwrap();
    assert_eq!(p.progress.objectives[2].state, 1, "Prospect for mineral deposits and build a Mine");
    assert!(says.iter().any(|s| matches!(s, Say::Text(_, t) if t.contains("Excellent"))), "{says:?}");
    // 41 s in all.
    play_for(&mut play, 30.0, |_| {});
    assert!(play.building_itself(mine), "still building itself at 39 s");
    play_for(&mut play, 3.0, |_| {});
    assert!(!play.building_itself(mine), "done by 42 s");
    assert!(play.battle.combat.targets[mine].alive);
}

#[test]
#[ignore = "needs the game install"]
fn mission_03s_site_test_asks_for_the_builders_way_there_and_walkable_ground_under_every_exit() {
    use parkan_world::construction::BUILDING_MINE;
    const STORAGE: u32 = 0x8000_0008;

    let (mut play, m) = mission_03_play();
    let builder = object_target(&play, &m, "tut3_b.dat");
    // Every first building a builder puts up has a hall way with an exit (docs/32, "The test").
    for (t, exits) in [
        (0x8000_0002, 11),
        (BUILDING_MINE, 3),
        (STORAGE, 4),
        (0x8000_0010, 20),
        (0x8000_0040, 2),
        (0x8000_0200, 3),
        (0x8000_0400, 3),
        (0x8001_0000, 1),
        (0x8002_0000, 3),
        (0x8004_0000, 3),
        (0x8010_0000, 1),
        (0x8020_0000, 1),
    ] {
        let path = play.placement_model(t).unwrap();
        assert_eq!(play.hall_exits(&path).map(|e| e.len()), Some(exits), "{path}");
    }
    // The lode: the builder's way there is found and the mine's three exits stand on walkable
    // areals at every turn, so the site the recording's mine went up on stays green.
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let from = play.battle.combat.targets[builder].position;
    assert!(matches!(play.walker_search(builder, from, at), Some(Ok(_))));
    for k in 0..16 {
        let yaw = k as f32 * std::f32::consts::TAU / 16.0;
        assert!(play.placement_valid(Some(builder), BUILDING_MINE, at, yaw), "turned {yaw}");
    }
    // West of the base a storage's basement is level, its way there is found, and an exit falls
    // on an areal whose word is 0: "HallVertex … is in Non-Reachable Areal".
    let west = glam::Vec3::new(410.0, 730.0, play.ground.below(410.0, 730.0, 1.0e5).unwrap().point.z);
    assert!(matches!(play.walker_search(builder, from, west), Some(Ok(_))));
    let storage = play.placement_model(STORAGE).unwrap();
    let exits = play.hall_exits(&storage).unwrap();
    let graph = play.graph.as_ref().unwrap();
    assert!(!exits.iter().all(|e| graph.usable(west.x + e.x, west.y + e.y)));
    assert!(!play.placement_valid(Some(builder), STORAGE, west, 0.0), "an exit off the walkable ground");
    let graph = play.graph.take();
    assert!(play.placement_valid(Some(builder), STORAGE, west, 0.0), "the rest of the test passes it");
    play.graph = graph;
    // A builder standing on an areal no link leaves finds no way anywhere: "BAD PATH".
    let stranded = glam::Vec3::new(300.0, 700.0, from.z);
    assert!(!play.graph.as_ref().unwrap().usable(stranded.x, stranded.y));
    play.battle.combat.targets[builder].position = stranded;
    assert!(matches!(play.walker_search(builder, stranded, at), Some(Err(_))));
    assert!(!play.placement_valid(Some(builder), BUILDING_MINE, at, 0.0), "no way from the builder");
    assert!(play.placement_valid(None, BUILDING_MINE, at, 0.0), "with no builder named, no search");
}

#[test]
#[ignore = "needs the game install"]
fn mission_03s_mine_plays_its_sphere_as_the_controllers_codes_start_and_stop_its_three_effects() {
    use parkan_world::construction::{BUILDING_MINE, DOME, RAY, SIGN};
    use parkan_world::fx::Owner;

    let (mut play, _) = mission_03_play();
    let player = play.player_clan;
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    let state = |play: &mut parkan_world::play::Play, id: i32| {
        let i = play.fx.owned(Owner::Building(mine, id)).next().expect("made at load");
        (i.mode, i.on, i.frame)
    };
    // Action 5 made all three, idle in their header's mode 0; code 1 started the sign looping.
    play_for(&mut play, 1.0, |_| {});
    assert_eq!(state(&mut play, SIGN).0, 2);
    assert_eq!(state(&mut play, DOME).0, 0);
    assert_eq!(state(&mut play, RAY).0, 0);
    // The sign loops through the 30 s the task sends no code.
    play_for(&mut play, 33.0, |_| {});
    assert_eq!((state(&mut play, SIGN).0, state(&mut play, SIGN).1), (2, true));
    // Code 2 at 35 s: the dome and the ray once through, the sign off.
    play_for(&mut play, 1.5, |_| {});
    assert_eq!(state(&mut play, DOME).0, 1);
    assert_eq!(state(&mut play, RAY).0, 1);
    assert!(!state(&mut play, SIGN).1, "the sign is off");
    // The frame stands up: its first axis, the ray's travel and the dome's pole, is z, the
    // sphere's radius long.
    let (_, _, frame) = state(&mut play, DOME);
    let sphere = play.construction.spheres.iter().find(|s| s.target == mine).unwrap().clone();
    assert!((frame.axes[0] - glam::Vec3::Z * sphere.radius).length() < 1e-3, "{frame:?}");
    assert_eq!(frame.origin, sphere.centre);
    // Code 0 at 40 s: the ray off, the dome played back out; it outlives the task's end.
    play_for(&mut play, 5.0, |_| {});
    assert!(!state(&mut play, RAY).1, "the ray is off");
    assert_eq!(state(&mut play, DOME).0, 3);
    play_for(&mut play, 2.0, |_| {});
    assert!(!play.building_itself(mine));
    assert_eq!(state(&mut play, DOME).0, 3, "the controller stays on its code-0 state");
}

#[test]
#[ignore = "needs the game install"]
fn mission_03s_mine_stands_only_once_its_controller_places_it_as_the_dome_turns_back_at_40_seconds() {
    use parkan_world::construction::{BUILDING_MINE, SIGN};
    use parkan_world::fx::Owner;

    let (mut play, _) = mission_03_play();
    let player = play.player_clan;
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let cuts = play.ground.cuts().len();
    let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    let present = |play: &parkan_world::play::Play| play.ground.solids[mine].present;
    // Seen in The Field Base: the site shows the sign, then the ray and the dome, and no mine.
    // Nothing of it is ground from the moment it is made.
    assert!(!present(&play));
    play_for(&mut play, 1.0, |_| {});
    assert!(!play.placed(mine) && !present(&play) && play.ground.cuts().len() == cuts);
    // Nor is it in the way: the sign draws nothing while its tested point is hidden, and seen
    // from any side its point is clear.
    let sign = play.fx.owned(Owner::Building(mine, SIGN)).next().unwrap().test_point().unwrap();
    for (x, y) in [(900.0f32, 943.0f32), (1100.0, 1000.0), (1026.0, 800.0), (960.0, 1050.0)] {
        let eye = glam::Vec3::new(x, y, play.ground.below(x, y, 1.0e5).unwrap().point.z + 3.0);
        assert!(play.battle.combat.clear_line(&play.ground, eye, sign), "from {eye:?}");
    }
    play_for(&mut play, 38.5, |_| {});
    assert!(!play.placed(mine) && !present(&play), "not through code 2");
    // Code 0 at 40 s: action 20 places it, cutting the landscape under it.
    play_for(&mut play, 1.0, |_| {});
    assert!(play.placed(mine) && present(&play));
    assert_eq!(play.ground.cuts().len(), cuts + 1);
}

/// A building going up is hidden (node flag 1) and the segment queries' node visitor passes a
/// flagged node over (`AniMesh.dll:0x10010dc0`), so a round's segment and the cursor's ray
/// go through it to the ground. The object pick asks only for its sphere
/// (`iron3d.dll:0x10036264`), which no node flag changes (`AniMesh.dll:0x10014580`), so it
/// still takes the building, and its running sphere answers kind 2, `WRONG_PLACE`
/// (docs/42, "What a hidden building is left out of"). Shown at 40 s, both stop on it.
#[test]
#[ignore = "needs the game install"]
fn mission_03s_mine_going_up_lets_a_round_and_the_cursors_ray_through_and_the_pick_takes_it_as_wrong_place() {
    use parkan_world::construction::BUILDING_MINE;
    use parkan_world::pick::{Aim, cursor_state};

    let (mut play, _) = mission_03_play();
    let player = play.player_clan;
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    play_for(&mut play, 1.0, |_| {});
    assert!(!play.shown(mine));
    let (centre, radius) = play.battle.combat.targets[mine].agent_sphere;
    let eye = centre + glam::Vec3::new(0.0, -2.0 * radius, radius);
    let down = (centre - eye).normalize();
    let far = eye + down * 4.0 * radius;
    let ground_under = |p: glam::Vec3, play: &parkan_world::play::Play| {
        (play.ground.below(p.x, p.y, p.z + 1.0).unwrap().point.z - p.z).abs() < 0.5
    };
    // Hidden: a round's segment meets the ground beyond it, and the cursor's ray the same.
    let hit = play.battle.combat.first_hit(&play.ground, None, eye, far, 0.0);
    assert!(hit.is_none_or(|(_, struck, _)| struck != Some(mine)), "the round passes through");
    let ground = play.cursor_point(eye, down).expect("the ground");
    assert!(ground_under(ground, &play), "the cursor's ray reaches the ground: {ground}");
    // The pick takes it by its sphere, and a building building itself is kind 2.
    let pick = play.pick(Aim::Ray { eye, direction: down });
    assert_eq!((pick.kind, pick.object), (2, None), "{pick:?}");
    assert_eq!(cursor_state(pick.kind), 9, "WRONG_PLACE");

    // Code 0 at 40 s shows it: both stop on it.
    play_for(&mut play, 39.2, |_| {});
    assert!(play.shown(mine));
    let hit = play.battle.combat.first_hit(&play.ground, None, eye, far, 0.0);
    assert_eq!(hit.map(|(_, struck, _)| struck), Some(Some(mine)), "the round strikes it");
    let point = play.cursor_point(eye, down).expect("the mine");
    assert!(point.distance(eye) + 1.0 < ground.distance(eye), "on the mine, short of the ground: {point}");
}

#[test]
#[ignore = "needs the game install"]
fn mission_03s_mine_hides_itself_with_its_sign_and_turns_its_dome_back_a_step_after_code_0() {
    use parkan_world::construction::{BUILDING_MINE, DOME, TIME_ONCE, TIME_REVERSE};
    use parkan_world::fx::Owner;

    let (mut play, _) = mission_03_play();
    let player = play.player_clan;
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    let dome =
        |play: &mut parkan_world::play::Play| play.fx.owned(Owner::Building(mine, DOME)).next().unwrap().mode;
    // Its controller takes code 1 before it first plans, and the first state on the way hides
    // it (action 1, `IAnimation` slot 8 with flag 1 through its node tree) as the sign starts.
    assert!(!play.shown(mine), "hidden from the moment it is made");
    play_for(&mut play, 39.9, |_| {});
    assert!(!play.shown(mine) && !play.placed(mine), "through code 2");
    assert_eq!(dome(&mut play), TIME_ONCE);
    // Code 0 at 40 s, on the kill anchor's step: the ray off, the building placed (action 20)
    // and shown (action 2) in one state; the dome turns back in the next, 250 ms on.
    play_for(&mut play, 0.2, |_| {});
    assert!(play.shown(mine) && play.placed(mine));
    assert_eq!(dome(&mut play), TIME_ONCE, "not as the code arrives");
    play_for(&mut play, 0.3, |_| {});
    assert_eq!(dome(&mut play), TIME_REVERSE);
}

#[test]
#[ignore = "needs the game install"]
fn a_new_buildings_sphere_kills_the_scenery_whose_own_sphere_meets_it_from_35_seconds() {
    use parkan_formats::mission::{KIND_ROCK, KIND_VEGETATION};
    const STORAGE: u32 = 0x8000_0008;

    // Mission 01 has 22 trees and stones (Mission 03 none).
    let mut play = campaign_play(gamedir::MISSION_01);
    let player = play.player_clan;
    let ground = |play: &parkan_world::play::Play, x: f32, y: f32| {
        glam::Vec3::new(x, y, play.ground.below(x, y, 1.0e5).unwrap().point.z)
    };
    let scenery: Vec<usize> = (0..play.units.len())
        .filter(|&t| matches!(play.units[t].kind, KIND_VEGETATION | KIND_ROCK))
        .filter(|&t| play.battle.combat.targets[t].alive)
        .collect();
    // A storage in a far corner gives the sphere's radius and where its centre sits from the
    // placement.
    let now = play.hero.time_ms;
    let probe_at = ground(&play, 60.0, 60.0);
    let probe = play.create_building(player, STORAGE, probe_at, 0.0, now).expect("a storage in the corner");
    let probe = play.construction.spheres.iter().find(|s| s.target == probe).unwrap().clone();
    let (offset, radius) = (probe.centre - probe_at, probe.radius);
    let meets = |play: &parkan_world::play::Play, centre: glam::Vec3, t: usize| {
        let x = &play.battle.combat.targets[t];
        x.centre.distance(centre) <= x.radius + radius
    };
    // A site on a tree or stone with one whose own sphere reaches in from outside.
    let (at, met, rim) = scenery
        .iter()
        .find_map(|&s| {
            let p = play.battle.combat.targets[s].position;
            let at = ground(&play, p.x + 1.0, p.y + 1.0);
            let centre = at + offset;
            let met: Vec<usize> = scenery.iter().copied().filter(|&t| meets(&play, centre, t)).collect();
            let rim: Vec<usize> = met
                .iter()
                .copied()
                .filter(|&t| play.battle.combat.targets[t].position.distance(centre) > radius)
                .collect();
            (!rim.is_empty()).then_some((at, met, rim))
        })
        .expect("a site with scenery on its sphere's rim");
    let site = play.create_building(player, STORAGE, at, 0.0, now).expect("the storage stands");
    eprintln!("storage {site} at {at}: r {radius}; met {met:?}, from outside {rim:?}");
    play_for(&mut play, 34.9, |_| {});
    assert!(met.iter().all(|&t| play.battle.combat.targets[t].alive), "no kill before code 2");
    play_for(&mut play, 0.2, |_| {});
    // Code 2's first state kills: every one whose own sphere meets the construction sphere,
    // those whose origin stands outside it too (`Terrain.dll:0x10025d10`), and no other.
    assert!(met.iter().all(|&t| !play.battle.combat.targets[t].alive), "{met:?}");
    assert!(scenery.iter().filter(|t| !met.contains(t)).all(|&t| play.battle.combat.targets[t].alive));
}

#[test]
#[ignore = "needs the game install"]
fn mission_03s_large_factory_waits_on_ore_and_builds_an_ssw_x_in_25_seconds_once_the_mine_digs() {
    use parkan_world::construction::BUILDING_MINE;

    let (mut play, m) = mission_03_play();
    let player = play.player_clan;
    // The generator and the bunker taken, as the hero takes them: 10.07 power a second.
    for name in ["gener01.dat", "sbunk01.dat"] {
        let t = object_target(&play, &m, name);
        play.units[t].clan = Some(player);
    }
    let plant = object_target(&play, &m, "lplant01.dat");
    let f = play.factories.iter().position(|f| f.target == plant).unwrap();
    assert_eq!((play.factories[f].efficiency, play.factories[f].use_power), (5.0, 4.0));
    let ssw = play.factories[f].projects.iter().position(|p| p.name.starts_with("SSW-X")).unwrap();
    play.factories[f].selected = Some(ssw);
    assert!(play.start_factory(f, false));
    let cost = play.factories[f].build.as_ref().unwrap().construct.ore_cost;
    assert!((cost - 125.6 / 5.0).abs() < 0.1, "the price over the factory's efficiency: {cost}");

    // With no ore anywhere it collects its power in 3.6 s and its time, and waits.
    play_for(&mut play, 12.0, |_| {});
    let c = play.factories[f].build.as_ref().expect("still building").construct;
    assert!(c.power >= c.power_cost && c.time >= c.seconds && c.ore == 0.0, "{c:?}");
    assert_eq!(play.resource_rows(player)[0], 0);

    // A mine on the lode: its 41 s sphere, then it digs at 50 a second to 500, 11%.
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    play_for(&mut play, 41.5, |_| {});
    assert!(!play.building_itself(mine));
    let mut seconds: f32 = 0.0;
    let mut energies = Vec::new();
    while play.factories[f].build.is_some() && seconds < 60.0 {
        play_for(&mut play, 0.25, |_| {});
        seconds += 0.25;
        if (10.0..15.0).contains(&seconds) {
            energies.push(play.resource_rows(player)[1]);
            let ore = play.resource_rows(player)[0];
            assert!((10..=12).contains(&ore), "a mine of 500 reads 11%: {ore}");
        }
    }
    // (10.07 − 1.03) ÷ 10.07 with the mine at work, the target sampled across its steps.
    let energy = energies.iter().sum::<i32>() as f32 / energies.len() as f32;
    assert!((85.0..=95.0).contains(&energy), "the mine at work draws 1: {energy} of {energies:?}");
    // 25.1 s with the mine alone (docs/23, "A warbot from the Large Factory").
    assert!((seconds - 25.1).abs() < 2.0, "the bot is done {seconds} s after the mine digs");
}

/// A built mine's order 10 starts as it is made and waits under its sphere (docs/23, "Which
/// order runs first on a built mine"): `AddObjectToGame`'s game message 1 gives it the order
/// before `CreateObjectFromScheme` puts order 18 at the head of its list, so its start's
/// `SetPowerUsage` draws from the making, and the task under the sphere's is not run until the
/// sphere's ends and the stack starts it again: Energy at 89% from 194 s, digging from 235 s.
#[test]
#[ignore = "needs the game install"]
fn mission_03s_built_mine_draws_its_power_from_its_making_and_digs_only_once_its_sphere_ends() {
    use parkan_world::construction::BUILDING_MINE;

    let (mut play, m) = mission_03_play();
    let player = play.player_clan;
    for name in ["gener01.dat", "sbunk01.dat"] {
        let t = object_target(&play, &m, name);
        play.units[t].clan = Some(player);
    }
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    play_for(&mut play, 0.1, |_| {});
    let site = play.economy.site(mine).expect("the mine joins as it is made").clone();
    assert!(site.mine.is_some(), "its order 10 is running");
    assert_eq!(site.usage, 1.0, "its start's SetPowerUsage(Use_Power), under the sphere");
    // Through the sphere it draws and digs nothing: Energy at (10.07 - 1.03) / 10.07.
    let mut energies = Vec::new();
    for _ in 0..36 {
        play_for(&mut play, 1.0, |_| {});
        assert!(play.building_itself(mine));
        assert_eq!(play.economy.held(mine), 0.0, "no dig while the sphere's task heads the stack");
        energies.push(play.resource_rows(player)[1]);
    }
    // The row's target sampled across the distribution's steps, as the factory's test reads it.
    let energy = energies.iter().sum::<i32>() as f32 / energies.len() as f32;
    assert!((85.0..=95.0).contains(&energy), "the mine draws 1 while it goes up: {energy} of {energies:?}");
    play_for(&mut play, 5.5, |_| {});
    assert!(!play.building_itself(mine), "the sphere's 41 s are over");
    // Restarted, it digs at 50 a second from a fresh clock, not the 41 s at once.
    play_for(&mut play, 2.0, |_| {});
    let held = play.economy.held(mine);
    assert!(held > 0.0 && held < 200.0, "digging at 50 a second: {held}");
    play_for(&mut play, 10.0, |_| {});
    assert_eq!(play.economy.held(mine), 500.0);
}

/// Mission 03's "Available CPUs" as the recording reads it (docs/23, "The bot limit is the
/// clan's mind count"): 4 before a build, 3 once it starts, 4 again after the clan's next takt
/// sweeps the reservation, 5 once the builder is gone, and the finished bot takes one.
#[test]
#[ignore = "needs the game install"]
fn mission_03s_free_minds_come_back_at_the_clans_takt_and_the_finished_bot_takes_one() {
    let (mut play, m) = mission_03_play();
    let player = play.player_clan;
    // The generator and the bunker taken, so the factory has its power.
    for name in ["gener01.dat", "sbunk01.dat"] {
        let t = object_target(&play, &m, name);
        play.units[t].clan = Some(player);
    }
    let plant = object_target(&play, &m, "lplant01.dat");
    let builder = object_target(&play, &m, "tut3_b.dat");
    let f = play.factories.iter().position(|f| f.target == plant).unwrap();
    let ssw = play.factories[f].projects.iter().position(|p| p.name.starts_with("SSW-X")).unwrap();
    play.factories[f].selected = Some(ssw);
    // Let the takt that runs at the start pass, so the next is 7 to 8 s off.
    play_for(&mut play, 0.1, |_| {});
    assert_eq!(play.free_minds(player), 4, "7 minds; the hero, the builder and the transport");
    assert!(play.start_factory(f, false));
    assert_eq!(play.free_minds(player), 3, "the build reserves one");
    let mut back = None;
    for tick in 0..(8.1 * 60.0) as usize {
        play_for(&mut play, 1.0 / 60.0, |_| {});
        if play.free_minds(player) == 4 {
            back = Some(tick as f32 / 60.0);
            break;
        }
    }
    let back = back.expect("the clan's takt frees the reservation within 8 s");
    assert!(play.factories[f].build.is_some(), "while the build still runs, {back} s in");
    // The builder gone, as it goes at 237 s in the recording: 5, as at 260 s.
    play.battle.combat.targets[builder].alive = false;
    assert_eq!(play.free_minds(player), 5);
    // Ore in the factory's hands: the build completes and the bot claims a mind.
    let robots = play.robots.len();
    for _ in 0..60 * 60 {
        if play.factories[f].build.is_none() {
            break;
        }
        let most = play.economy.most(plant);
        play.economy.ore.insert(plant, (1000.0, most));
        play_for(&mut play, 1.0 / 60.0, |_| {});
    }
    assert!(play.factories[f].build.is_none(), "the build completed");
    assert_eq!(play.robots.len(), robots + 1, "the bot is made");
    assert_eq!(play.free_minds(player), 4, "and holds a mind, as at 261.5 s with no build");

    // With no mind free at completion the bot is not made, and the build is over all the
    // same ("No free Mind... CreateObjectFromScheme failed").
    assert!(play.start_factory(f, false));
    let c = usize::try_from(player).unwrap();
    play.clans[c].minds = 3;
    assert_eq!(play.free_minds(player), 0);
    let robots = play.robots.len();
    for _ in 0..60 * 60 {
        if play.factories[f].build.is_none() {
            break;
        }
        let most = play.economy.most(plant);
        play.economy.ore.insert(plant, (1000.0, most));
        play_for(&mut play, 1.0 / 60.0, |_| {});
    }
    assert!(play.factories[f].build.is_none(), "the build completed");
    assert_eq!(play.robots.len(), robots, "no bot without a free mind");
}

#[test]
#[ignore = "needs the game install"]
fn mission_03s_transport_carries_2000_ore_from_the_mine_to_the_small_warehouse() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::orders::{Order, TRANSPORT, Target};
    use parkan_world::construction::BUILDING_MINE;

    let (mut play, m) = mission_03_play();
    let player = play.player_clan;
    let transport = object_target(&play, &m, "tut3_t.dat");
    let storage = object_target(&play, &m, "sstore01.dat");
    assert_eq!((play.economy.held(transport), play.economy.most(transport)), (0.0, 2000.0));
    // With no mine it stands with its order, and asks for one at every takt (docs/32,
    // "Transporting ore").
    let order = Order { code: TRANSPORT, parameter: -1, target: Target::NotDefined };
    let give = |play: &mut parkan_world::play::Play| {
        let robot = &mut play.robots.iter_mut().find(|(t, _)| *t == transport).unwrap().1;
        robot.order = Some(order);
        robot.behaviour.order(&order);
    };
    give(&mut play);
    play_for(&mut play, 1.0, |_| {});
    let task = play.robots.iter().find(|(t, _)| *t == transport).unwrap().1.behaviour.task();
    assert!(matches!(task, Task::Transport { goal: None, .. }), "no mine: {task:?}");

    // A mine on the lode, built and full; it digs on the generator's power.
    let generator = object_target(&play, &m, "gener01.dat");
    play.units[generator].clan = Some(player);
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    // It sets off by itself once the mine shows.
    play_for(&mut play, 45.0, |_| {});
    let task = play.robots.iter().find(|(t, _)| *t == transport).unwrap().1.behaviour.task();
    assert!(matches!(task, Task::Transport { goal: Some(_), .. }), "a mine to be had: {task:?}");
    // Held back until the mine is full, and given its order again.
    play.robots.iter_mut().find(|(t, _)| *t == transport).unwrap().1.behaviour.tasks = vec![Task::Stop];
    play_for(&mut play, 7.0, |_| {});
    assert_eq!(play.resource_rows(player)[0], 11, "a full mine, 500 of 4,500");

    give(&mut play);
    // Each ore place's word as it is worked: once on and once off a visit, 20 s and more apart.
    // The round never turns it off and on again inside the 3 s a start lasts, so action 11's
    // request never stands through the next start (docs/13, "A building's load group").
    let mut words: Vec<(usize, bool, f64)> = Vec::new();
    let watch = |play: &mut parkan_world::play::Play, words: &mut Vec<(usize, bool, f64)>| {
        for set in &play.places {
            let Some(part) = set.parts.first() else { continue };
            let last = words.iter().rev().find(|w| w.0 == set.target).is_some_and(|w| w.1);
            if part.on != last {
                words.push((set.target, part.on, play.hero.time_ms));
            }
        }
    };
    let mut loaded_at = None;
    let mut seconds: f32 = 0.0;
    // Its shares of 100 a second sum to the 2,000 to within a float's rounding.
    while play.economy.held(storage) < 1999.9 && seconds < 180.0 {
        play_for(&mut play, 0.5, |p| watch(p, &mut words));
        seconds += 0.5;
        if loaded_at.is_none() && play.economy.held(transport) >= 2000.0 {
            loaded_at = Some(seconds);
        }
    }
    let loaded_at = loaded_at.expect("it fills its 2,000 at the mine, which never runs dry");
    assert!(
        play.economy.held(storage) >= 1999.9,
        "{} in the warehouse after {seconds} s",
        play.economy.held(storage)
    );
    play_for(&mut play, 10.0, |p| watch(p, &mut words));
    // Turning away from its place the transport may take a step at under the place's bound of
    // 2 m/s while it is still in it, which lights the place again for a period (docs/13): a word
    // gone off and on again inside a second is one visit's.
    for i in (0..words.len().saturating_sub(1)).rev() {
        let (off, on) = (words[i], words[i + 1]);
        if off.0 == on.0 && !off.1 && on.1 && on.2 - off.2 < 1000.0 {
            words.drain(i..i + 2);
        }
    }
    for w in words.windows(2).filter(|w| w[0].0 == w[1].0 && w[0].1) {
        assert!(w[1].2 - w[0].2 > 19_000.0, "a visit lasts its load: {words:?}");
    }
    let worked: Vec<(usize, bool)> = words.iter().map(|w| (w.0, w.1)).collect();
    let at_storage: Vec<bool> = worked.iter().filter(|w| w.0 == storage).map(|w| w.1).collect();
    assert_eq!(at_storage, [true, false], "{words:?}");
    assert_eq!(worked.first().map(|w| w.1), Some(true), "{words:?}");
    // The unloading's 20 s at 100 a second after the walk from the mine (docs/23).
    assert!(seconds - loaded_at >= 20.0 + 8.0, "unloaded {} s after loading", seconds - loaded_at);
    let rows = play.resource_rows(player);
    assert!((55..=57).contains(&rows[0]), "2,500 of 4,500: {rows:?}");
    // It goes back for more.
    play_for(&mut play, 3.0, |_| {});
    let task = play.robots.iter().find(|(t, _)| *t == transport).unwrap().1.behaviour.task();
    assert!(matches!(task, Task::Transport { goal: Some(_), .. }), "{task:?}");
}

/// A transport works with its turret (docs/32, "Transporting ore"): each takt of its round asks
/// first whether it has one with a fifth of its life (`Behavior.dll:0x1003204f`), and with none
/// it stands where its walk leaves it, its order kept and nothing loaded, until it has again.
#[test]
#[ignore = "needs the game install"]
fn mission_03s_transport_with_its_turret_shot_off_loads_nothing_until_it_has_it_again() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::orders::{Order, TRANSPORT, Target};
    use parkan_world::construction::BUILDING_MINE;

    let (mut play, m) = mission_03_play();
    let player = play.player_clan;
    let transport = object_target(&play, &m, "tut3_t.dat");
    let generator = object_target(&play, &m, "gener01.dat");
    play.units[generator].clan = Some(player);
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    play_for(&mut play, 52.0, |_| {});
    let order = Order { code: TRANSPORT, parameter: -1, target: Target::NotDefined };
    let robot = &mut play.robots.iter_mut().find(|(t, _)| *t == transport).unwrap().1;
    robot.order = Some(order);
    robot.behaviour.order(&order);
    let mut seconds = 0.0;
    while play.economy.held(transport) < 200.0 && seconds < 120.0 {
        play_for(&mut play, 0.5, |_| {});
        seconds += 0.5;
    }
    assert!((200.0..1000.0).contains(&play.economy.held(transport)), "it is loading");

    let turret = |play: &parkan_world::play::Play| {
        let devices = &play.battle.combat.targets[transport].devices;
        devices.iter().find(|d| d.class == 1).expect("a turret").node
    };
    let (part, node) = turret(&play);
    // Its own repair and its trip to the generator's dock, which a worn turret sends it on
    // (docs/27, "What sends a bot to a dock"), are both held off here.
    let hold = |play: &mut parkan_world::play::Play| {
        let robot = &mut play.robots.iter_mut().find(|(t, _)| *t == transport).unwrap().1;
        robot.behaviour.interrupt_ms = f64::MAX;
    };
    hold(&mut play);
    let life = play.battle.combat.targets[transport].parts[part].life.as_mut().unwrap();
    let full = life.nodes[node].max;
    life.lose(node, full * 0.85);
    // The takt after the shot sees it, 0.9 s on at most.
    play_for(&mut play, 1.0, |_| {});
    let held = play.economy.held(transport);
    for _ in 0..20 {
        let life = play.battle.combat.targets[transport].parts[part].life.as_mut().unwrap();
        life.nodes[node].life = full * 0.15;
        play_for(&mut play, 0.25, |_| {});
    }
    // The mine's place gives 1 a second by itself, where the transport's own work is 100.
    let gained = play.economy.held(transport) - held;
    assert!((0.0..=6.0).contains(&gained), "with its turret under a fifth it loads nothing: {gained}");
    let task = play.robots.iter().find(|(t, _)| *t == transport).unwrap().1.behaviour.task();
    assert!(matches!(task, Task::Transport { .. }), "and keeps its order: {task:?}");

    play.battle.combat.targets[transport].parts[part].life.as_mut().unwrap().nodes[node].life = full;
    play_for(&mut play, 2.0, |_| {});
    // Its route is run afresh, and with ore aboard that is to the storage (`0x100328de`).
    let storage = play.units[object_target(&play, &m, "sstore01.dat")].logical_id;
    let task = play.robots.iter().find(|(t, _)| *t == transport).unwrap().1.behaviour.task();
    assert!(
        matches!(task, Task::Transport { goal: Some(_), place: Some(at), .. } if at == storage),
        "whole again it goes on: {task:?}"
    );
}

/// A transport that finds the storage full steps aside -- not by the storage but by its mine,
/// to a point within 30 either way of the mine's first exit, at a quarter of its speed -- and
/// sets off for the mine once the storage has room (`Behavior.dll:0x1003230e`, docs/32,
/// "Transporting ore"). Mission 03's AI-driven transport, given the order as the menu gives it.
#[test]
#[ignore = "needs the game install"]
fn mission_03s_transport_turned_away_by_a_full_storage_waits_by_its_mines_first_exit() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::orders::{Order, TRANSPORT, Target};
    use parkan_world::capture::PLACE_EXIT;
    use parkan_world::construction::BUILDING_MINE;
    use parkan_world::places::PLACE_LOADING;

    let (mut play, m) = mission_03_play();
    let player = play.player_clan;
    let transport = object_target(&play, &m, "tut3_t.dat");
    let storage = object_target(&play, &m, "sstore01.dat");
    let generator = object_target(&play, &m, "gener01.dat");
    play.units[generator].clan = Some(player);
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    play_for(&mut play, 45.0, |_| {});
    // The small mine's first exit is the one nearest its loading place, 45.6 m from it
    // (measured over `fr_l_mine`'s hall way, each vertex through its node's rest pose).
    let exit = play.place_of(mine, PLACE_EXIT).expect("the mine's first exit");
    let loading = play.place_of(mine, PLACE_LOADING).expect("its loading place");
    let apart = exit.truncate().distance(loading.truncate());
    assert!((apart - 45.6).abs() < 0.5, "{apart}");

    // A full storage, kept full, and 2,000 aboard: the transport heads for the storage.
    let most = play.economy.most(storage);
    let fill = |play: &mut parkan_world::play::Play| {
        play.economy.ore.insert(storage, (most, most));
    };
    fill(&mut play);
    play.economy.ore.insert(transport, (2000.0, 2000.0));
    let order = Order { code: TRANSPORT, parameter: -1, target: Target::NotDefined };
    let r = play.robots.iter().position(|(t, _)| *t == transport).unwrap();
    play.robots[r].1.order = Some(order);
    play.robots[r].1.behaviour.order(&order);
    let task = |play: &parkan_world::play::Play| play.robots[r].1.behaviour.task();
    let mut aside = None;
    for _ in 0..240 {
        fill(&mut play);
        play_for(&mut play, 0.5, |_| {});
        if let Task::Transport { goal: Some(p), place: None, .. } = task(&play) {
            aside = Some(p);
            break;
        }
    }
    let p = aside.unwrap_or_else(|| panic!("it never stepped aside: {:?}", task(&play)));
    assert!((p.x - exit.x).abs() <= 30.0 && (p.y - exit.y).abs() <= 30.0, "{p} about {exit}");
    assert_eq!(play.economy.held(transport), 2000.0, "it still carries its load");
    // It walks there at a quarter of its top speed, and waits.
    let off = |play: &parkan_world::play::Play| {
        play.battle.combat.targets[transport].position.truncate().distance(p.truncate())
    };
    play_for(&mut play, 2.0, |_| {});
    let (from, top) = (off(&play), play.robots[r].1.walker.limits.top_speed[1].abs());
    for _ in 0..40 {
        fill(&mut play);
        play_for(&mut play, 0.5, |_| {});
    }
    assert!(matches!(task(&play), Task::Transport { goal: Some(_), place: None, .. }), "{:?}", task(&play));
    let pace = (from - off(&play)) / 20.0;
    eprintln!("{from} m off, {pace} m/s of {top}");
    assert!((0.15 * top..0.3 * top).contains(&pace), "{pace} m/s of a top speed of {top}");

    // Room for more than 0.5: it sets off for the mine's loading place.
    play.economy.ore.insert(storage, (most - 100.0, most));
    play_for(&mut play, 0.5, |_| {});
    let Task::Transport { goal: Some(goal), place: Some(_), .. } = task(&play) else {
        panic!("{:?}", task(&play))
    };
    assert!(goal.truncate().distance(loading.truncate()) < 1.0, "{goal} for {loading}");
}

/// A building's batteries are its root controller's slots with its `i_pws_f_*` parts fitted
/// into them, 8 held and 500 a second each (docs/23, "A power shortage lowers efficiency"):
/// Mission 03's Large Factory holds 32, not its root's 20, and its Small Storage 16; the
/// generator still reads full, and efficiency is the root's class-26 value. Both ways a
/// building is made attach its parts as a robot's are (docs/23, "A building's batteries are
/// the parts fitted into its slots"): the mission's through `ArealMap.dll`'s part loop, and a
/// builder's through `Behavior.dll`'s, so the Small Mine the player builds holds 16 too.
#[test]
#[ignore = "needs the game install"]
fn mission_03s_buildings_run_on_the_batteries_fitted_into_their_slots() {
    use parkan_world::construction::BUILDING_MINE;

    let (mut play, m) = mission_03_play();
    play_for(&mut play, 0.1, |_| {});
    let site = |play: &parkan_world::play::Play, name: &str| {
        let t = object_target(play, &m, name);
        play.economy.site(t).cloned().unwrap_or_else(|| panic!("{name} joined"))
    };
    let plant = site(&play, "lplant01.dat");
    assert_eq!((plant.battery.capacity, plant.battery.output, plant.efficiency), (32.0, 2000.0, 5.0));
    let store = site(&play, "sstore01.dat");
    assert_eq!((store.battery.capacity, store.battery.output, store.efficiency), (16.0, 1000.0, 1.0));
    assert_eq!((store.on_board, store.off_board), (20.0, 1.0));
    assert!(site(&play, "gener01.dat").battery.capacity < 0.0, "a generator reads full");

    // A built Small Mine: its root's two battery slots hold two `i_pws_f_*` parts, 8 and 500 each.
    let player = play.player_clan;
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    play_for(&mut play, 0.1, |_| {});
    let mine = play.economy.site(mine).cloned().expect("the built mine joined");
    assert_eq!((mine.battery.capacity, mine.battery.output, mine.efficiency), (16.0, 1000.0, 1.0));
}

/// The ore a place moves by itself (docs/23, "The ore a place moves by itself"): a transport
/// standing in a storage's unloading place gives it nothing, a unit's efficiency being 0;
/// standing in a mine's loading place it is given the mine's 1 a second.
#[test]
#[ignore = "needs the game install"]
fn a_loading_place_gives_a_transport_one_ore_a_second_and_an_unloading_place_takes_none() {
    use parkan_world::construction::BUILDING_MINE;
    use parkan_world::places::{PLACE_LOADING, PLACE_UNLOADING};

    let (mut play, m) = mission_03_play();
    let player = play.player_clan;
    let generator = object_target(&play, &m, "gener01.dat");
    play.units[generator].clan = Some(player);
    let transport = object_target(&play, &m, "tut3_t.dat");
    let store = object_target(&play, &m, "sstore01.dat");
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    play_for(&mut play, 52.0, |_| {});
    assert_eq!(play.resource_rows(player)[0], 11, "a full mine");
    // Where a place stands in the world, by its flag.
    let place = |play: &parkan_world::play::Play, t: usize, flag: u32| {
        let set = play.places.iter().find(|s| s.target == t).expect("its places");
        let p = set.places.iter().find(|p| p.vertex.flags & flag != 0).expect("the place");
        let part = &play.battle.combat.targets[t].parts[set.part];
        parkan_world::factory::vertex_world(&p.vertex, part).unwrap()
    };
    let park = |play: &mut parkan_world::play::Play, at: glam::Vec3| {
        let r = play.robots.iter().position(|(t, _)| *t == transport).unwrap();
        let w = &mut play.robots[r].1.walker;
        w.put(at);
        w.body.velocity = [0.0; 3];
    };
    // Parked in the storage's unloading place with 1000 aboard: nothing moves by itself.
    let unloading = place(&play, store, PLACE_UNLOADING);
    play.economy.ore.insert(transport, (1000.0, 2000.0));
    let stored = play.economy.held(store);
    for _ in 0..5 * 60 {
        park(&mut play, unloading);
        play_for(&mut play, 1.0 / 60.0, |_| {});
    }
    assert_eq!(play.economy.held(transport), 1000.0, "a transport's efficiency is 0");
    assert!(play.economy.held(store) <= stored + 1e-3);
    // It moves nothing, and the place is at work all the same, since the test is who stands
    // there, not what they are given (`0x10019646`): the item on the storage's unloading place's
    // node has run the start group of its blue field. (The parked transport's speed flickers
    // round the place's bound, so the word is what is asked here and not the effect's mode: a
    // stop within the 3 s of a start leaves action 11's request standing through the next one.)
    let running = |play: &parkan_world::play::Play, t: usize| {
        let set = play.places.iter().find(|s| s.target == t).unwrap();
        assert_eq!(set.parts.len(), 1, "one class-25 item");
        set.parts[0].on && set.parts[0].running
    };
    let field = |play: &mut parkan_world::play::Play, t: usize| {
        let i = parkan_world::fx::Owner::Building(t, 2000);
        let f = play.fx.owned(i).next().expect("the place's field");
        f.effect.name.to_ascii_lowercase()
    };
    assert!(running(&play, store), "the storage's");
    assert!(!running(&play, mine), "nobody at the mine's yet");
    assert_eq!(field(&mut play, store), "f_recharge_b");
    assert_eq!(field(&mut play, mine), "f_recharge_b");
    // In the mine's loading place: about 1 a second, the mine's efficiency times its 1.
    let loading = place(&play, mine, PLACE_LOADING);
    for _ in 0..10 * 60 {
        park(&mut play, loading);
        play_for(&mut play, 1.0 / 60.0, |_| {});
    }
    let gained = play.economy.held(transport) - 1000.0;
    assert!((8.0..=11.0).contains(&gained), "{gained} in 10 s");
    assert!(running(&play, mine), "the mine's item");
    assert!(!running(&play, store), "and the storage's stopped");
    // The mine's rotors have been turning all the while, and its solid with them: every face
    // stands where a solid built afresh from the same poses has it (docs/28).
    let built = play.building_solid(mine);
    let kept = &play.ground.solids[mine];
    assert_eq!(built.faces.len(), kept.faces.len());
    let worst = built
        .faces
        .iter()
        .zip(&kept.faces)
        .map(|(a, b)| a.a.distance(b.a).max(a.b.distance(b.b)).max(a.c.distance(b.c)))
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-3, "{worst} m off");
    let rotor = play
        .buildings
        .iter()
        .find(|b| b.target == mine)
        .unwrap()
        .running
        .iter()
        .flat_map(|i| &i.channels)
        .find(|c| c.flags & 1 != 0)
        .unwrap()
        .node as usize;
    let at = |play: &parkan_world::play::Play| {
        let n = play.ground.solids[mine].nodes.iter().find(|n| n.node == rotor).expect("the rotor's faces");
        play.ground.solids[mine].faces[n.faces.start].a
    };
    let then = at(&play);
    play_for(&mut play, 0.7, |_| {});
    assert!(at(&play).distance(then) > 0.05, "the rotor's face has moved: {then}");
}

/// Mission 04, loaded with its scripts, for the research tests.
fn mission_04_research_play() -> (parkan_world::play::Play, parkan_formats::mission::Mission) {
    use parkan_formats::mission;
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.04").unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = Play::load(&game, &m).unwrap().expect("Mission 04 has a hero");
    play.load_progression(&game, &dir, &m).unwrap();
    (play, m)
}

#[test]
#[ignore = "needs the game install"]
fn mission_04_has_small_research_center_sites_but_few_and_its_own_centre_stands_on_one() {
    use parkan_world::selection::RESEARCH_CENTRE;

    let (mut play, m) = mission_04_research_play();
    let ground = |play: &parkan_world::play::Play, x: f32, y: f32| {
        glam::Vec3::new(x, y, play.ground.below(x, y, 1.0e5).unwrap().point.z)
    };
    // The Enhanced Research Center's own site and turn: its model's three exits, 80 m out on
    // its root node, all on walkable areals, and with it gone a Small Research Center passes
    // there whole. While it stands its sphere refuses the site.
    let erc = object_target(&play, &m, "einst01.dat");
    let (at, yaw) = play.construction.placements[&erc];
    let model = play.placement_model(RESEARCH_CENTRE).unwrap();
    let exits = play.hall_exits(&model).unwrap();
    let want = [[0.0, -80.0], [-77.8, 54.7], [77.8, 54.7]];
    assert_eq!(exits.len(), 3);
    assert!(want.iter().all(|w| exits.iter().any(|e| (e.x - w[0]).abs() < 0.1 && (e.y - w[1]).abs() < 0.1)));
    let (s, c) = yaw.sin_cos();
    let graph = play.graph.as_ref().unwrap();
    assert!(exits.iter().all(|e| graph.usable(at.x + e.x * c - e.y * s, at.y + e.x * s + e.y * c)));
    assert!(!play.placement_valid(None, RESEARCH_CENTRE, at, yaw), "the centre standing there");
    play.construction.placements.remove(&erc);
    assert!(play.placement_valid(None, RESEARCH_CENTRE, at, yaw), "its site, the centre gone");
    play.construction.placements.insert(erc, (at, yaw));
    // Two of the twelve sites a 5 m grid at 64 turns finds, in two patches: north-west of the
    // factory and south-west of the main teleport. A turn either way leaves both.
    let tau = std::f32::consts::TAU;
    assert!(play.placement_valid(None, RESEARCH_CENTRE, ground(&play, 1050.0, 1330.0), 26.0 * tau / 64.0));
    assert!(play.placement_valid(None, RESEARCH_CENTRE, ground(&play, 690.0, 805.0), 51.0 * tau / 64.0));
    assert!(!play.placement_valid(None, RESEARCH_CENTRE, ground(&play, 1050.0, 1330.0), 0.0));
    assert!(!play.placement_valid(None, RESEARCH_CENTRE, ground(&play, 690.0, 805.0), 0.0));
}

#[test]
#[ignore = "needs the game install"]
fn a_research_centre_built_in_play_takes_the_research_panels_orders() {
    use parkan_world::selection::RESEARCH_CENTRE;

    let (mut play, _) = mission_04_research_play();
    let player = play.player_clan;
    let turret = play.research_rows()[0];
    // The mission's own centre is the enemy's, so the panel has nowhere to send an order.
    assert!(!play.order_research(turret), "no centre of the player's");

    // A Small Research Center of the player's, put up east of the hero.
    let at = glam::Vec3::new(683.17, 146.46, 215.13);
    // Not a site the placement test passes: its three exits stand 80 m out, and on Mission 04
    // no 20 m grid point at any of eight turns has all three on walkable areals and a level
    // basement besides; the sites there are, but few (the next test). `CreateObjectFromScheme`
    // asks neither (docs/32, "The test").
    assert!(!play.placement_valid(None, RESEARCH_CENTRE, at, 0.0), "an exit off the walkable ground");
    let now = play.hero.time_ms;
    let centre = play.create_building(player, RESEARCH_CENTRE, at, 0.0, now).expect("it stands");
    play_for(&mut play, 1.0 / 60.0, |_| {});
    let of = |play: &parkan_world::play::Play| {
        play.research.centres.iter().find(|c| c.target == centre).cloned().expect("it joined")
    };
    // MBehaviour's own grants, none of them a mission's (docs/23, "The four grants").
    assert_eq!(of(&play).grants, parkan_sim::research::Grants::default());
    // The order waits for its construction sphere (docs/41: "the living, unsphered centre").
    assert!(play.building_itself(centre));
    assert!(!play.order_research(turret), "not while its sphere runs");

    play_for(&mut play, 60.0, |_| {});
    assert!(!play.building_itself(centre));
    assert!(play.order_research(turret));
    assert!(play.research_queued(turret));
    assert_eq!(of(&play).orders, [turret]);
}

/// A research centre the hero takes mid-way through a research drops its whole queue, the task
/// with it, and its draw: `MBehaviour::Capture` empties the order list and destroys every task
/// (docs/16, "A centre captured, upgraded or destroyed"). The progress stays in the tree it was
/// made in, the old owner's.
#[test]
#[ignore = "needs the game install"]
fn a_captured_research_centre_drops_its_queue_and_the_progress_stays_with_the_old_owners_tree() {
    use parkan_world::selection::RESEARCH_CENTRE;

    // Single.01's Enemy, which researches, and its research centre; no clan plans, so the queue
    // is the one given here.
    let mut play = campaign_play("MISSIONS/Single.01");
    play.progression = None;
    let player = play.player_clan;
    let owner = play.clans.iter().position(|c| c.name == "Enemy").unwrap() as i64;
    let centre = (0..play.units.len())
        .find(|&t| play.units[t].type_word == RESEARCH_CENTRE && play.units[t].clan == Some(owner))
        .expect("the Enemy's research centre");
    let item = {
        let s = &play.research.clan(owner).expect("its tree").state;
        (0..s.len()).find(|&i| s.in_tree(i) && s.available(i) && !s.researched(i)).expect("an open item")
    };
    play_for(&mut play, 1.0 / 60.0, |_| {});
    let c = play.research.centres.iter().position(|c| c.target == centre).expect("it is a centre");
    // A free technology and a long research: a matter of time alone, and still running when
    // the pod fires.
    play.research.centres[c].grants = parkan_sim::research::Grants { free_technologies: 1, free_time: 60.0 };
    play.research.centres[c].orders.push(item);
    play_for(&mut play, 1.0, |_| {});
    let progress = |play: &parkan_world::play::Play, clan: i64| {
        play.research.clan(clan).map_or(0.0, |t| t.state.progress.get(item).copied().unwrap_or(0.0))
    };
    let made = progress(&play, owner);
    assert!(made > 0.0 && play.research.centres[c].task.is_some(), "researching: {made}");
    let mine = progress(&play, player);

    assert!(play.stand_on_pod(centre));
    for _ in 0..60 {
        play_for(&mut play, 0.1, |_| {});
        if play.units[centre].clan == Some(player) {
            break;
        }
    }
    assert_eq!(play.units[centre].clan, Some(player), "the pod fires");
    let made = progress(&play, owner);
    assert!(made > 0.0 && made < 1.0, "still under way as it is taken: {made}");
    play_for(&mut play, 2.0, |_| {});
    let at = &play.research.centres[c];
    assert!(at.orders.is_empty() && at.task.is_none(), "its queue goes: {:?} {:?}", at.orders, at.task);
    assert_eq!(play.economy.site(centre).map_or(0.0, |s| s.usage), 0.0, "and its power use");
    assert_eq!(progress(&play, owner), made, "the progress stays in the old owner's tree");
    assert_eq!(progress(&play, player), mine, "and none of it in the new owner's");
}

/// The parts the large flyer's turret socket offers in the player's tree as it stands.
fn large_flyer_turrets(play: &mut parkan_world::play::Play) -> Vec<String> {
    let game = play.assembly.game.clone();
    let mut designer = parkan_world::designs::Designer::new(&game, play.catalogue().unwrap(), 4);
    let sockets: Vec<String> = designer
        .labels(&mut play.assembly, "R_B_02")
        .into_iter()
        .map(|s| s.to_ascii_lowercase())
        .filter(|s| s.starts_with("e_tur_"))
        .collect();
    designer.catalogue.page(&sockets)
}

#[test]
#[ignore = "needs the game install"]
fn mission_04s_research_centre_opens_its_screen_and_researches_the_large_battle_turret_free_in_five_seconds()
{
    use glam::{Mat4, Vec3};
    use parkan_world::cockpit::Cockpit;
    use parkan_world::cockpit::research::Click;
    use parkan_world::hud::{Pages, Space};
    use parkan_world::play::Mode;
    use parkan_world::progress::{Say, Sender};
    use parkan_world::text::GameFont;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (mut play, m) = mission_04_research_play();
    let player = play.player_clan;
    let turret = {
        let tree = play.research.clan(player).expect("Plr reads tut4_pl.trf");
        tree.tree.items.iter().position(|i| i.code == "4L1").unwrap()
    };
    // At the start the turret is the one row, and the large flyer's turret socket offers nothing.
    assert_eq!(play.research_rows(), [turret]);
    assert!(large_flyer_turrets(&mut play).is_empty());

    let pages = Pages::open(&game).unwrap();
    let mut cockpit = Cockpit::open(&game, &pages, &play).unwrap();
    let (font, menu) = (GameFont::ui(&game, "GAME_FONT").unwrap(), GameFont::ui(&game, "MENU_FONT").unwrap());
    let space = Space::new(640.0, 480.0);
    let view_proj = Mat4::perspective_infinite_reverse_rh(1.0, 4.0 / 3.0, 0.1)
        * Mat4::look_to_rh(play.hero.eye().position, play.hero.eye().forward, Vec3::Z);
    // The research page's button wants a centre of the clan's.
    let now = play.hero.time_ms;
    cockpit.commander.update(&mut play, now);
    assert!(!cockpit.commander.enabled[6], "no centre of the player's yet");

    // The Enhanced Research Center's pod: captured, objective 2, and its research screen.
    let centre = object_target(&play, &m, "einst01.dat");
    assert!(play.stand_on_pod(centre));
    play_for(&mut play, 6.0, |_| {});
    assert_eq!(play.units[centre].clan, Some(player));
    assert_eq!(play.mode(), Mode::Factory(centre));
    let objectives = &play.progression.as_ref().unwrap().progress.objectives;
    assert_eq!(objectives[2].state, 1, "{objectives:?}");
    let now = play.hero.time_ms;
    cockpit.commander.update(&mut play, now);
    assert!(cockpit.commander.enabled[6], "the research page's button");
    cockpit.update(&mut play, now);
    let drawn = cockpit.draw(&play, space, &font, &menu, view_proj);
    let text: Vec<&str> = drawn.text.iter().map(|r| r.text.as_str()).collect();
    for words in [
        "Research Center",
        "Large Battle Turret",
        "DESCENDANTS",
        "Large Battle Turret (5L1)",
        "Large Battle Turret (4L1)",
    ] {
        assert!(text.contains(&words), "{words:?} in {text:?}");
    }
    assert!(
        drawn.previews.iter().any(|p| p.key.path.eq_ignore_ascii_case("e_tur_bb_01")),
        "the turret turns"
    );

    // The batch button orders the row; two seconds in, the row's button cancels it.
    assert_eq!(cockpit.commander.research.click(&mut play, [186.0, 137.0]), Click::Taken);
    assert!(play.research_queued(turret));
    play_for(&mut play, 2.0, |_| {});
    let progress =
        |play: &parkan_world::play::Play| play.research.clan(player).unwrap().state.progress[turret];
    // Behind the clock by the building's takt at most, 127 ms of the 5 s (docs/16).
    let kept = progress(&play);
    assert!((0.37..=0.401).contains(&kept), "{kept}");
    cockpit.commander.research.click(&mut play, [70.0, 188.0]);
    assert!(!play.research_queued(turret));
    play_for(&mut play, 1.0, |_| {});
    assert_eq!(progress(&play), kept, "a cancel keeps the progress");
    let c = play.research.centres.iter().position(|c| c.target == centre).unwrap();
    assert_eq!(play.research.centres[c].grants.free_technologies, 4);

    // Ordered again it takes another free technology and only the rest of its 5 s.
    cockpit.commander.research.click(&mut play, [70.0, 188.0]);
    play.says.clear();
    let mut ticks = 0;
    while play.research_queued(turret) && ticks < 600 {
        play_for(&mut play, 1.0 / 60.0, |_| {});
        ticks += 1;
    }
    // The rest of the 5 s, to the first of the building's takts past it.
    let rest = 5.0 * (1.0 - kept);
    let took = ticks as f32 / 60.0;
    assert!((rest - 0.01..rest + 0.15).contains(&took), "done after {took} s, of {rest} s");
    assert_eq!(play.research.centres[c].grants.free_technologies, 3);
    assert!(play.research.clan(player).unwrap().state.researched(turret));
    assert!(
        play.says.contains(&Say::Text(Sender::System, "Research complete... (Large Battle Turret)".into())),
        "{:?}",
        play.says
    );
    assert!(play.says.iter().any(|s| matches!(s, Say::Voice(_))), "VOICE_RSRCH_COMPLETE");

    // The row has gone, the box reads no item, and the flyer's socket offers the turret.
    let now = play.hero.time_ms;
    cockpit.update(&mut play, now);
    assert!(cockpit.commander.research.rows.is_empty());
    let drawn = cockpit.draw(&play, space, &font, &menu, view_proj);
    assert!(drawn.text.iter().any(|r| r.text == "No item selected"));
    let offered = large_flyer_turrets(&mut play);
    assert!(offered.iter().any(|p| p.eq_ignore_ascii_case("e_tur_bb_01")), "{offered:?}");
}

/// C03 M01's Energy row, as "Let's Play - Parkan: Iron Strategy, Part 5" (PfAg6zSe-yM) reads
/// it with the player holding one of the map's two generators: 52% at 4:46, 54% at 7:15, 47%
/// at 6:05, never at a steady half. The row divides the player's distributor totals by the
/// map's, each clan's the `Transfer_Power_Out × dt` of its own last 192 to 255 ms step (docs/23,
/// "What the HUD shows"), so the share wanders as the clans' steps fall.
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_energy_row_wanders_about_half_as_each_clans_step_falls() {
    use parkan_formats::mission::KIND_BUILDING;

    let mut play = campaign_play(gamedir::C03_MISSION_01);
    // The row, not the planning, is under test.
    play.progression = None;
    let player = play.player_clan;
    // The neutral clan's Small Bunker, as the recording's player takes it at 4:45.
    let bunker = (0..play.units.len())
        .find(|&t| {
            play.units[t].kind == KIND_BUILDING
                && play.units[t].type_word == 0x8001_0000
                && play.units[t].clan == Some(2)
        })
        .expect("the neutral clan's Small Bunker");
    play.units[bunker].clan = Some(player);
    play_for(&mut play, 2.0, |_| {});
    let mut energies = Vec::new();
    play_for(&mut play, 30.0, |p| energies.push(p.resource_rows(player)[1]));
    let (low, high) = (energies.iter().min().unwrap(), energies.iter().max().unwrap());
    let mean = energies.iter().sum::<i32>() as f32 / energies.len() as f32;
    assert!(*high > 51 && *low < 49, "the recording's row passes half both ways: {low} to {high}");
    assert!((*low >= 42) && (*high <= 58), "a step of 192 to 255 ms against another: {low} to {high}");
    assert!((48.0..=52.0).contains(&mean), "about the player's half of the map's power: {mean}");
}

/// C03 M01's enemy checks its spare power before it plans to take a generator: `c3m1e`'s
/// `Problems0` raises `PBM_BUILDING_CAPTURE` on the player's generator only while function 3,
/// the clan's power available less demanded at its distributor's last step (docs/15, "What the
/// functions do"), stands at 0.5 or below. Holding its own generator it stands above that from
/// its first step on, so the raise its first takt makes is not reloaded and runs out.
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_enemy_holding_its_generator_does_not_keep_planning_to_take_the_players() {
    let mut play = campaign_play(gamedir::C03_MISSION_01);
    let enemy = 1;
    let capture = |play: &parkan_world::play::Play| {
        let p = play.progression.as_ref().unwrap();
        let clan = p.others.iter().find(|o| o.clan == enemy).expect("the enemy's script");
        clan.planner.standing().find(|(_, q)| q.name == "PBM_BUILDING_CAPTURE").map(|(_, q)| q.life)
    };
    // Eight of its takts, 7 to 8 s apart.
    play_for(&mut play, 60.0, |_| {});
    let life = capture(&play);
    assert!(
        life.is_none_or(|l| l <= 25),
        "a raise reloaded at every takt would stand at 25 + 24 a takt: {life:?}"
    );
}

/// A tree's or a stone's controller runs its load group as a building's does: the loader runs
/// block entry 0 whatever the owner (`Control.dll:0x10009408`, docs/13). C03 M01's dish-shaped
/// plant by the bridge, `s_tree_31`, burns under `tree_flame_30` and `tree_smoke_31`, and its
/// volcanoes, `s_tree_33`, glow under `tree_light_33a` and `_33b`, as "Let's Play - Parkan:
/// Iron Strategy, Part 5" (PfAg6zSe-yM) shows them (briefing time 34-38 s; 4:10-4:25). A felled
/// one takes them with it once it is gone.
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_burning_plant_and_volcanoes_play_their_trees_load_groups() {
    use parkan_formats::mission::KIND_VEGETATION;
    use parkan_world::fx::Owner;

    let mut play = campaign_play(gamedir::C03_MISSION_01);
    let named = |play: &mut parkan_world::play::Play, t: usize| -> Vec<String> {
        (0..8)
            .flat_map(|id| {
                play.fx.owned(Owner::Building(t, id)).map(|i| i.effect.name.clone()).collect::<Vec<_>>()
            })
            .collect()
    };
    let trees = |play: &parkan_world::play::Play, name: &str| -> Vec<usize> {
        (0..play.units.len())
            .filter(|&t| {
                play.units[t].kind == KIND_VEGETATION
                    && play.units[t].path.to_ascii_lowercase().ends_with(name)
            })
            .collect()
    };
    let plant = trees(&play, "s_tree_31");
    let volcanoes = trees(&play, "s_tree_33");
    assert_eq!((plant.len(), volcanoes.len()), (2, 4), "the mission's two plants and four volcanoes");
    for &t in &plant {
        let mut on = named(&mut play, t);
        on.sort();
        assert_eq!(on, ["tree_flame_30", "tree_flame_sound_30", "tree_smoke_31"], "the plant {t}");
    }
    for &t in &volcanoes {
        let mut on = named(&mut play, t);
        on.sort();
        assert_eq!(on, ["tree_light_33a", "tree_light_33b"], "the volcano {t}");
    }
    // A plant felled, as a construction sphere or the console's `death` fells it, goes, and its
    // fire with it.
    let t = plant[0];
    let events = play.battle.combat.ground_loss(t, f32::MAX / 4.0);
    assert!(!events.is_empty(), "the plant dies");
    play.battle.combat.targets[t].alive = false;
    play.deaths.push((t, 0.0));
    play_for(&mut play, 0.1, |_| {});
    assert!(named(&mut play, t).is_empty(), "its effects outlive it: {:?}", named(&mut play, t));
}

/// A shot plant catches fire. `s_tree_31`'s load group makes `tree_flame_30` and its sound under
/// ids 1 and 2, switched off (header flag `0x40`), and its block entry 6 switches both on. A tree
/// is an agent of kind 10, whose control tick goes straight to its life update
/// (`Control.dll:0x1000c294`), and that runs entry 6 once its life is under 0.3 of its total
/// (`0x10012bdc`–`0x10012c04`, docs/13, "Critical damage: block entries 6 and 7"). The fire is
/// time mode 14: *t* is one minus the plant's life fraction, property `0x31`, so it burns three
/// quarters of the way on at a quarter of its life, its light past the 0.65 its window opens at.
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_plant_catches_fire_under_three_tenths_of_its_life() {
    use parkan_formats::mission::KIND_VEGETATION;
    use parkan_world::fx::Owner;

    let mut play = campaign_play(gamedir::C03_MISSION_01);
    let plant = (0..play.units.len())
        .find(|&t| {
            play.units[t].kind == KIND_VEGETATION
                && play.units[t].path.to_ascii_lowercase().ends_with("s_tree_31")
        })
        .expect("the plant by the bridge");
    let fire = |play: &mut parkan_world::play::Play| {
        let now = play.hero.time_ms;
        play.fx
            .owned(Owner::Building(plant, 1))
            .map(|i| (i.effect.name.clone(), i.on, i.t(now), i.effect.header.jitter))
            .next()
            .expect("the load group's fire")
    };
    let full: f32 = play.battle.combat.targets[plant]
        .parts
        .iter()
        .filter_map(|p| p.life.as_ref())
        .map(|l| l.full())
        .sum();
    play_for(&mut play, 0.1, |_| {});
    let (name, on, _, _) = fire(&mut play);
    assert_eq!((name.as_str(), on), ("tree_flame_30", false), "made switched off");
    // A third of its life lost: not yet.
    play.battle.combat.ground_loss(plant, full * 0.65);
    play_for(&mut play, 0.1, |_| {});
    assert!(!fire(&mut play).1, "at 0.35 of its life it does not burn");
    // Under 0.3 it does, its sound with it, at t = 1 - 0.25, moved by the header's flag-1 jitter
    // of up to half its spread, 0.1 (docs/11, "The jitter, flag 1").
    play.battle.combat.ground_loss(plant, full * 0.1);
    play_for(&mut play, 0.1, |_| {});
    let (_, on, t, spread) = fire(&mut play);
    assert!(on, "under 0.3 of its life entry 6 switches the fire on");
    assert_eq!(spread, 0.1);
    assert!((t - 0.75).abs() <= spread / 2.0 + 1e-4, "t is one minus its life fraction: {t}");
    assert!(play.fx.owned(Owner::Building(plant, 2)).all(|i| i.on), "and its sound");
}

/// A lump that names no material wears its owner's own. A node's damage stage makes its `.exp`'s
/// effect on the exploding object's own manager (`Control.dll:0x100117d9`), whose material manager
/// is the object's interface `0xd` (`Effect.dll:0x10003fbc`), and a type-10 block with no name
/// takes one of that manager's list 0 for all its particles (`0x10001acc`–`0x10001b53`, docs/11,
/// "Type 10 is a lump of geometry"). `s_tree_31`'s node plays `explode_tree_30.exp`, whose
/// `exp_tree_30` throws such lumps: they wear the plant's skins, not a stone's.
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_plant_blown_apart_throws_lumps_of_its_own_materials() {
    use parkan_formats::mission::KIND_VEGETATION;
    use parkan_sim::combat::Event;
    use parkan_world::fx::Owner;

    let mut play = campaign_play(gamedir::C03_MISSION_01);
    let plant = (0..play.units.len())
        .find(|&t| {
            play.units[t].kind == KIND_VEGETATION
                && play.units[t].path.to_ascii_lowercase().ends_with("s_tree_31")
        })
        .expect("the plant by the bridge");
    let wear = play.battle.placed[plant].wears[0].clone();
    assert!(!wear.is_empty());
    play.pending_events.push(Event::Staged { target: plant, part: 0, node: 0 });
    play_for(&mut play, 0.05, |_| {});
    let now = play.hero.time_ms;
    let (_, blast) = play
        .fx
        .instances
        .iter()
        .find(|(o, i)| *o == Owner::World && i.effect.name.eq_ignore_ascii_case("exp_tree_30"))
        .expect("the plant's explosion");
    assert_eq!(blast.owner_materials.as_deref(), Some(&wear[..]), "the plant's own list");
    let mut sprites = Vec::new();
    blast.sprites(now, true, &mut sprites);
    let lumps: Vec<&String> = sprites.iter().filter(|s| !s.facets.is_empty()).map(|s| &s.material).collect();
    assert!(!lumps.is_empty(), "lumps in the air");
    assert!(lumps.iter().all(|m| wear.contains(m)), "{lumps:?} of {wear:?}");
}

/// A lode's plume is a column of light into the sky (docs/32, "The plume"): its instance stands 17.5
/// over the ground at a scale of (3, 3, 35), so its record's outer ray, 4 across and 10 long about a
/// place 4.5 up, is 12 wide and runs from the ground to 350 over it, the inner one 6 wide to 140, and
/// the smoke starts at the ground and not 18.5 under it. On Mission 03's recording (DW8XuX10y0U) the
/// column leaves the top of the picture from far across the valley (2:12) and from above (3:13).
#[test]
#[ignore = "needs the game install"]
fn mission_03s_lode_plume_is_a_column_350_m_tall_from_the_ground() {
    use parkan_world::fx::Owner;

    let (mut play, _) = mission_03_play();
    // The looks are resolved before the first tick makes the plume, as a mission's opening has it:
    // its rays, whose material no other effect of the mission's names, were left without one.
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut store = parkan_world::textures::TextureStore::open(&game).unwrap();
    play.fx.resolve_looks(&mut store).unwrap();
    play_for(&mut play, 3.0, |_| {});
    let lode = play.commander.lodes[0].position;
    let ground = play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point;
    let plume = play.fx.owned(Owner::Lode(0)).next().expect("the lode's plume");
    let mut sprites = Vec::new();
    let eye = ground + glam::Vec3::new(-300.0, 0.0, 10.0);
    plume.sprites_from(play.hero.time_ms, Some(eye), true, &mut sprites);
    let looked = play.fx.sprites(play.hero.time_ms, eye, |_| true);
    assert_eq!(looked.iter().filter(|(_, s)| s.material == "TOK41_RayR").count(), 2, "both rays drawn");
    let rays: Vec<_> = sprites.iter().filter(|s| s.material == "TOK41_RayR").collect();
    let (foot_and_top, across): (Vec<_>, Vec<_>) = rays
        .iter()
        .map(|s| {
            let [up, across, _] = s.matrix.expect("turned about its own length");
            let middle = s.centre - ground;
            assert!(up.truncate().length() < 1e-3 && middle.truncate().length() < 1e-3, "upright");
            ((middle.z - up.z / 2.0, middle.z + up.z / 2.0), across.length())
        })
        .unzip();
    for (got, want) in foot_and_top.iter().zip([(0.0, 350.0), (0.0, 140.0)]) {
        assert!((got.0 - want.0).abs() < 0.01 && (got.1 - want.1).abs() < 0.01, "{foot_and_top:?}");
    }
    assert!(across.iter().zip([12.0, 6.0]).all(|(a, b)| (a - b).abs() < 1e-3), "{across:?}");
    // The smoke's channel is in metres, whatever the scale, from 18.5 under the instance.
    let smoke = sprites.iter().filter(|s| s.material == "smoke_r2_add").map(|s| s.centre.z - ground.z);
    let (low, high) = smoke.fold((f32::MAX, f32::MIN), |(l, h), z| (l.min(z), h.max(z)));
    assert!((-1.1..3.0).contains(&low) && (60.0..80.0).contains(&high), "{low} to {high}");
}

/// The crater glow "Let's Play - Parkan: Iron Strategy, Part 5" (PfAg6zSe-yM) shows at 4:19 is
/// C03 M01's second volcano's, the `s_tree_33` at (745.86, 580.96), seen from (1110.5, 366.8),
/// where the satellite map and the radar put the hero (docs/11, "The recording looks at the
/// other volcano"). Its `tree_light_33b` is a stream, and a stream's particle is a mode-0 sprite
/// in its own matrix (`Effect.dll:0x1001158d`): from there each puff faces the eye and is its
/// (8, 8, 5)-to-(10, 10, 7) size, each axis within its jitter, across and up -- wider than it is
/// tall, as the recording's glow is, and not the streak along `Exp_X` that stood twice as tall
/// as it was wide (docs/11, "The column was the engine's streak").
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_crater_glow_faces_part_5s_eye_its_size_across_and_up() {
    use parkan_formats::mission::KIND_VEGETATION;
    use parkan_world::fx::Owner;

    let mut play = campaign_play(gamedir::C03_MISSION_01);
    play_for(&mut play, 2.0, |_| {});
    let second = (0..play.units.len())
        .find(|&t| {
            play.units[t].kind == KIND_VEGETATION
                && play.units[t].path.to_ascii_lowercase().ends_with("s_tree_33")
                && (play.battle.combat.targets[t].position.truncate() - glam::Vec2::new(745.86, 580.96))
                    .length()
                    < 1.0
        })
        .expect("the second volcano");
    let eye = glam::Vec3::new(1110.5, 366.8, 42.0);
    let now = play.hero.time_ms;
    let glow = play.fx.owned(Owner::Building(second, 2)).next().expect("its tree_light_33b");
    assert_eq!(glow.effect.name, "tree_light_33b");
    let mut sprites = Vec::new();
    glow.sprites_from(now, Some(eye), true, &mut sprites);
    assert!(sprites.len() >= 10, "its ring of 12 is out: {}", sprites.len());
    let (mut wide, mut tall) = (0.0, 0.0);
    for s in &sprites {
        let [across, up, _] = s.matrix.expect("turned through its own matrix");
        assert!(across.z.abs() < 1e-3, "across lies level: {across:?}");
        assert!(up.z.abs() > 0.8 * up.length(), "up stands up, the eye 11 degrees under it: {up:?}");
        assert!((5.5..=12.5).contains(&across.length()), "8 to 10 across, within the jitter: {across:?}");
        assert!(up.z.abs() <= 8.0, "5 to 7 up, within the jitter: {up:?}");
        wide += across.length();
        tall += up.z.abs();
    }
    assert!(wide > 1.2 * tall, "wider than it is tall: {wide} across against {tall} up, summed");
}

/// The smoke and fire a load group hangs on a building, a tree or a stone run their streams
/// at the pace their blocks give, as every other effect's do: each manager is handed the one
/// game clock, once a pass (docs/11, "Who hands a manager its time"), and in "Let's Play -
/// Parkan: Iron Strategy, Part 5" (PfAg6zSe-yM, 19:25.1-19:28.3) a billow crosses the whole of
/// C03 M01's volcano plume in 1.4 to 1.8 s, the 1.6 s its ring of 20 at 0.08 s lives (docs/11,
/// "Bolts, streams and fades").
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_volcano_smoke_lives_the_1_6_seconds_its_ring_gives() {
    use parkan_formats::mission::KIND_VEGETATION;
    use parkan_world::fx::Owner;

    let mut play = campaign_play(gamedir::C03_MISSION_01);
    let volcano = (0..play.units.len())
        .find(|&t| {
            play.units[t].kind == KIND_VEGETATION
                && play.units[t].path.to_ascii_lowercase().ends_with("s_tree_33")
        })
        .expect("a volcano");
    assert_eq!(play.fx.owned(Owner::Building(volcano, 1)).count(), 1, "the volcano's tree_light_33a");
    let drawn = |play: &mut parkan_world::play::Play| {
        let now = play.hero.time_ms;
        let i = play.fx.owned(Owner::Building(volcano, 1)).next().unwrap();
        let mut sprites = Vec::new();
        i.sprites(now, true, &mut sprites);
        sprites.len()
    };
    // Its fire_smoke stream is a ring of 20 at 0.08 s and its smoke_y_add one of 8. A second
    // in -- the stamp set on its first update with a clock, a puff every 0.08 s after -- 12
    // of the smoke's are out, and the flame's ring is full.
    play_for(&mut play, 1.0, |_| {});
    assert_eq!(drawn(&mut play), 12 + 8);
    // At 2 s both rings have been full since 1.7 s, and stay so.
    play_for(&mut play, 1.0, |_| {});
    assert_eq!(drawn(&mut play), 20 + 8);
}

/// An effect's level is the shade's answer for the sphere about its drawing emitters, on the
/// arm its owner's world class picks (docs/11, "An instance's level"): a building's effects
/// on the building's, and a tree's, which runs its load group as a building does, on the
/// robot's with everything else. `tree_light_33a`'s smoke answers a sphere of 100 + 80 + 4 +
/// 66.3 = 250.3 m times the longest axis of its frame, 3 on this volcano, which is placed at 3
/// (`Effect.dll:0x100087d8`–`0x100088a5`, `Control.dll:0x1001b52b`): 751 m, which stands 70 pixels
/// at 602 to the radian from 6475 m and 30 from 15,080.
#[test]
#[ignore = "needs the game install"]
fn c03_m01s_effects_take_their_level_from_their_owners_class_and_their_size_in_pixels() {
    use parkan_formats::mission::{KIND_BUILDING, KIND_VEGETATION};
    use parkan_sim::effects::{Arm, Lens};
    use parkan_world::fx::Owner;

    let mut play = campaign_play(gamedir::C03_MISSION_01);
    play_for(&mut play, 2.0, |_| {});
    for (owner, instance) in &play.fx.instances {
        let building = owner.target().is_some_and(|t| play.units[t].kind == KIND_BUILDING);
        assert_eq!(instance.arm == Arm::Building, building, "{owner:?}");
    }
    assert!(play.fx.instances.iter().any(|(_, i)| i.arm == Arm::Building), "the buildings' lamps");

    let volcano = (0..play.units.len())
        .find(|&t| {
            play.units[t].kind == KIND_VEGETATION
                && play.units[t].path.to_ascii_lowercase().ends_with("s_tree_33")
        })
        .expect("a volcano");
    let now = play.hero.time_ms;
    let i = play.fx.owned(Owner::Building(volcano, 1)).next().unwrap();
    assert_eq!(i.arm, Arm::Robot);
    let (centre, radius) = i.sphere(now).expect("its two streams' spheres");
    // A quarter of the way from the oldest particle's place, up to 0.24 m off, is in it too.
    assert!((0.0..0.2).contains(&(radius - 3.0 * 250.332)), "{radius}");
    let lens = Lens::default();
    let from = |metres: f32| i.level(now, centre + glam::Vec3::X * metres, lens);
    assert_eq!([from(300.0), from(6400.0), from(6550.0), from(15_300.0)], [0, 0, 1, 2]);
    // At level 1 a third of its puffs are passed over, give or take: it is in settings
    // group 0, whose detail numbers run 0 to 3.
    let drawn = |level: u32| {
        let mut sprites = Vec::new();
        i.sprites_at(now, None, true, level, &mut sprites);
        sprites.len()
    };
    let whole = drawn(0);
    assert!(whole >= 20 && drawn(3) == 0, "{whole} {}", drawn(3));
    assert!(drawn(2) < drawn(1) && drawn(1) < whole, "{} of {whole}, then {}", drawn(1), drawn(2));
}

/// Mission 03's first walker with no task but `task`, stood on a floor of a building, on a node
/// a hall-way vertex rides and more than a metre from the nearest of them: its index, and the
/// building's target, and the part and node under it.
fn stood_in_a_building(
    play: &mut parkan_world::play::Play,
    task: parkan_sim::behaviour::Task,
) -> (usize, usize, usize, usize) {
    let r = (0..play.robots.len())
        .find(|&r| {
            let animal = play.units[play.robots[r].0].type_word & parkan_world::play::CLASS_ANIMAL != 0;
            !play.robots[r].1.flyer && !animal
        })
        .expect("a walker");
    let buildings: Vec<usize> = play.buildings.iter().map(|b| b.target).collect();
    for b in buildings {
        let Some((h, points)) = play.hall_way_points(b) else { continue };
        for (i, p) in points.iter().enumerate() {
            let Some(p) = *p else { continue };
            for offset in [glam::Vec3::X, glam::Vec3::Y, -glam::Vec3::X, -glam::Vec3::Y] {
                let robot = &mut play.robots[r].1;
                let w = &mut robot.walker;
                w.put(p + offset * 3.0 + glam::Vec3::Z * 2.0);
                w.ground = None;
                w.follow_ground(&play.ground);
                let Some((on, face)) = w.ground.and_then(|h| h.solid) else { continue };
                if on != b {
                    continue;
                }
                let node = play.ground.solids[b].nodes.iter().find(|n| n.faces.contains(&face)).unwrap();
                let (part, joint) = (node.part, node.node);
                if part != 0 || joint != h.vertices[i].joint as usize {
                    continue;
                }
                w.from = (w.body.position, w.body.yaw);
                // As a ground contact there leaves it, the building's child at that node.
                w.hung = Some((b, part, joint));
                robot.trail.clear();
                robot.behaviour.tasks = vec![task];
                return (r, b, part, joint);
            }
        }
    }
    panic!("no floor by a vertex");
}

#[test]
#[ignore = "needs the game install"]
fn an_escape_still_on_a_building_after_20_s_is_put_on_the_nearest_vertex_of_its_node_and_starts_over() {
    use parkan_sim::behaviour::Task;
    use parkan_world::capture::{LEAVE_TOO_LONG_MS, nearest_on_joint};

    let (mut play, _) = mission_03_play();
    let (r, b, _, node) = stood_in_a_building(&mut play, Task::Leave { from: None, goal: None });
    let t = play.robots[r].0;
    let at = play.robots[r].1.walker.body.position;
    let (h, points) = play.hall_way_points(b).expect("its hall way");
    let vertex = nearest_on_joint(&h, &points, node, at).expect("a vertex on its node");
    let point = points[vertex].unwrap();
    assert!(point.distance(at) > 1.0, "not there already: {point} from {at}");

    // Within the 20 s it walks: its first takt takes a point, and the clock starts.
    play.tick(1000.0 / 60.0, [0.0; 2]);
    assert!(matches!(play.robots[r].1.behaviour.task(), Task::Leave { goal: Some(_), .. }));
    let now = play.robots[r].1.time_ms;
    let near = play.robots[r].1.walker.body.position;
    assert!(near.truncate().distance(at.truncate()) < 1.0, "{near} from {at}");

    // Past them: the "Teleport to", and a new point about where it now stands.
    play.construction.ways.leaving.insert(t, Some(now - LEAVE_TOO_LONG_MS - 1.0));
    play.tick(1000.0 / 60.0, [0.0; 2]);
    let there = play.robots[r].1.walker.body.position;
    assert!(there.truncate().distance(point.truncate()) < 0.5, "at {there}, the vertex at {point}");
    assert_eq!(play.robots[r].1.trail.on, Some((b, vertex)), "its walker's place holds the vertex");
    assert!(matches!(play.robots[r].1.behaviour.task(), Task::Leave { .. }));
    let clock = play.construction.ways.leaving[&t].expect("the clock runs again");
    assert!(play.robots[r].1.time_ms - clock < 100.0, "from {clock}");
}

/// "RESET PATH !!!" (`Behavior.dll:0x1003ca34`): a second point passed too far off, with no walk
/// planned again between, puts a unit on a building on its hall way's nearest vertex of the node it
/// stands on, whatever its task (docs/24, "Dropping the points a unit has passed").
#[test]
#[ignore = "needs the game install"]
fn a_unit_two_points_off_its_walk_inside_a_building_is_put_back_on_the_nearest_vertex_of_its_node() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::walker::Place;
    use parkan_world::capture::nearest_on_joint;

    let (mut play, _) = mission_03_play();
    // An escape under way: a task that leaves its walk alone.
    let task = Task::Leave { from: None, goal: Some(glam::Vec3::ZERO) };
    let (r, b, _, node) = stood_in_a_building(&mut play, task);
    let w = &play.robots[r].1.walker;
    let (at, yaw, ground) = (w.body.position, w.body.yaw, w.ground);
    let (h, points) = play.hall_way_points(b).expect("its hall way");
    let vertex = nearest_on_joint(&h, &points, node, at).expect("a vertex on its node");
    let point = points[vertex].unwrap();
    assert!(point.distance(at) > 1.0, "not there already: {point} from {at}");

    // Held where it is while its walk runs on without it, one point off already counted each time.
    let mut put_back = false;
    for _ in 0..(20 * 60) {
        let robot = &mut play.robots[r].1;
        if robot.trail.idle() {
            robot.trail.set([Place::at(at + glam::Vec3::X * 40.0)], 10.0);
        }
        robot.trail.off = 1;
        robot.walker.put(at);
        (robot.walker.body.yaw, robot.walker.ground) = (yaw, ground);
        robot.walker.from = (at, yaw);
        play.tick(1000.0 / 60.0, [0.0; 2]);
        if play.robots[r].1.trail.on == Some((b, vertex)) {
            put_back = true;
            break;
        }
    }
    let there = play.robots[r].1.walker.body.position;
    assert!(put_back, "never put back: at {there}");
    assert!(there.truncate().distance(point.truncate()) < 0.5, "at {there}, the vertex at {point}");
}

/// The same reset where there is no vertex to put the unit on: it counts itself where it did before
/// the points it has just passed (`Behavior.dll:0x1003c65c`, `0x1003c9a3`-`0x1003c9ec`), not at the
/// last of them, which it never reached.
#[test]
#[ignore = "needs the game install"]
fn a_unit_two_points_off_its_walk_on_open_ground_counts_itself_where_it_did_before_them() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::walker::Place;

    let (mut play, _) = mission_03_play();
    let task = Task::Leave { from: None, goal: Some(glam::Vec3::ZERO) };
    let (r, b, _, _) = stood_in_a_building(&mut play, task);
    let pod = play.battle.combat.targets[b].position;
    let out = [150.0f32, -150.0].map(|d| (pod.x + d, pod.y));
    let at = out
        .into_iter()
        .find_map(|(x, y)| play.ground.below(x, y, 1.0e4).filter(|h| h.solid.is_none()))
        .expect("open ground")
        .point
        + glam::Vec3::Z * 5.0;
    // It holds a place on the building, and the point it is sent to is 40 m off on the open ground:
    // held where it is with one point off already counted, it has a reset as each walk runs out.
    let held = Some((b, 0));
    let mut walks = 0;
    for _ in 0..(20 * 60) {
        let robot = &mut play.robots[r].1;
        if robot.trail.idle() {
            robot.trail.set([Place::at(at + glam::Vec3::X * 40.0)], 10.0);
            walks += 1;
        }
        (robot.trail.on, robot.trail.off) = (held, 1);
        robot.walker.put(at);
        robot.walker.from = (at, robot.walker.body.yaw);
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let on = play.robots[r].1.trail.on;
        assert_eq!(on, held, "walk {walks}: it counts itself at a point it never came to");
    }
    assert!(walks > 1, "no walk ran out");
}

#[test]
#[ignore = "needs the game install"]
fn a_unit_with_no_order_is_left_be_on_a_node_that_shows_its_damage_and_escapes_a_whole_one() {
    use parkan_sim::behaviour::Task;

    // A play for each: the node copies its hull's stage, so one written on it falls back in the
    // same tick, which is the end of whatever hangs on it (docs/26, "What hangs on a node").
    let after_a_tick = |stages: u8| {
        let (mut play, _) = mission_03_play();
        let (r, b, part, node) = stood_in_a_building(&mut play, Task::Stop);
        let life = play.battle.combat.targets[b].parts[part].life.as_mut().expect("the building's life");
        let n = &mut life.nodes[node];
        (n.stages, n.stage) = (stages, 1);
        n.life = n.max * 0.4;
        let shown = n.block();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        (shown, play.robots[r].1.behaviour.task())
    };
    assert_eq!(after_a_tick(2), (1, Task::Stop), "left be");
    // A single stage reads whole however hurt: the test cannot hold on it.
    let (shown, task) = after_a_tick(1);
    assert_eq!(shown, 0);
    assert!(matches!(task, Task::Leave { .. }), "given the escape: {task:?}");
}

#[test]
#[ignore = "needs the game install"]
fn letting_go_of_a_bot_on_a_buildings_floor_puts_it_on_the_hall_way_with_an_escape_from_that_building() {
    use parkan_sim::behaviour::Task;
    use parkan_world::capture::nearest_on_joint;

    let (mut play, _) = mission_03_play();
    let (r, b, _, node) = stood_in_a_building(&mut play, Task::Stop);
    let t = play.robots[r].0;
    let at = play.robots[r].1.walker.body.position;
    let (h, points) = play.hall_way_points(b).unwrap();
    let point = points[nearest_on_joint(&h, &points, node, at).unwrap()].unwrap();
    play.escape_on_release(t);
    assert_eq!(play.robots[r].1.walker.body.position, point);
    assert!(matches!(play.robots[r].1.behaviour.task(), Task::Leave { .. }));
    assert_eq!(play.construction.ways.leaving.get(&t), Some(&None), "from that building: no 20 s");

    // Off a building there is nothing to leave.
    let (mut play, _) = mission_03_play();
    let robot = &mut play.robots[r].1;
    robot.behaviour.tasks = vec![Task::Stop];
    (robot.walker.ground, robot.walker.hung) = (None, None);
    let t = play.robots[r].0;
    let before = play.robots[r].1.walker.body.position;
    play.escape_on_release(t);
    assert_eq!(play.robots[r].1.walker.body.position, before);
    assert_eq!(play.robots[r].1.behaviour.task(), Task::Stop);
}

#[test]
#[ignore = "needs the game install"]
fn a_building_takes_its_nodes_hit_points_from_the_table_its_fort_record_names() {
    // 74 of the install's 76 building files root on a FORT record, whose `.ndp` is on the record
    // it names (`fr_b_plant` to `bu_b_plant`), and the life system is built from that table.
    let (play, _) = mission_03_play();
    let mut buildings = 0;
    for b in &play.buildings {
        let life = play.battle.combat.targets[b.target].parts[0].life.as_ref();
        assert!(life.is_some_and(|l| l.building && l.full() > 0.0), "target {} has no life", b.target);
        buildings += 1;
    }
    assert!(buildings > 0);
}

#[test]
#[ignore = "needs the game install"]
fn every_devices_mass_sits_on_a_node_of_its_unit_and_the_total_is_the_weighs() {
    let (mut play, _) = mission_03_play();
    let robots: Vec<(usize, parkan_world::robot::Heft)> =
        play.robots.iter().map(|(t, r)| (*t, r.heft.clone())).collect();
    let mut weigher = parkan_world::designs::Weigher::default();
    let mut carried = 0;
    for (t, heft) in robots {
        let path = play.units[t].path.clone();
        let unit = play.assembly.unit(&path).expect("the unit's file");
        let assembled = weigher.assemble(&mut play.assembly, &unit.components).expect("a root controller");
        assert_eq!(heft.devices, 0.0, "{path}: a device on no node");
        let on_nodes: f32 = heft.nodes.iter().map(|n| n.devices).sum();
        let all: f32 = assembled.devices.iter().map(|d| d.mass).sum();
        assert!((on_nodes - all).abs() < 0.01, "{path}: {on_nodes} of {all}");
        let total = assembled.load().0;
        let mass = heft.mass(|_, _| (1.0, false));
        assert!((mass - total).abs() <= total * 1e-4, "{path}: {mass} against {total}");
        carried += heft.nodes.iter().filter(|n| n.devices > 0.0 && (n.part, n.node) != (0, 0)).count();
    }
    assert!(carried > 0, "some unit carries a device off its node 0");
}

/// A radar weighs a building through the agent its `FORT` record names: `CBuilding` loads that
/// agent from the record's first slot (`Terrain.dll:0x10055e95`) and answers interface `0x16`,
/// the life system the radar asks for the mass, with the agent's (`0x10057cf6`). So a building's
/// mass is its body's nodes, density × level-0 volume, its parts' and its devices', which
/// `openparkan`'s `units.Workshop.assemble(.., buildings=True)` measures on the same files: on
/// Mission 03 the Small Bunker 156,091,113 kg, the Large Factory 401,017,500, the storage
/// 190,447,053 and the generator 543,570,492. A target dummy is its chassis alone and no robot,
/// and weighs 8,024.7 kg (`l_targ`) and 74,538.4 (`M_targ`) on Mission 01; it asks for nothing
/// standing, so its mass is all it gives, and the hero's 300 m Small sensor module, 0.05 of it,
/// finds an `l_targ` to 0.99875 of its range (docs/25, "Who the rule hides").
#[test]
#[ignore = "needs the game install"]
fn a_radar_weighs_a_building_through_its_agent_and_a_dummy_as_its_chassis() {
    let (play, m) = mission_03_play();
    let contacts = play.contacts();
    let mass_of = |name: &str| {
        let object = m.objects.iter().position(|o| o.path.to_ascii_lowercase().ends_with(name)).unwrap();
        let t = play.battle.placed.iter().position(|p| p.object == object).unwrap();
        contacts[t].signature[0]
    };
    for (name, kg) in [
        ("sbunk01.dat", 156_091_113.0),
        ("lplant01.dat", 401_017_500.0),
        ("sstore01.dat", 190_447_053.0),
        ("gener01.dat", 543_570_492.0),
    ] {
        let mass = mass_of(name);
        assert!((mass - kg).abs() <= kg * 1e-5, "{name} weighs {mass} kg, not {kg}");
    }

    let (play, m) = mission_01_play();
    let contacts = play.contacts();
    let dummies: Vec<usize> = (0..m.objects.len())
        .filter(|&o| m.objects[o].path.to_ascii_lowercase().contains("targ.dat"))
        .map(|o| play.battle.placed.iter().position(|p| p.object == o).unwrap())
        .collect();
    assert_eq!(dummies.len(), 5);
    for &t in &dummies {
        let large = m.objects[play.battle.placed[t].object].path.to_ascii_lowercase().ends_with("m_targ.dat");
        let kg = if large { 74_538.4 } else { 8_024.7 };
        let [mass, electronics, drive] = contacts[t].signature;
        assert!((mass - kg).abs() < 0.5 && electronics == 0.0 && drive == 0.0, "{:?}", contacts[t].signature);
    }
    // The hero's radar finds an `l_targ` inside 0.99875 of its 300 m and not beyond.
    let small = dummies
        .iter()
        .copied()
        .find(|&t| m.objects[play.battle.placed[t].object].path.to_ascii_lowercase().ends_with("l_targ.dat"))
        .unwrap();
    let at = contacts[small].position;
    let radar = &play.hero.radar;
    assert_eq!((radar.range, radar.sensitivity[0], radar.level), (300.0, 0.05, 1.0));
    let reach = 300.0 * (1.0 - 1.0 / (0.05 * 8_024.7_f32)).sqrt();
    assert!((reach - 299.626).abs() < 0.01, "{reach}");
    assert!(radar.sees(at - glam::Vec3::X * (reach - 0.05), &contacts[small]));
    assert!(!radar.sees(at - glam::Vec3::X * (reach + 0.05), &contacts[small]));
}

/// A transport's mine pick passes over a mine whose loading vertex hangs on a hidden node
/// (`Behavior.dll:0x10032ad8`), and reads nothing else of a building going up; the route asks
/// what it picked for `0x20c` and, while it reads 1, stands in state 0 with its walker cleared
/// (`0x10032917`, `0x1003c540`). A new mine is shown at 40 s and its sphere ends at 41 s: ordered
/// in that second, Mission 03's transport takes the new mine and waits for it, where the engine
/// passed it over and, with no other mine, ended the task.
#[test]
#[ignore = "needs the game install"]
fn a_transport_ordered_as_a_new_mine_shows_takes_it_and_waits_for_its_sphere() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::orders::{Order, TRANSPORT, Target};
    use parkan_world::construction::BUILDING_MINE;
    use parkan_world::transport::Leg;

    let (mut play, m) = mission_03_play();
    let player = play.player_clan;
    let transport = object_target(&play, &m, "tut3_t.dat");
    let generator = object_target(&play, &m, "gener01.dat");
    play.units[generator].clan = Some(player);
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    play_for(&mut play, 40.5, |_| {});
    assert!(play.shown(mine) && play.building_itself(mine), "shown, its sphere still running");

    let order = Order { code: TRANSPORT, parameter: -1, target: Target::NotDefined };
    let robot = &mut play.robots.iter_mut().find(|(t, _)| *t == transport).unwrap().1;
    robot.order = Some(order);
    robot.behaviour.order(&order);
    play_for(&mut play, 0.25, |_| {});
    let task = play.robots.iter().find(|(t, _)| *t == transport).unwrap().1.behaviour.task();
    assert!(matches!(task, Task::Transport { goal: None, .. }), "it stands: {task:?}");
    let round = play.economy.rounds.get(&transport).copied().expect("a round, not \"Task Ended\"");
    assert_eq!((round.leg, round.mine), (Leg::Planning, mine));

    play_for(&mut play, 1.0, |_| {});
    assert!(!play.building_itself(mine), "the sphere is over");
    let task = play.robots.iter().find(|(t, _)| *t == transport).unwrap().1.behaviour.task();
    assert!(matches!(task, Task::Transport { goal: Some(_), .. }), "it sets off: {task:?}");
    assert_eq!(play.economy.rounds[&transport].leg, Leg::ToMine);
}

/// A transport on its way to a mine that another clan takes ends its order (`Behavior.dll:0x100324ad`),
/// where one with no mine to be had, the one it went for destroyed, keeps it.
#[test]
#[ignore = "needs the game install"]
fn a_transport_ends_its_order_as_its_mine_is_taken_and_keeps_it_as_its_mine_is_destroyed() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::orders::{Order, TRANSPORT, Target};
    use parkan_world::construction::BUILDING_MINE;
    use parkan_world::transport::Leg;

    for taken in [true, false] {
        let (mut play, m) = mission_03_play();
        let player = play.player_clan;
        let transport = object_target(&play, &m, "tut3_t.dat");
        let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
        let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
        let now = play.hero.time_ms;
        let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
        play_for(&mut play, 52.0, |_| {});
        let order = Order { code: TRANSPORT, parameter: -1, target: Target::NotDefined };
        let robot = &mut play.robots.iter_mut().find(|(t, _)| *t == transport).unwrap().1;
        robot.order = Some(order);
        robot.behaviour.order(&order);
        play_for(&mut play, 1.0, |_| {});
        assert_eq!(play.economy.rounds[&transport].leg, Leg::ToMine);
        if taken {
            play.units[mine].clan = Some(player + 1);
        } else {
            assert!(play.explode(mine));
        }
        play_for(&mut play, 1.0, |_| {});
        let task = play.robots.iter().find(|(t, _)| *t == transport).unwrap().1.behaviour.task();
        assert_eq!(matches!(task, Task::Transport { .. }), !taken, "taken {taken}: {task:?}");
    }
}

/// A building's sphere clears its ground with an escape *from that building*, first in each unit's
/// list (`Behavior.dll:0x1003152f`-`0x1003157b`): a unit near the site goes 20 to 70 beyond the
/// sphere (`0x1002bfce`-`0x1002c0c9`), stands by while the sphere clears, and then takes up what it
/// was at. The engine used to send it anywhere within 150 of itself and drop its orders.
#[test]
#[ignore = "needs the game install"]
fn a_new_mine_clears_a_standing_transport_off_past_its_sphere_and_gives_it_back_its_order() {
    use parkan_sim::behaviour::Task;
    use parkan_sim::orders::{Order, STAYGROUND, Target};
    use parkan_world::construction::BUILDING_MINE;

    let (mut play, m) = mission_03_play();
    let transport = object_target(&play, &m, "tut3_t.dat");
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let order = Order { code: STAYGROUND, parameter: 0, target: Target::NotDefined };
    {
        let parkan_world::play::Play { robots, ground, .. } = &mut play;
        let robot = &mut robots.iter_mut().find(|(t, _)| *t == transport).unwrap().1;
        robot.behaviour.order(&order);
        put(&mut robot.walker, ground, at + glam::Vec3::new(20.0, 0.0, 5.0));
    }
    let now = play.hero.time_ms;
    let mine = play.create_building(play.player_clan, BUILDING_MINE, at, 0.0, now).expect("the mine");
    let (id, (centre, radius)) =
        (play.units[mine].logical_id, play.battle.combat.targets[mine].construction.expect("its sphere"));
    let task = |play: &parkan_world::play::Play| {
        play.robots.iter().find(|(t, _)| *t == transport).unwrap().1.behaviour.task()
    };
    let (mut goal, mut back) = (None, None);
    for tick in 0..(90 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        match task(&play) {
            Task::Leave { from, goal: Some(g) } => {
                assert_eq!(from, Some(id), "from that building");
                goal.get_or_insert(g);
            }
            Task::StayGround if goal.is_some() => {
                back = Some(tick as f32 / 60.0);
                break;
            }
            _ => {}
        }
    }
    let goal = goal.expect("the sphere sends it out");
    let beyond = goal.truncate().distance(centre.truncate()) - radius;
    assert!((20.0..=70.0).contains(&beyond), "{beyond} beyond the sphere");
    eprintln!("sent {beyond:.0} m beyond the sphere, back on Standby {back:?} s in");
    assert!(back.is_some(), "its order stands under the escape: {:?}", task(&play));
}

/// A building's construction sphere is what its controller stands the sphere's effects in and
/// what its kill takes (`Control.dll:0x10002e6f`, `0x100033e6`): `IBuilding` slot 15 asked with
/// 2, the centre of its ground plan's outer-ring box through the building's matrix with its own
/// height kept, and the ring's reach + 5 from there (`Terrain.dll:0x1005c540`, docs/32, "The
/// construction sphere"). A light tower the player puts up is a Medium Tower's `mtow01`, on the
/// Small Tower's plan: 46.71 about (0, 5.27, 2.73) in the model, where the engine's contour
/// sphere at the placement's height stood 2.73 lower and 0.09 smaller.
#[test]
#[ignore = "needs the game install"]
fn a_light_towers_sphere_stands_at_its_construction_sphere() {
    let (mut play, _) = mission_03_play();
    let player = play.player_clan;
    let spot = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = spot.with_z(play.ground.below(spot.x, spot.y, 1.0e5).unwrap().point.z);
    let yaw = 0.5_f32;
    let now = play.hero.time_ms;
    let tower = play.create_building(player, 0x8010_0000, at, yaw, now).expect("the tower stands");
    let sphere = play.construction.spheres.iter().find(|s| s.target == tower).expect("its sphere runs");
    let (sin, cos) = yaw.sin_cos();
    let model = glam::Vec3::new(0.0, 5.27, 2.73);
    let expected =
        at + glam::Vec3::new(cos * model.x - sin * model.y, sin * model.x + cos * model.y, model.z);
    assert!(sphere.centre.distance(expected) < 0.01, "{} against {expected}", sphere.centre);
    assert!((sphere.radius - 46.71).abs() < 0.01, "{}", sphere.radius);
    assert_eq!(Some((sphere.centre, sphere.radius)), play.battle.combat.targets[tower].construction);
}

/// The wreck's burn, and the shell it leaves (docs/26, "Hit points"; docs/13, "The life update,
/// read through"). Mission 03's generator shot down to 0.19 of its life, its node 0 untouched,
/// goes critical at its next life update and burns a tenth of that life a second from its last
/// node down, its repair switched off, so node 0 -- its one hit point, which nothing aimed reaches
/// -- goes last, ten seconds on. Its owner word then reads `0xfffe`: it is nobody's,
/// function 52 answers that word for it, the radar no longer has it, and its shell stands in the
/// world.
#[test]
#[ignore = "needs the game install"]
fn mission_03s_generator_under_a_fifth_of_its_life_burns_out_node_0_last_and_is_nobodys_shell() {
    let (mut play, m) = mission_03_play();
    let t = object_target(&play, &m, "gener01.dat");
    let player = play.player_clan;
    play.units[t].clan = Some(player);
    play_for(&mut play, 1.0, |_| {});
    let (_, full) = play.battle.combat.targets[t].life_totals();
    let order = play.battle.combat.targets[t].life_order();
    let life = |play: &parkan_world::play::Play, (p, n): (usize, usize)| {
        play.battle.combat.targets[t].parts[p].life.as_ref().unwrap().nodes[n].life
    };
    assert_eq!(life(&play, order[0]), 1.0, "node 0's one hit point");
    // Its parts shot down from the first, node 0 left, to 0.19 of the whole.
    let mut left = play.battle.combat.targets[t].life_totals().0;
    for &(p, n) in order.iter().skip(1) {
        let take = (left - 0.19 * full).min(life(&play, (p, n)));
        if take <= 0.0 {
            continue;
        }
        play.battle.combat.targets[t].parts[p].life.as_mut().unwrap().lose(n, take);
        left -= take;
    }
    assert!((play.battle.combat.targets[t].life_totals().0 / full - 0.19).abs() < 1e-4);
    let id = play.units[t].logical_id;
    let owner = |play: &parkan_world::play::Play| play.progression.as_ref().unwrap().progress.owner(id);
    assert_ne!(owner(&play), 0xfffe, "a clan's, before");
    let mut critical_at = None;
    let mut marked_at = None;
    let mut frames = 0;
    play_for(&mut play, 12.0, |play| {
        frames += 1;
        let target = &play.battle.combat.targets[t];
        if critical_at.is_none() && target.life_update.burning() {
            critical_at = Some(frames);
        }
        if marked_at.is_none() && target.marked() {
            marked_at = Some(frames);
        }
    });
    let critical_at = critical_at.expect("it goes critical");
    assert!(critical_at <= 18, "at its first update, a quarter second on: frame {critical_at}");
    let marked_at = marked_at.expect("node 0 goes");
    let burnt = (marked_at - critical_at) as f32 / 60.0;
    // Ten seconds of burn, the first update's counted from the update before it went critical.
    assert!((9.7..=10.3).contains(&burnt), "ten seconds: {burnt}");
    let target = &play.battle.combat.targets[t];
    let nodes: Vec<f32> =
        order.iter().map(|&(p, n)| target.parts[p].life.as_ref().unwrap().nodes[n].life).collect();
    assert!(nodes.iter().all(|&l| l == 0.0), "{nodes:?}");
    // A shell: nobody's, and passed over, but in the world.
    assert!(target.alive && target.marked());
    assert!(play.shells.contains(&t));
    assert_eq!(play.units[t].clan, None);
    assert_eq!(owner(&play), 0xfffe, "function 52's answer");
    assert!(!play.contacts()[t].alive, "the radar has it no more");
}

/// C03 Mission 02 with a finished research centre of the player's, `model`, standing by their base,
/// the mines `mines` the player's and full, what the technologies `wanted` ask for known, and they
/// ordered in turn with nothing else of the base at work: each one's seconds of play at 60 frames a
/// second, from the one before it.
fn convoy_research(model: &str, mines: &[&str], wanted: &[&str]) -> Vec<f32> {
    convoy_research_beside(model, mines, wanted, |_, _| {}).iter().map(|t| t[1]).collect()
}

/// Where Part 6's stretch of the Medium Research Center starts: its row's fill at 16:38.5
/// (docs/16, "Against the recordings").
const PART_6_STRETCH_FROM: f32 = 0.458;

/// As [`convoy_research`], with `beside` given the play and the base's centre to stand
/// whatever else of the base is at work once the centre stands, before the first order; and
/// for each technology the seconds from the one before it to its stored progress passing
/// [`PART_6_STRETCH_FROM`], and to its end.
fn convoy_research_beside(
    model: &str,
    mines: &[&str],
    wanted: &[&str],
    beside: impl FnOnce(&mut parkan_world::play::Play, glam::Vec2),
) -> Vec<[f32; 2]> {
    use parkan_world::economy::MINE;

    const RESEARCH_CENTRE: u32 = 0x8000_0400;
    const FULL: f32 = 500.0;
    let mut play = campaign_play("MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.02");
    let player = play.player_clan;
    // The clans' scripts stay out of it: nothing attacks the base and no factory asks for ore.
    play.progression = None;
    for t in 0..play.units.len() {
        if play.units[t].type_word == MINE {
            let ours = mines.iter().any(|m| play.units[t].name.eq_ignore_ascii_case(m));
            play.units[t].clan = ours.then_some(player);
            let held = play.economy.held(t);
            play.economy.add_ore(t, FULL - held);
        }
    }
    let path = format!("UNITS\\BUILDS\\INSTITUT\\{model}");
    let base = glam::Vec2::new(381.9, 1199.1);
    let centre = (0..600).find_map(|i| {
        let at = base + glam::Vec2::from_angle(i as f32 * 0.7) * (60.0 + i as f32 * 0.5);
        let z = play.ground.below(at.x, at.y, 10_000.0)?.point.z;
        play.stand_building(player, RESEARCH_CENTRE, &path, at.extend(z), -900)
    });
    let centre = centre.expect("ground for the centre");
    play.join_centres();
    beside(&mut play, base);
    let requires = |tree: &parkan_formats::research::Tree, i: usize| -> Vec<usize> {
        tree.items[i].requires.iter().map(|&r| r as usize).collect()
    };
    let tree = play.research.trees[player as usize].as_mut().unwrap();
    let items: Vec<usize> = wanted
        .iter()
        .map(|w| tree.tree.items.iter().position(|i| i.name.trim() == *w).unwrap_or_else(|| panic!("no {w}")))
        .collect();
    let mut first: Vec<usize> = items.iter().flat_map(|&i| requires(&tree.tree, i)).collect();
    while let Some(i) = first.pop() {
        if !tree.state.researched(i) && !items.contains(&i) {
            first.extend(requires(&tree.tree, i));
            tree.state.research(i);
        }
    }
    for &i in &items {
        assert!(play.order_research(i));
    }
    let queue = play.research.centres.iter().find(|c| c.target == centre).unwrap().orders.clone();
    assert_eq!(queue, items, "at the one centre, in turn");
    let (mut took, mut last, mut split) = (Vec::new(), 0.0, None);
    for tick in 0..(400 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let state = &play.research.clan(player).unwrap().state;
        let now = tick as f32 / 60.0;
        let item = items[took.len()];
        if split.is_none() && state.progress[item] >= PART_6_STRETCH_FROM {
            split = Some(now - last);
        }
        if state.researched(item) {
            took.push([split.take().unwrap_or(0.0), now - last]);
            last = now;
            if took.len() == items.len() {
                break;
            }
        }
    }
    took
}

/// What a centre's takt writes over, set against a recording (docs/16, "Against the recordings"):
/// *The Convoy* in "Let's Play - Parkan: Iron Strategy", Parts 6 and 6.5, where nothing is stored
/// and the mines are the holders. A Small Research Center on one small mine takes the 120 ore of the
/// Large Factory 256.8 s, 0.467 a second, and a Medium one on two mines, whose 4 a second are over
/// what it may take, the Large Wheel's 110 ore 80.5 s and the Medium Walking's 45 another 32.0 s.
/// Were the property kept between takts, the first would take 120 s and the second 37.
#[test]
#[ignore = "needs the game install"]
fn a_research_takes_the_recordings_time_at_a_small_centre_and_at_a_medium_one() {
    let small =
        convoy_research("sinst01.dat", &["smine01"], &["Med Research cntr RC-30", "Large Factory FB-47L"]);
    eprintln!("small: {small:?}");
    let rate = 120.0 / small[1];
    assert!((0.45..0.48).contains(&rate), "120 ore in {} s, {rate} a second", small[1]);
    assert!((small[1] - 256.8).abs() < 0.03 * 256.8, "the recording's 256.8 s: {}", small[1]);

    let wanted = ["Large Wheel Chs", "Medium Walking Chs"];
    let medium = convoy_research("minst01.dat", &["smine01", "mmine01"], &wanted);
    eprintln!("medium: {medium:?}");
    assert!((medium[0] - 80.5).abs() < 0.04 * 80.5, "the recording's 80.5 s: {}", medium[0]);
    assert!((medium[1] - 32.0).abs() < 0.06 * 32.0, "the recording's 32.0 s: {}", medium[1]);
}

/// What drew Part 6's research down to 0.40 ore a second from 16:38.5 to 17:46.1 (docs/16,
/// "Against the recordings"): the Medium Factory beside it, in batch production of the player's
/// *SFC-X Comm. Center* through the stretch, which the recording shows either side of it. The
/// design is the box the factory's page shows, *5 / 2 t, 61 kph, 5 %, 19 %, 250 m*: the S-4f
/// with the Small HQ Turret and three guns, 74.5 ore, a third of that at the factory's KPD of 3.
/// It and the centre share the one small mine's ore a second by what each asks for, and the
/// centre's share falls under what its takt may take once its request has halved down to the
/// factory's. The control is the same research with the factory idle: 0.47.
#[test]
#[ignore = "needs the game install"]
fn a_medium_factory_building_beside_a_small_centre_draws_its_research_to_the_recordings_0_40() {
    use parkan_world::designs::{Catalogue, Designer};
    use parkan_world::factory::Project;
    use parkan_world::play::BUILDING_PLANT;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let wanted = ["Med Research cntr RC-30", "Large Factory FB-47L"];
    let idle = convoy_research_beside("sinst01.dat", &["smine01"], &wanted, |_, _| {});
    let mut box_lines = Vec::new();
    let building = convoy_research_beside("sinst01.dat", &["smine01"], &wanted, |play, base| {
        let player = play.player_clan;
        let path = "UNITS\\BUILDS\\PLANT\\mplant01.dat";
        let plant = (0..600)
            .find_map(|i| {
                let at = base + glam::Vec2::from_angle(2.0 + i as f32 * 0.7) * (80.0 + i as f32 * 0.5);
                let z = play.ground.below(at.x, at.y, 10_000.0)?.point.z;
                play.stand_building(player, BUILDING_PLANT, path, at.extend(z), -901)
            })
            .expect("ground for the factory");
        play.join_sites();
        let f = play.factories.iter().position(|f| f.target == plant).expect("filed as a factory");
        assert_eq!((play.factories[f].size, play.factories[f].kpd()), (3, 3.0), "a Medium Factory");
        // Its first bot, which a factory is made with free, was behind it: the recording's page
        // shows the sign for ore needed at 15:30, a minute before the stretch.
        play.factories[f].free_bots = 0;
        // The fights at the base free the minds its batch waits on; here none are wanting.
        play.clans[player as usize].minds = 60;
        let catalogue = Catalogue::open(&game, "MISSIONS\\SCRIPTS\\c3m2p.trf").unwrap();
        let mut designer = Designer::new(&game, catalogue, 3);
        let mut design = designer.chassis(&mut play.assembly, "R_L_05");
        assert!(designer.fit_turret(&mut play.assembly, &mut design, "e_tur_lb_05"));
        for (gun, socket) in [("e_gun_lc_01", 6), ("e_gun_lc_03", 7), ("e_gun_ll_09", 8)] {
            assert!(designer.fit_gun(&mut play.assembly, &mut design, gun, socket));
        }
        let rating = designer.rate(&mut play.assembly, &design).unwrap();
        box_lines = rating.lines(designer.offence_range, designer.defence_range).to_vec();
        let (ore, power, researched) = designer.price(&design);
        assert!(researched);
        let type_word = designer.type_word(&design);
        let sfc = "UNITS\\sfc_x_comm_center.dat";
        play.assembly.register_unit(sfc, designer.dat_bytes(&design, type_word));
        play.factories[f].accept(Project {
            path: sfc.to_owned(),
            name: "SFC-X Comm. Center".into(),
            type_word,
            chassis_size: parkan_world::robot::chassis_size("R_L_05"),
            ore,
            power,
            lines: Vec::new(),
            sphere: None,
        });
        assert_eq!((ore, power), (74.5, 59.0));
        assert!(play.start_factory(f, true), "in batch");
    });
    assert_eq!(box_lines, ["5 / 2 t", "61 kph", "5 %", "19 %", "250 m"], "the factory page's box");
    // The ore a second over RC-30's stretch from 45.8 %, over all of it, and over the Large
    // Factory's 120.
    let rates = |took: &[[f32; 2]]| {
        let rest = 50.0 * (1.0 - PART_6_STRETCH_FROM);
        [rest / (took[0][1] - took[0][0]), 50.0 / took[0][1], 120.0 / took[1][1]]
    };
    let (alone, beside) = (rates(&idle), rates(&building));
    eprintln!("idle {idle:?} {alone:?}; building {building:?} {beside:?}");
    assert!(alone.iter().all(|r| (0.45..0.49).contains(r)), "{alone:?}");
    // 0.408 against the recording's 0.401 over the stretch. The factory takes most where the
    // centre's request has halved down to the factory's, at an item's end, so the whole of
    // RC-30 loses less, and the Large Factory's 120 less again.
    assert!((beside[0] - 0.401).abs() < 0.04 * 0.401, "the recording's 0.401: {beside:?}");
    assert!(beside[0] < beside[1] && beside[1] < beside[2] && beside[2] < alone[2], "{beside:?}");
}

/// A building's wall blown to its next stage has other faces than it had, and what stands on the
/// building by one of them goes on standing on the same floor: the hero at a generator's outer
/// nodes as the others are damaged one by one (C05 Mission 01's, under fire from the enemy's
/// tanks). Its held face was an index into the faces as they were, past the end of what was left.
#[test]
#[ignore = "needs the game install"]
fn a_hero_on_a_building_whose_walls_are_blown_away_goes_on_standing_on_its_floor() {
    let mut play = campaign_play("MISSIONS/CAMPAIGN/CAMPAIGN.05/Mission.01");
    let g = play.units.iter().position(|u| u.type_word == 0x8000_0002).expect("the generator");
    // The last of its nodes with a floor to stand on, which every other's faces come before.
    let solid = &play.ground.solids[g];
    let floor = |n: &parkan_sim::solid::SolidNode| {
        n.faces.clone().rev().find(|&f| solid.faces[f].normal.z > 0.9 && solid.faces[f].a.z > 160.0)
    };
    let (node, at) = solid
        .nodes
        .iter()
        .rev()
        .find_map(|n| {
            floor(n).map(|f| (n.node, (solid.faces[f].a + solid.faces[f].b + solid.faces[f].c) / 3.0))
        })
        .expect("a floor");
    let whole = solid.faces.len();
    put(&mut play.hero.robot.walker, &play.ground, at + glam::Vec3::Z * 2.0);
    play_for(&mut play, 1.0, |_| {});
    let stands = |play: &parkan_world::play::Play| {
        let (b, f) = play.hero.walker.ground.and_then(|h| h.solid)?;
        let n = play.ground.solids[b].nodes.iter().find(|n| n.faces.contains(&f))?;
        Some((b, n.node))
    };
    assert_eq!(stands(&play), Some((g, node)), "on its floor, at {}", play.hero.walker.body.position);
    let nodes = play.battle.combat.targets[g].parts[0].life.as_ref().unwrap().nodes.len();
    let mut fewest = whole;
    for n in (0..nodes).filter(|&n| n != node) {
        let life = play.battle.combat.targets[g].parts[0].life.as_mut().unwrap();
        if life.nodes[n].stages < 2 {
            continue;
        }
        life.nodes[n].life = life.nodes[n].max * 0.4;
        play_for(&mut play, 0.5, |play| {
            assert_eq!(
                stands(play),
                Some((g, node)),
                "node {n} blown, {} faces",
                play.ground.solids[g].faces.len()
            );
        });
        fewest = fewest.min(play.ground.solids[g].faces.len());
    }
    assert!(fewest < whole, "{fewest} faces of {whole} left");
}

/// A Small Factory the player's builder puts up on Mission 03, made as `CreateObjectFromScheme`
/// makes it, its construction sphere's order 18 at the head of its list, and the SSW-X project
/// the Large Factory holds: the factory and its index in the play's factories.
fn mission_03_factory_going_up(
    play: &mut parkan_world::play::Play,
    m: &parkan_formats::mission::Mission,
) -> (usize, usize) {
    use parkan_world::play::BUILDING_PLANT;

    let player = play.player_clan;
    for name in ["gener01.dat", "sbunk01.dat"] {
        let t = object_target(play, m, name);
        play.units[t].clan = Some(player);
    }
    let large = object_target(play, m, "lplant01.dat");
    let l = play.factories.iter().position(|f| f.target == large).unwrap();
    let ssw = play.factories[l].projects.iter().find(|p| p.name.starts_with("SSW-X")).unwrap().clone();
    // The lode's ground, which no building's sphere meets.
    let site = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = site.with_z(play.ground.below(site.x, site.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let plant = play.create_building(player, BUILDING_PLANT, at, 0.0, now).expect("the factory stands");
    let f = play.factories.iter().position(|f| f.target == plant).expect("filed as a factory as it is made");
    play.factories[f].accept(ssw);
    (plant, f)
}

/// A factory going up is headed by its construction sphere's order 18, and `MakeNewOrder`
/// refuses a building so headed every order but another 18, whatever its insert mode
/// (`Behavior.dll:0x100044ab`-`0x100044dd`): the panel's build, given replacing, is refused and
/// the panel clears its batch word (`iron3d.dll:0x1008718c`-`0x1008722a`); a clan's build to
/// the end of its list never starts; and the factory's contact reads 18, which function 15
/// answers 0 to. Once the sphere has ended, 41 s in, the same build starts: the control.
/// (docs/36, "What a factory going up takes".)
#[test]
#[ignore = "needs the game install"]
fn mission_03s_factory_going_up_takes_no_build_until_its_sphere_ends() {
    use parkan_sim::orders::{self, CONSTRUCT, Order, SHOW_UPGRADE, Target};
    use parkan_sim::planner::{ROBOT_BATTLEUNIT, SELECT_BEST_COMBAT};
    use parkan_world::progress::ScriptOrder;

    let (mut play, m) = mission_03_play();
    let player = play.player_clan;
    let (plant, f) = mission_03_factory_going_up(&mut play, &m);
    let id = play.units[plant].logical_id;
    play_for(&mut play, 1.0, |_| {});
    assert!(play.building_itself(plant), "its sphere runs");
    let free = play.free_minds(player);
    assert!(free > 0, "a mind is free");

    // The panel's Batch: refused, the batch word cleared, no mind reserved.
    assert!(!play.start_factory(f, true), "the panel's build is refused");
    assert!(play.factories[f].build.is_none() && !play.factories[f].batch);
    assert_eq!(play.free_minds(player), free);
    // What the clan's map caches for it is the sphere's order.
    let order = play.progression.as_ref().unwrap().progress.contact(id).and_then(|c| c.order);
    assert_eq!(order, Some(SHOW_UPGRADE), "its contact reads the sphere's order");
    // A clan's build to the end of its list, as all nine scripts give it, is never started.
    let build = Order {
        code: CONSTRUCT,
        parameter: ROBOT_BATTLEUNIT as i32,
        target: Target::Select(SELECT_BEST_COMBAT),
    };
    play.progression.as_mut().unwrap().orders.push(ScriptOrder {
        id,
        order: build,
        insert: orders::INSERT_TO_END,
    });
    play_for(&mut play, 1.0, |_| {});
    assert!(
        play.factories[f].build.is_none() && play.factories[f].queue.is_empty(),
        "nothing waits behind the 18"
    );

    let mut seconds = 2.0;
    while play.building_itself(plant) && seconds < 60.0 {
        play_for(&mut play, 0.5, |_| {});
        seconds += 0.5;
    }
    assert!(!play.building_itself(plant), "the sphere ends");
    eprintln!("the sphere ended {seconds} s in");
    assert!((40.0..43.0).contains(&seconds), "{seconds}");
    play_for(&mut play, 0.5, |_| {});
    let order = play.progression.as_ref().unwrap().progress.contact(id).and_then(|c| c.order);
    assert_ne!(order, Some(SHOW_UPGRADE));
    assert!(play.start_factory(f, false), "after it the same build starts");
    assert!(play.factories[f].build.is_some());
}

/// A factory is made with one free bot (`Behavior.dll:0x1000888c`), and only a mission's own figure
/// is written over it (`MisLoad.dll:0x100040b0`): so the first bot of a factory put up in play costs
/// no ore and 1 power, and the second its design's price. The mission's own Large Factory, which
/// Mission 03 gives none, is the control (docs/04, "What each property does").
#[test]
#[ignore = "needs the game install"]
fn mission_03s_factory_put_up_in_play_makes_its_first_bot_free() {
    let (mut play, m) = mission_03_play();
    let large = object_target(&play, &m, "lplant01.dat");
    let l = play.factories.iter().position(|f| f.target == large).unwrap();
    assert_eq!(play.factories[l].free_bots, 0, "the mission's own factory has none");
    let (plant, f) = mission_03_factory_going_up(&mut play, &m);
    assert_eq!(play.factories[f].free_bots, 1, "one put up has one");
    while play.building_itself(plant) {
        play_for(&mut play, 0.5, |_| {});
    }
    assert!(play.start_factory(f, false), "the build starts");
    let first = play.factories[f].build.as_ref().unwrap().construct;
    assert!(first.free && first.ore_cost == 0.0 && first.power_cost == 1.0, "{first:?}");
    let mut seconds = 0.0;
    while play.factories[f].build.is_some() && seconds < 120.0 {
        play_for(&mut play, 0.5, |_| {});
        seconds += 0.5;
    }
    assert_eq!(play.factories[f].free_bots, 0, "spent by {seconds} s");
}

/// An upgrade's order 18 is given replacing (`Behavior.dll:0x100335df`), and `MakeNewOrder`'s
/// replace clears the task list (`0x100046ec`, `0x10017c20`): a factory being upgraded drops
/// the build it was running, the build's stop freeing the mind it reserved (`0x10029910`,
/// `0x10029983`), and while the sphere runs the panel's build is refused as on a factory going
/// up (docs/36, "What a factory going up takes").
#[test]
#[ignore = "needs the game install"]
fn mission_03s_factory_being_upgraded_drops_its_build_and_takes_no_other() {
    use parkan_sim::behaviour::{Task, UpgradeState};
    use parkan_sim::orders::{Order, Target, UPGRADE};

    let (mut play, m) = mission_03_play();
    let player = play.player_clan;
    let (plant, f) = mission_03_factory_going_up(&mut play, &m);
    while play.building_itself(plant) {
        play_for(&mut play, 0.5, |_| {});
    }
    let free = play.free_minds(player);
    assert!(play.start_factory(f, false), "a build starts");
    assert_eq!(play.free_minds(player), free - 1, "and reserves a mind");

    // The builder 40 past the factory's sphere, where its upgrade takes no walk.
    let builder = object_target(&play, &m, "tut3_b.dat");
    let (centre, r) = play.battle.combat.targets[plant].construction.expect("the factory's sphere");
    let graph = play.graph.as_ref().expect("an areal map");
    let at = (0..64)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 64.0;
            centre.truncate() + glam::Vec2::new(a.cos(), a.sin()) * (r + 40.0)
        })
        .find(|p| graph.usable(p.x, p.y) && !graph.in_footprint(p.x, p.y))
        .expect("walkable ground beside the factory");
    let at = at.extend(play.ground.below(at.x, at.y, 1.0e5).unwrap().point.z + 1.0);
    let index = play.robots.iter().position(|(t, _)| *t == builder).unwrap();
    play.robots[index].1.walker.put(at);
    play_for(&mut play, 1.0, |_| {});
    let order = Order { code: UPGRADE, parameter: 0, target: Target::LogicId(play.units[plant].logical_id) };
    play.robots[index].1.order = Some(order);
    play.robots[index].1.behaviour.order(&order);
    play_for(&mut play, 0.5, |_| {});
    let task = play.robots[index].1.behaviour.task();
    assert!(matches!(task, Task::Upgrade { state: UpgradeState::Working, .. }), "{task:?}");
    assert!(play.building_itself(plant), "the upgrade's sphere runs");
    assert!(play.factories[f].build.is_none(), "the build is dropped");
    assert_eq!(play.free_minds(player), free, "and its mind freed");
    assert!(!play.start_factory(f, false), "and no other is taken");
}

/// Mission 03's transport round against the recording (docs/23, "A transport's round"). On the
/// Ore bar, its edge fitted a frame at a time, the recording's two unloadings run 304.9-325.0 s
/// and 395.6-415.7 s: 90.7 s from start to start, 70.6 s from the end of the first to the start
/// of the second. The engine's transport, walking as the walker is read, takes 90.9 and 70.4 on
/// this run, and the way its search draws moves a round by a few seconds. Its way between the
/// mine's loading place and the warehouse's unloading place, 380.3 m apart, runs through each
/// building's first exit, out of one hall way and into the other, at rest at both ends. Neither walk is
/// the 15.9 s the straight 380 m takes at its live top speed, and two such walks with the loading and
/// the unloading would make a round of 71.5 s.
#[test]
#[ignore = "needs the game install"]
fn mission_03s_transport_round_takes_the_recordings_time() {
    use parkan_sim::orders::{Order, TRANSPORT, Target};
    use parkan_world::construction::BUILDING_MINE;
    use parkan_world::places::{PLACE_LOADING, PLACE_UNLOADING};
    use parkan_world::transport::Leg;

    let (mut play, m) = mission_03_play();
    let player = play.player_clan;
    let transport = object_target(&play, &m, "tut3_t.dat");
    let storage = object_target(&play, &m, "sstore01.dat");
    let generator = object_target(&play, &m, "gener01.dat");
    play.units[generator].clan = Some(player);
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    // Shown at 40 s, the mine can be picked; it digs its 500 from its sphere's end at 41 s, long
    // before the transport, sent first to the warehouse with a load aboard, comes back for more.
    play_for(&mut play, 40.5, |_| {});
    let apart = play
        .place_of(mine, PLACE_LOADING)
        .unwrap()
        .truncate()
        .distance(play.place_of(storage, PLACE_UNLOADING).unwrap().truncate());
    assert!((apart - 380.3).abs() < 1.0, "the two places are {apart} m apart");
    play.economy.ore.insert(transport, (2000.0, 2000.0));
    let order = Order { code: TRANSPORT, parameter: -1, target: Target::NotDefined };
    let r = play.robots.iter().position(|(t, _)| *t == transport).unwrap();
    play.robots[r].1.order = Some(order);
    play.robots[r].1.behaviour.order(&order);

    // Each leg as it starts, and the way walked on each.
    let mut legs: Vec<(Leg, f64, f32)> = Vec::new();
    let mut last = play.battle.combat.targets[transport].position;
    let mut t = 0.0f64;
    while legs.iter().filter(|l| l.0 == Leg::Unloading).count() < 2 && t < 200.0 {
        play_for(&mut play, 1.0 / 60.0, |_| {});
        t += 1.0 / 60.0;
        let at = play.battle.combat.targets[transport].position;
        if let Some(l) = legs.last_mut() {
            l.2 += at.truncate().distance(last.truncate());
        }
        last = at;
        let leg = play.economy.rounds.get(&transport).map(|r| r.leg);
        if let Some(leg) = leg
            && legs.last().is_none_or(|l| l.0 != leg)
        {
            legs.push((leg, t, 0.0));
        }
    }
    eprintln!("{legs:?}");
    let at = |i: usize| legs[i].1;
    let first = legs.iter().position(|l| l.0 == Leg::Unloading).expect("it unloads");
    let kinds: Vec<Leg> = legs[first..].iter().map(|l| l.0).collect();
    assert_eq!(kinds, [Leg::Unloading, Leg::ToMine, Leg::Loading, Leg::ToStorage, Leg::Unloading]);
    let (round, back) = (at(first + 4) - at(first), at(first + 4) - at(first + 1));
    eprintln!("round {round:.2} s, {back:.2} s from the end of one unloading to the next");
    assert!((round - 90.7).abs() < 4.5, "the round takes {round} s against the recording's 90.7");
    assert!((back - 70.6).abs() < 4.5, "{back} s against the recording's 70.6");
    let top = play.robots[r].1.walker.limits.top_speed[1].abs();
    for walk in [first + 1, first + 3] {
        let (seconds, way) = (at(walk + 1) - at(walk), legs[walk].2);
        eprintln!("{:?}: {seconds:.2} s over {way:.1} m", legs[walk].0);
        assert!(way > apart + 15.0, "a way of {way} m, through both exits");
        assert!(seconds > f64::from(apart / top) + 5.0, "{seconds} s, not a straight walk at {top} m/s");
    }
}

/// Mission 03's transport at each building's first exit, against the recording re-timed against
/// the hall ways' own vertices on the satellite map (docs/23, "At each building's first exit").
/// The mine's hall way runs straight from its exit, vertex 4, by vertex 5 to the loading place 3, 11.6 and
/// 34.1 m: 2.2 and 6.6 of the map's pixels, where the recording's mark stands at the exit and one
/// pixel pair on. Both of the recording's approaches stand at the exit, 1.2 and 2.2 s, and take
/// 4.8 and 5.3 s from it to the place; the second, in the open, slows from 20 m/s over the last
/// 20 m before it in 2.3 s. The storage's two take 4.9 and 4.0 s from reaching its exit to its
/// place, 2.8 and 1.5 s of them standing at the exit. Between the two exits, from 10 m out of one
/// to 10 m short of the other, the recording's walks take 13.5 and 14.6 s, and a third 14.3 s with
/// a stand of about 1.5 s 20 to 22 m short of the storage's.
///
/// The map moves the mark 7.8 m a step, so the transport is at its exit here once it is
/// within 4 m of the vertex: the Wizard's samples a state step ahead bring it to rest about 3 m
/// short of the exit and take it over the vertex at speed (docs/24, "How the AI drives a
/// machine"). The place is where its task puts it to its loading or unloading, at its unit's first
/// full takt after its walker is done (docs/23, "At its place, until its task's takt").
#[test]
#[ignore = "needs the game install"]
fn mission_03s_transport_stands_at_each_first_exit_and_walks_the_hall_way_in_the_recordings_time() {
    use parkan_sim::orders::{Order, TRANSPORT, Target};
    use parkan_world::construction::BUILDING_MINE;
    use parkan_world::transport::Leg;

    let (mut play, m) = mission_03_play();
    let player = play.player_clan;
    let transport = object_target(&play, &m, "tut3_t.dat");
    let storage = object_target(&play, &m, "sstore01.dat");
    let generator = object_target(&play, &m, "gener01.dat");
    play.units[generator].clan = Some(player);
    let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let mine = play.create_building(player, BUILDING_MINE, at, 0.0, now).expect("the mine stands");
    play_for(&mut play, 40.5, |_| {});
    // The two first exits, the vertices flagged 1 on the ground: the mine's 4, the storage's 0.
    let exit = |play: &mut parkan_world::play::Play, t: usize, v: usize| {
        play.hall_way_points(t).and_then(|(_, p)| p[v]).expect("the exit").truncate()
    };
    let (mine_exit, store_exit) = (exit(&mut play, mine, 4), exit(&mut play, storage, 0));
    play.economy.ore.insert(transport, (2000.0, 2000.0));
    let order = Order { code: TRANSPORT, parameter: -1, target: Target::NotDefined };
    let r = play.robots.iter().position(|(t, _)| *t == transport).unwrap();
    play.robots[r].1.order = Some(order);
    play.robots[r].1.behaviour.order(&order);

    // For each approach: when it came within 20 m and 4 m of the exit, how long it was within
    // 4 m of it, and when the leg at the place began.
    #[derive(Default, Debug)]
    struct Approach {
        twenty: Option<f64>,
        at_exit: Option<f64>,
        near: f64,
        place: Option<f64>,
        /// The last time within 10 m of the exit the walk leaves by, and the first within 10 m of
        /// the one it comes in by: the way across the land between them.
        left: Option<f64>,
        ten: Option<f64>,
    }
    let (mut to_mine, mut to_store) = (Approach::default(), Approach::default());
    let mut t = 0.0f64;
    let mut unloads = 0;
    let mut leg0 = None;
    while unloads < 2 && t < 200.0 {
        play_for(&mut play, 1.0 / 60.0, |_| {});
        t += 1.0 / 60.0;
        let at = play.battle.combat.targets[transport].position.truncate();
        let leg = play.economy.rounds.get(&transport).map(|r| r.leg);
        if leg != leg0 {
            match leg {
                Some(Leg::Loading) if to_mine.at_exit.is_some() => to_mine.place = Some(t),
                Some(Leg::Unloading) => {
                    unloads += 1;
                    if unloads == 2 {
                        to_store.place = Some(t);
                    }
                }
                _ => {}
            }
            leg0 = leg;
        }
        let (approach, exit, out) = match leg {
            Some(Leg::ToMine) => (&mut to_mine, mine_exit, store_exit),
            Some(Leg::ToStorage) if unloads == 1 => (&mut to_store, store_exit, mine_exit),
            _ => continue,
        };
        if at.distance(out) < 10.0 {
            approach.left = Some(t);
        }
        let d = at.distance(exit);
        if d < 10.0 && approach.ten.is_none() {
            approach.ten = Some(t);
        }
        if d < 20.0 && approach.twenty.is_none() {
            approach.twenty = Some(t);
        }
        if d < 4.0 && approach.at_exit.is_none() {
            approach.at_exit = Some(t);
        }
        if d < 4.0 {
            approach.near += 1.0 / 60.0;
        }
    }
    eprintln!("to the mine {to_mine:?}\nto the storage {to_store:?}");
    for (name, a) in [("mine", &to_mine), ("storage", &to_store)] {
        let (twenty, exit, place) = (a.twenty.unwrap(), a.at_exit.unwrap(), a.place.unwrap());
        assert!(a.near >= 1.5, "{name}: {} s at its exit, where the recording stands 1.2 to 2.8 s", a.near);
        let hall = place - exit;
        assert!((3.5..6.5).contains(&hall), "{name}: {hall} s from its exit to its place against 4.0 to 5.3");
        let land = a.ten.unwrap() - a.left.unwrap();
        // Of 20 such walks at five frame rates 17 take 12.8 to 14.5 s, and three, held up or planned
        // again on the way, 15.8 to 17.6.
        assert!((12.0..18.0).contains(&land), "{name}: {land} s across the land against 13.5 to 14.6");
        if name == "mine" {
            let last = exit - twenty;
            assert!(
                (1.5..3.5).contains(&last),
                "the last 20 m before the mine's exit take {last} s against 2.3"
            );
        }
    }
}

/// An attack on a unit that stands in a building goes in after it (docs/31, "A target in a
/// building"): on C04 M02 the hero starts in his Small Bunker, and a small flyer of the enemy's sent
/// at him flies in by the bunker's hall way to where he stands. The clan's monster is of size class 4,
/// which the hall way's gates keep out: it turns its guns on the bunker and makes for a corner of its
/// contour. Nobody has a gun, so that all of them last.
#[test]
#[ignore = "needs the game install"]
fn an_attacker_follows_the_hero_into_his_bunker_and_one_too_big_for_it_fires_on_the_bunker() {
    use parkan_sim::behaviour::{FireMode, Task, Walk};
    use parkan_sim::orders::{self, Order, Target};

    let bunker = 0x8000_0001_u32 as i32;
    let sent = |id: i32, off: glam::Vec3| {
        let mut play = campaign_play(gamedir::C04_MISSION_02);
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let r = play.robots.iter().position(|(t, _)| play.units[*t].logical_id == id).expect("its unit");
        let hero = (play.hero_id, play.hero.walker.body.position);
        for (_, robot) in play.robots.iter_mut() {
            robot.behaviour.tasks = vec![Task::Shutdown];
        }
        for (_, tower) in play.emplacements.iter_mut() {
            tower.guns.clear();
        }
        let robot = &mut play.robots[r].1;
        robot.guns.clear();
        robot.walker.put(hero.1 + off);
        robot.trail.clear();
        robot.take_order(Order { code: orders::ATTACK, parameter: 0, target: Target::LogicId(hero.0) });
        (play, r, hero.1)
    };

    let (mut play, flyer, hero) = sent(2, glam::Vec3::new(90.0, 60.0, 25.0));
    assert_eq!(play.robots[flyer].1.size_class, 2);
    let there = (0..60 * 60).position(|_| {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        play.robots[flyer].1.walker.body.position.distance(hero) < 3.0
    });
    let (at, on) = (play.robots[flyer].1.walker.body.position, play.robots[flyer].1.trail.on);
    eprintln!("the flyer is with him after {:?} s, at {at}, on {on:?}", there.map(|n| n / 60));
    assert!(there.is_some(), "still at {at}");
    assert_eq!(on.map(|(b, _)| play.units[b].logical_id), Some(bunker), "by the bunker's own ways");

    let (mut play, monster, _) = sent(15, glam::Vec3::new(-120.0, 40.0, 40.0));
    assert_eq!(play.robots[monster].1.size_class, 4);
    let b = play.units.iter().position(|u| u.logical_id == bunker).unwrap();
    let contour = play.contour(b);
    let kept_out = (0..60 * 20).any(|_| {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        let robot = &play.robots[monster].1;
        robot.behaviour.fire == FireMode::Fixed(bunker)
            && matches!(robot.walk, Some(Walk::To(p, _)) if contour.contains(&p))
    });
    assert!(kept_out, "{:?} {:?}", play.robots[monster].1.behaviour.fire, play.robots[monster].1.walk);
}
