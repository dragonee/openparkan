# Evidence: the functions a script can call

What [functions.md](../functions.md) rests on, under the same headings. An address with no
module is `ai.dll`'s, unless the sentence is about another module it has named;
[references.toml](../references.toml) says for each.

## How a script calls a function

### The function table

Status: *read*, and *measured* against the scripts.

The SuperAI constructor writes **73 handler addresses** into the table, at
offsets `+0x0` to `+0x120` (`0x1000128a`..`0x100014fc`), all distinct. So
**function *n* is slot *n***: 73 slots for the ids 0 to 72 the scripts use.

That is checked against the data rather than asserted.
`analysis/scrtable.py` cuts each handler at the next function start and reads
which operands it fetches — the handlers are unoptimised, so an argument is
always the current node's operand pointer followed by `[pointer + 4k]` — and
compares the count with the scripts:

- on **55 of the 57** functions the scripts call, the handler reads **exactly**
  as many operands as the longest call passes. The other two: function 0's
  handler reads none of the one it is given, and function 14 reads an optional
  fourth that only a `TARGET_BY_PLACE` target uses, which no script passes;
- **38 of 38** functions whose calls write a destination have a handler that
  writes the result slot, and the 8 called handlers that never write it are
  never given one.

`openparkan.behaviour.ARGUMENTS` carries the per-handler counts and
`scrtable.py` checks them against the binary.

### How a handler runs

The handlers are methods of the **SuperAI** (vtable `0x100341b8`), the 0x8b0-byte
object `CreateSuperAI` builds per clan ([23-economy](../../23-economy/)). The
interpreter is embedded at its `+8` and points back at it (`0x100123a0`), so a
handler's `this` is the SuperAI and the fields below are the SuperAI's
(*read*):

| SuperAI | interpreter | |
|---|---|---|
| `+0x10` | `+0x8` | function-table length |
| `+0x14` | `+0xc` | the function table |
| `+0x18` | `+0x10` | the variables |
| `+0x2c` | `+0x24` | the formulas, 0x28-byte records |
| `+0x48` | `+0x40` | the running handler |
| `+0x4c` | `+0x44` | the running node |
| `+0x50` | `+0x48` | the result slot, cleared before each call |
| `+0x54` | `+0x4c` | the condition bytes, one per open block, 32 of them |
| `+0x74` | `+0x6c` | how many blocks are open |

A handler finds its arguments through the running handler and node, and
fetches each with the getter it wants — as `DWORD` (`0x10013570`), as float
(`0x10013190`), or not at all, when it writes the variable back (functions
18, 19, 25, 35–37, 40, 47, 64, 66, 67 and 71 write an operand). It leaves its
answer in the result slot, and the executor sets the destination through the
float setter when the destination is a float and the `DWORD` setter otherwise
(`0x100122e5`). A handler returning a float leaves its bits.

### Values, one type into another

Status: *read*.

What an engine running the scripts has to reproduce, value by value:

- **The getters.** As a float (`0x10013190`): an `int` signed, a `DWORD`
  unsigned (`fild qword` of the zero-extended word), a `BOOL` 1.0 or 0.0, a
  float as it is. As a `DWORD` (`0x10013570`): an `int` or `DWORD` as it is, a
  `BOOL` 0 or 1, a float truncated toward zero by `_ftol`.
- **The setters.** From a float (`0x10013650`, typed at `0x10012c00`): an
  `int` or `DWORD` takes it truncated by `_ftol`, a `BOOL` 1 unless it compares
  equal to 0.0. From a `DWORD` (`0x10013770`, typed at `0x10012fe0`): an `int`
  or `DWORD` takes the word, a `BOOL` 0 or 1, a float the word unsigned.
- **The result slot is four bytes, written two ways.** A call's destination
  that is a float takes the slot's bits *as a float*; any other type takes the
  slot through the `DWORD` setter (`0x100122ea`). A constant goes the other way
  round: a `DWORD` destination takes it through the `DWORD` setter, any other
  its bits through the float setter (`0x100121f7`).
- **A copy is whole.** `dest = variable` is the variable record's assignment
  (`0x10013a80`): the destination takes the source's type along with its
  value.
- **An `if` on floats is the x87's.** An unordered pair passes `<`, `==` and
  `<=` and fails `>`, `>=` and `!=` (`0x1001211a`–`0x1001218b`). A relation
  outside 0..5 fails.
- **A kind outside −1..6** runs as a statement with no condition test: the
  executor's bounds check jumps past the test (`0x10012032` to `0x100122b5`).
- **A switch** leaves the running node at `0xfffffe`. The step after it makes
  `0xffffff`, which ends the handler (`0x10011ffd`), and a handler that ends on
  `0xffffff` is run again from node 0 as whichever handler is now current
  (`0x10011f2f`). So a goto to node `0xffffff` would restart its own handler.
- **The condition bytes are not bounded.** An `if` writes the byte at the
  current depth without checking it against the 32 the SuperAI reserves; the
  shipped scripts nest five deep.
