# History

## Closed on this page

- **Q:** How the walker's path joins the hall way (`MGraph`), and so which exit a
  capturer takes. The hall way's shortest way from the nearest exit is a
  stand-in.

  **A:** **read** 2026-10-31: there is one search over the areals and the
  hall ways together, so the exit is the first its early stop and random factor
  reach the goal by, and the walk comes to it by a point 3 beyond it on the line
  from its first link; a flyer does the same, hovering at its corner at the ground
  + 15 and taking no touch-down there
  ([24-motion](../24-motion/evidence/driving.md#how-a-walk-joins-a-hall-way)).

- **Q:** How high a flyer's points are put, and so whether it touches down at its
  corner or hovers there.

  **A:** **read**: 15 over the ground, and it hovers
  ([24-motion](../24-motion/evidence/driving.md#a-flyers-walk-points)).

  **Q:** `Movement_FlyHeight` 40 and `FlyNearLandHeight` 15

  **A:** are ruled out: their only reader, `Behavior.dll:0x100153a0`, is never called
  ([24-motion](../24-motion/evidence/driving.md#how-the-ai-drives-a-machine)).

- **Q:** Why the helicopter covered its first 443 m at about 10 m/s, a third of its
  33.3 m/s forward top speed.

  **A:** **read**, and *measured* 2026-12-13: its live top speed is
  14.1 m/s, its first leg starts with a turn on the spot and half that pace, and it climbs over the
  crest between the valleys, 15 over the ground
  ([above](evidence/tasks.md#against-the-recording),
  [24-motion](../24-motion/evidence/driving.md#a-legs-points-and-their-times)).

- **Q:** What held it at (715, 847) from 362 s: a roaming search plans again whenever
  its walker stops.

  **A:** *derived* 2026-12-13: the player's order at 286 s, which by its path was a
  refit, had run out ([above](evidence/tasks.md#against-the-recording)).

- **Q:** Whether Mission 04's helicopter comes to rest inside the factory's ring at its corner, which would
  account for the 7 s its first leg takes beyond the engine's.

  **A:** **seen**, and **measured**
  2026-12-15. It does, and walks out. The recording's turns from 30° to about 200°, toward the
  corner's outward normals at 193°, moves a few metres along them, and turns back to 315° before
  it sets off, 8 s after reaching the corner. The engine does the same from the recording's
  start in 9 of 9 runs, and takes the factory 89 to 93 s after the order, against the
  recording's 89.5. From 4 of 6 starts 12 m away it comes to rest outside and takes it in 81 to
  84 s, the table's first figures. Which side it stops on is a matter of 0.2 m
  ([Against the recording](evidence/tasks.md#against-the-recording)).

- **Q:** `IBuilding` slot 15's sphere, which the octagon contour is drawn about.

  **A:** **read**: the building's construction sphere (`Terrain.dll:0x1005c540`,
  `CBuilding::GetConstructionSphere`), the one its shield's bubble stands on
  ([26-damage](../26-damage/evidence/shields.md#a-round-meets-a-bubble)).

- **Q:** Whether anything enforces a profile's task flags.

  **A:** Nothing reads them
  ([Who may run which](evidence/orders.md#who-may-run-which)).

- **Q:** What sets the mineral lodes.

  **A:** The mission file's trailer records
  ([Mineral lodes](evidence/tasks.md#mineral-lodes)).

- **Q:** Whether a clan's areal map knows anything before its radars sweep, and how
  old a snapshot a search trusts.

  **A:** It refreshes every areal on its first tick
  and every 2.9–5.9 s after; the stamp is never read
  ([Where a search looks](evidence/tasks.md#where-a-search-looks)).

- **Q:** What the search task's start does to the `+0x35c` controller.

  **A:** It is the
  fire control; mode 2 aims at the nearest hostile contact within 500
  ([The fire control](evidence/reactions.md#the-fire-control)).

- **Q:** What interrupt reasons 1, 2, 4 and 5 are.

  **A:** 1 retaliation, 5 a call for
  help, 2 an attack and 4 nothing, neither of the last two ever asked
  ([Between orders](evidence/reactions.md#between-orders)).

- **Q:** What orders 14, 16 and 18 are called.

  **A:** Nothing in the install names them:
  `varset.var` skips them and no binary carries an `ORDER_` string. What gives
  them is read: research by id, research of a design by name, the construction
  sphere ([The orders](evidence/orders.md#the-orders)).

- **Q:** Whether Route can chain waypoints.

  **A:** It cannot: every `GO` the menus give
  replaces, and the unit record's point list is only ever emptied.

- **Q:** What reads `Patrol_Attack_Range`, and the building patrol speed of 80.

  **A:** Nothing reads the range; 80 is cut to full speed by the walker.

- **Q:** Which string the status line shows for which task.

  **A:** By the head order.

- **Q:** Whether a wingman menu is what the second table is.

  **A:** It is.

- **Q:** What the building's `IAnimation` test in the unit takt admits.

  **A:** A unit on
  a damaged node of the building: the node's value is its damage stage, and only a node
  of more than one stage shows one, 112 of the 484 of the hall-way models
  ([The escape](evidence/tasks.md#the-escape)). Whether other code than
  `Control.dll:0x100118c4` sets the value was not searched beyond the stored
  `IAnimation` pointers.

- **Q:** Which paths a unit leaves a building by.

  **A:** The hall way, the only one it has, from
  the vertex the walker's place holds. A factory's bot holds its creation vertex from
  birth; a unit let go, or still walking on a building 20 s into an escape with no
  target, is put on the nearest vertex of the node under it
  ([Which paths](evidence/tasks.md#which-paths-a-unit-leaves-a-building-by)).

- **Q:** Who calls the behaviour's mode setter.

  **A:** `Wizard.dll`, from the player's
  taking and letting go of a bot ([The escape](evidence/tasks.md#the-escape)).

- **Q:** What a building's variable `0x205` holds.

  **A:** The sphere's phase code.

- **Q:** What the attack task does each tick, and which of its constants it
  reads.

  **A:** [The attack, tick by tick](evidence/tasks.md#the-attack-tick-by-tick). The
  fight distance and nearing speed constants are dead.

- **Q:** What a Refit does with no dock.

  **A:** It fails at its start.

- The attack's other unread pieces:
  - the time at behaviour `+0xb4` that the unstuck test compares;
  - the task's `+0x54`, which skips the weapon test;
  -

  **Q:** what `0x10023b60` picks as a Refit's dock, and from which clan's
    buildings.

  **A:** **read**: of the Outposts, factories and generators of the
    unit's clan and its allies, not going up, the one whose first ground-level
    dock the walker's own search costs least to reach, whatever the unit's size;
    nothing asks who else stands there. A walk to an ally's ends at its first takt,
    and a walk is over once the walker has nothing left to do
    ([27-ownership](../27-ownership/evidence.md#which-dock-a-refit-picks)).

- **Q:** What a fire-control request's third value, 0.5, does, and what sets `+0x5c`
  and `+0x60` to lock a unit's fire mode.

  **A:** Nothing, and nothing: 0.5 is the
  constructor's own `+0x30`, which every request rewrites and no reader ever
  reads, and neither lock has a reachable writer, so all 20 requests stand
  ([The fire control](evidence/reactions.md#the-fire-control)).

- **Q:** Who sends `MBehaviour` messages `0x19` and `0x1a`, the explosions that start a
  retaliation.

  **A:** Every hit's first step sends `0x19` with the firer's id, and so
  does a round passing through a shield; `0x1a` is never sent
  ([A hit pulls a unit in](evidence/reactions.md#a-hit-pulls-a-unit-in)).

- Whether fire mode 1's target fetch (`0x100241d8`, from the system map) consults
  the radar when it aims or fires;


  **Q:** who writes the clan attitude's increase field

  **A:** **nobody**, in any of the
  sixteen modules, with the decrease field's own writer as the control
  ([25-sensors](../25-sensors/evidence.md#what-moves-an-attitude-being-shot-and-nothing-else));
  what `IGameObject` slot 21, the test that the firer still exists, answers;

  **Q:** how
  high a flying medusa holds against its attack's three-dimensional circle

  **A:** **read** for its walk points: 45 to 95 m over the ground, each drawn afresh
  ([24-motion](../24-motion/evidence/driving.md#a-flyers-walk-points)); how
  near it comes to them is the motion's, and a grazing medusa's is its hover.

- **Q:** What a unit record's `+0x30` is. The wingman menu lets only 1 or 2 capture, the
  same records speak `_S` voices, 4 and 5 speak `_B`, and boarding wants 4

  **A:** **read**: the size class. One bind, `iron3d.dll:0x1007e3c0`, writes it for a
  unit's record and a building's alike, from what the object answers for `0x201`,
  `MBehaviour`'s `+0x960`, the size letter of its root name
  ([38-designs](../38-designs/evidence.md#the-catalogue),
  [27-ownership](../27-ownership/evidence.md#a-neutral-unit-is-taken-by-the-hero)).

- **Q:** The two labels a wingman line draws beside its number (`iron3d.dll:0x10077120`).

  **A:** Answered: the unit's two icons and its name over its life
  ([The wingman menu from first person](evidence/orders.md#the-wingman-menu-from-first-person)).


  **Q:** Still open: what the view's `+0x50` object does on slots 7 and 8 as the selector
  opens and closes. It does not hide the lines.

  **A:** **read**: it is the selector's
  record's manual controller, interface `0x19`, and slots 8 and 7 with 0 shut its
  gun selection and open it again two updates on
  ([A digit reaches the table](evidence/orders.md#a-digit-reaches-the-table-whose-gun-selection-the-menu-shuts)).

- **Q:** Whether a digit that picks a wingman or an order also reaches `World3D.dll`'s
  input table, which toggles the hero's guns on the same keys. The character
  handler takes the key, but the table reads DirectInput separately.

  **A:** **read**:
  it reaches the table, which hears every key first (`iron3d.dll:0x100a0e6a`,
  before the listeners at `0x100a0eb8`). But it toggles no gun. The selector
  opening clears the driven unit's manual controller's `+0x30` (slot 8 with 0,
  `World3D.dll:0x1000f07e`), under which every `MCMD_SELECT` row of
  `CICLS_MULTIGUN` is passed over (`0x10010791`, `0x10010888`). Its closing has the
  gate open two updates on (slot 7, `0x1000f04c`, `0x1000ecd8`), after the order's
  own digit has run. *Seen* in the Mission 01 recording, which agrees and does not
  discriminate: the lamps are the same either side of both orders
  ([A digit reaches the table](evidence/orders.md#a-digit-reaches-the-table-whose-gun-selection-the-menu-shuts)).

- **Q:** What the order packet's `+0x110`, `+0x120`, `+0x124` and `+0x138` (1.0)
  mean.

  **A:** `+0x110` is the task's 28-byte limit: `+0x120` its circle's radius,
  `+0x124` its unit id; `+0x12c`–`+0x138` are a script's four floats, `+0x138` defaulting to 1.0,
  which no task is handed ([A task's limits](evidence/tasks.md#a-tasks-limits)). How the
  unit record's `+0x44` object inserts an order into the behaviour's list is
  still not traced.

- **Q:** What a patrol does tick by tick, and what a script's success, survive, time
  and independence floats do.

  **A:** [The patrol, tick by tick](evidence/tasks.md#the-patrol-tick-by-tick).

- **Q:** Which units run their behaviour.

  **A:** Every object of a non-neutral clan
  ([Which objects run a behaviour](evidence/orders.md#which-objects-run-a-behaviour)).

- **Q:** The clan areal map's contact record (slot 9, 40-byte records): what its
  `+0x18`, `+0x1c` and `+0x20`, which every engagement score weighs, are.

  **A:** The
  life a contact would have whole, its guns' rate, and the life it has left —
  `ILifeSystem` properties 54 and 38 with device query 6 between them, cached
  by `ArealMap.dll:0x10006e40`
  ([15-behaviour](../15-behaviour/evidence/planner.md#what-a-strength-is)).

- **Q:** How high a flyer on patrol flies, which decides whether a script patrol's
  circle about a place at z 0 ever holds its attack.

  **A:** **read**, and
  **measured**: 15 m over the ground under each point, as every walk the patrol
  asks for builds its place with the word that has the walker raise it
  ([24-motion](../24-motion/evidence/driving.md#a-flyers-walk-points)); so on
  Mission 03 the attack holds near the place, over 92.0% of the loop's square
  about (1124, 783) and 51.9% about (606, 993), and is dropped anywhere on the
  way in ([What follows](evidence/reactions.md#what-follows)).

  **Q:** Why the recording's patrol
  took about 85 s to the fight

  **A:** : its flyers come in at 0.8 of their live top
  speed along the ground + 15, measured off the satellite map, and meet the
  base's defence some 275 m short of their place
  ([Seen in a recording](evidence/reactions.md#seen-in-a-recording)).

- **Q:** A flyer on C04 M02 that stays *landing* 66 m from the generator for about ten minutes,
  seen 2026-12-13 as a test brought the mission to its win

  **A:** . **Narrowed** 2026-12-18. The
  flyer is clan 2's capturer, a `speed_c4` sent after generator 14 on a single building's
  search. Its landing ends only on a capture, the building's loss or a refused walk in, and
  nothing times out a walk that does not get there, so it stays *landing* as long as its way
  in is stood in ([Nothing times a walk in out](evidence/tasks.md#each-tick-slot-7-0x10030300)). The
  engine follows the read. Since the base radius was read, the hero on the generator's pod
  is inside clan 2's base defence, and it sends a warbot at him rather than a capturer.

  **Q:** Left:
  what stood in its way 66 m out, at the corner of the generator's contour where a flyer lands
  before it walks in; three probes of 900 to 1,500 s on the current engine, whose run C04 M02
  re-rolled twice since, did not bring it back.

  **A:** **Narrowed again** 2026-12-18: 66 m is where
  its landing corners stand, 58.1 to 62.7 m across from the generator's centre, so it was held at
  the corner before any walk in, and a search in from each of the twelve finds a way; a fourth
  probe, the run that saw it played again to its win with every landing timed, held none longer
  than 48 s ([Sixty-six metres out](evidence/tasks.md#each-tick-slot-7-0x10030300)).

  **Q:** Left: what kept a
  flyer at its corner on the engine of 2026-12-13, which no engine since has shown.

  **A:** **Not
  reproduced** 2026-12-20: the run played once more to its win at 1,613 s, on medium, in release
  and on the engine with the local path read, five landings timed tick by tick, the longest
  49.5 s and none open at the win. The stall was the engine's of 2026-12-13, and no engine since
  has shown it ([Not reproduced](evidence/tasks.md#each-tick-slot-7-0x10030300)).

- **Q:** Which object an attacker sometimes follows, instead of going to a point.

  **A:** closed 2026-12-31, **read**: none. `Behavior.dll:0x10028330` gives no object to follow: it tells which
  building its target stands on, and the point of that building's hall way nearest it. The attacker goes in there,
  and one that cannot, a medium or a large unit or an animal, goes to a corner of the building, its guns on the
  building where something hides its target ([A target in a building](evidence/tasks.md#a-target-in-a-building)).

- **Q:** One of the two times that let a unit that has fought for long try a point close to its target.

  **A:** closed 2026-12-31, **read**: behaviour `+0xb4` is when its fire control last let a gun fire
  (`0x10025009`). It goes unless that fell in the first 10 s of the fight
  ([The attack, tick by tick](evidence/tasks.md#the-attack-tick-by-tick)).

- **Q:** From when a task's time limit is counted.

  **A:** closed 2026-12-31, **read**: from the task's last start (`0x100349a8`), so one that another
  interrupted has its whole time again ([A task's limits](evidence/tasks.md#a-tasks-limits)).

- **Q:** What the game asks of a small unit told to guard another clan's building, besides what
  [orders.md](orders.md) says.

  **A:** closed 2026-12-31, **read**: that the patrol be its only order (`0x1002d993`). With another waiting the
  patrol just ends. The scripts tell three units to, all on C04 M02, one of which is not there
  ([Guard](evidence/orders.md#guard)).

- **Q:** What gives a unit on *Search and capture* its escape after a capture, if anything does.

  **A:** closed 2026-12-30: nothing ([Who gives the escape](evidence/tasks.md#who-gives-the-escape)).

## Closed from the queue

### Motion, ground and controls

- **Q:** [M3] Which scene nodes are types 1 and 3 ... plus a machine's type-3 parent and what message
  `0x201` returns.

  **A:** closed 2026-09-19. The types half was **stale** (a `CBuilding`'s slot 11 is 3,
  so a bridge is ground), and all three remainders are now read. **Message `0x201` is the size class,
  and the guess is confirmed**: interface `0x10` is the `MBehaviour` the agent build files at
  `AniMesh.dll:0x1000361f`, its slot 26 answers `&[this + 0x960]` (`Behavior.dll:0x1000a533`), and that
  field comes from the machine's slot 54 (`0x1000cee0`), which reads **a different letter of the root
  component's member by the node's kind** — kind 3, a building, its **fourth** (`0x1000cf43`, behind a
  `cmp ecx, 4` guard: b 4, e 5, l 2, m 3); kind 4, a unit, its **third** (`0x1000cfb1`, behind
  `cmp ecx, 3`: b 4, h 2, l 2, m 3, t 1). Both branches re-decoded by the coordinator. *Measured over
  the whole install, and re-counted independently*: of the **458** assemblies with a root, all **382**
  unit roots carry a size letter third (t 21, l 149, h 21, m 89, b 102) and all **76** building roots
  one fourth (l 37, m 21, b 15, e 3); **none** falls to the default, and a unit's fourth letter is `_`
  on every one of the 458, so neither branch could ever read the other's. It is the same class
  [31-packages](README.md) already had, with the fifth class and the building half nobody had
  written down. The **masses property `0x7c`** is what the machine *weighs* — case 22 of the control
  property table, `&control[+0x538]`, the "Weight" the stat panel shows and **not** the file's +124 —
  271 kg (`s_arah`) to 4,804,877 kg (`m7_tow`) over the 382, while **a static object answers nothing**
  and never needs to, having no contact record. And **nothing sets a collision entry's skip flag**:
  slot 4 sets it and slot 3 clears it (the doc's old "slot 7 / slot 6" was counted from the wrong
  vtable base), slot 3's one caller is the object's own detach, and of every no-argument indirect call
  at that offset in the install none has a collision object for a receiver — control, the same search
  one slot over, which finds `AniMesh.dll:0x10001850`. So **no entry is ever skipped**
  ([24-motion](../24-motion), [13-control](../13-control/)).

- **Q:** [M8] Whether a digit that picks a wingman or an order also toggles the hero's guns.

  **A:** closed
  2026-12-15, read, **the engine right by the wrong route and wrong in one case**. The window routine
  queues every key for the driven unit's table (`UpdateManualEventsList`, `iron3d.dll:0x100a0e6a`) before
  its listeners (`0x100a0eb8`), so the digit reaches the table; but the open selector shuts its gun
  selection. Opening calls the unit's manual controller slot 8 with 0 (`0x1006dc25`, `0x1006dbee`),
  clearing its `+0x30` (`World3D.dll:0x1000f07e`), and a `MCMD_SELECT` row on `CICLS_MULTIGUN` is then
  passed over (`0x10010791`, `0x10010888`); closing calls slot 7 with 0 (`0x1006db83`, `0x1006e2b4`),
  which sets `+0x34` to 2, and the gate opens two updates later (`0x1000ecd8`). So no digit selects a gun
  while the menu is up. The engine's 0 with the menu open selected every gun, failing a new install
  test before the fix; every key now goes through one `Play::input_key`. Mission 01's recording agrees
  without settling it, the weapons' lamps the same either side of both orders (208.0 and 228.9 s)
  ([31-packages](README.md#what-isnt-known)).

- **Q:** Which side of a seam Mission 04's helicopter is on as its first escape runs out.

  **A:** closed 2026-12-24,
  raised the same day from the monster's line, and **the engine was wrong, though not about the seam**. The
  seam is the game's: the ground contact drops a line from the node sphere's centre, however high the unit flies,
  and

  **Q:** hangs it on

  **A:** holds the face it meets (`Control.dll:0x1001a450`, `0x1001b4a8`; *corrected* 2026-12-28: it is hung there only
  inside the building's sphere, so the helicopter, 121 m up, is on the node it was last over down inside, 17, on every draw, and
  its escape is over at 41.0 to 46.5 s, 41.9 at the median), and a hall way answers only a
  vertex on that face's node (`ArealMap.dll:0x1000be50`). On the wrong side of it a flyer loses nothing: the
  escape's 20 s are asked in the unit's own takt (`Behavior.dll:0x10005148`, `0x10005228`), and with no vertex
  the task is started again in the same tick (`0x1002c5df`), so neither walk-out check beside it finds the unit
  idle, and it flies on to a new point. openparkan asked every frame and emptied the walk first, and so walked
  the helicopter out of the generator's hole at 7 m/s for half a minute. *Measured* over 150 draws each: the
  escape is over at 38.7 to 56.4 s, 44.8 at the median, where it was 116.5; the two captures come 198.9 s after the
  order, where they came 263.0, the second 78.4 s after the first against the recording's 80.5. *Seen*
  ("training mission 4 teleport", xoPlGMdKVSY): *[escaping]* at 76.4 to 78.2 s, *[no order]* by 85, so the place
  taken for its start is where its escape ended. *Coordinator re-read*: the takt with its two checks, the
  start's call, and both panels
  ([31-packages](evidence/tasks.md#which-paths-a-unit-leaves-a-building-by)).

### AI, scripts, packages and economy

- **Q:** What the two floats an object's strength is made of are (`IControl` property `0x36` and
  interface `0x204`'s `+4`), and so what a `TAKE_BY_HITS` amount is worth

  **A:** closed 2026-09-20, **and
  the engine was wrong**. The formula at `ai.dll:0x1000fc70` is **`(guns + 0.8) × hit points × 1e-5`**,
  a five-instruction leaf — *re-read by the coordinator*, with the 0.8 at `0x10034600` and the 1e-5 at
  `0x100345f8`. This page could not name the two floats because **the property table it looked in is
  the wrong one**: the control system's base interface answers neither 38 nor 54, both falling to a stub
  that returns 0 — but `LoadControlSystem` runs a **derived** constructor for every agent kind but 9,
  whose `ILifeSystem` slot 5 is a **second dispatcher** (`0x1000e6c0`) covering ids 38–179. So
  **property 54 is the life an object's nodes *could* have plus the full shield**, and **property 38 the
  life they have *left* plus the shield now**. The second float, variable `0x204`'s `+4`, **is the
  unit's guns**; *which* two authored gun figures it divides is the one piece left open. A bonus falls
  out: the cached and live forms measure different things — a place is held against you by what its
  defenders have **left**, while your own group is worth what it would be **at full** — which also names
  [31-packages](README.md)'s unresolved patrol-score `a`, `b` and `c`. *Measured*: the 458
  assemblies sum 0–1,084,514 `.ndp` hit points (median 8,774); all 19 hero assemblies sum 7,362 and the
  largest bunker 66,010, so unarmed they are worth **0.0589** and **0.528** — an amount of 25 is 424
  hero hulls of armour, so **a two-digit `TAKE_BY_HITS` is a demand for guns**, not for armour. Of the
  74 such calls, 30 come from a problem's third parameter and 27 from a formula over the two protect
  variables. The engine counted objects; it now sums a priced strength, though nothing prices one yet,
  so the stand-in narrows to the gun total ([15-behaviour](../15-behaviour/)). **Not taken**: the
  problem's action record and SuperAI `+0x40c`, the budget having gone to the two floats.

- **Q:** A fire-control request's 0.5, and what sets `+0x5c` and `+0x60` to lock a unit's fire mode.

  **A:** closed 2026-09-20 as a **double negative with controls**. The **0.5** is the fire control's own
  `+0x30`, set by the constructor and rewritten with the same value by all **20** request sites, and
  **nothing reads it**; control, the same sweep over the class's code finds two readers of `+0x28` and
  two of `+0x2c`. **Neither lock can ever be set.** `+0x5c`'s only writer, `0x10023fd0`, **has no caller
  anywhere and sits in no vtable** — *re-checked by the coordinator*: sweeping all 22 modules for that
  address finds three hits and every one is an **image-base collision**, since every module is based at
  `0x10000000` — a `push offset "CICLS_SIMPLE"` in `World3D.dll` (the string really is at that address
  there) and two `je`/`jle` targets inside `iron3d.dll`. `+0x60` is set and cleared only inside
  `0x10025a00`, whose one caller is reached only when one of the two is **already** set, and the "is it
  locked" predicate has no caller either. Control: the same call scan finds `0x10025a00`'s one caller.
  So **0 of the 20 requests are ever refused**, and since the twenty cover every task in the mode table
  there is **no order in any shipped mission that could be turned away**. The engine has no fire-mode
  lock to get wrong ([31-packages](README.md)).

- **Q:** Who sends `MBehaviour` messages `0x19` and `0x1a` (the retaliations).

  **A:** this line was
  **stale**, caught by the coordinator's own check rather than spent on an agent: it is already read and
  struck where it stands in [31-packages](README.md) — every hit's first step sends `0x19`
  with the firer's id, and so does a round passing through a shield, while **`0x1a` is never sent**, on
  a search of every binary.

- **Q:** A `PBM_PLACE_PROTECT` place that is not on walkable ground strands the clan's warbots; and
  [M14] what a roam with no usable point among its 150 does

  **A:** closed 2026-12-05, read, and the
  engine was right on both. A **roam** that fails its 150 tries walks to the last point it tried
  anyway, its go at `Behavior.dll:0x10030fff` an answer nothing checks; the walker refuses it and
  holds, and the next plan roams again. A **patrol** keeps its last try (`0x1002df74`) and moves on
  whenever its walker is idle, so a patrol about a place with no usable ground holds the unit still
  and never ends. **The capture's retreat**, which the engine had roaming, is read and modelled
  (`0x10030afb`–`0x10030d20`): it sums the offsets to the unit from the hostile robots within 300 and
  tries 50, 53 … 299 along that way **counted from the map's corner, not the unit**, which finds a
  usable point on 7 of 33 maps (KM_14 1300 of 30,240 tries, KM_5 140, ILKON 111, map 41 102,
  Net_2_01 5, Net_4_02 5, KM_2 2). On C02 M03 (265, 1540) has 0 of 441 grid points walkable, but over
  25 minutes with the hero idle no unit patrols it — the clan's patrols stand about (265, 1079) and
  (1301, 1077) — and no capture is ordered, so the stranding this line was raised from does not arise
  on today's engine ([31-packages](evidence/tasks.md#where-a-search-looks)).

- **Q:** A flyer on C04 M02 that stays *landing* 66 m from the generator for about ten minutes

  **A:** **narrowed** 2026-12-18: it is clan 2's capturer, a `speed_c4` sent after generator 14, and
  **nothing in the read times out a walk in that does not arrive**: a capture search's landing ends
  only on a capture, the building's loss or a walk in refused (`Behavior.dll:0x10030362`,
  `0x1003098b`), and a unit test holds a landed flyer six metres short of its pod for ten minutes of
  takts, its landing flag standing. The missions branch reproduced a stall with the hero on the
  generator's pod, the flyer landing 5–7 m off from about 120 to 630 s. The scripts branch's base
  radius then took that away: generator 14, 479 from clan 2's centre, is its farthest building
  inside function 68's 600, so the radius is 579 and function 47 looks 80 past it, and the hero on
  the pod is inside. Clan 2 raises its base defence on him at weight 1 on its first takt and spends
  its one free bot on an `AI_LS_21`, out 67 s after the take and attacking him from 73 s, while the
  capture's lighter want, a paid `speed_c3` of 15.1 ore, waits at 0 for the 700 s of the run. With
  the hero on the pod only between clan 2's takts its flyer retakes the generator 8 times in 274 s,
  30 to 54 s apart. What held it 66 m out, at the contour's corner, three probes of 900–1,500 s did
  not reproduce ([31-packages](evidence/tasks.md#each-tick-slot-7-0x10030300)).

- **Q:** What held C04 M02's capturer at its landing corner, 66 m from the generator, for about ten
  minutes

  **A:** closed 2026-12-20, **not reproduced**. Generator 14's twelve landing corners stand 58.1
  to 62.7 m from its centre, and from all twelve a way in is found for two of clan 2's SFW Warriors, so
  none is refused (2026-12-18). Played once more to its win by the winnable script, on medium, in
  release, with the local path's walk about a contour in, the mission was won at 1,613 s with five
  landings of 25.9, 27.9, 49.5, 8.6 and 18.3 s, none open at the win; the stall was seen once, on
  2026-12-13, on an engine since changed in the base's radius, the sub-areals and the walk
  ([31-packages](evidence/tasks.md#each-tick-slot-7-0x10030300)).

### Files and formats

- **Q:** **What reads an order packet's `+8`**

  **A:** closed 2026-12-23, read, **the engine right and the
  earlier search begun too late**: the behaviour's slot 45 (`Behavior.dll:0x10005560`), which takes a
  done order off the list and first compares it with 2 (`0x1000557d`). On 2 it files the packet in a list
  of its own, `+0xa24`, which each takt gives the unit again (`0x10004fe1`–`0x10005014`) and nothing
  empties, so it looks unfinished (*derived*). Nothing sets it: a packet is built in 59 places, 27 in
  `iron3d.dll`, 8 in `ai.dll`, 20 in `Behavior.dll` and 4 in `ArealMap.dll`, and each leaves 0. The
  task's copy at `+0x28` is written 20 times and never read, over the 300 functions a task reaches;
  *the control*, the same 300 read `+0x24` beside it 15 times
  ([31-packages](evidence/tasks.md#what-an-orders-8-asks)).
  *Coordinator re-read*: the compare, the giving again and every reference to `+0xa24`.

### Mission 03, *The Field Base*

- **Q:** Why the patrol took about 85 s to reach the base in the recording, when a straight flight is 37–44 s; and how high a patrolling flyer flies, which decides whether its 3D attack limit ever holds.

  **A:** closed 2026-09-29. **The premise was stale**: the 37–44 s took the chassis's authored 44.4 m/s, which [31-packages](README.md) had already replaced with the live top speed; only docs/34 still carried it. The 85 s is **84**: the orders go out on the Mission run that completes the script's objective 3, the screen's fourth, at 334 s (function-15 nodes 120, 124, 128) and the fight starts at 418 s. The three flyers fly at 0.8 of 17.8–20.0 m/s (14.27, 16.02, 14.90) along ways 1,407, 1,716 and 1,419 m long at 15 m over the ground, 6.2–10.8% longer than straight; off the satellite map (fitted to five building icons) the pair comes in at 12.7 m/s across the ground and the single flyer at 14.2, against 13.1–13.8 and 14.4 predicted, and at 418 s the pair is about 275 m short of its place and about 195 m from the bunker, inside the HFTB's 250. **The height is read**: of `MWalker::SetTarget`'s 15 calls, seven build their own place, and the patrol's loop (`Behavior.dll:0x1002dd74`) leaves the place word `+0x14` at 0 (`esi` cleared at `0x1002d916`, stored at `0x1002dcec`), as do attack (`0x100279c0`), go by place (`0x1002b3e8`) and transport (`0x10032fc7`), so a patrolling flyer flies 15 m over the ground (115 over a building); follow carries 1 (`0x1002affc`), at the leader's height and 5. So the 3-D limit holds near the place: 13,464 of the 14,641 1 m points of the loop's square about (1124, 783) lie inside the 120 sphere about z 0, 7,601 (51.9%) about (606, 993), and nowhere on the way in. The engine's patrol was right; a flying follower was wrong, flying the ground + 15, and now keeps its leader's height and 5, pinned on Mission 01's captured flyers ([24-motion](../24-motion/evidence/driving.md#a-flyers-walk-points), [34-progression](../34-progression/evidence/missions.md#seen-in-a-recording)).

### Mission 04, *Teleport*

- **Q:** [M13] The escape's damaged-node test, and which paths a unit leaves a building by.

  **A:** closed 2026-10-31, read, what is left queued. Slot 16 answers the stage held below the count on the node of the face the unit stands on, so it is 0 for good on a one-stage node, and 112 of the 484 hall-way model nodes can read damaged. **The hall way is the only path a building has**, and a walker leaves by the vertex its place holds, six callers of `0x1003c3d0` writing it; a factory's bot holds its creation vertex from birth (variable `0x801`, `0x1001e153`), so that row was right. *"LEAVE IS TOO !!!"* is a real teleport: `MHallWay` slot 27 (`ArealMap.dll:0x1000be50`) gives the nearest vertex on the unit's joint, the unit moves there, and the task restarts; letting a unit go does the same (`0x10006c8d`), with no order at all where there is no vertex, as on 211 of 390 floors. **This corrects *a unit placed inside a building gets a patrol***: the log line at `0x1000ac4c` is followed by no order and nothing reads `+0xc30` or `+0xc38`, the control being `+0xc28` and `+0xc2c`, whose readers the same sweep finds. The engine was wrong and has the test and both teleports ([31-packages](evidence/tasks.md#which-paths-a-unit-leaves-a-building-by)).

- **Q:** [M13] What the escape's read left: the behaviour's `+0x34` at slot 12, the vertex a place holds,
  and a from-building escape's `LeaveOut`.

  **A:** closed 2026-12-13, read. `+0x34` is the game queue and
  its slot 12 the root, the landscape; a place holds the last vertex passed and the search starts
  there; `LeaveOut` is 20 to 70 past the **construction** sphere in 200 tries
  (`0x1002bfce`–`0x1002c0c9`), where docs/31 had the bounding one. `RESET PATH` is built with it. Found
  on the way: a site's clearing replaced units' orders, where the game puts the escape first and the
  orders resume ([31-packages](evidence/tasks.md#which-paths-a-unit-leaves-a-building-by)).

- **Q:** The helicopter's capture pace, and what held it still near (715, 847) from 362 to 402 s.

  **A:** *narrowed* 2026-12-13, 7 s of the pace queued. Over 12 draws the factory falls 81.3 to 83.3 s after
  the order and the centre 63.8 to 91.1 s later, the recording's 89.5 and 80.5, the engine's before
  54 and 42. After a capture the landing flag stays set (`Behavior.dll:0x1003036b`), so a flyer walks
  straight into the next building, as the recording's does. The hold is *derived*: the player's order
  at 286 s was by its path a refit, which had run out; on the engine a refit ends standing in 5 of 5
  draws, and the two searches never stop in 5 of 5 each
  ([31-packages](evidence/tasks.md#against-the-recording)).

- **Q:** What holds the recording's helicopter about 7 s at the Large Factory's corner

  **A:** closed
  2026-12-15, *seen* and measured, **the engine right**, and **a figure of docs/31 corrected**: it is the
  walk out of the factory ring's hole (`Behavior.dll:0x1003e81d`). Read ten frames a second from 126 to
  140 s, the recording's helicopter comes to rest about a pixel, 4.4 m, inside the ring at its vertex 9
  at 128 s, turns where it stands to about 200° by 131.5 s (the corner's outward normals sum to 193°),
  drifts a pixel or two along it to 135.3 s, and turns on to about 315° and leaves north-west by 136.5.
  From the recording's start the engine on `aee5268` comes to rest 0.2 m inside, walks out 9.4 m, turns
  to 315° and is 15 m off the corner 51.8 to 54.1 s after the order, the recording's about 52, and takes
  the factory 89.3 to 92.8 s after it on 8 draws of 8, the recording's 89.5. **Which side it stops on is a
  matter of 0.2 m**: of six starts 12 m off the recording's, four stop outside, walk nothing out and take
  the factory in 81.1 to 83.5 s, which were docs/31's figures; whether the game stops inside from every
  start near it is not established. The Mission 04 test now holds the walk out at the corner and its 8 to
  15 s, and fails with `walk_out_of` off ([31-packages](evidence/tasks.md#against-the-recording)).

## Readings since corrected

- **Was:** the wingman menu is closed only by the tilde and by an order.

  **Now:** 2026-09-22: Escape closes it too. With wingmen picked, it goes on to their orders first
  ([Opening it and choosing who](evidence/orders.md#opening-it-and-choosing-who)).

- **Was:** the Route row does not chain waypoints. The search behind that swept only the stores to an
  `+0xc4` field, the list's end, and so missed the pick's appends.

  **Now:** 2026-09-28: it does. Each place clicked joins the unit's list, and the unit is given a go to
  each in turn ([Route](evidence/orders.md#route),
  [42-selection](../42-selection/evidence.md#an-order-row-leaves-a-pick-open)).

- **Was:** the pick of an acknowledgement's voice is a 16-bit xorshift.

  **Now:** 2026-12-13: it is the ambient variations' own picker, a pair of 16-bit words started from the
  processor's clock ([The acknowledgement](evidence/orders.md#the-acknowledgement)).

- **Was:** standby's takt is `Behavior.dll:0x10031bd0`.

  **Now:** 2026-09-15: that is the shutdown task's. Standby's is `0x10031d00`
  ([Standby](evidence/orders.md#standby)).

- **Was:** (2026-09-13) a unit looks for a fight to join on every behaviour tick.

  **Now:** 2026-12-13: it looks each time the unit takt's check comes round, 0.96 to 1.9 s apart
  ([Joining a fight](evidence/reactions.md#joining-a-fight)).

- **Was:** the hit handler does nothing in a network game.

  **Now:** 2026-12-13: the bit it tests is the editor's, `bEditorMode` as `Capture` names it, and no network
  game's ([A hit pulls a unit in](evidence/reactions.md#a-hit-pulls-a-unit-in)).

- **Was:** an attack that an interrupt made answers a hit with the firer's score.

  **Now:** 2026-12-13: it answers 1 to a firer that scores above its own target, and 0 otherwise
  ([What each task answers a hit](evidence/reactions.md#what-each-task-answers-a-hit)).

- **Was:** until 2026-12-24 openparkan modelled no call for help, and the two warbots by the towers' gate on
  C01 M03 never came in 30 walk seeds; and it asked whether a unit can move of a call for help alone.

  **Now:** 2026-12-24: the call is in, and the test is asked of every interrupt
  ([The call for help](evidence/reactions.md#the-call-for-help),
  [A unit that cannot move](evidence/reactions.md#a-unit-that-cannot-move)).

- **Was:** an AI attack nears or fights by its distance to the point it has drawn, against 200. openparkan had it so.

  **Now:** 2026-12-28: by its distance to its target itself
  ([The attack, tick by tick](evidence/tasks.md#the-attack-tick-by-tick)).

- **Q:** What the two behaviour fields are, `+0x18c` and `+0x140`, that make a building patrol hold inside a
  building, and the walker tests `0x1003ddc0` and `0x1003ddb0` that a building patrol moves on by.

  **A:** closed 2026-12-29, from what other pages had read: `+0x140` is the building the walker's place is on and
  `+0x18c` the one its goal is on. `0x1003ddc0` asks whether two of the walker's three queues are empty, and
  `0x1003ddb0` answers how many movement points the third still holds
  ([Setting the target](evidence/tasks.md#setting-the-target-slot-3-0x1002d520),
  [Each tick](evidence/tasks.md#each-tick-slot-7-0x1002d900)).

- **Q:** What the attack's `+0x54` is, which skips the test for a weapon.

  **A:** closed 2026-12-29: 1 on every task made from an order (`0x1003441a`), so an ordered attack is not
  cancelled for want of a weapon at its start ([The attack, tick by tick](evidence/tasks.md#the-attack-tick-by-tick)).

- **Was:** a search sees only what the clan's radars have swept, which missed the timed refresh.

  **Now:** 2026-09-14: the clan's map refreshes every areal by itself, every 2.9 to 5.9 s
  ([Where a search looks](evidence/tasks.md#where-a-search-looks)).

- **Was:** on *The Dead City* on medium, the hero taken generator 14 from its pod at 102 s and left
  standing on it, clan 2 sends a `speed_c4` SFW-X Warrior after it on a single building's
  search; it lands, walks in and stops 5 to 7 m from the generator's centre against him, and
  is still *landing*, its walk going, at 630 s, the generator still the player's.
  With the hero stood off the pod after each take, the same flyer walks in and takes it back
  each time: the hero took it 42 times from 102 to 1,601 s, 29 to 104 s apart.

  **Now:** 2026-12-18: measured again with the base radius and function 47 read, clan 2 defends its base against the
  hero on the pod and sends no capturer ([Each tick](evidence/tasks.md#each-tick-slot-7-0x10030300)).

- **Was:** the factory's ring on Mission 04 has 13 vertices and the research centre's 8, and the one the helicopter
  lands at by the research centre is vertex 7. The check dropped each ring's last corner twice, once as the closing
  repeat the reader already drops.

  **Now:** 2026-09-15: 14 and 9, and vertex 8 ([What the search picks](evidence/tasks.md#what-the-search-picks)).

- **Was:** in the recording of Mission 04 the HQ reads *patrolling* at 96 s, and the helicopter holds near (715, 847)
  from 362 s.

  **Now:** 2026-12-13: from 92.5 s, and from 325 s ([Against the recording](evidence/tasks.md#against-the-recording)).

- **Was:** Mission 04's helicopter on openparkan's engine takes the factory 54 s after the order and the research
  centre 42 s later, with the stand-ins of the time; and on 2026-12-13, over 12 draws of the search's random factor
  from (508, 492), it is at the corner at 40–42 s, takes the factory at 81.3–83.3 s and the research centre 63.8–91.1 s
  later. It was on its way round the factory within 2 s of reaching the corner, at rest 0.1 m outside the ring, and
  7 s short of the recording's first leg.

  **Now:** 2026-12-15: 39.6–41.9 s, 89.3–92.8 s where it stops inside the ring and walks out, and 71.8–81.9 s
  ([The pace](evidence/tasks.md#the-pace)).

- **Was:** openparkan asked for the escape's 20 s every frame, and emptied the queues ahead of the frame's own walk-out
  check. Mission 04's helicopter, over a node with no vertex, was taken for idle in a hole of the areals, and walked
  out at 7 m/s for some 30 s with its new walk parked:

  | Mission 04's opening escape, s from the start | before | 2026-12-24 |
  |---|---|---|
  | its own first point, (488, 415), 150 draws of the takts | 113.8 to 126.4, median 116.5 | 38.7 to 56.4, median 44.8 |
  | 46 first points, 150 draws | 4.5 to 125.0, median 13.7; 13 over 60 | 4.5 to 51.4, median 13.7; none over 60 |

  Until 2026-12-28 it also hung the helicopter on the node under it, however high it flew, and on 98 draws of 150 put
  it down from there on the hall way. With the helicopter leaning as read, 2026-12-27, the median was where it had
  been, and 14 draws of 150 took over 60 s, 3 on the same draws without the lean; on the tree just before the 28th's
  change the escape took 38.8 to 56.8 s, median 41.6.

  **Now:** 2026-12-28: it hangs on the last node it was over inside the building's sphere, which has no vertex, and all
  150 draws are over at 41.0 to 46.5 s, median 41.9
  ([Which node a flyer is on](evidence/tasks.md#which-node-a-flyer-is-on)).

- **Was:** a row of the commander's menu appears only when every selected unit can have it, *Search and
  capture* is offered to every robot, and *Guard* can be pointed at a building.

  **Now:** 2026-12-29: any one unit is enough, *Search and capture* asks for a tiny or small unit first in
  the selection, and the Guard row's pick ignores a click on a building
  ([evidence](evidence/orders.md#the-commanders-menus)). 41-commander and 42-selection had it right.

- **Was:** the scripts name orders 318 times, *Refit* seven of them, and *Follow me*, boarding and the random go
  once each.

  **Now:** 2026-12-30: they give 321 orders, and 14 times ask for a unit that has one. None of those four is
  among them. The old table read a statement's formula index as a variable
  ([How the missions use them](evidence/orders.md#how-the-missions-use-them)).

- **Was:** five places in the code give the escape, and what gives it to a unit on *Search and capture* is unknown.

  **Now:** 2026-12-30: eight do, and none of them for a building such a unit has taken. It gets no escape and goes on
  to its next target ([Who gives the escape](evidence/tasks.md#who-gives-the-escape)).

- **Was:** a robot let go of on a part of a building with no point of the hall way gets no escape at all.

  **Now:** 2026-12-30: it gets none *from that building*. Its orders have just been emptied, so its next takt gives
  it the one every idle unit on a building gets, with no target
  ([The teleport onto the hall way](evidence/tasks.md#the-teleport-onto-the-hall-way)).

- **Was:** an attacker sometimes follows its target, by an id `0x10028330` may give.

  **Now:** 2026-12-31: it follows nothing. It goes in to where a target in a building stands, or is kept out
  ([A target in a building](evidence/tasks.md#a-target-in-a-building)).

- **Was:** an attack that has gone on for more than 10 s *unsticks* itself with a point near its target.

  **Now:** 2026-12-31: nothing there asks whether it is stuck. A unit that goes on firing does it every 10 s or so
  ([The attack, tick by tick](evidence/tasks.md#the-attack-tick-by-tick)).

- **Was:** an attack on a building picks another point when the unit is idle and within 5 of its goal.

  **Now:** 2026-12-31: when it is either (`0x10027487`–`0x100274df`).

- **Was:** openparkan let a unit guard its building only until something else took its turn: a refit or an attack over
  the patrol that ended before the patrol's own timer was due left it with no contour to draw from, and the patrol
  ended for good.

  **Now:** 2026-12-31: the patrol starts again, as the game's does.

- **Was:** a unit on *Search and capture* breaks off for a refit only at a fifth of its life or three tenths of its
  charge, and one looking for minerals too.

  **Now:** 2026-12-31: a capturer that needs service goes at once, whatever it has left, for its gate reads the charge
  from a word nothing has written. What holds it is wanting charge alone, with over 0.3 of it. A search for minerals
  is let go as other tasks are ([A capture's gate for a refit](evidence/reactions.md#a-captures-gate-for-a-refit)).
