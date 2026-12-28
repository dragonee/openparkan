//! The hero on Tut_1, against the install: `cargo test -- --ignored`.

use glam::Vec3;
use parkan_formats::control::CONTACT_SUPPORT;
use parkan_formats::nres::Archive;
use parkan_formats::{control, cpt, gamedir, landmesh, mesh, mission};
use parkan_sim::clock::Uptime;
use parkan_sim::ground::Ground;
use parkan_sim::machine::Walker;

fn hero() -> (Walker, Ground, mission::Object) {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let dir = gamedir::resolve(&game, gamedir::MISSION_01).unwrap();
    let m = mission::parse(&std::fs::read(dir.join("data.tma")).unwrap(), "Mission.01").unwrap();
    let hero = m.objects.iter().find(|o| o.path.to_ascii_uppercase().contains("\\HERO\\")).unwrap().clone();
    let bases = Archive::open(&gamedir::resolve(&game, "bases.rlb").unwrap()).unwrap();
    let c = control::parse(bases.read_name("r_h_02.ctl").unwrap(), "r_h_02.ctl").unwrap();
    let body = mesh::parse(bases.read_name("r_h_02.msh").unwrap(), "r_h_02.msh").unwrap();
    let points = cpt::parse(bases.read_name("r_h_02.cpt").unwrap(), "r_h_02.cpt").unwrap();
    let land = landmesh::load(&gamedir::resolve(&game, "DATA/MAPS/Tut_1/Land.msh").unwrap()).unwrap();
    let walker = Walker::new(c, &body, &points, Vec3::from_array(hero.position), hero.rotation);
    (walker, Ground::new(land), hero)
}

#[test]
#[ignore = "needs the game install"]
fn the_hero_stands_on_tut_1_facing_the_dummies() {
    let (mut w, ground, placed) = hero();
    w.advance(500.0, &ground);
    let f = w.body.forward();
    assert!((f.x - 0.998).abs() < 1e-3 && (f.y + 0.068).abs() < 1e-3, "{f}");
    assert!(
        (w.body.position.z - placed.position[2]).abs() < 0.1,
        "{} against {}",
        w.body.position.z,
        placed.position[2]
    );
    assert_eq!(w.body.velocity, [0.0; 3]);
    assert_eq!(w.machine.current, 0, "standing is state 0");
    assert_eq!(w.machine.step_ms, 50.0);
}

/// How far the lowest supporting contact stands above the ground under it at `t`, the mesh
/// posed as the ground contact finds it: on the frames it plays then, between its step's ends.
fn lowest_contact(w: &Walker, t: f64, ground: &Ground) -> f32 {
    let state = &w.controller.states[w.machine.current];
    let (position, turn, frames) = (w.drawn(t).0, w.drawn_turn(t), w.frames(t));
    let feet = w.feet.as_ref().expect("the hero's feet are its control points");
    state
        .contacts
        .iter()
        .filter(|c| c.flags & CONTACT_SUPPORT != 0)
        .filter_map(|c| feet.place(c.point, frames))
        .map(|at| {
            let p = position + turn * at;
            p.z - ground.search(p, w.radius).on.expect("ground under a foot").point.z
        })
        .fold(f32::MAX, f32::min)
}

