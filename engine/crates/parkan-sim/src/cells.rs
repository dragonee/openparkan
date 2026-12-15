//! Which nodes of a building are drawn for an eye: `CBuilding::Render` (`Terrain.dll:0x10058b90`)
//! draws its exterior from outside, the rooms the eye stands in from inside, and then every cell
//! a drawn portal names. See `docs/24-motion.md`, "A building is drawn cell by cell through its
//! portals".

use glam::Vec3;
use parkan_formats::mesh::{Mesh, NO_PARENT, NO_ROOM, NO_SLOT, NODE_CELL, NODE_INTERIOR};
use parkan_formats::pose::Pose;

use crate::combat::Part;
use crate::solid::{in_room_box, room_holds};

/// A node whose flags carry this ends the walk: it is drawn and nothing under it is visited
/// (`AniMesh.dll:0x10010394`).
pub const NODE_LAST: u16 = 0x10;
/// The batch word's portal bit, and the two that change what it does: a sign's, whose room is
/// always queued, and an open portal's, whose room is always queued and which is never seen
/// (`Terrain.dll:0x1002c4ea`, `0x1002c5ae`). One carrying `0x20` as well is never drawn at all
/// (`0x10045044`-`0x1004505a`).
pub const BATCH_PORTAL: u32 = 0x8;
pub const BATCH_PORTAL_SIGN: u32 = 0x10;
pub const BATCH_PORTAL_SKIPPED: u32 = 0x20;
pub const BATCH_PORTAL_OPEN: u32 = 0x40;
/// How much a room's box is grown on every side to keep a room after the first
/// (`0x1009a168`, `0x10059583`-`0x1005964c`).
pub const ROOM_SLACK: f32 = 1.0;
/// The node flag the load's segment from a portal face asks of what it strikes
/// (`AniMesh.dll:0x1000b1c7`-`0x1000b1dd`): a door's node, `0xd1` on all 56 of `fortif.rlb`'s.
pub const NODE_DOOR: u16 = 0x80;

/// The doors each of `mesh`'s batches is tied to, by batch: what the mesh's load files of its
/// portals (`AniMesh.dll:0x1000af10`). The flat walk visits every level-0 triangle of a cell's
/// node, flags 4, in a batch whose word carries 8 (`0x1000af84`-`0x1000aff7`, `0x10007e90`), and
/// for each the visitor (`0x1000b050`) casts a segment from the triangle's centroid along its own
/// normal one unit, in the rest pose, against the nodes flagged [`NODE_DOOR`] and the batches
/// without 8 (`0x1000b178`-`0x1000b208`, the mesh's segment query, `IMesh2` slot 6). The node it
/// strikes first is tied to the batch (`0x1000b20f`-`0x1000b255`). Empty for a batch with none.
///
/// *Measured* over the install: 102 of the 625 level-0 portal batches, every one a `DEFAULT`
/// doorway with neither `0x10` nor `0x40`, the two on either side of each of the 56 doors, the
/// double doors' both.
pub fn doorways(mesh: &Mesh) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); mesh.batches.len()];
    if !mesh.batches.iter().any(|b| b.flags & BATCH_PORTAL != 0) {
        return out;
    }
    let rest: Vec<Pose> = (0..mesh.nodes.len()).map(|n| mesh.world_pose(n)).collect();
    let mut portal = vec![false; mesh.triangles.len()];
    for batch in mesh.batches.iter().filter(|b| b.flags & BATCH_PORTAL != 0) {
        let (first, count) = batch.triangles();
        portal.iter_mut().skip(first).take(count).for_each(|p| *p = true);
    }
    let level0 = |i: usize| mesh.nodes.get(i).map(|n| n.slot_index[0]).filter(|&s| s != NO_SLOT);
    let doors = |i: usize| level0(i).filter(|_| mesh.nodes[i].flags & NODE_DOOR != 0);
    for (i, node) in mesh.nodes.iter().enumerate() {
        let Some(slot) =
            level0(i).filter(|_| node.flags & NODE_CELL != 0).and_then(|s| mesh.slots.get(usize::from(s)))
        else {
            continue;
        };
        let batches =
            usize::from(slot.first_batch)..usize::from(slot.first_batch) + usize::from(slot.batch_count);
        for b in batches.filter(|&b| mesh.batches.get(b).is_some_and(|x| x.flags & BATCH_PORTAL != 0)) {
            let (first, count) = mesh.batches[b].triangles();
            for t in first..(first + count).min(mesh.triangles.len()) {
                let [a, bb, c] = mesh.triangles[t].map(|v| world(&rest[i], mesh.positions[usize::from(v)]));
                let centre = (a + bb + c) / 3.0;
                let normal = mesh.face_normals.get(t).map_or_else(
                    || (bb - a).cross(c - a).normalize_or_zero(),
                    |n| vec3(parkan_formats::pose::rotate(rest[i].rotation, n.map(f64::from))),
                );
                let hit = crate::hit::segment_mesh_skipping(
                    mesh,
                    &rest,
                    1.0,
                    centre,
                    centre + normal,
                    0,
                    doors,
                    |t| portal.get(t).copied().unwrap_or(false),
                );
                if let Some(door) = hit.and_then(|h| h.node)
                    && !out[b].contains(&door)
                {
                    out[b].push(door);
                }
            }
        }
    }
    out
}

