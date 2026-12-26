//! What the install's files build: the ground, its textures, the objects on it, their
//! lightmaps and the effects they run.

use crate::common::*;
use parkan_formats::gamedir;
use parkan_world::terrain;
use parkan_world::textures::TextureStore;

#[test]
#[ignore = "needs the game install"]
fn tut_1_builds_its_ground_from_resolved_textures() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = terrain::map_dir(&game, "DATA\\MAPS\\Tut_1\\land").unwrap();
    let mut store = TextureStore::open(&game).unwrap();
    let t = terrain::build(&dir, &mut store).unwrap();
    assert_eq!(t.indices.len() as usize / 3, t.land.lod_split());
    assert!(t.groups.iter().all(|g| g.layer1.still.texture.is_some()), "every layer-1 material resolves");
    let water: Vec<_> = t.groups.iter().filter(|g| g.water).collect();
    assert!(!water.is_empty() && water.iter().all(|g| g.layer1.material == "WATER"));
    let blue = water[0].layer1.still.diffuse;
    assert!(blue[2] > blue[0], "water is tinted blue by its material: {blue:?}");
    // The water's box, as docs/03-terrain.md measures it.
    let w = t.water.expect("Tut_1 has water");
    let near = |a: f32, b: f32| (a - b).abs() < 0.06;
    assert!(
        near(w.min[0], 385.5) && near(w.max[0], 1480.5) && near(w.min[1], 255.8) && near(w.max[1], 1531.7),
        "{w:?}"
    );
    assert!(near(w.level, -1.7255), "{w:?}");
}

/// docs/11-effects.md, "Bolts, streams and fades": C03 M01's volcano, the `s_tree_33` placed at
/// (1059.89, 744.62) at scale 3, stands on the map's own summit, drawn as the map stores it at
/// each square's level. The engine moves no vertex: level 0's highest within 25 m of the crater
/// is the map's 160.35 at (1063.74, 735.67), and the ground there is that level's face; level 1,
/// which the game draws from three squares off, keeps neither that vertex nor any above 159.22.
#[test]
#[ignore = "needs the game install"]
fn the_volcanos_summit_is_the_maps_own_at_each_squares_level() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = terrain::map_dir(&game, "DATA\\MAPS\\31\\land").unwrap();
    let mut store = TextureStore::open(&game).unwrap();
    let t = terrain::build(&dir, &mut store).unwrap();
    let crater = glam::Vec2::new(1059.889, 744.623);
    let about = |p: [f32; 3]| glam::Vec2::new(p[0], p[1]).distance(crater) < 25.0;
    let highest = |points: &mut dyn Iterator<Item = [f32; 3]>| {
        points.filter(|&p| about(p)).max_by(|a, b| a[2].total_cmp(&b[2])).expect("vertices about the crater")
    };
    for &i in &t.indices {
        assert_eq!(t.vertices[i as usize].position, t.land.positions[i as usize], "a drawn vertex moved");
    }
    let drawn = highest(&mut t.indices.iter().map(|&i| t.vertices[i as usize].position));
    let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.01);
    assert!(near(drawn, [1063.74, 735.67, 160.35]), "{drawn:?}");
    let level = |l| {
        let land = &t.land;
        highest(
            &mut land.faces[land.lod_faces(l)]
                .iter()
                .flat_map(|f| f.vertices)
                .map(|v| land.positions[usize::from(v)]),
        )
    };
    assert!(near(level(0), drawn));
    assert!((level(1)[2] - 159.22).abs() < 0.01, "{:?}", level(1));
    let ground = parkan_sim::ground::Ground::new(t.land.clone());
    let hit = ground.below(crater.x, crater.y, 1000.0).expect("ground at the crater");
    let stored = t.land.height_at(crater.x, crater.y).expect("the map at the crater");
    assert!((hit.point.z - stored).abs() < 0.001, "{} against {stored}", hit.point.z);
    // The summit stands on the corner of four 106 m squares, (9, 6), (10, 6), (9, 7) and (10, 7).
    // From the mission's start, (1310, 900.6) in square (12, 8), the crater's own (9, 7) is 10
    // squared squares off and drawn at level 1, and (10, 6), which holds the 160.35, 8 off and at
    // level 0: the summit is drawn half and half. From 425 m south of it, in square (9, 3), all
    // four are 9 or more off, and the summit is level 1's.
    let levels = &t.levels;
    let square = |p: glam::Vec2| {
        let at = |a: usize| ((p[a] - levels.lo[a]) / levels.cell[a]).floor() as usize;
        at(0) * levels.size[1] + at(1)
    };
    let summit_from = |eye: glam::Vec2| {
        let chosen = levels.choose(eye.to_array(), 1.3);
        let (indices, _) = levels.compose(&chosen);
        let top = highest(&mut indices.iter().map(|&i| t.land.positions[i as usize]));
        (chosen, top[2])
    };
    let start = glam::Vec2::new(1310.0, 900.6);
    let (chosen, top) = summit_from(start);
    let peak = glam::Vec2::new(drawn[0], drawn[1]);
    assert_eq!((chosen[square(start)], chosen[square(crater)], chosen[square(peak)]), (0, 1, 0));
    assert!((top - 160.35).abs() < 0.01, "{top}");
    let (_, top) = summit_from(glam::Vec2::new(1022.85, 321.24));
    assert!((top - 159.22).abs() < 0.01, "{top}");
    assert!(levels.choose(start.to_array(), 0.4).iter().all(|&l| l == 0), "through a sight's narrow field");
}

/// docs/03-terrain.md, "A liquid's microtexture": every liquid face of the 33 maps carries the
/// microtexture's flag and no second material, so each liquid's group takes its twin whole for
/// a pass of its own -- `WATER_M` on the 7 maps with water, `ENV_NLAVA_M` on the 4 with lava --
/// and no second stage on its own surface.
#[test]
#[ignore = "needs the game install"]
fn every_liquid_takes_its_twin_material_whole_for_its_own_microtexture() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut store = TextureStore::open(&game).unwrap();
    let mut maps = std::collections::BTreeMap::<String, usize>::new();
    let mut faces = 0;
    for entry in std::fs::read_dir(gamedir::resolve(&game, "DATA/MAPS").unwrap()).unwrap() {
        let dir = entry.unwrap().path();
        if gamedir::resolve(&dir, "Land.msh").is_none() {
            continue;
        }
        let t = terrain::build(&dir, &mut store).unwrap();
        for g in t.groups.iter().filter(|g| g.water) {
            let twin = g.liquid_micro.as_ref().expect("a liquid takes its microtexture");
            let want = match g.layer1.material.as_str() {
                "WATER" => "WATER_M",
                "ENV_NLAVA" => "ENV_NLAVA_M",
                other => panic!("a liquid of {other}"),
            };
            assert_eq!(twin.material, want);
            assert!(twin.still.texture.is_some() && g.micro1.is_none() && g.layer2.is_none());
            *maps.entry(want.to_owned()).or_default() += 1;
            faces += g.count as usize / 3;
        }
        assert!(t.groups.iter().all(|g| g.water || g.liquid_micro.is_none()));
    }
    assert_eq!(faces, 1815, "503 water faces and 1312 lava faces at the fine level");
    assert_eq!(maps.len(), 2, "{maps:?}");
}

/// docs/03-terrain.md, "The microtexture is `Land2.wea`'s" and "A face's second material":
/// on *The Last Bastion*'s map `Land1.wea` is `B_S0, L33, L00, L32` and `Land2.wea`
/// `DEFAULT, L05, L01, L32`.
#[test]
#[ignore = "needs the game install"]
fn km_6bis_wears_land1s_materials_under_land2s_microtextures() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = terrain::map_dir(&game, "DATA\\MAPS\\KM_6bis\\land").unwrap();
    let mut store = TextureStore::open(&game).unwrap();
    let t = terrain::build(&dir, &mut store).unwrap();
    let name = |i: Option<usize>| i.map(|i| store.textures[i].name.to_ascii_uppercase());
    let rock = t.groups.iter().find(|g| g.layer1.material == "L33" && g.layer2.is_none()).expect("L33 alone");
    assert_eq!(name(rock.layer1.still.texture).as_deref(), Some("L33.0"));
    assert_eq!(
        name(rock.micro1).as_deref(),
        Some("L05M.0"),
        "track 1 of Land2.wea's material at the same index"
    );
    // A second material is one of Land1.wea's own, never Land2.wea's L05 or L01, and brings
    // its own microtexture.
    let pairs: Vec<_> = t.groups.iter().filter_map(|g| g.layer2.as_ref().map(|l| (g, l))).collect();
    assert!(!pairs.is_empty());
    for (g, second) in &pairs {
        assert!(["L33", "L00", "L32"].contains(&second.material.as_str()), "{}", second.material);
        let twin = match second.material.as_str() {
            "L33" => "L05M.0",
            "L00" => "L01M.0",
            // L32 has one track, and the manager answers a track it lacks with track 0.
            _ => "L32.0",
        };
        assert_eq!(name(g.micro2).as_deref(), Some(twin));
    }
    // The UV unit is 1024: this map's own texture turns once in 256 world units across its
    // whole width, and its microtexture once in 20 -- 51.2 of the 16-bit unit a world unit,
    // wrapping at 64 turns.
    let span = |v: &dyn Fn(usize) -> f32| {
        let all = (0..t.land.positions.len()).map(v);
        let (lo, hi) = all.fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
        hi - lo
    };
    let width = span(&|i| t.land.positions[i][0]);
    assert!((span(&|i| t.land.uv1[i][0]) / width - 1.0 / 256.0).abs() < 1e-5);
    let far = t.land.faces.iter().take(t.land.lod_split()).filter_map(|f| {
        let [a, b] = [f.vertices[0], f.vertices[1]].map(usize::from);
        let dx = t.land.positions[b][0] - t.land.positions[a][0];
        let du = t.land.uv2[b][0] - t.land.uv2[a][0];
        (dx.abs() > 20.0 && du.abs() < 16.0).then(|| du / dx)
    });
    let turns: Vec<f32> = far.collect();
    assert!(turns.len() > 100 && turns.iter().all(|t| (t.abs() - 0.05).abs() < 2e-4), "{turns:?}");
}

#[test]
#[ignore = "needs the game install"]
fn a_buoys_beam_flickers_through_three_cells_of_sun4_in_pinkish_red() {
    use parkan_world::textures::WHOLE_CELL;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut store = TextureStore::open(&game).unwrap();
    // docs/07-objects.md, "How a material reaches the device": flags 4, `SUN4.0`, ambient
    // #dc1414, #f00019 and #ffb97d on cells 0, 1 and 2, keys at 50, 100, 150 and 200 ms.
    let beam = store.look("HLP_RAY_R").unwrap();
    assert_eq!(beam.blend_mode, 4);
    let texture = &store.textures[beam.still.texture.unwrap()];
    assert_eq!((texture.name.to_ascii_uppercase().as_str(), texture.width), ("SUN4.0", 256));
    let a = beam.animation.as_ref().expect("its track plays");
    let cells: Vec<[f32; 4]> = a.keys.iter().map(|k| k.0.cell).collect();
    let strip = |x: f32, y: f32| [x, y, 0.25, 0.5];
    assert_eq!(cells, vec![strip(0.0, 0.0), strip(0.25, 0.0), strip(0.0, 0.5), strip(0.25, 0.0)]);
    assert_eq!(a.keys.iter().map(|k| k.1).collect::<Vec<_>>(), vec![50.0, 100.0, 150.0, 200.0]);
    let byte = |c: [f32; 3]| c.map(|v| (v * 255.0).round() as u8);
    assert_eq!(byte(beam.at(0.0).ambient), [0xdc, 0x14, 0x14]);
    assert_eq!(byte(beam.at(100.0).ambient), [0xff, 0xb9, 0x7d], "entry 2 has arrived at key 1's end");
    assert_eq!(beam.at(125.0).cell, strip(0.0, 0.5));
    assert_eq!((beam.still.alpha, beam.still.diffuse), (1.0, [0.0; 3]), "a black diffuse: the unlit glow");
    // The lamp and the base ring draw whole textures, opaque.
    let lamp = store.look("HLP_LAMP_R").unwrap();
    assert_eq!((lamp.blend_mode, lamp.still.cell), (0, WHOLE_CELL));
}

#[test]
#[ignore = "needs the game install"]
fn mission_01s_objects_build_and_stand_on_the_ground() {
    use parkan_formats::mission;
    use parkan_world::{assembly::Assembly, models};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    let mut store = TextureStore::open(&game).unwrap();
    let mut assembly = Assembly::new(&game).unwrap();
    let objects = models::build(&mut assembly, &mut store, &m).unwrap();
    assert_eq!(objects.instances.len(), m.objects.len(), "every Mission 01 object resolves");
    let land = terrain::build(&terrain::map_dir(&game, &m.map_path).unwrap(), &mut store).unwrap().land;
    // A unit's mission z puts its lowest vertex on the terrain: the median unit
    // is 0.03 off it (docs/07-objects.md, "The ground datum"). The target
    // dummies are the exceptions here, as the Python reference measures too.
    let mut offsets = Vec::new();
    for (instance, &i) in objects.instances.iter().zip(&objects.placed) {
        let o = &m.objects[i];
        if o.kind != mission::KIND_UNIT {
            continue;
        }
        let ground = land.height_at(o.position[0], o.position[1]).unwrap();
        let feet = o.position[2] + objects.models[instance.model].lowest();
        if o.path.to_ascii_uppercase().contains("\\HERO\\") {
            assert!((feet - ground).abs() < 0.1, "the hero stands {:.2} off the ground", feet - ground);
        }
        offsets.push((feet - ground).abs());
    }
    offsets.sort_by(f32::total_cmp);
    assert!(offsets[offsets.len() / 2] < 3.0, "median unit off the ground by {}", offsets[offsets.len() / 2]);
}

#[test]
#[ignore = "needs the game install"]
fn mission_01s_leaves_are_see_through_by_their_batch_word_two_hundred_batches_a_crown() {
    use parkan_formats::mission;
    use parkan_world::{assembly::Assembly, models};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    let mut store = TextureStore::open(&game).unwrap();
    let mut assembly = Assembly::new(&game).unwrap();
    let objects = models::build(&mut assembly, &mut store, &m).unwrap();
    // A batch is see-through, drawn in the sorted layer 5 without writing depth, for an ambient
    // alpha below 1 or for its word's 0x100 (docs/07, "What a blended batch writes"; docs/11,
    // "Effect sprites are drawn far to near"). No Mission 01 material has such an alpha; the
    // palm's `TF2` leaves, which blend at mode 4, carry the word on every batch.
    let groups: Vec<_> = objects.models.iter().flat_map(|model| &model.groups).collect();
    assert!(groups.iter().all(|g| !g.look.translucent()), "no Mission 01 look is translucent");
    let leaves: Vec<_> = groups.iter().filter(|g| g.look.material.eq_ignore_ascii_case("TF2")).collect();
    assert!(!leaves.is_empty(), "the palms' leaves");
    assert!(leaves.iter().all(|g| g.look.blend_mode == 4), "leaves blend SRCALPHA/INVSRCALPHA");
    assert!(leaves.iter().all(|g| g.see_through), "and every leaf batch is filed see-through");
    // A palm's crown is not one batch but some two hundred, so the layer sorts it piece by piece:
    // `s_tree_0_04`'s level 0 has 192 of them and `s_tree_0_05`'s 216.
    let crowns: Vec<usize> = objects
        .models
        .iter()
        .map(|model| model.groups.iter().filter(|g| g.look.material.eq_ignore_ascii_case("TF2")).count())
        .filter(|&leaves| leaves > 0)
        .collect();
    assert!(crowns.iter().all(|&leaves| leaves == 192 || leaves == 216), "{crowns:?}");
    // What is not flagged stays in the first list: a trunk's batches among them.
    assert!(groups.iter().any(|g| !g.see_through && g.portal.is_none()));
}