#[test]
#[ignore = "needs the game install"]
fn holding_w_runs_the_hero_at_fourteen_metres_a_second_in_run_steps() {
    let (mut w, ground, _) = hero();
    let start = w.body.position;
    w.body.command = [0.0, 1.0, 0.0];
    let (mut t, mut frames, mut landed) = (0.0, 0, 0);
    while t < 2000.0 {
        t += 1000.0 / 60.0;
        w.advance(t, &ground);
        frames += 1;
        // A fall is taken only while it stays above the lift, and a lift puts the
        // lowest foot on the ground, in every frame, between steps too (docs/24, "Holding the
        // body on the ground").
        let gap = lowest_contact(&w, t, &ground);
        assert!(gap > -1e-3, "a foot {gap} under the ground at {t} ms");
        if w.body.fall_speed == 0.0 {
            assert!(gap < 1e-3, "landed, yet the lowest foot is {gap} up at {t} ms");
            landed += 1;
        }
    }
    assert!(landed > frames / 3, "{landed} of {frames} frames find it on a foot");
    assert_eq!(w.body.velocity[1], 14.0);
    assert!((73..=96).contains(&w.machine.current), "a run cycle state, not {}", w.machine.current);
    // A run step strides 0.46-0.49 (docs/24): 33-35 ms at 14 m/s.
    assert!((32.0..36.0).contains(&w.machine.step_ms), "{}", w.machine.step_ms);
    let travelled = w.body.position - start;
    let along = travelled.dot(w.body.forward());
    // Short of 28: the first 0.3 s start up through transitions that move the body
    // only by their root stride.
    assert!(along > 22.0 && along < 28.0, "{along} m in 2 s");

    w.body.command = [0.0; 3];
    w.advance(4000.0, &ground);
    assert_eq!(w.body.velocity, [0.0; 3]);
    assert_eq!(w.machine.current, 0, "stopped, standing again");
    assert!(lowest_contact(&w, 4000.0, &ground).abs() < 1e-3, "standing on a foot");
}

#[test]
#[ignore = "needs the game install"]
fn a_running_hero_lands_three_steps_a_run_cycle() {
    let (mut w, ground, _) = hero();
    w.body.command = [0.0, 1.0, 0.0];
    let mut t = 0.0;
    while t < 1000.0 {
        t += 1000.0 / 60.0;
        w.advance(t, &ground);
    }
    w.landed.clear();
    let mut entered = Vec::new();
    let mut last = w.machine.step_start_ms;
    while t < 2000.0 {
        t += 1000.0 / 60.0;
        w.advance(t, &ground);
        if w.machine.step_start_ms != last {
            last = w.machine.step_start_ms;
            for c in w.landed.drain(..) {
                entered.push((w.machine.current, c));
            }
        }
    }
    // docs/13, "A footstep, end to end": the left foot lands entering 90 and 78, the right
    // entering 78, once a 0.405 s cycle.
    let per_second = entered.len() as f32;
    assert!((6.0..=9.0).contains(&per_second), "{per_second} steps in a second: {entered:?}");
    let states: std::collections::BTreeSet<usize> = entered.iter().map(|&(s, _)| s).collect();
    assert!(states.iter().all(|s| [78, 90].contains(s)), "{entered:?}");
}

