//! A robot's shadow (docs/07-objects.md, "A robot casts a shadow on the ground under it").
//!
//! `CShade::BeginDraw` and `EndDraw` (`Terrain.dll:0x10051590`, `0x10052630`) bracket a robot's
//! draw. The robot is drawn black, from its light, into a cell of a 256-texel page; a square
//! twice its radius across, square to the light about its middle, is carried down the light onto
//! the landscape faces under its corners, cut to each face, and drawn there textured with the
//! cell, darkening the ground by the cell's alpha times a strength. Nothing here draws: the
//! caller hands the cells to the renderer and draws the laid pieces.

use glam::Vec3;
use parkan_formats::landmesh::{LandMesh, NO_NEIGHBOUR};

use crate::effects::clip_to_triangle;
use crate::ground::Ground;
use crate::hit::plane_crossing;

/// How far down the sun's light is tipped for a shadow: 0.3 taken off its direction's z
/// before it is made unit (`Terrain.dll:0x1009b358`, `0x1005104b`–`0x1005110c`).
pub const LIGHT_TIP: f32 = 0.3;
/// The page the cells are cut from, 256 texels square (`0x10050b75`–`0x10050ca6`).
pub const PAGE: usize = 256;
/// The cells: twelve of 64 texels, 0 to 11, and sixteen of 32, 12 to 27 (`0x100520c0`'s two
/// ranges, `0x10051714`–`0x100517ac`).
pub const LARGE: usize = 64;
pub const SMALL: usize = 32;
pub const LARGE_CELLS: usize = 12;
pub const CELLS: usize = 28;
/// A ray starts 4 r up the light from its corner (`0x1009b2d8`) and reaches 100 below it
/// (`0x1009b494`).
pub const RAY_START: f32 = 4.0;
pub const RAY_REACH: f32 = 100.0;
/// A hit fades by 1 − 0.0001 d² of its distance from the ray's start (`0x1009b460`).
pub const FADE: f32 = 0.0001;
/// The strength is 0.2 of the light's weight (`0x1009b4a0`).
pub const STRENGTH: f32 = 0.2;
/// A robot under this radius drops four rays; one of it or more takes the faces its sphere
/// meets (`0x1009b2c8`, `0x10052c95`–`0x10052cb6`).
pub const RAYS_UNDER: f32 = 10.0;
/// How many faces a walk round a corner face's vertex takes before it gives up (`0x1005354b`).
pub const WALK_STEPS: usize = 50;
/// `MaxShadowsQty`, the shadows a frame takes (`0x10051653`–`0x1005166a`, docs/10, "The render
/// settings").
pub const MAX_SHADOWS: usize = 20;
/// `RobShdwRefreshMask`: a robot's cell is drawn again when its stamp and the frame agree on
/// these bits (`0x100517e3`–`0x1005184b`).
pub const REFRESH_MASK: u32 = 1;
/// A cell held by nobody drawn in this many frames is free to another (`0x1005170a`).
pub const STALE_FRAMES: u32 = 6;
/// The square's corners' (u, v) across the cell, which the clipper carries along a cut
/// (`0x10053b21`–`0x10053b6b`).
pub const CORNER_UV: [[f32; 2]; 4] = [[0.0, 0.0], [0.99, 0.0], [0.99, 0.99], [0.0, 0.99]];
/// A covered texel: the robot is drawn `0xff000000` into an ARGB4444 page, alpha 15 of 15
/// (`0x100525f3`, `Ngi32.dll:0x10010820`).
pub const COVERED: u8 = 15;

/// The way the sun's main light lays a robot's shadow, and the light's weight: its direction
/// with [`LIGHT_TIP`] taken off z and made unit, and its colour's length
/// (`Terrain.dll:0x10051020`). `None` with no colour, when no light counts and the robot casts
/// nothing that frame (`0x100518f9`).
pub fn sun_way(direction: Vec3, colour: Vec3) -> Option<(Vec3, f32)> {
    let weight = colour.length();
    let way = (direction - Vec3::Z * LIGHT_TIP).normalize_or_zero();
    (weight > 0.0 && way != Vec3::ZERO).then_some((way, weight))
}

/// The square a shadow is laid with: about the robot's middle, two axes each 2 r long square
/// to the light, and the light's way back up (`0x10051c4e`–`0x10051ed5`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Square {
    pub centre: Vec3,
    pub across: Vec3,
    pub along: Vec3,
    /// Unit, pointing back at the light.
    pub toward: Vec3,
}

