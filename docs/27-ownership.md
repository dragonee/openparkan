# Docks, control pods and ownership

A building's inside is a path graph — the *hall way*, mesh stream 17 of
`fortif.rlb` ([07-objects.md](07-objects.md#buildings-carry-an-interior-path-graph)).
Its vertices are not only waypoints. The first of the two words after a
vertex's position is a **flag word**, and the flags make some vertices
*places*: somewhere a unit stands to be charged, to load ore, to teleport, or
to take the building for its clan.

**Every claim is tagged**, as in [23-economy.md](23-economy.md): *measured*
is re-derived by `openparkan verify`, *read* comes from the disassembly at the
address given, *guess* fits the evidence and is not established.

## The places — *read*, and *measured*

`Behavior.dll` walks every place of a building on each of its ticks
(`0x10018ac0`), and `ArealMap.dll` finds places by flag
(`MHallWay::GetBestVertexOfType`, `0x1000a7e0`: the first vertex with any bit
of one mask and every bit of another).

| bit | place | read at |
|---|---|---|
| `0x40` | the **control pod** — where a capturer goes | `0x1003094c` |
| `0x20`, `0x200`, `0x400` | a **dock**: charges, repairs and rearms who stands in it | `0x10019251` |
| `0x8` | a mine's loading place ("Mined"): exactly one, ground-level, on each mine model and on no other building ([32-builder.md](32-builder.md)) | `0x10019482` |
| `0x10` | a storage's unloading place ("Stored"): exactly one, ground-level, on each storage model | `0x100195b8` |
| `0x8000`, `0x4000`, `0x10000` | main teleport in, out, and the vertex *in* puts a hero on, which is no place ([below](#the-main-teleport--read-measured-and-seen)) | `0x10018bb1`, `0x1001914f`, `0x10018e0f` |
| `0x80`, `0x800` | a factory's creation node | `0x100299ea` |
| `0x10000000` | **ground level**: a place of radius 10 and height 12 instead of 5 and 3 ([who is in a place](#who-stands-in-a-place--read)) | `0x100184f0` |

**The tick acts on five of them** (*read*): `0x8000`, `0x4000`, a dock's three, `0x8`
and `0x10`, each down the chain from `0x10018bb1` to `0x100195b8`. A pod's `0x40` and a
creation node's `0x80` make a place and have no act in it, and `0x800` makes none: a pod's
occupant list is refreshed and read by nothing here, and the capture asks the pod of its
own ([Capture](#capture--read)). **A transport's arrival does not read a place either**:
it is the walker done and the walker's place holding that building and vertex
(`Behavior.dll:0x10032620`–`0x1003264e`, the storage; the mine's the same way from
`0x1003245e`), so the cylinder decides only what ore moves by itself
([23-economy.md](23-economy.md#the-ore-a-place-moves-by-itself--read)).

The engine's own debug view draws the ore places blue, the docks red and the
pod green (`0x10018574`). That is what the game looks like too: a red charging
station, and a green pod beside it.

*Measured*, on the building models in `UNITS/BUILDS` through each one's `.bas`
mesh:

| building | pods | indoor docks | ground-level docks |
|---|---|---|---|
| bunker (small, medium, large) | 1 | 1 (`0x620`) | — |
| tower (both meshes) | 1 | 1 (`0x620`) | — |
| factory (small, medium, large) | 1 | 1 (`0x600`) | 1 (`0x10000400`) |
| generator | 1 | 1 (`0x620`) | 2 (`0x10000620`, `0x10000020`) |
| Outpost (`fr_l_angar`) | 1 | — | 1 (`0x10000620`) |
| research centre, mine, storage, main teleport | 1 | — | — |
| large ruin | — | 1 (`0x620`) | — |
| bridges, the other ruins | — | — | — |

Every one of the 25 pods is indoors; not one carries the ground-level bit. The
large ruin is the odd one out: a dock with no pod, so a charger nobody can
capture. It is the free-standing charging station of *The Last Gate*: the only
building the player's clan starts with there is `b_ruin.dat`, and no other
mission places one.

Against what the game looked like: docks in factories, a repair depot, power
stations, bunkers and towers, small ones indoors and large ones outside. The
data agrees on all but two points. Only one generator model ships
(`fr_l_gener`; the `L Power Maste` has no hall way at all). And no building is
named a repair depot in the data: that building is the **Outpost** —
*posterunek* in Polish — the one building left with a ground-level dock. Its
files call it a hangar (`fr_l_angar`, "Small Hangar", `BUILDING_HANGAR`), and
the command menu's "Build Outpost" and "Upgrade Outpost" push that Type
(`iron3d.dll:0x1007baf7`, [31-packages.md](31-packages.md)). Every dock
repairs, not only the Outpost's.

## What a dock gives — *read*

For each unit in a dock that belongs to the building's clan or an ally
(`0x10019318`), every building tick adds, per second of game time:

- **10% of a full battery** (`0x10019372`, the device manager's value 1): the
  batteries' fill, raised, held to 1 and written into every battery with a
  capacity (`Control.dll:0x1002bae6`);
- **10% of full life** and 10% of the device manager's value 7 (`0x10018100`),
  **the fight shield's mean sector fill** (`Control.dll:0x1002b6ae`,
  [14-controls.md](14-controls.md#the-join-with-the-controller--read)): read,
  raised, held to 1 and written back as id 7 (`0x1002ba9e`), which hands the
  rise to the six sectors **in proportion to what each lacks** (`0x10025a90`),
  the recharge's own spread, so a spent sector fills fastest. The deflector, the
  power level and the generator's condition are not asked;
- to **each gun**, 10% of its magazine rounded down but at least one round,
  and 10% of its capacitor (`0x100181e0`).

So a unit sitting in a dock is full in ten seconds, whatever it is.

**A unit must stand still to be in a place** (*read*, and *measured*):

- **What is tested.** The occupancy refresh (`0x10018310`) takes each object
  found in the place, an upright cylinder
  ([Who stands in a place](#who-stands-in-a-place--read)). It reads the object's property `0x27`,
  which is its world velocity (`Control.dll:0x1000deee`, `+0x200`). The object
  counts only if that vector's length is at most the place's bound
  (`0x10018492`).
- **The bound** is set with the box (`0x100184f0`): 2 m/s, or 1000 at a place
  with any bit of `0x7c000`, a teleport's (`0x1001851f`).
- **Which places.** Five vertices carry such a bit: four on the main teleport
  `fr_m_mtp` — two teleport-in places, a teleport-out place and the vertex the
  in places send a hero to — and one teleport-out place on the large ruin
  `fr_b_ruin` (*measured*). The other 43 pods, docks and ore places count a unit
  only while it stands.
- **So a dock charges nobody driving through it**, and a capturer must stop on
  the pod (*derived*).

**No profile flag gates a dock** (*derived*). `behpsp.res` gives `Task_Charge`
to the generator's profile, `Task_Mine` to the mine's and `Task_Construct` to
the plant's. Each building profile names the one task its building does. None of
the fourteen task flags is read by any code
([31-packages.md](31-packages.md)), and a dock charges by its place flags alone
(`0x10019251`). So the generator's `Task_Charge` has no effect, and a factory,
Outpost, bunker or tower charges without it.

**`ChargeRadius` is a constant** (*read*, and *measured*). The mission property
is kind 6 of `MBehaviour`'s eleven (`0x1000b315`). Its getter returns 10000
whatever is stored (`0x1000b688`), and its setter stores nothing (`0x1000b575`).
All 463 placements hold 10000, locked. No mission could change it, and nothing
docks by it.

## What sends a bot to a dock — *read*

The orders `ORDER_ROBOT_RELOAD` (8) and `ORDER_ROBOT_REPARE` (9) of
`varset.var` make the same task, `M_Task_Reload` (vtable `0x10059be0`, built by
`MTaskStack::CreateTaskFromOrder`). It walks to a place with any bit of
`0x620` (`0x1002ea87`), waits there until life, charge and ammunition are all
over 98% (`0x1002ed3b`), and walks off. **With no dock to go to, it fails at its
start** (`0x1002e800`: "No Where to reX...", or "(for flyeing)" for a flyer
after a second try). The unit is not left waiting
([31-packages.md](31-packages.md)). Which dock, and when it is there, is
[below](#which-dock-a-refit-picks--read-and-measured).

**It only picks a ground-level dock.** The pick asks for the ground-level bit on
every building's docks itself (`0x10023ccd`), and `MakeInsideDest`
(`0x10001270`) asks for it again on every place except the pod (`0x10001357`).
So a bot sent to reload goes to a generator's outdoor dock, an Outpost's, or a
factory's — never to a bunker's or a tower's, which serve whoever walks in.

**A bot orders itself there** (`0x10017d50`) when any of these holds:

- its life is under half (under 90% for a building) (`0x1001c700`);
- its battery is under half (`0x1001cbe0`);
- more than 80% of its guns are under 20% of their magazine (`0x1001ca40`).

— provided `Behavior.ini`'s `DeterminMode` is 0, as shipped (`0x10003384`), and
its clan is neither neutral nor nature (clan type 3 or 0, below). The self-order
becomes the same `M_Task_Reload` (`0x10034510`, reason 3).

## Which dock a refit picks — *read*, and *measured*

The task's start (slot 6, `0x1002e800`) asks `0x10023b60`, on the behaviour's
`+0x7c`, for a building, from the unit's position.

**The list** (`0x100156b0`, called at `0x10023c55`). It walks the world's class-3
objects and keeps one that
- is not going up: property `0x20c` is not 1 (`0x10015732`–`0x10015740`);
- is the unit's clan's, or a clan the unit's behaviour calls friendly, relation
  word 2 (`MBehaviour` slot 53, `0x1000d4f0`, at `0x10015768`): an ally's;
- is an Outpost, a factory or a generator, Type `0x80000040`, `0x80000010` or
  `0x80000002` (`0x10015772`–`0x10015788`).

Bunkers, towers and the large ruin are not on it. The unit's size class is
handed to it and read by nothing. The same list is the whole of the base
priority's test for a refit (`0x100018ff`, a count above 0 answering 1): *a dock
is reachable* means only that the clan or an ally holds one of the three.

**The dock** (`0x10023c80`–`0x10023d63`). Of each building's hall way it asks
`GetBestVertexOfType` for the first vertex with any bit of `0x620` and the
ground-level bit (`0x10023cf9`, `ArealMap.dll:0x1000a7e0`). The unit's size class
is compared with 2 just before (`0x10023cc6`) and nothing reads the flags, so the
same dock serves a tiny unit and a large one. A vertex on a hidden node, a
building going up, is passed over (`0x10023d5e`). *Measured*
(`openparkan verify`): that is vertex 6 of the Outpost (`0x10000620`), vertex 40
of the generator (`0x10000620`; vertex 48, `0x10000020`, is never picked), and
each factory's one `0x10000400` dock (vertices 72, 73 and 72); the 10 models whose
docks are all indoors are the bunkers, the towers and the large ruin.

**The score** (`0x100364a0`, the walker's). It is the walker's own global search
([24-motion.md](24-motion.md#the-global-path--read-and-measured)) from the
unit's place — its position, with the building and vertex the walker counts
itself at, `MBehaviour` `+0x140` and `+0x144` — to the dock's vertex as a node of
kind 6, the graph's `CanFly` and size words set from the unit's own
(`0x1003660c`, `0x10036625`). It answers the cost so far at which the search
reached the goal, the node record's `+8` (`0x10020c05`), or −1 when the search
fails or comes back empty (`0x10036655`). A score under −0.7 is passed over
(`0x10023da1`); **the least wins**, the first listed on a tie
(`0x10023dbd`–`0x10023dcc`). The building goes to `+0x34`, its distance across
the ground to `+0x30` (`0x10023dff`, `0x10023e19`). **Nothing asks whether
another unit stands in the dock or holds its vertex, or how busy the building
is.** The cost carries the search's random factor, which compounds along the
way, so the pick weighs the number of links to a dock more than the distance.

**The start.** With −1, a unit that cannot fly fails: *"No Where to reX..."*. A
flyer asks slot 15 (`0x1002f1c0`): the same list and vertex, but passing over a
vertex on a damaged node (slot 16, `0x1002f31e`) where the first pick passes
over a hidden one, and the nearest across the ground (`0x1002f363`); with none,
*"No Where to reX(for flyeing)..."*. A flyer whose dock comes from slot 15 goes
first to the vertex of the building's contour (`0x203`) nearest it across the
ground, by the go (`0x1002e960`–`0x1002ea02`), and walks in from there. Any
other start logs *"ReXing in"* and walks in (`0x10001ab0`): `MakeInsideDest`,
handed `0x620`, wants the ground-level bit and tests no size for a dock
(`0x10001364`), so it finds the very vertex the pick did, and `SetTarget` is
handed it with its answer unchecked.

**When the walk is over** (slot 7, `0x1002eaa0`: the state at `+0x58`, a timer
in seconds at `+0x5c`, the jump table at `0x1002f1a4`):

| state | each takt |
|---|---|
| 1, walking (`0x1002ebad`) | the building is looked up: gone, **of any clan but the unit's own** (`0x1002ebe5`), going up, or with no hall way, and the task ends. A walker's goal on a vertex of it (`MBehaviour` `+0x18c`, `+0x190`) on a damaged node ends it too (`0x1002ec88`). It is there **once the walker has nothing left to do** (`0x1003dd80`, its three queues empty), wherever the unit stopped; or once life, charge and ammunition are all over 0.98 and the unit stands on that building, the object its placement hangs on, which the takt's record carries at `+0x30` (`0x10014cf9`–`0x10014d03`). Then state 2. |
| 2, at the dock (`0x1002edab`) | ten seconds on, it starts again: a new pick and a new walk (`0x1002edc2`). Full, it walks off: the first of 100 points in the square of half-width 100 about it that the go accepts, then of 100 in one of half-width 300 (`0x1002ee9b`–`0x1002efcb`), and state 3. With none, *"\*\*\* Error!!! Cannot leave ReXer"*, and it waits on. |
| 3, walking off (`0x1002f010`) | done once the walker has nothing left to do. Twenty seconds on and still standing on a building, it draws another point. |
| 4, a flyer to the corner (`0x1002eae8`) | the building looked up as in state 1; at the corner, the walk in, and state 1. |

So **the place's cylinder is not what a refit waits for.** It counts itself
there once its walk is done, and the dock's own tick charges it only if it
stands in the place ([What a dock gives](#what-a-dock-gives--read)). A walk the
walker refuses leaves its queues empty and counts as there; ten seconds on the
pick runs again, and a dock the search finds no way to scores −1 and is passed
over.

**An ally's dock is picked and never reached** (*read*, and *derived*). The list
keeps an ally's buildings, and a dock serves an ally's units
([What a dock gives](#what-a-dock-gives--read)), but the walk's first takt ends
the refit at any building not of the unit's own clan. With nothing beneath it,
`Task_Stop` takes over and clears the walker
([31-packages.md](31-packages.md#which-objects-run-a-behaviour--read)), so the
unit holds where it stood, and asks again when the interrupt gate's pause runs
out. A unit whose least cost is an ally's dock stands, its refit starting and
ending, until its repair system mends it or the search's draw favours a dock of
its own.

**What the pick leaves** (*read* 2026-12-18). The pick object sits at `MBehaviour` `+0x7c`
(vtable `0x1005943c`, whose one slot is its destructor), and the behaviour reaches it at three
sites alone: its destructor (`0x10004144`), its `TimeInit` handler (`0x100061f6`) and the refit's
start (`0x1002e842`).

- **Its timer at `+0x28`** (the behaviour's `+0xa4`) is restarted at every pick
  (`0x10023c02`, the module's randomised restart `0x1004c500`) and **read by nothing**. Of the
  module's timer check (`0x1004c550`), 30 calls in `Behavior.dll`, none is handed it: each takes a
  timer of the behaviour at `+0x930` to `+0x958`, of the interrupt gate (`+0x28` on the gate at
  `+0x5b8`, `0x10017a9a`), of the radar module (`+0x28` and `+0x30` on `+0x4a8`, `0x100234ee`), of
  a building's places, the distributor, the fight module or a task. The behaviour's `+0xa4` is
  otherwise only the two constructors' `lea` (`0x100036c7`, `0x10004100`). The control is the
  same sweep finding the radar module's and the gate's timers, each at `+0x28` of its own object.
- **The other caller is the behaviour's `TimeInit`** (`0x10005e60`, the handler that logs
  *"Attached TimeInit"*): once the unit is filed with the areal map (`0x100061d9`), it asks the pick
  from the unit's own place (`0x100061e3`–`0x100061f9`) and drops the answer. What it leaves — the
  building at `+0x34`, its distance at `+0x30`, the timer — nothing reads before the refit's start
  picks afresh and reads its own `+0x34` (`0x1002e864`); but the pick scores every dock with the
  walker's global search (`0x100364a0`), whose random factor draws on the game's `rand()`, so every
  unit's init spends draws of it, one search a dock its clan or an ally holds (*derived*).
- **What the go a full unit walks off with takes.** Each of the 200 points goes to the tasks' walk
  to a point (`0x10001960`), which hands it to `MWalker::SetTarget` (`0x1003bad0`) with −1 and 5
  ([24-motion.md](24-motion.md#the-global-path--read-and-measured)): a point off the map or with
  no areal under it is refused, one on an areal of word 0 refused but to a flyer, a flyer counted at
  no building's vertex is sent straight, and any other answers 1 only once the global path to the
  point is found (`0x1003bfdf`) — from where the walker counts itself, which for a unit standing in
  a dock is the dock's vertex. So a point on an island of areals no link joins to the base is passed
  over, and the next drawn.

**The engine** picks and waits as read, and takes the first point of the 200 that the go would:
the areal under it for a flyer going straight, and for anything else the global search's way to it
from where the unit counts itself.

## Capture — *read*

**A capturer is tiny or small.** The capture order (`ORDER_ROBOT_CAPTURE`, 17)
is refused unless the unit's size class is at most 2 (`0x100301a9`) — the
chassis letters `t`, `l` and `h` of [23-economy.md](23-economy.md), so every
hero, all 19 of whose chassis are `h` (*measured*). It is refused on a
building of the capturer's own clan, and on a main teleport (`0x10030252`).
`MakeInsideDest` refuses it again for anything bigger: "TypedSizes
missmached".

**The capturer walks to the pod** (`0x1003094f`): the goal is the hall-way
vertex with bit `0x40`, carried into the world through its node. A capturer that
can fly first lands at the nearest corner of the building's `.bas` outer ring
that stands on a walkable areal. Its flying state still places it on the faces
under it, so over the pod's floor it is the building's child like a walker
([31-packages.md](31-packages.md#the-capture-tick-by-tick--read-measured-and-seen)).
When the building's clan is its own the task logs "Building [..] captured"
(`0x10030474`); what follows depends on the order
([31-packages.md](31-packages.md#the-escape--read)):

- **Capture building**, or a script's capture by logic id, **ends**, and the
  unit — idle, standing in the building — is given an **escape** by its own takt
  (`0x10005408`), which walks it to open ground within 150 and ends there;
- **Search and capture** does not end: it plans the next building at once and
  walks there;
- a small unit sent to **guard** another clan's building captures it, escapes
  from it and then guards it (`0x1002da7a`).

**What fires it is the building's computer** — *read*, and *measured*. The
building object is `Terrain.dll`'s `CBuilding`, and interface `0x17` is its
**`IBuilding`** (`CTerrain::PlaceBuilding` asks for it by that name,
`0x1000e5fc`; the inner `QueryInterface` at `0x10057c20` answers it). Slot 3
of `IBuilding` (`0x1005b250`) is where `iron3d.dll` stores its callback
(`0x10032e99`).

- **The pod is a `CICLS_COMPUTER` part.** When a building starts,
  `CBuilding` walks its controller's items and files class 12 as doors and
  class 13 as computers (`0x100580b0`). *Measured:* the 21 `fortif.rlb`
  controllers with a class-13 part are exactly the 21 buildings whose hall way
  has a pod. Doors are no substitute: the large ruin has four and no pod.
- **Who counts as inside.** The building keeps the position of every object
  standing on it — its children, as each is added and every time it moves —
  and forgets one that leaves, provided the object has a mesh and a life
  system (`0x10059f40`; the same notification opens the doors,
  [24-motion.md](24-motion.md#walking-into-a-building--read-and-measured)).
  The position is the centre of the object's bounding sphere.
  On each tick (`CBuilding::SendMsg`, `0x10057550`) it
  looks for one standing in the **first** computer's zone: within 0.8 of that
  part's bounding radius across the ground, and in height inside the box of
  that part's parent node (`0x10059d80`,
  [below](#the-zones-height-is-the-pod-nodes-parents-box--read-and-measured)).
  The test reads only the position: no clan, size, order or
  speed is checked here.
- **The pod opens, then fires.** With someone in the zone and the pod idle,
  the building switches the computer on, and it starts opening. When the item
  reports done, the building checks that the same object is still in the zone.
  Only then does it call the callback with the building and that object
  (`0x10057a41`). The pod closes when the object leaves, and it can fire again
  5 seconds after it has closed. **How long the opening takes.** The computer is an item, and an item's update
  (`Control.dll:0x10020900`) moves a 0-to-1 progress by 0.45 a step while
  switched on, back by 0.45 while switched off, and at the end clears the state
  word (property `0x600`) the building waits on. A pod's rate is 1 (its record's
  flags are 0 and its factor 1.0, *measured*), so **it opens in three steps**:
  0.45, 0.9, 1. **A step lasts as long as its slowest channel needs**
  (*read*). The time driver (`0x1002d260`) starts the next step when the last
  one ends. Each step sets its end to 1000 × |Δvalue| ÷ (factor × channel rate)
  ms after its start, taking the longest over the item's channels
  (`0x10022120`). A step that moves nothing lasts 100 ms (`0x10020d72`). The
  channels interpolate linearly across the step (`0x10021a30`) and play the
  node's frames. So an item opens fully in **1 ÷ rate seconds**, and the state
  word clears when the third step starts, at **0.9 ÷ rate**. That is when the
  building sees the pod open.

  *Measured*, the first class-13 part of each of the 21 buildings (item factor
  1 and flags 0 on all 95 doors and pods):

  | Buildings | Pod rate | Open | Capture fires |
  |---|---:|---:|---:|
  | the three power plants, `fr_m_bunker` | 0.2 | 5 s | 4.5 s |
  | `fr_b_bunker`, `fr_l_bunker`, `fr_b_inst`, `fr_e_inst`, `fr_l_inst`, `fr_m_inst` | 0.25 | 4 s | 3.6 s |
  | `fr_l_angar` | 0.3 | 3.33 s | 3 s |
  | `fr_m_mtp` | 0.4 | 2.5 s | 2.25 s |
  | the three mines, three stores and `fr_b_tower`, `fr_m_tower` | 0.5 | 2 s | 1.8 s |
  | `fr_l_gener` | 0.7 | 1.43 s | 1.29 s |

  Doors open in 1 to 5 s the same way. Up to 100 ms more pass before the
  first step starts.

  **Computer 0 is the file's first class-13 part** (*read*, and *measured*):

  - `CBuilding` files its items in the item manager's order, appending each
    class-13 item to its computers as it meets it (`Terrain.dll:0x100583a2`).
  - The item manager's order is the control system's component list. The
    loader appends one component per section-4 record, in file order
    (`Control.dll:0x1000905f`, `0x1002d792`).
  - It matters on 8 of the 18 buildings with two class-13 parts: the three
    mines, the three stores and `fr_b_tower`, `fr_m_tower`. Their second part is
    a wrapping channel at rate 0.2, which would capture at 4.5 s. Their pods
    capture at 1.8 s.
  - On the other 10, both parts have the same rate.
- **The callback takes the building** (`iron3d.dll:0x10061050`).
  - **Same clan** (`0x100610c2`): nothing is captured. `0x10062630` runs
    instead, and **it opens the building for the player** (*read*):
    - It acts only if the mode at the front of the stack is not 7, the game menu
      (`0x1006267e`, the front record through `0x10044190`), and only for the player's own
      unit: the unit's record must be the player's clan, and
      either its `+0xa2` must be set (the player drives it,
      [below](#a-neutral-unit-is-taken-by-the-hero--read-and-measured)) or it
      must be a hero. An AI unit in its own pod does nothing, and nor does a unit the
      player rides along in at level 2: a take sets `+0xa2` at levels 0 and 1
      (`0x100750c9`) and clears it at 2 (`0x10075092`).
    - **It selects the building, whatever its Type** (*read*, and *seen*, 2026-12-13):
      the first thing past those tests, before the Type is looked at, is the building
      list's own selection with the building and 1 (`0x100626b1`–`0x100626ba` →
      `0x1007db80`), which lets every unit and any other building go, says
      `VOICE_SELECTED` unless it was selected already, and leaves the kind 2
      ([42-selection.md](42-selection.md#the-selection--read)).
    - It then switches the view by the building's Type through `0x10062bc0`:
      - the plant (`0x80000010`) to state 5 with page 5, and the institute
        (`0x80000400`) to state 5 with page 4 (`0x10084d80`);
      - the three bunkers to state 4;
      - the medium and large towers to state 6, unless `0x10033e40` refuses;
      - the generator, mine, storage and Outpost to `0x1007d0a0` and
        `0x100a5660` instead.
    - State 5 with page 5 is the plant's own screen, the factory screen
      (*read*, [36-factory.md](36-factory.md)). What the other states show was
      not read.
    - Before switching, it sends command 740, `CMD_JAMES_WINGMAN_MENU`, through
      the command handler when an interface object's flag is set
      (`0x100626dd`) — which reads as closing the wingman menu when it is up
      (*guess*). By `Type`
      (`0x10062708`): `0x80000010`, the plant, goes to state 5 and page 5;
      `0x80000002`, `0x80000004`, `0x80000008` and `0x80000040` — generator,
      mine, storage and Outpost — go to `0x10062732`; `0x80000020`, which no
      shipped building carries, does nothing (*measured*).
    - **A generator, mine, storage or Outpost opens no screen** (*read*;
      *corrected* 2026-12-13). What the two calls are handed is the call's second
      argument, **the unit that took it**, not the building (`0x10062732`): `0x1007d0a0`
      on the unit list, which would select that unit in the building's place and does
      nothing for a hero (`0x1007d0d4`), and `0x100a5660`, which makes it the
      interface's current unit (game `+0xaec`; the building's word is `+0xaf0`) and
      recomputes the view state (`0x100a1c30`). So a hero on foot leaves the building
      selected, and a bot driven into the pod is selected instead.
  - **Any other clan, single player** (`0x10061192`): the building's record
    changes owner and calls `MBehaviour::Capture` with the newcomer's clan
    (`0x10032fd0`), then the voice below plays. **There is no check of
    alliance, damage, power or defenders.** An ally's building is taken the
    same way ([below](#capture--read) for the voice it plays).
  - **The taker then has the building opened at once** (*read*). The
    ownership change (`0x100a48a0`) shows string 5039, *"Building is
    captured"*, as a System line (`0x1007eb60`), plays the voice, and always
    ends calling the opening above with the building and its taker
    (`0x100a4e2d`). So the pod's one firing both takes a building and, for the
    player's own unit, opens it: a hero that takes a plant sees the plant's
    screen with the message. The recording of *The Constructor* shows both in
    the same frame, 106.3 s in
    ([24-motion.md](24-motion.md#walking-into-a-building--read-and-measured)).
  - **Network games:** only the machine that owns the building (*guess*, from
    the check against `+0xad4`) does the capture, then broadcasts it:
    `IQueue::ChangeOwner` (`World3D.dll:0x10004f50`) sends message
    `GMSG_CHANGE_OBJECT_OWNER` `0x80000007`, whose handler calls `Capture` on
    the other machines (`0x1000672b`).

So what keeps a large bot from capturing is not the capture code. The capture
order refuses anything bigger than size class 2, and `MakeInsideDest` will not
route one to a pod (above). Whether a large bot driven by the player could reach
a pod is *measured* on the main teleport alone, whose door lets in no medium or large
machine ([Taking it](#taking-it--read-and-measured)); the other 20 were not measured.

**What changes** (`MBehaviour::Capture`, `Behavior.dll:0x10008e40`): the
building's task list is dropped, it leaves its old clan's power distributor,
takes the new clan, and joins the new clan's distributor and SuperAI. The
clan's minds do not come into it — buildings hold none.

**And what it wears** — *read*. The owner change is the building record's
slot 6 (`iron3d.dll:0x10032fd0`, vtable `0x100e5c4c`): it gives the building a
place in the new clan's list (`0x10032ffa`), calls `Capture` when its flag is
set (`0x1003300c`), and stores the new clan at the record's `+0x24`
(`0x10033012`). The record's step writes that clan's sign into the building's
control system as its material track every game frame (`0x10033072`), so from
the next frame the emblem on the building's walls, `B_LBL_01`, is the taker's
([07-objects.md](07-objects.md#who-picks-an-object-meshs-material-track--read))
— *seen* on training mission 4's Large Factory, cell 6 before and the arrow
after. In a network game the step runs for the player's own clan's records
alone, so there a building taken from the player keeps the player's sign on
the player's machine (*derived*)
([07-objects.md](07-objects.md#in-a-network-game-and-after-a-load--read-and-seen)).
A captured unit's changes the same way
([below](#a-neutral-unit-is-taken-by-the-hero--read-and-measured)).

**What the player hears** (`iron3d.dll:0x100a48a0`, *read*). The routine
first compares the taker's clan with the player's (`0x100a4950`).

- **The player's clan gains the building.** 5039 shows as a System line, and
  the voice goes by the old clan:

  | the old clan | voice |
  |---|---|
  | a neutral type, 3 (`0x100394a0`) | `VOICE_NBUILD_CAPTURE` |
  | its word towards the taker is 1 (`0x10039460`) | `VOICE_NBUILD_CAPTURE` |
  | its word is 0, hostile (`0x10039440`) | `VOICE_EBUILD_CAPTURE` |
  | any other word, 2 allied among them | `VOICE_BUILD_CAPTURE` |

  The taker need not be the hero. An AI unit of the player's clan gets the
  same line and voice: *Teleport*'s helicopter is announced at 175.5 s
  ([31-packages.md](31-packages.md#the-capture-tick-by-tick--read-measured-and-seen)).
- **The player's clan loses the building** (`0x100a4c40`):
  `VOICE_BUILD_CAPTURE` plays, and no System line shows.

These are the words of [25-sensors.md](25-sensors.md#how-the-game-colours-what-it-marks--read-and-measured),
where 1 is neutral and 2 allied. So an ally's building does not give the
neutral's voice.

The cursor over a building a selected capturer can take is
`CAPTURE`, `ui/capture.ani` (`ui/cursor.cfg`, *measured*).

### What a pod does with a shell — *read*, and *measured*

**A shell's pod never opens** (*read* 2026-12-20, *correcting* the reading of 2026-12-18 struck
below). The pod's node is one of 0 hit points, and every such node **copies its parent**: the
loader's status 4 from the mesh flag `0x400`, which takes the parent's life fraction into the
node's own at every stage check, and status 8 from `0x1` without `0x80`, which takes its stage
(`Control.dll:0x1000f9d0`, `0x1000f9e3`, `0x1001130e`–`0x10011344`); all 221 such nodes carry
one or both and no other node of the install does
([26-damage.md](26-damage.md#hit-points--read-and-measured)). *Measured*, on all 21 pods the
copy runs up a chain of such nodes to a node with hit points: on 19 a never-hidden hull of 35,000
to 100,000 and two stages, five to eight links up; on the Outpost and the Medium Main Teleport the
floor under the pod, 40,000 and 500,000, never hidden; on the generator its node 0. A shell has
lost every node with hit points, so the pod's node reads a fraction of 0, and the item update
does nothing while it does (`0x10020900`, component slot 2 at `0x10021820`): switched on by a
taker in its zone, the pod's item never steps, never reports done, and the building never calls
its callback. Its node and its floor are hidden besides: 19 of the 21 copy the hull's stage and
take their one and last, and the other two take it from the fraction of 0. So a burnt-out
building cannot be taken, by the hero or anyone, and nothing below happens.

~~**A burnt-out building's pod fires as a standing one's** (*read* 2026-12-18, every step).
Nothing on the pod's way asks the building's life:~~ The steps as read then, which stand but for
the pod's node:

- **The tick runs.** A shell's control system goes on, so its object goes on taking the world
  frame's message 1, and `CBuilding`'s slot 13 hands every message 1 to its own `SendMsg`
  after its agent (`Terrain.dll:0x10057b30`–`0x10057b80`). `SendMsg` and the zone test read
  positions and the pod's state alone ([Capture](#capture--read)). The one owner word on the
  way is the occupant's own: the pod fires only for an occupant whose word is not `0xfffe`
  (`0x100574e0`, the compare at `0x1005752f`).
- **The item opens.** A building's death writes the owner word and stops there
  (`Control.dll:0x100110ab`), so its controller tick still runs the time driver
  (`0x1000c745`) and the item's update (`0x10020900`). That update does nothing while its
  node is destroyed, which component slot 2 (`0x10021820`) reads as the node's life fraction
  at 0 ([28-chassis.md](28-chassis.md)).
- **The pod's node is never destroyed** (*measured*). On all 21 buildings with a pod, the pod
  component's node, the `.ctl` record's `+4`, carries **0 hit points** in the building's
  `.ndp`: 221 of the 516 `fortif.rlb` nodes do, in 22 of its 30 tables, and no node of any
  other archive does. A node of 0 hit points is never damaged
  ([26-damage.md](26-damage.md#hit-points--read-and-measured)), ~~so its fraction stays 1 and
  its stage 0~~ — *corrected* 2026-12-20: it copies its fraction and its stage from up its chain,
  0 and the last on a shell (above).
- ~~**The pod room's floor stands.**~~ On all 21 that floor is the pod node's parent: of 0 hit
  points on 19, and never hidden (mesh flag `0x100`) on the Outpost and the main teleport,
  whose parents hold 40,000 and 500,000. Under 715 of the 916 hall-way vertices of the 21
  there is a floor of the building within 4 m, and on all 715 it is a node of 0 hit points or a
  never-hidden one; the other 201 stand over no floor of the building. ~~The control is the
  same count over every walkable face of the 21 meshes: 1,476 of 12,571 lie on nodes a shell
  loses. So a hero walks a shell's hall way to its pod as he walks a standing building's.~~ A
  shell keeps the never-hidden ones alone: the nodes of 0 hit points go with the hull they copy.

**The callback takes the record.** It compares the taker's word with the building record's
cached `+0x24` (`iron3d.dll:0x100610ad`–`0x100610c2`), and a death leaves `+0x24` as it was.
It is written by the record's bind from the object's word (`0x1007e52a`, called by the
building record's set-up, `0x10032d69`), by the owner change (`0x10033012`) and by slot 2's
plain setter (`0x100355a0`). `iron3d.dll` holds `0xfffe` in its 37 compares and nowhere else:
it never pushes, moves or stores it. So a shell's record holds the clan the building had when
it burnt out.

- **That clan's own unit only opens it** (`0x10062630`): selected, a plant's screen, a research
  centre's page, a bunker's view; a tower's guns are refused, its first test the dead word
  ([below](#what-0x10033e40-refuses-on-a-tower--read-and-measured)). A bunker's view in view
  state 2 is then rolled back at the frame's end by the same test
  ([39-boarding.md](39-boarding.md#what-the-frame-rolls-back--read)).
- **Another clan's unit takes it.** Slot 6 with (the taker's clan, 1): the taker's SuperAI
  files the shell as slot 4's event 2, whose filing asks no owner word
  (`ai.dll:0x10001880`, its record `0x10003d90`), steps its count of the type and works its
  base radius out again; `MBehaviour::Capture` runs whole, refusing only a *new* clan of
  `0xfffe` (`Behavior.dll:0x10008e8e`) and never the killed flag: it drops the task list, tells
  the old SuperAI, *Fort_Captured* (`0x10008f97` → `0x1000d580`), moves the building from the
  old clan's distributor to the new one's and takes the new SuperAI, its areal map and its
  research tree; and its owner word goes through the setter, which refuses to write over
  `0xfffe` (`0x10008f7b` → `Control.dll:0x1000f1f0`). `+0x24` becomes the taker's. Then
  `0x100a48a0` sets the record again, shows *"Building is captured"* with the voice by the old
  clan when the player gains it, gives a plant a factory record (`0x100875e0`) and a research
  centre its place in the list, and opens it for the player's own unit.

**What it makes of it** (*read*, and *derived*). The record's step signs the building with
`+0x24` every frame (`0x10033072`), so the shell wears its taker's emblem from the next frame.
Everything that reads the word still reads `0xfffe`: the lists, the HUD, the target list, the
radar, function 52, the teleport's walk
([Teleport in](#teleport-in-0x8000--read)). The behaviour's takt still returns at once for its
killed flag, which only its constructor clears
([26-damage.md](26-damage.md#hit-points--read-and-measured)). The taker's list counts the
shell for functions 31 and 34 until the taker's next takt, which finds its word not the clan's
and marks it lost
([34-progression.md](34-progression.md#what-takes-an-object-off-the-clans-own-takt--read)),
7 to 8 s at most (*derived*). No recording was looked at for a shell's pod.

**The engine** compared the taker with the clan a shell no longer has and handed the shell its
taker's clan, the owner word with it, so a hero at a burnt-out factory's pod made it the
player's again (`play.rs`, `pod_fired`). Since 2026-12-18 it keeps each shell's record clan
beside its word (`Play::shell_clans`): the shell signs with it and the pod compares with it,
and the word stays nobody's. ~~Its shell's pod fired.~~ Since 2026-12-20 its nodes of 0 hit points
copy their parents and a building's items ask their node's fraction, so a shell's pod stays shut
with the hero in its zone and the record keeps the clan it burnt out as
(`mission_02s_shell_never_opens_its_pod`).

### The zone's height is the pod node's parent's box — *read*, and *measured*

**Computer 0 keeps two node references** (*read*). Each holds the building and
a node index:

- `+8`, **the first node the pod's item plays**, filed with the item
  (`Terrain.dll:0x100583a2`–`0x100584e8`);
- `+0x48`, **that node's parent**. The filing (`0x100585df`) hands `+8` to the
  building's `IAnimation` (`CBuilding +0x24`), slot 29
  (`AniMesh.dll:0x10005b40`). That slot fills a record about the node whose
  `+0x14` is the node record's `+0x18` (`0x10005bb9`), the parent
  ([26-damage.md](26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured)).
  The filing stores it beside the building (`0x1005860d`–`0x10058662`).

**The zone test** (`0x10059d80`, *read*) asks the building's `IJointMesh`
(`CBuilding +0x38`, interface `0x20`, `0x10055fb3`) about both, in world space
(query 2):

1. **Across the ground.** Slot 3 (`AniMesh.dll:0x1000f3b0`) gives `+8`'s
   sphere: its level-0 slot's sphere through the node's matrix. The object's x
   and y must lie within 0.8 × that radius of the centre (`0x10059de9`).
2. **In height.** Slot 4 (`0x1000f760`) gives the eight corners of `+0x48`'s
   level-0 slot box. The box is the current damage variant's
   (`0x100124d0` with level 0 and variant −1), scaled by the object's scale and
   carried through the node's matrix. Corner 0 is the box's minimum and corner
   7 its maximum (`0x10011850`). The object's z must lie between corner 0's z
   and corner 7's, whichever is higher (`0x10059ec8`–`0x10059f26`).

**The object's position is its bounding-sphere centre** (*read*). The
notification that files a child (`0x10059ff1`) keeps `IMesh2` slot 9's sphere
in world space, the same centre a door measures. A hero's bounding sphere
spans its chassis's and turret's header spheres. On `tut3_p.dat`, as on
`tut2_p.dat`, its radius is 2.01 and its centre 1.62 above the foot of its
chassis box at rest, which is where it stands (*derived*).

**On every building** (*measured*, model space at rest). Take the pod node's
sphere centre across the ground and a hero standing on each floor under it.
Exactly one of the floors puts the hero's centre inside the parent's box, and
no item plays the parent, so the box stays where it rests. On all 21 buildings
with a pod that floor is the pod room's:

| building | pod node | parent | parent's box, z | the floor inside | the pod node's own sphere, z centre and radius |
|---|---:|---:|---|---:|---|
| `fr_l_gener`, the Small Generator (`gener01.dat`) | 4 | 3 | −12.48 … −6.72 | −12.48 | −3.84, 6.39 |
| `fr_l_bunker`, the Small Bunker (`sbunk01.dat`) | 5 | 4 | −13.96 … −3.41 | −12.04 | −9.13, 5.96 |
| `fr_l_store`, the Small Warehouse (`sstore01.dat`) | 11 | 10 | −29.24 … −18.69 | −27.32 | −24.41, 5.53 |
| `fr_b_plant`, the Large Factory (`lplant01.dat`) | 25 | 23 | −14.32 … −3.77 | −12.40 | −9.67, 4.77 |
| `fr_l_angar`, the Outpost (`shang01.dat`) | 2 | 1 | 0 … 36.86 | 0.48 | 4.79, 6.37 |
| `fr_m_mtp`, the Main Teleport (`mtp_m_n1.dat`) | 13 | 7 | 3.84 … 15.69 | 5.32 | 0.91, 6.37 |

*Derived:* the pod node's own sphere is not the bound. It happens to hold the
hero on 20 of the 21. It does not on the generator: the pod's item plays the
platform `ic22`, which rests 5.8 m above the floor. Its sphere reaches down to
−10.23, while the hero's centre on the pod room's floor is at −10.86.

## The main teleport — *read*, *measured*, and *seen*

The Main Teleport is the goal of Mission 04, *Teleport*
([34-progression.md](34-progression.md#mission-04-teleport-end-to-end--derived)).
The hero takes it at its pod like any building. Then the hero walks under its
arc, is moved into a chamber buried beneath it, and walks up to a force field.
Reaching the field raises the clan script's `Hero_Teleported`, and the training
script's handler wins the mission.

### What the building is — *measured*

`mtp_m_n1.dat` is `fortif.rlb`'s `fr_m_mtp`, plus `parts.rlb`'s `u_mtp_def_a_01`
on node 12 (`Base_DF`). Its nodes at rest, in model space:

| node | what | materials | extent |
|---|---|---|---|
| 1 `o01` | the arc, and the floor under it at z 3.84 | `B_MTP_01`, `02L`, `05` | x ±32.3, y −47.0 … 13.7, z 3.84 … 19.2 |
| 6 `o10` | a flat sheet across the arc's middle, x = 0 | `B_TELEPORT2` | y ±5.4, z −5.9 … 3.84 |
| 7 `o09` | the tower's base, with the pod room | `B_COMP_4G`, `B_GEN_*`… | y −44.3 … −28.7, z 3.84 … 15.7 |
| 8–11 `o02`–`o05` | the mast; `o05` turns (a class-3 device, rate 0.4) | `B_PG*` | up to z 34.2 |
| 12 `Base_DF` | the socket of the mast's head: the deflector part, whose hub and vanes its own class-21 component turns at 0.5 turns a second under two sparks ([28-chassis.md](28-chassis.md#every-component-is-stepped-not-only-a-device--read-and-measured), [13-control.md](13-control.md#a-buildings-load-group--read-and-measured)) | | about z 22.5 |
| 13, 14 `o06`, `o07` | the pod's two computers, rate 0.4 | `B_COMP_3G` | about (0, −36.5) |
| 2–4 `i01`–`i03` | the **chamber** | `B_MTP_02L`, `06`, `07BT`… | x −40.9 … 20.1, y −45.6 … 17.4, z −32.0 … −7.5 |
| 5 `i04` | the **field**: a hexagon at the chamber's end | `B_TELEPORT` | x −6.9 … 6.3, y −41.1 … −31.7, z −23.1 … −11.8 |

- **`B_TELEPORT` and `B_TELEPORT2`** are unlit cyan: ambient (107, 228, 255), a
  black diffuse, alpha-blended. Their one track steps through cells 5–7 and 8–9
  of `TPG01` a cell every 50 ms.
- **The chamber is buried.** On Mission 04 the building stands at z 96.29, and
  the ground over the whole of it is 100.0–100.3. The chamber's top is 88.8.

**The hall way** is 13 vertices in four chains, and none of the four meets
another. Model and world positions below are for Mission 04's placement,
(1153.67, 1265.86, 96.29), turned 0.739:

| vertex | flags | node | model | Mission 04 | links |
|---:|---|---|---|---|---|
| 4 | exit | `o01` | (41.04, 0, 6.95) | (1184.0, 1293.5, 103.2) | 5 |
| 5 | — | `o01` | (33.84, 0, 6.95) | (1178.7, 1288.7, 103.2) | 4, 6 |
| 6 | `0x8000` in | `o01` | (1.92, 0, 6.95) | (1155.1, 1267.2, 103.2) | 5 |
| 7 | `0x8000` in | `o01` | (−1.92, 0, 6.95) | (1152.3, 1264.6, 103.2) | 8 |
| 8 | — | `o01` | (−33.84, 0, 6.95) | (1128.7, 1243.1, 103.2) | 7, 9 |
| 9 | exit | `o01` | (−41.04, 0, 6.95) | (1123.3, 1238.2, 103.2) | 8 |
| 10 | exit | `o01` | (0, −53.04, 6.95) | (1189.4, 1226.7, 103.2) | 11 |
| 11 | — | `o01` | (0, −48.72, 6.95) | (1186.5, 1229.9, 103.2) | 10, 12 |
| 12 | `0x40` pod | `o09` | (0, −36.50, 6.95) | (1178.3, 1238.9, 103.2) | 11 |
| 3 | `0x10000` | `i01` | (−27.84, 10.08, −27.37) | (1126.3, 1254.6, 68.9) | 1 |
| 1 | — | `i02` | (−4.80, 11.04, −21.61) | (1142.7, 1270.8, 74.7) | 2, 3 |
| 2 | — | `i02` | (0.96, −2.64, −17.29) | (1156.2, 1264.6, 79.0) | 0, 1 |
| 0 | `0x4000` out | `i03` | (0, −32.16, −17.29) | (1175.3, 1242.1, 79.0) | 2 |

So:

- A ramp from each end of the arc runs to one side of the sheet: vertices 6
  and 7 stand 1.92 either side of it.
- A stair from the third exit climbs to the pod under the tower.
- The chamber runs from vertex 3 past 1 and 2 to vertex 0, 0.5 in front of the
  hexagon. That way is 68.76 long.
- Nothing walks from the arc into the chamber.

### Taking it — *read*, and *measured*

**The pod is an ordinary pod.** Computer 0 is node 13. Its sphere is centred at
(0, −36.49, 0.91), radius 6.37, so the zone reaches 5.10 across the ground.
The zone's height is `o09`'s box, 3.84 to 15.69. A hero on the pod room's floor
at 5.32 has its centre at 6.94, inside that box (the table above). The pod's
rate, 0.4, fires the capture 2.25 s after the hero stops in the zone.

**The callback treats it as any building of another clan**
([Capture](#capture--read)). "Building is captured" shows. The opening that
follows switches on the Type less `0x80000002` against `0x3e`
(`iron3d.dll:0x100626f2`). A main teleport's `0x80000200` falls past the switch,
so it opens no screen. **It is selected all the same** (*corrected* 2026-12-13): the
selection comes before the switch ([Capture](#capture--read)). *Seen* at 410.43 s of
"training mission 4", as the pod takes it: its icon on the satellite map turns from grey to
white, and the factory's, selected since the hero entered it, from white to light blue, on
one video frame.

A unit's capture order refuses a main teleport (`0x10030252`,
[31-packages.md](31-packages.md#what-each-package-does--read)). ~~So only a hero
on foot takes it, or a player-driven small unit standing in the pod room.
Whether such a unit fits is not established.~~ So no unit is *sent* to take it. **But a
small unit that comes to stand in the pod room takes it, whoever drives it** (*read*, and
*measured* 2026-12-13):

- **The pod asks nothing the hero alone has.** The zone test reads a position
  (`Terrain.dll:0x10059d80`) of any object standing on the building that has a mesh and a
  life system (`0x10059f40`), and the callback compares the occupant's clan with the
  building's record's and nothing else (`iron3d.dll:0x100610c2`): no Type, no size, no
  driver, no order. The Type `0x1020000` is asked by the arc's and the field's places alone,
  below, and the opening that follows for the player's own unit (`+0xa2` set, or a hero)
  puts up no screen at a main teleport.
- **The size is asked of a walk, and kept by the door.** All 21 pod vertices let a walk of
  size 1 or 2 alone through
  ([24-motion.md](24-motion.md#the-hall-way-gates-in-the-shipped-buildings--read-and-measured)),
  which is the search's test and not the player's keys'. What a driven machine meets is the
  walls. Over `fr_m_mtp`'s 1,214 level-0 faces, less the 72 a mover passes, the widest sphere
  that gets from outside the third exit into the pod's zone, in at the tower's door at model
  (0, −42), has a radius of **3.17**. The pair is made with the node sphere
  ([24-motion.md](24-motion.md#collision-between-objects--read)): of the 328 units in
  `UNITS/UNITS` all 21 tiny ones fit (1.81 to 1.90) and 136 of the 143 small (1.59, the
  heroes', to 2.92), the other seven being six animals and the monster `41_mons`, 15.36;
  **no medium one does, 3.76 at the least, and no large, 5.92**. (Measured again the same
  day, when the node sphere was read anew as its nodes' own spheres joined: the monster
  had fitted by the old reading, which left its node 0 out.)
- **On Mission 04** that is the helicopter, tiny, 1.81: the player takes it over from the
  HQ's command view ([40-command-mode.md](40-command-mode.md#telepresence-mode-2--read)) and
  flies it up the stair. The script asks whose the teleport is (function 52) and not who took
  it, so the fifth objective completes and message 14 plays; the fourth robot's message 13
  has nothing to do with the pod. Only the hero can then go through.

*Derived*: an AI's small unit that strays into the zone, a follower at the hero's heels,
takes it the same way. No recording shows either. openparkan's does it, on the player's keys
(`mission_04s_helicopter_driven_from_the_hq_flies_in_at_the_teleports_door_and_takes_it`).

### Who stands in a place — *read*

`MBehaviour`'s place set (`+0x3d0`) runs its tick (`0x10018ac0`) from the
behaviour's takt. This happens before the takt returns for a neutral clan, so
it runs on the neutral teleport too. The set's own timer is built from
(0.1 s, 0.1 s) (`0x10003749`, `0x10003754`). That is 64 ms plus a random share
of 64 ms (`0x1004c550`), so the tick runs every 64–127 ms, a whole number of them.

**The share is `Behavior.dll`'s own `rand()`** (*read*): the draw's low byte × 64 ÷ 256,
truncated (`0x1004c569`–`0x1004c585`), from the C library's generator at `0x1004ce3c`,
never seeded and one stream for the module
([23-economy.md](23-economy.md#what-else-draws-on-the-steps-stream--read-and-counted)).
A place set's and each place's timers are two of the 111 other sites that step it, so
which share comes when hangs on everything else the module draws.

**So there is no sequence to reproduce, and what it could move is small** (*read*, and
*derived* 2026-12-13). The stream's state, `0x10063c1c`, has two references in the module,
both in the generator itself (`0x1004ce3c`, `0x1004ce4c`): nothing seeds it, saves it or
loads it. It starts at 1 with the process and runs on through every menu and mission, a step
for each timer a frame finds out and each link a path search expands, so the game lands on
another place of it each time it is played, and neither a save nor a recording holds which.
What holds from run to run is the spread, which an engine's own stream of the same generator
keeps: bits 16 to 23 of the state take every value alike, so the 64 lengths come evenly.

A timer is out once the clock, whole milliseconds, is *past* it (`ja`, `0x1004c55e`), and a
place's is asked only on a tick of its set (`0x10018b90`). So a place's occupants are
refreshed 65 to 254 ms after the last time, 144 on the mean, and a frame more at worst,
whatever the draws: played out over a million ticks on one stream, and on one with up to 40
other draws between any two, the figures are the same. The phase moves when a coming or a
going is noticed, by that much and no more:

- **at a teleport's in or out place** (8 in and 5 out placed over the 29 missions), the hero
  is sent down, or the mission won, up to 254 ms and a frame after it comes inside;
- **at a dock** (235), the give is measured over the time since the set's last tick
  (`0x10018b0e`), so none is lost between ticks, and a visit's two ends are each out by at
  most 2.5% of a full charge, life or magazine, a tenth a second over 254 ms;
- **at a mine's or a storage's place** (15 and 4), by at most 1.3 ore at each end, at the
  Large Mine's 5 a second;
- **the power byte** is worked out on every tick of the set, 65 to 128 ms apart.

136 of the 167 placed buildings hold such a place (*measured*).

**The place records** are 0x3c bytes (built at `0x100188e2`):

| offset | field |
|---|---|
| `+0` | the vertex |
| `+8` | its flag word |
| `+0xc` | its second word, the node it rides on |
| `+0x10` | the occupancy timer, (1, 1) words: 64–128 ms |
| `+0x18` | the list of occupants' ids |
| `+0x2c` | the speed bound |
| `+0x30` | the radius: 5, or 10 at ground level |
| `+0x34` | the height: 3, or 12 at ground level |
| `+0x38` | a byte, whether the place is at work: the teleport's power (below), a dock serving someone, an ore place a transport ([13-control.md](13-control.md#a-buildings-load-group--read-and-measured)) |

A vertex becomes a place only with a bit of `0xf8` or `0xc600`
(`0x100189a7`–`0x100189b3`). So the `0x10000` vertex is no place.

**Each tick first asks the building about the place's node.** When the node word
is not −1 and the building's interface `0xb`, slot 16, answers non-zero for it,
the place is passed over whole (`0x10018b55`–`0x10018b83`): its occupants are not
refreshed and nothing is done to them. ~~What that slot asks is not read; a destroyed
node is the *guess*.~~ **Slot 16 answers the node's stage held below its stage count**
([31-packages.md](31-packages.md#the-escape--read)), so it is a *damaged* node, and only
one of more than one stage: a node of one stage reads 0 however hurt, gone included.
*Measured*: 16 of the 47 places of the 29 hall ways ride a node of two or three stages,
among them the mine's loading place and the storage's unloading place on all three of
each, a medium main teleport's two in places, and the rest docks and pods.

**The occupancy refresh** (`0x10018310`) runs when the place's timer is due.

1. It takes the vertex's world position from the hall way (interface `0x303`,
   slot 5).
2. It asks the building for the objects about a vertical segment through the
   vertex. The segment runs up to 3 above the vertex. Down, it runs 3 below at
   a pod or a teleport-out place (`0x40`, `0x4000`, tested at `0x1001837a`),
   and 0.7 × 3 = 2.1 below at any other place (the float at `0x10059788`).
3. For each object it reads the world velocity against the bound, then takes the
   object's matrix translation, its **origin** (`0x10014b30`).
4. `0x10022c80` projects that origin onto the segment. It counts the object
   only when the projection falls between the segment's ends (`0x10022cfa`,
   `0x10022d0b`) and the origin lies within the radius of it (`0x10022d6e`).

So a place is an upright cylinder, radius 5, from 3 (or 2.1) below the vertex
to 3 above it: not a box.

*Measured* on `fr_m_mtp`, with a hero's origin 1.45 above its feet:

- **In places.** On the arc's floor at 3.84 about vertices 6 and 7, the origin
  stands at 5.29, inside 4.85 to 9.95.
- **The out place.** Straight under vertex 0 the chamber's floor is −21.87,
  which leaves the origin 0.13 below the cylinder. The floor rises within the
  5 m toward vertex 2, from −21.74, so a hero walking up to the field comes
  inside.

### Teleport in: `0x8000` — *read*

For each occupant, every tick (`0x10018c84`–`0x10019132`), these must all hold:

- **Type `0x1020000`, a hero** (`0x10018d2a`).
- **The teleport's owner** is the hero's (`0x10018d4d`), and the owner's low
  word is not `0xfffe`, destroyed.
- **Power: every generator is the hero's clan's.** The tick walks `World3D.dll`'s
  queue list 3 (`GetQueue`, slot 13), taking each object's Type through
  interface `0x10`.
  - The first `0x80000002` it meets that belongs to another clan ends the walk,
    and the hero is passed over (`0x10018dd5`).
  - At least one must be the hero's.
  - The same walk, with the teleport's owner and skipping a neutral one, sets
    the place's power byte (`0x10018c55`).
  - **A list holds every registered object of its class, until the object is deleted**
    (*read*). Slot 13 hands out one of the static lists at `World3D.dll:0x1003a758`,
    3001 words a class, a count and 3000 pointers (`0x10007a00`). The lists are added to
    at two sites, the two registrations (`0x100057ea`, `0x100059d2`), and removed from
    at one, the queue's Unregister, slot 3 (`0x10006010`–`0x10006047`), which takes the
    class out of the object's id. Of the 2 calls at slot 3 in the install, both are
    `World3D.dll` deleting an object: at once (`0x10008887`, in `DeleteGameObject`) and
    from the list a walk defers it to (`0x10013af4`). The control is the same sweep at
    slot 13, the list itself, which finds 21 callers across six modules, the two here
    among them.
  - **So a destroyed generator stays in queue 3, and ends the walk** (*read*). A
    building is never deleted for dying: its death time is not set, and `KillGameObject`
    waits on that (`Control.dll:0x100110ab`,
    [26-damage.md](26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured)).
    Its Type stands, and slot 17 hands out its owner word as it is
    (`Behavior.dll:0x10009290`), `0xfffe` and nobody's, and the word is one-way. **Only the
    wreck's burn brings a generator to that** (*read*). Its node 0 has one hit point that
    neither a round nor a blast can reach, no building controller carries the kill, and the
    sphere's kill passes class 3 by; but under a fifth of its total the burn takes it from
    the last node down to node 0 ([26-damage.md](26-damage.md#hit-points--read-and-measured)).
    Nothing puts the burn out but life given back over the mark, and a building has no dock
    to give it and its own repair is switched off while it burns, so in single play only
    invulnerability spares it ([26-damage.md](26-damage.md#hit-points--read-and-measured)).
    ~~A generator shot that far burns out and shuts the teleport for good, whoever holds the
    others (*derived*; no recording of it was looked for).~~ **A generator shot that far burns
    out and shuts the teleport for good, whoever holds the others** (*read* 2026-12-18, every
    step). The walk asks each generator its owner word through `IGameObject` slot 17, which
    answers the control system's word as it is, through `ILifeSystem` slot 11
    (`Behavior.dll:0x10009290`, keeping its own copy at `+0xb00` only while the word is not
    `0xfffe`), and compares the whole word with the hero's (`0x10018dce`–`0x10018dd5`), whose low
    word the tick has just found not to be `0xfffe` (`0x10018d55`–`0x10018d66`): a burnt-out
    generator matches no hero, and ends the walk. The in place's byte is the same walk with the
    teleport's owner (`0x10018c47`–`0x10018c55`), so the arch's three fields go out with it. Nothing
    brings the word back: the setter refuses to write over `0xfffe` (`Control.dll:0x1000f1f0`), and
    `MBehaviour::Capture`, which a pod's firing calls ([Capture](#capture--read)), writes the word
    through that setter, so whatever a hero on the shell's pod sets off, the walk still reads
    `0xfffe` — and a shell's pod sets off nothing, its node copying the dead hull's fraction of 0
    ([What a pod does with a shell](#what-a-pod-does-with-a-shell--read-and-measured)). *Seen*: no recording on hand shows a generator burn out. *The Last Gate* (Part 10),
    the mission whose enemy sends its monster onto the generator and fails it with the
    generator destroyed, was read a frame every 5 s from its start to the field at 18:20: the
    generator stands with both its flames through the monster's fight beside it (16:40–17:35) and
    after (17:45–17:55). **The engine** shuts the in place and the fields on a shell, a hero on its
    pod or not (`mission_04s_teleport_shuts_for_good_once_its_one_generator_has_burnt_out`).
- **Property `0x208` is 0: the hero is no network mirror** (*read*). `0x208` is the
  behaviour's `+0xa64` (the getter's table, `0x1000aa2c`, answered at `0x1000a7f0`), and
  **the binary names it: `bMirror`**. `Capture` logs *"Capture(): bEditorMode || bMirror"*
  (`0x100090dc`) where it finds the word set, or bit 4 of `+0xa04`, the other name; and the
  behaviour's own name for itself is *"%X Mirror"* while it is set (`0x1000d0f7`, slot 43,
  before *"%X Dead"*). Bit 4 is then no network game's, as other pages had it: the constructor
  takes it from bit 2 of `World3D.dll`'s game mode word (`0x10003c6e`), which a host, a client
  and a lone player do not get (`0x10014006`, `0x1001400f`, `0x10014019` set 8, `0x10` and 4)
  and `stdSetGameMode` alone could, which no shipped module imports.
  - **What sets it.** The mode message, 7, with argument 2 (`0x10006266`), and, from the
    network's data, `SetState` of the synchronising interface `0x26`, at `+8` of the object,
    whose logic data opens a new mirror (`0x10009e70`; it stores at `+0xa5c`, which is
    `+0xa64` counted from that interface). The constructor and the mode message with 0 or 1
    clear it. Argument 2 is `World3D.dll`'s alone: `CreateMirror` (`0x100091fe`),
    `AddNewMirror` (`0x10009619`), the queued `ChangeOwner` (`0x10005031`), and
    `SetStateForGameObjects` (`0x10005d50`), which hands its state to every object of one
    network player: 2 after the player's objects have been sent out (`0x10008e5a`), 0 as a
    player is removed or paused (`0x10005bc9`, `0x10005d31`) and from `iron3d.dll`
    (`0x100a3cd2`). So in single play it is 0.
  - **What reads it.** Seventeen functions of `Behavior.dll` read the word, two of them
    through interface `0x26`, and the six places that ask for it as a property are there
    too: the place tick's five (the in, out, dock, loading and unloading places) and the
    fire control (`0x10024024`). A mirror runs no takt (`0x10004c68`), takes no order
    (`0x10004320`), and neither answers a hit (`0x100064ff`) nor hears a call for help
    (`0x100065a0`): its owner's machine does all of it. Nor does it feed the network:
    `GetSynchroData` collects nothing from one when a change is asked for (`0x1000954f`),
    and the figure the interface's slot 2 answers is 0 on one (`0x10009eaa`). No other
    module asks for the property: their seven uses of the number are face flags, a
    screen's x and a joystick's scan code.
- **The hall way has a vertex with bit `0x10000`** (slot 13 with −1,
  `0x10000`, 0, `0x10018e0f`). With none, the tick logs "Cannot find
  TeleportOut vertex".

**What it does.**

1. It reads the hero's matrix (interface 6, slot 8, kind 2).
2. It copies the matrix and puts the vertex's world position into its
   translation (elements 3, 7 and 11).
3. It writes the matrix back through interface `0xa`, slot 12, and interface 6,
   slot 7 (`0x10018e27`–`0x10018eaf`).
4. It makes the place's occupancy timer due (`0x10018eb9`).
5. It logs `SetControlPlace` and "MainTeleported Into".

**Nothing else is in the branch:** no effect, sound, fade or message, and no
change of speed. The rotation is copied unchanged.

- **The hero on foot only** (*derived*). The occupant must be the hero itself.
  A hero aboard a bot is out of the world's tree
  ([39-boarding.md](39-boarding.md#boarding--read)), and the bot's Type is
  another.
- **Where the hero lands** (*derived*, on `fr_m_mtp`). Vertex 3's origin is
  1.83 above what a hero's origin would be on the chamber's floor there (−30.65
  plus 1.45). So the hero lands and drops that far.

### Teleport out: `0x4000` — *read*

For each occupant (`0x10019158`–`0x1001923e`), these must hold:

- Type `0x1020000`;
- not destroyed;
- property `0x208` at 0.

**No clan and no power is asked.** The tick logs "MainTeleported". It then calls
the teleport's `MBehaviour` slot 46 (`+0xb8`, `0x10019234`) with the hero's id.
It does this on every tick the hero stays.

**Slot 46 is `MBehaviour::OnMainTeleportDetectHero`** (`0x1000c7d0`, from the
vtable `0x10059250`):

1. It logs its name.
2. It logs "Main Teleported!!!", or "But pTeleFunc == NULL". The pointer at
   `+0xa50` only picks the line: nothing in `Behavior.dll` calls through it.
   **And it is always null** (*read* 2026-12-13). `MBehaviour`'s slot 37 (`0x1000c730`)
   takes a number, 1 to 5, and a function, and files it at `+0xa50` to `+0xa60`. Of the 35
   calls in the install at that slot's offset, ten are on a behaviour and 25 on other
   objects, `Ngi32.dll`'s twelve on the Direct3D device among them. The ten are
   `iron3d.dll`'s, five as a building's record is first stepped (`0x100333a0`–`0x100333da`)
   and five on a unit's (`0x10075bf8`–`0x10075c2f`), and both hand number 1 a **0**. The
   control is the same two runs: number 2 ("new warbot … built", `0x10033490`) and number 4
   ("new building … built", `0x10033650`) get functions on a building's record, and number 5
   (`0x1007e730`) on both, and `Behavior.dll` calls those three (`0x1000c8c7`, `0x1000c953`,
   `0x1000d5c7`). So the log of every teleport reads "But pTeleFunc == NULL", and the event
   goes by the SuperAI alone.
3. It finds the hero's clan's SuperAI (`AI.dll`'s ordinal 2, `GetSuperAI`) only
   to test that one exists ("But piHeroSuperAI == NULL").
4. It hands the event to **the teleport's own SuperAI**, `+0x4c`, which
   `ReloadSuperAI` takes from the building's owner (`0x10008ce8`). That SuperAI's
   slot 18 gets the hero's id and a record whose first word is **8**
   (`0x1000c877`).

**SuperAI slot 18** (`ai.dll:0x100020a0`) picks a base handler:

- a building's id (high bit set) takes `+0x8a4`, the index of the handler named
  `Fort_Task_Complete` (`0x10001686`);
- any other id takes `+0x8a0`, the index of `Mech_GeneratorFound`
  (`0x1000165f`).

It hands on to `0x10005d70`, which does nothing while a handler is already
running (`+0x78`, `0x10005d88`). Otherwise it runs a handler at once:

- for a unit, events 1, 2, 3 and 8 run base, base + 1, base + 2 and
  **base + 3** (the table `0x10005e34`; event 8 at `0x10005e1c`);
- for a building, events 3 and 7 run base and base + 1.

So a hero at a teleport-out place runs its teleport's clan's
**`Hero_Teleported`**. *Measured:* in all 58 scripts the handler three after
`Mech_GeneratorFound` is `Hero_Teleported`. Seven give it a body:

- `tut4_pl`, `tut4_pl2`, `c1m4p`, `c2m4p`, `c3m4p` and `c4m2p` send
  `SYSTEM_MESSAGE` with `MISSION_COMPLETE`;
- `c5m1p` counts `BUILDING_GENERATOR` first, completes objective 1, then sends
  the same.

A repeated `MISSION_COMPLETE` does nothing
([34-progression.md](34-progression.md#after-the-outcome--read-and-measured)).

### The power byte — *read* in part

- **What sets it.** An in place's `+0x38` holds whether the teleport's clan is
  not neutral and holds every generator.
- **What a change does** (`0x10019772`–`0x10019814`).
  - The tick asks the behaviour's `+0x68` interface, slot 12, for a list of
    words for each of the building's class-25 parts.
  - At an in place (`0x100197dd`) it sets state `0x20`, or 0, through slot 6 on
    every part whose list is not empty.
  - At any other place it sets the state only on a part whose list holds the
    place's node word. There the byte is whether a dock or an ore place has
    anyone it serves
    ([13-control.md](13-control.md#a-buildings-load-group--read-and-measured)).
- **The parts.** `fr_m_mtp` has three class-25 parts, on `o01`, `i01` and
  `i03` (*measured*).
- ~~**Still open.** What a class-25 part does with the state is not read.~~ —
  **read**: it runs its record's two groups, which start the part's effect looping and
  let it fall back. On `fr_m_mtp` that is the three `f_teleport_on` fields
  ([13-control.md](13-control.md#a-buildings-load-group--read-and-measured)).
- **During a briefing it is worked all the same**: a briefing pauses the units and no
  building ([21-briefing.md](21-briefing.md#the-world-meanwhile--read-and-derived)), and
  C02 M04's shows the enemy's arch filled.
- **At the start.** The first tick sets state 1 on every class-29 part
  (`0x1001982f`).

### The main teleports of the campaign — *measured*

| mission | teleport | its clan at the start | generators by clan |
|---|---|---|---|
| `CAMPAIGN.00/Mission.04` | `mtp_m_n1` | `Ntrl` | `Plr` 1 |
| `CAMPAIGN.01/Mission.01` | `mtp_s_n1` (`fr_l_mtp`, no teleport places) | `Plr` | `Plr` 2 |
| `CAMPAIGN.01/Mission.04` | `mtp_m_n1` | `Enm` | `Plr` 1, `Enm` 1 |
| `CAMPAIGN.02/Mission.04` | `mtp_m_n1` | `Enemy` | `Enemy` 2 |
| `CAMPAIGN.03/Mission.04` | `mtp_m_n1` | `Enm` | `Enm` 1 |

Outside Mission 04, then, the player must take the teleport and every
generator on the map before the arc sends the hero down (*derived*). The one
other teleport-out place, on `CAMPAIGN.05/Mission.01`'s large ruin, asks for
neither.

### Against the recording — *seen*

*Teleport*'s recording at 960 × 720, sampled at up to 5 frames a second:

| time | what |
|---|---|
| 399 s | "The Planetary Teleport…", message 17: the hero is in route 1 |
| 405–407.5 s | the hero climbs the stair toward the tower |
| 408.0 s | a green field fills the view, and the hero's own panel dims: the pod room |
| 408.6 s | message 13, *At last! Now rush this thing over to your plateau…*: the fourth robot |
| 410.4 s | "Building is captured", 2.4 s after the pod room |
| 411.0 s | message 14, *Now dive under the Teleport arc…*: objective 4 |
| 411.4–416.6 s | back outside, walking round and under the arc |
| 416.8 s | the view cuts to red organic walls: the chamber |
| 419.0 s | the blue hexagon ahead |
| 421.4 s | "MISSION COMPLETE !" over the hexagon, the HUD gone |
| 428 s | the campaign menu, *Teleport* done |

From 416.8 to 421.4 s is 4.6 s, which at 14 m/s is 64 m. That is about the
chamber's 68.8 less the place's radius of 5 (*derived*). **The hexagonal tunnel at the
end is no special view**: it is the chamber's field, `i04`, through the hero's
eye, under the outcome panel.

### For an engine

1. **Capture the teleport at its pod** as any building. It opens no screen.
2. **Run a place tick** every 64–128 ms over each building's places. Refresh a
   place's occupants every 64–128 ms: those whose origin lies inside the place's
   cylinder and moves no faster than the bound (1000 at a teleport place).
3. **At `0x8000`**, check each occupant:
   - it is the hero;
   - it has the teleport's owner;
   - every generator is that owner's, and there is at least one.

   If so, move the hero's origin to the hall way's first `0x10000` vertex. Keep
   its rotation and speed, play nothing, and refresh the place.
4. **At `0x4000`**, for the hero, run the teleport's clan script's
   `Hero_Teleported` handler at once, each tick, unless a handler is running.
5. **Draw `B_TELEPORT`** unlit and cycling. The end screen is the outcome
   panel over the world.

## A neutral unit is taken by the hero — *read*, and *measured*

Capturing a bot is not done at a pod. It is the hero's **Enter** —
`CMD_ENTER_STATE`, 730, "Enter warbot/HQ", bound to `SCAN_W_ENTER`
(*measured*) — in `iron3d.dll`'s command handler (`0x10071cd0`, case
`0x10071f08`):

1. **The player must be driving the hero.** The game view must be in state 1
   or 3, and the player's hero record must have its flag `+0xa2` set.
   `iron3d.dll`'s takeover (`0x10074ff0`) sets that flag when it hands a unit
   to the player (`0x100750c9`, with message 7 and 1) and clears it when it
   hands the unit back (`0x10075092`, `0x10075148`)
   ([29-weapons.md](29-weapons.md#who-may-drive-a-units-guns--read)). The
   flag's other writers are the record's constructor and binding, a
   briefing's start and end, and the help screen as it opens and closes
   (`0x1006788a`, `0x1006792a`), not the hero's body
   ([39-boarding.md](39-boarding.md#the-other-writers-of-0xa2--read)).
2. **The target must be a unit within 20.** It is the hero's current target
   ([25-sensors.md](25-sensors.md#the-players-target--read-and-measured)). A
   neutral unit makes itself that target the first time the hero comes within
   its sensor range ("Vacant vehicle detected...").
   Its `Type` must have no bit outside `0x103e000` (`0x10071fad`): transport,
   builder, warrior, HQ or hero. It must be within 20 of the hero across the
   ground (`0x10071fe7`).
3. **If the target's clan is neutral (type 3),** the unit is captured on the
   spot: `MBehaviour::Capture` with the player's clan (`0x1007202a`), a new
   owner on its record, and a place in the player's clan list. If it is a bot
   the hero can board, the hero then enters it: the view goes to state 1 with
   that bot (`0x100720e8`), as boarding one's own bot does
   ([39-boarding.md](39-boarding.md)). Otherwise a message is shown.
   - **A bot the hero can board** (*read*, `0x10071ff8`) is a record whose
     `+0x30` is 4 and which `0x10076d30` does not refuse.
   - That test refuses a missing record, an object already removed (its class
     word is `0xfffe`), a unit with no class-1 turret, and one whose turret's
     node has no life left: property `0x52`, the life over the maximum of the
     node the component names — node 1, the turret's body, on every turret
     part ([39-boarding.md](39-boarding.md#the-turrets-life-is-its-bodys-node-1--read-and-measured)).
   - So **a bot whose turret is shot off cannot be boarded**.
   - **A captured unit the hero does not board answers** (`0x10072050`–`0x100720b3`):
     its record's `+0x30` picks a voice as an order's acknowledgement does
     (`0x1008e840`; `_S` for 1 and 2, `_B` for 4 and 5, plain otherwise, never the
     voice given last), which goes through `0x10061ac0` with no speaker and so
     queues ([31-packages.md](31-packages.md#the-wingman-menu-from-first-person--read-and-measured)).
     It is one of `VOICE_ACKNOWLEDGE`, `VOICE_AFFIRMATIVE`, `VOICE_YES_SIR`,
     `VOICE_OK` and `VOICE_EXECUTE`, not `VOICE_SELECTED`.
   - *Measured* in Mission 01's recording, where the hero takes `helic` (`r_t_02`,
     class 1) and `tut1_mf1` (`r_m_02`, class 3): after the two "unit detected"
     voices (`vc_u_det.wav`, found at 226.8 s and 228.4 s, correlation 0.70 and
     0.78), `vr_yes_sir_s.wav` starts at 230.00 s (0.45), `vr_okay.wav` at 230.69 s
     (0.58) and `vr_yes_sir_s.wav` again at 231.43 s (0.43), each where the one
     before it ends, before the second objective's voice at 232.1 s. `vr_sel.wav`
     and its `_S` and `_B` sets are found nowhere above 0.18.
4. **If not,** Enter only boards a bot of the player's own clan. An enemy's or
   an ally's bot cannot be taken this way.

For a unit, `Capture` changes only its clan, SuperAI and areal map
(`Behavior.dll:0x10009051`), and **writes no mind**: a unit the hero's Enter
takes holds none, where a placed or built one takes a free entry as it is made
([23-economy.md](23-economy.md#the-bot-limit-is-the-clans-mind-count--read-and-measured)).
Nothing else found calls `Capture` on a unit: the AI clans have no way to take
a neutral bot (a search, not a proof).

**The record's new owner changes the unit's emblem** — *read*, and *seen*.
Enter stores the player's clan at the record's `+0x24` through the record's
slot 2 (`0x100355a0`, called at `0x10072035`). The record's takt writes that
clan's sign as the unit's material track every game frame (`0x10075727`), which
picks the cell of the insignia sheet its `R_LBL_01` batches draw
([07-objects.md](07-objects.md#who-picks-an-object-meshs-material-track--read)).
C03 M02's vacant LWW-2 Warrior (`32_l_pl`, of the neutral clan 3) wears a disc
low in a ring, cell 4, before the hero takes it ("Let's Play - Parkan: Iron
Strategy, Part 6.5", 9SBZOCWv_vE, 3:37) and the arrow, cell 0, after, in the
mission's first run ("Part 6", -yNnsqudMzw, 7:30).

*Measured:* the 22 units owned by neutral clans, all in the campaign, are
18 warriors (`0x1008000`), 2 HQs (`0x1010000`), a builder and a transport.
Every one passes the handler's unit test, and none of the neutral clans' 28
buildings does. One of the HQs is Mission 04's `tut4_hq.dat`, on an `R_B_03`
chassis (size class 4) with a class-1 turret, so the Enter that captures it
also boards it. A second Enter aboard then opens its command view
([40-command-mode.md](40-command-mode.md#an-hqs-command-mode-mode-3--read-and-seen))
(*measured*, `check_hq_command_mode`; the boarding *derived*).

## The clan word is a type — *measured*, and *read*

The clan record's word after the base position, which
[04-missions.md](04-missions.md) once called a 1-based index, is **the clan's type**:

| value | clans | named |
|---|---|---|
| 0 | 15 | `Anml`, `Natur`, `Bird1`, `nature2` — the animals |
| 1 | 37 | the players' clans |
| 2 | 30 | the enemies, and `Multi.05`'s `Ntrl` |
| 3 | 19 | `Ntrl`, `neutral`, `Ntr`, `Clan IIIn` — the neutrals |

It is the 1-based position of the clan only on 61 of the 101, because players
come first and enemies second.

**The file's word is the engine's clan type** — *read*. `MisLoad.dll` hands it
out first in a clan's info (`0x10001320`), and `iron3d.dll` stores it at `+0xc`
of its clan record (`0x10038ea0`). `ArealMap.dll` keeps a type per clan too
(`SystemArealMap::GetClanType`, `0x10020a10`, and `SetClanType`), and a clan it
does not know is type 3. The code treats 3 as neutral: `iron3d.dll` tests the
record's field against it (`0x100394a0`) to pick the voice above and to let the
hero take a unit (above), and a neutral or nature clan's bots never order
themselves to a dock (`Behavior.dll:0x10017dbd`). A radar module drops contacts
of both kinds ([25-sensors.md](25-sensors.md#what-the-ai-does-with-it--read)),
so the AI does not pick animals or neutrals as targets on its own.

**Neutrals own things** (*measured*): 22 units and 28 buildings across the
shipped missions — factories, an Outpost, a bunker and a generator in the first campaign's
tutorials, bridges, and on four multiplayer maps a research centre, a mine or
generators between the players. `Multi.05`'s `Ntrl` is the exception: type 2.

## The owner word, and `0xfffe` — *read*, and *measured*

An object's **owner word** is a clan's index, and it lives in the control
system at `+0x550`. It reaches the rest of the game two ways, and both give the
same word:

- **`ILifeSystem` slot 11** (`Control.dll:0x100087f0`, vtable `0x1003b59c`
  installed at the control system's `+4` by `0x10007293` and `0x100073aa`, so
  the slot's `this + 0x54c` is the system's `+0x550`);
- **`IGameObject` slot 17**, which the behaviour scripts' function 52 answers
  ([15-behaviour.md](15-behaviour.md#65534-is-a-destroyed-objects-owner--read-and-measured)).

**It has two reserved values.** The control system's constructor writes
**`0xffff`** (`Control.dll:0x100070c7`) — no owner yet — and a death writes
**`0xfffe`**, destroyed, in two places: the node update at `0x10011098` and a
second, inlined copy of the same death sequence at `0x10003354` (in
`0x10002800`), both of which
go on to read `+0x104` bit `0x10000000`, agent kind 3 and the controller's
`+0x4b8` ([26-damage.md](26-damage.md#hit-points--read-and-measured)).

**`0xfffe` is one-way.** The interface's own setter, `ILifeSystem` slot 10
(`Control.dll:0x1000f1f0`), refuses to write anything when the word already
reads `0xfffe`, and refuses to write `0xfffe` itself. So nothing — not a
capture, not a script — can hand a wreck to a clan or fake a death through the
interface; the two writers above are the whole of it.

### The 37 compares in `iron3d.dll` — *read*

The 37 are one idiom, not 37 decisions: **skip an object that is dead**. Each
of `iron3d.dll`'s unit and building records keeps the object's `ILifeSystem` at
`+0x48` and a cached copy of the word at `+0x24`, and the interface asks before
it uses a record for anything.

| how the word is fetched | sites |
|---|---:|
| the record's `+0x48`, `ILifeSystem` slot 11 (`call [vt+0x2c]`) | 29 |
| the same slot on the answer to a query with id `0x16`, the one `Control.dll` gives its `ILifeSystem` (`0x1003620f`) | 1 |
| an object's `IGameObject` slot 17 (`call [vt+0x44]`): plainly (`0x100342d1`), after asking for interface `0x10` (`0x100603c6`), and masked to 16 bits (`0x10041580`) | 3 |
| the record's own cached copy at `+0x24` — two compared in place (`cmp dword ptr [esi+0x24], 0xfffe`), one loaded first (`0x1007545d`) | 3 |
| a target-list contact's owner word, the second dword of its 8-byte entry (`0x10090ba0`), masked to 16 bits | 1 |

The 37 addresses are listed in `openparkan/verify.py`'s `OWNER_DEAD_SITES`, and
`openparkan verify` checks that each one really holds such a compare — 27
`cmp eax`, 8 `cmp reg`, 2 `cmp [esi+0x24]`.

Grouped by what each one guards — every function named here is read elsewhere
in these docs:

- **Lists and pickers** (13): the nearest building within 80 and within 40
  (`0x100728e0`, `0x10072b70`), the same by clan (`0x100729f0`), the clan's
  first unit of a `Type` mask (`0x10072be0`, 25 callers) and the count of them
  (`0x10072cb0`), the object pick's ray (`0x1003621b`), the selection
  collector (`0x10076eee`), the walk over unit records (`0x1007d724`), the
  walker over registered objects by id and mask (`0x1007df18`, the one this
  file already recorded), the clan's buildings (`0x1007df9c`), the buildings
  of a given clan (`0x1007de68`), the order menu's target (`0x1008813b`) and
  the world's per-object callback (`0x100603cb`).
- **The HUD** (6): the cockpit radar's marks (`0x10040295`, which skips
  `0xffff` in the same breath), the target panel (`0x10041586`), the map's
  building and unit marks (`0x10034815`, `0x100776b7`), the building's colour
  rule (`0x10034943`) and the unit record's takt (`0x100756a8`).
- **The target list** (9): what it lists (`0x10091cdb`, `0x10091d36`), its
  takt (`0x10090c50`), the nearest hostile (`0x10090e6c`, `0x10090eee`,
  `0x10090ff1`) and the nearest friend (`0x100910a4`, `0x100910ee`,
  `0x100911b6`). Five of these are followed within a dozen instructions by `imul …, 0x68`,
  the clan record's stride — which is what the value **means**: `0xfffe` is not
  a clan index, and the compare is the guard before the table lookup.
- **One more** (1): `0x10074ec9`, inside `0x10074d30` — a record method with no
  direct caller (a table entry at `0x100e64dc`) that pushes the record's clan
  onto its object through `ILifeSystem` slot 10 and rebuilds the record's name.
  The compare cuts the rest of that short for a dead record. It is slot 3 of
  the unit record's vtable (`0x100e64d0`), the bind: it takes the object's
  interfaces (`0x1007e3c0`), and beside the owner word it writes the same clan
  index as the object's material track (slot 16, `0x10074da0`,
  [07-objects.md](07-objects.md#who-picks-an-object-meshs-material-track--read)).
  The building record's slot 3 is `0x10032d30` (vtable `0x100e5c4c`). Which
  call reaches slot 3 was not traced.
- **The view and the player's own unit** (6): the building-entry test
  (`0x10033e4d`, [below](#what-0x10033e40-refuses-on-a-tower--read-and-measured)),
  the Upgrade row's building (`0x100342d4`), the outer camera each frame
  (`0x10038739` — a removed object turns it off,
  [30-turrets.md](30-turrets.md#the-outer-camera--read-and-measured)), the
  mode stack's lost-building byte (`0x100629c4`,
  [39-boarding.md](39-boarding.md)), where the hero goes when it leaves a bot
  (`0x10063375`) and the unit record's removal (`0x1007545d`).
- **The two component tests** (2): whether the hero can board a bot
  (`0x10076d41`, [above](#a-neutral-unit-is-taken-by-the-hero--read-and-measured))
  and whether a builder's beam is intact (`0x10076db1`,
  [31-packages.md](31-packages.md)). All three are the same predicate — 97
  bytes each against `0x10033e40`'s 93, the four being its null-`this` guard —
  differing only in the component class they ask for.

**The rest of the install** compares against it 40 more times: 17 in
`Behavior.dll` (the killed flag, the docks, the fire control), 12 in `ai.dll`
(the mind list's `+0x14`, and function 52's answer at `0x1000698d`), 6 in
`Control.dll`, 3 in `ArealMap.dll`, and one each in `Terrain.dll`
(`0x1005752f`) and `World3D.dll` (`0x10009c10`).

**No shipped object ever starts with it** (*measured*, the control). Over the
**864** placed objects of the 29 shipped missions — 463 of them owned — no
`ClanID`, no clan-index word and no object property reads `0xfffe` or `0xffff`;
the `ClanID`s are 0 on 124, 1 on 220, 2 on 69, 3 on 37, 4 on 11 and 5 on 2, and
every one indexes a real clan. `0xfffe` is a runtime value only, and a mission
cannot author it.

### What `0x10033e40` refuses on a tower — *read*, and *measured*

`0x10033e40` is 93 bytes and answers **true to refuse**. On a building record
it refuses when any of four things holds:

1. the object's owner word reads `0xfffe` — a dead shell;
2. the record has no `IControl` (`+0x60`);
3. that control system has **no class-1 item** — slot 9 with index 0 and class
   1 returns −1;
4. that item's value `0x52`, its node's life over its maximum
   ([39-boarding.md](39-boarding.md#the-turrets-life-is-its-bodys-node-1--read-and-measured)),
   is **0 or below** (against the 0.0 at `0x100e50a8`).

It is one of three copies of the same code: `0x10076d30` asks the same of class
1 on a bot the hero would board, and `0x10076da0` of class 30, a builder's beam
([31-packages.md](31-packages.md)). `0x10033e40` is the copy without the
null-`this` guard, called where the record is known.

**So a tower refuses when its turret is shot off**, and *not* otherwise
(*measured*):

- **0 of the 30 building controllers in `fortif.rlb` carries a class-1 item**,
  so the item the test looks for is always a fitted part from the `.dat`
  assembly.
- **24 of the 68 building assemblies carry one**: the 15 bunkers
  (`0x80010000`, `0x80020000`, `0x80040000`) and the **9 towers** — 6 medium
  (`0x80100000`) and 3 large (`0x80200000`). The other 44 carry none.
- On all 24 that item is a **turret**, and the tower's other class-1 `.dat`
  component, its deflector, brings a class-**21** item, not a class-1 — so
  there is no ambiguity about which one is first. The medium towers' turret is
  `e_tow_mt_01` (`o_bnt_lt_01.ctl`), the large towers' `e_tow_bt_01`
  (`o_bnt_mt_01.ctl`); both sit on node 1 of their own mesh, with **3,500** and
  **6,000** hit points in `o_bnt_la_01.ndp` and `o_bnt_ma_01.ndp`.
- So **all 9 shipped towers can be entered** while they stand, and the refusal
  is a condition of the battle, not of the files.
- **It does not last** (*derived*). A tower's own repair system switches on
  below 90% of its life, and a building's repair restores destroyed nodes in
  index order. Its turret, the first to lack, has life again within the first
  second ([26-damage.md](26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured)).
  So the refusal holds only while the tower cannot repair: its batteries under
  30%, or its repair system's own node destroyed. The bunkers' turrets
  (`e_bnt_lt_01` 3,500, `e_bnt_mt_01` 6,000, `e_bnt_bt_01` 9,000) carry life
  too, which is what lights the commander panel's *Manual* button
  ([41-commander.md](41-commander.md)).

### What the modes show — *read*

The switch `0x10062bc0` makes is the **mode stack's**, whose eight modes and
whose 8 × 8 table of transition handlers at `0x10104b18` is
[39-boarding.md](39-boarding.md#the-game-view-keeps-a-stack-of-modes--read)'s.
**40 of the 64 cells are filled**; a blank cell is a transition that cannot
happen — there is no way into a building's screen from mode 1, driving a bot,
and no way from mode 5 to mode 6. Modes 0, 1, 2, 3, 4 and 7 are read
there and in [40-command-mode.md](40-command-mode.md). The two this file sends
a building's captor to:

- **Mode 5, a building's own screen** (`0x10064430` from mode 0; also from 2
  and 7). It turns the outer camera off, clears the unit selection (`0x1007d270`),
  **hands the hero back** (`0x10074ff0` with 0) so the player stops driving,
  makes the building the interface's current building (`0x100a5680`) and the
  hero its current unit (`0x100a5660`), and sets the **level's view-state word
  to 1**, the cockpit (`0x100a4f90`) — so the screen is drawn over the ordinary
  view. Which screen is then the panel's page, set by the caller: 5 for the
  plant, the factory screen ([36-factory.md](36-factory.md)), 4 for the
  institute, the research page ([41-commander.md](41-commander.md)).
- **Mode 6, a tower's manual control** (`0x10063fd0` from mode 0; also from 2,
  3, 4 and 7). The same opening, then it **clears the driven unit**
  (`0x100a5660` with 0), makes the building current, and sets the level's
  view-state word to **6** — of the module's 39 calls of `0x100a4f90` only these
  four pass 6 (`0x10064047`, `0x10064142`, `0x1006426d`, `0x1006439f`), one in
  each handler into mode 6; the rest pass 1, 2, 3 or 4. View state 6 has no case in the level's per-frame camera
  update (`0x100a55c0`, a range table over states 2–5 at `0x100a5650`), and in
  it the left mouse button does nothing
  ([42-selection.md](42-selection.md#the-mouses-way-in--read)). What makes it *manual*
  is the next call: the building's object is sent `IGameObject` slot 13 with
  (6, 7, 1) — **byte for byte the message the takeover sends a bot it hands the
  player** (`0x100750bf`–`0x100750c6`,
  [39-boarding.md](39-boarding.md#the-other-writers-of-0xa2--read)). So
  entering a tower drives its guns exactly as boarding drives a bot's.

*Not read*: the record's `+0x54` object, whose slot 9 both handlers call with a
mask and 3 — 1 in mode 5, `0x20` in mode 6, and `0x40` in the takeover
(`0x100750b4`).

**From telepresence the same three open** — *read* 2026-12-15. The opening switches
from whichever mode is at the front: `0x10062bc0` calls the cell *front × 8 + new* of
the table at `0x10104b18` (`0x10062c47`–`0x10062c5e`), after `0x10062a40` has looked
the stack over for the mode already there — mode 4 by its building, 2 and 3 by their
unit — and rolled back to it instead. Row 2, telepresence, holds all three cells the
Type switch asks for, and the way back from each:

| cell | what it does |
|---|---|
| 2 → 5, `0x10064520` | the outer camera off; the unit driven **let go** to its AI (`0x10074ff0` with 0, `0x10064541`) and its `+0x54` object's slot 9 given (1, 3); the building made current (`0x100a5680`) and view state 1. Neither the selection nor the view's unit (`+0xaec`) is touched, so the screen goes over the driven unit's own view, and the building the opening selected stays selected |
| 5 → 2, `0x10064570` | the unit **selected alone** (`0x1007d0a0`), **taken again** (`0x10074ff0` with 1) at the level its record holds, made the view's unit, no building current, view state 1, the keyboard cleared |
| 2 → 6, `0x10064310` | 0 → 6 with the driven unit in the hero's place: the outer camera off, the units let go of (`0x1007d270`, the unit list alone), the keyboard cleared, the unit let go (`0x10064349`), the tower's guns the player's (slot 9, `0x20`, 3, and message (6, 7, 1)), the tower current, no unit, view state 6 |
| 6 → 2, `0x100643b0` | the unit taken again (`0x100643c9`), the guns back to the tower (slot 9, `0x20`, 1, and (6, 7, 0)), the unit the view's, view state 1 |
| 2 → 4, `0x10063f30` | the cell Esc takes out of telepresence ([40-command-mode.md](40-command-mode.md#telepresence-mode-2--read)); handed another bunker it lets the unit go, lets the units go, makes that bunker current and **holds the command camera round it without moving it** (`0x10037da0`), view state 2 |
| 4 → 2, `0x10063e90` | telepresence's own way in: the unit selected alone and taken again |

So **a unit the player drives from a command view opens a plant's or a research
centre's screen, a tower's guns or a bunker's view at its pod, as the hero does, and
Esc gives the unit back** at its level. The bunker whose view the telepresence was
taken from is on the stack already, and its pod rolls back to it: the telepresence
ends. A generator, mine, storage or Outpost goes to `0x10062732`, which is not the
table's, and selects the unit the same from any mode. Two more cells close the
question:
- **Mode 1, a bot boarded on foot, has none of the three**: row 1 holds 0, 3 and 7
  alone, and `0x10062bc0` calls the cell it finds without a test, so the game does not
  expect a boarded bot in a pod (*derived*, as
  [40-command-mode.md](40-command-mode.md#telepresence-mode-2--read) has it for 1 → 4).
- **The game menu's cell into 6** (`0x10064770`) is its way back to the guns it was
  opened over, not a way in: it switches the tower's `+0x50` controller back on
  (slot 10) and hides the menu, where 6 → 7 (`0x10064680`) switched it off and showed
  it. The opening does nothing with the menu at the front.

**The hero stays among the building's children** (*derived*). Only boarding takes
the hero's object out of the world (0 → 1, `0x100637ed`); from a command view, a
telepresence, a building's screen or its guns it stands where it stood, and the
building it stands on keeps it in its list (`Terrain.dll:0x10059f40`). So the pod the
hero opened stays open under it through all of them, and does not fire again when the
view comes back.

## Not established

- ~~**What a pod does with a shell** (queued 2026-12-18). Whether a burnt-out building's pod fires
  and its capture callback takes it (`iron3d.dll:0x10061050`, which compares the taker's clan
  with the record's) is not followed, nor what the record's cached `+0x24`, the taker's list and
  *"Building is captured"* then make of it; the owner word keeps its `0xfffe` whatever happens, the
  setter refusing (`Control.dll:0x1000f1f0`), so a teleport stays shut
  ([Teleport in](#teleport-in-0x8000--read)). The engine hands the shell's clan to
  its taker (`play.rs`, `pod_fired`), which the teleport's walk does not ask.~~ — **read**
  2026-12-18: it fires. Nothing on its way asks the building's life, and the pod's node carries
  0 hit points on all 21, which no hit lowers; its floor stands on all 21. The callback compares
  the taker with the record's `+0x24`, which nothing writes `0xfffe` into, so the shell's old
  clan only opens it and another takes the record: filed with the taker until its next takt,
  told *"Building is captured"*, signed with the taker's emblem, while the word stays `0xfffe`.
  openparkan handed the shell the taker's clan and now keeps the record's apart
  ([What a pod does with a shell](#what-a-pod-does-with-a-shell--read-and-measured)). —
  **Corrected** 2026-12-20: it never fires. The pod's node of 0 hit points copies the fraction
  of a hull the shell has lost (statuses 4 and 8, `Control.dll:0x1001130e`–`0x10011344`, on
  all 221 such nodes and no other), so its item, switched on, never steps (`0x10020900`,
  `0x10021820`); what the callback would make of a shell is read and never reached. openparkan's
  shell pod stays shut now
  ([What a pod does with a shell](#what-a-pod-does-with-a-shell--read-and-measured)).
- ~~What the game view's states 1, 3 and 6 show (`iron3d.dll:0x10062bc0`), and
  what `0x10033e40` refuses on a tower.~~ Answered: the eight modes and their 8 × 8
  handler table are [39-boarding.md](39-boarding.md#the-game-view-keeps-a-stack-of-modes--read)'s,
  40 of the 64 cells filled; mode 5 draws the building's page over the cockpit
  view with the hero handed back, and mode 6 puts the level's view state into a
  state of its own and sends the tower the same "you are driven" message a
  boarded bot gets. `0x10033e40` refuses a dead building, or one whose first
  class-1 item is missing or has no node life — which on the shipped files
  means only a tower whose turret has been shot off, since all 9 towers carry
  one with 3,500 or 6,000 hit points
  ([What `0x10033e40` refuses](#what-0x10033e40-refuses-on-a-tower--read-and-measured),
  [What the modes show](#what-the-modes-show--read)). Still open: the record's
  `+0x54` object, whose slot 9 both handlers call with a mask and 3.
  ~~What `0x1007d0a0` and `0x100a5660` open for a
  generator, mine, storage or Outpost~~ — **read**: no screen; they are handed the unit
  that took it, and the building is selected before them, as every building is
  (*corrected* 2026-12-13, [Capture](#capture--read)).
- ~~**What a pod opens for a unit the player drives.** The opening acts for any record of
  the player's with `+0xa2` set, not the hero's alone (`iron3d.dll:0x1006268b`), and the mode
  table has handlers from telepresence, mode 2, to a bunker's view, a building's screen and a
  tower's guns (`0x10063f30`, `0x10064520`, `0x10064310`). So a small unit driven into the
  player's own plant's pod opens the plant's screen (*derived*); openparkan selects the
  building, as the game does first ([Capture](#capture--read)), and opens nothing over the unit.~~
  — **read**: from telepresence at level 0 or 1 the plant's or research centre's screen
  (2 → 5), the tower's guns (2 → 6) and another bunker's view (2 → 4) open, each letting the
  unit go, and Esc takes it back at its level (5 → 2 `0x10064570`, 6 → 2 `0x100643b0`, 4 → 2
  `0x10063e90`); the bunker it was driven from is rolled back to; at level 2 nothing opens; a
  bot boarded on foot has no cell into any of them
  ([What the modes show](#what-the-modes-show--read)). openparkan does the same.
- The hero's target field (record `+0x38`, `+4`) and what sets it.
- ~~A captured **building's** emblem has not been seen in a recording. That it
  becomes the taker's is *read*
  ([Capture](#capture--read)), and a captured unit's is *seen*
  ([A neutral unit is taken by the hero](#a-neutral-unit-is-taken-by-the-hero--read-and-measured)).~~
  — **seen**: the Large Factory of training mission 4 wears cell 6 before the
  player takes it and the arrow after, with no load between
  ([07-objects.md](07-objects.md#who-picks-an-object-meshs-material-track--read)).
- ~~What gives another clan's building its sign in a network game, where the
  game frame steps only the player's own clan's building records
  (`iron3d.dll:0x1007db57`).~~ — **read**: nothing does. The step is the only
  caller of the sign's setter a building has, so on each machine a building
  that is not the player's keeps the constructor's 0, or the sign of the last
  frame the player held it; units are signed on every machine
  ([07-objects.md](07-objects.md#in-a-network-game-and-after-a-load--read-and-seen)).
- ~~The other four writers of a unit record's `+0xa2` (`0x1005e7e8`,
  `0x10074dbf`, `0x1007e2ad`, `0x100a2a73`).~~ The briefing's end, the
  record's binding and constructor, and the briefing's start
  ([39-boarding.md](39-boarding.md#the-other-writers-of-0xa2--read)).
- **The main teleport**
  ([above](#the-main-teleport--read-measured-and-seen)):
  - ~~What a class-25 part does with the state `0x20` the power byte sets~~ —
    **read**, in [13-control.md](13-control.md#a-buildings-load-group--read-and-measured);
    ~~and a class-29 part with the 1 the first tick sets~~ — **read**, in
    [28-chassis.md](28-chassis.md#what-stops-a-towers-mast-at-the-top--read-and-seen).
  - ~~What the building's interface `0xb`, slot 16, asks about a place's node.~~
    **Read**: the node's stage held below its count, so a place on a damaged node of
    more than one stage is out of use
    ([Who stands in a place](#who-stands-in-a-place--read)).
  - ~~What `World3D.dll`'s queue list 3 holds beyond the generators the walk
    looks for, and whether every generator on the map is always in it.~~ **Read**:
    every registered object of class 3, until it is deleted, so a dead generator stays
    and refuses the hero, and only the wreck's burn kills one
    ([Teleport in](#teleport-in-0x8000--read)). Whether a building's agent is registered
    beside it was not read, and changes nothing the walk counts.
  - ~~What property `0x208`, the behaviour's `+0xa64`, is named. The network
    mirror is a *guess*.~~ **Read**: `bMirror`, as `Capture`'s log has it; the mode message
    with 2 and the synchroniser's `SetState` set it, and it is 0 in single play
    ([Teleport in](#teleport-in-0x8000--read)).
  - ~~Whether anything sets or calls `MBehaviour`'s `pTeleFunc` (`+0xa50`).
    `Behavior.dll` only tests it; `iron3d.dll` was not searched.~~ **Read**: `iron3d.dll`
    sets it to 0 on every record, through `MBehaviour`'s slot 37, and nothing sets it to
    anything else or calls it ([Teleport out](#teleport-out-0x4000--read)).
  - ~~Whether a unit the player drives, and not the hero, can stand in the pod
    room and take the teleport.~~ **Read**, and **measured**: any tiny or small machine can
    and does, and no medium or large one gets in at the door
    ([Taking it](#taking-it--read-and-measured)).
  - ~~Why the recording's hero panel dims in the pod room (408–411 s).~~ **Narrowed**
    2026-12-13: not the clock. The figure's own lights give it nothing there, and elsewhere
    they are scaled by what fits the diffuse of the floor the hero stands on, which is black
    in the pod room; what does it is not read
    ([10-sky.md](10-sky.md#the-scene-colour-is-a-floor-under-every-lit-vertex--read-and-measured)).
