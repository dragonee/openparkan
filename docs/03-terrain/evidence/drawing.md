# Evidence: how the ground is drawn

What [drawing.md](../drawing.md) rests on, under the same headings. Addresses
with no module are `Terrain.dll`'s, or the module's last named in the paragraph.

## The fine texture over the ground

### Who asks for track 1

Status: *read*, and *measured*.

**The landscape does, on every face that is not water.** `CShade`'s cell draw
(`Terrain.dll:0x100438c0`) flushes each batch through a lighting helper
(`0x1002b470`, called at `0x10043a3d` and for layer 2 from `0x1002c132`). When
the device supports render phase 9 — `CShade::ConfigureTextureAndAlphaBlendModes`
keeps that answer at `+0xbd8` (`0x10041274`) — and the batch's face is not
water (its face word 1 bit `0x02`), the helper asks the material manager's
slot 3 for **track 1** of a material (`0x1002b4b6`; which one is
[below](#the-microtexture-is-land2weas)) and makes it the
surface's second stage: track 1's texture as the second texture, its whole
image as the second cell, and phase **9** — `tex0 · tex1 · 2 · diffuse`,
`MODULATE2X`, whose identity is mid-grey
([05-engine.md](../../05-engine.md#the-render-phase-table)). It then returns no
extra pass; on any other device, or on water, it goes on to build one where
it needs to, textured with track 0 (`0x1002b96f`), for the lights it tests
each vertex against.

The helper runs only while the setting `MicroTexturingOn` is on (`CShade
+0xcc0`, the fifth of the 36 settings, default 1, and no `shade.cfg` ships
to change it), the face carries flag `0x400` (all 173827 level-0 faces do, in the
constant `0x600`), and a per-frame camera flag at `+0xbcc` is clear.

### The microtexture is `Land2.wea`'s

Status: *read*, and *measured*.

**The material the helper asks is not the face's own: it is `Land2.wea`'s at the
same index.** The landscape loads `Land1.wea` into its
material manager and then `Land2.wea` into the same manager as a second wear
(`0x100171e1`, then the manager's slot 6 at `0x10017215`, `World3D.dll`'s
wear loader `0x10003b10`, which answers the new wear's index), and keeps that
index for its face records (`Terrain.dll:0x10018ce9`–`0x10018cef`). A material handle
carries a wear in its high word, and the cell draw builds the microtexture's
handle as **the face's material index plus that wear's index shifted 16**
(`0x100445bd`–`0x100445ce`, and `0x100445fe` for the second material), which
is what the helper asks track 1 of (`0x1002b4a3`–`0x1002b4b6`). The second
stage's coordinates are the item's second pair, **stream 18** (`0x10044931`–
`0x10044946`; the landscape puts chunk 5 in the first pair and chunk `0x12`
in the second, `0x100175b4`, `0x10017641`). So a face draws

```
its Land1.wea material's texture, on stream 5      (a turn in 70 to 512 units, by the map)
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

The manager's slot 3, which the helper calls, takes `(handle, track, &out)` and
uses the global clock; slot 5 takes a time as well. One five-argument call goes
through slot 5 (`Terrain.dll:0x100454e6`), in `CShade`'s mesh draw, on a manager
handed to `CShade::StartMeshRender` (`0x100437c0`). An object mesh passes its
track there too — see
[07-objects](../../07-objects/evidence/camouflage.md#who-picks-an-object-meshs-material-track).

### The `*M` twin is the material's second track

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
[07-objects](../../07-objects/evidence/materials.md#the-second-count-is-animation-tracks-not-layers)
— and on all 43 the two tracks hold a single key each, track 0 naming entry 0
and track 1 naming entry 1. A caller asking for track 1 gets one texture,
exactly as a caller asking for track 0 does. Nothing in the record binds them
together.

Their entries differ in **lighting**. An entry is a `D3DMATERIAL7`, and on 38
of the 43 the first carries a **white diffuse over a black ambient** and the
second the reverse — a **black diffuse over a white ambient**, which on its own
would be unlit. The draw ([above](#who-asks-for-track-1)) takes only the twin's
texture, so those colours are not what shows.

They are not bump maps, for all of `Iron_3D.ini`'s `EMBM=1`, and not a mask.
Nor are they simply the 16-bit and 32-bit variants of one texture: a bit-depth copy would not be
pulled towards grey, and would not be pulled hardest exactly where the
original is least grey. They **are** a second texture stage.

## How the landscape is lit and fogged

Status: *read*, and *measured*.

**A landscape cell is a lit item like a mesh batch.** The cell draw files its
item with flags `0x414` (`0x10044627`), and `0x10` is what
`CStridedPrimitive::RenderVB` hands to the game's own shade
([10-sky](../../10-sky/evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).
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

on the values the textures and the frame store. Three things follow:

- **the scene colour is a floor, not an addend.** A slope the lights do not
  reach is the scene colour and no brighter, and a lit one is the light alone;
- **the fog is linear in the squared distance**, so the middle distance keeps
  far more of itself than a fog linear in the distance leaves it;
- of the 24 materials any face wears, 22 carry a white diffuse over a black
  ambient — the other two are the liquids, `WATER` and `ENV_NLAVA` — and none
  a specular colour (*measured*), so the ground's lit colour is the lights'
  own, and a light past 1 whitens it.

A basement corner, whose normal the builder writes as zero, is *read* lit by
the faces that share it, and *seen* lit
([The insertion fills the zero in](building-sites.md#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner)); liquid surfaces are in
[Water reflects](water.md#water-reflects).

### Beside a recording

*Measured* on *The Last Bastion*'s briefing at 43.5 s ("Let's Play - Parkan:
Iron Strategy, Part 4", Qqs8_i9IeUU, 16:12.5), mean colours over the same
areas, the recording converted by the video's own matrix:

| area | recording | engine |
|---|---|---|
| near hill, lit face | (76, 115, 26) | (78, 118, 28) |
| the hill behind it, unlit | (35, 57, 11) | (37, 61, 13) |
| far hill, half fogged | (77, 123, 20) | (79, 126, 21) |

and across the whole picture in an 8 × 10 grid the two agree to within
about ten levels in every cell of the ground: the same dark valleys and the same patches
of moss, because the rock's texture lies across the hill once.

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

## Which of the two is drawn

### Level 1 from three squares off

Status: *read*, and *measured*.

A map has 16 by 16 squares on 28 maps and 8 by 8 on five, each 49.90 to 311.28
units a side ([The file states the
grid](file.md#the-file-states-the-grid-and-the-cell-size-falls-out-of-it)).
The game switches per square by distance, level 1 from three squares off the
eye's, and level 0 all the same while the camera's field
of view is under 0.5 (*read*, [11-effects](../../11-effects/evidence/beams.md#what-hides-a-glow-on-a-summit)).
The engine draws each square at the game's level for it (2026-12-18): a square's level-0 cell is
`cells[x × down + y]` and its level-1 cell that plus the square count, on all
7488 shipped squares, whose cells' boxes are laid column by column; and level 1
wears no pair, liquid or bed that level 0 does not, on any of the 33 maps
(*measured*), so the one set of groups draws either. A square a building's patch
has reached stays at level 0
([below](#which-squares-a-buildings-patch-lists)).

### Drawing both makes the ground flicker

Where the simplifier left a triangle alone the two copies are bit-identical —
**46186** of level 1's faces repeat a level-0 triangle exactly, between a
fifth and two fifths of a map. The other **55869** are the faces the
simplifier *did* change, and they are not identical to anything — they sit a
fraction of a unit from the surface they replace.

That residue is what a viewer sees as flicker. Over gently sloping ground the
two surfaces graze each other and z-fight along thin wandering seams; over
steep ground they part company by up to 70 units and the coarse level breaks
through the fine one as streaks along the ridges. The faces in the thin band
sit on a median slope of 14° to 33°, the ones that separate grossly on 24° to
49° — which is why, with both drawn, the flat basins flicker and the mountains look
noisy rather than doubled.

`LandMesh.lod_faces(0)` returns the fine level and the viewer draws that:
**173827 triangles instead of 275882**, one surface everywhere, and no seams.
Both levels are packed — the coarse one costs only its indices, since its
vertices are a subset of the fine one's — and the **Coarse ground** button
switches between them. A survey camera frames the whole map, so there it is a
toggle and not a distance.

## Round a building

### Which squares a building's patch lists

Status: *read*, and *measured*.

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
own slots as (*n*, copy) ([How the laid faces are linked](building-sites.md#how-the-laid-faces-are-linked)).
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

### How a face is asked of a square

Status: *read*.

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

### The processor runs in single precision there

Status: *read* 2026-12-20.

Each module's C runtime sets it to double precision as the module starts,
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

### What the patches come to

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

openparkan asks the laid faces as the export does, in single floats and in its
order (`terrain::Levels::scaled`, `terrain::meets_unit_box`), and lists the 766.
Every square holding a level-0 face the outer contour meets would be **516**, the
514 and two squares of KM_14 whose faces all lie under a building's inner ring,
which no laid face reaches. A face no corner decides settled exactly instead
gives **761**, where 5 squares change: each is listed by an edge between two of
the map's own corners that passes a corner of the box by about 10⁻⁸ of a side, which the single
floats' products bring to touching it. Had the processor run in double precision,
the centre would be rounded once, not three times: that alone moves **82** of the
squares, and the whole move and scale made in double precision the same 82. The
corners the engine computes itself, where the contour crosses a face's edge, are
its own bits and not the game's; the edges that decide those 5 squares are the
map's own.
