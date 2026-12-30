//! Effects as they run: `docs/11-effects/`, "How an effect runs" and "Bolts,
//! streams and fades", and `engine/design/r5-effects.md`.
//!
//! An instance places a template on a frame and keeps its clock; effect time
//! *t* runs 0 to 1 by the time mode, and each emitter acts only inside its window
//! of *t*. Read and followed: the window, every fade value, a burst's count, a
//! bolt's sprites along its line and their width, a stream's emission into its ring,
//! bit 8's draw over the scene, and the (low, high, jitter, exponent) channels that
//! place and size a sprite or a particle, and the way a burst's particle is turned.

use std::collections::VecDeque;
use std::rc::Rc;

use glam::Vec3;
use parkan_formats::fxid::{
    EMITTER_FLAG, EMITTER_LIGHT, EMITTER_SOUND, Effect, Emitter, FX_DELETE_AT_END, FX_HELD_BY_DAY,
    FX_HELD_BY_NIGHT, FX_JITTER, FX_KEEP_WHEN_DAMAGED, FX_KEEP_WHEN_HIDDEN, FX_PING_PONG, FX_START_OFF,
    FX_TIMES_LINEAR, TIME_LIFE_INVERSE, TIME_LOOP, TIME_MOTION, TIME_ONCE, TIME_POINT_INVERSE, TIME_REVERSE,
    TIME_SPEED, TIME_SPIN,
};
use serde::{Deserialize, Serialize};

/// Header flag 0x400: draw nothing while the tested point is hidden (`Effect.dll:0x10008016`).
pub const FX_HIDE_OCCLUDED: u32 = 0x400;
/// Header flag 0x2000: the sprites' fog factor is held at 1 (docs/11, "How an effect sprite is
/// coloured"). `env_lightning` alone carries it, so a bolt shows across the map.
pub const FX_NO_FOG: u32 = 0x2000;
/// Header flag 0x1000: hand the emitters the manager's target point every manager tick
/// (`Effect.dll:0x10006349`), which a bolt takes for its start (`0x10003070`).
pub const FX_TARGET_POINT: u32 = 0x1000;

/// Where an effect sits: an origin and three axes whose lengths carry a size, as
/// a control point's vector does (`docs/07-objects/`, "CTPT").
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub origin: Vec3,
    pub axes: [Vec3; 3],
    /// Built from three control points, so the axes are those points' own direction vectors
    /// and the frame is the matrix the draw turns a sprite through ([`Frame::basis`]).
    pub points: bool,
}

/// The side the game squares one direction with, wherever it builds a frame or a sprite's
/// basis about a single vector (`Control.dll:0x10003ef0`, `Effect.dll:0x100038d0`,
/// `0x1000d110`, and the sprite draw's own at `0x10009453`): the vector's horizontal
/// perpendicular (−y, x, 0), normalised where the vector has a z and left as it is where it
/// has none -- and **on the axes a fixed one**: the x axis where the vector's x is exactly 0,
/// the y axis where its y is and its x is not (the triples at `Control.dll:0x10041d80` and
/// `0x10041d90`, `Effect.dll:0x100247c8` and `0x100247d8`). So a vector straight up or down
/// never degenerates, and the vectors along +y and −x get the opposite of the side their
/// perpendicular would have been.
pub fn side_of(d: Vec3) -> Vec3 {
    if d.x != 0.0 && d.y != 0.0 {
        let side = Vec3::new(-d.y, d.x, 0.0);
        if d.z != 0.0 { side.normalize_or(Vec3::X) } else { side }
    } else if d.x != 0.0 {
        Vec3::Y
    } else {
        Vec3::X
    }
}

impl Frame {
    /// A frame at `origin` built about the one direction `x`, all three axes `size` long: the
    /// direction is the **first** axis, [`side_of`] it the second and their cross product,
    /// direction × side, the third. That is the matrix `Control.dll:0x10003ef0` writes -- its
    /// columns the direction, the side, the cross and the origin (`0x1000400b`–`0x1000405b`)
    /// -- which an explosion's effect is placed with (`0x1001181a`) and a load group's effect
    /// on one control point named three times ([`Frame::from_points`]).
    pub fn along(origin: Vec3, x: Vec3, size: f32) -> Self {
        let x = x.normalize_or(Vec3::X);
        let y = side_of(x);
        let z = x.cross(y);
        Self { origin, axes: [x * size, y * size, z * size], points: false }
    }

    /// The frame three control points give (action 4, `Control.dll:0x10002d8d`): their
    /// centroid, and their vectors as the axes. The handler builds the identity and writes
    /// each direction into a row of it, the centroid into the fourth, and hands that matrix
    /// to the effect -- so the frame *is* a matrix, and the axes' own lengths are in it.
    ///
    /// Three equal directions -- every one of the 690 load-group records that names one point
    /// three times, each sign, lamp and screen -- go down the handler's other branch
    /// (`0x10002c42`): an orientation built about the unit direction (`0x10003ef0`,
    /// [`Frame::along`]), scaled alike on all three axes by the direction's length
    /// (`0x10002c7b`–`0x10002cfd`, `0x10003ea0`). The direction lands where a triple's first
    /// point does, on the first axis; the second is its side and the third their cross
    /// (docs/13, "A frame about one direction").
    pub fn from_points(points: [(Vec3, Vec3); 3]) -> Self {
        let origin = (points[0].0 + points[1].0 + points[2].0) / 3.0;
        let d = points[0].1;
        if points.iter().all(|p| p.1 == d) && d.length() > 0.0 {
            return Self::along(origin, d, d.length());
        }
        Self { origin, axes: [points[0].1, points[1].1, points[2].1], points: true }
    }

    /// The frame as a basis a sprite is drawn through, where it is one: three control-point
    /// directions that are not all in a plane.
    ///
    /// A frame built about one direction is an orientation scaled alike, and is not one of
    /// these.
    /// *Measured*: 189 records name three distinct points and exactly one of those, the
    /// hero chassis's `aim_fire_S`, has its directions in a plane.
    pub fn basis(&self) -> Option<[Vec3; 3]> {
        let [x, y, z] = self.axes;
        let scale = x.length() * y.length() * z.length();
        (self.points && x.cross(y).dot(z).abs() > scale * 1e-3).then_some(self.axes)
    }

    pub fn point(&self, local: Vec3) -> Vec3 {
        self.origin + self.axes[0] * local.x + self.axes[1] * local.y + self.axes[2] * local.z
    }

    /// A point of the world in the frame's own space, its axes `scale` times as long, as the
    /// manager's emitter loop puts the eye there before it hands it to the emitters
    /// (`Effect.dll:0x100080da`, `g_FastProc` slot `0x68`, `Ngi32.dll:0x100248f0`): the point
    /// less the origin, projected on each axis and divided by that axis's squared length. That
    /// is the inverse of a matrix whose axes are square to one another, whatever their lengths;
    /// `None` where an axis has no length.
    pub fn local(&self, scale: f32, world: Vec3) -> Option<Vec3> {
        let to = world - self.origin;
        let mut out = Vec3::ZERO;
        for (i, axis) in self.axes.iter().enumerate() {
            let axis = *axis * scale;
            let squared = axis.length_squared();
            if squared <= 0.0 || !squared.is_finite() {
                return None;
            }
            out[i] = axis.dot(to) / squared;
        }
        Some(out)
    }

    /// How far `eye` stands from the frame's origin in the units of the frame `scale` times
    /// as large: the length of the eye as an emitter's update is handed it, in the instance's
    /// space ([`Frame::local`]). The instance's matrix carries its scale -- the placement's
    /// columns times the size asked for times the header's (`Effect.dll:0x10007c90`), under
    /// the owner's node (`0x10008469`) -- so the scale divides the distance as an axis's
    /// length does. A frame with an axis of no length gives the distance in the world.
    pub fn local_distance(&self, scale: f32, eye: Vec3) -> f32 {
        self.local(scale, eye).map_or((eye - self.origin).length(), Vec3::length)
    }

    /// The matrix a stream's particle keeps as it leaves `origin`, which its draw turns it
    /// through in place of the instance's (`Effect.dll:0x10011b83`–`0x10011e81`, kept in the
    /// ring's 64-byte slot and copied out at `0x10012279`). **Every axis of it is a unit long**:
    ///
    /// - the first is the way the effect `moved` from its stamped place, or, where that way is
    ///   exactly nothing, the frame's own first axis, made unit (`g_FastProc`'s `+0x34`,
    ///   `0x10011bd6`). A still effect gets both by turns, and now and then an upright one
    ///   ([`Stream`]);
    /// - the second is the frame's **third** axis crossed with the first and made unit by
    ///   `g_FastProc`'s `+0x98` (`0x10011de4`), which normalises a vector in place and answers
    ///   the length it had (`Ngi32.dll:0x10024a50`, its SSE builds `0x1001dfa0` and `0x1001df50`);
    ///   where that length is not above 0 the frame about the first alone stands in
    ///   (`0x10011e75`, [`Frame::along`]);
    /// - the third is the first crossed with the second (`0x10011e07`).
    ///
    /// So neither the frame's lengths nor the instance's scale reach a stream's particle: its
    /// place and size are the block's figures in metres, laid along the way it travelled.
    pub fn stream_particle(origin: Vec3, moved: Vec3, axes: [Vec3; 3]) -> Self {
        let first = if moved.length_squared() != 0.0 { moved } else { axes[0] };
        let x = first.normalize_or(Vec3::X);
        let side = axes[2].cross(x);
        let length = side.length();
        if length.is_nan() || length <= 0.0 {
            return Self::along(origin, x, 1.0);
        }
        let y = side / length;
        Self { origin, axes: [x, y, x.cross(y)], points: false }
    }
}

/// A type-1 block's fields (docs/11, "Type 1 is a light"): its kind, and the start and end of
/// its position, colour (RGBA) and range, each lerped by the progress through its window.
pub const LIGHT_KIND_AT: usize = 4;
pub const LIGHT_POSITION_AT: (usize, usize) = (16, 28);
pub const LIGHT_DIRECTION_AT: (usize, usize) = (40, 52);
pub const LIGHT_COLOUR_AT: (usize, usize) = (64, 80);
pub const LIGHT_RANGE_AT: (usize, usize) = (112, 116);
/// The colour's jitter, a spread for each of its four channels, and the range's: every update
/// of a light that is on adds a uniform in ± half of each (`Effect.dll:0x1000f89a`–`0x1000f9a4`,
/// `0x1000fa8e`–`0x1000faf7`).
pub const LIGHT_COLOUR_JITTER_AT: usize = 96;
pub const LIGHT_RANGE_JITTER_AT: usize = 120;
/// The three attenuation terms, handed to the manager as they stand (`0x1000fb94`–`0x1000fbb8`,
/// record `+0x38`, `+0x3c`, `+0x40`): the constant, linear and quadratic terms of a falloff on
/// the distance left to the range, as Direct3D's `D3DLIGHT2` has them
/// ([`PointLight::diffuse_at`]).
pub const LIGHT_ATTENUATION_AT: usize = 124;
/// What a light record says of a light the light manager keeps: a point light, its flags.
/// `0x80000000` lights only its owner; `0x20000000` is passed over by the shade's emulation,
/// and lights a surface only through its vertices.
pub const LIGHT_OWNER_ONLY: u32 = 0x8000_0000;
pub const LIGHT_NOT_EMULATED: u32 = 0x2000_0000;
/// How long an instance keeps what its last update drew while nobody draws it: the manager
/// updates one once 100 ms have passed since its last update (`Effect.dll:0x100081a7`–
/// `0x100081bc`, the 100 at `0x1001e4e4`). A drawn instance's flag `0x40` lets every pass
/// through ([`DRAWN_GRACE_MS`]; docs/11, "Who hands a manager its time").
pub const UPDATE_INTERVAL_MS: f64 = 100.0;
/// How long after an update that finds the instance drawn every update goes through: the
/// update takes the flag `0x40` its draw set as a deadline 50 ms on (`Effect.dll:0x1000817a`–
/// `0x1000818b`, the 50 at `0x1001e4e8`), clears it, and passes while it is before that
/// deadline (`0x1000818e`–`0x100081a5`). So an instance drawn on every pass updates on every
/// pass, at any frame rate, and one that stops being drawn keeps that pace for 50 ms more.
pub const DRAWN_GRACE_MS: f64 = 50.0;
/// What a range that is not above 0 becomes (`Effect.dll:0x1000fb7b`–`0x1000fb8c`).
pub const LIGHT_LEAST_RANGE: f32 = 0.01;

/// A type-1 block's kind as the light it asks the manager for (`Effect.dll:0x1000f649`): a
/// point light's flags, or `None` for the directional (3) and parallel-point (4) kinds.
pub fn point_light_flags(kind: u32) -> Option<u32> {
    match kind {
        1 => Some(LIGHT_OWNER_ONLY),
        2 | 5 => Some(0),
        6 => Some(LIGHT_OWNER_ONLY | LIGHT_NOT_EMULATED),
        7 => Some(LIGHT_NOT_EMULATED),
        _ => None,
    }
}

/// A point light an effect drives this frame, where it stands in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointLight {
    pub position: Vec3,
    pub colour: Vec3,
    pub range: f32,
    pub flags: u32,
    /// The block's three attenuation terms, as they stand.
    pub attenuation: [f32; 3],
}

impl PointLight {
    /// What the light gives a vertex at `at` whose normal is `normal`, before the material's
    /// diffuse multiplies it, as the shade's own lighter works it out
    /// (`CShade::ShadeIndexedStrided`, `Terrain.dll:0x1004df70`, and the point-light routine it
    /// calls, `Ngi32.dll:0x100164f0`): nothing past the range (`0x100165bb`) or on a vertex
    /// turned away (`0x1001663d`); otherwise the colour times the cosine at the vertex times
    /// a₀ + a₁ x + a₂ x², where x = (range − d) ÷ range is the share of the range left
    /// (`0x10016678`–`0x100166ac`). It is `D3DLIGHT2`'s falloff, on the record's three terms in
    /// their own order: the 447 blocks with (0, 1, 0) fall in a straight line from the light to
    /// nothing at their range, and the 170 with (0, 1, 1) start at twice the colour.
    ///
    /// The device's own lights are not used: `UseDXLighting`, the shade's setting 29, is 0 as
    /// compiled (`0x1005fcce`) and nothing sets it, so every lit item goes to this lighter
    /// (`0x1002fe50`) and the builder that would hand Direct3D the same list is never reached.
    pub fn diffuse_at(&self, at: Vec3, normal: Vec3) -> Vec3 {
        let to = self.position - at;
        let d = to.length();
        if d > self.range || d <= 0.0 || self.range <= 0.0 {
            return Vec3::ZERO;
        }
        let facing = normal.normalize_or_zero().dot(to / d);
        if facing <= 0.0 {
            return Vec3::ZERO;
        }
        let x = (self.range - d) / self.range;
        let [a0, a1, a2] = self.attenuation;
        self.colour * (facing * (a0 + a1 * x + a2 * x * x))
    }
}

/// What one light emitter's last update drew: the colour's jitter and the range's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct LightJitter {
    colour: Vec3,
    range: f32,
}

/// The shade's light template drawn over a lit triangle (`Terrain.dll:0x1002a130`, docs/11,
/// "What a light does to a surface"): the square of half-side sqrt(range² − d²) about the
/// light's foot on the triangle's plane, its first axis the outward normal of the edge from
/// the first vertex to the second, clipped to the triangle by its three edge planes, each
/// corner with its (u, v) on the template's texture. Empty when the light is past the range
/// from the plane or from any edge's side plane; a light behind the face counts.
///
/// The triangle's normal is its cross made unit by [`crate::estimate::normalize`], so it is
/// 1 + ε long, and the foot, the light less the normal times d, is 2 d ε past the triangle's
/// plane: the whole square lies that far under the triangle, or over it. What the vertex nudge
/// lifts it by is less than that near the eye where the light is high, and there the ground hides
/// it (docs/11, "The disc's plane is off by the normalise's error").
pub fn light_disc(tri: [Vec3; 3], light: Vec3, range: f32) -> Vec<(Vec3, [f32; 2])> {
    use crate::estimate::normalize;
    let n = normalize((tri[1] - tri[0]).cross(tri[2] - tri[0]));
    if n == Vec3::ZERO {
        return Vec::new();
    }
    let d = n.dot(light - tri[0]);
    if d.abs() > range {
        return Vec::new();
    }
    let edges: [(Vec3, f32); 3] = std::array::from_fn(|k| {
        let m = normalize((tri[(k + 1) % 3] - tri[k]).cross(n));
        (m, -m.dot(tri[k]))
    });
    if edges.iter().any(|&(m, w)| m.dot(light) + w > range) {
        return Vec::new();
    }
    let r = (range * range - d * d).max(0.0).sqrt();
    let centre = light - n * d;
    let (u, v) = (edges[0].0 * r, edges[0].0.cross(n) * r);
    // The corners' (u, v) run 0 to 0.99 (`0x1002aacf`–`0x1002ab1f`).
    let polygon = vec![
        (centre + u + v, [0.0, 0.0]),
        (centre - u + v, [0.99, 0.0]),
        (centre - u - v, [0.99, 0.99]),
        (centre + u - v, [0.0, 0.99]),
    ];
    clip_to_triangle(polygon, tri)
}

/// A polygon on a triangle's plane cut to the triangle (`Terrain.dll:0x100504a0`): Sutherland–
/// Hodgman against the three planes that stand on its edges, each the edge across the face's
/// normal made unit, through the edge's first corner, keeping the side the triangle is on and
/// carrying each corner's (u, v) along the cut. A light's disc is cut so, and a robot's shadow.
pub fn clip_to_triangle(mut polygon: Vec<(Vec3, [f32; 2])>, tri: [Vec3; 3]) -> Vec<(Vec3, [f32; 2])> {
    let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize_or_zero();
    if n == Vec3::ZERO {
        return Vec::new();
    }
    let edges: [(Vec3, f32); 3] = std::array::from_fn(|k| {
        let m = (tri[(k + 1) % 3] - tri[k]).cross(n).normalize_or_zero();
        (m, -m.dot(tri[k]))
    });
    for &(m, w) in &edges {
        let side = |p: Vec3| m.dot(p) + w;
        let mut kept = Vec::with_capacity(polygon.len() + 1);
        for i in 0..polygon.len() {
            let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
            let (sa, sb) = (side(a.0), side(b.0));
            if sa <= 0.0 {
                kept.push(a);
            }
            if (sa <= 0.0) != (sb <= 0.0) {
                let f = sa / (sa - sb);
                let uv = [a.1[0] + (b.1[0] - a.1[0]) * f, a.1[1] + (b.1[1] - a.1[1]) * f];
                kept.push((a.0 + (b.0 - a.0) * f, uv));
            }
        }
        polygon = kept;
        if polygon.is_empty() {
            break;
        }
    }
    polygon
}

/// A type-4 block's distance its sprite reaches its full size at, in the frame's units:
/// 500 on every glow the buildings carry.
pub const FLARE_REACH_AT: usize = 200;

/// A sound block's +4: 2 or 3 make it a loop (`Effect.dll:0x10012d3e`).
pub const SOUND_MODE_AT: usize = 4;
pub const SOUND_LOOPS: [u32; 2] = [2, 3];

/// A sound block's place in its instance's frame at the two ends of its window, +16 and +28
/// (`Effect.dll:0x10012d44`–`0x10012da7`). *Measured*: the two agree on all 517 sound blocks,
/// and 24 of them stand off the frame's origin — 23 loops at (0, −3, 0), `hero_breath` and the
/// animals' calls and breath among them, and `env_lightning` at (0, 0, −1).
pub const SOUND_POSITION_AT: (usize, usize) = (16, 28);

/// What a sound emitter asks of the sound server.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CueKind {
    /// Play once, stopping and starting again a copy still playing.
    Once,
    /// Play, and play again each time it ends, until stopped.
    Loop,
    /// Stop the loop with this cue's key.
    Stop,
    /// Where the sound with this cue's key is now, while it plays (`0x1001300b`): the
    /// server is handed its position, near and far each update. Its `sound` is empty.
    Move,
}

/// A sound to play: a type-2 emitter's `sounds.lib` member, where, and the distances
/// it is heard fully and last heard at (+64, +68). `key` names the instance and the
/// emitter, so a loop can be stopped.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    pub sound: String,
    pub position: Vec3,
    pub near: f32,
    pub far: f32,
    pub key: (u64, usize),
    pub kind: CueKind,
}

/// A quad to draw: a material, a centre, a length along a direction and a width.
#[derive(Clone, Debug, PartialEq)]
pub struct Sprite {
    pub material: String,
    pub centre: Vec3,
    /// The quad's long side, as a vector; a camera-facing rectangle when this is zero.
    pub along: Vec3,
    /// Across the quad: its cross-section where `along` is set, and across the camera where
    /// it faces one.
    pub width: f32,
    /// Up the camera, for a quad that faces one; `along` gives the long side of one that does
    /// not, and this is its width over again.
    pub height: f32,
    /// The fade value the emitter hands the renderer; 0 is not drawn. It stands in for the
    /// material's ambient alpha, so it scales the texture's alpha (docs/11, "Bolts, streams
    /// and fades").
    pub alpha: f32,
    /// What its look's ambient colour is multiplied by: white as an emitter makes it, and the
    /// colour the material's track glides to between two keys once the draw has asked where
    /// the track stands (docs/11, "How an effect sprite is coloured").
    pub colour: [f32; 3],
    /// Drawn with the depth test off: an emitter with bit 8 whose effect's tested point
    /// is in view (`Effect.dll:0x10009930`, `Terrain.dll:0x100282c6`), or a beacon's.
    pub overlay: bool,
    /// The texture's u runs along the quad's long side and v across it, as a bolt's sprites
    /// take theirs (`Effect.dll:0x10009b90`); otherwise u runs across.
    pub lengthwise: bool,
    /// Where along its texture a lengthwise sprite begins, and how many times it repeats it.
    pub repeat: [f32; 2],
    /// How long this sprite's own material has been running, ms. A stream's particle counts
    /// from when it left, and everything else from the instance's start.
    pub age_ms: f32,
    /// Where its material's animation stands, 0 to 1 of the track's whole length: the draw
    /// hands this to the material manager's `GetMaterialPhase` (vtable slot 5,
    /// `World3D.dll:0x10003680`), which multiplies it by the last key's time and takes the
    /// two keys that bracket it. A fraction outside 0..1 becomes 0.5 there. See docs/11,
    /// "A phase is where its material's animation stands".
    pub phase: f32,
    /// Its fog factor held at 1, whatever its distance: header flag [`FX_NO_FOG`], effect
    /// draw flag 4 (`Effect.dll:0x1001088c`, `Terrain.dll:0x10028417`).
    pub unfogged: bool,
    /// Drawn as a hemisphere through `matrix` instead of a quad: a type-9 emitter's shape.
    pub dome: Option<Dome>,
    /// The frame to turn the quad through, each axis as long as the sprite is that way:
    /// a camera-facing unit square in this basis rather than on the screen, so a frame
    /// whose axes differ draws a long streak along its first when seen across it and a small
    /// one end-on ([`Frame::basis`], docs/11, "A sprite is drawn through its frame"). What is
    /// drawn with no eye carries it; every sprite but a bolt's seen from one carries its `matrix`.
    pub frame: Option<[Vec3; 3]>,
    /// The sprite's own matrix, the one its mode makes in its frame's space carried out through
    /// the frame and the size (the particle's `+0x14`, [`Instance::through`]): where the unit
    /// vectors of the sprite's own x, y and z end up in the world, about `centre`. A quad is
    /// the unit square across the first two, its (u, v) running with them; a dome's rim spans
    /// them and its pole ends on the third. `None` where the mode needs an eye and none was
    /// given, and the quad is then the camera-facing one the fields above describe.
    pub matrix: Option<[Vec3; 3]>,
    /// Drawn as these triangles, in the world, instead of a quad: a type-10 block's lump
    /// ([`debris_shape`]). Empty on everything else.
    pub facets: Vec<Facet>,
    /// Which lump this is: the instance's number, and its emitter's index over its particle's
    /// within the block. The game lights a lump once, at its first draw, and keeps the colours
    /// (`Effect.dll:0x1000be08`–`0x1000bead`); this is what the caller keeps them by. `None` on
    /// everything but a lump.
    pub lump: Option<(u64, u32)>,
}

/// One triangle of a type-10 block's lump, in the world, with its corners' (u, v) across the
/// material and the normals they are lit by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facet {
    pub corners: [Vec3; 3],
    pub uv: [[f32; 2]; 3],
    /// Each corner's normal in the world, as the lump stands at this draw: the shape table's,
    /// which is **the table vertex itself made unit**, its direction from the lump's centre
    /// (the six static initialisers from `Effect.dll:0x10009d10` put each table vertex through
    /// `g_FastProc`'s `+0x34` and pack it × 127 into signed bytes), and which the vertex's own
    /// displacement does not move (`0x1000c42a`–`0x1000c5ab`). So the shade's lighter, which
    /// takes a lump's colours once at its first draw (slot 32, `Terrain.dll:0x100290a0`), lights
    /// it as a rounded stone and not as flat facets.
    pub normals: [Vec3; 3],
}

/// A type-9 emitter's hemisphere, one of the shade's three (`Terrain.dll:0x10027a20`,
/// `0x100273b0`, `0x100276a0`): a **unit-radius** half sphere in the sprite's own space, its
/// pole at (0, 0, 1) and its rim the unit circle of the xy plane, cut into `segments` around and
/// `rings` from the pole to the rim; the sprite's matrix carries it into the world. It is drawn
/// from both sides -- the item's draw flags are 4, which turns culling off
/// (`Terrain.dll:0x100282a3`, `Ngi32.dll:0x10007662`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dome {
    pub segments: u8,
    pub rings: u8,
    /// The texture is laid over the whole dome as seen down its pole, (u, v) = ((x + 1) / 2,
    /// (y + 1) / 2) of each vertex (`0x100275ff`, `0x10027959`); otherwise every facet takes
    /// the whole texture, as a quad does (`0x10028bbe`).
    pub projected: bool,
}

/// A type-9 block's shape (`+200`), which the sprite's update turns into the shade's shape
/// code 3, 5 or 6 (`Effect.dll:0x100138c8`; any other value draws nothing), and the detail
/// each gives its dome at each of the four levels the code's top two bits carry (tables
/// `Terrain.dll:0x1009a750` and `0x1009a780`): around, and from pole to rim. The level is the
/// instance's ([`level`]), and over 3 the block is not drawn (`Effect.dll:0x100138f1`).
pub const DOME_SHAPE_AT: usize = 200;
pub const DOME_DETAIL: [[(u8, u8); 4]; 3] = [
    [(8, 3), (6, 3), (5, 2), (4, 1)],
    [(16, 6), (12, 5), (10, 4), (8, 3)],
    [(24, 9), (20, 8), (16, 6), (10, 4)],
];
/// A type-9 block's `+204`: 0 lays the texture over the whole dome (code bit `0x8000000`,
/// `Effect.dll:0x1001390e`), anything else gives every facet the whole of it.
pub const DOME_TILED_AT: usize = 204;
/// A type-3, 4 or 9 block's **sprite mode** (`+4`), which the load copies to the particle's
/// `+0xc` (`Effect.dll:0x100103d2`) and the draw switches on (`0x100093ed`).
pub const SPRITE_MODE_AT: usize = 4;
/// Mode 0: the sprite faces the eye, in its frame's space.
pub const SPRITE_FACING: u32 = 0;
/// Mode 1: it lies along its direction channel and turns about that to face the eye.
pub const SPRITE_AXIAL: u32 = 1;
/// Mode 2: it is square to its direction channel, whatever the eye.
pub const SPRITE_TURNED: u32 = 2;
/// A type-3, 4 or 9 block's direction channel, lerped by the progress through the window with
/// no exponent (`Effect.dll:0x1001077e`, the particle's slot 4).
pub const SPRITE_DIRECTION_AT: (usize, usize) = (76, 88);

/// [`Instance::through`] in any frame `scale` times as large: a type-3, 4 or 9 sprite's in its
/// instance's, and a stream's particle's in the particle's own matrix, which carries no length
/// and no scale (`Effect.dll:0x10012279`, [`Frame::stream_particle`]).
pub fn through_frame(
    frame: &Frame,
    scale: f32,
    mode: u32,
    local: Vec3,
    size: Vec3,
    direction: Vec3,
    eye: Option<Vec3>,
) -> Through {
    let axes = frame.axes.map(|a| a * scale);
    let view = || eye.and_then(|eye| frame.local(scale, eye)).map(|eye| eye - local);
    let d = direction;
    let basis = match mode {
        SPRITE_FACING => {
            let Some(v) = view() else { return Through::Unturned };
            let Some(v) = v.try_normalize() else { return Through::Hidden };
            let side = side_of(v);
            [side, v.cross(side), v]
        }
        SPRITE_AXIAL => {
            let Some(v) = view() else { return Through::Unturned };
            if v.dot(d).abs() == 1.0 {
                return Through::Hidden;
            }
            match v.cross(d).try_normalize() {
                Some(w) => [d, w, d.cross(w)],
                None => {
                    let side = side_of(d);
                    [d, side, d.cross(side)]
                }
            }
        }
        SPRITE_TURNED => {
            let side = side_of(d);
            [side, d.cross(side), d]
        }
        _ => return Through::Unturned,
    };
    if axes.iter().any(|a| a.length_squared() <= 0.0) {
        return Through::Unturned;
    }
    Through::Matrix(
        basis.map(|b| axes[0] * (size.x * b.x) + axes[1] * (size.y * b.y) + axes[2] * (size.z * b.z)),
    )
}

/// Whether a type-7 block's particles are streaks along their own travel ([`through_travel`]):
/// a `+4` of 1, which its load writes as sprite mode 3 into the `+0xc` of every particle of the
/// burst, and any other value as mode 0 (`Effect.dll:0x100019d0`–`0x100019fb`).
pub fn burst_streaks(e: &Emitter) -> bool {
    e.kind == 7 && word(e, SPRITE_MODE_AT) == 1
}

/// The matrix of a burst's particle in **mode 3** (`Effect.dll:0x10009575`–`0x10009721`), a
/// streak along the way it went since its last draw: `from` is where that draw left it in the
/// world (the particle's `+0x54`, written at `0x100098fc`) and `local` where it is now in
/// `frame`, `scale` times as large.
///
/// `from` is put into the frame as the eye is, and *d* is the unit vector from it to `local`;
/// nothing is drawn where the particle has not moved (`0x10009608`). The basis is mode 1's with
/// that *d* -- (*d*, *w*, *d* × *w*), *w* the unit *v* × *d* and *v* the way to the eye -- and
/// **the size stretches the basis and not the frame** (`0x100098ab`): x along the travel and y
/// across it, whichever way that lies in the frame, where every other mode lays x, y and z along
/// the frame's axes.
pub fn through_travel(
    frame: &Frame,
    scale: f32,
    from: Vec3,
    local: Vec3,
    size: Vec3,
    eye: Option<Vec3>,
) -> Through {
    let axes = frame.axes.map(|a| a * scale);
    let Some(eye) = eye.and_then(|eye| frame.local(scale, eye)) else { return Through::Unturned };
    let Some(d) = frame.local(scale, from).and_then(|from| (local - from).try_normalize()) else {
        return Through::Hidden;
    };
    let v = eye - local;
    if v.dot(d).abs() == 1.0 {
        return Through::Hidden;
    }
    let w = v.cross(d).try_normalize().unwrap_or_else(|| side_of(d));
    let basis = [d * size.x, w * size.y, d.cross(w) * size.z];
    Through::Matrix(basis.map(|b| axes[0] * b.x + axes[1] * b.y + axes[2] * b.z))
}

/// What a sprite's mode makes of it this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Through {
    /// Its own matrix in the world.
    Matrix([Vec3; 3]),
    /// The draw gives up: the eye is on the sprite, or a mode-1 sprite is seen straight down
    /// its direction (`Effect.dll:0x1000943e`, `0x100097a6`).
    Hidden,
    /// Not worked out: no eye was given to a mode that needs one, the frame has an axis of no
    /// length, or the mode is one no sprite block carries.
    Unturned,
}

/// The level at which an instance is not drawn at all (`Effect.dll:0x10007e79`).
pub const LEVEL_HIDDEN: u32 = 8;

/// Which of the shade's two answers an instance's level is (`CShade` slot 19,
/// `Terrain.dll:0x10047fe0`): the query is handed the **world class of the manager's owner**
/// (the instance's `+0xc`, `Effect.dll:0x10007481`) and switches on it (`0x10048174`, the
/// table at `0x10048291`). Classes 1, 2, 4, 7, 9 and 10 -- the landscape, a unit, a round,
/// scenery -- take the robot's arm and class 3, a building, the building's; 5, 6 and 8 leave
/// the answer unwritten, and no effect manager's owner answers one of them (an agent's class
/// is 4, 9, 2 or 10 by its archive tag, or its owner's, `AniMesh.dll:0x1000314c`–`0x100031c5`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Arm {
    #[default]
    Robot,
    Building,
}

