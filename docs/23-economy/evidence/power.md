# Evidence: power

What [power.md](../power.md) rests on, under the same headings. Addresses with no module are
`Control.dll`'s, or those of the module named just before them.

## Efficiency is a building's size

Status: *read*, and *measured*.

**Which components count** — *read*. When a building's behaviour binds to its
controller, `Behavior.dll:0x100186b0` asks `IControl` for its components class
by class and files classes 26, 25, 29, 10 and 15 in five lists, with a sixth
filled through another interface. The list `KPD` totals is **class 26**
(`0x1001874c`).

**What a class-26 component reports** — *read*. `Control.dll:0x1002bb40`
answers property `0xe00` according to the component's class: class 26 returns
its value `0x300`; class 10 the mean of `0x300`–`0x302`; class 21 the mean of
`0x300`–`0x305`, six of them; class 5 its value `0x100`. Only class 26 reaches
`KPD`.

**What a value id is** — *read*. Every component's value getter
(`Control.dll:0x10021d00`, vtable slot 4) takes an id's **low byte as an index
into the sixteen floats** its `.ctl` record carries at `+0x2c`
([13-control](../../13-control/)), then multiplies by up to two run-time
factors:

| id bit | multiplies by |
|---|---|
| `0x100` | **the life left in the part**: its model node's hit points over their maximum, 1 intact and 0 destroyed |
| `0x200` | a level held at `+0x4c`, which starts at 1 and can be set only while the component's state at `+0x50` is non-zero and it is not destroyed |

