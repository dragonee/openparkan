//! A placed object's level-0 faces in the world: what a building's deck holds a machine
//! up on, and what a machine collides with. See `docs/24-motion/`, "Finding the
//! ground" and "Collision between objects".
//!
//! A placed object's faces are carried into the world as it is built, with the triangle's
//! flags, its batch's flags and its material's surface id, and again whenever a node of it
//! moves ([`Solid::follow`]).

use glam::Vec3;
use serde::{Deserialize, Serialize};

use parkan_formats::mesh::{BATCH_TWO_SIDED, NO_FACE};

use crate::combat::Part;
use crate::ground::WALKABLE_NORMAL_Z;
use crate::hit::inside;

/// How far off a triangle, in x and y, a point may still find it (`AniMesh.dll:0x1000ce90`).
pub const WALK_MARGIN: f32 = 0.5;
/// A triangle flagged 4 passes a collision's faces: the big trees' leaves
/// (`Control.dll:0x1001db5f`–`0x1001dbb8`).
pub const COLLISION_SKIPS_FACE: u16 = 0x4;
/// A triangle flagged 2 is a floor, which the push-out passes for a mover without flag 8.
pub const FLOOR_FACE: u16 = 0x2;
/// A batch whose word carries 8 lets every mover through, and a round (`Control.dll:0x1001db25`,
/// `0x1001d9fa`). The word is the stream-13 batch record's first dword: interface `0x18` slot 3
/// (`AniMesh.dll:0x100134d0`) hands it back as its answer's first word, which the push-out
/// copies to a gathered face's `+0x40` (`0x1000d71f`). *Measured*: 633 of the install's 15153
/// batches carry it, every one a `DEFAULT`, `PORTAL_001` or `PORTAL_004` batch of `fortif.rlb`
/// -- a building's doorway and portal quads -- and each of them names a node in its `+6`
/// halfword, where the other 14520 hold `0xFFFF`. The query passes `0x200` too unless the
/// mover's flags carry 4, and no shipped batch carries `0x200`.
pub const COLLISION_SKIPS_BATCH: u32 = 0x8;
/// A triangle flagged `0x20` is see-through to a round and to the outer camera's line -- a
/// building's console glass and the energy bridge's additive `B_A_BRIGE`
/// ([07](../../../docs/07-objects.md#stream-7-is-the-per-face-record)) -- and **a wall to a mover**: neither of
/// the pair's two filters names the bit. See [`passes`].
pub const SEE_THROUGH_FACE: u16 = 0x20;
/// The batches the ground contact's face query shuts out: 8 and `0x200`, the sixth word of the
/// record it builds (`Control.dll:0x1001a66c`-`0x1001a687`, the contact points' search at
/// `0x1001ad7f`), which `AniMesh.dll`'s level-0 visit tests a batch's word against
/// (`0x10007fee`-`0x10007ff9`). *Measured*: 24 level-0 faces in such a batch face up past 80
/// degrees, the four institutes' portal quads on `i09`, word `0x108` or `0x4108`.
pub const GROUND_SKIPS_BATCH: u32 = 0x208;
/// The triangles the same query shuts out: flag 8, its eighth word, tested against a triangle's
/// flags (`0x10008038`-`0x10008043`). No shipped triangle carries it. Its third word, 2, shuts
/// out a node whose flags carry 2 (`0x10007f3d`-`0x10007f48`), and no shipped node's do.
pub const GROUND_SKIPS_FACE: u16 = 0x8;
/// A push is held to this many radii (`AniMesh.dll:0x1000df50`, `0x10020970`).
pub const PUSH_RADII: f32 = 4.0;
/// A push below this squared length is no contact (`Control.dll:0x1001e05f`).
pub const NO_CONTACT: f32 = 1e-6;
/// The most a robot's sphere measures in the pair's push-out (`Control.dll:0x1001df8f`, the
/// float at `0x1003c044`).
pub const PAIR_RADIUS_HOLD: f32 = 7.5;

/// The radius the pair hands the push-out for a mover whose sphere's is `radius`
/// (`Control.dll:0x1001df7a`-`0x1001dfb2`): at most 7.5 when the mover's Type carries
/// `0x1000000`, `CLASS_ROBOT` -- the word its behaviour answers through interface `0x10`
/// slot 14 (`Behavior.dll:0x10008c50`, `MBehaviour` `+0xafc`). Unlike the ground contact's
/// hold ([`crate::ground::up_bound`]) this one has no 20 from which the radius is kept:
/// `51_alien`'s 41.47 is pushed out as 7.5 too. An animal's Type is `0x20000000`, so its
/// sphere goes whole.
pub fn pair_radius(radius: f32, robot: bool) -> f32 {
    if robot { radius.min(PAIR_RADIUS_HOLD) } else { radius }
}

/// Whether `p` stands in a room of the building `parts` make, as `CBuilding::Render` asks of
/// the camera (`Terrain.dll:0x10059166`-`0x1005957a`, docs/10, "The weather"): a room is a
/// node past the first whose flags carry the cell's 4 and the interior's 1; the point is
/// turned into the room's own frame and must lie in its level-0 slot's box, corner to corner
/// (`0x100592af`-`0x1005934f`), and the room's mesh must then say it holds it -- interface
/// `0x20` slot 7 (`AniMesh.dll:0x10010550`), which brings the point into the node's frame
/// and divides it by the mesh's scale (`0x100106d0`), sends a line along **the node's own z**
/// across the slot's triangles -- a face holds the point's x and y or it does not, and its
/// height there is under the point or over it (`0x100107a0`) -- counts the crossings to
/// either side (`0x10010995`, `0x100109a5`) and answers whether either count is odd.
///
/// The game finds a face's height off its stored normal and passes one whose normal has no
/// z; the weights here give the same answer on all 22125 points tried in the 177 shipped
/// rooms, which are closed shells: a line along x or y would too (`openparkan verify`).
///
/// A camera in a room has the building set the view's flag `0x200` (`0x100599f9`), and a
/// view carrying it is not handed the pass the rain and the snow are drawn in
/// (`0x10084790`-`0x1008479e`).
pub fn in_a_room(parts: &[Part], p: Vec3) -> bool {
    use parkan_formats::mesh::{NODE_CELL, NODE_INTERIOR};
    parts.iter().any(|part| {
        let room = NODE_CELL | NODE_INTERIOR;
        (1..part.mesh.nodes.len()).any(|i| part.mesh.nodes[i].flags & room == room && room_holds(part, i, p))
    })
}

/// `p` in node `i`'s own frame, the part's scale taken out, and the node's level-0 slot, when
/// `p` lies in that slot's box grown by `slack` on every side.
fn in_box(part: &Part, i: usize, p: Vec3, slack: f32) -> Option<(Vec3, &parkan_formats::mesh::Slot)> {
    let pose = part.nodes.get(i)?;
    let slot = part.mesh.slots.get(usize::from(part.slot(i)?))?;
    let local = pose.invert().apply([p.x, p.y, p.z].map(f64::from)).map(|v| v as f32 / part.scale);
    let inside = (0..3).all(|a| local[a] >= slot.aabb_min[a] - slack && local[a] <= slot.aabb_max[a] + slack);
    inside.then_some((Vec3::from_array(local), slot))
}

/// Whether `p` lies in node `i`'s level-0 slot's box, in the node's own frame, the box grown by
/// `slack` on every side (`Terrain.dll:0x100592af`-`0x1005934f`; `0x10059583`-`0x1005964c` with
/// the 1.0 at `0x1009a168`).
pub fn in_room_box(part: &Part, i: usize, p: Vec3, slack: f32) -> bool {
    in_box(part, i, p, slack).is_some()
}