/// What the level's query asks of the camera: the viewport's width in pixels (camera slot 4,
/// its right less its left, `Terrain.dll:0x10047ff9`) and its **pixels per radian** (slot 27,
/// that width over the view's field of view; docs/10, "The sun and the moon are drawn"). Both
/// are the drawing camera's own view's -- its rectangle at `+0x10`, which `iron3d.dll` sets to
/// the display's (`0x10036700`), and its field at `+0x234`, which the zoom steps -- so the
/// window's width and the eye's field, as the frame is drawn, are the game's.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lens {
    pub width: f32,
    pub pixels_per_radian: f32,
}

impl Lens {
    /// A viewport `width` pixels across a field of view of `fov_x` radians.
    pub fn new(width: f32, fov_x: f32) -> Self {
        Lens { width, pixels_per_radian: if fov_x > 0.0 { width / fov_x } else { 0.0 } }
    }
}

impl Default for Lens {
    /// 1024 pixels across 1.7 rad: what a caller that draws no picture asks with. The game
    /// always asks the camera it draws through -- its view's own rectangle and field, the
    /// display's width and the unit camera's field, zoom and all (docs/11, "An instance's
    /// level") -- as the window does here; 1.7 is the reflection camera's starting field
    /// (`Terrain.dll:0x1001ffd7`), kept so the tests' distances hold.
    fn default() -> Self {
        Lens::new(1024.0, 1.7)
    }
}

/// The settings the level's two arms scale by, as compiled: no `shade.cfg` ships
/// (docs/10, "The render settings"). `RobotDetail` (7), `RobotBestLOD` (8) and
/// `BuildingDetail` (14), which the shade keeps at its `+0x1648`, `+0x1644` and `+0x164c`
/// (`Terrain.dll:0x10046cd6`–`0x10046d32`).
pub const ROBOT_DETAIL: f32 = 1.0;
pub const ROBOT_BEST_LOD: bool = true;
pub const BUILDING_DETAIL: f32 = 1.0;

/// How large a sphere stands on the screen, as the level's query measures it
/// (`Terrain.dll:0x10048092`–`0x10048146`): the viewport's whole width where the eye is
/// inside it, and otherwise the camera's pixels per radian times the angle its radius
/// subtends, atan2(r, sqrt(d² − r²)).
pub fn seen_size(lens: Lens, eye: Vec3, (centre, radius): (Vec3, f32)) -> f32 {
    let d2 = (eye - centre).length_squared();
    let r2 = radius * radius;
    if d2 < r2 { lens.width } else { lens.pixels_per_radian * radius.atan2((d2 - r2).sqrt()) }
}

/// An instance's **level** from its size on the screen, in pixels (`Terrain.dll:0x1004817b`,
/// `0x10048210`). The robot's arm: under 4 it is not drawn; under 70 the size is scaled by
/// `RobotDetail` and gives 3 under 8, 2 under 30 and 1 under 70; anything else is 0, or 1
/// when `RobotBestLOD` is 0. The building's: the size times `BuildingDetail` is not drawn
/// under 10, and gives 3 under 40, 2 under 80, 1 under 120 and 0 from there.
pub fn level(arm: Arm, size: f32) -> u32 {
    match arm {
        Arm::Robot => {
            let best = u32::from(!ROBOT_BEST_LOD);
            if size < 4.0 {
                return LEVEL_HIDDEN;
            }
            if size >= 70.0 {
                return best;
            }
            match size * ROBOT_DETAIL {
                s if s < 8.0 => 3,
                s if s < 30.0 => 2,
                s if s < 70.0 => 1,
                _ => best,
            }
        }
        Arm::Building => match size * BUILDING_DETAIL {
            s if s < 10.0 => LEVEL_HIDDEN,
            s if s < 40.0 => 3,
            s if s < 80.0 => 2,
            s if s < 120.0 => 1,
            _ => 0,
        },
    }
}

/// The two floats each settings group gives a particle's **detail number**, as the page's
/// preset 1 writes them, which `Iron_3D.ini`'s `RENDER_QUALITY=2` asks for
/// (`Effect.dll:0x1000e7c0`; docs/11, "Which effects run"): "LOD distribution" and
/// "High quality LOD", by the group in the high byte of the effect's settings id.
pub const LOD_DISTRIBUTION: [f32; 4] = [3.0, 3.0, 3.5, 5.5];
pub const HIGH_QUALITY_LOD: [f32; 4] = [0.0, 0.0, -2.0, -3.0];

/// The number a burst's or a stream's particle draws as it is made (`Effect.dll:0x1000ec50`,
/// from `0x100011d5` and `0x10011d5d`): a uniform in 0..1 times its group's distribution,
/// less its group's high-quality figure. The draw passes the particle over while the
/// instance's level is **more** than it (`0x100015eb`–`0x10001612`, `0x100120cc`–`0x100120ea`),
/// so a group-0 or group-1 effect loses a third of its particles at level 1, two thirds at 2
/// and all at 3, a group-2 effect two in seven at level 3, and a group-3 effect none.
pub fn detail_number(rng: &mut Rng, gate: u32) -> f32 {
    let group = ((gate >> 8) as usize).min(LOD_DISTRIBUTION.len() - 1);
    rng.unit() * LOD_DISTRIBUTION[group] - HIGH_QUALITY_LOD[group]
}

/// The sphere that holds two (`Effect.dll:0x10008662`–`0x100087aa`): the larger radius where
/// they share a centre or one holds the other, and otherwise the sphere about both.
fn merged((a, ra): (Vec3, f32), (b, rb): (Vec3, f32)) -> (Vec3, f32) {
    let d = (b - a).length();
    if d == 0.0 || ra - rb >= d {
        (a, ra.max(rb))
    } else if rb - ra >= d {
        (b, rb)
    } else {
        let r = (ra + rb + d) * 0.5;
        (a + (b - a) * ((r - ra) / d), r)
    }
}

/// A particle a stream left: when, from where, and what it drew as it left.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Particle {
    /// Seconds on the instance's clock when it left, which its material's clock counts from.
    born: f32,
    /// Its own matrix, every axis a unit long ([`Frame::stream_particle`]).
    frame: Frame,
    /// The number drawn for it as it left (`Effect.dll:0x10011d84`), which its material's
    /// animation stands at for its whole life when the block's +32 is negative.
    drawn: f32,
    /// Its detail number, drawn before the rest (`0x10011d5d`; [`detail_number`]).
    detail: f32,
    /// Its own far ends, drawn as it left: the block's position high end +100 and size high
    /// end +148, each axis moved by a uniform in ±half of the jitter 12 on, z first
    /// (`0x10011e81`–`0x10011f7f`).
    high: [f32; 3],
    size_high: [f32; 3],
}

/// A type-8 emitter's ring of particles, and when and where it last emitted one.
///
/// **A still effect's stamped place does not stay on it** (docs/11, "A still effect's particles
/// turn about").
/// An emission takes its way as the effect's place less the stamped one over the time since, and
/// then steps the stamped place along that way by one interval. Where the way is exactly nothing
/// the frame's first axis is written **over** it (`Effect.dll:0x10011ba9`–`0x10011bb1`), and the
/// step goes by the same three words (`0x10011c14`–`0x10011c2c`): the stamped place is pushed an
/// interval of that axis off the effect, 0.24 m on `s_tree_34`'s 3-long one. The next emissions
/// bring it back, each by the share of the time since the last that an interval is, so a particle
/// lies along the axis, the next against it, and what is left shrinks to the last bits of the three
/// coordinates. Those are not one size: a float near 1240 or 1870 steps by 0.00012 and one near 99
/// by 0.0000076, so on a leaning axis the height is the last to come home, and **a particle that
/// leaves on it alone stands straight up**. Then the way is nothing again, and it starts over.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Stream {
    emitter: usize,
    /// The last emission's stamp (`+0x24`), in seconds on the instance's clock. **0 is
    /// unset**, as the game keeps it: the load writes 0 (`0x10011257`), and so does every
    /// update that finds *t* outside the window and no particle live (`0x10011655`).
    last: f32,
    /// The stamped place (`+0x4c`), which an emission's way is measured from and stepped along.
    /// `None` until the stamp is first set, and in a save from before it was kept.
    #[serde(default)]
    at: Option<Vec3>,
    /// The interval the last update worked out (`+0x48`), which the draw ages by.
    interval: f32,
    /// The ring, the newest slot last. A slot the ring stepped to while *t* was outside the
    /// window holds no particle (`0x10011cde`–`0x10011d4e`).
    ring: VecDeque<Option<Particle>>,
}

/// A type-7 or type-10 emitter's clocks: the seconds each of its groups has been out, which
/// its fall runs on (`+0x30`, `Effect.dll:0x10001525`), and how many times each group has been
/// drawn at each level a lump draws at, which its lumps' spin runs on (`0x1000bc49`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Burst {
    emitter: usize,
    out: Vec<f32>,
    #[serde(default)]
    drawn: Vec<[u32; DEBRIS_LEVELS]>,
    /// How each group stood at its last draw and at the last one before it at another time,
    /// kept for the bursts whose particles lie along their travel ([`burst_streaks`]).
    #[serde(default)]
    stood: Vec<[Option<Stood>; 2]>,
}

/// What placed a burst's group at a draw, from which where each of its particles stood in the
/// world comes back: the game keeps the place itself with each particle (`+0x54`,
/// `Effect.dll:0x100098f7`–`0x10009905`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Stood {
    /// Seconds on the instance's clock.
    at: f32,
    frame: Frame,
    age: f32,
    /// The seconds the group had been out, by its fall's clock.
    out: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Instance {
    #[serde(with = "parkan_formats::held::effect")]
    pub effect: Rc<Effect>,
    pub frame: Frame,
    /// The size asked for, times the header's scale.
    pub scale: f32,
    pub start_ms: f64,
    pub end_ms: f64,
    pub mode: u32,
    /// The value mode 0 reads, and modes 4, 16 and 17 the owner's point value. Mode 13
    /// takes one minus it.
    pub value: f32,
    /// The owner's speed over its top speed, which modes 5–8 read and mode 15 takes the
    /// larger of (properties `0x21` and `0x11`, `Effect.dll:0x10005d56`).
    pub speed: f32,
    /// Its spin over its top spin, the same way, for modes 9–12 and 15 (`0x10005e2e`): property
    /// `0x24`, the control system's angular velocity `+0x1d4` (`Control.dll:0x1000de98`), over
    /// the frame's turn rate, triple 4, which property `0x11`'s record holds at `+0x24`.
    ///
    /// The world hands it to every effect of a unit's chassis and turret with its speed, the 31 in
    /// mode 15 among them: the dust and the walkers' and wheels' engine sounds.
    pub spin: f32,
    /// The owner's life over its life at load, property `0x31`, which mode 14 takes one
    /// minus (`0x10005f2d`): its control system's `+0x590 ÷ +0x58c` (`Control.dll:0x1000df55`).
    /// 1 is undamaged, and a mode-14 effect then holds *t* at 0. The world hands it to every
    /// effect a tree's, a building's and the hero's load group made
    /// ([`crate::critical::life_fraction`]).
    pub life: f32,
    /// Where a bolt starts: where the effect was when it started, or the manager's target
    /// point, which its owner hands it every tick when the header asks ([`FX_TARGET_POINT`]).
    pub start_point: Vec3,
    /// Its owner's own materials, list 0 of the material manager its manager took from the
    /// owner (`Effect.dll:0x10003fbc`): a type-10 block that names none draws one of them
    /// ([`debris_material`]). An explosion's is the exploding object's: a node's damage stage
    /// makes it on the object's own manager (`Control.dll:0x100117d9`, `0x100117f7`).
    pub owner_materials: Option<std::rc::Rc<[String]>>,
    seed: u32,
    /// Which arm of the shade's level its manager's owner puts it on ([`Arm`]): the caller
    /// that starts it on a building says so.
    pub arm: Arm,
    /// The state header flag 1's jitter is drawn from, one per instance rather than the
    /// module-wide one the game shares.
    rng: Rng,
    /// The state its particles' detail numbers are drawn from. The game draws them from the
    /// settings page's own state, `Effect.dll:0x10024a48`, apart from the streams'.
    detail_rng: Rng,
    /// What flag 1 last moved *t* by: the game redraws it on each update its manager's gate
    /// lets through, every pass while the effect is drawn and every 100 ms while it is not.
    jitter: f32,
    /// The state the lights' jitter is drawn from. The game's light emitter draws from its
    /// translation unit's own state, `Effect.dll:0x10024c80`, apart from the instance's
    /// (`0x10024110`) and the streams', so a light's draws leave the others' as they were.
    light_rng: Rng,
    /// What each light emitter's last update drew, in the emitters' order.
    light_jitter: Vec<LightJitter>,
    /// The instance's flag `0x40` (`+0xa0`): set by its constructor (`Effect.dll:0x10007502`)
    /// and by each draw that reaches it with a pass argument or with its level under 8
    /// (`0x10007de5`, `0x10007e8e`), and taken by the next update ([`Self::mark_drawn`]).
    drawn: std::cell::Cell<bool>,
    /// The deadline the last update that found the flag set put 50 ms on (`+0x1c`), and when
    /// the gate last let an update through (`+0x18`).
    deadline_ms: f64,
    passed_ms: Option<f64>,
    /// The caller's number for the instance, which its sounds' keys carry.
    pub id: u64,
    /// Switched on (actions 18 and 19); header flag 0x40 starts it off. An instance
    /// switched off neither updates, draws nor sounds (docs/11, "Starting, ending, switching").
    pub on: bool,
    /// The node it hangs on is gone or damaged and its header does not keep it
    /// (`Effect.dll:0x100061ae`–`0x10006211`, the byte at `+0x146`): the manager passes it over
    /// on its tick and its emitters are put out, until the node is whole again
    /// ([`Self::point_lost`]).
    pub hidden: bool,
    /// Its manager has been told it is day, bit 0 of the manager's `+0xa8`: message 23 sets it
    /// and 24 clears it (`Effect.dll:0x10003f2e`, `0x10003f46`), both the sun's
    /// ([`crate::sky::Sky::by_day`]). A lamp's *t* stands at 0 while it is set.
    pub by_day: bool,
    /// Action 11 has asked it back into its header's own mode (flag `0x20` at `+0xa0`,
    /// `Effect.dll:0x10007b40`); the first update at or past its end does it ([`Self::update`]).
    /// A start does not clear it (`0x10007b00`).
    pub back_to_own: bool,
    /// Plays none of its sounds, while it updates and draws as ever.
    pub silent: bool,
    /// The sound emitters' previous time (`+0x9c`), 0 at load, and the loops playing.
    heard_t: f32,
    looping: Vec<usize>,
    /// The one-shots started, which may still be playing.
    sounding: Vec<usize>,
    streams: Vec<Stream>,
    /// The bursts that fall and the lumps, and how long each of their groups has been out and
    /// been drawn.
    bursts: Vec<Burst>,
    /// Seconds on the instance's clock, and where the effect was, at the last update.
    updated: Option<(f32, Vec3)>,
    /// The seconds its updates have stepped since it was last drawn, which a draw adds to its
    /// bursts' clocks ([`Self::drawn_at`]).
    #[serde(default)]
    step: f32,
}

/// A lerp whose parameter is given per axis, which is how a particle's channels move
/// (`Effect.dll:0x1000d390`, `0x1000d450`).
fn lerp3_axis(lo: [f32; 3], hi: [f32; 3], s: Vec3) -> Vec3 {
    let (lo, hi) = (Vec3::from_array(lo), Vec3::from_array(hi));
    lo + (hi - lo) * s
}

/// `x` to the power of each axis's exponent (`Effect.dll:0x10011170`), which shapes a
/// channel's lerp per axis. An exponent of exactly 1.0 is taken straight, which is what
/// 6818 of the 7142 channels across the shipped drawing blocks carry on all three axes.
fn shaped(x: f32, powers: [f32; 3]) -> Vec3 {
    let curve = |p: f32| if p == 1.0 { x } else { x.max(0.0).powf(p) };
    Vec3::new(curve(powers[0]), curve(powers[1]), curve(powers[2]))
}

/// A block's four bytes at `at` read as a `uint32`.
fn word(e: &Emitter, at: usize) -> u32 {
    e.body.get(at..at + 4).map_or(0, |b| u32::from_le_bytes(b.try_into().expect("4 bytes")))
}

/// A fade value (`0x100013c2`, `0x10012322`, `0x10010881`): start + (end − start) × x^power.
pub fn fade(start: f32, end: f32, power: f32, x: f32) -> f32 {
    start + (end - start) * x.max(0.0).powf(power)
}

/// The **phase** a sprite (types 3, 4 and 9) or a bolt runs, and the fraction of its
/// material's animation the draw takes from it.
///
/// The phase is `base + (end − base) × x^power` with `base` the block's start held at 0
/// when it is negative, and *x* the progress through the window — or the **seconds since
/// the instance started** when that start is negative, which is how a phase outruns a
/// window (`Effect.dll:0x100104d4`, `0x100105f0`; the bolt's at `0x100029f0`,
/// `0x10002a5f`, whose power is fixed at 1). The draw hands on its **fractional part**
/// (`0x10010817`, `0x10002f96`), so a phase of 9 plays the animation nine times over.
pub fn phase_fraction(start: f32, end: f32, power: f32, x: f32, seconds: f32) -> f32 {
    let base = start.max(0.0);
    let x = if start < 0.0 { seconds } else { x };
    let shaped = if power == 1.0 { x } else { x.max(0.0).powf(power) };
    let v = base + (end - base) * shaped;
    v - v.floor()
}

/// The same for a burst's particle (types 7 and 10, `Effect.dll:0x10001618`–`0x10001664`):
/// **how far the window has run since its group left** -- the progress less the group's
/// spawn, not yet divided by the life at `+28` -- over the block's `+32` when that is 1 or
/// less, and the fractional part of it × `+32` when it is more. A value at 1 or over is held
/// at **0.99**, and a negative `+32` — on 350 of the 1161 type-7 blocks — sends it negative,
/// which the draw clamps to 0, so those particles never leave their material's first key.
pub fn burst_fraction(since: f32, rate: f32) -> f32 {
    let v = if rate <= 1.0 {
        if rate == 0.0 { 0.0 } else { since / rate }
    } else {
        let scaled = since * rate;
        scaled - scaled.floor()
    };
    if v >= 1.0 { 0.99 } else { v.clamp(0.0, 1.0) }
}

/// Where a burst's group `group` of `groups` leaves, as progress through the window
/// (`Effect.dll:0x1000118a`–`0x100011b3`, the load): **(1 − `+28`) × group ÷ groups**. The
/// groups leave evenly from the window's opening, and the last so that its life of `+28`
/// ends inside the window. Nothing is drawn for it: the stagger is the same every time.
pub fn burst_spawn(life: f32, group: u32, groups: u32) -> f32 {
    (1.0 - life) * group as f32 / groups.max(1) as f32
}

/// One of the six lumps a type-10 particle may be (`Effect.dll:0x1000bf30`, the tables the
/// static initialisers from `0x10009c30` fill and the indices at `0x1001e8c0`–`0x1001ea40`).
/// Faces wind as the file gives them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebrisShape {
    pub vertices: &'static [[f32; 3]],
    pub uv: &'static [[f32; 2]],
    pub faces: &'static [[u16; 3]],
    /// A new displacement is drawn every this many vertices, and those between share it
    /// (`0x1000c42e`): so a rod's rings and a plate's pairs move whole.
    pub every: usize,
    /// What a vertex is multiplied by, once displaced (`0x1000c577`), and what the spin's
    /// limit is divided by (`0x1000c229`).
    pub scale: f32,
    /// Whether it turns as it flies (the `+0x7c` its load sets, `0x1000c1b1`).
    pub spins: bool,
    /// The number the draw sets the level against, in place of the settings' own: the level
    /// passes it over while it is the larger (`0x100015eb`–`0x10001612`).
    pub detail: f32,
}

/// A tetrahedron.
const TETRAHEDRON: DebrisShape = DebrisShape {
    vertices: &[[0.0, 0.0, 0.6], [0.5, 0.0, -0.3], [-0.4, 0.3, -0.3], [-0.4, -0.3, -0.3]],
    uv: &[[0.0, 0.0], [1.0, 0.0], [0.5, 0.5], [1.0, 1.0]],
    faces: &[[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
    every: 1,
    scale: 1.0,
    spins: false,
    detail: 0.0,
};
/// An octahedron.
const OCTAHEDRON: DebrisShape = DebrisShape {
    vertices: &[
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ],
    uv: &[[0.0, 0.0], [0.0, 0.0], [1.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.0, 1.0]],
    faces: &[[0, 2, 4], [0, 4, 3], [0, 3, 5], [0, 5, 2], [1, 4, 2], [1, 2, 5], [1, 5, 3], [1, 3, 4]],
    every: 1,
    scale: 1.5,
    spins: true,
    detail: 1.0,
};
/// A cube.
const CUBE: DebrisShape = DebrisShape {
    vertices: &[
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
    ],
    uv: &[[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0]],
    faces: &[
        [0, 1, 2],
        [0, 2, 3],
        [0, 4, 5],
        [0, 5, 1],
        [0, 3, 7],
        [0, 7, 4],
        [6, 2, 1],
        [6, 1, 5],
        [6, 7, 3],
        [6, 3, 2],
        [6, 5, 4],
        [6, 4, 7],
    ],
    every: 1,
    scale: 2.0,
    spins: true,
    detail: 2.0,
};
/// An icosahedron.
const ICOSAHEDRON: DebrisShape = DebrisShape {
    vertices: &[
        [0.0, 0.89, 0.44],
        [0.0, 0.0, 1.0],
        [0.85, 0.27, 0.44],
        [0.52, 0.72, -0.44],
        [-0.52, 0.72, -0.44],
        [-0.85, 0.27, 0.44],
        [-0.52, -0.72, 0.44],
        [0.52, -0.72, 0.44],
        [0.85, -0.27, -0.44],
        [0.0, -0.89, -0.44],
        [0.0, 0.0, -1.0],
        [-0.85, -0.27, -0.44],
    ],
    uv: &[
        [0.0, 0.33],
        [0.5, 0.0],
        [0.2, 0.33],
        [0.1, 0.66],
        [0.9, 0.66],
        [0.8, 0.33],
        [0.6, 0.33],
        [0.4, 0.33],
        [0.3, 0.66],
        [0.5, 0.66],
        [0.5, 1.0],
        [0.7, 0.66],
    ],
    faces: &[
        [1, 2, 0],
        [2, 3, 0],
        [3, 4, 0],
        [4, 5, 0],
        [5, 1, 0],
        [5, 6, 1],
        [6, 7, 1],
        [7, 2, 1],
        [2, 8, 3],
        [2, 7, 8],
        [6, 9, 7],
        [9, 8, 7],
        [8, 10, 3],
        [8, 9, 10],
        [6, 11, 9],
        [11, 10, 9],
        [10, 4, 3],
        [10, 11, 4],
        [6, 5, 11],
        [5, 4, 11],
    ],
    every: 1,
    scale: 3.0,
    spins: true,
    detail: 3.0,
};
/// A three-sided rod, 6 long and 0.4 thick, in four rings.
const ROD: DebrisShape = DebrisShape {
    vertices: &[
        [-0.1, -0.2, 3.0],
        [0.2, 0.0, 3.0],
        [-0.1, 0.2, 3.0],
        [0.2, 0.0, 1.0],
        [-0.1, 0.2, 1.0],
        [-0.1, -0.2, 1.0],
        [0.2, 0.0, -1.0],
        [-0.1, 0.2, -1.0],
        [-0.1, -0.2, -1.0],
        [0.2, 0.0, -3.0],
        [-0.1, 0.2, -3.0],
        [-0.1, -0.2, -3.0],
    ],
    uv: &[
        [0.0, 1.0],
        [0.0, 0.0],
        [1.0, 0.0],
        [0.0, 1.0],
        [1.0, 1.0],
        [1.0, 0.0],
        [1.0, 0.0],
        [0.0, 0.0],
        [1.0, 1.0],
        [1.0, 1.0],
        [0.0, 1.0],
        [0.0, 0.0],
    ],
    faces: &[
        [1, 3, 2],
        [2, 3, 4],
        [2, 4, 0],
        [0, 4, 5],
        [0, 5, 1],
        [1, 5, 3],
        [3, 6, 4],
        [4, 6, 7],
        [4, 7, 5],
        [5, 7, 8],
        [5, 8, 3],
        [3, 8, 6],
        [6, 9, 7],
        [7, 9, 10],
        [7, 10, 8],
        [8, 11, 6],
        [6, 11, 9],
        [8, 10, 11],
        [0, 1, 2],
        [9, 11, 10],
    ],
    every: 3,
    scale: 3.0,
    spins: true,
    detail: 3.0,
};
/// A plate, 2 across and 0.2 thick, eight squares about a middle.
const PLATE: DebrisShape = DebrisShape {
    vertices: &[
        [0.0, 0.0, 0.1],
        [0.0, 0.0, -0.1],
        [1.0, -1.0, 0.1],
        [1.0, -1.0, -0.1],
        [0.0, -1.0, 0.1],
        [0.0, -1.0, -0.1],
        [-1.0, -1.0, 0.1],
        [-1.0, -1.0, -0.1],
        [-1.0, 0.0, 0.1],
        [-1.0, 0.0, -0.1],
        [-1.0, 1.0, 0.1],
        [-1.0, 1.0, -0.1],
        [0.0, 1.0, 0.1],
        [0.0, 1.0, -0.1],
        [1.0, 1.0, 0.1],
        [1.0, 1.0, -0.1],
        [1.0, 0.0, 0.1],
        [1.0, 0.0, -0.1],
    ],
    uv: &[
        [0.5, 0.5],
        [0.5, 0.5],
        [0.0, 0.0],
        [1.0, 1.0],
        [0.0, 0.5],
        [1.0, 0.5],
        [0.0, 1.0],
        [1.0, 0.0],
        [0.5, 1.0],
        [0.5, 0.0],
        [1.0, 1.0],
        [0.0, 0.0],
        [1.0, 0.5],
        [0.0, 0.5],
        [1.0, 0.0],
        [0.0, 1.0],
        [0.5, 0.0],
        [0.5, 1.0],
    ],
    faces: &[
        [0, 4, 2],
        [1, 3, 5],
        [0, 2, 16],
        [1, 5, 7],
        [0, 16, 14],
        [1, 7, 9],
        [0, 14, 12],
        [1, 9, 11],
        [0, 12, 10],
        [1, 11, 13],
        [0, 10, 8],
        [1, 13, 15],
        [0, 8, 6],
        [1, 15, 17],
        [0, 6, 4],
        [1, 17, 3],
        [3, 17, 16],
        [16, 2, 3],
        [17, 15, 14],
        [14, 16, 17],
        [15, 13, 12],
        [12, 14, 15],
        [13, 11, 10],
        [10, 12, 13],
        [11, 9, 8],
        [8, 10, 11],
        [9, 7, 6],
        [6, 8, 9],
        [7, 5, 4],
        [4, 6, 7],
        [5, 3, 2],
        [2, 4, 5],
    ],
    every: 2,
    scale: 3.0,
    spins: true,
    detail: 3.0,
};

/// The block's `+4` that takes the rods and plates; every other value takes the stones
/// (`Effect.dll:0x10001b7a`). 143 of the 160 shipped blocks carry `0x10`, and 17 this.
pub const DEBRIS_SPARS: u32 = 0x20;

/// Which lump a particle is, from the block's `+4` and a uniform in 0..1 (`0x1000bfe8`–
/// `0x1000c18d`): most of a burst is the small tetrahedra, seven in eight of the stones and
/// fifteen in sixteen of the spars, with a larger one the odd time.
pub fn debris_shape(kind: u32, draw: f32) -> DebrisShape {
    if kind == DEBRIS_SPARS {
        return if draw > 1.0 / 16.0 {
            DebrisShape { detail: 1.0, ..TETRAHEDRON }
        } else if draw > 1.0 / 32.0 {
            ROD
        } else {
            PLATE
        };
    }
    if draw > 1.0 / 8.0 {
        TETRAHEDRON
    } else if draw > 1.0 / 64.0 {
        OCTAHEDRON
    } else if draw > 1.0 / 512.0 {
        CUBE
    } else {
        ICOSAHEDRON
    }
}

/// The most a spinning lump turns at one draw, either way: π ÷ 4 over its shape's scale
/// (`Effect.dll:0x1000ce90`, `0x1000c223`–`0x1000c286`). It is drawn once for the particle and
/// kept: the quaternion it makes is the matrix `+0xc0` the draw multiplies in (`0x1000bc49`).
pub const DEBRIS_SPIN: f32 = std::f32::consts::FRAC_PI_4;

/// The levels a lump can be drawn at: its shape's detail number is 0 to 3, and the draw passes a
/// particle over while the instance's level is the larger (`Effect.dll:0x100015eb`–`0x10001612`).
pub const DEBRIS_LEVELS: usize = 4;

/// What a block that names no material draws with where its owner has no materials of its own.
/// Every explosion the engine plays hands its effect the exploding object's own list, so this is
/// left to an owner it does not know.
pub const DEBRIS_ANY_MATERIAL: &str = "NE_Gibs_Stn";

/// Which of `count` materials a block that names none draws every one of its particles with: the
/// load asks its manager's material manager -- the owner's own, interface `0xd`
/// (`Effect.dll:0x10003fbc`) -- how many its list 0 holds (slot `0x28` with 0, `0x10001ad4`),
/// draws a 16-bit `u` from the bursts' generator and takes (u ÷ 65536 − ½) × (count − 1) rounded
/// to the nearest; an index under 0, unsigned past the last, is held to the last
/// (`0x10001ad7`–`0x10001b53`). So the last material is drawn about half the time and the first
/// half of the list shares the rest. `None` with no list at all.
pub fn debris_pick(count: usize, u: u16) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let x = (f64::from(u) / 65536.0 - 0.5) * last as f64;
    let i = x.round_ties_even();
    Some(if i < 0.0 { last } else { (i as usize).min(last) })
}

/// The material a type-10 block's particles draw with: the one it names, or one of its owner's
/// own ([`debris_pick`]) drawn once for the instance.
pub fn debris_material<'a>(e: &'a Emitter, owner: Option<&'a [String]>, u: u16) -> &'a str {
    if !e.resource.member.is_empty() {
        return &e.resource.member;
    }
    owner.and_then(|list| list.get(debris_pick(list.len(), u)?)).map_or(DEBRIS_ANY_MATERIAL, String::as_str)
}

/// A lump's vertices as a particle keeps them: each table vertex plus a displacement of ±half of
/// it on each axis, the same displacement for `every` vertices running, times the shape's scale
/// (`Effect.dll:0x1000c42a`–`0x1000c5ab`).
fn debris_vertices(shape: &DebrisShape, rng: &mut Rng) -> Vec<Vec3> {
    let mut moved = Vec3::ZERO;
    shape
        .vertices
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let v = Vec3::from_array(*v);
            if i % shape.every == 0 {
                moved = Vec3::new(rng.spread(v.x), rng.spread(v.y), rng.spread(v.z));
            }
            (v + moved) * shape.scale
        })
        .collect()
}

/// The world's gravity, which a burst's fall is scaled by: 10.0, `IWorld` slot 4
/// (docs/24, "Gravity").
pub const BURST_GRAVITY: f32 = 10.0;
/// A burst block's fall (`+140`): each group drops by **`+140` × gravity ÷ 2 × s²** in the
/// world's z, *s* the seconds it has been out (`Effect.dll:0x1000120a`–`0x10001220` at the
/// load, `0x10001507`–`0x100015c8` in the draw). It is 0 on 660 of the 1321 shipped bursts,
/// above 0 on every one of the 160 of type 10, the debris, and negative on the smoke that
/// rises.
pub const BURST_FALL_AT: usize = 140;

/// Where `t` is in `e`'s window, 0 to 1, or `None` outside it.
fn progress(e: &Emitter, t: f32) -> Option<f32> {
    let (lo, hi) = e.window()?;
    (lo..=hi).contains(&t).then(|| if hi > lo { (t - lo) / (hi - lo) } else { 1.0 })
}

