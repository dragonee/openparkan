# History

## Closed on this page

- **Q:** What the display object's two scale queries return.

  **A:** Answered: the mode's
  width ÷ 640 and height ÷ 480
  ([How the radar draws](evidence/cockpit.md#how-the-radar-draws)).

- **Q:** The game's `+0x20` list.

  **A:** Answered: it is the interface's `CState`, a
  stack of modes: 0 on foot, 1 in a bot, 3 an HQ, 4–6 a building's screen, 7
  the game menu ([39-boarding](../39-boarding/evidence.md#the-game-view-keeps-a-stack-of-modes)).
  The names at `0x1005a5cc`, once read as its modes, belong to a separate
  global.

- **Q:** How a non-hero unit's gun gets its name (`0x1008a470`, `0x1008a4b0`).

  **A:** **Read**: the short code the player clan's research tree gives the part the
  gun's device belongs to, found by the part's name, or *NONAME*
  ([The weapons list](evidence/cockpit.md#the-weapons-list)).

- **Q:** Whether `getTimer` runs on real time or on a clock. Its slots read the clock
  object at `+4` when one is set (slot 0 sets it), else `timeGetTime`.

  **A:** **Read**
  2026-12-13: on a clock, the game's. `iron3d.dll` is the one module that imports
  it. As the game object is made it clears the clock and hands the timer
  `World3D.dll`'s `GetQueue` (`0x1005cc00`–`0x1005cc1d`), whose slot 14 is the
  game's time less what was spent paused
  ([11-effects](../11-effects/evidence/running.md#who-hands-a-manager-its-time)).
  Of its 218 calls there 214 go on to ask the time, slot 2 or 3; two clear the
  clock, this one and the start-up's (`0x100079d2`); and one, `0x1004ec98`, keeps
  the timer in a local and was not followed. So the guided lock's beeps,
  *Explode!*'s 0.6 s and the briefing all pause with the game.

- **Q:** The widget at the HUD's `+0x10` (`0x1003ed60`, id 5).

  **A:** Answered: the
  indicators ([below](evidence/cockpit.md#the-indicators)).

- **Q:** What the camera's property 0 holds, so what the reticle's dot shows.

  **A:** **Read**, and *seen*: the camera object's placement in its unit, which the
  camera component writes every tick (`Control.dll:0x10023879`,
  `Terrain.dll:0x1008aeae`); the dot stands at 24 from the middle toward the
  way the camera looks in the unit's frame, above it looking straight ahead, and
  goes round as the hull turns under the turret. Part 1's recording never shows
  it in the middle ([The reticle](evidence/cockpit.md#the-reticle)).

- **Q:** Slot 30's stage sets 1 and 7.

  **A:** **Read**, and *measured*: state blocks the
  device records from `Ngi32.dll`'s table at `0x10036a30`. Set 1 is the
  texture times the vertex colour with the texture's alpha, set 7 the same with
  the vertex colour's alpha; both sample linearly on any card that can. Every
  HUD sprite takes set 1 but the satellite map's minimap, set 7, whose 53 pages
  are opaque; the font takes set 8, point-sampled
  ([The stage sets](evidence/cockpit.md#the-stage-sets-and-how-a-page-is-sampled)).

- **Q:** Why the target dummies are not on the radar. The list holds radar contacts
  only. So they are presumably never detected (*guess*: a dummy gives off no
  signature).

  **A:** **Measured** against that: `l_targ` and `M_targ` weigh 8,025 and 74,538 kg,
  seen by mass alone to 0.9988 and 0.9999 of a radar part's range
  ([25-sensors](../25-sensors/evidence.md#who-the-rule-hides)).

  **Q:** What keeps them off is
  not established.

  **A:** **Nothing keeps them off** (*seen*): at 128 s every dummy stood
  beyond the hero's 300 m, and the first comes on at 136.1 s, 286 m off, magenta at the
  disc's rim, with the target panel on it
  ([The radar](evidence/cockpit.md#the-radar)). They are units, world class 4, which the list
  asks its radar for ([25-sensors](../25-sensors/evidence.md#a-scan-is-a-sphere-a-falloff-and-three-tests)).

- **Q:** How the camera draws a mesh in mode 2 with the colour slot 30 hands it: a
  flat or a lit tint, and why the recording's green is brighter than
  (0, 128, 0).

  **A:** **Read**: the colour is the batch's self-light, its texture
  none, and the shade lights it with the unit's own two lights and holds it up
  to the scene colour; the dummy's 162 is its node's 127 and 0.136 of light
  ([What mode 2 does with the colour](evidence/target-panel.md#what-mode-2-does-with-the-colour)).

- **Q:** What makes a unit of more than one part twice as bright as the one pair of
  lights the read finds: the hero's figure is 2.06, 1.98 and 2.03 times as far
  over its floor, and the one-part dummy is as read.

  **A:** **Read**, and
  **measured**: a second attach, not a second part. The mesh makes its eight
  lights every time message 4 reaches it with the game clock
  (`AniMesh.dll:0x10006ff1`), and `CreateObject` and `AddObjectToGame` each
  send it once (`World3D.dll:0x10007e6e`, `0x100080a9`), so every unit a scheme
  builds holds two pairs, whatever its parts. The premise fell with it: the
  one-part dummy has two pairs too. Its aim face under two is the recording's
  162, and the earlier match was its back face under one, 162 by coincidence
  ([The two lights, made twice](evidence/target-panel.md#what-mode-2-does-with-the-colour)).

- **Q:** That the sky's light manager's owner answers kind 7, which is what gather
  flag 2 passes over: the test is read (`Terrain.dll:0x1004764b`), the
  atmosphere's kind is not.

  **A:** **Read**: `CAtmosphere`'s slot 11 is `return 7`
  (`Terrain.dll:0x1006faa0`), it makes the light manager it owns
  (`0x1006f062`), and the sun's two lights are made on that manager
  (`0x1007cf12`), in
  [The sky is the one object of kind 7](evidence/target-panel.md#the-sky-is-the-one-object-of-kind-7).

- **Q:** What the shade's phase `+0x1928` sets on the device (2 where the device
  answers for it, `Terrain.dll:0x1004115b`).

  **A:** **Read** 2026-12-18: `Ngi32.dll`'s phase 2,
  one stage or two, multiplies the texture by the vertex colour in colour and in alpha
  (`0x10034cb0`, `0x10034b30`); the phase 1 a device without it falls back to takes the
  texture's alpha alone (`0x100348d0`), all three with the alpha test on
  ([What mode 2 does with the colour](evidence/target-panel.md#what-mode-2-does-with-the-colour)).

- **Q:** The panel camera's three figures (300, 0.5, 1.2) as far, near and field; and
  what `GetShade()` slot 12's `+4` and `+8` are.

  **A:** **read** 2026-12-13: the first
  pass's near and far planes, 0.5 and 700, which the pass draws with in place of the
  camera's own ([The unit in the middle](evidence/target-panel.md#the-unit-in-the-middle)).

- **Q:** The driven unit record's `+0x10` and `+0x14` in the frame's scale.

  **A:** **read**, and
  **seen**, 2026-12-13: its widest field of view over the one its zoom has reached, 1
  unzoomed ([The frame around the target](evidence/target-panel.md#the-frame-around-the-target-in-the-world)).

- **Q:** What interface `0x20`'s sphere is, beside interface `0x18`'s bounding sphere.

  **A:** **read** 2026-12-13: the node sphere, the exterior nodes' own spheres joined
  ([The unit in the middle](evidence/target-panel.md#the-unit-in-the-middle)).

- **Q:** Which caller hands the name its class word

  **A:** **read**: the unit record's
  bind, which calls the name, the record's slot 1, with the word `0x10076490`
  gives by Type (`0x10074e88`, `0x10074f2b`).

  **Q:** Which robots are *Tiny
  Tower*s

  **A:** **read** and **measured**: those whose device manager's id 2, the
  batteries' capacity, answers a negative capacity; 17 of the 374 robot designs,
  all on the Small Tower chassis `R_B_06` and its battery of −1, and 28 of the
  267 placed robots. The name raises its clan's count for every unit, the hero's
  and a *Tiny Tower*'s too
  ([Name and status](evidence/target-panel.md#name-and-status)).

  **Q:** Still open: who writes
  the panel level at `AniMesh.dll:0x100225e8`.

  **A:** **Read**: the mesh's own
  setup, 1 while `RobotBestLOD` is not 0 and 2 otherwise (`0x100071fe`,
  [The unit in the middle](evidence/target-panel.md#the-unit-in-the-middle)).

- **Q:** The routine that names a building (strings 6031–6098).

  **A:** **Read**:
  `0x100338d0`, from the building record's slot 1, by the behaviour's Type and
  its size class `0x201`; all 167 placed buildings get a string
  ([Name and status](evidence/target-panel.md#name-and-status)).

- **Q:** The component value `0x400` in the *"Dangerous!"* test.

  **A:** **Read**: the
  life left in the device's node over its maximum, `IDeviceManager` slot 6's
  case `0x1002bc3c`
  ([Name and status](evidence/target-panel.md#name-and-status)).

- **Q:** The other six bits of draw flags `0x7f0`.

  **A:** **Read**: no effects, no
  shadow, no attached objects, no level pick, and the light gather's flag 2;
  `0x100` is tested by nothing in the mesh's draw
  ([What mode 2 does with the colour](evidence/target-panel.md#what-mode-2-does-with-the-colour)).

- **Q:** **What turns a unit's own two lights down by the floor it stands on.**

  **A:** Raised
  2026-12-13 from "training mission 4" (*measured*, not read). The hero's own figure loses its lights in
  the Teleport's pod room: from 409 to 411 s it is one flat colour, (103, 128, 71) with
  a spread of 3 to 5 a channel, its node green held up to the scene colour and nothing added, where
  at 400–407 s it is (134, 219, 123) with a spread of 29 to 34, and the clock's scene colour is
  the same across the room's 3 s. From 412 s, outside, it is lit again but dimmer, (108, 188,
  88). Each step fits the diffuse colour of the material of the floor underfoot times the
  open ground's light: the pod room's `B_COMP_4G` is black, the arch's `B_MTP_02L` 0.71,
  the landscape's white. The target's figure beside it does not change. No route from the
  floor's material to the mesh's two lights is known: `IAnimation` slot 28, which colours
  them, has one caller, the set-up. *Narrowed* 2026-12-15: the step on the stair is × 0.83,
  0.48, 0.61, a colour and not a length. The shade takes none from the unit: the item's
  material is the batch's own, a light's record is copied with its colour as it stands, and
  only its direction is turned. The mesh's handles to the two lights are read by slot 28 alone.
  What is left is a writer that reaches the two records through their manager by index.
  **Read** 2026-12-15, as far as the files go: **no writer does**. Every store into a light
  record is one of `CLightManager`'s own slots, and the unit's pair is written at its set-up
  alone. `AniMesh.dll`'s 13 calls on the unit's manager and the mesh's whole handle array
  were swept. `Effect.dll` and `iron3d.dll` reach only lights they made. The gather's choice
  takes no floor, and the room flag `0x200` is read by the weather alone. The figure's light
  is the same on every floor by everything read up to the device's stage, and openparkan
  draws it so
  ([10-sky](../10-sky/evidence/colour-and-fog.md#the-scene-colour-is-a-floor-under-every-lit-vertex)).

- **Q:** What `CState` mode 7 is.

  **A:** The game menu ([39-boarding](../39-boarding/evidence.md#the-game-view-keeps-a-stack-of-modes)).

- **Q:** Where a command's key stands beside it on the *Controls* page: a pair is drawn
  by the page's own routine, not followed. openparkan has it at x 330.

  **A:** **read**
  2026-12-18: 250 right of the command, at x 265, and both a line and a pixel down the
  pair's step (`0x1006c250`); not a right-aligned column
  ([The *Controls* page](evidence/screens.md#the-help-screen)).

- **Q:** What the list under *FREQUENTLY USED KEYS* holds, a set of its own
  (`0x10068a7f`); openparkan has the line about saving alone.

  **A:** **read** 2026-12-18:
  three pairs, help (749), the game menu (748) and the objectives (731), each with its key
  in `addition.man`, then the line about saving in a grey of its own
  ([The *Controls* page](evidence/screens.md#the-help-screen)).

- **Q:** The maps' contact list against a frame.

  **A:** **seen** 2026-12-13, on both variants:
  the helicopter's and the hero's 250 m, a bunker's 500 m and the radar's hold past the
  range ([The panel in the cockpit](evidence/screens.md#what-the-map-marks)). What is
  left is the 4% rim of a shielded unit, which a frame parts from the hold only with both
  standing still.

- **Q:** A selected unit's route against a frame: drawn as read, and not seen.

  **A:** **seen**
  2026-12-15, in Part 9 of the Let's Play. Four selected warbots sent to a place each have a
  line to a 3 × 3 square. The squares read (200, 198, 101) against the read's (200, 200,
  100). The lines' red and blue read the read's 100 and their green 151 to 178, *inferred*
  to be a one-pixel line's loss to the video. Of 2483 frames with a map open across every recording, the
  routes are in seven of Part 9's. openparkan draws it as read
  ([The panel in the cockpit](evidence/screens.md#what-the-map-marks)).

- What the level's `+0x700` list holds.

  **Q:** The player clan record's `+0x54`
  list

  **A:** **read**: the ids on its units' contact lists this frame
  ([The panel in the cockpit](evidence/screens.md#what-the-map-marks)). The
  `+0x700` list itself is the mineral lodes, *read* 2026-12-18
  ([17-saves](../17-saves/evidence.md#the-mineral-lodes)).

- **Q:** That `+0xd8` and `+0xdc` are the unit's heading (*guess*, from the line's
  use).

  **A:** **read**: the x and y of its world matrix's second column, its
  forward axis, copied by the record's bind and each takt
  (`0x10074e27`, `0x10075761`–`0x1007576d`,
  [The marks](evidence/screens.md#what-the-map-marks)).

- **Q:** The commander's variant (`0x10073830`): its title bar at (374, 43), its exit
  icon and the selected unit's line at y 330, beyond their places.

  **A:** **read**: an `ending_text`, a 226-wide box with 5074 in `#37ff37`, a mirrored
  end and the exit button in its `normal` variant, whose rectangle (605, 43)–(640,
  63) is the `+0x230` the column's click closes the map on. The line at y 330
  names what the cursor points at on the map, not the selection
  ([The commander's variant](evidence/screens.md#the-commanders-variant)).

- **Q:** The clan sprite table the line under the commander's map draws from (the
  game's `+0x2c` → `+0x20`), and the relations `0x10039440` and `0x10039460`
  answer.

  **A:** **read**: the table is the screens object's eight clans' signs,
  indexed by the clan record's `+0x14`, the unit markers' emblem; the two
  helpers answer whether the player's clan's SuperAI holds word 0 or word 1
  towards the object's clan, so the sign is red for a hostile clan, grey for a
  neutral one and light blue for the player's own or an ally. *Seen* at 421 s of
  *The Field Base*: a red sign and two pale red icons before *"SFW-2 Warrior
  [patrolling]"* ([The commander's variant](evidence/screens.md#the-commanders-variant)).

## Closed from the queue

### Sky and rendering

- **Q:** Which light manager the gather passes over under bit 1 of the draw's mode: one whose
  registered object answers class 7 (`Terrain.dll:0x10047633`–`0x10047653`). What answers
  class 7 is not read.

  **A:** closed 2026-10-10, out of the view lights' line and outside the
  batch: **the sky's.** `CAtmosphere`'s slot 11 is `return 7` (`Terrain.dll:0x1006faa0`, the
  twelfth entry of the vtable at `0x1009bab0`, re-read by the coordinator), the atmosphere
  makes the light manager it owns (`0x1006f057`–`0x1006f062`) and the sun makes its two lights
  on it (`0x1007c7fc`, `0x1007cf12`). The only other `return 7` in a vtable is slot 0 of a
  `Behavior.dll` table. So an agent attached under a node whose record carries bit 0 at `+0xc`,
  and a draw carrying `0x400`, take no sunlight, and the placement ghost's want of shading,
  *inferred* from the recordings on 2026-10-01, is read. Which nodes carry the bit is queued
  ([35-hud](evidence/target-panel.md#the-sky-is-the-one-object-of-kind-7),
  [11-effects](../11-effects/README.md#what-isnt-known)).

- **Q:** [M9] The stage sets 1 and 7 a 2D sprite may pick (slot 30), and how the 2D layer samples its
  pages

  **A:** closed 2026-12-17, read and measured, and the engine was wrong. Slot 30
  (`Ngi32.dll:0x10008750`) applies a state block per set, recorded as the device is made from 20
  candidate records at `0x10036a30` and nine filter triples at `0x10036da0`: set 1 is texture × diffuse
  with the texture's alpha, set 7 the same with the vertex colour's alpha, both sampling linearly on
  any card that filters — `MAXANISOTROPY` is never set, so the anisotropic option samples as linear
  does — and set 8, the font's, point-wise; no set touches the address mode. Of the 221 calls to the
  2D sprite draws, 220 pass set 1 and one, the satellite map's minimap (`0x1007494e`), set 7: all 53
  minimap pages are opaque and all 15 in `ui.lib` carry alpha, so set 7 is what lets the minimap's
  alpha slider work. The engine sampled nearest; it now samples linearly, held to the sprite's own cell
  on the page as the game's half-texel start (`0x1008f830`) holds it, and all 100 interface pages
  have one level, so no mip stand-in is left. The alpha was already the game's, every textured engine
  sprite but the minimap passing a vertex alpha of 1 (`b43a8c0`;
  [35-hud](evidence/cockpit.md#the-stage-sets-and-how-a-page-is-sampled)).

### Turrets, weapons and camera

- **Q:** What lights a unit of more than one part in a panel's view: a mesh makes two
  directional lights at its set-up, the one-part dummy matches that, and the hero, a chassis
  and a turret, is lit twice as strongly. What makes the second pair was not found.

  **A:** closed
  2026-10-10: **a second attach, not a second part — and the premise was wrong: the dummy has
  both pairs too.** The mesh makes its eight lights, two of them flagged `0x84000000` and on,
  whenever message 4 arrives with an argument that is not 0 (`AniMesh.dll:0x10006ff1`–
  `0x1000723b`); it keeps no mark of having done so, and the manager's slot 12 hands out a
  fresh record each time (`Terrain.dll:0x100806b0`). The argument is the game clock
  (`World3D.dll:0x10032a38`), and an object is attached with it twice: by `CreateObject`
  (`0x10007e65`–`0x10007e6e`) and again by `AddObjectToGame` (`0x1000809f`–`0x100080a9`, both
  re-read), which both scheme builders call one after the other (`ArealMap.dll:0x1001556a`,
  `0x10015dd0`; `Behavior.dll:0x1001d71a`, `0x1001df80`). So **every placed or built unit and
  building holds two pairs, whatever its parts**, and the gather for a panel's view walks one
  manager, the drawn object's own, once for the whole draw (`Terrain.dll:0x100472e2`–
  `0x1004759b`, `AniMesh.dll:0x10014dd0`).
  - **Why the dummy looked like one pair.** It is a flat board whose aim face (`R_AIM`,
    diffuse green 198) looks along +y, and all three `l_targ.dat` face the hero's start (dot
    0.999, 0.979 and 1.0). Only the counter lights reach that face: 145 under one pair, 162
    under two, and the recording's board is a flat (40, 162, 41) at 143 s. The earlier match
    was the back face (`R_RL_06`, 140) under one main light, 162 as well by coincidence.
  - **The engine was wrong for a unit of one part**, giving it one pair; every shown object
    takes two now, and the stand-in and its row are gone. The sky's kind, which this line also
    asked, is read with it (*Sky and rendering*); the shade's phase `+0x1928` is queued
    ([35-hud](evidence/target-panel.md#what-mode-2-does-with-the-colour)).

- **Q:** [M5] How the HUD draws the aim point, the guns and the player's target; and what plays `TARGET_READY` and `TARGET_ZOOM`.

  **A:** closed 2026-10-31: **already in the engine.** The reticle, the weapons list and the target panel are `cockpit/radar.rs::reticle` and its neighbours from `0b35ccd` ([35-hud](evidence/cockpit.md#the-reticle), [25-sensors](../25-sensors/README.md#what-isnt-known)), and the guided lock's corners play both sounds from `2caf7ce` ([35-hud](evidence/cockpit.md#the-guided-lock)). The line had stood stale since 2026-09-15. What the reticle's dot is placed by is queued alone.

- **Q:** [M9] What the camera view's interface 6, property 0, holds, which places the reticle's
  dot.

  **A:** closed 2026-11-10, read and seen, **and the engine was wrong.** The view is the camera
  object the class-4 component makes as World3D kind 5, its parent the unit and no node
  (`Control.dll:0x10023910`); property 0 is `CGameObject::GetPlacement`'s placement in the parent,
  `+0x1c` with no parent node (`Terrain.dll:0x1008aeae`), which the component writes every tick
  (`Control.dll:0x10023879`, `0x10023896`). So `[+0]` and `[+0x10]` are the camera's look in the
  unit's own frame, and the dot stands at (320 − 24·`[+0]`, 240 − 24·`[+0x10]`)
  (`iron3d.dll:0x10042f27`, `0x10042f54`, `0x10043065`; 24.0 at `0x100e5e88`, re-read by the
  coordinator) — [35-hud](README.md) had `a` and `b` swapped. Looking down the unit's own axis
  the dot stands 24 above the middle, and it goes round as the hull turns under the turret. *Seen*
  in Part 1, a frame every 5 s from 400 to 1240 s: of 168 frames, 132 show the dot, every one 23.0
  to 25.1 game pixels from the middle — 82 straight above, 37 up-left and 6 up-right at 45°, 3 at
  90° and 4 on their way round — and none in the middle; the coordinator's own frame at 700 s has it
  about (−14, −19). The engine kept it in the middle and now places it by `Robot::look_in_frame`.
  Which strafe key sends it which way is queued ([35-hud](evidence/cockpit.md#the-reticle)).

- **Q:** Why the target dummies are not on the recording's radar

  **A:** closed 2026-12-05, and **the
  premise was wrong: they are on it.** At 128 s the hero stood more than 613 m from every dummy, past
  its 300 m radar, and the target panel was empty too; in "Line of Fire" (`9wNogdbFvec`) the first
  dummy shows at 136.1 s, 286 m off, a magenta square at the disc's rim, the panel naming it *SSW-1
  Warrior*. The engine weighed the dummies 1,000,000 kg as a stand-in; it weighs them as their
  chassis, 8,024.7 and 74,538.4 kg, and the hero's radar finds an `l_targ` to 299.6 m
  ([35-hud](README.md), [25-sensors](../25-sensors/evidence.md#who-the-rule-hides)).

- **Q:** The class of `iron3d.dll`'s sixth `AddNewObjectToGame` call (`0x100a2322`)

  **A:** , out of the view
  lights' line — closed 2026-12-05, not sent to an agent: **the landscape, class 1.** The motion
  branch's load order named it and the coordinator read it: the call pushes 1 for its second
  argument at `0x100a220f`, where the sky's pushes 7 (`0x100a24b2`) and the scenery's `0xa`
  (`0x100a4331`) ([35-hud](README.md)).

- **Q:** Which way the reticle's dot swings for each strafe key

  **A:** closed 2026-12-18, *derived*, every
  link of it read: **A sends the dot left of the middle and D right, W with A up-left and W with D
  up-right, and backing mirrors it, S with A up-right.** The dot stands where the camera looks in its
  own unit (320 − 24a), so its side hangs on no screen convention. A hands the turn +f·π/2 and D
  −f·π/2 (`World3D.dll:0x10020b60`, `0x10020b58`); the control takt hands the turret −(that angle) ÷
  its span (`Control.dll:0x10005ab8`, `0x10028990`); the yaw channel adds it before it inverts
  (`0x10021bd0`); and the frame fraction 0.75 faces the unit's +x on all 55 robot turrets
  (*measured*). Part 1's 37 frames up-left against 6 up-right cannot tell W+A from S+D, the
  recording showing no keys. The engine had it right, and its install test pins W+A at −45°
  ([35-hud](evidence/cockpit.md#the-reticle)).

- **Q:** What the view lights' line left: what the phase at the shade's `+0x1928` sets on the device,
  and the 3DNow! and SSE builds of `g_FastProc`'s `+0x1c`

  **A:** closed 2026-12-18, both **read**. The
  phase is 2 where `IsPhaseSupported(2)` answers yes (`Terrain.dll:0x1004115b`), else `+0x1924`'s 1.
  Phase 2 is `Ngi32.dll`'s records 2 and 3 (`0x10034cb0`, one stage; `0x10034b30`, two), which
  multiply the texture by the vertex colour in colour and in alpha; phase 1 (`0x100348d0`) keeps the
  texture's alpha alone; all three turn the alpha test on, `GREATEREQUAL`. In mode 2 the vertex
  alpha is the ambient's, set to 1, so the panel figure is opaque either way, as the engine draws
  it. `+0x1c` has three builds, filled behind `cpuid`'s flags by `0x10002f90`: the plain x87 one
  (`0x100240a0`), a 3DNow! one on `AuthenticAMD` alone (`0x1001b870`), and a second x87 one
  (`0x1001f790`) under a highest-standard-leaf flag, which wins on a part with both. **There is no
  SSE build.** All three compute M·v over the rows, the 3DNow! one adding a zero lane, and `+0x8c`'s
  matching build (`0x1001f910`) is Mᵀ like the others, so the view lights stand still on any
  processor. The engine had both right ([35-hud](README.md#what-isnt-known),
  [37-designer](../37-designer/README.md#what-isnt-known)).

- **Q:** [M14] The point of the target the guided lock projects, the target list's `+4`

  **A:** closed
  2026-12-18, **read**: **the target's origin**, its world matrix's translation. The lock projects
  the record's `+4`, `+8` and `+0xc` (`iron3d.dll:0x1009ce47`–`0x1009ce77`), which a unit's record
  copies from `IGameObject` slot 8, kind 2, as it binds (`0x10074e08`–`0x10074e5a`) and on every
  takt (`0x10075742`–`0x1007579a`), and a building's once at its setup (`0x10032e58`–`0x10032e82`).
  The engine took the sphere's centre, 2.19 m above Mission 01's dummy's origin; it takes the origin
  now, pinned in the lock's install test ([35-hud](evidence/cockpit.md#the-guided-lock)).
  *Coordinator re-read*: the three loads at `0x1009ce4c`–`0x1009ce55`.

### Damage, sensors and ownership

- **Q:** What the player's map and radar display show (`iron3d.dll:0x1003fb90` and `0x10073550`).

  **A:** this line was **stale**, found by the coordinator's own check rather than spent on an agent.
  [35-hud](README.md) reads out both: the radar's seven-step draw order at `0x1003fb90`, its view
  wedge as the camera's 1.3 rad field drawn always pointing up, the disc turning by the `atan2` of the
  camera matrix's first column, a contact drawn at `β − θ + π/2`, and the satellite map's load at
  `0x10073550` — minimap, `exit_icon`, `map_compass_icon` and string 5074 — with its `MAP_ALPHA` of 128
  and its ] and [ keys. What remains is only the **clan contact list** the maps mark by, which is its
  own line below and its own M13 stand-in row.

### Mission progression

- **Q:** Where message text is drawn, and for how long

  **A:** this line was **stale**: the doc has
  answered it since M9. The message box stands at x 230, y 0, width 182 on the 640 × 480 screen
  (moving to x 374, y 352 in view state 2), holds at most six lines, and each frame deletes it once
  **20 seconds** have passed since it was made (`0x1007f4f0`); in the recording, two boxes that no
  later message replaced left 19.75 s and 20.0 s after their text appeared. Confirmed by the
  coordinator 2026-09-18 ([35-hud](evidence/cockpit.md#the-message-box)).

- **Q:** What `info_system` changes on screen

  **A:** **stale** too, and answered in the same section: it
  makes the message kind 4 rather than 3, and the kind picks the box's header out of the table at
  `0x1007f9a0` — string 6214 *from: Information assistant* instead of 3057 *from: Training
  assistant*. Nothing else about the box changes
  ([35-hud](evidence/cockpit.md#the-message-box)).

- **Q:** [M20] The help screen's *Controls* page: where a command's key stands beside it, and what the
  list under *FREQUENTLY USED KEYS* holds

  **A:** closed 2026-12-18, read, **the engine wrong and fixed**,
  but for the four sets. The pair's own draw (`iron3d.dll:0x1006c250`) puts the key 250 right of its
  command (`0x1006c2c5`), at x 265, both a line and a pixel down the pair's 1.5 step
  (`0x1006c27a`–`0x1006c2a6`). The list holds three pairs from `addition.man`
  (`0x10068a34`–`0x10068a86`): 749 *Help screen on/off*, 748 *Game menu on/off* and 731 *Mission
  objectives on/off*, on F1, F3 and F12, then three blanks, the 6210 line in `0xffe6e6e6` and four
  blanks. The four sets list every binding of `ui_hero`, `ui_bots`, `ui_hq` and `ui_other.man` in file
  order, each with its key alone, and four yellow blanks after. The engine stood its keys at x 330 under
  the saving line alone; it has the read's now, but keeps its own *Customize controls* sets, a stand-in
  read since. *Coordinator re-read*: the `add ecx, 0xfa` at `0x1006c2c5`
  ([35-hud](evidence/screens.md#the-help-screen)).

### Mission 02, *The Constructor*

- **Q:** [M11] The name a bot's gun takes in the weapons list (`0x1008a470`, not followed).

  **A:** closed 2026-09-21: the device's part (`+8`), that part's `objects.rlb` name (`AniMesh.dll:0x100025e0`), the first `TRFB` entry in the player clan's tree matching it without regard to case (`MisLoad.dll:0x10002a40`), and that item's `TRF7` short code (`0x10002e70`), else NONAME; *measured*, no part name appears twice in any of the 29 trees. The recording's "LAL365" is **LRL36S**, the game font drawing R much like A. The engine was right for guns fitted as parts and wrong for the 7 turrets whose guns are built into their controller, which it named NONAME; fixed ([35-hud](evidence/cockpit.md#the-weapons-list)).

### Mission 03, *The Field Base*

- **Q:** [M12] The commander's satellite map (`0x10073830`): its title bar and exit icon beyond their place, and the `+0x230` rectangle the column's click tests first.

  **A:** closed 2026-09-28: from (374, 43) the pen draws an `ending_text`, a 226-wide box holding 5074 in `#37ff37`, the `ending_text` mirrored back from 5 past the box, and the exit button in its normal variant, `exit_icon` at (+15, +3) tinted `0xfff0f0f0`. `+0x230` is that button, stored as the pen reaches it, (605, 43)–(640, 63); the column's click tests it second, after the lock, and closes the map (`0x10084362`–`0x1008437d`), its tooltip 6169 *Close*. The engine drew a page header — a white title and the pressed button — and took no click on the exit; it now draws the read pieces, the title centring at 490.7 against the recording's 491.3 at 84 s. The heading line's `+0xd8`/`+0xdc` stand-in closed with it: the x and y of the unit's forward column, copied at bind and each takt (`0x10075761`–`0x1007576d`), as the engine already drew ([35-hud](evidence/screens.md#the-commanders-variant)). Left: [below](README.md).

- **Q:** [M12] The routine that names a building (strings 6031–6098)

  **A:** closed 2026-09-22: `iron3d.dll:0x100338d0`, from the building record's slot 1, by the behaviour's Type and its size class (variable `0x201`: the root record's fourth letter, l 2, m 3, b 4, e 5), with 6205 *Unknown* for the rest. 167 of 167 placed buildings across the 29 missions get a name, none *Unknown*; the engine's size-letter rule was wrong on 31 of them — the 4 enhanced institutes, and 19 bridges, 3 ruins and 5 teleports unnamed ([35-hud](evidence/target-panel.md#name-and-status)).

- **Q:** [M12] The line under the commander's map, naming what the cursor points at on it: the clan sprite table it draws from (the game's `+0x2c`, then `+0x20`) and the relations `0x10039440` and `0x10039460` that colour it. Not drawn ([35-hud](evidence/screens.md#the-commanders-variant)).

  **A:** closed 2026-09-29: the table is the screens object's eight clan signs, the unit markers' own 32 × 32 cells of `icons` along y 224, taken at the owner's clan record `+0x14` × 0x8c (`0x10073a80`). The two relations ask the player's clan's SuperAI (slot 8) for its word toward the object's clan and answer whether it is 0 and whether it is 1, so the sign is red `0xffff0000` for a hostile, grey `0xff808080` for a neutral and `0xff8080ff` for the rest, the player's own clan holding 2 toward itself. An icon piece (`0x1009a7a0`) is 19 wide with its sprite 2 in: a building gets sign, icon and an empty 19, a unit sign and two icons, nothing a 57 box; all put the emitter at x 436 and a 183-wide bar from 446. *Seen* at 421 s: a red sign at 382.7–394.7, two pale red icons, *"SFW-2 Warrior [patrolling]"*, the box ending at 435.3 and the green at 446.7. The engine drew nothing; it draws the line now ([35-hud](evidence/screens.md#the-commanders-variant)).

### Mission 04, *Teleport*

- **Q:** Tooltips and the selected unit's white outline: not drawn.

  **A:** closed 2026-12-13, the route lines
  beside them *narrowed* and queued. 6243 on the batch icon is *seen* at 304.5 s, 6251 and 6252 on a
  row's button are read; the outline and its heading line are *seen* on the helicopter from 112 to
  158 s ([35-hud](evidence/screens.md#what-the-map-marks)).

- **Q:** [M13] The maps' contact list against a frame.

  **A:** closed 2026-12-13, read and *seen*. The clan's
  list is emptied and refilled every pass, and the only memory is a radar's answer, which stands its
  750 ms or until it is asked under another class mask (`Control.dll:0x100243b3`–`0x100243cf`).
  **Buildings fill it too** (`iron3d.dll:0x100333fc`), which the engine lacked. Mission 04's factory
  comes on with the helicopter 245 to 254 m off a radar of 250, and leaving, the centre's icon holds
  three frames at 254 to 263. A single frame tells the range to a map pixel, 6.6 to 7.8 m, and cannot
  part the hidden rim from the hold ([35-hud](evidence/screens.md#what-the-map-marks)).

- **Q:** A selected unit's route on the maps, drawn as read and not seen

  **A:** closed 2026-12-15, *seen*,
  **the engine right**. Every keyframe of the twelve Let's Play videos, about one in 5 s, and two frames a
  second of the seven 960 × 720 recordings, 2,483 frames with a map open, were swept. Part 9 (*Dead
  City*, `jCwaTHDE8RM`) shows it at 17:14 to 17:35 and at 1:41, 10:59 to 11:24 and 12:35: four selected
  warbots on the commander's satellite map each have a pale green line from the middle of the mark to a
  3 × 3 pale yellow square, and at 17:32 all four swing to one new square, the place just clicked, and
  the units close on it (the coordinator looked at 17:30). The squares read (200, 198, 101) against the
  read's (200, 200, 100), 13 to 14 pixels at 4.46 a layout unit; the lines read red and blue at the read's
  100 and green 151 to 178 against 200, the video's loss on a one-pixel line *inferred*. The control: the
  white outlines and heading lines of selected units without a route show in Parts 4, 6 and 9, and no
  training or *Tricky Tellus* recording shows a route ([35-hud](evidence/screens.md#the-satellite-map)).

## Readings since corrected

- **Was:** a gun locked and not asked to fire was said to keep its last share, just short of 1, so its corners
  stopped short of the 40-pixel square.

  **Now:** 2026-12-18: the share reaches 1. The gun's slot 10 runs once more, after the wake that takes the lock
  to 0 and still in report 1 ([The guided lock](evidence/cockpit.md#the-guided-lock)).

- **Was:** openparkan closed the lock's corners on the centre of the target's sphere, 2.19 m above the origin on a
  Mission 01 dummy.

  **Now:** 2026-12-18: they close on the target's origin, as the game's do
  ([The guided lock](evidence/cockpit.md#the-guided-lock)).

- **Was:** the fourth indicator, the figure, was said to be lit in the modes `FREE` and `SELECT_ATTACK_TARGET`,
  names that belong to the commander's cursor modes.

  **Now:** 2026-12-29: modes 0 and 1 of the stack it reads are *on foot* and *driving a bot*
  ([The indicators](evidence/cockpit.md#the-indicators),
  [39-boarding](../39-boarding/evidence.md#the-game-view-keeps-a-stack-of-modes)).

- **Was:** openparkan sampled the interface's pages nearest, every texel's edge hard at the HUD's 1.6 screen
  pixels a texel at 1024 × 768.

  **Now:** 2026-12-17: it samples linearly, as stage set 1 does
  ([The stage sets](evidence/cockpit.md#the-stage-sets-and-how-a-page-is-sampled)).

- **Was:** a found lode's mark on the satellite map is a 3 × 3 square, (x − 1, y − 1)–(x + 2, y + 2),
  and openparkan drew none.

  **Now:** 2026-12-28: it is 2 × 2, to (x + 1, y + 1) (`iron3d.dll:0x10081b06`, `0x10081b0e`), *seen* in
  Part 9 of the Let's Play, and openparkan draws it ([The lodes](evidence/screens.md#the-lodes)).

- **Was:** openparkan asked the radars of the player's units alone for the maps' marks, and showed the
  first two flyers of Mission 03's patrol only once a unit was near.

  **Now:** 2026-12-13: a bunker's radar and a tower's count too
  ([Which get a mark](evidence/screens.md#which-get-a-mark)).

- **Q:** What the exception to the maps' clan-sight test is: the game's `+0xea` byte and
  `iron3d.dll:0x1005a850`.

  **A:** closed 2026-12-15: a developer's switch. With `DEBUG_KEYS_ON` set in the ini, D turns
  `all_map` on, and every building and unit is marked
  ([40-command-mode](../40-command-mode/evidence.md#the-other-debug-keys)).

- **Q:** The satellite map's other openers and closers.

  **A:** read piece by piece with other pages: a Route order's pick opens it, a right click in the world
  closes it when nothing else is left to cancel
  ([42-selection](../42-selection/evidence.md#a-right-click)), and the auto-demo's director opens it. When
  the director does was not followed ([Opening it](evidence/screens.md#opening-it)).

- **Was:** a target too far for its frame has it drawn at a scale of 0.1: s below 0.025 is *made 0.1*.

  **Now:** 2026-12-28: it is held to 0.025, the figure it was compared with (`iron3d.dll:0x10041506`)
  ([The frame around the target in the world](evidence/target-panel.md#the-frame-around-the-target-in-the-world)).

- **Was:** the frame's size goes by interface `0x20`'s sphere, the node sphere, for every target.

  **Now:** 2026-12-13: only for a building. Any other target's frame goes by its own sphere, the one its
  distance is measured to (`iron3d.dll:0x100413f4`–`0x1004144b`)
  ([The frame around the target in the world](evidence/target-panel.md#the-frame-around-the-target-in-the-world)).

- **Was:** no recording shows a *Tiny Tower* named. The one looked at was *Outflanking Maneuver*'s.

  **Now:** 2026-12-24: Part 1 of the Let's Play does, at 19:27.5
  ([Which robots are *Tiny Tower*s](evidence/target-panel.md#which-robots-are-tiny-towers)).

- **Was:** openparkan drew the panels' figures whole, at the most detailed level: the Teleport's with the
  chamber under it, and the Light Tower's of *Interception* with the entrance and the shaft.

  **Now:** a node with no level-1 slot is not drawn, *seen* 2026-12-13, and the others are drawn at
  level 1, *seen* 2026-12-23
  ([Each part is coloured by its life](evidence/target-panel.md#each-part-is-coloured-by-its-life)).

- **Was:** the mesh's second pass, which draw flag `0x20` leaves out, was not known.

  **Now:** 2026-12-05: it is the mesh's shadow
  ([The seven bits of the draw's flags](evidence/target-panel.md#the-seven-bits-of-the-draws-flags)).

- **Was:** openparkan named a building by the letter between the first two underscores of its file's
  name, with anything but `m` and `b` taken as small. That named the 4 `fr_e_inst` *Small* and left
  the 19 bridges, 3 ruins and 5 teleports unnamed: 31 of the 167 placed buildings.

  **Now:** 2026-09-22: by its Type and its size class, as the game does
  ([A building's name](evidence/target-panel.md#a-buildings-name)).

- **Was:** the target panel is *seen* to read *"0 m"* at a few metres.

  **Now:** 2026-12-30: the note named no recording. What was taken for it is most likely the 8 between a 7 and a 9 in
  "training mission 1". By the code a *"0 m"* takes a target
  within half a metre, centre to centre, and none was found ([Distance](evidence/target-panel.md#distance)).

- **Was:** in "training mission 4" the factory's icon shows from 120 s and the research centre's from 128 s.

  **Now:** 2026-12-30: from 117.8 and 124.5 s, at 10 frames a second
  ([The marks against the recordings](evidence/screens.md#the-marks-against-the-recordings)).

- **Was:** the last 4% of the hero's radar is 8 m.

  **Now:** 2026-12-30: 10 m. The heroes of both missions looked at carry a radar of 250 m, and no hero one of 200: they
  have 250, 300 or 400 ([The marks against the recordings](evidence/screens.md#the-marks-against-the-recordings)).
