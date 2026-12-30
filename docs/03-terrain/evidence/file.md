# Evidence: the map file

What [file.md](../file.md) rests on, under the same headings. Addresses with no
module are `Terrain.dll`'s. Measurements are over all 33 maps unless they say
otherwise, and most are re-derived by `openparkan verify`.

## What is in a map's folder

Each of the 33 directories under `DATA/MAPS/` holds one map:

```
DATA/MAPS/SC_3/
  Land.msh    NRes, 9 members  — the terrain mesh
  Land.map    NRes, 1 member   — 'ArealMap', the AI's map of the ground
  Land1.wea   text             — the materials a face names
  Land2.wea   text             — index for index, the materials their microtextures come from
```

`Land.map` is read in [08-arealmap.md](../../08-arealmap.md).

`Land.msh` is an NRes archive whose members all share the name `Land`; the
numeric **type id acts as a stream selector**. Every stream is a flat array
indexed by vertex or by face, but for the two of the grid.

### Streams

| Type | Stride | Indexed by | Contents |
|---|---|---|---|
| 3 | 12 | vertex | position, `float32` x/y/z — **Z is up** |
| 4 | 4 | vertex | normal, `int8` x/y/z ÷ 127, plus one padding byte |
| 5 | 4 | vertex | the material's UV, `uint16` pair, 1024 to one turn of the texture |
| 18 | 4 | vertex | the microtexture's UV, same encoding |
| 14 | 4 | vertex | alpha of a face's second material, `float32` in 0..1 |
| 21 | 28 | face | the face record, below |
| 11 | 4 | face | `(face index, flags)` |
| 2 | 68 | cell | the spatial index: 8 bbox corners, then a box and a face run per cell |
| 1 | 38 | square | the square table over those cells |

### The `.wea` name tables

A `.wea` file is a whitespace-delimited count followed by `index name` pairs:

```
5
0 B_S0
1 L04
2 L00
3 WATER_BOT
4 WATER
```

