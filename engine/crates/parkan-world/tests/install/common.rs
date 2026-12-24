//! Fixtures the tests share: a mission opened from the install, and the moves made on it.

use parkan_formats::gamedir;

/// Mission 01's play with its progression, the hero standing still.
pub(crate) fn mission_01_play() -> (parkan_world::play::Play, parkan_formats::mission::Mission) {
    use parkan_formats::mission;
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    let mut play = Play::load(&game, &m).unwrap().expect("Mission 01 has a hero");
    play.load_progression(&game, &dir, &m).unwrap();
    (play, m)
}

/// Stand the hero `distance` from `target`'s placement, facing it, on the ground.
pub(crate) fn stand_facing(play: &mut parkan_world::play::Play, target: usize, distance: f32, around: f32) {
    assert!(play.stand_facing(target, distance, around), "somewhere level to stand");
    // The hero is taken with its sight 24.4° up (`World3D.dll:0x1000ee8e`, docs/30); a player
    // brings it down with the mouse, and these tests bring it down at once.
    let rig = &mut play.hero.robot.rig;
    if let Some(c) = rig.pitch {
        let level = rig.channels[c].initial;
        rig.values[c] = level;
        rig.aim[1] = if rig.upright { 1.0 - level } else { level };
    }
}

/// Stand a machine at `at`'s xy on the ground below it.
pub(crate) fn put(w: &mut parkan_sim::machine::Walker, ground: &parkan_sim::ground::Ground, at: glam::Vec3) {
    w.put(at);
    w.follow_ground(ground);
    w.from = (w.body.position, w.body.yaw);
}

/// Mission 01 with both neutral warbots captured and a radar takt later on the hero's
/// radar: the play, and the targets of `tut1_mf1`, `helic` and the hostile `tut1_e1`.
pub(crate) fn mission_01_wingmen() -> (parkan_world::play::Play, [usize; 3]) {
    mission_01_captured(false)
}

/// [`mission_01_wingmen`], a captured bot given Standby when `standby`.
pub(crate) fn mission_01_captured(standby: bool) -> (parkan_world::play::Play, [usize; 3]) {
    let (mut play, m) = mission_01_play();
    play.capture_standby = standby;
    let tick = 1000.0 / 60.0;
    let target_of = |path: &str| {
        let object = m.objects.iter().position(|o| o.path.to_ascii_lowercase().ends_with(path)).unwrap();
        play.battle.placed.iter().position(|p| p.object == object).unwrap()
    };
    let bots = [target_of("tut1_mf1.dat"), target_of("helic.dat"), target_of("tut1_e1.dat")];
    for bot in [bots[0], bots[1]] {
        stand_facing(&mut play, bot, 12.0, 3.5);
        play.tick(tick, [0.0; 2]);
        while play.targets.current != Some(bot) {
            play.targets.select_next();
        }
        assert!(play.enter());
    }
    for _ in 0..60 {
        play.tick(tick, [0.0; 2]);
    }
    (play, bots)
}

pub(crate) fn mission_02_play() -> (parkan_world::play::Play, parkan_formats::mission::Mission) {
    use parkan_formats::mission;
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_02).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.02").unwrap();
    let mut play = Play::load(&game, &m).unwrap().expect("Mission 02 has a hero");
    play.load_progression(&game, &dir, &m).unwrap();
    (play, m)
}

/// The centre of the level-0 bounding sphere of `node` of a target's part, in the world.
pub(crate) fn door_centre(
    play: &parkan_world::play::Play,
    target: usize,
    part_index: usize,
    node: usize,
) -> glam::Vec3 {
    let part = &play.battle.combat.targets[target].parts[part_index];
    let slot = &part.mesh.slots[usize::from(part.mesh.nodes[node].slot_index[0])];
    let [cx, cy, cz, _] = slot.sphere;
    let c = part.nodes[node].apply([cx, cy, cz].map(|v| f64::from(v * part.scale)));
    glam::Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32)
}

pub(crate) fn mission_03_play() -> (parkan_world::play::Play, parkan_formats::mission::Mission) {
    use parkan_formats::mission;
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_03).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.03").unwrap();
    let mut play = Play::load(&game, &m).unwrap().expect("Mission 03 has a hero");
    play.load_progression(&game, &dir, &m).unwrap();
    (play, m)
}

