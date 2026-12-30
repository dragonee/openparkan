# History

## Closed on this page

- **Q:** Whether a clan's AI re-orders a build that was refused for want of a
  mind.

  **A:** It does not: **it drops it**, and the guess this line rested on was
  backwards. `op5` is `!=`, not equality, so all 9 handlers mark the problem
  `ST_SOLVED` when `fn15` does not answer 1; and 8 of the 9 never order at all
  without a free mind, because they open on `if dFreeMindNumber <= 0`. The
  problem comes back only when one of the 108 raises in the corpus wants a
  robot again ([The bot
  limit](evidence/ore.md#the-bot-limit-is-the-clans-mind-count)).

- **Q:** **Why a problem marked solved does not block the next raise of its want**,
  the raise's duplicate test matching on code and two parameters alone — and
  what ends the problem of a build the factory did take.

  **A:** **Read**: `fn8`
  retires the record for `ST_SOLVED`, code and parameters zeroed, before it
  writes the state; and a taken build's problem is retired by the clan's takt
  once the factory it holds has nothing doing, or is lost
  ([15-behaviour](../15-behaviour/evidence/planner.md#what-ends-a-problem)).

- **Q:** **Which of Mission 03's units hold a mind, and what the factory's "Available
  CPUs" counts** as a build runs: the 4 from 221.5 s, when the finished bot
  should hold the mind its build reserved, and the five warbots built on four
  free minds.

  **A:** **Read**, and *seen*: a build's reservation lasts only until
  the clan's next takt, whose sweep (`ai.dll:0x10006580`) frees every entry
  naming no object, and a reservation's 0 names none, so the figure is back at
  4 by 221.5 s. The builder is gone at 237.1 s, which gives its mind back: the
  panel reads 5 at 260 s, and five warbots take the five. The completion drops
  the clan's first reserved entry (`Behavior.dll:0x1002a7e5`), and a bot
  finished with none free is not made (`0x1001d4a6`)
  ([The bot limit](evidence/ore.md#the-bot-limit-is-the-clans-mind-count),
  [against the recording](evidence/mission-03.md#against-the-recording)).

- **Q:** **The ore an ore place moves by itself**: which way it goes, what `0x208`
  is, what the tick's divisor is.

  **A:** **Read**: a mine's loading place gives the
  unit the smaller of the mine's `KPD × Transfer_Ore_OffBoard` and the unit's
  `Transfer_Ore_OnBoard`, 1 a second at a small mine; a storage's unloading
  place takes from a transport the smaller of its 20 and the transport's
  `KPD × 100`, which is 0, a unit having no efficiency component; a builder
  there is given to. The divisor is the place's occupant count. `0x208` is the
  behaviour's "not simulated here" word, which only message 7 with argument 2
  sets: 0 in single play
  ([The ore a place moves by itself](evidence/mission-03.md#the-ore-a-place-moves-by-itself)).

- **Q:** Which controllers a building's control system gathers its batteries and
  efficiency from.

  **A:** **Read**, and *measured*: its root's slots with the
  internal parts fitted into them, so on 53 of the 76 building assemblies the
  `i_pws_f_*` parts' 8 held and 500 a second each stand in the root's 19.5 to
  20 and 50 to 52; efficiency is the root's on all 76
  ([A building's batteries](evidence/power.md#a-buildings-batteries-are-the-parts-fitted-into-its-slots)).

- **Q:** The random sources of the economy's two timers.

  **A:** **Read**: the
  distribution step's is `Behavior.dll`'s own `rand()`, unseeded and shared by
  the module; the power tick's a 16-bit shift register every controller's tick
  steps ([How often](evidence/power.md#how-often-and-where-it-settles)).


  **Q:** Still open: the `Ngi32.dll` import that seeds the register
  (`Control.dll:0x1000dc34`), and the 65 other callers of `Behavior.dll`'s
  `rand()` between two distribution steps.

  **A:** **Read**: ordinal 52 is
  `ngiGetClocks` (`Ngi32.dll:0x100045b0`), the processor's time-stamp counter,
  called by a static initialiser as the module loads, so no two runs share a
  seed. The other callers are 111 sites in 41 functions, 15 of them on the
  timers every object's takt runs; a building's takt alone draws every 64 to 127
  ms, so on Mission 03 at least one draw per building falls between any two
  steps, a count the frame rate sets. Only the draws' spread holds from run to
  run, and one stream of the step's own keeps it
  ([What else draws on the step's stream](evidence/power.md#what-else-draws-on-the-steps-stream)).

- **Q:** Whether a building's parts are attached as a robot's are: the part loop
  (`Behavior.dll:0x1001cd40`) was not followed for a building, and the building
  batteries — 16 to 32 held and 1,000 to 2,000 a second on 53 of 76 assemblies —
  stand on it.

  **A:** **Read**: they are. A placed building is made by
  `ArealMap.dll`'s copy of `CreateObjectFromScheme` and a built one by
  `Behavior.dll`'s, and both run a building through the same child loop and part
  loop as a robot (`ArealMap.dll:0x100158d6`, `Behavior.dll:0x1001da86`); the
  building's object sends the part message on to the agent it wraps
  (`Terrain.dll:0x10057b55`), whose attach is a robot's
  (`AniMesh.dll:0x10001468`)
  ([A building's batteries](evidence/power.md#a-buildings-batteries-are-the-parts-fitted-into-its-slots)).

- **Q:** Whether a clan whose design pick the factory refuses builds at all, and
  what the factory refuses.

  **A:** **Read**, and *measured*: a mind, a scheme that
  will not open, a size, and a paid bot's technology — never ore or power — and
  a refused order ends the problem as solved, so the clan draws again at its
  next want. The pick is already kept to the designs the clan's tree has
  researched, and over the 9 by-name clans placed with a factory every design
  within the spread fits it, so neither the size nor the technology refuses a
  shipped clan's own pick
  ([36-factory](../36-factory/evidence.md#what-the-start-refuses),
  [15-behaviour](../15-behaviour/evidence/designs.md#what-each-clan-may-build)).

- **Q:** How a building's gun capacitor refills, and how the power tick spends a
  battery of capacity −1, a *Tiny Tower*'s.

  **A:** **Read**, and *measured*: a
  building's guns are served on its own power tick from its batteries, on
  channel 4 after its efficiency, repair, shield and deflector, as a unit's are;
  and a battery below 0 is held to no store (`Control.dll:0x100229f4`), gives
  its output × its condition every second and is never drained (`0x10022a80`)
  nor written (`0x1002bb0e`), and the fill answers 1 at it (`0x1002b46f`). Every
  one shipped is −1: the 17 *Tiny Tower*s' at 1,000, beside a fitted 31,000;
  the animals' at 250; the bunkers' at 15 to 25 and the generators' at 55
  ([A battery no capacity holds](evidence/power.md#a-battery-no-capacity-holds)).

- **Q:** **The 13 s a recorded transport round takes** beyond two walks at full speed:
  its held speed on Tut_3's slopes and the distance between its two places are
  not measured.

  **A:** **Measured**, and narrowed to 3 to 4 s: the places are 380.3 m
  apart, not the 429 m from the lode to the storage's origin, and a walk between them
  is not a straight line at top speed but 411 to 438 m from rest in one hall way, out
  by its first exit and in by the other's, to rest in the other, 22.0 to 25.3 s on
  openparkan's engine. Re-timed a frame at a time, the recording's round is 90.7 s
  (unloadings at 304.9 and 395.6 s), and 70.6 s from one's end to the next's start;
  the engine's is 87.1 to 88.0 and 67.1 to 67.9, and it was right as it stood.


  **Q:** Left: the recording's second approach to the mine, 8 s from its first exit to its
  loading place against 4.5 s on the first and 4 to 4.5 in the engine.

  **A:** **Seen**
  2026-12-15: the same approach, timed from further out. Re-timed against the mine's
  hall way on the map (the exit, vertex 5 2.2 px on, the place 6.6 px beyond), both
  approaches stand at the exit and again a pixel pair on, and take **4.8 and 5.3 s**
  from the exit to the place, the same to one refresh of the map. The 8 s began at
  342.0 s, 20 m short of the exit, where the transport was slowing; the first
  approach's last 20 m ran under the mine's icon and was counted on the land. The
  engine takes 2.2 s over those 20 m against the recording's 2.3. It stands 3.2 s
  about the exit and is at the place 5.1 s after reaching it, and at the storage 2.75
  and 5.4 s against 4.9 and 4.0. The engine was right
  ([A transport's round](evidence/mission-03.md#a-transports-round)).


  **Q:** *Left 2026-12-15*: the two walks across the land, 411 to 438 m each in the engine's 22.0
  to 25.3 s.

  **A:** **Seen** 2026-12-15, and narrowed: the land is not where the time goes.
  Tracked ten frames a second on the map, the recording's crossings from exit to exit take
  13.5 and 14.6 s against the engine's 12.2 to 14.5. The third takes 14.3 s, with one stand
  of 1.9 s 20 m short of the storage's exit. The hall ways agree to 0.3 s. Of the round's
  3.9 s (91.0 against 87.1, place to place), about 2 s is at the places: the recording stands
  1.4 to 1.8 s longer at the storage, 0.8 to 1.0 s of it between the mark settling and the
  Ore bar starting, and 0.4 to 0.9 s longer at the mine. The engine's transport unloads within
  a frame of stopping, having come in at 11.7 m/s.

  **Q:** Left: what holds the game's transport at
  its place before the transfer begins, against the read's 0.7 s of settling and a takt timer.

  **A:** **Read** 2026-12-18: its task's takt, which runs only on its unit's 448 to 896 ms timer
  (`Behavior.dll:0x10005148`, the stack's takt at `0x10005228`). The takt that finds the walker
  done on the place sets the state and does nothing more (`0x1003264e`); the ore moves from the
  next, 100 a second of the time since the last (`0x1003200e`–`0x1003202d`). So 0.7 s of rest
  points, up to a timer's run and a whole one: 1.1 to 2.5 s from rest to the bar, as read. The
  engine ran the round every frame; it now runs it on the unit's full takt, and its bar starts
  1.0 and 1.3 s after its transport stops. Its round is 87.6 s against the recording's 91.0, the
  1.9 s stand short of the storage's exit still not seen
  ([A transport's round](evidence/mission-03.md#a-transports-round)).

  **Q:** Left 2026-12-18: what holds
  the recording's transport in that stand, and where the other 1.5 s go.

  **A:** *Narrowed*
  2026-12-18: not another unit, nor a way the search draws. Read again ten frames a second,
  the transport stands about 26 m short of the exit from 387.6 to 389.6 s with no other mark
  within 50 m, the nearest 56 m south and itself still; and twelve draws of the engine's
  search bring its transport to rest nowhere between 4 and 40 m of that exit. What holds it,
  and the other 1.5 s, are not established
  ([A transport's round](evidence/mission-03.md#a-transports-round)). *Narrowed again* 2026-12-18, placed but
  not explained: on the engine's map the stand is (681.9, 867.6), on a whole areal beside the
  one the storage's ring breaks, where the engine's walks pass it 1.5 to 9.1 m off at 20 to 24
  m/s turning onto their last straight into the exit's approach, 23 to 34 m out: where the walk
  leaves the open land for the areals about the ring, whose contour the game's local path runs
  and the engine does not. That the contour holds it is *inferred*. With the sub-areals measured
  as read the engine's round is 86.5 s, 4.5 s short
  ([A transport's round](evidence/mission-03.md#a-transports-round)). *Narrowed a third time*
  2026-12-20: the contour's walk is read and in the engine, and holds nothing there. The way in
  runs from a waypoint 8 m from the stand to the exit's approach clear of the ring, so the
  generator queues nothing on it, and over eight draws, 24 walks to the storage, the transport
  stands nowhere between 4 and 40 m of the exit; the round is 87.8 s, 3.2 s short.

  **Q:** Left: what
  the global path queues about a step into a broken areal besides its waypoint
  (`Behavior.dll:0x10036f6f` on, `0x10037dea`–`0x100381d5`), and whether the game runs the local
  path on that leg at all, which the areal map's answer for the waypoint decides.

  **A:** **Read and
  seen** 2026-12-20, in its place: a step queues no point on the edge it crosses but one either
  side of it, and the local path runs on every leg inside an areal. The recording's stand is in
  areal 597, the sliver at the corner where 76, 597 and 67 meet, and a way through it queues four
  points round that corner 0.7 to 3.2 m apart, each due 0.2 s after the last
  (`0x1003b12b`–`0x1003b13a`): the body outruns them and stands until the walker's next takt. On the
  engine 6 of 100 first walks go through 597, and 1 of the 6 stands 0.73 s at 20 m out, 1.0 to 1.5 s
  on the map's pixel (699, 320) against the recording's 2.0 s on (699.5, 319.5); the round is
  88.4 s, and 87.5 to 90.2 over four draws.

  **Q:** Left: the stand's half second to a second more on the
  recording's map, how often a walk through 597 stands, and the round's other 2 s.

  **A:** *Measured*
  2026-12-20: 43 of 400 first walks go through 597 and 3 of them stand, 0.73 to 0.98 s dead still
  at the corner, 1.5 s on one map pixel against the recording's 2.0, one redraw of the map. A clan
  mate's booking cannot hold it there: the storage's hall way is three pieces, and only a unit in by
  exit 0 could hold the transport's run, which none in the recording is.

  **Q:** Left: the half second on
  the map, how often the game's own draws take 597, and the round's other 2 s.

  **A:** *Measured*
  2026-12-23: the map is drawn every frame, and the transport stands about 1.5 s at the corner
  itself, (678.4, 861.6), as long as two of its Wizard's holds of 0.75 s where the engine's 54 stands in 600
  walks through 597 are each one; the game's own `rand()` takes 597 on 13.0% of 20,000 searches
  against the engine's 12.8%; and the round's 2.5 s are in no one piece of it, each recorded piece
  inside the engine's spread over 298 rounds. **Left**: what holds the walker's hand-over for the
  second 0.75 s
  ([A transport's round](evidence/mission-03.md#a-transports-round)).

- **Q:** When a built mine's order 10 starts: *derived* to wait behind its construction
  sphere's, while its draw is *seen* from the moment it appears

  **A:** (queued 2026-12-13
  from the engine's stand-ins). **Read** 2026-12-18: it starts first, as the mine is
  made. `AddObjectToGame` ends with the game message 1 (`World3D.dll:0x100082ea`), on
  which `iron3d.dll`'s record setup gives the mine order 10, replacing
  (`0x10032e42`); the stack is empty, so the order starts and its start calls
  `SetPowerUsage(Use_Power)`. Only then does `CreateObjectFromScheme` give order 18 to
  the start (`Behavior.dll:0x1001e05b`), which goes on top of the mine's task and leaves
  it standing. The stack runs only its head's takt (`0x10034a56`), and starts the mine's
  task again when the sphere's ends (`0x10034b0f`), with a fresh clock. So the draw from
  the making and the dig from the sphere's end are one mechanism, and the engine, which
  drew from the making and dug from the sphere's end, was right; its stand-in is gone
  ([Which order runs first](evidence/mission-03.md#a-mine-digs-to-500-and-then-a-draw-does-not-empty-it)).

## Closed from the queue

### Motion, ground and controls

- **Q:** **Why Mission 03's transport takes 3 to 4 s longer over its round than the engine's**, what is
  left being in its two walks across the land.

  **A:** narrowed 2026-12-15, seen, the premise corrected;
  queued again as what holds the transport at its place. Tracked ten frames a second on the satellite
  map and carried onto it from the engine's own positions, both exits within 0.7 px, the land
  **agrees**: 13.5 and 14.6 s exit to exit against the engine's 12.2 to 14.5, a third crossing of
  14.3 s holding one 1.9 s stand 20 m short of the storage's exit (387.3–389.2 s; *read again
  2026-12-18* at ten frames a second, about 2 s some 26 m short, 387.6–389.6 s). The hall ways agree
  to 0.3 s. Of the round's 3.9 s (91.0 against 87.1 place to place) about 2 s is at the places: the
  recording stands 1.4 to 1.8 s longer at the storage, 0.8 to 1.0 s of it between the mark settling
  and the Ore bar starting, and 0.4 to 0.9 s longer at the mine. The hall-way test now pins the land
  crossing at 12 to 15.5 s too ([23-economy](evidence/mission-03.md#a-transports-round)).

- **Q:** **What holds Mission 03's transport at its place before the transfer begins**, about 2 s of
  the 3.9 by which its round outlasts the engine's

  **A:** closed 2026-12-18, read and measured, **the
  engine wrong and fixed: the task's takt**, the rest of the round queued. A transport's task runs only
  when its unit's timer `+0x938` fires (`Behavior.dll:0x10005148`, the stack's takt at `0x10005228` and
  `0x1000526d`), every 448 to 896 ms. The takt that finds the walker idle on the unloading vertex only
  puts it to state 4 (`0x1003264e`; at the mine state 2, `0x1003252c`), and ore moves from the next, 100
  a second of the time since the last (`+0x50`, `0x1003200e`–`0x1003202d`): 1.1 to 2.5 s from rest to
  the Ore bar starting, as read, against the recording's 0.8 to 1.0 s from the mark settling on its last
  pixel. The engine ran the round every frame and unloaded within a frame of stopping; on the unit's
  takt its bar starts 1.0 and 1.3 s after the transport stops, it leaves 0.77 s after unloading ends,
  and the round is 87.6 s, where it was 87.1, against the recording's 91.0
  ([23-economy](evidence/mission-03.md#a-transports-round)).

- **Q:** **What holds a walker's hand-over for a second 0.75 s**, at the corner where Mission 03's transport
  stands

  **A:** closed 2026-12-23 **unanswered, by the player's word**: it is not worth more work. The engine's
  transport stands there on about one trip in a hundred (13.0% of its searches go through areal 597, and 54
  of 600 walks through it stand), once for 0.75 s where the recording's stand is about 1.5; the walk with
  the stand in it takes no longer than the one without; and everything read about it is as the engine has
  it, so a change would be a guess in what moves every walker. That the stand is two holds stays *inferred*,
  and their cause *not established*
  ([23-economy](evidence/mission-03.md#a-transports-round)).

### AI, scripts, packages and economy

- **Q:** Whether a clan's AI re-orders a build refused for want of a mind

  **A:** closed 2026-09-18: **it
  drops it, at every level**, and the page's derived claim was backwards. `op5` is `!=`, not `==`, so
  all 9 `ORDER_BUILDING_CONSTRUCT` sites — one per script, every one in `PBM_ROBOT_NEEDED_Start` — mark
  the problem *solved* and return when the order was **not** taken, and nothing in the handler orders
  again. 8 of the 9 never try without a mind at all, opening on `if dFreeMindNumber <= 0`. Because the
  problem is marked solved rather than left standing, the duplicate test no longer blocks it, and the
  108 raises of `PBM_ROBOT_NEEDED` across 13 scripts bring it back when something wants a robot. The
  engine's factory already refuses correctly and queues nothing ([23-economy](README.md)).

- **Q:** What a mine's ToMine does to its output

  **A:** closed 2026-09-18: it **bounds** the output and
  never scales it — the rate is `Mine_OrePerSecond × KPD` whatever the lode holds — but **the bound
  bites at half**. A takt digs, takes `ToMine − total` before either changes, then adds the dig to the
  total *and* takes the same dig off `ToMine`, ending when that pre-dig gap was no more than the dig. So
  the two meet half way and a lode of 600 yields 350. Measured over all 29 missions: 15 placed mines in
  8 missions, each with exactly one lode within 250, none carrying less than twice the 500 a mine may
  hold — so no shipped mine is ever bounded by its lode and the fix is fidelity, not behaviour. Control:
  6 of the 95 other buildings in those missions also stand within 250 of a lode. Fixed, with the final
  dig now banked on the ending takt ([23-economy](README.md)).

- **Q:** [M12] When a built mine's order 10 starts

  **A:** closed 2026-12-18, **read**: **as the mine is
  made, before its sphere's.** `CreateObjectFromScheme` hands the building to `AddObjectToGame`
  (`Behavior.dll:0x1001df80`), whose game message 1 (`World3D.dll:0x100082ea`) has iron3d's record
  setup give every mine order 10, replacing (`iron3d.dll:0x10032e42`); the stack's head is its own
  idle stop (`0x1000fa00`), so the order starts, and its start sets `Use_Power` (`0x1002cf49`). Only
  then is order 18 put at the head (`0x1001e05b`), over the mine's task, which it neither stops nor
  clears; the stack runs its head's takt alone (`0x10034a56`), and the sphere's task ending starts
  the mine's again on a fresh clock (`0x10034b0f`). So the recording's draw from 194 s and dig from
  235 s are one mechanism. A second way in: a mine's building takt gives the default order 10
  whenever its head is a 0 or a stop (`0x10005516`–`0x1000554a`). The engine had it right, and its
  stand-in became a note
  ([23-economy](evidence/mission-03.md#a-mine-digs-to-500-and-then-a-draw-does-not-empty-it)).
  *Coordinator re-read*: the order 10 at `0x10032e42` and the `push 2` before the call at
  `0x1001e05b`.

### Mission 02, *The Constructor*

- **Q:** The minds: the recording's factory shows the hero holding one of the player's two, the same question as Mission 04's which unit holds none.

  **A:** closed 2026-09-21; it had been inferred from the recording's figure, and is now **read**. The mission loader places the kind-1 list with create flag 8 unless the game is the auto-demo (`0x100774d1`), and `ArealMap.dll`'s create takes a free mind for every non-building with that flag (`0x100152ba`) and writes the new object's id into it (`0x10015f24`); with none free the unit is not made at all. All 296 placed robots are kind 1, the 37 heroes among them, so **the hero holds a mind**. A unit the hero's Enter takes holds none — `Capture` writes no mind (`Behavior.dll:0x10009051`) — which **settles Mission 04's line** below. Control: the same search finds the factory's claim (`0x1001e0e0`) and reservation (`0x1002a348`). The engine was right ([23-economy](evidence/ore.md#the-bot-limit-is-the-clans-mind-count)).

### Mission 03, *The Field Base*

- **Q:** Why the recording's transport round is 13 s longer than two full-speed walks

  **A:** narrowed
  2026-12-15 to 3 or 4 s, and **a premise of docs/23 corrected**: the 13 s was its table's own, each
  walk taken as the 429 m from the lode to the warehouse's origin at 23.98 m/s. The mine's loading place
  and the warehouse's unloading place are 380.3 m apart, each a hall-way vertex 45.6 m (`fr_l_mine`'s
  4-5-3) and 45.4 m (`fr_l_store`'s 0-3-1-2) in from its building's first exit, no door on either way,
  and a walk runs from rest in one hall way to rest in the other: on the engine's own trace 411 to 438 m
  in 22.0 to 25.3 s, standing 0.45 to 0.73 s before it moves, 2.6 to 4.5 s on each hall way, and only
  12.2 to 15.6 s above 20 m/s. The recording, re-timed a frame at a time by the Ore bar's edge, unloads at
  304.9–325.0 and 395.6–415.7 s, 90.7 s start to start (docs/23's 91.5 came from samples 2 s apart), and
  its mark on the satellite map stops 1.5 to 2.5 s at each building's first exit on the way in; the
  engine's round is 87.1 to 88.0 s, pinned by an install test within 4.5 s of it. The engine was right;
  the second approach's 8 s is queued ([23-economy](evidence/mission-03.md#a-transports-round)). *Corrected 2026-12-15 by the twentieth round*: the 8 s was timed from 20 m short of the mine's exit,
  and from the exit the second approach took 5.3 s.

- **Q:** Why the recording's transport takes 8 s from the mine's exit to its loading place on its second
  approach, where its first takes 4.5 s

  **A:** closed 2026-12-15, *seen*, **the engine right, and a premise
  of the nineteenth round corrected**: **it does not.** Re-timed at 10 frames a second against the mine's
  hall way on the satellite map (the exit at vertex 4, vertex 5 11.6 m on, the place 34.1 m on):
  - both approaches stand at the exit, 253.9–255.1 s and 344.3–346.5 s, and stand again a pixel pair on;
  - they reach the place 4.8 and 5.3 s from the exit.

  The 8 s was timed from 342.0 s, the mark 4 px (about 20 m) short of the exit and slowing from 20 m/s.
  The first approach ran that stretch under the mine's icon, where it was counted in the land walk. The
  storage's approaches are alike: 2.8 and 1.5 s at its exit, then 4.9 and 4.0 s to the place. The
  engine takes:
  - 2.2 s over the last 20 m and 3.2 s about the mine's exit, then 5.1 s to the place;
  - 2.75 s at the storage's exit, then 5.4 s to its place.

  Nothing read is missing at the exits: no link of either hall way carries a gate (every tail −1 in
  `fortif.rlb`), and a booked vertex stops only an escape. An install test pins the hall-way walks. What
  is left of the round's 3 to 4 s is in the walks across the land, queued under *Motion, ground and
  controls*. *Corrected 2026-12-15 by the twenty-first round*: tracked ten frames a second, the land
  crossings agree to 0.6 s but for one 1.9 s stand, and about 2 s of the round is the transport
  standing longer at its places before the transfer begins ([23-economy](evidence/mission-03.md#a-transports-round)).

- **Q:** The clan's minds in the recording: 4 again from 221.5 s, and five warbots built on four free minds

  **A:** closed 2026-09-22: a build's reservation lasts only until the clan's next takt. The takt (`ai.dll:0x10001780`, every 7–8 s) ends by writing −1 into every mind entry naming no object (`0x100059e3` → `0x10006580`), and a reservation is 0, which no object's logical id is (`ArealMap.dll` bumps its counters before each use, `0x1002b305`; 0 of the 864 placed objects carry id 0); the sweep runs for the player's clan too (`iron3d.dll:0x100a2750`). A completion takes the clan's first free entry (`Behavior.dll:0x1002a7e5`), and one with none free makes no bot. Read every 0.5 s the panel gives 3 from 218 to 221 s and 4 from 221.5 s, and 5 then 3 at 260–261.5 s: five warbots, five minds, the builder gone at 237.1 s. The engine held a build's mind for the whole build; it sweeps at each takt now ([23-economy](README.md)).

  **Q:** The 4 before any build

  **A:** **read** 2026-09-21: every placed robot takes a mind as it is made, the hero, the builder and the transport among them, so 4 of the 7 are free.

- **Q:** The direction of the ore a mine's and a storage's loading places move by themselves (`0x10019482`, `0x100195b8`), and unit property `0x208`

  **A:** closed 2026-09-22: every move goes through `0x100155f0` (amount, giver, taker). A mine's loading place gives to a transport or builder (`0x10019580`); a storage's unloading place takes from a transport and gives to a builder (`0x100196cd`, `0x1001973e`), at the smaller of the giver's efficiency × `Transfer_Ore_OffBoard` and the taker's `Transfer_Ore_OnBoard` — 1 a second at a small mine, 5 at a large, and 0 from a transport, which has no class-26 part — shared `dt / n` among the place's occupants (`0x10019493`). `0x208` is `MBehaviour+0xa64`, written only by the constructor and message 7 (`0x10006266`): docs/13's word not simulated in single play, and not among the 15 property names the 864 objects carry. Now modelled; on Mission 03 a transport fills in 19.8 s rather than 20 ([23-economy](README.md)).

- **Q:** [M12] Batteries and efficiency read from a building's root controller only; the economy timers' random source

  **A:** closed 2026-09-22: the fill and capacity functions (`Control.dll:0x1002b42b`, `0x1002b4e9`) cover every class-19 slot, and a fitted part takes over its slot, so on 53 of 76 building assemblies the `i_pws_f_*` parts stand in the root's figures: 20/50 becomes 16 held and 1,000 a second, 19.5/51 24/1,500, 20/52 32/2,000; efficiency is unchanged on all 76 (control: the same walk without the parts gives back docs/23's 19.5–20 and 50–52). That a building attaches its parts as a robot does is *inferred* — a stand-in line below. The distribution step draws on `Behavior.dll`'s own unseeded `rand()` (`0x1004ce3c`, ×214013 + 2531011, starting at 1), the power tick's jitter on `Control.dll`'s shared 16-bit shift register, 250 ± 31.25 ms. Engine fixed for both ([23-economy](README.md)).

- **Q:** [M12] Whether a building's parts are attached as a robot's are: the part loop (`Behavior.dll:0x1001cd40`) is not followed for a building, and the engine's building batteries stand on it.

  **A:** closed 2026-09-28, **the ninth round's inference confirmed**: a placed building is made by `ArealMap.dll`'s copy of `CreateObjectFromScheme` (`iron3d.dll:0x100a411d` → worker `0x10015290`), a built one by `Behavior.dll:0x1001d440` from `CreateBuilding` (`0x10029286`), and the two workers are one routine twice: a building differs only in a sphere test against the buildings already standing, and otherwise falls through to the robot's loop over the root's children and the part loop (`ArealMap.dll:0x100158d6`, `Behavior.dll:0x1001da86`). `CBuilding` passes every message to its agent (`Terrain.dll:0x10057b55`), whose `0x80000020` case is the robot's attach (`AniMesh.dll:0x10001468`). The engine was right; its stand-in is gone, and a built Small Mine is pinned at 16 held and 1,000 a second ([23-economy](evidence/power.md#a-buildings-batteries-are-the-parts-fitted-into-its-slots)).

- **Q:** [M12] The power tick's shift register's seed, taken from an `Ngi32.dll` import by ordinal (`Control.dll:0x1000dc34`), and the 65 other callers of `Behavior.dll`'s `rand()` between two distribution steps.

  **A:** closed 2026-09-28: ordinal 52 is `ngiGetClocks` (`Ngi32.dll:0x100045b0`), the low dword of `rdtsc`, or of `QueryPerformanceCounter` without feature bit `0x20000`; `0x1000dc20` is a static initialiser run as the module loads, so **no two runs share a seed**. **"65 other callers" undercounted**: there are 66 direct calls, two of them inside the randomised timer that 49 places call, so **111 other sites in 41 functions** draw on the stream — 15 on timers every takt runs, 61 in tasks, 7 in the walker, 28 unnamed. A building's takt timer draws every 64–127 ms, so how many draws fall between two steps follows frame timing, and no run of the game repeats the sequence either. The engine's fixed seed and single stream stay as a fair model, the stand-in now a note ([23-economy](evidence/power.md#what-else-draws-on-the-steps-stream)).

- **Q:** A *Tiny Tower*'s battery of capacity −1: how the power tick spends a −1 battery on a unit

  **A:** ,
  and with it the stand-in's

  **Q:** [M4] how a building's gun capacitor refills

  **A:** closed 2026-11-10,
  read and measured, **and the engine was wrong on both.** **A −1 battery is no store.** Its slot 5
  (`Control.dll:0x100229a0`) skips the store's cap when value 0 is 0 or less (`0x100229f4` →
  `0x10022a4f`) and gives output × charge × condition × dt every tick; slot 6 skips the drain when
  value 0 is below 0 (`0x10022a80`); the fill setter passes it over (`0x1002bb0e`), so its charge
  stays the constructor's 1 (`0x100218ee`); and the fill, id 1, answers 1 as its walk meets one
  (`0x1002b46f`). It is an endless source at its output rate. *Measured*: every negative capacity in
  the install is −1, and **0 of 411** unit batteries and **0 of 182** building batteries hold 0; the
  17 Tiny Towers give 1,000 a second beside a fitted 31,000 at 34.5, the 7 animals 250, the 15
  bunkers 15 to 25 and the 2 generators 55. A store pays for what it gives at its condition, slot 6
  taking level × given ÷ (capacity × condition) off its charge (`0x10022ab0`–`0x10022acf`), where
  the engine divided by the capacity alone. **A building's guns are served on the same tick from its
  own batteries**, on channel 4: 27 of the 76 building assemblies carry guns, every one with a
  capacitor of 0.1, placed 31 times in 16 missions. The engine dropped the −1 battery and served
  every building gun at a level of 1; it keeps the battery, reads it full and serves a building's
  guns from its batteries at their node's condition, and the stand-in row is gone
  ([23-economy](evidence/power.md#a-battery-no-capacity-holds),
  [41-commander](../41-commander/evidence.md#the-box)).

### Mission 04, *Teleport*

- **Q:** [M13] Which of Mission 04's hero, helicopter and HQ holds no mind. The recording's factory shows one free of three once all three are the player's, and Mission 02's shows the hero holding one; the engine lets the HQ taken by Enter hold none, or the build could never start. Mission 03's "4 free, five built" may be the same question.

  **A:** closed 2026-09-21, from Mission 02's round: **the HQ**. Every unit a mission places takes a free mind as it is made (`ArealMap.dll:0x100152ba`), and the `Capture` that Enter runs on a unit writes none (`Behavior.dll:0x10009051`), so of the three the HQ taken by Enter holds none and 3 minds leave the recording's one free. The engine was right; its stand-in comment and M13 row are gone ([23-economy](evidence/ore.md#the-bot-limit-is-the-clans-mind-count)).

## Readings since corrected

- **Was:** the round of openparkan's transport on Mission 03 fell 3 to 4 s short of the recording's 90.7 s from
  one unloading's start to the next, and 91.0 place to place. By the state of the engine, walks to the mine and
  to the storage:

  | date | walks, m | walks, s | place to place, s | end of one unloading to the next's start, s |
  |---|---|---|---:|---:|
  | 2026-12-15 | 411 to 438 | 22.0 to 25.3 | 87.1 | 67.1 to 67.9 |
  | 2026-12-18, the round run on the unit's takt | 401.7 and 403.1 | 24.4 and 22.5 | 87.6 | 67.1 |
  | 2026-12-18, a broken areal measured from its corners | 397.8 and 397.1 | 24.1 and 22.3 | 86.5 | 66.3 |
  | 2026-12-20, the local path as read | 401.3 and 400.2 | 24.5 and 22.7 | 87.8 | 67.4 |
  | 2026-12-20, a point either side of each edge | 405.7 and 405.1 | 24.95 and 23.28 | 88.4 | 68.4 |

  Over four draws of the search, three rounds each, the last gave 87.5 to 90.2 s, 88.5 on the mean. Letting the
  walker's takt spend its tries as read (2026-12-23) moved the median from 88.57 s to 88.49.

  **Now:** 2026-12-24: it takes 90.7 s from one unloading's start to the next, and 90.9 with the lean of
  2026-12-27 ([The round on openparkan's engine](evidence/mission-03.md#the-round-on-openparkans-engine)).

- **Was:** (2026-12-15) of the 3.9 s by which the recording's round outlasted the engine's, about 2 s were at the
  places and 1.9 s one stand short of the storage's exit. The engine's legs then, against the recording's: a place
  to its exit 2.3 to 3.0 s; the land 12.2 and 13.6 s to the storage, 13.8 and 14.5 to the mine; an exit to its
  place 4.9 to 5.5; 22.2 s at the storage's place and 22.1 twice at the mine's. Between the map's columns 745 and
  698 it took 11.2 and 12.5 s to the storage and 11.7 and 12.6 to the mine, within 0.6 s a crossing of the
  recording's. It came into a place at 11.7 m/s, stopped 1.9 m past it, unloaded within a frame, and moved off
  0.5 to 0.75 s after.

  **Now:** 2026-12-23: no one piece of the round holds the difference
  ([The round on openparkan's engine](evidence/mission-03.md#the-round-on-openparkans-engine)), and since
  2026-12-18 the engine's transport works at its place on its task's takt
  ([At its place](evidence/mission-03.md#at-its-place-until-its-tasks-takt)).

- **Was:** (2026-12-15) the satellite map moves a mark a pixel, 5 m, at a time and is redrawn about twice a second.
  A stand of the engine's at the corner, carried onto the map so, held the mark on pixel (699, 320) for 1.0 to
  1.5 s, one redraw short of the recording's 2.0.

  **Now:** 2026-12-23: a step is 1/256 of the map's side, 7.8 m, and the map is drawn every frame
  ([At a corner short of the storage](evidence/mission-03.md#at-a-corner-short-of-the-storage)).

- **Was:** (2026-12-18) the recording's transport stands about 26 m short of the storage's exit, once in three
  crossings: its pixel (699.5, 319.5), carried onto the world at 0.1927 px a metre across and 0.1790 (0.179) down,
  is (681.9, 867.6), 26.3 m out on areal 597 and 6.9 m from its corner. The nearest other mark, still from 388.6 s,
  lies at (693.8, 811.7) by the same measure. The engine's three walks passed the place 1.5 to 9.1 m off at 20 to
  24 m/s, turning onto their last straight at about (693, 862), 34 m out, and (680, 865), 23 m out; and of 24 walks
  on twelve draws of the search (`walk_seed`) none rested half a second between 4 and 40 m of the exit, each
  standing only on leaving a place, 45 to 47 m from the exit, and within 3.2 m of it. The ring's contour, which
  the game's local path runs and the engine's did not, was thought to hold it.

  **Now:** 2026-12-23: it stands at the corner itself, (678.4, 861.6), 20 to 22 m short, on one of its two crossings
  to the storage, and the contour has no part in it
  ([At a corner short of the storage](evidence/mission-03.md#at-a-corner-short-of-the-storage)).

- **Was:** (2026-12-20) with the local path run as read, the way in from the open land put its waypoint on areal 76's
  edge into areal 67, at (683.9, 859.3) or (688.9, 857.1), then the exit's approach at (663.1, 853.5), and nothing
  between them. Over eight draws of 300 s each, 24 walks to the storage, the transport never stood 0.3 s or more
  under 1 m/s between 4 and 40 m of the exit.

  **Now:** 2026-12-20: no point is queued on an edge, but one either side of it, and four of them stand round the
  corner of areal 597 on a way through it. Of 400 draws of the search, place to place, 50 ran through 597. Of the
  first walks on 100 draws 6 did, one of which stood and the other five passed at 4.7 to 8.4 m/s at their slowest;
  of those on 400 draws 43 did, and 3 stood, at (677.9, 862.2), (678.5, 862.4) and (679.7, 863.0). The recording was
  read again from 383 to 394 s for it
  ([At a corner short of the storage](evidence/mission-03.md#at-a-corner-short-of-the-storage)).

- **Was:** (2026-12-15) the last 20 m before the storage's exit took the engine's transport 1.2 s, and it stood on the
  exit's vertex.

  **Now:** 2026-12-18: 1.1 s, and it comes to rest about 3 m short and takes the vertex at speed
  ([At each building's first exit](evidence/mission-03.md#at-each-buildings-first-exit)).

- **Was:** (2026-12-15) a walker waits on a vertex another unit has booked only in an escape.

  **Now:** 2026-12-20: every walker waits for a clan mate's booking but one that is escaping
  ([At each building's first exit](evidence/mission-03.md#at-each-buildings-first-exit)).

- **Was:** the walk between the mine and the storage was timed as the 429 m from the lode to the storage's origin at
  the transport's top speed, at least 18 s, from a recording sampled every 2 s.

  **Now:** 2026-12-15: the places are 380.3 m apart and the way runs through both hall ways
  ([The walk is not a straight line](evidence/mission-03.md#the-walk-is-not-a-straight-line-at-top-speed)).

- **Was:** (2026-09-22) nothing but the constructor and message 7 writes property `0x208`.

  **Now:** 2026-12-13: the network synchroniser's `SetState` does too, and the binary names it `bMirror`
  ([The ore a place moves by itself](evidence/mission-03.md#the-ore-a-place-moves-by-itself)).

- **Was:** a mine feeds no consumer until a transport has carried its ore to a storage; then, on the tutorial's word,
  it feeds them at `Transfer_Ore_OnBoard`, which is 0 on a mine. The ids of a behaviour's variables were taken to be
  `0x1000 +` a variable's position among the profile's floats.

  **Now:** 2026-09-13: the ids are read off the getter's table. A holder gives at its efficiency ×
  `Transfer_Ore_OffBoard`, 1 on a mine, so a mine does feed the factory, slowly
  ([How ore reaches a consumer](evidence/ore.md#how-ore-reaches-a-consumer)).

- **Was:** a *guess*: `Building_Cost`, 100, is what a building costs, paid from the ore a builder carries.

  **Now:** 2026-09-13: it is the ore a builder must hold to set off for its site, and the building's own cost is
  taken from what it carries ([The engine's constants](evidence/ore.md#the-engines-constants),
  [32-builder](../32-builder/evidence.md#building-a-building)).

- **Was:** a *guess*: the 33% a power plant shows on the Energy bar is a component's mean of three inputs.

  **Now:** 2026-09-13: it is the clan's share of the power on the map, where three equal generators stand
  ([Against what the game looked like](evidence/ore.md#against-what-the-game-looked-like)).

- **Was:** (2026-09-13) `ai.dll:0x10007fd0` was named as the place that would tell whether a clan's AI re-orders a
  refused build.

  **Now:** 2026-09-18: that routine only evaluates one argument for the handlers, and a refused build is dropped
  ([Where an AI clan's builds come from](evidence/ore.md#where-an-ai-clans-builds-come-from)).

- **Was:** a small factory's efficiency falls once its batteries hold under 8.0%, a small research centre's
  under 6% and a small mine's under 2%, from the root controller's own 19.5 to 20 held and 50 to 52 a second.

  **Now:** 2026-09-22: the fitted parts replace those figures, and the thresholds are 6.3%, 4.7% and 1.6%
  ([A building's efficiency is served first](evidence/power.md#a-buildings-efficiency-is-served-first-and-alone)).

- **Was:** a clan short of power settles at a charge of `r × d / R`, 6.7% for one generator and three small
  factories, from the root controller's 50 a second.

  **Now:** 2026-09-22: the parts give 500 a second each, so what the store holds binds before its output does,
  and the charge is `r × d × dt / C`, 5.2%
  ([How often, and where it settles](evidence/power.md#how-often-and-where-it-settles)).

- **Was:** a building recharges its shield and repairs itself for free, an earlier survey having rounded the
  figures to 0.

  **Now:** 2026-09-13: it pays 0.00015 of charge a point of shield and 0.0002 a hit point
  ([What the numbers come to](evidence/power.md#what-the-numbers-come-to)).

- **Was:** openparkan's first distribution step was over no time at all, so *The Dead City*'s `Enm2` read a
  power reserve of 0 and spent every mind it had on the fastest designs, seven small flyers by 64 s.

  **Now:** 2026-12-23: the first step is over the rest of the load and the whole briefing, and the clan builds
  its best designs from the start, as in the recording
  ([The first share covers the whole briefing](evidence/power.md#the-first-share-covers-the-whole-briefing)).

- **Was:** the voice `VOICE_NO_CPU` tells the player that a factory has refused an order for want of a mind.

  **Now:** 2026-12-30: no refused order leads to it. The game loop plays it while the factory page is open in
  command mode, no factory works and no mind is free
  ([The bot limit is the clan's mind count](evidence/ore.md#the-bot-limit-is-the-clans-mind-count)).

- **Was:** the recording of Mission 03 has four Energy dips, to 47–55%.

  **Now:** 2026-12-30: five, one for each build, to 41% the first and 49 to 53% the others, read twice a second
  ([Power](evidence/mission-03.md#power)).