**Both bytes of face field 2 index `Land1.wea`.** `Land2.wea` is the same
length on all 33 maps and names, index for index, the material each
`Land1.wea` material takes its **microtexture** from
([The microtexture is `Land2.wea`'s](drawing.md#the-microtexture-is-land2weas)).
That the high byte does not index it
[the faces themselves show](#a-faces-second-material).
The same format is reused for mission skyboxes (`sky.wea` lists
`ENV_NEBULA_0`, `ENV_STARS`, `ENV_SUN_3`, `ENV_MOON`, …).

Most names resolve to entries in `Textures.lib` (`L04` → member `L04.0`).
Eight do not — `WATER`, `WATER_M`, `WATER_BOT`, `B_S0`, `B_MTP_01`,
`ENV_NLAVA`, `ENV_NLAVA_M`, `ENV_LAVA_BOT` — because the names are materials' and
not textures' ([Terrain layers name materials](#terrain-layers-name-materials-not-textures)).

### Usage

```
uv run openparkan maps
uv run openparkan heightmap SC_3 --out sc3.png
uv run openparkan viewer SC_3 Tut_1 --out viewer.html
```

The first lists every map with its size and its counts of vertices and triangles, the
second renders one from above, the third builds a page that shows them in 3D.

## How big a map is, and which way is north

### Scale

Maps are square, 798 to 4192 world units on a side (`41`, `Net_4_04`), with 3051 to
13869 vertices and 3174 to 10546 triangles (*measured* over the 33, `openparkan maps`). The
largest a mission with a hero is played on is `Mission.03.bis`, 2994 a side. It is a coarse adaptive mesh — roughly one triangle
per 35 × 35 units on SC_3 — not a regular heightfield grid.

### The strongest check: the game's own art

`ui/minimap.lib` contains a pre-rendered minimap for each map. Rasterising our
parsed terrain to a heightmap and correlating it against that shipped image
gives:

| Map | Pearson r |
|---|---|
| SC_3 | +0.883 |
| Tut_1 | +0.927 |
| ILKON | +0.965 |
| K1F | +0.901 |

For SC_3, the seven wrong flip/rotate orientations score +0.205 to +0.402, so
the match is unambiguous and it also fixes the convention: **minimaps are
stored top-down (screen order) while the world has +Y running north.**

## What a triangle records

### The face record (28 bytes, 14 × uint16)

| Field | Meaning |
|---|---|
| 0 | flags over a constant `0x600`; `0x004` a second layer, `0x008` water (**1544**, `0x0608`), `0x2000` a liquid bed |
| 1 | surface bitfield; bit **`0x02`** marks water, bit `0x10` is clear on lava |
| 2 | lo byte = the face's material, hi byte = a second material drawn over it (`0xFF` = none); both index `Land1.wea` |
| 3 | always `0xFFFF` |
| 4, 5, 6 | vertex indices |
| 7, 8, 9 | adjacent face across each edge (`0xFFFF` = mesh boundary) |
| 10, 11, 12 | the face's own normal, `int16` over 32767 |
| 13 | the winged-edge link: three 2-bit edge codes |

Each row is established in the sections below.

### How each of these was established

Structural fields are easy to assert and hard to prove. These are the checks
that actually pin them down, all of them in `openparkan/verify.py`:

**Fields 4–6 are vertex indices.** Across all 33 maps every value lands inside
the vertex array, no triangle is degenerate, and the referenced set covers
100% of vertices with none left over.

**Fields 7–9 are face adjacency.** On SC_3, 13556 of 13803 slots hold a valid
face index and the other 247 are exactly `0xFFFF`; nothing else appears. The
decisive check is mutuality: **for all 33 maps, whenever face A names B as a
neighbour, B names A back.** A field that satisfies that is not a coincidence.

**Stream 4 is a normal, not a colour.** Reading the three bytes as *signed* and
dividing by 127 yields a unit vector at every vertex of every map — worst
deviation from unit length **0.0133**. Nothing but a normal does that.

### The face record's last unread fields

**Fields 10, 11 and 12 are the face's own normal**, `int16` over 32767 — the
same fixed point a mesh pose key uses for its quaternion. They are unit length
on **275881 of the 275882** faces and point the same way as the cross product
of the triangle on **275877**, so flat shading needs no cross product and the
winding is confirmed a third time. `LandMesh.face_normal` carries them.

**Field 0 is a bitfield over a constant `0x600`**, and three of its bits are
named. `0x008` marks water ([How water is marked](#how-water-is-marked)), and
`0x2000` the bed under a liquid ([The bed beneath a
liquid](#the-bed-beneath-a-liquid)). `0x004` marks a face that
carries a **second texture layer**: it is set on exactly the **32450** faces
whose layer-2 index is not `0xFF` and on none of the other 243432. So a face
says twice that it has a second layer — in its flags and in its texture word —
and three of the field's values fall out: `1536` is the base,
`1540` adds the second layer, `1544` adds water.

### Field 13 is the winged-edge link

Three 2-bit codes packed low to high, one per edge. Edge `e` reads
`(field13 >> 2e) & 3`, and the code is **the index of the matching edge back
in the neighbouring face** — so a walker crossing an edge arrives knowing
which edge it came in by, without searching the neighbour's three. Code 3
means there is no neighbour.

It holds on **817150 of 817150** shared edges across the 33 maps, and the
no-neighbour code agrees with the adjacency field on all **827646** edge
slots. The field's range is the confirmation: 63 would be a face with all
three edges free, and **no map has one** — 265635 faces have no free edge,
9998 have one and 249 have two.

That is a winged-edge structure, and the engine names it — `Terrain.dll`
carries `CTerrain::FindFaceInWing`. The code was found in the building-
insertion path: at `Terrain.dll:0x1000c309` the engine sets an edge's
adjacency to `0xFFFF` and immediately writes 3 into that edge's slot, through
three branches that mask `0xFC`, `0xF3` and `0xCF` — a byte written as three
2-bit fields, indexed by the same 0/1/2 that indexes adjacency.

### Face field 13 is not a patch id

Taken as a single number, the last word of the face record has the range of a
patch or sector id (0..62, about 57 distinct values per map). It is not one:
it is the [winged-edge link](#field-13-is-the-winged-edge-link), three numbers in
one. Grouping faces by it gives
regions that **span the whole map**:
only 25 of 348 groups across six maps are even 20% tighter than a random
subset of the same size, and the median group covers 100% of the map either
way.

It is also interleaved in face order rather than run-length, does not
determine the texture pair or the surface word, and does not track elevation.
Its groups are wildly uneven — 1, 2, 4 and 384 faces on SC_3. So field 13 is
not what a renderer would cull by — but the map does carry a grid, in
[stream 2](#streams-1-and-2-are-the-maps-own-spatial-index), which is.

### What fparkan's notes add, and what they do not

[fparkan](https://fparkan.popov.link/) publishes its own reverse-engineering
of the same engine. Its *documentation* — not its source; see
[09-method.md](../../09-method.md) — was read for two bits, the surface word's
`0x10` and the draw order's bit 7, and
it does not name either. What it does give is a **frame**, and everything
below was re-checked against the install before it was written down.

- The surface word is a **16-bit compaction of a 32-bit engine mask**, with a
  documented bit-for-bit mapping. The `0x10` ([How lava is
  marked](#how-lava-is-marked)) is the engine's full
  mask bit `0x00001000`, and its `0x02` is full `0x00000008`. Neither is
  named there either. The compact word takes exactly two bits across the
  library: 0 on 27538 faces, 2 on 2712, 16 on 244714 and 18 on 918.
- Beside it the engine packs a **six-bit class** from six more mask bits —
  and **field 13 is exactly six bits wide**: every one of the 275882 faces
  holds a value below 64, the largest 62. But its six bits are
  three 2-bit edge codes, the [winged-edge link](#field-13-is-the-winged-edge-link),
  and not six flags; its groups have no
  reason to be spatial or to track a material.

Two places where the reading here goes further. fparkan leaves the face
record's last eight bytes uninterpreted; six of them are the face's own
normal, checked above. And it describes stream 11 only as "cell accelerator
data" with no semantics; it is the draw order, and its `0x10` opens a batch —
both checked on all 275882 faces.

## Water, lava and what lies under them

### How water is marked

**Water is marked by bit `0x02` of field 1 — and field 1 is a bitfield, not an
enum.** The obvious reading, an enum, is wrong:
the observed values are 0, 2, 16 and 18, so testing `field1 == 2` silently
misses every water face that also carries bit 16, and holds on only 5 of the
33 maps. Testing `field1 & 2` matches the water faces **exactly on all 33
maps** — 3630 faces across the 11 maps that have any.

Three independent signals agree on every map, which is what makes this solid:

- `field1 & 0x02` is set,
- field 0 equals `1544` — an entirely separate marker, same face set,
- the layer-1 texture index resolves through `Land1.wea` to `WATER`,
  `WATER_M`, `ENV_NLAVA` or `ENV_NLAVA_M`.

And the geometry corroborates it: on all 11 maps with water, every water
vertex shares a single Z — a perfectly flat plane (z = 54.90 on SC_3, spread
`0.000000`). The faces textured `WATER_BOT` are the lowest terrain on the map,
sitting under it.

### The bed beneath a liquid

`0x2000` marks the **bed beneath a liquid**: it is set on exactly the **6102**
faces whose layer-1 material is `WATER_BOT` or `ENV_LAVA_BOT`, and on no other
face of any map. So the ground under a lake says so itself — the third way a
map marks its liquids, beside the surface bit and the flags value 1544.

### How lava is marked

Field 1, the surface word, has two bits in use, and the second one is
**lava**. Bit `0x10` is clear on lava and on the bed beneath it, and set on
everything else: on the **29 of 33 maps that set the bit anywhere**, the faces
carrying it clear are *exactly* the faces whose layer-1 material names lava —
all **6711** of them across the library, surfaces and beds alike, with no
exception on any map. The other four files never set it and contain no lava,
so `LandMesh.marks_lava` asks first; on those a clear bit means nothing.

**The count has to be made map by map.** Pooled, the bit is set on about 95% of
faces and clear on the rest in connected regions, tracking none of slope,
elevation, material, level of detail, map edge, duplication between levels, or
coverage by the navigation mesh. The four files that never set the
bit contribute 23539 clear faces with no lava under them, which buries the
6711 that carry the signal. Per map the correspondence is exact.
Two of the four, `SC_1` and `Net_4_01`, are the same file under two names.

### What a liquid's material gives it

Two things follow from the names being
[materials'](#terrain-layers-name-materials-not-textures):

- **Water is animated.** `WATER_M` is a ten-key animation, `WATER0.0`
  through `WATER9.0`, all palettised 64x64 ripple patterns.
- **Water is blue because its material is.** The texture is neutral grey; the
  colour is the material's `#4d6aff` diffuse, which multiplies it.

**Water is opaque**, and so is every other layer:
[The ground draws opaque](water.md#the-ground-draws-opaque). The
`WATER_BOT` bed beneath it is not a hint that a lake is see-through; it is
what the camera sees from under the water, and what the reflection would show
if the lake were drawn from below ([Water reflects](water.md#water-reflects)).
The HTML viewer draws its lakes see-through anyway, which is a viewer's
licence rather than a reading.

**The layer-1 material is also the ground a unit feels.** Its `MAT0` class
byte is the surface id and its dword a damage rate. `WATER_BOT` and
`ENV_LAVA_BOT` are surface 1 at 10000 hit points a second, so every liquid-bed
face (flag `0x2000`) is lethal ground; `WATER` is surface 7 and `ENV_NLAVA` is
unset. A face whose normal z is not above 0.173648 — steeper than 80° — is
never taken as ground. See
[24-motion](../../24-motion/evidence/ground.md#finding-the-ground).

## The ground's textures

### Terrain layers name materials, not textures

`Land1.wea` and `Land2.wea` hold **material** names, and they go through
`Material.lib` exactly as a model's wear does. That is what makes the eight
names [with no texture of their own](#the-wea-name-tables) resolve: `WATER` is not in
`Textures.lib`, but the material of that name points at `WATER0.0`, `B_S0`
points at `B_FOUND.0` and `ENV_NLAVA` at `LAV00.0`. All **270 layer names
across the 33 maps** reach a texture this way, against 193 by direct lookup.

### The UV unit is 1024

Status: *read*, and *measured*.

`Terrain.dll` keeps one constant for every `uint16` texture coordinate it
expands, 1 ÷ 1024 (`0x10035070` stores it at `0x100a5c6c` from the 1024.0 at
`0x1009a950`), and each of the eight strided expansions scales the cell's
width and height by it before it multiplies a coordinate
(`0x10038876`–`0x1003889d` and its seven likes). The landscape's own face
query makes its float coordinates the same way (`0x1001ae50`, the constant at
`0x100a5a04` from `0x100227cf`). An object mesh's are over 1024 too
([07-objects](../../07-objects/evidence/materials.md#texture-coordinates-and-cells)).

*Measured* on the 33 maps, the gradient of each stream across a face in
`uint16` a world unit:

- **stream 18 is 51.2 on every map** (51.19 to 51.20). At 1024 to the turn
  that is 0.05 a world unit, one turn in **20 units** — and 0.05 is the
  compiled value of the setting `MicroTexScale`, which nothing reads at run
  time ([10-sky](../../10-sky/evidence/colour-and-fog.md#the-render-settings)): the scale is baked into
  the stream. The values wrap at 65536, which is 64 whole turns, so the wrap
  does not show;
- **stream 5 varies by map**, one turn in 70 to 512 units. By the median over each
  map's level-0 faces, which u and v agree on to 0.2 of a unit:

  | a turn, units | maps | which |
  |---:|---:|---|
  | 70 | 2 | 11, 41 |
  | 128 | 2 | `FINAL`, `INTRO` |
  | 170 | 2 | 31, 32 |
  | 180 | 1 | `K1F` |
  | 200 | 8 | `SC_3`, `KM_2`, `KM_4`, `KM_5`, `ILKON`, `Tut_4`, 23, 42 |
  | 250 | 1 | `Net_6_01` |
  | 256 | 11 | `KM_6bis` (*The Last Bastion*), `K3M4`, `C4M1`, `Mission.03.bis`, `PROL`, `SC_1`, `AutoMAP`, `Tut_1`, `Tut_2`, `Net_2_07`, `Net_4_01` |
  | 300 | 2 | `Net_2_01`, `Net_4_02` |
  | 512 | 4 | `KM_14`, `Tut_3`, `Net_4_03`, `Net_4_04` |

So a ground material's own texture is a **large** one — a 256-pixel image
across a couple of hundred units on most maps, about a texel a unit — and the fine grain
comes from the microtexture over it. The recordings show the same broad
shapes ([Beside a recording](drawing.md#beside-a-recording)).

### Stream 5 lies flat over the world

**Stream 5 is the material's UV, laid flat over the world.** Correlation of
the u component against world X is `+1.000` and of v against world Y is
`−1.000`, to three decimal places, and on SC_3 the ratio `u16 / X` tops out at
exactly 5.12. The data cannot tell one unit from another, 256 from any other;
the binary's is **1024**
([The UV unit is 1024](#the-uv-unit-is-1024)): 5.12 is
1024/200, and SC_3's ground texture turns once in **200** world units.
Reconstructing `u = x/200` and `v = (maxY − y)/200` leaves a worst-case
residual of 0.001 of a turn over the whole map.

<a id="the-second-texture-layer"></a>

### A face's second material

Status: *read*, and *measured*.

A face names two materials — the low and high bytes of face word 2 — and
between 8% and 30% of a map's faces carry the second; 32450 of 275882 across
all 33 maps.

**The second is drawn over the first, on stream 14's alpha.** `CShade`'s cell
draw builds one item for the face's first material and, where the second byte
is not `0xFF` (`0x100445d1`–`0x100445e4`), hands it to `0x1002c000`
(`0x10043aef`), which makes a copy of the item — the same vertices, normals
and both coordinate streams (`0x1002c02d`–`0x1002c044`) — with:

- the material at the **second byte's index in the same manager**, track 0
  (`0x1002c094`–`0x1002c0ba`; the manager is the one the landscape's own draw
  hands the shade, loaded from `Land1.wea`, `0x1001b937`);
- blend mode `CShade+0xbf0`, which is translate index 1, mode 4:
  `SRCALPHA`/`INVSRCALPHA` (`0x1002c0d7`, [The ground draws opaque](water.md#the-ground-draws-opaque));
- alpha mode 2 (`0x1002c0f2`), in which the shade makes a vertex's alpha the
  material's ambient alpha times the item's alpha stream
  ([10-sky](../../10-sky/evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)),
  and the alpha stream is **stream 14** (the record's pair at `+0x58`,
  `0x100449e5`–`0x100449fa`);
- and a place in the queue's layer 2 (`0x1002c170`), after layer 0 where the
  first item goes, whose own alpha stream is then taken away (`0x1002c182`).

So the ground is `mix(first, second, stream 14)`: the first material opaque,
the second over it. The stream is exactly 1.0 on all 258046 vertices no
two-material face touches (*measured*), which taken alone would fit the reverse,
stream 14 as the weight of the first material.

*Measured*, and it settles without the binary both which material the stream
weighs and which table the second byte indexes: take every edge a
two-material face shares with a one-material face, at the fine level of all
33 maps — **15011** of them. On **7554** both ends carry 1.0 and the
neighbour's material is the face's **second** byte; on **7436** both carry
0.0 and the neighbour's material is its **first**; 21 are neither. So 1.0 is
the second material whole, where the face meets ground that wears it, and the
second byte names the same table the first does: all **17641** second bytes
of the fine level lie inside `Land1.wea`. (A vertex on such an edge is stored
twice, once for each side, which is how "1.0 on every vertex no two-material
face touches" and "0.0 at a patch's edge" are both true.)

## The grid of squares

### Streams 1 and 2 are the map's own spatial index

Two streams, and together they are a **flat grid with a per-square list** —
not the quadtree the 4x size step between the small and large maps suggests.
There is no hierarchy in either.

#### Stream 1: the square table

One 19-`uint16` record per grid square: four words of header, then room for
**15 cell indices** with `0xFFFF` for an empty slot. It divides exactly on all
33 maps — 64 records for the 8 x 8 maps, 256 for the 16 x 16.

Every square uses **exactly two** of its fifteen slots, all 7488 of them, and
they are its own two: square `i` names cells `i` and `squares + i`, and that
pair always shares a bounding box. The other thirteen slots are a capacity the
shipped data never needs.

The four header words are `0, 0xFFFF, 0, 0` on every one of the 7488 records,
so nothing in the data tells them apart. `0xFFFF` is this format's usual
"none", as it is for a face's neighbour and a node's slot.

#### Stream 2: the cells

96 bytes of header — **the eight corners of the mesh's bounding box**,
exactly — then 44 bytes that are zero on every map, then one 68-byte record
per cell:

```
uint16   first        the first face of this cell's run
uint16   count        how many
float32  0
float32  min[3]       the cell's box
float32  max[3]
float32  centre[3]
float32  radius       of the sphere around the box
float32  0 x5
```

It **parses with nothing left over on all 33 maps**. The runs chain end to
end — `first + count` is the next record's `first` on every one — and their
counts **sum exactly to the face count**. Which means the faces are stored in
cell order and a run indexes `faces` directly, with no permutation table in
between.

The proof is total: **all 275882 faces across the 33 maps have every one of
their three vertices inside the box of the cell whose run holds them.** Not
most; all.

The grid is uniform and its resolution follows the mesh rather than the
world:
**16 x 16 on 28 maps and 8 x 8 on the other five**, which is why `SC_3` at
2490 units gets 8 x 8 while map 11 at 998 units gets 16 x 16 — SC_3 has 5692
vertices and map 11 has 6458.

#### The file states the grid, and the cell size falls out of it

Status: *read*, and *measured*.

The resolution is not something a reader has to infer from the corners: it is
in the **NRes directory**. `CLandscape`'s constructor reads stream 1's entry
and takes **cells across from the entry's second count field** — the one
[01-nres.md](../../01-nres.md) calls the link count — and **cells down from its
element count divided by that** (`Terrain.dll:0x100178e6`–`0x1001794f`). It
then takes **cell 0's box** out of stream 2, keeps its x and y sizes, and
stores their reciprocals (`0x10017bf4`–`0x10017c78`), the box's corner 0 being
the grid origin (`0x10017849`). Every face lookup is then
`floor((x − x₀) × inv)` on each axis (`0x100205d5`, and the same in
`GetWalkFace`).

So **the landscape's cell size is the map's extent over its own grid**, and it
is per-map. Measured over all 33 maps (`openparkan verify`):

- the stated grid equals the one the distinct cell corners give, **33 of 33** —
  `(16, 16)` on 28 and `(8, 8)` on 5;
- cell 0's box is exactly the extent over that grid, **33 of 33**;
- the cell runs from **49.90 world units on map 41** to **311.28 on `SC_3`**,
  22 distinct values, and the x and y cells are equal on every map because
  every map is square.

`LandMesh.grid` and `LandMesh.cell_size()` carry it, and the engine's ground
index is built on it rather than on a constant of its own.

Each cell is listed **twice**, and the two records are the same ground at two
**levels of detail**
([drawing.md](drawing.md#the-map-is-stored-twice-at-two-levels-of-detail)). They share a box, and the second holds no
more faces than the first on all 7488 pairs.

## The order triangles are drawn in

### Stream 11 is the order to draw the faces in

Four bytes a face: a `uint16` face index, a flags byte and a byte that is zero
on 275566 of the 275882.

**It is a permutation of the whole face list on all 33 maps** — every face
once, none twice — and not an arbitrary one. It reorders faces only *inside* a
cell: all **14976** cells stay contiguous. And within a cell it sorts them by
texture pair, optimally: in this order **every one of the 14976 cells draws in
the minimum number of batches**, with no texture pair appearing twice in its
run, against 11463 in file order.

So stream 11 is the draw order the map was baked with — the engine walks a
cell and gets its faces already batched. A renderer that buckets faces by
material itself, as this one does, has no use for it, which is why the viewer
reads it and does not draw with it.

The flags byte beside each entry says **where a batch begins**. Bit `0x10` is
set on exactly the **27174** faces that open a run of one texture pair inside
a cell, and clear on all 248708 others — agreeing on every one of the 275882.
Walk the order and change material wherever the bit is set, and the map draws.

The rest of the byte is a constant `0x48` — bits 3 and 6 on every face — plus
bit 7, which 89 faces carry.

#### What the engine does with the byte

Status: *read*, and *measured*.

**The draw reads bit 4 and nothing else.** The landscape hands a cell's run of
draw-order entries to `CShade`'s cell draw (`Terrain.dll:0x100438c0`, from the
landscape render at `0x1001c35f`), which takes each entry's face index and
tests `byte +2 >> 4 & 1` to know where a batch begins (`0x1004399a`).

**The engine writes the byte itself.** Placing a building rebuilds draw
order (`0x10064770`, called from the placement at `0x1000e430`) through three
builders (`0x10060480`, `0x10062eb0`, `0x10064490`). The one at `0x10060480`
walks a run and takes every face not yet taken whose texture pair is the one
asked for and whose flags carry neither `0x20` nor `0x800` — one batch per
pair, the same minimum-batch order the shipped files carry — and writes each
entry the same way: bits 0–2 clear, bit 3 set, bits 5–6 set to 2, bit 4 on the
first entry it writes. That is `0x48` plus the batch start, and **275882 of
275882** shipped entries are exactly that once bit 7 is set aside
(*measured*).

**Bit 7 is inert.** Nothing in `Terrain.dll` tests it, sets it or clears it —
searched as a shift by 7, a mask or test of `0x80`, a sign test after a byte
load, and a test of `0x800000` on the whole entry: the builders write every
other bit through masks (`0xfc`, `0xef`, `0xfb`, `0x9f`) that keep it as it
was, and the only read of the byte is the bit-4 test. The same scan run for
bit 4 finds its reader and its five writes, so the silence is the binary's.
The 89 entries that carry it — **76 on `ILKON` and 13 on `SC_3`** — change
nothing the game draws. Where they came from is not established; a tool that
built the order with these masks over a reused buffer would leave exactly
this.
