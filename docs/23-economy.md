# The economy — ore and power

How a clan's ore and power are made, moved, shared and spent. Most of it lives
in `Behavior.dll`, which logs its own arithmetic by name; the per-building
numbers live in `behpsp.res`; and the missions carry three of the engine's
constants as properties, which is how the binary reading is cross-checked
against data.

**Every claim is tagged.** *Measured* means `openparkan verify` re-derives it
from the shipped data. *Read* means it comes from the disassembly, with the
address given, and has no data-side check. *Guess* fits the evidence and is
not established. *Unknown* means exactly that.

## The pieces — *measured*

`behpsp.res` is an NRes archive of 32 binary `.var` profiles, one per role; see
`openparkan/profiles.py` for the format. The building profiles carry the
economy:

| profile | power out | power used | ore used | ore held | ore on | ore off |
|---|---|---|---|---|---|---|
| `prof_generator` | **10** | 0 | 0 | 0 | 0 | 0 |
| `prof_mine` | 0 | 1 | 0 | 1000 | **0** | 1 |
| `prof_storage` | 0 | 1 | 0 | 4000 | **20** | 1 |
| `prof_plant` — the factory | 0 | 4 | **5** | 0 | 100 | 0 |
| `prof_institute` — research | 0 | 3 | 1 | 0 | 100 | 0 |
| `prof_trn` — transport | 0 | 0 | 0 | 1000 | 100 | 100 |
| `prof_tower`, `prof_mast` | 0 | 10 | 0 | 0 | 0 | 0 |
| `prof_angar` | 0 | 3 | 0 | 0 | 0 | 0 |
| `prof_teleport` | 0 | 2 | 0 | 0 | 0 | 0 |
| `prof_bunker` | 0.07 | 1 | 0 | 0 | 0 | 0 |

The columns are `Transfer_Power_Out`, `Use_Power`, `Use_Ore`,
`Store_Ore_Maximum`, `Transfer_Ore_OnBoard` and `Transfer_Ore_OffBoard`.

**`prof_plant` is the factory, not a power plant.** The engine's own error text
calls a factory's build node a plant — "Plant creation node destroyed" — and it
is the one building profile that constructs. The power source is **`prof_generator`**,
and apart from a debug `prof_universal` (100) and a bunker's 0.07 it is the only
profile that puts power out at all.

## The engine's constants — *measured*

`Behavior.dll` compiles a table of 70 behaviour constants into a constructor at
`0x10016250` and binds them by name at `0x10016480`. No file in the
installation names any of them, so the compiled values are the ones the game
runs with. The economy's share:

| constant | value |
|---|---|
| `Mine_OrePerSecond` | 50 |
| `Mine_MaxOre` | 500 |
| `Storage_MaxOre` | 4000 |
| `Transport_MaxOre` | 2000 |
| `Transport_OreOnBoardPerSecond` | 100 |
| `Transport_OreOffBoardPerSecond` | 100 |
| `Transport_BuildingDist` | 80 |
| `Building_Cost` | 100 |

The check that these are live is in the missions. The `MaximumOre` property
takes exactly four values across every placed object, and they sort by what the
object is: **500 on every mine**, **2000 on every transport and every builder**
— the object paths put them in `UNITS\UNITS\TRANSPRT` and `…\BUILDER` —
**4000 on every storage**, and 0 on everything else. Those are the engine's
three capacities, written in by the editor. A mine's profile says it holds 1000
and a transport's 1000; the missions and the engine agree with each other and
not with the profiles. A builder carrying ore is what `Building_Cost` is paid
from — a *guess*, since the construction task is unread.

## How ore reaches a consumer — *read*, after two corrections

Every ore holder, **a mine as much as a storage, feeds consumers directly**.
The distribution step (below) draws from each at **its efficiency times its
`Transfer_Ore_OffBoard`**, per second, capped by what it holds — *read*, at
`Behavior.dll:0x1001a8c6`. That off-board rate is **1 on a mine and 1 on a
storage** (*measured*). So a mine on its own does supply the factory, slowly.

