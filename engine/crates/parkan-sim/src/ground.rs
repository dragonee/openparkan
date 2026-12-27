//! The ground under a machine: `docs/24-motion.md`, "Finding the ground".
//!
//! The faces a unit stands on are level 0 of the map's `Land.msh`, less the water
//! surface, which is a class of its own; under a lake the ground is the bed. The
//! search takes a face only while its normal z is above cos 80°.

use glam::{Vec2, Vec3};
use parkan_formats::landmesh::{FLAGS_LIQUID_BED_BIT, LandMesh};
use serde::{Deserialize, Serialize};

use crate::insertion::{FaceId, Overlay};
use crate::solid::{NO_LINK, Solid};

/// The landscape face flags bit its face source turns into class 2 (`Terrain.dll:0x1002030c`).
pub const LANDSCAPE_CLASS_2: u16 = 0x8000;

/// cos 80°: a steeper face is never ground (`Control.dll:0x1001a6fd`).
pub const WALKABLE_NORMAL_Z: f32 = 0.173648;
/// The body sphere's radius is held to this unless it is at least `LARGE_BODY`
/// (`0x1001a48e`).
pub const BODY_RADIUS_HOLD: f32 = 7.5;
pub const LARGE_BODY: f32 = 20.0;
/// The walk from a held face looks at this many faces and gives up at the next
/// (`Terrain.dll:0x10026519`, which fails as its count reaches 25).
pub const WALK_FACES: usize = 24;

/// The body sphere's radius as the ground contact uses it.
pub fn contact_radius(sphere_radius: f32) -> f32 {
    if sphere_radius < LARGE_BODY { sphere_radius.min(BODY_RADIUS_HOLD) } else { sphere_radius }
}

/// r₂, the node sphere's radius, as the ground contact bounds its up pass by it: held to 7.5
/// when it is under 20 **and** the unit is a robot (`Control.dll:0x1001a51b`-`0x1001a58a`). The
/// flag the hold asks for is the unit's Type, `MBehaviour` `+0xafc`, which the contact reads
/// through the control's interface `0x10` slot 14 (`Behavior.dll:0x10008c50`), and its bit
/// `0x1000000` is `CLASS_ROBOT`: every robot's Type carries it, an animal's (`0x20000000`) and
/// a building's (`0x80000000`) do not (docs/24, "Finding the ground").
pub fn up_bound(node_radius: f32, robot: bool) -> f32 {
    if robot { contact_radius(node_radius) } else { node_radius }
}

/// A face found under a point: a landscape face, or a face of a building's solid.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hit {
    /// The landscape face: the map's own, or for a face a building's insertion laid, the map's
    /// face it is a piece of, whose surface it wears.
    pub face: Option<usize>,
    /// The face a building's insertion laid, a piece of a face its outer contour cut or a face of
    /// its footing ([`crate::insertion`]).
    #[serde(default)]
    pub laid: Option<usize>,
    /// The solid and its face.
    pub solid: Option<(usize, usize)>,
    /// The face plane at the query's xy.
    pub point: Vec3,
    /// The face's own normal, as the file stores it.
    pub normal: Vec3,
}

impl Hit {
    pub fn walkable(&self) -> bool {
        self.normal.z > WALKABLE_NORMAL_Z
    }
}

/// What the ground contact's search settles on for one point (`Control.dll:0x1001a5e6`-
/// `0x1001a8be` for the body sphere, `0x1001acde`-`0x1001afc4` for each contact point): the
/// point the body is held by and the face the next frame walks from. They are one face but
/// where the nearest face below is steeper than 80°: its plane is stood on, and what is held is
/// the face above, if there is one, or nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stood {
    /// The point dropped onto the face's plane, and its normal.
    pub on: Option<Hit>,
    /// The face held to the next frame, with the point in it the walk then starts from: what the
    /// unit stands on to everything else that asks -- its parent, and its surface.
    pub held: Option<Hit>,
}

/// A face as the walk reads it: its corners, its normal's z, and the faces across its edges.
struct Crossed<T> {
    corners: [Vec3; 3],
    rise: f32,
    links: [Option<T>; 3],
}

/// The walk from a held face (`CWorld::FindWorldFace`, `Terrain.dll:0x10026340`), seen from
/// above: `from` must lie in `face`; a face at or past 80° ends it; the face that holds `to` is
/// the answer; and otherwise it crosses the edge whose first corner lies right of the line and
/// whose second lies left of it. No such edge, no face across it, or too many faces, and the
/// caller searches.
fn walk_faces<T: Copy>(
    mut face: T,
    from: Vec2,
    to: Vec2,
    read: impl Fn(T) -> Option<Crossed<T>>,
) -> Option<T> {
    // Twice the signed area of a, b, p (`0x100225e0`): positive left of a→b. Faces wind
    // counter-clockwise from above, so inside is left of all three edges.
    let area = |a: Vec2, b: Vec2, p: Vec2| (b - a).perp_dot(p - a);
    let holds = |f: &Crossed<T>, p: Vec2| {
        (0..3).all(|e| area(f.corners[e].truncate(), f.corners[(e + 1) % 3].truncate(), p) >= 0.0)
    };
    if !holds(&read(face)?, from) {
        return None;
    }
    for _ in 0..WALK_FACES {
        let f = read(face)?;
        if f.rise <= WALKABLE_NORMAL_Z {
            return None;
        }
        if holds(&f, to) {
            return Some(face);
        }
        let side = |e: usize| area(from, to, f.corners[e % 3].truncate());
        let e = (0..3).find(|&e| side(e) < 0.0 && side(e + 1) > 0.0)?;
        face = f.links[e]?;
    }
    None
}

/// The height of the plane through `a` with normal `n` at `(x, y)`, `None` for an upright one.
fn plane_at(n: Vec3, a: Vec3, x: f32, y: f32) -> Option<f32> {
    (n.z.abs() >= 1e-6).then(|| a.z - (n.x * (x - a.x) + n.y * (y - a.y)) / n.z)
}

/// What the map's water level is taken as with no water (`Terrain.dll:0x10017d60`).
pub const NO_WATER_LEVEL: f32 = -1.0;

/// Whichever of two strikes is the nearer.
fn nearer(a: Option<crate::hit::Strike>, b: Option<crate::hit::Strike>) -> Option<crate::hit::Strike> {
    match (a, b) {
        (Some(a), Some(b)) => Some(if a.d2 <= b.d2 { a } else { b }),
        (a, b) => a.or(b),
    }
}

/// A building's outer ring in the world, across the ground: the landscape is cut from under
/// it, and the building's footing takes its place between the ring and the building's own
/// floor (docs/03, "Placing a building cuts the landscape").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cut {
    pub points: Vec<[f32; 2]>,
    /// The footing's faces, which are ground where the landscape was cut away.
    pub faces: Vec<[Vec3; 3]>,
    pub lo: [f32; 2],
    pub hi: [f32; 2],
    /// The building's inner ring, at its base: with it the insertion lays the footing between it
    /// and the outer contour as cut by the faces still there ([`crate::insertion`]); without it,
    /// `faces`.
    #[serde(default)]
    pub inner: Vec<Vec3>,
}

impl Cut {
    pub fn new(points: Vec<[f32; 2]>) -> Self {
        Self::with_faces(points, Vec::new())
    }

