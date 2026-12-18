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
