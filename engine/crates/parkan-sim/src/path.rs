//! The walker's global path: the areals and hall-way vertices from a unit to its goal, found
//! by A* over the links the areal map builds, and the points the unit walks through them, round
//! the trees, stones and buildings cut out of the areals by its local path ([`crate::local`]).
//! See `docs/24-motion/`, "The global path", "A tree or a stone cuts the areals it stands on"
//! and "The local path".

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

use glam::{DVec2, Vec2, Vec3};
use parkan_formats::arealmap::ArealMap;

use crate::walker::{OnWay, Place};

/// A link from a walkable areal to the next across an edge costs the distance between their
/// centres and this (`ArealMap.dll:0x10023430`).
pub const AREAL_STEP: f32 = 1.0;
/// A hall-way exit and the walkable areal under it are joined at this (`0x1002363f`).
pub const EXIT_STEP: f32 = 1.0;
/// A link along a hall way costs three times its length and five, or ten from or to a vertex
/// with [`VERTEX_FLAT`] (`0x1000a1dd`).
pub const HALL_FACTOR: f32 = 3.0;
pub const HALL_STEP: f32 = 5.0;
pub const HALL_FLAT: f32 = 10.0;
/// Two buildings' vertices with [`VERTEX_JOIN`] closer than this are joined at
/// [`JOIN_STEP`] (`0x1000b663`, `0x1000b6bc`).
pub const JOIN_REACH: f32 = 50.0;
pub const JOIN_STEP: f32 = 0.1;
/// A hall-way vertex's flags: an exit onto the ground, one whose links cost [`HALL_FLAT`], and
/// one that joins another building's.
pub const VERTEX_EXIT: u32 = 0x1;
pub const VERTEX_FLAT: u32 = 0x2;
pub const VERTEX_JOIN: u32 = 0x4;
/// The size gate (`Behavior.dll:0x10042d08`, docs/24, "The global path"): a vertex flagged
/// [`VERTEX_ANY_SIZE`] passes any unit, one flagged [`VERTEX_BUILDING_SIZE`] a unit no bigger
/// than the building's own size class, and one with neither only a unit of [`SMALL_SIZE`] or
/// less. *Measured*: 165 of the 1056 shipped vertices carry the first, 7 the second — all on
/// the three factories — and the other 884 neither, the 21 control pods among them.
pub const VERTEX_ANY_SIZE: u32 = 0x1000_0000;
pub const VERTEX_BUILDING_SIZE: u32 = 0x2000_0000;
pub const SMALL_SIZE: u8 = 2;
/// Each link's cost, added to the cost so far, is scaled by 1 and up to this share at random
/// (graph `+0x38`, `Behavior.dll:0x1003642b`, `0x10042e0b`).
pub const RANDOM_SHARE: f64 = 0.7;
/// The search takes no more nodes than this off its open list (`0x100207df`).
pub const MAX_NODES: usize = 2048;
/// A waypoint on an edge the straight line to the goal misses stands this far along the edge
/// from one of its ends (`Behavior.dll:0x10036cc5`).
pub const EDGE_INSET: f32 = 3.0;
/// On a piece of a broken areal the end is moved a fifth of the edge's length instead
/// (`Behavior.dll:0x100377d6`).
pub const PIECE_EDGE_INSET: f32 = 0.2;
/// A walker on an areal no link leaves (`0x1003e2dc`) tries this many random points in a square
/// about it, of half-width 30, then 33, and so on while under 500, and goes to the first that
/// lies on a walkable areal (`0x1003e2f4`–`0x1003e419`).
pub const ESCAPE_TRIES: usize = 50;
pub const ESCAPE_REACH: f32 = 30.0;
pub const ESCAPE_GROWTH: f32 = 3.0;
pub const ESCAPE_LIMIT: f32 = 500.0;
/// The walk off a non-walkable areal is taken at this, whatever the unit's own speed
/// (`Behavior.dll:0x1003e7c1`), and an animal's at [`ESCAPE_SPEED_ANIMAL`] (`0x1003e7b5`).
pub const ESCAPE_SPEED: f32 = 12.0;
pub const ESCAPE_SPEED_ANIMAL: f32 = 20.0;
/// A walker idle inside a hole walks to a point this far out along the sum of the outward
/// normals of the edges at the hole's nearest corner (`0x1003ea66`-`0x1003ea92`), at
/// [`LEAVE_SPEED`] (`0x1003f37a`).
pub const LEAVE_REACH: f32 = 5.0;
/// How far out each corner of a footprint that cuts an areal's edge is moved to make the contour a
/// walker standing in it walks out of (`ArealMap.dll:0x10011576`).
pub const CONTOUR_REACH: f32 = 1.5;
pub const LEAVE_SPEED: f32 = 7.0;
/// A walk onto a hall way's exit from the areals makes first for a point this far beyond the
/// exit, on the line from the first vertex it links to (`Behavior.dll:0x100383c7`-`0x10038466`).
pub const EXIT_APPROACH: f32 = 3.0;
/// A step from one areal into the next queues no point on the edge they share, but one either
/// side of it: the waypoint moved across the edge, into the areal it leaves and into the next,
/// by the first of a run of distances that leaves the point inside, this far apart; where none
/// does, by the last tried (`Behavior.dll:0x100370b0`-`0x10037433` from a whole areal,
/// `0x10037ea9`-`0x100381ec` from a sub-areal).
pub const CROSS_STEP: f32 = 0.2;
/// The run into the areal left, from either kind: from 0.2 while below 2 (`0x10037092`,
/// `0x10037235`; `0x10037e98`, `0x10037fe6`).
pub const CROSS_BACK: (f32, f32) = (0.2, 2.0);
/// The run into the next areal from a whole one: from 0.5 while below 3 (`0x1003726d`,
/// `0x10037410`), inside the next areal's own polygon whether or not it is broken.
pub const CROSS_ON: (f32, f32) = (0.5, 3.0);
/// The run into the next areal from a sub-areal: from 0.2 while below 4 (`0x10038065`,
/// `0x100381c0`), inside the next sub-areal, or the next areal where it is whole.
pub const CROSS_ON_PIECE: (f32, f32) = (0.2, 4.0);
/// An edge of a sub-areal the line to the goal does not cross takes no waypoint where a fifth of
/// its length is under this (`0x10037b17`-`0x10037b2c`).
pub const PIECE_EDGE_LEAST: f32 = 0.05;
/// A corner of a whole areal its walk round queues stands this far inside, along the unit normal
/// of the chord between the corners either side of it (`0x100375e0`-`0x10037787`).
pub const ROUND_IN: f32 = 1.0;
/// A corner of a sub-areal its walk round queues is pushed in along the same normal by the last
/// of these that leaves it inside: from −3 by 0.21 while below 6 (`Behavior.dll:0x10041cff`,
/// `0x10041e52`-`0x10041e6b`).
pub const ROUND_PIECE: (f32, f32, f32) = (-3.0, 0.21, 6.0);
/// With none, the first of this many points drawn about the corner that lies inside, each axis
/// moved by `rand()` to ±1 but not within [`ROUND_DRAW_LEAST`] of 0 (`0x10041e85`-`0x10041f3d`);
/// with none of those, [`ROUND_LAST`] in (`0x10041f97`).
pub const ROUND_DRAWS: usize = 100;
pub const ROUND_DRAW_LEAST: f32 = 0.2;
pub const ROUND_LAST: f32 = 0.1;
/// Two lines are parallel below this, to the crossing tests a step asks (`Behavior.dll:0x10022094`,
/// `0x10041717`).
const PARALLEL: f32 = 1e-6;

/// A triangle of an areal: its corners counter-clockwise, and across each edge (corner k to
/// k + 1) the triangle there.
#[derive(Clone, Debug, PartialEq)]
struct Triangle {
    corners: [Vec3; 3],
    /// Each corner's vertex, one for every place areals meet.
    vertices: [usize; 3],
    areal: usize,
    across: [Option<usize>; 3],
}

impl Triangle {
    fn flat(&self, k: usize) -> Vec2 {
        self.corners[k % 3].truncate()
    }

    /// Whether `p` lies inside or on the triangle, within `slack`.
    fn holds(&self, p: Vec2, slack: f32) -> bool {
        (0..3).all(|k| (self.flat(k + 1) - self.flat(k)).perp_dot(p - self.flat(k)) >= -slack)
    }

    /// The nearest point of the triangle to `p`, across the ground.
    fn nearest(&self, p: Vec2) -> Vec2 {
        if self.holds(p, 0.0) {
            return p;
        }
        (0..3)
            .map(|k| {
                let (a, b) = (self.flat(k), self.flat(k + 1));
                let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
                a + (b - a) * t
            })
            .min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
            .expect("three edges")
    }

    fn centroid(&self) -> Vec2 {
        (self.flat(0) + self.flat(1) + self.flat(2)) / 3.0
    }

    /// The height of the triangle's plane at `p`, or its corners' mean where it has none.
    fn height(&self, p: Vec2) -> f32 {
        let [a, b, c] = self.corners;
        let n = (b - a).cross(c - a);
        if n.z.abs() < 1e-6 {
            return (a.z + b.z + c.z) / 3.0;
        }
        a.z - (n.x * (p.x - a.x) + n.y * (p.y - a.y)) / n.z
    }
}

/// A polygon's triangles, as corner indices counter-clockwise. An ear is clipped where its
/// diagonal is shortest, and a polygon too degenerate to have one left is fanned.
fn triangulate(polygon: &[DVec2]) -> Vec<[usize; 3]> {
    let cross = |a: DVec2, b: DVec2, c: DVec2| (b - a).perp_dot(c - a);
    let mut left: Vec<usize> = (0..polygon.len()).collect();
    let mut out = Vec::with_capacity(polygon.len().saturating_sub(2));
    while left.len() > 3 {
        let m = left.len();
        let corner = |k: usize| (left[(k + m - 1) % m], left[k], left[(k + 1) % m]);
        let ear = (0..m)
            .filter(|&k| {
                let (i, j, l) = corner(k);
                let (a, b, c) = (polygon[i], polygon[j], polygon[l]);
                let scale = (b - a).length() * (c - b).length();
                cross(a, b, c) > 1e-9 * scale
                    && !left.iter().any(|&o| {
                        o != i
                            && o != j
                            && o != l
                            && cross(a, b, polygon[o]) >= 0.0
                            && cross(b, c, polygon[o]) >= 0.0
                            && cross(c, a, polygon[o]) >= 0.0
                    })
            })
            .min_by(|&x, &y| {
                let span = |k: usize| {
                    let (i, _, l) = corner(k);
                    polygon[i].distance_squared(polygon[l])
                };
                span(x).total_cmp(&span(y))
            });
        let Some(k) = ear else {
            out.extend((1..m - 1).map(|k| [left[0], left[k], left[k + 1]]));
            return out;
        };
        let (i, j, l) = corner(k);
        out.push([i, j, l]);
        left.remove(k);
    }
    if left.len() == 3 {
        out.push([left[0], left[1], left[2]]);
    }
    out
}

/// A building's hall way in the world, as the search links it: each vertex's point and flag
/// word, and the links between vertices.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Way {
    pub points: Vec<Vec3>,
    pub flags: Vec<u32>,
    pub links: Vec<(usize, usize)>,
    /// Each vertex's first link in the file's order, whoever may cross it, as the vertex's own
    /// list holds them (`ArealMap.dll:0x1000a348`-`0x1000a380`): the vertex it names. Empty, a
    /// vertex's first of `links` stands for it.
    pub first: Vec<Option<usize>>,
    /// The building's own size class, its property `0x201`: what a [`VERTEX_BUILDING_SIZE`]
    /// vertex measures the unit against.
    pub size: u8,
    /// The vertices on a node that shows its damage, which the search steps onto for nobody
    /// (`Behavior.dll:0x10042d44`, the word `MHallWay` slot 4 fills from the node's stage value,
    /// `ArealMap.dll:0x1000a735`-`0x1000a748`). Empty, none is.
    pub closed: Vec<bool>,
}

impl Way {
    /// The point a walk off the areals makes for on its way to exit `v`: [`EXIT_APPROACH`] on
    /// from the exit, away from the first vertex it links to, in the three dimensions
    /// (`Behavior.dll:0x10038381`-`0x10038490`). The exit itself where it links to nothing.
    pub fn approach(&self, v: usize) -> Option<Vec3> {
        let at = *self.points.get(v)?;
        let first = self.first.get(v).copied().flatten().or_else(|| {
            self.links.iter().find_map(|&(a, b)| {
                if a == v {
                    Some(b)
                } else if b == v {
                    Some(a)
                } else {
                    None
                }
            })
        });
        let out =
            first.and_then(|n| self.points.get(n)).map_or(Vec3::ZERO, |&n| (at - n).normalize_or_zero());
        Some(at + out * EXIT_APPROACH)
    }
}

/// Why the walker has no path to give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The goal lies on no areal, or on one no walker may be sent to: `MWalker::SetTarget`
    /// refuses it (`Behavior.dll:0x1003bd5d`).
    Goal,
    /// The unit stands on an areal no link leaves.
    Stranded,
    /// The unit stands in a hole cut out of a walkable areal, which is no node of the search
    /// (`Behavior.dll:0x10043220`, its kinds 8, 9 and 10).
    Obstacle,
    /// The search ran out of links, or of nodes, short of the goal, or the goal lies in a hole,
    /// which is no node either.
    NoWay,
}

/// A piece of an areal: its triangles that still hang together once the scenery's footprints
/// are cut out, as the game's sub-areals do (`MBrokenAreal::Divide`, `ArealMap.dll:0x10010b10`).
#[derive(Clone, Debug, PartialEq)]
struct Piece {
    areal: usize,
    triangles: Vec<usize>,
    /// Where the search measures it from: a whole areal's centre as the map's load leaves it
    /// ([`load_centre`]), at height 0 (`ArealMap.dll:0x1001eab0`), and a piece of a broken areal,
    /// the game's sub-areal, as [`sub_areal_centre`] measures its outline.
    centre: Vec3,
    /// A piece of a broken areal's outline, as [`Graph::outline`] traces it; empty for a whole
    /// areal, whose own polygon is its outline.
    outline: Vec<Vec2>,
    /// The pieces across its areal's edges whose areals are walkable.
    links: Vec<usize>,
}

/// The areal map as the walker's search links it, cut into triangles for a walk through an
/// areal that is not convex, with the scenery's footprints cut out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Graph {
    map: ArealMap,
    bounds: ([f32; 2], [f32; 2]),
    triangles: Vec<Triangle>,
    /// Each areal's triangles.
    of_areal: Vec<Vec<usize>>,
    /// Whether scenery was cut out of an areal.
    broken: Vec<bool>,
    /// The footprints cut out, each counter-clockwise.
    holes: Vec<Vec<Vec2>>,
    /// The footprints that meet each walkable areal.
    holes_of: Vec<Vec<usize>>,
    /// A broken areal's holes as the game keeps them: its footprints, each that meets another
    /// joined into one contour with it ([`unite`]), where that lies wholly inside the areal;
    /// indices into [`Graph::contours`].
    obstacles_of: Vec<Vec<usize>>,
    /// The contours of the footprints on the broken areals, one for each run that meet on one.
    contours: Vec<Vec<Vec2>>,
    /// Each areal's centre as the map's load leaves it ([`load_centre`]).
    centres: Vec<Vec2>,
    /// The module's `rand()` as the map's load leaves it ([`CentreDraws`]).
    draws: CentreDraws,
    pieces: Vec<Piece>,
    /// Each triangle's piece.
    piece_of: Vec<usize>,
    /// The buildings' contours, which a step's walk round its areal asks whether the way to its
    /// waypoint meets ([`Graph::set_rings`]).
    rings: Vec<Vec<Vec2>>,
}