/// The generator every random draw in `Effect.dll` comes from
/// (`0x10002220`, and inlined at `0x10001ad7`, `0x10002dfc`, `0x10007f9b`, `0x1000bf8d`,
/// `0x1000ec50`, `0x1000fa8e`): a 32-bit state read as two 16-bit halves, stepped
///
/// ```text
/// lo = (lo << 1) ^ hi;   hi = (hi >> 1) ^ lo;   draw = hi
/// ```
///
/// It is linear over GF(2), so its cycle is exact: one transient step, then a period of
/// 1_065_353_089 = 127 x 47 x 178_481, and a state of 0 is a fixed point that only ever
/// draws 0. The module seeds thirteen copies of it from `ngiGetClocks` as it loads, one
/// per translation unit (`0x10002660` and its twelve twins), and every manager, template
/// and instance in the process shares them — so a draw cannot be reproduced from an
/// instance's own state. See `docs/11-effects/`, "The generator".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rng {
    lo: u16,
    hi: u16,
}

impl Rng {
    /// A state from a 32-bit seed, never the zero state the generator cannot leave.
    pub const fn new(seed: u32) -> Rng {
        let seed = if seed == 0 { 1 } else { seed };
        Rng { lo: seed as u16, hi: (seed >> 16) as u16 }
    }

    /// The next draw, 0 to 65535 (`Effect.dll:0x10002220`).
    pub fn next16(&mut self) -> u16 {
        self.lo = (self.lo << 1) ^ self.hi;
        self.hi = (self.hi >> 1) ^ self.lo;
        self.hi
    }

    /// A uniform in 0..1: the draw over 65536, as every caller scales it.
    pub fn unit(&mut self) -> f32 {
        f32::from(self.next16()) / 65536.0
    }

    /// A uniform in +-half of `v`: `draw x v / 65536 - v / 2` (`Effect.dll:0x10002680`).
    pub fn spread(&mut self, v: f32) -> f32 {
        self.unit() * v - v * 0.5
    }
}

/// A seed for one emitter's spawn draws: the game takes them from a state shared by the
/// whole module, which nothing here can follow, so each burst gets its own stream.
fn stream_seed(seed: u32, index: u32) -> u32 {
    seed.wrapping_mul(0x9E37_79B9) ^ index.wrapping_mul(0x85EB_CA6B) | 1
}

/// A seed for an instance's light draws, apart from its own and its streams'.
fn light_seed(seed: u32) -> u32 {
    stream_seed(seed, 0x4c49_4748)
}

/// A seed for its particles' detail numbers, apart from both.
fn detail_seed(seed: u32) -> u32 {
    stream_seed(seed, 0x4c4f_4421)
}

/// The most particles one burst draws: a guard against a malformed block, since the
/// shipped bursts are 3 to 60.
pub const BURST_CAP: u32 = 1024;

/// A stream's shortest interval, so an interval of 0 cannot emit without end.
const SHORTEST_INTERVAL: f32 = 1e-4;

/// The game's clock as an effect manager keeps it, `ms` into the play on a machine that had been on
/// for `uptime_ms`: `timeGetTime`'s whole milliseconds, which count from the machine's start, put into
/// a **single** (`Effect.dll:0x10003d68`–`0x10003d6e`). A single holds every whole number to 2^24, 4.66
/// hours of them, and from there on steps by 2 ms, from 9.3 h by 4, from 18.6 h by 8, from 37.3 h by 16.
fn manager_clock(uptime_ms: f64, ms: f64) -> f32 {
    (uptime_ms + ms.floor()) as f32
}

impl Instance {
    /// Start `effect` on `frame` (action 10): start now, end after its duration, in
    /// `mode` or its header's own.
    pub fn new(
        effect: Rc<Effect>,
        frame: Frame,
        size: f32,
        now_ms: f64,
        mode: Option<u32>,
        seed: u32,
    ) -> Self {
        let scale = size * effect.header.scale[0];
        let on = effect.header.flags & FX_START_OFF == 0;
        let end_ms = now_ms + f64::from(effect.header.duration) * 1000.0;
        let mode = mode.unwrap_or(effect.header.mode);
        let streams = (effect.emitters.iter().enumerate())
            .filter(|(_, e)| e.kind == 8)
            .map(|(emitter, _)| Stream { emitter, last: 0.0, at: None, interval: 0.0, ring: VecDeque::new() })
            .collect();
        let bursts = (effect.emitters.iter().enumerate())
            // A type-7 burst keeps clocks to fall by and where it stood to lie along its travel,
            // and a type-10's clocks to fall and turn by.
            .filter(|(_, e)| e.kind == 10 || (e.kind == 7 && (e.f(BURST_FALL_AT) != 0.0 || burst_streaks(e))))
            .map(|(emitter, e)| {
                let groups = word(e, 36).min(BURST_CAP) as usize;
                Burst {
                    emitter,
                    out: vec![0.0; groups],
                    drawn: vec![[0; DEBRIS_LEVELS]; groups],
                    stood: vec![[None; 2]; if burst_streaks(e) { groups } else { 0 }],
                }
            })
            .collect();
        Self {
            effect,
            frame,
            scale,
            start_ms: now_ms,
            end_ms,
            mode,
            value: 0.0,
            speed: 0.0,
            spin: 0.0,
            life: 1.0,
            start_point: frame.origin,
            owner_materials: None,
            seed,
            rng: Rng::new(seed),
            jitter: 0.0,
            arm: Arm::default(),
            detail_rng: Rng::new(detail_seed(seed)),
            light_rng: Rng::new(light_seed(seed)),
            light_jitter: Vec::new(),
            drawn: std::cell::Cell::new(true),
            deadline_ms: f64::NEG_INFINITY,
            passed_ms: None,
            id: 0,
            on,
            hidden: false,
            by_day: false,
            back_to_own: false,
            silent: false,
            heard_t: 0.0,
            looping: Vec::new(),
            sounding: Vec::new(),
            streams,
            bursts,
            updated: None,
            step: 0.0,
        }
    }

    /// Mode 1's progress, (now − start) ÷ (end − start); a duration of 0 is through at once.
    fn linear(&self, now_ms: f64) -> f32 {
        if self.end_ms <= self.start_ms {
            1.0
        } else {
            ((now_ms - self.start_ms) / (self.end_ms - self.start_ms)) as f32
        }
    }

    /// The emitters' clock: seconds since the instance started (`0x1000846c`).
    fn seconds(&self, now_ms: f64) -> f32 {
        ((now_ms - self.start_ms) / 1000.0) as f32
    }

    /// Effect time *t* (`Effect.dll:0x10005c60`).
    pub fn t(&self, now_ms: f64) -> f32 {
        // A lamp held by the hour answers 0 before its mode is looked at (`0x10005c7d`–`0x10005ca3`).
        let held = if self.by_day { FX_HELD_BY_DAY } else { FX_HELD_BY_NIGHT };
        if self.effect.header.flags & held != 0 {
            return 0.0;
        }
        let linear = self.linear(now_ms);
        let mut t = match self.mode {
            TIME_ONCE => linear,
            TIME_LOOP => linear - linear.floor(),
            TIME_REVERSE => 1.0 - linear,
            // Modes 6–8 are the speed on one axis and 10–12 the spin on one; both are
            // taken whole here, and no shipped effect is in any of the six.
            TIME_SPEED..=8 => self.speed,
            TIME_SPIN..=12 => self.spin,
            TIME_POINT_INVERSE => 1.0 - self.value,
            TIME_LIFE_INVERSE => 1.0 - self.life,
            TIME_MOTION => self.speed.max(self.spin),
            _ => self.value,
        };
        if self.effect.header.flags & FX_TIMES_LINEAR != 0 {
            t *= linear;
        }
        if self.effect.header.flags & FX_PING_PONG != 0 {
            t = if t < 0.5 { 2.0 * t } else { 2.0 * (1.0 - t) };
        }
        // Flag 1 moves t by a uniform in ± half of the header's +0xc and then clamps
        // (`Effect.dll:0x1000830e`).
        (t + self.jitter).clamp(0.0, 1.0)
    }

    /// Whether the header asks for the manager's target point every tick (flag 0x1000).
    pub fn takes_target_point(&self) -> bool {
        self.effect.header.flags & FX_TARGET_POINT != 0
    }

    /// Whether its header lets go of a node in this state (`Effect.dll:0x100061ba`–`0x100061f1`):
    /// `gone` is the node's flags word holding 1, hidden, or 4, flying (`IAnimation` slot 7), and
    /// `damaged` its value, slot 16, not 0. Header flag `0x10` keeps the effect on either, and
    /// `0x8000` on a damaged one. *Measured*: 466 of the 923 carry the first, the explosions and
    /// the rounds' own among them, and 5 the second; a lamp, a screen, a spark, a jet and a hum
    /// carry neither.
    pub fn point_lost(&self, gone: bool, damaged: bool) -> bool {
        let flags = self.effect.header.flags;
        flags & FX_KEEP_WHEN_HIDDEN == 0 && (gone || (damaged && flags & FX_KEEP_WHEN_DAMAGED == 0))
    }

    /// Flag 2: an instance deletes itself once *t* ≥ 1 (`0x100062a6`).
    pub fn finished(&self, now_ms: f64) -> bool {
        self.effect.header.flags & FX_DELETE_AT_END != 0 && self.t(now_ms) >= 1.0
    }

    /// Where the instance tests its view from the camera, if it asks: an emitter with bit
    /// 8 or header flag 0x400 does (`0x10007984`), at header +0x24 carried into the world
    /// through its frame (`0x10007eb5`).
    pub fn test_point(&self) -> Option<Vec3> {
        let asks = self.effect.header.flags & FX_HIDE_OCCLUDED != 0
            || self.effect.emitters.iter().any(|e| e.word & EMITTER_FLAG != 0);
        asks.then(|| self.frame.point(Vec3::from_array(self.effect.header.point) * self.scale))
    }

    /// An update at `now_ms`, once the owner has placed the frame.
    ///
    /// **A stream** (`Effect.dll:0x100115c0`) keeps the stamp of its last emission, and 0 is
    /// that stamp unset:
    ///
    /// - *t* outside its window and no particle live: the stamp goes back to 0 (`0x10011655`);
    /// - the stamp at 0: it becomes now, and **nothing leaves** (`0x10011668`–`0x100116bf`). So
    ///   the first particle leaves on the first update more than an interval after the first
    ///   one inside the window, and an update whose clock is exactly 0 -- the one an instance
    ///   gets in the millisecond it started -- leaves the stamp unset for the next;
    /// - the stamp ahead of now, as a start that moved the clock back leaves it: it becomes now
    ///   (`0x100116cc`);
    /// - then, while the stamp plus the interval is before now, the ring steps on and the stamp
    ///   moves on by an interval (`0x10011a6c`, `0x10011bf5`, `0x10011c72`, `0x1001201c`). The
    ///   test's interval is lerp(+24, +28) by the **progress through the window**, held to
    ///   0..1, and the step's by the effect's *t* itself. The slot stepped to takes a particle
    ///   while *t* is inside the window and is left empty outside it (`0x10011cde`), which is
    ///   how the particles already out live their turn of the ring after the window shuts.
    ///
    /// A particle's way is taken from the stamped place, which then steps an interval along it
    /// ([`Stream`]), and it leaves from where that puts it.
    ///
    /// **One pass is one way.** The way is worked out before the loop, on the pass's own clock, and
    /// every particle due by then leaves along it (`0x10011a88`–`0x10011b62`, the loop's head
    /// `0x10011bf5`). So how late on its interval a particle leaves, and with it what a still
    /// effect's do, hangs on how often the game draws, a pass being a drawn frame, and on how
    /// long the machine has been on, which sets the clock's step ([`Self::update_after`]).
    ///
    /// **A burst's** groups count the seconds they have been out, for their fall
    /// ([`BURST_FALL_AT`]), but the update does not step them: it keeps its step for the draw,
    /// which adds it to each group's clock as it draws the group (`0x10001525`,
    /// [`Self::drawn_at`]).
    pub fn update(&mut self, now_ms: f64) {
        self.update_after(0.0, now_ms);
    }

    /// [`Self::update`] on a machine that had been on for `uptime_ms`, whole milliseconds, as the play
    /// began. The game clock counts from there and its manager keeps it as a single
    /// ([`manager_clock`]), and the streams' stamps are taken off it (docs/11, "The clock is the
    /// machine's uptime, in a single"): after a day it goes by 16 ms and now and then 24 at sixty
    /// passes a second, so a pass falls on the very step a particle is due on far oftener.
    ///
    /// STAND-IN: docs/11-effects/evidence/running.md#the-clock-is-the-machines-uptime-in-a-single
    /// -- the game reads *t*, the ages and the draw off the same single, so everything an effect moves
    /// hops with it; here those go on the play's own clock, and only a stream's stamps are on this one.
    pub fn update_after(&mut self, uptime_ms: f64, now_ms: f64) {
        if !self.on || self.hidden {
            return;
        }
        // Action 11's restart (`0x10008134`): start and end are set again and the mode goes back
        // to the header's. The end is the one the last start set, and a looping mode never moves
        // it, so an instance past its first run goes back at the next update, mid-sweep.
        if self.back_to_own && self.end_ms <= now_ms {
            self.back_to_own = false;
            self.start_ms = now_ms;
            self.end_ms = now_ms + f64::from(self.effect.header.duration) * 1000.0;
            self.mode = self.effect.header.mode;
        }
        // The jitters are the update's, and are drawn only when the manager's gate lets it
        // through (`Effect.dll:0x1000817a`–`0x100081bc`): on every pass while the effect is
        // drawn, every 100 ms while it is not ([`Self::through_gate`]).
        let open = self.through_gate(now_ms);
        // Header flag 1's jitter on *t* (`Effect.dll:0x1000830e`): 58 of the 923 effects carry
        // it, and its spread is 0.05 to 0.4 on 56 of them -- the burning and smoking family and
        // the beacons, `SignLight`, `PointerLight` and `HelperLight`.
        if open && self.effect.header.flags & FX_JITTER != 0 {
            let spread = self.effect.header.jitter;
            self.jitter = self.rng.spread(spread);
        }
        let t = self.t(now_ms);
        if open {
            self.draw_light_jitter(t);
        }
        let seconds = self.seconds(now_ms);
        let origin = self.frame.origin;
        let (then, from) = self.updated.unwrap_or((seconds, origin));
        // The two clocks' difference as a single, times 0.001 as one (`0x1000846c`–`0x10008491`).
        let clock = |ms: f64| manager_clock(uptime_ms, ms);
        let passed = (clock(now_ms) - clock(self.start_ms)).max(0.0) * 0.001;
        for stream in &mut self.streams {
            // The streams and bursts are made with the instance from its effect's list; an
            // effect swapped for one with fewer emitters leaves what it does not hold alone.
            let Some(e) = self.effect.emitters.get(stream.emitter) else { continue };
            let inside = progress(e, t).is_some();
            if !inside && stream.ring.iter().all(Option::is_none) {
                stream.ring.clear();
                stream.last = 0.0;
                stream.at = None;
                continue;
            }
            if stream.last == 0.0 {
                stream.last = passed;
                stream.at = Some(origin);
                continue;
            }
            let mut at = stream.at.unwrap_or(from);
            stream.last = stream.last.min(passed);
            let ring = word(e, 36).max(1);
            let (low, high) = e.window().unwrap_or((0.0, 1.0));
            let through = if high > low { ((t - low) / (high - low)).clamp(0.0, 1.0) } else { 1.0 };
            let (base, change) = (e.f(24), e.f(28) - e.f(24));
            let interval = (base + change * through).max(SHORTEST_INTERVAL);
            let step = (base + change * t).max(SHORTEST_INTERVAL);
            stream.interval = interval;
            let mut emitted = 0;
            let due = |last: f32| last + interval < passed;
            // One way for every particle the pass sends off.
            let way = (origin - at) / (passed - stream.last);
            let moved = if way.length_squared() != 0.0 { way } else { self.frame.axes[0] * self.scale };
            while emitted < ring && due(stream.last) {
                at += moved * interval;
                stream.last += step;
                let born = stream.last;
                let particle = inside.then(|| {
                    let frame = Frame::stream_particle(at, moved, self.frame.axes);
                    let detail = detail_number(&mut self.detail_rng, self.effect.header.gate);
                    let drawn = self.rng.unit();
                    let jittered = |rng: &mut Rng, high: usize| {
                        let (end, spread) = (e.triple(high), e.triple(high + 12));
                        let z = end[2] + rng.spread(spread[2]);
                        let y = end[1] + rng.spread(spread[1]);
                        let x = end[0] + rng.spread(spread[0]);
                        [x, y, z]
                    };
                    let high = jittered(&mut self.rng, 100);
                    let size_high = jittered(&mut self.rng, 148);
                    Particle { born, frame, drawn, detail, high, size_high }
                });
                stream.ring.push_back(particle);
                if stream.ring.len() > ring as usize {
                    stream.ring.pop_front();
                }
                emitted += 1;
            }
            if due(stream.last) {
                // A whole ring behind: the rest would be overwritten before they showed.
                stream.last = passed;
                at = origin;
            }
            stream.at = Some(at);
        }
        self.step += (seconds - then).max(0.0);
        self.updated = Some((seconds, origin));
    }

    /// The instance has been drawn at each of `levels` since the last time this was asked: by
    /// the scene's camera, and by the water's mirror before it where the mirror draws it too.
    ///
    /// The game steps a burst group's fall clock **in the draw**: the type-7 and type-10
    /// emitter's draw (slot 3, `Effect.dll:0x10001300`) adds the step its last update kept to
    /// the clock of every group out and, a type-7's, not past an age of 1 (`0x1000137c`–
    /// `0x10001392`, `0x10001525`), where the block falls at all (`0x100014c0`); and a lump
    /// turns by its own small angle at each call of its slot 0 (`0x1000bc24`–`0x1000bc49`),
    /// which that draw makes for every particle the level lets through (`0x100015eb`–
    /// `0x10001612`, `0x100016a4`). The instance's draw reaches the emitters only for an
    /// instance whose sphere is inside the drawing camera's six planes and whose level is
    /// under 8 (`0x10007e0a`–`0x10007e7b`, `0x100080e9`–`0x100080f8`), which the caller decides:
    /// so a burst out of view stands still in its fall and its lumps stop turning, and one the
    /// mirror draws as well falls and turns twice in the frame. Where the game updates a drawn
    /// effect once a frame, this adds the updates' steps since the last frame's draw, once a
    /// level, and an instance not drawn drops them, as the game's next update replaces its
    /// step.
    ///
    /// It is the draw, too, that leaves with each particle where it stood (`0x100098fc`), which
    /// the next draw of a burst whose particles lie along their travel points them away from
    /// ([`through_travel`]).
    pub fn drawn_at(&mut self, now_ms: f64, levels: &[u32]) {
        let step = std::mem::take(&mut self.step);
        if levels.is_empty() || !self.on || self.hidden {
            return;
        }
        let t = self.t(now_ms);
        let at = self.seconds(now_ms);
        let emitters = &self.effect.emitters;
        for burst in &mut self.bursts {
            let Some(e) = emitters.get(burst.emitter) else { continue };
            let Some(p) = progress(e, t) else { continue };
            let (groups, life) = (burst.out.len() as u32, e.f(28));
            burst.drawn.resize(burst.out.len(), [0; DEBRIS_LEVELS]);
            burst.stood.resize(if burst_streaks(e) { burst.out.len() } else { 0 }, [None; 2]);
            for (group, (out, drawn)) in burst.out.iter_mut().zip(&mut burst.drawn).enumerate() {
                let age = (p - burst_spawn(life, group as u32, groups)) / life;
                let out_now = age >= 0.0 && (e.kind != 7 || age <= 1.0);
                if !out_now {
                    continue;
                }
                for &level in levels {
                    *out += step;
                    if let Some(n) = drawn.get_mut(level as usize) {
                        *n += 1;
                    }
                }
                if let Some([last, before]) = burst.stood.get_mut(group) {
                    if last.is_some_and(|last| last.at != at) {
                        *before = *last;
                    }
                    *last = Some(Stood { at, frame: self.frame, age, out: *out });
                }
            }
        }
    }

    /// The instance's draw has reached it: with a pass argument, or with its level under 8
    /// (`Effect.dll:0x10007de5`, `0x10007e8e`). It sets the instance's flag `0x40`, which the
    /// next update takes as a deadline [`DRAWN_GRACE_MS`] on, so **an effect drawn on every
    /// pass updates on every pass** (docs/11, "Who hands a manager its time"). A draw that a
    /// header's `0x800` turns away without the pass sets nothing (`0x10007d44`).
    ///
    /// STAND-IN: docs/11-effects/evidence/running.md#who-hands-a-manager-its-time -- the game's
    /// draw sets the flag too where it is handed no pass but the eye stands inside its sounds'
    /// sphere, each playing sound's place out to its far distance (`0x10007dd0`–`0x10007de5`,
    /// written at `Effect.dll:0x1001314a`–`0x10013157`); the caller here asks only the pass and
    /// the level.
    pub fn mark_drawn(&self) {
        self.drawn.set(true);
    }

    /// Whether the manager's gate lets an update through at `now_ms` (`Effect.dll:0x1000817a`–
    /// `0x100081d5`): flag `0x40` set puts a deadline 50 ms on and is cleared; the update goes
    /// through before that deadline, or once 100 ms have passed since the last one that did,
    /// which it then stands in for.
    ///
    /// The game's manager has a gate of its own in front, the same 100 ms or 50 ms after its own
    /// draw (`0x10003e41`–`0x10003e6b`); a manager whose owner is drawn at all passes every
    /// tick, and one that is not lets its instances through only once **more** than 100 ms
    /// have passed, which this does not keep.
    fn through_gate(&mut self, now_ms: f64) -> bool {
        if self.drawn.replace(false) {
            self.deadline_ms = now_ms + DRAWN_GRACE_MS;
        }
        let open = now_ms < self.deadline_ms
            || self.passed_ms.is_none_or(|then| now_ms - then >= UPDATE_INTERVAL_MS);
        if open {
            self.passed_ms = Some(now_ms);
        }
        open
    }

    /// A light emitter's update draws its jitter anew (`Effect.dll:0x1000f6e0`): while the
    /// light is on -- *t* inside its window, the manager's record active (`0x1000f75a`) -- it
    /// takes **five draws**, one for each channel of the colour and one for the range, each a
    /// uniform in ± half of its spread, in the order alpha, blue, green, red, range
    /// (`0x1000f8c7`, `0x1000f90a`, `0x1000f94d`, `0x1000f99f`, `0x1000fa8e`). The draws are
    /// taken whether the spread is 0 or not, and a light that is off takes none.
    ///
    /// The update runs when the manager's gate lets the instance through
    /// ([`Self::through_gate`]): on every pass while the effect is drawn, and once 100 ms have
    /// passed since its last while it is not. This engine runs every other part of the update
    /// on every tick (`parkan-world`'s `Fx::tick`), so the jitters ask the gate themselves --
    /// the lights' five and header flag 1's on *t* -- and a light holds what it drew until the
    /// gate next opens. A pass here is a tick, 1/60 s; the game's is a drawn frame, which
    /// nothing caps.
    ///
    /// STAND-IN: docs/11-effects/evidence/particles.md#the-generator -- the game draws the
    /// alpha, blue, green and range from the light emitters' module-wide state `0x10024c80`
    /// and the red through the wrapper `0x10002680`, whose state `0x10023688` the bursts'
    /// spawns share; here all five come from the instance's own state for its lights.
    fn draw_light_jitter(&mut self, t: f32) {
        let lights = self.effect.emitters.iter().filter(|e| e.kind == EMITTER_LIGHT);
        self.light_jitter.resize(lights.clone().count(), LightJitter::default());
        for (e, jitter) in lights.zip(&mut self.light_jitter) {
            if progress(e, t).is_none() {
                continue;
            }
            let spread = |at: usize| e.f(LIGHT_COLOUR_JITTER_AT + at * 4);
            let _alpha = self.light_rng.spread(spread(3));
            let blue = self.light_rng.spread(spread(2));
            let green = self.light_rng.spread(spread(1));
            let red = self.light_rng.spread(spread(0));
            let range = self.light_rng.spread(e.f(LIGHT_RANGE_JITTER_AT));
            *jitter = LightJitter { colour: Vec3::new(red, green, blue), range };
        }
    }

    /// What the sound emitters ask for at `now_ms` (`Effect.dll:0x10012eb0`). A one-shot
    /// takes a *t* of exactly 1 as 0 (`0x10012f2d`) and plays when the previous time is
    /// at or below both that *t* and its trigger +8, and the trigger is below *t*; the
    /// taken *t* becomes the previous time. A loop plays while low +8 ≤ *t* ≤ high +12 and
    /// stops outside (`0x10012fca`, `0x10013008`). Every sound started and not stopped is
    /// then told where it is now (`0x1001300b`).
    pub fn cues(&mut self, now_ms: f64) -> Vec<Cue> {
        if !self.on || self.hidden || self.silent {
            return Vec::new();
        }
        let t = self.t(now_ms);
        let taken = if t == 1.0 { 0.0 } else { t };
        let before = self.heard_t;
        self.heard_t = taken;
        let mut out = Vec::new();
        for (i, e) in self.effect.emitters.iter().enumerate() {
            if e.kind != EMITTER_SOUND || e.resource.member.is_empty() {
                continue;
            }
            let position = self.sound_position(e, t);
            let cue = |kind| Cue {
                sound: e.resource.member.clone(),
                position,
                near: e.f(64),
                far: e.f(68),
                key: (self.id, i),
                kind,
            };
            if SOUND_LOOPS.contains(&word(e, SOUND_MODE_AT)) {
                let playing = self.looping.contains(&i);
                // A looping mode's *t* comes round to 0 at the end of every period, below a
                // window that starts at 0.001, so a loop over the whole of *t* falls outside
                // it for one update each period and is stopped and started again. The game's
                // manager updates on wall time and lands in that millisecond about once in a
                // thousand updates; this one steps an exact 1/60 s from 0 and lands there at
                // every wrap, which restarted Mission 03's four building ambiences once a
                // second. The wrap itself is not taken as leaving the window.
                let wrapped = self.mode == TIME_LOOP && playing && t < e.f(8) && e.f(12) >= 1.0;
                let inside = (e.f(8) <= t && t <= e.f(12)) || wrapped;
                if inside && !playing {
                    self.looping.push(i);
                    out.push(cue(CueKind::Loop));
                } else if !inside && playing {
                    self.looping.retain(|&l| l != i);
                    out.push(cue(CueKind::Stop));
                }
            } else if before <= taken && before <= e.f(8) && e.f(8) < taken {
                if !self.sounding.contains(&i) {
                    self.sounding.push(i);
                }
                out.push(cue(CueKind::Once));
            }
        }
        for &i in self.looping.iter().chain(&self.sounding) {
            let Some(e) = self.effect.emitters.get(i) else { continue };
            out.push(Cue {
                sound: String::new(),
                position: self.sound_position(e, t),
                near: e.f(64),
                far: e.f(68),
                key: (self.id, i),
                kind: CueKind::Move,
            });
        }
        out
    }

    /// Where sound block `e` stands at effect time `t`: its place lerped from +16 to +28 by
    /// `t`'s progress through its window, (t − low) ÷ (high − low) and not held to it, and
    /// carried into the world through the instance's frame (`Effect.dll:0x10013023`–
    /// `0x100130d7`, `g_FastProc`'s `+0x18` on the context's matrix). A window whose two ends
    /// agree takes the low end; no shipped block is moved by that, the two places agreeing on
    /// all 517 ([`SOUND_POSITION_AT`]).
    fn sound_position(&self, e: &Emitter, t: f32) -> Vec3 {
        let (lo, hi) = (e.f(8), e.f(12));
        let p = if hi != lo { (t - lo) / (hi - lo) } else { 0.0 };
        let local = Vec3::from_array(e.triple(SOUND_POSITION_AT.0))
            .lerp(Vec3::from_array(e.triple(SOUND_POSITION_AT.1)), p);
        self.frame.point(local * self.scale)
    }

    /// The sounds started so far are no longer playing, and no stop is owed for them: a loop
    /// inside its window starts again at the next cues.
    pub fn sound_anew(&mut self) {
        self.looping.clear();
        self.sounding.clear();
    }

    /// Stops for the loops still playing, as the instance goes (slot 5, `0x10013170`).
    pub fn silence(&mut self) -> Vec<Cue> {
        let effect = self.effect.clone();
        std::mem::take(&mut self.looping)
            .into_iter()
            .map(|i| Cue {
                sound: effect.emitters.get(i).map(|e| e.resource.member.clone()).unwrap_or_default(),
                position: self.frame.origin,
                near: 0.0,
                far: 0.0,
                key: (self.id, i),
                kind: CueKind::Stop,
            })
            .collect()
    }

    /// What the instance draws at `now_ms`; `in_view` is whether its tested point
    /// (`test_point`) is in view from the camera. While it is hidden flag 0x400 draws
    /// nothing (`0x10008016`); while it is in view an emitter with bit 8 draws over the
    /// scene (`0x10009930`), and nothing else does.
    pub fn sprites(&self, now_ms: f64, in_view: bool, out: &mut Vec<Sprite>) {
        self.sprites_from(now_ms, None, in_view, out);
    }

    /// The point lights this instance's type-1 emitters drive at `now_ms`: each inside its
    /// window, its position, colour and range lerped by the progress through it, the position
    /// in the effect's frame and the range times the instance's scale (docs/11, "Type 1 is a
    /// light"), with what its last update drew added to the colour and the range.
    ///
    /// The range, its jitter added, is multiplied by the length of the light's own direction
    /// (+40 → +52) put through the instance's matrix, its 3 × 3 part (`Effect.dll:0x1000f884`,
    /// `0x1000f891`, `0x1000fb13`): the frame stretched by the instance's size times the
    /// header's scale (slot 0x20, `0x100047d0`), so an explosion's light grows with the
    /// explosion. A range that is then not above 0 becomes 0.01 (`0x1000fb7b`). The colour is
    /// handed on as it comes out, not held to any bound (`Terrain.dll:0x10080040`).
    pub fn lights(&self, now_ms: f64, out: &mut Vec<PointLight>) {
        if !self.on || self.hidden {
            return;
        }
        let t = self.t(now_ms);
        let lights = self.effect.emitters.iter().filter(|e| e.kind == EMITTER_LIGHT);
        for (k, e) in lights.enumerate() {
            let Some(p) = progress(e, t) else { continue };
            let kind =
                u32::from_le_bytes(e.body[LIGHT_KIND_AT..LIGHT_KIND_AT + 4].try_into().unwrap_or([0; 4]));
            let Some(flags) = point_light_flags(kind) else { continue };
            let jitter = self.light_jitter.get(k).copied().unwrap_or_default();
            let lerp = |a: f32, b: f32| a + (b - a) * p;
            let local = Vec3::from_array(e.triple(LIGHT_POSITION_AT.0))
                .lerp(Vec3::from_array(e.triple(LIGHT_POSITION_AT.1)), p);
            let colour = Vec3::from_array(e.triple(LIGHT_COLOUR_AT.0))
                .lerp(Vec3::from_array(e.triple(LIGHT_COLOUR_AT.1)), p)
                + jitter.colour;
            let direction = Vec3::from_array(e.triple(LIGHT_DIRECTION_AT.0))
                .lerp(Vec3::from_array(e.triple(LIGHT_DIRECTION_AT.1)), p);
            let [x, y, z] = self.frame.axes;
            let factor = (x * direction.x + y * direction.y + z * direction.z).length() * self.scale;
            let range = (lerp(e.f(LIGHT_RANGE_AT.0), e.f(LIGHT_RANGE_AT.1)) + jitter.range) * factor;
            let range = if range > 0.0 { range } else { LIGHT_LEAST_RANGE };
            out.push(PointLight {
                position: self.frame.point(local * self.scale),
                colour,
                range,
                flags,
                attenuation: e.triple(LIGHT_ATTENUATION_AT),
            });
        }
    }

    /// [`Self::sprites`] seen from `eye`, which a type-4 sprite sizes itself by, at level 0.
    pub fn sprites_from(&self, now_ms: f64, eye: Option<Vec3>, in_view: bool, out: &mut Vec<Sprite>) {
        self.sprites_at(now_ms, eye, in_view, 0, out);
    }

