# History

## Closed on this page

- **Q:** Whether a target the hero's AI set before the player took over survives
  into first-person play.

  **A:** Moot: the player's target list sets the turret's
  target whenever the player's target changes
  ([The player's target reaches the turret](evidence/rounds.md#the-players-target-reaches-the-turret)).

- **Q:** Whether the landscape is one of the objects IWorld slot 7 walks, so that the
  sight ray converges on the ground and not only on objects.

  **A:** **Answered**: it
  is the **root** the walk starts from, class 1, and its interface `0x18` slot 6
  is `GetFirstIntersectedFace`; the ray excludes no face, so unlike a round it
  stops on a lake's surface
  ([Where the round leaves, and which way](evidence/firing.md#where-the-round-leaves-and-which-way)).

- **Q:** The vector a falling round's mount solves for.

  **A:** The traced point less
  `TurretCenter`'s position; a turret in `CIS_MANUALCONTROL` gets no lift and its
  gun is ready. `TurretCenter`'s vector is (0, −1, 0) on node 0 in 57 of 59 turret
  `.cpt`, so on an upright turret the lift is upward (*measured*).

  **Q:** Still open: how
  a lobbed round's gun fitted as a part on a turret with no follower channel, the
  Small Bunker's `e_gun_fc_08` on `e_bnt_lt_01`, is raised; the gun's gate (report
  7, `0x10029d27`, `0x10029e37`) refuses a target past value 8, `.ctl` `+108`.

  **A:** **The case does not arise**: a gun fitted as a part brings its own follower, so
  the Small Bunker's flamers are mounted and lifted like any other, and of the 19
  shipped guns that do hang on no follower none fires a lobbed round
  ([A gun with no follower is ready from birth](evidence/firing.md#a-gun-with-no-follower-is-ready-from-birth)).
  Report 7 is two refusals, not one: `0x10029d27` is the ready byte and
  `0x10029e37` the range, which is value 8, the round's `.ctl` `+108`, already read
  in [A guided gun waits for a lock](evidence/rounds.md#a-guided-gun-waits-for-a-lock).

- **Q:** `e_gun_bl_03` and `e_gun_tl_02` carry a follower and no gun. The turret's
  takt reads the paired gun without a check, so either they are never fitted or
  the follower pairs with a later part's gun

  **A:** **measured**: never fitted, and
  absent from every research tree and from `objects.dlb`
  ([The two guns nothing carries](evidence/guns.md#the-two-guns-nothing-carries)).

- **Q:** The fight module's two aim factors (interface `0x202` slot 10), and what
  tasks 2, 3 and 5 are.

  **A:** Answered: `1 − θ × d ÷ R` from the turret's aim stage
  and the gun's report; the tasks are go, attack and search
  ([How the AI fires](evidence/ai-fire.md#how-the-ai-fires)).

- **Q:** Which of a turret's guns lends its round speed as the lead (the turret
  record's `+0x1c`), what `MBehaviour+0x614` measures against the 0.5 of the
  threshold, and the target id's nibble 3 that frees the winged SSMs.

  **A:** All
  three answered. The lead is **the fastest** gun's: the refresh keeps the index
  of the strictly greatest round speed and a standalone picker over the same
  field (`0x1001bb30`) is dead code
  ([The lead is the turret's fastest gun](evidence/ai-fire.md#the-lead-is-the-turrets-fastest-gun)).
  `+0x614` is the unit's **live forward top speed**, so the bar is 0.5 m/s, and
  19 shipped assemblies — the fixed towers and the targets — are authored under
  it ([How the AI fires](evidence/ai-fire.md#how-the-ai-fires)). The nibble is the object
  id's **class**, 3 being a building and 4 a unit, so a winged SSM is held for
  buildings ([above](evidence/ai-fire.md#how-the-ai-fires)). Class 2, the one bit an outer
  camera's query drops from a round's, is an agent loaded from a `WPNS` record,
  and no object of the shipped game is one
  ([30-turrets](../30-turrets/evidence.md#what-the-outer-cameras-line-meets)).

- **Q:** Which fight-module bar a building's guns must clear. With the walker's 0.85
  the Small Bunker's flamers only fire at a unit close to its own ground level,
  never at hovering flyers, so the warbots do the fighting.

  **A:** **Read**: a
  building takes 0.85 by its Type, as a machine at 0.5 m/s or more does, while a
  flyer and anything slower, the fixed towers among them, take 0.45. The premise
  was wrong: the bunker's flame scores 1 at any height, its round's bit 8
  returning before the target's motion is looked at (`0x1001ba00`), so with its turret settled it
  passes 0.85 on a flyer 15 m up as on a walker, and the engine's bunker fires 6
  flames in 6 s on a flyer hovering 80 m out
  ([How the AI fires](evidence/ai-fire.md#how-the-ai-fires)).

- **Q:** The order record whose `+0x30` id lets the go, attack and search tasks fire
  without aim (`0x10014bd0`); whether a self-given attack carries one; and
  the height term in the distance score.

  **A:** **Read**. The record is no order's but the
  unit's own state, and the id is the building it stands on, so an order's attack
  and a self-given one are alike: free on a building, by the score in the open.


  **Q:** The height is the firing unit's origin's above its target's, so firing down
  loses score.

  **A:** There is no height term: the slot is written over with √3 times the target's
  speed across the line (`0x10024422`), so a target that crosses scores less
  ([How the AI fires](evidence/ai-fire.md#how-the-ai-fires)).

- **Q:** Why C03 M03's Light Tower waits for 121 m.

  **A:** **Read** and **measured**: the hero runs across its
  line at 5 to 14 m/s until 566.9 s, and its score, which that lowers, first passes 0.85 as he
  turns in ([How far a gun tower fires](evidence/ai-fire.md#how-far-a-gun-tower-fires)).

- **Q:** What the AI's clear line is (`0x10025c60`, `0x10024981`): its two ends, the
  query, whether striking the target counts as clear, and whether a guided or a
  lobbed round asks it at all.

  **A:** **Read**, and **measured** on C03 M02. One line
  a pass for the whole unit, from the own sphere of the node its first turret
  sits on, 0.7 of the radius out, to the own sphere of the **part of the target
  it aims at**, the whole radius short; through `IWorld` slot 12 with its own
  and the target's ids left out, over the landscape, buildings and scenery and
  no unit (`[0x40a, 0, 0, 0, 0, 8, 0, 0]`); and then, as a sphere of 0.5, past
  every unit of its own owner. `0x10025c60` is that last sweep, not the line. No
  round's flags are asked. The part is the heaviest live device by class, a
  deflector on 435 of the 458 assemblies, and on the Small Bunker it stands on
  the roof: the line to it clears 423 m off where a line to the bunker's origin
  clears at 106
  ([The part the AI aims at](evidence/ai-fire.md#the-part-the-ai-aims-at),
  [The line every gun waits on](evidence/ai-fire.md#the-line-every-gun-waits-on)).
  Still open:
  -

  **Q:** whether a building's mesh agent, which hangs on `CBuilding`, answers the
    same id as the building, so that leaving the target's id out leaves its
    faces out

  **A:** **read**, as the same object. `CBuilding` slot 9 is its agent's
    slot 9, through `+0x30` (`Terrain.dll:0x100573f0`), so the two cannot differ; the
    world tree holds the `CBuilding`, whose slot 11 answers 3 (`0x10057da0`) and whose
    interface `0x18` is its stand-in for the mesh (`0x10057c20`), and its children,
    slot 15, are its agent's (`0x10056ae0`): the units standing on it, class 4, which
    the query's mask does not ask. So the id leaves its faces out and nothing else
    of it comes in, and **openparkan, which leaves the whole target out, has it
    right**;
  -

  **Q:** that the landscape's slot-4 record's `+0x3c`, which its slot 5 compacts
    into the word the 20 m exception reads, is the file's face dword

  **A:** **read**.
    The query answers `this + 0x18` (`Terrain.dll:0x1001b0f5`, vtable `0x1009a3c4`
    slot 4, `0x1001a470`), and stores the face record's first dword at `this + 0x54`
    (`0x1001a52f`–`0x1001a531`), which is that record's `+0x3c`. So word `0x20` is
    the flags word's `0x80`, which 0 of the 275882 faces carry, and **the 20 m
    exception never fires on shipped ground**; the same scan finds 6102 with
    `0x2000`. openparkan asks a mesh's triangle flags only, and has it right;
  -

  **Q:** the 25 to 50 m between openparkan's first launch on C03 M02, 414 m off, and
    the recording's, 365 to 390 m (*derived*)

  **A:** **there were none**. *Seen*, the pair
    leaves about 405 m off and strikes 9.7 s later, the raider about 290 m off; the
    derivation had the missile's speed and the raider's wrong. The read's launch is
    spread by its waits, 410 to 432 m over 24 draws.

  **Q:** A strike lands 272 to 293 m off on 29 of
    32, once a round is held to its top speed.

  **A:** **No round is held to it**: a missile leaves at
    its shooter's velocity and thrusts to its top, and the first pair lands on 8 of 24 draws,
    the raider 270 to 289 m off on 7, and meets the rise on 16
    ([What the recording has of the raid](evidence/ai-fire.md#the-line-every-gun-waits-on)).


  **Q:** Still open: **whether the game's raider tops the rise swinging off its aim**, as
    openparkan's does on those 16

  **A:** **it swings, and has come round by the launch** (*seen*
    2026-12-18): on the bunker's target panel the raider's hull stands 40° to 60° across its
    turret to 823.9 s and within about 10° of its aim from 824.3 s, and the pair leaves at 824.5 s.
    Not the turret's doing: the angle routine `0x10026e20`, read 2026-12-18, leaves every one of
    24 draws as it was.

  **Q:** Still open: **why openparkan's raider is still 43° off as its first pair
    leaves** — where it tops the rise against its launch, or how fast its hull comes round, its
    path's and its drive's

  **A:** **its swing is not late, its launch is early** (*measured*
    2026-12-18, the engine played a tenth of a second at a time over seven draws of the walker's
    search): on six the hull swings from 43° off to 8° at its path's corner between 418 and 413 m,
    in 0.3 to 0.4 s, where the recording's swings in 0.4 s between about 413 and 408 m to 3° to
    6°, and on those six the first leaves at 417.8 to 419.3 m, as the swing begins; on the seventh
    it leaves at 434.3 m with the hull still 43° off.

  **Q:** Still open: what holds the game's launch to
    405 m, 18 m after the line clears, where the read's waits let the engine's go 410 to 434 m off
    on every draw measured; and the recording's one raid is the only one found

  **A:** **nothing the
    engine shortens: the launchers' timers** (*measured* 2026-12-20). The seven draws stepped the
    walker's search and left the behaviour's stream where it was, so every one drew the same two
    launcher waits, 1,435 and 1,579 ms. Over 24 draws of the stream, the raider's own 0 to 23 steps
    on, the 7 s lock runs out 433.0 to 444.0 m off, the waits are drawn there, and the first
    leaves 404.5 to 438.8 m off: on 7 of the 24 after the hull has come round, 404.5 to 415.1 m
    off with it 0.7° to 10.6° off its aim, one at 404.5 m and 10.1° off as the recording's; on the
    other 17 at 412.7 to 438.8 m, 14° to 45° off. The recording's one raid lies in the read's span
    ([The first pair and the raider's swing](evidence/ai-fire.md#the-line-every-gun-waits-on)).

- **Q:** Whether a guided round's velocity turns with it, or lags its heading with thrust pulling
  it round.

  **A:** **Read**: it turns with it. The steering is a spin (`IControl` slot 4,
  `0x1000cea8`), the velocity is kept in the round's frame (`+0x1c8`), and each step turns it
  into the world by the frame it starts with and then turns the frame (`0x10005370`,
  `0x10014610`, `0x10014e43`). openparkan's stand-in had it so
  ([Guided rounds differ in how hard they steer](evidence/rounds.md#guided-rounds-differ-in-how-hard-they-steer)).
  Read with it: a missile thrusts from its shooter's velocity, and nothing holds any round to
  its top speed ([The round's start](evidence/firing.md#the-rounds-start)).

- **Q:** The turret's property `0xf00` (`Control.dll:0x10028bb0`), the share of its aim
  the turret factor's *θ* takes at stage 1, and the gun's report codes 2 to 8:
  openparkan stands a settled turret and a run-out lock in for them

  **A:** **read**:
  the property is 1 − the greater of the channels' gaps, doubled for a wrapping
  yaw, × 1.1 and held to 1
  ([30-turrets](../30-turrets/evidence.md#what-a-trace-does-with-the-point)), and any
  report but 0 and 1 is π ([How the AI fires](evidence/ai-fire.md#how-the-ai-fires)). openparkan
  takes both.

  **Q:** Where the takt stores each code stays
  [35-hud](../35-hud/evidence/cockpit.md#the-weapons-list)'s stand-in: the word is
  worked out from the gun's state now.

  **A:** **Read** 2026-12-18: the fire routine stores each
  where it decides and the word holds while the gun sleeps, slot 3 storing 3 on a new state
  word and 2 on a reset ([Where the takt stores the report](evidence/firing.md#where-the-takt-stores-the-report));
  openparkan stores them so.

- **Q:** A seeker's value 2: read by nothing found.

  **A:** Answered: it is the gun's lock
  ([A guided gun waits for a lock](evidence/rounds.md#a-guided-gun-waits-for-a-lock)).

- **Q:** What an AI turret's state word is while it fights.

  **A:** `0x400`, set on every
  aiming pass,

  **Q:** so its unguided guns keep the target and the range gate

  **A:** but only after the
  target is handed over.

  **Q:** Whether the relink runs between that set and the gun's shot was not
  followed.

  **A:** **Read** 2026-12-28: it runs before the set, but a unit's turret is in `0x400` from the bind of its
  record on, so its unguided guns have their gate from the first target; a building's from the second
  ([How the AI fires](evidence/ai-fire.md#how-the-ai-fires)).

- **Q:** Whether a turret whose unit has lost its target follows the target itself or the place it was last in reach.

  **A:** **Read**, and **measured** in an emulator (2026-12-28): the target itself, live and led. It keeps no place
  ([A turret follows the target its unit has lost](evidence/ai-fire.md#a-turret-follows-the-target-its-unit-has-lost)).
  The recordings favour it and cannot settle it alone: no passage found has 25° between the two with the unit on
  the target panel.

- **Q:** Which matrix `AniMesh` interface `0xb` slot `0x10` hands the effect manager for
  its argument 2, with which the manager keeps a beam's muzzle on the shooter's
  node 0 and carries it back into the world each tick
  ([A beam outlives its round](evidence/rounds.md#a-beam-outlives-its-round)).
  That it is the node's world matrix is *derived* from the point going both ways
  through it.

  **A:** **read**: the node record's `+0x20`, the object's world matrix
  times the node's chain of keyed poses as the pose walk builds it
  (`AniMesh.dll:0x10005320`,
  [13-control](../13-control/evidence.md#a-buildings-load-group)).

## Closed from the queue

### Effects and sound

- **Q:** Why a cannon's shot shows no smoke from the driver's seat (C04 M01, "Let's Play - Parkan: Iron
  Strategy, Part 8 "Brute Force"", Q5lESz4E-dw, 4:54.5 and 11:44.2)

  **A:** raised and closed
  2026-12-23, *read*, *measured* and *seen*: the gun has a clip. A fitted clip re-parses the gun's
  device from its own record, which becomes the device's record pointer (`Control.dll:0x10021d61`),
  and a shot runs the group *that* record names at `+0xc` (`0x1002a23c`); all 58 clips name none.
  So 113 of the shipped fittings of a cannon or a howitzer never make the smoke their own controller
  holds, whoever looks at them, and the 32 that take no clip should. It was not the camera's own
  unit, a start the effect waits for, nor its size, the three ways the question had
  ([29-weapons](README.md)). The same record gives the gun its rounds, which openparkan had
  wrong with it.

- **Q:** **Lasers, Tesla guns and flamers fired by any unit but the hero, and by towers, make no shot
  sound.**

  **A:** closed 2026-12-18: **already in the engine**, and stale from the day it was queued. The
  line was raised in the eighteenth round's record (`36bcffc`, 2026-12-13 14:12); `6bfb65b`, at 17:47
  the same day, has `robot::gun_part_effects` make a fitted gun's action-3 effects on a node as well as
  action 4's on points, so the 14 lasers', 4 tasers' and 5 flame throwers' reports, their only sound,
  are made by the load group and started by the shot group, a laser heard twice a shot 0.38 s apart, as
  the let's play's 21 pairs of `gun_las_01.wav`, 0.37 to 0.40 s apart in Parts 2 and 4, have it. A
  tower's gun is a fitted part as a warbot's is, and goes the same way. Whether the game plays the
  mode-1 sounds once as a mission opens, which the line left open, the engine answers *no* from the
  recordings, none of which has one at its start: the load group's run is taken to be over behind the
  loading screen (`GUN_EFFECTS_MADE_BEFORE_MS`, 1 s), *seen* and not read
  ([29-weapons](evidence/firing.md#what-a-shot-plays)).

### Turrets, weapons and camera

- **Q:** [M4] Whether the landscape is among the objects the sight ray walks

  **A:** closed 2026-09-18:
  **it is, and it is walked first**, because the world's root object *is* the landscape.
  `CLightning::Init` fetches the root through slot `0x30`, reads its class through the same slot
  `0x2c` the walk uses, and panics *"Root object is not a landscape"* unless the class is 1
  (`Terrain.dll:0x10071c44`, read out here verbatim); the walk admits `1 << class` against the
  query's mask through the table at `0x1009a5f0`, and the sight's `0xfff`, a round's `0x41e` and the
  camera's `0x41a` all carry bit 1. The landscape answers interface `0x18`, whose slot 6 is
  `GetFirstIntersectedFace`. The control is that the same enumeration finds the child lists the walk
  descends into (`0x100254e4`, `0x10025520`). A correction falls out with it: the sight's query
  excludes **nothing** (`0x1002a68e`, zeroed at `0x1002a6c1`), so unlike a round it **stops on a
  lake's surface**. The engine had given the sight ray the round's water-excluding index; fixed and
  tested ([29-weapons](README.md)).

- **Q:** [M4] What a falling round's mount solves for with no target, which way its lift turns on a
  hung turret, and whether a player's turret is in `CIS_MANUALCONTROL`.

  **A:** closed 2026-09-19; the
  headline was **stale** (the traced point less `TurretCenter`'s position; a manual turret gets no lift
  and its gun is ready) and the remainder is now read — **on a false premise**. A gun with no mount
  keeps the **1** its constructor writes into `+0x118` (`Control.dll:0x100295b3`), the mount step being
  the only other writer, so it is ready for good and never lifted. But **the Small Bunker is not an
  example**: `e_bnt_lt_01` has no follower channel of its own, yet each `e_gun_fc_08` bolted to it
  **brings its own** (node 2, flags `0x8`), and a fitted part's follower joins the turret's list at load
  (`0x10009120`) — so the bunker's flamers are mounted and lifted like any other lobbing gun.
  *Measured* over the 458 assemblies: **1,015 followers against 1,034 guns**, and the **19** assemblies
  that fit more guns than followers are three animals' own guns, six guns filling a builder's battle
  slot and ten second beams of a builder module — **every one of the 19 fires a mode-0 round**, so no
  lobbing gun is ever left unmounted. Report 7 is **two** refusals, not one: the ready byte
  (`0x10029d27`) and the range (`0x10029e37`), whose value 8 is the round's `.ctl` +108, already read
  ([29-weapons](README.md)).

- **Q:** [M4] Whether an AI-set target survives the player taking over, and what sets the hero's
  target field (`+0x38`).

  **A:** this line was **stale**: an earlier round made it moot and this file was
  never ticked. The player's target list sets the turret's target whenever the player's target changes,
  so there is nothing for an AI-set target to survive into
  ([29-weapons](evidence/rounds.md#the-players-target-reaches-the-turret)).

- **Q:** [M4] How a gun's capacitor refills (the power tick)

  **A:** closed 2026-09-18: **by the power
  tick alone, 250 ± 31 ms** (`0x1000c756`), the same tick a building runs, out of the carrier's
  batteries. Slot 5 asks for `power × dt` plus `value 1 − charge` and slot 6 banks `level × ask −
  power × dt` (`0x10029a40`, `0x10029a90`); nothing else writes the charge but the parse, a shot and
  a dock's rearm. *Measured*: **all 158 shipped class-2/30 components have `power` = 0**, so the ask
  is the lack exactly and a full tick refills outright; capacitors run 0.1 to 6400 over 133 records,
  and **every one of the 153 with a shot energy holds at least two shots** (2.00 on `e_gun_bl_17` to
  6666.67 on `e_tur_bt_11`), so no gun is ever stopped by charge on a single shot — only on
  sustained fire, at 0.04 to 31.22 a second against a bot battery's 5 to 34.5. The engine was
  already right for a unit with a battery; the stand-in only ever covered a *building's* guns and
  now says so. A neighbouring claim is **corrected**: the charge level of a gun with no capacity is
  set by **nothing**, not by a shot — all three writers of `+0x4c` sit behind a `value 1 > 0` gate,
  so the five such components keep the 0 their constructor leaves
  ([29-weapons](README.md)).

- **Q:** `e_gun_bl_03` and `e_gun_tl_02` carry a follower and no gun: are they never fitted, or does it
  pair with a later gun?

  **A:** closed 2026-09-18: never fitted. Both are on 0 of the 458 assemblies and are
  two of the four `e_gun_*` absent from the 395-entry part list every `.trf` carries and from
  `objects.dlb`; the install names them nowhere but `objects.rlb`. Their controllers hold one channel and
  no components, and their `.cpt` is empty, so there is no muzzle either. Over all 458 assemblies no
  follower is left without a gun ([29-weapons](README.md)).

- **Q:** The AI fight module

  **A:** closed 2026-09-19; its two aim factors and tasks 2, 3 and 5 were
  **stale** (`1 − θ × d ÷ R`; go, attack and search). **The lead is the turret's fastest gun.** The
  turret record's `+0x1c` is an index into its own list of 88-byte gun records, and the refresh
  (`0x1001c1a0`) zeroes it and keeps the index whose gun record `+0x14` — property `0x54`, the round's
  top speed — is **strictly greatest** (`0x1001c37d`–`0x1001c398`, re-derived by the coordinator), so
  ties keep the first fitted; a third copy of the loop at `0x1001bb30` is dead code, with no call, no
  jump and no vtable entry in the module. *Measured* over the 458 assemblies: 407 turret records, 312
  with two guns or more, **160 carrying guns of differing round speeds**, 85 where the fastest is not
  the first fitted, and **91 led by a 10,000 m/s beam** — which is no lead at all, so the missiles
  beside a laser are fired at where the target stands. **`MBehaviour+0x614` is the unit's live forward
  top speed in m/s**, so the bar is 0.5 m/s; *measured*, **19 of the 382** assemblies with a root
  controller are authored below it, all at 0.2, and they are exactly the fixed gun towers and the two
  practice targets — units, not buildings, so nothing lifts their bar and **an AI tower fires at 0.45
  where a warbot needs 0.85**. **The nibble is the object id's class**: `iron3d.dll` switches on
  `(id >> 24) & 0xf` and hands class 3 to the level's building list and class 4 to its unit list, so a
  winged SSM is held for **buildings** (*derived*) — which is what a 45–60 m blast at 700 m is for. The
  damage bar is `> 10,000` and 3 of the 62 `e_gun_*` with a round clear it, the next gun down doing
  3,000. Negative with control: the nibble is in **no shipped file** — of the 864 objects the
  **29** missions place it is 0 on the 463 owned and `0xf` on the 401 scenery, never 3. (*Corrected
  2026-09-20*: this line said "the 33 missions". The install has **33 maps but 29 missions** —
  `gamedir.maps()` returns 33 and `gamedir.missions()` 29 — and it is the 29 that place objects. The
  864 and its split are unaffected; only the attribution was wrong.)
  ([29-weapons](README.md)).

- **Q:** An AI turret's state word while it fights (`0x200` or `0x400`).

  **A:** this line was **stale**:
  it is `0x400`, set on every aiming pass, so the turret's unguided guns keep the target and the range
  gate ([29-weapons](evidence/ai-fire.md#how-the-ai-fires)). Whether the relink runs between that
  set and the gun's shot is still not followed.

- **Q:** What carries a winged SSM over the ground to a building

  **A:** raised and closed 2026-10-01: nothing
  carries it. The engine read two rules short and fired from too close.
  - The raider in "Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw, 13:49.5–13:54.2) stands
    345 to 292 m off C03 M02's Small Bunker, and its winged SSM lands on the bunker.
  - **An attack never nears a building** (*read*). The attack tick asks for the nearest contact only
    while the flag at `+0x64` is set (`Behavior.dll:0x100272c9`), and a building target's move clears
    it (`0x1002777d`), so the fire control holds the building from the first pick on. The engine let
    the attacker near it until within 200 of its point, where the radar, which never lists a building,
    gave it nothing to fire on.
  - **A round of more than 10,000 is held for a building**
    ([29-weapons](evidence/ai-fire.md#how-the-ai-fires), read long since and not in the engine),
    so the raider stopped spending its missiles on the hero it passed.
  - With both, the gate opens at 500 m, the 7 s lock runs out short of 400, and the missile lands with
    the raider 289 m off, as the recording has it. The flight itself, straight at the node-sphere
    centre, needed nothing.
  - The remainder, whether a blast spares the object that fired it, stays open
    ([31-packages](../31-packages/), [29-weapons](README.md)).

- **Q:** What the AI's clear line is

  **A:** raised and closed 2026-10-01, **read**, and **measured** on
  C03 M02. Raised when a read fix to the collision's sphere moved the raider's first winged SSM from
  363 m off the Small Bunker to 106 m, where the recording has 345 to 292: the engine's line, each
  gun's muzzle to the middle of the target's box, ran under the plateau the bunker is sunk in.
  - **`Behavior.dll:0x10025c60` is not a line query** but a sweep of two spheres, the last of three
    steps the fight module runs once a pass for the whole unit (`0x10024464`–`0x10024989`); every gun
    then reads the one flag (`0x10024f69`).
  - **The two ends.** The line starts at the own sphere of the node the unit's *first turret* sits on,
    0.7 of its radius out (`0x10059968`), and ends at the own sphere of **the part of the target the
    module aims at**, the whole of that radius short. Both are interface `0x20` slot 3 asked for one
    node's level-0 slot sphere.
  - **The query** is `IWorld` slot 12 (`Terrain.dll:0x10025540`), the segment walk with a list of
    ids left out, the unit's own and the target's; its record takes the landscape, buildings and
    `STAT` scenery and no unit, and excludes no face class. With nothing met, every unit of the
    firer's own owner is swept past as a sphere of 0.5.
  - **The part** (`0x10025830`) is the heaviest live device by class times (2 − its node's share of
    life): deflector 30, turret 20, gun 15, engine or radar 14, power store 10, fight shield 7,
    repair 3. A whole target is aimed at by its deflector on 435 of the 458 assemblies. The turret's
    trace, its guns' gates and its rounds' seekers all ask that node's sphere.
  - **No round flag and no target class is asked**: a guided or lobbed round waits on the line like
    any other.
  - *Measured* on the raider's own approach, each half second: the line to the bunker's origin or box
    centre first clears at 106 m, to its node-sphere centre at 390 m, and **the read's, turret sphere
    to the roof's deflector, at 423 m**. The recording's launch works out to 365–390 m.
  - **docs/29 corrected on the way**: the gate and the seeker always ask one node's sphere, never the
    object's; a gun's timer re-arms when it is asked, before the line is looked at; free fire
    applies only on a clear line; the height in the distance score is origin over origin.
  - The engine now launches from 414 m and one missile lands 1.2 m from the deflector with the raider
    314 m off; no install test's outcome changed, 236 passing before and after
    ([29-weapons](evidence/ai-fire.md#how-the-ai-fires), [30-turrets](../30-turrets/)).

- **Q:** The fire line's remainders: whether a building's mesh agent answers the building's id; whether the landscape's slot-4 record `+0x3c` is the file's face dword; the 25 to 50 m between the engine's 414 m launch on C03 M02 and the recording's 365–390; and the turret's property `0xf00`.

  **A:** closed 2026-10-31, what is left queued, **and the 25 to 50 m were never there.** `CBuilding` slot 9 is its agent's through `+0x30` (`Terrain.dll:0x100573f0`), so leaving the target's id out leaves its faces out, and the engine was right. Slot 4's record is `this + 0x18` (`0x1001b0f5`) and the face's first dword goes to `this + 0x54` (`0x1001a531`), so `+0x3c` is that dword, *inferred* until now, and the 20 m exception never fires on ground, 0 of 275882 faces carrying `0x80` against 6102 with `0x2000`. Property `0xf00` is 1 less the greater channel gap, doubled for a wrapping yaw, × 1.1, held to 1 (`Control.dll:0x10028bb0`), so θ is 0 within 16.4° of yaw and 4.1° of a 90° pitch and any report but 0 and 1 is π, which the engine now takes. **The raid:** the target panel of Part 6 reads the raider's range second by second, 457 m at 820 s to 292 at 833; one orange light leaves it at 824.5 s and two from 824.6, about **405 m** off, and they strike at 834.2 s about 290 m off, which is 42 m/s. The 365–390 was derived with both speeds wrong, the raider's being 12.7 m/s and not 11.3. And the merged tree showed **the engine let a round keep its shooter's velocity**, where the integrator holds each axis of a body's frame to its top speed in free flight too (`Control.dll:0x100158c4`–`0x100158f2`, `0x10016810`), 65 of the 66 rounds having a top of 0 across and up: a winged SSM left at 57 m/s skewed by the raider's swing, and over 24 draws 16 lost at least one missile to the rise. Now the test's draw leaves 414 m off and lands with the raider 286 m off, none short. **That hold was a misread, corrected 2026-12-05**: every round's state carries `0x40000`, which `0x100158c4` tests before the free-flight test read here, so no round is held, a missile leaves at its shooter's velocity and thrusts along its axis, and the raid's first pair is lost to the rise again on 15 of 24 draws (the guided round's entry below). One raid has been watched ([29-weapons](evidence/ai-fire.md#how-the-ai-fires), [29-weapons](evidence/firing.md#the-rounds-start)).

- **Q:** [M6] Whether a guided round's velocity turns with it

  **A:** closed 2026-12-05, read, the engine
  right on the question — and the read put two things right beside it, one of them **a premise of
  the fifteenth round**. The velocity is kept in the round's own frame at `+0x1c8` (`SetWorldSpeed`,
  `Control.dll:0x100045b0` → `0x100144d0`, through the frame's transpose); each step (`0x10005370`)
  keeps the starting frame (`0x100145b0`), turns the velocity into the world by it (`0x10014610`),
  turns the frame by the seeker's spin (`IControl` slot 4 at `0x1000cea8`, written at `0x10004440`;
  `0x10014e43`) and moves by the velocity from before the turn (`0x10015920`). **No round is held to
  its top speed**: all 70 states of the 66 round controllers carry `0x40000`, and the clamp at
  `0x100158c4` tests that bit before anything else, as the one at `0x1001461e` does; the fifteenth
  round read only the free-flight and mirror test after it. And **14 rounds thrust** — the seven
  `bm_*` missiles, `fm_h_01` and six rockets — their load group setting the command (0, 1, 0) by
  action 12 (`0x100034ac`): they leave at their shooter's velocity alone (`0x1002a44f`–`0x1002a4eb`)
  and gain 10 to 150 m/s² along their axis, kind 9 skipping the recompute (`0x1000fca6`), and nothing
  across it but the bleed. Part 6's winged SSM took 9.7 s from 405 m; the read takes 10.2 and the
  clamp took 9.0. *Coordinator re-read*: the bytes at `0x100158c4`, the jump past the call at
  `0x100158f2`, and `shr eax, 0x12` at `0x100053f4`
  ([29-weapons](evidence/firing.md#the-rounds-start),
  [29-weapons](evidence/rounds.md#guided-rounds-differ-in-how-hard-they-steer)).

- **Q:** [M8] The fire line's angle routine `Control.dll:0x10026e20`, which a nudge stood in for, and
  where the takt stores each report code

  **A:** closed 2026-12-18, both **read**; the raider's swing
  stays queued. The routine cuts each of two points less an origin square to an axis, normalises
  them, and answers the acos of their dot, held to ±1, negative where their cross runs against the
  axis. The yaw's takt (`0x10027531`–`0x100275e8`) hands it `TurretCenter`'s position and direction
  as the origin and the axis, and `TurretDirect` and the traced point as the two points, and asks
  the channel its first value + the angle ÷ its span; the pitch (`0x10027826`–`0x10027933`) is the
  point's rise over the plane through `TurretCenter` square to its direction, + its first value.
  **So a trace aims from the turret's rest, not from where it looks**: on 57 of the 58 turrets both
  points sit on node 0, which no channel plays. The fire routine (`0x10029ca0`) stores the report as
  it decides, and it holds while the gun sleeps: 3 as a stroke goes on (`0x10029fa6`), 4 once the
  shot is done (`0x1002a08b`), 5 for no life or no rounds (`0x10029f8d`), 6 short of charge
  (`0x10029d0a`), 7 not ready (`0x10029d27`), the gate's 2, 7, 8 and 1, and 0 with no state word
  (`0x10029f7e`); outside it, slot 3 stores 3 for a new state word (`0x1002a143`) and 2 on the
  `0x1000` reset (`0x1002a112`). Over the raider's 24 draws the read trace gives the nudge's outcomes
  exactly, 7 first pairs landing and 17 losing one to the rise, the sight within 0.09° of its point
  on C03 M02's eight turrets; on the merged tree, the missions branch's change moving the raider's
  stream with it, 8 land, the raider 270 to 289 m off on 7, and 16 lose one, re-measured by the
  damage branch. The engine's nudge and its report worked out from the gun's state are
  replaced by the read; an animal, whose two yaw points were taken to stand in one place, kept the
  nudge (*corrected 2026-12-18*: only the two spiders' do, and all five animals are traced since)
  ([29-weapons](evidence/firing.md#where-the-takt-stores-the-report),
  [30-turrets](../30-turrets/evidence.md#what-a-trace-does-with-the-point)). It also corrected
  docs/35: a locked gun's share reaches 1, not just short of it.

- **Q:** [M8] Why the engine's raider launches its first pair early

  **A:** closed 2026-12-20, measured,
  **the engine right and the twenty-eighth round's premise corrected**: it does not. Traced tick by
  tick, the engine's chain is the read's: the 7 s lock starts at the round's 500 m gate, 499.6 m off,
  and runs out at 437.6 m; only then does a launcher's score pass, so each launcher's timer of 0.5 to
  2 s is drawn there, and the pair leaves about 0.3 s into the stroke after the first runs out. The
  twenty-eighth round's seven plays stepped the walker's search, not the behaviour's stream, so all
  seven drew the same two waits, 1,435 and 1,579 ms. Over 24 draws of the raider's own stream the lock
  ends 433.0 to 444.0 m off and the first pair leaves 404.5 to 438.8 m off: on 7 after the hull has
  come round, 404.5 to 415.1 m off and 0.7° to 10.6° from its aim, draw 7 at 404.5 m and 10.1° as the
  recording's does, and on 17 earlier, 412.7 to 438.8 m off and 14° to 45° from it. No wait is
  shortened; where the game's lock started is not seen, the recording showing no range before 823 s
  ([29-weapons](evidence/ai-fire.md#the-line-every-gun-waits-on)).

### AI, scripts, packages and economy

- **Q:** How far a gun tower fires.

  **A:** closed 2026-12-24 for the cannon towers, raised the same day from reading
  the call for help, and **the engine was wrong**. As read, a tower never holds a task: the factory of every
  interrupt refuses a unit whose live top is under 0.5 or whose flag `0x800` is clear (`Behavior.dll:0x10034510`),
  its first takt clears the flag (`0x100051b0`), and `AddOrder` refuses it by its battery. So it fires by its bar
  of 0.45, and the eight with `e_gun_fc_01` open at 266 m. *Seen* twice, on towers that **hold** their fire: on
  C01 M03 ("Part 1", 9_rcJkRzgZQ, 19:16 to 19:28) the second `12tower` has the hero in the open from 318 m to 267 for
  11 s and fires nothing, its first flash 254 m off; on C03 M03 ("Part 7", 9:14 to 9:34) a `33tower` has him 394 to
  282 m off for 18 s and is silent. Firing freely the first would have sent about five rounds by then, and by a
  warbot's 0.85 it would have waited for 146 m. The control is the same tower at the flyer, seconds before: a
  flash and a comet at 1150.3, 1152.8 and 1155.1. openparkan's took up fights and fired to 500 m. The missile and laser towers
  reach as far as their radar or the target picker lets them, 339 to 500 m, and the flame tower about 202; no
  recording tests those. **Two more things fell out of the same function**, both in the engine now and both queued
  to be seen: a go, an attack and a search fire freely only on a building, and an animal fires only at what it
  faces. *Coordinator re-read*: the fire control from its scores to its bar, the record's `+0x30`, the landscape's
  refusal of interface `0x10`, and the tower's 1155 to 1159.6 s frame by frame
  ([29-weapons](evidence/ai-fire.md#how-far-a-gun-tower-fires),
  [31-packages](../31-packages/evidence/reactions.md#a-hit-pulls-a-unit-in)).

- **Q:** Why C03 M03's Light Tower waits for 121 m.

  **A:** closed 2026-12-27, raised 2026-12-24 from how far a gun tower fires, and
  **the engine was wrong, with every read of the score since 2026-09-13**: the AI's distance score has no height in it. The fight module
  stores the unit's height over its target at `[esp + 0x78]` (`Behavior.dll:0x10024381`) and 43 instructions on, with two arguments pushed,
  writes √3 times the target's speed across the line to `[esp + 0x80]` (`0x10024422`), the same slot. So a gun of a banded round
  holds off a target that crosses it, by 1 − √3 *s* ÷ *v*. *Seen* ("Part 7", SClHxo5ydjQ, 9:20.6 to 9:27.5): the hero runs at 11 to 16 m/s, now at
  the tower and now round it; his score passes 0.85 first at 567.02 s, and both muzzles flash on one frame at 567.33. With no such term it
  would have passed at 565.4 and with the height at 562.6. The controls: the module's own instructions run in an emulator on 200 made-up inputs
  agree to 6e-5; and C01 M03's tower is silent at 268 m under a flyer 15 m over it, which the height would have opened on at 276.
  openparkan's opened with the panel at 153 m and does at 124. 40 of the 62 guns with a round are scored by distance, 21 of them beams it makes
  nothing of; the other 19 are on 118 placed units and buildings in 19 missions. *Not looked at*: a second Light Tower a player walks up to.
  *Coordinator re-read*: the slot from its first store to the score, the velocity's own record, and what the call between them takes off the stack
  ([29-weapons](evidence/ai-fire.md#how-far-a-gun-tower-fires)).

- **Q:** Whether a recording shows the AI's two aims as read

  **A:** , the first of them — closed 2026-12-27, raised 2026-12-24 from
  re-reading the fire control for the towers. **A go, an attack and a search fire freely only on a building: seen, three times.** A silence
  longer than the longest wait a gun can draw cannot happen under free fire, and another gun of the same unit firing meanwhile shows it has its
  target and its line. C04 M01's monster, which `c4m1p.scr` orders to attack, comes in twice on a target that hardly moves ("Part 8",
  Q5lESz4E-dw, 3:32.0 to 3:37.4 and 4:22.0 to 4:28.6), from 205 m to 54: it fires its plasma from 178 and 188 m and no rocket, whose bar is 54 m,
  over 3.2 and 4 s

  **Q:** on a wait of 2 at the most

  **A:** with no wait at all (corrected 2026-12-28: a magazine of −1 is read unsigned). C01 M03's SWW-2 holds its launchers from 170 m to 73 for 4 s on 3.33, its machine gun firing, and
  C04 M01's Transformer from 156 m to 66 for 6.6 s on

  **Q:** 2

  **A:** none, its flames and cannon firing. **The controls**: the monster's launchers do fire, at 36 and 40 m;
  and with free fire put back the engine's three send their first rocket from 147 to 200 m on every draw that fights. That the last two are attacking is
  *inferred*, from the task they take up in openparkan. The engine was right. **The second aim is not told apart**: C03 M02's small spider ("Part 6",
  2:20 to 3:16) does hold its spit while it faces away, for up to 13.4 s, but its round has a seeker of 0.8 rad, and its gun's own gate holds it past
  45.8° with the 31.8° or without. **Looking for it found a fault beside it, and the engine was wrong there**: a pass of the fight module that finds no target ends before the turret and
  the guns are touched (`Behavior.dll:0x100249fe`), and only its reset takes a target back (`0x10025107`). openparkan took it at every such pass, and a
  spider's held order went off untargeted as its walk paused, up to 176° from the hero. What is left of the two

  **Q:** is queued

  **A:** closed 2026-12-28, below.
  *Coordinator re-read*: the pass's end, the idle animal's, the reset and the one other setter, which only a playback reaches; and looked at the monster's first way in
  ([29-weapons](evidence/ai-fire.md#the-two-aims-set-against-the-recordings)).

- **Q:** Whether a recording shows the rest of the AI's aims

  **A:** , an animal's 31.8°, free fire on a building, and a turret on a lost
  target — closed 2026-12-28, raised 2026-12-24, with every recording on hand now looked through: **two are seen, and the third is in none.**
  - **An animal fires only at what it faces: seen, twice over.** Five medusas under the hero's steady beam from 197 m and more spit first after 1.3 to 2.8 s, or not
    in 4.3 ("The Arrival", GOg6Dy_K-F8, 4:55.8 and 5:10.7; "Outflanking Maneuver", 1X-DyyPw0_w, 1:30.2, 1:36.9 and 1:42.3), where a gun not asked to face spits 0.2 s after
    the hit; and of 18 spits whose way can be told none leaves more than about 31° off him. C03 M02's large spider spits nothing for 8.7 s ("Part 6.5", 9SBZOCWv_vE, 9:40.0 to
    9:48.7) with its enemy 56° to 64° off its nose, where its gun alone would go every 2.83 s and its round's seeker of 3.0 rad holds nothing. **The control** is its own
    spits at 10:35.0 and 10:38.1. The edge at 31.8° (`Behavior.dll:0x10024f3f`) stays *read*, the recordings putting it between 31° and 56°.
  - **A turret stays on a target its unit has lost: seen.** A wingman's MTW-1 walks for 50 s with its turret on an enemy 906 to 1,117 m off, its radar's reach 350 ("Part 4.5",
    C9kZR__WpIQ, 8:11.5 to 9:01.5): 6° rms over 26 readings against 124° for one put back ahead and 35° for one held to the hull; an MWW-2 does it at 441 to 849 m ("Part 4", 30:13 to 30:49).
    **The controls**: the same reading before it had fought gives 0, +3, −2 and +5° off ahead, and a target that dies is let go. Whether it follows the target or the place it was last seen

  **Q:** is queued

  **A:** closed 2026-12-28, below: the target.
  - **Free fire on a building: in no recording, for want of looking.** The map has an enemy on C03 M02's bridge in 19 passages and the deck is in view in none; C02 M04's energy bridge
    is crossed four times, by the player alone. The control is a wingman's rocket, plain from over 200 m. The rule stays *read*.

  The engine was right on all three. **It was wrong on two things beside them, and both reach most missions.** *A gun with no magazine waits for nothing*: the module reads the −1 as an unsigned number
  (`0x1001b561`–`0x1001b571`), where the engine had it wait 0.5 to 2 s on top of its stroke and its interval. Training Mission 2's medusa (VUOXXTEuxeQ, 3:21.45 to 3:30.6) spits 12 times 0.83 s apart. 258 of the 551
  guns the missions place are such, on 162 of 268 units and buildings in 27 missions of 29. *And

  **Q:** an unguided gun has no range gate on the first target its unit takes

  **A:** * (*corrected* later the same day, below: a building's has none, and a unit's has): the turret is handed it (`0x10024b1b`) before it is
  put in `0x400` (`0x10024c51`), and the relink gives such a gun none (`Control.dll:0x10028164`); the same medusa spits from 285 m to 200 with a round that reaches 200. The lead is reckoned from the target's
  velocity less the unit's own (`0x100287fe`–`0x10028830`), which the docs had not; the engine does not lead yet (the README's M8).
  *Coordinator re-read*: the −1's load, the two hand-overs in their order, the relink, and the target's setter, which does nothing on the same target and part; and looked at the medusa's spits, at the spider's silence, where a
  ball of fire turned out to be a second warbot's, and at its easy-level patrol in `c3m2p`
  ([29-weapons](evidence/ai-fire.md#the-two-aims-set-against-the-recordings)).

- **Q:** Whether a turret whose unit has lost its target follows the target itself or the place it was last in reach.

  **A:** closed 2026-12-28, raised the same day from the
  AI's aims: **the target itself, live and led.** A turret holds an id and a node (`+0x94`, `+0x98`), and asks that object for its place and its velocity at every takt (`Control.dll:0x10028640`).
  Four stores write the pair and seven calls of 116 at the slot's offset hand it one, all modules swept; and nothing in the turret, the fire control or the radar module keeps a place. The game's own
  code, both takts joined in an emulator, keeps the point under 0.1 mm off the target's led place for 400 takts off the radar's list, up to 371 m from the last place on it. **The control** is 200 takts
  on the list, the same. *The recordings favour it and settle nothing*: a passage that would tell wants 25° between the two places with the unit on the target panel, and none is in Parts 1 to 3, 4.5, 5 and 7 to 10, nor in Part 4 from
  27:00; Part 9 has the angle from 12:30 to 16:20 and shows none of the three units. *Left out of the queue*: the two stretches of Part 4 named for it could not be fitted, and the read does not need them.
  **The engine followed the live target already, and let it go wrongly.** A dead one, or one whose held part was destroyed, was still traced, and now the turret goes back ahead (`0x100286c4`, `0x1002871e`, `0x1002763b`); so does one let go by
  the player or shut down (`Behavior.dll:0x10025070`), and the hero aboard a bot is followed with it. **The fire control picks a target every 1.98 to 2.94 s** (`0x10024092`), where the engine picked at every takt, so a unit
  turns on a new enemy about 1.2 s later in the mean.
  **It overturns the round before's range rule.** A *unit's* turret is not in `0x200` at its first target: its record's bind lets it go to the AI, which resets the fight module and leaves the turret in `0x400` (`iron3d.dll:0x10074d8d`,
  `Behavior.dll:0x1002519e`), so its unguided guns have their range from the first target; only a *building's* have not. The medusa that had borne the old rule out spits past 200 m because no follower takes its gun, so
  that it never has a target at all (19 guns of 1,034). C02 M01's flamers, 170 m, sent 22 flames in 12 s at a hero 205 m off, and send none. And the medusas' first spits, 1.3 to 2.8 s after a hit, say nothing of their facing by
  themselves, the timer being enough; the one with none in 4.3 s, the silence of 6 s and the spits' own ways still do.
  *Coordinator re-read*: the reset, its condition, the setter and the relink, the timer's words, and the bind, whose test is of the number of the *computer* that made the object, so that it lets every unit go in single play, the
  enemy's among them ([29-weapons](evidence/rounds.md#when-a-turret-lets-its-target-go)).

### Mission 03, *The Field Base*

- **Q:** Which fight-module bar a building's guns must clear. With the walker's 0.85 the Small Bunker's flamers only fire at a unit close to its own ground level, never at hovering flyers, so the warbots do the fighting.

  **A:** closed 2026-09-28, **stale**: [29-weapons](evidence/ai-fire.md#how-the-ai-fires) read the bar on 2026-09-19 (`a63320a`) and this file was never ticked — 0.85 for a building (Type `0x80000000`) or a machine whose live forward top speed is 0.5 m/s or more, 0.45 for a flyer or anything slower (`0x10024e7a`–`0x10024ec5`), the score strictly above it (`0x10024f07`). The engine's stand-in had not followed and gave every non-flyer 0.85; it now gives 0.45 to the 28 placed tower units on seven maps, authored at 0.2 m/s, and to any machine damaged to a crawl — outside free fire only, the C01 M03 tower tests still passing; Mission 03 places no such unit. **The premise had gone stale too**: the flame `bf_f_01` carries frame flag 8, which the distance score (`0x1001ba00`, in the engine since before this round) answers with 1 before the height term (corrected 2026-12-27: no height enters the score, but the target's speed across the line does), so the bunker passes 0.85 at any height its sight reaches, −15° to 75°. A new install test holds Mission 03's flyer 15 m over the ground at 80 and 40 m and 40 m up at 80 m, and the player's bunker fires 4, 5 and 4 flames in 6 s.

## Readings since corrected

- **Was:** openparkan took a target's outer radius, by which the two aim factors go, from the box over its nodes'
  spheres: 87.6 for the Small Bunker and 5.8 for the Medium Wheel Chassis.

  **Now:** 2026-10-01: it is the distance from the target's origin to the centre of its agent's sphere, plus that
  sphere's radius: 57.3 and 6.0 ([The aim factors](evidence/ai-fire.md#the-aim-factors)).

- **Was:** the point a gate and a seeker measure to is the centre of the target's node sphere, from reading their
  three requests as zeros.

  **Now:** 2026-10-01: it is one node's own sphere. The requests lie in the module's uninitialised data and are
  written as it loads ([The part the AI aims at](evidence/ai-fire.md#the-part-the-ai-aims-at)).

- **Was:** a gun's timer is set when the gun fires. openparkan had it so.

  **Now:** 2026-10-01: it is set whenever it is asked, before the line is looked at, so a gun with its line blocked
  spends its wait ([The wait between shots](evidence/ai-fire.md#the-wait-between-shots)).

- **Was:** openparkan stood in a floor on a building's fire, as a departure.

  **Now:** 2026-10-31: the floor is read. A turret that cannot reach its point stops the gun, about 4° under the
  sight's limit ([The aim factors](evidence/ai-fire.md#the-aim-factors)).

- **Was:** every go, attack and search fires freely, whatever the aim. openparkan played it so, and its towers took up
  an attack on whatever they saw, the cannons to 500 m: on the hero's way as "Part 1" has it, C01 M03's second tower
  fired at him five times between 301 and 273 m.

  **Now:** 2026-12-24: only a unit that stands on a building fires freely, and a tower takes up no task at all. That
  tower opens at 264 m ([On a building, a go, an attack and a search fire
  freely](evidence/ai-fire.md#on-a-building-a-go-an-attack-and-a-search-fire-freely),
  [How far a gun tower fires](evidence/ai-fire.md#how-far-a-gun-tower-fires)).

- **Was:** the test of an animal's facing is a second chance for one that has failed its score. openparkan's animals
  fired whichever way they faced while they attacked: over twelve draws of 45 s C03 M02's small spider spat 84 times,
  its median 79° off the hero.

  **Now:** 2026-12-24: it is the only test an animal is put to, and its score is not asked
  ([An animal fires only at what it faces](evidence/ai-fire.md#an-animal-fires-only-at-what-it-faces)).

- **Was:** a `12wel2`'s launchers wait 3.3 to 6.7 s, by the gun's own 9 rounds.

  **Now:** 2026-12-24: the magazine that counts is their clip's, 18, and they wait 1.67 to 3.33 s
  ([On a building, a go, an attack and a search fire
  freely](evidence/ai-fire.md#on-a-building-a-go-an-attack-and-a-search-fire-freely)).

- **Was:** over 24 draws of C03 M02's raid the first pair of missiles landed on 9, the raider 255 to 268 m off, which
  left the recording's 290 m outside. On 2026-12-13, with a walk's points timed as read and the ground contact run once
  a frame, it landed on 7, at 269 to 299 m, and on 17 lost one, the next striking at 171 to 276 m. With a round
  clamped to its top speed, a misread, the pair was lost on 3 of 32 draws.

  **Now:** 2026-12-18: it lands on 8, the raider 270 to 289 m off on 7 of them, and loses one on 16. The damage
  round's changes of that day moved none of it
  ([What sets the raid's launch](evidence/ai-fire.md#what-sets-the-raids-launch)).

- **Was:** the bar's distance for the cannon of C04 M01's Transformer, on a hero who crosses its line as "Part 8" has
  him, is 157 m.

  **Now:** 2026-12-28: 158 m, by the velocity his step gives and not by the ground he covers
  ([A unit attacking in the open holds its fire](evidence/ai-fire.md#a-unit-attacking-in-the-open-holds-its-fire)).

- **Was:** C03 M02's small spider spits every 3.1 to 3.5 s while it faces the hero ("Part 6").

  **Now:** 2026-12-28: every 3.34 s, timed to the frame ([An animal's body](evidence/ai-fire.md#an-animals-body)).

- **Was:** the clock "Part 6.5" ran on stretches the large spider's 2.83 s a spit by no more than 2%, since the
  bunker's own gun, 2.25 s by its figures, goes every 2.29.

  **Now:** 2026-12-28: the 2.29 came from the recording's frames and not its clock. The gun is heard every 2.27 s
  ([Parts 6 and 6.5, looked through](evidence/ai-fire.md#parts-6-and-65-looked-through)).

- **Was:** one shot was said to take its stroke and value 3, "give or take a frame at each wake".

  **Now:** 2026-12-28: what the frames leave over is lost each time, so the hero's cannon fires every 266.9 ms
  and not every 250 ([The gun's takt](evidence/firing.md#the-guns-takt-a-stroke-then-the-interval)).

- **Was:** no round with a command of its own was found.

  **Now:** 2026-12-05: 14 of the 66 have one, the missiles and the rockets, set by their load group
  ([The round's start](evidence/firing.md#the-rounds-start)).

- **Was:** the stat panel's range was taken for a distance from where the round was fired, within which the
  round was held.

  **Now:** 2026-09-14: it is the path flown, tick by tick
  ([How a round ends](evidence/rounds.md#how-a-round-ends)).

- **Was:** openparkan gave every gun the rounds of its own record, which was wrong on 221 of the 238 assemblies
  with a clip, and so in how fast an AI's guns fired.

  **Now:** 2026-12-23: a fitted clip's count is the gun's ([Clips](evidence/guns.md#clips)).

- **Was:** nothing sets the hero's turret target in first-person play, so its guided rounds fly straight. `iron3d.dll` never calls the device interface's slot 16, and the first search had looked for that alone.

  **Now:** 2026-09-14: the player's target comes in through interface `0x202` slot 13, and there is one while anything is on the radar ([Guided rounds follow the turret's target](evidence/rounds.md#guided-rounds-follow-the-turrets-target)).

- **Was:** a seeker's value 2 is unread, since no request for value `0x302` is aimed at a seeker.

  **Now:** 2026-09-14: it is the gun's lock. The gun asks the round's device getter for it as id 12 when it loads the round ([Guided rounds differ in how hard they steer](evidence/rounds.md#guided-rounds-differ-in-how-hard-they-steer)).

- **Was:** the gun's gate measures the range to the target's node sphere, and the seeker steers at that sphere's centre: both requests had been taken for the zeros their bytes are in the file.

  **Now:** 2026-10-01: both ask the own sphere of the node they were handed, node 0's for the player's target and the picked part's for an AI unit's ([A guided gun waits for a lock](evidence/rounds.md#a-guided-gun-waits-for-a-lock)).

- **Was:** a turret's target pair is written by its set-target method and by the restore from a stream, and what the fight takt's calls at `Behavior.dll:0x100253dc` and `0x10025aa5` do had not been read.

  **Now:** 2026-12-28: four places write it, the constructor and the trace itself besides; the one call plays a recording back and the other never runs ([Guided rounds follow the turret's target](evidence/rounds.md#guided-rounds-follow-the-turrets-target)).

- **Was:** openparkan traced the live target, and differed from the read on five events: a dead target was traced as a wreck until it was deleted, and one whose held part was destroyed for as long as no pass picked another; a turret with nothing to trace kept its last angle to the hull; one let go by the player, or shut down, was not reset; the hero aboard a bot was traced where he had boarded; its units' first target was handed over as to a turret never reset. Its fire control picked a target at every takt.

  **Now:** 2026-12-28: it does as read on all five, and keeps the pick's timer ([When a turret lets its target go](evidence/rounds.md#when-a-turret-lets-its-target-go)).

- **Was:** a gun with no capacity, an animal's, has a charge level of 0 for ever, the level its constructor leaves
  (`Control.dll:0x1001f29c`, `0x1001f2cf`), and openparkan's full bar was a stand-in for an empty one.

  **Now:** 2026-12-30: those two addresses are in a collision object's constructor. A component's own writes 1
  (`0x100218ee`), and nothing changes it on such a gun, so the bar is full in the game too
  ([A gun is a capacitor, a magazine and a clock](evidence/guns.md#a-gun-is-a-capacitor-a-magazine-and-a-clock)).

- **Was:** every guided gun has a lock.

  **Now:** 2026-12-30: 37 of the 39 have. The small and the large spider's guns load rounds whose lock is 0
  ([A guided gun waits for a lock](evidence/rounds.md#a-guided-gun-waits-for-a-lock)).

- **Was:** by the AI's distance score a 70 m/s missile scores fully only to 35 m, and nothing past 142.

  **Now:** 2026-12-30: that is the band of a round of that speed that has one, and no guided round has. All 20
  carry the flag that scores 1.1 wherever the target stands ([The distance score](evidence/ai-fire.md#the-distance-score)).

- **Was:** both of the AI's waits before a shot are divided by the difficulty value, at `Behavior.dll:0x1001b5ec` and
  `0x1001b650`.

  **Now:** 2026-12-30: the first writes the wait undivided as the gun's record is made. The second divides it, each time
  a task asks the fire control for a mode, and starts the timer afresh as it does
  ([The wait between shots](evidence/ai-fire.md#the-wait-between-shots)).

- **Was:** the go and the attack tasks refresh the fight module, at `Behavior.dll:0x1003be2f` and `0x1003c2b1`.

  **Now:** 2026-12-30: the first is in `MWalker::SetTarget`, so whatever gives the walker a target does; the second is in
  `AppendTarget`, which nothing calls
  ([The lead is the turret's fastest gun](evidence/ai-fire.md#the-lead-is-the-turrets-fastest-gun)).

- **Was:** the enemy's eleven guns with no magazine repeat the player's in everything else.

  **Now:** 2026-12-30: ten do. The pumping laser's round is another, 200 a hit against 1,300
  ([Energy or clips](evidence/guns.md#energy-or-clips)).

- **Q:** What every unit's and building's tick does to its guns.

  **A:** closed 2026-12-31, read and measured: **a building fills its own**. The routine both ticks call
  (`Behavior.dll:0x1001c3e0`) sets each gun's rounds to its whole magazine. A building's tick calls it when more than
  80% of its guns are under a fifth; any other object's calls it only under `DeterminMode` or while a demo is recorded or
  played, neither of which is the shipped game. It never fills anything there: the 57 guns of the 27 armed building
  files have no limit ([A building fills its own guns](evidence/guns.md#a-building-fills-its-own-guns)).

- **Q:** Which figures decide that a unit goes to reload, and that a transport's load is ready.

  **A:** closed 2026-12-31, read. **Not the ones asked about.** `Behavior.dll:0x1001bc70` and `0x1001bd30` work out hit
  points, damage a second and battery charge, at full and now, for the behaviour's property get. No shipped script asks for
  them, and nothing else reads them
  ([Four properties of a behaviour](evidence/guns.md#four-properties-of-a-behaviour)). What sends a unit is three other
  tests ([27-ownership](../27-ownership/evidence.md#the-three-tests)), and one of them overturned what was written of
  the refit, of repair and of a tower without its turret. `0x1001c9a0` is no question about a load: it asks whether the
  transport has a turret with a fifth of its life ([32-builder](../32-builder/evidence.md#transporting-ore)).

- **Was:** only a dock refills a gun.

  **Now:** 2026-12-31: a building would refill its own, and has none to refill
  ([A building fills its own guns](evidence/guns.md#a-building-fills-its-own-guns)).

- **Was:** the AI's fire control may also pick its target from units only, or by the areal figure.

  **Now:** 2026-12-31: the selector has those two modes, and no unit is ever in either
  ([25-sensors](../25-sensors/evidence.md#the-two-weighted-pickers-which-no-unit-uses)).
