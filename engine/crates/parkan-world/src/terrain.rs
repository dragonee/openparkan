//! A map's ground, ready to draw: level-0 geometry grouped by the pair of
//! materials a face wears, and the textures those materials name.
//!
//! See `docs/03-terrain.md`: a face's two bytes both index `Land1.wea`, whose names are
//! materials; each material's **microtexture** is track 1 of the material at the same index
//! of `Land2.wea`, drawn as a second texture stage on stream 18's coordinates and doubled
//! (render phase 9); the face's second material is drawn over its first on stream 14's alpha;
//! one level of detail is drawn, never both.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use parkan_formats::gamedir;
use parkan_formats::landmesh::{self, FLAGS_LIQUID_BED_BIT, LandMesh, NO_TEXTURE};

use crate::textures::{Look, TextureStore};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// The material's own texture's coordinates, stream 5.
    pub uv1: [f32; 2],
    /// The microtexture's, stream 18.
    pub uv2: [f32; 2],
    /// The alpha of the face's second material over its first, stream 14.
    pub blend: f32,
}

/// One material as the ground wears it: its texture, lit by its own colours.
pub type Layer = Look;

/// The landscape face flag the microtexture is drawn under (`Terrain.dll:0x1004456a`): every
/// shipped face carries it in its constant `0x600`, and a basement face's `0x300` does not.
pub const FACE_MICROTEXTURED: u16 = 0x400;

/// Faces that wear the same layer pair, as a range of `Terrain::indices`.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub start: u32,
    pub count: u32,
    /// The face's material, `Land1.wea` at its first byte.
    pub layer1: Layer,
    /// That material's microtexture: the texture of track 1 of `Land2.wea`'s material at the
    /// same index, or of its track 0 where it has one track (the manager holds a track outside
    /// a material's count to 0, `World3D.dll:0x1000322f`). `None` where none is drawn as the
    /// second stage: on water, which takes its own in [`Group::liquid_micro`], and on a face
    /// without [`FACE_MICROTEXTURED`].
    pub micro1: Option<usize>,
    /// A liquid's microtexture, which is not a second stage of the liquid's surface but an item
    /// of its own drawn over it (`Terrain.dll:0x1002b49d`): the twin material whole, its
    /// texture lit by its own colours, over every triangle of the batch and doubled into what
    /// is there, `DESTCOLOR`/`SRCCOLOR` (`CShade+0x1930`, docs/03-terrain.md, "A liquid's
    /// microtexture"). `None` on every face that is not a liquid's or does not carry
    /// [`FACE_MICROTEXTURED`].
    pub liquid_micro: Option<Layer>,
    /// The face's second material, `Land1.wea` at its second byte, drawn over the first on
    /// the vertices' [`Vertex::blend`].
    pub layer2: Option<Layer>,
    /// The second material's microtexture.
    pub micro2: Option<usize>,
    pub water: bool,
    /// A liquid's bed (face flag `0x2000`), which is not drawn while the camera is above the
    /// liquid (`Terrain.dll:0x10043c43`).
    pub bed: bool,
    /// A building's footing, stitched in where the landscape was cut away
    /// ([`crate::basement`]): the cut does not apply to it, since it is what fills the cut.
    pub basement: bool,
}

/// The box every water face lies in, at the water level (`Terrain.dll:0x10017e6e`): the
/// reflection texture covers it (docs/03-terrain.md, "The water box").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterBox {
    pub min: [f32; 2],
    pub max: [f32; 2],
    pub level: f32,
}

