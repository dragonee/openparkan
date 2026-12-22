//! The light a building's rooms shine on whoever stands in them (docs/24-motion.md, "A building's
//! rooms light whoever stands in them").
//!
//! A room is lit by its lightmaps, which a unit in it cannot take. What it takes instead is six
//! directional lights of its own, along both ways of its own three axes, which its draw asks the
//! building to colour (`AniMesh.dll:0x1000b480`): the building adds up its mesh's area lights at
//! the unit's middle, once for each way (`0x10011260`).

use glam::Vec3;

/// One of the building's area lights in the world: a flat patch, the side it shines to, its
/// colour and its area in square metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    pub position: Vec3,
    pub normal: Vec3,
    pub colour: Vec3,
    pub area: f32,
}

/// The ways the six lights travel in the unit's own frame, in the game's order
/// (`AniMesh.dll:0x10007d70`).
pub const WAYS: [Vec3; 6] = [Vec3::NEG_Y, Vec3::Y, Vec3::X, Vec3::NEG_X, Vec3::NEG_Z, Vec3::Z];

/// What a patch's light is multiplied by (`0x10020a38`).
const STRENGTH: f32 = 3.0;
/// What a light that travels against the patch's way keeps of the cosine, made positive
/// (`0x10020a3c`): the side of a unit turned from a lamp takes a tenth of it.
const AGAINST: f32 = 0.1;

/// The colours of the six lights that travel along `ways`, for a unit whose middle is at `at`.
///
/// Each patch gives a light 3 × its area × cos α × cos β ÷ d², its colour's three channels
/// alike: d how far the middle is, α between the patch's normal and the way to the middle, β
/// between that way and the light's. A middle behind the patch takes nothing. Every patch
/// counts, whatever room it is in, and nothing stands in its way: neither the walls nor a reach.
pub fn gather(patches: impl IntoIterator<Item = Patch>, at: Vec3, ways: [Vec3; 6]) -> [Vec3; 6] {
    let mut sums = [Vec3::ZERO; 6];
    for p in patches {
        let away = at - p.position;
        let square = away.length_squared();
        let facing = away.dot(p.normal);
        if facing <= 0.0 {
            continue;
        }
        for (sum, way) in sums.iter_mut().zip(ways) {
            let along = away.dot(way);
            let along = if along < 0.0 { along * -AGAINST } else { along };
            *sum += p.colour * (STRENGTH * p.area * facing * along / (square * square));
        }
    }
    sums
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAMP: Patch =
        Patch { position: Vec3::ZERO, normal: Vec3::Z, colour: Vec3::new(1.0, 0.5, 0.0), area: 8.0 };

    /// Straight over an 8 m² patch at 2 m: the light travelling up takes 3 × 8 ÷ 4, the one
    /// travelling down a tenth of that, and the four across it nothing.
    #[test]
    fn a_patch_lights_the_way_it_shines_and_a_tenth_the_other_way() {
        let got = gather([LAMP], Vec3::new(0.0, 0.0, 2.0), WAYS);
        assert!((got[5] - LAMP.colour * 6.0).length() < 1e-5, "{got:?}");
        assert!((got[4] - LAMP.colour * 0.6).length() < 1e-5, "{got:?}");
        assert!(got[..4].iter().all(|c| *c == Vec3::ZERO), "{got:?}");
    }

    /// It falls as the square of the distance, both cosines on it, and adds up patch by patch;
    /// behind a patch, or in its plane, there is none of it.
    #[test]
    fn a_patch_falls_with_the_square_and_gives_nothing_behind_it() {
        let up = |at: Vec3| gather([LAMP], at, WAYS)[5].x;
        assert!((up(Vec3::Z * 4.0) * 4.0 - up(Vec3::Z * 2.0)).abs() < 1e-5);
        let aslant = Vec3::new(3.0, 0.0, 3.0);
        assert!((up(aslant) - 24.0 * 0.5 / 18.0).abs() < 1e-5, "{}", up(aslant));
        assert_eq!(gather([LAMP], Vec3::NEG_Z, WAYS), [Vec3::ZERO; 6]);
        assert_eq!(gather([LAMP], Vec3::X, WAYS), [Vec3::ZERO; 6]);
        let two = gather([LAMP, LAMP], aslant, WAYS);
        assert!((two[5].x - 2.0 * up(aslant)).abs() < 1e-5);
    }
}