/// The target of the mission object whose path ends in `name`.
pub(crate) fn object_target(
    play: &parkan_world::play::Play,
    m: &parkan_formats::mission::Mission,
    name: &str,
) -> usize {
    play.battle
        .placed
        .iter()
        .position(|p| m.objects[p.object].path.to_ascii_lowercase().ends_with(name))
        .unwrap_or_else(|| panic!("no {name}"))
}

/// Play `seconds` at 60 ticks a second, calling `each` after every tick.
pub(crate) fn play_for(
    play: &mut parkan_world::play::Play,
    seconds: f32,
    mut each: impl FnMut(&mut parkan_world::play::Play),
) {
    for _ in 0..(seconds * 60.0) as usize {
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        each(play);
    }
}

/// Walk the hero along `route`, W held and turned toward each point in turn, for at most
/// `seconds`, W let go at the last point: the tick it reached the first point on the building's
/// floor (the first whose ground is a building's face), the tick it reached the last point, the
/// index of the point it was heading for, and the tick `done` first held.
pub(crate) fn walk_route(
    play: &mut parkan_world::play::Play,
    route: &[[f32; 2]],
    seconds: usize,
    done: impl Fn(&parkan_world::play::Play) -> bool,
) -> (Option<usize>, Option<usize>, usize, Option<usize>) {
    play.hero.key("SCAN_W", true);
    let (mut on_floor, mut arrived, mut finished, mut next) = (None, None, None, 0);
    for tick in 0..(60 * seconds) {
        let at = play.hero.walker.body.position;
        while next < route.len() && glam::Vec2::from_array(route[next]).distance(at.truncate()) < 1.2 {
            next += 1;
        }
        if on_floor.is_none() && play.hero.walker.ground.is_some_and(|g| g.solid.is_some()) {
            on_floor = Some(tick);
        }
        if next == route.len() {
            if arrived.is_none() {
                arrived = Some(tick);
                play.hero.key("SCAN_W", false);
            }
        } else {
            let to = glam::Vec2::from_array(route[next]) - at.truncate();
            play.hero.walker.body.yaw = (-to.x).atan2(to.y);
        }
        play.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        if done(play) {
            finished = Some(tick + 1);
            break;
        }
    }
    (on_floor, arrived, next, finished)
}

pub(crate) fn mission_04_play() -> (parkan_world::play::Play, parkan_formats::mission::Mission) {
    use parkan_formats::mission;
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_04).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.04").unwrap();
    let mut play = Play::load(&game, &m).unwrap().expect("Mission 04 has a hero");
    play.load_progression(&game, &dir, &m).unwrap();
    (play, m)
}

/// Unit `t`'s escape run to its end, as a player's first order finds it: one given over an escape
/// waits behind it (`Behavior.dll:0x10004546`). Mission 04's helicopter starts over an areal no
/// link leaves and is given one at once, and the recording's player orders it 86 s in.
pub(crate) fn play_out_escape(play: &mut parkan_world::play::Play, t: usize) {
    let escaping = |play: &parkan_world::play::Play| {
        matches!(play.machine(t).unwrap().behaviour.task(), parkan_sim::behaviour::Task::Leave { .. })
    };
    play_for(play, 0.1, |_| {});
    // Mission 04's helicopter is over the Small Generator's roof as its escape's 20 s run out, within
    // 12 cm of the seam of two of its nodes: on the one it is put on the hall way and is done in
    // about 45 s, on the other it is left in the air and takes 55 to 235 (docs/24, "A driven
    // machine's step").
    for _ in 0..240 {
        if !escaping(play) {
            return;
        }
        play_for(play, 1.0, |_| {});
    }
    panic!("still escaping after 240 s");
}

/// Enter, `CMD_ENTER_STATE`, from the view the player has.
pub(crate) fn press_enter(play: &mut parkan_world::play::Play) {
    let eye = play.eye();
    let view = parkan_world::play::View {
        eye: eye.position,
        look: eye.forward,
        view_proj: glam::Mat4::IDENTITY,
        shift: false,
    };
    play.command(parkan_formats::controls::CMD_ENTER_STATE, &view);
}

