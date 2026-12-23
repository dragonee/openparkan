//! Saves on disk (docs/17, "The engine's own saves"): a mission saved, loaded over itself read
//! afresh, and both played on alike.

use std::path::PathBuf;

use ciborium::Value;
use parkan_formats::{gamedir, mission};
use parkan_sim::behaviour::Task;
use parkan_world::play::{Mode, Play};
use parkan_world::save::{self, Refused, Save};

use crate::common::play_for;

const TICK: f64 = 1000.0 / 60.0;
/// The ticks that make a minute here: all 3600 of one in a release, and five seconds' without its
/// optimisations, where a tick takes ten times as long. `cargo test --release` is the whole test.
const MINUTE: usize = if cfg!(debug_assertions) { 300 } else { 3600 };

/// The mission at `path` as the program loads it.
fn open(path: &str, level: Option<usize>) -> Play {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, path).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), path).unwrap();
    let mut play = Play::load_at(&game, &m, level).unwrap().expect("a hero");
    play.load_progression(&game, &dir, &m).unwrap();
    play.load_weather(&dir);
    play
}

/// A file of this test run's own.
fn file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("openparkan-{name}-{}.sav", std::process::id()))
}

/// The state's parts, each a tree.
fn tree(play: &Play) -> Vec<Value> {
    let state = save::state(play, &[]).unwrap();
    let mut rest = &state[..];
    let mut out = Vec::new();
    while !rest.is_empty() {
        out.push(ciborium::from_reader(&mut rest).unwrap());
    }
    out
}

/// Where two trees part, the first few places. A map's entries are in no order.
fn parts(a: &Value, b: &Value, at: &str, out: &mut Vec<String>) {
    const MOST: usize = 40;
    if out.len() >= MOST {
        return;
    }
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                out.push(format!("{at}: {} and {} of them", x.len(), y.len()));
            }
            for (i, (x, y)) in x.iter().zip(y).enumerate() {
                parts(x, y, &format!("{at}[{i}]"), out);
            }
        }
        (Value::Map(x), Value::Map(y)) => {
            for (key, x) in x {
                let name = key.as_text().map_or_else(|| format!("{key:?}"), str::to_owned);
                match y.iter().find(|(k, _)| k == key) {
                    Some((_, y)) => parts(x, y, &format!("{at}.{name}"), out),
                    None => out.push(format!("{at}.{name}: gone")),
                }
            }
            for (key, _) in y.iter().filter(|(key, _)| !x.iter().any(|(k, _)| k == key)) {
                out.push(format!("{at}.{key:?}: new"));
            }
        }
        (Value::Float(x), Value::Float(y)) if x.to_bits() == y.to_bits() => {}
        (Value::Float(_), Value::Float(_)) => out.push(format!("{at}: {a:?} and {b:?}")),
        _ if a == b => {}
        _ => out.push(format!("{at}: {} and {}", short(a), short(b))),
    }
}

fn short(v: &Value) -> String {
    format!("{v:?}").chars().take(80).collect()
}

/// Everything the two plays hold is the same, what a save leaves out among it.
#[track_caller]
fn same(a: &Play, b: &Play, when: &str) {
    let (x, y) = (tree(a), tree(b));
    let mut out = Vec::new();
    for (i, (x, y)) in x.iter().zip(&y).enumerate() {
        parts(x, y, ["named", "play", "ground", "said"][i], &mut out);
    }
    assert!(out.is_empty(), "{when}:\n{}", out.join("\n"));
    assert!(a.graph == b.graph, "{when}: the cut areals");
    let solids = |p: &Play| p.ground.solids.iter().map(|s| s.faces.len()).sum::<usize>();
    assert_eq!(solids(a), solids(b));
    assert!(a.ground.solids == b.ground.solids, "{when}: the faces in the world");
}

/// What a player does, the same for the same tick: walks about, turns, and fires now and then.
fn act(play: &mut Play, tick: usize) -> [f32; 2] {
    let holds: [(&str, usize, usize, usize); 6] = [
        ("SCAN_W", 400, 0, 260),
        ("SCAN_A", 900, 300, 340),
        ("SCAN_D", 900, 700, 730),
        ("SCAN_S", 1300, 1000, 1060),
        ("SCAN_LMOUSE", 240, 20, 90),
        ("SCAN_LSHIFT", 2000, 1500, 1540),
    ];
    for (scan, period, down, up) in holds {
        match tick % period {
            t if t == down => play.hero.key(scan, true),
            t if t == up => play.hero.key(scan, false),
            _ => {}
        }
    }
    [((tick / 90) % 5) as f32 - 2.0, ((tick / 130) % 3) as f32 - 1.0]
}