/// A state without bit `0x10000` is drawn where node 0's own animation has carried it by the
/// phase (`Control.dll:0x10015b65`-`0x10015ca7`; docs/24, "Collision between objects"). Over the
/// install's 1690 states, 889 carry the bit -- every building's, tree's, stone's and round's
/// among them -- and 801 do not, all in the walking chassis and the walking animals: 450 in
/// nine controllers of `bases.rlb` and 351 in three of `animals.rlb`. On the Small Walking
/// Chs's run, state 82, frames 123 to 131 carry node 0 13.66 m forward and 2.6 m up by the
/// stride's middle: drawn so, the body bounds where a straight share would hold it level.
#[test]
#[ignore = "needs the game install"]
fn a_walkers_stride_is_drawn_along_its_own_animation_and_the_small_walker_bounds() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut counts = std::collections::BTreeMap::<(&str, bool), usize>::new();
    let mut walking = std::collections::BTreeSet::new();
    for library in ["animals.rlb", "bases.rlb", "fortif.rlb", "static.rlb", "system.rlb", "weapon.rlb"] {
        let archive = Archive::open(&gamedir::resolve(&game, library).unwrap()).unwrap();
        for entry in archive.entries.iter().filter(|e| e.tag() == control::CTL_TAG) {
            let c = control::parse(archive.read(entry).unwrap(), &entry.name).unwrap();
            for s in &c.states {
                *counts.entry((library, s.by_velocity())).or_default() += 1;
                if !s.by_velocity() {
                    walking.insert(entry.name.to_ascii_lowercase());
                }
            }
        }
    }
    let total: usize = counts.values().sum();
    let without: usize = counts.iter().filter(|((_, v), _)| !v).map(|(_, n)| n).sum();
    assert_eq!((total, without), (1690, 801), "{counts:?}");
    assert_eq!((counts[&("bases.rlb", false)], counts[&("animals.rlb", false)]), (450, 351));
    assert_eq!(
        walking.into_iter().collect::<Vec<_>>(),
        [
            "a_a_l1.ctl",
            "a_a_l4.ctl",
            "a_a_l5.ctl",
            "r_b_01.ctl",
            "r_b_05.ctl",
            "r_b_06.ctl",
            "r_h_01.ctl",
            "r_h_02.ctl",
            "r_h_03.ctl",
            "r_l_01.ctl",
            "r_m_01.ctl",
            "r_t_01.ctl"
        ]
    );

    let bases = Archive::open(&gamedir::resolve(&game, "bases.rlb").unwrap()).unwrap();
    let c = control::parse(bases.read_name("r_l_01.ctl").unwrap(), "r_l_01.ctl").unwrap();
    let body = mesh::parse(bases.read_name("r_l_01.msh").unwrap(), "r_l_01.msh").unwrap();
    assert_eq!((c.states[82].pair_b, c.states[82].by_velocity()), ([123.0, 131.0], false));
    let mut w = Walker::new(c, &body, &[], Vec3::new(500.0, 500.0, 0.0), 0.0);
    w.machine.current = 82;
    (w.machine.step_start_ms, w.machine.step_ms, w.machine.q, w.machine.q_prev) = (0.0, 400.0, 1.0, 1.0);
    let from = w.from.0;
    let rise = |t: f64| w.drawn(t).0 - from;
    assert!((rise(200.0).z - 2.60).abs() < 0.01, "{}", rise(200.0));
    assert!((rise(200.0).y - 8.99).abs() < 0.01, "{}", rise(200.0));
    assert!(rise(400.0).z.abs() < 1e-4 && (rise(400.0).y - 13.66).abs() < 0.01, "{}", rise(400.0));
}

/// Every mission's `sky.wea` names a material for the sun and for the moon, and
/// [`parkan_sim::sky::body_texture`] picks each body's own slot — 3 and 4, which the
/// engine and the file agree on without either deriving the index from the other
/// (`docs/10-sky.md`, "Where the sun stands").
#[test]
#[ignore = "needs the game install"]
fn every_missions_sky_names_a_sun_and_a_moon_the_body_slots_pick_out() {
    use parkan_sim::sky::{Body, body_texture};
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut seen = 0;
    let mut extents: Vec<f32> = Vec::new();
    for entry in walkdir(&game) {
        let Ok(bytes) = std::fs::read(&entry) else { continue };
        let Ok(mut a) = parkan_formats::sky::parse(&bytes, &entry.display().to_string()) else {
            continue;
        };
        let wea = entry.with_file_name("sky.wea");
        let Ok(w) = std::fs::read(&wea) else { continue };
        a.textures = parkan_formats::wea::parse(&w).materials;
        seen += 1;
        let sun = body_texture(&a, Body::Sun).unwrap_or_default().to_ascii_uppercase();
        let moon = body_texture(&a, Body::Moon).unwrap_or_default().to_ascii_uppercase();
        assert!(sun.starts_with("ENV_SUN"), "{}: sun slot 3 is {sun:?}", entry.display());
        assert!(
            moon.starts_with("ENV_MOON") || moon.starts_with("ENV_SUN"),
            "{}: moon slot 4 is {moon:?}",
            entry.display()
        );
        for k in &a.keyframes {
            let (across, up) = (k.intensity[0], k.intensity[1]);
            assert!(across >= up, "{}: a body is never taller than it is wide", entry.display());
            extents.extend([across, up]);
        }
    }
    assert_eq!(seen, 29, "the shipped skies");
    assert_eq!(extents.len(), 656 * 2, "every keyframe's two extents");
    // The extents are a factor, not a length: none is anywhere near a world size.
    let (lo, hi) = extents.iter().fold((f32::MAX, 0.0_f32), |(l, h), &v| (l.min(v), h.max(v)));
    assert!((lo - 0.4).abs() < 1e-6, "the smallest extent is 0.4, not {lo}");
    assert!((hi - 3.3).abs() < 1e-6, "the largest is 3.3, not {hi}");
}

