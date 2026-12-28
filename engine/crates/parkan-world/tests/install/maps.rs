//! The satellite maps' marks and the research page, against the install and the recording of
//! Mission 04 (docs/35, "The marks"; docs/41, "The research page, 4").

use glam::{Mat4, Vec3};
use parkan_formats::gamedir;
use parkan_world::cockpit::map::{self, known_to_player, map_point};
use parkan_world::cockpit::{Cockpit, Drawn, designer, research};
use parkan_world::hud::{Pages, Space};
use parkan_world::play::{Mode, Play};
use parkan_world::text::GameFont;

use super::common::{mission_03_play, mission_04_play, object_target, play_for, play_out_escape};

const SPACE: Space = Space { width: 640.0, height: 480.0, stretch: false };

/// A cockpit for `play`, and a frame of it with the cursor at a layout point of 640 × 480.
struct Screen {
    cockpit: Cockpit,
    fonts: [GameFont; 2],
}

impl Screen {
    fn open(play: &Play) -> Screen {
        let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let pages = Pages::open(&game).unwrap();
        let cockpit = Cockpit::open(&game, &pages, play).unwrap();
        let fonts = ["GAME_FONT", "MENU_FONT"].map(|n| GameFont::ui(&game, n).unwrap());
        Screen { cockpit, fonts }
    }

    fn frame(&mut self, play: &mut Play, cursor: Option<[f32; 2]>) -> Drawn {
        self.cockpit.commander.cursor = cursor;
        let now = play.hero.time_ms;
        self.cockpit.update(play, now);
        self.cockpit.draw(play, SPACE, &self.fonts[0], &self.fonts[1], Mat4::IDENTITY)
    }
}

/// The boxes, in pixels, of the quads `drawn` has in `colour`, in their order.
fn quads(drawn: &Drawn, colour: u32) -> Vec<[f32; 4]> {
    let c = parkan_world::cockpit::argb(colour);
    let close = |v: [f32; 4]| v.iter().zip(&c).all(|(a, b)| (a - b).abs() < 1e-4);
    drawn
        .batches
        .iter()
        .flat_map(|b| b.vertices.chunks(6))
        .filter(|q| q.len() == 6 && q.iter().all(|v| v.page.is_none() && close(v.colour)))
        .map(|q| {
            let at = |k: usize| q.iter().map(move |v| v.position[k]);
            [
                at(0).fold(f32::MAX, f32::min),
                at(1).fold(f32::MAX, f32::min),
                at(0).fold(f32::MIN, f32::max),
                at(1).fold(f32::MIN, f32::max),
            ]
        })
        .collect()
}

/// Mission 04 with the research centre the player's and its pod's screen up.
fn on_the_research_screen() -> (Play, usize) {
    let (mut play, m) = mission_04_play();
    let centre = object_target(&play, &m, "einst01.dat");
    play.units[centre].clan = Some(play.player_clan);
    play.modes.push(Mode::Factory(centre));
    (play, centre)
}

