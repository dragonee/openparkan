# Evidence: firing

What [firing.md](../firing.md) rests on, under the same headings. Addresses
with no module are `Control.dll`'s, but for those under the first two
headings, which are in the module last named before them, and those of
[What the sight ray meets](#what-the-sight-ray-meets), which are
`Terrain.dll`'s.

## The button reaches the selected guns

The hero's left mouse button sends `MCMD_STATE` with index −1:
`CIS_CONTINUEFIGHT` on the press and `CIS_SWITCHOFF` on the release. Keys 0–8
send `MCMD_SELECT` with index −1 or 1–8 (*measured*, `hero.tbl`).

`World3D.dll`'s row handler keeps two bytes for each component the player may
drive. One says it may fire; the other says it is **selected**. It routes the
weapon commands this way (`World3D.dll:0x100109f8`):

| row | what happens |
|---|---|
| `MCMD_STATE`, index −1 | the state goes to **every selected gun** (`0x100105ed`) |
| `MCMD_STATE`, index *n* | the state goes to the *n*-th gun, selected or not |
| `MCMD_SELECT` *n* | **toggles** the *n*-th gun (`0x10010770`). Selecting resets it (state `0x1000`) and sends the *n*-th class-24 component state 1. Deselecting switches the gun off and sends that component state 2 |
| `MCMD_SELECT` −1 | selects and resets every gun, and sends every class-24 component `0x21` (`0x1001084a`) |
| `MCMD_MISSILE` | the state goes to the selected guns whose round's frame +116 carries `0x10` (`0x1001065f`) |
| `MCMD_FIRE_ALL` | the state goes to every gun (`0x100106d3`) |

**Which guns start selected** (`World3D.dll:0x1000ed20`, *read*):

- A gun whose round's frame +116 carries 4 starts selected. On the hero those
  are the cannon and the laser (`bb_h_01`, `bl_h_01`).
- Otherwise, when the driven object's type is `0x1020000`, the hero's, the gun
  starts deselected. On the hero
  those are the plasma rifle and the missiles.
- Any other machine's guns start selected.
- So **in Mission 01 the button fires the cannon and the laser together**
  until a number key changes the set.
- The same method says who may fire at all
  ([below](#who-may-drive-a-units-guns)).

### The hero's arms

**The class-24 components are the arms.** The only controller that has any is
the hero turret, which pairs four of them with its four guns (*measured*).
Each arm's channels play frames 42–48 on the arm nodes.

**An arm is an item** (*read*). Type 24 is built as the base component
(`Control.dll:0x10020800`, the factory's default at `0x1002d6ec`), the class a door or a
control pod is ([27-ownership](../../27-ownership/evidence.md#capture)).

- **Its update** (`0x10020900`) moves a progress (`+0x94`, starting at 0) by
  0.45 a step: toward 1 while the state word's low bits are 1, toward 0 while
  they are 2 (`0x10020a28`). Every channel heads for the progress, and the
  state clears when the progress passes its end.
- **So 1 and `0x21` unfold an arm**, frames 42 → 48, and **2 and `0x22` fold
  it**. The update reads only the bits 1, 2, 4 (wrap) and 8 (back and forth),
  so `0x20` changes nothing.
- **It takes 0.5 s.** All four arms' channels run at 2 a second, and the three
  steps of 0.45, 0.45 and 0.1 last 225, 225 and 50 ms (*measured*).
- **At the start** all four records hold state `0x21` (+0x18 = 33,
  *measured*). The handler then sends `0x21` to the cannon's and laser's arms
  and `0x22` to the plasma rifle's and the missiles' (`World3D.dll:0x1000ef4e`,
  `0x1000ef9e`). So two arms unfold and two stay folded.
- **What an arm is for**: a gun on it is not ready until it is out
  ([below](#a-gun-is-ready-once-its-arm-is-out)).

## Who may drive a unit's guns

Status: *read*.

`World3D.dll`'s row handler is the unit's **manual controller**
(`CreateManManager`, interface `0x19`). `AniMesh.dll` builds one for every
agent (`0x10003470`).

- **Its permission method** (`World3D.dll:0x1000ed20`) takes a component, or −1 for the
  unit, and two bits. Bit 0 lets that component take input and bit 1 lets it
  fire; they are the bytes the rows test.
- **Its caller is `Wizard.dll`** (`0x10003890`), which re-sends the bits for
  every component whenever its words change. No other call of it was found; the
  search followed the interface `0x19` pointers `Wizard.dll` and `iron3d.dll`
  keep.

The Wizard decides who drives:

- **A mode word** (`+0x1fc`) is set by message 7: 1 is the player, 0 the AI,
  and 2 freezes both (`0x10001cd1`).
- **One word per group** (`+0x200`–`+0x21c`) is set through a mask
  (`0x10002070`): 0 follows the mode, 1 gives the group to the AI, 3 to the
  player, 2 to neither.
- **The groups are the power channels** of
  [23-economy](../../23-economy/): interface `0x204` slot 9 (`Control.dll:0x1002c3a0`) looks
  a component's class up in the same table (`Control.dll:0x1003ccc8`). Group 4
  is the turret, the guns, the arms and the builder module (classes 1, 2, 22,
  24, 30); 2 the camera, radar and seeker; 3 the engines; 5 the shields and
  armour.
- **The player's side** gets bits 3 from the manual controller. **The AI's
  side** gets them from `MBehaviour`'s mode set (`Behavior.dll:0x100067b0`),
  where the unit's bits 2, 4 and 8 become the flags `0x10` (movement), `0x20`
  and `0x40` (the fight module).

`iron3d.dll` hands a unit to the player at `0x10074ff0`:

- **The hero** gets every group at once (mask `0xfff`, word 3). Every one of
  its guns may fire, and none of its AI runs.
- **A bot** gets groups 4, 5, 2 and 0 for the player, and message 7 with 1, so
  the groups left at 0 follow the player too. Its record's `+0x9c` changes
  this: 1 leaves the unit's own word with the AI, so its movement takt runs;
  2 gives the AI the unit, its weapons and its shields, and sends message 7
  with 0.
- **Letting go** sends message 7 with 0 and hands the words back.

So a unit's guns take the button once the player has taken it over. The
selected byte then decides which of them the button reaches.

## From one shot to the next

### The gun's takt: a stroke, then the interval

A component is woken when its next-event time (`+0x10`, in ms) passes. The
time driver catches up, running several events in one frame if it has to
(`0x1002d2e2`). At each wake the gun's fire method either continues a barrel
stroke or starts one. It starts one only if all of these hold:

- its node has life: slot 2 (`0x10021820`, called at `0x10029cc3`) answers 1 at
  a life of 0, and the gun reports 5 as for an empty magazine (`0x10029f8d`). A
  stroke already under way is continued before the test (`0x10029cb9`), so its
  round still leaves. A gun part's node 0 is its turret's socket
  ([28-chassis](../../28-chassis/evidence.md#the-order-parts-load-in-and-what-a-slot-keeps)),
  so a turret destroyed takes the gun's nodes, and the gun, with it
  ([26-damage](../../26-damage/evidence/wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw));
- it has rounds (state 5 otherwise);
- its capacitor holds value 2 (state 6 otherwise);
- its ready byte `+0x118` is set (state 7 otherwise, `0x10029d27`). The
  constructor sets it (`0x100295b3`), and a turret's takt then rewrites it
  once its arm is out
  ([below](#a-gun-is-ready-once-its-arm-is-out));
- its state word is non-zero.

Values 8–10 add a target gate: no shot at a target farther than value 8
(`0x10029e37`) or further off the barrel than value 10 allows (`0x10029edd`),
and a value-9 lock in seconds counted down first (`0x10029f2c`). The files
leave them zero, but **the gun fills them from its round**, so every gun has
a range gate, and every gun whose round has a seeker a cone and, but for two, a lock: 37 of the 39
guided guns that are no clips (*measured*). The two without are the spiders', on `a_l_04` and `a_l_05`
([A guided gun waits for a lock](rounds.md#a-guided-gun-waits-for-a-lock)).

**A barrel stroke has four steps** (`0x1002a190`):

| step | what happens | read at |
|---|---|---|
| 1 | the barrel's channel heads for 0.5, and the gun's own section-5 group runs (component record +0xc) | `0x1002a1df` |
| 2 | **the round leaves** | `0x1002a266` |
| 3 | the channel heads for 1.0 | `0x1002a5a8` |
| 4 | the channel snaps back to 0 and the magazine loses one | `0x1002a5c1` |

- **Timing.** After steps 1 and 3 the gun sleeps until the channel arrives:
  1000 × distance ÷ rate ms, so 500 ÷ rate each (`0x10022120`).
- **After step 4.** The shot is done: the capacitor pays value 2, the gun
  sleeps value 3 ms, and the next barrel is up.
- **A stroke always finishes**, even if the button is released during it.

So **one shot takes 1000 ÷ rate ms of stroke plus value 3**, and
what its frames leave over, for the second half waits for the frame the
round leaves on (the hero's cannon is heard every 266.9 ms, not 250,
[24-motion](../../24-motion/evidence/states.md#a-held-gun-loses-what-its-frames-leave-over)), and the
round leaves halfway through the stroke. On the hero
(*measured*):

| gun | round | barrel point | channel rate | value 3, ms | one shot, ms | shots a second |
|---|---|---|---:|---:|---:|---:|
| cannon | `bb_h_01` | `Mgun_d` | 4 | 0 | 250 | 4 |
| plasma rifle | `bp_h_01` | `Plaz_d` | 2 | 250 | 750 | 1.33 |
| laser | `bl_h_01` | `Laz_d` | 4 | 200 | 450 | 2.22 |
| missiles | `bm_h_01` | `Roc_d1`, then `Roc_d2` | 1, 2.5 | 1,250 | 2,250, then 1,650 | 0.51 |

The cannon's value 3 of 0 is therefore not unlimited fire. Its barrel's
stroke limits it to four shots a second. The stat panel's `1000 ÷ max(1,
value 3)` does not count the stroke. The missile barrels' channels carry flag
4: they are timed but not animated. Every one of the 388 barrel channels in
the install has a rate (*measured*).

### Where the takt stores the report

Status: *read*.

The report word (`+0x11c`) is not worked out as it is read: the gun's fire routine
(`0x10029ca0`, slot 11) stores it where it decides, at each wake, and it holds while the gun
sleeps (*read* 2026-12-18). In the routine's order:

| report | stored when | at |
|---:|---|---|
| 3 | a barrel's stroke is under way and goes on, or one starts; the lock back to value 9 with it | `0x10029fa6`, `0x10029fbb` |
| 4 | the stroke's shot is done: the capacitor pays value 2 and the next wake is value 3 ms on | `0x1002a08b` |
| 5 | no stroke under way, and the node dead (slot 2 answers 1) or no rounds | `0x10029f8d` |
| 6 | a capacitor (value 1 above 0) holding less than value 2 | `0x10029d0a` |
| 7 | the ready byte clear | `0x10029d27` |
| 2 | a gate (value 8 above 0), no target, and a lock (value 9 above 0); the lock back to value 9 | `0x10029f60` |
| 7 | the target past value 8; the lock back | `0x10029e37` |
| 8 | a cone (value 10 above 0) and the target off the barrel; the lock back | `0x10029edd` |
| 1 | a cone and the target inside it | `0x10029ef6` |
| 0 | past all of these, with no state word | `0x10029f7e` |

Outside the routine, 2 is stored by the constructor (`0x100295ba`), the link (`0x100296fc`),
the reset `0x1000` through slot 3 (`0x1002a112`) and the relink (`0x1002a167`), the last two
with the share 0 and the lock at value 9; and 3 by slot 3 whenever it is
handed a state word other than the one the gun holds (`0x1002a143`), with the share 0. So
letting go of the button reports a stroke until the gun next wakes.

- **A gun with no cone keeps its report through the gate.** Value 10 not above 0 skips the
  store of 1, and the lock counts only in report 1 (`0x10029f20`). No shipped round asks for a lock
  without a cone (*measured* over the 20 seekers): the two whose cone is past a right angle,
  `ba_b_04` and `ba_b_05` (3 rad, a cosine of −0.99), carry a lock of 0.
- **What it changes against a word worked out at the time** (*derived*): 4 stands through a
  whole interval though the magazine runs dry or the charge falls short under it, 3 through a
  stroke though the arm folds under it, and a gun that loses its target while it locks starts
  its lock again.
- **And the lock's share reaches 1.** The wake that takes the lock to 0 or under is still in
  report 1, and slot 10 runs after the wake (`0x1002d317`), so its 1 − lock ÷ value 9 passes 1
  and is held there; the next wake reports 0
  ([35-hud](../../35-hud/evidence/cockpit.md#the-guided-lock)).

openparkan stores it as read. C03 Mission 02's raid comes out the same over 24 draws of the
raider's stream whether the word is stored so or worked out from the gun's state at the time.

## A gun is ready once its arm is out

Status: *read*, and *measured*.

The ready byte is set by the turret, through the gun's **mount**. A mount is a
follower channel: a section-2 channel flagged 8, which joins the turret's list
at load (`0x10009120`).

**Pairing** (`0x10027170`, when the turret starts):

- The turret's channels are its yaw and pitch, then the followers in load order.
  A follower also flagged `0x40` is passed over.
- The *n*-th follower left takes the next gun (class 2 or 30) and the next arm
  (class 24), each found from just after the last one taken (`0x1002c3c0`), or
  none.
- *Measured*: on the hero turret, followers 4, 9, 21 and 25 take the cannon,
  plasma rifle, laser and missiles, and arms 8 to 11. A fitted gun part carries
  one follower of its own. On every controller but two, each follower finds a
  gun; `e_gun_bl_03` and `e_gun_tl_02` have a follower and no gun, and **they
  are fitted on nothing**, so the takt never meets an unpaired one: summed over
  the merged control system of each of the 458 shipped assemblies, 1,015
  followers and not one without a gun
  ([The two guns nothing carries](guns.md#the-two-guns-nothing-carries)).
  No channel carries the `0x2000` flag the takt treats apart.

**Each takt** (`0x10027ecd`), `0x10028200` moves each mount and returns its
gun's ready byte (`0x10027f51`):

1. **The arm's progress *p*** is read, or 1 where there is no arm. While
   *p* < 1 the mount heads for (1 − *p*) × its initial value + *p* × the pitch
   target, and **the gun is not ready**.
2. **Once the arm is out**, the mount heads for the pitch channel's target.
3. **A falling round adds an elevation.** The gun keeps its round's top speed
   (`+0x94`) and a gravity flag (`+0x98`), which is 1 when the round's mode is
   not 0 (`0x100297ef`). With *g* = the world's 10 × that flag and *d* the target
   from `TurretCenter` — the point a turret in `CIS_POINTTRACE` traces, less
   `TurretCenter`'s position (`0x1001b4f0`, handed in by the turret's takt,
   `0x10027f06`–`0x10027f51`) — the mount solves for the flight time, *t*² =
   2 (*A* ∓ √*D*) ÷ *g*² with *A* = *v*² − *g d*z and *D* = *A*² − *g*²|*d*|²,
   the lower arc first (`0x10028401`). It rises by the angle between the launch
   and the straight line × 0.83 ÷ the channel's span, signed by the z of
   `TurretCenter`'s direction.
   No solution leaves **the gun not ready**.
4. **Otherwise the gun is ready.** A mode-0 round skips step 3 (its gravity is 0,
   `0x100283e2`), and so does a turret in `CIS_MANUALCONTROL`. Every hero round is
   mode 0; the four mode-3 rounds are the flamers' (*measured*).

So on the hero (*derived*) **the cannon and the laser are ready half a second
after their arms start unfolding**, and **a gun selected with its number key is
ready half a second after the key**. The plasma rifle and the missiles are
never ready until selected, and a gun deselected mid-fold stops being ready at
once.

### A gun with no follower is ready from birth

Status: *read*, and *measured*.

A gun that gets no mount is never touched by the turret's takt. Its ready byte
(`+0x118`) has **two writers**: the gun's constructor, which sets it to **1**
(`0x100295b3`), and the mount step (`0x10027f51`). The shot's test
(`0x10029d1d`) is the only other reference to the field as a byte in
`Control.dll`. So a gun with no mount is **permanently ready**, takes no
elevation, and its round leaves along its barrel's own direction.

**A fitted gun part carries its own follower**, which joins the turret's list at
load (`0x10009120`), so the pairing finds it even when the turret record has none
of its own. *Measured*: `e_bnt_lt_01`, the Small Bunker's turret, has three
channels and not one flagged 8, but each `e_gun_fc_08` bolted to it holds a
follower (node 2, flags `0x8`, no control point) beside its class-2 gun — so the
bunker's two flamers are mounted, and a flamer's lobbed round is lifted like any
other.

*Measured* over the 458 assemblies, summed across each one's merged control system:
**1,015 followers against 1,034 guns**, and **19 assemblies fit more guns than
followers**, so 19 guns hang on nothing:

| gun | round mode | fittings | where |
|---|---:|---:|---|
| `a_l_01`, `a_l_02`, `a_l_03` | 0 | 1 each | the tushkan, the bird and the tent animal, whose root controller has a turret and a gun and no follower at all |
| `e_gun_lc_01`, `e_gun_lc_03` | 0 | 1, 5 | the gun a builder fills its battle slot with |
| `e_gun_ls_10`, `e_gun_ms_12` | 0 | 5, 5 | a builder module's **second** class-30 beam: the module brings one follower and two beams |

**Every one fires a mode-0 round**, so no lobbing gun is ever left unmounted, and
each of the 19 is a gun that wants no elevation anyway — an animal bites, a builder
beam reaches out to a site. Never the other way round: no assembly has a follower
that would find no gun
([The two guns nothing carries](guns.md#the-two-guns-nothing-carries)).

**Such a gun never has a target either** (*read* 2026-12-28). The turret keeps its guns in a list of its
own (`+0xc8`), and the one thing that puts a gun there is the pairing, one for each follower
(`Control.dll:0x100272a6`–`0x10027370`). The relink goes through that list and no other (`0x10028130`), so a
gun no follower takes is handed no target, whatever its turret traces, and with none its range is never
measured and its lock never starts.

## Where the round leaves, and which way

- **The muzzle** is the barrel channel's control point (+0x14), in world space,
  position and direction (`0x1002a302`): `Mgun_d` is 0.895 along +y on
  `Gun01_m1o1`.
- **The direction converges on the sight** when the gun sits on a turret and
  its round's controller is mode 0 (`0x1002a34c`). Every round but the four
  lobbed `bf_*_01` is mode 0.
  - The turret gives each of its guns two points: the yaw channel's second
    point and the pitch channel's point (`0x10028130`). On all 59 turret
    components those are **`TurretCenter` and `TargetDirect`** (*measured*).
  - The gun casts a ray from `TurretCenter` along `TargetDirect`, from 5 m to
    1,000,000 m, into the world's segment query (IWorld slot 7, `0x1002a768`).
  - The first hit, pushed out to at least 100 m (`0x1002a7be`), is the aim
    point. The round flies from its muzzle straight at it (`0x1002a610`).
- **With no hit** the round keeps its barrel's own direction.
- **No spread and no lead** are applied to the player's shot.

### What the sight ray meets

Status: *read*, `Terrain.dll:0x10024fd0`.

- **IWorld slot 7 walks the world's object tree** from its root
  (`0x100250c0`). Each object whose class bit is in the query's mask is tested
  against its bounding sphere and then through its interface `0x18` slot 6.
  Its children are walked the same way, and the nearest hit wins.
- **The sight ray's mask is `0xfff`**, every class (`Control.dll:0x1002adc0`),
  and it excludes no batch and no triangle.
- **A round's own query differs** (`Control.dll:0x1001d9d0`): it asks for classes `0x41e`
  only, and passes through triangles flagged 4 or 32 and batches flagged 8 or
  `0x200` ([26-damage](../../26-damage/)). So the sight can stop on a tree's
  leaves that the round then flies through.
- **The ground, and it is the first thing walked** — *read*. The world's
  **root object is the landscape**: `CLightning::Init` asks the world for its
  root through the same slot `0x30` the sight ray uses (`0x10071c33`,
  `0x10024feb`), asks that root for its class through the same slot `0x2c` the
  walk uses (`0x10071c41`, `0x10025101`), and **panics *"Root object is not a
  landscape"* unless the class is 1**. The walk admits an object whose
  `1 << class` meets the query's mask, through a table that is `1 << N` for
  N = 0..15 (`0x1002510f`, `Terrain.dll:0x1009a5f0`), and the sight ray's mask
  `0xfff` holds bit 1. The landscape answers interface `0x18` at its `+0x138`
  (`0x1001a174`, `0x1001a202`), and **slot 6 of that interface's vtable
  (`0x1009a3f8` + 0x18) is `CLandscape::GetFirstIntersectedFace`**
  (`0x100205c0`) — the very routine a round's ground test runs. So the sight
  ray does converge on the ground.
  - The control is the same enumeration: it also finds the object lists the
    walk descends into, the children at `[vtable+0x3c]` (`0x100254e4`,
    recursing at `0x10025520`), and an object that fails the class mask or has
    no interface `0x18` is skipped while its children are still walked.
- **The sight ray excludes no face, so a lake stops it** — *read*. Its query
  is `[0xfff, 0, 0, ?, 0, 0, 0, 0]` (`Control.dll:0x1002a68e` → `0x1001bca0`, then
  `0x1002a6c1`–`0x1002a6cd` zeroing the last four): no required or excluded
  world flags and no required or excluded class. A round's excludes world
  flags `0x208` *and* class `0x24`, and it is the **class** that carries the
  water: against the landscape `0x24` becomes the surface word's `0x02` and
  `0x01`, of which `0x02` is the water sheet on 3630 of 275882 faces, while
  `0x208` becomes the flags word's `0x20` and `0x80`, on none
  ([26-damage](../../26-damage/evidence/hits.md#the-query-record-and-what-a-round-excludes)).
  **So the sight stops on a lake's surface where the round it aims flies
  through to the bed.**

## The round's start

The round is created facing its direction with z up (`CreateObject` 9,
`0x1002a387`) and set up before it joins the game (`AddObjectToGame`,
`0x1002a58f`):

- **Owner** (property `0x7f`, `0x1002a3ed`): the id of the object whose control
  system holds the gun. That is **the whole robot**, since a unit's parts
  share one control system
  ([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)).
  The hit test skips that id, and the round's hit spares that object's nodes
  ([26-damage](../../26-damage/evidence/hits.md#whose-hit-it-is-and-whom-it-spares)).
  The call before it gives the round its gun's owner word, the clan
  (`ILifeSystem` slot 10, `0x1002a3dc`).
- **Level ratio:** property `0xb4`, the gun's `+0x180`.
- **Velocity** (*read*, `0x1002a44b`–`0x1002a4eb`). The gun asks the new round for
  its command, property `0x20`, the control's `+0x1bc` (`0x1002a414`,
  `Control.dll:0x1000ddc9`), and two kinds of round leave differently:
  - **One with no command** leaves at its top speed along its own y, the gun's kept
    `+0x94`, plus the shooter's world velocity (`+0x200`, which the body adds to its
    position each step, `0x10015920`). It is set with `SetWorldSpeed` (slot 6,
    `0x100045b0`).
  - **One with a command** leaves at the **shooter's velocity alone**, and is handed
    its command through `SetTangAccel` after it (slot 3, `0x1002a4eb`). **14 of the
    66 rounds** have one, all (0, 1, 0): the seven `bm_*` missiles and `fm_h_01`,
    and the six rockets `br_*` and `fr_l_01` (*measured*). Their load group, block
    entry 0, which runs as the round's controller loads (`0x10009408`), sets it with
    action 12, `IControl` slot 3 with v4..v6 × 0.001 (`0x100034ac`); none of the 66
    sets it anywhere else, and no round names action 13.
  - `SetWorldSpeed` takes the velocity **into the round's own frame**, through the
    transpose of its matrix `+0xb0` (`0x100144d0`, `g_FastProc`'s `+0x8c`), and
    stores it through `SetTangSpeed` (slot 5, `0x100044a0`) at control `+0x1c8`,
    where a machine keeps its velocity too
    ([24-motion](../../24-motion/evidence/states.md#the-pieces)). `SetTangSpeed` sets the
    **free-flight** byte, and while it is set the integrator does not pull the
    velocity toward the command (`0x100153f4`). A round with a command has it
    cleared at once: its `SetTangAccel` writes and clears whenever the byte is set
    (`0x10004407`–`0x1000442b`).
  - **So a missile thrusts.** From then the integrator moves each axis of its
    velocity toward command × top speed by at most the acceleration × the step, and
    stops there (`0x100153fa`–`0x10015626`). A round's live block is its authored
    one, copied at load (`0x10008ef0`) and left out of the recompute that doubles the
    acceleration (`0x1000fca6`, kind 9). All 14 accelerate along y alone, 10 to
    150 m/s² (*measured*): a winged SSM (`bm_m_04`) takes 4.5 s to reach its 45 m/s
    from rest, a rocket 0.4 to 0.8 s.
  - **Nothing holds a round to its top speed** (*read*). Every state of every
    round's controller, all 70 of the 66, carries `0x40000` (*measured*), which the
    step hands its three body routines as their third argument (bit 18 of the state's
    `+0x04`, `0x100053f4`, kept at `[esp + 0x34]` and read back for the attitude and the
    velocity at `0x1000588f` and `0x100058c5`). The integrator's last
    act, the clamp to the live block (`0x100158e7`–`0x100158f2`, `0x10016810`), tests
    that argument first, at `0x100158c4`, and so does the clamp where the step turns
    the velocity into the world (`0x1001461e`). The state's own velocity box, which
    that step does clamp to (`0x10001160`), is ±`FLT_MAX` on all 70. The free-flight and mirror test
    (`0x100158d0`–`0x100158e5`) comes only after that one. So a round with no command keeps what its shooter's velocity
    added along its axis for good, and a missile is pulled back to its top only by
    its own command.
  - A mode-0 round's sideways components, in its own frame, bleed off at 0.003 m/s
    per elapsed ms in its takt (`0x1000ceec`), unless its velocity is exactly its
    top-speed triple (`0x1000cebc`). A missile's acceleration across is 0 on all 14,
    so the bleed is all that takes a shooter's swing off it too.
  - A seeker's turn comes down with the round's speed along its axis over its top
    (`0x1000ce6c`–`0x1000ce98`): a missile leaving a raider at 12 m/s turns at a
    quarter of its rate until its thrust brings it up.
  - On a computer long on a round flies faster or slower than its speed, by the clock its steps add up on
    ([24-motion](../../24-motion/evidence/states.md#the-state-clock-is-a-single)).
  - *Against the recording*: the raid in Part 6 has a winged SSM strike 9.7 s after
    leaving a raider 405 m off. The read, the raider closing at 12.7, takes 10.2 s;
    a round held to its top speed would take 9.0
    ([What the recording has of the raid](ai-fire.md#the-line-every-gun-waits-on)).
- **Target:** the gun's target, through the round's interface `0x204` slot 16
  (`0x1002a514`), which sets its seeker's target (`0x1002cb00`).

## What a shot plays

Status: *read*, and *measured*.

### A fitted gun's flash and report

- **Guns with a shot group.** 34 guns name a section-5 group at record +0xc.
  It runs when a barrel starts its stroke and holds only actions 10 (start an
  effect), 4 (create one) or 10 with 11 (*measured*). An example is the
  builder's `gunf_builder`.
- **A fitted gun's own load group hangs its flash and its report on its
  barrel.**
  - 35 of the 117 fitted guns' controllers create 50 effects at load
    (action 4). All 50 are in time mode 4, and every one's first control
    point sits on a node a barrel channel plays (*measured*).
  - Action 4 hands the instance the node its first control point hangs on
    (`Control.dll:0x10002ad8`–`0x10002b1b`), unless an action 14 names another
    (*read*). So the effect takes its time from the barrel, as `hero_cannon`
    does below.
  - The Huge Cannon's `gun_can152_fx` holds two flash sprites and
    `gun_can_03.wav` (audible 12 to 100 m) from 0.01 to 1. So a tower's or a
    bot's cannon flashes and reports through each stroke. Its shot group adds
    `smoke_gunf_m_gun` (action 4, time mode 1, 3 s), but only on a gun with no clip
    ([Clips](guns.md#clips)).
- **A laser's, a taser's and a flame thrower's report hangs on a node** (*measured*).
  Of those 35 controllers, 12 have a sound among their action-4 effects, the
  cannons'; the other 23 make one more effect at load with **action 3**, on a
  node of the gun, and that is their only sound. None has both.
  - The 14 lasers' and 4 tasers' are `gun_las_01_sfx`, `_02`, `_03` and `_p` and
    `gun_tas_01_sfx`: time mode 1, 1 s, the sound from 10 to 100 m. Their shot
    group starts it with action 10 at each stroke, with the flashes.
  - The 5 flame throwers' are `gun_flamer_01_sfx` to `_03`, in time mode 4 on
    the node their barrel channel plays, as a cannon's. They name no shot group.
  - **A laser sounds twice a shot** (*derived*, and *seen*). Its effect and the
    taser's are folded (header flag `0x20`), with the trigger at 0.25 and 0.01: *t* passes the
    trigger going up, 0.125 s in, and at its crest, where it is exactly 1, the
    sound's update takes it as 0 ([11-effects](../../11-effects/evidence/sounds.md#type-2-is-a-sound))
    and passes the trigger again on the next one, 0.5 s in. Matched against the
    let's play's sound track, `gun_las_01.wav` is in Part 4 76 times and in Part
    2 six, and 21 of them follow another by **0.37 to 0.40 s**, where the two
    crossings are 0.375 s apart. Not every shot has the second: an update has
    to fall on the crest itself, so how many do goes with the frame rate
    (*inferred*).
  - **Nothing is heard of it as a mission starts**, though the load group makes
    it in mode 1, which runs at once: none of the recordings has a laser or a
    taser at its start. The second it lasts is over behind the loading screen
    (*inferred*).
    A gun made in play, a factory's new bot's, runs the same group in front of
    the player, so it should be heard once as the bot is made (*derived*; not
    looked for in a recording).
### The hero's guns

- **The hero's guns name no shot group.**
  - The turret's load group creates `hero_cannon`, `hero_prifle` and
    `hero_redlaser` at the barrel points, and the `*_sfx` effects at the
    `GH_*_sfx` points (action 4, `0x10002a8d`).
  - It binds the first three to the barrel nodes and the sound effects to the
    arm nodes (action 14, `0x10003031`).
- **Nothing starts them. They follow a node** (*read*):
  - **Action 14's second argument is a node** of the model, rebased by the
    part's first node (`0x10003053`), not a control point.
  - **An effect in time mode 4 takes its time from that node's phase**, through
    the owner's IAnimation slot 9 (`Effect.dll:0x10005d3f`,
    `AniMesh.dll:0x10005600`).
  - **The phase is the value of the channel that plays the node**: channels hand
    it over through IAnimation slot 10 each step (`Control.dll:0x10021a30`).
- **The gun effects follow the barrels** (*measured*). `hero_cannon`,
  `hero_prifle` and `hero_redlaser` are bound to nodes 13, 9 and 22, the three
  barrels. Each barrel's value is 0 at rest, 0.5 as the round leaves, then 1,
  then 0 again.
  - `hero_cannon` shows one sprite set from 0.01 to 0.5 and another from 0.51
    to 1, with its smoke and `H_fire_cannon.wav` from 0.01 to 1.
  - `hero_redlaser` and `hero_prifle` sound `H_fire_*.wav` from 0.25 to 1.
  - So the flash and the report play through each stroke, and on no other
    frame.
- **The missiles** have no barrel effect. Their launch is the round's own
  `hero_gunfire_missile` (mode 1, 5 s, `H_fire_missile.wav` in its first
  tenth).
- **The rounds' own effects** start when the round loads: `hero_cannon_bullet`,
  `hero_prifle_bulletA`/`B`, `hero_laser_bullet`, and the missile's engine,
  smoke and `hero_gunfire_missile`.
- How a sound emitter behaves across its window, once or looping, is
  [read in 11-effects.md](../../11-effects/evidence/sounds.md#type-2-is-a-sound).

### The sound of an arm

- **The `_sfx` follow the arms** (*measured*). The four are bound to nodes 11,
  7, 19 and 15, the first channel of each arm, and each is one `H_gh_*.wav`
  audible from 2 to 20 m, a one-shot with its trigger at 0.15. They are the
  arms' own sounds, not the shots'.
- **An arm sounds both ways** (*derived*). The arm channels carry no flag, so
  the node's value is the channel's: 0 folded, exactly 1 out, since an arm's
  progress ends on its end value and its channels head for it
  ([above](#the-heros-arms)). A one-shot sound plays as
  its time crosses the trigger going up, and takes a time of exactly 1 as 0
  ([11-effects](../../11-effects/evidence/sounds.md#type-2-is-a-sound)). So
  `H_gh_*.wav` plays **as a gun is selected**, when its arm passes 0.15 on the
  way out, and **again as it is deselected**, on the first update after the
  arm leaves 1. An arm folded before it was all the way out stays silent.
  Whether the channel meets exactly 1 rests on the arm's own channel update, the base component's,
  which is not read; the turret update's step (`Control.dll:0x100289f0`) is.
- **Selecting a gun also calls the game** (*read*): after the arm's state 1,
  `World3D.dll`'s toggle calls the callback its host handed it with (0, `0xe`)
  (`0x10010805`, the pointer at `0x1013b59c`, set at `0x10013ec2`).
  Deselecting does not. What the host does with `0xe` is not traced;
  `ui/game_resources.cfg` binds no weapon-selection sound (*measured*).
