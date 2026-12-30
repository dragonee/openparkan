# Evidence: how the AI picks a design

What [designs.md](../designs.md) rests on, under the same headings. Addresses with no
module are `ai.dll`'s.

## The store of designs

### What the store holds

Status: *read*, and *measured*.

The store's fields run to `+0x2c` (its constructor is `0x10010480`): the record count at
`+4`, the records at `+8`, an index at `+0xc`, the spread at `+0x10`, a latch
at `+0x14`, the place list function 40 reads at `+0x18` and `+0x1c`, **the
clan's research tree at `+0x20`**, a *loaded* byte at `+0x24`, an *everything
is researched* byte at `+0x25` and the SuperAI at `+0x28`.

**Loading** (`0x100104e0`, which function 43 calls once: the loaded byte ends
it). It counts `<directory>*.dat` with `FindFirstFileA` and `FindNextFileA`, and
then tries to read a cache, **`<directory>preload.lda`**: a count and that many
records, taken whole when the count is the files'. Without one it allocates the
records and, for each file, copies the path into a new record with `+0x104`
cleared (`0x10010780`) and fills it (`0x10010c30`). Then it **writes the count
and the records out as `preload.lda` with no directory in front**
(`0x1001071b`–`0x10010765`). The cache is looked for under `UNITS\UNITS\AI\`
and written into the game's own directory, so it is never found, every load
fills the store afresh, and every load leaves the file behind. *Measured*: the
install's `UNITS\UNITS\AI\` holds 77 `.dat` and no `preload.lda`, and its root
holds one of 22,488 bytes, 4 + 77 × 0x124.

**That file is the game's own answer to what a record holds**, written by the
game on the machine it ran on, and it is read here as a measurement. It is
not shipped data: an install the game has not been run on has none.

**A record is 0x124 bytes.** The fill builds a real object from the scheme
(`ArealMap.dll:CreateObjectFromScheme`, `0x10010ce3`), reads it, and deletes it
again (`World3D.dll:DeleteGameObject`, `0x10010dd8`):

| at | what | asked of the object |
|---|---|---|
| `+0x000` | the scheme's path, `UNITS\UNITS\AI\<file>` | — |
| `+0x104` | the *may build* byte | not the fill's: [the clan's research](#the-byte-at-0x104-is-the-clans-research) |
| `+0x108` | the Type word | `IGameObject` slot 14 (`0x10010d67`) |
| `+0x10c` | the size class, 1 tiny to 4 large | variable `0x201` (`0x10010d7c`) |
| `+0x110` | the hit points at full | `IControl` property 54 (`0x10010d18`) |
| `+0x114` | the gun total | variable `0x204`'s `+4` (`0x10010d93`) |
| `+0x118` | the live top speed | property 145 (`0x10010d38`) |
| `+0x11c`, `+0x120` | never written | |

The fill answers whether it worked and its one caller drops the answer
(`0x100106ff`), so a scheme that will not build leaves a record of whatever
the allocation held; in the install's file the bytes nothing writes read
`0xcdcdcdcd`, the debug heap's fill, and a record like that matches no Type.
Nothing in the fill is the clan's: every clan's store holds the same figures.

*Measured*, the install's 77 records: 59 warriors (`0x1008000`), 4 builders, 4
transports, 3 HQs and 7 buildings, in the order of their names with the letters
in upper case — `23sfly1e` ahead of `23_cpt1`, `mwing1` ahead of `m_dblhow`.
Every `+0x104` in the file is 0: the file is written before the first refresh.
The Type is the `.dat`'s own class word on all 77, and the size class the
chassis's letter on all 70 robots. The two floats a strength multiplies are
re-derived from the shipped parts in
[What a strength is](planner.md#what-a-strength-is), **70 of 70**.

The 59 warriors by the strength formula, the game's own floats:

| | designs | strength |
|---|---|---|
| the winged-missile carriers | `lwing1`, `lwelssm1`, `lwing2`, `mwelssm1`, `mwing1` | 306,867 to 35,828 |
| large | `AI_LW_31`, `AI_LS_21`, `AI_LT_10`, `32_l2` = `AI_L2`, `AI_LS_10`, `AI_LT_21`, `32_l1` = `AI_L1` | 14,878 to 2,573 |
| medium | `m_stopper`, `23_m2`, `m_dblhow`, `41mtrk1`, `23_m1`, `41mwlk1` | 458.7 to 250.5 |
| small, armed | 27, `23_swhl1` at 147.5 down to `41sfly1` at 13.1 | |
| tiny | 3 spiders at 11.3, 4 helicopters at 7.6 | |
| small, unarmed | `speed_c1`…`speed_c4`, `speed_cpt` | 0.065 |

A missile of 60,000 or 100,000 points a round outweighs everything else in the
store, so a ranking over all 59 is five missile carriers and then the large
chassis by size. No clan ranks all 59.

## What research allows

### The candidates

Status: *read*.

The pick is `0x100107c0`, which function 15 reaches ([The draw](#the-draw)). Its
candidates are every design whose `+0x108` Type **equals** the order's —
an equality, not a mask (`0x10010833`) — whose `+0x104` byte is set
(`0x10010837`) and whose Type does not carry `CLASS_BUILDING` (`0x1001083d`).
The byte is **the clan's research**: it is set when every part of the design is
researched in the clan's own tree, and it is what decides an enemy clan's whole
force ([The byte at `+0x104`](#the-byte-at-0x104-is-the-clans-research)). With no
candidate the pick answers −1, `0x10010be0` turns that into no design, and
function 15 gives no order and leaves 0, *refused* (`0x10008692`).

### The byte at `+0x104` is the clan's research

Status: *read*.

The fill never writes it. `0x10010f90` does, and it runs with the store loaded
and a tree at `+0x20`:

1. It sets `+0x25` and walks the records. **A record whose byte is already set
   is passed over** (`0x10010fe9`–`0x10010ff1`): once a design is allowed it
   stays allowed.
2. For any other it clears `+0x25`, reads the scheme file into a tree of nodes
   (`0x100102c0`: the `0xf0f1`, the Type, then each 0x6c-byte component and its
   child count, `0x10010350`) and asks two things of it.
3. **Is every part open?** `0x100115f0` takes each node's part id (the
   component's record name, `+0x20`), finds its item with `IResearch` slot 2 —
   which walks `TRFB` comparing names and answers −1 for a part the tree does
   not list ([16-research](../../16-research/evidence.md#the-interface-over-the-record)) —
   and reads its state with slot 3. Every part must be **available** and **in
   the tree**, and so must every child's. A design that fails leaves the byte
   0 and is done with.
4. **Is every part researched?** `0x10011530` walks the same nodes and wants
   **researched** and **in the tree** of each. Its answer is what the byte
   ends up as (`0x10011083`).
5. A design that is open but not all researched is priced
   (`ArealMap.dll:CalcFullResearchCost`), and the cheapest of them is
   remembered at the store's `+0xc` (`0x100110a0`–`0x100110c3`): what the clan
   researches next.

So the byte says *every part of this design is researched in this clan's tree*
— state 7 of [16-research](../../16-research/evidence.md#trf1-is-state-not-a-label)'s five.
It is not "the scheme built", and nothing about a design's size or role enters
it.

**The tree is the clan's own**, with the flags its `.trf` ships and whatever
the clan has researched since. `iron3d.dll` hands each clan's `IResearch` to
that clan's SuperAI as the mission's objects are made (`0x100605fc`, SuperAI
slot 21, `ai.dll:0x10001fa0`), which stores it in the store's `+0x20`
(`0x10010e00`); slot 10 hands the same pointer back (`0x10001f90`), and it is
what the clan's research centres research from
([16-research](../../16-research/evidence.md#the-task)).

**When it runs** — three callers, and the pick is not one of them:

- as the tree is handed over, if the store is loaded by then (`0x10010e12`);
- as function 43 loads the store (`0x1000d575`);
- each time **function 41** runs (`0x1000d524`): it refreshes the bytes and
  then gives the building its argument names order 16 with
  `TARGET_BY_NAME` and the file of the design at `+0xc` (`0x10011100`),
  answering 1 when the order was taken, 0 when not and `ERROR` for no such
  building. So `PBM_MAKE_RESEARCH` is *research the cheapest design the clan
  cannot build yet*, and a clan that researches comes to build more.

*Measured*: 2 of the 58 scripts call 41, `c4m2e2` and `scream`, each from
`PBM_MAKE_RESEARCH_Start`. In the other seven that build by name the bytes are
what the mission's tree ships, for the whole mission. What the two come to, design
by design, is in
[16-research](../../16-research/evidence.md#what-function-41-does-for-a-clan):
`Enm2` of C04 M02 from 43 of the 77 records to 50, for 247.5 ore; `scream`'s clans
from 9 to 16, for 30.

**Function 65** asks the store whether the clan may build a design of a medium
chassis or larger whose gun total is 105,000 or more (`0x100111d0`, the float
at `0x10034688`) — a winged missile's carrier — and latches the first yes at
`+0x14`; its one caller is `scream`'s `dLargeResearched = fn65()`.

### The factory's size is not asked

Status: *read*.

**The factory-size gate is dead code.** Before the draw, `0x10006820`
walks the clan's own object list for every entry of type `BUILDING_PLANT`, asks
each for property `0x201` and keeps the **largest** — the biggest factory the
clan owns. Its answer is then thrown away: `or eax, 0xffffffff` at
`0x10010af5` overwrites `eax` before the comparison at `0x10010b0f` that would
have used it, so that comparison tests a size class against `0xffffffff`
unsigned and always passes. The pick applies no size limit; a design too big
for the factory is refused later, when `M_Task_Construct` starts
([36-factory](../../36-factory/evidence.md#what-the-start-refuses)). `SELECT_SMALLEST`'s
own loop is the same shape with a 2 where the factory's size would have gone
(`0x10010b73`), and that one is live.

## How the designs are ranked

### What each `SELECT_*` scores

Status: *read*.

Which field is scored is the script's `SELECT_*`. The pick's second argument is
that constant, and `mode − 1` indexes a six-arm jump table at `0x10010bbc`,
whose six targets are read here one at a time:

| mode | | arm | what it puts in the score array |
|---:|---|---|---|
| 1 | `SELECT_BEST_WEAPON` | `0x10010895` | `+0x114`, the guns |
| 2 | `SELECT_BEST_ARMOR` | `0x10010919` | `+0x110`, property 54's hit points |
| 3 | `SELECT_BEST_RANGE` | `0x100108d7` | `+0x11c`, which the store's fill never writes |
| 4 | `SELECT_FASTEST` | `0x1001095b` | `+0x118`, property 145's live top speed |
| 5 | `SELECT_BEST_COMBAT` | `0x1001099d` | `0x1000fc70(+0x110, +0x114)` — **the strength formula** |
| 6 | `SELECT_SMALLEST` | `0x100109eb` | the same strength, and then **the best-ranked design of a small chassis** |

**"Best combat" is `(guns + 0.8) × hit points × 1e-5`**, and it is
`SELECT_BEST_ARMOR` that ranks by hit points alone. The game's own figures are in
[What the store holds](#what-the-store-holds): `23_swlk1` is
worth **50.7** and `AI_LS_10` **4,146**, and by strength a bigger chassis beats
a smaller one almost throughout.

### The sort

Status: *read*.

The sort is a selection sort that exchanges (`0x10010a37`–`0x10010aa5`):
for each place in turn it finds the first of what is left that scores
*strictly* more than any before it and swaps the two entries, in the index
array and the score array alike. It is not stable — the entry swapped out of a
place lands wherever the larger one stood — and that exchange is all that
orders equal scores: two equals keep the store's order only while neither has been
swapped out of its place, so scores 1, 1, 2 come out 2, then the second 1, then the
first.

### `SELECT_SMALLEST` is the best small chassis

Status: *read*, and *seen*.

**`SELECT_SMALLEST`, 6, is not the weakest.** It skips the draw (`0x10010aab`)
and starts from the last of the ranking (`0x10010b65`). The loop that follows
(`0x10010b73`–`0x10010b96`) walks the ranking **from the best down** and takes the
first design whose
`+0x10c`, its size class, is **at most 2** — a small or a tiny chassis — and
only when there is none does the last of the ranking stand. So "smallest" is
*the strongest warbot the clan can build on a small chassis*. The one raise in
the corpus that asks for it is `c3m2e2`'s, and that is what its clan builds on
every recording ([What the recordings name](#what-the-recordings-name)).

### What the scripts ask for

Status: *measured*.

The scripts pass the mode as the `TARGET_BY_NAME` target of
their `ORDER_BUILDING_CONSTRUCT`, out of the problem's third parameter
(`dT1 = fn29(d2)`): all **108** raises of `PBM_ROBOT_NEEDED` in the corpus pass
a `SELECT_*` there — 65 `SELECT_BEST_COMBAT`, 42 `SELECT_FASTEST`, one
`SELECT_SMALLEST`.

## The draw

### Function 69 sets how sloppy the AI's design pick is

Status: *read*, and *measured*.

`+0x41c` is not a field the SuperAI reads itself but the **design store's**
`+0x10`. The store is embedded at the SuperAI's `+0x40c` — function 43 loads
`UNITS\UNITS\AI\` into it (`0x1000d561`), and functions 15 and 40 reach the
same bytes by adding `+0x7c` and then `+0x390` (`0x10008678`, `0x1000d08e`).
Its constructor clears the field (`0x10010493`) and function 69's handler is
the only writer in the module: a sweep of every memory operand in `ai.dll`'s
`.text` with that displacement returns `0x1000f0c9` and nothing else. The
handler takes the value as a `DWORD`, stores it only when it is not negative,
and leaves 1 in the result slot.

**What reads it is the design pick** (`0x100107c0`), which function 15 reaches
through `0x10010be0` when a call's target kind is `TARGET_BY_NAME`
(`0x1000867e`). The pick scores every design the store loaded, sorts the
indices by that score largest first (a selection sort at `0x10010a37`), and
then takes **not the best but the one at index
`(rand() + timeGetTime()) % (n + 1)`** (`0x10010abc`–`0x10010ae1`; `rand` is
the CRT's own at `0x1001d6d0`, `timeGetTime` the import at `0x10034128`). An
index at or past the candidate count falls back to 0, and `n = 0` — what the
constructor leaves — always takes index 0. So the count is a **spread**: how
far down its own ranking the clan's next build may fall.

### How free the draw is

Status: *read*, and *measured*.

Three things about it that the formula does not show:

- **`rand()` is never seeded.** The module's CRT is its own, single-threaded
  copy: `rand` keeps its state in one dword, `0x100519d8`, which holds 1 in the
  file, and steps it by × 214013 + 2531011 to answer bits 16 to 30. Of the
  3788 dwords the loader fixes up in `ai.dll`, **three** hold that address, and
  all three are `rand`'s own instructions (`0x1001d6d3`, `0x1001d6e3`,
  `0x1001d6e8`): there is no `srand`. The control is the `_Start` pass's flag,
  whose three sites the same count returns. So the stream is the same in every
  game — 41, 18467, 6334, 26500 — and it is **one stream for every clan**,
  drawn on by three callers: each clan's takt for its jitter (`0x100017df`),
  function 70 (`0x1000f11a`) and this draw (`0x10010ac3`).
- **The clock is what frees it.** `timeGetTime` is the millisecond clock, taken
  as the takt happens to run, so the sum's remainder is one index in
  `spread + 1` each, whatever `rand` said.
- **The remainder is signed.** The sum is divided with `cdq` and `idiv`
  (`0x10010ade`) and the result tested against the count with a signed `jl`
  (`0x10010af1`). Once the clock passes 2³¹ − 32,767 ms — **24.8 days** since
  the machine started — the sum is negative, the remainder is −*n* to 0, and a
  negative index passes the test and reads the ranking array **before its
  first entry** (`0x10010b02`). Index 0 is the only draw of the `spread + 1`
  that then lands in the array. Not seen, and what it reads is the heap's.

The fall-back to 0 changes no shipped draw while the clock is below that
(*measured*). Each of the six scripts that set a spread has more researched
warriors than `spread + 1` at every level, 11 against 7 at the least (`c2m3e`
on easy; [What each clan may build](#what-each-clan-may-build)). The
8 raises that ask for something else — 4 a `ROBOT_TRANSPORT` and 4 a
`ROBOT_BUILDER`, all by `SELECT_FASTEST` — are `c2m3e`'s, `c3m1e`'s and
`c4m2e2`'s, whose trees as shipped have researched **none** of the store's four
transports and, `c4m2e2`'s, none of its four builders, so the pick has no
candidate and the order is not given; and `scream`'s, with one of each and no
spread.

### Who sets the spread

Status: *measured*.

**All 7 calls of function 69 sit in `Init`**, in 6 scripts, every one of them an
enemy script that also builds by name — and the value is a **difficulty knob**:

| script | what `Init` sets | `fDifficulty` 0 | 1 |
|---|---|---:|---:|
| `c2m1e` | `fn69(2)`, then `fn69(1)` inside `if fDifficulty > 0` | 2 | 1 |
| `c2m3e` | `dT = 6 − 4·fDifficulty` | 6 | 2 |
| `c3m1e` | `dT = 3 − 2·fDifficulty` | 3 | 1 |
| `c3m2e` | `dT = 6 − 6·fDifficulty` | 6 | 0 |
| `c3m2e2` | `fn69(2)` | 2 | 2 |
| `c4m2e2` | `dT = 7 − 6·fDifficulty` | 7 | 1 |

An easy game makes the clan build worse designs. **9 scripts build by name**
([23-economy](../../23-economy/evidence/ore.md#the-bot-limit-is-the-clans-mind-count));
the three that never call 69 — `c1m3e`, `c1m4e`, `scream` — keep the spread at
0 and always take the best their `SELECT_*` ranks.

**Its result is never read**, nor function 57's: 0 of the 14 calls of 57 and 0 of
the 7 of 69 name a destination, so what 69 leaves in the result slot goes
nowhere.

## What each clan builds

### What each clan may build

Status: *measured*.

For each clan whose script builds by name, the 59 warrior designs walked
against its own tree as the refresh walks them, and ranked by the game's own
floats. *F*, *S*, *W* and *T* are the chassis letter of a unit's name
([35-hud](../../35-hud/)): flying, walking, wheeled, tracked.

| mission | clan, script | tree | may build | `SELECT_BEST_COMBAT`, best first, as far as the easy level's spread reaches |
|---|---|---|---:|---|
| C01 M03 | `Enemy`, `c1m3e` | `data` | 7 | `12spd1` (tiny *S*) |
| C01 M04 | `Enm`, `c1m4e` | `c1m4e` | 27 | `wswlk22` (small *S*) |
| C02 M01 | `enemy`, `c2m1e` | `c2m1e` | 28 | `wswlk21` (small *S*), `wsfly11`, `wsfly12` (small *F*) |
| C02 M03 | `enemy`, `c2m3e` | `c2m3e` | 11 | `23_m2`, `23_m1` (medium *W*), `23_swhl1` (small *W*), `23_swlk1` (small *S*), `23_sfl1`, `23sfly1e`, `23_cpt1` (small *F*) |
| C03 M01 | `Enm`, `c3m1e` | `c3m1e` | 27 | `23_m2`, `23_m1` (medium *W*), `23_swhl1` (small *W*), `wswlk22` (small *S*) |
| C03 M02 | `Enm1`, `c3m2e` | `c3m2e` | 44 | `AI_LT_10`, `32_l2`, `AI_L2`, `AI_LT_21` (large *T*), `32_l1`, `AI_L1` (large *W*), `m_stopper` (medium *T*) |
| C03 M02 | `Enm2`, `c3m2e2` | `c3m2e2` | 44 | `AI_LT_10`, `32_l2`, `AI_L2` (large *T*) |
| C04 M02 | `Enm2`, `c4m2e2` | `c4m2e2` | 43 | `AI_LS_21` (large *S*), `AI_LT_10` (large *T*), `AI_LS_10` (large *S*), `32_l1`, `AI_L1` (large *W*), `m_stopper` (medium *T*), `23_m2` (medium *W*), `m_dblhow` (medium *T*) |
| Single.01, Single.02 | `Enemy`; `enemy`, `enemy1`; `scream` | `scream` | 7 | `12spd1` (tiny *S*) |

- **The byte is the campaign's difficulty curve.** `data.trf` and `scream.trf`
  allow the seven tiny designs and nothing else; `c2m3e.trf` allows 11, of
  which seven are the files named for it, `23_*`; and by C03 M02 the tree
  allows 44, the large chassis of `32_l1` and `32_l2` among them. The file
  names carry the campaign and mission a design was drawn for, and the trees
  agree with them.
- **The control**: without the byte every row's first entry would be `lwing1`,
  two 100,000-point winged missiles, on C01 M03 as on C04 M02.
- **`SELECT_SMALLEST`** would take `23_swhl1`, a Small Wheel worth 147.5, on
  the five trees from `c2m3e` on, the small walkers `wswlk22` and `wswlk21` on
  `c1m4e` and `c2m1e`, and the tiny spider `12spd1` on `data` and `scream`.
  Only `c3m2e2` asks.
- **`SELECT_FASTEST`**'s first is an unarmed small flyer on seven of the 11
  clans — `speed_c2`, `speed_c3` or `speed_c4`, 24.9 to 27.6 m/s — and the tiny
  helicopter `12hel1`, 13.9, on the four whose tree allows only tiny designs.

## What the recordings show

### What the recordings name

Status: *seen*.

"Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw) and "Part 6.5"
(9SBZOCWv_vE) play C03 M02 on the easy level, and the target panel names what
the two enemy clans build. A name is the size letter, the chassis letter, the
role letter and the clan's running count ([35-hud](../../35-hud/)). The mission
places `Enm1`'s units to *MTW-2* and `Enm2`'s to *MWW-4*, so `Enm1`'s first
build is its *-3* and `Enm2`'s its *-5*; whose a later name is, is *derived*
from its count and its kind.

- **`Enm2` builds one design, a small wheeled warbot**: *SWW-5*, *-6*, *-8* to
  *-11*, *-13*, *-15*, *-19*, *-21* to *-26* and on to *-52*, some two dozen
  names and not one of another kind. Its script's `Problems0` raises
  `SELECT_SMALLEST`, and its tree's strongest small chassis is `23_swhl1`, a
  Small Wheel. The store's weakest design is a small *flyer*.
- **`Enm1` builds tracked and wheeled warbots of a medium or a large
  chassis**: *MTW-3*, *-4*, *-5* and *-10*, *LTW-6*, *LWW-8* and *-9*. Its
  `SELECT_BEST_COMBAT` draws among seven on the easy level, and its seven are
  four large *T*, two large *W* and one medium *T*.
- **No walker and no flyer is named in either recording.**
- **Not explained**: *MWW-21*, *-22* and *-23*, and *LTW-34* and *-35*.
  `23_m2`, a Medium Wheel, is the **eighth** of `Enm1`'s ranking, one past the
  spread; `Enm2`'s `SELECT_BEST_COMBAT` raises, spread 2, reach only the three
  large *T*. And *MTW-3*, *-4* and *-5* in a row are one design of seven drawn
  three times running. [`Enm1`'s builds, against the read](#enm1s-builds-against-the-read)
  goes into it.

The names were read off the recordings' frames; *MTW-3* (Part 6.5, 9:10) and
*SWW-5* (19:58) were looked at twice, the second time at the video's own
resolution.

### `Enm1`'s builds, against the read

Status: *read*, *measured*, and *not explained*.

**Nothing in the read makes `Enm1` build medium tracked warbots first.** Each step
from the raise to the factory, held against the binary, and what it leaves:

- **The type and the mode.** Function 15 hands the pick its order's parameter
  and its `TARGET_BY_NAME` target (`0x1000866a`, `0x10008671`), which
  `PBM_ROBOT_NEEDED_Start` reads back out of the problem's *p1* and *p3*:
  `ROBOT_BATTLEUNIT`, and whatever `SELECT_*` the problem holds **at that
  takt** — the last heavier want's, not the first raise's
  ([The planner](planner.md#the-planner-when-a-_start-runs-and-when-a-_continue)).
- **The candidates.** Type equal, the byte set, not a building: **44** of the
  59 on `c3m2e.trf`. The store's test of a design and the factory's of a paid
  bot are the same walk on the same tree, *researched* and *in the tree* of
  every part (`ai.dll:0x10011530`, `Behavior.dll:0x10029810`), and on this tree
  a design is researched whole or has a part out of it, 44 and 15, so nothing
  the store lets through does the factory refuse.
- **The figures** are the game's own, at ratio 1 on every level
  ([What a strength is](planner.md#what-a-strength-is)).
- **The sort** takes the first of what is left that scores strictly more
  (`0x10010a5c`, `test ah, 5`): largest first, equals wherever its exchanges have left
  them ([The sort](#the-sort)).
- **The spread** is 6: `6 − 6 × fDifficulty` with `fDifficulty` 0, through
  `_ftol`; function 69 has one call here, in `Init`, and the store's field one
  writer.
- **The factory.** `Enm1`'s is a Large Factory, `lplant01`, size 4, placed with
  `FreeBotNum` 1: no design of the seven is too large for it, and only its
  first build is free.

*Measured*, `Enm1`'s ranking by `SELECT_BEST_COMBAT`, the game's own floats:

| | design | name | strength |
|---:|---|---|---:|
| 1 | `AI_LT_10` | *LTW* | 6,705 |
| 2, 3 | `32_l2`, `AI_L2` | *LTW* | 4,373 |
| 4 | `AI_LT_21` | *LTW* | 3,664 |
| 5, 6 | `32_l1`, `AI_L1` | *LWW* | 2,573 |
| 7 | `m_stopper` | *MTW* | 458.7 |
| 8 | `23_m2` | *MWW* | 398.1 |
| 9, 10 | `m_dblhow`, `41mtrk1` | *MTW* | 278.3, 254.8 |
| 11 | `23_m1` | *MWW* | 253.8 |
| 12 | `41mwlk1` | *MSW* | 250.5 |

So as read a build is *LTW* four times in seven, *LWW* twice and *MTW* once,
and **never *MWW***. The recordings name **13** of `Enm1`'s builds — *-3*,
*-4*, *-5*, *-6*, *-8* and *-21* to *-23* in Part 6, *-3*, *-8*, *-9*, *-10*
and *-21* in Part 6.5; the *MWW* are its own, `Enm2`'s *-21* to *-26* being
*SWW* — and they are **5 *MTW*, 4 *MWW*, 3 *LWW* and 1 *LTW***, where the read
expects 1.9, 0, 3.7 and 7.4. Three *MTW* running is 1 in 343, and one *MWW* is
not possible.

**The recordings are the read's ranking without the `AI_*` files**
(*measured*). Four of the first six are `AI_L1`, `AI_L2`, `AI_LT_10` and
`AI_LT_21`. Leave those out and the first seven are `32_l2`, `32_l1`,
`m_stopper`, `23_m2`, `m_dblhow`, `41mtrk1` and `23_m1`: **one *LTW*, one
*LWW*, three *MTW* and two *MWW***, and the eighth, one past the spread, is the
walker. That is every kind the recordings name and neither kind they do not,
and 13 draws from it expect 5.6 *MTW*, 3.7 *MWW*, 1.9 *LWW* and 1.9 *LTW*
against the 5, 4, 3 and 1 seen. `Enm2`'s three by `SELECT_BEST_COMBAT` become
`32_l2`, `32_l1` and `m_stopper`, which *LTW-34* and *-35* fit as well as they
fit `Enm1`.

*Not established*: why the recorded game would draw without them, and it is
*inferred* that its `UNITS\UNITS\AI\` does not hold them. In this install
`AI_L1.dat` and `AI_L2.dat` are **byte for byte** `32_l1.dat` and `32_l2.dat`,
so nothing the game reads off a design — its Type, its parts, its figures, its
research — can let one of a pair through and stop the other, and the store's
loader takes every `*.dat` the directory lists with no test of the name
(`0x10010686`–`0x10010715`). Only the files' not being there does it. The ten
`AI_*` files are the only ones in the directory with capitals in their names.
Whether the recording is of another build of the game is not something the
install can answer.

**Nor do the recordings name a stored design** (*seen* 2026-12-20, looked at once). The one
design screen on hand is *training mission 2*'s, the Large Factory's, from 1:48 to 2:50 every
4 s, 16 frames: its two panels list parts by name and code (*Large Rocket Lr (LAL365)*,
*ARMOUR LA.Mk1* to *Mk3*, the large engines, battery, shield generator, detector, repair unit and
sensor modules), its sheet names the design being made by its class alone, *LFW-X Warrior*, and
the factory's panel after it shows that one design and the batch's controls. No list of stored
designs, no file name and no directory comes up, and a design the store holds is shown by its
class and count, as every unit's name is ([35-hud](../../35-hud/evidence/target-panel.md#name-and-status)):
`AI_L1` and `32_l1` would both be *LWW*. So the recordings, as far as this goes, cannot tell the
store's files apart either.

The two recordings also agree on every count they share: *MTW-3*, *LWW-8*,
*MWW-21*. Part 6.5 does not start from a save of Part 6's (*seen*): it opens on the campaign menu at 0:08, picks *The
Convoy* at 0:20, and plays its briefing at 0:37, with the hero on foot from 1:50.
The agreement is two runs of one mission, not one run.

**What the names are** is not in doubt: the letters are the object's size
class, its chassis type and its Type, and the number one more than a count its
clan keeps ([35-hud](../../35-hud/evidence/target-panel.md#name-and-status)), so *MTW* is
a medium tracked warrior and only `m_stopper`, `m_dblhow` and `41mtrk1` of the
44 are one.

**One more thing the read gives, which the recordings do not contradict.** From the
takt after the player takes one of `Enm1`'s buildings, the clan — whose every
warbot is too large to capture — asks for a robot at 0.801 by `SELECT_FASTEST`,
and that want takes the build problem over for as long as the clan has no
capturer ([What ends a problem](planner.md#what-ends-a-problem)). Its
seven fastest are small flyers, `speed_c4` at 27.6 m/s down to `laser_cpt` at
24.6, none of them an `AI_*` file. The mission's first objective has the player
take `Enm1`'s generator, and neither recording names an `Enm1` flyer. **None could
be built**: the capture takes the clan's ore or its factory, and its free bot is long
spent ([The capture want, run](planner.md#the-capture-want-run)).

So the read stands, and what it gives on this install's files is not
what was recorded: the kinds and their shares are those of a store with the
`AI_*` designs out of it.