/// The box's contents stand 5 inside its frame (`iron3d.dll:0x10088d98`), and the preview's
/// camera stands off the part's node sphere. At 304.3 s of the recording, 1.74 s after the
/// screen came up, the Large Battle Turret is seen from behind over x 256.0-332.7, its top at y
/// 69.3, of a video's frame divided by 1.5. About the sphere round its drawn vertices it stood a
/// quarter larger. (Its foot is dark on the dark pod's floor in the frame.)
#[test]
#[ignore = "needs the game install"]
fn the_research_boxs_turret_stands_where_and_as_large_as_the_recordings() {
    let (mut play, _) = on_the_research_screen();
    let mut screen = Screen::open(&play);
    let first = screen.frame(&mut play, None);
    assert_eq!(first.previews.len(), 1);
    assert_eq!(first.previews[0].viewport, [231.0, 23.0, 127.0, 127.0]);
    // The turn starts from 0 as the view is made, whatever the hour.
    let (centre, radius) = designer::part_sphere(&mut play.assembly, "e_tur_bb_01").unwrap();
    assert!((radius - 6.093).abs() < 1e-2, "its node sphere: {radius}");
    let (_, side_on) = designer::preview_camera(centre, radius, 0.0, first.previews[0].viewport);
    assert!(first.previews[0].model.abs_diff_eq(side_on, 1e-5));

    play.hero.time_ms += 1740.0;
    let drawn = screen.frame(&mut play, None);
    let p = &drawn.previews[0];
    let reference = play.assembly.library.record_mesh(play.assembly.library.get("e_tur_bb_01"), 0).unwrap();
    let mesh = play.assembly.mesh(&reference).unwrap();
    let posed = mesh.mesh.posed_positions();
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for node in mesh.mesh.nodes.iter().filter(|n| !n.is_collision()) {
        let Some(slot) = node.slot_for_lod(0, 0).and_then(|s| mesh.mesh.slots.get(usize::from(s))) else {
            continue;
        };
        let first = usize::from(slot.first_triangle);
        for &v in mesh.mesh.triangles[first..first + usize::from(slot.triangle_count)].iter().flatten() {
            let at = posed[usize::from(v)].map(|c| c as f32);
            let ndc = p.view_proj.project_point3(p.model.transform_point3(Vec3::from_array(at)));
            let [x0, y0, w, h] = p.viewport;
            for (k, v) in [x0 + (ndc.x + 1.0) / 2.0 * w, y0 + (1.0 - ndc.y) / 2.0 * h].into_iter().enumerate()
            {
                lo[k] = lo[k].min(v);
                hi[k] = hi[k].max(v);
            }
        }
    }
    for (got, seen) in [(lo[0], 256.0), (lo[1], 69.3), (hi[0], 332.7)] {
        assert!((got - seen).abs() < 2.0, "{lo:?}-{hi:?} against 256.0-332.7 from 69.3");
    }
    // The words inside: the name, white as the header's title left the font, and the descendants.
    let words =
        |text: &str| drawn.text.iter().find(|t| t.text == text).unwrap_or_else(|| panic!("no {text}"));
    let title = words("Research Center");
    let name = words("Large Battle Turret");
    assert_eq!(name.colour, title.colour, "the header's title's colour");
    let top_left = |x: f32, y: f32| SPACE.ndc([x, y], parkan_world::hud::Pin::TOP_LEFT);
    assert_eq!(name.anchor, top_left(76.0, 35.0));
    assert_eq!(words("DESCENDANTS").anchor, top_left(76.0, 53.0));
    assert_eq!(words("Large Battle Turret (5L1)").anchor, top_left(91.0, 65.0));
}

/// The page's tooltips: 6243 on the batch button's icon, 6251 on a row's button, 6252 once its
/// technology is queued, and 6169 on the header's exit. At 304.5 s of the recording the cursor,
/// its tip at about (206, 149), shows 6243.
#[test]
#[ignore = "needs the game install"]
fn the_research_pages_buttons_hand_the_tooltips_their_words() {
    let (mut play, _) = on_the_research_screen();
    let mut screen = Screen::open(&play);
    let mut tip = |play: &mut Play, at: [f32; 2]| {
        screen.frame(play, Some(at));
        screen.cockpit.tip.handed()
    };
    assert_eq!(tip(&mut play, [204.5, 149.0]), Some(6243));
    assert_eq!(screen_text(6243), "Mark all items to research");
    assert_eq!(tip(&mut play, [176.0, 140.0]), None, "the frame's rim is not the icon");
    let row = [70.0, research::ROWS_TOP + 8.0];
    assert_eq!(tip(&mut play, row), Some(6251));
    let item = play.research_rows()[0];
    assert!(play.order_research(item));
    assert_eq!(tip(&mut play, row), Some(6252));
    assert_eq!(tip(&mut play, [200.0, row[1]]), None, "only its button");
    assert_eq!(tip(&mut play, [350.0, 8.0]), Some(6169));
}

fn screen_text(id: u32) -> String {
    let game = gamedir::find(None).unwrap();
    parkan_world::resources::game_strings(&game).unwrap()[&id].clone()
}