#[test]
#[ignore = "needs the game install"]
fn mission_01s_bridge_halves_meet() {
    use parkan_formats::mission;
    use parkan_world::{assembly::Assembly, models};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    let mut store = TextureStore::open(&game).unwrap();
    let mut assembly = Assembly::new(&game).unwrap();
    let objects = models::build(&mut assembly, &mut store, &m).unwrap();
    // Placed as T(position) Rz(rotation) S(scale), the two halves of a bridge,
    // turned pi apart, join end to end (docs/04-missions.md).
    let world = |i: usize, sense: f32| -> Vec<[f32; 3]> {
        let instance = objects.instances[i];
        let (s, c) = (sense * instance.rotation).sin_cos();
        objects.models[instance.model]
            .vertices
            .iter()
            .map(|v| {
                let [x, y, z] = v.position.map(|p| p * instance.scale);
                let [px, py, pz] = instance.position;
                [px + c * x - s * y, py + s * x + c * y, pz + z]
            })
            .collect()
    };
    let gap = |a: &[[f32; 3]], b: &[[f32; 3]]| {
        a.iter()
            .flat_map(|p| b.iter().map(move |q| (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f32>().sqrt()))
            .fold(f32::MAX, f32::min)
    };
    let halves: Vec<usize> = (0..objects.instances.len())
        .filter(|&i| m.objects[objects.placed[i]].path.to_ascii_uppercase().contains("BRIDGE"))
        .collect();
    assert_eq!(halves.len(), 2);
    let joined = gap(&world(halves[0], 1.0), &world(halves[1], 1.0));
    let negated = gap(&world(halves[0], -1.0), &world(halves[1], -1.0));
    assert!(joined < 0.05, "the bridge halves are {joined:.2} apart");
    assert!(negated > 1.0, "control: with the angle negated they are {negated:.2} apart");
}

#[test]
#[ignore = "needs the game install"]
fn mission_01s_helicopter_turns_its_rotors_and_the_warbots_their_dishes_as_read() {
    use glam::DQuat;
    use parkan_formats::pose::Pose;

    let (mut play, m) = mission_01_play();
    let robot = |play: &parkan_world::play::Play, name: &str| {
        play.robots
            .iter()
            .position(|(t, _)| {
                m.objects[play.battle.placed[*t].object].path.to_ascii_lowercase().ends_with(name)
            })
            .unwrap_or_else(|| panic!("{name} is a robot"))
    };
    let (helic, mf1, e1) =
        (robot(&play, "helic.dat"), robot(&play, "tut1_mf1.dat"), robot(&play, "tut1_e1.dat"));
    let node = |mesh: &parkan_formats::mesh::Mesh, name: &str| {
        mesh.nodes.iter().position(|n| n.name.eq_ignore_ascii_case(name)).unwrap_or_else(|| panic!("{name}"))
    };
    let r = &play.robots[helic].1;
    let (top, bottom) = (node(&r.chassis.mesh, "Tup_m1o1"), node(&r.chassis.mesh, "Tdn_m1o1"));
    let dish = [
        (helic, node(&r.turret.mesh, "TTrad_m1o1")),
        (mf1, node(&play.robots[mf1].1.turret.mesh, "TMrad_m1o1")),
        (e1, node(&play.robots[e1].1.turret.mesh, "TTrad_m1o1")),
    ];
    let quat = |p: Pose| DQuat::from_xyzw(p.rotation[1], p.rotation[2], p.rotation[3], p.rotation[0]);
    let chassis = |play: &parkan_world::play::Play, n| quat(play.robots[helic].1.chassis_pose(n));
    let turret = |play: &parkan_world::play::Play, (r, n): (usize, usize)| {
        let robot = &play.robots[r].1;
        quat(robot.turret_node(&robot.mount(), n))
    };
    // The short way about the node's own z from one pose to the next.
    let turn = |a: DQuat, b: DQuat| {
        let d = a.inverse() * b;
        let angle = 2.0 * d.z.atan2(d.w);
        (angle + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
    };
    play.tick(1000.0 / 60.0, [0.0; 2]);
    let (mut rotors, mut dishes) =
        ([chassis(&play, top), chassis(&play, bottom)], dish.map(|d| turret(&play, d)));
    let (mut turned, mut dish_turned) = ([0.0; 2], [0.0; 3]);
    for _ in 0..120 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
        for (k, n) in [top, bottom].into_iter().enumerate() {
            let now = chassis(&play, n);
            turned[k] += turn(rotors[k], now) / std::f64::consts::TAU;
            rotors[k] = now;
        }
        for (k, d) in dish.into_iter().enumerate() {
            let now = turret(&play, d);
            dish_turned[k] += turn(dishes[k], now) / std::f64::consts::TAU;
            dishes[k] = now;
        }
    }
    // Two seconds: the rotors 7.3 turns a second the opposite ways, the dishes 0.5.
    assert!(
        (turned[0].abs() - 14.6).abs() < 0.3 && (turned[1].abs() - 14.6).abs() < 0.3,
        "rotors {turned:?}"
    );
    assert!(turned[0].signum() != turned[1].signum(), "opposite ways: {turned:?}");
    for t in dish_turned {
        assert!((t.abs() - 1.0).abs() < 0.05, "dishes {dish_turned:?}");
    }
    // The M-2f hovers: its wings hold flat, frame 2.
    let wing = node(&play.robots[mf1].1.chassis.mesh, "LTwng_m1o1");
    assert_eq!(play.robots[mf1].1.device_frame(wing), Some(2.0));
}

/// C01 Mission 04 places two Medium Track warbots. A tracked chassis's belt is not a pose: its
/// four skid-steering devices drive channels that span no frames and carry `CHANNEL_MATERIAL`,
/// and the value plays the belt material the same nodes wear (docs/28, "The belt is a material
/// a channel plays"). So the belt runs with the track under it: it holds while the bot stands,
/// runs at the channel's rate at top speed, and the two sides run opposite ways in a turn.
#[test]
#[ignore = "needs the game install"]
fn a_tracked_warbots_belt_is_played_by_its_track_so_it_holds_while_the_bot_stands() {
    use parkan_formats::control::{CHANNEL_MATERIAL, TRIPLE_TOP_SPEED};
    use parkan_world::textures::TextureStore;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut play = campaign_play(gamedir::C01_MISSION_04);
    let r = play
        .robots
        .iter()
        .position(|(_, robot)| {
            robot.walker.controller.channels.iter().any(|c| c.flags & CHANNEL_MATERIAL != 0)
        })
        .expect("C01 Mission 04 places a Medium Track warbot");

    // The belt nodes are exactly the nodes that wear a played material: four of the chassis's
    // seven, the four the skid-steering devices name.
    let (chassis, controller) = {
        let robot = &play.robots[r].1;
        (robot.chassis.clone(), robot.walker.controller.clone())
    };
    let belts: Vec<usize> = controller
        .channels
        .iter()
        .filter(|c| c.flags & CHANNEL_MATERIAL != 0)
        .map(|c| c.node as usize)
        .collect();
    assert_eq!(belts.len(), 4, "two belts, each on two nodes: {belts:?}");
    let mut store = TextureStore::open(&game).unwrap();
    let played: Vec<usize> = (0..chassis.mesh.nodes.len())
        .filter(|&n| {
            let slot = chassis.mesh.nodes[n].slot_index[0];
            let Some(slot) = chassis.mesh.slots.get(usize::from(slot)) else { return false };
            let batches =
                usize::from(slot.first_batch)..usize::from(slot.first_batch) + usize::from(slot.batch_count);
            batches.filter_map(|b| chassis.mesh.batches.get(b)).any(|b| {
                let name = chassis.wear.materials.get(usize::from(b.material)).cloned().unwrap_or_default();
                store.look(&name).unwrap().animation.is_some()
            })
        })
        .collect();
    let mut named = belts.clone();
    named.sort_unstable();
    assert_eq!(named, played, "the channels name the nodes that wear a played material");

    // Standing still -- no velocity, no spin -- the belt holds where it stopped.
    let (_, robot) = &mut play.robots[r];
    let (part, node) = (robot.chassis_part, belts[0]);
    let tick = |robot: &mut parkan_world::robot::Robot, ms: f64| {
        robot.time_ms += ms;
        robot.turn_devices(|_, _| true);
    };
    robot.walker.body.velocity = [0.0; 3];
    robot.walker.body.spin = [0.0; 3];
    for _ in 0..60 {
        tick(robot, 1000.0 / 60.0);
    }
    let held = robot.material_phase(part, node).expect("the belt is played by a value");
    for _ in 0..60 {
        tick(robot, 1000.0 / 60.0);
    }
    assert_eq!(robot.material_phase(part, node), Some(held), "the belt holds while the bot stands");

    // At top speed it runs at its channel's rate, 51.4 loops a second on the medium chassis.
    let rate = controller.channels[0].rate;
    robot.walker.body.velocity = [0.0, controller.triples[TRIPLE_TOP_SPEED][1], 0.0];
    let mut ran = 0.0_f32;
    let mut last = held;
    for _ in 0..1000 {
        tick(robot, 1.0);
        let now = robot.material_phase(part, node).unwrap();
        ran += wrapped(last, now);
        last = now;
    }
    assert!((ran - rate).abs() < rate * 0.05, "{ran} loops a second against the channel's {rate}");

    // Turning on the spot the two sides run opposite ways: skid steering.
    robot.walker.body.velocity = [0.0; 3];
    robot.walker.body.spin = [0.0, 0.0, 0.5];
    let before: Vec<f32> = belts.iter().map(|&n| robot.material_phase(part, n).unwrap()).collect();
    for _ in 0..100 {
        tick(robot, 1.0);
    }
    let sides: Vec<f32> = belts
        .iter()
        .zip(&before)
        .map(|(&n, &was)| wrapped(was, robot.material_phase(part, n).unwrap()))
        .collect();
    assert!(sides.iter().any(|&s| s > 0.0) && sides.iter().any(|&s| s < 0.0), "skid steering: {sides:?}");
}

/// The same warbots' belts ride their contacts: each belt node has a second device, byte 0 = 1,
/// whose channel's second control point is that belt's contact, and the value it plays is 0.5
/// plus the contact's ground gap over the channel's span (`Control.dll:0x10020c25`; docs/28, "A
/// wheel rides its contact's gap"). Standing, each settles on its own contact's gap.
#[test]
#[ignore = "needs the game install"]
fn a_tracked_warbots_belts_ride_the_ground_gap_of_their_own_contacts() {
    use parkan_formats::control::CHANNEL_MATERIAL;

    let mut play = campaign_play(gamedir::C01_MISSION_04);
    let r = play
        .robots
        .iter()
        .position(|(_, robot)| {
            robot.walker.controller.channels.iter().any(|c| c.flags & CHANNEL_MATERIAL != 0)
        })
        .expect("C01 Mission 04 places a Medium Track warbot");
    for _ in 0..240 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let robot = &play.robots[r].1;
    let points: Vec<i32> = robot.walker.controller.states[0].contacts.iter().map(|c| c.point).collect();
    let gaps = robot.walker.gaps.clone();
    assert_eq!(gaps.iter().map(|g| g.0).collect::<Vec<_>>(), points, "a gap for every contact");
    let suspensions: Vec<_> = robot
        .chassis_devices
        .iter()
        .filter(|d| d.flags & 0xFF == 1)
        .flat_map(|d| d.channels.iter().zip(&d.now))
        .collect();
    assert_eq!(suspensions.len(), 4, "one a belt");
    for (ch, &now) in suspensions {
        let gap = gaps.iter().find(|g| g.0 == ch.origin).expect("each names a contact").1;
        let want = (ch.initial + gap / ch.span).clamp(0.0, 1.0);
        assert!((now - want).abs() < 0.02, "contact {}: {now} against {want} (gap {gap})", ch.origin);
    }

    // On flat ground the gaps are millimetres. Raise the ground under the first contact by 8 cm
    // and drop it under the third by as much: that belt goes up a quarter of its 0.32 travel,
    // the third down a quarter, and the other two stay at rest.
    let robot = &mut play.robots[r].1;
    robot.walker.gaps = points.iter().enumerate().map(|(i, &p)| (p, [0.08, 0.0, -0.08, 0.0][i])).collect();
    for _ in 0..60 {
        robot.time_ms += 1000.0 / 60.0;
        robot.turn_devices(|_, _| true);
    }
    for d in robot.chassis_devices.iter().filter(|d| d.flags & 0xFF == 1) {
        let (ch, now) = (d.channels[0], d.now[0]);
        let at = points.iter().position(|&p| p == ch.origin).unwrap();
        let want = [0.75, 0.5, 0.25, 0.5][at];
        assert!((now - want).abs() < 1e-3, "contact {}: {now} against {want}", ch.origin);
    }
}

/// How far a wrapping value went from `a` to `b`, the short way round.
fn wrapped(a: f32, b: f32) -> f32 {
    let d = b - a;
    d - d.round()
}

#[test]
#[ignore = "needs the game install"]
fn the_large_factorys_portal_quads_fade_by_their_word_and_the_open_ones_are_never_drawn() {
    use parkan_formats::mission;
    use parkan_world::assembly::Assembly;
    use parkan_world::models::{self, Portal};
    use parkan_world::textures::TextureStore;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut assembly = Assembly::new(&game).unwrap();
    let mut store = TextureStore::open(&game).unwrap();
    // `fr_b_plant` wears 87 `DEFAULT` and 16 `PORTAL_*` triangles: the black doorway a step
    // in front of each door, and the openings between its rooms (docs/24, "The doorways are
    // portal quads").
    let part = assembly
        .parts(mission::KIND_BUILDING, "UNITS\\BUILDS\\PLANT\\lplant01.dat")
        .into_iter()
        .next()
        .expect("the Large Factory's chassis");
    let loaded = assembly.mesh(&part.reference).expect("its mesh");
    let portals = models::portal_triangles(&loaded.mesh, &loaded.wear);
    assert_eq!(portals.iter().filter(|&&p| p).count(), 103, "its portal triangles");
    let model = models::build_model(
        &mut assembly,
        &mut store,
        mission::KIND_BUILDING,
        "UNITS\\BUILDS\\PLANT\\lplant01.dat",
    )
    .unwrap()
    .expect("the Large Factory");
    assert!(!model.groups.is_empty());
    // Its level 0 draws the doorways as gates and the green signs as signs, each by its batch
    // word (docs/24, "A building is drawn cell by cell through its portals"); the open ones,
    // the entrance on `o01` among them, are not drawn, and no portal material is drawn as
    // anything but a portal.
    let kinds: Vec<(String, Portal)> = model
        .groups
        .iter()
        .filter_map(|g| g.portal.map(|p| (g.look.material.to_ascii_uppercase(), p.kind)))
        .collect();
    assert!(kinds.iter().all(|(m, k)| (m == "DEFAULT") == (*k == Portal::Gate)), "{kinds:?}");
    let count = |kind| kinds.iter().filter(|(_, k)| *k == kind).count();
    assert_eq!((count(Portal::Gate), count(Portal::Sign)), (32, 4), "{kinds:?}");
    assert!(
        !model.groups.iter().any(|g| g.portal.is_none() && models::doorway(&g.look.material)),
        "a portal material drawn as no portal"
    );
    // A robot wears none at all, so nothing of it is dropped.
    let hero = assembly
        .parts(mission::KIND_UNIT, "UNITS\\UNITS\\BATTLE\\w_b_trk1.dat")
        .into_iter()
        .next()
        .expect("a battle unit's chassis");
    let hero = assembly.mesh(&hero.reference).expect("its mesh");
    assert!(models::portal_triangles(&hero.mesh, &hero.wear).is_empty());
}

/// A batch that wears `DEFAULT` with no portal bit is drawn as any batch is: black, its material
/// opaque and its texture black, and with the see-through bit it carries filed among the
/// see-through surfaces (docs/24, "A building is drawn cell by cell through its portals"). Three
/// trees carry 13 at their level 0, small pyramids and slivers of one triangle each.
#[test]
#[ignore = "needs the game install"]
fn a_trees_default_batches_without_the_portal_bit_are_drawn_black_and_see_through() {
    use parkan_formats::mission;
    use parkan_world::assembly::Assembly;
    use parkan_world::models;
    use parkan_world::textures::TextureStore;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut assembly = Assembly::new(&game).unwrap();
    let mut store = TextureStore::open(&game).unwrap();
    let mut drawn = Vec::new();
    for tree in ["s_tree_80", "s_tree_86", "s_tree_92"] {
        let model = models::build_model(&mut assembly, &mut store, mission::KIND_VEGETATION, tree)
            .unwrap()
            .unwrap_or_else(|| panic!("{tree}"));
        let black: Vec<&models::Group> =
            model.groups.iter().filter(|g| g.look.material.eq_ignore_ascii_case("DEFAULT")).collect();
        assert!(black.iter().all(|g| g.portal.is_none() && g.see_through && g.count == 3), "{tree}");
        // `Material.lib`'s flags-4 material: blended on alpha, a black diffuse, alpha 1.
        assert!(
            black.iter().all(|g| g.look.blend_mode == 4
                && g.look.still.diffuse == [0.0; 3]
                && g.look.still.alpha == 1.0),
            "{tree}"
        );
        drawn.push(black.len());
    }
    assert_eq!(drawn, [6, 1, 6]);
}

/// Every mission directory the install ships: the single and multiplayer ones and each
/// campaign's.
fn every_mission(game: &std::path::Path) -> Vec<std::path::PathBuf> {
    let root = gamedir::resolve(game, "MISSIONS").unwrap();
    let mut dirs: Vec<std::path::PathBuf> =
        std::fs::read_dir(&root).unwrap().flatten().map(|e| e.path()).collect();
    let campaigns = gamedir::resolve(game, "MISSIONS/CAMPAIGN").unwrap();
    for c in std::fs::read_dir(&campaigns).unwrap().flatten() {
        dirs.extend(std::fs::read_dir(c.path()).into_iter().flatten().flatten().map(|e| e.path()));
    }
    dirs.retain(|d| gamedir::resolve(d, "data.tma").is_some());
    dirs.sort();
    dirs
}

#[test]
#[ignore = "needs the game install"]
fn every_placed_buildings_basement_tiles_the_ring_between_its_contours() {
    use parkan_formats::{landmesh, mission};
    use parkan_world::assembly::Assembly;
    use parkan_world::basement;

    // docs/03, "The pieces are triangles of a constrained Delaunay triangulation": the band is
    // the ring between the outer contour, cut where it crosses the landscape's edges, and the
    // inner ring, and nothing else.
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut assembly = Assembly::new(&game).unwrap();
    let area = |ring: &[[f32; 2]]| {
        (0..ring.len())
            .map(|i| {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                f64::from(a[0]) * f64::from(b[1]) - f64::from(b[0]) * f64::from(a[1])
            })
            .sum::<f64>()
            .abs()
            / 2.0
    };
    let (mut buildings, mut tiled, mut on_mean) = (0, 0, 0);
    let mut tut_2 = Vec::new();
    for dir in every_mission(&game) {
        let raw = std::fs::read(gamedir::resolve(&dir, "data.tma").unwrap()).unwrap();
        let Ok(m) = mission::parse(&raw, &dir.display().to_string()) else { continue };
        let rings = basement::rings(&mut assembly, &m);
        if rings.is_empty() {
            continue;
        }
        let map = terrain::map_dir(&game, &m.map_path).unwrap();
        let land = landmesh::load(&gamedir::resolve(&map, "Land.msh").unwrap()).unwrap();
        for (inner, outer) in &rings {
            buildings += 1;
            let f = basement::footing(&land, inner, outer);
            let across: f64 = f
                .faces
                .iter()
                .map(|x| {
                    let [a, b, c] = x.triangle();
                    f64::from((b - a).truncate().perp_dot((c - a).truncate())) / 2.0
                })
                .sum();
            let ring: Vec<[f32; 2]> = inner.iter().map(|p| [p[0], p[1]]).collect();
            let want = area(&f.outline) - area(&ring);
            if (across - want).abs() < want * 1e-4 && f.faces.iter().all(|x| x.normal().z > 0.0) {
                tiled += 1;
            }
            // The building's base, its inner ring's first corner, against the mean height of
            // its cut contour (docs/03, "A building is set down on the mean of its contour").
            let edge = basement::contour(&land, outer, inner[0][2]);
            let mean = edge.iter().map(|p| p[2]).sum::<f32>() / edge.len() as f32;
            if (inner[0][2] - mean).abs() < 0.01 {
                on_mean += 1;
            }
            if dir.ends_with("Mission.02") && dir.parent().is_some_and(|p| p.ends_with("CAMPAIGN.00")) {
                tut_2.push((edge.len(), inner[0][2], mean));
            }
        }
    }
    assert_eq!((buildings, tiled), (167, 167), "every band tiles its ring");
    // 151 of the 167 placed buildings stand on the mean of their cut contour to a centimetre;
    // the other 16 are 8 of the 19 bridges and 8 buildings of four campaign missions. The
    // mean of the ring's corners alone does not: Tut_2's generator stands 1.87 off it.
    assert_eq!(on_mean, 151, "{tut_2:?}");
    // Tut_2's Large Factory, Outpost and Generator: 29, 24 and 40 corners on the cut contour,
    // each standing on its mean.
    assert_eq!(tut_2.iter().map(|t| t.0).collect::<Vec<_>>(), vec![29, 24, 40], "{tut_2:?}");
    assert!(tut_2.iter().all(|&(_, base, mean)| (base - mean).abs() < 0.01), "{tut_2:?}");
}

/// The height a building's own collision pass drops a bubble contact under
/// (`Control.dll:0x1001d846`) is the lowest corner of its cut outer contour, the minimum the
/// insertion keeps beside its mean (`Terrain.dll:0x10010f55`-`0x10010f79`) and hands to
/// `IBasement` slot 6 (`0x10014654`). Measured over the 167 placed buildings: it lies at or under
/// the building's base, its inner ring's first corner, on 163, a median 1.11 under and at most
/// 11.78; three stand above it by under a centimetre and one bridge of Campaign 2's first
/// mission, on its file height, by 1.00. The construction sphere's centre stands over it by more
/// than a millimetre on 136 and within one on the other 31, buildings on level ground whose ring
/// lies at the model's origin: the drop takes the sphere's lower half or more and leaves its
/// dome.
#[test]
#[ignore = "needs the game install"]
fn every_placed_buildings_bubble_floor_is_its_lowest_contour_corner() {
    use parkan_formats::{landmesh, mission};
    use parkan_world::assembly::Assembly;
    use parkan_world::basement;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut assembly = Assembly::new(&game).unwrap();
    let mut under: Vec<f32> = Vec::new();
    let (mut over_centre, mut at_centre) = (0, 0);
    for dir in every_mission(&game) {
        let raw = std::fs::read(gamedir::resolve(&dir, "data.tma").unwrap()).unwrap();
        let Ok(m) = mission::parse(&raw, &dir.display().to_string()) else { continue };
        if !m.objects.iter().any(|o| o.kind == mission::KIND_BUILDING) {
            continue;
        }
        let map = terrain::map_dir(&game, &m.map_path).unwrap();
        let land = landmesh::load(&gamedir::resolve(&map, "Land.msh").unwrap()).unwrap();
        for o in m.objects.iter().filter(|o| o.kind == mission::KIND_BUILDING) {
            let Some((inner, outer)) = basement::plan(&mut assembly, &o.path) else { continue };
            let floor = basement::lowest_contour(&land, &inner, &outer, o.position, o.rotation).unwrap();
            under.push(o.position[2] + inner[0][2] - floor);
            let mine = o.path.to_ascii_lowercase().contains("mine");
            let (centre, _) = parkan_world::construction::construction_sphere(&outer, mine).unwrap();
            let height = o.position[2] + centre.z - floor;
            if height > 1e-3 {
                over_centre += 1;
            } else if height > -1e-3 {
                at_centre += 1;
            }
        }
    }
    under.sort_by(f32::total_cmp);
    let median = under[under.len() / 2];
    assert_eq!(under.len(), 167);
    assert_eq!(under.iter().filter(|&&d| d >= 0.0).count(), 163, "{under:?}");
    assert!((under[0] + 1.0).abs() < 0.01 && under[1] > -0.01, "{under:?}");
    assert!((median - 1.11).abs() < 0.01 && (under[166] - 11.78).abs() < 0.01, "{median} {under:?}");
    assert_eq!((over_centre, at_centre), (136, 31), "and none under it");
}

#[test]
#[ignore = "needs the game install"]
fn mission_02s_large_factory_cuts_the_ground_from_under_it_and_lets_the_hero_through_its_doorway() {
    let (mut play, _) = mission_02_play();
    // Over the pod the landscape is gone: the ground there is the factory's pod floor, 12.4
    // under its base, not Tut_2's sand at 151.7 (docs/03, "Placing a building cuts the
    // landscape").
    let under = play.ground.below(391.28, 740.08, 145.0).expect("a floor under the pod");
    assert_eq!(under.solid.map(|s| s.0), Some(0), "{under:?}");
    assert!((under.point.z - 139.35).abs() < 0.5, "{under:?}");
    assert!(play.ground.cut(391.28, 740.08) && !play.ground.cut(300.0, 556.0));
    // Walked at the entrance, the hero goes through its black doorway into the hall: the door
    // starts opening once the hero's sphere reaches the leaf's capsule, 7.7 wide across the
    // doorway, and is open 2.25 s on (docs/24, "Walking into a building").
    assert!(play.stand_at(395.8, 915.0, 3.117));
    play.hero.key("SCAN_W", true);
    for _ in 0..(7 * 60) {
        play.hero.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let at = play.hero.walker.body.position;
    assert!(at.y < 860.0, "in the hall, past the door at 877: {at}");
    assert_eq!(play.hero.walker.ground.and_then(|h| h.solid).map(|s| s.0), Some(0));
}

#[test]
#[ignore = "needs the game install"]
fn mission_02s_large_factory_runs_its_load_group_smoke_screens_and_lamps_on_their_points() {
    use parkan_world::building_fx::On;
    use parkan_world::fx::Owner;

    let (play, _) = mission_02_play();
    let t = play.factories.first().expect("the Large Factory").target;
    let b = play.building_effects.iter().find(|b| b.target == t).expect("its load group");
    let named = |prefix: &str| b.effects.iter().filter(|e| e.name.starts_with(prefix)).count();
    assert_eq!(
        (named("smoke_fr_02"), named("f_pict_"), named("f_recharge_r"), named("door_")),
        (3, 22, 2, 6),
        "docs/13, \"A building's load group\""
    );
    let lamps = named("f_signlight") + named("f_smalllight") + named("f_blinklight");
    assert_eq!(lamps, 17);
    // The smokes hang on the chimneys' points 122–130, the screens on 0–21.
    let smoke: Vec<On> = b.effects.iter().filter(|e| e.name == "smoke_fr_02").map(|e| e.on).collect();
    assert_eq!(
        smoke,
        vec![On::Points([122, 123, 124]), On::Points([125, 126, 127]), On::Points([128, 129, 130])]
    );
    // Every one of them is running, placed on the building.
    let part = &play.battle.combat.targets[t].parts[b.part];
    let centre = play.battle.combat.targets[t].position;
    for e in &b.effects {
        let frame = b.frame(part, e.on).expect("its points resolve");
        assert!(frame.origin.distance(centre) < 150.0, "{} at {}", e.name, frame.origin);
        let running = play.fx.instances.iter().filter(|(o, _)| *o == Owner::Building(t, e.id)).count();
        assert_eq!(running, 1, "{} is started once", e.name);
    }
    // The chimneys stand above the building's roof.
    let smoke_at = b.frame(part, smoke[0]).unwrap().origin;
    assert!(smoke_at.z > centre.z + 40.0, "a chimney's smoke at {smoke_at}");
}

/// The Large Factory's chimney light shimmers on every pass while it is drawn, and every 100 ms
/// while it is not (docs/11, "A light's jitter is five draws an update"). `smoke_fr_02`'s light
/// is (2, 2, 0.5) with a jitter of (1, 1, 0.2), redrawn on each update the manager lets through:
/// every pass after a draw has set the instance's flag `0x40` (`Effect.dll:0x10007de5`,
/// `0x1000817a`), and otherwise once 100 ms have passed (`0x100081a7`).
#[test]
#[ignore = "needs the game install"]
fn mission_02s_chimney_light_shimmers_every_pass_while_drawn_and_every_100_ms_unseen() {
    use parkan_world::fx::Owner;

    let (mut play, _) = mission_02_play();
    let t = play.factories.first().expect("the Large Factory").target;
    let b = play.building_effects.iter().find(|b| b.target == t).expect("its load group");
    let id = b.effects.iter().find(|e| e.name == "smoke_fr_02").expect("a chimney's smoke").id;
    let lit = |play: &parkan_world::play::Play| {
        let (_, l) = (play.fx.owned_lights(play.hero.time_ms).into_iter())
            .find(|(o, _)| *o == Owner::Building(t, id))
            .expect("the chimney's light is on");
        (l.colour, l.range)
    };
    let tick = 1000.0 / 60.0;
    let mut drawn = vec![lit(&play)];
    for _ in 0..12 {
        let eye = play.hero.eye().position;
        let _ = play.sprites(eye);
        play.tick(tick, [0.0; 2]);
        drawn.push(lit(&play));
    }
    let every = drawn.windows(2).filter(|w| w[0] != w[1]).count();
    assert_eq!(every, 12, "a new shade of the chimney's light on each of twelve drawn passes");
    let spread =
        drawn.iter().map(|(c, _)| c.x).fold((f32::MAX, f32::MIN), |(lo, hi), r| (lo.min(r), hi.max(r)));
    assert!(spread.0 >= 1.5 && spread.1 <= 2.5 && spread.1 - spread.0 > 0.2, "red 2 ± 0.5: {spread:?}");

    // Undrawn: past the 50 ms the last draw left, a new draw once 100 ms are up, six or seven
    // ticks apart as the 1/60 s steps land on either side of it.
    let mut unseen = vec![lit(&play)];
    for _ in 0..60 {
        play.tick(tick, [0.0; 2]);
        unseen.push(lit(&play));
    }
    let changed: Vec<usize> = (1..unseen.len()).filter(|&i| unseen[i] != unseen[i - 1]).collect();
    let gaps: Vec<usize> = changed.windows(2).map(|w| w[1] - w[0]).skip_while(|&g| g == 1).collect();
    assert!(!gaps.is_empty() && gaps.iter().all(|&g| g == 6 || g == 7), "{changed:?}");
}

/// A chimney's puff leaves orange and is black a quarter of a second on, and its plume is the
/// size the recording shows (docs/07, "How a material reaches the device"). `fire_smoke`'s
/// track steps through 26 of `DUST.0`'s cells, the first five of them the orange flame row and
/// the rest the black smoke rows, and an effect sprite plays it from its own start; before, it
/// drew the first cell for ever, so the whole plume was orange.
#[test]
#[ignore = "needs the game install"]
fn a_chimneys_puff_leaves_orange_turns_black_and_its_plume_is_the_recordings_size() {
    use parkan_world::textures::TextureStore;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (mut play, _) = mission_02_play();
    let mut store = TextureStore::open(&game).unwrap();
    play.fx.resolve_looks(&mut store).unwrap();
    let t = play.factories.first().expect("the Large Factory").target;
    let b = play.building_effects.iter().find(|b| b.target == t).expect("its load group");
    let part = &play.battle.combat.targets[t].parts[b.part];
    let chimney = b
        .effects
        .iter()
        .find(|e| e.name == "smoke_fr_02")
        .and_then(|e| b.frame(part, e.on))
        .expect("a chimney's frame");
    for _ in 0..(10 * 60) {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }

    // The cell a look draws, as the mean of its texture's pixels weighted by their alpha.
    let colour = |look: usize| {
        let l = play.fx.looks[look];
        let tex = &store.textures[l.texture.expect("fire_smoke's texture")];
        let (w, h) = (tex.width as f32, tex.height as f32);
        let [u0, v0, du, dv] = l.cell;
        let (x0, y0) = ((u0 * w) as u32, (v0 * h) as u32);
        let (x1, y1) = (((u0 + du) * w) as u32, ((v0 + dv) * h) as u32);
        let rgba = &tex.levels[0];
        let (mut sum, mut weight) = ([0.0f32; 3], 0.0f32);
        for y in y0..y1 {
            for x in x0..x1 {
                let i = ((y * tex.width + x) * 4) as usize;
                let a = f32::from(rgba[i + 3]) / 255.0;
                for c in 0..3 {
                    sum[c] += f32::from(rgba[i + c]) * a;
                }
                weight += a;
            }
        }
        sum.map(|c| c / weight.max(1e-6))
    };

    let mut smoke: Vec<(usize, parkan_sim::effects::Sprite)> = play
        .sprites(play.hero.eye().position)
        .into_iter()
        .filter(|(_, s)| s.material.eq_ignore_ascii_case("fire_smoke"))
        .filter(|(_, s)| s.centre.distance(chimney.origin) < 60.0 || s.age_ms < 100.0)
        .collect();
    assert!(smoke.len() > 20, "a plume of {} puffs", smoke.len());
    smoke.sort_by(|a, b| a.1.age_ms.total_cmp(&b.1.age_ms));

    // The youngest puff is on the flame row, warm and bright; one 250 ms old is on a smoke row.
    let young = colour(smoke[0].0);
    assert!(young[0] > 180.0 && young[0] > young[2] * 1.5, "the flame is orange: {young:?}");
    let (old, age) = smoke
        .iter()
        .find(|(_, s)| s.age_ms > 250.0)
        .map(|&(look, ref s)| (colour(look), s.age_ms))
        .expect("a puff older than 250 ms");
    assert!(old.iter().all(|&c| c < 90.0), "black smoke {age:.0} ms on: {old:?}");

    // The plume: 50 ± 15 m over the chimney, each puff's far end jittered by ±half of +120's
    // 30 as it leaves, and 10 to 30 m across, as lerp(+88, +100) and lerp(+136, +148) give in
    // metres.
    let over = |s: &parkan_sim::effects::Sprite| s.centre.z - chimney.origin.z;
    let top = smoke.iter().map(|(_, s)| over(s)).fold(f32::MIN, f32::max);
    let widths: Vec<f32> = smoke.iter().map(|(_, s)| s.width).collect();
    assert!((0.0..=65.5).contains(&top) && top > 45.0, "the plume stands {top:.1} m over it");
    assert!(
        widths.iter().all(|&w| (9.5..=30.5).contains(&w)),
        "10 to 30 m across: {:.1}..{:.1}",
        widths.iter().copied().fold(f32::MAX, f32::min),
        widths.iter().copied().fold(f32::MIN, f32::max)
    );
}

#[test]
#[ignore = "needs the game install"]
fn mission_01s_bridges_start_their_signal_lights() {
    use parkan_world::fx::Owner;

    let (play, m) = mission_01_play();
    let bridges: Vec<_> = play
        .building_effects
        .iter()
        .filter(|b| {
            m.objects[play.battle.placed[b.target].object].path.to_ascii_lowercase().contains("bridge")
        })
        .collect();
    // Both `m_bridge.dat` placements run `fr_m_brige.ctl`'s load group: two green and two red
    // signal lights and a small red light (its sphere effects are construction's).
    assert_eq!(bridges.len(), 2, "Mission 01's bridges have load groups");
    for b in bridges {
        let names: Vec<&str> = b.effects.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(
            names,
            ["f_signlight_g", "f_signlight_g", "f_signlight_r", "f_signlight_r", "f_smalllight_r"]
        );
        for e in &b.effects {
            assert!(play.fx.instances.iter().any(|(o, _)| *o == Owner::Building(b.target, e.id)));
        }
    }
    // A pylon's lamp seen from beside it draws depth-tested, so the pylon's own faces cut it
    // (docs/11, "A beacon light's glow": a beacon has no bit-8 emitter, and the pass argument
    // its flag 0x800 waits for decides whether it draws at all, never its depth state); from
    // under the deck its tested point is hidden and it draws nothing.
    let mut play = play;
    let game = gamedir::find(None).unwrap();
    play.fx.resolve_looks(&mut TextureStore::open(&game).unwrap()).unwrap();
    for _ in 0..60 {
        play.tick(1000.0 / 60.0, [0.0, 0.0]);
    }
    let lamp = glam::Vec3::new(775.4, 590.4, 24.3);
    let near = |eye: glam::Vec3| {
        play.sprites(eye)
            .into_iter()
            .filter(|(_, s)| s.material.eq_ignore_ascii_case("lamp") && s.centre.distance(lamp) < 1.0)
            .map(|(_, s)| s.overlay)
            .collect::<Vec<_>>()
    };
    assert_eq!(near(glam::Vec3::new(766.0, 583.0, 21.0)), [false], "in view, depth-tested");
    assert!(near(glam::Vec3::new(790.0, 600.0, 5.0)).is_empty(), "hidden under the bridge");
}

#[test]
#[ignore = "needs the game install"]
fn mission_02s_large_factorys_lit_batches_take_its_256_lightmap_page() {
    use parkan_formats::mission;
    use parkan_world::assembly::Assembly;
    use parkan_world::textures::TextureStore;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut assembly = Assembly::new(&game).unwrap();
    let mut store = TextureStore::open(&game).unwrap();
    let model = parkan_world::models::build_model(
        &mut assembly,
        &mut store,
        mission::KIND_BUILDING,
        "UNITS\\BUILDS\\PLANT\\lplant01.dat",
    )
    .unwrap()
    .expect("the Large Factory");
    let lit: Vec<_> = model.groups.iter().filter(|g| g.lightmap.is_some()).collect();
    assert!(!lit.is_empty(), "its lit batches");
    let pages: std::collections::BTreeSet<usize> = lit.iter().filter_map(|g| g.lightmap).collect();
    assert_eq!(pages.len(), 1, "one page for the whole building");
    let page = &store.textures[*pages.first().unwrap()];
    assert_eq!(
        (page.name.to_ascii_lowercase().as_str(), page.width, page.height),
        ("fr_b_plant_00.0", 256, 256)
    );
    // Stream 18's coordinates reach the lit batches' vertices, inside the page.
    let reached: Vec<[f32; 2]> = lit
        .iter()
        .flat_map(|g| model.indices[g.start as usize..(g.start + g.count) as usize].iter())
        .map(|&i| model.vertices[i as usize].lightmap)
        .collect();
    assert!(reached.iter().all(|uv| (0.0..=1.0).contains(&uv[0]) && (0.0..=1.0).contains(&uv[1])));
    assert!(reached.iter().any(|uv| uv[0] > 0.0 || uv[1] > 0.0));
    // A unit's batches stay unlit.
    let hero = parkan_world::models::build_model(
        &mut assembly,
        &mut store,
        mission::KIND_UNIT,
        "UNITS\\UNITS\\HERO\\tut2_p.dat",
    )
    .unwrap()
    .expect("the hero");
    assert!(hero.groups.iter().all(|g| g.lightmap.is_none()));
}

#[test]
#[ignore = "needs the game install"]
fn a_start_flagged_building_keeps_its_mission_height_and_the_rest_stand_on_their_contours_mean() {
    use parkan_formats::{landmesh, mission};
    use parkan_world::assembly::Assembly;
    use parkan_world::basement;

    // docs/04, "The start flag keeps a building at its file height": the insertion sets a
    // building down on the mean of its cut contour only while `IBuilding` slot 13 answers 1
    // (`Terrain.dll:0x100147cc`), and the start flag makes it 2.
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut assembly = Assembly::new(&game).unwrap();
    let mut tally = std::collections::BTreeMap::<(bool, bool), usize>::new();
    let mut flagged_off = Vec::new();
    for dir in every_mission(&game) {
        let raw = std::fs::read(gamedir::resolve(&dir, "data.tma").unwrap()).unwrap();
        let Ok(m) = mission::parse(&raw, &dir.display().to_string()) else { continue };
        let rings = basement::rings(&mut assembly, &m);
        if rings.is_empty() {
            continue;
        }
        let map = terrain::map_dir(&game, &m.map_path).unwrap();
        let land = landmesh::load(&gamedir::resolve(&map, "Land.msh").unwrap()).unwrap();
        let buildings: Vec<_> = m.objects.iter().filter(|o| o.kind == mission::KIND_BUILDING).collect();
        assert_eq!(buildings.len(), rings.len());
        for (o, (inner, outer)) in buildings.iter().zip(&rings) {
            let edge = basement::contour(&land, outer, inner[0][2]);
            let mean = edge.iter().map(|p| p[2]).sum::<f32>() / edge.len() as f32;
            let off = inner[0][2] - mean;
            let flagged = o.tail.0 != 0;
            *tally.entry((flagged, off.abs() < 0.01)).or_default() += 1;
            if flagged && off.abs() >= 0.01 {
                flagged_off.push(off.abs());
            }
        }
    }
    // 150 of the 154 unflagged buildings stand on their mean to a centimetre, and the other
    // four within 0.14; 12 of the 13 flagged stand off it, 0.2 to 5.2, and the one that does
    // not, Tut_1's bridge half, stands 0.004 off by its authoring.
    assert_eq!(
        tally,
        [((false, false), 4), ((false, true), 150), ((true, false), 12), ((true, true), 1)].into(),
    );
    assert!(flagged_off.iter().all(|&d| (0.2..5.2).contains(&d)), "{flagged_off:?}");
}

/// An object's emblem is its clan's: each game frame a building's record and a unit's write
/// the clan's sign into the object's control system as its material track
/// (`iron3d.dll:0x10033072`, `0x10075727`), and a single-player game gives clan *i* sign *i*
/// (`0x100a2407`). `B_LBL_01` on a building and `R_LBL_01` on a robot name cells 0, 6, 5, 4,
/// 3, 2, 1 and 7 of `PG27` on their eight tracks. *Seen* in Part 6.5 of the let's play: C03
/// M02's Enemy 1 Medium Mine wears cell 6, a filled triangle over a bar, and the player's
/// Small Bunker cell 0, the arrow (docs/07, "Who picks an object mesh's material track").
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_buildings_and_units_wear_their_clans_insignia() {
    use parkan_formats::mission::{KIND_BUILDING, KIND_UNIT};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut store = TextureStore::open(&game).unwrap();
    let grid = |c: usize| [(c % 4) as f32 * 0.25, (c / 4) as f32 * 0.25, 0.25, 0.25];
    for material in ["B_LBL_01", "R_LBL_01"] {
        let cells: Vec<[f32; 4]> =
            (0..8).map(|track| store.look_on_track(material, track).unwrap().still.cell).collect();
        assert_eq!(cells, [0, 6, 5, 4, 3, 2, 1, 7].map(grid), "{material}");
        assert_eq!(store.look_on_track(material, 0).unwrap(), store.look(material).unwrap());
        // A track the material has not got is track 0 (`World3D.dll:0x1000322f`).
        assert_eq!(store.look_on_track(material, 8).unwrap(), store.look(material).unwrap());
    }
    // A one-track skin is the same on every clan's track.
    assert_eq!(store.look_on_track("HLP_RAY_R", 1).unwrap(), store.look("HLP_RAY_R").unwrap());

    let play = campaign_play(gamedir::C03_MISSION_02);
    let unit = |id: u32| play.units.iter().position(|u| u.logical_id == id as i32).expect("a placed object");
    assert_eq!(play.insignia(unit(0x8000_0006)), 1, "Enemy 1's Medium Mine");
    assert_eq!(play.insignia(unit(0x8000_0001)), 0, "the player's Small Bunker");
    // Raid 1's MWW-4 Warrior is Enemy 2's, clan 2, and wears its sign: track 2, cell 5.
    assert_eq!(play.units[unit(15)].clan, Some(2));
    assert_eq!(play.insignia(unit(15)), 2, "a unit wears its clan's sign too");
    // Every unit and building wears its clan's index, and scenery, which has no record, 0.
    let mut worn = std::collections::BTreeMap::<(u32, usize), usize>::new();
    let mut whole = 0;
    for (t, u) in play.units.iter().enumerate() {
        let want = match u.kind {
            KIND_UNIT | KIND_BUILDING => u.clan.map_or(0, |c| c as usize),
            _ => 0,
        };
        assert_eq!(play.insignia(t), want, "target {t}");
        if matches!(u.kind, KIND_UNIT | KIND_BUILDING) {
            *worn.entry((u.kind, want)).or_default() += 1;
            // Whatever carries a sign is drawn node by node, the drawing that takes the
            // track: what is drawn whole, a bridge's half, wears none.
            let signed = play.battle.placed[t]
                .meshes
                .iter()
                .flat_map(|m| &m.wear.materials)
                .any(|m| matches!(m.to_ascii_uppercase().as_str(), "B_LBL_01" | "R_LBL_01"));
            assert!(play.drawn_by_node(t) || !signed, "target {t} of kind {} is drawn whole", u.kind);
            whole += usize::from(!play.drawn_by_node(t));
        }
    }
    eprintln!("C03 M02's units and buildings by sign: {worn:?}, {whole} drawn whole");
    assert!(worn.keys().any(|&(kind, sign)| kind == KIND_UNIT && sign == 2), "Enemy 2 has units: {worn:?}");
}

/// A capture changes the emblem with the owner: the record's clan is what its step writes
/// the track from, every game frame (docs/07, "Who picks an object mesh's material track";
/// docs/27, "Capture"). Mission 01's neutral warbots, taken by Enter, and Mission 02's
/// factory, taken at its pod, go to the player's sign and are handed to the drawing.
#[test]
#[ignore = "needs the game install"]
fn a_captured_warbot_and_a_captured_factory_wear_the_takers_insignia() {
    use parkan_world::models::{self, OnTrack};
    use parkan_world::play::Mode;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (before, _) = mission_01_play();
    let (mut play, bots) = mission_01_captured(false);
    let player = play.player_clan as usize;
    let mut store = TextureStore::open(&game).unwrap();
    for bot in [bots[0], bots[1]] {
        let neutral = before.insignia(bot);
        assert_ne!(neutral, player, "a neutral clan's sign is its own");
        assert_eq!(play.insignia(bot), player);
        assert!(play.reskinned.contains(&bot), "the drawing is told: {:?}", play.reskinned);
    }
    assert_eq!(play.insignia(bots[2]), before.insignia(bots[2]), "the hostile bot keeps its own");

    // `tut1_mf1`'s emblem batches, built on the neutral clan's track and worn again on the
    // player's, are what building them on the player's gives.
    let bot = bots[0];
    let neutral = before.insignia(bot);
    let mut emblems = 0;
    for loaded in &play.battle.placed[bot].meshes {
        for node in 0..loaded.mesh.nodes.len() {
            let on = |store: &mut TextureStore, track| {
                models::build_node(loaded, node, 0, 0, &mut OnTrack { skins: store, track }).unwrap()
            };
            let Some(mut model) = on(&mut store, neutral) else { continue };
            let wears = model.groups.iter().any(|g| g.look.material == "R_LBL_01");
            assert_eq!(model.wear_track(&mut store, player).unwrap(), wears, "node {node}");
            assert_eq!(model.groups, on(&mut store, player).unwrap().groups);
            emblems += usize::from(wears);
        }
    }
    assert!(emblems > 0, "the warbot carries R_LBL_01");
    play.reskinned.clear();

    // Mission 02's factory, from its pod (docs/27's table: it fires 4.5 s in).
    let (mut play, _) = mission_02_play();
    let w = &mut play.hero.walker;
    w.put(glam::Vec3::new(391.28, 740.08, 146.0));
    w.follow_ground(&play.ground);
    w.from = (w.body.position, w.body.yaw);
    let factory = play.buildings.iter().position(|b| b.doors.len() == 3).unwrap();
    let t = play.buildings[factory].target;
    let enemy = play.insignia(t);
    assert_ne!(enemy, play.player_clan as usize);
    let mut tick = 0;
    while play.mode() == Mode::OnFoot && tick < 600 {
        play.hero.update_input();
        play.tick(1000.0 / 60.0, [0.0; 2]);
        tick += 1;
    }
    assert_eq!(play.mode(), Mode::Factory(t));
    assert_eq!(play.insignia(t), play.player_clan as usize);
    assert_eq!(play.reskinned, vec![t]);
}

/// An explosion's point light falls on the landscape as the shade's light template, `LIGHT1`
/// out of `system.rlb`'s `shade.wea` (docs/11, "What a light does to a surface"): a winged SSM
/// bursting on C03 M02's ground lights the faces about it, each piece inside its light's range,
/// at a quarter of its colour's length, held at 2, as its alpha. The buildings' lamps, flagged
/// `0x20000000`, light nothing.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_blast_lights_the_ground_and_the_lamps_do_not() {
    use parkan_sim::effects::LIGHT_NOT_EMULATED;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut store = TextureStore::open(&game).unwrap();
    let mut play = campaign_play(gamedir::C03_MISSION_02);
    assert_eq!(play.fx.light_template.as_deref(), Some("LIGHT1"));
    play_for(&mut play, 0.5, |_| {});
    play.fx.resolve_looks(&mut store).unwrap();
    let eye = play.eye();
    let view = glam::Mat4::perspective_infinite_reverse_rh(1.0, 4.0 / 3.0, 0.5)
        * glam::Mat4::look_to_rh(eye.position, eye.forward, eye.up);
    let lamps = play.fx.lights(play.hero.time_ms);
    assert!(lamps.iter().all(|l| l.flags & LIGHT_NOT_EMULATED != 0), "only the buildings' lamps so far");
    assert!(
        play.light_discs(eye.position, view, &Default::default(), eye.fov_x).is_empty(),
        "and they light nothing"
    );

    let kind = play.battle.combat.kinds.iter().position(|k| k.name.eq_ignore_ascii_case("bm_m_04")).unwrap();
    let at = play.hero.walker.body.position + glam::Vec3::new(40.0, 0.0, 0.0);
    // A missile leaves at its shooter's velocity and thrusts to its top (docs/29, "The round's
    // start"): this one is dropped already at its 45 m/s, as one arriving would be, so that it
    // bursts inside the second the test plays rather than 2.4 s on.
    play.battle.combat.fire(
        kind,
        None,
        at + glam::Vec3::new(0.0, 0.0, 30.0),
        -glam::Vec3::Z,
        -glam::Vec3::Z * 45.0,
        1.0,
        None,
    );
    play_for(&mut play, 1.0, |_| {});
    play.fx.resolve_looks(&mut store).unwrap();
    let lights: Vec<_> = play.fx.lights(play.hero.time_ms).into_iter().filter(|l| l.flags == 0).collect();
    assert!(!lights.is_empty(), "the burst drives a point light the shade draws");
    let discs = play.light_discs(eye.position, view, &Default::default(), eye.fov_x);
    assert!(!discs.is_empty(), "which falls on the ground about it");
    let reach = lights.iter().map(|l| (l.position, l.range)).collect::<Vec<_>>();
    for d in &discs {
        assert_eq!(Some(d.look), play.fx.light_look);
        assert!(d.alpha > 0.0 && d.alpha <= 0.5, "a quarter of the colour's length, held at 2: {}", d.alpha);
        assert!(d.polygon.iter().all(|&(p, uv)| {
            (0.0..=0.99).contains(&uv[0])
                && (0.0..=0.99).contains(&uv[1])
                && reach.iter().any(|&(c, r)| p.distance(c) <= r * 1.5 + 1.0)
        }));
    }
}

/// The word the landscape's cell draw tests `0x200` on before it lays a light's disc over a face
/// is the face record's first dword, which the landscape's face query copies into its own block
/// at every ask (`Terrain.dll:0x1001a52c`–`0x1001a531`; docs/11, "What a light does to a
/// surface"): face field 0 low. Every face of the 33 maps carries the bit, where the same count
/// finds the bits that do vary on the faces docs/03 names them for.
#[test]
#[ignore = "needs the game install"]
fn every_landscape_face_carries_the_bit_that_lets_a_lights_disc_on() {
    use parkan_formats::landmesh;
    use parkan_world::play::LANDSCAPE_LIT;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let root = gamedir::resolve(&game, "DATA/MAPS").unwrap();
    let mut maps: Vec<std::path::PathBuf> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter_map(|e| gamedir::resolve(&e.path(), "Land.msh"))
        .collect();
    maps.sort();
    let (mut faces, mut lit, mut layered, mut water, mut bed) = (0, 0, 0, 0, 0);
    for path in &maps {
        let land = landmesh::load(path).unwrap();
        for f in &land.faces {
            faces += 1;
            lit += usize::from(f.flags & LANDSCAPE_LIT != 0);
            layered += usize::from(f.flags & 0x4 != 0);
            water += usize::from(f.flags & 0x8 != 0);
            bed += usize::from(f.flags & 0x2000 != 0);
        }
    }
    assert_eq!((maps.len(), faces), (33, 275_882));
    assert_eq!(lit, faces, "every face lets the disc on");
    assert_eq!((layered, water, bed), (32_450, 3_630, 6_102), "the control: the bits that vary");
}

/// A building's footing takes a light's disc as the ground does: the insertion writes its faces'
/// flags as `0x300` (`Terrain.dll:0x1000d9d8`), which carries the `0x200` the cell draw asks
/// (docs/11, "What a light does to a surface"). A rocket's burst, `exp_m_sh_roc`, whose light is a
/// kind 2 of 15 m falling to 5, set off over one of C03 M02's footings lays a disc in the plane of
/// a footing face.
#[test]
#[ignore = "needs the game install"]
fn a_flash_over_a_buildings_footing_lights_the_footing() {
    use parkan_sim::effects::Frame;
    use parkan_world::fx::Owner;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut store = TextureStore::open(&game).unwrap();
    let mut play = campaign_play(gamedir::C03_MISSION_02);
    play_for(&mut play, 0.5, |_| {});
    let footing: Vec<[glam::Vec3; 3]> =
        play.ground.cuts().iter().find(|c| !c.faces.is_empty()).expect("a footing").faces.clone();
    // The middle of the footing's largest face, a metre over it.
    let largest = footing
        .iter()
        .max_by(|a, b| {
            let area = |t: &[glam::Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]).length();
            area(a).total_cmp(&area(b))
        })
        .unwrap();
    let at = (largest[0] + largest[1] + largest[2]) / 3.0 + glam::Vec3::Z;
    // The burst's header scale is 0.5, so a size of 2 is the instance's scale of 1.
    let now = play.hero.time_ms;
    assert!(play.fx.start(
        Owner::World,
        "exp_m_sh_roc",
        Frame::along(at, glam::Vec3::X, 1.0),
        2.0,
        now,
        None
    ));
    play_for(&mut play, 0.05, |_| {});
    play.fx.resolve_looks(&mut store).unwrap();
    assert!(play.fx.lights(play.hero.time_ms).iter().any(|l| l.flags == 0), "the flash is lit");
    // A view that puts every corner at no depth leaves it where the disc lays it: the nudge
    // toward the eye is nothing there.
    let discs = play.light_discs(play.eye().position, glam::Mat4::ZERO, &Default::default(), 1.3);
    let on_footing = discs
        .iter()
        .filter(|d| {
            footing.iter().any(|t| {
                let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
                let (lo, hi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
                d.polygon.iter().all(|&(p, _)| {
                    (p - t[0]).dot(n).abs() < 0.05
                        && (lo.x - 0.05..=hi.x + 0.05).contains(&p.x)
                        && (lo.y - 0.05..=hi.y + 0.05).contains(&p.y)
                })
            })
        })
        .count();
    assert!(on_footing > 0, "a disc on the footing, of {} in all", discs.len());
}

/// C03 M02's two mines (docs/11, "What a light does to a surface"): `mineglow` hangs a blue light,
/// (0, 0, 0.9) with the terms (0, 1, 1), on each drill. It is a kind 7, flagged `0x20000000`,
/// which the landscape's emulation passes over and the shade's vertex lighter does not ask, so it
/// lights every vertex in its range -- the mine's own pillars and the underside of its platform,
/// purple over the red scene colour, as Part 6 of the let's play shows them (0:52-0:56). Its
/// range is the block's 7 times the length of the drill's frame, and the buildings' lamps, kind
/// 6, light their owner alone.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_mine_glow_lights_the_vertices_about_it_and_a_lamp_its_owner() {
    use glam::Vec3;
    use parkan_sim::effects::{LIGHT_NOT_EMULATED, LIGHT_OWNER_ONLY};
    use parkan_world::play::Lit;

    let mut play = campaign_play(gamedir::C03_MISSION_02);
    play_for(&mut play, 2.0, |_| {});
    let lights = play.vertex_lights();
    // A deflector's spark lights the same blue over a vane a few units long (docs/13, "A building's
    // load group"), so the glows are told by their range.
    let glows: Vec<_> = lights
        .iter()
        .filter(|v| v.light.flags == LIGHT_NOT_EMULATED && v.light.colour == Vec3::new(0.0, 0.0, 0.9))
        .filter(|v| v.light.range > 50.0)
        .collect();
    assert_eq!(glows.len(), 2, "a glow on each of the two mines");
    for glow in &glows {
        assert_eq!(glow.lit, Lit::Everything, "a kind 7 is not its owner's alone");
        assert_eq!(glow.light.attenuation, [0.0, 1.0, 1.0]);
        assert!(glow.light.range > 70.0, "7 along a drill tens of units long: {}", glow.light.range);
        // A pillar's face 3 units off and square to it takes nearly twice the colour: blue past
        // 1, which the lit colour holds, and no red or green.
        let lit = glow.light.diffuse_at(glow.light.position + Vec3::X * 3.0, Vec3::NEG_X);
        assert!(lit.z > 1.5 && lit.x == 0.0 && lit.y == 0.0, "{lit}");
        // A face turned away from it, and one past its range, take nothing.
        assert_eq!(glow.light.diffuse_at(glow.light.position + Vec3::X * 3.0, Vec3::X), Vec3::ZERO);
        let far = glow.light.position + Vec3::X * (glow.light.range + 1.0);
        assert_eq!(glow.light.diffuse_at(far, Vec3::NEG_X), Vec3::ZERO);
    }
    let lamps: Vec<_> =
        lights.iter().filter(|v| v.light.flags == LIGHT_OWNER_ONLY | LIGHT_NOT_EMULATED).collect();
    assert!(lamps.len() > 50, "the buildings' lamps: {}", lamps.len());
    assert!(lamps.iter().all(|v| v.lit != Lit::Everything), "each lights what it hangs on and no more");
    assert!(lamps.iter().filter(|v| matches!(v.lit, Lit::Target(_))).count() > 50, "a building, mostly");
    assert!(lamps.iter().any(|v| v.lit == Lit::Hero), "and the hero's helm light the hero");
}