pub struct Terrain {
    pub land: LandMesh,
    pub vertices: Vec<Vertex>,
    /// Level 0's faces group by group, the landscape's then the footings', as [`Terrain::groups`]
    /// range them.
    pub indices: Vec<u32>,
    pub groups: Vec<Group>,
    /// The water's box, on a map with water.
    pub water: Option<WaterBox>,
    /// The outer rings of the placed buildings, across the ground, where the landscape is cut
    /// away (docs/03, "Placing a building cuts the landscape"). The band between the rings is
    /// drawn as the basement groups instead.
    pub cuts: Vec<Vec<[f32; 2]>>,
    /// The landscape square by square at both its levels, for drawing each at the one the game's
    /// draw picks ([`Levels::choose`]).
    pub levels: Levels,
    /// Every building let in so far, as the ground's insertion takes it: what the patch asks of
    /// the squares is the faces each insertion laid ([`Levels::reaches`]).
    pub inserted: Vec<parkan_sim::ground::Cut>,
}

/// The square the game's landscape draw gives level 1 from: one whose squared distance in squares
/// from the eye's is 9 or more (`Terrain.dll:0x1001c024`–`0x1001c060`).
pub const LEVEL_ONE_FROM_SQUARED: usize = 9;
/// Under this field of view every square is drawn at level 0 (`0x1001c066`–`0x1001c084`, the
/// camera's slot 17 against 0.5).
pub const LEVEL_ONE_FIELD: f32 = 0.5;

/// The landscape's squares at both levels of detail. Every square names two cells, the same
/// ground twice, and the game's landscape draw hands the cell draw one of them per square
/// (docs/03-terrain.md, "The map is stored twice"; docs/11-effects.md, "Bolts, streams and
/// fades"). A square's level-0 cell is `cells[x × down + y]` and its level-1 cell that plus the
/// square count, as all 7488 shipped squares lie.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Levels {
    /// The grid's origin, a square's size, and how many squares across and down.
    pub lo: [f32; 2],
    pub cell: [f32; 2],
    pub size: [usize; 2],
    /// Every landscape group's faces, square by square, its level-0 faces and then its level-1.
    pub indices: Vec<u32>,
    /// For each of the landscape's groups -- the first `runs.len()` of [`Terrain::groups`] --
    /// each square's two runs in `indices`, level 0's and level 1's.
    pub runs: Vec<Vec<[std::ops::Range<u32>; 2]>>,
    /// The squares a building's patch has reached, drawn at level 0 whatever their distance: the
    /// patch puts a building on a square's list (`CLadnscape::Patch`, `0x1001edae`) once one of
    /// the faces its insertion laid meets the square's box ([`Levels::reaches`]), and the draw
    /// keeps level 0 on a square whose list is not empty (`0x1001c25f`–`0x1001c29e`).
    pub patched: Vec<bool>,
}

impl Levels {
    /// The square `(x, y)` is, column by column as the map stores them.
    fn square(&self, x: usize, y: usize) -> usize {
        x * self.size[1] + y
    }

    /// The level each square is drawn at from `eye`, through a camera of field of view `field`:
    /// 1 from [`LEVEL_ONE_FROM_SQUARED`] squares' squared distance from the eye's square, 0 nearer,
    /// under [`LEVEL_ONE_FIELD`] and on a patched square.
    pub fn choose(&self, eye: [f32; 2], field: f32) -> Vec<u8> {
        let at = |a: usize| {
            let i = ((eye[a] - self.lo[a]) / self.cell[a]).floor().max(0.0) as usize;
            i.min(self.size[a].saturating_sub(1))
        };
        let (ex, ey) = (at(0), at(1));
        let mut chosen = vec![0; self.size[0] * self.size[1]];
        for x in 0..self.size[0] {
            for y in 0..self.size[1] {
                let s = self.square(x, y);
                let far = x.abs_diff(ex).pow(2) + y.abs_diff(ey).pow(2) >= LEVEL_ONE_FROM_SQUARED;
                chosen[s] = u8::from(
                    far && field >= LEVEL_ONE_FIELD && !self.patched.get(s).copied().unwrap_or(false),
                );
            }
        }
        chosen
    }