/// Every mission's `sky.wea` names a nebula and a cloud sheet in slots 0 and 2, and a
/// lens-flare sprite in each of 5 and 6, which is what the sky's other layers draw with
/// (`docs/10-sky.md`, "The three layers and their texture coordinates").
///
/// Slot 1, the stars, is named on all 29 too -- and nothing draws it.
#[test]
#[ignore = "needs the game install"]
fn every_missions_sky_names_a_nebula_a_cloud_sheet_and_two_flare_sprites() {
    use parkan_sim::sky::role_texture;
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let mut seen = 0;
    for entry in walkdir(&game) {
        let Ok(bytes) = std::fs::read(&entry) else { continue };
        let Ok(mut a) = parkan_formats::sky::parse(&bytes, &entry.display().to_string()) else {
            continue;
        };
        let wea = entry.with_file_name("sky.wea");
        let Ok(w) = std::fs::read(&wea) else { continue };
        a.textures = parkan_formats::wea::parse(&w).materials;
        seen += 1;
        let at = |role| role_texture(&a, role).unwrap_or_default().to_ascii_uppercase();
        let (file, nebula, clouds) = (entry.display(), at("nebula"), at("clouds"));
        assert!(nebula.starts_with("ENV_NEBULA"), "{file}: slot 0 is {nebula:?}");
        // 28 of the 29 name `ENV_CLOUDS`; CAMPAIGN.01/Mission.01 names `TOK51`, whose
        // texture is 16 pixels square and wholly transparent, so it has no clouds at all.
        assert!(clouds.starts_with("ENV_CLOUDS") || clouds == "TOK51", "{file}: slot 2 is {clouds:?}");
        assert_eq!(at("stars"), "ENV_STARS", "{file}: slot 1, which nothing draws");
        assert_eq!(at("flare"), "ENV_FLARE_00", "{file}: slot 5");
        assert_eq!(at("flare2"), "ENV_FLARE_01", "{file}: slot 6");
    }
    assert_eq!(seen, 29, "the shipped skies");
}

/// The dome's colours carry a day's worth of alpha, which is what shows the nebula under
/// them: clear overhead at night, solid by day, and solid at the rim throughout.
#[test]
#[ignore = "needs the game install"]
fn the_domes_apex_goes_clear_at_night_while_its_rim_stays_solid() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (mut clear_apex, mut apexes, mut horizons, mut solid_horizons) = (0, 0, 0, 0);
    let mut scene_solid = 0;
    for entry in walkdir(&game) {
        let Ok(bytes) = std::fs::read(&entry) else { continue };
        let Ok(a) = parkan_formats::sky::parse(&bytes, &entry.display().to_string()) else { continue };
        for k in &a.keyframes {
            apexes += 1;
            clear_apex += usize::from(k.colour(parkan_formats::sky::APEX_SLOT)[3] == 0);
            scene_solid += usize::from(k.colour(parkan_formats::sky::SCENE_COLOUR_SLOT)[3] == 255);
            for slot in parkan_formats::sky::HORIZON_SLOTS {
                horizons += 1;
                solid_horizons += usize::from(k.colour(slot)[3] == 255);
            }
        }
    }
    assert_eq!(apexes, 656, "every shipped keyframe");
    assert_eq!(clear_apex, 355, "the apex is wholly clear on 355 of them");
    assert_eq!((horizons, solid_horizons), (2624, 2594), "the horizon is solid on all but 30");
    // The control: a slot that carries no alpha of its own is 255 on every one.
    assert_eq!(scene_solid, 656, "slot 20, the scene colour, is opaque throughout");
}