/// Whether node `i` holds `p` as [`in_a_room`] asks it of a room: in its box, and its mesh says
/// so by the count of its level-0 triangles over and under the point along the node's own z
/// (`AniMesh.dll:0x10010550`).
pub fn room_holds(part: &Part, i: usize, p: Vec3) -> bool {
    in_box(part, i, p, 0.0).is_some() && room_mesh_holds(part, i, p)
}

/// Whether node `i`'s mesh holds `p`, its box not asked: the count of its level-0 triangles over
/// and under the point along the node's own z (`AniMesh.dll:0x10010550`), odd on either side.
pub fn room_mesh_holds(part: &Part, i: usize, p: Vec3) -> bool {
    let Some((local, slot)) = in_box(part, i, p, f32::INFINITY) else { return false };
    let mesh = &part.mesh;
    let first = usize::from(slot.first_triangle).min(mesh.triangles.len());
    let last = (first + usize::from(slot.triangle_count)).min(mesh.triangles.len());
    let (mut above, mut below) = (0, 0);
    for t in &mesh.triangles[first..last] {
        let [a, b, c] = t.map(|v| Vec3::from_array(mesh.positions[usize::from(v)]));
        let den = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
        if den.abs() < 1e-9 {
            continue;
        }
        let l1 = ((b.y - c.y) * (local[0] - c.x) + (c.x - b.x) * (local[1] - c.y)) / den;
        let l2 = ((c.y - a.y) * (local[0] - c.x) + (a.x - c.x) * (local[1] - c.y)) / den;
        let l3 = 1.0 - l1 - l2;
        if l1 < 0.0 || l2 < 0.0 || l3 < 0.0 {
            continue;
        }
        if l1 * a.z + l2 * b.z + l3 * c.z > local[2] {
            above += 1;
        } else {
            below += 1;
        }
    }
    above % 2 == 1 || below % 2 == 1
}

/// No face across an edge ([`SolidFace::links`]).
pub const NO_LINK: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SolidFace {
    pub a: Vec3,
    pub b: Vec3,
    pub c: Vec3,
    /// The world normal, from the file's.
    pub normal: Vec3,
    pub triangle_flags: u16,
    /// The flags word of the batch it is drawn in: [`COLLISION_SKIPS_BATCH`] lets a mover
    /// through it, and `BATCH_TWO_SIDED` makes it hide the faces behind it from either side.
    pub batch_flags: u32,
    /// The ground surface id of the face's material, if it has one.
    pub surface: Option<u8>,
    /// The damage a second the material deals what touches it (`+0x1a4`).
    pub damage_rate: f32,
    /// The part it belongs to and the material word of the batch it is drawn in: the batch's
    /// own material is what the world answers for the face (`AniMesh.dll:0x100135c8`), and
    /// what a camouflaged machine standing on it wears (docs/07, "What a camouflaged machine
    /// wears").
    pub skin: Option<(u8, u16)>,
    /// The face across each edge, edge *e* from corner *e* to the next, as an index into
    /// [`Solid::faces`], [`NO_LINK`] where there is none: the stream-7 record's three words
    /// (docs/07, "Stream 7 is the per-face record"), which the walk from a held face crosses by
    /// ([`crate::ground::Ground::walk`]). *Measured*: all 674206 neighbours the install's 435
    /// meshes name lie in the naming face's own slot, so no walk leaves its node.
    pub links: [u32; 3],
}

/// One node's level-0 slot: its sphere in the world, and its faces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SolidNode {
    pub centre: Vec3,
    pub radius: f32,
    pub faces: std::ops::Range<usize>,
    /// The part and the mesh node it is.
    pub part: usize,
    pub node: usize,
    /// An open door's node, whose faces let a mover through (`IBuilding` slot 17,
    /// `AniMesh.dll:0x1000dd13`).
    pub open: bool,
    /// The pose its faces were last put in the world by ([`Solid::follow`]).
    pub pose: Option<parkan_formats::pose::Pose>,
    /// The scale its object is placed at, which its sphere and its faces have, but the walk-face
    /// query's faces not ([`Solid::walked`]). Only a tree or a stone has one but 1.
    pub scale: f32,
}

/// A placed object's faces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Solid {
    pub centre: Vec3,
    pub radius: f32,
    /// A building's faces are ground; a unit's and scenery's are not (docs/24).
    pub ground: bool,
    /// Still in the world.
    pub present: bool,
    /// What it weighs, kg: the mass a pair shares its push by the square of (docs/24,
    /// "Collision between objects"). 0 on anything with no contact record -- a building, a
    /// tree, a stone -- which takes none of the push.
    pub mass: f32,
    pub faces: Vec<SolidFace>,
    pub nodes: Vec<SolidNode>,
}

