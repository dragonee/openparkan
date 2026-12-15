# Open questions still to research

Compiled on 2026-09-14 against `a5e0188` from every doc's *Not established*,
*Not resolved* and *What is not read here* section, [TODO.md](TODO.md),
[docs/06-open-questions.md](docs/06-open-questions.md) and the unknowns in
[engine/README.md](engine/README.md#stand-ins). Each doc stays the source of
truth; this is the queue.

**[M1]–[M5]** marks a question the engine currently answers with a stand-in,
by milestone. Those come first. Left out: behaviour already read and waiting
only on the engine (the README's *Read since the stand-in was written*), what
nothing in the game's files can answer (its *Settled*), and engineering such as
terrain culling or drawing the sky's textures. **Every row of the README's first
table has a line here**, set against this file row by row on 2026-12-13
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#not-looked-at-at-all)).

A line stays here until it is researched enough to close. A closed line moves to
[COMPLETED-QUESTIONS.md](COMPLETED-QUESTIONS.md) with its answer, under the same
section, and the record of the rounds that closed lines goes there too; a
remainder a closed line names stays here as a line of its own.

## Sky and rendering

[10-sky](docs/10-sky.md#not-resolved), [02-texm](docs/02-texm.md),
[07-objects](docs/07-objects.md), [06](docs/06-open-questions.md)

- [ ] **[M10] How the recordings' machine draws a liquid**: C03 M01's lava, and the lake's
  brightness with it. *Narrowed 2026-10-03 and 2026-12-05* ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)).
  The recording's lava is (208, 7, 4) and shows its own texture and the mirrored plant together
  ("Let's Play - Parkan: Iron Strategy, Part 5", PfAg6zSe-yM, 1:25, briefing time 38 s); the
  engine, on `REFLECTION_SHIFTED` as this install's ini has it, draws (142, 13, 18), (136, 17, 20)
  before this round. Read since: a water face is filed in group 1 at layer 12 with
  `UseReflections` on and `UseEMBMReflections` off and at layer 1 otherwise (`Terrain.dll:0x1004452f`,
  `0x1004453b`); **the mirror camera never sets its under-water flag**, which is worked out only
  while a camera's mode word is 0 (`0x10046658`–`0x1004666e`), so the mirror draws every face but
  the beds, the liquid's own among them, wherever its eye stands — docs/03 had it drawing the beds
  alone while that eye was under a liquid; a pass of type 5 is type 2's draw behind
  `UseReflections` (`0x10032940`) and blends nothing of its own; and under `REFLECTION` the mirror's
  water item has its depth test off (`0x10044984`). **So in neither mode does the read yet let a
  mirrored image show through the liquid**, which both recordings show: drawn into the engine's
  mirror as read, it covers what it mirrors, Tut_1's lake going from (46, 15, 28) to (35, 11, 23)
  and the lava from (142, 13, 18) to (98, 3, 6), and the engine keeps the water out of its mirror,
  a stand-in on the recordings' word. Left: the step between filing the mirror's water item and the
  device that lets the image through; which mode the recording's machine ran — no device test
  stands between `Iron_3D.ini` and the mode, and the compiled default is `REFLECTION`; the lava's lit
  colour, the scene-colour floor over its ambient, (0.65, 0.19, 0.25), where `LAV00.0`'s mean
  (174, 23, 0) gives (113, 4, 0) alone or (155, 1, 0) doubled through its twin's `LAV07.0`; and
  the lake's (162, 248, 253) ([03-terrain](docs/03-terrain.md#what-the-mirror-draws--read-and-measured),
  [03-terrain](docs/03-terrain.md#not-established)).
- [ ] [M10] What the water's mirror draws that the engine's does not. *Read 2026-12-05*, when the
  reflection pass's flags closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): under
  `REFLECTION_SHIFTED` the mirror camera's object mask takes classes 1, 3, 7 and 10 alone (`0x48a`,
  `Terrain.dll:0x10081544`–`0x1008157f`), so it holds no robot and no round, and it draws the sky's
  layers and clouds and the landscape's, the atmosphere's, the buildings' and the scenery's
  sprites, where the engine's mirror draws the dome's gradient and no sprite. A sprite's level
  there would be cut from the mirror's own 256-pixel viewport, which is not followed
  ([03-terrain](docs/03-terrain.md#what-the-mirror-draws--read-and-measured),
  [11-effects](docs/11-effects.md#an-instances-level--read-and-measured)).
- [ ] **Whether a scaled object is lit as an unscaled one, against a frame.** Left 2026-10-31, when
  the stretched key's line narrowed to it ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)). It is a read — the
  scale is kept beside the frame's rotation (`Terrain.dll:0x10048f50`) — not set against a
  recording's frame of any of the 216 scaled placements. A rock at 6:40 of Part 1 measures (33, 20,
  21) against `STONE00`'s mean of (127, 114, 89), which would discriminate, but that it is a scaled
  stone and not the landscape is not established. Not followed either: the callers of
  `Control.dll:0x10004690`, which is handed a whole matrix, the one way in the nine `PlaceObject`
  calls leave ([10-sky](docs/10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)).
- [ ] What the landscape answers a unit's attach with, and any attach that names a node other than
  the ground's. Left 2026-11-10, when the interior's bit closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): a machine standing on a building's
  face is attached to the face's node, and on the 273 interior nodes it takes no sunlight; what the
  landscape hands back is not read, though a unit on open ground is sunlit in every recording, and no
  other attach naming a node was enumerated
  ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [ ] C03 M02's Large Factories' roofs, and the mine's glow. *Seen 2026-10-03 and not
  investigated*: in the briefing frames that settled the masts ("Part 6", -yNnsqudMzw, briefing
  time 49–62 s) each Large Factory's roof is violet-blue under its antenna in the recording and
  not in the engine, and `mineglow` on Enemy 1's Medium Mine is stronger there than here
  ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [ ] **[M9] Camouflage's remainders**, left when the line closed 2026-10-03 for the hero
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): a dark patch with a white
  highlight where the hero's backpack lights sit, in every camouflaged frame of the recordings
  (its 164 batches carry no lightmap byte, and 37 carry the see-through word `0x100`, which the
  swap leaves alone — whether the patch is one of those is not established); what puts it out
  in Part 1 at 13:32–13:36, at the bunker's pod, where neither firing nor a hit does (725 of
  725 samples of "Tricky Tellus mission 2"); a camouflaged machine seen from outside on a floor
  or a bridge, and any enemy in the ground's texture, neither found in a frame. (~~In the engine, a boarded bot and the AI's
  machines, which stay in their own skin, and camouflage's cut of the three signatures~~ — built:
  every machine is dressed, and the cut is applied)
  ([07-objects](docs/07-objects.md#what-a-camouflaged-machine-wears--read-and-seen)).
- [ ] **A loaded game's emblems.** Raised 2026-10-03: after a load every clan's sign is 0, the
  arrow — the loop that gives clan *i* sign *i* (`iron3d.dll:0x100a2420`) runs only on a fresh
  start, and the save's loader stores no sign — and Part 2 shows it, the enemy's Medium Factory
  wearing cell 6 before the player's load at 6:32.5 and the arrow after. **The engine keeps a
  clan's index as its sign across a load**, deliberately left: matching the game would turn
  every emblem into the arrow after a quick load, and whether to is the player's call. Not
  re-checked for a load before it: docs/07's own sighting of a captured warbot's arrow (Part 6,
  7:30) ([07-objects](docs/07-objects.md#in-a-network-game-and-after-a-load--read-and-seen)).
- [ ] **[M2] A robot's shadow.** Read 2026-11-10, when the four rays of `CShade::EndDraw` closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): a robot lays a 2*r* square, square to
  the light, down onto the landscape faces under its corners, faded by how far they drop. **The
  engine casts no shadow**, which wants a render pass of its own. Left in the read: that the
  direction comes from the object's lights, that the faces between the corners are filled in by a
  walk not read, and that the cut is a clip to each face, all three *inferred*; and no recording's
  shadow has been set against it
  ([07-objects](docs/07-objects.md#a-robot-casts-a-shadow-on-the-ground-under-it--read-and-measured)).
- [ ] The plant in C02 M03's briefing shot. *Seen 2026-10-31, not investigated*: at briefing time
  10 s (Part 4, Qqs8_i9IeUU, 0:42) the engine draws the plant at the middle of the frame pale white
  where the recording fogs it into the sky.
- [ ] [M10] The microtexture on a liquid drawn without its reflection. Queued 2026-12-13 from the README's table. The face takes
  it in passes of its own, within 260 units of the eye over the field of view, at an alpha of at most
  0.3 (`Terrain.dll:0x1002b512` on, the 0.3 at `0x1004f065`); the passes were not followed, and the
  engine draws none ([03-terrain](docs/03-terrain.md#not-established)).
- [ ] [M8] A material's start stamp, from which its track is played. Queued 2026-12-13 from the README's table. It is the list
  record's `+4`, set by slot 10 (`World3D.dll:0x10003ae0`), and who calls that with what is not read;
  nor whose `rand()` a mode-3 track jumps by. The engine starts a mesh batch's at the world clock's 0
  and a sprite's at the sprite's own birth
  ([07-objects](docs/07-objects.md#how-a-material-reaches-the-device--read-and-measured)).
- [ ] [M12] How a building made in play is drawn, and whether the landscape's drawing is cut under
  it. Queued 2026-12-13 from the README's table. The insertion that cuts the ground for a placed building is read, and whether
  the run-time one draws any differently is not followed; the engine draws it from level 0 without a
  lightmap, and cuts the ground queries under it and not the drawing
  ([03-terrain](docs/03-terrain.md#for-an-engine)).
- [ ] [M9] The stage sets 1 and 7 a 2D sprite may pick (slot 30), and how the 2D layer samples its
  pages. Queued 2026-12-13 from the README's table. The engine samples nearest, every sprite the default
  ([35-hud](docs/35-hud.md#how-the-radar-draws--read)).
- [ ] [M14] What lights a building's footing. Raised 2026-12-13, when the read was set against a
  recording and lost: every corner the insertion makes carries a zero normal
  (`Terrain.dll:0x1000d106`), by which the band would stand at the scene colour, and on nine moments
  of Tut_3's briefing it is lit facet by facet, as the engine draws it. What fills the normal in, or
  has the draw take the face's, is not read; the bit `0x100`, which these faces alone carry, is the
  place to look ([03-terrain](docs/03-terrain.md#what-a-basement-face-wears--read-and-measured)).
- [ ] The prologue's ground. *Seen 2026-12-13, not investigated*: in C01 M01's briefing at 72 to 75 s
  ("tricky tellus prologue and mission 1", GOg6Dy_K-F8, 76 to 79 s) the near ground is (20, 5, 0) to
  (47, 11, 0) in the recording and (63, 16, 0) to (156, 34, 0) in the engine, two to three times as
  bright, while the far hills agree to within 10 and the sky is bluer in the recording.

## Effects and sound

[11-effects](docs/11-effects.md#not-resolved)

- [ ] [M4] A type-10 lump's remainders. *Narrowed 2026-11-10* ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)):
  the material a nameless block wears is read and in the engine, and every lump draws in blend mode
  0 whatever its material says. **Left**: its lighting, which the game does once at its first draw,
  vertex by vertex through the shade's lighter over the list its owner's draw gathered (shade slot
  32, the shader's slot 3 at `Terrain.dll:0x1004c480`), where the engine shades a facet at a time;
  its tumble, an angle and an axis each lump draws as it is made and turns by once a draw, at a
  frame rate no file sets, which the engine takes at 60 draws a second; the fall's clock, which the
  game adds as the group is drawn; that a part merged into a unit wears its chassis's list 0, which
  is *inferred*; and no recording shows a 1 → 0 block, so that it holds whole to the end of its
  window rests on the read ([11-effects](docs/11-effects.md#type-10-is-a-lump-of-geometry--read-measured-and-seen)).
- [ ] **Lasers, Tesla guns and flamers fired by any unit but the hero, and by towers, make no shot
  sound.** Raised 2026-12-13, from the code and the data and not by listening: 345 fitted guns hang
  theirs (`gun_las_01_sfx` and the like) with an action 3 in their load group, and the engine's
  `gun_part_effects` takes actions 4 and 10. The laser's and the Tesla's are in time mode 1, so
  making them at load as any other would also play each once as the mission opens, and whether the
  game does that is not established ([13-control](docs/13-control.md#a-units-load-groups--read-measured-and-seen)).
- [ ] The scale a stream particle's own matrix carries. By the read the matrix is built from
  the way the effect moved and the frame's third axis, and carries that axis's length on two
  of its axes (`Effect.dll:0x10011daf`–`0x10011e73`), which would make a chimney's plume 2.6
  times its block; the Large Factory's recording shows the block's own size, so the engine
  keeps its stand-in and the read is *not established*
  ([11-effects](docs/11-effects.md#bolts-streams-and-fades--read-and-measured)).
- [ ] [M4] *Seen*'s remainders, left 2026-10-31 when its read closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#effects-and-sound)): the engine tests an owner's agent sphere against the camera's
  planes and not its cell's box, and an object in no walked cell, which the game does not draw at
  all, keeps its non-`0x800` effects here. The camera's own unit's sprites stay filed with the
  world's where the game puts them in layer 7, under the cockpit ([M3], waiting on the cockpit's own
  pass) ([11-effects](docs/11-effects.md#which-draw-reaches-a-units-own-manager--read-and-measured)).
- [ ] [M14] What silences the hero's breath in its own view. Not a head-relative mode — no
  buffer's mode is ever set — and, since 2026-10-31, not its flag `0x800` either, which withholds a
  draw and no sound. Queued 2026-10-03 from the doc's own list
  ([11-effects](docs/11-effects.md#how-a-sound-is-heard--read-and-measured)).
- [ ] The volcano's flame. The feedback's line — the crater's flame about twice as large in
  the recording, its brightness varying a third as much, beating at 5.3 Hz with almost nothing
  at the interval's 12.5 Hz (Part 5, 4:19–4:24) — was queued with the stream's pace, which
  closed 2026-10-03 without it: the recording's bright glow measures 39–46 px, about 8–9 m,
  which is `tree_light_33b`'s 8–10 m sprites, and the beat was not measured again. Whether the
  engine's flame still differs is not looked at
  ([11-effects](docs/11-effects.md#who-hands-a-manager-its-time--read-and-seen)).
- [ ] [M11] Which cell of its material an effect sprite samples. Queued 2026-12-13 from the README's table. A mesh batch is read
  to take the entry's; that the effect draw does too is assumed, and the masked colour lerp between
  two keys is left out of it
  ([07-objects](docs/07-objects.md#how-a-material-reaches-the-device--read-and-measured),
  [11-effects](docs/11-effects.md#a-phase-is-where-its-materials-animation-stands--read-and-measured)).
- [ ] [M4] Which record's word switches a point light's disc on over a landscape face. Queued 2026-12-13 from the README's table,
  where it had a marker and no row. The gate is `0x200` on the `+0x3c` word of what the shade's face
  source answers (`Terrain.dll:0x100444cb`–`0x10044507`), *derived* to be the face's field 0, which
  carries it on every face, so nothing seen turns on it
  ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).

## Motion, ground and controls

[24-motion](docs/24-motion.md#not-established), [13-control](docs/13-control.md#not-established),
[14-controls](docs/14-controls.md)

- [ ] [M14] Whether the game's walking animals walk to the points the walker raises 45 to 95 m for them.
  Left 2026-12-15, when the medusas were given the read's heights ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-02-the-constructor)):
  the height call has no `CanFly` test (`Behavior.dll:0x1003a726`, `0x1003ac3f`, `0x1003aefe`; the
  +30 to +80 is the animals' alone, `0x10040f52` comparing the Type with `0x20000000`), and a walker's
  leg is three-dimensional in direction and length (`0x1003a74b`–`0x1003a7f5`), so as read a tushkan's or a
  lobster's walk out of a stop is all climb. Driven so, C02 M03's tushkan replans once, as read, backs
  into its stand anchor at 10 m/s and stands for good, `a_a_l1.ctl`'s run anchor 107 having no edge in
  or out of the cost table, and C04 M01's lobster changes its fight so that the neutral warbot runs dry
  on an S-7f. The engine keeps a walking animal's points at every walker's 15 over the ground, a
  stand-in; no recording of a walking animal has been looked at for it
  ([24-motion](docs/24-motion.md#a-flyers-walk-points--read-and-measured)).
- [ ] [M14] What the walker's line left, *narrowed 2026-12-13*: the way past a building's walls and
  `RESET PATH` closed with Mission 04's hall ways ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-04-teleport)),
  since a building cuts its ring out of the areals and a walk goes round it. **Left**: the local path
  itself in the engine, which walks an areal's triangles where the game runs the contour; the
  sub-areals' shapes and centres (`0x1000fe00`); and how the Wizard samples its heading curve past a
  segment's end, where the engine stops at it
  ([24-motion](docs/24-motion.md#not-established)).
- [ ] [M3] What the ground contact's line left, 2026-12-13 ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-04-teleport)):
  the landscape kept whole under a building's footing, where the game cuts it and links its faces to
  the footing's; and a machine drawn a straight share of its step's way along, where every state but
  one with bit `0x10000` is read to stand where node 0's own animated travel has got to
  (`Control.dll:0x10015b65`–`0x10015ca7`)
  ([24-motion](docs/24-motion.md#collision-between-objects--read)).
- [ ] **Three AI units that stand with a speed commanded and go nowhere.** *Counted again
  2026-12-13*, by the same measure over the same 14 missions, 150 s each with the hero idle, live
  units told more than 5 m/s for 20 s together and staying under 1 m: 3 before the round and 3 after
  it, and not the same three. **Free now**: C02 M04's walker 10, which stood 85 s in a notch of
  building 5's faces, and C01 M03's flyer 7, 46 s off its patrol point. **Still standing**: C02 M01's
  flying animal 4, at (541, 228), 30 s where it was 55. **New**: C02 M02's walking animals 19 and 20,
  at (651, 1568) and (648, 1563), 6 m apart, 22 and 33 s. All three are on the migrate task. Not
  looked into ([24-motion](docs/24-motion.md#what-a-wall-does-to-a-walk--measured-and-a-stand-in)).
- [ ] **A warbot that stopped on C02 M03's west bridge**, SWW-10 (id 53), for good from about 570–600
  s on bridge B48 at (232, 1006), *seen 2026-12-05 on the engine*. **Not seen again** on 2026-12-13
  with the walk's points timed as read: over 20 minutes of play three patrollers cross the bridge,
  one standing there at two looks a minute apart, and all go on. What stopped it was never found, so
  the line stays until the mission is played through
  ([24-motion](docs/24-motion.md#a-legs-points-and-their-times--read)).
- [ ] **[M15] Whether a control pod's glass canopy keeps out a unit too tall to pass under
  it.** Left 2026-10-10, when the `0x20` line closed for the bridge
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls)). The 234 `B_COMP_3G` faces, in two-sided batches
  whose word is `0x102`, are every control pod's canopy; read, a face flagged `0x20` is a wall
  to a mover, and a pod waits with its canopy 5.5 to 5.8 m up (8.7 on `fr_l_angar`), coming
  down over whoever stands in it. The hero, 3.77 m as the pair measures it, walks under; a
  small wheeled warrior, 5.84 m, sent to take C02 M04's plateau Small Tower is turned back by
  the canopy's side 6.2 m from the pod. No recording looked at shows a warbot at a pod, so the
  engine lets every mover through a `0x20` face in a two-sided batch, those 234 and nothing
  else. Also not established: the canopy's way down. Part 4 shows the Light Tower's pad bare at
  21:46.05 and a red ring low about the hero from 21:46.35, the red entering at the foot of the
  view, and no frame a tenth of a second apart has it crossing the view from above ([24-motion](docs/24-motion.md#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in),
  [27-ownership](docs/27-ownership.md)).
- [ ] What the mast setter's stowing arm was written for. Left 2026-10-10 by the mast's line
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls)): the latched setter the fire control raises a
  tower's mast through (`Behavior.dll:0x100199b0`) sends 2, stow, on an argument of 0, and no
  caller passes one — one direct call, with 1, no address taken, the latch written at three
  sites. Nothing in the shipped game lowers a mast
  ([28-chassis](docs/28-chassis.md#what-stops-a-towers-mast-at-the-top--read-and-seen)).
- [ ] `CBuilding`'s own slot 6 cell walk (`Terrain.dll:0x1005a6c0`), not followed when a building's
  faces were read 2026-10-31 to follow every node its items turn
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls)). The pair's face source is taken to be the agent's
  mesh, as the docs had it, and the attach was not traced again
  ([28-chassis](docs/28-chassis.md#every-component-is-stepped-not-only-a-device--read-and-measured)).
- [ ] **What separates control message 7's argument 0 from 1**, which `Control.dll` treats alike;
  argument 2 is read, the object simulated elsewhere. No shipped section-5 record tests condition
  byte 15, so nothing an artist wrote turns on it. The remainder of the `.ctl` values line closed
  2026-09-20 ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls),
  [13-control](docs/13-control.md#control-message-7-says-who-simulates-the-object--read)).
- [ ] [M7] Which pose the mesh holds when the loader compares a state's last pose with a contact's
  height, which decides the states that plant a foot. Queued 2026-12-13 from the README's table. The record is filled from the
  point's position at load (`Control.dll:0x1001a017`, `0x1001b6a0`); the rest pose is assumed
  ([13-control](docs/13-control.md#not-established)).
- [ ] [M8] Whether a digit that picks a wingman or an order also toggles the hero's guns. Queued 2026-12-13 from the README's table.
  The character handler takes the key, but `World3D.dll`'s input table reads DirectInput
  separately; the engine says it does not ([31-packages](docs/31-packages.md#not-established)).
- [ ] [M10] Who sets the two countdowns, `+0xd0` and `+0xd4`, under which a device's channels are
  played between its steps. Queued 2026-12-13 from the README's table. `IControl` slot 8 does (`Control.dll:0x10004710`), and no
  caller of it was found in any module, though a deflector is *seen* to turn smoothly, so one is kept
  set; the engine plays them every tick
  ([28-chassis](docs/28-chassis.md#what-a-devices-value-turns--read-and-measured)).
- [ ] [M10] What a device's byte 0 of 1 adds from the machine's list at `+0xc4`
  (`Control.dll:0x10020c25`, count `+0x38c`, 0x5c-byte entries keyed at `+0x24`), which the held
  wheels and rollers play. Queued 2026-12-13 from the README's table. The engine adds nothing
  ([28-chassis](docs/28-chassis.md#not-established)).

## Turrets, weapons and camera

[29-weapons](docs/29-weapons.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[28-chassis](docs/28-chassis.md#not-established), [25-sensors](docs/25-sensors.md#not-established)

- [ ] Which way the reticle's dot swings for each strafe key. Left 2026-11-10 when the dot's line
  closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): it stands 24 from the
  middle toward the camera's look in its unit, and Part 1 shows it up-left and up-right at 45° as the
  hull turns under the view, but no frame says which key sent it which way; the engine's W+A puts it
  up-left, derived from its own motion model ([35-hud](docs/35-hud.md#the-reticle--read)).
- [ ] What the view lights' line left, closed 2026-10-10
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): what the phase at the shade's `+0x1928` sets on
  the device (2 where the device answers for it, `Terrain.dll:0x1004115b`); and the 3DNow! and SSE builds of `g_FastProc`'s `+0x1c`,
  the routine that brings a light's direction back out of its owner's frame, of which only the
  x87 one (`Ngi32.dll:0x100240a0`) is read. (~~The class of `iron3d.dll`'s sixth
  `AddNewObjectToGame` call~~ — read 2026-12-05: `0x100a2322` makes the landscape, class 1,
  [COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera).) ([35-hud](docs/35-hud.md),
  [37-designer](docs/37-designer.md)).
- [ ] Which objects answer world class 2, the one class the outer camera's line drops. *Narrowed
  2026-09-20* with three controls, all negative. A class is slot 11 of the object interface and the
  query's first word is anded with `[class*4 + 0x1009a5f0]`, sixteen dwords whose entry *k* is `1 << k`,
  so the camera's `0x41a` does drop class 2 from a round's `0x41e`. **Class 1 is the landscape**, named
  by `CLightning::Init`'s own panic. (a) Every `call [reg+0x2c]` in all 21 modules followed within 8
  instructions by a comparison with a constant < 16 gives **68 sites** naming 1, 3, 4, 5, 6, 7, 9, 10
  and 11 — **never 2**. (b) Of the **71** `return N < 16` stubs in the install, the **7** that sit at a
  vtable's slot 11 answer 1 (three times), 3, 5, 7 and 11; four stubs do return 2, none at a slot 11.
  (c) The game-message switch on the id-class nibble gives 1, 3, 4, 7 and 11 a case and drops 2 to the
  default — weaker, since it drops 10 too. A class computed at runtime would still escape all three
  ([30-turrets](docs/30-turrets.md)).
- [ ] [M8] The fire line's remainders, left 2026-10-31 ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)):
  the angle routine `Control.dll:0x10026e20`, which a nudge stands in for, and where the takt stores
  each report code. **Whether a raid's first pair ever falls short**: the one raid watched, Part 6
  at 824.5–834.2 s, shows none, but no second raid was found and the search was weak. Since
  2026-12-05 a missile leaves at its shooter's velocity alone and thrusts along its own axis, no
  round held to its top speed, so it carries the raider's swing across it: the engine's raider
  tops the rise up to 43° off its aim, and its first pair loses one to the rise on 17 of 24 draws
  and lands on 7, the raider 269–299 m off, the recording's 290 inside that (*measured again*
  2026-12-13). Whether the game's raider tops
  the rise swinging so is not established
  ([29-weapons](docs/29-weapons.md#not-established)). (~~How a lobbed round gets past the
  top-speed hold~~ — there is none: every round's state passes the clamp over,
  [COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera).) And a turret taken in the middle of a trace hands
  the lead frac(lead + 0.5 − world x), so the hull swings: *derived*, no recording shows it
  ([29-weapons](docs/29-weapons.md#not-established), [30-turrets](docs/30-turrets.md#a-turret-handed-to-the-player-looks-ahead--read-and-seen)).
- [ ] **Whether a building's damage reads as the player remembers it.** Raised 2026-10-31. No
  building's own nodes had a life in the engine from M4 until this round: 74 of the 76 building files
  root on a `FORT` record, and the `.ndp` sits on the record that names. Now a turret and guns shot
  off are about 5% of C02 M04's Light Tower, above the 90% a building's repair decision wants, so by
  the read its repair stays off until the body is shot down too; the player remembers *"first the
  turret then one of the cannons, then another one"* (2026-09-30), and whether repair came on by
  itself in that play is unchecked. Part 6's Light Tower, on the target panel across 40 s of fire
  (2928–2968 s), keeps its teal arc nearly full, which fits and does not discriminate. Since 2026-12-05 a building whose node 0 has
  died is nobody's, and the wreck's burn is in the engine, a critical object's own repair switched
  off while it burns, so nothing but invulnerability spares a building once it is under a fifth
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#damage-sensors-and-ownership)); and *a burnt-out generator shuts
  the teleport for good* is *derived*, no recording looked for
  ([26-damage](docs/26-damage.md#not-established), [27-ownership](docs/27-ownership.md#teleport-in-0x8000--read)).
- [ ] **Which gun killed the hero in C02 M04's valley Light Tower.** *Narrowed 2026-10-01*
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)). A blast is stopped by
  nothing but distance, so one landing on a building reaches a hero in its pod room, as C03 M02's
  raid shows; and the tower's own death is ruled out, since every node of a building names a kind-1
  explosion, an effect alone. Which gun's blast it was at 21:53.5 of "Let's Play - Parkan: Iron
  Strategy, Part 4" is still not established.
- [ ] [M19] A blast that ends one of a multi-node round's other nodes while its node 0 stands.
  Left 2026-12-05, when a round a blast takes in flight closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): `ba_b_04` and `ba_b_05` carry eight
  nodes and `bm_b_04` and `bm_m_04` four, every one under node 0, and the falloff takes each node
  by its own sphere (`Control.dll:0x100100ea`); the engine takes the blast on node 0 alone, and the
  others go off when it does ([26-damage](docs/26-damage.md#what-a-blast-reaches--read)).
- [ ] [M13] A repair system the wreck's burn switched off, once its object recovers. Left
  2026-12-05, when the burn closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#damage-sensors-and-ownership)):
  every critical update sends each class-15 device property `0x600` = 0 (`Control.dll:0x10012c4e`),
  and the AI's device manager sends a state only when it differs from the last it sent
  (`Behavior.dll:0x10019a80`, `+0xaf`), so whether an AI unit's repair ever comes on again after a
  dock lifts it over the mark is not read; the engine lets it run on its latch again
  ([13-control](docs/13-control.md#critical-damage-block-entries-6-and-7--read-and-measured),
  [26-damage](docs/26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured)).
- [ ] [M8] How a knocked-off part flies. Queued 2026-12-13 from the README's table: the push and spin it is given
  (`Control.dll:0x100102a0`, its subtree's box and mass from `0x10010760`), how its update
  (`0x100131da`) integrates them, and what the world query at `0x100134c1` asks before it ends the
  flight. The engine drops it at 2 m/s from the unit's centre, turning at 3 rad/s
  ([26-damage](docs/26-damage.md#not-established)).
- [ ] [M14] How a turret component on a chassis's own controller poses its nodes against the
  chassis's frames, and how an animal's gun aims, its pitch channel having no point. Queued 2026-12-13 from the README's table. The
  medusa is the case; the engine poses it as a turret part and fires straight at the traced point
  ([34-progression](docs/34-progression.md#the-medusas--read-and-measured)).
- [ ] [M14] The point of the target the guided lock projects, the target list's `+4`. Queued 2026-12-13 from the README's table. The
  engine takes the target's sphere centre, as the target panel's frame does
  ([35-hud](docs/35-hud.md#the-guided-lock--read)).

## AI, scripts, packages and economy

[15-behaviour](docs/15-behaviour.md#what-is-not-read-here), [31-packages](docs/31-packages.md#not-established),
[23-economy](docs/23-economy.md#not-established), [32-builder](docs/32-builder.md#not-established)

- [ ] **Whether the recorded game's `UNITS\UNITS\AI\` holds the ten `AI_*` designs.** *Narrowed
  2026-10-10* out of Enemy 1's first builds on C03 M02 ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)). The read was
  walked again from the raise to the factory and stands: 44 candidates on `c3m2e.trf`, a spread
  of 6, a free draw among four large tracked, two large wheeled and one medium tracked, so
  *MTW* once in seven and *MWW* never. The 13 builds the two recordings name are 5 *MTW*,
  4 *MWW*, 3 *LWW* and 1 *LTW*. **The same ranking without the `AI_*` files** gives a first
  seven of `32_l2`, `32_l1`, `m_stopper`, `23_m2`, `m_dblhow`, `41mtrk1` and `23_m1` — every
  kind recorded and neither kind that is not, 13 draws expecting 5.6, 3.7, 1.9 and 1.9. In this
  install `AI_L1.dat` and `AI_L2.dat` are byte for byte `32_l1.dat` and `32_l2.dat`, and the
  store's loader tests no name (`ai.dll:0x10010686`–`0x10010715`), so only the files' absence
  does it; that the recording's build lacks them is *inferred*, and the install cannot answer
  it. The engine draws as read, from this install's files
  ([15-behaviour](docs/15-behaviour.md#enm1s-builds-against-the-read--read-measured-and-not-explained)).
- [ ] Whether a design a clan researched is built in play. Function 41 and order 16 are in the
  engine from 2026-10-31 ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#ai-scripts-packages-and-economy)), and neither of the two
  clans that gain by it was seen to build a new design: with the hero idle `Enm2`'s first research
  finishes at 275 s on hard, by when it may hold all 8 minds, and its store's ranking is still
  unmarked at 900 s with no build order after it; Single.01's run marks the store directly. Part 9
  shows `Enm2`, but the name letters cannot tell these designs apart on easy
  ([16-research](docs/16-research.md#what-function-41-does-for-a-clan--read-and-measured)).
- [ ] What the refit's dock pick leaves, read 2026-12-05
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#damage-sensors-and-ownership)): what reads the pick object's timer
  at `+0x28`, restarted at `Behavior.dll:0x10023c02`; the pick's other caller, at `0x100061f9`; and
  what `SetTarget` accepts for the point a full unit walks off to (`0x1002ee9b`–`0x1002efcb`), which
  the engine tests by the areal under it
  ([27-ownership](docs/27-ownership.md#which-dock-a-refit-picks--read-and-measured)).
- [ ] What a new SuperAI after a load does with the seven counts function 11 tests. Nothing lowers
  them in play, and it starts at zero; how a loaded game's buildings are filed again is not read
  ([15-behaviour](docs/15-behaviour.md#function-11s-two-bars--read-and-measured)).
- [ ] [M6] How the loader turns a `varset.var` default into a value. Queued 2026-12-13 from the README's table. The engine reads hex
  after `0x`, a decimal, or a float truncated for an integer type, and every shipped default reads
  either way, so only a modified file could tell
  ([15-behaviour](docs/15-behaviour.md#the-vocabulary-varsetvar)).
- [ ] [M6] What the formula parser does with `N`, `S`, `B` and `A`. Queued 2026-12-13 from the README's table. The tokeniser hands
  the four to a branch of its own rather than the precedence stack (`ai.dll:0x1001543b`); the arms
  themselves are read and followed, and no shipped formula uses one
  ([15-behaviour](docs/15-behaviour.md#the-fml-operators--read-and-measured)).
- [ ] [M12] When a built mine's order 10 starts. Queued 2026-12-13 from the README's table. It is *derived* to wait behind the
  construction sphere's, while the mine's draw is *seen* from the moment it appears; the engine draws
  from its making and digs from the sphere's end
  ([23-economy](docs/23-economy.md#a-mine-digs-to-500-and-then-a-draw-does-not-empty-it--read)).
- [ ] **[M6] The single missions' enemies build no towers and do not defend their base.** Raised
  2026-12-13. Their script, `scream`, asks function 58 for the clan's buildings to upgrade until it
  answers `ERROR`; what 58 computes is read, the engine answers 0 for ever, and the loop runs to a
  takt's million nodes, about 20 ms, with the 23 nodes after it never reached. Answering it is not
  enough: the tower wanted next is put where function 18 says, which is not answered either. No
  campaign mission calls it
  ([15-behaviour](docs/15-behaviour.md#function-58-walks-the-buildings-to-upgrade--read-and-measured)).
- [ ] A flyer on C04 M02 that stays *landing* 66 m from the generator for about ten minutes. *Seen
  2026-12-13 on the engine*, as a test brought the mission to its win, and not looked into.

## Mission progression

[34-progression](docs/34-progression.md#not-established)

- [ ] What the behaviour does with the message 6 it sends itself.
- [ ] [M6] What takes a dead unit off the route lists function 32 reads. Left 2026-12-05, when what
  takes an object off its clan's count closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-progression)):
  only a unit's own report moves an id (`ArealMap.dll:0x1001fb40`), and a dead unit reports no more;
  the engine takes a destroyed or deleted unit off every route's list at once
  ([34-progression](docs/34-progression.md#who-stands-in-a-route--read)).
- [ ] [M12] What `AddOrder`'s float test refuses (`Behavior.dll:0x10004aef`), the one refusal under
  function 15's answer not followed when the answer closed 2026-12-05
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-progression)); and the engine still hands the order over
  after the handler's run, where the game hands it inside the call
  ([34-progression](docs/34-progression.md#what-the-scripts-ask--read-and-measured-1)).
- [ ] [M6] Which flag the ambient variations' day and night lists are picked by. Queued 2026-12-13 from the README's table. It is
  slot 6 of interface 3 of the level's `+0xae4` object (`iron3d.dll:0x1008e7f7`–`0x1008e81a`); which
  object that is was not followed. The engine calls it night when no celestial body is up
  ([34-progression](docs/34-progression.md#ambient-sound--read-and-measured)).
- [ ] [M6] The order the resource manager looks a sound's name up in, when two descriptors bind it.
  Queued 2026-12-13 from the README's table. The engine takes the mission's own before `ui/game_resources.cfg`, and every training
  message resolves so to the member its descriptor names
  ([34-progression](docs/34-progression.md#messages--read-and-measured)).
- [ ] [M10] Which keys do anything while a briefing plays, state 5, besides Esc. Queued 2026-12-13 from the README's table. In the
  engine none does ([21-briefing](docs/21-briefing.md#not-established)).
- [ ] [M20] The help screen's *Controls* page: where a command's key stands beside it, which the
  page's own draw of a pair says, and what the list under *FREQUENTLY USED KEYS* holds, a set of
  bindings handed in at `iron3d.dll:0x10068a7f`
  ([35-hud](docs/35-hud.md#the-help-screen--read)).
- [ ] [M20] How strings 6170 and 6223 are put together for a message heard before: one line or two,
  and in which of the record's texts (`iron3d.dll:0x10095347`–`0x10095447`)
  ([34-progression](docs/34-progression.md#messages--read-and-measured)).

## Files and formats

[17-saves](docs/17-saves.md#not-established), [16-research](docs/16-research.md#what-is-not-read-here),
[19-descriptions](docs/19-descriptions.md#what-is-not-read-here), [18-vocabulary](docs/18-vocabulary.md),
[21-briefing](docs/21-briefing.md#not-established), [06](docs/06-open-questions.md), [22-settings](docs/22-settings.md),
[12-rsli](docs/12-rsli.md#not-resolved)

- [ ] Saves:
  - [ ] most chunks' contents (the control chunk past `+32`, the wizard, behaviour, building and tree chunks)
  - [ ] the clan word before each mind list
  - [ ] the 24-byte records (~~and the `1, id, id` triple~~ — read 2026-12-15: the interface
    `CState`'s own save, a 1 and the logical ids of the unit and the building in the stack's first
    mode-1 record, which a load boards again, [17-saves](docs/17-saves.md#loading--read-and-seen))
  - [ ] the AI state's layout
  - [ ] whether a mind list's ids are logical ids
- [ ] What the words behind `objects.dlb`'s `A` and `N` are, and why twelve clip-less guns carry `A4`
  and `A5`. (~~what the `A` and `N` size letters stand for, and the 37 exceptions~~ — partly answered
  2026-09-18: the **referents** are pinned. `N` is the five `ANM` animals, which the research tree marks
  role 7 and no others; `A` is 27 fortification fittings, 21 of them fitted only under an `fr_*` root, and
  every line in the file that says "fortification" belongs to one. The words are **not recoverable**: the
  classification vocabulary reaches no shipped binary, with the `objects.dlb` token itself as the control.
  Of the 37 exceptions, 25 fall out of a rule — a weapon's `A<n>` is the size of the **round it fires** —
  7 more fire `f`-lettered rounds the rule cannot grade, one is a mobile builder, and 12 stay unexplained
  ([19-descriptions](docs/19-descriptions.md)).)
- [ ] What the word after `data.tma`'s map path was for — it marks the free-play maps, but `Single.02`
  disagrees with every reading. (~~what reads a building's start flag back, and the word after the map
  path~~ — closed 2026-09-18, both negatively and with controls: *nothing reads either*. `IMission`
  slot 11 returns the map word and no module calls it; the mission pointer is never stored outside the
  five frames that hold it. **The start flag's half was
  wrong**, corrected 2026-09-30: the landscape insertion calls `IBuilding` slot 13 through an answer it
  keeps on the stack, and the flag keeps a building at its file height
  ([04-missions](docs/04-missions.md#the-start-flag-keeps-a-building-at-its-file-height--read-and-measured)).)
- [ ] What the landscape, camera and atmosphere component constructors read.
- [ ] The ten text-out callers not followed, and the rows that centre a line. Left 2026-11-10 when
  where a caller puts the next line closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#files-and-formats)):
  of the 36 calls in `iron3d.dll` that ask the font's height and draw, 10 are not followed
  (`0x10015264`, `0x10045658`, `0x10046006`, `0x10059754`, `0x100661d0`, `0x10069d97`,
  `0x1006b4e7`, `0x1006bbb7`, `0x1009a02e`, `0x1009a452`); and the engine centres a line in a row
  by the glyph cell in seven places — the commander's, the factory's, the map's, the game menu's,
  the research box's, the wingmen's and the designer's — where the game's centring reads take the
  height, one less, and were not set against those sites one by one
  ([12-rsli](docs/12-rsli.md#where-a-caller-puts-the-next-line--read-and-measured)).

## Mission 02, *The Constructor*

[34-progression](docs/34-progression.md#not-established), [36-factory](docs/36-factory.md#not-established),
[37-designer](docs/37-designer.md#not-established), [38-designs](docs/38-designs.md#not-established),
[39-boarding](docs/39-boarding.md#not-established), [24-motion](docs/24-motion.md#not-established),
[31-packages](docs/31-packages.md#not-established)

**Boarding, flying and getting out**

- [ ] **Whether a boarded hero's control system writes its object's place while the bot carries it**,
  and so what a clan's areal map and an AI order that names the hero read. *Narrowed 2026-12-15*
  from what else reads that place ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-02-the-constructor)):
  no radar lists a hero aboard, boarding taking it out of the tree the radar sphere walks
  (`Terrain.dll:0x10025f40`), and the route lists and the scripts read the game frame's place. The
  hero's control system is still ticked and writes its hull's matrix into the object
  (`Control.dll:0x10005a85`); whether it does so for a body standing still is not followed, and that
  leaves a clan areal map's refresh (`ArealMap.dll:0x100018dc`, which keeps the place
  `ai.dll:0x10006213` measures from) and an AI order naming the hero. Every reader the engine has asks
  the frame's place ([39-boarding](docs/39-boarding.md#what-else-reads-the-boarded-heros-place--read-in-part)).

**Walking into the Large Factory**

- [ ] [M11] **Why a flyer keeping the floors loses C04 Mission 02's bunker command view.** *Narrowed* 2026-12-15 from which way a flyer takes to a pod under a floor ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-02-the-constructor)): the hall way's, as a walker's, `TrajectoryInBuilding` (`Behavior.dll:0x1003fde0`) taking each point at its vertex's own height (`0x1003fe6a`), so no floor stands across it, and Mission 04's helicopter goes in by exit 67 and down to the pod with the floors kept or not. But with a flyer keeping them, as its collision flags are read to (8, from states that all lack bit 4), C04 Mission 02's bunker command view is left 3 s after its flyer takes the research centre, at 138.9 s, and the hero is put on foot, the bunker and its manual control still standing; why is not followed. So no robot keeps the floors yet, and a walker's segment test (`Control.dll:0x1001dbad`) and the wall test a walk asks before it sets off pass them as its push-out does ([24-motion](docs/24-motion.md#the-ground-inside-a-building--read-in-part-and-measured)).
- [ ] [M14] Which cells a building draws, in two points left 2026-12-15 when the portal walk went into the engine ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-02-the-constructor)): whether the command view's and the briefing's cameras count as in a building, the read taking the eye as inside only on a camera whose parent is a unit (`Terrain.dll:0x10058ff6`) and theirs made with a parent out of a register (`iron3d.dll:0x100364a0`), not followed, where the engine takes every camera within the building's agent sphere as inside; and which portal batches the face source marks `0x20` (`AniMesh.dll:0x100135d4`–`0x10013647`, a test over items the batch's node names), which the draw skips whole, queueing no room ([24-motion](docs/24-motion.md#a-building-is-drawn-cell-by-cell-through-its-portals--read)).

## Mission 03, *The Field Base*

[40-command-mode](docs/40-command-mode.md#not-established), [41-commander](docs/41-commander.md#not-established),
[42-selection](docs/42-selection.md#not-established), [32-builder](docs/32-builder.md#not-established),
[23-economy](docs/23-economy.md#not-established), [31-packages](docs/31-packages.md#not-established),
[34-progression](docs/34-progression.md#not-established), [37-designer](docs/37-designer.md#not-established)

**Where the engine is weaker than the game**

- [ ] **Why the recording's transport takes 8 s from the mine's exit to its loading place on its second
  approach**, where its first takes 4.5 s and the engine's 4 to 4.5. *Narrowed 2026-12-15* from a round
  13 s longer than two full-speed walks ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-03-the-field-base)),
  which was the table's own 429 m from the lode to the warehouse's origin: a walk runs from rest in one
  hall way to rest in the other, 411 to 438 m in 22.0 to 25.3 s, and the engine's round is 87.1 to
  88.0 s against the recording's 90.7, re-timed a frame at a time. The recording's transport also stops
  1.5 to 2.5 s at each building's first exit on the way in
  ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)).

**Left by the nineteenth round** (2026-12-15)

- [ ] What the other keys under `DEBUG_KEYS_ON` do, found by the sweep that closed Alt+F
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-03-the-field-base)) and not followed: plain D in
  the `WM_CHAR` handler toggles an `all_map` switch that lets a clan-sight test pass, and I, O, P and [
  call `Behavior.dll`'s `PressDebugKey`. The install does not set the key, and the engine needs none
  ([40-command-mode](docs/40-command-mode.md#altf-the-debug-monitor--read)).

## Mission 04, *Teleport*

[40-command-mode](docs/40-command-mode.md#not-established),
[16-research](docs/16-research.md#not-established),
[27-ownership](docs/27-ownership.md#not-established),
[31-packages](docs/31-packages.md#not-established),
[34-progression](docs/34-progression.md#not-established),
[24-motion](docs/24-motion.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[35-hud](docs/35-hud.md), [41-commander](docs/41-commander.md#not-established)

The section's 22 lines were worked whole on 2026-12-13: 18 closed and 4 narrowed
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-04-teleport)). The 7 they left were worked again
on 2026-12-15, with Missions 02 and 03, and what is below is what is left.

**Against a recording**

- [ ] The briefing's route, *narrowed 2026-12-13 and 2026-12-15*: the build (60.0 s against the
  recording's 62), the player's own flying (48 level, 54 climbing, 24 sinking), the L-2f with the
  Large Battle Turret (Part 3's at 77 level and 85 climbing, Part 7's at 42 and 47, both as the engine
  flies them) and the Teleport's plateau from the air (the briefing's own waypoints) are set beside
  recordings. **No recording on hand shows** a large flyer its AI takes to a place or to the HQ (the
  engine: 56 s over 690 m, 12.3 m/s on average), nor a bot set down on a plateau. The nearest are Part
  3's L-2f on Follow closing on the hero at 18.7 m/s, 87 % of its 77 km/h, and Part 6's SFC-26 flying
  794 m in 51 s ([34-progression](docs/34-progression.md#mission-04-teleport-end-to-end--derived)).
- [ ] What drew Part 6's Large Factory research down to 0.40 ore a second from 16:38 to 17:46, where
  the whole runs at 0.467. *Narrowed 2026-12-15*: Part 9's research runs at each grade's bound over
  its 23 stretches, so the stretch is the exception. It is spent in the Small Bunker's guns through
  three fights, with no page and no resource rows on screen, Ore at 11 % and Energy 24 % before and
  30 % after. 0.401 is 0.86 of 0.467: a KPD of 0.86 at the centre or the mine, or a taker not seen,
  would give it ([16-research](docs/16-research.md#against-the-recordings--seen)).
- [ ] Whether Mission 04's tuned design reads 60 or 68 km/h at 344.5 s: docs/16 has 60, and in the
  panel's font a 0 and an 8 differ by one stroke at the recording's size. The design's own speed,
  worked out from its parts, would settle it ([16-research](docs/16-research.md#against-the-recordings--seen)).

**Not read**

- [ ] **What reaches a unit's own two lights through their manager, not through the mesh.** *Narrowed
  2026-12-13* from the hero's panel dimming in the pod room, and *2026-12-15*: from 409 to 411 s the
  figure is one flat colour, (103, 128, 71), its lights giving nothing, where at 400 to 407 s it is
  (134, 219, 123), and the stair's step is × 0.83, 0.48 and 0.61 by channel, a colour and not a length.
  None of what was read carries a colour from the unit, its parent or its floor: the draw item's
  material is the batch's own phase (`Terrain.dll:0x100454ac`–`0x10045524`), the light manager's slot 7
  copies a light record whole and turns only its place and direction (`0x1008036c`–`0x10080384`), a
  directional light's colour reaches the lighter as stored (`0x1004ecd4`–`0x1004ecf7`), and the mesh's
  handles to the two lights (`+0x264`, `+0x268`) are read by slot 28 alone
  (`AniMesh.dll:0x10005a13`–`0x10005b1e`). Left: a writer that reaches the two light records through
  their manager by index, or switches them off. The engine lights the figure the same everywhere
  ([10-sky](docs/10-sky.md#not-resolved), [35-hud](docs/35-hud.md#what-mode-2-does-with-the-colour--read-measured-and-seen)).

## C03 Mission 02, *The Convoy*

[playthrough-feedback](playthrough-feedback/feedback.md), [14-controls](docs/14-controls.md),
[29-weapons](docs/29-weapons.md), [31-packages](docs/31-packages.md), [26-damage](docs/26-damage.md),
[11-effects](docs/11-effects.md), [32-builder](docs/32-builder.md)

What was left on 2026-10-01 of the list made by setting the mission against "Let's Play - Parkan:
Iron Strategy, Part 6" (-yNnsqudMzw) and its bonus "Part 6.5" (9SBZOCWv_vE). Lines of that list
already queued in their own areas: Enemy 1's builds, narrowed 2026-10-10 to the `AI_*` designs
the recorded game seems to lack, and function 41 (*AI, scripts, packages and economy*); a save's own bytes (*Mission 03*); C03 M01's lava, the lit colour's remainders with the
Outpost's lavender face, and a captured building's emblem (*Sky and rendering*); the Large
Factory's masts (*Effects and sound*).

**Seen in the recordings and not yet set against the engine**

- [ ] **The second raid's warning in Part 6.5.** Part 6 shows I02 at 22:32; Part 6.5 never does. A
  dead unit is given no order, so the line stays silent if unit 14, the LWW-3, is lost before its
  timer; but no frame of Part 6.5 names an LWW-3 (the target panel's name bar, read every 2 s), so
  whether it was lost first is not found.
- [ ] **The Light Tower's shield under fire.** A large translucent green dome stands over the
  tower's top while it is attacked (48:30–49:20). `mtow02` carries a shield generator, 11,000 × 6,
  and the engine plays its flash, a type-9 dome whose pole now points at the hit. The two were not
  set side by side: two tries at standing the hero before Enemy 2's tower (`--face mtow02.dat,90
  --hold SCAN_LMOUSE`, seen with `--look`) showed no flash, and whether its shots were landing was
  not checked ([26-damage](docs/26-damage.md#what-a-shield-hit-draws--read-and-measured)).
- [ ] **The sparkles about a gun and what it hits.** White four-point stars about the muzzle and
  the unit being shot (48:05, 48:40): the gun flashes' and hits' own sprites, `DUST.0`'s star
  cells, worn by `splash5`, `plas_shoot`, `taser_shoot` and five explosions' sprites — not the
  weather, as the first pass had it. Not set against the engine's
  ([11-effects](docs/11-effects.md)).
- [ ] **The effect light on the ground.** The recording's orange pool about a warbot as it is hit
  (11:14) was not rendered from the same place in the engine; the 100 to 200 m reach of a large
  blast's light is by the read, not by a frame ([11-effects](docs/11-effects.md)).
- [ ] **The builder's upgrade from close by.** The dome's texture and shape match (33:32, 33:50);
  an upgrade itself — the old building under its dome from 26 to 31 s in, and the new one coming
  up under the dome played backward at 50 s — was not run in the engine beside 33:30–33:50
  ([32-builder](docs/32-builder.md#upgrading-a-building--read)).
- [ ] **Campaign 02's Outpost facade.** Bright yellow-green in the recording ("Let's Play -
  Parkan: Iron Strategy, Part 3", UfyUzq8k2kY, 1:22) and a dim olive with an orange block in the
  engine; its emblem matches. Not looked at again since the frame's colours were put right on
  2026-10-01.

## Not looked at at all

- [ ] The network protocol.