fn play_on(play: &mut Play, from: usize, ticks: usize) {
    for tick in from..from + ticks {
        let mouse = act(play, tick);
        play.update_input();
        play.tick(TICK, mouse);
        play.cues.clear();
        play.says.clear();
    }
}

/// What a load changes on purpose, as the game's does, done to the play that goes on unsaved: every
/// clan's SuperAI is built anew, its list and its count of the buildings it has had starting again
/// from what stands, its planner keeping only what the save's AI state raises again (docs/15, "After
/// a load the counts start again from what stands").
fn loaded_as_the_game_loads(play: &mut Play) {
    if let Some(p) = play.progression.as_mut() {
        p.built_anew();
    }
}

/// `play`, of the mission at `path`, saved to a file and loaded from it over that mission read
/// afresh, is what it was; and after each of `minutes` more, the two are still one.
#[track_caller]
fn round_trip(mut play: Play, path: &str, from: usize, minutes: usize, name: &str) -> Play {
    let at = file(name);
    let started = std::time::Instant::now();
    save::write(&at, &play, &[], path, name).unwrap();
    let wrote = started.elapsed();
    let saved = Save::read(&at).unwrap();
    assert_eq!((saved.head.name.as_str(), saved.head.mission.as_str()), (name, path));
    let fresh = open(path, saved.head.level);
    let started = std::time::Instant::now();
    let (mut loaded, _) = saved.lay_over(fresh).unwrap();
    eprintln!(
        "{name}: {} KB, {wrote:.0?} to write, {:.0?} to lay over",
        std::fs::metadata(&at).unwrap().len() / 1024,
        started.elapsed()
    );
    std::fs::remove_file(&at).unwrap();
    play.cues.clear();
    play.says.clear();
    loaded_as_the_game_loads(&mut play);
    same(&play, &loaded, "as loaded");
    for minute in 0..minutes {
        for p in [&mut play, &mut loaded] {
            play_on(p, from + minute * MINUTE, MINUTE);
        }
        same(&play, &loaded, &format!("{} minutes on", minute + 1));
    }
    play
}

#[test]
#[ignore = "needs the game install"]
fn a_mission_just_begun_is_loaded_as_it_was() {
    let mut play = open(gamedir::MISSION_01, None);
    play_on(&mut play, 0, 120);
    round_trip(play, gamedir::MISSION_01, 120, 1, "begun");
}

/// Play until `when` holds, for at most `seconds`: the ticks played.
fn until(play: &mut Play, seconds: usize, when: impl Fn(&Play) -> bool) -> usize {
    for tick in 0..seconds * 60 {
        if when(play) {
            return tick;
        }
        play_on(play, tick, 1);
    }
    panic!("never, in {seconds} s");
}

const EASY: Option<usize> = Some(0);

/// C03 Mission 02: the enemies' factories have made units and one is being made, four clans'
/// scripts run, arachnids graze, and the hero's rounds are in the air.
#[test]
#[ignore = "needs the game install"]
fn c03_m02_is_loaded_with_units_made_and_rounds_in_the_air() {
    let mut play = open(gamedir::C03_MISSION_02, EASY);
    let units = play.units.len();
    let ticks = until(&mut play, 400, |p| p.units.len() >= units + 4 && !p.battle.combat.rounds.is_empty());
    let play = round_trip(play, gamedir::C03_MISSION_02, ticks, 4, "c03m02");
    assert!(play.units.len() > units + 4, "and more are made after it");
}

/// The target whose `.dat` ends in `name`.
fn named(play: &Play, name: &str) -> usize {
    let ends = |u: &parkan_world::play::Unit| u.path.to_ascii_lowercase().ends_with(name);
    play.units.iter().position(ends).unwrap_or_else(|| panic!("no {name}"))
}