fn vec(v: [f64; 3]) -> Vec3 {
    Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

impl Solid {
    /// Where face `f` of `old`, the same object's as it was, is in this one: as far into its node's
    /// faces as it was, so that what stands on the node still names it. A stage has faces of its
    /// own, so a wall blown to its next moves the index of every face after it. Where it is the
    /// node's own that changed this is another of them, which a walk from where it stood tells
    /// ([`crate::ground::Ground::walk`]). `None` with the node's faces gone.
    pub fn face_from(&self, old: &Solid, f: usize) -> Option<usize> {
        let was = old.nodes.iter().find(|n| n.faces.contains(&f))?;
        let is = self.nodes.iter().find(|n| (n.part, n.node) == (was.part, was.node))?;
        let last = is.faces.len().checked_sub(1)?;
        Some(is.faces.start + (f - was.faces.start).min(last))
    }

    /// The faces of a target's posed parts, with `surface(part, material)` naming a batch's
    /// material's surface id and damage rate: each node's level-0 slot of the variant its
    /// stage draws, and nothing of a hidden node, which the walk-face and push visitors pass
    /// over (`AniMesh.dll:0x1000ce90`, `0x1000dfe0`).
    pub fn from_parts(
        parts: &[Part],
        centre: Vec3,
        radius: f32,
        ground: bool,
        surface: impl Fn(usize, u16) -> Option<(u8, f32)>,
    ) -> Self {
        let mut faces = Vec::new();
        let mut nodes = Vec::new();
        for (p, part) in parts.iter().enumerate() {
            let mesh = &part.mesh;
            for i in 0..mesh.nodes.len() {
                let (Some(pose), Some(slot)) =
                    (part.nodes.get(i), part.slot(i).and_then(|s| mesh.slots.get(usize::from(s))))
                else {
                    continue;
                };
                let place = |v: [f32; 3]| vec(pose.apply(v.map(|x| f64::from(x * part.scale))));
                let turn = |v: [f32; 3]| vec(parkan_formats::pose::rotate(pose.rotation, v.map(f64::from)));
                let first = usize::from(slot.first_triangle).min(mesh.triangles.len());
                let last = (first + usize::from(slot.triangle_count)).min(mesh.triangles.len());
                let start = faces.len();
                for t in first..last {
                    let [a, b, c] = mesh.triangles[t].map(|v| place(mesh.positions[usize::from(v)]));
                    let normal = mesh.face_normals.get(t).map_or_else(
                        || (b - a).cross(c - a).normalize_or_zero(),
                        |n| turn(*n).normalize_or_zero(),
                    );
                    let batch = mesh.batches.iter().find(|b| {
                        let (from, count) = b.triangles();
                        (from..from + count).contains(&t)
                    });
                    let material = batch.and_then(|b| surface(p, b.material));
                    faces.push(SolidFace {
                        a,
                        b,
                        c,
                        normal,
                        triangle_flags: mesh.face_flags.get(t).copied().unwrap_or(0),
                        batch_flags: batch.map_or(0, |b| b.flags),
                        surface: material.map(|m| m.0),
                        damage_rate: material.map_or(0.0, |m| m.1),
                        skin: batch.and_then(|b| Some((u8::try_from(p).ok()?, b.material))),
                        links: mesh.face_links.get(t).map_or([NO_LINK; 3], |links| {
                            links.map(|n| {
                                let n = usize::from(n);
                                let within = n != usize::from(NO_FACE) && (first..last).contains(&n);
                                if within { (start + n - first) as u32 } else { NO_LINK }
                            })
                        }),
                    });
                }
                let [cx, cy, cz, r] = slot.sphere;
                nodes.push(SolidNode {
                    centre: place([cx, cy, cz]),
                    radius: r * part.scale,
                    faces: start..faces.len(),
                    part: p,
                    node: i,
                    open: false,
                    pose: Some(*pose),
                    scale: part.scale,
                });
            }
        }
        Self { centre, radius, ground, present: true, mass: 0.0, faces, nodes }
    }

    /// Put the faces of every node whose pose has moved where it stands now, leaving the rest
    /// and everything a face carries besides its corners and normal.
    ///
    /// The game keeps no solid to bring up to date: its faces stay in their nodes' own frames,
    /// and all four of its face readers run the pose walk first (`AniMesh.dll:0x1000ccc3`,
    /// `0x1000d424`, `0x10013efe`, `0x10013ff1`) and take each node through its matrix as they
    /// ask (`0x1000cf31`). So a rotor's faces follow it exactly as a door's do, whatever turns
    /// them (docs/28, "Every component is stepped"). Here the faces are kept in the world, so a
    /// turning node's are worked out again when it moves: the nine class-26 records that name
    /// channels turn 3205 faces in all, 2689 of them on `fr_l_mtp`.
    pub fn follow(&mut self, parts: &[Part]) {
        for n in &mut self.nodes {
            let Some(part) = parts.get(n.part) else { continue };
            let Some(pose) = part.nodes.get(n.node) else { continue };
            if n.pose.as_ref() == Some(pose) {
                continue;
            }
            let mesh = &part.mesh;
            let Some(slot) = part.slot(n.node).and_then(|s| mesh.slots.get(usize::from(s))) else {
                continue;
            };
            let first = usize::from(slot.first_triangle).min(mesh.triangles.len());
            let place = |v: [f32; 3]| vec(pose.apply(v.map(|x| f64::from(x * part.scale))));
            for (k, f) in n.faces.clone().enumerate() {
                let t = first + k;
                let [a, b, c] = mesh.triangles[t].map(|v| place(mesh.positions[usize::from(v)]));
                let normal = mesh.face_normals.get(t).map_or_else(
                    || (b - a).cross(c - a).normalize_or_zero(),
                    |m| {
                        vec(parkan_formats::pose::rotate(pose.rotation, m.map(f64::from))).normalize_or_zero()
                    },
                );
                let face = &mut self.faces[f];
                (face.a, face.b, face.c, face.normal) = (a, b, c, normal);
            }
            let [cx, cy, cz, _] = slot.sphere;
            n.centre = place([cx, cy, cz]);
            n.pose = Some(*pose);
        }
    }

    /// Face `f` of `node` where the two walk-face queries have it: **at the model's own size,
    /// whatever scale the object is placed at**. Both visitors test a node by its sphere scaled
    /// (`AniMesh.dll:0x10015b7b`-`0x10015bed`, `0x1000ceab`-`0x1000cf1d`) and then take each
    /// triangle's corners through the node's matrix as the file has them (`0x10015ca0`-`0x10015d2e`,
    /// `0x1000cfa0`-`0x1000d02b`), and that matrix carries a scaled translation and no scale. The
    /// segment's and the push-out's do scale (`0x10010e69`-`0x10010eaa`, `0x1000e20b`-`0x1000e25e`).
    pub fn walked(&self, node: &SolidNode, f: usize) -> SolidFace {
        let mut face = self.faces[f];
        if node.scale != 1.0
            && let Some(pose) = &node.pose
        {
            let origin = vec(pose.translation);
            let own = |v: Vec3| origin + (v - origin) / node.scale;
            (face.a, face.b, face.c) = (own(face.a), own(face.b), own(face.c));
        }
        face
    }

    /// Interface `0x25` slot 2 (`AniMesh.dll:0x1000ccb0`, `0x1000cfa0`) as the ground contact asks
    /// it: the walkable face under or over `p` nearest by height. A node is visited when `p`
    /// lies, in x and y, within its sphere's radius plus 0.5. A face steeper than 80° is
    /// refused. Inside the triangle in x and y the height is its plane's; outside, against the
    /// first edge `p` lies beyond, the nearer end's height past an end or the height along the
    /// edge, refused farther than 0.5 off (`0x1000d220`, `0x1000d145`). `up` keeps faces at or
    /// above `p`, otherwise at or below (`0x1000d161`–`0x1000d18f`). It passes a batch flagged
    /// [`GROUND_SKIPS_BATCH`] and a triangle flagged [`GROUND_SKIPS_FACE`]. Returns the face and
    /// its height.
    ///
    /// A door's leaf is among them, wherever its channel has put it, open or shut: the query
    /// poses the mesh first (`0x1000ccc3`) and asks nothing of the building's doors, where the
    /// push-out asks `IsDoorOpen` (`0x1000dd13`).
    pub fn ground_face(&self, p: Vec3, up: bool) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for node in &self.nodes {
            if node.centre.truncate().distance(p.truncate()) > node.radius + WALK_MARGIN {
                continue;
            }
            for f in node.faces.clone() {
                let face = &self.walked(node, f);
                if face.normal.z < WALKABLE_NORMAL_Z
                    || face.batch_flags & GROUND_SKIPS_BATCH != 0
                    || face.triangle_flags & GROUND_SKIPS_FACE != 0
                {
                    continue;
                }
                let Some(z) = height_at(face, p) else { continue };
                if (up && z < p.z) || (!up && z > p.z) {
                    continue;
                }
                if best.is_none_or(|(_, bz)| (z - p.z).powi(2) < (bz - p.z).powi(2)) {
                    best = Some((f, z));
                }
            }
        }
        best
    }

    /// Interface `0x18` slot 7 (`AniMesh.dll:0x10013fe0`) asked along z, which is all `IWorld`
    /// slot 8 asks of an object (`Terrain.dll:0x10025c03`): the height of every face over or under
    /// `(x, y)`, in the nodes whose spheres lie over the point (`0x10015b60`). It is not
    /// [`Solid::ground_face`]'s visit: the point has to lie inside the triangle, with no margin,
    /// and a face is taken **however steep and whichever way it faces**, all but one whose normal
    /// lies level (`0x10015d77`). A batch with a bit of `skip_batch` is passed.
    pub fn column(&self, x: f32, y: f32, skip_batch: u32) -> impl Iterator<Item = f32> + '_ {
        let at = glam::Vec2::new(x, y);
        self.nodes
            .iter()
            .filter(move |n| n.centre.truncate().distance(at) <= n.radius)
            .flat_map(move |n| n.faces.clone().map(move |f| self.walked(n, f)))
            .filter(move |f| f.normal.z != 0.0 && f.batch_flags & skip_batch == 0)
            .filter_map(move |f| height_over(&f, x, y))
    }
}

