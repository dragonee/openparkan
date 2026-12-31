# Evidence: the mission scripts

What [scripts.md](../scripts.md) rests on, under the same headings. Addresses with no
module are `ai.dll`'s. A **node** here is what the page calls a line.

## The file

`MISSIONS/SCRIPTS/` holds 58 `.scr` files, from 286 bytes to 21050. `ai.dll` loads
and runs them. All 58 read end to end with nothing left over, 677 handlers and
6065 nodes, and every one of their 9239 operands resolves against the symbol
table the game ships beside them (*measured*).

### The records

Three words, then one record per handler, each carrying its own node list.

```
int32   73, the length of the function table
int32   handler count
handler x count:
    int32   name length
    char    name[length]                 not terminated, not padded
    uint8   always 0
    int32   index, 0 upward in file order
    int32   node count
    node x count:
        int32   head[0]                  function id, or -1
        int32   head[1]                  destination variable, or -1
        int32   head[2]                  source variable, or a number, or -1
        int32   head[3]                  kind, -1..6
        int32   relation                 an if's comparison 0..5, else 6
        int32   operand count
        int32   operands[count]
        int32   trailer                  formula index, or -1
```

Nothing is aligned and nothing is padded: a name of 18 bytes leaves everything
after it on an odd offset, which is why a naive scan for `int32` records finds
nothing. The first word is **73** in all 58 files, the byte after a name is
**0** on all 677 records, and every handler's index is its own position.

The loader is `0x10011b20` (*read*). It reads the first word into the
interpreter and allocates that many four-byte slots, then reads handlers into
0x14-byte records and nodes into 0x20-byte ones, keeping the four head words,
the relation, the operand list and the trailer. It also reads the name's
terminating byte, which is what the `0` after a name is.

A script carries 9 to 37 handlers and 1 to 585 nodes.

### Who reads a script, and what 73 means

Not `Behavior.dll`. **`ai.dll`** carries `.scr`, `.var`, `.fml` and
`MISSIONS\SCRIPTS\`; `Behavior.dll` carries `ResTree` and owns the research
tree instead.

The first word is **the length of the function table the script was compiled
against** (*read*). The SuperAI constructor allocates `word × 4` bytes, writes
73 handler addresses into them (`0x1000128a`), compares the word with 73
(`0x100014f9`) and on a mismatch prints

> `(AI.DLL) ERROR: Scripts are not up to date ! Get newer version from REL\MISSIONS\SCRIPTS`

— and carries on: the table is copied into the interpreter either way
(`0x10011e70`). 73 serves as a format version, since a script built against a
shorter table would name functions that moved, but the number itself is a
count. Nothing in the corpus carries any other value.

### Naming the functions from the binary

The handlers carry no strings and index structures with no names, so what a
function is has to come from what its handler does. Two things make that possible.

- **The id is the slot.** The table has 73 slots, and the operand counts line
  up 55 of 57 ([The function table](functions.md#the-function-table)).
- **The handlers can be told apart.** They have no padding and no direct
  caller, so by its calls alone `0x10007fd0`..`0x1000f4d7` reads as two
  functions of 30 KB, and a site read inside one would mark the lot read.
  `coverage.py` believes a run of six or more code addresses stored by code, as
  it believes one stored in data; that adds exactly the 72 handlers calls do not
  find and two comparators in `Ngi32.dll`, and nothing else.

Taken so, the handlers are short and their helpers shorter, and the SuperAI
names its own fields: the constructor links `dMaxBuilder` into `+0x870`, so the
handler that reads `+0x870` for `ROBOT_BUILDER` is checking a limit. The engine
side of the object calls is mostly not followed: slot 17 is an owner, and
property `0x201`, the size class ([What the store
holds](designs.md#what-the-store-holds)), is 1 or 2 on a unit functions 13, 14
and 48 count as a capturer. That is why the table of what each function does
stops one call deep.

### What `.trf` turned out to be

The 29 `.trf` archives beside the scripts are no part of them: they are the
**research tree**, `Behavior.dll`'s `ResTree`
([16-research](../../16-research/evidence.md)): `TRF6` is 395 part ids (`e_gun_bc_05`), `TRF7` weapon
codes (`L80mmRG`), `TRF8` display names (`Large Rail Gun`), `TRF9`
descriptions, `TRFA` stat templates for a UI panel
(`@G@Weight @B,weight,G,t,5,1@`). `TRF0` being 14720 bytes — 64 × 230, against
an operand ceiling of 228 — is a coincidence, and a good reminder that a
number landing in the right range is not evidence.

## The handlers

Two kinds, and the names tell them apart.

**Nine are the engine's own**, and they are in **every one of the 58 scripts**:

| | |
|---|---|
| `Init` | set the mission up |
| `Problems0` | the AI's problem set |
| `Mission` | the mission itself |
| `Fort_Task_Complete`, `Fort_Captured` | the base; the second runs in the clan that has just lost a building ([The capture want, run](planner.md#the-capture-want-run)) |
| `Mech_GeneratorFound`, `Mech_Mineral_Found`, `Mech_Task_Complete` | the units |
| `Hero_Teleported` | the player: a hero at a main teleport's out place ([27-ownership](../../27-ownership/evidence.md#teleport-out-0x4000)) |

That they are universal is what makes them the engine's rather than a
mission's: a mission cannot omit one. The SuperAI constructor looks up
`Mission`, `Problems0`, `Mech_GeneratorFound` and `Fort_Task_Complete` by name,
and reports "Script error - details in ai.log" when either of the last two is
missing (`0x1000160b`, *read*); function 33 can replace `Problems0` with any
`Problems<n>`. `Init` runs once, from SuperAI slot 5. `Mission` runs from
slot 9, at most every 2 s, and the game frame calls that slot only for the
local player's clan. The problem handler runs from the clan's takt, every 7 to
8 s. See [34-progression](../../34-progression/evidence/objectives.md#when-the-mission-handler-runs).
The other six run when an event reaches the clan
([27-ownership](../../27-ownership/evidence.md#teleport-out-0x4000)).

Five more names are neither — `All_Defence`, in seven scripts, and
`BUILD_MINE` and the difficulty handlers `Easy`, `Normal` and `Hard`, in one
each. They are **subroutines**: nothing calls them by name, and they are exactly
the handlers the kind-4 jump reaches (*measured*, [The jumps](#the-jumps)).

**The rest are AI problems**, prefixed `PBM_`, and they come in halves. Every
`PBM_X_Start` in a file has a matching `PBM_X_Continue` — **across all 58
files, without a single exception**. The engine is why: function 2 raises a
problem by the *name* of the variable it is given, appending `_Start` and
`_Continue` (`0x1003d770`) and looking both handlers up; if either is missing
the problem is not raised (`0x100059f0`, *read*). So a problem is written as a
pair: what to do when it is raised, and what to do while it lasts.

Fourteen problems appear across the corpus, and a script carries 0 to 13:

| problem | scripts | | problem | scripts |
|---|---:|---|---|---:|
| `PBM_BUILDING_INF_CAPTURE` | 14 | | `PBM_BUILDING_ATTACK` | 4 |
| `PBM_ROBOT_NEEDED` | 9 | | `PBM_N_OPTIMAL_TRANSPORT` | 4 |
| `PBM_BASE_DEFENCE` | 8 | | `PBM_BUILDING_NEEDED` | 2 |
| `PBM_BUILDING_PROTECT` | 7 | | `PBM_MAKE_RESEARCH` | 2 |
| `PBM_PLACE_PROTECT` | 7 | | `PBM_MINE_NEEDED` | 1 |
| `PBM_ATTACK_UNIT` | 6 | | `PBM_N_E_ENERGY` | 1 |
| `PBM_BUILDING_CAPTURE` | 6 | | `PBM_UPGRADE_NEEDED` | 1 |

## The variables

### The vocabulary: `varset.var`

The 9239 operands run 0 to 228 and are never negative. They are not indices
into the script that holds them — **49 of the 58 scripts name an operand at or
past their own node count**, and the ceiling is the same 228 whether a script
holds 17 nodes or 585. So the vocabulary is shared.

It is shared in the most ordinary way imaginable. `MISSIONS/SCRIPTS/` holds one
`varset.var`, it is plain text, and it documents its own format on line one:

```
//VAR( Type, Name, DefValue, Minimum, Maximum, Comment)
//STRING( Size, Name, DefValue, Comment)

