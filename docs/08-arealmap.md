# Land.map — the navigation mesh

Each map's `Land.map` is an NRes archive with a single member of type 12 named
`ArealMap`. It holds a decomposition of the world into polygons, *areals*, the
adjacency between them, and a uniform grid that indexes them for point lookup.
Most areals are convex, but not all: 10,441 of 34,662 turn back by more than
0.6° at some corner (*measured*).

This is the pathfinding structure. It is also the first format here recovered
by **disassembling `ArealMap.dll`** rather than by inference from data —
see [09-method.md](09-method.md) for why, and what that changes.

```
uv run openparkan verify        # includes six ArealMap checks
```

## Layout

```
areals × count                       count comes from the NRes directory entry,
                                     not from the payload
uint32   cells across, cells down    128 × 128 on every shipped map
for x in range(across):              note: x is the OUTER loop
    for y in range(down):
        uint16   item count
        uint16 × item count          indices of areals covering that cell
```

One areal:

```
0x00  float32  centre x, centre y
0x08  float32  0, 0
0x10  float32  area of the polygon
0x14  float32  0, 0, 1.0
0x20  uint32   flags: word 0 is 1 on a walkable areal, 0 elsewhere; word 2
               has all of 0xF0 set (240, 242) on a lake and 1..29
               elsewhere; words 1 and 3 are 0
0x30  uint32   vertex count V
0x34  uint32   sub-block count B          zero on every shipped map
0x38  float32  V × [3]                    polygon vertices
      int32    V × [2]                    per edge: neighbour areal, twin edge
      int32    3B × [2]                   three more pairs per sub-block
      B × { uint32 n; float32 n × [3] }   a sub-block: n points
```

So an areal is `56 + V*20` bytes when B is zero — which is exactly the 196-byte
stride visible in a hex dump of a 7-vertex areal, and the reason a fixed-stride
guess almost worked and then fell apart.

### The sub-blocks are carried and never used — *read*

The per-areal load (`ArealMap.dll:0x10007640`, called for each areal from the
map loader at `0x1001e2cb`) copies nothing: it keeps pointers into the
payload. Into the 120-byte areal it writes the record's address (`+4`), V
(`+8`), the vertex pointer (`+0xc`), the edge pointer (`+0x10`) and the
vertices' xy box (`+0x14`..`+0x20`). Then it moves the cursor past
`(V + 3B) × 8` bytes of pairs and, for each sub-block, past `4 + n × 12` —
which is the layout above — and keeps **no field for B**, no pointer to the
three extra pairs and none to the points; the only count the areal holds is
V. So a map could carry sub-blocks and the game would step over them and keep
nothing of them; none ships any, so what an editor meant by them is not in
the data either. That the kept record address is never used to reach `+0x34`
again was searched within `ArealMap.dll` only.

