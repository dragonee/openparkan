//! What a building's insertion leaves of the landscape for a walk to cross: `docs/03-terrain.md`,
//! "Placing a building cuts the landscape", and `docs/24-motion.md`, "Finding the ground".
//!
//! `CLandscape`'s insertion (`Terrain.dll:0x1000e430`) takes out every face its outer contour
//! runs through or holds, and lays in new faces in one array: each cut face's triangles outside
//! the contour, in that face's own surface (`0x1000bdb0`), and the footing between the outer
//! contour and the inner ring (`0x1000cd40`). It then links them (*read* 2026-12-15):
//!
//! - **Among themselves.** Every new face's edge that is not yet linked is matched against every
//!   other's, both ends within [`SAME_CORNER`] across the ground either way round, and the two are
//!   linked to each other (`0x10011ec4`-`0x100125ac`). So the pieces of one cut face, the pieces of
//!   two cut faces across an edge the contour crosses, and a piece and the footing along the
//!   contour are walked between; and the footing's inner edges meet nothing.
//! - **To the faces round them.** A piece's edge that is the whole of an edge of the face it was
//!   cut from takes that face's neighbour across it (`0x1000c8b8`-`0x1000c9bc`, *"OUTER
//!   LINK!!!!, #%d"*), and that neighbour is copied in among the new faces with its own edge back
//!   linked to the piece, to be written back over its own slot (`0x100129b0`-`0x100134ee`,
//!   *"Replacing face #%d"*). A neighbour that was itself taken out fails the insertion.
//!
//! Which slots the new faces are written to does not change what a walk crosses, and is not kept.

use std::collections::HashMap;

use glam::{Vec2, Vec3};
use parkan_formats::landmesh::{LandMesh, NO_NEIGHBOUR};

use crate::cdt::{annulus, inside_ring, meet, outside, runs_through};
use crate::ground::Cut;

/// Closer than this across the ground, two corners are one: the distance in x and y
/// `Terrain.dll:0x10008170` measures, against 0.01 (`0x1009a208`).
pub const SAME_CORNER: f32 = 0.01;

/// A face of the landscape as the insertions have left it: one of the map's own, or one an
/// insertion laid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaceId {
    Land(usize),
    Laid(usize),
}

/// A face an insertion laid: a piece of a face its outer contour ran through, outside the contour,
/// or a face of its footing.
#[derive(Clone, Debug, PartialEq)]
pub struct Laid {
    /// Counter-clockwise from above.
    pub corners: [Vec3; 3],
    pub normal: Vec3,
    /// The face across edge *e*, corner *e* to *e* + 1.
    pub links: [Option<FaceId>; 3],
    /// The map's face it is a piece of, whose surface and flags it wears (`0x1000bdb0` copies them
    /// into each piece); `None` for a footing face.
    pub from: Option<usize>,
    /// Taken out again by a later building's insertion.
    pub gone: bool,
}

/// The landscape as the placed buildings have cut it, in their order.
#[derive(Clone, Debug, Default)]
pub struct Overlay {
    pub laid: Vec<Laid>,
    /// Per face of the map: taken out.
    gone: Vec<bool>,
    /// A map face's edge linked anew, to a piece laid against it.
    relinked: HashMap<(usize, usize), Option<FaceId>>,
    /// Faces whose remainder outside a contour did not close, left whole.
    pub unclosed: usize,
}

/// Twice the signed area of a, b, c across the ground.
fn orient(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b - a).perp_dot(c - a)
}

/// Whether two edges are one: both ends within [`SAME_CORNER`] either way round.
fn same_edge(a: (Vec3, Vec3), b: (Vec3, Vec3)) -> bool {
    let near = |p: Vec3, q: Vec3| p.truncate().distance(q.truncate()) < SAME_CORNER;
    (near(a.0, b.0) && near(a.1, b.1)) || (near(a.0, b.1) && near(a.1, b.0))
}

/// The height over `(x, y)` of the plane through triangle `t`.
fn height(t: [Vec3; 3], p: Vec2) -> f32 {
    let [a, b, c] = t;
    let den = orient(a.truncate(), b.truncate(), c.truncate());
    if den.abs() < 1e-12 {
        return a.z;
    }
    let l1 = orient(p, b.truncate(), c.truncate()) / den;
    let l2 = orient(a.truncate(), p, c.truncate()) / den;
    l1 * a.z + l2 * b.z + (1.0 - l1 - l2) * c.z
}