/// C03 M02's two Large Factories are violet-blue on their roofs under the deflector they carry
/// (docs/11, "What a light does to a surface"; docs/13, "A building's load group"): the part's
/// own load group hangs two `deflector` sparks on its vanes, and each spark's light is a kind 7,
/// (0, 0, 0.9) with the terms (0, 1, 1), ranging 7 along the vane's 4.85 -- 33.9, over the whole
/// roof. Against the recording ("Part 6", -yNnsqudMzw, 1:37.7, briefing 55.4 s) the roof by Enemy
/// 1's deflector is (126, 13, 100) there and (125, 13, 101) here.
#[test]
#[ignore = "needs the game install"]
fn c03_m02s_large_factories_roofs_take_their_deflectors_blue_light() {
    use glam::Vec3;
    use parkan_sim::effects::LIGHT_NOT_EMULATED;
    use parkan_world::fx::Owner;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::C03_MISSION_02).unwrap();
    let m =
        parkan_formats::mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.02").unwrap();
    let mut play = campaign_play(gamedir::C03_MISSION_02);
    play_for(&mut play, 2.0, |_| {});
    let factories: Vec<usize> = (0..play.battle.placed.len())
        .filter(|&t| {
            m.objects[play.battle.placed[t].object].path.to_ascii_lowercase().ends_with("lplant01.dat")
        })
        .collect();
    assert_eq!(factories.len(), 2, "Enemy 1's and Enemy 2's");
    let now = play.hero.time_ms;
    for &t in &factories {
        let (centre, radius) = play.battle.combat.targets[t].agent_sphere;
        let sparks: Vec<_> = play
            .fx
            .owned_lights(now)
            .into_iter()
            .filter(|(o, l)| {
                matches!(o, Owner::Building(b, _) if *b == t) && l.colour == Vec3::new(0.0, 0.0, 0.9)
            })
            .collect();
        assert_eq!(sparks.len(), 2, "two sparks, one on each vane: {sparks:?}");
        for (owner, light) in &sparks {
            let Owner::Building(_, key) = owner else { unreachable!() };
            assert!(key >> 16 >= 1, "the part's group, not the building's own: {key:#x}");
            // Kind 7 lights everything in its reach, and the landscape takes no disc of it.
            assert_eq!(light.flags, LIGHT_NOT_EMULATED);
            assert_eq!(light.attenuation, [0.0, 1.0, 1.0]);
            assert!((light.range - 33.94).abs() < 0.05, "7 along a 4.85 vane: {}", light.range);
            assert!(light.position.distance(centre) < radius, "inside its own factory's sphere");
            // A roof face 5 m under it takes blue past 1, and red and green nothing.
            let lit = light.diffuse_at(light.position - Vec3::Z * 5.0, Vec3::Z);
            assert!(lit.z > 1.3 && lit.x == 0.0 && lit.y == 0.0, "{lit}");
        }
    }
}