    /// The landscape's faces with each square at its `chosen` level: the indices, and each
    /// landscape group's range of them.
    pub fn compose(&self, chosen: &[u8]) -> (Vec<u32>, Vec<std::ops::Range<u32>>) {
        let mut indices = Vec::new();
        let ranges = self
            .runs
            .iter()
            .map(|squares| {
                let start = indices.len() as u32;
                for (s, runs) in squares.iter().enumerate() {
                    let run = runs[usize::from(chosen.get(s).copied().unwrap_or(0).min(1))].clone();
                    indices.extend_from_slice(&self.indices[run.start as usize..run.end as usize]);
                }
                start..indices.len() as u32
            })
            .collect();
        (indices, ranges)
    }

    /// Whether a face whose corners lie at `corners` across the ground meets square `(x, y)` as
    /// the patch asks it (docs/03-terrain.md, "Which squares a building's patch lists").
    ///
    /// The patch hands `Ngi32.dll`'s export 203, `mrnParaIntersectsPoly`, the face's three
    /// corners, the square's centre at z 0, and the reciprocals of a square's sides with 0.0001
    /// for z (`Terrain.dll:0x1001eb7c`–`0x1001ed45`); the export moves each corner to the centre
    /// and scales it so (`Ngi32.dll:0x10001cb2`–`0x10001ce9`) and asks whether the triangle
    /// meets the box from −0.5 to 0.5 on each axis, its faces included (`0x10001460`,
    /// `0x10001300`). So the box is the square's own, closed, and 10,000 tall. The centre and the
    /// scaled corners are rounded to single floats at each step as the game's are, so a face that
    /// only touches the square's edge is in or out as the rounding puts its corner.
    ///
    /// STAND-IN: docs/03-terrain.md#which-squares-a-buildings-patch-lists--read-and-measured --
    /// the single precision is the device's (*inferred*), and a face that no corner decides,
    /// none within the box and not all beyond one side, is settled exactly here, where the export
    /// settles it by its edges and the box's diagonal in floats.
    pub fn reaches(&self, corners: [[f32; 2]; 3], x: usize, y: usize) -> bool {
        let at = [x, y];
        let centre: [f32; 2] =
            [0, 1].map(|a| (at[a] as f32 * self.cell[a] + self.lo[a]) + self.cell[a] / 2.0);
        let scale: [f32; 2] = [0, 1].map(|a| 1.0 / self.cell[a]);
        let t = corners.map(|p| [0, 1].map(|a| (p[a] - centre[a]) * scale[a]));
        if t.iter().any(|p| p.iter().all(|v| v.abs() <= 0.5)) {
            return true;
        }
        if (0..2).any(|a| t.iter().all(|p| p[a] > 0.5) || t.iter().all(|p| p[a] < -0.5)) {
            return false;
        }
        // Neither: the triangle and the box share a point unless one of the triangle's edges
        // parts them.
        let t = t.map(|p| p.map(f64::from));
        let square = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]];
        let span = |points: &[[f64; 2]], n: [f64; 2]| {
            points
                .iter()
                .map(|v| v[0] * n[0] + v[1] * n[1])
                .fold((f64::MAX, f64::MIN), |(lo, hi), d| (lo.min(d), hi.max(d)))
        };
        (0..3).all(|e| {
            let (p, q) = (t[e], t[(e + 1) % 3]);
            let n = [q[1] - p[1], p[0] - q[0]];
            let ((lo, hi), (blo, bhi)) = (span(&t, n), span(&square, n));
            hi >= blo && bhi >= lo
        })
    }

    /// List every square one of `faces` reaches, the faces across the ground that the buildings'
    /// insertions laid: the patch asks each laid face of every square
    /// (`CLadnscape::Patch`, `0x1001eb1b`–`0x1001edb7`), and a square one meets lists its building.
    pub fn patch(&mut self, faces: impl IntoIterator<Item = [[f32; 2]; 3]>) {
        let squares = self.size[0] * self.size[1];
        self.patched.resize(squares, false);
        for corners in faces {
            // A face meets no square further off than one beside those its corners lie in.
            let span = |a: usize| {
                let at = |v: f32| ((v - self.lo[a]) / self.cell[a]).floor();
                let lo = corners.iter().map(|p| at(p[a])).fold(f32::MAX, f32::min) - 1.0;
                let hi = corners.iter().map(|p| at(p[a])).fold(f32::MIN, f32::max) + 1.0;
                let last = self.size[a].saturating_sub(1) as f32;
                (lo.clamp(0.0, last) as usize)..=(hi.clamp(0.0, last) as usize)
            };
            for x in span(0) {
                for y in span(1) {
                    let s = self.square(x, y);
                    if s < squares && !self.patched[s] && self.reaches(corners, x, y) {
                        self.patched[s] = true;
                    }
                }
            }
        }
    }
}