impl Overlay {
    /// The landscape cut by `cuts` in their order. `near` lists the map's ground faces a box
    /// across the ground reaches: level 0, water left out, as the ground search takes them.
    pub fn build(land: &LandMesh, cuts: &[Cut], near: impl Fn([f32; 2], [f32; 2]) -> Vec<usize>) -> Self {
        let mut overlay = Overlay { gone: vec![false; land.faces.len()], ..Overlay::default() };
        for cut in cuts {
            overlay.insert(land, cut, &near);
        }
        overlay
    }

    /// Whether the map's face `f` is taken out.
    pub fn is_gone(&self, f: usize) -> bool {
        self.gone.get(f).copied().unwrap_or(false)
    }

    fn live(&self, id: FaceId) -> bool {
        match id {
            FaceId::Land(f) => !self.is_gone(f),
            FaceId::Laid(i) => self.laid.get(i).is_some_and(|l| !l.gone),
        }
    }

    /// A face's corners, its normal and the faces across its edges, those taken out left off.
    pub fn read(&self, land: &LandMesh, id: FaceId) -> Option<([Vec3; 3], Vec3, [Option<FaceId>; 3])> {
        if !self.live(id) {
            return None;
        }
        let (corners, normal, links) = match id {
            FaceId::Land(f) => {
                let face = land.faces.get(f)?;
                let corners = face.vertices.map(|v| Vec3::from_array(land.positions[usize::from(v)]));
                let links = [0, 1, 2].map(|e| self.land_link(land, f, e));
                (corners, Vec3::from_array(face.normal), links)
            }
            FaceId::Laid(i) => {
                let l = &self.laid[i];
                (l.corners, l.normal, l.links)
            }
        };
        Some((corners, normal, links.map(|l| l.filter(|&n| self.live(n)))))
    }

    /// The face across edge `e` of the map's face `f`: its own neighbour, or a piece laid since.
    fn land_link(&self, land: &LandMesh, f: usize, e: usize) -> Option<FaceId> {
        if let Some(&to) = self.relinked.get(&(f, e)) {
            return to;
        }
        let n = land.faces.get(f)?.adjacency[e];
        (n != NO_NEIGHBOUR).then_some(FaceId::Land(usize::from(n)))
    }

    fn link_of(&self, land: &LandMesh, id: FaceId, e: usize) -> Option<FaceId> {
        match id {
            FaceId::Land(f) => self.land_link(land, f, e),
            FaceId::Laid(i) => self.laid[i].links[e],
        }
    }

    fn set_link(&mut self, id: FaceId, e: usize, to: FaceId) {
        match id {
            FaceId::Land(f) => {
                self.relinked.insert((f, e), Some(to));
            }
            FaceId::Laid(i) => self.laid[i].links[e] = Some(to),
        }
    }

    fn corners(&self, land: &LandMesh, id: FaceId) -> Option<[Vec3; 3]> {
        self.read(land, id).map(|(c, _, _)| c)
    }

    fn take_out(&mut self, id: FaceId) {
        match id {
            FaceId::Land(f) => self.gone[f] = true,
            FaceId::Laid(i) => self.laid[i].gone = true,
        }
    }

