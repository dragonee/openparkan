# Evidence: how a clan plans

What [planner.md](../planner.md) rests on, under the same headings. Addresses
with no module are `ai.dll`'s; in [What a strength is](#what-a-strength-is) each
passage names the module it is in.

## What a problem is

Status: *read*.

### The record

The record, as the constructor lays it out (`0x10004e50`):

| field | fn2's operand | what |
|---|---|---|
| `+0x00` | 0 | the `PBM_*` code |
| `+0x14` | 1 | the weight, the priority the pass ranks by |
| `+0x24`, `+0x28` | **2** | the life counter, and the value a re-raise reloads it by |
| `+0x2c` | **3** | what each takt takes off the counter |
| `+0x04`, `+0x08`, `+0x0c` | 4, 5, 6 | `p1`, `p2`, `p3`, which function 29 reads back |
| `+0x10` | — | −1 |
| `+0x18` | — | the state, `ST_NONE` |

**The rest of the record** (`0x10004e50`, `0x10004be0`):

| field | what |
|---|---|
| `+0x1c`, `+0x20` | the unit array — 100 entries, allocated at the first attach (`0x100050b2`) — and how many of them the record counts |
| `+0x30` | a byte: a unit marked critical has left the problem |
| `+0x34` | the list of actions function 27 files |
| `+0x48` | how the actions combine: 0 any one, 1 all of them |
| `+0x4c` | the list of groups function 25 opens |
| `+0x60` | the clan's brain |

The brain is not the SuperAI but the object embedded at its **`+0x7c`**, and
every offset below a problem is in its coordinates: its `+0` is the clan's
number, `+0x10` the clan's own unit list (the SuperAI's `+0x8c`), `+0x24` the
problem list (`+0xa0`), `+0x35c` the clan areal map (`+0x3d8`), `+0x380` the
word slot 5 started the SuperAI with (`+0x3fc`) and `+0x390` the design store
(`+0x40c`).

## A clan's turn

### The planner: when a `_Start` runs, and when a `_Continue`

Status: *read*, and *measured*.