impl Terrain {
    /// Let the placed buildings into the ground: cut the landscape away inside each outer
    /// contour and stitch the footing's own faces in between the contours (docs/03,
    /// "Placing a building cuts the landscape").
    ///
    /// A footing's faces are grouped by the pair they wear, exactly as the landscape's own
    /// faces are, and drawn after them.
    pub fn place_buildings(
        &mut self,
        footings: &[crate::basement::Footing],
        store: &mut TextureStore,
    ) -> Result<()> {
        self.cuts = footings.iter().map(|f| f.outline.clone()).collect();
        self.lay(footings, store)
    }

    /// One building more let into the ground, after those already in it: the landscape cut away
    /// inside its outer contour and its footing laid there.
    pub fn let_in(&mut self, footing: &crate::basement::Footing, store: &mut TextureStore) -> Result<()> {
        self.cuts.push(footing.outline.clone());
        self.lay(std::slice::from_ref(footing), store)
    }

    /// The ground drawn as the play has cut it: every building let into the landscape beyond
    /// those already drawn, by the cut each made in the play's ground ([`Ground::cuts`]), in its
    /// order. A building made in play goes in by the same insertion as one the mission places,
    /// which cuts the landscape's drawing as it cuts the ground (docs/03, "For an engine"); after
    /// a load, so do every one the saved play had made. Whether any went in.
    ///
    /// [`Ground::cuts`]: parkan_sim::ground::Ground::cuts
    pub fn catch_up(&mut self, cuts: &[parkan_sim::ground::Cut], store: &mut TextureStore) -> Result<bool> {
        let drawn = self.cuts.len();
        for cut in cuts.iter().skip(drawn) {
            let footing = crate::basement::drawn(&self.land, cut);
            self.let_in(&footing, store)?;
        }
        Ok(cuts.len() > drawn)
    }

    /// The footings' faces, grouped by the pair they wear, after everything drawn already.
    fn lay(&mut self, footings: &[crate::basement::Footing], store: &mut TextureStore) -> Result<()> {
        // Each insertion's laid faces, its pieces and its footing, those a later one took out
        // again among them: each was asked of the squares when it was laid.
        self.inserted.extend(footings.iter().cloned().map(crate::basement::cut));
        let mut ground = parkan_sim::ground::Ground::new(self.land.clone());
        ground.set_cuts(self.inserted.clone());
        self.levels.patch(ground.overlay().laid.iter().map(|l| l.corners.map(|c| [c.x, c.y])));
        let mut buckets: BTreeMap<(u8, u8), Vec<&crate::basement::Facet>> = BTreeMap::new();
        for facet in footings.iter().flat_map(|f| f.faces.iter().chain(f.apron.iter())) {
            buckets.entry((facet.tex1, facet.tex2)).or_default().push(facet);
        }
        for ((tex1, tex2), facets) in buckets {
            let start = self.indices.len() as u32;
            for facet in &facets {
                for corner in facet.corners {
                    self.indices.push(self.vertices.len() as u32);
                    self.vertices.push(corner);
                }
            }
            // A basement face's flags are 0x300, without the microtexture's 0x400.
            let (layer1, _) = surface(&self.land, store, tex1, false)?;
            let layer2 = match tex2 {
                NO_TEXTURE => None,
                _ => Some(surface(&self.land, store, tex2, false)?.0),
            };
            self.groups.push(Group {
                start,
                count: facets.len() as u32 * 3,
                layer1,
                micro1: None,
                liquid_micro: None,
                layer2,
                micro2: None,
                water: false,
                bed: false,
                basement: true,
            });
        }
        Ok(())
    }
}