/// A building's `0x800` sprites go when the camera looks away from it, and it keeps its lights:
/// the flag withholds a draw, and a light has none (docs/11, "Which draw reaches a unit's own
/// manager"). A debris block's particle is a lump past its life, in a real effect.
#[test]
#[ignore = "needs the game install"]
fn a_building_out_of_view_loses_its_flagged_sprites_and_keeps_its_lights() {
    use glam::{Mat4, Vec3};
    use parkan_formats::fxid::FX_PASS_ONLY;
    use parkan_world::fx::Owner;
    use parkan_world::textures::TextureStore;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (mut play, _) = mission_02_play();
    let mut store = TextureStore::open(&game).unwrap();
    play.fx.resolve_looks(&mut store).unwrap();
    for _ in 0..120 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let now = play.hero.time_ms;
    // A building that holds a flagged effect that draws, and the material one of them draws.
    let (t, name) = play
        .fx
        .instances
        .iter()
        .find_map(|(owner, i)| match owner {
            Owner::Building(t, _) if i.effect.header.flags & FX_PASS_ONLY != 0 => {
                let mut out = Vec::new();
                i.sprites(now, true, &mut out);
                out.first().map(|s| (*t, s.material.clone()))
            }
            _ => None,
        })
        .expect("a building's lamp");
    let (centre, radius) = play.battle.combat.targets[t].agent_sphere;
    let eye = centre + Vec3::new(radius + 40.0, 0.0, 10.0);
    let lens = Mat4::perspective_rh(1.7, 4.0 / 3.0, 0.5, 700.0);
    let through = |at: Vec3| {
        let view = Mat4::look_at_rh(eye, at, Vec3::Z);
        play.sprites_through(eye, lens * view)
            .into_iter()
            .filter(|(_, s)| s.material == name && s.centre.distance(centre) < radius + 30.0)
            .count()
    };
    let toward = through(centre);
    assert!(toward > 0, "its lamp from in front of it");
    assert_eq!(through(eye * 2.0 - centre), 0, "and none of the {toward} with the camera turned away");
    // Its lights are asked of the instances, and no camera comes into it.
    let mut lit = Vec::new();
    for (_, i) in play
        .fx
        .instances
        .iter()
        .filter(|(o, i)| o.target() == Some(t) && i.effect.header.flags & FX_PASS_ONLY != 0)
    {
        i.lights(now, &mut lit);
    }
    assert!(!lit.is_empty(), "the building's lamps light what is about them, seen or not");
}

