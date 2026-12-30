# Evidence: colour and fog

What [colour-and-fog.md](../colour-and-fog.md) rests on, under the same headings. An
address with no module is in the module named last before it in the same passage, and in
`Terrain.dll` where none is.

## How colours are mixed

### The frame holds what the files hold

Status: *read*, and *measured*.

The game is Direct3D 7's fixed function, and nothing in it decodes or encodes
a colour: a texel, a vertex colour, the fog colour and the frame are all the
bytes as stored, and every multiply, add and blend is done on them. So the
arithmetic of a fogged, textured vertex is, with *T* the texel, *D* and *S*
the vertex's diffuse and specular, *F* the fog colour and *k* what the fog
keeps:

```
frame = k × min(T × D + S, 1) + (1 − k) × F          all of them stored values
```

Decoding *T*, *D* and *F* to linear, blending there and letting an sRGB frame
encode the result does not give the same. A product nearly survives the curve, since
*x*^2.2 × *y*^2.2 = (*xy*)^2.2, and a sum does not:

| *T*, *D* | *F*, *k* | the game writes | decoded, blended, encoded |
|---|---|---:|---:|
| 0.3, 0.5 | —, 1 | 0.150 | 0.132 |
| 0.3, 0.5 | 0.675, 0.5 | 0.4125 | 0.500 |

— a dark ground texel half lost in C02 M04's green fog comes out **22 levels of
255 paler**, and unfogged 5 darker. Alpha blends go the same way: a see-through
surface over a dark one is lighter blended in linear.

openparkan draws the scene as it draws the HUD and the effects: into the frame read
without sRGB decoding, from textures read as stored, with the files' colours as they are.

## How a surface is lit

### The lit colour is the game's own

Status: *read*, and *measured*.

