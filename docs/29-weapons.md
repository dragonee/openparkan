# Weapons — guns, clips and rounds

What a weapon is made of, how it fires, what it spends, and what the stat panel
prints for it. The firing is in `Control.dll`'s gun class (component types 2
and 30); the numbers are in `guns.rlb` and `weapon.rlb`; the names are in
`objects.dlb` ([19-descriptions.md](19-descriptions.md)).

**Every claim is tagged**, as in [23-economy.md](23-economy.md): *measured*
is re-derived by `openparkan verify`, *read* comes from the disassembly at the
address given, *guess* fits the evidence and is not established.

## Three records make a weapon — *measured*

| record | `objects.rlb` | its controller | what the controller holds |
|---|---|---|---|
| the gun, `e_gun_<size><letter>_<NN>` (`EXTO`) | → `guns.rlb/o_gun_<size>a_<NN>` | one class-2 component: the gun | energy, rate, barrels, the round it fires, and a **slot** label `i_cNN_<size>` when it takes clips |
| the clip, `i_c<NN>_<size>_<mark>` (`INTO`) | → `guns.rlb/o_c<NN>_<size>_<mark>` | one class-2 component with a mass | the same energy, rate and round as its gun, and its own round count |
| the round, e.g. `bb_l_01` (`BULL`) | → `weapon.rlb` `.ctl`, `.ndp`, `.exp` | a projectile controller | speed, range, hit points, and the explosion that is its damage ([26-damage.md](26-damage.md)) |

So the `o_cNN` controllers are **ammunition clips**, not guns: the guns are the
`o_gun_*` controllers. The gun's letter splits by what it fires — `c` guns,
flamers, lasers and tasers; `l` rocket and missile launchers; `s` the mobile
builders (type 30, [32-builder.md](32-builder.md)); `f` the huge guns.

`openparkan.weapons.Armoury` reads all three: `gun(part)`, `clip(part)` and
`round(member)`.

## A gun is a capacitor, a magazine and a clock — *read*

The gun class (`Control.dll:0x100294c0`, 0x184 bytes, vtable `0x1003cbd8`)
reads four of its sixteen values; values 4–15 are zero on every shipped gun
and clip (*measured*).

| value | what it is | read at |
|---|---|---|
| 0 | the **magazine**: rounds the gun holds, an int; **−1 is unlimited** | parse `0x10029650` → `+0x124`; property 0x800 `0x1002bd14` |
| 1 | the **capacitor**: the charge the gun keeps ready; its draw tops it up ([23-economy.md](23-economy.md)) | parse → `+0x120` full; draw `0x10029a40` |
| 2 | the **energy a shot**, taken out of the capacitor | `0x1002a05e`; the stat panel's "wattage", MWt (property 0x1300) |
| 3 | the **interval**, ms between shots | `0x1002a085`; the panel's rate of fire is `1000 ÷ value 3` a second (`0x1002be7c`) |

