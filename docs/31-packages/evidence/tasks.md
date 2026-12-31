# Evidence: what a unit does, step by step

What [tasks.md](../tasks.md) rests on, under the same headings. An address with no module is `Behavior.dll`'s,
unless the passage has just named another.

## The attack, tick by tick

Status: *read*.

`M_Task_Attack` (vtable `0x10059d78`) holds its target's logic id at `+0x58`
and the id it last handed the fire control at `+0x60`. It keeps two
randomised timers: `+0x68` while **fighting** and `+0x70` while **nearing**. The
flag `+0x64` says which phase it is in. Movement is the walker's
(`MWalker::SetTarget`, `0x1003bad0`, and the walk helper `0x10001960`). Here it
is only "walk to P at speed S".

**Start** (`0x10026fd0`):

- **No weapon:** it cancels ("CANCEL IRQ: Task_Attack: weapon absent") when the
  unit's device interface `0x204` has no property 5, or has it at 0. The test is
  skipped when the task's `+0x54` is 1, which every task made from an order has
  (`0x1003441a`).
- **Timers**, in seconds, as (fixed, random):

  | unit | fighting `+0x68` | nearing `+0x70` |
  |---|---|---|
  | any, with `Behavior.ini`'s `DeterminMode` set | 10, 0 | 10, 0 |
  | an animal (type `0x20000000`) | 5, 5 | `Attack_Nearing_ChangeTrajectory` Min, Random: 4, 4 |
  | any other | 2 × `Attack_Fighting_…`: 8, 8 | 2 × `Attack_Nearing_…`: 8, 8 |

- **No target:** it takes the nearest (`0x10001120`) into `+0x58` and `+0x60`;
  still none, and the task cancels.
- **From a ruin:** a unit that stands on a building of Type `0x80002000`, `BUILDING_RUINE`, starts
  no attack on a unit that does not stand on the same one (`0x1002718f`–`0x100271fa`). A target that is
  a building passes.
- It clears `+0x5c` and `+0x78`, asks for fire mode 1 on its target and makes its first move at once
  (`0x10027241`).

**What it takes** (slot 3, `0x10026d40`): a logic id the clan's areal map holds, not the unit itself,
not of its own clan and not destroyed (owner `0xfffe`); a place, for which it takes the unit nearest
it; or no target at all. Anything else is refused.

**Each tick** (`0x10027250`):

1. **Target gone:** if the target's position cannot be had, or is exactly
   (0, 0, 0), it logs "Target .. is dead... mission accomplished" and ends.