    pub fn with_faces(points: Vec<[f32; 2]>, faces: Vec<[Vec3; 3]>) -> Self {
        let lo = points.iter().fold([f32::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
        let hi = points.iter().fold([f32::MIN; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
        Self { points, faces, lo, hi, inner: Vec::new() }
    }

    /// A building's cut: its outer contour, its inner ring at its base, and the footing between
    /// them over the landscape uncut.
    pub fn building(points: Vec<[f32; 2]>, inner: Vec<Vec3>, faces: Vec<[Vec3; 3]>) -> Self {
        Self { inner, ..Self::with_faces(points, faces) }
    }

    pub fn holds(&self, x: f32, y: f32) -> bool {
        (self.lo[0]..=self.hi[0]).contains(&x)
            && (self.lo[1]..=self.hi[1]).contains(&y)
            && parkan_formats::basement::contains(&self.points, x, y)
    }

    /// The footing's faces whose triangle holds `(x, y)`, each with its height there and its
    /// own normal.
    fn holding(&self, x: f32, y: f32) -> impl Iterator<Item = (f32, Vec3)> + '_ {
        self.faces.iter().filter_map(move |t| {
            let [a, b, c] = *t;
            let den = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
            if den.abs() < 1e-9 {
                return None;
            }
            let l1 = ((b.y - c.y) * (x - c.x) + (c.x - b.x) * (y - c.y)) / den;
            let l2 = ((c.y - a.y) * (x - c.x) + (a.x - c.x) * (y - c.y)) / den;
            let l3 = 1.0 - l1 - l2;
            (l1 >= -1e-5 && l2 >= -1e-5 && l3 >= -1e-5)
                .then(|| (l1 * a.z + l2 * b.z + l3 * c.z, (b - a).cross(c - a).normalize_or_zero()))
        })
    }
}

#[derive(Clone)]
pub struct Ground {
    pub land: LandMesh,
    /// Placed objects' faces, by the caller's numbering; a building's are ground.
    pub solids: Vec<Solid>,
    /// Where placed buildings have cut the landscape away, each with the footing that stands
    /// there instead (docs/03, "Placing a building cuts the landscape"), in their order.
    cuts: Vec<Cut>,
    /// The landscape as those insertions left it: the faces they took out and the ones they laid,
    /// and how all of them are linked ([`crate::insertion`]).
    overlay: Overlay,
    /// The laid faces still standing, by the landscape's cells.
    laid_cells: Vec<Vec<u32>>,
    lo: [f32; 2],
    size: [usize; 2],
    /// The landscape's own cell on each axis, `LandMesh::cell_size`.
    cell: [f32; 2],
    cells: Vec<Vec<u32>>,
    /// The water surface's faces, indexed apart: the liquid surface the bed's test asks for.
    water: Vec<Vec<u32>>,
    /// The mesh's bounding box: its stream-2 header's corners are exactly this.
    world: ([f32; 3], [f32; 3]),
}

impl Ground {
    /// What of it changes as a mission is played: the placed objects' faces and the cuts. The
    /// rest is the map's, and what is worked out from that alone.
    /// The cuts are set through [`Ground::set_cuts`] and [`Ground::add_cut`], which lay the
    /// landscape anew.
    pub fn changes(&mut self) -> &mut Vec<Solid> {
        let Ground {
            solids,
            cuts: _,
            overlay: _,
            laid_cells: _,
            land: _,
            lo: _,
            size: _,
            cell: _,
            cells: _,
            water: _,
            world: _,
        } = self;
        solids
    }

    /// The landscape's cells, which it keeps the objects standing on it in.
    pub fn object_cells(&self) -> crate::targeting::Cells {
        crate::targeting::Cells { lo: self.lo, size: self.cell, count: self.land.grid }
    }

    /// The placed buildings' cuts, in the order they went in.
    pub fn cuts(&self) -> &[Cut] {
        &self.cuts
    }

    /// Every building's cut, in the order they go in: each insertion cuts the landscape as the ones
    /// before it left it.
    pub fn set_cuts(&mut self, cuts: Vec<Cut>) {
        self.cuts = cuts;
        self.relay();
    }

    /// One more building let into the landscape.
    pub fn add_cut(&mut self, cut: Cut) {
        self.cuts.push(cut);
        self.relay();
    }

    /// The landscape laid anew from the map and the cuts.
    fn relay(&mut self) {
        let overlay = Overlay::build(&self.land, &self.cuts, |lo, hi| self.faces_in(lo, hi));
        let mut laid_cells = vec![Vec::new(); self.size[0] * self.size[1]];
        let cell = |p: f32, a: usize| {
            (((p - self.lo[a]) / self.cell[a]).floor().max(0.0) as usize).min(self.size[a] - 1)
        };
        for (i, l) in overlay.laid.iter().enumerate().filter(|(_, l)| !l.gone) {
            let (lo, hi) = l.corners.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), c| {
                ([lo[0].min(c.x), lo[1].min(c.y)], [hi[0].max(c.x), hi[1].max(c.y)])
            });
            for y in cell(lo[1], 1)..=cell(hi[1], 1) {
                for x in cell(lo[0], 0)..=cell(hi[0], 0) {
                    laid_cells[y * self.size[0] + x].push(i as u32);
                }
            }
        }
        self.overlay = overlay;
        self.laid_cells = laid_cells;
    }

    /// The landscape as the insertions left it.
    pub fn overlay(&self) -> &Overlay {
        &self.overlay
    }

    /// The index over the map's own grid: the landscape's cells, the size and the origin
    /// the file gives (`LandMesh::grid`, `LandMesh::cell_size`). A map with no square
    /// stream falls back to one cell.
    pub fn new(land: LandMesh) -> Self {
        let (lo3, hi3) = land.bounds();
        let lo = [lo3[0], lo3[1]];
        let size = [0, 1].map(|a| land.grid[a].max(1));
        let own = land.cell_size();
        let cell_size = [0, 1].map(|a| if own[a] > 0.0 { own[a] } else { (hi3[a] - lo3[a]).max(1.0) });
        let mut cells = vec![Vec::new(); size[0] * size[1]];
        let mut water = vec![Vec::new(); size[0] * size[1]];
        for f in land.lod_faces(0) {
            let face = &land.faces[f];
            let index = if face.is_water() { &mut water } else { &mut cells };
            let ps = face.vertices.map(|v| land.positions[usize::from(v)]);
            let cell =
                |p: f32, a: usize| (((p - lo[a]) / cell_size[a]).floor().max(0.0) as usize).min(size[a] - 1);
            let (x0, x1) = (
                cell(ps.iter().map(|p| p[0]).fold(f32::MAX, f32::min), 0),
                cell(ps.iter().map(|p| p[0]).fold(f32::MIN, f32::max), 0),
            );
            let (y0, y1) = (
                cell(ps.iter().map(|p| p[1]).fold(f32::MAX, f32::min), 1),
                cell(ps.iter().map(|p| p[1]).fold(f32::MIN, f32::max), 1),
            );
            for y in y0..=y1 {
                for x in x0..=x1 {
                    index[y * size[0] + x].push(f as u32);
                }
            }
        }
        Self {
            land,
            solids: Vec::new(),
            cuts: Vec::new(),
            overlay: Overlay::default(),
            laid_cells: Vec::new(),
            lo,
            size,
            cell: cell_size,
            cells,
            water,
            world: (lo3, hi3),
        }
    }

    /// The height the map gives its water (`Terrain.dll:0x10019180`, `ITerrain` slot 11, docs/35-hud.md,
    /// "The altitude"): the z of the first vertex of the first face whose surface is water, or
    /// −1 on a map with none.
    pub fn water_level(&self) -> f32 {
        self.land
            .faces
            .iter()
            .find(|f| f.is_water())
            .and_then(|f| self.land.positions.get(usize::from(f.vertices[0])))
            .map_or(NO_WATER_LEVEL, |p| p[2])
    }

    /// The map's extent in x and y.
    pub fn bounds(&self) -> ([f32; 2], [f32; 2]) {
        let (lo, hi) = self.world;
        ([lo[0], lo[1]], [hi[0], hi[1]])
    }

    /// The map's box, the one the rounds are clipped to: the ground mesh's bounds.
    pub fn world_box(&self) -> (Vec3, Vec3) {
        (Vec3::from_array(self.world.0), Vec3::from_array(self.world.1))
    }

    /// A segment through the ground (`Terrain.dll:0x100205c0`): the cells along its xy
    /// in order from `p0`, each cell's faces one-sided through the face normal, and
    /// the nearest strike in the first cell that has one. A face whose flags word carries
    /// `0x08` is struck from either side (`0x1001dd56`–`0x1001ddd5`), which is the water sheet
    /// alone, so a segment from under a lake meets its sheet and one from under the ground
    /// meets no ground face on its way out. The cells are the landscape's
    /// own -- the map's extent over the grid its square stream carries, 49.90 to 311.28
    /// world units across the 33 shipped maps, and not a constant.
    ///
    /// **A round's ground test passes through the water surface** (*read*): its query
    /// excludes world face flags `0x208` (`Control.dll:0x1001da1e`), of which `0x200` is
    /// the landscape's `0x20000`, the surface word's water bit, on exactly the 3630 water
    /// faces of the 33 maps. So a shot into a lake splashes on the bed, not the sheet.
    pub fn segment(&self, p0: Vec3, p1: Vec3) -> Option<crate::hit::Strike> {
        self.segment_over(p0, p1, false)
    }

    /// [`Ground::segment`] with the water surface among the faces: the sight ray's query
    /// excludes no face at all -- no world flags, no class (`Control.dll:0x1002a68e`,
    /// `0x1001bca0`) -- so a lake stops the sight on its sheet where it lets a round by.
    pub fn segment_including_water(&self, p0: Vec3, p1: Vec3) -> Option<crate::hit::Strike> {
        self.segment_over(p0, p1, true)
    }

    fn segment_over(&self, p0: Vec3, p1: Vec3, with_water: bool) -> Option<crate::hit::Strike> {
        let (wx, wy) = (self.cell[0], self.cell[1]);
        let cell_of = |p: Vec3| (((p.x - self.lo[0]) / wx).floor(), ((p.y - self.lo[1]) / wy).floor());
        let (mut cx, mut cy) = cell_of(p0);
        let (ex, ey) = cell_of(p1);
        let d = p1 - p0;
        let step = |v: f32| if v > 0.0 { 1.0 } else { -1.0 };
        let (sx, sy) = (step(d.x), step(d.y));
        let boundary = |c: f32, s: f32, lo: f32, w: f32| lo + (c + if s > 0.0 { 1.0 } else { 0.0 }) * w;
        let t_at = |b: f32, from: f32, v: f32| if v == 0.0 { f32::INFINITY } else { (b - from) / v };
        let mut tx = t_at(boundary(cx, sx, self.lo[0], wx), p0.x, d.x);
        let mut ty = t_at(boundary(cy, sy, self.lo[1], wy), p0.y, d.y);
        let (dtx, dty) = (wx / d.x.abs(), wy / d.y.abs());
        let cells = (ex - cx).abs() + (ey - cy).abs() + 1.0;
        for _ in 0..cells as usize {
            if cx >= 0.0 && cy >= 0.0 && (cx as usize) < self.size[0] && (cy as usize) < self.size[1] {
                let at = cy as usize * self.size[0] + cx as usize;
                let mut best: Option<crate::hit::Strike> = None;
                let sheet: &[u32] = if with_water { &self.water[at] } else { &[] };
                for &f in self.cells[at].iter().chain(sheet) {
                    let face = &self.land.faces[f as usize];
                    let [a, b, c] =
                        face.vertices.map(|v| Vec3::from_array(self.land.positions[usize::from(v)]));
                    let normal = Vec3::from_array(face.normal);
                    let Some(q) = crate::hit::plane_crossing_sided(p0, p1, normal, a, face.two_sided())
                    else {
                        continue;
                    };
                    let d2 = (q - p0).length_squared();
                    if crate::hit::inside(q, a, b, c, Vec3::from_array(face.normal))
                        && best.is_none_or(|s| d2 < s.d2)
                        && !self.cut(q.x, q.y)
                    {
                        best = Some(crate::hit::Strike {
                            point: q,
                            d2,
                            node: None,
                            triangle: Some(f as usize),
                            normal: Vec3::from_array(face.normal),
                        });
                    }
                }
                if best.is_some() {
                    return nearer(best, self.footing_strike(p0, p1));
                }
            }
            if tx < ty {
                cx += sx;
                tx += dtx;
            } else {
                cy += sy;
                ty += dty;
            }
        }
        self.footing_strike(p0, p1)
    }

    /// The nearest footing face the segment crosses: a round that reaches the band stops on
    /// it, as it would on the landscape the band replaced.
    fn footing_strike(&self, p0: Vec3, p1: Vec3) -> Option<crate::hit::Strike> {
        let mut best: Option<crate::hit::Strike> = None;
        for [a, b, c] in self.cuts.iter().flat_map(|cut| cut.faces.iter().copied()) {
            let normal = (b - a).cross(c - a).normalize_or_zero();
            let Some(q) = crate::hit::plane_crossing(p0, p1, normal, a) else { continue };
            let d2 = (q - p0).length_squared();
            if crate::hit::inside(q, a, b, c, normal) && best.is_none_or(|s| d2 < s.d2) {
                best = Some(crate::hit::Strike { point: q, d2, node: None, triangle: None, normal });
            }
        }
        best
    }

    /// The ground faces whose triangle holds `(x, y)`, in the file's order, which is the
    /// landscape's cell order, each with its barycentric height there.
    /// Whether a building has cut the landscape away at (x, y).
    /// The landscape faces, water left out, indexed in a cell the box `lo`..`hi` across the
    /// ground reaches, each once: what a light within that box may fall on.
    pub fn faces_in(&self, lo: [f32; 2], hi: [f32; 2]) -> Vec<usize> {
        let cell = |p: f32, a: usize| {
            (((p - self.lo[a]) / self.cell[a]).floor().max(0.0) as usize).min(self.size[a] - 1)
        };
        let mut faces: Vec<usize> = Vec::new();
        for y in cell(lo[1], 1)..=cell(hi[1], 1) {
            for x in cell(lo[0], 0)..=cell(hi[0], 0) {
                faces.extend(self.cells[y * self.size[0] + x].iter().map(|&f| f as usize));
            }
        }
        faces.sort_unstable();
        faces.dedup();
        faces
    }

    /// What the landscape's `ITerrain` slot 6 (`Terrain.dll:0x1001b100`) hands for a box `lo`..
    /// `hi` under a filter that shuts out the liquid beds, as a robot's shadow asks it
    /// (`0x100539a7`-`0x100539f2`): every face of the fine level in each square the box reaches,
    /// whatever its height, the water's sheet among them, and none an insertion took out, whose
    /// pointer it passes over (`0x1001b32b`, `0x1001b4db`). The box is the square's on x and y
    /// (`0x1001b10b`-`0x1001b258`). The faces an insertion laid in a square, which it hands
    /// too (`+0x7a30`), are not landscape faces here and are left out.
    pub fn terrain_faces_in(&self, lo: [f32; 2], hi: [f32; 2]) -> Vec<usize> {
        let cell = |p: f32, a: usize| {
            (((p - self.lo[a]) / self.cell[a]).floor().max(0.0) as usize).min(self.size[a] - 1)
        };
        let mut faces: Vec<usize> = Vec::new();
        for y in cell(lo[1], 1)..=cell(hi[1], 1) {
            for x in cell(lo[0], 0)..=cell(hi[0], 0) {
                let i = y * self.size[0] + x;
                faces.extend(self.cells[i].iter().chain(&self.water[i]).map(|&f| f as usize));
            }
        }
        faces.sort_unstable();
        faces.dedup();
        faces.retain(|&f| {
            self.land.faces[f].flags & parkan_formats::landmesh::FLAGS_LIQUID_BED_BIT == 0
                && !self.overlay.is_gone(f)
        });
        faces
    }

    pub fn cut(&self, x: f32, y: f32) -> bool {
        self.cuts.iter().any(|c| c.holds(x, y))
    }

    /// The map's ground faces holding `(x, y)` that are still there: none inside a building's
    /// outer contour, and none an insertion took out.
    fn holding(&self, x: f32, y: f32) -> impl Iterator<Item = (usize, f32)> + '_ {
        let cut = self.cut(x, y);
        self.holding_in(&self.cells, x, y).filter(move |&(f, _)| !cut && !self.overlay.is_gone(f))
    }