/// The height of a face's plane at `(x, y)`, if the point lies inside its triangle seen along z.
fn height_over(f: &SolidFace, x: f32, y: f32) -> Option<f32> {
    let (a, b, c) = (f.a, f.b, f.c);
    let den = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
    if den.abs() < 1e-9 {
        return None;
    }
    let l1 = ((b.y - c.y) * (x - c.x) + (c.x - b.x) * (y - c.y)) / den;
    let l2 = ((c.y - a.y) * (x - c.x) + (a.x - c.x) * (y - c.y)) / den;
    let l3 = 1.0 - l1 - l2;
    (l1 >= -1e-5 && l2 >= -1e-5 && l3 >= -1e-5).then_some(l1 * a.z + l2 * b.z + l3 * c.z)
}

/// The height a face gives at `p`'s x and y: its plane's inside the triangle, and
/// against the first edge `p` lies beyond outside it, within the 0.5 margin.
fn height_at(face: &SolidFace, p: Vec3) -> Option<f32> {
    let n = face.normal;
    let corners = [face.a, face.b, face.c];
    let flat = |v: Vec3| v.truncate();
    let q = flat(p);
    // Edges by the triangle's own winding seen from above, whichever way it runs.
    let turn = (flat(face.b) - flat(face.a)).perp_dot(flat(face.c) - flat(face.a)).signum();
    let side = |u: glam::Vec2, v: glam::Vec2| turn * (v - u).perp_dot(q - u);
    for e in 0..3 {
        let (u, v) = (corners[e], corners[(e + 1) % 3]);
        if side(flat(u), flat(v)) >= 0.0 {
            continue;
        }
        // Beyond this edge: measured against it.
        let along = flat(v) - flat(u);
        let length2 = along.length_squared();
        let s = if length2 > 0.0 { (q - flat(u)).dot(along) / length2 } else { 0.0 };
        let (at, z) = if s <= 0.0 {
            (flat(u), u.z)
        } else if s >= 1.0 {
            (flat(v), v.z)
        } else {
            (flat(u) + along * s, u.z + (v.z - u.z) * s)
        };
        return (at.distance_squared(q) <= WALK_MARGIN * WALK_MARGIN).then_some(z);
    }
    (n.z.abs() > 1e-6).then(|| face.a.z - (n.x * (p.x - face.a.x) + n.y * (p.y - face.a.y)) / n.z)
}

/// How a sphere at `centre` of `radius` touches a face (`AniMesh.dll:0x1000e900`): the
/// distance and the unit direction from the touching point to the centre, or none.
///
/// The face is passed over when its plane lies behind the centre or more than the radius in
/// front of it. The centre's projection onto the plane is the point while it lies inside the
/// edges, taken in the order a→b, b→c, c→a. Past the first edge it lies beyond, that edge
/// alone decides (`0x1000eb70`): the projection must lie within √(r² − h²) of the edge's
/// line, h the height over the plane, and the point is the projection's foot on the edge,
/// or the edge's start or end past them, which must then lie within the radius
/// (`0x1000ebb2`, `0x1000ec51`, `0x1000eccf`). A corner nearer through another edge is not
/// looked for.
fn touch(face: &SolidFace, centre: Vec3, radius: f32) -> Option<(f32, Vec3)> {
    let n = face.normal;
    let height = n.dot(centre - face.a);
    if !(0.0..=radius).contains(&height) {
        return None;
    }
    let q = centre - n * height;
    let beyond = [(face.a, face.b), (face.b, face.c), (face.c, face.a)].into_iter().find_map(|(from, to)| {
        let length = (to - from).length();
        let e = (to - from).normalize_or_zero();
        let side = e.cross(n).dot(q - from);
        (side > 0.0).then_some((from, to, e, length, side))
    });
    let (at, distance) = match beyond {
        None => (q, height),
        Some((from, to, e, length, side)) => {
            if radius * radius - height * height < side * side {
                return None;
            }
            let along = (q - from).dot(e);
            if along < 0.0 || along > length {
                let corner = if along < 0.0 { from } else { to };
                let d = centre.distance(corner);
                if d > radius {
                    return None;
                }
                (corner, d)
            } else {
                (from + e * along, (side * side + height * height).sqrt())
            }
        }
    };
    (distance > 1e-6).then(|| (distance, (centre - at).normalize_or_zero()))
}

/// A one-sided crossing (`Ngi32.dll`'s `g_FastProc` slot `+0xb4`, `0x1001fa00`): the segment
/// from `p0` to `p1` meets the plane of `face` running against its normal, `p0` in front of it
/// or on it and `p1` strictly behind. The point where it meets it.
fn crossing(face: &SolidFace, p0: Vec3, p1: Vec3) -> Option<Vec3> {
    let along = (p1 - p0).dot(face.normal);
    if along >= -f32::MIN_POSITIVE {
        return None;
    }
    let front = face.normal.dot(p0 - face.a);
    if front < 0.0 || -along <= front {
        return None;
    }
    Some(p0 + (p1 - p0) * (front / -along))
}

/// Whether `q`, on the plane of `face`, lies in its triangle as the hidden-face test takes it
/// (`AniMesh.dll:0x1000d8d3`–`0x1000dab8`): on the plane dropping the axis the normal is
/// largest along (x before y, and either before z on a tie), each edge in the order c→a,
/// a→b, b→c gives the cross product's component times the normal's. The first edge within
/// 1e-5 of 0 lets the point in at once; one below 0 keeps it out; three above let it in.
fn hides(face: &SolidFace, q: Vec3) -> bool {
    let n = face.normal;
    let axis = if n.y.abs() > n.x.abs() { 1 } else { 0 };
    let axis = if n.z.abs() > n[axis].abs() { 2 } else { axis };
    for (prev, cur) in [(face.c, face.a), (face.a, face.b), (face.b, face.c)] {
        let v = (cur - prev).cross(q - prev)[axis] * n[axis];
        if v.abs() <= HIDDEN_EDGE {
            return true;
        }
        if v < 0.0 {
            return false;
        }
    }
    true
}

/// How near 0 an edge's value lets a point into a hiding face (`AniMesh.dll:0x1002097c`).
pub const HIDDEN_EDGE: f32 = 1e-5;

/// Whether a face lets a mover through: a triangle flagged 4, a batch flagged 8
/// ([`COLLISION_SKIPS_BATCH`]), and in the push-out a floor -- a triangle flagged 2 -- unless the
/// mover's collision flags carry 8, which `keeps_floors` says (`Control.dll:0x1001db1e`-
/// `0x1001dbd1`). The segment's own filter drops triangles flagged 4 alone (`0x1001dbad`), so
/// [`push`]'s first step and [`blocked`] keep the floors for every mover.
///
/// Those flags are its control's current state's word, set through the collision object's
/// slot 5 (`Control.dll:0x1001f670`, from `0x10007bd0`): 8 unless the word carries 4, the bit a
/// walker's every state has and a flyer's none (docs/24, "The ground inside a building").
///
/// **A triangle flagged `0x20` does not pass** ([`SEE_THROUGH_FACE`]): the pair's triangle mask
/// is 4 (`0x1001dbad`, `0x1001dbce`) where a round's is `0x24`, and of the 31 filters the
/// install fills none hands the push-out that bit (docs/07, "Who fills a face query's
/// filter"). What lets a mover over the energy bridge's join, whose cap carries the bit, is
/// not a filter: a mover standing on a building is in that building's own collision manager and
/// is paired with it alone, so the far half's cap is never asked while it faces the mover
/// (docs/24, "The cap where two halves meet"; `collision_push` in `parkan-world`).
///
/// **A control pod's canopy is a wall too**: the 234 `B_COMP_3G` faces, flagged `0x20` in
/// two-sided batches whose word is `0x102`, upright and facing out of their ring. Every pod
/// waits with its ring hung 5.48 to 5.80 m over its pad (8.67 on the hangar's), or, the main
/// teleport's, under its pad's floor, and lowers it only round an object already in its zone
/// (`Terrain.dll:0x100577df`). A mover whose sphere reaches over the ring's lower edge from
/// outside is pushed from the edge's nearest point (`AniMesh.dll:0x1000e900`, `0x1000eb70`), out
/// and down; on a building's floor the machine takes a push that points down whole
/// (`Control.dll:0x1000c9eb`, [`crate::machine`]), and its ground contact lifts the drop back in
/// the same frame, so what holds it is the outward share against its step (docs/24, "A pod's
/// canopy and a mover too tall for it").
fn passes(face: &SolidFace, keeps_floors: bool) -> bool {
    let floors = if keeps_floors { 0 } else { FLOOR_FACE };
    face.triangle_flags & (COLLISION_SKIPS_FACE | floors) != 0
        || face.batch_flags & COLLISION_SKIPS_BATCH != 0
}