/// Mission 04 with its HQ targeted from 12 m and Enter pressed.
pub(crate) fn mission_04_aboard_the_hq() -> (parkan_world::play::Play, parkan_formats::mission::Mission, usize)
{
    let (mut play, m) = mission_04_play();
    let hq = object_target(&play, &m, "tut4_hq.dat");
    stand_facing(&mut play, hq, 12.0, 0.0);
    play.tick(1000.0 / 60.0, [0.0; 2]);
    for _ in 0..=play.targets.listed.len() {
        if play.targets.current == Some(hq) {
            break;
        }
        play.targets.select_next();
    }
    assert_eq!(play.targets.current, Some(hq), "the HQ is on the hero's list");
    press_enter(&mut play);
    (play, m, hq)
}

/// A frame of command mode's camera and a tick of play, `n` times.
pub(crate) fn command_frames(
    play: &mut parkan_world::play::Play,
    n: usize,
    mut each: impl FnMut(&parkan_world::play::Play),
) {
    for _ in 0..n {
        play.update_input();
        play.command_frame(play.hero.time_ms / 1000.0, parkan_world::command::Edges::default());
        play.tick(1000.0 / 60.0, [0.0; 2]);
        each(play);
    }
}

/// A campaign mission's progression on its own: its clans' scripts, its objects and its
/// messages, with no scene under it, so a test can run a whole mission's worth of takts.
pub(crate) fn campaign_progression(
    path: &str,
) -> (parkan_world::progress::Progression, parkan_formats::mission::Mission) {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    campaign_progression_at(path, parkan_world::settings::game_level(&game))
}

/// [`campaign_progression`] at game level `level`: 0 easy, 1 medium, 2 hard.
pub(crate) fn campaign_progression_at(
    path: &str,
    level: usize,
) -> (parkan_world::progress::Progression, parkan_formats::mission::Mission) {
    use parkan_formats::mission;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, path).unwrap();
    let name = path.rsplit('/').next().unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), name).unwrap();
    let hero = m.objects.iter().position(|o| parkan_world::hero::is_hero(&o.path)).expect("a hero");
    let p = parkan_world::progress::Progression::load(&game, &dir, &m, hero, level).unwrap();
    (p, m)
}

/// A campaign mission's play with its progression, the hero standing still.
pub(crate) fn campaign_play(path: &str) -> parkan_world::play::Play {
    campaign_play_at(path, None)
}

/// [`campaign_play`] at a game level of its own: 0 easy, 1 medium, 2 hard.
pub(crate) fn campaign_play_at(path: &str, level: Option<usize>) -> parkan_world::play::Play {
    use parkan_formats::mission;
    use parkan_world::play::Play;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, path).unwrap();
    let name = path.rsplit('/').next().unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), name).unwrap();
    let mut play = Play::load_at(&game, &m, level).unwrap().expect("a hero");
    play.load_progression(&game, &dir, &m).unwrap();
    play
}

/// The units the AI drives that stand while told to move, over `seconds` of play at 30 Hz with the
/// hero idle: commanded above 5 m/s at every sample of a 20 s window, and under 1 m from where the
/// window began. A unit at speed 0 is arriving; one with speed and no travel is held. A walker's
/// speed is taken across the ground, which is all of it its machine is asked for (`0x3030`,
/// docs/24, "A walking animal's points"): a guard sent to a point under a tree stands while its
/// leg climbs the 100 m the behaviour puts over the tree's top. An animal held in its stand anchor
/// for the whole window is no such unit ([`stands_in_its_stand`]). Each one once: its target, where
/// it was held, for how long at most in seconds, its task.
pub(crate) fn standing_units(
    play: &mut parkan_world::play::Play,
    seconds: f32,
) -> Vec<(usize, glam::Vec3, usize, String)> {
    use std::collections::{BTreeMap, VecDeque};
    const WINDOW: usize = 20;
    /// Where it stood, whether it was told to move, and in its stand anchor at what speed.
    type Sample = (glam::Vec3, bool, Option<f32>);
    let mut track: BTreeMap<usize, VecDeque<Sample>> = BTreeMap::new();
    let mut found: BTreeMap<usize, (glam::Vec3, usize, String)> = BTreeMap::new();
    for step in 0..(seconds * 30.0) as usize {
        play.tick(1000.0 / 30.0, [0.0; 2]);
        if step % 30 != 0 {
            continue;
        }
        for (t, r) in &play.robots {
            // A destroyed unit's walker is no longer run: it keeps its last figures.
            if !play.battle.combat.targets.get(*t).is_some_and(|x| x.alive) {
                track.remove(t);
                continue;
            }
            let asked = |v: glam::Vec3| if r.flyer { v.length() } else { v.truncate().length() };
            let commanded = r.walker.drive.is_some_and(|d| asked(d.velocity) > 5.0);
            let window = track.entry(*t).or_default();
            window.push_back((r.walker.body.position, commanded, stands_in_its_stand(play, *t, r)));
            if window.len() > WINDOW + 1 {
                window.pop_front();
            }
            if window.len() == WINDOW + 1 {
                let start = window[0].0;
                let in_its_stand = window.iter().all(|(_, _, s)| s.is_some())
                    && window.iter().any(|(_, _, s)| s.is_some_and(|v| v >= 6.0));
                if !in_its_stand && window.iter().all(|(p, c, _)| *c && p.distance(start) < 1.0) {
                    let e = found.entry(*t).or_insert((start, 0, String::new()));
                    e.1 += 1;
                    e.2 = format!("{:?}", r.behaviour.task());
                }
            }
        }
    }
    found.into_iter().map(|(t, (p, n, task))| (t, p, n + WINDOW, task)).collect()
}

