# Evidence: the target panel and the player's own unit

What [target-panel.md](../target-panel.md) rests on, under the same headings. An
address with no module is `iron3d.dll`'s, unless its sentence is about another
module.

What a recording of Mission 01 shows (960 × 720, 1.5 × the HUD's 640 × 480) is
marked *seen*: looked at, not re-derived by `verify`.

## What the panels show

Two 150 × 174 panels stand in the bottom corners. The left one shows the
driven unit's current target, the right one the driven unit itself. Both show:

- the unit seen through a camera, each part coloured by its life;
- six shield sectors around it;
- two arcs, its life and its batteries;
- its name.

The target panel also frames the target in the world and prints its distance.
One routine draws both.

### Two widgets, one routine

Status: *read*.

The HUD builder (`iron3d.dll:0x100433a0`) makes the two widgets at its `+0x1c`
and `+0x20`, with ids 1 and 2. Each holds a panel object at `+0xc` built by
`0x10040a60`.

**The widgets call the routine `0x10040f30`** with the driven unit's record, a
record to show, and a flag:
- The left widget (`0x10040940`) passes the current target of the unit's list,
  list `+4` ([25-sensors](../../25-sensors/evidence.md#the-players-target)),
  with flag 0.
- The right widget (`0x10040a40`) passes the unit itself, with flag 1.

**The panel object's constructor** (`0x10040a60`) sets up:

| field | what |
|---|---|
| `+4` | the sprite `targeter_range` |
| `+0x90` | the sprite `targeter_back` |
| `+0x11c` | the sprite `targeter_life` |
| `+0x1a8` | the sprite `targeter_energy` |
| `+0x2c0` | the page `ui_menu3`, which the arcs are cut from |
| `+0x2c4` | the frame's clock |
| `+0x2c8` | the shield sectors' object (`0x10042700`) |
| `+0x2cc` | the panel's camera (`0x10036440`) |
| `+0x2d0` | string 6178, *"m"* |
| `+0x2dc`, `+0x2e0` | the low-battery and low-life voice timers |

**How a sprite is loaded and drawn.**
- **A sprite is named** in `ui/hq.cfg`, which the game loads into its `+0xac`
  (`0x1005f720`).
- **Loading** (`0x1008f450`) reads the sprite's `texture`, `offset_x`,
  `offset_y`, `width`, `height` and `rotate`.
  - The code asks for the keys in lower case, and the panel's blocks spell them
    in upper case, so the lookup ignores case (*derived*).
  - A `rotate` of 90, 180 or 270 turns the corners by one, two or three steps.
- **Cutting** (`0x1008f830`) takes the rectangle from (x + 0.5)/256 to
  (x + w)/256, and likewise in v. The 256 is the page size, handed in.
- **Drawing** (`0x1008f970`) takes (x₀, y₀, x₁, y₁, colour, specular, a, b)
  on the 640 × 480 HUD.
  - The corners are scaled by the display's two scale queries (`getDisplay`
    slots 4 and 5), 1.5 each on the recording.
  - The texture is tinted by the colour.
  - Every call here passes a = 1, which draws blend mode 4, over and
    alpha-tested
    ([07-objects](../../07-objects/evidence/materials.md#how-a-material-reaches-the-device)),
    with specular black.
  - **x₀ > x₁ mirrors the sprite.**

### The sprites

Status: *measured*.

The HUD's art is the `textures` resource of `ui/game_resources.cfg`: pages of
`ui/ui.lib`, each a 256 × 256 `Texm` ([02-texm.md](../../02-texm.md)). Its fonts
are the `fonts` resource beside it
([34-progression](../../34-progression/evidence/objectives.md#after-the-outcome)).

All nine sprites are `ui/hq.cfg` objects. `ui_menu3` is `ui.lib`'s
`ui_menu3.tex`, and `ui_menu` its `ui_menu1.tex`. `verify` finds each rectangle
on drawn art (28–89% opaque).

| sprite | page | x, y | w × h | what it is |
|---|---|---|---|---|
| `targeter_back` | `ui_menu3` | 0, 82 | 150 × 174 | the panel: the green dial, two lamp sockets, the name box |
| `targeter_range` | `ui_menu3` | 0, 51 | 39 × 16 | the black box the distance is printed in |
| `targeter_life` | `ui_menu` | 49, 94 | 15 × 15 | the icon labelling the life arc |
| `targeter_energy` | `ui_menu` | 113, 126 | 15 × 15 | the icon labelling the energy arc |
| `left_shld` | `ui_menu3` | 192, 82 | 26 × 79 | a side sector, grey |
| `frwd_shld` | `ui_menu3` | 185, 59 | 61 × 19 | the inner top sector |
| `back_shld` | `ui_menu3` | 151, 194 | 89 × 29 | the inner bottom sector |
| `top_shld` | `ui_menu3` | 115, 59 | 69 × 19 | the outer top sector |
| `bott_shld` | `ui_menu3` | 150, 224 | 105 × 31 | the outer bottom sector |
| the arc (cut in code) | `ui_menu3` | 151, 82 | 40 × 94 | a hatched arc, grey, the life and energy bars |

The sector sprites and the arc are grey: the draw tints them.

### What is drawn, in order

Status: *read*, and *measured*.

Rectangles are (x₀, y₀)–(x₁, y₁) on the 640 × 480 HUD. The own panel's sits
490 to the right, mirrored where marked.

| # | what | target panel | own panel | colour |
|---|---|---|---|---|
| 1 | `targeter_back` | (0, 306)–(150, 480) | (640, 306)–(490, 480), mirrored | white |
| 2 | `targeter_life` | (129, 411)–(144, 426) | (496, 411)–(511, 426) | white |
| 3 | `targeter_energy` | (5, 411)–(20, 426) | (620, 411)–(635, 426) | white |
| 4 | the six sectors | [below](#shields-six-sectors) | | by fill |
| 5 | the frame in the world | [below](#the-frame-around-the-target-in-the-world) | — | the mark colour |
| 6 | the unit | the view (9, 315)–(137, 443) | (503, 315)–(631, 443) | by part |
| 7 | the life arc | (149, 314 + t)–(109, 408), mirrored | (491, 314 + t)–(531, 408) | `#19ffaf` |
| 8 | the energy arc | (0, 314 + t)–(40, 408) | (640, 314 + t)–(600, 408), mirrored | `#ffb450` |
| 9 | the name and its status | centred in x 4–142, y 460 and 469 | centred in x 498–636 | grey, or red |
| 10 | `targeter_range` and the distance | (108, 440)–(147, 456); the text at y 444 | — | green |

**Where the drawing stops.**
- Rows 1–3 are drawn every frame.
- **With no target**, or when either record has no object (`+0x3c`), the
  routine returns there (`0x10041177`). *Seen*: from 110 s to 140 s the left
  panel holds only its dial, two icons and an empty name box.
- **When the unit is too big for the view** the routine also returns before
  rows 7–10 (`0x10041902`). The test is: twice the shown object's radius is
  more than the span between the two figures `GetShade()`'s slot 12 hands back,
  its `+4` and `+8`.

The icons mark which arc is which. Life is by the icon at the panel's inner
edge, energy by the one at its outer edge. The own panel mirrors both, so on
each panel the energy arc runs down the screen's outer side (*read*; *seen*).

### Mission 01

Status: *measured*, and *seen*.

| unit | battery | fight shield and deflector | the panel shows |
|---|---|---|---|
| `tut1_p`, the hero | 4,080 | small, 90% | both arcs, six sectors; *"Human"* |
| `tut1_mf1`, `helic`, `tut1_e1` | 12,000, 3,720, 3,720 | medium, tiny, tiny | both arcs, six sectors |
| `l_targ`, `M_targ`, the dummies | none | none | the life arc only, no sectors |

*Seen*: the dummy at 141–148 s has only its teal arc, turns partly red as it is
hit, and prints *"SSW-1 Warrior"* above a falling distance.

## Health and battery

### Total health: the teal arc

Status: *read*.

**The value** is the life percentage (`0x1007e980`), the nearest whole number to
100 × the object's property `0x31`.
- Property `0x31` is the control system's current total life over its total at
  load (`Control.dll:0x1000df55`: `+0x590 ÷ +0x58c`). The load sets both to the
  nodes' summed life (`0x1000fa70`).
- So the arc is the unit's life over its full life, all nodes together
  ([26-damage](../../26-damage/evidence/life.md#hit-points)).

**How it is drawn** (`0x10041ea0`):
- The percentage p is held to 0–100.
- t = 94 × (100 − p) ÷ 100, in integers.
- The arc sprite is cut again each frame, from (151, 82 + t), 40 × (94 − t).
  It is drawn from y 314 + t down to 408, so it empties from the top.
- The tint is `0xff19ffaf`.

### Battery: the orange arc

Status: *read*.

**The value** is the object's property `0x73` (`Control.dll:0x1000e3d1`). That
is the device getter's id 1 on the control system's `+0x38`: the batteries'
fill ([14-controls](../../14-controls/evidence.md#the-join-with-the-controller)).
- The fill is the sum of every battery's charge (value `0x200`) over the sum of
  their capacities (value 0) (`0x1002b42b`).
- It is 1 if any capacity is negative (`0x1002b46f`). That is a *Tiny
  Tower*'s, a bunker's, a generator's and an animal's −1, which is never
  drained, so their arc reads full whatever a fitted store beside it holds
  ([23-economy](../../23-economy/evidence/power.md#a-battery-no-capacity-holds)).
- **With no capacity the query fails**, and the property hands back 0
  (`0x1000dff8`), so a unit with no battery shows **an empty arc** (*derived*).

It is drawn as the life arc is, from 100 × the fill, tinted `0xffffb450`.

### Voices

Status: *read*.

On the own panel only (flag 1), each voice at most once every 20 s by its
timer:
- **Life under 20%** plays `VOICE_LIFE_LOW`, `vc_014.wav`.
- **A battery fill under 0.2** plays `VOICE_BATT_LOW`, `vc_004.wav`.

## Shields: six sectors

Status: *read*.

**The value** is the object's life-system property `0x79` (`0x10042a00`,
through `QueryInterface 0x16`).
- It is the device manager's slot 11 (`Control.dll:0x1002c430`), which writes
  six floats into a static buffer (`0x10043390`).
- It needs a fight shield and a deflector. **Without both it fails and no
  sector is drawn.**
- Sector *i*'s float is its fill (the fight shield's `+0x98 + 4i`) × the
  deflector's level (`+0x4c`, the share of the power it wants that it is getting) × a figure the deflector's owner answers for its
  node, slot 3 with 1. Taking that figure for the node's condition makes the
  float the share of docs/26's effective strength that the sector keeps
  (*derived*,
  [26-damage](../../26-damage/evidence/shields.md#shields-a-generator-a-deflector-six-sectors)).

**Each sector's colour runs from red to green.** With v = int(255 × fill), the
colour is `0xff000000 | (255 − v) << 16 | v << 8`: red at 0, green when full.

| sector | side | sprite | target panel | own panel |
|---|---|---|---|---|
| 0 | front | `frwd_shld` | (44, 321)–(105, 340) | (535, 321)–(596, 340) |
| 1 | back | `back_shld` | (30, 409)–(119, 438) | (521, 409)–(610, 438) |
| 2 | left | `left_shld` | (16, 334)–(42, 413) | (507, 334)–(533, 413) |
| 3 | right | `left_shld`, mirrored | (133, 334)–(107, 413) | (624, 334)–(598, 413) |
| 4 | top | `top_shld` | (40, 308)–(109, 327) | (531, 308)–(600, 327) |
| 5 | bottom | `bott_shld` | (22, 420)–(127, 451) | (513, 420)–(618, 451) |

- **The own panel is not mirrored:** its sectors are the target's moved 491
  right.
- **The sectors are the unit's own sides.** The target panel draws them the same
  way whichever way the target faces the camera.

*Seen*: full sectors are bright green rings on both panels. At about 250 s the
enemy's top and bottom rings turn red while the four others stay green.

**A building shows them too**: the property asks for the two devices and nothing of
what carries them, and 61 of the 76 building assemblies have both
([26-damage](../../26-damage/evidence/shields.md#shields-a-generator-a-deflector-six-sectors)).
*Seen* in "Let's Play - Parkan: Iron Strategy, Part 2" (C01 Mission 04): six on the
Small Bunker (1:22), the Medium Factory (its top and right red at 5:21) and the
Small Outpost (10:05), none on the Small Generator (2:20) or the Teleport (21:09).

## The unit in the middle

Status: *read*, and *seen*.

### Where it is drawn, and the camera

**Where it is drawn.** The view is (9, 315)–(137, 443) on the target panel and
(503, 315)–(631, 443) on the own, each corner scaled like the sprites
(`0x10041036`, `0x10041107`).

**The camera** is a World3D object of kind 5, made once by
`AddNewObjectToGame` (`0x100367b0`). It is given 300, 0.5 and 1.2, kept at
`+0x88`, `+0x84` and `+0x8c` of the block its slot 6 takes: far, near and
field of view. **The far and the near are not what it is drawn with** (*read*
2026-12-13): every pass overwrites both from its own descriptor
([10-sky](../../10-sky/evidence/dome.md#a-pass-carries-its-own-near-plane-far-plane-and-depth-range)), 0.5 and 700 for the first. Each frame
(`0x100418a3`–`0x10041cc0`):

1. **What it looks at.**
   - *c*, *r* are the centre and radius of the sphere the shown object's
     interface `0x20` answers (slot 3): its **node sphere** (*read* 2026-12-13).
     Both asks hand the request at `0x1010a174` (`0x1004175b`, `0x100417b4`), which a
     static initialiser makes `AniMesh.dll`'s default, `{0xfff, 0, 1, 2}`
     (`0x10044a10`–`0x10044a3e`), so the answer joins the exterior nodes' own spheres
     ([24-motion](../../24-motion/evidence/ground.md#finding-the-ground)), and is not interface
     `0x18`'s, which joins the parts' headers'. The hero's is 1.59 against 2.18.
     *Seen*: at 400 s of "training mission 4" the hero's figure is 108 pixels tall in
     the own panel and the Teleport's 85 wide in the other; openparkan's are 112 and 86
     about the node sphere, and about the other sphere the hero's is 85 tall.
   - **The view direction *d*:**
     - On the target panel, the normalised line from the driven unit's sphere
       centre to the target's. A building never looks up: a rising *d* has its
       z zeroed and is normalised again.
     - On the own panel, the unit's own forward axis, its matrix's y column.
       So the own view shows the unit from behind.
2. **Distance and field.**
   - K = 1 ÷ sin 30° = 2 (`0x10040f00`).
   - Normally the camera stands **2r from the centre** and the field is
     **1.25 × 60° = 75°**, so the sphere fills four fifths of the view.
   - If (K − 1)·r falls short of the shade's `+4`, the distance is `+4` + r.
   - If (K + 1)·r passes its `+8`, the distance is `+8` − r.
   - **Those two are 0.5 and 700** (*read* 2026-12-13): `GetShade()` slot 12 with (0, 0)
     (`Terrain.dll:0x100428d0`) asks the first prim buffer for its first pass and that
     pass for its descriptor (`0x10031bd0`), whose second and third words are the near
     and far planes.
   - Either way the field is then 1.25 × 2·asin(r ÷ distance).
3. **The eye** is *c* − *d* × distance. The frame's axes are *d*, *s* =
   **Z** × *d* and *d* × *s*, so z is up. A vertical *d* takes fixed axes.

   **The sphere and the matrix are the object's as it is drawn** (*derived*).
   Both come from the object, whose matrix the machine sets every frame
   between its state step's two poses by the step's phase (`Control.dll:0x10015a50`,
   [24-motion](../../24-motion/evidence/states.md#playing-a-state)). So the
   camera moves with the drawn unit, and a unit running holds still in its
   view, its limbs moving. A camera placed from where a step will end jumps a
   stride at a time: on Mission 01's hero running, up to 0.26 m in a tick.
4. **Drawing.**
   - The view's rectangle goes to the camera (`0x10036d20`) and the device.
   - Stage 0's texture is unset and blend mode 0 set.
   - The z test is on with writes, `D3DRS_ZFUNC` `LESSEQUAL`, for the draw and
     restored after.
   - The shown object's mesh is drawn through interface `0x18` slot 11 with
     **flags `0x7f0`** (`0x10041dd1`). The main camera is made current again
     after.
   - No clear of the view was found. Whether the view's begin (interface `0x12` slot 3)
     clears depth is not known. *Seen*: the dial shows through around the
     model.

### Each part is coloured by its life

The mesh is drawn by `AniMesh.dll:0x10014b30`. Draw flag
`0x200`, one of the seven bits of `0x7f0`, does five things:
- It draws at the level held in `AniMesh.dll:0x100225e8`. The mesh's own setup
  writes it: **1 while the setting `RobotBestLOD` is not 0, else 2**
  (`0x100071fe`, the key `0x0008001e` built at `0x100071a7`;
  [10-sky](../../10-sky/evidence/colour-and-fog.md#the-render-settings) has the setting's default, 1).
- It puts the camera in mode 2 (slot 8) for the draw.
- Before each node's batches, it hands the camera (slot 30) the colour
  **(0.5, 0, 0, 1) + life × (−0.5, 0.5, 0, 0)**. Life is the node's life over
  its maximum (node `+0x124`), and the two quads are the mesh's `+0x21c` and
  `+0x22c`, set by its constructor (`0x10006b7a`).
- Afterwards it restores the camera's colour and mode.
- It has the shade gather the mesh's own view lights and no other
  ([below](#what-mode-2-does-with-the-colour)).

So an intact part is green (0, 0.5, 0) and a destroyed one red (0.5, 0, 0), before
the shade lights it and holds it up to the scene colour.

*Seen*:
- **Colours.** On Mission 01 the dummy is a flat (39, 162, 40) at 143 s, and a
  damaged part of it at 146 s is (140, 59, 38); a destroyed part goes brownish.
  On C03 M02 the same figures are tan and cream by day and mint by night:
  red and blue are the scene colour's wherever the light does not pass it.
- **Shading.** Bots and the hero show light facets, the dummy one colour.
- **Level.** The models are coarse. **A node with no level-1 slot is not drawn**, the draw
  taking its slot by the level with no fallback (`AniMesh.dll:0x100124d0`), and on a
  building those are its rooms: 7 of the Main Teleport's 16 drawn nodes, the chamber under
  the ground among them, 20 of the Large Factory's 38, 14 of the Enhanced Research
  Center's 26 (*measured*), against 1 of the hero's 29 and none of Mission 04's two units'.
  *Seen* (2026-12-13): the Teleport's figure at 400 s has its arch and its tower and nothing
  under them. **The others are drawn at level 1**
  (`AniMesh.dll:0x100225e8`, 1 while `RobotBestLOD` is not 0), which is another shape on every
  node of the Light Tower that has one: its body reaches down to −9.4 m at level 0 and stops at
  2.7 at level 1. *Seen* (2026-12-23): on *Interception* the tower's figure is flat under its
  disc (Part 7, 9:25, 10:38.5 and 10:45), with no entrance and no shaft under it.

## How the unit is lit

### What mode 2 does with the colour

Status: *read*, *measured*, and *seen*.

#### The colour becomes the batch's self-light

**The colour becomes the batch's self-light, and its texture goes.** `CShade`'s
mesh draw (`Terrain.dll:0x10044ea0`) asks the camera its mode for every draw
item it builds (slot 9, `0x1004570f`). On 2 it takes the camera's colour
(slot 31) and writes over the item's copy of the material:
- **the ambient colour** — the self-light of
  [07-objects](../../07-objects/evidence/materials.md#how-a-material-reaches-the-device)
  — is the camera's colour, its alpha 1 (`0x1004574c`–`0x1004576e`);
- **both textures are none** (`0x10045778`–`0x10045788`), so the texture stage
  gives white and the vertex's colour is the pixel's;
- **the phase** is the shade's `+0x1928`, the one a batch of one texture takes
  anyway (`0x10045792`). `ConfigureTextureAndAlphaBlendModes` makes it 2 where the
  device answers `IsPhaseSupported(2)` (slot 31, `Terrain.dll:0x1004115b`) and otherwise
  the shade's `+0x1924`, which it set to 1 (`0x100410f2`, `0x10041167`–`0x10041179`).
  Phase 2 is `Ngi32.dll`'s records 2 and 3: one stage, `MODULATE(TEXTURE, DIFFUSE)` for
  the colour and the alpha both, the other seven stages off (`0x10034cb0`), or the same
  over two stages, the texture selected in the first and multiplied by the vertex
  colour in the second (`0x10034b30`). Phase 1, record 1 (`0x100348d0`), modulates the
  colour the same way and **selects the texture's alpha alone**. Every one of the three
  also turns the alpha test on, `GREATEREQUAL`, and sets stage 0's three filters to 1
  (*read*, 2026-12-18). So on a device with phase 2 the vertex's alpha reaches the
  pixel and on one without it does not. Here it changes nothing: the vertex's alpha is
  the ambient's ([07-objects](../../07-objects/evidence/materials.md#how-a-material-reaches-the-device)),
  which the line above makes 1, so the figure is opaque under either phase, as openparkan
  draws it;
- the diffuse, the specular, the power and the blend mode stay the material's.

  Under camouflage that material is the floor's, every batch's
  ([07-objects](../../07-objects/evidence/camouflage.md#what-a-camouflaged-machine-wears)), so the
  own panel's figure takes the lights by the floor's diffuse. In training mission 4 it goes
  flat on the pod room's `B_COMP_4G`, whose diffuse is black, and dims on the Teleport's other
  floors (*seen*, [10-sky](../../10-sky/evidence/colour-and-fog.md#the-pod-rooms-figure-is-the-camouflages)).

#### What the lighter does with it

**The shade's lighter then colours each vertex**, as it does every lit batch
(`CShade::ShadeIndexedStrided`, `0x1004df70`,
[11-effects](../../11-effects/evidence/lights.md#what-a-light-does-to-a-surface)):

```
rgb = knee( max( self-light + diffuse × Σ light colour × (−n · d),  scene colour ) )
```

- **The scene colour is a floor, not an addend.** The step at
  `0x1004f225`–`0x1004f23d` is `g_FastProc`'s `+0x50`, handed the vertex's sum,
  the material's ambient and the scene colour. Each of its four builds adds
  the first two and keeps the larger of that and the third, channel by channel:
  `Ngi32.dll:0x100248a0` (`fadd`, `fcom`, `jae`), `0x1001ffc0` (`fcomi`,
  `fcmovbe`), `0x1001bdd0` (`pfadd`, `pfmax`) and `0x1001d980` (`addps`,
  `maxps`). So a node shows its own green over the scene's red and blue, and a
  channel the scene colour is brighter in shows the scene's.
  [11-effects](../../11-effects/evidence/lights.md#what-a-light-does-to-a-surface)
  has the same rule, and what the recordings show is a floor's
  ([below](#the-figures-light-against-the-recordings)).
- **A directional light's direction is used as stored.** The routine dots the
  vertex's normal with the record's three floats and normalises nothing
  (`0x10018311`–`0x1001834a`, `0x10016122`–`0x10016146`): a light whose
  direction is longer than 1 is that much brighter.
- **The knee** is 1 to 1 up to 1, a sixth of it and five sixths up to 7, and 2
  past that; what a channel then has over 1 goes to the vertex's specular, 0.8
  of it, which the device adds after the stage
  ([37-designer](../../37-designer/evidence.md#the-scan-bands)).

#### The seven bits of the draw's flags

**The seven bits of `0x7f0`** (`AniMesh.dll:0x10014b30`, the mesh's draw):

| bit | what it does |
|---|---|
| `0x10` | the mesh's effects are not drawn (`0x10015197`) |
| `0x20` | the mesh's second pass, through its `+0x3c`, is not drawn (`0x10014d2d`): its shadow (*read*) — the pass goes through the shade's interface at `+4`, whose slots 3 and 5 are `CShade::BeginDraw` and `EndDraw` ([03-terrain](../../03-terrain/evidence/water.md#what-the-mirror-draws)) |
| `0x40` | the objects attached to it are not drawn (`0x100151f4`) |
| `0x80` | the level is not picked by distance or by the view (`0x10014bd3`) |
| `0x100` | nothing in this routine: none of its reads of the flags tests it, where they test 1, 8, `0x10`, `0x20`, `0x40`, `0x80`, `0x200` and `0x400` |
| `0x200` | the view's level, mode 2 and the node colours, and the light gather's flags 1 and 4 (`0x10014c0a`, `0x10014d98`) |
| `0x400` | the light gather's flag 2 (`0x10014daa`) |

#### Which lights reach the draw

The mesh begins its batches through the
shade's slot 13 (`Terrain.dll:0x100478c0`) with those gather flags, **once for
the whole draw** (`AniMesh.dll:0x10014dd0`), not once a part:
- **1**: the object's own light manager alone, its interface `0xe`
  (`0x100472e2`–`0x1004759b`). The list is that one manager: the query goes to
  the drawn object, which is the agent's one mesh with every part merged into
  it, and no parent's or part's manager is walked. Without the flag the list is
  every registered manager that lights more than its owner, and the object's
  own.
- **2**: a manager whose owner answers kind 7 is passed over
  (`0x10047633`–`0x10047651`). **Kind 7 is the sky** (*read*,
  [below](#the-sky-is-the-one-object-of-kind-7)).
- **4**: only lights flagged `0x4000000`, where without it only the lights not
  flagged so (`0x10047a66`–`0x10047a81`); and no point light (`0x10047af7`).

So `0x7f0`, gather flags 7, takes **the unit's own lights flagged `0x4000000`
and nothing else**: not the sun's two, not an effect's.

#### The two lights, made twice

A mesh whose agent is of kind 2, 3 or 4 makes
eight directional lights on its own manager each time it is set up
(`AniMesh.dll:0x100070c9`–`0x1000718a`):
- **Six** along ±x, ±y and ±z (the table at `0x10025ef8`, filled at
  `0x10007d70`), flagged `0x80000000` and off. A draw without `0x200` asks the
  agent's parent for six colours, through that object's interface `0x20`, and
  with them turns the six on (`0x1000b480`: the parent is `IGameObject` slot 3,
  `0x1000b4a0`). An agent with no parent, or one whose slot 16 answers −1, asks
  nothing and its six stay off (`0x1000b4b4`–`0x1000b4bf`). **What answers is a building with
  rooms** (*read* 2026-12-23): the light of its glowing faces on whoever stands in it, and anything
  else answers 0
  ([24-motion](../../24-motion/evidence/rooms.md#a-buildings-rooms-light-whoever-stands-in-them)).
  Every draw turns
  them off after (`0x10015153`–`0x1001517f`). A `0x200` draw skips the asking
  (`0x10014db2`), and its flag 4 would pass them over anyway.
- **Two** flagged `0x84000000` and on, their directions (−1, 1, −1) and
  (1, −1, 1), set in space 0, which stores a vector as it is
  ([10-sky](../../10-sky/evidence/day.md#where-the-two-lights-point)).
- All eight are flagged against a specular (manager slot 18 with 0,
  `0x10007187`).

The same set-up then calls `IAnimation` slot 28 on the mesh (`0x10005a00`, called
at `0x1000723b`) with a space, a direction, a colour and a share: 0,
(−1, 1, −1), **(0.25, 0.25, 0.25, 1)** and **0.35**. The first of the two takes
the direction and the colour; the second takes the direction negated and 0.35 of
the colour (`0x10005a7d`–`0x10005b26`). No other call was found: of the calls at
`+0x70`, `iron3d.dll`'s 18, `Terrain.dll`'s 9, `World3D.dll`'s 3, `Behavior.dll`'s
2 and `MisLoad.dll`'s 1 pass other arguments (`Net.dll`, `Ngi32.dll` and
`services.dll` have one each, not read), the control is that sweep finding
`AniMesh.dll`'s own; and the HUD's routine asks no object for interface `0xe`.
`push 0x84000000` is in one module of the install, once: this set-up.

**The set-up runs once for each time the object is attached, and an object in
the game was attached twice** (*read*). That is the second pair.

1. **What starts it.** The mesh's handler takes message 4 two ways
   (`0x10006fed`–`0x10006ff3`). With an argument of 0 it asks its aggregate
   for its interfaces. With any other it works its bounds out, asks the agent's
   kind and makes the eight lights. It keeps no mark of having done so, and a
   new light takes a record of its own unless one was freed (`Terrain.dll`'s
   manager slot 12, `0x100806b0`: a record flagged `0x40000000`, else a new
   one).
2. **Who sends it.** Message 4 comes from the agent's `IGameObject` slot 14,
   which hands its one argument on to each of its components
   (`0x10001a80`–`0x10001b8b`; the mesh's through slot 2 of its interface
   `0x18`, a thunk onto the handler, `0x100075b0`). A building's object hands
   its own slot 14 on to its agent (`Terrain.dll:0x10058670`).
3. **The argument is the game clock.** Each caller passes either 0 or
   `World3D.dll`'s `0x10032a38`, the low word of the clock in milliseconds
   (`SetGameTime`, `0x10005144`; the queue reads `timeGetTime` into it,
   `0x10005250`–`0x1000529d`). So the "second pass" of an attach is the pass
   made with the clock, and it is told from the first only by not being 0.
4. **`CreateObject` attaches once and `AddObjectToGame` again.**
   - `CreateObject` (`0x10007cb0`), once it has loaded the object, calls slot
     14 with 0 (`0x10007d1a`) and then with the clock
     (`0x10007e65`–`0x10007e6e`); every branch between the two meets at the
     second.
   - `AddObjectToGame` (`0x10007ea0`) calls it with the clock once more
     (`0x1000809f`–`0x100080a9`), on every path past its two refusals, a null
     object and a player number of 8 or more.
   - `AddNewObjectToGame` (`0x10008310`), which makes and adds in one, calls it
     with 0 and with the clock, once each (`0x100083e6`, `0x10008580`).
5. **Both scheme builders use the pair.** `ArealMap.dll`'s
   `CreateObjectFromScheme` calls `CreateObject` for the root (`0x1001556a`),
   loads the sub-items, and calls `AddObjectToGame` (`0x10015dd0`);
   `Behavior.dll`'s twin does the same (`0x1001d71a`, `0x1001df80`). The one
   other module that imports `AddObjectToGame` is `Control.dll`, which adds
   what its guns emit (`0x1002a58f`), class 9. `iron3d.dll` has six
   calls of `AddNewObjectToGame`: the sky, class 7; the scenery, class 10, twice;
   a camera, class 5; and class 11 ([22-settings.md](../../22-settings.md)). The
   sixth, `0x100a2322`, makes the landscape, class 1: it pushes 1 where the
   sky's pushes 7 (`0x100a24b2`) and the scenery's `0xa` (`0x100a4331`),
   at `0x100a220f` (*read* 2026-12-05, from the mission load's order in
   [24-motion](../../24-motion/evidence/routes.md#a-tree-or-a-stone-cuts-the-areals-it-stands-on)).

So **every unit and building a mission places or a factory builds holds
sixteen lights: two pairs flagged `0x84000000`, both on, pointing the same two
ways at the same two colours.** The handles the mesh keeps are the second
set's; the first pair is left on with nothing to turn it off. The count goes by
attaches, not by parts: a chassis alone has two pairs, and so has a unit of
three parts or six.

- A model made by `CreateObject` alone has one pair: a model view's
  (`iron3d.dll:0x1009deda`, `0x1009e12c`,
  [37-designer](../../37-designer/evidence.md#the-previews)) and the
  placement ghost's (`0x10057f68`, [32-builder](../../32-builder/)). `iron3d.dll`
  does not import `AddObjectToGame`. Neither draw takes the pair anyway: both
  draw with `0x5f0`, whose gather passes over a light flagged `0x4000000`.
- An object attached in the one millisecond in 49.7 days when the clock's low
  word is 0 would take that pass as a first pass (*derived*).
- All 148 unit models the missions place have a `BTLU` root, kind 4
  (*measured*).

#### The lights turn with the unit

**They turn with the unit.** The gather takes each record through the manager's
slot 7 in space 2 (`Terrain.dll:0x10047ab0`), which copies it and turns the
copy's direction through the placement of the manager's owner
(`0x100802f0`, `g_FastProc` `+0x1c` at `0x100803e4`). So (−1, 1, −1) is in the
unit's own frame: the first light of a pair falls on what looks to the unit's
right, its back and up, **0.25 × (n · (1, −1, 1))** on a white diffuse, at most
0.25 × √3 = 0.43; the second on the opposite faces at 0.35 of that. The own
panel's camera stands behind the unit, on the lit side.

**A whole node's vertex** is therefore, with the two pairs,

```
r = max(diffuse.r × lit, scene.r)        lit = 0.5 × max(0,  n · (1, −1, 1))
g = 0.5 + diffuse.g × lit                    + 0.175 × max(0, −n · (1, −1, 1))
b = max(diffuse.b × lit, scene.b)
```

with n in the unit's frame, and green past 1 whitening the vertex through the
specular.

#### The figure's light against the recordings

*Measured*, at the recordings' own resolution:

| recording | what | recording | as read |
|---|---|---|---|
| Part 6 (`-yNnsqudMzw`), 1:52.5, the hero's own panel | a patch of its back the light does not reach, under a scene colour of (156, 40, 59), the keyframes' at 02:25 of the day | (151, 127, 57) | (154, 127, 58) |
| *Line of Fire* (`9wNogdbFvec`), 143 s, the dummy `l_targ.dat`, a chassis alone | its aim face, under (40, 40, 40): the median over the board | (40, 162, 41) | (40, 162, 40) with two pairs; (40, 145, 40) with one |
| Part 6, 1:52.5, the hero, a chassis and a turret | the figure's median green, and blue's 75th percentile | 219, 151 | 210, 154 with two pairs; 173, 80 with one |

- The first row is the floor: an addend would make the green 167.
- **The dummy has two pairs like any unit** (*measured*). It is a flat board,
  half its area two faces that look along its own +y and −y.
  - **Which face is seen.** The three `l_targ.dat` of Mission 01 are turned
    1.54 to 1.91 rad, so their +y looks back at the hero's start, to within 12°
    of the line. The player shoots from that side, and the target panel's
    camera stands on it. The +y face wears `R_AIM`, the rings.
  - **What it shows.** Only the counter lights reach a face looking along +y.
    On `R_AIM`'s diffuse green of 198 that is 0.5 + 0.776 × 0.0875 = 0.568,
    **145**, for one pair, and 0.5 + 0.776 × 0.175 = 0.636, **162**, for two.
    The recording's board is a flat 162.
  - **The back face under one pair is 162 as well.** It wears `R_RL_06`, whose
    diffuse green is 140, and the main light reaches it: 0.5 + 0.549 × 0.25 =
    0.637, also 162. The two products, 0.136 and 0.137, are a third of a byte's
    step apart, so the 162 speaks for two pairs only because the face seen is
    the aim face.
- A damaged part of the dummy at (140, 59, 38) is the same light on a node at
  about a sixth of its life (*derived*).
- **The hero, a spider and a driven warbot agree** (*seen*). The hero's figure
  is 2.06, 1.98 and 2.03 times as far over its floor as one pair of lights
  would put it (the median green, and blue's ninetieth and ninety-ninth
  percentiles). The same holds on Mission 01's spider `tut1_e1`, a chassis and
  a turret, at 240 s, and on the driven warbot of Part 6 at 48:05, whose
  lightest faces are (155, 252, 156) under a scene colour of (91, 63, 114).
  The number of parts has nothing to do with it: each was attached twice.

*Seen*, Part 6 at 48:05: the figures are mint under the night's violet, red and
blue held at the scene colour's 91 and 114 and green over its node's 127.

### The sky is the one object of kind 7

Status: *read*.

Gather flag 2 passes over a manager whose registered object answers 7 at its
slot 11 (`Terrain.dll:0x10047643`–`0x10047653`). **That object is the
atmosphere, and its manager holds the sun's two lights.**

- **The atmosphere answers 7.** `0x1006faa0` is `return 7`, and it is slot 11
  of the vtable `CAtmosphere`'s constructors install (`0x1009bab0`, at
  `0x1006ed70` and `0x1006f731`). `World3D.dll`'s class table agrees: class 7
  loads through `CreateAtmosphere`
  ([22-settings.md](../../22-settings.md)).
- **It is the only one.** Over the install's modules, a routine whose whole
  body is `return 7`, in the release shape and the debug one, is held in a
  table at two places: this slot 11, and slot 0 of a `Behavior.dll` vtable
  (`0x10035c50`, at `0x10059c60`). The control is `return 1`, which the same
  sweep finds at the landscape's slot 11 (`0x1001f140`,
  [30-turrets](../../30-turrets/evidence.md#what-the-outer-cameras-line-meets)). An agent's kind is stored, 4, 9, 2 or 10 by its
  record's tag, or its parent's (`AniMesh.dll:0x10003174`–`0x100031c5`), and no
  tag gives 7.
- **It owns a light manager.** `CAtmosphere::CAtmosphere`, named by its own
  panic string, makes a `CLightManager` with itself as the owner
  (`0x1006f057`–`0x1006f062`) and keeps it at `+0x174`. A manager with an owner
  hands every query on to it (`0x1007ffe0`), so its interface 6 is the
  atmosphere, and that is what the shade's registry files beside it
  (`0x10046f92`, the third array).
- **The sun's lights are on it.** The constructor hands that manager to the
  routine that builds the sky's parts (`0x1006f197`–`0x1006f1ba`), which makes
  the sun (`0x10069e95`); the sun keeps it at `+8` (`0x1007c7fc`) and makes its
  two directional lights on it (`0x1007cf12`, `0x1007cf2c`).

So **a draw whose gather carries flag 2 takes no sunlight**: a panel's view
(`0x7f0`), the placement ghost (`0x5f0`,
[32-builder](../../32-builder/)), and a part hung on a node of its parent that
carries the bit ([11-effects](../../11-effects/evidence/lights.md#who-takes-no-sunlight)).

## Name and status

Status: *read*, and *seen*.

**Both lines print in `GAME_FONT`** (the game's `+0x10`), each centred in 138
from x 4 on the target panel or 498 on the own:
x = int((138 − width ÷ scale) × 0.5 + x₀).

### A unit's name

**Line one, at y 460, is the unit's name** in grey `0xffc8c8c8`. The name is
the string the unit's behaviour holds (`IBehaviour` slot 41,
`Behavior.dll:0x1000cb50`, `+0xb04`). `iron3d.dll` names each unit through a
slot of its record (`0x10075d50`):

| the record's Type | name |
|---|---|
| `ROBOT_HERO` `0x1020000` | 6230 *"Human"* |
| `0x20000000`, an animal | 6253 *"Animal"* |
| a robot (`0x1000000` set) whose record's `+0x64` answers its query 2 with 0 or less | 6076 *"Tiny Tower"* |
| anything else | `"%s-%d %s"` |

In `"%s-%d %s"`:
- **The three letters** (`0x10076270`):
  - size, from object property `0x201`: T 1, S 2, M 3, L 4;
  - chassis, from `0x207`: F 1, S 2, W 3, T 4, A 5, U 6;
  - class, from Type: B builder, T transport, W warrior, C HQ, H hero;
  - `?` for anything else.
- **The number** is one more than a count the unit's clan keeps (its clan entry
  `+0x734`), raised as each of its units is named — **every** unit, whichever
  string it gets: all four rows of the table jump to the one `inc` at
  `0x10075eb2`. So the hero's *"Human"* counts in the player's clan, an
  animal's in nature's and a *Tiny Tower*'s in its own.
- **The class word** is handed in. It is one of 6200–6205 *"Transport"*,
  *"Builder"*, *"Warrior"*, *"Comm. Center"*, *"Human"*, *"Unknown"*. **The
  unit record's bind passes it** (*read*): the naming routine is slot 1 of the
  record's vtable (`0x100e64d0` + 4), which the bind calls at `0x10074f2b` with
  the word `0x10076490` gives by Type (`0x10074e88`,
  [38-designs](../../38-designs/evidence.md#the-name)). Each class letter
  takes its own word.

Mission 01 fits both properties:
- property `0x201` is the unit's size class (`units.Unit.size_class`);
- property `0x207` is its chassis profile's `ChassisType`: 1 flying, 2 walking,
  3 wheeled, 4 tracked. 5 is a worm's, which no shipped chassis is
  ([28-chassis](../../28-chassis/)).

That gives (*measured*, against what the recording prints):
- `tut1_mf1` MFW, `helic` TFW, `tut1_e1` TSW, the dummies SSW;
- *seen*: **MFW-1**, **TFW-2** (the Ntrl clan's two, in file order), **TSW-1**,
  **SSW-1**.

**The count is seen too.** In the recording of *Outflanking Maneuver* the player never
targets its two towers (every second of its 462 s sampled), but its other units show their
numbers. Its player clan holds the hero and `12wel1`, and the wingman reads
**SWW-2** *"[following]"*: the hero was the clan's first. Its enemy's `12spd1`s
read **TSW-4** to **TSW-6** and its `12wlk1` **SSW-8**, the file's order. The
units the enemy makes in play that it shows read **TSW-12** to **TSW-17**, which
fits the two towers taking 10 and 11; that no unit made in play took them is not
established. *The Field Base* agrees: its builder is **SWB-2** after the hero,
and the five warbots its factory makes **SSW-4** to **SSW-8** after the builder
and the transport.

### Which robots are *Tiny Tower*s

Status: *read*, and *measured*.

The record's
`+0x64` is the unit's `IDeviceManager`, which the *"Dangerous!"* test [below](#the-status-line)
reads too, and its slot 4 with `edx` 2 (`0x10075e1e`–`0x10075e2a`)
is the getter's **id 2, the batteries' capacity**
([14-controls](../../14-controls/evidence.md#the-join-with-the-controller)). Its case
(`Control.dll:0x1002b4e9`) walks the control system's components and, for each
battery (class `0x13`), takes value 0:
- **a value below 0 is answered at once** (`0x1002b519`–`0x1002b524`, stored at
  `0x1002b98c`), true, the negative capacity itself;
- otherwise the sum is answered when it is above 0 (`0x1002b53d`–`0x1002b55e`);
- a sum of 0 or no battery at all answers false (`0x1002b9dc`), and the name
  goes on to `"%s-%d %s"`.

So the query answers 0 or less only for a unit with a **battery of negative
capacity**, which the economy reads as unlimited
([23-economy](../../23-economy/evidence/power.md#a-power-shortage-lowers-efficiency-once-the-batteries-run-down)).
*Measured* over the install (`openparkan verify`):
- of the **374** robot designs under `UNITS`, **17** carry one, and every one of
  them stands on the chassis `R_B_06`, the *Small Tower* L-22w, whose own
  controller lists an unslotted battery of capacity −1 that no fitted part
  replaces; all 17 are walking warriors (Type `0x1008000`, `ChassisType` 2);
- the control: **355** answer above 0, and **2** answer nothing — the target
  dummies `l_targ` and `M_targ`, with no battery, which the recording names
  *"SSW-1 Warrior"* as the rule says;
- of the **267** robots the 29 missions place, **28** are *Tiny Tower*s, in
  seven missions: *Outflanking Maneuver* (2, `12tower`), `CAMPAIGN.02/Mission.02`
  (2), `CAMPAIGN.03`'s missions 1, 3 and 4 (4, 3 and 7), `CAMPAIGN.04/Mission.02`
  (4) and `Multi.05` (6).

**One is seen named.** "Let's Play - Parkan: Iron Strategy, Part 1"
(9_rcJkRzgZQ) has a `12tower` on the target panel at 19:27.5, and it reads *"Tiny Tower"*
(*seen* 2026-12-24).

### A building's name

**A building is named by its Type and its size class** (*read*). The building
record's slot 1 (`0x10033720`, vtable `0x100e5c4c`) calls `0x100338d0` and hands
the string to the behaviour as its name (interface `0x10` slot 42). The routine
asks the behaviour for its Type (slot 14) and for variable `0x201`, the size
class (slot 26), which a building takes from the fourth letter of its root
record's member name: `l` 2, `m` 3, `b` 4, `e` 5
([38-designs](../../38-designs/evidence.md#the-catalogue)). Then:

| Type | size 2 | 3 | 4 | 5 |
|---|---|---|---|---|
| `BUILDING_MINE` `0x80000004` | 6031 *Small Mine* | 6032 *Medium* | 6033 *Large* | — |
| `BUILDING_STORAGE` `0x80000008` | 6036 *Small Warehouse* | 6037 | 6038 | — |
| `BUILDING_INSTITUTE` `0x80000400` | 6046 *Small Res. Center* | 6047 | 6048 | 6049 *Enhanced Res. Center* |
| `BUILDING_PLANT` `0x80000010` | 6051 *Small Factory* | 6052 | 6053 *Large Factory* | — |
| `BUILDING_RUINE` `0x80002000` | 6061 *Ruins* | 6062 | 6063 | 6064 |
| `BUILDING_BRIDGE` `0x80001000` | 6066 *Bridge* | 6067 | 6068 | 6069 |
| `BUILDING_MAINTELEPORT` `0x80000200` | 6071 *Teleport* | 6072 | — | — |

and by Type alone: the generator 6041 *Small Generator*, the outpost
(`0x80000040`) 6056 *Small Outpost*, the towers 6077 *Light Tower* and 6083
*Heavy Tower*, the bunkers 6086, 6092 and 6098 *Small*, *Medium* and *Large
Bunker*. A size the table has no string for (—), or any other Type, is 6205
*Unknown*. The ruins', the bridges' and the teleports' strings read the same at
every size.

*Measured* over the 29 shipped missions: all **167 of 167** placed buildings get
a string, none *Unknown* — 47 Small Generators, 5 each of the three mines, 4
Small Warehouses, 10, 2 and 16 Small, Medium and Large Factories, 6 Small
Outposts, 4, 1 and 4 Small, Medium and Enhanced Res. Centers, 5 Teleports, 19
Bridges, 3 Ruins, 19, 5 and 1 Small, Medium and Large Bunkers, and 6 Light
Towers. The 4 Enhanced Res. Centers are `fr_e_inst`.

### The status line

**Line two, at y 469**, is left empty for the hero (Type, record `+0x2c`) and
for a building (its object's slot 11 answering 3). Otherwise:
- **A unit of the player's clan** (record `+0x24`) gets `"[status]"` in the same
  grey. The status is the head order's string from 6180–6197
  ([31-packages](../../31-packages/evidence/orders.md#the-orders)), and *"no order"*
  with none. *Seen*: *"[no order]"*, *"[following]"*, *"[searching]"* under
  MFW-1 once captured.
- **Any other unit** with a component whose value `0x400` is above 0 and whose
  value 6 is at least 10,000 gets 6255 *"Dangerous!"* in red `0xffc80000`
  (`0x100766f0`). The values are `IDeviceManager`'s (the record's `+0x64`,
  slot 6, `Control.dll:0x1002bb40`): `0x400` is the life left in the device's
  node over its maximum, the value the boarding test reads as property `0x52`
  ([39-boarding](../../39-boarding/evidence.md#the-turrets-life-is-its-bodys-node-1)),
  so the device must not be shot off; value 6 is a class-2 gun's `+0x174`, the
  damage of the last round it made
  ([13-control](../../13-control/README.md#what-isnt-known)); heavy rounds are 10,000 or
  more ([29-weapons](../../29-weapons/)).
  *Seen* in "Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw, 13:44):
  C03 M02's raider, two winged SSM launchers of 60,000 a round, reads
  *"MWW-4 Warrior"* over *"Dangerous!"* in red.

## The distance, and the frame round the target

### Distance

Status: *read*.

**The value** is the straight-line distance in 3D, from the driven unit's sphere
centre (interface `0x18` slot 9) to the target's: the same sphere's for anything but
a building, whose node sphere is asked, interface `0x20` slot 3
(`0x100413f4`–`0x10041441`, `0x10041475`).
- The own panel passes 0, and a flag that leaves the readout out (`0x1004252c`).
- **Only a distance above 0 is printed** (`0x1004256e`). The box it goes in is drawn on the target
  panel whatever the distance (`0x10042569`).

**How it is drawn.**
- `targeter_range` goes at (108, 440)–(147, 456).
- The text is the distance rounded to the nearest whole number (`0x1004258d`), a space, and string 6178 *"m"*.
  So anything above 0 and up to half a metre would print *"0 m"*.
  It is in `GAME_FONT` and green `0xff00ff00`, centred in 31 from x 112, at
  y 444.
- *Seen*, "training mission 1" at 30 frames a second: *"2 m"* at 203.8 s, the least in that recording, and 5, 6, 7, 8 and 9
  from 204.2 to 204.6 s. At the video's size the 8 is easily taken for a 0. No *"0 m"* was found, there or
  in "training mission 4" looked at every 4 s.

### The frame around the target in the world

Status: *read*.

It is drawn by the target panel only (`0x10041497`–`0x100416f9`), in the colour of the
rule in [25-sensors](../../25-sensors/evidence.md#how-the-game-colours-what-it-marks).

**Where it is.**
- The target point is projected through the main camera (`0x100cd1a0`), and
  its (x, y) is divided by the display scale.
- **When the projection fails** the frame's clock restarts (`+0x2c4` = now).
- **A target whose owner word reads `0xfffe`** gets no frame.

**How big it is.** The scale is s = (record `+0x10` ÷ `+0x14`) ÷ distance ×
radius:
- × 2 for an object of class 4, a unit, × ⅔ otherwise;
- **s below 0.025 is held to 0.025** (`0x10041506` stores
  `0x3ccccccd`, the 0.025 it was compared with), and s above 1.1 is held to 1.1;
- the radius is of the sphere the distance goes to: a building's node sphere, any
  other object's own (`0x100413f4`–`0x1004144b`), or 0 for an object without interface `0x20`.
- **The record's two words are the driven unit's field of view** (*read* 2026-12-13):
  the record's first update asks its camera for its field (interface `0x12` slot 17)
  and stores it in both (`0x1007599b`, `0x1007599e`), and the zoom steps `+0x14` between
  0.2 and `+0x10` ([30-turrets](../../30-turrets/evidence.md#the-zoom)). So the ratio is 1 unzoomed, and the frame
  grows with the zoom as its target does.
- *Seen*: at 400 s of "training mission 4" the Teleport's frame is 146 pixels of 960
  wide, with *"127 m"* under the panel: a half-side of 48.7, where 200 × ⅔ × 46.24 ÷ 127
  is 48.5, 46.24 being the teleport's node sphere. At 404 s it is 264 wide at *"70 m"*:
  88.0 against 88.1. On Mission 01's `l_targ` at 146 s it is 44 pixels wide at
  *"149 m"*, 14.7 against 14.0 for its own sphere of 5.22 and 16.5 for its node sphere.

**How it is drawn** in the rule's colour, through `getGUIServer` slot 3:
- **Steady:** a square of half-side 200·s about the projection.
- **For its first second** after the clock restarts it eases, with e = 1 −
  elapsed:
  - the centre is the projection moved (320 − x, 240 − y) × e toward the
    screen's middle;
  - the half-side is 200 × (s + (1.1 − s) × e).

  So it closes from a 440-pixel square at (320, 240).