    /// The sphere the level is asked with: the one about the instance's drawing emitters,
    /// each inside its window answering its own and the answers merged two at a time
    /// (`Effect.dll:0x10008662`–`0x100087aa`; the sounds' are merged apart). None where no
    /// emitter answers one with a radius, and such an instance is not drawn (`0x10007df3`).
    ///
    /// An emitter's own is about the instance's origin, its radius from its block's numbers
    /// as they stand, the jitters in whole; and once they are merged the instance multiplies
    /// the radius by **the length of the longest of its matrix's three axes**
    /// (`0x100087d8`–`0x100088a5`): the frame's axis times the instance's scale.
    ///
    /// - a sprite (3, 4, 9): the longer of the size's two ends as vectors, plus the largest
    ///   component of the position's two ends (`0x10010515`–`0x100105d8`);
    /// - a burst (7, 10): the longer of the position's two ends, plus the largest size
    ///   component of either end, plus the largest size jitter, plus the position jitter's
    ///   length (`0x10001068`–`0x10001178`), about the origin less its fall;
    /// - a stream (8): the same sum (`0x10011434`–`0x10011576`) about the middle of where its
    ///   oldest particle left and where it is now;
    /// - a bolt (5): half its length about its middle (`0x10002b91`–`0x10002bc0`).
    ///
    /// A stream on the move adds a quarter of the way it has come: half the distance from its
    /// middle to where it is now (`0x1001198b`–`0x10011a2d`). A light answers nothing: neither
    /// its load nor its update writes the sphere the emitter's constructor zeroed
    /// (`0x1000f4b0`, `0x1000f6e0`), and a radius of 0 is passed over (`0x10008676`).
    ///
    /// The shade's six planes, which the game tests an instance's sphere against too
    /// (`0x10007e2f`), are left to the renderer, which clips what is past them.
    pub fn sphere(&self, now_ms: f64) -> Option<(Vec3, f32)> {
        if !self.on || self.hidden {
            return None;
        }
        let t = self.t(now_ms);
        let origin = self.frame.origin;
        let largest = |v: [f32; 3]| v[0].max(v[1]).max(v[2]);
        let length = |v: [f32; 3]| Vec3::from_array(v).length();
        let particles = |e: &Emitter, at: usize| {
            length(e.triple(at)).max(length(e.triple(at + 12)))
                + largest(e.triple(at + 48)).max(largest(e.triple(at + 60)))
                + largest(e.triple(at + 72))
                + length(e.triple(at + 24))
        };
        let mut all: Option<(Vec3, f32)> = None;
        for (i, e) in self.effect.emitters.iter().enumerate() {
            let inside = progress(e, t).is_some();
            let own = match e.kind {
                3 | 4 | 9 if inside => {
                    let size = length(e.triple(100)).max(length(e.triple(112)));
                    Some((origin, size + largest(e.triple(40)).max(largest(e.triple(52)))))
                }
                7 | 10 if inside => {
                    let out = self.bursts.iter().find(|b| b.emitter == i);
                    let out = out.map_or(0.0, |b| b.out.iter().copied().fold(0.0, f32::max));
                    let fall = e.f(BURST_FALL_AT) * BURST_GRAVITY * 0.5 * out * out;
                    Some((origin - Vec3::Z * fall, particles(e, 44)))
                }
                8 => self.streams.iter().find(|s| s.emitter == i).filter(|s| s.last != 0.0).map(|s| {
                    let left = s.ring.iter().flatten().next().map_or(origin, |q| q.frame.origin);
                    ((left + origin) * 0.5, (origin - left).length() * 0.25 + particles(e, 88))
                }),
                5 if inside => {
                    let line = origin - self.start_point;
                    Some((self.start_point + line * 0.5, line.length() * 0.5))
                }
                _ => None,
            };
            if let Some(own) = own.filter(|own| own.1 > 0.0) {
                all = Some(all.map_or(own, |all| merged(all, own)));
            }
        }
        let longest = self.frame.axes.iter().map(|a| a.length()).fold(0.0, f32::max) * self.scale;
        all.map(|(centre, radius)| (centre, radius * longest))
    }

    /// The instance's level as the manager's draw asks it of the shade, each time it draws
    /// (`Effect.dll:0x10007e6d`): from how large its sphere stands in `lens` seen from `eye`,
    /// on its owner's arm ([`level`]). [`LEVEL_HIDDEN`] where it has no sphere.
    pub fn level(&self, now_ms: f64, eye: Vec3, lens: Lens) -> u32 {
        self.sphere(now_ms).map_or(LEVEL_HIDDEN, |sphere| level(self.arm, seen_size(lens, eye, sphere)))
    }

    /// [`Self::sprites_from`] at `level`, the instance's own ([`Self::level`]). At
    /// [`LEVEL_HIDDEN`] or over nothing is drawn; a burst's and a stream's particle is passed
    /// over while the level is more than its detail number; and a type-9 dome takes its
    /// detail from it and is not drawn over 3.
    pub fn sprites_at(
        &self,
        now_ms: f64,
        eye: Option<Vec3>,
        in_view: bool,
        level: u32,
        out: &mut Vec<Sprite>,
    ) {
        if !self.on
            || self.hidden
            || level >= LEVEL_HIDDEN
            || (self.effect.header.flags & FX_HIDE_OCCLUDED != 0 && !in_view)
        {
            return;
        }
        let t = self.t(now_ms);
        let seconds = self.seconds(now_ms);
        for (i, e) in self.effect.emitters.iter().enumerate() {
            // Type 1 is a light in its owner's light manager and type 2 a sound: neither is a
            // sprite.
            if e.kind == EMITTER_LIGHT
                || e.kind == EMITTER_SOUND
                || (e.resource.member.is_empty() && e.kind != 10)
            {
                continue;
            }
            let first = out.len();
            let age_ms = seconds * 1000.0;
            if e.kind == 8 {
                // A stream draws the particles it has out whether or not *t* is still inside
                // its window (`Effect.dll:0x1001203e`): the window only stops it making more.
                self.stream(i, e, seconds, level, eye, out);
            } else {
                let Some(p) = progress(e, t) else { continue };
                match e.kind {
                    3 | 9 => self.sprite(e, p, eye, age_ms, seconds, level, out),
                    4 => self.sprite(e, self.flare(e, p, eye), eye, age_ms, seconds, level, out),
                    5 => self.bolt(e, p, age_ms, seconds, out),
                    7 => self.burst(e, i, p, seconds, level, eye, out),
                    10 => self.debris(e, i, p, level, out),
                    _ => {}
                }
            }
            // A beacon's own emitters carry no bit 8, so its glow is depth-tested like any
            // other sprite: the pass argument its flag 0x800 waits for decides whether the
            // effect draws at all, never its depth state
            // ([11](../../../docs/11-effects.md#a-beacon-lights-glow--read-and-measured)).
            let overlay = in_view && e.word & EMITTER_FLAG != 0;
            let unfogged = self.effect.header.flags & FX_NO_FOG != 0;
            for s in &mut out[first..] {
                s.overlay = overlay;
                s.unfogged = unfogged;
            }
            // A fade value of 0 draws nothing (`Terrain.dll:0x1002887e`).
            let mut k = first;
            while k < out.len() {
                if out[k].alpha == 0.0 {
                    out.swap_remove(k);
                } else {
                    k += 1;
                }
            }
        }
    }

    /// A quad at `local` in `frame`, `size` along its axes, both times the instance's
    /// scale: stretched along the frame's first axis when the first two sizes differ, and
    /// otherwise a rectangle facing the camera. A type-3, 4 or 9 sprite and a burst's and a
    /// stream's particle are drawn with a matrix of their own instead ([`Instance::through`],
    /// [`through_frame`], [`through_travel`]), and fall back on this only where that cannot be
    /// worked.
    ///
    /// **The frame's three axes are depth, width and height, in that order**, so a sprite
    /// spans the second and the third and never the first. The size channel's x lies along
    /// the frame's first axis, which is the axis the position channel travels, and its y and
    /// z are the cross-section (docs/11, "Bolts, streams and fades": a bolt's size channel is
    /// laid out (1, +24, +24), the 1 along the beam). The axes carry their own lengths
    /// ([`Frame::from_points`]), so on a control-point frame the quad comes out the size the
    /// `_w` and `_h` points give it: *measured*, the 47 `_d`/`_w`/`_h` triples the install
    /// ships, `fr_e_brige`'s `RayD/RayW/RayH_1` among them at 150 × 1.93 × 0.41 m
    /// ([07](../../../docs/07-objects.md#ctpt--control-points)). Sizing it by the first axis
    /// instead had the energy bridge's five rays as 150 m squares of white over half the sky.
    #[allow(clippy::too_many_arguments)]
    fn quad(
        &self,
        e: &Emitter,
        frame: &Frame,
        local: Vec3,
        size: Vec3,
        alpha: f32,
        age_ms: f32,
        phase: f32,
    ) -> Sprite {
        self.quad_at(self.scale, e, frame, local, size, alpha, age_ms, phase)
    }

    /// [`Instance::quad`] at a scale of the caller's: a stream's particle is drawn through a
    /// matrix of its own that carries none ([`Frame::stream_particle`]).
    #[allow(clippy::too_many_arguments)]
    fn quad_at(
        &self,
        scale: f32,
        e: &Emitter,
        frame: &Frame,
        local: Vec3,
        size: Vec3,
        alpha: f32,
        age_ms: f32,
        phase: f32,
    ) -> Sprite {
        let [x, y, z] = frame.axes;
        let stretched = (size.x - size.y).abs() > f32::EPSILON;
        let width = size.y * scale * y.length();
        Sprite {
            material: e.resource.member.clone(),
            centre: frame.point(local * scale),
            along: if stretched { x * size.x * scale } else { Vec3::ZERO },
            width,
            height: if stretched { width } else { size.z * scale * z.length() },
            alpha,
            colour: [1.0; 3],
            overlay: false,
            unfogged: false,
            lengthwise: false,
            repeat: [0.0, 1.0],
            age_ms,
            phase,
            dome: None,
            frame: frame.basis().map(|a| std::array::from_fn(|i| a[i] * size.to_array()[i] * scale)),
            matrix: None,
            facets: Vec::new(),
            lump: None,
        }
    }

    /// A type-4 sprite's progress (`Effect.dll:0x100109b0`): the window's, times the eye's
    /// distance in the instance's own units over the block's `+200` (the constructor keeps its
    /// inverse, `0x100108d9`), and held at 1. Everything the sprite draws then runs on it --
    /// its place, size and fade, and its phase where `+8` is not negative -- so up close it
    /// stays near its low end and grows with the distance: the light glows keep their size on
    /// the screen. With no eye the window's progress stands.
    fn flare(&self, e: &Emitter, p: f32, eye: Option<Vec3>) -> f32 {
        let reach = e.f(FLARE_REACH_AT);
        match eye {
            Some(eye) if reach > 0.0 => (p * self.frame.local_distance(self.scale, eye) / reach).min(1.0),
            _ => p,
        }
    }

    /// A type 3, 4 or 9 sprite, fading +20 + (+24 − +20) × progress^+28 (`0x10010881`).
    ///
    /// It sits at lerp(+40, +52) in the frame and is lerp(+100, +112) in size along its
    /// axes, each axis by progress through the window raised to that axis's exponent —
    /// +64..+72 for the position, +124..+132 for the size (`0x100106f6`, `0x10010784`;
    /// docs/11, "A channel is a (low, high, jitter, exponent) run"). Its **phase**, from
    /// +8, +12 and +16, is where its material's animation stands ([`phase_fraction`]), and its
    /// direction, lerp(+76, +88) straight by the progress, is what its mode turns it by
    /// ([`Instance::through`]). A type-9 block draws a dome through the same matrix, its
    /// detail the instance's `level`'s.
    #[allow(clippy::too_many_arguments)]
    fn sprite(
        &self,
        e: &Emitter,
        p: f32,
        eye: Option<Vec3>,
        age_ms: f32,
        seconds: f32,
        level: u32,
        out: &mut Vec<Sprite>,
    ) {
        let local = lerp3_axis(e.triple(40), e.triple(52), shaped(p, e.triple(64)));
        let size = lerp3_axis(e.triple(100), e.triple(112), shaped(p, e.triple(124)));
        let direction = Vec3::from_array(e.triple(SPRITE_DIRECTION_AT.0))
            .lerp(Vec3::from_array(e.triple(SPRITE_DIRECTION_AT.1)), p);
        let phase = phase_fraction(e.f(8), e.f(12), e.f(16), p, seconds);
        let mut sprite =
            self.quad(e, &self.frame, local, size, fade(e.f(20), e.f(24), e.f(28), p), age_ms, phase);
        match self.through(word(e, SPRITE_MODE_AT), local, size, direction, eye) {
            Through::Matrix(m) => sprite.matrix = Some(m),
            Through::Hidden => return,
            Through::Unturned => {}
        }
        if e.kind == 9 {
            // A shape past the three the update knows draws nothing (`0x100138d7`), and nor
            // does a level over 3; the level goes into the shape code's top two bits and
            // picks the dome's detail (`0x100138ec`–`0x10013909`).
            let shape = DOME_DETAIL.get(word(e, DOME_SHAPE_AT) as usize);
            let Some(&(segments, rings)) = shape.and_then(|levels| levels.get(level as usize)) else {
                return;
            };
            sprite.dome = Some(Dome { segments, rings, projected: word(e, DOME_TILED_AT) == 0 });
        }
        out.push(sprite);
    }

    /// The matrix a type-3, 4 or 9 sprite is drawn with (`Effect.dll:0x100093d0`, the
    /// particle's draw): the basis its **mode** makes in the instance's own space, carried
    /// out through the instance's matrix with each of that matrix's axes scaled by the size
    /// channel (`0x1000d0c0` on the copy at `0x100098a9`; the product at `0x100098db`,
    /// `g_FastProc` slot `0x5c`, the instance's matrix on the left). So the size is laid along
    /// the **frame's** axes, x, y and z, whichever way the mode turns the sprite in it, and
    /// the sprite's place is the position channel put through the unscaled matrix
    /// (`0x1000989a`, `0x100098ea`).
    ///
    /// The basis's columns are where the sprite's own x, y and z go; a quad is the unit square
    /// of its xy plane, u with x and v with y (`Terrain.dll:0x10027a30`–`0x10027b88`), and a
    /// dome's pole is its z:
    ///
    /// | mode | x | y | z | |
    /// |---|---|---|---|---|
    /// | 0 | side of *v* | *v* × side | *v* | *v* the unit vector from the sprite to the eye (`0x100093f4`–`0x1000956b`) |
    /// | 1 | *d* | *w* | *d* × *w* | *w* the unit *v* × *d*, *v* not normalised; the frame about *d* where that is zero (`0x10009739`–`0x10009835`, `0x100038d0`) |
    /// | 2 | side of *d* | *d* × side | *d* | (`0x1000d110`) |
    ///
    /// with *d* the direction channel as it stands, not normalised, and the side [`side_of`].
    /// The eye is the camera in the instance's space ([`Frame::local`]), so a mode-0 sprite
    /// faces the camera **there** and comes back out stretched by the frame, and a mode-1
    /// sprite is a streak along its direction that turns about it. Mode 3 is a burst's, and
    /// no sprite block carries it (*measured*: 0 of the 2013).
    pub fn through(&self, mode: u32, local: Vec3, size: Vec3, direction: Vec3, eye: Option<Vec3>) -> Through {
        through_frame(&self.frame, self.scale, mode, local, size, direction, eye)
    }

    /// A type-5 bolt: floor(length / +36) sprites, at least 1 and at most +20, along the
    /// line from its start point to where the effect is now (`0x10002c53`), fading
    /// +4 → +8 straight across the window (`0x10002dd4`), the texture's u along the line.
    ///
    /// Every sprite is the same width, lerp(+24, +28) by that same progress: the load lays
    /// the size channel's base out as (1, +24, +24) and its delta as (0, +28 − +24,
    /// +28 − +24) (`0x10002944`–`0x100299be`) and the draw hands the channel the progress
    /// (`0x10002fb4`). So +24 and +28 are the width at the window's ends, not at the beam's.
    ///
    /// The texture repeats every +32 along the line (`0x10002e79`), and each sprite takes it up
    /// where the one before let it go (`0x10002f9b`, `0x1000304c`).
    fn bolt(&self, e: &Emitter, p: f32, age_ms: f32, seconds: f32, out: &mut Vec<Sprite>) {
        let line = self.frame.origin - self.start_point;
        // Its phase is +40 to +44, its power fixed at 1 (`0x100029f0`).
        let phase = phase_fraction(e.f(40), e.f(44), 1.0, p, seconds);
        let step = e.f(36);
        let n = if step > 0.0 { (line.length() / step) as u32 } else { 0 };
        let n = n.min(word(e, 20)).max(1);
        let alpha = e.f(4) + (e.f(8) - e.f(4)) * p;
        let repeats = if e.f(32) > 0.0 { line.length() / n as f32 / e.f(32) } else { 1.0 };
        for k in 0..n {
            out.push(Sprite {
                material: e.resource.member.clone(),
                centre: self.start_point + line * ((k as f32 + 0.5) / n as f32),
                along: line / n as f32,
                width: (e.f(24) + (e.f(28) - e.f(24)) * p) * self.scale,
                height: (e.f(24) + (e.f(28) - e.f(24)) * p) * self.scale,
                alpha,
                colour: [1.0; 3],
                overlay: false,
                unfogged: false,
                lengthwise: true,
                repeat: [(k as f32 * repeats).fract(), repeats],
                age_ms,
                phase,
                dome: None,
                frame: None,
                matrix: None,
                facets: Vec::new(),
                lump: None,
            });
        }
    }

    /// A type-7 burst: **+0x24 groups of +0x28 particles** (`0x10001000`, `0x10001720`), each
    /// fading +8 + (+12 − +8) × age^+16 (`0x100013c2`).
    ///
    /// **A group has a spawn of its own and its particles share its age** (`0x1000135b`): group
    /// *i* leaves at [`burst_spawn`], (1 − +28) × *i* ÷ groups of the way through the window,
    /// and is (progress − that) ÷ +28 old. A group not yet out is not drawn (`0x10001376`), and
    /// one past an age of 1 is not either (`0x1000137c`, on the flag its load sets at
    /// `0x10001023`), so no fade here goes under the block's two ends, and all 1161 blocks' lie
    /// in 0..1. The renderer would pass a fade under 0 and wrap it into the alpha's byte
    /// (docs/11, "How an effect sprite is coloured"); nothing shipped hands it one.
    ///
    /// A particle runs from +44 to +56 in the frame and from +92 to +104 in size, each
    /// axis by its age raised to that axis's exponent — +80..+88 for the position,
    /// +128..+136 for the size (`0x10001684`, `0x10001693`). The spawn jitters each high
    /// end by ±half of the triple that follows it, +68 on the position and +116 on the
    /// size (`0x1000186a`, `0x1000195b`, the generator at `0x10002680`). And the group
    /// **falls** by [`BURST_FALL_AT`] × gravity ÷ 2 × the square of the seconds it has been out.
    ///
    /// **It is drawn as a sprite of the instance's frame** (*read*): the draw copies the
    /// instance's matrix and the eye in its space out of the context (`0x100014da`–`0x100014fd`),
    /// lowers the one's translation by the fall and moves the other to match
    /// (`0x1000151b`–`0x100015c8`), and hands both to the particle's draw (`0x10001698`–
    /// `0x100016a4`). So a particle in mode 0, every block whose `+4` is not 1, faces the eye in
    /// that space and comes out stretched by its size along the frame's axes, as a type-3 sprite
    /// and a stream's particle do ([`through_frame`]); and one in mode 3, `+4` of 1
    /// ([`burst_streaks`]), lies along the way it went since its last draw ([`through_travel`]).
    /// The first draw of one finds the place its constructor left, (0, 0, 0) of the world
    /// (`0x100092eb`–`0x100092f1`), and points it away from there for that one frame.
    ///
    /// STAND-IN: docs/11-effects/evidence/particles.md#how-a-bursts-particle-is-turned -- one
    /// drawn twice at one time, by the water's mirror and then the scene, has gone nowhere between
    /// the two and in the game points along what rounding leaves, or is not drawn; here it keeps
    /// the way it went since the frame before.
    #[allow(clippy::too_many_arguments)]
    fn burst(
        &self,
        e: &Emitter,
        index: usize,
        p: f32,
        seconds: f32,
        level: u32,
        eye: Option<Vec3>,
        out: &mut Vec<Sprite>,
    ) {
        let groups = word(e, 36).min(BURST_CAP);
        let each = word(e, 40).min(BURST_CAP / groups.max(1));
        let life = e.f(28);
        if life <= 0.0 {
            // The age divides by it, and none of the 1321 shipped blocks is under 0.05.
            return;
        }
        let fall = e.f(BURST_FALL_AT) * BURST_GRAVITY * 0.5;
        let clocks = self.bursts.iter().find(|b| b.emitter == index);
        let mut rng = Rng::new(stream_seed(self.seed, index as u32));
        let mut details = Rng::new(stream_seed(detail_seed(self.seed), index as u32));
        for group in 0..groups {
            let since = p - burst_spawn(life, group, groups);
            let age = since / life;
            let alpha = fade(e.f(8), e.f(12), e.f(16), age);
            let shown = (0.0..=1.0).contains(&age) && alpha > 0.0;
            let phase = burst_fraction(since, e.f(32));
            let out_for = clocks.and_then(|b| b.out.get(group as usize)).copied().unwrap_or(0.0);
            let dropped = |frame: &Frame, out_for: f32| Frame {
                origin: frame.origin - Vec3::Z * (fall * out_for * out_for),
                ..*frame
            };
            let frame = dropped(&self.frame, out_for);
            // Its last draw at another time than this one's.
            let stood = clocks.and_then(|b| b.stood.get(group as usize)).and_then(|&[last, before]| {
                if last.is_some_and(|last| last.at == seconds) { before } else { last }
            });
            for _ in 0..each {
                // Every particle's far ends are drawn at the load, shown or not.
                let jitter = |rng: &mut Rng, at: usize| {
                    let (hi, spread) = (e.triple(at), e.triple(at + 12));
                    [0, 1, 2].map(|i| hi[i] + rng.spread(spread[i]))
                };
                let (high, size_high) = (jitter(&mut rng, 56), jitter(&mut rng, 104));
                // And its detail number, which the draw sets the level against
                // (`0x100015eb`–`0x10001612`).
                let detail = detail_number(&mut details, self.effect.header.gate);
                if !shown || level as f32 > detail {
                    continue;
                }
                let place = |age: f32| lerp3_axis(e.triple(44), high, shaped(age, e.triple(80)));
                let local = place(age);
                let size = lerp3_axis(e.triple(92), size_high, shaped(age, e.triple(128)));
                let mut sprite = self.quad(e, &frame, local, size, alpha, seconds * 1000.0, phase);
                let through = if burst_streaks(e) {
                    let from = stood
                        .map_or(Vec3::ZERO, |s| dropped(&s.frame, s.out).point(place(s.age) * self.scale));
                    through_travel(&frame, self.scale, from, local, size, eye)
                } else {
                    through_frame(&frame, self.scale, SPRITE_FACING, local, size, Vec3::ZERO, eye)
                };
                match through {
                    Through::Matrix(m) => sprite.matrix = Some(m),
                    // The eye stands on the particle, or it has not moved (`0x1000943e`,
                    // `0x10009608`).
                    Through::Hidden => continue,
                    Through::Unturned => {}
                }
                out.push(sprite);
            }
        }
    }

    /// A type-10 block: its groups leave and age as a burst's do, and **each particle is a lump
    /// of geometry**, a class of its own (`0x1ec` bytes, vtable `0x1001eb90`, its draw
    /// `0x1000bd10`) that hands the shade a triangle list (slot 16, `Terrain.dll:0x10028500`)
    /// where a burst's hands it a sprite. Its draw is handed the fade and the material's phase
    /// as every particle's is, and reads neither: a lump is whole until its window shuts.
    ///
    /// Its load clears the flag that ends a group at an age of 1 (`0x10001ab1`), so it flies on
    /// past 1, its place's channel running past its high end. Its size is **+92 and the size
    /// jitter +116 alone, kept for good** (`0x10001d10`–`0x10001e06`): the particle's own size
    /// slot is a bare `ret` (`0x1000d6d0`), so the +104 a burst grows to is read by nothing.
    /// The shape, and the detail number the level is set against, are drawn at the load
    /// ([`debris_shape`]), and each vertex is moved by ±half of itself on each axis
    /// (`0x1000c42a`–`0x1000c551`) so no two lumps are alike. The spinning ones turn by the same
    /// small angle about the same axis at each draw (`0x1000bc49`).
    fn debris(&self, e: &Emitter, index: usize, p: f32, level: u32, out: &mut Vec<Sprite>) {
        let groups = word(e, 36).min(BURST_CAP);
        let each = word(e, 40).min(BURST_CAP / groups.max(1));
        let life = e.f(28);
        if life <= 0.0 {
            return;
        }
        let fall = e.f(BURST_FALL_AT) * BURST_GRAVITY * 0.5;
        let clocks = self.bursts.iter().find(|b| b.emitter == index);
        let mut rng = Rng::new(stream_seed(self.seed, index as u32));
        let mut lumps = Rng::new(stream_seed(detail_seed(self.seed), index as u32));
        let table = word(e, 4);
        let axes = self.frame.axes.map(|a| a * self.scale);
        // One draw for the block, at its load, before any particle's (`Effect.dll:0x10001ad7`).
        let pick = Rng::new(stream_seed(light_seed(self.seed), index as u32)).next16();
        for group in 0..groups {
            let since = p - burst_spawn(life, group, groups);
            let age = since / life;
            let out_for = clocks.and_then(|b| b.out.get(group as usize)).copied().unwrap_or(0.0);
            let drawn = clocks.and_then(|b| b.drawn.get(group as usize)).copied().unwrap_or_default();
            for k in 0..each {
                // All of it is drawn at the load, shown or not, so a particle keeps what it got.
                let spread = e.triple(68);
                let high = e.triple(56);
                let high: [f32; 3] = std::array::from_fn(|i| high[i] + rng.spread(spread[i]));
                let sizes = (e.triple(92), e.triple(116));
                let size = Vec3::from_array(std::array::from_fn(|i| sizes.0[i] + rng.spread(sizes.1[i])));
                let shape = debris_shape(table, lumps.unit());
                let vertices = debris_vertices(&shape, &mut lumps);
                let axis =
                    Vec3::new(lumps.spread(1.0), lumps.spread(1.0), lumps.spread(1.0)).normalize_or_zero();
                let per_draw = lumps.spread(2.0 * DEBRIS_SPIN / shape.scale);
                if age < 0.0 || level as f32 > shape.detail {
                    continue;
                }
                // Turned once at every draw that drew it: every draw of its group at a level its
                // detail number lets it through.
                let draws: u32 = drawn.iter().take(shape.detail as usize + 1).sum();
                let turn = if shape.spins {
                    glam::Quat::from_axis_angle(axis, per_draw * draws as f32)
                } else {
                    glam::Quat::IDENTITY
                };
                let local = lerp3_axis(e.triple(44), high, shaped(age, e.triple(80)));
                let mut centre = self.frame.point(local * self.scale);
                centre.z -= fall * out_for * out_for;
                let place = |v: Vec3| {
                    let v = turn * (v * size);
                    centre + axes[0] * v.x + axes[1] * v.y + axes[2] * v.z
                };
                // The table's normal at a corner: its undisplaced vertex made unit, turned as the
                // lump stands.
                let normal = |i: usize| {
                    let v = turn * Vec3::from_array(shape.vertices[i]).normalize_or_zero();
                    (axes[0] * v.x + axes[1] * v.y + axes[2] * v.z).normalize_or_zero()
                };
                let facets = shape
                    .faces
                    .iter()
                    .map(|&[a, b, c]| {
                        let at = [a, b, c].map(usize::from);
                        Facet {
                            corners: at.map(|i| place(vertices[i])),
                            uv: at.map(|i| shape.uv[i]),
                            normals: at.map(normal),
                        }
                    })
                    .collect();
                out.push(Sprite {
                    material: debris_material(e, self.owner_materials.as_deref(), pick).to_string(),
                    centre,
                    along: Vec3::ZERO,
                    width: 0.0,
                    height: 0.0,
                    alpha: 1.0,
                    colour: [1.0; 3],
                    overlay: false,
                    lengthwise: false,
                    repeat: [0.0, 1.0],
                    age_ms: 0.0,
                    phase: 0.0,
                    unfogged: false,
                    dome: None,
                    frame: None,
                    matrix: None,
                    facets,
                    lump: Some((self.id, (index as u32) << 16 | (group * each + k))),
                });
            }
        }
    }