/// A building the landscape's draw does not reach draws none of its sprites, `0x800` or not. The
/// draw walks the cells of the rectangle about the camera's five points, the eye and the far
/// rectangle's corners 700 along its forward axis, and an object filed in none of them is not
/// drawn at all (`Terrain.dll:0x1008c3a9`–`0x1008c484`, `0x1001b9f1`–`0x1001bc1f`, docs/11,
/// "Which draw reaches a unit's own manager"). So a chimney's smoke goes with its building when
/// the camera turns its back on it from more than a cell off, where the flag alone had kept it.
#[test]
#[ignore = "needs the game install"]
fn a_building_in_no_cell_the_landscape_walks_draws_none_of_its_sprites() {
    use glam::{Mat4, Vec3};
    use parkan_formats::fxid::FX_PASS_ONLY;
    use parkan_world::fx::{Grid, Owner};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (mut play, _) = mission_02_play();
    let mut store = TextureStore::open(&game).unwrap();
    play.fx.resolve_looks(&mut store).unwrap();
    for _ in 0..120 {
        play.tick(1000.0 / 60.0, [0.0; 2]);
    }
    let now = play.hero.time_ms;
    // A building with an effect the flag does not hold back, drawing now: a chimney's smoke,
    // `smoke_fr_02`, which carries no `0x800`.
    let (t, name) = play
        .fx
        .instances
        .iter()
        .find_map(|(owner, i)| match owner {
            Owner::Building(t, _) if i.effect.name == "smoke_fr_02" => {
                assert_eq!(i.effect.header.flags & FX_PASS_ONLY, 0);
                let mut out = Vec::new();
                i.sprites(now, true, &mut out);
                out.first().map(|s| (*t, s.material.clone()))
            }
            _ => None,
        })
        .expect("a building's smoke");
    let (centre, radius) = play.battle.combat.targets[t].agent_sphere;
    let cell = Grid::of(&play.ground.land).cell[0];
    // More than a cell off along +x from the sphere's square, so that no cell the building is
    // filed in is the eye's or beyond it.
    let eye = centre + Vec3::new(radius + 1.5 * cell, 0.0, 10.0);
    let lens = Mat4::perspective_rh(1.04, 4.0 / 3.0, 0.5, 700.0);
    let drawn = |at: Vec3| {
        let view = Mat4::look_at_rh(eye, at, Vec3::Z);
        play.sprites_through(eye, lens * view)
            .into_iter()
            .filter(|(_, s)| s.material == name && s.centre.distance(centre) < radius + 200.0)
            .count()
    };
    let toward = drawn(centre);
    assert!(toward > 0, "its smoke, looked at");
    assert_eq!(drawn(eye * 2.0 - centre), 0, "none of the {toward} with the camera's back to it");
}

/// `exp_Hgr_bul`, a bullet on the ground, fades its debris 1 -> 0 by the power 4 and lives a
/// quarter of its 1.5 s: past that its lumps are whole, four of them (docs/11, "Type 10 is a lump
/// of geometry").
#[test]
#[ignore = "needs the game install"]
fn a_shipped_debris_block_flies_on_whole_past_the_age_its_fade_reaches_0() {
    use glam::Vec3;
    use parkan_sim::effects::{Frame, Instance};
    use parkan_world::fx::Fx;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut fx = Fx::open(&game).unwrap();
    let template = fx.template("exp_Hgr_bul").expect("the effect");
    let i = Instance::new(template, Frame::along(Vec3::ZERO, Vec3::Z, 1.0), 1.0, 0.0, None, 7);
    let mut out = Vec::new();
    i.sprites(1000.0, true, &mut out);
    let lumps: Vec<_> = out.iter().filter(|s| !s.facets.is_empty()).collect();
    assert_eq!(lumps.len(), 4, "L00's four, a second into 1.5");
    assert!(lumps.iter().all(|s| s.alpha == 1.0 && s.material == "L00"));
}

/// The sparks of a cannon's round on metal, `exp_Mmt_bul`'s ten `splash_metal`, are a burst whose
/// `+4` is 1, which its load makes sprite mode 3: each is a streak along its own way out
/// (`Effect.dll:0x100019d0`, `0x10009575`), as Part 6's lie on the LTW-34 it hits at 48:06, three
/// of them 132, 112 and 60 degrees up while they go 131, 113 and 58 (docs/11, "Sprite modes").
/// openparkan drew the ten alike, each along the effect's first axis. The smoke of a missile on
/// stone, `exp_b_st_mis`'s, is a burst in mode 0 and faces the eye in the effect's frame: about the
/// ground's normal, lower than it is wide.
#[test]
#[ignore = "needs the game install"]
fn a_hits_sparks_lie_along_their_own_ways_out_and_its_smoke_faces_the_eye() {
    use glam::Vec3;
    use parkan_sim::effects::{Frame, Instance, Sprite};
    use parkan_world::fx::Fx;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut fx = Fx::open(&game).unwrap();
    let mut drawn = |name: &str, material: &str, normal: Vec3, eye: Vec3| -> [Vec<Sprite>; 2] {
        let template = fx.template(name).expect("the effect");
        let mut i = Instance::new(template, Frame::along(Vec3::ZERO, normal, 1.0), 1.0, 0.0, None, 7);
        // Drawn at 60 Hz for a fifth of a second; the last frame and the one before it.
        [11, 12].map(|end| {
            let mut out = Vec::new();
            for frame in if end == 11 { 0..=11 } else { 12..=12 } {
                let now = f64::from(frame) * 1000.0 / 60.0;
                i.update(now);
                i.drawn_at(now, &[0]);
                out.clear();
                i.sprites_from(now, Some(eye), true, &mut out);
            }
            out.retain(|s| s.material.eq_ignore_ascii_case(material));
            out
        })
    };

    let [before, sparks] = drawn("exp_Mmt_bul", "splash_metal", -Vec3::X, Vec3::new(-12.0, 0.0, 1.0));
    assert_eq!((before.len(), sparks.len()), (10, 10));
    let ways: Vec<Vec3> = (before.iter().zip(&sparks))
        .map(|(before, s)| {
            let [along, across, _] = s.matrix.expect("a matrix of its own");
            let way = (s.centre - before.centre).normalize();
            assert!(along.normalize().dot(way) > 0.999, "{along} on its way {way}");
            assert!(along.length() > 2.0 * across.length(), "a streak: {along} by {across}");
            way
        })
        .collect();
    let off = ways.iter().filter(|way| way.dot(-Vec3::X) < 0.94).count();
    assert!(off >= 5, "most go more than 20 degrees off the effect's first axis: {ways:?}");

    let [_, mut smoke] = drawn("exp_b_st_mis", "smoke_dark", Vec3::Z, Vec3::new(-40.0, 0.0, 0.0));
    // The twelve that spread on the ground; another block's go up from it.
    smoke.retain(|s| s.centre.z.abs() < 1e-3);
    assert_eq!(smoke.len(), 12);
    let (mut wide, mut tall) = (0.0, 0.0);
    for s in &smoke {
        let m = s.matrix.expect("a matrix of its own");
        // The two sides of the square, whichever of them the frame stands up.
        let (up, across) = if m[0].z.abs() > m[1].z.abs() { (m[0], m[1]) } else { (m[1], m[0]) };
        assert!(up.normalize().z.abs() > 0.99 && across.normalize().z.abs() < 0.1, "{up} {across}");
        wide += across.length();
        tall += up.length();
    }
    assert!(wide > 1.5 * tall, "2 to 7 across against 1 to 3 up: {wide} and {tall}, summed");
}

/// A lump falls and turns by the draws that reach it, and they reach an instance only inside the
/// drawing camera's planes (`Effect.dll:0x10001525`, `0x1000bc49`, `0x10007e0a`–`0x10007e7b`):
/// `exp_b_be`'s twenty `L22` lumps, a second on Mission 01 with the camera on them and with its
/// back to them.
#[test]
#[ignore = "needs the game install"]
fn a_lump_out_of_view_neither_falls_nor_turns_and_one_in_view_does() {
    use glam::{Mat4, Vec3};
    use parkan_sim::effects::Frame;
    use parkan_world::fx::Owner;

    let (play, _) = mission_01_play();
    let hero = play.hero.eye().position;
    let at = hero + Vec3::new(0.0, 30.0, 5.0);
    let lens = Mat4::perspective_rh(1.04, 4.0 / 3.0, 0.5, 700.0);
    let run = |toward: Vec3| {
        let mut play = play.clone();
        play.fx.instances.clear();
        assert!(play.fx.start(
            Owner::World,
            "exp_b_be",
            Frame::along(at, Vec3::Z, 1.0),
            1.0,
            play.hero.time_ms,
            None
        ));
        let view_proj = lens * Mat4::look_at_rh(hero, toward, Vec3::Z);
        for _ in 0..60 {
            play.tick(1000.0 / 60.0, [0.0; 2]);
            let drawn = play.effects_drawn(hero, view_proj, None, |_| false);
            play.fx.drawn(play.hero.time_ms, &drawn);
        }
        let now = play.hero.time_ms;
        let mut out = Vec::new();
        for (_, i) in &play.fx.instances {
            i.sprites(now, true, &mut out);
        }
        let lumps = out.into_iter().filter(|s| !s.facets.is_empty());
        lumps.map(|s| (s.centre, s.facets.len(), s.facets[0].corners[0] - s.centre)).collect::<Vec<_>>()
    };
    let (seen, behind) = (run(at), run(hero * 2.0 - at));
    assert_eq!((seen.len(), behind.len()), (20, 20));
    // The same lumps, at the same places along their channels: the ones looked at have fallen
    // for a second at the block's +140 of 1.5, 1.5 × 10 ÷ 2 = 7.5 m, and the ones behind not at
    // all.
    let fell: Vec<f32> = seen.iter().zip(&behind).map(|(s, b)| b.0.z - s.0.z).collect();
    assert!(fell.iter().all(|&f| (f - 7.5).abs() < 0.3), "{fell:?}");
    // A tetrahedron does not spin, and the larger shapes do: those looked at have turned, and
    // the same ones behind stand as they left.
    let spinning: Vec<_> = seen.iter().zip(&behind).filter(|(s, _)| s.1 > 4).collect();
    assert!(!spinning.is_empty(), "among twenty, one in eight is not a tetrahedron");
    assert!(spinning.iter().all(|(s, b)| s.2.distance(b.2) > 1e-4), "{spinning:?}");
    assert!(seen.iter().zip(&behind).filter(|(s, _)| s.1 == 4).all(|(s, b)| s.2.distance(b.2) < 1e-5));
}