    /// The faces the insertions laid that hold `(x, y)`: the pieces of the faces a contour cut,
    /// outside it, and the footings out to it, each on its plane there.
    fn laid_at(&self, x: f32, y: f32) -> impl Iterator<Item = Hit> + '_ {
        let cx = ((x - self.lo[0]) / self.cell[0]).floor();
        let cy = ((y - self.lo[1]) / self.cell[1]).floor();
        let inside = cx >= 0.0 && cy >= 0.0 && (cx as usize) < self.size[0] && (cy as usize) < self.size[1];
        let cell: &[u32] = match self.laid_cells.get(cy as usize * self.size[0] + cx as usize) {
            Some(c) if inside => c,
            _ => &[],
        };
        cell.iter().filter_map(move |&i| {
            let l = &self.overlay.laid[i as usize];
            let p = Vec2::new(x, y);
            let [a, b, c] = l.corners.map(Vec3::truncate);
            let side = |u: Vec2, v: Vec2| (v - u).perp_dot(p - u) >= -1e-5;
            if !(side(a, b) && side(b, c) && side(c, a)) {
                return None;
            }
            self.on(FaceId::Laid(i as usize), Vec3::new(x, y, 0.0))
        })
    }

    /// `p` dropped vertically onto the plane of face `id` through its first corner
    /// (`Control.dll:0x1001bfc0`), as a hit on it.
    fn on(&self, id: FaceId, p: Vec3) -> Option<Hit> {
        let (corners, normal, _) = self.overlay.read(&self.land, id)?;
        let z = plane_at(normal, corners[0], p.x, p.y)?;
        let point = Vec3::new(p.x, p.y, z);
        Some(match id {
            FaceId::Land(f) => Hit { face: Some(f), laid: None, solid: None, point, normal },
            FaceId::Laid(i) => {
                Hit { face: self.overlay.laid[i].from, laid: Some(i), solid: None, point, normal }
            }
        })
    }

    /// The footings' faces over `(x, y)`: where a building has cut the landscape away, its
    /// basement band is the ground out to the outer contour.
    fn footing_faces(&self, x: f32, y: f32) -> impl Iterator<Item = Hit> + '_ {
        self.cuts.iter().filter(move |c| c.holds(x, y)).flat_map(move |c| c.holding(x, y)).map(
            move |(z, normal)| Hit { face: None, laid: None, solid: None, point: Vec3::new(x, y, z), normal },
        )
    }

    fn holding_in<'a>(
        &'a self,
        index: &'a [Vec<u32>],
        x: f32,
        y: f32,
    ) -> impl Iterator<Item = (usize, f32)> + 'a {
        let cx = ((x - self.lo[0]) / self.cell[0]).floor();
        let cy = ((y - self.lo[1]) / self.cell[1]).floor();
        let inside = cx >= 0.0 && cy >= 0.0 && (cx as usize) < self.size[0] && (cy as usize) < self.size[1];
        let cell: &[u32] = if inside { &index[cy as usize * self.size[0] + cx as usize] } else { &[] };
        cell.iter().filter_map(move |&f| {
            let face = &self.land.faces[f as usize];
            let [a, b, c] = face.vertices.map(|v| Vec3::from_array(self.land.positions[usize::from(v)]));
            let den = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
            if den.abs() < 1e-9 {
                return None;
            }
            let l1 = ((b.y - c.y) * (x - c.x) + (c.x - b.x) * (y - c.y)) / den;
            let l2 = ((c.y - a.y) * (x - c.x) + (a.x - c.x) * (y - c.y)) / den;
            let l3 = 1.0 - l1 - l2;
            if l1 < -1e-5 || l2 < -1e-5 || l3 < -1e-5 {
                return None;
            }
            Some((f as usize, l1 * a.z + l2 * b.z + l3 * c.z))
        })
    }

    /// The liquid surface's height over or under `(x, y)` nearest `z` (`IWorld` slot 8,
    /// `Terrain.dll:0x10025ba0`): the same vertical query in both directions, for the
    /// faces whose `Land.msh` surface bitfield has bit `0x02` (world flag `0x200`).
    pub fn water(&self, x: f32, y: f32, z: f32) -> Option<f32> {
        self.holding_in(&self.water, x, y)
            .map(|(_, h)| h)
            .min_by(|a, b| (a - z).abs().total_cmp(&(b - z).abs()))
    }

    /// The highest ground face at `(x, y)` whose plane there is not above `top`, a
    /// building's deck included.
    pub fn below(&self, x: f32, y: f32, top: f32) -> Option<Hit> {
        let mut best: Option<Hit> = self
            .solid_faces(Vec3::new(x, y, top), false)
            .chain(self.laid_at(x, y).filter(|h| h.point.z <= top))
            .max_by(|a, b| a.point.z.total_cmp(&b.point.z));
        for (f, z) in self.holding(x, y) {
            if z <= top && best.is_none_or(|h| z > h.point.z) {
                best = Some(Hit {
                    face: Some(f),
                    laid: None,
                    solid: None,
                    point: Vec3::new(x, y, z),
                    normal: Vec3::from_array(self.land.faces[f].normal),
                });
            }
        }
        best
    }

    /// Whether a face the ground search held carries class 2, which keeps the slope brake off
    /// (`Control.dll:0x1001a9b4`-`0x1001a9be`, the class `CWorld::GetWorldFace` hands back at
    /// `+4`, `Terrain.dll:0x10024fb5`). A building's face gives its triangle word, whose 2 marks
    /// a walk-through floor; the landscape's gives a class it builds from its face mask, 2 from
    /// the flags word's `0x8000` (`Terrain.dll:0x1002030c`), which no shipped face carries; a
    /// footing band stands in for landscape.
    pub fn class_carries_2(&self, h: &Hit) -> bool {
        match (h.solid, h.face) {
            (Some((s, f)), _) => {
                self.solids.get(s).and_then(|s| s.faces.get(f)).is_some_and(|f| f.triangle_flags & 2 != 0)
            }
            (None, Some(f)) => self.land.faces.get(f).is_some_and(|f| f.flags & LANDSCAPE_CLASS_2 != 0),
            (None, None) => false,
        }
    }

    /// The landscape's top face at `(x, y)` as a ray from above the world meets it: the water's
    /// sheet where there is one, never a liquid's bed, and a building's footing where it has cut
    /// the landscape away. The query `Behavior.dll`'s ground routine asks second
    /// (`0x10014779`): class 1 alone, excluding world flag `0x400`, the landscape's liquid bed
    /// (docs/24, "A flyer's walk points").
    pub fn landscape_top(&self, x: f32, y: f32) -> Option<f32> {
        let cut = self.cut(x, y);
        let land = self
            .holding_in(&self.cells, x, y)
            .chain(self.holding_in(&self.water, x, y))
            .filter(|&(f, _)| !cut && self.land.faces[f].flags & FLAGS_LIQUID_BED_BIT == 0)
            .map(|(_, z)| z);
        land.chain(self.footing_faces(x, y).map(|h| h.point.z)).reduce(f32::max)
    }

    /// The ground a lightning strike is measured to at `(x, y)` (`Terrain.dll:0x10071d95`–
    /// `0x10071e32`, docs/10, "Lightning"): `IWorld` slot 8 (`0x10025b40`) asked along z in
    /// both directions (register 2, no direction bit) from **the map box's floor** -- the
    /// strike's point takes its z from corner 0 of the landscape's box, the stream-2 header's,
    /// which is the lowest vertex's on all 33 maps -- with a query of all twelve classes and
    /// nothing required or excluded (`{0xfff, 0, …}`, the static at `0x100a6f54` written by
    /// `0x100723d0`). Every object answers, and the nearest answer to that floor wins
    /// (`0x10025c3b`).
    ///
    /// The landscape answers a query that neither asks for nor shuts out its liquids twice
    /// (`0x100218de`–`0x10021b79`): once without the liquid's surface and once without its
    /// bed, each the first face of the cell's run that holds the point, and keeps the second
    /// only where it is nearer. From the floor the bed is the nearer, so **over a lake a
    /// strike is measured to the bed, not the sheet**. A building's footing stands where it
    /// cut the landscape away, and a solid answers with its walk face either way.
    pub fn strike_floor(&self, x: f32, y: f32) -> Option<f32> {
        let floor = self.world.0[2];
        let gap = |z: f32| (z - floor) * (z - floor);
        let nearer = |best: Option<f32>, z: f32| match best {
            Some(b) if gap(z) >= gap(b) => Some(b),
            _ => Some(z),
        };
        let cut = self.cut(x, y);
        let bed = |f: usize| self.land.faces[f].flags & FLAGS_LIQUID_BED_BIT != 0;
        // The cell's run in the file's order: the faces of both indexes, by their number.
        let first = |skip: &dyn Fn(usize) -> bool| {
            self.holding_in(&self.cells, x, y)
                .chain(self.holding_in(&self.water, x, y))
                .filter(|&(f, _)| !cut && !skip(f))
                .min_by_key(|&(f, _)| f)
                .map(|(_, z)| z)
        };
        let without_sheet = first(&|f| self.land.faces[f].is_water());
        let without_bed = first(&bed);
        let mut best = without_sheet;
        if let Some(z) = without_bed {
            best = nearer(best, z);
        }
        for h in self.footing_faces(x, y) {
            best = nearer(best, h.point.z);
        }
        let p = Vec3::new(x, y, floor);
        for s in self.solids.iter().filter(|s| s.present) {
            if s.centre.truncate().distance(p.truncate()) > s.radius + crate::solid::WALK_MARGIN {
                continue;
            }
            for up in [true, false] {
                if let Some((_, z)) = s.walk_face(p, up) {
                    best = nearer(best, z);
                }
            }
        }
        best
    }

    /// The height a knocked-off part's flight ends on (`Control.dll:0x100134c1`): `IWorld` slot 8
    /// (`Terrain.dll:0x10025b40`) asked along z with no direction bit from `p`, the part's sphere
    /// centre, with a query of classes 1 and 3 -- the landscape and the buildings -- that shuts
    /// out world flag 8 alone (`{0xa, 0, 0, 0, 0, 8}`, `Control.dll:0x10013449`-`0x10013481`): on
    /// the landscape its `0x20`, which no shipped face carries, and on a building the batches
    /// whose word carries 8, its doorways and portals. The nearest answer above or below wins
    /// (`Terrain.dll:0x10025c3b`). The landscape, neither asked for its liquids nor shutting them
    /// out, answers twice and keeps the nearer, as for [`Ground::strike_floor`]: over a lake the
    /// sheet from above it.
    pub fn flight_floor(&self, p: Vec3) -> Option<f32> {
        let gap = |z: f32| (z - p.z) * (z - p.z);
        let nearer = |best: Option<f32>, z: f32| match best {
            Some(b) if gap(z) >= gap(b) => Some(b),
            _ => Some(z),
        };
        let cut = self.cut(p.x, p.y);
        let bed = |f: usize| self.land.faces[f].flags & FLAGS_LIQUID_BED_BIT != 0;
        let first = |skip: &dyn Fn(usize) -> bool| {
            self.holding_in(&self.cells, p.x, p.y)
                .chain(self.holding_in(&self.water, p.x, p.y))
                .filter(|&(f, _)| !cut && !self.overlay.is_gone(f) && !skip(f))
                .min_by_key(|&(f, _)| f)
                .map(|(_, z)| z)
        };
        let mut best = first(&|f| self.land.faces[f].is_water());
        if let Some(z) = first(&bed) {
            best = nearer(best, z);
        }
        for h in self.laid_at(p.x, p.y).chain(self.footing_faces(p.x, p.y)) {
            best = nearer(best, h.point.z);
        }
        for s in self.solids.iter().filter(|s| s.present && s.ground) {
            if s.centre.truncate().distance(p.truncate()) > s.radius + crate::solid::WALK_MARGIN {
                continue;
            }
            for up in [true, false] {
                if let Some((_, z)) = s.flight_face(p, up) {
                    best = nearer(best, z);
                }
            }
        }
        best
    }

    /// The top face at `(x, y)` of the solids `keep` names, as the ground routine's query down from
    /// over the map meets it: the nearest, whichever way it faces, the mesh's own visit passing
    /// only a face whose normal lies level (`AniMesh.dll:0x10015d77`); a batch flagged `0x400` is
    /// passed, as the routine's first query excludes it (`Behavior.dll:0x10014723`). A scaled tree
    /// or stone answers with its faces at the model's own size, in the nodes whose scaled spheres lie
    /// over the point ([`Solid::walked`](crate::solid::Solid::walked)).
    pub fn solid_top(&self, x: f32, y: f32, keep: impl Fn(usize) -> bool) -> Option<f32> {
        let p = glam::Vec2::new(x, y);
        self.solids
            .iter()
            .enumerate()
            .filter(|&(i, s)| s.present && keep(i) && s.centre.truncate().distance(p) <= s.radius)
            .flat_map(|(_, s)| s.nodes.iter().map(move |n| (s, n)))
            .filter(|(_, n)| n.centre.truncate().distance(p) <= n.radius)
            .flat_map(|(s, n)| n.faces.clone().map(move |f| s.walked(n, f)))
            .filter(|f| f.normal.z != 0.0 && f.batch_flags & 0x400 == 0)
            .filter_map(|f| {
                let (a, b, c) = (f.a, f.b, f.c);
                let den = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
                if den.abs() < 1e-9 {
                    return None;
                }
                let l1 = ((b.y - c.y) * (x - c.x) + (c.x - b.x) * (y - c.y)) / den;
                let l2 = ((c.y - a.y) * (x - c.x) + (a.x - c.x) * (y - c.y)) / den;
                let l3 = 1.0 - l1 - l2;
                (l1 >= -1e-5 && l2 >= -1e-5 && l3 >= -1e-5).then_some(l1 * a.z + l2 * b.z + l3 * c.z)
            })
            .reduce(f32::max)
    }

    /// The walk-face query (`IWorld` slot 10, `Terrain.dll:0x10026b20`): the landscape's
    /// first face whose triangle holds `p`'s xy and whose plane lies at or above `p`
    /// (register 6) or at or below it (register 10), dropped vertically onto the plane
    /// through the face's first vertex (`Control.dll:0x1001bfc0`), and every building's
    /// answer; the smallest gap wins.
    pub fn query(&self, p: Vec3, up: bool) -> Option<Hit> {
        self.holding(p.x, p.y)
            .find_map(|(f, _)| {
                let face = &self.land.faces[f];
                let normal = Vec3::from_array(face.normal);
                let v = Vec3::from_array(self.land.positions[usize::from(face.vertices[0])]);
                let z = plane_at(normal, v, p.x, p.y)?;
                let right_way = if up { z >= p.z } else { z <= p.z };
                let point = Vec3::new(p.x, p.y, z);
                right_way.then_some(Hit { face: Some(f), laid: None, solid: None, point, normal })
            })
            .into_iter()
            .chain(self.solid_faces(p, up))
            .chain(self.laid_at(p.x, p.y).filter(|h| if up { h.point.z >= p.z } else { h.point.z <= p.z }))
            .min_by(|a, b| (a.point.z - p.z).abs().total_cmp(&(b.point.z - p.z).abs()))
    }

    /// The faces the buildings answer the walk-face query with: each present ground
    /// solid's nearest (docs/24, "Buildings are ground"), under the ground contact's filter,
    /// which passes a doorway or portal batch ([`Solid::ground_face`]).
    fn solid_faces(&self, p: Vec3, up: bool) -> impl Iterator<Item = Hit> + '_ {
        self.solids.iter().enumerate().filter(|(_, s)| s.ground && s.present).filter_map(move |(i, s)| {
            if s.centre.truncate().distance(p.truncate()) > s.radius + crate::solid::WALK_MARGIN {
                return None;
            }
            let (f, z) = s.ground_face(p, up)?;
            Some(Hit {
                face: None,
                laid: None,
                solid: Some((i, f)),
                point: Vec3::new(p.x, p.y, z),
                normal: s.faces[f].normal,
            })
        })
    }

    /// The ground contact's search from `p` (`Control.dll:0x1001a6cc`, `0x1001a77d`): the face
    /// above if it is walkable and less than `r2` above, else the nearest face below, else the
    /// face above whatever it is (`0x1001a7e1`). A walkable face is held as well as stood on; a
    /// face below steeper than 80° is stood on and not held -- the pass takes its plane and its
    /// normal from the last face it read (`0x1001a7ef`, `0x1001a82b`), which is that one, and
    /// files the face above, or none.
    pub fn search(&self, p: Vec3, r2: f32) -> Stood {
        let up = self.query(p, true);
        if let Some(h) = up
            && h.walkable()
            && h.point.z - p.z < r2
        {
            return Stood { on: up, held: up };
        }
        match self.query(p, false) {
            down @ Some(h) if h.walkable() => Stood { on: down, held: down },
            down @ Some(_) => Stood { on: down, held: up },
            None => Stood { on: up, held: up },
        }
    }

    /// The ground under `p` for a contact that held `held` when last it looked: walked to from
    /// there ([`Ground::walk`]), and searched for afresh where the walk fails or nothing is held
    /// (`Control.dll:0x1001a5f0`-`0x1001a637`, `0x1001ace6`-`0x1001ad2a`).
    pub fn find(&self, held: Option<&Hit>, p: Vec3, r2: f32) -> Stood {
        match held.and_then(|h| self.walk(h, p)) {
            walked @ Some(_) => Stood { on: walked, held: walked },
            None => self.search(p, r2),
        }
    }

    /// The face under `p` by the walk from the held one (`Control.dll:0x1001a627`,
    /// `0x1001ad1a`; [`walk_faces`]), from the point the last frame left in it: whatever lies
    /// over or under that surface is not asked, so a machine on one floor is not lifted onto the
    /// next, and stays on its floor as a door's leaf sinks beside it.
    ///
    /// A building's faces carry their neighbours within their own node
    /// ([`crate::solid::SolidFace::links`]), and nothing is filtered on the way: no batch word and
    /// no triangle flag is read.
    ///
    /// The landscape's faces are walked as the placed buildings' insertions left them
    /// ([`crate::insertion`]): a face an outer contour ran through is its pieces outside the
    /// contour, linked to each other, to the faces round them and to the footing, and the footing's
    /// inner edges meet nothing. So a walk crosses onto a footing and off it face by face, every
    /// piece counting towards the 24, and ends at a footing face too steep, or at the inner
    /// contour, as at any other (docs/03, "Placing a building cuts the landscape").
    pub fn walk(&self, held: &Hit, p: Vec3) -> Option<Hit> {
        let (from, to) = (held.point.truncate(), p.truncate());
        if let Some((s, f)) = held.solid {
            let solid = self.solids.get(s).filter(|s| s.ground && s.present)?;
            let f = walk_faces(f, from, to, |f| {
                let face = solid.faces.get(f)?;
                Some(Crossed {
                    corners: [face.a, face.b, face.c],
                    rise: face.normal.z,
                    links: face.links.map(|n| (n != NO_LINK).then_some(n as usize)),
                })
            })?;
            let face = &solid.faces[f];
            let z = plane_at(face.normal, face.a, p.x, p.y)?;
            let point = Vec3::new(p.x, p.y, z);
            return Some(Hit { face: None, laid: None, solid: Some((s, f)), point, normal: face.normal });
        }
        let start = match (held.laid, held.face) {
            (Some(i), _) => FaceId::Laid(i),
            (None, Some(f)) => FaceId::Land(f),
            (None, None) => return None,
        };
        let id = walk_faces(start, from, to, |id| {
            let (corners, normal, links) = self.overlay.read(&self.land, id)?;
            Some(Crossed { corners, rise: normal.z, links })
        })?;
        self.on(id, p)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::insertion::FaceId;
    use parkan_formats::landmesh::{Cell, Face, NO_NEIGHBOUR, NO_TEXTURE, SURFACE_WATER_BIT};

    fn face(vertices: [u16; 3], normal: [f32; 3], surface: u16) -> Face {
        Face {
            vertices,
            adjacency: [0xFFFF; 3],
            flags: 0,
            surface,
            tex1: 0,
            tex2: NO_TEXTURE,
            normal,
            edge_twins: 0,
        }
    }

    /// A 40 by 40 floor at z 0 split in two, a wall rising from x 40 to 41 up to
    /// z 40, and a water sheet at z 5 over the floor's first half.
    pub(crate) fn floor() -> Ground {
        let positions = vec![
            [0.0, 0.0, 0.0],
            [40.0, 0.0, 0.0],
            [40.0, 40.0, 0.0],
            [0.0, 40.0, 0.0],
            [41.0, 0.0, 40.0],
            [41.0, 40.0, 40.0],
            [0.0, 0.0, 5.0],
            [40.0, 0.0, 5.0],
            [40.0, 40.0, 5.0],
        ];
        let steep = [-0.9993, 0.0, 0.0366];
        let faces = vec![
            face([0, 1, 2], [0.0, 0.0, 1.0], 0),
            face([0, 2, 3], [0.0, 0.0, 1.0], 0),
            face([1, 4, 5], steep, 0),
            face([1, 5, 2], steep, 0),
            // The install's water sheet carries flags `0x608` on all its 3630 faces.
            Face { flags: 0x608, ..face([6, 7, 8], [0.0, 0.0, 1.0], SURFACE_WATER_BIT) },
        ];
        mesh(positions, faces)
    }

    fn mesh(positions: Vec<[f32; 3]>, faces: Vec<Face>) -> Ground {
        let land = LandMesh {
            normals: vec![[0.0, 0.0, 1.0]; positions.len()],
            uv1: vec![[0.0; 2]; positions.len()],
            uv2: vec![[0.0; 2]; positions.len()],
            blend: vec![1.0; positions.len()],
            positions,
            cells: vec![Cell { first: 0, count: faces.len() as u16 }],
            faces,
            grid: [4, 4],
            layer1: Vec::new(),
            layer2: Vec::new(),
        };
        Ground::new(land)
    }

    /// Ground from quads, each four corners counter-clockwise from above, split in two
    /// triangles with their normals from the geometry.
    pub(crate) fn quads(quads: &[[[f32; 3]; 4]]) -> Ground {
        let mut positions = Vec::new();
        let mut faces = Vec::new();
        for q in quads {
            let at = positions.len() as u16;
            positions.extend_from_slice(q);
            for corners in [[0u16, 1, 2], [0, 2, 3]] {
                let [a, b, c] = corners.map(|i| Vec3::from_array(q[usize::from(i)]));
                let n = (b - a).cross(c - a).normalize();
                faces.push(face(corners.map(|i| at + i), n.to_array(), 0));
            }
        }
        mesh(positions, faces)
    }

    #[test]
    fn the_search_takes_a_sunken_face_above_within_r2_and_otherwise_the_face_below() {
        // A floor at 0 under a shelf at 1 over x 0 to 20.
        let g = quads(&[
            [[0.0, 0.0, 0.0], [40.0, 0.0, 0.0], [40.0, 40.0, 0.0], [0.0, 40.0, 0.0]],
            [[0.0, 0.0, 1.0], [20.0, 0.0, 1.0], [20.0, 40.0, 1.0], [0.0, 40.0, 1.0]],
        ]);
        let p = Vec3::new(10.0, 10.0, 0.5);
        assert_eq!(g.query(p, true).unwrap().point, Vec3::new(10.0, 10.0, 1.0));
        assert_eq!(g.query(p, false).unwrap().point, Vec3::new(10.0, 10.0, 0.0));
        assert_eq!(g.search(p, 1.0).on.unwrap().point.z, 1.0, "sunk 0.5 into the shelf, within r2");
        assert_eq!(g.search(p, 0.4).on.unwrap().point.z, 0.0, "the shelf is too far above");
        assert_eq!(g.search(Vec3::new(30.0, 10.0, 0.5), 1.0).on.unwrap().point.z, 0.0);
        assert_eq!(g.search(Vec3::new(50.0, 10.0, 0.5), 1.0), Stood::default(), "off the mesh");
    }

    /// A building's deck at 3 over the landscape at 0, its two triangles drawn in a batch whose
    /// word is `batch` and flagged `triangle`.
    fn deck(batch: u32, triangle: u16) -> Solid {
        use crate::solid::{SolidFace, SolidNode};
        let (a, b, c, d) = (
            Vec3::new(0.0, 0.0, 3.0),
            Vec3::new(10.0, 0.0, 3.0),
            Vec3::new(10.0, 10.0, 3.0),
            Vec3::new(0.0, 10.0, 3.0),
        );
        let face = |a, b, c| SolidFace {
            a,
            b,
            c,
            normal: Vec3::Z,
            triangle_flags: triangle,
            batch_flags: batch,
            surface: None,
            damage_rate: 0.0,
            skin: None,
            links: [crate::solid::NO_LINK; 3],
        };
        let centre = Vec3::new(5.0, 5.0, 3.0);
        Solid {
            centre,
            radius: 7.1,
            ground: true,
            present: true,
            mass: 0.0,
            faces: vec![face(a, b, c), face(a, c, d)],
            nodes: vec![SolidNode {
                centre,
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

    /// A flyer's walk point stands over the top of a building whichever way that face is wound
    /// (`AniMesh.dll:0x10015d77`), and over nothing of a batch flagged `0x400`.
    #[test]
    fn the_top_of_a_solid_is_its_highest_face_whichever_way_that_faces() {
        let mut g = quads(&[[[0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [20.0, 20.0, 0.0], [0.0, 20.0, 0.0]]]);
        let mut roof = deck(0, 0);
        for f in &mut roof.faces {
            (f.a.z, f.b.z, f.c.z, f.normal) = (8.0, 8.0, 8.0, -Vec3::Z);
        }
        g.solids = vec![deck(0, 0), roof];
        assert_eq!(g.solid_top(4.0, 5.0, |_| true), Some(8.0));
        g.solids[1].faces.iter_mut().for_each(|f| f.batch_flags = 0x400);
        assert_eq!(g.solid_top(4.0, 5.0, |_| true), Some(3.0));
    }

    /// A stone placed at 0.7 stands under a flyer's points at its model's own size, as far out as
    /// its scaled sphere goes (`AniMesh.dll:0x10015b60`, `0x10015ca0`), and at 1.3 no wider than
    /// its model. What is drawn, struck and pushed off is scaled.
    #[test]
    fn a_scaled_stone_stands_under_a_flyers_points_at_its_models_own_size() {
        let mut g = quads(&[[[0.0, 0.0, 0.0], [90.0, 0.0, 0.0], [90.0, 90.0, 0.0], [0.0, 90.0, 0.0]]]);
        // A flat top 20 m square and 10 up about an origin at (40, 40, 5), as its model has it.
        let origin = Vec3::new(40.0, 40.0, 5.0);
        let stone = |scale: f32| {
            let mut s = deck(0, 0);
            let [a, b, c, d] = [(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)]
                .map(|(x, y)| origin + Vec3::new(x, y, 10.0) * scale);
            for (f, [a, b, c]) in s.faces.iter_mut().zip([[a, b, c], [a, c, d]]) {
                (f.a, f.b, f.c) = (a, b, c);
            }
            (s.centre, s.radius) = (origin, 17.3 * scale);
            let n = &mut s.nodes[0];
            (n.centre, n.radius, n.scale) = (origin, 17.3 * scale, scale);
            n.pose = Some(parkan_formats::pose::Pose {
                translation: origin.to_array().map(f64::from),
                ..parkan_formats::pose::IDENTITY
            });
            s
        };
        let mut top = |scale: f32, x: f32| {
            g.solids = vec![stone(scale)];
            g.solid_top(x, 40.5, |_| true)
        };
        assert_eq!([top(1.0, 49.0), top(1.0, 51.0)], [Some(15.0), None], "as placed at 1");
        // Its top is drawn at 12, 7 m out. The sphere, 12.1, takes in all the model's 10.
        assert_eq!([top(0.7, 41.0), top(0.7, 49.0), top(0.7, 51.0)], [Some(15.0), Some(15.0), None]);
        assert_eq!([top(1.3, 49.0), top(1.3, 51.0)], [Some(15.0), None], "drawn 13 m out, at 18");
        // Smaller still, the sphere, 6.9, cuts the model's top short.
        assert_eq!([top(0.4, 46.0), top(0.4, 48.0)], [Some(15.0), None]);
    }

    /// The ground contact's query shuts out batches flagged 8 or `0x200` and triangles flagged 8
    /// (`Control.dll:0x1001a66c`-`0x1001a687`), which `AniMesh.dll`'s visit tests a batch's word
    /// and a triangle's flags against (`0x10007fdd`, `0x1000802d`): 24 level-0 faces of the
    /// install face up past 80 degrees in such a batch, the institutes' portal quads on `i09`.
    /// A lightning strike's query shuts out nothing, so it still meets them.
    #[test]
    fn the_ground_search_passes_a_doorway_or_portal_batch_and_a_strike_does_not() {
        let mut g =
            quads(&[[[-20.0, -20.0, 0.0], [40.0, -20.0, 0.0], [40.0, 40.0, 0.0], [-20.0, 40.0, 0.0]]]);
        let p = Vec3::new(5.0, 5.0, 2.5);
        g.solids = vec![deck(0, 0)];
        assert_eq!(g.search(p, 1.0).on.unwrap().point.z, 3.0, "a deck 0.5 above, within r2");
        for (batch, triangle) in [(0x8, 0), (0x200, 0), (0x108, 0), (0, 0x8)] {
            g.solids = vec![deck(batch, triangle)];
            assert_eq!(g.search(p, 1.0).on.unwrap().point.z, 0.0, "batch {batch:#x}, triangle {triangle:#x}");
            assert_eq!(g.query(p, true).map(|h| h.point.z), None, "nothing over it for the contact");
        }
        let portal = deck(0x8, 0);
        assert_eq!(portal.walk_face(p, true).map(|(_, z)| z), Some(3.0), "the strike's query takes it");
    }

    /// `Control.dll:0x1001a7bb`-`0x1001a82b`: with nothing walkable the face above is held and
    /// stood on, whatever it is; and a steep face below is stood on, its plane and its normal,
    /// without being held, so what stands on it has no parent and reads no surface.
    #[test]
    fn with_nothing_walkable_the_search_holds_the_face_above_and_stands_on_a_steep_one_below() {
        // A face at 85 degrees, rising 11.4 over x 0 to 1.
        let steep = [[0.0, 0.0, 0.0], [1.0, 0.0, 11.43], [1.0, 10.0, 11.43], [0.0, 10.0, 0.0]];
        let g = quads(&[steep]);
        let under = g.search(Vec3::new(0.5, 5.0, 0.0), 1.0);
        let hit = under.on.unwrap();
        assert!(!hit.walkable());
        assert!((hit.point.z - 5.715).abs() < 1e-2, "{}", hit.point.z);
        assert_eq!(under.held, under.on);
        let over = g.search(Vec3::new(0.5, 5.0, 10.0), 1.0);
        assert_eq!(over.on, Some(hit), "its plane is stood on from above");
        assert_eq!(over.held, None, "and nothing is held");
        // The next frame looks afresh: there is nothing to walk from, and a steep face held from
        // below ends the walk at its first look.
        assert_eq!(g.find(under.held.as_ref(), Vec3::new(0.5, 5.0, 10.0), 1.0), over);
    }

    /// Two quads of a building's floor side by side at z 0, linked across x = 10, under a storey
    /// at 2 over both; and the landscape 30 below.
    fn storeys() -> Ground {
        use crate::solid::{SolidFace, SolidNode};
        let mut g = quads(&[[
            [-20.0, -20.0, -30.0],
            [40.0, -20.0, -30.0],
            [40.0, 40.0, -30.0],
            [-20.0, 40.0, -30.0],
        ]]);
        let face = |a: [f32; 3], b: [f32; 3], c: [f32; 3], links: [u32; 3]| SolidFace {
            a: a.into(),
            b: b.into(),
            c: c.into(),
            normal: Vec3::Z,
            triangle_flags: 2,
            batch_flags: 0,
            surface: None,
            damage_rate: 0.0,
            skin: None,
            links,
        };
        let storey = |z: f32, at: u32| {
            let p = |x: f32, y: f32| [x, y, z];
            [
                face(p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), [NO_LINK, at + 3, at + 1]),
                face(p(0.0, 0.0), p(10.0, 10.0), p(0.0, 10.0), [at, NO_LINK, NO_LINK]),
                face(p(10.0, 0.0), p(20.0, 0.0), p(20.0, 10.0), [NO_LINK, NO_LINK, at + 3]),
                face(p(10.0, 0.0), p(20.0, 10.0), p(10.0, 10.0), [at + 2, NO_LINK, at]),
            ]
        };
        let centre = Vec3::new(10.0, 5.0, 1.0);
        let node = |faces: std::ops::Range<usize>, node| SolidNode {
            centre,
            radius: 12.0,
            faces,
            part: 0,
            node,
            open: false,
            pose: None,
            scale: 1.0,
        };
        g.solids = vec![Solid {
            centre,
            radius: 12.0,
            ground: true,
            present: true,
            mass: 0.0,
            faces: [storey(0.0, 0), storey(2.0, 4)].concat(),
            nodes: vec![node(0..4, 0), node(4..8, 1)],
        }];
        g
    }

    /// `Terrain.dll:0x10026340`, as `Control.dll:0x1001a627` and `0x1001ad1a` ask it: the face
    /// under a point is walked to from the one held, so a storey within the up pass's reach is
    /// not taken by a machine standing on the floor under it, and a search would take it.
    #[test]
    fn a_held_floor_is_walked_along_and_the_storey_over_it_is_not_asked() {
        let g = storeys();
        let floor = g.search(Vec3::new(2.0, 5.0, 0.5), 1.0);
        assert_eq!(floor.on.unwrap().solid, Some((0, 1)), "the floor's own second triangle");
        let to = Vec3::new(17.0, 6.0, 0.5);
        assert_eq!(g.search(to, 2.0).on.unwrap().point.z, 2.0, "a search reaches the storey 1.5 above");
        let walked = g.find(floor.held.as_ref(), to, 2.0);
        assert_eq!(walked.on.unwrap().solid, Some((0, 2)), "the walk stays on the floor, three faces on");
        assert_eq!(walked.on.unwrap().point, Vec3::new(17.0, 6.0, 0.0));
        // Past the floor's edge no face lies across, and the search takes over: the storey's edge
        // and the floor's are both within its half metre, and the one above is reached first.
        let off = g.find(floor.held.as_ref(), Vec3::new(20.3, 6.0, 0.5), 2.0);
        assert_eq!(off.on.unwrap().point.z, 2.0);
        // A start outside the held face fails it (code 0x10): the point the search took 0.3 past
        // the edge is walked from in vain.
        assert_eq!(g.walk(&off.held.unwrap(), Vec3::new(19.0, 6.0, 0.5)), None);
        // And so does a building no longer there.
        let mut gone = g.clone();
        gone.solids[0].present = false;
        assert_eq!(gone.find(floor.held.as_ref(), to, 2.0).on.unwrap().point.z, -30.0);
    }

    /// The walk looks at 24 faces and fails at the 25th (`Terrain.dll:0x10026519`), and a face
    /// past 80° ends it.
    /// A strip 100 long in 1 m quads 10 wide, at z 0, linked along it: each quad's triangles are
    /// 0-1-2, whose edge 1 is the quad's far side, and 0-2-3.
    fn strip() -> LandMesh {
        let strip: Vec<[[f32; 3]; 4]> = (0..100)
            .map(|i| {
                let (x, y) = (i as f32, 0.0);
                [[x, y, 0.0], [x + 1.0, y, 0.0], [x + 1.0, y + 10.0, 0.0], [x, y + 10.0, 0.0]]
            })
            .collect();
        let mut land = quads(&strip).land.clone();
        for i in 0..100u16 {
            let next = if i < 99 { 2 * i + 3 } else { NO_NEIGHBOUR };
            land.faces[usize::from(2 * i)].adjacency = [NO_NEIGHBOUR, next, 2 * i + 1];
            let before = if i > 0 { 2 * i - 2 } else { NO_NEIGHBOUR };
            land.faces[usize::from(2 * i + 1)].adjacency = [2 * i, NO_NEIGHBOUR, before];
        }
        land
    }

    #[test]
    fn the_walk_crosses_at_most_twenty_four_faces_and_stops_at_a_steep_one() {
        let mut land = strip();
        let g = Ground::new(land.clone());
        let start = g.search(Vec3::new(0.9, 1.0, 1.0), 1.0).held.unwrap();
        assert_eq!(start.face, Some(0));
        // Along y = 1 each quad after the first is entered by its second triangle, so the twelfth
        // quad on is the 24th face looked at and the 25th.
        assert_eq!(g.walk(&start, Vec3::new(11.9, 1.0, 1.0)).unwrap().face, Some(22));
        assert_eq!(g.walk(&start, Vec3::new(12.05, 1.0, 1.0)).unwrap().face, Some(25));
        assert_eq!(g.walk(&start, Vec3::new(12.9, 1.0, 1.0)), None);
        land.faces[7].normal = [0.99, 0.0, 0.14];
        let steep = Ground::new(land);
        assert_eq!(steep.walk(&start, Vec3::new(2.9, 1.0, 1.0)).unwrap().face, Some(4));
        assert_eq!(steep.walk(&start, Vec3::new(4.9, 1.0, 1.0)), None, "a face at 82° lies on the way");
    }

    /// A building's outer ring inside one face of the strip, x 12.05 to 12.3 and y 4 to 6, and its
    /// inner ring x 12.15 to 12.25 and y 4.5 to 5.5 a centimetre down, with the footing between.
    fn footing_in_the_strip() -> Cut {
        let ring = |x0: f32, x1: f32, y0: f32, y1: f32, z: f32| {
            vec![Vec3::new(x0, y0, z), Vec3::new(x1, y0, z), Vec3::new(x1, y1, z), Vec3::new(x0, y1, z)]
        };
        let (outer, inner) = (ring(12.05, 12.3, 4.0, 6.0, 0.0), ring(12.15, 12.25, 4.5, 5.5, -0.01));
        let flat = |r: &[Vec3]| r.iter().map(|p| [p.x, p.y]).collect::<Vec<_>>();
        let corners: Vec<Vec3> = outer.iter().chain(&inner).copied().collect();
        let band = crate::cdt::annulus(&flat(&outer), &flat(&inner))
            .into_iter()
            .map(|t| t.map(|v| corners[v]))
            .collect();
        Cut::building(flat(&outer), inner, band)
    }

    /// The insertion takes the landscape's faces the outer contour runs through out and lays in
    /// their pieces outside it, linked to each other, to the faces round them and to the footing
    /// (`Terrain.dll:0x1000bdb0`, `0x10011ec4`-`0x100125ac`, `0x100125b6`-`0x100134ee`), and the
    /// walk goes face to face over them as over any (docs/03, "Placing a building cuts the
    /// landscape"; docs/24, "Finding the ground"): a walk onto the footing counts the faces laid
    /// on its way, and one that reached the face it ends in as the 24th now meets the 25th.
    #[test]
    fn a_walk_onto_a_footing_goes_face_to_face_over_the_faces_the_insertion_laid() {
        let land = strip();
        let mut g = Ground::new(land);
        let start = g.search(Vec3::new(0.9, 5.0, 1.0), 1.0).held.unwrap();
        let to = Vec3::new(12.1, 5.0, 1.0);
        // Along y = 5 quad 12's second triangle, face 25, is the 24th face looked at.
        assert_eq!(g.walk(&start, to).unwrap().face, Some(25));
        g.set_cuts(vec![footing_in_the_strip()]);
        assert_eq!(g.walk(&start, to), None, "a piece of face 25 and a footing face: the 25th");
    }

    /// A flat 200 by 200 square at z 0 in two faces, linked across their diagonal, and a building
    /// on it: its outer ring a square of 20 about `(cx, cy)`, and its inner a square of 10 four
    /// metres down, with the footing between them.
    fn square_with_a_footing(cx: f32, cy: f32) -> (Ground, Cut) {
        let mut g = quads(&[[
            [-100.0, -100.0, 0.0],
            [100.0, -100.0, 0.0],
            [100.0, 100.0, 0.0],
            [-100.0, 100.0, 0.0],
        ]]);
        let mut land = g.land.clone();
        land.faces[0].adjacency = [NO_NEIGHBOUR, NO_NEIGHBOUR, 1];
        land.faces[1].adjacency = [0, NO_NEIGHBOUR, NO_NEIGHBOUR];
        g = Ground::new(land);
        let ring = |r: f32, z: f32| {
            vec![
                Vec3::new(cx - r, cy - r, z),
                Vec3::new(cx + r, cy - r, z),
                Vec3::new(cx + r, cy + r, z),
                Vec3::new(cx - r, cy + r, z),
            ]
        };
        let (outer, inner) = (ring(20.0, 0.0), ring(10.0, -4.0));
        let flat = |r: &[Vec3]| r.iter().map(|p| [p.x, p.y]).collect::<Vec<_>>();
        let corners: Vec<Vec3> = outer.iter().chain(&inner).copied().collect();
        let band = crate::cdt::annulus(&flat(&outer), &flat(&inner))
            .into_iter()
            .map(|t| t.map(|v| corners[v]))
            .collect();
        (g, Cut::building(flat(&outer), inner, band))
    }

    /// Every link the insertions leave is answered from the other side, and none leads to a face
    /// taken out.
    fn links_answer(g: &Ground) {
        let o = g.overlay();
        let ids = (0..g.land.faces.len()).map(FaceId::Land).chain((0..o.laid.len()).map(FaceId::Laid));
        for id in ids {
            let Some((_, _, links)) = o.read(&g.land, id) else { continue };
            for n in links.into_iter().flatten() {
                let back = o.read(&g.land, n).expect("a link to a face that is there").2;
                assert!(back.contains(&Some(id)), "{id:?} links {n:?}, which does not link it back");
            }
        }
    }

    /// The faces the outer contour runs through are taken out, their pieces outside it laid in
    /// their place and linked to each other and to the footing, and the footing's inner edges meet
    /// nothing (`Terrain.dll:0x10011ec4`-`0x100125ac`): a walk from the landscape ends on the
    /// footing's own face, one from there walks back out, and one into the inner contour fails.
    #[test]
    fn a_walk_crosses_onto_a_footing_and_off_it_and_ends_at_its_inner_contour() {
        // The ring across the diagonal: x -15 to 25, the inner -5 to 15.
        let (mut g, cut) = square_with_a_footing(5.0, 0.0);
        let before = g.search(Vec3::new(90.0, -50.0, 1.0), 1.0).held.unwrap();
        assert_eq!((before.face, before.laid), (Some(0), None));
        g.set_cuts(vec![cut]);
        assert!(g.overlay().is_gone(0) && g.overlay().is_gone(1), "both faces are cut");
        assert_eq!(g.overlay().unclosed, 0);
        links_answer(&g);
        let out = g.search(Vec3::new(90.0, -50.0, 1.0), 1.0).held.unwrap();
        let piece = out.laid.expect("the search finds a piece of the cut face");
        assert_eq!((out.face, g.overlay().laid[piece].from), (Some(0), Some(0)), "which wears face 0");
        let on = g.walk(&out, Vec3::new(20.0, 0.0, 1.0)).expect("walked onto the footing");
        let footing = on.laid.expect("a face the insertion laid");
        assert_eq!((on.face, g.overlay().laid[footing].from), (None, None), "a footing face");
        assert!((on.point.z - -2.0).abs() < 1e-4, "halfway down the band: {}", on.point.z);
        let back = g.walk(&on, Vec3::new(60.0, 90.0, 1.0)).expect("walked back off it");
        assert_eq!((back.face, back.point.z), (Some(1), 0.0), "onto a piece of face 1");
        assert!(back.laid.is_some());
        assert_eq!(g.walk(&on, Vec3::new(5.0, 0.0, 1.0)), None, "the inner contour links nothing");
        // A face held from before the building went in is taken out: the walk from it fails.
        assert_eq!(g.walk(&before, Vec3::new(80.0, -50.0, 1.0)), None);
    }

    /// A building's insertion cuts the landscape as the ones before it left it: a contour across
    /// a piece an earlier one laid takes that piece out and lays its own (docs/03, "A building is
    /// set down on the mean of its contour").
    #[test]
    fn a_later_insertion_cuts_the_pieces_an_earlier_one_laid() {
        // Both in face 1, over y = x: x -60 to -20, the first y -10 to 30, the second 50 to 90.
        let (mut g, first) = square_with_a_footing(-40.0, 10.0);
        let (_, second) = square_with_a_footing(-40.0, 70.0);
        g.set_cuts(vec![first.clone()]);
        let laid = g.overlay().laid.len();
        g.add_cut(second);
        assert!(g.overlay().laid[..laid].iter().any(|l| l.gone), "some of the first's pieces are cut again");
        assert_eq!(g.overlay().unclosed, 0);
        links_answer(&g);
        let from = g.search(Vec3::new(-55.0, 10.0, 1.0), 1.0).held.unwrap();
        assert!(from.laid.is_some_and(|i| g.overlay().laid[i].from.is_none()), "on the first footing");
        let to = g.walk(&from, Vec3::new(-55.0, 70.0, 1.0)).expect("across to the second footing");
        assert!(to.laid.is_some_and(|i| g.overlay().laid[i].from.is_none()) && to.point.z < 0.0);
    }

    #[test]
    fn the_world_box_is_the_ground_meshs_bounds() {
        let (lo, hi) = floor().world_box();
        assert_eq!((lo, hi), (Vec3::ZERO, Vec3::new(41.0, 40.0, 40.0)));
        assert_eq!(floor().bounds(), ([0.0, 0.0], [41.0, 40.0]));
    }

    #[test]
    fn the_ground_under_a_lake_is_its_bed_not_the_water() {
        let g = floor();
        let hit = g.below(30.0, 5.0, 100.0).unwrap();
        assert_eq!(hit.point.z, 0.0);
        assert!(hit.walkable());
        assert_eq!((g.water(30.0, 5.0, 0.0), g.water(30.0, 5.0, 9.0)), (Some(5.0), Some(5.0)));
        assert_eq!(g.water(5.0, 30.0, 0.0), None, "the sheet covers only the first half");
    }

    /// A lightning strike's ground query looks from the map box's floor with nothing shut
    /// out, and the landscape answers it once without the sheet and once without the bed
    /// (`Terrain.dll:0x100218de`-`0x10021b79`): the bed is the nearer to the floor.
    #[test]
    fn a_strike_over_a_lake_is_measured_to_the_bed_and_not_the_sheet() {
        // A bed at 2 under a sheet at 5 over x 0 to 20, dry ground at 3 beside it, and the
        // box's floor at 0 in a pit past x 40.
        let mut g = quads(&[
            [[0.0, 0.0, 2.0], [20.0, 0.0, 2.0], [20.0, 40.0, 2.0], [0.0, 40.0, 2.0]],
            [[0.0, 0.0, 5.0], [20.0, 0.0, 5.0], [20.0, 40.0, 5.0], [0.0, 40.0, 5.0]],
            [[20.0, 0.0, 3.0], [40.0, 0.0, 3.0], [40.0, 40.0, 3.0], [20.0, 40.0, 3.0]],
            [[40.0, 0.0, 0.0], [60.0, 0.0, 0.0], [60.0, 40.0, 0.0], [40.0, 40.0, 0.0]],
        ]);
        let mut land = g.land.clone();
        for f in 0..2 {
            land.faces[f].flags |= FLAGS_LIQUID_BED_BIT;
            land.faces[f + 2].surface |= SURFACE_WATER_BIT;
        }
        g = Ground::new(land);
        assert_eq!(g.world_box().0.z, 0.0, "the floor the strike looks from");
        assert_eq!(
            g.strike_floor(10.0, 10.0),
            Some(2.0),
            "the bed, 2 from the floor, not the sheet 5 from it"
        );
        assert_eq!(g.landscape_top(10.0, 10.0), Some(5.0), "where a ray from above meets the sheet");
        assert_eq!(g.strike_floor(30.0, 10.0), Some(3.0), "dry ground has the one face");
        assert_eq!(g.strike_floor(-5.0, 10.0), None, "off the map");
    }

    /// Each of the landscape's two passes takes the first face of the cell's run that holds
    /// the point, whichever way it lies (`0x10021cc6`-`0x100220fa`): no shipped map has two
    /// dry faces at two heights over one point (0 of 118800), so only the rule is pinned.
    #[test]
    fn a_strike_takes_the_first_face_of_the_cells_run_and_a_solids_only_if_nearer_the_floor() {
        let shelf_first = quads(&[
            [[0.0, 0.0, 1.0], [20.0, 0.0, 1.0], [20.0, 40.0, 1.0], [0.0, 40.0, 1.0]],
            [[0.0, 0.0, 0.0], [40.0, 0.0, 0.0], [40.0, 40.0, 0.0], [0.0, 40.0, 0.0]],
        ]);
        assert_eq!(shelf_first.strike_floor(10.0, 10.0), Some(1.0), "the run's first face");
        let mut g = quads(&[[[0.0, 0.0, 0.0], [40.0, 0.0, 0.0], [40.0, 40.0, 0.0], [0.0, 40.0, 0.0]]]);
        // A roof at 4 over x and y 0 to 20, and a cellar floor at −3 under the same square.
        let slab = |z: f32| {
            use crate::solid::{SolidFace, SolidNode};
            let [a, b, c, d] =
                [[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]].map(|[x, y]| Vec3::new(x, y, z));
            let face = |a, b, c| SolidFace {
                a,
                b,
                c,
                normal: Vec3::Z,
                triangle_flags: 0,
                batch_flags: 0,
                surface: None,
                damage_rate: 0.0,
                skin: None,
                links: [crate::solid::NO_LINK; 3],
            };
            let centre = Vec3::new(10.0, 10.0, z);
            Solid {
                centre,
                radius: 15.0,
                ground: true,
                present: true,
                mass: 0.0,
                faces: vec![face(a, b, c), face(a, c, d)],
                nodes: vec![SolidNode {
                    centre,
                    radius: 15.0,
                    faces: 0..2,
                    part: 0,
                    node: 0,
                    open: false,
                    pose: None,
                    scale: 1.0,
                }],
            }
        };
        g.solids.push(slab(4.0));
        assert_eq!(g.strike_floor(10.0, 10.0), Some(0.0), "a roof at 4 is farther from the floor");
        g.solids.push(slab(-0.5));
        assert_eq!(g.strike_floor(10.0, 10.0), Some(0.0), "the landscape's own answer is the floor itself");
        g.solids[1].present = false;
        g.solids[0] = slab(-3.0);
        let mut pit = quads(&[
            [[0.0, 0.0, 6.0], [40.0, 0.0, 6.0], [40.0, 40.0, 6.0], [0.0, 40.0, 6.0]],
            [[40.0, 0.0, 0.0], [60.0, 0.0, 0.0], [60.0, 40.0, 0.0], [40.0, 40.0, 0.0]],
        ]);
        pit.solids.push(slab(2.0));
        assert_eq!(
            pit.strike_floor(10.0, 10.0),
            Some(2.0),
            "a face 2 from the floor, under ground 6 from it"
        );
    }

    /// A knocked-off part's flight end asks the same vertical query from the part's own sphere
    /// centre, of the landscape and the buildings, passing a building's doorway batches
    /// (`Control.dll:0x100134c1`): the nearest face above or below wins, and over a lake the
    /// sheet is nearer than the bed from above it.
    #[test]
    fn a_flying_part_meets_the_nearest_face_over_or_under_it_and_a_lakes_sheet_from_above() {
        let mut g = quads(&[
            [[0.0, 0.0, 2.0], [20.0, 0.0, 2.0], [20.0, 40.0, 2.0], [0.0, 40.0, 2.0]],
            [[0.0, 0.0, 5.0], [20.0, 0.0, 5.0], [20.0, 40.0, 5.0], [0.0, 40.0, 5.0]],
            [[20.0, 0.0, 3.0], [40.0, 0.0, 3.0], [40.0, 40.0, 3.0], [20.0, 40.0, 3.0]],
        ]);
        let mut land = g.land.clone();
        for f in 0..2 {
            land.faces[f].flags |= FLAGS_LIQUID_BED_BIT;
            land.faces[f + 2].surface |= SURFACE_WATER_BIT;
        }
        g = Ground::new(land);
        assert_eq!(g.flight_floor(Vec3::new(10.0, 10.0, 9.0)), Some(5.0), "the sheet, from above it");
        assert_eq!(g.flight_floor(Vec3::new(10.0, 10.0, 2.5)), Some(2.0), "the bed, from under the sheet");
        assert_eq!(g.flight_floor(Vec3::new(30.0, 10.0, 9.0)), Some(3.0));
        // A roof at 8 over dry ground at 3: from 7 the roof is the nearer, from 5 the ground.
        use crate::solid::{SolidFace, SolidNode};
        let roof = |batch_flags: u32| {
            let [a, b, c, d] =
                [[20.0, 0.0], [40.0, 0.0], [40.0, 20.0], [20.0, 20.0]].map(|[x, y]| Vec3::new(x, y, 8.0));
            let face = |a, b, c| SolidFace {
                a,
                b,
                c,
                normal: Vec3::Z,
                triangle_flags: 0,
                batch_flags,
                surface: None,
                damage_rate: 0.0,
                skin: None,
                links: [crate::solid::NO_LINK; 3],
            };
            let centre = Vec3::new(30.0, 10.0, 8.0);
            Solid {
                centre,
                radius: 15.0,
                ground: true,
                present: true,
                mass: 0.0,
                faces: vec![face(a, b, c), face(a, c, d)],
                nodes: vec![SolidNode {
                    centre,
                    radius: 15.0,
                    faces: 0..2,
                    part: 0,
                    node: 0,
                    open: false,
                    pose: None,
                    scale: 1.0,
                }],
            }
        };
        g.solids.push(roof(0));
        assert_eq!(g.flight_floor(Vec3::new(30.0, 10.0, 7.0)), Some(8.0), "the roof, a metre over it");
        assert_eq!(g.flight_floor(Vec3::new(30.0, 10.0, 5.0)), Some(3.0), "the ground, two under it");
        g.solids[0] = roof(crate::solid::COLLISION_SKIPS_BATCH);
        assert_eq!(g.flight_floor(Vec3::new(30.0, 10.0, 7.0)), Some(3.0), "a doorway batch is passed");
        g.solids[0] = Solid { ground: false, ..roof(0) };
        assert_eq!(g.flight_floor(Vec3::new(30.0, 10.0, 7.0)), Some(3.0), "a unit's faces are not asked");
    }

    #[test]
    fn a_face_steeper_than_eighty_degrees_is_found_but_not_walkable() {
        let g = floor();
        let wall = g.below(40.5, 20.0, 100.0).unwrap();
        assert!((wall.point.z - 20.0).abs() < 1e-3);
        assert!(!wall.walkable());
        assert_eq!(g.below(40.5, 20.0, 10.0), None);
        assert_eq!(g.below(-1.0, 20.0, 10.0), None);
    }

    #[test]
    fn a_shot_meets_the_floor_through_the_water_and_not_from_below() {
        let g = floor();
        let s = g.segment(Vec3::new(2.0, 30.0, 20.0), Vec3::new(38.0, 1.0, -20.0)).unwrap();
        assert!(s.point.z.abs() < 1e-3 && s.node.is_none(), "{:?}", s.point);
        assert_eq!(g.segment(Vec3::new(20.0, 20.0, -5.0), Vec3::new(21.0, 20.0, 5.0)), None);
        let wall = g.segment(Vec3::new(45.0, 20.0, 20.0), Vec3::new(35.0, 20.0, 20.0));
        assert!(wall.is_none(), "the wall faces -x: a shot from +x is behind it");
    }

    /// The landscape's cell is the map's extent over the grid its square stream carries,
    /// not a constant (`Terrain.dll:0x100178e6`, `0x10017c3f`). The test floor is 41 by 40
    /// over a 4 by 4 grid.
    #[test]
    fn the_index_takes_the_maps_own_grid_and_cell() {
        let g = floor();
        assert_eq!(g.land.grid, [4, 4]);
        let [wx, wy] = g.land.cell_size();
        assert!((wx - 41.0 / 4.0).abs() < 1e-4 && (wy - 40.0 / 4.0).abs() < 1e-4, "{wx} {wy}");
        assert_eq!(g.size, [4, 4]);
        assert_eq!(g.cell, [wx, wy]);
        // The walk crosses the cells and still finds the far floor.
        let s = g.segment(Vec3::new(1.0, 1.0, 20.0), Vec3::new(39.0, 39.0, -20.0)).unwrap();
        assert!(s.point.z.abs() < 1e-3, "{:?}", s.point);
    }

    /// The sight ray's query excludes no face (`Control.dll:0x1002a68e`), where a round's
    /// excludes world flags `0x208`, the water surface among them (`0x1001da1e`). So a
    /// lake stops the sight on its sheet and lets a round through to the bed.
    #[test]
    fn the_sight_stops_on_the_water_sheet_a_round_passes_through() {
        let g = floor();
        let (from, to) = (Vec3::new(30.0, 5.0, 20.0), Vec3::new(30.0, 5.0, -20.0));
        assert_eq!(g.segment(from, to).unwrap().point.z, 0.0, "a round meets the bed");
        assert_eq!(g.segment_including_water(from, to).unwrap().point.z, 5.0, "the sight, the sheet");
        // Off the sheet the two agree.
        let (dry, down) = (Vec3::new(5.0, 30.0, 20.0), Vec3::new(5.0, 30.0, -20.0));
        assert_eq!(
            g.segment(dry, down).unwrap().point.z,
            g.segment_including_water(dry, down).unwrap().point.z
        );
    }

    /// The landscape strikes a face from behind only where its flags word carries `0x08`
    /// (`Terrain.dll:0x1001dd56`–`0x1001ddd5`), which is the water sheet and nothing else. So the
    /// sight from a lake's bed to a point above the water stops on the sheet's underside, and a
    /// segment leaving the ground from under it meets no ground face on its way out.
    #[test]
    fn the_water_sheet_is_struck_from_below_and_the_ground_is_not() {
        let g = floor();
        let (bed, above) = (Vec3::new(30.0, 5.0, 1.0), Vec3::new(30.0, 5.0, 20.0));
        let s = g.segment_including_water(bed, above).expect("the sheet's underside");
        assert!((s.point.z - 5.0).abs() < 1e-4, "{:?}", s.point);
        assert!((s.d2 - 16.0).abs() < 1e-3, "measured from the segment's own start: {}", s.d2);
        assert_eq!(g.segment(bed, above), None, "a round's test leaves the sheet out");
        // Under the dry half of the floor, up through it: the floor faces up, and is passed.
        let (under, over) = (Vec3::new(10.0, 30.0, -3.0), Vec3::new(10.0, 30.0, 20.0));
        assert_eq!(g.segment_including_water(under, over), None);
    }

    #[test]
    fn a_small_body_is_held_to_seven_and_a_half() {
        assert_eq!(contact_radius(3.0), 3.0);
        assert_eq!(contact_radius(12.0), 7.5);
        assert_eq!(contact_radius(25.0), 25.0);
    }

    /// `Control.dll:0x1001a51b`-`0x1001a58a`: the node sphere's radius is held as the body
    /// sphere's is, but only for a unit whose Type carries `0x1000000`, a robot. The L-2f's
    /// 11.65 bounds its up pass at 7.5 and `42_mons`' 29.92 is kept; the large spider `l_arah`
    /// at 29.04 is an animal, and an animal's is kept whatever it measures.
    #[test]
    fn a_robots_node_radius_is_held_like_its_body_and_an_animals_is_not() {
        assert_eq!(up_bound(1.59, true), 1.59);
        assert_eq!(up_bound(11.65, true), 7.5);
        assert_eq!(up_bound(29.92, true), 29.92);
        assert_eq!(up_bound(11.65, false), 11.65);
        assert_eq!(up_bound(29.04, false), 29.04);
    }
}
