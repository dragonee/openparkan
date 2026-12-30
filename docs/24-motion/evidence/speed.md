# Evidence: speed, turning and load

What [speed.md](../speed.md) rests on, under the same headings. Addresses
with no module are `Control.dll`'s.

## How fast a machine goes

### Speed is a target approached at a fixed acceleration

Status: *read*.

Each state step (`0x10005370`, dt = the step's length, held to 0.01–5 s:
[Playing a state](states.md#playing-a-state)) the
velocity integrator (`0x100153c0`) moves each axis of the velocity toward
*command × live top speed* by at most *live acceleration × dt*, stops at the
target, and clamps the result to the live top speed (`0x10016810`). The
command is the body's `+0x08` triple, `IControl` `+0x1bc`, and `SetTangAccel`
(`0x100043d0`) writes it — from the input table
([From input to motion](#from-input-to-motion)) or the AI.
`0x10014610` does not write it: it clamps the velocity and turns it into the
world frame.

- **Triple 1 (+20) is the acceleration**, and the live copy is **twice** the
  authored value (`0x1000fe26`).
- **Triple 3 (+44) is the top speed** in m/s, y forward. The game's own stat
  panel shows `+48 × 3.6` as "Max speed" in km/h (`iron3d.dll:0x1006f3c7`).
- **Triple 4 (+56) is a turn rate**: multiplied by dt as the largest angular
  step (`0x100147dd`), and scaled by engines and load below.

### What sets the live limits

Status: *read*.

`0x1000fca0` recomputes the live block from the authored one. With

- **E** = Σ over the machine's engines of *value 0 × condition* (id 0x100,
  `0x1002c06d`), times *(left gear + right gear) ÷ 2*
- **r** = spare payload ÷ payload, 1 empty and 0 full
- **G** = the ground's speed factor

it writes

| Live | From authored |
|---|---|
| top speed | `top × G × E × (1 + r) ÷ 2`, **capped at the authored top on each axis** |
| turn | `turn × E × (1.5 r + 0.5)` — not capped |
| acceleration | `accel × 2` |

It runs at load, at reset, after any node takes damage (the flag at `+0x598`
set in `0x10010f30`, `0x1001102f`, acted on next tick by `0x10012a40`), and
when a node reaches or leaves its last damage stage
([below](#what-a-nodes-last-stage-takes-out-of-the-load)).

What follows from it:

- **Damage slows a machine**: an engine's condition and the running gear's
  life both enter E.
- **A power shortage does not.** E uses the condition bit (0x100), not the
  power level bit (0x200); nothing in `Control.dll` asks an engine for 0x200
  (a sweep of every value-id query, not a proof). A starved engine's draw is
  what gets cut, not the machine's speed.
- **No other module stops it either** — *read*, as a search.
  - A device's power level is its property 1 (`0x1002bbb1`).
  - Outside `Control.dll`, that property is asked for once in the whole
    install: `Behavior.dll:0x100182ba`. That is a docked unit's guns being
    refilled, on class 2 only. The positive control is `Control.dll`'s own
    ask, at `0x1002e6dd`.
  - What the AI does watch is the live top speed. A unit's behaviour copies
    it every takt
    ([How the AI asks for speed](driving.md#how-the-ai-asks-for-speed)).
  - While it is at least 0.5 and above triple 2's forward component, the takt
    sets flag `0x800` at `+0xa04` and runs the walker
    (`Behavior.dll:0x100051b0`).
  - Once it is not, the takt clears the flag and, if the flag was set, clears
    the walker's three target queues (`0x1000528f`, `0x1003dc90`): the AI
    stops driving it — and stops ordering it at all
    ([below](#flag-0x800-is-the-units-leave-to-be-ordered)).
  - Engines and running gear shot to nothing trip that. A flat battery does
    not, because it never lowers the top speed.
- **A robot has one engine, and its mark caps its speed.** The fitted engine replaces
  the chassis slot's drive of 1 ([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)),
  so E is its drive, 0.7 on a Mk1 to 1.0 on a Mk4, times its condition and the gear.
  An empty robot on flat ground reaches at most that fraction of the chassis's
  authored top speed, and turns that much slower — *derived*.
- **Load halves top speed at most**: a machine carrying its full payload runs
  at half speed on one healthy engine.
- **The body's damage is the engine's.** An engine's condition is the life
  left in its model node, over its maximum
  ([23-economy](../../23-economy/), "What a value id is"). **Every chassis's
  engine sits on node 0** (*measured*, 24 of 24 `bases.rlb` robot controllers),
  and a fitted engine keeps the slot's node
  ([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)).
  So a robot whose body is down to half its hit points has half its E: it
  runs at half speed and turns at half its rate. The hero too, whose built-in
  engine sits on its body node (*derived*).

### What shipped units get

Status: *measured*, then *derived*.

The table puts the tutorial missions' units through the formula: the fitted
engine's drive, the load of [below](#load), undamaged, on
ground factor 1. The top speed is forward, in m/s.

| unit | chassis | E | r | top speed, authored → live | yaw rate, authored → live |
|---|---|---:|---:|---|---|
| the hero, every mission | `r_h_02` | 1.0 | 0.9997 | 14.0 → 13.998 | 25.12 → 50.23 |
| Mission 01's `tut1_e1` | `r_t_01` | 0.7 | 0.188 | 26.39 → 10.97 | 3.5 → 1.92 |
| Mission 01's `helic` | `r_t_02` | 0.8 | 0.059 | 33.33 → 14.13 | 4.0 → 1.89 |
| Mission 01's `tut1_mf1` | `r_m_02` | 1.0 | 0.096 | 34.72 → 19.03 | 3.8 → 2.45 |
| Mission 03's enemy flyers `tut3_f1`, `f2`, `f3` | `r_l_02` | 0.8 | 0.003, 0.127, 0.047 | 44.44 → 17.84, 20.03, 18.62 | 6.5 → 2.63, 3.59, 2.97 |
| Mission 03's builder `tut3_b` | `r_l_03` | 1.0 | 0.367 | 33.33 → 22.79 | 6.0 → 6.30 |
| Mission 03's transport `tut3_t` | `r_l_03` | 1.0 | 0.439 | 33.33 → 23.98 | 6.0 → 6.95 |
| Mission 04's HQ `tut4_hq` | `r_b_03` | 1.0 | 0.114 | 26.39 → 14.70 | 2.28 → 1.53 |
| Mission 04's helicopter `tut4_f1` | `r_t_02` | 0.8 | 0.059 | 33.33 → 14.13 | 4.0 → 1.89 |

So most warbots run at under half their chassis's "Max speed". The 24 m/s of
Mission 03's transport is the one [23-economy](../../23-economy/) times its
round with. A driven hull follows its turret at 0.7 × the live yaw rate
([30-turrets](../../30-turrets/evidence.md#the-hull-follows-the-turret)).

## The chassis, in the game's own units

Status: *measured*.

The 22 chassis with a stat panel in `objects.dlb`, each joined to the
same-stem controller in `bases.rlb`. Max speed is `+48 × 3.6`, payload
`+124 ÷ 1000`, acceleration the live `2 × +24`.

| Chassis | Code | Max speed km/h | Accel m/s² | Payload t | Slope | States (factors) |
|---|---|---:|---:|---:|---|---|
| Tiny Spider Chs | T-12w | 95 | 32 | 3.25 | — | 27 (0, 1) |
| Tiny Helicopter Chs | T-2 | 120 | 40 | 2.775 | — | 1 (1) |
| Small Walking Chs | S-12w | 100 | 34 | 6 | 34° | 111 (0, 1, 1.5, 2) |
| Small Wheel Chs | S-31 | 120 | 50 | 6.5 | 34° | 1 (1) |
| Small Track Chs | S-42t | 105 | 40 | 7.5 | 34° | 1 (1) |
| Small Flying Chs | S-2f | 160 | 50 | 4.25 | — | 1 (1) |
| Small Flying Chs | S-4f | 135 | 80 | 5.5 | — | 1 (1) |
| Small Flying Chs | S-6f | 126 | 50 | 10 | — | 1 (1) |
| Small Flying Chs | S-7f | 108 | 60 | 1,000 | — | 1 (1) |
| Medium Walking Chs | M-12 | 90 | 30 | 28 | 34° | 53 (0, 1, 2) |
| Medium Wheel Chs | M-32 | 110 | 40 | 32 | 34° | 1 (1) |
| Medium Track Chs | M-42t | 95 | 30 | 36 | 34° | 1 (1) |
| Medium Flying Chs | M-2f | 125 | 50 | 24 | — | 1 (1) |
| Large Walking Chs | L-12w | 85 | 20 | 65 | — | 92 (0, 1) |
| Large Wheel Chs | L-32 | 95 | 40 | 70 | 34° | 1 (1) |
| Large Track Chs | L-42t | 90 | 26 | 80 | 34° | 1 (1) |
| Large Flying Chs | L-2f | 110 | 44 | 55 | — | 1 (1) |
| Large Flying Chs | L-7f | 108 | 44 | 1,000 | — | 4 (0, 1) |
| Large Flying Chs | L-8f | 72 | 12 | 1,000 | — | 1 (1) |
| Transformer Chs | L-22w | 90 | 12 | 500 | 34° | 131 (0, 1) |
| Small Tower | L-22w | 0.72 | 2 | 1,000 | 34° | 1 (0) |
| Hero chasis | HERO | 50.4 | 140 | 10,000 | 34° | 105 (0) |

Every max speed that moves is a whole number of km/h except the hero's —
20 of 21, against 8 that are whole in m/s — so the speeds were typed in km/h.

## What a machine carries

### Load

Status: *read*, and *measured*.

`0x1000fac0` weighs the machine:

- each node: `.ndp` float +8 × the volume of the node's level-0 geometry slot
  (the slot record's `+0x34`, its bounding box's volume; id 0x10, which
  `AniMesh.dll:0x100051f0` scales by all three of the object's scale factors)
  — a density, which the round body weights of the player chassis bear out
  ([28-chassis](../../28-chassis/evidence.md#what-a-chassis-weighs))
- when the unit has armour, armour's first value × the node's area (`+0x30`,
  `0x1000fbac`)
- each component: its **mass at record +0x1c**, in kg, added to its node
  (ids 0x100 and 0x200, `0x1002bb40`)
- **spare payload** = file +124 + the chassis's own body − the total, never
  below 0 (`0x1000fc51`)

**The chassis's own body is the root object's nodes** — *read*.

- **The range.** The sum asks the model, through `AniMesh.dll` interface slots
  14 and 15 with part id 0, for the first node carrying that id and how many
  do (`0x1000fafa`, `0x1000fb08`; `AniMesh.dll:0x10005780`, `0x100057c0`).
- **The node records.** A model node record (`0x130` bytes at model `+0x1a8`)
  begins with the id of the part that brought it (`AniMesh.dll:0x100123eb`).
- **Id 0 is the root.**
  - The agent enters its own object as part 0 when it is built
    (`AniMesh.dll:0x1000311f`), and merges that mesh with id 0
    (`0x10016a70`).
  - Every part attached after it takes the smallest id not yet used, so 1 or
    more (`0x10003775`). They are attached in the assembly's order
    ([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)).
  - On a robot the root is the chassis.
- **What comes back.** Only those nodes' density × volume returns to spare
  payload (`0x1000fb6f`). Armour's weight on them does not, since it is added
  after (`0x1000fbac`). So a chassis's body never eats into its payload, and
  its armour does.

The stat panel shows **file +124 × 0.001 as "Max payload" in t** and the total
mass × 0.001 as "Weight" (`iron3d.dll:0x1006f300`, IControl 136 and 124).

*Measured:* every internal part but armour carries a mass — 100 to 40,000 kg
over the 104 in `intsys.rlb`, against 0 on all 24 armour parts — and so does
every `o_cNN` ammunition clip, 6.25 to 6,000. The guns' own components and the
slots a chassis or a building declares for its parts carry none, bar one
detection-shield slot of 10. (A clip is not a gun:
[29-weapons](../../29-weapons/).) An internal engine's mass
rises with its value and draw:

| | df (0.7) | 01 (0.8) | 02 (0.9) | 03 (1.0) |
|---|---|---|---|---|
| `o_eng_l` | 450 kg, 0.75/s | 675, 1.2 | 900, 1.5 | 1,350, 1.85 |
| `o_eng_m` | 1,200, 2 | 1,800, 2.5 | 2,400, 3.1 | 3,000, 3.75 |
| `o_eng_b` | 1,600, 4.5 | 2,400, 6.8 | 3,700, 9 | 4,800, 11.2 |

and payload rises with chassis size without overlap: tiny 2.775–3.25 t, small
4.25–10 t, medium 24–36 t, large 55–500 t. Five carry 1,000 or 10,000 t, which
reads as no limit: the Small Tower, the L-7f, L-8f and S-7f flyers, and the
hero.

### What a node's last stage takes out of the load

Status: *read*, and *measured*.

**A node leaves with everything on it, its devices among them.** The weigh leaves
in each node's 44-byte life record, at `+0x20`, the node's density × volume
(`0x1000fb5a`), armour's weight over its area (`0x1000fbb4`), and the mass of every
device whose node it is (`0x1000fc31`, `0x1000fc39`). Those three are the field's only
writers. `Control.dll:0x10011920`, the routine a node's last stage goes through
([26-damage](../../26-damage/evidence/wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw)),
then takes it as one sum. With 0, as the node is hidden, and undoing each line with 1,
as it comes back:

| field | moves by |
|---|---|
| area `+0x530` | the node's area, query `0xf` (`0x10011a70`) |
| volume `+0x534` | the node's volume, query `0x10` (`0x10011a80`) |
| mass `+0x538` | all of `+0x20` (`0x10011a94`) |
| spare payload `+0x4d8` | all of `+0x20` back; on a node of part 0, the chassis's own, less its density × volume (`0x10011aa4`–`0x10011ace`) |

The live limits are then rerun (`0x10011adc`). `0x100118e2` is its one caller, and a
sweep of `Control.dll` for the four fields finds no other writer but the weigh and the
constructor; the two weighs, at load (`0x100079fb`, `0x10007d6d`), are the sweep's
control.

- **The spare comes out as the weigh would have it,** which is why a root node's body
  is held back: it never counted against the payload
  ([above](#load)).
- **With one exception.** The weigh holds the spare to 0 (`0x1000fc51`) and this does
  not, so a unit loaded past its payload has every kilo it loses to spend at once, from
  0, however far over it still is. *Measured*: 10 of the 382 assemblies.
- **Only a hidden node counts.** A node that never hides, status 2, keeps its weight at
  0 life. A part in the air, status `0x40`, keeps its until its flight ends and its
  stage runs, and whatever it carried with it, status `0x80`, likewise.
- **The device stays on the list.** Nothing here touches the device itself: its condition
  is its node's, which is 0, and its mass has gone. What the device list does with a
  device on a hidden node is its own business, and it is the same one it had at 0 life.
- **The figures go on to whoever asks**: the mass as property `0x7c` to the collision
  pass and the three of them as the sensor figures
  ([25-sensors](../../25-sensors/)).

**Where a device hangs** — *read*. An external part's device on its own node *n*
is rebased as the part's first merged node − 1 + *n* (`0x10009090`), and on its node
0, which is not merged, to the node the part attaches to (`0x10009081`). An internal
part's re-parse keeps the slot's node
([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)).

*Measured*, over the 382 assemblies with a root controller and a model: 6752 devices,
3175 with a mass, and **none names a node its model has not got**. 1843 of the 3175
sit on merged node 0, which dies with the unit; **1332 sit elsewhere, 1,337,275 of the
3,772,662 kg**, on a turret's body or the node a gun bolts to. One assembly in 373 with
any device mass, `m_crab`, carries all of it on node 0, and at the other end `23_m2` has
66% of it off.

## From input to motion

Status: *read*, and *measured*.

**Walking.** `W` sends `MCMD_WALK_F` 1 and `S` sends `MCMD_WALK_B` −1.

- Both set the command's y to ±1, so the hero walks at the full live top
  speed: 14 m/s, `r_h_02` triple 3 (*measured*).
- Release sends 0.
- `World3D.dll` tracks what is held in flags at the input context's
  `+0x20`/`+0x24` (W, S), and in global `0x10795244`, "walking".

**Strafing** is `A`/`D`, `MCMD_LEFT`/`RIGHT` (`0x10010350`, `0x10010457`). It
is not the command's x axis. Each strafe key keeps a held flag (globals
`0x1079523c` left, `0x10795240` right).

- **Going down** sets the command's y to ±1 by the sign of the y it finds, +1
  from standing, and hands `SetStrafeAngle` f × π/2 for left and −f × π/2 for
  right (`0x10020b60`, `0x10020b58`). f is 1 standing, and while walking ½
  with the sign of that y: +½ walking forward, **−½ backing up**, and 1 again
  within ±0.001 of 0 (`0x10020b5c`, `0x10020250`).
- **Coming up** sets the angle to the other strafe key's, worked out the same
  way, or to 0 when it is up too, and the command's y to 0 when neither strafe
  key is held and nothing walks.
- **So backing up mirrors the angle.** `S` then `A` turns the hull π/4 to the
  right and walks it backwards: back and to the left, 225° clockwise from the
  heading. `S` then `D` goes back and to the right, 135°. The player sees the
  same in the game (*seen*, `playthrough-feedback` on Mission 01).

**A walk key while strafing** (`0x100101b2`, `0x100102b9`). The handler first
keeps W's and S's flags. A walk key coming up while the other is still held
sets y to that key's ±1 and does nothing more (`0x10010215`, `0x10010250`).
Otherwise "walking" becomes |magnitude| ≥ 1e-4 (`0x10020b68`), and:

- with no strafe key held, y takes the row's value, as above;
- with one held and walking, y becomes the sign of the magnitude and the angle
  ±π/4 by it, negated for right: `A` and then `S` also turns the hull right;
- with one held and not walking, the walk key's release, the angle becomes
  ±π/2 by the sign of the y left standing, negated for right, and y is left
  alone, so the strafe keeps going: `W` coming up under `A` strafes left at
  full speed, and `S` coming up under `A` backs the hull, turned right, to the
  left.

Both handlers run a key's row once ([A row that stays
down](../../14-controls/evidence.md#a-row-that-stays-down)), so what is held is worked
out only as each key goes down or comes up.

**The hull turns and the turret turns back** (*read*):

- **The hull.** The attitude integrator adds the *change* in strafe angle to
  the step's turn after the turn-rate clamp (`0x10014cf0`: previous angle at
  body `+0x17c`, the change at `+0x188`), so the hull swings by the whole
  change in one step.
- **The turret.** The control takt (`0x100059a0`, at `0x10005ab8`) hands the
  turret z = (1 − s) × change − angle, s being the fraction of the step
  gone. That is −(previous + s × change). The turret keeps it ÷ its yaw span
  at `+0xe8` (`0x10028990`), negated on a hung mounting.
- **The yaw channel.** Its first entry adds that offset before it wraps and
  inverts (`0x10021bd0`; slot 12, `0x100294b0`, returns it).
- **What it does.** Pressing `A` walks forward on a hull turned π/2 while the turret
  counter-turns, easing across the step, and the sight stays ahead. Only the
  hull's yaw carries the strafe.

A strafe to the left is +z on the hull. A right-handed frame (left gear at
−x, [below](#running-gear-legs-wheels-and-tracks-by-side)) makes that a left turn, and so do the tables, whose
`OBJ_TURN_LEFT` key sends a +0.7 spin. The turret's frames make the matching
counter-turn a right one ([30-turrets](../../30-turrets/evidence.md#which-way-a-count-turns)).
That the two cancel on screen is *derived*.

**Turning is a pending turn.** The angle triple `+0x1e0` (body `+0x2c`) holds a
rotation not yet made. Each tick the attitude integrator:

- reads it as (v − 0.5) × 2π radians per axis (`0x1001480f`);
- turns the body by at most the live turn rate × dt, scaling all three axes by
  the same factor so the largest one fits;
- adds the step back into the triple and wraps it (`0x100149d2`), so the
  triple returns to 0.5 when the turn is done.

So the mouse queues a turn and the hull pays it out. On the hero:

- mouse X is 0.15 × 0.006 × 2π = **0.00565 rad (0.32°) a filtered count**;
- the turn rate is **25.12 rad/s** about z (`r_h_02` triple 4, *measured*);
- so the hull keeps up with any hand.

The two other axes have 1.57 rad/s. Triple 6 is (0, 0, 6.28) on the hero
(*measured*), but it is not what keeps the hero from pitching or rolling. It
limits the lean, and every hero state leans on no axis
([below](#the-hull-leans-and-rights-itself)).

**The keypad cruise** — *measured* rows, *read* effect:

- `*` sends `MCMD_FORWARD` 1 and `/` sends 0.
- `+` and `−` send ±1 with the table's ramp 0.05 over 1000. They reach the
  walking handler (`0x100101b2`), which sets the command's y to what the
  row's axis function returns (`0x10010a50`).
- **A pressed key's row with a ramp time stays active**, and every active row
  is run again on each input update (`World3D.dll:0x1000f477`). The key coming
  up clears it ([14-controls](../../14-controls/evidence.md#a-row-that-stays-down)).
  With a strafe key held the run sets y to the sign of the magnitude and the
  strafe angle to ±π/4, as a walk key does.
- **Each run moves y toward ±1** by 0.05 × min(1, held ms ÷ 1000), and never
  past it.
- **So the ramp is a step per update, not per second.** The step grows over
  the first second held and is 0.05 after that. A stopped cruise reaches full
  in 31 runs. Letting go leaves y where it got to.
- **The update runs once a game frame, uncapped** (*read*,
  [14-controls](../../14-controls/evidence.md#a-row-that-stays-down)). The mission
  loop calculates and renders once a pass with nothing but a `Sleep(0)` at its
  end; `stdCalculateGame` sends every object message 1 with the game clock,
  and the Wizard hands that on to the manual manager, whose slot 2 runs the
  update. So the 31 runs take 31 frames: about half a second at 60 a second
  and a second at 30, and **the keypad ramps faster the faster the game
  draws**. The manager passes the update over while the clock stands on the
  same whole millisecond (`World3D.dll:0x1000ec90`), which is the only cap on
  it.

## The hull leans and rights itself

Status: *read*, and *measured*.

Triples 5 (+68) and 6 (+80) do not limit the turn. They shape how the hull
sits: **triple 6 is the most it leans** on each axis, and **triple 5 is how
fast it rights itself**. Both take effect in the spin integrator
(`0x10014780`), once a state step. Axis x is pitch and y is roll, since y
points forward.

### How far it leans

It follows the state's `+0x08` word (`0x10014e46`).

- Byte 0 drives pitch, byte 1 roll and byte 2 yaw.
- In each byte the low seven bits pick a source (jump table `0x1001538c`), and
  bit `0x80` negates it:

  | selector | source, on that byte's axis of the machine |
  |---:|---|
  | 1, 2, 3 | this step's turn about x, y, z ÷ (authored turn rate × dt) |
  | 4, 5, 6 | velocity x, y, z ÷ the authored top speed on that axis |
  | 8, 9, 10 | this step's change of velocity on x, y, z (body `+0x170`, `0x10015906`) ÷ the authored acceleration |
  | 0, 7 | none: the lean on that axis is set to 0 |

- The target is that fraction × triple 6 on the axis (`0x10014f80`).
- The lean (`+0x254`) moves toward it by at most the live turn rate × dt, and
  is held within ± triple 6 (`0x100151ae`).
- It is turned into a rotation (body `+0x90`, the last step's kept at `+0x80`): the
  roll first, then the pitch, then the yaw (`0x10015351`, `0x1001535c`).
- **The body as it is posed takes it**, blended between the two by the step's phase
  (`0x10015a50`), and that is the matrix the control hands the game object
  (`0x100059a0`, `0x10005a85`). So all that asks the object where it stands has the lean too, the Wizard among them
  ([below](#the-lean-steers-a-driven-machine)).

*Measured*: 28 of the 1,690 states set the word, in 16 controllers.

| word | on | pitch | roll |
|---|---|---|---|
| `0x0386` | every state of the other eight flyers, and all 10 of the `a_a_l2` animal's | −(vertical speed ÷ top) | the turn about z: banks into a turn |
| `0x8389` | the six wheeled and tracked chassis | −(forward speed gained ÷ acceleration): squats as it pulls away | −(the turn about z): leans out of a turn |
| `0x8405` | the Tiny Helicopter T-2 | forward speed ÷ top: nose down | −(sideways speed ÷ top): banks the way it slides |

The three readings in that column are confirmed by the turn's sense, which is
*read* [below](#which-way-a-positive-angle-turns-the-hull): a
positive pitch tips the nose **down**, a positive roll the top to the **left**,
a positive yaw the nose to the **left**. A flyer's `0x03` roll is therefore a
left turn's positive yaw tipping the top left — into the turn — and a wheeled
chassis's negated `0x83` tips the top the other way, out of it.

Byte 2 is 0 on all 1,690, so nothing leans in yaw and triple 6's z of 6.28 is
never used. Every walker, the hero and four of the five animals carry 0
everywhere: they never lean, whatever their triple 6. The flyers' triple 6
allows 0.1 to 0.76 rad; the wheeled and tracked chassis 0.15 to 0.25 rad of
pitch and 0.02 to 0.1 of roll.

### How it rights itself

Righting follows the state's `+0x04` bits (`0x1000c3a2`, in the machine
tick).

- **Bit `0x400000`** skips the step.
- **Bits `0x40` and `0x80`** aim at the world's up, (0, 0, 1), turned into the
  hull's frame by its matrix (`+0x264`).
- **Bits `0x10` and `0x20`** aim instead at the vector at `+0x348`
  (`0x1000c439`). **That vector is the averaged ground normal** (*read*): the
  motion body sits at control
  `+0x1b4`, so control `+0x348` is body **`+0x194`**, and the lift writes it
  through the body's own `this` (`0x10015e55`, in `0x10015d60`, called with
  `lea ecx, [esi+0x1b4]` at `0x1001b440`). The body's `+0x194` has exactly two
  writers — the body constructor (`0x1001432c`) and that lift — and two
  readers, the mode-2 slope brake (`0x100156c6`) and this righting. The same
  arithmetic already underlies two rows of
  [The pieces](states.md#the-pieces): `+0x21c` is body `+0x68` and `+0x254` is
  body `+0xa0`.
  - So a machine with bits `0x30` **stands its hull along the ground it last
    landed on**: the face under the body sphere and each flag-1 contact's,
    averaged over their count plus one, refreshed every frame the lift is
    taken ([Holding the body](ground.md#holding-the-body-on-the-ground)).
    With nothing under it the average is the default (0, 0, 1), so the hull
    stands upright.
- Pitch is taken from the target when bit `0x10` or `0x40` is set, and roll
  when `0x20` or `0x80` is; an axis not taken is left at 0 (`0x1000c4af`).
- The angles land in `+0x21c`. Each step the hull turns by triple 5 × those
  angles, on top of its spin (`0x10014b0b`).
- The same bits zero the spin about x and y (`0x10014af9`).

So triple 5 is the share of the hull's tilt taken back each step: 1 rights it
at once, 0.15 slowly, 0.01 (the L-8f) barely.

*Measured*, across the same 1,690 states:

- **808 aim at up** (`0xC0`): every flyer, the hero and its two targets, the
  small and medium walkers, the Transformer's other 130 states, the Small Tower, 14 of the Tiny
  Spider's 27 states and one of the Large Walking Chs's 92, three of the five
  animals, and 44 trees.
- **390 aim at `+0x348`** (`0x30`): the six wheeled and tracked chassis, the
  other 91 Large Walking and 13 Tiny Spider states, one of the Transformer's 131, the other two
  animals, 15 stones, 21 trees and one `system.rlb` controller.
- **421 skip it** (`0x400000`): the 420 building states and one in
  `system.rlb`. The 70 rounds set none of these bits, and the flying camera
  sets `0x40` alone.

So the six wheeled and tracked chassis follow the slope in their every state, and so do two of
the animals, the Large Walking Chs in all its states but one and the Tiny Spider in half of its own;
the flyers, the hero, the other walkers, the Small Tower and three animals stand upright, but for the
Transformer in one state (*read*, `+0x348` being the averaged ground normal).

**What the slope does to a building's ramp** (*measured*, on the engine).
- A wheeled bot holding its hull level on the way down a building's ramp dips
  its front wheels under the floor over the ramp. The contacts' up pass takes
  that floor within r₂, and the lift puts the machine on it.
- `22swel1` held 45.8 m short on top of C02 M03's Small Bunker's ramp.
  `24swele1` circled the entrance of C02 M04's plateau Light Tower for good.
- Nose down along the ramp, they take the bunker in 17 s and 33 s, and the
  tower in 41 s.
- Over the 12 bots standing tilted at three mission starts, the tilt as
  computed leaves the smallest spread in their running gear's height over the
  ground in 11. The negated tilt leaves the largest. The one exception is a
  tracked bot in motion, whose tilt lags the ground.

### Which way a positive angle turns the hull

Status: *read*.

The step's turn triple
— spin × dt plus triple 5 × the settle angles, added (`0x10014b83`) — is built
into three axis-angle quaternions about y, x and z (`0x100141c0`, axes pushed
at `0x10014d80`, `0x10014da1`, `0x10014dc0`), each q = (cos a/2, sin a/2 ×
axis) from `ngiGetSinCos`. `g_FastProc` slot `+0x3c` turns that into a matrix
(`Ngi32.dll:0x10014450`) and it is applied row by row (slot `+0x1c`,
`0x1001f790`). Reading the matrix out, it is **S · R · S with S = diag(1, 1,
−1)**: `M01 = 2xy − 2wz` and `M10 = 2xy + 2wz` as a right-handed R has them,
but `M02`, `M12`, `M20` and `M21` all carry the opposite sign
(`0x100144e9`, `0x1001450c`, `0x10014517`, `0x10014522`). So

| a positive angle | about | turns |
|---|---|---|
| pitch | x | the **nose down** |
| roll | y | the **top to the left** |
| yaw | z | the **nose to the left** |

The righting is what fixes it and is the check on it: the settle angles are
asin of the target in the hull's frame — pitch from its y, roll from its x
negated (`0x1000c4b4`, `0x1000c562`) — and they are **added** to the spin, so
they can only right the hull if a positive pitch tips the nose down. Two other
readings agree without being used to get there: a positive yaw turning left
matches the camera's ([30-turrets](../../30-turrets/evidence.md#which-way-a-count-turns)),
and the running gear's `(right − left)` added to the yaw turns a machine toward
its own damaged side ([below](#running-gear-legs-wheels-and-tracks-by-side)).

### The lean steers a driven machine

Status: *read*, *measured*, and *seen*.

**The Wizard writes a machine's velocity in a frame that has the lean, and the step turns it back
by one that has not** (*read* 2026-12-27).

- **In.** The Wizard's takt takes the object's matrix, as it was last posed, into its `+0x1b0`
  (`Wizard.dll:0x10001dc0`). It has the machine's place from it and its way ahead (`0x10002cd6`), and
  turns the velocity it wants into that frame (`0x10003750`).
- **Out.** The step turns the velocity it was handed into the world by body `+0xf0`, the hull's own
  attitude (`Control.dll:0x10014726`).
- **So a leaning machine does not go the way it is asked.** It goes that way turned back by its
  lean. A flyer in a climb has its nose up, and some of the climb asked of it comes out as speed ahead; in
  a dive, nose down, some of the dive does. At a pitch *p* and a climb *w* that is *w* sin *p*: 3.5
  m/s of the 14.3 the monster of C04 M02 climbs at, at its 0.25 rad, and up to 7 of the 28 it is asked for before
  the step holds it.
- **The step's own speed**, which cuts its length, is taken in the leaned frame too
  (`0x1000541e`–`0x1000545b`).
- **A wheeled or tracked chassis the AI drives does not squat.** Its pitch goes by the velocity the
  integrator gained, and a written velocity skips the integrator (`0x100153f4`), so that is 0. It
  still leans out of its turns.
- **A player's flyer is steered by none of this**: his command moves the velocity in the
  hull's own frame ([A flyer's height](ground.md#a-flyers-height)). He sees it lean.

**The recording's monster has it** (*measured* on openparkan's engine, against the recording). The lean
alone takes the monster's first raid from 81.4 s to 87.2 on average, where the recording's takes 89.4,
and with it the bunker falls at 154.8 s at the median, and not 147.0, against 155.8
([A driven machine's step](driving.md#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep)).

**And a flyer is seen to bank** (*seen*: Part 3, UfyUzq8k2kY, 17:34.35 to 17:35.6, *Ballen's Crossing*'s
L-2f under the player's hand). The panel's picture of the machine rolls top to the left as he turns it left,
from level to 22° in half a second, 23° at the most, and comes back at 45° a second. The engine's, turned
as sharply, goes to 22° and comes back at 47.5, which is its live turn rate about y, 0.83 rad/s
(`ballens_crossings_l_2f_banks_into_a_turn_as_the_recordings_does`).

**The engine** leans every machine as read, and everything that hangs on one with
it: turret, sight, cockpit, muzzles and collision sphere.

## Running gear: legs, wheels and tracks by side

Status: *read*, and *measured*.

`.ndp` flag **0x20 is the left running gear and 0x40 the right**.
`0x10012a40` averages the life fraction of each side's nodes into `+0x354` and
`+0x358`; a machine with no such nodes keeps the constructor's 1.0 on both.

The spin integrator also takes the **difference**: yaw rate gains
`(right − left)` times either the forward speed ÷ the authored top forward
speed or the body's forward command, chosen by a flag at body `+0x1a8`
(`0x1001478e`, `0x10014b3e`), so a machine with one side shot up veers.

*Measured:* 15 `.ndp` tables carry the flags, 28 nodes a side — twelve
chassis and three animals. All 28 flagged 0x20 rest at
x < 0 and all 28 flagged 0x40 at x > 0, where the models' other off-centre
nodes split 74 and 75. The names agree where they have a side letter:
`LFdd`/`RFdd`, `WFLa`/`WFRa`, `TFL`/`TFR`. The twelve chassis are every
walking, wheeled and tracked chassis in the table of
[The chassis](#the-chassis-in-the-games-own-units), the Transformer,
the Tiny Spider and one flyer, the S-2f, whose pair is `LWB`/`RWB`; the hero
and the other flyers carry none.

## What a full-speed minute costs

Status: *measured*, then *derived*.

Every chassis controller declares an engine slot of power 20 and a battery slot of
10,000 at 250 a second (*measured*), but a robot runs on the parts fitted into them
([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)).
At top speed in a factor-1 state the fitted engine draws its own power figure — 0.75 on
a small Mk1 to 11.2 on a large Mk4 — so a minute at full speed costs 45 of a small Mk1
battery's 3,000 (1.5%) or 672 of a large Mk4's 31,000 (2.2%) — *derived*. Half speed is
half that and a factor-2 state doubles it. The hero's built-in engine asks 0.1 and its
factor is always 0: it walks for free.

Six chassis carry a **second store** with no slot (*measured*): the Transformer, the
L-7f, L-8f, S-6f and S-7f hold a further 1,000,000 at 1,000 a second, and the Small
Tower a generator; those stay beside the fitted battery.

## When a unit can no longer be ordered

### Flag `0x800` is the unit's leave to be ordered

Status: *read*, and *measured*.

Three routines in the whole install touch bit `0x800` of the behaviour's flag
word `+0xa04` — the takt that keeps it, and two that read it — and the
enumeration is the answer.
**Every access to `+0xa04` anywhere in the fifteen modules is in
`Behavior.dll`** — 51 of them, all at that one displacement; the only other
hit in the install is a `lea` of a log buffer in `Effect.dll`. Bit `0x800` is
at **five** of the 51:

| where | what |
|---|---|
| `0x100051e9` (`or ch, 8`), `MBehaviour` vtable slot 56, the unit takt `0x10005110` | **sets** it while the copied live forward top speed `+0x614` is at least 0.5 (`0x100595c0`) and above triple 2's forward `+0x600` |
| `0x10005295` (`test ah, 8`), `0x100052b0` (`and ah, 0xf7`), the same takt | **clears** it once that fails, and, only if it had been set, empties the walker's three queues (`0x1000528f`, `0x1003dc90`) |
| `0x10004b25` (`test ah, 8`), **`MBehaviour::AddOrder`**, vtable slot 3 (`0x10004a90`, vtable `0x10059250` installed at `0x10003bdd`) | without it the order is **refused**: `AddOrder` returns 0 and never reaches `MBehaviour::MakeNewOrder` (slot 28, `0x10004280`, which names itself in its own log) |
| `0x10034579` (`test ch, 8`), the self-given task factory `0x10034510` | without it **no task is built**: the six-way switch on the reason is never reached, so no `M_Task_Attack` and no `M_Task_Reload` ([31-packages](../../31-packages/evidence/reactions.md#between-orders)) |

One more write reaches the bit without naming it: the constructor (`0x10003600`) ORs `0xff8` into
the word (`0x10003c95`, stored at `0x10003ca1`), so every behaviour starts with its leave, and a
unit made by a load takes its saved orders back at its first takt, before its unit takt can take
the leave away (*read* 2026-12-20,
[15-behaviour](../../15-behaviour/evidence/functions.md#what-else-a-superai-built-anew-starts-from)).

**Both readers let a building through.** Each falls back on the object's Type,
`MBehaviour` `+0xafc` through slot 14 (`0x10008c50`): a Type carrying
`0x80000000`, `CLASS_BUILDING`, passes with the flag clear (`0x10004b37`,
`0x1003458b`). The task factory tests the live top speed against 0.5 itself
first (`0x10034539`), with the same escape.

So the flag is **the unit's leave to be ordered at all.** A unit that has lost it refuses every order `ai.dll`'s
script function 15 gives it — which the scripts read as *refused* and mark the
problem solved ([23-economy](../../23-economy/)) — and never engages,
retaliates, answers a call for help or goes to refit.

**The control** is the same sweep at the word's other bits, which finds their
readers: `0x1` and `0x2`, the initialisation flags whose tests log
*"GMSG_INTERNAL_INIT … twise"* and *"Invalid initialization messages"*
(7 and 12 tests, set at `0x10005e51` and `0x10005fcb`); `0x4` (11 tests);
`0x10` (3 tests and 2 sign-extracts, `shl 0x1b; sar 0x1f`); `0x20`; `0x40`;
and `0x1000` (2 tests, set at `0x10004d79` and `0x10008cce`). No module
outside `Behavior.dll` reaches the word, through the plain displacement or
through the second interface's (`+0xc`, so `+0x9f8`, which is a float field of
the object's own).

*Measured*, over the 531 controllers: the live forward top is the authored
top × G × E × (1 + r) ÷ 2 **capped at the authored top**, so a controller
whose authored forward top is at or below max(0.5, triple 2's forward) can
never carry the flag. **94 of the 531 can; 437 cannot** — and of those 437,
30 are `fortif.rlb` buildings, which the Type escape covers, and the rest are
guns, internal parts and scenery with no behaviour of their own. Of the 24
`bases.rlb` chassis, **21 can and three cannot**: `r_h_01` and `r_h_03`, the
two shooting-range targets, and `r_b_06`, the Small Tower, all three authored
at a forward top of 0.2 against a floor of 0.1.

- **Those three are fielded.** 18 of the shipped assemblies sit on them, and
  the missions place **33**: `l_targ` ×3 and `m_targ` ×2 on *Line of Fire*,
  and 28 Small Towers across C01 M03, C02 M02, C03 M01/M03/M04, C04 M02 and
  `Multi.05`. Their Type is `0x01008000`, a warrior, not a building, so the
  escape does not apply: **a Small Tower can never be given an order and never
  takes a task of its own.** What it does to a passing hero comes from its
  fire control, which needs no task: each gun fires at the nearest hostile contact within 500 once
  its own score passes 0.45, and never freely
  ([29-weapons](../../29-weapons/evidence/ai-fire.md#how-far-a-gun-tower-fires)).
- **For everything that moves the flag is on.** A chassis loses it only once
  E × G × (1 + r) ÷ 2 falls to between 0.0113 (`r_l_02`) and 0.0429
  (`r_h_02`, the hero) — under 5% of its authored top speed, which takes both
  sides of the running gear or the engine gone. So on a healthy machine the
  flag changes nothing a player would see; on a wreck it is what stops the AI
  giving it anything more to do.