impl Square {
    /// The frame for a robot whose sphere is `centre`, `radius`, lit along `way`: its third
    /// axis the way negated, the first two crossed from whichever of the robot's own `axes`
    /// lies least along the light.
    pub fn new(centre: Vec3, radius: f32, way: Vec3, axes: [Vec3; 3]) -> Option<Square> {
        let toward = -way.normalize_or_zero();
        let least = axes
            .into_iter()
            .map(Vec3::normalize_or_zero)
            .filter(|a| *a != Vec3::ZERO)
            .min_by(|a, b| a.dot(toward).abs().total_cmp(&b.dot(toward).abs()))?;
        let across = least.cross(toward).normalize_or_zero() * (2.0 * radius);
        let along = toward.cross(across).normalize_or_zero() * (2.0 * radius);
        (across != Vec3::ZERO && along != Vec3::ZERO).then_some(Square { centre, across, along, toward })
    }

    /// The unit square's corners (±½, ±½, 0) through the frame (`0x100527a2`–`0x100528fa`), in
    /// the order [`CORNER_UV`] gives them.
    pub fn corners(&self) -> [Vec3; 4] {
        [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
            .map(|(x, y)| self.centre + self.across * x + self.along * y)
    }

    /// Where `p` falls across the square, 0 to 1 on each axis: the silhouette's draw maps a
    /// point through the frame's inverse and adds ½ (`Ngi32.dll:0x10010916`, `0x1001093f`).
    pub fn place(&self, p: Vec3) -> [f32; 2] {
        let d = p - self.centre;
        [
            d.dot(self.across) / self.across.length_squared() + 0.5,
            d.dot(self.along) / self.along.length_squared() + 0.5,
        ]
    }
}

/// A robot drawn black into a `size`-texel cell from its light: each of `triangles` filled
/// with [`COVERED`] over a cleared cell (`0x100520a9`, the clear with 0, and the fill at
/// `0x100525f3`). A texel is covered when its centre is.
pub fn silhouette(triangles: &[[Vec3; 3]], square: &Square, size: usize) -> Vec<u8> {
    let mut cell = vec![0u8; size * size];
    let scale = size as f32;
    for tri in triangles {
        let p = tri.map(|v| {
            let [u, w] = square.place(v);
            [u * scale, w * scale]
        });
        fill(&mut cell, size, p);
    }
    cell
}

fn fill(cell: &mut [u8], size: usize, p: [[f32; 2]; 3]) {
    let edge =
        |a: [f32; 2], b: [f32; 2], q: [f32; 2]| (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
    let area = edge(p[0], p[1], p[2]);
    if area == 0.0 || !area.is_finite() {
        return;
    }
    // The texels whose centres the triangle's box reaches, held to the cell.
    let span = |i: usize| {
        let lo = p.iter().map(|q| q[i]).fold(f32::MAX, f32::min);
        let hi = p.iter().map(|q| q[i]).fold(f32::MIN, f32::max);
        let first = (lo - 0.5).ceil().max(0.0);
        let last = (hi - 0.5).floor().min(size as f32 - 1.0);
        (first <= last).then_some((first as usize, last as usize))
    };
    let (Some((x0, x1)), Some((y0, y1))) = (span(0), span(1)) else { return };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let q = [x as f32 + 0.5, y as f32 + 0.5];
            let w = [edge(p[1], p[2], q), edge(p[2], p[0], q), edge(p[0], p[1], q)];
            if w.iter().all(|&e| e * area >= 0.0) {
                cell[y * size + x] = COVERED;
            }
        }
    }
}

/// `RobShadowSmooth`'s one pass (setting 13, 1 by default, hands the page's slot 11 a 0,
/// `Terrain.dll:0x10052687`–`0x100526f4`): every texel but the last column's and the last
/// row's becomes the mean of itself, the one to its right and the two below, worked in place
/// from the first (`Ngi32.dll:0x10024510`, each channel of the 4444 texel to the mean's floor).
pub fn smooth(cell: &mut [u8], size: usize) {
    for y in 0..size.saturating_sub(1) {
        for x in 0..size - 1 {
            let i = y * size + x;
            let sum = u16::from(cell[i])
                + u16::from(cell[i + 1])
                + u16::from(cell[i + size])
                + u16::from(cell[i + size + 1]);
            cell[i] = (sum / 4) as u8;
        }
    }
}

/// A hit's share: 1 − 0.0001 d² of its squared distance from the ray's start, held to 0..1
/// (`0x10052dbe`–`0x10052e23`).
pub fn fade(d2: f32) -> f32 {
    (1.0 - FADE * d2).clamp(0.0, 1.0)
}

/// How dark a shadow is laid: the mean of the rays' `fades` (none for a robot of radius
/// [`RAYS_UNDER`] or more, which counts as 1), times 0.2 and the light's weight, held to 1
/// (`0x10053acf`–`0x10053b1a`). No ray hit leaves it 0.
pub fn strength(fades: Option<&[f32]>, weight: f32) -> f32 {
    let mean = match fades {
        Some([]) => 0.0,
        Some(f) => f.iter().sum::<f32>() / f.len() as f32,
        None => 1.0,
    };
    (mean * STRENGTH * weight).min(1.0)
}