fn world(pose: &Pose, p: [f32; 3]) -> Vec3 {
    vec3(pose.apply(p.map(f64::from)))
}

fn vec3(v: [f64; 3]) -> Vec3 {
    Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

/// Which of `part`'s nodes the building draws for an eye at `eye`: a `DEFAULT` doorway names the
/// room beyond it only within `far` of the eye, the portal far over the eye's field
/// (`0x1002c410`), and a sign or an open portal always. `inside` is whether the eye counts as in
/// the building at all: within the agent's sphere, on a camera whose parent is a unit
/// (`0x10058ff6`, `0x10059122`-`0x1005915b`). `shut` says of a batch whether the face source
/// marks it `0x20` now (`AniMesh.dll:0x100135d4`-`0x10013647`): it is tied to doors
/// ([`doorways`]) and every one of them stands shut, whole and shown. The mesh draw skips such a
/// batch whole (`Terrain.dll:0x10045044`-`0x1004505a`), so it names no room.
///
/// - **From outside** node 0 is drawn, and the walk under it (`IJointMesh` slot 6,
///   `AniMesh.dll:0x100101d0`): each node, then each later node whose parent it is, passing over
///   a room (flags 5) and descending no further under a node carrying [`NODE_LAST`]. Then every
///   exterior cell counts as drawn (`0x10059977`-`0x100599d5`).
/// - **From inside**, the rooms in their order (flags 4 and 1, past node 0): the first kept must
///   hold the eye in its level-0 box and its mesh, each after it only its box grown by
///   [`ROOM_SLACK`] (`0x10059166`-`0x1005986a`). With none kept it is drawn from outside.
/// - **Then the portals.** A portal batch drawn names the node beyond it in its record's `+6`
///   halfword; a node not yet drawn is queued, a room marking itself and an exterior cell every
///   exterior cell (`PortalDrawNotify`, `0x1005a5d0`). The queue is drained to any depth, each
///   room by its own walk and an exterior cell by node 0's (`0x10059ac9`-`0x10059b4b`).
pub fn drawn(part: &Part, eye: Vec3, far: f32, inside: bool, shut: &dyn Fn(usize) -> bool) -> Vec<bool> {
    let mesh = &part.mesh;
    let n = mesh.nodes.len();
    let flags = |i: usize| mesh.nodes[i].flags;
    let room = |i: usize| i > 0 && flags(i) & (NODE_CELL | NODE_INTERIOR) == NODE_CELL | NODE_INTERIOR;
    let exterior: Vec<usize> =
        (0..n).filter(|&i| i == 0 || flags(i) & (NODE_CELL | NODE_INTERIOR) == NODE_CELL).collect();
    let mut children = vec![Vec::new(); n];
    for (i, node) in mesh.nodes.iter().enumerate() {
        if node.parent != NO_PARENT && usize::from(node.parent) < i {
            children[usize::from(node.parent)].push(i);
        }
    }

    let mut walk =
        Walk { part, eye, far, shut, shown: vec![false; n], marked: vec![false; n], queue: Vec::new() };
    let mut kept = Vec::new();
    if inside {
        for i in (1..n).filter(|&i| room(i)) {
            let holds = if kept.is_empty() {
                room_holds(part, i, eye)
            } else {
                in_room_box(part, i, eye, ROOM_SLACK)
            };
            if holds {
                kept.push(i);
            }
        }
    }
    if kept.is_empty() {
        walk.from(0, &children, &room);
        for &e in &exterior {
            walk.marked[e] = true;
        }
    } else {
        for &i in &kept {
            walk.marked[i] = true;
        }
        for &i in &kept {
            walk.from(i, &children, &room);
        }
    }
    let mut next = 0;
    while let Some(&q) = walk.queue.get(next) {
        next += 1;
        if flags(q) & NODE_INTERIOR != 0 {
            walk.from(q, &children, &room);
        } else {
            walk.from(0, &children, &room);
            for &e in &exterior {
                walk.marked[e] = true;
            }
        }
    }
    walk.shown
}

/// One frame's walk: what is drawn, the drawn bytes the portals test, and the queue.
struct Walk<'a> {
    part: &'a Part,
    eye: Vec3,
    far: f32,
    shut: &'a dyn Fn(usize) -> bool,
    shown: Vec<bool>,
    marked: Vec<bool>,
    queue: Vec<usize>,
}

