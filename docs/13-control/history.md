# History

## Closed on this page

- **Q:** What the game drives a dock's `f_recharge_*` glow with, whose own time mode is 0, a
  value set from outside

  **A:** **read**, and **measured**: nothing sets its time. A class-25
  part on the dock's node starts it looping and lets it fall back, on the word the place's
  byte sends it, and the same part runs a mine's and a storage's `f_recharge_b` and the
  main teleport's `f_teleport_on`
  ([A building's load group](evidence.md#a-buildings-load-group)).

- **Q:** Triple 5 (+68): multiplied into the spin integrator (`0x10014b15`); what it
  stands for

  **A:** **read**: how fast the hull rights itself
  ([24-motion](../24-motion/evidence/speed.md#the-hull-leans-and-rights-itself)).

- **Q:** Class 3's value 0 (0.5 on eight records), the camera's values 3–5, the
  hero's arms' values 1 and 4.

  **A:** **read**, with a control, and **measured**:
  all three are read by nothing, and the camera's three are 1, 150 and 1 on
  every one of the 61
  ([The values nothing reads](evidence.md#the-values-nothing-reads)).

- **Q:** The section-5 record's int 8 (`+0x20`): not read by the interpreter, the only
  code that walks the records; 1.0 as a float on the two `eng_rb_0?_snd`
  records.

  **A:** **read**, with a control, and **measured**: the interpreter's
  record cursor never reaches it, and 2923 of the 2925 records leave it zero
  ([The section-5 record](evidence.md#the-section-5-record)).

- **Q:** Which way a positive lean tips the model on screen.

  **A:** **read**: a
  positive pitch tips the nose down, a positive roll the top to the left and a
  positive yaw the nose to the left, since the rotation the turn triple builds
  is S . R . S with S = diag(1, 1, -1)
  ([above](evidence.md#the-lean-and-triple-6)).

- **Q:** What control message 7's arguments 0, 1 and 2 stand for, and so what byte 15
  and `+0x618` mean; no shipped record tests byte 15.

  **A:** **read**: argument 2
  says the object is not simulated here — `CreateMirror`, `AddNewMirror` and
  the queued `ChangeOwner` are what send it — and 0 and 1 hand it back
  ([Control message 7](evidence.md#control-message-7-says-who-simulates-the-object)).


  **Q:** Still open there: what separates 0 from 1, which `Control.dll` treats alike.

  **A:** **read**: 1 is the player here and 0 the AI. `Control.dll` treats them alike only in the
  base class's handler (`0x10007bdc`), which a round's alone reaches; every other control
  system's class takes the message at `0x100319ed` and sets the turret lock `+0x65c` for 1
  on a unit (`0x10031a38`). The Wizard keeps the argument as its mode (`Wizard.dll:
  0x10001ced`), which decides whether the unit's `.tbl` runs and whom the groups left at 0
  follow, and the behaviour leaving a mirror's 2 reloads its profile and orders only for 0
  (`Behavior.dll:0x10006297`). Only `iron3d.dll`'s take of a bot at level 0 or 1 and a
  tower's *Manual* send 1; `SetStateForGameObjects`, the one sender whose argument was not
  traced, is handed 0 or 2
  ([Control message 7](evidence.md#control-message-7-says-who-simulates-the-object)).

- **Q:** `IDeviceManager` ids 5 and 6: what the gun's `+0x174` (the round's property
  `0x35`) is.

  **A:** **read**: the damage of the last round the gun made, so the
  two ids answer the unit's **damage a second**
  ([14-controls](../14-controls/evidence.md#the-join-with-the-controller)).

- **Q:** Which axis of the frame action 4 builds about one direction, a point named three
  times, takes the direction, and how the other two are made.

  **A:** **read**, and
  **measured**: the first; the second is the direction's level perpendicular
  (−y, x, 0), or the x axis where the direction has no x and the y axis where it has
  no y, so a vertical direction never fails; the third is direction × second. 690
  records on 101 objects get such a frame, a unit long on all but the generator's
  ball's ([A frame about one direction](evidence.md#a-frame-about-one-direction)).

- **Q:** The height a live contact record holds at `+0x14` when the loader compares
  each state's last pose with it: the record is filled from the point's
  position at load (`0x1001a017`, copied in by `0x1001b6a0`), and which pose the
  mesh holds then is not read. The rest pose is assumed above.

  **A:** **read**, and
  **measured**: frame 0's. The pass poses the mesh itself before it reads the points,
  both pairs (0, 0) and time and weight 0 (`IAnimation` slots 26 and 25, at
  `0x10019e2c` and `0x10019e39`), and adds the root's frame-0 travel back (slot 32,
  `0x10019e54`), so no earlier pose enters. Frame 0 is the rest key of all 1845 nodes
  of the install's 435 meshes, and the same 1546 of 2633 contacts plant from either
  ([A footstep, end to end](evidence.md#a-footstep-end-to-end)).

## Closed from the queue

### Effects and sound

- **Q:** [M4] The life update's pace, every 218.75 to 281.25 ms, where the engine checked at every
  tick

  **A:** , half of the owner's two figures — closed 2026-12-05 with the wreck's burn (*Damage, sensors
  and ownership*), and the engine was wrong: every target's life update runs at the read pace, the
  wait 250 (`Control.dll:0x10042480`, written at `0x10006364`) less 31.25 plus a 16-bit draw of the
  shift register times 62.5/65536 (`0x1000c756`–`0x1000c7b5`), the ground's loss folded in, and the
  power tick right after it on the same seconds (`0x1000c7fd`); that the engine keeps the two on two
  clocks is the stand-in left. **This corrects docs/24**, which read `0x1003b378`'s 0.25 as a whole
  and had the spread 125 either side; re-read by the coordinator, and the hero's time to die in a bed
  is redone to about 0.45–1.0 s
  ([13-control](evidence.md#critical-damage-block-entries-6-and-7),
  [24-motion](../24-motion)).

### Motion, ground and controls

- **Q:** [M3] Which way across a slope the mode-2 brake acts, and which way a positive lean tips the
  model

  **A:** closed 2026-09-18: the brake acts **uphill, or exactly along the contour**, which is
  what the engine had but for the contour case, now included. The integrator builds C = up × N and
  D = W × up and skips on a negative D·C (`0x100156ae`–`0x10015799`); that dot is −(W·N) over x and
  y alone and (Nx, Ny) points downhill, so the sign does not depend on which way the global up
  points. The lean's sense falls out of the rotation itself: the turn triple goes to three
  axis-angle quaternions (`0x100141c0`) and `Ngi32.dll:0x10014450` builds not R but **S·R·S with
  S = diag(1, 1, −1)**, so **a positive pitch tips the nose down, a positive roll the top to the
  left, a positive yaw the nose to the left** — which is what the righting needs, since its settle
  angles are *added* to the spin at `0x10014b83` and could not otherwise converge. Every prose
  reading in the existing lean table survives: the flyers' `0x03` banks *into* a turn and the
  wheeled `0x83` leans *out* ([13-control](README.md), [24-motion](../24-motion)).

- **Q:** The remaining `.ctl` values

  **A:** closed 2026-09-20, **all four**, and three of them are
  negatives with controls.
  - **Class 3's value 0, the camera's 3–5 and the arms' 1 and 4 are read by nothing.** A value leaves a
    component only through vtable slot 4 (`0x10021d00`, `[this + 4*(id & 0xff) + 0x54]`); the camera
    class's constructor and all sixteen slots of its vtable touch that range only through the getter,
    and it asks *itself* for ids 0, 1 and 2 alone. Across fourteen modules ids 3/4/5 are pushed at 18
    sites — all radar, detect, shield, gun or the two `IDeviceManager` summaries, **none a camera** —
    against **100, 196 and 28** pushes for ids 0, 1 and 2, which is the control. *Measured*: all **61**
    cameras carry (0.1, 1000, 1.3, 1, 150, 1); class 3 is 72 records with value 0 at 0.5 on eight.
  - **The section-5 record's int 8 is read by nothing**: the interpreter `0x10002800` strides the
    records by 100 and reads `[esi]`, ints 1–2, `+0xc`, `+0x10`..`+0x1c`, `+0x24` and `+0x44`, while
    all three `[esi + 0x20]` follow an `add esi, 0x24` and address the member name. *Measured*: **2923
    of 2925 are zero**, the two others action-3 records naming `eng_rb_07_snd` and `eng_rb_08_snd`.
  - **Control message 7 says who simulates the object.** `0x10007bdc` sets `+0x618 = (arg == 2)`;
    argument 2 comes from `CreateMirror`, `AddNewMirror` and the queued `ChangeOwner`, and 0 and 1 from
    `LoadObject`, the owner-change handler and `iron3d.dll:0x10074ff0`. While the byte is set the
    ground contact does not lift, node damage is put back, and the camera makes no view unless the
    owner is a building. **Still open: what separates argument 0 from 1** — `Control.dll` treats them
    alike. *Corrected 2026-12-15 by the twenty-first round*: only a round's control system, the base
    class, treats them alike; every other kind's sets its turret lock for 1 on a unit and clears it for
    0 (`0x10031a38`–`0x10031a4b`), so 1 hands an object to the player and 0 to the AI.
  - **`IDeviceManager` ids 5 and 6 are the unit's damage a second**: the sum over class-2 components of
    `+0x174 × 1000 ÷ max(1, value 3)`. `+0x174` has two writers — the constructor zeroes it, and the
    round-creating routine stores the new round's property `0x35`, the nodes' hit points plus their
    explosions' damage — so **a gun that has not fired answers 0**, and a salvo counts one round.

    The engine had none of these wrong ([13-control](README.md),
    [14-controls](../14-controls/)).

- **Q:** Which axis of a frame about one control point takes the point's direction

  **A:** raised and
  closed 2026-10-01, **read** and **measured**. `Control.dll:0x10003ef0` writes the matrix's axes as
  **the direction, its side, direction × side**, so the direction is the first axis. The side is the
  level perpendicular (−y, x, 0); where x is exactly 0 it is the x axis, and where y is and x is not,
  the y axis (`0x10003f65`–`0x10003fa8`), so a vertical direction never degenerates. 690 load-group
  action-4 records on 101 objects name one point three times; the direction is a unit long on 689,
  and the one other is `fr_l_gener`'s `Sign_Type1`, (0, 0, 8.98)
  ([13-control](README.md)).

- **Q:** **What separates control message 7's argument 0 from 1**, which `Control.dll` treats alike.

  **A:** closed 2026-12-15, read, the engine right. Only a round's control system treats them alike.
  `LoadControlSystem` (`0x10032290`) gives a round, agent kind 9, the base class and every other kind
  the derived one, whose slot 2 (`0x100314f0`) takes messages 4 and 7 itself: its handler writes the
  same `+0x618` and `+0x61c` and then sets the turret lock `+0x65c`, property 179, to 1 for argument 1 on
  a unit and to 0 otherwise (`0x10031a38`–`0x10031a4b`, re-read by the coordinator), clearing the strafe
  angle for both. So **1 hands an object to the player and 0 to the AI**. Outside: the Wizard keeps the
  argument as its mode unless it is 2 (`Wizard.dll:0x10001ced`) and runs the unit's `.tbl` only in mode
  1 (`0x10001ca2`); the behaviour tells 0 from 1 only leaving a mirror's 2, where 0 alone reloads the
  profile (`Behavior.dll:0x10006297`). The one untraced sender (`World3D.dll:0x10005e34`) is in the
  export `SetStateForGameObjects`, handed 0 as a level starts (`iron3d.dll:0x100a3cd2`) and from two
  network paths, 2 at `0x10008e5a`; the control, the same push-pair search for message 12, finds its
  sends ([13-control](evidence.md#control-message-7-says-who-simulates-the-object)).

- **Q:** [M7] Which pose the mesh holds when the loader compares a state's last pose with a contact's
  height.

  **A:** closed 2026-12-15, read and measured, **the stand-in made no difference**. The attach
  poses the mesh itself before it reads a point: both frame pairs to (0, 0) through `IAnimation` slot
  26 (`AniMesh.dll:0x100058f0`, at `Control.dll:0x10019e2c`), time and weight to 0 through slot 25
  (`0x10005890`, at `0x10019e39`), and the root's frame-0 travel added back through slot 32
  (`0x10005df0`, at `0x10019e54`), before `0x1001b6a0` copies the record in (at `0x1001a07a`). Frame 0 is
  the rest key of all 1845 nodes of the install's 435 meshes, and over the 98 controllers `objects.rlb`
  pairs with a mesh and control points the same 1546 of 2633 contacts plant from either. The engine
  now poses frame 0 by name, pinned by an install test, and the row is gone
  ([13-control](evidence.md#a-footstep-end-to-end)).

### Turrets, weapons and camera

- **Q:** [M13] A repair system the wreck's burn switched off, once its object recovers

  **A:** closed
  2026-12-18, **read**, and *measured*: **it stays off past the recovery until a task starts and the
  next repair decision asks for it.** The device manager's latch `+0xaf` (the behaviour's `+0x47f`)
  has two writers, the constructor's 0 (`Behavior.dll:0x100037c8`) and the sender itself
  (`0x10019a9b`), and nothing writes a word over `+0x47c`–`+0x47f`. The sender's three callers are
  the repair decision's on and off (`0x10017cfc`, `0x10017d3e`) and `MTaskStack::StartTask`, which
  sends off at every task's start (`0x10034976`). Nothing else reaches the device: entry 7 is action
  19 on all 42 of its records in the 32 controllers that set it, and entry 6 action 18 on 42
  (*measured*), and a dock's gain is property `0x31` on the life system. The engine let the repair
  run on its latch again; a robot keeps its repair systems' own state apart from the latch now,
  cleared by the burn ([13-control](evidence.md#critical-damage-block-entries-6-and-7),
  [26-damage](../26-damage/evidence/life.md#repair-a-units-own-repair-unit-switched-on-and-off)).
  *Coordinator re-read*: the two writers and the call at `0x10034976`.

### Mission 02, *The Constructor*

- **Q:** [M14] Where the node matrix an action-3 effect takes as its frame (`Effect.dll:0x1000625a`, property 2) comes from.

  **A:** closed 2026-09-21: `IAnimation` (interface `0xb`) slot 4 asked with 2 (`AniMesh.dll:0x10005320`) returns the node's `+0x20`, the world matrix the pose walk builds — the object's world matrix times the node's chain of keyed poses. So **the game plays a door's sound at the node's origin**, 30.8 m from the three factories' side doors and more than 10 m off on 68 of the 112, and all but inaudible in the doorway. The engine had moved it to the level-0 sphere's centre and now follows the read; its audio install test is inverted to pin that. The sibling row, the matrix `AniMesh` slot `0x10` hands the effect manager for a beam's muzzle, closes with it: node 0's world pose was right ([13-control](evidence.md#a-buildings-load-group)).

### Mission 03, *The Field Base*

- **Q:** What component property `0x200` is (taken to be the door's node: all 56 door components' nodes match their channels').

  **A:** closed 2026-09-29: **the component's node, for every class**. The opener walks the control system's own `IDeviceManager` (interface `0x204`, kept at `+0x38`, `Control.dll:0x10007972`): slot 3 the count (`0x10008830`), slot 8 the class word (`0x1002c390`), and slot 6 (`0x1002bb40`) answers `0x200` at `0x1002bc1f` with the component's `+4` and no class test — the `.ctl` record's node. The control: the weighing asks the same slot for `0x200` and then `0x100` and uses the first answer as a node index (`0x1000fbf5`–`0x1000fc31`). It is neither `IAnimation` slot 8's modes `0x200`/`0x201` nor contact flag `0x200`. The engine's `Building::shot` already matched the component's node ([13-control](evidence.md#the-component-record)).

### Mission 04, *Teleport*

- **Q:** [M14] What the game drives a dock's `f_recharge_*` glow with, whose own time mode is 0, a value set from outside.

  **A:** closed 2026-10-31, read and measured, the recording fitting and not timing it: **nothing sets its time; a class-25 part starts it and lets it fall back.** All 24 class-25 records, on 18 buildings, hold one action 10 in mode 2 and one action 11 on one effect, `f_recharge_r` on 15, `f_recharge_b` on 6 and `f_teleport_on` on 3, all 3 s and ping-pong. Each place's tick sets a byte on an occupant it serves (`Behavior.dll:0x10019348`, `0x1001950f`, `0x10019646`), and on a change it sends `0x20` or 0 to the item on the place's node (`0x10019772`–`0x10019814`); 15 of 16 docks and all 6 ore places name theirs, 23 of the 24 items sit on a place's node. Action 11 (`Effect.dll:0x10007b40`, `0x10008134`) drops the effect back at the first update past the end its start set, so inside 3 s the sweep finishes and after it the glow stops mid-sweep. *Seen*: the Small Bunker's dock in Part 6 flashes six times between 28:26.1 and 28:29.7. The engine had looping right and the rest wrong, and never ran the blue fields or the teleport's ([13-control](evidence.md#a-buildings-load-group)).

- **Q:** What an action 11 on the 26 `bases.rlb` dust records and 2 `animals.rlb` records does in the
  engine.

  **A:** closed 2026-12-13, read and measured: nothing, since it ran no unit's load group but the
  hero's, and now runs every chassis's, turret's and gun's. All 52 of the install's action-11 records
  are placed: 24 a class-25 part's stop, 22 a ground surface's entry, 4 the landed contacts of `r_b_01`,
  2 the animals' spit — so 22 of the 26 are dust and not all. The flicker came of a test that set a
  machine down on every tick; a transport's starts stand at least 19 s apart. **Not confirmed by any
  frame** ([13-control](evidence.md#who-runs-an-action-11)).

## Readings since corrected

- **Was:** the 84 bytes after the 128-byte frame are a trailer, or padding, and the body is a run of 156-byte
  records.

  **Now:** 2026-09-11: the loader copies the 84 bytes into the object, 21 group indices, and reads section 5
  after them; a body of 156-byte records is section 1 with no conditions
  ([The sections](evidence.md#the-sections)).

- **Was:** a section-5 record is its two names with the nine `int32` after them, three of the nine reading as
  ASCII on 41 records.

  **Now:** 2026-09-11: the nine ints come first and the name pair follows; walking the sections showed it
  ([The section-5 record](evidence.md#the-section-5-record)).

- **Was:** the names of the file's fields would come from the object's property interface.

  **Now:** 2026-09-11: it reaches three of the block's fields, through six of its 180 ids
  ([The property interface](evidence.md#the-property-interface-is-not-where-the-names-are)).

- **Was:** the three components of a triple may be `IControl`'s *tang*, *norm* and *world*; the int at +104 may
  be `SetControlCalculationMode`'s mode; the two triples of a whole turn may be `SetNormAngle`'s and
  `SetStrafeAngle`'s. None was proved, and the mapping was to come from `AniMesh.dll`.

  **Now:** 2026-09-13: the triples are per axis and are named by what `Control.dll` does with them, +56 a turn
  rate and +80 the most the body leans, and +104 says what slopes do. 2026-12-18:
  `SetControlCalculationMode` starts a countdown and touches no field of the file
  ([`IControl`](evidence.md#icontrol-named-by-the-people-who-wrote-it)).

- **Was:** the 0.6 in the flying camera's fourth triple is a pitch limit.

  **Now:** 2026-09-13: the triple is a turn rate, so it is a slow turn about one axis
  ([What the numbers look like](evidence.md#what-the-numbers-look-like)).

- **Was:** the float at +124 is no parameter, since the program writes it as it runs; and a list of the block's
  slots was given as never touched.

  **Now:** 2026-09-13: +124 is the payload, and the writes are to the live copy. The list had followed one
  pointer and plain displacements only, where the motion body steps through the block with two pointers of its
  own ([What reads the block](evidence.md#what-reads-the-block)).

- **Was:** a 16-way jump table in `Control.dll` is the controller's `MCMD_` dispatch; the control system's six
  vtables are `0x1003d198` at +0x14 and its neighbours; the 36-byte stride in the loader was matched against
  the reference record.

  **Now:** 2026-09-13: the table is `IDeviceManager`'s slot 4, a getter by id, those six vtables are a second
  class's, and the stride is the control point's
  ([What the loader is handed](evidence.md#what-the-loader-is-handed)).

- **Was:** which contacts plant a foot is worked out as each state is taken.

  **Now:** 2026-12-13: it is worked out once for every state, as the machine is attached
  ([A footstep, end to end](evidence.md#a-footstep-end-to-end)).

- **Was:** the load group run at `0x10009408` is the building's.

  **Now:** 2026-12-13: it is the run of a part as it is merged; the control system's own is at `0x10007bae`
  ([Every part bolted to it runs its own](evidence.md#every-part-bolted-to-it-runs-its-own)).

- **Was:** 2026-11-10: that a loss of life sets the control system's byte `+0x598`, the burn's own loss among
  them, is *inferred*.

  **Now:** 2026-12-05: it is *read*: the node update sets it whenever it changes a node's life
  ([When the life update runs](evidence.md#when-the-life-update-runs)).

- **Was:** `0x10007bdc` is where every object takes control message 7, and the `+0x50` it tests is the current
  state.

  **Now:** 2026-12-15: it is a round's alone, every other object taking the message at `0x100319ed`, and
  `+0x50` is the agent kind the control system was loaded with
  ([Control message 7](evidence.md#control-message-7-says-who-simulates-the-object)).

- **Was:** the parameter block's defaults were cited at `Control.dll:0x10006689`, and the two writes of the
  live payload to the integrator at `0x1000f412`. Both lie inside instructions of static initialisers that
  touch neither.

  **Now:** 2026-12-29: the control system's constructor writes the defaults (`0x10006f65`–`0x1000700f`), and
  the weigh routine the payload (`0x1000fae9`, `0x1000fc85`)
  ([What reads the block](evidence.md#what-reads-the-block)).