fn walkdir(game: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![game.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("sky.ske")) {
                out.push(p);
            }
        }
    }
    out
}

/// The attach reads each contact's height with the mesh posed at frame 0, both pairs (0, 0)
/// at time and weight 0 (`Control.dll:0x10019e2c`, `0x10019e39`), whatever it held before
/// (docs/13, "A footstep, end to end"). Frame 0 is the rest key of every node of every mesh
/// the install ships, 1845 on 435 meshes, so the planted states are the same from either
/// pose: over the 98 controllers `objects.rlb` pairs with a mesh and control points, 1546 of
/// their 2633 contacts plant.
#[test]
#[ignore = "needs the game install"]
fn a_feet_load_height_is_frame_zeros_which_is_every_shipped_nodes_rest() {
    use parkan_formats::objects::Library;
    use parkan_sim::machine::Feet;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let (mut meshes, mut nodes) = (0, 0);
    for entry in std::fs::read_dir(&game).unwrap() {
        let Ok(archive) = Archive::open(&entry.unwrap().path()) else { continue };
        for e in archive.entries.iter().filter(|e| e.name.to_ascii_lowercase().ends_with(".msh")) {
            let Ok(m) = mesh::parse(archive.read(e).unwrap(), &e.name) else { continue };
            meshes += 1;
            for n in 0..m.nodes.len() {
                nodes += 1;
                assert_eq!(m.local_pose(n), m.blended_pose(n, 0.0, 0.0, 0.0), "{} node {n}", e.name);
            }
        }
    }
    assert_eq!((meshes, nodes), (435, 1845));

    let objects = gamedir::resolve(&game, "objects.rlb").unwrap();
    let library = Library::open(&objects).unwrap();
    let mut seen = std::collections::HashSet::new();
    let (mut graphs, mut contacts, mut planted) = (0, 0, 0);
    for entry in &Archive::open(&objects).unwrap().entries {
        let Some(r) = library.get(&entry.name) else { continue };
        let (Some(c), Some(m), Some(p)) =
            (r.slot_with_suffix("ctl"), r.slot_with_suffix("msh"), r.slot_with_suffix("cpt"))
        else {
            continue;
        };
        if !seen.insert([&c.member, &m.member, &p.member].map(|s| s.to_ascii_lowercase())) {
            continue;
        }
        let read = |lib: &str, member: &str| {
            let archive = Archive::open(&gamedir::resolve(&game, lib)?).ok()?;
            archive.read_name(member).ok().map(<[u8]>::to_vec)
        };
        let (Some(cb), Some(mb), Some(pb)) =
            (read(&c.library, &c.member), read(&m.library, &m.member), read(&p.library, &p.member))
        else {
            continue;
        };
        let controller = control::parse(&cb, &c.member).unwrap();
        if controller.states.iter().all(|s| s.contacts.is_empty()) {
            continue;
        }
        let mesh = mesh::parse(&mb, &m.member).unwrap();
        let feet = Feet { mesh: std::rc::Rc::new(mesh.clone()), points: cpt::parse(&pb, &p.member).unwrap() };
        graphs += 1;
        for s in &controller.states {
            for k in &s.contacts {
                contacts += 1;
                planted += usize::from(feet.planted(k.point, s));
                // From the rest pose, as this engine once had it: the same answer.
                let Some(point) = feet.points.get(usize::try_from(k.point).unwrap_or(usize::MAX)) else {
                    continue;
                };
                let Some(node) = usize::try_from(point.nodes().0).ok().filter(|&n| n < mesh.nodes.len())
                else {
                    continue;
                };
                let b = f64::from(s.pair_b[1]);
                let z =
                    |pose: parkan_formats::pose::Pose| pose.apply(point.position.map(f64::from))[2] as f32;
                let last = z(mesh.world_pose_by(node, |n| mesh.blended_pose(n, b, b, 1.0)));
                let from_rest = (last - z(mesh.world_pose(node))).abs() <= control::PLANTED_WITHIN;
                assert_eq!(from_rest, feet.planted(k.point, s), "{} point {}", c.member, k.point);
            }
        }
    }
    assert_eq!((graphs, contacts, planted), (98, 2633, 1546));
}

