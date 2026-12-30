# Evidence: sprites

What [sprites.md](../sprites.md) rests on, under the same headings. An address with
no module is in the one its sentence is about; [references.toml](../references.toml)
files each under its own.

## Where a sprite stands and how big it is

### A sprite is drawn through its frame

Status: *read*.

The frame is not three numbers the draw picks a size from: **it is a matrix**, and the
quad is a camera-facing unit square in its space rather than on the screen.

**Action 4 builds it as a matrix.** The handler (`Control.dll:0x10002d8d`) copies the
identity out of `0x10041cd0` and writes each of the three points' directions into an
axis of it, `0x10003780` taking the axis in `edx` — 0, 1, 2 — and then the centroid
into the fourth, 3. **Each direction comes times the object's placed scale**, as its position does:
the point's routine multiplies all six by the control system's copy, `+0x53c` to `+0x544`
(`Control.dll:0x1001b4fa`–`0x1001b555`), so the frame of a plant placed at 3 has axes three times
its points' (*read* 2026-12-24). *Measured*: of the
missions' placed objects only plants, stones and two `tushka.dat` carry one, 134 of 303, 82 of 98 and 2
of the 296 units, and it shows on four things: the sphere the level is asked with, which
is that many times as wide ([An instance's level](particles.md#an-instances-level)); the light 8 m
over a cup plant or a burning one, which stands that times the scale off, on the 28 scaled plants that carry
one; the nine sprites of one `s_tree_43`, as many times the size; and how often a still stream's particle
stands up ([A still effect's particles turn about](particles.md#a-still-effects-particles-turn-about)). A stream's particle is
otherwise in metres, its matrix being unit. An axis *n* is floats *n*, *n* + 4 and *n* + 8 of the sixteen
(`0x10003787`), so the translation sits at 3, 7 and 11 and a point goes through the
matrix as each row's first three floats times it, plus the fourth
(`Ngi32.dll:0x1001f6b0`). That matrix goes to the effect (slot 0xa, `0x10002e06`); the
instance keeps it scaled, each axis by the size asked for times the header's scale
(`Effect.dll:0x10007c90`), and under its owner's node at `+0xa4` (`0x10008469`). The
three other branches of that handler are for
degenerate triples: the same direction on all three points (`0x10002c42`), which
builds a frame about that direction, the direction on its first axis
([13-control](../../13-control/evidence.md#a-frame-about-one-direction)); and
the same on two of them, or two directions parallel (`0x10003620`), which build one
from the two directions they have (`0x10004070`), since the matrix would not
invert. *Measured* over the install's action-4 records: **189** name three distinct
points, and of those exactly **one** has its directions in a plane — `r_h_01`'s
`aim_fire_S`, whose `Smoke_X` and `Smoke_Z` are both (1, 0, 0). **690** name the same
point three times, every sign, lamp and console screen among them, and **none** names
two. So the matrix branch is the rule for a real triple and the degenerate branches
cover the rest.

**The draw is handed it.** The manager's emitter loop (`Effect.dll:0x100080e9`) builds
a context on its stack and passes it to every emitter's update: the instance's matrix
lands at `+8` (`rep movsd` from `+0xa4` at `0x10008050`) and the eye at `+0x48`. A
type-3 sprite's update (`0x10010805`) hands those two to the particle's draw
(vtable slot 0, `0x100093d0`), the matrix as its second argument and the eye as its
first.

**And the draw multiplies both together.** The draw switches on the particle's sprite
mode at `+0xc` (`0x100093ed`, four cases) and each case builds a **basis** in the
instance's own space ([below](#a-sprites-mode)). Then,
whichever mode ran, the tail (`0x10009871`) puts the particle's position through the
instance matrix (`g_FastProc` slot `0x18`, `0x1000989a`), copies that matrix and scales
the copy's three axes by the size channel — axis 0 by the size's x, 1 by its y, 2 by
its z (`0x1000d0c0`, on the copy for modes 0 to 2 and on the basis for a burst's mode
3, `0x100098ab`) — multiplies it by the basis, the instance's matrix on the left
(slot `0x5c`, `Ngi32.dll:0x1001fbe0`, at `0x100098db`), and writes the position it put
through over the product's translation (`0x100098ea`). That is the particle's own
matrix, `+0x14`, which the shade draws its unit quad with.

**So the size is laid along the frame's axes, not the sprite's.** Whichever way the
mode turns a sprite inside its frame, its size's x stretches what lies along the
frame's first axis, y the second and z the third; and the sprite's place is the
position channel put through the frame alone, unscaled by the size.

So a mode-0 sprite faces the camera **in the frame's own space** — the position channel
is in that space, and so is the eye the context carries — and comes back out stretched
by the frame. A frame whose axes are all one length draws the square the size channel
asks for, whichever way it is seen, which is every glow on a frame about one point.

**The eye is put there by projection** (*read*). The emitter loop hands
`g_FastProc` slot `0x68` the instance's matrix and the camera's place
(`Effect.dll:0x100080da`), and that slot (`Ngi32.dll:0x100248f0`; `0x1001bfc0` is its
3DNow! twin) takes the translation off the point and then, for each of the matrix's
three axes, the dot product with the axis **divided by the axis's squared length**.
That is the inverse of a matrix whose axes are square to one another whatever their
lengths, which every frame about one direction is and 45 of the 47 `_d`/`_w`/`_h`
triples are; a skewed frame gets the projection, not its inverse. The instance's scale
is in that matrix, so it divides the eye's coordinates as an axis's length does.

## Which way a sprite faces

### A sprite's mode

Status: *read*, *measured* and *seen*.

**A type-3, 4 or 9 block's `+4` is its sprite mode.** The sprite's load copies it to
the `+0xc` of the particle it embeds (`Effect.dll:0x100103d2`: the particle sits at the
sprite's `+0x30`, and the store is to `+0x3c`), and the particle's draw (`0x100093d0`)
bounds it at 3 and jumps four ways on it (`0x100093ed`, table `0x10009918`). It is
written once, as the block loads.

Each case makes a basis in the instance's own space: where the sprite's own x, y and z
go. The shade's quad is the unit square of the sprite's **xy** plane, u running with x
and v with y — corners (−½, ½), (−½, −½), (½, −½), (½, ½) carrying (0, 0.99), (0, 0),
(0.99, 0), (0.99, 0.99) (`Terrain.dll:0x10027a30`–`0x10027b88`) — so the basis says
which way the quad lies and which way its texture runs:

| mode | sprite's x | y | z | where |
|---:|---|---|---|---|
| 0 | the side of *v* | *v* × side | *v*, the unit vector from the sprite to the eye | `0x100093f4`–`0x1000956b`; nothing drawn where *v* has no length (`0x1000943e`) |
| 1 | *d* | *w*, the unit *v* × *d* | *d* × *w* | `0x10009739`–`0x10009835`, *v* here not normalised; nothing drawn where *v* · *d* is exactly ±1 (`0x100097a6`), and the frame about *d* where *w* has no length (`0x10009850`, `0x100038d0`) |
| 2 | the side of *d* | *d* × side | *d* | `0x1000985e`, `0x1000d110` |
| 3 | *d'*, the way it went since its last draw | the unit *v* × *d'* | *d'* × *w* | `0x10009575`–`0x10009734`, a burst particle's alone ([How a burst's particle is turned](particles.md#how-a-bursts-particle-is-turned)); the size scales the basis, not the frame |

*d* is the block's **direction channel**, +76 → +88, lerped straight by the progress
through the window (the particle's slot 4, called at `0x1001077e`) and used as it
stands, not normalised. The **side** of a vector is its horizontal perpendicular
(−y, x, 0), normalised where the vector has a z; where the vector's x is exactly 0 it
is the x axis instead, and where its y is and its x is not, the y axis (`0x1000d119`–
`0x1000d1c8`; the two triples at `0x100247c8` and `0x100247d8`, written (1, 0, 0) and
(0, 1, 0) at `0x1000d060` and `0x1000d080`). It is the rule `Control.dll` builds a
frame about one direction with
([13-control](../../13-control/evidence.md#a-frame-about-one-direction)).

So:

- **Mode 0 faces the eye**, in the frame's space, and comes out stretched by the frame
  ([above](#a-sprite-is-drawn-through-its-frame)).
- **Mode 1 is a streak along its direction** that turns about it toward the eye, its
  texture's u running along its length. A bolt's sprites are in it too, the load
  setting it outright (`0x10002932`).
- **Mode 2 is square to its direction**, whatever the eye: a disc, a ring or a lamp's
  face lying flat on what it is fixed to, and edge-on from the side.

*Measured* over the **2013** sprite blocks: type 3 carries mode 0 on **773**, 1 on
**251** and 2 on **521**; all **202** type-4 glows are mode 0; type 9 is mode 2 on
**258** and 0 on **8**; none carries 3. The direction is one of the six axis
directions on all but one block, a type-4 glow's zero, and (1, 0, 0), the frame's
depth, on **1689**; it moves over the window on two.

What the modes are for shows in how the effects are put together:

- **A muzzle flash** is all three. `hero_cannon`: a mode-0 glow at the muzzle and a
  mode-1 flame `NE_Gun01`, sized (5, 3, 3) → (20, 4, 4) and running from 2 to 10 out
  along the barrel, under a header scale of 0.1. `hero_redlaser`: two mode-0 glows, two
  mode-2 discs `NE_Laz_*` square to the barrel, and two mode-1 jets `NE_PFire_*` along
  it.
- **A building's lamp** (`f_smalllight_*`, `f_signlight_*`, `f_blinklight_*`) is a
  mode-2 `lamp` face 0.01 off its surface, a mode-2 `ball_*` 0.02 off, a type-9 half
  sphere bulging off it ([Type 9 is a half sphere](particles.md#type-9-is-a-half-sphere)) and
  a mode-0 type-4 glow 0.3 off — on a control point whose direction is the surface's
  normal.
- **`mineglow`** is a mode-1 `shook_b` streak filling its frame's depth and a mode-2
  `shook_bc` disc at each end of it.
- **The construction sign and ray** (`B_Sphere_Sign`, `B_Sphere_Start`) are stacks of
  mode-2 `NE_Plzm01_B` rings square to the sphere's first axis, which stands up
  ([32-builder](../../32-builder/evidence.md#what-the-buildings-controller-does-with-the-codes)):
  level rings falling down the ray.
- **A shock wave** (`env_wave*`, 208 of its 216 blocks) is a mode-2 ring, square to
  its effect's first axis on most.

*Seen*, with the engine drawing the modes as read:

- **The cannon's flash is a flame, not a ball.** "training mission 1 line of fire"
  (9wNogdbFvec), 2:14.6–2:14.8: an orange tongue from the lower right, widest and
  brightest at its base and pointed at its far end. Drawn facing the eye with its
  texture across it, it was a round blob with its bright end away from the gun.
- **The sign's and the ray's rings lie level.** "training mission 3 The field base"
  (DW8XuX10y0U), 230.5–231 s: thin level streaks over the site, rings seen from near
  the ground. Drawn facing the eye they were pale discs standing over it — the
  "faint shell" a round of comparing took for the dome.
- **The lamps show from the side.** "Let's Play - Parkan: Iron Strategy, Part 6.5"
  (9SBZOCWv_vE), 34.9 s, the briefing's 8.5 s: yellow lamps round the Medium Mine's
  landing pad and the generator's recharge pads, and red ones on the generator's
  horns.

## What colour a sprite is

### How an effect sprite is coloured

Status: *read*, and *measured*.

**The device material is never built for one.** `CStridedPrimitive::RenderVB` gates both
the device material (`Terrain.dll:0x10030620`) and the software shade that stands in for it
on draw flag `0x10` (`0x1002fe3d`), and an effect sprite's item carries 4. With the flag
clear the draw goes straight to the unlit vertex paths chosen at `0x10030104`: a buffer of
FVF **`0x1c2`** — `XYZ | DIFFUSE | SPECULAR | TEX1`, 28 bytes a vertex — for one texture
stage (`0x1002f1e0`) and `0x2c2` for two (`0x1002f3a0`, `0x1002f480`), against `0x112`
(`XYZ | NORMAL | TEX1`) and `0x212` on the lit side. The expansion copies the item's colour
stream into each vertex's diffuse and its specular stream into the specular
(`0x1003534f`, `0x100355bd`). `Ngi32.dll` then sets the format from the same flags:
`0x1c4` for flag 8, `0x112` for flag `0x10` and **`0x1e2`** otherwise (`0x100075fb`).

**The item carries one colour, not a stream.** Building it (`0x10028260`), `CShade` copies
the material entry to the item's `+0x70`, sets the draw flags to 4 (`0x100282a3`) and then
**overrides what the caller passed**: it writes one `D3DCOLOR` at the item's `+0x19c` and
one at `+0x1a0` and points the diffuse and specular streams at them **with a stride of 0**
(`0x1002845b`–`0x100284a1`), so all four vertices of the quad carry the same pair. (What
the emitter passes instead is an all-zero descriptor — `Effect.dll:0x1001e860`, the
particle's slot 8 — so nothing of its own reaches the vertices.)

**Where the pair comes from.** `CShade::RenderEffect` (`Terrain.dll:0x10028840`, the
shade's interface slot 27, which `Effect.dll` calls at `0x100099df`) is handed the material
entry the manager gave the sprite, with the fade already written into the entry's **ambient
alpha `+0x20`** (`Effect.dll:0x100099a8`); it draws nothing at exactly 0 (`0x1002887e`), and
takes anything else on, wrapped into a byte if it is under 0
([A burst is groups that leave one after another](particles.md#a-burst-is-groups-that-leave-one-after-another)).
The item builder then asks the **Shader** component — `Comp.ini` names component 6
`terrain.dll!CreateShader` — through `shade+0xbd0` slot 4 (`0x10028220`, `0x1002824e`),
which is `0x1004f710`, with the entry, the distance to the eye (`0x1003c340`) and effect
draw flag 4. It reads three components at the block's `+0x14`, `+0x18` and `+0x1c`
(`0x1004f71c` and on) and the alpha at `+0x20` (`0x1004f82f`), which is the slot the fade
arrives in:

```
diffuse  = knee(ambient.r), knee(ambient.g), knee(ambient.b), ambient alpha   x 255
           knee(c) = c              c <= 1
                     c/6 + 5/6      1 < c <= 7
                     2              c > 7
specular = 0, 0, 0, fog             x 255
           fog = 1                              d^2 <= near^2   (0x1004bf20)
                 0                              d^2 >= far^2
                 1 - (d^2 - near^2) x k         between
```

so an effect sprite fogs **linearly in the squared distance**, as every lit item does
([10-sky](../../10-sky/evidence/colour-and-fog.md#fog)): half way to a fog ending at 500 it keeps three quarters of
itself, where a fog linear in the distance keeps half.

**One factor for the whole sprite, at its first vertex's distance** (*read*). The distance
the shader component is handed is item slot 5's answer (the call at `0x10028436`), the
routine the sorted layer files the item by: `0x1003c340` takes the vertex the item's first
index names, carries it into the world by the item's matrix, and answers its distance from
the point it is handed — d² times `g_FastProc`'s `+0x2c` of d² (`0x1003c461`–`0x1003c476`),
which is a reciprocal square root (an `rsqrtss` in `Ngi32.dll`'s SSE build, `0x1001d6d0`,
and a table in the other, `0x10024660`, which the slot at `0x1003a084` is set to at
`0x100040a8` and `0x100034a1`), so *d* itself, which `0x1004bf20` squares again
(`0x1004bf4b`). The point is `CShade+0xb98`, the fourth column of the camera's matrix, which
the shade copies there as it takes the camera (`0x100464f1`–`0x1004653c`): **the eye**, not
the eye-space depth and not the sprite's middle. On the shade's unit quad the first vertex is
the corner (−½, ½) ([Effect sprites are drawn far to near](#effect-sprites-are-drawn-far-to-near)),
on a dome's piece its own first, and the one factor goes into the specular word every corner
of the item shares (stride 0, above). Direct3D's vertex fog then has four equal factors to
interpolate, so the whole quad keeps the same share of itself: a sprite 40 m deep, seen
edge-on from 100 m with its near corner first, is fogged at 100 m to its far edge. The engine
does the same, from the distance it files the quad by.

Effect draw flag 4 — header flag `0x2000`, which only `env_lightning` carries — forces the
factor to 1, so that effect never fogs. One branch is left over: with the shader's own `+0x3c`
bit 0 set the diffuse is replaced by green alone at `(r + g + b) × 0.33 × 7` held at 255 (`0x1004f900`),
a monochrome mode nothing found switches on.

**So a fade scales alpha, not colour** (*read*). The colour on every vertex is the
material's ambient — the unlit glow of
[07-objects](../../07-objects/evidence/materials.md#how-a-material-reaches-the-device) — with
no scene colour added, and the fade is the alpha the texture stage multiplies the texture's
alpha by. *Measured* over the **243** materials the effects draw: **all 1598 of their
entries carry an ambient alpha of 1.0**, so the fade is the whole of a sprite's alpha, and
not one entry has an ambient component above 1, so the knee never fires on a shipped
effect; 1583 of the 1598 carry a black diffuse, which this path would not read anyway.

**The ambient glides between keys** (*read*, and *measured*). The entry `RenderEffect` is
handed is the block `GetMaterialPhase` filled, whose colours are the lerp toward the next
key by the track's mask (`World3D.dll:0x1000392a`,
[07-objects](../../07-objects/evidence/materials.md#playing-a-track));
its texture and cell are key *i*'s, whole, and the cell reaches the device as a mesh
batch's does. Of what glides, a sprite shows the ambient alone: the alpha the lerp gives
is overwritten by the fade (`Effect.dll:0x100099a8`), and the diffuse and specular are
not read. Of the 165 animated materials the emitters name, **60 carry the ambient's bit
in their mask, and every one of the 60 has keys whose ambients differ** — `SMOKE_ADD`
(95 references), `SMOKE_DARK` (70), `FIRE_SMOKE2` (60), `SMOKE_R2_ADD` (45),
`SMOKE_G_ADD` (43), `SPLASH_METAL` (42) among them — so their sprites change colour
smoothly across a key, and the last key's glides back toward the first: `FIRE_R3_ADD`'s
23 keys run from `#ffffcc` through orange to black, and from black its last interval
brightens toward the first. The other 105 step. The engine does the same, carrying
the glided ambient as the sprite's own colour over a white copy of the key's look.

## Which sprite lies over which

### Effect sprites are drawn far to near

Status: *read*, and *seen*.

**Every effect sprite goes into one sorted list.** The renderer that draws an
effect sprite (`Terrain.dll:0x10028220`) files its item under the renderer's
group and layer at `+0x1724` and `+0x1728` (`0x100284ab`–`0x100284e5`), which
the shade's render setup sets to **group 1, layer 6** (`0x10042202`–
`0x1004221d`). That layer's descriptor is **type 3**, a `CCamDistSortLayerVB`
([10-sky](../../10-sky/evidence/dome.md#a-pass-carries-its-own-near-plane-far-plane-and-depth-range)):

- its add slot (`0x1003e090`) passes over an item whose fade value (item
  `+0x90`) is 0, asks the item for its distance from the camera (item slot 5,
  with the camera at the layer's `+0xc4`), and inserts it into the layer's list
  by a binary search that puts a nearer item **further down**
  (`0x1003e0fa`–`0x1003e1bc`);
- its render (`0x1003e1d0`) walks that list from the top.

So a far sprite is drawn before a near one **whatever each blends with**:
additive, see-through and bit-8 sprites share the one list, and bit 8 only
turns the depth test off for its own item. Nothing writes depth, so the order
is all that decides which lies over which.

*Seen*, on Mission 03, *The Field Base*: with the lode's plume
(`env_mineral`, additive `smoke_r2_add`) between the camera and the Large
Factory, the engine drew the chimneys' black `fire_smoke` crisp through the
nearer plume, because it drew every additive sprite first. Drawn far to near,
the plume lies over the smoke.

**What a layer does with its items' order is its type** (*read*). The factory
(`CreatePrimLayer`, `0x10031760`) jumps six ways on a descriptor's type word (table
`0x10031ae6`) and builds one of five classes on one base (vtable `0x1009adbc`: the
descriptor, the device and the camera). Slot 0 files an item and slot 3 draws the
layer:

| type | vtable | files an item (slot 0) | draws (slot 3) | layers |
|---:|---|---|---|---|
| 0 | `0x1009acfc` | appends it with a key: the shared vertex buffer its format draws through (item slot 1, `0x1002f8e0`), then its vertex and its index bytes (`0x10032030`) | **sorts by that key** and draws (`0x1003f120`; the compare is `0x10040650`): by buffer, not by distance | group 0's four; 9 and 11 of group 1 |
| 1 | `0x1009ad5c` | inserts it by its distance (`0x1003e090`) | walks the list from its top, an item at a time (`0x1003dd10`): **far to near** | **5** |
| 2 | `0x1009ad8c` | appends it (`0x10031ca0`) | walks the array from its start (`0x1003d990`): **as filed** | 0 to 4, 8, 10, 13 |
| 3 | `0x1009ad2c` | type 1's | `CCamDistSortLayerVB::Render` (`0x1003e1d0`): type 1's order, through shared vertex buffers | 6, 7 |
| 4 | — | the factory's panic, *"Illegal primitive sort type"*, and no layer | | |
| 5 | `0x1009accc` | type 2's | type 2's, and **only while setting 26, `UseReflections`, is on** (`0x10032940`) | 12 |

Type 3's class is built on type 1's — its case installs `0x1009ad5c` and then its own
table over it (`0x10031952`, `0x1003195f`) — and type 5's on type 2's (`0x10031a8c`,
`0x10031a99`), which is how the control comes back: the search that finds
`CCamDistSortLayerVB` and its add finds the same add under type 1. Both adds pass over
an item whose fade is 0 (`0x10031cba`, `0x1003e0a8`); type 0's does not ask.

**So the see-through surfaces are drawn far to near too.** Layer 5 is type 1: every
batch `CShade`'s mesh draw files see-through
([07-objects](../../07-objects/evidence/materials.md#what-a-blended-batch-writes-and-the-alpha-tests-reference))
— a batch whose word carries `0x100`, which is every batch of 46 materials, the palm's
leaves and the glass among them, and a doorway's fade — is an item of its own in one
sorted list, drawn with the depth test and without the depth write, after the whole of
group 0 and before every effect sprite. The water is not among them. A water batch
goes to layer 1, or to layer 12 where `UseReflections` is on and `UseEMBMReflections`
is off (`0x10044510`–`0x1004454b`), neither of them sorted, and it draws opaque
([03-terrain](../../03-terrain/evidence/water.md#the-ground-draws-opaque)) but in the
mirror, where it is a tenth over what it mirrors
([03-terrain](../../03-terrain/evidence/water.md#how-a-water-face-draws)): layer 12
is the plain reflection's, which is why its type hangs on that setting.

**The distance is to the item's first vertex** (*read*). Item slot 5 (`0x1003c340`,
one routine for all four strided kinds of item) asks slot 6 for the position of the
vertex the item's **first index** names — positions + index[0] × stride
(`0x1003c4e0`, `0x1003cc20`) — takes it into the world by the item's own matrix where
it has one (`g_FastProc` slots `0x18` and `0xb0`, by the word at the item's `+0x6e`),
and answers how far that is from the camera's place, which the layer took off the
camera's matrix as the camera was set (`0x10031ec0`, the layer's `+0xc4`). Not the
item's middle. A mesh batch is filed by its first triangle's first corner, and a
sprite by the corner (−½, ½) of the shade's unit quad, whose index list runs 0, 1, 2,
2, 3, 0 (`0x10027cf9`–`0x10027d44`). A type-9 dome's pieces are each an item, made
with the dome's one matrix and filed quads first and then the triangles of its cap
(`0x10028b4b`–`0x10028d8d`), each by its own first vertex — on a quad the corner on
its upper ring and its second segment (`0x10027861`), on every triangle the pole
(`0x100274b6`) — so a dome's far side goes under its near one. The sprite's fog is
taken from the same distance (`0x10028436`).

**A tie goes to the item filed later.** The add's search probes the middle of what is
left of the list (`0x1003e0fa`): a nearer item goes on below the probe, a farther one
above it, and one exactly as far **takes the probe's place**, ahead of the item it
tied with (`0x1003e135`); where the search closes on one item, the new one goes below
it only if it is nearer (`0x1003e169`–`0x1003e193`). So two sprites on one matrix are
drawn the second under the first, and a longer run of equals is left in no one order.

**Layer 7 is for the camera's own unit**
([below](#which-draw-reaches-a-units-own-manager)).

## Which effects are drawn

### Who passes the draw's pass argument

Status: *read*.

**The slot.** The manager's draw is slot 3, `0x10004050`, and it ends `ret 0x10`: four
stack arguments — the manager itself, the camera object, a **key** and the **pass**. The
key −2 draws every instance; any other value draws the instances whose key matches it
(`0x1000410c`). The pass is what flag 0x800 waits for: at 0 the manager returns at once
unless its own flag 2 is set (`0x10004061`), and the instance's draw skips a 0x800 effect
(`0x10007d44`). The interface is named by the panic that greets its absence — *"Unable to
obtain IEffectManager interface"*.

**Two callers that certainly hold a manager, and both pass 1.** Those two are the only
sites in any module that push the key −2 before an indirect call, and each takes its
receiver from the field its constructor filled with `QueryInterface(0x13)` on a
`CreateFxManager` — `CLandscape+0x7be8` (`Terrain.dll:0x100172fa`) and
`CAtmosphere+0x17c` (`0x1006f09c`):

| caller | key | pass |
|---|---|---|
| `CLandscape`'s draw (`Terrain.dll:0x1001b7b0`, the call at `0x1001c93e`) | −2 | **1** (`0x1001c921`) |
| `CAtmosphere`'s draw (`Terrain.dll:0x10070b90`, the call at `0x10070cec`) | −2 | **1** (`0x10070cd5`) |

Each is the last thing its draw does, after the terrain and the objects it holds, and each
first tells the shade which layer the sprites go to (`CShade` slot 8 with 0, `0x1001c91e`,
`0x10070cd2`). **Those two never pass a 0. The third caller does**: a call of the same
shape, `AniMesh.dll:0x100151ea` in an object's draw, passes 1 while the object's sphere
clears the camera's six planes (`0x10014c70`) and the draw's flag 1 is clear, else 0
(`0x100151c6`), with the key −2, or −1 by the draw's flag 8 (`0x10014d0f`) — and its
receiver is the object's own manager
([below](#which-draw-reaches-a-units-own-manager)).

So **a 0x800 effect in one of the world's two managers always draws, and one on an object
draws only while the object is seen**: out of view the object draws none of its sprites, its breath's and its beacons' among them.
**Its lights and its sounds are not held back**: neither has a draw at all
([below](#which-draw-reaches-a-units-own-manager)).

**`Terrain.dll:0x1001f178` is not one of them**, and there is no stack mismatch. That call
belongs to a method of the interface `CLandscape` installs at its **`+4`** (the table at
`0x1009a468`, whose release adjusts `ecx − 4` at `0x1001a0d0` and whose `QueryInterface`
reads the outer object at `+0x270`). Its `this` is the object plus four, so its
`[this+0x7be8]` is `CLandscape+0x7bec` — what the constructor fills with
`QueryInterface(0x302)` on `CreateSystemArealMap`'s object (*"Unable to obtain
ISystemArealMap interface"*), not the effect manager four bytes earlier at `+0x7be8`. The
same interface's methods read that manager as `[this+0x7be4]`, and only ever to release it
or to post it a message: 1 and 28 at `0x1001f072`/`0x1001f0d2`, 4 at `0x1001fd48`. The
areal map's slot 3 takes the three arguments the call pushes — the object, and 2 to add it
or 3 to remove it.

### Which draw reaches a unit's own manager

Status: *read*, and *measured*.

**The mesh's own draw does.** An agent makes its manager (`AniMesh.dll:0x100033ba`), keeps
it at `+0x174` and files it under `0x13` in its interface table at `+0x1e4`
(`0x10003601`–`0x10003607`; the table `0x100012d0` indexes by `(id >> 8) × 48 + (id & 0xff)`):
the one a controller reaches at its `+0x3c` and drives with slots `0x10` to `0x44`. The
agent's animated mesh (`0x100068a0`, `0x2f0` bytes, made at `0x10003228`) asks its
aggregate for eight interfaces as it is initialised (message 4, `0x10006fc0`), and the last
two are `0x204` into its `+0x34` and **`0x13` into its `+0x38`** (`0x10007053`–`0x1000706d`).
Its draw is slot 11 of the interface it answers `0x18` with, which sits at its **`+4`**
(vtable `0x1002053c`; `0x10014b30`, `ret 0x10`: the mesh, the camera, the draw's flags and
one word more), so the draw's `[this+0x34]` is the mesh's `+0x38`: **the receiver of the
call at `0x100151ea` is the agent's own effect manager.** Taken in
the object's own coordinates the same offset is the field that holds `0x204`; that is the mistake
[09-method.md](../../09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them)
names, a field read through the wrong interface.

**The control is the enumeration.** A manager's draw takes its `this` on the stack with
three words more, so a call of it is four pushes, the receiver last, before
`call [vtable + 0xc]`. Of the **1221** indirect calls at `+0xc` in the install's modules,
**57** have that shape where the compiler loads the receiver once
(`analysis/stdcalls.py 0xc 4`); read one by one, 55 hand property ids, buffers or flag
words to other interfaces, and **two** hand a camera, a key and a pass to a manager, both in
`AniMesh.dll`: `0x100151ea`, and `0x1001044b` in the per-part draw, below. `Terrain.dll`, built
unoptimised, loads a receiver twice and answers for none of the 57: its 185 calls at `+0xc` hold
the two the table above has, the only two anywhere that push the key −2. All ten sites in `AniMesh.dll` that touch the
agent's own `+0x174` release it or post it a message, and that stands: the draw goes
through the mesh's copy.

**What the call is given** (`0x10015188`–`0x100151ea`):

| | |
|---|---|
| whether it is made | the camera draws the object's class — its interface `0x12` hands out a word of class bits, tested against the table at `0x10020ad0`, bit *class* for each (`0x10014cc6`); a camera that does not answer `0x12` draws every class — and the mesh holds a manager, and the draw's flag `0x10` is clear |
| the layer | `CShade` slot 8 (`Terrain.dll:0x10042930`) with 1 where the mesh is drawn at its own-view level, the camera being one of the mesh's own (`0x10005f60`; [07-objects](../../07-objects/evidence/meshes.md#the-fifth-slot-is-what-the-units-own-view-draws)), else 0 |
| the key | −2, every instance; −1 under the draw's flag 8 |
| the pass | 1 where the mesh's sphere is inside all six of the camera's planes (`0x10014c3d`–`0x10014c70`) and the draw's flag 1 is clear; else **0** |

**The second such call** is the per-part draw's. Behind the mesh's interface `0x20` slot 6
(`AniMesh.dll:0x100101d0`) it ends in a draw of the same manager — that interface sits at the
mesh's `+8`, so the `+0x30` it reads is the mesh's `+0x38` again —
with the part's own node for its key and the pass 1 unless the flag 1 is set, its planes asked
of nobody (`0x1001042d`–`0x1001044b`), which is what the keys are for: an instance's key is the
node it hangs on, and −1 once it has let go of it (`Effect.dll:0x1000633c`).

The mesh draws once a frame (its byte `+0x1fe`, `0x10014b3e`): its own nodes, then its
manager, then the meshes hung on it with the same camera and flags (`0x1001523e`,
`0x10015270`).

#### Which objects the landscape draws

**Who calls the mesh's draw, and with which flags.** `CLandscape`'s draw is the same slot of
the same interface (`Terrain.dll:0x1001b7b0`), and `CCamera::Render` calls it three times a
frame: with flags `0x800`, then 0 — `0x120` through the reflection's camera — then `0x1000`
(`0x10084655`, `0x1008477e`, `0x100847e8`). Under `0x800` or `0x1000` it only hands the call
on to a list of objects of its own (`0x1001b7c7`). Otherwise it keeps a map of what to draw
(`0x100a5980`). Every object of class 9 in the world — `BULL`, a round — goes into it unseen
(`0x1001be21`–`0x1001bed2`); every object of every cell the draw walks goes in as seen as
its cell is, and one in several cells is seen if any of them is (`0x1001c56f`–`0x1001c79f`).
When the cells are done **every object of the map is drawn: a seen one with the flags the
landscape was given, an unseen one with those flags and 1** (`0x1001c89d`–`0x1001c900`).

**Which cells.** The camera's interface `0x12` hands the draw five points, the eye first
(`0x1001b9ac`). The grid cells of those five points' bounding rectangle, held to the grid, are
what the draw walks and no others (`0x1001b9f1`–`0x1001bc1f`): a cell is one of `Land.msh`'s
([03-terrain](../../03-terrain/evidence/file.md#the-file-states-the-grid-and-the-cell-size-falls-out-of-it)),
and its box is its own slot's in x and y, from −100 to 500 in z (`0x1001bf1e`–`0x1001c019`). A
cell is **seen** unless all eight of its box's corners lie outside one of the camera's six
planes (`0x1001c10d`–`0x1001c1b8`), and the eye's own cell is seen without asking
(`0x1001c0b4`, the first point's, which is the eye, *read* 2026-12-18, below). So an object out of that rectangle is not in the map and is not drawn at all,
every effect it holds with it, and an object within it but in a cell wholly past one plane
goes in unseen.

**The mesh's sphere** is what its interface `0x18` slot 9 answers for 2 (`0x10014580`): its own,
its parts' spheres joined (`0x10009510`), through its world matrix `+0x160`. Its radius is
raised by the mesh's `+0x150`, the farthest a placed node has stood from the mesh's origin
since the last draw (`0x1000546d`–`0x1000549d`), which the draw takes and clears
(`0x10014b8e`–`0x10014ba9`).

**A building.** `CBuilding::Render` (`Terrain.dll:0x10058b90`, which its assertion names at
`0x10058ee9`) asks the same sphere of its agent (`0x10058c5e`). With its byte `+0xb1` set, or the
draw's flag 1 or 8, it hands the agent's mesh the flags as they are. **Outside any of the six
planes it adds 3** (`0x10058d4e`): the pass 0 and the key −2, the whole manager. Otherwise it
draws its exterior or its rooms, part by part, and **adds `0x48` to the agent's own draw**
(`0x10059d16`): the flag 8 is the key −1, so the manager draws only what has let go of its node,
and the flag `0x40` keeps the hung meshes back. What hangs on a node of a building is drawn by
the per-part draw above, as that part is drawn.

**A gun hung on a turret does not count the camera as its own.** A mesh asks its own list of
views (`AniMesh.dll:0x10014bdb`, `0x10005f60`), its slot 33 adds to that list with no walk of
what hangs on it (`0x10005ec0`), and a mesh drawing what hangs on it passes the flags and the
camera as they are (`0x1001523e`, `0x10015270`). The one call that registers a view is the
camera component's on its own control system's mesh (`Control.dll:0x1002399a`), and *measured*, of
the 530 control files in the install's archives **0 of `guns.rlb`'s 124 carries a camera** and
none of `weapon.rlb`'s 66, where all 58 of `turrets.rlb`'s do, with 2 of `animals.rlb`'s and 1 of
`bases.rlb`'s. So a gun's mesh draws at its distance's level and its manager's sprites go to the
world's layer 6, depth test and all.

#### What comes of it on the screen

- **A unit's sprites are in the world's one list.** Slot 8 with 0 sets the group 1 and
  layer 6 the render setup began with (`0x1004293f`–`0x10042958`), so a gun's flash, an
  engine's glow and a damaged node's smoke are filed with the landscape's own sprites and
  sorted with them far to near
  ([Effect sprites are drawn far to near](#effect-sprites-are-drawn-far-to-near)),
  whichever manager they hang in. They are filed as the objects draw, ahead of the
  landscape's own, which only a tie can show.
- **The camera's own unit's are apart.** Slot 8 with 1 sets the layer to **7** and the
  byte `+0x172c`, which the sprite's item reads to turn its **depth test off**
  (`0x100282b0`–`0x100282e6`). Layer 7 is sorted as 6 is and runs after it, and its pass has
  a near plane of 0.2 where the world's has 0.5 ([10-sky](../../10-sky/evidence/dome.md#a-pass-carries-its-own-near-plane-far-plane-and-depth-range)). So what
  hangs in the manager of the unit the camera rides is drawn over every sprite and every
  surface of the world, however near the eye, and under the cockpit, whose layers 9 and
  10 come after.
- **`0x800` is "only while my owner is seen", and it is the sprites alone.** The pass is 0
  for an object outside the camera's planes and for one the landscape draws unseen. The
  manager's draw then returns at once unless it holds a live instance without the flag — its
  flag 2, which each instance's tick sets where the header's `0x800` is clear
  (`Effect.dll:0x1000635e`–`0x10006376`) — and an instance with the flag is passed over
  (`0x10007d44`). The
  instance's update (`0x10008120`) has one caller, the instance's tick (`0x1000629e`), and that
  has one, the manager's tick on message 28 (`0x10003e90`). Neither asks the pass, and the only
  two readers of the flag are the two above. A light's draw slot and a sound's is the bare `ret`
  at `0x100026f0` (slot 3 of `0x1001e78c` and `0x1001f048`), so what a light and a sound do they
  do in the tick: **an unseen owner's lights stay lit and its loops go on being moved**, every
  100 ms where they are not being drawn ([Who hands a manager its time](running.md#who-hands-a-manager-its-time)).
  The control is the sprite's slot 3, which is its draw (`0x100106c0`).
- **A culled unit's other effects still draw**, as long as the landscape draws the unit at
  all: one in a cell it walks, or a round anywhere. The mesh is not drawn — flag 1 is also
  what keeps its nodes back (`0x10014cea`) — and its manager is, with the pass 0: a
  chimney's smoke goes on rising in view over a building whose cell is not.

*Measured*: `0x800` is on **198** of the 923 effects, which hold **147 of the 618** light
emitters and **29 of the 517** sound emitters — all 29 loops, of the 106: the animals' calls
and breath, three chassis' engine loops and `hero_breath` — with 246 type-3 sprites, 157
type-9 domes, 88 type-4 glows, 33 streams and 11 bursts. **It is those 535 that an unseen owner
withholds**, and of the 198 effects, the ones that hold nothing but a light or a sound withhold
nothing at all.

Not read: what clears the instances' drawn bytes between the reflection's draw and the scene's
(manager slot 20, `Effect.dll:0x10004d50`).

#### The five points the cells are taken from

**The five points are the eye and the far rectangle's corners, 700 off** (*read* 2026-12-18).
The landscape asks for them through slot 19 of the camera's interface (`call [eax + 0x4c]`,
`Terrain.dll:0x1001b9ac`), and slot 19 of `CBufferingCamera`'s table (`0x1009c3b0`) is
`0x10082180`, 1721 bytes, which names itself `CBufferingCamera::GetFrustum()` in its assertion
(*derived*: the table is taken for the one the landscape's camera answers with, by the slot and
the name). `GetFrustum` fills a frustum of its own (`Terrain.dll:0x100821b4`–`0x10082819`): the camera's
matrix (`0x1008243c`–`0x10082462`), its viewport and the viewport's height over its width
(`0x1008247a`–`0x100825c5`), its field of view `+0x234`, and its near and far planes — not the
camera's own but those of the prim buffer's layer (0, 0), which the landscape asks for with the
pair (0, 0) it passes (`0x1001b974`–`0x1001b997`): the buffer's slot 3 answers group 0's layer 0
(`0x10032aa0`), whose slot 5 hands out its descriptor (`0x10031bd0`), and `+4` and `+8` of that
are taken for near and far (`0x1008263f`–`0x100826d1`). Group 0's passes are all **near 0.5, far
700** ([10-sky](../../10-sky/evidence/dome.md#a-pass-carries-its-own-near-plane-far-plane-and-depth-range)). The frustum's points (`0x1008c3a9`–`0x1008c484`) are
then the camera matrix's fourth column, the eye; four at the far plane's depth along the
camera's forward axis, each to a side by the far times the tangent of half the field, and up or
down by that times the height over the width; and the point on the axis at the near — all but
the eye carried into the world by the matrix (`g_FastProc`'s `+0x78`). The landscape takes the
first five (its loop to 5, `0x1001b9f1`). The planes are made from them in the same routine:
four through the eye and two neighbouring corners and the far through three corners, by the
index triples `GetFrustum` lays out (`0x1008233e`–`0x100823a0`, the loop at `0x1008c4c4`), and
the sixth the far's turned round, through the near point (`0x1008c6d0`–`0x1008c755`).

So through the hero's field of 1.3 on a 4:3 view the walked rectangle reaches 700 ahead and the
far rectangle is 1064 across, whatever the camera's own far; a unit's own camera's 1000
(10-sky's table) does not enter it. An object is filed in the cells the square about its sphere
covers, held to the grid (`0x1001f40b`–`0x1001f537`, the sphere from its interface `0x18` slot 9
with 2; one with no geometry by its own place), and it is filed again as it moves;
[26-damage](../../26-damage/) reads the same for a sphere.

**openparkan walks the cells as read** (`parkan_world::fx::Sight`): the five points from the
camera it draws with, the far corners put 700 along its forward axis; the rectangle about them,
each of its cells seen unless its box, −100 to 500 high, lies wholly past one of the six planes,
the eye's own seen; and an owner drawn from the cells the square about its agent's sphere covers,
seen from a seen one. Under a briefing the camera's planes are its viewport's, 75 pixels in from the
picture's top and bottom ([21-briefing](../../21-briefing/)), not the picture's. An owner in none is not drawn, its sprites with or without `0x800`; a round
is drawn wherever it is, seen only from a seen cell. *Measured* on Mission 02, by the install test
`a_building_in_no_cell_the_landscape_walks_draws_none_of_its_sprites`: with the camera's back to a
building from a cell and a half off, its chimney smoke, `smoke_fr_02`, which carries no `0x800`, draws
none of its 72 sprites; without the walk all 72 are drawn.

### Header flag `0x10000` has no reader

Status: *read*, a controlled negative.

Three sweeps over `Effect.dll` look for bit 16 of the header's flags word: every
`shr`/`sar` by 16, every `test`/`and`/`cmp` whose immediate carries `0x10000`, and every
byte access at the `+2` of the two places the word is kept (`+0x10` of the template,
`+0x64` of the emitter's draw block). The four shifts by 16 and every immediate with the
bit are in the module's statically linked CRT — string scans and 16-bit splits at
`0x1001b45b`, `0x1001bfde`, `0x1001bfe8`, `0x1001c634` — and no byte access lands on the
word at all. **The control is in the same sweeps**: they do find the readers of the
neighbouring bits, `0x800` at `0x10007d44` and `0x10006364`, `0x1000` at `0x10006349`,
`0x2000` at `0x100016c2`, `0x10002fe3`, `0x1001088c` and `0x10012326`, and `0x8000` at
`0x100061df`. So the one effect that carries `0x10000`, `aim_tail_S`, carries a bit the
engine never looks at.

## Seen through what stands in front

### Bit 8 and the tested point

Status: *read*, and *measured*.

When the factory builds an instance it marks it for a **visibility test** if
any emitter has bit 8 or the header has flag 0x400 (`0x10007984`). At
intervals (`0x10007fa1`) the instance's draw carries header +0x24 into the
world through its frame and casts a ray to it from the camera through the
world (`0x10007eb5`, `0x10007f7f`): no hit, and the point is **in view**.

- **Flag 0x400** draws nothing while the point is hidden (`0x10008016`).
- **Bit 8**: while the point is in view the emitter's sprites are drawn with
  effect draw flag 1 (`0x10009930`), which makes the renderer turn
  **`ZENABLE` off** for them (`Terrain.dll:0x100282c6`, set at
  `0x1003e54c`) — a glow seen through what stands in front of its sprites
  once its centre is visible. Hidden, the sprites are depth-tested like any
  other. Every sprite that goes through that draw carries flag 2 as well,
  **`ZWRITEENABLE` off**.

*Measured*: bit 8 is on 1811 emitters, all of them drawn — 1088 of type 3, 660
of 7, 39 of 9, 20 of 8, 4 of 4 — and never on a light, a sound, a bolt or type
10. Header +0x24 lies on +x on all 923: (0, 0, 0) on 462, **(1, 0, 0) on 368**
and (0.5, 0, 0) on 93, and 359 of the 467 effects with a flagged emitter lift
it off their origin. An impact is aimed along the struck face's vector
(placement 7, [What an explosion plays](running.md#what-an-explosion-plays)); if that vector becomes the effect's x axis, (1, 0, 0)
keeps the test point clear of the face the effect sits on — a *guess*.

### How often the point is tested, and what the ray meets

Status: *read*.

**How often: every tick.** The instance's draw keeps a deadline at its `+0x30` and
skips the test while the manager's clock `+0x38` has not passed it (`0x10007ea1`).
After each test it sets the next one to

```
now + I + uniform(−I × 0.25 / 2, +I × 0.25 / 2)
```

— the interval `I` from `0x10026a7c`, the quarter from `0x1001e7c8`, and the
uniform from the generator at state `0x10024110` inlined at `0x10007f9b`–`0x10008009`
([The generator](particles.md#the-generator)). **`0x10026a7c` is never written.** It
is a `.data` float, zero at load, and the only two instructions in the module that
name it are the two reads in this very sum (`0x10007fa4`, `0x1000800b`). So `I` is
0, the jitter is ±0, and the deadline is set to *now*: the next draw with a later
manager clock tests again. The control is the same sweep over the same computation
— it finds the writer of every other global in it, the generator state at
`0x10024110` and its two scratch slots at `0x10024114` and `0x10024118`, all
written three instructions apart. The manager's clock is the millisecond count
message 28 hands it (`0x10003d6e`), so the test runs **once per manager tick**.

**Where the ray starts and ends** (*read* 2026-12-13). It starts **one unit out from
the eye** towards the point, the direction made unit by `g_FastProc`'s `+0x34`
(`0x10007ee1`–`0x10007f4f`), and ends on the point itself, with no margin. *Measured*:
the point is the header's (0, 0, 0) on 21 of the 114 effects with flag `0x400` —
`f_balllight_*`, `f_blbllight_*`, the eight radar lights, `tree_RedLight_50a` and `_50b`
and `bld_repair_out` — and half a unit out along the frame's first axis, clear of what the
lamp stands on, on the other 93. A lamp of the 21 may have its point **on the face it
stands on**, and the triangle test has no margin either
([26-damage](../../26-damage/evidence/hits.md#the-triangle-test-exactly)), so the last
bits of a float say whether the surface hides its own lamp. The Main Teleport's two
`f_balllight_r` are that case: points 14 and 15 of `fr_m_mtp.cpt` are the very vertices at
the arch's two tips, four faces at a distance of 0. *Seen*: the game draws both, from above
and from the ground, in Mission 04's briefing and in C02 M04's, and this engine does too. C02 M04's
are out at 16:16.5–16:22.5, and what puts them out is the hour and not those last bits
([below](#a-lamp-burns-by-night)).

**What the ray meets**: the draw carries header +0x24 into the world through the
instance's frame, builds a query record on its stack, and calls **`IWorld` slot 7**
— `[manager + 0x34]`'s vtable `+0x1c` (`0x10007f7f`) — which is the entry the
**sight ray** uses ([29-weapons](../../29-weapons/evidence/firing.md#where-the-round-leaves-and-which-way)),
not the slot-6 mesh test a round's ground query runs. The record is eight dwords,
four written by the helper at `0x10008e90` and four beside it at
`0x10007f5f`–`0x10007f6b`:

| | effect's test | a round's ground query (`Control.dll:0x1001d9d0`) | a sight ray (`Control.dll:0x1002a68e`) |
|---|---|---|---|
| +0 class mask | **`0x41a`** (`0x1001e628`, `0x1001e610`, `0x1001e60c`, `0x1001e604` ORed: classes 1, 3, 4, 10) | `0x41e` (classes 1, 2, 3, 4, 10) | `0xfff`, every class |
| +4..+0x10 | 0 | 0 | 0 |
| +0x14 excluded world flags | **`8`** | `0x208` | 0 |
| +0x18 | 0 | 0 | 0 |
| +0x1c excluded class | **0** | `0x24` | 0 |

Two differences carry the answer.

- **It excludes no face class at all.** A round's excluded class `0x24` is what keeps
  its ground test off the water: against the landscape that pair becomes the surface
  word's `0x02` and `0x01`, and `0x02` is the water sheet on exactly 3630 of the
  275882 shipped faces
  ([26-damage](../../26-damage/evidence/hits.md#the-query-record-and-what-a-round-excludes)).
  The effect's `+0x1c` is **0**, so nothing is excluded, and **a lake's surface stops
  the effect's ray exactly as it stops a sight ray** — a glow under water, or seen
  across a lake at a low angle, counts as hidden. Its one excluded world flag, `8`,
  becomes the landscape flags word's `0x20`, which is on **0 of the 275882**, so that
  exclusion does nothing against the ground either. This is the shape the answer was
  expected to take, and it came out on the sight ray's side of the two.
- **Its class mask is narrower than a round's**: `0x41a` drops class 2, which
  `0x41e` holds, and far narrower than the sight ray's `0xfff`. It still admits the
  landscape (1), buildings (3), units (4) and scenery (10), so everything a glow can
  stand behind is tested. Class 2 is an agent loaded from a `WPNS` record, and no
  object of the shipped game is one, so dropping it changes nothing
  ([32-builder](../../32-builder/evidence.md#what-the-buildings-controller-does-with-the-codes)).

**It leaves out no object, the hero's among them** (*read*, and *seen* 2026-12-24). The record names
none, and the hero is a unit, class 4, so a point inside the hero's own body is hidden by it.
`hero_breath` is the case that shows: its type-7 smoke has bit 8 and its point is its own origin, at the
hero's mouth. In "Let's Play - Parkan: Iron Strategy, Part 10 "The Last Gate" (Final)" (hR6FlNr1H38) the hero
faces the briefing's camera from 0:29.6 to 0:47.6 with no smoke in 36 frames. The control is
openparkan with the hero passed over in this query, as a round of the hero's own passes him over: the point is
then in view, the smoke goes without its depth test, and a puff stands before the hero's chest at briefing time
14, 16 and 19 s. With the hero met, as it runs, the smoke is depth-tested and the body hides it. The hero's gun flashes from the cockpit do not change by a pixel, on
foot in C01 M03 and C02 M04. The sun's ray has the same record
([10-sky](../../10-sky/evidence/day.md#the-lens-flare)), so the machine the player sits in can take the flare away too: its
own frame stands in 4 to 7 in a hundred of the rays from the hero's eye into the sky, over six missions
(*measured* on openparkan).

## Lamps and beacons

### A beacon light's glow

Status: *read*, and *measured*.

The lamps buildings and robots carry are the other side of the test. *Measured*:
header flag 0x400 is on 114 effects, and **112 of them have no bit-8 emitter**;
110 of those carry `0xd00` or `0xd20` (0x800, 0x400, 0x100, and ping-pong on the
blinkers), the `f_*light*`, `rb_*`, `rl_*` and `rm_*` beacons. `f_signlight_g`,
two of which each of Mission 01's bridges starts, is the lamp's ring (`LAMP`,
`S15`, 1 wide), a ball (0.65), a spark (0.4), a **glow 9 across** (`GLOW_G`,
additive) and a light. Only `B_Sphere_Sign` and `f_build_sign` pair 0x400 with
bit 8.

So a beacon's sprites never take effect draw flag 1: while its point is hidden it
draws nothing, and while it is in view its sprites go through the renderer
depth-tested like any other. The two gates in front of it decide **whether** it
draws, never with what depth state (*read*): the instance's draw skips a 0x800
effect when its pass argument is 0 (`0x10007d3a`), and the manager's draw returns
at once for a pass argument of 0 unless its flag 2 is set (`0x10004061`) — and
the calls pass 1 but for an object that is not seen
([above](#who-passes-the-draws-pass-argument)). The manager starts with
flags 8 (`0x10003b9a`); message 23 sets its bit 0 and message 24 clears it
(`0x10003f2e`, `0x10003f46`), which holds a 0x100 effect's *t* at 0.

*Seen*: drawn depth-tested in the scene pass, as the engine drew it, the 9 m glow
on the bridge's pylon top is cut by the pylon's own faces and shows only through
the gaps between them; a player's report on Mission 01 calls that wrong, and the
read says the game cuts it the same way.

### A lamp burns by night

Status: *read*, *measured*, and *seen*.

**Messages 23 and 24 are the sun's** (2026-12-13). Its draw takes the length of its main
light's colour, slot 19 over 255 times the third float, before the flare's lift
(`CSun +0x84`, `Terrain.dll:0x1007e6e8`–`0x1007e737`), and calls it day while that is
**over 1.1** (`0x1009bb48`). When the answer differs from the one it last gave (`+0x9e0`),
and once at its first draw (`+0x9e4`, set by its constructor, `0x1007c92a`), it sends message
6 with 23 for day or 24 for night (`0x1007e78c`–`0x1007e7a0`) to every object on the queue's
lists 4 and 3, the units and the buildings (`0x1007d7e0`). Each hands it to its effect
manager (`AniMesh.dll:0x10001619`), where 23 sets bit 0 and 24 clears it
(`Effect.dll:0x10003f2e`, `0x10003f46`), and there an effect with header flag 0x100 has its
*t* at 0 while the bit is set, before its mode is looked at (`0x10005c7d`–`0x10005ca3`).

*Measured*: flag 0x100 is on **110 effects and 0x80 on none**: `f_*`, `rb_*`, `rl_*` and
`rm_*` lights, the turret's radar lights and six more. At *t* = 0 the only emitters inside
their windows are the lamp's own rim, `LAMP`, on those that have one, the first of
`bld_repair_out`'s sprites and the light of `f_smalllight_y_1_8`; the balls, the glows and the
other lights open at 0.1 to 0.75. **And that one light reaches nothing**: its window opens at
0, but its range runs from 0 to 7 across it, so at *t* = 0 it is 0, which the emitter makes
0.01 (`Effect.dll:0x1000fb7b`). So a lamp is put out by day, and lights nothing.

| sky | by night until | by day until |
|---|---|---|
| the training missions', from 01:30 | 02:45, 47.6 s in | 11:54, 390.5 s in |
| C02 M04's, from 01:20 | 01:42, 14.3 s in | 10:30, 343.9 s in |

*Seen*, four times:

- Mission 04's briefing (xoPlGMdKVSY): the teleport's two red balls and its yellow one burn at
  45.7 s, and at 45.8 s all three are out in one frame, the yellow one's rim left.
- The same recording, past dusk: the balls are lit again as the teleport comes into view at
  397.5 s.
- C02 M04's briefing (Part 4, Qqs8_i9IeUU): the orange balls on the same teleport's arch burn
  from 937.5 s, another building's lamp still at 942.7 s, and from 943.0 s on, the arch in
  full view, there are none.
- Mission 04's Large Factory has a red lamp on each chimney at 31 s, and none at 312–321 s.

The recordings turn earlier than the table by 3.1 s and by 0.3 to 0.6 s. Most of the first is
the sky's clock and not the 1.1: at five instants of Mission 04's briefing, 9 to 12 s and
32.5 s, the colour of the sky itself puts that clock 2.2 to 2.6 s ahead of the camera's
(*measured*; two more, at 7 and 8 s as the picture fades in, give 0.6 and 1.6, and three could
not be read). That the clock starts as the mission loads, and the camera after, would do it
(*derived*). The 0.5 to 0.9 s left is within what a level of the recording's colour is worth
there, about 0.7 s. C02 M04's sky moves 0.2 of a level a second, too little to date it by.

**Only what stands at the turn is told.** A manager starts with the bit clear
(`0x10003b9a`), so a building raised or a unit built by day has its lamps lit until the sun
next turns. That is the read; no recording was found to show it.