/// A selected unit's mark has a white outline and heading line, and its route: a line and a 3 × 3
/// square to each of the points it was given, or of the places its orders name, in their order,
/// from the unit. A unit not selected has none of them, and the hero its own in green.
#[test]
#[ignore = "needs the game install"]
fn a_selected_units_mark_on_the_map_is_outlined_in_white_with_its_route_from_it() {
    use parkan_sim::hq::Act;
    use parkan_world::pick::Pick;

    let (mut play, m) = mission_04_play();
    let heli = object_target(&play, &m, "tut4_f1.dat");
    play.units[heli].clan = Some(play.player_clan);
    play_out_escape(&mut play, heli);
    let mut screen = Screen::open(&play);
    let green = quads(&screen.frame(&mut play, None), map::HERO_GREEN).len();
    screen.cockpit.map.open = true;
    let white = parkan_world::cockpit::WHITE;

    let drawn = screen.frame(&mut play, None);
    assert!(quads(&drawn, map::ROUTE_LINE).is_empty() && quads(&drawn, map::ROUTE_POINT).is_empty());
    let untouched = quads(&drawn, white).len();
    assert_eq!(quads(&drawn, map::HERO_GREEN).len(), green + 5, "the hero's four edges and its line");

    play.select_unit_alone(heli);
    let drawn = screen.frame(&mut play, None);
    assert_eq!(quads(&drawn, white).len(), untouched + 5, "four edges and a line, in white");
    let side = play.ground.world_box().1.truncate().max_element();
    let [cx, cy] = map_point(play.battle.combat.targets[heli].position, side);
    // The cross is 4 each way about the point, and the outline 2 clear of it.
    let outline: Vec<_> = quads(&drawn, white).split_off(untouched);
    let (l, t) = (outline[0][0], outline[0][1]);
    assert_eq!([l, t], [cx - 4.0, cy - 4.0], "{outline:?}");
    assert_eq!([outline[1][2], outline[1][3]], [cx + 5.0, cy + 5.0], "{outline:?}");

    // The Route pick collects places, and its line runs from the unit through its own place.
    assert!(play.open_pick(Act::Route), "the map is shown");
    let points = [Vec3::new(600.0, 800.0, 0.0), Vec3::new(900.0, 900.0, 0.0)];
    for p in points {
        play.click_world(Pick { kind: 12, point: Some(p), ..Pick::default() });
    }
    let squares = |play: &mut Play, screen: &mut Screen| {
        let drawn = screen.frame(play, None);
        let lines = quads(&drawn, map::ROUTE_LINE).len();
        let at: Vec<[f32; 2]> =
            quads(&drawn, map::ROUTE_POINT).iter().map(|q| [q[0] + 1.0, q[1] + 1.0]).collect();
        assert_eq!(lines, at.len());
        at
    };
    let want = points.map(|p| map_point(p, side));
    assert_eq!(squares(&mut play, &mut screen), [[cx, cy], want[0], want[1]]);
    // Finished, the list is emptied, and the same line is drawn from the orders.
    play.right_click(1, true);
    assert!(play.commander.points.is_empty());
    assert_eq!(squares(&mut play, &mut screen), [[cx, cy], want[0], want[1]]);
    // Let go of, it has none.
    play.clear_selection();
    assert!(squares(&mut play, &mut screen).is_empty());
}

/// A found lode's mark is a square two units a side about its place, under the buildings' icons
/// (docs/35, "The marks"), and one nobody has found has none. Part 9 of the let's play
/// (jCwaTHDE8RM, 17:21), 4K at 4.46 pixels a unit, shows the Dead City's second lode as nine to ten
/// pixels of (102, 101, 5).
#[test]
#[ignore = "needs the game install"]
fn a_found_lode_is_a_square_two_units_a_side_on_the_map() {
    let (mut play, _) = mission_03_play();
    let mut screen = Screen::open(&play);
    screen.cockpit.map.open = true;
    let side = play.ground.world_box().1.truncate().max_element();
    let [x, y] = map_point(play.commander.lodes[0].position, side);
    let drawn = screen.frame(&mut play, None);
    assert_eq!(quads(&drawn, map::LODE_COLOUR), [[x - 1.0, y - 1.0, x + 1.0, y + 1.0]]);
    play.commander.lodes[0].found = false;
    assert!(quads(&screen.frame(&mut play, None), map::LODE_COLOUR).is_empty());
}