/// Whether a straight move from `start` to `end` runs into a shut face of `obstacle` — a wall
/// between the two. It is the push's own first step (`0x1001dd42`): a face the segment meets
/// against its normal, the doors that stand open and the faces a mover passes left out. A walk
/// planned over the areal map knows nothing of a building's walls (docs/24, "What the links
/// cost"), so a walk into one asks this before it sets off. It meets every shut face it crosses,
/// as [`push`]'s first step does with no walk; against a building the pair's goes through its
/// cells instead.
pub fn blocked(start: Vec3, end: Vec3, obstacle: &Solid) -> bool {
    // The segment's filter: the floors stop it, whoever moves (`0x1001dbad`).
    obstacle
        .nodes
        .iter()
        .filter(|n| !n.open)
        .flat_map(|n| n.faces.clone())
        .map(|f| &obstacle.faces[f])
        .filter(|f| !passes(f, true))
        .any(|face| {
            crate::hit::plane_crossing(start, end, face.normal, face.a)
                .is_some_and(|q| inside(q, face.a, face.b, face.c, face.normal))
        })
}

/// A mover's sphere, from `start` to `end`, against an obstacle's faces
/// (`Control.dll:0x1001daf0`): the push its move takes.
///
/// 1. **Faces stop it.** A face its centre's segment runs into against the normal puts
///    its end back at its start (`0x1001dd42`): the query hands back the first face it strikes,
///    from either side in a two-sided batch, and the pair stops the mover only if its move runs
///    against that face's normal (`0x1001dd42`-`0x1001dd78`). The segment's filter keeps the
///    floors for every mover (`0x1001dbad`).
/// 2. **The shape pushes it out** (`AniMesh.dll:0x1000d410`): every face within the
///    sphere at its end that the segment's filter lets through, nearest first, less those
///    whose centroid another such face hides from the centre, adds to the push what its depth
///    still needs, square to the push so far; the push is held to 4r. A doorway's quads are
///    in batches flagged 8, so they neither push nor hide the door behind them.
///
/// A face touches the sphere as [`touch`] reads `0x1000e900`, and hides another as the test
/// at `0x1000d7a5` reads it ([`crossing`], [`hides`]).
///
/// A mover whose collision flags carry 8 (`keeps_floors`) is pushed out by the floors as well
/// ([`passes`]).
///
/// STAND-IN: docs/24-motion/evidence/collision.md -- the small-face stop needs
/// the mover's class 3 or more, and the hero's is taken as its size class, 2, so it never
/// applies.
///
/// Against a building, `walk` is its part 0 and the lists of its cells, and the segment of step
/// 1 is `CBuilding`'s own face query (`Terrain.dll:0x1005a6c0`, [`crate::cells::Lists::first_face`]),
/// which the pair reaches through the agent's collision object asking its `CBuilding` for
/// interface `0x18`: it meets the faces of the rooms the segment starts in, or the exterior's,
/// and goes on through each portal it strikes into the room the portal names, a shut doorway's
/// too, whose conditional `0x20` neither the walk (`0x1005b04e`, the batch word's 8 alone) nor
/// either filter of the pair's (`Control.dll:0x1001db48`, 8 and `0x200`) asks about. So from
/// outside its room the segment meets a door's faces only through a doorway, and runs through
/// 356 of the 506 faces whose front stands in no room from a quarter metre; what holds a mover
/// at such a shut door is step 2, which visits the agent's nodes whole, a door's unless it
/// stands open (`AniMesh.dll:0x1000dd13`). With no walk, an obstacle that is no building, the
/// segment meets every shut face it crosses.
pub fn push(
    start: Vec3,
    end: Vec3,
    radius: f32,
    obstacle: &Solid,
    keeps_floors: bool,
    walk: Option<(&crate::cells::Lists, &Part)>,
) -> Vec3 {
    let mut end = end;
    let mut total = Vec3::ZERO;
    let move_ = end - start;
    if move_.length_squared() > 0.0 {
        let stopped = match walk {
            // The walk strikes a two-sided face from behind as well; the pair stops the mover
            // only where its move runs against the struck face's normal (`0x1001dd42`-
            // `0x1001dd78`), so one leaving a pod's lowered canopy from inside goes through it.
            Some((lists, part)) => lists
                .first_face(obstacle, part, start, end, |f| passes(f, true))
                .is_some_and(|(f, _)| move_.dot(obstacle.faces[f].normal) < 0.0),
            None => {
                let shut = obstacle.nodes.iter().filter(|n| !n.open).flat_map(|n| n.faces.clone());
                shut.map(|f| &obstacle.faces[f]).filter(|f| !passes(f, true)).any(|face| {
                    move_.dot(face.normal) < 0.0
                        && crate::hit::plane_crossing(start, end, face.normal, face.a)
                            .is_some_and(|q| inside(q, face.a, face.b, face.c, face.normal))
                })
            }
        };
        if stopped {
            total = start - end;
            end = start;
        }
    }

    // Gather every face the sphere at its end touches, nearest first (`0x1000dfe0`, `0x1000e900`),
    // out of those the segment's filter lets through: the push-out hands its third argument to the
    // walk over the triangles (`0x1000d56b`, `0x10007e90`). So the floors are gathered for every
    // mover, and hide what is behind them, and a doorway's quads, batches flagged 8, are not, and
    // do not hide the door's leaves.
    let mut near: Vec<(f32, Vec3, usize)> = Vec::new();
    for node in obstacle.nodes.iter().filter(|n| !n.open) {
        if node.centre.distance(end) > node.radius + radius {
            continue;
        }
        for f in node.faces.clone().filter(|&f| !passes(&obstacle.faces[f], true)) {
            if let Some((distance, direction)) = touch(&obstacle.faces[f], end, radius) {
                near.push((distance, direction, f));
            }
        }
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Drop the hidden faces (`0x1000d7a5`–`0x1000dac0`), from the farthest to the nearest: a
    // face goes when the segment from the centre to its centroid crosses another face still
    // gathered, from its front into its back, inside its triangle -- or from its back into its
    // front as well where the hider's batch word carries 2 (`0x1000d86c`), the batch's own
    // flags dword. A face dropped hides nothing after.
    let mut i = near.len();
    while i > 0 {
        i -= 1;
        let face = &obstacle.faces[near[i].2];
        let centroid = (face.a + face.b + face.c) / 3.0;
        let hidden = near.iter().enumerate().rev().any(|(j, &(_, _, g))| {
            let other = &obstacle.faces[g];
            let two_sided = other.batch_flags & BATCH_TWO_SIDED != 0;
            let crossed = crossing(other, end, centroid)
                .or_else(|| two_sided.then(|| crossing(other, centroid, end)).flatten());
            j != i && crossed.is_some_and(|q| hides(other, q))
        });
        if hidden {
            near.remove(i);
        }
    }
    // Then filter (`0x1000db93`).
    let kept: Vec<(f32, Vec3)> = near
        .iter()
        .filter(|&&(_, _, f)| !passes(&obstacle.faces[f], keeps_floors))
        .map(|&(d, n, _)| (d, n))
        .collect();

    // Accumulate nearest first (`0x1000dd7d`–`0x1000def8`).
    let mut p = Vec3::ZERO;
    for (distance, d) in kept {
        let depth = radius - distance;
        let s = p.dot(d);
        if s >= depth {
            continue;
        }
        let pp = p.length_squared();
        let square = if pp <= 1e-4 { d } else { d - p * (d.dot(p) / pp) };
        let dd = square.dot(d);
        p += if dd.abs() <= 0.002 {
            square.normalize_or_zero() * (depth - s)
        } else {
            square * ((depth - s) / dd)
        };
    }
    let most = PUSH_RADII * radius;
    if p.length() > most {
        p = p.normalize_or_zero() * most;
    }
    total + p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A solid of nothing but its nodes, each (part, node, faces).
    fn of_nodes(nodes: &[(usize, usize, usize)]) -> Solid {
        let mut next = 0;
        let nodes = nodes.iter().map(|&(part, node, faces)| {
            next += faces;
            let faces = next - faces..next;
            SolidNode {
                centre: Vec3::ZERO,
                radius: 0.0,
                faces,
                part,
                node,
                open: false,
                pose: None,
                scale: 1.0,
            }
        });
        Solid {
            centre: Vec3::ZERO,
            radius: 0.0,
            ground: true,
            present: true,
            mass: 0.0,
            faces: Vec::new(),
            nodes: nodes.collect(),
        }
    }

    #[test]
    fn a_held_face_is_the_same_one_once_another_nodes_stage_has_moved_it() {
        // The second node's next stage has 4 faces of its 10, and the third is knocked off.
        let old = of_nodes(&[(0, 1, 8), (0, 2, 10), (0, 3, 6), (1, 3, 6)]);
        let new = of_nodes(&[(0, 1, 8), (0, 2, 4), (1, 3, 6)]);
        assert_eq!(new.face_from(&old, 5), Some(5), "before it, nothing moves");
        assert_eq!(new.face_from(&old, 16), Some(11), "its own faces are others now, and still its own");
        assert_eq!(new.face_from(&old, 20), None, "a node gone takes its own with it");
        assert_eq!(new.face_from(&old, 26), Some(14), "after it, each is where its node is");
        assert_eq!(new.face_from(&old, 30), None, "and one past the end was none");
    }

    /// A building of two nodes: an exterior, and a room whose floor at 0 and ceiling at 4 are
    /// an L -- the square from 0 to 10 less its corner past (5, 5) -- so its box holds a
    /// corner the room does not. `flags` are the room's.
    fn hall(flags: u16, at: Vec3) -> Part {
        use parkan_formats::mesh::{Mesh, NO_SLOT, Node, Slot};
        use parkan_formats::pose::{IDENTITY, Pose};
        let l = [[0.0, 0.0], [10.0, 0.0], [10.0, 5.0], [5.0, 5.0], [5.0, 10.0], [0.0, 10.0]];
        let mut positions = Vec::new();
        for z in [0.0, 4.0] {
            positions.extend(l.iter().map(|&[x, y]| [x, y, z]));
        }
        let fan = [[0u16, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 5]];
        let triangles: Vec<[u16; 3]> =
            fan.iter().copied().chain(fan.iter().map(|t| t.map(|v| v + 6))).collect();
        let node = |name: &str, flags: u16, slot: u16| Node {
            name: name.into(),
            flags,
            parent: 0xFFFF,
            anim_start: 0xFFFF,
            fallback_key: 0,
            slot_index: std::array::from_fn(|k| if k == 0 { slot } else { NO_SLOT }),
        };
        let mesh = Mesh {
            name: "hall".into(),
            positions,
            normals: Vec::new(),
            uv: Vec::new(),
            lightmap_uv: Vec::new(),
            nodes: vec![node("o01", 0, NO_SLOT), node("i01", flags, 0)],
            slots: vec![Slot {
                first_triangle: 0,
                triangle_count: triangles.len() as u16,
                first_batch: 0,
                batch_count: 0,
                aabb_min: [0.0, 0.0, 0.0],
                aabb_max: [10.0, 10.0, 4.0],
                sphere: [5.0, 5.0, 2.0, 7.4],
                area: 0.0,
                volume: 0.0,
            }],
            triangles,
            batches: Vec::new(),
            face_two_sided: Vec::new(),
            face_flags: Vec::new(),
            face_normals: Vec::new(),
            face_links: Vec::new(),
            keys: Vec::new(),
            frame_map: Vec::new(),
            frame_count: 0,
            sphere: None,
            corners: None,
            room_lights: Vec::new(),
        };
        let pose = Pose { translation: [at.x, at.y, at.z].map(f64::from), ..IDENTITY };
        Part {
            mesh: std::rc::Rc::new(mesh),
            nodes: vec![pose, pose],
            scale: 1.0,
            life: None,
            portals: std::rc::Rc::default(),
            host: None,
        }
    }

    /// The camera stands in a room when it lies in the room's box and a line through it
    /// crosses the room's faces an odd number of times to either side
    /// (`Terrain.dll:0x100592af`, `AniMesh.dll:0x10010550`): the weather is not drawn there.
    #[test]
    fn a_point_is_in_a_room_inside_its_box_and_between_its_floor_and_its_ceiling() {
        use parkan_formats::mesh::{NODE_CELL, NODE_INTERIOR};
        let at = Vec3::new(100.0, 200.0, 30.0);
        let room = [hall(NODE_CELL | NODE_INTERIOR, at)];
        assert!(in_a_room(&room, at + Vec3::new(2.0, 2.0, 1.5)), "under its ceiling, over its floor");
        assert!(in_a_room(&room, at + Vec3::new(2.0, 8.0, 3.9)), "in the L's other arm");
        assert!(
            !in_a_room(&room, at + Vec3::new(8.0, 8.0, 1.5)),
            "in the box, but in the corner the L leaves out"
        );
        assert!(!in_a_room(&room, at + Vec3::new(2.0, 2.0, 5.0)), "over the roof, out of the box");
        assert!(!in_a_room(&room, at + Vec3::new(-1.0, 2.0, 1.5)), "outside the wall");
        assert!(!in_a_room(&room, Vec3::new(2.0, 2.0, 1.5)), "the room is where the building stands");
        // A cell without the interior bit is the exterior's, and a node without the cell's 4
        // is drawn with the cell it hangs under: neither is a room.
        assert!(!in_a_room(&[hall(NODE_CELL, at)], at + Vec3::new(2.0, 2.0, 1.5)));
        assert!(!in_a_room(&[hall(NODE_INTERIOR, at)], at + Vec3::new(2.0, 2.0, 1.5)));
    }

    fn quad(z: f32, normal: Vec3) -> Solid {
        let (a, b, c, d) = (
            Vec3::new(0.0, 0.0, z),
            Vec3::new(10.0, 0.0, z),
            Vec3::new(10.0, 10.0, z),
            Vec3::new(0.0, 10.0, z),
        );
        let face = |a, b, c| SolidFace {
            a,
            b,
            c,
            normal,
            triangle_flags: 0,
            batch_flags: 0,
            surface: Some(5),
            damage_rate: 0.0,
            skin: None,
            links: [NO_LINK; 3],
        };
        Solid {
            centre: Vec3::new(5.0, 5.0, z),
            radius: 7.1,
            ground: true,
            present: true,
            mass: 0.0,
            faces: vec![face(a, b, c), face(a, c, d)],
            nodes: vec![SolidNode {
                centre: Vec3::new(5.0, 5.0, z),
                radius: 7.1,
                faces: 0..2,
                part: 0,
                node: 0,
                open: false,
                pose: None,
                scale: 1.0,
            }],
        }
    }

    #[test]
    fn a_deck_answers_the_walk_face_query_above_or_below_and_half_a_metre_past_its_edge() {
        let deck = quad(3.0, Vec3::Z);
        assert_eq!(deck.ground_face(Vec3::new(5.0, 5.0, 1.0), true).map(|(_, z)| z), Some(3.0));
        assert_eq!(deck.ground_face(Vec3::new(5.0, 5.0, 1.0), false), None, "nothing below");
        assert_eq!(deck.ground_face(Vec3::new(5.0, 5.0, 4.0), false).map(|(_, z)| z), Some(3.0));
        assert!(deck.ground_face(Vec3::new(10.4, 5.0, 4.0), false).is_some(), "0.4 past the edge");
        assert!(deck.ground_face(Vec3::new(10.6, 5.0, 4.0), false).is_none(), "0.6 past it");
        let wall = quad(3.0, Vec3::X);
        assert!(wall.ground_face(Vec3::new(5.0, 5.0, 4.0), false).is_none(), "steeper than 80 degrees");
    }

    /// Interface `0x18` slot 7 is not slot 2 of `0x25`: no margin, no limit on the slope and no
    /// side (`AniMesh.dll:0x10015ca0`; its one test of the normal, `0x10015d77`).
    #[test]
    fn a_column_takes_a_face_however_steep_and_from_either_side_but_none_past_its_edge() {
        let at = |s: &Solid, x: f32| s.column(x, 5.0, 0).next();
        for normal in [Vec3::Z, -Vec3::Z, Vec3::new(1.0, 0.0, 0.01), Vec3::new(1.0, 0.0, -0.01)] {
            let deck = quad(3.0, normal);
            assert_eq!([at(&deck, 5.0), at(&deck, 10.4)], [Some(3.0), None], "{normal}");
        }
        assert_eq!(at(&quad(3.0, Vec3::X), 5.0), None, "a normal that lies level");
        let mut small = quad(3.0, Vec3::Z);
        small.nodes[0].radius = 2.0;
        assert_eq!([at(&small, 6.9), at(&small, 7.4)], [Some(3.0), None], "outside the node's sphere");
    }

    #[test]
    fn a_sphere_is_pushed_out_of_a_wall_and_stopped_by_one_it_moves_into() {
        // A wall at x = 0 facing -x, from y -10 to 10 and z -10 to 10.
        let (a, b, c, d) = (
            Vec3::new(0.0, -10.0, -10.0),
            Vec3::new(0.0, 10.0, -10.0),
            Vec3::new(0.0, 10.0, 10.0),
            Vec3::new(0.0, -10.0, 10.0),
        );
        let face = |a, b, c| SolidFace {
            a,
            b,
            c,
            normal: -Vec3::X,
            triangle_flags: 0,
            batch_flags: 0,
            surface: None,
            damage_rate: 0.0,
            skin: None,
            links: [NO_LINK; 3],
        };
        let wall = Solid {
            centre: Vec3::ZERO,
            radius: 14.2,
            ground: false,
            present: true,
            mass: 0.0,
            faces: vec![face(a, c, b), face(a, d, c)],
            nodes: vec![SolidNode {
                centre: Vec3::ZERO,
                radius: 14.2,
                faces: 0..2,
                part: 0,
                node: 0,
                open: false,
                pose: None,
                scale: 1.0,
            }],
        };
        // Standing 1.5 in front of it with a radius of 2: pushed back by 0.5.
        let p = push(Vec3::new(-1.5, 0.0, 0.0), Vec3::new(-1.5, 0.0, 0.0), 2.0, &wall, false, None);
        assert!((p - Vec3::new(-0.5, 0.0, 0.0)).length() < 1e-4, "{p}");
        // Walking through it: the end goes back to the start.
        let p = push(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 2.0, &wall, false, None);
        assert!((p.x - -4.0).abs() < 1e-4, "{p}");
        // Leaves pass.
        let mut leaves = wall.clone();
        leaves.faces.iter_mut().for_each(|f| f.triangle_flags = COLLISION_SKIPS_FACE);
        assert_eq!(
            push(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 2.0, &leaves, false, None),
            Vec3::ZERO
        );
        // A see-through face does not: the pair's triangle mask is 4 where a round's is 0x24
        // (`Control.dll:0x1001dbad`, `0x1001dbce`), so console glass and the end cap the energy
        // bridge carries where its halves meet are walls to a mover that is paired with them.
        let mut glass = wall.clone();
        glass.faces.iter_mut().for_each(|f| f.triangle_flags = SEE_THROUGH_FACE);
        let p = push(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 2.0, &glass, false, None);
        assert!((p.x - -4.0).abs() < 1e-4, "glass stops a mover as a wall does: {p}");
        assert!(blocked(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), &glass));
        // And only from its front: a mover behind the plane is neither stopped nor pushed
        // (`0x1001dd42`, `AniMesh.dll:0x1000e900`), which is how a half's own cap lets it by.
        assert_eq!(
            push(Vec3::new(3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 2.0, &glass, false, None),
            Vec3::ZERO
        );
        // Nor does its batch word let it by: the bridge's own 0x100, and a control pod's canopy's
        // two-sided 0x102, which only the hider test asks about (`AniMesh.dll:0x1000d865`).
        for word in [0x100, 0x102] {
            glass.faces.iter_mut().for_each(|f| f.batch_flags = word);
            assert!(blocked(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), &glass), "{word:#x}");
            let p = push(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 2.0, &glass, false, None);
            assert!((p.x - -4.0).abs() < 1e-4, "{word:#x}: {p}");
        }
        // A doorway or portal quad is a wall whose batch word carries 8: every mover passes it.
        let mut portal = wall.clone();
        portal.faces.iter_mut().for_each(|f| f.batch_flags = 0x4108);
        assert_eq!(
            push(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 2.0, &portal, true, None),
            Vec3::ZERO
        );
        assert!(!blocked(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), &portal));
        // A floor pushes only a mover whose collision flags carry 8: a flyer, not a walker.
        let mut floor = wall.clone();
        floor.faces.iter_mut().for_each(|f| f.triangle_flags = FLOOR_FACE);
        assert_eq!(
            push(Vec3::new(-1.5, 0.0, 0.0), Vec3::new(-1.5, 0.0, 0.0), 2.0, &floor, false, None),
            Vec3::ZERO
        );
        let p = push(Vec3::new(-1.5, 0.0, 0.0), Vec3::new(-1.5, 0.0, 0.0), 2.0, &floor, true, None);
        assert!((p - Vec3::new(-0.5, 0.0, 0.0)).length() < 1e-4, "{p}");
        // But the segment's filter drops triangles flagged 4 alone (`0x1001dbad`): a centre that
        // would cross a floor against its normal is stopped whatever the mover's flags, and the
        // wall test a walk asks is the same segment.
        let p = push(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 2.0, &floor, false, None);
        assert!((p.x - -4.0).abs() < 1e-4, "a walker's centre does not cross a floor: {p}");
        assert!(blocked(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), &floor));
    }

    fn face(a: Vec3, b: Vec3, c: Vec3, triangle_flags: u16) -> SolidFace {
        let normal = (b - a).cross(c - a).normalize();
        SolidFace {
            a,
            b,
            c,
            normal,
            triangle_flags,
            batch_flags: 0,
            surface: None,
            damage_rate: 0.0,
            skin: None,
            links: [NO_LINK; 3],
        }
    }

    #[test]
    fn past_its_first_edge_a_triangle_is_touched_along_that_edge_alone() {
        // A floor triangle facing up; the centre 1 above and beyond both of its corner's edges.
        let t = face(Vec3::ZERO, Vec3::new(4.0, 0.0, 0.0), Vec3::new(0.0, 4.0, 0.0), 0);
        let inside = touch(&t, Vec3::new(1.0, 1.0, 1.0), 2.0).unwrap();
        assert!((inside.0 - 1.0).abs() < 1e-6 && inside.1 == Vec3::Z);
        // Beyond a→b only: the foot on it.
        let (d, dir) = touch(&t, Vec3::new(2.0, -1.0, 1.0), 2.0).unwrap();
        assert!(
            (d - 2f32.sqrt()).abs() < 1e-5 && (dir - Vec3::new(0.0, -1.0, 1.0).normalize()).length() < 1e-5
        );
        // Beyond a→b and c→a near the corner: a→b, the first, decides, and its start is the point.
        let (d, dir) = touch(&t, Vec3::new(-0.5, -0.5, 1.0), 2.0).unwrap();
        assert!((d - 1.5f32.sqrt()).abs() < 1e-5, "{d}");
        assert!((dir - Vec3::new(-0.5, -0.5, 1.0).normalize()).length() < 1e-5);
        // Beyond b→c alone, but 1.6 off its line with 1 of height: √(4 − 1) = 1.73 lets it in.
        assert!(touch(&t, Vec3::new(3.13, 3.13, 1.0), 2.0).is_some());
        assert!(touch(&t, Vec3::new(3.3, 3.3, 1.0), 2.0).is_none());
        // Behind the plane, or farther than the radius in front: nothing.
        assert!(touch(&t, Vec3::new(1.0, 1.0, -0.1), 2.0).is_none());
        assert!(touch(&t, Vec3::new(1.0, 1.0, 2.1), 2.0).is_none());
    }

    #[test]
    fn a_canopy_face_over_a_spheres_centre_pushes_it_out_and_down_from_its_lower_edge() {
        // A pod's glass: an upright face facing -x at x = 0, its lower edge 5.6 up, in a
        // two-sided 0x102 batch; a sphere of 4.38 whose centre stands 4.16 under the edge.
        let (r, s) = (4.38f32, 4.16f32);
        let mut glass =
            face(Vec3::new(0.0, -3.0, 5.6), Vec3::new(0.0, -3.0, 11.0), Vec3::new(0.0, 3.0, 5.6), 0x20);
        glass.batch_flags = 0x102;
        assert!(glass.normal.x < -0.999);
        let canopy = Solid {
            centre: Vec3::new(0.0, 0.0, 8.0),
            radius: 6.0,
            ground: true,
            present: true,
            mass: 0.0,
            faces: vec![glass],
            nodes: vec![SolidNode {
                centre: Vec3::new(0.0, 0.0, 8.0),
                radius: 6.0,
                faces: 0..1,
                part: 0,
                node: 0,
                open: false,
                pose: None,
                scale: 1.0,
            }],
        };
        for h in [0.3f32, 0.76, 1.2] {
            let at = Vec3::new(-h, 0.0, 5.6 - s);
            let p = push(at, at, r, &canopy, false, None);
            let d = (s * s + h * h).sqrt();
            assert!((p.x - -(r - d) * h / d).abs() < 1e-4, "out by (r - D) h / D at {h}: {p}");
            assert!((p.z - -(r - d) * s / d).abs() < 1e-4, "down by (r - D) s / D at {h}: {p}");
        }
        // Behind its plane, or with the edge farther than the radius, it pushes nothing.
        assert_eq!(
            push(Vec3::new(0.2, 0.0, 1.44), Vec3::new(0.2, 0.0, 1.44), r, &canopy, false, None),
            Vec3::ZERO
        );
        assert_eq!(
            push(Vec3::new(-2.0, 0.0, 1.44), Vec3::new(-2.0, 0.0, 1.44), r, &canopy, false, None),
            Vec3::ZERO
        );
    }

    #[test]
    fn a_doorways_quad_hides_no_leaf_behind_it_from_the_push_and_a_wall_does() {
        // A leaf facing -x at x = 0 and, 0.5 before it, a quad: the centre is 1.5 off the leaf.
        let wall = |x: f32, half: f32| {
            face(Vec3::new(x, -half, -half), Vec3::new(x, -half, half), Vec3::new(x, half, half), 0)
        };
        let doorway = |quad: SolidFace| Solid {
            centre: Vec3::ZERO,
            radius: 10.0,
            ground: true,
            present: true,
            mass: 0.0,
            faces: vec![wall(0.0, 5.0), quad],
            nodes: vec![SolidNode {
                centre: Vec3::ZERO,
                radius: 10.0,
                faces: 0..2,
                part: 0,
                node: 0,
                open: false,
                pose: None,
                scale: 1.0,
            }],
        };
        let at = Vec3::new(-1.5, -1.0, 1.0);
        let pushed = |quad| push(at, at, 2.0, &doorway(quad), false, None);
        // In a batch flagged 8 the walk leaves it out (`AniMesh.dll:0x1000d56b`): the leaf pushes by its
        // own depth, as with nothing before it. A triangle flagged 4 is left out by the same filter.
        let quad = SolidFace { batch_flags: COLLISION_SKIPS_BATCH, ..wall(-0.5, 6.0) };
        assert!((pushed(quad) - Vec3::new(-0.5, 0.0, 0.0)).length() < 1e-5, "{}", pushed(quad));
        let leaf = SolidFace { triangle_flags: COLLISION_SKIPS_FACE, ..wall(-0.5, 6.0) };
        assert!((pushed(leaf) - Vec3::new(-0.5, 0.0, 0.0)).length() < 1e-5, "{}", pushed(leaf));
        // A floor is gathered, hides the leaf, and is then left out itself for a walker.
        let floor = SolidFace { triangle_flags: FLOOR_FACE, ..wall(-0.5, 6.0) };
        assert_eq!(pushed(floor), Vec3::ZERO);
    }

    #[test]
    fn a_face_hides_another_only_from_its_front_through_its_triangle_or_an_edges_line() {
        // A wall facing -x at x = 0, and behind it a second at x = 1; the centre at x = -1.
        let wall = |x: f32, flags| {
            face(Vec3::new(x, -5.0, -5.0), Vec3::new(x, -5.0, 5.0), Vec3::new(x, 5.0, 5.0), flags)
        };
        let near = wall(0.0, 0);
        assert!(near.normal.x < 0.0);
        let centre = Vec3::new(-1.0, 0.0, 0.0);
        let behind = Vec3::new(1.0, 1.0, 1.0);
        let q = crossing(&near, centre, behind).expect("from its front into its back");
        assert!(q.x.abs() < 1e-6 && hides(&near, q));
        assert!(crossing(&near, behind, centre).is_none(), "not from its back");
        assert!(crossing(&near, centre, Vec3::new(-0.5, 0.0, 0.0)).is_none(), "nor short of it");
        // A point on an edge's line, even past the triangle, lets it in at once.
        assert!(hides(&near, Vec3::new(0.0, 7.0, 7.0)));
        assert!(!hides(&near, Vec3::new(0.0, 6.0, 0.0)));
    }
}