**A shot** (`0x10029ca0`): no rounds left → no shot; the capacitor holding
less than value 2 → no shot, unless value 1 is 0 (the animals' guns fire
free); otherwise the gun fires, takes value 2 from the capacitor, sets its
level to `capacitor ÷ value 1`, and waits value 3 ms. Each round fired takes
one from the magazine unless the magazine is −1 (`0x1002a5e3`). The wait
starts only once the barrel has finished its stroke, so **value 3 is not the
whole time between shots**
([Firing, from button to round](#firing-from-button-to-round--read-and-measured)).

### What refills the capacitor — *read*, and *measured*

**Nothing but the power tick.** The gun is priced like every other part: its
class slot 5 (`0x10029a40`) answers what it wants of its channel over `dt`
seconds — **its `power` figure times `dt`, plus whatever its capacitor lacks of
value 1** — and its slot 6 (`0x10029a90`) takes the tick's level `r` and puts
`r × want − power × dt` into `+0x120`, then sets the component's level `+0x4c`
to `charge ÷ value 1`. There is no other writer of `+0x120` than the parse
(full, `0x1002967f`), a shot (`0x1002a06a`) and a dock's rearm.

- **Whose batteries.** Its carrier's, through the control system every agent
  but a projectile shares — a bot's own fitted battery, a building's own
  batteries, which its clan's generators refill, or a bunker's −1, which needs
  none ([23-economy.md](23-economy.md#a-battery-no-capacity-holds--read-and-measured)).
  Weapons are served on the last channel, after the engines, the repair, the
  devices and the shield, so they get what is left.
- **Against which clock.** The power tick, **250 ± 31 ms**
  (`Control.dll:0x1000c756`), about four times a second, not the gun's own
  takt and nothing in a data file.
- **At what rate.** **Every one of the 158 shipped gun and builder components
  has a `power` of 0** (*measured*), so the ask is exactly the lack and the
  grant exactly `r ×` it: at full power a capacitor is **whole again on the
  next tick**, and short of power it closes the fraction `r` of its gap each
  tick. The game adds the difference unguarded and clamps nothing, which with
  a power of 0 and `r ≤ 1` can neither overshoot value 1 nor go backwards.
- **The numbers** (*measured*, 158 components on 133 records — 93 `EXTO` guns,
  58 `INTO` clips and 7 on `BTLU` units): capacitors run **0.1 to 6400**, and
  **every gun's capacitor holds at least two shots** — the tightest is 2.00
  (`e_gun_bl_17`, `e_gun_ml_18` and their clips) and the loosest 6666.67
  (`e_tur_bb_11`). So no gun is ever stopped by charge on a single shot; what
  costs is sustained fire, 0.04 to 31.22 units a second at full rate against a
  bot battery's 5 to 34.5.
- **A gun with no capacity has no level, ever.** All three writers of `+0x4c`
  stand behind a `value 1 > 0` gate — the tick (`0x10029ae2`), the load setter
  (`0x10029b25`) and **the shot** (`0x1002a03d`) — so on the five animals'
  guns, the only ones with value 1 at 0 (`a_l_01`…`a_l_05`, *measured*), the
  level keeps the 0 the base component's constructor leaves
  (`0x1001f29c`, `0x1001f2cf`). A shot does not set it: it skips the whole
  capacitor block.

**Barrels.** A component's entries name the section-2 channels its barrels
are. One shot fires the next barrel in turn (`0x1002a0d2`) — so a 9-tube
launcher looses one rocket every stroke and interval — **or every barrel at
once when record +8 carries bit `0x2000000`** (`0x10029fcc`). Seven
multi-beam lasers and the three builders set it (*measured*). Either way a
barrel whose channel takes the previous channel's value (flag `0x40`,
[30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)) is
passed over (`0x10029ff5`).

**Firing** (*read*). The input tables send `MCMD_STATE` with
`CIS_CONTINUEFIGHT` (0x100) to `CICLS_MULTIGUN` while the fire button is held
and `CIS_SWITCHOFF` when it is released, after `MCMD_SELECT` picked a weapon
([14-controls.md](14-controls.md)). The gun keeps the state word
(`0x1002a100`); `CIS_SINGLEFIGHT` (0x200) fires once and clears itself
(`0x1002a09f`). The next section follows a shot from the button to the round.
The AI does not choose among its weapons: it scores each one
([How the AI fires](#how-the-ai-fires--read)).

## Firing, from button to round — *read*, and *measured*

### The button reaches the selected guns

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
  ([below](#who-may-drive-a-units-guns--read)).

**The class-24 components are the arms.** The only controller that has any is
the hero turret, which pairs four of them with its four guns (*measured*).
Each arm's channels play frames 42–48 on the arm nodes.

**An arm is an item** (*read*). Type 24 is built as the base component
(`0x10020800`, the factory's default at `0x1002d6ec`), the class a door or a
control pod is ([27-ownership.md](27-ownership.md#capture--read)).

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
  and `0x22` to the plasma rifle's and the missiles' (`0x1000ef4e`,
  `0x1000ef9e`). So two arms unfold and two stay folded.
- **What an arm is for**: a gun on it is not ready until it is out
  ([below](#a-gun-is-ready-once-its-arm-is-out--read-and-measured)).

### Who may drive a unit's guns — *read*

`World3D.dll`'s row handler is the unit's **manual controller**
(`CreateManManager`, interface `0x19`). `AniMesh.dll` builds one for every
agent (`0x10003470`).

- **Its permission method** (`0x1000ed20`) takes a component, or −1 for the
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
  [23-economy.md](23-economy.md): interface `0x204` slot 9 (`0x1002c3a0`) looks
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

### The gun's takt: a stroke, then the interval

A component is woken when its next-event time (`+0x10`, in ms) passes. The
time driver catches up, running several events in one frame if it has to
(`0x1002d2e2`). At each wake the gun's fire method either continues a barrel
stroke or starts one. It starts one only if all of these hold:

- its node has life: slot 2 (`0x10021820`, called at `0x10029cc3`) answers 1 at
  a life of 0, and the gun reports 5 as for an empty magazine (`0x10029f8d`). A
  stroke already under way is continued before the test (`0x10029cb9`), so its
  round still leaves. A gun part's node 0 is its turret's socket
  ([28-chassis.md](28-chassis.md#the-order-parts-load-in-and-what-a-slot-keeps--read-and-measured)),
  so a turret destroyed takes the gun's nodes, and the gun, with it
  ([26-damage.md](26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured));
- it has rounds (state 5 otherwise);
- its capacitor holds value 2 (state 6 otherwise);
- its ready byte `+0x118` is set (state 7 otherwise, `0x10029d27`). The
  constructor sets it (`0x100295b3`), and a turret's takt then rewrites it
  once its arm is out
  ([below](#a-gun-is-ready-once-its-arm-is-out--read-and-measured));
- its state word is non-zero.

Values 8–10 add a target gate: no shot at a target farther than value 8
(`0x10029e37`) or further off the barrel than value 10 allows (`0x10029edd`),
and a value-9 lock in seconds counted down first (`0x10029f2c`). The files
leave them zero, but **the gun fills them from its round**, so every gun has
a range gate and every guided gun a lock
([A guided gun waits for a lock](#a-guided-gun-waits-for-a-lock--read-and-measured)).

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

So **one shot takes 1000 ÷ rate ms of stroke plus value 3**, ~~give or take a
frame at each wake~~ and what its frames leave over, for the second half waits for the frame the
round leaves on (the hero's cannon is heard every 266.9 ms, not 250, *corrected* 2026-12-28,
[24-motion.md](24-motion.md#a-held-gun-loses-what-its-frames-leave-over--read-measured-and-heard)), and the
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

#### Where the takt stores the report — *read*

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
  store of 1, and the lock counts only in report 1 (`0x10029f20`). No shipped gun has a lock
  without a cone (*measured* over the 20 seekers): the two whose cone is past a right angle,
  `ba_b_04` and `ba_b_05` (3 rad, a cosine of −0.99), carry a lock of 0.
- **What it changes against a word worked out at the time** (*derived*): 4 stands through a
  whole interval though the magazine runs dry or the charge falls short under it, 3 through a
  stroke though the arm folds under it, and a gun that loses its target while it locks starts
  its lock again.
- **And the lock's share reaches 1.** The wake that takes the lock to 0 or under is still in
  report 1, and slot 10 runs after the wake (`0x1002d317`), so its 1 − lock ÷ value 9 passes 1
  and is held there; the next wake reports 0
  ([35-hud.md](35-hud.md#the-guided-lock--read)).

openparkan worked the word out from the gun's state when it was read; it now stores it as read.
C03 Mission 02's raid comes out the same over 24 draws of the raider's stream either way.

### A gun is ready once its arm is out — *read*, and *measured*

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
  ([The two guns nothing carries](#the-two-guns-nothing-carries--measured)).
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

#### A gun with no follower is ready from birth — *read*, and *measured*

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
other. **The case this page once worried about does not exist in the shipped
data.**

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
([The two guns nothing carries](#the-two-guns-nothing-carries--measured)).

**Such a gun never has a target either** (*read* 2026-12-28). The turret keeps its guns in a list of its
own (`+0xc8`), and the one thing that puts a gun there is the pairing, one for each follower
(`Control.dll:0x100272a6`–`0x10027370`). The relink goes through that list and no other (`0x10028130`), so a
gun no follower takes is handed no target, whatever its turret traces, and with none its range is never
measured and its lock never starts.

### Where the round leaves, and which way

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

**What the sight ray meets** (*read*, `Terrain.dll:0x10024fd0`):

- **IWorld slot 7 walks the world's object tree** from its root
  (`0x100250c0`). Each object whose class bit is in the query's mask is tested
  against its bounding sphere and then through its interface `0x18` slot 6.
  Its children are walked the same way, and the nearest hit wins.
- **The sight ray's mask is `0xfff`**, every class (`Control.dll:0x1002adc0`),
  and it excludes no batch and no triangle.
- **A round's own query differs** (`0x1001d9d0`): it asks for classes `0x41e`
  only, and passes through triangles flagged 4 or 32 and batches flagged 8 or
  `0x200` ([26-damage.md](26-damage.md)). So the sight can stop on a tree's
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
  is `[0xfff, 0, 0, ?, 0, 0, 0, 0]` (`0x1002a68e` → `0x1001bca0`, then
  `0x1002a6c1`–`0x1002a6cd` zeroing the last four): no required or excluded
  world flags and no required or excluded class. A round's excludes world
  flags `0x208` *and* class `0x24`, and it is the **class** that carries the
  water: against the landscape `0x24` becomes the surface word's `0x02` and
  `0x01`, of which `0x02` is the water sheet on 3630 of 275882 faces, while
  `0x208` becomes the flags word's `0x20` and `0x80`, on none
  ([26-damage.md](26-damage.md#the-query-record-and-what-a-round-excludes--read-and-measured)).
  **So the sight stops on a lake's surface where the round it aims flies
  through to the bed.**

### The round's start

The round is created facing its direction with z up (`CreateObject` 9,
`0x1002a387`) and set up before it joins the game (`AddObjectToGame`,
`0x1002a58f`):

- **Owner** (property `0x7f`, `0x1002a3ed`): the id of the object whose control
  system holds the gun. That is **the whole robot**, since a unit's parts
  share one control system
  ([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)).
  The hit test skips that id, and the round's hit spares that object's nodes
  ([26-damage.md](26-damage.md#whose-hit-it-is-and-whom-it-spares--read-and-measured)).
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
    sets it anywhere else, and no round names action 13. This page once said no such
    round was found.
  - `SetWorldSpeed` takes the velocity **into the round's own frame**, through the
    transpose of its matrix `+0xb0` (`0x100144d0`, `g_FastProc`'s `+0x8c`), and
    stores it through `SetTangSpeed` (slot 5, `0x100044a0`) at control `+0x1c8`,
    where a machine keeps its velocity too
    ([24-motion.md](24-motion.md#the-pieces--read)). `SetTangSpeed` sets the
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
    that step does clamp to (`0x10001160`), is ±`FLT_MAX` on all 70. **Corrected**:
    this page said the integrator's clamp held a round to its top in free flight
    too, skipped only for a mirror; it read the free-flight and mirror test
    (`0x100158d0`–`0x100158e5`) and not the one before it. So a round with no command keeps what its shooter's velocity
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
    ([24-motion.md](24-motion.md#the-state-clock-is-a-single--read-measured-and-heard)).
  - *Against the recording*: the raid in Part 6 has a winged SSM strike 9.7 s after
    leaving a raider 405 m off. The read, the raider closing at 12.7, takes 10.2 s;
    the clamp this page once had, 9.0
    ([What the recording has of the raid](#the-line-every-gun-waits-on--read-and-measured)).
- **Target:** the gun's target, through the round's interface `0x204` slot 16
  (`0x1002a514`), which sets its seeker's target (`0x1002cb00`).

### Guided rounds follow the turret's target

A gun's target (`+0x108`) is its turret's (`0x10028130`). The turret's target
is set through the unit's interface `0x204` slot 16, which also sets the
unit's own seeker.

**The AI and the player's target list set it** (*read*):

- **Four writers.** Of `Control.dll`'s 20 stores at `+0x94` and 16 at `+0x98`, four pairs are the turret's:
  its constructor's (0, −2) (`0x10027064`, `0x1002706a`), its set-target method's (`0x100280d0`, at
  `0x10028102`), the restore from a stream (`0x1002806f`), and **the trace's own**, which puts (0, −2) back
  once nothing in the world answers the id (`0x10028684`). This page had the second and the third alone.
- **One way in.** That method is reached only through the device interface's
  slot 16, `SetTarget` (`0x1002cb00`), which sets the unit's seeker too.
- **Seven callers.** Of the 116 calls at that slot's offset in all the modules, 28 push nothing before
  it, as this slot takes its pair in a register; read one by one, seven are it and 21 are other
  interfaces'. Five are in `Behavior.dll`'s fight code:
  - `0x10024b1b` and `0x10024f8f` aim, in the fight module's takt, both with the pair it has picked;
  - `0x10025107` clears the target with (0, 0) when the module is reset
    ([below](#when-a-turret-lets-its-target-go--read));
  - `0x100253dc` sits in `0x10025320`, which only the takt's playback branch
    calls (`0x10004f13`): it plays a recording's 'Targeting' and 'Fireing' back, with the id the
    recording names and part 0;
  - `0x10025aa5` sits in `0x10025a00`, which only the fight takt calls and only with `+0x5c` or `+0x60`
    set, which nothing ever sets ([31-packages.md](31-packages.md#the-fire-control--read)). It would aim at
    an object by its logic id, with a lead speed of 100. ~~Neither was read further.~~
- **The sixth caller** is the gun handing its target to its round
  (`0x1002a514`), and the seventh interface `0x202` slot 13 (`0x1002ee10`), the player's way in, below.
- **The fight module runs only while `MBehaviour` flag `0x40` is set**
  (`Behavior.dll:0x100050c5`). Taking the hero over clears it
  ([above](#who-may-drive-a-units-guns--read)).
- **The player's target comes in sideways.** `iron3d.dll` never calls slot 16,
  which is why this page's first search missed it: it calls **interface `0x202` slot
  13** (`Control.dll:0x1002edf0`), which passes its (id, part) pair straight to
  the device interface's slot 16 and ignores its own index argument. A machine's
  control system installs that same method (vtable `0x1003d1fc`, constructor
  `0x100314c5`). The next section follows it.

This page once concluded from the search that nothing sets the hero's turret
target in first-person play, so its guided rounds fly straight. That was
wrong: the player always has a target while anything is on its radar
([25-sensors.md](25-sensors.md#the-players-target--read-and-measured)).

### The player's target reaches the turret — *read*

Whenever the player's target list sets a target (`iron3d.dll:0x10090b6a`,
`0x100915d8`), and when a unit changes hands (`0x10060679`, `0x100606b2`,
`0x100606eb`), `0x10091a80` hands it to the unit's turrets:

- **The unit record's weapon entries** (`+0x68`, 36 bytes each, built by
  `0x1009fe50` from `0x10075b25`) keep a gun's component index at `+4` and, at
  `+8`, the index of the turret listed before it (`0x100759d3`).
- **For each entry whose turret may take input** (bit 0 of the manual
  controller's slot 6, `0x10091aff`), it calls interface `0x202` slot 13 with
  the target's object id and part 0 (`0x10091b13`). So the turret gets
  `SetTarget` (`0x1002cb00`, `0x100280d0`), and the unit's seeker gets the same
  pair.
- **The turret relinks its guns** (`0x10028130`): each gun takes the target
  (`+0x108`) — **except an unguided gun on a turret whose state word is
  `0x200`**, `CIS_MANUALCONTROL`, which gets none (`0x10028164`; value 9 below
  zero marks it unguided, below). Every turret is built in `0x200`
  (`0x10027103`) and no turret record sets another (*measured*), and a take puts
  a fighting unit's back there
  ([30-turrets.md](30-turrets.md#a-turret-handed-to-the-player-looks-ahead--read-and-seen)).
  So on a player's unit **only the guided guns receive the target** (*derived*).
- **A relink restarts each gun's lock** (`0x1002a160`): state 2, the lock back to
  value 9.

**Lead is the AI's too** (*read*). Property `0x54` on a turret is its lead speed
`+0xa8` (`Control.dll:0x1002ea10`). The fight module copies a gun's round speed
into it (`Behavior.dll:0x10024ba2`), and a turret in `CIS_POINTTRACE` aims at
the point where a target moving at its velocity (property `0x27`) **less the shooter's own**
(`Control.dll:0x100287fe`–`0x10028830`) meets a round at that speed (`Control.dll:0x10028640`), and
[a recording bears it out](#a-turret-follows-the-target-its-unit-has-lost--read-measured-and-seen). Nothing sets
it for the player.

### When a turret lets its target go — *read*

What a turret holds is the pair and nothing else: no place, no contact's record, no time. Each takt in
`CIS_POINTTRACE` it looks the object up by that id and asks it where it is
([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)). So what counts is who touches the pair,
and on which events (2026-12-28):

| the target | the turret |
|---|---|
| leaves the unit's radar, or passes 500 m | traces it on: the pass that finds none ends before the turret (`Behavior.dll:0x100249fe`) |
| changes clan, or is captured | traces it on: the trace asks its owner word for `0xfffe` alone, and no relation |
| dies | goes back ahead at once (`Control.dll:0x100286c4`), and keeps the pair |
| has the part the turret holds destroyed | goes back ahead (`0x1002871e`), until a pass hands it another part |
| is taken out of the world | goes back ahead, and the pair is (0, −2) (`0x10028684`); its guns are relinked to none (`0x10027fb2`) |
| is the hero, and boards a bot | traces him on, riding with the bot ([39-boarding.md](39-boarding.md#boarding--read)) |

And of the unit itself:

- **The fight module's reset** (`Behavior.dll:0x10025070`) hands every turret (0, 0) and puts it in
  `0x400` (`0x1002519e`), so it goes back ahead. It has two callers. One is the end of the behaviour's mode
  set (`0x10007004`, in `0x100067b0`), wherever that leaves the unit its fight: as the unit's record is
  bound (`iron3d.dll:0x10074d8d`), as the player lets it go or takes it at auto-driver level 2, all through the
  Wizard's words (`Wizard.dll:0x10002070` → `0x10003890`). The other is a shutdown's start (`0x10031b51`).
- **Taken by the player** at level 0 or 1 it is in `0x200`, looks ahead, and is handed the player's own target.
- **A new task, or fire mode 0,** touches nothing: a unit that has stopped fighting looks where its last
  target is.

**Going ahead** is what a trace that fails comes to: the takt writes the channels' first values and steps
to them at their rates (`0x1002763b`–`0x100276ca`).

**No last seen place is kept anywhere** (*read*). The radar module's lists and the three pickers keep logic ids
and look each up as they need it (`Behavior.dll:0x10023240`, `0x100254b0`, `0x100255a0`, `0x100256e0`), and the fire
control keeps a mode, two ids and a part (`+0x28`, `+0x2c`, `+0x50`, `+0x58`, `+0x68`).

**The fire control picks a target only every 1.98 to 2.94 s** (*read*, and *measured*). Its pick waits on a timer of
its own (`+0x40`, words 31 and 15, `0x10023eee`–`0x10023ef4`, asked at `0x10024092`), and it goes on with the one it
has in between, looked up afresh each pass. Neither a contact that leaves the list nor a request for another
mode or another id starts it sooner. Run in an emulator, the module's own code hands a target that has left the
list over for up to **2.68 s more**, 1.20 in the mean of 300 losses, and one a task has asked it to drop for up to
2.72 s, over 200. So a unit looks up at a new enemy as late, 1.2 s in the mean. openparkan picked every takt, and
since 2026-12-28 keeps the timer (`a_unit_keeps_the_target_its_fire_control_picked_until_the_next_pick`).

**openparkan** traced the live target already, and differed on five of these events, all put right 2026-12-28:

- a dead target was traced as a wreck until it was deleted, and one whose held part was destroyed for as long as
  no pass picked another;
- a turret with nothing to trace kept its last angle to the hull;
- one let go by the player, or shut down, was not reset;
- the hero aboard a bot was traced where he had boarded;
- its units' first target was handed over as to a turret never reset ([How the AI fires](#how-the-ai-fires--read)).

### A guided gun waits for a lock — *read*, and *measured*

**The gun fills values 8–10 from its round** when it links it, in the code that
also keeps the round's speed and gravity (`0x100297ef`):

- **Value 8, a range.** The round's range, its frame's `+108`, when that is
  positive (`0x100297e0`). With a seeker, the smaller of that and the seeker's
  reach, value 1 (`0x10029896`).
- **Value 10, a cone.** The cosine of the seeker's value 0 (`0x100298bc`), or −1
  with no seeker (`0x100298d5`).
- **Value 9, a lock.** The seeker's value 2 × 0.001, in seconds (`0x100298f1`),
  or −1 with no seeker (`0x10029907`). The gun's lock (`+0x170`) starts there.

**The gate** runs each time the gun would start a stroke, once its rounds,
capacitor and ready byte have passed
([The gun's takt](#the-guns-takt-a-stroke-then-the-interval)), and only while
value 8 is positive (`0x10029d3a`):

1. **No target.** With value 9 positive the gun reports state 2 and does not
   fire (`0x10029f60`). With value 9 at or below zero it fires as if there were
   no gate.
2. **Too far.** When the target's point (its part's where it names one,
   `0x1002a8c0`) is farther from the unit's position than value 8
   (`0x10029e28`, squared — value 8 is squared first unless it is `FLT_MAX`
   already, `0x10029dfc`): state 7, no shot, and the lock goes back to value 9
   (`0x10029e37`). **Report 7 is two refusals**: this one, and the ready byte
   clear before the gate is even reached (`0x10029d27`,
   [A gun with no follower is ready from birth](#a-gun-with-no-follower-is-ready-from-birth--read-and-measured)).
   **The point is the centre of one node's own sphere** — *corrected*
   2026-10-01. The gun's pair is an id and a node, and with a node other than
   −1 or −2 the routine asks interface `0x20` slot 3 with the pair and the
   request at `0x10048348` (`0x1002a936`–`0x1002a959`), whose fourth word is 1:
   the sphere of that node's level-0 slot. The turret hands its guns a node of
   0 or more whenever it has a target — node 0 for the player's, the picked part
   for an AI unit's
   ([The part the AI aims at](#the-part-the-ai-aims-at--read-and-measured)). The
   other branch (`0x1002a95b`–`0x1002a97f`), with the default request
   `{0xfff, 0, 1, 2}` at `0x10048238`, gets the object's node sphere
   ([24-motion.md](24-motion.md#finding-the-ground--read)), and a gun with a
   target does not reach it; this item once read that branch as the rule, taking
   both requests for the zeros their bytes are in the file. Only an object that
   does not answer `0x20` gives its matrix's position (`0x1002a9a5`). The
   **unit's own** position in the comparison is its node sphere's centre, asked
   with the default request (`0x10029dba`).
3. **Off the barrel.** With value 10 positive, the barrel point's direction and
   the line from the unit to the target are normalised. A dot product no greater
   than value 10 gives state 8, no shot, and the lock back to value 9
   (`0x10029edd`). Otherwise the state is 1.
4. **The lock.** While value 9 and the lock are both positive, a gun in state 1
   takes the time since its last wake × 0.001 off the lock and does not fire
   yet (`0x10029f2c`). In any other state it does not fire either.
5. **The shot.** Past the gate the gun fires when its state word asks, and
   starting the stroke puts the lock back to value 9 (`0x10029fbb`).

So the lock counts down whether or not the button is held: it needs a ready
gun and a target in range and inside the cone. It counts only at the gun's
wakes, and a stroke's wakes continue the stroke before the gate
(`0x10029cb6`), so it does not count during a stroke (*derived*).

*Measured*, on the hero turret `o_tur_ht_02`:

| gun | round | range, m | seeker: cone rad, reach m, value 2 ms | value 8, m | value 10 | value 9, s |
|---|---|---:|---|---:|---:|---:|
| 1, cannon | `bb_h_01` | 500 | none | 500 | −1 | −1 |
| 2, plasma rifle | `bp_h_01` | 150 | 0.25, 500, 250 | 150 | 0.9689 | 0.25 |
| 3, laser | `bl_h_01` | 1,000 | none | 1,000 | −1 | −1 |
| 4, missiles | `bm_h_01` | 350 | 0.85, 500, 4,000 | 350 | 0.6600 | 4 |

So for the hero (*derived*):

- **The plasma rifle and the missiles do not fire without a target.** Nor do
  they fire at one more than 150 m or 350 m away, or more than 0.25 rad or
  0.85 rad off the barrel. The target is the player's
  ([25-sensors.md](25-sensors.md#the-players-target--read-and-measured)).
- **They need the target held**: 0.25 s before each plasma bolt and 4 s before
  each missile. The missile's lock outlasts its 1,250 ms interval, so a
  launcher held on a target fires about 4 s after each stroke ends.
- **The cannon and the laser never meet the gate.** Their relink gives them no
  target ([above](#the-players-target-reaches-the-turret--read)), and an
  unguided gun with no target fires.

**What the HUD reads of the lock** (*read*, and *measured*). The gun's slot 10
(`0x10029be0`) keeps a share at `+0x17c`, and the time driver calls it every
frame (`0x1002d317`):

- in report 1 the share is 1 − lock left ÷ value 9, or 1 with value 9 not
  positive;
- in report 4 it is the wait's progress;
- otherwise it is left alone;
- it is held to 0..1.

Interface `0x202` slot 10 hands it out as property `0xf00`
(`0x1002eaa0`). Linking a round copies the 27-word block of the round's frame,
from its `+20`, into the gun's `+0x9c` (`0x100297a4`). Property `0x64` hands
that block out (`0x1002e60b`). The HUD reads its `+0x60`, which is the frame's
`+116`, and draws a lock only for the value 16. *Measured*: `+116` reads 16 on
exactly the 20 rounds of `weapon.rlb` that carry a class-17 seeker, and on no other
round. What
the HUD draws is [35-hud.md](35-hud.md#the-guided-lock--read)'s.

*Measured* over the 66 rounds in `weapon.rlb`: every one has a range, so every
gun that loads one keeps a range gate. 17 of the 20 seekers carry a lock.
The guns of `ba_b_04`, `ba_b_05` and `ba_m_04` (value 2 of 0) fire untargeted.

### How a round ends — *read*, and *measured*

A round's controller names three groups in its 84-byte block: entry 2 runs on
a hit (`+0x4e4`), entry 3 at the map edge (`+0x4e8`) and entry 4 at the end of
its range (`+0x4ec`). On all 66 rounds (*measured*):

| group | action | what it does | rounds |
|---|---|---|---|
| hit | 17 (`0x100033d0`) | clears invulnerability and **kills the round** through `ILifeSystem`, so its own `.ndp` explosion goes off where it stopped | 63 |
| hit | 15 (`0x10003341`) | marks it dead and takes it out of the collision pass, with no explosion | the 3 builder beams |
| map edge | 15 | the same | all 66 |
| range | 27 (`0x100030ce`) | **explodes it with a named `.exp`**: `<round>_end.exp` on bullets, beams and shells, `<round>r.exp` on rockets and missiles | 58 |
| range | 17 or 15 | as above | the animal shots and builder beams |

Each group also starts with action 0, which stops the body (`0x10002926`).
Where a round carries a tracer, the group stops it (action 19) or starts a
hit effect (action 10). The hero's missile explodes at range with
`bm_h_01r.exp`, 200 in 10 m. Its hit `.exp` is 170 in 7 m. The other three
hero rounds hit directly (*measured*).

**A range is the path flown** (*read*). Each tick the round's remaining range
(`+0x4c8`, from `.ctl` +108) is compared with the length it moved that tick,
the distance from where it began the tick to where it is now (`0x1000cfc6`):

- **A longer move** is cut to what remains, and `+0x664` is set
  (`0x1000cfd0`–`0x1000d069`), so block entry 4 runs next.
- **Either way** the length comes off the remaining range (`0x1000d070`).
- **A guided round that turns** spends its range along its curve, not as
  distance from the muzzle (*derived*).

**Nothing else changes over the flight.** A round hits for its `.ndp` hit
points plus its `.exp` damage, times the level ratio
([26-damage.md](26-damage.md#a-hit-from-the-round-to-the-node--read)), and no
term in that is distance. So a round hits as hard at the end of its range as
at the muzzle, and not at all beyond it (*derived*).

**The hero's four rounds** (*measured*):

| gun | round | m/s | range, m | at range | what it plays |
|---|---|---:|---:|---|---|
| cannon | `bb_h_01` | 350 | 500 | `bb_h_01_end.exp`, kind 2, 1 | `bb_h_01_end` |
| plasma rifle | `bp_h_01` | 150 | 150 | `bp_h_01_end.exp`, kind 2, 1 | `pls_h_end` |
| red laser | `bl_h_01` | 10,000 | 1,000 | `bl_h_01_end.exp`, kind 2, 1 | `bl_h_01_end` |
| missile | `bm_h_01` | 70 | 350 | `bm_h_01r.exp`, kind 3, 200 in 10 m | `exp_m_mis` |

- **The three puffs are one effect**: 1.5 s of two type-7 smoke bursts
  (`smoke_g`, `smoke_g_add`, bit 8 set) and two type-4 `glow_eng` sprites,
  under the `Smoke` settings switch
  ([11-effects.md](11-effects.md#which-effects-run-the-settings-switch--read-and-measured)).
- **The missile's is a blast**: 3 s of `expl5`, `fire_smoke_w`, a light and
  `hit_mis_metal.wav`, under `Explode`.
- **Where and how big.** All four `.exp` carry placement 0. Action 27 plays
  them through node 0's damage stage, so each goes off at the round's
  bounding-sphere centre along its second axis, scaled by the `.exp` radius.
  That axis is the flight direction, since a round is created facing it
  (*derived*)
  ([11-effects.md](11-effects.md#what-an-explosion-plays--read-and-measured)).
  It is slot 0 they play for want of another: a round that met nothing holds a contact record
  with no object, which asks for slot 11, and none of the 58 `.exp` of a range's end names one
  (*read* and *measured* 2026-12-23, same section).
- **A puff strikes nothing** (*derived*). A kind-2 hit takes its node from
  the round's contact record, and a round that ran out of range has none.
- **A round that leaves the map box first** is removed with no puff. That
  includes the box's doubled top, which is 2 × the land's highest point
  ([26-damage.md](26-damage.md#the-hit-test--read-and-measured)).

### A beam outlives its round — *read*, and *measured*

**None of the three groups deletes the round at once** (*read*):

- **Action 15** (`0x10003341`) marks the owner word `0xfffe` and, unless the
  agent is a building or carries `+0x104` bit `0x10000000`, sets the death time
  `+0x59c` to the clock `+0xe4` plus the controller's `+92` (`+0x4b8`,
  `0x10003375`–`0x1000339b`), then sends the object message `0x15` with 7.
  That is the same death time a dead unit gets
  ([26-damage.md](26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured)).
- **Action 17** kills the round through `ILifeSystem`, which takes the same path.
- **Action 27** (`0x100030ce`) swaps node v4's explosion for the named `.exp`, deals
  that node minus the life at `+0x590` (`0x1000330d`–`0x10003319`, through
  `0x10010f30`), runs its stage, and puts the old explosion back. Node 0 is out
  of life, so the round is dead.

Each way, **the round stays in the world for its controller's `+92` ms**, with its
body stopped by action 0, until the control tick calls `KillGameObject`. Its
effect manager, and every effect on it, goes with it.

**Every beam round restarts its bolt as it stops** (*measured*):

- 23 rounds in `weapon.rlb` create an effect with a type-5 bolt at load: the 16
  lasers (`bl_*`), the 4 tasers (`bt_*`) and the 3 builder beams (`bld_*`).
- On all 23, the hit, edge and range groups each run action 10 on effect id 0,
  that bolt, in time mode 1, before their 17, 15 or 27.
- The lasers' and tasers' bolt effects last **0.75 s** and their `+92` is 3000.
  The builder beams' `builder_tail` lasts 10 s and their `+92` is 11000.
- The cannon, the plasma rifle and the other rounds stop their tracers with
  action 19 instead.

**`hero_laser_bullet`**, the hero's laser round's bolt effect (*measured*):

- header time mode 0, duration 0.75 s, flags `0x1010`: keep running while the
  attach point is hidden, and take the manager's target point;
- two bolts over the window 0 to 1, fading 1 → 0: `NE_Laser_R`, widths +24 and +28
  of 0.4, and `NE_Laser_Y`, 0.1;
- both materials add (flags 8) the grey, alpha-striped `LASER.0` with a black
  diffuse, `NE_Laser_R` under an ambient of (255, 26, 26) and `NE_Laser_Y`
  under (255, 255, 0).

**Where a beam starts** (*read*):

- As the round is made, the gun asks it for interface `0x13`, its effect manager,
  and calls slot `0x44` (`0x1002a517`–`0x1002a56d`). It passes the pair (the
  shooter's id, node 0), 2, and the muzzle's world point.
- The manager (`0x10004c50`) keeps the pair at `+0x94`/`+0x98`. It looks the
  shooter up, takes that node's matrix (`AniMesh` interface `0xb`, slot `0x10`),
  and stores the point in the node's frame at `+0x9c`
  (`[0x1001e0bc]` slot `0x84`).
- On every manager tick (`0x10003d6c`–`0x10003e34`) the manager takes the node's
  matrix again and carries the point back into the world (slot `0x18`). It then
  hands the point to every instance that asked for it (`0x10007b60`), and a bolt
  takes it as its start (`0x10003070`).

So **a beam runs from the muzzle to where the round is**:

- the muzzle end rides on the shooter's body, and the far end stays where the
  round stopped;
- the beam is drawn at full strength while the round flies, since mode 0's
  time is 0 until something sets it;
- once the round stops, action 10 runs the bolt's time over 0.75 s, and its
  fade falls straight from 1 to 0 (`0x10002dd4`);
- the bolt's effect has no flag 2, so it holds at the fade's 0, which draws
  nothing (`Terrain.dll:0x1002887e`), until the round goes 3 s after it stopped.

A laser round crosses its 1,000 m in a tenth of a second, so the beam stands for the
flight and **0.75 s after it, fading** (*derived*). The manager updates an instance
only every 100 ms ([11-effects.md](11-effects.md#how-an-effect-runs--read)), so the
fade steps and its last step can land up to 0.1 s later.

**Measured** on the recording of Mission 01 (30 fps, the game drawing about 20):

- The hero fires the cannon and the laser together from 132 s. The laser's muzzle
  glow shows every 0.47 to 0.5 s: a 250 ms stroke and 200 ms of wait.
- Consecutive beams overlap, so the beam never goes out while the button is held.
- The last glow is at 135.07 s, and the round leaves 125 ms into the stroke,
  about 135.19 s.
- Measured on its middle, the beam stays at the brightest the video holds until
  135.73 s, dims, and is gone by 135.97 s. That is 0.78 s after the round
  left, and 0.9 s after the glow.
- Over the lavender sky it is pink with a white core. The only red anywhere in
  its textures and materials is `NE_Laser_R`'s ambient, so the ambient colours it
  (*seen*).

### What a shot plays — *read*, and *measured*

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
    ([below](#energy-or-clips--measured)).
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
    sound's update takes it as 0 ([11-effects.md](11-effects.md#type-2-is-a-sound--read-and-measured))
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
- **The hero's guns name none.**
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
- **The `_sfx` follow the arms** (*measured*). The four are bound to nodes 11,
  7, 19 and 15, the first channel of each arm, and each is one `H_gh_*.wav`
  audible from 2 to 20 m, a one-shot with its trigger at 0.15. They are the
  arms' own sounds, not the shots'.
- **An arm sounds both ways** (*derived*). The arm channels carry no flag, so
  the node's value is the channel's: 0 folded, exactly 1 out, since an arm's
  progress ends on its end value and its channels head for it
  ([above](#the-button-reaches-the-selected-guns)). A one-shot sound plays as
  its time crosses the trigger going up, and takes a time of exactly 1 as 0
  ([11-effects.md](11-effects.md#type-2-is-a-sound--read-and-measured)). So
  `H_gh_*.wav` plays **as a gun is selected**, when its arm passes 0.15 on the
  way out, and **again as it is deselected**, on the first update after the
  arm leaves 1. An arm folded before it was all the way out stays silent.
- **Selecting a gun also calls the game** (*read*): after the arm's state 1,
  `World3D.dll`'s toggle calls the callback its host handed it with (0, `0xe`)
  (`0x10010805`, the pointer at `0x1013b59c`, set at `0x10013ec2`).
  Deselecting does not. What the host does with `0xe` is not traced;
  `ui/game_resources.cfg` binds no weapon-selection sound (*measured*).
- **The missiles** have no barrel effect. Their launch is the round's own
  `hero_gunfire_missile` (mode 1, 5 s, `H_fire_missile.wav` in its first
  tenth).
- **The rounds' own effects** start when the round loads: `hero_cannon_bullet`,
  `hero_prifle_bulletA`/`B`, `hero_laser_bullet`, and the missile's engine,
  smoke and `hero_gunfire_missile`.
- How a sound emitter behaves across its window, once or looping, is
  [read in 11-effects.md](11-effects.md#type-2-is-a-sound--read-and-measured).

## Energy or clips — *measured*

- **Lasers and tasers need no ammunition.** All eight laser and four taser
  guns in the catalogue (the `_`-coded and huge ones aside) have magazine −1, no slot label, and no clip in any
  assembly. **The pumping laser is the exception**: it takes "Pumping shell"
  clips of 30–50.
- **Cannons, howitzers, the rail gun, flamers, rockets and missiles take
  clips**: 27 guns label their slot, and in the shipped assemblies 588 fitted
  guns hang exactly one clip while 318 hang none — each on the side its label
  says.
- **Every gun still pays energy a shot.** A cannon's is small (0.1–1), a
  laser's large (3.2–35), the rail gun's 12.5 — so at full rate lasers ask
  4.6–11.2 a second of their machine's power, cannons under 1 (*derived*).
- **The enemy variants have no magazine.** The eleven `_`-coded guns repeat a
  player gun's numbers with magazine −1, and the nine huge `fc`/`fl` guns fire
  every 2 s for 0.01 a shot (the huge missile launcher every 250 ms).
- **A launcher's magazine is its tubes**: 4, 9, 16 or 36, on 13 of 16. The
  winged SSMs hold 1 or 2 in three tubes.

## Clips — *measured*, and *read*

A clip carries its gun's values 1–3 and its gun's round — on all 58 clips in
`objects.dlb`, against 2 paired at random — and its own round count and mass,
both rising with the mark: 75 mm 300/400/500, 37 mm 300/600, medium cannon
60/100, rocket packs 9/18 or 16/32, winged packs 1/2 or 2/4.

**A fitted clip becomes the gun's magazine** — *read*, and *measured*. A clip is an
internal part: the loader re-parses the gun's class-2 component from the clip's record
([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)).
The gun class's parser (`Control.dll:0x10029650`) sets the capacitor full from value 1
and the **rounds left** (`+0x124`) from value 0 — the clip's round count. The base
parser appends barrels only from a record's entries (`0x10021dc4`), and all 58 clips
declare none, so the gun keeps its own barrels (*measured*).

*Seen* in "Let's Play - Parkan: Iron Strategy, Part 8 "Brute Force"" (Q5lESz4E-dw) at
4:17.8: C04 M01's *LWW-1 Warrior* shows 18 rockets a launcher and 60 shells a cannon, its
clips' counts, where the guns' own records say 9 and 200. openparkan gave every gun its own
record's until 2026-12-23, which was wrong on 221 of the 238 assemblies with a clip; and as an
AI gun waits 30 ÷ the magazine s and up to as much again before a shot (`0x1001b5ec`), it was
wrong in how fast they fired too.

**The clip takes the shot group as well** (*read*, and *measured*). The base parser puts the
clip's record in the device's record pointer (`+0x48`, `0x10021d61`), and a shot runs the group
that record names at `+0xc` (`0x1002a23c`–`0x1002a245`), where −1 runs none (`0x100221e5`). All
58 clips name −1. So a gun fed by a clip never runs the shot group its own controller holds:
122 of the 379 fitted guns whose record names one, 113 of them cannons and howitzers whose group
makes `smoke_gunf_b_gun` or `smoke_gunf_m_gun`. *Seen*, in the same recording: as the flash of
the *LWW-1*'s cannons is cut its barrels stand clear (4:54.5), and through the zoom the view is
clean from one frame to the next (11:44.2). The 32 fitted guns of four kinds that name such a
group and take no clip, the *LSW-1 Warrior*'s among them, should smoke at each shot; that is not
seen, for its fight at 7:10 is all explosions.

**There is no reload.** Every write of the rounds left was searched: the constructor
(`0x100295c4`), the parser (`0x100296d5`), a restore from a stream (`0x10029ba6`), each
shot taking one unless the magazine is −1 (`0x1002a5e3`), and `IControl`'s set
(`0x1002c374`), which is what the dock uses. A gun fires its clip round by round,
every interval, until it is empty, and then only a dock refills it.

A docked unit's guns gain 10% of the magazine a second, at least one round,
reading property 0x800 (magazine) and writing 0x700 (rounds left)
(`Behavior.dll:0x100181e0`, [27-ownership.md](27-ownership.md)).

## What the stat panel shows — *read*

`iron3d.dll:0x1006f300` fills a weapon's panel from its first device:

| row | source |
|---|---|
| Wattage, MWt | value 2, the energy a shot |
| Rate of fire, 1/s | `1000 ÷ max(1, value 3)` |
| Damage, HP | the round: the sum over its nodes of hit points plus level ratio × `.exp` damage (`Control.dll:0x10013620`) |
| Blast, m | the round's blast reach (`0x100136c0`): node 0's explosion radius, raised to each other node's distance from node 0 plus its radius, whatever the explosion's kind — a direct hit's 1 m shows as 1.0 ([38-designs.md](38-designs.md#a-parts-box--read)) |
| Range, m | the round controller's **+108** (`iron3d.dll:0x1006f4a0`), which `Control.dll:0x1000cfd0` also uses to hold a round within that distance of where it was fired |

The gun computes damage and blast from a sample round it spawns in its
slot-1 method (`0x100296f0`).

Seven lasers print a number instead of `damage` in `objects.dlb`. Each is
exactly **the beams it fires at once × one round** — 1350 = 3 × 450 on the
Large Red Laser, 840 = 2 × 420 on the Medium Dbl R.Las — counting the barrels
whose section-2 record names a control point (*measured*).

## The rounds — *measured*, and *read*

- **Speed** is the round controller's third triple, **range** its +108.
  Every laser and taser round flies at 10,000 m/s — a beam; lasers reach
  1,000 m, tasers only 90–130. Bullets fly at 250–500, rockets and missiles
  at 35–100, flame at 40–50.
- **Hit kind** is the `.exp` kind: bullets, beams, tasers and the rail gun hit
  one node directly; howitzer shells, flame, rockets and missiles blast.
  No other "damage type" field was found: a taser and a laser differ only in
  their numbers.
- **Missiles are guided and rockets are not.** The rounds of all ten missile
  launchers carry a class-17 seeker; those of the six rocket launchers do not.
  The two howitzer shells carry one too.

## Guided rounds differ in how hard they steer — *read*, and *measured*

A seeker keeps `cos(value 0)` as its cone (`Control.dll:0x100247a0`). Each tick
the round's own control system asks it for a heading (`0x1000ccc5`): the seeker
answers only while its target is within **value 1** m and inside the cone
(`0x100247c0`). The round then turns towards that heading on each axis at up to
its **controller's turn rate** — the frame's fourth triple, the same field that
turns a machine ([24-motion.md](24-motion.md)) — which clamps the command
(`0x1000cde5`). So how well a guided round follows a target is two numbers:
how wide it looks, and how fast it can turn.

| round | cone, rad | follows within, m | turns, rad/s | lock, ms (value 2) |
|---|---:|---:|---:|---:|
| missiles, tiny to large (`bm_t/l/m/b_01`) | 0.80–0.95 | 500 | 1.2–1.6 | 3,000–5,000 |
| huge missile (`fm_h_01`) | 1.57 | 700 | 1.3–1.4 | 3,500 |
| winged SSMs (`bm_m/b_04`) | 0.70 | 500 | 0.5 | 7,000–10,000 |
| howitzer shells (`bb_m/b_02`) | 0.26–0.27 | 350–400 | 0.35–0.40 | 500–750 |
| rockets (`br_*`, `fr_l_01`) | no seeker | — | 1.52, unused | — |

*Measured*: every missile round looks wider and turns faster than both guided
shells. A howitzer shell corrects gently inside a 15° cone; a missile looks
through about three times the angle and turns three to four times as fast; the
winged SSMs look wide but turn slowly.

**The steering** (*read*, `0x1000cd0a`):

- **Two angles.** The seeker's heading, in the round's frame, becomes the angle
  of its z against its y and of its x against its y (`0x1000cd6d`).
- **±π/2 when the target is abeam.** When the forward part is 0 the angle is a
  quarter turn, signed; `0x100430d4` holds π × 0.5, set at load (`0x1000d9f0`).
  That is all the "scale on the steering command" is.
- **One tick.** Each angle is divided by the tick (× −1000 ÷ ms,
  `0x1000cd7d`) and clamped to the turn rate. A round asks to swing onto its
  target within one tick, and the turn rate is what slows it.

**The velocity turns with the round** (*read*). The two angles are a **spin**, not a
heading: the round hands them to its own `IControl` slot 4 (`0x1000cea8`), which writes
the control's `+0x1d4` (`0x10004440`), and with no answer from the seeker it hands it
zeros (`0x1000cc94`–`0x1000ccbd`, `0x1000cea0`). The round's takt then runs its state
steps (`0x1000cbf9`–`0x1000cc7c`), each through the machine's own step (`0x10005370`):

1. the frame `+0xb0` is kept as the step's start, `+0xf0` (`0x100145b0`, at
   `0x1000539a`);
2. the velocity, kept in the round's own frame at `+0x1c8`, is turned into the world
   by that start frame (`0x10014610` at `0x10005406`, `g_FastProc`'s `+0x1c` at
   `0x10014756`);
3. the spin turns the frame: `+0xb0` becomes the step's rotation × `+0xf0`
   (`0x10014780` at `0x100058c0`, `0x10014e43`);
4. the velocity is integrated in the frame (`0x100153c0` at `0x100058ce`), and
5. the body moves by the world velocity of step 2 (`0x10015920` at `0x10005914`).

Nothing turns the velocity back into the old frame: so whatever the frame turns, the
velocity turns with it, a step behind. There is no lag for thrust to pull round, and a
missile does not slide outward in a turn. openparkan kept it in the frame already, as a
stand-in, and has it right; its hit rate does not move on this count.

**Value 2 is the gun's lock**, in ms. The seeker's own methods read value 0
(`0x100247a0`) and value 1 (`0x100248d6`), and no request for value `0x302`
is aimed at a seeker. That scan once made this page call value 2 unread.
But the gun asks the round's device getter for ids 10, 11 and 12 when it loads
the round, and those are the seeker's values 1, 0 and 2 (`0x1002b738`,
`0x1002b75e`, `0x1002b784`). Value 2 becomes the gun's value 9
([A guided gun waits for a lock](#a-guided-gun-waits-for-a-lock--read-and-measured)).

A seeker's target is the gun's target, handed to the round as it leaves
([The round's start](#the-rounds-start)). A turret's gun has its turret's
target, and a unit the player drives has the player's: the target list is
that unit's (`iron3d.dll:0x10091a80`). **The seeker steers at the centre of
the own sphere of the node it was handed** (`Control.dll:0x100248b6`, the
request at `0x10047a68` with a fourth word of 1) — *corrected* 2026-10-01 from
"the target's node sphere's centre": node 0's for a round the player fires, and
for an AI unit's the part its fight module aims at
([The part the AI aims at](#the-part-the-ai-aims-at--read-and-measured)). A
seeker whose node has no life left takes node 0 in its place, and stops
steering when node 0 has none (`0x10024836`–`0x10024860`). A winged SSM
(`bm_m_04`: mode 0, 45 m/s) flies straight at that point, so a crest between it
and a tower on a hill takes the missile.

## How the AI fires — *read*

`Behavior.dll`'s **fight module** (`0x10023ff0`) runs from the behaviour takt
while `MBehaviour` flag `0x40` is set. It never picks one weapon. It aims
every turret and lets every gun fire when that gun's own score allows.

**The target.** The module picks one target for the unit on a timer, by the
selector's mode of [25-sensors.md](25-sensors.md): none, fixed, nearest,
units only, or weighted by the areal figure (`0x100240ae`). With the target it
picks **a part of it**, the node it will aim at
([below](#the-part-the-ai-aims-at--read-and-measured)).

**One line for the whole unit.** Before any turret or gun is looked at, the
module works out once whether the unit has a clear line to that part
(`0x10024464`–`0x10024989`,
[below](#the-line-every-gun-waits-on--read-and-measured)). Every gun waits on
that one answer.

**Each turret** in the module's table (`MBehaviour+0x64c`: 52 bytes a turret,
88 a gun) is aimed at it (`0x10024b1b`–`0x10024c51`):

- the unit's turret target is set (interface `0x204` slot 16) to the pair of
  the target's id and the part's node;
- the turret's lead speed is set to **its fastest gun's** round speed
  (property `0x54`, [below](#the-lead-is-the-turrets-fastest-gun--read-and-measured));
- the turret is put in `CIS_POINTTRACE` (`0x400`).

**Each gun is scored.** Its record (`0x1001b4b0`) keeps its round's damage
(property 6), its round's speed *v* (property `0x54`), its magazine (property
`0x800`), and the round frame's flags and range. Then:

- **Heavy rounds are held back.** A gun whose round does **more** than 10,000
  damage (property 6 against `0x1005994c`, `0x10024d02`–`0x10024d2e`) fires only at
  a target whose id has 3 in its `0x0f000000` nibble (`0x10024d30`–`0x10024d3e`).
  - **The nibble is the object id's class** (*read*). `iron3d.dll`'s game-message
    handler switches on `(id >> 24) & 0xf` (`0x1006016b`, `0x100606fe`) and hands
    class 3 to the level's **building** list `+0x71c` and class 4 to its **unit**
    list `+0x720` — the two lists [42-selection.md](42-selection.md#not-established)
    and [36-factory.md](36-factory.md) select from. `World3D.dll:0x10001853` filters
    an object list by the same field, its flag `0x40` admitting class 3 and `0x20`
    class 4. So **the AI fires a winged SSM only at a building** (*derived*), which
    is what a 45–60 m blast at 700 m is for.
    *Seen* on C03 M02 ("Let's Play - Parkan: Iron Strategy, Part 6",
    -yNnsqudMzw, 13:44–13:54): the raider, `32_m_w2` with two `e_gun_ml_18`,
    lands a winged SSM on the player's Small Bunker from 292 m. The engine,
    before it held heavy rounds back, spent both on the hero it passed on the
    way.
  - **The bar separates cleanly** (*measured*): 3 of the 62 `e_gun_*` records with
    a round do 10,000 or more — `e_gun_bl_17` (`bm_b_04`, 100,000) and
    `e_gun_bl_18` and `e_gun_ml_18` (`bm_m_04`, 60,000), the three winged SSM
    launchers — and the next gun down, the huge missile launcher's `fm_h_01`,
    does 3,000.
  - **The nibble is in no shipped file** (*measured*): over the 864 objects the 33
    missions place, the logical id's nibble is 0 on the 463 owned ones and `0xf`
    on the 401 scenery, never 3. It is a runtime id, minted as the object is
    registered.
- **Distance** (`0x1001b9f0`). **A round whose frame flags (`.ctl` `+116`, the
  record's `+0x34`) carry bit `0x10` scores 1.1, and bit 8 scores 1.0, wherever the
  target stands.** Any other rises from 0 to 1 over the first 5 m (0 m for an
  animal, `+0x44`), holds 1 out to (*v* + 1) ÷ 2, and falls to 0 at 2 (*v* + 1),
  then is multiplied by 1 − √3 *s* ÷ *v*, *s* the target's **speed across the line**.
  - **A target that crosses scores less** (*read*, corrected 2026-12-27). *s* is the part of the
    target's velocity (its record's `+0xc`, property `0x27`, the velocity its last step moved it
    at, [24-motion.md](24-motion.md)) along the horizontal square to the line between the two
    origins: |*u*y *V*x − *u*x *V*y|, *u* the unit vector from the target to the unit
    (`0x10024385`–`0x100243c0`). The module squares it, takes 3 times that and the root
    (`0x10024418`–`0x10024422`, the 3 at `0x10059600`), and hands the score that and the distance
    (`0x10024dbe`–`0x10024dca`). So a hero who runs round a 200 m/s cannon at 14 m/s keeps 0.879
    of its score, and one who stands, or comes straight on, keeps it all.
  - **What it takes off** (*measured* over the 62 `e_gun_*` records with a round): 40 fire one that
    is scored by its distance. On 21 of them, the beams at 10,000 m/s, it is nothing. On the other
    19, whose rounds go at 75 to 500 m/s, a target at 14 m/s across the line brings the 0.85 bar in
    from 363 m to 331 at 500 m/s, from 146 to 110 at 200, and from 55 to 9 at 75. 118 of the units
    and buildings the missions place carry one of the 19, in 19 missions.
  - **Height does not enter it.** ~~The height is the firing unit's above its target.~~ The module
    works out the unit's z less the target's and stores it in the very slot the score is handed
    (`0x10024381`), takes it from there once, for the direction of the line (`0x10024385`), and
    43 instructions on from the store writes the crossing speed over it: `0x10024422` stores to
    `[esp + 0x80]` with two arguments pushed, which is the `[esp + 0x78]` of before them. This page took the two for two locals, and had
    a unit firing down lose score and one firing up gain it. *Checked* by running the module's own
    `0x10024263`–`0x10024422` in an emulator on 200 made-up pairs of places and a velocity: what
    the slot holds is √3 *s* to 6 × 10⁻⁵ on all 200, and on none the height. openparkan had it as
    this page did, and now takes the target's speed across the line.
  - ***v* is the round's top speed**, `.ctl` `+48`: property `0x54` is interface
    `0x202` slot 3 (`Control.dll:0x1002e580`, case at `0x1002e5c6`), which answers
    a class-2 or class-30 gun's `+0x94`, set to `+0xb8` by the gun's link
    (`0x100297f5`), the probe round's frame (`.ctl` `+20`…`+127`, property `0x11`,
    `0x1000dd52`) being copied to the gun's `+0x9c`.
  - *Measured* over the 66 round controllers, whose `+116` is 0, 4, 12 or 16: 12
    on the four lobbed `bf_*_01` (score 1.0); 16 on `bm_*`, `bp_*`, `ba_b_04/05`,
    `ba_m_04/05`, `bb_b_02`, `bb_m_02` and `fm_h_01` (1.1); 4 on `bb_*_01`, `bl_*`,
    `bld_*`, `bt_*`, `ba_a_*` and `rg_b_01`, and 0 on `br_*` and `fr_l_01` (the
    band). So the Small Bunker's `bf_f_01` (*v* 45) scores 1 at any range, while
    the Small Tower's `bb_f_01` — its controller is `bb_f_02.ctl`, *v* 200 — holds 1
    to 100.5 m and scores nothing past 402 (*derived*: it clears a building's 0.85
    within about 146 m, on a target that does not cross).
- **Aim.** It is multiplied by two more factors, one for the turret and one for
  the gun, each `1 − θ × d ÷ R` (`0x10024cea`, `0x10024db4`):
  - *d* is the distance from the unit to the target (`0x10024377`), origin to
    origin.
  - *R* is the target's **outer radius**: its variable `0x206`, which
    `MBehaviour` answers from `+0x688` (`0x1000a79b`). That is the distance from
    the target's origin to the centre of the sphere its mesh interface gives, plus
    the sphere's radius (`0x1000648c`, `0x1000cbe3`). With no target *R* is 5
    (`0x1002411c`). A target reporting 0 is asked to recompute and read again
    (`0x10024452`). The sphere is **the agent's**: both sites ask `IMesh2`, the
    interface `0x18` the behaviour keeps at `+0x60` (`0x10005ccc`), for slot 9
    with 2, the parts' header spheres joined, in the world
    ([26-damage.md](26-damage.md#the-hit-test--read-and-measured)). *Measured* on
    C03 M02: 57.3 for the Small Bunker, whose agent sphere of 52.75 stands 4.6 m
    over its origin, and 6.0 for the Medium Wheel Chassis. openparkan took the
    radius of the box over the nodes' spheres, 87.6 and 5.8, and now takes this.
  - *θ* comes from interface `0x202` slot 10 (`Control.dll:0x1002eaa0`, called
    at `0x10024c92` for the turret and `0x10024d54` for the gun). The slot
    writes the component's property `0xf00` and returns a word by class:

    | class | word returned | property `0xf00` |
    |---|---|---|
    | turret (1) | `+0xec`, its aim stage | its share of the aim × 1.1, held to 1 (`0x10028bb0`, [30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)) |
    | gun (2), builder (30) | `+0x11c`, its report | `+0x17c`, 1 − lock left ÷ value 9 (`0x10029c1c`) |
    | door (12), class 11 | `+0x9c` | |
    | any other | 0 | |

    The turret's stage is set to 3 when it is given a target (`0x1002811c`), 2
    at `0x1002864d`, 1 at `0x10028730`, and 0 when its aim reaches 1
    (`0x10027aee`). The gun's takt stores report codes 0 to 8 where it decides
    ([Where the takt stores the report](#where-the-takt-stores-the-report--read)),
    and they are the lamp's
    ([35-hud.md](35-hud.md#the-weapons-list--read-and-measured)): 2 no target, 3 a
    stroke, 4 waiting its interval, 5 no rounds, 6 short of charge, 7 not ready or
    past its range, 8 off its barrel. The module turns the word into *θ*: 0 gives
    0; 1 gives (1 − property) × π; anything else gives π. When the firing unit is
    an animal, the gun's factor is 1 (`0x10024d9e`).

    **So the turret's *θ* runs out short of the point** (*derived*). A share of
    10 ÷ 11 × 1.1 is 1, so *θ* is 0 within 0.045 of a value on each channel: 16.4°
    of yaw and 4.1° of a 90° pitch, 5° of the hero's. Past that it grows at 2.2π a
    unit of value. **And a turret that cannot reach its point stops the gun**: a
    target 4.5° under the lowest a Small Bunker's sight looks leaves it 0.05 off,
    *θ* = 0.01π, which at 40 m on a target of *R* 6 is a factor of 0.79, under the
    building's 0.85 (*derived*). That is a floor on a building's fire, read where
    openparkan had stood one in as a departure, about 4° under the sight's limit
    and not at it.
- **Threshold** (`0x10024e7a`–`0x10024ec5`):
  - 0.45 for a unit whose chassis profile can fly (`0x10014670`, `+0xc`);
  - otherwise 0.85 when `MBehaviour+0x614` is **0.5 or more** or the unit's Type
    carries `0x80000000`, a building, and 0.45 when not. The compare
    (`0x10024e8f`–`0x10024ea0`, the 0.5 at `0x100595c0`) goes to 0.85 unless the
    speed is below 0.5, so exactly 0.5 takes the high bar.

  **The score must pass the bar, not reach it** (`0x10024f07`–`0x10024f1e`): the
  product of the three factors is compared with it, and only a greater one goes
  on to the shot.

  **`MBehaviour+0x614` is the unit's live forward top speed**, in m/s — *read*.
  The fight module sits at `MBehaviour+0x5fc`, and its refresh copies six live
  figures into `+0x5fc`–`+0x610` and the same six again into `+0x614`–`+0x628`
  (`0x1001bbe0`, from `0x1001c1a0`). They come from interface `0xa` slot 13 with id
  `0x12`, the **live** parameter block at control `+0x470` (`Control.dll:0x1000dd6f`;
  id `0x11` is the authored one at `+0x46c`), and `+0x614` is that block's `+0x1c`,
  which is file `.ctl` +48, the forward component of the top-speed triple
  ([24-motion.md](24-motion.md#how-the-ai-asks-for-speed--read)). That is the
  limited speed — authored × the gear × the engine's drive and condition × the load —
  not the authored one. The engine's debug line prints it as `ns`
  (`'%X %s%s ns%2.1f bs%2.1f li%d cl%d …'`, `0x1000d2f4`), and the unit takt uses
  the same 0.5 to decide whether to drive the unit at all
  (`0x100051b0`, [24-motion.md](24-motion.md#what-sets-the-live-limits--read)).

  So **the bar is 0.5 m/s**, and a machine shot down to a crawl starts firing on
  half the aim a healthy one needs. A building has no speed at all, which is why
  its Type is tested apart.

  *Measured*: 19 of the 382 shipped assemblies with a root controller are
  **authored** below the bar, all at 0.2 m/s, and they are exactly the fixed gun
  towers and the two practice targets. Those are units, not buildings, so nothing
  lifts their bar: **an AI tower fires at 0.45 where a warbot needs 0.85.** Every
  other assembly is authored above 1 m/s, so only damage brings one under.
  Placed, they are 33 of the 296 units the mission files put down: 5 practice
  targets on Mission 01, which carry no gun, and 28 towers with one — `12tower` on
  C01 M03, `23tower` on C02 M02, `31towcan` and `31towm` on C03 M01, `33tower` on
  C03 M03, the seven `33tow*` on C03 M04, `42towm` on C04 M02 and `m7_tow` on
  Multi.05 (*measured*). So the Small Tower's `bb_f_01` (*v* 200) fires out to
  about 266 m where 0.85 would stop it at 146 m (*derived*, and *seen*:
  [How far a gun tower fires](#how-far-a-gun-tower-fires--read-measured-and-seen)).

  **A building's guns take 0.85, and the Small Bunker's flamers fire on a
  hovering flyer** (*read*, and *derived*). A building takes no task of its own
  (`0x100179c0` refuses one) and stands on no other building, so it is never
  in free fire, and the bar is what it fires by. Its Type gives it 0.85. The
  flame, `bf_f_01`, carries frame flags 12, and bit 8 returns a distance score of
  1 before the target's motion is looked at (`0x1001ba00`–`0x1001ba0a`): its score
  falls with neither the target's distance nor its speed. So once the bunker's turret has settled on a target and its gun
  reports 0, the score is 1 × 1 × 1, which passes 0.85 at any range and any
  height the turret can look at. The Small Bunker's sight looks from −15° to 75°
  (*measured*, its pitch channel's two ends); a flyer's walk points are 15 m over
  the ground, which 80 m and 40 m out from the Mission 03 bunker stands 3.5° and
  2.1° above its sight, the bunker's own sight standing high. The engine holds to
  this, and its test puts the enemy's flyer there: the player's bunker traces it
  and fires 6 flames in 6 s at each, and 6 with the flyer 40 m up and 20.5° over
  its sight (4, 5 and 4 before its turret traced the flyer's deflector and its
  guns waited on the one line). **So the bunker fights flyers as well as walkers**; what keeps its
  fire off a target is its turret not having settled, not the target's height.
  An earlier line in the queue had the walker's 0.85 limit the bunker to targets
  near its own ground level. That holds for no round: the score has no height in it.

  Past the bar, the gun fires **one shot** (`CIS_SINGLEFIGHT`, `0x200`,
  `0x10024fa2`). Before that it must have both factors above 0, its timer run
  out (`0x10024f52`) and the unit's line clear (`0x10024f69`), in that order.
  **An animal is asked none of it, only that it faces its target** (*read*, corrected
  2026-12-24). Its Type, `0x20000000`, jumps the factors and the bar in either case, in a task
  and out of one (`0x10024eda`–`0x10024edf`), to one test (`0x10024f38`–`0x10024f4c`): the dot of
  its body's forward axis and the line to its target's origin, both normalised across the ground
  with their heights dropped (`0x100242e6`–`0x10024330`, `0x100210e0`), must be over 0.85. So it
  shoots only with its nose **within 31.8°** of its target, and then on the same timer and line.
  This page had the test as a second chance for an animal that failed its score, and
  openparkan's animals fired whichever way they faced while they attacked
  ([34-progression.md](34-progression.md#what-turns-an-animals-body--read-and-measured)). Medusas under fire are
  seen to hold their spit until they have come round
  ([below](#a-medusa-holds-its-spit-until-it-has-come-round--seen-and-measured)); a small spider does
  too, but its gun's own gate does as much ([below](#an-animals-body--read-seen-and-measured)).
- **Its own timer.** The shot also waits for the gun's randomised timer: 30 ÷
  magazine s plus up to as much again when the magazine holds more than 2,
  otherwise 0.5 s plus up to 1.5. Both are divided by the difficulty profile's
  value (`0x1001b5ec`, `0x1001b650`).
  - **An unlimited magazine has no wait** (*read*, and *seen*, corrected 2026-12-28). The module
    takes property `0x800` as an **unsigned** number: it puts a 0 above it and loads the two words
    as one (`0x1001b561`–`0x1001b571`). So −1 is 4,294,967,295, which is more than 2, and 30 ÷ that is
    nothing. A gun with no magazine fires as fast as its stroke and its interval let it, and the 0.5
    to 2 s is for a magazine of 1 or 2 alone. *Seen* in Training Mission 2 (VUOXXTEuxeQ,
    3:21.45–3:30.6): a medusa spits **12 times 0.83 s apart**, its gun's 0.333 s of stroke and 0.5 of
    interval, where a wait of 0.5 to 2 s on top would put 1.33 to 2.83 s between them. This page and
    openparkan had it wait 0.5 to 2 s. *Measured* over the 29 missions, the heroes left out: 258 of the
    551 guns on the armed units and buildings they place are unlimited, on 162 of the 268 and in 27
    missions, and 6 have a magazine of 1 or 2.
  - **Asking the timer sets it again** (*read*). The timer is the behaviour's
    common one (`0x1004c550`): it answers no while its deadline is ahead, and
    once the deadline is passed, or is still 0 as it is built, it writes the next
    — now, plus its base, plus a random share of its spread — and answers yes.
    The fight module asks it only for a gun whose score has passed the bar, and
    looks at the line **after** the answer. So a gun whose line is blocked spends
    its wait all the same and asks again a wait later: **it does not fire the
    moment the line clears, but when its next wait runs out**, up to 2 s on for
    a magazine of 1 or 2 and up to 60 ÷ magazine s for a larger one. A gun
    whose score does not pass leaves its timer alone, so one that has waited out
    a turn of its turret fires at once. openparkan set the timer only when the
    gun fired, and now sets it where it is asked.
- **On a building, a go, an attack and a search fire freely**: every gun on its timer,
  whatever its aim (`0x10024e58`). All three factors are
  forced to 0.5 and the bar to 0. The task numbers 2, 3 and 5 are what these
  tasks' slot 0 returns: go `0x10035710`, attack `0x10035950`, search
  `0x100359e0`. Two things are asked before the task (`0x10024de5`–`0x10024df9`):
  - **that the unit stands on a building** (*read*): the record `0x10014bd0` fills must have an
    id at `+0x30`, and what it puts there is the unit's parent's. It asks the unit's object for
    its parent (`IGameObject` slot 3, `0x10014cdc`), the parent for a behaviour (interface `0x10`,
    `0x10014cf3`) and that for its logic id (slot 12, `0x10008720`), and keeps the id only when it
    carries bit 31, a building's (`0x10014d07`–`0x10014d11`); anything else leaves −1
    (`0x10014d4a`). A `CBuilding` hands the request on to its agent (`Terrain.dll:0x10057c20`), and
    the landscape, which every unit in the open hangs on, answers it nothing
    (`Terrain.dll:0x1001a120`);
  - **that the unit's line is clear**: with it blocked the factors and the bar are
    worked out as outside the task, so nothing fires either way and the only
    difference is whether the timer is asked.

  So **in the open no task fires freely**: a warbot sent to attack goes by its score and its 0.85
  as one standing by does, and only on a bridge, a pad or a building's floor does it fire without
  aim. This page had every go, attack and search free, and openparkan played it so until
  2026-12-24. **Three units attacking in the open are seen to hold a gun their free fire would have
  emptied** ([The two aims, set against the recordings](#the-two-aims-set-against-the-recordings--seen-measured-and-read)).
  The C03 M02 raid cannot tell the two apart
  ([The line every gun waits on](#the-line-every-gun-waits-on--read-and-measured)). Earlier text
  here gave a `12wel2`'s launchers waits of 3.3 to 6.7 s, off the gun's own 9 rounds; the magazine
  is their clip's, 18, and they wait 1.67 to 3.33 s, so C01 M03 tells too.

So a unit fires every gun whose score clears the bar, each on its own timer.

*Derived* from the aim factors: once *d* is more than *R* ÷ π, *θ* = π
drives a factor below 0. For a hero-sized target (*R* about 2) that is 0.7 m.
So **but for free fire, on a building, an AI gun fires only when
both of these hold**:

- its turret has its share of the aim, or nearly;
- the gun's report is 0, or 1 with its property at 1 (for a guided gun, its
  lock has run out). In a stroke, waiting out its interval, short of charge, not
  ready or past its range it has no score to pass, and so leaves its timer alone.

A turret at 100 m from a hero needs a share of 0.903, within 0.048 of a value of
what it is asked.

**A unit's unguided guns have their range gate from its first target on, and a building's from its second**
(*read* 2026-12-28). Every aiming pass hands the turret its target first (`0x10024b1b`) and puts it in `0x400` after
(`0x10024c51`). The relink runs inside the first of the two, and on a turret still in the `0x200` it was
built in it gives an unguided gun no target (`Control.dll:0x10028164`), so nothing measures its range.
~~So a unit's unguided guns have no range gate on its first target.~~ That earlier reading took the turret to be
in `0x200` still, and a unit's is not:

- **A unit's record is bound before it fights**, and that ends in the fight module's reset, which puts the turret in
  `0x400` ([above](#when-a-turret-lets-its-target-go--read)). Its table of turrets is there by then, built as the
  behaviour is told its id (message 4, `Behavior.dll:0x10005e60` → `0x1001be10`). *Run in an emulator*, the Wizard's refresh with
  every word 1 gives the behaviour the bits 15, and its mode set resets the turret to `0x400`.
- **A building's Wizard hears that message before its behaviour does** (`AniMesh.dll:0x10001a80`), so the reset finds the
  table empty, and nothing in single play refreshes it again. Its turret stands in `0x200` until its first aiming
  pass, and gets its guns their gates with **another target, or another part of the same one**.

What was *seen* stands, for another reason. Training Mission 2's medusa spits from about
285 m to 200, and one each of Outflanking Maneuver's and The Arrival's from 215 and from 219 to 221 on
the target panel, with a gun whose round reaches 200; the rounds burst short of the
hero. **No follower takes a medusa's gun**, so it has no gate on any target, its first or its tenth
([A gun with no follower is ready from birth](#a-gun-with-no-follower-is-ready-from-birth--read-and-measured)); the
tushkan's and the bird's are the same.

It matters for a gun whose score passes past its range, which *measured* are 31 of the 48 unguided ones: above all the
tasers, 90 to 130 m, whose score is 1 out to 5,000, and two flamers, `bf_l_01` of 140 m and `bf_m_01` of 170, whose
score is 1 at any distance and whose arc reaches 250. (Past its arc a lobbed round's gun is not ready, whatever its
range: `bf_b_01`'s 40 m/s ends at 160 m of its 200.) *Measured on openparkan's engine*: C02 M01's `21mwlk1`, two `bf_m_01`, sent 22
flames in 12 s at a hero 205 m off as its first target with its turret not reset, and sends none with it reset, but flames
him at 100 m (`a_units_unguided_guns_have_their_range_on_its_first_target_and_a_buildings_do_not`). openparkan played the
first of the two until 2026-12-28. *Not established*: a taser or a flamer seen to hold its fire on a first target past its
range. C04 M01's Transformer opens with its flames at about 156 m, where its `bf_b_01`'s arc begins to reach, so it tells
nothing.

*Derived*, from the distance score alone: a laser or taser (10,000 m/s)
scores fully out to 5,000 m, a 350 m/s cannon to 175 m, and a 70 m/s missile
only to 35 m and not at all beyond 142 m. `weapons.ai_distance_score` and
`weapons.ai_fire_wait` compute them.

### The two aims, set against the recordings — *seen*, *measured* and *read*

Two rules the engine took from the binary on 2026-12-24 are weighed here against "Let's Play -
Parkan: Iron Strategy" (2026-12-27) and seven older recordings (2026-12-28): that a go, an attack and a
search fire freely only on a building, and that an animal fires only with its body within 31.8° of its
target. With them goes a third, that a turret stays on a target its unit has lost. Ranges are the
target panel's, and a bar's distance is worked out with the target's speed across the line where
he crosses.

#### A unit attacking in the open holds its fire — *seen*, and *measured*

Under free fire a gun with a target and a clear line fires as its timer lets it, and the timer's
first ask answers yes at once. So a silence longer than the longest wait the gun can draw cannot
happen. Its likelihood is 0, not merely small, and the shots need no summing. What could excuse one is a unit
with no target or a blocked line, and **another gun of the same unit firing meanwhile rules both
out**, since the target and the line are the unit's and not the gun's.

| unit | what it holds | its bar | seen |
|---|---|---:|---|
| **C04 M01's monster**, `41_mons`, a flyer its script orders to attack the hero (Part 8, Q5lESz4E-dw) | two launchers of `br_b_02`, *v* 40, range 450, no wait | 54 m | twice it comes in on a target that hardly moves, from 205 m to 54, in 5.4 s (3:32.0–3:37.4) and 6.6 s (4:22.0–4:28.6). Its plasma rifles, which score 1 anywhere, fire at 3:34.1, from 178 m, and 3:35.7, and at 4:24.5, from 188 m, 4:26.1 and 4:27.5: 3.2 and 4 s before it is at 54. **No rocket.** |
| **C01 M03's SWW-2**, `12wel2` (Part 1, 9_rcJkRzgZQ) | two launchers of `br_l_01`, *v* 100, range 250, wait 1.67–3.33 s | 73 m | 12:00.5–12:13.5, 227 m to 27. Its machine gun fires from 12:04.0 on, 170 m off, 4 s before it is at 73. **No rocket.** |
| **C04 M01's Transformer**, `41_trans` (Part 8) | two launchers of `br_m_01`, *v* 90, range 300, no wait | 66 m | 6:59.2–7:05.8, 156 m to 66. Its flames, which score 1 anywhere, are lobbed from about 156 m and its cannon fires from 155. **No rocket.** |

- **That each is attacking** is *read* off its script for the monster (`c4m1p.scr`,
  `ORDER_ROBOT_ATTACK` on the hero). For the other two it is *inferred*, from the attack each takes
  up in openparkan at that range.
- **The control.** The monster's launchers do fire close in: a red flare with a fiery trail at
  3:43.6 and 3:50.3, within about 40 m, and at 4:12.7 from 36 m. An SWW-6's fire at a hero who
  stands 50 m off (Part 2, 15:10.3).
- **What crossing explains is left out.** The player's machine hardly moves in the monster's two
  approaches, so nothing but its bar holds the rockets. The hero runs in the other two rows, and a
  hero crossing at more than 8.7 m/s keeps a round of 100 m/s under 0.85 at any range: the SWW-2's
  silence **inside** 73 m is his running and says nothing of free fire. Its silence from
  170 m to 73 is past the bar of a target that stands, and free fire asks neither.

*Measured on openparkan's engine*, the hero held still in the open, on the tree of 2026-12-27, when a gun
with an unlimited magazine still waited 0.5 to 2 s:

| unit | draws that fight | as read | with free fire everywhere |
|---|---:|---|---|
| the monster | 11 of 12 | no rocket in 40 s, 11.3 plasma a draw | first rocket from 147 to 194 m, 10.6 a draw |
| the Transformer | 11 of 12 | one draw fires rockets, from 64 m; its cannons and flames open at 151–173 m | first rocket from 159 to 173 m, 17.4 a draw |
| the SWW-2 | 10 of 10 | two draws fire rockets, from 69 and 70 m; its machine gun opens at 149–200 m | first rocket from 148 to 200 m, 8.6 a draw |

So the engine is right, and `c04_m01s_monster_attacks_with_its_plasma_and_keeps_its_rockets_for_54_m`
pins it.

**What fits both ways:**

- **The Transformer's cannon** (*v* 250) first flashes at 6:59.30, 155 m off. He runs about
  10.4 m/s across its line, 9.8 by the velocity the score is handed
  ([24-motion.md](24-motion.md#the-state-clock-is-a-single--read-measured-and-heard)), which puts its bar at
  ~~157~~ 158 m; without the crossing it would be 182, which he
  passed 2.3 s before. So it agrees with the crossing term, and as it has a cannon of each kind, one
  with no wait and one of 40 rounds with 1.5 s at most, it is against free fire as well, by a gun that
  has its flames for a control only from 156 m on.
- **C01 M04's MTW-1** (`c1m3m1`, `bb_m_01`, *v* 300, wait 0.3–0.6 s; Part 2, LjjOqRyCV7o) is in view
  from 244 m at 20:48.0 and first flashes at 20:51.73, 217 m off; its bar is 218. In the engine
  it is on a patrol there, which never fires freely, so this shows the bar and not the rule. The
  player's flyer weaves and is flying straight at it as it opens, so it does not weigh the crossing
  term either.
- **C05 M01's LSW-4, 5 and 8** (Part 10) are silent at 224 to 252 m for 13 s, on patrol too.

*Not established*: a recording of the other half, a unit on a bridge, a pad or a building's floor
that fires past its bar. None turned up among the shots looked at, picked by the range and the name
on the panel from Parts 1 to 3 and 7 to 10, the first 27 minutes of 4 and the first 5 of 6. **Nor in
Part 4 from 27:00, Part 4.5, Part 5 and the seven older recordings** (2026-12-28), gone through whole a
frame every 5 s, and their fights and bridges every 1 or 2. What would show it is a rocket, whose bar
is 54 to 73 m and whose range 250 to 450, leaving a unit on such a floor from past the bar. The energy
bridge of C02 M04 is crossed four times (Part 4, 33:59, 39:29 and 41:19; Part 4.5, 7:38), each time by the
player alone. In Part 5 what attacks him at the factory he holds is flyers and towers; its
three warbots stand in the open, and the one by the lava bridge, an MTW-6 120 to 139 m off at 14:14, is
on the far bank and fires nothing. The control is a wingman's own rocket and its smoke, plain from more than
200 m off at 2:35 to 2:44.

#### An animal's body — *read*, *seen* and *measured*

**A small spider holds its spit while it faces away** (*seen*, C03 M02, Part 6, -yNnsqudMzw,
2:20–3:16). The hero has one on his target panel, 10 to 45 m off, and the panel draws it from his
side in the pose it stands in, so its body's turn can be read off by fitting its mesh. While it
faces him, to 2:38, it spits every ~~3.1 to 3.5 s~~ 3.34 s, its strokes beginning at 2:21.60, 2:24.95,
2:28.28, 2:31.62, 2:34.95 and 2:38.30 (re-timed to the frame 2026-12-28). Then it turns away and
back, and spits at 2:47.9, 2:53.2 and 3:06.6, and not again by 3:16: gaps of 9.9, 5.3, 13.4 and more
than 9.5 s, where one firing whichever way it faced would leave 3.33: its gun's 3 s and 0.33 of
stroke, with no wait on top, which is what it keeps to while it faces him. Each of the three late
spits leaves as
the body swings in, with the fit at 57°, 46° and 49° as the stroke starts, give or take 10 to 15°.

**It is not this rule that shows, though, but its gun's gate** (*read*, and *measured*). Its round,
`ba_m_04`, has a seeker of 0.8 rad, so the gun starts no stroke with its target more than **45.8°**
off its barrel ([A guided gun waits for a lock](#a-guided-gun-waits-for-a-lock--read-and-measured)),
and its barrel goes with its body. An order given it stays, as `CIS_SINGLEFIGHT`, until a shot
clears it (`Control.dll:0x1002a09f`). So a spider that turns away with an order on its gun spits the
moment the gate lets it, at 45.8°, whether the fight module asked it to face him or not. The late
spits' angles sit on that edge, and each follows a spell inside 31.8° in which its order can have been
given. In the engine, twelve draws of 45 s with the hero still, 5 m off or more, with that wait on top of
the 3.33 s until 2026-12-28:

| | spits | median off him | over 32° | over 60° | most |
|---|---:|---:|---:|---:|---:|
| the 31.8° asked, the order held | 96 | 10° | 9 | 2 | 68° |
| not asked, the order held | 52 | 18° | 5 | 0 | 47° |
| the 31.8° asked, the order let go | 101 | 9° | 19 | 12 | 176° |
| neither: the engine before 2026-12-24 | 84 | 79° | 50 | 45 | 177° |

The first two rows look alike, so the recording cannot tell them apart. It does rule out the last:
nine spits with none past 60° have a likelihood of 0.001 there.

**A gun keeps its target and its order when the fight module finds no target** (*read*). A pass
with none ends at `Behavior.dll:0x100249fe`, before the turret and the guns are touched, and one
for an animal whose walker is idle ends sooner (`0x10024069`). Only the module's reset hands a turret no
target ([above](#guided-rounds-follow-the-turrets-target)). **openparkan was
wrong**: it took the target from the turret and the guns for such a pass, and a gun with no target
and no lock to wait for fires untargeted, so a spider's held order went off the moment its walk
paused, with its back to him (the third row). Since 2026-12-27 a unit's turret traces the target it
last had, and its guns' gates measure to it, until that target is gone from the world or its module is reset
(`c03_m02s_spider_spits_only_as_its_body_comes_round_to_its_man`).

#### A medusa holds its spit until it has come round — *seen*, and *measured*

A medusa tells what the small spider cannot: its round has no seeker, its gun no gate on any target
and no wait ([above](#how-the-ai-fires--read)), so once it has a target nothing but the 31.8° can hold it. Hit, it attacks at
once. Three of the older recordings have the hero shoot medusas from 197 m and more, his beam on each
from the first hit to its end:

| the medusa | first beam on it | its first spit | after | way off him |
|---|---|---|---:|---:|
| The Arrival (GOg6Dy_K-F8), the first | 4:55.8 | 4:58.6 | 2.8 s | not told |
| the second, 219 to 223 m | 5:10.7 | 5:12.2 | 1.5 s | 15–25° |
| Outflanking Maneuver (1X-DyyPw0_w), the first, 210 m | 1:30.2 | none, killed at 1:34.5 | over 4.3 s | |
| the second, 197 to 200 m | 1:36.9 | 1:38.2 | 1.3 s | 15–25° |
| the third, 215 m | 1:42.3 | 1:44.8 | 2.5 s | 15–25° |

And Training Mission 2's (VUOXXTEuxeQ), after 12 spits 0.83 s apart, spits no more from 3:30.6 until it dies
at about 3:37, some seven of its gun's cycles, with his beam on it in every half second of them.

- **A spit's way** is fitted to its path over the picture, from the medusa's range on the panel and the
  round's 90 m/s, and comes out the same within 8° at 97 and 103. Of the 18 that can be told, none leaves
  more than about 31° off him; the last of the training mission's twelve is the widest, 25 to 31°. The
  Arrival's first goes behind the satellite map half a second out, and fits 15 to 25° and 135 to 155° alike.
- **What a medusa not asked to face him would do** (*derived*): its gun's timer says yes at the first
  asking, so it would spit 0.2 s after the hit, half a stroke, along whatever way its body
  then stood, and every 0.83 s from there. No silence could come, and a delay before the first spit
  that is the same for all, a reaction, does not run from 1.3 s to over 4.3. **But the delay is not the same for
  all** (2026-12-28): the fire control picks its target on a timer, so a medusa hit as it walks may have none for up to
  2.94 s ([above](#when-a-turret-lets-its-target-go--read)), and the four delays of 1.3 to 2.8 s say nothing by
  themselves. What still wants the facing is the one with **no spit in 4.3 s**, past the timer and the 0.2 s of
  stroke, the training mission's silence of about 6 s in mid-fight, and the spits' own ways.
- **And by its score** it would not spit at all from here: its bar's distance is 66 m at 0.85, and 121
  at 0.45.

*Measured on openparkan's engine*, two of C01 M03's medusas under the same steady fire from 210 m,
the hero in twelve places round each, 8 s a draw; 22 of the 24 draws fight:

| | the first spit | past 0.9 s | spits | over 40° off him | silences over 1.2 s |
|---|---|---:|---:|---:|---:|
| the 31.8° asked | 0.2 to 7.1 s after the hit, 0 to 39° off | 14 of 22 | 127 | 0 | 6 |
| not asked | 0.2 s in 20 of 22, 0 to 177° off | 1 of 22 | 211 | 32 | 0 |

Both rows were taken before the fire control's timer was in the engine, which since adds up to 2.94 s to a first
spit, and nothing to the ways and the silences.

So the rule is seen, and the engine right. The panel draws each of these medusas, but its bell is so nearly
round that every heading fits the picture within 1 to 5% of overlap, so no body's angle was read off
one.

~~*Not established*: the 31.8° itself in a recording. An animal whose round has no seeker would show
it, the tushkan, the bird or the medusa, turned 32° or more from what it attacks.~~ **The facing is
seen**, here and on the large spider of C03 M02
([below](#parts-6-and-65-looked-through--seen-measured-and-read)), whose round has a seeker of 3 rad and so
a gate that holds nothing either. *Not established* is the edge: that it lies at 31.8° is *read*, and the
recordings put it between the widest of these spits, 25 to 31° off, and the 56 to 64° at which the spider
holds its fire.

#### A turret follows the target its unit has lost — *read*, *measured* and *seen*

A pass with no target leaves the turret as it is
([above](#an-animals-body--read-seen-and-measured)), so it goes on tracing the last one, led, wherever
that has gone. **It follows the object itself, and not the place it was last in reach** (*read* 2026-12-28): the pair is an
id and a node, the trace asks that object for its node's place and its velocity at every takt
(`Control.dll:0x10028640`), and nothing in the turret, the fire control or the radar module keeps a place
([When a turret lets its target go](#when-a-turret-lets-its-target-go--read)).

*Measured*, the game's own code in an emulator: the fight module's takt and the turret's, joined, with a target that
moves all the while and a unit that does too.

| | passes that hand it over | the traced point off the target's led place |
|---|---:|---:|
| the target on the radar's list, 200 takts: the control | 100 | under 0.1 mm |
| off the list, 400 takts, up to 371 m from its last place on it | 0 | under 0.1 mm |

The pair is the same to the end. In the same rig the target of another clan is traced; dead, or with the held
part destroyed, it is not, the pair kept; gone from the world it is not, the pair (0, −2).

On a recording three other rules would look different: a turret that swings back ahead, one that keeps
its angle to the hull, and one that stays on the place it last saw. The target panel draws a unit from
its own side at a known camera, so the turret's bearing can be read by fitting its mesh to the picture,
with the hull set by the ground and by the unit's way over the satellite map.

**A wingman's MTW-1, Part 4.5** (C9kZR__WpIQ, 8:11.5 to 9:01.5). It is *[searching]*, and walks from
(1461, 1340) to (728, 1521) on C02 M04. Its last contact came inside its radar's 350 m at about 7:42 to
7:46 and is **906 to 1,117 m off** all this while. Over 26 readings, one every 2 s:

| the turret bears on | median off | rms |
|---|---:|---:|
| **that target, led by its velocity less the MTW-1's own** | **−2°** | **6°** |
| that target, led by its velocity alone | −11° | 13° |
| where that target stands | −8° | 12° |
| where it was last in reach | +6° | 9° |
| a fixed angle to the hull | +22° | 35° |
| ahead | −122° | 124° |

- **It is no fresh target.** A search asks for the nearest contact within 500
  ([31-packages.md](31-packages.md#the-fire-control--read)), and nothing hostile the map shows is that
  near on that line. Nor is it an attacker nearing with its guns on another: that asks for the same
  nearest contact.
- **What it rules out** is a turret put back ahead or held to the hull. Between the live target led and
  the place it was last in reach stand 6° and 9° of rms, over readings that follow on one another: that favours
  the read, and would not prove it alone. So with the lead, whose round is slow enough to weigh it, 100 m/s:
  the unit's own velocity taken off fits twice as close as the target's alone.

**A second wingman, an MWW-2, Part 4** (Qqs8_i9IeUU, 30:13 to 30:49), whose laser leads by nothing. Two
enemies were last seen near (1720, 858). It walks from 441 to 849 m off that place, on a radar of 350 m,
while its hull turns through about 145°. On 18 of 19 readings its turret bears within 7° of the place, 0° in the
median, and 105° to 180° off its hull's ahead. The 19th, the last, is 35° off on a poor fit. Where the
enemies really stood is not on the map, so this one tells a kept target from a turret put back ahead
or held to the hull, and not from a last seen place.

**The controls.** The same reading on the MTW-1 before it had fought (Part 4.5, 1:12 to 1:32) gives
0°, +3°, −2° and +5° off ahead. And a target that dies is let go: the MWW-2's, an MSW-13, is
destroyed at 27:58 of Part 4, and from 28:04 to 28:46 its turret looks ahead, until a new contact.

**No better case was found** (2026-12-28). It wants a unit on the target panel, its turret readable, and 25° or
more between where its lost enemy is and where it was last in reach, for several seconds. Two searches, over Parts 1,
2, 3, 4.5, 5, 7, 8, 9 and 10 whole and Part 4 from 27:00:

- **The satellite map's dots**, linked into tracks, for a wingman whose last enemy has moved so, with a reach of 250, 350
  and 500 m and the map's scale taken as the same on every land, which is true within about a fifth. The seven older
  recordings were searched too. Only Part 9 has it for long. Part 2 has 4 s of it at 22:09, 25° to 33° with a reach of
  250 m, and Part 4.5 some seconds at 2:47 and 7:22, at 25° to 28° or by one event, with no such wingman on the panel.
- **The panel's own enemies**, every 1.5 to 3 s, for one that has lost the hero, whose place is always known, and in
  Outflanking Maneuver as well. None is seen past its radar's reach with a turret to read while he moves round it.

What came nearest:

- **Part 9** (jCwaTHDE8RM) has the geometry and not the picture. Three of the player's units stand by his bunker from
  12:30 to 16:20, 370 to 550 m from an enemy last in reach at 12:17 to 12:29, 27° to 67° between its two places. He is
  in the command view all the while, and it shows none of the three.
- **Part 4's MTW-1**, 31:57 to 33:53 and 39:02 to 39:59, does not fit at 960 × 720, and where its lost enemies went is not
  on the map. **Part 4.5's MWW-2**, 5:09 to 5:43 and 6:05 to 6:11, fits and looks ahead within 8°, as one that holds nothing should.
- **Part 4's MWW-18** goes from 281 to 362 m off between 30:06 and 30:10 with its turret full on the hero and its hull not,
  but he hardly moves meanwhile, so the two places lie on one line.

openparkan has held the target since 2026-12-27, and lets it go as the game does since 2026-12-28. It does not lead at all
yet (README, M8).

#### Parts 6 and 6.5, looked through — *seen*, *measured* and *read*

The rest of the footage of C03 M02, both on the easy level (2026-12-28): "Part 6" (-yNnsqudMzw) from
5:00 to its end and all of "Part 6.5" (9SBZOCWv_vE), in pictures 5 s apart, on the satellite map every
2 s, and at 4 to 20 frames a second where one of the aims above could show. **One of the three shows:
an animal holds its fire while it faces away, with nothing but the facing to hold it.** Free fire on a
building and a turret on a lost target do not.

**The large spider holds its spit for 8.7 s, its enemy off its nose** (Part 6.5, 9:40.0–9:48.7).

- **Its gate cannot hold it** (*measured*). Its round, `ba_b_05`, has a seeker of 3.0 rad, so its gun
  refuses nothing short of 171.9° off the barrel, where the small spider's stops at 45.8°.
- **Nor can a wait** (*read*). Its gun has no magazine to count, property `0x800` is −1, and the fight
  module widens that with a zero high word (`Behavior.dll:0x1001b561`–`0x1001b571`): 30 ÷ 4,294,967,295 s.
  What is left is its stroke and its interval, 0.33 + 2.5 = **2.83 s** a spit. ~~The clock Part 6.5 ran on
  stretches that by no more than 2%: over the same half minute the bunker's own gun, 2.25 s by its
  figures, goes every 2.29.~~ That is its frames' and not its clock's (*corrected* 2026-12-28): the bunker's gun is
  heard every 2.27 s, as a clock of 8 or 16 ms has it, on which the spider's 2.83 comes to 2.85 or 2.83
  ([24-motion.md](24-motion.md#a-held-gun-loses-what-its-frames-leave-over--read-measured-and-heard)).
- **It is on a patrol, not an attack** (*measured*). `c3m2p` shuts unit 12 down in `Init` and, once the hero
  is in route 1, orders it to attack him; on the easy level the next lines put a patrol of 20 m about
  (316, 996) in place of that. An animal under any order but migrate takes no interrupt
  ([31-packages.md](31-packages.md#a-hit-pulls-a-unit-in--read)), so its fire control stays on the
  nearest hostile contact. That is MTW-3, at 86 m and nearer; no other enemy is within 150 m.

| time | MTW-3 from it | its body off MTW-3 | error |
|---|---:|---:|---:|
| 9:40.4 | 86 m | 64° | 10° |
| 9:42.8 | 47 m | 59° | 11° |
| 9:44.4 | 26 m | 57° | 13° |
| 9:45.0 | 19 m | 56° | 16° |
| 9:45.6 | 12 m | 48° | 21° |
| 9:46.4 | 18 m | 36° | 16° |
| 9:48.4 | 19 m | 43° | 16° |

Its places are the map's, good to 3 m, and its heading is its mesh drawn from the bunker's sight every
15° and set against the picture, good to 10°. A spider asked nothing would have spat at least once by
9:45.0 and three times by the end. What else could have held it is ruled out there: its walker is not
idle, since its feet raise dust and its body turns through 80°; and its line is open, since MTW-3's laser
strikes it at 9:41.4, 9:43.9 and 9:46.3.

**The control** is its own spit, seen at 10:35.0 and 10:38.1 with an enemy at its nose and no other animal
left on the map: a glow of 26,000 to 30,000 pixels of the recording with the ground lit under it, which is
about 10,000 at the distance of the silence. Over the 175 frames of the silence, 20 a second, the glow at
its nose never passes 2,610, its breath's.

**The ball of fire at 9:44.55 is not its** (*seen*). It hangs left of the spider's legs until about 9:46.5, and anyone who
watches the passage will ask. It starts as a spark beside a second warbot, which stands farther off and is in the
picture behind the legs before the flash; that is a body's width from the spider's nose, where its own spit
glows, and it stays beside that warbot while the spider walks on.

*Measured on openparkan's engine*, the tree of 2026-12-28, the spider on that patrol and an enemy walked
round it 55 m off, four draws of 30 s: with the 31.8° asked it spits 17 times and is silent for up to
18.2 s; not asked, 44 times and **never silent for more than 2.8 s**. So the engine is right.

What this does not give is the angle: it holds its fire at 56° to 64°, and that the edge is at 31.8° is
*read*. Two other silences say nothing. To 9:39.9 it stands in one pose, and an idle walker holds the fire
of either rule; from 10:21 to 10:34 its nearest enemy is within 6 to 20 m, under its legs, where the map
cannot give a bearing.

**Free fire on a building is not seen, because nobody looks.** The satellite map, read every 2 s (2828 of
3105 pictures have it up), has an enemy going along the line of the bridge's deck, (731, 792) to
(718, 554), in 19 passages:

- Part 6: 28:38, 29:16, 50:02, 53:50, 54:14, 54:38, 55:26, 56:12, 58:10, 58:26 and 60:06;
- Part 6.5: 19:08, 20:10, 21:34, 22:44, 24:28, 26:36, 28:40 and 29:18.

In none of the 19 is the deck in the player's view. He is indoors, at a command screen, in his bunker over
500 m off, or fighting elsewhere. The nearest to a case is LTW-45, on the deck from 58:40 to 58:57 of
Part 6 with the player's warbots about 30 to 170 m from it, while he flies a builder 225 m off and more,
behind a hill. The large warbots he does meet at the bridge are on the ground: LTW-35 (47:01), first on the
map 33 m north of the deck; LTW-34 (47:48–48:04), 34 m or more short of its south end until it is 31 m from
him; and LTW-45 again (63:12), 127 m south-west of it. On a factory's floor he meets only small wheeled warbots (Part 6, 60:48–60:57; Part 6.5, 31:13–31:30), whose taser scores 1 and
whose missiles score 1.1 at any distance, so that they fire under either rule.

**A turret on a lost target is not seen.** The pictures 5 s apart show no enemy whose last target is alive
and out of its reach. That is a weak search, since neither the map nor the panel says what a unit's target
was, and no rule is weighed by it.

### How far a gun tower fires — *read*, *measured* and *seen*

**By its bar of 0.45, for as long as it stands** (*read*). A tower takes up no task: the
factory every interrupt's attack goes through refuses a unit whose live top speed is under
0.5, and so does `AddOrder`
([31-packages.md](31-packages.md#a-hit-pulls-a-unit-in--read)). It keeps the stop it was
built with, whose fire control points at the nearest hostile contact within 500 (mode 2,
[25-sensors.md](25-sensors.md#what-the-ai-does-with-it--read)). So three things bound its
fire: that 500, what its own radar finds, and what its gun's score does. *Measured* over the
28 placed, each design's parts and gun off the install:

| tower | placed, by logic id | gun, its round's *v* | radar | opens at |
|---|---|---|---:|---|
| `12tower` | C01 M03: 23, 24 | `e_gun_fc_01`, 200 | 500 | **266 m**, the bar |
| `31towcan` | C03 M01: 3, 6 | the same | 500 | 266 m |
| `33tower` | C03 M03: 17, 18, 19 | the same | 500 | 266 m |
| `33towcan` | C03 M04: 11 | the same | 500 | 266 m |
| `23tower` | C02 M02: 19, 20 | `e_gun_fl_09`, 75, scores 1.1 anywhere | 350 | its radar's reach |
| `31towm` | C03 M01: 5, 7 | the same | 500 | its radar's reach |
| `33towmis` | C03 M04: 13, 23 | the same | 500 | its radar's reach |
| `42towm` | C04 M02: 23, 24, 25, 27 | the same | 700 | 500 m, the target picker |
| `33towlas` | C03 M04: 7, 10, 12 | a laser, 10,000 | 700 | 500 m |
| `m7_tow` | Multi.05: 29, 31, 32, 33, 35, 37 | a laser, 10,000 | 350 | its radar's reach |
| `33towflm` | C03 M04: 21 | `e_gun_fc_08`, 45, scores 1 anywhere | 400 | about 202 m, as far as its round can be lobbed |

- **The bar's distance is for a target that does not cross** (*derived*): the score passes
  0.45 nearer than 402 − 135.7 ÷ (1 − √3 *s* ÷ 200), *s* the target's speed across the line. On a
  hero who runs round the tower at 14 m/s that is 248 m. The target's height over the tower or
  under it makes no difference.
- **A radar's reach is not its range**: a hero on foot shows to 0.9685 of it
  ([25-sensors.md](25-sensors.md#who-the-rule-hides--measured)), so 339 m of 350 and 484 of
  500. The missile then takes its 3.5 s of lock.
- **None of the 28 stands under an order** (*measured*). The mission files give a unit none, and
  no clan script orders one of them by its id. A group's order (function 28) could take one in
  as a battle unit in four scripts, `c1m3e`, `c3m1e`, `c3m4e` and `c4m2e1`, of which the first two
  reserve theirs (function 51); and `AddOrder` refuses a tower every order, first by its battery
  ([34-progression.md](34-progression.md#addorders-float-test-refuses-a-tiny-tower--read-and-measured)).
  All 28 stand on the ground, with no host.

**Seen, on a tower that holds its fire** ("Let's Play - Parkan: Iron Strategy, Part 1",
9_rcJkRzgZQ, 19:08 to 19:32; Mission 03 of Campaign 01). The satellite map is up throughout, and
one of its units is 5.84 m there, so a place read off it is good to 3 m. The tower's round is the
blue comet, and no other gun on that ground fires one. The second `12tower`, at (921, 268):

| the nearest hostile it has | it holds its fire | its first flash |
|---|---|---|
| the player's flyer, over it | from 277 m at 1148.0 s to 268 m at 1149.0 | 1150.28 s, 259 m |
| the hero, once the flyer is down at 1156.1 s | **from 318 m to 267 m, for 11 s** | 1168.22 s, **254 m** |

He stands in the open over those 11 s, the tower's gun whole: it
had fired at the flyer at 1150.3, 1152.8 and 1155.1, each an orange flash and a blue comet leaving it. What
gleams blue on it in between, at 1158 for one, is its own dish going round. Firing freely it would have sent about five
rounds before he was within 267 m; by the walker's bar it would have waited for 146. The flyer's
row says the same: 15 m over the tower and silent at 268 m, which the height this page once had in
the score would have opened on at 276. The first tower, at
(906, 406), fires at the flyer 200 to 211 m off while the hero is further, and first at him at
1159.95 s, 224 m off.

**Seen again, the same gun on a tower and on a building** (Part 7, SClHxo5ydjQ, 9:14 to 9:34;
Mission 03 of Campaign 03). The hero walks in at `mtow02`, a Light Tower, whose two cannons are
the same `e_gun_fc_01`, with the `33tower` 19 beyond it. That one has him 394 to 282 m off for 18 s
and fires nothing, though openparkan finds its line to him clear on the way. The Light Tower is a
building and takes 0.85: with its range on his panel it is silent from 175 m to 123, and its first
flash is at 567.33 s, the panel reading **121 m**.

**It waits for him to stop crossing** (*read*, *measured* and *seen*, 2026-12-27). Its turret is on
him all along: from 552 s on, both its barrels point at the view, in every half second that shows it.
And the two guns flash **on the same frame**. Each has a timer of its own, set at random whenever it is
asked and asked only once the score has passed the bar
([above](#how-the-ai-fires--read)), so two that go off together were asked for the first time
together: it was the score that held them, not the line. *Measured*, the hero's place every 0.05 s
from 560.6 s on, solved from where the tower's stem and the lamp of the generator behind it
(`gener01`) stand in the picture and from the range on the panel, and the score worked out from it
three ways:

| time, s | from the tower's origin, m | across the line, m/s | 1 − √3 *s* ÷ *v*, the read | no such term | 1 − height ÷ *v*, once here |
|---:|---:|---:|---:|---:|---:|
| 562.7 | 163.4 | 10.9 | 0.717 | 0.792 | **0.854** |
| 563.6 | 157.5 | 13.7 | 0.715 | 0.811 | 0.885 |
| 564.8 | 148.7 | 10.5 | 0.764 | 0.840 | 0.924 |
| 565.4 | 145.5 | 11.7 | 0.765 | **0.851** | 0.940 |
| 566.0 | 140.7 | 6.4 | 0.819 | 0.867 | 0.959 |
| 566.6 | 135.8 | 14.8 | 0.770 | 0.883 | 0.978 |
| 566.9 | 133.3 | 7.0 | 0.837 | 0.891 | 0.988 |
| **567.07** | **131.1** | **4.6** | **0.863** | 0.899 | 0.994 |

He runs at 11 to 16 m/s, now at the tower and now round it, and the score as read passes 0.85 for
the first time at **567.02 s**, 0.3 s before the flash, having come to 0.827 at the most by 566.87.
With no such term it would have passed at 565.4, and with the height at 562.6, 4.7 s before it. The
speeds are good to about 1 m/s, which is 0.008 of the score. They are what he covers, 5.6% over the step's velocity
the score is handed, for that computer's clock went by 8 ms
([24-motion.md](24-motion.md#the-state-clock-is-a-single--read-measured-and-heard)): taken so, his 14.8 is
the 14.0 he
can do, each score is 0.002 to 0.007 higher, and it passes at 567.0 s as before. The panel reads less than the
module's distance because it goes to the tower's node sphere, whose centre is 12 m from its
origin, on his side ([35-hud.md](35-hud.md#distance--read)).

**openparkan** had its towers take up an attack on whatever they saw and fire freely, the cannons
to 500 m. On the hero's way as the first recording has it, its second tower fired at him five
times between 301 and 273 m. Since 2026-12-24 it holds its fire, and opens at 264 m, under a
second before the recording's; and each kind opens where the table has it, the hero held still 20 m
over it: silent at 270 m and firing at 262 for the four cannons, and within 5 to 20 m of the
figure for the rest
(`c01_m03s_gun_towers_hold_their_fire_past_267_m_on_the_recordings_own_way`,
`each_kind_of_gun_tower_opens_fire_at_its_guns_own_reach`). Its Light Tower, with the height in the
score, opened on the second recording's way with the panel at 153 m. Since 2026-12-27 it opens at
**124 m**, with both guns at once
(`c03_m03s_light_tower_holds_its_fire_on_a_hero_who_runs_across_it`), and 135 m off it fires on a
hero who stands and not on one who runs round it at 14 m/s
(`a_light_tower_fires_on_a_hero_who_stands_and_not_on_one_who_runs_round_it`).

~~*Not established*: why the Light Tower waits for 121 m.~~ **Answered** above: the hero crosses its
line until he turns in at 566.9 s.

### The part the AI aims at — *read*, and *measured*

When the module has a target it picks **one node of it** (`0x10025830`, called
at `0x100241f7` with the target's `ILifeSystem`, interface `0x16`, and its
`IDeviceManager`, `0x204`), and that node goes with the target's id wherever
the id goes.

- **Running gear first.** It walks the life system's nodes from the last
  (`0x10025844`–`0x100258b5`). A node counts when slot 3 answers id 2 for it,
  which is when its `.ndp` row's flags carry any of **`0x70`**
  (`Control.dll:0x1000dc76`–`0x1000dc88`), and when id 1, its life over its
  maximum, is above 0. It weighs **(2 − life) × 7.5** (`0x1002588a`, the 7.5 at
  `0x10059978`). `0x20` and `0x40` are a machine's left and right running gear
  ([07-objects.md](07-objects.md#ndp-is-a-damage-table-one-record-per-node)).
- **Then the devices**, from the last (`0x100258bb`–`0x100259b4`). A device
  counts when its property `0x400`, its node's life over its maximum
  (`Control.dll:0x1002bc3c`), is above 0, and weighs **(2 − life) × its class's
  figure**, through a byte map over classes 1 to 21 (`0x100259e8`) into a jump
  table (`0x100259c8`):

  | class | figure |
  |---|---:|
  | 21, a deflector | 30 |
  | 1, a turret | 20 |
  | 2, a gun | 15 |
  | 5, an engine; 8, a radar | 14 |
  | 19, a power store | 10 |
  | 9, a fight shield | 7 |
  | 15, a repair system | 3 |
  | any other, and any class over 21 | 1 |

  The pick is that device's property `0x200`, **the node it sits on**
  (`0x1002599b`, [13-control.md](13-control.md#the-component-record)).
- **Only a greater weight takes the pick** (`0x1002589a`, `0x10025984`), and
  both walks run from the last entry to the first, so among equals **the last
  listed keeps it**. With nothing alive the routine answers 0, and where the
  target does not answer the three interfaces the module asks of it the node is
  −1 (`0x1002414c`), which the turret's own setter makes 0 (below).

So **an AI unit shoots at a part, and a damaged part outweighs a whole one of
its class by up to twice** (*derived*): a whole deflector at 30 is aimed at
before a whole turret at 20, a turret at 0.4 of its life (32) before the
deflector, and a gun below 0.67 (20) before a whole turret. Running gear, at
7.5 to 15, is aimed at only on a machine with no live device heavier than that
— every assembled unit carries an engine at 14.

**Where the node goes** (*read*). The pair of the target's id and the node is
what the module writes to the turret, on every aiming pass (`0x10024b1b`) and
again before each shot (`0x10024f8f`), through `IDeviceManager` slot 16.

- **The turret** keeps it at `+0x94` and `+0x98`, a node of −1 made 0
  (`Control.dll:0x100280d0`–`0x100280de`), and relinks its guns only when the
  pair changes (`0x100280e7`–`0x100280f9`) — a new node as much as a new target,
  so when the part aimed at is destroyed and the pick moves on, **every guided
  gun's lock starts again** (`0x10028126`, `0x1002a160`; *derived*). It traces
  **that node's own sphere's centre** (`0x10028c40`): interface `0x20` slot 3
  asked with the pair and the request at `0x10048110`, whose fourth word is 1
  (`0x100291b5`). And it traces nothing once that node's life is 0
  (`0x100286ca`–`0x1002871e`).
- **Each gun** takes the pair in the relink (`0x10028183`–`0x10028195`), and its
  gate measures to the same point (`0x1002a8c0`, the request at `0x10048348`,
  fourth word 1 at `0x1002ae35`).
- **Each round** is handed the gun's pair as it leaves (`0x1002a514`), which
  the round's device manager writes straight into its seeker
  (`0x1002cb16`–`0x1002cb2b`), and the seeker steers at the same point
  (`0x100247c0`, the request at `0x10047a68`, fourth word 1 at `0x10025185`).
  A seeker whose node's life is 0 takes node 0 in its place, and with node 0's
  gone it steers at nothing (`0x10024836`–`0x10024860`).

**What that sphere is.** Interface `0x20` slot 3 looks at its request's fourth
word first (`AniMesh.dll:0x1000f3c5`): where it is 1 the answer is **one node's
own sphere** — the sphere of the node's level-0 slot in its current variant
(`0x100124d0`), the slot record's `+0x20` centre and `+0x2c` radius, through the
node's matrix, or the node's origin with a radius of 0 where the node has no
such slot (`0x1000f40e`). The three requests above are each written by a
static initialiser in `Control.dll`'s table (`0x1003ea2c`, `0x1003ea84`,
`0x1003e924`) as a mask, 0, 0 and 1. Only a request equal to the module's
default with no node gets the object's node sphere
([24-motion.md](24-motion.md#finding-the-ground--read)).

**The player's target names node 0** — a correction. `iron3d.dll` hands the
turret the target's id with a part of **0** (`0x10091b0e`), not with none, and
the turret's setter makes even −1 a 0. The branch of the gate and of the
turret's trace that asks the default request, and so gets the node sphere, is
taken only for a pair whose node is −1 or −2 (`0x1002a936`–`0x1002a943`,
`0x10028cb6`–`0x10028cc3`), and −2 is what an unguided gun on a `0x200` turret
is given with no target at all (`0x10028177`). So with a target a gate always
measures to **one node's own sphere**, node 0's for the player — the chassis's
root, or a building's first node — and a seeker has no other branch at all.
Earlier text here had the gate and the seeker take the node sphere's centre,
from reading the three requests as zeros: they lie in the module's
uninitialised data and are written as it loads. **openparkan follows this**:
an AI unit's turret traces the part, its gate measures to it and its round
steers at it, and the player's gate and rounds take node 0's own sphere. On
C02 M02's tower `23tower` that is the chassis `r_b_06`'s root, a sphere of
3.21 about the tower's origin and 3.89 m under its node sphere's centre
(*measured*), and the HQ's winged missiles still lock on it from 380 m and
bring it down.

*Measured* over the 458 assemblies, each whole, by the class of the device
that takes the pick (`weapons.ai_part`, `openparkan verify`): **a deflector on
435** — 372 of the 382 units and 63 of the 76 buildings. The rest are the
eight animals, whose one class-1 component on their root takes it (`bird`,
`crab`, `m_crab`, `l_arah`, `s_arah`, `tent`, `tushka`, `worm`); the two
practice targets, by their engine; eleven buildings by their power store (the
four bridges, the four ruins, `gen_l_n1`, `gener01` and `mtp_s_n1`); and
`mas_l_n1` and `tel_l_n1`, which carry no device and are aimed at by node 0. On
a warbot the deflector's node is its turret's own deflector housing — `TMdef`
on the Medium Battle Turret, a sphere of radius 0.91 — and on a bunker a part
of its own on the roof.

*Measured* on C03 M02's Small Bunker, `sbunk02`: its devices in order are a
power store, a fight shield, a repair system, a door, two class-13 and a class
26 and 25 of the building, then the turret (20), its camera, two guns (15), the
radar (14) and **the deflector `u_bun_def_l_01`, class 21, on its node 1**. So
a raider aims at the deflector on the roof, whose sphere of radius 1.55 stands
**14.5 m over the bunker's origin**, and after it at the turret beside it.

### The line every gun waits on — *read*, and *measured*

`0x10025c60`, which this page named as the clear line, is not a line query: it
is a test of two moving spheres, and it is the last of three steps. The whole
of it runs once a pass, for the unit, before the turrets and guns are walked
(`0x10024464`–`0x10024989`), and leaves one flag every gun reads
(`0x10024f69`). With no target the flag is 0 (`0x100249b5`).

**1. The two ends** (`0x1002447a`–`0x1002468b`).

- **From the firing unit's first turret**, not from a muzzle. `0x1001cd00`
  takes turret record 0 of the module's table, and `0x10016100` asks the unit's
  `IItemManager` slot 12 for that component's nodes — the one node its record's
  `+4` names (`Control.dll:0x1002ed90`) — and interface `0x20` slot 3 for that
  node's own sphere, with the request `{0xfff, 0, 0, 1}` at `0x10066be8`
  (written by the initialisers `0x10016210` and `0x10016220`). A unit with no
  turret keeps its own origin and a radius of 0.
- **To the part aimed at.** `0x10016050` asks the target the same slot for the
  node the picker chose, −1 taken as 0.
- **Started and stopped short.** The first radius is multiplied by **0.7**
  (`0x10024512`, `0x10059968`). When that and the second radius together are
  **less** than the distance between the centres (`0x1002454c`–`0x1002455b`), the
  start moves that far toward the target and the end moves **the whole of the
  target sphere's radius** back toward the start (`0x10024561`–`0x1002468b`).
  Otherwise the line runs centre to centre. So the line stops on the surface of
  the part's sphere and never enters the mesh it is aimed at.

**2. The world's line** (`0x1002468d`–`0x10024788`).

- **The query is `IWorld` slot 12** (`Terrain.dll:0x10025540`, vtable
  `0x1009a630`), not the sight ray's slot 7. It walks the same tree from the
  same root, by the same class table and the same interface `0x18` slot 6, and
  takes **a list of object ids to leave out**: an object whose own id (slot 9)
  is in the list is skipped, its children still walked
  (`0x10025690`–`0x100256cf`). The module hands it two, **its own unit's and the
  target's** (`0x100246c3`–`0x10024710`). So striking the target does not have
  to count as clear: the target is not asked.
- **The record is `[0x40a, 0, 0, 0, 0, 8, 0, 0]`** (`0x10024466`–`0x100244bc`,
  the four-word builder `0x10026110`). Classes **1, 3 and 10** — the landscape,
  buildings and `STAT` scenery — and **no unit**: class 4 is not in the mask,
  nor a round's 9. The one excluded flag, 8, is a mesh's portal batches and the
  landscape's flags-word `0x20`, on 0 of 275882 faces
  ([26-damage.md](26-damage.md#the-query-record-and-what-a-round-excludes--read-and-measured)).
  **No face class is excluded**, so unlike a round's query it stops on a
  lake's sheet and on the leaves a round flies through.
- **Anything met blocks the line, with one exception** (`0x1002478e`–`0x100247f5`).
  The module asks `CWorld::GetWorldFace` (slot 6) with `0x10` for the face
  struck and reads the flags word of its record, the first word of the struck
  object's interface `0x18` slot 5 answer. Where that carries **`0x20`** and
  the line — the shortened one — is **under 20 m** (`0x1005960c`), the line is
  clear, and the third step is skipped. For a mesh the word is the triangle's
  own first word (`AniMesh.dll:0x10013773`), so `0x20` is one of the two flags
  a round passes through, set on trees and the mines
  ([26-damage.md](26-damage.md#the-hit-test--read-and-measured)). For the
  landscape it is compacted from the face's mask (`Terrain.dll:0x100202e4`–
  `0x10020371`), `0x20` being that mask's `0x80`; that the mask is the file's
  face dword there is *inferred* from the same bits elsewhere, and if so no
  shipped face carries it: 0 of 275882 have `0x80` in the flags word, against
  6102 with `0x2000` (*measured*).

**3. The unit's own side** (`0x100247fa`–`0x1002497b`), only where the world's
line met nothing.

- The module takes the world queue's list of **class 4, every unit**
  (`World3D.dll!GetQueue`, slot 13, `0x10007a00`: a count and up to 3000
  pointers a class) and passes over its own unit and any whose behaviour's
  slot 17, **its owner**, is not its own unit's
  ([15-behaviour.md](15-behaviour.md)). A building is in no such list, and a
  unit of an allied clan is not of the same owner.
- For each of the rest it asks the agent's sphere in the world (interface
  `0x18` slot 9 with 2) and runs `0x10025c60`: the line as a sphere of radius
  **0.5** moving from its start to its end, against that sphere standing still.
  The line is blocked when the two overlap at the start, or first touch within
  the line's length — the same swept-sphere test as the collision pass's
  (`Control.dll:0x1001e9f0`), with 0.001 for the least squared length it will
  sweep.

**What does not enter it** (*read*). No gun and no round is asked anything: the
flag is set before the gun loop, and the loop reads it for a guided round, a
lobbed one and a beam alike. A round frame's flags (`.ctl` `+116`) change the
distance score and nothing else here. The target's class is not asked either;
the heavy-round rule is the only place the module looks at it. And an enemy
unit standing in the way, other than the target, does not block the line at
all.

*Measured* on C03 M02, along the raider's way to the player's Small Bunker in
openparkan's own run of the raid, sampled each half second, the landscape
alone, from the raider's launcher's muzzle to two points of the bunker and
along the line as read:

| the raider stands | the bunker's origin, z 11.9 | its node sphere's centre, z 21.4 | the read: turret sphere to the deflector's, z 26.4 |
|---:|---|---|---|
| 700 m | ground 125 m ahead | ground 127 m ahead | ground 125 m ahead |
| 600 m | 83 m ahead | 87 m ahead | 85 m ahead |
| 498 m | 24 m ahead | 25 m ahead | 22 m ahead |
| 429 m | 23 m ahead | 27 m ahead | 23 m ahead |
| **423 m** | 48 m ahead | 62 m ahead | **clear** |
| 399 m | 33 m ahead | 43 m ahead | clear |
| **390 m** | 29 m ahead | **clear** | clear |
| 349 m | 161 m ahead | clear | clear |
| 298 m | 106 m ahead | clear | clear |
| 204 m | 66 m ahead | clear | clear |
| 113 m | 62 m ahead | clear | clear |
| **106 m** | **clear** | clear | clear |

The middle of the box over the bunker's nodes' spheres, which openparkan asked
before, lies at the origin's height and clears with it, at 106 m. The bunker's
origin is under the lip of the plateau it is sunk into, and a line to it
grazes the ground all the way in; the deflector stands on the roof, and the
line to it clears as the raider tops a rise 423 m off and stays clear from
there. **That accounts for the recording's launch from afar.**

**What the recording has of the raid** (*seen*, "Let's Play - Parkan: Iron Strategy,
Part 6", -yNnsqudMzw, 13:40–13:54). The player is in the Small Bunker's manual
control, so the target panel's range is the raider's distance from the bunker, and its
sight is on the raider from 823 s on:

| time, s | 820 | 821 | 822 | 823 | 824 | 825 | 826 | 829 | 830 | 831 | 832 | 833 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| m | 457 | 445 | 434 | 423 | 412 | 398 | 384 | 345 | 334 | 320 | 306 | 292 |

- **The raider closes at 11 to 14 m/s**, 12.7 over the 13 s, not the steady 11.3 this page
  once took from two of those figures.
- **A pair leaves at 824.5 s**, with the raider about **405 m** off: at 10 frames a second, one
  orange light beside the raider's marker at 824.5 s and two from 824.6 s, drawing away from it
  as it walks, a yellow frame on them from 826.25 s, and by 829 s one ball with a grey trail.
- **It strikes at 834.2 s**, the raider about **290 m** off, and the mission fails. So 405 m
  took 9.7 s, 42 m/s on average: nothing like the 57 m/s the raider's own speed would add to a
  launch at 45. The read's launch is neither: the missile leaves at the raider's velocity and
  thrusts at 10 m/s² to 45, which takes 10.2 s over the 405 m
  ([The round's start](#the-rounds-start)). This page once read the 9.7 s as *45 m/s and no
  more*, the clamp it then had.
- **Nothing meets the rise.** A winged SSM's strike whites out the frame. The three flashes on
  the raider's marker in those 11 s (825.3, 832.3 and 833.0 s) follow the bunker's own guns'
  blue flares and carry its marker with them, so they are the player's hits; none stands between the raider
  and the view, and nothing else flashes.
- **Before 823 s** the sight is elsewhere and the panel on an animal, so a launch from behind
  the rise is not excluded by this alone; the line does exclude it, which clears 423 m off.
- **The raider swings as it tops the rise, and has come round by the launch** (*seen*
  2026-12-18, 10 frames a second from 822.5 to 825.6 s). The target panel draws the raider as
  the bunker sees it: its turret, which aims at the bunker, faces the panel in every frame, its
  two gun pods level either side. Its hull does not. To 823.9 s it stands 40° to 60° across the
  turret, three wheels of one side in view; between 823.9 and 824.3 s it swings round under it;
  and from 824.3 s to 825.6 s it is nearly head-on, two front wheels either side of the turret.
  Measured on the 4K frames at 824.3, 824.5 and 824.7 s, the middle of the two front wheels
  stands 16, 8 and −8 px off the turret's middle against a half-spread of about 90 px; on
  `R_M_03`, whose front wheels stand ±1.30 m across and 2.28 m ahead of the hull's origin, the
  turret on its middle, that is a hull 6°, 3° and 3° off its aim, under 10° allowing for the
  reading. The range readout agrees: 412 m at 824 s and 384 m at 826 s, 14 m/s, the most it
  closes at in the 13 s. **So the pair leaves at 824.5 s with the hull within about 10° of its
  aim**, 0.2 s after it came round, and openparkan's raider, 43° off as its first
  leaves on the install test's draw, ~~is late to come round, not wrong to swing~~ swings at the
  same place and launches before it does (*measured* 2026-12-18,
  [below](#the-line-every-gun-waits-on--read-and-measured)).

So the 365 to 390 m this page and the queue carried was *derived* from the strike with the
raider's speed wrong and the missile's wrong, and the launch is 405 m. This is one raid. A scan
of Part 6's and Part 6.5's key frames for the panel's red "Dangerous!" every 4 s finds no second
one, but it is a weak search: of this raid's 14 s it catches none (its one hit near, 812 s, is
before the panel holds the raider), and every other hit is a command screen or a red sky. So a
first pair lost to the rise is not *seen*, and not excluded in a game's other draws.

**What sets the launch** (*measured*). Not the round's range: the launcher's gate has opened long
before, at its value 8 of 500 m, and its score is 1.1 anywhere, over the 0.85 once its lock is done
and its turret has its aim. What holds it is:

1. the **7 s lock**, from 498 m to about 437 m in openparkan's run, the moment the score first
   passes, which asks each launcher's timer: each sets a wait of 0.5 to 2 s;
2. the **line clearing at 425 to 423 m**, which it must by the time the wait runs out, else
   the wait is spent and another set (the timer is asked before the line, above);
3. the **half second of the stroke**.

So the read puts the launch where those waits fall, and the stream decides it. Over 24 draws of
the behaviour's stream in openparkan, each launch of the first pair measured at C03 M02, **the
first leaves 410 to 432 m off**, the recording's about 405 at the near end of it. Where the pair
goes is another matter:

| of 24 | first leaves | the first pair | strikes |
|---:|---|---|---|
| 8 | 410 to 432 m | lands | 10.1 to 10.9 s after it leaves, the raider 270 to 289 m off on 7, and 391 m off on one |
| 16 | 415 to 423 m | one of it meets the rise | off the second pair, 19.8 to 20.8 s after the first leaves, the raider 160 to 293 m off |

**It is not in free fire** ([How the AI fires](#how-the-ai-fires--read)): it stands on the ground.
*Measured* 2026-12-24 over the same 24 draws, with its attack fired freely as this page had it, and by
its score as read:

| | first leaves | the first pair lands | the hull over 20° off as it leaves |
|---|---|---|---:|
| freely | 414 to 437 m off | on 12, the raider 271 to 310 m off | 19 of 24 |
| by its score | 412 to 434 m off | on 13, the raider 276 to 303 m off | 14 of 24 |

One draw of each lands nothing in 90 s. Both have the recording's 290 m inside and its 405 m
outside, so the raid tells them apart in neither way.

*Measured again* 2026-12-18, on the tree with the missions' and the weapons' rounds of that day
landed (the damage round's changes moving none of it: the same draw with its four engine commits
taken out lands where it does with them). On the one draw of 391 m the attack picks its point
again 4.5 s after the launch and the new way takes the raider back 9 m and holds it still two
seconds before it goes on. Before, 2026-12-13, with a walk's points timed as read and the ground
contact run once a frame ([24-motion.md](24-motion.md#not-established)), it was 7 landing at 269 to
299 m and 17 losing one, the next at 171 to 276 m; and before that 9 landed, the raider 255 to
268 m off, which left the recording's 290 outside. It is inside now.

**The turret's trace as read changes none of it** (*measured* 2026-12-18). With the raider's turret
asking its channels the bearing and the rise from its rest
([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)), in place of the nudge
that stood in for `0x10026e20`, 24 draws of the raider's stream — stepped on by 0 to 23 before the
raid — come out exactly as they did under the nudge, launch, loss and strike: the two put the
raider's sight on the same line, the read within 0.09° of its point on each of the mission's
eight turrets (its three animals' were then still nudged; since 2026-12-18 they are traced as
any turret is, and only the two spiders' yaw points stand in one place,
[34-progression.md](34-progression.md#the-medusas--read-and-measured)).
Which way the first pair goes is the raider's path's, not its aim's.

**The first pair and the raider's swing** (*measured* 2026-12-05, on the install test's draw of that
day). A missile leaves at its shooter's
velocity, and openparkan's raider swings as it tops the rise. On the install test's draw it
is going 14.3 m/s, 43° off its aim, as the first leaves: 9.7 m/s across the missile's axis,
which no thrust takes off and the bleed only at 3 m/s a second. 2.5 s and 58 m on, the missile
is 13 m left of the line it was aimed along, which cleared the rise by fractions of a metre, and
meets the ground there; its 45 m blast ends the second a step later, 4 m off. The strike is then
the second pair's. The one raid watched lost none, and its flight was 0.5 s shorter than the
read's at the same range. ~~Whether the game's raider tops the rise swinging so, which turns on its
path rather than its missile, is not established.~~ **It swings, and is round by the launch**
(*seen* 2026-12-18): 40° to 60° across its turret to 823.9 s, within about 10° of its aim from
824.3 s, and the pair leaves at 824.5 s
([above](#the-line-every-gun-waits-on--read-and-measured)), so the game's first pair leaves with
about a quarter of the speed across its axis that openparkan's does, or less. What makes
openparkan's late — where its raider tops the rise against its launch, or how fast its hull
comes round — is its path and its drive, not established. ~~What makes openparkan's late~~
**Nothing does: it launches early** (*measured* 2026-12-18, the raid played as the install test
plays it, the raider's hull, range and walk read every tenth of a second, over the install
test's draw of the walker's search and six more, `walk_seed` 1 to 6). The engine's raider walks
the leg into its path's corner at (286, 797) with its hull 43° off its aim, and at the corner
swings onto the next leg, toward (293, 858), in 0.3 to 0.4 s to 7° to 9° off, between about 418
and 413 m: the recording's swing, 40° to 60° to 3° to 6° in 0.4 s, comes between about 413 and
408 m (823.9 to 824.3 s on the range readout), within 5 m of it and the same in speed and size.
What differs is the first pair: on six of the seven draws it leaves at 417.8 to 419.3 m, just
as the swing begins, and on the seventh at 434.3 m on the leg before it, 43° off; the recording's
leaves at 405 m, 0.2 s after its swing. ~~Which of the read's waits — the 7 s lock from the score
first passing, the launcher's timer of 0.5 to 2 s, the half second of the stroke — runs longer in
the game is not established.~~ **None needs to** (*measured* 2026-12-20, traced a tick at a time):
the seven draws stepped the walker's search and not the behaviour's stream, so all seven drew the
same launcher waits. Traced, the chain is the read's. The lock starts as the raider comes inside
the round's 500 m, 499.6 m off, and runs its 7 s down while the hull walks 29° to 66° off its aim
on the legs before the corner; it runs out 437.6 m off, and only then does a launcher's score pass
(its own factor is 1 − the lock left × π × *d* ÷ *R* till then), so each launcher's timer is asked
there and drawn, 1,435 and 1,579 ms on that stream; the line has cleared by the time the first runs
out, 422.7 m off, and the pair leaves 0.3 s into the stroke, 418.3 m off. So the launch falls where
the timers do. Over 24 draws of the raider's stream, stepped 0 to 23 before the raid, the lock runs
out 433.0 to 444.0 m off and the first leaves **404.5 to 438.8 m** off: on 7 after the hull has come
round, 404.5 to 415.1 m off with it within 0.7° to 10.6° of its aim, and on draw 7 at 404.5 m and
10.1° off, the recording's launch; on 17 before, 412.7 to 438.8 m off and 14° to 45° off. Two
launchers' waits drawn at once favour an early first launch, and the recording's is late in the
read's span, not outside it. Where the game's lock started is not seen: the recording's panel has
no range before 823 s. The clamp this page once read sent every
missile off at 45 along its aim and lost the first pair on 3 of 32 draws; it was a misread
([The round's start](#the-rounds-start)).

**The second pair** (*read*). The launcher's interval is 13,000 ms and its stroke 667 ms
(`e_gun_ml_18`), and the lock, put back as the stroke starts, runs out first, at 7 s: so the next
pair leaves 13.7 s after the first, 180 to 190 m on, about 240 m off. By then the attack's next
point, a random place inside the building's sphere every 8 to 16 s, may have the raider walking
away, which is why a strike off the second pair can read further off than its launch.

### The lead is the turret's fastest gun — *read*, and *measured*

The fight module's table is two vectors deep. **A turret record is 52 bytes**
(`0x1002522c`) and a **gun record 88** (`0x1002520b`); the turret keeps the turret
component at `+4`, its own vector of gun records at `+8` (count `+0xc`, data `+0x14`)
and, at **`+0x1c`, the index of one of them**. The builder (`0x1001be10`) files each
class-1 component as a new turret record and each class-2 or class-30 component
after it into **the last turret's** list (`0x1001bf82`–`0x1001bfcf`), and sets
`+0x1c` to 0 (`0x1001bf6a`).

**`+0x1c` is the fastest gun.** The module's refresh (`0x1001c1a0`, called from the
unit takt at `0x10005037`, from `MBehaviour`'s variable and debug paths at
`0x1000a7c5` and `0x1000d0ab`, and from the go and attack tasks at `0x1003be2f` and
`0x1003c2b1`) zeroes `+0x1c` and a running best (`0x1001c2a9`, `0x1001c2b0`) and
then, for each gun in turn, keeps the index whose record `+0x14` is **strictly
greater** (`0x1001c37d`–`0x1001c398`). That `+0x14` is property `0x54`, the round's top
speed, read when the record is filled (`0x1001b52b`, `0x1001b545`). The aiming pass
then reads gun `+0x1c`'s component (`0x10024b5c`–`0x10024b6a`), asks it for property
`0x54` and writes that to the turret's own (`0x10024ba2`).

- **Those are the only two writers.** `+0x1c` is written in exactly two places in
  `Behavior.dll`, the builder's 0 and the refresh's pick. A **third copy of the same
  loop is dead code**: `0x1001bb30` is a standalone picker over the same field that
  nothing calls — no `call` or `jmp` reaches it and its address appears nowhere in
  the file, in a vtable or otherwise.
- **So a turret leads for one gun and misleads for the rest** (*derived*). A turret
  in `CIS_POINTTRACE` aims at where a target moving at its velocity less the unit's own meets a
  round at the lead speed ([The player's target reaches the turret](#the-players-target-reaches-the-turret--read)),
  and every gun on that turret fires down the same barrel line.

*Measured* over the 458 assemblies: **407 turret records**, 312 of them carrying two
guns or more, and on **160** the guns' round speeds differ. On **85** of those 160
the fastest is not even the first gun fitted. **91 of the 160 are led by a 10,000 m/s
beam** — a laser or a taser — and a lead speed of 10,000 is no lead at all: the
turret aims where the target stands, so the missiles beside the laser are fired with
no allowance whatever. The mixed turrets' fastest-over-slowest runs 1.06 to 285.7,
median 111.1.

## The weapons the player builds — *measured*, with *derived* rates

Damage a round is the panel's; damage a second is `damage × shots a second`,
× the beams on a salvo gun. It ignores armour, shields and the level ratio
([26-damage.md](26-damage.md)). *Shots a second* is the stat panel's `1000 ÷ max(1,
value 3)`; a gun also waits out its barrel's stroke first, so it fires more slowly than
this ([Firing, from button to round](#firing-from-button-to-round--read-and-measured)).

| weapon | code | kind | ammunition | energy a shot | ms between shots | shots a second | barrels | damage a round | blast m | round m/s | range m | damage a second | energy a second |
|---|---|---|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|
| Tiny 37mm Cannon | `T37Can` | GUN | clip 300/600 | 0.1 | 200 | 5.00 | 1 | 100 | — | 350 | 300 | 500 | 0.5 |
| Tiny Laser | `LTR` | LAS | energy | 3.2 | 700 | 1.43 | 1 | 150 | — | 10000 | 1000 | 214 | 4.6 |
| Tiny Missile Lr | `TML2T` | MIS | clip 2/4 | 0.2 | 1250 | 0.80 | 2 | 280 | 4 | 70 | 300 | 224 | 0.2 |
| Tiny Taser | `TTas` | TAS | energy | 1.8 | 800 | 1.25 | 2 | 160 | — | 10000 | 90 | 200 | 2.2 |
| Small Flame Thrower | `SFT` | FLM | clip 60/80/100 | 0.1 | 500 | 2.00 | 1 | 105 | 2 | 50 | 140 | 210 | 0.2 |
| Small Autocannon | `S75Can` | GUN | clip 300/400/500 | 0.15 | 250 | 4.00 | 1 | 150 | — | 350 | 350 | 600 | 0.6 |
| Small Red Laser | `SRLs` | LAS | energy | 5 | 700 | 1.43 | 1 | 235 | — | 10000 | 1000 | 336 | 7.1 |
| Small Missile Lr | `SML4S` | MIS | clip 4/8 | 0.25 | 1250 | 0.80 | 4 | 340 | 6 | 65 | 350 | 272 | 0.2 |
| Small Rocket Lr | `SRL9S` | ROC | clip 9/18 | 0.24 | 750 | 1.33 | 9 | 225 | 2 | 100 | 250 | 300 | 0.3 |
| Small Taser | `STasMK1` | TAS | energy | 2.5 | 1000 | 1.00 | 2 | 290 | — | 10000 | 110 | 290 | 2.5 |
| Medium Flame Thrower | `MFT` | FLM | clip 25/35/45 | 0.45 | 750 | 1.33 | 1 | 420 | 2.5 | 50 | 170 | 560 | 0.6 |
| Medium Cannon | `M125Can` | GUN | clip 60/100 | 0.55 | 900 | 1.11 | 1 | 500 | — | 300 | 400 | 556 | 0.6 |
| Medium Howitzer | `M125How` | GUN | clip 60/100 | 0.4 | 1200 | 0.83 | 1 | 400 | 2.5 | 100 | 350 | 333 | 0.3 |
| Medium Red Laser | `MRLas` | LAS | energy | 16 | 2250 | 0.44 | 1 | 750 | — | 10000 | 1000 | 333 | 7.1 |
| Medium Dbl R.Las | `MDRLas` | LAS | energy | 18 | 1600 | 0.62 | 3 (salvo 2) | 420 | — | 10000 | 1000 | 525 | 11.2 |
| Medium Dbl G.Las | `MDGLas` | LAS | energy | 20 | 1850 | 0.54 | 3 (salvo 2) | 500 | — | 10000 | 1000 | 541 | 10.8 |
| Medium Missile Lr | `MML4M` | MIS | clip 4/8 | 0.75 | 2000 | 0.50 | 4 | 810 | 10 | 60 | 400 | 405 | 0.4 |
| Medium winged SSM | `MWML1M` | MIS | clip 1/2 | 0.5 | 13000 | 0.08 | 3 | 60000 | 45 | 45 | 700 | 4615 | 0.0 |
| Medium Missile Lr | `MML9S` | MIS | clip 9/18 | 0.25 | 1250 | 0.80 | 9 | 340 | 6 | 65 | 350 | 272 | 0.2 |
| Medium Rocket Lr | `MRL9M` | ROC | clip 9/18 | 0.7 | 1500 | 0.67 | 9 | 680 | 3.5 | 90 | 300 | 453 | 0.5 |
| Medium Rocket Lr | `MRL16S` | ROC | clip 16/32 | 0.24 | 750 | 1.33 | 16 | 225 | 2 | 100 | 250 | 300 | 0.3 |
| Medium Taser | `MTas` | TAS | energy | 8 | 1750 | 0.57 | 2 | 900 | — | 10000 | 130 | 514 | 4.6 |
| Large Flame Thrower | `LFT` | FLM | clip 30/40/50 | 0.85 | 1500 | 0.67 | 1 | 790 | 3.5 | 40 | 200 | 527 | 0.6 |
| Large Rail Gun | `L80mmRG` | GUN | clip 75/100 | 12.5 | 1200 | 0.83 | 1 | 1200 | — | 500 | 600 | 1000 | 10.4 |
| Large Cannon | `L152mmC` | GUN | clip 40/60 | 1 | 2000 | 0.50 | 1 | 900 | — | 250 | 500 | 450 | 0.5 |
| Large Howitzer | `L152mmH` | GUN | clip 60/80 | 0.75 | 3000 | 0.33 | 1 | 700 | 4 | 85 | 400 | 233 | 0.2 |
| Lrg Pumping Laser | `LPumL` | LAS | clip 30/40/50 | 1.4 | 2500 | 0.40 | 1 | 1300 | — | 10000 | 1000 | 520 | 0.6 |
| Large Red Laser | `LTRedL` | LAS | energy | 28 | 3100 | 0.32 | 4 (salvo 3) | 450 | — | 10000 | 1000 | 435 | 9.0 |
| Large Green Laser | `LTGrnL` | LAS | energy | 32 | 3350 | 0.30 | 4 (salvo 3) | 500 | — | 10000 | 1000 | 448 | 9.6 |
| Large Blue Laser | `BTBluL` | LAS | energy | 35 | 3600 | 0.28 | 4 (salvo 3) | 550 | — | 10000 | 1000 | 458 | 9.7 |
| Large Missile Lr | `LML4L` | MIS | clip 4/8 | 2.2 | 4000 | 0.25 | 4 | 2100 | 12 | 55 | 450 | 525 | 0.6 |
| Large Missile Lr | `LML9M` | MIS | clip 9/18 | 0.75 | 2000 | 0.50 | 9 | 810 | 10 | 60 | 400 | 405 | 0.4 |
| Large Winged SSM | `LWML1L` | MIS | clip 1/2 | 0.7 | 16000 | 0.06 | 3 | 100000 | 60 | 35 | 700 | 6250 | 0.0 |
| Large Missile Lr | `LML16S` | MIS | clip 16/32 | 0.25 | 1250 | 0.80 | 16 | 340 | 6 | 65 | 350 | 272 | 0.2 |
| Large Winged SSM | `LWML2M` | MIS | clip 2/4 | 0.5 | 13000 | 0.08 | 3 | 60000 | 45 | 45 | 700 | 4615 | 0.0 |
| Large Rocket Lr | `LRL9L` | ROC | clip 9/18 | 2 | 1500 | 0.67 | 9 | 1900 | 4 | 80 | 450 | 1267 | 1.3 |
| Large Rocket Lr | `LRL16M` | ROC | clip 16/32 | 0.7 | 1500 | 0.67 | 16 | 680 | 3.5 | 90 | 300 | 453 | 0.5 |
| Large Rocket Lr | `LRL36S` | ROC | clip 36 | 0.24 | 750 | 1.33 | 36 | 225 | 2 | 100 | 250 | 300 | 0.3 |
| Large Taser | `LTas` | TAS | energy | 14 | 2750 | 0.36 | 2 | 850 | — | 10000 | 90 | 309 | 5.1 |

The enemy variants and the huge guns:

| weapon | code | kind | ammunition | energy a shot | ms between shots | shots a second | barrels | damage a round | blast m | round m/s | range m | damage a second | energy a second |
|---|---|---|---|---:|---:|---:|---|---:|---:|---:|---:|---:|---:|
| Large Rail Gun | `_RG` | GUN | unlimited | 12.5 | 1200 | 0.83 | 1 | 1200 | — | 500 | 600 | 1000 | 10.4 |
| Large Flame Thrower | `_FT` | FLM | unlimited | 0.85 | 1500 | 0.67 | 1 | 790 | 3.5 | 40 | 200 | 527 | 0.6 |
| Large Cannon | `_152C` | GUN | unlimited | 1 | 2000 | 0.50 | 1 | 900 | — | 250 | 500 | 450 | 0.5 |
| Large Howitzer | `_152H` | GUN | unlimited | 0.75 | 3000 | 0.33 | 1 | 700 | 4 | 85 | 400 | 233 | 0.2 |
| Lrg Pumping Laser | `_PumL` | LAS | unlimited | 1.4 | 2500 | 0.40 | 1 | 200 | — | 10000 | 1000 | 80 | 0.6 |
| Large Rocket Lr | `_RL9L` | ROC | unlimited | 2 | 1500 | 0.67 | 9 | 1900 | 4 | 80 | 450 | 1267 | 1.3 |
| Large Missile Lr | `_ML4L` | MIS | unlimited | 2.2 | 4000 | 0.25 | 4 | 2100 | 12 | 55 | 450 | 525 | 0.6 |
| Large Missile Lr | `_ML9M` | MIS | unlimited | 0.75 | 2000 | 0.50 | 9 | 810 | 10 | 60 | 400 | 405 | 0.4 |
| Large Rocket Lr | `_RL16M` | ROC | unlimited | 0.7 | 1500 | 0.67 | 16 | 680 | 3.5 | 90 | 300 | 453 | 0.5 |
| Large Missile Lr | `_ML16S` | MIS | unlimited | 0.25 | 1250 | 0.80 | 16 | 340 | 6 | 65 | 350 | 272 | 0.2 |
| Large Rocket Lr | `_RL36S` | ROC | unlimited | 0.24 | 750 | 1.33 | 36 | 225 | 2 | 100 | 250 | 300 | 0.3 |
| Huge Cannon | `L152mmMC` | GUN | unlimited | 0.01 | 2000 | 0.50 | 1 | 640 | 2.5 | 200 | 500 | 320 | 0.0 |
| Huge Red Laser | `HRLM` | LAS | unlimited | 0.01 | 2000 | 0.50 | 1 | 800 | — | 10000 | 1000 | 400 | 0.0 |
| Huge Cannon | `H152mmBC` | GUN | unlimited | 0.01 | 2000 | 0.50 | 1 | 640 | 2.5 | 200 | 500 | 320 | 0.0 |
| Huge Pumping Laser | `HRLB` | LAS | unlimited | 0.01 | 2000 | 0.50 | 1 | 1700 | — | 10000 | 1000 | 850 | 0.0 |
| Huge DG Laser | `HDGLB` | LAS | unlimited | 0.01 | 2000 | 0.50 | 2 (salvo 2) | 550 | — | 10000 | 1000 | 550 | 0.0 |
| Huge TB Laser | `HTBLB` | LAS | unlimited | 0.01 | 2000 | 0.50 | 4 (salvo 3) | 470 | — | 10000 | 1000 | 705 | 0.0 |
| Huge Flame Thrower | `HFTB` | FLM | unlimited | 0.01 | 2000 | 0.50 | 1 | 790 | 6 | 45 | 250 | 395 | 0.0 |
| Huge Rocket Lr | `HMRL9B` | ROC | unlimited | 0.01 | 2000 | 0.50 | 9 | 1350 | 5 | 75 | 400 | 675 | 0.0 |
| Huge Missile Lr | `HBML9B` | MIS | unlimited | 0.01 | 250 | 4.00 | 9 | 3000 | 15 | 75 | 700 | 12000 | 0.0 |

## The two guns nothing carries — *measured*

`objects.rlb` holds 71 `e_gun_*` records and **61 are fitted** on at least one
of the 458 `UNITS/**/*.dat`. `e_gun_bl_03` and `e_gun_tl_02` are fitted on
**none**, and nothing else in the install names them either:

- They are two of the four `e_gun_*` absent both from the 395-entry part list
  every `.trf` carries — the same 395 entries in all 29 trees — and from
  `objects.dlb`. The other two are `e_gun_ll_11` and `e_gun_ml_16`, whose
  controllers are empty outright. **The catalogue cannot offer what the
  research tree does not list** ([38-designs.md](38-designs.md#the-catalogue--read-and-measured)).
- Their controllers (`guns.rlb/o_gun_ba_03.ctl`, `o_gun_ta_02.ctl`) hold one
  channel each — node 1, flags `0x8`, rate 1.5, frames 1 → 3, control point −1 —
  and **no components at all**.
- Their `.cpt` is 4 bytes, one empty stream and no control point. Only those
  four guns and the five `e_gun_fs_*` fortification builder modules, which have
  no gun to point, have one that small. **A gun with no muzzle point could not
  fire even if it had a gun component**
  ([Where the round leaves](#where-the-round-leaves-and-which-way)).

**So the unpaired follower is never reached.** Summed over the merged control
system of each of the 458 assemblies, **1,015 followers and not one without a
gun**; no assembly has more followers than guns. They are art left in the
archive after the gun was taken out.

*Control*: the same sweep finds `e_gun_bl_15` fitted 20 times, `e_gun_bc_06`
28 and `e_gun_tl_04` exactly **once** — a single fitting is visible, so a zero
means zero. And the part list all 29 trees share names `e_gun_bs_01`, which is
assembled nowhere, so "in the tree" and "assembled" are detected apart.

## Not established

- ~~Whether a target the hero's AI set before the player took over survives
  into first-person play.~~ Moot: the player's target list sets the turret's
  target whenever the player's target changes
  ([The player's target reaches the turret](#the-players-target-reaches-the-turret--read)).
- ~~Whether the landscape is one of the objects IWorld slot 7 walks, so that the
  sight ray converges on the ground and not only on objects.~~ **Answered**: it
  is the **root** the walk starts from, class 1, and its interface `0x18` slot 6
  is `GetFirstIntersectedFace`; the ray excludes no face, so unlike a round it
  stops on a lake's surface
  ([Where the round leaves, and which way](#where-the-round-leaves-and-which-way)).
- ~~The vector a falling round's mount solves for.~~ The traced point less
  `TurretCenter`'s position; a turret in `CIS_MANUALCONTROL` gets no lift and its
  gun is ready. `TurretCenter`'s vector is (0, −1, 0) on node 0 in 57 of 59 turret
  `.cpt`, so on an upright turret the lift is upward (*measured*). ~~Still open: how
  a lobbed round's gun fitted as a part on a turret with no follower channel, the
  Small Bunker's `e_gun_fc_08` on `e_bnt_lt_01`, is raised; the gun's gate (report
  7, `0x10029d27`, `0x10029e37`) refuses a target past value 8, `.ctl` `+108`.~~
  **The case does not arise**: a gun fitted as a part brings its own follower, so
  the Small Bunker's flamers are mounted and lifted like any other, and of the 19
  shipped guns that do hang on no follower none fires a lobbed round
  ([A gun with no follower is ready from birth](#a-gun-with-no-follower-is-ready-from-birth--read-and-measured)).
  Report 7 is two refusals, not one: `0x10029d27` is the ready byte and
  `0x10029e37` the range, which is value 8, the round's `.ctl` `+108`, already read
  in [A guided gun waits for a lock](#a-guided-gun-waits-for-a-lock--read-and-measured).
- ~~`e_gun_bl_03` and `e_gun_tl_02` carry a follower and no gun. The turret's
  takt reads the paired gun without a check, so either they are never fitted or
  the follower pairs with a later part's gun~~ — **measured**: never fitted, and
  absent from every research tree and from `objects.dlb`
  ([The two guns nothing carries](#the-two-guns-nothing-carries--measured)).
- ~~The fight module's two aim factors (interface `0x202` slot 10), and what
  tasks 2, 3 and 5 are.~~ Answered: `1 − θ × d ÷ R` from the turret's aim stage
  and the gun's report; the tasks are go, attack and search
  ([How the AI fires](#how-the-ai-fires--read)).
- ~~Which of a turret's guns lends its round speed as the lead (the turret
  record's `+0x1c`), what `MBehaviour+0x614` measures against the 0.5 of the
  threshold, and the target id's nibble 3 that frees the winged SSMs.~~ All
  three answered. The lead is **the fastest** gun's: the refresh keeps the index
  of the strictly greatest round speed and a standalone picker over the same
  field (`0x1001bb30`) is dead code
  ([The lead is the turret's fastest gun](#the-lead-is-the-turrets-fastest-gun--read-and-measured)).
  `+0x614` is the unit's **live forward top speed**, so the bar is 0.5 m/s, and
  19 shipped assemblies — the fixed towers and the targets — are authored under
  it ([How the AI fires](#how-the-ai-fires--read)). The nibble is the object
  id's **class**, 3 being a building and 4 a unit, so a winged SSM is held for
  buildings ([above](#how-the-ai-fires--read)). Class 2, the one bit an outer
  camera's query drops from a round's, is an agent loaded from a `WPNS` record,
  and no object of the shipped game is one
  ([30-turrets.md](30-turrets.md#what-the-outer-cameras-line-meets--read)).
- ~~Which fight-module bar a building's guns must clear. With the walker's 0.85
  the Small Bunker's flamers only fire at a unit close to its own ground level,
  never at hovering flyers, so the warbots do the fighting.~~ **Read**: a
  building takes 0.85 by its Type, as a machine at 0.5 m/s or more does, while a
  flyer and anything slower, the fixed towers among them, take 0.45. The premise
  was wrong: the bunker's flame scores 1 at any height, its round's bit 8
  returning before the target's motion is looked at (`0x1001ba00`), so with its turret settled it
  passes 0.85 on a flyer 15 m up as on a walker, and the engine's bunker fires 6
  flames in 6 s on a flyer hovering 80 m out
  ([How the AI fires](#how-the-ai-fires--read)).
- ~~The order record whose `+0x30` id lets the go, attack and search tasks fire
  without aim (`0x10014bd0`); whether a self-given attack carries one; and
  the height term in the distance score.~~ **Read**. The record is no order's but the
  unit's own state, and the id is the building it stands on, so an order's attack
  and a self-given one are alike: free on a building, by the score in the open.
  ~~The height is the firing unit's origin's above its target's, so firing down
  loses score.~~ There is no height term: the slot is written over with √3 times the target's
  speed across the line (`0x10024422`), so a target that crosses scores less
  ([How the AI fires](#how-the-ai-fires--read)).
- ~~Why C03 M03's Light Tower waits for 121 m.~~ **Read** and **measured**: the hero runs across its
  line at 5 to 14 m/s until 566.9 s, and its score, which that lowers, first passes 0.85 as he
  turns in ([How far a gun tower fires](#how-far-a-gun-tower-fires--read-measured-and-seen)).
- ~~What the AI's clear line is (`0x10025c60`, `0x10024981`): its two ends, the
  query, whether striking the target counts as clear, and whether a guided or a
  lobbed round asks it at all.~~ **Read**, and **measured** on C03 M02. One line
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
  ([The part the AI aims at](#the-part-the-ai-aims-at--read-and-measured),
  [The line every gun waits on](#the-line-every-gun-waits-on--read-and-measured)).
  Still open:
  - ~~whether a building's mesh agent, which hangs on `CBuilding`, answers the
    same id as the building, so that leaving the target's id out leaves its
    faces out~~ — **read**, as the same object. `CBuilding` slot 9 is its agent's
    slot 9, through `+0x30` (`Terrain.dll:0x100573f0`), so the two cannot differ; the
    world tree holds the `CBuilding`, whose slot 11 answers 3 (`0x10057da0`) and whose
    interface `0x18` is its stand-in for the mesh (`0x10057c20`), and its children,
    slot 15, are its agent's (`0x10056ae0`): the units standing on it, class 4, which
    the query's mask does not ask. So the id leaves its faces out and nothing else
    of it comes in, and **openparkan, which leaves the whole target out, has it
    right**;
  - ~~that the landscape's slot-4 record's `+0x3c`, which its slot 5 compacts
    into the word the 20 m exception reads, is the file's face dword~~ — **read**.
    The query answers `this + 0x18` (`Terrain.dll:0x1001b0f5`, vtable `0x1009a3c4`
    slot 4, `0x1001a470`), and stores the face record's first dword at `this + 0x54`
    (`0x1001a52f`–`0x1001a531`), which is that record's `+0x3c`. So word `0x20` is
    the flags word's `0x80`, which 0 of the 275882 faces carry, and **the 20 m
    exception never fires on shipped ground**; the same scan finds 6102 with
    `0x2000`. openparkan asks a mesh's triangle flags only, and has it right;
  - ~~the 25 to 50 m between openparkan's first launch on C03 M02, 414 m off, and
    the recording's, 365 to 390 m (*derived*)~~ — **there were none**. *Seen*, the pair
    leaves about 405 m off and strikes 9.7 s later, the raider about 290 m off; the
    derivation had the missile's speed and the raider's wrong. The read's launch is
    spread by its waits, 410 to 432 m over 24 draws. ~~A strike lands 272 to 293 m off on 29 of
    32, once a round is held to its top speed.~~ **No round is held to it**: a missile leaves at
    its shooter's velocity and thrusts to its top, and the first pair lands on 8 of 24 draws,
    the raider 270 to 289 m off on 7, and meets the rise on 16
    ([What the recording has of the raid](#the-line-every-gun-waits-on--read-and-measured)).
    ~~Still open: **whether the game's raider tops the rise swinging off its aim**, as
    openparkan's does on those 16~~ — **it swings, and has come round by the launch** (*seen*
    2026-12-18): on the bunker's target panel the raider's hull stands 40° to 60° across its
    turret to 823.9 s and within about 10° of its aim from 824.3 s, and the pair leaves at 824.5 s.
    Not the turret's doing: the angle routine `0x10026e20`, read 2026-12-18, leaves every one of
    24 draws as it was. ~~Still open: **why openparkan's raider is still 43° off as its first pair
    leaves** — where it tops the rise against its launch, or how fast its hull comes round, its
    path's and its drive's~~ — **its swing is not late, its launch is early** (*measured*
    2026-12-18, the engine played a tenth of a second at a time over seven draws of the walker's
    search): on six the hull swings from 43° off to 8° at its path's corner between 418 and 413 m,
    in 0.3 to 0.4 s, where the recording's swings in 0.4 s between about 413 and 408 m to 3° to
    6°, and on those six the first leaves at 417.8 to 419.3 m, as the swing begins; on the seventh
    it leaves at 434.3 m with the hull still 43° off. ~~Still open: what holds the game's launch to
    405 m, 18 m after the line clears, where the read's waits let the engine's go 410 to 434 m off
    on every draw measured; and the recording's one raid is the only one found~~ — **nothing the
    engine shortens: the launchers' timers** (*measured* 2026-12-20). The seven draws stepped the
    walker's search and left the behaviour's stream where it was, so every one drew the same two
    launcher waits, 1,435 and 1,579 ms. Over 24 draws of the stream, the raider's own 0 to 23 steps
    on, the 7 s lock runs out 433.0 to 444.0 m off, the waits are drawn there, and the first
    leaves 404.5 to 438.8 m off: on 7 of the 24 after the hull has come round, 404.5 to 415.1 m
    off with it 0.7° to 10.6° off its aim, one at 404.5 m and 10.1° off as the recording's; on the
    other 17 at 412.7 to 438.8 m, 14° to 45° off. The recording's one raid lies in the read's span
    ([The first pair and the raider's swing](#the-line-every-gun-waits-on--read-and-measured)).
- ~~Whether a guided round's velocity turns with it, or lags its heading with thrust pulling
  it round.~~ **Read**: it turns with it. The steering is a spin (`IControl` slot 4,
  `0x1000cea8`), the velocity is kept in the round's frame (`+0x1c8`), and each step turns it
  into the world by the frame it starts with and then turns the frame (`0x10005370`,
  `0x10014610`, `0x10014e43`). openparkan's stand-in had it so
  ([Guided rounds differ in how hard they steer](#guided-rounds-differ-in-how-hard-they-steer--read-and-measured)).
  Read with it: a missile thrusts from its shooter's velocity, and nothing holds any round to
  its top speed ([The round's start](#the-rounds-start)).
- ~~The turret's property `0xf00` (`Control.dll:0x10028bb0`), the share of its aim
  the turret factor's *θ* takes at stage 1, and the gun's report codes 2 to 8:
  openparkan stands a settled turret and a run-out lock in for them~~ — **read**:
  the property is 1 − the greater of the channels' gaps, doubled for a wrapping
  yaw, × 1.1 and held to 1
  ([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)), and any
  report but 0 and 1 is π ([How the AI fires](#how-the-ai-fires--read)). openparkan
  takes both. ~~Where the takt stores each code stays
  [35-hud.md](35-hud.md#the-weapons-list--read-and-measured)'s stand-in: the word is
  worked out from the gun's state now.~~ **Read** 2026-12-18: the fire routine stores each
  where it decides and the word holds while the gun sleeps, slot 3 storing 3 on a new state
  word and 2 on a reset ([Where the takt stores the report](#where-the-takt-stores-the-report--read));
  openparkan stores them so.
- ~~A seeker's value 2: read by nothing found.~~ Answered: it is the gun's lock
  ([A guided gun waits for a lock](#a-guided-gun-waits-for-a-lock--read-and-measured)).
- ~~What an AI turret's state word is while it fights.~~ `0x400`, set on every
  aiming pass, ~~so its unguided guns keep the target and the range gate~~ but only after the
  target is handed over. ~~Whether the relink runs between that set and the gun's shot was not
  followed.~~ **Read** 2026-12-28: it runs before the set, but a unit's turret is in `0x400` from the bind of its
  record on, so its unguided guns have their gate from the first target; a building's from the second
  ([How the AI fires](#how-the-ai-fires--read)).
- ~~Whether a turret whose unit has lost its target follows the target itself or the place it was last in reach.~~
  **Read**, and **measured** in an emulator (2026-12-28): the target itself, live and led. It keeps no place
  ([A turret follows the target its unit has lost](#a-turret-follows-the-target-its-unit-has-lost--read-measured-and-seen)).
  The recordings favour it and cannot settle it alone: no passage found has 25° between the two with the unit on
  the target panel.
- Whether a gun off its turret's list, a builder's battle-slot gun (`e_gun_lc_03`), is seen to fire past its range: it
  should, as a medusa's does, and no recording was looked at for one.
- ~~Which matrix `AniMesh` interface `0xb` slot `0x10` hands the effect manager for
  its argument 2, with which the manager keeps a beam's muzzle on the shooter's
  node 0 and carries it back into the world each tick
  ([A beam outlives its round](#a-beam-outlives-its-round--read-and-measured)).
  That it is the node's world matrix is *derived* from the point going both ways
  through it.~~ — **read**: the node record's `+0x20`, the object's world matrix
  times the node's chain of keyed poses as the pose walk builds it
  (`AniMesh.dll:0x10005320`,
  [13-control.md](13-control.md#a-buildings-load-group--read-and-measured)).
- What the host does with the (0, `0xe`) call `World3D.dll` makes when a gun
  is selected (`0x10010805`), and whether an arm's channel meets exactly 1 in
  the arm's own channel update, which the arm sounds depend on (the turret
  update's step, `0x100289f0`, is read; the base component's is not).