2. **Fire control:** while nearing it asks for {2, −1, 0.5}, the nearest
   hostile contact. Otherwise it asks for {1, `+0x60`, 0.5}, its own target
   ([The fire control](reactions.md#the-fire-control)). Nearing is the flag at `+0x64`
   (`0x100272c9`), which only a unit target's move sets: **a building target is
   never neared**, since its move clears the flag (`0x1002777d`, below), so the
   fire control holds the building from the first pick on, at any distance.
   *Seen* on C03 M02 ("Let's Play - Parkan: Iron Strategy, Part 6",
   -yNnsqudMzw, 13:49.5–13:54.2): the raider ordered onto the player's Small
   Bunker lands a winged SSM on it while it still stands 292 m off. The
   building, which the radar never lists, is out of reach of mode 2.
3. **Right up to its target** (`0x10027322`–`0x10027410`): this runs only while fighting a unit that
   was in no building at the last pick (`+0x5c` clear). It needs `+0x78`, the time fighting began, to be
   set and more than 10 s past, and the unit's **last shot** not to fall in the 10 s after it. That time
   is behaviour `+0xb4`, stamped by the fire control as it lets a gun fire (`0x10025009`,
   [25-sensors](../../25-sensors/evidence.md#when-the-ai-wears-it)). The two are taken from each other
   and compared unsigned (`0x10027355`–`0x1002735f`), so a shot from before the fight, or none ever,
   passes as one late in it does. It then tries up to 25 random points
   within ±27.5 of the target in x and y, at the unit's speed (`+0x5fc`, which `0x10015400` answers) ×
   `Go_SpeedPercent`, restarts both timers and sets `+0x78` to now. So a unit that goes on firing, or
   cannot fire at all, does it every 10 s or so.
4. **Re-pick:** the task's slot 17 asks whether its timer has run out. If it
   has, slot 15, `MakeGoCommand`, re-picks. For a unit target it also
   re-picks whenever two of the walker's three queues are empty (`+0xec` and
   `+0x100`, asked by `0x1003ddc0`) and the third, the movement points left on its trajectory
   (`+0x114`, answered by `0x1003ddb0`; [24-motion](../../24-motion/evidence/driving.md#dropping-the-points-a-unit-has-passed)),
   holds fewer than 2. A walk that ends at rest has its last point three times over
   ([24-motion](../../24-motion/evidence/driving.md#a-legs-points-and-their-times)), so that is as the
   unit comes to rest, and for an animal, which ends in its stride, on its last leg. For a building
   target (id bit 31) it re-picks when the walker is idle (`0x1003dd80`) or the unit is within 5 of
   the point at behaviour `+0x170`, the walker's goal (its `+0xb8`), across the ground
   (`0x10027487`–`0x100274df`).

**Making a move** (`MakeGoCommand`, `0x10027580`). It ends the attack with a target gone, destroyed or
**become the unit's own clan's** (`0x100275c1`–`0x10027601`).

- **A building target:** it asks the target's `IMesh2` for its sphere of
  radius *r* ("Behaviour panic: Target object does not support IMesh2"
  otherwise). It tries up to 77 random points between *r* − 20 and *r* − 5
  from the centre, at the unit's speed (`+0x5fc`). On the first it may walk
  to, it clears `+0x64` and `+0x78` and restarts timer `+0x70`
  (`0x10027783`). After 77 refusals the move fails.
- **A unit target:** the fight band comes from `0x1001cc50` (0.05 and 0.1 of a
  range it takes from the gun records). **Unless the band lies within 50..100,
  it becomes 50..100** (`0x100277be`, `0x100277cf`). The low end could be 50
  only with a range of exactly 1,000, so **the band is 50..100 whatever the
  guns** (*derived*).
- **The point** (`0x10027f80`) is the target's position, less the unit-to-target
  direction × (50 + up to 50), plus the perpendicular × (−1..1) ×
  `Attack_LeftRightRange` (80). An animal goes straight at the target on 30%
  of picks (`0x100281e9`). Where the target was in a building at the last pick the
  point is another ([below](#a-target-in-a-building)).
- **The speed**, by the unit's distance **to the target itself**, across the
  ground, against `Attack_MaxFireDistance` (200, `0x10027897`), and not by its distance to the point
  (*read* 2026-12-28). The two print alike in the listing: the goal point's out block is handed over as
  `[esp + 0x5c]` with 16 bytes pushed (`0x10027836`), so it lies at `[esp + 0x4c]`, and the
  `[esp + 0x5c]` the distance is measured from after the call (`0x10027841`–`0x10027853`) is
  the target's place, copied there at `0x1002780b`. *Measured*: that stretch run in an
  emulator over 200 made-up pairs answers the way to the target each time, and on 61 of them
  the point lay on the other side of 200
  ([09-method.md](../../09-method.md#one-stack-slot-under-two-names)):

  | distance | phase | speed | timer restarted |
  |---|---|---|---|
  | under 200 | fighting | the unit's speed × (`Attack_MinAttackSpeedPercent` 0.7 + up to `Attack_DelAttackSpeedPercent` 0.3) | `+0x68`; entering it stamps `+0x78` |
  | 200 or more | nearing | the unit's speed (`0x10015400`) × `Go_SpeedPercent` (1.0) | `+0x70` |

  The walker then caps either speed at the unit's top speed ×
  `Speed_MaximumFactor` ([How a walk's speed is held](orders.md#how-a-walks-speed-is-held)).
- **The walk.** With the target in a building, the task goes in after it
  ([below](#a-target-in-a-building)). Otherwise it clears `+0x5c`, asks for mode 1 on the target, and
  walks to the point (`0x10001960`). If that walk is refused, it lets both timers run out so the
  next tick re-picks (`0x10027ee1`).

### A target in a building

Status: *read*, and *measured*.

**Where a unit stands on a building** is what `0x10028330` works out, for any object it is handed: the
72-byte record `0x10014bd0` fills for the unit's own machine
([24-motion](../../24-motion/evidence/driving.md#how-a-units-place-comes-onto-a-building)), that is its
place, its velocity (property `0x27`) and its heading, and at `+0x30` and `+0x34` a building and a
vertex. The building is the object's parent, `IGameObject` slot 3, if its logic id has bit 31 and it has
a hall way (interface `0x303`); the vertex is the one of that hall way nearest the object on the node it
stands on (`MHallWay` slot 27, [below](#the-teleport-onto-the-hall-way)), −1 where the node has none.
Both are −1 for an object on the landscape. `0x10014d70` fills the same record for an object with no
building looked for, and with the time (`0x10014ee0`, `0x10014f10`).

The attack asks it in three places:

| where | of | for |
|---|---|---|
| the start (`0x100271e1`) | the target | the ruin's test, above |
| the move (`0x1002794f`) | the target | the way in to it |
| the goal point (`0x10027ffb`) | the unit itself | whether it is in the building it has been firing on |

**The move** (`0x1002794f`–`0x10027eee`), after the point, the phase and the speed are settled and the
timer has started, for a target with a vertex:

1. It sets `+0x5c` and hands `MWalker::SetTarget` **the target's own place with that building and
   vertex**, at the speed, with −1 and 5 (`0x10027966`–`0x10027a1f`). A place with a building is walked
   to by the search over the areals and the hall ways together, and the walk ends on the vertex. So
   nothing is followed: the attacker **goes in to the point of the hall way nearest its target**, and
   each later pick sends it to wherever that is by then.
2. **Taken**, and the unit no animal (Type `0x20000000`): fire mode 1 on the target, and done
   (`0x10027a26`–`0x10027a5a`).
3. **Refused, and always for an animal** (`0x10027a5f`–`0x10027ec1`). The gates of the hall way's
   vertices refuse a unit of size class 3 or 4 all but 172 of the 1056
   ([24-motion](../../24-motion/evidence/routes.md#the-hall-way-gates-in-the-shipped-buildings)). Nobody
   follows then, and what the unit does turns on the building's clan and on a line from its own place to
   the target's, both left out of it (`IWorld` slot 12, the record `[0x40a, 0, 0, 0, 0, 8]`, as the fire
   control's own line, [29-weapons](../../29-weapons/evidence/ai-fire.md#the-line-every-gun-waits-on)):

   | the building | the line meets | its guns (`+0x60`) | it goes to |
   |---|---|---|---|
   | its own clan's | not asked | its target | a corner |
   | another clan's | nothing | its target | a corner |
   | another clan's | anything else | **the building** (`0x10027c3c`) | a corner |
   | another clan's | a face flagged `0x20`, under 20 long: leaves, or a mine's | as they were | nowhere |

   The corner is one of the building's contour (variable `0x203`), the draw taken over one less than their
   number (`0x10027ca4`, `0x10027dbf`), at the move's speed. Where that is refused too the attack ends
   ("contour unreacheble").

**Out of it again**, the next pick clears `+0x5c`, puts the guns back on the target and takes a point of
another kind once (`0x10027f8c`–`0x10028116`): the target's own place; or, with the guns on the building
and the unit not in that building, the first of 50 points about the target its walker takes, at any
bearing, twice the unit's own sphere's radius off and up to 100 more.

**How often it can come up** (*measured*). Of the 167 buildings the missions place, 160 have a hall way,
in 27 of the 29 missions; 19 are pieces of bridges, whose vertices pass a unit of any size. In 21 of the
27 there are guns, and two clans or more with units that are not neutral. Of the 142 armed units that the
missions give enemy clans, 49 are of size class 1 or 2, which may go in anywhere, and 93 of 3 or 4. 180 of
the hall-way models' 484 nodes have a vertex. No script's order names a place inside: all 70 of the
attacks they give name a target by its logic id.

**Which corners a walker takes** (*derived*). A corner lies on the outline of the hole the building cuts in the
areal map, and a goal in a hole is refused
([24-motion](../../24-motion/evidence/driving.md#walking-out)). Which side a corner falls on is the crossing test's to say
(`ArealMap.dll:0x10017b90`), and it counts an edge's end at the point's own x or y as beyond it. By that rule a
convex footprint holds those of its corners that lie on its +x side between its lowest and its highest y, and the
ground about it has the rest: run in exact arithmetic over 1,500 random convex outlines, 12,584 corners, it has no
exception. So a unit on the ground would lose its attack on a draw of one of the first and walk to any of the
others. *Not established* is whether the contour the attack draws from and the hole have their corners at the very
same figures: where they differ in the last place, rounding decides. A flyer in the open asks for no such way.

**The engine** does this since 2026-12-31, but that its map gives a corner to the ground on whichever side it lies:
*measured* on the contours of four missions (C02 M01, C02 M03, C03 M02, C04 M02; a test that is not kept), 329 of
339 corners are walkable ground to it, 9 lie on no walkable areal and 1 in a footprint. *Measured* on it as well
(`an_attacker_follows_the_hero_into_his_bunker_and_one_too_big_for_it_fires_on_the_bunker`): on *The
Dead City* (C04 M02), whose hero starts in his Small Bunker, a small flyer sent at him from 111 m off is
in by one of its doors and within 3 m of him 38 s on, and the clan's monster, of class 4, turns its guns on
the bunker.

**Named constants the attack never uses** (*derived* from the reads above):

- `Attack_MinFightDistance` (30) and `Attack_DelFightDistance` (20) are read
  (`0x1002760e`, `0x10027620`), but both branches overwrite the band before it
  is used.
- `Attack_MinNearingSpeedPercent` (0.8) and `Attack_DelNearingSpeedPercent`
  (0.2) are not read by any of the attack task's functions above. Nearing is at
  `Go_SpeedPercent`.

So **an AI attacker never holds still**. Within 200 of its target it circles a point 50–100
short of it and up to 80 aside, at 70–100% speed, picking a fresh
point every 8–16 s, and every 10 s or more it goes right up to it. The fire control shoots whenever the aim settles
([29-weapons](../../29-weapons/evidence/ai-fire.md#how-the-ai-fires)).

## The patrol, tick by tick

Status: *read*.

Order 4's task (vtable `0x10059d38`; slot 0 answers 4) guards a place, a
building or a unit. Mission scripts give it more than any other order
([How the missions use them](orders.md#how-the-missions-use-them)), and the
HQ menu's Guard gives it too. Its constants are `Behavior.dll`'s compiled
defaults (`0x10016250`), bound by name into a block at behaviour `+0x694`
(`0x10016480`) — *measured*, re-read by `openparkan verify`:

| block | constant | default |
|---|---|---:|
| `+0x00` | `Patrol_Place_SpeedPercent` | 0.8 |
| `+0x04` | `Patrol_Place_Radius` | 60 |
| `+0x08`, `+0x0c` | `Patrol_Place_ChangeTrajectoryMinDelay`, `…RandomDelay` | 20, 10 s |
| `+0x10` | `Patrol_Building_SpeedPercent` | 80 |
| `+0x14` | `Patrol_Building_Radius` | 30 |
| `+0x18`, `+0x1c` | `Patrol_Building_ChangeTrajectoryMinDelay`, `…RandomDelay` | 60, 60 s |
| `+0x20` | `Patrol_Unit_SpeedPercent` | 1.0 |
| `+0x24` | `Patrol_Unit_Radius` | 60 |
| `+0x28`, `+0x2c` | `Patrol_Unit_ChangeTrajectoryMinDelay`, `…RandomDelay` | 5, 10 s |
| `+0x30` | `Patrol_Attack_Range` | 400, never read |

### Setting the target (slot 3, `0x1002d520`)

- **A place** (`TARGET_BY_PLACE`, `0x202`) sets the place flag `+0x64` and
  copies the place, x, y and z, to `+0x88`. The radius (`+0x68`, and the same
  value at `+0x70`) is `Patrol_Place_Radius`, **unless the order's parameter is
  neither 0 nor −1**, when it is the parameter. The speed figure `+0x6c` is
  `Patrol_Place_SpeedPercent`.
- **A building** (a logic id with bit 31) sets `+0x58` and keeps the id at
  `+0x74`, with `Patrol_Building_SpeedPercent` and the same parameter rule for
  the radius. When two of the unit's own behaviour fields, `+0x18c` and
  `+0x140`, are both other than −1, it instead sets `+0x5c`
  and a speed figure of 20. `+0x140` is the building the walker's place is on
  ([24-motion](../../24-motion/evidence/driving.md#how-a-units-place-comes-onto-a-building)) and `+0x18c` the one
  its goal is on ([27-ownership](../../27-ownership/evidence.md)). This page calls that the patrol inside a building,
  a *guess* from what its takt does.
- **A unit** (any other logic id) sets `+0x60`, keeps the id at `+0x94`, with
  `Patrol_Unit_Radius` (or the parameter) and `Patrol_Unit_SpeedPercent`.
- Any other target kind logs *"\*\*\* Task_Patrol has incorrect target"* and is
  refused.

### The loop of points (`0x1002dd90`)

The start (slot 6, `0x1002d7c0`) arms three randomised timers, (fixed, random)
seconds: `+0xbc` from the building delays, `+0xc4` from the unit delays and
`+0xcc` from the place delays, or 20/0, 10/0 and 10/0 while `DeterminMode`
(`0x10066bc0`, `Behavior.ini`, 0 as shipped) is set. It then draws the loop,
and a draw that fails fails the start. Unless the patrol is inside a
building, it walks to the loop's first point at the unit's speed (`+0x5fc`) ×
the speed figure (`0x10001960`), and asks the fire control for mode 2, the
nearest hostile contact ([The fire control](reactions.md#the-fire-control)).

The draw, by target, into a list of 12-byte points (`+0xa4`, index `+0xb8`
set to 0):

| target | how many points | where | timer restarted |
|---|---|---|---|
| a place | **15 + (16-bit random % 5)**, 15–19 (`0x1002de5f`) | the place ± radius on x and y, each `rand()`/32767 × 2 − 1 | `+0xcc` |
| a unit | **3 + (random % 5)**, 3–7 (`0x1002e246`) | the unit's position ± radius | `+0xc4` |
| a building | one per vertex of its contour (property `0x203`) | each vertex pushed out from the contour's centroid by `Patrol_Building_Radius`, 30 — the block's constant, not the order's radius (`0x1002e105`) | `+0xbc` |

- **A place or unit point** is tried up to 350 times (`0x1002df68`,
  `0x1002e354`). It must lie inside the map's box less 100 on every side
  (`0x100595bc`), and, unless the chassis profile's `CanFly` is set, on an areal
  the system areal map calls usable. The last try is kept even when none
  passes, so these draws never fail: the point stored (`0x1002df74`) is the last
  try's, inside the box or not.
- **A loop with no usable point** (*read*, and *derived*). The walker refuses each
  such point, off every walkable areal, and empties its queues
  ([24-motion](../../24-motion/evidence/routes.md#the-global-path)); the next
  takt finds it idle and moves on to the next (step 4 below), which it refuses
  too. So a patrol about a place with no usable ground within its radius holds
  the unit where it stands, a refused point a takt, and its timer's fresh loop
  does the same; the task never ends. Of `c2m3e`'s three `PBM_PLACE_PROTECT`
  places on *The Lost Key*, (265, 1540) is such a place: *measured*, 0 of the 441
  points of a 15 m grid over the square of half-width 150 about it lie on a
  walkable areal of KM_5, its centre included.
- **A unit patrol** fails, logging *"Unit has been destroyed... PatrolUnit
  failed"*, when the areal map no longer holds the unit or it is not of the
  patroller's own clan — **Guard works only on one's own clan's units**.
- **A building patrol** fails when the building is gone (*"Building has been
  destroyed... PatrolBuilding failed"*) or has no contour.
- The 16-bit random is the pair of words at `0x10066bfc`: x ← (2x) xor y, then
  y ← (y ≫ 1) xor x, and y is the result. Both start from the processor's clock
  (`0x10014524`, `NGI32.dll`'s `ngiGetClocks`), so no two runs draw alike. The
  module's other source is its C runtime's `rand()` (`0x1004ce3c`), called from 66
  places: its state, `0x10063c1c`, starts at 1 and only `rand` itself touches it.

### Each tick (slot 7, `0x1002d900`)

1. **A small unit guarding another clan's building** (size class 2 at most) ends the patrol
   (`0x1002d92a`–`0x1002db7f`), after queuing a capture, the escape and the patrol again where the
   patrol is its only order ([Guard](orders.md#guard)).
2. **Inside a building** (`+0x5c`): ask for fire mode 2, clear the walker, and
   stay.
3. **The timer** of the target's kind (`+0xc4`, `+0xcc` or `+0xbc`), while
   `DeterminMode` is 0: when it has run out, draw a new loop and walk to its
   first point (a failed draw ends the task).
4. **Otherwise, the next point**: a place or unit patrol moves on when the
   walker is idle (`0x1003dd80`); a building patrol a little sooner, when the walker's
   first two queues are empty (`0x1003ddc0`) and fewer than 2 movement points are left
   (`0x1003ddb0`), as in the attack's re-pick. The index becomes
   (index + 1) % count (`0x1002dcdf`), and `MWalker::SetTarget` is handed the
   point at the unit's speed × the speed figure, with 0, −1 and 5.

**It never ends on its own.** Only the capture branch, a failed draw, or an
order that replaces it takes a patrol off the stack. The speed figures are held
by the walker ([How a walk's speed is held](orders.md#how-a-walks-speed-is-held)):
0.8 of top speed for a place, full speed for a unit, and full speed for a
building's 80.

### What it scores (slot 13, `0x1002d390`) and lets through (slot 12, `0x1002d250`)

**The score.** For each hostile contact the engagement asks the patrol
(`0x10017e70`). It scores 0 unless the contact lies **within the radius of the
patrol's centre**, across the ground and strictly inside (`0x1002d4a1`). The
centre is the place, the building's position, or the unit's position with the
distance × 0.7 (`0x10059968`). Inside, the score is the default's formula:

    (2 − (a + 1) ÷ (b + 1)) × (c × b + 10) ÷ (d + 10)

where *d* is that distance and *a*, *b*, *c* are the clan areal map's record
of the contact at `+0x20`, `+0x18` and `+0x1c` (slot 9, `ArealMap.dll:0x10001ab0`):
the life the contact has **left**, the life it would have **whole**, and its
guns' rate, all cached by the refresh at `0x10006fdf`
([15-behaviour](../../15-behaviour/evidence/planner.md#what-a-strength-is)). So
`2 − (a + 1) ÷ (b + 1)` is 1 against an untouched target and rises towards 2 as
it is shot apart, and `c × b + 10` is how much gun a whole one brings: a patrol
takes up the wounded and the dangerous first. The default score (`0x10001010`), which most tasks keep, measures
*d* from the unit itself and cuts off at 500. **So a patrolling unit takes up
an engagement only against what comes inside its patrol ground**: a place
patrol of radius 60 ignores a hostile 61 m from its place, however close to the
unit on its way there. Its fire control still shoots at the nearest hostile
within 500 all along.

**The priority** is 1 for every reason but refit (3) and 4, which take the
base's (`0x100018a0`). Beside it the patrol hands the new attack a **limit**
(jump table `0x1002d374`):

| patrol | reasons 0 (engage) and 1 (retaliate) | reasons 2 and 5 (call for help) |
|---|---|---|
| a place | a circle about the place, radius + 60 (`0x10059a68`) | the same |
| a building | within radius + 80 of the building (`0x10059a8c`) | the same |
| a unit | within radius + 60 of the unit | within radius × 1.3 + 78 of it (`0x10059a98`, `0x10059a94`) |
| inside a building | none | none |

## Where a search looks

Status: *read*, and *measured*.

**What the clan knows.** Enemy and building candidates come from the clan's
**areal map**, not from the unit's own radar list (`0x10015260`,
`0x10015310`). That map keeps, for each areal, a snapshot of the units and
buildings in it: logic id, Type and clan. Two things refresh a snapshot from
the game's system map, and each stamps it with the time
(`ArealMap.dll:0x10001840`):
- **The clan's own tick refreshes every areal** (*read*). The clan's SuperAI
  creates the map (`ai.dll:0x10005cb0`, `CreateArealMap`) and sends it message 1
  on each of its takts (`0x10001780`). On message 1 the map
  (`ArealMap.dll:0x10001370`) runs a timer and, whenever it fires, refreshes all
  its areals in turn. The constructor (`0x10001010`) sets the timer's words to
  46 and 46 and its next time to 0 (`0x1002d570`: next = now + 46 × 64 ms + a
  random byte × 46 × 64 / 256). So the first tick refreshes everything, and
  then every **2.9 to 5.9 s**.
- Every 2.0–4.9 s each unit's radar module reports its position and radar range
  ([25-sensors](../../25-sensors/)), and the map refreshes the areals within that
  range at once (`0x10001ec0`, `0x10001dd0`).

So **a clan's map holds the whole map from its first tick**, at most about
5.9 s old, and sooner near its radars. The collectors never read the stamp:
a search trusts any snapshot until the next refresh replaces it.

**The plan runs in this order** (`0x100306f0`), and the first that finds
something is taken:

| mode | candidates | pick |
|---|---|---|
| minerals | the map's mineral lodes not yet found | nearest |
| capture | the clan's known buildings of the mask, not its own, not under construction, no main teleport or bridge | nearest across the ground, a generator at half distance |
| capture, nothing found | the clan's known hostile warriors, builders and transports within 300 | a point away from them (below) |
| enemies | the clan's known hostile warriors, builders and transports within 3,000 | nearest the walker accepts |
| nothing found in any | — | a random point on the map |

**Hostile** is the behaviour's own test (`0x1000d460`): not the unit's clan; for
a neutral clan's unit nothing is hostile, for a nature clan's everything is;
otherwise the clans' relation ([25-sensors](../../25-sensors/)). **HQs and heroes
are never hunted**: the mask `0x100e000` holds transports, builders and
warriors only (*measured* against `varset.var`'s robot types).

**Roaming.** With nothing to go for, the unit tries up to 150 random points at
least 100 inside the map's bounds, and walks to the first that lies in a usable
areal (`0x10030ed2`). A usable areal is a walkable one: the test reads its
record's first flag word (`0x10030fc4`,
[24-motion](../../24-motion/evidence/routes.md#the-global-path)). It moves at its speed × `Go_SpeedPercent`, 1.0, in every
mode. **With none of the 150 usable, it walks to the last one tried all the
same** (*read*): the loop runs out at `0x10030fcc` into the go at `0x10030fff`,
whose answer the plan does not check (it answers 1, `0x10031007`). The walker
refuses a point off every walkable areal and empties its queues
([24-motion](../../24-motion/evidence/routes.md#the-global-path)), so the unit
holds where it is, and the plan, run again as the walker is idle, roams again.

**The capturer's retreat, as read** (`0x10030afb`–`0x10030d20`). It runs for a
search by type with nothing to take: `+0x5c` set, `+0x60` clear, `+0x6c` −1. Of
the warriors, builders and transports the clan's areal map knows (`0x10015310`,
mask `0x100e000`), it skips its own clan's and any the behaviour does not call
hostile (slot 52), and of those within 300 across the ground (`0x10030c0a`) sums
the offsets from each to itself. It takes that sum's direction across the ground
(`0x10021070`, zero where the offsets cancel or none is near) and tries the
points 50, 53, 56 … 299 times it (`0x10030c7e`–`0x10030d18`), walking to the
first on a usable areal (`0x10030ec1` → `0x10030fd8`). The point is **not added
to the unit's position**. *Measured:* every map's navigation mesh starts at
(0, 0), 33 of 33. So the point lies within 300 of the map's corner, or off the
map. Of 360 directions × 84 distances, the points on a walkable areal are 1300 of
30240 on KM_14, 140 on KM_5 (*The Lost Key*), 111 on ILKON, 102 on 41, 5 on
Net_2_01 and Net_4_02, 2 on KM_2, and none on the other 26 maps; the corner
itself, which a zero direction tries 84 times, is walkable on KM_14 alone. With
no usable point the unit roams. That this is a slip in the game's code rather
than a design is a *guess*.

## The capture, tick by tick

Status: *read*, *measured* and *seen*.

What a small warbot does between its order and the building turning, as the
search task (vtable `0x10059cf8`) runs it. *Teleport*, the fourth training
mission, is the example: the player's Tiny Helicopter `tut4_f1` (`R_T_02`,
size `t`) takes the neutral Large Factory `lplant01` and Research Center
`einst01` from command mode.

### The orders that start it

Status: *read*.

- **A click on the building.** With every selected unit of size class 1 or 2,
  a left click on a building of another clan is pick kind 4. The cursor over it
  is `CAPTURE`. With no pick pending, the click is the dispatcher's case 6:
  `SEARCH`, target `0x201` with the building's logic id, parameter
  `0x8017365e` ([42-selection](../../42-selection/evidence.md#a-left-click-in-the-world)).
- **Search and capture** from the HQ menu is case 3: `SEARCH`, target `0x203`,
  parameter `0x8017365e`. The row is offered when the first selected unit's
  `+0x30` is 1 or 2 ([41-commander](../../41-commander/evidence.md#which-rows-it-offers)).
- **A script's** `ORDER_ROBOT_CAPTURE` builds the same task
  ([The orders](orders.md#the-orders)).

Both menu paths read *searching* on the status line, since the head order is 5.

### Setting the target (slot 3, `0x10030110`)

Status: *read*.

It clears the four mode words: `+0x58` minerals, `+0x5c` capture, `+0x60` one
building, `+0x64` enemies. It sets the rescan timer `+0x74` to 15 s plus up to
15 s. Then it switches on the target's kind:

| target | what must hold | what it sets |
|---|---|---|
| `0x201`, a logic id | the id has the top bit, a building's; the unit's variable `0x201`, its size class, is at most 2; the system areal map (behaviour `+0x48`, slot 21) knows the id; the building's clan is not the unit's; its Type is not `0x80000200` | `+0x5c`, `+0x6c` the id, `+0x60` |
| `0x203`, by type, a mask with `0x10000000` | — | `+0x58` |
| `0x203`, a mask with the top bit | size class at most 2 | `+0x5c`, and the timer to 3 s plus up to 3 s |
| `0x204` | — | `+0x64` |

Anything else, or a failed test, refuses the order. The mask is not kept: the
capture plan pushes its own `0x8017365e` (`0x10030806`).

**The start** (slot 6, `0x10030280`) asks the fire control for mode 2 and sets
the **landing flag** `+0x7c`. The flag is 0 when the chassis profile has
`CanFly` (`0x10014670`, `+0xc`) and 1 otherwise. Then it plans.

### The plan (slot 15, `0x100306f0`)

Status: *read*.

1. **The building.** A search by type picks the nearest known building
   ([What each package does](orders.md#what-each-package-does)) into `+0x6c`. A
   single building keeps the one it was given.
2. **With a building, for a unit that cannot fly or whose landing flag is
   set** (`0x1003091b`), it walks in: `0x10001ab0` with the id, the place
   flag `0x40` and the unit's speed (`+0x5fc`) × `Go_SpeedPercent`.
   `MakeInsideDest` (`0x10001270`) makes the goal:
   - the building, by the clan areal map's slot 7, must be finished (its
     variable `0x202` not above 0, else *"Making Go Inside Non-complete
     Building"*);
   - the unit's size class must be at most 2 (*"TypedSizes missmached"*);
   - the building's hall way (interface `0x303`) must hold a vertex with bit
     `0x40`, the pod (slot 13, `GetBestVertexOfType`, `ArealMap.dll:0x1000a7e0`).

   The goal is that vertex's position carried into the world through its
   node (slot 5, `0x1000a760`). The walker is given the goal with −1 and 5
   (`MWalker::SetTarget`). If it accepts, the plan sets the landing flag and
   ends.
3. **For a flyer with the landing flag clear, or a flyer whose walk in was
   refused** (`0x1003096a`), it clears the flag and lands first:
   - of the building's **contour**, variable `0x203` (below), it takes the
     vertex nearest the unit across the ground (`0x10020f70`);
   - it counts only a vertex on an areal whose record's `+0x20` word is not 0.
     The areal is the system areal map's slot 7 at the point, and the record
     its slot 6. This is the same first flag word that a non-flyer's valid
     place needs ([42-selection](../../42-selection/evidence.md#a-valid-place));
   - it goes there (`0x10001960`) at the same speed, with −1 and 5.
4. **Otherwise** the plan falls through to the retreat and to roaming
   ([Where a search looks](#where-a-search-looks)).

**The contour** (`0x1000a611`, variable `0x203` of the building's behaviour) is:
- **a standing building's** (`+0x968` = 1): `IBasement` slot 3, the `.bas`
  **outer ring** placed in the world ([03-terrain](../../03-terrain/)). It must
  be one ring: *"Behaviour panic: Building has %d contours"*. Interface `0x11`
  is `IBasement` (`Terrain.dll:0x10057cb9`, `CBuilding` + 4).
- **while its construction sphere runs** (`+0x968` = 2, which the sphere task
  writes at `0x10031342` and `0x10031746`, and back to 1 after): eight points,
  at angles 0, π/4, …, on a circle about the sphere that `IBuilding` slot 15
  gives. The radius is that sphere's ÷ cos(π/8) + 20. Only x and y are written.
- **nothing** for any other object.

### Each tick (slot 7, `0x10030300`)

Status: *read*.

1. **The building's clan.** With a building picked, it looks the building up
   by id in the system areal map. If the building is gone or has become the
   unit's clan's, a single building **ends the task** (`0x10030362`, returning
   0) and a search by type plans again (`0x1003036b`), **the landing flag as it
   stands** (*read* 2026-12-13). So a flyer that has just taken a building from its pod,
   its flag set since it walked in, walks from there into the next with no landing
   between. If it is still another clan's, it goes
   straight to step 3: no timed rescan.
2. **With nothing picked**, the rescan timer plans again when it fires.
3. **The walker busy**: *"We are moving..."*, and the task goes on.
4. **The walker idle, the landing flag clear** — a flyer at its corner: it
   sets the flag and plans (`0x10030412`). The next plan walks it in.
5. **The walker idle, the flag set**: if the building (clan areal map, slot 7)
   is now the unit's clan's, it logs *"Building [..] captured"*. A single
   building ends. A search by type forgets the building, resets the landing
   flag from `CanFly` (`0x100304c0`–`0x100304d4`) and plans the next one. If the building
   is not yet the unit's clan's, it plans again. **The reset is not reached after a
   capture**: step 1 asks the system map about the same building first in the same takt, and
   the clan's own map is never ahead of it (*derived*).

   So a unit waiting on the pod for it to open plans again each tick, and each
   plan hands the walker the pod again.

**Nothing times a walk in out** (*read*, and *measured* on openparkan's engine
2026-12-18). Of the five steps only a capture, the building's loss and a refused walk end
the landing (`0x10030362`, `0x1003098b`); a walk that does not get there leaves the unit
in step 3 while its walker is busy and back in step 5's plan while it is idle. So a unit
whose way onto the pod is stood in keeps its landing flag for as long as it is stood in
(`behaviour::tests::a_landing_walk_in_that_never_gets_there_is_never_timed_out`, ten
minutes of takts six metres short of the pod).

**Measured on generator 14 of *The Dead City*** (C04 M02).
Generator 14 stands 479 from clan 2's centre, the farthest of its buildings inside its
range of 600, so its base radius is 579, and the hero on the pod is inside function 47's 80
past it ([15-behaviour](../../15-behaviour/evidence/functions.md#the-base-radius)).
*Measured on openparkan's engine* 2026-12-18, on medium, the generator taken
1.3 s into the run: clan 2's first takt defends its base against the hero, its factory's one
free bot goes to the best combat design, an `AI_LS_21`, out 67 s after the take and at him
from 73 s to the end, and the capture's own want, the fastest, gets a paid build of 15.1 ore the clan
has none of: no capturer comes in 700 s, and the generator stays the player's
(`c04_m02s_enemy_defends_its_base_against_the_hero_on_the_generators_pod_and_sends_no_capturer`).
Sent back to his start after each take, he takes it once in 1,601 s, the first takt having
seen him on the pod. Stood on it only straight after a clan 2 takt and off it before the
next, he takes it 8 times from 1 to 274 s, 30 to 54 s apart, clan 2's flyer taking it back
between, and not again to 1,601 s, a base defence against him standing for 226 s of the run.

**Sixty-six metres out is a landing corner** (*measured* 2026-12-18 on openparkan's engine).
Generator 14's contour is its `.bas` outer ring, twelve corners, every one on a usable areal: they
stand **58.1 to 62.7 m** across the ground from the generator's centre and 52.9 to 70.1 from its
pod. So a capturer 66 m out is at the corner it lands at, and not part way in. The walk in is no refusal
from any of them: on the hard
level, 150 s in, two of clan 2's SFW Warriors set at each corner 15 m over the ground find a way
into the generator's hall way from all twelve, of 17 to 23 places.

**How long a landing lasts** (*measured on openparkan's engine*). The mission was played to its win twice, on
medium: the research centre from the bunker's view, the hero to the
ruins and the generator, clan 2's capturers hunted down after each take until the arc puts him
down.

- **2026-12-18**, won 1,543 s in, every capture search's landing timed tick by tick: four landings, of
  25 s (the player's own flyer on the research centre), 48 s (clan 2's, on generator 14), one under
  20 s and one 5 s old at the win; none stood landing longer.
- **2026-12-20**, in release as the winnable tests are, on the engine with the
  local path run as read ([24-motion](../../24-motion/evidence/routes.md#the-local-path)), every robot's landing timed
  from the tick its capture search sets the flag to the tick it clears it: won at 1,613 s, the hero
  held up at the arc once, at 1,007 s, with a generator retaken on his way. Five landings, of 25.9 s (from
  103 s, at (737, 922)), 27.9 s (632 s, (265, 1480)), 49.5 s (816 s, (1315, 668)), 8.6 s (1,318 s,
  (1015, 680)) and 18.3 s (1,350 s, (922, 1279)), and none still landing at the win; the play
  peaked at 1.0 GB (a test that is not kept).

### What fires it, and what follows

Status: *read*, and *derived*.

- **The pod.** The building's computer fires when the unit's bounding-sphere
  centre stands in its zone
  ([27-ownership](../../27-ownership/evidence.md#capture)).
- **A flyer is in the zone too.** The one state of `r_t_02`, `r_l_02` and
  `r_b_02` (mode `0x150c1`, *measured*) lacks `0x8000000`. So the ground
  contact places a flyer on the face under it, and makes it that face's
  object's child, as it does a walker, once its sphere is inside the building's
  ([24-motion](../../24-motion/evidence/ground.md#finding-the-ground), step 7). That a
  flyer over the pod's floor is a building child the zone test sees is
  *derived*.
- **The capture.** The callback changes the owner. When the player's clan
  gains the building, the callback shows 5039 and plays the voice
  ([27-ownership](../../27-ownership/evidence.md#capture)). This happens for an AI
  unit of the player's clan as for the hero.
- **A single building ends the task.** The unit, idle on the building, gets
  the unit takt's escape: no target, replacing ([The escape](#the-escape)).
  The escape's start (`0x1002ba50`) never asks the chassis profile. A flyer's
  points must lie on usable areals, as a walker's do.
- **A search by type goes on.** It plans the next building from the pod,
  gets no escape, and roams once nothing is left.

### For an engine

1. **Orders.**
   - A click on another clan's building, with only small units selected: a
     search on that building.
   - Search and capture: a search by type.
2. **A flyer lands first**, but not between two buildings of one search by type
   ([above](#each-tick-slot-7-0x10030300)). Take the building's `.bas` outer ring in the world.
   Keep the vertices on areals whose first flag word is set. Fly to the one
   nearest across the ground. The ring is a hole of the areals. A flyer that comes to rest just
   inside it walks out before it is sent on, as Mission 04's does
   ([The stop at the corner](#the-stop-at-the-corner)).
3. **Then walk in.** Once there, or at once for a walker, go to the pod vertex
   (hall-way bit `0x40`) at speed × `Go_SpeedPercent`, by the way
   the walker's own search gives, over the areals and the hall way together
   ([24-motion](../../24-motion/evidence/driving.md#how-a-walk-joins-a-hall-way)).
4. **The capture.** The building fires as for the hero: change the clan, and
   show 5039 and play the voice when the player's clan gains it.
5. **After.** A single building ends and the unit escapes. A search by type
   takes the next building from where it stands, and roams once none is left.

## Mission 04's two captures

Status: *measured*, *seen* and *derived*.

### What the search picks

Status: *measured*.

With the helicopter at its start (477.9, 530.6), on areal 355, whose flag word
is 0:

| building | across the ground | picked? |
|---|---:|---|
| Large Factory `lplant01` (`fr_b_plant`), neutral | 549.1 | **first** |
| Research Center `einst01` (`fr_e_inst`), neutral | 591.3 | second |
| main teleport `mtp_m_n1`, neutral | 998.6 | never: the plan skips it |
| generator `gener01` | 122.0 | never: the player's |

**So nobody is sent to take the Teleport, and nobody on the ground could go**
(*read*, and *measured* 2026-12-13). Its last objective is the player's own:
- Search and capture skips it, and Capture building refuses it
  ([What each package does](orders.md#what-each-package-does)).
- **The mission's three levels are three pieces of the navigation map.** The
  areal map has no way between the HQ's valley, the middle plateau with the
  factory and the research centre, and the Teleport's plateau, in either
  direction. From (890, 1000) a walker has a way to 94 of the 180 walkable points of
  a 40 m grid, none of them higher than 59; the Teleport's plateau is at 100.
- With both buildings taken, a unit on Search and capture therefore roams the
  middle plateau: it draws a new random point every 3 to 6 s, as its rescan
  timer fires, and turns back and forth between them.
- **The keys ask the map nothing**, so a machine driven by hand climbs whatever
  its chassis does ([24-motion](../../24-motion/evidence/ground.md#ground-and-slope)),
  as the recording's hero walks up from the research centre. And a flyer sent to
  the plateau with Route flies there: it only may not land on the pod by itself.

**The factory.**
- Its outer ring, placed at rotation −0.616, has 14 vertices, all on areals
  whose word is 1.
- The nearest to the start is vertex 9 at (734.3, 892.0), 443.1 away. Vertex 8,
  at 445.1, is next.
- Its pod is hall-way vertex 31, at (750.02, 950.70, 41.5).
- Three of its nine exits reach the pod along the hall way: 67 at
  (733.1, 1022.2) by 115.5, 68 by 161.4, and 69 by 170.3.

**The research centre**, planned from the factory's pod:
- Its ring has 9 vertices, all on areals whose word is 1.
- The nearest is vertex 8, the ring's last, at (881.8, 900.3), 141.1 away.
  Vertex 7, at (897.4, 922.7), is 150.0 away.
- Its pod is vertex 0, at (950.71, 869.39, 65.65).
- Its three exits all reach the pod: 19 by 92.3, 21 by 108.9, and 23 by 108.8.
  Exit 23 is at (877.1, 920.9).
- Route 2 of the mission holds the research centre and vertex 8. Its script
  shows `T04_H02` once the helicopter (id 3) or the hero (id 2) is reported
  inside it (function 32, [15-behaviour](../../15-behaviour/)).

### Against the recording

Status: *seen*.

The recording of *Teleport*, 960 × 720. Its map positions are read at one
layout unit of the commander's map, 6.6 m on `Tut_4` (side 1697), and are good
to about ±13 m.

- **84–86 s, the Battle units page.**
  - The HQ, *LWC-1 Comm. Center*, is offered Standby, Route, Seek and destroy,
    Guard and Refit.
  - The *TFW-2 Warrior* is offered the same, plus Search and capture.
  - At 86 s, after a click on that row, the helicopter's line reads
    *searching*.
  - The HQ reads *standing* from 88.5 s and *patrolling* from 92.5 s, after a
    click on the Small Generator on the map, and so until the player boards it
    ([40-command-mode](../../40-command-mode/evidence.md#a-take-empties-the-order-list)).
- **Its opening escape is short** (*seen* 2026-12-24). The target panel, on the helicopter from
  76.4 to 78.2 s, reads *"TFW-2 Warrior [escaping]"*, and its distance climbs from 44 to 69 m. On the
  map its mark is at rest at about (508, 492) from 81 s, and the page reads *[no order]* at about 85 s.
  Play began at about 69.5 s. So **(508, 492) is where its escape ended**, 49 m from the mission
  file's (477.9, 530.6): it drew a point in the open and was there in under 12 s. The engine's draws
  (488, 415), over the Small Generator, each time: one draw of many.
- **The flight** (the helicopter's mark on the commander's map).
  - It passes (638, 729) at 112 s, (683, 800) at 120 s and (736, 888) at 128 s.
  - At 136 s it is at (722, 888), 13 m from the factory's vertex 9 at (734, 892).
  - It passes (692, 986) at 144 s and (727, 1025) at 152 s, by exit 67.
  - At 156 s it is at (758, 994), inside.
  - It averaged about 10 m/s to the corner.
- **175.5 s, the factory turns.**
  - The message box reads *"from: System / Building is captured"*.
  - At 176.0 s, `T04_I03` follows.
  - Between 175.0 and 175.5 s the factory's map icon turns from grey to light
    blue.
- **The research centre.**
  - At 237 s, `T04_H02` shows: route 2.
  - At 256 s, *"Building is captured"*, then `T04_I04` at 258 s.
  - **On the way there it never goes to the corner** (*seen* 2026-12-13, the mark on the
    cockpit's map every 4 s). It comes out of the factory at (805, 942) at 200 s, by exit 69,
    goes round by (743, 818) at 212 s and (768, 760) at 216 s, and comes to (939, 771) at
    232 s, outside exit 21 at (942.9, 779.9), and in. The corner a landing would take is
    vertex 8, at (881.8, 900.3).
- **After the last capture**, the helicopter's cross is at (959, 995) at
  282 s and (787, 926) at 302 s. It then holds at about (715, 847) from 325 s
  to 402 s.
  - **At 285.7 s the player opens its order menu** from the wingman panel, and it closes at
    286.4 s. Which row was pressed is not seen.
  - It turns for the factory at once, stands at (786, 912) from 299 to 303 s, at exit 76, is at
    (742, 948) from 311 to 313 s, the ground-level dock, vertex 72 at (742.6, 940.3), comes out by
    (703, 899), exit 70, at 319 s, and stops.

So the plan's order (factory, then research centre) and the first landing corner
agree with the recording.

### The pace

*Measured* on openparkan's engine, `aee5268`, 2026-12-15, with the walker's points and times as read: 8 draws
from where the recording's helicopter stands as it is ordered, (508, 492), 6 from points 12 m off it each
way, and the install test's own run.

| leg | the recording | the engine |
|---|---:|---:|
| order to the corner | 42 s | 39.6–41.9 s |
| order to the factory taken, walking out at the corner | 89.5 s | 89.3–92.8 s, 11 of 15 |
| the same, at rest outside the ring | | 81.1–83.5 s, 4 of 15 |
| on to the research centre taken | 80.5 s | 71.8–81.9 s, 7 runs |

### The stop at the corner

**What holds it at the corner is the walk out of the factory's hole** (*seen*, and *measured*
2026-12-15). A corner of the ring is on the edge of the hole the ring cuts. A unit that comes to
rest on the inside of it is idle in a hole of the areals. It must walk out first, 5 along the sum
of the corner's two outward normals at 7 m/s ([24-motion](../../24-motion/evidence/driving.md#walking-out)).
Then the capture can send it on. At vertex 9 those normals sum to a bearing of 193°.

- **The recording**, ten frames a second over the commander's map from 126 to 140 s. The
  helicopter's heading is read from the white line along its mark, to about 15°, and its place to
  4.4 m, one pixel of the 960 × 720 video:

  | seconds | where | heading |
  |---|---|---|
  | 128.0 to 129.0 | comes to rest at about (736, 897), a pixel inside the ring at the corner | 20° to 30°, the way it came |
  | 129.1 to 131.5 | turns clockwise where it is, through east at 129.5 s | to about 200° |
  | 131.5 to 135.3 | moves a pixel or two south-west, to about (727, 879) by 132.5 s | 165° to 200° |
  | 135.3 to 136.5 | turns on through west | to about 315° |
  | from 136.5 | sets off north-west at about 12 m/s, past (700, 910) at 138 s | 315° and round |

  It turns toward the corner's outward normals, goes a few metres along them, and turns back
  past its first heading to the way round the factory's west side.
- **The engine** (`aee5268`), followed every 0.1 s from (508, 492), does the same. It reaches the
  corner 40.8 s after the order and overshoots 1.6 m into the ring as it stops. It comes to rest
  0.2 m inside, at (734.45, 892.24). From 43.1 s it walks out, turning from 84° to 197°, and comes
  to rest 9.4 m on at (732.19, 883.08) at 46 s. At 46.5 s the landing flag is set and it plans. It
  turns on the spot from 143° to 291° between 47.9 and 49.5 s and sets off north-west at 315° from
  50 s. In each of 8 draws from there it is at rest inside the ring and walks out, from
  42.7–43.3 s to 46.3–47.1 s. It is 15 m from the corner 51.8 to 54.1 s after the order. The
  recording's is 15 m off at about 138 s, 52 s after the order.
- **Which side of the ring it stops on is a matter of the last metre.** It comes to rest 0.2 m
  inside. Of six starts 12 m off the recording's, it stops inside from two, 12 m north and 12 m
  north-west of it. From the other four it is at rest outside and does not walk out. It is 15 m
  off the corner 43.9 to 46.1 s after the order and takes the factory 81.1 to 83.5 s after it.
  The recording's start is good to about ±13 m. That the game's helicopter comes to rest inside
  from every start near it is not established. The one recording shows that it did, and the walk
  out it then made.
- **The walk out is what lets it go on.** The install test that times the capture pins it from
  the recording's start
  (`mission_04s_helicopter_lands_by_the_factory_and_goes_from_its_pod_straight_into_the_research_centre`).
  With the walk out of a hole taken from the engine, the helicopter at rest inside the ring never
  plans its way in, and the factory is not taken in 180 s. Taken from the idle check alone it
  changes nothing: the capture's walk in, planned from the hole, is refused, and the refusal walks
  it out as well, as the read has a unit standing in one do
  ([24-motion](../../24-motion/evidence/driving.md#walking-out)).

### What holds it at the end

**Having nothing left to do** (*derived*). Of the orders the menu
offered only a refit does what it did. On the engine, sent from (910, 1026), where it was at 286 s,
*Refit* brings it to exit 76 and leaves it standing with no order in 5 of 5 draws, within 120 m of
the dock; *Search and capture* and *Seek and destroy* are still roaming at 402 s in 5 of 5 each. A refit that is over walks off
to a point within 100 of the unit on each axis
([27-ownership](../../27-ownership/evidence.md#which-dock-a-refit-picks)) and ends, and the
unit stands there until it is given another.

## Mineral lodes

Status: *read*, and *measured*.

**The lodes are the mission's own records**, a list in the trailer of the mission's file
([04-missions.md](../../04-missions.md)) (*read*).
- **Loading.** `MisLoad.dll`'s reader (`0x10001b10`) reads the objects and the
  trailer. When the word before the object count (10 in every mission) is 5 or
  more, the trailer ends with a count and that many 28-byte records. The reader
  puts them at the mission's `+0x10`/`+0x14`, starting each at type
  `0x10001000`.
  `IMission` slots 12 and 13 (`0x10001520`, `0x10001530`) hand them out.
- **Into the map.** `iron3d.dll:0x10081880` copies them into the system areal
  map's list with `SetMineralLode` (`ArealMap.dll:0x10021db0`); a saved game
  restores the same list from its file (`0x10081750`).

A lode as the game keeps it, 24 bytes:

| offset | from the file record | what |
|---:|---|---|
| `+0x00`, `+0x04` | x, y | where it lies |
| `+0x08` | — (0) | the file's z is not copied |
| `+0x0c` | the first word | **found**: a search skips a lode whose word is set |
| `+0x10` | — (`0x10001000`) | the file's type word is not copied |
| `+0x14` | the third word, a float | **amount** |

The file's fourth word, a float, is not copied either.

What uses them (*read*):
- **Search minerals** walks to the nearest lode not found and, within 10, marks
  it found.
- **A mine** (`M_Task_Mine`'s `SetTarget`, `Behavior.dll:0x1002cd10`) adds up
  the amounts of every lode within 250 of it across the ground (`0x10020f70`, x and y only) as its "ToMine" (`MBehaviour+0x9e8`),
  and marks each found.

*Measured* over the 29 missions:
- **28 lodes in 13 missions.** 16 missions have none; the rest carry 1 to 4.
- **Every one of the 15 placed mines lies within 250 of a lode.** Control: 6 of
  the 95 other buildings in those missions do, generators mostly.
- **The amounts are powers of ten from 10⁴ to 10²⁰, or one less** (999,999
  once, 9,999,999 twice). The type word is `0x10001000` on 25; the other 3
  carry 0 and a fourth word of 100.
- **17 start found.** The other 11 are open to Search minerals until a mine
  within 250 marks them.

## The escape

Status: *read*.

`ORDER_ROBOT_LEAVE` is the **escape**: a task that takes a unit off a building
and out onto open ground. The game gives it: no menu entry offers it and no
shipped mission script names it ([How the missions use them](orders.md#how-the-missions-use-them)).

**Where it goes** (start, `0x1002ba50`):

- **With no target** it tries random points around the unit, each inside the
  map by at least 100 and on a usable areal: 400 tries within 150 of it along
  each axis, then 300 within 300, 200 within 400 and 200 within 1,000 — the log
  names which ("Leave found 150m. place" …). With none it fails ("Cannot
  Leave").
- **Away from a building** (by its logic id) it takes a random point 20 to 70
  beyond the building's **construction** sphere (`IBuilding` slot 15,
  `0x1002bfce`–`0x1002c0c9`, *read* 2026-12-13), at a random angle, the first of 200 its
  walker takes ("LeaveOut found"). Nothing holds it inside the map, as the points
  with no target are held.

It walks there at the unit's speed × `Go_SpeedPercent`.

**When it ends** (takt, `0x1002c100`): when the unit's walker has nothing
left to do — no path, no step, no wait (`0x1003dd80`), which is when it has
reached its point. Nothing in the takt tests the ground under the unit at the
end: that the point, on a usable areal, is always off the building is a
*guess* the 20-second check below backs. Two refinements:

- an escape with no target that still finds the unit walking on a building after
  20 s **puts it on the building's hall way and starts over**
  ([below](#which-paths-a-unit-leaves-a-building-by));
- an escape from a named building is held while that building's variable
  `0x205` reads 1 or `0x309`, or its `0x20c` reads 1. **`0x205` is the
  construction sphere's phase code** (*read*): the variable getter returns
  `MBehaviour+0x9fc` for it (`0x1000a784`), which the sphere task writes at its
  start and at each phase change (`0x1003130d`, `0x10031711`). 1 is the sign
  and `0x309` the upgrade's clear-out ([32-builder](../../32-builder/)), and
  `0x20c` reads 1 while the sphere task runs; that last test is **a flyer's alone**
  (`0x1002c1eb`, *read* 2026-12-13). So an escape from a building
  keeps going while that building's sphere clears its area, and a flyer's until the
  sphere is gone.

**Nothing interrupts it**: its priority is 0 for every reason (`0x1002b9f0`),
so an escaping unit neither engages nor refits on the way. When it ends, the
task beneath it on the stack, if any, resumes.

### Who gives the escape

Eight places, all in `Behavior.dll`:

| when | escape | inserted | read at |
|---|---|---|---|
| a unit **stands on a building** with **no order or a stop** — not a ruin, not a destroyed building, and not attached to a damaged node of the building (below) | no target | replacing | unit takt `0x10005408` |
| the behaviour's flag `0x10` is switched back on while the unit stands on a building: **the player lets go of the bot**, or raises its auto-driver level (below). It is first put on the hall way, and with no vertex on its node this one is not given, and the row above gives its own ([below](#the-teleport-onto-the-hall-way)) | from that building | first | mode setter `0x10006f48` |
| a factory has just made the unit | no target | replacing | `0x1002aa6e`, "Adding Robot to game..." |
| a small unit guarding another clan's building, after capturing it | from that building | queued | patrol `0x1002da7a` |
| a building begins its construction sphere, for every unit within its radius + 15 not already escaping or upgrading | from that building | first | ShowUpgrade `0x10031571` |
| that sphere changes phase, for every such unit within its radius + 20 ([32-builder](../../32-builder/evidence.md)) | from that building | first | ShowUpgrade's takt `0x10031925` |
| a **flyer** with no order or a stop hangs over an areal whose word is 0 | no target | first | the walk-out check, `0x1003e223` ([24-motion](../../24-motion/evidence/driving.md#walking-out)) |
| a **flying transport** on its round is refused its walk to the mine or the warehouse | no target | first | `0x100330f9` |

So **a capture is followed by an escape when the capture task ends** —
Capture building, a script's capture by logic id, or the guard sequence — the
unit takt seeing an idle unit on the building. The menu's Search and capture
does not end at a capture, so that path does not run, and none of the other seven asks
about a search: **a unit on Search and capture gets no escape for what it has taken**. It
plans the next building from where it stands (`0x100304b9`) and walks out on its way there.

The eight come of a search of `Behavior.dll` for a 20 stored as a constant. Its four other
hits are no orders: a size `GetSynchroData` answers, twice (`0x100095d1`, `0x1000996f`),
and a step of the exception bookkeeping in `CreateTaskFromOrder` and in the behaviour's
destructor. An order built any other way it would miss.

### A damaged node gives no escape

**The node test in the unit takt** (`0x1000537d`, *read*). The unit's parent
object is the building it stands on. `IGameObject` slot 3 returns the parent
and slot 16 the joint, the parent's node the unit is attached to (`+8` and
`+0xc`, as `CGameObject::SetParent` stores them: `AniMesh.dll:0x10017510`,
`0x10017570`, `0x10017ea0`). The building's `IAnimation`, which it hands on to
its `AniMesh` agent (`Terrain.dll:0x10057c20` passes interface `0xb` on), gives
in slot 16 that node's value, its `+0x1c` (`AniMesh.dll:0x100057f0`). A unit on
a node with a non-zero value is not given the escape. The same value makes a
building's place tick skip a hall-way place on that node (`Behavior.dll:0x10018b7e`).
The loader zeroes the value, and `IAnimation` slot 17 (`0x10005810`) sets it.
**Its one caller found is the node damage stage** (`Control.dll:0x100118c4`, in
`0x10011220`). As a node's life falls, the control system gives its animation
node the node's damage stage, held below the model's stage count. So **the value
is how damaged the node is**, 0 while it is whole. Two things follow:
- a unit attached to a damaged node of a building is not given the escape;
- a building's hall-way place on a damaged node is out of use.

**The joint is the node of the face the unit stands on**: the ground contact's face
record names an object and a node, and the placement hangs the unit on them, where its sphere
lies inside the object's (`Terrain.dll:0x10025fc0`,
[24-motion](../../24-motion/evidence/ground.md#finding-the-ground)).

**Only a node of more than one stage can read as damaged** (*read*, then *measured*).
*Held below the count* makes the value 0 for good on a node of one stage, however
hurt, and when it is gone too, and then nothing stands on it. Of the 484 nodes of the
29 hall-way models **112 have two or three stages**, and every one of the 112 has a
floor. So a unit on the other 372's floors always gets its escape, and one on those 112
loses it from the first stage to the last but one.

The search that found it listed the slots called through each module's stored
`IAnimation` (`Control.dll`'s `+0x20` among them). A search for interface `0xb`
followed by a call at `+0x44` had found only the two slot-16 readers.

### The player's hand

**Flag `0x10` is the player's hand** (*read*). Each unit's agent carries a
`Wizard.dll` object, and only it was found calling the mode setter
(`IBehaviour` slot 10) with a whole-behaviour argument. A scan of every call at
`+0x28` with −1 among its pushes, in all sixteen modules, finds
`Wizard.dll:0x10003904`. The other twelve hits pass −1 last and have a
different shape.
- **Its mode.** Message `(6, 7, p)` to the unit's agent
  (`AniMesh.dll:0x1000147c`) passes `p` to the wizard (`0x10001af0`): 0 is AI
  mode, 1 the player's mode, 2 off.
- **Its per-bit overrides** (slot 9, `0x10002070`): 0 follows the mode, 1 forces
  a bit on, anything else forces it off.
- **The flags** (`0x10003890`): bit 2, the behaviour's flag `0x10`, is on in AI
  mode unless forced off, and on in the player's mode only when forced on.
  Bits 4 and 8, flags `0x20` and `0x40`, work the same way from a second
  override. Mode 2 clears everything.
- **Taking a bot** (`iron3d.dll:0x10074ff0`, argument 1). The overrides follow
  the bot's **auto-driver level** (`+0x9c`), which `CMD_JAMES_AUTO_DRIVER` (744)
  steps 0 → 1 → 2 → 0 (`0x10075fc0`):

  | level | flag `0x10` | flags `0x20`, `0x40` | mode sent |
  |---:|---|---|---|
  | 0 | forced off | forced off | 1, the player's |
  | 1 | forced on | forced off | 1 |
  | 2 | forced on | forced on | 0, AI |

  The hero has every override forced off.
- **Letting go** (argument 0). It sends mode 0 and forces every override on,
  except on the hero, whose overrides all read 2, off.
- So **letting go of a bot that stands on a building turns flag `0x10` back on,
  and the mode setter gives the bot its escape**. Raising its auto-driver level
  from 0 to 1 while it stands there does the same.

**It empties the unit's orders both ways.** Each time the flag turns over the mode setter
clears the order list and the task stack (`0x1000689f`–`0x100068b4`), so a unit taken at level 0
or let go from it has no order
([40-command-mode](../../40-command-mode/evidence.md#a-take-empties-the-order-list)).

*Against what the game looked like:* the player's memory of it is that an escape follows
every capture, and follows leaving a driven bot inside a building or on its grounds. The
code gives the second through the wizard and the mode setter. It gives the first only
where the capture task ends: after Capture building or a script's capture, not after the
menu's Search and capture. *Seen*, that is what Mission 04's helicopter does: sent by
Search and capture, it takes the factory at 175.5 s, comes out of it at 200 s and goes
round to the research centre, which it takes at 256 s
([Against the recording](#against-the-recording)).

## Which paths a unit leaves a building by

Status: *read*, and *measured*.

**The hall way is the only path a building has**, and a walker leaves by it because
its own place holds a vertex of it. The walker keeps its place in three copies of a
36-byte record (`+0x6c`, `+0x90`, `+0xb8` of the walker, the first being behaviour
`+0x124`): a point, an areal, and at `+0x1c` and `+0x20` a building's id and a vertex
([32-builder](../../32-builder/)). `0x1003c3d0` writes all three and empties the walker's
queues. The global search starts from the place, the hall-way vertex it holds or else
the areal under it (`0x10043220`), so the escape's walk (`0x10001960`, the go command)
runs out along the links on its own.

**What puts a vertex in the place** is the question, and the six callers of
`0x1003c3d0` answer it:

| caller | what it writes |
|---|---|
| `0x1000ac47`, variable `0x801` | a building's id and vertex, as the creator hands them: **a bot made in a factory holds its creation vertex from birth** (`0x1001e153`, the end of `CreateObjectFromScheme`, given the building and vertex at `0x1001d4fe`). The order of its escape comes after (`0x1002aa6e`) |
| `0x1002c5ca`, the escape's 20 s | the vertex below |
| `0x10006eaa`, the mode setter | the vertex below |
| `0x100061d9`, `0x10006860`, `0x100069fa` | its own position: the areal under it, no vertex (the attach, a flag `0x10` turned off, and a flag turned on with the unit on the landscape) |

None of them gives an order inside the building. The log line
at `0x1000ac4c`, *"Give default patrol inside building order"*, is followed by no order:
it stores 1, the building and the vertex at `+0xc30`, `+0xc34` and `+0xc38`, and a sweep
of `Behavior.dll` finds no reader of `+0xc30` or `+0xc38` and one of `+0xc34`, the mode
setter's, of what it has just stored (`0x10006f06`). The control is the same sweep at
`+0xc28` and `+0xc2c` beside them, which finds their readers (`0x1000444e`,
`0x10004970`, `0x1000d178`).

### The teleport onto the hall way

**The teleport** (`0x1002c255`–`0x1002c5df`, in the escape's takt, and the mode setter's
`0x10006bfd`–`0x10006f48`, *read*). Its log says *"Teleport to"*, and it is one.

1. **It asks for a vertex.** The unit's parent, if its logic id has the top bit, a
   building's (`0x1002c3d9`–`0x1002c3e7`), answers the hall way (`0x303`), and `MHallWay`
   slot 27 (`ArealMap.dll:0x1000be50`) is given the unit's world position and its joint.
   Slot 27 walks every vertex, whatever its flags (slot 4, `0x1000a6c0`, answers the
   vertex's world point and, at `+0x10`, its joint), keeps those **on that joint**, and
   answers the nearest in all three axes, or −1.
2. **It moves the unit there.** `0x10014590` writes the point into the unit's matrix, takes
   it off its parent and hangs it on the object it is given, at no joint: the mode setter
   gives it the parent it had (`0x10006d01`), the takt what the behaviour's `+0x34` answers
   at slot 12: **the landscape** (*read* 2026-12-13). `+0x34` is the game queue
   (`0x10005d77`–`0x10005d8a`, *"Cannot receive Queue"*) and slot 12 its root object
   (`0x10005ddc`, *"No Root object"*). The rotation stands; nothing is played. The next ground
   contact hangs it on the face it then stands on.
3. **It writes the place**: the point, the areal under it (`+0x48` slot 48), the
   building's id and the vertex, through `0x1003c3d0`.
4. **It starts over.** The escape's takt restarts its own task from the point
   (`0x1002c5df`, slot 6), so its 400 tries begin about the vertex and its clock from 0;
   the mode setter gives the order "from that building", inserted first.

With −1 **the two part**: the takt restarts from where the unit stands, unmoved, and
tries again in 20 s; the mode setter gives no order, and leaves it to the unit takt. And only an escape with no
target has the check, walking, on an object of class 3 (`0x1002c216`–`0x1002c24f`), and
so on a bridge too.

*Measured*, over the 29 hall ways: the 1056 vertices sit on 180 joints of 484 nodes, and
**211 of the 390 nodes with a walkable face have no vertex on them**, so a unit that
strays onto those stays put when the 20 s come round. Let go there, it gets no escape
**from that building**. But the mode setter has just emptied its orders and its tasks
(`0x1000689f`–`0x100068b4`), so the next unit takt finds an idle unit on a building and
gives it the other one, with no target, from where it stands (`0x10005305`–`0x10005485`),
unless the building is a ruin or destroyed or the node shows its damage.

### Which node a flyer is on

**It is the last one under its middle while its sphere was inside the
building's** (*read* 2026-12-28). The
ground contact (`Control.dll:0x1001a450`) drops a line from the centre of the unit's node sphere, with no
limit to its length, holds the face it meets and hands it to the placement (`0x1001b4a8`–`0x1001b4c3`).
But the placement hangs the unit there only where the unit's agent's sphere lies wholly inside the
building's, and leaves it on what it hung on otherwise (`Terrain.dll:0x100261a0`–`0x100262ae`;
[26-damage](../../26-damage/evidence/life.md#hit-points), "What hangs on a node", has the heights). So
- **a flyer that comes over a roof from the open, above that sphere, stands on no building**: it is
  given no escape there, and none of its own is started over;
- **one that climbs off a building stands on it still**, at the node it was last over down inside, until
  the landscape is under it, and whether the takt has a vertex to give it turns on that node.

**When it is asked, and what is left in the air** (*read* 2026-12-24). The check is in the escape's
takt, which runs only as the unit's own timer fires (`0x10005148` → `0x10005228`), 448 to 896 ms
apart, so 20.0 to 20.9 s into the walk. With −1 the takt empties the walker's queues, zeroes its clock
and calls the task's start in the same breath (`0x1002c5df`), so a new point is drawn and walked to
from where the unit is. The two walk-out checks of that takt stand either side of the task's
(`0x1000520e`, `0x1000523a`) and neither finds the queues empty: **a unit left in the air flies on to
another point, and does not walk out of the building's hole.** While it is still over a building
it is asked again every 20 s.

**Mission 04's opening escape** (*measured* on openparkan's engine, which asks in the unit's own takt,
after the walk-out check). The helicopter's own first point is (488, 415), and as its 20 s run out it is
121 m up over the Small Generator. It hangs, as read, on node 17, the last it was over inside the
generator's sphere, which has no vertex. So all of 150 draws of the takts are left in the air, fly on to
another point, and are over 41.0 to 46.5 s from the start, median 41.9 (2026-12-28). Over 46 first points,
150 draws, the escape is over at 4.5 to 51.4 s, median 13.7, none over 60 (2026-12-24).

### The walker's own teleport

**The walker has the same teleport of its own**, whatever the unit's task, under *"RESET
PATH !!!"* (`0x1003ca34`–`0x1003cec3`, *read*). When a unit has stood too far across the
ground from its walker's place on a second test running (`0x1003c8a8`–`0x1003c8c8`; the
limit, 10 or 2.5 or a figure of the local path's, is `0x1003c82a`–`0x1003c855`), the
walker empties its queues and runs its stop. Then, if the unit's parent is of class 3 and
its Type is not `0x80001000`, a bridge's, it asks slot 27 and moves the unit as above, and
with a vertex writes all three copies of its place, then takes up its goal from there
(`0x1003bad0`). So a unit knocked off its path in a room goes back to the nearest vertex of
the floor it is on.

## A task's limits

Status: *read*.

Every task keeps a 28-byte **limit** at `+0x2c`, which slot 4 (`0x100014c0`)
copies in: a time in seconds (`+0x2c`), a circle's centre and radius (`+0x30`,
`+0x3c`), and a unit's logic id and a radius (`+0x40`, `+0x44`). Slot 9
(`0x10001660`) tests it: past its seconds since the task's stamp `+0x48`
(milliseconds × 0.001) it logs *"Time Limit
expired"*; with the unit farther than
the radius from the centre, **in three dimensions**, *"Place Limit expired"*;
farther than `+0x44` from the named unit, *"Unit Limit expired"*. A zero time
or radius, or the id −1, tests nothing.

- **Who gives a limit.** `CreateTaskFromOrder` hands slot 4 the order packet's
  `+0x110` (`0x10034466`), and an engagement hands it the current task's answer
  merged with that task's own limit, keeping the tighter time, circle and unit
  radius where both give one (`0x100179c0`). An order from a script carries none: `ai.dll`'s packet
  (`0x10004330`, `0x100043a0`) starts with no time, no circle and unit −1.
- **The base priority's limit** (`0x100018a0`), which `Task_Stop` answers with
  (slot 12 `0x10031d90`), is 1000 about where the unit stands (`0x1000193e`).
- **From when the time counts.** From the task's **last start**. `StartTask` (`0x10034930`) stamps `+0x48`
  with the takt's time once slot 6 has answered 1 (`0x100349a8`), and the stack's takt writes the same
  figure again after it (`0x10034b4e`). The constructors leave it 0, with which slot 9 tests no time.
  A sweep of `Behavior.dll` for stores at `+0x48` finds 32, and besides these two and the constructors'
  none is on a task. A task is started as it is put at the front, as the one before it ends or is taken
  out, as an interrupt makes it, and as variable `0x20a` is cleared (`0x1000ab34`): so a task that another
  interrupted has its whole time again when it resumes, and the time of one waiting in the list does not
  run. It makes no difference in play: only an animal's attacks carry a time
  ([reactions.md](reactions.md#a-hit-pulls-a-unit-in)), and nothing interrupts those.
- **What ends a task.** The stack's takt (`0x10034a30`) runs the task's takt,
  then slot 9; if either answers 0 it logs *"Task Ended"*, removes the task and
  starts the next one (`0x10034930`). **An attack that strays out of its
  patrol's circle is dropped, and the patrol beneath it starts again**, drawing
  a fresh loop.

### What a script's four floats do

Function 15's `fSuccess`, `fSurvive`, `fTime` and `fIndependence` (all 0.5 in
`varset.var`, *measured*) go into the packet at `+0x12c`, `+0x130`, `+0x134`
and `+0x138` (`ai.dll:0x100083a6`). `CreateTaskFromOrder` gives a task the
target (`+0xc`), the parameter, `+8` and the limit (`+0x110`) and nothing
beyond (`0x10034413`–`0x1003446f`), so **no task is handed them**; no reader of
them was found.

### What an order's `+8` asks

Status: *read*.

**To be given again once it is done, when it is 2, and nothing in the game sets it.**

- **The reader** is the behaviour's slot 45, `Behavior.dll:0x10005560`, which takes the front
  order off the list and logs *"Reported that Order Done"*. The task stack calls it for a task
  made from an order (`+0x54` 1, `0x1003441a`): as that task ends (`0x10034ad5`), as it fails to
  start (`0x10034a0d`), and for each as the stack is cleared (`0x10017c4d`). First it compares the
  front order's `+8` with 2 (`0x1000557d`). On 2, and on nothing else, it files a 324-byte
  record at the end of a list of its own, at `+0xa24`: the unit's Type, a 1, and the whole
  packet (`0x100055f9`–`0x10005630`).
- **The giving again.** Each takt past the behaviour's gates, a briefing's among them
  (`0x10004f20`), walks that list and hands every packet to the behaviour's own `AddOrder`,
  with the record's 1 for its insert mode, `INSERT_ORDER_TO_END`
  (`0x10004fe1`–`0x10005014`).
- **It looks unfinished** (*derived*). Nothing empties the list: its five words are named by the
  behaviour's constructor and destructor, slot 45 and the takt, and no more. So one such order,
  once done, would join the end of the unit's list again at every takt from then on.
- **No giver sets it** (*read*). A packet is built in 59 places: 27 in `iron3d.dll`, 8 in
  `ai.dll`, 20 in `Behavior.dll` and 4 in `ArealMap.dll`, and in none of eleven more of the
  game's modules. They were told by a constructor's call, by a 260-byte target copied in or a
  target kind of `0x204`, and by the 1.0 at `+0x138` over the packet's head; and each of the 44
  calls of a slot 3 with a block of the stack and an insert mode of 1 to 4 written out is on one
  of the 59. Each stores 0 at `+8` or leaves a constructor's 0. Two constructors take the word as
  an argument, after the limit (`Behavior.dll:0x1000e470`, `ArealMap.dll:0x10014b20`), and have
  one caller each, which passes 0 (`0x10004d3d`, `0x10014ab3`). *The control*: the same sweep
  finds what the givers do set, the order at `+0` and the parameter at `+4`. It is 0 on all 41
  saved orders too
  ([17-saves](../../17-saves/evidence.md#every-word-of-the-behaviours-chunks)).
- **The task's copy is read by nothing** (*read*). The factory also hands the word to every
  task's slot 5, which keeps it at the task's `+0x28` (`0x1003445d`, `0x10001630`), beside the
  limit at `+0x2c`. A task was followed from the 190 functions of the 21 task tables, the
  factories, the stack's current, listed and idle tasks, and the 36 calls of the getter that
  hands the current one out (`0x10034b70`), into every function called with it, at any offset, in
  `ecx`, `edx` or as an argument: 300 functions. Its pointer is stored only in the stack
  itself, no call through a table passes it on, and no block copy crosses it, so no
  other module holds one. They write `+0x28` 20 times and read it **never**. *The control*:
  the same 300 read the behaviour's pointer beside it, `+0x24`, 15 times, the limit's first
  word 8, `+0x50` 7 and `+0x54` 6.
- **What else holds a packet reads past it** (*read*). Followed the same way, a packet's order
  is read in 13 places, its parameter in 3 and its target's kind in 12, and `+8` in the two
  above: `MakeNewOrder` asks the order alone (`0x1000441d`, `0x100044c0`), and the log prints an
  order, its parameter and its target (`Behavior.dll:0x100065c0`) and no `+8`. The interface's
  two lists of the research centres' orders ask the order and the parameter
  (`iron3d.dll:0x10087db8`, `0x10087dc7`, `0x10087ea4`, `0x10087ead`). The network's writer and
  `SetState` copy the 316 bytes whole (`0x10009659`, `0x100099b5`, `0x10009cd4`), so
  a save and a mirror would carry the word.