/// Its first part's root, or that of part `p`, shot away.
fn wreck(play: &mut Play, t: usize, p: usize, node: usize) {
    // A blast about the target's own centre, whose hit offers the node to the knock-off: a node
    // destroyed by no hit is not knocked off (docs/26, "How a knocked-off part flies").
    let target = &mut play.battle.combat.targets[t];
    let blow = parkan_sim::damage::Blow { at: target.centre.to_array(), along: None, damage: 1.0e9 };
    target.parts[p].life.as_mut().expect("it takes damage").strike(node, 1.0e9, blow);
}

/// C02 Mission 04, wrecked: a light tower without its turret and rebuilding it, another building a
/// burnt out shell, a unit just dead with its parts in flight, and one burning.
#[test]
#[ignore = "needs the game install"]
fn c02_m04_is_loaded_with_buildings_destroyed_and_parts_in_flight() {
    let mut play = open(gamedir::C02_MISSION_04, EASY);
    play_on(&mut play, 0, 360);
    let tower = named(&play, "mtow02.dat");
    let (turret, socket) = play.machine(tower).and_then(|r| r.turret_life()).expect("a turret");
    wreck(&mut play, tower, turret, socket);
    play.economy.site_mut(tower).unwrap().repairing = true;
    let buildings: Vec<usize> = (0..play.units.len())
        .filter(|&t| t != tower && play.units[t].kind == mission::KIND_BUILDING)
        .filter(|&t| play.battle.combat.targets[t].parts.iter().any(|p| p.life.is_some()))
        .collect();
    wreck(&mut play, buildings[0], 0, 0);
    let robots: Vec<usize> = play.robots.iter().map(|(t, _)| *t).collect();
    wreck(&mut play, robots[0], 0, 0);
    let burning = play.battle.combat.targets[robots[1]].parts[0].life.as_mut().unwrap();
    let most = burning.nodes[0].life * 0.9;
    burning.lose(0, most);
    // Nodes off a machine that lives fly; one that dies takes its own with it where it stands.
    for (n, &t) in robots[2..8].iter().enumerate() {
        wreck(&mut play, t, 0, 2 + n);
    }
    let ticks = until(&mut play, 2, |p| !p.flights.is_empty() && !p.deaths.is_empty());
    assert!(play.shells.contains(&buildings[0]), "a shell");
    round_trip(play, gamedir::C02_MISSION_04, ticks, 4, "c02m04");
}

/// C03 M02's neutral large bot captured and boarded, and flown on a little: the play and the bot.
fn boarded_c03_m02() -> (Play, usize) {
    let mut play = open(gamedir::C03_MISSION_02, EASY);
    let bot = named(&play, "32_l_pl.dat");
    assert!(play.stand_facing(bot, 12.0, 0.0));
    play.tick(TICK, [0.0; 2]);
    while play.targets.current != Some(bot) {
        play.targets.select_next();
    }
    for _ in 0..2 {
        crate::common::press_enter(&mut play);
        play_on(&mut play, 0, 30);
    }
    assert_eq!((play.mode(), play.units[bot].clan), (Mode::Driving(bot), Some(play.player_clan)));
    play.key("SCAN_W", true);
    play_on(&mut play, 400, 200);
    (play, bot)
}

/// A bot captured and boarded, and the hero saved at its controls: what a save holds is the play as
/// it stood; what a load makes of the interface is [`Save::resume`]'s.
#[test]
#[ignore = "needs the game install"]
fn c03_m02_is_loaded_with_a_captured_bot_boarded() {
    let (play, _) = boarded_c03_m02();
    round_trip(play, gamedir::C03_MISSION_02, 600, 3, "boarded");
}

