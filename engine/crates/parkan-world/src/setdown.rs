//! A tree or a stone is set down on the ground as it joins the mission
//! (docs/24-motion.md, "A tree or a stone is set down once"): lifted or let down until its
//! contact points stand on the ground under them and, where its state's righting bits say so,
//! stood along that ground's slope. A burning crater on a hillside leans with the hill, and its
//! flame with it.

use anyhow::Result;
use glam::{Quat, Vec3};
use parkan_formats::control::State;
use parkan_formats::cpt::ControlPoint;
use parkan_formats::mission::{KIND_ROCK, KIND_VEGETATION, Mission};
use parkan_formats::pose::{IDENTITY, Pose};
use parkan_sim::combat::Part;
use parkan_sim::ground::Ground;
use parkan_sim::motion::{RIGHT_TO_GROUND, RIGHT_UP};

use crate::assembly::Assembly;
use crate::battle::Battle;
use crate::robot;

/// The least lean the set-down takes off, in radians (`Control.dll:0x100192f8`).
const LEAST_TURN: f32 = 0.01;

fn vec(v: [f64; 3]) -> Vec3 {
    Vec3::from_array(v.map(|c| c as f32))
}

/// A turn about `pivot` after a move by `by`.
fn about(pivot: Vec3, turn: Quat, by: Vec3) -> Pose {
    let shift = |v: Vec3| Pose { translation: v.to_array().map(f64::from), rotation: IDENTITY.rotation };
    let [x, y, z, w] = turn.to_array().map(f64::from);
    let turn = Pose { translation: [0.0; 3], rotation: [w, x, y, z] };
    shift(by + pivot).compose(&turn).compose(&shift(-pivot))
}

/// The ground a contact point finds: the point of the face straight over or under it, and the
/// face's normal.
type Found = Option<(Vec3, Vec3)>;

/// What the attach moves a tree or a stone by (`Control.dll:0x100319a5` -> `0x10018800`), as a
/// motion of the world: the object `part` is the whole of, in its first state `state`, with the
/// control points `points`, a node sphere of `radius` and the hull's up `up`.
///
/// Each contact point looks for the ground as a machine's does (`0x100195a0`, [`Ground::find`]).
fn set_down(
    ground: &Ground,
    state: &State,
    points: &[ControlPoint],
    part: &Part,
    up: Vec3,
    radius: f32,
) -> Option<Pose> {
    let contacts: Vec<(Vec3, Found)> = state
        .contacts
        .iter()
        .filter_map(|c| {
            let point = points.get(usize::try_from(c.point).ok()?)?;
            let pose = part.nodes.get(usize::try_from(point.nodes().0).ok()?)?;
            let at = vec(pose.apply(point.position.map(|v| f64::from(v * part.scale))));
            Some((at, ground.find(None, at, radius).on.map(|h| (h.point, h.normal))))
        })
        .collect();
    (!contacts.is_empty()).then(|| settle(&contacts, state.mode, up))
}

/// The motion that sets `contacts` down, for a state of flags `mode` on a hull whose up is `up`.
///
/// A state that aims at the world's up ([`RIGHT_UP`]) moves by the mean height of the ground over
/// the contacts and, placed upright as every tree and stone is, does not turn. One that aims at
/// the ground ([`RIGHT_TO_GROUND`]) measures those heights along its own up, and turns about the
/// contacts' middle: on one contact, until its up is the normal of the face under it
/// (`0x100190ae`, `0x100191ac`); on three or more, by the mean of the turns that would each bring
/// one contact to its ground (`0x10018f52`-`0x10019058`). Two contacts, which no shipped tree or
/// stone has, take a third rule (`0x100190cb`), and here the second.
fn settle(contacts: &[(Vec3, Found)], mode: u32, up: Vec3) -> Pose {
    let share = 1.0 / contacts.len() as f32;
    let middle = contacts.iter().map(|(at, _)| *at).sum::<Vec3>() * share;
    let along_ground = mode & RIGHT_UP == 0 && mode & RIGHT_TO_GROUND != 0;
    let up = if along_ground { up } else { Vec3::Z };
    // How far along `up` the ground's face lies from each contact; one that finds none stays.
    let gaps: Vec<f32> = contacts
        .iter()
        .map(|(at, on)| {
            on.filter(|(_, n)| n.dot(up) != 0.0).map_or(0.0, |(p, n)| (p - *at).dot(n) / n.dot(up))
        })
        .collect();
    let gap = gaps.iter().sum::<f32>() * share;
    let lean = match (contacts, along_ground) {
        (_, false) => Vec3::ZERO,
        ([(_, on)], true) => on.map_or(Vec3::ZERO, |(_, n)| {
            let axis = up.cross(n);
            axis.normalize_or_zero() * axis.length().min(1.0).asin()
        }),
        (several, true) => {
            let turn = |((at, _), own): (&(Vec3, Found), &f32)| {
                let out = *at - middle;
                out.cross(up).normalize_or_zero() * (own - gap).atan2(out.length())
            };
            several.iter().zip(&gaps).map(turn).sum::<Vec3>() * share
        }
    };
    let lean = if lean.length() < LEAST_TURN { Quat::IDENTITY } else { Quat::from_scaled_axis(lean) };
    about(middle, lean, up * gap)
}

