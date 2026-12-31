# History

## Closed on this page

- **What the helpers below the handlers compute.**

  **Q:** A unit's *strength*
  (`0x100065e0`), a distance (`0x10006130`)

  **A:** are now read, and the second was
  not a distance at all: both are the strength formula at `0x1000fc70`, and
  `0x10006130` sums it over a radius ([What the functions
  do](evidence/functions.md#what-the-functions-do)).

  **Q:** What the two floats that formula multiplies
  are — `IControl` property `0x36` and interface `0x204`'s `+4` — and so what a
  strength is worth in the numbers the scripts compare it against

  **A:** is now read
  and measured: **guns over hit points**, where 54 is the life an object could
  have and 38 the life it has, and the guns are the behaviour's own recomputed
  total ([What a strength
  is](evidence/planner.md#what-a-strength-is)).

  **Q:** What is still not read is which
  two authored gun figures the total divides (`Behavior.dll:0x1001ccb0`'s
  `+0x0c` and `+0x28`).

  **A:** **Read**, and *measured*: `+0x0c` is the damage of the
  round the gun's link made, taken once as the row is filled, and `+0x28` the
  magazine, so a gun counts its round's damage ÷ its magazine × its rounds
  left — a damage, not a rate — and the hero is worth 190, not 0.0589, because
  property 54 divides the nodes' life by what the armour keeps and adds the
  shield. Both are checked against the floats the game itself wrote, 70 of 70
  and 77 of 77.

  **Q:** The object at `+0x40c` behind functions 41, 43 and 65

  **A:** is
  the design store, **read** in [What the store holds](evidence/designs.md#what-the-store-holds):
  its records, the cache it writes and never reads, and the byte that keeps a
  clan to the designs its tree has researched.

  **Q:** The problem's action record
  (`+0x34`)

  **A:** is now **read**: a list of 16-byte records the drain's step tests
  once a takt through one five-armed evaluator, the first to come true retiring
  the problem — and the same step ends a problem on its units too, which is
  what the count at `+0x20` is ([What ends a
  problem](evidence/planner.md#what-ends-a-problem)).

  **Q:** The store's place list,
  behind functions 40 and 53, is not read.

  **A:** **Read**: the system areal map's
  lodes, each claimed by a mine within 150 of it in x in its own areal, which
  function 18 keeps a site off and function 40's first pass picks the nearest
  unclaimed of ([The place list](evidence/functions.md#the-place-list));

  **Q:** what function 40's
  second pass scores, over the places another clan's mine holds, is not followed

  **A:** is now
  **read**: the strength held within 350 of each hostile clan's mine, the least winning, and the
  pass answers that mine's id, which `PBM_MINE_NEEDED_Start` turns into a capture of it
  ([The place list](evidence/functions.md#the-place-list)).

  **Q:** The areal-map list function 32 tests

  **A:** is now read:
  a route's list of the units last reported inside it
  ([34-progression](../34-progression/)).

- **Q:** **The two numbers a problem is raised with** — `fn2`'s third and fourth
  arguments, kept at `+0x24` and `+0x2c` (`25` and `24` above) — and what the
  engine does with a problem once raised: which problem handler runs when, and
  who writes `dCurrentProblem` and `dCurrentSender`.

  **A:** All read. The two are a
  **life counter and a drain**, in clan takts of 7–8 s; `_Continue` runs for a
  problem in `ST_SOLVING` and `_Start` for the heaviest that is not, weight by
  weight **until one will not start** — this line said *until none is left to
  start*, which was the pass's flag read backwards; `dCurrentProblem` is
  written by those two passes alone (`0x10001da4`, `0x10001ea0`) and
  `dCurrentSender` by the event dispatcher (`0x10005d7c`)
  ([The planner](evidence/planner.md#the-planner-when-a-_start-runs-and-when-a-_continue)).
  When `Init`, `Mission` and `Problems<n>` run is read in
  [34-progression](../34-progression/).

- **Q:** **What `fn8(ST_SOLVED)` leaves behind, and what the repeated `_Start` pass
  excludes.**

  **A:** Both **read**. The setter retires the problem for `ST_SOLVED`
  and for `ST_UNSOLVED` alike and writes the state into the freed record, so a
  solved problem has no code left for the raise's duplicate test to match, and
  that test never looked at the state; and the pass excludes nothing — it runs
  again only while every handler it ran started or solved its problem, and
  stops at the first that did not ([What ends a
  problem](evidence/planner.md#what-ends-a-problem), [The
  planner](evidence/planner.md#the-planner-when-a-_start-runs-and-when-a-_continue)).
  41 of the 72 `_Start` handlers can return without a word.

- **Why the recordings' `Enm1` builds what it builds on C03 M02** — *narrowed*.
  The read was gone over from the raise to the factory and stands: on this
  install's files, a free draw among four large tracked, two large wheeled and
  one medium tracked. The 13 builds the recordings name are 5 medium tracked, 4
  medium wheeled, 3 large wheeled and 1 large tracked, which is the same draw
  over a store **without the `AI_*` files** — three, two, one and one in
  seven. What remains is whether the recorded game's `UNITS\UNITS\AI\` holds
  them, which the install cannot say ([`Enm1`'s builds,
  against the read](evidence/designs.md#enm1s-builds-against-the-read)).
  *Looked at once* 2026-12-20: the one design screen on hand, *training mission 2*'s, names parts
  and the design's class, *LFW-X Warrior*, and no stored design, file or directory, and the game
  names a unit by its class and count alone, so no recording on hand can tell the store's files
  apart ([Nor do the recordings name a stored design](evidence/designs.md#enm1s-builds-against-the-read)).


  **Q:** And whether `Enm1` builds the small flyers the read gives it once it has lost a
  building.

  **A:** It wants them and cannot make them: the capture takes its ore or its
  factory ([The capture want, run](evidence/planner.md#the-capture-want-run)).

- **Q:** **What a building makes of the order its problem lets it go with**, order 9
  on a factory, and whether a build under way is dropped for it.

  **A:** A building is
  never given it: `0x10003e80` passes over a negative id (`0x10003ea3`), and a
  build under way runs on, the next order waiting behind it ([Letting units
  go](evidence/planner.md#what-ends-a-problem)).

- **Q:** **What lowers function 11's per-type counters.**

  **A:** Nothing: seven `inc`s, seven
  reads and the constructor's zeros are all that address them. They count what was
  ever filed ([Function 11's two bars](evidence/functions.md#function-11s-two-bars)).

- **Q:** **What functions 37 and 67 measure over**, neither taking a radius.

  **A:** The clan's
  **own** strength within 250 ([Places and targets](evidence/functions.md#what-the-functions-do)), its
  units' alone ([What a place is held by](evidence/functions.md#what-a-place-is-held-by)).

- **Q:** **Channel 2 of the message callback** (function 57), and the `+0x41c` count
  function 69 stores.

  **A:** Both are now read. Channel 2 runs `mission.cfg`'s
  `script`*a* as a debug-console command, and the 14 calls name only lines
  their own missions declare ([Channel 2 runs a
  line](evidence/functions.md#channel-2-runs-a-line-of-the-missions-script-block)),
  and what the three commands they ship do is read too ([What the console's
  `create`, `bcreate` and `death`
  do](evidence/functions.md#what-the-consoles-create-bcreate-and-death-do));
  `+0x41c` is the design store's spread, how far below the best the AI's next
  build may fall, and the 7 calls set it from `fDifficulty` ([Function
  69](evidence/designs.md#function-69-sets-how-sloppy-the-ais-design-pick-is)).
  What `MESSAGE_INFO`'s value selects in `iron3d.dll` was already
  read: a `messages.cfg` id, played as [34-progression](../34-progression/)
  describes.

  **Q:** Still not read: what the design store **scores** — the six floats
  at the design record's `+0x110` upward that `SELECT_*` chooses between.

  **A:** All
  six arms are now read ([What each `SELECT_*`
  scores](evidence/designs.md#what-each-select_-scores)), and the first reading of two of
  them here was wrong: `SELECT_BEST_COMBAT` is the strength formula, not hit
  points, and `SELECT_SMALLEST` — read a second time wrong, as the weakest by
  that figure — takes **the strongest design of a small chassis**
  (`0x10010b73`). And the candidates were never the whole store: the byte at
  `+0x104` keeps a clan to the designs whose every part its own tree has
  researched, 7 to 44 of the 59 warriors over the nine scripts that build by
  name ([What each clan may build](evidence/designs.md#what-each-clan-may-build)). What
  is still unread is the one float `SELECT_BEST_RANGE` reads, `+0x11c`, which
  the store's own fill never writes, and which no shipped raise asks for.

- **Q:** **What writes `fDifficulty`.**

  **A:** Read: the SuperAI's constructor, from a
  six-float table indexed by the game level ([`fDifficulty` is the game
  level](evidence/functions.md#fdifficulty-is-the-game-level-0-05-or-1)).

- **Q:** **Whether any script depends on a constant landing inside a false block.**

  **A:** Now answered: **no**, over all 121 (constant, enclosing `if`) pairs, with a
  control that returns 98 on the writes the block does guard ([Does any script
  depend on it?](evidence/scripts.md#does-any-script-depend-on-it)).

- **Q:** **Five labels no goto aims at**, and why one label sits inside a block.

  **A:** Now read: the five are one dead label repeated, and the sixth is an ordinary
  common exit ([Five labels are dead
  code](evidence/scripts.md#five-labels-are-dead-code-and-one-is-not)).

- **Q:** **`.fml` operators the corpus never uses** — beyond their names and
  arities.

  **A:** All thirteen arms are now read ([The `.fml`
  operators](evidence/scripts.md#the-fml-operators)).

  **Q:** What is still not
  followed is the **parser** above them: the branch at `0x1001543b` that the
  four priority-100 operators take instead of the precedence stack.

  **A:** **Read**:
  the four are functions that must be followed by `(`, pushed without popping;
  the rest is a shunting-yard in which the unary `-` and `!` pop like binary
  operators, so `2 * -3` hands the `*` one operand; the stack is of 4-byte floats
  ([The parser](evidence/scripts.md#the-parser-a-shunting-yard-and-four-functions)).

- **Q:** **What a strength written into a `DWORD` looks like**: the result slot is
  four bytes and a `DWORD` destination takes them as they stand, so either the
  handler leaves a whole number or the script reads a float's bit pattern.

  **A:** **Read**: a whole number. Every handler that measures a strength puts it
  through `_ftol` before it leaves it, in the result slot (38, 44, 45) or
  through the `DWORD` setter in its "out" operand (25, 35–37, 40, 47, 64, 67,
  71); functions 3, 12 and 66, the control, leave a float's bits or use the
  float setter. All 39 calls of 44, 38 and 35 assign to a `DWORD` ([A strength
  reaches the script as a whole number](evidence/functions.md#what-the-functions-do)).

## Closed from the queue

### AI, scripts, packages and economy

- **Q:** A problem's two raise numbers, which handler runs when, and who writes `dCurrentProblem` and
  `dCurrentSender`.

  **A:** closed 2026-09-20. One clan takt (`ai.dll:0x10001780`, 7000 + rand % 1000 ms)
  walks the problem list **four times**: the drain, the `_Continue` pass (every `ST_SOLVING` problem),
  `Problems<n>`, then the `_Start` pass — which takes the **largest weight** among problems neither
  solving nor solved and is **repeated** while any handler leaves its problem unstarted, so one takt
  drains the list from the heaviest down. The two raise numbers are **a life counter and what each takt
  takes off it**, with the value a re-raise reloads by between them; at 0 or below the problem retires.
  A raise resolves `<code>_Start` and `<code>_Continue` **by name** and is abandoned when either is
  missing. `dCurrentProblem` has **two** setter sites and `dCurrentSender` one, out of 20 loads of the
  two pointers. *Measured* over **176 raises**: 72 carry 25/24 (two takts), 37 carry 5/2 (three), 28
  carry 1/0 (never expire), 26 carry a drain of 1 — and **21 raises across eight scripts are dead**
  because the script never defines the handler pair, so **four enemy clans ask for warbots they will
  never plan for**. Worth recording how the agent found its own error: its first sweep missed one
  setter by skipping `ebp` operands, exactly the trap this file's method notes warn about, and the doc
  records that rather than quietly fixing it. The engine raises no AI problem at all, as its stand-in
  already said ([15-behaviour](README.md)).

- **Q:** Channel 2 of the message callback (function 57), and the count function 69 stores

  **A:** closed
  2026-09-18. **Channel 2 runs a line of the mission's own `object script` block** in `mission.cfg`:
  the callback takes the channel first, function 57 passes 2, and that arm formats its one value into
  the key `script%d`, looks it up and dispatches the first token against a ten-entry table which is
  **the game's debug console**, names and help text intact — `truth kill bkill cls summon ? create
  delete bcreate death`. Measured: 6 of the 29 shipped `mission.cfg` files carry a non-empty block, 20
  lines between them, three of the ten names used; 14 of 14 calls of function 57 name a line their own
  mission declares and 0 of 14 one it has not got. Control: 244 calls on channel 0. **Function 69's
  count is the AI design pick's spread**: the pick scores every design, sorts it best first, and then
  takes not the best but the candidate at a random index within that many of the top. All 7 call sites
  set it in `Init` from `fDifficulty` — an easy game makes the enemy clan build worse designs. The
  engine answers 0 to both, which is indistinguishable here: 0 of the 21 call sites names a destination
  ([15-behaviour](README.md)).

- **Q:** Whether any script depends on a constant landing inside a false block

  **A:** closed 2026-09-18: no,
  and the executor says why — the constant arm is the only one of the eight that does not test the
  condition byte first. All 63 in-block constants write one of five scratch variables; over the 121
  (constant, enclosing `if`) pairs, 88 are overwritten before any read on every path and the other 33
  reach the end of their handler, where every engine entry point writes before reading. None of the five
  names appears in `ai.dll`, so the engine cannot see them either
  ([15-behaviour](README.md)).

- **Q:** Five labels no goto aims at, and the label that sits inside a block

  **A:** closed 2026-09-18: five
  plus one, and **the one is not an anomaly**. The five are one label five times over —
  `PBM_BUILDING_PROTECT_Continue` node 19 of 20 — left behind because those five handlers write both
  exits as `return` and hold no goto at all; the same handler ships in two other scripts at 19 nodes with
  no label. The sixth, `c5m1p:PBM_BASE_DEFENCE_Start:9`, **is** aimed at, by the goto at node 3, and sits
  inside a block only because the handler's whole body is one `if`
  ([15-behaviour](README.md)).

- **Q:** The `.fml` operators the corpus never uses

  **A:** closed 2026-09-18: the corpus uses **3 of 13**,
  `+`, `-` and `*`. All thirteen arms are now read rather than named, and seven were implemented wrongly
  here: `/` answers 0 when the divisor is 0 rather than dividing, `&`/`|`/`!` truncate through `_ftol`,
  and `N`/`S`/`B` are a clamped ramp, the positive part and a strictly-positive test. Fixed. The doc's
  table address was the dead copy; the live one is `0x10047c70` with its count at `0x10047c68`
  ([15-behaviour](README.md)).

- **Q:** **Nothing raises or runs an AI problem, so no clan ever builds a warbot or sends one to take a
  building.**

  **A:** closed 2026-09-21 as **M18**, the milestone it was called. `parkan-sim/src/planner.rs`
  is the problem list a SuperAI keeps — weight, life counter and drain, three parameters, attached
  units, groups and action records — and each clan's takt now walks it four times as the disassembly
  has it: the drain, the `_Continue` pass over every `ST_SOLVING` problem, `Problems<n>`, then the
  `_Start` pass from the heaviest weight down. Thirty-six more function slots answer it, `fn2`, `fn6`,
  `fn7`, `fn8`, `fn11`, `fn12`, `fn13`, `fn14`, `fn24`, `fn25`, `fn27`, `fn28`, `fn29`, `fn35`–`fn38`,
  `fn43`–`fn51`, `fn61`–`fn70` and `fn72` among them, and a raise resolves its `_Start`/`_Continue`
  pair by the **name** of its code's variable and is abandoned when either is missing. An
  `ORDER_BUILDING_CONSTRUCT` now reaches whichever clan owns the plant, out of that clan's own design
  store (`UNITS\UNITS\AI\`, 77 designs ranked by the order's `SELECT_*` over function 69's spread),
  and a building's own SuperAI runs `Fort_Captured` for what it has just lost. *Measured* on C02 M03:
  the enemy's Large Factory turns out its first *LSW-X Warrior* at 60 s and two more by 80 s, then
  stands idle with its clan's four minds held; the hero takes its Generator at 1.3 s and it answers
  with `PBM_BUILDING_INF_CAPTURE` at weight 0.74, a capture order at 7.5 s and the Generator back at
  58 s. Three checks in `engine/crates/parkan-world/tests/install/campaign.rs`
  ([15-behaviour](evidence/functions.md#what-the-functions-do),
  [34-progression](../34-progression/evidence/missions.md#what-the-scripts-ask-1)).

- **Q:** **What the design store scores, and what writes `fDifficulty`.**

  **A:** closed 2026-09-21 from
  play on C02 M03, where the enemy turned out nothing but the largest warbots in the store, for
  nothing. Three things came out of the binary. The **six arms** of the `SELECT_*` jump table
  (`ai.dll:0x10010bbc`) are read one at a time: `SELECT_BEST_WEAPON` scores the record's guns,
  `SELECT_BEST_ARMOR` its hit points, `SELECT_BEST_RANGE` a float the store's own fill never
  writes, `SELECT_FASTEST` its top speed, and **`SELECT_BEST_COMBAT` and `SELECT_SMALLEST` both
  call the strength formula** — so "best combat" is guns over armour and "smallest" is the
  weakest by it, and this page's earlier "ranks by hit points" was wrong. *Measured* over the 59
  warrior designs: by hit points the top five are all large chassis; by strength the top three
  are the size-2 `23_swlk1` class at 228.6 against `AI_LS_10`'s 207.2. **`fDifficulty` is the
  game level** — `ai.dll:0x10005d00` writes a six-float table indexed by it, 0 → 0.0, 1 → 0.5,
  2 → 1.0, from a `CreateSuperAI` argument, keeping the level at the SuperAI's `+0x384`; the
  engine had left the variable at `varset.var`'s declared 0.5, so the player's difficulty
  setting reached no clan. And the **factory-size gate on the pick is dead code**: `0x10006820`
  works out the clan's biggest plant and `or eax, 0xffffffff` at `0x10010af5` throws the answer
  away before the comparison. A fourth thing was the engine's alone: it priced a design by the
  parts the clan had *researched*, and the AI's store is gated by no research, so every large
  design cost 0 ore and 0 power. Fixed; the enemy now builds three small *SSW-X Warriors* it
  pays for ([15-behaviour](evidence/designs.md#what-each-select_-scores)).

- **Q:** **What the console's `create` does with its arguments.**

  **A:** closed 2026-09-30, **and the
  engine now answers function 57**. The console cuts the line at `(` and `)`, matches the name with
  `_stricmp`, and the handler cuts the fields at commas, spaces and `)` and does nothing unless all six
  are there; every number goes through `atol`, so they are **whole numbers**, and the **sixth is
  converted and dropped** (`iron3d.dll:0x1003d280`–`0x1003d4d4`). The file is `units/auto/<file>`
  (`0x10103ef4`): all **13** files the install's 19 `create` and `bcreate` lines name are in
  `UNITS\AUTO`, of the 23 there. **The third field is not a height but the heading**: `0x10077520`
  builds a turn about z from its cosine and sine, the unit's x axis to (cos *z*, sin *z*), as a placed
  object's `rotation` does, and stands the unit on the level's probe for the highest landscape or
  building surface **plus 2** (`0x10077562`; the loader's placer adds 1, `0x100774a7`). The clan is the
  index into the level's clan table. The id is new (−1 passed, create bit 2 clear), there is no host
  building, and **create flag 8 is set unless the game is the auto-demo** (`0x1007765a`), so the unit
  takes a free mind of its clan and is not made without one. The handler files it on the clan's SuperAI
  as slot 4's **event 1** (`0x1003d560`), the placed unit's event, **inside the call to function 57**, so
  function 31 counts it and `TAKE_ALL_FREE` takes it. C02 Mission 02's `Mission` handler counts `Enm2`'s
  robots in the same run as its three `create`s (`c2m2p` nodes 40–53). *Measured*: every shipped
  `create` finds a mind free at the start, the two `Enm2`s having none placed. The engine files each
  unit with its clan's list during the call and makes it as the run ends; the recording's
  reinforcements now arrive for `Enm2`, and the bonus objective waits for them
  ([15-behaviour](evidence/functions.md#what-the-consoles-create-bcreate-and-death-do)).

- **Q:** What the AI's design pick takes as its candidates, and how it ranks them

  **A:** raised and
  closed 2026-10-01 from the names two recordings give the enemy's builds, **read** and **measured**.
  - *Seen*: on C03 M02's easy level every enemy build the target panel names is wheeled or tracked
    ("Let's Play - Parkan: Iron Strategy", Part 6.5: MTW-3, SWW-5, LWW-8, LWW-9, MTW-10, SWW-10,
    SWW-19, MWW-21; Part 6: MTW-3 to -5, LTW-6, some two dozen SWW). The engine built small flyers and
    walkers.
  - **The byte at a design record's `+0x104` is the clan's research.** The fill never writes it;
    `ai.dll:0x10010f90` does, walking each unmarked scheme's nodes against the clan's own tree and
    setting the byte when every part is researched and in the tree. It runs when the tree is handed
    over, when function 43 loads the store, and each time function 41 orders a research; not at the
    pick.
  - **`SELECT_SMALLEST` is not the last of the ranking**: the loop at `0x10010b73` takes the
    best-ranked design of size class 2 or less.
  - **The two floats.** Property 54 is the nodes' life ÷ the armour's linear factor, plus the
    deflector's values × the shield's (`Control.dll:0x100138b0`); the gun total is each gun's round
    damage ÷ magazine × rounds left (`Behavior.dll:0x1001ccb0`), a damage and not a rate. Both match
    the 77 records the game itself writes to `preload.lda`, 70 of 70 robots to 1e-7 and 77 of 77.
    docs/15's "the divide never happens" was wrong.
  - *Measured* over the nine by-name scripts' 11 clans and 59 warrior designs: a clan may build 7
    (`data`, `scream`), 11 (`c2m3e`), 27 (`c1m4e`, `c3m1e`), 28 (`c2m1e`), 43 (`c4m2e2`) or 44
    (`c3m2e`, `c3m2e2`). On C03 M02 Enemy 2's pick is `23_swhl1.dat`, a Small Wheel, and Enemy 1's
    seven on easy are four large tracked, two large wheeled and one medium tracked: no walker and no
    flyer. The control: unflagged, every clan's best would be `lwing1`.
  - **What the factory refuses** (`M_Task_Construct`'s start, `Behavior.dll:0x10029ba0`): no free
    mind; a scheme that will not open; a chassis larger than the factory or of no known size; and,
    for a paid bot only, a part not researched in the clan's tree. Never ore or power. No shipped clan
    is starved by a refusal.
  - The engine was wrong on all three — the candidates, `SELECT_SMALLEST` and the scores — and now
    builds SWW-5, SWW-6 and LTW-3, LTW-4, LWW-5, LWW-6
    ([15-behaviour](README.md), [36-factory](../36-factory/),
    [16-research](../16-research/)). Queued: why Enemy 1's first builds are medium tracked three
    times running, and function 41 in the engine.

- **Q:** [M18] What the engine below a SuperAI does with a problem's action record (`+0x34`,
  function 27): retire, re-raise, or something else, and where it is tested.

  **A:** closed
  2026-10-10: **the first action to come true retires its problem, tested once a takt at its
  head — and the same step ends a problem on its units, which the line's premise left out.**
  Function 27 (`ai.dll:0x100094f1`) pushes a 16-byte record — action, target kind, target and
  a came-true byte — on the list at the problem's `+0x34` (`0x10005530`). One routine reads
  it, the evaluator `0x10005180`, whose one caller is `0x10004f67` (re-read) in the drain's
  step `0x10004ee0`, itself called only from the takt's first walk (`0x100059b0`). The negative
  has its control: twelve sites name `+0x34`, against ten register adds of the group list's
  `+0x4c`.
  - **The five arms** (the table at `0x10005510`): `ACTION_DESTROY`, no object answers the id;
    `ACTION_NOTHING_DOING`, the object **is there** and its order list is empty or headed by
    order 1, 18 or 19; `ACTION_CAPTURE_BUILDING`, the owner word is the clan's number; the two
    group actions, every listed unit gone or on no order at all, an empty group passing. With
    the problem's `+0x48` at 0 the first to come true retires it through `0x10005010`; nothing
    shipped sets `+0x48`, its one writer, function 42 (`0x1000c168`), storing only a 0 and no
    script calling 42.
  - **The unit rules**, with the unread `+0x20` the unit count: with a drain above 0, a solving
    problem holding no unit or an unstarted one holding some (`0x10004efa`–`0x10004f15`);
    solving with every unit gone (`0x100056c0`); a critical unit lost with none left critical
    (`0x10005650`). Retiring lets the units go through `0x100050f0` → `0x10003e80`: in an AI's
    clan (brain `+0x380` = 2) each is given order 9, `ORDER_ROBOT_REPARE`, replacing.
  - **The engine was right in kind and place and wrong in detail**: it counted a unit that had
    gone as having nothing doing, did not excuse orders 1, 18 and 19, failed an empty group,
    let a destroyed building satisfy `ACTION_DESTROY`, and had none of the unit rules and no
    release order. All are in; the three M18 rows are one, for what a building makes of order
    9, queued ([15-behaviour](evidence/planner.md#what-ends-a-problem)).

- **Q:** [M18] What `fn8(ST_SOLVED)` leaves behind, and what the repeated `_Start` pass excludes:
  as read, a handler that returns without setting a state has the pass offer its problem again
  for ever.

  **A:** closed 2026-10-10: **nothing, and nothing — the page had the pass's flag
  backwards.** The setter (`ai.dll:0x10005710`, re-read) calls the retire `0x10005010` for
  `ST_SOLVED` and `0x10005040` for `ST_UNSOLVED` and only then writes the state into the freed
  record; a solved record's code is 0, so the raise's duplicate test (`0x10004c50`, three
  compares and never the state) cannot match it. The pass's byte `0x10054c74` is cleared once
  at entry (`0x10001bf8`), set for each handler that leaves its problem neither solved nor
  solving (`0x10001e22`), and the loop repeats while it is **clear** (`0x10001e37`–
  `0x10001e3d`, re-read): the pass goes down the weights only while every handler started or
  solved its problem, and **stops at the first that did not**. There is no endless loop, and a
  weight of 0 or less is never started (`0x10001d6f`). The raise, read with it: meeting a
  standing problem at a weight not below its own it re-weights it, replaces its *p3* and
  reloads its life, and a lighter raise does nothing (`0x10005bbd`–`0x10005c04`).
  - *Measured* over the 58 scripts: `fn8` is called 179 times, 122 `ST_SOLVING`, 57
    `ST_SOLVED` and no `ST_UNSOLVED`; 41 of the 72 `_Start` handlers have a way through with
    no `fn8`, all nine `PBM_ROBOT_NEEDED_Start` among them, and as read each ends the takt's
    pass; all 176 raises pass a weight above 0.
  - **The engine was wrong on three counts**: it kept an unsolved problem, ran every weight
    every takt under a cap of 64 rounds, and reloaded the life on any re-raise without
    touching the weight or *p3*. Both rows are gone; the 64 stays as a guard, the game's loop
    having no bound
    ([15-behaviour](evidence/planner.md#the-planner-when-a-_start-runs-and-when-a-_continue),
    [23-economy](../23-economy/evidence/ore.md#the-bot-limit-is-the-clans-mind-count)).

- **Q:** [M18] What a building makes of the order a problem lets its units go with: order 9, the factory a build's problem held among them, and what `M_Task_Reload` does on a building and to a build under way.

  **A:** closed 2026-10-31, read, **and the premise, the fourteenth round's, was wrong: a building is given no order.** `ai.dll:0x10003e80` tests the unit's id for a sign (`0x10003ea3`) before it builds order 9, and a building's logical id carries the top bit, 568 of 568 placed non-units against 0 of 296 units. A factory let go keeps its build, and the next `_Start`'s `fn15`, `INSERT_ORDER_TO_END` as all 9 construct orders are, joins the list behind the running task (`Behavior.dll:0x10017936`). `MBehaviour::Capture` empties the order list and task stack (`0x10008f11`, `0x10008f26`), which also answers how a capture ends order 12. The engine would have handed order 9 to an emplacement and dropped a second order while a build ran; it now does neither ([15-behaviour](evidence/planner.md#what-ends-a-problem), [36-factory](../36-factory/)).

- **Q:** [M18] What lowers function 11's per-type counters, the seven at the brain's `+0x3e0`..`+0x3f8`.

  **A:** closed 2026-10-31, a negative with its control: **nothing lowers them**, and they are the SuperAI's `+0x3e0`.. and the brain's `+0x364`.., the line having the coordinates crossed. A byte search of all fourteen displacements finds seven `inc`s (`ai.dll:0x10001964`–`0x100019a9`), seven reads (`0x1000c733`–`0x1000c810`) and the constructor's seven zeros (`0x10005814`–`0x10005838`), the rest being stack slots and a plain 1000; the control is `+0x3d8` at 65 sites, `+0x3dc` at 6 and `+0x854`, the clock the save carries. So function 11 answers 1 when the current count reaches `dMax*` or the ever-filed count a bar: 1 for a mine, storage, factory, Outpost, research centre and large tower, 3 for a medium tower, and a clan that once held a mine never asks for another. 3 of the 11 calls can meet a bar (`c4m2e2`, `scream`), and no script writes a `dMax*` but `dMaxBuilder`. Functions 37 and 67, which fell out, carry their own radius of 250 and measure a building's guard, not who is against it (`0x1000cf9d`, `0x1000ef7a`), and function 14's capturer is exactly `ROBOT_BATTLEUNIT`. The engine was wrong on all of them ([15-behaviour](evidence/functions.md#function-11s-two-bars)).

- **Q:** A capture want that nothing ends: *derived* 2026-10-10, not run in play, it stands for the rest of the mission asking for the clan's fastest design, which would have Enemy 1 build small flyers on C03 M02 once the player takes its generator, which neither recording shows.

  **A:** closed 2026-10-31, read and run, in the game seen only by absence: **it stands, and the flyer is drawn and never made.** `MBehaviour::Capture` sends event 7 to the old clan's SuperAI (`Behavior.dll:0x10008f87`) before writing the new, so `Fort_Captured` raises it. Enemy 1 holds a generator, a mine and a factory and no storage, so taking any of the three stops a paid build: with the generator gone the mine's 24 of battery are flat inside half a minute, and under a KPD of 0.1 it sets what it holds to 0 (`0x1002cff6`). The control is the clan left alone, 2 warbots to 6 in four minutes. Part 6's map panel has the generator at 44:16, the mine at 44:54 and the factory at 52:55; of 1392 OCR lines 59 name a small flyer, all *Comm. Center* or *Builder*, none a *Warrior*. A recording cannot show ore. With it close the two clauses the `AI_*` line carried: the flyers, and Part 6.5's start, a fresh one, as it opens on the campaign menu and the briefing ([15-behaviour](evidence/planner.md#the-capture-want-run)).

- **Q:** [M18] What a strength written into a `DWORD` looks like

  **A:** closed 2026-12-05, read, a
  negative with its control, and the engine right in effect: **a script never sees a float's bit
  pattern.** Every strength handler passes its value through `_ftol` (`ai.dll:0x1001df70`), into the
  result slot for functions 38, 44 and 45 and through the `DWORD` setter (`0x10013770`) into the out
  operand for 25, 35–37, 40, 47, 64, 67 and 71; the control is functions 3 and 12, which store a raw
  float word, and 66, which takes the float setter. All 39 calls of 44, 38 and 35 assign to a
  `DWORD`. The engine now truncates as `_ftol` does, keeping the low word, and a picker that finds
  nothing writes its starting best, 1e12 (`0x5368d4a5`) coming out 3,567,583,232 for 35, 36, 37, 64
  and 71 and 0 for 47 and 67; read in the same pass, function 38 with `ALL_UNITS` sums every entry
  whose object answers, buildings among them (`0x1000cd8a`–`0x1000cdb6`), where the engine summed
  battle units. *Coordinator re-read*: `fst; call 0x1001df70` at `0x1000d741`
  ([15-behaviour](evidence/functions.md#what-the-functions-do)).

- **Q:** What a new SuperAI after a load does with the seven counts function 11 tests

  **A:** closed
  2026-12-18, **read**: **they start again from the buildings the clan holds standing.** A load
  calls `CreateSuperAI` for every clan whatever the start (`iron3d.dll:0x1006024a` →
  `0x10039170`), and each brain's constructor zeroes the seven (`ai.dll:0x10005814`–`0x10005838`);
  game message 1 then files each saved building whose owner word is not `0xfffe` with its owner as
  event 2 (`0x100603cb`–`0x10060418`), and a destroyed shell, saved, gets no record. So a lost mine is
  asked for again. The engine's saves carried the counts across, history and all; its load counts
  them again now, and Single.01's enemy asks for a mine again once a save made after losing its own
  is loaded. The rest of a SuperAI made anew, its list, base radius and range, is queued
  ([15-behaviour](evidence/functions.md#after-a-load-the-counts-start-again-from-what-stands)).

- **Q:** [M6] How the loader turns a `varset.var` default into a value

  **A:** closed 2026-12-18,
  **read**: **by the C runtime.** One setter (`ai.dll:0x100137f0`) switches on the type: a `DWORD`
  by `strtoul(text, NULL, 0)` (`0x10020fe0` → `0x10020cb0`), so `0x` is hex, any other leading `0`
  **octal**, the text read up to its first bad character, an overflow 0xFFFFFFFF and a minus
  negating; an `int` by `atol` (`0x10020c70` → `0x10020b70`), wrapping; a `float` by `atof`
  (`0x10020af0`) into 4 bytes, the exponent opening on e, E, d or D, with no inf, nan or hex; a `BOOL`
  only on exactly `TRUE` or `FALSE`, anything else reported and left as memory never written. None
  of the 231 shipped defaults tells the readings apart: 100 hex, 66 zero and 34 decimal `DWORD`s, 31
  floats and no `BOOL`. The engine read the shipped data right and other text not; it converts as
  the runtime does now, with an install control over all 231
  ([15-behaviour](evidence/scripts.md#how-a-default-becomes-a-value)). *Coordinator
  re-read*: the two wrappers, `strtoul`'s pushing its unsigned flag.

- **Q:** [M6] What the formula parser does with `N`, `S`, `B` and `A`

  **A:** closed 2026-12-18, **read**:
  **they are functions of one bracketed argument.** The branch at `ai.dll:0x1001543b` pushes them
  onto the operator stack, popping nothing, and wants the next token to be `(` (`0x10015349`), so
  `N(x)` parses and `N x` does not. Every other operator pops while the stacked one's priority is at
  least its own, unary `-` and `!` too, so `2 * -3` leaves `*` with one operand. The tokeniser
  (`0x100160a0`) makes `.5` an empty token that fails the parse, `x^2` one name, and a name holding
  `TRUE` or `FALSE` a literal; the evaluator's stack holds 4-byte floats, and a short stack, or one
  not ending on a single value, leaves memory the game never wrote. The engine's recursive descent
  took `N 2`, read `2*-3` as `2*(-3)` and evaluated in doubles; it is the game's shunting-yard now,
  refusing at load what the game could not evaluate, and all 1379 shipped formulas parse alike and
  all 58 scripts load ([15-behaviour](evidence/scripts.md#the-fml-operators)).

- **Q:** [M6] The single missions' enemies build no towers and do not defend their base

  **A:** closed
  2026-12-18, **read**, and the engine fixed. Function 58 (`ai.dll:0x1000e4ff`, `0x100068b0`) walks
  the clan's list over the ids with the top bit and counts an object that stands within the base
  radius of its centre, is none of 8 Types (the generator, the Outpost, the main teleport, the
  bridge, the ruin and the three bunkers), has `0x20c` clear and an owner word not `0xfffe`, and
  stands below its scheme's top with every part of its next `.dat` researched. Function 18
  (`0x1000a148`) walks a spiral from the base's centre, truncated, rings 150 apart while under 1500,
  stepping |atan(150/r)| while under 2 × 3.1415, and holds a site inside the map's box whose four
  corners ±75 stand on walkable areals, whose corners' mean height is within 20 of the first
  corner's, and that stands at least 250 from every building in the clan's areal-map snapshot,
  every lode no mine claims and every site given in the last 60 s, a static ring of 20
  (`0x1000fb60`). The base radius (`0x10006700`), taken at every takt's head, at each filing and by
  function 68, is the farthest building strictly inside 700 plus 100, held to the range and only
  growing, and function 47's range is a margin on it (`0x1000d90f`). The engine answered 0 for 58
  and for 18 and took the radius from function 68 alone, so `scream`'s stayed 0, and the four
  scripts that pass function 47 a margin of 0 — `scream`, `c1m3e`, `c2m1e` and `c3m1e` — never
  defended their base. Single.01's enemy now reaches `ERROR` at once on its first takt, raises
  `PBM_BUILDING_PROTECT` and a medium tower's `PBM_BUILDING_NEEDED`, and sends its builder to
  (1548, 2001), on the 150 ring; with every part researched, the control, the same takt names
  buildings to upgrade
  ([15-behaviour](evidence/functions.md#function-58-walks-the-buildings-to-upgrade),
  [function 18](evidence/functions.md#function-18-puts-a-building-site-on-a-spiral-about-the-base)).
  Function 40, where the next mine goes, is queued.

- **Q:** What else a SuperAI made anew at a load starts from: its list, its base radius and its
  range

  **A:** closed 2026-12-18, read and measured, **the engine wrong and fixed**. The save's loader
  (`iron3d.dll:0x100a2bd0`) gives the world back at `0x100a2ff4` and reads the AI states last
  (`0x100a347a`); the landscape is the first record in all 6 saves, so the SuperAIs are made, and on a
  load started through slot 5 (`0x1006025b`–`0x100602a1`), before anything is filed, and `Init` runs
  again on an empty list, changing nothing the load does not bring back (the 58 scripts' `Init`
  calls functions 0, 15, 19, 31, 43, 51, 59, 68 and 69 alone). The list starts empty and is filed
  with what stands, buildings as event 2 (`0x100603cb`–`0x10060418`) and units as event 1
  (`0x10060531`–`0x1006058d`), an entry lost before the save gone. The base radius is written by no
  constructor, `ai.dll`'s debug heap filling it with `0xcd` (`0x1001ecf1`); all 9 calls of function
  68 are in `Init` and zero it, and each building filed takes it again. The range is 700, and `Init`
  sets it again from the same constants, as it does function 69's spread and function 43's store (all
  7 and 10 calls in `Init`). The AI state (slot 20, `0x10002400`) raises again only problems of code
  14, `PBM_BUILDING_INF_CAPTURE` (`0x1000214b`), all 14 of whose raises are in `Fort_Captured`, then
  the variables, the clock and the reservations; and the takt's deadline is the heap's fill, read as
  negative (`0x100017b0`), so the first takt runs at once. The engine had carried the list, the
  radius, the planner and the takt across; `Progression::built_anew` does all this now, and
  `a_load_builds_the_enemys_superai_anew_and_its_takt_runs_at_once` pins it. The refiled list keeps
  the engine's own order where the game's is the saved world's walk, a stand-in read since
  ([15-behaviour](evidence/functions.md#what-else-a-superai-built-anew-starts-from)).

- **Q:** [M6] Function 40, where a clan's next mine goes

  **A:** closed 2026-12-18, read, **the engine
  wrong and fixed**. Its second pass (`ai.dll:0x1000d26e`–`0x1000d352`) looks at the mines of the
  clans its table holds hostile, measures the strength within 350 of each mine's own place, and
  answers the logical id of the least held, that strength in its third operand and x and y left
  alone; with none it answers `ERROR` and writes (0, 0). `PBM_MINE_NEEDED_Start` turns an id into a
  `PBM_BUILDING_CAPTURE` of that mine. The engine answered 0, which the handler took for a mine's
  id: on Single.02 both enemies raised a capture of object 0 at 0.551 s and gave no unit an order in
  the first 18 s. Both passes are answered now (`Answers::next_mine`), and the builders go to (2875,
  485) and (300, 2869) at the first takt
  (`single_02s_enemies_send_their_builders_to_the_free_lode_nearest_their_base`, which fails with
  function 40 unanswered). Only `scream` calls it, so only the free-play maps move, and Single.01's
  enemy never asks ([15-behaviour](evidence/functions.md#the-place-list)).

- **Q:** Whether the recorded game's `UNITS\UNITS\AI\` holds the ten `AI_*` designs

  **A:** closed
  2026-12-20, **answered as far as the install and the recordings go, negatively**: neither can say.
  The ranking without the `AI_*` files gives every kind recorded on C03 M02 and neither kind that is
  not, and in this install `AI_L1.dat` and `AI_L2.dat` are byte for byte `32_l1.dat` and `32_l2.dat`,
  the loader testing no name (`ai.dll:0x10010686`–`0x10010715`), all 79 files dated the copy's (narrowed
  2026-10-10). The twenty-ninth round looked at the one design screen the recordings hold, training
  mission 2 at 1:48–2:50, 16 frames: it names the parts, by name and code, and the design only by its
  class (*LFW-X Warrior*), showing no stored design, file or folder; units are named by class and
  count, so `AI_L1` and `32_l1` both read *LWW*. The same frames name the parts, *the control*. The
  engine draws as read, from this install's files
  ([15-behaviour](evidence/designs.md#enm1s-builds-against-the-read)).

- **Q:** What keeps TSW-6 by the bunker at the start of C01 M03

  **A:** (raised 2026-12-24 from checking C01 M03
  against a recording) — closed the same day, read, measured and seen, **the engine wrong in two places: it
  is the bunker's own guard**. The sum behind every script figure of a place's strength
  (`ai.dll:0x10006130`) walks the areal record's units, at `+0xc` and `+0x10` (`0x100061ab`, `0x100061ca`),
  and never its buildings, at `+4` and `+8`. The control is function 35, which goes through the same slot
  (`ArealMap.dll:0x100012c0`), reads the other list (`0x1000c96d`) and ranks what it finds by the buildings'
  types. So `c1m3e` finds its Generator held by 0 at the first takt and sends it the four free warbots
  nearest, ids 10, 11, 12 and 17, and once they are there the bunker is the least guarded: it is asked for at
  74 to 112 s and its two spiders patrol 150 about it. openparkan counted the buildings, so the bunker held
  itself with 7,213 and was never asked for. *Measured* at 1:52 over 30 walk seeds, medium, the hero on the
  recording's way: TSW-6 within 250 m of the bunker in 27, and in none before; standing still, 28 and none.
  The recording has it 90 m off. **The line's two unknowns**: the hero's early kills do count, one of the
  bunker's pair taking TSW-4's or TSW-5's place in the 8 runs where both die; and the call for help has no
  part in it, the nearest hit being 497 m from TSW-6's post, and none of 30 with the call alone. The call is
  modelled now all the same, which ends that half of its stand-in: a unit that is hit, the hero too, calls
  its clan's warriors within 400, and each goes for the hostile warrior, builder or transport nearest it,
  never for a hero (`Behavior.dll:0x1000c260`, `0x10001120`). *Not established*: which side of the bunker
  its patrol has it on at 1:52, west in the recording and in 1 run of 30
  ([15-behaviour](evidence/functions.md#what-a-place-is-held-by),
  [31-packages](../31-packages/evidence/reactions.md#the-call-for-help)).

## Readings since corrected

- **Was:** by `SELECT_BEST_COMBAT` the small `23_swlk1` is worth 228.6 and stands over the large
  `AI_LS_10`, so a ranking of the whole store would have had `Enm1` build small walkers on C03 M02.

  **Now:** 2026-10-01: those were the engine's stand-ins for the two floats, not the game's. By the
  game's own figures `23_swlk1` is worth 50.7 and `AI_LS_10` 4,146, and a bigger chassis beats a
  smaller one almost throughout ([evidence](evidence/designs.md#what-each-select_-scores)).

- **Was:** The SuperAI's function table was counted as 70 slots, from `+0xc`, which cannot
  cover the 73 function ids the scripts use.

  **Now:** 2026-09-13: it is 73 slots from `+0x0`, so function *n* is slot *n*. The count had
  missed the first three stores, which sit before the address it quoted
  ([The function table](evidence/functions.md#the-function-table)).

- **Was:** Function 32's two operands were read as two clans.

  **Now:** 2026-09-14: they are a route and a unit's logical id, on 36 of 36 resolved calls
  ([The mission](evidence/functions.md#the-mission)).

- **Was:** What the target functions score a candidate by was read as a distance, so that 35,
  36, 37, 40, 64 and 71 picked *the nearest*.

  **Now:** 2026-09-18: it is the strength held about the candidate, and they pick the least
  defended ([What the pickers pick](evidence/functions.md#what-the-pickers-pick)).

- **Was:** The strength held about a place was said to sum every object standing there,
  buildings too.

  **Now:** 2026-12-24: the units alone
  ([What a place is held by](evidence/functions.md#what-a-place-is-held-by)).

- **Was:** That `fDifficulty`'s index is `iron3d.dll`'s game level was derived, not read.

  **Now:** 2026-10-10: read, from `CreateSuperAI`'s one caller back to the word `GAME_LEVEL`
  is stored in ([`fDifficulty` is the game
  level](evidence/functions.md#fdifficulty-is-the-game-level-0-05-or-1)).

- **Was:** (2026-09-20) the armour pointer the life helper divides by, `[+0x5b4]`, is never assigned anywhere in
  `Control.dll`, so the divide never happens; the guns' float is *a rate figure*, a guess at the gun's
  value 6; and the hero is worth 0.0589, on his nodes' life with neither the armour nor the shield nor a gun
  counted, so that a two-digit `TAKE_BY_HITS` is a demand for guns no group could meet on armour.

  **Now:** 2026-10-01: the store at `Control.dll:0x1002d7e3` assigns it, and 70 of the 70 robots in the
  game's own store agree with the divide; value 6 is a round's damage, not a rate; and the hero is
  worth 190, so a two-digit amount is an ordinary patrol
  ([What a strength is](evidence/planner.md#what-a-strength-is)).

- **Q:** Whether the game level's ratio reaches the object the design store's fill builds, and so the
  strengths a clan ranks its designs by.

  **A:** closed 2026-10-10: it does not. The fill makes the object for clan 0 with create flags 0, and the
  ratio is given only to the warriors of clans not allied with the player's
  ([The design store's copy](evidence/planner.md#the-design-stores-copy)).

- **Was:** a problem raised with 1 / 0 is ended by a handler's `fn8(ST_SOLVED)` alone, and what the drain's
  step does with a problem's count of units was not followed.

  **Now:** 2026-10-10: an action come true or a critical unit lost ends it as well, and the count is one of
  the step's own tests ([What ends a problem](evidence/planner.md#what-ends-a-problem)).

- **Was:** a `goto`'s operand is a weight. Its commonest value, 26, is `fPry` in `varset.var`, and a
  problem's `_Start` returning a priority would be how a planner ranks its work; the label is where
  a handler stops planning.

  **Now:** it is a node's index, and 26 is node 26. A label is where its gotos land. What ranks a
  clan's work is the problem's weight ([evidence](evidence/scripts.md#the-jumps)).

- **Was:** a statement's trailer is a variable, as all 1379 values are below 231 and the commonest are
  0, 1 and 2, which `varset.var` names `f0`, `f1` and `f2`.

  **Now:** it is the index of a formula in the script's own `.fml`
  ([evidence](evidence/scripts.md#a-statement)).

- **Was:** a node's fifth word is an opcode, one of "six binary operators", which "is the size of a
  comparison set".

  **Now:** it is the relation of an `if`, 0 to 5, and 6 on every other node. The set of six was right
  ([evidence](evidence/scripts.md#the-kind--head3)).

- **Was:** 73, the first word of a script, is a format version.

  **Now:** it is the length of the function table the script was compiled against, which serves as one
  ([evidence](evidence/scripts.md#who-reads-a-script-and-what-73-means)).

- **Was:** the binary will not name the script functions: the handlers carry no strings and index
  structures with no names.

  **Now:** two things were in the way, and neither was the binary. The table had been miscounted, at 70
  slots and not 73, so there seemed to be no mapping to find; and `coverage.py` fused the handlers,
  which have no padding and no direct caller, into two functions of 30 KB, and marked the lot read for
  any site read inside one ([evidence](evidence/scripts.md#naming-the-functions-from-the-binary)).

- **Was:** the five handlers that are neither events nor problems are in a single script each.

  **Now:** `All_Defence` is in seven; `BUILD_MINE`, `Easy`, `Normal` and `Hard` are in one each
  ([evidence](evidence/scripts.md#the-handlers)).

- **Was:** the `.fml` operator table is at `ai.dll:0x10037c90`, its fields right and one record off,
  because the reading started eight bytes before the first name, on the count.

  **Now:** 2026-09-18: that is the count of a dead copy. The live table is at `0x10047c70`
  ([evidence](evidence/scripts.md#the-operator-table)).

- **Was:** openparkan read a `varset.var` default as hexadecimal after `0x`, as a decimal, or as a float
  truncated for an integer type, and refused anything else as 0.

  **Now:** 2026-12-18: it converts any text as the game's C runtime does. No shipped default tells the
  two apart ([evidence](evidence/scripts.md#how-a-default-becomes-a-value)).

- **Was:** the design pick ranks designs of equal score in the store's order.

  **Now:** 2026-12-30: its sort exchanges two entries for each place it fills, and an entry swapped out
  can land behind its equal ([evidence](evidence/designs.md#the-sort)).

- **Q:** What the clan's planner does below a function's first step, where it had been read one call deep: the
  sums at the head of the takt, the look-up functions 35 and 47 make, how function 2 reads its operands, and
  the research walk of the upgrade test.

  **A:** closed 2026-12-31 for those. The sums go into four variables no script reads
  ([evidence](evidence/scripts.md#four-figures-the-game-writes-and-no-script-reads)); 35 and 47 pass over what a
  problem already stands for, and function 2 cuts its life and drain to whole numbers
  ([evidence](evidence/planner.md#a-raise-and-the-standing-problem-it-may-meet)); the upgrade test passes a part
  the tree does not list, which no shipped tree and scheme meets
  ([evidence](evidence/functions.md#function-58-walks-the-buildings-to-upgrade)).