/// A node of the search: a piece of an areal, or a way's vertex.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Node {
    Piece(usize),
    Vertex(usize, usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Open {
    estimate: f64,
    node: Node,
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, other: &Self) -> Ordering {
        other.estimate.total_cmp(&self.estimate)
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A corner nearer than this to a vertex already there joins it as a footprint is cut in.
const SNAP: f32 = 0.05;
/// A point cut into a footprint's edge lies on it to within this, its corners having joined
/// vertices up to [`SNAP`] off.
const ON_EDGE: f32 = SNAP;

/// Whether `p` lies inside `polygon`, convex or not.
fn inside(polygon: &[Vec2], p: Vec2) -> bool {
    let n = polygon.len();
    (0..n).fold(false, |within, k| {
        let (a, b) = (polygon[k], polygon[(k + 1) % n]);
        let crosses = (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y);
        within != crosses
    })
}

/// Where a sub-areal's corners' mean lies outside it, its centre is the first of `CENTRE_TRIES`
/// points drawn in the square `CENTRE_REACH` about the mean that lies inside, and then of
/// `CENTRE_TRIES_FAR` in the square `CENTRE_REACH_FAR` about it (`ArealMap.dll:0x100135f5`-
/// `0x100136f0`).
pub const CENTRE_TRIES: usize = 100;
pub const CENTRE_REACH: f32 = 30.0;
pub const CENTRE_TRIES_FAR: usize = 200;
pub const CENTRE_REACH_FAR: f32 = 100.0;

/// `ArealMap.dll`'s own `rand()` (`0x1002e4b2`), from which an areal's or a sub-areal's centre is
/// drawn: a 32-bit state stepped by 214013 and 2531011, answering its bits 16 to 30. Nothing in
/// the module seeds it, the state's two references being the routine's own (`0x1002e4b2`,
/// `0x1002e4c2`), and the game loads the module once, with `iron3d.dll`, for as long as it runs
/// (`iron_3d.exe:0x401080`, freed at `0x401328`): so it is 1 as the game starts, and the first
/// map's load draws from there.
///
/// STAND-IN: docs/24-motion/evidence/routes.md#a-tree-or-a-stone-cuts-the-areals-it-stands-on --
/// the module's one state runs on through every mission of a run, and its timers, its migration
/// areals and every link pass over a broken areal step it too, so which draws a centre takes is
/// not followed past the map's load: each cutting of the map here draws on from where the load
/// left it, as the first cutting of a run's first mission does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CentreDraws(u32);

impl Default for CentreDraws {
    fn default() -> Self {
        Self(1)
    }
}

impl CentreDraws {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(0x343fd).wrapping_add(0x269ec3);
        ((self.0 >> 16) & 0x7fff) as f32
    }

    /// The first point drawn about `about` that lies inside `outline`: of [`CENTRE_TRIES`] over the
    /// square [`CENTRE_REACH`] about it, `about + reach − r ÷ 32767 × 2 reach` on each axis, x
    /// first, and then of [`CENTRE_TRIES_FAR`] over the square [`CENTRE_REACH_FAR`] about it.
    /// None where none of them does.
    fn inside(&mut self, outline: &[Vec2], about: Vec2) -> Option<Vec2> {
        for (tries, reach) in [(CENTRE_TRIES, CENTRE_REACH), (CENTRE_TRIES_FAR, CENTRE_REACH_FAR)] {
            for _ in 0..tries {
                let x = about.x + reach - self.next() / 32767.0 * reach * 2.0;
                let y = about.y + reach - self.next() / 32767.0 * reach * 2.0;
                if inside(outline, Vec2::new(x, y)) {
                    return Some(Vec2::new(x, y));
                }
            }
        }
        None
    }
}

/// An areal's centre as the map's load leaves it (`ArealMap.dll:0x1001e2e3`-`0x1001e44b`, each
/// areal in turn after the per-areal load): its record's, or, where that lies outside the areal's
/// own outline (the crossing test `0x10017b90`), the first point drawn about it that lies inside,
/// written over the record's (`0x1001e39b`); the record's where none does. *Measured*: the
/// records of 1029 of the 34,662 areals of the 33 maps lie outside their outlines, 274 of them
/// walkable, and 18 slivers, 4 of them walkable, take none of the draws.
fn load_centre(areal: &parkan_formats::arealmap::Areal, draws: &mut CentreDraws) -> Vec2 {
    let record = Vec2::from(areal.centre);
    let outline: Vec<Vec2> = areal.vertices.iter().map(|v| Vec2::new(v[0], v[1])).collect();
    if inside(&outline, record) { record } else { draws.inside(&outline, record).unwrap_or(record) }
}

/// A sub-areal's centre from its outline's corners: their mean, height and all
/// (`ArealMap.dll:0x10013503`-`0x100135c3` as its areal is cut, and again at every link pass over
/// it, `0x10023ee4`-`0x10023f98`); or, where the mean falls outside the outline (the crossing
/// test `0x10017b90`), the first point drawn about it that lies inside ([`CentreDraws::inside`]),
/// at the mean's height; the mean where none does (`0x100135c6`-`0x10013712`). None for no
/// corners.
fn sub_areal_centre(outline: &[Vec3], draws: &mut CentreDraws) -> Option<Vec3> {
    if outline.is_empty() {
        return None;
    }
    let mean = outline.iter().copied().sum::<Vec3>() / outline.len() as f32;
    let flat: Vec<Vec2> = outline.iter().map(|p| p.truncate()).collect();
    if inside(&flat, mean.truncate()) {
        return Some(mean);
    }
    Some(draws.inside(&flat, mean.truncate()).map_or(mean, |p| p.extend(mean.z)))
}

/// Whether two polygons meet: a corner of either inside the other, or two of their edges
/// crossing (`ArealMap.dll:0x10018150`).
fn meet(a: &[Vec2], b: &[Vec2]) -> bool {
    let crosses = |p: Vec2, q: Vec2, r: Vec2, s: Vec2| {
        let (d, e) = (q - p, s - r);
        let denominator = d.perp_dot(e);
        if denominator.abs() < 1e-9 {
            return false;
        }
        let t = (r - p).perp_dot(e) / denominator;
        let u = (r - p).perp_dot(d) / denominator;
        (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)
    };
    a.iter().any(|&p| inside(b, p))
        || b.iter().any(|&p| inside(a, p))
        || (0..a.len())
            .any(|i| (0..b.len()).any(|j| crosses(a[i], a[(i + 1) % a.len()], b[j], b[(j + 1) % b.len()])))
}

/// Whether `contour` lies wholly inside `polygon`: every corner in it and no edge across its own
/// (`ArealMap.dll:0x10018090`, asked where the two do not cross).
fn within(polygon: &[Vec2], contour: &[Vec2]) -> bool {
    let edges = |of: &[Vec2]| (0..of.len()).map(|k| (of[k], of[(k + 1) % of.len()])).collect::<Vec<_>>();
    let (outer, inner) = (edges(polygon), edges(contour));
    contour.iter().all(|&p| inside(polygon, p))
        && !inner.iter().any(|&(p, q)| outer.iter().any(|&(a, b)| segments_meet(p, q, a, b)))
}

/// Where the line from `p` to `q` crosses the edge from `a` to `b` (`Behavior.dll:0x10022060`):
/// how far along the edge and how far along the line, each from 0 to 1, ends included; none where
/// either falls outside that or the two are within [`PARALLEL`] of each other.
fn crossing(p: Vec2, q: Vec2, a: Vec2, b: Vec2) -> Option<(f32, f32)> {
    let (line, edge, from) = (q - p, b - a, p - a);
    let det = line.perp_dot(edge);
    if det.abs() <= PARALLEL {
        return None;
    }
    let (along_edge, along_line) = (line.perp_dot(from) / det, edge.perp_dot(from) / det);
    ((0.0..=1.0).contains(&along_edge) && (0.0..=1.0).contains(&along_line))
        .then_some((along_edge, along_line))
}

/// Whether the segments from `p` to `q` and from `a` to `b` meet (`Behavior.dll:0x100416b0`): the
/// point where their lines cross lies within both segments' boxes, edges included; never where the
/// lines are within [`PARALLEL`] of each other.
fn segments_meet(p: Vec2, q: Vec2, a: Vec2, b: Vec2) -> bool {
    let (d, e) = (q - p, b - a);
    let det = d.perp_dot(e);
    if det.abs() < PARALLEL {
        return false;
    }
    let x = p + d * ((a - p).perp_dot(e) / det);
    let within = |s: Vec2, t: Vec2| x.cmpge(s.min(t)).all() && x.cmple(s.max(t)).all();
    within(p, q) && within(a, b)
}

/// `v` made a unit across the ground, or nothing where it is too short to have a direction
/// (`Behavior.dll:0x10021070`).
fn unit(v: Vec2) -> Vec2 {
    if v.length_squared() <= 1e-12 { Vec2::ZERO } else { v.normalize() }
}

/// The left of direction `d`: into a counter-clockwise polygon from its edge, as every shipped
/// areal turns (*measured*: all 34,662), and as a step moves its points
/// (`Behavior.dll:0x100370ee`-`0x1003714c`).
fn left(d: Vec2) -> Vec2 {
    Vec2::new(-d.y, d.x)
}

/// The point a step queues off its waypoint `w`, along `normal` by the first distance of the run
/// `(first, below)`, [`CROSS_STEP`] apart, that `inside` takes; by the last tried where none does.
fn scan(w: Vec2, normal: Vec2, (first, below): (f32, f32), inside: impl Fn(Vec2) -> bool) -> Vec2 {
    let mut s = first;
    loop {
        let p = w + normal * s;
        s += CROSS_STEP;
        if inside(p) || s >= below {
            return p;
        }
    }
}

/// The outer contour of two counter-clockwise polygons that meet, counter-clockwise: from a corner
/// of `a` outside `b`, forward along whichever it is on, turning onto the other at every point
/// where their edges cross. `a` where `b` lies inside it, `b` where `a` lies inside `b`, and none
/// where they do not meet or the walk does not close.
fn unite(a: &[Vec2], b: &[Vec2]) -> Option<Vec<Vec2>> {
    // Each polygon's corners with the crossings put in along each edge: (point, the crossing's
    // index, or none for a corner).
    let mut crossings: Vec<Vec2> = Vec::new();
    let mut on_a: Vec<Vec<(f32, usize)>> = vec![Vec::new(); a.len()];
    let mut on_b: Vec<Vec<(f32, usize)>> = vec![Vec::new(); b.len()];
    for (i, &p) in a.iter().enumerate() {
        let q = a[(i + 1) % a.len()];
        for (j, &r) in b.iter().enumerate() {
            let s = b[(j + 1) % b.len()];
            let (d, e) = (q - p, s - r);
            let det = d.perp_dot(e);
            if det.abs() <= 1e-9 {
                continue;
            }
            let t = (r - p).perp_dot(e) / det;
            let u = (r - p).perp_dot(d) / det;
            if (0.0..1.0).contains(&t) && (0.0..1.0).contains(&u) {
                let k = crossings.len();
                crossings.push(p + d * t);
                on_a[i].push((t, k));
                on_b[j].push((u, k));
            }
        }
    }
    if crossings.is_empty() {
        let within = |x: &[Vec2], y: &[Vec2]| x.iter().all(|&p| inside(y, p));
        return if within(b, a) {
            Some(a.to_vec())
        } else if within(a, b) {
            Some(b.to_vec())
        } else {
            None
        };
    }
    let ring = |poly: &[Vec2], on: &mut [Vec<(f32, usize)>]| -> Vec<(Vec2, Option<usize>)> {
        let mut out = Vec::new();
        for (i, &corner) in poly.iter().enumerate() {
            out.push((corner, None));
            on[i].sort_by(|x, y| x.0.total_cmp(&y.0));
            out.extend(on[i].iter().map(|&(_, k)| (crossings[k], Some(k))));
        }
        out
    };
    let rings = [ring(a, &mut on_a), ring(b, &mut on_b)];
    let at: Vec<[usize; 2]> = (0..crossings.len())
        .map(|k| [0, 1].map(|r| rings[r].iter().position(|&(_, c)| c == Some(k)).expect("put in")))
        .collect();
    let start = rings[0].iter().position(|&(p, c)| c.is_none() && !inside(b, p))?;
    let (mut r, mut i) = (0, start);
    let mut out = Vec::new();
    for _ in 0..rings[0].len() + rings[1].len() + 1 {
        let (p, crossing) = rings[r][i];
        out.push(p);
        if let Some(k) = crossing {
            r = 1 - r;
            i = at[k][r];
        }
        i = (i + 1) % rings[r].len();
        if r == 0 && i == start {
            return Some(out);
        }
    }
    None
}

/// A counter-clockwise contour with each corner moved `by` out along the normal of its two edges'
/// unit directions summed (`ArealMap.dll:0x10013190`).
fn moved_out(contour: &[Vec2], by: f32) -> Vec<Vec2> {
    let n = contour.len();
    let along = |k: usize| unit(contour[(k + 1) % n] - contour[k % n]);
    (0..n).map(|k| contour[k] - left(unit(along(k + n - 1) + along(k))) * by).collect()
}

/// A footprint's box across the ground, [`SNAP`] wider all round.
fn hole_box(hole: &[Vec2]) -> (Vec2, Vec2) {
    let lo = hole.iter().copied().fold(Vec2::splat(f32::MAX), Vec2::min);
    let hi = hole.iter().copied().fold(Vec2::splat(f32::MIN), Vec2::max);
    (lo - Vec2::splat(SNAP), hi + Vec2::splat(SNAP))
}

/// Whether `p` lies on the segment from `a` to `b`, within `slack`.
fn on_segment(a: Vec2, b: Vec2, p: Vec2, slack: f32) -> bool {
    let e = b - a;
    let t = ((p - a).dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0);
    (a + e * t).distance(p) < slack
}

/// What a segment being cut in meets next from the vertex it has reached.
enum Step {
    Vertex(Vec3),
    Split(usize, usize, Vec3),
}

impl Graph {
    pub fn new(map: ArealMap) -> Self {
        let bounds = map.bounds();
        let mut triangles = Vec::new();
        let mut of_areal = Vec::with_capacity(map.areals.len());
        // Where each areal edge landed: (triangle, its edge).
        let mut outer: Vec<Vec<Option<(usize, usize)>>> = Vec::with_capacity(map.areals.len());
        for (a, areal) in map.areals.iter().enumerate() {
            let n = areal.vertices.len();
            let start = triangles.len();
            let polygon: Vec<DVec2> =
                areal.vertices.iter().map(|v| DVec2::new(f64::from(v[0]), f64::from(v[1]))).collect();
            let mut edges = vec![None; n];
            let mut diagonals: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
            for corners in triangulate(&polygon) {
                let t = triangles.len();
                let mut across = [None; 3];
                for k in 0..3 {
                    let (i, j) = (corners[k], corners[(k + 1) % 3]);
                    if j == (i + 1) % n {
                        edges[i] = Some((t, k));
                    } else if let Some((u, e)) = diagonals.remove(&(i.min(j), i.max(j))) {
                        across[k] = Some(u);
                        let tri: &mut Triangle = &mut triangles[u];
                        tri.across[e] = Some(t);
                    } else {
                        diagonals.insert((i.min(j), i.max(j)), (t, k));
                    }
                }
                triangles.push(Triangle {
                    corners: corners.map(|i| Vec3::from(areal.vertices[i])),
                    vertices: [0; 3],
                    areal: a,
                    across,
                });
            }
            of_areal.push((start..triangles.len()).collect());
            outer.push(edges);
        }
        // Across an areal's edge lies the triangle on its twin in the neighbour.
        for (a, areal) in map.areals.iter().enumerate() {
            for (e, &(neighbour, twin)) in areal.edges.iter().enumerate() {
                let (Ok(b), Ok(twin)) = (usize::try_from(neighbour), usize::try_from(twin)) else { continue };
                let there = outer.get(b).and_then(|edges| edges.get(twin).copied().flatten());
                if let (Some((t, k)), Some((u, _))) = (outer[a][e], there) {
                    triangles[t].across[k] = Some(u);
                }
            }
        }
        let broken = vec![false; map.areals.len()];
        let mut draws = CentreDraws::default();
        let centres = map.areals.iter().map(|a| load_centre(a, &mut draws)).collect();
        let mut graph = Self {
            holes_of: vec![Vec::new(); map.areals.len()],
            obstacles_of: vec![Vec::new(); map.areals.len()],
            contours: Vec::new(),
            map,
            bounds,
            triangles,
            of_areal,
            broken,
            holes: Vec::new(),
            centres,
            draws,
            pieces: Vec::new(),
            piece_of: Vec::new(),
            rings: Vec::new(),
        };
        graph.finish();
        graph
    }

    /// The buildings' contours, their variable `0x203`, which the walk asks of every building in
    /// the game queue's class-3 list whether a way meets it (`Behavior.dll:0x100418c0`): a way to
    /// a step's waypoint that leaves its areal and meets one is walked round the areal's corners
    /// ([`Graph::round_whole`], [`Graph::round_piece`]). A tree's or a stone's box is not asked.
    pub fn set_rings(&mut self, rings: Vec<Vec<Vec2>>) {
        self.rings = rings.into_iter().filter(|r| r.len() >= 3).collect();
    }

    /// The vertices, and the pieces each areal's triangles make, worked out afresh.
    fn finish(&mut self) {
        // A vertex is a place, to the centimetre, that corners share.
        let mut places: HashMap<(i64, i64), usize> = HashMap::new();
        for tri in &mut self.triangles {
            for k in 0..3 {
                let key =
                    ((tri.corners[k].x * 100.0).round() as i64, (tri.corners[k].y * 100.0).round() as i64);
                let next = places.len();
                tri.vertices[k] = *places.entry(key).or_insert(next);
            }
        }

        let n = self.triangles.len();
        let mut piece_of = vec![usize::MAX; n];
        let mut pieces: Vec<Piece> = Vec::new();
        for first in 0..n {
            if piece_of[first] != usize::MAX {
                continue;
            }
            let (areal, p) = (self.triangles[first].areal, pieces.len());
            let (mut stack, mut members) = (vec![first], Vec::new());
            piece_of[first] = p;
            while let Some(t) = stack.pop() {
                members.push(t);
                for &u in self.triangles[t].across.iter().flatten() {
                    if piece_of[u] == usize::MAX && self.triangles[u].areal == areal {
                        piece_of[u] = p;
                        stack.push(u);
                    }
                }
            }
            pieces.push(Piece {
                areal,
                triangles: members,
                centre: Vec3::ZERO,
                outline: Vec::new(),
                links: Vec::new(),
            });
        }
        let mut draws = self.draws;
        let boxes: Vec<(Vec2, Vec2)> = self.holes.iter().map(|hole| hole_box(hole)).collect();
        for (p, piece) in pieces.iter_mut().enumerate() {
            let record = self.centres[piece.areal].extend(0.0);
            piece.centre = if self.broken[piece.areal] {
                let outline = self.outline(&piece.triangles, p, &piece_of, &boxes);
                piece.outline = outline.iter().map(|q| q.truncate()).collect();
                sub_areal_centre(&outline, &mut draws).unwrap_or(record)
            } else {
                record
            };
        }
        self.draws = draws;
        // A whole areal links to a broken neighbour only across an edge that holds one sub-areal
        // (`ArealMap.dll:0x100232fd`-`0x10023357`); the sub-areals still link back to it.
        let mut shut: HashMap<(usize, usize), bool> = HashMap::new();
        for piece in &mut pieces {
            let mut links = Vec::new();
            let whole = !self.broken[piece.areal];
            for &t in &piece.triangles {
                let tri = &self.triangles[t];
                for (k, u) in tri.across.iter().enumerate() {
                    let Some(&u) = u.as_ref() else { continue };
                    let (q, there) = (piece_of[u], self.triangles[u].areal);
                    if there == piece.areal || !self.walkable(there) || links.contains(&q) {
                        continue;
                    }
                    if whole && self.broken[there] {
                        let (p0, p1) = (tri.flat(k), tri.flat(k + 1));
                        let edge = self.map.areals[piece.areal].edges.iter().enumerate().find_map(
                            |(e, &(n, twin))| {
                                let polygon = &self.map.areals[piece.areal].vertices;
                                let (a0, a1) = (Vec2::new(polygon[e][0], polygon[e][1]), {
                                    let v = polygon[(e + 1) % polygon.len()];
                                    Vec2::new(v[0], v[1])
                                });
                                (usize::try_from(n).ok() == Some(there)
                                    && on_segment(a0, a1, p0, ON_EDGE)
                                    && on_segment(a0, a1, p1, ON_EDGE))
                                .then(|| usize::try_from(twin).ok())
                                .flatten()
                            },
                        );
                        let refused = edge.is_none_or(|twin| {
                            *shut.entry((there, twin)).or_insert_with(|| self.edge_runs(there, twin) != 1)
                        });
                        if refused {
                            continue;
                        }
                    }
                    links.push(q);
                }
            }
            piece.links = links;
        }
        self.pieces = pieces;
        self.piece_of = piece_of;
    }

    /// How many sub-areal edges areal `a`'s edge `e` holds: its runs outside every footprint cut
    /// out of the areal, as the broken areal's table of edges counts them (`ArealMap.dll`, the
    /// areal's `+0x78`, 20 bytes an edge, its count at `+4`).
    fn edge_runs(&self, a: usize, e: usize) -> usize {
        let polygon = &self.map.areals[a].vertices;
        let n = polygon.len();
        let (p, q) = (
            Vec2::new(polygon[e][0], polygon[e][1]),
            Vec2::new(polygon[(e + 1) % n][0], polygon[(e + 1) % n][1]),
        );
        let holes: Vec<&Vec<Vec2>> = self.holes_of[a].iter().map(|&h| &self.holes[h]).collect();
        let mut cuts = vec![0.0f32, 1.0];
        for hole in &holes {
            let m = hole.len();
            for (j, &r) in hole.iter().enumerate() {
                let t = hole[(j + 1) % m];
                let (d, f) = (q - p, t - r);
                let det = d.perp_dot(f);
                if det.abs() <= 1e-9 {
                    continue;
                }
                let along = (r - p).perp_dot(f) / det;
                let u = (r - p).perp_dot(d) / det;
                if (0.0..=1.0).contains(&along) && (0.0..=1.0).contains(&u) {
                    cuts.push(along);
                }
            }
        }
        cuts.sort_by(f32::total_cmp);
        let outside = |s: f32| {
            let x = p.lerp(q, s);
            !holes.iter().any(|h| inside(h, x))
        };
        let mut runs = 0;
        let mut open = false;
        for w in cuts.windows(2) {
            if w[1] - w[0] <= 1e-6 {
                continue;
            }
            let out = outside((w[0] + w[1]) / 2.0);
            if out && !open {
                runs += 1;
            }
            open = out;
        }
        runs
    }

    /// Piece `p`'s outline as the game traces a sub-areal (`GenerateSubAreal`,
    /// `ArealMap.dll:0x1000fe00`): the outer boundary of its triangles `members`, counter-clockwise,
    /// with the points the tracer has. It walks the areal's outline forward and the footprint's
    /// back, and keeps every point it passes, each crossing of the two once: so a corner of the
    /// areal, a corner of a footprint, and a point where a footprint's edge crosses the areal's
    /// edge or another footprint's. The points where a footprint's edge was cut into the areal's
    /// own triangles are none of these, and go.
    fn outline(&self, members: &[usize], p: usize, piece_of: &[usize], boxes: &[(Vec2, Vec2)]) -> Vec<Vec3> {
        // Each edge with no triangle of the piece across it, by the vertex it leaves.
        let mut leaving: std::collections::BTreeMap<usize, Vec<(usize, Vec3)>> = Default::default();
        for &t in members {
            let tri = &self.triangles[t];
            for k in (0..3).filter(|&k| tri.across[k].is_none_or(|u| piece_of[u] != p)) {
                leaving.entry(tri.vertices[k]).or_default().push((tri.vertices[(k + 1) % 3], tri.corners[k]));
            }
        }
        let mut loops: Vec<Vec<Vec3>> = Vec::new();
        while let Some((&start, _)) = leaving.iter().find(|(_, edges)| !edges.is_empty()) {
            let mut run = Vec::new();
            let mut at = start;
            while let Some((next, point)) = leaving.get_mut(&at).and_then(|edges| edges.pop()) {
                run.push(point);
                at = next;
                if at == start {
                    break;
                }
            }
            loops.push(run);
        }
        let area = |run: &[Vec3]| -> f32 {
            (0..run.len()).map(|k| run[k].truncate().perp_dot(run[(k + 1) % run.len()].truncate())).sum()
        };
        let Some(outer) = loops.into_iter().max_by(|a, b| area(a).total_cmp(&area(b))) else {
            return Vec::new();
        };
        let Some(&first) = members.first() else { return Vec::new() };
        let areal = &self.map.areals[self.triangles[first].areal];
        let polygon: Vec<Vec2> = areal.vertices.iter().map(|v| Vec2::new(v[0], v[1])).collect();
        let n = polygon.len();
        let kept = |q: Vec2| {
            if polygon.iter().any(|c| c.distance(q) < SNAP) {
                return true;
            }
            let on_areal = (0..n).any(|k| on_segment(polygon[k], polygon[(k + 1) % n], q, ON_EDGE));
            let mut footprints = 0;
            for (hole, &(lo, hi)) in self.holes.iter().zip(boxes) {
                if q.cmplt(lo).any() || q.cmpgt(hi).any() {
                    continue;
                }
                let m = hole.len();
                if hole.iter().any(|c| c.distance(q) < SNAP) {
                    return true;
                }
                if (0..m).any(|k| on_segment(hole[k], hole[(k + 1) % m], q, ON_EDGE)) {
                    footprints += 1;
                }
            }
            (on_areal && footprints > 0) || footprints > 1
        };
        // A sliver whose points the test above cannot tell keeps them all.
        let traced: Vec<Vec3> = outer.iter().copied().filter(|q| kept(q.truncate())).collect();
        if traced.len() < 3 { outer } else { traced }
    }

    /// Cut the statics' `footprints` out of the walkable areals, as the areal map does for a
    /// tree or a stone, whose footprint is its box, and for a building, whose footprint is its
    /// contour (`M_ISystemArealMap::OnAddStatic`, `ArealMap.dll:0x10022580`, `0x1000f660`): each a
    /// polygon across the ground, corners in order, convex or not. What lies inside is no longer
    /// walkable, an areal it cuts apart falls into pieces the search takes as nodes, and one it
    /// lies wholly inside keeps a hole a walk goes round. Every footprint of a map is cut in one
    /// call: a second would find the ground under the first already gone.
    ///
    /// A piece of an areal a footprint broke is the game's sub-areal, measured from the corners
    /// the game traces it by ([`Graph::outline`], [`sub_areal_centre`]), and walked across inside
    /// that outline, round every contour that lies wholly inside the areal ([`Graph::local_points`]).
    ///
    /// The holes a broken areal keeps for its local path are its footprints with each run of those
    /// that meet joined into one contour, where that crosses no edge of the areal
    /// ([`Graph::join_holes`]).
    ///
    /// STAND-IN: docs/24-motion/evidence/routes.md#the-local-path -- the footprints' edges are cut into the
    /// triangles, what lies inside goes, and each areal's triangles that still hang together make
    /// a piece, where the game divides the areal's polygon: so a piece links to the pieces its
    /// triangles touch across the areal's edges, and a step's waypoint lies on a triangle's edge,
    /// where the game links a sub-areal by its own edges on the areal's, and a whole areal to a
    /// broken one only across an edge that holds one sub-areal (`ArealMap.dll:0x10023316`); and a
    /// sub-areal's corners take their heights from the areal's own, where the game asks the
    /// landscape under each (`0x10011b70`).
    pub fn carve(&mut self, footprints: &[Vec<Vec2>]) {
        if footprints.is_empty() {
            return;
        }
        let (lo, hi) = self.bounds;
        let on_map = |p: Vec2| Vec2::new(p.x.clamp(lo[0], hi[0]), p.y.clamp(lo[1], hi[1]));
        let polygons: Vec<Vec<Vec2>> = footprints
            .iter()
            .filter(|f| f.len() >= 3)
            .map(|f| {
                let mut f: Vec<Vec2> = f.iter().copied().map(on_map).collect();
                let area: f32 = (0..f.len()).map(|k| f[k].perp_dot(f[(k + 1) % f.len()])).sum();
                if area < 0.0 {
                    f.reverse();
                }
                f
            })
            .collect();
        let first = self.holes.len();
        self.holes.extend_from_slice(&polygons);
        for (h, hole) in self.holes.iter().enumerate().skip(first) {
            for a in self.areals_over(hole_box(hole)) {
                let areal = &self.map.areals[a];
                let polygon: Vec<Vec2> = areal.vertices.iter().map(|v| Vec2::new(v[0], v[1])).collect();
                if areal.usable() && meet(&polygon, hole) && !self.holes_of[a].contains(&h) {
                    self.holes_of[a].push(h);
                }
            }
        }
        self.join_holes();
        for f in &polygons {
            let corners: Vec<Option<Vec3>> = f.iter().map(|&p| self.insert_point(p)).collect();
            for k in 0..corners.len() {
                if let (Some(a), Some(b)) = (corners[k], corners[(k + 1) % corners.len()]) {
                    self.insert_segment(a, b);
                }
            }
        }
        let gone: Vec<bool> = self
            .triangles
            .iter()
            .map(|t| self.walkable(t.areal) && polygons.iter().any(|f| inside(f, t.centroid())))
            .collect();
        let mut index = vec![usize::MAX; self.triangles.len()];
        let mut kept = Vec::with_capacity(self.triangles.len());
        for (t, tri) in self.triangles.iter().enumerate() {
            if gone[t] {
                self.broken[tri.areal] = true;
            } else {
                index[t] = kept.len();
                kept.push(tri.clone());
            }
        }
        for tri in &mut kept {
            for e in &mut tri.across {
                *e = e.and_then(|u| (index[u] != usize::MAX).then_some(index[u]));
            }
        }
        self.of_areal = vec![Vec::new(); self.map.areals.len()];
        for (t, tri) in kept.iter().enumerate() {
            self.of_areal[tri.areal].push(t);
        }
        self.triangles = kept;
        self.finish();
    }

    /// Every areal the grid lists over the box from `lo` to `hi`.
    /// Each broken areal's holes as `MBrokenAreal::Divide` keeps them (`ArealMap.dll:0x10010b10`):
    /// a footprint inside a hole becomes that hole and one that meets a hole becomes their union, so
    /// each run of the areal's footprints that meet one another is one contour, the outer contour of
    /// their union ([`unite`]); a pair whose union does not trace stays two. The same run on several
    /// areals is one contour.
    ///
    /// **Only a contour that lies wholly inside a sub-areal is kept for a hole**
    /// (`0x1001112d`-`0x10011177`), and so an obstacle of the local path. One that crosses a
    /// sub-areal's edge is cut out of its outline instead (`0x100111e2`), and the outline is all
    /// the local path has of it.
    fn join_holes(&mut self) {
        let mut runs: HashMap<Vec<usize>, Vec<usize>> = HashMap::new();
        let mut contours: Vec<Vec<Vec2>> = Vec::new();
        let mut obstacles_of = vec![Vec::new(); self.map.areals.len()];
        let whole: Vec<Vec<Vec2>> = (0..self.map.areals.len())
            .map(|a| if self.holes_of[a].is_empty() { Vec::new() } else { self.polygon(a) })
            .collect();
        for (a, list) in self.holes_of.iter().enumerate() {
            let mut left: Vec<usize> = list.clone();
            while let Some(first) = left.first().copied() {
                left.remove(0);
                let mut members = vec![first];
                let mut joined = vec![self.holes[first].clone()];
                loop {
                    let next = left.iter().position(|&h| joined.iter().any(|c| meet(c, &self.holes[h])));
                    let Some(k) = next else { break };
                    let h = left.remove(k);
                    members.push(h);
                    let hole = &self.holes[h];
                    match joined
                        .iter()
                        .position(|c| meet(c, hole))
                        .and_then(|i| Some((i, unite(&joined[i], hole)?)))
                    {
                        Some((i, union)) => joined[i] = union,
                        None => joined.push(hole.clone()),
                    }
                }
                members.sort_unstable();
                let indices = runs.entry(members).or_insert_with(|| {
                    let start = contours.len();
                    contours.extend(joined);
                    (start..contours.len()).collect()
                });
                obstacles_of[a].extend(indices.iter().copied().filter(|&c| within(&whole[a], &contours[c])));
            }
        }
        self.contours = contours;
        self.obstacles_of = obstacles_of;
    }

    fn areals_over(&self, (lo, hi): (Vec2, Vec2)) -> Vec<usize> {
        let (low, high) = self.bounds;
        let (across, down) = (self.map.cells_across.max(1), self.map.cells_down.max(1));
        let cell = |v: f32, k: usize, count: usize| {
            let span = (high[k] - low[k]).max(1e-6);
            (((v - low[k]) / span * count as f32).floor().max(0.0) as usize).min(count - 1)
        };
        let mut areals: Vec<usize> = Vec::new();
        for x in cell(lo.x, 0, across)..=cell(hi.x, 0, across) {
            for y in cell(lo.y, 1, down)..=cell(hi.y, 1, down) {
                for &a in self.map.cells.get(x * down + y).map_or(&[][..], |c| &c[..]) {
                    if !areals.contains(&usize::from(a)) {
                        areals.push(usize::from(a));
                    }
                }
            }
        }
        areals
    }

    /// The triangles of every areal the grid lists within `rings` cells of `p`.
    fn near(&self, p: Vec2, rings: i32) -> Vec<usize> {
        let (lo, hi) = self.bounds;
        let cell = Vec2::new(
            (hi[0] - lo[0]) / self.map.cells_across.max(1) as f32,
            (hi[1] - lo[1]) / self.map.cells_down.max(1) as f32,
        );
        let mut areals: Vec<usize> = Vec::new();
        for dx in -rings..=rings {
            for dy in -rings..=rings {
                let q = p + Vec2::new(dx as f32 * cell.x, dy as f32 * cell.y);
                for &a in self.map.listed_at(self.bounds, q.x, q.y) {
                    if !areals.contains(&usize::from(a)) {
                        areals.push(usize::from(a));
                    }
                }
            }
        }
        areals.iter().flat_map(|&a| self.of_areal.get(a).cloned().unwrap_or_default()).collect()
    }

    /// Point `n` of neighbour `n` of a split at `from` now answers `to`.
    fn repoint(&mut self, n: Option<usize>, from: usize, to: usize) {
        if let Some(n) = n {
            for e in &mut self.triangles[n].across {
                if *e == Some(from) {
                    *e = Some(to);
                }
            }
        }
    }

    /// Triangle `t` cut in two at `x` on its edge `k`: the two halves, each with that edge's
    /// part first, the neighbour across it left for the caller to join.
    fn split_side(&mut self, t: usize, k: usize, x: Vec3) -> (usize, usize) {
        let old = self.triangles[t].clone();
        let c = |i: usize| old.corners[(k + i) % 3];
        let n = |i: usize| old.across[(k + i) % 3];
        let b = self.triangles.len();
        self.triangles[t] = Triangle {
            corners: [c(0), x, c(2)],
            vertices: [0; 3],
            areal: old.areal,
            across: [None, Some(b), n(2)],
        };
        self.triangles.push(Triangle {
            corners: [x, c(1), c(2)],
            vertices: [0; 3],
            areal: old.areal,
            across: [None, n(1), Some(t)],
        });
        self.of_areal[old.areal].push(b);
        self.repoint(n(1), t, b);
        (t, b)
    }

    /// Edge `k` of triangle `t` cut at `x`, and the triangle across it with it.
    fn split_edge(&mut self, t: usize, k: usize, x: Vec3) {
        let u = self.triangles[t].across[k];
        let (ta, tb) = self.split_side(t, k, x);
        let Some(u) = u else { return };
        let Some(k2) = (0..3).find(|&e| self.triangles[u].across[e] == Some(t)) else { return };
        let (ua, ub) = self.split_side(u, k2, x);
        // `t`'s edge runs one way and `u`'s the other: each half meets the other's far half.
        self.triangles[ta].across[0] = Some(ub);
        self.triangles[ub].across[0] = Some(ta);
        self.triangles[tb].across[0] = Some(ua);
        self.triangles[ua].across[0] = Some(tb);
    }

    /// Triangle `t` cut into three about `x` inside it.
    fn split_face(&mut self, t: usize, x: Vec3) {
        let old = self.triangles[t].clone();
        let ([c0, c1, c2], [n0, n1, n2], areal) = (old.corners, old.across, old.areal);
        let (t1, t2) = (self.triangles.len(), self.triangles.len() + 1);
        let tri = |corners, across| Triangle { corners, vertices: [0; 3], areal, across };
        self.triangles[t] = tri([c0, c1, x], [n0, Some(t1), Some(t2)]);
        self.triangles.push(tri([c1, c2, x], [n1, Some(t2), Some(t)]));
        self.triangles.push(tri([c2, c0, x], [n2, Some(t), Some(t1)]));
        self.of_areal[areal].extend([t1, t2]);
        self.repoint(n1, t, t1);
        self.repoint(n2, t, t2);
    }

    /// A vertex at `p`: one already there within [`SNAP`], or `p` cut into the edge or the
    /// triangle it lies on. None off the triangles.
    fn insert_point(&mut self, p: Vec2) -> Option<Vec3> {
        let t = self.near(p, 1).into_iter().find(|&t| self.triangles[t].holds(p, 1e-3))?;
        let tri = self.triangles[t].clone();
        if let Some(k) = (0..3).find(|&k| tri.flat(k).distance(p) < SNAP) {
            return Some(tri.corners[k]);
        }
        for k in 0..3 {
            let (a, b) = (tri.corners[k], tri.corners[(k + 1) % 3]);
            let e = (b - a).truncate();
            let s = ((p - a.truncate()).dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0);
            if (a.truncate() + e * s).distance(p) < SNAP * 0.2 {
                let x = a.lerp(b, s);
                self.split_edge(t, k, x);
                return Some(x);
            }
        }
        let x = p.extend(tri.height(p));
        self.split_face(t, x);
        Some(x)
    }

    /// The segment from vertex `a` to vertex `b` cut into the triangles: each edge it crosses
    /// split where it does, until it runs along edges from one to the other.
    fn insert_segment(&mut self, a: Vec3, b: Vec3) {
        let mut at = a;
        for _ in 0..4096 {
            let (here, there) = (at.truncate(), b.truncate());
            if here.distance(there) < SNAP {
                return;
            }
            let d = there - here;
            let mut step = None;
            for t in self.near(here, 1) {
                let tri = &self.triangles[t];
                let Some(i) = (0..3).find(|&k| tri.flat(k).distance(here) < 1e-4) else { continue };
                let (p, q) = (tri.corners[(i + 1) % 3], tri.corners[(i + 2) % 3]);
                if p.truncate().distance(there) < SNAP || q.truncate().distance(there) < SNAP {
                    return;
                }
                let (pp, qq) = (p.truncate() - here, q.truncate() - here);
                let along = |v: Vec2| v.perp_dot(d).abs() <= 1e-4 * v.length() * d.length() && v.dot(d) > 0.0;
                if along(pp) {
                    step = Some(Step::Vertex(p));
                    break;
                }
                if along(qq) {
                    step = Some(Step::Vertex(q));
                    break;
                }
                if pp.perp_dot(d) > 0.0 && d.perp_dot(qq) > 0.0 {
                    let e = (q - p).truncate();
                    let denominator = d.perp_dot(e);
                    if denominator.abs() < 1e-9 {
                        continue;
                    }
                    let r = ((p.truncate() - here).perp_dot(d) / denominator).clamp(0.0, 1.0);
                    let x = p.lerp(q, r);
                    if x.truncate().distance(here) > d.length() + SNAP {
                        return;
                    }
                    step = Some(if x.truncate().distance(p.truncate()) < SNAP {
                        Step::Vertex(p)
                    } else if x.truncate().distance(q.truncate()) < SNAP {
                        Step::Vertex(q)
                    } else {
                        Step::Split(t, (i + 1) % 3, x)
                    });
                    break;
                }
            }
            match step {
                Some(Step::Vertex(v)) => at = v,
                Some(Step::Split(t, k, x)) => {
                    self.split_edge(t, k, x);
                    at = x;
                }
                None => return,
            }
        }
    }

    pub fn map(&self) -> &ArealMap {
        &self.map
    }

    /// The footprints cut out ([`Graph::carve`]), each counter-clockwise, one for each object.
    pub fn holes(&self) -> &[Vec<Vec2>] {
        &self.holes
    }

    /// Each piece of a broken areal, the game's sub-areal: its areal, the outline the game traces
    /// it by, and the centre the search measures it from.
    pub fn sub_areals(&self) -> Vec<(usize, Vec<Vec3>, Vec3)> {
        let boxes: Vec<(Vec2, Vec2)> = self.holes.iter().map(|hole| hole_box(hole)).collect();
        (0..self.pieces.len())
            .filter(|&p| self.broken[self.pieces[p].areal])
            .map(|p| {
                let piece = &self.pieces[p];
                (piece.areal, self.outline(&piece.triangles, p, &self.piece_of, &boxes), piece.centre)
            })
            .collect()
    }

    /// The areal under `(x, y)`.
    pub fn areal_at(&self, x: f32, y: f32) -> Option<usize> {
        self.map.areal_at(self.bounds, x, y)
    }

    /// Whether `(x, y)` lies on a walkable areal: one whose first flag word is set, which the
    /// search links (`ArealMap.dll:0x100232ab`) and a walker may be sent to.
    pub fn usable(&self, x: f32, y: f32) -> bool {
        self.areal_at(x, y).is_some_and(|a| self.walkable(a))
    }

    /// Whether `(x, y)` lies on a walkable areal inside a footprint cut out of it.
    pub fn in_footprint(&self, x: f32, y: f32) -> bool {
        let p = Vec2::new(x, y);
        self.areal_at(x, y).is_some_and(|a| {
            self.walkable(a) && !self.of_areal[a].iter().any(|&t| self.triangles[t].holds(p, 1e-3))
        })
    }

    fn walkable(&self, a: usize) -> bool {
        self.map.areals.get(a).is_some_and(|areal| areal.usable())
    }

    /// The triangle under `p`: one of its areal's, or, on an edge the areals' own test leaves
    /// out or in a footprint, the nearest of those the grid lists there.
    fn triangle_at(&self, p: Vec2) -> Option<usize> {
        if let Some(a) = self.areal_at(p.x, p.y)
            && let Some(t) = self.of_areal[a].iter().copied().find(|&t| self.triangles[t].holds(p, 1e-3))
        {
            return Some(t);
        }
        self.map
            .listed_at(self.bounds, p.x, p.y)
            .iter()
            .flat_map(|&a| self.of_areal.get(usize::from(a)).cloned().unwrap_or_default())
            .min_by(|&x, &y| {
                let d = |t: usize| self.triangles[t].nearest(p).distance_squared(p);
                d(x).total_cmp(&d(y))
            })
    }

    /// The node the search starts from for a unit at `from` (`Behavior.dll:0x1003bfae`): the
    /// vertex of `ways` it counts itself at, whatever its position says, or the piece under it.
    fn start_node(&self, from: Vec3, ways: &[Way], on: Option<OnWay>) -> Result<Node, Refusal> {
        if let Some((w, v)) = on.filter(|&(w, v)| ways.get(w).is_some_and(|way| v < way.points.len())) {
            return Ok(Node::Vertex(w, v));
        }
        if self.in_footprint(from.x, from.y) {
            return Err(Refusal::Obstacle);
        }
        match self.triangle_at(from.truncate()) {
            Some(t) if self.walkable(self.triangles[t].areal) => Ok(Node::Piece(self.piece_of[t])),
            _ => Err(Refusal::Stranded),
        }
    }

    /// The places a walker passes from `from` to `goal` on the ground, the last `goal` itself.
    /// The search starts from [`Graph::start_node`], `on` the vertex of `ways` the unit counts
    /// itself at, and ends at the piece under `goal`. `random` gives a number in 0..1 for each
    /// link tried, and for a corner of a walk round a sub-areal that finds no depth inside
    /// ([`Graph::round_piece`]). A flyer's walk is searched only with walker `+0x28` clear, its
    /// `CanFly` copy, which `MWalker::SetTarget` clears where the unit or the goal is on a
    /// building and with it set goes straight (`Behavior.dll:0x1003bfc4`-`0x1003bfcc`,
    /// `0x10036915`): so whatever searches it walks it as a walker's ([`Graph::walk`]).
    ///
    /// A goal in a hole is no node of the search (`Behavior.dll:0x10043220` answers 0 for its
    /// kinds 8, 9 and 10, and the search refuses a null end at `0x1002092e`), so the walker finds
    /// no way to it; the log line "Finish is inside ObstacleContour" (`0x10039337`) is the local
    /// path's guard against a state that never arises.
    #[allow(clippy::too_many_arguments)]
    pub fn route(
        &self,
        from: Vec3,
        goal: Vec3,
        ways: &[Way],
        on: Option<OnWay>,
        size: u8,
        random: &mut dyn FnMut() -> f32,
    ) -> Result<Vec<Place>, Refusal> {
        self.route_by(from, goal, ways, on, size, true, random)
    }

    /// [`Graph::route`], with `corners` whether the walks round a piece's corners are in it
    /// ([`Graph::round_whole`], [`Graph::round_piece`]). Without them each leg has its local path
    /// alone, which goes round what stands in its way by the shorter side.
    #[allow(clippy::too_many_arguments)]
    pub fn route_by(
        &self,
        from: Vec3,
        goal: Vec3,
        ways: &[Way],
        on: Option<OnWay>,
        size: u8,
        corners: bool,
        random: &mut dyn FnMut() -> f32,
    ) -> Result<Vec<Place>, Refusal> {
        let areal = match self.areal_at(goal.x, goal.y) {
            Some(a) if self.walkable(a) => a,
            _ => return Err(Refusal::Goal),
        };
        let start = self.start_node(from, ways, on)?;
        let end = self.of_areal[areal]
            .iter()
            .copied()
            .find(|&t| self.triangles[t].holds(goal.truncate(), 1e-3))
            .map(|t| Node::Piece(self.piece_of[t]))
            .ok_or(Refusal::NoWay)?;
        let (nodes, _) = self.search(start, end, ways, size, random).ok_or(Refusal::NoWay)?;
        // The goal carries the areal the areal map finds under it, as `MWalker::SetTarget` files
        // it (`Behavior.dll:0x1003bd8a`-`0x1003bdd7`), which the local path's 3 m test asks.
        let goal = Place { areal: Some(areal), ..Place::at(goal) };
        Ok(self.walk(&nodes, from, goal, ways, corners, random))
    }

    /// What the search's way from `from` to vertex `vertex` of way `way` costs, as a refit's
    /// dock pick asks it (`Behavior.dll:0x100364a0`): the goal's cost so far as the search
    /// reaches it (`0x10020c05`), its random factor and all, or why it finds none.
    #[allow(clippy::too_many_arguments)]
    pub fn cost_into(
        &self,
        from: Vec3,
        way: usize,
        vertex: usize,
        ways: &[Way],
        on: Option<OnWay>,
        size: u8,
        random: &mut dyn FnMut() -> f32,
    ) -> Result<f32, Refusal> {
        ways.get(way).and_then(|w| w.points.get(vertex)).ok_or(Refusal::Goal)?;
        let start = self.start_node(from, ways, on)?;
        let (_, cost) =
            self.search(start, Node::Vertex(way, vertex), ways, size, random).ok_or(Refusal::NoWay)?;
        Ok(cost as f32)
    }

    /// The places a walker passes from `from` to vertex `vertex` of way `way`, a place on a
    /// building (`Behavior.dll:0x100422d0`, a node of kind 6): the one search over the areals
    /// and the hall ways together, so the exit it comes in by is the search's, and the exit's
    /// approach ([`Way::approach`]) before it. The goal stands after the vertex the search ends
    /// at, the same place twice, as the queue holds it.
    #[allow(clippy::too_many_arguments)]
    pub fn route_into(
        &self,
        from: Vec3,
        way: usize,
        vertex: usize,
        ways: &[Way],
        on: Option<OnWay>,
        size: u8,
        random: &mut dyn FnMut() -> f32,
    ) -> Result<Vec<Place>, Refusal> {
        self.route_into_by(from, way, vertex, ways, on, size, true, random)
    }

    /// [`Graph::route_into`], with `corners` as [`Graph::route_by`] has it.
    #[allow(clippy::too_many_arguments)]
    pub fn route_into_by(
        &self,
        from: Vec3,
        way: usize,
        vertex: usize,
        ways: &[Way],
        on: Option<OnWay>,
        size: u8,
        corners: bool,
        random: &mut dyn FnMut() -> f32,
    ) -> Result<Vec<Place>, Refusal> {
        let goal = *ways.get(way).and_then(|w| w.points.get(vertex)).ok_or(Refusal::Goal)?;
        let start = self.start_node(from, ways, on)?;
        let (nodes, _) =
            self.search(start, Node::Vertex(way, vertex), ways, size, random).ok_or(Refusal::NoWay)?;
        Ok(self.walk(&nodes, from, Place::vertex(goal, (way, vertex)), ways, corners, random))
    }

    /// Where a walker idle in a hole goes ("Leave Obstacle", `Behavior.dll:0x1003e81d`), and so
    /// a walker in the hole that `from` lies in: from the hole's corner nearest it, across the
    /// ground, [`LEAVE_REACH`] along the sum of the outward unit normals of the corner's two
    /// edges (`0x1003e9a2`-`0x1003ea92`). None outside every hole.
    ///
    /// The hole is the contour the areal keeps, where it lies wholly inside the areal (kind 9 of
    /// slot `0xc0`, `0x1003e864`), and else the footprint that cut the areal's edge, its corners
    /// moved [`CONTOUR_REACH`] out (kind 10, `0x1003e8c2`; `ArealMap.dll:0x10011576`).
    ///
    /// STAND-IN: docs/24-motion/evidence/driving.md#walking-out -- on an areal a footprint covers
    /// whole, which keeps no contour at all (kind 8), the walker goes back into the last areal it
    /// held a place in (`Behavior.dll:0x1003dea1`-`0x1003e119`), where this walks it out of the
    /// footprint.
    pub fn leave_hole(&self, from: Vec3) -> Option<Vec3> {
        let p = from.truncate();
        let areal = self.areal_at(p.x, p.y);
        let kept = areal.and_then(|a| {
            self.obstacles_of[a].iter().map(|&c| &self.contours[c]).find(|c| inside(c, p)).cloned()
        });
        let cut = || {
            let prints = areal.map_or(&[][..], |a| &self.holes_of[a]).iter().map(|&h| &self.holes[h]);
            prints.map(|h| moved_out(h, CONTOUR_REACH)).find(|c| inside(c, p))
        };
        let hole = kept.or_else(cut).or_else(|| self.holes.iter().find(|f| inside(f, p)).cloned())?;
        let n = hole.len();
        let k = (0..n).min_by(|&a, &b| hole[a].distance(p).total_cmp(&hole[b].distance(p)))?;
        let outward = |a: Vec2, b: Vec2| {
            let e = (b - a).normalize_or_zero();
            Vec2::new(e.y, -e.x)
        };
        let out = outward(hole[(k + n - 1) % n], hole[k]) + outward(hole[k], hole[(k + 1) % n]);
        let at = hole[k] + out * LEAVE_REACH;
        let z = self.triangle_at(at).map_or(from.z, |t| self.triangles[t].height(at));
        Some(at.extend(z))
    }

    /// A node's centre, as the search's estimate measures from it in three dimensions
    /// (`Behavior.dll:0x100431eb`-`0x1004320d`): a piece's centre, a whole areal's at height 0
    /// and a sub-areal's at its corners' mean height, and a vertex's point.
    fn node_centre(&self, node: Node, ways: &[Way]) -> Vec3 {
        match node {
            Node::Piece(p) => self.pieces[p].centre,
            Node::Vertex(w, v) => ways[w].points[v],
        }
    }

    /// The nodes from `start` to `end` (`MWorldGraph`, `Behavior.dll:0x10042c10`): A* ordered
    /// by the cost so far and the distance between centres, each link's new cost the old and
    /// the link's scaled by 1 + random × 0.7. It stops as the goal is reached, and fails once it
    /// has taken 2048 nodes. With the nodes, the goal's cost so far as it was reached.
    ///
    /// A vertex is reached only where its size gate lets `size` through
    /// (docs/24, "The global path").
    fn search(
        &self,
        start: Node,
        end: Node,
        ways: &[Way],
        size: u8,
        random: &mut dyn FnMut() -> f32,
    ) -> Option<(Vec<Node>, f64)> {
        if start == end {
            return Some((vec![start], 0.0));
        }
        // Each way's exits by the walkable piece under them.
        let mut exits: HashMap<usize, Vec<Node>> = HashMap::new();
        let mut under: HashMap<Node, usize> = HashMap::new();
        for (w, way) in ways.iter().enumerate() {
            for (v, &p) in way.points.iter().enumerate() {
                if way.flags.get(v).is_some_and(|f| f & VERTEX_EXIT != 0)
                    && let Some(a) = self.areal_at(p.x, p.y).filter(|&a| self.walkable(a))
                    && let Some(t) = self.of_areal[a]
                        .iter()
                        .copied()
                        .find(|&t| self.triangles[t].holds(p.truncate(), 1e-3))
                {
                    exits.entry(self.piece_of[t]).or_default().push(Node::Vertex(w, v));
                    under.insert(Node::Vertex(w, v), self.piece_of[t]);
                }
            }
        }
        let goal = self.node_centre(end, ways);
        // The gates a vertex puts on the unit reaching it, its node's state and its size
        // (`Behavior.dll:0x10042d08`-`0x10042d4a`).
        let fits = |w: usize, v: usize| {
            let way = &ways[w];
            let flags = way.flags.get(v).copied().unwrap_or(0);
            if way.closed.get(v) == Some(&true) {
                false
            } else if flags & VERTEX_ANY_SIZE != 0 {
                true
            } else if flags & VERTEX_BUILDING_SIZE != 0 {
                way.size >= size
            } else {
                size <= SMALL_SIZE
            }
        };
        let links = |node: Node| -> Vec<(Node, f32)> {
            let mut out = Vec::new();
            match node {
                Node::Piece(p) => {
                    let piece = &self.pieces[p];
                    for &q in &piece.links {
                        let span = piece.centre.truncate().distance(self.pieces[q].centre.truncate());
                        out.push((Node::Piece(q), span + AREAL_STEP));
                    }
                    out.extend(exits.get(&p).into_iter().flatten().map(|&x| (x, EXIT_STEP)));
                }
                Node::Vertex(w, v) => {
                    let way = &ways[w];
                    let flag = |u: usize| way.flags.get(u).copied().unwrap_or(0);
                    for &(a, b) in &way.links {
                        let other = if a == v {
                            b
                        } else if b == v {
                            a
                        } else {
                            continue;
                        };
                        let (Some(p), Some(q)) = (way.points.get(v), way.points.get(other)) else { continue };
                        let cost = if (flag(v) | flag(other)) & VERTEX_FLAT != 0 {
                            HALL_FLAT
                        } else {
                            HALL_FACTOR * p.distance(*q) + HALL_STEP
                        };
                        out.push((Node::Vertex(w, other), cost));
                    }
                    if let Some(&p) = under.get(&node) {
                        out.push((Node::Piece(p), EXIT_STEP));
                    }
                    if flag(v) & VERTEX_JOIN != 0 {
                        for (x, there) in ways.iter().enumerate().filter(|&(x, _)| x != w) {
                            for (u, q) in there.points.iter().enumerate() {
                                if there.flags.get(u).is_some_and(|f| f & VERTEX_JOIN != 0)
                                    && q.distance(way.points[v]) < JOIN_REACH
                                {
                                    out.push((Node::Vertex(x, u), JOIN_STEP));
                                }
                            }
                        }
                    }
                }
            }
            out
        };

        let mut cost: HashMap<Node, f64> = HashMap::from([(start, 0.0)]);
        let mut before: HashMap<Node, Node> = HashMap::new();
        let mut closed = HashSet::new();
        let mut open = BinaryHeap::from([Open { estimate: 0.0, node: start }]);
        let mut taken = 0;
        while let Some(Open { node, .. }) = open.pop() {
            if !closed.insert(node) {
                continue;
            }
            taken += 1;
            if taken > MAX_NODES {
                return None;
            }
            for (to, step) in links(node) {
                if closed.contains(&to) {
                    continue;
                }
                if let Node::Vertex(w, v) = to
                    && !fits(w, v)
                {
                    continue;
                }
                let scale = 1.0 + f64::from(random()) * RANDOM_SHARE;
                let reached = (cost[&node] + f64::from(step)) * scale;
                if cost.get(&to).is_some_and(|&c| c <= reached) {
                    continue;
                }
                cost.insert(to, reached);
                before.insert(to, node);
                if to == end {
                    let mut nodes = vec![end];
                    while let Some(&n) = before.get(nodes.last().expect("one")) {
                        nodes.push(n);
                    }
                    nodes.reverse();
                    return Some((nodes, reached));
                }
                let estimate = reached + f64::from(self.node_centre(to, ways).distance(goal));
                open.push(Open { estimate, node: to });
            }
        }
        None
    }

    /// A whole areal's own polygon, across the ground.
    fn polygon(&self, a: usize) -> Vec<Vec2> {
        self.map.areals[a].vertices.iter().map(|v| Vec2::new(v[0], v[1])).collect()
    }

    /// The outline a step into piece `p` is moved inside: a piece of a broken areal's traced
    /// outline, or a whole areal's own polygon.
    fn outline_of(&self, p: usize) -> Vec<Vec2> {
        let piece = &self.pieces[p];
        if self.broken[piece.areal] && piece.outline.len() >= 3 {
            piece.outline.clone()
        } else {
            self.polygon(piece.areal)
        }
    }

    /// The point `p` at the height of the ground under it, or `z` where no triangle lies there.
    fn on_ground(&self, p: Vec2, z: f32) -> Vec3 {
        p.extend(self.triangle_at(p).map_or(z, |t| self.triangles[t].height(p)))
    }

    /// The waypoint of a step out of whole areal `a` into areal `b`, from `at` bound for `goal`
    /// (`Behavior.dll:0x10036a80`-`0x10036f69`), and the edge of `a` it lies on. Of `a`'s own edges
    /// with `b` across, whether or not `b` is broken: where the line from `at` to the goal crosses
    /// one, the crossing, taken whatever came before; else either end moved [`EDGE_INSET`] along
    /// it, taken where it makes the way from `at` through it to the goal shorter than the best so
    /// far, which a crossing counts from itself to the goal alone.
    fn whole_crossing(&self, a: usize, b: usize, at: Vec3, goal: Vec3) -> Option<(Vec3, usize)> {
        let areal = &self.map.areals[a];
        let n = areal.vertices.len();
        let (from, to) = (at.truncate(), goal.truncate());
        let mut best: Option<(Vec3, usize, f32)> = None;
        for e in (0..n).filter(|&e| areal.neighbour(e) == Some(b)) {
            let (p, q) = (Vec3::from(areal.vertices[e]), Vec3::from(areal.vertices[(e + 1) % n]));
            if let Some((along, _)) = crossing(from, to, p.truncate(), q.truncate()) {
                let c = p.lerp(q, along);
                best = Some((c, e, c.truncate().distance(to)));
                continue;
            }
            let inset = (unit((q - p).truncate()) * EDGE_INSET).extend(0.0);
            for end in [p + inset, q - inset] {
                let through = end.truncate().distance(from) + end.truncate().distance(to);
                if best.is_none_or(|(_, _, s)| through < s) {
                    best = Some((end, e, through));
                }
            }
        }
        best.map(|(w, e, _)| (w, e))
    }

    /// The waypoint of a step out of piece `a` of a broken areal into piece `b`, from `at` bound
    /// for `goal` (`Behavior.dll:0x100377d6`-`0x10037de4`), and the edge it lies on, its ends
    /// counter-clockwise about `a`: on an edge of `a` with `b` across it, where the line to the
    /// goal crosses it, else either end moved a fifth of the edge's length along it, an edge whose
    /// fifth is under [`PIECE_EDGE_LEAST`] taking none; of those, the one that makes the way
    /// through it shortest.
    fn piece_crossing(&self, a: usize, b: usize, at: Vec3, goal: Vec3) -> Option<(Vec3, Vec2, Vec2)> {
        let (from, to) = (at.truncate(), goal.truncate());
        let edges: Vec<(Vec3, Vec3)> = self.pieces[a]
            .triangles
            .iter()
            .flat_map(|&t| {
                let tri = &self.triangles[t];
                (0..3)
                    .filter(|&k| tri.across[k].is_some_and(|u| self.piece_of[u] == b))
                    .map(|k| (tri.corners[k], tri.corners[(k + 1) % 3]))
                    .collect::<Vec<_>>()
            })
            .collect();
        let mut best: Option<(Vec3, Vec2, Vec2, f32)> = None;
        for (p, q) in edges {
            let (p2, q2) = (p.truncate(), q.truncate());
            if let Some((along, _)) = crossing(from, to, p2, q2) {
                let c = p.lerp(q, along);
                best = Some((c, p2, q2, c.truncate().distance(to)));
                continue;
            }
            let fifth = (q2 - p2).length() * PIECE_EDGE_INSET;
            if fifth < PIECE_EDGE_LEAST {
                continue;
            }
            let inset = (unit(q2 - p2) * fifth).extend(0.0);
            for end in [p + inset, q - inset] {
                let through = end.truncate().distance(from) + end.truncate().distance(to);
                if best.is_none_or(|(.., s)| through < s) {
                    best = Some((end, p2, q2, through));
                }
            }
        }
        best.map(|(w, p, q, _)| (w, p, q))
    }

    /// Whether the way from `p` to `q` meets a building's contour (`Behavior.dll:0x100418c0`): one
    /// of its edges, or either end inside it.
    fn meets_ring(&self, p: Vec2, q: Vec2) -> bool {
        self.rings.iter().any(|ring| {
            let n = ring.len();
            (0..n).any(|k| segments_meet(p, q, ring[k], ring[(k + 1) % n]))
                || inside(ring, p)
                || inside(ring, q)
        })
    }

    /// The corners of a whole areal's `polygon` a step walks round before its waypoint on edge `e`,
    /// where the way from `at` to it leaves the areal and meets a building's contour
    /// (`Behavior.dll:0x1003743b`-`0x100377d1`, logged "bCrosBadAreal:0"): from the corner nearest
    /// `at`, one way round towards the edge, up to and not including the edge's own first corner,
    /// so the way back round queues the edge's other end and the way on does not, each
    /// [`ROUND_IN`] inside along the unit normal of the chord between the corners either side. It goes on round where the edges from that corner to the edge's end are
    /// shorter than the two edges it measures the other way: the one behind that corner and the
    /// one behind the edge, the loop stepping straight to the edge's own corner
    /// (`0x100375a8`, where the walk round a sub-areal steps to the corner before).
    fn round_whole(&self, polygon: &[Vec2], at: Vec2, e: usize) -> Vec<Vec2> {
        let n = polygon.len();
        let Some(c) = (0..n).min_by(|&i, &j| polygon[i].distance(at).total_cmp(&polygon[j].distance(at)))
        else {
            return Vec::new();
        };
        let (next, prev) = (|i: usize| (i + 1) % n, |i: usize| (i + n - 1) % n);
        let mut on = 0.0;
        let mut i = c;
        loop {
            on += polygon[i].distance(polygon[next(i)]);
            if i == e {
                break;
            }
            i = next(i);
        }
        let mut back = polygon[c].distance(polygon[prev(c)]);
        if c != e {
            back += polygon[e].distance(polygon[prev(e)]);
        }
        let forward = on < back;
        let step = |i: usize| if forward { next(i) } else { prev(i) };
        let mut out = Vec::new();
        let mut i = c;
        while i != e {
            out.push(polygon[i] + left(unit(polygon[next(i)] - polygon[prev(i)])) * ROUND_IN);
            i = step(i);
        }
        out
    }

    /// The corners of piece `p`'s outline the walk from `from` to `to` goes round before it
    /// (`Behavior.dll:0x10041a00`), on a step out of it to its waypoint, on a step onto a hall way's
    /// exit to the exit's approach, and on the goal's own piece to the goal; none for a whole
    /// areal, which it is not asked of. Where the way meets an edge of the outline and a
    /// building's contour ([`Graph::meets_ring`]): from the outline's corner nearest `from`, the
    /// shorter way round to `target`, the corner at the edge the waypoint lies on, or else the one
    /// nearest `to`, not including it; each pushed in along the unit normal of the chord between
    /// the corners either side by the last of [`ROUND_PIECE`] that leaves it inside, else the first
    /// of [`ROUND_DRAWS`] points drawn about it that lies inside, else [`ROUND_LAST`].
    fn round_piece(
        &self,
        p: usize,
        from: Vec2,
        to: Vec2,
        target: Option<usize>,
        random: &mut dyn FnMut() -> f32,
    ) -> Vec<Vec2> {
        let piece = &self.pieces[p];
        let outline = &piece.outline;
        let n = outline.len();
        if !self.broken[piece.areal] || n < 3 {
            return Vec::new();
        }
        let nearest =
            |x: Vec2| (0..n).min_by(|&i, &j| outline[i].distance(x).total_cmp(&outline[j].distance(x)));
        let (Some(target), Some(c)) = (target.or_else(|| nearest(to)), nearest(from)) else {
            return Vec::new();
        };
        let met = (0..n).any(|k| segments_meet(outline[k], outline[(k + 1) % n], from, to));
        if !met || !self.meets_ring(from, to) {
            return Vec::new();
        }
        let (next, prev) = (|i: usize| (i + 1) % n, |i: usize| (i + n - 1) % n);
        let (mut on, mut back) = (0.0, 0.0);
        let mut i = c;
        loop {
            on += outline[i].distance(outline[next(i)]);
            if i == target {
                break;
            }
            i = next(i);
        }
        let mut i = c;
        loop {
            back += outline[i].distance(outline[prev(i)]);
            if i == target {
                break;
            }
            i = prev(i);
        }
        let forward = on < back;
        let step = |i: usize| if forward { next(i) } else { prev(i) };
        let mut out = Vec::new();
        let mut i = c;
        while i != target {
            let corner = outline[i];
            let normal = left(unit(outline[next(i)] - outline[prev(i)]));
            let (first, by, below) = ROUND_PIECE;
            let mut s = first;
            let mut deepest = None;
            while s < below {
                if inside(outline, corner + normal * s) {
                    deepest = Some(s);
                }
                s += by;
            }
            let point = deepest.map(|s| corner + normal * s).or_else(|| {
                let mut draw = || loop {
                    let r = random() * 2.0 - 1.0;
                    if r.abs() >= ROUND_DRAW_LEAST {
                        return r;
                    }
                };
                (0..ROUND_DRAWS).find_map(|_| {
                    let x = corner.x + draw();
                    let q = Vec2::new(x, corner.y + draw());
                    inside(outline, q).then_some(q)
                })
            });
            out.push(point.unwrap_or(corner + normal * ROUND_LAST));
            i = step(i);
        }
        out
    }

    /// The places a step from piece `a` into piece `b` queues, from `at` bound for `goal`
    /// (`Behavior.dll:0x10036a80`-`0x10037436` from a whole areal, `0x100377d6`-`0x100381ef` from
    /// a sub-areal), and where the walk then stands. Its waypoint on the edge between them
    /// ([`Graph::whole_crossing`], [`Graph::piece_crossing`]) is queued not itself but as two
    /// points, one moved across the edge into `a` by the first of [`CROSS_BACK`] that lies inside
    /// it and one into `b` by the first of [`CROSS_ON`] from a whole areal, [`CROSS_ON_PIECE`] from a
    /// sub-areal, that lies inside `b`, the second where the next step measures from. The first
    /// carries `a`'s areal, the second `b`'s, so the local path runs on the leg to each point inside
    /// one areal and not on the hop across the edge (`0x10038edc`). Before them, the corners of `a`
    /// where the way to the waypoint leaves it and meets a building's contour
    /// ([`Graph::round_whole`], [`Graph::round_piece`]).
    fn cross(
        &self,
        a: usize,
        b: usize,
        at: Vec3,
        goal: Vec3,
        corners: bool,
        random: &mut dyn FnMut() -> f32,
    ) -> Option<Vec<Place>> {
        let (areal_a, areal_b) = (self.pieces[a].areal, self.pieces[b].areal);
        let from = at.truncate();
        let carrying = |areal: usize, p: Vec3| Place { areal: Some(areal), ..Place::at(p) };
        let mut out = Vec::new();
        let (w, normal, back_inside, on, on_inside) = if self.broken[areal_a] {
            let (w, p, q) = self.piece_crossing(a, b, at, goal)?;
            let outline = &self.pieces[a].outline;
            // The corner the outline's edge under the waypoint starts at.
            let n = outline.len();
            let edge = (0..n).min_by(|&i, &j| {
                let d = |k: usize| {
                    let (s, t) = (outline[k], outline[(k + 1) % n]);
                    let u =
                        ((w.truncate() - s).dot(t - s) / (t - s).length_squared().max(1e-12)).clamp(0.0, 1.0);
                    (s + (t - s) * u).distance(w.truncate())
                };
                d(i).total_cmp(&d(j))
            });
            if corners {
                for corner in self.round_piece(a, from, w.truncate(), edge, random) {
                    out.push(carrying(areal_a, self.on_ground(corner, at.z)));
                }
            }
            (w, left(unit(q - p)), self.outline_of(a), CROSS_ON_PIECE, self.outline_of(b))
        } else {
            let (w, e) = self.whole_crossing(areal_a, areal_b, at, goal)?;
            let polygon = self.polygon(areal_a);
            let n = polygon.len();
            // The second crossing search (`0x10036f9e`-`0x10037082`): the way to the waypoint
            // across another edge of the areal.
            let leaves = (0..n)
                .filter(|&i| i != e)
                .any(|i| crossing(from, w.truncate(), polygon[i], polygon[(i + 1) % n]).is_some());
            if corners && leaves && self.meets_ring(from, w.truncate()) {
                for corner in self.round_whole(&polygon, from, e) {
                    out.push(carrying(areal_a, self.on_ground(corner, at.z)));
                }
            }
            let normal = left(unit(polygon[(e + 1) % n] - polygon[e]));
            (w, normal, polygon, CROSS_ON, self.polygon(areal_b))
        };
        let back = scan(w.truncate(), normal, CROSS_BACK, |p| inside(&back_inside, p));
        let on = scan(w.truncate(), -normal, on, |p| inside(&on_inside, p));
        out.push(carrying(areal_a, self.on_ground(back, w.z)));
        out.push(carrying(areal_b, self.on_ground(on, w.z)));
        Some(out)
    }

    /// The places along `nodes` from `from` to `goal`: what each step queues ([`Graph::cross`]), a
    /// vertex's own place, and the goal. The first node gives none of its own, whatever it is
    /// (`Behavior.dll:0x100369b3`, the walk from the second), so a unit planned again part way
    /// along a way goes on from where it stands. A step from the areals onto an exit passes its
    /// approach first ([`Way::approach`]), and the walk comes to rest at both
    /// (`0x10038570`, the one record queued twice); one off an exit passes the exit's own point
    /// once more, as a place on the ground (`0x100385c0`-`0x10038722`). The way to an exit's
    /// approach, and to a goal on a piece of a broken areal, goes round the piece's corners where
    /// it meets a building's contour ([`Graph::round_piece`], `0x10038511`, `0x10038d15`).
    ///
    /// With `corners` false it goes round none ([`Graph::route_by`]).
    ///
    /// Before each place on the ground the walk takes its local path there from the place before
    /// ([`Graph::local_points`]), a flyer's as a walker's: the generator takes no contour only
    /// with walker `+0x28` set (`0x10039156`), and a walk the search gives has it clear
    /// ([`Graph::route`]).
    fn walk(
        &self,
        nodes: &[Node],
        from: Vec3,
        goal: Place,
        ways: &[Way],
        corners: bool,
        random: &mut dyn FnMut() -> f32,
    ) -> Vec<Place> {
        let leg = |out: &mut Vec<Place>, at: &mut Vec3, to: Place| {
            out.extend(
                self.local_points(*at, &to).into_iter().map(|q| Place { local: true, ..Place::at(q) }),
            );
            out.push(to);
            *at = to.position;
        };
        let mut out = Vec::new();
        let mut at = from;
        let mut across = match nodes.first() {
            Some(&Node::Piece(a)) => Some(a),
            _ => None,
        };
        for pair in nodes.windows(2) {
            match (pair[0], pair[1]) {
                (Node::Piece(a), Node::Piece(b)) => {
                    let Some(places) = self.cross(a, b, at, goal.position, corners, random) else { continue };
                    for place in places {
                        leg(&mut out, &mut at, place);
                    }
                    across = Some(b);
                }
                (Node::Piece(p), Node::Vertex(w, v)) => {
                    let exit = ways[w].points[v];
                    let approach = ways[w].approach(v).unwrap_or(exit);
                    let areal = across.map(|p| self.pieces[p].areal);
                    if corners {
                        for corner in self.round_piece(p, at.truncate(), approach.truncate(), None, random) {
                            let place = Place { areal, ..Place::at(self.on_ground(corner, at.z)) };
                            leg(&mut out, &mut at, place);
                        }
                    }
                    leg(&mut out, &mut at, Place { rest: true, areal, ..Place::at(approach) });
                    out.push(Place { rest: true, ..Place::vertex(exit, (w, v)) });
                    at = exit;
                    across = None;
                }
                (Node::Vertex(..), Node::Vertex(w, v)) => {
                    at = ways[w].points[v];
                    out.push(Place::vertex(at, (w, v)));
                    across = None;
                }
                (Node::Vertex(w, v), Node::Piece(b)) => {
                    at = ways[w].points[v];
                    out.push(Place::at(at));
                    across = Some(b);
                }
            }
        }
        if let (Some(&Node::Piece(g)), None, true) = (nodes.last(), goal.on, corners) {
            let areal = Some(self.pieces[g].areal);
            for corner in self.round_piece(g, at.truncate(), goal.position.truncate(), None, random) {
                let place = Place { areal, ..Place::at(self.on_ground(corner, at.z)) };
                leg(&mut out, &mut at, place);
            }
        }
        leg(&mut out, &mut at, goal);
        out
    }

    /// A walker's local path from `at`, where its last leg ends, to place `to` on the ground
    /// (`Behavior.dll:0x10038e00`, [`crate::local::local_path`]): the points it walks before the
    /// place, each at the height of the ground under it.
    ///
    /// The generator runs only where the areal map finds `at` in the areal the place carries
    /// (slot `0xc0`, `0x1003d540`-`0x1003d63f`; `0x10038edc`-`0x10038ee8`): a place in another, or
    /// carrying none, is queued as it is. A step's two points lie either side of the edge it
    /// crosses, each carrying the areal it lies in ([`Graph::cross`]), so the generator runs on
    /// every leg inside one areal and on none across an edge. Its outline is the polygon of the
    /// sub-areal `at` lies in, with every hole of the areal for obstacles, or the whole areal's
    /// polygon with none: so on an unbroken areal, and at a start the areal map finds in no
    /// sub-areal of a broken one, its hole or its contour (`0x1003d647`-`0x1003d667`,
    /// `0x10038fae`-`0x100390a1`). Where it gives up after a hundred passes it takes back what it
    /// queued, and the place is queued straight (`0x1003a3c5`-`0x1003a3ef`).
    fn local_points(&self, at: Vec3, to: &Place) -> Vec<Vec3> {
        let p = at.truncate();
        let Some(areal) = to.areal.filter(|&a| self.areal_at(at.x, at.y) == Some(a)) else {
            return Vec::new();
        };
        let under = self.of_areal[areal].iter().copied().find(|&t| self.triangles[t].holds(p, 1e-3));
        let piece = under.map(|t| &self.pieces[self.piece_of[t]]);
        let whole: Vec<Vec2>;
        let (outline, obstacles): (&[Vec2], Vec<&[Vec2]>) = match piece {
            Some(piece) if self.broken[areal] && piece.outline.len() >= 3 => {
                (&piece.outline, self.obstacles_of[areal].iter().map(|&h| &self.contours[h][..]).collect())
            }
            _ => {
                whole = self.polygon(areal);
                (&whole, Vec::new())
            }
        };
        let points =
            crate::local::local_path(p, to.position.truncate(), outline, &obstacles).unwrap_or_default();
        let span = to.position - at;
        points
            .into_iter()
            .map(|q| {
                let z = self.triangle_at(q).map_or_else(
                    || at.z + span.z * ((q - p).length() / span.truncate().length().max(1e-6)).min(1.0),
                    |t| self.triangles[t].height(q),
                );
                q.extend(z)
            })
            .collect()
    }

    /// Where a walker on an areal no link leaves goes (`Behavior.dll:0x1003e2dc`): the first of
    /// 50 random points in a square about it, of half-width 30 and 3 more each round while under
    /// 500, that lies on a walkable areal; none past that ("Warbot is absolutely in
    /// non-walkable"). An `animal`, a unit whose slot 14 answers `0x20000000`, doubles the
    /// square's half-width before every try (`0x1003e30b`-`0x1003e318`).
    pub fn escape(&self, from: Vec3, animal: bool, random: &mut dyn FnMut() -> f32) -> Option<Vec3> {
        let mut reach = ESCAPE_REACH;
        loop {
            for _ in 0..ESCAPE_TRIES {
                if animal {
                    reach *= 2.0;
                }
                let (u, v) = (random(), random());
                let p = Vec2::new(from.x + (u - 0.5) * reach * 2.0, from.y + (v - 0.5) * reach * 2.0);
                if self.usable(p.x, p.y) {
                    let z = self.triangle_at(p).map_or(from.z, |t| self.triangles[t].height(p));
                    return Some(p.extend(z));
                }
            }
            reach += ESCAPE_GROWTH;
            if reach >= ESCAPE_LIMIT {
                return None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parkan_formats::arealmap::{Areal, NO_NEIGHBOUR};

    /// A map of `across` × `down` squares of side 10, areal `x * down + y` at column x, row y,
    /// walkable unless `blocked` names it; the grid is one cell a square.
    fn squares(across: usize, down: usize, blocked: &[usize]) -> ArealMap {
        let index = |x: i64, y: i64| {
            if x >= 0 && y >= 0 && (x as usize) < across && (y as usize) < down {
                (x as usize * down + y as usize) as i32
            } else {
                NO_NEIGHBOUR
            }
        };
        let mut areals = Vec::new();
        for x in 0..across as i64 {
            for y in 0..down as i64 {
                let (x0, y0) = (x as f32 * 10.0, y as f32 * 10.0);
                // Counter-clockwise from the bottom left; edge k runs from corner k to k + 1.
                let vertices = vec![
                    [x0, y0, 0.0],
                    [x0 + 10.0, y0, 0.0],
                    [x0 + 10.0, y0 + 10.0, 0.0],
                    [x0, y0 + 10.0, 0.0],
                ];
                let near = [index(x, y - 1), index(x + 1, y), index(x, y + 1), index(x - 1, y)];
                let twin = [2, 3, 0, 1];
                let edges = (0..4)
                    .map(|k| if near[k] < 0 { (NO_NEIGHBOUR, NO_NEIGHBOUR) } else { (near[k], twin[k]) })
                    .collect();
                let i = (x as usize) * down + y as usize;
                let flags = [u32::from(!blocked.contains(&i)), 0, 4, 0];
                areals.push(Areal { centre: [x0 + 5.0, y0 + 5.0], area: 100.0, vertices, edges, flags });
            }
        }
        let cells = (0..across * down).map(|i| vec![i as u16]).collect();
        ArealMap { areals, cells_across: across, cells_down: down, cells }
    }

    /// A random source that always gives `u`.
    fn fixed(u: f32) -> impl FnMut() -> f32 {
        move || u
    }

    /// Where the places of a walk stand.
    fn points(places: Vec<Place>) -> Vec<Vec3> {
        places.into_iter().map(|p| p.position).collect()
    }

    /// Whether every leg from `from` through `legs` keeps off the squares in `blocked`.
    fn keeps_off(map: &ArealMap, from: Vec3, legs: &[Vec3], blocked: &[usize]) -> bool {
        let mut a = from;
        legs.iter().all(|&b| {
            let clear = (0..=100).all(|s| {
                let p = a.lerp(b, s as f32 / 100.0);
                let (x, y) = ((p.x / 10.0) as usize, (p.y / 10.0) as usize);
                !blocked.contains(&(x * map.cells_down + y))
            });
            a = b;
            clear
        })
    }

    #[test]
    #[ignore = "needs the game install"]
    fn every_maps_areals_are_cut_into_triangles_that_tile_them_and_meet_across_their_edges() {
        use parkan_formats::{arealmap, gamedir};
        let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let maps = gamedir::resolve(&game, "DATA/MAPS").unwrap();
        let mut dirs: Vec<_> = std::fs::read_dir(maps).unwrap().map(|e| e.unwrap().path()).collect();
        dirs.sort();
        let mut count = 0;
        for dir in dirs {
            let Some(land) = gamedir::resolve(&dir, "Land.map") else { continue };
            let graph = Graph::new(arealmap::load(&land).unwrap());
            count += 1;
            for (a, areal) in graph.map.areals.iter().enumerate() {
                let n = areal.vertices.len();
                let polygon: f64 = (0..n)
                    .map(|i| {
                        let (p, q) = (areal.vertices[i], areal.vertices[(i + 1) % n]);
                        f64::from(p[0]) * f64::from(q[1]) - f64::from(q[0]) * f64::from(p[1])
                    })
                    .sum::<f64>()
                    / 2.0;
                let cut: f64 = graph.of_areal[a]
                    .iter()
                    .map(|&t| {
                        let [p, q, r] = graph.triangles[t].corners.map(|c| c.truncate().as_dvec2());
                        (q - p).perp_dot(r - p) / 2.0
                    })
                    .sum();
                assert_eq!(graph.of_areal[a].len(), n - 2, "{dir:?} areal {a}");
                assert!(
                    (cut - polygon).abs() <= 1e-3 * polygon.abs().max(1.0),
                    "{dir:?} areal {a}: {cut} of {polygon}"
                );
                // Each edge with an areal across it has a triangle across it.
                let across = areal.edges.iter().filter(|e| e.0 >= 0).count();
                let met = graph.of_areal[a]
                    .iter()
                    .flat_map(|&t| {
                        graph.triangles[t].across.map(|u| u.filter(|&u| graph.triangles[u].areal != a))
                    })
                    .flatten()
                    .count();
                assert_eq!(met, across, "{dir:?} areal {a}");
            }
            for (t, tri) in graph.triangles.iter().enumerate() {
                for u in tri.across.iter().flatten() {
                    assert!(graph.triangles[*u].across.contains(&Some(t)), "{dir:?} triangle {t}");
                }
            }
        }
        assert_eq!(count, 33);
    }

    #[test]
    #[ignore = "needs the game install"]
    fn every_areal_whose_record_centre_lies_outside_it_is_measured_from_a_point_drawn_inside() {
        // The map's load draws a centre for an areal whose record's lies outside its outline,
        // areal by areal from `rand()` at 1 (`ArealMap.dll:0x1001e30a`-`0x1001e44b`): on the 33
        // maps 1029 of 34,662 records, 274 of them walkable; 18 slivers, 4 of them walkable, take
        // none of the 300 draws and keep the record's, and every other finds a point inside.
        use parkan_formats::{arealmap, gamedir};
        let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let maps = gamedir::resolve(&game, "DATA/MAPS").unwrap();
        let mut dirs: Vec<_> = std::fs::read_dir(maps).unwrap().map(|e| e.unwrap().path()).collect();
        dirs.sort();
        let (mut count, mut areals, mut outside, mut walkable, mut kept, mut kept_walkable) =
            (0, 0, 0, 0, 0, 0);
        for dir in dirs {
            let Some(land) = gamedir::resolve(&dir, "Land.map") else { continue };
            let graph = Graph::new(arealmap::load(&land).unwrap());
            count += 1;
            for (a, areal) in graph.map.areals.iter().enumerate() {
                areals += 1;
                let outline: Vec<Vec2> = areal.vertices.iter().map(|v| Vec2::new(v[0], v[1])).collect();
                let record = Vec2::from(areal.centre);
                if inside(&outline, record) {
                    assert_eq!(graph.centres[a], record, "{dir:?} areal {a}");
                    continue;
                }
                outside += 1;
                walkable += usize::from(areal.usable());
                if graph.centres[a] == record {
                    kept += 1;
                    kept_walkable += usize::from(areal.usable());
                } else {
                    assert!(inside(&outline, graph.centres[a]), "{dir:?} areal {a}: {}", graph.centres[a]);
                }
            }
        }
        assert_eq!((count, areals, outside, walkable, kept, kept_walkable), (33, 34662, 1029, 274, 18, 4));
    }

    #[test]
    fn a_polygon_with_a_notch_is_cut_into_its_vertex_count_less_two_triangles() {
        let l: Vec<DVec2> = [[0.0, 0.0], [10.0, 0.0], [10.0, 5.0], [5.0, 5.0], [5.0, 10.0], [0.0, 10.0]]
            .map(|[x, y]| DVec2::new(x, y))
            .to_vec();
        let triangles = triangulate(&l);
        assert_eq!(triangles.len(), 4);
        let area: f64 = triangles.iter().map(|&[a, b, c]| (l[b] - l[a]).perp_dot(l[c] - l[a]) / 2.0).sum();
        assert!((area - 75.0).abs() < 1e-9, "they tile it: {area}");
        assert!(triangles.iter().all(|&[a, b, c]| (l[b] - l[a]).perp_dot(l[c] - l[a]) > 0.0));
        // A collinear corner is kept, so each areal edge stays one triangle's edge.
        let flat: Vec<DVec2> = [[0.0, 0.0], [5.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]
            .map(|[x, y]| DVec2::new(x, y))
            .to_vec();
        let triangles = triangulate(&flat);
        assert_eq!(triangles.len(), 3);
        assert!(triangles.iter().all(|&[a, b, c]| (flat[b] - flat[a]).perp_dot(flat[c] - flat[a]) > 0.0));
    }

    #[test]
    fn a_step_queues_a_point_either_side_of_its_waypoint_and_none_on_the_edge() {
        // Along a row the line from where the walk stands to the goal crosses each edge, and the
        // step moves that crossing 0.2 back into the areal it leaves and 0.5 on into the next
        // (`Behavior.dll:0x100370b0`-`0x10037433`), each carrying its own areal; the next step
        // measures from the second.
        let graph = Graph::new(squares(5, 1, &[]));
        let (from, goal) = (Vec3::new(5.0, 2.0, 0.0), Vec3::new(45.0, 8.0, 7.0));
        let places = graph.route(from, goal, &[], None, 2, &mut fixed(0.0)).unwrap();
        assert_eq!(places.len(), 9, "{places:?}");
        assert_eq!(places[8].position, goal);
        let mut at = from;
        for k in 0..4 {
            let (back, on) = (&places[2 * k], &places[2 * k + 1]);
            let x = 10.0 * (k + 1) as f32;
            let y = at.y + (goal.y - at.y) * (x - at.x) / (goal.x - at.x);
            assert!(back.position.truncate().distance(Vec2::new(x - 0.2, y)) < 1e-3, "{k}: {places:?}");
            assert!(on.position.truncate().distance(Vec2::new(x + 0.5, y)) < 1e-3, "{k}: {places:?}");
            assert_eq!((back.areal, on.areal), (Some(k), Some(k + 1)));
            at = on.position;
        }
        // On a grid the search takes a staircase, and an edge the line misses is crossed 3 from
        // the end nearer the way on: each pair stands 0.7 apart across an edge, the waypoint 0.2
        // from the first.
        let graph = Graph::new(squares(5, 5, &[]));
        let (from, goal) = (Vec3::new(5.0, 5.0, 0.0), Vec3::new(45.0, 35.0, 7.0));
        let legs = graph.route(from, goal, &[], None, 2, &mut fixed(0.0)).map(points).unwrap();
        assert_eq!(legs.last(), Some(&goal));
        let waypoints: Vec<Vec3> = legs[..legs.len() - 1]
            .chunks(2)
            .map(|pair| {
                assert!((pair[1].distance(pair[0]) - 0.7).abs() < 1e-3, "{pair:?}");
                pair[0] + (pair[1] - pair[0]) * (0.2 / 0.7)
            })
            .collect();
        let on_edge = |p: &Vec3| (p.x / 10.0).fract().abs() < 1e-3 || (p.y / 10.0).fract().abs() < 1e-3;
        assert!(waypoints.iter().all(on_edge), "{waypoints:?}");
        let inset = |p: &Vec3| {
            [p.x % 10.0, p.y % 10.0].iter().any(|&r| (r - 3.0).abs() < 1e-3 || (r - 7.0).abs() < 1e-3)
        };
        assert!(waypoints.iter().any(inset), "{waypoints:?}");
    }

    #[test]
    fn a_way_that_leaves_a_whole_areal_across_a_building_goes_round_its_corners_the_two_edge_way() {
        // An L of ground wrapped round a square that is not, a building's contour in the square,
        // and a square of ground above the L's top arm. From the lower arm to the square above,
        // the line to the goal crosses the top edge at (8.1, 20), and the way there leaves the L
        // across the notch and meets the building (`Behavior.dll:0x10036f9e`-`0x1003706d`,
        // `0x100418c0`): the step walks the L's corners from the one nearest the unit, (20, 0).
        // On round, to the top edge, is 40 m; the other way the loop measures the edge behind
        // that corner and the edge behind the top edge's own corner alone, 20 and 10
        // (`0x10037541`-`0x100375aa`), and so goes back round, by (20, 0), (0, 0) and (0, 20),
        // each 1 m in along the normal of the chord between its neighbours.
        let outside = (NO_NEIGHBOUR, NO_NEIGHBOUR);
        let square = |lo: [f32; 2], hi: [f32; 2]| {
            [[lo[0], lo[1]], [hi[0], lo[1]], [hi[0], hi[1]], [lo[0], hi[1]]]
                .map(|[x, y]| [x, y, 0.0])
                .to_vec()
        };
        let l = Areal {
            centre: [5.0, 5.0],
            area: 300.0,
            vertices: [[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.0, 10.0], [10.0, 20.0], [0.0, 20.0]]
                .map(|[x, y]| [x, y, 0.0])
                .to_vec(),
            edges: vec![outside, outside, (1, 0), (1, 3), (2, 0), outside],
            flags: [1, 0, 4, 0],
        };
        let notch = Areal {
            centre: [15.0, 15.0],
            area: 100.0,
            vertices: square([10.0, 10.0], [20.0, 20.0]),
            edges: vec![(0, 2), outside, outside, (0, 3)],
            flags: [0, 0, 4, 0],
        };
        let above = Areal {
            centre: [5.0, 25.0],
            area: 100.0,
            vertices: square([0.0, 20.0], [10.0, 30.0]),
            edges: vec![(0, 4), outside, outside, outside],
            flags: [1, 0, 4, 0],
        };
        let map = ArealMap {
            areals: vec![l, notch, above],
            cells_across: 1,
            cells_down: 1,
            cells: vec![vec![0, 1, 2]],
        };
        let mut graph = Graph::new(map);
        let (from, goal) = (Vec3::new(18.0, 4.0, 0.0), Vec3::new(5.0, 25.0, 0.0));
        let w = Vec2::new(18.0 - 13.0 * 16.0 / 21.0, 20.0);
        let near = |a: Vec3, b: Vec2| a.truncate().distance(b) < 1e-3;
        // With no building the step queues its two points, and the local path takes the leg to the
        // first round the notch's corner (10, 10), pushed into the L.
        let legs = graph.route(from, goal, &[], None, 2, &mut fixed(0.0)).map(points).unwrap();
        assert_eq!(legs.len(), 4, "{legs:?}");
        assert!(near(legs[0], Vec2::new(9.0, 9.0)), "{legs:?}");
        assert!(near(legs[1], w - Vec2::new(0.0, 0.2)) && near(legs[2], w + Vec2::new(0.0, 0.5)), "{legs:?}");
        // With one, the L's corners first.
        graph.set_rings(vec![rectangle([12.0, 12.0], [18.0, 18.0])]);
        let legs = graph.route(from, goal, &[], None, 2, &mut fixed(0.0)).map(points).unwrap();
        let (a, b) = (1.0 / 5f32.sqrt(), 2.0 / 5f32.sqrt());
        let round = [Vec2::new(20.0 - a, b), Vec2::new(0.5f32.sqrt(), 0.5f32.sqrt()), Vec2::new(b, 20.0 - a)];
        assert_eq!(legs.len(), 6, "{legs:?}");
        for (k, corner) in round.iter().enumerate() {
            assert!(near(legs[k], *corner), "{k}: {legs:?}");
        }
        assert!(near(legs[3], w - Vec2::new(0.0, 0.2)) && near(legs[4], w + Vec2::new(0.0, 0.5)), "{legs:?}");
        assert_eq!(legs[5], goal);
    }

    #[test]
    fn a_way_out_of_a_piece_that_meets_a_building_goes_round_the_pieces_corners_pushed_deepest_in() {
        // A building's contour [13, 17] × [5, 15] bites into the top of the middle square of a row
        // of three: the square is left a U. From the left square to the right one, the way from
        // the step into the U to its waypoint on the far edge, (20, 7), meets the building, so the
        // walk goes round the U's corners from the one nearest it, (10, 10), the shorter way to the
        // edge, 30 m by (10, 0) against 40 by the bite (`Behavior.dll:0x10041a00`). Each is pushed
        // in along the normal of the chord between its neighbours by the last of −3, −2.79, ... 5.82
        // that leaves it inside the U: (10, 10) by 3.09, the next lying in the bite, and (10, 0) by
        // 5.82. A step out of a sub-areal moves its second point from 0.2 on, not 0.5
        // (`0x10038065`).
        let mut graph = Graph::new(squares(3, 1, &[]));
        let ring = rectangle([13.0, 5.0], [17.0, 15.0]);
        graph.carve(std::slice::from_ref(&ring));
        let (from, goal) = (Vec3::new(5.0, 7.0, 0.0), Vec3::new(25.0, 7.0, 0.0));
        let without = graph.route(from, goal, &[], None, 2, &mut fixed(0.0)).map(points).unwrap();
        graph.set_rings(vec![ring.clone()]);
        let with = graph.route(from, goal, &[], None, 2, &mut fixed(0.0)).map(points).unwrap();
        let at = |legs: &[Vec3], p: Vec2| legs.iter().position(|q| q.truncate().distance(p) < 2e-3);
        let first = Vec2::new(10.0, 10.0) + Vec2::new(10.0, -3.0) / 109f32.sqrt() * 3.09;
        let second = Vec2::new(10.0, 0.0) + Vec2::new(1.0, 1.0) * 0.5f32.sqrt() * 5.82;
        let order: Vec<Option<usize>> =
            [Vec2::new(10.5, 7.0), first, second, Vec2::new(19.8, 7.0), Vec2::new(20.2, 7.0)]
                .map(|p| at(&with, p))
                .to_vec();
        assert!(order.iter().all(Option::is_some), "{order:?}: {with:?}");
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}: {with:?}");
        assert!(at(&without, first).is_none() && at(&without, second).is_none(), "{without:?}");
        assert_eq!(with.last(), Some(&goal));
    }

    #[test]
    fn a_walker_is_refused_a_goal_it_may_not_be_sent_to_and_one_it_cannot_reach() {
        let wall = [10, 11, 12, 13, 14];
        let graph = Graph::new(squares(5, 5, &wall));
        let from = Vec3::new(5.0, 25.0, 0.0);
        let route = |goal: Vec3| graph.route(from, goal, &[], None, 2, &mut fixed(0.5));
        assert_eq!(route(Vec3::new(25.0, 25.0, 0.0)), Err(Refusal::Goal), "on the wall");
        assert_eq!(route(Vec3::new(75.0, 25.0, 0.0)), Err(Refusal::Goal), "off the map");
        assert_eq!(route(Vec3::new(45.0, 25.0, 0.0)), Err(Refusal::NoWay), "beyond the wall");
        let on_wall = graph.route(Vec3::new(25.0, 5.0, 0.0), from, &[], None, 2, &mut fixed(0.5));
        assert_eq!(on_wall, Err(Refusal::Stranded));
    }

    #[test]
    fn a_walk_goes_round_an_areal_it_may_not_be_sent_to_three_along_the_edges_it_misses() {
        // A wall down the middle column, x 20 to 30, with a gap in its top row.
        let wall = [10, 11, 12, 13];
        let map = squares(5, 5, &wall);
        let graph = Graph::new(map.clone());
        let (from, goal) = (Vec3::new(5.0, 5.0, 0.0), Vec3::new(45.0, 5.0, 0.0));
        let legs = graph.route(from, goal, &[], None, 2, &mut fixed(0.0)).map(points).expect("a way round");
        assert_eq!(legs.last(), Some(&goal));
        assert!(keeps_off(&map, from, &legs, &wall), "{legs:?}");
        // Into the gap and out of it over the edges x = 20 and x = 30 of its row, 3 above the
        // wall's ends, since the line to the goal crosses neither: each waypoint queued as a point
        // 0.2 back from the edge and one 0.5 on.
        for x in [20.0, 30.0] {
            let pair = [Vec3::new(x - 0.2, 43.0, 0.0), Vec3::new(x + 0.5, 43.0, 0.0)];
            assert!(legs.windows(2).any(|w| w == pair), "{x}: {legs:?}");
        }
    }

    #[test]
    fn a_leg_that_would_leave_its_areal_turns_at_the_corner_pushed_in_by_its_two_edges_normals() {
        // An L-shaped walkable areal wrapped round a square that is not: the straight leg from
        // one arm to the other cuts the square, and the local path turns at its corner (10, 10)
        // pushed into the L by the unit normals of its two edges (`Behavior.dll:0x100397b4`-
        // `0x1003986c`), whatever ground lies across them.
        let outside = (NO_NEIGHBOUR, NO_NEIGHBOUR);
        let l = Areal {
            centre: [5.0, 5.0],
            area: 300.0,
            vertices: [[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.0, 10.0], [10.0, 20.0], [0.0, 20.0]]
                .map(|[x, y]| [x, y, 0.0])
                .to_vec(),
            edges: vec![outside, outside, (1, 0), (1, 3), outside, outside],
            flags: [1, 0, 4, 0],
        };
        let corner = Areal {
            centre: [15.0, 15.0],
            area: 100.0,
            vertices: [[10.0, 10.0], [20.0, 10.0], [20.0, 20.0], [10.0, 20.0]]
                .map(|[x, y]| [x, y, 0.0])
                .to_vec(),
            edges: vec![(0, 2), outside, outside, (0, 3)],
            flags: [0, 0, 4, 0],
        };
        let map =
            ArealMap { areals: vec![l, corner], cells_across: 1, cells_down: 1, cells: vec![vec![0, 1]] };
        let graph = Graph::new(map);
        let (from, goal) = (Vec3::new(18.0, 2.0, 0.0), Vec3::new(2.0, 18.0, 0.0));
        let legs = graph.route(from, goal, &[], None, 2, &mut fixed(0.0)).map(points).unwrap();
        assert_eq!(legs.last(), Some(&goal));
        let mut at = from;
        for &p in &legs {
            for s in 0..=100 {
                let q = at.lerp(p, s as f32 / 100.0);
                assert!(!(q.x > 10.0 && q.y > 10.0), "{q} is in the square: {legs:?}");
            }
            at = p;
        }
        assert_eq!(legs, [Vec3::new(9.0, 9.0, 0.0), goal]);
    }

    #[test]
    fn a_hall_way_joins_the_areals_under_its_exits_and_its_halves_join_within_fifty() {
        let wall = [10, 11, 12, 13, 14];
        let map = squares(5, 5, &wall);
        let graph = Graph::new(map.clone());
        // Two halves of a deck over the wall, each an exit on the ground and a joining end.
        let half = |exit: Vec3, end: Vec3| Way {
            points: vec![exit, end],
            flags: vec![VERTEX_ANY_SIZE | VERTEX_EXIT, VERTEX_ANY_SIZE | VERTEX_JOIN],
            links: vec![(0, 1)],
            first: Vec::new(),
            closed: Vec::new(),
            size: 2,
        };
        let ways = [
            half(Vec3::new(15.0, 25.0, 0.0), Vec3::new(24.0, 25.0, 5.0)),
            half(Vec3::new(35.0, 25.0, 0.0), Vec3::new(26.0, 25.0, 5.0)),
        ];
        let (from, goal) = (Vec3::new(5.0, 5.0, 0.0), Vec3::new(45.0, 5.0, 0.0));
        let legs =
            graph.route(from, goal, &ways, None, 2, &mut fixed(0.0)).map(points).expect("over the deck");
        let on = |p: Vec3| legs.iter().position(|&q| q == p).unwrap_or(usize::MAX);
        let order =
            [on(ways[0].points[0]), on(ways[0].points[1]), on(ways[1].points[1]), on(ways[1].points[0])];
        assert!(order.windows(2).all(|w| w[0] < w[1]) && order[3] < legs.len(), "along the deck: {legs:?}");
        assert!(keeps_off(&map, from, &legs[..=order[0]], &wall));
        assert!(keeps_off(&map, ways[1].points[0], &legs[order[3] + 1..], &wall));
        // Halves 50 apart do not join.
        let apart = [ways[0].clone(), half(Vec3::new(35.0, 25.0, 0.0), Vec3::new(74.0, 25.0, 5.0))];
        assert_eq!(graph.route(from, goal, &apart, None, 2, &mut fixed(0.0)), Err(Refusal::NoWay));
        // The search's first node gives no point (`Behavior.dll:0x100369b3`), so a unit on the deck
        // walks on to the next vertex whichever side of the one it counts itself at it stands,
        // and never back to that one; a goal over the deck is refused, the wall being under it.
        for x in [25.5, 27.0] {
            let from = Vec3::new(x, 25.0, 5.0);
            let aboard = graph.route(from, goal, &ways, Some((1, 1)), 2, &mut fixed(0.0));
            assert_eq!(aboard.map(|l| l[0]), Ok(Place::vertex(ways[1].points[0], (1, 0))), "on from {x}");
        }
        let onto = graph.route(from, Vec3::new(25.0, 25.0, 5.0), &ways, None, 2, &mut fixed(0.0));
        assert_eq!(onto, Err(Refusal::Goal));
    }

    #[test]
    fn a_walk_onto_an_exit_passes_three_out_along_its_first_link_and_a_walk_off_one_its_own_point() {
        // A way with its exit at (25, 15, 0) and the building's inside to the north, one link to a
        // vertex 10 on and a second to one east of the exit; the wall of squares 11 to 13 under it.
        let graph = Graph::new(squares(5, 5, &[]));
        let way = Way {
            points: vec![Vec3::new(25.0, 15.0, 0.0), Vec3::new(25.0, 25.0, 0.0), Vec3::new(35.0, 15.0, 0.0)],
            flags: vec![VERTEX_ANY_SIZE | VERTEX_EXIT, VERTEX_ANY_SIZE, VERTEX_ANY_SIZE],
            links: vec![(0, 1), (0, 2)],
            first: vec![Some(1), Some(0), Some(0)],
            closed: Vec::new(),
            size: 2,
        };
        assert_eq!(way.approach(0), Some(Vec3::new(25.0, 12.0, 0.0)), "beyond the exit from its first link");
        // A link the unit may not cross still names the way out: the vertex's list holds them all.
        let shut = Way { links: vec![(0, 2)], ..way.clone() };
        assert_eq!(shut.approach(0), Some(Vec3::new(25.0, 12.0, 0.0)));
        // With no list, its first link it may cross.
        assert_eq!(Way { first: Vec::new(), ..way.clone() }.approach(0), Some(Vec3::new(25.0, 12.0, 0.0)));

        let ways = [way];
        let from = Vec3::new(25.0, 5.0, 0.0);
        let legs =
            graph.route_into(from, 0, 1, &ways, None, 2, &mut fixed(0.0)).map(points).expect("a way in");
        assert_eq!(
            legs[legs.len() - 4..],
            [Vec3::new(25.0, 12.0, 0.0), ways[0].points[0], ways[0].points[1], ways[0].points[1]],
            "the approach, the exit, the vertex inside and the goal on it: {legs:?}"
        );
        // From the vertex inside, out by the exit's own point, with no approach.
        let out = graph
            .route(ways[0].points[1], Vec3::new(5.0, 5.0, 0.0), &ways, Some((0, 1)), 2, &mut fixed(0.0))
            .map(points)
            .expect("a way out");
        assert_eq!(out[0], ways[0].points[0], "{out:?}");
        assert!(!out.contains(&Vec3::new(25.0, 12.0, 0.0)), "{out:?}");
    }

    #[test]
    fn the_exit_a_way_in_takes_is_the_searchs_over_the_areals_and_the_hall_way_together() {
        // Two exits: one at the unit's feet, two links of hall way from the vertex, and one
        // farther off across the areals, a step from it. The hall way's 3 × length + 5 decides
        // (`ArealMap.dll:0x1000a1dd`) where the plain distance would not.
        let graph = Graph::new(squares(5, 5, &[]));
        let (a, b) = (VERTEX_ANY_SIZE | VERTEX_EXIT, VERTEX_ANY_SIZE);
        let way = Way {
            points: vec![
                Vec3::new(5.0, 5.0, 0.0),
                Vec3::new(15.0, 15.0, 0.0),
                Vec3::new(25.0, 25.0, 0.0),
                Vec3::new(25.0, 28.0, 0.0),
            ],
            flags: vec![a, b, b, a],
            links: vec![(0, 1), (1, 2), (3, 2)],
            first: Vec::new(),
            closed: Vec::new(),
            size: 2,
        };
        // Straight, by the near exit it is 2 + 28.3 = 30.3 and by the far one 32.5 + 3 = 35.5.
        let from = Vec3::new(5.0, 7.0, 0.0);
        let legs = graph
            .route_into(from, 0, 2, std::slice::from_ref(&way), None, 2, &mut fixed(0.0))
            .map(points)
            .unwrap();
        assert!(legs.contains(&way.points[3]) && !legs.contains(&way.points[0]), "{legs:?}");
        // A unit too big for the vertex's gate finds no way in at all.
        let gated = Way { flags: vec![a, b, 0, a], ..way };
        assert_eq!(graph.route_into(from, 0, 2, &[gated], None, 3, &mut fixed(0.0)), Err(Refusal::NoWay));
    }

    #[test]
    fn a_hall_way_vertex_gates_the_unit_by_size() {
        let wall = [10, 11, 12, 13, 14];
        let map = squares(5, 5, &wall);
        let graph = Graph::new(map);
        // A deck over the wall: an exit each side and a middle vertex whose flags decide.
        let deck = |middle: u32, size: u8| Way {
            points: vec![Vec3::new(15.0, 25.0, 0.0), Vec3::new(25.0, 25.0, 5.0), Vec3::new(35.0, 25.0, 0.0)],
            flags: vec![VERTEX_ANY_SIZE | VERTEX_EXIT, middle, VERTEX_ANY_SIZE | VERTEX_EXIT],
            links: vec![(0, 1), (1, 2)],
            first: Vec::new(),
            closed: Vec::new(),
            size,
        };
        let (from, goal) = (Vec3::new(5.0, 25.0, 0.0), Vec3::new(45.0, 25.0, 0.0));
        let over = |middle: u32, size: u8, unit: u8| {
            let ways = [deck(middle, size)];
            graph.route(from, goal, &ways, None, unit, &mut fixed(0.0)).is_ok()
        };
        // A vertex with neither flag passes only size class 2 or less -- the shipped pods' case.
        assert!(over(0, 4, 2));
        assert!(over(0, 4, 1));
        assert!(!over(0, 4, 3));
        assert!(!over(0, 4, 4));
        // 0x10000000, a ground-level place, passes anything.
        assert!(over(VERTEX_ANY_SIZE, 2, 4));
        // 0x20000000 passes a unit no bigger than the building.
        assert!(over(VERTEX_BUILDING_SIZE, 4, 4));
        assert!(over(VERTEX_BUILDING_SIZE, 4, 3));
        assert!(!over(VERTEX_BUILDING_SIZE, 3, 4));
        // And on a node that shows its damage it passes nobody, who may yet walk off it.
        let damaged = |k: usize| Way { closed: (0..3).map(|v| v == k).collect(), ..deck(VERTEX_ANY_SIZE, 4) };
        let way = |from: Vec3, on, k| graph.route(from, goal, &[damaged(k)], on, 1, &mut fixed(0.0));
        assert!(way(from, None, 3).is_ok());
        assert_eq!(way(from, None, 1), Err(Refusal::NoWay));
        assert!(way(Vec3::new(25.0, 25.0, 5.0), Some((0, 1)), 1).is_ok());
    }

    /// A rectangle's corners from `lo` to `hi`, counter-clockwise.
    fn rectangle(lo: [f32; 2], hi: [f32; 2]) -> Vec<Vec2> {
        vec![
            Vec2::new(lo[0], lo[1]),
            Vec2::new(hi[0], lo[1]),
            Vec2::new(hi[0], hi[1]),
            Vec2::new(lo[0], hi[1]),
        ]
    }

    /// Whether any leg from `from` through `legs` passes inside `rect` by more than `slack`.
    fn enters(from: Vec3, legs: &[Vec3], rect: &[Vec2], slack: f32) -> bool {
        let mut a = from;
        legs.iter().any(|&b| {
            let inside = (0..=200).any(|s| {
                let p = a.lerp(b, s as f32 / 200.0);
                p.x > rect[0].x + slack
                    && p.x < rect[2].x - slack
                    && p.y > rect[0].y + slack
                    && p.y < rect[2].y - slack
            });
            a = b;
            inside
        })
    }

    /// Every triangle turns counter-clockwise and meets the one across each edge on that edge,
    /// the other way round.
    fn sound(graph: &Graph) {
        for (t, tri) in graph.triangles.iter().enumerate() {
            assert!((tri.flat(1) - tri.flat(0)).perp_dot(tri.flat(2) - tri.flat(0)) > 0.0, "{t}: {tri:?}");
            for k in 0..3 {
                let Some(u) = tri.across[k] else { continue };
                let there = &graph.triangles[u];
                let back = (0..3).find(|&e| there.across[e] == Some(t));
                let Some(e) = back else { panic!("{u} does not answer {t}") };
                assert!(there.flat(e).distance(tri.flat(k + 1)) < 1e-3, "{t}/{k} and {u}/{e}");
                assert!(there.flat(e + 1).distance(tri.flat(k)) < 1e-3, "{t}/{k} and {u}/{e}");
            }
        }
    }

    /// The ground each areal's triangles cover.
    fn cover(graph: &Graph, a: usize) -> f32 {
        graph.of_areal[a]
            .iter()
            .map(|&t| {
                let tri = &graph.triangles[t];
                (tri.flat(1) - tri.flat(0)).perp_dot(tri.flat(2) - tri.flat(0)) / 2.0
            })
            .sum()
    }

    #[test]
    fn a_footprint_inside_an_areal_leaves_a_hole_its_walks_go_round() {
        let mut graph = Graph::new(squares(5, 5, &[]));
        let stone = rectangle([22.0, 22.0], [28.0, 28.0]);
        graph.carve(std::slice::from_ref(&stone));
        sound(&graph);
        assert!((cover(&graph, 12) - 64.0).abs() < 1e-3, "{}", cover(&graph, 12));
        assert!((cover(&graph, 11) - 100.0).abs() < 1e-3);
        // The areal is still one piece, a sub-areal measured from its own corners' mean.
        let pieces: Vec<_> = graph.pieces.iter().filter(|p| p.areal == 12).collect();
        assert_eq!(pieces.len(), 1);
        assert_eq!(pieces[0].centre, Vec3::new(25.0, 25.0, 0.0));
        assert!(graph.in_footprint(25.0, 25.0) && !graph.in_footprint(21.0, 25.0));
        assert!(graph.usable(25.0, 25.0), "the areal is still walkable");

        let (from, goal) = (Vec3::new(5.0, 25.0, 0.0), Vec3::new(45.0, 25.0, 0.0));
        let legs = graph.route(from, goal, &[], None, 2, &mut fixed(0.0)).map(points).unwrap();
        assert_eq!(legs.last(), Some(&goal));
        assert!(!enters(from, &legs, &stone, 1e-3), "{legs:?}");
        // Round the stone's corners, off them by the clearance or half the way past them.
        let corners =
            [Vec2::new(22.0, 22.0), Vec2::new(28.0, 22.0), Vec2::new(22.0, 28.0), Vec2::new(28.0, 28.0)];
        let off = |p: &Vec3| corners.iter().map(|c| p.truncate().distance(*c)).fold(f32::MAX, f32::min);
        assert!(legs.iter().filter(|p| off(p) < 2.0 + 1e-3).count() == 2, "{legs:?}");
        assert!(legs.iter().all(|p| off(p) > 1.0), "{legs:?}");
        // The local path makes for the corners the start sees past, each pushed out by its two
        // edges' normals: the two ways round are as long, so the second, back round the stone's
        // corners from the edge it enters by, over the top (`0x100395f9`-`0x10039649`).
        assert!(
            legs.contains(&Vec3::new(21.0, 29.0, 0.0)) && legs.contains(&Vec3::new(29.0, 29.0, 0.0)),
            "{legs:?}"
        );
        // The other way, the leg across the stone's areal starts from the step's point 0.5 inside
        // it, which the areal map finds there, and goes round as read.
        let legs = graph.route(goal, from, &[], None, 2, &mut fixed(0.0)).map(points).unwrap();
        assert!(!enters(goal, &legs, &stone, 1e-3), "{legs:?}");
    }

    #[test]
    fn an_areals_record_centre_outside_it_is_drawn_inside_as_the_map_loads() {
        // An L whose record puts its centre in its notch: the load draws points about it from the
        // module's `rand()` at 1, 41 and 18467, then 6334 and 26500, both outside, then 19169 and
        // 15724, inside the L's upper arm (`ArealMap.dll:0x1001e30a`-`0x1001e39d`). The square
        // beside it, whose centre is its own, draws nothing.
        let outside = (NO_NEIGHBOUR, NO_NEIGHBOUR);
        let l = Areal {
            centre: [15.0, 15.0],
            area: 300.0,
            vertices: [[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.0, 10.0], [10.0, 20.0], [0.0, 20.0]]
                .map(|[x, y]| [x, y, 0.0])
                .to_vec(),
            edges: vec![outside, outside, (1, 0), (1, 3), outside, outside],
            flags: [1, 0, 4, 0],
        };
        let corner = Areal {
            centre: [15.0, 15.0],
            area: 100.0,
            vertices: [[10.0, 10.0], [20.0, 10.0], [20.0, 20.0], [10.0, 20.0]]
                .map(|[x, y]| [x, y, 0.0])
                .to_vec(),
            edges: vec![(0, 2), outside, outside, (0, 3)],
            flags: [1, 0, 4, 0],
        };
        let map =
            ArealMap { areals: vec![l, corner], cells_across: 1, cells_down: 1, cells: vec![vec![0, 1]] };
        let graph = Graph::new(map);
        let drawn = Vec2::new(45.0 - 19169.0 / 32767.0 * 60.0, 45.0 - 15724.0 / 32767.0 * 60.0);
        assert!(graph.centres[0].distance(drawn) < 1e-4, "{} against {drawn}", graph.centres[0]);
        assert_eq!(graph.centres[1], Vec2::new(15.0, 15.0));
        let piece = graph.pieces.iter().find(|p| p.areal == 0).expect("the L");
        assert_eq!(piece.centre, graph.centres[0].extend(0.0));
        // The draws for an areal cut later go on from the sixth.
        assert_eq!(graph.draws, CentreDraws(0x3d6c_1037));
    }

    #[test]
    fn a_footprint_across_an_areals_edges_cuts_it_into_pieces_the_search_links_apart() {
        // Down the middle square of a 3 × 3 grid, from inside the square below to inside the one
        // above.
        let mut graph = Graph::new(squares(3, 3, &[]));
        let stone = rectangle([12.0, 5.0], [18.0, 25.0]);
        graph.carve(std::slice::from_ref(&stone));
        sound(&graph);
        let middle: Vec<_> = graph.pieces.iter().filter(|p| p.areal == 4).collect();
        assert_eq!(middle.len(), 2, "{middle:?}");
        let mut centres: Vec<Vec2> = middle.iter().map(|p| p.centre.truncate()).collect();
        centres.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert!(centres[0].distance(Vec2::new(11.0, 15.0)) < 1e-3, "{centres:?}");
        assert!(centres[1].distance(Vec2::new(19.0, 15.0)) < 1e-3, "{centres:?}");
        assert_eq!(graph.pieces.iter().filter(|p| p.areal == 3).count(), 1, "a notch only");
        assert!((cover(&graph, 3) - 70.0).abs() < 1e-3 && (cover(&graph, 4) - 40.0).abs() < 1e-3);

        let (from, goal) = (Vec3::new(5.0, 15.0, 0.0), Vec3::new(25.0, 15.0, 0.0));
        let legs = graph.route(from, goal, &[], None, 2, &mut fixed(0.0)).map(points).unwrap();
        assert_eq!(legs.last(), Some(&goal));
        assert!(!enters(from, &legs, &stone, 1e-3), "{legs:?}");

        // Right across the map it leaves no way past.
        let mut graph = Graph::new(squares(3, 1, &[]));
        graph.carve(&[rectangle([13.0, -5.0], [17.0, 15.0])]);
        sound(&graph);
        let route =
            graph.route(Vec3::new(5.0, 5.0, 0.0), Vec3::new(25.0, 5.0, 0.0), &[], None, 2, &mut fixed(0.0));
        assert_eq!(route, Err(Refusal::NoWay));
    }

    #[test]
    fn a_cut_areal_is_measured_from_the_mean_of_the_corners_its_outline_is_traced_by() {
        // A footprint takes the top right of the square [20, 30]²: what is left is an L of six
        // corners, two of them the crossings and one the footprint's own, whatever points its edges
        // were cut into the square's triangles at (`ArealMap.dll:0x1000fe00`).
        let mut graph = Graph::new(squares(5, 5, &[]));
        graph.carve(&[rectangle([24.0, 27.0], [35.0, 35.0])]);
        sound(&graph);
        let l: Vec<_> = graph.pieces.iter().filter(|p| p.areal == 12).collect();
        assert_eq!(l.len(), 1);
        let mean = Vec3::new(148.0 / 6.0, 154.0 / 6.0, 0.0);
        assert!(l[0].centre.distance(mean) < 1e-4, "{}", l[0].centre);
        // Neither the record's centre, (25, 25), nor the L's own centre of area.
        assert!(l[0].centre.truncate().distance(Vec2::new(25.0, 25.0)) > 0.5);
        assert!(l[0].centre.truncate().distance(Vec2::new(14.561 + 10.0, 14.232 + 10.0)) > 0.5);

        // A bite from the side leaves a C whose corners' mean, (25.5, 25), lies in the bite: the
        // centre is then the first point drawn in the 60 m square about it that lies inside,
        // the third pair the module's `rand()` gives from 1 (`0x100135f5`-`0x1001366e`).
        let mut graph = Graph::new(squares(5, 5, &[]));
        graph.carve(&[rectangle([22.0, 23.0], [35.0, 27.0])]);
        let c: Vec<_> = graph.pieces.iter().filter(|p| p.areal == 12).collect();
        assert_eq!(c.len(), 1);
        let drawn = Vec3::new(55.5 - 19169.0 / 32767.0 * 60.0, 55.0 - 15724.0 / 32767.0 * 60.0, 0.0);
        assert!(c[0].centre.distance(drawn) < 1e-3, "{} against {drawn}", c[0].centre);
    }

    #[test]
    fn footprints_that_meet_on_an_areal_are_one_hole_the_outer_contour_of_their_union() {
        // Two stones in the square [20, 30]², the second over the first's right edge: the areal
        // keeps one hole, traced from the first's corner (22, 22) forward, turning at each
        // crossing of their edges (`ArealMap.dll:0x10010b10`, "Divide").
        let (a, b) = (rectangle([22.0, 22.0], [26.0, 28.0]), rectangle([24.0, 24.0], [28.0, 27.0]));
        let union = [
            [22.0, 22.0],
            [26.0, 22.0],
            [26.0, 24.0],
            [28.0, 24.0],
            [28.0, 27.0],
            [26.0, 27.0],
            [26.0, 28.0],
            [22.0, 28.0],
        ]
        .map(|[x, y]| Vec2::new(x, y))
        .to_vec();
        assert_eq!(unite(&a, &b), Some(union.clone()));
        // One inside the other is that one; two apart are none.
        assert_eq!(unite(&a, &rectangle([23.0, 23.0], [25.0, 25.0])), Some(a.clone()));
        assert_eq!(unite(&a, &rectangle([40.0, 40.0], [41.0, 41.0])), None);
        let mut graph = Graph::new(squares(5, 5, &[]));
        graph.carve(&[a.clone(), b.clone(), rectangle([2.0, 2.0], [4.0, 4.0])]);
        sound(&graph);
        assert_eq!(
            graph.obstacles_of[12].iter().map(|&h| graph.contours[h].clone()).collect::<Vec<_>>(),
            [union]
        );
        assert_eq!(graph.obstacles_of[0].len(), 1);
        // An edge a footprint crosses in its middle holds two runs of sub-areal edge, which shuts
        // a whole areal across it (`ArealMap.dll:0x10023316`); and the footprint breaks the areal
        // on the near side too, so no whole areal is left to shut: areal 12's edge 3, x = 20,
        // against areal 7's edge 1.
        let mut cut = Graph::new(squares(5, 5, &[]));
        cut.carve(&[rectangle([18.0, 24.0], [22.0, 26.0])]);
        assert_eq!((cut.edge_runs(12, 3), cut.edge_runs(12, 0), cut.edge_runs(7, 1)), (2, 1, 2));
        assert!(cut.broken[7] && cut.broken[12]);
        // It lies wholly inside neither, so neither keeps it for a hole, an obstacle of the local
        // path: it is part of each one's outline (`ArealMap.dll:0x1001112d`-`0x10011177`). A walker
        // standing in it leaves by its corner moved 1.5 out, along (1, 1) here, and 5 along the
        // sum of the edges' outward normals from there (`0x10013190`, `Behavior.dll:0x1003e8c2`).
        assert!(cut.obstacles_of[7].is_empty() && cut.obstacles_of[12].is_empty());
        let out = cut.leave_hole(Vec3::new(21.5, 25.5, 0.0)).expect("a way out").truncate();
        let corner = Vec2::new(22.0, 26.0) + Vec2::splat(CONTOUR_REACH / 2f32.sqrt());
        assert!((out - corner - Vec2::splat(LEAVE_REACH)).length() < 1e-3, "{out}");
        // Two that meet, one of them across the edge, are no hole either.
        cut = Graph::new(squares(5, 5, &[]));
        cut.carve(&[rectangle([18.0, 24.0], [22.0, 26.0]), rectangle([21.0, 23.0], [25.0, 25.0])]);
        assert!(cut.obstacles_of[7].is_empty() && cut.obstacles_of[12].is_empty());
        // The local path goes round the one contour: from below the stones to above them along
        // x = 27, the line cuts the union and the walk makes for its corner (28, 24) pushed out,
        // where with the two apart it would push the second stone's corner (24, 24) into the first.
        let legs = graph
            .route(Vec3::new(27.0, 21.0, 0.0), Vec3::new(27.0, 29.0, 0.0), &[], None, 2, &mut fixed(0.0))
            .map(points)
            .unwrap();
        assert!(!enters(Vec3::new(27.0, 21.0, 0.0), &legs, &a, 1e-3), "{legs:?}");
        assert!(!enters(Vec3::new(27.0, 21.0, 0.0), &legs, &b, 1e-3), "{legs:?}");
    }

    #[test]
    fn a_goal_in_a_footprint_is_no_node_of_the_search_and_a_walker_in_one_walks_out_past_its_corner() {
        let mut graph = Graph::new(squares(5, 5, &[]));
        let stone = rectangle([22.0, 22.0], [28.0, 28.0]);
        // Two footprints that overlap cut as one.
        graph.carve(&[stone, rectangle([26.0, 21.0], [29.0, 24.0])]);
        sound(&graph);
        assert!((cover(&graph, 12) - (100.0 - 36.0 - 9.0 + 4.0)).abs() < 1e-3, "{}", cover(&graph, 12));

        // A place in a hole has no node, so the search fails and the walker has no way there
        // (`Behavior.dll:0x10043220`, `0x1002092e`).
        let from = Vec3::new(5.0, 25.0, 0.0);
        assert_eq!(
            graph.route(from, Vec3::new(23.0, 25.0, 0.0), &[], None, 2, &mut fixed(0.0)),
            Err(Refusal::NoWay)
        );

        // Nor can one set out from a hole: it walks out first, from the corner nearest it, 5 on
        // along the sum of the two edges' outward unit normals (`0x1003e9a2`-`0x1003ea92`).
        let inside = Vec3::new(23.0, 25.0, 0.0);
        assert_eq!(
            graph.route(inside, Vec3::new(5.0, 25.0, 0.0), &[], None, 2, &mut fixed(0.0)),
            Err(Refusal::Obstacle)
        );
        let out = graph.leave_hole(Vec3::new(23.0, 24.0, 0.0)).expect("a way out");
        assert!((out.truncate() - Vec2::new(17.0, 17.0)).length() < 1e-3, "{out}");
        assert_eq!(graph.leave_hole(Vec3::new(10.0, 10.0, 0.0)), None, "in no hole");
        assert!(graph.route(out, Vec3::new(5.0, 25.0, 0.0), &[], None, 2, &mut fixed(0.0)).is_ok());
    }

    #[test]
    fn a_stranded_walker_makes_for_the_first_walkable_point_of_its_square() {
        let wall = [10, 11, 12, 13, 14];
        let graph = Graph::new(squares(5, 5, &wall));
        let from = Vec3::new(25.0, 25.0, 0.0);
        // Its square's right edge is off the map and its middle on the wall, however far out.
        let mut draws = [1.0, 0.5, 0.5, 0.5].into_iter().cycle();
        assert_eq!(graph.escape(from, false, &mut || draws.next().unwrap()), None);
        // The first try lands off the map at x −5; the second 15 left, on walkable ground.
        let mut draws = [0.0, 0.5, 0.25, 0.5].into_iter();
        assert_eq!(
            graph.escape(from, false, &mut || draws.next().unwrap()),
            Some(Vec3::new(10.0, 25.0, 0.0))
        );
        // An animal's square doubles before every try, from 60, so the draw that lands a walker
        // on the ground lands it off the map every time.
        let mut draws = [0.25, 0.5].into_iter().cycle();
        assert_eq!(
            graph.escape(from, false, &mut || draws.next().unwrap()),
            Some(Vec3::new(10.0, 25.0, 0.0))
        );
        assert_eq!(graph.escape(from, true, &mut || draws.next().unwrap()), None);
    }
}
