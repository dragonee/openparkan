# Land.map — the navigation mesh

Every map has a second map under the one you see, and it is the one the AI finds
its way by. It divides the whole ground into polygons, called **areals**, and says
of each which areals lie across its edges and whether anything may walk there. It
is why a warbot goes round a cliff or takes a bridge instead of driving straight at
its target: a route is a chain of walkable areals.

- Much of a map is not walkable. From map to map, between 3% and 53% of the ground
  is.
- Walkable ground is flat ground. The game never brakes a machine the AI drives on
  a slope, so this marking is what keeps one off it.
- A lake is an areal of its own.
- Trees, stones and buildings are not in the file. The game cuts them out of the
  areals as they are added.

How a route is planned over it is in [24-motion](24-motion/routes.md). The file is
`Land.map`, one to a map. This page is its layout, what the game does with it as it
loads, and how both are known.

## What it looks like

Areals are mostly triangles and quads. On SC_3 there are 292 triangles, 120 quads,
46 pentagons, and a tail up to 14 vertices. Big polygons cover open ground, and the
decomposition refines sharply along cliffs, the river canyon and the coastline: the
shape of the terrain is visible in the mesh.

Most areals are convex, but not all: 10,441 of 34,662 turn back by more than 0.6° at
some corner (*measured*).

## What an areal says about its ground

### Where a walker may go

Status: *read*, and *measured*.