/// The one thing the game's save keeps of the interface is the bot the hero boarded from foot, the
/// stack's first mode-1 record by its logical id (`iron3d.dll:0x10063130`), and its load boards it
/// again (`0x10063260`, `0x100a357a`; docs/17, "Loading"). So a save made aboard, here from the game
/// menu over the cockpit, loads aboard: mode 1 with the bot, the menu gone, the bot taken at the
/// level a record made afresh starts at and selected alone with its voice, and the hero's place the
/// bot's less its node sphere in y.
#[test]
#[ignore = "needs the game install"]
fn a_save_made_aboard_a_bot_loads_aboard_it() {
    use parkan_world::progress::Say;

    let path = gamedir::C03_MISSION_02;
    let (mut play, bot) = boarded_c03_m02();
    assert!(play.game_menu());
    assert_eq!(play.modes, [Mode::OnFoot, Mode::Driving(bot), Mode::GameMenu]);
    let at = file("aboard");
    save::write(&at, &play, &[], path, "aboard").unwrap();
    let (loaded, _) = Save::read(&at).unwrap().resume(open(path, EASY)).unwrap();
    std::fs::remove_file(&at).unwrap();
    assert_eq!(loaded.modes, [Mode::OnFoot, Mode::Driving(bot)], "aboard, the menu gone");
    assert_eq!((loaded.aboard(), loaded.driven_target()), (Some(bot), Some(bot)));
    assert_eq!(loaded.auto_driver(), 0);
    assert_eq!(loaded.commander.units, [bot], "the bot selected alone");
    assert!(loaded.says.iter().any(|s| matches!(s, Say::Voice(_))), "with its voice");
    let (_, robot) = loaded.robots.iter().find(|(t, _)| *t == bot).unwrap();
    let lowered = robot.walker.body.position - glam::Vec3::new(0.0, robot.bound.1, 0.0);
    assert_eq!(loaded.hero_place(), lowered);
    assert!(loaded.hero_away(), "the hero out of the world");
}

/// Mission 03's builder putting a mine up, saved while its sign shows, while its sphere clears the
/// ground and after it stands: a building half made, its footing not yet cut, a controller on its
/// way through its codes. The factory builds and the transport carries as it goes on.
#[test]
#[ignore = "needs the game install"]
fn mission_03_is_loaded_with_a_mine_going_up() {
    use parkan_world::construction::BUILDING_MINE;
    for (seconds, name) in [(2, "sign"), (37, "dome"), (60, "standing")] {
        let mut play = open(gamedir::MISSION_03, None);
        let (builder, plant) = (named(&play, "tut3_b.dat"), named(&play, "lplant01.dat"));
        play.units[plant].clan = Some(play.player_clan);
        let lode = glam::Vec3::new(1026.1, 942.7, 0.0);
        let at = lode.with_z(play.ground.below(lode.x, lode.y, 1.0e5).unwrap().point.z);
        assert!(play.order_build(builder, BUILDING_MINE, at, 0.3));
        let targets = play.units.len();
        until(&mut play, 90, |p| p.units.len() > targets);
        play_on(&mut play, 0, seconds * 60);
        assert_eq!(play.placed(targets), seconds >= 40, "{name}");
        round_trip(play, gamedir::MISSION_03, seconds * 60, 3, name);
    }
}

/// C03 Mission 01's builder half way through upgrading the factory, past its swap.
#[test]
#[ignore = "needs the game install"]
fn c03_m01_is_loaded_with_a_factory_being_upgraded() {
    let mut play = open(gamedir::C03_MISSION_01, None);
    let neutral = |p: &Play, word: u32, kind: u32| {
        let is = |u: &parkan_world::play::Unit| u.kind == kind && u.type_word == word && u.clan == Some(2);
        p.units.iter().position(is).unwrap()
    };
    let factory = neutral(&play, 0x8000_0010, mission::KIND_BUILDING);
    let builder = neutral(&play, 0x0100_4000, mission::KIND_UNIT);
    for t in [factory, builder] {
        play.units[t].clan = Some(play.player_clan);
    }
    play.commander.units = vec![builder];
    assert!(play.hq_command(19).is_some(), "Upgrade Factory");
    let upgrades = |p: &Play| !p.construction.upgrades.is_empty();
    assert!(matches!(play.machine(builder).unwrap().behaviour.task(), Task::Upgrade { .. }));
    until(&mut play, 120, upgrades);
    play_on(&mut play, 0, 600);
    round_trip(play, gamedir::C03_MISSION_01, 600, 3, "upgrade");
}

/// Mission 04's research centre taken by its pod and at work.
#[test]
#[ignore = "needs the game install"]
fn mission_04_is_loaded_with_research_under_way() {
    let mut play = open(gamedir::MISSION_04, None);
    let centre = named(&play, "einst01.dat");
    assert!(play.stand_on_pod(centre));
    play_on(&mut play, 100, 360);
    assert_eq!(play.units[centre].clan, Some(play.player_clan));
    let row = play.research_rows()[0];
    assert!(play.order_research(row));
    play_on(&mut play, 100, 60);
    assert!(play.research.centres.iter().any(|c| c.task.is_some()), "its research runs");
    round_trip(play, gamedir::MISSION_04, 160, 3, "research");
}