/// The clan's list is what its machines' radars last answered, and a radar keeps an answer for
/// 750 ms: a building stays on the map that long after the last unit of the player's to see it is
/// out of range, and no longer.
#[test]
#[ignore = "needs the game install"]
fn a_building_stays_on_the_maps_for_what_is_left_of_the_radars_750_ms() {
    let (mut play, m) = mission_04_play();
    let plant = object_target(&play, &m, "lplant01.dat");
    let [x, y, z] = play.battle.combat.targets[plant].position.to_array();
    play_for(&mut play, 0.1, |_| {});
    assert!(!known_to_player(&play)[plant], "far from the start");
    play.hero.walker.put(Vec3::new(x - 200.0, y, z + 5.0));
    play_for(&mut play, 0.8, |_| {});
    assert!(known_to_player(&play)[plant], "200 m off, inside the hero's 250");
    play.hero.walker.put(Vec3::new(x - 400.0, y, z + 5.0));
    let mut held = 0;
    while known_to_player(&play)[plant] {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        held += 1;
        assert!(held < 120, "it goes");
    }
    assert!((1..=46).contains(&held), "gone {held} ticks after, with the next scan");
}

/// A building's record runs its target list's takt as a unit's does (`iron3d.dll:0x100333fc`),
/// so the player's own bunker, whose radar reaches 500 m, puts what it sees on the maps. In
/// Mission 03's recording the patrol's first two flyers come on the map together at 395.8 s, 481
/// and 491 m from the bunker across the ground by their marks and 373 from the nearest of the
/// player's units, which see the third flyer only at 270.
#[test]
#[ignore = "needs the game install"]
fn the_players_own_bunkers_radar_puts_what_it_sees_on_the_maps() {
    let (mut play, m) = mission_03_play();
    let bunker = object_target(&play, &m, "sbunk01.dat");
    let at = play.battle.combat.targets[bunker].position;
    // An enemy where the first of the two marks stands, over the ground at its patrol's height,
    // and the hero, the builder and the transport far out of their own radars' reach of it.
    let r = play
        .robots
        .iter()
        .position(|(t, _)| play.units[*t].clan != Some(play.player_clan))
        .expect("an enemy");
    let enemy = play.robots[r].0;
    // Mission 03's stand shut down until its script wakes them, and no list takes one so.
    play.robots[r].1.order = None;
    let there = Vec3::new(1416.5, 1268.6, at.z + 100.0);
    assert!(there.distance(at) < 500.0 && play.hero.walker.body.position.distance(there) > 320.0);
    let seen = |play: &mut Play| {
        play.robots[r].1.walker.put(there);
        play.battle.combat.targets[enemy].position = there;
        play.tick(1000.0 / 60.0, [0.0; 2]);
        known_to_player(play)[enemy]
    };
    assert!(!seen(&mut play), "no unit of the player's is near");
    play.units[bunker].clan = Some(play.player_clan);
    assert!(seen(&mut play), "the bunker's radar has it");
}

/// The other clans' marks on eight frames of Mission 04's recording, its helicopter where its own
/// mark stands on each (a map pixel is 6.6 m): the Large Factory's gears from 117.8 s, and the
/// Research Center's compasses only while it is within its radar's 250 m of it.
#[test]
#[ignore = "needs the game install"]
fn the_helicopter_marks_the_buildings_the_recordings_map_shows_on_eight_frames() {
    let (mut play, m) = mission_04_play();
    let heli = object_target(&play, &m, "tut4_f1.dat");
    let plant = object_target(&play, &m, "lplant01.dat");
    let centre = object_target(&play, &m, "einst01.dat");
    let r = play.robots.iter().position(|(t, _)| *t == heli).unwrap();
    // The seconds, the place, and whether the factory's and the centre's marks show.
    let frames = [
        (112.2, [641.0, 718.0], [false, false]),
        (119.0, [681.0, 789.0], [true, false]),
        (126.2, [725.0, 873.0], [true, true]),
        (130.2, [738.0, 895.0], [true, true]),
        (136.2, [725.0, 886.0], [true, true]),
        (140.2, [694.0, 930.0], [true, false]),
        (146.2, [716.0, 1005.0], [true, false]),
        (152.2, [729.0, 1027.0], [true, false]),
    ];
    for (at, [x, y], shown) in frames {
        let z = play.ground.below(x, y, 1.0e4).unwrap().point.z + 5.0;
        // Long enough for the list to be made again where it stands.
        for _ in 0..50 {
            play.robots[r].1.walker.put(Vec3::new(x, y, z));
            play.tick(1000.0 / 60.0, [0.0; 2]);
        }
        let known = known_to_player(&play);
        assert_eq!([known[plant], known[centre]], shown, "{at} s");
    }
}