    /// One building's insertion over the landscape as the ones before it left it.
    fn insert(&mut self, land: &LandMesh, cut: &Cut, near: &impl Fn([f32; 2], [f32; 2]) -> Vec<usize>) {
        let mut ring: Vec<[f32; 2]> = corners_only(&cut.points);
        let wound: f32 = (0..ring.len())
            .map(|i| {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                a[0] * b[1] - b[0] * a[1]
            })
            .sum();
        if wound < 0.0 {
            ring.reverse();
        }
        let first = self.laid.len();
        // (piece, the face it was cut from, that face's corners)
        let mut pieces: Vec<(usize, FaceId, Option<[Vec3; 3]>)> = Vec::new();
        let mut contour: Vec<Vec3> = Vec::new();
        if ring.len() >= 3 {
            let mut faces: Vec<FaceId> = near(cut.lo, cut.hi).into_iter().map(FaceId::Land).collect();
            let overlaps = |l: &Laid| {
                let (lo, hi) = l.corners.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), c| {
                    ([lo[0].min(c.x), lo[1].min(c.y)], [hi[0].max(c.x), hi[1].max(c.y)])
                });
                lo[0] <= cut.hi[0] && hi[0] >= cut.lo[0] && lo[1] <= cut.hi[1] && hi[1] >= cut.lo[1]
            };
            faces.extend(
                (0..first).filter(|&i| !self.laid[i].gone && overlaps(&self.laid[i])).map(FaceId::Laid),
            );
            let base = cut.inner.first().map_or(0.0, |p| p.z);
            let triangles: Vec<[Vec3; 3]> = faces.iter().filter_map(|&id| self.corners(land, id)).collect();
            contour = final_contour(&ring, &triangles, base);
            for id in faces {
                let Some((corners, normal, _)) = self.read(land, id) else { continue };
                let from = match id {
                    FaceId::Land(f) => Some(f),
                    FaceId::Laid(i) => self.laid[i].from,
                };
                let flat = corners.map(Vec3::truncate);
                let area = orient(flat[0], flat[1], flat[2]);
                let tri = if area >= 0.0 { flat } else { [flat[0], flat[2], flat[1]] }.map(|p| p.to_array());
                let centre = (flat[0] + flat[1] + flat[2]) / 3.0;
                if area.abs() < 1e-9 || !runs_through(tri, &ring) {
                    if inside_ring(&ring, centre.to_array()) {
                        self.take_out(id);
                    }
                    continue;
                }
                let Some(kept) = outside(tri, &ring) else {
                    self.unclosed += 1;
                    continue;
                };
                self.take_out(id);
                for t in kept {
                    let corners = t.map(|p| Vec3::new(p[0], p[1], height(corners, Vec2::from_array(p))));
                    pieces.push((self.laid.len(), id, self.corners_of_source(land, id)));
                    self.laid.push(Laid { corners, normal, links: [None; 3], from, gone: false });
                }
            }
        }
        // The footing, its faces counter-clockwise across the ground: the band between the outer
        // contour, cut at every edge of a face that was there, and the inner ring.
        let band = if cut.inner.len() >= 3 && contour.len() >= 3 {
            let outer: Vec<[f32; 2]> = contour.iter().map(|p| [p.x, p.y]).collect();
            let inner: Vec<[f32; 2]> = cut.inner.iter().map(|p| [p.x, p.y]).collect();
            let corners: Vec<Vec3> = contour.iter().chain(&cut.inner).copied().collect();
            annulus(&outer, &inner).into_iter().map(|t| t.map(|v| corners[v])).collect()
        } else {
            cut.faces.clone()
        };
        for &[a, b, c] in &band {
            let (b, c) =
                if orient(a.truncate(), b.truncate(), c.truncate()) >= 0.0 { (b, c) } else { (c, b) };
            let normal = (b - a).cross(c - a).normalize_or_zero();
            self.laid.push(Laid { corners: [a, b, c], normal, links: [None; 3], from: None, gone: false });
        }
        // Every new face's edges against every other's (`0x10011ec4`-`0x100125ac`).
        let new = first..self.laid.len();
        for i in new.clone() {
            for e in 0..3 {
                if self.laid[i].links[e].is_some() {
                    continue;
                }
                let edge = (self.laid[i].corners[e], self.laid[i].corners[(e + 1) % 3]);
                let other = new.clone().filter(|&j| j != i).find_map(|j| {
                    (0..3)
                        .find(|&f| {
                            self.laid[j].links[f].is_none()
                                && same_edge(
                                    edge,
                                    (self.laid[j].corners[f], self.laid[j].corners[(f + 1) % 3]),
                                )
                        })
                        .map(|f| (j, f))
                });
                if let Some((j, f)) = other {
                    self.laid[i].links[e] = Some(FaceId::Laid(j));
                    self.laid[j].links[f] = Some(FaceId::Laid(i));
                }
            }
        }
        // A piece's edge that is the whole of its face's takes that face's neighbour, and the
        // neighbour's edge back takes the piece (`0x1000c8b8`, `0x100129b0`-`0x100134ee`).
        for (i, source, was) in pieces {
            let Some(was) = was else { continue };
            for e in 0..3 {
                if self.laid[i].links[e].is_some() {
                    continue;
                }
                let edge = (self.laid[i].corners[e], self.laid[i].corners[(e + 1) % 3]);
                let Some(k) = (0..3).find(|&k| same_edge(edge, (was[k], was[(k + 1) % 3]))) else { continue };
                let Some(n) = self.link_of(land, source, k).filter(|&n| self.live(n)) else { continue };
                let Some(back) = self
                    .corners(land, n)
                    .and_then(|c| (0..3).find(|&f| same_edge(edge, (c[f], c[(f + 1) % 3]))))
                else {
                    continue;
                };
                self.laid[i].links[e] = Some(n);
                self.set_link(n, back, FaceId::Laid(i));
            }
        }
    }

    /// The corners of the face a piece is cut from, as they stood before the cut.
    fn corners_of_source(&self, land: &LandMesh, id: FaceId) -> Option<[Vec3; 3]> {
        match id {
            FaceId::Land(f) => {
                let face = land.faces.get(f)?;
                Some(face.vertices.map(|v| Vec3::from_array(land.positions[usize::from(v)])))
            }
            FaceId::Laid(i) => self.laid.get(i).map(|l| l.corners),
        }
    }
}