/// Every mission there is, a minute and a half in, and a minute on.
fn sweep(missions: &[&str]) {
    for path in missions {
        let mut play = open(path, EASY);
        play_on(&mut play, 0, MINUTE * 3 / 2);
        round_trip(play, path, MINUTE * 3 / 2, 1, &path.replace('/', "_"));
    }
}

#[test]
#[ignore = "needs the game install"]
fn every_mission_of_campaigns_0_and_1_is_loaded_as_it_was() {
    let of = |c: u32| (1..=4).map(move |m| format!("MISSIONS/CAMPAIGN/CAMPAIGN.{c:02}/Mission.{m:02}"));
    let all: Vec<String> = of(0).chain(of(1)).filter(|p| !p.ends_with("CAMPAIGN.01/Mission.01")).collect();
    sweep(&all.iter().map(String::as_str).collect::<Vec<_>>());
}

#[test]
#[ignore = "needs the game install"]
fn every_mission_of_campaigns_2_and_3_is_loaded_as_it_was() {
    let of = |c: u32| (1..=4).map(move |m| format!("MISSIONS/CAMPAIGN/CAMPAIGN.{c:02}/Mission.{m:02}"));
    let all: Vec<String> = of(2).chain(of(3)).collect();
    sweep(&all.iter().map(String::as_str).collect::<Vec<_>>());
}

#[test]
#[ignore = "needs the game install"]
fn every_mission_of_campaigns_4_and_5_and_the_single_ones_is_loaded_as_it_was() {
    sweep(&[
        "MISSIONS/CAMPAIGN/CAMPAIGN.04/Mission.01",
        "MISSIONS/CAMPAIGN/CAMPAIGN.04/Mission.02",
        "MISSIONS/CAMPAIGN/CAMPAIGN.05/Mission.01",
        "MISSIONS/CAMPAIGN/CAMPAIGN.05/Mission.02",
        "MISSIONS/Single.01",
        "MISSIONS/Single.02",
    ]);
}

/// A file that is no save of this version, or not the one that was written, is refused with a
/// reason and nothing is played from it; and a save that cannot be written leaves the last.
#[test]
#[ignore = "needs the game install"]
fn what_is_no_whole_save_of_this_version_and_install_is_refused() {
    let path = gamedir::C03_MISSION_02;
    let mut play = open(path, EASY);
    play_on(&mut play, 0, 60);
    let at = file("refused");
    let read = |bytes: &[u8]| {
        std::fs::write(&at, bytes).unwrap();
        Save::read(&at).map(|_| ())
    };
    assert!(matches!(Save::read(&at), Err(Refused::Unread(_))), "no file");
    save::write(&at, &play, &[], path, "whole").unwrap();
    let whole = std::fs::read(&at).unwrap();
    assert_eq!(read(&whole), Ok(()));
    assert_eq!(save::peek(&at).unwrap().name, "whole");
    // Cut short anywhere, or with any byte turned.
    for at in [0, 5, 11, 14, 40, 200, whole.len() / 2, whole.len() - 1] {
        assert_eq!(read(&whole[..at]), Err(Refused::Damaged), "cut at {at}");
    }
    for at in (16..whole.len()).step_by(whole.len() / 97) {
        let mut turned = whole.clone();
        turned[at] ^= 0x10;
        assert_eq!(read(&turned), Err(Refused::Damaged), "turned at {at}");
    }
    let mut other = whole.clone();
    other[8] = save::VERSION as u8 + 1;
    assert_eq!(read(&other), Err(Refused::Version(save::VERSION + 1)));
    assert_eq!(read(b"SLOT\x01\x00rest of the game's"), Err(Refused::Games));
    assert_eq!(read(b"a picture of a tank"), Err(Refused::NotASave));
    // Whole, and laid over another mission than its own.
    read(&whole).unwrap();
    let mut save = Save::read(&at).unwrap();
    save.head.mission = gamedir::C03_MISSION_01.to_owned();
    assert_eq!(save.lay_over(open(gamedir::C03_MISSION_01, EASY)).err(), Some(Refused::Install));
    // A folder stands where the new file would be put together: the last save is not touched.
    let beside = at.with_extension("new");
    std::fs::create_dir(&beside).unwrap();
    assert!(save::write(&at, &play, &[], path, "after").is_err());
    assert_eq!(save::peek(&at).unwrap().name, "whole");
    std::fs::remove_dir(&beside).unwrap();
    save::write(&at, &play, &[], path, "after").unwrap();
    assert_eq!(save::peek(&at).unwrap().name, "after");
    assert!(!beside.exists());
    std::fs::remove_file(&at).unwrap();
}