**The first flag word says it.** The areal map links an areal to its neighbours
only when both set it, and a walker is refused a goal on one that does not; the
engine's strings call the others *Non-Walkable*. Only 3% to 53% of a map's area is
walkable. See [24-motion](24-motion/evidence/routes.md#the-global-path).

**A walkable areal is flat ground** (*measured*). Of the level-0 land faces off water
whose centre lies on an areal, across all 33 maps, 85 of 21700 on word 1 are tilted
past 0.6 rad, the cone a mode-2 chassis brakes at, against 75804 of 150291 on word 0.
The game never brakes a machine the AI drives, so this word is what keeps one off a
slope ([24-motion](24-motion/evidence/ground.md#ground-and-slope)).

### Lakes

Status: *measured*.

**A lake is its own areal.** Every areal whose third flag word has all of `0xF0` set
covers only water and liquid-bed faces, and every other areal is ground apart from 12
shore faces (at the level-0 faces whose centre lies in exactly one areal;
`Areal.lake`). Tut_1 has 5 such areals among 378. See
[24-motion](24-motion/evidence/ground.md#lakes-in-the-areal-map).

## How areals are linked in the game

### What is cut out of them

Status: *read*.

The things that stand on the map are *statics*: the trees, the stones, and **every
building**. A building's behaviour hands its own id to `OnAddStatic`, slot 44, as it
attaches (`Behavior.dll:0x10006078`), so a building cuts its `.bas` outer ring out of
the areals and links its own exits in. An areal something is cut out of is *broken*,
and what is left of it is a set of *sub-areals*.

How a contour is cut out of an areal, point by point, is in
[24-motion](24-motion/evidence/routes.md#how-a-footprint-is-cut-out-of-an-areal).

**A building destroyed keeps its hole for good** (*read*). A filing
takes a static off before it asks its contour, so only a building filed with none
loses its hole. The contour, the behaviour's `+0x968`, is written by its constructor
and its construction sphere's task alone, and a building's death neither runs that task
again nor destroys it. The shell stays in the game queue, and an areal cut again asks it
afresh and gets the same contour: its ring, or what the sphere's phase had made it. A tree
or a stone is taken off as it leaves the world. See
[24-motion](24-motion/evidence/routes.md#a-building-is-a-static-too) and
[24-motion](24-motion/evidence/routes.md#who-relinks-a-hall-way).

### An areal and a building's exits

Status: *read*.

**An areal links to a building's exits only when its links are made again with
the building standing.** The pass that links an areal (`ArealMap.dll:0x10023240`)
also links it to every building exit over it. It runs over every areal once, as the
map loads, before any building is in the game. After that it runs only for the areals
a static cuts, their walkable neighbours and the areals under its own hall-way
vertices, as it is added or taken away. The exits' own links back to the ground are
made at each of those adds and removes, for every building.

Of 1075 exits the missions place, 1036 are linked.

### A whole areal and a broken one

Status: *read* 2026-12-20, and *measured*.

**A whole areal links to a broken one only across an edge that holds one sub-areal**
(`ArealMap.dll:0x100232fd`–`0x10023357`). The broken areal keeps a table of its own
edges (`+0x78`, 20 bytes an edge) listing the sub-areal edges that lie on each. Where
the twin of the whole areal's edge lists other than one, the link pass logs
*"!!! Logical Error: Non-BrokenAreal's edge … is equal to BrokenEdge of BrokenAreal …"*
and links nothing across it, though the sub-areals still link back.

A footprint that cuts an edge in two straddles it and so breaks the areal on the other
side too. *Measured* over the 28 missions with a hero: none of the 2400 edges from a
whole walkable areal onto a broken one is cut so
([24-motion](24-motion/evidence/routes.md#a-tree-or-a-stone-cuts-the-areals-it-stands-on)).

### What a point resolves to

Status: *read*, `ArealMap.dll:0x10024110`.

| kind | the point is on |
|---:|---|
| 0 | no areal |
| 1 | an unbroken areal |
| 2 | a sub-areal of a broken one |
| 9 | a hole in a broken one: a contour that lies wholly inside one of its sub-areals |
| 10 | a contour that crosses a sub-areal's edge, moved 1.5 m out |
| 8 | the broken areal itself, and none of those: an areal swallowed whole |

Only 1 and 2 are nodes of the walker's search, beside a hall way's exits (3) and
vertices (6). A goal or a unit on 8, 9 or 10 has no way anywhere
([24-motion](24-motion/evidence/driving.md#how-a-walk-joins-a-hall-way)).

## What the game asks the map

Status: *read* 2026-12-31.

The map does more than lead walkers. It also knows every unit and building by its logic id, which areal each stands on,
the mineral lodes, the patrol areas and the pastures. The rest of the game asks it all this through one table of
functions (`ArealMap.dll:0x10039810`). Most of those questions are described where their answers are used. These nine are
not, and **six of the nine nobody asks**:

| slot | the question | the answer | who asks |
|---:|---|---|---|
| 4, `0x1001fa20` | *an object leaves the game* | nothing: it tells the object to give up its logic id by setting −1, which the object refuses | the game queue, for every unit and building it takes off its lists (`World3D.dll:0x10005fc2`) |
| 14, `0x10020ab0` | which units and which buildings stand on areal *i* | the two lists of logic ids and their lengths | each clan's own map, whenever it refreshes the areal (`0x1000189d`) |
| 19, `0x10020f10` | make a building from a scheme at a placement | the building | **nobody** |
| 23, `0x100217a0` | in which building's outline, grown by a margin, a point lies | the building's id, or −1, and a point outside it | **nobody** |
| 24, `0x10021c10` | where a line crosses the outline of the object with a given id | the first and the last side crossed, −1 and −1 for none | **nobody** |
| 40, `0x100243d0` | *register a name for a logic id* | 1, or 0 for a name in use | **nobody** |
| 41, `0x10024680` | *forget a name* | 1, or 0 for one it does not have | **nobody** |
| 42, `0x10024860` | the logic id a name stands for | the id, or −1 | **nobody** |
| 49, `0x1001e8c0` | the graph record of a node | an areal's, a sub-areal's, or a hall way's vertex or exit; none for any other kind | the walker's search (`Behavior.dll:0x10042daa`, `0x1004324c`, `0x100432ec`), and the map as it numbers [its zones](24-motion/evidence/routes.md#the-zones-which-nothing-asks-for) (`0x1001eeaa`) |

- **An object's leaving** (slot 4). The object's `SetLogicID` refuses −1 and logs *"LogicID -1 Rejected"*
  (`Behavior.dll:0x1000858a`, `0x100086e0`). The id is given back by the object itself as it is released
  ([34-progression](34-progression/evidence/objectives.md#what-takes-a-dead-unit-off-a-route)). Handed no object, the slot logs *"Greate bug in Victor's code"*.
- **What stands on an areal** (slot 14) is what a clan's AI knows of the map
  ([31-packages](31-packages/evidence/tasks.md#where-a-search-looks)). It answers 0 for an areal past the last, and
  logs *"bad initialization"* where the map has not as many lists as areals.
- **The point outside a building** (slot 23) is worked out for every building within 450 m of the point. Its outline is
  the behaviour's variable `0x203`, each corner pushed the margin further from the corners' mean. The point answered lies on the
  line from that mean through the point asked about, past the farthest corner by a distance the asker gives.
- **The outline's sides** (slot 24) are of an object found by its id in the game queue, not by its logic id.
- **A node's record** (slot 49) is checked against the node it was asked for, and *"Error in Apex Logic"* is logged where
  the two differ. The kinds are those that [a point resolves to](#what-a-point-resolves-to) and a hall way's own; the ground,
  a hole and a contour of a broken areal have no record. One more call of it stands in a function nothing reaches
  (`Behavior.dll:0x10015f65`). openparkan's search keeps its nodes by the same kinds.

### The names

**The map keeps a tree of names, and it stays empty.** It is made empty with the map
([24-motion](24-motion/evidence/routes.md#how-the-map-is-set-up)). A name would stand for one logic id. Nothing registers one,
nothing asks for one, and the missions and scripts name every object by its number. So openparkan has none.

### How nobody was established

Every call through a slot's offset in the 16 modules was listed with where its receiver comes from: 90 at slot 19's, 38 at
23's, 65 at 24's, 13, 14 and 2 at the names'. None of these receivers is the map. It is got in four ways, and each was
looked for: the export `GetSystemArealMap`; interface `0x302`; the pointer an object of `Behavior.dll`, `ai.dll` or
`iron3d.dll` keeps (`+0x48`, `+0x360`, `+0xae8`); and the landscape's own (`+0x7bec`). Where the receiver could not be
told, the call pushes fewer arguments than the slot takes, or is a library's, for drawing or streams. *The control*, the same list at slot 21, the object by its
logic id, finds 69 calls on the map, and at slot 44 the two that
[file a building](#what-is-cut-out-of-them).

## Layout

Each map's `Land.map` is an [NRes](01-nres.md) archive with a single member of type 12
named `ArealMap`. It holds the areals, the adjacency between them, and a uniform grid
that indexes them for point lookup.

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

So an areal is `56 + V*20` bytes when B is zero: 196 for one of 7 vertices.

**The areal count is not in the payload.** It lives in the NRes directory
entry's element-count field at offset +4; see
[01-nres.md](01-nres.md#things-worth-knowing).

### The two words of an edge

Status: *measured*.

**The first is the areal across that edge**, or `-1` on the boundary of the mesh.

**The second is the twin edge**: the index of this same edge in the neighbour's own
list, so a path walker crossing it arrives knowing which edge it came in by. On
**193418 of 193418** shared edges it names the edge in the neighbour that points
straight back, and it is `-1` on all 4280 boundary edges.

An areal has up to 285 edges. It is the same winged-edge link the land mesh keeps in
face field 13, where it is packed into two bits because a triangle has three edges;
see [03-terrain](03-terrain/).

### The centre is the load's, not always the record's

Status: *read*, and *measured*.

The walker's search measures a whole areal from its centre. The record's centre lies
within 0.07 m of its corners' mean on every areal, and on 1029 of the 34,662 that mean
lies outside the areal, 274 of them walkable.

The loader does not keep those. As it reads each areal it tests the record's centre
against the areal's own outline (`ArealMap.dll:0x1001e30a`). Where it lies outside,
the loader writes over it the first of up to 300 points drawn about it by the module's
`rand()` that lies inside (`0x1001e317`–`0x1001e44b`); 18 slivers, 4 of them walkable,
take none and keep the record's. Nothing seeds that `rand()`, so the draws begin at 1
as the game starts
([24-motion](24-motion/evidence/routes.md#which-points-a-sub-areal-keeps-and-where-its-centre-falls)).

### The sub-blocks are carried and never used

Status: *read*.

The per-areal load (`ArealMap.dll:0x10007640`, called for each areal from the
map loader at `0x1001e2cb`) copies nothing: it keeps pointers into the
payload. Into the 120-byte areal it writes the record's address (`+4`), V
(`+8`), the vertex pointer (`+0xc`), the edge pointer (`+0x10`) and the
vertices' xy box (`+0x14`..`+0x20`).

Then it moves the cursor past `(V + 3B) × 8` bytes of pairs and, for each sub-block,
past `4 + n × 12`, which is the layout above. It keeps **no field for B**, no pointer to
the three extra pairs and none to the points; the only count the areal holds is V. So a
map could carry sub-blocks and the game would step over them and keep nothing of them.
None ships any, so what an editor meant by them is not in the data either.

That the kept record address is never used to reach `+0x34` again was searched within
`ArealMap.dll` only.

## Verified by

`uv run openparkan verify`, over all 33 maps:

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

This was the first format here to be recovered by **disassembling `ArealMap.dll`**
rather than by inference from data; see [09-method.md](09-method.md) for why, and what
that changes.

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

## What isn't known

- **What the low bits of an areal's third flag word mean.** They hold a value from 1 to
  29 on ground, and 0 or 2 on a lake.
- **What an editor meant by the sub-blocks.** No shipped map has one.