impl Walk<'_> {
    /// Draw `start` and the walk under it.
    fn from(&mut self, start: usize, children: &[Vec<usize>], room: &dyn Fn(usize) -> bool) {
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            self.shown[i] = true;
            self.portals(i);
            if self.part.mesh.nodes[i].flags & NODE_LAST != 0 {
                continue;
            }
            stack.extend(children[i].iter().rev().filter(|&&c| !room(c)));
        }
    }

    /// The portal batches of node `i`'s slot, each telling the building the node it names as it is
    /// drawn (`0x1002c4d0`).
    fn portals(&mut self, i: usize) {
        let mesh = &self.part.mesh;
        let Some(slot) = self.part.slot(i).and_then(|s| mesh.slots.get(usize::from(s))) else { return };
        let batches =
            usize::from(slot.first_batch)..usize::from(slot.first_batch) + usize::from(slot.batch_count);
        for (b, batch) in batches.filter_map(|b| Some((b, mesh.batches.get(b)?))) {
            let word = batch.flags;
            if word & BATCH_PORTAL == 0
                || word & BATCH_PORTAL_SKIPPED != 0
                || batch.room == NO_ROOM
                || (self.shut)(b)
            {
                continue;
            }
            let named = usize::from(batch.room);
            if named >= mesh.nodes.len() || self.marked[named] {
                continue;
            }
            let always = word & (BATCH_PORTAL_SIGN | BATCH_PORTAL_OPEN) != 0;
            if !always {
                // The distance is to the primitive's first vertex, its first triangle's first.
                let (first, _) = batch.triangles();
                let Some(&[v, ..]) = mesh.triangles.get(first) else { continue };
                let Some((pose, &corner)) = self.part.nodes.get(i).zip(mesh.positions.get(usize::from(v)))
                else {
                    continue;
                };
                let at = pose.apply(corner.map(|c| f64::from(c * self.part.scale)));
                if Vec3::from_array(at.map(|c| c as f32)).distance(self.eye) > self.far {
                    continue;
                }
            }
            self.notify(named);
        }
    }

    fn notify(&mut self, named: usize) {
        if self.part.mesh.nodes[named].flags & NODE_INTERIOR != 0 {
            self.marked[named] = true;
        } else {
            let mesh = &self.part.mesh;
            for e in 0..mesh.nodes.len() {
                if e == 0 || mesh.nodes[e].flags & (NODE_CELL | NODE_INTERIOR) == NODE_CELL {
                    self.marked[e] = true;
                }
            }
        }
        self.queue.push(named);
    }
}