**A lake is its own areal.** Every areal whose third flag word has all of
`0xF0` set covers only water and liquid-bed faces, and every other areal is
ground apart from 12 shore faces (*measured* at the level-0 faces whose centre
lies in exactly one areal; `Areal.lake`). Tut_1 has 5 such areals among
378. What the low bits mean is not established; see
[24-motion.md](24-motion.md#lakes-in-the-areal-map--measured).

**The first flag word says where a walker may go** (*read*). The areal map
links an areal to its neighbours only when both set it, and a walker is
refused a goal on one that does not; the engine's strings call the others
*Non-Walkable*. Only 3% to 53% of a map's area is walkable. See
[24-motion.md](24-motion.md#the-global-path--read-and-measured).

**A whole areal links to a broken one only across an edge that holds one sub-areal**
(*read* 2026-12-20, `ArealMap.dll:0x100232fd`–`0x10023357`). The broken areal keeps a
table of its own edges (`+0x78`, 20 bytes an edge) listing the sub-areal edges that lie
on each; where the twin of the whole areal's edge lists other than one, the link pass logs
*"!!! Logical Error: Non-BrokenAreal's edge … is equal to BrokenEdge of BrokenAreal …"*
and links nothing across it, though the sub-areals still link back. A footprint that cuts
an edge in two straddles it and so breaks the areal on the other side too, and *measured*
over the 28 missions with a hero, none of the 2400 edges from a whole walkable areal onto a
broken one is cut so
([24-motion.md](24-motion.md#a-tree-or-a-stone-cuts-the-areals-it-stands-on--read-and-measured)).

**An areal links to a building's exits only when its links are made again with
the building standing** (*read*). The pass that links an areal
(`ArealMap.dll:0x10023240`) also links it to every building exit over it, and it
runs over every areal once, as the map loads, before any building is in the
game; after that only for the areals a static cuts, their walkable neighbours and
the areals under its own hall-way vertices, as it is added or taken away. The
exits' own links back to the ground are made at each of those adds and removes,
for every building. ~~The statics are the trees and the stones.~~ **So is every
building** (*read* 2026-12-13): its behaviour hands its own id to `OnAddStatic`,
slot 44, as it attaches (`Behavior.dll:0x10006078`), so a building cuts its `.bas`
outer ring out of the areals and links its own exits in. Of 1075 exits the
missions place, 1036 are linked. **A building destroyed keeps its ring cut for good**
(*read* 2026-12-15): a filing takes a static off before it asks its contour, so only a
building filed with none loses its hole, and its contour, the behaviour's `+0x968`, is
written by its constructor and its construction sphere's phases alone; its shell stays in
the game queue, and an areal cut again asks it afresh and gets the same ring. See
[24-motion.md](24-motion.md#a-building-is-a-static-too--read-and-measured) and
[24-motion.md](24-motion.md#who-relinks-a-hall-way--read).

**A walkable areal is flat ground** (*measured*). Of the level-0 land faces off water
whose centre lies on an areal, across all 33 maps, 85 of 21700 on word 1 are tilted past
0.6 rad, the cone a mode-2 chassis brakes at, against 75804 of 150291 on word 0. The game
never brakes a machine the AI drives, so this word is what keeps one off a slope
([24-motion.md](24-motion.md#ground-and-slope--read)).

**A point resolves to one of six kinds** (*read*, `ArealMap.dll:0x10024110`): none (0), an
unbroken areal (1), or, on a broken one, a sub-areal (2), a hole (9), an inflated contour (10),
or else the broken areal itself (8). Only 1 and 2 are nodes of the walker's search, beside a
hall way's exits (3) and vertices (6); a goal or a unit on 8, 9 or 10 has no way anywhere
([24-motion.md](24-motion.md#how-a-walk-joins-a-hall-way--read-and-measured)).

**The areal count is not in the payload.** It lives in the NRes directory
entry's element-count field at offset +4 — see [01-nres.md](01-nres.md), which
this discovery corrected.

Edge field 0 is the index of the areal across that edge, or `-1` on the
boundary of the mesh. **Field 1 is the twin edge** — the index of this same
edge in the neighbour's own list — so a path walker crossing it arrives
knowing which edge it came in by. On **193418 of 193418** shared edges it
names the edge in the neighbour that points straight back, and it is `-1` on
all 4280 boundary edges.

It had been set aside because it "ranges beyond the areal count, so it is not
a second areal reference". That was right and stopped one step short: it is an
*edge* reference, and an areal has up to 285 of them. It is the same
winged-edge link the land mesh keeps in face field 13, where it is packed into
two bits because a triangle has three edges; see
[03-terrain.md](03-terrain.md).

## What it looks like

Areals are mostly triangles and quads. On SC_3: 292 triangles, 120 quads, 46
pentagons, and a tail up to 14 vertices. Big polygons cover open ground and the
decomposition refines sharply along cliffs, the river canyon and the coastline
— the shape of the terrain is visible in the mesh.

### The centre is the load's, not always the record's — *read*, and *measured*

The record's centre lies within 0.07 m of its corners' mean on every areal, and on 1029 of the
34,662 that mean lies outside the areal, 274 of them walkable. The loader does not keep those: as
it reads each areal it tests the record's centre against the areal's own outline
(`ArealMap.dll:0x1001e30a`) and, where it lies outside, writes over it the first of up to 300
points drawn about it by the module's `rand()` that lies inside (`0x1001e317`–`0x1001e44b`); 18
slivers, 4 of them walkable, take none and keep the record's. Nothing seeds that `rand()`, so the
draws begin at 1 as the game starts
([24-motion.md](24-motion.md#which-points-a-sub-areal-keeps-and-where-its-centre-falls--read-and-measured)).
The walker's search measures a whole areal from this centre.

## Verified by

Six checks in `uv run openparkan verify`, over all 33 maps:

- **The payload is consumed exactly** — 33/33, 34662 areals. This is the same
  check the engine makes; it panics with *"SystemArealMap panic: Incorrect
  ArealMap"* if the cursor does not land on the end.
- **The cell grid is 128 × 128** on every map.
- **Adjacency is mutual** — 33/33 maps. Whenever areal A names B across an
  edge, B names A back, which is what establishes edge field 0.
- **The stored area matches the polygon** — 34301 of 34662 areals agree with
  their own shoelace area within 2%.
- **Areals span the same extent as the terrain**, to within a unit.
- **Areals tile the map** — the areas sum to the full square, to within 1%, on
  every map. The decomposition has no gaps and no overlaps.
- **Every cell index is a real areal.**
- **A third of the areals are not convex** — 10,441 of 34,662 turn back by
  more than 0.6° at a corner.
- **3% to 53% of a map's area is walkable** — from 2.6% on `Mission.03.bis`
  to 53.3% on `ILKON`; and on KM_4 the canyon floor under the bridge is not,
  while both banks are.
- **A walkable areal's ground is under the 0.6 rad cone, and the others' is
  not** — 85 of 21700 land faces past it against 75804 of 150291.

Two more sit with the ground checks: **the four flag words take only the
values above** — 34662 areals — and **a lake areal holds only water and
liquid-bed faces**, with a dozen shore faces the only exception the other way.

## How the layout was found

`ArealMap.dll` exports named functions, and `CreateSystemArealMap` calls a
loader that panics with *"Failed Loading ArealMap"*. Inside it:

- it looks up **chunk type 12** and strides the resource directory by **64
  bytes** — independently confirming the NRes model derived from data;
- it reads the areal count from directory offset **+4**;
- for each areal it calls a per-areal load that skips **0x30** bytes of header,
  reads two counts, and advances the cursor by `V*12 + (V+3B)*8` plus the
  sub-blocks — giving the record layout above;
- it then reads two `uint32` grid dimensions and walks x-outer, y-inner reading
  a `uint16` count and that many `uint16` items per cell;
- it packs each cell into one 32-bit word: **low 22 bits = start index, top 10
  bits = item count** — matching the debug strings `CellStartIndex` and
  `CellItemNum`;
- finally it compares the cursor against the chunk size and panics on a
  mismatch.

The engine's own strings name the concepts: `Areals`, `cells`, `BrokenAreal`,
`SubAreals`, `MigrationAreals`, and *"MHallWay panic: cannot load path graph"*.