/// The speed a walking animal in its stand anchor, state 0, or in one of its two turns on the spot,
/// 45 and 46, whose boxes hold no more, is told to go; `None` for any other unit or state. Told at
/// least the 6 m/s its walk anchors top out at written, as read no state takes it out: the planner
/// tries only the anchors whose boxes hold the velocity (`Control.dll:0x100051c0`), and of
/// `a_a_l1.ctl`'s only the run anchor 107 does, which no edge of the cost table reaches or leaves.
/// With the Wizard's samples a step ahead, a walk out of a stop passes 6 m/s before the stand's
/// 250 ms step comes round, and C02 M02's and C02 M03's tushkans stand so from their first walk
/// (docs/24, "A walking animal's points"), until a slower sample lets them go: so it is asked
/// second by second while the unit stands, not where the play has ended.
fn stands_in_its_stand(
    play: &parkan_world::play::Play,
    t: usize,
    r: &parkan_world::robot::Robot,
) -> Option<f32> {
    let animal = play.units[t].type_word & parkan_world::play::CLASS_ANIMAL != 0;
    let stand = animal && !r.flyer && matches!(r.walker.machine.current, 0 | 45 | 46);
    stand.then(|| r.walker.drive.map_or(0.0, |d| d.velocity.truncate().length()))
}

/// The places the walker's search gives robot target `t` from `from` to `goal` on the ground, none
/// where it refuses (`Play::walker_search`).
pub(crate) fn route(
    play: &mut parkan_world::play::Play,
    t: usize,
    from: glam::Vec3,
    goal: glam::Vec3,
) -> Vec<glam::Vec3> {
    let found = play.walker_search(t, from, goal).expect("a search runs").unwrap_or_default();
    found.into_iter().map(|p| p.position).collect()
}

/// The places it gives robot target `t` from `from` into building `b`, to the hall-way vertex
/// nearest `goal`, from the first of them on the building on.
pub(crate) fn way_in(
    play: &mut parkan_world::play::Play,
    t: usize,
    b: usize,
    from: glam::Vec3,
    goal: glam::Vec3,
) -> Vec<glam::Vec3> {
    let found = play.search_in(t, b, from, goal).expect("a search runs").expect("a way in");
    found.into_iter().skip_while(|p| p.on.is_none()).map(|p| p.position).collect()
}

/// The first place from `from` on along `step` that a walker may be sent to: a walkable areal, and
/// no hole in it, which the ground under every building is (docs/24, "A building is a static too").
pub(crate) fn clear_ground(
    play: &parkan_world::play::Play,
    from: glam::Vec3,
    step: glam::Vec3,
) -> glam::Vec3 {
    let graph = play.graph.as_ref().expect("an areal map");
    (0..200)
        .map(|k| from + step * k as f32)
        .find(|p| graph.usable(p.x, p.y) && !graph.in_footprint(p.x, p.y))
        .expect("clear ground that way")
}