/// The material at `index` of `Land1.wea` and, where `micro`, its microtexture's material: track
/// 1 of `Land2.wea`'s material at the same index (`Terrain.dll:0x1002b4a7`, the handle
/// `index + (wear << 16)` built at `0x100445c0` with the second wear's index the landscape
/// keeps from loading `Land2.wea`, `0x10017215` → `0x10018cef`). The ground's second stage takes
/// its texture alone; a liquid's own pass takes it whole, colours and all (`0x1002b988`).
fn surface(
    land: &LandMesh,
    store: &mut TextureStore,
    index: u8,
    micro: bool,
) -> Result<(Layer, Option<Layer>)> {
    let name = land.layer1.get(usize::from(index)).cloned().unwrap_or_default();
    let look = store.look(&name)?;
    let micro = match land.layer2.get(usize::from(index)) {
        Some(twin) if micro => Some(store.look_on_track(twin, 1)?),
        _ => None,
    };
    Ok((look, micro))
}

/// The box `land`'s water faces' vertices widen from empty (`0x1001d5d0`), its corners handed
/// out at its top (`0x10022630`).
pub fn water_box(land: &LandMesh) -> Option<WaterBox> {
    let (mut min, mut max) = ([f32::MAX; 3], [f32::MIN; 3]);
    for face in land.faces.iter().filter(|f| f.is_water()) {
        for &v in &face.vertices {
            let p = land.positions[usize::from(v)];
            for a in 0..3 {
                min[a] = min[a].min(p[a]);
                max[a] = max[a].max(p[a]);
            }
        }
    }
    (min[0] < max[0] && min[1] < max[1]).then_some(WaterBox {
        min: [min[0], min[1]],
        max: [max[0], max[1]],
        level: max[2],
    })
}

/// The map directory a mission's `map_path` names: `DATA\MAPS\Tut_1\land`.
pub fn map_dir(game: &Path, map_path: &str) -> Result<std::path::PathBuf> {
    let dir = map_path.rsplit_once(['\\', '/']).map_or(map_path, |(d, _)| d);
    gamedir::resolve(game, dir).with_context(|| format!("no map directory {dir}"))
}

/// Build the ground of the map in `map_dir`, resolving its layers through `store`.
pub fn build(map_dir: &Path, store: &mut TextureStore) -> Result<Terrain> {
    let msh = gamedir::resolve(map_dir, "Land.msh").context("the map has no Land.msh")?;
    let land = landmesh::load(&msh)?;

    let vertices = (0..land.positions.len())
        .map(|i| Vertex {
            position: land.positions[i],
            normal: land.normals[i],
            uv1: land.uv1[i],
            uv2: land.uv2[i],
            blend: land.blend[i],
        })
        .collect();

    let mut buckets: BTreeMap<GroupKey, Vec<usize>> = BTreeMap::new();
    for fi in land.lod_faces(0) {
        // Every face that carries the flag takes its microtexture (`Terrain.dll:0x1004456a`): the
        // ground's as the second stage of its own surface, a liquid's as an item of its own
        // (`0x1002b49d`), which the renderer draws where the liquid is drawn as its material.
        buckets.entry(group_key(&land.faces[fi])).or_default().push(fi);
    }
    let keys: BTreeMap<GroupKey, usize> = buckets.keys().enumerate().map(|(g, &k)| (k, g)).collect();
    let mut indices = Vec::new();
    let mut groups = Vec::new();
    for ((tex1, tex2, water, bed, micro), faces) in buckets {
        let start = indices.len() as u32;
        for fi in &faces {
            indices.extend(land.faces[*fi].vertices.map(u32::from));
        }
        let (layer1, twin1) = surface(&land, store, tex1, micro)?;
        let (layer2, micro2) = match tex2 {
            NO_TEXTURE => (None, None),
            _ => {
                let (look, twin) = surface(&land, store, tex2, micro && !water)?;
                (Some(look), twin.and_then(|t| t.still.texture))
            }
        };
        let (micro1, liquid_micro) =
            if water { (None, twin1) } else { (twin1.and_then(|t| t.still.texture), None) };
        groups.push(Group {
            start,
            count: faces.len() as u32 * 3,
            layer1,
            micro1,
            liquid_micro,
            layer2,
            micro2,
            water,
            bed,
            basement: false,
        });
    }
    let water = water_box(&land);
    let levels = levels(&land, &keys);
    Ok(Terrain { land, vertices, indices, groups, water, cuts: Vec::new(), levels, inserted: Vec::new() })
}

