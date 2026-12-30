//! The command-mode pick on the player's own path: the cursor's ray, what stops it and what
//! it takes, and what the Guard row's pick gives (docs/42).

use crate::common::{
    campaign_play_at, command_frames, mission_03_play, mission_04_aboard_the_hq, object_target, play_for,
    press_enter,
};
use parkan_sim::behaviour::Task;
use parkan_sim::orders::{self, Target};
use parkan_world::pick::{Aim, GUARD_CLICK_RADIUS, GUARD_PICK_RADIUS, PickMode, cursor_state};
use parkan_world::play::{Mode, Play};

/// Mission 03 with the hero on the bunker's pod until the pod opens its command view.
fn mission_03_command_view() -> (Play, parkan_formats::mission::Mission, usize) {
    let (mut play, m) = mission_03_play();
    let bunker = object_target(&play, &m, "sbunk01.dat");
    assert!(play.stand_on_pod(bunker), "the bunker has a pod");
    for _ in 0..(20 * 60) {
        if play.mode() == Mode::Command(bunker) {
            break;
        }
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    assert_eq!(play.mode(), Mode::Command(bunker), "the pod opens the bunker's command view");
    command_frames(&mut play, 1, |_| {});
    (play, m, bunker)
}

/// The command camera's ray at `p`.
fn at(play: &Play, p: glam::Vec3) -> Aim {
    let eye = play.eye().position;
    Aim::Ray { eye, direction: (p - eye).normalize() }
}

/// The robot of target `t`'s order.
fn order_of(play: &Play, t: usize) -> Option<orders::Order> {
    play.robots.iter().find(|(rt, _)| *rt == t).and_then(|(_, r)| r.order)
}

/// The hero on foot in a bunker's command view keeps its parent, so the world's object pick
/// takes it like any unit (`0x100361f6`): the player's own, kind 7 and the `PICK` cursor. A
/// click on it selects nothing and turns no page, since selecting refuses a hero
/// (`0x1007d0d4`); the Guard row's pick takes it, and its patrol has radius 300.
#[test]
#[ignore = "needs the game install"]
fn in_the_bunkers_command_view_the_cursor_takes_the_hero_on_its_pod_and_guard_patrols_300_about_it() {
    let (mut play, m, _) = mission_03_command_view();
    let builder = object_target(&play, &m, "tut3_b.dat");
    let hero = play.battle.combat.hero_index();
    let centre = play.battle.combat.hero.as_ref().unwrap().centre;
    let pick = play.pick(at(&play, centre));
    assert_eq!((pick.kind, pick.object), (7, Some(hero)), "{pick:?}");
    assert_eq!(cursor_state(pick.kind), 2, "PICK");
    // The click lets the bunker go and selects nothing.
    assert!(!play.selected.is_empty(), "the pod selected its bunker");
    assert_eq!(play.click_world(pick), None, "no page");
    assert!(play.selected.is_empty() && play.selected_units().is_empty());
    // The same on the satellite map, where the hero's record stands.
    let place = play.hero_place();
    let pick = play.pick(Aim::Map([place.x, place.y]));
    assert_eq!((pick.kind, pick.object), (7, Some(hero)), "{pick:?}");

    // The builder selected and Guard opened: the hero is a unit to guard, kind 9, GUARD.
    play.select_unit_alone(builder);
    let Some(parkan_sim::hq::Act::Guard) = play.hq_command(6) else { panic!("the Guard row") };
    play.open_pick(parkan_sim::hq::Act::Guard);
    assert_eq!(play.commander.pick_mode, PickMode::Guard);
    let pick = play.pick(at(&play, centre));
    assert_eq!((pick.kind, pick.object), (9, Some(hero)), "{pick:?}");
    assert_eq!(cursor_state(pick.kind), 5, "GUARD");
    play.click_world(pick);
    assert_eq!(play.commander.pick_mode, PickMode::Free);
    let order = order_of(&play, builder).expect("the builder is given the guard");
    assert_eq!(
        (order.code, order.parameter, order.target),
        (orders::PATROL, GUARD_PICK_RADIUS, Target::LogicId(play.hero_id))
    );
}

/// The ray through window pixel `cursor` of a `size` window, from the command camera as it
/// stands.
fn ray_through(play: &Play, cursor: [f32; 2], size: [f32; 2]) -> Aim {
    let eye = play.eye();
    let right = eye.forward.cross(eye.up);
    let f = size[0] / 2.0 / (eye.fov_x / 2.0).tan();
    let (a, b) = ((cursor[0] - size[0] / 2.0) / f, (size[1] / 2.0 - cursor[1]) / f);
    Aim::Ray { eye: eye.position, direction: (eye.forward + right * a + eye.up * b).normalize() }
}

/// The recording's `PLACE` over the Small Bunker's roof at 190.5 s. The object pick takes the
/// agent's own sphere, its six parts' header spheres joined: 52.58 about a centre 4.41 over the
/// placement. It passes over an object whose sphere holds the eye (`0x100362d8`). The command
/// camera fitted to the eight corners of the roof's two signs in that frame stands at
/// (1259.89, 816.21, 136.09), yaw 2.623, tilt 0.140, 51.39 from that centre, so the ray under
/// the cursor, at (648, 552) of the 960 × 720 frame, takes nothing though it passes within
/// 0.7 of the radius, and the builder may go where it meets the roof: kind 1, `PLACE`. Ten
/// higher, the eye outside, the same ray takes the bunker: kind 10, `GUARD`.
#[test]
#[ignore = "needs the game install"]
fn over_the_bunkers_roof_from_the_cameras_floor_the_eye_is_inside_its_sphere_and_the_cursor_is_place() {
    let (mut play, m, bunker) = mission_03_command_view();
    let builder = object_target(&play, &m, "tut3_b.dat");
    let (centre, radius) = play.battle.combat.targets[bunker].agent_sphere;
    assert!(
        centre.distance(glam::Vec3::new(1260.924, 813.890, 84.764)) < 0.01 && (radius - 52.575).abs() < 0.01,
        "the bunker's own sphere: {centre} {radius}"
    );
    play.select_unit_alone(builder);
    play.command.position = glam::Vec3::new(1259.892, 816.207, 136.089);
    play.command.yaw = 2.623;
    play.command.tilt = 0.140;
    let (cursor, size) = ([648.0, 552.0], [960.0, 720.0]);
    let eye = play.eye().position;
    assert!(eye.distance(centre) < radius, "the eye inside: {}", eye.distance(centre));
    let pick = play.pick(ray_through(&play, cursor, size));
    assert_eq!((pick.kind, pick.object), (1, None), "{pick:?}");
    assert_eq!(cursor_state(pick.kind), 3, "PLACE");
    let point = pick.point.expect("the roof");
    assert!(point.truncate().distance(centre.truncate()) < 15.0, "on the bunker, by its turret: {point}");

    play.command.position.z += 10.0;
    assert!(play.eye().position.distance(centre) > radius);
    let pick = play.pick(ray_through(&play, cursor, size));
    assert_eq!((pick.kind, pick.object), (10, Some(bunker)), "{pick:?}");
    assert_eq!(cursor_state(pick.kind), 5, "GUARD");
}

/// Aboard a bot the hero's object has no parent, and the pick passes it over: in Mission 04's
/// HQ command view, entered from aboard the HQ, a ray through where the hero rides takes no
/// hero (`0x100637fa`).
#[test]
#[ignore = "needs the game install"]
fn aboard_the_hq_in_its_command_view_the_cursor_passes_the_hero_over() {
    let (mut play, _, hq) = mission_04_aboard_the_hq();
    command_frames(&mut play, 60, |_| {});
    press_enter(&mut play);
    assert_eq!(play.mode(), Mode::HqCommand(hq));
    command_frames(&mut play, 1, |_| {});
    let hero = play.battle.combat.hero_index();
    let centre = play.battle.combat.hero.as_ref().unwrap().centre;
    let pick = play.pick(at(&play, centre));
    assert_ne!(pick.object, Some(hero), "{pick:?}");
}

/// The cursor's ray asks the world for the landscape and the buildings only (`0x10035e82`,
/// class mask `0xa`): through a unit it points at the ground beyond, and a building's shell
/// stops it. The Guard row's pick wants a unit or a place: a building answers kind 9 and the
/// click leaves the pick open; a place closes it with a patrol of radius 300. A guard clicked
/// on an own building outside it has radius 100.
#[test]
#[ignore = "needs the game install"]
fn the_cursors_ray_passes_a_unit_to_the_ground_stops_on_a_building_and_guard_takes_no_building() {
    let (mut play, m, _) = mission_03_command_view();
    let builder = object_target(&play, &m, "tut3_b.dat");
    let transport = object_target(&play, &m, "tut3_t.dat");
    let plant = object_target(&play, &m, "lplant01.dat");
    let eye = play.eye().position;
    // Through the builder's centre: the point lies beyond it, on the ground.
    let unit = play.battle.combat.targets[builder].centre;
    let direction = (unit - eye).normalize();
    let point = play.cursor_point(eye, direction).expect("the ground under the ray");
    assert!(point.distance(eye) > unit.distance(eye) + 1.0, "beyond the builder: {point} {unit}");
    let ground = play.ground.below(point.x, point.y, point.z + 1.0).unwrap().point;
    assert!((ground.z - point.z).abs() < 0.5, "on the ground: {point} over {ground}");
    // Through the plant's centre: its shell stops the ray short of the centre, above the ground.
    let building = play.battle.combat.targets[plant].centre;
    let point = play.cursor_point(eye, (building - eye).normalize()).expect("the plant");
    assert!(point.distance(eye) < building.distance(eye), "on its shell: {point} {building}");
    let under = play.ground.below(point.x, point.y, point.z + 1.0).map_or(f32::MIN, |h| h.point.z);
    assert!(point.z > under + 1.0, "above the ground: {point}, ground {under}");

    // Guard opened for the builder: over the plant the cursor is GUARD, and a click does nothing.
    play.select_unit_alone(builder);
    play.open_pick(parkan_sim::hq::Act::Guard);
    let pick = play.pick(at(&play, building));
    assert_eq!((pick.kind, pick.object), (9, Some(plant)), "{pick:?}");
    play.click_world(pick);
    assert_eq!(play.commander.pick_mode, PickMode::Guard, "the pick stays open");
    assert!(play.commander.pending.is_some());
    // A place beside the builder closes it: a patrol of radius 300 there.
    let beside = play.battle.combat.targets[builder].position + glam::Vec3::new(30.0, 0.0, 0.0);
    let pick = play.pick(at(&play, beside));
    assert_eq!((pick.kind, pick.object), (8, None), "{pick:?}");
    play.click_world(pick);
    assert_eq!(play.commander.pick_mode, PickMode::Free);
    let order = order_of(&play, builder).expect("the guard");
    assert_eq!(
        (order.code, order.parameter, order.target),
        (orders::PATROL, GUARD_PICK_RADIUS, Target::Place(pick.point.unwrap().to_array()))
    );

    // Outside the pick, the transport selected, a click on the plant guards it: radius 100.
    play.select_unit_alone(transport);
    let pick = play.pick(at(&play, building));
    assert_eq!((pick.kind, pick.object), (10, Some(plant)), "{pick:?}");
    play.click_world(pick);
    let order = order_of(&play, transport).expect("the guard");
    assert_eq!(
        (order.code, order.parameter, order.target),
        (orders::PATROL, GUARD_CLICK_RADIUS, Target::LogicId(play.units[plant].logical_id))
    );
}

/// Opening a pick empties the pending unit's point list (`0x1007bac4`), so the Guard pick's
/// place is the one clicked; and the click sets its flags on the units selected at the click.
/// A band during the pick, started on a building so its first click does nothing, can leave
/// the pending unit out: the click then orders nobody and the pick is dropped.
#[test]
#[ignore = "needs the game install"]
fn a_band_during_the_guard_pick_that_leaves_its_unit_out_drops_it_with_no_order() {
    let (mut play, m, _) = mission_03_command_view();
    let builder = object_target(&play, &m, "tut3_b.dat");
    let transport = object_target(&play, &m, "tut3_t.dat");
    let plant = object_target(&play, &m, "lplant01.dat");
    play.select_unit_alone(builder);
    play.open_pick(parkan_sim::hq::Act::Guard);
    let before = (order_of(&play, builder), order_of(&play, transport));
    // The band's first click, on the plant, leaves the pick open.
    let building = play.battle.combat.targets[plant].centre;
    let pick = play.pick(at(&play, building));
    assert_eq!(pick.kind, 9, "{pick:?}");
    play.click_world(pick);
    assert_eq!(play.commander.pick_mode, PickMode::Guard);
    // The band, over the map, takes the transport alone.
    let t = play.battle.combat.targets[transport].position;
    play.band_select([[t.x - 5.0, t.y - 5.0], [t.x + 5.0, t.y + 5.0]], parkan_world::pick::BandSpace::Map);
    assert_eq!(play.selected_units(), vec![transport]);
    assert_eq!(play.commander.pick_mode, PickMode::Guard, "the band writes no pick mode");
    // A place closes the mode, and nobody is ordered: the pending builder's flags stay clear.
    let beside = t + glam::Vec3::new(30.0, 0.0, 0.0);
    let pick = play.pick(at(&play, beside));
    assert_eq!((pick.kind, pick.object), (8, None), "{pick:?}");
    play.click_world(pick);
    assert_eq!(play.commander.pick_mode, PickMode::Free);
    assert!(play.commander.pending.is_none(), "the pick is dropped");
    assert_eq!((order_of(&play, builder), order_of(&play, transport)), before);
    // The place joined the list of the one selected, which no order of its own empties: the map
    // goes on drawing it as that unit's route.
    assert_eq!(parkan_world::cockpit::map::route(&play, transport), [pick.point.unwrap()]);
    assert!(parkan_world::cockpit::map::route(&play, builder).is_empty());
}

/// The command view's camera is made under the level's `+0xae0`, the landscape
/// (`iron3d.dll:0x10036db1`-`0x10036dcc`, `0x100a2327`), and no building counts a camera inside
/// but one whose parent answers class 4, a unit (`Terrain.dll:0x10058ff6`): the bunker the view
/// stands over is drawn as from outside, from wherever the eye is, with the cockpit's camera
/// the one that sees its rooms (docs/24, "A building is drawn cell by cell through its portals").
#[test]
#[ignore = "needs the game install"]
fn the_bunkers_command_view_draws_the_bunker_as_from_outside_and_the_hero_on_its_pod_does_not() {
    let (mut play, _, bunker) = mission_03_command_view();
    assert!(!play.camera_on_a_unit(), "the command camera hangs on the landscape");
    let hero = play.hero.walker.body.position;
    let room = |unit_camera: bool| play.drawn_cells(bunker, hero, 1.3, unit_camera).expect("cells").remove(0);
    let (view, cockpit) = (room(false), room(true));
    assert!(view[0], "node 0's walk, from outside");
    assert_ne!(view, cockpit, "the hero's own eye stands in a room");
    assert!(play.roll_back() && play.mode() == Mode::OnFoot);
    assert!(play.camera_on_a_unit(), "the hero's own camera hangs on the hero");
}

/// Search minerals on Single.02 ("The third party (3 clans)"), whose player's builder starts by
/// the base at (782, 557): of the map's three lodes not yet found the nearest is the base's own at
/// (1293, 513), and the other two lie at the enemies'. The search walks to it, marks it found
/// within 10 of it, says so and ends (`Behavior.dll:0x100306f0`, `0x10030535`; docs/31, "Search
/// minerals"), and a mine may then stand there, which wants a found lode.
///
/// It was taken for a capture of a type no building is of: the builder roamed the map, or made off
/// from the hostiles it knew, and came by the enemies' bases, and found nothing.
#[test]
#[ignore = "needs the game install"]
fn search_minerals_sends_single_02s_builder_to_the_lode_by_its_own_base_and_finds_it() {
    const SEARCH_MINERALS: u8 = 9;
    const MINE: u32 = 0x8000_0004;
    let mut play = campaign_play_at("MISSIONS/Single.02", Some(0));
    play.tick(1000.0 / 30.0, [0.0; 2]);
    let builder = play.own_units_within(parkan_world::selection::BUILDERS)[0];
    let lode = 1;
    let at = play.commander.lodes[lode].position.truncate();
    assert_eq!((at.round(), play.commander.lodes[lode].found), (glam::Vec2::new(1293.0, 513.0), false));
    let ground = play.ground.below(at.x, at.y, 1.0e5).unwrap().point;
    assert!(!play.placement_valid(Some(builder), MINE, ground, 0.0), "no mine on a lode not found");
    play.select_unit_alone(builder);
    assert!(play.hq_rows().contains(&SEARCH_MINERALS), "{:?}", play.hq_rows());
    assert!(play.hq_command(SEARCH_MINERALS).is_some());
    play.says.clear();
    let from = play.battle.combat.targets[builder].position.truncate();
    let (mut farthest, mut said) = (0.0f32, Vec::new());
    for step in 0..(30 * 180) {
        play.tick(1000.0 / 30.0, [0.0; 2]);
        said.append(&mut play.says);
        let here = play.battle.combat.targets[builder].position.truncate();
        farthest = farthest.max(here.distance(at));
        if step % 300 == 0 {
            println!("{:4} s at {here:.0}, {:.0} from the lode", step / 30, here.distance(at));
        }
        if play.commander.lodes[lode].found {
            break;
        }
    }
    let here = play.battle.combat.targets[builder].position.truncate();
    assert!(play.commander.lodes[lode].found, "never found: at {here}, {} from it", here.distance(at));
    assert!(here.distance(at) <= 10.0, "{here}");
    // *"Minerals found..."* from System, and the voice for the unit's size, each once.
    use parkan_world::progress::{Say, Sender};
    let lines = said.iter().filter(|s| matches!(s, Say::Text(Sender::System, t) if t == "Minerals found..."));
    assert_eq!(lines.count(), 1, "{said:?}");
    let suffix = orders::voice_suffix(play.record_class(builder));
    let voice = play.progression.as_ref().unwrap().sound(&format!("VOICE_MINE_FOUND{suffix}"));
    let voice = Say::Voice(voice.expect("its voice"));
    assert_eq!(said.iter().filter(|s| **s == voice).count(), 1, "{said:?}");
    let robot = &play.robots.iter().find(|(t, _)| *t == builder).unwrap().1;
    assert_eq!(robot.behaviour.orders_held(), 0, "the search is over");
    assert!(play.placement_valid(Some(builder), MINE, ground, 0.0), "a mine may stand there now");
    assert!(farthest <= from.distance(at) + 100.0, "it went {farthest} from the lode on its way");
}

/// A lode nobody has found shows no plume, which would give away from the start what Search
/// minerals is there to find; found, its plume comes up on it. Single.02 is the one single-player
/// mission with lodes to find: three of its four.
#[test]
#[ignore = "needs the game install"]
fn a_lode_shows_its_plume_only_once_it_is_found() {
    let mut play = campaign_play_at("MISSIONS/Single.02", Some(0));
    let plumes = |play: &mut Play| -> Vec<bool> {
        let owner = parkan_world::fx::Owner::Lode;
        (0..play.commander.lodes.len()).map(|i| play.fx.owned(owner(i)).next().is_some()).collect()
    };
    play_for(&mut play, 1.0, |_| {});
    let found: Vec<bool> = play.commander.lodes.iter().map(|l| l.found).collect();
    assert_eq!(found, [true, false, false, false]);
    assert_eq!(plumes(&mut play), found, "a plume on each lode found and on no other");
    play.commander.lodes[1].found = true;
    play_for(&mut play, 0.1, |_| {});
    assert_eq!(plumes(&mut play), [true, true, false, false], "the second found, its plume is up");
}

/// Row `row` clicked for the builder `unit` alone, and the ghost put down on the first good site
/// going out from `about`, as the player does it. Whether the builder takes the order.
fn build_by_row(play: &mut Play, unit: usize, row: u8, about: glam::Vec3) -> bool {
    use parkan_world::pick::Aim;
    play.select_unit_alone(unit);
    assert!(play.hq_rows().contains(&row), "row {row} is offered: {:?}", play.hq_rows());
    let act = play.hq_command(row).unwrap();
    play.open_pick(act);
    let rings = (0..60)
        .flat_map(|r| (0..16).map(move |a| (r as f32 * 20.0, a as f32 * std::f32::consts::TAU / 16.0)));
    for (r, a) in rings {
        let eye = glam::Vec3::new(about.x + r * a.cos(), about.y + r * a.sin(), 500.0);
        play.update_ghost(Aim::Ray { eye, direction: -glam::Vec3::Z });
        if play.commander.ghost.as_ref().is_some_and(|g| g.placed && g.valid) {
            return play.commit_placement();
        }
    }
    panic!("no site for row {row} about {about}");
}

const ROW_MINE: u8 = 10;
const ROW_WAREHOUSE: u8 = 11;
const ROW_FACTORY: u8 = 12;

/// Single.02 with the lode by the player's base found, its builder and that lode's place.
fn single_02_with_its_lode_found() -> (Play, usize, glam::Vec3) {
    let mut play = campaign_play_at("MISSIONS/Single.02", Some(0));
    play.commander.lodes[1].found = true;
    play_for(&mut play, 0.1, |_| {});
    let builder = play.own_units_within(parkan_world::selection::BUILDERS)[0];
    let lode = play.commander.lodes[1].position;
    (play, builder, lode)
}

/// The player's building of `type_word`, once there is one, within `seconds`.
fn made_within(play: &mut Play, type_word: u32, seconds: f32) -> Option<usize> {
    let mine = |play: &Play| {
        (0..play.units.len())
            .find(|&t| play.units[t].clan == Some(play.player_clan) && play.units[t].type_word == type_word)
    };
    for _ in 0..(seconds * 2.0) as usize {
        if let Some(t) = mine(play) {
            return Some(t);
        }
        play_for(play, 0.5, |_| {});
    }
    mine(play)
}

/// A builder pays for a building out of its own ore, and holding under 100 it goes to its clan's
/// nearest mine or storage for the next one's whole cost first (docs/32, "Building a building").
/// Single.02's starts with 200, so its first building leaves it owing and every one after takes a
/// trip. It never went: it walked from site to site and ran its ore thousands below zero.
#[test]
#[ignore = "needs the game install"]
fn single_02s_builder_goes_to_the_mine_for_each_buildings_ore_after_its_first() {
    use parkan_world::places::PLACE_LOADING;
    let (mut play, builder, lode) = single_02_with_its_lode_found();
    assert_eq!(play.economy.held(builder), 200.0);

    // The first, the mine, it goes straight to, and is left owing.
    assert!(build_by_row(&mut play, builder, ROW_MINE, lode));
    let mine = made_within(&mut play, 0x8000_0004, 120.0).expect("the mine is put up");
    assert_eq!(play.economy.held(builder), 200.0 - 540.0);

    // An order given as it gets out of the mine's sphere waits until it is out
    // (`Behavior.dll:0x10004546`): the kill 35 s in finds it gone. The mine has dug nothing by
    // then, so there is no ore to be had, and the order comes to nothing.
    play_for(&mut play, 6.0, |_| {});
    let near = play.battle.combat.targets[builder].position;
    assert!(build_by_row(&mut play, builder, ROW_WAREHOUSE, near), "it takes the order");
    let tasks = |play: &Play| play.machine(builder).unwrap().behaviour.tasks.clone();
    assert!(matches!(tasks(&play)[..], [Task::Build { .. }, Task::Leave { .. }]), "{:?}", tasks(&play));
    play_for(&mut play, 54.0, |_| {});
    assert!(play.battle.combat.targets[builder].alive, "it got out");
    assert_eq!(made_within(&mut play, 0x8000_0008, 0.0), None, "nothing to build it of");
    assert_eq!(tasks(&play), [Task::Stop]);
    play.select_unit_alone(builder);
    assert!(play.hq_rows().contains(&ROW_WAREHOUSE), "its row is back");
    assert!(play.can_take(builder), "its Manual, Gunner and Automatic buttons are lit after it has built");
    assert!(!play.building_itself(mine) && play.economy.held(mine) > 150.0, "{}", play.economy.held(mine));
    let loading = play.place_of(mine, PLACE_LOADING).unwrap().truncate();
    // By the bunker, 400 from the mine.
    let base = play.battle.combat.targets[0].position;
    assert_eq!(play.units[0].type_word, 0x8001_0000);
    for (row, type_word, cost) in [(ROW_WAREHOUSE, 0x8000_0008, 670.0), (ROW_FACTORY, 0x8000_0010, 770.0)] {
        assert!(build_by_row(&mut play, builder, row, base));
        let (mut nearest, mut most) = (f32::MAX, f32::MIN);
        let mut made = None;
        for _ in 0..(180 * 2) {
            play_for(&mut play, 0.5, |p| {
                let at = p.battle.combat.targets[builder].position.truncate();
                nearest = nearest.min(at.distance(loading));
                most = most.max(p.economy.held(builder));
            });
            made = made_within(&mut play, type_word, 0.0);
            if made.is_some() {
                break;
            }
        }
        assert!(made.is_some(), "row {row} is put up within 3 minutes");
        assert!(nearest < 15.0, "row {row}: it came no nearer the mine's loading place than {nearest}");
        // The loading place gives a builder on it a little of its own accord besides (docs/23).
        assert!((cost..cost + 10.0).contains(&most), "row {row}: it loads the {cost} it costs: {most}");
        let left = play.economy.held(builder);
        assert!((0.0..10.0).contains(&left), "row {row}: and spends it: {left}");
    }
}

/// One builder never has two buildings going up. Nothing in the game counts them (docs/32, "One
/// building at a time"): an order given as it gets out of a site waits for the end of that, which
/// comes no sooner than the sphere has cleared its ground. With ore for all three aboard, and each
/// order given as it got out of the one before, the engine had more than one going up at once.
#[test]
#[ignore = "needs the game install"]
fn single_02s_builder_with_ore_for_three_buildings_puts_them_up_one_after_another() {
    let (mut play, builder, _) = single_02_with_its_lode_found();
    play.economy.add_ore(builder, 2000.0);
    let near = play.battle.combat.targets[builder].position;
    let own = |play: &Play, word: u32| {
        (0..play.units.len())
            .filter(|&t| play.units[t].clan == Some(play.player_clan))
            .find(|&t| play.units[t].type_word == word)
    };
    let sites = [(ROW_WAREHOUSE, 0x8000_0008), (ROW_FACTORY, 0x8000_0010), (ROW_MINE, 0x8000_0004)];
    let lode = play.commander.lodes[1].position;
    let mut most = 0;
    for second in 0..300 {
        let going_up =
            sites.iter().filter_map(|&(_, w)| own(&play, w)).filter(|&t| play.building_itself(t)).count();
        most = most.max(going_up);
        play.select_unit_alone(builder);
        // The next once it is getting out of the one it has just put up.
        let tasks = &play.machine(builder).unwrap().behaviour.tasks;
        let leaving = matches!(tasks.last(), Some(Task::Leave { .. }));
        let free = !tasks.iter().any(|t| matches!(t, Task::Build { .. })) && (leaving || going_up == 0);
        let next = sites
            .iter()
            .filter(|_| free)
            .find(|&&(row, w)| own(&play, w).is_none() && play.hq_rows().contains(&row));
        if let Some(&(row, _)) = next {
            build_by_row(&mut play, builder, row, if row == ROW_MINE { lode } else { near });
        }
        if sites.iter().all(|&(_, w)| own(&play, w).is_some_and(|t| !play.building_itself(t))) {
            assert_eq!(most, 1, "at once, by {second} s");
            assert!(play.battle.combat.targets[builder].alive);
            return;
        }
        play_for(&mut play, 1.0, |_| {});
    }
    panic!("not all three stand in 300 s: {:?}", sites.map(|(_, w)| own(&play, w)));
}

/// A building is its clan's from the moment it is made, 40 s before it stands, and its Build row
/// goes with it (`iron3d.dll:0x100729a0` reads a record's clan and Type and nothing else). The row
/// stayed until the building was done, and one builder had three warehouses going up at once.
#[test]
#[ignore = "needs the game install"]
fn a_building_going_up_is_owned_and_no_second_of_its_kind_is_offered() {
    let (mut play, builder, _) = single_02_with_its_lode_found();
    let near = play.battle.combat.targets[builder].position;
    assert!(build_by_row(&mut play, builder, ROW_WAREHOUSE, near));
    assert!(!play.hq_rows().contains(&ROW_WAREHOUSE), "a builder is on its way to one");
    let store = made_within(&mut play, 0x8000_0008, 60.0).expect("it is put up");
    let mut seconds = 0;
    while play.building_itself(store) {
        play.select_unit_alone(builder);
        assert!(!play.hq_rows().contains(&ROW_WAREHOUSE), "{seconds} s into it: {:?}", play.hq_rows());
        play_for(&mut play, 1.0, |_| {});
        seconds += 1;
    }
    assert!((40..=43).contains(&seconds), "{seconds} s in all");
}

/// The builder's Build rows ask for its beam's node to have life left (`iron3d.dll:0x10076da0`), and
/// so does the build under way, each takt (`Behavior.dll:0x10029420`).
#[test]
#[ignore = "needs the game install"]
fn mission_03s_builder_is_offered_no_building_once_its_beam_is_shot_off() {
    let (mut play, m, _) = mission_03_command_view();
    let builder = object_target(&play, &m, "tut3_b.dat");
    play.select_unit_alone(builder);
    let builds = |rows: Vec<u8>| rows.iter().filter(|r| (10..=16).contains(*r)).count();
    assert!(play.beam_whole(builder));
    assert!(builds(play.hq_rows()) > 0, "{:?}", play.hq_rows());
    let (part, node) = play.machine(builder).unwrap().beam.expect("a class-30 component");
    let life = play.battle.combat.targets[builder].parts[part].life.as_mut().unwrap();
    life.lose(node, life.nodes[node].max);
    assert!(play.battle.combat.targets[builder].alive && !play.beam_whole(builder));
    assert_eq!(builds(play.hq_rows()), 0, "{:?}", play.hq_rows());
}

/// A building works by its efficiency part's life (`Control.dll:0x10021d00`): Mission 03's Large
/// Factory, whose KPD is 5, works at 2.5 with half of it gone.
#[test]
#[ignore = "needs the game install"]
fn mission_03s_factory_works_at_half_its_pace_with_half_its_efficiency_part_gone() {
    let (mut play, m) = mission_03_play();
    let plant = object_target(&play, &m, "lplant01.dat");
    play.units[plant].clan = Some(play.player_clan);
    play_for(&mut play, 1.0, |_| {});
    let f = play.factories.iter().position(|f| f.target == plant).unwrap();
    let whole = play.factories[f].kpd();
    let node = play.economy.site(plant).unwrap().efficiency_node.expect("on a node");
    let life = play.battle.combat.targets[plant].parts[0].life.as_mut().unwrap();
    let most = life.nodes[node].max;
    life.lose(node, most / 2.0);
    let left = life.nodes[node].life / most;
    assert!((left - 0.5).abs() < 0.02, "{left}");
    play.tick(1000.0 / 60.0, [0.0; 2]);
    let (site, now) = (play.economy.site(plant).unwrap(), play.factories[f].kpd());
    assert!((now / whole - left).abs() < 0.02, "{now} of {whole}");
    assert_eq!(site.kpd(), now);
}

/// A command view marks the building selected and one under the cursor, as it does units
/// (`iron3d.dll:0x10034900`), but none the clan does not see, and none that is going up.
#[test]
#[ignore = "needs the game install"]
fn mission_03s_command_view_marks_the_factory_selected_or_pointed_at_and_no_building_unseen() {
    use parkan_world::cockpit::map::known_to_player;
    use parkan_world::cockpit::markers::marked;

    let (mut play, m, bunker) = mission_03_command_view();
    let plant = object_target(&play, &m, "lplant01.dat");
    let builder = object_target(&play, &m, "tut3_b.dat");
    let known = known_to_player(&play);
    assert!(known[plant] && known[bunker]);
    play.select_unit_alone(builder);
    assert_eq!(marked(&play, None, &known), [builder]);
    assert_eq!(marked(&play, Some(plant), &known), [builder, plant], "under the cursor");
    play.select_building(plant);
    assert_eq!(marked(&play, None, &known), [plant], "selected");
    assert_eq!(marked(&play, Some(plant), &known), [plant], "once");
    let mut unseen = known;
    unseen[plant] = false;
    assert!(marked(&play, Some(plant), &unseen).is_empty());
}

/// A builder that has loaded at a mine turned a sixth round, bound for a site past it, goes there.
///
/// The way out leads round the mine's far side. The game walks round the corners of the ground's
/// piece first (`Behavior.dll:0x10041a00`), from the nearest the way that is the shorter by its
/// own sum, which there is back west, to the piece's far corner; out of the turn at it the builder
/// comes more than 10 m late to its next point and plans again, from the same place (docs/24,
/// "Dropping the points a unit has passed"). So it went to and fro before the mine for minutes, as a
/// player saw it do, on 15 of 16 draws of the walks' random over four sites. A walk planned again
/// near where it was before goes round no corners.
#[test]
#[ignore = "needs the game install"]
fn single_02s_builder_leaves_a_turned_mine_for_its_next_site_and_does_not_go_to_and_fro_before_it() {
    // Two draws of the walks' random on which it was still going to and fro after 200 s.
    for seed in [2, 3] {
        let (mut play, builder, lode) = single_02_with_its_lode_found();
        play.select_unit_alone(builder);
        let act = play.hq_command(ROW_MINE).unwrap();
        play.open_pick(act);
        let down = Aim::Ray { eye: lode.with_z(500.0), direction: -glam::Vec3::Z };
        play.update_ghost(down);
        play.commander.ghost.as_mut().expect("a ghost").yaw = std::f32::consts::FRAC_PI_3;
        play.update_ghost(down);
        assert!(play.commit_placement(), "the mine, turned");
        let mine = made_within(&mut play, 0x8000_0004, 120.0).expect("the mine is put up");
        play_for(&mut play, 60.0, |_| {});
        assert!(!play.building_itself(mine));
        let held = play.economy.held(builder);
        play.economy.take_ore(builder, held);
        play.economy.add_ore(mine, 1000.0);
        play.walk_seed = seed;
        assert!(build_by_row(&mut play, builder, ROW_WAREHOUSE, glam::Vec3::new(1479.0, 881.0, 0.0)));
        let store = made_within(&mut play, 0x8000_0008, 200.0);
        let at = play.battle.combat.targets[builder].position;
        assert!(store.is_some(), "seed {seed}: no warehouse in 200 s, and the builder is at {at}");
    }
}