/// The strength on one face: times the root of the cosine between the way back to the light
/// and the face's normal (`0x10054028`–`0x100540a0`, the material's ambient alpha). A face
/// turned from the light takes none.
pub fn on_face(strength: f32, toward: Vec3, normal: Vec3) -> f32 {
    strength * toward.dot(normal).max(0.0).sqrt()
}

/// The square on one face: each corner carried down its segment, `starts[k]` to `ends[k]`,
/// onto the face's plane (`g_FastProc`'s `+0xb4`, `0x10053d63`, which meets a face from its
/// front alone), and the four cut by the face's edges (`0x100504a0`). Empty when any segment
/// misses the plane (`0x10053d78`).
pub fn on_plane(tri: [Vec3; 3], normal: Vec3, starts: [Vec3; 4], ends: [Vec3; 4]) -> Vec<(Vec3, [f32; 2])> {
    let mut polygon = Vec::with_capacity(4);
    for k in 0..4 {
        let Some(q) = plane_crossing(starts[k], ends[k], normal, tri[0]) else { return Vec::new() };
        polygon.push((q, CORNER_UV[k]));
    }
    clip_to_triangle(polygon, tri)
}

/// The landscape faces a shadow is laid on, from the face under each corner (`None` where
/// the ray met nothing): each corner's face once, and where the next corner's is another and
/// not one of its three neighbours, the faces between, by [`fan_between`]
/// (`0x10052e3a`–`0x1005392c`).
pub fn listed(land: &LandMesh, corners: [Option<usize>; 4]) -> Vec<usize> {
    let mut list = Vec::new();
    let add = |list: &mut Vec<usize>, f: usize| {
        if !list.contains(&f) {
            list.push(f);
        }
    };
    for i in 0..4 {
        let Some(a) = corners[i] else { continue };
        add(&mut list, a);
        let Some(b) = corners[(i + 1) % 4] else { continue };
        if a == b || land.faces[a].adjacency.iter().any(|&n| n != NO_NEIGHBOUR && usize::from(n) == b) {
            continue;
        }
        for f in fan_between(land, a, b).unwrap_or_default() {
            add(&mut list, f);
        }
    }
    list
}

/// The faces about one of `a`'s vertices from `a` round to `b`: from each of `a`'s edges in
/// turn, step across it, and on into each next face by the edge before the one stepped in by
/// (the table `{2, 0, 1}` at `0x1009b3a4`), which turns about the vertex that edge ends at;
/// stop on `a` again, on a missing neighbour, or after [`WALK_STEPS`]. The first walk that
/// comes to `b` gives the faces it crossed, `a` among them and `b` not
/// (`0x100533ba`–`0x10053913`).
pub fn fan_between(land: &LandMesh, a: usize, b: usize) -> Option<Vec<usize>> {
    for start in 0..3 {
        let mut crossed = Vec::new();
        let (mut cur, mut edge, mut steps) = (a, start, 0);
        let met = loop {
            if !crossed.contains(&cur) {
                crossed.push(cur);
            }
            let next = land.faces[cur].adjacency[edge];
            if next == NO_NEIGHBOUR {
                break false;
            }
            let next = usize::from(next);
            let Some(back) =
                land.faces.get(next).and_then(|f| f.adjacency.iter().position(|&n| usize::from(n) == cur))
            else {
                break false;
            };
            edge = (back + 2) % 3;
            cur = next;
            steps += 1;
            if steps == WALK_STEPS {
                break cur == b;
            }
            if cur == a {
                break false;
            }
            if cur == b {
                break true;
            }
        };
        if met {
            return Some(crossed);
        }
    }
    None
}

/// A piece of a shadow on one face: its corners with their (u, v) across the cell, and its
/// alpha.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub polygon: Vec<(Vec3, [f32; 2])>,
    pub alpha: f32,
}

