# Land.msh — the terrain mesh

Each of the 33 directories under `DATA/MAPS/` holds one map:

```
DATA/MAPS/SC_3/
  Land.msh    NRes, 9 members  — the terrain mesh
  Land.map    NRes, 1 member   — 'ArealMap', unresolved (see 06-open-questions)
  Land1.wea   text             — the materials a face names
  Land2.wea   text             — index for index, the materials their microtextures come from
```

`Land.msh` is an NRes archive whose members all share the name `Land`; the
numeric **type id acts as a stream selector**. Every stream is a flat array
indexed by vertex or by face.

## Streams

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

## The face record (28 bytes, 14 × uint16)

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

Each row is established in the sections below; the table used to call 10–12
unresolved and 13 a patch id.

## The `.wea` name tables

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
([below](#the-microtexture-is-land2weas--read-and-measured)); an earlier
reading here had the high byte index it, which
[the faces themselves refute](#a-faces-second-material--read-and-measured).
The same format is reused for mission skyboxes (`sky.wea` lists
`ENV_NEBULA_0`, `ENV_STARS`, `ENV_SUN_3`, `ENV_MOON`, …).

Most names resolve to entries in `Textures.lib` (`L04` → member `L04.0`).
Eight do not — `WATER`, `WATER_M`, `WATER_BOT`, `B_S0`, `B_MTP_01`,
`ENV_NLAVA`, `ENV_NLAVA_M`, `ENV_LAVA_BOT` — which are presumably animated or
procedural materials handled elsewhere.

## How each of these was established

Structural fields are easy to assert and hard to prove. These are the checks
that actually pin them down, all of them in `openparkan/verify.py`:

**Fields 4–6 are vertex indices.** Across all 33 maps every value lands inside
the vertex array, no triangle is degenerate, and the referenced set covers
100% of vertices with none left over.

**Fields 7–9 are face adjacency.** On SC_3, 13556 of 13803 slots hold a valid
face index and the other 247 are exactly `0xFFFF`; nothing else appears. The
decisive check is mutuality: **for all 33 maps, whenever face A names B as a
neighbour, B names A back.** A field that satisfies that is not a coincidence.

**Stream 5 is the material's UV, laid flat over the world.** Correlation of
the u component against world X is `+1.000` and of v against world Y is
`−1.000`, to three decimal places, and on SC_3 the ratio `u16 / X` tops out at
exactly 5.12. That was first read as 8.8 fixed point, 256/50, a texture
tiling every 50 world units; the data cannot tell 256 from any other unit,
and the binary's is **1024**
([The UV unit is 1024](#the-uv-unit-is-1024--read-and-measured)): 5.12 is
1024/200, and SC_3's ground texture turns once in **200** world units.
Reconstructing `u = x/200` and `v = (maxY − y)/200` leaves a worst-case
residual of 0.001 of a turn over the whole map.

**Stream 4 is a normal, not a colour.** Reading the three bytes as *signed* and
dividing by 127 yields a unit vector at every vertex of every map — worst
deviation from unit length **0.0133**. Nothing but a normal does that.

**Water is marked by bit `0x02` of field 1 — and field 1 is a bitfield, not an
enum.** This is worth stating carefully because the obvious reading is wrong:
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

## The strongest check: the game's own art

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

## Usage

```
uv run openparkan maps
uv run openparkan heightmap SC_3 --out sc3.png
uv run openparkan viewer SC_3 Tut_1 --out viewer.html
```

## Scale

Maps are square, 798 to 2490 world units on a side, with 3000–10600 vertices
and 3100–9500 triangles. It is a coarse adaptive mesh — roughly one triangle
per 35 × 35 units on SC_3 — not a regular heightfield grid.

<a id="the-second-texture-layer"></a>

## The UV unit is 1024 — *read*, and *measured*

`Terrain.dll` keeps one constant for every `uint16` texture coordinate it
expands, 1 ÷ 1024 (`0x10035070` stores it at `0x100a5c6c` from the 1024.0 at
`0x1009a950`), and each of the eight strided expansions scales the cell's
width and height by it before it multiplies a coordinate
(`0x10038876`–`0x1003889d` and its seven likes). The landscape's own face
query makes its float coordinates the same way (`0x1001ae50`, the constant at
`0x100a5a04` from `0x100227cf`). An object mesh's are over 1024 too
([07-objects.md](07-objects.md#how-a-material-reaches-the-device--read-and-measured)).

*Measured* on the 33 maps, the gradient of each stream across a face in
`uint16` a world unit:

- **stream 18 is 51.2 on every map** (51.19 to 51.20). At 1024 to the turn
  that is 0.05 a world unit, one turn in **20 units** — and 0.05 is the
  compiled value of the setting `MicroTexScale`, which nothing reads at run
  time ([10-sky.md](10-sky.md#the-render-settings)): the scale is baked into
  the stream. The values wrap at 65536, which is 64 whole turns, so the wrap
  does not show;
- **stream 5 varies by map**, one turn in 70 to 513 units: 4.0 on `KM_6bis`
  (256 units), 5.12 on `SC_3` and `KM_4` (200), 6.04 on maps 31 and 32 (170).

So a ground material's own texture is a **large** one — a 256-pixel image
across a couple of hundred units, about a texel a unit — and the fine grain
comes from the microtexture over it. The engine and the notes here read both
at 256 until this was read, which tiled the ground's texture sixteen times
too often and made of it a fine, even pattern; the recordings show broad
shapes ([below](#how-the-landscape-is-lit-and-fogged--read-and-measured)).

## A face's second material — *read*, and *measured*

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
  `SRCALPHA`/`INVSRCALPHA` (`0x1002c0d7`, [below](#the-ground-draws-opaque--read-and-measured));
- alpha mode 2 (`0x1002c0f2`), in which the shade makes a vertex's alpha the
  material's ambient alpha times the item's alpha stream
  ([10-sky.md](10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)),
  and the alpha stream is **stream 14** (the record's pair at `+0x58`,
  `0x100449e5`–`0x100449fa`);
- and a place in the queue's layer 2 (`0x1002c170`), after layer 0 where the
  first item goes, whose own alpha stream is then taken away (`0x1002c182`).

So the ground is `mix(first, second, stream 14)`: the first material opaque,
the second over it. This page used to say the reverse — stream 14 "the weight
of layer 1" and the second name looked up in `Land2.wea` — from the one thing
the data shows without the binary, that the stream is exactly 1.0 on all
258046 vertices no two-material face touches.

*Measured*, and it settles both points without the binary: take every edge a
two-material face shares with a one-material face, at the fine level of all
33 maps — **15011** of them. On **7554** both ends carry 1.0 and the
neighbour's material is the face's **second** byte; on **7436** both carry
0.0 and the neighbour's material is its **first**; 21 are neither. So 1.0 is
the second material whole, where the face meets ground that wears it, and the
second byte names the same table the first does: all **17641** second bytes
of the fine level lie inside `Land1.wea`. (A vertex on such an edge is stored
twice, once for each side, which is how "1.0 on every vertex no two-material
face touches" and "0.0 at a patch's edge" are both true.)

## Terrain layers name materials, not textures

`Land1.wea` and `Land2.wea` hold **material** names, and they go through
`Material.lib` exactly as a model's wear does. That is what makes the eight
names an earlier draft listed as unresolvable resolve: `WATER` is not in
`Textures.lib`, but the material of that name points at `WATER0.0`, `B_S0`
points at `B_FOUND.0` and `ENV_NLAVA` at `LAV00.0`. All **270 layer names
across the 33 maps** reach a texture this way, against 193 by direct lookup.

Two things follow that a flat-colour stand-in was hiding:

- **Water is animated.** `WATER_M` is a ten-key animation, `WATER0.0`
  through `WATER9.0`, all palettised 64x64 ripple patterns.
- **Water is blue because its material is.** The texture is neutral grey; the
  colour is the material's `#4d6aff` diffuse, which multiplies it.

**Water is opaque**, and so is every other layer:
[The ground draws opaque](#the-ground-draws-opaque--read-and-measured). The
`WATER_BOT` bed beneath it is not a hint that a lake is see-through; it is
what the camera sees from under the water, and what the reflection would show
if the lake were drawn from below ([Water reflects](#water-reflects--read-and-measured)).
The HTML viewer draws its lakes see-through anyway, which is a viewer's
licence rather than a reading.

**The layer-1 material is also the ground a unit feels.** Its `MAT0` class
byte is the surface id and its dword a damage rate. `WATER_BOT` and
`ENV_LAVA_BOT` are surface 1 at 10000 hit points a second, so every liquid-bed
face (flag `0x2000`) is lethal ground; `WATER` is surface 7 and `ENV_NLAVA` is
unset. A face whose normal z is not above 0.173648 — steeper than 80° — is
never taken as ground. See
[24-motion.md](24-motion.md#ground-and-collision--read-and-measured).

## Streams 1 and 2 are the map's own spatial index

Two streams, and together they are a **flat grid with a per-square list** —
not the quadtree the 4x size step between the small and large maps suggests.
There is no hierarchy in either.

### Stream 1: the square table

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

### Stream 2: the cells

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

### The file states the grid, and the cell size falls out of it — *read*, and *measured*

The resolution is not something a reader has to infer from the corners: it is
in the **NRes directory**. `CLandscape`'s constructor reads stream 1's entry
and takes **cells across from the entry's second count field** — the one
[01-nres.md](01-nres.md) calls the link count — and **cells down from its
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
**levels of detail** — see below. They share a box, and the second holds no
more faces than the first on all 7488 pairs.

## The face record's last unread fields

**Fields 10, 11 and 12 are the face's own normal**, `int16` over 32767 — the
same fixed point a mesh pose key uses for its quaternion. They are unit length
on **275881 of the 275882** faces and point the same way as the cross product
of the triangle on **275877**, so flat shading needs no cross product and the
winding is confirmed a third time. `LandMesh.face_normal` carries them.

**Field 0 is a bitfield over a constant `0x600`**, and two of its bits are
now named. `0x008` marks water, which was known. `0x004` marks a face that
carries a **second texture layer**: it is set on exactly the **32450** faces
whose layer-2 index is not `0xFF` and on none of the other 243432. So a face
says twice that it has a second layer — in its flags and in its texture word —
and the values that puzzled an earlier draft fall out: `1536` is the base,
`1540` adds the second layer, `1544` adds water.

`0x2000` marks the **bed beneath a liquid**: it is set on exactly the **6102**
faces whose layer-1 material is `WATER_BOT` or `ENV_LAVA_BOT`, and on no other
face of any map. So the ground under a lake says so itself — the third way a
map marks its liquids, beside the surface bit and the flags value 1544.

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

Earlier notes read the packed byte as a single number and hunted for spatial
structure in it: "0..62, ~57 distinct values, not a spatial patch, a value's
faces span the whole map, indistinguishable from a random subset of the same
size, groups wildly uneven — 1, 2, 4 and 384 faces on SC_3". Every one of
those observations is true and none of them means anything, because the
number is three numbers.

Field 1, the surface word, has two bits in use, and the second one is
**lava**. Bit `0x10` is clear on lava and on the bed beneath it, and set on
everything else: on the **29 of 33 maps that set the bit anywhere**, the faces
carrying it clear are *exactly* the faces whose layer-1 material names lava —
all **6711** of them across the library, surfaces and beds alike, with no
exception on any map. The other four files never set it and contain no lava,
so `LandMesh.marks_lava` asks first; on those a clear bit means nothing.

An earlier reading of this field said "set on about 95% of faces and clear on
the rest, in connected regions, tracking none of slope, elevation, material,
level of detail, map edge, duplication between levels, or coverage by the
navigation mesh". The 95% was real and the conclusion was not, and the reason
is worth keeping: **the maps were pooled.** The four files that never set the
bit contribute 23439 clear faces with no lava under them, which buries the
6711 that carry the signal. Per map the correspondence is exact and obvious.
It was also read as "clear on every lava bed and on patches of ordinary
ground" — the ordinary ground was those four maps, and two of them,
`SC_1` and `Net_4_01`, are the same file under two names.

## Stream 11 is the order to draw the faces in

Four bytes a face: a `uint16` face index, a flags byte and a byte that is zero
on 275566 of the 275882. The old note called the word a flag and puzzled over
its values; splitting it into two bytes settles most of that, and the *index*
turns out to be the interesting half.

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

### What the engine does with the byte — *read*, and *measured*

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

## Placing a building cuts the landscape — *read* in outline, and *measured*

A building does not stand on the landscape: it is let into it. What its
placement changes decides what a unit walking inside it finds underfoot and
what the camera sees through its floor
([24-motion.md](24-motion.md#the-ground-inside-a-building--read-in-part-and-measured)).

**The placement retries by turning** (*read*). `CLandscape::PlaceBuilding`
(`Terrain.dll:0x1000df10`) takes the building's matrix and calls the insertion
(`0x1000e430`, at `0x1000e3ce`) with the matrix turned about z by an angle
that starts at 0. If the insertion fails it adds 0.01 rad (`0x1009a208`) and
tries again, up to 2π (`0x1009a218`), and only then logs *"Building insertion
finally failed!"*. A building that fits goes in at its own angle.

**The two rings of its `.bas` are the two contours** (*read*). `CBuilding`'s
loader (`0x10056040`) reads the member as two ring sets. First comes a count,
then that many rings, each of a point count, its points closed by the first
again, and one int array of triangles and one of corners. This set is kept at
the building's `+0x50` (`0x10056106`). Then comes a second count and its rings,
which have no arrays; that set is kept at `+0x44` (`0x100564f5`). So the
"marker 1" of [07-objects.md](07-objects.md#bas-is-a-buildings-ground-plan) is a
ring count, and every shipped `.bas` holds one ring of each kind (*measured*).
`IBasement`, the interface at `CBuilding + 4` (vtable `0x1009b57c`), hands out
each set in world space: slot 4 (`0x10057ed0`) the traced **inner** ring, and
slot 3 (`0x10057db0`) the clearance, **outer** ring. The insertion asks for both
(`0x1000e642`, `0x1000e664`).

**The insertion deletes the landscape inside the contour and stitches in new
faces** (*read* in outline: what follows is the function's own log strings
placed against the code that prints them; the geometry between them is not
transcribed).
- It seeks the landscape face under each contour vertex (*"Seeking face with
  vertex (%f, %f)"*, `CTerrain::FindFaceInWing`), and fails with *"Contour of
  building ran out of landscape"* or *"Building has 0 vertices in outer
  contours"*.
- It sorts the landscape faces it meets into state 1, **inside** the contour,
  and state 3, **cut** by it (`0x100104de`). It lists each as a deleted face,
  the pair (face, −1), and logs *"Face deleted(INSIDE) #%d"* (`0x10010611`)
  and *"Face deleted(ISECTED) #%d"* (`0x10010742`).
- It triangulates what is left of the cut faces outside the contour (*"There
  were %d outside triangles"*, *"New faces in patch qty = %d"*) and writes them
  over the deleted faces' slots (*"Replacing face #%d"*, `0x100133d4`), normals
  included. Each cut face's triangles reach exactly to the outer contour
  ([below](#the-pieces-are-triangles-of-a-constrained-delaunay-triangulation--read-and-measured)).
- It builds the **basement**, the faces between the outer contour and the
  inner one (*"New basement faces qty = %d"*, `0x10011a22`; *"Final outer
  contour and inner contour intersect"* when the two cross): the constrained
  Delaunay triangulation of the ring between them
  ([below](#the-pieces-are-triangles-of-a-constrained-delaunay-triangulation--read-and-measured)).
- It sets the building down on the mean height of its cut outer contour
  ([below](#a-building-is-set-down-on-the-mean-of-its-contour--read-and-measured)).
- ~~An edge of a landscape face that now borders the basement takes
  `0x8000 | n` as its neighbour (*"OUTER LINK!!!!, #%d"*, `0x1000c8e7`), so a
  walk across the mesh can step from the landscape onto the basement.~~ —
  *corrected* 2026-12-15: that is an edge of a **piece** that is the whole of an
  edge of the face it was cut from, which takes that face's neighbour `n`, the
  landscape **round** the cut. The pieces, the basement and the faces round them
  are linked by three passes after both builders have run
  ([below](#how-the-laid-faces-are-linked--read-and-measured)).
- The cell's draw order is then rebuilt ([above](#what-the-engine-does-with-the-byte--read-and-measured)).
  That builder leaves out every face whose flags carry `0x20` or `0x800`
  (`0x10060530`, `0x10060547`). Landscape `0x20` is world face bit `0x8`, which
  the ground search also excludes. The landscape's flags are the file's face
  record read as one dword — the flags word low, the surface word high — so
  that bit is **the flags word's `0x20`**, and the class bit 8 the ground
  search excludes beside it is **the surface word's `0x04`**; 0 of the 275882
  faces carry either
  ([24-motion.md](24-motion.md#finding-the-ground--read)). No writer of either
  bit was found in the insertion (a scan of its range for `or` and masked
  writes).

**A building made in play is let in the same way, drawing and all** (*read* 2026-12-17).
There is one insertion and one way to it. `CLandscape::PlaceBuilding`'s address stands in
the module once, as slot 3 of `ITerrain`'s vtable (`0x1009a444`, the vtable at `0x1009a438`),
and nothing calls it directly; a building's controller calls it through action 20
([13-control.md](13-control.md)), which the first state of every one of the 30 `fortif.rlb`
controllers runs as the building is made, whether the mission's loader made it or the
play did ([15-behaviour.md](15-behaviour.md#what-the-consoles-create-bcreate-and-death-do--read-and-measured)),
and which a construction sphere's code 0 runs 40 s in
([32-builder.md](32-builder.md#the-construction-sphere--read-and-measured)). The insertion
is called from `PlaceBuilding` alone (`0x1000e3ce`), and in it, once each and with no test
of whether the game is loading or running: the new corners and faces go to the landscape
(`CLadnscape::Patch()`, sic, `0x1001e580`, called at `0x10014518`), and the cell's draw
order is built again (`0x10064770`, called at `0x10013f20`). So **the landscape's drawing
is cut under a building made in play, and its footing laid, exactly as under one the
mission places**; and what draws the building is the same `CBuilding` either way.

**Nothing of the landscape is left inside the inner contour** (*derived*). The
faces there are deleted, and neither the patch nor the basement reaches past
the inner ring. The building's own faces are the only ground there, and the only
thing drawn.

*Measured*, on Tut_2 at level 0 (the rings placed by the mission's position and
angle; both at the building's own z = 0):

| | Large Factory (`fr_b_plant`) | Outpost (`fr_l_angar`) |
|---|---|---|
| inner ring | 20 corners, x −38.4…38.4, y −96.0…108.5, 13389 m² | 26 corners, x −26.4…34.5, y −37.3…32.7, 2874 m² |
| outer ring | 14 corners, x −49.0…49.0, y −105.6…118.1, 19249 m² | 12 corners, x −37.4…46.0, y −48.4…43.8, 6140 m² |
| landscape faces wholly inside the outer ring | 0 | 0 |
| landscape faces it cuts | 13 | 5 |

Tut_2's ground is a few large faces where the buildings stand, so every face
under them is a cut face: the pod room's floor at −12.4 lies under faces that
the placement deletes.

### What a basement face wears — *read*, and *measured*

The insertion builds its new faces in one array and fills it from two places.
The first (`0x1000bdb0`, called once per cut face from `0x10011cc5`) copies
that landscape face's flags and **both texture bytes** into a template
(`0x10011bbf` into `0x100a5964`–`0x100a5968`) and stamps them onto each face it
makes (`0x1000ccdc`, `0x1000ccf7`, `0x1000cd18`), so those faces keep the
ground's own pair. The second (`0x1000cd40`, called once from `0x10011ce9`)
writes every face it makes the same way instead (`0x1000d9c4`):

| field | value |
|---|---|
| tex1 (`+4`) | **0** |
| tex2 (`+5`) | `0xFF`, no second layer |
| flags (`+0`) | `0x300`, written as a **dword**, so the surface word at `+2` is zeroed with it |
| field 3 (`+6`) | 0, over the `0xFFFF` every shipped face carries there |
| normal (`+0x14`) | its own, from its corners, as int16 over 32767 |

The surface word is not written on its own: `0x1000d9d8` stores the dword
`0x300` across fields 0 and 1 together, and the `word` store four instructions
later (`0x1000d9e4`) goes to `+6`, which is [the face record's](#the-face-record-28-bytes-14--uint16)
always-`0xFFFF` field 3 and not the surface. The flags then take a conditional
**`0x8000`** (`0x1000d9fa`–`0x1000da0b`): a local float is compared against
zero and the bit is set unless it is negative. Which float that is, and so
which of the band's faces wear the bit, is **not established**.

and each corner takes a layer-1 UV from **its own world x and y times 0.066**
(`0x1009a214`, packed at 1024 to the UV unit at `0x1000d4be`), a blend of 1
(`0x1000d1fd`) and a **zero vertex normal** (`0x1000d106` into the packer at
`0x10015fd0`), which the insertion fills in later from the faces that meet at the corner
([below](#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner--read-and-measured)).
The UV unit is 1024 (`0x100227c0`, `1.0/1024`,
[above](#the-uv-unit-is-1024--read-and-measured)),
so the foundation tiles **every 15.15 world units**, against the landscape's
170 to 256. A basement face's flags are `0x300`, without the `0x400` the
microtexture is drawn under. ~~Its vertex normal is zero, so no light reaches it: it
shows its texture at the scene colour.~~

**A footing is lit** — *seen* (2026-12-13), and *read* since. On the footings of Tut_3's
briefing ("training mission 3 The field
base", DW8XuX10y0U, 1.1 s behind the briefing's clock) openparkan was drawn both
ways, with each corner at its face's normal and at the read's zero, and the
recording set against the two on the pixels where they differ:

| briefing, s | pixels | recording | lit by its faces | unlit |
|---:|---:|---|---|---|
| 54 | 1,231 | (69, 51, 47) | (70, 50, 47), off 2.8 | (57, 39, 47), off 9.0 |
| 72 | 3,668 | (75, 68, 69) | (76, 64, 67), off 4.0 | (56, 49, 57), off 16.5 |
| 79 | 1,515 | (60, 56, 58) | (60, 54, 57), off 3.0 | (41, 39, 44), off 16.9 |

and so on all nine moments tried, the lit one no further off than the rest of the
picture (2.7 to 4.8 a channel). The facets' edges show in the recording where the lit
one has them. *The Last Bastion*'s briefing at 52 s does not tell the two apart: there
the scene colour is over what the sun gives a flat face. ~~**What fills the zero in is
not read.** The builder writes it and nothing in the builder writes it again; the two
other places in the module that pack a normal by 127 (`0x10012b5b`, `0x10013b3a`) make
the cut landscape's corners; and no test of the bit `0x100`, which these faces carry
and no shipped face does, was found in the shade.~~ — **read** 2026-12-17: the second of
those two packs, `0x10013b3a`, is the insertion filling every zero in, footing and pieces
alike, from the faces that meet at the corner
([below](#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner--read-and-measured)).
The bit `0x100` plays no part in it.

**The two builders are callbacks over a walk** (*read*). The insertion passes
each, with an object, to `0x10007f00` (362 bytes, 8 callers: six in the
insertion and one each in `StartCheckMaxBasementAngle` and
`CheckMaxBasementAngle`), which loops over the object and calls the callback
for each piece it holds (`0x10007f7d`, `0x10007fe7`). The first is handed one
object per landscape face of state 3, a **cut** face, from a list at the
insertion's `[ebp−0x74c]` (`0x10011b84`–`0x10011cc5`), after that face's own
flags and texture pair are copied into the template. The second, which names
itself `AddBasementFaceProc()` in its assertion, is handed one object for the
whole insertion (`[ebp−0x24]`, `0x10011ce9`). The count the insertion logs as
*"New basement faces qty"* (`0x10011a22`) is printed before either runs, so the
game calls both sets basement faces. ~~**Not established**: what a piece is and
where the band is triangulated — in the builders, which are 3972 and 3285
bytes, or where the objects are built — and so which area each cut face's
object covers, the part of the cut face outside the outer ring or more.~~ —
**read**: an object is a constrained Delaunay triangulation and a piece one of
its triangles; the band is triangulated where its object is built, and a cut
face's own triangles cover exactly the part of it outside the outer ring
([below](#the-pieces-are-triangles-of-a-constrained-delaunay-triangulation--read-and-measured)).

**Layer-1 slot 0 is the footing material, and nothing else uses it**
(*measured*). `Land1.wea` names slot 0 `B_S0` on 32 of the 33 maps and
`B_MTP_01` on FINAL; `B_S0`'s texture is `B_FOUND`, a grey foundation slab. Of
the **275882 faces across all 33 maps, not one names layer-1 slot 0** — at
either level of detail. The slot is reserved for the faces the engine makes,
which is why a building in the game stands on a band of stone.

#### The insertion fills the zero in from the faces at the corner — *read*, and *measured*

**The zero is a mark, and both builders make it.** The piece builder packs (0, 0, 0) for
each corner it makes too (`0x1000c124`–`0x1000c15e`), as the basement builder does
(`0x1000d106`). Once the three passes have linked the new faces
([below](#how-the-laid-faces-are-linked--read-and-measured)), the insertion walks its whole
vertex list (`0x100135e1`–`0x10013b94`, the list at `[ebp−0x724]`, its count at
`[ebp−0x720]`):

1. it unpacks the corner's three signed bytes (`+0xc`) at 1⁄127 — the static at
   `0x100a58ec`, 0 in the file and `1.0 / 127` once its initialiser at `0x10015fb0` has run;
2. where all three come to exactly 0 (`0x100137dd`–`0x10013814`), it adds up the normal of
   every new face that has the corner among its three (`0x100138b4`–`0x10013b05`): each face's
   int16s at `+0x14` times `0x100a58e8`, `1.0 / 32767` from its initialiser at `0x10016040`;
3. it makes the sum unit — `Ngi32.dll`'s `g_FastProc` slot 13, a normalise in place
   (`0x10013b16`; the x87 one at `Ngi32.dll:0x100246b0`, one of five the module installs by
   the processor's extensions, `0x100034b5`–`0x10003f9f`) — and packs it by 127 (`0x1009a1ec`)
   back into the corner
   (`0x10013b19`–`0x10013b91`).

The list then goes to the landscape with the faces, its normals as the stream at `+0xc` with
a stride of `0x1c` (`0x1001447b`–`0x10014518`, into `CLadnscape::Patch()`, `0x1001e580`),
which is the stream the cell draw lights by
([below](#how-the-landscape-is-lit-and-fogged--read-and-measured)).

So **a footing corner is lit by the mean direction of the faces that share its record**, each
face counted once whatever its size. Which faces those are is the builder's. It finds a
corner in the list by its place, its UV words and its blend
([below](#how-the-laid-faces-are-linked--read-and-measured)), and it writes a face's UV words
**relative to that face's own lowest whole tile**: each corner's world x and y times 0.066,
less the least of the three corners' floors on that axis (`0x1000d346`–`0x1000d44b`, the
CRT's `floor` at `0x1008e260`, whose control word `0x173f` rounds down), packed at 1024
(`0x1000d46d`–`0x1000d4fd`). The texture repeats, so the drawing is the same; but two faces
meeting at a corner share its record only where their lowest tiles are the same one, 15.15
world units a side. Within a tile the light runs smooth across the band and leans between
two sides at a ring's corner; where a face reaches into a lower tile than its neighbour, the
two keep their own normals along the edge they share, and the facets show. ~~The second UV
pair, `+0x18`, the builder never writes: the three corner records are a local array whose
elements nothing initialises (`0x1000d022`–`0x1000d05c`), so what it holds, and whether it
splits more corners, is *not established*.~~ — **read** 2026-12-18, below: it is stack
residue, and it splits a place's corners three ways within a tile. A piece's corner, in the
ground's UV, is not a footing face's (*derived*). Nothing of the landscape's own meets the test: **0 of the 299450**
vertices of the 33 maps carry a zero normal, the shortest of them 0.987 long (*measured*),
so a neighbour's corner the third pass adds afresh, which packs the landscape's own
(`0x10012b5b`), keeps it.

*Measured* against Tut_3's briefing (the recording and moments [above](#what-a-basement-face-wears--read-and-measured),
960 × 720), openparkan drawn three ways — each corner at its own face's normal, at the sum
over every face that meets there, and at the sum over the faces whose tile it shares — on the
pixels where any two of the three differ by 3 levels or more, the mean per-channel distance
from the recording:

| briefing, s | pixels | own face | every face | faces of its tile |
|---:|---:|---:|---:|---:|
| 54 | 4,629 | 3.27 | 3.77 | 3.46 |
| 72 | 13,449 | 4.61 | 5.31 | 4.46 |
| 79 | 4,746 | 4.34 | 4.82 | 4.42 |

The sum over every face is the furthest each time; the read's, by tile, is as near as the
face's own, nearer at 72 s and 0.1 to 0.2 further at 54 and 79 s, and every mean colour is
within 5 levels of the recording's. The read and the face's own are 0.1 to 0.2 apart where
the whole picture is 3.7 to 4.6 off, so this does not tell the two apart; it does put both
nearer than a footing lit smooth, by 0.5 to 0.8.

**The second UV pair is the stack's, and it splits a tile's corners by their place in their
triangle** (*read*, 2026-12-18). The pair at `+0x18` is a corner's stream 18, the
microtexture's: the insertion hands the landscape the list's `+0x18` as its second pair, with a
stride of `0x1c` (`0x10014499`, into `CLadnscape::Patch()`), and the piece builder fills it from
the corner's world x and y at 0.05. The basement builder leaves it as its stack finds it. Its
three records are at its own `ebp − 0x8c`, `0x1c` apart (`0x1000d018`–`0x1000d062` is a
constructor loop with no body), and the walk calls it from one depth every time, after four
pushes (`0x10007f7d`, `0x10007fe7`); between two calls the walk calls only the face test
(`0x10003510`), the orientation test it calls (`0x10002ef0`, then `0x10002df0`), and the mark
(`0x10007e20`). At the depth of the builder's frame those leave:

| corner | its pair, at the builder's | what lies there | written by |
|---|---|---|---|
| the third, the apex | `ebp − 0x3c` | the address of the quad-edge the walk hands the triangle over by | the orientation test's copy of its `edx` (`0x10002ef6`) |
| the second | `ebp − 0x58` | the address of that edge's destination, **the corner's own site** | its callee's copy of its `edx` (`0x10002df7`) |
| the first | `ebp − 0x74` | what the piece builder left there last: the y of the first corner of the last piece it made, one value for the whole band | `0x1000c0fb`, into the piece's record at its own `ebp − 0x78` |

Nothing the walk calls reaches the first: the face test's chain stops `0x14` above it, at its
callee's saved `esi`, and the mark's frame `0x50` above. The insertion calls the walk for both
builders from one depth (`0x10011cc5`, `0x10011ce9`) and nothing between, so the piece
builder's last frame is what the basement builder finds. The builder takes the triangle's
corners from the edge it is handed round its left face (`0x1000d071`–`0x1000d340`): the edge's
origin first, its destination second (`Lnext`), the apex third. The vertex list's add copies a
record whole, seven dwords (`0x10015cef`); no store in the insertion lands on a corner's
`+0x18`; and nothing draws a footing's stream 18, which only the microtexture's pass reads and
a footing face, at `0x300`, does not take.

So, within a tile, **a footing corner shares its record only with the corners its own
triangles hand the same place**: every first corner at a place shares the band's one value,
every second corner its site's address, and every apex keeps an edge's address of its own and
is lit by its own face's normal alone. A float's bits and an address are not expected to meet
(*inferred*). Which corner of a triangle is which is the order the triangulation's edge list
holds: the walk hands a triangle over by the first of its edges it meets, in that list, whose
left face it is (`0x10007f36`–`0x10007f7d`, an edge and then its reverse). The table above
does not tell this from the tile's sharing or the face's own: it lies between the two.

~~openparkan's footing does as read (`basement::band_facets`).~~ openparkan's footing shares
a corner among every face of its tile (`basement::band_facets`), a stand-in: which corner takes
which place is the game's edge list's order, which openparkan's triangulation, written from the
description and not the routine, does not keep ([engine/README.md](../engine/README.md#stand-ins)).
It had each corner at its own face's normal before, which the recording above told from the
read's zero; the apron, which is the engine's own and buried, keeps its faces'.

### The pieces are triangles of a constrained Delaunay triangulation — *read*, and *measured*

**An object is a quad-edge subdivision** (*read*). The walk at `0x10007f00`
runs down the object's list of edges (`+8`), and an edge record is four
sub-edges of `0x18` bytes, `0x60` in all: each sub-edge carries its rotation
index in its first byte, a mark in its second, its next edge round its origin at
`+4`, its origin at `+8` and a label at `+0xc`, and the record carries one more
word at `+0x60`. For each edge and its reverse that is not marked, the walk asks
whether the face on its left is a triangle turning counter-clockwise
(`0x10003510`: the next edge round the origin and the next edge round the face
share their far end, and `0x10002ef0`, an orientation test, holds), hands that
edge and its record's `+0x60` to the callback, and marks the face's three edges
by going round it (`0x10007e20`, which gives up after `0x2710` steps). **A piece
is one triangle**, handed over once.

**The triangulation is Delaunay, and a constraint is never swapped** (*read*).
A site goes in with a tolerance of 0.001 (`0x10003cc0`, `0x3a83126f`); every edge
round it is then tested and swapped by `0x10003660`, which returns at once when
the edge's record carries `+0x60` and otherwise swaps the edge (`0x10001fe0`)
when the in-circle test holds (`0x10002ae0`: four squared lengths, each against
a triangle's area, summed and compared with 0) and recurses into the two edges
beyond. `0x10004eb0` lays an edge between two points in as a constraint: it puts
both points in as sites, forces the edge through, sets the record's `+0x60` to 1
(`0x100057e5` and three more sites) and ORs its two label arguments into the
edge's `+0xc` and its reverse's (`0x10004e60`). So each triangulation is the
constrained Delaunay triangulation of its sites and constraints, and each side
of a constraint is labelled. A label floods across the unconstrained edges
(`0x1000b710`, which sets an edge's label and its reverse's from the first labelled
edge of the face, and is run again until no edge is left at 0 — at most 100
times on a cut face, `0x1001079a`, or it gives up).

**A cut face keeps its triangles outside the outer ring** (*read*). Each
landscape face of state 3 gets its own triangulation, started from its three
corners (`0x10001a10`, `0x1000f7b0`). The outer contour is walked through the
landscape face by face (the face under its first corner at `0x1000ee99`, then
`0x10008880` per face, `0x1000f052` and `0x1000f59d`, which clips the contour's
segment to the face), and each piece of it inside a face goes into
that face's triangulation as a constraint labelled **1 on its left and 2 on its
right** (`0x1000f8e6`–`0x1000f907`). Every `.bas` ring winds anticlockwise
(*measured*, all 60), so 1 is inside the contour and 2 outside. After the flood,
`CountOutsideTrianglesProc()` (`0x1000b870`) counts the triangles whose three
edges carry 2 — *"There were %d outside triangles"* — and panics on a triangle
of mixed labels (*"Illegal state values"*), and the first builder (`0x1000bdb0`)
makes a face only of a triangle labelled 2 (`0x1000bdd9`). **So a cut face's
own triangles, in the ground's own texture pair, reach exactly to the outer
contour and no further**, and nothing of the landscape's pair is left between
the contours.

**The band is one triangulation of the ring between the contours** (*read*). Its
object (`0x10001c30`, four corners, `0x10010be2`) starts as a box round both
rings, the box's size again beyond them on every side, with sites along its
sides every 160 units (`0xa0` at `0x10010b20`; a failed pass halves that, down
to 5, `0x1001172e`). Into it go, as constraints:
- **the final outer contour**, labelled 1 on its left and 2 on its right
  (`0x10010ee9`–`0x10011117`): the outer ring with a corner added wherever it
  crosses a landscape edge, each corner on the ground. It is the list the clip
  above leaves behind, the start of each clipped piece and the last end
  (`0x1000fac7`, `0x1000ff22`, kept at `[ebp−0x14]`);
- **each inner ring**, labelled **2 on its left and 1 on its right**
  (`0x10011178`–`0x100113ac`), checked against the final outer contour on the
  way (`0x1000ada0`, *"Final outer contour and inner contour intersect"*).

So 1 is the ring between the contours and 2 everything else. `0x1000bad0` counts
the triangles labelled 1 into *"New basement faces qty"* and throws on a mixed
one, and `AddBasementFaceProc()` (`0x1000cd40`) makes a face only of a triangle
labelled 1 (`0x1000cd69`). Since the contours are constraints, no site outside
the outer contour can reach across it into the band, and **the basement is the
constrained Delaunay triangulation of the ring between the final outer contour
and the inner ring**. Every one of its faces is the foundation's; none keeps the
ground's pair.

The inner ring's corners stand at the mean height of the final outer contour
when `IBuilding` slot 13 (`0x10056cd0`, the dword at `CBuilding + 0xb8`) returns 1
(`0x10011147`), and at their own height otherwise. `CBuilding`'s constructor sets
that dword to 1 (`0x100569b4`) and a restored game state sets it from its last
block (`0x10058993`, `CBuilding::SetObjectState`); its setter, slot 12
(`0x10056cb0`), was not traced to a caller.

`StartCheckMaxBasementAngle` (`0x100150f0`) builds the placement test's band the
same way: a box (`0x1001539e`), the outer ring's edges labelled (1, 2)
(`0x1001556e`) and the inner ring's (2, 1) (`0x1001575d`), then the flood; and
`FindMinNormalZProc()` (`0x1000da20`) takes the triangles labelled 1
([32-builder.md](32-builder.md#the-test-isplacementvalid--read)).

*Measured*, with openparkan's own triangulation of the same rings (`engine`,
`cdt.rs`): for **all 167** buildings the install's missions place, the band's
faces tile the ring between the final outer contour and the inner ring — their
areas across the ground sum to the one's less the other's, every face turning
anticlockwise. The Large Factory's final outer contour on Tut_2 has **29**
corners, its own 14 and 15 crossings; the Outpost's 24 and the generator's 40.

### How the laid faces are linked — *read*, and *measured*

**Both builders fill one array, and the insertion links it after** (*read*
2026-12-15). The piece builder (`0x1000bdb0`) and the basement builder
(`0x1000cd40`) append their faces to one array of 28-byte face records (the
insertion's `[ebp−0x6f4]`), each corner found in one vertex list
(`0x1000d53d`–`0x1000d64d` in the basement builder) or added to its end (`0x10015ba0`): the
same corner is one within **0.01** across the ground — the distance `0x10008170` measures in
x and y, against the float at `0x1009a208` — with the same UV words of both layers
(`0x10016060`, at `+0x10` and `+0x18` of the 28-byte corner) and the same blend (`+0x14`,
`0x1000d613`); its height is not compared. ~~with the same UV words and height~~ —
*corrected* 2026-12-17. Every edge starts with no neighbour, `0xFFFF`,
and its twin bits in [field 13](#field-13-is-the-winged-edge-link) at 3. Three
passes link them.

1. **A piece's edge along its face's own** (`0x1000c6cd`–`0x1000c9bc`). As the
   piece builder makes a piece, each of its edges whose two ends are corners *k*
   and *k* + 1 of the cut face, within 0.01 either way round, takes the face's
   neighbour across edge *k* as `0x8000 | n`, and the face's twin bits for that
   edge, and logs *"OUTER LINK!!!!, #%d"* with *n* (`0x1000c8c6`). The face's
   corners, neighbours and twins are the template the insertion copies in
   before each cut face's walk (`0x100a5910`, `0x100a5900`, `0x100a58f4`).
2. **Every new face against every other** (`0x10011ec4`–`0x100125ac`). An edge
   still unlinked is matched with an unlinked edge of another new face whose
   two ends are its own, within 0.01 either way round, and the two link each
   other, each taking the other's edge as its twin. So the pieces of one cut
   face are linked, and two faces' pieces across an edge the contour crosses,
   and a piece and the basement along the final outer contour, whose corners
   both are cut at; and the basement's faces among themselves. **The basement's
   edges along the inner ring meet nothing.**
3. **The faces round the cut** (`0x100125b6`–`0x100134ee`). For each `0x8000 | n`
   the insertion looks *n* up in its list of (old face, new face) pairs, which
   holds every face it took out as (face, −1) (`0x100105ea`–`0x100105f9` inside,
   `0x1001071b`–`0x1001072a` cut).
   - A neighbour that was taken out **fails the insertion**: the routine frees
     its lists and returns 0 (`0x10012840`–`0x100129a4`), and the placement
     turns the building 0.01 rad and tries again
     ([above](#placing-a-building-cuts-the-landscape--read-in-outline-and-measured)).
     Two cut faces whose shared edge lies wholly outside the contour are such a
     pair.
   - A neighbour not yet listed is **copied in** as a new face: its corners
     found or added in the vertex list (`0x10012cd4`), its flags and texture pair
     kept, field 3 zeroed and its normal packed again (`0x1001324a`–`0x100133cd`).
     Its edge back to the piece takes the piece, with the piece's edge as its
     twin (`0x10013075`–`0x10013159`); its other edges keep their own neighbours,
     flagged `0x8000` (`0x1001315e`). *"Replacing face #%d"* logs *n*
     (`0x100133d4`), and the pair (*n*, copy) is listed (`0x100134c4`).
   - A neighbour already copied has its edge back linked to the piece the same way
     (`0x100134ee`–`0x100135d4`).

So **`0x8000 | n` names the landscape's own slot *n***, and a plain number a new
face; the copy of a neighbour goes back over its own slot. Where the other new
faces go is not read, and does not change what a walk crosses.

*Measured*, with openparkan's insertion (`parkan_sim::insertion`): over **all 167**
buildings the missions place, each mission's in its order, the outer contours take
out **2028** of the level-0 ground faces and lay **5312** pieces and **6228**
footing faces in their place, every remainder closes, and **every link is answered
from the face it leads to**. **8** of the 167 insertions take out pieces an earlier
one laid — the eight whose contour crosses a face an earlier building has cut
([below](#a-building-is-set-down-on-the-mean-of-its-contour--read-and-measured)).
(`every_placed_buildings_insertion_lays_its_pieces_and_its_footing_linked_both_ways`.)

### A building is set down on the mean of its contour — *read*, and *measured*

After the band is labelled the insertion takes the difference between the first
inner corner's height and the final outer contour's mean (`0x1001166d`), and
when `IBuilding` slot 13 returns 1 it takes that from the building matrix's
z translation, element 11 (`0x100147cc`–`0x100147e0`), and hands the matrix to
the building's control and to the object (`0x1001482c`, `0x1001485c`). The mean
runs over the contour's corners, the closing repeat left out
(`0x10010f18`–`0x10011132`). **So a building's base ends up at the mean height of
the ground along its cut outer contour.**

*Measured*: **151 of the 167** placed buildings' bases already stand there to a
centimetre, 145 to a millimetre, so the missions were saved with the drop made
(the contour over the level-0 faces that are not water, as the ground search
takes them; counting the water faces too, 150 and 143). The mean of the ring's
own corners alone matches only **40** to a millimetre, and Tut_2's generator,
on ground from 314.1 to 344.4, stands on the one mean to 0.000 and 1.87 off the
other. The 16 that do not are **8 of the 19 bridges** — off by 0.2 to 5.2 — and
8 buildings of four campaign missions: `CAMPAIGN.02/Mission.03`'s two mines,
factory and generator (4.70, 0.33, 0.85, 1.02), `CAMPAIGN.01/Mission.01`'s
bunker (0.14), `CAMPAIGN.03/Mission.01`'s generator and bunker (0.14, −0.07) and
`CAMPAIGN.04/Mission.02`'s generator (0.03). One more, `CAMPAIGN.05/Mission.02`'s
bridge, is on its mean only with the lake's own surface faces left out (0.0004
against 0.024). ~~What the game makes of the 16, whether the flag is 1 for them
or the landscape under them has changed since they were placed, is not
established.~~ **Twelve of the 16 are the buildings whose start flag is set**:
the flag makes slot 13 answer 2, and the insertion leaves them at their file
height — the 8 bridges and Campaign 2 Mission 03's four
([04-missions.md](04-missions.md#the-start-flag-keeps-a-building-at-its-file-height--read-and-measured)).
The other four carry no flag and stand 0.03 to 0.14 off it: ~~why is **not
established**~~ — **measured**, 2026-12-15: **the mean is over the landscape as the
buildings placed before it have cut it.** A landscape face an earlier building's outer
contour runs through is not there any more when the next building goes in: its slot
holds that face's triangles outside the earlier contour (*"Replacing face #%d"*,
`0x100133d4`, [above](#the-pieces-are-triangles-of-a-constrained-delaunay-triangulation--read-and-measured)).
A later contour crossing the same face crosses those triangles' new edges too, and
gains a corner at each. *Measured* over all 167 placed buildings, in each mission's
order, each face a contour runs through replaced by the constrained Delaunay
triangulation of what of it lies outside that contour:

- **8 of the 167 contours cross a landscape face that a building before them has
  cut**, and the four off their mean are four of them: C01 Mission 01's bunker (after
  the plant, object 48), C03 Mission 01's generator (after the bridge half, object 1)
  and bunker (after the bridge half 2 and the institute 7), and C04 Mission 02's
  generator (after the bunker, object 0). Their contours gain 3, 2, 1 and 1 corners
  (19 to 22, 25 to 27, 27 to 28, 26 to 27), and **each then stands on its mean to half
  a millimetre** (−0.0003, 0.0001, 0.0000, 0.0005). The other four sharers — C02
  Mission 03's small plant, Single.01's institute and Multi.06's two large mines —
  stay on theirs.
- So **all 154 buildings without the flag stand on the mean over the landscape so
  cut**, where 150 stand on it over the landscape uncut; the 12 flagged ones stay off
  it, and the 13th, Tut_1's bridge half, on it. No two outer rings meet: 0 of the 167
  comes within another's
  ([engine test](../engine/crates/parkan-world/tests/install/scene.rs)).
- **What does not explain it**, each counted over the same 167, with the engine's own
  contour holding 150 of the 154 as the control: the mean over the second level of
  detail's faces (59 of 154), with the water faces in (149), over the ring's own corners
  alone (47) or the crossings alone (46), with the crossings' heights run along the
  ring between its corners' (65), each corner on its face's nearest vertex (41), the
  closing repeat counted (58), the sum kept in 4-byte floats as the insertion keeps it
  (`0x10010f36`–`0x10011132`; 150, the same); and the placement's retries, a turn of
  0.01 rad at a time (`0x1009a208`): no turn of the whole circle brings any of the four
  within 5 mm of its height, the nearest 0.021 to 0.123 off, where a turn of 0.01
  keeps 129 of the 151 on-mean buildings within 5 mm.

openparkan keeps every placed building at its mission height, which is that mean for
all 154 without the flag, so a placed building stands where the game sets it. Its
drawing does not re-triangulate a cut face ([For an engine](#for-an-engine)), so a
building the console's `bcreate` makes is set down on the mean over the landscape uncut
([15-behaviour.md](15-behaviour.md#what-the-consoles-create-bcreate-and-death-do--read-and-measured)).
Its ground does, since 2026-12-15: every building's insertion, placed or made, lays its
pieces and its footing over the landscape the ones before it left, linked as
[above](#how-the-laid-faces-are-linked--read-and-measured). Since 2026-12-17 its drawing
is cut and its footing laid under a building made in play too, as under a placed one
([For an engine](#for-an-engine)).

### For an engine

1. Take the building's two `.bas` rings, the first inner and the second outer,
   placed by its matrix.
2. Delete every landscape face inside the outer ring or crossing it, from the
   draw and from every ground and collision query.
3. Fill the ring between the outer contour and the landscape faces that remain
   with new faces on the landscape's heights, and the ring between the outer
   and inner contours with basement faces wearing layer-1 slot 0 and no second
   layer, their UV laid over the world at 0.066 a unit
   ([above](#what-a-basement-face-wears--read-and-measured)).
   The outer contour is cut at every landscape edge it crosses and each corner
   dropped onto the landscape; the inner ring holds the building's base, which
   the insertion has set down on that contour's mean
   ([above](#a-building-is-set-down-on-the-mean-of-its-contour--read-and-measured)).
   The band is the constrained Delaunay triangulation of the ring between the
   two, the two rings its only constraints; a cut face keeps exactly its part
   outside the outer contour, in its own texture pair
   ([above](#the-pieces-are-triangles-of-a-constrained-delaunay-triangulation--read-and-measured)).
   `CheckMaxBasementAngle`
   ([32-builder.md](32-builder.md#the-test-isplacementvalid--read)) triangulates
   the rings the same way to measure the slope.
4. Inside the inner ring, the building's level-0 faces are the ground.
5. Link the new faces to each other where two share both ends of an edge within
   0.01 across the ground, a piece's edge that is the whole of its face's to that
   face's neighbour and the neighbour's edge back to the piece; leave the inner
   ring's edges unlinked
   ([above](#how-the-laid-faces-are-linked--read-and-measured)). A walk across the
   mesh then goes onto the footing and off it face by face.
6. Give every new corner the sum of the normals of the new faces it is a corner
   of, made unit, a corner being one wherever faces share its place, its UV words
   and its blend — a footing face's UV counted from its own lowest whole tile, so
   that faces in different tiles do not share, and its second pair the stack's, so
   that within a tile only first corners share with first corners and second with
   second, and an apex with nothing; the landscape lights it by that
   ([above](#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner--read-and-measured)).
7. Do all of it whenever a building goes in: a building made in play, by a
   builder or the console, is let in by the same insertion as one the mission
   places, and the landscape is drawn cut under it from then on
   ([above](#placing-a-building-cuts-the-landscape--read-in-outline-and-measured)).

openparkan's ground does 1 to 5 and 7 (`parkan_sim::insertion`), and its drawing 3, 4, 6 and
7: the drawing cuts the landscape by a mask, a texel at a time, under every
building's outer contour, the mission's and those made in play as each goes in
(`Terrain::catch_up`), lays the footing over the cut, and keeps an apron of its own, buried
past the contour, over the mask's edge. That, and the set-down over the landscape uncut, is a
stand-in ([engine/README.md](../engine/README.md#stand-ins)); and so is 6's split by a
corner's place in its triangle, which it does not make: it shares by tile alone.

## What fparkan's notes add, and what they do not

[fparkan](https://fparkan.popov.link/) publishes its own reverse-engineering
of the same engine. Its *documentation* — not its source; see
[09-method.md](09-method.md) — was read for the two bits still open here, and
it does not name either. What it does give is a **frame**, and everything
below was re-checked against the install before it was written down.

- The surface word is a **16-bit compaction of a 32-bit engine mask**, with a
  documented bit-for-bit mapping. Our unexplained `0x10` is the engine's full
  mask bit `0x00001000`, and its `0x02` is full `0x00000008`. Neither is
  named there either. The compact word takes exactly two bits across the
  library: 0 on 27538 faces, 2 on 2712, 16 on 244714 and 18 on 918.
- Beside it the engine packs a **six-bit class** from six more mask bits —
  and **field 13 is exactly six bits wide**: every one of the 275882 faces
  holds a value below 64, the largest 62. The six bits turned out to be
  three 2-bit edge codes, the [winged-edge link](#field-13-is-the-winged-edge-link),
  not six flags as this bullet once concluded; either way its groups have no
  reason to be spatial or to track a material.

Two places where the reading here goes further. fparkan leaves the face
record's last eight bytes uninterpreted; six of them are the face's own
normal, checked above. And it describes stream 11 only as "cell accelerator
data" with no semantics; it is the draw order, and its `0x10` opens a batch —
both checked on all 275882 faces.

## Face field 13 is not a patch id

An earlier draft read the last word of the face record as a patch or sector
id, on the strength of its range (0..62, about 57 distinct values per map).
It is not — it is the winged-edge link, above. Grouping faces by it gives
regions that **span the whole map**:
only 25 of 348 groups across six maps are even 20% tighter than a random
subset of the same size, and the median group covers 100% of the map either
way.

It is also interleaved in face order rather than run-length, does not
determine the texture pair or the surface word, and does not track elevation.
Its groups are wildly uneven — 1, 2, 4 and 384 faces on SC_3. So field 13 is
not what a renderer would cull by — but the map does carry a grid, in
[stream 2](#streams-1-and-2-are-the-maps-own-spatial-index), which is.

## The `*M` twin is the material's second track, drawn unlit

43 ground materials name a texture and its `M` twin, and every pair is the
same size with the base in **RGB565** and the twin in **XRGB8888**. They hold
the same picture — correlation 0.94 to 1.00 — but not the same colours.

What the `M` half is becomes obvious once you measure the distance from
neutral grey rather than the brightness. **On 40 of the 43 pairs the `M`
texture sits closer to grey than the base**, and the ones that move furthest
are the ones that started furthest away: `L25`, a near-white snow, goes from a
mean distance of 110 to 12; `L23` from 98 to 15. The three exceptions differ
by about a point. Saturation drops on 36 of 42, and a per-channel least
squares fit of `M = a·base + b` lands a residual of only 2 to 15 levels out of
255 — so the twin is the base put through a per-texture brightness and
contrast, aimed at mid-grey.

**The record does not make them two layers.** A material's second `uint16`
counts *animation tracks*, not layers — see
[07-objects.md](07-objects.md#the-second-count-is-animation-tracks-not-layers)
— and on all 43 the two tracks hold a single key each, track 0 naming entry 0
and track 1 naming entry 1. A caller asking for track 1 gets one texture,
exactly as a caller asking for track 0 does. Nothing in the record binds them
together.

Their entries differ in **lighting**. An entry is a `D3DMATERIAL7`, and on 38
of the 43 the first carries a **white diffuse over a black ambient** and the
second the reverse — a **black diffuse over a white ambient**, which reads as
unlit. An earlier draft concluded the twin is drawn unlit; the draw below takes
only its texture, so those colours are not what shows.

They are not bump maps, which an earlier draft guessed from `Iron_3D.ini`'s
`EMBM=1`; not a mask, which the reader used to call them. Nor are they simply
the 16-bit and 32-bit variants of one texture: a bit-depth copy would not be
pulled towards grey, and would not be pulled hardest exactly where the
original is least grey. They **are** a second texture stage — which a draft
before this one said, and the one after it denied.

### Who asks for track 1 — *read*, and *measured*

**The landscape does, on every face that is not water.** `CShade`'s cell draw
(`Terrain.dll:0x100438c0`) flushes each batch through a lighting helper
(`0x1002b470`, called at `0x10043a3d` and for layer 2 from `0x1002c132`). When
the device supports render phase 9 — `CShade::ConfigureTextureAndAlphaBlendModes`
keeps that answer at `+0xbd8` (`0x10041274`) — and the batch's face is not
water (its face word 1 bit `0x02`), the helper asks the material manager's
slot 3 for **track 1** of a material (`0x1002b4b6`; which one is
[below](#the-microtexture-is-land2weas--read-and-measured)) and makes it the
surface's second stage: track 1's texture as the second texture, its whole
image as the second cell, and phase **9** — `tex0 · tex1 · 2 · diffuse`,
`MODULATE2X`, whose identity is mid-grey
([05-engine.md](05-engine.md#the-render-phase-table)). It then returns no
extra pass; on any other device, or on water, it goes on to build one where
it needs to, textured with track 0 (`0x1002b96f`), for the lights it tests
each vertex against.

The helper runs only while the setting `MicroTexturingOn` is on (`CShade
+0xcc0`, the fifth of the 36 settings, default 1, and no `shade.cfg` ships
to change it), the face carries flag `0x400` (all 173827 level-0 faces do, in the
constant `0x600`), and a per-frame camera flag at `+0xbcc` is clear.

<a id="the-microtexture-is-land2weas--read-and-measured"></a>

**The material it asks is not the face's own: it is `Land2.wea`'s at the same
index** — *read*, and *measured*. The landscape loads `Land1.wea` into its
material manager and then `Land2.wea` into the same manager as a second wear
(`0x100171e1`, then the manager's slot 6 at `0x10017215`, `World3D.dll`'s
wear loader `0x10003b10`, which answers the new wear's index), and keeps that
index for its face records (`0x10018ce9`–`0x10018cef`). A material handle
carries a wear in its high word, and the cell draw builds the microtexture's
handle as **the face's material index plus that wear's index shifted 16**
(`0x100445bd`–`0x100445ce`, and `0x100445fe` for the second material), which
is what the helper asks track 1 of (`0x1002b4a3`–`0x1002b4b6`). The second
stage's coordinates are the item's second pair, **stream 18** (`0x10044931`–
`0x10044946`; the landscape puts chunk 5 in the first pair and chunk `0x12`
in the second, `0x100175b4`, `0x10017641`). So a face draws

```
its Land1.wea material's texture, on stream 5      (a turn in 170 to 256 units)
  × track 1 of Land2.wea's material, on stream 18  (a turn in 20 units)  × 2
  × the vertex's lit colour
```

and its second material, where it has one, the same way with its own pair.
On `KM_6bis`, *The Last Bastion*: `Land1.wea` is `B_S0, L33, L00, L32` and
`Land2.wea` `DEFAULT, L05, L01, L32`, so the mossy rock `L33.0` is drawn under
the gravel `L05M.0`, and the grass `L00.0` under `L01M.0`.

What that reaches (*measured*, level 0 of all 33 maps): **169688 of the 172012
faces that are not water** have, at their material's index in `Land2.wea`, a
material with a second track — all but `L32`, whose own entry `Land2.wea`
names beside it — and 17263 of their 17641 second materials do. None of
the 1815 water faces does, and the draw never asks them. A material with one
track answers with track 0: both of the manager's fetches take a track and
clamp one outside the material's count to 0 (`World3D.dll:0x1000322f`), so
`L32` is doubled over itself. The pairs most worn are `L02` under `L03`
(30256 faces), `L33` under `L05` (25843), `L35` and `L22` under `L13`
(14961, 13070) and `L00` under `L01` (10169): eight materials — `L01`,
`L03`, `L05`, `L07`, `L09`, `L13`, `L17` and `L31` — are the detail of
eighteen others, and four are named beside themselves, `L28`, `L32` and the
two liquid beds.

So on the default settings the ground is the material times a microtexture
times two: where the microtexture is mid-grey it changes nothing, which is
*derived* from the phase and explains why the `M` images are flattened
towards grey. The engine's own names say the rest — the setting
`MicroTexturingOn`, `MicroTexScale`'s 0.05 in stream 18, and the panic when
chunk `0x12` is missing, *"Unable to find microtexture mapping chunk"*.

**An earlier reading here had the twin of the face's own material**, on the
same coordinates, which is the base against a flattened copy of itself and
changes little. It is another material's, sixteen times as fine.

**Two things this entry used to say were wrong.** Slot 3 is not track-less:
it takes `(handle, track, &out)` and uses the global clock, where slot 5 takes
a time as well. And there *is* a five-argument call through slot 5
(`Terrain.dll:0x100454e6`), in `CShade`'s mesh draw on a manager handed to
`CShade::StartMeshRender` (`0x100437c0`) rather than stored where the earlier
search looked. An object mesh passes its track there too — see
[07-objects.md](07-objects.md#who-picks-an-object-meshs-material-track--read).

## How the landscape is lit and fogged — *read*, and *measured*

**A landscape cell is a lit item like a mesh batch.** The cell draw files its
item with flags `0x414` (`0x10044627`), and `0x10` is what
`CStridedPrimitive::RenderVB` hands to the game's own shade
([10-sky.md](10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)).
The item carries the face's material entry whole — diffuse, ambient,
specular and power, copied at `0x1004465e`–`0x10044756` — the cell's light
list (`0x1004482a`), stream 3 as positions and stream 4 as normals
(`0x100448e1`–`0x10044910`), and no colour stream, so the shade makes its
colours. Each vertex is then

```
lit      = max(ambient + Σ light colour × diffuse × cos θ,  scene colour)     kneed past 1
frame    = texture × microtexture × 2 × min(lit, 1)  +  0.8 × what lit has over 1
           fogged by 1 − (d² − start²) ÷ (end² − start²) toward the horizon ahead
```

on the values the textures and the frame store. Three things follow, each of
which the engine had otherwise:

- **the scene colour is a floor, not an addend.** A slope the lights do not
  reach is the scene colour and no brighter, and a lit one is the light alone:
  the engine added the scene colour to every vertex, which paled the whole
  ground by it;
- **the fog is linear in the squared distance**, so the middle distance keeps
  far more of itself than a fog linear in the distance leaves it;
- of the 24 materials any face wears, 22 carry a white diffuse over a black
  ambient — the other two are the liquids, `WATER` and `ENV_NLAVA` — and none
  a specular colour (*measured*), so the ground's lit colour is the lights'
  own, and a light past 1 whitens it.

~~A basement corner's normal is zero, so it takes no directional light and
stands at the scene colour~~: it is *read* lit by the faces that share it, and *seen* lit
([The insertion fills the zero in](#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner--read-and-measured)); liquid surfaces are in
[Water reflects](#water-reflects--read-and-measured).

*Measured* on *The Last Bastion*'s briefing at 43.5 s ("Let's Play - Parkan:
Iron Strategy, Part 4", Qqs8_i9IeUU, 16:12.5), mean colours over the same
areas, the recording converted by the video's own matrix:

| area | recording | engine before | engine after |
|---|---|---|---|
| near hill, lit face | (76, 115, 26) | (90, 129, 30) | (78, 118, 28) |
| the hill behind it, unlit | (35, 57, 11) | (91, 136, 27) | (37, 61, 13) |
| far hill, half fogged | (77, 123, 20) | (99, 160, 24) | (79, 126, 21) |

and across the whole picture in an 8 × 10 grid the two now agree to within
about ten levels in every cell of the ground: the same dark valleys and the same patches
of moss, because the rock's texture lies across the hill once and not
sixteen times. Before, the engine's ground was a fine pale pattern washed
toward the fog.

## The map is stored twice, at two levels of detail

Every grid square names two cells, and they are not two patches of ground:
they are the **same** ground, twice. Level 0 is the mesh as authored and level
1 a simplification of it, and a renderer draws one of them per cell.

Four things say so, and each is checked on all 33 maps:

- **The levels do not interleave.** The cells' runs chain end to end and level
  0's cells come first, so each level is a single slice of the face array:
  level 0 is `[0, split)` and level 1 the rest, where `split` is the first
  face of cell `squares`.
- **Each level covers the whole map on its own.** A random point of any map
  lands inside exactly one face of level 0 and exactly one of level 1. Their
  plan-view areas each come to 1.00 of the map's footprint.
- **Level 1 introduces no new vertices.** Every vertex it uses, level 0 uses
  too — which is what a mesh simplifier produces and what a second patch of
  ground would not.
- **Level 1 is coarser.** It holds no more faces than level 0 in any of the
  **7488** cell pairs, fewer in 6387 of them, and 102055 faces against 173827
  across the library.

### Drawing both is what made the ground flicker

Where the simplifier left a triangle alone the two copies are bit-identical —
**46186** of level 1's faces repeat a level-0 triangle exactly, between a
fifth and two fifths of a map. Those are easy to spot and an earlier draft
filtered them, calling them "duplicated faces" and guessing the engine "draws
one patch or the other". Half right: the other **55869** are the faces the
simplifier *did* change, and they are not identical to anything — they sit a
fraction of a unit from the surface they replace.

That residue is what a viewer sees as flicker. Over gently sloping ground the
two surfaces graze each other and z-fight along thin wandering seams; over
steep ground they part company by up to 70 units and the coarse level breaks
through the fine one as streaks along the ridges. The faces in the thin band
sit on a median slope of 14° to 33°, the ones that separate grossly on 24° to
49° — which is why the flat basins flickered and the mountains looked noisy
rather than doubled.

`LandMesh.lod_faces(0)` returns the fine level and the viewer draws that:
**173827 triangles instead of 275882**, one surface everywhere, and no seams.
Both levels are packed — the coarse one costs only its indices, since its
vertices are a subset of the fine one's — and the **Coarse ground** button
switches between them. The game switches per square by distance, level 1 from
three squares off the eye's (*read*, [11-effects.md](11-effects.md#bolts-streams-and-fades--read-and-measured));
a survey camera frames the whole map, so here it is a toggle. The engine draws
each square at the game's level for it (2026-12-18): a square's level-0 cell is
`cells[x × down + y]` and its level-1 cell that plus the square count, on all
7488 shipped squares, whose cells' boxes are laid column by column; and level 1
wears no pair, liquid or bed that level 0 does not, on any of the 33 maps
(*measured*), so the one set of groups draws either. A square a building's patch
has reached stays at level 0
([below](#which-squares-a-buildings-patch-lists--read-and-measured)).

An earlier deduplication pass — keep the first face of each set of triangles
with identical positions — is gone. It removed exactly the 46186 the
simplifier had not touched and kept every one that flickered.

### Which squares a building's patch lists — *read*, and *measured*

A square a building's patch has reached is drawn at level 0 at any distance: the
draw keeps level 0 on a square whose list at `+0x7b68` is not empty
(`Terrain.dll:0x1001c25f`–`0x1001c29e`). **The patch lists a building on every
square whose box, closed, one of the faces its insertion laid meets** (*read*
2026-12-20).

`CLadnscape::Patch()` (`0x1001e580`) is handed the insertion's new corners and
faces and its list of (old face, new face) pairs (`0x10014518`). The landscape
keeps one 8-byte record per face slot, the face's address and the number of the
patch that put it there (`+0x278`), the map's own faces first; the landscape is
patch 0 itself, its constructor setting the count to 1 (`0x10017410`). The
insertion lists each face its two builders made as (−1, *i*) once both have run
(`0x10011e4d`–`0x10011e72`), the faces round the cut it copies back over their
own slots as (*n*, copy) ([above](#how-the-laid-faces-are-linked--read-and-measured)).
The patch writes a deleted face's slot with its own number, below `0x1000`
(`0x1001e68d`–`0x1001e6b1`), a copy over its slot (`0x1001e636`–`0x1001e687`) and
a new face into a free slot past the map's own (`0x1001ea84`–`0x1001eb10`), each
tagged with its number. Then, for every square, it asks every slot past the map's
own that holds a face of this patch (`0x1001ec31`–`0x1001ec64`) of `Ngi32.dll`'s
export 203 with the face's three corners (`0x1001ecb3`–`0x1001ed10`), the square's
centre at z 0, its origin plus (*i* + ½) squares (`0x1001eb7c`–`0x1001ebdd`), the
reciprocals of a square's sides the constructor keeps (`+0x14` and `+0x18` of the
grid record, `0x10017c3f`–`0x10017c78`), 0.0001 for z, and no flags
(`0x1001ed12`–`0x1001ed45`). A yes adds the face to the square's own list
(`0x1001eed0`, at `0x1001ed6f`) and, the first time for that square, the building
to the list the draw asks (`0x1001edf0`, at `0x1001edae`).

**Export 203 is `mrnParaIntersectsPoly`** (`Ngi32.dll:0x10001c80`; 205 beside it
is `mrnCubeIntersectsPoly` and 202 `mrnPointInPoly`). It moves each corner by the
centre and multiplies it by the three scales (`0x10001cb2`–`0x10001ce9`), takes
the face's normal from its corners when it is handed none, (corner 1 − corner 0) ×
(corner 2 − corner 0) (`0x10001cfa`–`0x10001dbd`, the product at `0x10002240`), and
asks a box of half a unit about the origin (*read* 2026-12-20, the whole of it):

1. **A corner within ±0.5 on every axis says yes** (`0x10001554`–`0x100015df`, the
   ±0.5 at `0x100311f0` and `0x100311f8`).
2. **Every corner beyond one plane says no**: one of the box's six sides
   (`0x100015e1`–`0x100015f1`); then one of the twelve through its edges, x + y,
   x − y, x + z, x − z, y + z or y − z past +1 or −1 (`0x1000160a`–`0x1000178e`, the
   ±1 at `0x100311e0` and `0x100311e8`); then one of the eight through its corners,
   (z + y) + x, (y + x) − z, (x − y) + z or (x − y) − z past ±1.5 (`0x100017d0`,
   `0x10031200` and `0x10031208`).
3. **Then each edge in turn, corner 0 to 1, 1 to 2 and 2 to 0, and the first that
   meets the box says yes** (`0x10001316`–`0x10001340`). An edge from p to q, d =
   q − p, misses the box where both its ends lie past one side along an axis, or
   where across an axis and d it passes wide: (pₐ d_b − p_b dₐ)² above
   (½ (|dₐ| + |d_b|))², for (a, b) the axes after x, after y and after z in turn
   (`0x100011e0`). The game sums dₐ by the sign of d_b and d_b by dₐ's, which is the
   same sum but for its sign.
4. **Then the box's diagonal along the signs of the normal is asked of the face's
   plane** (`0x10001342`–`0x10001446`). A normal of no length says no. The diagonal
   meets the plane at t along each axis, t = ((c₀z n_z + c₀y n_y) + c₀x n_x) ÷
   ((|n_x| + |n_y|) + |n_z|), and a t whose (t + 0.5)(t − 0.5) is above 0 says no.
   **The point it meets the plane at says yes if the face winds round it**
   (`0x10001000`), seen along the normal's largest axis, the later of two that are
   equal, its other two taken as u and v in the turn the normal's sign on it gives:
   an edge with one end beyond the point along u and the other not counts +1 if its
   far end is the one beyond and −1 if its near one is, where it passes the point at
   or below it along v — by its ends where both lie to one side of the point along
   v, the near one at or below it, and otherwise where (h_v − p_v)(q_u − p_u) is not
   below (q_v − p_v)(h_u − p_u) in the edge's own sense. A count other than 0 is a
   yes.

Each sum, difference and product is a single float, rounded as it is made, and
made in that order, for the processor runs in single precision there (below). So
the box is the square's own, **closed** — a corner at
exactly 0.5 is in it — and 10,000 tall, which every laid corner lies well inside
(the furthest 397 from z 0, *measured*).

So what is asked is the faces the insertion laid, its pieces outside the outer
contour and its footing, and nothing else. The map's own faces round the cut,
copied back over slots below the map's count, are not asked; an earlier
building's piece copied back is, and lies on squares that building listed.

**The processor runs in single precision there** (*read* 2026-12-20). Each
module's C runtime sets it to double precision as the module starts,
`_controlfp(_PC_53, _MCW_PC)`, the push of `0x10000` under `0x30000`
(`Terrain.dll:0x1008f7e5`, from its start-up at `0x1008db42`; the same in each of
the thirteen modules whose runtime carries floating point, `World3D.dll:0x10018151` and
`Ngi32.dll:0x1002b165` among them). Three things keep it from the patch:

- **The render device's end of frame sets single precision**, round to nearest and
  every exception masked, whenever it finds the control word otherwise
  (`Ngi32.dll:0x10006d07`–`0x10006d3f`, slot 11 of the 3D render interface, before
  its blit or flip).
- **`World3D.dll` reads the control word before every library it loads while the
  game runs and restores it after**, `_control87(0, 0)` and `_control87(word, ~0)`:
  `Terrain.dll`, `Effect.dll` and `Control.dll`, whose settings its set-up asks for
  (`0x10014acc`–`0x10014bce`, the last through `0x100149e7`–`0x10014a4a`, and again
  `0x1000a1c5`–`0x1000a328`), and every component `Comp.ini` names (`0x10014860`,
  `0x10014883`), `terrain.dll` for the landscape and the buildings among them. A
  module's start-up, which is what sets double precision, runs inside the load. The
  one load it leaves open is the runtime's own, of `user32.dll` for its error box
  (`0x1001eab1`).
- **The loading screen ends a frame each time it is drawn** (`iron3d.dll:0x10069c00`,
  slots 13 and 11 of the render interface at `0x10069e80` and `0x10069e87`), and the
  mission's load draws it after each of its steps: after the lodes
  (`0x100a269f`), and then at once comes the placement, buildings first
  (`0x100a26c3`).

So when a building's patch asks its squares the processor is in single precision.
Nothing else in the game moves it: `fldcw` is in 181 places over 13 modules, and in
none of `Net.dll`, `Joystick.dll` or the executable, and every one but the end of
frame's is the statically linked runtime's — its `_control87`, which only the
start-up and `World3D.dll`'s loads call, and its float-to-integer conversion and
mathematical functions, which load the word they found before they return; and
its `fnsave` and `fnstenv` are each put back by the same routine's `frstor` or
`fldenv`. The same search finds the end of frame's (`0x10006d3f`), the control. No
module starts a thread: none imports `CreateThread`, where the same search of the
imports finds `Ngi32.dll`'s `SetThreadPriority`. What the DirectX runtime does
inside its own calls is not in the install; the flag the game hands it with every
cooperative level, `DDSCL_FPUSETUP` (`0x10006676`), is the one by which an
application says it keeps single precision itself, as the end of frame does.

*Measured* with openparkan's insertion over **all 167** buildings the missions
place, on 27 maps, each mission's in its order: the patches list **766 squares**.
**514** are those a laid face overlaps by more than a millimetre inside the box.
The other **252** a laid face reaches only within a millimetre of the box's edge,
as a piece does whose corner is one of the landscape's own on the line between two
cells. Exactly, the box being closed, every such square would be listed, 371 of
them. In single floats a corner on that line, moved to a square's centre and
scaled, comes to 0.5 or just past it as its bits fall, and **3245 of the 9602**
face-and-square pairs that meet within a millimetre of an edge come out in.
**89 squares no corner decides** — no laid face has a corner in the box, and one is
asked past its corners — and **52** of them are listed; each is reached by an edge.
Which corner of a face comes first changes nothing: turning each face's corners
round, so that the second or the third comes first, moves no answer of the
117,746 pairs of a laid face and a square beside its corners'
(`every_placed_buildings_patch_lists_each_square_its_laid_faces_meet`).

openparkan listed every square holding a level-0 face the outer contour meets
before (*inferred*): **516**, the 514 and two squares of KM_14 whose faces all lie
under a building's inner ring, which no laid face reaches. Then it asked the laid
faces as read but settled a face no corner decides exactly, **761**. It now asks
them as the export does, in single floats and in its order
(`terrain::Levels::scaled`, `terrain::meets_unit_box`), 766. Settled exactly
instead, 5 squares change: each is listed by an edge between two of the map's own
corners that passes a corner of the box by about 10⁻⁸ of a side, which the single
floats' products bring to touching it. Had the processor run in double precision,
the centre would be rounded once, not three times: that alone moves **82** of the
squares, and the whole move and scale made in double precision the same 82. The
corners the engine computes itself, where the contour crosses a face's edge, are
its own bits and not the game's; the edges that decide those 5 squares are the
map's own.

## Water reflects — *read*, and *measured*

A lake is not drawn with its own texture, and not with a fixed environment
map or the dome's colours. **It is the scene drawn a second time, through a camera
standing at the eye mirrored in the water plane** (`Terrain.dll`). There are
two ways of doing that, and the shipped `Iron_3D.ini` picks the second; the
machines both recording series were made on ran the first
([below](#what-the-recording-shows--measured)):

- **`REFLECTION`**: the mirrored scene is drawn into the frame, and the
  scene's camera leaves the water faces out, so the lake is a hole in the
  ground the mirrored frame shows through. The mirrored camera draws them
  itself, in a pass of their own, wherever its eye stands: **a tenth of the
  liquid over nine tenths of what it mirrors**, and the liquid's microtexture
  doubled into that ([below](#what-the-mirror-draws--read-and-measured)).
- **`REFLECTION_SHIFTED`**: the mirrored scene is drawn into a small texture,
  the liquid's own faces in it at a tenth of themselves, and each water face
  draws that texture through an environment-mapped bump map, tinted by its
  lit colour.

### The settings — *read*

`Terrain.dll`'s 36 render settings are named by `0x1005eb10`, each through
`0x1005f390` (a name, a type — 0 float, 1 int, 2 bool — and a group), and
kept at `0x100a6cac` + 4 × index. The defaults are set at `0x1005fa80`, and
no `shade.cfg` ships to change them ([10-sky.md](10-sky.md#the-render-settings)).
The water's:

| index | setting | type | default | set by |
|---:|---|---|---|---|
| 25 | `UseEmbossBump` | bool | 1 | `EMBOSS_BUMP` (`iron3d.dll:0x1006177b`) |
| 26 | `UseReflections` | bool | 1 | `REFLECTIONS` (`iron3d.dll:0x10061736`) |
| 30 | `UseEMBMReflections` | bool | 0 | `EMBM` (`iron3d.dll:0x10061795`) |
| 31 | `EMBMCoeff00` | float | 0.01 | — |
| 32 | `EMBMCoeff11` | float | 0.01 | — |
| 33 | `EMBMMaxVal` | int | 64 | — |
| 34 | `EMBMBumpTile` | float | 100 | — |
| 35 | `EMBMBumpMove` | int | 10000 | — |

`iron3d.dll` reads `Iron_3D.ini` at load (`0x10061310`) and sends each key,
as 0 or 1, through the game-settings object to group 30, the page
`Terrain.dll` registers as `0x1e`: `REFLECTIONS` as setting 26, `EMBOSS_BUMP`
as 25 (besides `World3D.dll`'s `0x6d`, [02-texm.md](02-texm.md)), `EMBM` as
30. **The install's ini says `REFLECTIONS=1` and `EMBM=1`, so the game runs
the `REFLECTION_SHIFTED` way** (*measured*). `CShade` copies settings 26 and
30 when it is built (`+0x1668`, `+0x166c`; `0x10046da5`).

### The reflection camera — *read*

`CLandscape::Initialize` makes it only while `UseReflections` is on
(`0x1001fde4`): a `CCamera` (`0x100839c0`) named `REFLECTION_SHIFTED` when
`UseEMBMReflections` is on (`0x1001fe75`) and `REFLECTION` when it is not
(`0x1001fec9`). The name is its mode, `+0x1a0`: 2 or 1, and 0 on every other
camera (`0x10083a54`). Its buffering camera (`CBufferingCamera`,
`0x100813e0`) is told where to draw (slot 7, `0x10081e80`):

- `REFLECTION` draws into the frame, over the whole screen, with a
  perspective projection;
- `REFLECTION_SHIFTED` draws into a texture `CShade` makes for it
  (`0x10041370`) and copies itself there when its draw ends (`0x10081d02`):
  square, the largest power of two not above the screen's smaller side but
  at most 256 (`0x100423a0`) — **256 at 640 × 480 and at every size above** —
  with a window projection (mode 2, `0x10081f20`).

Both start with a field of view of 1.7 (slot 10, `0x10081f60`; read back by
slot 17, `0x10082120`) and flags 1. A buffering camera's projection (slot
29, `0x10081a40`, set up each time its draw begins) passes a near plane of
**5** and a far plane of **700** (`0x10081a76`). A camera's transform is a
matrix whose columns are its forward axis, its left, its up and its position:
`Ngi32.dll` builds the view from it with forward as depth, left negated as x
and up as y (`0x10009450`).

### When it draws — *read*

`CCamera::Render` (`0x100844c0`), for a camera of mode 0, runs:

1. with `UseReflections` and `UseEMBMReflections` both on: **the reflection
   draw**, then a clear of the device's depth buffer (render slot 10, `Clear`
   with `D3DCLEAR_ZBUFFER` and z 1, `Ngi32.dll:0x10007ca0`);
2. the world's `0x800` pass, and the end of that render;
3. with `UseReflections` on alone: the reflection draw, and the depth clear;
4. the world, and the `0x1000` pass.

The reflection camera itself hands the world the pass flags `0x120`
(`0x10084762`) and never reflects. What those flags, and the camera's own object
mask, leave out of the mirror is [below](#what-the-mirror-draws--read-and-measured).

**The reflection draw** (`0x10083e20`) does nothing when the map has no
water — `ITerrain` slot 11 answers −1 (`0x10083e7d`) — or when no water face
was met in the frame before: the cell draw sets `CShade +0x1671` when it
meets one (`0x10044488`), the end of each frame moves it to `+0x1670`
(`0x10046b40`), and the draw asks for that (shade slot 25, `0x10042910`).

**What "met" is** (*read* 2026-12-18). The byte is set only by a camera of mode 0, the
scene's, with `UseReflections` on (`0x1004445e`–`0x10044483`): the mirror's own draw of the
liquid never sets it. It is set for a face of the water bit, `0x20000` of the face record's
first dword (`0x10043bed`–`0x10043bf9`), that the cell draw reaches: a cell the landscape's
walk finds seen (`0x1001c1d6`), and the walk hands the cell draw the faces of its square's
cell at the level it chose (`0x1001c2a8`–`0x1001c35f`), the bed faces passed over first
(`0x10043c43`), and an eye under the liquid passing over the water's as well (`0x10043c5a`). And
a cell not wholly inside the six planes — any corner of its box outside one of them, or the
eye's own cell, which is not asked (`0x1001c0c0`–`0x1001c19f`) — has the shade's clip byte
`+0xca8` set (`0x1001c2e8`–`0x1001c315`, slot 15), under which each face is put to
`g_FastProc +0x60` first and passed over where its three corners all lie outside one plane
(`0x100441c2`–`0x10044230`; the routine, `Ngi32.dll:0x10018c50`). The planes are those of
group 0's layer 0, as the walk's (`0x10045fac`–`0x10046005`, the shade's `+0x770`, whose
`+0x1f0` is its `+0x960`). So the mirror is drawn in a frame after one whose scene drew some of
a liquid's surface in its view, and the frame's end clears the byte for the next
(`0x10046b6d`); a mission's first frame has none (`0x100421f5`). *Measured*: on all 11 maps
with water a square's level-0 and level-1 cells hold a liquid face alike, 2240 squares of
2240, so the level does not matter to it; and on Mission 01, from 3 m over the ground on a
100-unit lattice, 291 places that are not over the water, looking each of 8 ways with the hero's
field on a 4:3 view, **1106 of the 2328 views meet no liquid** and draw no mirror after them.
openparkan draws its mirror so (`parkan_world::fx::Sight::meets_liquid`), where it drew one in
every frame of a map with water; the water's surface in a frame with no mirror shows the
texture as the last mirror left it, as the game's `REFLECTION_SHIFTED` surface reads it
whatever the mirror did (`0x10043af4`–`0x10043b39`).
Otherwise, with *h* the water level and (*x*, *y*, *z*) the eye, it gives the
reflection camera the scene camera's field of view and flags, and then:

- **`REFLECTION`**: the scene camera's transform reflected in the plane
  *z* = *h* — the identity with −1 for z and 2*h* in z's translation
  (`0x100842f8`, multiplied at `0x100843ce`).
- **`REFLECTION_SHIFTED`**: a transform at the mirrored eye (*x*, *y*,
  2*h* − *z*) whose forward axis is world +z, left +y and up +x
  (`0x1008409c`): **it looks straight up out of the water**, a mirrored frame.
  Its window (slot 27, `0x10081f90`) is the water box below, seen from that
  transform at depth *d* = *z* − *h* (`0x100842e2`). `Ngi32.dll` projects a
  window (left *l*, top *t*, width *w*, height *v*, depth *d*) as a
  perspective one (`0x100070d3`): x′ = 2*d*/*w* · x + (2*l* + *w*)/*w* · z,
  y′ = 2*d*/*v* · y − (2*t* + *v*)/*v* · z, w′ = z, with depth
  far/(far − near) · (z − near). So the texture holds the whole water box as
  the mirrored eye sees it: every point of the water plane lands on its own
  texel, whichever way the player looks, which is what a planar mirror needs
  (*derived*).
- Then it sets clip plane 0 to (0, 0, 1, 0.5 − *h*) (render slot 19,
  `SetClipPlane`, `Ngi32.dll:0x10008aa0`), enables it (render state 152,
  `CLIPPLANEENABLE`), draws the reflection camera, and disables it
  (`0x10084426`–`0x10084483`): **nothing below *h* − 0.5 reaches the
  reflection**.

### The water box — *read*, and *measured*

At load the landscape widens an empty box — every corner ±`FLT_MAX`
(`0x1001d5d0`) — by the vertices of every face whose first word, field 0 and
field 1 read as one dword, carries `0x20000`: field 1's bit `0x02`, the water
faces (`0x10017e6e`). Its interface `0x22` (`+0x144`, `0x1001a182`) hands
out, from slot 3 (`0x10022630`), the box's four top corners at the water
level: (min x, min y), (max x, min y), (max x, max y), (min x, max y).

*Measured* on the 11 maps with water: Tut_1's box runs from x 385.5 to 1480.5
and y 255.8 to 1531.7 at *h* −1.7255, 1095 × 1276, **4.28 × 4.98 units a texel**
of the 256 texture. The boxes run from 119 × 663 (0.47 × 2.59 a texel) to
`Net_2_07`'s whole 3793-unit map (14.8).

### How a water face draws — *read*

`CShade`'s cell draw (`0x100438c0`), for a camera above the water:

- **a liquid-bed face** (field 0 `0x2000`) **is not drawn** (`0x10043c43`,
  `0x10043c9f`), whatever the settings;
- **a water face**, with `UseReflections` on, marks the frame (above), and:
  - under `REFLECTION` **is not drawn** by the scene's camera (`0x1004449b`);
  - under `REFLECTION_SHIFTED` its batch draws as a surface of its own
    (`0x1002ca80`, called at `0x10043b39` and `0x100443cb`): the batch's
    vertices and colours, with two new UV sets, two textures and render
    phase 10.
- With `UseReflections` off a water face draws its material like the ground.

**The test, branch by branch** (`0x1004445b`–`0x1004454b`). A water face is
passed over only when all four
hold: `UseReflections` is on, the face is water, the drawing camera's mode
word `CShade +0xbcc` is 0, and `UseEMBMReflections` is off (`0x1004449b`).
The first three alone mark the frame (`0x10044488`). A face that is not passed
over is drawn through the ground's own builder, and what differs is **where
its item is filed**: a ground face in group 0, layer 0 (`0x10044550`), a water
face in **group 1** (`0x10044510`), at **layer 12** where `UseReflections` is
on and `UseEMBMReflections` off (`0x1004452f`) and at **layer 1** otherwise
(`0x1004453b`); the pair goes to the prim buffer's add with the item
(`0x10043b59`–`0x10043b72`, and `0x10043b8f` for the ordinary surface). Layer
12 is the one layer of group 1 whose pass is of type 5
([10-sky.md](10-sky.md#the-dome)). Under `REFLECTION_SHIFTED` the flush hands
a water batch to `0x1002ca80` only while the mode word is 0 (`0x10043af4`–
`0x10043b39`, and the three flushes like it at `0x100440f6`, `0x1004438f` and
`0x10044dcf`); with the word set it is an ordinary surface. And **a water face
takes the microtexture's flag whatever the mode word says** — the test that
drops it under a camera of another mode asks first that the face is not water
(`0x1004455e`–`0x100445a4`) — so a liquid that is drawn as itself carries its
`*M` twin's texture into the builder. *Measured*: all 2624 `ENV_NLAVA` faces carry
`0x608`, the `0x400` among it, and their twin on all four maps is
`ENV_NLAVA_M`, `LAV07.0`.

So layer 12 is reached only by a camera whose mode word is not 0, under
`REFLECTION`: a liquid drawn as its own material, in a pass of its own kind,
in a frame the mirrored scene is drawn into — and the reflection camera is
such a camera: its mode, 1, is handed to its buffering camera, which is where
the word comes from ([below](#not-established)). So under `REFLECTION` the
mirrored camera draws the liquid and the scene's camera leaves it out, where
this page had the liquid drawn by neither. **That is the one path read here
on which a liquid's own texture and its reflection share a frame**, and how
they share it is the item's blend, below.

**What the mirror's camera does to a liquid's item** (`0x10044781`–
`0x100447e6`). The cell draw copies the face's material into its item and sets
the item's blend mode to 0 (`0x10044777`); then, where `UseReflections` is on,
the face is a liquid's and the under-water flag `+0xbb0` is clear, it
overwrites the item's copy of the ambient alpha with **0.1**
(`0x100447d9`, `0x3dcccccd`) and its blend mode with **4**,
`SRCALPHA`/`INVSRCALPHA` (`0x100447e6`) — unless `UseEMBMReflections` is on
and the mode word is 0 (`0x1004478d`–`0x100447af`), which is the scene's
camera under `REFLECTION_SHIFTED`, whose water the flush hands to its own
surface. The scene's camera under `REFLECTION` passes over the liquid before
it gets here (`0x1004449b`), so **the item this reaches is the mirror's, in
either mode**: the mirror's camera has the mode word set and its under-water
flag clear wherever its eye stands. The ambient alpha is the vertex's alpha,
the shade making it the copy at `+0x90` times the item's alpha stream in alpha
mode 2 ([10-sky.md](10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)),
the mode a liquid's item is given with stream 14 for its stream
(`0x100449bf`–`0x100449fa`); and the mode at `+0xcc` is what the item render
hands the device (`0x100302d0`), before its two depth bytes, `+0x12c` as
`ZENABLE` and `+0x12d` as `ZWRITEENABLE` (`0x100302e9`, `0x10030306`).
*Measured*: all **1815** liquid faces of the 33 maps' fine level — 503 `WATER`
on 7 maps and 1312 `ENV_NLAVA` on 4 — carry stream 14 at 1.0 on every one of
their 5445 corners, and none a second material. So in the mirror **a liquid
is a tenth of its own lit face over nine tenths of what lies behind it**:

- under `REFLECTION`, at layer 12 with the depth test off (`0x10044984`) and
  the depth write on, after every other layer of the mirror, the sprites'
  among them;
- under `REFLECTION_SHIFTED`, at layer 1, depth-tested and written
  (`0x10044990`, `0x100449b8`), after group 0 and the sky's layer 0 and before
  the see-through batches of layer 5 and the sprites of layer 6, which its
  depth then hides: from the mirrored eye the liquid's plane is nearer than
  anything it mirrors.

Under `REFLECTION_SHIFTED` a liquid's face takes no microtexture in any
camera (`0x100447f0`–`0x1004480e`); under `REFLECTION` the mirror's liquid
keeps it, and draws it in the layer after its own, 13
([A liquid's microtexture](#a-liquids-microtexture--read-and-measured)).

**What the reflection camera draws of the landscape** (`0x10043bff`–
`0x10043d11`). The bed and under-water tests above are the scene camera's:
they run only while the mode word is 0 (`0x10043c12`). A camera of another
mode is asked less. With the under-water flag `+0xbb0` clear it passes over
the beds and draws every other face, **the water's among them**
(`0x10043cea`–`0x10043cff`) — as an ordinary surface, the flush having the
`REFLECTION_SHIFTED` one only for the scene's camera; with the flag set it
would draw the beds and nothing else (`0x10043d01`–`0x10043d11`). **For the
mirror's camera the flag is never set**: the shade works it out as each
camera's draw begins, and only while the mode word is 0 — with the word set
it stores 0 and asks nothing (`0x10046658`–`0x1004666e`; *Under the water it
turns round*, below). An earlier reading here had the
mirror draw the beds alone while its eye stood over a lake. So the mirror's
camera draws every face but the beds, the liquid's own among them, **wherever
the eye stands**; what that does to the picture, and why the recordings show
otherwise, is [below](#what-the-mirror-draws--read-and-measured).

**Which mode a machine runs is its `Iron_3D.ini`'s, and nothing else's.**
`CShade` copies settings 26 and 30 as they stand (`0x10046d94`–`0x10046dbc`),
with no test of the device between, and `iron3d.dll` sends `REFLECTIONS` and
`EMBM` as the file has them (`0x10061736`, `0x10061795`). Compiled, setting
30 is 0, which is `REFLECTION`. **A file with no `EMBM` line sends 0 too**
(*read*): each key is read by `GetPrivateProfileStringA` with the default
string `"error"` (`iron3d.dll:0x10005513`–`0x1000551a`, the reader called at
`0x10061402` for `EMBM`; the subtitles' key is read the same way,
[21-briefing.md](21-briefing.md#when-it-runs--read)) and turned into a number
by the runtime's `atol` (`0x1006140a`, through `0x100b47bb` to `0x100b4730`),
which finds no digit in it. So a machine whose ini names `REFLECTIONS=1` and
not `EMBM` runs `REFLECTION`, and one that names neither runs no reflection.

**The `REFLECTION_SHIFTED` surface** (`0x1002ca80`), for a vertex at
(*x*, *y*) and the box from (*x*₀, *y*₀) to (*x*₁, *y*₁):

| | |
|---|---|
| texture 0 | a 32 × 32 bump map `CShade` makes (`0x100425cd`, `0x100491e0`) |
| texture 1 | the reflection |
| UV set 1 | u = 1 − (*y* − *y*₀)/(*y*₁ − *y*₀), v = 1 − (*x* − *x*₀)/(*x*₁ − *x*₀) |
| UV set 0 | `EMBMBumpTile` × set 1 + *t* on both, *t* = (clock ms mod `EMBMBumpMove`) ÷ `EMBMBumpMove`: the bump map repeats 100 times across the box and drifts one tile along its diagonal every 10 s |
| bump matrix | 00 `EMBMCoeff00`, 01 and 10 zero, 11 `EMBMCoeff11`; luminance scale 1, offset 0 (`0x1002cd1e`–`0x1002cd66`, [below](#how-far-the-bump-displaces--read)) |
| phase | 10 (`0x1002cdc3`) |

**Phase 10** is `Ngi32.dll`'s record 16 (table at `0x10036a30`): stage 0 is
`BUMPENVMAP` of texture 0, stage 1 is texture 1 × diffuse, and the alpha is
the diffuse's; both stages filter by point, and the record turns on the alpha
test (`GREATEREQUAL`). So the water shows **the reflection, displaced by the
bump map, times the face's lit colour** — `WATER_M`'s is `(99, 212, 255)`,
`WATER`'s `(77, 106, 255)` — and neither water texture is drawn at all.

**The bump map** (`0x100491e0`): the texel in column *i* and row *j* holds
du = round(`EMBMMaxVal` × cos 4π(*i*/32 + *j*/32 − 1)) and dv the same with
sin, as two signed bytes (cos `0x1008e160`, sin `0x1008e820`; π is taken as
3.14159) — a wave of constant length 64 turning along the diagonal, two
turns across a tile.

#### How far the bump displaces — *read*

The matrix is the pass's, not the item's. The water surface asks the prim
buffer for group 1's layer 1 (slot 3 with 1 and 1, `0x1002ccec`–`0x1002cd01`)
and that pass for the six words at its `+0xa0` (pass slot 9, `0x10031c20`,
which answers `this + 0xa0`), and writes them: `EMBMCoeff00` (setting 31,
`0x1002cd29`), 0, 0, `EMBMCoeff11` (setting 32, `0x1002cd50`), **1.0** and 0
(`0x1002cd5c`, `0x1002cd66`). Each pass, as it begins (`0x1003d760`), copies
its six words to the static block at `0x100a5d10` (`0x1003d8bf`–`0x1003d90f`);
the item's render, for an item of phase 10, puts the item's two textures in
front of them (`0x100a5d08`, `0x100a5d0c`; `0x1003032a`–`0x10030348`) and
hands the block to the render's phase setter, slot 30, in place of a texture
(`0x1003034f`–`0x10030361`). `Ngi32.dll`'s setter (`0x10008750`) takes a block
for phases 10 and 11 alone (`0x1000877e`, `0x100087a8`) — textures 0 and 1 from
its first two words — and sets stage 0's `BUMPENVMAT00`, `01`, `10`, `11`,
`BUMPENVLSCALE` and `BUMPENVLOFFSET` (stage states 7, 8, 9, 10, 22, 23) from
the other six, each through the device's `SetTextureStageState` and its cache
at `+0x444`… (`0x100087b1`–`0x10008887`). So **the bump matrix is 0.01 on its
diagonal and 0 off it**; phase 10 is `BUMPENVMAP`, which does not read the
luminance pair.

**The map's texels are `V8U8`.** `CShade` makes the bump map through the
render's slot 28 (`0x10042734`, `call [+0x70]`) with flags `0x800000 | 0x20`
(`0x10042619`, `0x1004268e`), and slot 28 (`0x10007e50`) turns `0x800000`
into pixel format 88 (`0x10007ee0`–`0x10007ef1`) — the one whose availability
word the slot tests at `0x1003466c`, and the six words before it
(`0x10034654`) read flags `0x80000`, `DDPF_BUMPDUDV`, 16 bits, du mask `0xff`,
dv mask `0xff00` and no luminance; the next entry, 556, is `0xc0000` with a
6-bit luminance at `0xfc00`, and nothing asks for it
([02-texm.md](02-texm.md#not-established) names both formats). The fill puts
du, the cosine, in the low byte and dv, the sine, in the high
(`0x10049341`, `0x1004934d`). So the lookup into the reflection moves by
0.01 × du along u and 0.01 × dv along v, with du and dv the bytes as the
device reads a signed byte, and **at most 0.01 × 64 of whatever 1 is to the
device**: 0.005 of the box at 127 or 128 for 1, which is 5.5 units across
Tut_1's 1095 and 1.3 texels of the 256 reflection.

**Under the water it turns round.** The frame's flag `+0xbb0` (`0x100466d5`)
is set when `IWorld` slot 8's vertical search for class-2 faces — the liquid
surface Control.dll asks for too ([24-motion.md](24-motion.md)) — finds one at
the camera's position (`+0xb98`, column 3 of the camera's matrix) not below
the camera. Then, with `UseReflections` on, only bed faces that are not water
draw; with it off, beds and water. **The search runs only for a camera whose
mode word is 0**: under any other the shade stores 0 and asks nothing
(`0x10046658`–`0x1004666e`), so the mirror's camera, under the water by
construction, never sets the flag. An earlier reading here *derived* the
opposite, that it set it whenever its eye stood over a lake.

### A liquid's microtexture — *read*, and *measured*

**It is an item of its own, doubled over the liquid.** The flush hands an item
that carries the microtexture's flag to `0x1002b470` (`0x10043a3d`, and the
three flushes like it at `0x1004402a`, `0x100442b7`, `0x10044cf6`) with the
face's water bit as its last argument. On a device with render phase 9
(`CShade+0xbd8`, `0x1004124a`–`0x10041274`) the routine makes a ground face's
microtexture the second stage of the face's own item and returns
(`0x1002b4a3`–`0x1002b50d`); a liquid's skips that whatever the device
(`0x1002b49d`) and gets an item of its own:

- **every triangle of the batch.** The ground's own passes, on a device without
  phase 9, take only a triangle with a corner within 260 ÷ the camera's field
  of view of the eye (`0x1002b538`–`0x1002b547`, `0x1002b5fd`–`0x1002b86b`); a
  liquid's triangles are not measured (`0x1002b5f3`);
- a copy of the item's vertices, normals and frame, and of its `+0xf0` block
  (`0x1002be70`, `0x1002b8a0`), on stream 18's coordinates by the UV unit
  (`0x1002bcd7`–`0x1002bd07`). The ground's passes are then given a distance
  fade — bit 2 of `+0xf8`, the 260 ÷ field, and their alpha mode
  (`0x1002b8e0`–`0x1002b959`) — and a liquid's are not (`0x1002b8da`): its block
  stays the liquid item's, alpha mode 2 on stream 14;
- **the twin material whole** (`0x1002b95c`–`0x1002b988`), by the handle the
  cell draw built from `Land2.wea`'s index (`0x100445bd`–`0x100445ce`), with its
  own diffuse and ambient for the shade to light;
- phase `CShade+0xbe4` (`0x1002b98d`–`0x1002b9a8`), which is `+0x1920`
  (`0x1004127a`–`0x1004128c`): 7, `MODULATE(TEXTURE, DIFFUSE)`, where the device
  has it;
- **blend mode `CShade+0x1930`** where the ground's passes take `+0xbe8`
  (`0x1002b9ae`–`0x1002b9fb`): translate index 4 (`0x100412b3`–`0x100412ce`),
  which is **mode 5, `DESTCOLOR`/`SRCCOLOR`**, against the ground's index 1,
  mode 4. An earlier reading here put `+0x1930` at index 1;
- the depth test on and the depth write off (`0x1002ba04`, `0x1002ba0e`);
- filed in the liquid's group 1, at layer 2 — or 13, after a liquid filed at 12
  (`0x10043a4c`–`0x10043a62`) — where the ground's go to group 0's layer 3.

`DESTCOLOR`/`SRCCOLOR` makes the pixel the source times what is there plus what
is there times the source: **twice the microtexture's lit colour times the
liquid under it**, so a texel of 127 leaves the liquid as it was, a brighter
one brightens it and a darker one darkens it. The alpha, 1.0 times stream
14's 1.0, is only tested. The item render fogs an item of mode 5 toward
`0xff7f7f7f` (`0x1002ffde`–`0x10030028`; the flags at `0x1009a9c8` and the
colours at `0x1009a9d0`, black for mode 2 and white for 3), the grey that
doubles to what was there, so the fog takes the doubling away rather than
greying the liquid twice.

**Where it draws**: over a liquid's face drawn as its material, which is with
`UseReflections` off by the scene's camera, and under `REFLECTION` by the
mirror's; never under `REFLECTION_SHIFTED`, which clears the flag for a liquid
in every camera (`0x100447f0`–`0x1004480e`).

The 260 and the 0.3 this page once had for a liquid are the ground's passes
on a device without phase 9: the range above, and the fade the shade makes for
an item whose record carries that bit (`0x1004effc`), the item's radius less
the distance times a slope, held at 0.3 (`0x1004f012`–`0x1004f065`). A liquid's
microtexture takes neither.

*Measured*: every one of the 1815 liquid faces at the fine level carries the
flag (`0x400`: all 1815 carry flags `0x608`); the twins are
`WATER_M` on the 7 maps with water and `ENV_NLAVA_M` on the 4 with lava.
`WATER_M` is a diffuse of (99, 212, 255) on a black ambient, `ENV_NLAVA_M`
(255, 255, 0) for both, and both carry an ambient alpha of 1.0. The engine,
with reflections off and the pass drawn as read, puts C03 M01's lava at
briefing time 38 s at (159, 1, 1) and (155, 3, 3) over two stretches of it,
`LAV07.0`'s cells plain in it — the (155, 1, 0) estimated below from the
textures' means — and Mission 01's lake at briefing time 91 s at (26, 45, 98)
and (20, 45, 110), where it drew the liquid with no microtexture at all.

### The ground draws opaque — *read*, and *measured*

A model's batch takes its blend mode from its material's flags byte, through
`CShade`'s five-entry translate table at `+0xbfc`
([07-objects.md](07-objects.md#how-a-material-draws-is-in-the-archive-directory)).
**The ground does not.** Fifteen instructions in `Terrain.dll` name that table
(sixteen byte matches, one of them a coincidence inside an unrelated
immediate), and they sort into four groups: five are
`InitAlphaBlendModeTranslateTable` filling it (`0x10046a3c` to `0x10046b25`);
seven read it at a **constant** index, all inside one `CShade` init
(`0x100411f2` to `0x10041347`); one is an accessor at `0x10042832`, slot 3 of
the vtable at `0x1009b17c` (`0x10042820`), which an earlier reading here had
as reached by no call and which the sky calls for its two material blocks
without a slot, at index 1 (`0x100785a2`–`0x100785b5`) and at index 0
(`0x100785f5`–`0x10078605`) — the sky's own
([10-sky.md](10-sky.md#the-skys-first-draw-is-a-screen-wide-quad--read)), and
not the ground's; and **two** read it at a material's own blend field — `0x10028907`
and `0x1004565f`, the two mesh draws, the only ones whose SIB scale is 4 on a
register the caller filled. None of the four groups is the ground. What the
ground's surfaces take instead is one of the fields that init fills:

| field | filled from | mode | who takes it |
|---|---|---|---|
| `+0xbf4` | index 0, or index 3 where the device has no render phase 3 (`0x100411e4`, `0x1004121f`) | 0 (`ONE`/`ZERO`) or 3 (`ZERO`/`SRCCOLOR`) | **the ground surface** (`0x1002c226`→`0x1002c235`, `0x1002c298`→`0x1002c2a7`) |
| `+0xbe0`, `+0xbf0`, `+0xbf8` | index 1 (`0x10041305`, `0x10041326`, `0x10041347`) | 4 (`SRCALPHA`/`INVSRCALPHA`) | the two surfaces built over a ground one (`0x1002b505`, `0x1002c0da`→`0x1002c0e9`) |
| `+0xbe8` | index 1 (`0x10041292`–`0x100412ad`) | 4 | the ground's microtexture as an item of its own, on a device without render phase 9 (`0x1002b9c0`→`0x1002b9fb`, `ZENABLE` 1 and `ZWRITEENABLE` 0) |
| `+0x1930` | index **4** (`0x100412b3`–`0x100412ce`) | **5** (`DESTCOLOR`/`SRCCOLOR`) | a liquid's microtexture, the same item (`0x1002b9e0`→`0x1002b9fb`; [above](#a-liquids-microtexture--read-and-measured)) |

`InitAlphaBlendModeTranslateTable` fills the table with mode ids `0, 4, 2, 3,
5`, so index 0 is **mode 0: `ONE`/`ZERO`, no blend and no alpha test**. The
draw item keeps the mode at `+0xcc`, which its render hands to the device
(`0x100302d0`) before the two depth bytes.

The water is the same answer written a second way: the
`REFLECTION_SHIFTED` surface sets its own blend mode, and sets it to **0**,
literally, at `0x1002cdd0` — three instructions after the phase 10 at
`0x1002cdc3`. So in the scene's frame a lake is opaque whether or not
reflections are on — the mirror's camera is the one that blends a liquid, over
what it mirrors ([above](#how-a-water-face-draws--read)) — and what
lies under it is never mixed in.

*Measured* over `Material.lib`'s 905 materials and the layer-1 material of
every one of the 275882 faces on the 33 maps: **273258 faces wear a material
whose flags byte is 0, and 2624 wear one whose flags byte is 4.** `WATER`
(1006 faces on 7 maps) and `WATER_BOT` (2015) are among the first, with
`ENV_LAVA_BOT` and all 20 `L*` ground materials that any face wears; `WATER_M`,
named on the same 7 maps but worn by no layer-1 face, is 0 too, and so is
`B_S0` at flags 2, which is still index 0.

The 2624 are `ENV_NLAVA`, the lava surface of 4 maps, and that is the control:
the same measurement over the same field does find a liquid whose material asks
to be blended — flags 4, index 1, mode 4, `SRCALPHA`/`INVSRCALPHA` with the
alpha test on. It is drawn opaque anyway, because the ground draw never looks.
A 0 on the water is therefore a reading, not a default.

Phase 10's own record turns the alpha test on (`GREATEREQUAL`, against the
device's `ALPHAREF` of 1) while the blend stays off; the alpha it tests is the
face's diffuse, which is opaque, so nothing is dropped.

### Nothing is culled — *read*

The device's cull mode is render state 22, and the install sets it in four
places, all in `Ngi32.dll`. The render's three draws set it from their flags
argument — **`NONE` (1) where the flags carry 4, `CW` (2) where they do not** —
before they draw: slot 18 (`0x10007470`, the set at `0x1000748f`–`0x100074aa`),
slot 8 (`0x100075e0`, `0x1000764f`–`0x1000766b`) and slot 27 (`0x10007740`,
`0x10007793`–`0x100077ae`); the text draw sets `NONE` (`0x10007b66`,
[12-rsli.md](12-rsli.md)). Each keeps the value at the render's `+0x174`, the
cache's entry for state 22 (`+0x11c` + 4 × 22).

*Measured*: of the install's **1221** indirect calls through `+0xc` — the
offset of the render's cached setter, slot 3 (`0x10008700`) — and **140**
through `+0x50`, the device's own `SetRenderState`'s, **7** have 22 among the
instructions since the call before: those four, two thiscalls in `Behavior.dll` that push one word
(`0x10011e0e`, `0x10011ee1`), and one in `iron3d.dll` whose 22 is a field of a
block it hands on (`0x1007953a`). The control is the same sweep for 152,
`CLIPPLANEENABLE`, which returns the reflection draw's two and nothing else
(`Terrain.dll:0x10084448`, `0x10084483`), and for 7, `ZENABLE`, which returns
the item render's (`0x100302fb`) among `Terrain.dll`'s nine. The tables that
set states without naming them in code name others: the 20 phase records at
`0x10036a30` set render states 15 and 25 alone, and the six blend records at
`0x100346e0` states 19, 20, 25, 15 and 27.

So the cull mode is the draw's own, and it is flag 4 of the item's flags word,
which the item render hands the draw less its bit 0 (`0x10030542`–`0x10030585`).
Every draw of the world carries it:

- a landscape item is built with flags `0x414` (`0x10044627`), and the pass that
  draws group 0 by the shared vertex buffer hands the draw a 4 of its own
  (`0x1003e6fc`, `0x1003ee66`);
- the water's `REFLECTION_SHIFTED` surface takes the landscape item's flags
  less `0x400` (`0x1002cd82`), as the ground's second surfaces do
  (`0x1002b8ce`, `0x1002c6cb`);
- a mesh batch `0x404` (`0x100455d1`,
  [07-objects.md](07-objects.md#how-a-material-reaches-the-device--read-and-measured)),
  the sky's draws `0xc`, 4 and `0x14`
  ([10-sky.md](10-sky.md#the-dome)), an effect's sprite 4 (`0x100282a3`).

**The ground and all that stands on it are drawn from both sides, in the scene
and in the mirror alike**, and nothing sets a cull mode for the mirror because
there is none to change. The one item found without the 4 is a robot's shadow
(`0x100544b4`, `0x10`), which the mirror does not draw
([below](#what-the-mirror-draws--read-and-measured)). The mirror's frame is a
mirror all the same — its handedness is the scene camera's turned round — so a
face on the shore that the scene sees from above winds the same way to the
mirror, which sees its underside; with nothing culled, the depth test alone
decides what either shows.

### What the mirror draws — *read*, and *measured*

**The pass flags.** The mirror's camera hands the world `0x120` where a scene
camera hands 0 (`0x10084755`–`0x1008477e`), and the landscape's draw hands its
own flags to every object of its map as they are, or with 1 for one it holds
unseen (`0x1001c89d`–`0x1001c900`,
[11-effects.md](11-effects.md#who-passes-the-draws-pass-argument--read)). Two
draws in the install read either bit:

| bit | where | what it leaves out of the mirror |
|---|---|---|
| `0x20` | the mesh's draw (`AniMesh.dll:0x10014d2d`) | the mesh's second pass, through its `+0x3c`: slots 3, 4 and 5 of the shade's interface at its `+4` (vtable `0x1009b15c`, installed at `Terrain.dll:0x10041fa0`), whose 3 and 5 are `CShade::BeginDraw` and `CShade::EndDraw` (`0x10051590`, `0x10052630`, named by their panics) — **the robot's shadow** ([07-objects.md](07-objects.md#a-robot-casts-a-shadow-on-the-ground-under-it--read-and-measured)) |
| `0x100` | `CBuilding::Render` (`Terrain.dll:0x100599df`) | the `0x200` a building gives a camera standing in one of its rooms, which holds back the weather's pass ([10-sky.md](10-sky.md#the-weather--read-and-seen)); the mirror runs none |
| `0x100` | the same (`0x10059abb`) | the queue of cells the drawn portals name: through a doorway the mirror shows nothing of a building's inside ([24-motion.md](24-motion.md#a-building-is-drawn-cell-by-cell-through-its-portals--read)) |

*Measured*, the control on "two": every function in the install at slot 11 of
a run of twelve or more code pointers that returns with `ret 0x10` — the shape
of an object's draw, (object, camera, flags, word) — searched for an `and`,
`test`, `or` or `cmp` against `0x20`, `0x100`, `0x120`, `0x800`, `0x1000` or
`0x1800`, or of a register's second byte against 1. The search returns the
three draws known to read the pass flags — the landscape's (`0x1001b7b0`,
`0x1800`; it tests 1, 8 and `0x40` besides), the mesh's and
`CBuilding::Render` — and `CAtmosphere`'s (`0x10070b90`: `0x800`, `0x1000`),
and beyond them two debug draws in `Control.dll` testing a word of their own
(`0x10017a44`, `0x10018005`) and two routines in `Ngi32.dll` that take an index
range and a flags word for records of the render's own (`0x1000dc59`,
`0x1000de0b`); every other hit is an FPU compare's status word.

**The camera's object mask.** What leaves the most out is not the flags. A
buffering camera keeps an object mask for each of its three types
(`CBufferingCamera::GetObjectMask`, `0x100830b0`, which panics *"Invalid camera
type"* past 2), filled in its constructor: types 0 and 1 take every class 0 to
11 (`0x100814ed`–`0x10081542`; the mask the static initialiser at `0x10083390`
makes), **type 2, `REFLECTION_SHIFTED`, classes 1, 3, 7 and 10 alone —
`0x48a`** (`0x10081544`–`0x1008157f`, class *n*'s bit from the table at
`0x1009c2a8`). The mesh's draw ANDs its object's class bit with that mask
(`AniMesh.dll:0x10014ccc`–`0x10014cda`), and draws its nodes (`0x10014d1c`),
its shadow (`0x10014d6d`) and its effects (`0x10015188`) only where the bit is
set. An agent's class is its building's 3 when it hangs on one, else `BTLU` 4,
`BULL` 9, `STAT` 10 (`0x10003174`–`0x100031c5`,
[32-builder.md](32-builder.md#what-the-buildings-controller-does-with-the-codes--read-and-measured)).
So **the install's mirror holds no robot and no round, and none of their
sprites**: the landscape, buildings, trees and stones, each with its own
sprites. The landscape's own effect manager is drawn with no class asked
(`0x1001c921`–`0x1001c93e`), and the atmosphere's in the `0x800` pass
(`0x10070cd5`–`0x10070cec`), which the mirror runs.

**The sky.** The mirror runs the sky's `0x800` pass
([10-sky.md](10-sky.md#the-skys-first-draw-is-a-screen-wide-quad--read)): the
quad, the layers at the camera and the clouds, and no body, no flare and no
weather.

**The ground**, as [above](#how-a-water-face-draws--read): every face but the
beds, from both sides, clipped below *h* − 0.5, and the liquid's own faces
among them wherever the eye stands, **a tenth of themselves over what they
mirror** (`0x100447d9`, `0x100447e6`).

**So the mirror holds what a liquid mirrors, under a tenth of the liquid.**
Under `REFLECTION_SHIFTED` a texel of the water box where a liquid's face lies
holds nine tenths of the mirrored scene and a tenth of the liquid's lit face,
and the scene's water draws that back times its lit colour. The see-through
batches and every sprite the mirror files come after the liquid's layer and
are hidden by its depth: from the mirrored eye the liquid's plane is nearer
than all it mirrors. A sprite whose depth test is off would not be — bit 8,
while its effect's tested point is in view of the drawing camera
([11-effects.md](11-effects.md#bit-8-and-the-tested-point--read-and-measured))
— ~~and whether the mirror's camera, under the ground by construction, ever
sees one is not followed~~ — and the mirror's camera has one in view wherever
its line meets the water plane off the water, so such a sprite shows by the
shore ([below](#a-sprite-that-goes-without-the-depth-test--read-and-measured)).
Under `REFLECTION` the mirror is drawn into the
frame and the scene leaves the liquid a hole, which shows nine tenths of the
mirrored scene, sprites and all — their layer 6 comes before the liquid's 12
— and a tenth of the liquid, and over that the liquid's microtexture doubled
([A liquid's microtexture](#a-liquids-microtexture--read-and-measured)). That
a liquid shows a mirrored image is what both recordings show
([below](#what-the-recording-shows--measured)), and it no longer stands
against the read.

#### A sprite that goes without the depth test — *read*, and *measured*

**The answer is the instance's, for a tick, and the first camera to draw it gives it.** An
instance's draw (`Effect.dll:0x10007d10`) goes on to its test only for an instance inside
the six planes of the camera whose draw the shade last began (`0x10007e0a`–`0x10007e5c`,
the shade's `+0x57c`, filled at each start, `Terrain.dll:0x1004648b`) and drawn at a level
under 8 (`0x10007e6d`–`0x10007e7b`). It casts its ray from the eye its manager keeps at
`+0xac` — taken from the camera the manager's draw was handed, once, under the manager's flag 4
(`0x10004099`–`0x100040f0`), and let go with the instances' drawn bytes by `0x10004d50`, which
the mesh's interface `0x18` slot 13 (`AniMesh.dll:0x10015290`) and the landscape's
(`Terrain.dll:0x1001efd0`) call. It keeps the answer on the instance, `+0xa0` bit 3, which
nothing else but the instance's making writes (`0x10007f8c`–`0x10007f92`), and asks again
only once the manager's clock has passed the instance's next time (`0x10007ea1`–`0x10007eaf`),
which the test sets to *now* ([11-effects.md](11-effects.md#how-often-the-point-is-tested-and-what-the-ray-meets--read)).
So the camera that first draws an instance after each manager tick answers for every draw of
it in that tick. Under `REFLECTION_SHIFTED` the reflection draw is a frame's first
([When it draws](#when-it-draws--read)), so for an instance in a manager the mirror draws,
inside its frustum and big enough at its level, **the mirrored eye answers, for the mirror and
for the scene alike** (*derived*, and *seen* 2026-12-20): a beacon whose point the mirrored eye
cannot see draws nothing in the scene either. ~~No recording was set against that.~~ ~~One was,
and it does not separate the two~~ The Let's Play's *The Arrival* separates them, at 4K: a green
sign light on a bridge's pylon goes dark for 2.4 s with its pylon's top in plain view, as the
mirrored eye's line to it is cut
([below](#a-sprite-that-goes-without-the-depth-test--read-and-measured), "Seen in a
recording").

**What lets the scene draw after the mirror, and what it leaves** — *read* 2026-12-18, where
the step above was *derived*. A mesh draws once until it is let go: its draw returns at once
while its byte `+0x1fa` is set and sets it as it starts (`AniMesh.dll:0x10014b3e`–
`0x10014b4f`), and the landscape's does the same on its `+0x7ae8` (`Terrain.dll:0x1001b847`–
`0x1001b858`). What lets them go is `World3D.dll`'s `sendEndOfRender` (`0x10013d90`), which
calls slot 13 of every object the world lists. The mesh's slot 13 clears its byte and hands its
manager `0x10004d50` (`AniMesh.dll:0x10015290`); the landscape's clears its own and its
manager's (`Terrain.dll:0x1001efd0`). And `0x10004d50` clears only the instances' drawn bytes,
`+0x145`, and the manager's flag 4, its eye (`Effect.dll:0x10004d50`–`0x10004d7c`). The
reflection draw calls `sendEndOfRender` as soon as the mirror's camera has drawn
(`Terrain.dll:0x1008445c`), and the scene's render calls it after its `0x800` pass
(`0x1008466f`), and `stdRenderGame` once more after the whole frame (`World3D.dll:0x10013d3a`).
So the scene's draw takes its own eye, and **asks nothing within the tick**: the instance's
answer, `+0xa0` bit 3, and its next time, `+0x30`, are as the mirror left them. This holds under
`REFLECTION` too, whose mirror draws after the `0x800` pass and before the world
([When it draws](#when-it-draws--read)), every class with it. Two corrections to what the
mirror's answer does:

- **A sprite with bit 8** that the mirrored eye has hidden is drawn in the scene **with the depth
  test**, like any other sprite, so it is drawn wherever nothing stands in front of it; under
  `REFLECTION_SHIFTED` it is hidden in the mirror by the liquid's depth. It is not lost from both.
  A beacon, flag `0x400`, draws nothing while hidden, and so **is** lost from both
  ([11-effects.md](11-effects.md#bit-8-and-the-tested-point--read-and-measured)).
- **Only an instance inside the mirror's six planes is asked there.** One outside them is not
  drawn by the mirror, and the scene's draw, coming to it with its time passed, asks from its own
  eye. Under `REFLECTION_SHIFTED` the mirror's planes are the pyramid from the mirrored eye
  through the water box, so the mirror answers for an instance whose line from the mirrored eye
  crosses the water plane inside the box; under `REFLECTION`, for one whose reflection lies in
  the scene's view.

**Nothing between asks again** (*read*, 2026-12-20). The test waits for the manager's clock,
`+0x38`, to pass the instance's next time, `+0x30` (`0x10007ea1`–`0x10007eaf`). The clock is
written by the manager's message 28 alone (`Effect.dll:0x10003d6e`), and once as it is bound,
message 4 (`0x10004008`); the next time by the instance's making (`0x100074ad`) and by the test
(`0x10008011`); and the answer, bit 3 of `+0xa0`, by the test alone (`0x10007f8c`–`0x10007f92`):
the instance's other stores to `+0xa0` set or clear its bits `0x40`, `0x20`, `0x10`, `0x100` and
1 (`0x100079a3`, `0x100079c1`, `0x10007b52`, `0x10007ded`, `0x10007e93`, `0x1000816b`,
`0x1000819a`, `0x10008287`), its making writes `0x40` whole (`0x10007502`), and the module's
other two are the manager's own field (`0x10003b8e`) and a stream's (`0x10011ccb`). Message 28 is
sent with a constant from one place in the install, the takt (`World3D.dll:0x10006cdc`–
`0x10006ce1`): a search of every module for a `push 0x1c` followed by a `push 6` returns it
alone, where the same search for the takt's other send, `push 1` then `push 6`, returns that one
(`0x10006c6a`). Its owners pass it on in a register
([11-effects.md](11-effects.md#who-hands-a-manager-its-time--read-and-seen)), a building as an
agent does: `CBuilding`'s slot 13 hands every interface-6 message on to its agent
(`Terrain.dll:0x10057b30`–`0x10057b55`). And between the reflection draw and the world's draw
`CCamera::Render` runs the depth clear, the `0x800` pass and `sendEndOfRender`
(`0x100845aa`–`0x1008474f`), and no takt. So the scene's draw of an instance the mirror asked
finds the clock where the mirror found it, and the instance's next time at that same clock, and
asks nothing: what was *derived* from the first two steps is now read through.

So under the install's `REFLECTION_SHIFTED` a lamp on a building, a bridge's `f_signlight_g`
among them, whose reflection falls on the water is not drawn in the scene while the frame mirrors
(*derived*, from the read). ~~No recording was set against it: both series ran `REFLECTION`, where
the same goes for every class.~~ Under `REFLECTION`, which the Let's Play ran, it is *seen*
([below](#a-sprite-that-goes-without-the-depth-test--read-and-measured), "Seen in a recording").

**How often that is** (*measured* 2026-12-18, **remeasured** 2026-12-20 with the lamps
open). The mirror asks only what it draws, and its 256 pixels over the scene's field are a
quarter of a 1024-pixel screen's, a building's lamp being cut under 10 pixels
([11-effects.md](11-effects.md#an-instances-level--read-and-measured)). ~~A sign light's sphere,
1.74 m, is drawn there within 34 m of the mirrored eye, `f_smalllight_r`'s 0.87 m within 17~~ —
those were the spheres of the lamps' rims alone, 83 ms into the mission, before the ball and the
glow open ([11-effects.md](11-effects.md#a-lamp-burns-by-night--read-measured-and-seen)). Open,
1.5 s in, a sign light's sphere is **15.89 m**, drawn in the mirror's 256 pixels within 313 m of
the mirrored eye, and a small light's 7.94 m, within 156. ~~The mirrored eye stands as far under
the water as the eye over it, so a lamp high on a pylon never comes that near. Over 2501 eyes 3
m above the lake, the ground or the deck about Mission 01's two bridges (x 740 to 840, y 560 to
800, every 2.5 and 4 m), the mirror changes **560** of the beacons' answers, every one a red sign
light's, the four at 6.3 m on the pylons: **27** lost, seen from the eye and not from the
mirrored eye, whose line meets the sheet, and **533** gained, hidden from the eye by the bridge's
deck or the ground and seen from below. No green sign light at 24.8 m, no small light and no
unit's lamp changes.~~ Over the same 2501 eyes 3 m above the lake, the ground or the deck about
Mission 01's two bridges (x 740 to 840, y 560 to 800, every 2.5 and 4 m), the mirror changes
**8532** of the beacons' answers, every one of the ten lamps': each of the four green sign lights
at 24.8 m is lost from 1086 to 1203 of the eyes and gained at 41 to 63, the two small lights lost
from 834 and 910, and each of the four red sign lights at 6.3 m gained at 435 to 507, hidden from
the eye by the deck or the ground and seen from below, and lost from 13 to 38. The control is the
same sweep 83 ms in, which gives the 560 again, 27 lost and 533 gained, all the red sign lights'.
No unit's lamp changes: the radar lights' and blinkers' have no sphere at either moment.
openparkan asks the mirror's eye for every instance the mirror draws: a manager of the landscape, the atmosphere, a building, a tree or a stone, its owner in
the mirror's planes, the instance's sphere inside them and short of its far plane of 700, and
drawn at a level under 8 in its 256 pixels (`parkan_world::play::Play::sprites_after_mirror`);
~~it mirrors in every frame of a map with water, where the game waits for a water face to have
been met in the frame before~~ and, as the game, only in a frame after one whose scene met a
liquid's face ([When it draws](#when-it-draws--read), 2026-12-18): in the others every lamp is
asked from the scene's eye.

**Set against a recording, and not separated.** Under `REFLECTION`, which both series ran, the
mirror is drawn at the screen's size, so its levels are the scene's and every lamp whose
reflection is in view is asked from the mirrored eye. Training mission 1's opening shot (the
briefing at 0 to 8.8 s, the recording a second behind, its lamps lit until 47.6 s) looks over
the lake from (768, 164.5, 118.9): the two `f_smalllight_r` on the bridges' middle, 528 and 531
m off, are in view of that eye and hidden from the mirrored one, whose lines cross the water
plane over land, at (775, 621) and (801, 623), and meet a face before the lamps. openparkan,
asking from the eye, drew both, +17 and +18 in red over their 5 × 5 pixels; the recording shows +0 to +2. Its control is the first bridge's
two green sign lights, which both eyes see: +40 to +66 in green in the recording, +86 and +197
in openparkan. But the same frame of openparkan's coded by `x264` at a CRF of 28 loses the red
lights as well, +1 and +2, where 18 and 23 keep +10, and the recording runs at 1.25 Mbit/s: its
coding is enough to explain them away. The second bridge's two green lights, which only the
eye sees, are past the fog in both.
*Looked for once more*, 2026-12-20, for a recording at a better rate: ~~none is on hand~~. The
seven `.mkv` recordings, the four training missions and the three *Tricky Tellus* ones, are all
960 × 720 at 30 frames a second and run at 0.67 to 1.58 Mbit/s (`ffprobe`); the fastest,
*Tricky Tellus* mission 2 on map 11, which has water, is a quarter above training mission 1's
1.25. ~~So whether a lamp the mirrored eye cannot see goes unlit in the scene stays *derived*.~~
The Let's Play's twelve `.webm` recordings, Parts 1 to 10, 4.5 and 6.5, were not among them: they
are **3840 × 2160 at 60 frames a second, 11.2 to 15.1 Mbit/s**, tagged BT.709 (`ffprobe`), each
frame's 2880 × 2160 on the right the game's 4:3 picture at 1.5 times the 1920 × 1440 it ran at,
and one of them separates it.

**Seen in a recording** (*measured*, 2026-12-20). *The Arrival*'s briefing ("Let's Play - Parkan:
Iron Strategy, Part 1", 9_rcJkRzgZQ, 12.5 Mbit/s; C01 M02 on map 11, its lamps lit until the
stop at 47 s) looks over the lake at the two halves of its bridge, buildings 12 and 11, from 366
to 376 s. The eyes are the recording's, fitted to its picture: the engine's flythrough does not
stand there, its camera on that stop climbing to 186.9 where the recording's holds at 140.3 to
141.8 on its way to the same last place, (692.9, 244.4). Each frame's eye comes from the four
green sign lights on the pylons, their glows' centres against their test points through the
briefing's 1.04 rad about the picture's middle, to 0.2 to 1.5 pixels; the two red lamps the fit
leaves out fall 2 to 4 pixels from their glows (372.1 s); and a free field of view fits 1.049 ±
0.007 over 44 frames. From every one of the 213 fitted frames, 368.38 to 371.98 s at 60 a second,
the scene's eye has the first three lamps below in view, and the fourth from all but a few early
ones, where its line grazes an edge:

| lamp | test point | the recording | the mirrored eye's line |
|---|---|---|---|
| near half's east green, `f_signlight_g` | (533.8, 419.6, 146.3) | **dark from 369.07 to 371.48 s**, lit before and after: green over the larger of red and blue at most 78 to 105 in the 13 pixels about it while it burns, −28 to −36 while it does not | cut from 368.77 to 371.17 s, by a rise of the ground it meets from in front, at (636.6, 308.9, 121.6) from the eye at 370.97 s |
| its west green | (496.8, 418.4, 146.3) | lit, 81 to 114, but dark from 370.68 to 370.80 s | cut, on and off, from 370.52 to 370.72 s, from eyes drawn between the fitted ones over the frames the fit loses with the lamp |
| near half's deck lamp, `f_smalllight_r` | (498.8, 468.9, 135.8) | **dark in all 213**: red over the larger of green and blue at most 9 to 18 | cut at every eye, and a metre above and below every one: the landscape's own segment to it is clear, the query with the buildings is not |
| far half's deck lamp, `f_smalllight_r` | (528.4, 471.1, 135.8) | lit in all 213, 67 to 197 | clear at every eye |

The east green's pylon top stands bare against the sky through the 2.42 s it is dark, and the
lamp goes out and comes back from one frame to the next, as a beacon does. The line from the
mirrored eye is cut over 2.42 s too, 0.30 s earlier at both ends. That line grazes the rise, and
the eyes' heights are good to about half a metre: the same eyes a metre lower put the cut's end
at the very frame the lamp comes back, 371.48 s, and its start at 368.92 s. The deck lamp and its
twin are the same effect at the same height on the two halves' decks, 30 m apart.

openparkan from the eye fitted at 370.97 s (`--look`, at a size that gives the briefing's 1.04
rad across) lands on the recording's picture pylon for pylon, and draws the east green dark as
well — at 308 m a sign light's 15.89 m is drawn in the 256-pixel mirror, which asks it — and the
deck lamp lit, +103 in red where the recording has +16: at 368 m a small light's 7.94 m is
under 10 pixels in 256, so `REFLECTION_SHIFTED` asks it from the scene's eye. The recording's
machine ran `REFLECTION` ([below](#what-the-recording-shows--measured)), whose mirror is the
screen's size and asks both. So **the scene keeps the mirror's answer** (*seen*): two beacons the
scene's eye sees and the mirrored eye does not are unlit in the scene while, in the same frames,
two beacons both eyes see burn; and the ground, not the sheet, cut the first one's line, as the
read lets anything the effect's test strikes
([11-effects.md](11-effects.md#how-often-the-point-is-tested-and-what-the-ray-meets--read)).
A line the sheet itself cuts, a lamp whose reflection falls on the liquid, is not met in a
recorded frame: from the fitted eyes every lamp's line crosses the plane over land, and of five
briefings over a liquid that the Let's Play plays (C01 M02 to M04, C03 M01 and M04), swept every
0.25 s along the engine's own flythrough, the only lamps whose lines meet a sheet alone are
*The Silver Eye*'s (C03 M01, Part 5), 550 to 670 m off, where in the frame looked at (80.5 s)
the red fog leaves the towers barely outlined and the falling dust is a lamp's colour, *not
measured*; that the sheet stops the effect's ray from below is read and measured on its own
([below](#a-sprite-that-goes-without-the-depth-test--read-and-measured), "From under the
ground").
The engine was right and does not change: under the install's `REFLECTION_SHIFTED` it asks what
its 256-pixel mirror draws from the mirrored eye, as read
(`scene::tests::the_arrivals_bridge_lamps_go_dark_as_the_mirrored_eye_answers`).

**From under the ground the ground is passed, and the water is not.** The landscape's
segment test (`GetFirstIntersectedFace`, `0x100205c0`, its cell test `0x1001dbe0`) runs the one-sided
plane test of [26-damage.md](26-damage.md#the-triangle-test-exactly--read-and-measured) on
each face and, where the face's flags word carries `0x08`, runs it a second time with the
segment's ends swapped (`Terrain.dll:0x1001dd56`–`0x1001ddd5`) — the swap a mesh batch
flagged 2 takes. *Measured*: the bit is on **all 3630 water faces** of the 33 maps and on
**none of the 266150 ground and 6102 bed faces** (`openparkan verify -k water`). The ray
starts one unit out from the mirrored eye, which stands under the ground wherever the scene's
eye stands over land, and climbs to the point. It leaves the ground by the back of its faces
and meets nothing there; it meets the sheet from below wherever it crosses the water plane
over a water face. So **a point whose line from the mirrored eye crosses the plane over the
water is hidden, and one whose line crosses it off the water is in view**, unless a
building's, a tree's or a rise's own front faces stand between.

**Where it lands.** The mirror's window gives each point of the water plane a texel of its
own ([When it draws](#when-it-draws--read)), and a sprite lands where its lines from the
mirrored eye cross the plane; the scene's water reads the texture by its own place. A sprite
whose tested point is seen across the water is depth-tested and hidden by the liquid. One whose
point is seen across land is drawn whole over the liquid, and **shows on the lake where its
quad reaches past the water's edge from there** (*derived*): a band at the shore, as wide as
the sprite stands across the plane from the mirrored eye.

**Which can** (*measured*). On the 11 missions with a liquid, the placed buildings, trees and
stones start **1978** effects by their load groups and their damage entries 6 and 7, and **none**
carries an emitter with bit 8; the control is the units on the same missions, whose **670**
carry **141** — `dust_01` to `dust_04`, the animals' dust and the heroes' guns — and which the
mirror's object mask leaves out ([What the mirror draws](#what-the-mirror-draws--read-and-measured)).
A tree's own explosion does carry it: `exp_tree`'s flash `expl5` and its `fire_smoke` and
`fire_add` (3 of its 7 emitters), `exp_tree_30`'s same three of 8 and `exp_leaf`'s of 6, each
with its tested point at its own origin, (0, 0, 0), played on the tree's own manager, class 10, which the
mask takes ([11-effects.md](11-effects.md#type-10-is-a-lump-of-geometry--read-measured-and-seen)).
So in the install's mirror the one shipped sprite that can show over the liquid is a shore
tree's flash and fire as it falls. What the landscape's and the atmosphere's own managers hold
in play is not enumerated here.

openparkan draws no sprite in its mirror, a stand-in that now carries this read
([engine/README.md](../engine/README.md#read-since-the-stand-in-was-written)); its ground
strikes the water sheet from either side and the ground from in front, as read
(`parkan_sim::ground`, `landmesh::FLAGS_TWO_SIDED_BIT`).

**A sprite's level in the mirror** (*read*). The landscape's, the
atmosphere's, a building's and a tree's effect managers are drawn by the
mirror's camera as above, and each instance's draw asks the shade for its
level with the camera it was handed
([11-effects.md](11-effects.md#an-instances-level--read-and-measured)). Under
`REFLECTION_SHIFTED` that camera's rectangle is the texture's square, set
through view slot 8 (`0x1001ff65`–`0x1001ff95`): (0, 0, 256, 256) at any real
screen. Its field is the scene camera's, handed over each draw
(`0x10083ee5`–`0x10083efc`), and its eye the mirrored one. So an instance's
size in pixels is 256 ÷ the field times the angle its sphere subtends at the
mirrored eye: 197 pixels to the radian through the hero's 1.3, a quarter of
what a 1024-pixel scene gives at the same distance. Under `REFLECTION` the
rectangle is (0, 0) and the first two of the four words slot 23 of
`Ngi32.dll`'s export 302 answers (`0x1001fdf9`–`0x1001fe34`), a size *inferred*
to be the screen's.

*Measured*, the engine with the mirror as read — the sky's nebula, gradient and
clouds in it, then the liquid at a tenth — at 960 × 720, mean colours over
fixed boxes:

| | before | the sky's layers | and the liquid |
|---|---|---|---|
| C03 M01 at briefing time 38 s, the lava left of the bridge | (150, 18, 21) | (117, 5, 10) | (115, 5, 10) |
| the same, right of it | (136, 11, 16) | (124, 6, 11) | (122, 5, 11) |
| Mission 01 at briefing time 91 s, the lake before the island | (36, 38, 78) | (36, 38, 75) | (35, 36, 74) |
| the same, to its right | (33, 37, 59) | (33, 36, 56) | (31, 35, 58) |

The sky's layers darken C03 M01's mirrored sky, and the liquid's tenth moves
the picture by a level or two. Against the recording's (208, 7, 4) the lava
goes further off: under `REFLECTION_SHIFTED` it can be little redder than 0.65
of the mirror, the lit colour's red at that moment. What the same mirror gives under
`REFLECTION` is *derived* below
([Not established](#not-established)).

### What the recording shows — *measured*

Mission 01's recording (960 × 720):

- **At 150 s a smoke column mirrors in the lake.** Down the column at x 370–395,
  the smoke is dark from y 335 to 400, above a strip of sand (400–420) and
  the shore line (425); its image is dark from 430 to about 485 — the same
  column, mirrored about y ≈ 412, soft-edged and a little shorter.
- The open lake beside it is **(162, 248, 253)**, against a horizon sky of
  (174, 167, 215) at the top left: cyan like `WATER_M`'s diffuse, and brighter
  in green than the sky it would reflect. That frame is lit by a target's
  explosion: three boxes of that water read (154–181, 238–255, 251–254) at
  150.1 s and (106–124, 190–226, 248–253) at 150.6 s, unlit
  ([below](#the-lakes-red-at-150-s-is-a-targets-explosion--measured-and-read)).
- At 240 s the water under the island's cliff is a dark teal band, **smeared
  in vertical streaks** (mean (34, 55, 53) over x 40–300, y 440–470) — the
  cliff's image, blurred and displaced.
- In the briefing at 1:31 the lake before the island is a greenish, darker
  image of its hillside.
- **From 146 to 152 s the hero's rounds burst on the island's shore, and the
  bursts mirror in the water.** At 148.3 s, down x 476–480, two dark bursts
  stand over the far shore from y 330 to 390, above its sand (390–415) and its
  edge (420); the water under the edge is (26, 31, 60) from 425 to 440, where
  the open water at 445 is (137, 220, 241), in the last frame of the first
  explosion's light. The autocannon's count falls from
  482 to 467 over those seconds with the sight on a target at the shore.

~~A planar mirror, soft and wavering: what a 256 texture over a 1095 × 1276
box, displaced by the bump map, would give (*derived*). The colours are not
yet reproduced (below). The two halves of that pull apart on the mode. The
smoke column's image is one the read gives under `REFLECTION` alone: under
`REFLECTION_SHIFTED` the liquid's depth hides every depth-tested sprite of the
mirror ([What the mirror draws](#what-the-mirror-draws--read-and-measured)).
The softness and the streaks are what `REFLECTION_SHIFTED`'s texture and bump
would give, where `REFLECTION` draws its mirror at the screen's own size and
displaces nothing; the microtexture doubled over it is the one thing that
could streak it there, not checked.~~ — the mode is settled below, and not by
the softness.

**So that machine ran `REFLECTION`** (*measured*, 2026-12-18). The bursts are a
target's or a round's: the targets on the island are units (Mission 01's
`M_targ` and `l_targ`, mission kind 1), a round's hit plays on the round's own
manager and a target's end on its own
([11-effects.md](11-effects.md#type-10-is-a-lump-of-geometry--read-measured-and-seen)),
classes 9 and 4. `REFLECTION_SHIFTED`'s mirror, type 2, draws classes 1, 3, 7
and 10 alone (`Terrain.dll:0x10081544`–`0x1008157f`), and a mesh draws nothing,
its effects among it, whose class that mask leaves out (`AniMesh.dll:0x10014ccc`);
`REFLECTION`'s, type 1, takes the full mask of every class
(`0x10081518`–`0x10081542`, [10-sky.md](10-sky.md#the-skys-first-draw-is-a-screen-wide-quad--read)).
A unit's or a round's burst in the lake is the type-1 mask's. The control is
what both masks hold, which the same recording shows mirrored too: the island's
cliff at 240 s, the landscape, class 1. The 150-s smoke column is the same kind
of burst, and its image is the type-1 mirror's sprites in layer 6 under the
liquid's tenth in layer 12. What read here as softness is the bursts' and the
cliff's own; whether the streaks are the cliff's texture or `WATER_M`'s
microtexture doubled over the mirror is not separated.

The Let's Play series is another machine's, and it ran `REFLECTION` too
(*measured*). C03 M01's briefing ("Let's Play - Parkan: Iron Strategy, Part 5",
PfAg6zSe-yM, 3840 × 2160) at 86 s shows the lava's own texture, its cells plain
and bright — (232, 13, 4) and (225, 11, 5) along row 1760 at x 1120 and 1400 —
and in it the mirrored stem of the plant beside it, (157, 0, 1) to (104, 0, 3)
between. A liquid's own texture whole over its mirror is the path the read has
under `REFLECTION` alone, its microtexture doubled over the frame's mirror;
`REFLECTION_SHIFTED` keeps it at a tenth, in its 256 texture
([How a water face draws](#how-a-water-face-draws--read)). And its red is past
what `REFLECTION_SHIFTED` can give: the lit colour's red is
0.65 there, and the engine's mirror over it is about 180 to 190 (below), so at
most about 124 the specular aside, where `REFLECTION` gives 238 to 251
(*derived*, below). The
plant is a building, in both masks; no unit or round was found mirrored in that
series, which would be the same discrimination as Mission 01's.

### The lake's red at 150 s is a target's explosion — *measured*, and *read*

**The frame the lake's 0.9 was measured on is lit.** Taken at the recording's own
rate, 30 frames a second, from 145 to 160 s, decoded by its own matrix (BT.601,
limited range), the open water keeps one colour for seconds at a time and leaves
it three times, each for **17 frames, 0.57 s**: from 147.77 to 148.30 s, from
149.83 to 150.37 s and from 150.77 to 151.30 s. In each its red rises by 29 to 43
and its green by 19 to 26 over the first one to six frames, the island's ground
turns orange with it, and in the frame after the last both are back; the sky
does not move. Means over the open water (every pixel greener and bluer than it
is red by 40, the two dials and the radar left out), over the island's ground and
over the sky at the top left:

| frames | the open water | its red ÷ the sky's | red ÷ green | the island's ground | the sky |
|---|---|---|---|---|---|
| 276 unlit, 148.43–158.87 s | (115–129, 212–228, 239–249) | 0.66–0.72 | 0.525–0.572 | (105–114, 102–108, 40–53) | (174–182, 167–174, 215–221) |
| 51 in the three windows | (129–158, 223–238, 240–247) | 0.73–0.90 | 0.56–0.70 | (132–172, 117–140, 53–64) | (175–179, 170–173, 216–219) |
| the read, unlit ([below](#not-established)) | (123–134, 228–255, 255) | 0.69–0.75 | 0.52–0.53 | | |

The 150-s frame is the middle window's, and the (157, 242, 252) and (156, 248,
253) set against the read were taken in it. **Unlit, the water is the read's**:
its red 0.66 to 0.72 of the sky's where the read gives 0.69 to 0.75, and its red
over its green — which neither the microtexture's texel nor the mirror's
brightness moves, `WATER0.0`–`WATER9.0` being grey — 0.53 to 0.57 against the
read's 0.52 to 0.53, `WATER_M`'s lit (0.530, 1, 1) by a mirror of nine tenths of
the sky over a tenth of `WATER` lit.

**The light is a target's explosion's** (*measured*). No gun fires in the last
two windows: the autocannon's count stands at 467 from 148.1 to 152.3 s, the
plasma rifle's at 150 and the missiles' at 4. The island's ground gains 1.6 to
1.8 times as much red as green. Of the 110 light blocks in `effects.rlb` that
start at (2, 1, 0), three are lit for 0.6 s: `aim_exp_S` and `aim_exp_L`, 0 to
0.2 of a 3-s effect, (2, 1, 0) running down to (0.5, 0.3, 0) — what Mission 01's
dummies explode with ([11-effects.md](11-effects.md#mission-01s-effects--measured))
— and `exp_leaf`. Of `effects.rlb`'s effects the two `aim_exp` alone play
`Exp_anl_06.wav`, and **the recording plays it at 149.97 s**, 0.14 s into the
middle window: the sound's first quarter second meets the recording's at a
normalised correlation of 0.44, where the 99.9th percentile of the same
correlation over the minute from 120 s is 0.21 and its best in the first and
third windows 0.20 and 0.25. The control is the cannon's `H_fire_cannon.wav`,
which the same search finds at 147.71 s (0.53), as the cannon's count falls from
469 to 468. The first and third windows' sound is not separated, and their light
is ~~*inferred* to be the same~~ *measured* 2026-12-23 to be the same dummy's: one
small `l_targ`, its base in the first window, two of its parts in the second and the
last in the third ([11-effects.md](11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).

**The light reaches the doubled pass** — *read*. The cell draw keeps every point
light whose range box meets a cell in that cell's list
([11-effects.md](11-effects.md#what-a-light-does-to-a-surface--read-and-measured)),
and the microtexture's item, a copy of the liquid's (`0x1002be70`, called at
`0x1002b89b`), takes the liquid item's light count and array whole (`+0x120`,
`+0x124`; `0x1002bf98`–`0x1002bfb0`). The flush that files it then hands the
batch to `EmulatePointLights` under `EmulatePointLight` and the face's `0x200`
(`0x10043a9f`–`0x10043ac7`), whose disc — the light's colour over its length,
(0.89, 0.45, 0) for (2, 1, 0), added — is filed in group 1's layer 3, under the
liquid's tenth at layer 12 and the doubling at 13. On `WATER_M` the sun has
already held green and blue at 1, so a light's diffuse raises red alone and its
overflow goes to the specular; and a disc under the tenth and the doubling comes
out with its red at 0.68 of itself and its green at 1.29, about equal in the
sum. That is the lit water's gain in green beside its red, where the ground's is
mostly red (*derived*, not computed for the explosion's place and reach).

**The video lifts no red** (*measured*). Decoded the same way, the target
panel's dummy at 143 s, a saturated green, is (40, 162, 41) at its median, where
the read gives (40, 162, 40)
([35-hud.md](35-hud.md#what-mode-2-does-with-the-colour--read-measured-and-seen));
a matrix read under the other standard would move it to about (50, 183, 45) or
(31, 143, 38), and a range read wrong its red to 28 or 50. Nor does the game set
a gamma ramp: `IID_IDirectDrawGammaControl` and `IID_IDirectDrawColorControl` lie
in the GUID tables of `Ngi32.dll` (`0x10031308`, `0x100312f8`), `World3D.dll` and
`Net.dll`, and nothing references them, where the same search finds
`IID_IDirectDraw7` and `IID_IDirect3D7` beside them pushed twice each
(`Ngi32.dll:0x10004ca5`, `0x1000652e`; `0x10004cca`, `0x10008e85`); and no module
imports a routine whose name holds *gamma*.

openparkan lights a liquid's twin with the frame's point lights as the read does
(`parkan-render`'s `terrain.wgsl`, `point_lights`). ~~It draws `REFLECTION_SHIFTED`,
as the install's ini has it, so this mode's colour is not drawn, and nothing in
it changes.~~ It draws this mode too since 2026-12-23
([below](#both-modes-drawn-beside-the-recordings--measured-and-seen)).

### Both modes drawn beside the recordings — *measured*, and *seen*

openparkan draws `REFLECTION` as read since 2026-12-23, where `EMBM` is 0 or has no line: the scene
reflected in the water plane into the frame after the sky, without the sky's quad and with the
bodies, every class and its sprites; the liquid over it at a tenth, its microtexture doubled over
that; the depth cleared; and the scene without the liquid. The mean of three boxes of *Foggy
Island*'s lava sea at briefing time 9 s ("Let's Play - Parkan: Iron Strategy, Part 7 "Interception,
Foggy Island"", SClHxo5ydjQ), of 255:

| | first | second | third |
|---|---|---|---|
| the recording | (181, 0, 18) | (193, 2, 16) | (170, 0, 25) |
| openparkan, `REFLECTION` | (184, 2, 20) | (201, 7, 19) | (173, 2, 27) |
| openparkan, `REFLECTION_SHIFTED` | (141, 1, 25) | (129, 4, 25) | (158, 2, 29) |

So the mode is what the lava's brightness was, and the third control on which the recordings ran. *The
Silver Eye*'s lava at 38 s shows its cells and the mirrored plant as Part 5 does at 1:25, and training
mission 1's lake at 91 s the hillside, darker and greener than its hill.

### Not established

- ~~**The lake's brightness.**~~ — *measured*: it is the read's (at the end).
  Phase 10 multiplies the reflection by the lit
  colour, so the water can be no brighter than what it reflects but for what
  the shade moves into the specular: a lit channel past 1 adds up to 0.8 of
  itself after the texture
  ([10-sky.md](10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)),
  which is one way a lake under a lifted sun comes out brighter than its sky
  (*derived*, and not checked against the recording's (162, 248, 253)). Or
  that machine did not draw phase 10 (its record needs capability `0x1`).
  *Narrowed* 2026-12-17: under `REFLECTION`, which an ini without an `EMBM`
  line runs, the lake is nine tenths of the mirrored scene and a tenth of
  `WATER`, with `WATER_M`'s microtexture doubled over that
  ([A liquid's microtexture](#a-liquids-microtexture--read-and-measured)): a
  channel comes out brighter than the sky it mirrors wherever `WATER_M`'s
  texel by its lit colour, (99, 212, 255) by the lights, is past 127, which
  favours green and blue (*derived*). Not computed for the recording's moment.
  *Narrowed* 2026-12-18: that machine ran `REFLECTION`
  ([What the recording shows](#what-the-recording-shows--measured)), so the
  phase-10 bound does not apply. `WATER_M`'s texture is `WATER0.0`, 64 × 64,
  its mean (181.5, 180.6, 183.2) (*measured*): over a mirrored sky of the
  recording's (174, 167, 215), the lake's green 248 wants the microtexture's
  lit green at about 0.8, which is 0.71 by `WATER_M`'s 212 at lights summing to
  about 1.4, and red then comes to about 120 against the recording's 162
  (*derived*). ~~The lights at that moment were not computed, and the engine
  draws no `REFLECTION` to compute them through.~~ **Computed** 2026-12-18,
  and still *narrowed*: green and blue come out as the recording's, **red
  does not**. The moment is the sky's clock at 150 s, the briefing counted —
  its cockpit opens at 99.3 s of the recording — and the engine's sky there
  puts the fog ahead at (173, 167, 215), the recording's horizon sky beside
  the lake (173 to 175, 167, 215), the control on the clock. Its main light
  is (1.831, 1.695, 1.587) travelling 41.8° off the vertical, the second
  comes from below and the scene colour's floor is 0.157. On the level sheet
  `WATER_M`'s lit colour is then (0.530, 1.050, 1.183), kneed to (0.530, 1, 1)
  with (0, 0.007, 0.025) of specular, and `WATER`'s (0.412, 0.525, 1); the
  microtexture's track steps through `WATER0.0` to `WATER9.0`, whose means
  are all (181 to 182, 180 to 181, 183) (*measured*). Over a mirror of nine
  tenths of the sky the recording shows above the lake, (173, 167, 215) to
  (189, 188, 231), and a tenth of `WATER` lit, the doubling gives
  **(123 to 134, 228 to 255, 255)**, where the recording's open lake is
  (157, 242, 252) and (156, 248, 253) (*derived*, from the read's terms and
  the engine's lights). The same mirror without the microtexture would be
  (163 to 177, 160 to 179, 212 to 226): it is the doubling that lifts green
  and blue as the recording does, and the doubling's red, 2 × 0.377 of what
  is under it, that leaves the lake at about 0.7 of the sky's red where the
  recording keeps about 0.9. What holds the red up is not read.
  *Narrowed again* 2026-12-20: **nothing in the read treats red apart.** The doubling's
  red is `WATER_M`'s diffuse red, 99 of 255 on all ten of its entries (their green 212 or
  216, their blue 255), under the main light; and each place a channel could be moved alone
  comes to nothing (*measured* in `Material.lib`, and *read*):
  - *a highlight*: all ten entries carry a specular of (0, 0, 0) and power 0, and no ambient
    and no emissive, so the lighter adds no specular to the pass
    ([10-sky.md](10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)); `WATER`'s
    one entry, (77, 106, 255), the same;
  - *a texture's channel*: `WATER0.0` to `WATER9.0` average (181 to 182, 180 to 181, 183),
    grey, and the pass's blend, `DESTCOLOR`/`SRCCOLOR`, takes no alpha;
  - *the fog*: the microtexture's pass is fogged toward 127 grey, which pulls all three
    channels toward the doubling's neutral alike — enough of it to bring red to 0.9 brings
    green's 1.45 down to about 1.0, where the recording keeps it — and the liquid's tenth
    toward the fog colour, (173, 167, 215), no redder than the sky;
  - *the mirror's own colour*: under `REFLECTION` the mirror is the dome and the bodies
    without the sky's fog quad
    ([10-sky.md](10-sky.md#the-skys-first-draw-is-a-screen-wide-quad--read)), the sky the
    recording shows above the lake, which is what was put under the doubling.

  So the read's 0.7 is `WATER_M`'s red by the light, ~~and what keeps the recording's at 0.9 is
  outside what is read here: the recording machine's device or its capture (*not
  established*).~~ and **so is the recording's** (*measured* 2026-12-20). The 150-s frame is
  lit by a target's explosion: the lake leaves its colour for 0.57 s three times between 147.77
  and 151.30 s, its red rising by 29 to 43 and the island's ground turning orange with it, while
  the sky stands still, and the recording plays `aim_exp`'s `Exp_anl_06.wav` 0.14 s into the
  window that holds 150 s. In the 276 unlit frames from 148.43 to 158.87 s the open water is
  (115–129, 212–228, 239–249), its red 0.66 to 0.72 of the sky's and its red over its green 0.53
  to 0.57, where the read gives (123–134, 228–255, 255), 0.69 to 0.75 and 0.52 to 0.53; lit it
  reaches 0.90. The video lifts no red — the target panel's green dummy is (40, 162, 41) against
  the read's (40, 162, 40) — and the game sets no gamma ramp
  ([The lake's red at 150 s](#the-lakes-red-at-150-s-is-a-targets-explosion--measured-and-read)).
- ~~**How the recordings' machine draws a liquid**~~ — *read*, and *narrowed*
  to which mode that machine ran (**Read**, at the end). C03 M01's lava
  at briefing time 38 s ("Let's Play - Parkan: Iron Strategy, Part 5",
  PfAg6zSe-yM, 1:25) shows **both** the lava's own texture, bright —
  (187, 4, 3) to (225, 8, 5), `LAV00.0`'s cells plain in it — **and** the
  mirrored image of the plant standing over it; the engine, on
  `REFLECTION_SHIFTED` as this install's ini has it, draws the reflection
  times the lit colour, (137, 20, 22). What is read since: no device test
  stands between the ini and the mode, so that machine's mode is its ini's,
  which is not known, where the compiled default is `REFLECTION`; and under
  `REFLECTION`
  a liquid face that is drawn at all is drawn as its own material, in group
  1's layer 12, by a camera whose mode word is not 0
  ([How a water face draws](#how-a-water-face-draws--read)). That would put
  the lava's own surface and the mirrored scene in one frame, which is what
  the recording shows, and the reflection camera is such a camera
  ([`CShade +0xbcc`](#not-established), below). **The number does not close
  it.** At that moment the
  sun's two lights lie along the ground — 0.05 of the second reaches a level
  face and none of the first — so the lava's lit colour is the scene colour's
  floor,
  (0.65, 0.19, 0.25) over `ENV_NLAVA`'s ambient (0, 47, 0), and `LAV00.0`'s
  mean is (174, 23, 0): the texture by that colour is (113, 4, 0), and
  doubled through `LAV07.0`, whose mean is (175, 23, 0), (155, 1, 0). The
  recording's (208, 7, 4) is the texture at about 1.2 of itself, or the first
  of those with half a red sky added; neither blend is read. Read since: pass
  type 5 is type 2's draw behind `UseReflections` (`0x10032940`), with nothing
  of its own that blends, and the mirror's camera never sets its under-water
  flag, so in **neither** mode does the read yet put a mirrored image under a
  liquid's own surface
  ([What the mirror draws](#what-the-mirror-draws--read-and-measured)); the
  recording shows both. Not found: the step between the filing and the device
  that lets the two share the frame, and which mode the recording's machine ran.
  **Read**: the step is the cell draw's own. For the mirror's camera, in either
  mode, a liquid's item has its ambient alpha overwritten with 0.1 and its
  blend mode with 4, `SRCALPHA`/`INVSRCALPHA` (`0x100447d9`, `0x100447e6`), and
  the 1815 liquid faces carry stream 14 at 1.0 on all their corners, so the
  mirror holds nine tenths of what the liquid mirrors
  ([How a water face draws](#how-a-water-face-draws--read)). Under `REFLECTION`
  the mirror's liquid also takes its microtexture, `LAV07.0` for the lava,
  doubled over it `DESTCOLOR`/`SRCCOLOR` (`CShade+0x1930`;
  [A liquid's microtexture](#a-liquids-microtexture--read-and-measured)), and
  an ini with no `EMBM` line runs `REFLECTION` (`iron3d.dll:0x10005513`, the
  default `"error"`, through `atol` at `0x100b4730`). *Derived* from the
  engine's own mirror at the two stretches measured
  ([What the mirror draws](#what-the-mirror-draws--read-and-measured)) — its
  pixel over the lit colour, (180, 26, 40) and (191, 32, 44), a tenth of
  `LAV00.0` by that colour over nine tenths of it, then doubled through
  `LAV07.0`'s mean by `ENV_NLAVA_M`'s lit (1, 1, 0.25) — `REFLECTION` gives
  about (238, 4, 0) and (251, 5, 0) with `LAV07.0`'s cells plain in it, where
  `REFLECTION_SHIFTED` gives (115, 5, 10) and (122, 5, 11) and no texture of
  the lava's own at all; the recording has (208, 7, 4). ~~Left: which mode that
  machine ran. The lava's numbers and cells and Mission 01's mirrored smoke
  favour `REFLECTION`, and Mission 01's soft, streaked image
  `REFLECTION_SHIFTED`
  ([What the recording shows](#what-the-recording-shows--measured)); *not
  established*.~~ **Measured** 2026-12-18: `REFLECTION`, on both series'
  machines. Mission 01's recording mirrors the hero's rounds bursting on a
  target at the shore (148.3 s), which are a round's and a unit's, classes 9
  and 4, that `REFLECTION_SHIFTED`'s mirror leaves out and `REFLECTION`'s takes
  (`Terrain.dll:0x10081544`–`0x1008157f`, `0x10081518`–`0x10081542`), the
  island's cliff, which both take, its control; and the Let's Play's C03 M01
  shows the lava's own texture and its mirror in one frame, at a red past what
  `REFLECTION_SHIFTED` can give
  ([What the recording shows](#what-the-recording-shows--measured)). So those
  machines' `Iron_3D.ini` sent `EMBM` as 0, or had no `EMBM` line. ~~The engine
  draws `REFLECTION_SHIFTED` alone, as this install's ini has it; drawing
  `REFLECTION` as well, behind a switch a player sets, is not done.~~ **Done**
  2026-12-23: the *EMBM* row of the video options picks between the two
  ([43-shell.md](43-shell.md#the-video-options)), and the lava comes out as the
  recordings' under `REFLECTION`
  ([Both modes drawn](#both-modes-drawn-beside-the-recordings--measured-and-seen)).
- ~~**The microtexture on a liquid drawn without its reflection.** A water face
  skips the one-pass second stage (`0x1002b49d`) and takes the microtexture
  in passes of their own, within 260 units of the eye over the field of view
  and at an alpha of at most 0.3 (`0x1002b512` on, the 0.3 at `0x1004f065`);
  those passes were not followed, and the engine draws none.~~ **Read**: one
  item over every triangle of the liquid's batch, the twin material whole lit
  by its own colours, blend mode 5, `DESTCOLOR`/`SRCCOLOR` — twice its colour
  times the liquid — with the depth test and no depth write, fogged toward
  127 grey, in the layer after the liquid's (`0x1002b5f3`, `0x1002b8da`,
  `0x1002b9e6`, `0x100412b3`). The 260 and the 0.3 are the ground's own passes
  on a device without render phase 9, and a liquid's take neither. The engine
  draws it with reflections off
  ([A liquid's microtexture](#a-liquids-microtexture--read-and-measured)).
- ~~**What the pass flags `0x120` leave out of the reflection**~~ — **read**:
  two draws test them. `0x20` keeps the mesh's shadow out
  (`AniMesh.dll:0x10014d2d`, `CShade::BeginDraw` and `EndDraw` through the
  shade's interface at `+4`), and `0x100` keeps a building from marking the
  camera as in a room (`Terrain.dll:0x100599df`) and from drawing the cells its
  portals name (`0x10059abb`). What leaves the most out is the mirror's object
  mask: `REFLECTION_SHIFTED`'s is classes 1, 3, 7 and 10, `0x48a`
  (`0x10081544`–`0x1008157f`), so no robot, no round and none of their sprites
  is in the mirror, where a building, a tree and a stone are, with theirs
  ([What the mirror draws](#what-the-mirror-draws--read-and-measured)).
- ~~**The liquid in its own reflection.**~~ — **read**. The mirror's camera
  never sets its under-water flag (`0x10046658`–`0x1004666e`), so it draws the
  liquid's faces **wherever the eye stands**, in group 1's layer 1 under
  `REFLECTION_SHIFTED` and layer 12, pass type 5, type 2's draw
  (`0x10032940`), under `REFLECTION`. ~~Not read: what keeps a liquid's own face
  out of its mirror, or lets what it mirrors through.~~ The cell draw gives the
  mirror's liquid an alpha of 0.1 and blend mode 4, `SRCALPHA`/`INVSRCALPHA`
  (`0x100447d9`, `0x100447e6`): the mirror holds a tenth of the liquid over nine
  tenths of what it mirrors, as Mission 01's and C03 M01's recordings show. The
  engine draws it so
  ([What the mirror draws](#what-the-mirror-draws--read-and-measured)).
- ~~**Culling in a mirrored frame.**~~ — **nothing is culled, in any frame.**
  The cull mode is set only by `Ngi32.dll`'s three draws, `NONE` where the
  draw's flags carry 4 (`0x1000748f`, `0x1000764f`, `0x10007793`), and every
  draw of the ground, the water, a mesh, the sky and a sprite carries it; no
  module, phase record or blend record sets render state 22
  ([Nothing is culled](#nothing-is-culled--read)). The mirror's transform is a
  mirror, but there is no cull mode for it to turn round.
- ~~**How the water blends.**~~ — it does not: the `REFLECTION_SHIFTED`
  surface sets blend mode 0 outright at `0x1002cdd0`, and the ordinary ground
  takes mode 0 from `CShade+0xbf4`, so nothing under a lake shows through
  ([The ground draws opaque](#the-ground-draws-opaque--read-and-measured)).
- ~~**How far the bump displaces.**~~ — *narrowed*: the game sets stage 0's
  bump matrix to 0.01 on its diagonal and 0 off it, the luminance pair to 1
  and 0, from the water's pass (`0x1002cd1e`–`0x1002cd66`) through the phase
  setter (`Ngi32.dll:0x100087b1`–`0x10008887`), and makes the bump map `V8U8`,
  du in the low byte (`0x10007ee0`–`0x10007ef1`, the format's words at
  `0x10034654`) ([How far the bump displaces](#how-far-the-bump-displaces--read)).
  Left: what a signed byte stands for on the device, 64 ÷ 127 or 64 ÷ 128 for
  the largest du, which the binary does not say — 0.04 units apart across
  Tut_1's box.
- ~~**`CShade +0xbcc`.**~~ — **it is the drawing camera's mode, and it is
  set.** The word is what slot 24 of the camera a draw begins with answers
  (`0x10045f53`–`0x10045f65`), the buffering camera's `+0x280`
  (`0x10083010`), and its setter is slot 23 of the same vtable, `0x1009c3b0`
  (`0x10082fd0`, the entry at `0x1009c40c`). An earlier reading here found no
  call to it and took the word as always 0. The call is `0x10085365`, and it
  was missed for being read in the wrong coordinates: the routine it stands
  in, `0x100852e0`, is slot 14 of the vtable `CCamera` installs at its `+4`
  (`0x1009c5c4`, the entry at `0x1009c5fc`), so its `this` is four past the
  object, and what it reads as `+0x198` and `+0x19c` are the object's
  `+0x19c` and `+0x1a0` — the buffering camera's interface `0x12`, which the
  constructor asks for there (`0x10083aca`–`0x10083aed`) and which is the
  start of that object, the vtable with the setter in it (`0x100818e8`–
  `0x10081911`, `0x10081587`), and **the camera's own mode** (`0x10083aa6`): 2 on `REFLECTION_SHIFTED`, 1 on `REFLECTION`, 0
  on every other. Under a second argument that is not 0 it hands the one to
  slot 23 of the other (`0x1008533e`–`0x10085365`). So the word is 0 while
  the scene's camera draws and 1 or 2 while the reflection camera does, which
  is what `CSun`'s draw and the sky's fourth draw ask of it
  ([10-sky.md](10-sky.md#the-skys-first-draw-is-a-screen-wide-quad--read)).
  ~~Not read: who calls slot 14, and with what.~~ **Read**: for the
  reflection camera, the landscape's own slot 14 (`0x1001fcd0`, the entry at
  `0x1009a4a0` of the vtable at its `+4`), which builds the camera by its name
  (`0x1001fe75`, `0x1001fec9`), keeps it at `0x100a6004` and calls its slot 14
  with the argument it was called with itself (`0x1001ff0e`), then sets its
  flag word to 1 (`0x1001fff7`). The landscape's, like a scene camera's, is
  called by `World3D.dll` for every object it makes — `CreateObject` with 0
  once the object is loaded (`0x10007d1a`) and with the word `SetGameTime`
  keeps (`0x10032a38`) before it returns (`0x10007e6e`). Slot 14 also zeroes
  the camera's flag word (`0x1008542e`), and each reflection draw then hands
  the mirror's camera the scene camera's whole word
  (`0x10083f0e`–`0x10083f20`).
- ~~**What a basement builder's piece is, and where the band is
  triangulated.**~~ — **read**: a piece is one triangle of a quad-edge
  constrained Delaunay triangulation; the band is the triangulation of the ring
  between the outer contour, cut at every landscape edge it crosses, and the
  inner ring, and a cut face keeps exactly its part outside the outer contour
  in its own texture pair
  ([The pieces are triangles](#the-pieces-are-triangles-of-a-constrained-delaunay-triangulation--read-and-measured)).
- **The 16 placed buildings not on their contour's mean.** The insertion sets a
  building down on the mean height of its cut outer contour while `IBuilding`
  slot 13 answers 1, which `CBuilding`'s constructor sets; 151 of 167 already
  stand there, and 8 bridges and 8 buildings do not. Whether the game moves
  them, and what calls the flag's setter (slot 12, `0x10056cb0`), is not read
  ([A building is set down](#a-building-is-set-down-on-the-mean-of-its-contour--read-and-measured)).