    /// A type-8 stream's particles, each fading +4 + (+8 − +4) × age^+12 (`0x10012322`).
    ///
    /// **A particle's age counts emissions** (`0x1001209e`–`0x10012147`): the slots the ring
    /// has stepped on since it left, over the ring's +36, plus the time since the last
    /// emission over the interval × +36. So it lives +36 emissions, however the interval moved
    /// across the window in between.
    ///
    /// It sits at lerp(+88, its own +100) from where it left and is lerp(+136, its own +148)
    /// in size, each axis by its age raised to that axis's exponent — +124..+132 for the
    /// position, +172..+180 for the size (`0x100121f8`, `0x10012276`); its own high ends are
    /// the block's jittered as it left.
    ///
    /// **Both are in metres, and nothing scales them**: the particle is drawn through its own
    /// matrix, whose three axes are each a unit long ([`Frame::stream_particle`]), in place of
    /// the instance's (`0x10012279`) — so neither a control-point frame's lengths, which size
    /// a type 3, 4 or 9 sprite, nor the instance's scale reach it. *Seen*: on the recording of
    /// Mission 02 the Large Factory's plume stands about 29 m over the chimney and is about
    /// 31 m across at its widest, the block's own 50 ± 15 m and 30 fading as it does, where its
    /// points' 2.6-long axes had made it 130 and 78. *Measured*: 47 of the 237 streams are in
    /// the 45 effects whose header scale is not 1, and the 32 effects that carry one and the
    /// same `NE_Plzm02_W` block, byte for byte, 0.1 m growing to 0.5, carry scales from 0.03
    /// to 3.
    ///
    /// **And it is a mode-0 sprite in that matrix** (*read*): the load writes 0 into the
    /// `+0xc` of every particle of the ring (`0x1001158d`), the word the particle's draw
    /// switches on (`0x100093ed`), and the draw is handed the particle's matrix and the eye put
    /// into it (`0x10012279`–`0x100122df`). So the quad faces the eye in the particle's own
    /// space and comes out stretched along that matrix's axes by the size, x by x, y by y and
    /// z by z ([`Instance::through`]): `tree_light_33b`'s glow, (8, 8, 5) growing to
    /// (10, 10, 7) on a frame whose third axis stands up, is 8 to 10 m across and 5 to 7 m tall
    /// from whichever side it is seen. Drawn as a streak along the matrix's first axis where
    /// the first two sizes differ, as this engine had it, it stood about 4 m across and 9 tall
    /// from Part 5's place at 4:19 (docs/11, "The column was the engine's streak"). Without an eye
    /// the particle hands the renderer its matrix stretched by the size, to face the camera in.
    fn stream(
        &self,
        index: usize,
        e: &Emitter,
        seconds: f32,
        level: u32,
        eye: Option<Vec3>,
        out: &mut Vec<Sprite>,
    ) {
        let Some(stream) = self.streams.iter().find(|s| s.emitter == index) else { return };
        let ring = word(e, 36).max(1) as f32;
        let turn = stream.interval.max(SHORTEST_INTERVAL) * ring;
        let newest = ((seconds - stream.last) / turn).max(0.0);
        for (slots, q) in stream.ring.iter().rev().enumerate() {
            let Some(q) = q else { continue };
            // Passed over while the level is more than its detail number (`0x100120cc`).
            if level as f32 > q.detail {
                continue;
            }
            let age = (slots as f32 / ring + newest).min(1.0);
            let local = lerp3_axis(e.triple(88), q.high, shaped(age, e.triple(124)));
            let size = lerp3_axis(e.triple(136), q.size_high, shaped(age, e.triple(172)));
            let alpha = fade(e.f(4), e.f(8), e.f(12), age);
            let since = (seconds - q.born).max(0.0) * 1000.0;
            // Its material's animation stands at age^+32, or at the number drawn for the
            // particle as it left when +32 is negative (`0x10012165`, `0x1001217f`).
            let rate = e.f(32);
            let phase = if rate < 0.0 {
                q.drawn
            } else if rate == 1.0 {
                age
            } else {
                age.powf(rate)
            };
            let mut sprite = self.quad_at(1.0, e, &q.frame, local, size, alpha, since, phase.clamp(0.0, 1.0));
            match through_frame(&q.frame, 1.0, SPRITE_FACING, local, size, Vec3::ZERO, eye) {
                Through::Matrix(m) => sprite.matrix = Some(m),
                // Nothing is drawn where the eye stands on the particle (`0x1000943e`).
                Through::Hidden => continue,
                Through::Unturned => {
                    sprite.frame = Some(std::array::from_fn(|i| q.frame.axes[i] * size.to_array()[i]));
                }
            }
            out.push(sprite);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parkan_formats::fxid::{Header, TIME_MANUAL, TIME_POINT};
    use parkan_formats::objects::ResourceRef;

    /// The cues that start or stop a sound, leaving out where the playing ones are.
    fn heard(fx: &mut Instance, now_ms: f64) -> Vec<Cue> {
        fx.cues(now_ms).into_iter().filter(|c| c.kind != CueKind::Move).collect()
    }

    /// A block of `kind`, its per-axis exponent triples 1.0 as every shipped block that
    /// does not bend them carries them (an exponent of 0 would put the lerp at its high
    /// end from the first update), and `floats` written over the zeros.
    fn block(kind: u8, size: usize, floats: &[(usize, f32)], material: &str) -> Emitter {
        let mut body = vec![0u8; size];
        body[0] = kind;
        let powers: &[usize] = match kind {
            3 | 4 | 9 => &[64, 124],
            7 | 10 => &[80, 128],
            8 => &[124, 172],
            _ => &[],
        };
        for &at in powers {
            for axis in 0..3 {
                body[at + axis * 4..at + axis * 4 + 4].copy_from_slice(&1.0f32.to_le_bytes());
            }
        }
        for &(at, v) in floats {
            body[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        Emitter {
            kind,
            word: u32::from(kind),
            resource: ResourceRef { library: "Material.lib".into(), member: material.into() },
            body,
        }
    }

    /// `e` with the `uint32` `v` at `at`.
    fn with_word(mut e: Emitter, at: usize, v: u32) -> Emitter {
        e.body[at..at + 4].copy_from_slice(&v.to_le_bytes());
        e
    }

    /// Action 11 (`Effect.dll:0x10007b40`, `0x10008134`): the first update at or past the end
    /// the last start set puts the instance back in its header's mode, start and end set again.
    /// A loop never moves its end, so before the first sweep is out it waits, and after it the
    /// loop stops at once, mid-sweep. A start in between leaves the request standing.
    #[test]
    fn action_11_sends_an_instance_back_to_its_own_mode_once_the_end_its_last_start_set_has_passed() {
        let mut fx = Instance::new(
            effect(0, 3.0, FX_PING_PONG, Vec::new()),
            Frame::along(Vec3::ZERO, Vec3::Y, 1.0),
            1.0,
            0.0,
            Some(TIME_LOOP),
            1,
        );
        fx.update(1000.0);
        assert!(fx.t(1000.0) > 0.6, "a third through the loop, folded");
        fx.back_to_own = true;
        fx.update(2000.0);
        assert_eq!(fx.mode, TIME_LOOP, "the first sweep is not out");
        fx.update(3000.0);
        assert_eq!(fx.mode, 0, "its end, 3 s after the start");
        assert!(!fx.back_to_own);
        assert_eq!((fx.start_ms, fx.end_ms), (3000.0, 6000.0));
        assert_eq!(fx.t(3500.0), 0.0, "a value set from outside, and nothing sets it");

        let mut long = Instance::new(
            effect(0, 3.0, FX_PING_PONG, Vec::new()),
            Frame::along(Vec3::ZERO, Vec3::Y, 1.0),
            1.0,
            0.0,
            Some(TIME_LOOP),
            1,
        );
        long.update(40_000.0);
        long.back_to_own = true;
        long.update(40_016.0);
        assert_eq!(long.mode, 0, "37 s past its end: at the next update");
    }

    fn effect(mode: u32, duration: f32, flags: u32, emitters: Vec<Emitter>) -> Rc<Effect> {
        Rc::new(Effect {
            name: "t".into(),
            header: Header {
                count: emitters.len() as i32,
                mode,
                duration,
                jitter: 0.0,
                flags,
                gate: 0,
                offset: [0.0; 3],
                point: [0.0; 3],
                scale: [0.1; 3],
            },
            emitters,
        })
    }

    /// `hero_cannon`'s long flash: 5 to 20 along the barrel over t 0.01–0.5.
    fn flash() -> Emitter {
        block(
            3,
            200,
            &[
                (32, 0.01),
                (36, 0.5),
                (20, 1.0),
                (24, 1.0),
                (28, 1.0),
                (40, 2.0),
                (52, 10.0),
                (100, 5.0),
                (104, 3.0),
                (112, 20.0),
                (116, 4.0),
            ],
            "NE_Gun01",
        )
    }

    #[test]
    fn a_muzzle_flash_runs_with_its_point_value_and_only_inside_its_window() {
        let frame = Frame { origin: Vec3::ZERO, axes: [Vec3::Y, Vec3::Z, Vec3::NEG_X], points: false };
        let mut fx = Instance::new(effect(TIME_POINT, 0.0, 0, vec![flash()]), frame, 1.0, 0.0, None, 1);
        let mut out = Vec::new();
        fx.sprites(0.0, true, &mut out);
        assert!(out.is_empty(), "t 0 is before the window");
        fx.value = 0.5;
        fx.sprites(10.0, true, &mut out);
        let s = &out[0];
        // At the window's end: centre 10 × 0.1 along the barrel, 20 × 0.1 long, 4 × 0.1 wide.
        assert!((s.centre - Vec3::new(0.0, 1.0, 0.0)).length() < 1e-5, "{:?}", s.centre);
        assert!((s.along - Vec3::new(0.0, 2.0, 0.0)).length() < 1e-5 && (s.width - 0.4).abs() < 1e-5);
        assert!(!s.overlay, "no bit 8");
        out.clear();
        fx.value = 0.7;
        fx.sprites(20.0, true, &mut out);
        assert!(out.is_empty());
    }

    /// `f_brige_ray`, the effect C02 Mission 04's energy bridge hangs five of on its deck:
    /// a type-3 sprite on the three control points `RayD_1`, `RayW_1` and `RayH_1`, which
    /// share a position and carry (0, 150, 0), (1.932, 0, 0) and (0, 0, -0.414) as their
    /// directions -- the span's depth, the ray's width and its height.
    #[test]
    fn a_sprite_on_a_control_point_frame_is_its_width_and_height_across_and_travels_its_depth() {
        // The shipped block fades 0 → 1 across its window; here it is opaque throughout, so
        // the sprite draws at both ends of it.
        let ray =
            block(3, 200, &[(32, 0.0), (36, 1.0), (20, 1.0), (24, 1.0), (28, 1.0), (40, 0.5)], "b_a_brige");
        let ray = [52, 56, 60, 100, 104, 108, 112, 116, 120]
            .into_iter()
            .fold(ray, |e, at| with_word(e, at, 1.0f32.to_bits()));
        let at = Vec3::new(0.0, 0.0, 10.0);
        let frame = Frame::from_points([
            (at, Vec3::new(0.0, 150.0, 0.0)),
            (at, Vec3::new(1.932, 0.0, 0.0)),
            (at, Vec3::new(0.0, 0.0, -0.414)),
        ]);
        // The shared `effect` helper carries a header scale of 0.1; the bridge's is 1.
        let mut whole = effect(TIME_MANUAL, 0.0, 0, vec![ray]);
        Rc::get_mut(&mut whole).unwrap().header.scale = [1.0; 3];
        let mut fx = Instance::new(whole, frame, 1.0, 0.0, None, 1);
        let mut out = Vec::new();
        fx.value = 0.0;
        fx.sprites(0.0, true, &mut out);
        let s = &out[0];
        assert!((s.width - 1.932).abs() < 1e-4, "the width point's length across: {}", s.width);
        assert!((s.height - 0.414).abs() < 1e-4, "the height point's length up: {}", s.height);
        assert_eq!(s.along, Vec3::ZERO, "it faces the camera");
        // The three points are not in a plane, so the quad is turned through the frame and
        // carries all three of its axes: 150 m along the span and 1.93 across.
        let axes = s.frame.expect("a frame of three control points is a basis");
        assert_eq!(
            axes,
            [Vec3::new(0.0, 150.0, 0.0), Vec3::new(1.932, 0.0, 0.0), Vec3::new(0.0, 0.0, -0.414)]
        );
        // It starts half way along the 150 m span and runs to the far end over the window.
        assert!((s.centre - Vec3::new(0.0, 75.0, 10.0)).length() < 1e-3, "{:?}", s.centre);
        out.clear();
        fx.value = 1.0 - 1e-6;
        fx.sprites(0.0, true, &mut out);
        assert!((out[0].centre.y - 150.0).abs() < 1e-2, "{:?}", out[0].centre);
    }

    #[test]
    fn a_frame_of_one_point_named_three_times_is_no_basis_and_its_sprite_faces_the_camera() {
        // The load groups name the same point three times on 460-odd records -- every sign,
        // lamp and console screen -- and the handler builds an orientation from the one
        // direction there instead of a matrix of three.
        let glow = block(3, 200, &[(32, 0.0), (36, 1.0), (20, 1.0), (24, 1.0), (28, 1.0)], "G");
        let glow =
            [100, 104, 108, 112, 116, 120].into_iter().fold(glow, |e, at| with_word(e, at, 1.0f32.to_bits()));
        let point = (Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.0, -0.349, -0.937));
        let frame = Frame::from_points([point; 3]);
        assert_eq!(frame.basis(), None);
        // An orientation about the direction, scaled alike by its length (`0x10002c7b`): the
        // direction first, its side second, and direction × side third. This one has no x, so
        // its side is the x axis.
        let [x, y, z] = frame.axes;
        let length = point.1.length();
        assert!((x - point.1).length() < 1e-5, "{x:?}");
        assert!((y - Vec3::X * length).length() < 1e-5, "{y:?}");
        assert!((z - point.1.cross(Vec3::X)).length() < 1e-5, "{z:?}");
        let mut whole = effect(TIME_MANUAL, 0.0, 0, vec![glow]);
        Rc::get_mut(&mut whole).unwrap().header.scale = [1.0; 3];
        let fx = Instance::new(whole, frame, 1.0, 0.0, None, 1);
        let mut out = Vec::new();
        fx.sprites(0.0, true, &mut out);
        assert_eq!(out[0].frame, None);
        assert_eq!(out[0].along, Vec3::ZERO);
        assert!((out[0].centre - point.0).length() < 1e-6);
    }

    /// `Control.dll:0x10003ef0` and its twins square a direction with its horizontal
    /// perpendicular, and with a fixed axis where the direction has no x or no y.
    #[test]
    fn a_direction_is_squared_with_its_horizontal_perpendicular_and_with_an_axis_on_the_axes() {
        // The general case, normalised where the direction has a z.
        let d = Vec3::new(0.6, 0.0, 0.8).normalize();
        assert_eq!(side_of(d), Vec3::Y, "no y: the y axis");
        let d = Vec3::new(0.48, 0.64, 0.6);
        assert!((side_of(d) - Vec3::new(-0.8, 0.6, 0.0)).length() < 1e-6);
        // With no z the perpendicular is taken as it is: a unit direction's is unit already.
        assert_eq!(side_of(Vec3::new(0.6, 0.8, 0.0)), Vec3::new(-0.8, 0.6, 0.0));
        assert_eq!(side_of(Vec3::new(3.0, 4.0, 0.0)), Vec3::new(-4.0, 3.0, 0.0), "not normalised");
        // On the axes the sign the perpendicular would have carried is dropped.
        for d in [Vec3::Z, Vec3::NEG_Z, Vec3::Y, Vec3::NEG_Y, Vec3::new(0.0, 0.6, 0.8)] {
            assert_eq!(side_of(d), Vec3::X, "{d}: no x, the x axis");
        }
        for d in [Vec3::X, Vec3::NEG_X, Vec3::new(-0.6, 0.0, 0.8)] {
            assert_eq!(side_of(d), Vec3::Y, "{d}: no y, the y axis");
        }
        // So a frame about a direction is the direction, its side, and direction × side.
        let up = Frame::along(Vec3::ZERO, Vec3::Z, 2.0);
        assert_eq!(up.axes, [Vec3::Z * 2.0, Vec3::X * 2.0, Vec3::Y * 2.0]);
        let down = Frame::along(Vec3::ZERO, Vec3::NEG_Z, 1.0);
        assert_eq!(down.axes, [Vec3::NEG_Z, Vec3::X, Vec3::NEG_Y]);
        let back = Frame::along(Vec3::ZERO, Vec3::NEG_X, 1.0);
        assert_eq!(back.axes, [Vec3::NEG_X, Vec3::Y, Vec3::NEG_Z]);
    }

    /// A point of the world in an instance's space is projected on each axis and divided by
    /// that axis's squared length (`Ngi32.dll:0x100248f0`), and the instance's scale is in
    /// its matrix (`Effect.dll:0x10007c90`).
    #[test]
    fn the_eye_in_an_instances_space_is_projected_on_its_axes_over_their_squared_lengths() {
        let frame = Frame {
            origin: Vec3::new(10.0, 0.0, 0.0),
            axes: [Vec3::Z * 4.0, Vec3::X * 2.0, Vec3::Y],
            points: true,
        };
        let local = frame.local(1.0, Vec3::new(16.0, 3.0, 8.0)).unwrap();
        assert!((local - Vec3::new(2.0, 3.0, 3.0)).length() < 1e-6, "{local}");
        // Twice the scale, half the coordinates.
        let half = frame.local(2.0, Vec3::new(16.0, 3.0, 8.0)).unwrap();
        assert!((half - local / 2.0).length() < 1e-6);
        assert!((frame.local_distance(2.0, Vec3::new(16.0, 3.0, 8.0)) - local.length() / 2.0).abs() < 1e-6);
        let flat = Frame { axes: [Vec3::X, Vec3::Y, Vec3::ZERO], ..frame };
        assert_eq!(flat.local(1.0, Vec3::ONE), None, "an axis of no length");
    }

    /// A type-3 block with its mode at `+4`, its direction channel and its size, opaque all
    /// through its window, at the frame's origin.
    fn moded(kind: u8, mode: u32, direction: Vec3, size: Vec3) -> Emitter {
        let e = block(kind, 208, &[(32, 0.0), (36, 1.0), (20, 1.0), (24, 1.0), (28, 1.0)], "M");
        let e = with_word(e, SPRITE_MODE_AT, mode);
        [(76, direction), (88, direction), (100, size), (112, size)]
            .into_iter()
            .fold(e, |e, (at, v)| (0..3).fold(e, |e, i| with_word(e, at + 4 * i, v[i].to_bits())))
    }

    fn drawn(blocks: Vec<Emitter>, frame: Frame, eye: Option<Vec3>) -> Vec<Sprite> {
        let mut whole = effect(TIME_MANUAL, 0.0, 0, blocks);
        Rc::get_mut(&mut whole).unwrap().header.scale = [1.0; 3];
        let mut fx = Instance::new(whole, frame, 1.0, 0.0, None, 1);
        fx.value = 0.5;
        let mut out = Vec::new();
        fx.sprites_from(0.0, eye, true, &mut out);
        out
    }

    /// Mode 2 (`Effect.dll:0x1000d110`): the sprite's z is its direction channel, whatever the
    /// eye, and its size is laid along the frame's axes.
    #[test]
    fn a_mode_2_sprite_is_square_to_its_direction_and_sized_along_its_frames_axes() {
        // A frame about straight up, 10 long: depth z, then x, then y.
        let frame = Frame::along(Vec3::new(0.0, 0.0, 5.0), Vec3::Z, 10.0);
        let size = Vec3::new(1.0, 2.0, 3.0);
        let out = drawn(vec![moded(3, SPRITE_TURNED, Vec3::X, size)], frame, None);
        let m = out[0].matrix.expect("mode 2 needs no eye");
        // Its direction is the frame's depth, world z: the quad lies flat, 20 by 30.
        assert!((m[0] - Vec3::X * 20.0).length() < 1e-4, "{:?}", m[0]);
        assert!((m[1] - Vec3::Y * 30.0).length() < 1e-4, "{:?}", m[1]);
        assert!((m[2] - Vec3::Z * 10.0).length() < 1e-4, "{:?}", m[2]);
        // Turned to the frame's third axis it stands up, and keeps the frame's sizes.
        let out = drawn(vec![moded(3, SPRITE_TURNED, Vec3::Z, size)], frame, Some(Vec3::new(50.0, 0.0, 5.0)));
        let m = out[0].matrix.unwrap();
        assert!((m[2] - Vec3::Y * 30.0).length() < 1e-4, "its z is the frame's third axis: {:?}", m[2]);
        assert!((m[0] - Vec3::Z * 10.0).length() < 1e-4 && (m[1] - Vec3::X * 20.0).length() < 1e-4);
    }

    /// Mode 1 (`0x10009739`): the sprite's x is its direction, its y the unit view × direction.
    #[test]
    fn a_mode_1_sprite_lies_along_its_direction_and_turns_about_it_to_the_eye() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let streak = moded(3, SPRITE_AXIAL, Vec3::X, Vec3::new(8.0, 2.0, 2.0));
        // Seen from above: 8 along the frame's depth, 2 across, flat on the ground.
        let above = drawn(vec![streak.clone()], frame, Some(Vec3::new(0.0, 0.0, 30.0)));
        let m = above[0].matrix.unwrap();
        assert!((m[0] - Vec3::X * 8.0).length() < 1e-5, "{:?}", m[0]);
        assert!((m[1].length() - 2.0).abs() < 1e-5 && m[1].z.abs() < 1e-5, "{:?}", m[1]);
        // Seen from the side it stands on edge: its width runs up.
        let side = drawn(vec![streak.clone()], frame, Some(Vec3::new(0.0, -30.0, 0.0)));
        let m = side[0].matrix.unwrap();
        assert!((m[0] - Vec3::X * 8.0).length() < 1e-5 && (m[1].z.abs() - 2.0).abs() < 1e-5, "{m:?}");
        // A direction along the frame's third axis lays the streak there.
        let up = moded(3, SPRITE_AXIAL, Vec3::Z, Vec3::new(1.0, 1.0, 9.0));
        let m = drawn(vec![up], frame, Some(Vec3::new(0.0, -30.0, 0.0)))[0].matrix.unwrap();
        assert!((m[0] - frame.axes[2] * 9.0).length() < 1e-5, "{:?}", m[0]);
        // With no eye the mode cannot be worked, and the old quad stands.
        assert_eq!(drawn(vec![streak], frame, None)[0].matrix, None);
    }

    /// Mode 0 (`0x100093f4`): the sprite's z is the unit vector to the eye **in the frame's
    /// space**, so a frame with unequal axes stretches the square.
    #[test]
    fn a_mode_0_sprite_faces_the_eye_in_its_frames_space() {
        let even = Frame::along(Vec3::ZERO, Vec3::X, 2.0);
        let glow = moded(3, SPRITE_FACING, Vec3::X, Vec3::splat(3.0));
        let eye = Vec3::new(40.0, 30.0, 0.0);
        let m = drawn(vec![glow.clone()], even, Some(eye))[0].matrix.unwrap();
        assert!((m[2].normalize() - eye.normalize()).length() < 1e-5, "it faces the eye: {:?}", m[2]);
        assert!(m.iter().all(|a| (a.length() - 6.0).abs() < 1e-4), "a 6 m square: {m:?}");
        assert!(m[0].dot(m[1]).abs() < 1e-4 && m[0].dot(m[2]).abs() < 1e-4);
        // The energy bridge's frame, seen across the span: 150 m long and 0.414 high.
        let at = Vec3::ZERO;
        let bridge = Frame::from_points([
            (at, Vec3::new(0.0, 150.0, 0.0)),
            (at, Vec3::new(1.932, 0.0, 0.0)),
            (at, Vec3::new(0.0, 0.0, -0.414)),
        ]);
        let unit = moded(3, SPRITE_FACING, Vec3::X, Vec3::ONE);
        let m = drawn(vec![unit.clone()], bridge, Some(Vec3::new(60.0, 0.0, 0.0)))[0].matrix.unwrap();
        let (a, b) = (m[0].length(), m[1].length());
        assert!((a.max(b) - 150.0).abs() < 1e-3 && (a.min(b) - 0.414).abs() < 1e-3, "{a} by {b}");
        // The eye on the sprite: the draw gives up.
        assert!(drawn(vec![unit], bridge, Some(at)).is_empty());
    }

    /// `f_gener_ball` on `fr_l_gener`'s `Sign_Type1`, whose direction is (0, 0, 8.98): two
    /// type-9 blocks alike but for their direction channels, (−1, 0, 0) and (1, 0, 0), sized
    /// (0.3, 0.4, 0.4) under a header scale of 0.75. Each is a half sphere with its pole on its
    /// direction, so the pair is a whole ball, 2.02 m from centre to pole and 2.69 to its rim.
    #[test]
    fn two_type_9_blocks_with_opposite_directions_make_a_ball() {
        let point = (Vec3::new(0.0, 0.0, 30.8), Vec3::new(0.0, 0.0, 8.984_529));
        let size = Vec3::new(0.3, 0.4, 0.4);
        let halves = vec![moded(9, SPRITE_TURNED, Vec3::NEG_X, size), moded(9, SPRITE_TURNED, Vec3::X, size)];
        let mut whole = effect(TIME_MANUAL, 0.0, 0, halves);
        Rc::get_mut(&mut whole).unwrap().header.scale = [0.75; 3];
        let mut fx = Instance::new(whole, Frame::from_points([point; 3]), 1.0, 0.0, None, 1);
        fx.value = 0.5;
        let mut out = Vec::new();
        fx.sprites(0.0, true, &mut out);
        assert_eq!(out.len(), 2);
        let (down, up) = (out[0].matrix.unwrap(), out[1].matrix.unwrap());
        let pole = 0.3 * 8.984_529 * 0.75;
        assert!((down[2] - Vec3::NEG_Z * pole).length() < 1e-4, "the first half hangs: {:?}", down[2]);
        assert!((up[2] - Vec3::Z * pole).length() < 1e-4, "the second stands: {:?}", up[2]);
        let rim = 0.4 * 8.984_529 * 0.75;
        for m in [down, up] {
            assert!((m[0].length() - rim).abs() < 1e-4 && (m[1].length() - rim).abs() < 1e-4, "{m:?}");
            assert!(m[0].z.abs() < 1e-5 && m[1].z.abs() < 1e-5, "the rims share the level plane");
        }
        for s in &out {
            assert_eq!(s.dome, Some(Dome { segments: 8, rings: 3, projected: true }));
            assert!((s.centre - point.0).length() < 1e-4);
        }
        // A shape past the three the update knows draws nothing; `+204` set gives every facet
        // the whole texture.
        let odd = with_word(moded(9, SPRITE_TURNED, Vec3::X, size), DOME_SHAPE_AT, 3);
        let tiled =
            with_word(with_word(moded(9, SPRITE_TURNED, Vec3::X, size), DOME_SHAPE_AT, 1), DOME_TILED_AT, 1);
        let out = drawn(vec![odd, tiled], Frame::from_points([point; 3]), None);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].dome, Some(Dome { segments: 16, rings: 6, projected: false }));
    }

    /// The level the shade answers (`Terrain.dll:0x10047fe0`): from the sphere's size on the
    /// screen in pixels, on the robot's arm or the building's by the owner's class.
    #[test]
    fn a_level_is_cut_from_the_spheres_size_in_pixels_on_the_owners_arm() {
        let robot: Vec<u32> =
            [3.9, 4.0, 7.9, 8.0, 29.9, 30.0, 69.9, 70.0, 900.0].map(|s| level(Arm::Robot, s)).to_vec();
        assert_eq!(robot, [LEVEL_HIDDEN, 3, 3, 2, 2, 1, 1, 0, 0]);
        let building: Vec<u32> =
            [9.9, 10.0, 39.9, 40.0, 79.9, 80.0, 119.9, 120.0].map(|s| level(Arm::Building, s)).to_vec();
        assert_eq!(building, [LEVEL_HIDDEN, 3, 3, 2, 2, 1, 1, 0]);

        // 1024 pixels across 1.7 rad is 602 to the radian. A sphere of 3 seen from 5 off
        // subtends atan2(3, 4); with the eye inside it the size is the viewport's width.
        let lens = Lens::default();
        assert!((lens.pixels_per_radian - 1024.0 / 1.7).abs() < 1e-3);
        let size = seen_size(lens, Vec3::new(5.0, 0.0, 0.0), (Vec3::ZERO, 3.0));
        assert!((size - lens.pixels_per_radian * 3.0_f32.atan2(4.0)).abs() < 1e-3, "{size}");
        assert_eq!(seen_size(lens, Vec3::new(1.0, 0.0, 0.0), (Vec3::ZERO, 3.0)), 1024.0);
    }