/// A robot's shadow laid on the landscape (`EndDraw`): the square's four corners dropped down
/// the light to the faces under them, from [`RAY_START`] r above each to [`RAY_REACH`] below,
/// against the landscape and a liquid's sheet and nothing standing on them (the filter
/// `{2, 0, 0, 0, 0, 0x8008, 0, 0}`, `0x10052cc7`); for a robot of radius [`RAYS_UNDER`] or more
/// no ray, and every face but a bed in the squares its sphere's box on the ground reaches
/// ([`Ground::terrain_faces_in`], the landscape's `ITerrain` slot 6, `0x100539f2`). Each listed
/// face takes the square cut to it, where all four corners' segments cross its plane, at the
/// [`strength`] the rays' fades give, [`on_face`].
pub fn lay(ground: &Ground, square: &Square, radius: f32, weight: f32) -> Vec<Piece> {
    let corners = square.corners();
    let starts = corners.map(|c| c + square.toward * (RAY_START * radius));
    let ends = corners.map(|c| c - square.toward * RAY_REACH);
    let land = &ground.land;
    let (faces, strength) = if radius < RAYS_UNDER {
        let hits: [_; 4] = std::array::from_fn(|k| ground.segment_including_water(starts[k], ends[k]));
        let fades: Vec<f32> = hits.iter().flatten().map(|h| fade(h.d2)).collect();
        (listed(land, hits.map(|h| h.and_then(|h| h.triangle))), strength(Some(&fades), weight))
    } else {
        // The filter's six words are {2, 0, 0, 0, 0, 0x2000}: the landscape alone, nothing
        // required and its own mask's 0x2000, a liquid's bed, shut out, which slot 6 tests
        // against each face's flags and surface as they stand (`0x1001b352`-`0x1001b37a`).
        let c = square.centre;
        let faces = ground.terrain_faces_in([c.x - radius, c.y - radius], [c.x + radius, c.y + radius]);
        (faces, self::strength(None, weight))
    };
    faces
        .into_iter()
        .filter_map(|f| {
            let face = land.faces.get(f)?;
            let tri = face.vertices.map(|v| Vec3::from_array(land.positions[usize::from(v)]));
            let normal = Vec3::from_array(face.normal);
            let polygon = on_plane(tri, normal, starts, ends);
            let alpha = on_face(strength, square.toward, normal);
            (polygon.len() >= 3 && alpha > 0.0).then_some(Piece { polygon, alpha })
        })
        .collect()
}

/// The page's cells, who holds each and the square each was last drawn with.
#[derive(Clone, Debug, PartialEq)]
pub struct Cells {
    cells: Vec<Held>,
    frame: u32,
    taken: usize,
    seed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Held {
    owner: Option<u64>,
    age: u32,
    stamp: u32,
    square: Option<Square>,
}

/// A robot's cell this frame: which, its rectangle on the page, and whether it is drawn again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Taken {
    pub cell: usize,
    pub refresh: bool,
}

impl Default for Cells {
    fn default() -> Self {
        Self {
            cells: vec![Held { owner: None, age: 0, stamp: 0, square: None }; CELLS],
            frame: 0,
            taken: 0,
            seed: 1,
        }
    }
}

impl Cells {
    /// The end of a frame (`0x10054970`): no shadow taken yet, and every cell a frame older.
    pub fn end_frame(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        self.taken = 0;
        for c in &mut self.cells {
            c.age = c.age.saturating_add(1);
        }
    }

    /// The cell `owner` draws its shadow in this frame, a 64-texel one when `large`
    /// (`0x10051714`–`0x100517ac`, `0x100520c0`): the one it held, or a free one, or the one
    /// longest undrawn that has been so [`STALE_FRAMES`] or more; failing among the large ones,
    /// a small one undrawn a frame. `None` past [`MAX_SHADOWS`] this frame or with none free.
    ///
    /// A cell kept is drawn again only every other frame, when its stamp and the frame count
    /// agree on [`REFRESH_MASK`]; a cell new to its owner is drawn at once.
    pub fn take(&mut self, owner: u64, large: bool) -> Option<Taken> {
        if self.taken >= MAX_SHADOWS {
            return None;
        }
        let tries: &[(std::ops::Range<usize>, u32)] = if large {
            &[(0..LARGE_CELLS, STALE_FRAMES), (LARGE_CELLS..CELLS, 1)]
        } else {
            &[(LARGE_CELLS..CELLS, STALE_FRAMES), (0..CELLS, STALE_FRAMES)]
        };
        let (cell, kept) = tries.iter().find_map(|(range, stale)| self.find(owner, range.clone(), *stale))?;
        self.taken += 1;
        let refresh = !kept || self.cells[cell].stamp & REFRESH_MASK == self.frame & REFRESH_MASK;
        Some(Taken { cell, refresh })
    }

    fn find(&mut self, owner: u64, range: std::ops::Range<usize>, stale: u32) -> Option<(usize, bool)> {
        if let Some(i) = range.clone().find(|&i| self.cells[i].owner == Some(owner)) {
            self.cells[i].age = 0;
            return Some((i, true));
        }
        let free = range.clone().find(|&i| self.cells[i].owner.is_none());
        let oldest = || {
            // The last of the oldest, as the game's search takes a cell at least as old as the
            // best so far.
            range.clone().filter(|&i| self.cells[i].age >= stale).max_by_key(|&i| (self.cells[i].age, i))
        };
        let i = free.or_else(oldest)?;
        // The stamp is the C runtime's `rand()` (`0x10052180`), the MSVC sequence.
        self.seed = self.seed.wrapping_mul(214013).wrapping_add(2531011);
        let stamp = (self.seed >> 16) & 0x7fff;
        self.cells[i] = Held { owner: Some(owner), age: 0, stamp, square: None };
        Some((i, false))
    }

