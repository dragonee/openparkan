# History

## Closed on this page

- **Q:** Which code sets a newly designed unit's class word, and whether it reads
  the turret's research role byte

  **A:** **read**: `iron3d.dll:0x1008a590` over
  the turret item's kind, sub-kind and role
  ([The turret decides what the unit is](evidence.md#the-turret-decides-what-the-unit-is)).

- **Q:** Which way a mouse count tilts an upright turret on screen

  **A:** **derived**:
  mouse down lowers the sight and mouse right turns right, on the hero and on a
  machine ([Aiming and the camera](evidence.md#which-way-a-count-turns)).
  That Shift's free look runs vertically opposite is *derived* too, and not
  checked in the game.

- **Q:** What `IControl` does with the HQ bit

  **A:** **read**: query 13, value 117,
  `iron3d.dll`'s `IsHQ`.

  **Q:** What an HQ's guard target does

  **A:** there is none:
  the bit opens the HQ's command view, mode 3
  ([40-command-mode](../40-command-mode/evidence.md#an-hqs-command-mode-mode-3)).

- **Q:** The Large transport's second slot, and which Large builder socket takes the
  module

  **A:** **measured**: there is no second slot, and the module is on
  `Base_LU_02`. No module names the `Base_*` nodes because a socket's kind was
  never in its node name: it is the node's stream-10 label
  ([Gun sockets](evidence.md#gun-sockets-are-the-meshs-base_-nodes-and-their-kind-is-the-label)).
  What fills the design's slot records, which is where the unit writer takes
  each part's node from, is [37-designer](../37-designer/)'s.

- **Q:** The camera shake's constants and what triggers it

  **A:** **read**: a jolt in
  the machine's velocity, 2.5 s blend, cos(1.5π t) ÷ (t + 1)³ ring-down
  ([The camera shake](evidence.md#the-camera-shake)).
  **Camera values 3–5 (1, 150, 1)** have no reader found. The four class-24
  components on the hero turret are its weapon arms
  ([29-weapons](../29-weapons/evidence/firing.md#the-button-reaches-the-selected-guns)).

- **Q:** Whether the engine plays a channel's frames linearly in its value

  **A:** **read** and **measured**: slerp between even keys.

  **Q:** How the HUD draws the
  aim point

  **A:** : the reticle widget draws it from page9's art about the screen's
  middle ([35-hud](../35-hud/evidence/cockpit.md#the-reticle)); no crosshair object
  appears in `ui/hq.cfg` or `ui/cursor.cfg` (whose `TARGET` is a hardware
  cursor, `ui/target_5.ani`).

- **Q:** What prevents the player from building the six free turrets

  **A:** **read**,
  and **measured**: two gates. Five are absent from every tree a player reads,
  which the catalogue's `RESEARCHED && IN_TREE` test stops; the hero turret
  passes that test and is stopped instead by its chassis, which no grade's page
  prefix reaches
  ([The turrets the player never builds](evidence.md#the-turrets-the-player-never-builds)).

- How often the input update runs.

  **Q:** The 0.5 mouse sensitivity
  `iron3d.dll:0x10061a50` sets in some screen states

  **A:** **read**: while the view
  is zoomed ([The zoom](evidence.md#the-zoom)).

- **Q:** What the vector at `+8` of `CWorld::GetWorldFace`'s answer is, 0.75 of which
  the outer camera adds to the point its line meets

  **A:** **read**: it is a pointer
  to the **face's own normal**, the landscape's constructor setting the field once
  (`Terrain.dll:0x10018dd0`, `this+0x7c48` into `this+0x170`, which is `+0x7b0c`
  into `+0x34` in the interface's coordinates) to the very buffer the query unpacks
  the face's three `int16` into. So the camera stands 0.75 m off the face along its
  normal ([What the outer camera's line meets](evidence.md#what-the-outer-cameras-line-meets)).
  Read for the landscape; the same field on a mesh object was not traced.

- **Q:** **Which objects answer world class 2**, the one class the camera drops from a
  round's mask.

  **A:** **read**: an agent answers its `+0x6d8` at slot 11
  (`AniMesh.dll:0x10002fd0`), a field its load **stores** from the `objects.rlb` tag —
  `WPNS` 2 (`0x100031b2`) — which is why neither a comparison sweep nor a stub sweep
  could see it. No object of the shipped game is a `WPNS` agent: the five records
  name `weapon.rlb` members that are not there and are named nowhere else, and 0 of
  the 864 placed objects is one
  ([32-builder](../32-builder/evidence.md#what-the-buildings-controller-does-with-the-codes)).

- **Q:** What the outer view's flag `0x20` copied from the main view is

  **A:** **read**:
  the camera's **infrared**, carried over so the outer shot keeps the night sight
  the cockpit had ([The outer camera](evidence.md#the-outer-camera),
  [35-hud](../35-hud/evidence/cockpit.md#the-indicators)).

- **Q:** **Whether the AI's aiming reaches the turret lock's lead

  **A:** **read**: it does not.
  A trace stores its point in `+0x9c` past the setter, and no AI caller of slot 14 exists;
  what moves the lead at a take is the take itself, the manual controller's (0.5, 0.5, 0)
  through that setter, whose change on a tracing turret is 0.5 less the point's world x
  ([The hull follows the turret](evidence.md#the-hull-follows-the-turret)).


  **Q:** What spin a unit let go keeps until the Wizard writes one**

  **A:** **read**: the last
  step's, for one takt; the message writes none, and the Wizard follows from its next takt and holds
  at 0 ([What a unit let go keeps](evidence.md#the-hull-follows-the-turret)).

- **Q:** **Which box r, the unit record's `+0x98`, is the half-diagonal of**

  **A:** **read**, and **measured**: the end face of the box the unit's mesh joins
  from all its parts' header boxes, the face across the box's longest side
  (`AniMesh.dll:0x10009941`–`0x10009e47`). 1.449 on Mission 01's hero, where the
  box is the chassis's and the turret's, 3.372 tall
  ([40-command-mode](../40-command-mode/evidence.md#r-the-unit-records-0x98)).

## Closed from the queue

### Motion, ground and controls

- **Q:** [M3] How often `World3D.dll`'s input update runs (it paces the cruise ramp), and which screen
  states set the 0.5 mouse sensitivity.

  **A:** closed 2026-09-19; the sensitivity half was **stale**
  (while the view is zoomed — states 1, 2 and 6). The input update (`0x1000f100`) is slot 4 of the
  manual manager and its **only caller** is the manager's own message handler, on message 1, down a
  chain now read end to end: `iron3d.dll`'s mission loop → `stdCalculateGame`
  (`World3D.dll:0x100139a0`) once a pass → the game object queue's slot 4, which reads `timeGetTime`
  into the game clock and sends every object `send(6, 1, clock)` → the agent's id-6 arm → the Wizard →
  the manual manager at its `+0x64`. **The loop is not capped** — body `0x1005e713`–`0x1005ef9e` ending
  in `Sleep(0)`, with `Sleep(100)` taken *instead* of rendering when the render flag is clear, no timer,
  no frame count and no `iron_3d.ini` setting — so the update runs **once a rendered frame, at whatever
  rate the machine draws**, and the keypad's 31-step cruise ramp takes about half a second at 60 fps
  and a second at 30. Two gates sit on it: the manager passes the whole update over while the clock
  stands on the same whole millisecond, and it clears its state and calls `stdClearKeyboard` when more
  than one `stdCalculateGame` has gone by since its last. **This closes
  [30-turrets](README.md)'s "how often the game frame runs" with it** — the game frame is one
  pass of the same uncapped loop. Note that the recording's zoom-in fitting 60 steps a second is
  *consistent with* but does not prove a 60 Hz tick: it says the recording ran at 60 fps
  ([14-controls](../14-controls/), [24-motion](../24-motion)).

### Turrets, weapons and camera

- **Q:** [M3] How the camera builds its frame when its up is parallel to the look.

  **A:** closed
  2026-09-20, **and it is not a fallback but a built frame**. The branch at `Control.dll:0x10023769`
  calls `0x10003ef0`, which takes the look's **horizontal perpendicular**, `(−look y, look x, 0)`, for
  its side — normalised where the look's z is non-zero and left alone where it is — and `look × side`
  for its up, with the bottom row (0, 0, 0, 1). Two axis cases take a stored triple instead, the world x
  axis where the look's x is exactly zero and the world y axis where its y is, **dropping the sign the
  perpendicular would carry**, so half the looks on each axis get a frame rolled 180°. The test is read
  too: `g_FastProc` slot `+0x98` normalises the side in place and returns its old length, compared
  against **0.0** — an exactly zero cross, not a near-parallel pair. The stand-in's measured half holds
  and is now in `verify`: posing every camera's control points over every frame its own and its
  turret's channels play, the look's closest approach to its up over the **63** camera components is
  **9.99°** (`e_tur_lt_01`), 54 no nearer than 10° and the two animals' cameras square at 90°. The
  engine took an arbitrary orthonormal pair; fixed and pinned ([30-turrets](README.md)).

- **Q:** What stops the player building the six free turrets, and which state bits the design screen
  tests

  **A:** closed 2026-09-18: the screen tests `RESEARCHED` and `IN_TREE` and **not** `AVAILABLE`, which
  it parses and never reads. Five of the six are out of the tree in all **17** trees a player clan loads —
  not 11; `full.trf` is loaded by nobody and `data.trf` is the player's in nine missions. The hero's
  turret passes both bits in six of the 17 and is stopped one level further out: its page never opens,
  because `r_h` is not a chassis-page prefix at any factory grade. Zero cost is not the gate
  ([30-turrets](README.md), [38-designs](../38-designs/)).

- **Q:** [M13] Whether the AI's aiming reaches the turret lock's lead, and what spin a unit let go keeps until the Wizard writes one.

  **A:** closed 2026-10-31, read and seen. **It does not**: a trace stores its point in `+0x9c` itself (`Control.dll:0x1002874d`, `0x10028933`), past interface `0x202` slot 14 (`0x1002eb70`), and none of `Behavior.dll`'s 55 calls at `+0x38`, `ai.dll`'s 6 or `Wizard.dll`'s 0 hands over an index and a triple, the same reading of `World3D.dll`'s 21 finding the two it should. **What moves the lead at a take is new**: the manual controller's permission method, told bit 1 for a turret, sends (0.5, 0.5, 0) through that setter (`World3D.dll:0x1000ee5e`–`0x1000ee8e`) at every take at level 0 or 1, as a mission opens, on leaving a bot, and at a tower's pod. So **the hero opens with its sight 24.4° up**, seen at 74 s of Outflanking Maneuver and 84 s of The Field Base with the horizon about 90% down the frame, and a hung flyer 35° under the level, seen at 249.4 s of The Constructor; this corrects docs/29's *nothing on the player's side changes*. A unit let go keeps its last step's spin for one takt: message 7 with 0 writes no spin (`0x10031a58`) and starts the Wizard (`0x10003c4a`), whose hold writes 0. The engine was wrong on the lead and on a turret's pitch at every take, `Rig::hand_over` now; the let-go zero was right ([30-turrets](evidence.md#a-turret-handed-to-the-player-looks-ahead)).

- **Q:** Which objects answer world class 2, the one class the outer camera's line drops

  **A:** **already
  closed 2026-09-28**, with the construction sphere's remainder
  ([below](README.md)), and the queue line was left standing for three months: an
  agent's slot 11 answers its `+0x6d8` (`AniMesh.dll:0x10002fd0`), which its load sets to 2 from a
  `WPNS` tag (`0x100031b2`), and none of the 864 placed objects is a `WPNS` agent, the five `WPNS`
  records naming `weapon.rlb` members that are not there; the control is the same byte search
  finding the `BULL` record `bld_l_01`
  ([30-turrets](evidence.md#what-the-outer-cameras-line-meets)). The twenty-fourth
  round's sweep of slot 11 over the install's 484 tables of twelve code pointers or more does not
  tell a world object's interface from any other's, and added nothing.

- **Q:** What folds the Transformer's turret

  **A:** (raised 2026-12-23 from checking C04 M02 against a
  recording) — closed 2026-12-23: **its chassis's own frames**. The attach merges a part's mesh into the
  unit's but for node 0 (`AniMesh.dll:0x1000a719`, `0x1000a7dd`), and the pose walk gives every node
  without a segment of its own, `+0x112`, the frames and the weight of the body's state
  (`0x10008cdd`–`0x10008d1d`). The turret's arms are on none of its four channels, its mesh
  `o_tur_ba_09` is the one turret of 102 frames and the chassis `r_b_05` the one of 102, and standing
  holds frame 2, the arms straight up. *Seen* in "Let's Play - Parkan: Iron Strategy, Part 9 "Dead City"" (jCwaTHDE8RM,
  1:09 to 1:12.5) and Part 8 (Q5lESz4E-dw, 6:49 to 6:53). Nothing drives them as it wakes. **A premise
  falls with it**: [30-turrets](evidence.md#the-eye-holds-the-heading-while-the-body-turns-under-it) had the
  hero's view swing 10° each way with his stride, and openparkan held it still by hand. The same rule
  turns his torso as far against his body, so it holds of itself, and the switch `--sway` is gone
  ([07-objects](../07-objects/evidence/meshes.md#how-the-engine-plays-it)).

### Mission 04, *Teleport*

- **Q:** Turret pitch and altitude as the user saw it.

  **A:** closed 2026-12-13, *seen*, the engine right.
  Pitch moves neither figure: Mission 02's L-2f holds altitude 154 for 29 s through sweeps of the
  sight. Rising ground does: in Part 3, 17:32.0 to 17:34.5, an L-2f on W alone goes from 168 to 182 at
  77, its level speed, where climbing itself it reads 85, and holds 182 as the ridge falls away, which
  the coordinator read off the frames. The component setter passes x alone to the body
  (`Control.dll:0x1002ec23`), and the one mouse-Y row of `m2.tbl` is the turret's. Three runs on the
  player's keys that differ only in mouse Y keep one height in every frame. **Not shown**: that this
  is the very moment the user saw ([30-turrets](README.md), [24-motion](../24-motion/evidence/ground.md#a-flyers-height)).

## Readings since corrected

- **Was:** the near plane and the far plane are guesses, from the size of the camera's first two numbers.

  **Now:** 2026-11-10: they are read. The sun's draw tests a point's depth between the two
  ([A turret is a turret, a radar, a camera and a deflector](evidence.md#a-turret-is-a-turret-a-radar-a-camera-and-a-deflector)).

- **Was:** how a turret decides that a gun is ready is not read.

  **Now:** 2026-09-13: it is, with the gun's arm and its mount
  ([29-weapons](../29-weapons/evidence/firing.md#a-gun-is-ready-once-its-arm-is-out)).

- **Was:** neither of the CPU-specific builds of the interpolation between two poses is read.

  **Now:** 2026-10-10: one is, and it is the same interpolation
  ([The yaw and pitch channels](evidence.md#the-yaw-and-pitch-channels)). The one installed at
  `Ngi32.dll:0x100040c6` is still not.

- **Was:** a turret whose trace fails stays at its last angle. openparkan had it so.

  **Now:** 2026-12-28: it goes back ahead, and stays there while the trace goes on failing
  ([What a trace does with the point](evidence.md#what-a-trace-does-with-the-point)).

- **Was:** that the −1 behind the share's 1.1 means a game with no network session is inferred.

  **Now:** 2026-12-27: it is read, in the object `Net.dll` makes
  ([What a trace does with the point](evidence.md#what-a-trace-does-with-the-point)).

- **Was:** a third-person view was not found.

  **Now:** 2026-09-15: there is one, on `C`. It is the level's own camera and not a component of the turret
  ([The outer camera](evidence.md#the-outer-camera)).

- **Was:** the names in the switch at `iron3d.dll:0x1005a5cc` are those of the game view's modes.

  **Now:** 2026-09-14: the switch reads another variable
  ([An HQ unit in play](evidence.md#an-hq-unit-in-play)).

- **Was:** the unit writer answers an animal when the chassis's name begins with a lower-case `a`.

  **Now:** 2026-09-20: the string is the designer's kind, `r` from the factory. All 27 chassis part ids are
  upper case, so the test would never fire on one
  ([The turret decides what the unit is](evidence.md#the-turret-decides-what-the-unit-is)).

- **Was:** nothing writes the pointer the outer camera takes its 0.75 m along, so it could not be shown to be the
  face's normal, and an earlier reading that said so was withdrawn.

  **Now:** 2026-09-20: it is the normal, and the withdrawal was the error. The sweep looked for the field's place in
  the interface, and the constructor writes it by its place in the whole object
  ([What the outer camera's line meets](evidence.md#what-the-outer-cameras-line-meets)).

- **Was:** openparkan stood the outer camera off by 1.47, the half-diagonal of the chassis mesh's box.

  **Now:** 2026-10-10: by 1.449, from the box of the chassis and the turret joined
  ([What the outer view shows](evidence.md#what-the-outer-view-shows)).

- **Was:** the constructor can reach 39 of the turret records, and none of the six free turrets.

  **Now:** 2026-12-30: 39 is what the trees offer as a mission starts. Research brings it to 44, which is all but the
  free turrets' 11 ([The turrets the player never builds](evidence.md#the-turrets-the-player-never-builds)).
