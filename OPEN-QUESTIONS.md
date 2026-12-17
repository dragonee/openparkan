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

- [ ] **[M10] Which reflection mode the recordings' machine ran**, and the lake's brightness with it.
  *Narrowed 2026-10-03, 2026-12-05 and 2026-12-17* ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)):
  how a liquid is drawn is read — for the mirror's camera, in either mode, the cell draw sets the
  liquid's item to an ambient alpha of 0.1 and blend mode 4 (`Terrain.dll:0x100447d9`, `0x100447e6`),
  so the mirror holds nine tenths of what the liquid mirrors, and under `REFLECTION` the liquid also
  takes its twin's microtexture doubled over it. What is left is which mode that machine ran: no
  device test stands between `Iron_3D.ini` and the mode, and an ini with no `EMBM` line runs
  `REFLECTION` (`iron3d.dll:0x10005513`, through `atol`). *Derived* from the engine's own mirror,
  `REFLECTION` draws C03 M01's lava about (238, 4, 0) and (251, 5, 0) with `LAV07.0`'s cells plain,
  and `REFLECTION_SHIFTED` (115, 5, 10) and (122, 5, 11) with no texture of the lava's own; the
  recording has (208, 7, 4) ("Let's Play - Parkan: Iron Strategy, Part 5", PfAg6zSe-yM, 1:25). The
  lava's numbers and cells and Mission 01's mirrored smoke favour `REFLECTION`, Mission 01's soft,
  streaked image `REFLECTION_SHIFTED`. The lake's (162, 248, 253): under `REFLECTION` a channel comes
  out brighter than the sky it mirrors wherever `WATER_M`'s texel by its lit colour is past 127
  (*derived*), not computed for the recording's moment. The engine draws `REFLECTION_SHIFTED` alone,
  as this install's ini has it ([03-terrain](docs/03-terrain.md#not-established),
  [03-terrain](docs/03-terrain.md#what-the-recording-shows--measured)).
- [ ] [M10] Whether the water's mirror ever shows a sprite that goes without the depth test. Left
  2026-12-17, when what the mirror draws closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)):
  under `REFLECTION_SHIFTED` the mirror files its sprites in layer 6, after the liquid in layer 1,
  whose depth hides every depth-tested one, but a sprite carrying bit 8 skips the test while its
  effect's tested point is in view (`Effect.dll:0x10009930`); whether the mirror's camera, under the
  ground, ever sees such a point is not followed, and the engine draws no sprite in its mirror
  ([03-terrain](docs/03-terrain.md#what-the-mirror-draws--read-and-measured)).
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
- [ ] **[M2] A robot's shadow: how its cell is laid and blended.** *Narrowed 2026-12-17*
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)): the three parts the read had *inferred*
  are read — the way and weight from the object's lights (`Terrain.dll:0x10051020`, called from
  `CShade::BeginDraw` at `0x100518eb`: the sun's main light tipped down 0.3 for a building; for a
  robot that and every point light on, not owner-only, of range 10 or more, that reaches its sphere),
  the robot's own silhouette drawn black into a 64 or 32 texel cell of a 256 page
  (`0x100520c0`, `0x100525f3`), and each corner carried down onto a face's plane and clipped by its
  three edges (`0x10053d63`, the clipper at `0x100504a0`). **Left**: how the cell is laid on the
  square and blended with the ground (the item at `0x100544b4`), what `RobShadowSmooth` does, and
  which faces the walk between the corners lists; and no recording's shadow has been set against
  the read. **The engine casts no shadow**, the pass left unbuilt while its blend is not read
  ([07-objects](docs/07-objects.md#a-robot-casts-a-shadow-on-the-ground-under-it--read-and-measured)).
- [ ] The plant in C02 M03's briefing shot. *Seen 2026-10-31, not investigated*: at briefing time
  10 s (Part 4, Qqs8_i9IeUU, 0:42) the engine draws the plant at the middle of the frame pale white
  where the recording fogs it into the sky.
- [ ] What a footing face's second UV pair holds. Left 2026-12-17, when what lights a footing closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): the basement builder matches
  corners by place within 0.01, the UV words and the blend, and never initialises the pair at
  `+0x18`; what it holds when the insertion fills the zero normals in, and whether it splits more
  corners than the read's tiles do, is not established
  ([03-terrain](docs/03-terrain.md#what-a-basement-face-wears--read-and-measured)).
- [ ] The prologue's ground. *Seen 2026-12-13, not investigated*: in C01 M01's briefing at 72 to 75 s
  ("tricky tellus prologue and mission 1", GOg6Dy_K-F8, 76 to 79 s) the near ground is (20, 5, 0) to
  (47, 11, 0) in the recording and (63, 16, 0) to (156, 34, 0) in the engine, two to three times as
  bright, while the far hills agree to within 10 and the sky is bluer in the recording.
- [ ] **What dims the hero's panel figure in the Teleport's pod room**, from (134, 219, 123) at 400 to
  407 s to one flat (103, 128, 71) at 409 to 411 s, × 0.83, 0.48 and 0.61 by channel. *Left 2026-12-15* by
  the twentieth round ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-04-teleport)): nothing read up
  to the lighter does. No store reaches a unit's two light records after their set-up, and nothing per
  floor reaches the gather, so what is left is the device's stage after the lighter, not followed. The
  engine lights the figure the same everywhere
  ([10-sky](docs/10-sky.md#the-scene-colour-is-a-floor-under-every-lit-vertex--read-and-measured)).

## Effects and sound

[11-effects](docs/11-effects.md#not-resolved)

- [ ] [M4] A type-10 lump's remainders. *Narrowed 2026-11-10 and 2026-12-17*
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)): its material and its lighting are read
  and in the engine — every corner lit once, at its first draw, through the shade's lighter, by its
  table vertex made unit (`Effect.dll:0x10009d10` and five more initialisers). **Left**: its tumble,
  an angle a draw at a frame rate no file sets, which the engine takes at 60 a second; the fall's
  clock, which the game steps at each draw, so a manager drawn twice between updates — the water's
  mirror draws the landscape's, the buildings', the trees' and the stones' — runs a lump's fall and
  spin ahead (*derived*, no recording checked); whose lights light it, the owner's interior and its
  owner-only lights not followed, the engine's explosions being the world's; that a part merged into a
  unit wears its chassis's list 0, *inferred*; and the 1 → 0 block, which no recording shows
  ([11-effects](docs/11-effects.md#type-10-is-a-lump-of-geometry--read-measured-and-seen)).
- [ ] **Lasers, Tesla guns and flamers fired by any unit but the hero, and by towers, make no shot
  sound.** Raised 2026-12-13, from the code and the data and not by listening: 345 fitted guns hang
  theirs (`gun_las_01_sfx` and the like) with an action 3 in their load group, and the engine's
  `gun_part_effects` takes actions 4 and 10. The laser's and the Tesla's are in time mode 1, so
  making them at load as any other would also play each once as the mission opens, and whether the
  game does that is not established ([13-control](docs/13-control.md#a-units-load-groups--read-measured-and-seen)).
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

## Motion, ground and controls

[24-motion](docs/24-motion.md#not-established), [13-control](docs/13-control.md#not-established),
[14-controls](docs/14-controls.md), [28-chassis](docs/28-chassis.md#not-established)

- [ ] [M14] What holds a tushkan in its stand anchor, and whether the engine can then give the
  walking animals the read's 45 to 95 m. *Narrowed 2026-12-15* by the twenty-first round
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls)): the read is whole at the
  walker, all 11 placed walking animals being given the raised points (`Behavior.dll:0x10040f52` an
  equality on the Type, which all 29 placed animals meet), and the climb never reaches the planner,
  `0x3030` zeroing a walker's up axis. Nor is the height what holds C02 M03's tushkans: at the
  stand-in's 15 they stand too, three over 600 s of the 14 missions against the read's two, and over
  25 minutes at 252, 953 and 391 s. **Left**: whether a tushkan in its stand anchor with 6 to 18 m/s
  written can take any moving state (`a_a_l1.ctl`'s run anchor 107, with no edge in the cost table),
  a one-point leg out of a stop asking up to twice the walk's speed and a replan starting from the
  last point's velocity (`Wizard.dll:0x10002d18`); and why, raised, C04 M01's hard fight leaves its
  S-7f more than the neutral warbot and the hero take, and two quick loads on C03 M02 draw unlike
  what was saved. *The Convoy*'s two small lobsters do not tell the read from the stand-in
  ([24-motion](docs/24-motion.md#a-flyers-walk-points--read-and-measured)).
- [ ] [M8] The local path's own way about a contour, and the sub-areals' shapes and centres.
  *Narrowed 2026-12-15*: the heading curve past a segment's end closed and is in the engine. Read
  since: the obstacle run (`Behavior.dll:0x10022540`) returns a length, from a point along the
  contour's edges corner by corner to a second point, 0.0 on a bad corner index; the outline's
  version (`0x10022650`) is not read. The sub-areal tracer at `0x1000fe00` names itself
  `GenerateSubAreal()` and walks trees of points; which vertices a traced polygon keeps is not read.
  The engine still walks an areal's triangles where the game runs the contour. Read beside it and not
  in the engine: the local path passes over any place within 3 m of where the last leg ended inside
  one areal (`Behavior.dll:0x100390f0`, `0x1003a1f0`), where the engine passes over only a walk's last
  place, and a follower at C02 M01's bridge foot creeps up to an exit's approach point 0.8 m off
  ([24-motion](docs/24-motion.md#the-local-path--read)).
- [ ] [M3] A mover's segment against a building through `CBuilding`'s own cell walk, in the engine.
  *Read 2026-12-15* by the twenty-first round: the pair's face query is `CBuilding` slot 6
  (`Terrain.dll:0x1005a6c0`), reached through interface `0x18`, and walks the exterior list outside
  the sphere, inside it the rooms whose level-0 box plus 1.0 and whose mesh hold the segment's start,
  and on through the portals it strikes, up to 200 times. The engine meets every shut face of a
  building; its `Solid` carries no cell or portal
  ([28-chassis](docs/28-chassis.md#a-buildings-faces-are-met-cell-by-cell--read)).
- [ ] [M4] The life update and power tick on every tick for the unit the player looks out of.
  *Read 2026-12-15*: they run every tick while the control's `+0xd4` counts down
  (`Control.dll:0x1000c7ce`), which the unit's render sets to 100 each frame it draws it through its
  own first-person view (`AniMesh.dll:0x1001505a`); the engine runs every object's every 218.75 to
  281.25 ms. Also *not established*: that nothing but the renders sets either countdown
  ([24-motion](docs/24-motion.md#water-and-lava-beds-kill--read-and-measured),
  [28-chassis](docs/28-chassis.md#when-the-picture-moves-between-steps--read-and-seen)).
- [ ] Whether the game's hull turns past the heading the Wizard asks for. *Noticed 2026-12-15*, not
  followed: as read, the Wizard's spin is the angle over the frame's dt × the turn rate, held to ±1
  (`Wizard.dll:0x100034c0`), and a state step turns the hull by spin × rate × the step's dt
  (`Control.dll:0x10014b56`), so by the angle × step ÷ frame each step; the engine turns by the angle
  itself, held to rate × step. Either the game overshoots or a piece of the read is missing
  ([24-motion](docs/24-motion.md#how-the-ai-drives-a-machine--read-and-measured)).
- [ ] **[M15] Whether a control pod's glass canopy keeps out a unit too tall to pass under it.**
  *Narrowed 2026-12-15* ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls)):
  all 234 `B_COMP_3G` faces are upright walls facing out of their ring, open above and below, and the
  push-out takes them whole, building each plane from the stream-7 normal and asking no batch word
  (only the hider test asks the two-sided bit, `0x1000d865`, and skips only hidden nodes). On 15 pods
  the waiting canopy's lower edge is 5.48 to 5.80 m over the pad. **The lead**: the Small Mine's pod
  (`fr_l_mine`, `smine01.dat`) waits with its canopy *down*, a 5.8 m ring of walls round its pad that
  nothing outside could get through as read, so a recording of a Small Mine taken at its pod would
  settle this for every pod. Also not established: the canopy's way down, Part 4's red rising from
  the foot of the view at 21:46.3–21:47.4 and staying below the eye. The engine lets every mover
  through those 234 faces ([24-motion](docs/24-motion.md#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in),
  [27-ownership](docs/27-ownership.md)).
- [ ] **What holds Mission 03's transport at its place before the transfer begins**, about 2 s of
  the 3.9 by which its round (91.0 s place to place) outlasts the engine's (87.1). *Narrowed
  2026-12-15* by the twenty-first round: tracked ten frames a second, the land crossings agree (13.5
  and 14.6 s exit to exit against the engine's 12.2 to 14.5, a third with one 1.9 s stand 20 m short
  of the storage's exit) and the hall ways agree to 0.3 s. The recording stands 1.4 to 1.8 s longer
  at the storage, 0.8 to 1.0 s of it between the mark settling and the Ore bar starting, and 0.4 to
  0.9 s longer at the mine; the engine's transport unloads within a frame of stopping. The read has
  0.7 s of settling for the walker's last point and a takt timer
  ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)).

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
- [ ] **Why the engine's L-2f on Ballen's Crossing stops about 100 m short of C02 Mission 02's enemy
  units on its Route**, and whether the game's would. *Seen 2026-12-15* by the twentieth round while
  timing Part 3's Route ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-04-teleport)), with the
  mission's enemy units left in place, and not followed: in the recording those units had been fought
  already, and the install test hands them to the player
  ([34-progression](docs/34-progression.md#mission-04-teleport-end-to-end--derived)).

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