The game says so in its tutorial, `TextRes.dll` string 101 — "the Mine works
kinda slow, and if your base doesn't have a Warehouse, you'll always have to
wait to accumulate enough raw materials" — and string 103: without a
warehouse "your Factory's production … will be limited by the Mine's
parameters". What a warehouse adds is a second outlet and a 4000 buffer that a
transport fills from the mine at 100 a second. A mine that has dug its 500 is
not emptied by a draw at all: its task writes its running total back over
what it holds
([below](#mission-03s-economy-tick-by-tick--derived)). A transport picks the
nearest mine with a free loading place and the nearest storage, leaves a mine
part-loaded only while that mine has not yet dug its 500, and turned away by a
full storage waits by its mine's first exit
([32-builder.md](32-builder.md#transporting-ore--read-and-measured)).

**The id table**, read off `MBehaviour`'s variable getter
(`Behavior.dll:0x1000a490`, vtable slot 26, a switch):

| id | what it returns |
|---|---|
| `0x1001` | `Transfer_Ore_OnBoard` |
| `0x1002` | efficiency × `Transfer_Ore_OffBoard`, computed on each call |
| `0x1004` | `Transfer_Power_In` |
| `0x1005` | `Transfer_Power_Out` |

`0x1003` is not handled at all, and a holder's ore contents are not one of
these ids but a separate property, `0x2000100`, read and written through two
other slots.

**Two earlier versions of this section were wrong, in sequence.** The first
said a mine feeds nobody until a transport carries its ore. The second
retracted that on the tutorial's word but still read the rate as
`Transfer_Ore_OnBoard` — 0 on a mine — because it took the ids to be
`0x1000 +` a variable's position among the floats. That numbering was an
inference, and only `0x1005` happened to agree with the real table. With the
table read, the rate is the off-board one, a mine's is non-zero, and the
tutorial and the code agree.

## The sharing formula has two tiers — *read*

`Behavior.dll:0x10019e80` runs once per clan per distribution step and logs
every quantity it uses. Generators are the building types `0x80000002`,
`0x80010000`, `0x80020000` and `0x80040000`, and each **gives
`Transfer_Power_Out × dt`**. Mines and storages are `0x80000004` and
`0x80000008`. Every other building keeps a charge and **asks for what it
lacks**: its need times one minus its current fill.

The step then totals supply (`fPowerAvailable`) against demand
(`fPowerUsage`), with part of each building's demand, set by its priority
(`fPriority`), counted as a first tier, and fills the tiers in order:

```
if Available ≤ FirstTier:       A = Available / FirstTier;  B = 0;  Take = 1
elif Available < Total:         A = 1;  B = (Available − FirstTier) / (Total − FirstTier);  Take = 1
else:                           A = 1;  B = 1;  Take = Total / Available
```

**`fPowerA`** is the share of first-tier demand met, **`fPowerB`** the share of
the rest, and **`fPowerTake`** the share of the generated power actually drawn —
below 1 only when there is a surplus, which is simply not taken. A generator is
set straight to full. Ore goes through the identical formula as `fOreA`, `fOreB`
and `fOreTake`, with a holder's ore and a consumer's free ore space in place of
power and charge.

**The tiers are not a set of buildings.** A priority `p` is a number, and it
splits *each* building's demand: the first tier is `Σ want × p`, and a consumer
is topped up by

```
received = want × (p × A + (1 − p) × B)
```

*read*, at `0x1001a7cb` for power and `0x1001a881` for ore.

## Every building has the same priority — *read*

The distributor keeps one 0x1c-byte record per building — id, priority, a lock
flag, and the power and ore wanted and received — and its vtable
(`Behavior.dll:0x10059794`) manages the priorities so that **they always sum to
1**:

| slot | address | what it does |
|---|---|---|
| 3 | `0x1001a9a0` | set one building's priority and lock flag, clamped to what the locked ones leave |
| 4 | `0x1001aac0` | add a building at `1 / (n + 1)` |
| 8 | `0x1001abf0` | remove a building |
| 10 | `0x1001ac50` | reset every priority to `1 / n` and unlock all |

After each change `0x1001ac90` rescales the unlocked priorities to fill whatever
the changed and locked ones leave.

**Only add and remove are ever called.** A building's behaviour registers
itself when it joins a clan and unregisters when it leaves
(`Behavior.dll:0x100060dc` and three more; `0x10008f71`, `0x1000ce6b`),
reaching the distributor through `ai.dll`'s `GetSuperAI(clan)` — imported by
ordinal — and SuperAI slot 11. Adding at `1 / (n + 1)` and rescaling the rest
keeps every share equal, and so does removing. **No call to the setter or the
reset exists anywhere in the install:** across every module, 87 indirect calls
at the setter's offset push four values since the last call or branch; 68 of
those push an address built by `lea`, which none of the setter's arguments is,
and the other 19 turn out to be a function's own register saves plus one
argument, or a different interface's `(self, id, flags)`. The lock flag, which
only the setter writes, is therefore never set. That negative is a search, not
a proof: a call that computed an argument by calling something else between its
pushes would be missed.

**With every `p` equal, the two tiers collapse.** Put `p` into the formula. If
`Available ≤ p × Total`, a building receives `want × p × Available / (p ×
Total)`; otherwise `want × (p + (1 − p)(Available − p × Total) / ((1 − p) ×
Total))`. Both come to the same thing:

```
received = want × min(1, Available / Total)
```

So **no building is served first**. When power or ore is short, every consumer
gets the same fraction of what it lacks, and that fraction is what the clan
produces over what all of its consumers want.

## Research — *read*

`M_Task_Research::OnBehaviourTakt` (`Behavior.dll:0x1002f730`) runs on the
building's takt, every 64 to 127 ms
([16-research.md](16-research.md#how-often-a-buildings-takt-runs--read)), and so
does every other task a building runs.

- **A research has three budgets** — ore and power, from the item's research
  costs in the `.trf`, and time — and the task computes **the smallest of its
  three completion fractions**.
- **The time budget is the research centre's `FreeResearchTime`**, the same for
  every technology it researches, and time accrues as plain `dt` in seconds —
  see below.
- **Free technologies cost nothing.** While the research centre's own
  `FreeTechnoNum` is above zero, starting a research decrements it and sets the
  ore and power budgets to zero.
- **It draws `KPD × Use_Ore × dt` ore and `KPD × Use_Power × dt` power** each
  takt, the ore capped by what the ore property holds, and then writes 0 over
  that property and requests the ore still missing — half of it while more than 5
  remains. So the property holds what the last step brought and **a takt's take
  is all of it that research ever sees**: 0.44 × `KPD` × `Use_Ore` a second at the
  most, 0.46 at 60 frames a second, and the clan pays for the rest
  ([16-research.md](16-research.md#the-ore-a-centre-takes--read)). *Seen* 2026-12-13
  on The Convoy: 0.467 at a small centre, 1.37 at a medium one
  ([16-research.md](16-research.md#against-the-recordings--seen)). `KPD` is logged
  by that name: Russian *КПД*, efficiency.
- **`KPD` is the building's efficiency**, below. `0x100198e0` totals property
  `0xe00` over one list of the building's components; `0x10019880`, the
  `SetPowerUsage` call, writes property `0x500` on each of them.

### The four grants a mission gives a building — *read*, and *measured*

Every placed object carries `FreeBotNum`, `FreeTechnoNum`,
`FreeConstructionTime` and `FreeResearchTime` ([04-missions.md](04-missions.md)).
`MBehaviour` registers them as property kinds 7 to 10 and its setter
(`Behavior.dll:0x1000b470`, slot 2 of the interface at `+4`) writes kind 7 to
`[self + 0x9e8]`, 8 to `+0x9f0`, 9 to `+0x9ec` and 10 to `+0x9f4`. **`self`
there is the `+4` sub-object** — the setter reaches the object's own vtable
through `[self − 4]` — so each field is four bytes further into the
`MBehaviour` than the switch makes it look:

| property | field | read by | before a mission sets it |
|---|---|---|---|
| `FreeBotNum` | `+0x9ec` | construction: "Begin to constructing free bot" while above zero, and decremented when a build completes | 0 |
| `FreeConstructionTime` | `+0x9f0` | nothing found | 5 |
| `FreeTechnoNum` | `+0x9f4` | research: free while above zero, and decremented | 0 |
| `FreeResearchTime` | `+0x9f8` | research: `fTimeCost` of every research (`0x1002f942`) | 2 |

The defaults are the constructor's (`0x10003a3c`). Read against them without
the offset, the table would put the research time into the free-technology
counter and the construction time into the free-bot counter.

The missions agree with the corrected table (*measured*). `FreeBotNum` is
non-zero on 27 objects, **all factories**; `FreeTechnoNum` on one, **a
research centre** — the enhanced one in `CAMPAIGN.00/Mission.04`, with 5.
`FreeConstructionTime` leaves 5 on 10 objects, every one a factory that grants
bots, and `FreeResearchTime` leaves 2 only on that same research centre. So a
research takes at least two seconds on every map but one, and what sets its
pace is ore and power: the ore fraction grows by what one takt in each
distribution step takes, `KPD × Use_Ore × dt` at the most, over the ore cost, and
the power fraction by `KPD × Use_Power × dt` every takt.

`FreeConstructionTime`, by its values, is meant for the free bots, but no
instruction reads `+0x9f0` — a search by displacement, not a proof.

## Efficiency is a building's size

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
([13-control.md](13-control.md)), then multiplies by up to two run-time
factors:

| id bit | multiplies by |
|---|---|
| `0x100` | **the life left in the part**: its model node's hit points over their maximum, 1 intact and 0 destroyed |
| `0x200` | a level held at `+0x4c`, which starts at 1 and can be set only while the component's state at `+0x50` is non-zero and it is not destroyed |

So `0x300`–`0x305` are **the first six floats of the record, scaled by
condition and level**, and an intact building's `KPD` is its class-26
component's first float. The level is its share of the building's own power,
below.

**Condition is a node's life** — *read*, and *measured*. Each component names
a node of its model at record `+4`, and asks the control system about it
(`Control.dll:0x1000dc40`, id 1). The control system builds one node record per
entry of the object's `.ndp` damage table
([07-objects.md](07-objects.md#ndp-is-a-damage-table-one-record-per-node)): life
starts at the `.ndp` durability times the object's volume scale and the
difficulty's level ratio (`0x1000f940`, [26-damage.md](26-damage.md)), damage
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
- **It gives ore at `KPD × Transfer_Ore_OffBoard`**, the `0x1002` id above.
- **Research and construction draw ore and power `KPD` times faster.**
- **A factory's ore cost is divided by `KPD`** when a build starts
  (`0x1002a2a7`, logged as `NewfOreCost`), so a large factory pays a fifth of
  what a small one does. Research's one `KPD` call multiplies; nothing there
  divides a cost.

## A power shortage lowers efficiency, once the batteries run down — *read*, and *measured*

A building does not run on the clan's power directly. It runs on its own
**batteries** — its class-19 components, `CICLS_POWERSTOR`, the `i_pws` parts —
and the distribution step above is what refills them.

**The distribution step's "charge" is the batteries** (*read*). The building's
control system answers the step's two questions over its class-19 components:
the fill is `Σ capacity × charge / Σ capacity` (`Control.dll:0x1002b42b`) and
the capacity `Σ capacity` (`0x1002b4e9`), capacity being a battery's first
value. Topping a building up writes the new fill into every battery's charge
(`0x1002bae6`). A battery with a negative capacity makes the whole building
read full: that is a generator's and a bunker's (−1), which gives its output
every second and is never drained
([below](#a-battery-no-capacity-holds--read-and-measured)).

**Every controller tick spends the batteries** (*read*,
`Control.dll:0x1002d340`, `dt` in seconds). Each component reports a flow
through its vtable slot 5. A battery gives `min(output × charge × condition ×
dt, capacity × charge × condition)`; the efficiency component takes `(power +
usage) × dt`, where *power* is a float in its record at `+0x20` and *usage* is
what `SetPowerUsage` gave it. Other classes price their draw their own way —
see the next section. What the batteries give is then handed out **by
channel, in a fixed order**, each class having one channel
(`Control.dll:0x1003ccc8`):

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

**So a building's efficiency is served first and alone** (*measured*). On all
27 building controllers that have an efficiency component, it is the only
thing on channel 3. Its own power figure is 0.01. The batteries it runs on are
the parts fitted into the controller's battery slots, 8 held and 500 a second
each ([below](#a-buildings-batteries-are-the-parts-fitted-into-its-slots--read-and-measured)),
so what binds a tick is what they hold, not how fast they give it: `min(500 ×
charge × dt, 8 × charge)` is the second for any tick under 16 ms. Its level —
and `KPD` — stays at 1 until what the batteries hold falls below one tick's
draw, `capacity × charge < (0.01 + Use_Power) × dt`: at a quarter-second tick,
**6.3% for a small factory** (16 held), 3.1% for the Large Factory (32), 4.7%
for a small research centre and 1.6% for a small mine. Below that it falls in
proportion to the charge. (This page once put the thresholds at 8.0%, 6% and
2%, from the root controller's own 19.5 to 20 held and 50 to 52 a second,
which the fitted parts replace.)

### A building's batteries are the parts fitted into its slots — *read*, and *measured*

**The machinery is one control system per agent.** A building's control system
answers the distribution step's fill and capacity over every class-19 device
it has (`Control.dll:0x1002b42b`, `0x1002b4e9`), and a building gets its
devices as a robot does
([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)):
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
  19.5 to 20 held and 50 to 52 a second this page measured before on all 53.

The internal parts' slots are the parts' own class on all but 4 of the 3,832
internal parts in `UNITS`, buildings' among them
([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)).
**A building's parts go through a robot's part loop, whichever way it is made**
(*read*). This page once had it only *inferred*; followed from both places a
building comes from, the loop runs for a building as for a robot:

- **A placed building** is made by `ArealMap.dll`'s own copy of
  `CreateObjectFromScheme`. The mission placer (`iron3d.dll:0x100a3ea0`) files a
  kind-0 record in its building list (jump table `0x100a47e4`, case
  `0x100a3fbe`) and makes each through `0x10033cb0` (`0x100a411d`), which calls
  the import (`0x10033cdb`): the export `0x10014fd0`, whose worker is
  `0x10015290` (`0x1001523c`).
- **A built building** is made by `Behavior.dll`'s copy, `0x1001d440`, from the
  builder's `CreateBuilding` (`0x10029286`,
  [32-builder.md](32-builder.md)).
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

That is how a short clan slows its work. The distribution step refills every
building's batteries by `Available / Total` of what they lack; a working
building drains its own; and once its charge sinks under that threshold its
`KPD` drops with it — and with `KPD` its ore and power collection, a mine's
digging, and so its progress. Until then a shortage costs nothing but charge.

### How often, and where it settles — *read*, with a derived settle point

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

**The first step is over the whole briefing** (*read* 2026-12-23). SuperAI slot 5,
which runs a clan's `Init`, calls the distributor's tick before anything else
(`ai.dll:0x10001ae0`, the call at `0x10001af9`). A distributor whose clock `+0x10` is
0 only starts on that tick: it stamps the clock, starts the timer and zeroes the
totals `+0x30`–`+0x40` (`Behavior.dll:0x1001add4`–`0x1001ade8`). Every later tick whose
timer has run out steps by now less the stamp (`0x1001adfd`–`0x1001ae24`), held to
nothing. A fresh start runs every clan's slot 5 inside the mission's load, once its
objects are placed (`iron3d.dll:0x100a2750`–`0x100a2771`), and the game frame calls
the SuperAI again only once the level is out of state 5, the briefing (`0x1005ed78`,
`0x1005edc9`). So the first step's `dt` is **the rest of the load and all of the
briefing**, and it comes at the head of the clan's first takt, before its script. The
totals that takt reads are that much power given against one step's needs: **function 3
answers a clan with a generator that it has power to spare**, however little it makes
a second.

*Seen* in "Let's Play - Parkan: Iron Strategy, Part 9 "Dead City"" (jCwaTHDE8RM, 3:14 to 6:27): *The
Dead City*'s `Enm2`, whose `Problems0` takes 0.2 or less for a shortage, builds
warbots of its best designs from the start, on the ground. openparkan's first step was
over no time at all until then, so function 3 read 0 there, and the clan spent every
mind it had on the fastest designs, seven small flyers by 64 s. *Measured* on it since,
the hero idle, on easy: LWW-2 at 60.1 s, LWW-3 at 101.9, MTW-4 at 129.5, LSW-5 at
177.8, MWW-6 at 193.7, LWW-7 at 237.3 and MTW-8 at 263.8. The recording has two by
about 120 s, a third by about 140 and the seventh by about 312, *LWW-5* and *LWW-7*
among them by name, where openparkan's fifth is an LSW: the pick is a draw.

**Where the randomness comes from** (*read*):

- **The step's 0..63 ms is `Behavior.dll`'s own `rand()`**: the C library's
  generator, statically linked at `0x1004ce3c` — state times 214013 plus
  2531011, bits 16 to 30 returned. The timer (`0x1004c569`) takes the draw's
  low byte times its one unit of 64 ms over 256. The state (`0x10063c1c`) is
  written by `rand()` alone and starts at 1: nothing in the module seeds it.
  It is one stream for the whole module, and 111 other sites draw on it
  ([below](#what-else-draws-on-the-steps-stream--read-and-counted)).
- **The power tick's jitter is a 16-bit shift register**, two words at
  `0x10043228` and `0x1004322a` that only the controller tick reads and writes
  (`0x1000c74a`–`0x1000c799`), so it is stepped on every controller's tick, a
  unit's as much as a building's. The first becomes itself doubled crossed (xor)
  with the second; the second, itself halved crossed with the new first; and the
  second over 65,536 moves the 250 ms by a quarter of it about centre
  (`0x1000c756`–`0x1000c7b5`), so 218.75 to 281.25 ms. The 250 is a float stored
  into `0x10042480` at `0x10006364`. It is the same generator
  [24-motion.md](24-motion.md#the-jitter-draws-from-a-pair-of-16-bit-words--read)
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

#### What else draws on the step's stream — *read*, and counted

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
charge it settles at. (This page once gave the charge as `r × d / R`, 6.7%,
from the root controller's 50 a second, which the fitted parts replace, and
at 500 a second each the store's content binds before its output does.)

## Bots spend power through the same code, priced by part — *read*, and *measured*

**The machinery is shared.** `LoadControlSystem` (`Control.dll:0x10032280`)
builds the same 0x670-byte control system for every agent except a projectile
(kind 9, a `BULL` record, which gets a smaller class with a different tick), so
a robot and a building run the same power tick, the same channels and the same
battery code.

**What differs is what draws, and what refills.**

| | a building | a bot |
|---|---|---|
| batteries | the fitted `i_pws_f` parts, 8 held and 500 a second each, which replace the root's slots: 16 to 32 held ([above](#a-buildings-batteries-are-the-parts-fitted-into-its-slots--read-and-measured)) | the fitted battery, which replaces the chassis's 10,000 at 250: 3,000–4,080 at 5–6.8 a second small, 9,600–12,000 at 12–15 medium, 22,000–31,000 at 25.5–34.5 large ([28-chassis.md](28-chassis.md#a-fitted-part-takes-over-its-slot--read-and-measured)) |
| refilled by | the clan's generators, through the distribution step | never by the distributor (*measured*: its registration needs bit 31 of `Type`, set on all 167 placed buildings and none of the 296 units); a docked unit gains 10% of a full charge a second (`Behavior.dll:0x10019372`, "Reloaded") |
| main draw | the efficiency component, `(0.01 + Use_Power) × dt` | engines, first on the same channel |

Each class prices its own draw in its vtable slot 5, read per class:

| class | draw a second |
|---|---|
| default — doors, computers, radar, deflectors, armour | `power` while switched on and intact (`0x10021860`) |
| efficiency (26) | `power + usage` (`0x1002e540`) |
| engine (5) | `power × speed ÷ top speed × the state's factor` (`0x100265c0`), speed and top speed each the largest of three axes: the machine's velocity (`+0x1c8`) against the controller frame's third triple; the factor at `+0x154` is the current animation state's, 0 at rest and on the hero ([24-motion.md](24-motion.md)) |
| gun (2, 30) | `power` plus whatever its capacitor lacks of value 1; its level is the capacitor's fill (`0x10029a40`, `0x10029a90`). **`power` is 0 on all 158 shipped gun and builder components** (*measured*), so the draw is the lack alone and a full tick fills the capacitor outright. A shot takes value 2 out of the capacitor, and a gun whose value 1 is 0 fires without power and never gets a level at all ([29-weapons.md](29-weapons.md#what-refills-the-capacitor--read-and-measured)) |
| fight shield (9) | `power` plus `value 2 ×` the recharge it does: `min(value 1 × condition, value 0 × 6 − the six sectors' strength)` (`0x10025700`) |
| detect shield (10) | `power`, plus value 4 while it is in mode `0x1000` (`0x100264b0`) |
| repair (15) | `power` plus `value 1 ×` the hit points it restores, at most `value 0 × condition` a second (`0x10022b20`) |
| battery (19) | a source: `min(output × charge × condition, capacity × charge × condition)` (`0x100229a0`), and with a capacity of 0 or less the first alone ([below](#a-battery-no-capacity-holds--read-and-measured)) |

The numbers make the split plain (*measured*). A building's fight shield
recharges 80 a second of 8,000 a sector at 0.00015 a point; a bot's large
`o_fsh_b` shields recharge 50–80 of 3,350–3,800 at 0.06 a point, and a chassis
shield 10–100 at 2. A building's repair system restores 100 a second at 0.0002
a point; a bot's large one, 50–80 at 0.06. (This page once said the building
figures were free: an earlier survey rounded them to 0.) A robot's engine is
its fitted one, 0.75–11.2 a second at full speed; the chassis slot's 20 is
replaced. So on a bot, moving, shield recharge and repair all cost charge, and
weapons, served fourth, get what is left.

*Derived*: a store gives at most its power figure × its charge a second
(`0x100229a0`), so a robot's whole supply is its battery's 5–34.5 a second, not
the chassis's 250. A small battery's 5–6.8 does not cover a small red laser at
full rate (7.1 a second) on its own.

**A store pays for what it gives at its condition** (*read*). Slot 6 of a
battery (`Control.dll:0x10022a60`) takes the tick's level × what it gave, over
its capacity × its condition, off its charge (`0x10022ab0`–`0x10022acf`): the
condition that cut what it gave cuts what it holds as fast. So the same draws
empty a store on a node at half its life twice as fast, and one that gives all
it holds is emptied however hurt it is. *Measured* on the hero standing with
every node at half its life: its idle draws come off its 4,080 at 4.80 a
second against 2.40 whole.

### A battery no capacity holds — *read*, and *measured*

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
([35-hud.md](35-hud.md#battery-the-orange-arc--read)).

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

**A building's guns draw on its batteries in the same tick** (*read*, and
*measured*). A building's control system is the one a robot has
(`LoadControlSystem`, [above](#bots-spend-power-through-the-same-code-priced-by-part--read-and-measured)),
its class-2 guns on channel 4, served after its efficiency (3), its repair
system and doors (0) and its shield and deflector (2 and 5), each asking what
its capacitor lacks (`0x10029a40`). 27 of the 76 building assemblies carry
guns, 2 or 3 `e_gun_fc_*` each: the 15 bunkers on their −1, and 12 towers on
three or four fitted `i_pws_f_01`s of 8 at 500. Every one has a capacitor of
0.1, a shot taking 0.01, so what binds is a tower whose batteries its clan
cannot refill: at 0.05% of its 24 they give 0.012 a tick, its efficiency takes
0.0025 of it, and two empty guns close the 5% of their lack the rest makes. All
182 building batteries sit on the root controller, and each building's on one
node, 0 on all but the two generators, 17, whose life over its maximum is
their condition. The placed buildings with guns are 31, in 16 missions.

## The bot limit is the clan's mind count — *read*, and *measured*

What caps a clan's army is not a factory setting but its **minds** — "Available
CPUs" in the game's own interface (`iron3d.dll` string 3067).

- **Where the number comes from.** The word after a clan's behaviour-tree path
  in `data.tma`, 2 to 17 ([04-missions.md](04-missions.md)). `iron3d.dll`
  fills the clan SuperAI's mind list with that many free entries
  (`0x10039266`); nothing found adds more during a mission.
- **What holds one.** Starting a build takes a free entry and marks it
  reserved (`Behavior.dll:0x1002a348`, and `0x1002a0bb` for a free bot); with
  none free the factory logs "No Free mind... cannot start constructing" and
  does not start. When the build completes the reservation is dropped and the
  new bot claims an entry by its id (`0x1001e0e0`, "Attached to Brain"): the
  factory makes it with create flag 8 (`0x1002a9f4`), and the creator claims a
  mind for any scheme whose Type has no top bit, with that flag (`0x1001d459`–
  `0x1001d46a`).
- **Every robot a mission places holds one** — *read*, and *measured*.
  `iron3d.dll`'s mission loader (`0x100a3ea0`) sorts the objects by kind, and
  places the units' list (kind 1, `0x100a3f9a`) at `0x100a458c` through
  `0x10077480`. That hands `ArealMap.dll`'s `CreateObjectFromScheme` create
  flag 8 unless the game is the auto-demo (`+0xe5`, `0x100774c7`–`0x100774d1`).
  The export carries the factory's creator code: for a non-building with flag 8
  it takes the clan's first free entry (`ArealMap.dll:0x100152a9`–`0x10015307`)
  and writes the new object's id into it ("Attached to Brain",
  `0x10015f0e`–`0x10015f24`). **With none free the unit is not made at all**
  (`0x100152f6` → `0x10015590` returns 0). Buildings go through `0x10033cb0`,
  whose flags are 1 and 4, never 8. *Measured*: all 296 `UNITS\UNITS` objects
  in the install's missions are kind 1, the 37 heroes among them, and no other
  object is. **So the hero holds a mind**, and Mission 02's Plr, 2 minds and the
  hero alone, starts with one free
  ([36-factory.md](36-factory.md#mission-02--measured-derived-and-seen)).
- **A unit the hero's Enter captures holds none** — *read*. The Enter case calls
  the behaviour's slot 39, `Capture` (`iron3d.dll:0x1007202a`), which for a unit
  changes its clan, SuperAI and areal map and writes no mind
  (`Behavior.dll:0x10009051`–`0x100090a0`). So of Mission 04's three — the hero
  and `tut4_f1` placed, the HQ taken by Enter — the HQ is the one that holds
  none, and 3 minds leave the recording's one free
  ([34-progression.md](34-progression.md#mission-04-teleport-end-to-end--derived)).
- **Who else writes an id into a mind** — *read*. A search of every fetch of a
  mind entry (SuperAI slot 17, and `ai.dll`'s own element accessor `0x10006e40`)
  in `Behavior.dll`, `ArealMap.dll`, `ai.dll` and `iron3d.dll` finds one more:
  `MBehaviour::ReloadSuperAI` (`Behavior.dll:0x10008c70`), when a network mirror
  becomes a behaviour again. With none free that is the "Behaviour panic"
  (`0x1005e0d8`: *"SuperAI have no free brains of clan %d (Switch from Mirror to
  Behaviour)"*). The other writes store 0, a reservation, or −1, a free entry,
  and the save loader restores each entry as saved
  (`iron3d.dll:0x100a3156`). The search finds the factory's own claim
  (`0x1001e0e0`) and reservation (`0x1002a348`), the two known before it.
- **What frees one.** A bot destroyed or deleted, or captured by another clan
  (`ai.dll:0x10003e40`, `0x10006530`), or a build that is aborted
  (`0x10029910`) — and, for a reservation, the clan's next takt (below).
- **A build holds its mind only until the clan's next takt** — *read*, and
  *seen*. The takt (`ai.dll:0x10001780`, every 7 to 8 s) opens with the drain
  `0x10005910`, which checks the SuperAI's units (`0x10003e40`) and ends in a
  sweep of the mind list (`0x100059e3` → `0x10006580`): every entry that is
  not −1 is looked up by logical id through the clan's areal map (slot 7), and
  one that names no object is written −1. A reservation is 0, and **no object
  has logical id 0**: the areal map's id table (`ArealMap.dll`, "MLogicIDMap")
  keeps a counter for buildings and one for robots, both zeroed by its
  constructor (`0x1002b19f`, `0x1002b1a2`) and bumped before each use
  (`0x1002b305`, `0x1002b3e9`), so ids count up from 1; a building's carries
  the top bit besides, and a robot's comes back round to 0 only on its
  16,777,215th. And 0 of the 864 objects the 29 missions place carry id 0
  (*measured*; 401 carry −1, to be given one). So the sweep frees every reservation. The sweep runs before
  `Problems<n>` reads `dFreeMindNumber`, and it runs for the player's clan too:
  after loading, `iron3d.dll` starts every clan's SuperAI (slot 5, through
  `0x100392d0`) with 1 for the local player's clan and 2 for the others
  (`0x100a2750`–`0x100a2760`), and the takt runs while that word is non-zero
  (`ai.dll:0x100017d0`).
  - **The completion drops the clan's *first* reserved entry**, whichever
    build made it (`Behavior.dll:0x1002a7c7`–`0x1002a7e5`), and does nothing if
    the takt has freed them all; an abort does the same (`0x10029966`–
    `0x10029983`). Then the bot claims a free entry. **With none free the bot
    is not made** — *"No free Mind... CreateObjectFromScheme failed"*
    (`0x1001d4a6`) — and the build is over all the same: "Construction
    Complete", and a free bot is spent (`0x1002a7f9`).
  - So what "Available CPUs" counts, the entries reading −1
    (`iron3d.dll:0x10039330`), is the minds neither a bot nor a build started
    since the clan's last takt holds.
- **What the player hears.** When the player clan has none free, the
  constructor plays `VOICE_NO_CPU` (`iron3d.dll:0x1005ee43`).
- **A refused build is dropped, not retried** — *read*. A factory's orders are
  tasks on a stack (`Behavior.dll:0x10034930`). When `Task_Construct` cannot
  find a free mind its start returns failure (`0x10029c30`); the stack logs
  "Cannot StartTask", reports the order back the same way as a finished one —
  "Reported that Order Done" (`0x10005560`) — removes it, and starts the next
  order in the queue, skipping any that fail in turn (`0x10034a30`). Nothing in
  the factory waits for a mind to come free: a new order has to come from the
  player or the clan's AI. The mind is the first of four things the start
  refuses — a scheme that will not open, a chassis too big or of no known size,
  and for a paid bot a part not researched are the others, and none of them is
  ore or power ([36-factory.md](36-factory.md#what-the-start-refuses--read)) —
  and each is dropped the same way.
- **When the refusal is seen** — *read*. An order to the end of a factory's
  queue starts at once only if it is then the only task (`0x100178c0`); an
  order to the start, or replacing, always starts at once. A start that fails
  makes `MBehaviour::MakeNewOrder` (`0x10004280`) take its "Incorrect Order
  parameter" way out and return 0, and `AddOrder` (`0x10004a90`) returns that.
  An order queued behind another returns 1 and fails later, when it reaches the
  top. The player's factory panel orders by replacing (`iron3d.dll:0x10087181`).
- **Where the AI's builds come from** — *measured*. All 9 `ORDER_BUILDING_CONSTRUCT`
  orders in the 58 scripts sit in a `PBM_ROBOT_NEEDED_Start` handler, one per
  script. Each gives the order to the end of a factory's queue. It sets
  `fn8(ST_SOLVED)` behind a comparison of `fn15`'s result with 1 (`op5`, 8 of
  them) or with 0 (`op1`, `c1m3e`). The two opcodes are the relation table's
  own — `op5` is `!=` and `op1` is `==` (`ai.dll:0x1001211a`–`0x1001218b`,
  [15-behaviour.md](15-behaviour.md#values-one-type-into-another--read)) — so
  both guards read the same way: **the problem is marked solved when the order
  was not taken**.
- **What the order names** — *read*, and *measured*. Not a design the script
  chose: a `SELECT_*`, which the clan's design store turns into one of the
  files in `UNITS\UNITS\AI\` — drawn among the designs **whose every part the
  clan's own research tree has researched**, 7 to 44 of the 59 warriors over
  the nine scripts
  ([15-behaviour.md](15-behaviour.md#what-each-clan-may-build--measured)).
- **What `fn15` answers** — *read*. Its handler (`ai.dll:0x10008054`, the
  table's fifteenth slot) gives the order through the unit's `AddOrder` and
  leaves 1 in the interpreter's result (`+0x50`) when `AddOrder` returns
  non-zero, 0 when it returns 0, and 5 when no object answers the id
  (`0x10008376`). A build by name with no candidate design gives no order at
  all and leaves 0 (`0x10008692`).
- **A build the AI cannot place is dropped too** — *read*, and *measured*, and
  the opposite of what this page derived before. The executor writes a call's
  result slot into the call's destination (`0x100122e5`), so `dT3` is `fn15`'s
  answer; the guard above then reads *refused* and the handler does
  `fn8(ST_SOLVED)` and returns. **All 9** of them do: a build the factory would
  not take **ends the problem as solved**, and nothing in the handler orders
  again. The earlier reading here — that the problem stays unsolved and is
  re-ordered on the next plan — had the comparison's polarity backwards.
- **8 of the 9 do not even try without a mind** — *measured*. `Problems0`
  opens with `dFreeMindNumber = fn49()` in **all 9** scripts, at node 0, and
  eight of the nine `PBM_ROBOT_NEEDED_Start` handlers open with
  `if dFreeMindNumber <= 0` → `fn8(ST_SOLVED)`, `return`. Only `c1m3e` orders
  without looking. So the usual path is not a refusal at all: the clan drops
  the problem before the factory ever hears of it.
- **What re-raises it is the want, not the build.** The 58 scripts raise
  `PBM_ROBOT_NEEDED` 108 times, from 13 scripts and 13 handler names that each
  want a robot for something — `PBM_BUILDING_CAPTURE_Start`,
  `PBM_ATTACK_UNIT_Start`, `All_Defence`, `PBM_N_OPTIMAL_TRANSPORT_Start`,
  `Problems0` itself. Because the refused problem was marked **solved** rather
  than left standing, function 2's duplicate test (`0x10004c50`, same code,
  same *p1* and *p2*) no longer blocks it, and the next want raises it afresh.
  That was *derived* here from what the nine sites need, and is now *read*:
  `fn8(ST_SOLVED)` retires the record — `0x10005710` calls `0x10005010`, which
  zeroes the code and both parameters the test compares, and only then writes
  the state ([15-behaviour.md](15-behaviour.md#what-ends-a-problem--read-and-measured)).
  So the answer to *retry, drop or queue* is **drop** at every level: the
  factory drops the task, the handler drops the problem, and the clan comes
  back only when something wants a robot again. `ai.dll:0x10007fd0`, named here
  before, is only a helper in the handlers' code that evaluates one argument.
- **A build that is taken holds its problem until the factory is idle** —
  *read*, and *measured*. All 9 handlers go on to attach the factory as the
  problem's critical unit, set `ST_SOLVING` and file `ACTION_NOTHING_DOING` on
  it. The clan's takt tests that action at its head: true when the factory is
  there and its order list is empty, or headed by order 1, 18 or 19
  (`ai.dll:0x10005230`–`0x1000526a`). So the takt after a bot is made the
  problem is retired, the factory is let go, a building taking no order for it
  (`0x10003ea3`), and the want is raised afresh and drawn again in that same takt: **one build
  of a type at a time a clan** — the raise makes no second problem for the same
  type while one stands — **and the next begun within a takt of the last**. A factory
  captured or destroyed under a build is a critical unit lost, which ends the
  problem the same way. And a want heavier than the one that raised the
  problem takes it over, its `SELECT_*` with it.

So a clan with 5 minds can have at most 5 bots alive, and its factories stop
until one is lost. Buildings take no mind. A build under way holds a mind only
until the clan's next takt: after it, the figure reads one more, a second
factory may start on that mind, and whichever bot finishes last without a free
one is not made.

*Measured:* across all 101 shipped clans no clan is placed with more robots
than its minds, two sit exactly at the limit, and counting every owned object
instead, 18 would exceed it. A robot placed past the count would not be made
(*derived*, from the placement's claim above).

## Construction — *read*

The player gives the order from the factory screen, and the bot leaves by the
factory's creation vertex: [36-factory.md](36-factory.md#production--read).

`M_Task_Construct::OnBehaviourTakt` (`Behavior.dll:0x1002a4f0`) is the factory
building a bot, and it has the same three budgets as research — ore, power and
time — with one difference in how ore is pulled.

- **Time** accrues as plain `dt`; **power** as `KPD × Use_Power × dt`.
- **A paid bot's time budget is 5 seconds**, whatever the bot: the start
  routine (`0x10029ba0`) sets it before anything else and only a free bot
  changes it. Ore and power, from the bot's technology, set the pace.
- **Ore** is requested each tick as

  ```
  f        = ore collected / ore cost
  k        = 0.2 below 20% collected;  f from 20% to 80%;  3 above 80%
  request  = (ore cost − ore collected) × k × KPD × 0.2 + 0.07
  ```

  so a build pulls ore slowly at first, in proportion through the middle, and
  three times harder at the end, always scaled by efficiency. The request is
  not multiplied by the tick's length.
- Once power is fully collected it calls `SetPowerUsage(0)` and stops drawing;
  once ore is, it withdraws its request.
- It **completes when all three are collected**, then decrements the
  factory's own `FreeBotNum` if it is above zero (`0x1002a7f9`).
- Until then its **progress is `min(time, ore, power)` as fractions, capped at
  1**, logged as "Construction in progress".

**What a free bot is spared** — *read*, at `0x10029f13`. While the factory's
`FreeBotNum` is above zero a build logs "Begin to constructing free bot" and
costs **no ore and 1 power**, in place of its technology's price. It is not
quicker: its time budget comes from a table of factory size against chassis
size (`0x1002a000`), in seconds —

| factory | tiny | small | medium | large |
|---|---|---|---|---|
| small | 30 | 60 | — | — |
| medium | 20 | 35 | 60 | — |
| large | 10 | 20 | 40 | 60 |

— and 20 for anything else. The mission's `FreeConstructionTime` plays no part.
It is spared one thing more: **its technology**. A paid bot is refused for any
part its clan's tree has not researched (`0x1002a385`, "Failed to create … due
to technology"), and the free branch returns before the tree is read
([36-factory.md](36-factory.md#what-the-start-refuses--read)). The ore and
power a paid bot costs are summed in that same walk of its parts, each part's
two build figures whether it is researched or not.

**Sizes are letters in names** — *read*, and *measured*. A chassis's third
character is its size (`t` 1, `l` and `h` 2, `m` 3, `b` 4) and a building's
fourth (`l` 2, `m` 3, `b` 4, `e` 5), read at `0x10029e10` and `0x1000cee0`. A
factory refuses a chassis bigger than itself — "Robot SizedType not match" —
and one whose letter is none of those (`0x10029eef`). The
letters agree with the model codes in the labels: `R_T_` chassis are `T-`,
`R_L_` `S-`, `R_M_` `M-`, `R_B_` `L-`, on all 299 that carry one, and `fr_l_`,
`fr_m_`, `fr_b_`, `fr_e_` buildings are -17, -30, -47 and -67. So a small
factory builds tiny and small chassis, a medium one adds medium, and a large
one every size.

## What the HUD shows — *read*

In strategic control the top right carries two bars, **Ore** and **Energy**,
each with a percentage beside it. The labels are string ids 5092 and 5093 in
`iron3d.dll`'s own string table, the panel is built at `0x1006d290`, drawn at
`0x1006d510`, and updated at `0x1006d8f0`, which asks the player clan's
distributor for its totals — `0x1001ac40`, `return self + 0x30` — and computes:

```
Ore     = ore held in the clan's mines and storages / 4500
Energy  = (power available − power demanded) / power available, summed over every clan
```

each clamped to 0..1 and shown as a whole percentage.

- **4500 is one full mine plus one full storage** — `Mine_MaxOre` 500 plus
  `Storage_MaxOre` 4000 — so **a lone full mine reads 500 / 4500 = 11%**.
  A mine that is full and not being drawn from sits there, which is the "a
  mine gives 11% constantly" the game shows. A full storage alone reads 89%;
  both full read 100%. (The scale is *read*; that it equals the two
  capacities is *measured*.)
- **Energy is a share of the whole map's power**, not a fill level. The
  denominator sums every clan's available power, so owning one generator of
  three equal ones, with nothing outstanding to recharge, reads 33%. Demand
  still to be met is subtracted first, so it dips while buildings charge. The
  missions place between 0 and 5 generators, most often one or two, so what
  one generator is worth depends on the map.
- **Confirmed in play on The Convoy** (`CAMPAIGN.03/Mission.02`), where the
  game showed Energy 33%. The map places three generators, all `gener01.dat`,
  one each for the player, `Enm1` and `Enm2` — a third of the map's power
  (*measured*). The Ore 11% on the same screen is consistent but not provable
  from the file: the player starts with no mine there — the two mines belong
  to `Enm1` and a neutral clan, both empty — so it is a mine taken or built
  and left to fill to 500.
- **The totals are each clan's last step's, as they stand** (*derived*, and
  *seen*). The block at `+0x30` is what the distribution step wrote, and the
  step totals `Transfer_Power_Out × dt` over its own `dt`, 192 to 255 ms
  ([How often](#how-often-and-where-it-settles--read-with-a-derived-settle-point)),
  so two clans with equal generators do not read a steady half: a step of
  192 ms against one of 255 gives 43%, the reverse 57%. *Seen* on *The Silver
  Eye* (`CAMPAIGN.03/Mission.01`), in "Let's Play - Parkan: Iron Strategy,
  Part 5" (PfAg6zSe-yM): with the player holding one of the map's two
  `gener01.dat` and the enemy the other, the row reads 52% at 4:46, 47% at
  6:05, 51% at 6:25, 54% at 7:15 and 53% at 7:25. Function 3 answers the same
  totals for its own clan, available less demanded
  ([15-behaviour.md](15-behaviour.md#what-the-functions-do)).
- **How the HUD reaches the distributor**, every link read. `iron3d.dll`
  keeps a 0x68-byte record per clan from `world + 0x724`, and its `+0x50` is
  the object `ai.dll`'s `CreateSuperAI` returns (stored at
  `iron3d.dll:0x100391d9`). That SuperAI is 0x8b0 bytes with its vtable at
  `ai.dll:0x100341b8`, and embeds a clan-brain object at `+0x7c` which, while
  the SuperAI is being built, calls `CreateDistributor` — `ai.dll` imports it
  from `Behavior.dll` — and keeps the result at its own `+0x3bc`
  (`ai.dll:0x1000637d`). The HUD calls SuperAI slot 11, `0x10001fc0`, which
  returns `[self + 0x438]` — that same pointer, `0x7c + 0x3bc` — and then
  the distributor's slot 9, `return self + 0x30`, the block the distribution
  step writes.
- The numbers do not jump: each displayed value steps by one point toward its
  target when **more than** 0.05 s has passed since the last step
  (`iron3d.dll:0x1006da2f`, `fcomp` against the float 0.05 at `0x100e50a4`),
  tested once a drawn frame. At 60 frames a second three frames make 50 ms,
  which does not pass, so a step comes every fourth frame: 15 points a second
  (*derived*). A bar whose value is 0 flashes on a half-second timer.
  *Seen*, on *The Field Base* as command mode opens: Energy reads 5% at
  178.5 s, 28% at 180, 50% at 181.5, 74% at 183 and 97% at 184.5, 15 points a
  second.

## Mission 03's economy, tick by tick — *derived*

*The Field Base* (`CAMPAIGN.00/Mission.03`) is where the game teaches the
economy. The hero captures a Small Generator and a Small Bunker, a builder puts
a Small Mine on the lode, a transport carries its ore to the Small Storage, and
the Large Factory builds warbots from it. This section puts the pieces above
together into one model and checks it against a 960 × 720 recording of the
mission. The model predicts every build in the recording to within a second.
The mission's script and timeline are
[34-progression.md](34-progression.md)'s; placing and building the mine is
[32-builder.md](32-builder.md)'s.

### What the mission gives — *measured*

| object | Type | clan | profile (by Type) | efficiency | ore |
|---|---|---|---|---:|---|
| `gener01.dat`, Small Generator (`fr_l_gener`) | `0x80000002` | Ntrl | `prof_generator`: power out **10** | 1 | — |
| `sbunk01.dat`, Small Bunker (`fr_l_bunker`) | `0x80010000`, a generator Type | Ntrl | `prof_bunker`: power out **0.07**, use 1 | 1 | — |
| `sstore01.dat`, Small Storage (`fr_l_store`) | `0x80000008` | Plr | `prof_storage`: off-board **1**, use 1 | 1 | holds 0 of 4,000 |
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

### What `prebuild` does — *read*, and *seen*

`iron3d.dll` reads the mission's `prebuild` object (`0x1004ddc9`) and loads each
of its values into the warbot designer's recent projects, the five 0x7c-byte
slots from `+0xb674` that [36-factory.md](36-factory.md#projects--read-and-measured)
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

### A mine digs to 500, and then a draw does not empty it — *read*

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
([31-packages.md](31-packages.md#mineral-lodes--read-and-measured)).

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
  - both of the recording's transport loads are 2,000 (below);
  - the Ore bar holds at 11% through the loading, with no dip.

**Which order runs first on a built mine** (*read*). Order 10 comes first, and is
**started**, not queued; the sphere's order 18 is put on top of it, and the mine's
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
[36-factory.md](36-factory.md#what-a-factory-going-up-takes--read)).

### Ore reaches the factory at one a second from each holder — *read*

**Each distribution step** (`0x10019e80`, every 192–255 ms, with `dt` in seconds):

- **A mine or a storage offers** `min(held, dt × KPD × Transfer_Ore_OffBoard)`
  (`0x1001a8c6`). That is **1 a second** on a small mine and on a small storage.
- **Every other building asks** for its ore property's maximum less what it
  now holds (`0x1001a1af`). When that is under 0.01 it asks for nothing and the
  property is set straight to its maximum, from no holder (`0x1001a26b`): the
  last hundredth of a research, whose request is all that is missing.
- **The ore is shared out** as the step's two-tier formula above.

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
([16-research.md](16-research.md#how-often-a-buildings-takt-runs--read)), so two
or three fall in a step, and the ones with nothing to take ask again for what
they asked before. The request has no dt in it, so the pace does not turn on how
often they come.

### A transport's round — *read*, and *seen*

The rules are [32-builder.md](32-builder.md#transporting-ore--read-and-measured)'s.
With the mine full as above:

| step | time |
|---|---|
| loading, 100 a second into 2,000 of room, and the mine's 1 a second | 19.8 s |
| the walk to the storage: from the mine's loading place to the storage's unloading place, 380.3 m apart on a mine built square on the lode, by a way 411 to 438 m long, at rest at both ends | 22.0 to 25.3 s |
| unloading, 100 a second while the storage has room | 20 s |
| the walk back | the same |

**The walk is not a straight line at top speed** (*read*, and *measured* on
openparkan's engine, whose walker is
[24-motion.md](24-motion.md#a-legs-points-and-their-times--read)'s). This table once
timed it as the 429 m from the **lode** to the storage's **origin** at the transport's
23.98 m/s, at least 18 s; at 380.3 m it would be 15.9 s. But each place is a vertex
of its building's hall way, ground-level, and the way to it runs in from the
building's first exit along the hall way's links: on the Small Mine from vertex 4
by 5 to the loading place 3, 11.6 and 34.1 m; on the Small Warehouse from vertex 0
by 3 and 1 to the unloading place 2, 13.9, 14.8 and 16.7 m (*measured* over
`fortif.rlb`'s `fr_l_mine` and `fr_l_store`; neither link has a door). A walk starts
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
  done ([24-motion.md](24-motion.md#a-legs-points-and-their-times--read)'s 0.7 s of
  rest points, and the takt).

*Seen*, re-timed a frame at a time (the times here once came from samples 2 s apart):
- **The Ore bar** (held ore over 4,500) fills from its right, its edge moving 6.7
  to 6.9 px a second, 100 ore a second. Fitted, the first unloading runs **304.9
  to 325.0 s**, 2,000 into the empty storage, and the second **395.6 to 415.7 s**,
  filling it.
- **The transport's mark on the satellite map**, north up at 0.193 px a metre across
  and 0.199 down ([31-packages.md](31-packages.md#seen-in-a-recording)), sampled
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
  348.0), which the hall way's own vertices re-time below.
  Going out it stops there half a second.
- **The round** is **90.7 s** from one unloading's start to the next and **70.6 s**
  from the end of the first to the start of the second, against 71.5 s and 51.5 s
  for two straight walks at top speed.

**Against the engine.** openparkan's transport takes **87.1 to 88.0 s** and **67.1 to
67.9 s** (two runs, `mission_03s_transport_round_takes_the_recordings_time`): the
read accounts for all but 3 to 4 s of the round. The walks are what was missing: about
24 s to the storage and 26.5 s back in the recording, taking the loading to end a
second before the mark leaves the mine as the unloading does at the storage, against
the engine's 22.0 to 25.3. ~~The rest is in the second approach to the mine, 8 s from
its first exit to its loading place where the first took 4.5 s and the engine takes 4
to 4.5.~~ The second approach is not slower in the hall way. Its 8 s was timed from
further out (below).

**The two approaches to the mine are one approach** (*seen* 2026-12-15, re-timed ten
frames a second against the hall way's own vertices). Two things about the map set the
precision:

- **The map moves a mark a pixel at a time**, 5 m, and at a walk's speed about
  twice a second, so every time below is good to about half a second. *Corrected* 2026-12-23: a
  step is 7.8 m, 1/256 of the map's side, and the map is drawn every frame, so the frame of a step
  times the body across that line to 1/30 s (below, "The map is drawn every frame").
- **The mine's hall way shows on it.** It runs straight from the exit, vertex 4, by
  vertex 5, 11.6 m on and 2.2 px, to the loading place, 34.1 m and 6.6 px further,
  under the icon's blade. Both links run along the building's own x, which is east on
  a mine built unturned.

| | first approach | second approach |
|---|---|---|
| comes in | from the east, round the building's north side, under its icon from 250.5 to 252.7 s | from the warehouse, in the open, at 4 px a second (about 20 m/s) to 342.0 s |
| the last 20 m before the exit | not timed: under the icon | **2.3 s**: (746, 306) at 342.0 s to (750, 306) at 344.3 |
| stands at the exit, (750, 306) | 253.9 to 255.1 s | 344.3 to 346.5 s |
| stands a pixel pair on, (752, 306) | 255.2 to 257.1 s | 346.6 to 348.3 s |
| under the blade | by 258.7 s | by 349.6 s |
| **exit to place** | **4.8 s** | **5.3 s** |

The earlier "8 s from its first exit" started at 342.0 s, when the mark was 4 px,
about 20 m, short of the exit and slowing. The first approach's last 20 m ran under the
icon, so its slowing was counted on the land. From the exit, the two take the same time
to within that half second. Nothing else stood in the way: the nearest other mark was 20 px east of
the mine and moving north, away from it.

The storage's approaches are the same shape. The first stands at its exit 2.8 s (298.6
to 301.4 s) and is under the icon 4.9 s after reaching it. The second slows and stands
about 2 s some 26 m short (387.6 to 389.6 s, read again at ten frames a second on 2026-12-18,
where the first reading had 1.9 s, 20 m and 387.3 to 389.2 s; by the lines it crosses, 1.5 s still
at 20 to 22 m, 2026-12-23, below), then 1.5 s at the exit, and is in
4.0 s after reaching it.

**The engine already does this** (`mission_03s_transport_stands_at_each_first_exit_and_walks_the_hall_way_in_the_recordings_time`).

| | the mine | the storage |
|---|---|---|
| the last 20 m before the exit | 2.2 s | 1.2 s |
| within 4 m of the exit, turning on the spot | 3.2 s | 2.75 s |
| from the exit to the place | 5.1 s | 5.4 s |

The engine stands at the exit alone, where the recording's mark stands again a pixel
pair on, and the sums agree. Since 2026-12-18, with its Wizard sampling a state step ahead
and its round run on its task's takt ([below](#a-transports-round--read-and-seen)), it
comes to rest about 3 m short of the exit and takes the vertex at speed, so the test now
takes the exit as the first time within 4 m, a map pixel's reach: 2.2 and 1.1 s over the
last 20 m, 2.6 s within 4 m, and 5.3 and 5.5 s from the exit to the place's work starting.
Nothing read is missing at the exits:
- no link of either hall way carries a gate (`fortif.rlb`: the tails of the mine's
  4–5 and 5–3 and of the storage's 0–3, 3–1 and 1–2 are all −1);
- a walker waits on a vertex another unit has booked only in an escape
  ([24-motion.md](24-motion.md#a-leg-inside-a-building-and-its-doors--read-and-measured)).

~~What is left of the round's 3 to 4 s is in the walks across the land.~~ Only part of it
is, and that part is one stand; the rest is at the places (below).

**The round, leg by leg** (*seen* 2026-12-15, and *measured on openparkan's engine*). The
mark was tracked ten frames a second, as the blob of the map's mark colour that is not in
the median of its stretch, and the engine's transport a frame at a time. Its world place
was carried onto the map by the two places, which give 0.1948 px a metre across and 0.1831
down for the marks and put both first exits within 0.7 px of where the mark stands at them.
Every time below is when the mark, or the engine's carried point, first or last lies within
2 px, about 10 m, of a place or an exit. Each is good to about a quarter of a second, so a
leg to about a third.

| | the recording | the engine |
|---|---|---|
| place to its exit, going out | 2.6, 2.7, 2.9 s | 2.3 to 3.0 s |
| exit to exit, the land, to the storage | 13.5 s; 14.3 s with a stand of about 2 s 26 m short of the exit (387.6 to 389.6 s) | 12.2, 13.6 s |
| exit to exit, the land, to the mine | 14.6 s | 13.8, 14.5 s |
| exit to its place, coming in | 4.3 and 5.3 s at the storage, 5.7 at the mine | 4.9 to 5.5 s |
| at the storage's place | 24.0, 23.6 s | 22.2 s |
| at the mine's place | 23.0, 22.5 s | 22.1, 22.1 s |
| the round, place to place | 91.0 s (303.0 to 394.0) | 87.1 s |

- **The land.** Between columns of the map, from x 745 px to 698, which leaves out both
  exits, the walks to the storage take 12.4 and 13.2 s against the engine's 11.2 and 12.5,
  and the walk to the mine 12.2 s against 11.7 and 12.6. With the one stand left out, the
  land is the engine's to within 0.6 s a crossing, which is twice the map's resolution at
  most, and no turn, ramp or speed of its own shows. The stand was seen before
  ([above](#a-transports-round--read-and-seen)); what stood in the way is not seen.
- **The places.** The recording stands longer at both: 1.4 to 1.8 s at the storage and 0.4
  to 0.9 s at the mine. At the storage the Ore bar separates it. The mark settles on its
  last pixel 0.9 s (304.0 s) and 0.8 to 1.0 s (394.6 to 394.8 s) before the bar starts to
  fill. The engine's transport starts to unload within a frame of coming to rest: it comes
  into the place at 11.7 m/s and stops 1.9 m past it. On leaving, the bar ends 1.5 to 2.0 s and
  0.5 to 1.4 s before the mark moves, against 0.5 to 0.75 s from the end to the first move on
  the engine, where the mark's first pixel is up to 5 m of travel.

So of the round's 3.9 s, about 2 s is the stand at the places, mostly before the unloading
starts. About 1.9 s is the one stand short of the storage's exit. ~~What makes the game's
transport stand at its place before it unloads is not established.~~ The test above pins the
land, 12 to 15.5 s a crossing.

**What holds it at its place is its task's takt** (*read* 2026-12-18). A unit's task runs only
when its unit's timer fires. The unit takt (`Behavior.dll:0x10005110`, `MBehaviour` slot 56)
tests the timer `+0x938` first (`0x10005148`) and, when it has not run out, goes straight to the
walker's own (`0x100052c5`); only past it does it run the task stack's takt (`0x10034a30`, called
at `0x10005228` and `0x1000526d`), which runs the head task's. The timer is 448 ms and up to 448
more, drawn again as it fires ([24-motion.md](24-motion.md#a-legs-points-and-their-times--read)).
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
the body stopping to the Ore bar starting (*derived*), against the recording's 0.8 to 1.0 s from
the mark settling on its last 5 m pixel, which a body slowing onto its place reaches before it is
still. Leaving is the same takt: the one that empties or fills sends it off.

**The engine** (2026-12-18) runs a transport's round at its unit's full takt alone, moving 100 a
second of the time since the last; it ran it every frame. With the Wizard's samples a step ahead
([24-motion.md](24-motion.md#how-the-ai-drives-a-machine--read-and-measured)) its body comes to
rest 1.4 m off each place, its walker is seen done 0.27 to 0.5 s later, and the bar starts 1.0
and 1.3 s after the body stops, where it started within a frame. It leaves 0.77 s after the
unloading ends. Its round is **87.6 s** place to place and **67.1 s** from one unloading's end to
the next's start (`mission_03s_transport_round_takes_the_recordings_time`), walking 24.4 s to the
mine and 22.5 s to the storage. The approaches, the exit now the first time within 4 m of it, a
map pixel's reach: the last 20 m before the mine's exit take 2.2 s, it is within 4 m of each exit
2.6 s, and the place's work starts 5.3 s after the mine's exit and 5.5 s after the storage's. Of
the round's 3.4 s short of the recording, the stand short of the storage's exit is about 2 and is
not the place's.

**The stand short of the storage is no unit in the way, and no way the engine's search draws**
(*seen* and *measured* 2026-12-18). The map was read again ten frames a second from 380 to 393 s,
every blob of the marks' colour that is not on the icons followed, five of them. The transport's
comes from the mine at (730, 305) and stands on (699.5, 319.5) from 387.6 to 389.6 s, then on
(695.5, 322.4), the exit, from 390.6 to 392.2: so it stands about 26 m short, 4 px across and
2.9 down. The nearest other mark is 56 m south of it, at (701.8, 329.5), which comes down from the
north-east ahead of the transport at about 5 m/s and is itself still from 388.6 s; the rest are
more than 90 m off, two east of the mine moving north and one under the storage's icon. Nothing
on the map comes within 50 m of the transport while it stands.

On the engine, the round played with twelve draws of the walker's search
(`walk_seed` set afresh after the mine stands, *measured* by a test of this round's that is not
kept): of its 24 walks to the storage, 12 of them from the mine, none comes to rest for half a second or more between 4 and
40 m of the storage's exit. Each stands only on leaving a place, 45 to 47 m from the exit, and
0.5 to 1.0 s within 3.2 m of it, where it rests at the exit's approach, 3 m beyond it. So the
stand is no corner a drawn way turns at. What holds the game's transport 26 m short of the exit,
once in three crossings, is not established, and the round's other 1.4 to 1.5 s are still not placed.

**Where the stand is, on the engine's map** (*measured* 2026-12-18). Carried onto the world by the
two first exits, which put the map at 0.1927 px a metre across and 0.1790 down, the stand at
(699.5, 319.5) is (681.9, 867.6), 26.3 m from the storage's exit at (661.1, 851.4), and the other
mark's place at 388.6 s is (693.8, 811.7). The stand lies on a whole walkable areal, 597, a thin
triangle between (678.4, 861.6), (690.1, 873.3) and (623.8, 873.3), beside areal 67, which the
storage's ring breaks. The engine's three walks to the storage on the round's own draw pass it
1.5 to 9.1 m off at 20 to 24 m/s: the first two turn onto their last straight into the exit's
approach at about (693, 862), 34 m out, slowing from 24 to 22 m/s, and the third at about (680,
865), 23 m out, beside the stand; none stands before the approach. So the stand is where the walk
leaves the open land for the areals about the storage's ring, where the game's local path runs
its contour and the engine walks the triangles
([24-motion.md](24-motion.md#the-local-path--read)); that it is the contour's doing is
*inferred*, not established.

**Since 2026-12-18** the engine measures a broken areal's pieces from the corners the game traces
them by ([24-motion.md](24-motion.md#which-points-a-sub-areal-keeps-and-where-its-centre-falls--read-and-measured)),
and the round's walks are 397.8 m to the mine and 397.1 m to the storage, where they were 401.7
and 403.1, in 24.1 and 22.3 s: the round is **86.5 s** place to place and 66.3 s from one
unloading's end to the next's start (`mission_03s_transport_round_takes_the_recordings_time`),
4.5 s short of the recording's 91.0, where it was 3.4. The approaches are as they were, 2.5 and
2.7 s within 4 m of each exit.

**The contour's walk holds nothing there** (*measured on openparkan's engine* 2026-12-20). With
the local path run as read ([24-motion.md](24-motion.md#the-local-path--read)) and a whole
areal's centre the one the map's load leaves
([24-motion.md](24-motion.md#which-points-a-sub-areal-keeps-and-where-its-centre-falls--read-and-measured)),
the round's walks are 401.3 m to the mine and 400.2 m to the storage, in 24.5 and 22.7 s, and the
round **87.8 s** place to place and 67.4 s from one unloading's end to the next's start
(`mission_03s_transport_round_takes_the_recordings_time`), 3.2 s short of the recording's.
Played 300 s on each of eight draws of the walker's search, 24 walks to the storage, 16 of them
from the mine, the transport never stands 0.3 s or more under 1 m/s between 4 and 40 m of the
exit (a test of this round's that is not kept). On each of eight draws the way the search plans
in from the open land puts its waypoint on areal 76's edge into areal 67, at (683.9, 859.3) or
(688.9, 857.1), 8 m from the recording's stand, and then the exit's approach in areal 67's piece
at (663.1, 853.5); the line between them clears the ring, so the generator queues nothing on it.
So the contour walk, as read and with the engine's stand-ins, does not hold the transport there.
Left: what the global path queues about a step into a broken areal besides its waypoint, which
the engine does not follow (`Behavior.dll:0x10036f6f` on; for a step out of a sub-areal, a point
either side of the edge, `0x10037dea`–`0x100381d5`), and whether the game's local path runs on
that leg at all, which the areal map's answer for the waypoint, on the edge two areals share,
decides.

**What holds it is the way through the sliver at the corner, as read** (*read*, *seen* and
*measured on openparkan's engine* 2026-12-20). Three things were read since
([24-motion.md](24-motion.md#the-global-path--read-and-measured)): a step queues no point on the
edge it crosses but one 0.2 m and more back into the areal it leaves and one 0.5 m and more on
into the next, each with its own areal, so the local path runs on every leg inside an areal; and
no point of a walker's leg is due less than 0.2 s after the one before
(`Behavior.dll:0x1003b12b`–`0x1003b13a`, whatever the leg's length), while the trajectory is grown
to three points at a time on the walker's takt, 448 to 896 ms apart. The recording's stand lies in
areal 597, the sliver 11.7 m deep between areal 76 and the storage's areal 67, 6.9 m from the
corner where the three meet, (678.4, 861.6). A way in through 597 crosses two edges within a few
metres of that corner, at angles of 20° and 37° to the walk, and queues four points round it:
on one of the engine's draws (680.7, 863.6), (680.2, 864.1), (677.7, 862.0) and (677.5, 861.3),
0.7 to 3.2 m apart. They are due 0.2 s apart, 0.8 s for what the body covers in 0.17 at 24 m/s;
it reaches the last of them early, its trajectory has nothing past it, and it stands where it is
until the next takt cuts the leg to the exit's approach.

- *Seen*: the stand is the body's, not the map's. Read ten frames a second from 383 to 394 s,
  every other mark on the map moves through 387.5–389.5 s, a warbot of the player's that came down
  the same road 9 s ahead of the transport and stops 47 to 50 m south of it at about 389 s among
  them, while the transport's holds on (699.5, 319.5). Before it, it moves 13.5 m in the half
  second to 387.5 s; after, 10.6 m in the half second to 390.0 s.
- *Measured on the engine*: of 400 draws of the search from the mine's loading place to the
  storage's unloading place, 50 run through 597. Of the first walks to the storage on 100 draws,
  6 are planned through 597, and 1 of the 6 stands, dead still at (677.9, 862.2), 20.0 m from the
  exit, from 32.65 to 33.35 s: its Wizard runs dry at 32.60 s and is given the leg to the approach
  at the next takt, 32.75 s. The other 5 pass at 4.7 to 8.4 m/s at their slowest. ~~Carried onto the map, 0.1927 px a metre across and 0.179 down, with its
  mark redrawn twice a second, that stand holds the mark on pixel (699, 320) for 1.0 to 1.5 s,
  where the recording's holds 2.0 s on (699.5, 319.5).~~ (The map is redrawn every frame, below.) On four draws of the whole round, 12 walks
  to the storage, and on 6 first walks planned elsewhere, none stands (the tests of this round's are
  not kept: which draw takes 597 moves with every draw the play takes before it).
- *Measured*: with the points either side of each edge the round's walks are 405.7 m to the mine
  and 405.1 m to the storage, in 24.95 and 23.28 s, and the round **88.4 s** place to place and
  68.4 s from one unloading's end to the next's start
  (`mission_03s_transport_round_takes_the_recordings_time`); over four draws of the search, three
  rounds each, 87.5 to 90.2 s, 88.5 on the mean, against the recording's 91.0.

So the stand is the read's, in its place on the map.

**How often, and how long** (*measured on openparkan's engine*, and *read*, 2026-12-20, the
bookings as read since the same day,
[24-motion.md](24-motion.md#the-local-path--read)). Of the first walks to the storage on 400 draws,
43 are planned through 597, and 3 of the 43 stand dead still at the corner, 0.73, 0.98 and 0.73 s at
(677.9, 862.2), (678.5, 862.4) and (679.7, 863.0), 20.0 to 21.9 m from the exit~~; each holds the mark
on one map pixel for 1.5 s at the longest of ten phases of the map's redraw, where the recording's
holds 2.0 s, one redraw of the twice-a-second map more~~ (below). The other 40 pass at 4.3 m/s and more at
their slowest, and two that stand 0.2 s at (641.6, 830.4) do so on the storage's vertex 1, inside
the hall way. The first of those draws stands as it did before the bookings were put in.

**A clan mate's booking does not hold it** (*read* and *seen*). A walker waits wherever a unit of
its clan holds a vertex among its next two places or the run of hall-way places after them
(`Behavior.dll:0x10040f90`), and the transport's run at the stand is the storage's exit 0 and
vertices 3, 1 and 2. The storage's hall way is three pieces that do not meet: {0, 3, 1, 2}, {4 … 15},
and {28 … 41} with the south-west exits 39, 40 and 41 (`fortif.rlb`'s links), so only a unit that
came in by exit 0 could hold that run. Swept four frames a second from 300 to 395 s, no mark but the
transport's goes to exit 0; the warbot passes it 40 m east, and the two blobs at the icon's foot,
(681, 343) and (687.5, 343) at 342 to 346 s and 358 to 362 s, are by the south-west exits.

~~Not established: the half second to a second the recording's stand lasts past the engine's longest
on the map, which one redraw of it covers; how often the game's way goes through 597, the engine's
draws not being the game's `rand()`, where one recorded crossing in three stood and 3 of 400 of the
engine's first walks do; and the round's other 2 s, which the stand at the places once held
([above](#a-transports-round--read-and-seen)).~~ — taken up 2026-12-23:

**The map is drawn every frame, and the stand is about 1.5 s at the corner itself** (*seen*
2026-12-23). The mark moves a whole step at a time because its place is held to 1/256 of the
map's 1,996.1 m, 7.797 m, and not because the map waits: so the frame in which it steps times the
body across that line to 1/30 s. By the lines the transport crosses x 682.5 at 387.47 s and
x 674.5 at 389.70 s, y about 861.5 all the while: **2.23 s for 8 m, at the corner (678.4, 861.6)
where areals 76, 597 and 67 meet**, 20 to 22 m from the exit, ~~26 m out at (681.9, 867.6)~~. Its slowing
in and its start out take their share, and it is still from about 387.9 to between 389.2 and
389.4 s. The recording's picture is not frozen there: every frame differs from the last.
Two of the recording's crossings go to the storage, the third to the mine, so it is one of two
that stood, ~~one in three~~.

The engine's way through 597, (862, 947), (805, 934), (681, 864), (680, 864), (678, 862),
(678, 861), (663, 854), crosses the lines before the corner at the recording's times to 0.1 s:
the way is the recording's. *Measured on openparkan's engine*, 600 walks planned through 597, half
at 60 frames a second and half at 20: 54 stand at the corner, 9%, each once for the 0.75 s its
Wizard holds a machine with nothing to follow, and the longest takes 1.72 s over the 8 m. The
recording's 1.5 s are as long as two such holds (*inferred*, no other cause being found). **What keeps the walker from handing over for a second one is
not established.** Read again and found as the engine has them: the unit's two timers and that both
call the walker's takt (`Behavior.dll:0x10005110`, `0x10005300`), the hand-over, the leg cutter,
which cuts a walker's leg only every 7,777 m (`0x1003a60f`–`0x1003a625`), and the bookings.
It is left there (2026-12-23, by the player's word): 0.75 s at one corner, on about one trip in a hundred
of the engine's, 13.0% through 597 and 9% of those standing, and the walk with the stand in it takes no
longer than the one without.

**How often the game's own draws take 597** (*measured* 2026-12-23). The game draws with the C
run-time's `rand()`: its state × 214,013 + 2,531,011, bits 16 to 30, over 32,767. Of 20,000
searches from the mine's place to the storage's, 2,591 go through 597 with that generator, **13.0%**,
and 2,553, 12.8%, with the engine's own; the commonest way comes 14,073 and 14,020 times, the
recorded crossing's other way 2,094 and 2,082. So the engine's generator does not lean the search,
and one of two crossings through 597 is a chance of about 24%.

**The rest of the round is spread over it, and inside the engine's own spread** (*seen* and
*measured* 2026-12-23). Cut at two lines of the map between the places, columns 504.5 and 460.5:

| | recorded, s | engine, median of 298 rounds, s |
|---|---:|---:|
| to the storage | 21.60 and 21.60 | 20.40 |
| at the storage | 23.13 and 22.60 | 22.65 |
| to the mine | 22.94 | 22.48 |
| at the mine | 23.33 | 22.75 |
| round | 91.0 | 88.5 |

The walk with the stand in it takes no longer than the one without, so the stand is not part of the
difference. Both fills of the Ore bar last 20.1 s, 2,000 at 100 a second, so the recording's clock
is the engine's; its state clock too, which went by 2 ms and holds the transport's step of 250 whole
([24-motion.md](24-motion.md#the-state-clock-is-a-single--read-measured-and-heard)). The recorded pieces
fall at the 91st, 91st, 93rd, 42nd, 79th and 97th
percentile of the engine's, and 90% of the engine's rounds are under 91.0 s; leaving out the 24
with a long way round, 5 of 274 reach it. So no one piece holds the 2.5 s: the recording's
transport is a little slower than the engine's nearly everywhere. One place where it is slower than
nearly all is its first corner, (862, 947), 1.33 s between two columns against 0.67 to 1.18 over
238 of the engine's walks.

**The walker's takt spends its tries as read** (*read* 2026-12-23,
[24-motion.md](24-motion.md#a-legs-points-and-their-times--read)): the engine did not, which costs a
walk through a corner a point now and then, and moves the round by nothing that can be measured: a
median of 88.49 s against 88.57 before.

### The ore a place moves by itself — *read*

Beside the transport's own task, the building's place tick
(`Behavior.dll:0x100189c7`, every 64 to 128 ms, `dt` the time since the last
in seconds, `0x10018b0e`) moves ore of its own accord for the occupants of a
mine's loading place and a storage's unloading place
([27-ownership.md](27-ownership.md#the-places--read-and-measured)). An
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
  `Transfer_Ore_OnBoard` ([the id table](#how-ore-reaches-a-consumer--read-after-two-corrections)).
- **The divisor is the place's occupant count.** Each counted occupant gets
  `dt / n` of that rate (`0x10019588`, `0x100196d4`, `0x10019746`), `n` being
  every object standing in the place (`0x10019493`), counted or not.
- **What `0x208` is.** It is the behaviour's `+0xa64` (the getter's table,
  `0x1000aa2c`). The constructor clears it (`0x10003c60`); the behaviour's
  message 7 (`0x10005a83` → slot 64, `0x10006250`) sets it for argument 2 and
  clears it for 0 and 1, reloading the SuperAI as it does ("Switch from Mirror
  to Behaviour", `0x10008c70`). ~~Nothing else writes it.~~ One other site does, the
  network synchroniser's `SetState` (`0x10009e70`), and the binary names it `bMirror`
  ([27-ownership.md](27-ownership.md#teleport-in-0x8000--read)). Message 7 is the one
  [13-control.md](13-control.md#control-message-7-says-who-simulates-the-object--read)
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
  is on buildings alone ([above](#efficiency-is-a-buildings-size)), and the
  sum `0x100198e0` makes over none is 0.
- **A builder in a storage's unloading place** is given the storage's
  efficiency times 1 a second.

In Mission 03 that is 1 ore a second into the transport while it loads at the
mine, so it fills its 2,000 in 19.8 s rather than 20 (*derived*); the
recording's 20-second rises on the Ore bar cannot tell the two apart.

### Power — *read*, and *measured*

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
  ([What the HUD shows](#what-the-hud-shows--read)). With the batteries full,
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
  - four dips to 47–55%, each lasting 3.3–4 s (below).

### A warbot from the Large Factory — *read*, and *measured*

- **Cost.** A build of *SSW-X Warrior* is priced as 125.6 ore and 72.7 power
  ([38-designs.md](38-designs.md#the-price--read)). The ore is divided by the
  Large Factory's efficiency of 5, giving **25.12**. The time budget is 5 s.
- **Power** comes in at `KPD × Use_Power` = 20 a second, so it is collected
  in **3.6 s** and then stops.
- **Ore** sets the pace:
  - **25.1 s** with the mine alone;
  - **12.6 s** once the storage holds ore.

### Against the recording — *seen*

The recording is sampled every 2 s on the resource rows and every 5 s on the
panel. Each build's power collection shows as an Energy dip toward 50%, so the
dips time the builds. The first build starts when batch is clicked. Each later
one starts as the bot before it is finished, because batch production gives the
file again on the frame the factory is idle
([36-factory.md](36-factory.md#production--read)).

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

## Against what the game looked like

The HUD shows ore and power as percentages, a mine gives about 11%, a
transport turret carries ore from the mine to a warehouse, one power plant
holds about 33%, a factory builds far slower when both are low, and
construction slows research.

- **Transport from mine to warehouse** — confirmed by the game's own tutorial
  (strings 103, 104). A mine also supplies consumers directly, at its
  efficiency times an off-board rate of 1; a warehouse adds a second outlet and
  a buffer a transport keeps full.
- **Slower when low** — *read*, for both the factory and research. Power and
  ore accrue in proportion to efficiency, and progress is the smallest of the
  three completion fractions, so whichever resource is short sets the pace.
  Power reaches it through the building's batteries: efficiency falls once they
  drop below a few percent.
- **Construction slowing research** — *read*, when the clan is short for long
  enough. Every building's batteries get the same fraction of what they lack,
  `Available / Total`, and a working factory adds its own lack to `Total`. A
  small research centre slows once its batteries fall under 4.7%; with a surplus the
  fraction is 1 and building costs research no power. It costs ore: the factory and
  the centre share each holder's one a second by what they ask for, and on The Convoy,
  one mine holding, a medium centre's 0.93 ore a second falls to 0.72 while the factory
  builds warbots (*seen*, [16-research.md](16-research.md#against-the-recordings--seen)).
- **A mine ≈ 11%** — *read*, and exact. The ore bar divides held ore by 4500,
  one full mine plus one full storage, and a full mine holds 500: 11.1%.
- **One power plant ≈ 33%** — *read*, and confirmed on The Convoy. The energy
  bar is the clan's net power over the power of every clan on the map, and
  that map has three equal generators, one of them the player's. On a map
  with two it would read 50%, with one 100%. The earlier guess here, that it
  came from a component averaging three inputs, is withdrawn.
- **A cap on bots, after which factories stop** — *read*, and exact. It is the
  clan's mind count from the mission, 2 to 17, shown as "Available CPUs"; a bot
  alive holds one, a build under way until the clan's next takt, and losing a
  bot gives it back.

## Not established

- ~~Whether a clan's AI re-orders a build that was refused for want of a
  mind.~~ It does not: **it drops it**, and the guess this line rested on was
  backwards. `op5` is `!=`, not equality, so all 9 handlers mark the problem
  `ST_SOLVED` when `fn15` does not answer 1; and 8 of the 9 never order at all
  without a free mind, because they open on `if dFreeMindNumber <= 0`. The
  problem comes back only when one of the 108 raises in the corpus wants a
  robot again ([The bot
  limit](#the-bot-limit-is-the-clans-mind-count--read-and-measured)).
- ~~**Why a problem marked solved does not block the next raise of its want**,
  the raise's duplicate test matching on code and two parameters alone — and
  what ends the problem of a build the factory did take.~~ **Read**: `fn8`
  retires the record for `ST_SOLVED`, code and parameters zeroed, before it
  writes the state; and a taken build's problem is retired by the clan's takt
  once the factory it holds has nothing doing, or is lost
  ([15-behaviour.md](15-behaviour.md#what-ends-a-problem--read-and-measured)).
- ~~**Which of Mission 03's units hold a mind, and what the factory's "Available
  CPUs" counts** as a build runs: the 4 from 221.5 s, when the finished bot
  should hold the mind its build reserved, and the five warbots built on four
  free minds.~~ **Read**, and *seen*: a build's reservation lasts only until
  the clan's next takt, whose sweep (`ai.dll:0x10006580`) frees every entry
  naming no object, and a reservation's 0 names none, so the figure is back at
  4 by 221.5 s. The builder is gone at 237.1 s, which gives its mind back: the
  panel reads 5 at 260 s, and five warbots take the five. The completion drops
  the clan's first reserved entry (`Behavior.dll:0x1002a7e5`), and a bot
  finished with none free is not made (`0x1001d4a6`)
  ([The bot limit](#the-bot-limit-is-the-clans-mind-count--read-and-measured),
  [against the recording](#against-the-recording--seen)).
- ~~**The ore an ore place moves by itself**: which way it goes, what `0x208`
  is, what the tick's divisor is.~~ **Read**: a mine's loading place gives the
  unit the smaller of the mine's `KPD × Transfer_Ore_OffBoard` and the unit's
  `Transfer_Ore_OnBoard`, 1 a second at a small mine; a storage's unloading
  place takes from a transport the smaller of its 20 and the transport's
  `KPD × 100`, which is 0, a unit having no efficiency component; a builder
  there is given to. The divisor is the place's occupant count. `0x208` is the
  behaviour's "not simulated here" word, which only message 7 with argument 2
  sets: 0 in single play
  ([The ore a place moves by itself](#the-ore-a-place-moves-by-itself--read)).
- ~~Which controllers a building's control system gathers its batteries and
  efficiency from.~~ **Read**, and *measured*: its root's slots with the
  internal parts fitted into them, so on 53 of the 76 building assemblies the
  `i_pws_f_*` parts' 8 held and 500 a second each stand in the root's 19.5 to
  20 and 50 to 52; efficiency is the root's on all 76
  ([A building's batteries](#a-buildings-batteries-are-the-parts-fitted-into-its-slots--read-and-measured)).
- ~~The random sources of the economy's two timers.~~ **Read**: the
  distribution step's is `Behavior.dll`'s own `rand()`, unseeded and shared by
  the module; the power tick's a 16-bit shift register every controller's tick
  steps ([How often](#how-often-and-where-it-settles--read-with-a-derived-settle-point)).
  ~~Still open: the `Ngi32.dll` import that seeds the register
  (`Control.dll:0x1000dc34`), and the 65 other callers of `Behavior.dll`'s
  `rand()` between two distribution steps.~~ **Read**: ordinal 52 is
  `ngiGetClocks` (`Ngi32.dll:0x100045b0`), the processor's time-stamp counter,
  called by a static initialiser as the module loads, so no two runs share a
  seed. The other callers are 111 sites in 41 functions, 15 of them on the
  timers every object's takt runs; a building's takt alone draws every 64 to 127
  ms, so on Mission 03 at least one draw per building falls between any two
  steps, a count the frame rate sets. Only the draws' spread holds from run to
  run, and one stream of the step's own keeps it
  ([What else draws on the step's stream](#what-else-draws-on-the-steps-stream--read-and-counted)).
- ~~Whether a building's parts are attached as a robot's are: the part loop
  (`Behavior.dll:0x1001cd40`) was not followed for a building, and the building
  batteries — 16 to 32 held and 1,000 to 2,000 a second on 53 of 76 assemblies —
  stand on it.~~ **Read**: they are. A placed building is made by
  `ArealMap.dll`'s copy of `CreateObjectFromScheme` and a built one by
  `Behavior.dll`'s, and both run a building through the same child loop and part
  loop as a robot (`ArealMap.dll:0x100158d6`, `Behavior.dll:0x1001da86`); the
  building's object sends the part message on to the agent it wraps
  (`Terrain.dll:0x10057b55`), whose attach is a robot's
  (`AniMesh.dll:0x10001468`)
  ([A building's batteries](#a-buildings-batteries-are-the-parts-fitted-into-its-slots--read-and-measured)).
- ~~Whether a clan whose design pick the factory refuses builds at all, and
  what the factory refuses.~~ **Read**, and *measured*: a mind, a scheme that
  will not open, a size, and a paid bot's technology — never ore or power — and
  a refused order ends the problem as solved, so the clan draws again at its
  next want. The pick is already kept to the designs the clan's tree has
  researched, and over the 9 by-name clans placed with a factory every design
  within the spread fits it, so neither the size nor the technology refuses a
  shipped clan's own pick
  ([36-factory.md](36-factory.md#what-the-start-refuses--read),
  [15-behaviour.md](15-behaviour.md#what-each-clan-may-build--measured)).
- ~~How a building's gun capacitor refills, and how the power tick spends a
  battery of capacity −1, a *Tiny Tower*'s.~~ **Read**, and *measured*: a
  building's guns are served on its own power tick from its batteries, on
  channel 4 after its efficiency, repair, shield and deflector, as a unit's are;
  and a battery below 0 is held to no store (`Control.dll:0x100229f4`), gives
  its output × its condition every second and is never drained (`0x10022a80`)
  nor written (`0x1002bb0e`), and the fill answers 1 at it (`0x1002b46f`). Every
  one shipped is −1: the 17 *Tiny Tower*s' at 1,000, beside a fitted 31,000;
  the animals' at 250; the bunkers' at 15 to 25 and the generators' at 55
  ([A battery no capacity holds](#a-battery-no-capacity-holds--read-and-measured)).
- ~~**The 13 s a recorded transport round takes** beyond two walks at full speed:
  its held speed on Tut_3's slopes and the distance between its two places are
  not measured.~~ **Measured**, and narrowed to 3 to 4 s: the places are 380.3 m
  apart, not the 429 m from the lode to the storage's origin, and a walk between them
  is not a straight line at top speed but 411 to 438 m from rest in one hall way, out
  by its first exit and in by the other's, to rest in the other, 22.0 to 25.3 s on
  openparkan's engine. Re-timed a frame at a time, the recording's round is 90.7 s
  (unloadings at 304.9 and 395.6 s), and 70.6 s from one's end to the next's start;
  the engine's is 87.1 to 88.0 and 67.1 to 67.9, and it was right as it stood.
  ~~Left: the recording's second approach to the mine, 8 s from its first exit to its
  loading place against 4.5 s on the first and 4 to 4.5 in the engine.~~ **Seen**
  2026-12-15: the same approach, timed from further out. Re-timed against the mine's
  hall way on the map (the exit, vertex 5 2.2 px on, the place 6.6 px beyond), both
  approaches stand at the exit and again a pixel pair on, and take **4.8 and 5.3 s**
  from the exit to the place, the same to one refresh of the map. The 8 s began at
  342.0 s, 20 m short of the exit, where the transport was slowing; the first
  approach's last 20 m ran under the mine's icon and was counted on the land. The
  engine takes 2.2 s over those 20 m against the recording's 2.3. It stands 3.2 s
  about the exit and is at the place 5.1 s after reaching it, and at the storage 2.75
  and 5.4 s against 4.9 and 4.0. The engine was right
  ([A transport's round](#a-transports-round--read-and-seen)).
  ~~*Left 2026-12-15*: the two walks across the land, 411 to 438 m each in the engine's 22.0
  to 25.3 s.~~ **Seen** 2026-12-15, and narrowed: the land is not where the time goes.
  Tracked ten frames a second on the map, the recording's crossings from exit to exit take
  13.5 and 14.6 s against the engine's 12.2 to 14.5. The third takes 14.3 s, with one stand
  of 1.9 s 20 m short of the storage's exit. The hall ways agree to 0.3 s. Of the round's
  3.9 s (91.0 against 87.1, place to place), about 2 s is at the places: the recording stands
  1.4 to 1.8 s longer at the storage, 0.8 to 1.0 s of it between the mark settling and the
  Ore bar starting, and 0.4 to 0.9 s longer at the mine. The engine's transport unloads within
  a frame of stopping, having come in at 11.7 m/s. ~~Left: what holds the game's transport at
  its place before the transfer begins, against the read's 0.7 s of settling and a takt timer.~~
  **Read** 2026-12-18: its task's takt, which runs only on its unit's 448 to 896 ms timer
  (`Behavior.dll:0x10005148`, the stack's takt at `0x10005228`). The takt that finds the walker
  done on the place sets the state and does nothing more (`0x1003264e`); the ore moves from the
  next, 100 a second of the time since the last (`0x1003200e`–`0x1003202d`). So 0.7 s of rest
  points, up to a timer's run and a whole one: 1.1 to 2.5 s from rest to the bar, as read. The
  engine ran the round every frame; it now runs it on the unit's full takt, and its bar starts
  1.0 and 1.3 s after its transport stops. Its round is 87.6 s against the recording's 91.0, the
  1.9 s stand short of the storage's exit still not seen
  ([A transport's round](#a-transports-round--read-and-seen)). ~~Left 2026-12-18: what holds
  the recording's transport in that stand, and where the other 1.5 s go.~~ *Narrowed*
  2026-12-18: not another unit, nor a way the search draws. Read again ten frames a second,
  the transport stands about 26 m short of the exit from 387.6 to 389.6 s with no other mark
  within 50 m, the nearest 56 m south and itself still; and twelve draws of the engine's
  search bring its transport to rest nowhere between 4 and 40 m of that exit. What holds it,
  and the other 1.5 s, are not established
  ([A transport's round](#a-transports-round--read-and-seen)). *Narrowed again* 2026-12-18, placed but
  not explained: on the engine's map the stand is (681.9, 867.6), on a whole areal beside the
  one the storage's ring breaks, where the engine's walks pass it 1.5 to 9.1 m off at 20 to 24
  m/s turning onto their last straight into the exit's approach, 23 to 34 m out: where the walk
  leaves the open land for the areals about the ring, whose contour the game's local path runs
  and the engine does not. That the contour holds it is *inferred*. With the sub-areals measured
  as read the engine's round is 86.5 s, 4.5 s short
  ([A transport's round](#a-transports-round--read-and-seen)). *Narrowed a third time*
  2026-12-20: the contour's walk is read and in the engine, and holds nothing there. The way in
  runs from a waypoint 8 m from the stand to the exit's approach clear of the ring, so the
  generator queues nothing on it, and over eight draws, 24 walks to the storage, the transport
  stands nowhere between 4 and 40 m of the exit; the round is 87.8 s, 3.2 s short. ~~Left: what
  the global path queues about a step into a broken areal besides its waypoint
  (`Behavior.dll:0x10036f6f` on, `0x10037dea`–`0x100381d5`), and whether the game runs the local
  path on that leg at all, which the areal map's answer for the waypoint decides.~~ **Read and
  seen** 2026-12-20, in its place: a step queues no point on the edge it crosses but one either
  side of it, and the local path runs on every leg inside an areal. The recording's stand is in
  areal 597, the sliver at the corner where 76, 597 and 67 meet, and a way through it queues four
  points round that corner 0.7 to 3.2 m apart, each due 0.2 s after the last
  (`0x1003b12b`–`0x1003b13a`): the body outruns them and stands until the walker's next takt. On the
  engine 6 of 100 first walks go through 597, and 1 of the 6 stands 0.73 s at 20 m out, 1.0 to 1.5 s
  on the map's pixel (699, 320) against the recording's 2.0 s on (699.5, 319.5); the round is
  88.4 s, and 87.5 to 90.2 over four draws. ~~Left: the stand's half second to a second more on the
  recording's map, how often a walk through 597 stands, and the round's other 2 s.~~ *Measured*
  2026-12-20: 43 of 400 first walks go through 597 and 3 of them stand, 0.73 to 0.98 s dead still
  at the corner, 1.5 s on one map pixel against the recording's 2.0, one redraw of the map. A clan
  mate's booking cannot hold it there: the storage's hall way is three pieces, and only a unit in by
  exit 0 could hold the transport's run, which none in the recording is. ~~Left: the half second on
  the map, how often the game's own draws take 597, and the round's other 2 s.~~ *Measured*
  2026-12-23: the map is drawn every frame, and the transport stands about 1.5 s at the corner
  itself, (678.4, 861.6), as long as two of its Wizard's holds of 0.75 s where the engine's 54 stands in 600
  walks through 597 are each one; the game's own `rand()` takes 597 on 13.0% of 20,000 searches
  against the engine's 12.8%; and the round's 2.5 s are in no one piece of it, each recorded piece
  inside the engine's spread over 298 rounds. **Left**: what holds the walker's hand-over for the
  second 0.75 s
  ([A transport's round](#a-transports-round--read-and-seen)).
- ~~When a built mine's order 10 starts: *derived* to wait behind its construction
  sphere's, while its draw is *seen* from the moment it appears~~ (queued 2026-12-13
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
  ([Which order runs first](#a-mine-digs-to-500-and-then-a-draw-does-not-empty-it--read)).
