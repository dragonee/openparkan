# History

## Closed on this page

- What enforces a turret's size and a part's slot — narrowed: nothing in the
  load path. The robot constructor lists parts by name prefix
  ([What the label is not](evidence.md#what-the-label-is-not)).


  **Q:** Open: where its page items' names (`+0xc4`) come from, and so whether the
  internal pages key on the slot labels.

  **A:** Answered since 2026-09-14 in
  [38-designs](../38-designs/evidence.md#fitting), and
  re-read 2026-11-10: choosing a chassis makes each row with the row
  constructor (`iron3d.dll:0x10046610`) and assigns its name into the row's
  `+0xc4` — a node's label for the turret page (`0x10051e8a`), a controller
  slot's label for the armour and internal pages (`0x10052066`, after the
  `i_brn_` slots are passed over). So the internal pages do key on the slot
  labels.

- **Q:** The order parts load in, and which same-class record wins

  **A:** answered:
  the `.dat` pre-order, root first; the last would win and no assembly has
  two ([The order parts load in](evidence.md#the-order-parts-load-in-and-what-a-slot-keeps)).

- **Q:** Whether a chassis slot's default stays alongside the fitted part

  **A:** answered: it does not; only the node and the slot's entries survive the
  re-parse.

- **Q:** Which node range the payload sum treats as the chassis's own

  **A:** answered: part 0's, the root object's
  ([What a chassis weighs](evidence.md#what-a-chassis-weighs)).

- **Q:** The class-3 records

  **A:** answered: simple devices that turn wheels, steer,
  tilt and spin rotors from the motion
  ([The class-3 records](evidence.md#the-class-3-records-turn-the-wheels)).
  `r_l_06`'s purpose stays open. Only `objects.rlb`, `objects.dlb`,
  `bases.rlb` and the 29 `.trf` name it; no `.dat`, mission or binary does
  (*measured*).

- **Q:** Research-tree category 0

  **A:** answered: none of the three state bits, out
  of the tree ([above](evidence.md#what-a-chassis-costs-and-who-builds-it)).
  Open: what reads slot 26 to allow a build.

- **Q:** How a device's value becomes a pose, and what turns a radar

  **A:** answered:
  a stepped item whose channels play their nodes' frames, and the radar is one
  ([What a device's value turns](evidence.md#what-a-devices-value-turns)).
  Open:
  -

  **Q:** **who sets the two countdowns** (`+0xd0`, `+0xd4`, through `IControl`
    slot 8) under which a device's channels are played every tick rather than
    only as each step starts

  **A:** **read** 2026-12-15: the object's own render, every
    frame it draws it. Slot 8 is `SetControlCalculationMode`, and `CBuilding::Render`
    calls it with 0 or 1 once the building is in view (`Terrain.dll:0x10058e3f`,
    `0x10058e91`), the agent's render with its level ≠ 4 (`AniMesh.dll:0x1001505a`): 0,
    `+0xd4`, through the object's own view, and 1, `+0xd0`, through any other. Each runs
    100 ticks, so what is on the screen turns smoothly and what has been off it for 100
    frames moves only as each step starts
    ([When the picture moves](evidence.md#when-the-picture-moves-between-steps)).


  **Q:** Whether anything but the renders sets `+0xd4`, the one that runs the life update and the
    power tick every tick: 8 calls passing 0 or 1 and 38 a register not followed, nor the other
    modules' 21 stores to it.

  **A:** **read** 2026-12-18, as a sweep: nothing does, as far as calls
    and stores go. Of the 80 calls through `+0x20` that push two words, the six passing 0 and the
    33 passing a register were each followed to a receiver, and the only `IControl`s are the two
    renders'; each of the other modules' 21 stores is on an object of its own.

  **Q:** Still not read:
    the 204 block copies inside `Control.dll` the last sweep left

  **A:** **read** 2026-12-18: none of
    the module's 277 lands on either countdown. They copy into stack frames (82), blocks just
    made (71), statics (41), the control system's own fields from `+0x100` on (29), list
    elements (16) and other classes' objects (15), or are the C runtime's own (23)
    ([When the picture moves](evidence.md#when-the-picture-moves-between-steps));
  -

  **Q:** **what a byte 0 of 1 adds**: the float `0x10020c25` finds in the machine's
    list at `+0xc4` (count `+0x38c`, 0x5c-byte entries keyed at `+0x24`), over
    the channel's span, which the held wheels and rollers play

  **A:** **read** and
    **measured** 2026-12-15: the ground gap of the contact whose control point is the
    channel's second, `+0x54` of its live record, (ground − point) · the hull's up, written
    by the ground contact after each move. All 24 such channels are suspensions, one on
    each contact of the S-31, M-32, L-32, M-42t and L-42t
    ([A wheel rides its contact's gap](evidence.md#a-wheel-rides-its-contacts-gap));
  - what a control system of agent kind 10 is: its tick skips the states and
    the devices both (`0x1000c294`).

- **Q:** Whether a building's collision mesh follows the nodes its own items turn, and
  at what cost

  **A:** **read**, with a door for the control: it does, whichever item
  turns them. All four ways in to a face run the pose walk first and take the node
  through its matrix, so the cost is one walk an object a frame in which a channel
  moved
  ([Every component is stepped](evidence.md#every-component-is-stepped-not-only-a-device)).


  **Q:** `CBuilding`'s own slot 6 cell walk (`Terrain.dll:0x1005a6c0`), not followed; the pair's
  face source taken to be the agent's mesh

  **A:** **read** 2026-12-15, and the face source
  *corrected*: the agent's collision object asks its `CBuilding` for interface `0x18`, so a
  mover's segment meets the building's faces through that slot, which walks the cells the
  segment starts in and goes on through the portals it strikes, to 200
  ([A building's faces are met cell by cell](evidence.md#a-buildings-faces-are-met-cell-by-cell)).
  The engine meets every shut face: a stand-in. *Narrowed* 2026-12-18: the walk leaves out a
  door's faces from outside its room, 356 of the 506 whose front stands in no room, met from a
  quarter metre;

  **Q:** what holds a mover at a shut door in the game then — the push-out, or the
  portal batch's conditional `0x20` — is not read.

  **A:** **read** 2026-12-18: the push-out, which
  visits the agent's nodes whole and a shut door's with them (`AniMesh.dll:0x1000dd13`); the
  walk tests a face's batch word for 8 alone (`Terrain.dll:0x1005b04e`) and neither of the
  pair's filters excludes `0x20`, so a shut doorway is gone through like any portal. At all 208
  walls of the 356 door faces a sphere walked at them is held, and at the 148 leaf tops too for
  a flyer. The engine now runs the walk in the pair, and the stand-in is gone
  ([A building's faces are met cell by cell](evidence.md#a-buildings-faces-are-met-cell-by-cell)).

- **Q:** What stops a tower's gun mast at the top, its record's switch word being 9,
  open and bouncing

  **A:** answered: the tower's own behaviour. `MBehaviour`'s place
  set files class-29 items in a list of their own (`Behavior.dll:0x100187e1`) and
  its first tick sends each of them word 1, open and stop
  (`0x1001982b`–`0x1001985e`); the fire control asks for the same every takt
  through a latched setter whose stowing arm no caller reaches (`0x100199b0`,
  `0x10024211`). The mast seen "sunk to a stub" once its turret was lost is
  standing behind the tower's own drum
  ([What stops a tower's mast at the top](evidence.md#what-stops-a-towers-mast-at-the-top)).


  **Q:** Open: what the stowing arm was written for.

  **A:** **read** 2026-12-15, as far as the
  binary goes: for nothing the shipped game does. The setter is one of four built on one
  template, and the camouflage's and the repair system's off halves have callers
  (`0x10017fcc`, `0x10017d2d`, `0x10034965`) where the mast's has none: one reference to
  it in `Behavior.dll`, the fight module's with 1, no pointer, no jump into it, the latch
  written at three sites and no wider store on the set; and no state graph plays the mast
  ([What stops a tower's mast](evidence.md#what-stops-a-towers-mast-at-the-top)).

## Closed from the queue

### Sky and rendering

- **Q:** What IAnimation node mask bit `0x10` does

  **A:** closed 2026-09-18: it lays the node along the
  ground under it. Slot 8 mirrors the bit into the node record's byte `+0x113` — nothing tests the mask
  word against `0x10`, so the byte is the whole path — and the pose walk then turns the node's world
  matrix by the rotation slot 31 left on it and writes the translation back, so the node tilts where it
  stands. Set by the ground contact on a `CONTACT_PLACE` contact's carrier.

  **Q:** Set on twelve nodes in the
  game: the belts of the three tracked chassis.

  **A:** **Corrected later the same day**: `CONTACT_PLACE` is
  worked out from the state's end pose as well as read from the file, so it reaches 2229 of the 2634
  contacts and every walker's feet, not twelve belts (see *Contact record flag `0x20`* below).
  Implemented ([28-chassis](README.md), [24-motion](../24-motion)).

### Motion, ground and controls

- **Q:** Contact record flag `0x20`

  **A:** closed 2026-09-18, and it **corrects the flag-2 entry below**.
  `0x20` does not mean "place": taking a state poses the object at the state's end, asks each contact
  point for its own axis, and then *sets* `CONTACT_PLACE` where that axis stands up — z above 0 and
  1 − z below 0.05 — and clears it otherwise. So the flag is worked out afresh

  **Q:** **each time a machine
  takes a state**

  **A:** , not read from the file — **wrong on when, corrected 2026-12-13**: one pass over
  every state as the machine is attached (`0x10019df0`, from `0x10007b99` and `0x10031982`). Measured over all 2634 contacts: 2410 carry `0x20` and every
  one of them is a **foot** — nothing with a wheel or a belt has it, and none of the 2410 is authored
  with flag 2. Posed at each state's last frame the axis stands up on 2217 of the 2410, so **2229
  contacts in the game lay their node along the ground**, not the twelve this file had counted. A
  walker's feet conform to the terrain in every state whose animation ends with the foot flat (20 of the
  hero's 210 states withhold it); the tracked belts are simply the case with nothing to work out. All
  2410 axes are unit length, which is why the game's unnormalised compare against 1 is a cosine. Read,
  measured, implemented and tested ([28-chassis](README.md), [24-motion](../24-motion)).
  (

  **Q:** flags 2 (slot `0x7c`)

  **A:** closed 2026-09-18: flag 2 is `CONTACT_PLACE` as authored, on 12 of the
  2634 contacts, four each on the three tracked chassis, every contact of the wheeled chassis being
  `0x5`. Right about the flag; wrong that those twelve were all that place.)

- **Q:** [M17] What stops a tower's gun mast at the top: the two class-29 records set their
  switch word to 9, open and bouncing, and nothing found switches it off. Seen: the mast stays
  up while the turret lives and is stowed once it is lost.

  **A:** closed 2026-10-10: **the
  tower's own behaviour, within its first tick — and the mast is never stowed, so the
  sighting's second half was wrong.** Class 29 is the plain base item, the factory's byte
  table (`Control.dll:0x1002d864`) giving it the default case `0x1002d6ec`, so it has no step
  of its own. `MBehaviour`'s place set (`+0x3d0`) finds an object's class-29 items
  (`Behavior.dll:0x100187e1`, a `push 0x1d` to a find-by-class) and files them in a list of
  their own at the set's `+0x70`; its first tick sends each of them switch word **1**, open
  and stop, behind a latch at `+0xad` (`0x1001982f`–`0x1001985e`, both re-read by the
  coordinator). So the record's 9 is replaced five seconds before the progress first reaches
  an end, and the fire control asks for the same every takt through the latched setter
  (`0x100199b0`, called at `0x10024211` with 1), whose other arm, 2 for stow, no caller
  reaches. The control: across the 21 modules a 29 is pushed three times and only these two
  go to a find-by-class call, where the same search for 25 and 15 finds their neighbours.
  - **The recording's mast does not sink.** The target panel's silhouette turns with the
    hero, who by 21:36 of Part 4 has run round to the entrance, where the tower's own drum
    stands in front of the mast and hides its lower two thirds: its top is 60–61 px over the
    base line at 21:32 and 64–65 px at 21:37, on a plate 240–256 px wide, and a stowed mast,
    6.9 m under the hull's top, would show nothing. The coordinator's own crops at 21:20,
    21:32, 21:37 and 21:40 agree: the pole's top no lower, the drum taller before it.
  - **The engine was right in effect**; `buildings::started` now switches by class 29 rather
    than by the bounce bit, and the row is gone. The stowing arm is queued
    ([28-chassis](evidence.md#what-stops-a-towers-mast-at-the-top)).

- **Q:** [M17] Whether a building's collision mesh follows the nodes its own items turn: three mines' rotors, the Main Teleport's rings, `fr_e_brige`'s hub.

  **A:** closed 2026-10-31, read and measured: **it follows them, whichever item turns them, and the game keeps no solid.** The driver offers each channel through `IAnimation` slot 10 (`Control.dll:0x10021c97`, `AniMesh.dll:0x10005630`), marking the node stale and setting the object's `+0x1fc` (`0x1000a2a0`), and all four ways in to a face run the pose walk first (`0x1000ccc3`, `0x1000d424`, `0x10013efe`, `0x10013ff1`), one walk per object per frame a channel moved. The door's channel goes through the same call site, the control. The nine class-26 records turn 3,205 level-0 faces, 2,689 of them on `fr_l_mtp`. **The engine was wrong**: rotors, rings, the hub and a tower's raised mast stayed where they were first posed. `Solid::follow` re-places only the faces of nodes that moved, pinned to agree with a solid built afresh to 1 mm ([28-chassis](evidence.md#every-component-is-stepped-not-only-a-device)).

- **Q:** What the mast setter's stowing arm was written for.

  **A:** closed 2026-12-15, read, a negative
  with its control: **unreachable in the shipped game**, the unused half of a template its three
  neighbours use both halves of. A scan of every call, jump and conditional jump in `Behavior.dll`, and
  of every section for a dword, finds one reference to `0x100199b0`, the fight module's call after
  `push 1` (`0x10024202`); nothing jumps into its body and it is not exported. The latch `+0xad` is
  written only at `0x100037bc`, `0x1001983f` and `0x100199c8`. The control: the same scan finds the
  camouflage setter's two callers and the repair setter's three, both using their off halves
  (`0x10017fcc` and `0x1003494f`, `0x10017d2d` and `0x10034965`); the routine that switches both off
  (`0x10034930`) does not call the mast's, and a fifth setter (`0x10019ae0`) is a bare `ret 4`. All
  14 tower states play frames 0 to 0, and no `.adm` ships. The engine never stowed one
  ([28-chassis](evidence.md#what-stops-a-towers-mast-at-the-top)).

- **Q:** `CBuilding`'s own slot 6 cell walk (`Terrain.dll:0x1005a6c0`), not followed; the pair's face
  source taken to be the agent's mesh.

  **A:** closed 2026-12-15, read, **the docs' face source
  corrected**, the engine's part queued. A building's agent is loaded with `CBuilding` as its outer
  (`Terrain.dll:0x10055e89`, into the agent's `+4` at `AniMesh.dll:0x100173f7`), and its load hands that
  outer to `CreateCollObject` (`0x1000337b`, into `+8` at `Control.dll:0x1001f2a5`), so the collision
  attach's request for interface `0x18` reaches `CBuilding` and its own `+0x10`. The pair's face query
  is `CBuilding::GetFirstIntersectedFace`, `Render`'s cell walk for a segment: the exterior list
  outside the sphere; inside, the rooms whose level-0 box plus 1.0 and whose mesh hold the segment's
  start, each node with its children that are not cells; and every portal struck (bit 8 cleared from
  the filter) gone through into the node it names, up to 200 times. The engine meets every shut face,
  now a stand-in ([28-chassis](evidence.md#a-buildings-faces-are-met-cell-by-cell)).

- **Q:** [M10] Who sets the two countdowns, `+0xd0` and `+0xd4`, under which a device's channels are
  played between its steps.

  **A:** closed 2026-12-15, read, the engine right on the screen, its life
  update's pace queued. `IControl` slot 8 is `SetControlCalculationMode` (named in `Terrain.dll`'s stub
  table, `0x1009a390`): 0 sets `+0xd4` to 100 ticks, 1 sets `+0xd0`, 3 and 4 set and clear `+0xe0`. **The
  object's own render calls it every frame it draws**: `CBuilding::Render` with 0 and 1 once the
  building is in view (`Terrain.dll:0x10058e3f`, `0x10058e91`), the agent's render with level ≠ 4
  (`AniMesh.dll:0x1001505a`), 0 through the unit's own first-person view — both re-read by the
  coordinator. Of 84 two-push calls through `+0x20`, five are on an `IControl`; earlier searches had
  missed the building's because `Terrain.dll` builds the address with `add`, not `lea`. So whatever
  has been drawn in the last 100 ticks plays its channels every tick, as the engine does, and the
  unit the player looks out of runs its life update every tick, which settles docs/24's line on
  `+0xd4`
  ([28-chassis](evidence.md#when-the-picture-moves-between-steps)).

- **Q:** [M10] What a device's byte 0 of 1 adds from the machine's list at `+0xc4`.

  **A:** closed
  2026-12-15, read and measured, **the engine wrong and fixed**. `0x10020c25` looks the channel's second
  control point up among the live contact records at `+0xc4`, keyed at `+0x24` by the contact's point,
  and adds that record's `+0x54` over the channel's span; the ground contact writes `+0x54` every frame
  after the move while state bit 4 is set, the ground point less the contact point along the hull's up
  (`0x1001b44b`–`0x1001b4a6`). *Measured*, now a verify check: 24 channels carry byte 0 = 1, on the S-31,
  M-32, L-32, M-42t and L-42t, each naming one of its own controller's contacts, every contact once;
  the control, 0 of the 125 other device-driven channels with a second control point names one. They
  are **suspensions**, spans 0.32 to 1.2 m, where docs/28 had them *held*. A tracked warbot's belts now
  ride the ground gap of their own contacts, pinned by an install test
  ([28-chassis](evidence.md#a-wheel-rides-its-contacts-gap)).

- **Q:** [M4] The life update and power tick on every tick for the unit the player looks out of

  **A:** closed 2026-12-18, read and measured, **the engine wrong and fixed**, what was not followed queued. Of
  the install's 31 stores to `[reg+0xd4]` and 35 to `[reg+0xd0]`, three of each are the control system's
  own: the setter's 100 (`Control.dll:0x1000472a`, `0x1000473c`), which the render's call through
  `IControl` slot 8 reaches, the constructor's 0 (`0x10006cd2`, `0x10006ccc`) and the tick's count down
  (`0x1000c843`, `0x1000c854`). None of the 66 functions in the two classes' other interface tables
  stores at an offset shifted by its interface, against the same sweep finding the node table at
  `+0x55c` as `+0x558` and `+0x54c` in four of them. And the jitter is drawn at every tick, before the
  test (`0x1000c74a`–`0x1000c7b5`), so the wait an update meets is a fresh draw each tick; the engine
  keeps one draw an update, as docs/13's row now says. The engine keeps the 100-tick countdown now and
  sets it at each tick's end for the hero on foot, the driven bot, or the tower or bunker whose guns the
  player sits at, and not through the outer camera, a command view, a briefing or the fallen hero's
  camera. Looked out of, the hero in Tut_1's lake loses life on at least 23 of 24 ticks, where it lost
  on 1, and through the outer camera on 1 or 2; the totals are unchanged and only the step is finer
  ([28-chassis](evidence.md#when-the-picture-moves-between-steps),
  [24-motion](../24-motion/evidence/ground.md#water-and-lava-beds-kill)).

- **Q:** [M3] What holds a mover at a shut door the cell walk leaves out, and then `CBuilding`'s cell
  walk in the pair

  **A:** closed 2026-12-18, read and measured, **the engine wrong and fixed: the
  push-out holds it.** The doorway's conditional `0x20` does nothing for the pair: the walk tests a
  struck face's batch word for 8 alone (`Terrain.dll:0x1005b04e`), on the live word the face source
  answers (`AniMesh.dll:0x10013645`); the pair's filters leave out only batch 8 and `0x200`
  (`Control.dll:0x1001db1e`–`0x1001db48`); and the push-out takes the agent's nodes whole, asking
  `IsDoorOpen` of a door's (`AniMesh.dll:0x1000dd13`). Of the 356 door faces the walk leaves out, a
  1.59 m sphere stepped at each passes none: the 208 walls hold a walker, the 148 leaf tops, flagged
  floor, are passed by a walker's push-out and stood on by its ground contact, and all 356 hold a
  flyer. The pair now runs `CBuilding`'s cell walk against a building, its lists kept for each target
  and mesh and made again after a load; `the_push_out_holds_a_mover_at_a_shut_door_the_cell_walk_leaves_out`
  pins it, and `c04_m02s_enemy_defends…` went from 21.8 to 24.2 s. *Coordinator re-read*: the walk's
  `and edx, 8` and the filter's `or edi, 8`
  ([28-chassis](evidence.md#a-buildings-faces-are-met-cell-by-cell)).

- **Q:** [M4] Whether a block copy inside `Control.dll` sets the countdown that runs the player's own
  unit's life update and power tick every tick

  **A:** closed 2026-12-18, **none does**, a sweep with
  its control, and the engine right. Every one of `Control.dll`'s 277 `rep movs` and `rep stos` was
  followed to where its destination and count are made, and to the callers that pass the
  destination in: 23 inside the C runtime's own routines, 82 on stack frames (75 the function's
  own, 7 a caller's), 71 into a block `operator new` (`0x10032ded`) has just made, 41 into module
  statics (39 identity-matrix initialisers), 29 into the control system's own fields from `+0x100`
  on, 16 into list elements and 15 into other classes (the fight shield, the gun, the collision
  object, a 160-byte object). None lands on `+0xd0`–`+0xd7`, nor on that window shifted by any
  interface offset, the furthest `+0x10`–`+0x17`. *The control*: nine copies cover the window in
  their own pointer's terms, and each was placed by what the pointer is, as the gun's `+0x9c` or the
  motion body's `+0xb0`, the control system's `+0x264`. The game's 25 `memcpy` calls shift lists or
  fill buffers, and `memset` is called from the runtime alone. So the renders alone set the countdown,
  as the engine runs it ([28-chassis](evidence.md#when-the-picture-moves-between-steps)).

### Mission 04, *Teleport*

- **Q:** What the teleport's class-25 parts do with the power byte's state `0x20`, and its class-29 parts
  with 1.

  **A:** closed 2026-12-13. Both states had been read since 2026-10-31 and the line was stale; what
  was live is C02 M04's briefing at 49.5 s, and **the engine was wrong on all of it**. The "closed mast"
  is a head of its own, `u_mtp_def_a_01`, turning at 0.5 a second on a class-21 component and seen edge
  on, its blue the light of its two sparks, and the engine ran no controller of a part bolted to a
  building. The arch's pale face is `f_teleport_on`, on because **a briefing pauses the units alone**
  (`iron3d.dll:0x100a1cb8`, list 4), where docs/21 had every object. The orange glow is a lamp that day
  puts out: the sun's draw calls it day over a light of 1.1 (`Terrain.dll:0x1007e737`, `0x1009bb48`)
  and sends message 6 with 23 or 24 at each turn, which holds the 110 effects flagged `0x100` at time 0
  (`Effect.dll:0x10005c7d`–`0x10005ca3`). The coordinator set the engine beside the recording at 12 and
  49.5 s and they agree ([28-chassis](evidence.md#every-component-is-stepped-not-only-a-device),
  [21-briefing](../21-briefing/evidence.md#the-world-meanwhile),
  [11-effects](../11-effects/evidence/sprites.md#a-lamp-burns-by-night)).

## Readings since corrected

- **Q:** Whether a builder refuses a part its clan has not researched. The page had it *derived*, and what reads
  the tree's record (slot 26, `MisLoad.dll:0x10002aa0`) not read.

  **A:** closed 2026-12-29, from what other pages had read: the constructor lists a part only while its item is
  researched and in the tree ([38-designs](../38-designs/evidence.md#the-catalogue)), and a factory refuses a
  paid bot with any other part in it, though not a free one
  ([36-factory](../36-factory/evidence.md#what-the-start-refuses)).

- **Q:** What a control system of agent kind 10 is, whose tick skips the states and the devices both
  (`Control.dll:0x1000c294`).

  **A:** closed 2026-12-29, from what other pages had read: a tree's or a stone's, an object whose record carries
  the `STAT` tag (`AniMesh.dll:0x100031be`,
  [26-damage](../26-damage/evidence/life.md#vegetation-and-rock-carry-node-life)).

- **Was:** two calls through `+0x20` that pass 1 were put on a receiver that is the constant `0x99000000`
  (`iron3d.dll:0x100658e7`, `0x1008d8a7`).

  **Now:** 2026-12-28: they are on the display, whose `+0x20` answers its height. The 1 and the `0x99000000`
  belong to the next call, a fill
  ([What could call the setter](evidence.md#what-could-call-the-setter)).

- **Was:** the building meshes with cells hold 37901 faces a mover's segment does not pass, none of them
  two-sided, and the cell walk meets none on 360, 757 and 2729 of them from 0.25, 1 and 3 m.

  **Now:** 2026-12-20: 38129, with the pods' 228 canopy faces, which the engine had let a mover through; the
  walk misses 6 more at each distance
  ([A building's faces are met cell by cell](evidence.md#a-buildings-faces-are-met-cell-by-cell)).

- **Was:** the first search for what sets the two countdowns found no caller that could be put on an `IControl`.

  **Now:** 2026-12-15: the object's own render sets them. The search had missed the building's call, since
  `Terrain.dll` makes the field's address with an `add` and the search wanted a `lea`
  ([When the picture moves between steps](evidence.md#when-the-picture-moves-between-steps)).

- **Was:** `Behavior.dll:0x10035aa0` was a class's constructor, and `Control.dll:0x10027110` was listed among
  the constructors that write a field at `+0xd4`.

  **Now:** 2026-12-30: both are destructors. The first is the patrol task's, called by slot 1 of its table. The
  second is slot 0 of the turret component's table, and the turret's constructor is `0x10027050` alone. Neither
  finding they stood in changes
  ([What stops a tower's mast at the top](evidence.md#what-stops-a-towers-mast-at-the-top),
  [What could store to a countdown](evidence.md#what-could-store-to-a-countdown)).

- **Was:** the flag of a suspension, `0x1`, was on "the four belts of the M-42t and the L-42t".

  **Now:** 2026-12-30: on the M-42t's belts themselves, and on the L-42t's four nodes one above, which its belts
  hang from ([The class-3 records turn the wheels](evidence.md#the-class-3-records-turn-the-wheels)).

- **Was:** 86 of the 746 calls through `+0x20` push two words, or 84.

  **Now:** 2026-12-30: 80. The 86 had stopped the count at a conditional jump and at some fifteen instructions,
  which makes a two of a longer call; the 84 had counted past an unconditional jump, which adds four calls of the
  C runtime's ([What could call the setter](evidence.md#what-could-call-the-setter)).