A problem is a 0x64-byte record in a list at the SuperAI's `+0xa0`, and the
clan's takt (slot 3, `ai.dll:0x10001780`, every 7000 + rand % 1000 ms:
[34-progression](../../34-progression/evidence/objectives.md#when-the-mission-handler-runs))
walks it four times, in this order:

1. **The drain** (`0x10005910` → `0x10004ee0` per problem). Every problem with
   a code loses its **`+0x2c`** from its **`+0x24`**, and at 0 or below it is
   retired: `0x10005010` lets its units go and zeroes its code, its three
   parameters and its state, which frees the slot. The same step tests the
   problem's units and the actions function 27 filed on it, and any of those
   retires it too: [What ends a problem](#what-ends-a-problem).
2. **The `_Continue` pass** (`0x10001e50`). Every problem whose state is
   `ST_SOLVING`, in list order: it writes the problem's **index** into
   `dCurrentProblem` (`0x10001ea0`) and runs handler
   `[SuperAI + code × 4 + 0x244]`.
3. **`Problems<n>`**, the handler at `+0x89c` that function 33 re-points.
4. **The `_Start` pass** (`0x10001bf0`). It takes the **largest weight** among
   the problems that are neither `ST_SOLVING` nor `ST_SOLVED`, collects every
   problem at exactly that weight into `0x10054ac8`, and for each writes its
   index into `dCurrentProblem` (`0x10001da4`) and runs handler
   `[SuperAI + code × 4 + 0xb4]`. Then it looks at each problem's state again,
   and **it runs another round only if every handler left its problem solving
   or solved**.

**The repeat, read to its condition.** The pass keeps one flag, the byte at
`0x10054c74`. It is cleared **once**, as the pass is entered (`0x10001bf8`,
ahead of the loop's head at `0x10001c04`), and set to 1 for every handler that
returns with its problem's state neither 2 nor 1 (`0x10001e07`–`0x10001e22`).
The jump back to the head is taken while the flag is **clear**
(`cmp [0x10054c74], bl` with `bl` 0, `je 0x10001c04`, at `0x10001e37`). So a
round that started or solved everything it ran goes on to the next weight —
those problems are out of the next round by their state — and **the first round
in which one handler will not start ends the pass**: the rest of that round's
problems are still run, and nothing lighter is until the next takt. The three relocated
references to the byte are these three sites and no other (*measured*).

Two more things the head of the pass decides. The largest weight is found from
**0** with a strict comparison (`0x10001c82`, `and eax, 0x4100`), and a round
whose largest is still 0 runs nothing (`0x10001d6f`, against the 0.0 at
`0x10034280`): **a problem of weight 0 or less is never started.** *Measured*:
all 176 raises pass a weight above 0 — 79 a literal from 0.4 to 0.85, 6
`0.8 + fT` or `0.7 + fT`, and 91 the running problem's own, 89 of them with a
hair added. And a handler is not run while another is running, the byte at the
SuperAI's `+0x78` (`0x10001dcb`).

*Measured* over the **72** `_Start` handlers of the 58 scripts: **41 have a way
through that calls function 8 nowhere**, and one of them, `c5m1p`'s
`PBM_BASE_DEFENCE_Start`, never calls it at all. All nine
`PBM_ROBOT_NEEDED_Start` are among the 41: with no factory they raise
`PBM_BUILDING_NEEDED` a hair above themselves and return. As read, that ends
the takt's pass with the robot problem still unstarted and at the top, so **a
want the clan cannot start holds back every lighter problem** until it is
solved, started or retired — two takts for a 25 / 24 that nothing raises
again. The control is the other 31, every one of whose ways through sets
`ST_SOLVING` or `ST_SOLVED`.

### Who writes `dCurrentProblem` and `dCurrentSender`

**Nothing else writes `dCurrentProblem` or `dCurrentSender`** (*read*). The
SuperAI keeps pointers to the two variables at `+0x868` and `+0x86c`
([Which slot reads and which writes](scripts.md#which-slot-reads-and-which-writes));
`0x10013770` is the value setter and `0x10013570` the getter. Sweeping every
memory operand at those two displacements — **ebp included, because this build
uses it as an object pointer** — returns the constructor's two stores of the
pointers themselves (`0x10001545`, `0x10001560`) and **20 loads**, of which
exactly **three reach the setter**: `dCurrentProblem` at `0x10001da4` (the
`_Start` pass) and `0x10001ea0` (the `_Continue` pass), and `dCurrentSender`
once, at `0x10005d7c`, from the argument of the event dispatcher `0x10005d70`.
The other 17 go to the getter — that is how each function handler finds the
running problem. So the three handlers that switch on `dCurrentSender`
([The jumps](scripts.md#the-jumps)) are reading whoever raised the
**event**, not whoever raised the problem. A sweep that skips `ebp`-based operands misses
`0x10001da4`, and finds one writer where there are two.

**Every event writes it, one that runs no handler too** (*read* 2026-12-18): the
dispatcher stores the id before it tests anything. A unit's report that finds
it in a route sends its clan an event 6 for each such route, which runs nothing
and leaves the unit's id in `dCurrentSender`
([34-progression](../../34-progression/evidence/objectives.md#what-message-6-does)).
*Measured*, over the 58 scripts: the variable's value is an operand in
`Fort_Captured` alone, in 23 calls in 14 scripts, which runs straight after its own
event's write; the three switches in `c2m3e`'s `PBM_BASE_DEFENCE_Start` take its
index, 21, as a handler ([The jumps](scripts.md#the-jumps)).

## Raising a problem

Status: *read*, and *measured*.

### A raise, and the standing problem it may meet

**A raise names its own handlers** (*read*). `fn2` (`0x10009610`) reads its
seven operands and hands them to `0x100059f0` together with **the name of the
variable its first operand is**, `0x1000f6d0` — so `fn2(PBM_BASE_DEFENCE, …)`
looks for `PBM_BASE_DEFENCE_Start` and `PBM_BASE_DEFENCE_Continue` by name in
the script (`0x10011f40`, the suffixes are two strings at `0x1003d770` and
`0x1003d778`) and caches their indices in the two 100-entry tables. **If either
name is missing the raise is abandoned** (`0x10005aa1`, `0x10005aff`): no
record is made and nothing is queued. Then, before the record is pushed, the
list is searched for one with the same code, `p1` and `p2` (`0x10004c50`, three
compares and nothing else: **not the state**), and a match is not raised a
second time.

**What a match does depends on the weights** (*read*, `0x10005bbd`–`0x10005c04`).
The standing problem's weight is compared with the new raise's:

- **the new one is lighter**: nothing. Not the life, not a field;
- **the new one weighs as much or more**: the standing problem takes the new
  weight (`0x10005bdf`) and the new **`p3`** (`0x10005bf7`), and its `+0x24`
  has its `+0x28` **added** (`0x10005070`), so a 25 / 24 raised every takt gains
  one a takt, and stands two more takts or so once the raising stops.

So a heavier want **takes the standing problem over**: its place in the
`_Start` pass's order, and its third parameter — the `SELECT_*` of a
`PBM_ROBOT_NEEDED`, the strength of a `PBM_PLACE_PROTECT`, which is why
`Problems0` can raise the same place every takt with the strength it has just
measured there and have the problem's handlers read it fresh through
`fn29(d2)`. And from then on **the lighter want's raises no longer keep the
problem alive**: `c3m2e`'s `Problems0` asks for a robot at 0.52 by
`SELECT_BEST_COMBAT` each takt, and once its lost building's
`PBM_BUILDING_INF_CAPTURE` has asked at 0.801 by `SELECT_FASTEST`, the 0.52
raise is a lighter one and does nothing.

A new record goes into the first slot whose code, `p1` and `p2` are all 0
(`0x100073e0`, the same three compares against a blank record), and onto the
end of the list when there is none. What is filed is a copy of the raise's own record with
no units, no actions and no groups, whatever the raise's held (`0x10004d00`).

**How the seven operands are read** (*read*, `0x10009610`). The weight is taken as a float.
The life and the drain are taken as whole numbers whatever their variable's type
(`0x10013390`): a float is cut, a text goes through `atol`, a `BOOL` is 1 or 0. Each of the
three details is a `DWORD`'s word or a float's 32 bits as they stand, and 0 for a variable of
any other type (`0x10009738`, `0x100097b1`). *Measured*: all 176 raises pass a float for the
weight and a `DWORD` for each of the others, so no raise needs any of that.

**Two functions look the list up before they name a target** (*read*). Function 35 passes
over a building a `PBM_BUILDING_CAPTURE` stands for (`0x1000c9fa`, code 9), and function 47 a
unit a `PBM_BASE_DEFENCE` stands for (`0x1000d97c`, code 12), both by `0x10006670`: the first
problem of that code with that `p1`, whatever its state or weight. The routine takes two
more details to match, and both calls pass −1, any. So a clan never picks a second time what it
has a problem for already. *Measured*: function 35 is called at 5 places in 5 scripts, which 7
of the 101 clans run, and function 47 at 8 in 8, which 10 run. openparkan asks the same
(`Planner::raised_for`).

One thing the caching does (*read*, `0x10005a3b`–`0x10005a41`): a code whose
`_Start` is already cached is not looked up again, **either name**. A script
that defined a `_Start` and no `_Continue` would have its first raise abandoned
and its second made. *Measured*: no script is in that position — every code's
pair is whole or wholly missing in 58 of 58.

### Its life and its drain

The two numbers a problem is raised with, `+0x24` and `+0x2c` of
[the record](#the-record), are **a life and a drain**, counted
in clan takts of 7–8 s. *Measured* over the **176** raises in the corpus, every
one of which passes two plain numbers:

| a / b | raises | how long the problem stands |
|---|---:|---|
| 25 / 24 | 72 | two takts |
| 5 / 2 | 37 | three takts |
| 1 / 0 | 28 | for ever |
| 15 / 1, 20 / 1, 25 / 1, 30 / 1, 3 / 1 | 26 | *a* takts, 21 s to 4 min |
| 35 / 34, 15 / 14, 14 / 13, 51 / 50 | 13 | two takts |

The commonest shape is *a* = *b* + 1, which leaves the problem exactly **two
takts** unless the script raises it again — and a raise of the same code, `p1`
and `p2`, at a weight not below the problem's own, adds *a* back. So
`PBM_ROBOT_NEEDED`, raised 70 times as 25/24, is a standing request the script
must keep repeating, while the 28 raises of 1/0 — every
`PBM_BUILDING_INF_CAPTURE`, `PBM_BUILDING_PROTECT` and `PBM_PLACE_PROTECT` —
never expire by the counter. What ends those is an action come true, a
critical unit lost, or a handler's `fn8(ST_SOLVED)`
([below](#what-ends-a-problem)).

### Raises that make no problem

**21 of the 176 raises are dead** (*measured*), because the script raises a
code whose handler pair it never defines: 17 of `PBM_ROBOT_NEEDED` in `c1m2e`,
`c2m4e`, `c3m4e` and `c4m2e1`, one of `PBM_BASE_DEFENCE` in `c2m1e`, and three
of `PBM_BUILDING_NEEDED` in `c3m1e`, `c3m2e` and `c3m2e2`. The name lookup
fails and the record is dropped, so four of the campaign's enemy clans ask for
warbots they will never plan for. The control is the other 155, whose pairs all
resolve, and the ten `_Start` handlers that sit in a script which never raises
their code — the mirror image, and harmless.

## What ends a problem

Status: *read*, and *measured*.

Six things, and five of them are tested in one place: the drain's step,
`0x10004ee0`, which the takt's first walk calls for each problem that has a
code. The sixth is the script's own `fn8`.

### Where the actions are kept and read

**Function 27 files a 16-byte record** (`0x100094f1`): the action, the kind of
its target, the target, and a byte it clears. It pushes it on the list at
`+0x34` (`0x10005530`) and leaves 0 in the result. The push has one other
caller, function 20's handler, which no script calls.

**One routine reads the list.** The evaluator is `0x10005180`, and it has one
caller, `0x10004f67`, inside the drain's step; the step has one caller too, the
takt's first walk (`0x100059b0`). Every other site that names the list is a
constructor, a copy, a destructor or one of the two retires clearing it: a
sweep of every operand at `+0x34` and every register add of it, in the record's
own coordinates, returns twelve sites — four constructors and copies, the
assignment, the destructor's two, the two retires, the push, the step and the
evaluator. The control is the group list beside it at `+0x4c`, which the same
sweep finds added to a register in ten places, nine of them in the function
handlers. So an action is tested **once a takt, at the head of it**, before any
handler runs.

### The tests, in order

**The walk, in order** (`0x10005910`). First the clan's own unit list
(`0x10003e40` for each): a unit whose id no object answers, or whose owner word
is no longer the clan's number, is **lost** (`0x10003fc0`) — its mind is freed,
it leaves its problem, and −1 goes into its entry's id and type
(`0x10003ffc`–`0x10004003`), which is what takes it off functions 31 and 34's
count ([34-progression](../../34-progression/evidence/objectives.md#what-takes-an-object-off-the-clans-own-takt)).
Then each problem (`0x10004ee0`):

1. **Solving, and every unit it held has gone** (`0x100056c0`): the count is
   above 0 and every entry it counts is a hole. Asked only of a problem with a
   drain, or a `PBM_MAKE_RESEARCH` (`cmp [ecx], 0xa`).
2. **With a drain above 0, the count at `+0x20`** (`0x10004efa`–`0x10004f15`):
   a **solving** problem that holds **no** unit, or an **unstarted** one
   (`ST_NONE`) that holds **one**.
3. **The life counter**, less the drain, at 0 or below (`0x10004f1a`).
4. **An action come true** (`0x10004f32`–`0x10004fbd`), whatever the problem's
   state.
5. **Solving, with the byte at `+0x30` set** (`0x10005650`): if one of the units
   it still counts is marked critical the byte is cleared; if none is, and the
   count is above 0, the problem ends. Then test 1 again.

Tests 3 and 4 retire through `0x10005010`, which zeroes the code, the three
parameters and the state and clears the action and group lists; tests 1, 2 and
5 through `0x10005040`, which is the same less the third parameter. Either
frees the slot — a free slot is one whose code, `p1` and `p2` are 0 — and
**neither touches the weight, the life, the reload or the drain**. The retire's
four callers are tests 3 and 4 (twice, one for each value of `+0x48`) and
`fn8`; the other's are tests 1, 2 and 5 and `fn8` (*measured*, every relative
call and jump in the module).

### What each action tests

**What each action tests** — the evaluator's five arms, the table at
`0x10005510`. Each first checks the target's kind, and an action filed with the
other kind never comes true. The object is the one the clan areal map's slot 7
answers for the id:

| action | kind | comes true when |
|---|---|---|
| `ACTION_DESTROY` | by logic id | **no object answers the id** (`0x100051df`) |
| `ACTION_NOTHING_DOING` | by logic id | the object **is there**, and its order list is empty (the behaviour's slot 4) or headed by order **1, 18 or 19** — stop, the construction sphere, shut down (`0x10005230`–`0x1000526a`, slot 6 copying the head) |
| `ACTION_CAPTURE_BUILDING` | by logic id | the object is there and its owner word, slot 17, is the clan's number (`0x100052b6`) |
| `ACTION_GROUP_DESTROY` | by group id | no unit the group lists answers its id; a group that lists none passes (`0x10005325`) |
| `ACTION_GROUP_NOTHING_DOING` | by group id | every unit the group lists that answers has an **empty** order list — no order is excused here; a group that lists none passes |

Two things follow that the names do not say. A unit that is gone has not
*nothing doing*: the second arm wants the object. And a destroyed building is
not *destroyed* by the first: its shell answers its id for good
([65534](scripts.md#65534-is-a-destroyed-objects-owner)), so
`PBM_BUILDING_PROTECT`'s `ACTION_DESTROY` on the building it guards, 1 / 0,
stands as long as the mission does (*derived*).

**What an action come true does.** With `+0x48` at 0 the first one retires the
problem at once (`0x10004f96`–`0x10004fbd`). At 1 the step stops at the first
that has not, and retires only when all have (`0x10004fd8`), the byte in each
record remembering the ones already true. **Nothing shipped reaches 1**:
outside the constructors and the copies the field has one writer, function 42's
(`0x1000c168`), and that handler stores its operand only when the operand is 0
(`0x1000c14d`) — a setter that can set nothing. No script calls 42 either; the
control is function 27 beside it, called 147 times.

### Letting the units go

**Letting units go** (`0x100050f0`, from both retires and from function 7).
Each unit the record counts has its problem word cleared and is handed to
`0x10003e80`, and then the array is freed, the count zeroed and the groups
cleared. `0x10003e80` gives the unit **order 9, `ORDER_ROBOT_REPARE`, with
target `0x204`, not defined, replacing its orders** — only when the brain's
`+0x380` is 2, an AI's clan and not the local player's, and only when the
unit's id is not negative (`test ecx, ecx`, `js` at `0x10003ea3`). So an enemy
warbot whose problem has ended goes to refit, whatever it was doing. **A building
is given nothing**: its logical id carries the top bit, 568 of 568 placed objects
that are not units against 0 of 296 units
([The top bit](scripts.md#the-top-bit-is-class_building)), so `M_Task_Reload` never sees
a building by this road.

**A unit's leaving** (`0x10004010`, three callers: a unit lost, a unit attached
elsewhere, a group released). The entry it had becomes a hole, −1; **the count
is not lowered**; and if the unit is marked critical the problem's `+0x30` is
set. The mark is the unit's, the `+0xc` of its own record, written by function
6 alone (`0x10004080`, one caller): a group's fill attaches without it, so a
unit keeps whatever function 6 last said of it. The count goes down in one
place, a group's release, by one for each unit the group lists (`0x1000561e`).

### What `fn8` leaves

**`fn8`** (`0x10009b0d`, the setter `0x10005710`). For `ST_SOLVED` it calls the
retire `0x10005010` and **then** writes 2 into the freed record; for
`ST_UNSOLVED` it calls `0x10005040` and writes 3; any other value it writes as
it stands. So a solved problem keeps nothing the raise's duplicate test could
match — its code is 0 — and the `_Start` pass, which reads the state back, sees
a 2 and counts the problem started. `ST_UNSOLVED` frees the slot the same way
and reads as *not started*. The setter's other two callers are function 5,
which no script calls, and function 65's routine, which marks a
`PBM_BUILDING_CAPTURE` solved as it latches (`0x1001126b`).

### What the scripts do with it

*Measured*, the 58 scripts:

- **`fn8` is called 179 times, 122 with `ST_SOLVING` and 57 with `ST_SOLVED`;
  no script passes `ST_UNSOLVED`.**
- **All 147 `fn27` calls pass the kind their arm wants**: 53 `ACTION_DESTROY`,
  21 `ACTION_CAPTURE_BUILDING` and 19 `ACTION_NOTHING_DOING` by logic id, 30
  `ACTION_GROUP_NOTHING_DOING` and 24 `ACTION_GROUP_DESTROY` by group id. 125
  sit in a `_Start` handler and 22 in one a `_Start` switches to; none in a
  `_Continue`, **44 of whose 72 have no nodes at all**.
- **Function 6 marks 26 of its 54 units critical**: the factory of all 9
  `PBM_ROBOT_NEEDED_Start`, each of which then files `ACTION_NOTHING_DOING` on
  that same factory, and the one unit or building the other 17 problems turn
  on. The 28 it marks normal are all the capturers of
  `PBM_BUILDING_INF_CAPTURE`.
- **One of the 41 `_Start` handlers that can return without a word can be
  holding a unit by then**: `c5m1p`'s `PBM_BASE_DEFENCE_Start`, the one that
  never sets a state, which takes every battle unit the player has into a
  group and sends them to patrol. Its problem is raised 15 / 1, so test 2
  retires it at the next takt and lets them go — in the player's clan, with no
  order. The other 40 either gathered nothing or let their group go again
  (`fn24`) before they returned.
- **12 of the 14 `PBM_BUILDING_INF_CAPTURE_Start` can leave a problem nothing
  ends** (*derived*, and [run](#the-capture-want-run)). With no capturer to send they raise `PBM_ROBOT_NEEDED` by
  `SELECT_FASTEST`, set `ST_SOLVING` and return — ahead of the two `fn27` calls
  at the handler's end — and no `_Continue` files an action. The problem is
  raised 1 / 0 and its capturers are attached `UNIT_NORMAL`, so it has no
  action to come true, no life to run out and no critical unit to lose: it
  stands for the rest of the mission, its `_Continue` sending a capturer at the
  building each time the last one's order is done, and asking for the clan's
  fastest design every takt there is none. The two that do not are `c1m2e`,
  which returns unstarted and so is tried again, and `c5m1e`, which raises
  nothing.

### A build, from start to end

**So a build goes like this.** `PBM_ROBOT_NEEDED_Start` orders the factory,
attaches it as the problem's critical unit, sets `ST_SOLVING` and files
`ACTION_NOTHING_DOING` on it; `_Continue` is empty. While the factory builds,
the problem stands — it holds a unit, its script raises it again each takt, and
the action is false. The takt after the build is done the factory's list is
empty, the action is true, and the problem is retired and the factory let go;
`Problems0` raises the want afresh in that same takt and the `_Start` pass
draws the next design. And a factory captured or destroyed is a critical unit
lost: test 5 ends the problem at the next takt.

**A problem's life running out under a build leaves the build alone** (*read*). It
is the one way a factory is let go with a build under way: a heavier want has taken
the problem over and stopped raising, and the lighter raises do not add to its
life. The factory is given no order, so its `M_Task_Construct` runs on. The want
raised again makes a new problem, and that `_Start` gives `fn15(…, INSERT_ORDER_TO_END,
…)`, as all 9 do: the order joins the list behind the running task
(`Behavior.dll:0x10017936`, started at once only if it is the list's one entry,
`0x10017948`), with its design drawn as it is given. It starts when the running one
ends, and takes its budgets and its mind then. So the list can hold more than one
build, and `ACTION_NOTHING_DOING` is false until it is empty.

The actions are not all that ends a
problem a handler left solving. Three other things in the same step do, and a
solving problem that holds no unit does not last a takt if it has a drain.

## When a clan loses a building

### The capture want, run

Status: *read*, *run*, and *seen*.

**Who is told** (*read*). `MBehaviour::Capture` (`Behavior.dll:0x10008e40`), for a
building, empties the order list and the task stack (`0x10008f11`, `0x10008f26`),
and then hands the behaviour's slot at `+0xcc` (`0x1000d580`) a record whose first
word is 7 (`0x10008f87`), while `+0x4c` still holds the **old** clan's SuperAI: the
new one is written after it (`0x10008fa0`). So `Fort_Captured` runs in the clan
that has just lost the building, with its id in `dCurrentSender`. The new clan's
list gets its entry from the building's record first (`iron3d.dll:0x10032ffa`); the
old clan's takes it off at its next takt.

**The derivation at the end of
[What the scripts do with it](#what-the-scripts-do-with-it) holds, run in play** on C03 M02 with `Enm1`
(`c03_m02s_capture_want_stands_and_its_flyer_is_drawn_and_never_built`). Its
`PBM_BUILDING_INF_CAPTURE` stands 1 / 0 with no action from the takt after the
capture to the end of the run, and asks at 0.801 by `SELECT_FASTEST` every takt it
has no capturer. What becomes of the asking depends on what the clan has left:

| `Enm1` has | what the want does | |
|---|---|---|
| no free mind | `PBM_ROBOT_NEEDED_Start` answers `ST_SOLVED` at once (node 1) | its six minds fill inside four minutes; nothing stands but the capture problem |
| a build under way, no ore | takes the problem over, weight and `SELECT_*`, and the problem stands | the design already drawn is the one in the factory |
| a free mind, an idle factory, no ore | a flyer is drawn and ordered, and stands at no ore | `speed_cpt` in one run, 90.5 ore; `FreeBotNum` is spent on the clan's first build |
| no factory | `_Start` raises `PBM_BUILDING_NEEDED`, which is dead in `c3m2e`, and returns unstarted | it holds back every lighter problem ([the `_Start` pass](#the-planner-when-a-_start-runs-and-when-a-_continue)) |

**So the flyer is wanted and is not made, because the capture has taken what makes
it.** `Enm1` holds three buildings: a generator, a mine and a factory, and no storage.
Whichever of them the player takes, a paid build cannot finish. The factory taken,
there is nothing to build in. The mine taken, the distribution has no holder to draw
ore from. The generator taken, the mine's 24 of battery are flat inside half a
minute, a mine under a KPD of 0.1 **sets what it holds to 0**
([23-economy](../../23-economy/), `Behavior.dll:0x1002cff6`), and at a KPD of 0 it
offers none anyway (`0x1001a8c6`). The control is the same clan left alone, its
two placed warbots become six inside four minutes.

**The recordings agree** (*seen*, the map panel's icons turning from red to the
player's blue, looked at either side of each *"Building is captured"*):

| recording | `Enm1`'s buildings taken | |
|---|---|---|
| Part 6 | generator 44:16, mine 44:54, factory 52:55 | no mine and no ore for the last 8:01 the factory stood |
| Part 6.5 | **factory first**, 13:00, its generator still red at 13:10; the other two by 21:30 | no factory to ask |

Of the 1392 lines the earlier OCR of the target panels holds for the two parts,
59 name a small flyer, and every one of the 59 is a *Comm. Center* or a *Builder*;
**none is a *Warrior***. The highest count of `Enm1`'s either part names is *MWW-23*,
first named at 46:42. Whether it was out before 44:16 is not established, and what
the factory held for those 8:01 is not shown: the recording cannot show ore. That
the game's want stands is read and is seen only by what does not happen.

`Enm2`'s small wheeled warbots are capturers, and its generator goes back to it in
both parts ([34-progression](../../34-progression/)); whether by this want or by its
timed `PBM_BUILDING_CAPTURE` is not separated.

## What a strength is

Status: *read*, and *measured*.

The formula is `ai.dll:0x1000fc70`, five instructions long:

```
strength = (guns + 0.8) × hit points × 1e-5
```

Both floats are the object's own. The control system's
property interface (`Control.dll:0x1000dcc0`, 180 ids, 37 implemented) answers
neither 38 nor 54 — both fall to the default at `0x1000e002`, which returns 0
and leaves the caller's out-pointer untouched. That is not a shipped bug:
**`LoadControlSystem` makes a derived class for every agent kind
but 9**, 0x670 bytes rather than 0x668 (`0x10032290`, constructor `0x10031490`,
vtables `0x1003d298`…), and *its* `ILifeSystem` slot 5 is a second dispatcher —
`0x1000e6c0`, ids 38 to 179, which handles the two and hands the rest down to
the base's (`0x1000e875`). Find the derived class before reading a property
table: the base's silence says nothing about what the object answers.

### The life and the shield

**Property 54 is what the object's life could be, 38 what it has** (*read*).
Both go through one helper, `Control.dll:0x100138b0`, which takes a flag:

| property | the hit points | the shield |
|---:|---|---|
| 54 (`0x36`) | `+0x58c`, the **maximum** summed over the nodes | device query 15, every deflector full |
| 38 (`0x26`) | `+0x590`, the life those nodes **have left** | device query 14, the shield as it stands |

`+0x590` is where the control system accumulates each node's life as it builds
the object (`0x1000fa42`), and `+0x58c` is a copy of it taken while everything
is whole (`0x1000fa7c`); both are rescaled together when a scale changes
(`0x10009f5d`), which is how [26-damage](../../26-damage/) reads a node's life.
**The helper divides the life by what the armour keeps** (*read*, and
*measured*). `[+0x5b4]` is the control system's **armour**: creating a class-27
component allocates a 16-byte record — its owner, 1.0, 0 and 0 — and stores it
there (`0x1002d7b1`–`0x1002d7e3`), then fills it from the part; the damage
routine reads its `+4` and `+8` as the linear and square factors
(`0x10010218`, [26-damage](../../26-damage/evidence/life.md#armour)), the
mass sum its `+0xc` as the rating (`0x1000fbac`) and the unit box's defence its
`+4` (`0x100139b0`). The helper divides the summed life by that same `+4`
(`0x100138e6`), the share of a small hit the armour lets through, and answers
`FLT_MAX` for an armour that keeps nothing (`0x1001391c`). So

```
property 54 = Σ nodes' life at full ÷ armour's linear factor
              + Σ deflector values 0–5 × shield value 0
```

and an object with no armour fitted is not divided. The
game's own figures say the divide happens: over the **70** robots among the
store's 77 records ([What the store holds](designs.md#what-the-store-holds))
the formula above, on the parts as shipped, gives the float the game wrote to 1
part in 10 million, **70 of 70**. `23_swlk1` is 5,414 points of nodes under an
armour that keeps 0.6236 and a 1,700-point shield behind a deflector of six
0.8s: 8,681.6 + 8,160 = **16,841.6**. The 70 are worth 1.6 to 6.1 times their
nodes' own life.

### The guns

**The other float is the unit's guns**, `IGameObject` variable `0x204`'s `+4`
(*read*, and *measured*). The variable getter is `MBehaviour`'s own switch
(`Behavior.dll:0x1000a490`, the one [23-economy](../../23-economy/evidence/ore.md#how-ore-reaches-a-consumer)
reads the ore ids off); id `0x204` (`0x1000a7b1`) hands back `&[MBehaviour +
0x674]` and, before it does, **recomputes the second word of that pair**: it
refreshes the unit's weapon table from its machine (`0x1001c1a0`) and then sums
over it into `+0x678` (`0x1001ccb0`):

```
guns = Σ over the guns whose magazine is not 0:
       the round's damage ÷ the magazine × the rounds left
```

The three figures are a gun row's `+0x0c`, `+0x28` and `+0x3c`:

- `+0x0c` is the gun's **value 6** (variable interface slot 6, id 6), its
  `+0x174`, the damage of the round its link made
  ([14-controls](../../14-controls/evidence.md#ids-5-and-6-are-damage-a-second))
  — the round's nodes' hit points plus their explosions' damage. It is taken
  **once**, when the row is filled (`0x1001b50c`–`0x1001b51b`). The refresh
  reads value 6 again into `+0x40` and zeroes that copy for a gun whose node is
  dead (`0x1001c33a`–`0x1001c376`), and the sum does not read `+0x40`.
- `+0x28` is the **magazine**, query `0x800`, converted as an **unsigned**
  word (`0x1001b53c`–`0x1001b571`).
- `+0x3c` is the **rounds left**, query `0x700`, converted the same way on
  every refresh (`0x1001c306`–`0x1001c328`).

So a gun counts one round's damage while its magazine is full, less as it is
shot off, and nothing once it is empty; and an unlimited gun, whose −1 reads
4,294,967,295 on both sides of the division, always counts one round whole. A
builder's tool is on the table and has no value 6: `sml_bldr`, a 150-point gun
and a tool, totals 150. This is **a damage, not a rate**: the interval plays
no part. *Measured*: Σ of each gun's round's damage, the clip's round where a clip
is fitted, is the store's `+0x114` on **77 of 77** records, and the game's
figure for `41mtrk1`, two 500-point guns on clips of 60, is 999.99994: the
division comes first, in single precision.

A strength is fresh on every ask, and an unarmed machine still counts: the 0.8
is what it is worth without a gun.

### What it has left, and what it would have at full

**The cached form and the live one do not measure the same thing** (*read*).
The clan areal map's contact record is 40 bytes and
`ArealMap.dll:0x10006e40` fills it from four interfaces at once: the logic id,
Type and clan at `+0`/`+4`/`+8` (`IGameObject` slots 12, 14 and 17), the
position at `+0xc`, and then **`+0x18` property 54, `+0x1c` device query 6,
`+0x20` property 38, `+0x24` variable `0x204`'s `+4`**. `ai.dll:0x10006130` sums
`(+0x24 + 0.8) × +0x20 × 1e-5` — property **38** — while `0x100065e0`, which
fetches one object by logical id, asks property **54**. So *how strongly a
place is held against you* is measured on what its defenders have **left**,
and *what your own group is worth* on what it would have at **full**. That
also names the three numbers [31-packages](../../31-packages/evidence/tasks.md#what-it-scores-slot-13-0x1002d390-and-lets-through-slot-12-0x1002d250)
weighs in every engagement score: its *a*, *b* and *c* are the life left, the
life at full and the guns' damage, so `2 − (a + 1) ÷ (b + 1)` is 1 on a whole
target and rises towards 2 as it is shot apart.

### The design store's copy

**The design store scores a design the same way** (*read*, and *measured*). Its
per-design fill (`ai.dll:0x10010c30`) builds a real object from the scheme
(`ArealMap.dll:CreateObjectFromScheme`) and reads five figures off it into the
0x124-byte record: `+0x108` the Type word, `+0x10c` property `0x201` (the size
class), **`+0x110` property 54**, **`+0x114` variable `0x204`'s `+4`**, `+0x118`
property 145 (the live top speed). Those are three of the six floats
`SELECT_*` chooses between ([What each `SELECT_*` scores](designs.md#what-each-select_-scores)).
The fill also computes the strength itself and drops it — the three calls
around it (`0x10010daa`, `0x10010db4`, `0x10010dcd`) are stubs that `ret`, a
trace that was compiled out. And because the game writes those records to
`preload.lda`, the store is where both floats above can be checked against the
game's own arithmetic: property 54 on 70 of 70 robots, the gun total on 77 of
77 records, and property 145 on 70 of 70, which is the constructor's own
speed for the unit box ([38-designs](../../38-designs/)).

**The game level's ratio
([26-damage](../../26-damage/evidence/life.md#the-difficulty-ratio)) does not reach
the object the fill builds** (*read*, and *derived*). The fill
hands `CreateObjectFromScheme` the path, a matrix whose sixteen floats are all
1.0, and then 0, 0, −1, −1, 0 and −1 (`0x10010c4e`–`0x10010ce3`): **clan 0,
create flags 0**, no host, no id. So the object takes no mind, and it is the
clan's whose number is 0 whichever clan's store is being filled — the
player's, in all 9 missions where a clan builds by name (*measured*). The
ratio is given to the warriors of clans not allied with the player's and never
to its own, so every clan's store holds the figures at ratio 1 on every level,
which is what the install's file holds. And had it reached them it would not
have scaled them alike: property 54 adds a shield the node's ratio does not
touch.

## What strengths come to

### What a `TAKE_BY_HITS` amount is worth

Status: *measured*, and *derived*.

The scale is only useful with a number beside it. The store's 59 warriors run
from 0.065 for an unarmed small flyer, through 7.6 to 11.3 for the tiny
designs, 13 to 147 for an armed small one and 250 to 459 for a medium, to
2,573 to 14,878 for a large — and five orders of magnitude on for the winged
missiles ([What the store holds](designs.md#what-the-store-holds)).
The same two formulas over all **374** robot assemblies under `UNITS` (*derived*:
the formulas are checked on the store's 70) give the **19** heroes 182.6 to
229.1 — `hero11` is 21,782 hit points, 7,354 of nodes under an armour that
keeps 0.6236 and 9,990 of shield, and 870 of guns, so **189.7** — and the 311
warriors a median of 213.

So a `TAKE_BY_HITS` amount of 25 is one armed small warbot, 150 the strongest
small one, and 500 two mediums; **the hero alone, whole, is worth 190**.
A two-digit amount is an ordinary patrol.

Where the amount comes from, over all **74** `TAKE_BY_HITS` calls — every one
of them passing `dTemp3` (*measured*):

| the amount was last written by | calls |
|---|---:|
| `fn29(d2)`, the running problem's third parameter | 30 |
| a formula: `dBuildingProtectHits − dT2`/`− dTemp`, `dPlaceProtectHits − …`, and one 0 | 27 |
| `fn44`, the strength standing about a place | 13 |
| `fn38`, a clan's battle units' summed strength | 4 |

So **17 of the 74 are a strength the engine has just measured**, and most of
the 30 out of the problem are one at second hand: six codes pass `dTemp3` as
their third parameter (`PBM_BUILDING_CAPTURE`, `PBM_BASE_DEFENCE`,
`PBM_BUILDING_PROTECT`, `PBM_PLACE_PROTECT`, `PBM_ATTACK_UNIT`,
`PBM_BUILDING_ATTACK`), and of those 37 raises **12 hand it straight from
`fn44`** and 5 more scale what `fn44` left (`dTemp3*1.5`, `dTemp3*2.5`,
`dTemp3 + 0.5*dTemp3`), while 16 carry whatever an earlier handler left in the
variable.

Only the 27 formulas are authored numbers, and they are small. `varset.var`
declares both `*Hits` variables 2,000,000; every script overwrites them, with
0, 10, 15, 16, 25, 51, 55, 100, 150, 250, 500 or 9,999,999, twice with
`20 + 55·fDifficulty` and once with `100 − 40·fDifficulty`.