/// The comparison the others rest on sees what parts two plays.
#[test]
#[ignore = "needs the game install"]
#[should_panic(expected = "play.walk_seed")]
fn the_comparison_sees_one_number_that_differs() {
    let mut play = open(gamedir::MISSION_01, None);
    let mut other = play.clone();
    play_on(&mut play, 0, 10);
    play_on(&mut other, 0, 10);
    other.walk_seed ^= 1;
    same(&play, &other, "one number turned");
}

/// The save does not hold the interface's mode stack: one made in the bunker's command view
/// loads with the hero on foot in the bunker, as the let's play's Part 6 has it at 13:57 and
/// 26:16. And a load does not ask whether the mission is over, where a save does.
#[test]
#[ignore = "needs the game install"]
fn a_save_made_in_command_mode_loads_on_foot_and_loads_over_the_outcome() {
    let path = gamedir::C03_MISSION_02;
    let mut play = open(path, EASY);
    let bunker = named(&play, "sbunk02.dat");
    assert!(play.stand_on_pod(bunker));
    play_for(&mut play, 8.0, |_| {});
    assert_eq!(play.mode(), Mode::Command(bunker), "the pod opened command mode");
    assert!(play.may_save(), "a command view does not refuse it");
    let at = file("command");
    save::write(&at, &play, &[], path, "command").unwrap();
    let room = play.hero.walker.body.position;
    play.progression.as_mut().unwrap().progress.outcome = Some(false);
    assert!(!play.may_save(), "the state word is no longer 4");
    let (loaded, _) = Save::read(&at).unwrap().resume(open(path, EASY)).unwrap();
    assert_eq!(loaded.mode(), Mode::OnFoot, "back on foot");
    assert_eq!(loaded.hero.walker.body.position, room, "in the bunker's pod room");
    assert_eq!(loaded.progression.as_ref().unwrap().progress.outcome, None, "and the mission is on");
    std::fs::remove_file(&at).unwrap();
}

/// The training campaign is not saved: its launch mode forbids it (`+0xe6`).
#[test]
#[ignore = "needs the game install"]
fn the_training_campaign_takes_no_save() {
    let mut play = open(gamedir::MISSION_03, None);
    assert!(play.training);
    play_on(&mut play, 0, 120);
    assert!(!play.may_save());
}

/// The bar for a save on disk: this process saves, another loads the file and plays on, and both
/// come to the same. No hash is seeded alike in the two.
#[test]
#[ignore = "needs the game install"]
fn a_save_is_played_on_in_another_process_as_in_this() {
    let path = gamedir::C03_MISSION_02;
    let mut play = open(path, EASY);
    play_on(&mut play, 0, MINUTE * 5 / 2);
    let (at, end) = (file("there"), file("back"));
    save::write(&at, &play, &[], path, "there").unwrap();
    let other = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "saves::the_other_process"])
        .env(THERE, &at)
        .env(BACK, &end)
        .output()
        .unwrap();
    assert!(other.status.success(), "{}", String::from_utf8_lossy(&other.stdout));
    loaded_as_the_game_loads(&mut play);
    play_on(&mut play, MINUTE * 5 / 2, MINUTE * 2);
    let (there, _) = Save::read(&end).unwrap().lay_over(open(path, EASY)).unwrap();
    loaded_as_the_game_loads(&mut play);
    same(&play, &there, "two minutes on, there and here");
    std::fs::remove_file(&at).unwrap();
    std::fs::remove_file(&end).unwrap();
}

const THERE: &str = "OPENPARKAN_TEST_SAVE";
const BACK: &str = "OPENPARKAN_TEST_SAVE_AFTER";

