# Evidence: how a base runs, on Mission 03

What [mission-03.md](../mission-03.md) rests on, under the same headings.

## What the mission starts with

### Mission 03's economy, tick by tick

Status: *derived*.

*The Field Base* (`CAMPAIGN.00/Mission.03`) is where the game teaches the
economy. The hero captures a Small Generator and a Small Bunker, a builder puts
a Small Mine on the lode, a transport carries its ore to the Small Storage, and
the Large Factory builds warbots from it. This page puts what is read in
[ore.md](ore.md) and [power.md](power.md) together into one model and checks it
against a 960 × 720 recording of the mission. The model predicts every build in the recording to within a second.
The mission's script and timeline are
[34-progression](../../34-progression/)'s; placing and building the mine is
[32-builder](../../32-builder/)'s.

### What the mission gives

Status: *measured*.

| object | Type | clan | profile (by Type) | efficiency | ore |
|---|---|---|---|---:|---|
| `gener01.dat`, Small Generator (`fr_l_gener`) | `0x80000002` | Ntrl | `prof_generator`: power out **10** | 1 | — |
| `sbunk01.dat`, Small Bunker (`fr_l_bunker`) | `0x80010000`, a generator Type | Ntrl | `prof_bunker`: power out **0.07**, use 1 | 1 | — |
| `sstore01.dat`, Small Storage (`fr_l_store`), the game's *Small Warehouse* | `0x80000008` | Plr | `prof_storage`: off-board **1**, use 1 | 1 | holds 0 of 4,000 |
| `lplant01.dat`, Large Factory (`fr_b_plant`) | `0x80000010` | Plr | `prof_plant`: use **4** | **5** | `FreeBotNum` 0 |
| `smine01.dat`, Small Core mine (`fr_l_mine`), the Mine scheme's first | `0x80000004` | built | `prof_mine`: off-board **1**, use **1** | 1 | 500 |
| `tut3_t.dat`, transport | `0x1002000` | Plr | | | holds 0 of 2,000 |
| `tut3_b.dat`, builder | `0x1004000` | Plr | | | holds 200 of 2,000 |

- **The profile is picked by Type** (`Behavior.dll:0x10008a80`): a mine
  `prof_mine`, a storage `prof_storage`, a plant `prof_plant`, a generator
  `prof_generator`, and the three bunker Types `prof_bunker`.
- **The one lode** lies at (1026.1, 942.7). It starts found, and its amount is
  1e19.
- **The player clan has 7 minds.**
- **Nothing is free.** The factory's `FreeBotNum` is 0, so every bot is paid
  for.
- **The `prebuild` object** in `mission.cfg` names `tut3_p1.dat` and
  `tut3_p2.dat` from `UNITS\UNITS\PREBLD`. Both are priced from `tut3_pl.trf`,
  and every part of each is researched:

  | design | name | unit box | ore | power |
  |---|---|---|---:|---:|
  | `tut3_p1.dat` | SSW-X Warrior (`R_L_01`, two `e_gun_lc_01`) | 7 / 0 t, 43 kph, 8 %, 18 %, 300 m | 125.6 | 72.7 |
  | `tut3_p2.dat` | SWW-X Warrior (`R_L_03`, two `e_gun_ll_05`) | 6 / 2 t, 64 kph, 7 %, 8 %, 300 m | 118.6 | 63.7 |

- **The transport and the builder** are both on `R_L_03`. Their top speeds
  come out at 24.0 m/s and 22.8 m/s, and the second is the "82 kph" the
  recording's Builders page shows.

### What `prebuild` does

Status: *read*, and *seen*.