/// The pair, liquid, bed and microtexture flags a face's group is keyed by.
type GroupKey = (u8, u8, bool, bool, bool);

fn group_key(f: &landmesh::Face) -> GroupKey {
    (f.tex1, f.tex2, f.is_water(), f.flags & FLAGS_LIQUID_BED_BIT != 0, f.flags & FACE_MICROTEXTURED != 0)
}

/// `land`'s squares at both levels, each face filed under the landscape group `groups` gives its
/// key; level 1 wears no key level 0 does not, on any of the 33 maps, and a face of one would be
/// left out.
fn levels(land: &LandMesh, groups: &BTreeMap<GroupKey, usize>) -> Levels {
    let size = [land.grid[0].max(1), land.grid[1].max(1)];
    let squares = size[0] * size[1];
    let (lo, _) = land.bounds();
    let own = land.cell_size();
    let mut levels = Levels {
        lo: [lo[0], lo[1]],
        cell: [0, 1].map(|a| if own[a] > 0.0 { own[a] } else { 1.0 }),
        size,
        indices: Vec::new(),
        runs: vec![Vec::with_capacity(squares); groups.len()],
        patched: vec![false; squares],
    };
    if land.cells.len() < 2 * squares {
        // A map whose cells do not name a pair per square has no levels to choose between.
        levels.runs = Vec::new();
        return levels;
    }
    let mut filed: Vec<Vec<[Vec<u32>; 2]>> = vec![vec![[Vec::new(), Vec::new()]; squares]; groups.len()];
    // The cells name level 0's squares, then level 1's.
    for (level, cells) in land.cells[..2 * squares].chunks_exact(squares.max(1)).enumerate() {
        for (s, cell) in cells.iter().enumerate() {
            let run = usize::from(cell.first)..usize::from(cell.first) + usize::from(cell.count);
            for f in land.faces.get(run).unwrap_or_default() {
                if let Some(&g) = groups.get(&group_key(f)) {
                    filed[g][s][level].extend(f.vertices.map(u32::from));
                }
            }
        }
    }
    for (g, squares) in filed.into_iter().enumerate() {
        for [zero, one] in squares {
            let at = levels.indices.len() as u32;
            let mid = at + zero.len() as u32;
            levels.indices.extend(zero);
            levels.indices.extend(one);
            levels.runs[g].push([at..mid, mid..levels.indices.len() as u32]);
        }
    }
    levels
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 4 × 4 grid of 10 m squares, one group whose square `s` holds the index `10 s` at level 0
    /// and `10 s + 1` at level 1.
    fn grid() -> Levels {
        let mut levels = Levels { lo: [0.0, 0.0], cell: [10.0, 10.0], size: [4, 4], ..Default::default() };
        let mut runs = Vec::new();
        for s in 0..16u32 {
            let at = levels.indices.len() as u32;
            levels.indices.extend([10 * s, 10 * s + 1]);
            runs.push([at..at + 1, at + 1..at + 2]);
        }
        levels.runs = vec![runs];
        levels.patched = vec![false; 16];
        levels
    }

    #[test]
    fn a_square_is_drawn_at_level_one_from_three_squares_off_the_eyes() {
        let mut levels = grid();
        let square = |x: usize, y: usize| x * 4 + y;
        let chosen = levels.choose([5.0, 5.0], 1.3);
        assert_eq!(chosen[square(0, 0)], 0, "the eye's own");
        assert_eq!(chosen[square(2, 2)], 0, "8 squared squares off");
        assert_eq!(chosen[square(3, 0)], 1, "9 off");
        assert_eq!(chosen[square(0, 3)], 1, "9 off, the other way");
        assert_eq!(chosen[square(3, 3)], 1);
        assert!(levels.choose([5.0, 5.0], 0.4).iter().all(|&l| l == 0), "a narrow field draws level 0");
        // The eye off the map is held to it.
        assert_eq!(levels.choose([-50.0, -50.0], 1.3), chosen);
        levels.patched[square(3, 3)] = true;
        assert_eq!(levels.choose([5.0, 5.0], 1.3)[square(3, 3)], 0, "a patched square");
        let (indices, ranges) = levels.compose(&chosen);
        assert_eq!(ranges, vec![0..16]);
        assert_eq!(indices[square(0, 0)], 0);
        assert_eq!(indices[square(3, 3)], 10 * square(3, 3) as u32 + 1);
    }

    #[test]
    fn a_laid_face_patches_every_square_whose_closed_box_it_meets() {
        // 10 m squares from the origin: square (1, 1) runs from 10 to 20 on both axes.
        let mut levels = grid();
        assert!(levels.reaches([[12.0, 12.0], [13.0, 12.0], [12.0, 13.0]], 1, 1), "within it");
        assert!(levels.reaches([[0.0, 0.0], [40.0, 0.0], [0.0, 40.0]], 1, 1), "over it, no corner in");
        assert!(levels.reaches([[5.0, 15.0], [25.0, 14.0], [25.0, 16.0]], 1, 1), "across it, no corner in");
        // A corner on its edge is in it: the box is closed.
        assert!(levels.reaches([[20.0, 15.0], [25.0, 15.0], [25.0, 18.0]], 1, 1), "a corner on its edge");
        assert!(levels.reaches([[5.0, 15.0], [10.0, 12.0], [10.0, 18.0]], 1, 1), "an edge along its own");
        assert!(!levels.reaches([[21.0, 15.0], [25.0, 15.0], [25.0, 18.0]], 1, 1), "beside it");
        // Beyond a corner of the box, though no one side has the three corners beyond it.
        assert!(!levels.reaches([[21.0, 30.0], [30.0, 21.0], [30.0, 30.0]], 1, 1), "off its corner");
        assert!(levels.reaches([[15.0, 22.0], [22.0, 15.0], [30.0, 30.0]], 1, 1), "over its corner");
        // A face lying in square (1, 1) with an edge on the line x = 20 reaches square (2, 1) too.
        levels.patched = vec![false; 16];
        levels.patch([[[15.0, 12.0], [20.0, 12.0], [20.0, 18.0]]]);
        let listed: Vec<usize> = (0..16).filter(|&s| levels.patched[s]).collect();
        assert_eq!(listed, vec![levels.square(1, 1), levels.square(2, 1)]);
    }

    #[test]
    fn a_map_path_names_its_directory() {
        let dir = std::env::temp_dir().join("parkan-map-dir-test/DATA/MAPS/Tut_1");
        std::fs::create_dir_all(&dir).unwrap();
        let game = dir.parent().unwrap().parent().unwrap().parent().unwrap();
        assert_eq!(map_dir(game, "DATA\\MAPS\\Tut_1\\land").unwrap(), dir);
    }
}