/// The other process of the test above; on its own it does nothing.
#[test]
#[ignore = "needs the game install"]
fn the_other_process() {
    let (Some(at), Some(end)) = (std::env::var_os(THERE), std::env::var_os(BACK)) else { return };
    let save = Save::read(at.as_ref()).unwrap();
    let (mut play, _) = save.lay_over(open(&save.head.mission, save.head.level)).unwrap();
    play_on(&mut play, MINUTE * 5 / 2, MINUTE * 2);
    save::write(end.as_ref(), &play, &[], &save.head.mission, "back").unwrap();
}

/// A load forgets what a clan lost, as the game's does: its SuperAI is built anew and the buildings
/// standing filed with it again. Single.01's enemy, placed with a mine, never asks for another while
/// the mission plays on (`campaign::a_clan_that_once_held_a_mine_never_asks_for_another`); loaded
/// from a save made after its mine was lost, it does (docs/15, "After a load the counts start again
/// from what stands").
#[test]
#[ignore = "needs the game install"]
fn single_01s_enemy_asks_for_a_mine_again_once_a_save_made_after_losing_its_own_is_loaded() {
    const MINE: u32 = 0x8000_0004;
    let path = "MISSIONS/Single.01";
    let mut play = open(path, EASY);
    let p = play.progression.as_mut().unwrap();
    let mine = p.progress.buildings.iter().find(|b| b.clan == 1 && b.type_word == MINE).unwrap().id;
    p.progress.destroyed(mine);
    p.progress.walk(1);
    assert_eq!((p.progress.count_type(1, MINE), p.progress.filed(1, MINE)), (0, 1));
    let at = file("lost-mine");
    save::write(&at, &play, &[], path, "lost-mine").unwrap();
    let (mut loaded, _) = Save::read(&at).unwrap().lay_over(open(path, EASY)).unwrap();
    std::fs::remove_file(&at).unwrap();
    let p = loaded.progression.as_mut().unwrap();
    assert_eq!(p.progress.filed(1, MINE), 0, "the count starts again from what stands");
    let wanted = |p: &parkan_world::progress::Progression| {
        p.planner_of(1).unwrap().standing().any(|(_, q)| q.name == "PBM_MINE_NEEDED")
    };
    assert!(!wanted(p));
    let mut now = 0.0;
    p.swept.clear();
    while !p.swept.contains(&1) {
        now += 100.0;
        p.tick(now, |_| None);
    }
    assert!(wanted(p), "and the enemy asks for a mine");
}

/// A load builds every clan's SuperAI anew, and the save's AI state raises again only the
/// problems of `Fort_Captured`'s `PBM_BUILDING_INF_CAPTURE` (`ai.dll:0x10002400`). Single.01's
/// enemy, its first takt run, has its wants standing and a builder on one; loaded, it has none and
/// no unit is on a problem, its base radius is what its buildings standing give, and its takt runs
/// on the first tick and wants them again (docs/15, "After a load the counts start again from what
/// stands").
#[test]
#[ignore = "needs the game install"]
fn a_load_builds_the_enemys_superai_anew_and_its_takt_runs_at_once() {
    let path = "MISSIONS/Single.01";
    let mut play = open(path, EASY);
    play.tick(TICK, [0.0; 2]);
    let p = play.progression.as_ref().unwrap();
    let planner = p.planner_of(1).unwrap();
    let wants = planner.standing().count();
    assert!(wants > 0 && !planner.on.is_empty(), "{wants} wants, {} units on them", planner.on.len());
    let radius = planner.radius;
    let at = file("anew");
    save::write(&at, &play, &[], path, "anew").unwrap();
    let (mut loaded, _) = Save::read(&at).unwrap().lay_over(open(path, EASY)).unwrap();
    std::fs::remove_file(&at).unwrap();
    let p = loaded.progression.as_ref().unwrap();
    let planner = p.planner_of(1).unwrap();
    assert_eq!((planner.standing().count(), planner.on.len()), (0, 0));
    assert_eq!(planner.radius, radius, "taken afresh, and nothing was lost");
    loaded.tick(TICK, [0.0; 2]);
    let planner = loaded.progression.as_ref().unwrap().planner_of(1).unwrap();
    assert!(planner.standing().count() > 0, "its takt runs on the first tick and wants them again");
}