`iron3d.dll` reads the mission's `prebuild` object (`0x1004ddc9`) and loads each
of its values into the warbot designer's recent projects, the five 0x7c-byte
slots from `+0xb674` that [36-factory](../../36-factory/evidence.md#projects)
reads. For each value:
1. the slots shift down by one (`0x1004ded7`, four moves);
2. slot 0 is cleared;
3. `units\units\prebld\` and the value are loaded into slot 0
   (`0x1004df52`, `0x10056c10` at `0x1004df74`);
4. the filled slots are counted again.

So the last model named is project 0. *Seen*:
- at 215.5 s the factory page shows *SWW-X Warrior*, `model2`, with two recent
  projects;
- at 217 s the player has picked *SSW-X Warrior*, and batch production starts
  it.

## Power

Status: *read*, and *measured*.

- **Supply.** A generator gives `Transfer_Power_Out × dt` to its clan. After
  both captures that is **10.07 a second**: the generator's 10 and the bunker's
  0.07. No other clan in the mission has power.
- **Draw.** A building's efficiency component takes `(0.01 + usage)` a second
  from its batteries, and the distribution step tops them up again.
- **Usage is set only by a task at work.** `SetPowerUsage` (`0x10019880`) is
  called by construction (`0x1002a308` at the start, `0x1002a722` to 0 once the
  power is in), by mining (`0x1002cf49`, `0x1002d17e`) and by research. So in
  Mission 03:
  - an idle building draws 0.01;
  - the mine draws 1.01 from its order's start;
  - the factory draws 4.01 while a build collects its power.
- **What the Energy row shows** is `(available − demanded) / available`
  ([What the HUD shows](ore.md#what-the-hud-shows)). With the batteries full,
  the demand is what they lost since the last step. The bunker is a generator
  Type and asks for nothing. So the row reads (*derived*):
  - **over 99%** with nothing at work: the storage, the factory and the mine
    draw 0.01 each;
  - **89.8%** with the mine at work, (10.07 − 1.03) ÷ 10.07;
  - **50.0%** while the factory also collects a build's power,
    (10.07 − 5.03) ÷ 10.07.
- *Seen*:
  - 100% from 184 to 194 s;
  - 87–92% from 196 s, 88–89% most of the time;
  - four dips to 47–55%, each lasting 3.3–4 s ([below](#against-the-recording)).

## The mine

### A mine digs to 500, and then a draw does not empty it

Status: *read*.

**The order.** `iron3d.dll` keeps a record per building. Its setup
(`0x10032d30`, slot 3 of the record's vtable `0x100e5c4c`) gives every mine
(`0x80000004`) `ORDER_BUILDING_MINE` (10), replacing (`0x10032de3`,
`0x10032e42`). The same setup files a player's plant for the factory panel and
a player's institute for the research panel.

**The target** (`M_Task_Mine::SetTarget`, `Behavior.dll:0x1002cd10`):
- It adds up, as `ToMine`, the amounts of every lode within **250 across the
  ground** of the mine. The distance is `0x10020f70`, a length of x and y only.
- It marks each of those lodes found.
- It refuses the order when the total is 0.

**The start** (slot 6, `0x1002cef0`):
- it stamps the clock;
- it sets the progress to 0;
- it calls `SetPowerUsage(Use_Power)`, so a small mine draws 1 a second from
  then on.

**Each takt** (`0x1002cf60`), with `dt` the time since the last in seconds:
1. **Nothing left ends it.** A takt that finds `ToMine` at or below zero
   returns 0 at once and the task is over, writing nothing (`0x1002cf68`).
2. **Efficiency.** `KPD` is the mine's efficiency, or 1 when its profile uses
   no power.
3. **Below 0.1** the task logs `BAD KPD`. It sets its running total, its
   progress **and the mine's held ore** to 0 (`0x1002cff6`, then the setter
   at `0x1002d010`).
4. **Otherwise it digs** `dt × Mine_OrePerSecond × KPD` (`0x1002d06c`).
   - The dig is capped so that the running total does not pass the ore
     property's maximum, 500 (`0x1002d09e`).
   - It takes `ToMine` less the total **before either changes**, then adds the
     dig to the total and takes the same dig off `ToMine` (`0x1002d0bd`–
     `0x1002d0df`). So a takt moves the two **towards each other**, one dig
     each.
   - `ToMine` is written into `MBehaviour+0x9e8`.
   - **The mine's held ore is set to the running total** (`0x1002d0f9`).
   - The progress is the total over `ToMine`, both as they now stand.
5. **When the amount it took in step 4 — `ToMine` less the total, as they stood
   before the dig — is no more than that dig**, it logs "All Ore mined...".
   The last dig is banked all the same: the total, the held ore and `ToMine`
   are written first, then the progress goes to 1, `SetPowerUsage(0)` is called
   and the task ends (`0x1002d142`).

**So `ToMine` bounds the output and never scales it** (*read*). The rate is
`Mine_OrePerSecond × KPD` whatever the lodes hold; what the lodes decide is
only when the task stops. And because a takt moves the total up and `ToMine`
down by the same dig, the two meet **half way**: a mine digs about `ToMine / 2`
before it hears "All Ore mined", or 500, whichever comes first. A lode of 600
yields 350, not 600. Only the ore actually dug comes off `ToMine`.

*Measured* over all 29 missions: **15 placed mines in 8 missions, and every one
has exactly one lode within 250** — so its `ToMine` is that lode's amount
alone, from 999,999 up to 10²⁰. **0 of the 15 carry less than 1000**, so the
halving never binds on shipped data: every shipped mine digs its full 500 and
then stops digging, with `ToMine` down by exactly 500 and the task still
running. Control: of the other buildings in the missions that carry lodes, 6 of
95 stand within 250 of one
([31-packages](../../31-packages/evidence/tasks.md#mineral-lodes)).

The running total only grows, and every takt writes it over the mine's held
ore. Once a mine has dug its 500:
- **A draw is put back on its next takt.** The distribution step lowers the
  held ore (`0x1001a918`), and so does a transport loading (`0x10032144`).
  Neither touches the task's total.
- **A full mine never runs dry**, and a transport loads a mine that holds
  500 up to its own 2,000 (*derived*).
- **A lode gives up only the 500 dug**, so none of the shipped lodes,
  10⁴ to 10²⁰, is ever exhausted in play (*derived*).
- *Seen*:
  - both of the recording's transport loads are 2,000
    ([below](#the-round-in-the-recording));
  - the Ore bar holds at 11% through the loading, with no dip.

### Which order runs first on a built mine

Status: *read*, and *seen*.

Order 10 comes first, and is **started**, not queued; the sphere's order 18 is put on top of it, and the mine's
task waits under the sphere's with its draw already set.
1. `Behavior.dll`'s `CreateObjectFromScheme` (`0x1001d440`) sets the behaviour's
   parameters (`0x1001dab1`) and hands the building to `World3D.dll`'s
   `AddObjectToGame` (`0x1001df80`), whose last act is the game message 1 with the
   new id (`World3D.dll:0x100082ea`), sent through the host's callback there and then.
2. `iron3d.dll` makes the building's record on it (`0x100603de` → `0x1007d960`), and
   the record's setup gives every mine, of any clan, order 10 with insert mode 3,
   replace (`0x10032de3`, `0x10032e42`, through the behaviour's `AddOrder`).
3. The mine's stack is empty then: its head is the stack's own idle task, which is a
   stop, order 1 (`0x1000fa00`), so `MakeNewOrder`'s tests of the head for a sphere's
   18, a leave's 20 or an upgrade's 24 let the order through (`0x10004415`–`0x100044a5`).
   The replace clears the
   stack and inserts the task and **starts it** (`0x100046ec` → `0x100178c0`, modes 2
   to 4 start at once, `0x10017926`): `SetTarget` sums the lodes and marks them found,
   and the start stamps its clock and calls `SetPowerUsage(Use_Power)` (`0x1002cf49`).
   That the behaviour's init bit, `+0xa04` bit 2, may not be set yet only logs
   *"Order before init"* (`0x10004343`–`0x1000436d`) and goes on.
4. Back in `CreateObjectFromScheme`, a building made in build mode is given order 18
   **to the start** (`0x1001e02c`, `0x1001e05b`). The head is now the mine's 10, not an
   18, so it passes too, and the insert puts the sphere's task at the front and starts
   it (`0x10004637` → `0x100178c0`). Nothing is done to the mine's task: it is not
   stopped, and its power usage stays set. The sphere's task sets none of its own:
   `SetPowerUsage`'s eight callers are construction, mining and research
   (`0x10019880`).
5. The stack's takt runs **only its head's** takt (`0x10034a56`, slot 7). So for the
   sphere's 41 s the mine draws 1 a second and digs nothing. When the sphere's takt
   answers 0 the stack drops it and starts the next (`0x10034ae4`, `0x10034b0f`): the
   mine's task, whose start stamps a fresh clock, sets the progress to 0 and sets its
   power usage again. It digs from there, a takt's `dt` at a time, not the 41 s at once.

The recording shows exactly this: Energy falls from 100% to 89% by 196 s, the mine
starts digging about 41 s later, at 50 a second, and the sphere lasts 41 s. A second
route stands behind the first: a mine's building takt gives it its default order 10,
replacing, whenever the head of its stack is a 0 or a stop (`0x10005516`–`0x1000554a`,
slot 59 at `0x100088f0`, behind the init bit), so a mine whose order is lost gets it
again at its next takt once nothing heads it — under a sphere, not before the sphere
ends. Order 10 could never be given **after** the 18: while 18 heads a building's
list, `MakeNewOrder` refuses it every other order (`0x100044ab`–`0x100044dd`;
[36-factory](../../36-factory/evidence.md#what-a-factory-going-up-takes)).

## Ore on its way to the factory

### Ore reaches the factory at one a second from each holder

Status: *read*.

**Each distribution step** (`0x10019e80`, every 192–255 ms, with `dt` in seconds):

- **A mine or a storage offers** `min(held, dt × KPD × Transfer_Ore_OffBoard)`
  (`0x1001a8c6`). That is **1 a second** on a small mine and on a small storage.
- **Every other building asks** for its ore property's maximum less what it
  now holds (`0x1001a1af`). When that is under 0.01 it asks for nothing and the
  property is set straight to its maximum, from no holder (`0x1001a26b`): the
  last hundredth of a research, whose request is all that is missing.
- **The ore is shared out** by the step's
  [two-tier formula](ore.md#the-sharing-formula-has-two-tiers).

**The construction task** keeps the factory's side of it
(`M_Task_Construct::OnBehaviourTakt`, `0x1002a4f0`). Each takt:
1. **It works out its request**, `(cost − collected) × k × KPD × 0.2 + 0.07`.
2. **It takes what arrived.** `0x10015540` moves out of the factory's ore
   property as much of the request as it holds, and the task adds that to its
   collected ore.
3. **It asks again.** The property is set to 0 held, with the request as its
   maximum (`0x1002a604`), so the factory's want in the next step is exactly
   the request.

A request is at least 0.07 a takt and, early in a build, about 5. So in Mission
03 the supply sets the pace (*derived*):
- **1 ore a second** while only the mine holds ore;
- **2 ore a second** once the storage has some.

The warehouse doubles the flow as well as buffering it, which is T03_H01's
*"your Factory's production … will be limited by the Mine's parameters"*.

A takt here is the building's, every 64 to 127 ms
([16-research](../../16-research/evidence.md#how-often-a-buildings-takt-runs)), so two
or three fall in a step, and the ones with nothing to take ask again for what
they asked before. The request has no dt in it, so the pace does not turn on how
often they come.

## A transport's round

Status: *read*, and *seen*.

The rules are [32-builder](../../32-builder/evidence.md#transporting-ore)'s.
With the mine full, as [above](#a-mine-digs-to-500-and-then-a-draw-does-not-empty-it):

| step | time |
|---|---|
| loading, 100 a second into 2,000 of room, and the mine's 1 a second | 19.8 s |
| the walk to the storage: from the mine's loading place to the storage's unloading place, 380.3 m apart on a mine built square on the lode, by a way 411 to 438 m long, at rest at both ends | 22.0 to 25.3 s |
| unloading, 100 a second while the storage has room | 20 s |
| the walk back | the same |

### The walk is not a straight line at top speed

Status: *read*, and *measured* on openparkan's engine 2026-12-15, whose walker is
[24-motion](../../24-motion/evidence/driving.md#a-legs-points-and-their-times)'s.

A straight 380.3 m at the transport's 23.98 m/s would take 15.9 s. But each place is
a vertex of its building's hall way, ground-level, and the way to it runs in from the
building's first exit along the hall way's links: on the Small Mine from vertex 4
by 5 to the loading place 3, 11.6 and 34.1 m; on the Small Warehouse from vertex 0
by 3 and 1 to the unloading place 2, 13.9, 14.8 and 16.7 m (*measured* over
`fortif.rlb`'s `fr_l_mine` and `fr_l_store`; neither link has a door). The mine's
lode and the storage's origin, 429 m apart, are neither of them on the way. A walk starts
at rest in one hall way and ends at rest in the other, every leg out of a corner
begun below 1 m/s timed with its turn, and its last with no speed at its end.
Traced a tick at a time on the engine, each walk:

- stands 0.45 to 0.73 s before it moves: the takt that sees the load done, and the
  turn on the spot;
- spends 2.6 to 4.5 s on each hall way, 47 to 52 m;
- slows to under 3 m/s for 0.25 to 0.75 s at a time, once to four times, about the
  first exit it comes in by, where the way across the land meets the hall way;
- is over 20 m/s for only 12.2 to 15.6 s, 282 to 368 m;
- stands 0.02 to 0.87 s at the place before its task counts it there, its walker
  done ([24-motion](../../24-motion/evidence/driving.md#a-legs-points-and-their-times)'s 0.7 s of
  rest points, and the takt).

### The round in the recording

Status: *seen*, a frame at a time.

- **The Ore bar** (held ore over 4,500) fills from its right, its edge moving 6.7
  to 6.9 px a second, 100 ore a second. Fitted, the first unloading runs **304.9
  to 325.0 s**, 2,000 into the empty storage, and the second **395.6 to 415.7 s**,
  filling it.
- **The transport's mark on the satellite map**, north up at 0.193 px a metre across
  and 0.199 down ([31-packages](../../31-packages/evidence/reactions.md#seen-in-a-recording)), sampled
  every half second from 230 s:

  | | at the mine's place | at the storage's place |
  |---|---|---|
  | first visit | 259.0 to 281.0 s | 304.0 to 326.5 s |
  | second visit | 350.5 to 372.0 s | 394.5 to 417.0 s |

  It comes into each place a building's first exit away: about 47 m from the mine's
  place and 39 m from the storage's on the map, the place's mark half under the
  building's icon. Between the exits it covers about
  302 m in about 14 s, 21.5 m/s. Coming in it **stops at the exit**: at the storage's
  2.5 s (298.5 to 301.0) and 1.5 s (390.5 to 392.0), at the mine's 1.5 s (255.0 to
  256.5) and, the second time, crawls 31 m in 6 s and stands 1.5 of them (342.0 to
  348.0), which the hall way's own vertices time better
  ([below](#at-each-buildings-first-exit)). Going out it stops there half a second.
- **The round** is **90.7 s** from one unloading's start to the next and **70.6 s**
  from the end of the first to the start of the second, against 71.5 s and 51.5 s
  for two straight walks at top speed.

**Leg by leg** (*seen* 2026-12-15). The mark was tracked ten frames a second, as the blob
of the map's mark colour that is not in the median of its stretch. The two places carry the
world onto the map at 0.1948 px a metre across and 0.1831 down for the marks, which puts both
first exits within 0.7 px of where the mark stands at them. Every time is when the mark first
or last lies within 2 px, about 10 m, of a place or an exit. Each is good to about a quarter
of a second, so a leg to about a third.

| | the recording |
|---|---|
| place to its exit, going out | 2.6, 2.7, 2.9 s |
| exit to exit, the land, to the storage | 13.5 s; 14.3 s with a stand short of the exit ([below](#at-a-corner-short-of-the-storage)) |
| exit to exit, the land, to the mine | 14.6 s |
| exit to its place, coming in | 4.3 and 5.3 s at the storage, 5.7 at the mine |
| at the storage's place | 24.0, 23.6 s |
| at the mine's place | 23.0, 22.5 s |
| the round, place to place | 91.0 s (303.0 to 394.0) |

Between columns of the map, from x 745 px to 698, which leaves out both exits, the walks to
the storage take 12.4 and 13.2 s, and the walk to the mine 12.2 s.

### The round on openparkan's engine

Status: *measured* on openparkan's engine.

**It takes the recording's time.** In the test's one run the engine's transport takes 90.9 s from
one unloading's start to the next and 70.4 from the end of one to the next's start, against the
recording's 90.7 and 70.6 (`mission_03s_transport_round_takes_the_recordings_time`,
[24-motion](../../24-motion/evidence/driving.md#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep)).
It crosses the land between the two exits in 12.8 to 14.5 s on 17 walks of 20, and in 15.8 to
17.6 on three, against 13.5 to 14.6. The time turns on the way the walker's search draws: a run
that draws 403 m to the mine takes 87.4 s where one that draws 432 takes 90.9
([24-motion](../../24-motion/evidence/states.md#which-clock-each-recording-ran-on)).
The walks are what a straight line leaves out: about
24 s to the storage and 26.5 s back in the recording, taking the loading to end a
second before the mark leaves the mine as the unloading does at the storage, against
the engine's 22.0 to 25.3.

**The recording's pieces are inside the engine's own spread** (*seen* and
*measured* 2026-12-23, before the engine's planner tested what the Wizard asks for,
which took the test's one run from 88.4 s to 90.7). Cut at two lines of the map between the places,
columns 504.5 and 460.5:

| | recorded, s | engine, median of 298 rounds, s |
|---|---:|---:|
| to the storage | 21.60 and 21.60 | 20.40 |
| at the storage | 23.13 and 22.60 | 22.65 |
| to the mine | 22.94 | 22.48 |
| at the mine | 23.33 | 22.75 |
| round | 91.0 | 88.5 |

Both fills of the Ore bar last 20.1 s, 2,000 at 100 a second, so the recording's clock
is the engine's; its state clock too, which went by 2 ms and holds the transport's step of 250 whole
([24-motion](../../24-motion/evidence/states.md#the-state-clock-is-a-single)). The recorded pieces
fall at the 91st, 91st, 93rd, 42nd, 79th and 97th
percentile of the engine's, and 90% of the engine's rounds are under 91.0 s; leaving out the 24
with a long way round, 5 of 274 reach it. So no one piece holds the 2.5 s: the recording's
transport is a little slower than that engine's nearly everywhere. One place where it is slower than
nearly all is its first corner, (862, 947), 1.33 s between two columns against 0.67 to 1.18 over
238 of the engine's walks.

### The ore a place moves by itself

Status: *read*.

Beside the transport's own task, the building's place tick
(`Behavior.dll:0x10018ac0`, every 64 to 128 ms, `dt` the time since the last
in seconds, `0x10018b0e`) moves ore of its own accord for the occupants of a
mine's loading place and a storage's unloading place
([27-ownership](../../27-ownership/evidence.md#the-places)). An
occupant counts when it is a transport (`0x1002000`) or a builder
(`0x1004000`), of the building's clan, with its property `0x208` at 0
(`0x100194d5`–`0x10019501`, `0x10019611`–`0x1001963d`).

- **Which way.** Every move goes through `0x100155f0`, which takes the
  property, an amount, the giver and the taker, and moves no more than the
  giver holds and, where the taker has a maximum, no more than its room.
  - **At a mine's loading place ("Mined")**, the mine gives to the unit
    (`0x10019580`–`0x100195a0`).
  - **At a storage's unloading place, a transport gives to the storage**
    ("Stored", `0x100196cd`–`0x1001975e`).
  - **A builder there is given to** by the storage ("Stored ???",
    `0x1001973e`–`0x1001975e`).
- **At what rate.** The smaller of the giver's offer and the taker's intake,
  where a building's or unit's offer is id `0x1002`, its efficiency times its
  `Transfer_Ore_OffBoard`, and its intake id `0x1001`, its
  `Transfer_Ore_OnBoard` ([the id table](ore.md#how-ore-reaches-a-consumer)).
- **The divisor is the place's occupant count.** Each counted occupant gets
  `dt / n` of that rate (`0x10019588`, `0x100196d4`, `0x10019746`), `n` being
  every object standing in the place (`0x10019493`), counted or not.
- **What `0x208` is.** It is the behaviour's `+0xa64` (the getter's table,
  `0x1000aa2c`). The constructor clears it (`0x10003c60`); the behaviour's
  message 7 (`0x10005a83` → slot 64, `0x10006250`) sets it for argument 2 and
  clears it for 0 and 1, reloading the SuperAI as it does ("Switch from Mirror
  to Behaviour", `0x10008c70`). One other site writes it, the
  network synchroniser's `SetState` (`0x10009e70`), and the binary names it `bMirror`
  ([27-ownership](../../27-ownership/evidence.md#teleport-in-0x8000)). Message 7 is the one
  [13-control](../../13-control/evidence.md#control-message-7-says-who-simulates-the-object)
  reads on the control side: argument 2 means **the object is not simulated
  here**, a network mirror or one part way through changing hands. It is not a
  mission property — the 29 missions' 864 objects carry 15 property names, and
  the mirror word is none of them — and in single play it is 0 but for that
  moment of a change of owner.

So, with the profiles' figures (*measured*: `prof_trn` and `prof_bld` take
and give 100, `prof_mine` gives 1 and `prof_storage` takes 20 and gives 1):

- **A transport or a builder in a mine's loading place** is given the mine's
  efficiency times 1 a second, shared among the place's occupants: 1 a second
  at a small mine, 5 at a large.
- **A transport in a storage's unloading place gives nothing**: its offer is
  its efficiency times 100, and a unit has no efficiency component — class 26
  is on buildings alone ([power.md](power.md#efficiency-is-a-buildings-size)), and the
  sum `0x100198e0` makes over none is 0.
- **A builder in a storage's unloading place** is given the storage's
  efficiency times 1 a second.

In Mission 03 that is 1 ore a second into the transport while it loads at the
mine, so it fills its 2,000 in 19.8 s rather than 20 (*derived*); the
recording's 20-second rises on the Ore bar cannot tell the two apart.

## Where a transport stops

### At each building's first exit

Status: *seen* 2026-12-15, ten frames a second against the hall way's own vertices, and
*measured* on openparkan's engine.

Two things about the map set the precision:

- **The map moves a mark a step at a time**, 7.8 m, 1/256 of the map's side. It is drawn
  every frame, so the frame of a step times the body across that line to 1/30 s
  ([below](#at-a-corner-short-of-the-storage)). The times here were read off the mark's
  pixels, about two moves a second at a walk's speed, and are good to about half a second.
- **The mine's hall way shows on it.** It runs straight from the exit, vertex 4, by
  vertex 5, 11.6 m on and 2.2 px, to the loading place, 34.1 m and 6.6 px further,
  under the icon's blade. Both links run along the building's own x, which is east on
  a mine built unturned.

**The two approaches to the mine are one approach:**

| | first approach | second approach |
|---|---|---|
| comes in | from the east, round the building's north side, under its icon from 250.5 to 252.7 s | from the warehouse, in the open, at 4 px a second (about 20 m/s) to 342.0 s |
| the last 20 m before the exit | not timed: under the icon | **2.3 s**: (746, 306) at 342.0 s to (750, 306) at 344.3 |
| stands at the exit, (750, 306) | 253.9 to 255.1 s | 344.3 to 346.5 s |
| stands a pixel pair on, (752, 306) | 255.2 to 257.1 s | 346.6 to 348.3 s |
| under the blade | by 258.7 s | by 349.6 s |
| **exit to place** | **4.8 s** | **5.3 s** |

From the exit, the two take the same time to within that half second. At 342.0 s the mark of
the second is still 4 px, about 20 m, short of the exit and slowing, so counted from there the
approach comes to 8 s. The first approach's last 20 m ran under the
icon. Nothing else stood in the way: the nearest other mark was 20 px east of
the mine and moving north, away from it.

**The storage's approaches are the same shape.** The first stands at its exit 2.8 s (298.6
to 301.4 s) and is under the icon 4.9 s after reaching it. The second stands once 20 to 22 m
short ([below](#at-a-corner-short-of-the-storage)), then 1.5 s at the exit, and is in
4.0 s after reaching it.

**The engine does the same** (*measured* 2026-12-18,
`mission_03s_transport_stands_at_each_first_exit_and_walks_the_hall_way_in_the_recordings_time`).

| | the mine | the storage |
|---|---|---|
| the last 20 m before the exit | 2.2 s | 1.1 s |
| within 4 m of the exit, turning on the spot | 2.5 s | 2.7 s |
| from the exit to the place's work starting | 5.3 s | 5.5 s |

It stands at the exit alone, where the recording's mark stands again a pixel
pair on, and the sums agree. Its Wizard samples a state step ahead, so it
comes to rest about 3 m short of the exit and takes the vertex at speed; the test
takes the exit as the first time within 4 m of it.
Nothing read is missing at the exits:
- no link of either hall way carries a gate (`fortif.rlb`: the tails of the mine's
  4–5 and 5–3 and of the storage's 0–3, 3–1 and 1–2 are all −1);
- a walker waits for a vertex a clan mate has booked, unless it is escaping
  ([24-motion](../../24-motion/evidence/driving.md#a-leg-inside-a-building-and-its-doors)),
  and at the storage no other unit is there to book one
  ([below](#at-a-corner-short-of-the-storage)).

### At its place, until its task's takt

Status: *read* 2026-12-18, and *seen*.

A unit's task runs only
when its unit's timer fires. The unit takt (`Behavior.dll:0x10005110`, `MBehaviour` slot 56)
tests the timer `+0x938` first (`0x10005148`) and, when it has not run out, goes straight to the
walker's own (`0x100052c5`); only past it does it run the task stack's takt (`0x10034a30`, called
at `0x10005228` and `0x1000526d`), which runs the head task's. The timer is 448 ms and up to 448
more, drawn again as it fires ([24-motion](../../24-motion/evidence/driving.md#a-legs-points-and-their-times)).
The stack's two other callers are a building's takt (`0x100054fd`) and the behaviour's own for a
head task of type 24 (`0x10004db5`). So the transport's takt (`0x10032000`):

- **puts it to its work at one takt.** Heading for the storage, it asks whether the walker is
  idle (`0x1003dd80`) and whether the unit's place is the storage's unloading vertex, the
  storage pick's `+0x64` and `+0x68`; with both it sets state 4 and returns (`0x10032613`–
  `0x1003264e`). The mine's is the same with `+0x58`, `+0x5c` and state 2 (`0x100324e9`–
  `0x1003252c`). Nothing else is done at that takt.
- **moves ore from the next.** Each takt it moves 100 a second of the time since its last, its
  `+0x50` (`0x1003200e`–`0x1003202d`; the stack writes the same field after each takt it keeps,
  `0x10034a6d`), so the first ore goes 448 to 896 ms after the state is set, all of that time's
  share at once, and every share after it the same way.

So a transport that comes to rest stands its walker's 0.7 s of rest points, then up to a timer's
run for its task to see the walker done, then a whole one before any ore moves: 1.1 to 2.5 s from
the body stopping to the Ore bar starting (*derived*). Leaving is the same takt: the one that
empties or fills sends it off.

- *Seen*: the mark settles on its last pixel 0.9 s (304.0 s) and 0.8 to 1.0 s (394.6 to
  394.8 s) before the bar starts to fill. A body slowing onto its place reaches that last
  pixel, 5 m, before it is still. The bar ends 1.5 to 2.0 s and 0.5 to 1.4 s before the mark
  moves again.
- *Measured on the engine* 2026-12-18: it runs a transport's round at its unit's full takt
  alone, moving 100 a second of the time since the last. Its body comes to
  rest 1.4 m off each place, its walker is seen done 0.27 to 0.5 s later, and the bar starts 1.0
  and 1.3 s after the body stops. It leaves 0.77 s after the unloading ends.

### At a corner short of the storage

Status: *seen*, *read*, and *measured* on openparkan's engine.

On the second of its two crossings to the storage the recording's transport stands still for about
1.5 s in the open, 20 to 22 m short of the storage's exit.

**Where, and how long** (*seen* 2026-12-23). A mark moves a whole step at a time because its place
is held to 1/256 of the map's 1,996.1 m, 7.797 m, and not because the map waits, so the frame in
which it steps times the body across that line to 1/30 s. By the lines the transport crosses x 682.5
at 387.47 s and
x 674.5 at 389.70 s, y about 861.5 all the while: **2.23 s for 8 m, at the corner (678.4, 861.6)
where areals 76, 597 and 67 meet**, 20 to 22 m from the exit at (661.1, 851.4). Its slowing
in and its start out take their share, and it is still from about 387.9 to between 389.2 and
389.4 s. Its mark holds (699.5, 319.5) from 387.6 to 389.6 s; it moves 13.5 m in the half
second to 387.5 s and 10.6 m in the half second to 390.0 s. The stand is the body's and not the
map's: every frame of the recording there differs from the last, and every other mark on the map
moves through 387.5–389.5 s.

**No unit is in the way** (*seen* 2026-12-18). The map was read ten frames a second from 380 to
393 s, every blob of the marks' colour that is not on the icons followed, five of them. The
transport's comes from the mine at (730, 305), stands on (699.5, 319.5), and then on
(695.5, 322.4), the exit, from 390.6 to 392.2 s. The nearest other mark, at (701.8, 329.5), is a
warbot of the player's that came down the same road from the north-east 9 s ahead of the transport,
at about 5 m/s, and stops at about 389 s, 47 to 56 m south of it by two readings; the rest are
more than 90 m off, two east of the mine moving north and one under the storage's icon.

**A clan mate's booking does not hold it** (*read* and *seen*). A walker waits wherever a unit of
its clan holds a vertex among its next two places or the run of hall-way places after them
(`Behavior.dll:0x10040f90`), and the transport's run at the stand is the storage's exit 0 and
vertices 3, 1 and 2. The storage's hall way is three pieces that do not meet: {0, 3, 1, 2}, {4 … 15},
and {28 … 41} with the south-west exits 39, 40 and 41 (`fortif.rlb`'s links), so only a unit that
came in by exit 0 could hold that run. Swept four frames a second from 300 to 395 s, no mark but the
transport's goes to exit 0; the warbot passes it 40 m east, and the two blobs at the icon's foot,
(681, 343) and (687.5, 343) at 342 to 346 s and 358 to 362 s, are by the south-west exits.

**What holds it is the way through the sliver at the corner** (*read* and *measured* 2026-12-20,
[24-motion](../../24-motion/evidence/routes.md#the-global-path)). A step of the way queues no point on the
edge it crosses but one 0.2 m and more back into the areal it leaves and one 0.5 m and more on
into the next, each with its own areal, so the local path runs on every leg inside an areal; and
no point of a walker's leg is due less than 0.2 s after the one before
(`Behavior.dll:0x1003b12b`–`0x1003b13a`, whatever the leg's length), while the trajectory is grown
to three points at a time on the walker's takt, 448 to 896 ms apart. Areal 597 is a thin
triangle between (678.4, 861.6), (690.1, 873.3) and (623.8, 873.3), a sliver 11.7 m deep between
areal 76 and areal 67, which the
storage's ring breaks. A way in through 597 crosses two edges within a few
metres of that corner, at angles of 20° and 37° to the walk, and queues four points round it:
on one of the engine's draws (680.7, 863.6), (680.2, 864.1), (677.7, 862.0) and (677.5, 861.3),
0.7 to 3.2 m apart. They are due 0.2 s apart, 0.8 s for what the body covers in 0.17 at 24 m/s;
it reaches the last of them early, its trajectory has nothing past it, and it stands where it is
until the next takt cuts the leg to the exit's approach.

**On the engine** (*measured* 2026-12-23). Its way through 597, (862, 947), (805, 934), (681, 864),
(680, 864), (678, 862), (678, 861), (663, 854), crosses the lines before the corner at the
recording's times to 0.1 s: the way is the recording's. Of 600 walks planned through 597, half
at 60 frames a second and half at 20, 54 stand at the corner, 9%, each once for the 0.75 s its
Wizard holds a machine with nothing to follow, and the longest takes 1.72 s over the 8 m. One
stand, watched on 2026-12-20, is dead still at (677.9, 862.2), 20.0 m from the exit, from 32.65 to
33.35 s: its Wizard runs dry at 32.60 s and is given the leg to the approach at the next takt,
32.75 s. Of 43 first walks through 597 played that day, 3 stood, 0.73 to 0.98 s at 20.0 to 21.9 m
from the exit, and the other 40 passed at 4.3 m/s and more at their slowest. Walks planned
elsewhere never stood there: none of 12 over four draws of the whole round, nor of 6 first
walks. Two that stand 0.2 s at (641.6, 830.4) do so on the storage's vertex 1, inside
the hall way.

**How often the game's own draws take 597** (*measured* 2026-12-23). The game draws with the C
run-time's `rand()`: its state × 214,013 + 2,531,011, bits 16 to 30, over 32,767. Of 20,000
searches from the mine's place to the storage's, 2,591 go through 597 with that generator, **13.0%**,
and 2,553, 12.8%, with the engine's own; the commonest way comes 14,073 and 14,020 times, the
recorded crossing's other way 2,094 and 2,082. So the engine's generator does not lean the search,
and one of two crossings through 597 is a chance of about 24%.

**What makes the stand as long as it is, is not established.** The
recording's 1.5 s are as long as two of the Wizard's holds (*inferred*, no other cause being
found). What would keep the walker from handing over for a second one is
not known. Read again and found as the engine has them: the unit's two timers and that both
call the walker's takt (`Behavior.dll:0x10005110`, `0x10005300`), the hand-over, the leg cutter,
which cuts a walker's leg only every 7,777 m (`0x1003a60f`–`0x1003a625`), and the bookings.
It is left there (2026-12-23, by the player's word): 0.75 s at one corner, on about one trip in a hundred
of the engine's, 13.0% through 597 and 9% of those standing, and the walk with the stand in it takes no
longer than the one without.


## Building the warbots

### A warbot from the Large Factory

Status: *read*, and *measured*.

- **Cost.** A build of *SSW-X Warrior* is priced as 125.6 ore and 72.7 power
  ([38-designs](../../38-designs/evidence.md#the-price)). The ore is divided by the
  Large Factory's efficiency of 5, giving **25.12**. The time budget is 5 s.
- **Power** comes in at `KPD × Use_Power` = 20 a second, so it is collected
  in **3.6 s** and then stops.
- **Ore** sets the pace:
  - **25.1 s** with the mine alone;
  - **12.6 s** once the storage holds ore.

### Against the recording

Status: *seen*.

The recording is sampled every 2 s on the resource rows and every 5 s on the
panel. Each build's power collection shows as an Energy dip toward 50%, so the
dips time the builds. The first build starts when batch is clicked. Each later
one starts as the bot before it is finished, because batch production gives the
file again on the frame the factory is idle
([36-factory](../../36-factory/evidence.md#production)).

| build | its power drawn (dip) | its bot done | predicted done | the bot seen |
|---|---|---|---|---|
| 1 | 217.8–221.4 s | 260.7 s | mine digging from 235.3 s, + 25.1 s = 260.4 s | *SSW-4 Warrior [escaping]* at 261 s |
| 2 | 260.7–264.4 s | 286.6 s | 285.8 s | *SSW-5* at 291 s |
| 3 | 286.6–290.2 s | 308.3 s | 18.3 ore from the mine by 304.9 s, when the first unloading starts, the rest at 2 a second: 308.3 s | *SSW-6* at 311 s |
| 4 | 308.3–311.6 s | 320.7 s | 320.9 s | *SSW-7* at 321 s |
| 5 | 320.7–324.7 s | — | 333.3 s | *SSW-8* at 341 s; no further dip |

- **The mine**:
  - the Ore bar reads 3% at 238 s, 5% at 240 s, 7% at 242 s, 9% at 244 s and
    11% at 246 s: digging at 50 a second, from about 235.3 s;
  - 41 s of construction sphere before that puts the mine's creation at about
    194 s, which is when the Energy row drops to 89%;
  - it stays at 11% (500) from 246 s until the first unload.
- **Build 1's power** is in by 221.4 s, but the build waits on ore until the
  mine has dug.
- **The Ore row** is up from 178.5 s, reading 0% in red with its figure
  blinking. It stays at 0% until the mine digs: the storage is empty and no
  mine exists.
- **The minds.** Read off the factory panel every half second while it is
  open (the figure at (344, 129) of the 640 × 480 panel):

  | s | Available CPUs | what holds the 7 |
  |---|---:|---|
  | 211–212.5, 215–217.5 | 4 | the hero, the builder, the transport |
  | 218–221 | 3 | and build 1's reservation, from 217.8 s |
  | 221.5–223 | 4 | the clan's takt has swept the reservation |
  | 260–261 | 5 | the builder is gone |
  | 261.5 | 3 | SSW-4, and build 2's reservation |

  - **The builder is gone at 237.1 s.** Its page shows *SWB-2 Builder \[no
    order\]* with the cursor on its *Explode!* button (6244), the tooltip up,
    from 236.4 s; by 237.1 s the page has closed and its marker is gone from
    the dome. Its mind comes back by the clan's next takt, whose check of the
    clan's units frees a dead one's (`ai.dll:0x10003e40`).
  - **Five warbots on four free minds** is then the rule, not an exception:
    with the builder's mind back there are five, SSW-4 to SSW-7 take four, and
    build 5 starts at 320.7 s on the last. SSW-8 takes it, and the batch
    restart finds none free: no sixth build.
  - Build 1's reservation went between 221.0 and 221.5 s, 3.2 to 3.7 s after
    it was made: a takt's 7 to 8 s leaves room for that anywhere.

## The whole base in one list

### For an engine

Tick the economy on its own timers, per clan:

1. **Buildings.** Each building has its profile by Type, its efficiency (the
   class-26 value), its held ore and its ore maximum.
   - A mine's maximum is 500, a storage's 4,000, a transport's and a builder's
     2,000.
   - A consumer's maximum is its task's request.
2. **A mine** is given order 10 as it joins, and starts it; a built one's waits
   under its construction sphere's task, drawing from its making, and is started
   again as the sphere ends. While the order runs, the mine:
   - digs `dt × 50 × KPD` a takt into a running total capped at 500;
   - sets its held ore to that total;
   - draws 1 power a second while its order runs;
   - with `KPD` below 0.1, zeroes both its total and its held ore;
   - with no lode within 250 across the ground, refuses the order.
3. **Every 192–255 ms**, per clan:
   - every mine and storage offers `min(held, dt × KPD × 1)`;
   - every consumer asks for maximum − held;
   - both are shared by `min(1, offered / asked)`, and each holder gives its
     share.
4. **A build** (paid; `FreeBotNum` 0):
   - its ore cost is the design's price over the factory's efficiency;
   - power comes in at `KPD × Use_Power × dt`, 20 a second in the Large Factory,
     and the draw stops once it is collected;
   - its ore request each takt is `(cost − collected) × k × KPD × 0.2 + 0.07`;
   - it takes what arrived since;
   - it is done when time (5 s), ore and power are all in, and its progress is
     the smallest of the three.
5. **A transport**:
   - loads at 100 a second up to 2,000 (a full mine gives it all);
   - walks to the storage and unloads at 100 a second while there is room;
   - walks back, and repeats; each walk is the walker's, from rest at one place
     out of its building's hall way by the first exit and in by the other's to
     rest at the other, 22 to 25 s on Mission 03, not the straight line.
   - Standing in the mine's loading place it is also given the mine's
     `KPD × 1` a second, over the place's occupants; in the storage's unloading
     place it gives nothing by itself.
6. **Energy** = (the player clan's power out − its batteries' losses since the
   last step) over every clan's power out.
   - Every building draws 0.01 a second.
   - A working mine draws 1 more, a factory collecting a build's power 4 more.
7. **The rows** show ore held in mines and storages over 4,500, and Energy,
   each stepping one point toward its target every fourth frame at 60 frames
   a second.
8. **`prebuild`** pushes each named design into the factory's recent projects,
   the last named first.
9. **Minds.** Free minds are the clan's 7 less every live robot and every
   build started since the clan's last takt; each takt (7 to 8 s) forgets the
   builds. A finished bot takes a mind, and is not made when none is free.
10. **Batteries** are the fitted parts': 16 held in the storage and the mine,
    32 in the Large Factory, each part giving up to 500 a second, so a tick
    gives at most what the batteries hold.