/// A lump draws opaque whatever its material says: its draw writes blend mode 0 into the block
/// it hands the shade (`Effect.dll:0x1000bdd5`). `exp_b_al_las_g`'s lumps are `NE_Gibs_Aln`,
/// which says 4, and the effect's `water_drop_r` drops, which say 4 too, keep it (docs/07,
/// "How a material draws is in the archive directory").
#[test]
#[ignore = "needs the game install"]
fn a_lump_draws_opaque_whatever_its_material_says() {
    use glam::Vec3;
    use parkan_sim::effects::Frame;
    use parkan_world::fx::{Fx, LUMP_BLEND_MODE, Owner};
    use parkan_world::textures::TextureStore;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut fx = Fx::open(&game).unwrap();
    assert!(fx.start(Owner::World, "exp_b_al_las_g", Frame::along(Vec3::ZERO, Vec3::Z, 1.0), 1.0, 0.0, None));
    fx.resolve_looks(&mut TextureStore::open(&game).unwrap()).unwrap();
    let drawn = fx.sprites(200.0, Vec3::new(0.0, -40.0, 10.0), |_| true);
    let mode = |lump: bool, material: &str| {
        drawn
            .iter()
            .filter(|(_, s)| s.facets.is_empty() != lump && s.material.eq_ignore_ascii_case(material))
            .map(|&(look, _)| fx.looks[look].blend_mode)
            .collect::<Vec<_>>()
    };
    let lumps = mode(true, "NE_Gibs_Aln");
    assert!(!lumps.is_empty(), "the lumps are drawn");
    assert!(lumps.iter().all(|&m| m == LUMP_BLEND_MODE), "{lumps:?}");
    let drops = mode(false, "water_drop_r");
    assert!(!drops.is_empty() && drops.iter().all(|&m| m == 4), "the control keeps its own: {drops:?}");
}

/// What every placed building's insertion leaves for a walk (docs/03, "Placing a building cuts
/// the landscape"; `parkan_sim::insertion`): the faces each outer contour runs through, in the
/// mission's order over the landscape the ones before it left, are taken out and their pieces
/// outside it laid in, the footing between the contour so cut and the inner ring is laid beside
/// them, and every link is answered from the other side.
#[test]
#[ignore = "needs the game install"]
fn every_placed_buildings_insertion_lays_its_pieces_and_its_footing_linked_both_ways() {
    use parkan_formats::{landmesh, mission};
    use parkan_sim::ground::Ground;
    use parkan_sim::insertion::FaceId;
    use parkan_world::assembly::Assembly;
    use parkan_world::basement;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut assembly = Assembly::new(&game).unwrap();
    let (mut buildings, mut gone, mut pieces, mut footing, mut unclosed, mut links) = (0, 0, 0, 0, 0, 0);
    let mut recut = 0;
    for dir in every_mission(&game) {
        let raw = std::fs::read(gamedir::resolve(&dir, "data.tma").unwrap()).unwrap();
        let Ok(m) = mission::parse(&raw, &dir.display().to_string()) else { continue };
        let map = terrain::map_dir(&game, &m.map_path).unwrap();
        let land = landmesh::load(&gamedir::resolve(&map, "Land.msh").unwrap()).unwrap();
        let cuts: Vec<_> =
            basement::footings(&mut assembly, &m, &land).into_iter().map(basement::cut).collect();
        if cuts.is_empty() {
            continue;
        }
        buildings += cuts.len();
        let mut g = Ground::new(land);
        // One at a time, to see what each does to the pieces the ones before it laid.
        for cut in cuts {
            let before = g.overlay().laid.len();
            let out_before = g.overlay().laid.iter().filter(|l| l.gone).count();
            g.add_cut(cut);
            let o = g.overlay();
            recut += usize::from(o.laid[..before].iter().filter(|l| l.gone).count() > out_before);
        }
        let o = g.overlay();
        gone += (0..g.land.faces.len()).filter(|&f| o.is_gone(f)).count();
        pieces += o.laid.iter().filter(|l| !l.gone && l.from.is_some()).count();
        footing += o.laid.iter().filter(|l| !l.gone && l.from.is_none()).count();
        unclosed += o.unclosed;
        let ids = (0..g.land.faces.len()).map(FaceId::Land).chain((0..o.laid.len()).map(FaceId::Laid));
        for id in ids {
            let Some((_, _, out)) = o.read(&g.land, id) else { continue };
            for n in out.into_iter().flatten() {
                let back = o.read(&g.land, n).expect("a link to a face that is there").2;
                links += 1;
                assert!(
                    back.contains(&Some(id)),
                    "{}: {id:?} links {n:?}, which does not link it back",
                    dir.display()
                );
            }
        }
    }
    eprintln!(
        "{buildings} buildings: {gone} faces out, {pieces} pieces and {footing} footing faces laid, \
         {unclosed} unclosed, {links} links, {recut} cut pieces an earlier one laid"
    );
    assert_eq!(unclosed, 0, "every cut face's remainder closes");
    assert_eq!(buildings, 167);
    // The 8 contours that cross a landscape face an earlier building's cut (docs/03, "A building
    // is set down on the mean of its contour") are the 8 that take out pieces it laid.
    assert_eq!(recut, 8);
    assert_eq!((gone, pieces, footing), (2028, 5312, 6228));
}

/// Why 4 placed buildings without the start flag stand 0.03 to 0.14 off the mean of their cut
/// contour: the insertion takes the mean over the landscape as the buildings placed before it
/// have cut it (docs/03, "A building is set down on the mean of its contour"). A face an
/// earlier building's contour runs through is replaced by its triangles outside that contour
/// (`Terrain.dll:0x100133d4`), so a later contour that crosses the same face gains a corner at
/// each new edge it crosses, and its mean moves. Each of the 4 shares a landscape face with a
/// building before it in the mission's order and gains 1 to 3 corners; over the landscape so
/// cut all 154 buildings without the flag stand on their mean to a millimetre, where over the
/// landscape uncut 150 do. The 12 flagged ones stay off it, as the flag keeps them.
#[test]
#[ignore = "needs the game install"]
fn every_unflagged_building_stands_on_its_contours_mean_over_the_landscape_the_earlier_ones_cut() {
    use parkan_formats::{landmesh, mission};
    use parkan_world::assembly::Assembly;
    use parkan_world::basement;

    type P = [f32; 2];
    fn ccw(r: &[[f32; 3]]) -> Vec<P> {
        let a: f32 =
            (0..r.len()).map(|i| r[i][0] * r[(i + 1) % r.len()][1] - r[(i + 1) % r.len()][0] * r[i][1]).sum();
        let v: Vec<P> = r.iter().map(|p| [p[0], p[1]]).collect();
        if a < 0.0 { v.into_iter().rev().collect() } else { v }
    }
    fn inside(ring: &[P], p: P) -> bool {
        let mut c = false;
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                c = !c;
            }
        }
        c
    }
    // Where segment pq meets uv: (t on pq, s on uv).
    fn meet(p: P, q: P, u: P, v: P) -> Option<(f32, f32)> {
        let den = (q[0] - p[0]) * (v[1] - u[1]) - (q[1] - p[1]) * (v[0] - u[0]);
        if den.abs() < 1e-12 {
            return None;
        }
        let t = ((u[0] - p[0]) * (v[1] - u[1]) - (u[1] - p[1]) * (v[0] - u[0])) / den;
        let s = ((u[0] - p[0]) * (q[1] - p[1]) - (u[1] - p[1]) * (q[0] - p[0])) / den;
        ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&s)).then_some((t, s))
    }
    let lerp = |a: P, b: P, t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    // Face `f` (counter-clockwise) less the inside of ring `a` (counter-clockwise), as the
    // insertion keeps it: the engine's own (`parkan_sim::insertion` lays its pieces with it).
    let patch = parkan_world::cdt::outside;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut assembly = Assembly::new(&game).unwrap();
    let mut table = std::collections::BTreeMap::<(bool, bool, bool), usize>::new();
    let mut moved = Vec::new();
    let mut failed = 0;
    for dir in every_mission(&game) {
        let raw = std::fs::read(gamedir::resolve(&dir, "data.tma").unwrap()).unwrap();
        let Ok(m) = mission::parse(&raw, &dir.display().to_string()) else { continue };
        let rings = basement::rings(&mut assembly, &m);
        if rings.is_empty() {
            continue;
        }
        let map = terrain::map_dir(&game, &m.map_path).unwrap();
        let land = landmesh::load(&gamedir::resolve(&map, "Land.msh").unwrap()).unwrap();
        // The landscape as triangles across the ground, each counter-clockwise.
        let mut tris: Vec<[P; 3]> = land
            .lod_faces(0)
            .filter(|&f| !land.faces[f].is_water())
            .map(|f| {
                let [a, b, c] = land.faces[f].vertices.map(|v| land.positions[usize::from(v)]);
                let t = [[a[0], a[1]], [b[0], b[1]], [c[0], c[1]]];
                let o = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0]);
                if o < 0.0 { [t[0], t[2], t[1]] } else { t }
            })
            .collect();
        let height = |p: P| {
            let edge = basement::contour(&land, &[[p[0], p[1], 0.0]], 0.0);
            edge.first().map_or(0.0, |q| q[2])
        };
        let buildings: Vec<_> =
            m.objects.iter().enumerate().filter(|(_, o)| o.kind == mission::KIND_BUILDING).collect();
        for ((idx, o), (inner, outer)) in buildings.iter().zip(&rings) {
            let ring = ccw(outer);
            // This building's contour over the landscape as the earlier ones have left it.
            let mut corners: Vec<P> = Vec::new();
            for i in 0..ring.len() {
                let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
                corners.push(p);
                let mut ts: Vec<f32> = Vec::new();
                for t in &tris {
                    for e in 0..3 {
                        if let Some((u, _)) = meet(p, q, t[e], t[(e + 1) % 3])
                            && u > 0.0
                            && u < 1.0
                        {
                            ts.push(u);
                        }
                    }
                }
                ts.sort_by(f32::total_cmp);
                let len = (q[0] - p[0]).hypot(q[1] - p[1]);
                ts.dedup_by(|a, b| (*a - *b).abs() * len < 1e-3);
                corners.extend(ts.into_iter().map(|u| lerp(p, q, u)));
            }
            let mean = corners.iter().map(|&p| f64::from(height(p))).sum::<f64>() / corners.len() as f64;
            let off = f64::from(inner[0][2]) - mean;
            let edge = basement::contour(&land, outer, inner[0][2]);
            let raw_mean = edge.iter().map(|p| f64::from(p[2])).sum::<f64>() / edge.len() as f64;
            let raw_off = f64::from(inner[0][2]) - raw_mean;
            let flagged = o.tail.0 != 0;
            *table.entry((flagged, raw_off.abs() < 0.01, off.abs() < 0.01)).or_default() += 1;
            if !flagged && raw_off.abs() >= 0.01 {
                let name = o.path.rsplit('\\').next().unwrap().to_owned();
                moved.push((name, *idx, raw_off, off, edge.len(), corners.len()));
            }
            // Now cut the landscape by this building: every triangle its ring runs through is
            // replaced by what of it lies outside, and those wholly inside go.
            let mut next = Vec::with_capacity(tris.len());
            for t in &tris {
                let through = ring.iter().any(|p| {
                    let s = |u: P, v: P| (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]);
                    s(t[0], t[1]) >= 0.0 && s(t[1], t[2]) >= 0.0 && s(t[2], t[0]) >= 0.0
                }) || (0..ring.len()).any(|i| {
                    (0..3).any(|e| meet(ring[i], ring[(i + 1) % ring.len()], t[e], t[(e + 1) % 3]).is_some())
                });
                if !through {
                    let c = [(t[0][0] + t[1][0] + t[2][0]) / 3.0, (t[0][1] + t[1][1] + t[2][1]) / 3.0];
                    if !inside(&ring, c) {
                        next.push(*t);
                    }
                    continue;
                }
                match patch(*t, &ring) {
                    Some(ts) => next.extend(ts),
                    None => {
                        failed += 1;
                        next.push(*t);
                    }
                }
            }
            tris = next;
        }
    }
    eprintln!("{moved:?}");
    assert_eq!(failed, 0, "every cut face's remainder closes");
    // (flagged, on the mean over the landscape uncut, on the mean over it as cut before).
    assert_eq!(
        table,
        [
            ((false, false, true), 4),
            ((false, true, true), 150),
            ((true, false, false), 12),
            ((true, true, true), 1)
        ]
        .into(),
    );
    // C01 M01's bunker, C03 M01's generator and bunker and C04 M02's generator, each a corner or
    // more the richer, and each on its mean to half a millimetre.
    let names: Vec<_> = moved.iter().map(|m| (m.0.as_str(), m.1)).collect();
    assert_eq!(names, [("lbunk03.dat", 51), ("gener01.dat", 29), ("sbunk02.dat", 30), ("gener01.dat", 2)]);
    assert!(moved.iter().all(|m| m.3.abs() < 0.001 && m.5 > m.4), "{moved:?}");
}

/// The Large Factory is drawn cell by cell through its portals (docs/24, "A building is drawn
/// cell by cell through its portals"). From outside its agent's sphere node 0's walk is drawn, and
/// every room a drawn portal names: always through the open entrance quads on `o01`, which name
/// the room `i06` behind them, and through a `DEFAULT` doorway only within 1.3 × `PortalFarDist`
/// ÷ the field of view of the eye (`Terrain.dll:0x1002c410`), 95 at the game's 1.3. From inside,
/// the room the eye stands in, and the rooms its portals reach.
#[test]
#[ignore = "needs the game install"]
fn the_large_factory_draws_the_rooms_its_portals_reach_from_the_eye() {
    let (play, m) = mission_04_play();
    let plant = object_target(&play, &m, "lplant01.dat");
    let mesh = &play.battle.combat.targets[plant].parts[0].mesh;
    let node = |name: &str| mesh.nodes.iter().position(|n| n.name.starts_with(name)).unwrap();
    let (hall, entrance, pod_room, pod) = (node("i01_"), node("i06_"), node("i15_"), node("i16_"));
    let front_door = node("i05_");
    let outer = [node("o01_"), node("o03_"), 0];
    let drawn =
        |eye: glam::Vec3, field: f32| play.drawn_cells(plant, eye, field, true).expect("cells").remove(0);
    // The placement: (778.1, 990.4), the model's +y along (0.578, 0.816).
    let front = |y: f32, z: f32| glam::Vec3::new(778.1 + 0.578 * y, 990.4 + 0.816 * y, z);

    // From the HQ, some 550 m off: the outside, the entrance room, no hall and no pod room.
    let hq = glam::Vec3::new(477.9, 530.6, 80.0);
    let far = drawn(hq, 1.3);
    assert!(outer.iter().all(|&o| far[o]) && far[entrance], "the outside and the room behind the open quads");
    assert!(!far[hall] && !far[pod_room] && !far[pod], "and no room behind a doorway");
    // 30 m in front of the entrance the hall's doorway is within 95, but the load tied it to the
    // front door `i05` (`AniMesh.dll:0x1000af10`), which stands shut: the face source marks it
    // `0x20` and the draw passes it over, naming no room (`0x100135d4`-`0x10013647`).
    let near_at = front(120.0, 55.0);
    assert!(!drawn(near_at, 1.3)[hall], "no hall behind the shut door");
    // Nor is its quad drawn, black from afar as an open doorway's is, so the shut door shows
    // from any distance (docs/24, "A doorway is tied to the door in it"). The three doors have a
    // tied doorway on either side.
    assert_eq!(play.shut_doorways(plant).len(), 6, "the front door's two and the side doors' four");
    let open = |play: &mut parkan_world::play::Play, value: f32| {
        let b = play.buildings.iter().position(|b| b.target == plant && b.part == 0).unwrap();
        let door = play.buildings[b].doors.iter_mut().find(|d| d.nodes.contains(&front_door)).unwrap();
        door.item.now.iter_mut().for_each(|v| *v = value);
    };
    let mut play = play;
    open(&mut play, 0.25);
    assert_eq!(play.shut_doorways(plant).len(), 4, "the opening door's two are drawn again");
    let drawn =
        |eye: glam::Vec3, field: f32| play.drawn_cells(plant, eye, field, true).expect("cells").remove(0);
    // Once it moves, the hall, and still not the pod room.
    let near = drawn(near_at, 1.3);
    assert!(near[hall] && !near[pod_room], "the hall through the opening door");
    // 300 m in front of it the hall is beyond 95, and zoomed to 0.2, where the far is 618,
    // within it.
    let off = front(390.0, 70.0);
    assert!(!drawn(off, 1.3)[hall] && drawn(off, 0.2)[hall], "zoomed");
    // On the pod: its room, and the pod hung under it, which is no cell.
    let on_pod = drawn(glam::Vec3::new(750.0, 950.7, 42.9), 1.3);
    assert!(on_pod[pod_room] && on_pod[pod] && !on_pod[hall], "the pod room and not the hall");
    // The deflector hung on the building is drawn with the node it hangs on.
    let parts = play.drawn_cells(plant, hq, 1.3, true).unwrap();
    assert_eq!(parts.len(), 2);
    let host = play.battle.combat.targets[plant].parts[1].host.unwrap();
    assert!(parts[1].iter().all(|&d| d == parts[host.0][host.1]));
}