VAR( float, f0, 0)
VAR( float, f1, 1)
...
VAR( DWORD, ClanBaseX, 950);
VAR( DWORD, ClanBaseY, 1000);
VAR( DWORD, ClanID, 0);
```

**231 declarations, and the index is the position.** Every one of the 9239
operands indexes it and none falls outside. The first node of `Init` in the
first script reads 224, 225, 226 — `ClanBaseX`, `ClanBaseY`, `ClanID`, which
function 19 fills in.

Read the file in order or not at all: eleven declarations end in a stray `;`
and four of those sit in the middle, so a parser that drops them shifts every
index after it.

**Two types are declared and a third is only documented.** All 231 are `VAR`:
**200 `DWORD` and 31 `float`**, and the `STRING(...)` form the header
advertises is never used once. The interpreter holds six, and names them in a
table of its own (`0x10037688`, *read*): **0 `void`, 1 `int`, 2 `BOOL`, 3
`float`, 4 `char*`, 5 `DWORD`**. The getters agree — `0x10013190` loads a type-3
value with `fld`, a type-5 one zero-extended with `fild qword`, and tests a
type-2 one against zero. A variable is a 0x30-byte record with the tag at `+8`
and its value behind the pointer at `+0x20` (`0x10002d30`).

### How a default becomes a value

Status: *read*.

The loader (`0x100174a0`) cuts a declaration into its fields and hands the default,
the minimum and the maximum as text to one setter (`0x100137f0`, called from five
places), which switches on the type (`0x10013a64`) and converts all three alike with the
C runtime the module links in:

| type | the call | what it reads |
|---|---|---|
| 5 `DWORD` | `strtoul(text, NULL, 0)`: the runtime's `strtoxl` (`0x10020cb0`, through `0x10020fe0` with base 0 and the unsigned flag) | white space; one `+` or `-`; then **base 16 after `0x` or `0X`, base 8 after any other leading `0`**, else base 10, to the first character that is not a digit of the base. No digit is 0; a value past 32 bits is `0xFFFFFFFF`; and a `-` negates the word, that one included |
| 1 `int` | `atol` (`0x10020b70`, through `0x10020c70`) | white space, one sign, decimal digits, the total taken ten times over and wrapping with no test of overflow |
| 3 `float` | `atof` (`0x10020af0`) into a double, stored as a 4-byte float | white space, then the runtime's decimal scanner (`0x10030c60`): a sign, digits, a point, digits, and an exponent that **`e`, `E`, `d` or `D`** begins (its character table at `0x100316ba`); no `inf`, no `nan`, no hexadecimal, and whatever follows the number ignored |
| 2 `BOOL` | none: the text compared with `TRUE` and `FALSE` whole (`0x100138eb`, `0x10013917`) | 1 or 0; anything else is reported, *BOOL is neither TRUE nor FALSE :(*, and the four bytes behind the value's pointer are left as the allocator gave them (`0x10013938`) |
| 4 `char*` | none | the bytes copied |

Any other tag gets zeros. A default with no digit at its head is 0 as an integer and
0.0 as a float, and a leading zero makes a `DWORD` octal: `010` is 8, and `08` is 0.

*Measured*: none of the shipped defaults meets a difference. Of the 200 `DWORD`s, 100
are hexadecimal after `0x`, 66 are `0` and 34 are decimals with no leading zero; of the
31 floats, 21 are whole numbers and 10 carry a point, with no exponent and no sign; no
declaration is a `BOOL`. The engine converts as the three calls above do, for any text.

### Which slot reads and which writes

`head[1]` is the node's **destination**, and the corpus proves it rather than
suggesting it. All 2504 non-null values are valid indices, and **not one of
them names any of the first 23 declarations** — while the operands read those
freely. Those 23 are exactly the things you cannot assign to:

| | |
|---|---|
| `f0`–`f9` | the float literals 0 to 9 |
| `d0`–`d9` | the integer literals 0 to 9 |
| `dCurrentProblem`, `dCurrentSender`, `fDifficulty` | written by the engine ([`fDifficulty` is the game level](functions.md#fdifficulty-is-the-game-level-0-05-or-1)) |

**Four more are written by the game and are not on that list**, `dTechnologyFactor`,
`dBaseFactor`, `dUnitBattleFactor` and `dArealFactor` ([below](#four-figures-the-game-writes-and-no-script-reads)).

That last row is confirmed from the other side: the SuperAI constructor
resolves `dCurrentProblem` and `dCurrentSender` by name right after the table
gate and keeps pointers to them at `+0x868` and `+0x86c`, along with ten more —
the six `dMax*` limits, which function 11 compares against, and four factors
(`0x10001535`, *read*). So a node reads its sources and writes its
result, and 3561 of the 6065 write nowhere at all.

The same table serves the `.fml` formula files beside the scripts: of the 15
identifiers they use, 11 are `varset.var` declarations and the other four are
the format's own keywords (`FUNCTION`, `FormulaSet`, `export`, `file`).

### Four figures the game writes, and no script reads

Status: *read*, and *measured*.

The clan's takt ends its first walk by writing four variables (`0x100063f0`, called at
`0x100059d3`), 7 to 8 s apart, for every clan with a script:

| variable | what is written | the SuperAI's pointer |
|---|---|---|
| `dTechnologyFactor` | 1000 for each entry of the clan's own list whose Type is exactly `0x80000400`, a research centre | `+0x888` |
| `dBaseFactor` | the summed [strength](planner.md#what-a-strength-is), at full, of the entries whose id has the top bit, the buildings | `+0x88c` |
| `dUnitBattleFactor` | the same sum over the entries whose **id** has the bit `0x01000000` | `+0x890` |
| `dArealFactor` | 0 | `+0x894` |

All four are whole numbers, so a sum is cut to one. **`dUnitBattleFactor` is always 0**
(*derived*): `0x01000000` is the bit a robot's *Type* carries, and the test is made on its id.
The 296 units the missions place have ids from 1 up, none with a bit in the top byte, and ids
made in play go on from there.

`varset.var` marks the four *READ ONLY (this var changing from CPP code)*. *Measured* over the
58 scripts: no node reads or writes any of them, and none of the 1379 formulas names one. The
control is `fDifficulty`, read in 55 places. **So nothing in a shipped mission
hangs on them**, and openparkan does not work them out.

## The kinds of line

### The kind — `head[3]`

The node executor is `0x10012020`, and the first thing it does is jump on
`head[3] + 1` through an eight-entry table (`0x10012380`, *read*). So
`head[3]` is **what the node is**, and each kind carries a fixed arity —
*measured* on all 939 comparisons and **3039 of 3039** other nodes that are
not calls:

| kind | node | operands | does | nodes |
|---:|---|---:|---|---:|
| −1 | **statement** | args | a call, or `dest = variable`, or `dest = formula` | 3539 |
| 0 | **if** | 2 | compare; opens a block | 939 |
| 1 | **end** | 0 | closes the innermost block | 944 |
| 2 | **label** | 0 | nothing — a jump target | 57 |
| 3 | **goto** | 1 | continue at the node the operand indexes | 85 |
| 4 | **switch** | 1 | continue in the handler the operand indexes | 25 |
| 5 | **return** | 0 | stop | 210 |
| 6 | **constant** | 0 | `dest = head[2]`, as a number | 266 |

The fifth word is **the relation of an `if`** (`0x1001203f`, *read*): 0 `<`, 1 `==`, 2 `>`, 3 `<=`, 4 `>=`, 5 `!=`.
All 939 comparisons are kind 0, take two operands and carry 0 to 5; all 5126
other nodes carry 6 (*measured*).

| relation | 0 `<` | 1 `==` | 2 `>` | 3 `<=` | 4 `>=` | 5 `!=` |
|---|---:|---:|---:|---:|---:|---:|
| nodes | 68 | 662 | 57 | 28 | 35 | 89 |

When the first operand's type tag is 5 both are fetched as `DWORD` and compared
**unsigned** — so `ERROR`, `0xffffffff`, is greater than everything; otherwise
both are fetched as floats. The scripts never mix the two: **902 comparisons
are `DWORD` against `DWORD` and 37 float against float** (*measured*).

### A statement

**2087 statements carry `head[0]`**, and every one is a call: `head[2]` and the
trailer are null on all 2087. The executor indexes the interpreter's function
table with `head[0]` and calls the handler with nothing on the stack
(`0x100122c9`, *read*):

```
head[0]      which function: a slot of the 73-entry table
operands     its arguments, which the handler fetches itself
head[1]      where the result goes, or null
```

The other statements copy. With `head[2]` set the destination takes that
**variable** (`0x10012313`); with neither, the destination takes the value of
**formula `trailer`** (`0x10012343`, both *read*):

| statement | `head[0]` | `head[2]` | trailer | nodes |
|---|---|---|---|---:|
| call | set | — | — | 2087, 786 of them writing a destination |
| `dest = formula` | — | — | set | 1379 |
| `dest = variable` | — | set | — | 73 |

**The trailer is a formula index, not a variable.** It looks like one: all 1379
values are below 231 and the commonest are 0, 1 and 2, which `varset.var` names
`f0`, `f1`, `f2`. They are formulas 0, 1 and 2 of the script's own `.fml`, and
the data says so without the binary (*measured*):

- **58 of 58 scripts** have exactly as many `FUNCTION` lines in their `.fml` as
  statements with a trailer — **1379** of each across the corpus.
- **1379 of 1379** trailers index their file, and on every one the formula is
  the node's own line — the *n*th trailer points at line *n* — or the first
  earlier line with the identical text. The script compiler shared duplicates.

A `.fml` is `//FormulaSet export file`, a blank line, and one
`FUNCTION( , <expression>,  )` per formula, the outer fields empty on all 1379.
The expressions use numbers, `+ - * ( )` and eleven variables:
`fTemp + 0.00001`, `dPlaceProtectHits - dTemp`, `20 + 55*fDifficulty`. The
evaluator knows **13 operators** and the corpus uses **three** of them — the
expression language is read in full under [The `.fml`
operators](#the-fml-operators). A formula's value is set
through the float setter (`0x10013650`), so it is truncated when the
destination is a `DWORD`.

### `head[2]` is a variable under one kind and a number under the other

The two readings are hard to separate for small values, because the literal
pool sits at the front of `varset.var` — `f7` is at index 7 *and* has the
value 7. The kind separates them anyway, and the executor agrees:

- **Kind −1** — all 73 values are valid indices, and only **three distinct ones
  are ever used**: `d2`, `ERROR`, `dTemp3`. A variable, copied (`0x10013a80`).
- **Kind 6** — **63 of 266 cannot be an index at all**: 55 carry the top bit
  and two are `4094` and `65534`. The rest run **densely from 1 to 28** with
  one gap. A number, written with the `DWORD` setter when the destination is a
  `DWORD` (`0x100121e2`) — and all 266 destinations are.

## Blocks and jumps

### Blocks

Status: *read*, and *measured*.

An `if` pushes its result onto the condition bytes, ANDed with the enclosing
block's, and `end` pops (`0x1001219f`, `0x100121c4`). A statement, a goto, a
switch and a return check the innermost condition before they act; **the
constant does not** — `0x100121e2` writes its number whatever the condition.
**63 of the 266 constants sit inside a block** (*measured*), so on a false
branch they still land.

That is not a reading of one arm against seven; it is what the jump table
holds. Four of its eight entries open with the **same five instructions** —
the statement's, the goto's, the switch's and the return's — which fetch the
open-block count and hand control to the do-nothing tail when the innermost
condition byte is zero. The `if`'s arm fetches both operands and compares
first. The label's has nothing to guard: it pops its frame and returns. **The
constant's is the only one that goes straight to the destination variable**
(all *read*, and *measured* by `verify` over the table's eight entries).

- **675 of 677 handlers hold exactly as many `end`s as `if`s**, and bracket
  cleanly — the depth never goes negative and ends at zero. Nesting reaches
  **five** deep, against 32 condition bytes.
- The two that do not are both `Mission` handlers, in `c2m2p.scr` and
  `c4m1p.scr`, carrying spare `end`s. The engine clamps the depth at zero
  (`0x100121cb`), so they are harmless.
- **`return` is followed immediately by `end` on 210 of 210** nodes, and the
  jumps on 109 of 110: an exit is written as the last thing in its block.

### Does any script depend on it?

Status: *measured*.

**No.** The engine writes a suppressed constant 63 times over, and not one of
those writes can be observed. Every one of the 63 lands in one of five
variables — `dTemp` 38, `dT` 14, `dT1` 7, `dX` 3, `dT2` 1 — and building the
executor's control flow faithfully (a false block runs its constants and
nothing else; a `goto`, `switch` or `return` fires only in a true one; a
`switch` is an edge into the target handler at node 0) gives **121 scenarios**,
one per (constant, enclosing `if`) pair, since some constants nest two or three
deep. Asking of each whether the value can be read before something else writes
the variable:

| | |
|---:|---|
| **88** | overwritten before any read on **every** path the script can take |
| **33** | no read at all; the handler ends and control returns to the engine |
| **0** | read |

The 33 are **17 (script, variable) pairs**, and none of them is live when the
engine next calls in: no entry point of that script — the 9 events plus every
`PBM_*_Start` and `_Continue`, the five switch-only subroutines excluded
because nothing but a `switch` reaches them — reads the variable before writing
it, **0 of 17**. Counting *every* operand of a call as a read, rather than
excluding the ones the handler writes back, leaves both numbers at 0.

The engine does not read them either. `ai.dll` carries **16 of the 231**
`varset.var` names as strings, and they are exactly the ones it resolves by
name: `dCurrentProblem`, `dCurrentSender`, `fDifficulty`, the six `dMax*`, the
four factors, `PBM_BUILDING_INF_CAPTURE`, `TRUE` and `FALSE`. None of the five
is among them, and four of the five — `dTemp`, `dT1`, `dT2` and `dX` — do not
occur in the image even as a byte sequence (*measured*).

**The control is in the check.** The same pass over the **1063** non-constant
writes inside a block — the ones the block *does* guard, asked from where that
block closes — returns **98** observable, 108 under the conservative reading.
Those are the objective flags a `Mission` handler sets inside `if dfN == d0`
and tests again further down, the tutorials' `dcl0`, and `c2m2p`'s `dTime0`:
`c1m3p`'s `Mission` writes `df1` at node 5 and reads it at node 22. So the
query can see a read where there is one, and its answer for the constants is
0 because there is none.

Two side doors are closed as well. An `if` inside a false block **does**
evaluate its comparison, so it can read a variable a suppressed constant
clobbered — but `0x1001219f` forces the byte it pushes to 0 when the enclosing
byte is 0, so the comparison cannot change control flow and the read changes
nothing. And `0x10011fb0` starts every handler at node 0 with the depth
zeroed, so there is no resume point at which a stale value could be picked up.

### The jumps

Status: *read*, and *measured*.

**Kinds 3, 4 and 5 are goto, switch and return**, and when taken each clears
every open block (`0x10012258`, `0x10012225`, `0x10012285`):

- **goto** sets the open-block count to zero (`0x1001226e`) and then the
  running node to its operand minus one, so the next node run is the operand.
  **85 of 85** gotos name a **label** in their own handler (*measured*), all
  but one forward; 52 of the 57 labels are aimed at, and the arithmetic closes
  exactly — **33 labels take two gotos and 19 take one**, and 33 × 2 + 19 = 85.
- **switch** makes its operand the running handler and starts it at node 0.
  **25 of 25** name a handler of the same script, and the ones they reach —
  `All_Defence` (21 times, from `PBM_BASE_DEFENCE_Start`), `Easy`, `Normal`,
  `Hard` (from `Mission`) and `BUILD_MINE` — are **exactly** the five handlers
  that are neither events nor problems.
- **return** stops the handler, and so does running off its end
  (`0x10011ffd`).
- **label** does nothing at all: the arm pops its frame and returns 1
  (`0x10012376`). Every one of the 57 is bare — `head = (−1, −1, −1, 2)`,
  relation 6, no operands, trailer −1 (*measured*).

**The operand of a goto or a switch is an index into the script, not a
variable**, though every value is also a valid index of `varset.var`. The goto's
is a **node index**: its commonest value, 26, is node 26 and not `fPry`. The
switch's is a handler's: what would be `d9`, `dCurrentSender` and `dBaseFactor`
are handlers 19, 21 and 30 — `All_Defence` wherever it happens to sit — and
`f3`, `f4`, `f5` are `Easy`, `Normal` and `Hard`. A label is where its gotos
land, which is where the bookkeeping sits. What ranks a clan's work is the
problem's weight ([The planner](planner.md#the-planner-when-a-_start-runs-and-when-a-_continue)).

### Five labels are dead code, and one is not

Status: *measured*.

Five of the 57 labels no goto aims at, and one label sits inside a block. The
two are not one kind of oddity: they are **five plus one**, and the one is not
an anomaly.

**The five are one label, five times over.** It is
`PBM_BUILDING_PROTECT_Continue`'s **node 19 of 20** — the handler's last —
in `c1m3e`, `c2m3e`, `c3m1e`, `c4m2e2` and `scream`, at depth 0. The
interpreter does reach it, by falling in from node 18, and reaching it does
nothing. It is an **authoring leftover rather than a code-generator artefact**,
and the corpus says so from three sides:

- those five handlers contain **no goto at all**; both their early exits are
  `return`, at nodes 3 and 15;
- `PBM_BUILDING_PROTECT` appears in **seven** scripts, and the other two —
  `c1m4e` and `c2m1e` — carry the **same handler with 19 nodes and no label**,
  identical node for node to the five's first nineteen. The only differences
  are the per-script formula indices in the five trailers, and all seven
  resolve to the same five expressions: `dBuildingProtectHits - dTemp`, `0.5`,
  `25`, `24`, `150`. One source compiled twice does not come out both ways;
- the sibling shows what a trailing label is *for*.
  `PBM_BUILDING_INF_CAPTURE_Continue` has one at node **35 of 36** in **13**
  scripts, and it is the common exit: two gotos per script aim at it, **26** in
  all. In `PBM_BUILDING_PROTECT_Continue` the two exits were written as
  `return` instead, so nothing needs to jump to the end. That count is also the
  control on the negative — asking for gotos that aim at node 19 anywhere in
  the corpus returns 0, and the same question about node 35 returns 26.

**The sixth is the ordinary case.** `c5m1p.scr`, `PBM_BASE_DEFENCE_Start`, node
9 of 11 — and **the goto at node 3 lands on it**. It is inside a block only
because the handler's whole body is one `if df2 == d0` opened at node 0.
Nothing breaks, and the binary says why: a taken goto sets the open-block count
to zero (`0x1001226e`, *read*) before setting the node, so the `end` at node 10
decrements to −1 and is clamped back to 0 (`0x100121cb`, *read*).

## Formulas

### The `.fml` operators

Status: *read*, and *measured*.

The expression language behind a statement's trailer has **13 operators**, and
the shipped corpus uses **three**.

#### The operator table

`ai.dll` holds the table twice, and one copy is dead: its count is at
`0x10037c90` and its first record eight bytes later. **Nothing in `ai.dll` holds
either address.** Enumerating every base relocation — **3788** type-3 sites — and
reading the dword at each says so, with `0x10012380`, the executor's own
jump table, as the positive control: that comes back exactly **once**, at the
executor's `jmp` through it. The only nine pointers anywhere into
`0x10037000..0x10038a68` land in the CRT's own data at the very front of it,
below `0x100371c0`; none reaches the copy at `0x10037c98`, and none reaches the
six type-tag names at `0x10037688` either (all *measured*).

The same sweep finds what the evaluator does use: `0x10047d70`, from
`0x10015cba` — which is the **arity field of record 0**, indexed `op × 0x110`,
so the code itself dictates the stride and the field offset. The table's first
record therefore begins at **`0x10047c70`**, and the count **13** sits in the
dword at **`0x10047c68`**. It is **byte-identical** to the `0x10037c98` copy
over all 13 records, which is an independent check on the layout.

**The layout**: `name[0x100]`, then **arity** at `+0x100`, **symbol** at `+0x104`,
a **flag** at `+0x108` and a **priority** at `+0x10c`; stride `0x110`. The
tokeniser walks the symbol at `0x100153e8`, the flag at `0x10015435` and the
priority at `0x100154a4`.

#### What the interpreter implements

Status: *read*.

The evaluator (`0x10015b30`) is a stack machine over the parsed tokens — token
type 1 an operator, 2 a variable, 3 a literal — and dispatches through a
13-entry jump table at **`0x10016064`**. A binary operator takes the right-hand
operand from one slot of the evaluator's frame and the left from another; a
unary one reads only the left, which is how the arity column is confirmed a
second way — **arms 0 to 6 read both slots and arms 7 to 12 only one**. Its
constants are 1.0, 0.0, −1.0 and 0.5 (`0x1003470c`..`0x10034718`), `0x1001df70`
is `_ftol` and `0x10021030` the CRT's `pow`.

| # | name | sym | arity | flag | prio | computes |
|---:|---|:--:|:--:|:--:|--:|---|
| 0 | Addition | `+` | 2 | 0 | 1 | `l + r` |
| 1 | Subtraction | `-` | 2 | 0 | 1 | `l − r` |
| 2 | Multiplication | `*` | 2 | 0 | 2 | `l × r` |
| 3 | Division | `/` | 2 | 0 | 2 | `l / r` — but it compares `r` with 0.0 first and **answers 0.0 when `r` is zero**, never dividing |
| 4 | Power | `^` | 2 | 0 | 3 | `pow(l, r)` through the CRT |
| 5 | And | `&` | 2 | 0 | 2 | 1.0 when `_ftol(l)` and `_ftol(r)` are both non-zero, else 0.0 |
| 6 | Or | `\|` | 2 | 0 | 1 | 1.0 when either is, else 0.0 |
| 7 | Sign change | `-` | 1 | 0 | 1 | negate |
| 8 | Not | `!` | 1 | 0 | 1 | 1.0 when `_ftol(x)` is 0, else 0.0 |
| 9 | Normalisator | `N` | 1 | 1 | 100 | 0.0 below −1, `(x + 1) × 0.5` on [−1, 1], 1.0 above 1 |
| 10 | Significator | `S` | 1 | 1 | 100 | `x` when `x > 0`, else 0.0 |
| 11 | Booleanisator | `B` | 1 | 1 | 100 | 1.0 when `x > 0`, else 0.0 |
| 12 | Absolute | `A` | 1 | 1 | 100 | `\|x\|` |

The three that truncate first are worth the emphasis: `0.5 & 1` is **0**, and
`!0.5` is **1**, because each value goes through `_ftol` before it is tested.
Every comparison in the table is the x87's, so an unordered operand falls to
the arm's other branch — a NaN is not greater than 1, so `N` gives 0.0 for one.

Two more things the language has and the corpus does not touch. The tokeniser
knows the literals **`TRUE`** and **`FALSE`** without the symbol table
(`0x10048a40`, `0x10048a48`, used at `0x10015972` and `0x100159a5`;
`varset.var` happens to declare them 1 and 0 as well, so nothing turns on it).
And it rewrites operator 1 into operator 7 — binary `-` into Sign change — when
a state word it carries is zero (`0x1001541e`–`0x10015429`), which is how the
unary minus is recognised.

#### The parser: a shunting-yard, and four functions

Status: *read*.

**The tokens** (`0x100160a0`). Bytes at or below a space are skipped before and
after a token, and so is every byte from `0x80` up, the compare being signed. A
token that starts with a digit is a **number**: digits, one point, an `e` or `E`
after which a point may come again, and a `+` or `-` only straight after the `e`.
One that starts with a point takes nothing -- the point counts as already seen
(`0x100160cf`) -- so `.5` is an empty token, and the parse fails on it; `0.5` reads.
A byte from `!` to `/`, a `^` or a `|` is a token of its own. Anything else starts a
**name**, which runs over `A` to `z` -- the run takes in `[`, `\`, `]`, `^`, `_` and the
backquote -- the digits and `_`, so `x^2` is one name; a name that starts with any
other byte is empty, and the parse fails.

**The order** (`0x100152a0`) is a shunting-yard into a list of 20-byte tokens, and
each token is asked, in this order:

1. **an operator**, when it is one character long and that character is an
   operator's symbol: the first record whose symbol it is, so `-` is Subtraction,
   made Sign change when no operand stands before it -- at the start, after an
   operator or after `(` (`0x1001541e`; the state word is set by an operand and by
   `)`, and cleared by an operator and by `(`). So `N`, `S`, `B` and `A` alone are
   always operators, and a variable of one of those names can never be read;
2. **a variable**, by its name in `varset.var`: `TRUE` and `FALSE` are the table's
   own, 1 and 0;
3. **`(`**, pushed, and **`)`**, which pops operators to the output down to the
   `(` and drops it; with no `(` beneath, the parse fails;
4. a name holding `TRUE` or `FALSE` anywhere, by a substring search
   (`0x1001cd10`), the literal 1.0 or 0.0 (`0x10015972`–`0x100159ca`);
5. **a number**, `atof`'s value stored as a 4-byte float (`0x100159f0`);
6. else the parse fails.

**The branch at `0x1001543b`** is the four flagged operators': each is pushed
onto the operator stack as it comes, popping nothing, and a flag is set that the
next token must be `(` (`0x10015349`); anything else fails the parse. So `N`, `S`,
`B` and `A` are **functions of one bracketed argument** -- `N(x)`, never `N x` --
and their priority of 100 makes the first operator after their bracket closes pop
them to the output: `N(x)*2` is `N(x)`, doubled.

**Every other operator** -- the unary `-` and `!` among them -- first pops to the
output every operator on the stack whose priority is **at least** its own
(`0x100154c4`–`0x100155f8`), and then goes on it: so equals run left to right,
`2 ^ 3 ^ 2` is `(2 ^ 3) ^ 2`. A unary operator is popped the same way, so one that
follows a binary operator of its priority or above pops that operator before its
own operand is read: `2 * -3` and `2 * !x` hand the `*` a single operand. At the end
every operator left goes to the output (`0x10015ab5`), an unclosed `(` with them,
which the evaluator passes over.

**The evaluator** (`0x10015b30`) keeps a stack of 50 four-byte floats (`0xc8` bytes,
`0x10015b62`), and every arm stores its result there as a float. An operator that
finds the stack short pops what is there and takes the rest from whatever its
operand locals last held (`0x10015d1e`, `0x10015d77`); and only a run that ends
with **one** value on the stack answers it (`0x10016025`): otherwise the routine
answers 0 and writes nothing, and the statement sets its destination from a local
of its caller's the evaluator was to fill (`0x1001235f`).

*Measured*: none of the 1379 shipped formulas meets a difference. They hold no
unary operator and no flagged one ([What the corpus uses](#what-the-corpus-uses)), no
number led by a point and none with an exponent, no byte from `0x80` up; and all 1379
parse under the game's rules and leave one value (the engine's load of the 58
scripts). The engine parses as above into the same postfix,
evaluates it in 4-byte floats arm by arm, and refuses at load a formula the game's
parse refuses, or one whose postfix leaves its evaluator short or with more than one
value, whose value would be memory the game never wrote.

#### What the corpus uses

Status: *measured*.

All **1379** formulas, **198** distinct expressions. The only non-alphanumeric
characters that appear inside an expression are `+` 106, `-` 50, `*` 29 and
five bracket pairs. **50 of 50** minus signs have a left operand, so every one
is Subtraction and **Sign change is never used**. The 11 identifiers are all
`varset.var` declarations — `fTemp`, `fT`, `fDifficulty`, `dTemp`, `dTemp3`,
`dT`, `dT2`, `dTime0`, `dBuildingProtectHits`, `dPlaceProtectHits`, `df5` —
and neither `TRUE` nor `FALSE` appears. The five bracket pairs group nothing:
`( df5 + 4 )`, `( df5 + 2 )`, `( df5 - 3 )`. So the corpus uses **3 of the 13**,
at priorities 1 and 2 only. The commonest are `fTemp + 0.00001` (44),
`fTemp + 0.001` (23), `fTemp + 0.0001` (22), the protect-hit differences (28
lines across four forms) and the difficulty ramps in the shape
`20 + 55*fDifficulty` (25 lines, 24 of them distinct).

**The control on a negative** is that the scan can see the characters it says
are absent. The raw `.fml` files hold `/` **116** times — 58 files × the two
slashes of `//FormulaSet export file` — and the census counts every one, with
zero inside an expression. The arithmetic closes on both sides: 1384 `(` and
1384 `)` against 1379 `FUNCTION(…)` wrappers plus the 5 real pairs, 2758 `,`
against 1379 × 2, and no other non-alphanumeric byte anywhere. A `/`, `^`, `&`,
`|`, `!`, `N`, `S`, `B` or `A` in any of the 1379 lines would have been
counted.

So **ten of the thirteen operators are never exercised by a shipped mission**.
An engine can implement them from [the arms](#what-the-interpreter-implements) — [the
engine](../../../engine/crates/parkan-sim/src/script.rs) does — but play would not
show a wrong one.

## Buildings and dead objects

### The top bit is `CLASS_BUILDING`

Status: *measured*, and *read*.

The 55 constants with the top bit set are **logical ids of buildings**.

- `varset.var` declares `CLASS_BUILDING` as `0x80000000`, and **all 14
  `BUILDING_*` types carry it** while none of the 11 robot, resource and class
  words does. Function 31 tests `type & mask`, so `CLASS_ROBOT` counts every
  robot type (*read*, `0x1000c42a`).
- A mission gives the bit to **568 of 568** placed objects that are not units —
  buildings, vegetation, rocks — and to **0 of 296** units, in their
  `LogicalID` ([04-missions.md](../../04-missions.md)).
- **47 of 48** flagged constants in scripts a mission names are the logical id
  of a building that mission places, against **39%** of missions at large; 7
  more sit in scripts no mission names. The one miss is `c2m4e.scr`'s
  `0x80000008` on `Mission.04`.
- The engine tests the bit on logical ids to mean *building*: the areal map's
  slot 8 answers only an id that carries it (`ArealMap.dll:0x10001a57`),
  function 37 masks it to pick the clan's buildings (`0x1000cf61`), and the base
  radius counts only ids with it (`0x10006757`, all *read*).

The constants flow into what takes a logical id — function 52 (33 calls),
function 15's target (27), and functions 44, 2 and 72 (5). The renderer
prints them `CLASS_BUILDING|3`.

### 65534 is a destroyed object's owner

Status: *read*, and *measured*.

Function 52 answers **an object's slot 17**, and slot 17 is its owner word:
`ai.dll` compares it with the clan brain's own clan number (`0x100052b9`) and,
elsewhere, with `0xfffe` (`0x1000698d`, *read*). `0xfffe` is what a destroyed
object's owner word is set to ([26-damage](../../26-damage/)).

The scripts use it that way. Seven player scripts set a variable to 65534,
and **11 of 11** comparisons against it test function 52's answer
(*measured*) — just before `OBJECTIVE_FAILED` and `SYSTEM_MESSAGE,
MISSION_FAILED`. `c1m3p.scr` has the same three blocks but sets the variable to
**4094**, `0xffe`: an owner word never equals it, so its three "building
destroyed" failures can never fire (*derived*; that 4094 is a slip for 65534 is
a *guess*). `c3m3p.scr` sets 65534 and never compares it.

The scripts read two other answers beside it: 0, the player's clan
(`PLAYER_CLAN`), ticks the objective, and 1 marks it in progress.

**A dead unit answers 65534 only until it is deleted** (*derived*). The game
deletes it its controller's `+92` ms after it dies
([26-damage](../../26-damage/)), and then no object answers its id: function 52
gives `ERROR`. A building is never deleted, so its shell answers 65534 for good.
`c2m1p.scr` ticks *The Iron Monster*'s third objective, the enemy's heavy
warbot, on `ERROR` for logical id 22.

## Reading a script

The renderer names the control flow and prints formulas as the expressions their
`.fml` gives. `openparkan behaviour c1m2e
PBM_BUILDING_INF_CAPTURE_Start`:

```
   0  dX = fn29(d0)
   1  dT = fn14(UNIT_ANY_NEAREST_CAPTURER, TARGET_BY_LOGIC_ID, dX)
   2  if dT == ERROR
   3    fTemp = fn12()
   4    fTemp = fTemp + 0.00001
   5    dTemp1 = 25
   6    dTemp2 = 24
   7    fn2(PBM_ROBOT_NEEDED, fTemp, dTemp1, dTemp2, ROBOT_BATTLEUNIT, NONE, SELECT_FASTEST)
   8    return
   9  end
  10  fn15(dT, ORDER_ROBOT_CAPTURE, INSERT_ORDER_REPLACE, NONE, f0, f0, f0, f0, TARGET_BY_LOGIC_ID, dX)
  11  fn6(dT, UNIT_NORMAL)
  12  dTemp3 = fn29(d2)
  13  dT3 = dTemp3
  14  if dTemp3 == d0
  15    goto 31
  16  end
  17  dAttackGroup = fn25(TAKE_BY_HITS, dTemp3, TARGET_BY_LOGIC_ID, dT)
  ...
  27  if dAttackGroup == ERROR
  28    goto 31
  29  end
  30  fn28(dAttackGroup, ORDER_ROBOT_PATROL, INSERT_ORDER_REPLACE, NONE, f0, f0, f0, f0, TARGET_BY_LOGIC_ID, dT)
  31  label
  32  fn27(ACTION_DESTROY, EXP_TARGET_BY_LOGIC_ID, dX)
  33  fn27(ACTION_CAPTURE_BUILDING, EXP_TARGET_BY_LOGIC_ID, dX)
  34  fn8(ST_SOLVING)
```

Read with the table of [What the functions do](functions.md#what-the-functions-do):
take the building this problem was raised for; pick the
capturer that gets there first; if there is none, raise `PBM_ROBOT_NEEDED` a
hair above this problem's weight and stop. Otherwise order it to capture and
attach it. If the problem's third parameter asks for an escort, gather units
by strength to that amount — and if the escort came up short, ask for battle
robots too — then patrol them round the capturer. Either way, record that the
building is to be destroyed or captured and mark the problem as being solved.
In `c1m2e` itself both asks for a robot, nodes 7 and 24, come to nothing: the
script defines no `PBM_ROBOT_NEEDED` pair, so the raise is dropped ([Raises that make
no problem](planner.md#raises-that-make-no-problem)).
The **functions** print as numbers, because the table index is what the
file holds; the words are that table's.