    /// The square cell `cell` was last drawn with.
    pub fn square(&self, cell: usize) -> Option<Square> {
        self.cells.get(cell).and_then(|c| c.square)
    }

    /// Keep the square cell `cell` is drawn with now.
    pub fn keep(&mut self, cell: usize, square: Square) {
        if let Some(c) = self.cells.get_mut(cell) {
            c.square = Some(square);
        }
    }
}

/// The page's own table of cells, each its corner `(x, y)` in texels: the `Page` record the
/// shade hands the render's slot 28 with the page (`0x100507e3`-`0x10050b32`, `0x10050ca6`),
/// 28 of a texture's own `Page` chunk's `x, width, y, height`, which `Ngi32.dll`'s page setup
/// turns into the cells' rectangles (`0x1000ff60`, by way of `0x10010310` and `0x1000f480`;
/// docs/02, "The `Page` chunk"). The twelve of 64 fill three quarters of the page, a quarter
/// at a time, and the sixteen of 32 the fourth, a 64 square at a time; each square's four go
/// down, across and back up.
const PAGE_CELLS: [(u16, u16); CELLS] = [
    (0, 0),
    (0, 64),
    (64, 64),
    (64, 0),
    (0, 128),
    (0, 192),
    (64, 192),
    (64, 128),
    (128, 0),
    (128, 64),
    (192, 64),
    (192, 0),
    (128, 128),
    (128, 160),
    (160, 160),
    (160, 128),
    (128, 192),
    (128, 224),
    (160, 224),
    (160, 192),
    (192, 192),
    (192, 224),
    (224, 224),
    (224, 192),
    (192, 128),
    (192, 160),
    (224, 160),
    (224, 128),
];

/// A cell's place on the page, `(x, y, size)` in texels, by the page's own table
/// ([`PAGE_CELLS`]).
pub fn cell_rect(cell: usize) -> (usize, usize, usize) {
    let (x, y) = PAGE_CELLS[cell.min(CELLS - 1)];
    (usize::from(x), usize::from(y), if cell < LARGE_CELLS { LARGE } else { SMALL })
}

/// A corner's (u, v) across its cell carried onto the page, as the draw rewrites a stage's
/// coordinates by its texture's cell (`Ngi32.dll:0x100075e0`).
pub fn page_uv(cell: usize, uv: [f32; 2]) -> [f32; 2] {
    let (x, y, size) = cell_rect(cell);
    let page = PAGE as f32;
    [(x as f32 + uv[0] * size as f32) / page, (y as f32 + uv[1] * size as f32) / page]
}