    /// An instance's sphere is its drawing emitters' merged, each inside its window answering
    /// one about the origin with a radius from its block (`Effect.dll:0x10010515`,
    /// `0x10001068`); and its level is the shade's for that sphere.
    #[test]
    fn an_instances_level_is_asked_with_the_sphere_about_its_drawing_emitters() {
        // A sprite sized (1, 2, 2) → (3, 4, 0) and placed (1, 0, 0) → (0, 5, 0): 5 + 5.
        let sprite = moded(3, SPRITE_FACING, Vec3::X, Vec3::ZERO);
        let floats =
            [(100, 1.0), (104, 2.0), (108, 2.0), (112, 3.0), (116, 4.0), (120, 0.0), (40, 1.0), (56, 5.0)];
        let sprite =
            floats.into_iter().fold(sprite, |e, (at, v): (usize, f32)| with_word(e, at, v.to_bits()));
        // `tree_light_33a`'s smoke as a burst: 100 + 80 + 4 + |(20, 20, 60)| = 250.3.
        let smoke = [
            (20, 0.0),
            (24, 0.5),
            (28, 1.0),
            (8, 1.0),
            (52 + 12, 100.0),
            (68, 20.0),
            (72, 20.0),
            (76, 60.0),
            (92, 12.0),
            (96, 12.0),
            (100, 12.0),
            (104, 80.0),
            (108, 80.0),
            (112, 80.0),
            (116, 4.0),
            (120, 4.0),
            (124, 4.0),
        ];
        let smoke = with_word(with_word(block(7, 208, &smoke, "smoke"), 36, 1), 40, 1);
        let light = block(1, 224, &[(8, 0.0), (12, 1.0)], "");
        let at = Vec3::new(10.0, 20.0, 30.0);
        let frame = Frame::along(at, Vec3::X, 1.0);
        let mut fx =
            Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![sprite, smoke, light]), frame, 10.0, 0.0, None, 1);
        fx.value = 0.25;
        let (centre, radius) = fx.sphere(0.0).unwrap();
        assert!((centre - at).length() < 1e-4 && (radius - 250.332).abs() < 1e-2, "{centre:?} {radius}");
        // Past the burst's window the sprite's is the whole of it.
        fx.value = 0.75;
        assert!((fx.sphere(0.0).unwrap().1 - 10.0).abs() < 1e-4);
        // The merged radius is times the longest axis of the instance's matrix: a frame whose
        // axes are 2, 3 and 40 long at a scale of 0.5 makes it 10 × 40 × 0.5.
        let long = Frame { origin: at, axes: [Vec3::X * 2.0, Vec3::Y * 3.0, Vec3::Z * 40.0], points: true };
        let mut tall = fx.clone();
        (tall.frame, tall.scale) = (long, 0.5);
        assert!((tall.sphere(0.0).unwrap().1 - 200.0).abs() < 1e-3);

        // 10 m of sphere 500 m off is 12 pixels at 602 to the radian: 2 on a robot, 3 on a
        // building; and from 1000 m a building's is under its 10 and is not drawn.
        let lens = Lens::default();
        let eye = at + Vec3::Y * 500.0;
        assert_eq!(fx.level(0.0, eye, lens), 2);
        fx.arm = Arm::Building;
        assert_eq!(fx.level(0.0, eye, lens), 3);
        assert_eq!(fx.level(0.0, at + Vec3::Y * 1000.0, lens), LEVEL_HIDDEN);
        let mut out = Vec::new();
        fx.sprites_at(0.0, Some(eye), true, LEVEL_HIDDEN, &mut out);
        assert!(out.is_empty(), "nothing of an instance is drawn at 8");

        // A light and a sound answer no sphere, and an instance with none is not drawn.
        let lamp = block(1, 224, &[(8, 0.0), (12, 1.0)], "");
        let dark = Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![lamp]), frame, 10.0, 0.0, None, 1);
        assert_eq!((dark.sphere(0.0), dark.level(0.0, eye, lens)), (None, LEVEL_HIDDEN));
    }

    /// The level passes a burst's and a stream's particle over while it is more than the
    /// particle's detail number (`Effect.dll:0x100015eb`, `0x100120cc`), a uniform over its
    /// settings group's span: 0..3 in groups 0 and 1, 2..5.5 in group 2, 3..8.5 in group 3.
    #[test]
    fn a_level_thins_a_bursts_and_a_streams_particles_by_their_detail_numbers() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let kept = |gate: u32, level: u32| {
            let floats = [(20, 0.0), (24, 1.0), (28, 1.0), (8, 1.0), (12, 1.0), (16, 1.0), (92, 1.0)];
            let burst = with_word(with_word(block(7, 208, &floats, "fire"), 36, 30), 40, 30);
            let mut whole = effect(TIME_MANUAL, 0.0, 0, vec![burst]);
            Rc::get_mut(&mut whole).unwrap().header.gate = gate;
            let mut fx = Instance::new(whole, frame, 10.0, 0.0, None, 11);
            fx.value = 0.5;
            let mut out = Vec::new();
            fx.sprites_at(0.0, None, true, level, &mut out);
            out.len() as f32 / 900.0
        };
        let near = |share: f32, want: f32| (share - want).abs() < 0.05;
        // Group 0, "Smoke" 0x001: a third gone at each level.
        assert_eq!(kept(0x001, 0), 1.0);
        assert!(near(kept(0x001, 1), 2.0 / 3.0) && near(kept(0x001, 2), 1.0 / 3.0), "{}", kept(0x001, 1));
        assert_eq!(kept(0x107, 3), 0.0, "group 1 has the same span");
        // Group 2 loses two in seven at level 3 alone, and group 3 nothing at any.
        assert_eq!(kept(0x20d, 2), 1.0);
        assert!(near(kept(0x20d, 3), 5.0 / 7.0), "{}", kept(0x20d, 3));
        assert_eq!(kept(0x311, 3), 1.0);

        // A stream's particle draws its number as it leaves and keeps it.
        let floats = [(16, 0.0), (20, 1.0), (24, 0.01), (28, 0.01), (4, 1.0), (8, 1.0), (136, 1.0)];
        let stream = with_word(block(8, 248, &floats, "smoke"), 36, 300);
        let mut fx = Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![stream]), frame, 10.0, 0.0, None, 5);
        fx.value = 0.5;
        for ms in (0..=4000).step_by(50) {
            fx.update(f64::from(ms));
        }
        let drawn = |level: u32| {
            let mut out = Vec::new();
            fx.sprites_at(4000.0, None, true, level, &mut out);
            out.len() as f32 / 300.0
        };
        assert_eq!(drawn(0), 1.0);
        assert!(near(drawn(1), 2.0 / 3.0) && near(drawn(2), 1.0 / 3.0), "{} {}", drawn(1), drawn(2));
        assert_eq!(drawn(3), 0.0);
    }

    /// A type-9 dome's detail is its level's (`Terrain.dll:0x1009a750`, `0x1009a780`), and
    /// over 3 the block is not drawn (`Effect.dll:0x100138f1`).
    #[test]
    fn a_domes_detail_is_its_instances_level_s_and_over_3_it_is_not_drawn() {
        let size = Vec3::new(0.3, 0.4, 0.4);
        let dome = with_word(moded(9, SPRITE_TURNED, Vec3::X, size), DOME_SHAPE_AT, 1);
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut fx = Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![dome]), frame, 10.0, 0.0, None, 1);
        fx.value = 0.5;
        let detail = |level: u32| {
            let mut out = Vec::new();
            fx.sprites_at(0.0, None, true, level, &mut out);
            out.first().and_then(|s| s.dome).map(|d| (d.segments, d.rings))
        };
        assert_eq!(
            [0, 1, 2, 3, 4].map(detail),
            [Some((16, 6)), Some((12, 5)), Some((10, 4)), Some((8, 3)), None]
        );
        assert_eq!(DOME_DETAIL[0], [(8, 3), (6, 3), (5, 2), (4, 1)]);
        assert_eq!(DOME_DETAIL[2], [(24, 9), (20, 8), (16, 6), (10, 4)]);
    }

    /// A light 3 over a big floor triangle draws the template's square, half-side
    /// sqrt(5² − 3²) = 4, about its foot, (u, v) 0.495 at the foot; near an edge the square is
    /// cut to the triangle, and past the range from the plane or an edge it draws nothing.
    #[test]
    fn a_point_light_draws_its_square_on_a_triangle_clipped_to_it() {
        let floor =
            [Vec3::new(-100.0, -100.0, 0.0), Vec3::new(100.0, -100.0, 0.0), Vec3::new(0.0, 100.0, 0.0)];
        let disc = light_disc(floor, Vec3::new(0.0, 0.0, 3.0), 5.0);
        assert_eq!(disc.len(), 4, "{disc:?}");
        // Each within what the normalise is off by, 1.5 / 4096 of a unit.
        for (p, _) in &disc {
            assert!(
                (p.z).abs() < 3e-3 && (p.x.abs() - 4.0).abs() < 3e-3 && (p.y.abs() - 4.0).abs() < 3e-3,
                "{p:?}"
            );
        }
        // The first edge runs along y = −100, its outward normal −y: the first corner is on
        // that side, and (u, v) are 0 there.
        assert!(disc[0].0.y < 0.0 && disc[0].1 == [0.0, 0.0]);
        // From below the plane it lights the same.
        assert_eq!(light_disc(floor, Vec3::new(0.0, 0.0, -3.0), 5.0).len(), 4);
        assert!(light_disc(floor, Vec3::new(0.0, 0.0, 6.0), 5.0).is_empty(), "past the range from the plane");
        assert!(
            light_disc(floor, Vec3::new(0.0, -106.0, 1.0), 5.0).is_empty(),
            "past the range from an edge"
        );
        // Over the first edge the square is cut there: every corner within the triangle, and
        // the cut corners' v interpolated.
        let cut = light_disc(floor, Vec3::new(0.0, -101.0, 3.0), 5.0);
        assert!(!cut.is_empty() && cut.iter().all(|(p, _)| p.y >= -100.0 - 1e-4), "{cut:?}");
        assert!(cut.iter().any(|(_, uv)| uv[0] > 0.0 && uv[0] < 0.99));
    }

    /// The square lies as far off the triangle's plane as the normalise is off unit: under two of
    /// FINAL's flat faces about *The Epilogue*'s lamp, 45 m over them, it is 7 mm down on face
    /// 1699 and level to a tenth of that on 1698 (docs/11, "The disc's plane is off by the
    /// normalise's error").
    #[test]
    fn a_disc_lies_under_its_triangle_by_the_normalises_error() {
        let z = 102.117_65;
        let [a, b, c, d] = [
            [465.886_93, 206.627_67],
            [499.025_33, 249.512_66],
            [442.495_12, 214.424_94],
            [499.025_33, 210.526_3],
        ]
        .map(|[x, y]| Vec3::new(x, y, z));
        let lamp = Vec3::new(494.98, 262.06, 147.21);
        let down = |tri: [Vec3; 3]| {
            let disc = light_disc(tri, lamp, 95.0);
            assert_eq!(disc.len(), 3, "each is inside the square: {disc:?}");
            let level: Vec<f32> = disc.iter().map(|(p, _)| z - p.z).collect();
            assert!(level.iter().all(|h| (h - level[0]).abs() < 1e-4), "{level:?}");
            level[0]
        };
        let (dark, lit) = (down([a, b, c]), down([a, d, b]));
        assert!((dark - 0.0073).abs() < 5e-4, "{dark}");
        assert!(lit.abs() < 7e-4, "{lit}");
    }

    /// `hero_cannon`'s light: kind 5, a point light the shade emulates, its range lerped 30 → 3
    /// and its colour (3, 2, 0.05) → (0.5, 0.3, 0.01) over the window; a kind-7 light is kept
    /// with the flag that keeps the shade from drawing it.
    #[test]
    fn an_effects_light_is_where_its_window_puts_it() {
        let words = |kind: u32, pairs: &[(usize, f32)]| {
            let mut e = block(1, 224, &[(8, 0.0), (12, 1.0)], "");
            e.body[4..8].copy_from_slice(&kind.to_le_bytes());
            pairs.iter().fold(e, |e, &(at, v)| with_word(e, at, v.to_bits()))
        };
        let flash = words(
            5,
            &[
                (64, 3.0),
                (68, 2.0),
                (72, 0.05),
                (80, 0.5),
                (84, 0.3),
                (88, 0.01),
                (112, 30.0),
                (116, 3.0),
                (16, 1.0),
                (28, 1.0),
                (40, 1.0),
                (52, 1.0),
            ],
        );
        let lamp = words(7, &[(112, 7.0), (116, 7.0), (40, 1.0), (52, 1.0)]);
        let mut whole = effect(TIME_MANUAL, 0.0, 0, vec![flash, lamp]);
        Rc::get_mut(&mut whole).unwrap().header.scale = [1.0; 3];
        let mut fx =
            Instance::new(whole, Frame::along(Vec3::new(10.0, 0.0, 0.0), Vec3::X, 1.0), 1.0, 0.0, None, 1);
        fx.value = 0.5;
        let mut out = Vec::new();
        fx.lights(0.0, &mut out);
        assert_eq!(out.len(), 2);
        assert!((out[0].range - 16.5).abs() < 1e-4 && (out[0].colour.x - 1.75).abs() < 1e-5);
        assert!((out[0].position - Vec3::new(11.0, 0.0, 0.0)).length() < 1e-5, "{:?}", out[0].position);
        assert_eq!((out[0].flags, out[1].flags), (0, LIGHT_NOT_EMULATED));
    }

    /// A light block of `kind` on over the window `low`..`high`, pointing along x, with
    /// `floats` over the rest.
    fn light(kind: u32, (low, high): (f32, f32), floats: &[(usize, f32)]) -> Emitter {
        let mut e = block(1, 224, &[(8, low), (12, high), (40, 1.0), (52, 1.0)], "");
        e.body[4..8].copy_from_slice(&kind.to_le_bytes());
        floats.iter().fold(e, |e, &(at, v)| with_word(e, at, v.to_bits()))
    }

    fn lit(fx: &Instance, now_ms: f64) -> Vec<PointLight> {
        let mut out = Vec::new();
        fx.lights(now_ms, &mut out);
        out
    }

    /// The construction sphere's light, (5, 5, 10) with a colour jitter of (0.3, 0.3, 0.6) and
    /// -- an explosion's -- a range jitter: an update of a light that is on takes five draws
    /// from the lights' state, alpha, blue, green, red, range, each a uniform in ± half of its
    /// spread (`Effect.dll:0x1000f8c7`–`0x1000faf7`), adds the three colours and the range's to
    /// what the window gives, and holds them until 100 ms have passed (`0x100081a7`). A light
    /// outside its window takes no draw (`0x1000f75a`).
    #[test]
    fn a_lights_jitter_is_five_draws_an_update_and_holds_for_100_ms() {
        let colour = [(64, 5.0), (68, 5.0), (72, 10.0), (80, 5.0), (84, 5.0), (88, 10.0)];
        let spread = [(96, 0.3), (100, 0.3), (104, 0.6), (112, 10.0), (116, 10.0), (120, 2.0)];
        let on = light(5, (0.0, 1.0), &[&colour[..], &spread[..]].concat());
        let off = light(5, (0.6, 1.0), &[&colour[..], &spread[..]].concat());
        let mut whole = effect(TIME_MANUAL, 0.0, 0, vec![off, on]);
        Rc::get_mut(&mut whole).unwrap().header.scale = [1.0; 3];
        let mut fx = Instance::new(whole, Frame::along(Vec3::ZERO, Vec3::X, 1.0), 1.0, 0.0, None, 7);
        fx.value = 0.5;
        let still = lit(&fx, 0.0);
        assert_eq!(still.len(), 1, "the first light is outside its window");
        assert_eq!(
            (still[0].colour, still[0].range),
            (Vec3::new(5.0, 5.0, 10.0), 10.0),
            "no update, no draw"
        );

        let mut state = Rng::new(light_seed(7));
        let mut drawn = || {
            let _alpha = state.spread(0.0);
            let blue = state.spread(0.6);
            let green = state.spread(0.3);
            let red = state.spread(0.3);
            (Vec3::new(5.0 + red, 5.0 + green, 10.0 + blue), 10.0 + state.spread(2.0))
        };
        let first = drawn();
        fx.update(0.0);
        let a = lit(&fx, 0.0)[0];
        assert_eq!((a.colour, a.range), first, "the lit light takes the state's first five draws");
        assert!(a.colour != Vec3::new(5.0, 5.0, 10.0) && a.range != 10.0);
        assert!((a.colour - Vec3::new(5.0, 5.0, 10.0)).abs().cmple(Vec3::new(0.15, 0.15, 0.3)).all());
        assert!((a.range - 10.0).abs() <= 1.0);
        assert_ne!(a.colour.x - 5.0, a.colour.y - 5.0, "a draw for each channel, not one for all");

        fx.update(50.0);
        let held = lit(&fx, 50.0)[0];
        assert_eq!((held.colour, held.range), first, "held until the next update, 100 ms on");
        fx.update(100.0);
        let b = lit(&fx, 100.0)[0];
        assert_eq!((b.colour, b.range), drawn(), "then the next five");
        assert_ne!(b.colour, a.colour);
    }

    /// While its effect is drawn a light redraws its five on **every pass**: each draw sets the
    /// instance's flag `0x40` (`Effect.dll:0x10007de5`), which the next update takes as a
    /// deadline 50 ms on (`0x1000817a`) and passes before (`0x1000818e`). Drawn no longer, it
    /// keeps that pace to the deadline and then holds for 100 ms from the last update that went
    /// through (`0x100081a7`).
    #[test]
    fn a_drawn_lights_jitter_is_drawn_anew_every_pass() {
        // A pass every 17 ms, the whole milliseconds the game's clock counts in at 60 a second.
        let now = |pass: u32| f64::from(pass * 17);
        let block =
            light(5, (0.0, 1.0), &[(64, 5.0), (68, 5.0), (72, 10.0), (96, 0.3), (112, 10.0), (120, 2.0)]);
        let mut whole = effect(TIME_MANUAL, 0.0, 0, vec![block]);
        Rc::get_mut(&mut whole).unwrap().header.scale = [1.0; 3];
        let mut fx = Instance::new(whole, Frame::along(Vec3::ZERO, Vec3::X, 1.0), 1.0, 0.0, None, 3);
        fx.value = 0.5;
        let mut shown = Vec::new();
        for pass in 0..30 {
            if pass < 12 {
                fx.mark_drawn();
            }
            fx.update(now(pass));
            let l = lit(&fx, now(pass))[0];
            shown.push((l.colour, l.range));
        }
        let anew: Vec<usize> = (1..30).filter(|&p| shown[p] != shown[p - 1]).collect();
        // Drawn on passes 0 to 11; at 187 ms the last drawn update puts the deadline at 237, so
        // passes 12 and 13 (204, 221) go through and 14 (238) does not; then 100 ms on from 221.
        let every: Vec<usize> = (1..12).collect();
        assert_eq!(anew, [&every[..], &[12, 13, 19, 25]].concat(), "every drawn pass, then every 100 ms");
    }

    /// The range's jitter goes on before the frame's stretch, and a range that comes out not
    /// above 0 becomes 0.01 (`Effect.dll:0x1000faf7`–`0x1000fb8c`): a small range is kept as
    /// it is, where an earlier reading here held it to at least 0.01 before the stretch.
    #[test]
    fn a_range_not_above_0_becomes_a_hundredth() {
        let none = light(5, (0.0, 1.0), &[(112, 0.0), (116, 0.0)]);
        let small = light(5, (0.0, 1.0), &[(112, 0.004), (116, 0.004)]);
        let below = light(5, (0.0, 1.0), &[(112, -3.0), (116, -3.0)]);
        let mut whole = effect(TIME_MANUAL, 0.0, 0, vec![none, small, below]);
        Rc::get_mut(&mut whole).unwrap().header.scale = [1.0; 3];
        let fx = Instance::new(whole, Frame::along(Vec3::ZERO, Vec3::X, 2.0), 1.0, 0.0, None, 1);
        let ranges: Vec<f32> = lit(&fx, 0.0).iter().map(|l| l.range).collect();
        assert_eq!(ranges, [LIGHT_LEAST_RANGE, 0.008, LIGHT_LEAST_RANGE]);
    }

    /// `mineglow`'s light, blue (0, 0, 0.9) with the terms (0, 1, 1): the shade's lighter
    /// takes x + x² of it, x the share of the range left (`Ngi32.dll:0x10016678`), so it starts
    /// near twice the colour and is nothing at its range and past it; a vertex turned away
    /// takes nothing, and a gun's (0, 1, 0) falls in a straight line.
    #[test]
    fn a_light_falls_by_the_share_of_its_range_left_and_stops_there() {
        let glow =
            light(7, (0.0, 1.0), &[(72, 0.9), (88, 0.9), (112, 7.0), (116, 7.0), (128, 1.0), (132, 1.0)]);
        let flash = light(5, (0.0, 1.0), &[(64, 3.0), (80, 3.0), (112, 30.0), (116, 30.0), (128, 1.0)]);
        let mut whole = effect(TIME_MANUAL, 0.0, 0, vec![glow, flash]);
        Rc::get_mut(&mut whole).unwrap().header.scale = [1.0; 3];
        let fx =
            Instance::new(whole, Frame::along(Vec3::new(0.0, 0.0, 3.0), Vec3::X, 1.0), 1.0, 0.0, None, 1);
        let out = lit(&fx, 0.0);
        assert_eq!((out[0].attenuation, out[1].attenuation), ([0.0, 1.0, 1.0], [0.0, 1.0, 0.0]));
        // 3.5 below the light, half its range: x = 0.5, so 0.5 + 0.25 of the colour.
        let under = out[0].diffuse_at(Vec3::new(0.0, 0.0, -0.5), Vec3::Z);
        assert!((under - Vec3::new(0.0, 0.0, 0.9 * 0.75)).length() < 1e-6, "{under}");
        let close = out[0].diffuse_at(Vec3::new(0.0, 0.0, 2.93), Vec3::Z);
        assert!((close.z - 0.9 * (0.99 + 0.99 * 0.99)).abs() < 1e-4, "near twice the colour: {close}");
        assert_eq!(out[0].diffuse_at(Vec3::ZERO, Vec3::NEG_Z), Vec3::ZERO, "turned away");
        assert_eq!(out[0].diffuse_at(Vec3::new(7.0, 0.0, 3.0), Vec3::NEG_X), Vec3::ZERO, "at its range");
        assert_eq!(out[0].diffuse_at(Vec3::new(7.5, 0.0, 3.0), Vec3::NEG_X), Vec3::ZERO, "past it");
        // The flash, 15 from a face square to it: half of its range of 30 left.
        let lit = out[1].diffuse_at(Vec3::new(0.0, 0.0, -12.0), Vec3::Z);
        assert!((lit.x - 1.5).abs() < 1e-5, "{lit}");
    }

    /// A building's light glows (`glow_y` and its kin) grow 0.2 → 9 over their window, and a
    /// type-4 sprite runs that on the window's progress times the eye's distance in the frame's
    /// units over its `+200`, 500 (`Effect.dll:0x100109b0`): from 50 units it is 1.08 across,
    /// from 1000 its full 9. C03 M02's generator ball, read as a type 3, drew 60 m wide.
    #[test]
    fn a_type_4_glow_grows_with_the_eyes_distance_in_its_frame() {
        let glow = block(4, 204, &[(32, 0.0), (36, 1.0), (20, 1.0), (24, 1.0), (28, 1.0), (200, 500.0)], "G");
        let glow = [(100, 0.2), (104, 0.2), (108, 0.2), (112, 9.0), (116, 9.0), (120, 9.0)]
            .into_iter()
            .fold(glow, |e, (at, v): (usize, f32)| with_word(e, at, v.to_bits()));
        // One control point named three times, its direction 2 long: distances in its frame halve.
        let point = (Vec3::new(0.0, 0.0, 30.0), Vec3::new(0.0, 0.0, 2.0));
        let mut whole = effect(TIME_MANUAL, 0.0, 0, vec![glow]);
        Rc::get_mut(&mut whole).unwrap().header.scale = [1.0; 3];
        let mut fx = Instance::new(whole, Frame::from_points([point; 3]), 1.0, 0.0, None, 1);
        fx.value = 1.0;
        let width = |eye: Vec3| {
            let mut out = Vec::new();
            fx.sprites_from(0.0, Some(eye), true, &mut out);
            out[0].width
        };
        let near = width(Vec3::new(100.0, 0.0, 30.0));
        assert!((near - 1.08 * 2.0).abs() < 1e-3, "50 frame units off: {near}");
        assert!((width(Vec3::new(2000.0, 0.0, 30.0)) - 9.0 * 2.0).abs() < 1e-3, "past 500 it is whole");
        let mut out = Vec::new();
        fx.sprites(0.0, true, &mut out);
        assert!((out[0].width - 18.0).abs() < 1e-3, "with no eye the window's progress stands");
        // The instance's scale is in its matrix, so it divides the distance as the frame's
        // length does: asked for at half the size, the eye is twice as far in its units.
        fx.scale = 0.5;
        let mut out = Vec::new();
        fx.sprites_from(0.0, Some(Vec3::new(100.0, 0.0, 30.0)), true, &mut out);
        let size = 0.2 + 8.8 * (100.0 / 500.0);
        assert!((out[0].width - size * 2.0 * 0.5).abs() < 1e-3, "{}", out[0].width);
    }

    #[test]
    fn a_sprite_fades_from_its_start_to_its_end_by_progress_to_its_power_and_zero_draws_nothing() {
        let glow = block(3, 200, &[(32, 0.0), (36, 1.0), (20, 0.8), (24, 0.0), (28, 2.0), (100, 1.0)], "G");
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut fx = Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![glow]), frame, 1.0, 0.0, None, 1);
        let mut out = Vec::new();
        for (t, alpha) in [(0.0, 0.8), (0.5, 0.6), (1.0 - 1e-6, 0.0)] {
            fx.value = t;
            out.clear();
            fx.sprites(0.0, true, &mut out);
            assert!((out[0].alpha - alpha).abs() < 1e-5, "t {t}: {}", out[0].alpha);
        }
        fx.value = 1.0;
        out.clear();
        fx.sprites(0.0, true, &mut out);
        assert!(out.is_empty(), "the fade reaches 0 at the window's end and draws nothing");
    }

    #[test]
    fn an_impact_runs_once_and_deletes_itself_at_the_end() {
        let burst = block(
            7,
            208,
            &[
                (20, 0.0),
                (24, 0.6),
                (8, 1.0),
                (12, 0.0),
                (16, 1.0),
                (28, 0.5),
                (56, 3.0),
                (92, 0.1),
                (104, 0.3),
            ],
            "splash6",
        );
        let burst = with_word(with_word(burst, 36, 2), 40, 2);
        let fx = Instance::new(
            effect(TIME_ONCE, 1.5, FX_DELETE_AT_END, vec![burst]),
            Frame::along(Vec3::ZERO, Vec3::Z, 1.0),
            10.0,
            0.0,
            None,
            7,
        );
        let mut out = Vec::new();
        fx.sprites(150.0, false, &mut out);
        assert_eq!(out.len(), 2, "the second group of two leaves a quarter through the window");
        out.clear();
        fx.sprites(300.0, false, &mut out);
        assert_eq!(out.len(), 4, "two by two particles early in their life");
        assert!(out.iter().all(|s| s.alpha < 1.0 && s.alpha > 0.0));
        assert!(!fx.finished(1000.0) && fx.finished(1500.0));
        out.clear();
        fx.sprites(1000.0, false, &mut out);
        assert!(out.is_empty(), "past the burst's share of the window");
    }

    #[test]
    fn a_sound_plays_once_each_time_its_trigger_is_crossed() {
        let shot = block(2, 148, &[(8, 0.01), (12, 1.0), (64, 10.0), (68, 80.0)], "h_fire_cannon.wav");
        let frame = Frame::along(Vec3::ONE, Vec3::X, 1.0);
        let mut fx = Instance::new(effect(TIME_POINT, 0.0, 0, vec![shot]), frame, 1.0, 0.0, None, 1);
        assert!(heard(&mut fx, 0.0).is_empty(), "t 0 is short of 0.01");
        fx.value = 0.5;
        let cues = heard(&mut fx, 10.0);
        assert_eq!(cues.len(), 1);
        assert_eq!((cues[0].position, cues[0].near, cues[0].far), (Vec3::ONE, 10.0, 80.0));
        fx.value = 1.0;
        assert!(heard(&mut fx, 20.0).is_empty(), "already past");
        fx.value = 0.0;
        assert!(heard(&mut fx, 30.0).is_empty());
        fx.value = 0.5;
        assert_eq!(heard(&mut fx, 40.0).len(), 1, "the next stroke");
        // While it may still play, each update says where it is now.
        fx.frame.origin = Vec3::new(5.0, 0.0, 0.0);
        let moves: Vec<Cue> = fx.cues(50.0).into_iter().filter(|c| c.kind == CueKind::Move).collect();
        assert_eq!(moves.len(), 1);
        assert_eq!((moves[0].position, moves[0].key, moves[0].far), (Vec3::new(5.0, 0.0, 0.0), (0, 0), 80.0));
    }

    /// A sound stands where its block's +16 puts it in the instance's frame, scaled with the
    /// instance (`Effect.dll:0x10013023`–`0x100130d7`), and not on the frame's origin: the hero's
    /// breath, (0, −3, 0) on a frame whose second axis is the turret's up, stands 3 m under the
    /// mouth, as the 23 loops that carry the same place do 3 m down theirs (docs/11, "How a
    /// sound is heard").
    #[test]
    fn a_sound_stands_where_its_block_puts_it_in_the_frame_and_moves_with_it() {
        let breath = with_word(
            block(
                2,
                148,
                &[(8, 0.0), (12, 1.0), (20, -3.0), (32, -3.0), (64, 1.0), (68, 4.0)],
                "H_breath.wav",
            ),
            4,
            2,
        );
        let mouth = Vec3::new(10.0, 20.0, 14.0);
        let frame = Frame::from_points([(mouth, Vec3::X), (mouth, Vec3::Z), (mouth, -Vec3::Y)]);
        // The helper's header scale is 0.1: a size of 10 makes the instance's 1.
        let mut fx = Instance::new(effect(TIME_POINT, 0.0, 0, vec![breath]), frame, 10.0, 0.0, None, 1);
        fx.value = 0.5;
        let cues = heard(&mut fx, 0.0);
        assert_eq!(cues.len(), 1);
        assert_eq!((cues[0].kind, cues[0].position), (CueKind::Loop, Vec3::new(10.0, 20.0, 11.0)));
        // Twice the size, twice as far; and each update says where it is now.
        fx.scale = 2.0;
        fx.frame.origin = Vec3::new(10.0, 25.0, 14.0);
        let moves: Vec<Cue> = fx.cues(10.0).into_iter().filter(|c| c.kind == CueKind::Move).collect();
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].position, Vec3::new(10.0, 25.0, 8.0));
    }

    #[test]
    fn an_effect_flagged_to_start_off_neither_draws_nor_sounds_until_switched_on() {
        let burst = block(7, 208, &[(20, 0.0), (24, 1.0), (8, 1.0), (12, 0.2), (16, 2.0), (28, 1.0)], "fire");
        let smoke = with_word(with_word(burst, 36, 3), 40, 5);
        let chime = block(2, 148, &[(8, 0.1), (12, 1.0), (64, 1.0), (68, 10.0)], "chime.wav");
        let mut e = effect(TIME_MANUAL, 0.0, 0, vec![smoke, chime]);
        Rc::get_mut(&mut e).unwrap().header.flags |= FX_START_OFF;
        let mut fx = Instance::new(e, Frame::along(Vec3::ZERO, Vec3::X, 1.0), 1.0, 0.0, None, 1);
        fx.value = 0.5;
        let mut out = Vec::new();
        fx.sprites(0.0, true, &mut out);
        assert!(!fx.on && out.is_empty() && heard(&mut fx, 0.0).is_empty());
        fx.on = true;
        fx.sprites(10.0, true, &mut out);
        assert!(!out.is_empty() && heard(&mut fx, 10.0).len() == 1);
    }

    #[test]
    fn a_one_shot_that_sat_at_one_plays_again_on_the_way_down_and_a_loop_plays_inside_its_window() {
        // An arm's sound: a trigger of 0.15. Out to exactly 1, then folding.
        let arm = block(2, 148, &[(8, 0.15), (12, 1.0), (64, 2.0), (68, 20.0)], "H_gh_cannon.wav");
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut fx = Instance::new(effect(TIME_POINT, 0.0, 0, vec![arm]), frame, 1.0, 0.0, None, 1);
        fx.value = 0.5;
        assert_eq!(heard(&mut fx, 0.0).len(), 1, "unfolding past 0.15");
        fx.value = 1.0;
        assert!(heard(&mut fx, 10.0).is_empty(), "out: 1 is taken as 0");
        fx.value = 0.9;
        assert_eq!(heard(&mut fx, 20.0).len(), 1, "folding: from 0 past 0.15 again");
        fx.value = 0.5;
        assert!(heard(&mut fx, 30.0).is_empty());
        // Folded from short of 1: silent.
        fx.value = 0.8;
        heard(&mut fx, 40.0);
        fx.value = 0.3;
        assert!(heard(&mut fx, 50.0).is_empty());

        let breath =
            with_word(block(2, 148, &[(8, 0.2), (12, 0.8), (64, 1.0), (68, 4.0)], "H_breath.wav"), 4, 2);
        let mut fx = Instance::new(effect(TIME_POINT, 0.0, 0, vec![breath]), frame, 1.0, 0.0, None, 1);
        fx.id = 7;
        fx.value = 0.1;
        assert!(heard(&mut fx, 0.0).is_empty());
        fx.value = 0.5;
        let start = heard(&mut fx, 10.0);
        assert_eq!((start.len(), start[0].kind, start[0].key), (1, CueKind::Loop, (7, 0)));
        assert!(heard(&mut fx, 20.0).is_empty(), "still playing");
        fx.value = 0.9;
        assert_eq!(heard(&mut fx, 30.0)[0].kind, CueKind::Stop);
        fx.value = 0.5;
        heard(&mut fx, 40.0);
        assert_eq!(fx.silence()[0].kind, CueKind::Stop, "the instance goes");

        let mut quiet = Instance::new(fx.effect.clone(), frame, 1.0, 0.0, None, 1);
        quiet.silent = true;
        quiet.value = 0.5;
        assert!(heard(&mut quiet, 10.0).is_empty(), "a silent instance starts no loop");
    }

    /// A building ambience: `f_bunk_sfx`'s loop over the whole of a one-second mode-2 time.
    #[test]
    fn a_loop_over_the_whole_of_a_looping_time_plays_on_through_the_wrap() {
        let hum =
            with_word(block(2, 148, &[(8, 0.001), (12, 1.0), (64, 5.0), (68, 28.0)], "f_bunk.wav"), 4, 2);
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut fx = Instance::new(effect(TIME_LOOP, 1.0, 0, vec![hum]), frame, 1.0, 0.0, None, 1);
        assert!(heard(&mut fx, 0.0).is_empty(), "t 0 is short of 0.001");
        assert_eq!(heard(&mut fx, 500.0)[0].kind, CueKind::Loop);
        for tick in 1..=180 {
            let cues = heard(&mut fx, f64::from(tick) * 1000.0 / 60.0);
            assert!(cues.is_empty(), "nothing at tick {tick}: {cues:?}");
        }

        // A loop that gives up the end of its time is still stopped there and started again.
        let half =
            with_word(block(2, 148, &[(8, 0.0), (12, 0.5), (64, 5.0), (68, 28.0)], "f_bunk.wav"), 4, 2);
        let mut fx = Instance::new(effect(TIME_LOOP, 1.0, 0, vec![half]), frame, 1.0, 0.0, None, 1);
        assert_eq!(heard(&mut fx, 0.0)[0].kind, CueKind::Loop);
        assert_eq!(heard(&mut fx, 600.0)[0].kind, CueKind::Stop);
        assert_eq!(heard(&mut fx, 1100.0)[0].kind, CueKind::Loop);
    }

    #[test]
    fn a_bursts_count_is_its_two_words_multiplied_and_its_fade_is_shaped_by_its_power() {
        // +16 was once read as the count: here it is the fade's power, 2.
        let burst = block(7, 208, &[(20, 0.0), (24, 1.0), (8, 1.0), (12, 0.2), (16, 2.0), (28, 1.0)], "fire");
        let burst = with_word(with_word(burst, 36, 3), 40, 5);
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut fx = Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![burst]), frame, 1.0, 0.0, None, 3);
        fx.value = 0.5;
        let mut out = Vec::new();
        fx.sprites(0.0, false, &mut out);
        assert_eq!(out.len(), 15);
        // 1 + (0.2 − 1) × 0.5²
        assert!(out.iter().all(|s| (s.alpha - 0.8).abs() < 1e-5), "{}", out[0].alpha);
    }

    #[test]
    fn a_channels_two_ends_are_lerped_per_axis_by_the_progress_raised_to_that_axiss_exponent() {
        // A sprite moving (0,0,0) → (4,4,4) and growing 1 → 3 on its first axis, with the
        // position's exponents (1, 2, 0.5) and the size's 2 (`0x100106f6`, `0x10010784`).
        let sprite = block(
            3,
            200,
            &[
                (32, 0.0),
                (36, 1.0),
                (20, 1.0),
                (24, 1.0),
                (28, 1.0),
                (52, 4.0),
                (56, 4.0),
                (60, 4.0),
                (68, 2.0),
                (72, 0.5),
                (100, 1.0),
                (104, 1.0),
                (108, 1.0),
                (112, 3.0),
                (116, 3.0),
                (120, 3.0),
                (124, 2.0),
                (128, 2.0),
                (132, 2.0),
            ],
            "flash",
        );
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        // The header's scale is 0.1, so a size of 10 puts the instance at scale 1.
        let mut fx = Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![sprite]), frame, 10.0, 0.0, None, 1);
        fx.value = 0.25;
        let mut out = Vec::new();
        fx.sprites(0.0, false, &mut out);
        assert_eq!(out.len(), 1);
        // x straight, y by 0.25² = 0.0625, z by sqrt(0.25) = 0.5; the size by 0.25².
        assert!((out[0].centre - Vec3::new(1.0, 0.25, 2.0)).length() < 1e-4, "{:?}", out[0].centre);
        assert!((out[0].width - (1.0 + 2.0 * 0.0625)).abs() < 1e-5, "{}", out[0].width);

        // An exponent of exactly 1.0 is taken straight, and every axis of 3518 of the 3571
        // shipped drawing blocks carries it.
        assert_eq!(shaped(0.25, [1.0, 1.0, 1.0]), Vec3::splat(0.25));
    }

    #[test]
    fn a_bursts_particle_runs_44_to_56_in_place_and_92_to_104_in_size_over_its_life() {
        // One particle, no jitter (+68 and +116 left at 0), running to (2, 0, 0) and from
        // 1 to 5 in size over a life of +28 = 1.
        let e = block(
            7,
            208,
            &[
                (20, 0.0),
                (24, 1.0),
                (28, 1.0),
                (8, 1.0),
                (12, 1.0),
                (16, 1.0),
                (56, 2.0),
                (92, 1.0),
                (96, 1.0),
                (100, 1.0),
                (104, 5.0),
                (108, 5.0),
                (112, 5.0),
            ],
            "fire",
        );
        let burst = with_word(with_word(e, 36, 1), 40, 1);
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut fx = Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![burst]), frame, 10.0, 0.0, None, 7);
        let mut out = Vec::new();
        for (age, x, width) in [(0.0, 0.0, 1.0), (0.5, 1.0, 3.0), (1.0, 2.0, 5.0)] {
            fx.value = age;
            out.clear();
            fx.sprites(0.0, false, &mut out);
            assert_eq!(out.len(), 1);
            assert!((out[0].centre.x - x).abs() < 1e-5, "{} at {age}", out[0].centre.x);
            assert!((out[0].width - width).abs() < 1e-5, "{} at {age}", out[0].width);
        }
    }

    /// A burst is +36 groups of +40 particles, and group *i* leaves (1 − +28) × *i* ÷ +36 of
    /// the way through the window (`Effect.dll:0x1000118a`): four groups living half the
    /// window leave at 0, 0.125, 0.25 and 0.375, each (progress − that) ÷ 0.5 old.
    #[test]
    fn a_bursts_groups_leave_one_after_another_and_a_type_7_group_is_gone_at_an_age_of_1() {
        let floats = [
            (20, 0.0),
            (24, 1.0),
            (28, 0.5),
            (8, 1.0),
            (12, 1.0),
            (16, 1.0),
            (56, 8.0),
            (92, 1.0),
            (104, 1.0),
        ];
        let burst = |kind| with_word(with_word(block(kind, 208, &floats, "fire"), 36, 4), 40, 2);
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let xs = |kind: u8, p: f32| {
            let mut fx =
                Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![burst(kind)]), frame, 10.0, 0.0, None, 3);
            fx.value = p;
            let mut out = Vec::new();
            fx.sprites(0.0, false, &mut out);
            out.iter().map(|s| s.centre.x).collect::<Vec<f32>>()
        };
        let close = |got: &[f32], want: &[f32]| {
            got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4)
        };
        assert_eq!(burst_spawn(0.5, 3, 4), 0.375);
        assert!(close(&xs(7, 0.0), &[0.0, 0.0]), "only the first group is out: {:?}", xs(7, 0.0));
        // At 0.25 three are: 0.5, 0.25 and 0 old, 8 × that along x, two particles each.
        assert!(close(&xs(7, 0.25), &[4.0, 4.0, 2.0, 2.0, 0.0, 0.0]), "{:?}", xs(7, 0.25));
        // At 0.6 the first group is 1.2 old and gone; the others are 0.95, 0.7 and 0.45.
        assert!(close(&xs(7, 0.6), &[7.6, 7.6, 5.6, 5.6, 3.6, 3.6]), "{:?}", xs(7, 0.6));
        assert!(xs(7, 0.9).is_empty(), "the last group, out at 0.375, is gone at 0.875");
        // Type 10's groups are not dropped at 1: its debris flies on while the window is open.
        let on = xs(10, 0.9);
        assert_eq!(on.len(), 8);
        assert!((on[0] - 8.0 * 1.8).abs() < 1e-4, "{on:?}");
    }

    /// A burst's particle in mode 0, a `+4` of anything but 1 (`Effect.dll:0x100019d0`), faces
    /// the eye in the instance's frame and comes out stretched by its size along that frame's
    /// axes (`0x10001698`-`0x100016a4`): one sized (8, 10, 5) on a frame about the world's x is
    /// 10 across and 5 tall seen down x, and 8 across seen along y -- never a streak of 8 along x,
    /// which seen down x showed nothing of its length.
    #[test]
    fn a_bursts_particle_faces_the_eye_in_its_frame_stretched_by_its_size() {
        let floats = [
            (20, 0.0),
            (24, 1.0),
            (28, 1.0),
            (8, 1.0),
            (12, 1.0),
            (16, 1.0),
            (92, 8.0),
            (96, 10.0),
            (100, 5.0),
            (104, 8.0),
            (108, 10.0),
            (112, 5.0),
        ];
        let burst = with_word(with_word(block(7, 208, &floats, "smoke"), 36, 1), 40, 1);
        for mode in [0, 2] {
            let burst = with_word(burst.clone(), SPRITE_MODE_AT, mode);
            let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
            let seen = |eye: Vec3| drawn(vec![burst.clone()], frame, Some(eye))[0].matrix.expect("turned");
            let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
            let [across, up, _] = seen(Vec3::new(-100.0, 0.0, 0.0));
            // On `Frame::along`'s x the second axis is y and the third z.
            assert!(close(across.length(), 10.0) && close(across.z, 0.0), "{across:?}");
            assert!(close(up.length(), 5.0) && close(up.z.abs(), 5.0), "{up:?}");
            let [across, up, _] = seen(Vec3::new(0.0, -100.0, 0.0));
            assert!(close(across.length(), 8.0) && close(across.z, 0.0), "{across:?}");
            assert!(close(up.length(), 5.0), "{up:?}");
        }
    }

    /// A burst's particle in mode 3, a `+4` of 1, is a streak along the way it went since its
    /// last draw, its size's x along that way and its y across it, whichever way it lies in the
    /// frame (`Effect.dll:0x10009575`, `0x100098ab`); its first draw points it away from the
    /// world's origin, where its constructor leaves it.
    #[test]
    fn a_burst_of_streaks_lies_along_its_particles_travel_and_not_along_its_frame() {
        let floats = [
            (20, 0.0),
            (24, 1.0),
            (28, 1.0),
            (8, 1.0),
            (12, 1.0),
            (16, 1.0),
            // Going out sideways, along the frame's second axis.
            (60, 40.0),
            (80, 1.0),
            (84, 1.0),
            (88, 1.0),
            (92, 4.0),
            (96, 1.0),
            (100, 1.0),
            (104, 4.0),
            (108, 1.0),
            (112, 1.0),
        ];
        let block = with_word(with_word(block(7, 208, &floats, "splash6"), 36, 1), 40, 1);
        let made = |fall: f32| {
            let block = with_word(block.clone(), SPRITE_MODE_AT, 1);
            let block = with_word(block, BURST_FALL_AT, fall.to_bits());
            let mut whole = effect(TIME_ONCE, 1.0, 0, vec![block]);
            Rc::get_mut(&mut whole).unwrap().header.scale = [1.0; 3];
            Instance::new(whole, Frame::along(Vec3::new(500.0, 0.0, 0.0), Vec3::X, 1.0), 1.0, 0.0, None, 1)
        };
        let eye = Vec3::new(470.0, 20.0, 0.0);
        let streak = |fx: &Instance, ms: f64| {
            let mut out = Vec::new();
            fx.sprites_from(ms, Some(eye), true, &mut out);
            assert_eq!(out.len(), 1);
            out[0].matrix.expect("turned")
        };
        let step = |fx: &mut Instance, ms: f64| {
            fx.update(ms);
            fx.drawn_at(ms, &[0]);
        };
        let mut flat = made(0.0);
        step(&mut flat, 0.0);
        // Drawn first at (500, 0, 0), and pointed away from (0, 0, 0).
        assert!((streak(&flat, 0.0)[0] - Vec3::X * 4.0).length() < 1e-4, "{:?}", streak(&flat, 0.0));
        step(&mut flat, 100.0);
        let [along, across, _] = streak(&flat, 100.0);
        assert!((along - Vec3::Y * 4.0).length() < 1e-4, "{along:?}");
        // One across it, square to the way to the eye.
        let view = eye - Vec3::new(500.0, 4.0, 0.0);
        assert!((across.length() - 1.0).abs() < 1e-4 && across.dot(view).abs() < 1e-3, "{across:?}");
        // A second draw at the same time, and one asked for before its draw, keep the way it went.
        flat.drawn_at(100.0, &[0]);
        assert!((streak(&flat, 100.0)[0] - Vec3::Y * 4.0).length() < 1e-4);
        assert!((streak(&flat, 150.0)[0] - Vec3::Y * 4.0).length() < 1e-4);
        // One that falls noses down: over the tenth of a second to 0.5 s it goes 4 m out and
        // 5 x (0.5^2 - 0.4^2) = 0.45 m down.
        let mut falling = made(1.0);
        for ms in (0..=500).step_by(100) {
            step(&mut falling, f64::from(ms));
        }
        let [along, ..] = streak(&falling, 500.0);
        assert!((along - Vec3::new(0.0, 4.0, -0.45).normalize() * 4.0).length() < 1e-2, "{along:?}");
    }

    /// A burst's +140 is a fall (`Effect.dll:0x1000120a`, `0x10001507`): each group drops by
    /// +140 × gravity ÷ 2 × the square of the seconds it has been out, in the world's z.
    #[test]
    fn a_bursts_group_falls_by_its_block_s_140_times_half_gravity_times_its_seconds_out_squared() {
        let floats = [
            (20, 0.0),
            (24, 1.0),
            (28, 0.5),
            (8, 1.0),
            (12, 1.0),
            (16, 1.0),
            (92, 1.0),
            (104, 1.0),
            (BURST_FALL_AT, 1.5),
        ];
        let debris = with_word(with_word(block(10, 208, &floats, "gibs"), 36, 2), 40, 1);
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        // A four-second effect: the second group leaves at 0.25 of it, a second in.
        let mut fx = Instance::new(effect(TIME_ONCE, 4.0, 0, vec![debris]), frame, 10.0, 0.0, None, 3);
        for ms in (0..=2000).step_by(100) {
            fx.update(f64::from(ms));
            fx.drawn_at(f64::from(ms), &[0]);
        }
        let mut out = Vec::new();
        fx.sprites(2000.0, false, &mut out);
        let zs: Vec<f32> = out.iter().map(|s| s.centre.z).collect();
        // 1.5 × 10 ÷ 2 = 7.5 a second squared. The first group has been out two seconds; the
        // second one and the step of 0.1 s that brought it out, which its clock takes whole.
        assert_eq!(zs.len(), 2);
        assert!((zs[0] + 7.5 * 4.0).abs() < 1e-2 && (zs[1] + 7.5 * 1.21).abs() < 1e-2, "{zs:?}");
    }

    /// The fall's clock is stepped by the draw (`Effect.dll:0x10001525`), which reaches the
    /// emitters only for an instance in view and under level 8: a burst not drawn stands still,
    /// and one the water's mirror draws as well takes the step twice.
    #[test]
    fn a_bursts_fall_stands_still_while_it_is_not_drawn_and_goes_twice_as_far_where_the_mirror_draws_it_too()
    {
        let floats = [
            (20, 0.0),
            (24, 1.0),
            (28, 0.5),
            (8, 1.0),
            (12, 1.0),
            (16, 1.0),
            (92, 1.0),
            (BURST_FALL_AT, 1.0),
        ];
        let debris = with_word(with_word(block(10, 208, &floats, "gibs"), 36, 1), 40, 1);
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let made =
            || Instance::new(effect(TIME_ONCE, 4.0, 0, vec![debris.clone()]), frame, 1.0, 0.0, None, 3);
        let z = |fx: &Instance, ms: f64| {
            let mut out = Vec::new();
            fx.sprites(ms, false, &mut out);
            out[0].centre.z
        };
        let (mut seen, mut unseen, mut mirrored) = (made(), made(), made());
        let mut level_0 = z(&seen, 0.0);
        for ms in (0..=1000).step_by(50) {
            let ms = f64::from(ms);
            for fx in [&mut seen, &mut unseen, &mut mirrored] {
                fx.update(ms);
            }
            seen.drawn_at(ms, &[0]);
            unseen.drawn_at(ms, &[]);
            mirrored.drawn_at(ms, &[2, 0]);
            if ms == 0.0 {
                level_0 = z(&seen, 0.0);
            }
        }
        // A second out at 1 × 10 ÷ 2 = 5 a second squared: 5 m down; drawn twice a frame, two
        // seconds on its clock, 20 m; never drawn, where it left.
        let fell = |fx: &Instance| level_0 - z(fx, 1000.0);
        assert!((fell(&seen) - 5.0).abs() < 1e-3, "{}", fell(&seen));
        assert!((fell(&mirrored) - 20.0).abs() < 1e-3, "{}", fell(&mirrored));
        assert_eq!(fell(&unseen), 0.0);
        // An instance drawn again after a spell unseen takes only the steps since the frame
        // before: the game's next update replaces its step.
        unseen.update(1050.0);
        unseen.drawn_at(1050.0, &[0]);
        assert!((z(&unseen, 1050.0) - (level_0 - 5.0 * 0.05 * 0.05)).abs() < 1e-4);
    }

    /// A lump turns by its own small angle at each call of its slot 0 (`Effect.dll:0x1000bc49`),
    /// which the draw makes only for a particle its level lets through (`0x100015eb`): a
    /// tetrahedron of the `0x20` table, detail 1, turns at levels 0 and 1 and stands at 2.
    #[test]
    fn a_lump_turns_once_at_each_draw_its_level_lets_it_through_and_not_by_the_clock() {
        // Table 0x20 draws a rod or a plate under 1/16, both spinning, detail 3; over it a
        // tetrahedron, which does not spin. Find a seed whose first lump spins.
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let block = debris_block(1, 0x10);
        let corners = |fx: &Instance| {
            let mut out = Vec::new();
            fx.sprites(100.0, false, &mut out);
            out[0].facets[0].corners
        };
        let spinning = (0..200u32)
            .map(|seed| {
                Instance::new(effect(TIME_ONCE, 4.0, 0, vec![block.clone()]), frame, 1.0, 0.0, None, seed)
            })
            .find(|fx| {
                let mut out = Vec::new();
                fx.sprites(100.0, false, &mut out);
                out[0].facets.len() > 4
            })
            .expect("an octahedron or larger among 200 seeds");
        let mut fx = spinning.clone();
        fx.update(0.0);
        fx.update(100.0);
        let still = corners(&fx);
        // Updates alone, however long, do not turn it.
        assert_eq!(corners(&fx), still);
        // A draw at level 0 does.
        fx.drawn_at(100.0, &[0]);
        let once = corners(&fx);
        assert_ne!(once, still);
        // Three draws at a level past every shape's detail do not.
        fx.drawn_at(100.0, &[7, 7, 7]);
        assert_eq!(corners(&fx), once);
        // Two draws in one frame turn it as two frames of one draw do.
        let (mut a, mut b) = (spinning.clone(), spinning);
        a.drawn_at(100.0, &[0, 0]);
        b.drawn_at(100.0, &[0]);
        b.drawn_at(100.0, &[0]);
        assert_eq!(corners(&a), corners(&b));
    }

    /// The probe that drew `splash5` alone swapped a running `exp_b_be`'s effect for its first
    /// emitter, and the update indexed the six-emitter list its bursts were made from: "the len
    /// is 1 but the index is 3", the `L22` lumps' burst. An effect swapped for a shorter one now
    /// leaves the streams, bursts and sounds it does not hold alone.
    #[test]
    fn an_instance_whose_effect_is_cut_to_its_first_emitter_updates_draws_and_sounds_without_the_rest() {
        let floats = [
            (20, 0.0),
            (24, 1.0),
            (28, 0.5),
            (8, 1.0),
            (12, 1.0),
            (16, 1.0),
            (92, 1.0),
            (BURST_FALL_AT, 1.0),
        ];
        let lumps = with_word(with_word(block(10, 208, &floats, "L22"), 36, 2), 40, 3);
        let star =
            block(3, 200, &[(32, 0.0), (36, 0.2), (20, 1.0), (24, 1.0), (28, 1.0), (100, 1.0)], "splash5");
        let whole = effect(TIME_ONCE, 2.5, 0, vec![star, lumps]);
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut fx = Instance::new(whole.clone(), frame, 1.0, 0.0, None, 3);
        fx.update(0.0);
        let mut cut = (*whole).clone();
        cut.emitters.truncate(1);
        fx.effect = Rc::new(cut);
        for ms in [16.0, 33.0, 50.0] {
            fx.update(ms);
            fx.drawn_at(ms, &[0]);
            let _ = fx.cues(ms);
        }
        let mut out = Vec::new();
        fx.sprites(50.0, false, &mut out);
        assert!(out.iter().all(|s| s.material == "splash5" && s.facets.is_empty()), "{out:?}");
        assert!(fx.silence().is_empty());
    }

    /// A debris block of one group of `each` particles, living a quarter of its window, fading
    /// 1 → 0 by the power 4 as 111 of the 160 do, and growing from 0.1 to 9 as none does.
    fn debris_block(each: u32, table: u32) -> Emitter {
        let floats = [
            (20, 0.0),
            (24, 1.0),
            (28, 0.25),
            (8, 1.0),
            (12, 0.0),
            (16, 4.0),
            (92, 0.1),
            (96, 0.1),
            (100, 0.1),
            (104, 9.0),
            (108, 9.0),
            (112, 9.0),
        ];
        with_word(with_word(with_word(block(10, 208, &floats, "gibs"), 36, 1), 40, each), 4, table)
    }

    #[test]
    fn a_lump_past_its_life_is_whole_where_its_fade_has_gone_under_0_and_it_keeps_its_size() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let fx =
            Instance::new(effect(TIME_ONCE, 4.0, 0, vec![debris_block(5, 0x10)]), frame, 1.0, 0.0, None, 3);
        let at = |ms: f64| {
            let mut out = Vec::new();
            fx.sprites(ms, false, &mut out);
            out
        };
        // A second in it is at the age of 1, and three seconds in it is 3 old, 1 - 3^4 = -80.
        let (young, old) = (at(200.0), at(3000.0));
        assert_eq!((young.len(), old.len()), (5, 5), "a type-10 group is not dropped at 1");
        assert!(old.iter().all(|s| s.alpha == 1.0 && !s.facets.is_empty()), "the draw reads no fade");
        // Nothing of the +104 of 9 reaches it: its extent stays that of the +92 of 0.1.
        let extent = |s: &Sprite| {
            s.facets.iter().flat_map(|f| f.corners).map(|c| c.distance(s.centre)).fold(0.0, f32::max)
        };
        for (y, o) in young.iter().zip(&old) {
            assert!((extent(y) - extent(o)).abs() < 1e-3, "{} {}", extent(y), extent(o));
            assert!(extent(o) < 0.1 * 3.0 * 1.5 * 3f32.sqrt(), "{}", extent(o));
        }
    }

    /// A lump's corners carry the shape table's normals, each the table vertex made unit and
    /// not moved by the vertex's displacement (`Effect.dll:0x10009d10` and its five twins), turned
    /// as the lump stands; and each lump names itself, so its first draw's colours can be kept.
    #[test]
    fn a_lumps_corners_carry_their_table_vertex_made_unit_and_each_lump_its_own_key() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut fx =
            Instance::new(effect(TIME_ONCE, 4.0, 0, vec![debris_block(24, 0x10)]), frame, 1.0, 0.0, None, 3);
        fx.id = 77;
        let mut out = Vec::new();
        fx.sprites(200.0, false, &mut out);
        assert_eq!(out.len(), 24);
        // The tetrahedra do not spin, so their normals are the table's as the frame stands,
        // and the frame here is the world's own.
        let tetrahedra: Vec<&Sprite> = out.iter().filter(|s| s.facets.len() == 4).collect();
        assert!(!tetrahedra.is_empty());
        for s in &tetrahedra {
            for (f, face) in s.facets.iter().zip(TETRAHEDRON.faces) {
                for (n, &i) in f.normals.iter().zip(face) {
                    let table = Vec3::from_array(TETRAHEDRON.vertices[usize::from(i)]).normalize();
                    assert!(n.distance(table) < 1e-5, "{n} against {table}");
                }
            }
        }
        // Every corner's normal is a unit, on the spinning shapes too.
        assert!(
            out.iter()
                .flat_map(|s| &s.facets)
                .flat_map(|f| f.normals)
                .all(|n| (n.length() - 1.0).abs() < 1e-4)
        );
        let mut keys: Vec<(u64, u32)> = out.iter().map(|s| s.lump.expect("a lump names itself")).collect();
        assert!(keys.iter().all(|k| k.0 == 77));
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 24, "one key a lump");
    }

    #[test]
    fn a_lump_is_drawn_from_the_shape_its_blocks_table_and_its_draw_pick() {
        assert_eq!(debris_shape(0x10, 0.5).faces.len(), 4);
        assert_eq!(debris_shape(0x10, 0.1).faces.len(), 8);
        assert_eq!(debris_shape(0x10, 0.01).faces.len(), 12);
        assert_eq!(debris_shape(0x10, 0.001).faces.len(), 20);
        assert_eq!(debris_shape(0x20, 0.5).detail, 1.0, "the tetrahedron, at a detail of its own");
        assert_eq!((debris_shape(0x20, 0.05).faces.len(), debris_shape(0x20, 0.05).every), (20, 3));
        assert_eq!((debris_shape(0x20, 0.01).faces.len(), debris_shape(0x20, 0.01).every), (32, 2));
        for shape in [TETRAHEDRON, OCTAHEDRON, CUBE, ICOSAHEDRON, ROD, PLATE] {
            assert_eq!(shape.vertices.len(), shape.uv.len());
            // A closed shape: every edge of every face is met once the other way.
            for &[a, b, c] in shape.faces {
                for (from, to) in [(a, b), (b, c), (c, a)] {
                    let back =
                        shape.faces.iter().filter(|f| (0..3).any(|i| f[i] == to && f[(i + 1) % 3] == from));
                    assert_eq!(back.count(), 1, "{from} to {to} of {} faces", shape.faces.len());
                }
            }
        }
    }

    #[test]
    fn the_level_passes_a_lump_over_by_its_shapes_detail_and_a_level_of_1_loses_the_tetrahedra() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let fx =
            Instance::new(effect(TIME_ONCE, 4.0, 0, vec![debris_block(400, 0x10)]), frame, 1.0, 0.0, None, 3);
        let count = |level| {
            let mut out = Vec::new();
            fx.sprites_at(500.0, None, false, level, &mut out);
            out.len()
        };
        let (whole, one, two) = (count(0), count(1), count(2));
        assert_eq!(whole, 400);
        assert!(one < whole / 4 && one > 0, "seven in eight are tetrahedra: {one}");
        assert!(two < one, "{two} of {one}");
    }

    #[test]
    fn a_lump_with_no_material_named_draws_where_a_burst_with_none_does_not() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut nameless = debris_block(2, 0x10);
        nameless.resource.member.clear();
        let fx = Instance::new(effect(TIME_ONCE, 4.0, 0, vec![nameless]), frame, 1.0, 0.0, None, 3);
        let mut out = Vec::new();
        fx.sprites(100.0, false, &mut out);
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|s| s.material == DEBRIS_ANY_MATERIAL));
    }

    /// `Effect.dll:0x10001ad7`–`0x10001b53`: (u ÷ 65536 − ½) × (count − 1), rounded to the
    /// nearest, and an index under 0 held to the last. A tree's three materials: the last for
    /// the lower half of the draws, the first for most of the upper, the middle one from 3/4 on.
    #[test]
    fn a_nameless_lump_takes_its_owners_last_material_half_the_time_and_one_of_its_first_half_else() {
        assert_eq!(debris_pick(0, 1234), None);
        assert_eq!(debris_pick(1, 0), Some(0));
        assert_eq!(debris_pick(1, 65535), Some(0));
        assert_eq!(debris_pick(3, 0), Some(2), "(0 − ½) × 2 = −1: the last");
        assert_eq!(debris_pick(3, 16384), Some(0), "−½ rounds to the even 0");
        assert_eq!(debris_pick(3, 32768), Some(0));
        assert_eq!(debris_pick(3, 49152), Some(0), "½ rounds to the even 0");
        assert_eq!(debris_pick(3, 49153), Some(1));
        assert_eq!(debris_pick(3, 65535), Some(1), "never the last from above");
        let n = 10;
        let mut seen = vec![0usize; n];
        for u in 0..=u16::MAX {
            seen[debris_pick(n, u).unwrap()] += 1;
        }
        assert!(seen[n - 1] > 28000 && seen[n - 1] < 30000, "about half: {seen:?}");
        assert!(seen[5..n - 1].iter().all(|&c| c == 0), "the upper half never: {seen:?}");
        assert!(seen[..5].iter().all(|&c| c > 0), "{seen:?}");
    }

    /// A block that names no material takes one of its owner's, the same for every particle.
    #[test]
    fn a_nameless_lump_draws_its_owners_material_the_same_for_every_particle() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut nameless = debris_block(2, 0x10);
        nameless.resource.member.clear();
        let mut fx = Instance::new(effect(TIME_ONCE, 4.0, 0, vec![nameless]), frame, 1.0, 0.0, None, 3);
        fx.owner_materials = Some(vec!["BARK".to_string(), "LEAF".to_string()].into());
        let mut out = Vec::new();
        fx.sprites(100.0, false, &mut out);
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|s| s.material == out[0].material));
        assert!(["BARK", "LEAF"].contains(&out[0].material.as_str()), "{}", out[0].material);
    }

    /// `hero_laser_bullet`'s red bolt: 20 sprites at most, one per 50, 0.4 wide, fading 1 → 0.
    fn bolt() -> Emitter {
        let e = block(
            5,
            112,
            &[(12, 0.0), (16, 1.0), (4, 1.0), (8, 0.0), (24, 0.4), (28, 0.4), (32, 5.0), (36, 50.0)],
            "L",
        );
        with_word(e, 20, 20)
    }

    #[test]
    fn a_bolt_lays_a_sprite_for_every_segment_of_its_line_from_its_start_to_where_it_is() {
        let frame = Frame::along(Vec3::new(10.0, 0.0, 0.0), Vec3::Y, 1.0);
        let mut fx =
            Instance::new(effect(TIME_MANUAL, 0.75, 0x1010, vec![bolt()]), frame, 10.0, 0.0, None, 1);
        let mut out = Vec::new();
        let draw = |fx: &Instance, out: &mut Vec<Sprite>| {
            out.clear();
            fx.sprites(0.0, true, out);
        };
        draw(&fx, &mut out);
        assert_eq!(out.len(), 1, "a line of 0 still lays one sprite");
        fx.frame.origin = Vec3::new(10.0, 175.0, 0.0);
        draw(&fx, &mut out);
        assert_eq!(out.len(), 3, "floor(175 / 50)");
        let piece = 175.0 / 3.0;
        assert!((out[0].centre - Vec3::new(10.0, piece / 2.0, 0.0)).length() < 1e-3);
        assert!((out[2].along - Vec3::new(0.0, piece, 0.0)).length() < 1e-3);
        assert!(out.iter().all(|s| s.width == 0.4 && s.alpha == 1.0 && !s.overlay));
        // Its texture repeats every +32, 5 m, from one sprite into the next (`0x10002e79`).
        for (k, s) in out.iter().enumerate() {
            let [from, times] = s.repeat;
            assert!((times - piece / 5.0).abs() < 1e-4, "{times}");
            assert!((from - (k as f32 * piece / 5.0).fract()).abs() < 1e-3, "{from}");
        }
        fx.frame.origin = Vec3::new(10.0, 5000.0, 0.0);
        draw(&fx, &mut out);
        assert_eq!(out.len(), 20, "at most +20");
        fx.value = 0.25;
        draw(&fx, &mut out);
        assert!(out.iter().all(|s| (s.alpha - 0.75).abs() < 1e-6), "+4 → +8 across the window");
        assert!(fx.takes_target_point() && out.iter().all(|s| s.lengthwise));

        // Handed the muzzle for its start, and run once through as its round stops, it fades
        // out over the header's 0.75 s (docs/29, "A beam outlives its round").
        fx.start_point = Vec3::new(10.0, 4900.0, 0.0);
        fx.mode = TIME_ONCE;
        (fx.start_ms, fx.end_ms) = (1000.0, 1750.0);
        for (now, alpha) in [(1000.0, 1.0), (1375.0, 0.5), (1750.0, 0.0)] {
            out.clear();
            fx.sprites(now, true, &mut out);
            if alpha == 0.0 {
                assert!(out.is_empty(), "a fade of 0 draws nothing");
            } else {
                assert_eq!(out.len(), 2, "floor(100 / 50)");
                assert!(out.iter().all(|s| (s.alpha - alpha).abs() < 1e-5), "{} at {now}", out[0].alpha);
                assert!((out[0].centre - Vec3::new(10.0, 4925.0, 0.0)).length() < 1e-2);
            }
        }
    }

    #[test]
    fn a_bolts_sprites_are_as_wide_as_lerp_24_28_by_the_progress_through_its_window() {
        // `las_l_tail_g`'s wide beam: 1.5 at the window's start, 0.5 at its end.
        let e =
            block(5, 112, &[(12, 0.0), (16, 1.0), (4, 1.0), (8, 1.0), (24, 1.5), (28, 0.5), (36, 50.0)], "L");
        let wide = with_word(e, 20, 20);
        let frame = Frame::along(Vec3::new(0.0, 100.0, 0.0), Vec3::Y, 1.0);
        let mut fx = Instance::new(effect(TIME_MANUAL, 1.0, 0, vec![wide]), frame, 10.0, 0.0, None, 1);
        fx.start_point = Vec3::ZERO;
        let mut out = Vec::new();
        for (p, width) in [(0.0, 1.5), (0.5, 1.0), (1.0, 0.5)] {
            fx.value = p;
            out.clear();
            fx.sprites(0.0, false, &mut out);
            assert_eq!(out.len(), 2, "floor(100 / 50)");
            assert!(out.iter().all(|s| (s.width - width).abs() < 1e-5), "{} at {p}", out[0].width);
        }
    }

    /// A stream over t 0–0.9, every 0.1 s at the window's start and 0.2 s at its end, a
    /// ring of 3, fading 1 → 0, sitting 1 to 3 along the frame's x and sized 1.
    /// A stream's particle keeps a matrix of its own whose three axes are each a unit long
    /// (`Effect.dll:0x10011b83`–`0x10011e81`): the way it moved, or the frame's first axis;
    /// the frame's third crossed with that and made unit by `g_FastProc`'s `+0x98`, which
    /// normalises in place (`Ngi32.dll:0x10024a50`); and the first crossed with the second.
    #[test]
    fn a_stream_particles_matrix_is_unit_along_the_way_it_moved_or_the_frames_first_axis() {
        // A chimney's frame: `Smoke_w`, `Smoke_h` and `Smoke_d`, 3.73, 2.6 and 2.6 long, the
        // last up.
        let axes = [Vec3::new(3.73, 0.0, 0.0), Vec3::new(0.0, -2.6, 0.0), Vec3::new(0.0, 0.0, 2.6)];
        let at = Vec3::new(5.0, 6.0, 7.0);
        let still = Frame::stream_particle(at, Vec3::ZERO, axes);
        assert_eq!(still.origin, at);
        assert!(still.axes.iter().all(|a| (a.length() - 1.0).abs() < 1e-6), "{:?}", still.axes);
        assert!(still.axes[0].distance(Vec3::X) < 1e-6 && still.axes[2].distance(Vec3::Z) < 1e-6);
        // The second is the third crossed with the first, so a frame of the other hand turns it
        // round: here +y where the frame's own second is -y.
        assert!(still.axes[1].distance(Vec3::Y) < 1e-6, "{:?}", still.axes[1]);
        // On the move the first axis is the way it went, and the rest square to it.
        let moving = Frame::stream_particle(at, Vec3::new(0.0, 3.0, 4.0), axes);
        assert!(moving.axes[0].distance(Vec3::new(0.0, 0.6, 0.8)) < 1e-6);
        assert!(moving.axes.iter().all(|a| (a.length() - 1.0).abs() < 1e-6));
        assert!(
            moving.axes[0].dot(moving.axes[1]).abs() < 1e-6
                && moving.axes[1].dot(moving.axes[2]).abs() < 1e-6
        );
        // Straight along the frame's third axis there is no side: the frame about the way it
        // went stands in (`0x10011e75`).
        let up = Frame::stream_particle(at, Vec3::new(0.0, 0.0, 9.0), axes);
        assert_eq!(up, Frame::along(at, Vec3::Z, 1.0));
    }

    /// So a stream draws the block's figures in metres: neither the frame's 2.6-long axes nor
    /// the instance's scale reach its particles, where they do a sprite's.
    #[test]
    fn a_streams_particles_are_the_blocks_metres_whatever_the_frame_and_the_scale() {
        let frame = Frame::from_points([
            (Vec3::ZERO, Vec3::new(3.73, 0.0, 0.0)),
            (Vec3::ZERO, Vec3::new(0.0, -2.6, 0.0)),
            (Vec3::ZERO, Vec3::new(0.0, 0.0, 2.6)),
        ]);
        // The helper's header scale is 0.1, so a size of 30 is an instance scale of 3.
        let mut fx = Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![stream()]), frame, 30.0, 0.0, None, 1);
        fx.value = 0.5;
        for ms in (0..=1000).step_by(50) {
            fx.update(f64::from(ms));
        }
        let mut out = Vec::new();
        fx.sprites(1000.0, false, &mut out);
        assert!(!out.is_empty());
        // The block's size is 1 across from first to last, and its place runs 1 to 3 along the
        // first axis, the frame's x made unit, or against it ([`Stream`]): at the scale and the
        // frame's lengths it had been 3 × 2.6 across and 3 × 3.73 × 3 along. It leaves up to the
        // stamped place's step off the effect, 0.1 s of that 11.19-long axis.
        for s in &out {
            assert!((s.width - 1.0).abs() < 1e-4, "{}", s.width);
            assert!((1.0 - 1.12..=3.0 + 1.12).contains(&s.centre.x.abs()), "{}", s.centre.x);
            assert!(s.centre.y.abs() < 1e-4 && s.centre.z.abs() < 1e-4, "{:?}", s.centre);
        }
    }

    /// `s_tree_34`'s flame on the ridge of C03 M03's briefing, placed at a scale of 3, on a machine that
    /// had been on for `uptime_ms`: which of the particles that leave from `from` to `to` ms stand up. A
    /// pass comes every `pass` ms.
    fn uprights(uptime_ms: f64, pass: f64, from: f64, to: f64) -> Vec<bool> {
        let place = Vec3::new(1241.736, 1870.2758, 98.65157);
        let first = Vec3::new(0.8624913, 0.5000755, 0.07767369);
        let third = Vec3::new(-0.1678518, 0.13788262, 0.976122);
        let axes = [first * 3.0, third.cross(first) * 3.0, third * 3.0];
        let flame = with_word(
            block(8, 248, &[(16, 0.0), (20, 1.0), (24, 0.08), (28, 0.08), (4, 1.0), (32, 1.0)], "f"),
            36,
            12,
        );
        // The helper's header scale is 0.1, so a size of 10 is an instance scale of 1.
        let frame = Frame { origin: place, axes, points: true };
        let mut fx = Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![flame]), frame, 10.0, 0.0, None, 1);
        let (mut out, mut seen) = (Vec::new(), 0.0);
        for tick in 0..(to / pass).ceil() as u32 {
            let now = f64::from(tick) * pass;
            fx.update_after(uptime_ms, now);
            if let Some(q) = fx.streams[0].ring.back().copied().flatten().filter(|q| q.born != seen) {
                seen = q.born;
                // Flat on the slope whichever way it lies, but for the upright ones.
                let flat = q.frame.axes[2].dot(third) > 0.95;
                assert!(flat || q.frame.axes[0].z.abs() > 0.6, "{:?}", q.frame.axes);
                assert!((q.frame.origin - place).length() < 0.75, "{:?}", q.frame.origin);
                if now >= from {
                    out.push(!flat);
                }
            }
        }
        out
    }

    /// A still effect's particles lie along the frame's first axis and against it by turns, for
    /// the step that moves the stamped place goes by the axis that stood in for the way
    /// (`Effect.dll:0x10011ba9`–`0x10011bb1`, `0x10011c14`–`0x10011c2c`), and on a leaning axis,
    /// where the height is the last of the three coordinates to come home, one stands straight up
    /// now and then ([`Stream`]). How often is the clock's step, which is how long the machine has
    /// been on ([`manager_clock`]).
    ///
    /// "Let's Play - Parkan: Iron Strategy, Part 7" (SClHxo5ydjQ, 0:35.4 to 0:39.4) shows ten
    /// upright of 48, the first and then 3, 7, 3, 11, 3, 7, 3, 7 and 3 emissions on, and a plume in the same
    /// briefing goes by 16 ms a frame and every twelfth by 24: a clock of 8 ms, a machine on for 18.6
    /// to 37.3 hours. Its refresh was 16.68 ms, and starts at that pace give the ten to the emission.
    #[test]
    fn a_still_flame_stands_up_the_recordings_ten_of_48_on_a_clock_of_eight_milliseconds_and_no_other() {
        const SHOWN: [usize; 10] = [0, 3, 10, 13, 24, 27, 34, 37, 44, 47];
        // How many of 168 starts have the ten: the display's refresh from 16.676 to 16.696 ms, and the
        // uptime at each of the clock's eight places on its step.
        let starts = |hours: f64| -> usize {
            (0..168)
                .filter(|k| {
                    let uptime = hours * 3_600_000.0 + f64::from(k % 8);
                    let up = uprights(uptime, 16.676 + f64::from(k / 8) * 0.001, 19_500.0, 30_000.0);
                    (0..up.len().saturating_sub(48)).any(|i| (0..48).all(|j| up[i + j] == SHOWN.contains(&j)))
                })
                .count()
        };
        let day = starts(24.0);
        assert!(day > 0);
        for hours in [0.0, 6.0, 12.0, 48.0, 100.0] {
            assert_eq!(starts(hours), 0, "{hours} h");
        }
    }

    /// Just switched on, the clock steps by 1 ms, and the same flame stands up one particle in a
    /// hundred, in the shot as in play; a day on, one in eleven in the shot's seconds (over the starts
    /// of a whole step) and, minutes into the mission, one in fifty, where the recording has 2 of 81
    /// ("Part 7", 5:30.5 to 5:37.0).
    #[test]
    fn the_flame_burns_flat_on_a_machine_just_switched_on() {
        let share = |uptime: f64, from: f64, to: f64| -> f32 {
            let runs: Vec<bool> =
                (0..16).flat_map(|k| uprights(uptime + f64::from(k), 16.68, from, to)).collect();
            runs.iter().filter(|u| **u).count() as f32 / runs.len() as f32
        };
        let day = 86_400_000.0;
        let fresh = share(0.0, 21_400.0, 25_200.0);
        assert!(fresh < 0.03, "{fresh}");
        let shot = share(day, 21_400.0, 25_200.0);
        assert!((0.04..0.16).contains(&shot), "{shot}");
        let played = share(day, 80_000.0, 200_000.0);
        assert!((0.005..0.04).contains(&played), "{played}");
    }

    /// The game's clock is whole milliseconds of the machine's uptime, and an effect manager keeps
    /// it as a single (`Effect.dll:0x10003d68`–`0x10003d6e`): a step a millisecond to 4.66 hours, two
    /// to 9.3, four to 18.6 and eight to 37.3.
    #[test]
    fn a_managers_clock_coarsens_as_the_machine_stays_on() {
        for (hours, step) in [(0.0, 1.0), (4.0, 1.0), (6.0, 2.0), (12.0, 4.0), (24.0, 8.0), (48.0, 16.0)] {
            let uptime = hours * 3_600_000.0;
            let at: Vec<f32> = (0..200).map(|ms| manager_clock(uptime, f64::from(ms) + 0.7)).collect();
            let steps: Vec<f32> = at.windows(2).map(|w| w[1] - w[0]).filter(|&d| d != 0.0).collect();
            assert!(steps.iter().all(|&d| d == step), "{hours} h: {steps:?}");
        }
    }

    /// The clouds of the construction ray (`B_Sphere_Start`'s ninth block) go 100 m along their
    /// first axis, which is the world's height, the sphere's radius long, so by turns up into the
    /// sky and down into the ground. "training mission 3 The field base" (DW8XuX10y0U, 3:51.5 to
    /// 3:54.7) sends five up, about 7, 9, 7 and 6 emissions apart, and "Let's Play - Parkan: Iron
    /// Strategy, Part 6" (15:28.2 to 15:31.2) five, each 8 after the last; never two running. Both
    /// machines had been on for less than 9.3 hours, Part 6's by the step of its sparks, 16 or 18 ms a
    /// frame: a day on, a ray sends seven or more.
    #[test]
    fn a_construction_ray_sends_five_or_six_of_its_34_clouds_up_at_sixty_passes_a_second_and_the_rest_down() {
        let cloud = with_word(
            block(8, 248, &[(16, 0.231), (20, 0.769), (24, 0.08), (28, 0.08), (4, 1.0), (32, 1.0)], "c"),
            36,
            8,
        );
        let run = |uptime_ms: f64| -> Vec<bool> {
            // Mission 03's Small Mine: its construction sphere, 93.5 m in radius about (1020.8, 943, 84.3).
            let axes = [Vec3::Z * 93.4568, Vec3::X * 93.4568, Vec3::Y * 93.4568];
            let frame = Frame { origin: Vec3::new(1020.8114, 942.9998, 84.27604), axes, points: true };
            let mut fx =
                Instance::new(effect(TIME_ONCE, 5.2, 0, vec![cloud.clone()]), frame, 10.0, 0.0, None, 1);
            let (mut out, mut seen) = (Vec::new(), 0.0);
            for tick in 0..312 {
                fx.update_after(uptime_ms, f64::from(tick) * 1000.0 / 60.0);
                if let Some(q) = fx.streams[0].ring.back().copied().flatten().filter(|q| q.born != seen) {
                    seen = q.born;
                    assert!(q.frame.axes[0].z.abs() > 0.999, "{:?}", q.frame.axes);
                    out.push(q.frame.axes[0].z > 0.0);
                }
            }
            out
        };
        let up = |ray: &[bool]| -> Vec<usize> { (0..ray.len()).filter(|&i| ray[i]).collect() };
        let ray = run(0.0);
        let rising = up(&ray);
        assert!((33..=35).contains(&ray.len()), "{}", ray.len());
        assert!(rising[0] == 0 && (5..=6).contains(&rising.len()), "{rising:?}");
        assert!(rising.windows(2).all(|w| (4..=9).contains(&(w[1] - w[0]))), "{rising:?}");
        let day = up(&run(86_400_000.0));
        assert!(day.len() >= 7, "{day:?}");
    }

    fn stream() -> Emitter {
        let floats = [
            (16, 0.0),
            (20, 0.9),
            (24, 0.1),
            (28, 0.2),
            (4, 1.0),
            (8, 0.0),
            (12, 1.0),
            (88, 1.0),
            (100, 3.0),
            (136, 1.0),
            (140, 1.0),
            (148, 1.0),
            (152, 1.0),
        ];
        with_word(block(8, 248, &floats, "smoke"), 36, 3)
    }

    /// A stream's particle is a mode-0 sprite in its own matrix (`Effect.dll:0x1001158d`
    /// writes 0 into every ring particle's mode): it faces the eye there and comes out stretched
    /// by its size along that matrix's axes, x by x, y by y and z by z. A glow sized (8, 10, 5)
    /// on a frame whose third axis stands up is 10 across and 5 tall seen along the frame's x,
    /// and 8 across and 5 tall seen along its y -- never a streak along x of length 8, which
    /// seen down x stood 10 tall and nothing across (`tree_light_33b`, docs/11, "The column was
    /// the engine's streak").
    #[test]
    fn a_streams_particle_faces_the_eye_in_its_own_matrix_stretched_by_its_size() {
        let floats = [
            (16, 0.0),
            (20, 1.0),
            (24, 0.1),
            (28, 0.1),
            (4, 1.0),
            (8, 1.0),
            (12, 1.0),
            (136, 8.0),
            (140, 10.0),
            (144, 5.0),
            (148, 8.0),
            (152, 10.0),
            (156, 5.0),
        ];
        let glow = with_word(block(8, 248, &floats, "smoke_y_add"), 36, 4);
        let mut fx = Instance::new(
            effect(TIME_MANUAL, 0.0, 0, vec![glow]),
            Frame::along(Vec3::ZERO, Vec3::X, 1.0),
            3.0,
            0.0,
            None,
            1,
        );
        fx.value = 0.5;
        fx.update(0.0);
        fx.update(100.0);
        fx.update(450.0);
        let seen = |eye: Vec3| {
            let mut out = Vec::new();
            fx.sprites_from(450.0, Some(eye), false, &mut out);
            assert!(!out.is_empty());
            out.iter().map(|s| s.matrix.expect("turned through its own matrix")).collect::<Vec<_>>()
        };
        let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
        for [across, up, _] in seen(Vec3::new(-100.0, 0.0, 0.0)) {
            // The instance's scale of 3 does not reach it.
            assert!(close(across.length(), 10.0) && close(across.z, 0.0), "{across:?}");
            assert!(close(up.length(), 5.0) && close(up.x, 0.0) && close(up.y, 0.0), "{up:?}");
        }
        for [across, up, _] in seen(Vec3::new(0.0, -100.0, 0.0)) {
            assert!(close(across.length(), 8.0) && close(across.z, 0.0), "{across:?}");
            assert!(close(up.length(), 5.0), "{up:?}");
        }
    }

    #[test]
    fn a_stream_emits_by_its_interval_into_its_ring_along_the_path_it_moved() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let start = |t: f32| {
            let mut fx =
                Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![stream()]), frame, 10.0, 0.0, None, 1);
            fx.value = t;
            fx
        };
        // The stamp is set at 0.1 s, the first update whose clock is not 0, and the stream
        // moves 25 along y over the 0.25 s after it: particles leave at 0.2 and 0.3, spaced
        // along the path.
        let mut fx = start(0.0);
        let mut out = Vec::new();
        fx.update(0.0);
        fx.update(100.0);
        fx.frame.origin = Vec3::new(0.0, 25.0, 0.0);
        fx.update(350.0);
        fx.sprites(350.0, false, &mut out);
        assert_eq!(out.len(), 2);
        let mut ys: Vec<f32> = out.iter().map(|s| s.centre.y).collect();
        ys.sort_by(f32::total_cmp);
        // Left at y 10 and 20, and out along the way they went by 1 + 2 × their ages, 1/2 and 1/6.
        assert!((ys[0] - 12.0).abs() < 1e-3 && (ys[1] - (21.0 + 1.0 / 3.0)).abs() < 1e-3, "{ys:?}");
        // A particle's age counts emissions over the ring of 3: the first is one slot back
        // and 0.05 s on from the last emission, 1/3 + 0.05/0.3 = 1/2 through, 1 + 2 × 1/2
        // along its first axis and half faded. That axis is the way the stream moved, +y, and
        // not the frame's x ([`Frame::stream_particle`]): it left at y 10 and stands at 12.
        let oldest = out.iter().find(|s| (s.centre.y - 12.0).abs() < 1e-3).unwrap();
        assert!(oldest.centre.x.abs() < 1e-3, "{}", oldest.centre.x);
        assert!((oldest.alpha - 0.5).abs() < 1e-3, "{}", oldest.alpha);

        // Half through the window the interval the test adds is 0.15 s, lerp(0.1, 0.2) by the
        // progress; the stamp then moves on by lerp(0.1, 0.2) by t itself, 0.45: 0.145 s.
        let mut fx = start(0.45);
        let born = |fx: &Instance| fx.streams[0].ring.iter().flatten().map(|q| q.born).collect::<Vec<_>>();
        fx.update(0.0);
        fx.update(100.0);
        fx.update(240.0);
        assert!(born(&fx).is_empty(), "0.14 s on from the stamp: {:?}", born(&fx));
        fx.update(260.0);
        assert_eq!(born(&fx).len(), 1);
        assert!((born(&fx)[0] - 0.245).abs() < 1e-5);
    }

    /// The stamp of a stream's last emission starts at 0, and 0 is the stamp unset
    /// (`Effect.dll:0x10011257`, `0x10011668`): the first update inside the window only
    /// sets it, and the first particle leaves on the first update more than an interval
    /// after that one -- never a ring's worth at once, however long ago the effect began.
    #[test]
    fn a_streams_first_particle_leaves_an_interval_after_its_first_update_inside_its_window() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let particles = |fx: &Instance| fx.streams[0].ring.iter().flatten().count();
        // The window opens at 0.5 of a ten-second effect: an update at 3 s is outside it.
        let late =
            with_word(block(8, 248, &[(16, 0.5), (20, 1.0), (24, 0.1), (28, 0.1), (4, 1.0)], "s"), 36, 4);
        let mut fx = Instance::new(effect(TIME_ONCE, 10.0, 0, vec![late]), frame, 10.0, 0.0, None, 1);
        fx.update(3000.0);
        assert_eq!((fx.streams[0].last, particles(&fx)), (0.0, 0), "outside its window");
        // 6 s: the first update inside. The stamp is set and nothing leaves, though the
        // window has been open a second.
        fx.update(6000.0);
        // The clock is 6000 times a single's 0.001, a last bit over 6.
        assert_eq!((fx.streams[0].last, particles(&fx)), (6000.0_f32 * 0.001, 0));
        // An interval on, to the millisecond: the test is strict, so not yet.
        fx.update(6100.0);
        assert_eq!(particles(&fx), 0);
        fx.update(6101.0);
        assert_eq!(particles(&fx), 1);
        assert!((fx.streams[0].last - 6.1).abs() < 1e-5);
        // And it catches up: 0.35 s later three more have left.
        fx.update(6451.0);
        assert_eq!(particles(&fx), 4);

        // A start that moves the clock back pulls the stamp back with it (`0x100116cc`), and
        // the particles already out stay in the ring.
        fx.start_ms = 6400.0;
        fx.end_ms = 16400.0;
        fx.mode = TIME_MANUAL;
        fx.value = 0.75;
        fx.update(6451.0);
        assert!((fx.streams[0].last - 0.051).abs() < 1e-5, "{}", fx.streams[0].last);
        assert_eq!(particles(&fx), 4);
    }

    /// Outside its window a stream makes no more particles and the ones it has out live
    /// their turn of the ring: each interval the ring steps on to an empty slot
    /// (`Effect.dll:0x10011cde`), the draw goes on while any is live (`0x1001203e`), and the
    /// stamp goes back to 0 once none is (`0x10011655`).
    #[test]
    fn a_streams_particles_live_out_their_ring_after_its_window_shuts() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let e = with_word(
            block(8, 248, &[(16, 0.0), (20, 0.5), (24, 0.1), (28, 0.1), (4, 1.0), (8, 1.0), (136, 1.0)], "s"),
            36,
            3,
        );
        let mut fx = Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![e]), frame, 10.0, 0.0, None, 1);
        fx.value = 0.25;
        for ms in [0.0, 100.0, 450.0] {
            fx.update(ms);
        }
        let drawn = |fx: &Instance, ms: f64| {
            let mut out = Vec::new();
            fx.sprites(ms, false, &mut out);
            out.len()
        };
        assert_eq!(drawn(&fx, 450.0), 3, "left at 0.2, 0.3 and 0.4");
        // The window shuts. The three are still drawn, and each interval takes the oldest.
        fx.value = 0.75;
        fx.update(460.0);
        assert_eq!(drawn(&fx, 460.0), 3);
        fx.update(560.0);
        assert_eq!(drawn(&fx, 560.0), 2);
        fx.update(760.0);
        assert_eq!(drawn(&fx, 760.0), 0);
        assert!(fx.streams[0].last != 0.0, "the stamp is cleared by the update after");
        fx.update(770.0);
        assert_eq!(fx.streams[0].last, 0.0);
    }

    /// Each stream particle draws its own far end and size as it leaves: a uniform in ±half
    /// of the jitter triples at +112 and +160, added to the high ends at +100 and +148, z
    /// first (`Effect.dll:0x10011e81`–`0x10011f7f`). So two particles of the same age stand
    /// apart, and a plume breaks into puffs.
    #[test]
    fn a_stream_particle_draws_its_own_far_end_and_size_as_it_leaves() {
        let floats = [
            (16, 0.0),
            (20, 1.0),
            (24, 0.1),
            (28, 0.1),
            (4, 1.0),
            (8, 1.0),
            (108, 100.0),
            (112, 20.0),
            (116, 20.0),
            (120, 60.0),
            (136, 12.0),
            (140, 12.0),
            (144, 12.0),
            (148, 80.0),
            (152, 80.0),
            (156, 80.0),
            (160, 4.0),
            (164, 4.0),
            (168, 4.0),
        ];
        let plume = with_word(block(8, 248, &floats, "smoke"), 36, 10);
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut fx = Instance::new(effect(TIME_MANUAL, 0.0, 0, vec![plume]), frame, 10.0, 0.0, None, 7);
        fx.value = 0.5;
        // A ring of ten, 0.1 s apart; at 1 s each has aged by its place in the ring. The
        // draw goes from the newest back.
        for ms in (0..=1000).step_by(50) {
            fx.update(f64::from(ms));
        }
        let mut out = Vec::new();
        fx.sprites(1000.0, false, &mut out);
        assert_eq!(out.len(), fx.streams[0].ring.iter().flatten().count());
        assert!(out.len() >= 8, "{}", out.len());
        // Each particle's place over its age is its own far end: x and y within ±10, z
        // within 100 ± 30. A particle only just out is left out, its age too near 0.
        let ends: Vec<Vec3> = fx.streams[0]
            .ring
            .iter()
            .rev()
            .flatten()
            .zip(&out)
            .map(|(q, s)| (1.0 - q.born, s.centre))
            .filter(|(age, _)| *age > 0.2)
            .map(|(age, centre)| centre / age)
            .collect();
        assert!(ends.len() >= 6, "{ends:?}");
        assert!(ends.iter().all(|e| e.x.abs() <= 10.0 + 1e-2 && e.y.abs() <= 10.0 + 1e-2), "{ends:?}");
        assert!(ends.iter().all(|e| (e.z - 100.0).abs() <= 30.0 + 1e-2), "{ends:?}");
        let spread = |f: fn(&Vec3) -> f32| {
            let v: Vec<f32> = ends.iter().map(f).collect();
            v.iter().cloned().fold(f32::MIN, f32::max) - v.iter().cloned().fold(f32::MAX, f32::min)
        };
        assert!(spread(|e| e.x) > 2.0 && spread(|e| e.z) > 5.0, "every particle on one line: {ends:?}");
    }

    #[test]
    fn bit_8_draws_over_the_scene_while_the_effects_tested_point_is_in_view() {
        let mut glow = block(3, 200, &[(32, 0.0), (36, 1.0), (20, 1.0), (24, 1.0), (100, 1.0)], "G");
        glow.word |= EMITTER_FLAG;
        let plain = block(3, 200, &[(32, 0.0), (36, 1.0), (20, 1.0), (24, 1.0), (100, 1.0)], "P");
        let mut template = effect(TIME_MANUAL, 0.0, 0, vec![glow, plain]);
        Rc::get_mut(&mut template).unwrap().header.point = [1.0, 0.0, 0.0];
        let frame = Frame::along(Vec3::new(5.0, 0.0, 0.0), Vec3::Z, 1.0);
        let fx = Instance::new(template.clone(), frame, 20.0, 0.0, None, 1);
        // Header +0x24 through the frame, at the scale: 20 × 0.1 up.
        assert!((fx.test_point().unwrap() - Vec3::new(5.0, 0.0, 2.0)).length() < 1e-5);
        let mut out = Vec::new();
        fx.sprites(0.0, true, &mut out);
        assert_eq!(
            out.iter().map(|s| (s.material.as_str(), s.overlay)).collect::<Vec<_>>(),
            [("G", true), ("P", false)]
        );
        out.clear();
        fx.sprites(0.0, false, &mut out);
        assert!(out.iter().all(|s| !s.overlay) && out.len() == 2, "hidden, depth-tested like the rest");

        let plain_only = effect(TIME_MANUAL, 0.0, 0, vec![block(3, 200, &[(36, 1.0), (20, 1.0)], "P")]);
        assert_eq!(Instance::new(plain_only, frame, 1.0, 0.0, None, 1).test_point(), None, "nothing asks");
    }

    #[test]
    fn flag_0x400_draws_nothing_while_its_point_is_hidden_and_depth_tested_while_in_view() {
        let glow = block(3, 200, &[(32, 0.0), (36, 1.0), (20, 1.0), (24, 1.0), (100, 1.0)], "B");
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let fx =
            Instance::new(effect(TIME_MANUAL, 0.0, FX_HIDE_OCCLUDED, vec![glow]), frame, 1.0, 0.0, None, 1);
        assert!(fx.test_point().is_some());
        let mut out = Vec::new();
        fx.sprites(0.0, false, &mut out);
        assert!(out.is_empty());
        fx.sprites(0.0, true, &mut out);
        assert_eq!(out.len(), 1);
        assert!(!out[0].overlay, "a beacon carries no bit 8, so its glow is cut by the faces it hangs on");
    }

    #[test]
    fn time_mode_5_is_the_owners_speed_over_its_top_speed() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut fx = Instance::new(effect(TIME_SPEED, 0.5, 0, Vec::new()), frame, 1.0, 0.0, None, 0);
        assert_eq!(fx.t(100.0), 0.0, "an owner that has not moved");
        fx.speed = 0.4;
        assert_eq!(fx.t(100.0), 0.4);
        fx.speed = 1.2;
        assert_eq!(fx.t(100.0), 1.0);
    }

    /// The generator itself: the recurrence, and that its period is what the linear
    /// algebra over GF(2) gives -- one transient step, then 127 x 47 x 178_481.
    #[test]
    fn the_generators_recurrence_and_its_cycle() {
        // Stepped by hand from (0x1234, 0x5678), as `Effect.dll:0x10002220` does.
        let mut rng = Rng::new(0x5678_1234);
        let (mut lo, mut hi) = (0x1234u16, 0x5678u16);
        for _ in 0..1000 {
            lo = (lo << 1) ^ hi;
            hi = (hi >> 1) ^ lo;
            assert_eq!(rng.next16(), hi);
        }
        // A zero state is a fixed point, which is why the seed steps off it.
        assert_ne!(Rng::new(0), Rng { lo: 0, hi: 0 });
        // The cycle: stepping the period brings the state back, and no prime factor of it
        // does. 1_065_353_089 draws is too many to walk, so the check is on the map's
        // order, which the doc works out; here the sequence is only checked not to repeat
        // early, over a window longer than the shortest factor.
        let mut seen = std::collections::HashSet::new();
        let mut rng = Rng::new(0xDEAD_BEEF);
        for _ in 0..200_000 {
            assert!(seen.insert(rng), "the state repeats inside 200000 steps");
            rng.next16();
        }
        // Uniform: the mean of a long run sits on a half.
        let mut rng = Rng::new(0x1234_5678);
        let mean: f64 = (0..200_000).map(|_| f64::from(rng.unit())).sum::<f64>() / 200_000.0;
        assert!((mean - 0.5).abs() < 0.01, "mean {mean}");
        // And `spread` lands inside +-half of what it is given (`0x10002680`).
        let mut rng = Rng::new(7);
        for _ in 0..1000 {
            let v = rng.spread(0.2);
            assert!((-0.1..=0.1).contains(&v), "{v}");
        }
    }

    /// Header flag 1 moves *t* by a uniform in +-half of the header's +0xc and clamps
    /// (`Effect.dll:0x1000830e`), and does nothing without the flag.
    #[test]
    fn flag_1_jitters_effect_time_by_the_headers_spread() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let jittered = |flags: u32, spread: f32| {
            let mut e = effect(TIME_MANUAL, 1.0, flags, Vec::new());
            Rc::get_mut(&mut e).expect("one owner").header.jitter = spread;
            let mut fx = Instance::new(e, frame, 1.0, 0.0, None, 12345);
            let mut seen = Vec::new();
            for step in 0..64 {
                fx.value = 0.5;
                fx.update(f64::from(step) * 100.0);
                seen.push(fx.t(f64::from(step) * 100.0));
            }
            seen
        };
        let still = jittered(0, 0.2);
        assert!(still.iter().all(|&t| t == 0.5), "no flag, no jitter");
        let moved = jittered(FX_JITTER, 0.2);
        assert!(moved.iter().any(|&t| t != 0.5), "flag 1 moves t");
        assert!(moved.iter().all(|&t| (0.4..=0.6).contains(&t)), "inside +-0.1 of 0.5");
        // It is clamped to 0..1 after the jitter, not before.
        let mut e = effect(TIME_MANUAL, 1.0, FX_JITTER, Vec::new());
        Rc::get_mut(&mut e).expect("one owner").header.jitter = 2.0;
        let mut fx = Instance::new(e, frame, 1.0, 0.0, None, 99);
        for step in 0..32 {
            fx.value = 0.0;
            fx.update(f64::from(step) * 100.0);
            let t = fx.t(f64::from(step) * 100.0);
            assert!((0.0..=1.0).contains(&t), "{t}");
        }
    }

    /// Flag 1's jitter is drawn in the update past the manager's gate (`Effect.dll:0x1000830e`
    /// after `0x100081bc`), as a light's is: on every pass while the effect is drawn, and every
    /// 100 ms once it is not. So a beacon's *t* wobbles as fast as the frames come while it is
    /// in view.
    #[test]
    fn flag_1s_jitter_is_drawn_anew_on_the_updates_the_gate_lets_through() {
        let now = |pass: u32| f64::from(pass * 17);
        let mut e = effect(TIME_MANUAL, 1.0, FX_JITTER, Vec::new());
        Rc::get_mut(&mut e).expect("one owner").header.jitter = 0.2;
        let mut fx = Instance::new(e, Frame::along(Vec3::ZERO, Vec3::X, 1.0), 1.0, 0.0, None, 5);
        fx.value = 0.5;
        let mut seen = Vec::new();
        for pass in 0..30 {
            if pass < 12 {
                fx.mark_drawn();
            }
            fx.update(now(pass));
            seen.push(fx.t(now(pass)));
        }
        let anew: Vec<usize> = (1..30).filter(|&p| seen[p] != seen[p - 1]).collect();
        let every: Vec<usize> = (1..12).collect();
        assert_eq!(anew, [&every[..], &[12, 13, 19, 25]].concat(), "every drawn pass, then every 100 ms");
    }

    /// Time mode 14 is one minus the owner's life fraction (property `0x31`,
    /// `Effect.dll:0x10005f2d`), 13 one minus its point's value (`0x10005f06`), and 15 the
    /// larger of the speed and the spin (`0x10005f50`).
    #[test]
    fn the_owner_values_of_the_later_time_modes() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let make = |mode| Instance::new(effect(mode, 1.0, 0, Vec::new()), frame, 1.0, 0.0, None, 0);

        let mut burning = make(TIME_LIFE_INVERSE);
        assert_eq!(burning.t(100.0), 0.0, "an undamaged owner holds a mode-14 effect at 0");
        burning.life = 0.25;
        assert_eq!(burning.t(100.0), 0.75, "three quarters gone, three quarters of the way on");

        let mut point = make(TIME_POINT_INVERSE);
        point.value = 0.3;
        assert_eq!(point.t(100.0), 0.7);

        let mut motion = make(TIME_MOTION);
        motion.speed = 0.2;
        motion.spin = 0.6;
        assert_eq!(motion.t(100.0), 0.6, "mode 15 takes the larger");
        motion.speed = 0.9;
        assert_eq!(motion.t(100.0), 0.9);

        let mut spinning = make(TIME_SPIN);
        spinning.spin = 0.4;
        spinning.speed = 1.0;
        assert_eq!(spinning.t(100.0), 0.4, "modes 9-12 read the spin, not the speed");
    }

    /// A phase is where its material's animation stands: it runs from the block's +8 to
    /// its +12 over the window, or in seconds when +8 is negative, and the draw takes its
    /// fractional part (`Effect.dll:0x100104d4`, `0x10010817`).
    #[test]
    fn a_sprites_phase_runs_its_materials_animation() {
        // (0, 1, 1) -- 1087 of the 2013 shipped sprite blocks -- plays it once across the
        // window, ending just short of the last key.
        assert_eq!(phase_fraction(0.0, 1.0, 1.0, 0.0, 0.0), 0.0);
        assert_eq!(phase_fraction(0.0, 1.0, 1.0, 0.25, 0.0), 0.25);
        assert_eq!(phase_fraction(0.0, 1.0, 1.0, 1.0, 0.0), 0.0, "1 wraps to the first key");
        // (-1, 9, 1) -- 387 of them -- is clocked in seconds and plays nine times over.
        assert_eq!(phase_fraction(-1.0, 9.0, 1.0, 0.5, 0.0), 0.0);
        assert!((phase_fraction(-1.0, 9.0, 1.0, 0.5, 0.1) - 0.9).abs() < 1e-5);
        assert!((phase_fraction(-1.0, 9.0, 1.0, 0.5, 0.25) - 0.25).abs() < 1e-5);
        // A burst's rate is +32: 1.0 plays it once over the particle's life, a rate below
        // 1 finishes early and holds at 0.99, and -1 -- 350 of the 1161 type-7 blocks --
        // never leaves the first key.
        assert_eq!(burst_fraction(0.4, 1.0), 0.4);
        assert!((burst_fraction(0.3, 0.6) - 0.5).abs() < 1e-6);
        assert_eq!(burst_fraction(0.9, 0.6), 0.99);
        assert_eq!(burst_fraction(0.4, -1.0), 0.0);
        assert!((burst_fraction(0.4, 1.5) - 0.6).abs() < 1e-6);
    }

    #[test]
    fn looping_reversing_and_ping_pong_times() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let at = |mode, flags, ms| {
            Instance::new(effect(mode, 1.0, flags, Vec::new()), frame, 1.0, 0.0, None, 0).t(ms)
        };
        assert_eq!(at(TIME_LOOP, 0, 1250.0), 0.25);
        assert_eq!(at(TIME_REVERSE, 0, 250.0), 0.75);
        assert_eq!(at(TIME_ONCE, FX_PING_PONG, 750.0), 0.5);
        assert_eq!(at(TIME_ONCE, 0, 5000.0), 1.0);
    }

    /// Header flag 0x100 holds *t* at 0 once the effect's manager has been told it is day and
    /// 0x80 until it has (`Effect.dll:0x10005c7d`-`0x10005ca3`), before the mode is looked at: a
    /// lamp in mode 1 stands at 1 from its first second on, goes to 0 at dawn and is back at dusk.
    #[test]
    fn a_lamp_is_held_at_time_0_by_day_and_stands_at_its_end_by_night() {
        let frame = Frame::along(Vec3::ZERO, Vec3::X, 1.0);
        let mut lamp =
            Instance::new(effect(TIME_ONCE, 1.0, FX_HELD_BY_DAY, vec![]), frame, 1.0, 0.0, None, 1);
        assert_eq!(lamp.t(5000.0), 1.0, "told nothing, it burns");
        lamp.by_day = true;
        assert_eq!(lamp.t(5000.0), 0.0);
        lamp.by_day = false;
        assert_eq!(lamp.t(5000.0), 1.0);
        let mut other =
            Instance::new(effect(TIME_ONCE, 1.0, FX_HELD_BY_NIGHT, vec![]), frame, 1.0, 0.0, None, 1);
        assert_eq!(other.t(5000.0), 0.0);
        other.by_day = true;
        assert_eq!(other.t(5000.0), 1.0);
    }
}
