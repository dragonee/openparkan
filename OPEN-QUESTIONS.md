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

- [ ] **[M9] Camouflage's remainders**, narrowed 2026-12-18
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): what draws the dark patch with a
  white highlight on the hero's back in every camouflaged frame of the recordings, which is none of
  the 37 see-through batches (they are the canopy's glass and the Eye), where on the back stand the
  radar's `NH_RADR1` (batch 28) and the deflector's `NH_DEFL1` (batch 26), neither flagged; which of
  the shield's own power test (`Control.dll:0x10026510`) and the generic component setter for a state
  below `0x1000` (`0x10021f30`) puts camouflage out in the bunker's shaft in Part 1, at 13:35.0–13:35.5
  as the hero rises into the pod room, the pod and the capture 15 s later ruled out; and a
  camouflaged machine seen from outside on a floor or a bridge, or an enemy in the ground's texture,
  neither found in a frame. The engine's camouflaged hero was not set against the patch:
  `--tap 2:SCAN_H` turns camouflage on headless, as the pod room's panel figure was drawn
  ([07-objects](docs/07-objects.md#what-a-camouflaged-machine-wears--read-and-seen)).
- [ ] **[M2] A robot's shadow: its four remainders.** Left 2026-12-18, when the shadow was read and
  built ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): which sphere the object
  answers the shade (slot 9 with 2, `Terrain.dll:0x100516a7`), where the engine takes the sphere about
  the vertices it draws; in what order a frame's twenty are taken (`MaxShadowsQty`, the order the
  objects are drawn in), where the engine takes the nearest; which faces the landscape's `ITerrain`
  slot 6 hands a robot of radius 10 or more (`0x100539f2`), where the engine takes the dry faces of the
  sphere's box within its radius of the centre's plane; and where the page's own table puts each cell
  (`0x100507e3`), where the engine lays them in rows, twelve of 64 over sixteen of 32. No recording's
  shadow but training mission 1's at 221 s has been measured
  ([07-objects](docs/07-objects.md#a-robot-casts-a-shadow-on-the-ground-under-it--read-and-measured)).
- [ ] **[M10] The lake's brightness under `REFLECTION`.** Left 2026-12-18, when the recordings' mode
  closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): both series' machines ran
  `REFLECTION`, so Mission 01's lake, (162, 248, 253), is the liquid's own texture, `WATER0.0`, mean
  (181.5, 180.6, 183.2), by its lit colour over nine tenths of its mirror. The recording's green of
  248 needs the lights to sum to about 1.4, and red then comes to about 120 against 162 (*derived*),
  not computed for the recording's moment. The engine draws this install's `REFLECTION_SHIFTED`, and
  no switch draws the other mode ([03-terrain](docs/03-terrain.md#not-established)).
- [ ] [M10] What the mirror's answer to a bit-8 sprite's in-view test does to the scene's own draw.
  Left 2026-12-18, when the mirror's bit-8 sprites closed: the answer is the instance's for a manager
  tick, and the first camera to draw it answers for every draw of that tick (`Effect.dll:0x10007f92`),
  under `REFLECTION_SHIFTED` the mirror's, from under the ground; so a bit-8 sprite whose line from
  the mirrored eye meets the water sheet would be drawn in neither the mirror nor the scene
  (*derived*), and no recording was set against it. The engine tests the scene's sprites from the
  scene's eye ([03-terrain](docs/03-terrain.md#a-sprite-that-goes-without-the-depth-test--read-and-measured),
  [11-effects](docs/11-effects.md#bit-8-and-the-tested-point--read-and-measured)).
- [ ] The prologue's sky. Left 2026-12-18, when the prologue's ground closed on its sun
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): in C01 M01's briefing at 73.5 s
  the sky is (135, 49, 139) in the recording ("tricky tellus prologue and mission 1", GOg6Dy_K-F8,
  77.5 s) and (99, 8, 59) in the engine, which the wrapped stamps did not move.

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

- [ ] [M14] Whether the engine can give the walking animals the read's 45 to 95 m, now that what holds
  a tushkan is read. *Partly answered 2026-12-18* by the twenty-fifth round: it is the stand anchor
  itself. Of `a_a_l1.ctl`'s 8 anchors among its 109 states, at 6 to 18 m/s written only run anchor 107's
  box applies, and every cost to and from 107 is 1,000,000 or more, so no edge reaches it (the planner,
  `Behavior.dll:0x100051c0`, `0x1000524c`, `0x10005275`, `0x10005288`); state 0 plays again until what
  is written falls below 6. On the engine, its Wizard now timed by the state step, C02 M03's tushkan
  writes 6.3 m/s 0.33 s into its first walk, before its 250 ms stand step comes round, and stands from
  then on with 17.4 to 26 m/s written; C02 M02's two stand 149 and 23 s of 150. That the game's do the
  same is *derived*: no recording shows a tushkan. **Left**: the heights stand-in, every walker's 15
  where the read raises all 11 placed walking animals to 45 to 95 m (`Behavior.dll:0x10040f52`); and why,
  raised, C04 M01's hard fight leaves its S-7f more than the neutral warbot and the hero take, and two
  quick loads on C03 M02 draw unlike what was saved
  ([24-motion](docs/24-motion.md#a-flyers-walk-points--read-and-measured)).
- [ ] [M8] The local path's own way about a contour: which of a step's two areals a waypoint and an
  exit's approach carry, and the sub-areals' shapes and centres. *Narrowed 2026-12-18* by the
  twenty-fifth round: the 3 m pass-over is not the small change it looked. A walker's head in another
  areal than the start's is queued straight with no distance test (`Behavior.dll:0x10038ed7`–`0x10038f3c`);
  only a head in the start's areal, or any head of a flyer's, is dropped within 3 m (`0x100390a3`,
  `0x1003a207`–`0x1003a23f`), its rest mark handed on only after a clear line. Which of a step's two
  areals a waypoint (`0x100371c4`) and an exit's approach (`0x1003852b`) carry is not read, so the
  engine still passes over only a walk's last place. *Read*: the outline's run (`0x10022650`) is a
  summed signed angle seen from a point, not a length, and the generator runs it both ways and keeps
  the smaller (`0x100395cb`–`0x100395f9`); the obstacle run (`0x10022540`) is a length along the
  contour's edges. Which vertices the sub-areal tracer (`0x1000fe00`, `GenerateSubAreal()`) keeps is not
  read. The engine still walks an areal's triangles where the game runs the contour, and a follower at
  C02 M01's bridge foot creeps up to an exit's approach point 0.8 m off
  ([24-motion](docs/24-motion.md#the-local-path--read)).
- [ ] [M3] What holds a mover at a shut door the cell walk leaves out, and then `CBuilding`'s cell walk
  in the pair. *Narrowed 2026-12-18* by the twenty-fifth round: the walk is written as read
  (`parkan_sim::cells`; `Terrain.dll:0x1005a6c0`, its portal step `0x1005b164`–`0x1005b1bd`, 200 at
  most `0x1005b012`) and measured, and the difference is one of behaviour, at the doors. Over the 21
  shipped meshes with a cell, at rest, a segment run into each of the 37,901 faces a mover does not
  pass, from 0.25, 1 and 3 m in front along its normal, meets none on 360, 757 and 2,729 of them; from
  0.25 m 356 of the 360 are a door's. A door's node hangs under the room it closes, so the walk meets
  all 478 door faces whose front is inside a room and 150 of the 506 whose front is in none. The engine
  still meets every shut face, the walk not wired into the pair. What holds a mover at such a door in
  the game is not read: the push-out over the agent's whole faces (interface `0x25`), or the conditional
  `0x20` a shut portal batch carries (`AniMesh.dll:0x100135d4`)
  ([28-chassis](docs/28-chassis.md#a-buildings-faces-are-met-cell-by-cell--read)).
- [ ] [M4] Whether anything but the renders sets the countdown that runs the player's own unit's life
  update and power tick every tick. Left 2026-12-18 when that update closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls)): only the control system's
  setter stores its 100 (`Control.dll:0x1000472a`, `0x1000473c`), reached through `IControl` slot 8, but
  of the 86 calls through `+0x20` that push two words, eight passing 0 or 1 and 38 passing a register
  were not followed to their object; the other modules' 21 stores to `+0xd4` and 28 to `+0xd0` were taken
  for other objects' and not each followed, nor 204 block copies
  ([28-chassis](docs/28-chassis.md#when-the-picture-moves-between-steps--read-and-seen)).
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
  through those 234 faces. *Swept 2026-12-18*, bounded: three campaign missions place `smine01.dat`,
  C02 M03's the enemy's and not in the let's play, C04 M02's the player's own from the start, and C03
  M02's the neutral clan's at (1085, 1351). Read every 6 s over both Convoy recordings, 702 frames of
  Part 6 and 410 of Part 6.5, the target panel names a *Small Mine* only in Part 6.5 at 3:54–4:06, the
  player driving away from it at 150 to 230 m, and a *Medium Mine* only in Part 6 at 65:24–65:30: no
  recording on hand takes a Small Mine at its pod
  ([24-motion](docs/24-motion.md#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in),
  [27-ownership](docs/27-ownership.md)).
- [ ] **What is left of Mission 03's transport round**, 3.4 s: 91.0 s place to place in the recording
  against the engine's 87.6. Left 2026-12-18 when what holds the transport at its place closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls)): the transfer waits for the
  task's takt as read, and the engine's Ore bar starts 1.0 and 1.3 s after the transport stops. The
  recording's third crossing holds a 1.9 s stand 20 m short of the storage's exit (387.3–389.2 s) that
  the engine's does not, and the rest of the 3.4 s is not placed
  ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)).

## Turrets, weapons and camera

[29-weapons](docs/29-weapons.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[28-chassis](docs/28-chassis.md#not-established), [25-sensors](docs/25-sensors.md#not-established)

- [ ] [M8] **Whether the game's raider tops the rise swinging across its aim**, as the engine's does.
  Left 2026-12-18, when the fire line's angle routine and report codes closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): a trace aims from the
  turret's rest, and over the raider's 24 draws the read trace gives the nudge's outcomes exactly,
  so a pair falls short on the raider's path and not its aim. On the merged tree of that day the
  first pair lands on 8 draws, the raider 270–289 m off on 7 of them, Part 6's about 290 at their
  end, and loses one to the rise on 16. The one raid watched, Part 6 at 824.5–834.2 s, shows none
  fall short, and no second raid was found. And a turret taken in the middle of a trace hands the
  lead frac(lead + 0.5 − world x), so the hull swings: *derived*, no recording shows it ([29-weapons](docs/29-weapons.md#not-established),
  [30-turrets](docs/30-turrets.md#a-turret-handed-to-the-player-looks-ahead--read-and-seen)).
- [ ] **Whether a building's damage reads as the player remembers it**, *partly answered*
  2026-12-18 ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): Part 4's
  valley Light Tower draws its turret on the target panel until 1294 s and none from 1296 s to the
  hero's death 17 s later, so it was not repairing, as the read has it for a small loss. Left: the
  5% is `mtow02`'s and the valley tower is `mtow01`, which is not weighed; and *a burnt-out
  generator shuts the teleport for good* is *derived*, no recording looked for
  ([26-damage](docs/26-damage.md#not-established), [27-ownership](docs/27-ownership.md#teleport-in-0x8000--read)).
- [ ] **Which round killed the hero in C02 M04's valley Light Tower.** *Narrowed again
  2026-12-18* ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): no unit's
  round bursting outside reaches the pod room, every gun on the mission's 12 armed designs having a
  blast of 3.5 m or less, and at 1313.3 s of Part 4 one white flash covers the floor before the
  hero, whose figure stays whole on its panel to the last frame, and the mission fails at 1313.5 s:
  one round that burst or struck inside. Which is not established, and the towers' own guns are not
  weighed ([26-damage](docs/26-damage.md#what-a-blast-reaches--read)).
- [ ] [M14] How an animal's gun aims. Left 2026-12-18, when the pose closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): its turret hands the
  guns the pitch channel's point as the sight (`Control.dll:0x10028130`), −1 on all five animals, so
  a shot does not converge and the round leaves along its barrel point's own direction
  (`0x1002a316`–`0x1002a34c`) on the `GP` node the pitch channel tilts. What the trace asks of the
  channels is not followed: the angle routine has no line to measure the yaw from, its two points
  standing in one place, and the pitch channel has no point (`0x10027826`–`0x10027933`). The engine
  fires straight at the traced point and asks the channels by a nudge
  ([34-progression](docs/34-progression.md#the-medusas--read-and-measured)).
- [ ] [M19] Whether a round's node a blast knocked off stays drawn on the round once its node 0 has
  gone off. Left 2026-12-18, when the blast on a round's other nodes closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): a round's tick never
  flies the node, and its pose is left to the round's (`AniMesh.dll:0x1000a2c0`), so it is never
  hidden, *derived*; the engine hides a blown round whole
  ([26-damage](docs/26-damage.md#what-a-blast-reaches--read)).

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
  it. The install gives no version evidence either, all 79 files in its `UNITS\UNITS\AI\`
  carrying one date, the copy's (2026-12-18). The engine draws as read, from this install's files
  ([15-behaviour](docs/15-behaviour.md#enm1s-builds-against-the-read--read-measured-and-not-explained)).
- [ ] **What held C04 M02's capturer *landing* 66 m from the generator for about ten minutes.** *Seen
  2026-12-13 on the engine*, narrowed 2026-12-18
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#ai-scripts-packages-and-economy)): nothing in the
  read times out a walk in that does not arrive (`Behavior.dll:0x10030362`, `0x1003098b`), so a
  capturer whose way onto the pod is stood in stays landing. The stall the round reproduced, with
  the hero on generator 14's pod, is gone since the base radius was read the same day: the hero
  there stands inside clan 2's base defence, and the clan sends its free bot at him and no
  capturer. What stood in the flyer's way 66 m out, at the contour's corner where a flyer lands, has
  not been seen again ([31-packages](docs/31-packages.md#each-tick-slot-7-0x10030300--read)).
- [ ] What else a SuperAI made anew at a load starts from: its list, its base radius and its range.
  Left 2026-12-18, when function 11's counts closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#ai-scripts-packages-and-economy)); the engine
  carries the three across a save
  ([15-behaviour](docs/15-behaviour.md#after-a-load-the-counts-start-again-from-what-stands--read)).
- [ ] [M6] **Function 40, where a clan's next mine goes**, which the engine still answers 0. Left
  2026-12-18, when functions 58 and 18 closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#ai-scripts-packages-and-economy)): its first pass is
  read, the nearest lode no mine claims, answering `ERROR` with its x and y, the enemy's strength
  within 350 and the place stamped into function 18's ring (`ai.dll:0x1000d120`–`0x1000d269`),
  which `PBM_MINE_NEEDED_Start` reads as *build a mine there*; what its second pass scores, over the
  places another clan's mine holds (`0x1000d2a0`–`0x1000d2db`), is not followed
  ([15-behaviour](docs/15-behaviour.md#the-place-list--read)).

## Mission progression

[34-progression](docs/34-progression.md#not-established)

- [ ] [M10] What a mouse button does while a briefing plays, state 5. Left 2026-12-18 when the keys
  closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-progression)): its two handlers
  (`iron3d.dll:0x100714d0`, `0x100716b0`) ask the `CState` mode and the cursor, not the state word, and
  were not read further. In the engine none acts ([21-briefing](docs/21-briefing.md#not-established)).
- [ ] Whether the resource manager's match of a name ignores case. Left 2026-12-18 when the order it
  looks a sound's name up in closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-progression)):
  the two lookups (`services.dll:0x1000a541`, `0x1000ec70`) were not read for it
  ([20-resources](docs/20-resources.md#what-this-does-not-say)).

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

- [ ] **The second raid's warning in Part 6.5: whether unit 14 was dead or only held.** *Narrowed
  2026-12-18* by the twenty-fifth round: it was due and not said. Part 6.5 says I01 at 13:19, saves at
  13:36 and loads at 13:39; the second timer passes 72 takts later, at 7.3 to 7.65 s a takt between
  22:08 and 22:33, and the message box, read every second, is empty from 20:52 to 23:21, the bunker
  standing. The second raid tests each of its three orders `== 1`, and function 15 answers 5 where no
  object answers the id (`ai.dll:0x10008376`), so it says nothing for a unit 14 that is gone, or that
  lives and is refused for want of its leave to be ordered; the first raid tests `!= 0` and warns for a
  raider already lost, as the engine now pins. Unit 14's post, (896.9, 128.5), is 320 m from Enemy 2's
  Large Factory, the player's on the satellite map at 21:50 and not at 19:55: inside the 500 m within
  which an idle unit takes up a hostile. No frame names an LWW-3
  ([34-progression](docs/34-progression.md#the-convoys-two-raids--read-and-measured)).
- [ ] **The sparkles about a gun and what it hits: an engine frame of `splash5`'s stars beside 48:05.**
  *Narrowed 2026-12-18*: `DUST.0`'s six star cells are soft four-point starbursts, 32 texels square, as
  the recording's stars are, and each of the six bullet hits draws them as one sprite facing the eye,
  `splash5` cycling the six cells 50 ms apiece over the first 0.2 or 0.3 of its effect. The streaks
  openparkan draws about the hero's own shots on the ground near it are not they: `exp_Hst_bul` and
  `exp_Hst_las` throw 30 `splash6` sparks each, `EFFECT4.0` cells 14 to 19 lying along their flight. No
  frame of the engine's stars was set beside the recording's
  ([10-sky](docs/10-sky.md#snow--read-and-seen)).
- [ ] **The effect light on the ground.** The recording's orange pool about a warbot as it is hit
  (11:14) was not rendered from the same place in the engine; the 100 to 200 m reach of a large
  blast's light is by the read, not by a frame ([11-effects](docs/11-effects.md)).
  *Not advanced 2026-12-18*: the recording's 11:12–11:16 was looked at, and no engine frame
  rendered from the same place.

## Not looked at at all

- [ ] The network protocol.