So `0x300`–`0x305` are **the first six floats of the record, scaled by
condition and level**, and an intact building's `KPD` is its class-26
component's first float. The level is its share of the building's own power,
[below](#what-is-served-first).

**Condition is a node's life** — *read*, and *measured*. Each component names
a node of its model at record `+4`, and asks the control system about it
(`Control.dll:0x1000dc40`, id 1). The control system builds one node record per
entry of the object's `.ndp` damage table
([07-objects](../../07-objects/evidence/files.md#ndp-is-a-damage-table-one-record-per-node)): life
starts at the `.ndp` durability times the object's volume scale and the
difficulty's level ratio (`0x1000f940`, [26-damage](../../26-damage/)), damage
lowers it clamped at 0 (`0x10010f30`), and the node's fraction `life / max` is
what id 1 returns. On all 781 components that sit beside a same-named `.ndp`,
the node index falls inside its table; shuffle the pairing and 308 fall
outside. So **shooting the part that carries a building's efficiency lowers
`KPD` in proportion** — and 22 of the 31 efficiency parts can be shot down,
with durability 35,000 to 500,000; the other 9 carry the 1,000,000 that means
a node cannot be destroyed.

**The data** — *measured*. Class 26 occurs only in `fortif.rlb`, once per
building controller (five times on the small main teleport), always with
fifteen zeros after the first value. Its first value follows the model number
in the building's name:

| | small, -17 | medium, -30 | large, -47 | enhanced, -67 |
|---|---|---|---|---|
| research centre | 1 | 3 | 5 | 7 |
| factory | 1 | 3 | 5 | — |
| core mine | 1 | 3 | 5 | — |

and every other building — storage, generator, tower, bunker, Outpost, bridge,
ruin — is 1.

**What it multiplies** — *read*:

- **A mine digs `Mine_OrePerSecond × KPD × dt`** into its own store, up to its
  capacity (`Behavior.dll:0x1002d06c`, logged as `fMinedOre`): 50, 150 and 250
  ore a second by size. A building with no `Use_Power` digs at a `KPD` of 1, and
  one whose `KPD` is below 0.1 stops and logs `BAD KPD`.
- **It gives ore at `KPD × Transfer_Ore_OffBoard`**, the `0x1002` id of
  [ore.md](ore.md#how-ore-reaches-a-consumer).
- **Research and construction draw ore and power `KPD` times faster.**
- **A factory's ore cost is divided by `KPD`** when a build starts
  (`0x1002a2a7`, logged as `NewfOreCost`), so a large factory pays a fifth of
  what a small one does. Research's one `KPD` call multiplies; nothing there
  divides a cost.

## A power shortage lowers efficiency, once the batteries run down

Status: *read*, and *measured*.

A building does not run on the clan's power directly. It runs on its own
**batteries** — its class-19 components, `CICLS_POWERSTOR`, the `i_pws` parts —
and the distribution step ([ore.md](ore.md#the-sharing-formula-has-two-tiers))
is what refills them.

**The distribution step's "charge" is the batteries** (*read*). The building's
control system answers the step's two questions over its class-19 components:
the fill is `Σ capacity × charge / Σ capacity` (`Control.dll:0x1002b42b`) and
the capacity `Σ capacity` (`0x1002b4e9`), capacity being a battery's first
value. Topping a building up writes the new fill into every battery's charge
(`0x1002bae6`). A battery with a negative capacity makes the whole building
read full: that is a generator's and a bunker's (−1), which gives its output
every second and is never drained
([below](#a-battery-no-capacity-holds)).

That is how a short clan slows its work. The distribution step refills every
building's batteries by `Available / Total` of what they lack; a working
building drains its own; and once its charge sinks under a threshold
([below](#a-buildings-efficiency-is-served-first-and-alone)) its
`KPD` drops with it — and with `KPD` its ore and power collection, a mine's
digging, and so its progress. Until then a shortage costs nothing but charge.

## What is served first

### The power tick

Status: *read*, and *measured*.

**Every controller tick spends the batteries** (*read*,
`Control.dll:0x1002d340`, `dt` in seconds). Each component reports a flow
through its vtable slot 5. A battery gives `min(output × charge × condition ×
dt, capacity × charge × condition)`; the efficiency component takes `(power +
usage) × dt`, where *power* is a float in its record at `+0x20` and *usage* is
what `SetPowerUsage` gave it. Other classes price their draw their own way
([below](#bots-spend-power-through-the-same-code-priced-by-part)). What the
batteries give is then handed out **by channel, in a fixed order**, each class
having one channel (`Control.dll:0x1003ccc8`):

| served | channel | classes in it |
|---|---|---|
| 1st | 3 | engines (5), **the efficiency component (26)**, 16, 20 |
| 2nd | 0 | doors (12), computers (13), repair (15), elevators (11), 3, 25, … |
| 3rd | 2 and 5 | radar (8), camera (4); shields (9, 10), deflectors (21), armour (27) |
| 4th | 4 | turrets (1), guns (2), 22, 24, 30 |
| last | 1 | the batteries (19), and 14 |

Each channel's consumers all get the same **level**, `min(1, what is left /
what the channel wants)` (`0x1002dca0`), written through slot 6 into the `+0x4c`
factor above; the batteries, served last, drain by the share of their output
that was used. The tick passes the level function a mask of channels each time
(`0x1002d3c1`–`0x1002d439`, masks `0x1003cdbc`): 8, 1, **4 | 32** — channels 2
and 5 at one shared level — 16, and 2 for the batteries with what was used. A
group that wants nothing is passed over and its consumers' levels are not
written (`0x1002dcd7`). Each component's flow is summed into its channel
(`0x1002d3a0`, slot 9 of `+0xc`), and every positive flow, a battery's, into
the supply. The class numbers are the engine's `CICLS_` ids (*measured*:
every `.ctl` label family sits on one class, and the named ones agree —
`i_pws` on 19, `i_fsh` 9, `i_dsh` 10, `i_eng` 5, `i_rdr` 8, `i_rps` 15).

### A building's efficiency is served first and alone

Status: *measured*, with the thresholds *derived*.

On all 27 building controllers that have an efficiency component, it is the only
thing on channel 3. Its own power figure is 0.01. The batteries it runs on are
the parts fitted into the controller's battery slots, 8 held and 500 a second
each ([below](#a-buildings-batteries-are-the-parts-fitted-into-its-slots)), so
what binds a tick is what they hold, not how fast they give it: `min(500 ×
charge × dt, 8 × charge)` is the second for any tick over 16 ms. Its level —
and `KPD` — stays at 1 until what the batteries hold falls below one tick's
draw, `capacity × charge < (0.01 + Use_Power) × dt`: at a quarter-second tick,
**6.3% for a small factory** (16 held), 3.1% for the Large Factory (32), 4.7%
for a small research centre and 1.6% for a small mine. Below that it falls in
proportion to the charge.

## A building's batteries

### A building's batteries are the parts fitted into its slots

Status: *read*, and *measured*.

**The machinery is one control system per agent.** A building's control system
answers the distribution step's fill and capacity over every class-19 device
it has (`Control.dll:0x1002b42b`, `0x1002b4e9`), and a building gets its
devices as a robot does
([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)):
the root record's controller, each external part's records appended, and each
internal part **re-parsing the slot its attach field names**, its figures and
record in place of the slot's. So the batteries are neither the root's alone
nor the root's plus the parts': they are the root's slots, holding the parts'
figures.

*Measured*, over the 76 building assemblies in `UNITS`:

- **74 have batteries.** In **53** every root battery slot is filled by an
  `i_pws_f_*` part (`_01`, `_02`, `_03` or `_df`, 152 parts in all), and every
  one of those parts holds **8** and puts out **500** a second.
- **What that makes of the root's figures:**

  | root's slots | root's own figures | with the parts fitted | assemblies |
  |---|---|---|---:|
  | 2 × (10, 25) | 20 held, 50 a second | 16 held, 1,000 a second | 20 |
  | 3 × (6.5, 17) | 19.5 held, 51 a second | 24 held, 1,500 a second | 20 |
  | 4 × (5, 13) | 20 held, 52 a second | 32 held, 2,000 a second | 13 |

- **The other 21 keep their root's own**: the generators' and the bunkers'
  −1, which reads full, and the ruins'.
- **Efficiency is untouched.** On all 76 the class-26 values come out the same
  with the parts fitted as without, so `KPD` is still the root's own value.
- **Mission 03's:** the Large Factory (`lplant01`) holds 32 and the Small
  Storage (`sstore01`) and the built Small Mine (`smine01`) 16 each.
- **The control:** the same walk, run without the fitted parts, gives back the
  root's 19.5 to 20 held and 50 to 52 a second on all 53.

The internal parts' slots are the parts' own class on all but 4 of the 3,832
internal parts in `UNITS`, buildings' among them
([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)).

### How a building gets its parts

Status: *read*.

**A building's parts go through a robot's part loop, whichever way it is made.**
Followed from both places a building comes from, the loop runs for a building as
for a robot:

- **A placed building** is made by `ArealMap.dll`'s own copy of
  `CreateObjectFromScheme`. The mission placer (`iron3d.dll:0x100a3ea0`) files a
  kind-0 record in its building list (jump table `0x100a47e4`, case
  `0x100a3fbe`) and makes each through `0x10033cb0` (`0x100a411d`), which calls
  the import (`0x10033cdb`): the export `0x10014fd0`, whose worker is
  `0x10015290` (`0x1001523c`).
- **A built building** is made by `Behavior.dll`'s copy, `0x1001d440`, from the
  builder's `CreateBuilding` (`0x10029286`,
  [32-builder](../../32-builder/)).
- **The two workers are one routine twice.** Each asks for class 3 or 4 by the
  Type's top bit (`ArealMap.dll:0x1001552a`, `Behavior.dll:0x1001d6da`). The one
  thing a building does apart is the sphere test against the buildings already
  standing (`ArealMap.dll:0x100155b7`–`0x10015734`,
  `Behavior.dll:0x1001d767`–`0x1001d8de`), which on a hit deletes the object
  (`DeleteGameObject`) and returns. Past it a building falls through to
  *"Chassis created"* (`0x1001573b`, `0x1001d8eb`) and the loop over the root's
  children a robot runs, 0x78 bytes a child, each sent through the part loop
  (`ArealMap.dll:0x10014b90` from `0x100158d6`, `Behavior.dll:0x1001cd40` from
  `0x1001da86`) as message 6 with `0x80000020` (`0x10014cab`, `0x1001ce5b`).
- **A building hands that message to its agent.** `CreateObject` answers with
  the new object's interface 6 (`World3D.dll:0x10007bf2`), which a `CBuilding`
  answers with itself, vtable `0x1009b59c` (`Terrain.dll:0x10057c4e`). Its slot
  13 (`0x10057b30`) sends every interface-6 message on to its `+0x30`
  (`0x10057b55`): the agent's `IGameObject`, which its constructor asks the agent
  for (`0x10055ea0`–`0x10055ebd`, *"Could not obtain IGameObject"*). That is the
  slot a robot's part message reaches (`AniMesh.dll:0x10001370`), whose
  `0x80000020` case is the attach (`0x10001468` → `0x10003760`). The building
  then hands messages 1, `0x80000020` and `0x14` to its own `SendMsg`
  (`0x10057550`), where a part load re-takes its doors and computers
  (`0x100580b0`) and touches no battery.

So a building's internal parts re-parse the slots their attach fields name as a
robot's do, and its batteries are its root's slots holding the parts' figures.
The engine's buildings stand on this, a placed Large Factory holding 32 and a
Small Mine the player builds 16.

## How often power is shared out

### How often, and where it settles

Status: *read*, with a derived settle point.

The two sides run on separate timers, both measuring `dt` in real seconds from
the game's millisecond clock:

- **The distribution step runs every 192 to 255 ms.** The main loop calls each
  clan's SuperAI every frame (`iron3d.dll:0x1005edc9`), which calls the
  distributor's tick first and unconditionally (`ai.dll:0x1000178f`); the tick
  itself waits for a timer of `3 × 64` ms plus a random `0..63`
  (`Behavior.dll:0x10019e1b`, `0x1004c569`). The SuperAI's own thinking after it
  runs only every 7 to 8 seconds, and does not gate the distributor.
- **A building's power tick runs every 250 ± 31 ms** (`Control.dll:0x1000c756`):
  250 is a compiled constant, the jitter a sixteenth of a turn of a shift
  register, and a countdown of 100 set by a message forces it on every
  controller tick for a while.

Neither is a multiple of the other, and the jitter keeps them from locking.
Neither timer is in any data file.

**The top-up never overshoots**: a building receives at most `capacity × (1 −
fill)`, and a clan's surplus is simply not drawn. Full buildings ask for
nothing, so **only the draining buildings share a shortage**. For `N` equally
busy buildings on a clan making `G` power a second, each with draw `d = 0.01 +
Use_Power`, batteries holding `C` and a power tick of `dt`, the averages settle
at

```
level (and KPD)   r = min(1, G / (N × d))
charge            f = r × d × dt / C
```

— a derivation from the read formulas over the discrete steps, so a *guess* in
its exactness. One generator (`G` = 10) and three small factories building at
once (`d` = 4.01, `C` = 16, `dt` = 0.25) settle at a level of 0.83 and a charge
of 5.2%: research and construction at 83% speed. The level is the clan's
supply over its draw whatever the batteries; their capacity sets only the
charge it settles at: at 500 a second each the store's content binds before its
output does.

### Where the randomness comes from

Status: *read*.

- **The step's 0..63 ms is `Behavior.dll`'s own `rand()`**: the C library's
  generator, statically linked at `0x1004ce3c` — state times 214013 plus
  2531011, bits 16 to 30 returned. The timer (`0x1004c569`) takes the draw's
  low byte times its one unit of 64 ms over 256. The state (`0x10063c1c`) is
  written by `rand()` alone and starts at 1: nothing in the module seeds it.
  It is one stream for the whole module, and 111 other sites draw on it
  ([below](#what-else-draws-on-the-steps-stream)).
- **The power tick's jitter is a 16-bit shift register**, two words at
  `0x10043228` and `0x1004322a` that only the controller tick reads and writes
  (`0x1000c74a`–`0x1000c799`), so it is stepped on every controller's tick, a
  unit's as much as a building's. The first becomes itself doubled crossed (xor)
  with the second; the second, itself halved crossed with the new first; and the
  second over 65,536 moves the 250 ms by a quarter of it about centre
  (`0x1000c756`–`0x1000c7b5`), so 218.75 to 281.25 ms. The 250 is a float stored
  into `0x10042480` at `0x10006364`. It is the same generator
  [24-motion](../../24-motion/evidence/states.md#the-jitter-draws-from-a-pair-of-16-bit-words)
  reads as the life update's jitter.
- **The register's seed is the processor's clock** (*read*). Both words are
  written at once from the dword `Ngi32.dll`'s ordinal 52 returns (`0x1000dc34`,
  through `0x10032d7a`). Ordinal 52 is the named export **`ngiGetClocks`**
  (`0x100045b0`): the low half of the time-stamp counter (`rdtsc`) when
  `Ngi32.dll`'s feature word carries `0x20000`, and of `QueryPerformanceCounter`
  otherwise. The bit is set when `GetSystemInfo` reports processor type 586
  (`0x10015ac8`–`0x10015acf`), which is what Windows reports for the Pentium and
  every x86 processor since. The seeding stub `0x1000dc20` is a static
  initialiser, the pointer at `0x1003e324` in the table `0x1003e000`–`0x1003ed78`
  that `_initterm` walks as the module loads (`0x10034166`). So **no two runs of
  the game share a seed**, and there is no one sequence of power ticks to
  reproduce. The module holds 39 such stubs, one per source file, each seeding a
  copy of its own; this is the only one whose copy the tick reads.

### What else draws on the step's stream

Status: *read*, and counted.

`Behavior.dll` calls `rand()` from 66 places. Two are inside its randomised
timer: the restart (`0x1004c500`) and the test (`0x1004c550`), which draws only
when the timer has run out and it restarts it — next = now + 64 ms × its first
word + 64 ms × its second × the draw's low byte ÷ 256. Forty-nine places call
those two, and the distribution step is two of them (`0x1001add7`,
`0x1001adf4`). That leaves **111 other sites**, 64 calling `rand()` itself and
47 a timer, in 41 functions:

| what runs them | sites | when |
|---|---:|---|
| every object's behaviour takt, on timers | 15 | always: the takt's own (`0x10005024`), a unit's takt (3) or a building's (1), the radar module (2), the fight module (3, one of them as an AI gun's timer runs out) and its reset (1), the target selector (1), a building's places (2), the tactical report (1) |
| a task | 61 | while a unit runs it: attack 19, leave 10, migrate 9, patrol 8, follow 5, search 3, a self-given task 2, transport 2, upgrade 2, refit 1 |
| the walker | 7 | a path search, once for every link it expands (`0x10042e0b`); leaving a non-walkable areal (5); an animal's flight height (1) |
| no name in the ledger | 28 | 12 functions |

**On Mission 03 the step never takes two draws of the stream in a row**
(*read*, with the count *derived*). A building's takt tests its timer `+0x930`
every frame (`0x100054d4`), and the behaviour's constructor gives that timer
the words 1 and 1 (`0x10003995`–`0x1000399c`), so it runs out every 64 to 127
ms and draws each time. The behaviour takt calls a building's takt for any Type
with the top bit (`0x10005089`–`0x100050a2`), so each building whose takt runs
draws at least once between two distribution steps, 192 to 255 ms apart.
Mission 03 stands four buildings from the start and a fifth once the mine is
built. On top of those come each unit's takt timers (`+0x938` and `+0x948`,
0.45 to 0.9 s; `+0x958`, 0.96 to 1.9 s), the behaviour takt's own (`+0x950`,
0.96 to 2.9 s), each AI shot, the transport's round, and one draw for every link
a walk's path search expands. How many fall between two steps turns on the
frame rate and on what the units are doing, so even from its fixed start of 1
the step lands on a different place in the stream each run. What holds from run
to run is the spread: the low byte of a draw is bits 16 to 23 of the state,
which run through every value alike in each 2^24 draws, so 0 to 63 ms come
evenly whatever else has drawn (*derived*). A stream of the step's own keeps
that, and the engine's does.

## The first share covers the whole briefing

Status: *read* 2026-12-23, and *seen*.

SuperAI slot 5, which runs a clan's `Init`, calls the distributor's tick before anything else
(`ai.dll:0x10001ae0`, the call at `0x10001af9`). A distributor whose clock `+0x10` is 0 only starts
on that tick: it stamps the clock, starts the timer and zeroes the totals `+0x30`–`+0x40`
(`Behavior.dll:0x1001add4`–`0x1001ade8`). Every later tick whose timer has run out steps by now less
the stamp (`0x1001adfd`–`0x1001ae24`), held to nothing. A fresh start runs every clan's slot 5
inside the mission's load, once its objects are placed (`iron3d.dll:0x100a2750`–`0x100a2771`), and
the game frame calls the SuperAI again only once the level is out of state 5, the briefing
(`0x1005ed78`, `0x1005edc9`). So the first step's `dt` is **the rest of the load and all of the
briefing**, and it comes at the head of the clan's first takt, before its script. The totals that
takt reads are that much power given against one step's needs: **function 3 answers a clan with a
generator that it has power to spare**, however little it makes a second.

*Seen* in "Let's Play - Parkan: Iron Strategy, Part 9 "Dead City"" (jCwaTHDE8RM, 3:14 to 6:27): *The
Dead City*'s `Enm2`, whose `Problems0` takes 0.2 or less for a shortage, builds warbots of its best
designs from the start, on the ground. *Measured* on openparkan, the hero idle, on easy: LWW-2 at
60.1 s, LWW-3 at 101.9, MTW-4 at 129.5, LSW-5 at 177.8, MWW-6 at 193.7, LWW-7 at 237.3 and MTW-8 at
263.8. The recording has two by about 120 s, a third by about 140 and the seventh by about 312,
*LWW-5* and *LWW-7* among them by name, where openparkan's fifth is an LSW: the pick is a draw.

## What a machine spends power on

### Bots spend power through the same code, priced by part

Status: *read*, and *measured*.

**The machinery is shared.** `LoadControlSystem` (`Control.dll:0x10032280`)
builds the same 0x670-byte control system for every agent except a projectile
(kind 9, a `BULL` record, which gets a smaller class with a different tick), so
a robot and a building run the same power tick, the same channels and the same
battery code.

**What differs is what draws, and what refills.**

| | a building | a bot |
|---|---|---|
| batteries | the fitted `i_pws_f` parts, 8 held and 500 a second each, which replace the root's slots: 16 to 32 held ([above](#a-buildings-batteries-are-the-parts-fitted-into-its-slots)) | the fitted battery, which replaces the chassis's 10,000 at 250: 3,000–4,080 at 5–6.8 a second small, 9,600–12,000 at 12–15 medium, 22,000–31,000 at 25.5–34.5 large ([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)) |
| refilled by | the clan's generators, through the distribution step | never by the distributor (*measured*: its registration needs bit 31 of `Type`, set on all 167 placed buildings and none of the 296 units); a docked unit gains 10% of a full charge a second (`Behavior.dll:0x10019372`, "Reloaded") |
| main draw | the efficiency component, `(0.01 + Use_Power) × dt` | engines, first on the same channel |

Each class prices its own draw in its vtable slot 5, read per class:

| class | draw a second |
|---|---|
| default — doors, computers, radar, deflectors, armour | `power` while switched on and intact (`0x10021860`) |
| efficiency (26) | `power + usage` (`0x1002e540`) |
| engine (5) | `power × speed ÷ top speed × the state's factor` (`0x100265c0`), speed and top speed each the largest of three axes: the machine's velocity (`+0x1c8`) against the controller frame's third triple; the factor at `+0x154` is the current animation state's, 0 at rest and on the hero ([24-motion.md](../../24-motion)) |
| gun (2, 30) | `power` plus whatever its capacitor lacks of value 1; its level is the capacitor's fill (`0x10029a40`, `0x10029a90`). **`power` is 0 on all 158 shipped gun and builder components** (*measured*), so the draw is the lack alone and a full tick fills the capacitor outright. A shot takes value 2 out of the capacitor, and a gun whose value 1 is 0 fires without power and never gets a level at all ([29-weapons](../../29-weapons/evidence/guns.md#what-refills-the-capacitor)) |
| fight shield (9) | `power` plus `value 2 ×` the recharge it does: `min(value 1 × condition, value 0 × 6 − the six sectors' strength)` (`0x10025700`) |
| detect shield (10) | `power`, plus value 4 while it is in mode `0x1000`, its camouflage on (`0x100264b0`, [25-sensors](../../25-sensors/evidence.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again)) |
| repair (15) | `power` plus `value 1 ×` the hit points it restores, at most `value 0 × condition` a second (`0x10022b20`) |
| battery (19) | a source: `min(output × charge × condition, capacity × charge × condition)` (`0x100229a0`), and with a capacity of 0 or less the first alone ([below](#a-battery-no-capacity-holds)) |

### What the numbers come to

Status: *measured*, with a robot's supply *derived*.

A building's fight shield recharges 80 a second of 8,000 a sector at 0.00015 a
point; a bot's large `o_fsh_b` shields recharge 50–80 of 3,350–3,800 at 0.06 a
point, and a chassis shield 10–100 at 2. A building's repair system restores 100
a second at 0.0002 a point; a bot's large one, 50–80 at 0.06. A robot's engine
is its fitted one, 0.75–11.2 a second at full speed; the chassis slot's 20 is
replaced. So on a bot, moving, shield recharge and repair all cost charge, and
weapons, served fourth, get what is left.

*Derived*: a store gives at most its power figure × its charge a second
(`0x100229a0`), so a robot's whole supply is its battery's 5–34.5 a second, not
the chassis's 250. Five chassis have more: the Transformer, the L-7f, L-8f, S-6f and
S-7f carry a second store of 1,000,000 at 1,000 a second beside the fitted battery
([24-motion](../../24-motion/evidence/speed.md#what-a-full-speed-minute-costs)). A small battery's 5–6.8 does not cover a small red laser at
full rate (7.1 a second) on its own.

**A store pays for what it gives at its condition** (*read*). Slot 6 of a
battery (`Control.dll:0x10022a60`) takes the tick's level × what it gave, over
its capacity × its condition, off its charge (`0x10022ab0`–`0x10022acf`): the
condition that cut what it gave cuts what it holds as fast. So the same draws
empty a store on a node at half its life twice as fast, and one that gives all
it holds is emptied however hurt it is. *Measured* on the hero standing with
every node at half its life: its idle draws come off its 4,080 at 4.80 a
second against 2.40 whole.

## Batteries that never run out

### A battery no capacity holds

Status: *read*, and *measured*.

**A capacity below 0 is not a store.** The battery's slot 5 compares its value
0 with 0 and, at 0 or less, skips the store's cap (`0x100229f4` →
`0x10022a4f`): it gives its output × its charge × its condition × `dt`
however short or long the tick. Its slot 6 skips the drain when value 0 is
below 0 (`0x10022a80`), and the setter that writes a fill into the batteries
passes over any whose value 0 is 0 or less (`0x1002bb0e`). Its charge is
therefore the 1 every component is made with (`0x100218ee`; only a saved
game's stream loads another, `0x10022077`), and it gives its whole output
every second, for ever. The rest of the tick is unchanged: what it gives joins
the supply, the channels are served in their order, and channel 1's level,
what was used over what was given, drains any store beside it by its share.
The fill answers 1 the moment its walk meets one (`0x1002b46f`–`0x1002b4db`),
so the panel's battery arc reads full
([35-hud](../../35-hud/evidence/target-panel.md#battery-the-orange-arc)).

*Measured*, over every assembly under `UNITS`: every negative capacity shipped
is −1, and none is 0 (0 of 411 robot and animal batteries, 0 of 182 building
ones).

| who | the −1's output a second | beside it |
|---|---:|---|
| the 17 robots on the *Small Tower* chassis `R_B_06`, the *Tiny Tower*s | 1,000 | the fitted `i_pws_b_03`, 31,000 at 34.5 |
| the 7 animals | 250 | nothing |
| the 7 small bunkers | 15 | nothing |
| the 5 medium bunkers | 20 | nothing |
| the 3 large bunkers | 25 | nothing |
| the 2 generators, `fr_l_gener` | 55 | nothing |

So a *Tiny Tower* is never short (*derived*): its idle draws, fight and
detection shields, radar, deflector and a running repair system, come to 6.3
to 6.6 a second and its fight shield's recharge to at most 4.8 more, against
1,000 + 34.5 × the fitted store's charge. The fitted store gives about 3% of what is used and
drains by that, slowly; a dock tops it up to full, the dock reading the fill's
1 and writing it back (`Behavior.dll:0x10019372`). A bunker's 15 to 25 serve
its efficiency, shield, repair and guns whole while the node they sit on lives,
and fall with that node's life.

### A building's guns draw on its batteries

Status: *read*, and *measured*.

They do so in the same tick. A building's control system is the one a robot has
(`LoadControlSystem`,
[above](#bots-spend-power-through-the-same-code-priced-by-part)), its class-2
guns on channel 4, served after its efficiency (3), its repair system and doors
(0) and its shield and deflector (2 and 5), each asking what its capacitor lacks
(`0x10029a40`). 27 of the 76 building assemblies carry guns, 2 or 3 `e_gun_fc_*`
each: the 15 bunkers on their −1, and 12 towers on three or four fitted
`i_pws_f_01`s of 8 at 500. Every one has a capacitor of 0.1, a shot taking 0.01,
so what binds is a tower whose batteries its clan cannot refill: at 0.05% of its
24 they give 0.012 a tick, its efficiency takes 0.0025 of it, and two empty guns
close the 5% of their lack the rest makes. All 182 building batteries sit on the
root controller, and each building's on one node, 0 on all but the two
generators, 17, whose life over its maximum is their condition. The placed
buildings with guns are 31, in 16 missions.
