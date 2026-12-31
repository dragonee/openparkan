# Evidence: how the AI drives a machine

What [driving.md](../driving.md) rests on, under the same headings. An address with no
module belongs to the module named last before it.

## How fast the AI asks to go

### How the AI asks for speed

Status: *read*.

`MBehaviour`'s orders take a fraction of the unit's speed (`Behavior.dll`
`+0x5fc`): a go order at `Go_SpeedPercent` (`0x1002b59b`). The compiled
defaults (`0x10016250`) are 1 for going, building, transport and patrolling a
unit; 0.8 for patrolling a place and for pathfinding near a building; 80 for
patrolling a building (sic); `Attack_MinAttackSpeedPercent` 0.7 with `Del`
0.3, `MinNearing` 0.8 with `Del` 0.2; `Movement_InsideBuilding_Speed` 3;
`Movement_SpeedPercent` and `Movement_MinSpeedPercent` 1;
`Movement_MaxSpeed` 600. The mission property `MaxSpeedPercent` reads back
`Movement_SpeedPercent` and its setter does nothing (`0x1000b621`). `ai.dll`
asks for the live top speed (IControl 145) and compares it with 1
(`0x100091b0`).

**`+0x5fc` is the live block's forward top speed.**

- **When it is taken.** Every unit takt starts by copying six live figures
  (`Behavior.dll:0x10005133` into `0x1001bbe0`). The source is the answer to
  IControl slot 13 with id `0x12`, which is the live parameter block at
  control `+0x470` (`Control.dll:0x1000dd6f`).