**No device material is ever built, and no device light.** A draw item that
asks to be lit carries `0x10` in its flags: every mesh batch
([11-effects](../../11-effects/evidence/lights.md#what-a-light-does-to-a-surface)),
the landscape's cells (`0x414`, `0x10044627`,
[03-terrain](../../03-terrain/evidence/drawing.md#how-the-landscape-is-lit-and-fogged))
and the clouds (`0x14`). `CStridedPrimitive::RenderVB` (`0x1002fab0`) tests
the flag (`0x1002fe3d`) and then the setting `UseDXLighting`, entry 29 of the
page (`0x1002fe50`). **It is 0** — compiled so (`0x1005fcce`), and nothing
writes it ([The render settings](#the-render-settings)) — so the render calls
slot 8 of the shader component, `CShade::ShadeIndexedStrided` (`0x1004df70`,
named by its panic strings), clears the flag (`0x1002ffbc`), and the device
draws the item with its lighting off, from a buffer of position, diffuse,
specular and texture coordinates (`0x1002f995`). `Ngi32.dll`'s reset leaves
`SPECULARENABLE` at 1 (`0x10006c38`, the state's cache at `+0x190` taking the
1 in `ebx`), so what the device does with a vertex is: texture stages by the
diffuse, **plus the specular**, fogged by the specular's alpha.

### What the shade writes on a vertex

The shade merges the item's own record into
the scene's (`0x1004df7b`), copies the material's diffuse, ambient, specular
and power out of the item's block (`0x1004e026`–`0x1004e0a7`), puts the eye
into the item's frame, and for each vertex keeps the unit vector to the eye
and its length (`0x1004e7b1`–`0x1004e8ea`). Then:

1. **The lights**, while the state's lighting flag is on and the material has
   a diffuse that is not black or a specular with a power (`0x1004e99f`–
   `0x1004ea30`): each light of the item's list, a point light through
   `g_FastProc`'s `+0xc4` and a directional one through `+0xc8`. The
   directional routine (`Ngi32.dll:0x10016070`) takes the cosine of the
   vertex's normal — three signed bytes at 127 — against the way back along
   the light's travel, passes over a vertex it is not above 0 on, and adds
   **light colour × material diffuse × cosine** to the vertex's diffuse sum.
   Where the item wants highlights it mirrors the light's travel in the
   normal, takes that against the vector to the eye, and adds **light colour ×
   material specular × that cosine squared `power − 1` times** to the
   specular sum (`0x1001616f`–`0x100161e9`): exponents 4, 8, 16 and 32 for
   the shipped powers 3, 4, 5 and 6. With the lighting off, or nothing to
   light, the diffuse sum is the material's diffuse itself
   (`Terrain.dll:0x1004ee3a`).
   A point light's highlight, and which lights leave one, are in
   [Highlights](#highlights-and-which-lights-leave-one).
2. **The ambient and the floor**: `g_FastProc`'s `+0x50` with the sum, the
   material's ambient and the state block's colour (`0x1004f225`–`0x1004f23d`).
   All four builds of it — x87 `Ngi32.dll:0x100248a0`, 3DNow! `0x1001bdd0`,
   SSE `0x1001d980`, P6 `0x1001ffc0` — **add the ambient to the sum and then
   take the larger of that and the scene colour**: `fadd` then a compare and
   a store of the third argument where the sum is below it; `addps` then
   `maxps`. So

   ```
   lit = max(material ambient + Σ light colour × material diffuse × cos θ,  scene colour)
   ```

3. **The knee**: a channel is as it is up to 1, *c* ÷ 6 + 5 ÷ 6 up to 7, and
   2 beyond (`0x1004f26d`–`0x1004f3cd`; the constants at `0x100a2354`,
   `0x100a2360` and `0x1009b35c`).
4. **The overbright goes to the specular**: what a channel then has over 1 is
   added to the specular sum and the diffuse held at 1
   (`0x1004f3e5`–`0x1004f4a5`); and the specular sum is scaled in its turn,
   0.8 of it up to 1, 0.1 of it plus 0.7 up to 3, and 1 beyond
   (`0x1004f4c3`–`0x1004f648`).
5. **The alphas**: the diffuse's is the material's ambient alpha times the
   item's own factor (`0x1004f3d0`) — 1, a distance fade, the vertex's alpha
   stream or their product, by the record's mode (`0x1004f0b8`, the table at
   `0x1004f6ef`); the specular's is the fog factor ([Fog](#fog)).

The two colours are packed to bytes (`+0x54`, called at `0x1004f69f`) into
streams the shade gives the item (`0x1004e246`–`0x1004e3a1`), so the colour is
a **vertex's** and the device carries it across the face. The packing
multiplies each component by 255 (`Ngi32.dll:0x10037230`, four of them) and
converts it to a whole number by the processor's rounding, to the nearest and
a tie to the even one. The SSE builds then hold it to 0..255 (`cvtps2pi`,
`packssdw`, `packuswb`; `0x1001d940` and `0x1001d8f0`), and the x87 build
keeps the low byte of what `fistp` stored (`0x100247e0`), which is the same
byte for everything the knees let through: the diffuse is held at 1 and the
specular's knee ends at 1.

A lit vertex is therefore never darker than the scene colour and never
brighter for it; a light past 1 whitens what it falls on, by up to 0.8 of a
channel; and a batch whose lightmap has made its diffuse its self-light
([07-objects](../../07-objects/evidence/materials.md#how-a-lightmapped-batch-is-drawn))
shows the larger of that colour and the scene's.

### Highlights, and which lights leave one

**A point light leaves a highlight as a directional one does** (`Ngi32.dll:0x100166b5`–
`0x10016750`, read through): with *L* the vector from the vertex to the
light and *n* its normal, the routine forms 2 (*n* · *L*) *n* − *L*, the way
to the light mirrored in the normal, takes it against the vertex's unit
vector to the eye, passes over a vertex it is not above 0 on (`0x10016705`),
divides by the length of *L* (`0x10016715`), squares it `power − 1` times
(`0x10016719`–`0x10016727`) and multiplies by the light's falloff
(`0x1001672c`) before the light's colour times the material's specular is
added in (`0x1001674a`). So a point light's highlight fades with its range
as its diffuse does, and a directional light's does not fade.

**Which lights leave one.** The shade asks a highlight of a light only
where the item wants one and the light's active word `+0x4c` has bit 1
clear (`0x1004ec03`–`0x1004ec38` for a point light, `0x1004ed81`–`0x1004edb7`
for a directional one), and a light carrying the bit is passed over
altogether on an item that takes no diffuse (`0x1004ea78`–`0x1004ea97`).
The bit is `D3DLIGHT_NO_SPECULAR`; the light manager's slot 18
(`0x10080a60`) clears it for a non-zero argument (`0x10080ab8`) and sets it
for 0 (`0x10080aea`), and a light is made with the word 0 (`0x1008076a`).
**`CSun`'s constructor calls slot 18 with 0 on its second light and on no
other** (`0x1007d023`–`0x1007d03b`, between the second light's flags at
`0x1007d020` and the two switches at `0x1007d056` and `0x1007d071`), and
`Effect.dll` never calls it — its light emitter's calls on the manager are
slots 12, 13, 6, 11, 8, 9, 3 and 4 (`0x1000f694`–`0x1000fbb8`), and the
module holds no call through `+0x48` at all, where the same sweep finds 91
through `+0x18` and `+0x34`
([11-effects](../../11-effects/evidence/lights.md#what-a-light-does-to-a-surface)).
So **the sun's first light and every effect's light leave a highlight, and
the counter light lights a diffuse and nothing else.**

### How a light reaches the item's frame

**A light's direction goes into the item's frame by its 3 × 3 alone.**
Where the frame's kind word (`+0x6a`) is 1 the direction is used as the
record holds it (`0x1004ed1d`); otherwise it goes through `g_FastProc`'s
`+0x8c` (`0x1004ed7b`), which multiplies it by the transpose of the
frame's 3 × 3 and does nothing else. **All five builds of the slot are
read**, and none takes a root or a reciprocal: x87
`Ngi32.dll:0x10024260` and P6 `0x1001f910` are
nine products, six sums and three stores, 3DNow! `0x1001ba50` the same in
pairs, and the two SSE ones, `0x1001ca90` for an aligned matrix and
`0x1001ca00` for any, three `mulps` of the vector's components by the
matrix's first three rows and two `addps`. It is the inverse of a
rotation, and on a 3 × 3 scaled by *s* it would be a vector *s* long,
which the directional routine takes its cosine against as it stands
(`0x1001612c`–`0x10016143`). **No scaled object's 3 × 3 is scaled**,
though: the frame keeps its scale beside its matrix, and one pose key in
the install is all that stretches one
([below](#large-and-small-objects-are-lit-alike)).

A point light's position goes through the frame's inverse on a frame of
kind 4 or 8 — `+0x9c`, `Ngi32.dll:0x100154e0`: the frame's translation
taken off, the same transpose, and a factor an axis from the frame's
`+0x5c` — through `Terrain.dll:0x1002e0c0` on kind 2, and as it stands on kind 1 (the
table at `0x1004f6cf`); its range is multiplied by the frame's `+0x5c`
(`0x1004ead5`) and the range's reciprocal by its `+0x50` (`0x1004ec5f`).
Kinds 3, 5, 6 and 7 convert no position at all, and no frame of those
kinds is ever made
([The frame keeps its scale](#the-frame-keeps-its-scale-beside-its-matrix)).

### The lit scene against the recordings

*Measured*, openparkan following this — with the fog and the
[ground's materials](../../03-terrain/evidence/file.md#the-uv-unit-is-1024)
beside it — against the recordings' frames converted by the video's own
matrix, mean colours over the same areas:

| frame | area | recording | openparkan |
|---|---|---|---|
| C02 M04 briefing 43.5 s | near hill | (76, 115, 26) | (78, 118, 28) |
| | the hill behind it | (35, 57, 11) | (37, 61, 13) |
| | far hill | (77, 123, 20) | (79, 126, 21) |
| | sky | (105, 169, 22) | (107, 171, 24) |
| C02 M01 briefing 57.5 s | sky | (95, 150, 20) | (96, 151, 22) |
| C03 M02 briefing 54 s | cracked ground | (59, 7, 10) | (57, 11, 14) |
| | sky | (127, 12, 23) | (133, 14, 26) |
| C03 M02 briefing 29 s | sky | (158, 8, 21) | (161, 9, 22) |
| C03 M02 cockpit, 79 s in | sky | (169, 38, 41) | (157, 39, 53) |

Campaign 02's Outpost (`shang03`), bright yellow-green in "Part 3" (UfyUzq8k2kY),
matches too, at briefing time 52.5 s (1:22, *measured* 2026-12-18): its yellow facade
(220, 220, 59) in the recording and (232, 235, 66) in the engine, the yellow-green panel
beside its emblem (158, 220, 70) against (167, 232, 75), its shaded side (67, 82, 20)
against (67, 82, 22), and the ground before it (35, 48, 25) against (35, 48, 24).

**The recordings show no highlight from the counter light** — *measured*. C03 M02's sun
has just risen through its briefing: at 54 s the first light is (0.74, 0.03, 0.11)
travelling north along the ground and the second (0.79, 0.46, 0.82) travelling south,
over a scene colour of (160, 42, 62). With a highlight taken from both, the second's
comes out lavender on every material with a specular, on whatever faces north with the
eye in its mirror. Without it, and with the point lights' highlights the shade does
take, openparkan comes close to the recording ("Let's Play - Parkan: Iron Strategy, Part
6", -yNnsqudMzw, 1:31.6, 1:36.7 and 1:44.5), mean colours over the same areas:

| frame | area | recording | a highlight from both, none from the point lights | openparkan |
|---|---|---|---|---|
| briefing 54 s | the slope Enemy 1's Medium Mine turns to the camera | (139, 13, 23) | (191, 44, 74) | (142, 17, 27) |
| | its tower | (97, 11, 41) | (116, 21, 58) | (102, 13, 44) |
| | the cracked ground before it | (84, 8, 10) | (86, 10, 12) | (86, 10, 12) |
| briefing 61.8 s | Enemy 2's Large Factory, first mast, its north face | (94, 23, 43) | (192, 78, 138) | (99, 26, 47) |
| | the face the camera looks at | (142, 15, 26) | (168, 15, 27) | (168, 15, 26) |
| | its south face | (224, 90, 47) | (150, 15, 25) | (230, 89, 44) |
| briefing 48.9 s | Enemy 1's Large Factory, first mast, its north-west face | (103, 25, 46) | (180, 70, 122) | (105, 28, 51) |
| | its south face | (236, 116, 51) | (140, 14, 24) | (236, 95, 44) |

The mine is `mmine01.dat`, and 25 of its mesh `fr_m_mine`'s 305 batches
wear a skin whose specular is (255, 245, 239) at power 3, `B_PLT_02` and
`B_PLT_06` among them, where 236 carry (10, 10, 10) or (11, 11, 11). Which
batch the slope is was not picked out. The masts' own skin is `B_PLT_01`, with
the same specular, and what turns their sun side yellow is not the sun
([11-effects](../../11-effects/evidence/lights.md#what-a-light-does-to-a-surface)).

openparkan gathers one list of point lights a frame for all its items, which gives a vertex
the same light
([11-effects](../../11-effects/evidence/lights.md#what-a-light-does-to-a-surface)).

## Large and small objects are lit alike

### The frame keeps its scale beside its matrix

*Read*. What the shade is
handed as an item's frame is the class the binary's one panic for it names
`N3DSCALEDMATRIX` (*"Invalid matrix class in N3DSCALEDMATRIX"*, `0x100a1644`):
a pointer to sixteen floats, a scale an axis at `+0x50`, its reciprocals at
`+0x5c`, a word at `+0x68` and the **class** at `+0x6a`, the kind word above.
Its constructor from a matrix and a class (`0x100291a0`; the sky's draw
carries a copy inline, `0x1007a62e`–`0x1007aae7`) measures the length of each
of the matrix's three axes on class 8, or of the first alone on class 4, keeps
them as the scale and **divides them out of the matrix**, each axis by its
reciprocal (`0x10029416`–`0x100294e4`; `0x10029900` is an axis by a factor),
so the 3 × 3 it leaves has unit axes. Four classes are ever made:

| class | made by | its 3 × 3 |
|---:|---|---|
| 1 | two statics, `0x100a5f80` (its class set at `0x10049073`), which `CShade`'s cell draw copies into a landscape cell's item (`0x1004486f`–`0x100448dd`), and `0x100a60f8` (`0x10054b83`), copied by slot 4 of the vtable at `0x1009b160` (`0x10052630`, at `0x1005410f`–`0x1005417d`), `CShade::EndDraw`, the end of a [shadow's draw](../../07-objects/evidence/shadows.md#a-robot-casts-a-shadow-on-the-ground-under-it); and three built in place (`0x1003c60f`, `0x1003cb26`, `0x1003d096`) | the identity |
| 2 | the sky's draw, for its two dome layers (`0x1007a398`, `0x1007a42e`, the matrix at `0x100a71d8`) and the clouds (`0x1007a62e`, the matrix at `0x100a7218`); `CShade`'s slot 32 (`0x10029107`) | the identity: both sky matrices are made the identity once (`0x1007a0be`–`0x1007a16e`, `0x10079fb4`–`0x1007a064`) and take three floats of translation a frame (`0x1007a183`–`0x1007a1a0`, `0x1007a079`–`0x1007a097`) |
| 4 | `CShade`'s mesh draw, slot 21 (`0x10044ea0`), through a constructor of its own from a matrix and one float (`0x10048f50`, called at `0x10044eeb`): the matrix **as it is handed**, the float as all three of the scale, its reciprocal beside it | the mesh node's |
| 8 | `CShade::RenderEffect` (`0x100288ab`) | unit axes, the instance's size divided out; an effect's sprite is no lit item ([11-effects](../../11-effects/evidence/sprites.md#how-an-effect-sprite-is-coloured)) |

A word at `+0x6a` has 81 accesses in `Terrain.dll` — five of them in a
library routine `iron3d.dll` and `Behavior.dll` carry too — and none in
`Ngi32.dll` or `AniMesh.dll`; its stores there are those and five copies from
another frame (`Terrain.dll:0x1002859b`, `0x1002879b`, `0x100299ca`, `0x1002beee`,
`0x10082dfa`). `Effect.dll` carries a copy of the constructor (`0x1000c5f0`),
whose one call makes a class 2 (`0x1000bece`); the two other stores of such a
word in the install, `ai.dll:0x10002a5e` and `Behavior.dll:0x10036311`, are
no frame the shade is handed ([below](#a-scales-other-ways-in)). So classes 3, 5, 6
and 7, for which the shade converts no light's position, do not occur.

### A scaled mesh's matrix is not scaled

*Read*. The mesh's draw hands
slot 21 a node's matrix, the node record's `+0x20`, and a pointer to the
mesh's own scale (`AniMesh.dll:0x10014fad`–`0x10014fc0`), of which the shade
takes the first float (`Terrain.dll:0x10044ec0`). That scale is three floats at the mesh's
`+0x158`, with a byte at `+0x154` that says they are not (1, 1, 1): the
constructor makes them (1, 1, 1) (`AniMesh.dll:0x10006970`–`0x10006999`, from a static
its initialiser fills, `0x10007cd0`), and `SetScale` (`0x10014770`, slot 15 of
the interface at the mesh's `+4`) is their one writer. `SetScale` and the pose
walk multiply **the translation of each node's matrices** by the scale and
touch nothing else (`0x10014893`–`0x1001493d`; `0x10008c9d`–`0x10008d83`,
`0x10008ee7`–`0x10008fcd`): a tree placed at 3 has its nodes three times as
far apart and each node's 3 × 3 the rotation it had. The frame's scale is what
sizes it, and what the shade wants of it is a point light's reach — a range
times `+0x5c`, a position through the inverse and `+0x5c`. A directional light
has no use for it, so **a scaled object is lit as an unscaled one**. A frame
of C02 M03's briefing agrees: a tree placed at 3, lit as if the scale reached
its normals, would be about 60% brighter than the recording shows it
([below](#a-scaled-tree-against-a-frame)).

### What a node's 3 × 3 is made of

*Read*, and *measured*. A node's matrix is
its pose keys' rotations down the chain, under the object's placement. A key's
four `int16` are multiplied by 1 ÷ 32767 (`AniMesh.dll:0x10012880`, the factor
made at `0x10013030`); two keys are blended by a spherical interpolation that
turns linear where their cosine is within 0.00001 of 1 (`g_FastProc`'s
`+0x58`, `Ngi32.dll:0x10017f50`); and the result is made a matrix by `+0x38`
(`0x10017e60`), 1 − 2(y² + z²) on the diagonal and 2(xy ± wz) off it, which
**normalises nothing**. For a quaternion of squared length *n* that is

```
M = (1 − n) I + n R        R the rotation of the same quaternion made unit
```

which leaves the axis alone and, across it, turns by the angle of
(1 − n) + n e^(iθ) and stretches by its length, √(1 − 2n(1 − n)(1 − cos θ)).
Over the install's **34049 keys in 435 meshes**:

| keys | | the game's matrix |
|---:|---|---|
| 34038 | within 0.1% of unit length | a rotation, to within 0.00017 |
| 9 | all zero | the identity |
| 1 | `R_M_03.msh` key 78, (0, 0, 71, 0) | the identity, to within 0.00001 |
| 1 | `o_tur_ba_09.msh` key 20, (−32767, 0, 0, −32767) | **turned 116.57° about z and stretched √5 = 2.236 across it** |

All eleven stand where a full turn wraps round — the six wheels of the Medium
chassis `R_M_03` at frame 19 of its 21, the dishes of `R_l_06`,
`o_tur_la_06` and `o_tur_ba_10` — and the last is the node `BTHQ_m1o1` of
`o_tur_ba_09`, the mesh of the Large turret 09 (`e_tur_bb_09`, `e_tur_bt_09`),
at frame 47 of its 102, between a (0, 0, 0, −32767) and a (0, 0, 0, 32767). It
is **the one shipped frame whose 3 × 3 carries a scale**: round that frame the
node would be drawn up to 2.236 times its size across its own z, and take that
much of a directional light. The control is the same formula on a quaternion of
squared length 4, which gives the 5 its matrix's first axis measures
(`openparkan verify`).

### No controller plays the stretched key

**No controller plays it, or any of the eleven** — *measured*. A node with a channel
plays that channel's frames from its `first` to its `last`
([07-objects](../../07-objects/evidence/meshes.md#how-the-engine-plays-it)); what else a
mesh plays is its controller's state pairs. The Large turret 09 has two records, and
both controllers give `BTHQ_m1o1` one channel of frames **42 to 46**, the radar's dish
([25-sensors](../../25-sensors/evidence.md#the-dish-turns-while-the-radar-runs)), and no
state at all. Frame 46 is a key of its own, (0, 0, 0, −32767), so the walk's "takes that
key or the next one where *f* equals its time" never interpolates on towards 47. The
frames of the run after the dish's are its author's closing of the turn: all eleven keys
stand **one frame past the channel that turns their node**, the six wheels of `R_M_03`
at 19 against 14 to 18, `Radr_m1o1` of `R_l_06` at 11 against 6 to 10, `o_tur_ba_10`'s
two at 6 against 1 to 5 and `o_tur_la_06`'s at 7 against 2 to 6. Of the 15 pairs of a
key and a record that names its mesh, **0** lie within a channel's or a state's frames,
where the frame before each lies within one on all 15, the control (`openparkan
verify`).

**openparkan** takes a unit normal against a unit direction whatever the scale, which is
the game's on every scaled object. For a key that is not unit its readers take the turn of
the matrix the game builds: the identity for `R_M_03`'s (0, 0, 71, 0), its left middle
wheel at the frame where the five siblings hold a zero, and 116.57° on the turret's key.
They leave out the stretch, and rightly: the Large turret 09's `BTHQ_m1o1` is drawn and lit
at its own size through its channel, which stops short of its one stretched key.

### A scale's other ways in

**No drawn frame's 3 × 3 is stretched, and the turn the readers take of those keys is
never drawn either**: no controller plays them. The rest of a scale's ways in:

- **The missions' 864 placements** put no scale in a matrix: the loader's is a turn about z
  and a translation, and the scale 216 of them carry — 134 trees and 82 stones, 0.2 to 21 —
  goes beside it to `SetScale` ([04-missions.md](../../04-missions.md#the-scale)).
- **`SetScale` is called on scenery alone** — *read*. Its slot takes its object on the stack
  and a pointer after it. Of the install's 117 calls at `+0x3c`, 39 have that shape; those on
  an interface `0x18` are four, one in each of `World3D.dll`'s `AddNewObjectToGame`
  (`0x1000842a`, the published one and so the control), `CreateMirrorObject` (`0x100091bd`),
  `AddMirrorObjectToGame` (`0x100093ab`) and `AddNewMirrorToGame` (`0x100095d8`), each of the
  scale in a block its last argument points at. The three mirrors no module imports. Of
  `AddNewObjectToGame`'s six callers, all in `iron3d.dll`, three pass no block (`0x100366b4`,
  `0x100a2322`, `0x100a24b5`), one passes (1, 1, 1) for a type 11 (`0x10039249`), and the two
  that pass a mission's scale are the two kinds of scenery's, type 10 (`0x100a4334`,
  `0x100a43e4`). The building's slot only hands on to its mesh's (`Terrain.dll:0x10056bf0`).
  **Nothing calls `SetScale` on a unit.**
- **The placements `Control.dll` gives a unit and its parts** — *read*. `PlaceObject` is
  `IGameObject` slot 7, `+0x1c` (`AniMesh.dll:0x10017790`, table `0x10020d28`), and of the
  install's calls of its shape nine are in `Control.dll`. Six change only a matrix's
  translation: the machine's own `+0x2e4` as it steps and is pushed (`0x10005a85`, `0x1000c93c`,
  `0x1000cb6b`), the body's follow of the ground (`0x10015f0f`) and a copy of another's placement
  moved by a point (`0x10030a54`, `0x10030ab4`). Two are a camera's (`0x10023879`, `0x10023896`).
  The ninth is the walker's turn (`0x100194e7`), a pivot's translations about the matrix
  `g_FastProc`'s `+0x38` makes of a quaternion built from an angle's sine and cosine. No site
  multiplies an axis by anything; the `+0x2e4` itself is `GetPlacement`'s answer or one of
  these (`0x10007a48`, `0x1000c898`, `0x100194cd`, `0x1003189f`), or what `0x10004690` is
  handed whole.
- **What `0x10004690` is handed** — *read* 2026-12-18. It is `IControl` slot 12, `+0x30`
  (this, a kind, a matrix; `ret 0xc`). It copies the sixteen floats into `+0x264` on kind 3,
  into `+0x2a4` on kind 1, and into all three, the `+0x2e4` with them, on kind 2. Of the
  install's 375 calls through `+0x30`, 60 push three words since the last call. The eleven
  of those that hand an `IControl` a matrix are:
  - **seven, a placement with its translation moved.** `CLandscape::Insert` takes the
    object's `GetPlacement` type 2 and lowers its z on a kind-1 attach. It hands that on as
    kinds 3 and 1 (`Terrain.dll:0x1001482c`, `0x10014847`). `Behavior.dll`'s move to a point
    (`0x10014590`, its call at `0x10014610`) and the teleport's arrival (`0x10018e9b`) copy
    the placement and write a new translation into it. `iron3d.dll`'s `0x1005fa50` sets the z
    to the top surface + 12 and hands it on as kinds 1, 2 and 3 (`0x100604e6`–`0x10060508`).
  - **three, a frame made of unit axes.** Leaving a bot, `iron3d.dll:0x10063500`
    normalises the way from the place found to the bot (the bot's x and y less the
    place's, `0x100636ae`–`0x100636cc`; `fsqrt` and a reciprocal at `0x100636d5`), as
    [39](../../39-boarding/evidence.md#the-way-the-hero-faces) has it. It writes the rows −*F* × z,
    −*F* and z, with *F* level. It hands them on as kinds 1, 2 and 3
    (`0x10063961`–`0x10063981`).
  - **one in a routine nothing reaches.** `Behavior.dll:0x10014530` hands on the matrix in
    `edx` (`0x10014577`). The control: the same search finds its neighbour `0x10014590`'s
    three callers.

  The scheme builders' two slot-12 calls with a kind of 2 are on a building's interface
  `0x17` and push no matrix (`Behavior.dll:0x1001dbe4`, `ArealMap.dll:0x10015a34`). **No
  caller hands a unit a matrix with an axis longer than 1.**
- **The two other stores of a word at `+0x6a`** are no frame the shade is handed — *read*:
  `ai.dll:0x10002a5e` is a static identity of class 1, and `Behavior.dll:0x10036311` no matrix
  at all, a 7 beside a `0xf` in an object of −1s and zeros (`0x10036290`).

### A scaled tree against a frame

*Seen* 2026-12-18. C02 M03's briefing at 10 s ("Part 4", Qqs8_i9IeUU, 0:42, converted by
the video's own matrix) looks south from (1116.5, 1519.5, 102.4), toward a sun low in
the south. The leaf at the foot of the frame, left of the middle, is the tip of the
`s_tree_06` placed at (1074.7, 1468.4) at **scale 3**, some 70 m off, where the fog,
ending at 465, keeps 0.98. It faces the camera, north, and takes the second light,
(0.79, 1.0, 0.53), travelling south; the scene colour is (96, 128, 78). Over its yellow
pixels:

| the leaf | recording | openparkan | with the scale in its normal |
|---|---|---|---|
| at the foot of the frame | (54, 64, 5) | (55, 66, 3) | (89, 98, 6) |
| its other piece, at the right edge | (44, 56, 7) | (42, 56, 4) | (50, 62, 4) |

The last column is the engine with each normal left as long as the instance's matrix makes it,
three: what a 3 × 3 scaled by 3 would hand the directional routine. The recording is the
unscaled light.

## The scene colour

### The scene colour is a floor under every lit vertex

Status: *read*, and *measured*.

The record the sky writes for the scene's fog
([Fog](#the-fog-is-linear-in-the-squared-distance)) also carries a colour: property 16,
file slot 20
(`0x1007bbc5`). **It is not added to anything.** The shade adds the material's
ambient colour to what the lights gave the vertex and then takes, channel by
channel, **the larger of that sum and the scene colour**
([The lit colour is the game's own](#the-lit-colour-is-the-games-own)).
So it is the darkest a lit surface can be — 40/255 grey at Mission 01's
brightest keyframe, a brighter violet at night — and a surface the lights
reach past it shows nothing of it. An emissive of that colour plus the
material's ambient is what the device material would be given (`0x100308b8`), on the path
`UseDXLighting` 0 never takes; adding it would draw every lit surface paler by the scene
colour than the recordings show. The block offsets
`+0x14..+0x1c` are the entry's ambient, and the entry's emissive is never
read: a material's ambient colour is its self-light. See
[07-objects](../../07-objects/evidence/materials.md#how-a-material-reaches-the-device).

### There is one scene colour, the shader component's

**A model view takes it too** — *read*. The colour is the state block's, at its `+0x14`:
the shade reads it out of the block it merges for each item (`0x1004df7b`–`0x1004df8b`,
the colour at the interface's `+0x78`), and the item renderer, one global object at
`Terrain.dll:0x100a5d30` (`0x1002ff22`), keeps a copy of the same block at its `+0x18`.
Each prim buffer's render copies that block in, asking the state object it holds at
`+0x9c` for it (that object's slot 7; `0x1003d990`–`0x1003da6c`, and the three renders
like it at `0x1003dd59`, `0x1003e230`, `0x1003f169`), and `CShade` hands every prim
buffer the same object, its `+0xbd0`, the shader component's interface 4
([below](#the-colour-filter-is-the-cameras-infrared-in-the-shader-component)), through
their slot 8 (`0x10046824`–`0x100468f8` → `0x10031bb0`). The block is built with the
colour (0.2, 0.2, 0.2) (`0x1004bbcd`), and interface 4's slot 6 (`0x1004f9a0`) merges a
block into it field by field as its `+4` mask says (`0x1004c080`): bit `0x10` the
colour, `0x40` the fog's start and end, `0x20` the word at `+0x24`, 1 and 2 the flag
bits. **Only the sky sends the colour**: of the five places in `Terrain.dll` that fill a
block's mask and send it, the sky's is the one with `0x10` — `0x50`, the colour with the
fog range (`0x1007bbc5`); the others are `CShade`'s `0x180` (`0x10046c31`), `0x20`
(`0x10078689`), the camera's 1, the infrared flag it sends every frame (`0x10084514`),
and the sky's `0x40`, which rides with its own draw item rather than being sent
(`0x1007a5d4`). The sky sends it from its slot 3 (`0x1007ac60`), the last step the
atmosphere's property hand-over takes for each body (`0x10070b3f`), and that runs on the
atmosphere's takt message (event 6, 1, `0x10070040`–`0x100702fa`), not in the draw. So
the scene colour follows the sky's clock whether or not the world is drawn — behind the
warbot designer too — and every view's materials take it, a HUD or designer model view's
as much as the world's ([37-designer](../../37-designer/evidence.md#the-previews));
before any sky has sent one it is 0.2 grey.

### The Main Teleport's chamber shows the floor for what it is

*Seen* 2026-12-13. The chamber's walls are red under a black ambient and no sun, and its
field is self-lit, so an engine that added the scene colour, (104, 57, 77) by then, made
the whole of it grey. Mission 04's recording at 420.0 s ("training mission 4 teleport",
xoPlGMdKVSY) beside openparkan's render of the chamber at the same time of the sky's
clock, from 22 m before the field, as the mean over a patch of each:

| patch | recording | openparkan |
|---|---|---|
| the field's hexagon, `B_TELEPORT` | (66, 107, 127) | (68, 116, 134) |
| the red walls beside it | (39, 7, 11) | (40, 7, 11) |
| the roof | (15, 10, 12) | (16, 12, 15) |

The recording's spread is the narrower one, its compression's.

**Mission 04's sky moves its scene colour as Mission 03's does**: the two `sky.ske` hold the
same colour on all 48 keyframes (*measured*), (104, 57, 65) at 02:40 of the day, (40, 40, 40)
from 03:40 to 11:00 and (104, 57, 65) again at 12:00.

## Fog

**Fog is on for the whole scene.** `CShade`'s constructor sets `FOGENABLE`
(`0x10042070`); only the 2D overlays switch it off and back on.

### The fog is linear in the squared distance

**It is the shade's own.** The device is
never given a fog mode, a start or an end: those calls sit in the routine that
builds a device material (`0x10030620`, `0x10030f20`), which has one caller
(`0x1002ff27`) behind `UseDXLighting`, and that setting is 0
([above](#the-lit-colour-is-the-games-own)). With no vertex
or table mode set, the device takes each vertex's fog factor from **the alpha
of its specular colour**, and the shade writes it there
(`0x1004f187`–`0x1004f213`, into the vector packed at `0x1004f64b`):

```
keep = 1                                          d² < start²
       0                                          d² > end²
       1 − (d² − start²) ÷ (end² − start²)        between
```

with *d* the vertex's distance from the eye, which the shade has already
measured for every vertex (`0x1004e7f8`–`0x1004e8ea`), and the two squares and
the reciprocal of their difference kept by `0x1004bfb0`. The start and the end
are the item's own record's where it carries mask `0x40`, the clouds' alone,
and the scene's otherwise:

- the sky writes the scene's record in two places: the word at its `+0x24`,
  3, when it is built (`0x10078689`) — the shade asks only that it is not 0
  (`0x1004f187`) — and start 700 × property 13 and end 700 × property 14,
  every update (`0x1007bbc5`);
- with slot 5 always 0, **fog starts at 0 and ends at 700 × slot 6**, which
  is 70 to 700 units (*measured*). On Mission 01 it ends at 420, 490, 525,
  560 or 700.

So the fog keeps 1 − (*d* ÷ end)²: at half the range three quarters of a
surface, where a fog linear in the distance keeps half; at three quarters of
it 0.44 against 0.25. The device's own linear
vertex fog, `D3DFOG_LINEAR` with `RANGEFOGENABLE`, is what `0x10030f20`
would ask for, on the path the shipped setting never takes. An item that is
not lit skips the shade and carries its factor in its own specular stream:
the effects' sprites one the shader component makes them, by the same
squares ([11-effects](../../11-effects/evidence/sprites.md#how-an-effect-sprite-is-coloured)),
the dome's gradient and the nebula a constant 255, no fog.

- The only fog states `Terrain.dll`, `World3D.dll` and `Ngi32.dll` set are
  `FOGENABLE`, `FOGCOLOR`, `FOGSTART`, `FOGEND`, `RANGEFOGENABLE` and
  `FOGVERTEXMODE`; none pushes `FOGTABLEMODE` ahead of a call. Of
  `FOGVERTEXMODE`'s nine sites in `Terrain.dll` one is `0x10030f41`, on the
  path not taken, and the other eight are the four pass renders saving the
  state as they begin and putting it back as they end (`0x1003dab0` and
  `0x1003dc93`, `0x1003de30` and `0x1003e013`, `0x1003e290` and `0x1003ef31`,
  `0x1003f1c9` and `0x1003f3fb`).
- **`ForceSWFog` is never read, in `Terrain.dll` or anywhere else.** See
  [below](#nobody-reads-forceswfog). It has nothing to
  switch: the software fog is the only one.

### The fog against the recordings

*Measured* against C02 M04's briefing at 43.5 s ("Part 4", Qqs8_i9IeUU,
16:12.5), where the camera stands about 290 units from the generator it
looks at and the fog ends at 498.5 in a colour of (107, 172, 25), by the sky's file. The
recording shows that colour as (105, 169, 22), its own reading of the sky at the horizon
([The lit scene against the recordings](#the-lit-scene-against-the-recordings)), and it is that
green the check works from. A fog
linear in the distance would keep 0.42 there, and leave no surface a green
under 0.58 × 169 = 98; the generator's body in the recording is (64, 77, 16),
(57, 68, 15) and (65, 90, 16) over three patches. The squared fog keeps 0.66,
a floor of 57. A linear fog in openparkan gives (94, 142, 21) on the same
patches, and the squared one (70, 84, 18), (61, 70, 17) and
(64, 83, 18).

**C02 M03's plant is fogged into the sky** — *seen* 2026-12-18. At briefing time 10 s
("Part 4", Qqs8_i9IeUU, 0:42) the middle of the frame holds one tall leaf, a few units
darker than the sky. It is the `s_tree_06` placed at (1042.1, 1043.9) at scale 4, 486 m
from the eye, past the fog's end, 465 by then. openparkan fogs it the same. Over the
leaf and the sky to its right, its picture of the same moment in 1024 × 768:

| | recording | openparkan's colours | the picture with its alpha, laid over white |
|---|---|---|---|
| the leaf | (106, 146, 36) | (106, 147, 36) | (180, 200, 143) |
| the sky beside it | (108, 152, 38) | (110, 153, 38) | (110, 153, 38) |

The last column is what a viewer shows of a picture that keeps the frame's alpha: an
opaque batch leaves its texels' alpha there, the leaves' 130 of 255 on the mean. So a
picture is written opaque (`parkan_render::capture`), as the window's surface is (wgpu's
`Auto` takes `Opaque` where it is offered, and Metal offers it first). The other plants
at the right edge, 587 to 1133 m off, vanish into the sky with the rest. The tree in
front of them, 70 m off, is the one [above](#a-scaled-tree-against-a-frame).

### Its colour follows the camera's heading

The fog's colour follows the camera's heading (`0x10079730`):

- the camera's slot 28 (`0x100850f0`) returns three angles of its matrix *m*:
  `atan2(m[4], m[0])`, `atan2(m[0], m[4])` and
  `atan2(m[8], √(m[0]² + m[4]²))` — the compass heading of the matrix's first
  column in two conventions, and that column's pitch;
- the sky takes the second, *b*, and forms degrees as (*b* + π) · 180 ÷ π
  (`0x10077b20` caches 1/π), then *k* = (⌊deg ÷ 90⌋ + 2) mod 4 and
  *f* = (deg mod 90) ÷ 90. The π and the 2 cancel: *k* is the quarter of *b*
  itself, counted from 0, and *f* the fraction through it;
- the colour `lerp(horizon[k], horizon[k+1], f)`, alpha forced to 255,
  becomes `FOGCOLOR` (`0x10079b28`) and the colour of every rim vertex.

So *b* = 0 gives property 0, and *b* grows from +y towards +x.

**The first column is the axis the camera looks along — *read*.** The matrix
the angle getter reads is the camera object's world placement: slot 28
(`0x100850f0`) asks the `CGameObject` interface at the camera's `+4` for
placement type 2 (`CGameObject::GetPlacement`, `0x1008ae50`, which returns the
world matrix at the object's `+0x60`) and takes `m[0]`, `m[4]` and `m[8]`.
The same call, with the same type, is what the view hands the renderer: the
view's placement getter (`0x10082f60`) forwards type 2 to its attached
object, the view's projection setup puts the pointer it returns at `+0x14` of
a 100-byte camera block (`0x10081a58`), and the render device's slot 25 copies
all sixteen floats into its own slot (`Ngi32.dll:0x100073a5`) and builds the
Direct3D view from them (`0x10009450`):

- the view's **depth** is `(m[0], m[4], m[8]) · (p − E)`;
- its **x** is `−(m[1], m[5], m[9]) · (p − E)`, its **y** `(m[2], m[6], m[10])`;
- with the eye *E* = `(m[3], m[7], m[11])`, which is how the dome is placed at
  the camera (`Terrain.dll:0x1007a17d`) and how a camera's position is read elsewhere
  ([03-terrain](../../03-terrain/evidence/water.md#when-it-draws)).

So the columns are forward, left, up and the eye, the bottom row is
`(0, 0, 0, 1)`, and *b* is the compass heading of the **view direction**: the
fog is exactly the horizon in the direction you look. The second consumer
agrees — `Control.dll` builds a unit's first-person frame as a matrix whose
columns are look, side, up and eye and hands it out as the same placement type
2 ([30-turrets](../../30-turrets/evidence.md#the-first-person-eye)).

### Blended geometry fogs to a neutral colour

For the duration of a draw,
the fog colour is swapped by blend mode (`0x1002ffea`; tables `0x1009a9c8`
and `0x1009a9d0`):

| blend mode | fog colour |
|---|---|
| additive (mode 2) | black |
| mode 3 (`ZERO`/`SRCCOLOR`) | white |
| mode 5 | grey `0x7f7f7f` |

Otherwise glows would pick up fog colour rather than fade out.

## Infrared

### The colour filter is the camera's infrared, in the shader component

Status: *read*.

The filter is one object, which `CSun` keeps at `+0x1c` and the sky at `+0x18`, both
handed down by `CAtmosphere` from its own `+0x16c` (`0x1006fde6`, into the five-way body
factory `0x10069dd0` and on to each constructor at `0x1007c817`); the only writer of
`+0x16c` is the setter at `0x10084950`, slot 8 of the same `CCamera`/`CAtmosphere`
wrapper vtable `0x1009c620`. The item renderer holds the same kind of object in the
global `0x100a5e44`, which `CPrimBuffer::CPrimBuffer` fills by asking the shader
component (`LoadComponent` of `CID_SHADER`) for interface **4** (`0x10032a75`).

Two of its slots are used, and the sun, the sky and the item renderer use them the same way
(its other readers are in [the table below](#what-the-infrared-does-to-a-frame)):

- **slot 7** (`+0x1c`) returns a small state block; **bit 0 of that block's
  `+8`** is the flag. The sky tests it at `0x10079786`, the sun's takt at
  `0x1007d923`, the item renderer at `0x1002fe79`.
- **slot 5** (`+0x14`) is a `__fastcall` that takes one `D3DCOLOR` in `edx` and
  returns one. With the flag set the sun passes slot 17's colour through it
  (`0x1007d95f`) and the sky its fog colour (`0x10079b05`).

The sky also sets its colour mask to `0xff00ff00` in that mode (`0x100797a8`,
against `0xffffffff` otherwise) — green only. That names the filter: it is the
camera's **infrared**, `CMD_CAMERA_INFRARED` (35) with `CIS_INFRARED_ON`,
`_OFF` and `_INV` in `World3D.dll` and `NightVisionOn` in `iron3d.dll`, whose
HUD lamp, and the key N that turns it, are in
[35-hud](../../35-hud/evidence/cockpit.md#the-indicators).

**The object is the shader component's one state, and slot 5 greys a colour into green**
— *read*. `Comp.ini` binds `CID_SHADER` (6) to `terrain.dll CreateShader`, and
`CreateShader` (`0x1004b910`) builds its object once and hands the same one back ever
after (the global `0x100a60e8`), so whoever loads the component gets the one object. Of
the fourteen modules only `Terrain.dll` imports `LoadComponent`, and its four calls all
load component 6 (`0x10032a69` the prim buffer, `0x10041fcd` `CShade`, `0x1006ef14` the
atmosphere, `0x10083b72` the camera). The constructor (`0x1004b9a0`) installs interface
4 at `+4`, vtable `0x1009b2fc`, in this module. Its **slot 5** (`0x1004f900`) takes 0.33
of each of red, green and blue, sums them, multiplies by 7, holds the result to 255 and
returns it as the green alone, the alpha kept and red and blue 0: green = min(255, 2.31
(R + G + B)). Its **slot 7** (`0x1004fa70`) returns the state block at `+0x38`, whose
flag word is `+8`; the camera's frame render sets bit 0 every frame from its own flag
word's `0x20` (`0x10084514`–`0x1008456a`, [There is one scene
colour](#there-is-one-scene-colour-the-shader-components)).

### What the infrared does to a frame

Status: *read*, and *seen*.

**The flag lasts one camera's render.** `CCamera::Render` (`0x100844c0`) sends
the state a block of mask 1 whose bit 0 is its own flag word's `0x20`
(`0x10084514`–`0x1008456a`), sends it again after each of the three renders it
nests (`0x100845c8`, `0x10084674`, `0x100846c7`), and before it returns sends
the same block with the bit **clear** (`0x1008481a`–`0x10084851`). So the
infrared is on for what that camera draws and for nothing drawn after it: the
HUD, its model views, the next camera. The water's reflection is the one
exception by design — the reflection draw gives the reflection camera the scene
camera's flag word (`0x10083f0e`–`0x10083f20`), so the lake mirrors a green
world.

**Who asks.** The state's bit is read in nine places, all in `Terrain.dll`:

| reader | at | what it does with the bit set |
|---|---|---|
| the shade's lighter, slot 8 | `0x1004e0ad` | filters the item's material and the scene colour, below |
| the shade's indexed lighter, slot 3 | `0x1004c6bd` | the same, on the same four colours (`0x1004c6dd`–`0x1004c800`) |
| the effect sprites' colour, slot 4 | `0x1004f8cc` | puts the sprite's diffuse through slot 5 (`0x1004f8ee`) |
| the sky's draw | `0x10079786` | the fog colour and every dome colour through slot 5, below |
| the sun's draw | `0x1007d923` | slot 17's colour through slot 5 (`0x1007d95f`), and no flare |
| the snow's draw | `0x10075ae0` | its one colour through slot 5 (`0x10075b2b`) |
| the rain's draw | `0x10076460` | the same (`0x100764ab`) |
| the item renderer, twice | `0x1002f920`, `0x1002fe79` | keeps the item off the device-lighting road, which the shipped `UseDXLighting` 0 never takes anyway (`0x1002f8fd`, `0x1002fe50`) |

The first three read the block where it lies, at the interface's `+0x6c` and
`+0x3c`; the other six ask slot 7 for it. *Measured*: the install holds **414**
calls through a slot 7 (`+0x1c`) and **658** through a slot 5 (`+0x14`); of the
414, **six** read the answer's `+8` and mask bit 0 in the next five
instructions, the six of the table; and of the 658, **six** pass a colour in
`edx` to the state they have just tested — one each for the snow, the rain
and the sun, two for the sky, and slot 4's on itself — beside one in the item
renderer that is its vertex buffer's (`0x100302bc`). `0x1004f900` has no direct
caller. The control: the sweep finds the three
callers read on their own, the sky, the sun and the item renderer, and three more, the
snow, the rain and the item renderer's second. The
three inlined copies of the filter are found by its constant instead:
`0x1009b360`, the 0.33, is named at 27 sites — twelve in slot 3, twelve in
slot 8 and three in slot 5 — and nowhere else in the module.

**What goes through it.**

- **Every lit item's material, and the scene colour.** Each lighter, before it
  sums a light, turns four colours of its own copies into the filter's green,
  in floats and **not held to 1**: the material block's diffuse (`+4`), its
  specular (`+0x24`) and its ambient (`+0x14`), and the merged state's scene
  colour (`+0x78`). Green becomes 7 × 0.33 × (R + G + B) and red and blue 0;
  the alphas are left. So the lit sum is green alone — a light gives a surface
  its **green** channel and nothing of its red or blue — and the floor under
  it is 2.31 times the scene colour's sum: 1.09 for Mission 01's 40-of-255
  grey, 2.39 for C02 M04's (86, 111, 67). A floor past 1 is kneed like any lit
  component and what is over goes to the specular
  ([The lit colour is the game's own](#the-lit-colour-is-the-games-own)),
  so **under the infrared no lit surface is darker than its texture's own
  green**. That is every mesh batch, the landscape, the clouds and the water.
- **The sky.** The fog colour, after its alpha is forced
  (`0x10079afa`–`0x10079b21`), so the device's `FOGCOLOR`, the dome's rim and
  the screen-wide quad are all the filtered colour; then each of the dome's
  vertex colours in place (`0x10079b4f`–`0x10079bb6`), their alphas kept, the
  rim's written after from the fog colour (`0x10079bb8`); and the sky's
  constant white, the nebula's vertex colour, becomes `0xff00ff00`
  (`0x100797a8`) — the same white through the same filter.
- **The sprites.** An effect's sprite, the snow, the rain and a body's sprite
  each carry one colour, and each goes through slot 5.

**What does not.** A light's colour: no reader filters one, and the sun's two
keep slot 19's and slot 21's. A texture: the `0xff00ff00` is a vertex colour
and not a write mask, so a texel's red and blue are lost only by being
multiplied by a diffuse that has none. The fog's range. And everything drawn
outside the camera's render.

**It brightens, by seven.** The filter is not a hue: 0.33 of the sum is the
colour's mean and 7 the gain on it, so a stored colour whose mean is over 36
of 255 comes out at full green, and a lit material at up to 6.93 times a white
one's light. Night vision is what the name in `iron3d.dll` calls it.

**No flare.** With the flag set the sun's draw skips from `0x1007e7ee` to
`0x1007eba3`: both gates, the twelve ghosts and the lift of the main light.

### Seen once in the recordings

*Seen*, once. In C02 M04, on foot ("Let's Play - Parkan: Iron Strategy, Part
4.5", C9kZR__WpIQ, 3:14.9 to 3:15.5), the HUD's infrared lamp goes white and
the whole view goes green for seven tenths of a second:

| | a second before | under the infrared |
|---|---|---|
| sky | (181, 214, 64) | (0, 253, 0) |
| sunlit ground | (101, 111, 23) | (0, 252, 0), (0, 248, 0) |
| a hill's shaded face | (44, 64, 26) | (1, 226, 1) |
| the tanks far off | — | (1, 238, 1), dark shapes in it |

Red and blue are 0 or 1 everywhere in the view; the ground keeps a faint
mottling and the hill its texture's grain, a plant stands out darker; and the
HUD is untouched — the radar's enemy dot stays (220, 46, 4), the weapon list's
*OUT OF RANGE* red, the two model views their own greens. The sky's 2.31 × 459
and the ground's lit sum are both far past the byte, which is the saturation;
the hill, off the sun, is its texel's green on a diffuse of 1 plus the
specular's share. The engine at the same hour of the same mission, 150 s in —
sky (176, 210, 55), ground (101, 103, 33) — reads (0, 253, 0) and (0, 252, 0)
with its switch on.

*Measured*, how often: one frame every 3 s of all 19 recordings, **8107
frames**, of which **4995** show the cockpit's indicator row (the figure or the
palm lit, [35-hud](../../35-hud/evidence/cockpit.md#the-indicators)). The infrared's
lamp is lit beside dark repair and camouflage lamps in **1**, that one, and it
is the only frame whose view is green alone: seven others are more than 0.6
green-only and none more than 0.66, five of them cockpit frames with the lamp
dark and two with no cockpit — the one looked at, Part 10's at 9:33, is a room
under a green light. The control is the reader's other lamps: repair lit on 48
and camouflage on 48 of training mission 1's 49 cockpit frames, where the
tutorial turns both on. A flip shorter than 3 s between two samples is not
ruled out.

## The hero's picture in a pod room

### What the recording shows of the figure

**The scene colour is not what dims the hero's panel in the pod room** (*measured*): it
is the hero's camouflage ([below](#the-pod-rooms-figure-is-the-camouflages)). In Mission
04's recording ("training mission 4 teleport", xoPlGMdKVSY) the sky's clock puts the
scene colour at (104, 57, 71) at 408 s and (104, 57, 72) at 411 s. Ten frames a second
over the panel's figure, with the factor on the **lights' share** of each channel, red, green and
blue ([below](#the-pod-rooms-figure-is-the-camouflages), how it is taken):

| seconds | where the hero stands | the figure |
|---|---|---|
| 360–407.2 | the landscape, up to the tower | lit: median (131, 216, 120) |
| 407.4–407.6, 411.8–415.4 | by the tower, and round to the arch | the same light × 0.69, 0.66, 0.66 |
| 407.8, 411.6 | a step of the stair | the same light × 0.83, 0.48, 0.61: reddish |
| 408.2–411.2 | the pod room | **flat, (101, 127, 70)** |
| 415.6–421.2 | under the arch, then the chamber | the same light × 0.77 on all three |

(101, 127, 70) is the figure's own green, 127, held up to the scene colour: **in the pod room
its lights give it nothing**, and elsewhere they give it one colour times what they give it
in the open, the same over the whole figure, changing in steps as the hero changes floors.
The target panel beside it does not move. The colours fit the **diffuse of the floor's
material**: the pod room's glowing floor is `B_COMP_4G`, whose diffuse is black; the
chamber's and the arch's `B_MTP_02L`, (180, 180, 180), 0.71; and `B_MTP_01`, (221, 104, 121),
is the reddest on the way. The
floor's material is the figure's own: the hero wears it.

### The pod room's figure is the camouflage's

*Seen*, and *measured* 2026-12-18. The hero is camouflaged through the whole of it. The
HUD's slot-2 lamp is lit at 360, 400, 409 and 418 s, its icon at 205 to 211 where the
infrared's beside it reads 130
([35-hud](../../35-hud/evidence/cockpit.md#the-indicators)). A camouflaged machine's
draw puts the material of the face its contact holds into every batch's descriptor
(`AniMesh.dll:0x10013595`–`0x100135b2`,
[07-objects](../../07-objects/evidence/camouflage.md#what-a-camouflaged-machine-wears)).
The panel's draw takes it as the world's does. Mode 2 then writes the self-light and the
textures over the item's copy and leaves the diffuse
(`Terrain.dll:0x1004574c`–`0x10045788`). So the two lights fall on the floor's diffuse:
- `B_COMP_4G`'s black in the pod room;
- `B_MTP_02L`'s 0.71 under the arch and in the chamber;
- `B_MTP_01`'s (0.87, 0.41, 0.47) on the stair.

That is the fit above.

The table above does not show where the step falls. Over the figure, the pixels
whose red is over 85 (the dial's is under it), by percentile:

| seconds | where | red, 5th / 50th / 95th | green | blue |
|---|---|---|---|---|
| 400 | the open | 94 / 134 / 187 | 157 / 219 / 255 | 75 / 123 / 181 |
| 407.8 | a step of the stair | 94 / 118 / 156 | 142 / 171 / 207 | 59 / 80 / 111 |
| 408.0 | between two floors | 92 / 134 / 176 | 167 / 219 / 255 | 73 / 116 / 166 |
| 409.5 | the pod room | 90 / 101 / 106 | 125 / 129 / 135 | 61 / 71 / 75 |
| 411.4 | between two floors | 94 / 142 / 192 | 153 / 216 / 255 | 81 / 133 / 179 |
| 418 | the chamber | 90 / 113 / 144 | 152 / 199 / 242 | 72 / 100 / 138 |

- **These give the first table's factors, and not by their medians** (*measured* again
  2026-12-30). Red and blue come by the 95th percentile, the most lit pixels: 156 ÷ 187 = 0.83
  and 111 ÷ 181 = 0.61 on the stair, 144 ÷ 187 = 0.77 and 138 ÷ 181 = 0.76 in the chamber. Green
  comes by the median less the figure's own 127, its 95th being held at 255 in the open: (171 −
  127) ÷ (219 − 127) = 0.48 and (199 − 127) ÷ (219 − 127) = 0.78. The control is the row this
  table lacks: by the tower, at 407.4–407.6 and 412–415 s, the same three measures give 0.69–0.70,
  0.67–0.77 and 0.63–0.69, against the first table's 0.69, 0.66 and 0.66. The plain ratios of the
  medians, 0.88, 0.78 and 0.65 on the stair and 0.84, 0.91 and 0.81 in the chamber, take in what
  is no light: the figure's green, and the scene colour that holds up its dark side.
- **The step is in the light, not after the lighter.** From the open to the chamber the 95th
  percentiles of red and blue fall by 0.77 and the 5th hold. What drops is the lights' share,
  which the lighter adds before it takes the floor. A factor after the lighter would take
  the 5th percentiles down too.
- **It is no fog.** Every horizon of Mission 04 at this hour carries more red than green
  (minutes 90 to 160), and the pod room's figure has green over red.
- **Between floors it is lit as in the open**, for one sample at each end of the pod room.

**openparkan does the same.** It dresses the hero's outside instances in the floor's material
while the camouflage is on (`scene::wear_camouflage`), and its mode 2 keeps the look's diffuse.
Stood on the pod room's floor with the camouflage on, its own panel's figure is a flat
(104, 128, 86): its green under the scene colour of the clock's start, 01:30,
(104, 57, 86). In its own skin the figure's median green is 172. A render with the camouflage
off lights the figure the same on every floor.

### No other colour reaches the figure

**It is a colour, and it comes with the batch** (*read* 2026-12-15). The steps are
not one factor on all three channels: the stair's is × 0.83, 0.48 and 0.61. So it cannot come
from how long a light's direction is, and a matrix's scale could do no more than that. A colour
has to reach the lights or the batch. These were followed from the panel's draw down, and
but for the material a camouflaged machine's batches wear, none of them takes one from the
unit, its parent or its floor:

- **The draw item's material** is the batch's own phase, fetched from the material manager by
  the batch's index and track (`Terrain.dll:0x100454ac`–`0x10045524`). It is copied into the
  item (`0x10045635`–`0x1004564e`), and mode 2 then writes only the ambient and the two
  textures (`0x1004574c`–`0x10045788`). The lighter reads the diffuse at that copy's `+4`
  (`0x1004e026`–`0x1004e049`).
- **A light record** is copied whole by the manager's slot 7 (`0x1008036c`–`0x10080384`), which
  then turns only its position and direction through the owner's world matrix (`0x100803a5`,
  `0x100803e4`, `0x1008040e`).
- **A directional light's colour** goes to the lighter's routine as the record holds it
  (`0x1004ecd4`–`0x1004ecf7`). Only its direction is brought into the item's frame
  (`0x1004ed7b`).
- **The gather** asks the drawn object's own manager for its count of lights that are on, slot
  19, its `+0x18` (`0x10047314`, `0x10080b50`). Then for each light it asks whether it is on, its
  flags, its class mask and its record (`0x100479c0`).
- **The two lights' handles**, the mesh's `+0x264` and `+0x268`, are read in `AniMesh.dll` by
  slot 28 alone (`0x10005a13`–`0x10005b1e`). A sweep of the module for the two displacements
  finds those five reads. The rest is one field of another object, entered four bytes in
  (`0x10013ff6`, `0x100141d5`). Its control is the same sweep finding both `lea` of the handles'
  array, the set-up's (`0x100070fc`) and the six lights' routine's (`0x1000b58f`).

**No writer of the two records goes round the mesh's handles**, walking a manager's lights by
index or switching them for a unit on a building's floor (*read* 2026-12-15, as a sweep with
its controls). A light record changes only through `CLightManager`'s own code. The unit's
two pairs change only at their set-up.

- **Every store into a record is the manager's.** The records are 0x5c bytes in an array at
  the manager's `+0xc`, and the install computes that stride with an `imul` 72 times, all in
  `Terrain.dll`. Of those, 47 are in the manager's constructor and its 23 slots (vtable
  `0x1009c1f0`, `0x1007fa90`–`0x10080cb1`). The other 25 are in five routines:
  - the shade's light list (`0x1004ae90`), which copies a gathered record;
  - four that read lists of records, the landscape's lighting and the device's
    (`0x1002a130`, `0x1002ce40`, `0x10030620`, `0x10051020`).

  None of the five stores through that index. Another module reaches a record only
  through the slots. An optimised module could make the stride without an `imul`, so
  for them the claim rests on the calls below. Eleven slots write a record by its
  index: 3 the colour, 4 the range, 5 the spot, 6 on and off, 8 the position, 9 the
  direction, 13 and 14 the flags, 15 the free, 18 the specular and 21 the mask.
- **Four modules hold a light manager, and each holds its own.** The install asks for
  interface `0xe` four times (`mov edx, 0xe` before a `QueryInterface`):
  - `AniMesh.dll` keeps the answer at the mesh's `+0x28` (`0x1000702a`);
  - `iron3d.dll` keeps a model view's at its `+0x68` (`0x1009e858`);
  - `Effect.dll` keeps the effect manager's at its `+0x28` (`0x10003fcc`);
  - `Terrain.dll`'s one ask is the gather's (`0x100472f4`), which writes nothing.
- **`AniMesh.dll` calls the unit's manager 13 times**, read off `+0x28`, or off `+0x24` in
  the draw, which is entered four bytes in:
  - the set-up: make, two flag sets, on, direction and specular (`0x1000710a`–`0x10007187`);
  - slot 28: two directions and two colours (`0x10005a4a`, `0x10005a7a`, `0x10005acb`,
    `0x10005b26`);
  - the six lights' routine: colour and on (`0x1000b5c9`, `0x1000b5d7`);
  - the draw's turning the six off (`0x10015178`).

  The handles the writes pass sit at `+0x24c` to `+0x268`. A sweep of the module for every
  displacement from `+0x238` to `+0x26c` finds:
  - the constructor's, the set-up's and the six lights' `lea` of the array (`0x10006af1`,
    `0x100070fc`, `0x1000b58f`), and the draw's, four bytes in (`0x1001515d`);
  - slot 28's five reads of the pair's two;
  - nothing else of the mesh's.

  The two routines that loop over the array stop at six. So **the pair is written at the
  set-up and by slot 28, whose one caller is the set-up**. The first attach's pair, whose
  handles the second overwrote, is written by nothing after.
- **`Effect.dll` writes only lights it made.** A light emitter copies the effect manager's
  `+0x28` to its own `+0x18` (`0x1000f4bf`). Its 13 calls on it, in `0x1000f450`,
  `0x1000f490` and `0x1000f4b0`, pass the handle slot 12 returned to it (`+0x20`,
  `0x1000f69a`). A freed record is reused only by a later make, and the unit's pairs are
  never freed. `iron3d.dll`'s calls, in the function that asks (`0x1009e7e0`) and on its
  `+0x68` (`0x1009ee30`), are a model view's own lights
  ([37-designer](../../37-designer/evidence.md#the-previews)).
- **What chooses the lights does not move either.** For the panel's draw the gather's inputs
  are:
  - the object's own manager;
  - each record's on bit, flags, mask and record;
  - the drawn object's kind (`0x100479c0`).

  The room flag a building gives a view, `0x200`, is read by the weather's pass alone. A
  sweep of every module for a test of it within twelve instructions of a flag word's slot-20
  read finds none. The control is the same sweep finding the infrared `0x20` at
  `Terrain.dll:0x10084524` and `Control.dll:0x10023a49`.

The control for the call search is the two calls `analysis/slotcalls.py 0xe 3` missed,
`AniMesh.dll:0x10005a7a` and `0x1000b5c9`, which this search lists.

**So the records give the figure the same light on every floor**. The list the gather
fills is no older store: the shade's slot 13 takes the next entry of a pool for each
draw (`0x1004aa70` at `0x100478d0`, the pool at `+0x18f8` growing a chunk at a time),
and the gather appends the records it copies to that entry alone (`0x1004ae90`). The
step is in the batch, the other half of "a colour has to reach the lights or the batch".

## The render settings

`Terrain.dll` reads 36 settings from `shade.cfg` (`0x1005f652`). No
`shade.cfg` ships (*measured*), so the compiled defaults apply
(`0x1005fa80`). They are one page, in a fixed order: `CSettings` is the
global at `0x100a6ca8`, its values the 36 dwords from `+4`, and its names the
36-byte descriptors from `0x100a6798` that `0x1005eb10` fills at load. The
index is what every read of the page names, so it is worth having whole:

| # | setting | default | reads |
|---:|---|---|---:|
| 0 | `ForceSWFog` | 1 | **0** |
| 1 | `LightingOn` | 1 | 1 |
| 2 | `SpecularsOn` | 1 | 1 |
| 3 | `EmulatePointLight` | 1 | 1 |
| 4 | `MicroTexturingOn` | 1 | 1 |
| 5 | `MicroTexScale` | 0.05 | **0** |
| 6 | `MaxShadowsQty` | 20 | 1 |
| 7 | `RobotDetail` | 1.0 | 1 |
| 8 | `RobotBestLOD` | 1 | 1 |
| 9 | `RobShadowsOn` | 1 | 1 |
| 10 | `RobShadowDetail` | 1.0 | 1 |
| 11 | `RobShadowBestLOD` | 1 | 1 |
| 12 | `RobShdwRefreshMask` | 1 | 1 |
| 13 | `RobShadowSmooth` | 1 | 1 |
| 14 | `BuildingDetail` | 1.0 | 1 |
| 15 | `BldShadowsOn` | 0 | 1 |
| 16 | `BldShadowDetail` | 1.0 | 1 |
| 17 | `BldShadowBestLOD` | 1 | 1 |
| 18 | `BldShdwRefreshMask` | 3 | 1 |
| 19 | `BldShadowSmooth` | 0 | 1 |
| 20 | `AtmCloudsOn` | 1 | 1 |
| 21 | `AtmStarsOn` | 1 | **0** |
| 22 | `AtmSkyDetail` | 4 | 1 |
| 23 | `LensFlareOn` | 1 | 1 |
| 24 | `ContrLightOn` | 1 | **0** |
| 25 | `UseEmbossBump` | 1 | 1 |
| 26 | `UseReflections` | 1 | 5 |
| 27 | `PortalNearDist` | 75 | 1 |
| 28 | `PortalFarDist` | 95 | 1 |
| 29 | `UseDXLighting` | 0 | 2 |
| 30 | `UseEMBMReflections` | 0 | 5 |
| 31 | `EMBMCoeff00` | 0.01 | 1 |
| 32 | `EMBMCoeff11` | 0.01 | 1 |
| 33 | `EMBMMaxVal` | 64 | 1 |
| 34 | `EMBMBumpTile` | 100.0 | 1 |
| 35 | `EMBMBumpMove` | 10000 | 1 |

The water's settings, `UseReflections` to `EMBMBumpMove`, are in
[03-terrain](../../03-terrain/evidence/water.md#water-reflects).

Three of these do not keep the compiled value: `iron3d.dll` writes 25, 26 and 30 from
`Iron_3D.ini` ([below](#nobody-reads-forceswfog)), which ships with `EMBOSS_BUMP=0`
([02-texm](../../02-texm.md)), `REFLECTIONS=1` and `EMBM=1`
([03-terrain](../../03-terrain/evidence/water.md#water-reflects)).

### Nobody reads `ForceSWFog`

Status: *read*, and *measured*.

`ForceSWFog` is the page's entry 0, at `0x100a6cac`. Inside `Terrain.dll`
a setting is read as `[index * 4 + 0x100a6cac]`, an absolute address the
loader relocates, so the whole set of reads is countable rather than
searchable: **41 sites name the page, all 41 resolve to a constant index, and
none of them is 0** (*measured*, from the module's relocation table). The
control is in the same 41: they cover 32 of the 36 settings, including entries
1 and 2 either side of it. Four are never read — `ForceSWFog`,
`MicroTexScale`, `AtmStarsOn` and `ContrLightOn`.

Outside it, the page is reachable only through `World3D.dll`'s settings
registry. `Terrain.dll`'s `InitializeSettings` builds `CSettings`, asks it for
interface 7 — which hands back the object itself (`0x1005ff20`) — and
registers it with the registry under id `0x1e` (slot 9, `0x1005f5ab`). The
registry is a table of 8-byte `{uint16 id, interface}` records at
`World3D.dll:0x10122658`, at most `0x80` of them ("Too many Settings.").
Its getter, slot 3 (`0x1000a400`), takes one dword key: it matches the key's
**low word against the id**, then tail-calls that interface's own slot 3 with
the key's **high word as the index** (`0x1000a43c` rebuilds the argument in
place, and `CSettings`' getter at `Terrain.dll:0x1005f9c0` masks it to 16 bits and returns
`[this + index * 4 + 4]`). So a cross-module read of `ForceSWFog` is the key
`0x0000001e`, and of `RobotBestLOD` the key `0x0008001e`.

Only the registry hands that interface out, and only
`World3D.dll!CreateGameSettings` hands the registry out. **5 of the 21 shipped
modules import it** — `AniMesh.dll`, `Control.dll`, `Effect.dll`,
`Terrain.dll` and `iron3d.dll` — and each calls it from exactly one site
(*measured*):

| module | site | what it does |
|---|---|---|
| `Terrain.dll` | `0x1005f569` | registers id `0x1e` and drops the pointer |
| `Control.dll` | `0x10032260` | registers id `0x15` and drops the pointer |
| `Effect.dll` | `0x10014091` | registers id `0x14` and drops the pointer |
| `AniMesh.dll` | `0x1000719c` | **reads** key `0x0008001e` — `RobotBestLOD` |
| `iron3d.dll` | `0x1005bc86` | keeps the registry at `0x1010b60c` |

`iron3d.dll` hands it out through one accessor (`0x1005b570`) called twice,
both on the `iron_3d.ini` path: it **writes** `UseReflections` (26),
`UseEmbossBump` (25) and `UseEMBMReflections` (30) from `REFLECTIONS`,
`EMBOSS_BUMP` and `EMBM` (`0x10061736`, `0x1006177b`, `0x10061795`), and
otherwise touches only interface `0xa`. `World3D.dll`'s own uses of the record
table are the registry's own methods and its constructor.

So: **`ForceSWFog` is read by nothing in the shipped install.** Its key is
never built, no read of the page resolves to index 0, the name is a string in
`Terrain.dll` and in no other module (*measured*), `Iron_3D.ini` carries no
fog key, and no `shade.cfg` ships — so it holds its compiled 1 for the whole
game and changes nothing. `Ngi32.dll`, the module that would have to implement
a software fog, cannot even reach the settings registry: it does not import
`CreateGameSettings`.

Two controls, both from the same searches: `AniMesh.dll` does read this very
page across a module boundary, and `iron3d.dll` does write three of its
entries; the scan that finds nothing at index 0 finds both.
