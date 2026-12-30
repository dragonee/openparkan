# History

## Closed on this page

- **Q:** **The lake's brightness.**

  **A:** *measured*: it is the read's (at the end).
  Phase 10 multiplies the reflection by the lit
  colour, so the water can be no brighter than what it reflects but for what
  the shade moves into the specular: a lit channel past 1 adds up to 0.8 of
  itself after the texture
  ([10-sky](../10-sky/evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)),
  which is one way a lake under a lifted sun comes out brighter than its sky
  (*derived*, and not checked against the recording's (162, 248, 253)). Or
  that machine did not draw phase 10 (its record needs capability `0x1`).
  *Narrowed* 2026-12-17: under `REFLECTION`, which an ini without an `EMBM`
  line runs, the lake is nine tenths of the mirrored scene and a tenth of
  `WATER`, with `WATER_M`'s microtexture doubled over that
  ([A liquid's microtexture](evidence/water.md#a-liquids-microtexture)): a
  channel comes out brighter than the sky it mirrors wherever `WATER_M`'s
  texel by its lit colour, (99, 212, 255) by the lights, is past 127, which
  favours green and blue (*derived*). Not computed for the recording's moment.
  *Narrowed* 2026-12-18: that machine ran `REFLECTION`
  ([What the recording shows](evidence/water.md#what-the-recording-shows)), so the
  phase-10 bound does not apply. `WATER_M`'s texture is `WATER0.0`, 64 × 64,
  its mean (181.5, 180.6, 183.2) (*measured*): over a mirrored sky of the
  recording's (174, 167, 215), the lake's green 248 wants the microtexture's
  lit green at about 0.8, which is 0.71 by `WATER_M`'s 212 at lights summing to
  about 1.4, and red then comes to about 120 against the recording's 162
  (*derived*).

  **Q:** The lights at that moment were not computed, and the engine
  draws no `REFLECTION` to compute them through.

  **A:** **Computed** 2026-12-18,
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
    ([10-sky](../10-sky/evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)); `WATER`'s
    one entry, (77, 106, 255), the same;
  - *a texture's channel*: `WATER0.0` to `WATER9.0` average (181 to 182, 180 to 181, 183),
    grey, and the pass's blend, `DESTCOLOR`/`SRCCOLOR`, takes no alpha;
  - *the fog*: the microtexture's pass is fogged toward 127 grey, which pulls all three
    channels toward the doubling's neutral alike — enough of it to bring red to 0.9 brings
    green's 1.45 down to about 1.0, where the recording keeps it — and the liquid's tenth
    toward the fog colour, (173, 167, 215), no redder than the sky;
  - *the mirror's own colour*: under `REFLECTION` the mirror is the dome and the bodies
    without the sky's fog quad
    ([10-sky](../10-sky/evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)), the sky the
    recording shows above the lake, which is what was put under the doubling.

  So the read's 0.7 is `WATER_M`'s red by the light,

  **Q:** and what keeps the recording's at 0.9 is
  outside what is read here: the recording machine's device or its capture (*not
  established*).

  **A:** and **so is the recording's** (*measured* 2026-12-20). The 150-s frame is
  lit by a target's explosion: the lake leaves its colour for 0.57 s three times between 147.77
  and 151.30 s, its red rising by 29 to 43 and the island's ground turning orange with it, while
  the sky stands still, and the recording plays `aim_exp`'s `Exp_anl_06.wav` 0.14 s into the
  window that holds 150 s. In the 276 unlit frames from 148.43 to 158.87 s the open water is
  (115–129, 212–228, 239–249), its red 0.66 to 0.72 of the sky's and its red over its green 0.53
  to 0.57, where the read gives (123–134, 228–255, 255), 0.69 to 0.75 and 0.52 to 0.53; lit it
  reaches 0.90. The video lifts no red — the target panel's green dummy is (40, 162, 41) against
  the read's (40, 162, 40) — and the game sets no gamma ramp
  ([The lake's red at 150 s](evidence/water.md#the-lakes-red-at-150-s-is-a-targets-explosion)).

- **Q:** **How the recordings' machine draws a liquid**

  **A:** *read*, and *narrowed*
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
  ([How a water face draws](evidence/water.md#how-a-water-face-draws)). That would put
  the lava's own surface and the mirrored scene in one frame, which is what
  the recording shows, and the reflection camera is such a camera
  ([`CShade +0xbcc`](README.md#what-isnt-known), below). **The number does not close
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
  ([What the mirror draws](evidence/water.md#what-the-mirror-draws)); the
  recording shows both. Not found: the step between the filing and the device
  that lets the two share the frame, and which mode the recording's machine ran.
  **Read**: the step is the cell draw's own. For the mirror's camera, in either
  mode, a liquid's item has its ambient alpha overwritten with 0.1 and its
  blend mode with 4, `SRCALPHA`/`INVSRCALPHA` (`0x100447d9`, `0x100447e6`), and
  the 1815 liquid faces carry stream 14 at 1.0 on all their corners, so the
  mirror holds nine tenths of what the liquid mirrors
  ([How a water face draws](evidence/water.md#how-a-water-face-draws)). Under `REFLECTION`
  the mirror's liquid also takes its microtexture, `LAV07.0` for the lava,
  doubled over it `DESTCOLOR`/`SRCCOLOR` (`CShade+0x1930`;
  [A liquid's microtexture](evidence/water.md#a-liquids-microtexture)), and
  an ini with no `EMBM` line runs `REFLECTION` (`iron3d.dll:0x10005513`, the
  default `"error"`, through `atol` at `0x100b4730`). *Derived* from the
  engine's own mirror at the two stretches measured
  ([What the mirror draws](evidence/water.md#what-the-mirror-draws)) — its
  pixel over the lit colour, (180, 26, 40) and (191, 32, 44), a tenth of
  `LAV00.0` by that colour over nine tenths of it, then doubled through
  `LAV07.0`'s mean by `ENV_NLAVA_M`'s lit (1, 1, 0.25) — `REFLECTION` gives
  about (238, 4, 0) and (251, 5, 0) with `LAV07.0`'s cells plain in it, where
  `REFLECTION_SHIFTED` gives (115, 5, 10) and (122, 5, 11) and no texture of
  the lava's own at all; the recording has (208, 7, 4).

  **Q:** Left: which mode that
  machine ran. The lava's numbers and cells and Mission 01's mirrored smoke
  favour `REFLECTION`, and Mission 01's soft, streaked image
  `REFLECTION_SHIFTED`
  ([What the recording shows](evidence/water.md#what-the-recording-shows)); *not
  established*.

  **A:** **Measured** 2026-12-18: `REFLECTION`, on both series'
  machines. Mission 01's recording mirrors the hero's rounds bursting on a
  target at the shore (148.3 s), which are a round's and a unit's, classes 9
  and 4, that `REFLECTION_SHIFTED`'s mirror leaves out and `REFLECTION`'s takes
  (`Terrain.dll:0x10081544`–`0x1008157f`, `0x10081518`–`0x10081542`), the
  island's cliff, which both take, its control; and the Let's Play's C03 M01
  shows the lava's own texture and its mirror in one frame, at a red past what
  `REFLECTION_SHIFTED` can give
  ([What the recording shows](evidence/water.md#what-the-recording-shows)). So those
  machines' `Iron_3D.ini` sent `EMBM` as 0, or had no `EMBM` line.

  **Q:** The engine
  draws `REFLECTION_SHIFTED` alone, as this install's ini has it; drawing
  `REFLECTION` as well, behind a switch a player sets, is not done.

  **A:** **Done**
  2026-12-23: the *EMBM* row of the video options picks between the two
  ([43-shell.md](../43-shell.md#the-video-options)), and the lava comes out as the
  recordings' under `REFLECTION`
  ([Both modes drawn](evidence/water.md#both-modes-drawn-beside-the-recordings)).

- **Q:** **The microtexture on a liquid drawn without its reflection.** A water face
  skips the one-pass second stage (`0x1002b49d`) and takes the microtexture
  in passes of their own, within 260 units of the eye over the field of view
  and at an alpha of at most 0.3 (`0x1002b512` on, the 0.3 at `0x1004f065`);
  those passes were not followed, and the engine draws none.

  **A:** **Read**: one
  item over every triangle of the liquid's batch, the twin material whole lit
  by its own colours, blend mode 5, `DESTCOLOR`/`SRCCOLOR` — twice its colour
  times the liquid — with the depth test and no depth write, fogged toward
  127 grey, in the layer after the liquid's (`0x1002b5f3`, `0x1002b8da`,
  `0x1002b9e6`, `0x100412b3`). The 260 and the 0.3 are the ground's own passes
  on a device without render phase 9, and a liquid's take neither. The engine
  draws it with reflections off
  ([A liquid's microtexture](evidence/water.md#a-liquids-microtexture)).

- **Q:** **What the pass flags `0x120` leave out of the reflection**

  **A:** **read**:
  two draws test them. `0x20` keeps the mesh's shadow out
  (`AniMesh.dll:0x10014d2d`, `CShade::BeginDraw` and `EndDraw` through the
  shade's interface at `+4`), and `0x100` keeps a building from marking the
  camera as in a room (`Terrain.dll:0x100599df`) and from drawing the cells its
  portals name (`0x10059abb`). What leaves the most out is the mirror's object
  mask: `REFLECTION_SHIFTED`'s is classes 1, 3, 7 and 10, `0x48a`
  (`0x10081544`–`0x1008157f`), so no robot, no round and none of their sprites
  is in the mirror, where a building, a tree and a stone are, with theirs
  ([What the mirror draws](evidence/water.md#what-the-mirror-draws)).

- **Q:** **The liquid in its own reflection.**

  **A:** **read**. The mirror's camera
  never sets its under-water flag (`0x10046658`–`0x1004666e`), so it draws the
  liquid's faces **wherever the eye stands**, in group 1's layer 1 under
  `REFLECTION_SHIFTED` and layer 12, pass type 5, type 2's draw
  (`0x10032940`), under `REFLECTION`.

  **Q:** Not read: what keeps a liquid's own face
  out of its mirror, or lets what it mirrors through.

  **A:** The cell draw gives the
  mirror's liquid an alpha of 0.1 and blend mode 4, `SRCALPHA`/`INVSRCALPHA`
  (`0x100447d9`, `0x100447e6`): the mirror holds a tenth of the liquid over nine
  tenths of what it mirrors, as Mission 01's and C03 M01's recordings show. The
  engine draws it so
  ([What the mirror draws](evidence/water.md#what-the-mirror-draws)).

- **Q:** **Culling in a mirrored frame.**

  **A:** **nothing is culled, in any frame.**
  The cull mode is set only by `Ngi32.dll`'s three draws, `NONE` where the
  draw's flags carry 4 (`0x1000748f`, `0x1000764f`, `0x10007793`), and every
  draw of the ground, the water, a mesh, the sky and a sprite carries it; no
  module, phase record or blend record sets render state 22
  ([Nothing is culled](evidence/water.md#nothing-is-culled)). The mirror's transform is a
  mirror, but there is no cull mode for it to turn round.

- **Q:** **How the water blends.**

  **A:** it does not: the `REFLECTION_SHIFTED`
  surface sets blend mode 0 outright at `0x1002cdd0`, and the ordinary ground
  takes mode 0 from `CShade+0xbf4`, so nothing under a lake shows through
  ([The ground draws opaque](evidence/water.md#the-ground-draws-opaque)).

- **Q:** **How far the bump displaces.**

  **A:** *narrowed*: the game sets stage 0's
  bump matrix to 0.01 on its diagonal and 0 off it, the luminance pair to 1
  and 0, from the water's pass (`0x1002cd1e`–`0x1002cd66`) through the phase
  setter (`Ngi32.dll:0x100087b1`–`0x10008887`), and makes the bump map `V8U8`,
  du in the low byte (`0x10007ee0`–`0x10007ef1`, the format's words at
  `0x10034654`) ([How far the bump displaces](evidence/water.md#how-far-the-bump-displaces)).
  Left: what a signed byte stands for on the device, 64 ÷ 127 or 64 ÷ 128 for
  the largest du, which the binary does not say — 0.04 units apart across
  Tut_1's box.

- **Q:** **`CShade +0xbcc`.**

  **A:** **it is the drawing camera's mode, and it is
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
  ([10-sky](../10-sky/evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).


  **Q:** Not read: who calls slot 14, and with what.

  **A:** **Read**: for the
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

- **Q:** **What a basement builder's piece is, and where the band is
  triangulated.**

  **A:** **read**: a piece is one triangle of a quad-edge
  constrained Delaunay triangulation; the band is the triangulation of the ring
  between the outer contour, cut at every landscape edge it crosses, and the
  inner ring, and a cut face keeps exactly its part outside the outer contour
  in its own texture pair
  ([The pieces are triangles](evidence/building-sites.md#the-pieces-are-triangles-of-a-constrained-delaunay-triangulation)).

## Closed from the queue

### Sky and rendering

- **Q:** [M1] Whether water draws see-through

  **A:** closed 2026-09-18: **opaque**, and the engine was
  already right. A mesh batch takes its blend mode from its material's flags byte through `CShade`'s
  translate table, but the ground does not: the ground surface takes `CShade+0xbf4`, which its init
  fills from translate index 0 — mode 0, `ONE`/`ZERO`, no blend and no alpha test — and the
  `REFLECTION_SHIFTED` water surface writes mode 0 outright. Measured over all 275882 faces of the 33
  maps, `WATER` (1006 faces on 7 maps), `WATER_BOT` (2015) and every `L*` ground material carry flags
  byte 0. The control is the 2624 `ENV_NLAVA` faces, whose flags byte 4 *does* ask for
  `SRCALPHA`/`INVSRCALPHA`: they draw opaque anyway, because the ground draw never looks
  ([03-terrain](README.md)).

- **Q:** [M10] Whether a cull mode changes for the mirrored reflection frame

  **A:** closed 2026-12-05,
  read, a negative with its control, and the engine was wrong in both frames: **the game culls
  nothing.** Render state 22 is set in four places, all in `Ngi32.dll`: the render's three draws
  (slots 18, 8 and 27, at `0x1000748f`, `0x1000764f`, `0x10007793`) set `NONE` when their flags
  carry 4 and `CW` when they do not, and the text draw sets `NONE` (`0x10007b66`). Of 1221 calls
  through `+0xc` and 140 through `+0x50`, 7 have 22 nearby; the control, the same sweep asked for
  state 152, finds exactly the reflection draw's two `CLIPPLANEENABLE` sets; and no phase record or
  blend record names 22. Every world draw carries 4 — a landscape item `0x414`
  (`Terrain.dll:0x10044627`), group 0's pass a literal 4 (`0x1003e6fc`, `0x1003ee66`), a mesh batch
  `0x404`, the sky `0xc`, 4 and `0x14`, a sprite 4. The engine culled the ground's back faces in the
  scene and its front faces in the mirror; all three ground pipelines now cull nothing, and 2092 to
  2798 of Tut_1's 307,200 pixels move, in the lake along its near shore. *Coordinator re-read*: `and
  al, 4; neg al; sbb eax, eax; add eax, 2` at `0x1000748f`
  ([03-terrain](evidence/water.md#nothing-is-culled)).

- **Q:** [M10] What the reflection camera's pass flags `0x120` leave out

  **A:** closed 2026-12-05, read
  and measured, its landscape half narrowed into the liquid's line. `0x20` drops a mesh's second
  pass (`AniMesh.dll:0x10014d2d`), through the shade's interface at `+4` (vtable `0x1009b15c`), whose
  slots 3 and 5 are `CShade::BeginDraw` and `EndDraw` — **the robot's shadow**, which docs/35 had
  *inferred*; `0x100` keeps `CBuilding::Render` from giving a camera in a room its `0x200`
  (`0x100599df`) and from draining the portal queue (`0x10059abb`). The control: a sweep of every
  vtable slot-11 draw that ends `ret 0x10` finds these, the landscape's and the atmosphere's, and
  nothing else that reads a pass bit. **Bigger than the flags**, the buffering camera's object mask
  (`CBufferingCamera::GetObjectMask`, `0x100830b0`) takes every class for camera types 0 and 1 and,
  for type 2, `REFLECTION_SHIFTED`, classes 1, 3, 7 and 10 alone (`0x48a`, `0x10081544`–`0x1008157f`),
  which the mesh draw tests before its nodes, its shadow and its effects (`0x10014ccc`): the
  install's mirror holds no robot and no round. The engine now leaves both out of its mirror, Tut_1's
  island targets losing their streaked images (5498 and 2636 pixels in two frames). **This corrects
  docs/03**: the mirror camera never sets its under-water flag (`0x10046658`–`0x1004666e`), so it
  draws the liquid's own faces wherever its eye stands, not the beds alone under a liquid; drawn so,
  the liquid covers what it mirrors, and the engine keeps it out as a stand-in on the recordings'
  word. *Coordinator re-read*: the four table entries ORed into `+0x2a8`, 2, `0x80`, 8 and `0x400`
  ([03-terrain](evidence/water.md#what-the-mirror-draws)).

- **Q:** [M10] How far the water's bump map displaces its lookup

  **A:** narrowed 2026-12-05 to what no
  file of the game's holds, and the engine was right. The water surface writes its pass's six words,
  `EMBMCoeff00`, 0, 0, `EMBMCoeff11`, 1.0, 0 (`Terrain.dll:0x1002cd1e`–`0x1002cd66`); the pass start
  copies them to `0x100a5d10` (`0x1003d8bf`), and `Ngi32`'s phase setter sets stage 0's states 7–10,
  22 and 23 from them (`0x100087b1`–`0x10008887`). The map is `V8U8` — `CShade` makes it with flag
  `0x800000` (`0x10042619`), format 88, `DDPF_BUMPDUDV` — with du in the low byte (`0x10049341`). So u
  moves by 0.01·du, as the engine has it. Whether the device takes a signed byte as 1 at 127 or at
  128, 0.04 units across Tut_1's box, is the device's, and stays a stand-in. Docs/02's formats 88 and
  556 are answered with it, 556 being `L6V5U5`, which nothing asks for
  ([03-terrain](evidence/water.md#how-far-the-bump-displaces)).

- **Q:** [M10] What the water's mirror draws that the engine's does not

  **A:** closed 2026-12-17, read
  and measured, and the engine was wrong; one case narrowed into a line of its own. The mirror runs
  the sky's `0x800` pass, so it draws the nebula, the gradient over it and the clouds from the
  mirrored eye, where the engine drew the gradient alone; and it draws the liquid itself, a tenth of
  it over nine tenths of what it mirrors, for the cell draw sets the mirror's liquid item to an
  ambient alpha of 0.1 and blend mode 4, `SRCALPHA`/`INVSRCALPHA` (`Terrain.dll:0x100447d9`,
  `0x100447e6`), and all 1815 liquid faces at the fine level carry stream 14 at 1.0 on all 5445 of
  their corners (503 `WATER` faces on 7 maps, 1312 `ENV_NLAVA` on 4). The scene's camera never takes
  that write: under `REFLECTION_SHIFTED` it is turned past it (`0x1004478d`–`0x100447af`), and under
  `REFLECTION` it never reaches it (`0x1004449b`). Under `REFLECTION_SHIFTED` the mirror files its
  sprites in layer 6 and its see-through batches in layer 5, after the liquid in layer 1, whose
  depth hides every depth-tested sprite, so the engine's mirror with no sprite in it is right but for
  bit 8's, queued. A mirrored sprite's level is cut from the 256 square at 256 ÷ the field pixels a
  radian (`0x1001ff65`–`0x1001ff95`, the field the scene camera's, `0x10083ee5`–`0x10083efc`), 197
  through the hero's 1.3, so a building's 5 m effect sphere goes past about 98 m. The engine's mirror
  now draws the sky's three layers and the liquid at 0.1, depth-tested and written, after the solid
  batches: C03 M01's lava at briefing time 38 s goes from (150, 18, 21) and (136, 11, 16) to
  (115, 5, 10) and (122, 5, 11), Mission 01's lake at 91 s from (36, 38, 78) to (35, 36, 74). This
  **closes the stand-in of 2026-12-05** that kept the water out of the mirror on the recordings'
  word: the read now lets the mirrored image through (`5344097`;
  [03-terrain](evidence/water.md#what-the-mirror-draws)).

- **Q:** [M10] The microtexture on a liquid drawn without its reflection

  **A:** closed 2026-12-17, read,
  and **the line's premise was wrong**: the "within 260 units of the eye over the field of view, at
  an alpha of at most 0.3" belongs to the ground's own microtexture passes on a device without render
  phase 9, not to a liquid. A liquid's microtexture is one item of its own (`0x1002b470`, which a
  liquid enters at `0x1002b49d`): every triangle of the batch, with no distance test (`0x1002b5f3`)
  and no fade (`0x1002b8da`), in the twin material whole, `WATER_M` or `ENV_NLAVA_M`, lit by its own
  colours, blended by `CShade+0x1930`, translate index 4, mode 5, `DESTCOLOR`/`SRCCOLOR`
  (`0x100412b3`–`0x100412ce`) — twice the microtexture times the liquid under it — depth-tested and not
  written, fogged toward `0xff7f7f7f`, in the layer after the liquid's. `REFLECTION_SHIFTED` clears
  its flag for a liquid in every camera (`0x1004480e`). **docs/03's table had `+0x1930` at index 1,
  mode 4**; it is index 4, corrected where it stands. The engine drew none; with reflections off it
  now draws the twin as a `Dst`/`Src` pass of its own, and C03 M01's lava comes out (159, 1, 1) and
  (155, 3, 3) with `LAV07.0`'s cells in it, the (155, 1, 0) docs/03 had worked out for the texture
  doubled through its twin (`5344097`;
  [03-terrain](evidence/water.md#a-liquids-microtexture)).

- **Q:** [M12] How a building made in play is drawn, and whether the landscape's drawing is cut under
  it

  **A:** closed 2026-12-17, read, and the engine was wrong. There is one insertion and one way in:
  `CLandscape::PlaceBuilding` (`Terrain.dll:0x1000df10`) stands only in `ITerrain`'s vtable, slot 3
  (`0x1009a444`), called by action 20 as each building is made — by the mission's loader, `bcreate`,
  or a construction sphere's code 0 — and the insertion has the one caller, `0x1000e3ce`. In it the
  new corners and faces go to `CLadnscape::Patch()` (`0x1001e580`, from `0x10014518`) and the cell's
  draw order is rebuilt (`0x10064770`, from `0x10013f20`), once each, with no test of loading or
  playing. So the drawing is cut and the footing laid under a building made in play as under a placed
  one. The engine cut only the ground queries under a made building; it now lets the cut into the
  drawn landscape and lays the footing as each one is made, and as a load brings buildings back, pinned
  by an install test. The stand-in's "without a lightmap" was already wrong: node models carry their
  page, `fr_b_plant_00.0` on the Large Factory's. What stays a stand-in, read since and in the
  README's second table: the drawing cuts by a mask under its apron, and `bcreate`'s set-down is taken
  over the landscape uncut (`35cef19`;
  [03-terrain](evidence/building-sites.md#placing-a-building-cuts-the-landscape)).

- **Q:** [M14] What lights a building's footing

  **A:** closed 2026-12-17, read and measured against the
  recording, and it **overturns the premise of 2026-12-13** that a footing corner's zero normal
  leaves its band at the scene colour. The zero is a mark, which the basement builder writes and the
  piece builder too (`0x1000c124`); once the faces are linked, the insertion walks its vertex list
  (`0x100135e1`–`0x10013b94`), and a corner whose normal unpacks to exactly zero takes the sum of the
  normals of every new face at it, made unit (`g_FastProc` slot 13, `0x10013b16`) and packed by 127
  (`0x10013b38`; the coordinator read the 127.0 at `0x1009a1ec`). Which faces share a corner is the
  builder's matching: by place within 0.01, the UV words and the blend — **not the height**, as
  docs/03 had it, corrected where it stands — and each face's UV is written from its own lowest whole
  tile (`floor` at `0x1008e260`, `0x1000d346`–`0x1000d4fd`), so faces in different 15.15-unit tiles
  keep their own normals where they meet. 0 of the 299,450 shipped landscape vertices carry a zero
  normal, and bit `0x100` plays no part. On Tut_3's briefing at 54, 72 and 79 s the tile-aware read
  comes within 3.46, 4.46 and 4.42 of the recording on the pixels the variants change, the old face
  normal 3.27, 4.61 and 4.34, a footing lit smooth 3.77, 5.31 and 4.82: the measure rules smooth out
  and does not part the other two. The engine now takes the tile-aware sums (`basement::band_facets`),
  and its stand-in and README row are gone (*corrected 2026-12-18*: the match compares the pair at
  `+0x18` too, which the stack fills, so within a tile a corner shares only with the corners its own
  triangles hand the same place, and an apex with none; the tile-wide sums are a stand-in again, below).
  What the uninitialised UV pair at `+0x18` holds is queued
  (`35cef19`;
  [03-terrain](evidence/building-sites.md#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner)).

- **Q:** [M10] Which reflection mode the recordings' machine ran

  **A:** closed 2026-12-18, measured:
  **`REFLECTION`, on both series' machines**; the lake's brightness under it narrowed into a line of
  its own. What parts the two modes in a frame is the mirror camera's object mask:
  `REFLECTION_SHIFTED`'s camera, type 2, takes classes 1, 3, 7 and 10 alone
  (`Terrain.dll:0x10081544`–`0x1008157f`), `REFLECTION`'s, type 1, every class
  (`0x10081518`–`0x10081542`), and a mesh whose class the mask leaves out draws nothing, its effects
  with it (`AniMesh.dll:0x10014ccc`). In training mission 1's recording (9wNogdbFvec) at 148.3 s the
  lake mirrors two dark bursts over the island's shore, the water under the shore's edge (26, 31, 60)
  against open water's (137, 220, 241): the hero's rounds bursting on a target, the autocannon
  counting down from 482 to 467. A round's hit plays on the round's manager, class 9, and a target's
  end on the target's, class 4, and only the type-1 mask takes either. The control is the island's
  cliff, landscape and class 1, mirrored at 240 s in the same recording, which both masks take. In the
  Let's Play (Part 5, PfAg6zSe-yM, 86 s), another machine, the lava shows its own texture plainly at
  (232, 13, 4) and (225, 11, 5) with the plant's stem mirrored in it, which only `REFLECTION` draws,
  its red past the about 124 `REFLECTION_SHIFTED` can reach (*derived*); no unit or round was found
  mirrored in that series. The engine still draws this install's own ini mode, `REFLECTION_SHIFTED`,
  and no switch draws the other (`81011a0`;
  [03-terrain](evidence/water.md#what-the-recording-shows)).

- **Q:** [M10] Whether the water's mirror ever shows a sprite that goes without the depth test

  **A:** closed 2026-12-18, read and measured: **it can**, in a band at the shore. The engine's ground was
  wrong and is fixed; its mirror still draws no sprite. The landscape's segment test is one-sided but
  for a face whose flags word carries `0x08`, which it tests again with the segment's ends swapped
  (`Terrain.dll:0x1001dd56`–`0x1001ddd5`; the coordinator re-read the `and ecx, 8` at `0x1001dd59`),
  and the bit is on all 3630 water faces and on none of the 266,150 ground and 6102 bed faces. So from
  the mirrored eye, under the ground, a tested point is hidden when its line crosses the water plane
  over water and in view when it crosses off the water, and a sprite in view is drawn whole over the
  liquid and shows where it reaches past the shore. The answer is the instance's for a manager tick,
  kept in `+0xa0` bit 3 (`Effect.dll:0x10007f92`) and asked again only once the clock passes, so the
  first camera to draw an instance answers for every draw of that tick: under `REFLECTION_SHIFTED` the
  mirror, the frame's first draw. On the 11 liquid missions the placed buildings, trees and stones
  start 1978 effects and none carries bit 8; the control is the units of the same missions, 141 of
  whose 670 do. A tree's own explosion does (`exp_tree`, `exp_tree_30`, `exp_leaf`, three bit-8
  emitters each), on the tree's own manager, class 10, which the mirror takes. The engine's ground
  took the water one-sided; its sheet is now struck from either side (`landmesh::FLAGS_TWO_SIDED_BIT`,
  `Ground::segment_over`), pinned by a unit test and a `verify` check, so a line from under a lake
  stops on its sheet. Drawing the sprite waits on explosions filed on the exploding object's manager,
  where the engine files every `.exp` as the world's, and the row moves to *Read since*. What the
  mirror's answer does to the scene's own draw is queued (`19f85bb`;
  [03-terrain](evidence/water.md#a-sprite-that-goes-without-the-depth-test)).

- **Q:** What a footing face's second UV pair holds

  **A:** closed 2026-12-18, read, and it **corrects the
  closing of 2026-12-17** above, where it stands: the engine's tile-aware sums are a stand-in again.
  The pair at `+0x18` is the corner's stream 18, the microtexture's coordinates, which Patch hands on
  (`0x10014499`) and the basement builder never writes, so it holds what the stack leaves at the
  builder's depth: for a triangle's apex the address of the quad-edge it is handed by (`0x10002ef6`),
  for its second corner its own site's address (`0x10002df7`), and for its first the y of the first
  corner of the last piece the piece builder made (`0x1000c0fb`), both walks running from one depth
  (`0x10011cc5`, `0x10011ce9`), one value for the whole band. It is copied whole into the vertex list
  (`0x10015cef`), never stored to again, and never drawn, for a footing face (`0x300`) takes no
  microtexture pass. So within a tile first corners share a record with first corners and second with
  second, and an apex keeps its own normal: the match splits more corners than the tiles alone do.
  `basement::band_facets` shares a corner among every face of its tile, and is marked a stand-in with
  an M11 row in *Read since*: which corner of a triangle is which is the order of the game's
  quad-edge list, which `cdt.rs` does not keep (`611edee`;
  [03-terrain](evidence/building-sites.md#the-insertion-fills-the-zero-in-from-the-faces-at-the-corner)).

- **Q:** [M10] What the mirror's answer to a bit-8 sprite's in-view test does to the scene's own
  draw

  **A:** closed 2026-12-18, **read**, where the twenty-fifth round had it *derived*, and the
  derivation half wrong; a lamp over the water is queued. What lets each object draw again after the
  mirror is `World3D!sendEndOfRender` (`0x10013d90`), interface `0x18` slot 13 on every object,
  called just after the mirror draws (`Terrain.dll:0x1008445c`) and after the scene's `0x800` pass
  (`0x1008466f`); for an effect manager it clears each instance's drawn byte and the manager's eye
  (`Effect.dll:0x10004d50`), and not the instance's answer (`+0xa0` bit 3) or its next test's time
  (`+0x30`). So the mirror's answer stands for the scene for the rest of the manager's tick, under
  either mode. But a bit-8 sprite the mirrored eye cannot see **is still drawn in the scene**,
  depth-tested; only a `0x400` beacon is lost from both. And the mirror answers only for the
  instances inside its own frustum, under `REFLECTION_SHIFTED` those whose line from the mirrored eye
  crosses the water plane inside the water's box. The engine still asks from the scene's eye, a row
  read since. *Coordinator re-read*: `0x10004d50`'s clear of each instance's `+0x145` and of the
  manager's `+0xa8` bit 2, touching nothing else
  ([03-terrain](evidence/water.md#a-sprite-that-goes-without-the-depth-test)).

- **Q:** [M1] Which squares a building's patch lists, each of which the landscape's draw keeps at
  level 0 at any distance

  **A:** closed 2026-12-20, read and measured, **and the engine wrong**: every
  square whose closed box one of the faces the building's insertion laid meets. `CLadnscape::Patch`
  (`Terrain.dll:0x1001e580`) asks, of every square, each face this building's insertion laid, its
  pieces and its footing, filed as (−1, i) (`0x10011e4d`), handing export 203 the square's centre,
  the reciprocals of the cell's sides and 0.0001 for z (`0x1001ed12`–`0x1001ed45`); the map's own
  faces copied back below its count are not asked. Export 203 is `mrnParaIntersectsPoly`
  (`Ngi32.dll:0x10001c80`), a triangle against a box of ±0.5 with its faces counted in (`0x10001460`,
  `0x10001300`, the bounds at `0x100311f0`), so the box is the square's own, closed and 10,000 tall.
  Over the 167 placed buildings of 27 maps that lists 761 squares, 514 overlapped inside the box and
  247 touched only within a millimetre of an edge, where single-float rounding of a corner on the cell
  line decides, 3,208 of 9,602 such pairs coming out in; the engine's rule, every square holding a
  level-0 face the outer contour meets, listed 516, those 514 and two of KM_14's under an inner ring no
  laid face reaches. `terrain::Levels::reaches` now asks each laid face in single floats, and
  `every_placed_buildings_patch_lists_each_square_its_laid_faces_meet` pins the counts. The rounding
  is queued: single precision is *inferred*, and 47 squares hang on faces no corner decides
  (*corrected* 2026-12-20 by the thirtieth round: single precision is set by the device's end of
  frame, and asked in single floats in the export's own order the patches list 766 squares, 252
  at an edge and 52 of the 89 no corner decides)
  ([03-terrain](evidence/drawing.md#which-squares-a-buildings-patch-lists)).
  *Coordinator re-read*: export 203's name and address, its bounds of −0.5 and 0.5, and the 0.0001
  pushed at `0x1001ed14`.

- **Q:** [M10] The lake's red under `REFLECTION`: what keeps the recording's red at about 0.9 of the
  sky's where the read keeps about 0.7

  **A:** closed 2026-12-20, measured, **the engine right and the
  line's premise overturned**: nothing does. The 0.9 was measured on a frame a target's explosion
  lit. Read at its own 30 frames a second from 145 to 160 s under its own BT.601 matrix, training
  mission 1's lake leaves its colour three times for 17 frames, 147.77–148.30, 149.83–150.37 and
  150.77–151.30 s, its red up 29 to 43 and its green 19 to 26, the island's grass turning orange and
  the sky not moving; the twenty-ninth round's (157, 242, 252) and (156, 248, 253) fall in the middle
  window. Over the 276 unlit frames the open water is (115–129, 212–228, 239–249), 0.66 to 0.72 of the
  sky's red, the read's 0.69 to 0.75. The light is the dummies': of `effects.rlb`'s 110 light blocks
  that start at (2, 1, 0) only `aim_exp_S`, `aim_exp_L` and `exp_leaf` last 0.6 s, no gun fires in the
  last two windows, and `Exp_anl_06.wav`, which only the two `aim_exp` play, is heard 0.14 s into the
  middle one (0.44 against a 99.9th percentile of 0.21), the cannon's own sound found the same way at
  147.71 s, *the control*. The liquid's light list reaches the doubled pass
  (`Terrain.dll:0x1002bf98`–`0x1002bfb0`, `EmulatePointLights` at `0x10043a9f`–`0x10043ac7`). The
  recording's colour pipeline lifts no red, the panel's saturated green at 143 s reading (40, 162, 41)
  against (40, 162, 40), and no module touches a gamma ramp, its interface ids unreferenced where
  DirectDraw 7's and Direct3D 7's are pushed twice each
  ([03-terrain](evidence/water.md#the-lakes-red-at-150-s-is-a-targets-explosion)).
  *Coordinator re-measured*: the lake at 150.0 s 0.86 of the sky's red, at 155.0 s 0.69.

- **Q:** [M10] Whether a lamp whose reflection falls on the water goes unlit in the scene,
  *derived*

  **A:** closed 2026-12-20, *seen* and read, **the engine right and the twenty-ninth round's
  "no recording at a better rate" withdrawn**: the Let's Play `.webm` Parts are 3840 × 2160 at 60
  frames a second and 11.2 to 15.1 Mbit/s, where that round looked at the seven `.mkv` alone. In Part
  1, *The Arrival*'s briefing looks at map 11's bridges from 366 to 376 s; the eye fitted to the four
  green sign lights in each frame, 0.2 to 1.5 px, the two red lamps the fit leaves out landing 2 to
  4 px from their glows and a free field of view coming out 1.049 ± 0.007. The near half's east green
  (`f_signlight_g` at (533.8, 419.6, 146.3)) is dark from 369.07 to 371.48 s, out and back in one frame
  each way, its pylon's top bare against the sky, while a rise of the ground at (636.6, 308.9, 121.6)
  cuts the mirrored eye's line to it over 368.77 to 371.17 s, the same 2.42 s; its deck lamp, the
  mirrored line cut by the building at every eye, is dark in all 213 fitted frames while its twin on
  the far half, 30 m off, is lit in all 213, *the control*. The read is finished: nothing between the
  mirror's pass and the scene's sprite pass asks again, the test waiting on the manager's clock, which
  only message 28 writes (`Effect.dll:0x10003d6e`), pushed at one site, the takt
  (`World3D.dll:0x10006ce1`). The engine's `REFLECTION_SHIFTED`, its 256-px mirror, loses the green
  as the recording does and keeps the small deck lamp, which a screen-sized mirror would lose
  (`the_arrivals_bridge_lamps_go_dark_as_the_mirrored_eye_answers`). The twenty-seventh round's sweep
  was taken 83 ms in, the lamps' rims open: fully open at 1.5 s the mirror changes 8532 answers, for
  all ten lamps, not 560
  ([03-terrain](evidence/water.md#a-sprite-that-goes-without-the-depth-test)).
  *Coordinator re-seen*: at 368.8 s four green lights, at 370.2 s the second pylon's top bare.

- **Q:** [M1] How the game rounds at a square's edge when a building's patch asks of a square whose
  closed box a laid face only touches

  **A:** closed 2026-12-20, read and measured, **the engine wrong
  and the twenty-ninth round's counts corrected**: in single precision, set, not inferred. Each
  module's runtime sets double precision as it starts (`Terrain.dll:0x1008f7e5`), but the render
  device's end of frame puts single precision, round to nearest and every exception masked back
  whenever it finds the word otherwise (`Ngi32.dll:0x10006d07`–`0x10006d3f`), `World3D.dll` keeps the
  word about every library it loads (`0x10014acc`–`0x10014bce`), and the loading screen ends a frame
  before the placement; of 181 `fldcw` over 13 modules every other is the runtime's, which restores
  what it found. The export's edge path is read whole (`0x10001460`, `0x100017d0`, `0x10001300`,
  `0x100011e0`): a corner inside, all three past one of 26 planes, each edge against the box, then the
  box's diagonal along the normal's signs and a winding count. In single floats in that order the 167
  placed buildings' patches list 766 squares, 514 overlapped and 252 reached within a millimetre of an
  edge, 3245 of 9602 such pairs in, and 52 of the 89 squares no corner decides; rounding the centre
  once, as double precision would, moves 82, and rotating the corners changes none of 117,746 answers.
  `terrain::Levels` asks so, and the install test pins the counts
  ([03-terrain](evidence/drawing.md#which-squares-a-buildings-patch-lists)).
  *Coordinator re-read*: the end of frame's `fldcw` at `0x10006d3f`.

### Motion, ground and controls

- **Q:** [M3] What the ground contact's line left: the landscape kept whole under a building's footing,
  where the game cuts it and links its faces to the footing's; and a machine drawn a straight share of
  its step's way along, where every state but one with bit `0x10000` is read to stand where node 0's
  own animated travel has got to.

  **A:** closed 2026-12-15, read and measured, **the engine wrong on both,
  and both fixed**. **The cut.** The insertion's piece builder (`Terrain.dll:0x1000bdb0`) and basement
  builder (`0x1000cd40`) write one face array, corners counting as one within 0.01 across the ground
  (`0x10008170` against `0x1009a208`), and three passes link it. *OUTER LINK* (`0x1000c8b8`–`0x1000c9bc`)
  gives a piece's edge that is the whole of its cut face's edge that face's neighbour as `0x8000|n`,
  the landscape round the cut; every new face's free edge is matched against every other's
  (`0x10011ec4`–`0x100125ac`), linking the pieces to each other and to the footing along the contour;
  and each `0x8000|n` is resolved, a neighbour itself taken out failing the insertion (`0x10012840`),
  any other copied in with its edge pointing back (`0x100125b6`–`0x100135d4`, *"Replacing face #%d"*).
  *Measured* over all 167 placed buildings: 2028 ground faces taken out, 5312 pieces and 6228 footing
  faces laid, every remainder closed and every link answered from the other side; the 8 insertions
  that take out an earlier one's pieces are the 8 contours docs/03 already counted, the control. The
  engine's new `parkan_sim::insertion` cuts building by building and the ground walk, search and
  `below` go face to face; a walk that reached its face as the 24th now meets the 25th, as read.
  **The draw.** `0x10015a50`, handed the phase and the pose's eased weight w by `0x100059a0`, adds for a
  state without `0x10000` node 0's translation in the pose the mesh plays now (`AniMesh.dll:0x10005df0`)
  less (1 − w) × state `+0x68` + w × `+0x84`, node 0 at its two pairs' first frames. Of 1690 states 889
  carry the bit, all 421 fixed ones among them; the 801 that do not are in 12 controllers, nine of
  `bases.rlb`'s (450) and the animals `a_a_l1`, `a_a_l4` and `a_a_l5` (351), counted again by the
  coordinator. On 115 states the drawn place leaves the straight line by more than 5 cm: the Small
  Walking Chs's run bounds 2.6 m up mid-stride, `r_b_05` departs by up to 10.6 m. The hero is unchanged.
  Both rows leave the stand-ins table
  ([03-terrain](evidence/building-sites.md#placing-a-building-cuts-the-landscape),
  [24-motion](../24-motion/evidence/collision.md)).

### Mission 02, *The Constructor*

- **Q:** [M14] What a basement builder's piece is, and where the band is triangulated, and so how far a cut face's own triangles reach toward the outer ring.

  **A:** closed 2026-09-22. **A piece is one triangle of a quad-edge constrained Delaunay triangulation**: the walk `0x10007f00` hands over each left face once (`0x10003510`), sites are swapped under the in-circle test except across constraints (`+0x60`, set at `0x100057e5`), and labels flood across unconstrained edges (`0x1000b710`). **A cut face keeps exactly its part outside the outer contour**: each is triangulated from its own corners (`0x1000f7b0`) with the contour in, labelled 1 left and 2 right; all 60 `.bas` rings wind anticlockwise, and the first builder takes the 2s (`0x1000bdd9`). **The band is one triangulation of the ring between the contours**, the outer cut at every landscape edge it crosses (`0x1000fac7`); `AddBasementFaceProc` takes the 1s (`0x1000cd69`), and `StartCheckMaxBasementAngle` (`0x100150f0`) builds the same band from the raw rings, closing M12's triangulation half. **The engine was wrong**: it stitched the rings corner to corner, covering ground outside a concave ring; `cdt.rs` now builds the read triangulation, and an install test finds the band tiling the ring exactly on all 167 placed buildings ([03-terrain](evidence/building-sites.md#what-a-basement-face-wears), [32-builder](../32-builder/evidence.md#the-test-isplacementvalid)).

- **Q:** [M14] Why 4 placed buildings whose start flag is clear stand 0.03 to 0.14 off their cut
  contour's mean

  **A:** closed 2026-12-15, *measured*: **the insertion takes the mean over the landscape as
  the buildings placed before it have cut it**. A face an earlier contour runs through is replaced by
  its triangles outside that contour (`Terrain.dll:0x100133d4`), so a later contour crossing it gains a
  corner at each new edge. 8 of the 167 contours share a face with an earlier building, and the 4 off
  their mean are 4 of those 8: re-triangulated in mission order they gain 3, 2, 1 and 1 corners and land
  on the mean to 0.5 mm, the other 4 staying on theirs. All 154 without the flag then stand on it, where
  150 did over the uncut landscape, and the 12 flagged stay off. Eight other contours were ruled out
  against the engine's own, which keeps 150 as the control: the second level of detail (59), water faces
  in (149), the ring's own corners (47), crossings only (46), heights along the ring (65), the nearest
  vertex (41), the closing repeat (58) and a 4-byte sum (150); and no turn of the placement's 0.01 rad
  retries brings any of the four within 5 mm, where a turn of 0.01 keeps 129 of the 151 on it. The
  engine's placed buildings already stand at this mean; only `bcreate`'s set-down takes the uncut
  landscape, the engine not re-triangulating, and an install test pins all 154
  ([03-terrain](evidence/building-sites.md#a-building-is-set-down-on-the-mean-of-its-contour)).

## Readings since corrected

- **Was:** *"OUTER LINK!!!!"* was read as an edge of a landscape face that borders the basement taking `0x8000 | n` as
  its neighbour, a link from the landscape onto the basement.

  **Now:** 2026-12-15: it is an edge of a piece that is the whole of an edge of the face it was cut from, and *n* is
  the landscape round the cut
  ([How the laid faces are linked](evidence/building-sites.md#how-the-laid-faces-are-linked)).

- **Was:** where the new faces go that are not a copy of a neighbour was not read.

  **Now:** 2026-12-20: into free slots past the map's own faces
  ([Which squares a building's patch lists](evidence/drawing.md#which-squares-a-buildings-patch-lists)).

- **Q:** What the game makes of the 16 placed buildings whose base is not on the mean of their cut contour: whether it
  moves them, and what calls the setter of the flag that has it do so (`IBuilding` slot 12, `Terrain.dll:0x10056cb0`).

  **A:** closed 2026-12-15, in two parts. On 2026-09-30: the mission's start flag is what the setter is called for,
  with 2, and it keeps a building at its file height. Twelve of the 16 carry it, eight bridges and four buildings of
  Campaign 2 Mission 03
  ([04-missions](../04-missions.md#the-start-flag-keeps-a-building-at-its-file-height)). On 2026-12-15:
  the other four stand on the mean over the landscape as the buildings placed before them have cut it, 0.03 to 0.14 off
  the mean over the landscape uncut
  ([A building is set down](evidence/building-sites.md#a-building-is-set-down-on-the-mean-of-its-contour)).

- **Was:** the ground materials' `M` twin was called a mask, then guessed to be a bump map from `Iron_3D.ini`'s
  `EMBM=1`, then a second texture stage, then no second stage at all but drawn unlit, from its entry's black
  diffuse over a white ambient.

  **Now:** 2026-09-13: it is the second texture stage of the ground's draw, which takes its texture and none of its
  colours ([Who asks for track 1](evidence/drawing.md#who-asks-for-track-1)).

- **Was:** the material manager's slot 3 takes no track, and no five-argument call goes through slot 5.

  **Now:** 2026-09-13: slot 3 takes `(handle, track, &out)`, and `CShade`'s mesh draw calls slot 5 on a manager
  handed to `CShade::StartMeshRender` rather than stored where the search had looked
  ([The microtexture is `Land2.wea`'s](evidence/drawing.md#the-microtexture-is-land2weas)).

- **Was:** the ground's second stage was the twin of the face's own material, on the same coordinates, which is the
  base against a flattened copy of itself and changes little.

  **Now:** 2026-10-01: it is another material's, `Land2.wea`'s at the same index, sixteen times as fine
  ([The microtexture is `Land2.wea`'s](evidence/drawing.md#the-microtexture-is-land2weas)).

- **Was:** the engine added the scene colour to every vertex of the ground, which paled the whole of it, and its fog
  was linear in the distance. On *The Last Bastion*'s briefing at 43.5 s its near hill's lit face was (90, 129, 30),
  the hill behind it, unlit, (91, 136, 27), and the far hill, half fogged, (99, 160, 24), where the recording has
  (76, 115, 26), (35, 57, 11) and (77, 123, 20). The rock's texture lay across the hill sixteen times and not once,
  and the ground was a fine pale pattern washed toward the fog.

  **Now:** 2026-10-01: the scene colour is a floor, the fog is linear in the squared distance, and the two agree to
  within about ten levels ([Beside a recording](evidence/drawing.md#beside-a-recording)).

- **Was:** the level-1 faces that repeat a level-0 one were called "duplicated faces", with the guess that the engine
  "draws one patch or the other", and a pass kept the first face of each set of triangles with identical positions.
  It removed exactly the 46186 the simplifier had not touched and kept every one that flickered.

  **Now:** 2026-09-09: the map is stored twice, at two levels of detail, and one is drawn
  ([The map is stored twice](evidence/drawing.md#the-map-is-stored-twice-at-two-levels-of-detail)).

- **Was:** the eight names that are not in `Textures.lib`, `WATER`, `WATER_M`, `WATER_BOT`, `B_S0`, `B_MTP_01`,
  `ENV_NLAVA`, `ENV_NLAVA_M` and `ENV_LAVA_BOT`, were called unresolvable, presumably animated or procedural
  materials handled elsewhere.

  **Now:** 2026-09-07: a `.wea` names materials, not textures, and all 270 names reach a texture through
  `Material.lib` ([Terrain layers name materials](evidence/file.md#terrain-layers-name-materials-not-textures)).

- **Was:** the face record's fields 10 to 12 were unresolved, and field 0's values 1536, 1540 and 1544 a puzzle.

  **Now:** 2026-09-10: 10 to 12 are the face's own normal, and field 0 is a bitfield whose `0x004` marks a second
  material ([The face record's last unread fields](evidence/file.md#the-face-records-last-unread-fields)).

- **Was:** the word beside each face index in stream 11 was called a flag, its values a puzzle.

  **Now:** 2026-09-10: it is a flags byte and a byte that is nearly always zero, and the index is the draw order
  ([Stream 11](evidence/file.md#stream-11-is-the-order-to-draw-the-faces-in)).

- **Was:** the face record's field 13 was read as one number, first as a patch or sector id, then as "0..62, ~57
  distinct values, not a spatial patch, a value's faces span the whole map, indistinguishable from a random subset of
  the same size, groups wildly uneven — 1, 2, 4 and 384 faces on SC_3", and then, beside fparkan's six-bit class, as
  six flags.

  **Now:** 2026-09-13: it is three 2-bit numbers, the winged-edge link
  ([Field 13](evidence/file.md#field-13-is-the-winged-edge-link)).

- **Was:** the surface word's bit `0x10` was "set on about 95% of faces and clear on the rest, in connected regions",
  tracking nothing, and "clear on every lava bed and on patches of ordinary ground". The maps had been pooled: the
  ordinary ground was the four maps that never set the bit.

  **Now:** 2026-09-13: counted map by map, it is clear on lava and its bed and set on everything else
  ([How lava is marked](evidence/file.md#how-lava-is-marked)).

- **Was:** the `uint16` texture coordinates were read as 8.8 fixed point, 256 to the turn, so that SC_3's ground
  texture repeated every 256/50, that is 50 world units. The engine tiled the ground's texture sixteen times too often
  and made of it a fine, even pattern.

  **Now:** 2026-10-01: the unit is 1024, and SC_3's texture turns once in 200 units
  ([The UV unit is 1024](evidence/file.md#the-uv-unit-is-1024)).

- **Was:** a face's second material byte was looked up in `Land2.wea`, and stream 14 was "the weight of layer 1", the
  first material drawn over the second.

  **Now:** 2026-10-01: both bytes index `Land1.wea`, and the second material is drawn over the first on stream 14's
  alpha ([A face's second material](evidence/file.md#a-faces-second-material)).

- **Was:** under `REFLECTION` a liquid's own face was drawn by neither camera: the scene's passes over it, and the
  mode word that lets another camera draw it was taken as always 0.

  **Now:** 2026-10-03: the mirror's camera draws it. Its mode, 1, reaches the shade as `CShade +0xbcc`
  ([How a water face draws](evidence/water.md#how-a-water-face-draws)).

- **Was:** `CShade` slot 3, which answers a blend mode from the translate table, was reached by no call.

  **Now:** 2026-10-03: the sky calls it, for its two material blocks without a slot
  ([The ground draws opaque](evidence/water.md#the-ground-draws-opaque)).

- **Was:** the soft, streaked image in Mission 01's lake was a small texture's, displaced by the bump map: what
  `REFLECTION_SHIFTED` would give.

  **Now:** 2026-12-18: that machine ran `REFLECTION`, which displaces nothing, and the softness is the bursts' and
  the cliff's own ([What the recording shows](evidence/water.md#what-the-recording-shows)).

- **Was:** openparkan mirrored in every frame of a map with water.

  **Now:** 2026-12-18: as the game does, only in a frame after one whose scene drew some of a liquid's surface
  ([When it draws](evidence/water.md#when-it-draws)).

- **Was:** a sign light was drawn in the mirror only within 34 m of the mirrored eye and a small light within 17, so
  the mirror changed what is seen of the four red sign lights at 6.3 m alone, 560 answers over 2501 eyes about
  Mission 01's bridges, and of no green one at 24.8 m and no small light.

  **Now:** 2026-12-20: those were the spheres 83 ms into a mission, before a lamp's ball and glow open. Open, they
  reach 313 m and 156 m, and the mirror changes 8532 answers, for all ten lamps
  ([How often the mirror changes an answer](evidence/water.md#how-often-the-mirror-changes-an-answer)).

- **Was:** the insertion writes the triangles left of the cut faces over the deleted faces' slots, which was taken for
  what *"Replacing face #%d"* logs.

  **Now:** 2026-12-30: they are new faces and go into free slots past the map's own. A deleted face's slot keeps only the
  patch's number, and the log is for a neighbour of a cut face, copied in and written back over its own slot
  ([How the laid faces are linked](evidence/building-sites.md#how-the-laid-faces-are-linked)).

- **Was:** the ground's own texture turns once in 170 to 256 units, the range of the first three maps measured.

  **Now:** 2026-12-30: in 70 to 512 over the 33 maps, 200 or 256 on 19 of them
  ([The UV unit is 1024](evidence/file.md#the-uv-unit-is-1024)).