/// Whether the cell walk changes what a mover's segment meets (docs/28, "A building's faces are
/// met cell by cell"): over every shipped mesh with a cell, in its rest pose, each face a mover's
/// segment does not pass is run into from 0.25, 1 and 3 m in front of it, along its normal. The
/// engine's segment meets every shut face it crosses from the front, so it stops at every one;
/// `CBuilding`'s query ([`parkan_sim::cells::Lists::first_face`]) stops it only where the walk
/// from the segment's start, through any portal it strikes, meets that face or one before it.
/// From a quarter metre the difference is a door's, met from outside its room: a door's node
/// hangs under the room it closes, so from the exterior its faces are met only through a
/// doorway struck from its front.
#[test]
#[ignore = "needs the game install"]
fn the_cell_walk_leaves_out_a_doors_faces_from_outside_its_room() {
    use parkan_formats::mesh::{BATCH_TWO_SIDED, NODE_CELL, NODE_INTERIOR};
    use parkan_sim::cells::{BATCH_PORTAL, Lists, NODE_DOOR};
    use parkan_sim::combat::Part;
    use parkan_sim::solid::{Solid, SolidFace};
    use std::collections::{BTreeMap, BTreeSet};
    use std::rc::Rc;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let skip = |f: &SolidFace| f.triangle_flags & 4 != 0 || f.batch_flags & BATCH_PORTAL != 0;
    let (mut meshes, mut faces, mut two_sided) = (0, 0, 0);
    // By the distance run from: the faces not met, and of them a door's and a room cell's own.
    let mut through = [(0usize, 0usize, 0usize); 3];
    // A door's faces by whether their front stands in a room, and whether they are met.
    let mut doors = BTreeMap::<(bool, bool), usize>::new();
    let mut seen = BTreeSet::new();
    for library in ["animals.rlb", "bases.rlb", "fortif.rlb", "static.rlb", "system.rlb", "weapon.rlb"] {
        let archive = Archive::open(&gamedir::resolve(&game, library).unwrap()).unwrap();
        for entry in archive.entries.iter().filter(|e| e.name.to_ascii_lowercase().ends_with(".msh")) {
            let Ok(m) = mesh::parse(archive.read(entry).unwrap(), &entry.name) else { continue };
            if !m.nodes.iter().any(|n| n.flags & NODE_CELL != 0)
                || !seen.insert(entry.name.to_ascii_lowercase())
            {
                continue;
            }
            meshes += 1;
            let lists = Lists::new(&m);
            let mut portals = vec![false; m.triangles.len()];
            for b in m.batches.iter().filter(|b| b.flags & BATCH_PORTAL != 0) {
                let (first, count) = b.triangles();
                portals.iter_mut().skip(first).take(count).for_each(|p| *p = true);
            }
            let rest = (0..m.nodes.len()).map(|n| m.world_pose(n)).collect();
            let part = Part {
                mesh: Rc::new(m),
                nodes: rest,
                scale: 1.0,
                life: None,
                host: None,
                portals: Rc::new(portals),
            };
            let solid = Solid::from_parts(std::slice::from_ref(&part), Vec3::ZERO, 1.0e4, true, |_, _| None);
            for sn in &solid.nodes {
                let flags = part.mesh.nodes[sn.node].flags;
                let door = flags & NODE_DOOR != 0;
                let room = flags & (NODE_CELL | NODE_INTERIOR) == NODE_CELL | NODE_INTERIOR;
                for face in solid.faces[sn.faces.clone()].iter().filter(|f| !skip(f)) {
                    faces += 1;
                    two_sided += usize::from(face.batch_flags & BATCH_TWO_SIDED != 0);
                    let centre = (face.a + face.b + face.c) / 3.0;
                    for (k, d) in [0.25, 1.0, 3.0].into_iter().enumerate() {
                        let from = centre + face.normal * d;
                        let met = lists
                            .first_face(&solid, &part, from, centre - face.normal * 0.05, skip)
                            .is_some();
                        if !met {
                            through[k].0 += 1;
                            through[k].1 += usize::from(door);
                            through[k].2 += usize::from(room);
                        }
                        if door && k == 0 {
                            let in_room = lists.start(&part, from, true) != lists.exterior;
                            *doors.entry((in_room, met)).or_default() += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!((meshes, faces, two_sided), (21, 38129, 228));
    assert_eq!(through, [(366, 356, 4), (763, 316, 441), (2735, 310, 2419)]);
    assert_eq!(doors, BTreeMap::from([((false, false), 356), ((false, true), 150), ((true, true), 478)]));
}

/// What holds a mover at a shut door the cell walk leaves out (docs/28, "A building's faces are
/// met cell by cell"): the push-out, which visits the agent's nodes whole, a door's unless it
/// stands open (`AniMesh.dll:0x1000dd13`). A shut doorway's conditional `0x20` does not: the walk
/// goes through any face whose batch word carries 8 (`Terrain.dll:0x1005b04e`), and neither of the
/// pair's filters excludes `0x20` (`Control.dll:0x1001db48`, 8 and `0x200`). So over the 21 meshes
/// with a cell, in their rest pose, at each of the 356 door faces whose segment from a quarter
/// metre in front the walk does not meet, a sphere of the hero's 1.59 m walked at it in quarter
/// metre steps from 2 m in front, each step pushed as the pair pushes against a building, never
/// takes its centre through the face: 208 are walls, which hold a walker, and 148 the tops of
/// leaves flagged floor (2), which a walker's push-out passes and the ground contact stands it
/// on, and which hold a flyer, whose collision flags carry 8, with the walls.
#[test]
#[ignore = "needs the game install"]
fn the_push_out_holds_a_mover_at_a_shut_door_the_cell_walk_leaves_out() {
    use parkan_formats::mesh::NODE_CELL;
    use parkan_sim::cells::{BATCH_PORTAL, Lists, NODE_DOOR};
    use parkan_sim::combat::Part;
    use parkan_sim::solid::{FLOOR_FACE, Solid, SolidFace, push};
    use std::collections::BTreeSet;
    use std::rc::Rc;

    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let skip = |f: &SolidFace| f.triangle_flags & 4 != 0 || f.batch_flags & BATCH_PORTAL != 0;
    const RADIUS: f32 = 1.59;
    let (mut left_out, mut floors, mut held) = (0, 0, [0, 0]);
    let mut seen = BTreeSet::new();
    for library in ["animals.rlb", "bases.rlb", "fortif.rlb", "static.rlb", "system.rlb", "weapon.rlb"] {
        let archive = Archive::open(&gamedir::resolve(&game, library).unwrap()).unwrap();
        for entry in archive.entries.iter().filter(|e| e.name.to_ascii_lowercase().ends_with(".msh")) {
            let Ok(m) = mesh::parse(archive.read(entry).unwrap(), &entry.name) else { continue };
            if !m.nodes.iter().any(|n| n.flags & NODE_CELL != 0)
                || !seen.insert(entry.name.to_ascii_lowercase())
            {
                continue;
            }
            let lists = Lists::new(&m);
            let mut portals = vec![false; m.triangles.len()];
            for b in m.batches.iter().filter(|b| b.flags & BATCH_PORTAL != 0) {
                let (first, count) = b.triangles();
                portals.iter_mut().skip(first).take(count).for_each(|p| *p = true);
            }
            let rest = (0..m.nodes.len()).map(|n| m.world_pose(n)).collect();
            let part = Part {
                mesh: Rc::new(m),
                nodes: rest,
                scale: 1.0,
                life: None,
                host: None,
                portals: Rc::new(portals),
            };
            let solid = Solid::from_parts(std::slice::from_ref(&part), Vec3::ZERO, 1.0e4, true, |_, _| None);
            for sn in solid.nodes.iter().filter(|sn| part.mesh.nodes[sn.node].flags & NODE_DOOR != 0) {
                for face in solid.faces[sn.faces.clone()].iter().filter(|f| !skip(f)) {
                    let centre = (face.a + face.b + face.c) / 3.0;
                    let met = lists.first_face(
                        &solid,
                        &part,
                        centre + face.normal * 0.25,
                        centre - face.normal * 0.05,
                        skip,
                    );
                    if met.is_some() {
                        continue;
                    }
                    let floor = face.triangle_flags & FLOOR_FACE != 0;
                    left_out += 1;
                    floors += usize::from(floor);
                    // A walker's push-out passes a floor, which the ground contact stands it on
                    // instead; a flyer's, whose collision flags carry 8, takes the floors too.
                    for keeps_floors in [false, true] {
                        if floor && !keeps_floors {
                            continue;
                        }
                        let mut at = centre + face.normal * 2.0;
                        let mut through = false;
                        for _ in 0..16 {
                            let to = at - face.normal * 0.25;
                            let next = to + push(at, to, RADIUS, &solid, keeps_floors, Some((&lists, &part)));
                            through |= parkan_sim::hit::plane_crossing(at, next, face.normal, face.a)
                                .is_some_and(|q| {
                                    parkan_sim::hit::inside(q, face.a, face.b, face.c, face.normal)
                                });
                            at = next;
                        }
                        held[usize::from(keeps_floors)] += usize::from(!through);
                    }
                }
            }
        }
    }
    assert_eq!((left_out, floors), (356, 148));
    assert_eq!(held, [208, 356], "held at the door, a walker by its walls and a flyer by all of it");
}

/// The hero's running cycle on computers on for longer and longer: twelve steps of 32.8 to 34.8 ms at
/// 14 m/s, 405.4 ms, each rounded by the state clock's single (docs/24, "The state clock is a
/// single"). Each length but the first is one the recordings' footsteps are heard at: 400.1 ms in Part 6,
/// 408.3 and 408.1 in Parts 3 and 4, 384.9 and 383.3 in Parts 7 and 8. The strides are whole, so
/// he covers the same 5.675 m in each and runs 5.6% faster on the last.
#[test]
#[ignore = "needs the game install"]
fn a_running_heros_cycle_is_as_long_as_the_clocks_step_makes_it() {
    for (hours, cycle) in [(0.0, 405.4), (7.0, 400.0), (12.0, 408.0), (24.0, 384.0), (50.0, 384.0)] {
        let (mut w, ground, _) = hero();
        w.uptime = Uptime::new(hours * 3_600_000.0);
        w.body.command = [0.0, 1.0, 0.0];
        let (mut entered, mut last, mut moved) = (Vec::new(), w.machine.step_start_ms, Vec::new());
        for frame in 1..=360 {
            w.advance(f64::from(frame) * 1000.0 / 60.0, &ground);
            if w.machine.step_start_ms != last && w.machine.current == 78 {
                entered.push(w.machine.step_start_ms);
                moved.push(w.from.0.truncate());
            }
            last = w.machine.step_start_ms;
        }
        let n = entered.len() - 1;
        let measured = (entered[n] - entered[2]) / (n - 2) as f64;
        assert!((measured - cycle).abs() < 0.1, "{hours} h: {measured} ms a cycle, not {cycle}");
        let metres = (moved[n] - moved[n - 1]).length();
        assert!((5.4..5.7).contains(&metres), "{hours} h: {metres} m a cycle");
    }
}