/// The outer contour as the insertion lays it into the footing (`Terrain.dll:0x1000fac7`,
/// `0x1000ff22`, docs/03, "The band is one triangulation of the ring between the contours"): the
/// ring, counter-clockwise, with a corner wherever it crosses an edge of a face that is there, each
/// corner on that face's plane. Where no face lies under a corner it holds `base`.
fn final_contour(ring: &[[f32; 2]], faces: &[[Vec3; 3]], base: f32) -> Vec<Vec3> {
    let mut out: Vec<[f32; 2]> = Vec::new();
    let mut add = |p: [f32; 2]| {
        if out.last().is_none_or(|l| (l[0] - p[0]).hypot(l[1] - p[1]) >= 1e-3) {
            out.push(p);
        }
    };
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let mut ts: Vec<f32> = faces
            .iter()
            .flat_map(|f| {
                (0..3).filter_map(move |e| {
                    meet(a, b, f[e].truncate().to_array(), f[(e + 1) % 3].truncate().to_array())
                })
            })
            .map(|(t, _)| t)
            .filter(|&t| t > 0.0 && t < 1.0)
            .collect();
        ts.sort_by(f32::total_cmp);
        add(a);
        for t in ts {
            add([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    if out.len() > 1 && (out[0][0] - out[out.len() - 1][0]).hypot(out[0][1] - out[out.len() - 1][1]) < 1e-3 {
        out.pop();
    }
    out.into_iter()
        .map(|p| {
            let at = Vec2::from_array(p);
            let under = faces.iter().find(|t| {
                let [a, b, c] = t.map(Vec3::truncate);
                let s = orient(a, b, c).signum();
                [orient(a, b, at), orient(b, c, at), orient(c, a, at)].iter().all(|&o| o * s >= -1e-4)
            });
            Vec3::new(p[0], p[1], under.map_or(base, |t| height(*t, at)))
        })
        .collect()
}

/// A ring without the corners that lie along a straight edge of it: the outer `.bas` ring itself,
/// out of a contour already cut where it crosses the landscape's edges, which the insertion cuts
/// again over the faces that are there.
fn corners_only(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut ring: Vec<Vec2> = points.iter().map(|&p| Vec2::from_array(p)).collect();
    loop {
        let n = ring.len();
        if n <= 3 {
            break;
        }
        let along = (0..n).find(|&i| {
            let (a, p, b) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
            let (u, v) = (p - a, b - p);
            u.perp_dot(v).abs() <= 1e-5 * u.length() * v.length() && u.dot(v) > 0.0
        });
        match along {
            Some(i) => {
                ring.remove(i);
            }
            None => break,
        }
    }
    ring.into_iter().map(|p| p.to_array()).collect()
}
