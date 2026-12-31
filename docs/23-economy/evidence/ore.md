# Evidence: ore

What [ore.md](../ore.md) rests on, under the same headings. Most of the economy
lives in `Behavior.dll`, which logs its own arithmetic by name. The numbers of
each building live in `behpsp.res`. The missions carry three of the engine's
constants as properties, which is how the binary reading is checked against
data.

## The buildings and their figures

### The pieces

Status: *measured*.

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

**Only a mine, a factory and a research centre ever draw their `Use_Power`** (*read*).
The figure in the file reaches a building's efficiency component through one routine,
`SetPowerUsage` (`Behavior.dll:0x10019880`), and its eight callers are the construction,
the mining and the research tasks. Nothing else in `Behavior.dll` writes that property,
`0x500`: the search for the constant finds this routine and no other call. So a
warehouse's 1, a tower's 10 and a teleport's 2 stand in the file and are drawn by
nothing, and what a warehouse takes is the 0.01 every efficiency component does
([power.md](power.md#a-buildings-efficiency-is-served-first-and-alone)).

**`prof_plant` is the factory, not a power plant.** The engine's own error text
calls a factory's build node a plant — "Plant creation node destroyed" — and it
is the one building profile that constructs. The power source is **`prof_generator`**,
and apart from a debug `prof_universal` (100) and a bunker's 0.07 it is the only
profile that puts power out at all.

### The engine's constants

Status: *measured*.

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
not with the profiles. `Building_Cost` is not what a building costs: it is the
ore a builder must have aboard to set off for the site of anything but a mine, and
the building's own price is then taken from what the builder carries
([32-builder](../../32-builder/evidence.md#building-a-building)).

## How ore reaches the buildings that use it

### How ore reaches a consumer

Status: *read*.

Every ore holder, **a mine as much as a storage, feeds consumers directly**.
The distribution step
([below](#the-sharing-formula-has-two-tiers)) draws from each at **its efficiency times its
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
([below](mission-03.md#mission-03s-economy-tick-by-tick)). A transport picks the
nearest mine with a free loading place and the nearest storage, leaves a mine
part-loaded only while that mine has not yet dug its 500, and turned away by a
full storage waits by its mine's first exit
([32-builder](../../32-builder/evidence.md#transporting-ore)).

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

The ids do not follow a variable's position among the profile's floats: only
`0x1005` happens to agree with that. So the rate a holder gives at is the
off-board one, which is not 0 on a mine, and the tutorial and the code agree.

## Sharing when there is too little

### The sharing formula has two tiers

Status: *read*.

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

### Every building has the same priority

Status: *read*.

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

## What a warbot costs to build

### Construction

Status: *read*.

The player gives the order from the factory screen, and the bot leaves by the
factory's creation vertex: [36-factory](../../36-factory/evidence.md#production).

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
([36-factory](../../36-factory/evidence.md#what-the-start-refuses)). The ore and
power a paid bot costs are summed in that same walk of its parts, each part's
two build figures whether it is researched or not.

**Sizes are letters in names** — *read*, and *measured*. A chassis's third
character is its size (`t` 1, `l` and `h` 2, `m` 3, `b` 4) and a building's
fourth (`l` 2, `m` 3, `b` 4, `e` 5), read at `0x10029e0f` and `0x1000cee0`. A
factory refuses a chassis bigger than itself — "Robot SizedType not match" —
and one whose letter is none of those (`0x10029eef`). The
letters agree with the model codes in the labels: `R_T_` chassis are `T-`,
`R_L_` `S-`, `R_M_` `M-`, `R_B_` `L-`, on all 299 that carry one, and `fr_l_`,
`fr_m_`, `fr_b_`, `fr_e_` buildings are -17, -30, -47 and -67. So a small
factory builds tiny and small chassis, a medium one adds medium, and a large
one every size.

## What research costs

### Research

Status: *read*.

`M_Task_Research::OnBehaviourTakt` (`Behavior.dll:0x1002f730`) runs on the
building's takt, every 64 to 127 ms
([16-research](../../16-research/evidence.md#how-often-a-buildings-takt-runs)), and so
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
  ([16-research](../../16-research/evidence.md#the-ore-a-centre-takes)). *Seen* 2026-12-13
  on The Convoy: 0.467 at a small centre, 1.37 at a medium one
  ([16-research](../../16-research/evidence.md#against-the-recordings)). `KPD` is logged
  by that name: Russian *КПД*, efficiency.
- **`KPD` is the building's efficiency**
  ([power.md](power.md#efficiency-is-a-buildings-size)). `0x100198e0` totals property
  `0xe00` over one list of the building's components; `0x10019880`, the
  `SetPowerUsage` call, writes property `0x500` on each of them.

### The four grants a mission gives a building

Status: *read*, and *measured*.

Every placed object carries `FreeBotNum`, `FreeTechnoNum`,
`FreeConstructionTime` and `FreeResearchTime` ([04-missions.md](../../04-missions.md)).
`MBehaviour` registers them as property kinds 7 to 10 and its setter
(`Behavior.dll:0x1000b470`, slot 2 of the interface at `+4`) writes kind 7 to
`[self + 0x9e8]`, 8 to `+0x9f0`, 9 to `+0x9ec` and 10 to `+0x9f4`. **`self`
there is the `+4` sub-object** — the setter reaches the object's own vtable
through `[self − 4]` — so each field is four bytes further into the
`MBehaviour` than the switch makes it look:

| property | field | read by | before a mission sets it |
|---|---|---|---|
| `FreeBotNum` | `+0x9ec` | construction: "Begin to constructing free bot" while above zero, and decremented when a build completes | 1 on a factory, else 0 |
| `FreeConstructionTime` | `+0x9f0` | nothing found | 5 |
| `FreeTechnoNum` | `+0x9f4` | research: free while above zero, and decremented | 0 |
| `FreeResearchTime` | `+0x9f8` | research: `fTimeCost` of every research (`0x1002f942`) | 2 |

The defaults are the constructor's (`0x10003a3c`), but for a factory's 1, which it is given as it
comes into the world (`0x1000888c`). So a factory that no mission places, one a builder puts up or
an upgrade makes, has its first bot free
([04-missions](../../04-missions.md#what-each-property-does)). Read against them without
the offset, the table would put the research time into the free-technology
counter and the construction time into the free-bot counter.

The missions agree with the table (*measured*). `FreeBotNum` is
non-zero on 27 objects, **all factories**; `FreeTechnoNum` on one, **a
research centre** — the enhanced one in `CAMPAIGN.00/Mission.04`, with 5.
`FreeConstructionTime` leaves 5 on 10 objects, every one a factory that grants
bots, and `FreeResearchTime` leaves 2 only on that same research centre, for 5
([16-research](../../16-research/evidence.md#mission-04s-tree)). So a
research takes at least two seconds on every map but one, and what sets its
pace is ore and power: the ore fraction grows by what one takt in each
distribution step takes, `KPD × Use_Ore × dt` at the most, over the ore cost, and
the power fraction by `KPD × Use_Power × dt` every takt.

`FreeConstructionTime`, by its values, is meant for the free bots, but no
instruction reads `+0x9f0` — a search by displacement, with its control in
[04-missions](../../04-missions.md#what-each-property-does).

## How many bots a clan can have

### The bot limit is the clan's mind count

Status: *read*, and *measured*.

What caps a clan's army is not a factory setting but its **minds** — "Available
CPUs" in the game's own interface (`iron3d.dll` string 3067).

- **Where the number comes from.** The word after a clan's research-tree path
  in `data.tma`, 2 to 17 ([04-missions.md](../../04-missions.md)). `iron3d.dll`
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
  ([36-factory](../../36-factory/evidence.md#mission-02)).
- **A unit the hero's Enter captures holds none** — *read*. The Enter case calls
  the behaviour's slot 39, `Capture` (`iron3d.dll:0x1007202a`), which for a unit
  changes its clan, SuperAI and areal map and writes no mind
  (`Behavior.dll:0x10009051`–`0x100090a0`). So of Mission 04's three — the hero
  and `tut4_f1` placed, the HQ taken by Enter — the HQ is the one that holds
  none, and 3 minds leave the recording's one free
  ([34-progression](../../34-progression/evidence/missions.md#mission-04-teleport-end-to-end)).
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
- **What the player hears** (*read*) is `VOICE_NO_CPU`, and it answers no order. The
  game loop asks for it on every pass, and plays it when all of this holds
  (`iron3d.dll:0x1005ee43` and the tests before it):
  - the mode on top is 3, 4 or 5 and the commander's column is on page 5, *Factory*;
  - no factory of the player's clan is at work, and none has been for over a second by
    the passes made with the page open (`0x100878b0`). At work is a current order of
    12, or a batch with a free mind to go on with; a batch held up for want of one
    counts as idle;
  - the clan has no free mind;
  - the view is the command camera's, state 2, which modes 3 and 4 set and mode 5, the
    factory's own screen, does not ([40-command-mode](../../40-command-mode/evidence.md)).

  It is played once, and again only after one of the first three has failed. The string
  has no other user in `iron3d.dll`. **No refused order leads to it**: the panel's two
  start buttons send nothing without a free mind (`0x100986fb`), the walk that restarts a
  batch asks for one first (`0x100874b0`), and the way out of an order the factory did
  refuse clears the file and the batch word and plays nothing (`0x1008718c`).

So a clan with 5 minds can have at most 5 bots alive, and its factories stop
until one is lost. Buildings take no mind. A build under way holds a mind only
until the clan's next takt: after it, the figure reads one more, a second
factory may start on that mind, and whichever bot finishes last without a free
one is not made.

*Measured:* across all 101 shipped clans no clan is placed with more robots
than its minds, two sit exactly at the limit, and counting every owned object
instead, 18 would exceed it. A robot placed past the count would not be made
(*derived*, from the placement's claim above).

### A refused build is dropped

Status: *read*.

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
  ore or power ([36-factory](../../36-factory/evidence.md#what-the-start-refuses)) —
  and each is dropped the same way.
- **When the refusal is seen** — *read*. An order to the end of a factory's
  queue starts at once only if it is then the only task (`0x100178c0`); an
  order to the start, or replacing, always starts at once. A start that fails
  makes `MBehaviour::MakeNewOrder` (`0x10004280`) take its "Incorrect Order
  parameter" way out and return 0, and `AddOrder` (`0x10004a90`) returns that.
  An order queued behind another returns 1 and fails later, when it reaches the
  top. The player's factory panel orders by replacing (`iron3d.dll:0x10087181`).

### Where an AI clan's builds come from

Status: *read*, and *measured*.

- **Where the AI's builds come from** — *measured*. All 9 `ORDER_BUILDING_CONSTRUCT`
  orders in the 58 scripts sit in a `PBM_ROBOT_NEEDED_Start` handler, one per
  script. Each gives the order to the end of a factory's queue. It sets
  `fn8(ST_SOLVED)` behind a comparison of `fn15`'s result with 1 (`op5`, 8 of
  them) or with 0 (`op1`, `c1m3e`). The two opcodes are the relation table's
  own — `op5` is `!=` and `op1` is `==` (`ai.dll:0x1001211a`–`0x1001218b`,
  [15-behaviour](../../15-behaviour/evidence/functions.md#values-one-type-into-another)) — so
  both guards read the same way: **the problem is marked solved when the order
  was not taken**.
- **What the order names** — *read*, and *measured*. Not a design the script
  chose: a `SELECT_*`, which the clan's design store turns into one of the
  files in `UNITS\UNITS\AI\` — drawn among the designs **whose every part the
  clan's own research tree has researched**, 7 to 44 of the 59 warriors over
  the nine scripts
  ([15-behaviour](../../15-behaviour/evidence/designs.md#what-each-clan-may-build)).
- **What `fn15` answers** — *read*. Its handler (`ai.dll:0x10008054`, the
  table's fifteenth slot) gives the order through the unit's `AddOrder` and
  leaves 1 in the interpreter's result (`+0x50`) when `AddOrder` returns
  non-zero, 0 when it returns 0, and 5 when no object answers the id
  (`0x10008376`). A build by name with no candidate design gives no order at
  all and leaves 0 (`0x10008692`).
- **A build the AI cannot place is dropped too** — *read*, and *measured*. The
  executor writes a call's
  result slot into the call's destination (`0x100122e5`), so `dT3` is `fn15`'s
  answer; the guard above then reads *refused* and the handler does
  `fn8(ST_SOLVED)` and returns. **All 9** of them do: a build the factory would
  not take **ends the problem as solved**, and nothing in the handler orders
  again.
- **8 of the 9 do not even try without a mind** — *measured*. `Problems0`
  opens with `dFreeMindNumber = fn49()` in **all 9** scripts, at node 0, and
  eight of the nine `PBM_ROBOT_NEEDED_Start` handlers open with
  `if dFreeMindNumber <= 0` → `fn8(ST_SOLVED)`, `return`. Only `c1m3e` orders
  without looking. So the usual path is not a refusal at all: the clan drops
  the problem before the factory ever hears of it.
- **What re-raises it is the want, not the build** (*measured*). The 58 scripts raise
  `PBM_ROBOT_NEEDED` 108 times, from 13 scripts and 13 handler names that each
  want a robot for something — `PBM_BUILDING_CAPTURE_Start`,
  `PBM_ATTACK_UNIT_Start`, `All_Defence`, `PBM_N_OPTIMAL_TRANSPORT_Start`,
  `Problems0` itself. Because the refused problem was marked **solved** rather
  than left standing, function 2's duplicate test (`0x10004c50`, same code,
  same *p1* and *p2*) no longer blocks it, and the next want raises it afresh
  (*read*): `fn8(ST_SOLVED)` retires the record — `0x10005710` calls `0x10005010`, which
  zeroes the code and both parameters the test compares, and only then writes
  the state ([15-behaviour](../../15-behaviour/evidence/planner.md#what-ends-a-problem)).
  So the answer to *retry, drop or queue* is **drop** at every level: the
  factory drops the task, the handler drops the problem, and the clan comes
  back only when something wants a robot again. `ai.dll:0x10007fd0` is only a
  helper in the handlers' code that evaluates one argument.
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

## What the HUD shows

Status: *read*.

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
  ([How often](power.md#how-often-and-where-it-settles)),
  so two clans with equal generators do not read a steady half: a step of
  192 ms against one of 255 gives 43%, the reverse 57%. *Seen* on *The Silver
  Eye* (`CAMPAIGN.03/Mission.01`), in "Let's Play - Parkan: Iron Strategy,
  Part 5" (PfAg6zSe-yM): with the player holding one of the map's two
  `gener01.dat` and the enemy the other, the row reads 52% at 4:46, 47% at
  6:05, 51% at 6:25, 54% at 7:15 and 53% at 7:25. Function 3 answers the same
  totals for its own clan, available less demanded
  ([15-behaviour](../../15-behaviour/evidence/functions.md#what-the-functions-do)).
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

## What it comes to in play

### Against what the game looked like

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
  builds warbots (*seen*, [16-research](../../16-research/evidence.md#against-the-recordings)).
- **A mine ≈ 11%** — *read*, and exact. The ore bar divides held ore by 4500,
  one full mine plus one full storage, and a full mine holds 500: 11.1%.
- **One power plant ≈ 33%** — *read*, and confirmed on The Convoy. The energy
  bar is the clan's net power over the power of every clan on the map, and
  that map has three equal generators, one of them the player's. On a map
  with two it would read 50%, with one 100%.
- **A cap on bots, after which factories stop** — *read*, and exact. It is the
  clan's mind count from the mission, 2 to 17, shown as "Available CPUs"; a bot
  alive holds one, a build under way until the clan's next takt, and losing a
  bot gives it back.