/// An enemy's new building shows on the maps no sooner than one of the player's radars has it.
/// Single.02's two enemies build from the start, out of every radar of the player's.
///
/// A radar's answer is kept 750 ms by the targets' numbers, the hero's the one after the last, so
/// the building that took that number stood on the map for what was left of every answer with the
/// hero in it: one flash for each building an enemy put up.
#[test]
#[ignore = "needs the game install"]
fn an_enemys_new_building_does_not_flash_on_the_maps_far_from_every_radar() {
    let mut play = crate::common::campaign_play_at("MISSIONS/Single.02", Some(0));
    let placed = play.units.len();
    let mut flashes: Vec<String> = Vec::new();
    let mut shown = std::collections::BTreeSet::new();
    for step in 0..(30 * 240) {
        play.tick(1000.0 / 30.0, [0.0; 2]);
        let known = known_to_player(&play);
        for t in (placed..play.units.len()).filter(|&t| play.units[t].clan != Some(play.player_clan)) {
            let at = play.battle.combat.targets[t].position;
            let nearest = play
                .robots
                .iter()
                .chain(&play.emplacements)
                .filter(|(o, _)| play.units[*o].clan == Some(play.player_clan))
                .map(|(_, r)| r.walker.body.position.distance(at) - r.radar.range)
                .chain([play.hero.walker.body.position.distance(at) - play.hero.radar.range])
                .fold(f32::MAX, f32::min);
            if known[t] && nearest > 50.0 && shown.insert(t) {
                flashes.push(format!(
                    "{:.1} s: {} of clan {:?}, {nearest:.0} m past every radar",
                    step as f32 / 30.0,
                    play.units[t].path,
                    play.units[t].clan,
                ));
            }
        }
    }
    let built = play.units.len() - placed;
    assert!(built >= 2, "the enemies built {built}");
    assert!(flashes.is_empty(), "{built} made, seen out of every radar:\n{}", flashes.join("\n"));
}

/// A round on its way to the hero, and a gun laid on it, stay the hero's as a unit is made, which
/// takes the number the hero had: a missile fired at the hero would else turn for the new unit.
#[test]
#[ignore = "needs the game install"]
fn what_is_aimed_at_the_hero_stays_aimed_at_it_as_a_unit_is_made() {
    let mut play = crate::common::campaign_play_at("MISSIONS/Single.02", Some(0));
    play_for(&mut play, 0.1, |_| {});
    let was = play.battle.combat.hero_index();
    let builder = play.own_units_within(parkan_world::selection::BUILDERS)[0];
    assert!(play.heard[&builder].contacts.contains(&was), "the builder's radar has the hero");
    let hero = play.hero.walker.body.position;
    let round = play.battle.combat.fire(0, Some(builder), hero, Vec3::Z, Vec3::ZERO, 1.0, Some(was));
    let r = play.robots.iter().position(|(t, _)| play.units[*t].clan == Some(1)).expect("an enemy");
    play.robots[r].1.fire_target = Some(was);
    // As from a bot driven by telepresence, whose radar has the hero where it stands.
    play.targets.listed = vec![builder, was];
    play.targets.current = Some(was);
    let project = parkan_world::factory::Project {
        path: "UNITS\\UNITS\\BUILDER\\b_m_trk1.dat".into(),
        name: "SSW-X Builder".into(),
        type_word: parkan_world::selection::BUILDERS,
        chassis_size: 3,
        ore: 0.0,
        power: 0.0,
        lines: Vec::new(),
        sphere: None,
    };
    let made = play.spawn(&project, 1, Vec3::new(2700.0, 900.0, 10.0), 0.0).expect("an enemy's builder");
    let now = play.battle.combat.hero_index();
    assert_eq!((made, now), (was, was + 1), "the unit has the hero's number, and the hero the next");
    let round = play.battle.combat.rounds.iter().find(|x| Some(x.id) == round).expect("in the air");
    assert_eq!(round.target, Some(now));
    assert_eq!(play.robots[r].1.fire_target, Some(now));
    assert_eq!((&play.targets.listed, play.targets.current), (&vec![builder, now], Some(now)));
    assert!(play.heard[&builder].contacts.contains(&now) && !known_to_player(&play)[made]);
}