/// Every tree and stone of `mission` set down on `ground`; the targets moved.
///
/// The buildings stand by then, and their floors are ground: the mission's records join sorted
/// by kind, buildings first (docs/24, "A tree or a stone cuts the areals it stands on"). The
/// areals are cut before it and are not cut again: the object is filed under the landscape as the
/// file places it, and only then hears of its attach.
pub fn stand(
    assembly: &mut Assembly,
    mission: &Mission,
    battle: &mut Battle,
    ground: &Ground,
) -> Result<Vec<usize>> {
    let mut moved = Vec::new();
    for (t, placed) in battle.placed.iter().enumerate() {
        let object = &mission.objects[placed.object];
        if !matches!(object.kind, KIND_VEGETATION | KIND_ROCK) {
            continue;
        }
        let Some(root) = assembly.parts(object.kind, &object.path).into_iter().find(|p| p.host == -1) else {
            continue;
        };
        let Some(controller) = robot::controller(assembly, &root.record)? else { continue };
        let points = robot::control_points(assembly, &root.record)?;
        let target = &mut battle.combat.targets[t];
        let (Some(state), Some(part)) = (controller.states.first(), target.parts.first()) else { continue };
        // The file turns every one about z alone.
        if let Some(by) = set_down(ground, state, &points, part, Vec3::Z, target.aim_radius) {
            target.carry(&by);
            moved.push(t);
        }
    }
    Ok(moved)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The plane through `at` with normal `n`, as a contact at `p` finds it.
    fn plane(at: Vec3, n: Vec3, p: Vec3) -> (Vec3, Found) {
        let z = at.z - (n.x * (p.x - at.x) + n.y * (p.y - at.y)) / n.z;
        (p, Some((Vec3::new(p.x, p.y, z), n)))
    }

    fn turned(by: &Pose, v: Vec3) -> Vec3 {
        vec(parkan_formats::pose::rotate(by.rotation, v.to_array().map(f64::from)))
    }

    fn moved(by: &Pose, p: Vec3) -> Vec3 {
        vec(by.apply(p.to_array().map(f64::from)))
    }

    #[test]
    fn one_contact_comes_to_the_ground_and_the_hull_stands_along_the_face_under_it() {
        let slope = Vec3::new(0.3, -0.4, 1.0).normalize();
        let foot = Vec3::new(100.0, 50.0, 12.0);
        let by = settle(&[plane(Vec3::new(100.0, 50.0, 10.0), slope, foot)], RIGHT_TO_GROUND, Vec3::Z);
        assert!((moved(&by, foot) - Vec3::new(100.0, 50.0, 10.0)).length() < 1e-4);
        assert!((turned(&by, Vec3::Z) - slope).length() < 1e-4, "its up is the face's normal");
    }

    #[test]
    fn a_state_that_aims_at_the_worlds_up_is_only_moved_and_no_ground_moves_nothing() {
        let slope = Vec3::new(0.3, -0.4, 1.0).normalize();
        let foot = Vec3::new(3.0, 4.0, 2.0);
        let by = settle(&[plane(Vec3::new(3.0, 4.0, 5.0), slope, foot)], RIGHT_UP, Vec3::Z);
        assert!((moved(&by, foot) - Vec3::new(3.0, 4.0, 5.0)).length() < 1e-4);
        assert_eq!(turned(&by, Vec3::Z), Vec3::Z);
        let by = settle(&[(foot, None)], RIGHT_TO_GROUND, Vec3::Z);
        assert!((moved(&by, foot) - foot).length() < 1e-5);
    }

    #[test]
    fn a_lean_under_a_hundredth_of_a_radian_is_left() {
        let foot = Vec3::ZERO;
        let slope = |a: f32| Vec3::new(a.sin(), 0.0, a.cos());
        let by = |a: f32| settle(&[plane(foot, slope(a), foot)], RIGHT_TO_GROUND, Vec3::Z);
        assert_eq!(turned(&by(0.009), Vec3::Z), Vec3::Z);
        assert!(turned(&by(0.011), Vec3::Z).x > 0.01);
    }

    #[test]
    fn a_ring_of_contacts_takes_the_mean_of_their_own_turns() {
        // On a slope rising along x, the two contacts along it would each turn by the slope and the
        // two across it by nothing: the hull comes to half of it.
        let a = 0.2_f32;
        let slope = Vec3::new(-a.sin(), 0.0, a.cos());
        let ring = [Vec3::X, Vec3::Y, Vec3::NEG_X, Vec3::NEG_Y].map(|p| plane(Vec3::ZERO, slope, p));
        let by = settle(&ring, RIGHT_TO_GROUND, Vec3::Z);
        let up = turned(&by, Vec3::Z);
        assert!(up.x < 0.0 && up.y.abs() < 1e-5);
        assert!((up.z.acos() - a / 2.0).abs() < 1e-3, "{}", up.z.acos());
        assert!(moved(&by, Vec3::ZERO).length() < 1e-5, "about the contacts' middle");
    }
}
