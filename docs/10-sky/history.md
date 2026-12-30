# History

## Closed on this page

- **Q:** Whether the dome and its layers take the scene's fog

  **A:** the gradient and
  the nebula carry a specular of `0xff000000`, a fog factor of 1, and take
  none; the clouds are a lit item with a fog of their own, 5000 to 11380.7
  ([The clouds are lit](evidence/dome.md#the-clouds-are-lit-and-fogged-on-a-range-of-their-own)).

- **Q:** How the files' colours meet the textures

  **A:** as stored values, every
  multiply, add and blend
  ([The frame holds what the files hold](evidence/colour-and-fog.md#the-frame-holds-what-the-files-hold)).

- **Q:** **Whose light list the clouds are lit with.**

  **A:** the last drawn
  object's or cell's, and *which* that is stays unread; what is *measured* is
  that no point light in any list lights them. The lighter passes over a
  vertex past a light's range, the cap's nearest vertices stand 5000 and 4580
  over the eye, the largest of the 618 blocks' ranges is 300, and the one
  light a frame stretches that far, the lightning's 4000 ± 200, reaches a
  first-ring vertex only from ground more than 80 above the eye 5341 away,
  for under a hundredth of its colour
  ([The clouds are lit](evidence/dome.md#the-clouds-are-lit-and-fogged-on-a-range-of-their-own)).

- **Q:** **Whether a light's direction is put into an item's frame as a unit
  vector.**

  **A:** it is not: the shade multiplies it by the transpose of the
  frame's 3 × 3 (`g_FastProc`'s `+0x8c`, `Ngi32.dll:0x10024260`) and neither
  it nor the directional routine normalises the result, so a frame scaled by
  *s* takes *s* times the light
  ([The lit colour is the game's own](evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).


  **Q:** Still open: which shipped frames carry a scale, and so which objects the
  engine, which normalises, lights otherwise.

  **A:** **One frame, and no scaled
  object.** The frame keeps its scale beside its matrix (`N3DSCALEDMATRIX`),
  so a scaled tree's or stone's 3 × 3 is the rotation it had: 216 of the 864
  placements carry a scale and none carries it in a matrix. Of the 34049 pose
  keys a node's 3 × 3 is made of, 34038 give a rotation to within 0.00017, ten
  the identity, and one — the Large turret 09's `BTHQ_m1o1` at frame 47 — a
  turn of 116.57° stretched 2.236 across its z. All five builds of the slot
  are read, and none normalises. The engine's unit light is the game's on
  every scaled object; its readers made a half turn of a key the game's
  matrix makes the identity of, which is fixed, and the one stretch is left
  out.

  **Q:** Not enumerated: the placements `Control.dll` gives a unit's parts.

  **A:** **No controller plays the stretched key, nor any of the eleven**: both records'
  dish runs 42 to 46 against its 47, and all eleven stand one frame past their
  node's channel. `SetScale` reaches scenery alone, `Control.dll`'s nine placements
  multiply no axis, and the two other `+0x6a` stores are no frame.

  **Q:** What stays
  open is the frame.

  **A:** **Set against one** 2026-12-18. On C02 M03's briefing at 10 s, a
  `s_tree_06` placed at 3, 70 m off, is (54, 64, 5) in the recording and (55, 66, 3) in
  the engine. It would be (89, 98, 6) with the scale in its normals.

  **Q:** Not followed:
  `Control.dll:0x10004690`'s callers.

  **A:** It is `IControl` slot 12. Its eleven callers that
  hand a unit a matrix hand it a placement with its translation moved, or a frame of
  unit axes, or sit in a routine nothing reaches. No axis is longer than 1
  ([The lit colour is the game's own](evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).

- **Q:** **One face of C03 M02's Outpost.**

  **A:** the building is Enemy 1's Medium
  Mine, and the lavender was the **second light's highlight** on its skin's
  specular, which the game does not take: `CSun`'s constructor flags the
  counter light `D3DLIGHT_NO_SPECULAR` through the manager's slot 18
  (`0x1007d03b`, `0x10080aea`), and the shade asks no highlight of a light
  that carries it. Without it the engine's slope reads (142, 17, 27) against
  the recording's (139, 13, 23), where it read (191, 44, 74)
  ([The lit colour is the game's own](evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).

- **Q:** Where the sun's lights point

  **A:** the light manager's slot 9
  (`0x10080550`) writes the record's `+0x24`, and `CSun` calls it twice every
  takt with the body's travel and its negation; the only other writer of the
  field is the manager's constructor, whose default is (1, 0, 0), and no
  other of its 23 slots touches it ([Where the two lights
  point](evidence/day.md#where-the-two-lights-point)).

- **Q:** What `CSun` does with the lifetime

  **A:** it is the span of the body's
  crossing: the fraction of it that has run is θ along the arc
  ([The body travels that matrix's arc](evidence/day.md#the-body-travels-that-matrixs-arc)).


  **Q:** Whether a body started before the clock's start keeps its full lifetime from
  its own keyframe or from creation still turns on what stamps `this+0x28`
  (`0x1007d168`), which is not traced.

  **A:** **From its own keyframe** (*read*
  2026-12-18): the handler hands slot 2 the game time less the whole seconds from
  the keyframe to the clock now (`0x1006ff6e`–`0x1006ffe1`), as openparkan has it
  ([A body's lifetime](evidence/day.md#a-bodys-lifetime)).

- **Q:** How the 34142-radius dome escapes the far plane and a fog ending by 700

  **A:** it is drawn in a pass of its own. `CShade`'s render setup gives both prim
  buffers `SetPasses(4, 0x100a6060, 14, 0x100a1d68)` (`0x1004217a`,
  `0x100421e0`), the sky files every draw under group 1, layer 0, and that
  pass overrides the camera to **near 700, far 50000, viewport z 1.0 to 1.0**
  for its own length. The descriptor an earlier round found "unread" at
  `0x100a3828` is a dead duplicate of the live array, and `0x100a3800`, the
  control it used, is the quad's vertex format and not a camera descriptor at
  all ([The dome](evidence/dome.md#a-pass-carries-its-own-near-plane-far-plane-and-depth-range)). The item-pool reset does nothing to the fog:
  slot 1 of the manager (`0x100332b0`, `0x100332b0`–`0x100336ea`) holds **no
  `call` instruction** and only zeroes counts; the control is the six calls in
  the first 130 instructions of its sibling `CPrimBuffer::Draw`
  (`0x10032c60`).

- **Q:** Whether `ForceSWFog` does anything outside `Terrain.dll`

  **A:** nothing
  reads it anywhere: 0 of `Terrain.dll`'s 41 reads of the settings page name
  entry 0, and of the four other modules that can reach the page only
  `AniMesh.dll` reads it at all, for `RobotBestLOD`
  ([Nobody reads `ForceSWFog`](evidence/colour-and-fog.md#nobody-reads-forceswfog)).

- **Q:** The heading's world axis

  **A:** the view direction. The matrix is the camera
  object's world placement (`GetPlacement` type 2), and the same matrix, by
  the same call, is what `Ngi32.dll` turns into the Direct3D view: its first
  column is the view's depth axis (`0x10009450`), its last the eye
  ([Fog](evidence/colour-and-fog.md#fog)).

- **Q:** The sun sprite's **extent unit** and camera slot 27

  **A:** slot 27
  (`CCamera`, `0x100851c0`) is the viewport's width in pixels divided by the
  view's field of view in radians, the sprite's corners are screen pixels, and
  the two cancel: a body's half-width is `extent × 0.1625` radians, so extent 1
  is **18.6° across** and the shipped 0.4 to 3.3 span 7.4° to 61°
  ([The sun and the moon are drawn](evidence/day.md#the-sun-and-the-moon-are-drawn)).

- **Q:** The **colour filter's slot 5**, and its flag bit 0.

  **A:** **Read**: the object is
  the shader component's one state (`CreateShader`, a singleton; interface 4's vtable
  `0x1009b2fc` is in `Terrain.dll` after all), slot 5 (`0x1004f900`) returns
  green = min(255, 7 × 0.33 (R + G + B)) with red and blue 0 and the alpha kept, and
  bit 0 is set every frame by the camera from its flag word's infrared `0x20`
  ([The colour filter is the camera's infrared, in the shader
  component](evidence/colour-and-fog.md#the-colour-filter-is-the-cameras-infrared-in-the-shader-component)).

- **Q:** What scene colour a view that is not the world's takes

  **A:** the one there is:
  the shader state's, which only the sky sends, every takt, whether or not the world
  is drawn; 0.2 grey before it has
  ([The scene colour is a floor under every lit vertex](evidence/colour-and-fog.md#the-scene-colour-is-a-floor-under-every-lit-vertex)).

- **Q:** Which of the flare's pair the engine calls texture 0

  **A:** slot 5; the column
  branches into the material blocks the constructor fills from slots 5 and 6
  ([The lens flare](evidence/day.md#the-lens-flare)).

- **Q:** What the sky's fourth draw puts on the screen

  **A:**

  **Q:** the scene colour

  **A:** the
  **fog colour**, over the whole viewport and opaque. Its material block
  `+0x484` has no texture and no colour of its own, which an earlier round took
  to leave it the scene colour; the item is unlit, and its colour is the one
  its vertex stream carries, the sky's `+0x70`, written with the fog colour
  every frame (`0x10079698`, `0x10079b3f`). The draw is skipped whenever the
  view's type (slot 24, `0x10083010`) is 1 (`0x1007a325`).


  **Q:** Which views carry which mode

  **A:** the scene's own camera is type 0, where
  the quad is drawn, first of all and before the world; type 1 is the
  `REFLECTION` camera, drawn into the frame after it, and type 2 the
  `REFLECTION_SHIFTED` one
  ([The sky's first draw is a screen-wide quad](evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).

- **Q:** **What lies below the dome's rim.**

  **A:** The sky's screen-wide quad, drawn
  before the dome and the world in every scene camera's frame.


  **Q:** That it paints the scene colour is derived and not checked against a
  frame; what the device is cleared to under it is still not read.

  **A:** It paints
  the **fog colour**, *seen* under the rim of C02 M04's briefing at
  (106, 172, 22) against a scene colour of (86, 111, 67); and the device's
  colour buffer is cleared to nothing at all — `Ngi32.dll`'s one `Clear` is the
  depth's (`0x10007d32`, flags 2), so the quad is the frame's clear
  ([The sky's first draw is a screen-wide quad](evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).

- **Q:** What the three weather objects draw

  **A:** rain and snow are one particle
  system of up to a thousand points kept in the camera's box, 2 to 50 ahead,
  and drawn as screen-space quads over the finished world with the depth test
  off; lightning draws nothing and plays `env_lightning` at a point drawn over
  the whole map every 6 s and up to 60 more
  ([The weather](evidence/weather.md#the-weather)).

- **Q:** **The flags the rain's sound is made with**, `0x102` (`0x10075f8c`): that it
  loops is inferred from its being played once and never again.

  **A:** **Read**:
  the sound is the 3D sound object's plain kind (`Ngi32.dll:0x1000cab0`,
  `0x1000e980`); `0x2` is the `DSBPLAY_LOOPING` its play hands the buffer
  (`0x1000eb15`), `0x100` the `DSBCAPS_CTRLVOLUME` its volume slot waits for
  (`0x1000eb7e`), and with no 3D capability asked the rain is heard alike from
  everywhere ([Rain](evidence/weather.md#rain)).

- **Q:** **Which faces the lightning's ground query takes.** It is the landscape's
  slot 8 with kind 2 and the default filter (`0x10071e19`); the filter's mask
  at `0x100a6f54` is not read.

  **A:** **Read**, and *measured*: it is the world's
  slot 8, the mask is `0xfff` once its initialiser has run (`0x100723d0`), all
  twelve classes with nothing shut out, and the point looks from the map box's
  floor, so the answer is the face nearest that floor — the landscape's one
  face on 111446 of 118800 lattice points and a liquid's **bed** on 7353 of
  the rest ([Lightning](evidence/weather.md#lightning)).

- **Q:** **Who gives a camera a mode other than 0.** `ICamera2`'s slot 23
  (`0x10082fd0`) is the only writer of `+0x280` besides the constructor, and
  its caller is not found.

  **A:** **Read**: `CCamera` itself, from slot 14 of its
  game-object interface (`0x10085365`), with the type its constructor made of its name — 2
  for `REFLECTION_SHIFTED`, 1 for `REFLECTION`, 0 otherwise (`0x10083a54`). Of
  the install's 38 calls through `+0x5c` it is the one that passes a value in
  `edx` and nothing on the stack
  ([The sky's first draw is a screen-wide quad](evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).

- **Q:** Whether the weather draws in a room

  **A:** it does not: a building's draw
  sets the view's flag `0x200` while the camera stands in one of its rooms
  (`0x100599f9`), and a view carrying it is not handed the weather's pass
  (`0x10084790`); *seen* on C03 M02's Small Bunker
  ([The weather](evidence/weather.md#the-weather)).

- **Q:** What the infrared changes in a frame

  **A:** every lit item's material and the
  scene colour, the fog and the dome, and each sprite's one colour, all to
  seven times their mean as green alone; no light, no texture and nothing of
  the HUD; and it skips the lens flare. *Seen* once, for 0.7 s of Part 4.5
  ([What the infrared does to a frame](evidence/colour-and-fog.md#what-the-infrared-does-to-a-frame)).

- **Q:** **Whether slot 17's alpha reaches a body's sprite.** The sprite's four
  vertices carry slot 17's colour (`0x1007cd98`), alpha and all, and the alpha
  is 50 of 255 or less on 249 of the 656 keyframes; what the device does with
  it is not checked against a frame, and the engine draws a body in its
  texture's own colours.

  **A:** **It does, and the colour with it**: `CSun` gives the
  sprite render phase 2 (`0x1007cabf`), whose stage multiplies both the texture's
  colour and its alpha by the vertex's, under blend 4. *Seen* on C02 M03's sun at
  114 of 255: the disc's core is (143, 183, 34) in the recording and (142, 185, 34)
  in the engine now, where it was (202, 238, 147)
  ([The sun and the moon are drawn](evidence/day.md#the-sun-and-the-moon-are-drawn)).

- **Q:** **How the 31 of 576 black slot 17s inside a body's window were counted**, beside the 12
  of 541 by start and lifetime.

  **A:** **Recovered**, and *measured*: by every start opcode's
  window, rain, snow and lightning with the bodies, so the six skies that snow or storm all
  day counted whole days inside. A body is up from the keyframe that makes it to the one that
  deletes it (`0x1006ffe6`), and by that window 12 of 545 are black, every one a first or last
  keyframe at alpha 0, and 72 of 111 outside; start and lifetime differ from it on four
  keyframes, none black. The claim holds under both of a body's windows: no black slot 17 a
  body is up for carries any alpha; and the weather-window count is the control, which finds 7
  at 255 inside, all in a weather window and in no body's
  ([A black slot 17 and a body's window](evidence/day.md#a-black-slot-17-and-a-bodys-window)).

- **Q:** **How far along the body's way the sun's ray stands**: half a figure of the view's
  (`ebp − 0x60c`), not traced, which the engine asked 10000 along.

  **A:** **Read**: the camera's
  far plane, the fifth word of the parameter block its slot 7 copies out (`0x10084910`,
  `CCamera +0x14c`), which the draw's own projector tests a point's depth against and builds
  its z from (`0x1008bca0`). The ray reaches 500 from a unit's own camera, whose far is 1000,
  and 350 from the outer, the command and the briefing cameras, whose far is 700; the engine
  asks the same ([The lens flare](evidence/day.md#the-lens-flare)).

- **Q:** **The line a room's mesh is asked along.** The room test's second half
  (`AniMesh.dll:0x10010550`) counts crossings along the direction at the mesh's
  `+0x150`, whose writer is not read; the engine takes the room's own z.

  **A:** **Read**, and *measured*: the room node's own z, as the engine had it. The
  triple at `+0x150` is the mesh's scale, written by `SetScale`
  (`0x10014770`) and (1, 1, 1) otherwise, which the point is divided by; the
  triangle test passes a face whose normal has no z and counts the others
  under or over the point by the height of their planes (`0x100107a0`). Over
  the install's 177 rooms the game's reading and the engine's agree on all
  22125 points tried, and so would a line along x or y: the rooms are closed
  shells ([The weather](evidence/weather.md#the-weather)).

- **Q:** **Camera flag 8.** A camera whose flag word carries it draws neither the
  sky's pass nor the world (`0x100845eb`, `0x10084701`); what sets it is not
  read.

  **A:** **Read**, and *measured*: the warbot designer's opening, which
  writes 9 to the game's scene camera (`iron3d.dll:0x10055c9b`), and nothing
  else — of the install's 375 calls through the setter's slot, 29 carry a
  constant with the bit and that one alone passes it as the setter's one
  value. The mirror's camera takes the scene camera's word each draw, 8 with
  it ([The sky's first draw is a screen-wide quad](evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).

- **Q:** **Who calls `CCamera`'s slot 14.**

  **A:** `World3D.dll`, for every object it
  makes and adds, a scene camera among them (`CreateObject`, `0x10007d1a`,
  `0x10007e6e`); and for the mirror's camera the landscape's own slot 14,
  with the argument it was handed itself (`Terrain.dll:0x1001ff0e`)
  ([The sky's first draw is a screen-wide quad](evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).

- **Q:** **What flag bit 0 of a material's blend byte does.** It is set on `ENV_STARS`
  and on nothing else in the game, and it does not change the blend mode.

  **A:** **Read**
  2026-12-18: it puts the stars on the stage they are drawn in. `World3D.dll` loads the
  material's texture with flag `0x200000` for it, which creates `STAR0.0`'s surface for
  texture stage 1 ([02-texm.md](../02-texm.md#load-flag-0x200000-is-the-texture-stage)),
  and the stars are drawn as the second texture of the nebula's draw, render phase 4, whose
  stage 1 takes them ([The stars ride the nebula's draw](evidence/dome.md#the-stars-ride-the-nebulas-draw)).

- **Q:** Whether the engine's cockpit carries the briefing's seconds on the sky's clock

  **A:** **it does, as the game's does** (*read* 2026-12-18): the sky's clock is `World3D.dll`'s game
  time, which nothing in the briefing pauses (`iron3d.dll:0x1005f620` and its five callers), and
  openparkan's is the play's, which runs under the briefing; Mission 04's colours put the
  game's 2.2 to 2.6 s past the briefing's camera, the loading counted, which openparkan's does
  not count ([Where the clock starts](evidence/day.md#where-the-clock-starts)).

- **Q:** What the sky's `+8` holds, the stamp the layers' slide is measured from: no write of it is
  traced. *Measured*, it puts the slide at the sky's clock, the mission's loading counted.

  **A:** **Read** 2026-12-18: **nothing writes it**, and it holds what `HeapAlloc` left in the sky's
  0x560 bytes. The sky is made by `CAtmosphere`'s constructor (`0x1006f1ba`), its own constructor
  writes `+0xc` on and its two vtables (`0x10078180`), its first vtable's slot 2 is a bare
  `ret 4` (`0x10079720`), and none of `Terrain.dll`'s 1159 stores to `[reg + 8]` reaches it; the
  same search finds the constructor's `+0xc`. The time it is taken from is `World3D.dll`'s game
  time, `timeGetTime` less the pauses (`0x10006c11`–`0x10006c44`), set otherwise only by a network
  session's time message. So the layers' phase is the machine's, and the prologue's 3.5 to 4.0 s
  is that one run's: openparkan keeps its own clock's 0 for it
  ([The layers drift](evidence/dome.md#the-layers-drift)).

- **Q:** **The prologue's sky.**

  **A:** In C01 M01's briefing at 73.5 s ("tricky tellus prologue and
  mission 1", GOg6Dy_K-F8, 77.5 s) the sky above the stacks is (135, 49, 139) in the recording
  and (99, 8, 59) in the engine. *Narrowed* 2026-12-18 (*measured*): **it is not a colour but
  a place.** The mission's `sky.wea` names `ENV_NEBULA_1` and, for the clouds, `TOK51`, whose
  alpha is 0 throughout, so no cloud is drawn; and looking south, as the camera does from 72 to
  74.5 s, the gradient's south carries alpha 0 at rings 2 and 3 and at the horizon, its east and
  west 0 at rings 2 and 3 and 128 at the horizon. So the sky there is `NEBULA_1.0` as the cap
  maps it ([The three layers](evidence/dome.md#the-three-layers-and-their-texture-coordinates)). Over
  broad boxes the two frames agree: (166, 81, 168) against (143, 66, 150) over the left of the
  sky (x 230–380, y 115–140), (112, 26, 97) against (111, 22, 79) over the right (580–960,
  115–150). The engine's frame at 72.0, 73.5 and 74.5 s drawn with each pixel's (*u*, *v*) in
  place of its texel gives, over the 1526 to 2089 sky pixels both frames hold, `NEBULA_1.0`
  sampled there 4.1 to 6.0 levels from the engine's own frame, the control, and 32.6 to 45.0
  from the recording's at 76.0, 77.5 and 78.5 s. Turned about the cap's axis and scaled, the
  recording fits at **19° to 23° round and 0.85 to 0.90 of the radius**, 11.6 to 15.0 levels:
  at each heading it shows what the read's cap puts about 21° anticlockwise of it seen from
  above, nearer the apex. At 35 s (recording 39 s) it fits at 16° and 0.9, 13.4 levels; the
  other three nebulae fit no closer than 17.1. The hills' skyline on the left of the frame lies
  within 1 to 2 pixels in both, so the camera looks the same way. The cap is read as the engine
  builds it: a vertex at (sin θ sin φ, sin θ cos φ) times *R* on the sphere (`Terrain.dll:0x10078d2c`
  –`0x10078de3`), its (*u*, *v*) its *x* and *y* over *R* (`0x10078eea`–`0x10079093`), the index
  list over the same segment-major order (`0x100790bd`–`0x100792b6`), the parameters {10000, π/4,
  1.0, 16, 5} (`0x1006f1ba`), the height scale 1.0 among them (`0x10078c27`), and the matrix the
  identity with the camera's place in it (`0x1007a0c8`–`0x1007a1a0`).

  **Q:** What turns the recording's
  nebula and draws it in is not read; the engine draws the read's cap.

  **A:** **Read** 2026-12-18, and
  *measured*: **nothing turns it; it slides.** Every takt the sky's update writes the cap's
  coordinates afresh with (Δ mod 300 s) ÷ 300 s added to both of the nebula's
  (`Terrain.dll:0x1007b96a`–`0x1007ba40`, `0x1007aba0`), so it crosses the sky along the diagonal
  once every five minutes; the stars do the same every 100 s and the clouds along *x* every 50 s.
  The recording fits the cap with one offset on both coordinates, 0.130, 0.252, 0.258 and 0.260
  at 35, 72, 73.5 and 74.5 s, at 1.9 to 2.1 levels where the turn fitted at 11.6 to 15.0; 300 s
  times it is the briefing's time plus 3.5 to 4.0 s, that run's phase, which no file sets. openparkan slides the
  layers now, and its frame at 73.5 s stands 8.3 levels from the recording's over the sky both
  hold, where it stood 37.9 ([The layers drift](evidence/dome.md#the-layers-drift)).

- **Q:** Which field carries the opcode

  **A:** the word ahead of slot 0; the three
  dead candidates were one keyframe out.

- **Q:** What selects between a file's two day cycles

  **A:** nothing: they play in
  turn.

- **Q:** When a mission's sky clock starts

  **A:** at the file's closing time.

- **Q:** Where a rain shower stops

  **A:** at its stop opcode.

- **Q:** The rest of the file header

  **A:** the section version, a keyframe count,
  a 23:59 nobody reads and the day length; the uninitialised `6939832` is in
  the times' last eight bytes, and marks the editor session that saved the
  file: it is there exactly on the 12 files whose last `int32` is 1.

- **Q:** Slots 0 and 16; property 15; the sun's seven values

  **A:** unused, unused,
  the clouds' colour (which tints their layer, now drawn), and two lights'
  colours and the sprite's size.

- **Q:** What turns a unit's own two lights down by the floor it stands on, the hero's panel figure
  dark in the Teleport's pod room. *Narrowed* 2026-12-15: it is a colour per channel, the stair's
  step × 0.83, 0.48, 0.61, and the shade takes no colour from the unit, its parent or its floor.
  What is left is a writer of the two light records that does not go through the mesh's
  handles.

  **A:** **Read** 2026-12-15, as far as the files go: **there is no such writer**. All 72
  of the install's index computations by a record's stride are in `Terrain.dll`. 47 are the
  manager's own constructor and slots, and the other 25, in five routines, read or copy and
  store nothing through the index.
  The unit's manager is called 13 times by `AniMesh.dll`, and the pair's handles are read by
  slot 28 alone, whose one caller is the set-up. `Effect.dll`'s and `iron3d.dll`'s calls
  reach only lights they made. The four asks for interface `0xe` in the install are those
  three and the gather's. Neither the room flag `0x200` nor anything per floor reaches the
  gather. The control is the two colour calls `analysis/slotcalls.py` missed (`0x10005a7a`,
  `0x1000b5c9`), which the search lists.

  **Q:** The recording's dimming is in nothing read up to the
  lighter. The one link not followed is the device's stage after it.

  **A:** **Read** 2026-12-18:
  **it is the hero's camouflage**. Its lamp is lit through the whole of it, and a camouflaged
  draw puts the floor face's material in every batch (`AniMesh.dll:0x10013595`). Mode 2
  keeps that material's diffuse, which the two lights fall on: `B_COMP_4G`'s black in the pod
  room. The figure's 5th percentiles hold where its 95th drop by 0.77, so the step is in the
  light and no stage after the lighter. openparkan had it right: with the camouflage on, its
  pod-room figure is the same flat green held up to the scene colour
  ([The pod room's figure is the camouflage's](evidence/colour-and-fog.md#the-pod-rooms-figure-is-the-camouflages)).

- **Q:** **The plant in C02 M03's briefing shot**, drawn pale white where the recording fogs it into
  the sky (Part 4, 0:42).

  **A:** It is `s_tree_06` at scale 4, 486 m off, past the fog's end, and
  openparkan fogged it as the game does. Its screenshot wrote the frame's alpha, the leaves'
  texels', and a viewer laid the picture over white. Pictures are written opaque now
  ([Fog](evidence/colour-and-fog.md#fog)).

## Closed from the queue

### Sky and rendering

- **Q:** [M1] Where the sun object's two lights point: nothing writes the light record's `+0x24`.

  **A:** closed 2026-09-19, and it **overturned a premise of this page**: the sun *travels*. `+0x24` has a
  writer after all — `CLightManager` slot 9 (`Terrain.dll:0x10080550`), a `SetDirection(id, space, x,
  y, z)` whose space-0 arm writes the record's `+0x24` from its three arguments (`0x100805a8`) and
  whose space-2 arm first turns them through the manager's world placement. `CSun` calls it **twice
  every takt** from its object slot 3 (`0x1007ed40`): the first light takes the vector at `this+0x78`
  (`0x1007ee2a`), the second takes it **negated** (`0x1007eea8`) — the counter light the never-read
  `ContrLightOn` is named for. *Measured*: of the **72** sites in `Terrain.dll` that stride a light
  record by `0x5c`, exactly **three** write `+0x24` — slot 9's two branches and the manager's
  constructor at `0x1007fde1`, whose default is (1, 0, 0); the control is the same sweep, which finds
  the colour at `+8`–`+0x14` on 2 sites and the position at `+0x38`–`+0x40` on 1. The earlier round
  had mis-assigned slot 9, which is why it read as "no writer found"
  ([10-sky](README.md)).

- **Q:** What `CSun` does with a body's lifetime, for a body that started before the clock's start.

  **A:** closed 2026-09-19 as a **side effect** of the line above: the lifetime is the **span of the
  crossing**. Slot 3 takes the fraction of it that has run — `(now − this+0x28) ÷ this+0x2c`, clamped
  to 1 at `0x1007ed4c` — lerps θ from **−0.1π to 1.1π** (the constants 1.1 at `0x1009bb48` and −0.1 at
  `0x1009c1ac`, × π at `0x1009c084`, all four re-read by the coordinator), writes `(cos θ, 0, −sin θ)`
  to `this+0x78` and turns it through the `Rz(A)·Rx(B)` matrix at `this+0x38`. So the two constant
  angles place an **arc**, not a body: the directions this page had documented are its **top**, and its
  ends put the sun 15.5° and the moon 11.5° below the horizon. Mission 01's sun crosses for 525 s of
  its 900-second day, its moon for 300. The lens flare's second gate reads better for it too — the
  negated height peaks at `cos B`, so the sun *reaches* the top of its ramp at zenith instead of
  sitting there always ([10-sky](README.md)).

- **Q:** [M1] Which pass descriptor the sky's draw is given

  **A:** closed 2026-09-20, and it **overturns a
  premise this page published on 2026-09-19**. That round found the descriptor **near 700, far 50000, z
  range 1.0 to 1.0** at `0x100a3828` and reported that *nothing reads it*. It is read: the live copy is
  the 14-entry array at **`0x100a1d68`**, and the run at `0x100a3828` is a **dead duplicate**, written
  field by field by absolute address (`0x1007c450`), which is why no reference to its base exists.
  Nothing calls `SetPasses` by name because it is **slot 0 of `CPrimBuffer`** (vtable `0x1009ae18`,
  installed `0x10032a25`): `CShade`'s render setup (`0x10041370`) makes two prim buffers and calls it on
  each with `(4, 0x100a6060, 14, 0x100a1d68)` (`0x1004217a`, `0x100421e0`). Both tables are zero on disk
  and filled at load from the floats at `0x1009b0ec`–`0x1009b120`. **Re-read by the coordinator** off a
  continuous decode of `0x10040b10`: entry 0 takes near from `[0x1009b104]` = 700, far from
  `[0x1009b108]` = 50000 and both z from `[0x1009b11c]`/`[0x1009b120]` = 1.0, and the sky files **group
  1, layer 0** on all four draws. The second named handle is a clean negative: the item-pool reset
  (`0x100332b0`–`0x100336ea`) holds **no `call` at all** and only zeroes item `+4` and the pool counts,
  so it does nothing to the fog — control, its sibling `CPrimBuffer::Draw` (`0x10032c60`) has six calls
  in its first 130 instructions. **Why the negative failed is the lesson**: its control, `0x100a3800`,
  is not a camera descriptor at all but the **quad's vertex format**, bound for the draw item's `+0x194`
  (`0x100286ab`). A control has to be the same kind of thing as its subject
  ([10-sky](evidence/dome.md#a-pass-carries-its-own-near-plane-far-plane-and-depth-range)).

- **Q:** [M1] Whether `ForceSWFog` does anything outside `Terrain.dll`

  **A:** closed 2026-09-18: **no
  module reads it**, and it is entry 0 of `Terrain.dll`'s 36-setting page. A setting is read as
  `[index * 4 + 0x100a6cac]`, an address the loader relocates, so the readers are countable rather than
  searchable: 41 relocation sites name the page, all 41 carry a constant index, none is 0, and between
  them they cover 32 of the 36 — entries 1 `LightingOn` and 2 `SpecularsOn` either side of it are the
  control. Across modules the page is interface `0x1e` of `World3D.dll`'s settings registry, keyed
  `(index << 16) | id`, and the game makes exactly one cross-module settings read in its life:
  `RobotBestLOD`, from `AniMesh.dll`. `Ngi32.dll`, which would have to implement a software fog, does
  not import the registry at all. The engine's per-fragment fog stands ([10-sky](README.md)).

- **Q:** [M1] The fog heading's world axis: that the camera matrix's first column is the view
  direction is a guess.

  **A:** closed 2026-09-19: **it is the view direction, and the engine was already
  right.** Camera slot 28 (`0x100850f0`) asks the camera's attached `CGameObject` for placement type 2
  (`0x1008ae50`, the world matrix at the object's `+0x60`) and takes `m[0]`, `m[4]`, `m[8]`; the same
  call with the same type is what reaches the renderer, through the view's placement getter
  (`0x10082f60`) and a 100-byte camera block (`0x10081a58`) the device copies verbatim
  (`Ngi32.dll:0x100073a5`) before `0x10009450` builds the Direct3D view — whose **depth is `(m[0],
  m[4], m[8])·(p − E)`**, x is `−(m[1], m[5], m[9])` and y is `(m[2], m[6], m[10])`, with `E = (m[3],
  m[7], m[11])`. So the columns are forward, left, up and the eye, and the bottom row is (0, 0, 0, 1).
  The second, independent witness is `Control.dll` building a unit's first-person frame with columns
  look/side/up/eye and handing it out as the same placement type 2 ([10-sky](README.md)).

- **Q:** The sun sprite's extent unit, camera slot 27

  **A:** closed 2026-09-20, **and the engine was wrong
  by a factor of 2.3**. `CCamera` slot 27 (`0x100851c0`, vtable `0x1009c620`) is the viewport's **width
  in pixels over the view's field of view in radians**: *re-read by the coordinator*, it fetches the view
  at `+0x19c`, asks slot 15 for the viewport rectangle, takes `right − left`, `fild`s it and `fdivr`s by
  slot 17's answer (the float at view `+0x234`, which `Ngi32` halves into a cotangent projection at
  `0x10007055`; the reflection camera sets 1.7 rad at `0x1001ffd7`, which this entry had as *the
  game's* until 2026-12-05, the hero's camera part handing its view 1.3). Pixels per radian — and since the sprite's
  corners are screen pixels at z 0.999, the width and the field of view cancel, leaving a body's
  half-width at **`extent × 0.1625` radians**. Extent 1 is **18.62° across** and the shipped 0.4–3.3 span
  **7.45° to 61.4°**, against the engine's guessed 8°, so every body was being drawn at 43 % of its size.
  Fixed and pinned by two tests, one re-deriving the constant from the pixel rule at three screen and
  field-of-view pairs; a new `verify` check measures across ≥ up on **656 of 656** keyframes
  ([10-sky](evidence/day.md#the-sun-and-the-moon-are-drawn)).

- **Q:** How the weather is drawn

  **A:** closed 2026-10-01, **read**, and **seen** for the dust and the
  lightning; the rain stands on the read alone.
  - **Rain and snow** are `CRain` (`Terrain.dll:0x10075d00`) and `CSnow` (`0x10075560`), each owning
    one particle system (`0x10072b40`): **up to 1000 points** kept in the camera's box, from 2 to 50
    ahead and as wide and high as the view is at 50 (`0x100759dc`), the count 1000 × intensity ×
    min(1, V ÷ V₀). Each draw moves them by the velocity — **(0.5, 0, −4) a second for snow** plus a
    flutter of 0 to 1 on every axis, **(0.5, 0, −60) for rain** — wraps what left the box in at the far
    side (`0x10073410`) and spawns or drops to the count.
  - **The draw** is pre-transformed quads, 600 at most, depth test and write off, group 1 layer 8, in
    the `0x1000` pass after the world: a snowflake a square or a diamond 0.0195 × viewport width ÷
    field of view, shrinking with depth to a tenth; a raindrop 0.0065 wide, stretched from where it
    stood a frame before. Its colour is the keyframe's slot 19 with each channel held at `0x50` and
    alpha `0x96` (`0x1006ce63`, `0x1006d120`), unfogged; its material the start's `sky.wea` slot.
  - **The one gate is the camera's `ICamera2` mode, which must be 0.** Neither draw asks the
    landscape or a building anything, so it falls in the briefing, in command mode, through the
    cockpit and indoors — which is the "black field with stars" a doorway shows (Part 6, 28:15): the
    dust over the portal's fade quad, layer 5.
  - **Lightning** draws nothing itself (`CLightning`, `0x10071990`; its slot 4 is empty). Six seconds
    after a strike it draws the next one's time, rand ÷ 32767 × (1 − intensity) × 60000 ms on with the
    intensity held at 0.95 (`0x10071920`), then plays `env_lightning` at a point drawn anywhere over
    the landscape's box, 300 above the ground, sized (40, 40, 600), mirrored one time in two
    (`0x10071d70`). A bolt strikes the ground and does no damage. `env_lightning` is three blocks over
    0.75 s: a mode-1 sprite along (0, 0, 1), a kind-7 point light (7, 7, 10) of range 100 × the
    frame's 40, and `atm_light1.wav`. The flash is that light on the vertices, through the shade's own
    lighter; neither the sky nor the scene colour flashes.
  - *Measured* over the 29 atmosphere files: the snow slot is `SNOWFLAKE` on 23 and `DUST_ADD` on 6,
    and all 6 `DUST_ADD` files snow the whole day; the rain slot is `RAIN_DROP` on all 29, of which 8
    rain; 15 of 29 start some weather.
  - *Seen*: C03 M02's dust matches the engine's in count, size, shape and colour (about 35 against
    about 40 in a 500 × 320 patch of sky; Part 5 1:55, Part 6 2:00); the ground lights at 9:09.7,
    9:17.5, 9:25.6, 9:32.1, 9:46.9 and 9:54.9 of Part 6.5, gaps of 6.1 to 8.1 s against the read's 6
    to 9, each flash bright for about 0.4 s.
  - **This corrects [10-sky](README.md)'s own inference**: the world's view is not mode 1. The
    scene camera is mode 0, and the weather returns at any other mode yet is seen everywhere, so the
    sky's screen-wide quad is drawn there, first of all.
  - The engine drew no weather and now draws all three as read
    ([10-sky](evidence/weather.md#the-weather)). The engine's flash stops at the texture's own colour
    where the recording's goes on to a pale lilac-white, the stand-in of the lit colour held at 1.

- **Q:** Why the engine's haze is heavier, its ground paler and its clouds hard-edged

  **A:** raised from
  every briefing pair since Campaign 02 and closed 2026-10-01, **read** and **measured** against the
  recordings. Four causes for the ground and one for the clouds.
  - **The lit colour.** `UseDXLighting` is compiled 0 (`Terrain.dll:0x1005fcce`) and nothing writes
    it, so no device material is ever built: every lit item, mesh batch and landscape cell alike,
    goes through `CShade::ShadeIndexedStrided` (`0x1004df70`). It adds the material's ambient to the
    lights' sum and takes **the larger of that and the scene colour** (`g_FastProc` `+0x50`,
    `Ngi32.dll:0x100248a0`, `0x1001bdd0`, `0x1001d980`, `0x1001ffc0`). Past 1 a channel is kneed,
    c ÷ 6 + 5 ÷ 6 to 7 and 2 beyond, the diffuse is held at 1 and the excess goes to the specular
    (`0x1004f26d`–`0x1004f648`), which the device adds after the texture. The engine added the scene
    colour to every lit vertex and held the sum at 1.
  - **The fog** is each vertex's specular alpha, where the shade writes 1 − (d² − start²) ÷ (end² −
    start²) (`0x1004f187`–`0x1004f213`): linear in the **squared** distance, the same for landscape
    and objects. *Measured* on C02 M04 at briefing time 43.5 s: the generator is about 290 off and the
    fog ends at 498.5; a linear fog keeps 0.42 of it and leaves no green under 98, the recording's is
    (64, 77, 16), and the squared fog keeps 0.66.
  - **The blend space.** The game's arithmetic is on stored values; the engine decoded to linear,
    blended there and encoded, 22 levels paler on a half-fogged mid-grey.
  - **The ground's materials.** The landscape's UV unit is 1024, not 256 (`0x10035070`); stream 18
    maps a microtexture, track 1 of the same index of `Land2.wea`, drawn doubled; and a face's second
    byte indexes `Land1.wea`, drawn over the first on stream 14's alpha. Of 15011 edges between a
    two-material and a one-material face 7554 carry 1.0 and meet the second material and 7436 carry
    0.0 and meet the first. The engine had the mix reversed and the name from `Land2.wea`.
  - **The clouds** are the one lit sky item (flags `0x14`, `0x1007aaf1`) and carry a fog of their own
    from 5000 to a third of the dome's radius (`0x10077c43`), which keeps 1 at the apex, 0.77 on ring
    1, 0.07 on ring 2 and nothing from ring 3 out. The cap's `+0x3c` stream is its normals, not the
    clouds' colours, as [10-sky](README.md) had it.
  - *Measured*, recording against engine over the same areas: C02 M04's hill behind (35, 57, 11)
    against (37, 61, 13), where it was (91, 136, 27); C02 M01's near ground (27, 50, 11) against (29,
    53, 12), where it was (56, 93, 19); C03 M02's sky (158, 8, 21) against (161, 9, 22), where it was
    (102, 20, 20).
  - **The tool was biased**: `analysis/playthrough.py` wrote its JPEGs in the video's own BT.709
    values, read back as BT.601, so every grabbed frame's greens were about a tenth too bright.
  - Three stand-in rows leave the engine's table — the dome's fog, the linear decode and the lit
    colour held at 1 ([10-sky](README.md), [03-terrain](../03-terrain/),
    [02-texm](../02-texm.md)). Queued: C03 M01's lava, which this did not explain, and the lit
    colour's remainders.

- **Q:** What lies below the dome's rim, and which views carry mode 1.

  **A:** closed 2026-10-03; the
  line was **stale** as asked, and its remainder is **read** and **seen**. Both halves had been
  answered on 2026-10-01 by the weather's branch (`8a52927`): the scene's own camera is type 0
  and the sky's screen-wide quad is drawn there first of all, only type 1 skipping it
  (`Terrain.dll:0x1007a325`, re-read by the coordinator: `call [edx+0x60]`, `cmp eax, 1`). What
  was left was what the quad paints and what the device is cleared to under it.
  - **It paints the fog colour, not the scene colour.** Its colour is in its vertex stream: the
    stream block at the sky's `+0x1f4` gives the diffuse as the sky's `+0x70` at a stride of 0
    (`0x10079698`), and the sky's draw writes the fog colour there every frame (`0x10079b3f`),
    three instructions after making it `FOGCOLOR`. The item is unlit, so the material block the
    earlier derivation leaned on never reaches it; that block only supplies no texture and
    blend mode 0, opaque (`CShade` slot 3 with index 0, `0x100785f5`).
  - **The colour buffer is never cleared.** `World3D.dll!stdRenderGame` opens a frame with the
    render's slot 10 (`0x10013ca1`), whose one `IDirect3DDevice7::Clear` passes
    `D3DCLEAR_ZBUFFER` alone (`Ngi32.dll:0x10007d32`, re-read: `push 2`, z 1.0). The control: of
    `Ngi32.dll`'s three calls through `+0x28` the sweep finds that one as the only device
    `Clear`, and none of its three surface blits can fill. So the quad is the frame's clear.
  - *Seen*: C02 M04's briefing at 43.5 s (Part 4, 16:12.5) shows (106, 172, 22) in the band
    below the dome's rim, against a horizon of (107, 172, 25) and a scene colour of
    (86, 111, 67); C03 M02's opening shot (Part 6, 0:49.7) is one red through the rim.
  - **The engine was right in effect**, clearing to the fog colour; the clear is now named for
    the quad and pinned, and the M1 row is gone
    ([10-sky](evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).

- **Q:** What the colour filter's slot 5 computes.

  **A:** closed 2026-10-03; the line was **stale**
  as asked — read on 2026-09-22 (`6bed1b9`): the object is the shader component's one state,
  and slot 5 (`Terrain.dll:0x1004f900`) returns green = min(255, 7 × 0.33 × (R + G + B)) with
  red and blue 0 and the alpha kept (re-read by the coordinator; the constants at `0x1009b360`
  and `0x1009b35c` are 0.33 and 7.0). What was left was that the engine drew nothing of the
  infrared. **Read through, seen, and drawn.**
  - The state's bit is read in nine places, all in `Terrain.dll`. The shade's two lighters
    (slot 8 at `0x1004e0ad`, slot 3 at `0x1004c6bd`) turn the item's material diffuse, specular
    and ambient and the scene colour into 7 × 0.33 × (R + G + B) of green, in floats and
    unheld, **before any light is summed**; slot 4 puts an effect sprite's diffuse through
    slot 5 (`0x1004f8ee`); the sky filters its fog colour and every dome vertex colour
    (`0x10079b1e`, `0x10079ba1`); the sun filters slot 17's colour and skips the flare and its
    lift of the main light (`0x1007d95f`, `0x1007e7ee`); the snow and the rain filter their one
    colour. The item renderer's two tests sit behind `UseDXLighting`, which ships 0.
  - **No light's colour, no texture and no fog range is touched**, and the camera sets the bit
    for its own render and clears it before it returns (`0x1008481a`), so the HUD is left as
    it is. The sky's `0xff00ff00` is its constant white through the filter — **a vertex
    colour, not a write mask**, as this queue had it.
  - Counts: of 414 calls through a slot 7 across the install six test the flag, and of 658
    through a slot 5 six pass a colour to the state just tested; the control is that the sweep
    finds the three callers already published and three more.
  - *Seen* once: C02 M04, Part 4.5 (C9kZR__WpIQ), 3:14.9–3:15.5 — the lamp goes white, the sky
    from (181, 214, 64) to (0, 253, 0), sunlit ground from (101, 111, 23) to (0, 252, 0), and
    the radar's red dot stays (220, 46, 4). One flip in 4995 cockpit frames of 8107 sampled
    every 3 s over all 19 recordings; the control is the repair and camouflage lamps, lit on
    48 of training mission 1's 49 cockpit frames.
  - **The engine was wrong**: it had the switch and drew nothing. It draws the view now, and
    the M9 row loses the infrared. Not read: which game views share the unit's view flag — the
    engine applies it in every play view, the briefing excepted
    ([10-sky](evidence/colour-and-fog.md#what-the-infrared-does-to-a-frame)).

- **Q:** The weather's remainders

  **A:** closed 2026-10-03, all four.
  - **The rain's flags `0x102`**, *read*: the sound is the 3D sound object's plain kind
    (`Ngi32.dll:0x1000cab0`, `0x1000e980`); `0x2` is the `DSBPLAY_LOOPING` its play passes
    (`0x1000eb15`) and `0x100` is `DSBCAPS_CTRLVOLUME`, what the volume slot waits for
    (`0x1000eb7e`). No flag asks for a 3D buffer, so it is heard alike from everywhere. The
    engine was right, and what was *inferred* is read; the M5 row is gone.
  - **The lightning's ground**, *read* and *measured*: the world's slot 8 with mask `0xfff` —
    the static at `0x100a6f54` is zero in the file and written by `0x100723d0` — nothing shut
    out, asked from the map box's floor. The landscape answers twice, without the liquid's
    sheet and without its bed, and keeps the nearer (`0x100218de`–`0x10021b79`). Of 118800
    lattice points over the 33 maps, 111446 have one face, 7353 a sheet and its bed, one lies
    on a shared edge and none has no face; **the bed is the answer on 7353 of 7353**. The
    engine took the sheet, and is fixed; the M5 row is gone.
  - **Who gives a camera a mode**, *read*: it is a camera *type* — the binary's own word,
    "Invalid camera type" — which `CCamera` makes of its name, 2 `REFLECTION_SHIFTED`, 1
    `REFLECTION`, 0 otherwise (`0x10083a54`), and hands over at `0x10085365`. Of the 38 calls
    through `+0x5c`, 36 push an argument and that one passes a value in a register with
    nothing on the stack; the control is slot 24, 8 of 65, all its getter. Every camera runs
    the sky's pass; only type 1 skips the quad; the weather and the flare are type 0's alone.
    Who calls the routine that hands it over is queued.
  - **The weather in a room**, *read* and *seen*: **it is not drawn there**, and the page's
    "it falls indoors" is taken back. `CBuilding::Render` ORs `0x200` into the view's flags
    while the camera stands in one of its rooms (`0x100599dc`–`0x10059a06`), and
    `CCamera::Render` withholds the weather's pass from a view carrying it (`0x10084790`,
    re-read). *Seen* on C03 M02's Small Bunker (Part 6): dust at the doorway at 28:16, none
    inside at 28:20 and 28:34, back outside at 28:42. The engine drew it indoors, and is fixed
    ([10-sky](evidence/weather.md#the-weather)).

- **Q:** The lit colour's remainders

  **A:** closed 2026-10-03, all four, and two of them were one
  fact.
  - **A point light's highlight**, *read* through (`Ngi32.dll:0x100166b5`–`0x10016750`):
    2 (n·L) n − L against the vertex's unit vector to the eye, over the light's distance,
    squared `power − 1` times, times the light's falloff, times light colour × material
    specular. The two colours are packed × 255, rounded to nearest and held to a byte
    (`0x1001d940`, called at `Terrain.dll:0x1004f69f`). The engine took neither, and takes
    both now.
  - **The clouds' light list**, closed by *measurement*: which object's list rides along stays
    unread, and it does not matter — the lighter passes over a vertex past a light's range
    (`0x100165bb`), the cap's nearest vertices are 5000 up at the apex and 4580 up by 5341 out
    on the first ring, and of the 618 light blocks the largest range is 300 (`r_lightray_w`).
    One caveat, not rounded off: the lightning's light is 4000 ± 200 through its bolt's frame
    and reaches a first-ring vertex only from a strike 5341 away on ground more than 80 above
    the eye, for under a hundredth of its colour. **The engine's two lights were right**, and
    the row now says why.
  - **A sprite's fog** runs on the squared distance now, as the world's does. A narrower
    stand-in stays: the game puts one factor on a sprite's four corners, from the distance its
    item is built with (`Terrain.dll:0x1003c340`), where the shader takes each pixel's own.
  - **The "Outpost's" face** is Enemy 1's **Medium Mine** (`mmine01.dat`, mesh `fr_m_mine`),
    and its lavender was the **second light's highlight, which the game does not take**:
    `CSun`'s constructor calls the light manager's slot 18 with 0 on its second light and no
    other (`0x1007d023`–`0x1007d03b`), which sets bit 1 of the record's `+0x4c`
    (`0x10080aea`), and the shade asks no highlight of a light carrying it
    (`0x1004ed81`–`0x1004edb7`; all three re-read by the coordinator). `Effect.dll` has no
    call through `+0x48` at all — the control, the same sweep finding 91 through `+0x18` and
    `+0x34` — so every effect's light does leave one. The slope at briefing time 54 s:
    recording (139, 13, 23), engine before (191, 44, 74), after (142, 17, 27).
  - **A light's direction** goes into an item's frame by the transpose of the frame's 3 × 3,
    unnormalised (`g_FastProc +0x8c`); which shipped frames carry a scale is queued
    ([10-sky](evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).

- **Q:** [M1] Which shipped frames carry a scale: the shade puts a directional light into an
  item's frame by the transpose of the frame's 3 × 3 and normalises nothing, so an item drawn at
  scale *s* takes *s* times the light.

  **A:** closed 2026-10-10: **one frame of the install's
  does, and it is no scaled object's** — the consequence the line drew was wrong. The frame the
  shade lights an item in is the class its own panic names `N3DSCALEDMATRIX`
  (`Terrain.dll:0x100a1644`): a matrix with its scale kept *beside* it (`+0x50`, the
  reciprocals at `+0x5c`, a class word at `+0x6a`), whose constructor (`0x100291a0`) divides
  the axes' lengths out of a class-4 or class-8 matrix. Four classes are ever made — 1, the
  identity, for the landscape's cells; 2, the sky's layers and the clouds; 4, the mesh draw's
  (`0x10048f50`), a node's matrix with the mesh's scale beside it; 8, `RenderEffect`'s, whose
  sprites are not lit — and `SetScale` (`AniMesh.dll:0x10014770`) and the pose walk multiply a
  node's translations and nothing else. So **a scaled object is lit as an unscaled one**: 216
  of the 864 placements carry a scale and none carries it in a matrix. All five builds of
  `g_FastProc`'s `+0x8c` are read now (`Ngi32.dll:0x10024260`, `0x1001ba50`, `0x1001f910`,
  `0x1001ca90`, `0x1001ca00`) and none normalises.
  - **What is left is a pose key's own matrix**, which `Ngi32.dll:0x10017e60` builds without
    normalising: (1 − *n*) I + *n* R at a squared length of *n*. *Measured* over 34049 keys in
    435 meshes, the count run again by the coordinator: 34038 give a rotation to within
    0.00017, 9 are all zero, `R_M_03`'s key 78, (0, 0, 71, 0), is the identity to 0.00001, and
    `o_tur_ba_09`'s key 20, (−32767, 0, 0, −32767) — the Large turret 09's `BTHQ_m1o1` at
    frame 47 of 102 — turns 116.57° and stretches √5 across its z. The control is the same
    formula on a quaternion of squared length 4, which gives the 5 its matrix's axis measures.
  - **The engine's unit light was right, and the census found a bug beside it.** Both readers
    normalised any key that was not zero, which made a **half turn about y** of the Medium
    chassis's left middle wheel at frame 19 of its roll's 21, where its five siblings hold a
    zero and the game's matrix is the identity. `key_rotation`, Rust and Python, takes the turn
    of the game's matrix for the two odd keys and leaves the other 34038 as they were. The
    stretch is not taken, which is what the M1 row says now; it and what was not enumerated
    are queued ([10-sky](evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).

- **Q:** [M5] The line a room's mesh is asked along: the direction at the mesh's `+0x150`, whose
  writer is not read.

  **A:** closed 2026-10-10: **the room node's own z, as the engine had it —
  and the line's premise was wrong**, the triple at `+0x150` being no direction. It is the
  mesh's **scale**, the object's `+0x158` seen from interface `0x20` eight bytes in: (1, 1, 1)
  from the constructor and written by `SetScale` alone (`AniMesh.dll:0x100147ca`, as `+0x154`
  of the interface it is entered on), and the zeros slot 7 compares it with at `0x10026b40`
  are (1, 1, 1) once their initialiser has run (`0x100121f0`; both re-read by the
  coordinator). The node visitor (`0x100106d0`) brings the point into the node's frame and
  divides it by the scale; the triangle visitor (`0x100107a0`) passes a face whose stored
  normal has no z, tests x and y against its three edges and counts it under or over the point
  by its plane's height. *Measured* over the install's 177 rooms in 21 meshes, 125 points a
  room: on all 22125, 13345 of them inside, the game's reading and the engine's agree, and a
  line along x or y would too, the rooms being closed shells. The control: with each room's
  most level face left out, x and z part on 201 points. Nothing in the engine changed but the
  comment; the stand-in and its row are gone
  ([10-sky](evidence/weather.md#the-weather)).

- **Q:** Who calls `CCamera`'s `+4` slot 14 (`Terrain.dll:0x100852e0`), the routine that hands a
  camera's type to the buffering camera's slot 23.

  **A:** closed 2026-10-10, out of the flag's
  enumeration and outside the batch: **`World3D.dll`, for every object it makes**, a scene
  camera among them — `CreateObject` with 0 once the object is loaded (`0x10007d1a`) and with
  the game clock's word (`0x10032a38`) before it returns (`0x10007e6e`, a call through `+0x38`,
  re-read), `AddObjectToGame` and its siblings likewise. The mirror's camera is the
  landscape's: its own slot 14 (`Terrain.dll:0x1001fcd0`) builds the camera by its name, calls
  its slot 14 with the argument it was itself handed (`0x1001ff0e`) — the one call that gives
  a view a type other than 0 — and sets its flag word to 1 (`0x1001fff7`). The camera branch
  of the same round reached `0x10007e6e` from the other side, as the attach at which a mesh
  makes its view lights ([10-sky](evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad),
  [03-terrain](../03-terrain/README.md#what-isnt-known)).

- **Q:** [M1] Whether slot 17's alpha reaches a body's sprite: the sprite's four vertices carry slot 17's colour (`Terrain.dll:0x1007cd98`), alpha and all, 50 of 255 or less on 249 of the 656 keyframes, and what the device does with it is not checked against a frame ([10-sky](evidence/day.md#the-sun-and-the-moon-are-drawn)).

  **A:** closed 2026-10-31, read and seen, **and the engine was wrong**: it reaches the blend, both of it. `CSun`'s constructor gives the sprite's block render phase 2 (`0x1007cabf`), the item hands that to `SetPhase` (`0x10030386`), and in `Ngi32.dll`'s records for that phase (`0x10034cb0`, `0x10034b30`) the stage multiplies colour and alpha by the vertex's. So under blend 4 the disc is the texture × slot 17's rgb at the texture's alpha × slot 17's. The control is the flare's two blocks, which take the same phase (`0x1007cbc4`, `0x1007ccc9`) and whose intensity is a vertex alpha and nothing else. No black disc is ever painted: of the 84 black keyframes the 54 at 255 lie outside every body's window and the other 30 carry an alpha of 0. *Seen* at C02 M03's briefing, 10 s in, slot 17 (228, 239, 39) at 114 (Part 4, 0:42): the disc's core is (143, 183, 34) in the recording, (202, 238, 147) in the engine before and (142, 185, 34) after; the brightest pixel (162, 192, 44), white, and (163, 192, 39); the sky, the control, (106, 152, 35) and (109, 154, 38). `parkan_sim::sky::body_colour`; the stand-in and its row are gone.

- **Q:** [M1] The one stretched pose key: `o_tur_ba_09`'s `BTHQ_m1o1` at frame 47 of 102, a turn of 116.57° stretched √5, whether a controller ever plays it; and a scale's other ways in, the placements `Control.dll` gives a unit's parts, `SetScale`'s callers on a unit and two stores at `+0x6a`.

  **A:** closed 2026-10-31 for all but the frame, which stays queued: **no controller plays it.** Both records naming that turret give the node one channel of frames 42 to 46 and have no states. All eleven keys that are no unit quaternion stand one frame past their node's channel: of 15 pairs of key and record **0 are reachable**, and the frame before each, the control, is reached on 15 of 15. `SetScale`: of 117 calls at `+0x3c` 39 have its shape, those on interface `0x18` are `World3D.dll`'s four adders, no module imports the three mirror adders, and of `AddNewObjectToGame`'s six callers only the two type-10 scenery sites hand a real scale (`iron3d.dll:0x100a4334`, `0x100a43e4`). `Control.dll`'s nine `PlaceObject` calls multiply no axis — six translations, two a camera's, one the walker's turn about a pivot. The two other `+0x6a` stores are no frame (`ai.dll:0x10002a5e`, a static identity; `Behavior.dll:0x10036311`, a 7 beside a `0xf`). The engine was right to leave the stretch out; the stand-in and its row are gone ([10-sky](evidence/colour-and-fog.md#the-lit-colour-is-the-games-own), [04-missions](../04-missions.md)).

- **Q:** Two counts of slot 17's black keyframes that do not agree:
  [10-sky](evidence/day.md#the-sun-and-the-moon-are-drawn)'s 31 of 576 inside a body's window and 53
  of 80 outside it, quoted in `parkan_sim::sky` too, come out 12 of 541 and 72 of 115 by start and
  lifetime.

  **A:** closed 2026-11-10, measured, **and neither pair was a body's window.** The first was
  the verifier's own count, which asked every start opcode's window — rain, snow and lightning as
  well as the sun and the moon — so the six skies that snow `DUST_ADD` or storm all day counted
  whole days as inside; it reproduces exactly. The second took the lifetime for the window, and the
  lifetime only paces the arc: the start opcode makes the body and the stop deletes it
  (`CAtmosphere::HandleEvents`, `Terrain.dll:0x1006ffe6`–`0x1007000d`, *"Unable to delete atmosphere
  object"*). From start to stop, **12 of 545** keyframes are black inside a body's window, every one
  a window's first or last (six starts, six stops) and every one at alpha 0, and **72 of 111**
  outside, 54 at 255 and 18 at 0; the four between the two counts are the two 24-hour skies' 22:00
  sun start and its 24:00 stop, which never fires, none of them black (*corrected 2026-12-18*: the
  game scales a stamp in 32 bits, so those two skies' late stamps wrap and the 24:00 stop fires, at
  10:11:29; see the prologue's ground, below). **The claim stands**: a black
  slot 17 never paints a black disc. The weather's windows are the control, putting 7 black
  keyframes at 255 inside a window, all of them weather's and none a body's. The engine changed only
  its comment, and `verify` pins every number
  ([10-sky](evidence/day.md#a-black-slot-17-and-a-bodys-window)).

- **Q:** [M1] What the four rays of `CShade::EndDraw` (`Terrain.dll:0x10052d60`) test, with the
  filter {2, 0, 0, 0, 0, `0x8008`, 0, 0}, and the sun's ray's far end, half a figure of the view's
  (`ebp - 0x60c`) that is not traced, so the engine asks 10000 along.

  **A:** closed 2026-11-10, read
  and measured, **and the engine was wrong on the ray.** **`ebp − 0x60c` is the camera's far
  plane.** The draw fetches the camera's eight-word parameter block into `ebp − 0x61c` through
  camera slot 7 (`0x1007d991`–`0x1007d9a1`; `CCamera` `0x10084910` copies its `+0x13c`), and the
  word is the block's `+0x10`, which the draw's own projector takes for the far plane, accepting a
  point with near ≤ depth ≤ far and writing z = far(d − near) ÷ (d(far − near)) (`0x1007f290`,
  `0x1008bca0`); the ray ends ½ × far along the body's way (`0x1007dcca`–`0x1007dd8c`, the 0.5 at
  `0x1009a1fc`). So it reaches **500** from a unit's own camera, far 1000 on all 61 camera
  components (`Control.dll:0x10023937`), and **350** from the outer, command and briefing cameras,
  far 700 (`iron3d.dll:0x10038b5e`, `0x10036dba`, `0x10031532`), and the read settles which of a
  camera's values 0 and 1 is near and which far, which every doc had as a guess. *Re-read by the
  coordinator*: the block's address, the 0.5 and the outer camera's 700. **The four rays lay a
  robot's shadow.** `BeginDraw` (`0x10051590`) gates class 4 on `RobShadowsOn` (1) and everything
  else on `BldShadowsOn` (0), at most `MaxShadowsQty` (20) a frame, and no `shade.cfg` ships; for
  *r* < 10 `EndDraw` drops each corner of a 2*r* square along the light from 4*r* above to 100
  below, and the hits give the faces the square is laid on and its strength, the mean of 1 − 0.0001
  *d*² × 0.2 × the light's weight, so the shadow fades as the robot rises. The filter's mask is the
  landscape alone, and `0x8008` maps to bits on **0 of 275882** faces, against the water's `0x02` on
  3630 and the bed's `0x2000` on 6102. The engine takes each camera's far now and asks half of it;
  **it casts no shadow**, a stand-in queued with the three parts of the read that are *inferred*
  ([10-sky](evidence/day.md#the-lens-flare),
  [07-objects](../07-objects/evidence/shadows.md#a-robot-casts-a-shadow-on-the-ground-under-it)).

- **Q:** The prologue's ground

  **A:** closed 2026-12-18, read and measured, **the engine wrong and fixed**,
  and it **corrects docs/10's account of the two 24-hour skies** and the entry of 2026-11-10 above,
  where it stands. It is the sun's place, not anything that falls with distance. The game scales a
  keyframe's stamp, clock seconds × day length ÷ 86400, in 32 bits: a two-operand `imul` keeps the
  low half and an unsigned `div` takes it over 86400 (`Terrain.dll:0x1006d545`–`0x1006d553`, re-read
  by the coordinator; the same at five more sites). Only a day longer than 49,710 s overflows, and
  only the two 24-hour skies, C01 M01's and C05 M02's, have one: 8 of the 656 keyframes wrap, 20:00 to
  06:11:29, 22:00 to 08:11:29 and 24:00 to 10:11:29. C01 M01's clock opens at 09:55, so its first takt
  fires the first sun's start, its stop and the second sun's start: the sun over the briefing is the
  second, 8° up and setting, not the first at 60°, and flat ground takes 0.19 of red from it, under
  the scene colour's floor of 0.33. The recording's 76–79 s is briefing 72–75 s; at 73.5 s the near
  ground is (22, 6, 0) against the recording's (19, 5, 1), where the engine had (51, 13, 0), and the
  Large Factory's front (104, 16, 1) against (104, 17, 4), where it had (182, 41, 1). The control is
  the rock pile facing the low sun behind the camera, which went brighter, (82, 24, 6) to (121, 30, 5)
  against (119, 29, 6), so this is no dimming; the fogged hills did not move.
  `parkan_sim::sky::stamp_seconds` and `Atmosphere.real_seconds` wrap the product as the game does,
  pinned by unit tests and an install test of the 8 of 656. The prologue's sky is queued (`bfa2994`;
  [10-sky](evidence/day.md#how-a-keyframes-clock-becomes-an-event-time),
  [11-effects](../11-effects/evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** Whether a scaled object is lit as an unscaled one, against a frame

  **A:** closed 2026-12-18,
  measured and read, **the engine right**. C02 M03's briefing at 10 s (Part 4, Qqs8_i9IeUU, 0:42)
  frames the tip of the `s_tree_06` placed at (1074.7, 1468.4) at scale 3, about 70 m off, where the
  fog, ending at 465, keeps 0.98, and the second light, (0.79, 1.0, 0.53), falls on the leaf. The leaf
  at the foot of the frame is (54, 64, 5) in the recording and (55, 66, 3) in the engine; lit with the
  scale left in its normal the engine would draw (89, 98, 6). The control is a piece at the frame's
  right edge, (44, 56, 7) against (42, 56, 4) unit and (50, 62, 4) scaled. `Control.dll:0x10004690` is
  `IControl` slot 12, (this, kind, matrix): kind 3 writes `+0x264`, kind 1 `+0x2a4`, kind 2 both and
  the placement `+0x2e4`. Of the install's 375 calls through `+0x30`, 60 push three words and eleven
  hand an `IControl` a matrix: seven a `GetPlacement` copy with only its translation moved, three a
  frame of unit axes as the hero leaves a bot, and one in `Behavior.dll:0x10014530`, which nothing
  references. None has an axis longer than 1. Part 1's rock at 6:40 was not needed (`65d2710`;
  [10-sky](evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).

- **Q:** What dims the hero's panel figure in the Teleport's pod room

  **A:** closed 2026-12-18, read and
  measured, **the engine right**, and it **corrects the twentieth round**, whose "nothing read carries
  a colour from the unit, its parent or its floor" (Mission 04, *Teleport*) is corrected where it
  stands. It is the hero's camouflage. In training mission 4's recording (xoPlGMdKVSY) the camouflage
  lamp, slot 2, is lit at 360, 400, 409 and 418 s, its icon at 205–211 against the infrared lamp's
  130. A camouflaged draw puts the floor face's material into every batch
  (`AniMesh.dll:0x10013595`–`0x100135b2`), and mode 2 overwrites only the self-light and the textures
  (`Terrain.dll:0x1004574c`–`0x10045788`), so the two lights fall on the floor's diffuse: black on the
  pod room's `B_COMP_4G`, 0.71 on `B_MTP_02L`, (0.87, 0.41, 0.47) on the stair's `B_MTP_01`. The
  dimming is inside the lighter, not after it: over the figure the 5th percentiles hold from the
  open, (94, 157, 75), to the chamber, (90, 152, 72), while the 95th of red and blue fall by 0.77,
  where a stage after the lighter would lower both; and it is not fog, for every Mission 04 horizon at
  that hour has more red than green and the figure green over red. At 408.0 and 411.4 s, between two
  floors, the figure is lit whole for one sample. The engine, camouflaged on the pod room's floor,
  draws the figure a flat (104, 128, 86), the 127 green held up to the scene colour (104, 57, 86) at
  01:30, and uncamouflaged lit, median green 172: the render behind "the engine lights the figure the
  same everywhere" had camouflage off. An install test pins it (`02c8465`;
  [10-sky](evidence/colour-and-fog.md#the-scene-colour-is-a-floor-under-every-lit-vertex),
  [35-hud](../35-hud/evidence/target-panel.md#what-mode-2-does-with-the-colour)).

- **Q:** The plant in C02 M03's briefing shot

  **A:** closed 2026-12-18, measured, and **its premise
  overturned: the engine fogged it all along**. The plant is the `s_tree_06` placed at
  (1042.1, 1043.9) at scale 4, 486 m from the eye, past the fog's end at 465, and briefing time 10 s
  is the recording's 0:42. The engine's leaf is (106, 147, 36) against a sky of (110, 153, 38), the
  recording's (106, 146, 36) and (108, 152, 38). The "pale white" was the screenshot's alpha: an
  opaque batch writes its texels' alpha into the frame, the leaf's mean 130, and a viewer that lays a
  picture over white showed (180, 200, 143). The window never showed it, for wgpu's `Auto` alpha mode
  takes `Opaque` on Metal. `parkan_render::capture` now writes every alpha as 255, pinned by a unit
  test and an install test that fails without it. A picture the engine wrote before `21e0ac9` can show
  a viewer what the window never drew, wherever it was looked at rather than measured by its colour
  channels (`21e0ac9`; [10-sky](evidence/colour-and-fog.md#fog)).

- **Q:** Whether the engine's cockpit carries the briefing's seconds on the sky's clock

  **A:** closed
  2026-12-18, **read, and the engine right**. The sky's clock is `World3D.dll`'s game time, which
  stops only through `PauseGameTime`; `iron3d.dll` calls it, and `ResumeGameTime`, from one routine,
  `0x1005f620`, whose five callers are the game menu (`0x100656d3`), the help screen opening and
  closing (`0x10067895`, `0x10067935`), the Pause key (`0x100710e9`) and Esc while the pause byte is
  set (`0x1008d85c`); the briefing's start (`0x10031130`) calls none. The engine's sky reads the
  play's clock, which runs under the briefing and which Esc leaves where it stands, so
  `--skip-briefing --ticks N` is a briefing skipped at once; the read now sits in `App::sky_seconds`,
  and `the_cockpit_opens_on_the_sky_the_briefing_has_carried_on_to` holds five seconds of briefing on
  the sky's clock past Esc. Its remainder, the mission's loading, which the game's clock was taken to
  count and the engine's does not, was queued with the sky's `+8`; **corrected** 2026-12-18 by the
  twenty-eighth round: nothing writes the `+8`, and the 3.5 to 4.0 s the prologue measured was that
  run's phase on the machine's clock, not the loading
  ([10-sky](evidence/day.md#where-the-clock-starts)).

- **Q:** What turns the prologue's nebula

  **A:** closed 2026-12-18, read and measured, **and the
  twenty-sixth round's turn corrected**: nothing turns it; it slides. Every takt the sky's update
  (`CSky` slot 3, `Terrain.dll:0x1007ac60`, handed the game time at `0x10070b3f`) writes all three
  coordinate sets again as (Kx/R + o, Ky/R + o): the nebula's offset (Δ mod 300000)/300000 on both
  (`0x1007aba0`), a tile along its diagonal every 300 s; the stars' on both every 100 s
  (`0x1007abe0`); the clouds' on x alone every 50 s (`0x1007ac20`). One diagonal offset, (0.130,
  0.252, 0.258, 0.260), fits the recording at 35, 72, 73.5 and 74.5 s within 1.9 to 2.1 levels,
  where the unslid cap stood 24.5 to 47.6 off and the turn of 19° to 23° 11.6 to 15.0, a shift and a
  turn about the apex looking alike through the thin arc of sky over the hills; the control, the
  same reconstruction against the engine's own frame, agrees within 0.3. The engine slides the three
  sets now, and its frame at 73.5 s stands 8.3 levels from the recording's, from 37.9
  (`the_prologues_nebula_has_slid_a_quarter_of_its_tile_by_73_s`, and a unit test of the periods).
  **Found on the way**: the stars are drawn, as the nebula's second texture at 15 times its scale on
  a device of render phase 4 (`0x10078633`, `0x100795e4`–`0x10079657`), which is what `ENV_STARS`'s
  blend bit 0 is for, creating `STAR0.0` for texture stage 1; docs/10 had had them "built and never
  drawn" since 2026-09-20, and the engine draws them now. And the game clips its world at a far
  plane of 700, so at C01 M01's 35 s the recording shows the nebula where ground lies 794 and 822 m
  along the view, which the engine draws in the fog's colour: a stand-in read since, M1, in
  `camera.rs` ([10-sky](evidence/dome.md#the-layers-drift),
  [The stars ride the nebula's draw](evidence/dome.md#the-stars-ride-the-nebulas-draw)).
  *Coordinator re-read*: `0x1007aba0`'s `div` by `0x493e0`, 300000.

- **Q:** What the sky's `+8` holds, the stamp the layers' slide is measured from

  **A:** closed
  2026-12-18, **read, negatively, with a control, and the twenty-seventh round's loading
  corrected**: nothing writes it. `CAtmosphere` makes the sky itself (`Terrain.dll:0x1006f1ba`),
  whose 0x560 bytes come from `HeapAlloc` with flags 0 (`0x1008ea30`); the sky's constructor writes
  its two tables and `+0xc` on (`0x10078180`), and its slot 2 stores nothing (`0x10079720`). None of
  the module's 1159 stores to `[reg + 8]` reaches the object, where the same search finds the
  constructor's `+0xc` (`0x10078224`), *the control*. The time it is taken from is `World3D.dll`'s
  game time, `timeGetTime` less the pauses (`0x10006c11`–`0x10006c44`), whose offset only a network
  time message writes, `SetGameTime` imported by no module; so where the layers stand in their slide
  is the machine's uptime less four bytes the heap left, and the 3.5 to 4.0 s C01 M01's prologue
  measured past the briefing's camera was that run's phase, not the mission's loading. A body's
  `+0x28` is stamped with the game time less the whole seconds from its keyframe
  (`0x1006ff6e`–`0x1006ffe1`), as the engine has it. The engine's `App::sky_seconds` is unchanged; a
  STAND-IN in `scene::sky_layers` and a row in the README's *Settled* say the phase is the machine's
  ([10-sky](evidence/day.md#where-the-clock-starts)).

### Effects and sound

- **Q:** **What a round a blast destroys in the air plays**

  **A:** closed 2026-12-23, read and measured,
  **the engine wrong and fixed**: the shield's stars. Its contact record is reset at each pass and names
  object 0 (`Control.dll:0x1001f3a0`–`0x1001f3ae`, `0x1001c077`–`0x1001c10f`), so its end takes the
  branch of a record without a face, surface 10 (`0x1001147e`, `0x1001150b`), and plays the `.exp`'s
  slot 11, standing on end. Of the 66 rounds 50 name one, 11 have only slot 0, which plays, 2 nothing and
  3, beams, no `.exp`. *The control*: all 58 `.exp` that end a round at its range, which take the same
  branch with nothing struck, leave slot 11 empty. No recording was found to show one
  (`a_round_a_blast_takes_in_the_air_plays_its_explosions_shield_slot_on_end`)
  ([10-sky](evidence/weather.md#the-stars-are-a-round-a-bubble-stopped)).
  *Coordinator re-read*: the record's fill, its reset and the surface.

### Mission 04, *Teleport*

- **Q:** What turns a unit's own two lights down by the floor it stands on

  **A:** narrowed 2026-12-15, read:
  **the stair's step is a colour**, × 0.83, 0.48 and 0.61 by channel, so no scale on a light's direction
  explains it, and **nothing read carries a colour from the unit, its parent or its floor**
  (*corrected 2026-12-18*: under camouflage the floor's does, for the camouflaged draw puts the floor
  face's material into every batch, and the step was the hero's camouflage; see
  [Sky and rendering](README.md), the pod room's panel figure). The draw
  item's material is the batch's own phase (`Terrain.dll:0x100454ac`–`0x10045524`, copied at
  `0x10045635`–`0x1004564e`), whose diffuse the lighter reads (`0x1004e026`–`0x1004e049`); the light
  manager's slot 7 copies a light record whole and turns only its place and direction
  (`0x1008036c`–`0x10080384`); a directional light's colour goes to the lighter as stored
  (`0x1004ecd4`–`0x1004ecf7`); and the mesh's handles to the two lights, `+0x264` and `+0x268`, are read
  by slot 28 alone (`AniMesh.dll:0x10005a13`–`0x10005b1e`), the displacement sweep finding both `lea` of
  the handle array as its control (`0x100070fc`, `0x1000b58f`). A writer that reaches the two through
  their manager by index is queued. `analysis/slotcalls.py 0xe 3` misses the two known colour setters
  (`0x10005a7a`, `0x1000b5c9`), a search that does not discriminate here
  ([10-sky](README.md#what-isnt-known), [35-hud](../35-hud/evidence/target-panel.md#what-mode-2-does-with-the-colour)).

- **Q:** What reaches a unit's own two lights through their manager, not through the mesh

  **A:** closed
  2026-12-15, read, **a negative with its control, the engine right**: **nothing does.** All 72 of the
  install's index computations by a light record's stride, `0x5c`, are in `Terrain.dll` (the coordinator
  counted them again): 47 in the light manager's constructor and its 23 slots (vtable `0x1009c1f0`), and
  25 in five routines that read or copy light lists and store nothing through the index. Interface `0xe`
  is asked for four times in the install:
  - `AniMesh.dll`'s, at the mesh's `+0x28`, called 13 times. The pair's handles (`+0x264`, `+0x268`) are
    read by slot 28 alone, whose one caller is the set-up, and nothing else touches `+0x238` to `+0x26c`.
  - `Effect.dll`'s light emitter, which writes only the record its slot 12 gave it.
  - `iron3d.dll`'s model view, which lights only its own.
  - The gather's, which writes nothing.

  The gather takes a fresh pool entry for each draw (`0x1004aa70`), and nothing per floor reaches it: the
  room flag `0x200` is read only by the weather pass. A sweep for `0x200` tested after a camera's flag
  word finds none, where the same sweep finds the infrared `0x20` (`Terrain.dll:0x10084524`,
  `Control.dll:0x10023a49`). The control for the call search is the two colour calls
  `analysis/slotcalls.py` missed, `AniMesh.dll:0x10005a7a` and `0x1000b5c9`, which it lists. So the
  recording's dimming lies in nothing read up to the lighter. What it is, past the lighter, is queued
  under *Sky and rendering*
  ([10-sky](evidence/colour-and-fog.md#the-scene-colour-is-a-floor-under-every-lit-vertex),
  [35-hud](../35-hud/evidence/target-panel.md#what-mode-2-does-with-the-colour)).

- **Q:** Why the chamber's glow reads greyer than the recording's.

  **A:** *narrowed* 2026-12-13, the glow
  closed: the renderer had since taken the scene colour as a floor, and at 420.0 s the hexagon is
  (68, 116, 134) against (66, 107, 127) and the walls (40, 7, 11) against (39, 7, 11). The panel's
  dimming is queued as a question of its own, and the clock, which 2026-10-01 put it down to, is ruled
  out ([10-sky](evidence/colour-and-fog.md#the-scene-colour-is-a-floor-under-every-lit-vertex)).

### C03 Mission 02, *The Convoy*

- **Q:** **Campaign 02's Outpost facade.** Bright yellow-green in the recording (Part 3, 1:22) and a dim
  olive with an orange block in the engine

  **A:** closed 2026-12-18, seen, **already right.** Set beside
  the recording again at briefing time 52.5 s, its yellow facade is (220, 220, 59) in the recording and
  (232, 235, 66) in the engine, the panel beside its emblem (158, 220, 70) against (167, 232, 75), and
  its shaded side and the ground before it within 2. The first pass saw the frame before the
  2026-10-01 fixes ([10-sky](evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).

- **Q:** The sparkles about a gun and what it hits at 48:05: an engine frame of the plasma streams'
  stars beside the recording's

  **A:** closed 2026-12-20, read, measured and heard, **the engine wrong and
  the twenty-ninth round's plasma cannon overturned**: they are what every round a shield stops throws.
  A round the bubble stops writes a contact record with no face, node −2 and its sector
  (`Control.dll:0x1000d23f`–`0x1000d283`), which the damage stage gives surface 10, the `.exp`'s slot 11
  (`0x10011487`, `0x1001150b`), turned along the bubble's normal; 50 of the 144 `.exp` name one, all in
  `weapon.rlb`, and every one plays `NE_Plzm02_W`'s white six-rayed stars, one block in 32 effects.
  The gun at 48:05 is the player's *MWW-24*'s Medium Cannon: its `gun_can_03.wav` matches at 0.99,
  no other gun sound over 0.42, and its round crosses 208 m in 0.5–0.6 s at 300 m/s. The engine,
  which looked for a face on the mesh, played slot 0 and no stars; it now plays slot 11 along the
  bubble's normal, four rounds a quarter second apart giving 25–28 stars against the recording's
  25–30, their cores adding (118–203, 125–213, 133–219) against (123–169, 127–190, 136–197)
  (`a_round_a_bubble_stops_plays_its_explosions_shield_slot_along_the_bubbles_normal`).
  `RAILGUN_HIT` is never drawn. What a round blown in the air plays is queued
  ([10-sky](evidence/weather.md#the-stars-are-a-round-a-bubble-stopped)).
  *Coordinator re-read*: surface 10 for a faceless record at `0x1001150b`.

## Readings since corrected

- **Was:** the infrared's filter was called "the shader's slot 5", and its table of functions was not
  found, the search having looked at the camera's.

  **Now:** 2026-09-22: it is slot 5 of interface 4 of the shader component's one state, and the table,
  `0x1009b2fc`, is in `Terrain.dll`
  ([The colour filter](evidence/colour-and-fog.md#the-colour-filter-is-the-cameras-infrared-in-the-shader-component)).

- **Was:** the scene colour is added to every material: emissive = that colour + the material's ambient.
  openparkan drew every lit surface paler by it.

  **Now:** 2026-10-01: that is the device material, which the shipped setting never has built. The shade
  takes the larger of the lit sum and the scene colour
  ([The scene colour is a floor](evidence/colour-and-fog.md#the-scene-colour-is-a-floor-under-every-lit-vertex)).

- **Was:** the fog is the device's own linear vertex fog, `D3DFOG_LINEAR` with `RANGEFOGENABLE`.

  **Now:** 2026-10-01: it is the shade's own, and linear in the squared distance
  ([The fog](evidence/colour-and-fog.md#the-fog-is-linear-in-the-squared-distance)).

- **Was:** openparkan drew the scene into an sRGB frame from sRGB textures, decoded to linear and blended
  there, and this was held to give "the game's display-space blends".

  **Now:** 2026-10-01: it does not, and the scene is blended as stored
  ([The frame holds what the files hold](evidence/colour-and-fog.md#the-frame-holds-what-the-files-hold)).

- **Was:** with those three, and with the ground's materials misread, openparkan's colours on 2026-10-01
  were these, mean colours over an area:

  | frame | area | recording | openparkan before |
  |---|---|---|---|
  | C02 M04 briefing 43.5 s | near hill | (76, 115, 26) | (90, 129, 30) |
  | | the hill behind it | (35, 57, 11) | (91, 136, 27) |
  | | far hill | (77, 123, 20) | (99, 160, 24) |
  | | sky | (105, 169, 22) | (116, 176, 22) |
  | C02 M01 briefing 57.5 s | sky | (95, 150, 20) | (105, 164, 24) |
  | C03 M02 briefing 54 s | cracked ground | (59, 7, 10) | (89, 8, 15) |
  | | sky | (127, 12, 23) | (158, 12, 27) |
  | C03 M02 briefing 29 s | sky | (158, 8, 21) | (102, 20, 20) |
  | C03 M02 cockpit, 79 s in | sky | (169, 38, 41) | (129, 62, 53) |

  **Now:** 2026-10-01: they are within a few levels of the recording
  ([The lit scene against the recordings](evidence/colour-and-fog.md#the-lit-scene-against-the-recordings)).

- **Was:** as the hero leaves a bot, the frame he is given is made from the way from the bot to the place
  found for him.

  **Now:** 2026-12-28: from the place found to the bot, the bot's x and y less the place's
  ([A scale's other ways in](evidence/colour-and-fog.md#a-scales-other-ways-in),
  [39-boarding](../39-boarding/evidence.md#the-way-the-hero-faces)).

- **Was:** the rock at 6:40 of "Part 1" was to show whether a scaled object is lit as an unscaled one.

  **Now:** 2026-12-18: a scaled tree in C02 M03's briefing showed it, and which rock that is was not
  established ([A scaled tree against a frame](evidence/colour-and-fog.md#a-scaled-tree-against-a-frame)).

- **Was:** the file's layout one keyframe out. This page described a 124-byte file header, a
  72-byte block "copied" ahead of a second section, and a ten-word *trailer* after each keyframe
  whose first word was a "kind" of 3, 1 or 0. That reading consumed every file to the byte, which
  is why it survived.

  **Now:** 2026-09-13: each keyframe had been stamped with the time and opcode of the keyframe
  after it. The 40 bytes ahead of a keyframe's slots are its own version, time and opcode; the old
  reader filed them under the keyframe before. The other fields fall out of the same shift:

  | old reading | what it is |
  |---|---|
  | "kind word" 3, on 621 keyframes | the next keyframe's version |
  | "kind word" 1, on 6 | the second section's version, 1 |
  | "kind word" 0, on 29 | the section field of the file's closing time |
  | the 72-byte "copy of the header" | the second section's day-length time and its first keyframe's preamble |
  | "a second section's count is in neither header" | it is in its own header: 27 or 20 |

  Every time-of-day claim the old reading supported moved by one keyframe. The colours and
  intensities belonged to the right keyframes all along
  ([Layout](evidence/day.md#layout)).

- **Was:** three candidates for the opcode in the file, tested and failed: the trailer's last word,
  the word five past the trailer's time, and the second section.

  **Now:** 2026-09-13: the first two are the same word on every version-3 keyframe, and it was the
  opcode, tested against the keyframe before its own
  ([The opcode is the word ahead of slot 0](evidence/day.md#the-opcode-is-the-word-ahead-of-slot-0)).

- **Was:** no mission asks for snow, because no keyframe names it.

  **Now:** 2026-09-13: snow needs no name, and seven missions have it
  ([Where a shower stops, and snow](evidence/day.md#where-a-shower-stops-and-snow)).

- **Was:** the day length a keyframe's event time is scaled by comes from a virtual call not followed.

  **Now:** 2026-09-13: it is the keyframe's own section's declared length, `CAtmData`'s slot 3
  ([How a keyframe's clock becomes an event time](evidence/day.md#how-a-keyframes-clock-becomes-an-event-time)).

- **Was:** a material's cell is an index into a 2 x 2 grid, row by row, and `ENV_SUN_2` and
  `ENV_MOON_5` do not fit it: both name `SUN4.0` with cells 4 and 5, past the grid's end, and its two
  sprites sit in the cells a 2 x 2 would number 1 and 3.

  **Now:** 2026-09-08: the cell indexes the texture's own `Page` table
  ([02-texm.md](../02-texm.md#the-page-chunk--a-textures-own-sub-images)). `SUN4.0`'s holds six
  rectangles, and 4 and 5 are the two sprites' (*measured* 2026-12-29)
  ([A material picks a sub-image](evidence/day.md#a-material-picks-a-sub-image-as-well-as-a-texture)).

- **Was:** the second sun start of the two 24-hour skies finds no stop, and keeps whatever lifetime
  the search before it left.

  **Now:** 2026-12-18: their late stamps wrap in 32 bits, and that start finds the 24:00 stop, 7200 s
  on ([A body's lifetime](evidence/day.md#a-bodys-lifetime)).

- **Was:** the lens flare's gates brighten the sun's sprite.

  **Now:** 2026-09-13: they brighten its main light
  ([The lens flare](evidence/day.md#the-lens-flare)).

- **Was:** a light's direction set in space 2 is turned *through* the owner's placement.

  **Now:** 2026-10-10: it is the other way, a world vector brought into the owner's frame
  ([Where the two lights point](evidence/day.md#where-the-two-lights-point)).

- **Was:** which of a camera's three values is near, which far and which the field was a guess on every
  page that used them.

  **Now:** 2026-11-10: the projector's point test names them, near, far and field in that order
  ([The lens flare](evidence/day.md#the-lens-flare)).

- **Was:** openparkan drew the sun and the moon in their texture's own colours, and before that with
  the whole sheet, four bodies at once in a square.

  **Now:** 2026-10-31: with slot 17's colour and alpha. On C02 M03's sun at briefing time 10 s
  ("Part 4", Qqs8_i9IeUU, 0:42):

  | area | recording | before | after |
  |---|---|---|---|
  | the disc's core | (143, 183, 34) | (202, 238, 147) | (142, 185, 34) |
  | its lower edge | (136, 173, 36) | (203, 226, 159) | (143, 181, 36) |
  | its left limb | (114, 161, 33) | (149, 199, 78) | (123, 170, 34) |
  | the brightest pixel in it | (162, 192, 44) | (255, 255, 255) | (163, 192, 39) |
  | the sky to the right | (106, 152, 35) | (109, 154, 38) | (109, 154, 38) |

  ([The sun and the moon are drawn](evidence/day.md#the-sun-and-the-moon-are-drawn)).

- **Was:** the array at the sky's `+0x3c` holds the clouds' colours.

  **Now:** 2026-10-01: it holds the cap's normals. It sits in the normal place of its stream block,
  and the block has no colours: the shade makes them
  ([The three layers](evidence/dome.md#the-three-layers-and-their-texture-coordinates)).

- **Was:** the third set of texture coordinates, at 15 to the radius, is drawn by nothing.

  **Now:** 2026-12-18: the stars take it, as the second texture of the nebula's draw
  ([The stars ride the nebula's draw](evidence/dome.md#the-stars-ride-the-nebulas-draw)).

- **Was:** the two calls of `CShade`'s translate table for the gradient's and the quad's material
  blocks (`0x100785a2`, `0x100785f5`) fetch texture handles.

  **Now:** 2026-10-03: they fetch blend modes, and both draws are untextured
  ([The three layers](evidence/dome.md#the-three-layers-and-their-texture-coordinates)).

- **Was:** the world's view is a camera of type 1, where the screen-wide quad is skipped, because a quad
  drawn after the world with the depth test off would paint it over.

  **Now:** 2026-10-01: the scene's own camera is type 0 and the quad is drawn there. The sky's pass runs
  and ends before the world is drawn at all
  ([Which cameras draw the quad](evidence/dome.md#which-cameras-draw-the-quad)).

- **Was:** openparkan drew the world from 0.1, and on the factory's screen the glass of the hero's visor
  lay over all of the picture.

  **Now:** 2026-12-24: from 0.5, as the game's passes do
  ([Nothing of the world past 700 is drawn](evidence/dome.md#nothing-of-the-world-past-700-is-drawn)).

- **Was:** the white stars about the gun and the struck unit at Part 6's 48:05 were looked for in `DUST.0`'s star
  cells, `splash5`'s, soft four-point starbursts "as the recording's stars are".
  - 2026-12-18, *tried* and *not separated*: openparkan drew six `exp_b_be` 12 m ahead of the hero on C03 M02's
    opening night, 17 to 84 ms into them. Its stars are four-point bursts too, but the same frames hold the hits'
    `L22` lumps and `expl1` flash, over a snow field as bright as they are, and no measure of those frames picked
    the stars out of them.
  - 2026-12-20: `splash5` alone was drawn once the render that had crashed was mended (it swapped a running
    instance's effect for its first emitter), and is a soft pink burst.

  **Now:** 2026-12-20: they are six-pointed, `EFFECT4.0`'s cells 7 to 9, and nothing plays the effects that wear
  `splash5` ([The stars' picture has six rays](evidence/weather.md#the-stars-picture-has-six-rays)).

- **Was:** the stars were *inferred* to be a plasma cannon's fire and its bolt's stream, the player's warrior's guns
  not being on the frame, and `NE_Plzm02_W` was put down to the 36 hits on a surface of class 10. No engine frame of
  `NE_Plzm02_B`'s stars was made: a stream placed still 12 m ahead lays its particles along no path and drew nothing
  to see, and the hero's plasma rifle on C03 M02 held its fire with no target in range.

  **Now:** 2026-12-20: every round a shield stops throws them, whatever gun fired it, and `NE_Plzm02_W` is in the
  32 hits of the `sh` slot and the four tasers' muzzle flashes
  ([The stars are a round a bubble stopped](evidence/weather.md#the-stars-are-a-round-a-bubble-stopped)).

- **Was:** the engine played a bubble's stop by the struck mesh's face under the bolt's last segment, which a point
  on the bubble lies outside of, and so slot 0: `exp_Hmt_las` for the hero's laser, and no star at all.

  **Now:** 2026-12-20: slot 11, along the bubble's normal
  ([The stars are a round a bubble stopped](evidence/weather.md#the-stars-are-a-round-a-bubble-stopped)).

- **Was:** the lightning's light was taken to reach the scene as a `D3DLIGHT7` set on the device.

  **Now:** 2026-10-01: `UseDXLighting` is off by default, and the shade's own lighter does it
  ([Lightning](evidence/weather.md#lightning)).

- **Was:** the largest disc of the lens flare is an eighth of the screen across, and the sky's pass holds five draws of the
  sky's.

  **Now:** 2026-12-30: an eighth is its half-size, so it is a quarter across
  ([The lens flare](evidence/day.md#the-lens-flare)); and four of the five draws are the sky's, the fifth the sprite of the
  sun or the moon, while one is up
  ([What a render layer is](evidence/dome.md#what-a-render-layer-is-and-which-pass-the-sky-gets)).
