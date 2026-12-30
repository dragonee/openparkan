# Evidence: building sites

What [building-sites.md](../building-sites.md) rests on, under the same headings.
Addresses with no module are `Terrain.dll`'s. The game's log calls the footing the
*basement* and its faces *basement faces*.

## What placing a building does

### Placing a building cuts the landscape

Status: *read* in outline, and *measured*.

A building does not stand on the landscape: it is let into it. What its
placement changes decides what a unit walking inside it finds underfoot and
what the camera sees through its floor
([24-motion](../../24-motion/evidence/buildings.md#the-ground-inside-a-building)).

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
"marker 1" of [07-objects](../../07-objects/evidence/files.md#bas-is-a-buildings-ground-plan) is a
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
  were %d outside triangles"*, *"New faces in patch qty = %d"*). These are new
  faces: they go into free slots past the map's own, and a deleted face's slot
  keeps no face, only the patch's number
  ([Which squares a building's patch lists](drawing.md#which-squares-a-buildings-patch-lists)).
  Each cut face's triangles reach exactly to the outer contour
  ([below](#the-pieces-are-triangles-of-a-constrained-delaunay-triangulation)).
- It builds the **basement**, the faces between the outer contour and the
  inner one (*"New basement faces qty = %d"*, `0x10011a22`; *"Final outer
  contour and inner contour intersect"* when the two cross): the constrained
  Delaunay triangulation of the ring between them
  ([below](#the-pieces-are-triangles-of-a-constrained-delaunay-triangulation)).
- It sets the building down on the mean height of its cut outer contour
  ([below](#a-building-is-set-down-on-the-mean-of-its-contour)).
- An edge of a **piece** that is the whole of an edge of the face it was cut
  from takes `0x8000 | n` as its neighbour (*"OUTER LINK!!!!, #%d"*,
  `0x1000c8e7`), where `n` is that face's neighbour, the landscape **round** the
  cut. The pieces, the basement and the faces round them are linked by three
  passes after both builders have run
  ([below](#how-the-laid-faces-are-linked)).
- The cell's draw order is then rebuilt ([What the engine does with the byte](file.md#what-the-engine-does-with-the-byte)).
  That builder leaves out every face whose flags carry `0x20` or `0x800`
  (`0x10060530`, `0x10060547`). Landscape `0x20` is world face bit `0x8`, which
  the ground search also excludes. The landscape's flags are the file's face
  record read as one dword — the flags word low, the surface word high — so
  that bit is **the flags word's `0x20`**, and the class bit 8 the ground
  search excludes beside it is **the surface word's `0x04`**; 0 of the 275882
  faces carry either
  ([24-motion](../../24-motion/evidence/ground.md#finding-the-ground)). No writer of either
  bit was found in the insertion (a scan of its range for `or` and masked
  writes).

### Nothing of the landscape is left inside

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

### A building made in play

**A building made in play is let in the same way, drawing and all** (*read* 2026-12-17).
There is one insertion and one way to it. `CLandscape::PlaceBuilding`'s address stands in
the module once, as slot 3 of `ITerrain`'s vtable (`0x1009a444`, the vtable at `0x1009a438`),
and nothing calls it directly; a building's controller calls it through action 20
([13-control](../../13-control/)), which the first state of every one of the 30 `fortif.rlb`
controllers runs as the building is made, whether the mission's loader made it or the
play did ([15-behaviour](../../15-behaviour/evidence/functions.md#what-the-consoles-create-bcreate-and-death-do)),
and which a construction sphere's code 0 runs 40 s in
([32-builder](../../32-builder/evidence.md#the-construction-sphere)). The insertion
is called from `PlaceBuilding` alone (`0x1000e3ce`), and in it, once each and with no test
of whether the game is loading or running: the new corners and faces go to the landscape
(`CLadnscape::Patch()`, sic, `0x1001e580`, called at `0x10014518`), and the cell's draw
order is built again (`0x10064770`, called at `0x10013f20`). So **the landscape's drawing
is cut under a building made in play, and its footing laid, exactly as under one the
mission places**; and what draws the building is the same `CBuilding` either way.

## How the ground is cut

### The pieces are triangles of a constrained Delaunay triangulation

Status: *read*, and *measured*.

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
(`0x10056cb0`), is called with 2 for a building whose start flag the mission sets
([04-missions.md](../../04-missions.md#the-start-flag-keeps-a-building-at-its-file-height)).

`StartCheckMaxBasementAngle` (`0x100150f0`) builds the placement test's band the
same way: a box (`0x1001539e`), the outer ring's edges labelled (1, 2)
(`0x1001556e`) and the inner ring's (2, 1) (`0x1001575d`), then the flood; and
`FindMinNormalZProc()` (`0x1000da20`) takes the triangles labelled 1
([32-builder](../../32-builder/evidence.md#the-test-isplacementvalid)).

*Measured*, with openparkan's own triangulation of the same rings (`engine`,
`cdt.rs`): for **all 167** buildings the install's missions place, the band's
faces tile the ring between the final outer contour and the inner ring — their
areas across the ground sum to the one's less the other's, every face turning
anticlockwise. The Large Factory's final outer contour on Tut_2 has **29**
corners, its own 14 and 15 crossings; the Outpost's 24 and the generator's 40.

### The two builders are callbacks over a walk

Status: *read*.

The insertion passes each of the two builders, the piece builder (`0x1000bdb0`)
and the basement builder (`0x1000cd40`), with an object, to `0x10007f00` (362 bytes, 8 callers: six in the
insertion and one each in `StartCheckMaxBasementAngle` and
`CheckMaxBasementAngle`), which loops over the object and calls the callback
for each piece it holds (`0x10007f7d`, `0x10007fe7`). The first is handed one
object per landscape face of state 3, a **cut** face, from a list at the
insertion's `[ebp−0x74c]` (`0x10011b84`–`0x10011cc5`), after that face's own
flags and texture pair are copied into the template. The second, which names
itself `AddBasementFaceProc()` in its assertion, is handed one object for the
whole insertion (`[ebp−0x24]`, `0x10011ce9`). The count the insertion logs as
*"New basement faces qty"* (`0x10011a22`) is printed before either runs, so the
game calls both sets basement faces. (The builders are 3972 and 3285 bytes.)
An object is a constrained Delaunay triangulation and a piece one of
its triangles; the band is triangulated where its object is built, and a cut
face's own triangles cover exactly the part of it outside the outer ring
([above](#the-pieces-are-triangles-of-a-constrained-delaunay-triangulation)).

## The footing

### What a basement face wears

Status: *read*, and *measured*.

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
later (`0x1000d9e4`) goes to `+6`, which is [the face record's](file.md#the-face-record-28-bytes-14--uint16)
always-`0xFFFF` field 3 and not the surface. The flags then take a conditional
**`0x8000`** (`0x1000d9fa`–`0x1000da0b`): a local float is compared against
zero and the bit is set unless it is negative. Which float that is, and so
which of the band's faces wear the bit, is **not established**.

Each corner takes a layer-1 UV from **its own world x and y times 0.066**
(`0x1009a214`, packed at 1024 to the UV unit at `0x1000d4be`), a blend of 1
(`0x1000d1fd`) and a **zero vertex normal** (`0x1000d106` into the packer at
`0x10015fd0`), which the insertion fills in later from the faces that meet at the corner
([below](#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner)).
The UV unit is 1024 (`0x100227c0`, `1.0/1024`,
[The UV unit is 1024](file.md#the-uv-unit-is-1024)),
so the foundation tiles **every 15.15 world units**, against the landscape's
[70 to 512](file.md#the-uv-unit-is-1024). A basement face's flags are `0x300`, without the `0x400` the
microtexture is drawn under.

**Layer-1 slot 0 is the footing material, and nothing else uses it**
(*measured*). `Land1.wea` names slot 0 `B_S0` on 32 of the 33 maps and
`B_MTP_01` on FINAL; `B_S0`'s texture is `B_FOUND`, a grey foundation slab. Of
the **275882 faces across all 33 maps, not one names layer-1 slot 0** — at
either level of detail. The slot is reserved for the faces the engine makes,
which is why a building in the game stands on a band of stone.

## How the footing is lit

### A footing is lit

Status: *seen* (2026-12-13), and *read*
([below](#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner)).

On the footings of Tut_3's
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
the scene colour is over what the sun gives a flat face.

The builder writes the zero and nothing in the builder writes it again. Two other places
in the module pack a normal by 127: `0x10012b59` makes the cut landscape's corners, and
`0x10013b38` is the insertion filling every zero in, footing and pieces
alike, from the faces that meet at the corner
([below](#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner)).
The bit `0x100`, which a footing's faces carry and no shipped face does, plays no part in
it: no test of it was found in the shade.

### The insertion fills the zero in from the faces at the corner

Status: *read*, and *measured*.

**The zero is a mark, and both builders make it.** The piece builder packs (0, 0, 0) for
each corner it makes too (`0x1000c124`–`0x1000c15e`), as the basement builder does
(`0x1000d106`). Once the three passes have linked the new faces
([below](#how-the-laid-faces-are-linked)), the insertion walks its whole
vertex list (`0x100135e1`–`0x10013b94`, the list at `[ebp−0x724]`, its count at
`[ebp−0x720]`):

1. it unpacks the corner's three signed bytes (`+0xc`) at 1⁄127 — the static at
   `0x100a58ec`, 0 in the file and `1.0 / 127` once its initialiser at `0x10015fb0` has run;
2. where all three come to exactly 0 (`0x100137dd`–`0x10013814`), it adds up the normal of
   every new face that has the corner among its three (`0x100138b4`–`0x10013b05`): each face's
   int16s at `+0x14` times `0x100a58e8`, `1.0 / 32767` from its initialiser at `0x10016040`;
3. it makes the sum unit — `Ngi32.dll`'s `g_FastProc` slot 13, a normalise in place
   (`0x10013b16`; the x87 one at `Ngi32.dll:0x100246b0`, one of five the module installs by
   the processor's extensions, `Ngi32.dll:0x100034b5`–`0x10003f9f`) — and packs it by 127 (`0x1009a1ec`)
   back into the corner
   (`0x10013b19`–`0x10013b91`).

The list then goes to the landscape with the faces, its normals as the stream at `+0xc` with
a stride of `0x1c` (`0x1001447b`–`0x10014518`, into `CLadnscape::Patch()`, `0x1001e580`),
which is the stream the cell draw lights by
([How the landscape is lit and fogged](drawing.md#how-the-landscape-is-lit-and-fogged)).

So **a footing corner is lit by the mean direction of the faces that share its record**, each
face counted once whatever its size. Which faces those are is the builder's. It finds a
corner in the list by its place, its UV words and its blend
([below](#how-the-laid-faces-are-linked)), and it writes a face's UV words
**relative to that face's own lowest whole tile**: each corner's world x and y times 0.066,
less the least of the three corners' floors on that axis (`0x1000d346`–`0x1000d44b`, the
CRT's `floor` at `0x1008e260`, whose control word `0x173f` rounds down), packed at 1024
(`0x1000d46d`–`0x1000d4fd`). The texture repeats, so the drawing is the same; but two faces
meeting at a corner share its record only where their lowest tiles are the same one, 15.15
world units a side. Within a tile the light runs smooth across the band and leans between
two sides at a ring's corner; where a face reaches into a lower tile than its neighbour, the
two keep their own normals along the edge they share, and the facets show. The second UV
pair, `+0x18`, the builder never writes: the three corner records are a local array whose
elements nothing initialises (`0x1000d022`–`0x1000d05c`). It holds stack
residue, and splits a place's corners three ways within a tile
(at the end of this section). A piece's corner, in the
ground's UV, is not a footing face's (*derived*). Nothing of the landscape's own meets the test: **0 of the 299450**
vertices of the 33 maps carry a zero normal, the shortest of them 0.987 long (*measured*),
so a neighbour's corner the third pass adds afresh, which packs the landscape's own
(`0x10012b59`), keeps it.

*Measured* against Tut_3's briefing (the recording and moments [above](#a-footing-is-lit),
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

## How the new ground joins the old

### How the laid faces are linked

Status: *read*, and *measured*.

**Both builders fill one array, and the insertion links it after** (*read*
2026-12-15). The piece builder (`0x1000bdb0`) and the basement builder
(`0x1000cd40`) append their faces to one array of 28-byte face records (the
insertion's `[ebp−0x6f4]`), each corner found in one vertex list
(`0x1000d53d`–`0x1000d64d` in the basement builder) or added to its end (`0x10015ba0`): the
same corner is one within **0.01** across the ground — the distance `0x10008170` measures in
x and y, against the float at `0x1009a208` — with the same UV words of both layers
(`0x10016060`, at `+0x10` and `+0x18` of the 28-byte corner) and the same blend (`+0x14`,
`0x1000d613`); its height is not compared. Every edge starts with no neighbour, `0xFFFF`,
and its twin bits in [field 13](file.md#field-13-is-the-winged-edge-link) at 3. Three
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
   edges along the inner ring meet nothing.** So a walk from face to face ends
   there, and a walker comes onto the building's floor by a search
   ([24-motion](../../24-motion/evidence/ground.md#finding-the-ground)).
3. **The faces round the cut** (`0x100125b6`–`0x100134ee`). For each `0x8000 | n`
   the insertion looks *n* up in its list of (old face, new face) pairs, which
   holds every face it took out as (face, −1) (`0x100105ea`–`0x100105f9` inside,
   `0x1001071b`–`0x1001072a` cut).
   - A neighbour that was taken out **fails the insertion**: the routine frees
     its lists and returns 0 (`0x10012840`–`0x100129a4`), and the placement
     turns the building 0.01 rad and tries again
     ([above](#placing-a-building-cuts-the-landscape)).
     Two cut faces whose shared edge lies wholly outside the contour are such a
     pair.
   - A neighbour not yet listed is **copied in** as a new face: its corners
     found or added in the vertex list (`0x10012cd4`), its flags and texture pair
     kept, field 3 zeroed and its normal packed again (`0x1001324a`–`0x100133cd`).
     Its edge back to the piece takes the piece, with the piece's edge as its
     twin (`0x10013075`–`0x10013159`); its other edges keep their own neighbours,
     flagged `0x8000` (`0x1001315e`). *"Replacing face #%d"* logs *n*
     (`0x100133d4`, the only place that prints it), and the pair (*n*, copy) is
     listed (`0x100134c4`).
   - A neighbour already copied has its edge back linked to the piece the same way
     (`0x100134ee`–`0x100135d4`).

So **`0x8000 | n` names the landscape's own slot *n***, and a plain number a new
face; the copy of a neighbour goes back over its own slot. The other new
faces go into free slots past the map's own
([Which squares a building's patch lists](drawing.md#which-squares-a-buildings-patch-lists)),
which does not change what a walk crosses.

*Measured*, with openparkan's insertion (`parkan_sim::insertion`): over **all 167**
buildings the missions place, each mission's in its order, the outer contours take
out **2028** of the level-0 ground faces and lay **5312** pieces and **6228**
footing faces in their place, every remainder closes, and **every link is answered
from the face it leads to**. **8** of the 167 insertions take out pieces an earlier
one laid — the eight whose contour crosses a face an earlier building has cut
([below](#a-building-is-set-down-on-the-mean-of-its-contour)).
(`every_placed_buildings_insertion_lays_its_pieces_and_its_footing_linked_both_ways`.)

## The height a building is set down at

### A building is set down on the mean of its contour

Status: *read*, and *measured*.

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
against 0.024). **Twelve of the 16 are the buildings whose start flag is set**:
the flag makes slot 13 answer 2, and the insertion leaves them at their file
height — the 8 bridges and Campaign 2 Mission 03's four
([04-missions.md](../../04-missions.md#the-start-flag-keeps-a-building-at-its-file-height)).
The other four carry no flag and stand 0.03 to 0.14 off it because (*measured*,
2026-12-15) **the mean is over the landscape as the
buildings placed before it have cut it.** A landscape face an earlier building's outer
contour runs through is not there any more when the next building goes in: that face's
triangles outside the earlier contour lie there instead
([above](#the-pieces-are-triangles-of-a-constrained-delaunay-triangulation)).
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
  ([engine test](../../../engine/crates/parkan-world/tests/install/scene.rs)).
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

## In openparkan

### For an engine

1. Take the building's two `.bas` rings, the first inner and the second outer,
   placed by its matrix.
2. Delete every landscape face inside the outer ring or crossing it, from the
   draw and from every ground and collision query.
3. Fill the ring between the outer contour and the landscape faces that remain
   with new faces on the landscape's heights, and the ring between the outer
   and inner contours with basement faces wearing layer-1 slot 0 and no second
   layer, their UV laid over the world at 0.066 a unit
   ([above](#what-a-basement-face-wears)).
   The outer contour is cut at every landscape edge it crosses and each corner
   dropped onto the landscape; the inner ring holds the building's base, which
   the insertion has set down on that contour's mean
   ([above](#a-building-is-set-down-on-the-mean-of-its-contour)).
   The band is the constrained Delaunay triangulation of the ring between the
   two, the two rings its only constraints; a cut face keeps exactly its part
   outside the outer contour, in its own texture pair
   ([above](#the-pieces-are-triangles-of-a-constrained-delaunay-triangulation)).
   `CheckMaxBasementAngle`
   ([32-builder](../../32-builder/evidence.md#the-test-isplacementvalid)) triangulates
   the rings the same way to measure the slope.
4. Inside the inner ring, the building's level-0 faces are the ground.
5. Link the new faces to each other where two share both ends of an edge within
   0.01 across the ground, a piece's edge that is the whole of its face's to that
   face's neighbour and the neighbour's edge back to the piece; leave the inner
   ring's edges unlinked
   ([above](#how-the-laid-faces-are-linked)). A walk across the
   mesh then goes onto the footing and off it face by face.
6. Give every new corner the sum of the normals of the new faces it is a corner
   of, made unit, a corner being one wherever faces share its place, its UV words
   and its blend — a footing face's UV counted from its own lowest whole tile, so
   that faces in different tiles do not share, and its second pair the stack's, so
   that within a tile only first corners share with first corners and second with
   second, and an apex with nothing; the landscape lights it by that
   ([above](#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner)).
7. Do all of it whenever a building goes in: a building made in play, by a
   builder or the console, is let in by the same insertion as one the mission
   places, and the landscape is drawn cut under it from then on
   ([above](#a-building-made-in-play)).

openparkan's ground does 1 to 5 and 7 (`parkan_sim::insertion`), and its drawing 3, 4, 6 and
7: the drawing cuts the landscape by a mask under every
building's outer contour, the mission's and those made in play as each goes in
(`Terrain::catch_up`). The mask tells the distance to the contour, two texels a unit, and is
blended between them, so the cut runs straight along the contour's sides and is rounded by
less than a texel at its corners. The drawing lays the footing over the cut, and keeps an apron of
its own, buried past the contour, over the mask's edge. That, and the set-down over the landscape uncut, is a
stand-in ([STAND-INS.md](../../../engine/STAND-INS.md#stand-ins)); and so is 6's split by a
corner's place in its triangle, which it does not make: it shares by tile alone.

### What openparkan does

openparkan keeps every placed building at its mission height, which is that mean for
all 154 without the flag, so a placed building stands where the game sets it. Its
drawing does not re-triangulate a cut face ([For an engine](#for-an-engine)), so a
building the console's `bcreate` makes is set down on the mean over the landscape uncut
([15-behaviour](../../15-behaviour/evidence/functions.md#what-the-consoles-create-bcreate-and-death-do)).
Its ground does, since 2026-12-15: every building's insertion, placed or made, lays its
pieces and its footing over the landscape the ones before it left, linked as
[above](#how-the-laid-faces-are-linked). Since 2026-12-17 its drawing
is cut and its footing laid under a building made in play too, as under a placed one
([For an engine](#for-an-engine)).

openparkan's footing shares
a corner among every face of its tile (`basement::band_facets`), a stand-in: which corner takes
which place is the game's edge list's order, which openparkan's triangulation, written from the
description and not the routine, does not keep ([STAND-INS.md](../../../engine/STAND-INS.md#stand-ins)).
The apron, which is the engine's own and buried, keeps its faces'.