- **What is copied**, twice over (once at `+0x5fc`, again at `+0x614`):

  | behaviour | live block | what |
  |---|---|---|
  | `+0x5fc` | `+0x1c` (file +48) | top speed, forward |
  | `+0x600` | `+0x10` (file +36) | triple 2, forward |
  | `+0x604`, `+0x608` | `+0x18`, `+0x20` | top speed, x and z |
  | `+0x60c` | `+0x2c` (file +64) | turn rate about z |
  | `+0x610` | `+0x04` | acceleration, forward (twice the file's) |

- **So the base is the limited speed.** It is the authored top × G × E ×
  (1 + r) ÷ 2, not the authored top.

**`Speed_MaximumFactor` caps what the AI asks the walker for.**

- **Where.** An order hands its speed to `MWalker::SetTarget`
  (`Behavior.dll:0x1003bad0`, called from 15 places). It holds the speed in
  turn (the cap is at `0x1003be4f`):
  1. to at most the live forward top × `Movement_SpeedPercent` ×
     `Speed_MaximumFactor`;
  2. to at most `Movement_MaxSpeed`, 600;
  3. to at least triple 2's forward component × `Movement_MinSpeedPercent`
     (`0x1003bed0`);
  4. to at least 2 m/s (`0x1003bf05`).
- **Where the factor lives.** It is the first float of the difficulty block
  at the behaviour's `+0x8d4` ([26-damage](../../26-damage/evidence/life.md#the-difficulty-block-every-behaviour-holds)).
- **What it is: 1, for every unit** (*read*, as a search with a control). The
  block's constructor sets it to 1 (`Behavior.dll:0x10019b90`), and the one
  thing that would replace it, the profile loader's kind 5, is handed a
  `diff_*` name by nothing in the install. `diff_slow.var`'s 0.7 is never
  loaded, so no AI unit is driven at less than what its engines and load allow.
- **Triple 2's forward component is the walker's floor.** It is 0.6 on the
  walkers, the Transformer and the hero, 0.49 on the Tiny Spider, 0.1 on the
  Small Tower and the two targets, and 0 on every wheeled, tracked and flying
  chassis. That is under the 2 m/s floor either way — *measured*.

## From a route to timed points

### How the AI drives a machine

Status: *read*, and *measured*.

The AI presses no keys. A task gives `MWalker` (`MBehaviour` `+0xb8`) a place
and a speed. The walker plans and cuts the plan into timed **movement points**.
It hands them to the unit's interface `0x201`: the `Wizard.dll` object that
also decides who drives ([29-weapons](../../29-weapons/)). The Wizard follows
the points and writes the machine's velocity and spin.

**The walker** (`Behavior.dll`):

- **The global path** is `0x10036730`, which `MWalker::SetTarget` calls at
  `0x1003bfda` and `AppendTarget` at `0x1003c3b3`. It searches the walker's
  `MWorldGraph` (`+0x128`) and puts a waypoint into the global queue `+0xe8`
  for each step ([The global path](routes.md#the-global-path)). The
  local queue `+0xfc` and the trajectory `+0x110` (records of `0x48` bytes)
  are built from it.
- **`0x1003fbf0` is not the global path**: nothing calls it, and no pointer to it
  lies anywhere in `Behavior.dll`; it is dead code. The interface `0x303` slot
  14 it asks for is `MHallWay`'s `0x1000a930`, which always answers 0; the
  system areal map's query (`ArealMap.dll:0x10020c60`) answers only 0, `0x302`
  and `0x305`.
- **Each takt** (`Behavior.dll:0x1003d280`) looks up the unit's areal ("is out of
  ArealMap" when there is none). It grows the trajectory to at least
  `PathFind_MinPointInTrajectory`, 3 points, in at most six tries.
- **The hand-over** (`0x1003d960`) sends the Wizard every record past the
  Wizard's own count, through slot 17. It panics past 300. A point holds a
  position, a velocity, a heading, a time in ms and flags, the record's `+0`,
  `+0xc`, `+0x18`, `+0x24` and byte `+0x44`, which gives flag bit 0. **`0x3030`
  is added unless the chassis profile has `CanFly` and not `WalkChassis`**
  (`0x1003daab`). The heading is not a unit vector: the trajectory writes the
  point's velocity there, the leg's direction × the walk's speed, or the
  direction alone for a walk of no speed (`0x1003a7f9`–`0x1003a848`).
- **A stop** (`0x1003d7f0`) goes through slot 19. It is the **machine's own**
  position plus 0.5 × its velocity, at velocity 0, 1000 ms later, with flags
  `0x3031` or 1. From v to 0 over a
  second covering 0.5 v is an even deceleration, so the easing is in the points —
  *derived*. It is sent when a walk has been emptied (`+0xb4`) and at each takt
  that finds nothing left to follow.
- **What its points are and when they are due** is read too
  ([A leg's points](#a-legs-points-and-their-times),
  [A leg inside a building](#a-leg-inside-a-building-and-its-doors)).
- **A clear** (`0x1003c540`) empties the three queues and sets `+0xb4`.

**The point flags** apply to the velocity in the machine's frame, one nibble
per axis: x at bit 4, y at bit 8, z at bit 12 (`Wizard.dll:0x10003750`).

| nibble | the axis |
|---:|---|
| 1 | never negative |
| 2 | never positive |
| 3 | 0 |
| 5, 6 | + or − the live top speed on that axis |

So `0x3030` leaves only forward and back: a walker, wheel or track neither
side-slips nor climbs by its points. `0x3331` zeroes all three axes.

**The Wizard's takt** (`Wizard.dll:0x10001d50`), which the machine's own tick runs
once before every state step, at the step's time ([A driven machine's step](#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep)):

1. **Inputs.** dt is IControl property 101 (ms) × 0.001 (`0x10001d8c`–`0x10001da0`).
   The live parameter block comes from property `0x12`, and the matrix from
   `IGameObject` slot 8: the hull as it was last posed, its lean with it
   ([The lean steers](speed.md#the-lean-steers-a-driven-machine)), at the end of the
   last frame or the start of the last step (`Control.dll:0x10005a85`). **Property 101 is not the frame** (*read* 2026-12-18): the
   control's getter answers it with a pointer to its own `+0xf0` (`Control.dll:0x1000e1d4`,
   the jump table's entry `0x13` at `0x1000e5a0`, reached through the machine's getter,
   whose own table sends `0x65` on to it), and `+0xf0` is **the length of the state step
   the machine last began**, in ms: the step stores it as it moves the clock on, a fixed
   step at `0x100053d1` and every other at `0x100058ae`, just before it turns the hull
   (`0x100058c0`), and the getter's `+0x65c` (property `0xb3`) and `+0x1c8` (`0x23`) are
   the same object's. The constructor makes it 1 (`0x10006d02`). So every dt below is a
   state step: 250 ms on Mission 03's transport at rest, its one state's `+0x20`, and 5 m
   over its speed once that is shorter (`0x1000550e`).
2. **Who drives.** It follows only while `+0x1f7` is set. That is off when
   the unit's own group word `+0x200` gives it to the player: mode 1 with
   word 0, or word 3 (`Wizard.dll:0x10003c25`). With mode 1 and word 0 the refresh also
   empties the Wizard's points (`0x10003c12`).
3. **A new segment** (`0x10002c80`) starts when the last one is due. It drops
   the points whose time has passed. It fits a cubic from the machine's
   position and the last velocity to the next point's position and velocity,
   over the time between (the 3 and 2 at `0x100030cc`, `0x1000310d`). With no
   point left it heads for the stop point if there is one. Otherwise it holds:
   velocity 0 and flags `0x3331`, 1000 ms at a time (`0x10002f2d`).
4. **Sampling** (`0x100031a0`) takes the curve's velocity at t + dt/2 and a
   heading at t + dt ([The heading curve](#the-heading-curve)).
5. **The writes** (`0x10003750`), only while `+0x1f8` is set (1 from the
   constructor; `0x10002b00` sets it):
   - **velocity**: the sampled velocity in the machine's frame, through the
     flags, into IControl slot 5, `SetTangSpeed` (`+0x1c8`,
     `Control.dll:0x100044a0`);
   - **spin**: (0, 0, s) into slot 4 (`+0x1d4`, `0x10004440`). s is the
     signed yaw angle from the machine's forward axis to the heading, ÷ (dt ×
     the live yaw turn rate), held to ±1 (`Wizard.dll:0x100034c0`). Both vectors are taken
     across the ground, their z zeroed (`0x10003536`–`0x10003560`); the angle is
     the arc-cosine of their normalised product held to ±1 (`0x1000360f`–`0x10003651`),
     its sign that of their cross product's z (`0x1000365a`–`0x100036f2`); two equal
     vectors, or either shorter than 10⁻⁹, give 0, and a live rate under 0.001 the
     sign alone (`0x10003702`).

   It never writes the command `+0x1bc`, the pending turn `+0x1e0` or the
   strafe angle.

   **The hull does not turn past the heading** (*read* 2026-12-18). The state step
   turns it by (s + the gear's veer) × the live rate × **its own** dt
   (`Control.dll:0x10014b56`, the dt the step was handed at `0x100058c0`), and its clamp to the
   live rate × dt is passed over while a written velocity stands, body `+0x1a8`
   (`0x10014c0f`), as it is for a driven machine. With s's dt the step last begun, a step as
   long as the last turns the hull by the angle exactly, or by the rate × the step
   where the angle is more. It turns past only by the angle × (this step ÷ the last −
   1), where a step outlasts the one before: a jittered state's, up to 12.5% either
   way (30 states), or a stride step slowing down; and where two steps run between
   two takts, each turning by the same s. That is *derived*; no recording shows a hull
   close enough to tell. Taken as the frame's, the same s would turn a 250 ms step
   fifteen times the angle at 60 frames a second: openparkan's engine, so driven, swings
   a flyer leaving a pod a full ±1 each way about its heading (*measured* on it).
   **What `+0x1d4` holds is that fraction, never a rate.** Slot 4 is its one writer
   (`0x10004479`–`0x1000448b`, a sweep of the three words), with the turret-led
   spin's ±0.7 through the body (`0x10014aef`) and the state bits that zero x and y
   (`0x10014aff`, `0x10014b08`); and the planner tests the spin box against it as it
   stands (`0x100051e9`, `0x10001085`–`0x100010e9`). So the boxes' ±0.1 to ±2.28 are
   met by a fraction of the live rate, which is at most 1: a turning state of `r_l_01`
   (0.1 to 2.28) applies from a tenth of the rate up, and a standing one (±0.1) to a
   tenth of it.

   **The engine** hands its Wizard the length of the step its machine last
   began for dt, writes the spin as read and turns the hull by it × the live rate × each
   step. For a machine the Wizard drives, its planner, a device's selector and an effect's
   time all read the fraction, with the takt run before each step
   ([A driven machine's step](#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep)),
   and C02 M03's capturer takes the neutral mine's pod so
   (`a_capture_walks_round_c02_m03s_mine_to_the_door_it_can_reach_rather_than_at_its_wall`).
   For a commanded machine all three read the step's turn ÷ its length, a rate, which a unit
   turning at a live rate over 2.28 takes past every box (a stand-in). *Measured*: 338 of the 1,689 states that parse switch a spin box
   on, in 10 controllers, and none of the hero's 105 does.
6. **What the machine does with it** (*read* 2026-12-13). The planner tests it as it is
   written, before anything holds it. While a written velocity
   stands, body `+0x1a8`, the state step **skips the velocity integrator whole**
   (`Control.dll:0x100153ec`–`0x100153f4`, on to `0x1001566b`): there is no pull
   toward the command and no acceleration limit. The clamp to the live top speed,
   each axis by itself, still applies (where the velocity is turned into the world,
   `0x10014624`–`0x100146e8`, and `0x100158d0`–`0x100158f2`). It is passed over
   only with the machine's `+0x618` set as well, an object simulated elsewhere
   ([13-control](../../13-control/README.md#what-isnt-known)). So a point handed over too late
   to be reached makes the machine go flat out and fall short, and cannot throw it.
7. **Points given while it holds wait for the hold.** A hold lasts 1000 ms, points
   appended do not cut it short (slot 17, `Wizard.dll:0x10001e10`), and only a clear
   does (slot 18, `0x10001e70`). A segment starts from the velocity of the point the
   last one ran to (`+0xf4`), not the machine's.

**Flying** — *measured*, then *derived*. `CanFly` without `WalkChassis` is on
`chas_fly.var` alone, of the six chassis profiles. So only a flyer's points
keep x and z, and only a flyer strafes and climbs along its path. Mission 01's
two neutral warriors both fly:

| unit | chassis | top speed x, y, z (m/s) | yaw rate |
|---|---|---|---:|
| `helic.dat` | `r_t_02` Tiny Helicopter, `chas_fly` | 20, 33.3, 35 | 4.0 |
| `tut1_mf1.dat` | `r_m_02` Medium Flying, `chas_fly` | 4, 34.7, 20 | 3.8 |
| `tut1_e1.dat` | `r_t_01` Tiny Spider, `chas_wlk` | 10, 26.4, 1 | 3.5 |

All three controllers are mode 0, with no gravity term
([Gravity](ground.md#gravity)). Moving a flyer to a point needs
nothing more than a walker does: timed points with flags 0 or 1, the cubic's
velocity in the machine's frame each tick, and the yaw spin. The height its
points are given is the walker's own
([A flyer's walk points](#a-flyers-walk-points)).
`Movement_FlyHeight` is 40 and `FlyNearLandHeight` 15, and they reach no point:
the profile binds them at `+0xa8` and `+0xac`, and their one reader,
`Behavior.dll:0x100153a0`, which sets a point's z to the ground under it plus one
of the two, is never called — no call or jump reaches it, its address stands in
no shipped DLL as a pointer, and it is not exported, where the same scan finds
all 7 calls of the ground routine `0x100146b0` it calls
([36-factory](../../36-factory/README.md#what-isnt-known)).

### A leg's points and their times

Status: *read*.

The local path hands the trajectory one place after another, and each becomes a leg
(`Behavior.dll:0x1003a480`, called from the takt at `0x1003d6b7`; all *read*
2026-12-13). A leg starts at the last record of the trajectory, or with none at the
machine's own position, velocity and forward axis. Below, v₀ is the speed it starts
with, v the walk's, d the leg's length in three dimensions, A the angle across the
ground it has to turn through, and the rate the live yaw rate (`+0x624`).

- **How many.** A leg is cut into ⌊d⌋ ÷ 20 points with `CanFly` and ⌊d⌋ ÷ 7777 without
  (`0x1003a5f1`–`0x1003a625`, d across the ground), and into one where that comes to less than
  two. So **a walker's leg is one point** on any shipped map, and a single cubic: out of a
  corner it swings wide of the straight line, the more the longer the leg.
- **Where it ends.** The speed at its last point is v, or 0 at a place marked to rest
  (place word `+0x18`, `0x1003a4e9`), and 0 at the end of the walk: the global queue
  empty and one place left locally, unless the unit is an animal
  (`0x1003d675`–`0x1003d69c`).
- **The times.**

  | point | seconds after the one before |
  |---|---|
  | a turn on the spot, only for a cut leg begun below 1 m/s | 2A ÷ rate, at least 0.2 |
  | the first of several | 2d ÷ max(2, v₀ + v) + A ÷ rate, at least 0.2 |
  | one between | 2d ÷ max(2, 2v) |
  | the last, and a walker's one | 2d ÷ max(2, end + v), with no term for the turn |

- **Coming to rest.** Where the end speed is under 0.1 two more copies of the last
  point follow, 500 and 200 ms on (`0x1003b1a2`–`0x1003b1f9`), so a machine at rest
  stays 0.7 s longer before its walker is done.

**The takt runs on two timers** (*read*): the unit's, `+0x938`, and one of the
walker's own, `+0x948`, each 448 ms and up to 448 more, drawn again as it fires
(`0x10005110`, `0x100052c5`). `SetTarget` zeroes the first, so a walk just given is
planned and cut in the next frame. Points are dropped, and a task told its walker is
idle, only when one of them fires, which is why a unit that has arrived stands a
moment before its task moves on.

**What a takt's six tries buy** (*read* 2026-12-23). While the trajectory holds fewer than 3 points
the takt tries again, six times at most (`0x1003d534`–`0x1003d53a`), and a try does one of two
things: with a place in the local queue it cuts that one into a leg (`0x1003d6b7`); with none
it runs the generator (`0x10038e00`, called at `0x1003d719`), which moves the global queue's
head, and what the local path puts before it, into the local queue. So a place on open ground
costs two tries, and three places are all a takt has tries for. A head dropped for lying within
3 m of the last place queued costs one and gives no point: the generator answers 1 for it all
the same (`0x1003a453`). It answers 1 as well while it waits for a vertex a clan mate has booked, at both
places that ask (`0x10038eaf`, `0x1003a41f`), so a takt that waits spends all its tries on asking; and 0
only with nothing left in the global queue (`0x10038e31`, `0x1003a412`). If
the place dropped was one to rest at, its mark goes to the last local place, where there is one
(`0x1003a207`–`0x1003a227`). A try with nothing left to give ends the takt's tries (`0x1003d722`,
`0x1003d52c`). The engine ends them on a wait too, which comes to the same, since nothing a takt does
between two tries frees a vertex. Otherwise it does as read
(`a_takt_grows_the_trajectory_in_six_tries_two_a_place_and_one_for_a_place_passed_over`).

**Nothing stops on C02 M03's west bridge** (*measured* on openparkan's engine,
2026-12-15). Played headless for
30 minutes at each of the three levels, the hero idle and every unit sampled once a second, the
walkers that step onto either half (targets 24 and 25, at (231, 1009) and (241, 935)) make 23
runs over it, by 3 units on each level, SWW-10 one of them both ways on the easy level: each run
lasts 5 to 30 s, and in none does a unit stay within 2 m of a place for more than 1 s (measured
again 2026-12-16 on the Wizard's whole-millisecond clock,
[The heading curve](#the-heading-curve)). The east bridge's halves see 25 runs, and one
stand: SWW-13 on the hard level, on the escape, waits 26 s on the northern half with no velocity
written and its walk in hand, and goes on. Over the whole map the only units that stay within 2 m for a minute
with a walk in hand are the three tushkans
([A tushkan that stands](#a-tushkan-that-stands)), none of them on a
bridge.

### The heading curve

Status: *read*.

The Wizard turns the machine toward a heading it samples from a second cubic,
built beside the position's for each segment (`Wizard.dll:0x10003d80`, called
at `0x10003171`, the segment's last act before it samples).

- **Its ends.** It runs from the machine's position to the point's, over the
  segment's time, the same Hermite fit as the position's (`0x10003d80` builds
  c₂ = (3 (p₁ − p₀ − h₀ T) − (h₁ − h₀) T) ÷ T² and c₃ = ((h₁ − h₀) T − 2 (p₁ −
  p₀ − h₀ T)) ÷ T³). Its end tangents are not velocities: h₀ is the hull's
  forward axis as the segment starts, the second column of the machine's matrix
  (`0x10002cd6`–`0x10002d15`, a unit vector), and h₁ the point's heading (the
  record's `+0x18`,
  [above](#how-the-ai-drives-a-machine)). A segment of 0.1 ms
  or less keeps h₀ (`0x10003de4`).
- **Its sample.** Each takt the heading is its tangent, h₀ + 2 c₂ t + 3 c₃ t², at
  t + dt from the segment's start (`0x100033dc`–`0x100034a2`, into `+0x18c`).
  With the point's flag bit 0 — a stop's, and a record whose byte `+0x44` is
  set — it is instead the straight blend (1 − u) h₀ + u h₁, u = (t + dt) ÷ T
  (`0x1000335d`–`0x100033d7`).
- **Past the segment's end** (*read* 2026-12-15). Neither sample is held to the
  segment: the velocity's t + dt/2 and the heading's t + dt go into their cubics as
  they come (`0x100031c3`–`0x1000326c`, `0x100033dc`–`0x100034a2`), and the blend's
  u is not held to 1. What keeps them inside is the takt. A segment is kept only while
  its end is at least dt on: the new one starts once the end is less than now +
  dt, dt rounded to the whole millisecond (`Wizard.dll:0x10001da6`–`0x10001ded`, the
  `fistp` at `0x10001000`). So on every takt but a segment's first, t + dt passes T by
  no more than that rounding, under half a millisecond. On its first, t is 0, and the
  sample runs further past the end only where the segment is shorter than dt,
  its point due less than dt after now: the segment starts at now (`0x10002d4a`) and
  runs to the first point not yet due (`0x10002db3`–`0x10002dbd`). The velocity's runs
  past only under dt/2. That dt is a state step, not a frame
  ([above](#how-the-ai-drives-a-machine), *read* 2026-12-18): 250 ms
  on Mission 03's transport at rest, so a segment shorter than that is sampled up to a
  quarter of a second past its end, and the velocity's sample is the curve's halfway
  through the step that moves the body by it.
- **The clock is in whole milliseconds** (*read* 2026-12-16). The takt is handed its
  time as an integer, adds the rounded dt to it and compares the sum with the
  points' times as integers (`0x10001de9`–`0x10001ded`, `0x10002dba`); a segment's
  time is the difference of two of them (`0x10002f3e`–`0x10002f5e`). So the point
  a segment runs to is at least 1 ms off, and the shortest segment the sampler meets
  is a millisecond, where the blend's u comes to at most about dt ÷ 1 ms.
- **So** (*derived*) a segment starts turning from the way the hull already
  faces, not from the chord, swings onto the chord as fast as the chord's pull
  of about 6 |p₁ − p₀| ÷ T outgrows the unit h₀, and arrives facing along the
  point's velocity. A point 20 m ahead reached in 2 s from a hull at right angles
  to it faces 0.4 rad off the chord 0.1 s in and within 0.1 of it half-way
  (*measured* on openparkan's engine, which samples it as read).
- **The spin** is then as before: the yaw angle from the forward axis to the
  heading, over dt × the live yaw rate, held to ±1 (`0x100034c0`).

**The engine** samples both curves as read, past the end too. It times its walker's points and
runs its Wizard's clock in whole milliseconds, its own frames' sum rounded to one: summed as they
are, 1000/60 ms a frame, the clock reads 999.9999999999991 where a stop is due at 1000, and the
segment it begins lasts 10⁻¹² s. *Measured* on it with the frame for dt, over the 14 campaign
missions the install tests play, 150 s each at 30 Hz with the hero idle: of 635,304 heading samples 8,984 fall past their segment's end, 8,781
of them on a blend, and all but 14 by less than the third of a millisecond a 33.3 ms frame loses
in its rounding; 8 velocity samples do. With the length of the state step the machine last began
for dt, as read and as the engine has it, the samples look a step ahead: Mission 03's transport comes to rest about 3 m short of its mine's exit, swings its hull
1.7 rad round and back over a second as it samples a segment shorter than the step past its end,
and takes the vertex at speed
([23-economy](../../23-economy/evidence/mission-03.md#a-transports-round)).

## How high a flyer flies

### A flyer's walk points

Status: *read*, and *measured*.

**The walker gives a flyer's points their heights, not the task.** The
trajectory builder (`Behavior.dll:0x1003a480`) takes each place of the local
queue in turn and cuts the leg to it:

- **Every 20 m across the ground, for a flyer** (`0x1003a5e5`–`0x1003a627`). The
  leg's length d across the ground (`0x10020f70`) is cut into ⌊d⌋ ÷ 20 points, the
  last on the place, when that is more than one (`0x1003a6ab`); the division is a
  multiply by `0x66666667` and a shift by 3. The chassis profile's `CanFly`
  (`+0xc`) picks it; without it the divisor is 7777 (`0x21b5253b`, shift 10), so a
  walker's leg is never cut.
- **Each point is given its height** by `0x10040f20` whenever the place's word
  `+0x14` is 0 (`0x1003a726`, and the loop's own `0x1003ac3f`, `0x1003aefe`). The
  point's z becomes the ground under its x and y (`0x100146b0`) **plus 15**, a
  compiled constant (the float at `0x10059974`), not the profile's
  `FlyNearLandHeight`. For an **animal**, a unit whose Type (`MBehaviour`
  `+0xafc`, the behaviour's slot 14) is `0x20000000`, it is that plus 30 plus
  `rand()` ÷ 32767 × 50 (`0x10040f52`–`0x10040f7c`): **45 to 95 m over the
  ground**, drawn afresh for each point.
- **Whose places get it.** The tasks' walk to a point (`0x10001960`), called
  from 28 sites, migrate's (`0x1002cc84`) and the escape's five among them,
  builds its place with `+0x14` 0 (`0x10001981`); the walk to a place taken from
  an object and an offset (`0x100019e0`) sets it to 1 (`0x10001a34`), and keeps
  its own height. The global path's waypoints carry 0 (`0x10036f9e`, `0x1003711d`,
  `0x100372e9`, `0x10037775`). A walker's points are given the height too, and
  zero their z axis with `0x3030`, so only a flyer's is ever flown.
- **With `+0x14` at 1 the leg keeps its line.** The cut points are the leg's
  start plus *i* ÷ *n* of the whole three-dimensional span to the place
  (`0x1003a6bc`–`0x1003a722`), and only the test at `0x1003a726` raises them; so a
  place that keeps its own height is flown to along the straight line from where
  the flyer is, over or through whatever lies between.
- **The seven sites that build their own place** (*read*). `MWalker::SetTarget`
  has 15 direct calls: the two helpers above (`0x100019cb`, `0x10001a99`), a
  third that logs *"Maked Inside dest"* and sets 0 (`0x10001bc2`, call
  `0x10001bdb`), five inside `MWalker` itself, and these seven:

  | site | task | `+0x14` | the place's height |
  |---|---|---:|---|
  | `0x1002dd74` | the patrol's loop, the next point (slot 7, `0x1002d900`) | 0 | the ground + 15: `esi`, cleared at `0x1002d916` and never set again on the way to the store at `0x1002dcec` |
  | `0x10027a1f` | the attack's move (`MakeGoCommand`, `0x10027580`) | 0 | the ground + 15: `ebx`, cleared at `0x100275b8`, stored at `0x100279c0` |
  | `0x1002b5f2`, `0x1002b954` | go's start and takt (`0x1002b540`, `0x1002b670`), on the task's own place `+0x5c` | 0 by place | the ground + 15: slot 3 clears `+0x70`, the place's `+0x14`, for a `TARGET_BY_PLACE` (`0x1002b3e8`); a go into a building takes the place `0x10001270` builds, not read |
  | `0x10033083` | the transport's walk to a building's point (`0x10032f30`, from `0x10032802` and `0x10032844`) | 0 | the ground + 15: `ebx`, cleared at `0x10032fc1` |
  | `0x1002b059` | follow's takt (`0x1002ae20`) | 1 (`0x1002affc`) | **the leader's height + 5** (`0x1002b011`, the 5.0 at `0x10059608`) |
  | `0x1002b240` | get on board's start (`0x1002b110`, vtable `0x10059dc0`, order 23) | 1 (`0x1002b20f`) | not written in the routine: its z is whatever the stack held |

  The patrol's other two walks, its start's and a fresh loop's first point, go
  through the tasks' walk to a point (`0x1002d8b6`, `0x1002dc67` → `0x10001960`),
  so **every point a patrolling flyer is sent to stands 15 m over the ground under
  it**, 115 over a building. Only follow and get on board keep a height of their
  own ([31-packages](../../31-packages/evidence/reactions.md#what-follows) has what that means
  for Mission 03's patrol).

  *Measured on openparkan's engine*: Mission 01's two captured flyers, told to follow
  a hero 127 m off on open ground at z 22.7, hold 28.7 and 28.9 m, within 1.3 m of
  his height + 5, where the ground + 15 under them is 34.5 and 35.3 m; given
  its points 15 m over the ground instead, one holds 35.4. The engine has no get on board task.

**The ground routine** (`Behavior.dll:0x100146b0`) looks straight down at x and
y from 1000 over the top of the map's box (`0x100146d5`), through slot 8 of the
object at the behaviour's `+0x3c`, with query records of the round's form
([26-damage](../../26-damage/evidence/hits.md#the-query-record-and-what-a-round-excludes)):

1. **Buildings, trees and stones first**: classes 3 and 10 (query word
   `0x408`), excluding batches flagged `0x400` (`0x10014703`–`0x1001476b`). A face
   struck there answers **its height plus 100** (`0x100148a5`). The mesh's own visit takes a
   face **whichever way it is wound**, the nearest to where the query starts winning
   (*read* 2026-12-24: `AniMesh.dll:0x10015ca0` passes only a triangle whose normal lies
   level, `0x10015d77`). **A scaled tree or stone answers at
   its model's own size** (*read* 2026-12-27, [Finding the ground](ground.md#finding-the-ground)): a point
   stands high past the edge one sees of a stone placed at 0.7, and low over most of one placed at 20.
2. **Then the landscape**, class 1 (`Behavior.dll:0x10014779`), at the point, 0.1 off in x,
   and 0.1 off in x and y (`0x10014788`–`0x100147f6`). Its answer is the face's
   height as it stands; the query excludes the liquid bed's world flag `0x400`
   ([Finding the ground](ground.md#finding-the-ground)), so over water it is the
   water's sheet.
3. With nothing struck it reports *"Error: hole at landscape or water"*
   (`0x1001483e`) and answers 0.

So a flyer's point over open ground stands 15 m over it, and one over a building,
a tree or a stone **115 m over its top** (*read*). *Measured* on openparkan's
engine, on Mission 02: over the forecourt at (395.8, 940) a flyer's point stands
at the landscape and 15; over the Large Factory's hall at (408.7, 868.5), the
point Mission 02's escape once picked, at the factory's top face there and 115;
and 200 of an animal's points, drawn at the forecourt, fall between 45 and 95 over
it, spread across the 50.

*Measured on openparkan's engine*, which gives the points their heights as read:
- **Mission 02's built warbot.** The escape's first point, inside the Large
  Factory's footprint, is raised over the roof, so the L-2f leaves by the front
  door, turns back and climbs clear of the factory to hang more than 100 m over
  its roof. Its escape ends there; hanging over the factory, it is
  given the escape again, and it ends that one 15 m over open ground to the
  east. The recording's bot, whose escape point is a random pick, hangs off the
  factory's end by 234.5 s, low over the ground
  ([39-boarding](../../39-boarding/evidence.md#against-the-recording)).
- **Mission 02's medusas** climb to them
  ([34-progression](../../34-progression/evidence/missions.md#the-medusas)). Placed
  10 m over the ground, unprovoked, they stand 16 and 15 m over it after 60 s,
  21 and 23 after 120 s, and 35 and 69 after 200 s (2026-12-24, one draw).

### A walker's point under a tree

Status: *measured on openparkan's engine* 2026-12-23, the
read's own consequence; not seen in a recording.

**A walker's point under a tree stands it.** The height call answers the top of a tree, a
stone or a building and 100 more (`Behavior.dll:0x100148a5`), and a walker's leg is timed by its
length in three dimensions. On one of twelve draws of the walker's search a patrol of C02 M02 is sent to (1061.6, 736.5), under a
tree whose top is at 106 m: its point stands at 221 m, 27 m off across the ground and 200 up, so the
leg is timed at 33 s, at most 1.2 m/s of it along the ground, and the warbot stands from 58 to 91 s
and then goes on.

## Animals

### What lets a medusa climb

Status: *read*, and *measured*.

A hovering medusa plans only
at an anchor (`Control.dll:0x100051c8` tests the current state's anchor bit),
and its hover's anchors are states 0 and 23 of a cycle of 24 states of 166.7 ms,
so one comes round 3.83 s after the last. It leaves the hover only if that
instant finds the velocity the Wizard wrote inside a moving state's box: forward
0.1 to 10, across and up −0.1 to 5.5. The planner tests the control's `+0x1c8`
(`0x100051ef`), which is the body's own velocity, `+0x14` of the body at
`+0x1b4`. The body's step holds it to the live top speed in place, each axis by
itself (`0x100153cb`, `0x100158e7`–`0x100158f2`), 2 across, 13 forward and 2 up
on `a_a_l3.ctl`, but only after the planner has tested, and the Wizard writes afresh before every
test ([A driven machine's step](#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep)), so a climb asked at over 5.5 is out of the box. The climb and the forward speed are both in it
while the first segment from rest ramps through 0.1 to 10 m/s. A point 45 to 95 m
up, cut 20 m off across the ground, makes that leg steep and its forward ramp
slow: on C01 M02 the first anchor, 3.83 s into the first walk, finds 1.70 m/s
forward and 4.16 up asked of one medusa and 0.62 and 2.15 of the other, and both leave
their hover (*measured* on openparkan's engine). On a level leg the ramp passes 10 m/s about 2.4 s in, and
a hover whose anchor comes later holds the whole walk, the segments after it
starting from the walk's 13 m/s
([34-progression](../../34-progression/evidence/missions.md#the-medusas)). Once in
a moving anchor with none applying, the planner keeps it there
(`0x1000531a`), and it flies at the velocity held to that box until its walk
stops.

**Against the recording** (*seen*). The recording of Mission 02 shows the medusas
high before the hero's first shot, the farther at least 42 m over the ground under
it from 196 to 199 s, and the targeted one at least 50 m over it at 203.5 s, 229 m
off ([34-progression](../../34-progression/evidence/missions.md#the-medusas)). The engine gives an animal the walker's heights,
and plans an animal's walk again where it passes a point more than 10 m off, as
every unit's: the replan tests no Type (`Behavior.dll:0x1003c804`–`0x1003c8d5`,
`0x1003f41b`–`0x1003f435`), where `0x10040f52`, the control, compares the Type
with `0x20000000`.

### A walking animal's points

Status: *read*, and *measured*.

The height call is
gated by the place's `+0x14` alone, with no `CanFly` test (`Behavior.dll:0x1003a726`, `0x1003ac3f`,
`0x1003aefe`), and its 30 to 80 more go to a Type *equal* to `0x20000000` (`0x10040f52`,
a `cmp`), which every one of the 29 animals the missions place carries exactly: 9 birds
and 9 medusas, which fly, and 5 tushkans, 4 small and 2 large lobsters, which walk
(*measured*, all `data.tma` files). So the walker raises a tushkan's or a lobster's points
45 to 95 m too. Only a flyer flies them: the hand-over's `0x3030` zeroes a walker's up axis
before the machine sees it ([above](#how-the-ai-drives-a-machine)), so no
climb ever reaches the planner's boxes. A walker feels the height through its leg, whose
direction and length are both taken in three dimensions (`0x1003a74b`–`0x1003a7f5`): the
point's velocity is the direction × the walk's speed, so a first leg from the ground to a point
70 m up and 6 m across is all climb, and its time is its length in three dimensions.

*Measured on openparkan's engine* 2026-12-15, driven so, its Wizard sampling a frame ahead: C02 M03's tushkan, replanned at 6.3 s as it falls
behind its points, is handed a point whose velocity is 1.6 m/s across of its 18; it stops, backs,
and is in its stand anchor by 8.7 s, where from 10.8 s it stands with 6 to 18 m/s written, since
the run anchor 107 of `a_a_l1.ctl` has no edge in or out of the cost table (all 109 of each
1,000,000) and nothing else applies past its walk anchors' 6 m/s.

**Against the recording** (*seen*). *The Convoy* (C03 M02, Part 6 of the let's play, the easy
level) starts the hero 141 and 156 m from its two small lobsters, inside their pasture. They come
for him at once: at 1:55 the target panel reads *Animal* at 102 m, by 2:05 one fills the screen,
and through the fight to 3:10 both move, dust at their feet. The engine's two, their points at either height, close
to between 55 and 75 m of an idle hero within 20 s and go on in starts and stops, so the
recording does not tell the read's heights from a walker's 15. The tushkans' missions, *Ballen's Crossing*
and *The Lost Key*, are not near any recording's way: Part 3's hero starts 1,300 m from the
tushkans and *The Lost Key* is not in the let's play.

**The engine does as read.** The walker raises every point of a unit whose Type is
`0x20000000` and nothing else, walking or flying, 30 and up to 50 more over its 15
(`c02_m03s_tushkans_and_c03_m02s_lobsters_walk_to_points_45_to_95_m_up`: every point the Wizards
of C02 M03's three tushkans and of C03 M02's two small lobsters hold, looked at every half second
over their first minute, stands 45.3 to 94.5 m over the ground the behaviour finds under it; the
large lobster is given no walk in that minute). What else it moves (*measured* 2026-12-18):

- ***Brute Force*'s fight.** The large lobster, `l_arah`, is one of its three monsters. Raised, and
  played as its install test plays it (*measured* on openparkan's engine, by a test
  that is not kept), `41_mons` is the last left on all three levels, the lobster gone before
  `41_trans` on easy and hard and within the same ten seconds on medium, and the neutral warbot
  hunts `41_mons` down and the mission is won: on hard the lobster is gone by 108 s,
  `41_trans` by 278 s, and the warbot ends `41_mons` from 80 m. With the points at 15 the hard fight
  ends the same way sooner, the lobster gone by 98 s and `41_trans` by 208 s. All this is without the
  pass-over by areal ([The local path](routes.md#the-local-path)), which moves the medium hunt.
- **The quick loads.** All seven of the program's save tests pass raised, the three quick loads on
  C03 M02 among them, and so do the install's save tests that play C03 M02 on after a load and the
  sweeps of campaigns 2 to 5.

### A tushkan that stands

Status: *read*, *measured* and *derived*.

**The heights are not what holds a tushkan** (*measured* 2026-12-15). With every walking
animal's points at the walker's 15 the tushkans stand all the
same, later: over 600 s of each of the 14 campaign missions the install tests play, the measure
of [What a wall does to a walk](#what-a-wall-does-to-a-walk) finds three
units standing with more than 5 m/s written, C02 M03's three tushkans, where with the read's
heights it finds two of them; and over 25 minutes of C02 M03 all three stand, 252, 953 and 391 s,
target 10 from 425 s. The way in is the
same. A walker's leg of one point is timed as though begun at the walk's speed, 2d ÷ (end + v)
([A leg's points](#a-legs-points-and-their-times)), so out of a stop the cubic asks up to
twice that speed in its first sixth of a second, which the body holds to the tushkan's 18; and a
plan made again starts its first segment from the velocity of the point the last one ran to
(`Wizard.dll:0x10002d18`, which the clear at `0x10001e70` leaves as it is), 16 to 18 m/s. Once in
its stand anchor with more than 6 m/s written, a tushkan stays there. The lobsters, the same
measure says, do not.

**Nothing lets it out** (*read* 2026-12-18, and *measured*). The planner runs only at an anchor
(`Control.dll:0x100051c8`). It first asks whether the current anchor still applies
(`0x100051fe`), and the stand anchor, state 0 of `a_a_l1.ctl`, holds forward speed to ±0.6;
then it tries every other state with the anchor bit (`0x1000524c`) whose boxes hold the velocity
and spin (`0x10005275`), each by the cheapest path to it (`0x10005288`), a cost of 1,000,000 or
more being no edge. `a_a_l1.ctl` has 8 anchors of its 109 states: the stand 0, the four walk
anchors 41 to 44, whose boxes hold forward 0.6 to 6 or −6 to −0.6, the two turns on the spot
45 and 46, which hold it to ±0.6, and the run 107, forward 6 to 19 (*measured*). At 6 to 18 m/s
only 107's box applies, and 107 has no edge in or out: every cost from or to it of the other
108 is 1,000,000 or more. So state 0 queues its own cycle (`0x1000531a`) and plays again; its stride is nothing,
so the tushkan stands, until what is written falls under 6. A walk out of a stop has to be caught
between 0.6 and 6 m/s by a stand step that comes round every 250 ms, sampled half a step ahead
([How the AI drives a machine](#how-the-ai-drives-a-machine)); and a walk
planned again starts from its last point's speed, 16 to 18 m/s, never under 6
(`Wizard.dll:0x10002d18`).

*Measured on openparkan's engine*, which samples a step ahead: C02 M03's
tushkan, target 11, starts its first walk from its stand at once, its written speed 6.3 m/s
0.33 s in, past 6 before the stand step comes round, and stands from then on with 17.4 to 26 m/s
written, through the 150 s the stands-at-speed measure plays; C02 M02's two stand 149 and 23 s of
theirs. Sampled a frame ahead instead, the stand step sees the ramp 117 ms earlier and
catches it, and they walk. That the game's tushkans stand so is *derived*; no recording shows one.
A turn on the spot holds a tushkan as the stand does (*measured* 2026-12-23): anchors 45 and 46 keep
forward speed to the same ±0.6, and over twelve draws of the walker's search one of C02 M02's two
is held in state 46 at (769, 1638) on two or three, for 108 to 131 of the 150 s, with 14 to 16 m/s
written.

## When a machine falls behind

### Dropping the points a unit has passed

Status: *read*.

**The shipped game does not run `MWalker::ClearMoverReachedPoint`.** Two routines
keep this book, and a switch picks between them at each of its readers: the static
`Behavior.dll:0x1005d378`, 1 in the file, which `Behavior.ini`'s `UseWizard` overwrites
(`0x1000349d`). The shipped file says `UseWizard = 1`, so the live routine is
**`0x1003c5c0`**, which asks the Wizard how many points it still holds (slot 4). The
one that names itself in its log line (`0x1003cfd0`, `0x1003d16e`) counts the mover's
points at `MBehaviour` `+0x250` instead, and runs only with the switch off. Both do steps 1 to 5; only the first does
what follows them. It runs from the unit's takt (`0x10005202`) and first thing in the
walker's own (`0x1003d3d2`).

The trajectory is the list at `+0x11c`, `0x48` bytes a record, `+0x114` records long.

1. **It gives up the place it was holding.** If the walker's `+0x88` is a
   building id rather than −1, it finds that object, asks its hall way
   (interface `0x303`) who holds vertex `+0x8c` (slot 9) and, if that is this
   unit's own id (`MBehaviour` slot 12), sets the vertex free — slot 10 with
   −1 (`0x1003c654`).
2. **Nothing more happens while the Wizard is not behind** — its count at least
   `+0x114` goes straight to the tail (`0x1003c6a0`).
3. Otherwise *n* = `+0x114` − the count records come off the **front** of the
   list. The Wizard keeps the point it is running to at the head of its own list
   until that point's time has passed (`Wizard.dll:0x10002d69`), so these are points
   whose time is up, whether or not the unit got there. Before they go, the last of
   them becomes the walker's own place: its position into `+0x6c`, and the record's
   `+0x28`, `+0x2c`, `+0x30` and `+0x34` into `+0x78`, `+0x7c`, `+0x88` and `+0x8c`
   — so the building and vertex the walker now counts itself at are the last passed
   point's.
4. **Every place the dropped stretch had booked is handed back**, record by
   record, by the same three calls as step 1 on each whose `+0x30` is a
   building id (`Behavior.dll:0x1003c706`–`0x1003c785`).
5. The list then drops its first *n* (`0x1003c7b1`), and what is left, if
   anything, gives the walker its next point at `+0x90`.

So a unit that walks on does not hold the hall-way places behind it, and a
walker replanned part way along keeps the place it has reached rather than the
one it set out from.

**A point passed too far off plans the walk again** (`0x1003c800`–`0x1003c8a8`).
With points dropped, the walker measures across the ground from the machine to the
place it now counts itself at. The bar is 10; while that place, or the one it held
before, is on a building it is the radius of the unit's sphere (`0x10016050`, from
interface `0x20`), and never less than 2.5 (the float at `0x10059fd0`). Within the bar
it zeroes its counter `+0x2c` (`0x1003cf21`). Past it the counter goes up, and **the
unit's takt, after the task's tick, answers any counter above 0** with
`MWalker::SetTarget` on the goal and speed the walker holds, `+0xb8` and `+0xdc`
(`0x1003f3a0`, `0x1003f41b`–`0x1003f435`). So a unit shoved, held up or left behind by
its own clock more than 10 m from a point due plans its whole way afresh, with fresh
draws of the search's random factor, from where it stands.

**"RESET PATH !!!" is a second, rarer answer** (`0x1003ca34`). The counter reaches 2
only where two calls drop an off point with no `0x1003f3a0` between: one in a walker's own
takt, whose replan comes first and is past, and the next in a unit's takt (*read*
2026-12-13). It empties everything, stops the Wizard, and, for a unit on a building
that is not a bridge (its parent's kind 3, Type other than `0x80001000`), logs *"Teleport
to"* and **puts the unit on its hall way's nearest vertex** of the joint it stands on
(`MHallWay` slot 27, `ArealMap.dll:0x1000be50`, the nearest in three dimensions; the move
at `Behavior.dll:0x1003ccbb`), with that building and vertex as its place. Then it calls `SetTarget`
and the takt again. The move hangs the unit on **the landscape**: what behaviour `+0x34`
answers at slot 12 is the game queue's root object (`GetQueue`, `0x10005d77`–`0x10005d8a`;
*"No Root object"*, and asked for `IMesh2`, `ISystemArealMap` and `ITerrain` at
`0x10005ddc`–`0x10005e46`).

**With no vertex to go to it takes back the place it had** (*read* 2026-12-24). Before it asks for a
vertex the reset writes the place held before the points just dropped over the last of them
(kept at `0x1003c65c`, written back at `0x1003c9a3`–`0x1003c9ec`), so a unit on the ground, on a bridge
or on a node with no vertex plans again from where it last was, not from a point it never came to.

**A walk so planned can turn a unit back over and over** (*measured* on openparkan's engine, 2026-12-30;
*derived* for the game). A leg's time has no term for the turn at its start
([A leg's points](#a-legs-points-and-their-times)), so out of a U-turn at its top speed a wheeled
unit comes some 20 m late to the next point over 120 m, and plans again. Where the new way starts
with [the walk round a sub-areal's corners](routes.md#the-walk-round-a-sub-areal), whose sum can
favour the far corner behind the unit, it turns back again, and again from the same place. *The
Third Party*'s builder, loaded at a mine turned 60° and bound for a site past it, went to and fro
between (1196, 400) and (1290, 438) and was not there after 200 s on 15 of 16 draws of the
search's random factor, and on 4 of 32 at a mine turned 45° or 52°; only a lucky draw lets it out.
A player's recording of openparkan has it so east of the mine for over a minute, between y 426 and
556 at x 1377 to 1405, and one at a mine turned 195° went between y 402 and 552 at x 1385 to 1405. Both parts are as
read, so the game should do it too, and no recording is known to show it.

**The engine** does both as read, with the bar of a unit on a building its node sphere's
radius, and the place taken back. An animal plans again too
([What lets a medusa climb](#what-lets-a-medusa-climb)). It departs in one thing: a walk planned
again within 40 m of a place it was planned again at before leaves out the walks round corners, each
leg going round what stands in its way by the local path alone. On the same 48 draws no builder
then went to and fro
(`single_02s_builder_leaves_a_turned_mine_for_its_next_site_and_does_not_go_to_and_fro_before_it`).

## Through a building

### How a unit's place comes onto a building

Status: *read*.

**The search sets out from the place the walker counts itself at.** `SetTarget`
builds the start of its search from the unit's position, the areal under it, and the
walker's `+0x88` and `+0x8c` (`0x1003bfae`–`0x1003bfc0`). With a building id there the
start is a node of kind 6, that vertex (`0x100422d0`), whatever the position says.

Those two words change in the dropper's step 3, from the last point passed, and in the
reset's teleport ([Dropping the points](#dropping-the-points-a-unit-has-passed)). So **a unit's place comes onto a building by the Wizard passing a point
the search put on it**, or by being teleported there. Standing on a building's floor is
not it: a unit that has walked up a ramp of its own accord counts itself on the areals.
That no third writer exists was read in the walker's own routines, not swept for: a sweep
for `+0x88` over `Behavior.dll` finds other objects' fields beside it.

**The first node gives no point** (the walk from index 1, `0x100369b3`). A unit planned
again part way along a hall way goes from where it stands to the next vertex and never
back to the one it counts itself at.

**The engine** does this: each place a search gives carries its building and vertex, and the
last one passed is the unit's place.

### How a walk joins a hall way

Status: *read*, and *measured*.

**There is no join: one search runs over both.** A place on a building is a node of
kind 6, its building and vertex (`0x100422d0`), so `MakeInsideDest`'s place ends the
same A\* that crosses the areals. The kinds of a node's low nibble, read where a node
maps to a graph record (`0x10043220`) and where a point resolves
(`ArealMap.dll:0x10024110`):

| kind | what | a node of the search |
|---:|---|---|
| 1 | a whole areal | yes (the areal map's slot `0xc4`) |
| 2 | a sub-areal of a broken one | yes |
| 3 | a hall way's exit, by its place in the exit list | yes (the hall way's slot `0x58`) |
| 6 | a hall way's vertex | yes |
| 8, 9, 10 | a broken areal's ground in no sub-areal; a hole; an inflated contour | **no** |

An areal holds an exit of kind 3 at a cost of 1 (`ArealMap.dll:0x10023666`), and the
search goes on from there. **So the exit a capturer takes is the search's**: the first to
generate the goal, under the search's early stop (`Behavior.dll:0x10043011`), its random factor and a
hall way that costs three times its length and five. Nothing weighs the exits against
each other, and two walks to one pod may come in by different doors.

**The waypoints** (the step from an areal or sub-areal to kind 3, `0x100381f4`):

1. It finds the exit's vertex, and the first entry of kind 6 in that vertex's link list
   (`0x1003833a`), a list in the file's link order, whatever the link's flags
   (`ArealMap.dll:0x1000a348`).
2. **Its approach is 3 beyond the exit, on the line from that vertex**: the exit + 3 × the
   unit vector from the vertex to the exit, in three dimensions (`Behavior.dll:0x10038381`–`0x10038490`).
3. It routes to the approach across the areal: from a sub-areal, round the sub-areal's
   corners where the way meets a building's contour (`0x10041a00`, through `0x100416b0` and
   `0x100418c0`, [The global path](routes.md#the-global-path)); from a whole areal,
   straight, the local path taking the leg.
4. It queues the approach twice, the second carrying the building and vertex. A place with
   a building goes to the hall-way trajectory (`0x1003a4ff` → `0x1003fde0`, *"TrajectoryInBuilding"*),
   which takes its position from the vertex itself (`0x1003fe6a`), so the unit then walks
   to the exit.

From there a step between vertices of one building queues the next vertex; a step off an
exit onto an areal queues the exit's own position with the areal's ids, no approach
(`0x100385c0`–`0x10038722`); a step between two buildings' vertices queues the far one
(`0x10038a4f`). A step that fits none logs *"Code is under contruction..."* and the
search's answer fails (`0x10038771`).

**Mission 04's helicopter**, measured on the engine's search as read, from the factory's
corner vertex 9 to its pod over 1000 plans, the buildings' rings cut out: 969 come in by exit 67,
26 by the exit beside it at (732, 1023), and 5 by the one at (823, 959). The recording's goes by exit
67, at (733.1, 1022.2) ([31-packages](../../31-packages/evidence/tasks.md#against-the-recording)).

**A flyer hovers at its corner** (*read*). Its walk to a corner of the outer ring builds a
place of word `+0x14` 0 (`0x10001981`), so the corner's point stands at the ground under it
+ 15 ([A flyer's walk points](#a-flyers-walk-points)); nothing on that
walk sends it lower. The recording does not say otherwise and cannot: from 118 s to 150 s it
shows the commander's map and the unit panel, whose page reads *"Max. speed: 51 kph"* and whose
picture does not show the helicopter (*seen*), and the next thing on screen is the hero's
cockpit. So that it hovers and does not touch down stands on the read alone. A flyer's search needs a walkable
areal to start from, which is what the corner's filter gives it: the ring keeps only vertices
on walkable areals. The engine stands it at the ground + 15.

**A flyer against the walls outside the hall way** is a walker: `SetTarget` clears `+0x28`
when either place is on a building (`0x1003bfcc`), so its points are the search's, across the
areals to the approach, raised since all of them are places of word 0, and nothing about them
knows the building is there. An areal's own edges are all that turn a leg, and the leg to
exit 67 skirts the factory's west side because the search's areals run there.

**An upper-storey exit is kept from a walker by its links, not its height** (*read*, and
*measured* 2026-12-13). Nothing in the search weighs how far an exit stands over the ground
under it. Of the 1075 exits the missions place, 43 stand more than 10 m up. 41 are mines' and
factories', and without the links only a flyer may cross each of those is a vertex by itself, or on
a piece of the hall way with no pod and no dock. The other two are the generator's on the
training Mission 02, 12 m over ground that is not walkable, so no areal links to them.

**The engine** does this: `Graph::route` and `route_into` are the one search over the areals
and every building's hall way.

### A leg inside a building, and its doors

Status: *read*, and *measured*.

A place with a building goes to `0x1003fde0`, *"TrajectoryInBuilding"* (*read*
2026-12-13), for a walker and a flyer alike.

- **The same vertex again**: within 1 of it the place is dropped
  (`0x1003fee2`–`0x1003ff41`). So the pod, which the capture hands over each time it
  plans, gives no point to a unit already on it.
- **The link** between the vertex the last record stands on and the next is
  `MHallWay` slot 17's. With none it logs *"Link … is incorrect"*.
- **A link with a gate** (slot 20) is planned only once the trajectory is empty and
  the link passable (slot 15). Until then slot 16 asks its door to open and the unit
  waits, *"Walking/Flying machine is waiting Door/Elevator link"*. A waiting **flyer**
  more than 1.5 from the point 1 under its vertex goes back to 2 under it, at rest
  (`0x10040086`–`0x10040304`).
- **Corners are rounded.** Between two links walked at speed the unit passes a point
  3.5 short of the vertex and one 3.5 past it, 14 ÷ max(2, 2v) s apart, and the leg is
  timed over the whole distance from vertex to vertex. Where the end speed is under 1
  it goes right onto the vertex.

**The four pairs of a link's tail are its doors.** Each is a node and a state mask:
the first and third pairs are what a walker and a flyer ask, −1 for a mask asks
nothing, 0 is never passed, and 1 wants the door on that node open and still
(`ArealMap.dll:0x10009b40`, `0x10009cb0`). The live link's `+0x28`–`+0x34`, the list
the opener reads, is filled by `0x10009910` as the building's behaviour attaches
(`MHallWay` slot 21), with the items whose channels play those four nodes.
*Measured* over the 1096 shipped links: 44 name a door node with mask 1, the Large
Factory's 65–58 with node 16 and the Large research centre's two ways onto its pod with
18 and 23 among them, and the 18 a flyer alone may cross are gates too, passable to a
flyer at once.

**What a gate asks of its door is its item** (*read* 2026-12-20). Slot 15 (`0x1000b140`) hands
the link to `0x10009cb0` with the building's `IItemManager`, interface `0x202`, which the hall
way asks its owner for on its message 4 (`0x1000a97c`, *"HallWay panic: Cannot receive
ItemManager"*); a walker's pair and a flyer's are weighed the same way. The link's item is
asked its class (slot 7): 12 goes to the door's test, `0x10009b40`, and 11 to an elevator's,
which nothing ships (0 of the install's 1066 components are class 11; 56 are class 12). The
door's test answers one bit, and the link passes where its mask holds it:
- **1, open and still**: the item not moving — slot 10 answers a door's `+0x9c`, which its
  update sets to 1 while it steps and to 0 when it stops at an end (`Control.dll:0x1002eb03`,
  `0x10020972`, `0x10020ad0`) — and its progress, property `0x71`, the item's `+0x94`, rounding
  to 1;
- 2, shut and still: not moving, its progress rounding to anything else;
- 4 and 8, opening and closing: moving, its switch word's bits 1 or 2 (slot 5, property
  `0x600`).

So the gate waits on the item, not on `CBuilding`'s count of the door, and not on where the
leaf stands. **A door whose node is gone is open and still.** The last thing the test asks, and
the first it weighs, is property `0x52` (`ArealMap.dll:0x10009b9c`), which `IItemManager` slot
3 turns into the component query's `0x400` (`Control.dll:0x1002e68c`), and that into the life
system's node query 1 on the component's own node (`0x1002bc3c`): its life fraction, the node
record's `+0x14` (`0x1000dc8f`), the very value the item's update asks before it steps
(component slot 2, `0x10021820`). Where it reads 0 the test takes the item as still and its
progress as 1 (`ArealMap.dll:0x10009bb3`–`0x10009bc2`), whatever the item holds. So a link through a door
whose node is gone passes at once: the unit's points run out short of it as at any gate, the
next takt plans the link, and slot 16 never asks the door to open. The door stays as it stood,
its item doing nothing while that fraction reads 0 (`Control.dll:0x10020900`) whatever word an opener sends
it, and `CBuilding`, which counts a door open or shut only as its word clears, never sees it
reach either end again. Its node is hidden as it goes, and the push-out's visitor passes a
hidden node over (`AniMesh.dll:0x1000dfe0`, its flag 1, as the walk-face query's does at
`0x1000ce90`), so the doorway is clear.

**A door's node goes while its building stands** (*measured* over `fortif.rlb`). All 56 door
components stand on nodes with hit points of their own, in their `.ndp`s 5,000 on 45, 3,500 on
the Small Generator's four leaves, 10,000 on the three factories' front doors `i05` and 100,000
on the Large Ruin's four. None copies its parent (their mesh flags are `0xd1` on 56 of 56), and
every one hangs from a node of 0 hit points that copies its parent's fraction and stage, up to
a hull ([26-damage](../../26-damage/evidence/life.md#hit-points)). So a door goes either way:
a hit that takes its own hit points, or its parent's walk, which hands it minus its life as
soon as that parent leaves its first stage — on 48 of the 56, at their hull's damaged block, a
never-hidden hull of two stages; the Large Ruin's four under a hull of one stage, and the Small
Generator's four under its node 0, at the building's death.

**Booking a vertex stops everyone but an
escape** (*read* 2026-12-20, [The local path](routes.md#the-local-path)). The walker looks
whether a unit of its own clan holds one of the next places (`Behavior.dll:0x10040f90`, asked at `0x10038ea8`
and `0x1003a418`), and waits whatever its own
head task is, but for type `0x14`, order 20, the escape (`0x10041089`, `jne` to the answer 1). It books
the two places next in its queue and the run of hall-way places after them (`0x100410c0`,
*"LockNextPath"*), and gives each back as it passes. An escaping unit walks on over a vertex
another holds. The engine books and waits as read.

**The engine** does all of this (`parkan-sim`'s `walker`). A
door's item asks its node before it steps, and a gate passes where its door's node reads 0
(`Building::gate_passes`): at a door shot dead the leaf stays shut, and a warbot goes from 3 m short of
Mission 02's vertex 65 to past the west side door's leaf in 2.4 s, the stand
any gate's run-out points make, where the whole door holds it 4.5 s
(`a_warbot_taking_mission_02s_factory_goes_straight_through_the_west_door_whose_node_is_gone`).
For a living door the engine's gate still asks the building's count. That turns open in the
tick the item stops at its open end, as the game's test does, but goes as the building switches
the item off, where the game's test reads open until the item's next step moves it.

### A flyer shut out of a pod room

Status: *read*, and *measured*.

Mission 04's helicopter may come to stand in the Research Center's corridor at (938.0, 873.2) or
(945.5, 857.2), against the outside of the pod room's wall, counted at the pod's vertex 0 with a capture
in hand. *Measured* on openparkan's engine, it is still there 120 s on, within a few centimetres;
from (946.7, 867.1), inside, it has the building in 3.8 s, and from vertex 12, by the door, in 6.2.
**Every step that keeps it there is the game's** (*read* 2026-12-24):

1. **It counts itself inside by the clock.** A place is taken from the last point whose time is up,
   whether or not the unit got there
   ([Dropping the points](#dropping-the-points-a-unit-has-passed)), so one held up in the corridor
   is counted at vertex 0.
2. **From there the way to the pod is one straight line.** A search whose start is its goal answers that
   one node (`Behavior.dll:0x10020934`–`0x10020956`), the walk from index 1 finds none after it
   (`0x100369b3`), and the goal alone is queued. A leg from a vertex to itself passes over the tests
   of the link and of the door (`0x1003fedc` → `0x100403eb`). The corridor's vertices 2 to 12 ring the
   pod about 19 m out, so the line meets the wall square, and the push that keeps the flyer out
   leaves it nothing to slide along.
3. **The reset wants two points off with no plan between, and gets one.** Each `SetTarget` zeroes the
   count (`0x1003bc29`, `0x1003f435`), and both of the takts end in one: the capture's own, as it finds its
   walker idle, or the walker's, on a count above 0 (`0x1003f3a0`). The leg's other point is the turn
   on the spot, which stands where the flyer does and is never off.
4. **Nothing else looks.** The walk out of a hole wants a place on no building (`0x1003de51`). A capture
   has no limit of time (`0x1003036b`), and asks nothing of where its unit stands. The unit's
   takt gives the escape only to one with no order.

What would free it comes from outside: another order, a hit it answers, a building that turns.
**The reset does work where it is reached**, the control: with the points of the walk before left in its
hands, the helicopter at the same place is put on vertex 8 after 0.6 s. It is rare: sent
on Search and capture it came to stand there in 2 runs of 150, and in none of 150 with its opening
escape as read, which does not establish a difference (Fisher's exact test, p 0.50); with the lean it does
in 1 of 150. No recording has been seen to show one.

## Walls, holes and bad ground

### What a wall does to a walk

Status: *measured*, on openparkan's engine.

**No way runs across a building.** A building's ring is a hole of the areals
([A building is a static too](routes.md#a-building-is-a-static-too)), and a walker goes round it by
the search. The rest of this section says what a wall does to a walker that does meet one, measured
for the most part with the ring left out.

**Planning again does not get a walker off a wall.** Without the
ring the search's
way may run straight across one, with waypoints under its roof. A walker that meets the wall
falls behind its points, passes one more than 10 off, and plans again
([above](#dropping-the-points-a-unit-has-passed)), from the same areal to the same goal:
the same way, into the same wall. In a corner of the walls the pushes cancel and it stands, its
velocity written at full speed. *Measured* on C02 M03: the factory's second warbot, `23_swhl1`,
target 51, is held at (797.7, 1355.1) on the factory's own sloped faces from 80 s to the end at
150 s, velocity 13 to 15 m/s, planning again every 5 s or so, and its points run on through the
hall at (763, 1342) and (762, 1329). What lets such a unit off where the walker does not plan again
is, *inferred* and not tried apart, the clock: the Wizard's points run on past the wall, and its pull
swings with them.

**How many** (*measured*). Over the 14 campaign missions the install tests play, 150 s each at
30 Hz with the hero idle, the units alive and driven by the AI that are told more than 5 m/s for
20 s together and stay under 1 m:

| the engine played with | standing | which |
|---|---:|---|
| no plan made again, and no ring | 2 | C02 M01's target 4 at 178 m/s and C04 M02's 33 at 235 m/s, written velocities far past any moving state, as the medusas' are ([Not established](../README.md#what-isnt-known)) |
| planning again as read, and no ring | 6 | that on C02 M01; four walkers against a building (C01 M03's 12, C01 M04's 11 for 147 s, C02 M03's 51, C02 M04's 10); C01 M03's flyer 7 |
| that, and a way of the engine's own round the building's ground contour | 3 | C02 M01's 4; C01 M03's flyer 7; and one walker, C02 M04's 10, for 90 s |
| the ring and the points timed as read (2026-12-13) | 3 | C02 M01's flying animal 4, at (541, 228), 30 s; C02 M02's walking animals 19 and 20, at (651, 1568) and (648, 1563), 22 and 33 s; all on the migrate task |
| those, and the walker's heights and replan for an animal, as read (2026-12-15) | 0 | |

So it is general to a walker on a way across a building, not to one unit on one map. A count that
leaves out nothing shows 14 on the second row: a destroyed unit's walker is no longer run and keeps
its last figures, and those are not standing. The flyer is a different thing: its patrol's point
(1429, 559) lies in the soft zone of [the map's edge](ground.md#the-map-edge), the push holds it at
x 1418, 11 from the point, and it plans again, as read, until the patrol's own loop timer moves it
on (*inferred* for the push, from the figures; the plan is measured). That is left as it is. C02 M04's
walker stands in a notch of building 5's steep faces, 4 m up its skirt at (1022, 1139), told 16 m/s
at a corner of the contour no wall the search for one can see lies in the way of; what pushes it back
there is not established, and the way round does not free it. With no way round it stands 30 s and
gets off when its patrol moves on.

**With an animal's walk as read, none of the three stands** (*measured* 2026-12-15, with the frame for
the Wizard's dt; with the state step for it the tushkans of C02 M02 and C02 M03 do, for a reason of their own,
[A tushkan that stands](#a-tushkan-that-stands)). The three of the row before the last are all animals on the
migrate task, and what holds them is an account of an animal's walk that is not the read's
([What lets a medusa climb](#what-lets-a-medusa-climb)): an animal's points at the walk's own height and
at least 15 over the ground, and no plan
made again from a point passed far off. With it the 150 s finds C02 M01's bird 4
at (540.8, 227.8) for 31 s, written 170 m/s, and C02 M02's tushkans 19 and 20 at (650.7, 1568.1)
and (648.0, 1562.8), 22 and 24 s. With the walker's heights, a walking animal's at
15, and its replan for every unit, which tests no Type (`Behavior.dll:0x1003c804`–`0x1003c8d5`), it finds none
on any of the 14, and none with the heading curve sampled as read either
([The heading curve](#the-heading-curve)). C02 M04's walker 10 and C01 M03's flyer 7 stay
free. Over 600 s rather than 150 the measure finds C02 M03's three tushkans, and nothing
else: what holds a tushkan is its own
([A tushkan that stands](#a-tushkan-that-stands)). Whether the game's would
hold those three animals does not arise: they stand under an account of the walker that is
the engine's, not the read's.

### Walking out

Status: *read*.

A walker has two walks that are not the search's. Each comes from `0x1003dde0`, which the
unit's takt runs either side of its task's tick (`0x1000520e`, `0x1000523a`), and only with
its three queues empty, on no building (`+0x88` −1) and walking out of nothing yet (`+0x164`
clear); a shutdown skips it (`0x1003de10`, order 19). The takt runs it only for a unit able to
move, whose live top speed is over 0.5 and over its floor (`0x100051b0`–`0x100051d8`).

- **Off a non-walkable areal** ("Cannot leave Non-Walkable Areal", `0x1003e2dc`), not for a
  flyer, which has the escape instead (below). How the point is found is in [The global path](routes.md#the-global-path); an
  animal, a unit whose slot 14 answers `0x20000000`, doubles the square before every try. The
  walker does not search for it: it queues the place twice and builds the trajectory itself
  (`0x1003e7d5`–`0x1003e80b`), **straight at 12 m/s, 20 for an animal** (`0x1003e7c1`,
  `0x1003e7b5`), whatever the unit's own speed.
- **Out of a hole** ("Leave Obstacle !!!!!!!!", `0x1003e81d`): a place of kind 9 or 10. From
  the contour's corner nearest the unit, **5 along the sum of the outward unit normals of its
  two edges** (`0x1003e9a2`–`0x1003ea92`), 7.1 m at a right angle, queued the same way
  (`0x1003f0c0`) at **7 m/s** (`0x1003f37a`). The contour of kind 9 is the hole, the union of the
  footprints that make it (`0x1003e864`); of kind 10, a footprint that crosses the areal's edge, its
  corners moved 1.5 m out (`0x1003e8c2`,
  [routes.md](routes.md#how-a-footprint-is-cut-out-of-an-areal)).
- **Out of an areal swallowed whole**, kind 8 (`0x1003dea1`), which logs *"Warning!!! Code mast be
  inreachable"* and is reached all the same: 93 of the 1394 broken areals answer it. It goes back into
  the last areal or sub-areal the walker held a place in (`+0x78`, `+0x7c`): from the corner of that
  polygon nearest it, 5 along the sum of the *inward* normals (`0x1003decc`–`0x1003e119`), at the same
  7 m/s. A walker that has held none stays (`0x1003dec3`). **The engine** walks such a unit out of the
  footprint instead (a stand-in).

Either sets `+0x164`, and **what is asked meanwhile waits**: `SetTarget` keeps the goal and
sets `+0x54` (`0x1003bb99`), and the dropper's tail hands it back once the queues have run dry
(`0x1003cf5f`).

**A flyer leaves both** (*read* 2026-12-13). The walk out of a hole has no `CanFly` test
(`0x1003de8d`). Idle over an areal whose word is 0, with no order or a stop, it is given order
20, the escape, at the head of its list (`0x1003e15e`–`0x1003e252`); an animal never is, being
made with the order to migrate (`0x100088f0`). *Seen* in Mission 04: the helicopter is placed
at (477.9, 530.6), over areal 355, whose word is 0, and stands *[no order]* at about
(508, 492), on walkable ground, at 86 s, before the player has given it any.

A flyer has one more of its own (`0x1003eacb`). Idle under task 0 or 1 and standing on a building,
it takes the first of 20 random points on a walkable areal at 70 m to a bound of 100, the bound
5 more each round up to 700, and goes there at 12, its point 50 up from where it is. The engine
has its own escape off a building and not this walk.

**A goal in a hole.** A place of kind 8, 9 or 10 maps to no node (`0x10043220` answers 0), and
the search refuses a null start or end before anything else (`0x1002091c`, `0x1002092c`). So
`SetTarget`, which tests only the areal's word, ends up answering 0, and a walk into a tree's or
a stone's box is refused as one over a canyon is. *"Finish is inside ObstacleContour"*
(`0x10039337`) guards a state the search has already ruled out. A unit standing in one fails its
search the same way, and walks out once idle.

**When the search fails** `SetTarget` has already emptied the three queues and set `+0xb4`, and
answers 0 (`0x1003c0a7`). The walker's next takt stops the Wizard: the machine's own position +
half its velocity, at rest, a second on (`0x1003d31e`, `0x1003d7f0`). What follows is the task's:
a go fails its order (*"Target is unreachable... Fail GoOrder"*, `0x1002b631`), the capture lands
first ([31-packages](../../31-packages/evidence/tasks.md#the-capture-tick-by-tick)), and so on. The
walker does not retry. **The engine** stops the machine the same way once a walk it held is
refused, and its tasks go on as they did: no task but those that test a place first hears of it.

## Why a big flyer creeps

### A driven machine's step, and what holds a big flyer at a creep

Status: *read*, *measured*, and *seen*.

**The Wizard writes, the planner tests, and only then the step holds** (*read* 2026-12-24).
For every state step the machine's tick calls the Wizard's takt with the step's own time
(`Control.dll:0x1000c2d5`), then the planner (`0x1000c2f6`), then the step (`0x1000c38c`).
`SetTangSpeed` stores what it is handed as it stands (`0x100044d7`–`0x100044e8`), and what holds
it to the live top speed is in the step (`0x10005406` → `0x10014624`–`0x100146e8`, and again at
`0x100158f2`). So **the planner tests the velocity the Wizard asks for, not the one the
machine can do.**

- **The step's velocity is the one it finds**: held to the live top speed, then to the state's
  box, and turned into the world by the hull as it stood before the step turned it
  ([Playing a state](states.md#playing-a-state)). The step is cut by that
  velocity too, so a slow anchor's is as long as the file has it.
- **The hull the Wizard sees is the one last posed**, at the end of the last frame or the start of
  the last step (`0x100059a0`, handed on at `0x10005a85`). So at the first takt after a long
  step a hull still has the last frame's share of its turn to go, turns by it again, and
  comes back: a step or two of 250 ms before its velocity lies along it to a degree.
- **The walker has its machine's velocity from property `0x27`**, the step's own
  (`Behavior.dll:0x10014ca9`), so a unit held slow and planned again has its first point
  timed from the slow speed.

**A slow anchor lets go only of a velocity inside the fast one's box.** `r_b_07.ctl`, the L-7f's
chassis, has four states, all anchors moved by velocity (*measured*):

| state | forward, m/s | across | up | step |
|---:|---|---|---|---|
| 0 | −4 to 4 | ±0.5 | ±15 | 250 ms |
| 1, 2 | 4 to 5 | ±0.5 | ±15 | 750 ms |
| 3 | 5 to 30 | ±0.5 | ±15 | 10 ms |

The way up is 0, 1, 3 and the way down 3, 2, 0, and 1 and 2 lead to each other. Asked for more than
30 forward, 15 up or down, or half a metre a second across, none applies, and the machine keeps to
the cycle it is in: from 3 it goes on at its live top speed, 28.65 on *The Dead City*, and from the
others at 4 or 5 m/s. A flyer in the open is often asked for more. The monster, `42_mons`, rides on
its body sphere 29.7 m over the ground, where its points stand 15 over it, so each point asks it down
by 15 m in the 0.7 s it is timed at, and 20 to 30 m/s on the curve; behind its points, it is asked for
30 to 60 forward. It is held from the start of a leg until a step falls where both are inside, most
often after its walk is planned again from where it stands.

#### The second raid of C04 M02's monster

**Against the recording** (*seen*: Part 9 of the let's play, jCwaTHDE8RM; the monster's red cross on
the satellite map, four frames a second, a pixel 6.6 m, the clans' clock the video's − 74.5 s). The
second raid sets off from (599, 1449) at 5 m/s, two pixels in 3.8 s, and only then goes to 28; it
is at (248, 1120) at 936.75, creeps the first 20 m of the next leg in 4.0 s, and goes on at 28. So
**the time is lost at the ends of the legs**, in the slow anchors, and not on the way: over the
454 m between the two the recording and the engine agree within 0.3 s, even with a planner that tests
the velocity already held to the live top speed (*the held velocity*, in what follows).

| the second raid, s | recording | the planner testing the held velocity | the planner as read, six frame rates | the lean and the points as read too, the same six |
|---|---:|---:|---|---|
| the order to (248, 1120) | 31 to 33 | 38.0 | 34.0 to 37.8 | 29.7 to 33.7, and 35.5 |
| there to (249, 1079), the end of a leg and the start of the next | 6.3 | 4.2 | 4.6 to 9.3 | 6.2 to 9.0 |
| on to (291, 520) (the control) | 20.5 | 20.2 | 20.0 to 20.8, and 24.5 | 20.0 to 21.4, and 24.0, 26.0 and 33.2 |
| on to (641, 247), the ends of two legs | 31.3 | 24.4 | 29.6 to 38.4, and 43.8 | 30.8 to 34.8, and 45.6 |
| on to (880, 184) (the control) | 8.8 | 8.8 | 9.0 to 9.2 | 8.8 to 9.0 |

The three columns after the recording's are openparkan's engine; the last is how it stands, with the lean and the stones at their model's size, below. Its second raid is played with the bunker the player's and brought down by hand at 142 s, and the
monster kept whole, so that it lives to be sent again; all three alike.

*Measured on openparkan's engine*, over ten instants of the order: the first 20 m of the leg from
(248, 1120) take 1.5 to 2.0 s with the planner testing the held velocity, and 1.6 to 4.0 as read, two of the ten held at
5 m/s all the way as the recording's is
(`c04_m02s_monster_may_creep_over_the_first_twenty_metres_of_a_leg_as_the_recordings_does`).
Which draw a leg gets turns on where the steps fall against the order, so on the frame rate and the
instant, and no two raids take the same time.

**The second raid's first leg goes as the recording's, and it takes two things to do so** (*read* and
*measured* 2026-12-27, on openparkan's engine over 200 draws of the takts, the start within 3.3 m and
the instant of the order, against the recording's mark, followed at 60 frames a second and good to a
map pixel, 7.07 m). Seconds at the median, the least and the most in brackets:

| metres along, from (599, 1449) | under it | recording | the engine with neither | the points alone | the lean alone | both |
|---|---|---:|---:|---:|---:|---|
| 60 to 128 | flat ground | 3.2 | 3.4 | 3.4 | 2.9 | 2.9 |
| 128 to 173 | `s_stone_11`, a flyer's points at z 179 to 188 | 4.0 | 5.9 | 5.9 | 4.6 | 4.6 (3.6 to 6.0) |
| 173 to 217 | ground, and up to `s_stone_12` | 6.0 | 6.7 | 6.3 | 6.5 | 6.5 (4.4 to 12.2) |
| 217 to 262 | `s_stone_12`, as it is drawn | 2.5 | 2.1 | 3.1 | 3.5 | 3.6 (1.7 to 10.4) |
| 262 to 302 | past the edge one sees | **1.8** | **4.9** | **1.5** | 4.2 | **1.6** (1.4 to 7.4) |
| 302 to 440 (the control) | a hillside | 6.5 | 6.5 | 7.1 | 6.8 | 6.4 (5.7 to 8.0) |
| 60 to 440 | | **24.0** | **29.8** (27.4 to 33.1) | 27.4 | 29.0 | **25.8** (21.7 to 40.2) |

- **A flyer's points stand over a scaled stone at its model's own size** (*read*,
  [Finding the ground](ground.md#finding-the-ground)). `s_stone_12` is placed at 0.7. With the
  points over it ending where it is seen to, some 270 along, the engine's flyer dives there from z 198 to 75, 4.4 s
  between two points 20 m apart. As read they stand at 222 down to 178 from 200 to 320 along, and the
  hillside is up to 102 by then: half the drop, and in the recording's own slow stretch, 322 to 352.
- **The lean turns part of a climb into speed ahead**
  ([The lean steers](speed.md#the-lean-steers-a-driven-machine)), which is what the first stone wanted.
- **Neither alone will do.** Taken root mean square over eight marks from 128 to 440 along, no draw of the
  200 comes within 1 s of the recording with neither, one does with the points alone, none
  with the lean alone, and 51 with both, the nearest to 0.23 s. What is left of the median, 1.8 s, is
  inside the draws: one in sixteen is as quick as the recording's or quicker.
- **The game strikes the stones, and pushes the flyer off them** (*seen*). The recording's mark is 11 to
  12 m off the line from 192 to 212 along, a pixel and a half. The engine's is 3.9 off at 203 at the median, over
  8.2 on one draw in ten and 12.5 at the most, so most draws are struck less than the recording's was.

#### Its first raid

**The first raid agrees too.** From its order to (1434, 805) the recording takes 89.4 s, and the engine
78.8 to 100.4 over 16 frame rates, 87.2 on average. Without the lean and the stones' size it takes 81.4, and 73.6
with the planner testing the held velocity besides. The bunker, handed to the player, falls at 145.4 to 166.7 s, 154.8 at the median of the same 16,
and at 147.0 and 139.3 so. **The recording's falls at 155.8 s** (*seen*): its flag is on the satellite map in
the frame at 230.30 s of the video and gone from the next. All of it is the lean's: the points alone leave
it at 147.0.

- **The lean makes it slower, not quicker.** The speed ahead it adds is on top of a velocity already near
  the fast anchor's 30 m/s, and takes it over: from the order to 131 s the monster is in its slow anchors for
  15.4 s on average over the 16, and without the lean for 10.1.
- **Its creeps have a longer tail** (*measured* 2026-12-27, 200 draws of the leg from (248, 1120), of which 156 start
  short enough of it to be timed). From 146 to 600 m along, in the open, the monster takes 16.3 s at the
  median with the lean and without, and from 41 to 600 20.2, against the recording's 20.5. But 40 of the 156
  take over 22.5 s with it, and 8 without: it creeps on past the first 22 m. The recording's four seconds are
  the commoner case, and one flight does not tell how common.
- **The raid's end had nothing to find.** From 374 m off, where the engine's monster drops its first bomb,
  the recording's bunker stands 3.6 s and the engine's 3.5 to 3.8, on either engine; the monster is
  293 to 299 m off as it falls, and the engine's 290 to 315.
- **The soundtrack tells nothing.** The gun's sound, `H_fire_prifle.wav`, the bomb's, `hit_mis_metal.wav`, and
  its engine's, `eng_mis.wav`, laid against the recording from 120 to 245 s, match no instant of the raid's
  last 15 s better than one outside it, 0.07 to 0.17 of a perfect match; a door's, `f_door_move.wav`, is
  found at 0.97 in the same stretch. A sound the game moves and pitches need not match its file, so this
  does not say they are not there.

#### Mission 04's helicopter

**Mission 04's opening escape ends over a roof.** The helicopter's first escape has it 121 m up over the
Small Generator as the escape's 20 s run out. It still hangs on the roof's node 17, the last it was over
inside the generator's sphere, which has no hall-way vertex, so it is left in the air and flies on to a new
point (*read*, [31-packages](../../31-packages/evidence/tasks.md#which-node-a-flyer-is-on)). On openparkan's
engine, which hangs it so since 2026-12-28 and leans it as read, the escape is over at 41.0 to 46.5 s in all of
150 draws of the takts, 41.9 at the median (*measured*). The recording's
helicopter was over no roof: its first point lay in the open.

The two captures were timed on openparkan's engine too, before that hanging. With the lean taken out, on the
engine of 2026-12-27, the two buildings are taken 173.2 to 227.2 s after the order over 60 draws of the takts,
209.2 at the median (*measured*). From the recording's own start, one
run without the lean, the factory is taken in 85.8 s, against the recording's 89.5, and the Research Center
63.4 s after it, against 80.5: inside the 63.8 to
91.1 of the search's own draws to within half a second
([31-packages](../../31-packages/evidence/tasks.md#against-the-recording)).

**With the lean** (*measured* 2026-12-27, on openparkan's engine of that day) the T-2 has its nose down as it flies ahead, so
part of its speed comes out as climb: over 20 draws of a 242 m go it rides 4.0 m over the line of its points
at the median, 3.0 to 4.8, and without the lean within half a metre of it, and takes the same 23.0 s. The two
buildings are taken 171.9 to 299.1 s after the order over 150 draws, 211.3 at the median, against the 209.2
without it. The one escape on a recording, its first
point in the open, does not tell the two apart. From the
recording's own start, one run, the factory is taken in 85.8 s, as without the lean, against 89.5, and the
Research Center in 84.0, without the lean 63.4, against 80.5.

#### What the engine does

**The engine** runs the Wizard's takt before each state step, with the hull last
posed, plans on what it writes, velocity and spin, drops the queue where none applies, takes a step's
velocity and length as read, for a commanded machine too, and hands the walker the step's
velocity. **A machine with no box to be held in is the control**: Mission 03's transport, one
state of 250 ms, takes, in the test's one run, 90.7 s from one unloading's start to the next, and
70.7 from the end of one to the next's start, against the recording's 90.7 and 70.6
(`mission_03s_transport_round_takes_the_recordings_time`); with the lean, 90.9 and 70.4. It crosses the land between its two exits
in 12.8 to 14.5 s on 17 walks of 20 and in 15.8 to 17.6 on three, against 13.5 to 14.6
([23-economy](../../23-economy/evidence/mission-03.md#a-transports-round)).
