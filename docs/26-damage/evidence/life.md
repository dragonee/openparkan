# Evidence: hit points, armour and repair

What [life.md](../life.md) rests on, under the same headings. Addresses with no module are
`Control.dll`'s, or those of the module named just before them.

## Hit points

Status: *read*, and *measured*.

Each node of a model has a life, built from its `.ndp` record
([07-objects](../../07-objects/evidence/files.md#ndp-is-a-damage-table-one-record-per-node)):

- **Maximum** = the `.ndp` hit points × the object's **volume scale** (its three
  scales multiplied, `+0x548`, `0x10009ee0`) × the **level ratio** (`+0x660`,
  [below](#the-difficulty-ratio)). Changing either scale rescales every node's life and maximum in
  proportion (`0x10009f90`). The volume scale is 1 on every unit and building,
  which are built from their `.dat` with the placement's matrix alone, and the
  placement's scale cubed on **vegetation and rock**, which are not
  ([below](#vegetation-and-rock-carry-node-life)).
- **Damage** lowers a node's life, clamped at 0 (`0x10010f30`). A part's
  *condition* — the `0x100` bit on component values — is `life / max`.
- **A node at 0 is destroyed.** A node that is destroyed, or steps up a damage
  stage, destroys its child nodes (`0x10011130`). If it is node 0 or carries
  node flag bit 1 (a *vital* node,
  [wrecks.md](wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw)), the object's owner word (`+0x550`) becomes `0xfffe`
  (`0x10011098`) and **the object dies** — unless its agent kind (`+0x50`, the
  kind `LoadControlSystem` is given) is 3, which is only marked (`0x100110ab`).
  A radar never detects an object whose word reads `0xfffe`
  ([25-sensors](../../25-sensors/evidence.md#a-scan-is-a-sphere-a-falloff-and-three-tests)),
  and **so does everything else that walks the world**: the word is the one
  thing the whole interface asks before it uses an object, in 37 places in
  `iron3d.dll` alone
  ([27-ownership](../../27-ownership/evidence.md#the-37-compares-in-iron3ddll)).
  The word is also **one-way**: the interface's own setter refuses to write it
  and refuses to write anything over it (`Control.dll:0x1000f1f0`), so a wreck
  cannot be given back to a clan.
- **Agent kind 3 is a building** — *read*. An agent with a parent takes the
  parent's kind (`AniMesh.dll:0x10003174`, `IGameObject` slot 11) instead of
  one from its `objects.rlb` tag; a building's agent is loaded by
  `Terrain.dll`'s `CBuilding` — the object `LoadBuilding` makes for a `FORT`
  record — with the building as its parent (`Terrain.dll:0x10055e95`), and
  the building's slot 11 returns 3 (`0x10057da0`). The same agent build gives a
  kind-3 agent a hall-way graph and a collision manager of its own
  (`AniMesh.dll:0x10003488`).
- **Damage stages.** A node with *N* stages — its mesh blocks in a row that
  have a level-0 slot, block 0 included — is in stage
  `N − ceil(N × life / max)`; each step up plays the node's `.exp` explosion
  (`0x10011220`). Which block that draws, and what happens at the last stage,
  is in [wrecks.md](wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw).

What the shipped tables give node 0 (*measured*):

| | node 0 hit points |
|---|---|
| chassis `r_t_*`, tiny | 90–120 |
| chassis `r_l_*`, small | 190–450, and one of 83,000 |
| chassis `r_h_*`, the hero's and two target dummies' | 380–1,400 |
| chassis `r_m_*`, medium | 480–1,100 |
| chassis `r_b_*`, large | 1,500–4,500, and two of 10,000 and 80,000 |
| guns (`guns.rlb`, one node) | 120 small and medium, 500 big, up to 3,000 |
| internal parts (`intsys.rlb`, `o_*`) | 1 |
| bunkers, research centres, towers | 40,000–100,000 |
| bridges | 120,000–200,000 |
| mines, plants, stores, Outposts, generators, the medium `mtp` | 1 on node 0; parts 40,000–500,000 |

## Trees and stones

### Vegetation and rock carry node life

Status: *read*, and *measured*.

A tree and a stone are agents like any other, and they take damage.

`iron3d.dll` builds a placed tree or stone by handing
`World3D`'s `AddNewObjectToGame` the `objects.rlb` library, the record name and
the **type 10** (`0x100a4331`–`0x100a4334`,
[04-missions.md](../../04-missions.md#the-scale)). The agent that comes out is built
by the same code as a robot's (`AniMesh.dll:0x10003100`–`0x100033d1`): the
`STAT` tag makes its collision kind 10 (`0x100031be`), it is given the
sub-object at `+0x6f4` that only kinds 3, 4 and 10 get
(`0x100031cf`–`0x100031e4`), and then — before any
branch on the kind — its **control system is loaded**
(`0x100032e7`, `Control.dll!LoadControlSystem`) and its **`ILifeSystem`,
interface `0x16`, is queried out of it and kept at `+0x160` (`0x1000330d`).
Only the later branch, `kind − 3` then `− 1` (`0x100033d1`), is a building's or
a unit's alone. So a tree gets the whole of [Hit points](#hit-points).

The life loader says so itself. Its last act is to write the object's total
maximum to `+0x58c` and `+0x590` and a **threshold** to `+0x594`: the total
times **0.3 for an agent of kind 10**, times **0.2 for anything else**
(`0x1000fa82`–`0x1000faaf`, the two constants written once by
`0x100063c5`/`0x100063cf`). A branch on kind 10 inside the life loader is
reachable only if scenery has a life system. What the threshold does is the
wreck's burn ([Burning](#burning)). A tree is given the longer fuse.

Nothing else treats scenery apart: its agent kind is 10, not 3, so node 0's
death **kills and deletes** it rather than leaving a shell.

### What the shipped trees and stones are given

Status: *measured*, and *read*.

All **81** `STAT` records in `objects.rlb` name a `.ndp` and a
`.ctl`; the tables hold **123 node rows**, none of them 0.

| | records | nodes | hit points | explosion |
|---|---:|---:|---|---|
| stones `s_stone_*` | 14 | 1 each | 500,000 or 1,000,000 | `explode_stone` |
| trees `s_tree_*` | 66 | 1 to 11 | 1 (a leaf) to 1,500,000 | `explode_tree`, `explode_tree_30`, `explode_leaf` |
| `mtcheck` | 1 | 1 | 1,000,000 | `explode_rbr_l` |

`s_tree_04` is the clearest: a trunk of 3,000 with ten leaves of 1 apiece, each
leaf playing `explode_leaf`. The three `s_tree_30/31/32` are 100 hit points, so at
scale 1 a single light bullet's 150 fells one. **The control**, the same query by tag: 63 of 63
`BTLU` units and 146 of 146 `EXTO` parts name a table that reads, and **0 of 34**
`FORT` records do — so the query discriminates and the scenery's 81 are not an
artefact of it. Every scenery `.ctl` has **no components at all**: no armour,
no shield, nothing to draw power. Their `+92` is 5,000 ms on 79 of the 81, so a
felled tree lies for five seconds before it is removed.

**A round can strike it.** 74 of the 81 scenery meshes carry a level-0 triangle
a round does not pass through; on the other 7 — `s_tree_33`, `34`, `45`, `46`,
`47`, `48` and `mtcheck` — every level-0 triangle is flagged 4 or 32 and a round
flies through the whole model ([the hit test](hits.md#the-hit-test)).
Of the 71 records the shipped missions place, 66 can be struck, covering 372 of
the 401 placements.

**And a scaled tree really is tougher.** Only vegetation and rock are built at
their placement's scale ([04-missions.md](../../04-missions.md#the-scale)), and the
control system re-reads its mesh's scale on every tick and rescales every node's
life and maximum by the three factors multiplied (`0x10007ac6` → `0x10009ee0`).
216 of the 401 placed trees and stones stand at a scale other than 1, from 0.2
to 21, so the cube runs from 0.008 to 9,261: Mission 01's `s_tree_04` at 3 has a
trunk of 81,000 rather than 3,000, its `s_tree_41` at 0.4 is 64 hit points
rather than 1,000, and Mission 02's `s_stone_10` at 21 holds
**4,630,500,000**. A big rock is scenery in the arithmetic as well as the
fiction.

## What the difficulty level changes

### The difficulty ratio

Status: *read*, and *measured*.

`Iron_3D.ini` carries `[LEVEL_RATIO] EASY=0.5 MEDIUM=0.7 HARD=1.0`, and
`GAME_LEVEL` picks one: `iron3d.dll` stores the setting at `+0x150`
(`0x10028e93`) and `0x10076010` reads it, 0 `EASY`, 1 `MEDIUM`, anything else
`HARD`. The shipped file says `GAME_LEVEL=1`.

That code gives the ratio, as object property 180, to **every warrior, HQ and
hero** (`Type` `0x1008000`, `0x1010000`, `0x1020000` — the `prof_war`,
`prof_hq` and `prof_hero` profiles) **of a clan not allied with the player's**:
when the mission has loaded (`0x1007d4b0`) and when one is created after. Not
builders, transports or explorers, and never the player's own. Property 180
does three things (`0x1000e980`, `0x1002ba30`):

- scales every node's life and maximum — **enemy combat units have half the
  hit points on easy**;
- scales the fight shield's sector maximum (`+0x11c`, `0x100255c0`);
- is copied to every class-2 gun (`+0x180`), and a gun hands it to each round
  it fires (`0x1002a3fb`) — which scales **the round's damage**
  ([hits.md](hits.md#a-hit-from-the-round-to-the-node)).

The mission scripts read the same setting, as `fDifficulty`
([15-behaviour](../../15-behaviour/evidence/functions.md#fdifficulty-is-the-game-level-0-05-or-1)).

### The difficulty block every behaviour holds

Status: *read*, and *measured*.

`behpsp.res` carries five difficulty profiles, `diff_strong`, `diff_normal`,
`diff_weak`, `diff_slow` and `diff_stupid`, of seven variables each. A
behaviour keeps the block they would fill at `+0x8d4`, and **no unit is ever
given one: every behaviour holds the block's compiled defaults.**

- **The defaults** (`Behavior.dll:0x10019b90`, the block's constructor, run
  from `MBehaviour`'s at `0x10003940` on `+0x694` + `0x240`):

  | `+` | variable | default | strong | normal | weak | slow | stupid |
  |---:|---|---:|---:|---:|---:|---:|---:|
  | 0 | `Speed_MaximumFactor` | **1** | 1 | 1 | 1 | 0.7 | 1 |
  | 4 | `Router_RandomError` | 0 | 0 | 0 | 0 | 0.5 | 1 |
  | 8 | `Fire_MissAngle` | 0 | 0 | 0 | 0 | 0 | 0 |
  | `0xc` | `Fire_FreqFactor` | 1 | 2 | 1 | 0.5 | 1 | 1 |
  | `0x10` | `Decision_RepairOn` | **0.5** | 0.8 | 0.5 | 0.1 | 0.5 | 0.5 |
  | `0x14` | `Decision_RepairOff` | **1** | 0.9 | 0.8 | 0.3 | 0.8 | 0.8 |
  | `0x18` | `Decision_Dormancy` | 0 | 0 | 0 | 0 | 0 | 5 |

  The profiles' columns are *measured* (`openparkan.profiles`). The defaults
  match `diff_normal` on six of the seven, and not on `Decision_RepairOff`.
- **The one loader** is `MBehaviour` slot 25 (`0x1000a1a0`, in the vtable at
  `0x100592b4`), which opens a resource file, finds a member by name and binds it
  into one of five blocks by its kind: 1 `+0x7c0`, 2 `+0x820` (the behaviour
  profile), 3 `+0x8a0`, 4 `+0x694`, **5 `+0x8d4`** (`0x1000a2ed`–`0x1000a2fa`,
  binder `0x10019bd0`). The block is read through `0x100146a0` alone — five
  calls, the repair decision's two, the fire control's (`0x10023f9f`) and
  `SetTarget`'s two — and a raw scan of `Behavior.dll` for the displacements
  `+0x8d4` to `+0x8f0` finds only the binder's `lea` and that getter.
- **Nothing names a `diff_*` member** (*measured*, as a search with a control).
  A case-blind search of every string in the sixteen modules for `diff` finds
  seven — `fDifficulty`, `Movement_StopDifference`, `TargetDifference` and four
  log texts — and no profile's name; a byte search of every file in the install for
  `diff_` finds `behpsp.res` alone, the archive that holds them. The control is
  the same search for names that are loaded: `prof_war` is found in
  `Behavior.dll`, which loads it by name through slot 25 with kind 2
  (`0x10008ae5`), and `chas_fly` in `objects.rlb`, whose chassis records name it.
  Only `diff_*.var` carries the seven variables (*measured*, all 32 members).

So `diff_slow`'s 0.7 speed cap never applies
([24-motion](../../24-motion/evidence/driving.md#how-the-ai-asks-for-speed)), and the repair
decision reads 0.5 and 1 ([below](#what-the-ai-does-with-the-switch)).

## Armour

Status: *read*, and *measured*.

Class 27 (`i_arm`) is three numbers, kept when the part is created
(`0x1002d4b0`): a rating, a linear and a square factor. Every hit on a node
becomes (`0x10010030`)

    min(damage, linear × damage + square × damage²)

so armour takes most off small hits and nothing off a big one — a hit of
`(1 − linear) / square` or more goes through whole. The rating is handed out
as a property and plays no part in the sum; it is a weight per unit of area,
which the mass sum multiplies by every node's area (`0x1000fbac`,
[28-chassis](../../28-chassis/evidence.md#what-a-chassis-weighs)). With more than one class-27 part
the last one created wins.

| (*measured*) | rating | keeps of a small hit | goes through whole from |
|---|---|---|---|
| chassis (22) | 0 | all | — |
| `o_arm_t` | 0.125–3.75 | 85–57% | 1,822–2,713 |
| `o_arm_l` | 2–7.5 | 74–45% | 2,373–2,892 |
| `o_arm_m` | 10–22.5 | 62–34% | 2,688–3,035 |
| `o_arm_b` | 17.5–30 | 51–22% | 2,464–2,790 |

## Repair

### Repair: a unit's own repair unit, switched on and off

Status: *read*, and *measured*.

The **repair unit** a robot carries is its **repair system**, class 15
(`CICLS_REPAIRSYS`, the `i_rps` parts). The **repair mode** you toggle is that
system's switch. Both are about the unit's *own* hit points: nothing in the
code lets a repair unit mend another unit or a building
([Nobody repairs anybody else](#nobody-repairs-anybody-else)).

**It is a switch, and it ships off** — *read*, and *measured*.
- A component's state word is `+0x50`. The repair class's constructor sets it
  to 0 (`Control.dll:0x10022ae0`).
- The component record's `+0x18`, which [13-control](../../13-control/) calls "an
  index", is really the **initial state**: the parser copies it over the
  constructor's value unless it is -1 (`0x10021d86`).
  - All 64 class-15 records leave it at -1, so **every repair system starts
    switched off**.
  - Other classes do use the field: 33 on the 4 class-24 turret records, 0 on
    the 24 class-25 building records, 9 on the 2 class-29 records.
- The state values are the input layer's own `CIS_` numbers:
  - 0 is `CIS_SWITCHOFF`, `0x20` is `CIS_SWITCHON`.
  - `0x40`, `CIS_SWITCH_INV`, toggles: the class turns `0x20` into 0 and
    anything else into `0x20` (`0x10022c90`).
- **The G key toggles it** — *measured*. `hero.tbl`, `m1.tbl` and `m2.tbl` each
  bind `SCAN_G` to `CICLS_REPAIRSYS MCMD_STATE CIS_SWITCH_INV`, which
  `Command.dsc` calls `CMD_REPAIRSYS_ON`, "Repair on/off".
- **The cockpit announces it.** `iron3d.dll` reads the player's unit's first
  class-15 component and counts `0x20` as on (`0x10076e10`). When that changes
  it plays `VOICE_REPAIR_SYS_ON` or `_OFF` (`0x100a5485`).

**What it does while on** — *read* (`0x10022b20`, `0x10022bb0`).
- **Off, or on a destroyed node:** it draws nothing and repairs nothing.
- **On:** each power tick it asks for its power figure (the *idle* draw) plus
  `value 1 ×` the hit points it would restore. It restores at most
  `value 0 ×` its node's condition a second, never more than the object lacks.
- **Short of power:** after the idle draw, the charge left buys
  `charge ÷ value 1` points (`0x10022bf1`); a charge below the idle draw buys
  none, and a repair with a value 1 of 0 restores what it asked for
  (`0x10022c1c`).
- **What the object lacks** (`0x10010b10`): on a building, its whole life's
  maximum less its life; on a unit, `max − life` over the nodes whose life is
  above 0, so a destroyed node asks for nothing.
- **Where the points go:** to the object's *own* nodes, in index order
  (`0x10010ba0` on the owner, `+0x3c`), each filled to its maximum before the
  next takes any (`0x10010cd4`–`0x10010d4d`).
  - A unit's repair skips destroyed parts; a kind-3 object's restores them
    (`0x10022b00`).
- **Running cost:** left on at full health it costs only its idle figure.
  Being a class-15 part, it draws on power channel 0, served second.
- **No reach:** values 2–15 are zero on all 64 records (*measured*), so there
  is no range, no target and no radius. The catalogue agrees: all 16 `i_rps`
  entries in `objects.dlb` show a single **"Regeneration", in HP/s**.
- **What that row prints** — *read*, and *measured*. Its field, `regener`, is
  the stat panel's field 13 (`iron3d.dll:0x1006f070`), which asks the part's
  interface `0x202` slot 3 for id `0x77` on device 0 (`0x1006f62c`). That id
  is component query `0x1100` (`Control.dll:0x1002e887`): on a class-15 device
  **value 0 × its condition**, the points a second; on a class-9 fight shield
  value 1 × condition, the recharge a second; nothing on any other class
  (`0x1002c1b6`). Only the 16 `i_rps` entries use the field, and each
  `o_rps` controller's first device is its class-15 system (*measured*), so
  the row always shows the repair rate — the table below, for a new part.

### How a building brings a part back

Status: *read*.

- The repair system's constructor sets `+0x94` when its owner's agent is of
  kind 3 (`0x10022b0e`). It passes that byte both to what the object lacks
  and to the node update (`0x10022c2e`, `0x10022c79`).
- With it set, the gain loop gives every node its share, a destroyed one
  included (`0x10010d07`). Each node takes `min(its max − its life, what is
  left)` through `0x10010f30`. The loop takes that off what is left and stops
  once nothing is (`0x10010d47`–`0x10010d5c`).
- A node whose life is above 0 afterwards loses its destroyed bit, `0x10`
  (`0x1001111e`).
- The stage walk from node 0 follows at once (`0x10010d78`):
  - A node no longer destroyed that was flying, carried or brought down
    with its parent (`0x1c0`) has those bits cleared. It is handed back to
    its mesh (slot 8 with `0x101`, `0x100112e8`). A flying one's flight is
    dropped from the list first (`0x10011265`–`0x100112dc`, *read*
    2026-12-13), so it is drawn where it hangs and nowhere else. A dock's
    gain runs the same update with the same flag (`0x1000e9c2`).
  - Its stage is recomputed from its life. A stage falling from the last,
    the one that hid it, shows it again (`0x100118d8`, `0x10011920` with 1).
- So **a building rebuilds what it lost one node at a time, in index
  order**, each whole before the next gets a point. The parts a socket
  carries come after the socket, so a turret comes back before the guns on
  it.

### What a repair unit gives and what it costs

Status: *measured*, with the cost of a full repair *derived*.

| part | Regeneration, HP/s by mark | charge a point | idle draw a second |
|---|---|---|---|
| `o_rps_l` small | 11 / 13 / 15 / 17 | 0.04 | 0.08–0.11 |
| `o_rps_m` medium | 30 / 32 / 34 / 36 | 0.05 | 0.18–0.21 |
| `o_rps_b` large | 50 / 60 / 70 / 80 | 0.06 | 0.27–0.31 |
| `o_rps_f` fortification | 80 / 110 / 150 / 200 | 0.0006 → 0.0003 | 0.01 |
| a chassis's own slot (`bases.rlb`, 22) | 1 | 1 | 1 |
| a building's own (`fortif.rlb`, 26) | 100 | 0.0002 | 0.01 |

- **Who carries one:** 372 robot assemblies, all but two, carry exactly one
  `i_rps` part. The two without are the target dummies `l_targ.dat` and
  `M_targ.dat`, on chassis `R_H_01` ("Hero target") and `R_H_03`. 70 building assemblies carry
  one too; the power mast, the four ruins and the small main teleport don't.
- **A unit uses the fitted part's values.** Every chassis's controller declares its
  class-15 slot under the part's label with 1, 1, 1, and the fitted repair unit is
  re-parsed into that slot, replacing them
  ([28-chassis](../../28-chassis/evidence.md#a-fitted-part-takes-over-its-slot)).
  All 372 turreted robots fill it (*measured*).

What a full repair costs — *derived*, for a Small Wheel chassis (`r_l_03`, 2,621
hit points over 12 nodes) brought back from the edge with no part destroyed,
at full power and with the repair unit's own node intact:

| with | time | charge |
|---|---|---|
| a small MK1 repair unit | 238 s | 105 for the points + 19 idle ≈ 124, 4% of the small MK1 battery's 3,000 |
| a small MK4 | 154 s | 105 + 17 ≈ 122 |

### Nobody repairs anybody else

Status: *read*, as a search.

Everything in the shipped code that raises a node's life:

1. **The repair system**, on its own object only (`Control.dll:0x10022c87`).
2. **Setting the life fraction, property `0x31`**, through `ILifeSystem`
   slot 6 or the control system's main interface, slot 14 (`0x1000e980` →
   `0x1000e9c2`, which also restores destroyed parts). Across all twelve modules, the only callers
   that pass `0x31` are:
   - `Behavior.dll:0x1001816a`, the **dock**, on the units standing in it
     ([27-ownership](../../27-ownership/));
   - `0x1001c69b`, which fills the behaviour's **own** object to full — every
     takt while `Behavior.ini`'s `DeterminMode` is set or a demo records or
     plays back (`0x10004e1f`), and on one internal message (`0x1000934c`);
   - `Control.dll:0x1000b382`, an object property handler whose ids 0 and 1
     set invulnerability and life: a mission's own properties, on what it places
     ([04-missions](../../04-missions.md#what-each-property-does)).
3. **The other four callers of the node update** (`0x10010ba0`) all pass damage. Two are a **round's own
   loss at a shield's bubble**, in its answer to its contacts (`0x1000d0c0`): the strength of a sector
   it goes through (`0x1000d212`), and all the life it has where it stops (`0x1000d2f9`). The other
   two are the ground (`0x10012a7e`) and the **wreck's burn** (`0x10012c37`) — an object whose total life has fallen
   below the mark at `+0x594` loses 0.1 of that mark a second, from its last node
   down, and at every such update its own repair system is switched off
   (`0x10012c4e`–`0x10012c97`), so a burning object's repair never runs ([Burning](#burning)).
   The ground's loss is shared: every node gives
   up the same share of its own life, and none is destroyed until all of them
   are ([24-motion](../../24-motion/evidence/ground.md#water-and-lava-beds-kill)).
4. **A hit cannot heal**: the armoured damage is clamped at 0
   (`0x10010253`), and every one of the 144 `.exp` files does 0 or more
   (*measured*).

The orders say the same.
- **Orders 8 and 9 build the same task.** `ORDER_ROBOT_RELOAD` (8) and
  `ORDER_ROBOT_REPARE` (9) share one case in `MTaskStack::CreateTaskFromOrder`
  (`0x10033a80`, table `0x100344b0`): `M_Task_Reload`, a trip to a dock.
- **No repair-another order exists** among `varset.var`'s orders.
- **`Task_Repare` does nothing.** The behaviour-profile flag is bound with
  the other `Task_*` flags (`0x10022e20`, struct `+0x820`, `Task_Repare` at
  `+0x2c`), but nothing reads it. The struct has no direct reads, and all 17
  calls of its getter `0x10014680` read the ore and power fields at
  `+0x54`–`+0x68`.

What *can* restore someone else is a dock: a unit standing in one gains 10% of
its full hit points a second, destroyed parts included, plus 10% of its
shield, battery and ammunition (`Behavior.dll:0x10018100`, `0x10019372`,
`0x100181e0`).

## When the AI repairs

### What the AI does with the switch

Status: *read*, and *measured*.

- **Where the thresholds live.** A behaviour keeps its difficulty block at
  `+0x8d4` (bound at `Behavior.dll:0x1000a2f4` by `0x10019bd0`, read through
  `0x100146a0`); `Decision_RepairOn` is its `+0x10`, `Decision_RepairOff` its
  `+0x14`. **Every unit holds the block's defaults, 0.5 and 1**: no `diff_*`
  profile is ever loaded
  ([The difficulty block](#the-difficulty-block-every-behaviour-holds)).
- **The decision** (`0x10017c70`) reads the object's life fraction and battery
  charge, then:
  - **switches repair on** when the unit *needs service* (`0x1001c700`) — life under 0.5, or
    under 0.9 for a building, or its running gear, a turret, a gun, an engine or a radar worn
    ([27-ownership](../../27-ownership/evidence.md#the-three-tests)) — *or* its life is under
    `Decision_RepairOn`, **provided its charge is over 30%**;
  - **switches it off** when it does not need service and its life is over
    `Decision_RepairOff`, **or whenever its charge falls under 10%**.
- **How the switch is applied.** It goes through the behaviour's device
  manager (`+0x3d0`). That manager collects every class-15 component into one
  list (`0x100186b0`) and sends each `CIS_SWITCHON` or `CIS_SWITCHOFF`
  (`0x10019a80`). Its sibling sends the detection shield's camouflage on and
  off the same way (`0x10019a10`).
- **Starting any task turns repair off**, and camouflage too
  (`0x10034930`): an order that starts, an attack or a refit the unit gives itself, the
  attack a hit asks for, and the task beneath one that ended, but not an order put behind
  others ([25-sensors](../../25-sensors/evidence.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again)).
  The next decision turns repair back on if it is needed. The
  manager remembers the last state it sent (`+0xaf`) and sends nothing when
  asked for the same again, so a switch the player flipped by key in between
  is not seen by it, nor one the wreck's burn switched off: a unit that burned
  repairs again only once a task has started, the start sending off and
  clearing the latch for the next decision's on (*read* 2026-12-18; the latch
  has no other writer than the sender and its constructor,
  [13-control](../../13-control/evidence.md#critical-damage-block-entries-6-and-7)).
  openparkan keeps the device's own state apart from the latch, as read.
- **When the decision runs.**
  - A building runs it on its takt timer (`0x100054a0`).
  - A unit runs it on its takt (`0x10005110`) unless that tick sent it to a
    dock or into an attack (`0x10017d50`, `0x10017e70`).
  - The unit takt needs bit `0x10` of the behaviour's flags, which the
    behaviour's mode setter derives from its argument (`0x100067b0`). **The
    unit's `Wizard.dll` object sets it** (`0x10003890`), and taking a bot
    clears it unless its auto-driver level is 1 or 2 (`iron3d.dll:0x10074ff0`,
    [31-packages](../../31-packages/evidence/tasks.md#the-escape)). So **while the player
    drives a bot at level 0 the AI does not touch its repair switch**; at level
    1 or 2 it does. The player's hero has the bit forced off whether driven or
    let go.
  - Clans of type 3 skip the takt altogether (`0x10005070`).

| block | `Decision_RepairOn` | `Decision_RepairOff` | a unit switches on below | and off above |
|---|---|---|---|---|
| **every unit: the defaults** (*read*) | 0.5 | 1 | 50% | never, but for a flat battery |
| `diff_strong`, never loaded (*measured*) | 0.8 | 0.9 | 80% | 90% |
| `diff_normal`, `diff_slow`, `diff_stupid`, never loaded | 0.5 | 0.8 | 50% | 80% |
| `diff_weak`, never loaded | 0.1 | 0.3 | 50% (needing service overrides) | 50% |

The last two columns are *derived* from the decision's rule: no life is over 1, so a
unit's repair system, once on, stays on until its charge falls under 10% or a
task starts. A building needs service below 90% or with a turret or a gun gone, so it repairs then while
its charge allows.

### C02 M04's two Light Towers

Status: *measured*, then *derived*, and *seen*.

Everything on a tower's turret hangs on its socket, the turret's node 1 of 3,500, so the walk that
follows its loss takes the lot ([Children go with their
parent](wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw)), and a building's part
is never knocked off (`0x100102a0`): the turret, 3,506 hit points over its seven nodes; its two
guns; and the radar dish `e_gun_fs_14` on its `Base_RDR`, a class-8 part filed as a gun, 8,000 over
two nodes. The rest is the hull's 18 nodes, 290,002 on both, and the deflector `u_tow_def_m_01`,
12,001.

| tower | repairs | guns | on the turret | of the whole | kept |
|---|---:|---|---:|---:|---:|
| the plateau's `mtow02` | 110 a second | two `e_gun_fc_01` cannons, 6,000 each | 23,506 | 325,509 | 92.8% |
| the valley's `mtow01` | 80 a second | two `e_gun_fc_08` flamers, 8,000 each | 27,506 | 329,509 | 91.7% |

Both are over the 90% under which a building's life alone switches its repair on, but **a turret under
0.3 of its life, or a gun under 0.2, switches it on by itself** ([above](#what-the-ai-does-with-the-switch)). So
a tower whose turret is shot off and nothing else begins to repair at its next takt, 64 to 127 ms on, and once on it
stays on (`c02_m04s_light_towers_repair_at_once_with_their_turrets_gone_and_over_90_percent_left`). From there:
- the plateau's turret is whole again in 32 s, its first cannon at 86 s, its second at 141 s
  and its radar at 214 s;
- the valley's turret in 44 s, its first flamer at 144 s, its second at 244 s and its radar at
  344 s.
- This is how the player remembers it: "first the turret then one of the
  cannons, then another one" (reported from play, 2026-09-30).
- The turret has life again within the first second, and the component
  test asks only that it has some
  ([27-ownership](../../27-ownership/evidence.md#what-0x10033e40-refuses-on-a-tower)).
  So its pod opens the guns again almost at once.
- The decision's life is that of the whole control system, the radar dish included, and not the
  hull's 290,002 alone.
- **Against the recording** (*seen* 2026-12-18 and 2026-12-23, "Let's Play - Parkan: Iron Strategy,
  Part 4", the valley tower the hero then enters). The target panel, read every 2 s from
  1236 to 1312 s, draws the tower with its turret on its roof until 1294 s and without it
  from 1296 s to the hero's death at 1313.5 s, 17 s on; and the tower's base
  turns from green to yellow on the panel over the same stretch, its hull, node 0, falling to
  about half ([What a blast reaches](hits.md#what-a-blast-reaches)).
  - **The arc.** It is 94 rows of `ui_menu3.tex`, cut from the top a row for each
    1.06% ([35-hud](../../35-hud/evidence/target-panel.md#total-health-the-teal-arc)), and its first four are empty and
    its tip narrow, so its visible height is not its scale. Fitted row by row to the sprite at 4K,
    4.525 px a row, it is cut by 9 rows from 1288.9 s, 12 at 1290.8, 13 at 1291.3, 14 at 1293.5,
    15 at 1295.4, 16 at 1300.4, 17 at 1302.9, 18 at 1307.7, 19 at 1309.7 and 20 from 1311.9 s:
    **the tower is at about 87% as its turret goes, and at 78% by 1312 s**. *The
    control* is the hull's colour, a second account of the same life: the arc's percentage less
    18.2 × the hull's share, its 60,000 of 329,509, is 68.9 within 0.3 at each of the seven steps
    after the turret.
  - **The turret did not go alone.** `mtow01`'s turret shot off and nothing else leaves it 91.7%
    (*measured* 2026-12-18, on openparkan's engine). So
    42,500 of what is not hull was gone with
    it, the turret's 27,506, the deflector's 12,001 (*inferred* from the sum) and some 3,000.
- **So the tower repaired from 1290.8 s on, and the recording cannot show it** (*read*, *derived*
  and *measured* 2026-12-23). A building's takt runs the decision each time its timer runs
  out, whatever its order is (`Behavior.dll:0x100054d4`–`0x100054e4`), and nothing that stops it
  holds here: the tower's clan is the *Enemy*, not a neutral one (`0x10005070`); its turret is
  gone and its life under 0.9 (`0x1001c788`), either of which is enough, and its battery's arc
  full, over the 30%; it is far over the fifth under
  which it would burn; its repair unit sits on node 0, the hull, which lives; and a task's
  start, which switches it off (`0x10034976`), would do so only until the next decision, 64 to
  127 ms on, a building being refused every task a unit gives itself besides
  (`0x10017a48`–`0x10017a52`). The rate is 80
  a second *times the hull's own share* (`Control.dll:0x10021d20`–`0x10021d38`), all of it to
  node 0: on openparkan's engine, the hull brought down as the panel has it, **1,300 hit
  points in the 22.7 s**, 0.4% of the tower.
  On the panel that is one row of the arc at the most, and between two hits 0.0023 of the hull
  at the most, half a level of 255 in red less green. Over the five stretches of 0.9 to 1.75 s
  without a hit, 6.2 s in all at 60 frames a second, the repair is worth +0.006 of the hull; the
  colour drifts by −0.012, and the tower's roof beside it, *the control* for the light, by
  −0.031, up to 0.009 in a stretch no hit touches. So what is seen neither shows the repair
  nor speaks against it.
  No other building was found to set beside it: the Small Bunker of Part 6.5, on its own
  panel from 9:07 to 11:15, keeps its life arc full by eye, and its figure's turn from yellow to green is
  the daylight's, all its parts turning alike while their green stands still at 191.
  openparkan's tower does as read
  (`c02_m04s_valley_tower_repairs_its_hull_by_less_than_the_panel_shows`).
  The panel's inner ring, which reddens over the same stretch, follows the distance (green at
  330 m, red segment by segment from 184 m to 51 m), not the life.

## Burning

Status: *read*, and *measured*.

**When it starts.** On the control tick, once an object's total falls below the threshold at
`+0x594`, it goes critical. The threshold is 0.2 of the whole for anything but a tree or a stone and
0.3 for those ([Vegetation and rock](#vegetation-and-rock-carry-node-life)). An effect `+0x4f4`
starts and the mark moves to the current total; the effect `+0x4f8` stops again if it climbs back
(`0x10012b0a`–`0x10012b20`).

On a machine with more than one running-gear node the test is the gear's instead, its life fractions
summing to half their number less 1, or under
([13-control](../../13-control/evidence.md#critical-damage-block-entries-6-and-7)). The hero has
none, and takes the life test.

**How it goes.** From then on its every life update, 218.75 to 281.25 ms apart, takes a tenth of the
life it went critical at a second (`0x10012bdc`–`0x10012c37`), through the repair's own update and
whole from the **last node down** (`0x10010d87`–`0x10010e07`): each node is emptied, destroyed and
its `.exp` played before the one before it loses anything, so node 0 goes last and the word reads
`0xfffe` then. A constant tenth ends it in about ten seconds (*derived*). Every such update also
switches the object's own repair system off (`0x10012c4e`–`0x10012c97`), and only life given back
over the mark puts it out — a dock, which a building has none of
([13-control](../../13-control/evidence.md#critical-damage-block-entries-6-and-7), "The life update,
read through"). It runs on every control system but a round's.

**A generator** holds 2,464,001: under 492,800 it goes critical and **burns out** — its last part
first, its one hit point of node 0 last — about ten seconds later, whatever its repair (*derived*;
[27-ownership](../../27-ownership/evidence.md#teleport-in-0x8000) for what that does to the
teleport, *read*: it shuts it for good). No recording on hand shows one burn out: *The Last Gate*
(Part 10) was searched, a frame every 5 s, and its generator never burns. openparkan burns it so.

## Standing on a building that is hit

### What hangs on a node goes with its stage

Status: *read* 2026-12-20, and *measured*.

A unit standing on a building's face is the building's child **hung at that face's node**: the
placement removes it from its parent and adds it to the face's object at the face record's node
(`Terrain.dll:0x100262ee`, `0x10026314`;
[24-motion](../../24-motion/evidence/ground.md#finding-the-ground), step 7), which `SetParent` keeps
as the child's joint (`AniMesh.dll:0x10017560`, read back by `IGameObject` slot 16, `0x10017ea0`). A
building hands adding a child, removing one and listing them to its agent (`Terrain.dll:0x100569f0`,
`0x10056a20`, `0x10057470`). **Whenever a node's stage changes, the stage check kills every child
hung at it** (`Control.dll:0x100118ac` → `0x10011af0`): it lists the object's children (slot 6),
asks each its joint (slot 16), and for one hung at the node takes its `ILifeSystem` and calls slot
7, the kill, which hands node 0 minus the unit's whole maximum straight, with no shield and no
armour between, unless the unit is invulnerable (`0x1000eb70`; the control system's `+0x5b0`, which
this slot, entered at `+4`, reads as `+0x5ac`, `0x1000eb76`). Node 0 at 0 writes the
owner word `0xfffe` (`0x10011098`), so the unit is dead as by any hit, and the hero's record goes in
the frame's record update (`iron3d.dll:0x1007d6e0`). It runs on a rise and on a fall alike
(`0x100113b2` → `0x100118a9`), and every one of the check's eight callers lets it — the hit, the
blast, the burn, the kill, the heal and the child walk (`0x10011130`), which passes its own 1 down —
so a stage that falls as a node is given life back kills too. *The control*: `0x10011af0` has that
one caller, and a node whose stage holds skips it (`0x10011394`).

**Which pods** (*measured*, standing the hero on every pod of the install's 20 campaign missions).
Every pod in a building's interior stands on a node of 0 hit points that copies, up a chain of
status-`0xc` nodes, the stage of a hull of two stages (`o01` or `o03`, 35,000 to 100,000), so
**whoever stands on such a pod dies as the hull passes half its life**, the bunkers', towers',
plants', mines', stores' and research centres' alike; the hangar's pod stands on its hull `o01`
itself, 40,000 in two stages, the same; the medium main teleport's on `o09`, 500,000 in two stages,
at half of that node; the small generator's on `i05`, which copies an `o00` of 1 hit point, when the
generator burns out.

**Whom it takes in the missions.** Of the units the missions place on a building, C02 M03's medium
walker 28 stands on the Small Warehouse's floor `i09`, the same chain to its 40,000 hull, and the
hero starts on a Small Bunker's pod in C01 M04, C02 M03 and C04 M02. In C04 M02 the monster's
`bp_b_02` bomb, 120,000 across 45 m, takes that bunker's hull from whole to its last stage at one
blow, 138 to 142 s in on openparkan's engine: a hero left on its pod in the bunker's view goes with
it and the mission fails (`c04_m02s_monster_brings_the_bunker_down_and_its_command_view_with_it`),
and so does one walking out over the hull's own faces, node 0, the kill taking the whole maximum
however whole the hero is kept. So it can take the hero at any pod (16 of the 20 missions have one;
C00 M01, C01 M02, C02 M02 and C04 M01 have none), and in a bunker's view or at its guns, where the
hero stays on the pod ([27-ownership](../../27-ownership/evidence.md#what-the-modes-show)). It is
what killed the hero on C02 M04's valley tower pod ([What a blast
reaches](hits.md#what-a-blast-reaches)). openparkan kills so, taking a unit's joint as the node of
the face its ground contact holds
(`c02_m04s_hero_on_the_valley_towers_pod_is_killed_as_the_hull_passes_half_its_life`).

### A flyer over a building

Status: *read* and *measured* 2026-12-28.

**A flyer over a building does not go with it, unless it is down inside the building's sphere.** The
placement asks both objects for their agent's spheres, and **hangs the unit on the face's object
only where its sphere lies wholly inside that object's**: the centres no farther apart than the
radii differ (`Terrain.dll:0x100261a0`–`0x100262ae`). Otherwise it does nothing, and the unit stays
the child of what it hung on before. Run whole in an emulator on 4,000 made-up pairs, it hangs on
the 2,030 whose centres are that near and on no other; *the control*, a hero on a floor, hangs. What
follows:

- **The landscape always takes a unit back.** Its sphere is 10,000 about the world's origin
  (`0x1001b6d0`), and the farthest corner of the 33 maps lies 5,935 from it. So a flyer that comes in over a
  building from the open is the landscape's child however long it hangs there, and one that rises off a building
  is the building's, at the last node it was over inside the sphere, until the landscape is under it.
- **How low that is** (*measured* from the files' header spheres). A Small Generator's sphere is 56.9
  about a point 16.2 over its origin: a small flyer, 2.6 in radius, is hung over its middle below 70 m, C04 M02's
  monster, 27.9, below 45, and C05 M01's, 43.3, only within 13.6 m of the sphere's own centre. A bunker's is
  52.1 to 56.3 about 1.3 to 4.6 up; a factory's, 111.0 about 26.6. Of the 66 building assemblies none has its sphere
  reach more than 107.4 over its highest face, and the AI sends a flyer over a building at 115 over its top
  ([24-motion](../../24-motion/evidence/driving.md#a-flyers-walk-points)): one on its way is over them all.
- **So who goes is who is at the building**: whoever stands in it or on it, a flyer on its way in to the pod or to a
  dock among them, one just made there, and one low among its walls. A hero is hung wherever he stands: his sphere, 2.18, is
  inside the building's over the middle of every walkable face of 37 of the 38 buildings told apart by
  mesh and sphere (*measured*). The other is the Prologue's `mtp_s_n1`, whose sphere ends 1.4 under its origin, in a
  mission that is its briefing alone. A big robot's stands out near the edge: the L-2f's, 12.26, over up to 18% of
  a bunker's walkable ground, 21% of a generator's and 27% of a tower's, and there it stays the landscape's if it
  came from there.
- **The recordings show no case either way.** `exp_frt.wav` is the sound of a building's node taking a stage, or of
  a radar's or a deflector's on one, and nothing else's: two of the 923 effects play it, for 516 nodes of
  `fortif.rlb` and 46 of `parts.rlb`. It is heard to 250 m. Matched against the sound of all 19 recordings it stands out three times, all in
  "Part 6" (-yNnsqudMzw): 13:54.33 and 24:42.04, the Small Bunker's hull with the hero in it, and 40:17.14, a part of
  the same bunker with him at its guns and no mark of his radar within 60 m of it. *The control* is
  the valley tower at 21:53.6 of "Part 4" (Qqs8_i9IeUU), the best match of that recording, though a faint one. The
  monster of *The Last Gate* ("Part 10", hR6FlNr1H38) says nothing: it never comes to its generator, and is shot down
  at 17:39.5 over a hill, its life red on the panel, by the hero and his Transformers. Nor does the second
  raid of "Part 9" (jCwaTHDE8RM): its monster is under the warbots' fire from about 18:00, and the one blast seen on
  the base, at 18:10, leaves the warehouse standing. A stage taken out of hearing was not looked for.

**The engine** keeps what a unit hangs on apart from the face it holds, as read
(`a_flyer_goes_with_the_generators_stage_down_inside_its_sphere_and_flies_on_over_it`,
`c05_m01s_monster_bombs_the_generator_down_from_over_it_and_is_whole`), and asks that wherever the
game asks a unit's parent: its escape, the doors and the pod, the sun and a room's lamps, the pairs
of the collision pass and a push down.

## A destroyed building is a shell

### A building whose node 0 dies becomes a shell

Status: *read*, and *measured*.

Its owner word reads `0xfffe`, the id the behaviour code calls `DETID_KILLED`; on its next takt the
behaviour sees it and sets its killed flag `0x1000` (`Behavior.dll:0x10004d65`), and from then on
the takt returns at once — no radar module, no docks or places, no building takt (so no repair
decision and no production), no fire control (`0x10004d54`). Only the behaviour's constructor clears
that flag (`0x10003c85`). The object is not removed: its model stays.

**What stands of a shell is its never-hidden nodes alone**, 56 over the 30 building meshes with a damage table
(on 29 of them: the small main teleport, `bu_l_mtp`, has none). The 34 `bu_*` records name those 30, so
counted by the record it is 60 ([wrecks.md](wrecks.md#the-shell-of-a-building)).

- **Every node with hit points goes with node 0.** The walk from node 0 hands every child of a destroyed
  node minus its life (`0x10011130`), and *measured*, **0 of the 30** building
  meshes with a damage table has a root but node 0, so every node goes with it,
  its guns and their turrets among them.
- **The nodes of 0 hit points go as their parents do** ([below](#a-node-of-0-hit-points-copies-its-parent)): every
  pod, every pod room's floor and every door goes with the hull, whichever way node 0 died.

`iron3d.dll` compares with `0xfffe` in 37 places, **all 37 enumerated and grouped**
([27-ownership](../../27-ownership/evidence.md#the-37-compares-in-iron3ddll)): the lists and
pickers, the HUD, the target list, the mode stack and the two component tests all pass the object
over, so to the interface the building is gone while its model stands. The walker over registered
objects by id and mask (`0x1007dee0`) is one of the 13 in the first group.

### A node of 0 hit points copies its parent

Status: *read*, and *measured*.

**A node of 0 hit points is never damaged** (*read*): every change of a node's life goes through
`0x10010f30` (12 callers, the hit, the blast, the burn, the kill and this walk among them), which
clamps the new life to 0…maximum and returns at once when it equals the old
(`0x10010fbf`–`0x10010fca`), before the destroyed bit, the fraction and the stage; and that bit,
`0x10`, has no other writer in `Control.dll` (`0x10011071`). *Measured*: **221 of the 516**
`fortif.rlb` nodes carry 0 hit points, in 22 of its 30 tables, and none of the 1,399 nodes of the
other archives' 464 tables does; all 221 have level-0 geometry, and 58 of them have nodes with hit
points below them.

**It copies its parent** (*read* 2026-12-20, and *measured*). The loader's statuses 4 and 8, from
the mesh flags `0x400` and `0x1` without `0x80` (`0x1000f9d0`, `0x1000f9e3`), are on **all 221**
(213 both, 4 status 4 alone, 4 status 8 alone) and on **no other** of the install's 1,912 nodes. At
every stage check, which the walk runs on each node it reaches, a status-4 node takes its parent's
life fraction into its own `+0x14` and a status-8 node its parent's stage
(`0x1001130e`–`0x10011344`), before the held-to-*N* compare, the rise's `.exp`, the hide at *N* and
the walk's hand-down; none of this asks the node's life. All 221 have **one stage**, and none is
never-hidden, so a node that copies the stage takes its last, is **hidden**, plays `explode_frt_b`,
whose hit is worth nothing here, its damage 0 and the node's life never having changed, and hands
each child minus its life **as soon as its parent leaves its first stage**: of the 217 that copy it,
192 copy it, up their chain, from a node of two stages and 4 from one of three, so a building's
interior goes when its hull shows its damaged block, at half its life, the hull's lowered `v1` roof
taking its place (`fr_b_bunker`'s `o01` drops from 10.6 to 7.2 m); the other 21 go with a hull of
one stage, at its death. The four of status 4 alone wait for a fraction of 0.

**A device on a node of 0 hit points reads the fraction its chain copied.** Of the 282 components of
the 30 building controllers, **280** read a fraction that comes, through their own node or up such a
chain, from a node with hit points, which a shell has lost, so every door, pod, second computer,
rotor, ring, hub and mast stops on a shell (its item does nothing while the fraction reads 0,
`0x10020900`, `0x10021820`); the other two, class 25 on the medium main teleport's `i01` and `i03`,
copy a stage alone and read 1 for ever
([27-ownership](../../27-ownership/evidence.md#what-a-pod-does-with-a-shell)).

openparkan models both copies: in its `Life::lose` a change that leaves the life as it was does
nothing and a child is handed minus its life; and a building's own items ask their node's fraction
before they step
(`mission_02s_factory_floor_of_no_hit_points_takes_no_hit_and_goes_with_the_hull_it_copies`,
`mission_02s_shell_never_opens_its_pod`, `c02_m03s_mine_made_a_shell_stops_its_rotors`).

### A shell is nobody's

Status: *read* 2026-12-05.

**Only its control system runs.** The owner word *is* the clan: it is the index the clan table is
read by, which is why 7 of the 37 compares stand within a dozen instructions of an `imul …, 0x68`,
the clan record's stride; and the node update writes `0xfffe` over it (`0x10011098`), which the
setter refuses to write over again (`0x1000f1f0`). So the shell keeps no clan. Everything that reads
the word for one meets the guard: the clan's buildings and its counts by `Type` in `iron3d.dll`
(`0x1007df9c`, `0x1007de68`, `0x10072cb0`), `ai.dll`'s mind list and function 52, which answers the
word itself, `0xfffe` ([34-progression](../../34-progression/)), the radar
([25-sensors](../../25-sensors/evidence.md#a-scan-is-a-sphere-a-falloff-and-three-tests)), the pick,
the selection, the target list and the HUD. What goes on is the control system, which the killed
flag does not reach: its tick, its life update — critical, its life gone, it burns nothing more —
and its power tick. And it stays in the world as a solid: the death path stops for kind 3 before the
death time and before message `0x15` with 7 (`0x100110ab` → `0x10011126`), so a shell is never
deleted and never leaves its collision manager; its never-hidden nodes are drawn, stood on, collided
with and struck, and a hit on one, its life at 0, does nothing. openparkan makes a building whose
node 0 dies nobody's — its clan goes, which stops its takt — answers `0xfffe` for it to function 52,
and leaves it out of the radar, the target list and the picks; its shell stays a target the rounds
meet.

### Which buildings that can happen to

Status: *measured*, and *read*.

12 of the 30 building
tables in `fortif.rlb` give node 0 one hit point beside parts of
40,000–500,000 — mines, plants, stores, the generator, the hangar (the game's *Outpost*) and the medium
main teleport — and on **all 12 node 0 has no level-0 geometry**, where it has
on all 18 others. A round, which strikes level 0 only
([the hit test](hits.md#the-hit-test)), can never hit that node, and neither
can a blast — *read*: asked for its sphere a node with no level-0 slot answers
radius 0 (`AniMesh.dll:0x1000f40c`–`0x1000f432`), and the falloff multiplies the
damage by 0 for one (`Control.dll:0x10010101`–`0x10010134`). None of the 30
building controllers carries the kill, action 17, where all 69 of the install's are
in `weapon.rlb`, and the sphere's kill takes classes 2, 4 and 10
([32-builder](../../32-builder/)). **So nothing aimed kills those 12**, and shooting
their parts away leaves the owner word standing. **What reaches node 0 is the wreck's
burn** ([Burning](#burning)).