/// A building made in play goes into the landscape by the insertion a placed one goes in by
/// (`CLandscape::PlaceBuilding`, `Terrain.dll:0x1000df10`, from its controller's action 20), which
/// cuts the landscape's drawing with its ground and lays its footing there (docs/03, "For an
/// engine"). Stood up on *The Constructor*'s ground for the player, a Large Factory's cut is drawn
/// as the next footing, its band the ground's face for face, and it is drawn node by node with
/// its lightmap page. Drawn as the play stood at its start, there was nothing to catch up.
#[test]
#[ignore = "needs the game install"]
fn a_building_made_in_play_cuts_the_drawn_landscape_and_lays_its_footing_as_a_placed_one_does() {
    use parkan_world::assembly::Assembly;
    use parkan_world::basement::{self, Facet};
    use parkan_world::models;
    use parkan_world::play::BUILDING_PLANT;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (mut play, m) = mission_02_play();
    let mut store = TextureStore::open(&game).unwrap();
    let mut assembly = Assembly::new(&game).unwrap();
    let mut t = terrain::build(&terrain::map_dir(&game, &m.map_path).unwrap(), &mut store).unwrap();
    let footings = basement::footings(&mut assembly, &m, &t.land);
    t.place_buildings(&footings, &mut store).unwrap();
    assert!(!t.catch_up(play.ground.cuts(), &mut store).unwrap(), "the mission's own are drawn");
    let (drawn, groups) = (t.cuts.len(), t.groups.len());
    assert_eq!(drawn, play.ground.cuts().len());

    let path = "UNITS\\BUILDS\\PLANT\\lplant01.dat";
    let base = play.hero.walker.body.position.truncate();
    let player = play.player_clan;
    let plant = (0..600)
        .find_map(|i| {
            let at = base + glam::Vec2::from_angle(i as f32 * 0.7) * (150.0 + i as f32 * 2.0);
            let z = play.ground.below(at.x, at.y, 10_000.0)?.point.z;
            play.stand_building(player, BUILDING_PLANT, path, at.extend(z), -901)
        })
        .expect("ground for the factory");
    assert!(play.placed(plant), "standing, so placed in the landscape at once");
    assert_eq!(play.ground.cuts().len(), drawn + 1);

    assert!(t.catch_up(play.ground.cuts(), &mut store).unwrap());
    assert_eq!(t.cuts.len(), drawn + 1);
    let cut = play.ground.cuts().last().unwrap();
    assert_eq!(t.cuts.last().unwrap(), &cut.points, "drawn cut away inside its outer contour");
    let footing = basement::drawn(&t.land, cut);
    assert_eq!(footing.faces.iter().map(Facet::triangle).collect::<Vec<_>>(), cut.faces);
    let laid: u32 = t.groups[groups..].iter().map(|g| g.count).sum();
    assert!(t.groups[groups..].iter().all(|g| g.basement));
    assert_eq!(laid as usize, (footing.faces.len() + footing.apron.len()) * 3);
    assert!(!t.catch_up(play.ground.cuts(), &mut store).unwrap(), "once");

    // Drawn node by node, as everything made in play is, with its lit batches on its page.
    let lit: Vec<usize> = play.battle.placed[plant]
        .meshes
        .iter()
        .flat_map(|loaded| {
            (0..loaded.mesh.nodes.len())
                .filter_map(|n| models::build_node(loaded, n, 0, 0, &mut store).unwrap())
                .collect::<Vec<_>>()
        })
        .flat_map(|model| model.groups.into_iter().filter_map(|g| g.lightmap))
        .collect();
    assert!(!lit.is_empty(), "its lit batches");
    assert!(lit.iter().all(|&p| store.textures[p].name.eq_ignore_ascii_case("fr_b_plant_00.0")));
}

/// A robot's shadow is laid on the landscape down the light (docs/07, "A robot casts a shadow
/// on the ground under it"): the hero's square on Mission 01, lit from the south and 30° up,
/// comes down onto the faces under its four corners with every corner of every piece on its
/// face's plane, its (u, v) within the cell's 0 to 0.99, north of where its upper corners
/// hang and nowhere south of its lower; each piece as dark as 0.2 of the light's length, by
/// the rays' fades and the root of the face's cosine to the light.
#[test]
#[ignore = "needs the game install"]
fn mission_01s_hero_lays_its_shadow_down_the_light_onto_the_ground() {
    use parkan_sim::shadow::{self, Square};

    let (play, _) = mission_01_play();
    let centre = play.hero.walker.body.position;
    let radius = 1.5;
    let way = glam::Vec3::new(0.0, 30f32.to_radians().cos(), -30f32.to_radians().sin());
    let (way, weight) = shadow::sun_way(way, glam::Vec3::splat(1.0)).unwrap();
    let square = Square::new(centre, radius, way, [glam::Vec3::X, glam::Vec3::Y, glam::Vec3::Z]).unwrap();
    let pieces = shadow::lay(&play.ground, &square, radius, weight);
    assert!(!pieces.is_empty(), "the hero's shadow falls on Tut_1's ground");
    let land = &play.ground.land;
    let corners = square.corners();
    let south = corners.iter().map(|c| c.y).fold(f32::MAX, f32::min);
    for piece in &pieces {
        assert!(piece.polygon.len() >= 3 && piece.polygon.len() <= 7, "a quad cut by three edges");
        for &(p, uv) in &piece.polygon {
            let top = play.ground.landscape_top(p.x, p.y).expect("over the landscape");
            assert!((p.z - top).abs() < 0.05, "on the ground: {p} against {top}");
            assert!((0.0..=0.99 + 1e-4).contains(&uv[0]) && (0.0..=0.99 + 1e-4).contains(&uv[1]), "{uv:?}");
            assert!(p.y >= south - 4.0 * radius, "down the light, not up it: {p}");
        }
        let full = 0.2 * 3f32.sqrt();
        assert!(piece.alpha > 0.0 && piece.alpha <= full, "{} against {full}", piece.alpha);
    }
    // Each corner's ray meets a face, and the faces listed hold every corner's.
    let starts = corners.map(|c| c + square.toward * (shadow::RAY_START * radius));
    let ends = corners.map(|c| c - square.toward * shadow::RAY_REACH);
    let hits: Vec<_> =
        (0..4).filter_map(|k| play.ground.segment_including_water(starts[k], ends[k])).collect();
    assert_eq!(hits.len(), 4);
    let listed = shadow::listed(land, std::array::from_fn(|k| hits.get(k).and_then(|h| h.triangle)));
    assert!(hits.iter().all(|h| h.triangle.is_some_and(|f| listed.contains(&f))));
}

/// Which squares a building's patch lists, which the landscape's draw keeps at level 0 at any
/// distance (docs/03, "Which squares a building's patch lists"): every square whose box, closed,
/// one of the faces the building's insertion laid meets, its pieces and its footing, as
/// `Ngi32.dll`'s export 203 answers in single floats and in its order. Over the 167 placed
/// buildings of 27 missions that is 766 squares. Every square a laid face overlaps by more than a
/// millimetre inside its box is among them, 514; the other 252 a laid face reaches only within a
/// millimetre of their edge, where the rounding of a corner on the edge decides, and it puts 3245
/// of the 9602 such face-and-square pairs in. 89 squares no corner decides, and 52 of them are
/// listed. Settled exactly after the corners, as the engine had them, 5 squares move; with the
/// centre rounded once, or the corners moved and scaled in double precision, 82. Which corner of
/// a face comes first moves no answer. The engine's first stand-in, every square holding a
/// level-0 face the outer contour meets, listed 516: the 514 and two squares of KM_14 whose faces
/// all lie inside a building's inner ring, where no laid face reaches.
#[test]
#[ignore = "needs the game install"]
fn every_placed_buildings_patch_lists_each_square_its_laid_faces_meet() {
    use parkan_formats::{landmesh, mission};
    use parkan_sim::ground::Ground;
    use parkan_world::assembly::Assembly;
    use parkan_world::basement;

    // Whether a triangle and a rectangle, across the ground, share a point.
    fn meets(t: [[f64; 2]; 3], lo: [f64; 2], hi: [f64; 2]) -> bool {
        let rect = [[lo[0], lo[1]], [hi[0], lo[1]], [hi[0], hi[1]], [lo[0], hi[1]]];
        let span = |points: &[[f64; 2]], n: [f64; 2]| {
            points
                .iter()
                .map(|v| v[0] * n[0] + v[1] * n[1])
                .fold((f64::MAX, f64::MIN), |(a, b), d| (a.min(d), b.max(d)))
        };
        let mut axes = vec![[1.0, 0.0], [0.0, 1.0]];
        axes.extend((0..3).map(|e| [t[(e + 1) % 3][1] - t[e][1], t[e][0] - t[(e + 1) % 3][0]]));
        axes.into_iter().all(|n| {
            let ((a, b), (c, d)) = (span(&t, n), span(&rect, n));
            b >= c && d >= a
        })
    }
    // Whether a triangle and a polygon, across the ground, share ground.
    fn overlaps(t: [[f64; 2]; 3], ring: &[[f64; 2]]) -> bool {
        let inside = |p: [f64; 2], ring: &[[f64; 2]]| {
            (0..ring.len()).fold(false, |odd, i| {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                odd ^ ((a[1] > p[1]) != (b[1] > p[1])
                    && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]))
            })
        };
        let cross = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
            (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
        };
        let crossing = |p, q, r, s| {
            (cross(r, s, p) > 0.0) != (cross(r, s, q) > 0.0)
                && (cross(p, q, r) > 0.0) != (cross(p, q, s) > 0.0)
        };
        t.iter().any(|&p| inside(p, ring))
            || ring.iter().any(|&p| inside(p, &t))
            || (0..3).any(|i| {
                (0..ring.len()).any(|j| crossing(t[i], t[(i + 1) % 3], ring[j], ring[(j + 1) % ring.len()]))
            })
    }

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut assembly = Assembly::new(&game).unwrap();
    let (mut missions, mut buildings, mut listed, mut within, mut beside, mut held, mut held_only) =
        (0, 0, 0, 0, 0, 0, 0);
    let (mut pairs, mut decided_by_rounding, mut high) = (0, 0, 0f32);
    let (mut hanging, mut hanging_listed, mut exactly, mut in_double_moves, mut centred_moves) =
        (0, 0, 0, 0, 0);
    let (mut asked, mut turned) = (0, 0);
    for dir in every_mission(&game) {
        let raw = std::fs::read(gamedir::resolve(&dir, "data.tma").unwrap()).unwrap();
        let Ok(m) = mission::parse(&raw, &dir.display().to_string()) else { continue };
        let map = terrain::map_dir(&game, &m.map_path).unwrap();
        let land = landmesh::load(&gamedir::resolve(&map, "Land.msh").unwrap()).unwrap();
        let footings = basement::footings(&mut assembly, &m, &land);
        if footings.is_empty() {
            continue;
        }
        missions += 1;
        buildings += footings.len();
        let size = [land.grid[0], land.grid[1]];
        let squares = size[0] * size[1];
        let (lo, _) = land.bounds();
        let mut levels = terrain::Levels {
            lo: [lo[0], lo[1]],
            cell: land.cell_size(),
            size,
            patched: vec![false; squares],
            ..Default::default()
        };
        // The stand-in's rule: a square holding a level-0 face the outer contour meets.
        let mut holds = vec![false; squares];
        for f in &footings {
            let ring: Vec<[f64; 2]> = f.outline.iter().map(|p| p.map(f64::from)).collect();
            for (s, c) in land.cells[..squares].iter().enumerate() {
                let run = usize::from(c.first)..usize::from(c.first) + usize::from(c.count);
                holds[s] |= land.faces[run].iter().any(|face| {
                    overlaps(
                        face.vertices.map(|v| [0, 1].map(|a| f64::from(land.positions[usize::from(v)][a]))),
                        &ring,
                    )
                });
            }
        }
        let mut g = Ground::new(land.clone());
        g.set_cuts(footings.into_iter().map(basement::cut).collect());
        let laid: Vec<[[f32; 3]; 3]> =
            g.overlay().laid.iter().map(|l| l.corners.map(|c| [c.x, c.y, c.z])).collect();
        high = laid.iter().flatten().fold(high, |h, c| h.max(c[2].abs()));
        levels.patch(laid.iter().copied());
        // Beside the read: the faces a corner does not decide settled exactly, as the engine
        // had them; the corners moved and scaled in double precision, as the processor would make
        // them under a module's start-up; and the centre rounded once.
        let (mut exact, mut doubled, mut centred) =
            (vec![false; squares], vec![false; squares], vec![false; squares]);
        // A square whose box a laid face overlaps by more than a millimetre inside it; one a laid
        // face has a corner in; and one a laid face is asked of past its corners, none of them in
        // the box and not all past one side.
        let (mut inside, mut cornered, mut undecided) =
            (vec![false; squares], vec![false; squares], vec![false; squares]);
        let unit = |t: [[f32; 3]; 3]| {
            let flat = t.map(|p| [f64::from(p[0]), f64::from(p[1])]);
            meets(flat, [-0.5, -0.5], [0.5, 0.5])
        };
        for t in &laid {
            let flat = t.map(|p| [f64::from(p[0]), f64::from(p[1])]);
            // A face meets no square further off than one beside those its corners lie in.
            let span = |a: usize| {
                let at = |v: f32| (v / levels.cell[a]).floor() as isize;
                let lo = t.iter().map(|p| at(p[a])).min().unwrap() - 1;
                let hi = t.iter().map(|p| at(p[a])).max().unwrap() + 1;
                lo.max(0) as usize..=(hi.min(size[a] as isize - 1)) as usize
            };
            for x in span(0) {
                for y in span(1) {
                    let s = x * size[1] + y;
                    let lo = [x as f64 * f64::from(levels.cell[0]), y as f64 * f64::from(levels.cell[1])];
                    let hi = [lo[0] + f64::from(levels.cell[0]), lo[1] + f64::from(levels.cell[1])];
                    if meets(flat, [lo[0] - 1e-3, lo[1] - 1e-3], [hi[0] + 1e-3, hi[1] + 1e-3]) {
                        let deep = meets(flat, [lo[0] + 1e-3, lo[1] + 1e-3], [hi[0] - 1e-3, hi[1] - 1e-3]);
                        inside[s] |= deep;
                        if !deep {
                            pairs += 1;
                            decided_by_rounding += usize::from(levels.reaches(*t, x, y));
                        }
                    }
                    let scaled = levels.scaled(*t, x, y);
                    // Which corner comes first: the engine's triangulation chose, as the game's
                    // did, counter-clockwise from above.
                    let answer = terrain::meets_unit_box(scaled);
                    let [a, b, c] = scaled;
                    asked += 1;
                    turned += usize::from(
                        terrain::meets_unit_box([b, c, a]) != answer
                            || terrain::meets_unit_box([c, a, b]) != answer,
                    );
                    let corner_in = scaled.iter().any(|p| p.iter().all(|v| v.abs() <= 0.5));
                    let past_a_side = (0..3)
                        .any(|a| scaled.iter().all(|p| p[a] > 0.5) || scaled.iter().all(|p| p[a] < -0.5));
                    cornered[s] |= corner_in;
                    undecided[s] |= !corner_in && !past_a_side;
                    exact[s] |= corner_in || (!past_a_side && unit(scaled));
                    // The centre is kept as a float either way; in double it is rounded once.
                    let once = [0, 1].map(|a| (([x, y][a] as f64 + 0.5) * f64::from(levels.cell[a])) as f32);
                    let scale = [0, 1].map(|a| 1.0 / levels.cell[a]);
                    doubled[s] |= terrain::meets_unit_box(t.map(|p| {
                        let [u, v] = [0, 1]
                            .map(|a| ((f64::from(p[a]) - f64::from(once[a])) * f64::from(scale[a])) as f32);
                        [u, v, p[2] * terrain::PATCH_HEIGHT_SCALE]
                    }));
                    centred[s] |= terrain::meets_unit_box(t.map(|p| {
                        let [u, v] = [0, 1].map(|a| (p[a] - once[a]) * scale[a]);
                        [u, v, p[2] * terrain::PATCH_HEIGHT_SCALE]
                    }));
                }
            }
        }
        for (s, &p) in levels.patched.iter().enumerate() {
            listed += usize::from(p);
            within += usize::from(p && inside[s]);
            beside += usize::from(p && !inside[s]);
            held += usize::from(holds[s]);
            held_only += usize::from(holds[s] && !p);
            hanging += usize::from(undecided[s] && !cornered[s]);
            hanging_listed += usize::from(undecided[s] && !cornered[s] && p);
            exactly += usize::from(exact[s] != p);
            in_double_moves += usize::from(doubled[s] != p);
            centred_moves += usize::from(centred[s] != p);
            assert!(!inside[s] || p, "{}: a square a laid face lies in is listed", dir.display());
            assert!(!inside[s] || holds[s], "{}: and held a face the contour meets", dir.display());
            assert!(!cornered[s] || p, "{}: a square a laid corner lies in is listed", dir.display());
        }
    }
    eprintln!(
        "{missions} missions, {buildings} buildings: {listed} squares listed, {within} within, {beside} \
         beside; the stand-in's {held}, {held_only} of them not listed; {decided_by_rounding} of {pairs} \
         face-and-square pairs at an edge in; {hanging} squares no corner decides, {hanging_listed} listed; \
         settled exactly after the corners {exactly} move, in double precision {in_double_moves}, the \
         centre rounded once {centred_moves}; {turned} of the {asked} pairs asked move with the corner \
         first; laid corners within {high} of z 0"
    );
    assert_eq!((missions, buildings), (27, 167));
    assert_eq!((listed, within, beside), (766, 514, 252));
    assert_eq!((held, held_only), (516, 2));
    assert_eq!((decided_by_rounding, pairs), (3245, 9602));
    assert_eq!((hanging, hanging_listed), (89, 52));
    assert_eq!((exactly, in_double_moves, centred_moves), (5, 82, 82));
    assert_eq!((turned, asked), (0, 117_746));
    // The box is 10,000 tall: every laid corner lies well within it.
    assert!(high < 5000.0, "{high}");
}

