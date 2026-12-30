# Evidence: water

What [water.md](../water.md) rests on, under the same headings. An address with
no module is `Terrain.dll`'s, unless the sentences just before it are about
another module's.

## Water reflects

Status: *read*, and *measured*.

A lake is not drawn with its own texture, and not with a fixed environment
map or the dome's colours. **It is the scene drawn a second time, through a camera
standing at the eye mirrored in the water plane** (`Terrain.dll`). There are
two ways of doing that, and the shipped `Iron_3D.ini` picks the second; the
machines both recording series were made on ran the first
([below](#what-the-recording-shows)):

- **`REFLECTION`**: the mirrored scene is drawn into the frame, and the
  scene's camera leaves the water faces out, so the lake is a hole in the
  ground the mirrored frame shows through. The mirrored camera draws them
  itself, in a pass of their own, wherever its eye stands: **a tenth of the
  liquid over nine tenths of what it mirrors**, and the liquid's microtexture
  doubled into that ([below](#what-the-mirror-draws)).
- **`REFLECTION_SHIFTED`**: the mirrored scene is drawn into a small texture,
  the liquid's own faces in it at a tenth of themselves, and each water face
  draws that texture through an environment-mapped bump map, tinted by its
  lit colour.

### The settings

Status: *read*.

`Terrain.dll`'s 36 render settings are named by `0x1005eb10`, each through
`0x1005f390` (a name, a type — 0 float, 1 int, 2 bool — and a group), and
kept at `0x100a6cac` + 4 × index. The defaults are set at `0x1005fa80`, and
no `shade.cfg` ships to change them ([10-sky](../../10-sky/evidence/colour-and-fog.md#the-render-settings)).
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
as 25 (besides `World3D.dll`'s `0x6d`, [02-texm.md](../../02-texm.md)), `EMBM` as
30. **The install's ini says `REFLECTIONS=1` and `EMBM=1`, so the game runs
the `REFLECTION_SHIFTED` way** (*measured*). `CShade` copies settings 26 and
30 when it is built (`+0x1668`, `+0x166c`; `0x10046da5`).

### Which mode a machine runs

Status: *read*.

**Which mode a machine runs is its `Iron_3D.ini`'s, and nothing else's.**
`CShade` copies settings 26 and 30 as they stand (`0x10046d94`–`0x10046dbc`),
with no test of the device between, and `iron3d.dll` sends `REFLECTIONS` and
`EMBM` as the file has them (`0x10061736`, `0x10061795`). Compiled, setting
30 is 0, which is `REFLECTION`. **A file with no `EMBM` line sends 0 too**
(*read*): each key is read by `GetPrivateProfileStringA` with the default
string `"error"` (`iron3d.dll:0x10005513`–`0x1000551a`, the reader called at
`0x10061402` for `EMBM`; the subtitles' key is read the same way,
[21-briefing](../../21-briefing/evidence.md#when-it-runs)) and turned into a number
by the runtime's `atol` (`0x1006140a`, through `0x100b47bb` to `0x100b4730`),
which finds no digit in it. So a machine whose ini names `REFLECTIONS=1` and
not `EMBM` runs `REFLECTION`, and one that names neither runs no reflection.

## The mirrored eye

### The reflection camera

Status: *read*.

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

### The drawing camera's mode word

**The mode word, `CShade +0xbcc`, is the drawing camera's own mode** (*read*):
0 while the scene's camera draws, and 1 or 2 while the reflection camera does,
which is what `CSun`'s draw and the sky's fourth draw ask of it
([10-sky](../../10-sky/evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).
As a draw begins the shade takes what slot 24 of its camera answers
(`0x10045f53`–`0x10045f65`): the buffering camera's `+0x280` (`0x10083010`). The
setter of that is slot 23 of the same vtable, `0x1009c3b0` (`0x10082fd0`, the
entry at `0x1009c40c`), and it is called at `0x10085365`, in slot 14 of the
vtable `CCamera` installs at its `+4` (`0x100852e0`; the vtable `0x1009c5c4`,
the entry at `0x1009c5fc`). The routine's `this` is four past the object, so what
it reads as `+0x198` and `+0x19c` are the object's `+0x19c` and `+0x1a0`: the
buffering camera's interface `0x12`, which the constructor asks for there
(`0x10083aca`–`0x10083aed`) and which is the start of that object
(`0x100818e8`–`0x10081911`, `0x10081587`), and the camera's mode
(`0x10083aa6`). Under a second argument that is not 0 it hands the one to slot
23 of the other (`0x1008533e`–`0x10085365`).

**Who calls slot 14** (*read*). For the reflection camera, the landscape's own
slot 14 (`0x1001fcd0`, the entry at `0x1009a4a0` of the vtable at its `+4`),
which builds the camera by its name (`0x1001fe75`, `0x1001fec9`), keeps it at
`0x100a6004` and calls its slot 14 with the argument it was called with itself
(`0x1001ff0e`), then sets its flag word to 1 (`0x1001fff7`). The landscape's,
like a scene camera's, is called by `World3D.dll` for every object it makes:
`CreateObject` calls it with 0 once the object is loaded
(`World3D.dll:0x10007d1a`), and with the word `SetGameTime` keeps
(`World3D.dll:0x10032a38`) before it returns (`World3D.dll:0x10007e6e`). Slot 14
also zeroes the camera's flag word (`Terrain.dll:0x1008542e`), and each
reflection draw then hands the mirror's camera the scene camera's whole word
(`0x10083f0e`–`0x10083f20`).

### When it draws

Status: *read*.

`CCamera::Render` (`0x100844c0`), for a camera of mode 0, runs:

1. with `UseReflections` and `UseEMBMReflections` both on: **the reflection
   draw**, then a clear of the device's depth buffer (render slot 10, `Clear`
   with `D3DCLEAR_ZBUFFER` and z 1, `Ngi32.dll:0x10007ca0`);
2. the world's `0x800` pass, and the end of that render;
3. with `UseReflections` on alone: the reflection draw, and the depth clear;
4. the world, and the `0x1000` pass.

The reflection camera itself hands the world the pass flags `0x120`
(`0x10084762`) and never reflects. What those flags, and the camera's own object
mask, leave out of the mirror is [below](#what-the-mirror-draws).

**The reflection draw** (`0x10083e20`) does nothing when the map has no
water — `ITerrain` slot 11 answers −1 (`0x10083e7d`) — or when no water face
was met in the frame before: the cell draw sets `CShade +0x1671` when it
meets one (`0x10044488`), the end of each frame moves it to `+0x1670`
(`0x10046b40`), and the draw asks for that (shade slot 25, `0x10042910`).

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

**What "met" is** (*read* 2026-12-18). The byte is set only by a camera of mode 0, the scene's,
with `UseReflections` on (`0x1004445e`–`0x10044483`): the mirror's own draw of the liquid never
sets it. It is set for a face of the water bit, `0x20000` of the face record's first dword
(`0x10043bed`–`0x10043bf9`), that the cell draw reaches: a cell the landscape's walk finds seen
(`0x1001c1d6`), and the walk hands the cell draw the faces of its square's cell at the level it
chose (`0x1001c2a8`–`0x1001c35f`), the bed faces passed over first (`0x10043c43`), and an eye
under the liquid passing over the water's as well (`0x10043c5a`). And a cell not wholly inside
the six planes — any corner of its box outside one of them, or the eye's own cell, which is not
asked (`0x1001c0c0`–`0x1001c19f`) — has the shade's clip byte `+0xca8` set
(`0x1001c2e8`–`0x1001c315`, slot 15), under which each face is put to `g_FastProc +0x60` first
and passed over where its three corners all lie outside one plane (`0x100441c2`–`0x10044230`;
the routine, `Ngi32.dll:0x10018c50`). The planes are those of group 0's layer 0, as the walk's
(`0x10045fac`–`0x10046005`, the shade's `+0x770`, whose `+0x1f0` is its `+0x960`). So the mirror
is drawn in a frame after one whose scene drew some of a liquid's surface in its view, and the
frame's end clears the byte for the next (`0x10046b6d`); a mission's first frame has none
(`0x100421f5`). *Measured*: on all 11 maps with water a square's level-0 and level-1 cells hold
a liquid face alike, 2240 squares of 2240, so the level does not matter to it; and on Mission
01, from 3 m over the ground on a 100-unit lattice, 291 places that are not over the water,
looking each of 8 ways with the hero's field on a 4:3 view, **1106 of the 2328 views meet no
liquid** and draw no mirror after them. openparkan draws its mirror so
(`parkan_world::fx::Sight::meets_liquid`); the water's surface in a frame with no mirror shows
the texture as the last mirror left it, as the game's `REFLECTION_SHIFTED` surface reads it
whatever the mirror did (`0x10043af4`–`0x10043b39`).

### The water box

Status: *read*, and *measured*.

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

## The surface of a lake

### How a water face draws

Status: *read*.

`CShade`'s cell draw (`0x100438c0`), for a camera above the water:

- **a liquid-bed face** (field 0 `0x2000`) **is not drawn** (`0x10043c43`,
  `0x10043c9f`), whatever the settings;
- **a water face**, with `UseReflections` on, marks the frame ([above](#when-it-draws)), and:
  - under `REFLECTION` **is not drawn** by the scene's camera (`0x1004449b`);
  - under `REFLECTION_SHIFTED` its batch draws as a surface of its own
    (`0x1002ca80`, called at `0x10043b39` and `0x100443cb`): the batch's
    vertices and colours, with two new UV sets, two textures and render
    phase 10.
- With `UseReflections` off a water face draws its material like the ground.

#### A water face's test, branch by branch

The test is at `0x1004445b`–`0x1004454b`. A water face is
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
([10-sky](../../10-sky/evidence/dome.md#a-pass-carries-its-own-near-plane-far-plane-and-depth-range)). Under `REFLECTION_SHIFTED` the flush hands
a water batch to `0x1002ca80` only while the mode word is 0 (`0x10043af4`–
`0x10043b39`, and the three flushes like it at `0x100440f6`, `0x1004438f` and
`0x10044dcf`); with the word set it is an ordinary surface. And **a water face
takes the microtexture's flag whatever the mode word says** — the test that
drops it under a camera of another mode asks first that the face is not water
(`0x1004455e`–`0x100445a4`) — so a liquid that is drawn as itself carries its
`*M` twin's texture into the builder. *Measured*: all 2624 `ENV_NLAVA` faces carry
`0x608`, the `0x400` among it, and their twin on all four maps is
`ENV_NLAVA_M`, `LAV07.0`.

So layer 12 is reached only by a camera whose mode word is not 0, under `REFLECTION`: a liquid
drawn as its own material, in a pass of its own kind, in a frame the mirrored scene is drawn
into — and the reflection camera is such a camera: its mode, 1, is handed to its buffering
camera, which is where the word comes from ([above](#the-drawing-cameras-mode-word)). So under
`REFLECTION` the mirrored camera draws the liquid and the scene's camera leaves it out. **That
is the one path read here on which a liquid's own texture and its reflection share a frame**,
and how they share it is the item's blend, below.

#### What the mirror's camera does to a liquid's item

This is at `0x10044781`–`0x100447e6`. The cell draw copies the face's material into its item and sets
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
mode 2 ([10-sky](../../10-sky/evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)),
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
([A liquid's microtexture](#a-liquids-microtexture)).

#### What the reflection camera draws of the landscape

The cell draw's tests for a camera of another mode are at `0x10043bff`–`0x10043d11`.
The bed and under-water tests above are the scene camera's:
they run only while the mode word is 0 (`0x10043c12`). A camera of another
mode is asked less. With the under-water flag `+0xbb0` clear it passes over
the beds and draws every other face, **the water's among them**
(`0x10043cea`–`0x10043cff`) — as an ordinary surface, the flush having the
`REFLECTION_SHIFTED` one only for the scene's camera; with the flag set it
would draw the beds and nothing else (`0x10043d01`–`0x10043d11`). **For the
mirror's camera the flag is never set**: the shade works it out as each
camera's draw begins, and only while the mode word is 0 — with the word set
it stores 0 and asks nothing (`0x10046658`–`0x1004666e`;
[below](#under-the-water-it-turns-round)). So the mirror's
camera draws every face but the beds, the liquid's own among them, **wherever
the eye stands**; what that does to the picture is [below](#what-the-mirror-draws).

### The surface under `REFLECTION_SHIFTED`

The surface is built at `0x1002ca80`. For a vertex at
(*x*, *y*) and the box from (*x*₀, *y*₀) to (*x*₁, *y*₁):

| | |
|---|---|
| texture 0 | a 32 × 32 bump map `CShade` makes (`0x100425cd`, `0x100491e0`) |
| texture 1 | the reflection |
| UV set 1 | u = 1 − (*y* − *y*₀)/(*y*₁ − *y*₀), v = 1 − (*x* − *x*₀)/(*x*₁ − *x*₀) |
| UV set 0 | `EMBMBumpTile` × set 1 + *t* on both, *t* = (clock ms mod `EMBMBumpMove`) ÷ `EMBMBumpMove`: the bump map repeats 100 times across the box and drifts one tile along its diagonal every 10 s |
| bump matrix | 00 `EMBMCoeff00`, 01 and 10 zero, 11 `EMBMCoeff11`; luminance scale 1, offset 0 (`0x1002cd1e`–`0x1002cd66`, [below](#how-far-the-bump-displaces)) |
| phase | 10 (`0x1002cdc3`) |

**Phase 10** is `Ngi32.dll`'s record 16 (table at `0x10036a30`): stage 0 is
`BUMPENVMAP` of texture 0, stage 1 is texture 1 × diffuse, and the alpha is
the diffuse's; both stages filter by point, and the record turns on the alpha
test (`GREATEREQUAL`). So the water shows **the reflection, displaced by the
bump map, times the face's lit colour** — `WATER_M`'s is `(99, 212, 255)`,
`WATER`'s `(77, 106, 255)` — and neither water texture is drawn at all.

### Under the water it turns round

Status: *read*.

The frame's flag `+0xbb0` (`0x100466d5`)
is set when `IWorld` slot 8's vertical search for class-2 faces — the liquid
surface Control.dll asks for too ([24-motion.md](../../24-motion)) — finds one at
the camera's position (`+0xb98`, column 3 of the camera's matrix) not below
the camera. Then, with `UseReflections` on, only bed faces that are not water
draw; with it off, beds and water. **The search runs only for a camera whose
mode word is 0**: under any other the shade stores 0 and asks nothing
(`0x10046658`–`0x1004666e`), so the mirror's camera, under the water by
construction, never sets the flag.

## Ripples

### The bump map

Status: *read*.

`CShade` fills it at `0x100491e0`: the texel in column *i* and row *j* holds
du = round(`EMBMMaxVal` × cos 4π(*i*/32 + *j*/32 − 1)) and dv the same with
sin, as two signed bytes (cos `0x1008e160`, sin `0x1008e820`; π is taken as
3.14159) — a wave of constant length 64 turning along the diagonal, two
turns across a tile.

### How far the bump displaces

Status: *read*.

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
([02-texm.md](../../02-texm.md#the-two-bump-map-formats) names both formats). The fill puts
du, the cosine, in the low byte and dv, the sine, in the high
(`0x10049341`, `0x1004934d`). So the lookup into the reflection moves by
0.01 × du along u and 0.01 × dv along v, with du and dv the bytes as the
device reads a signed byte, and **at most 0.01 × 64 of whatever 1 is to the
device**: 0.005 of the box at 127 or 128 for 1, which is 5.5 units across
Tut_1's 1095 and 1.3 texels of the 256 reflection.

### A liquid's microtexture

Status: *read*, and *measured*.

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
- a copy of the item in two parts. `0x1002be70` copies its frame, its material
  and phase block, its `+0xf0` block from `+0xf4` to `+0x11f` (the alpha mode at
  `+0x100` among it), its lights, its flags and its two depth bytes; then the 24
  dwords at `+0x130` are copied over (`0x1002b8a0`–`0x1002b8b7`), the pointers and
  strides of the item's vertex streams: positions at `+0x130`, normals at
  `+0x138`, the two coordinate pairs at `+0x150` and `+0x158`, the alpha at
  `+0x188`, as the cell draw fills them (`0x100448e1`, `0x10044931`,
  `0x100449e5`). Its vertices are its own, one for each corner of each triangle it
  takes, on stream 18's coordinates by the UV unit (`0x1002bcd7`–`0x1002bd07`),
  with the corner's alpha beside them where the alpha mode reads one, and the
  streams are pointed at those once the last triangle is in (`0x1002be58`). The
  ground's passes are given a distance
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
  which is **mode 5, `DESTCOLOR`/`SRCCOLOR`**, against the ground's index 1, mode 4;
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

The range of 260 and a hold at 0.3 belong to the ground's passes on a device
without phase 9: the range above, and the fade the shade makes for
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
`LAV07.0`'s cells plain in it — the (155, 1, 0) worked out [below](#the-lavas-colour-as-read) from the
textures' means — and Mission 01's lake at briefing time 91 s at (26, 45, 98)
and (20, 45, 110).

## Opaque, and drawn from both sides

### The ground draws opaque

Status: *read*, and *measured*.

A model's batch takes its blend mode from its material's flags byte, through
`CShade`'s five-entry translate table at `+0xbfc`
([07-objects](../../07-objects/evidence/materials.md#how-a-material-draws-is-in-the-archive-directory)).
**The ground does not.** Fifteen instructions in `Terrain.dll` name that table
(sixteen byte matches, one of them a coincidence inside an unrelated
immediate), and they sort into four groups: five are
`InitAlphaBlendModeTranslateTable` filling it (`0x10046a3c` to `0x10046b25`);
seven read it at a **constant** index, all inside one `CShade` init
(`0x100411f2` to `0x10041347`); one is an accessor at `0x10042832`, slot 3 of
the vtable at `0x1009b17c` (`0x10042820`), which the sky calls for its two material blocks
without a slot, at index 1 (`0x100785a2`–`0x100785b5`) and at index 0
(`0x100785f5`–`0x10078605`) — the sky's own
([10-sky](../../10-sky/evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)), and
not the ground's; and **two** read it at a material's own blend field — `0x10028907`
and `0x1004565f`, the two mesh draws, the only ones whose SIB scale is 4 on a
register the caller filled. None of the four groups is the ground. What the
ground's surfaces take instead is one of the fields that init fills:

| field | filled from | mode | who takes it |
|---|---|---|---|
| `+0xbf4` | index 0, or index 3 where the device has no render phase 3 (`0x100411e4`, `0x1004121f`) | 0 (`ONE`/`ZERO`) or 3 (`ZERO`/`SRCCOLOR`) | **the ground surface** (`0x1002c226`→`0x1002c235`, `0x1002c298`→`0x1002c2a7`) |
| `+0xbe0`, `+0xbf0`, `+0xbf8` | index 1 (`0x10041305`, `0x10041326`, `0x10041347`) | 4 (`SRCALPHA`/`INVSRCALPHA`) | the two surfaces built over a ground one (`0x1002b505`, `0x1002c0da`→`0x1002c0e9`) |
| `+0xbe8` | index 1 (`0x10041292`–`0x100412ad`) | 4 | the ground's microtexture as an item of its own, on a device without render phase 9 (`0x1002b9c0`→`0x1002b9fb`, `ZENABLE` 1 and `ZWRITEENABLE` 0) |
| `+0x1930` | index **4** (`0x100412b3`–`0x100412ce`) | **5** (`DESTCOLOR`/`SRCCOLOR`) | a liquid's microtexture, the same item (`0x1002b9e0`→`0x1002b9fb`; [above](#a-liquids-microtexture)) |

`InitAlphaBlendModeTranslateTable` fills the table with mode ids `0, 4, 2, 3,
5`, so index 0 is **mode 0: `ONE`/`ZERO`, no blend and no alpha test**. The
draw item keeps the mode at `+0xcc`, which its render hands to the device
(`0x100302d0`) before the two depth bytes.

The water is the same answer written a second way: the
`REFLECTION_SHIFTED` surface sets its own blend mode, and sets it to **0**,
literally, at `0x1002cdd0` — three instructions after the phase 10 at
`0x1002cdc3`. So in the scene's frame a lake is opaque whether or not
reflections are on — the mirror's camera is the one that blends a liquid, over
what it mirrors ([above](#how-a-water-face-draws)) — and what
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

### Nothing is culled

Status: *read*.

The device's cull mode is render state 22, and the install sets it in four
places, all in `Ngi32.dll`. The render's three draws set it from their flags
argument — **`NONE` (1) where the flags carry 4, `CW` (2) where they do not** —
before they draw: slot 18 (`0x10007470`, the set at `0x1000748f`–`0x100074aa`),
slot 8 (`0x100075e0`, `0x1000764f`–`0x1000766b`) and slot 27 (`0x10007740`,
`0x10007793`–`0x100077ae`); the text draw sets `NONE` (`0x10007b66`,
[12-rsli](../../12-rsli/)). Each keeps the value at the render's `+0x174`, the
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
  [07-objects](../../07-objects/evidence/materials.md#how-a-material-reaches-the-device)),
  the sky's draws `0xc`, 4 and `0x14`
  ([10-sky](../../10-sky/evidence/dome.md#how-the-sky-is-queued)), an effect's sprite 4 (`0x100282a3`).

**The ground and all that stands on it are drawn from both sides, in the scene
and in the mirror alike**, and nothing sets a cull mode for the mirror because
there is none to change. The one item found without the 4 is a robot's shadow
(`0x100544b4`, `0x10`), which the mirror does not draw
([below](#what-the-mirror-draws)). The mirror's frame is a
mirror all the same — its handedness is the scene camera's turned round — so a
face on the shore that the scene sees from above winds the same way to the
mirror, which sees its underside; with nothing culled, the depth test alone
decides what either shows.

## What the mirror draws

Status: *read*, and *measured*.

### The pass flags

The mirror's camera hands the world `0x120` where a scene
camera hands 0 (`0x10084755`–`0x1008477e`), and the landscape's draw hands its
own flags to every object of its map as they are, or with 1 for one it holds
unseen (`0x1001c89d`–`0x1001c900`,
[11-effects](../../11-effects/evidence/sprites.md#who-passes-the-draws-pass-argument)). Two
draws in the install read either bit:

| bit | where | what it leaves out of the mirror |
|---|---|---|
| `0x20` | the mesh's draw (`AniMesh.dll:0x10014d2d`) | the mesh's second pass, through its `+0x3c`: slots 3, 4 and 5 of the shade's interface at its `+4` (vtable `0x1009b15c`, installed at `Terrain.dll:0x10041fa0`), whose 3 and 5 are `CShade::BeginDraw` and `CShade::EndDraw` (`0x10051590`, `0x10052630`, named by their panics) — **the robot's shadow** ([07-objects](../../07-objects/evidence/shadows.md#a-robot-casts-a-shadow-on-the-ground-under-it)) |
| `0x100` | `CBuilding::Render` (`Terrain.dll:0x100599df`) | the `0x200` a building gives a camera standing in one of its rooms, which holds back the weather's pass ([10-sky](../../10-sky/evidence/weather.md#the-weather)); the mirror runs none |
| `0x100` | the same (`0x10059abb`) | the queue of cells the drawn portals name: through a doorway the mirror shows nothing of a building's inside ([24-motion](../../24-motion/evidence/rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)) |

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

### The camera's object mask

What leaves the most out is not the flags. A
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
[32-builder](../../32-builder/evidence.md#what-the-buildings-controller-does-with-the-codes)).
So **the install's mirror holds no robot and no round, and none of their
sprites**: the landscape, buildings, trees and stones, each with its own
sprites. The landscape's own effect manager is drawn with no class asked
(`0x1001c921`–`0x1001c93e`), and the atmosphere's in the `0x800` pass
(`0x10070cd5`–`0x10070cec`), which the mirror runs.

### The sky, the ground and the liquid in the mirror

**The sky.** The mirror runs the sky's `0x800` pass
([10-sky](../../10-sky/evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)): the
quad, the layers at the camera and the clouds, and no body, no flare and no weather. That is
`REFLECTION_SHIFTED`'s; `REFLECTION`'s passes over the quad and draws the bodies, the sun
and the moon among them, and neither flare nor weather
([10-sky](../../10-sky/evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).

**The ground**, as [above](#how-a-water-face-draws): every face but the
beds, from both sides, clipped below *h* − 0.5, and the liquid's own faces
among them wherever the eye stands, **a tenth of themselves over what they
mirror** (`0x100447d9`, `0x100447e6`).

**So the mirror holds what a liquid mirrors, under a tenth of the liquid.** Under
`REFLECTION_SHIFTED` a texel of the water box where a liquid's face lies holds nine tenths of
the mirrored scene and a tenth of the liquid's lit face, and the scene's water draws that back
times its lit colour. The see-through batches and every sprite the mirror files come after the
liquid's layer and are hidden by its depth: from the mirrored eye the liquid's plane is nearer
than all it mirrors. A sprite whose depth test is off would not be — bit 8, while its effect's
tested point is in view of the drawing camera
([11-effects](../../11-effects/evidence/sprites.md#bit-8-and-the-tested-point)) — and the
mirror's camera has one in view wherever its line meets the water plane off the water, so such a
sprite shows by the shore ([below](#which-sprites-show-over-the-liquid)). Under `REFLECTION` the
mirror is drawn into the frame and the scene leaves the liquid a hole, which shows nine tenths
of the mirrored scene, sprites and all — their layer 6 comes before the liquid's 12 — and a
tenth of the liquid, and over that the liquid's microtexture doubled ([A liquid's
microtexture](#a-liquids-microtexture)). That a liquid shows a mirrored image is what both
recordings show ([below](#what-the-recording-shows)).

### A sprite's level in the mirror

Status: *read*.

The landscape's, the
atmosphere's, a building's and a tree's effect managers are drawn by the
mirror's camera as above, and each instance's draw asks the shade for its
level with the camera it was handed
([11-effects](../../11-effects/evidence/particles.md#an-instances-level)). Under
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

### The engine's mirror, measured

Status: *measured*.

The engine drawing `REFLECTION_SHIFTED` at 960 × 720, mean colours over fixed
boxes: with the sky's gradient alone in the mirror, with the nebula and the
clouds as well, as read, and then with the liquid at a tenth:

| | the gradient alone | all the sky's layers | and the liquid |
|---|---|---|---|
| C03 M01 at briefing time 38 s, the lava left of the bridge | (150, 18, 21) | (117, 5, 10) | (115, 5, 10) |
| the same, right of it | (136, 11, 16) | (124, 6, 11) | (122, 5, 11) |
| Mission 01 at briefing time 91 s, the lake before the island | (36, 38, 78) | (36, 38, 75) | (35, 36, 74) |
| the same, to its right | (33, 37, 59) | (33, 36, 56) | (31, 35, 58) |

The sky's layers darken C03 M01's mirrored sky, and the liquid's tenth moves
the picture by a level or two. The recording's lava is (208, 7, 4), further off for it: under
`REFLECTION_SHIFTED` it can be little redder than 0.65
of the mirror, the lit colour's red at that moment. What the same mirror gives under `REFLECTION` is *derived*
[below](#the-lavas-colour-as-read).

## Lamps near water

### A sprite that goes without the depth test

Status: *read*, and *measured*.

**The answer is the instance's, for a tick, and the first camera to draw it gives it.** An
instance's draw (`Effect.dll:0x10007d10`) goes on to its test only for an instance inside the
six planes of the camera whose draw the shade last began (`0x10007e0a`–`0x10007e5c`, the shade's
`+0x57c`, filled at each start, `Terrain.dll:0x1004648b`) and drawn at a level under 8
(`0x10007e6d`–`0x10007e7b`). It casts its ray from the eye its manager keeps at `+0xac` — taken
from the camera the manager's draw was handed, once, under the manager's flag 4
(`0x10004099`–`0x100040f0`), and let go with the instances' drawn bytes by `0x10004d50`, which
the mesh's interface `0x18` slot 13 (`AniMesh.dll:0x10015290`) and the landscape's
(`Terrain.dll:0x1001efd0`) call. It keeps the answer on the instance, `+0xa0` bit 3, which
nothing else but the instance's making writes (`0x10007f8c`–`0x10007f92`), and asks again only
once the manager's clock has passed the instance's next time (`0x10007ea1`–`0x10007eaf`), which
the test sets to *now*
([11-effects](../../11-effects/evidence/sprites.md#how-often-the-point-is-tested-and-what-the-ray-meets)).
So the camera that first draws an instance after each manager tick answers for every draw of it
in that tick. Under `REFLECTION_SHIFTED` the reflection draw is a frame's first ([When it
draws](#when-it-draws)), so for an instance in a manager the mirror draws, inside its frustum
and big enough at its level, **the mirrored eye answers, for the mirror and for the scene
alike** (*derived*, and *seen* 2026-12-20): a beacon whose point the mirrored eye cannot see
draws nothing in the scene either. The Let's Play's *The Arrival* shows it, at 4K: a green sign
light on a bridge's pylon goes dark for 2.4 s with its pylon's top in plain view, as the
mirrored eye's line to it is cut ([below](#seen-in-a-recording)).

### What the scene's draw keeps

Status: *read* 2026-12-18.

**What lets the scene draw after the mirror.** A mesh draws once until it is let go: its draw returns at once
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
([When it draws](#when-it-draws)), every class with it. What the mirror's answer does has two limits:

- **A sprite with bit 8** that the mirrored eye has hidden is drawn in the scene **with the depth
  test**, like any other sprite, so it is drawn wherever nothing stands in front of it; under
  `REFLECTION_SHIFTED` it is hidden in the mirror by the liquid's depth. It is not lost from both.
  A beacon, flag `0x400`, draws nothing while hidden, and so **is** lost from both
  ([11-effects](../../11-effects/evidence/sprites.md#bit-8-and-the-tested-point)).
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
([11-effects](../../11-effects/evidence/running.md#who-hands-a-manager-its-time)), a building as an
agent does: `CBuilding`'s slot 13 hands every interface-6 message on to its agent
(`Terrain.dll:0x10057b30`–`0x10057b55`). And between the reflection draw and the world's draw
`CCamera::Render` runs the depth clear, the `0x800` pass and `sendEndOfRender`
(`0x100845aa`–`0x1008474f`), and no takt. So the scene's draw of an instance the mirror asked
finds the clock where the mirror found it, and the instance's next time at that same clock, and asks nothing.

So under the install's `REFLECTION_SHIFTED` a lamp on a building, a bridge's `f_signlight_g`
among them, whose reflection falls on the water is not drawn in the scene while the frame mirrors
(*derived*, from the read). Under `REFLECTION`, which the Let's Play ran and
where the same goes for every class, it is *seen* ([below](#seen-in-a-recording)).

### How often the mirror changes an answer

Status: *measured* 2026-12-20, with the lamps open.

The mirror asks only what it draws, and its 256 pixels over the scene's field are a quarter of a
1024-pixel screen's, a building's lamp being cut under 10 pixels
([11-effects](../../11-effects/evidence/particles.md#an-instances-level)). Open, 1.5 s into the
mission, a sign light's sphere is **15.89 m**, drawn in the mirror's 256 pixels within 313 m of
the mirrored eye, and a small light's (`f_smalllight_r`) 7.94 m, within 156. At 83 ms, before
the ball and the glow open, the spheres are those of the lamps' rims alone, 1.74 m and 0.87 m,
drawn within 34 m and 17
([11-effects](../../11-effects/evidence/sprites.md#a-lamp-burns-by-night)). The mirrored eye
stands as far under the water as the eye over it. Over 2501 eyes 3 m above the lake, the ground
or the deck about Mission 01's two bridges (x 740 to 840, y 560 to 800, every 2.5 and 4 m), the
mirror changes **8532** of the beacons' answers, every one of the ten lamps': each of the four
green sign lights at 24.8 m is lost from 1086 to 1203 of the eyes and gained at 41 to 63, the
two small lights lost from 834 and 910, and each of the four red sign lights at 6.3 m gained at
435 to 507, hidden from the eye by the deck or the ground and seen from below, and lost from 13
to 38. The control is the same sweep 83 ms in, which gives **560**, all the four red sign
lights' on the pylons: **27** lost, the mirrored eye's line meeting the sheet, and **533**
gained. No unit's lamp changes: the radar lights' and blinkers' have no sphere at either moment.
openparkan asks the mirror's eye for every instance the mirror draws: a manager of the
landscape, the atmosphere, a building, a tree or a stone, its owner in the mirror's planes, the
instance's sphere inside them and short of its far plane of 700, and drawn at a level under 8 in
its 256 pixels (`parkan_world::play::Play::sprites_after_mirror`); and, as the game, only in a
frame after one whose scene met a liquid's face ([When it draws](#when-it-draws)): in the others
every lamp is asked from the scene's eye.

### Seen in a recording

Status: *measured* and *seen*, 2026-12-20.

*The Arrival*'s briefing ("Let's Play - Parkan:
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
machine ran `REFLECTION` ([below](#what-the-recording-shows)), whose mirror is the
screen's size and asks both. So **the scene keeps the mirror's answer** (*seen*): two beacons the
scene's eye sees and the mirrored eye does not are unlit in the scene while, in the same frames,
two beacons both eyes see burn; and the ground, not the sheet, cut the first one's line, as the
read lets anything the effect's test strikes
([11-effects](../../11-effects/evidence/sprites.md#how-often-the-point-is-tested-and-what-the-ray-meets)).
A line the sheet itself cuts, a lamp whose reflection falls on the liquid, is not met in a
recorded frame: from the fitted eyes every lamp's line crosses the plane over land, and of five
briefings over a liquid that the Let's Play plays (C01 M02 to M04, C03 M01 and M04), swept every
0.25 s along the engine's own flythrough, the only lamps whose lines meet a sheet alone are
*The Silver Eye*'s (C03 M01, Part 5), 550 to 670 m off, where in the frame looked at (80.5 s)
the red fog leaves the towers barely outlined and the falling dust is a lamp's colour, *not
measured*; that the sheet stops the effect's ray from below is read and measured on its own
([below](#from-under-the-ground-the-ground-is-passed-and-the-water-is-not)).
openparkan does the same: under the install's `REFLECTION_SHIFTED` it asks what
its 256-pixel mirror draws from the mirrored eye, as read
(`scene::tests::the_arrivals_bridge_lamps_go_dark_as_the_mirrored_eye_answers`).

**Training mission 1's recording does not tell the two eyes apart.** Under `REFLECTION`, which
both series ran, the mirror is drawn at the screen's size, so its levels are the scene's and
every lamp whose reflection is in view is asked from the mirrored eye. Training mission 1's
opening shot (the briefing at 0 to 8.8 s, the recording a second behind, its lamps lit until
47.6 s) looks over the lake from (768, 164.5, 118.9): the two `f_smalllight_r` on the bridges'
middle, 528 and 531 m off, are in view of that eye and hidden from the mirrored one, whose lines
cross the water plane over land, at (775, 621) and (801, 623), and meet a face before the lamps.
openparkan, asking from the eye, drew both, +17 and +18 in red over their 5 × 5 pixels; the
recording shows +0 to +2. Its control is the first bridge's two green sign lights, which both
eyes see: +40 to +66 in green in the recording, +86 and +197 in openparkan. But the same frame
of openparkan's coded by `x264` at a CRF of 28 loses the red lights as well, +1 and +2, where 18
and 23 keep +10, and the recording runs at 1.25 Mbit/s: its coding is enough to explain them
away. The second bridge's two green lights, which only the eye sees, are past the fog in both.
The seven `.mkv` recordings, the four training missions and the three *Tricky Tellus* ones, are
all 960 × 720 at 30 frames a second and run at 0.67 to 1.58 Mbit/s (`ffprobe`); the fastest,
*Tricky Tellus* mission 2 on map 11, which has water, is a quarter above training mission 1's
1.25. The Let's Play's twelve `.webm` recordings, Parts 1 to 10, 4.5 and 6.5, are **3840 × 2160
at 60 frames a second, 11.2 to 15.1 Mbit/s**, tagged BT.709 (`ffprobe`), each frame's 2880 ×
2160 on the right the game's 4:3 picture at 1.5 times the 1920 × 1440 it ran at, and one of
them, *The Arrival*'s, tells them apart, as above.

### From under the ground the ground is passed, and the water is not

Status: *read*, and *measured*.

The landscape's
segment test (`GetFirstIntersectedFace`, `0x100205c0`, its cell test `0x1001dbe0`) runs the one-sided
plane test of [26-damage](../../26-damage/evidence/hits.md#the-triangle-test-exactly) on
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

### Which sprites show over the liquid

Status: *read*, *derived* and *measured*.

**Where a sprite lands.** The mirror's window gives each point of the water plane a texel of its
own ([When it draws](#when-it-draws)), and a sprite lands where its lines from the
mirrored eye cross the plane; the scene's water reads the texture by its own place. A sprite
whose tested point is seen across the water is depth-tested and hidden by the liquid. One whose
point is seen across land is drawn whole over the liquid, and **shows on the lake where its
quad reaches past the water's edge from there** (*derived*): a band at the shore, as wide as
the sprite stands across the plane from the mirrored eye.

**Which can** (*measured*). On the 11 missions with a liquid, the placed buildings, trees and
stones start **1978** effects by their load groups and their damage entries 6 and 7, and **none**
carries an emitter with bit 8; the control is the units on the same missions, whose **670**
carry **141** — `dust_01` to `dust_04`, the animals' dust and the heroes' guns — and which the
mirror's object mask leaves out ([What the mirror draws](#what-the-mirror-draws)).
A tree's own explosion does carry it: `exp_tree`'s flash `expl5` and its `fire_smoke` and
`fire_add` (3 of its 7 emitters), `exp_tree_30`'s same three of 8 and `exp_leaf`'s of 6, each
with its tested point at its own origin, (0, 0, 0), played on the tree's own manager, class 10, which the
mask takes ([11-effects](../../11-effects/evidence/particles.md#type-10-is-a-lump-of-geometry)).
So in the install's mirror the one shipped sprite that can show over the liquid is a shore
tree's flash and fire as it falls. What the landscape's and the atmosphere's own managers hold
in play is not enumerated here.

Under `REFLECTION_SHIFTED` openparkan draws no sprite in its mirror, a stand-in
that carries this read
([STAND-INS](../../../engine/STAND-INS.md#read-since-the-stand-in-was-written)); its ground
strikes the water sheet from either side and the ground from in front, as read
(`parkan_sim::ground`, `landmesh::FLAGS_TWO_SIDED_BIT`).

## In the recordings

### What the recording shows

Status: *measured*.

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
  ([below](#the-lakes-red-at-150-s-is-a-targets-explosion)).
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

**So that machine ran `REFLECTION`** (*measured*, 2026-12-18). The bursts are a
target's or a round's: the targets on the island are units (Mission 01's
`M_targ` and `l_targ`, mission kind 1), a round's hit plays on the round's own
manager and a target's end on its own
([11-effects](../../11-effects/evidence/particles.md#type-10-is-a-lump-of-geometry)),
classes 9 and 4. `REFLECTION_SHIFTED`'s mirror, type 2, draws classes 1, 3, 7
and 10 alone (`Terrain.dll:0x10081544`–`0x1008157f`), and a mesh draws nothing,
its effects among it, whose class that mask leaves out (`AniMesh.dll:0x10014ccc`);
`REFLECTION`'s, type 1, takes the full mask of every class
(`0x10081518`–`0x10081542`, [10-sky](../../10-sky/evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).
A unit's or a round's burst in the lake is the type-1 mask's. The control is
what both masks hold, which the same recording shows mirrored too: the island's
cliff at 240 s, the landscape, class 1. The 150-s smoke column is the same kind
of burst, and its image is the type-1 mirror's sprites in layer 6 under the
liquid's tenth in layer 12. `REFLECTION` draws its mirror at the screen's own size and displaces nothing, so the
softness in it is the bursts' and the cliff's own; whether the streaks are the cliff's texture or `WATER_M`'s
microtexture doubled over the mirror is not separated.

The Let's Play series is another machine's, and it ran `REFLECTION` too
(*measured*). C03 M01's briefing ("Let's Play - Parkan: Iron Strategy, Part 5",
PfAg6zSe-yM, 3840 × 2160) at 86 s shows the lava's own texture, its cells plain
and bright — (232, 13, 4) and (225, 11, 5) along row 1760 at x 1120 and 1400 —
and in it the mirrored stem of the plant beside it, (157, 0, 1) to (104, 0, 3)
between. A liquid's own texture whole over its mirror is the path the read has
under `REFLECTION` alone, its microtexture doubled over the frame's mirror;
`REFLECTION_SHIFTED` keeps it at a tenth, in its 256 texture
([How a water face draws](#how-a-water-face-draws)). And its red is past
what `REFLECTION_SHIFTED` can give: the lit colour's red is
0.65 there, and the engine's mirror over it is about 180 to 190
([below](#the-lavas-colour-as-read)), so at
most about 124 the specular aside, where `REFLECTION` gives 238 to 251 (*derived*,
[below](#the-lavas-colour-as-read)). The
plant is a building, in both masks; no unit or round was found mirrored in that
series, which would be the same discrimination as Mission 01's.

### The lake's red at 150 s is a target's explosion

Status: *measured*, and *read*.

**The frame at 150 s is lit.** Taken at the recording's own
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
| the read, unlit ([below](#the-lakes-colour-as-read)) | (123–134, 228–255, 255) | 0.69–0.75 | 0.52–0.53 | | |

The 150-s frame is the middle window's, and its open lake is (157, 242, 252) and
(156, 248, 253), its red about 0.9 of the sky's. **Unlit, the water is the read's**:
its red 0.66 to 0.72 of the sky's where the read gives 0.69 to 0.75, and its red
over its green — which neither the microtexture's texel nor the mirror's
brightness moves, `WATER0.0`–`WATER9.0` being grey — 0.53 to 0.57 against the
read's 0.52 to 0.53, `WATER_M`'s lit (0.530, 1, 1) by a mirror of nine tenths of
the sky over a tenth of `WATER` lit.

**The light is a target's explosion's** (*measured*). No gun fires in the last two windows: the
autocannon's count stands at 467 from 148.1 to 152.3 s, the plasma rifle's at 150 and the
missiles' at 4. The island's ground gains 1.6 to 1.8 times as much red as green. Of the 110
light blocks in `effects.rlb` that start at (2, 1, 0), three are lit for 0.6 s: `aim_exp_S` and
`aim_exp_L`, 0 to 0.2 of a 3-s effect, (2, 1, 0) running down to (0.5, 0.3, 0) — what Mission
01's dummies explode with
([11-effects](../../11-effects/evidence/running.md#mission-01s-effects)) — and `exp_leaf`. Of
`effects.rlb`'s effects the two `aim_exp` alone play `Exp_anl_06.wav`, and **the recording plays
it at 149.97 s**, 0.14 s into the middle window: the sound's first quarter second meets the
recording's at a normalised correlation of 0.44, where the 99.9th percentile of the same
correlation over the minute from 120 s is 0.21 and its best in the first and third windows 0.20
and 0.25. The control is the cannon's `H_fire_cannon.wav`, which the same search finds at 147.71
s (0.53), as the cannon's count falls from 469 to 468. The first and third windows' sound is not
separated, and their light is *measured* 2026-12-23 to be the same dummy's: one small `l_targ`,
its base in the first window, two of its parts in the second and the last in the third
([11-effects](../../11-effects/evidence/lights.md#what-a-light-does-to-a-surface)).

**The light reaches the doubled pass** — *read*. The cell draw keeps every point
light whose range box meets a cell in that cell's list
([11-effects](../../11-effects/evidence/lights.md#what-a-light-does-to-a-surface)),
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
([35-hud](../../35-hud/evidence/target-panel.md#what-mode-2-does-with-the-colour));
a matrix read under the other standard would move it to about (50, 183, 45) or
(31, 143, 38), and a range read wrong its red to 28 or 50. Nor does the game set
a gamma ramp: `IID_IDirectDrawGammaControl` and `IID_IDirectDrawColorControl` lie
in the GUID tables of `Ngi32.dll` (`0x10031308`, `0x100312f8`), `World3D.dll` and
`Net.dll`, and nothing references them, where the same search finds
`IID_IDirectDraw7` and `IID_IDirect3D7` beside them pushed twice each
(`Ngi32.dll:0x10004ca5`, `0x1000652e`; `0x10004cca`, `0x10008e85`); and no module
imports a routine whose name holds *gamma*.

openparkan lights a liquid's twin with the frame's point lights as the read does
(`parkan-render`'s `terrain.wgsl`, `point_lights`). It draws both modes ([below](#both-modes-drawn-beside-the-recordings)).

### The lake's colour as read

Status: *derived*, from the terms read and the engine's lights.

Training mission 1 at 150 s of its recording, the briefing counted; its cockpit
opens at 99.3 s. The control on the sky's clock is the
fog ahead, which the engine's sky puts at (173, 167, 215) there, against the
recording's horizon sky beside the lake, (173 to 175, 167, 215).

- **The light.** The main light is (1.831, 1.695, 1.587), travelling 41.8° off
  the vertical; the second comes from below; the scene colour's floor is 0.157.
- **The lit colours on the level sheet.** `WATER_M`'s is (0.530, 1.050, 1.183),
  kneed to (0.530, 1, 1) with (0, 0.007, 0.025) of specular, and `WATER`'s is
  (0.412, 0.525, 1).
- **The texture.** The microtexture's track steps through `WATER0.0` to
  `WATER9.0`, 64 × 64, whose means are all (181 to 182, 180 to 181, 183)
  (*measured*).
- **The sum.** Over a mirror of nine tenths of the sky the recording shows above
  the lake, (173, 167, 215) to (189, 188, 231), and a tenth of `WATER` lit, the
  doubling gives **(123 to 134, 228 to 255, 255)**. The same mirror without the
  microtexture would be (163 to 177, 160 to 179, 212 to 226): it is the doubling
  that lifts green and blue as the recording does, and its red, 2 × 0.377 of what is
  under it, that leaves the lake at about 0.7 of the sky's red.

**Nothing in it treats red apart** (*measured* in `Material.lib`, and *read*). The
doubling's red is `WATER_M`'s diffuse red, 99 of 255 on all ten of its entries
(their green 212 or 216, their blue 255). All ten carry a specular of (0, 0, 0)
and power 0, no ambient and no emissive, and `WATER`'s one entry, (77, 106, 255),
the same, so the lighter adds no specular to the pass; the texture is grey and
the pass's blend takes no alpha; the fog pulls the doubling toward 127 grey in
all three channels alike, and the liquid's tenth toward the fog colour, no redder
than the sky.

### The lava's colour as read

Status: *derived*, from the engine's own mirror and lights.

C03 M01 at briefing time 38 s, the two stretches of lava measured
[above](#the-engines-mirror-measured). The sun's two lights lie along the ground:
0.05 of the second reaches a level face and none of the first, so the lava's lit
colour is the scene colour's floor, (0.65, 0.19, 0.25) over `ENV_NLAVA`'s ambient
(0, 47, 0).

- **Without a mirror**, `LAV00.0`, whose mean is (174, 23, 0), is by that colour
  (113, 4, 0), and doubled through `LAV07.0`, whose mean is (175, 23, 0),
  (155, 1, 0).
- **Under `REFLECTION`**, a tenth of `LAV00.0` by that colour over nine tenths of
  the mirror — the engine's pixel over the lit colour, (180, 26, 40) and
  (191, 32, 44) — then doubled through `LAV07.0`'s mean by `ENV_NLAVA_M`'s lit
  (1, 1, 0.25), is about **(238, 4, 0) and (251, 5, 0)**, with `LAV07.0`'s cells
  plain in it.
- **Under `REFLECTION_SHIFTED`** it is (115, 5, 10) and (122, 5, 11), with no
  texture of the lava's own.

The recording ("Let's Play - Parkan: Iron Strategy, Part 5", 1:25) has
(208, 7, 4), and (187, 4, 3) to (225, 8, 5) with `LAV00.0`'s cells plain in it.

### Both modes drawn beside the recordings

Status: *measured*, and *seen*.

openparkan draws `REFLECTION` as read, where `EMBM` is 0 or has no line: the scene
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

So it is the mode that sets the lava's brightness, and this is the third sign of which the recordings ran. *The
Silver Eye*'s lava at 38 s shows its cells and the mirrored plant as Part 5 does at 1:25, and training
mission 1's lake at 91 s the hillside, darker and greener than its hill.