/// Whether a robot whose sphere stands `pixels` on the screen takes a 64-texel cell: the
/// size class `BeginDraw` asks the shade's slot 6 for (`0x10050f10`, `0x100482c0`) is the
/// robot's level ([`crate::effects::level`]), and levels 0 and 1 take the large cells, 2 and 3
/// the small (`0x100516f2`–`0x1005175d`). A robot too small to be drawn casts nothing (`None`,
/// level 8, `0x100516cf`).
pub fn large_cell(pixels: f32) -> Option<bool> {
    use crate::effects::{Arm, LEVEL_HIDDEN, level};
    match level(Arm::Robot, pixels) {
        LEVEL_HIDDEN => None,
        l => Some(l <= 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sun's main light tipped down 0.3 and made unit, its weight its colour's length.
    #[test]
    fn the_way_is_the_suns_tipped_down_and_its_weight_the_colours_length() {
        let (way, weight) = sun_way(Vec3::new(1.0, 0.0, -1.0).normalize(), Vec3::splat(1.0)).unwrap();
        let tipped = Vec3::new(std::f32::consts::FRAC_1_SQRT_2, 0.0, -std::f32::consts::FRAC_1_SQRT_2 - 0.3);
        assert!(way.distance(tipped.normalize()) < 1e-6, "{way}");
        assert!((weight - 3f32.sqrt()).abs() < 1e-6);
        assert_eq!(sun_way(Vec3::NEG_Z, Vec3::ZERO), None, "a black sun counts for nothing");
    }

    /// The square is 2 r across and square to the light about the middle, and the silhouette's
    /// mapping puts its corners at the cell's.
    #[test]
    fn the_square_is_two_radii_across_square_to_the_light() {
        let way = Vec3::new(0.3, 0.2, -1.0).normalize();
        let sq = Square::new(Vec3::new(10.0, 20.0, 5.0), 1.5, way, [Vec3::X, Vec3::Y, Vec3::Z]).unwrap();
        let c = sq.corners();
        assert!((c[0].distance(c[1]) - 3.0).abs() < 1e-5 && (c[1].distance(c[2]) - 3.0).abs() < 1e-5);
        for p in c {
            assert!((p - sq.centre).dot(way).abs() < 1e-5, "square to the light");
        }
        assert!(sq.toward.distance(-way) < 1e-6);
        let placed = c.map(|p| sq.place(p));
        let want = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        for (p, w) in placed.iter().zip(want) {
            assert!((p[0] - w[0]).abs() < 1e-5 && (p[1] - w[1]).abs() < 1e-5, "{placed:?}");
        }
    }

    /// The corners carried down the light onto a sloping face's plane and cut by its edges:
    /// over a face that holds the whole square the four come down whole, with their (u, v);
    /// over one that holds half, the cut runs along its edge and lerps the (u, v).
    #[test]
    fn the_corners_come_down_the_light_onto_a_face_and_are_cut_to_it() {
        let way = Vec3::new(0.0, 0.0, -1.0);
        let sq = Square::new(Vec3::new(0.0, 0.0, 2.0), 1.0, way, [Vec3::X, Vec3::Y, Vec3::Z]).unwrap();
        let corners = sq.corners();
        let starts = corners.map(|c| c + sq.toward * (RAY_START * 1.0));
        let ends = corners.map(|c| c - sq.toward * RAY_REACH);
        // A big face sloping up along x: z = 0.1 x.
        let big = [Vec3::new(-50.0, -50.0, -5.0), Vec3::new(50.0, -50.0, 5.0), Vec3::new(0.0, 50.0, 0.0)];
        let n = (big[1] - big[0]).cross(big[2] - big[0]).normalize();
        let laid = on_plane(big, n, starts, ends);
        assert_eq!(laid.len(), 4);
        for ((q, uv), (c, want)) in laid.iter().zip(corners.iter().zip(CORNER_UV)) {
            assert!((q.x - c.x).abs() < 1e-4 && (q.y - c.y).abs() < 1e-4, "straight down");
            assert!((q.z - 0.1 * q.x).abs() < 1e-4, "on the plane");
            assert_eq!(*uv, want);
        }
        // A face whose edge x = 0 halves the square: what is left lies on x ≥ 0, and the
        // corners on the cut take the (u, v) half way.
        let half = [Vec3::new(0.0, -50.0, 0.0), Vec3::new(50.0, 0.0, 0.0), Vec3::new(0.0, 50.0, 0.0)];
        let n = (half[1] - half[0]).cross(half[2] - half[0]).normalize();
        let laid = on_plane(half, n, starts, ends);
        assert_eq!(laid.len(), 4, "{laid:?}");
        assert!(laid.iter().all(|(q, _)| q.x >= -1e-5));
        let on_cut: Vec<_> = laid.iter().filter(|(q, _)| q.x.abs() < 1e-5).collect();
        assert_eq!(on_cut.len(), 2);
        assert!(on_cut.iter().all(|(_, uv)| (uv[1] - 0.495).abs() < 1e-4), "{on_cut:?}");
        // A face the segments reach from behind takes nothing.
        let under = [big[0], big[2], big[1]];
        let n = (under[1] - under[0]).cross(under[2] - under[0]).normalize();
        assert!(on_plane(under, n, starts, ends).is_empty());
    }

    /// A shadow fades as it rises, and a face turned from the light takes less of it.
    #[test]
    fn a_shadow_fades_with_the_drop_and_the_faces_slope() {
        assert_eq!(fade(0.0), 1.0);
        assert!((fade(50.0 * 50.0) - 0.75).abs() < 1e-6);
        assert_eq!(fade(100.0 * 100.0), 0.0);
        assert_eq!(fade(150.0 * 150.0), 0.0);
        // A robot of radius 2 on the ground: the rays start 8 up and hit about 10 down.
        let s = strength(Some(&[fade(100.0); 4]), 3f32.sqrt());
        assert!((s - 0.99 * 0.2 * 3f32.sqrt()).abs() < 1e-6, "{s}");
        assert_eq!(strength(Some(&[]), 3.0), 0.0, "no ray hit, no shadow");
        assert_eq!(strength(None, 10.0), 1.0, "held to 1");
        assert!((on_face(0.5, Vec3::Z, Vec3::Z) - 0.5).abs() < 1e-6);
        let tilted = Vec3::new(0.6, 0.0, 0.8);
        assert!((on_face(0.5, Vec3::Z, tilted) - 0.5 * 0.8f32.sqrt()).abs() < 1e-6);
        assert_eq!(on_face(0.5, Vec3::Z, Vec3::NEG_Z), 0.0);
    }

    /// The silhouette fills the texels whose centres it covers, and the smoothing pass takes
    /// each texel to the floor of its 2 × 2 block's mean, leaving the last row and column.
    #[test]
    fn the_silhouette_is_filled_black_and_smoothed_once() {
        let sq = Square::new(Vec3::ZERO, 1.0, Vec3::NEG_Z, [Vec3::X, Vec3::Y, Vec3::Z]).unwrap();
        // A square of half the cell about the middle, as two triangles.
        let q = |x: f32, y: f32| sq.centre + sq.across * x + sq.along * y;
        let tris = [
            [q(-0.25, -0.25), q(0.25, -0.25), q(0.25, 0.25)],
            [q(-0.25, -0.25), q(0.25, 0.25), q(-0.25, 0.25)],
        ];
        let mut cell = silhouette(&tris, &sq, 8);
        let covered = cell.iter().filter(|&&a| a == COVERED).count();
        assert_eq!(covered, 16, "the middle four by four");
        assert!(cell.iter().all(|&a| a == 0 || a == COVERED));
        smooth(&mut cell, 8);
        assert_eq!(cell[2 * 8 + 2], COVERED, "inside stays");
        assert_eq!(cell[8 + 1], 3, "a corner's block holds one covered texel: 15 / 4, floored");
        assert_eq!(cell[2 * 8 + 1], 7, "an edge's two");
        assert_eq!(cell[5 * 8 + 5], 3);
        assert_eq!(cell[0], 0);
    }

    /// A cell is kept by its owner and drawn again every other frame by its stamp; a new one
    /// is drawn at once, and no more than twenty are taken in a frame.
    #[test]
    fn cells_are_kept_refreshed_every_other_frame_and_capped() {
        let mut cells = Cells::default();
        let first = cells.take(7, true).unwrap();
        assert!(first.refresh && first.cell < LARGE_CELLS);
        let mut refreshed = 0;
        for _ in 0..10 {
            cells.end_frame();
            let t = cells.take(7, true).unwrap();
            assert_eq!(t.cell, first.cell, "kept");
            refreshed += usize::from(t.refresh);
        }
        assert_eq!(refreshed, 5, "every other frame");
        let small = cells.take(8, false).unwrap();
        assert!(small.cell >= LARGE_CELLS);
        for owner in 100..118 {
            assert!(cells.take(owner, false).is_some());
        }
        assert_eq!(cells.take(200, false), None, "twenty a frame");
        assert_eq!(page_uv(0, [0.99, 0.0]), [0.99 * 64.0 / 256.0, 0.0]);
    }

    /// The page's table of cells as the shade writes it (`0x100507e3`): each 2 × 2 goes down,
    /// across and back up, the large cells in three quarters of the page and the small in the
    /// fourth, and together they cover the page once.
    #[test]
    fn the_cells_lie_where_the_pages_table_puts_them() {
        assert_eq!(cell_rect(1), (0, 64, 64));
        assert_eq!(cell_rect(3), (64, 0, 64));
        assert_eq!(cell_rect(5), (0, 192, 64));
        assert_eq!(cell_rect(11), (192, 0, 64));
        assert_eq!(cell_rect(12), (128, 128, 32));
        assert_eq!(cell_rect(13), (128, 160, 32));
        assert_eq!(cell_rect(23), (224, 192, 32));
        assert_eq!(cell_rect(27), (224, 128, 32));
        let mut covered = vec![0u8; PAGE * PAGE];
        for cell in 0..CELLS {
            let (x, y, size) = cell_rect(cell);
            for v in y..y + size {
                for u in x..x + size {
                    covered[v * PAGE + u] += 1;
                }
            }
        }
        assert!(covered.iter().all(|&c| c == 1), "the 28 cells tile the page");
    }

    /// The faces between two corners' faces that are not neighbours are the fan about one of
    /// the first's vertices: each start edge walks round the vertex it ends at, and the walk
    /// round the hexagon's middle comes to the far face; the one round a rim vertex runs off
    /// the mesh.
    #[test]
    fn the_walk_lists_the_fan_round_a_vertex_between_two_corners_faces() {
        use parkan_formats::landmesh::{Face, NO_TEXTURE};
        let ring: Vec<[f32; 3]> = (0..6)
            .map(|k| {
                let a = k as f32 * std::f32::consts::TAU / 6.0;
                [10.0 * a.cos(), 10.0 * a.sin(), 0.0]
            })
            .collect();
        let positions: Vec<[f32; 3]> = std::iter::once([0.0; 3]).chain(ring).collect();
        // Face f is (0, f + 1, f + 2 wrapping): across its first edge the face before, across
        // its last the face after, and nothing across the rim.
        let faces: Vec<Face> = (0..6u16)
            .map(|f| Face {
                vertices: [0, f + 1, (f + 1) % 6 + 1],
                adjacency: [(f + 5) % 6, NO_NEIGHBOUR, (f + 1) % 6],
                flags: 0,
                surface: 0,
                tex1: 0,
                tex2: NO_TEXTURE,
                normal: [0.0, 0.0, 1.0],
                edge_twins: 0,
            })
            .collect();
        let land = LandMesh {
            normals: vec![[0.0, 0.0, 1.0]; positions.len()],
            uv1: vec![[0.0; 2]; positions.len()],
            uv2: vec![[0.0; 2]; positions.len()],
            blend: vec![1.0; positions.len()],
            positions,
            faces,
            cells: Vec::new(),
            grid: [1, 1],
            layer1: Vec::new(),
            layer2: Vec::new(),
        };
        assert_eq!(fan_between(&land, 0, 3), Some(vec![0, 1, 2]));
        assert_eq!(fan_between(&land, 3, 0), Some(vec![3, 4, 5]));
        assert_eq!(listed(&land, [Some(0), Some(0), Some(3), Some(3)]), vec![0, 1, 2, 3, 4, 5]);
        // Neighbours list nothing between them, and a corner the ray missed lists nothing.
        assert_eq!(listed(&land, [Some(0), Some(1), Some(1), None]), vec![0, 1]);
    }

    /// A robot of radius 10 or more asks no ray: the landscape hands it every face in the
    /// squares its box reaches but a liquid's bed, the water's sheet among them and whatever
    /// its height (`0x1001b100`, the filter's 0x2000), and the square lies on those its four
    /// segments all cross.
    #[test]
    fn a_large_robot_takes_every_face_of_its_squares_but_a_bed() {
        use parkan_formats::landmesh::{FLAGS_LIQUID_BED_BIT, Face, NO_TEXTURE, SURFACE_WATER_BIT};
        // Four faces over one square: the ground at 0, the water's sheet at 1, a bed at -3, and
        // a ledge 70 up, all wide enough to hold the square's middle.
        let levels = [0.0f32, 1.0, -3.0, 70.0];
        let positions: Vec<[f32; 3]> =
            levels.iter().flat_map(|&z| [[-100.0, -100.0, z], [100.0, -100.0, z], [0.0, 100.0, z]]).collect();
        let words = [(0, 0), (0, SURFACE_WATER_BIT), (FLAGS_LIQUID_BED_BIT, 0), (0, 0)];
        let faces: Vec<Face> = words
            .iter()
            .enumerate()
            .map(|(i, &(flags, surface))| {
                let v = 3 * i as u16;
                Face {
                    vertices: [v, v + 1, v + 2],
                    adjacency: [NO_NEIGHBOUR; 3],
                    flags,
                    surface,
                    tex1: 0,
                    tex2: NO_TEXTURE,
                    normal: [0.0, 0.0, 1.0],
                    edge_twins: 0,
                }
            })
            .collect();
        let land = LandMesh {
            normals: vec![[0.0, 0.0, 1.0]; positions.len()],
            uv1: vec![[0.0; 2]; positions.len()],
            uv2: vec![[0.0; 2]; positions.len()],
            blend: vec![1.0; positions.len()],
            positions,
            faces,
            cells: Vec::new(),
            grid: [1, 1],
            layer1: Vec::new(),
            layer2: Vec::new(),
        };
        let ground = Ground::new(land);
        assert_eq!(ground.terrain_faces_in([-12.0, -12.0], [12.0, 12.0]), vec![0, 1, 3]);
        // Lit from straight above, a robot of radius 12 standing on the ground: its segments run
        // from 48 over each corner to 100 under, so the ledge, 70 up, is over their starts.
        let sq =
            Square::new(Vec3::new(0.0, 0.0, 12.0), 12.0, Vec3::NEG_Z, [Vec3::X, Vec3::Y, Vec3::Z]).unwrap();
        let laid = lay(&ground, &sq, 12.0, 1.0);
        let heights: Vec<f32> = laid.iter().map(|p| p.polygon[0].0.z).collect();
        assert_eq!(heights, vec![0.0, 1.0], "the ground and the water's sheet");
        assert!(laid.iter().all(|p| (p.alpha - 0.2).abs() < 1e-6), "no ray: 0.2 × the weight");
    }

    /// A robot's level from its size on the screen: nothing under 4 pixels, a small cell
    /// under 30, a large one from 30.
    #[test]
    fn the_cells_size_follows_the_robots_size_on_the_screen() {
        assert_eq!(large_cell(3.0), None);
        assert_eq!(large_cell(10.0), Some(false));
        assert_eq!(large_cell(30.0), Some(true));
        assert_eq!(large_cell(200.0), Some(true));
    }
}