/// A tree or a stone is set down as it joins the mission (docs/24, "A tree or a stone is set down
/// once"): its one contact on the ground and, where its state aims at the ground, its up along the
/// face there. *Ballen's Crossing* opens on the stone at (1142, 358), whose lean "Let's Play -
/// Parkan: Iron Strategy, Part 3" (UfyUzq8k2kY) shows at 598.5 s; the burning crater on the ridge of
/// *Interception*'s briefing leans with the hill, and the volcanoes, which aim at up, stand upright.
#[test]
#[ignore = "needs the game install"]
fn a_stone_or_a_crater_on_a_slope_leans_with_it_and_a_volcano_does_not() {
    use glam::Vec3;
    use parkan_formats::mission::{KIND_ROCK, KIND_VEGETATION};

    // Each tree and stone: its record's name, where the file has it, and its lean in degrees.
    let survey = |mission: &str| -> Vec<(String, Vec3, f32)> {
        let play = campaign_play(mission);
        let game = gamedir::find(None).unwrap();
        let data = std::fs::read(gamedir::resolve(&game, mission).unwrap().join("data.tma")).unwrap();
        let m = parkan_formats::mission::parse(&data, mission).unwrap();
        play.battle
            .placed
            .iter()
            .zip(&play.battle.combat.targets)
            .filter(|(p, _)| matches!(p.kind, KIND_VEGETATION | KIND_ROCK))
            .map(|(p, target)| {
                let o = &m.objects[p.object];
                let up = target.rotation() * Vec3::Z;
                let at = Vec3::from_array(o.position);
                if o.path.ends_with("s_stone_07") {
                    // Its contact is its origin, which the file already has on the ground.
                    let ground = play.ground.below(at.x, at.y, at.z + 1.0).unwrap();
                    assert!((up - ground.normal).length() < 1e-3, "{at}: {up} on {}", ground.normal);
                    assert!((target.position - at).length() < 0.01, "{at} to {}", target.position);
                }
                (
                    o.path.rsplit('\\').next().unwrap().to_ascii_lowercase(),
                    at,
                    up.z.min(1.0).acos().to_degrees(),
                )
            })
            .collect()
    };
    let lean = |all: &[(String, Vec3, f32)], name: &str, x: f32| {
        all.iter().find(|(n, at, _)| n == name && (at.x - x).abs() < 1.0).expect("placed").2
    };
    let crossing = survey(gamedir::C02_MISSION_02);
    assert!((lean(&crossing, "s_stone_07", 1142.4) - 27.7).abs() < 0.1);
    let interception = survey(gamedir::C03_MISSION_03);
    assert!((lean(&interception, "s_tree_34", 1239.8) - 12.5).abs() < 0.1);
    let volcanoes: Vec<_> = interception.iter().filter(|(n, ..)| n == "s_tree_33").collect();
    assert_eq!(volcanoes.len(), 6);
    assert!(volcanoes.iter().all(|(_, _, lean)| *lean == 0.0), "{volcanoes:?}");
}

/// The Transformer's turret plays its chassis's frames (docs/07, "How the engine plays it"): the
/// one turret mesh of 102 frames, on the one chassis of 102, its two arms on no channel. Standing,
/// the chassis holds frame 2, where the arms are straight up, so C04 M02's has its two rocket
/// launchers on top of its hull beside the radar, as "Let's Play - Parkan: Iron Strategy, Part 9
/// "Dead City"" shows it (jCwaTHDE8RM, 1:09 to 1:12.5). At rest the arms reach out to the sides.
#[test]
#[ignore = "needs the game install"]
fn a_standing_transformer_holds_its_launchers_over_its_hull() {
    let mut play = campaign_play(gamedir::C04_MISSION_02);
    play.tick(1000.0 / 60.0, [0.0; 2]);
    let t = play.units.iter().position(|u| u.path.to_ascii_lowercase().ends_with("42_trans.dat")).unwrap();
    let robot = play.machine(t).expect("the Transformer");
    let mesh = &robot.turret.mesh;
    let at = |name: &str| {
        let node = mesh.nodes.iter().position(|n| n.name.starts_with(name)).unwrap();
        glam::DVec3::from_array(robot.turret_node(&robot.mount(), node).translation)
    };
    let (hull, radar) = (at("TMn_m1o1"), at("BTHQ_m1o1"));
    for launcher in ["Base_RU_01", "Base_LU_01"] {
        let side = at(launcher) - hull;
        assert!(side.z > 0.8 * (radar.z - hull.z), "{launcher} {side}, the radar {}", radar - hull);
    }
}

/// A tree wears the list its own record names, not the one its mesh is named after (docs/07):
/// `s_tree_43` stands tree 41's mesh in `s_tree_0_43.wea`, whose crown is `TOK43DARK`, the dark
/// purple of the smoking tree by C04 M01's landing site in "Let's Play - Parkan: Iron Strategy,
/// Part 8 "Brute Force"" (Q5lESz4E-dw, 1:12), where tree 41's is the orange `TOK43`.
#[test]
#[ignore = "needs the game install"]
fn a_tree_wears_its_own_records_materials() {
    use parkan_formats::mission::KIND_VEGETATION;
    use parkan_world::{assembly::Assembly, models};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut assembly = Assembly::new(&game).unwrap();
    let mut store = TextureStore::open(&game).unwrap();
    let mut worn = |tree: &str| {
        let model = models::build_model(&mut assembly, &mut store, KIND_VEGETATION, tree).unwrap().unwrap();
        let mut names: Vec<String> =
            model.groups.iter().map(|g| g.look.material.to_ascii_uppercase()).collect();
        names.sort();
        names.dedup();
        names
    };
    for (tree, crown) in [("s_tree_41", "TOK43"), ("s_tree_42", "TOK43A"), ("s_tree_43", "TOK43DARK")] {
        let names = worn(tree);
        for other in ["TOK43", "TOK43A"] {
            assert_eq!(names.iter().any(|n| n == other), other == crown, "{tree} wears {names:?}");
        }
        assert!(names.iter().any(|n| n == crown), "{tree} wears {names:?}");
    }
}

/// An effect's light lies on the landscape as it is drawn (docs/11, "What a light does to a
/// surface": the cell draw's own call, face by face). From C04 M01's landing site the hill with the
/// geyser stands three squares off and is drawn at level 1, which lacks its shoulders; laid on the
/// full detail's faces the geyser's light hung over the crest in two pale sheets, where the
/// recording has a strip on the ground ("Part 8 "Brute Force"", Q5lESz4E-dw, 1:12).
#[test]
#[ignore = "needs the game install"]
fn c04_m01s_geyser_lights_the_hill_as_it_is_drawn() {
    use glam::{Mat4, Vec2, Vec3};

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut store = TextureStore::open(&game).unwrap();
    let mut play = campaign_play("MISSIONS/CAMPAIGN/CAMPAIGN.04/Mission.01");
    let t = terrain::build(&terrain::map_dir(&game, "DATA\\MAPS\\C4M1\\land").unwrap(), &mut store).unwrap();
    play_for(&mut play, 1.0, |_| {});
    play.fx.resolve_looks(&mut store).unwrap();
    let eye = play.eye();
    let chosen = t.levels.choose([eye.position.x, eye.position.y], eye.fov_x);
    let (indices, _) = t.levels.compose(&chosen);
    let drawn: Vec<[Vec3; 3]> = indices
        .as_chunks::<3>()
        .0
        .iter()
        .map(|f| f.map(|i| Vec3::from_array(t.land.positions[i as usize])))
        .collect();
    let geyser = Vec2::new(525.6, 808.7);
    // How far a point stands off the nearest drawn face that spans it.
    let off = |p: Vec3| {
        let spans = |f: &&[Vec3; 3]| {
            let side = |a: Vec3, b: Vec3| (b - a).truncate().perp_dot((p - a).truncate());
            let s = [side(f[0], f[1]), side(f[1], f[2]), side(f[2], f[0])];
            s.iter().all(|&v| v >= -0.5) || s.iter().all(|&v| v <= 0.5)
        };
        let gap = |f: &[Vec3; 3]| {
            let n = (f[1] - f[0]).cross(f[2] - f[0]);
            if n.z.abs() < 1e-3 { f32::MAX } else { ((p - f[0]).dot(n) / n.z).abs() }
        };
        drawn.iter().filter(spans).map(gap).fold(f32::MAX, f32::min)
    };
    // A view of no depth leaves the corners where the disc lays them.
    let hanging = |levels: &terrain::Levels| {
        let discs = play.light_discs(eye.position, Mat4::ZERO, levels, eye.fov_x);
        let corners: Vec<Vec3> = discs
            .iter()
            .flat_map(|d| d.polygon.iter().map(|c| c.0))
            .filter(|p| p.truncate().distance(geyser) < 60.0)
            .collect();
        assert!(!corners.is_empty(), "the geyser lights the hill");
        (corners.iter().filter(|&&p| off(p) > 1.0).count(), corners.len())
    };
    let (over, of) = hanging(&t.levels);
    assert_eq!(over, 0, "of {of} corners of the light, those off the hill as it is drawn");
    let (over, of) = hanging(&terrain::Levels::default());
    assert!(over > 0, "none of {of} corners would hang on the full detail: the check sees nothing");
}

/// The burning crater on the ridge of *Interception*'s briefing stands part of its flame's
/// particles up while the shot of it lasts, 21.4 to 25.2 s in, and next to none after, on a machine
/// that has been on for a day, as "Let's Play - Parkan: Iron Strategy, Part 7" (SClHxo5ydjQ, 0:35.4 to
/// 0:39.4) shows it leap there and burn flat in play at 5:31; on one just switched on it burns flat
/// throughout. A still effect's stamped place steps off it along the frame's first
/// axis and comes home a coordinate at a time, the height last on this plant
/// (docs/11, "A still effect's particles turn about"): it is placed at a scale of 3, which its control
/// points' directions carry (`Control.dll:0x1001b52b`). The control is the flame of the same kind on
/// *Brute Force*'s `s_tree_48`, placed at 1, whose height is never the last.
#[test]
#[ignore = "needs the game install"]
fn the_crater_on_interceptions_ridge_stands_part_of_its_flame_up_in_the_briefings_shot() {
    use parkan_world::fx::Owner;

    // The share of the flame's sprites that stand as tall as the block's `least` length, over the
    // frames of a span and the clock's eight places on its step a day on, and the length of the
    // frame's first axis. A particle is 10 to 15 m along
    // and across and 3.5 to 7.5 high on the crater, 24 to 37.5 and 15 to 24 on the control, and one
    // that lies on the slope stands no taller than its height and a little for the lean.
    const DAY_MS: f64 = 86_400_000.0;
    let upright =
        |uptime: f64, mission: &str, plant: &str, x: f32, name: &str, least: f32, span: (u32, u32)| {
            let mut play = campaign_play(mission);
            let t = (0..play.units.len())
                .find(|&t| {
                    play.units[t].path.to_ascii_lowercase().ends_with(plant)
                        && (play.battle.combat.targets[t].position.x - x).abs() < 3.0
                })
                .expect("the plant");
            let still = [1, 2]
                .into_iter()
                .find_map(|id| play.fx.owned(Owner::Building(t, id)).find(|i| i.effect.name == name).cloned())
                .expect("its flame");
            let eye = still.frame.origin + glam::Vec3::new(270.0, -205.0, 17.0);
            let (mut up, mut all) = (0, 0);
            for place in 0..8 {
                let mut flame = still.clone();
                for tick in 0..span.1 * 60 / 1000 {
                    let now = f64::from(tick) * 1000.0 / 60.0;
                    flame.update_after(uptime + f64::from(place), now);
                    if tick >= span.0 * 60 / 1000 {
                        let mut sprites = Vec::new();
                        flame.sprites_from(now, Some(eye), true, &mut sprites);
                        for s in &sprites {
                            let [across, tall, _] = s.matrix.expect("turned through its own matrix");
                            all += 1;
                            up += usize::from(across.z.abs() + tall.z.abs() > least);
                        }
                    }
                }
            }
            (up as f32 / all as f32, still.frame.axes[0].length())
        };
    let shot = (21_400, 25_200);
    let crater = |uptime: f64, span: (u32, u32)| {
        upright(uptime, gamedir::C03_MISSION_03, "s_tree_34", 1239.8, "tree_light_34", 10.0, span)
    };
    let (share, axis) = crater(DAY_MS, shot);
    assert!((axis - 3.0).abs() < 1e-3, "{axis}");
    assert!((0.05..0.2).contains(&share), "{share}");
    let (later, _) = crater(DAY_MS, (30_000, 40_000));
    assert!(later < 0.03, "{later}");
    let (fresh, _) = crater(0.0, shot);
    assert!(fresh < 0.03, "{fresh}");
    let brute_force = "MISSIONS/CAMPAIGN/CAMPAIGN.04/Mission.01";
    let (control, axis) = upright(DAY_MS, brute_force, "s_tree_48", 616.6, "tree_light_45b", 25.5, shot);
    assert!((axis - 1.0).abs() < 1e-3, "{axis}");
    assert_eq!(control, 0.0);
}

/// The construction ray's clouds go up one at a time with clear sky between, and most of them down
/// into the ground: its frame is still, so they turn about (docs/11, "A still effect's particles
/// turn about"). "training mission 3 The field base" (DW8XuX10y0U, 3:51.5 to 3:54.7) has five over
/// this same mine, where the engine once sent all 34 up in a sheet, seven at a time.
#[test]
#[ignore = "needs the game install"]
fn mission_03s_mine_sends_five_or_six_of_its_rays_clouds_up_and_never_more_than_two_at_once() {
    use parkan_world::construction::{BUILDING_MINE, RAY};
    use parkan_world::fx::Owner;

    let (mut play, _) = mission_03_play();
    let at = glam::Vec3::new(1026.1, 942.7, 0.0);
    let at = at.with_z(play.ground.below(at.x, at.y, 1.0e5).unwrap().point.z);
    let now = play.hero.time_ms;
    let mine = play.create_building(play.player_clan, BUILDING_MINE, at, 0.0, now).expect("the mine");
    let centre = play.construction.spheres.iter().find(|s| s.target == mine).unwrap().centre;
    play_for(&mut play, 34.5, |_| {});
    let (mut most, mut seen) = (0, 0);
    play_for(&mut play, 5.4, |play| {
        let now = play.hero.time_ms;
        let ray = play.fx.owned(Owner::Building(mine, RAY)).next().unwrap();
        let mut sprites = Vec::new();
        ray.sprites(now, true, &mut sprites);
        let up = sprites
            .iter()
            .filter(|s| s.material.to_ascii_lowercase().contains("cloud_b2") && s.centre.z > centre.z + 15.0)
            .count();
        most = most.max(up);
        seen += up;
    });
    assert!((1..=2).contains(&most), "{most} at once");
    // One is over 15 m for 33 ticks of its 38.
    assert!((4..=6).contains(&(seen / 33)), "{seen} cloud-ticks");
}

/// A stream goes by the machine's uptime and not by the briefing, through the play: the crater of
/// *Interception* stands part of its flame up in the shot's seconds on a machine a day on, shown or
/// played.
#[test]
#[ignore = "needs the game install"]
fn interceptions_crater_stands_up_a_day_on_in_the_briefing_and_in_the_same_seconds_played() {
    let share = |briefing: bool| -> f32 {
        let mut play = campaign_play(gamedir::C03_MISSION_03);
        play.paused = briefing;
        assert_eq!(play.fx.uptime_ms, 0.0);
        // Three of the eight places the uptime can have on the clock's 8 ms step stand up a fifth, as
        // the recording's 10 of 48 are; the other five a few or none, the passes here being even.
        play.fx.uptime_ms = 86_400_003.0;
        let t = (0..play.units.len())
            .find(|&t| {
                play.units[t].path.to_ascii_lowercase().ends_with("s_tree_34")
                    && (play.battle.combat.targets[t].position.x - 1239.8).abs() < 3.0
            })
            .expect("the crater");
        play_for(&mut play, 21.4, |_| {});
        let (mut up, mut all) = (0, 0);
        play_for(&mut play, 3.8, |play| {
            let now = play.hero.time_ms;
            let flame = (play.fx.instances.iter())
                .find(|(o, i)| o.target() == Some(t) && i.effect.name == "tree_light_34")
                .map(|(_, i)| i)
                .expect("its flame");
            let mut sprites = Vec::new();
            let eye = flame.frame.origin + glam::Vec3::new(270.0, -205.0, 17.0);
            flame.sprites_from(now, Some(eye), true, &mut sprites);
            for s in &sprites {
                let [across, tall, _] = s.matrix.expect("turned through its own matrix");
                all += 1;
                up += usize::from(across.z.abs() + tall.z.abs() > 10.0);
            }
        });
        up as f32 / all as f32
    };
    for briefing in [true, false] {
        let up = share(briefing);
        assert!((0.15..0.25).contains(&up), "{up}, briefing {briefing}");
    }
}