- **A formula evaluates in the x87's own arithmetic**, over a stack of 4-byte
  floats, and the thirteen operators are read one arm at a time
  ([The `.fml` operators](scripts.md#the-fml-operators)).

## What the functions do

Named from their code — each line is what the handler does, one call deep —
with the scripts' vocabulary where it settles a name the code leaves open
(`dFreeMindNumber = fn49()`). *p* is a problem index, *g* a group, *id* a
logical id, *clan* a clan number. "Out" marks an operand the handler writes.
Unused functions are the sixteen no shipped script calls.

### Problems

The clan's planner. A problem is a 0x64-byte record
(`0x10004e50`): its code (`PBM_*`), three parameters, a float **weight** at
`+0x14`, a state at `+0x18` (`ST_*`), its units and its groups.

| fn | uses | arguments | does |
|---:|---:|---|---|
| 2 | 176 | code, weight, *a*, *b*, *p1*, *p2*, *p3* | raise the problem the code's variable names; not again while one with the same code, *p1* and *p2* stands (`0x10004c50`). A raise that meets one at a weight **not below its own** gives it the new weight, the new *p3* and its life again; a lighter one does nothing ([The planner](planner.md#the-planner-when-a-_start-runs-and-when-a-_continue)) |
| 8 | 179 | state | set the running problem's state; **`ST_SOLVED` and `ST_UNSOLVED` retire it**, and the state is written into the freed record ([What ends a problem](planner.md#what-ends-a-problem)) |
| 12 | 91 | — | the running problem's weight |
| 62 | 7 | weight | set it |
| 29 | 163 | 0, 1 or 2 | the running problem's *p1*, *p2* or *p3*; `ERROR` if it has none |
| 27 | 147 | action, target kind, target | file an `ACTION_*` and its target on the running problem: a condition the clan's next takts test, and which retires the problem when it comes true |
| 6 | 54 | *id*, `UNIT_NORMAL`/`_CRITICAL` | attach a unit of the clan's own list to the running problem, and write its critical mark, which is the unit's own; an id not on the list attaches nothing (`0x1000a05d`) |
| 7 | 28 | — | let the running problem's units go, each with order 9 in an AI's clan |
| 45 | 14 | — | the running problem's units' summed strength |
| 50 | 14 | order | a unit of the running problem executing that order |
| 33 | — | *n* | run `Problems<n>` as the problem handler from now on |
| 4, 5, 20, 48 | — | *p*, … | 7, 8, 27 on problem *p*; a capture-capable unit |
| 42 | — | *n* | store *n* at the running problem's `+0x48`, how its actions combine — but only when *n* is 0, which is what the field already holds (`0x1000c14d`) |

**The weight is a priority** (*read*). Functions 13, 14 and 25 take a unit that
is busy on another problem only when that problem's weight is **below** the
running one's (`0x100089a5`), and the scripts raise a sub-problem at a hair
above their own — `fTemp = fn12()`, `fTemp = fTemp + 0.00001`, then
`fn2(PBM_ROBOT_NEEDED, fTemp, …)`. A unit reserved with function 51 (problem
slot `0xfffe`) is taken by nobody.

### Groups

Groups live inside a problem.

| fn | uses | arguments | does |
|---:|---:|---|---|
| 25 | 85 | `TAKE_*`, [strength in/out, target kind, target…] | open a group in the running problem and fill it: `TAKE_ALL_FREE` every free unit; `TAKE_ALL_BATTLE_UNITS` every battle unit that is free or on a problem of another code; `TAKE_BY_HITS` battle units nearest the target, free ones first and then those on lighter problems, until their summed strength reaches the amount — writing back what it gathered when that falls short. `ERROR`, and no group, if it gathers nothing |
| 28 | 85 | *g*, then as function 15 | give every unit of the group the order; 1 if all took it |
| 24 | 7 | *g* | release the group: each unit it lists leaves its problem, with no order, and the group stands on empty (`0x100055b0`) |
| 21, 22, 23, 26 | — | … | release, open and add to a group |

### Units

| fn | uses | arguments | does |
|---:|---:|---|---|
| 15 | 236 | *id*, order, insert, parameter, four floats, target kind, target… | build an order packet and give it to the unit: result 1 taken, 0 refused, **5 no such unit**. The answer is the unit's `AddOrder` (`Behavior.dll:0x10004a90`), called inside the handler, so the order has landed, and started if it starts at once, before the script's next node; 21 of the 236 calls keep it and all 21 test it ([34-progression](../../34-progression/evidence/missions.md#function-15-and-when-its-order-lands)). The unit is found by logical id through the clan areal map's slot 7, as for 52, so **any clan's** unit takes it; a place's two words become the packet's float x and y (`0x10008054`, [34-progression](../../34-progression/evidence/missions.md#what-the-scripts-ask)). The packet is [31-packages](../../31-packages/)'s. Before it reads an operand it tests who is asking: a SuperAI started as the local player's, with 1 and not 2, gives the order only if its clan is number 0 (`0x1000809c`; function 28 the same, `0x1000ba49`) |
| 14 | 53 | `UNIT_ANY_UNIT` type · `UNIT_ANY_CAPTURER` · `UNIT_ANY_NEAREST_CAPTURER` target kind, target | pick a unit: one of a type, a capturer, or the capturer that reaches the target soonest by distance over its live top speed (IControl 145, `0x100091b0`). A capturer here is a `ROBOT_BATTLEUNIT` by exact Type, of size class 1 or 2 (`0x10008cfb`, `0x10008db9`, `0x10009050`): a small builder may capture if ordered to, and no script's pick names one |
| 13 | 2 | `UNIT_FREE_UNIT`/`_FREE_CAPTURER`/`_ANY_UNIT`, type | pick a free unit of a type, a free capturer, or one free or on a lighter problem |
| 51 | 39 | *id*, `TRUE`/`FALSE` | reserve a unit from every problem, or free it: it writes the unit's problem word, `0xfffe` or −1, and nothing else (`0x1000e0d9`, `0x1000e0be`), so the problem the unit was on goes on counting it |
| 34 | 29 | type | how many entries of the running clan's own SuperAI list (`+0x8c`) have **exactly** that type and a logical id; a building is on the list (`0x10009c30`, [34-progression](../../34-progression/evidence/missions.md#when-a-building-counts)) |
| 31 | 48 | *clan*, class mask | how many of clan *clan*'s units have a type sharing a bit with the mask: the entries of that clan's SuperAI unit list (`0x10055398[clan] +0x8c`) whose logical id is set. The clan's takt writes −1 into the id of an entry whose object is gone or another clan's, so a destroyed or captured object counts until that clan's next takt ([34-progression](../../34-progression/evidence/objectives.md#what-takes-an-object-off-the-clans-own-takt)) |
| 38 | 13 | *clan*, `FREE_UNITS`/`ALL_UNITS` | the summed strength at full (`0x100065e0`) of what that clan's list holds: with `ALL_UNITS` every entry whose object answers, its buildings and hero among them; otherwise the battle units of exactly `0x1008000` whose problem word is −1 (`0x1000cd8a`–`0x1000cdb6`). All 13 calls name the running clan, 4 of them `ALL_UNITS` |
| 11 | 11 | type | 1 when the clan has as many of the type as its `dMax*` variable allows, or **has ever had** as many filed on its list as that type's own bar ([Function 11's two bars](#function-11s-two-bars)) |
| 49 | 9 | — | the clan's free minds |
| 39 | 1 | *id* | 1 when the id names an object |
| 52 | 47 | *id* | the object's **owner**, its slot 17: a clan's index, 65534 once destroyed; `ERROR` only when no object answers the id. The object is the system areal map's by logical id, asked through the clan areal map's slot 7 ([34-progression](../../34-progression/evidence/missions.md#what-the-scripts-ask)) |
| 61 | 7 | *id* | the object's type word, its slot 14; `ERROR` if none |
| 66 | 6 | *id*, float out | the type word, and 0.04 for a generator, 0.05 for a factory, 0 for other buildings |
| 72 | 1 | *id* | the object's property `0x201` |
| 58 | 1 | *n* | the clan's building number *n*, from 0 in its list's order, that can be upgraded; `ERROR` when there are not so many ([Function 58](#function-58-walks-the-buildings-to-upgrade)) |
| 54 | — | … | a unit's current order |

### Places and targets

The SuperAI keeps its clan number at `+0x7c`, its base's
centre at `+0x80`/`+0x84` and a radius at `+0x88`. *Enemy* below is an object of
another clan whose entry in the SuperAI's clan table (`+0x448`, 16 bytes a clan)
is 0; that the table holds the mission's alliance matrix, 0 towards enemies, is
a *guess*.

| fn | uses | arguments | does |
|---:|---:|---|---|
| 19 | 58 | x out, y out, clan out | write the base's centre and the clan's number into the three — it reads the base, it does not place it |
| 68 | 9 | range | a range above 0 becomes the one the base radius is taken within, and the radius is taken afresh from 0; the result is 1 ([The base radius](#the-base-radius)) |
| 63 | 3 | *id* | 1 when the object stands inside the base radius |
| 44 | 21 | *f*, *clan*, target kind, target… | the strength standing within *f* of a place or an object, of that clan or the enemy's for `ERROR` |
| 18 | 2 | x out, y out | the first point of a spiral about the base whose ground holds and which stands 250 from every building, every lode no mine claims and every site given in the last minute; (0, 0) for none, and the result 1 ([Function 18](#function-18-puts-a-building-site-on-a-spiral-about-the-base)) |
| 40 | 1 | x out, y out, strength out | the lode no mine claims that lies nearest the base, its x and y and the enemy's strength within 350 of it, answering `ERROR`; with none unclaimed, the mine of a hostile clan with the least held about it, answering **its id** and its strength; with none of those, `ERROR` and (0, 0) ([The place list](#the-place-list)) |
| 35 | 5 | *f*, strength out | an enemy building no `PBM_BUILDING_CAPTURE` is raised for, the least defended of its rank: a generator first, then a factory, a mine, a research centre, a storage, anything else last |
| 36 | 2 | *f*, strength out | the enemy **unit** with the least held against it |
| 71 | 9 | *f*, type, strength out | the enemy building whose type word is **exactly** that type with the least held against it; `ERROR` when the enemy holds none |
| 64 | 3 | *f*, strength out | the enemy building inside the base radius with the least about it |
| 47 | 8 | range, strength out | an enemy unit within the base radius and the range past it that no `PBM_BASE_DEFENCE` is raised for: the first hero, else the strongest, which must beat 0 ([The base radius](#the-base-radius)) |
| 37 | 3 | strength out | the clan's own building with the least **of the clan's own strength** within 250 of it (`0x1000cedf`) |
| 67 | 2 | strength out | the first factory on the clan's list, and the clan's own strength within 250 of it (`0x1000eec7`) |
| 10, 46, 55 | — | … | an areal-map entry of another clan; the base radius; a bounds test |

### Economy

| fn | uses | arguments | does |
|---:|---:|---|---|
| 3 | 3 | — | the clan's power available minus power demanded — the distributor's totals the HUD reads ([23-economy](../../23-economy/)) |
| 16 | 1 | type, resource | free space for the resource, summed over the clan's buildings of the type |
| 17 | 1 | type, resource | the resource held, summed; `RESOURCE_LEFT_ORE` asks property `0x105` |

### The mission

| fn | uses | arguments | does |
|---:|---:|---|---|
| 30 | 244 | kind, value | hand both to the message callback `iron3d.dll` gives `CreateSuperAI` (`iron3d.dll:0x10060ce0`), channel 0 |
| 57 | 14 | *a*, *b* | the same callback, channel 2: run `mission.cfg`'s `script`*a* as a console command ([Channel 2](#channel-2-runs-a-line-of-the-missions-script-block)). *b* is never read |
| 59 | 26 | delay | the clan's seconds clock plus the delay (`+0x854`, which the constructor sets from `timeGetTime` over 1000 and each clan takt steps 7 on: [34-progression](../../34-progression/evidence/objectives.md#when-the-mission-handler-runs)) |
| 60 | 20 | time | 1 once that time has passed — the clock strictly above it, compared unsigned — else `ERROR` |
| 70 | 1 | *n* | a random number below *n* |
| 32 | 62 | *route*, *id* | 1 when the unit with logical id *id* was last reported inside route *route*, the system areal map's tactical areal of that id (slot 33). 36 of 36 resolved calls pass a route id and a unit's logical id ([34-progression](../../34-progression/)) |
| 43 | 10 | — | load the files in `UNITS\UNITS\AI\` into the design store at `+0x40c`, which also keeps the place list function 40 reads, and mark the designs the clan's tree has researched ([What the store holds](designs.md#what-the-store-holds)) |
| 41 | 2 | *id* | mark them again, then order the building *id* to research the cheapest design the clan cannot build yet (order 16, `TARGET_BY_NAME`): 1 taken, 0 not — which ends `PBM_MAKE_RESEARCH_Start` as solved — `ERROR` for no such building ([The byte at `+0x104`](designs.md#the-byte-at-0x104-is-the-clans-research)) |
| 65, 56 | 1, 2 | — | 1 when the clan may build a medium or large design with 105,000 of guns, a winged missile's carrier (`dLargeResearched = fn65()`); the byte at `+0x431` |
| 69 | 7 | *n* | store *n* at `+0x41c`, the design store's own `+0x10`: **how far down its ranking the AI's next build may reach** ([Function 69](designs.md#function-69-sets-how-sloppy-the-ais-design-pick-is)). Negative is ignored; the result is 1 |
| 53 | — | *clan* | an entry of that clan's place list |
| 0, 1, 9 | 6, —, 8 | | stubs: 0 sets the result to 1, 1 reads a float and drops it, 9 does nothing |

The callback's channel 0 is the mission's message switch, and its six kinds are
`varset.var`'s own (`iron3d.dll:0x10061038`, *read*): `SYSTEM_MESSAGE` with
`MISSION_FAILED` plays `VOICE_MISSION_FAIL` and with `MISSION_COMPLETE`
`VOICE_MISSION_COMPLETE`, each recording the outcome;
`OBJECTIVE_COMPLETE` fetches resource 5040 from `services.dll`'s resource
manager and plays `VOICE_OBJ_COMPLETE`; `OBJECTIVE_FAILED` fetches 5041;
`OBJECTIVE_PROGRESS` updates the objective the value numbers; `MESSAGE_INFO`
hands its value to `iron3d.dll:0x10094e30`; `CLAN_HERO_KILLED` does nothing.

## How strongly a place is held

### A strength, and not a distance

**What the functions of [places and targets](#places-and-targets) measure is a
strength, not a distance** (*read*), and the float *f* is the radius it is
measured over. `0x10006130` walks the areal map,
keeps every **unit** standing within *f* of a point — the enemy's alone unless a
clan is named, in which case that clan's, and [no building](#what-a-place-is-held-by) —
and sums `(q + 0.8) × p × 1e-5` over each (`0x1000fc70`, over the two floats an areal-map entry caches at `+0x20` and
`+0x24`; the same formula gives one unit's strength at `0x100065e0`, over
`IControl` property `0x36` and interface `0x204`'s `+4`). What those floats are
is read in [What a strength is](planner.md#what-a-strength-is): **guns over hit
points**. So what these functions write into their "out" operand is **how
strongly a place is held against the clan asking** — which is what a script
hands `TAKE_BY_HITS` to size the group it sends:
`dTemp3 = fn44(fT, ERROR, TARGET_BY_LOGIC_ID, dX)`, then
`fn25(TAKE_BY_HITS, dTemp3, …)`.

### A strength reaches the script as a whole number

**A strength reaches the script as a whole number** (*read*, and *measured*).
The result slot is four bytes and a `DWORD` destination takes them as they
stand ([Values](#values-one-type-into-another)), so what matters is what
the handler leaves there — and every handler that measures a strength puts it
through `_ftol` first (`0x1001df70`, which sets the x87's rounding to truncate
at `0x1001df7f` and keeps the low word of a 64-bit store):

- **into the result slot**, functions 38, 44 and 45 (`0x1000ce4a`–`0x1000ce52`,
  `0x1000d744`–`0x1000d74c`, `0x1000d78c`–`0x1000d794`);
- **into the "out" operand**, through the `DWORD` setter (`0x10013770`),
  functions 25, 35, 36, 37, 40, 47, 64, 67 and 71 (35's at `0x1000cc5d` and
  `0x1000cc94`; the others' at the same pair of calls before their return).

The control is the handlers that do leave a float: function 12, the running
problem's weight, and function 3, the power, store the float's word into the
slot with no `_ftol` (`0x10009c29`, `0x10009bea`), and function 66 writes its
0.04 and 0.05 through the float setter (`0x10013650`, six calls from
`0x1000ed90`). So the bit pattern a `DWORD` would read never arises: *measured*,
all 21 calls of function 44, all 13 of 38 and all 5 of 35 assign to a `DWORD`,
and every one of them reads a strength truncated toward zero. It matters at the
bottom of the scale: `dT = fn38(ClanID, FREE_UNITS)`, `if dT > d0` — five
scripts' gate before a capture — is false for free units worth less than 1 in
all, which an unarmed small flyer alone is (0.065). A float "out" operand takes
the whole number too, the `DWORD` setter converting the word back: `c3m2e2`'s five
calls of function 71 write `fTemp3`, the corpus's only float "out" for a
strength, and it never holds a fraction (and is never read).

### What the pickers pick

Six of them **pick the least**: 35, 36, 37, 40, 64 and 71 gather their
candidates, score each, and keep the one whose score is strictly below the best
so far — the least defended, not the nearest. 44 and 67 score without picking.

**A picker with nothing to pick still writes.** Functions 35, 36, 37, 64 and
71 start from a best of 1e12 (the float `0x5368d4a5`, `0x1000c85f`,
`0x1000dbbf`, `0x1000cef6`, `0x1000e8ff`, `0x1000f146`), and with no candidate
they answer `ERROR` and write that best, truncated, all the same: 999,999,995,904
is 3,567,583,232 in its low word. Functions 47 and 67 start from 0 and write 0
(`0x1000da1a`, `0x1000eed7`).

### What a place is held by

Status: *read*, *measured* and *seen*.

**Units, and no building** (*read* 2026-12-24). The clan's areal map files what stands in an areal in two lists, by the top bit of the
Type (`ArealMap.dll:0x10006e40`), and slot 6 hands both out in one record
(`0x100012c0`): the buildings at `+4` (count) and `+8`, the units at `+0xc` and
`+0x10` (`0x10007226`–`0x1000724a`). `0x10006130` reads `+0xc` and `+0x10`
(`0x100061ab`, `0x100061ca`) and never the other pair. The control is the walks that
gather candidates, which go through the same slot: 35, 64, 71 and 18 read `+4` and
`+8` (`0x1000c96d`, `0x1000ea1c`, `0x1000f28d`, `0x1000a273`), 36, 47 and 10 `+0xc`
and `+0x10` (`0x1000dcea`, `0x1000d891`, `0x1000a9ef`). So what 35, 64 and 71 pick is
a **building**, what 36 and 47 pick a **unit**, and what any of them is scored by, the
units about it. A bunker's guns, its shield and its walls keep nobody off by a
script's figures, and a building with no unit within *f* is held by 0.

*Measured*, over the 103 buildings placed in 18 of the campaign's missions: by the
formula a bunker would count 5,820 or 7,213, a tower building 4,473 or
5,550 and a generator 19.7, against 7.6 to 11.3 for a tiny warbot. So counting them
would hide every building with a bunker or a tower building within *f* from a script that asks
who is weakly held; and the bars `c1m3e` sets, 16 and 25, are two and three tiny
warbots.

**What it decides on *Outflanking Maneuver*.** `c1m3e`'s `Problems0` asks function 37
for the clan's least guarded building each clan takt and raises
`PBM_BUILDING_PROTECT` for it under 25. At the first takt that is the Generator
(1194, 197), which no unit stands within 250 of: 0, so the `_Start` gathers for the
whole 25 and sends the four free warbots nearest, ids 10, 11, 12 and 17. It raises
`PBM_PLACE_PROTECT` too, for (1125, 1165), where under 16 stands within 500; id 16
does until its own order has taken it off to the factory. That want takes the two
free warbots left, TSW-6 and TSW-7. And once the Generator's guard is there, the least
guarded building is the **bunker** (570, 1237), whose one to three spiders are 8 to 24:
it is raised for, at the greater weight, and the two are called back to it, on a patrol
of radius 150.

**Seen**, "Let's Play - Parkan: Iron Strategy, Part 1", 9_rcJkRzgZQ. At 13:06 to
13:11, 1:52 into play, TSW-6 is at about (482, 1260) by the radar: 90 m from the
bunker and 164 m from where the mission places it, so neither standing at its post nor
gone to the Generator, 1,280 m off.

openparkan counts the units alone. The control is the same engine counting the buildings
too: the Generator then holds itself with 19 and the bunker itself with 7,213, the bunker is
never asked for, and both its spiders go to the Generator at 44 s. *Measured* at 1:52 over 30 walk seeds, medium, the hero on the
recording's way and shooting at what he shot at there: TSW-6 within 250 m of the bunker
in **0 of 30** with the buildings counted and **27 of 30** without, 115 m off in the middle run; with the hero
standing still, 0 and 28; and 30 of 30 at 2:53, where an older recording
(1X-DyyPw0_w) has it by the bunker still. The Generator is asked for at the first takt and held by 0 in
all 30, the southern place at 44 to 74 s and the bunker at 74 to 112 s. Which of the two
spiders stays turns on the hero: in the 8 runs where TSW-4 and TSW-5 both die, as they
do in the recording, one of the two takes their place at the Generator, TSW-7 in 6 and
TSW-6 in 2, and in the other 22 neither does. [The call for
help](../../31-packages/evidence/reactions.md#the-call-for-help) has no part in it: the
nearest unit hit in the recording by then, TSW-5 near (545, 650), is 497 m from
TSW-6's post, and with the call alone the count is still 0 of 30.

*Not established*: where on its patrol the recording has it. It is west of the bunker
there, and openparkan's in 1 run of 30, coming back from the southern place on the
other side.

### Functions 37 and 67 measure a building's guard

**Functions 37 and 67 pass no radius, because they carry their own** (*read*): each
hands `0x10006130` the float 250 and the clan's own number (`0x1000cf9d`–`0x1000cfb3`,
`0x1000ef7a`–`0x1000ef90`). That routine's clan word is a filter: at −1 it takes
any clan the table has hostile and never the asker's, and at a number that clan's
alone (`0x100061d8`–`0x1000620d`). So these two measure the **guard a building
has**, not who is against it, which is what their use wants: each of the five
raises `PBM_BUILDING_PROTECT` with the figure as its third parameter, 37's when it
falls under `dBuildingProtectHits`, and that `_Start` gathers only
`dBuildingProtectHits − p3`.

## What a clan builds, and where

### The base radius

Status: *read*.

The brain keeps a range at `+0x38c` (the SuperAI's `+0x408`) beside the radius at `+0xc`, and its
constructor sets the range to **700** (`0x1000583e`). One routine takes the radius
(`0x10006700`), and three things call it: **the head of every takt** (`0x10005914`, before the walk
that marks the lost entries), **a building's filing**, slot 4's event 2 (`0x100019fa`), and
**function 68** (`0x1000f063`). It walks the clan's list over the entries whose id has the top bit --
the buildings, and an entry already lost, whose id is −1 -- and keeps the largest distance across the
ground (`0x1000fc30`) from the centre that is **strictly below the range**; adds **100**
(`0x100067ca`); holds that to the range; and writes it only where it is **larger** than the radius
standing (`0x100067f2`–`0x10006808`). So the radius only grows. Function 68 zeroes it first and
writes the range, and does both only for a range above 0 (`0x1000f035`); its result is 1 whatever
it is given (`0x1000f02b`).

The routine asks each id's place into a static of its own (`0x10054f30`, (0, 0) in the file and
written by nothing else) and never tests the answer (`0x1000676e`), so an id no object answers --
a lost entry's −1 -- is measured where the last one asked stood, in this clan's walk or any earlier
one.

The radius is what functions 58, 63 and 64 measure against, and function 47's range is a **margin
past it**: the handler adds its `DWORD` to the radius as a float (`0x1000d90f`) and keeps a unit only
when the whole part of its distance is strictly below the sum (`0x1000d940`–`0x1000d95a`). The
scripts pass 0 to 80 -- `scream`, `c1m3e`, `c2m1e` and `c3m1e` 0, `c1m4e` and `c2m3e` 20, `c4m2e1` 50
and `c4m2e2` 80 -- so an enemy defends the ground its buildings stand on and a little beyond it, not
a ring of 20 to 80 about its centre. Function 47 reads the units of the clan areal map's snapshot
alone (the slot's `+0xc` and `+0x10`, `0x1000d891`), the first with the hero's exact Type,
`0x1020000`, answering at once; otherwise the strongest, by a pick that starts from 0 and takes a
candidate only when it is larger (`0x1000da78`), so a unit priced at 0 is never picked.

On C04 M02 the
read puts the hero on generator 14's pod, 479 from clan 2's centre, inside its defence, and
the clan sends a warbot at him before any capturer
([31-packages](../../31-packages/evidence/tasks.md#each-tick-slot-7-0x10030300)).

### Function 11's two bars

Status: *read*, and *measured*.

The handler (`0x1000c5e7`) counts the entries of the clan's list with exactly
that type and an id (`0x100060e0`), starts from a limit of `0xffffffff`
(`0x1000c62e`), and switches on the type. It answers 1 when the count reaches the
limit, compared unsigned (`0x1000c837`), or when a word the SuperAI keeps for that
type has reached a bar of its own:

| type | limit | word | bar |
|---|---|---|---:|
| `ROBOT_BUILDER` | `dMaxBuilder` (`+0x870`) | — | — |
| `ROBOT_TRANSPORT` | `dMaxTransport` (`+0x874`) | — | — |
| `BUILDING_MINE` | `dMaxMine` (`+0x884`) | `+0x3e0` | 1 |
| `BUILDING_STORAGE` | `dMaxStorage` (`+0x87c`) | `+0x3e4` | 1 |
| `BUILDING_PLANT` | `dMaxPlant` (`+0x878`) | `+0x3e8` | 1 |
| `BUILDING_HANGAR` | none | `+0x3ec` | 1 |
| `BUILDING_TOWER_MEDIUM` | `dMaxTower` (`+0x880`) | `+0x3f0` | 3 |
| `BUILDING_TOWER_LARGE` | `dMaxTower` (`+0x880`) | `+0x3f4` | 1 |
| `BUILDING_INSTITUTE` | none | `+0x3f8` | 1 |

Any other type answers 0 and skips the compare (`0x1000c825`): so does
`ROBOT_BATTLEUNIT`, which is why a clan's warbots are bounded by its minds alone.

**Nothing lowers the seven words.** They are the SuperAI's, as `ebx` is in slot 4's
event 2 (`0x10001880`), and so the brain's `+0x364`..`+0x37c`. A search of `.text`'s raw bytes for each of the
fourteen displacements, in both coordinates, finds three things that address them:
**the seven `inc`s** of event 2 (`0x10001964`–`0x100019a9`), **the seven reads** of
function 11 (`0x1000c733`–`0x1000c810`), and **the constructor's seven zeros**
(`0x10005814`–`0x10005838`). The other hits are stack slots and the plain 1000 of
`0x3e8`. No `lea` reaches them, and the save's AI state does not carry them: slot
19 and its reader do not address them, where the same bytes find `+0x854`, the
clock (`0x10002399`, `0x10002510`). The control is `+0x3d8` beside them, 65 sites
by the same search, and `+0x3dc`, 6. A load is what sets them again
([After a load the counts start again from what stands](#after-a-load-the-counts-start-again-from-what-stands)).

So each word counts **what was ever filed**, not what stands. A building lost
leaves the first count, its list entry's id going to −1 (`0x10003fc0`), and stays
in the second; one taken back is filed again and steps it again, event 2 skipping
only an id already on the list (`0x100018d8`). A clan that has once held a mine, a
storage, a factory, an Outpost, a research centre or a large tower does not ask
for another, whatever `dMax*` it sets and even if it no longer holds one, and it
stops at three medium towers.

*Measured*: of the 11 calls, 8 are `PBM_ROBOT_NEEDED_Start`'s, on robot types no
bar applies to, and 3 can meet a bar: `PBM_BUILDING_NEEDED_Start` in `c4m2e2` and
`scream`, and `scream`'s `Problems0` on `BUILDING_MINE`. Those two scripts run
four clans. C04 M02's clan 2 is placed with a research centre, a factory, a mine
and one medium tower; Single.01's clan 1 with a research centre, a factory, a
storage and a mine; Single.02's clans 1 and 2 with none of them. So Single.01's
enemy, its mine or factory lost, does not rebuild it, and Single.02's, once it has
built one, does not build a second. No script writes `dMaxMine`, `dMaxPlant`,
`dMaxStorage` or `dMaxTower`; the 4 writes of a `dMax*` are `dMaxBuilder`'s, three
to 0 and `scream`'s to 2.

### Function 18 puts a building site on a spiral about the base

Status: *read*.

The handler (`0x1000a148`) asks for no type: the site is the same whatever is to stand on it. It
gathers the points a site must keep off, walks a spiral out from the base's centre, and writes the
first point that holds into its two operands through the `DWORD` setter, (0, 0) when none does; the
result is 1 either way (`0x1000a96f`).

**What it keeps off** (`0x1000a1de`–`0x1000a408`), into a local list of up to 10,000:

1. **every building in the clan areal map's snapshot**: the map's areals (slot 3) and each one's
   pair at slot 6's `+4` and `+8` -- the buildings, as `Behavior.dll`'s own building collector reads
   the same pair (`0x10015290`) and its unit collector the next (`0x10015346`). The system areal map
   files an object in its areal's building list when its id has the top bit (`ArealMap.dll:
   0x1001fd5c`–`0x1001fd84`), whatever its clan, and the snapshot copies a destroyed one as a record
   of −1 at **(0, 0)** (`ArealMap.dll:0x10006fed`). Units are not asked;
2. **every lode no mine claims**, from the design store's place list ([below](#the-place-list));
3. **every site given in the last minute**: a static ring of 20 (`0x10055228`, 16 bytes each: x, y,
   the time, a flag). The handler's first act is to let go every site stamped more than 60,000 ms
   ago by `timeGetTime` (`0x1000fb60` with (0, 0), `0x1000fb8a`), and its last is to stamp the site
   it gives into the first free slot -- none when all 20 are taken, and none for (0, 0). One game's
   SuperAIs share it, and the first one built after a level is set up clears it (`0x1000f9a2`).

**The spiral** (`0x1000a40a`–`0x1000a8bf`). The centre's two floats are truncated to whole numbers.
The radius *r* runs 0, 150, 300, … while it is below 1500, and each ring is walked from angle 0 in
steps of |atan(150 ÷ *r*)| -- π/2 at the centre, where 150 ÷ 0 is infinite -- while the angle is
below twice 3.1415, the routine's own π (`0x1000a40a`). A point is the centre plus the truncated
*r* cos *a* and *r* sin *a*. The first that holds ends both loops.

**A point holds** when, in this order:

1. it lies strictly between 0 and the map's box size on both axes (`0x1000fb00`; the size is the
   world box's, taken as a SuperAI is built, `0x1000f9d0`);
2. its four corners, 75 off in x and y (the double at `0x10034570`), each lie in an areal of the
   map whose file record's first flag word is set -- the walkable ones, through the system areal
   map's covering areal (slot 7) and that areal's record (slot 6);
3. the mean of the four corners' heights lies within 20 of **the first corner's**: the routine
   writes the spread as four times the first corner against the mean (`0x1000a6ed`–`0x1000a793`),
   so the other three count only through the mean. A height is `IWorld` slot 8's answer along z
   from 1000 for the landscape's class, 0 where it meets nothing (`0x1000fa80`);
4. every point of the list stands at least **250** off: each difference truncated to a whole number,
   the root of their squares' sum truncated again (`0x1000a7f6`–`0x1000a888`).

*Run* on the engine, Single.01 at the medium level: the enemy's first takt sends its builder to
(1548, 2001), on the ring at 150 from its centre at (1697.3, 2001.8) and 250 from every building on
the map; its second takt sends it to (1359, 1705), 351 from that.

### The place list

Status: *read*.

The design store at `+0x40c` keeps a list of places at its `+0x18` (count) and `+0x1c` (24-byte
records), which functions 18, 40 and 53 each fill again as they start (`0x10010e40`). It is the
system areal map's **mineral lodes** (slots 25 and 26), the mission's trailer records, in their
order: a record holds the lode's x and y, the lode's `+8`, which is 0, whether it is found (the
lode's `+0xc`, [31-packages](../../31-packages/evidence/tasks.md#mineral-lodes)), and two words a
mine fills. A lode is **claimed** when the clan's snapshot of the lode's own areal holds a
building of the mine's exact Type, `0x80000004`, whose x lies within 150 of the lode's: the
routine compares x twice and y never (`0x10010f0c`–`0x10010f4c`). The claim takes the mine's owner
word and its id.

**Function 40** (`0x1000d030`) walks the list twice. The first pass keeps the unclaimed place
nearest the base's centre, the distance truncated, and if there is one it answers `ERROR` with that
place's x and y truncated into its first two operands, the enemy's strength within 350 of it in its
third, and the place stamped into function 18's ring (`0x1000d120`–`0x1000d269`). Its caller,
`PBM_MINE_NEEDED_Start`, reads that `ERROR` as *build a mine there*. Only when every lode is claimed
does the second pass run (`0x1000d26e`–`0x1000d352`), over the places whose mine's owner is another
clan that the clan table holds hostile (`0x1000d2a0`–`0x1000d2db`). It asks each such mine for its own
place (`0x100062d0`, passing over a mine no object answers), measures the enemy's strength within 350
of it -- as a float this time, not truncated -- and keeps the least, strictly below a best that starts
at 1e12, the float `0x5368d4a5`. **It answers that mine's logical id**, writes its strength, truncated,
into the third operand, and leaves x and y as they were (`0x1000d35d`–`0x1000d3a0`). With no such
mine either, it writes 0 into x and y, leaves the strength, and answers `ERROR`
(`0x1000d3a7`–`0x1000d419`). So it scores what the first pass scores, a strength, but picks by it:
the least defended of the enemy's mines, not the nearest.

The handler's three ways out are the script's own (*read*, `uv run openparkan behaviour scream
PBM_MINE_NEEDED_Start`): `ERROR` with x at 0 returns with nothing done; `ERROR` with a place goes to
`BUILD_MINE`, which sends a builder to put a mine up there, or asks for one; and an id raises
`PBM_BUILDING_CAPTURE` on that mine, 0.001 above the running problem's weight, with the strength as
its third parameter, and files `ACTION_CAPTURE_BUILDING` on it. A clan with no free lode left goes
for the enemy's least defended mine.

*Measured*: one script calls it, `scream`, there. Single.01's enemy is placed with a mine and so never
raises `PBM_MINE_NEEDED` ([Function 11's two bars](#function-11s-two-bars));
Single.02's two are placed with none and raise it on their first takt. Single.02's map has four
lodes, none claimed: clan 1's base at (2549.6, 975.9) has (2875.0, 485.7) nearest, 588 off, and
clan 2's at (559.4, 2791.7) has (301.0, 2869.6), 270 off.

*openparkan* answers both passes (`Answers::next_mine`), and on their first takt the two send
their builders to put a mine up on those two lodes (*run*,
`single_02s_enemies_send_their_builders_to_the_free_lode_nearest_their_base`). The control is an
engine that answers 0, which the handler takes for a mine's id: it raises a capture of object 0 at
0.551, above everything else the clan wants, which finds no capturer and asks for a warbot, and in
the first 18 s of play neither of Single.02's enemies gives any of its units an order (*run*).

### Function 58 walks the buildings to upgrade

Status: *read*, and *measured*.

The handler (`0x1000e4ff`) starts from `ERROR`, walks the clan's own list (`+0x8c`), passes over
an entry whose id has not the top bit, and answers the id of the *n*th that `0x100068b0` says yes
to. That routine, the brain's, asks in turn:

1. that the object answers, and stands no further from the base's centre than its radius
   (`0x1000690e`);
2. that its Type is none of eight (`0x10006923`–`0x10006975`): the generator, the Outpost, the main
   teleport, the bridge and the ruin, which an Upgrade row refuses the player too
   ([41-commander](../../41-commander/evidence.md#which-rows-it-offers)), and the three bunkers;
3. that its property `0x20c` is 0, no construction sphere running, and its owner word not `0xfffe`;
4. that its level, property `0x209`, is below its Type's scheme's count less one
   (`0x100069ab`–`0x100069be`);
5. that every part of the scheme's next `.dat` is researched in the clan's tree (`0x1000f7a0`, over
   the brain's `+0x3b0`).

The fifth reads the `.dat` into a tree of nodes (`0x100102c0`, `0x10010350`) and walks it
(`0x10010100`): a component whose flags word is 0 is left out with all that hangs on it, and the
others are looked up in the clan's tree by record name. It counts those not researched, once
each, with their prices, and the test wants none. A part the tree does not list is not counted,
so it does not hold the upgrade back. *Measured*: that never matters. Over the 20 upgrade steps of
`BuildDat.lst` and the 29 trees, 580 pairs, every part is listed; 48 steps are open and 532 are
not, and openparkan's own rule, every part listed, in the tree and researched, gives the same
answer on all 580.

*Measured*: one script calls it, `scream`, in `Problems0`, which counts *n* up from 0 in a loop that
only `ERROR` ends, and raises `PBM_UPGRADE_NEEDED` for each building it is told. `scream` plays
Single.01's enemy and Single.02's two; no campaign mission names it. The 23 nodes after the loop are the ones
that raise `PBM_BUILDING_PROTECT` for the first factory, want a medium tower while the clan has
fewer than three, and raise `PBM_BASE_DEFENCE`, so an answer that never ends the loop, a 0 for
every *n*, keeps them from running at all: the loop goes on until a run's million nodes are
spent. openparkan answers it as read
([`progress.rs`](../../../engine/crates/parkan-world/src/progress.rs)), and on Single.01 the loop ends
at its first question: none of the enemy's buildings has its next step researched in `scream.trf`'s
tree, so *n* = 0 answers `ERROR`. The 23 nodes after it run on the clan's first takt -- the first
factory wanted guarded, a medium tower wanted, and its builder sent to put one up on function 18's
site ([Function 18](#function-18-puts-a-building-site-on-a-spiral-about-the-base)). With every part
researched, the control, the same takt names the buildings and wants them upgraded (*run*,
`single_01s_enemy_gets_past_its_upgrade_loop_and_sends_a_builder_to_a_tower_site`).

Two things the test leans on are read with it. The radius it measures against is not 0 until a
script sets one: every takt takes it again ([The base radius](#the-base-radius)), so `scream`,
which never calls function 68, has one. And its first test's position is the object's own, asked
through the clan areal map's slot 7 (`0x100062d0`), so a destroyed building's shell, which is never
deleted, is measured where it stands -- and then refused on its owner word.

## After a load

### After a load the counts start again from what stands

Status: *read*.

A load builds every clan's SuperAI anew. The level's game message that makes the
clans' SuperAIs calls `CreateSuperAI` for each one whatever the start
(`iron3d.dll:0x1006024a` → `0x10039170`, `0x100391d2`), the fresh-start byte at the
parameter block's `+0x154` choosing only an argument after it, so each brain's
constructor zeroes the seven words again (`ai.dll:0x10005814`–`0x10005838`). The saved
world then comes back through game message 1, whose building case does nothing for an
object whose owner word is `0xfffe` (`iron3d.dll:0x100603cb`) and otherwise makes the
building's record and, the fresh-start exception not holding on a load, files it with
its owner's SuperAI as slot 4's event 2 (`0x100603e3`–`0x10060418`); the record's first
step files it again (`0x100333f6`), which the add-if-absent test turns away
(`ai.dll:0x100018d8`). A destroyed building's shell is saved -- the writer skips only a
unit whose owner word is `0xfffe` (`World3D.dll:0x10009be7`) -- but makes no record
and is filed with nobody.

So after a load each count is **the number of that type the clan holds standing**, and
the history goes: a clan that lost its mine, its factory or its research centre before
the save asks for another after the load, and one that had built three medium towers
and lost two may build two more. Nothing of the seven is in the save's AI state, which
slot 19 writes and its reader reads without addressing them ([Function 11's two bars](#function-11s-two-bars)).

*openparkan's saves are its own format* ([17-saves](../../17-saves/evidence.md#the-engines-own-saves)),
and its load does as the game's does: the counts start again from the buildings standing,
each clan's of each type (`Progress::file_standing_again`).

### What else a SuperAI built anew starts from

Status: *read*, and *measured*.

**The order of a load** (*read*). The save loader (`iron3d.dll:0x100a2bd0`) makes the clan
records (`0x100a2ef4`–`0x100a2f38`), hands the saved world to `World3D.dll`'s queue
(`0x100a2ff4`), and reads the clans' AI states last (`0x100a347a`, SuperAI slot 20). The world
comes back an object at a time through game message 1, and **the landscape is its first record**
in all 6 of the install's saves, every building and unit after it (*measured*), so the SuperAIs
are made, in the landscape's case of the message, before anything is filed with them. The same
case starts each at once through slot 5 when the start is a load (`0x1006025b`–`0x100602a1`):
mode 1 for the player's clan, 2 for the others. **So `Init` runs again**, the SuperAI's own latch
(`+0x8a8`, `ai.dll:0x10001afc`) being new, and on an empty list. A fresh start starts them after
the placement instead (`0x100a2750`–`0x100a2771`).

What `Init` does there comes to nothing the load does not bring back (*measured*, over the 58
scripts): the corpus's `Init` handlers call functions 0, 15, 19, 31, 43, 51, 59, 68 and 69 and no
other, none of them 30 or 57. Its orders find no unit, the world's units coming after the
landscape; its reservations find no entry; and what it writes into variables the AI state writes
over (below).

**The list** is the brain's `+0x10` (the SuperAI's `+0x8c`), which the brain's constructor makes
empty (`0x100057ff` → `0x10006d00`). Each saved building whose owner word is not `0xfffe` is filed
with its owner as event 2 (`iron3d.dll:0x100603cb`–`0x10060418`), and each saved unit as event 1
(`0x10060531`–`0x1006058d`) -- the same case that on a fresh single-player start leaves a unit's
filing to the placement. A destroyed unit is not in the save (`World3D.dll:0x10009be7`). So the
list is what the clan holds standing, in the order the world gives it back, and an entry lost
before the save, its id −1, is not on it. Every record is new: no unit is on a problem and none is
marked critical, until the AI state marks the reserved ones again.

**The base radius** (the brain's `+0xc`) is written by no constructor. The brain's point at `+4`
has one that returns at once (`0x10011510`), and the SuperAI's `0x8b0` bytes come from
`ai.dll`'s debug heap (`dbgheap.c`; `0x1001d6a0` → `0x1001e9b0`), which fills a new block with
`0xcd` (`0x1001ecf1`, the byte at `0x10051a6e`): −431,602,080 as a float. `Init`'s function 68
zeroes it -- all nine of the corpus's calls are in `Init` (*measured*) -- and each building filed
takes it again (`0x100019fa`), the take writing only a larger radius, and at least 100
([The base radius](#the-base-radius)). So after a load the radius is what the buildings
standing give, 100 past the farthest inside the range: one grown on a building lost before the
save, or on a lost entry measured where the last asked object stood, is not carried. Nothing reads
it before the first take, as no `Init` calls function 47, 58, 63 or 64.

**The range** starts at the constructor's 700 (`0x1000583e`), and `Init` sets it again from the
same constants as at the start: `fT = 380` before `c1m3e`'s function 68, 600 or, at the easy level,
440 in `c4m2e2`'s. So it is what it was. **So are function 69's spread and function 43's design
store**: their 7 and 10 calls are all in `Init` too (*measured*).

**The AI state** (slot 20, `0x10002400`) then brings back, in this order:
1. the problems of one code, 14, `PBM_BUILDING_INF_CAPTURE` -- the only ones its writer keeps
   (`0x1000214b`, `0x1000228f`) -- raised again with their weight, reload, drain and three
   parameters, their life the reload (`0x10002469`);
2. the script's variables, every `DWORD` and float, when their count is the script's
   (`0x10002493`);
3. the seconds clock (`0x10002510`; [17-saves](../../17-saves/));
4. the reservations: each saved id on the new list gets its problem word `0xfffe` again
   (`0x10002552`–`0x10002568`).

All 14 of the corpus's raises of `PBM_BUILDING_INF_CAPTURE` are in `Fort_Captured`, the handler a
building's capture runs (*measured*): it is the one want no takt's `Problems0` would raise again.
Every other problem and every group goes with the old SuperAI, no unit is on one, and the clan
wants them again at its next takt.

**And that takt is at once.** The deadline (`+0x860`, 64 bits) is written by no constructor either:
it holds the heap's fill, whose high half the takt reads as negative (`0x100017b0`–`0x100017ba`),
and each object filed takes another 1.4 s off it (`0x10001a9d`–`0x10001abc`). A fresh start's
first takt is at once for the same reason.

**A unit comes back as orderable as it went** (*read* 2026-12-20). Its behaviour is built anew by
`CreateBehaviour` (`Behavior.dll:0x10002f40` → `0x10003600`), whose constructor sets flags `0xff8`
in the word at `+0xa04` (`0x10003c95`, stored at `0x10003ca1`) -- the leave to be ordered, `0x800`,
among them ([24-motion](../../24-motion/evidence/speed.md#flag-0x800-is-the-units-leave-to-be-ordered)).
The save does not carry that word and does not need to. The behaviour's first takt gives the saved
orders back through `AddOrder` ([17-saves](../../17-saves/)) at `0x10004fb5`, before it calls the unit
takt (slot 56, its one call at `0x100050bf`) that would take the leave away from a drive under
0.5 m/s, so every order but a build, a construction sphere and an upgrade is taken again. The node
lives come back through the change of life (`Control.dll:0x10017b30` → `0x10010f30`), which asks for
the live limits to be worked out again, so the drive the unit takt then copies is the saved one. With
the script's variables, its clock and its reservations above, a load leaves a script's unit taking
what function 15 gives it exactly when it would have taken it unsaved: C03 M02's second raid is said
after a load between the raids in Part 6 ([34-progression](../../34-progression/evidence/missions.md#a-load-between-the-raids-leaves-unit-14-orderable)).

*openparkan* builds them anew too (`Progression::built_anew`): each list refiled with what stands, the planner
keeping only its `PBM_BUILDING_INF_CAPTURE` problems, raised afresh, and the reservations of units
on the new list, the radius taken afresh from the buildings, the takt due at once (*run*,
`a_load_builds_the_enemys_superai_anew_and_its_takt_runs_at_once`: Single.01's enemy, its wants
standing and its builder on one when saved, has none and no unit on any when loaded, and wants them
again on the first tick). The range, the spread and the store it carries, which is what `Init` gives
them again, and it does not run `Init`, whose effects the state undoes. The one thing it cannot
follow is the refiled list's order, the saved world's walk, parent before child, which its own
saves do not keep: the list keeps its order less what is gone (a stand-in), and function 58 counts
in that order.

## The debug console

### Channel 2 runs a line of the mission's `script` block

Status: *read*, and *measured*.

The callback is `cdecl` and takes three words: the channel, then two values.
Only two functions call it, and each pushes its channel as a constant —
function 30 pushes 0 (`ai.dll:0x1000c2ee`), function 57 pushes 2
(`0x1000e4f0`), both through the pointer at `0x100555e4` that `CreateSuperAI`
was given. A channel that is neither falls straight out
(`iron3d.dll:0x10060d15`–`0x10060d22`), and the whole callback is gated on a
byte of the game object, `+0xe5`, which is set when the game's mode word reads
3 (`0x1005c75a`): with that byte set no channel does anything.

**Channel 2** (`0x10060d28`) reads the **first** value only — the second word
is on the stack and never touched. It formats that value into the key
`script%d` (`0x1003c8dd`), looks the key up in the configuration object the
game keeps at `+0x48`, and hands the answer to `0x1003ca50`, which splits it on
`()` and dispatches the first token against a ten-entry table at
`0x10103bf0`. That table is **the game's debug console**, its names and its
help text intact: `truth`, `kill`, `bkill`, `cls`, `summon`, `?`, `create`,
`delete`, `bcreate`, `death` — `create` documents itself as `(<x>, <y>, <z>,
<clan number>, <datafile name>)`, `delete` as `(Logic ID)`, `death` as
`(x, y, r, delay)`.

The configuration object is the mission's own `mission.cfg`, and the whole
install says so:

- **6 of the 29 shipped `mission.cfg` files carry a non-empty `object script`
  block**, 20 lines between them: 18 `create`, one `bcreate`, one `death` —
  exactly three of the table's ten names, and nothing else.
- **The 14 calls of function 57 sit in 4 scripts, and every one names a line
  its own mission declares.** `c2m2p` and `c2m3p` pass 1–3 against Campaign 2
  Mission 02's and Mission 03's three lines, `c4m2p` passes 1–5 against
  Campaign 4 Mission 02's five, and `c5m1e` passes 1–3 against Campaign 5
  Mission 01's three. **0 of 14** name a line the mission has not got, and
  **0 of 4** of those scripts belong to a mission with no block at all.
- **Two blocks are dead.** Campaign 3 Mission 02's two lines and Multi 03's
  four are never asked for: no script of either mission calls function 57.
- Every one of the 14 calls passes the **same number twice** — `fn57(d1, d1)`,
  `fn57(d2, d2)` — which the channel's one-argument arm makes harmless.
- Control: the same corpus makes **244** calls on channel 0.

So a mission's `script` block is a list of console commands and a script fires
them by index: Campaign 4 Mission 02's `death(1246, 1051, 100, 0)` and
`bcreate(1246, 1051, 10, 0, teleport.dat, 0)` are how its Teleport objective
clears its ground and puts the Teleport there. What each of the three does is
[below](#what-the-consoles-create-bcreate-and-death-do).

### What the console's `create`, `bcreate` and `death` do

Status: *read*, and *measured*.

**The line.** The dispatcher (`0x1003ca50`) cuts the line at every `(` and
`)` with `strtok`, matches the first piece against the table's names with
`_stricmp` (`0x100be600`), so without regard to case, and hands the second
piece — the text between the brackets — to the command's handler: `create`
`0x1003d280`, `delete` `0x1003d590`, `bcreate` `0x1003d6a0`, `death`
`0x1003db10`. Each handler cuts its piece again at every comma, space and `)`
(`0x10103f00`), and **does nothing unless every field it reads is there**:
six for `create` and `bcreate`, four for `death`. Every field but the file
name goes through the C library's `atol` (`0x100c1a60` → `0x100b4730`): white
space, a sign, digits up to the first that is not one. **The numbers are whole
numbers.** The last field of each — `create`'s and `bcreate`'s sixth, `death`'s
`delay` — is converted and the result dropped: nothing reads it. The shipped
lines' `0` is a placeholder, and `death`'s delay has no unit because it has no
effect. The file is looked for under `units/auto/` (`0x10103ef4`, `%s%s`): all
13 files the 19 `create` and `bcreate` lines name are in the install's
`UNITS\AUTO`, of the 23 there (*measured*).

**`create(x, y, heading, clan, file, …)` makes a unit the way the mission loader
does.** It goes through `0x10077520`, which is the mission's own unit placer
(`0x10077480`, [23-economy](../../23-economy/)) with different inputs:
- **The clan** is the fourth field, taken as the index into the level's clan
  table, as a placed object's clan word is ([04-missions.md](../../04-missions.md)):
  it is handed to `CreateObjectFromScheme` and indexes the clan's SuperAI at
  `+0x774`.
- **The place** is (x, y) and, for its height, the level's probe for the highest
  landscape or building surface there (`0x100a14d0` with mask `0xa`, 0 where it
  finds none; [39-boarding](../../39-boarding/)) **plus 2** (`0x10077562`, the
  float at `0x100e5c0c`). The mission placer adds 1 (`0x100774a7`).
- **The third field is not a height.** The help text calls it `<z>`, but
  `0x10077520` takes its cosine and sine and builds a turn about z from it,
  alongside a second angle compiled as 0 (`0x100e5d70`), so the unit's own x
  axis points to (cos *z*, sin *z*): **the third field is the heading in
  radians**, the turn a placed object's `rotation` gives
  ([04-missions.md](../../04-missions.md)). All 18 shipped `create`s pass 10, so
  every unit they make faces 10 rad, 213°.
- **No host building, no given id**: the vertex pair is −1, −1, and the id −1,
  so `CreateObjectFromScheme`'s bit 2 is clear and the areal map gives the next
  robot id.
- **Create flag 8 unless the game is the auto-demo** (`+0xe5`, `0x1007765a`),
  as the loader's: **the unit takes one of its clan's free minds, and with none
  free it is not made** ([23-economy](../../23-economy/)). The handler does not
  test what it gets back; it goes on to ask the object for interface `0x10`
  (`0x1003d54e`).
- **It is filed on its clan's list at once**: the handler asks the new object
  for its id (interface `0x10` slot 12) and sends the clan's SuperAI slot 4
  event 1 with it (`0x1003d560`), the event a unit placed at the load is filed
  with ([34-progression](../../34-progression/)). So function 31 counts it, and
  function 25's `TAKE_ALL_FREE` takes it.

All of that happens **inside the call to function 57**, before the script's
next statement: the callback is called directly. Campaign 2 Mission 02's
`Mission` handler depends on it. It runs its three `create`s and, in the same
run, completes its bonus objective once neither `Enm` nor `Enm2` has a robot
(`c2m2p` nodes 40–53); the three are `Enm2`'s first.

**`bcreate(x, y, z, clan, file, …)` makes a building standing finished.** It
builds an unturned matrix whose translation is **(x, y, z) as the fields give
them** — no probe — and hands it to the mission loader's building maker
(`0x10033cb0`, [23-economy](../../23-economy/)) with the clan, id −1, the start
flag 0 and no filing of its own; the handler then files the building on its
clan's SuperAI as slot 4's event 2 (`0x1003dad8`). What follows from those
inputs:
- **No construction sphere.** `CreateObjectFromScheme` gives a building order 18
  only when create flag bit 1 is set (`ArealMap.dll:0x10015df3`, the same test
  `Behavior.dll`'s copy makes at `0x1001dfa3`). `0x10033cb0` sets bit 0 for the
  start flag and bit 2 for an id, never bit 1. The control is the builder's
  `CreateBuilding`, which passes 2 (`Behavior.dll:0x10029268`) and gets the
  sphere ([32-builder](../../32-builder/)).
- **It is placed in the landscape at once.** Sent no code, a building's
  controller plans from its constructor's record to its code-0 anchor, and on
  **all 30** `fortif.rlb` building controllers the first state on that way runs
  action 20, `CLandscape::PlaceBuilding`, at the moment it is made. None runs
  action 1, which hides the building (*measured*, through the engine's planner,
  which [32-builder](../../32-builder/evidence.md#what-the-buildings-controller-does-with-the-codes)
  measured against the same 30).
- **So its z does not matter.** With the start flag clear, the insertion sets the
  building down on the mean of its cut contour
  ([03-terrain](../../03-terrain/evidence/building-sites.md#a-building-is-set-down-on-the-mean-of-its-contour),
  [04-missions.md](../../04-missions.md#the-start-flag-keeps-a-building-at-its-file-height)).
  Campaign 4 Mission 02's line asks for z = 10 where the ground stands at 51.1,
  and the map's lowest vertex at 49.0 (*measured*). Set down, the Teleport's
  origin comes to 47.82: its base on the contour's mean, the origin 3.3 below the
  ground, as Tut_4's placed Main Teleport stands 3.7 below its own (*measured*,
  engine).

**`death(x, y, r, delay)` fells scenery.** Its sphere is centred on the probe's
surface at (x, y) — `0x100a14d0` again, with nothing added — and has radius r.
It asks the world's slot 3 (`Terrain.dll:0x10025f40`) for the objects in it with
mask **`0x400`**, and calls each one's interface `0x16` slot 7, the life system's
kill (`Control.dll:0x1000eb70`). That is the construction sphere's kill
([32-builder](../../32-builder/evidence.md#the-construction-sphere)) with
one class in its mask where the sphere's `0x414` has three. The mask is a class
set, bit *n* for class *n*: [42-selection](../../42-selection/) reads `0xa` as
classes 1 and 3 and `0x41a` as 1, 3, 4 and 10. **So `0x400` is class 10 alone,
the scenery**: trees and stones, taken when their own sphere meets the query's,
and never a unit, a building or the hero. The kill is made in the call; the
delay is not read. *Measured*, engine: Campaign 4 Mission 02's line fells the
stone standing 20 off the site, whose sphere's radius is 277, and a tree 140
off whose radius is 88, and no other of the mission's 17 pieces of scenery.

**Where the shipped lines lead** (*measured*: each clan's minds against the
robots it is placed with):

| mission | line | clan | minds, placed robots |
|---|---|---|---:|
| C02 Mission 02 | three `create`s: `22lwhl1`, `22lwhl2` (warriors), `22ltrk1` (an HQ) | 4, `Enm2` | 5, 0 |
| C02 Mission 03 | `create` `23mfly` (only above the lowest level) | 5, `Enm2` | 5, 0 |
| | `create` `23sfly1`, `23sfly2` | 1, `enemy` | 11, 8 |
| C04 Mission 02 | `death`, `bcreate` `teleport` | 0, `Plr` | — |
| | three `create` `42_mtp` (HQs) | 1, `Enm1` | 12, 7 |
| C05 Mission 01 | `create` `51W_trans`, two `51_trans` | 0, `Player` | 6, 1 |

Every `create` finds a mind free at the start. C02 Mission 03's `enemy` is the
one clan whose factories could take them first. The two dead blocks would too:
C03 Mission 02's `Enm2` (6, 4) and Multi 03's `Plr1` (8, 2). Campaign 5
Mission 01's transformers are the **player's**, made by the enemy's script
`c5m1e`.

## The difficulty level

### `fDifficulty` is the game level, 0, 0.5 or 1

Status: *read*.

`varset.var` declares `fDifficulty` 0.5 and marks it *"Be careful this var
changing from CPP code"*; what writes it, and with what, is read here.
`ai.dll:0x10005d00` is the only code in the module that names the variable
(`'fDifficulty'` at `0x1003d784`, one reference, `0x10005d17`). It takes an
**index**, stores it at the SuperAI's `+0x384`, builds a six-float array on its
own stack, looks the variable up in the table by name through the interpreter's
slot 4 and writes it with the float setter (`0x10013650`):

| index | the float it writes |
|---:|---|
| 0 | 0.0 |
| 1 | 0.5 |
| 2 | 1.0 |
| 3, 4, 5 | 0.0 |

Its one caller is the SuperAI's constructor (`0x10001270`), which passes
`CreateSuperAI`'s **seventh** argument (`0x10001265`, `[esp + 0x7fc]` under a
frame of `0x7e0`). The index is `iron3d.dll`'s game level — `Iron_3D.ini`'s
`[CS] GAME_LEVEL`, 0 easy, 1 medium, 2 hard ([22-settings.md](../../22-settings.md)),
the same word the level ratio is picked by ([26-damage](../../26-damage/)).
That last step is *read*: `CreateSuperAI` is
`ai.dll`'s ordinal 1, `iron3d.dll` calls it from one place (`0x100391d2`, in
`0x10039170`), and that routine's one caller walks the mission's clan records
and pushes **the `+0x150` of the object at the game's `+4`** as its second
argument on each of its ways in (`0x10060204`, `0x1006021e`, `0x10060233`,
`0x1006023e`, into `0x1006024a`), which `0x100391ad` hands on as the seventh.
That is the word `GAME_LEVEL` is stored in (`0x10028e93`) and the one the level
ratio reads, through the same two steps (`0x100760db`–`0x100760de`). Every clan
gets the same level.

**So every difficulty branch in the corpus is the game level.** `fDifficulty`
appears in 25 formula lines, 24 of them distinct the scripts carry
([What the corpus uses](scripts.md#what-the-corpus-uses)), and the three shapes
it takes on C02 M03 alone are the spread of the design draw
(`6 − 4·fDifficulty`, so 6 at easy and 2 at hard), the gate on the whole
`PBM_BASE_DEFENCE` block (`if fDifficulty > f0`, so **no base defence at all**
at easy) and `dPlaceProtectHits` (`100 − 40·fDifficulty`, and a flat 100 at
easy). Elsewhere it moves the Convoy's two raid timers by 300 and 400 seconds
([34-progression](../../34-progression/evidence/missions.md#the-convoys-two-raids)).
