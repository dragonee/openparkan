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
  *Not advanced 2026-12-18* by the twenty-sixth round: training mission 1 at 218.6–220.3 s shows
  the patch a dark grey, glossy panel with a white streak on the upper torso beside the launcher's
  tube; the shield's two ways were listed again and neither chosen, the set-state slot 3
  (`Control.dll:0x10026570`) handing a state without a `0xf000` bit to `0x10021f30` and the power
  test being slot 6 (`0x10026510`) of the table at `0x1003ca20`; the headless `--outer` frames never
  left the cockpit, so the engine's camouflaged hero is still not set against the patch.
- [ ] **[M10] The lake's red under `REFLECTION`.** *Narrowed 2026-12-18* by the twenty-sixth round,
  computed for the recording's moment: the sky's clock at 150 s with the briefing counted, the
  cockpit opening at 99.3 s, its fog (173, 167, 215) against the recording's horizon of (174, 167,
  215) as the control. The main light is then (1.831, 1.695, 1.587), 41.8° off the vertical, over a
  floor of 0.157, and `WATER_M`'s lit colour on the level sheet comes to (0.530, 1, 1), all ten
  `WATER*` sharing its mean; so the read gives Mission 01's lake (123–134, 228–255, 255) against the
  recording's (157, 242, 252) and (156, 248, 253). Green and blue agree. Red falls short, the read
  keeping about 0.7 of the sky's where the recording keeps about 0.9; what makes the difference is
  not established. The engine draws this install's `REFLECTION_SHIFTED`, and no switch draws the
  other mode ([03-terrain](docs/03-terrain.md#not-established)).
- [ ] [M10] Whether a lamp whose reflection falls on the water goes unlit in the scene. Left
  2026-12-18, when what the mirror's in-view answer does to the scene's draw was read
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): the answer stands for the rest
  of the manager's tick, and the mirror answers for the instances in its own frustum, so under the
  install's `REFLECTION_SHIFTED` a `0x400` beacon the mirrored eye cannot see is lost from the scene
  as well (*derived*). No recording was set against it, and the engine still asks from the scene's
  eye ([03-terrain](docs/03-terrain.md#a-sprite-that-goes-without-the-depth-test--read-and-measured)).
- [ ] What turns the prologue's nebula. *Narrowed 2026-12-18* by the twenty-sixth round: the
  difference in C01 M01's briefing at 73.5 s (the recording's (135, 49, 139) against the engine's
  (99, 8, 59)) is where the nebula sits, not its colour. The sky there is `NEBULA_1.0` alone, `TOK51`
  at alpha 0 and the gradient clear looking south. Sampled at the (u, v) a throwaway build wrote for
  each pixel, the engine's frame stands 4.1–6.0 levels from `NEBULA_1` (*the control*) and the
  recording 32.6–45.0; the recording fits the nebula turned 19–23° round the cap's axis and drawn in
  to 0.85–0.90 of its radius, at 11.6–15.0 levels (16° and 0.9 at 35 s), the other three nebulae no
  closer than 17.1, the hills' skyline agreeing within 1–2 px. The cap, its UVs, indices, parameters
  and matrix are read as the engine builds them; what turns the game's nebula is not read
  ([10-sky](docs/10-sky.md#not-resolved)).
- [ ] Whether the engine's cockpit carries the briefing's seconds on the sky's clock. Raised
  2026-12-18 by the twenty-sixth round, not checked: the recordings put the sky's clock at the
  mission's load, the briefing counted, training mission 1's cockpit opening at the clock's 99 s,
  where `--skip-briefing --ticks N` gives the engine's sky N ÷ 60 s
  ([03-terrain](docs/03-terrain.md#not-established)).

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
  *Not advanced 2026-12-18*; the next read for a merged part's list: wears are loaded by
  `World3D.dll`'s material manager, slot 6 (`0x10003b10`, its table at `0x100209e4`).
- [ ] [M4] *Seen*'s remainders, left 2026-10-31 when its read closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#effects-and-sound)): the engine tests an owner's agent sphere against the camera's
  planes and not its cell's box, and an object in no walked cell, which the game does not draw at
  all, keeps its non-`0x800` effects here. The camera's own unit's sprites stay filed with the
  world's where the game puts them in layer 7, under the cockpit ([M3], waiting on the cockpit's own
  pass). *Narrowed 2026-12-18*: walking the cells as the game does needs the camera's five points,
  which the landscape takes through the camera's slot 19 (`Terrain.dll:0x1001b9ac`); in
  `CBufferingCamera`'s table (`0x1009c3b0`) that is `0x10082180`, which names itself
  `CBufferingCamera::GetFrustum()` (*derived* from the slot and the name), and its 1721 bytes are not
  read, so how far off the far corners stand is not known
  ([11-effects](docs/11-effects.md#which-draw-reaches-a-units-own-manager--read-and-measured)).
- [ ] [M14] Whether the hero's breath stays silent, which is the player's to say. Left 2026-12-18,
  when what silences it was read to be nothing
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#effects-and-sound)): the game loops it 3 m under the
  mouth, 3.2 m from the eye, at a third of whole (−10 dB), and the engine now places it so, but keeps
  it silent on the player's account alone, an account made while the engine played it whole 0.6 m
  from the eye. No recording can tell, effects reaching Mission 01's recording 6.6 dB under its
  voices ([11-effects](docs/11-effects.md#how-a-sound-is-heard--read-and-measured)).
- [ ] **Why the engine's volcano glow is half as wide as the recording's.** *Narrowed 2026-12-18* by
  the twenty-sixth round, measured alike in both, 390 frames at 60 a second, the yellow (red over 200,
  green over 120) between its 3rd and 97th percentiles: Part 5 at 4:19.0–4:25.5 has the glow 33–49
  px, 7.7–9.5 m, a median of **8.7 m**, its brightness wobbling by 0.092; C03 M01 294 m from the
  crater has it 3.9, 5.9 and **4.6 m** at 8, 70 and 280 s, the last the matched hour (08:00, fog to
  700 m), wobbling by 0.19, 0.30 and **0.12**. So half as wide and 1.3 times as unsteady, not three
  times; and the first note's "almost nothing at 12.5 Hz" does not hold, the recording carrying a
  line at 12.46 Hz with 38 % of its width's power and 9 % of its brightness's. A candidate, *seen* in
  the engine's frames and not read in the game's: both effects hang 1.11 m under `s_tree_33`'s
  place, at 158.50, under the landscape's peak of 158.80, so the depth test takes every glow
  sprite's lower half, where the recording's glow stands whole on the peak
  ([11-effects](docs/11-effects.md#who-hands-a-manager-its-time--read-and-seen)).

## Motion, ground and controls

[24-motion](docs/24-motion.md#not-established), [13-control](docs/13-control.md#not-established),
[14-controls](docs/14-controls.md), [28-chassis](docs/28-chassis.md#not-established)

- [ ] [M8] The local path's own way about a contour: the goal's areal, the contour's walk and the
  sub-areals' shapes and centres. *Narrowed again 2026-12-18* by the twenty-sixth round: a waypoint
  and an exit's approach carry the step's **first** areal, the one the walk is in on its way to them.
  The global path's loop hands the node before on at its end, its type word and id
  (`Behavior.dll:0x10038ae7`–`0x10038af9`); a waypoint keeps that id for a type of 1, 2, 4, 5, 8, 9
  or 10, else −1 (`0x100369fd`–`0x10036a2f`), into its `+0xc` (`0x100371c4`), and an exit step does
  the same (`0x100381fe`–`0x1003822c`), the word its approach is queued with (`0x100384f1`). The
  engine's places carry the areal now, and a walker passes over one within 3 m when the areal map
  finds the last leg's end in it, a flyer over any. **Left**: the goal is the caller's own record
  (`0x10038d1a`) and its areal is not read, so the engine still passes over a walk's last place
  regardless; the engine walks an areal's triangles where the game runs the contour; and which
  vertices the sub-areal tracer (`0x1000fe00`, `GenerateSubAreal()`) keeps is not read
  ([24-motion](docs/24-motion.md#the-local-path--read)).
- [ ] [M4] Whether a block copy inside `Control.dll` sets the countdown that runs the player's own
  unit's life update and power tick every tick. *Narrowed 2026-12-18* by the twenty-sixth round: of
  the two-word calls through `+0x20`, 80 by a count of the pushes since the last call, jump or
  return (the twenty-fifth round's 86 were counted otherwise), every one was followed to its
  receiver, and the only `IControl`s among them are the two renders'; the other five passing 0 are
  the flat-colour draw's camera, the wingman selector's two on the manual controller (interface
  `0x19`) and two in `services.dll`, and the 26 passing a register and the six passing a constant
  each reach a camera, a SuperAI, a point list, a distributor, an `ILifeSystem`, the mission's data,
  a file, a sound or the like. Each of the 21 stores to `+0xd4` outside `Control.dll` is to its own
  module's object. **Left**: the 204 block copies inside `Control.dll`. The engine runs the countdown
  from the renders alone, as read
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
  *Narrowed 2026-12-18*, the Part 4 lead followed frame by frame (21:45.8–21:47.6): the red rises
  from the foot of the view, reaches its rows by 21:46.6–21:46.9 and holds them until 21:47.5, when
  the view leaves the cockpit, its top at rest about 7° under the line of sight, where the canopy at
  either end of its channel as read could not stand. What is red, and the question, stay open.
- [ ] **What holds Mission 03's transport 26 m short of the storage's exit, and the round's other
  1.4 to 1.5 s.** *Narrowed 2026-12-18* by the twenty-sixth round: the map read again ten frames a
  second puts the third crossing's stand at (699.5, 319.5) from 387.6 to 389.6 s, about 26 m short of
  the exit (the first reading had 1.9 s, 20 m and 387.3–389.2 s), and nothing on the map within 50 m
  of it while it stands, the nearest mark 56 m south and itself standing. Over twelve draws of the
  engine's search, 24 walks to the storage, none comes to rest between 4 and 40 m of the exit, so the
  stand is neither a unit in the way nor a corner of a drawn way. Its cause, and the rest of the 3.4 s
  (91.0 s place to place against the engine's 87.6), are not placed
  ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)).

## Turrets, weapons and camera

[29-weapons](docs/29-weapons.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[28-chassis](docs/28-chassis.md#not-established), [25-sensors](docs/25-sensors.md#not-established)

- [ ] [M8] **Why the engine's raider comes round under its turret late.** *Narrowed 2026-12-18* by
  the twenty-sixth round, *seen*: the game's raider does top the rise swinging across its aim, and
  has come round before its first pair leaves. On the bunker's target panel in Part 6, 822.5–825.6 s
  at ten frames a second, its turret faces the panel throughout and its hull stands 40–60° across it
  until 823.9 s, swinging round by 824.3 s; on the 4K frames at 824.3, 824.5 and 824.7 s its front
  wheels' middle stands 16, 8 and −8 px off the turret against a half-spread of about 90, on
  `R_M_03`'s wheels 6°, 3° and 3°, so the pair leaves at 824.5 s within about 10° of its aim, the
  range falling 412 to 384 m in 824–826 s. The engine's raider is still 43° off at its launch: its
  swing is late, not wrong, and what makes it late, where it tops the rise or how fast its hull
  turns, is its path's and its drive's. A turret taken in the middle of a trace swinging its hull,
  *derived*, no recording shows, and no second raid was found
  ([29-weapons](docs/29-weapons.md#not-established),
  [30-turrets](docs/30-turrets.md#a-turret-handed-to-the-player-looks-ahead--read-and-seen)).
- [ ] **Whether a burnt-out generator shuts its teleport for good**, *derived*. Left 2026-12-18 when
  the valley Light Tower's half of *whether a building's damage reads as the player remembers it*
  closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)); no recording was
  searched for it ([27-ownership](docs/27-ownership.md#teleport-in-0x8000--read)).
- [ ] **Which round killed the hero in C02 M04's valley Light Tower**, a rocket or a laser through
  the door. *Narrowed a third time 2026-12-18*
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): no building's gun did.
  The valley tower's own two flamers (`bf_f_01`, 790 in a 6 m blast to 250 m), the only blast in
  reach wider than 3.5 m, hang under its turret's socket, lost at 1290.75 s, and each child of a
  destroyed node is handed a hit of minus its life (`Control.dll:0x100111df`–`0x100111ed`), a
  building's part never knocked off (`0x100102a0`), so both were dead 22.75 s before; the plateau
  tower's cannons stand 1,018 m off against a reach of 500, and the Small Bunker's flamers 539 m off
  against 250. One hit is enough at any life: `hero24` has 17 vital nodes (9 of `R_H_02`'s 10, 8 of
  `o_tur_ha_02`'s 36) of 200 to 380 of its about 7,350, and ending one kills the hero with its arcs
  near 95 % and its figure never drawn hurt, as the panel shows. At 20 frames a second over
  1312.0–1313.6 s nothing crosses the pod room before the white rises from the foot of the view at
  1313.1 s ([26-damage](docs/26-damage.md#what-a-blast-reaches--read)).
- [ ] [M14] What turns an animal's body to its target while it fights. Left 2026-12-18, when how its
  gun aims was read and put in the engine
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): the engine's animals
  face 99 to 121° away from the hero while they attack it, so the three with no sight still fire
  straight at the traced point, and what brings the body round is not read
  ([34-progression](docs/34-progression.md#the-medusas--read-and-measured)).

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
  *Not advanced again* by the twenty-sixth round: Part 6's 11:12–11:16 is a fight seen from a moving
  flyer's cockpit, and the struck warbot's round and place were not made out.

## Not looked at at all

- [ ] The network protocol.
