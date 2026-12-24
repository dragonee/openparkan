# The behaviour scripts — `.scr`

`MISSIONS/SCRIPTS/` holds 58 `.scr` files, from 286 bytes to 21050. They are
the mission AI, and `ai.dll` loads and runs them. This reads **all 58 end to
end with nothing left over** — 677 handlers and 6065 nodes — resolves every one
of their 9239 operands against the symbol table the game ships beside them,
and reads the interpreter that runs them: what every kind of node does, and
which of the engine's 73 script functions each call reaches.

The feasibility note called the scripts "the main obstacle" and split the
problem in two: parsing the graph is a weekend, making the nodes *behave* is
months. The first half is done, and the second is further along than that
estimate: the control flow is **read** from the executor, every call is mapped
to its handler, and the functions are named as far as their code says —
problems raised and solved, units picked and ordered, targets found. The two
helpers the target functions lean on are read as well, and one of them was being
read wrong: what a script gets back from them is a **strength held over a place**,
not a distance ([What the functions do](#what-the-functions-do)) — and a
strength is now read to its two floats, **guns over hit points** ([What a
strength is](#what-a-strength-is--read-and-measured)). So is the planner that
runs the handlers: what the two numbers a problem is raised with do, and which
of `_Start` and `_Continue` runs when ([The
planner](#the-planner-when-a-_start-runs-and-when-a-_continue--read-and-measured)). The expression
language a statement's formula is written in is read arm for arm as well, and the
corpus uses **three** of its thirteen operators ([The `.fml`
operators](#the-fml-operators--read-and-measured)). What a handler asks
of the engine below *that* is mostly not followed.

**Every claim is tagged**: *measured* is re-derived by `openparkan verify`,
*read* comes from the disassembly at the address given (all `ai.dll` unless
another module is named), *derived* follows from the two, *guess* fits and is
not established.

## The file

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

## The handlers

Two kinds, and the names tell them apart.

**Nine are the engine's own**, and they are in **every one of the 58 scripts**:

| | |
|---|---|
| `Init` | set the mission up |
| `Problems0` | the AI's problem set |
| `Mission` | the mission itself |
| `Fort_Task_Complete`, `Fort_Captured` | the base |
| `Mech_GeneratorFound`, `Mech_Mineral_Found`, `Mech_Task_Complete` | the units |
| `Hero_Teleported` | the player: a hero at a main teleport's out place ([27-ownership.md](27-ownership.md#teleport-out-0x4000--read)) |

That they are universal is what makes them the engine's rather than a
mission's: a mission cannot omit one. The SuperAI constructor looks up
`Mission`, `Problems0`, `Mech_GeneratorFound` and `Fort_Task_Complete` by name,
and reports "Script error - details in ai.log" when either of the last two is
missing (`0x1000160b`, *read*); function 33 can replace `Problems0` with any
`Problems<n>`. `Init` runs once, from SuperAI slot 5. `Mission` runs from
slot 9, at most every 2 s, and the game frame calls that slot only for the
local player's clan. The problem handler runs from the clan's takt, every 7 to
8 s. See [34-progression.md](34-progression.md#when-the-mission-handler-runs--read).

Five more names are neither — `All_Defence`, in seven scripts, and
`BUILD_MINE` and the difficulty handlers `Easy`, `Normal` and `Hard`, in one
each. (An earlier note put all five in a single script each.) They are
**subroutines**: nothing calls them by name, and they are exactly the handlers
the kind-4 jump reaches (*measured*, below).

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

## The vocabulary: `varset.var`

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

### How a default becomes a value — *read*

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
declaration is a `BOOL`. The engine read hexadecimal after `0x`, a decimal or a float
truncated for an integer type, and a float's own decimal, refusing anything else as 0;
it now converts as the three calls above do, for any text.

### Which slot reads and which writes

`head[1]` is the node's **destination**, and the corpus proves it rather than
suggesting it. All 2504 non-null values are valid indices, and **not one of
them names any of the first 23 declarations** — while the operands read those
freely. Those 23 are exactly the things you cannot assign to:

| | |
|---|---|
| `f0`–`f9` | the float literals 0 to 9 |
| `d0`–`d9` | the integer literals 0 to 9 |
| `dCurrentProblem`, `dCurrentSender`, `fDifficulty` | written by the engine ([`fDifficulty` is the game level](#fdifficulty-is-the-game-level-0-05-or-1--read)) |

That last row is confirmed from the other side: the SuperAI constructor
resolves `dCurrentProblem` and `dCurrentSender` by name right after the table
gate and keeps pointers to them at `+0x868` and `+0x86c`, along with ten more —
the six `dMax*` limits, which function 11 compares against, and four factors
(`0x10001535`, *read*). So a node reads its sources and writes its
result, and 3561 of the 6065 write nowhere at all.

The same table serves the `.fml` formula files beside the scripts: of the 15
identifiers they use, 11 are `varset.var` declarations and the other four are
the format's own keywords (`FUNCTION`, `FormulaSet`, `export`, `file`).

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
(`0x10011e70`). An earlier note here called 73 a format version; it is that in
effect, since a script built against a shorter table would name functions that
moved, but the number itself is a count. Nothing in the corpus carries any
other value.

### What `.trf` turned out to be

A dead end for this, and worth writing down so nobody walks it twice. The 29
`.trf` archives beside the scripts are the **research tree**, which is what
`ResTree` was saying: `TRF6` is 395 part ids (`e_gun_bc_05`), `TRF7` weapon
codes (`L80mmRG`), `TRF8` display names (`Large Rail Gun`), `TRF9`
descriptions, `TRFA` stat templates for a UI panel
(`@G@Weight @B,weight,G,t,5,1@`). `TRF0` being 14720 bytes — 64 × 230, against
an operand ceiling of 228 — is a coincidence, and a good reminder that a
number landing in the right range is not evidence.

## The kind — `head[3]`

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

The fifth word, which this page used to call the opcode, is **the relation of
an `if`** (`0x1001203f`, *read*): 0 `<`, 1 `==`, 2 `>`, 3 `<=`, 4 `>=`, 5 `!=`.
All 939 comparisons are kind 0 and carry 0 to 5; all 5126 other nodes carry 6
(*measured*). The old reading — "six binary operators is the size of a
comparison set" — was right, and the arity split it rested on is the `if`
taking two operands.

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

**The trailer is a formula index, not a variable** — a correction. This page
read it as a variable because all 1379 values are below 231 and the commonest
are 0, 1 and 2, which `varset.var` names `f0`, `f1`, `f2`. They are formulas 0,
1 and 2 of the script's own `.fml`, and the data says so without the binary
(*measured*):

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
expression language is read in full below ([The `.fml`
operators](#the-fml-operators--read-and-measured)). A formula's value is set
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

## The function table — *read*, and *measured* against the scripts

The SuperAI constructor writes **73 handler addresses** into the table, at
offsets `+0x0` to `+0x120` (`0x1000128a`..`0x100014fc`), all distinct. An
earlier note counted **70**, from `+0xc`: the first three stores sit before the
address it quoted. So **function *n* is slot *n***: 73 slots for the ids 0 to 72
the scripts use, and the old "70 slots cannot cover 73 ids" was the miscount.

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
object `CreateSuperAI` builds per clan ([23-economy.md](23-economy.md)). The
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

### Values, one type into another — *read*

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
  ([below](#the-fml-operators--read-and-measured)).

### What the functions do

Named from their code — each line is what the handler does, one call deep —
with the scripts' vocabulary where it settles a name the code leaves open
(`dFreeMindNumber = fn49()`). *p* is a problem index, *g* a group, *id* a
logical id, *clan* a clan number. "Out" marks an operand the handler writes.
Unused functions are the sixteen no shipped script calls.

**Problems.** The clan's planner. A problem is a 0x64-byte record
(`0x10004e50`): its code (`PBM_*`), three parameters, a float **weight** at
`+0x14`, a state at `+0x18` (`ST_*`), its units and its groups.

| fn | uses | arguments | does |
|---:|---:|---|---|
| 2 | 176 | code, weight, *a*, *b*, *p1*, *p2*, *p3* | raise the problem the code's variable names; not again while one with the same code, *p1* and *p2* stands (`0x10004c50`). A raise that meets one at a weight **not below its own** gives it the new weight, the new *p3* and its life again; a lighter one does nothing ([below](#the-planner-when-a-_start-runs-and-when-a-_continue--read-and-measured)) |
| 8 | 179 | state | set the running problem's state; **`ST_SOLVED` and `ST_UNSOLVED` retire it**, and the state is written into the freed record ([What ends a problem](#what-ends-a-problem--read-and-measured)) |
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

**Groups** live inside a problem.

| fn | uses | arguments | does |
|---:|---:|---|---|
| 25 | 85 | `TAKE_*`, [strength in/out, target kind, target…] | open a group in the running problem and fill it: `TAKE_ALL_FREE` every free unit; `TAKE_ALL_BATTLE_UNITS` every battle unit that is free or on a problem of another code; `TAKE_BY_HITS` battle units nearest the target, free ones first and then those on lighter problems, until their summed strength reaches the amount — writing back what it gathered when that falls short. `ERROR`, and no group, if it gathers nothing |
| 28 | 85 | *g*, then as function 15 | give every unit of the group the order; 1 if all took it |
| 24 | 7 | *g* | release the group: each unit it lists leaves its problem, with no order, and the group stands on empty (`0x100055b0`) |
| 21, 22, 23, 26 | — | … | release, open and add to a group |

**Units.**

| fn | uses | arguments | does |
|---:|---:|---|---|
| 15 | 236 | *id*, order, insert, parameter, four floats, target kind, target… | build an order packet and give it to the unit: result 1 taken, 0 refused, **5 no such unit**. The answer is the unit's `AddOrder` (`Behavior.dll:0x10004a90`), called inside the handler, so the order has landed, and started if it starts at once, before the script's next node; 21 of the 236 calls keep it and all 21 test it ([34-progression.md](34-progression.md#what-the-scripts-ask--read-and-measured-1)). The unit is found by logical id through the clan areal map's slot 7, as for 52, so **any clan's** unit takes it; a place's two words become the packet's float x and y (`0x10008054`, [34-progression.md](34-progression.md#what-the-scripts-ask--read-and-measured-1)). The packet is [31-packages.md](31-packages.md)'s. Before it reads an operand it tests who is asking: a SuperAI started as the local player's, with 1 and not 2, gives the order only if its clan is number 0 (`0x1000809c`; function 28 the same, `0x1000ba49`) |
| 14 | 53 | `UNIT_ANY_UNIT` type · `UNIT_ANY_CAPTURER` · `UNIT_ANY_NEAREST_CAPTURER` target kind, target | pick a unit: one of a type, a capturer, or the capturer that reaches the target soonest by distance over its live top speed (IControl 145, `0x100091b0`). A capturer here is a `ROBOT_BATTLEUNIT` by exact Type, of size class 1 or 2 (`0x10008cfb`, `0x10008db9`, `0x10009050`): a small builder may capture if ordered to, and no script's pick names one |
| 13 | 2 | `UNIT_FREE_UNIT`/`_FREE_CAPTURER`/`_ANY_UNIT`, type | pick a free unit of a type, a free capturer, or one free or on a lighter problem |
| 51 | 39 | *id*, `TRUE`/`FALSE` | reserve a unit from every problem, or free it: it writes the unit's problem word, `0xfffe` or −1, and nothing else (`0x1000e0d9`, `0x1000e0be`), so the problem the unit was on goes on counting it |
| 34 | 29 | type | how many entries of the running clan's own SuperAI list (`+0x8c`) have **exactly** that type and a logical id; a building is on the list (`0x10009c30`, [34-progression.md](34-progression.md#what-the-scripts-ask--read-and-measured-1)) |
| 31 | 48 | *clan*, class mask | how many of clan *clan*'s units have a type sharing a bit with the mask: the entries of that clan's SuperAI unit list (`0x10055398[clan] +0x8c`) whose logical id is set. The clan's takt writes −1 into the id of an entry whose object is gone or another clan's, so a destroyed or captured object counts until that clan's next takt ([34-progression.md](34-progression.md#what-takes-an-object-off-the-clans-own-takt--read)) |
| 38 | 13 | *clan*, `FREE_UNITS`/`ALL_UNITS` | the summed strength at full (`0x100065e0`) of what that clan's list holds: with `ALL_UNITS` every entry whose object answers, its buildings and hero among them; otherwise the battle units of exactly `0x1008000` whose problem word is −1 (`0x1000cd8a`–`0x1000cdb6`). All 13 calls name the running clan, 4 of them `ALL_UNITS` |
| 11 | 11 | type | 1 when the clan has as many of the type as its `dMax*` variable allows, or **has ever had** as many filed on its list as that type's own bar ([below](#function-11s-two-bars--read-and-measured)) |
| 49 | 9 | — | the clan's free minds |
| 39 | 1 | *id* | 1 when the id names an object |
| 52 | 47 | *id* | the object's **owner**, its slot 17: a clan's index, 65534 once destroyed; `ERROR` only when no object answers the id. The object is the system areal map's by logical id, asked through the clan areal map's slot 7 ([34-progression.md](34-progression.md#what-the-scripts-ask--read-and-measured)) |
| 61 | 7 | *id* | the object's type word, its slot 14; `ERROR` if none |
| 66 | 6 | *id*, float out | the type word, and 0.04 for a generator, 0.05 for a factory, 0 for other buildings |
| 72 | 1 | *id* | the object's property `0x201` |
| 58 | 1 | *n* | the clan's building number *n*, from 0 in its list's order, that can be upgraded; `ERROR` when there are not so many ([below](#function-58-walks-the-buildings-to-upgrade--read-and-measured)) |
| 54 | — | … | a unit's current order |

**Places and targets.** The SuperAI keeps its clan number at `+0x7c`, its base's
centre at `+0x80`/`+0x84` and a radius at `+0x88`. *Enemy* below is an object of
another clan whose entry in the SuperAI's clan table (`+0x448`, 16 bytes a clan)
is 0; that the table holds the mission's alliance matrix, 0 towards enemies, is
a *guess*.

**What these functions measure is a strength, not a distance** (*read*), and the
float *f* is the radius it is measured over. `0x10006130` walks the areal map,
keeps every **unit** standing within *f* of a point — the enemy's alone unless a
clan is named, in which case that clan's, and [no building](#what-a-place-is-held-by--read-measured-and-seen) —
and sums `(q + 0.8) × p × 1e-5` over each (`0x1000fc70`, over the two floats an areal-map entry caches at `+0x20` and
`+0x24`; the same formula gives one unit's strength at `0x100065e0`, over
`IControl` property `0x36` and interface `0x204`'s `+4`). What those floats are
is read [below](#what-a-strength-is--read-and-measured): **guns over hit
points**. So what these functions write into their "out" operand is **how
strongly a place is held against the clan asking** — which is what a script
hands `TAKE_BY_HITS` to size the group it sends:
`dTemp3 = fn44(fT, ERROR, TARGET_BY_LOGIC_ID, dX)`, then
`fn25(TAKE_BY_HITS, dTemp3, …)`.

**A strength reaches the script as a whole number** (*read*, and *measured*).
The result slot is four bytes and a `DWORD` destination takes them as they
stand ([Values](#values-one-type-into-another--read)), so what matters is what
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

**A picker with nothing to pick still writes.** Functions 35, 36, 37, 64 and
71 start from a best of 1e12 (the float `0x5368d4a5`, `0x1000c85f`,
`0x1000dbbf`, `0x1000cef6`, `0x1000e8ff`, `0x1000f146`), and with no candidate
they answer `ERROR` and write that best, truncated, all the same: 999,999,995,904
is 3,567,583,232 in its low word. Functions 47 and 67 start from 0 and write 0
(`0x1000da1a`, `0x1000eed7`).

Six of them **pick the least**: 35, 36, 37, 40, 64 and 71 gather their
candidates, score each, and keep the one whose score is strictly below the best
so far — the least defended, not the nearest. 44 and 67 score without picking.
An earlier reading of this page called the score a distance and these functions
"the nearest"; it was wrong.

#### What a place is held by — *read*, *measured* and *seen*

**Units, and no building.** This page said *every object* until 2026-12-24. The
clan's areal map files what stands in an areal in two lists, by the top bit of the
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
hid every building with a bunker or a tower building within *f* from a script that asks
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

openparkan counted the buildings, so the Generator held itself with 19 and the bunker
itself with 7,213, the bunker was never asked for, and both its spiders went to the
Generator at 44 s. *Measured* at 1:52 over 30 walk seeds, medium, the hero on the
recording's way and shooting at what he shot at there: TSW-6 within 250 m of the bunker
in **0 of 30** before and **27 of 30** since, 115 m off in the middle run; with the hero
standing still, 0 and 28; and 30 of 30 at 2:53, where an older recording
(1X-DyyPw0_w) has it by the bunker still. The Generator is asked for at the first takt and held by 0 in
all 30, the southern place at 44 to 74 s and the bunker at 74 to 112 s. Which of the two
spiders stays turns on the hero: in the 8 runs where TSW-4 and TSW-5 both die, as they
do in the recording, one of the two takes their place at the Generator, TSW-7 in 6 and
TSW-6 in 2, and in the other 22 neither does. [The call for
help](31-packages.md#the-call-for-help--read-measured-and-seen) has no part in it: the
nearest unit hit in the recording by then, TSW-5 near (545, 650), is 497 m from
TSW-6's post, and with the call alone the count is still 0 of 30.

*Not established*: where on its patrol the recording has it. It is west of the bunker
there, and openparkan's in 1 run of 30, coming back from the southern place on the
other side.

**Functions 37 and 67 pass no radius, because they carry their own** (*read*): each
hands `0x10006130` the float 250 and the clan's own number (`0x1000cf9d`–`0x1000cfb3`,
`0x1000ef7a`–`0x1000ef90`). That routine's clan word is a filter: at −1 it takes
any clan the table has hostile and never the asker's, and at a number that clan's
alone (`0x100061d8`–`0x1000620d`). So these two measure the **guard a building
has**, not who is against it, which is what their use wants: each of the five
raises `PBM_BUILDING_PROTECT` with the figure as its third parameter, 37's when it
falls under `dBuildingProtectHits`, and that `_Start` gathers only
`dBuildingProtectHits − p3`.

| fn | uses | arguments | does |
|---:|---:|---|---|
| 19 | 58 | x out, y out, clan out | write the base's centre and the clan's number into the three — it reads the base, it does not place it |
| 68 | 9 | range | a range above 0 becomes the one the base radius is taken within, and the radius is taken afresh from 0; the result is 1 ([The base radius](#the-base-radius--read)) |
| 63 | 3 | *id* | 1 when the object stands inside the base radius |
| 44 | 21 | *f*, *clan*, target kind, target… | the strength standing within *f* of a place or an object, of that clan or the enemy's for `ERROR` |
| 18 | 2 | x out, y out | the first point of a spiral about the base whose ground holds and which stands 250 from every building, every lode no mine claims and every site given in the last minute; (0, 0) for none, and the result 1 ([below](#function-18-puts-a-building-site-on-a-spiral-about-the-base--read)) |
| 40 | 1 | x out, y out, strength out | the lode no mine claims that lies nearest the base, its x and y and the enemy's strength within 350 of it, answering `ERROR`; with none unclaimed, the mine of a hostile clan with the least held about it, answering **its id** and its strength; with none of those, `ERROR` and (0, 0) ([The place list](#the-place-list--read)) |
| 35 | 5 | *f*, strength out | an enemy building no `PBM_BUILDING_CAPTURE` is raised for, the least defended of its rank: a generator first, then a factory, a mine, a research centre, a storage, anything else last |
| 36 | 2 | *f*, strength out | the enemy **unit** with the least held against it |
| 71 | 9 | *f*, type, strength out | the enemy building whose type word is **exactly** that type with the least held against it; `ERROR` when the enemy holds none |
| 64 | 3 | *f*, strength out | the enemy building inside the base radius with the least about it |
| 47 | 8 | range, strength out | an enemy unit within the base radius and the range past it that no `PBM_BASE_DEFENCE` is raised for: the first hero, else the strongest, which must beat 0 ([The base radius](#the-base-radius--read)) |
| 37 | 3 | strength out | the clan's own building with the least **of the clan's own strength** within 250 of it (`0x1000cedf`) |
| 67 | 2 | strength out | the first factory on the clan's list, and the clan's own strength within 250 of it (`0x1000eec7`) |
| 10, 46, 55 | — | … | an areal-map entry of another clan; the base radius; a bounds test |

**Economy.**

| fn | uses | arguments | does |
|---:|---:|---|---|
| 3 | 3 | — | the clan's power available minus power demanded — the distributor's totals the HUD reads ([23-economy.md](23-economy.md)) |
| 16 | 1 | type, resource | free space for the resource, summed over the clan's buildings of the type |
| 17 | 1 | type, resource | the resource held, summed; `RESOURCE_LEFT_ORE` asks property `0x105` |

**The mission.**

| fn | uses | arguments | does |
|---:|---:|---|---|
| 30 | 244 | kind, value | hand both to the message callback `iron3d.dll` gives `CreateSuperAI` (`iron3d.dll:0x10060ce0`), channel 0 |
| 57 | 14 | *a*, *b* | the same callback, channel 2: run `mission.cfg`'s `script`*a* as a console command ([below](#channel-2-runs-a-line-of-the-missions-script-block--read-and-measured)). *b* is never read |
| 59 | 26 | delay | the clan's seconds clock plus the delay (`+0x854`, which the constructor sets from `timeGetTime` over 1000 and each clan takt steps 7 on: [34-progression.md](34-progression.md#when-the-mission-handler-runs--read)) |
| 60 | 20 | time | 1 once that time has passed — the clock strictly above it, compared unsigned — else `ERROR` |
| 70 | 1 | *n* | a random number below *n* |
| 32 | 62 | *route*, *id* | 1 when the unit with logical id *id* was last reported inside route *route*, the system areal map's tactical areal of that id (slot 33). Read here once as two clans; 36 of 36 resolved calls pass a route id and a unit's logical id ([34-progression.md](34-progression.md)) |
| 43 | 10 | — | load the files in `UNITS\UNITS\AI\` into the design store at `+0x40c`, which also keeps the place list function 40 reads, and mark the designs the clan's tree has researched ([below](#what-the-store-holds--read-and-measured)) |
| 41 | 2 | *id* | mark them again, then order the building *id* to research the cheapest design the clan cannot build yet (order 16, `TARGET_BY_NAME`): 1 taken, 0 not — which ends `PBM_MAKE_RESEARCH_Start` as solved — `ERROR` for no such building ([below](#the-byte-at-0x104-is-the-clans-research--read)) |
| 65, 56 | 1, 2 | — | 1 when the clan may build a medium or large design with 105,000 of guns, a winged missile's carrier (`dLargeResearched = fn65()`); the byte at `+0x431` |
| 69 | 7 | *n* | store *n* at `+0x41c`, the design store's own `+0x10`: **how far down its ranking the AI's next build may reach** ([below](#function-69-sets-how-sloppy-the-ais-design-pick-is--read-and-measured)). Negative is ignored; the result is 1 |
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

#### Function 11's two bars — *read*, and *measured*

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
event 2 (`0x10001880`), and so the brain's `+0x364`..`+0x37c`, where this page
named them wrongly as the brain's. A search of `.text`'s raw bytes for each of the
fourteen displacements, in both coordinates, finds three things that address them:
**the seven `inc`s** of event 2 (`0x10001964`–`0x100019a9`), **the seven reads** of
function 11 (`0x1000c733`–`0x1000c810`), and **the constructor's seven zeros**
(`0x10005814`–`0x10005838`). The other hits are stack slots and the plain 1000 of
`0x3e8`. No `lea` reaches them, and the save's AI state does not carry them: slot
19 and its reader do not address them, where the same bytes find `+0x854`, the
clock (`0x10002399`, `0x10002510`). The control is `+0x3d8` beside them, 65 sites
by the same search, and `+0x3dc`, 6. ~~A clan's next SuperAI, after a load, starts at
zero and counts what is filed then; that filing is not followed here.~~ **What a load
does to them is read** ([below](#after-a-load-the-counts-start-again-from-what-stands--read)).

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

##### After a load the counts start again from what stands — *read*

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
slot 19 writes and its reader reads without addressing them (above).

*The engine's saves are its own format* ([17-saves.md](17-saves.md#the-engines-own-saves)),
and carried the counts across whole, history and all. Its load now does as the game's
does: the counts start again from the buildings standing, each clan's of each type
(`Progress::file_standing_again`). ~~What else a SuperAI built anew means after a load --
its list filed afresh, its base radius and range from 0 and 700 -- is not followed here,
and the engine carries those across as they stood.~~ What else it means is read next.

##### What else a SuperAI built anew starts from — *read*, and *measured*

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
([The base radius](#the-base-radius--read)). So after a load the radius is what the buildings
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
3. the seconds clock (`0x10002510`; [17-saves.md](17-saves.md));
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
among them ([24-motion.md](24-motion.md#flag-0x800-is-the-units-leave-to-be-ordered--read-and-measured)).
The save does not carry that word and does not need to. The behaviour's first takt gives the saved
orders back through `AddOrder` ([17-saves.md](17-saves.md)) at `0x10004fb5`, before it calls the unit
takt (slot 56, its one call at `0x100050bf`) that would take the leave away from a drive under
0.5 m/s, so every order but a build, a construction sphere and an upgrade is taken again. The node
lives come back through the change of life (`Control.dll:0x10017b30` → `0x10010f30`), which asks for
the live limits to be worked out again, so the drive the unit takt then copies is the saved one. With
the script's variables, its clock and its reservations above, a load leaves a script's unit taking
what function 15 gives it exactly when it would have taken it unsaved: C03 M02's second raid is said
after a load between the raids in Part 6 ([34-progression.md](34-progression.md#the-convoys-two-raids--read-and-measured)).

*The engine* carried the list, the radius, the planner and the takt across a load as they stood.
It builds them anew now (`Progression::built_anew`): each list refiled with what stands, the planner
keeping only its `PBM_BUILDING_INF_CAPTURE` problems, raised afresh, and the reservations of units
on the new list, the radius taken afresh from the buildings, the takt due at once (*run*,
`a_load_builds_the_enemys_superai_anew_and_its_takt_runs_at_once`: Single.01's enemy, its wants
standing and its builder on one when saved, has none and no unit on any when loaded, and wants them
again on the first tick). The range, the spread and the store it carries, which is what `Init` gives
them again, and it does not run `Init`, whose effects the state undoes. The one thing it cannot
follow is the refiled list's order, the saved world's walk, parent before child, which its own
saves do not keep: the list keeps its order less what is gone (a stand-in), and function 58 counts
in that order.

#### Function 58 walks the buildings to upgrade — *read*, and *measured*

The handler (`0x1000e4ff`) starts from `ERROR`, walks the clan's own list (`+0x8c`), passes over
an entry whose id has not the top bit, and answers the id of the *n*th that `0x100068b0` says yes
to. That routine, the brain's, asks in turn:

1. that the object answers, and stands no further from the base's centre than its radius
   (`0x1000690e`);
2. that its Type is none of eight (`0x10006923`–`0x10006975`): the generator, the Outpost, the main
   teleport, the bridge and the ruin, which an Upgrade row refuses the player too
   ([41-commander.md](41-commander.md#which-rows-it-offers)), and the three bunkers;
3. that its property `0x20c` is 0, no construction sphere running, and its owner word not `0xfffe`;
4. that its level, property `0x209`, is below its Type's scheme's count less one
   (`0x100069ab`–`0x100069be`);
5. that every part of the scheme's next `.dat` is researched in the clan's tree (`0x1000f7a0`, over
   the brain's `+0x3b0`).

*Measured*: one script calls it, `scream`, in `Problems0`, which counts *n* up from 0 in a loop that
only `ERROR` ends, and raises `PBM_UPGRADE_NEEDED` for each building it is told. `scream` plays
Single.01's enemy and Single.02's two; no campaign mission names it. ~~**The engine does not answer
it**, and its 0 for every *n* keeps the loop going until a run's million nodes are spent, so the 23
nodes after the loop never run: no `PBM_BUILDING_PROTECT` for the first factory, no medium tower
wanted while the clan has fewer than three, and no `PBM_BASE_DEFENCE`.~~ **The engine answers it**
now ([`progress.rs`](../engine/crates/parkan-world/src/progress.rs)), and on Single.01 the loop ends
at its first question: none of the enemy's buildings has its next step researched in `scream.trf`'s
tree, so *n* = 0 answers `ERROR`. The 23 nodes after it run on the clan's first takt -- the first
factory wanted guarded, a medium tower wanted, and its builder sent to put one up on function 18's
site ([below](#function-18-puts-a-building-site-on-a-spiral-about-the-base--read)). With every part
researched, the control, the same takt names the buildings and wants them upgraded (*run*,
`single_01s_enemy_gets_past_its_upgrade_loop_and_sends_a_builder_to_a_tower_site`).

Two things the test leans on are read with it. The radius it measures against is not 0 until a
script sets one: every takt takes it again ([The base radius](#the-base-radius--read)), so `scream`,
which never calls function 68, has one. And its first test's position is the object's own, asked
through the clan areal map's slot 7 (`0x100062d0`), so a destroyed building's shell, which is never
deleted, is measured where it stands -- and then refused on its owner word.

#### The base radius — *read*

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

*Before this read the engine measured function 47 from the range alone and took the radius only
from function 68, as the farthest building within the range with no margin*; the four scripts that
pass 0 never raised `PBM_BASE_DEFENCE` but for a unit standing on their centre. On C04 M02 the
read puts the hero on generator 14's pod, 479 from clan 2's centre, inside its defence, and
the clan sends a warbot at him before any capturer
([31-packages.md](31-packages.md#each-tick-slot-7-0x10030300--read)).

#### Function 18 puts a building site on a spiral about the base — *read*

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
2. **every lode no mine claims**, from the design store's place list ([below](#the-place-list--read));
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

#### The place list — *read*

The design store at `+0x40c` keeps a list of places at its `+0x18` (count) and `+0x1c` (24-byte
records), which functions 18, 40 and 53 each fill again as they start (`0x10010e40`). It is the
system areal map's **mineral lodes** (slots 25 and 26), the mission's trailer records, in their
order: a record holds the lode's x and y, the lode's `+8`, which is 0, whether it is found (the
lode's `+0xc`, [31-packages.md](31-packages.md#mineral-lodes--read-and-measured)), and two words a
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
raises `PBM_MINE_NEEDED` ([Function 11's two bars](#function-11s-two-bars--read-and-measured));
Single.02's two are placed with none and raise it on their first takt. Single.02's map has four
lodes, none claimed: clan 1's base at (2549.6, 975.9) has (2875.0, 485.7) nearest, 588 off, and
clan 2's at (559.4, 2791.7) has (301.0, 2869.6), 270 off.

*The engine answered it 0*, which the handler took for a mine's id: it raised a capture of object 0
at 0.551, above everything else the clan wanted, which found no capturer and asked for a warbot; in
the first 18 s of play neither of Single.02's enemies gave any of its units an order (*run*). It answers both passes now (`Answers::next_mine`), and on their first takt the two
send their builders to put a mine up on those two lodes (*run*,
`single_02s_enemies_send_their_builders_to_the_free_lode_nearest_their_base`).

## Channel 2 runs a line of the mission's `script` block — *read*, and *measured*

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
[below](#what-the-consoles-create-bcreate-and-death-do--read-and-measured).

## What the console's `create`, `bcreate` and `death` do — *read*, and *measured*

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
(`0x10077480`, [23-economy.md](23-economy.md)) with different inputs:
- **The clan** is the fourth field, taken as the index into the level's clan
  table, as a placed object's clan word is ([04-missions.md](04-missions.md)):
  it is handed to `CreateObjectFromScheme` and indexes the clan's SuperAI at
  `+0x774`.
- **The place** is (x, y) and, for its height, the level's probe for the highest
  landscape or building surface there (`0x100a14d0` with mask `0xa`, 0 where it
  finds none; [39-boarding.md](39-boarding.md)) **plus 2** (`0x10077562`, the
  float at `0x100e5c0c`). The mission placer adds 1 (`0x100774a7`).
- **The third field is not a height.** The help text calls it `<z>`, but
  `0x10077520` takes its cosine and sine and builds a turn about z from it,
  alongside a second angle compiled as 0 (`0x100e5d70`), so the unit's own x
  axis points to (cos *z*, sin *z*): **the third field is the heading in
  radians**, the turn a placed object's `rotation` gives
  ([04-missions.md](04-missions.md)). All 18 shipped `create`s pass 10, so
  every unit they make faces 10 rad, 213°.
- **No host building, no given id**: the vertex pair is −1, −1, and the id −1,
  so `CreateObjectFromScheme`'s bit 2 is clear and the areal map gives the next
  robot id.
- **Create flag 8 unless the game is the auto-demo** (`+0xe5`, `0x1007765a`),
  as the loader's: **the unit takes one of its clan's free minds, and with none
  free it is not made** ([23-economy.md](23-economy.md)). The handler does not
  test what it gets back; it goes on to ask the object for interface `0x10`
  (`0x1003d54e`).
- **It is filed on its clan's list at once**: the handler asks the new object
  for its id (interface `0x10` slot 12) and sends the clan's SuperAI slot 4
  event 1 with it (`0x1003d560`), the event a unit placed at the load is filed
  with ([34-progression.md](34-progression.md)). So function 31 counts it, and
  function 25's `TAKE_ALL_FREE` takes it.

All of that happens **inside the call to function 57**, before the script's
next statement: the callback is called directly. Campaign 2 Mission 02's
`Mission` handler depends on it. It runs its three `create`s and, in the same
run, completes its bonus objective once neither `Enm` nor `Enm2` has a robot
(`c2m2p` nodes 40–53); the three are `Enm2`'s first.

**`bcreate(x, y, z, clan, file, …)` makes a building standing finished.** It
builds an unturned matrix whose translation is **(x, y, z) as the fields give
them** — no probe — and hands it to the mission loader's building maker
(`0x10033cb0`, [23-economy.md](23-economy.md)) with the clan, id −1, the start
flag 0 and no filing of its own; the handler then files the building on its
clan's SuperAI as slot 4's event 2 (`0x1003dad8`). What follows from those
inputs:
- **No construction sphere.** `CreateObjectFromScheme` gives a building order 18
  only when create flag bit 1 is set (`ArealMap.dll:0x10015df3`, the same test
  `Behavior.dll`'s copy makes at `0x1001dfa3`). `0x10033cb0` sets bit 0 for the
  start flag and bit 2 for an id, never bit 1. The control is the builder's
  `CreateBuilding`, which passes 2 (`Behavior.dll:0x10029268`) and gets the
  sphere ([32-builder.md](32-builder.md)).
- **It is placed in the landscape at once.** Sent no code, a building's
  controller plans from its constructor's record to its code-0 anchor, and on
  **all 30** `fortif.rlb` building controllers the first state on that way runs
  action 20, `CLandscape::PlaceBuilding`, at the moment it is made. None runs
  action 1, which hides the building (*measured*, through the engine's planner,
  which [32-builder.md](32-builder.md#what-the-buildings-controller-does-with-the-codes--read-and-measured)
  measured against the same 30).
- **So its z does not matter.** With the start flag clear, the insertion sets the
  building down on the mean of its cut contour
  ([03-terrain.md](03-terrain.md#a-building-is-set-down-on-the-mean-of-its-contour--read-and-measured),
  [04-missions.md](04-missions.md#the-start-flag-keeps-a-building-at-its-file-height--read-and-measured)).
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
([32-builder.md](32-builder.md#the-construction-sphere--read-and-measured)) with
one class in its mask where the sphere's `0x414` has three. The mask is a class
set, bit *n* for class *n*: [42-selection.md](42-selection.md) reads `0xa` as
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

## Function 69 sets how sloppy the AI's design pick is — *read*, and *measured*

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

**How free the draw is** (*read*, and *measured*). Three things about it that
the formula does not show:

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
on easy; [What each clan may build](#what-each-clan-may-build--measured)). The
8 raises that ask for something else — 4 a `ROBOT_TRANSPORT` and 4 a
`ROBOT_BUILDER`, all by `SELECT_FASTEST` — are `c2m3e`'s, `c3m1e`'s and
`c4m2e2`'s, whose trees as shipped have researched **none** of the store's four
transports and, `c4m2e2`'s, none of its four builders, so the pick has no
candidate and the order is not given; and `scream`'s, with one of each and no
spread.

### What each `SELECT_*` scores — *read*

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

An earlier reading of this page said `SELECT_BEST_COMBAT` and `SELECT_FASTEST`
"rank by hit points and by speed". Only the second half was right: **"best
combat" is `(guns + 0.8) × hit points × 1e-5`**, and it is `SELECT_BEST_ARMOR`
that ranks by hit points alone. A second reading then put numbers on it — the
small `23_swlk1` at 228.6 over the large `AI_LS_10` — that were the engine's
stand-ins for the two floats and not the game's. The game's own are in
[What the store holds](#what-the-store-holds--read-and-measured): `23_swlk1` is
worth **50.7** and `AI_LS_10` **4,146**, and by strength a bigger chassis beats
a smaller one almost throughout.

**The sort** is a selection sort that exchanges (`0x10010a37`–`0x10010aa5`):
for each place in turn it finds the first of what is left that scores
*strictly* more than any before it and swaps the two entries, in the index
array and the score array alike. It is not stable — the entry swapped out of a
place lands wherever the larger one stood — and that exchange is all that
orders equal scores.

**`SELECT_SMALLEST`, 6, is not the weakest.** It skips the draw (`0x10010aab`)
and starts from the last of the ranking (`0x10010b65`), which is what this page
read before and stopped at. The loop that follows (`0x10010b73`–`0x10010b96`)
walks the ranking **from the best down** and takes the first design whose
`+0x10c`, its size class, is **at most 2** — a small or a tiny chassis — and
only when there is none does the last of the ranking stand. So "smallest" is
*the strongest warbot the clan can build on a small chassis*. The one raise in
the corpus that asks for it is `c3m2e2`'s, and that is what its clan builds on
every recording ([below](#what-the-recordings-name--seen)).

**The candidates** are every design whose `+0x108` Type **equals** the order's —
an equality, not a mask (`0x10010833`) — whose `+0x104` byte is set
(`0x10010837`) and whose Type does not carry `CLASS_BUILDING` (`0x1001083d`).
The byte is **the clan's research**: it is set when every part of the design is
researched in the clan's own tree, and it is what decides an enemy clan's whole
force ([below](#the-byte-at-0x104-is-the-clans-research--read)). With no
candidate the pick answers −1, `0x10010be0` turns that into no design, and
function 15 gives no order and leaves 0, *refused* (`0x10008692`).

**The factory-size gate is dead code** (*read*). Before the draw, `0x10006820`
walks the clan's own object list for every entry of type `BUILDING_PLANT`, asks
each for property `0x201` and keeps the **largest** — the biggest factory the
clan owns. Its answer is then thrown away: `or eax, 0xffffffff` at
`0x10010af5` overwrites `eax` before the comparison at `0x10010b0f` that would
have used it, so that comparison tests a size class against `0xffffffff`
unsigned and always passes. The pick applies no size limit; a design too big
for the factory is refused later, when `M_Task_Construct` starts
([36-factory.md](36-factory.md#what-the-start-refuses--read)). `SELECT_SMALLEST`'s
own loop is the same shape with a 2 where the factory's size would have gone
(`0x10010b73`), and that one is live.

The scripts pass the mode as the `TARGET_BY_NAME` target of
their `ORDER_BUILDING_CONSTRUCT`, out of the problem's third parameter
(`dT1 = fn29(d2)`): all **108** raises of `PBM_ROBOT_NEEDED` in the corpus pass
a `SELECT_*` there — 65 `SELECT_BEST_COMBAT`, 42 `SELECT_FASTEST`, one
`SELECT_SMALLEST`.

*Measured*: **all 7 calls sit in `Init`**, in 6 scripts, every one of them an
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
([23-economy.md](23-economy.md#the-bot-limit-is-the-clans-mind-count--read-and-measured));
the three that never call 69 — `c1m3e`, `c1m4e`, `scream` — keep the spread at
0 and always take the best their `SELECT_*` ranks.

**Neither function's result is ever read**: 0 of the 14 calls of 57 and 0 of
the 7 of 69 name a destination, so what 69 leaves in the result slot goes
nowhere.

### What the store holds — *read*, and *measured*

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
game on the machine it ran on, and this page reads it as a measurement. It is
not shipped data: an install the game has not been run on has none.

**A record is 0x124 bytes.** The fill builds a real object from the scheme
(`ArealMap.dll:CreateObjectFromScheme`, `0x10010ce3`), reads it, and deletes it
again (`World3D.dll:DeleteGameObject`, `0x10010dd8`):

| at | what | asked of the object |
|---|---|---|
| `+0x000` | the scheme's path, `UNITS\UNITS\AI\<file>` | — |
| `+0x104` | the *may build* byte | not the fill's: [below](#the-byte-at-0x104-is-the-clans-research--read) |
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
[What a strength is](#what-a-strength-is--read-and-measured), **70 of 70**.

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

### The byte at `+0x104` is the clan's research — *read*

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
   not list ([16-research.md](16-research.md#the-interface-over-the-record)) —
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
— state 7 of [16-research.md](16-research.md#trf1-is-state-not-a-label)'s five.
It is not "the scheme built", and nothing about a design's size or role enters
it.

**The tree is the clan's own**, with the flags its `.trf` ships and whatever
the clan has researched since. `iron3d.dll` hands each clan's `IResearch` to
that clan's SuperAI as the mission's objects are made (`0x100605fc`, SuperAI
slot 21, `ai.dll:0x10001fa0`), which stores it in the store's `+0x20`
(`0x10010e00`); slot 10 hands the same pointer back (`0x10001f90`), and it is
what the clan's research centres research from
([16-research.md](16-research.md#the-task)).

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
[16-research.md](16-research.md#what-function-41-does-for-a-clan--read-and-measured):
`Enm2` of C04 M02 from 43 of the 77 records to 50, for 247.5 ore; `scream`'s clans
from 9 to 16, for 30.

**Function 65** asks the store whether the clan may build a design of a medium
chassis or larger whose gun total is 105,000 or more (`0x100111d0`, the float
at `0x10034688`) — a winged missile's carrier — and latches the first yes at
`+0x14`; its one caller is `scream`'s `dLargeResearched = fn65()`.

### What each clan may build — *measured*

For each clan whose script builds by name, the 59 warrior designs walked
against its own tree as the refresh walks them, and ranked by the game's own
floats. *F*, *S*, *W* and *T* are the chassis letter of a unit's name
([35-hud.md](35-hud.md)): flying, walking, wheeled, tracked.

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

### What the recordings name — *seen*

"Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw) and "Part 6.5"
(9SBZOCWv_vE) play C03 M02 on the easy level, and the target panel names what
the two enemy clans build. A name is the size letter, the chassis letter, the
role letter and the clan's running count ([35-hud.md](35-hud.md)). The mission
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
- **No walker and no flyer is named in either recording.** A ranking of the
  whole store by the figures this page carried before would have had `Enm1`
  build small walkers.
- **Not explained**: *MWW-21*, *-22* and *-23*, and *LTW-34* and *-35*.
  `23_m2`, a Medium Wheel, is the **eighth** of `Enm1`'s ranking, one past the
  spread; `Enm2`'s `SELECT_BEST_COMBAT` raises, spread 2, reach only the three
  large *T*. And *MTW-3*, *-4* and *-5* in a row are one design of seven drawn
  three times running. [Below](#enm1s-builds-against-the-read--read-measured-and-not-explained).

The names were read off the recordings in this round's playthrough analysis;
*MTW-3* (Part 6.5, 9:10) and *SWW-5* (19:58) were looked at again here, at the
video's own resolution.

#### `Enm1`'s builds, against the read — *read*, *measured*, and *not explained*

The read was gone over again from the raise to the factory, each step against
the binary, to find what makes `Enm1` build medium tracked warbots first.
**Nothing in it does.** What each step is, and what it leaves:

- **The type and the mode.** Function 15 hands the pick its order's parameter
  and its `TARGET_BY_NAME` target (`0x1000866a`, `0x10008671`), which
  `PBM_ROBOT_NEEDED_Start` reads back out of the problem's *p1* and *p3*:
  `ROBOT_BATTLEUNIT`, and whatever `SELECT_*` the problem holds **at that
  takt** — the last heavier want's, not the first raise's
  ([The planner](#the-planner-when-a-_start-runs-and-when-a-_continue--read-and-measured)).
- **The candidates.** Type equal, the byte set, not a building: **44** of the
  59 on `c3m2e.trf`. The store's test of a design and the factory's of a paid
  bot are the same walk on the same tree, *researched* and *in the tree* of
  every part (`ai.dll:0x10011530`, `Behavior.dll:0x10029810`), and on this tree
  a design is researched whole or has a part out of it, 44 and 15, so nothing
  the store lets through does the factory refuse.
- **The figures** are the game's own, at ratio 1 on every level
  ([above](#what-a-strength-is--read-and-measured)).
- **The sort** takes the first of what is left that scores strictly more
  (`0x10010a5c`, `test ah, 5`): largest first, equals in the store's order.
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
class and count, as every unit's name is ([35-hud.md](35-hud.md#name-and-status--read-and-seen)):
`AI_L1` and `32_l1` would both be *LWW*. So the recordings, as far as this goes, cannot tell the
store's files apart either.

The two recordings also agree on every count they share: *MTW-3*, *LWW-8*,
*MWW-21*. ~~Whether Part 6.5 starts from a save of Part 6's is not established.~~
**It does not** (*seen*): Part 6.5 opens on the campaign menu at 0:08, picks *The
Convoy* at 0:20, and plays its briefing at 0:37, with the hero on foot from 1:50.
The agreement is two runs of one mission, not one run.

**What the names are** is not in doubt: the letters are the object's size
class, its chassis type and its Type, and the number one more than a count its
clan keeps ([35-hud.md](35-hud.md#name-and-status--read-and-seen)), so *MTW* is
a medium tracked warrior and only `m_stopper`, `m_dblhow` and `41mtrk1` of the
44 are one.

**One more thing the read gives, which the recordings do not contradict.** From the
takt after the player takes one of `Enm1`'s buildings, the clan — whose every
warbot is too large to capture — asks for a robot at 0.801 by `SELECT_FASTEST`,
and that want takes the build problem over for as long as the clan has no
capturer ([What ends a problem](#what-ends-a-problem--read-and-measured)). Its
seven fastest are small flyers, `speed_c4` at 27.6 m/s down to `laser_cpt` at
24.6, none of them an `AI_*` file. The mission's first objective has the player
take `Enm1`'s generator, and neither recording names an `Enm1` flyer. ~~Whether
one was built and not looked at, or none was, is *not established*.~~ **None could
be**: the capture takes the clan's ore or its factory, and its free bot is long
spent ([The capture want, run](#the-capture-want-run--read-run-and-seen)).

So the read stands as it was, and what it gives on this install's files is not
what was recorded: the kinds and their shares are those of a store with the
`AI_*` designs out of it.

## `fDifficulty` is the game level, 0, 0.5 or 1 — *read*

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
`[CS] GAME_LEVEL`, 0 easy, 1 medium, 2 hard ([22-settings.md](22-settings.md)),
the same word the level ratio is picked by ([26-damage.md](26-damage.md)).
That last step was *derived* here and is now *read*: `CreateSuperAI` is
`ai.dll`'s ordinal 1, `iron3d.dll` calls it from one place (`0x100391d2`, in
`0x10039170`), and that routine's one caller walks the mission's clan records
and pushes **the `+0x150` of the object at the game's `+4`** as its second
argument on each of its ways in (`0x10060204`, `0x1006021e`, `0x10060233`,
`0x1006023e`, into `0x1006024a`), which `0x100391ad` hands on as the seventh.
That is the word `GAME_LEVEL` is stored in (`0x10028e93`) and the one the level
ratio reads, through the same two steps (`0x100760db`–`0x100760de`). Every clan
gets the same level.

**So every difficulty branch in the corpus is the game level.** `fDifficulty`
appears in 25 of the 24 distinct formula lines the scripts carry
([What the corpus uses](#what-the-corpus-uses--measured)), and the three shapes
it takes on C02 M03 alone are the spread of the design draw
(`6 − 4·fDifficulty`, so 6 at easy and 2 at hard), the gate on the whole
`PBM_BASE_DEFENCE` block (`if fDifficulty > f0`, so **no base defence at all**
at easy) and `dPlaceProtectHits` (`100 − 40·fDifficulty`, and a flat 100 at
easy). Elsewhere it moves the Convoy's two raid timers by 300 and 400 seconds
([34-progression.md](34-progression.md#the-convoys-two-raids--read-and-measured)).

## What a strength is — *read*, and *measured*

The formula is `0x1000fc70`, three instructions long:

```
strength = (guns + 0.8) × hit points × 1e-5
```

Both floats are the object's own, and this page left them unnamed for a reason
worth writing down. The control system's
property interface (`Control.dll:0x1000dcc0`, 180 ids, 37 implemented) answers
neither 38 nor 54 — both fall to the default at `0x1000e002`, which returns 0
and leaves the caller's out-pointer untouched. That looked like a shipped bug
and it is not: **`LoadControlSystem` makes a derived class for every agent kind
but 9**, 0x670 bytes rather than 0x668 (`0x10032290`, constructor `0x10031490`,
vtables `0x1003d298`…), and *its* `ILifeSystem` slot 5 is a second dispatcher —
`0x1000e6c0`, ids 38 to 179, which handles the two and hands the rest down to
the base's (`0x1000e875`). Find the derived class before reading a property
table: the base's silence says nothing about what the object answers.

**Property 54 is what the object's life could be, 38 what it has** (*read*).
Both go through one helper, `Control.dll:0x100138b0`, which takes a flag:

| property | the hit points | the shield |
|---:|---|---|
| 54 (`0x36`) | `+0x58c`, the **maximum** summed over the nodes | device query 15, every deflector full |
| 38 (`0x26`) | `+0x590`, the life those nodes **have left** | device query 14, the shield as it stands |

`+0x590` is where the control system accumulates each node's life as it builds
the object (`0x1000fa42`), and `+0x58c` is a copy of it taken while everything
is whole (`0x1000fa7c`); both are rescaled together when a scale changes
(`0x10009f5d`), which is how [26-damage.md](26-damage.md) reads a node's life.
**The helper divides the life by what the armour keeps** (*read*, and
*measured*). `[+0x5b4]` is the control system's **armour**: creating a class-27
component allocates a 16-byte record — its owner, 1.0, 0 and 0 — and stores it
there (`0x1002d7b1`–`0x1002d7e3`), then fills it from the part; the damage
routine reads its `+4` and `+8` as the linear and square factors
(`0x10010218`, [26-damage.md](26-damage.md#armour--read-and-measured)), the
mass sum its `+0xc` as the rating (`0x1000fbac`) and the unit box's defence its
`+4` (`0x100139b0`). The helper divides the summed life by that same `+4`
(`0x100138e6`), the share of a small hit the armour lets through, and answers
`FLT_MAX` for an armour that keeps nothing (`0x1001391c`). So

```
property 54 = Σ nodes' life at full ÷ armour's linear factor
              + Σ deflector values 0–5 × shield value 0
```

and an object with no armour fitted is not divided. An earlier reading here
said the pointer was "never assigned anywhere in `Control.dll`" and the divide
never happened; the store at `0x1002d7e3` was there to be found, and the
game's own figures say the divide happens: over the **70** robots among the
store's 77 records ([What the store holds](#what-the-store-holds--read-and-measured))
the formula above, on the parts as shipped, gives the float the game wrote to 1
part in 10 million, **70 of 70**. `23_swlk1` is 5,414 points of nodes under an
armour that keeps 0.6236 and a 1,700-point shield behind a deflector of six
0.8s: 8,681.6 + 8,160 = **16,841.6**. The 70 are worth 1.6 to 6.1 times their
nodes' own life.

**The other float is the unit's guns**, `IGameObject` variable `0x204`'s `+4`
(*read*, and *measured*). The variable getter is `MBehaviour`'s own switch
(`Behavior.dll:0x1000a490`, the one [23-economy.md](23-economy.md#how-ore-reaches-a-consumer--read-after-two-corrections)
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
  ([14-controls.md](14-controls.md#ids-5-and-6-are-damage-a-second--read-and-measured))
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
and a tool, totals 150. This is **a damage, not a rate** — the interval plays
no part — and the reading this page carried, "a rate figure", was a guess at
id 6. *Measured*: Σ of each gun's round's damage, the clip's round where a clip
is fitted, is the store's `+0x114` on **77 of 77** records, and the game's
figure for `41mtrk1`, two 500-point guns on clips of 60, is 999.99994: the
division comes first, in single precision.

A strength is fresh on every ask, and an unarmed machine still counts: the 0.8
is what it is worth without a gun.

**The cached form and the live one do not measure the same thing** (*read*).
The clan areal map's contact record is 40 bytes and
`ArealMap.dll:0x10006e40` fills it from four interfaces at once: the logic id,
Type and clan at `+0`/`+4`/`+8` (`IGameObject` slots 12, 14 and 17), the
position at `+0xc`, and then **`+0x18` property 54, `+0x1c` device query 6,
`+0x20` property 38, `+0x24` variable `0x204`'s `+4`**. `0x10006130` sums
`(+0x24 + 0.8) × +0x20 × 1e-5` — property **38** — while `0x100065e0`, which
fetches one object by logical id, asks property **54**. So *how strongly a
place is held against you* is measured on what its defenders have **left**,
and *what your own group is worth* on what it would have at **full**. That
also names the three numbers [31-packages.md](31-packages.md#what-it-scores-slot-13-0x1002d390-and-lets-through-slot-12-0x1002d250)
weighs in every engagement score: its *a*, *b* and *c* are the life left, the
life at full and the guns' rate, so `2 − (a + 1) ÷ (b + 1)` is 1 on a whole
target and rises towards 2 as it is shot apart.

**The design store scores a design the same way** (*read*, and *measured*). Its
per-design fill (`ai.dll:0x10010c30`) builds a real object from the scheme
(`ArealMap.dll:CreateObjectFromScheme`) and reads five figures off it into the
0x124-byte record: `+0x108` the Type word, `+0x10c` property `0x201` (the size
class), **`+0x110` property 54**, **`+0x114` variable `0x204`'s `+4`**, `+0x118`
property 145 (the live top speed). Those are three of the six floats
`SELECT_*` chooses between ([What each `SELECT_*` scores](#what-each-select_-scores--read)).
The fill also computes the strength itself and drops it — the three calls
around it (`0x10010daa`, `0x10010db4`, `0x10010dcd`) are stubs that `ret`, a
trace that was compiled out. And because the game writes those records to
`preload.lda`, the store is where both floats above can be checked against the
game's own arithmetic: property 54 on 70 of 70 robots, the gun total on 77 of
77 records, and property 145 on 70 of 70, which is the constructor's own
speed for the unit box ([38-designs.md](38-designs.md)).

~~*Not established*: whether the game level's ratio
([26-damage.md](26-damage.md#the-difficulty-ratio--read-and-measured)) reaches
the object the fill builds.~~ **It does not** (*read*, and *derived*). The fill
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

### What a `TAKE_BY_HITS` amount is worth — *measured*, and *derived*

The scale is only useful with a number beside it. The store's 59 warriors run
from 0.065 for an unarmed small flyer, through 7.6 to 11.3 for the tiny
designs, 13 to 147 for an armed small one and 250 to 459 for a medium, to
2,573 to 14,878 for a large — and five orders of magnitude on for the winged
missiles ([What the store holds](#what-the-store-holds--read-and-measured)).
The same two formulas over all **374** robot assemblies under `UNITS` (*derived*:
the formulas are checked on the store's 70) give the **19** heroes 182.6 to
229.1 — `hero11` is 21,782 hit points, 7,354 of nodes under an armour that
keeps 0.6236 and 9,990 of shield, and 870 of guns, so **189.7** — and the 311
warriors a median of 213.

So a `TAKE_BY_HITS` amount of 25 is one armed small warbot, 150 the strongest
small one, and 500 two mediums; **the hero alone, whole, is worth 190**.
An earlier reading here priced the hero at 0.0589, on its nodes' life with
neither the armour nor the shield nor a gun counted, and concluded that a
two-digit amount was "a demand for guns" no group could meet on armour. It is
an ordinary patrol.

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

## The planner: when a `_Start` runs, and when a `_Continue` — *read*, and *measured*

A problem is a 0x64-byte record in a list at the SuperAI's `+0xa0`, and the
clan's takt (slot 3, `ai.dll:0x10001780`, every 7000 + rand % 1000 ms:
[34-progression.md](34-progression.md#when-the-mission-handler-runs--read))
walks it four times, in this order:

1. **The drain** (`0x10005910` → `0x10004ee0` per problem). Every problem with
   a code loses its **`+0x2c`** from its **`+0x24`**, and at 0 or below it is
   retired: `0x10005010` lets its units go and zeroes its code, its three
   parameters and its state, which frees the slot. The same step tests the
   problem's units and the actions function 27 filed on it, and any of those
   retires it too: [What ends a problem](#what-ends-a-problem--read-and-measured).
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
problems are still run, and nothing lighter is until the next takt. An earlier
reading here had the flag's sense backwards, repeating *while* a handler left
its problem unstarted, which taken literally never ends; the three relocated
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

**Nothing else writes `dCurrentProblem` or `dCurrentSender`** (*read*). The
SuperAI keeps pointers to the two variables at `+0x868` and `+0x86c`
([Which slot reads and which writes](#which-slot-reads-and-which-writes));
`0x10013770` is the value setter and `0x10013570` the getter. Sweeping every
memory operand at those two displacements — **ebp included, because this build
uses it as an object pointer** — returns the constructor's two stores of the
pointers themselves (`0x10001545`, `0x10001560`) and **20 loads**, of which
exactly **three reach the setter**: `dCurrentProblem` at `0x10001da4` (the
`_Start` pass) and `0x10001ea0` (the `_Continue` pass), and `dCurrentSender`
once, at `0x10005d7c`, from the argument of the event dispatcher `0x10005d70`.
The other 17 go to the getter — that is how each function handler finds the
running problem. So the three handlers that switch on `dCurrentSender`
([The jumps](#the-jumps--read-and-measured)) are reading whoever raised the
**event**, not whoever raised the problem. A first sweep for this page missed
`0x10001da4` by skipping `ebp`-based operands, and would have published one
writer where there are two.

**Every event writes it, one that runs no handler too** (*read* 2026-12-18): the
dispatcher stores the id before it tests anything. A unit's report that finds
it in a route sends its clan an event 6 for each such route, which runs nothing
and leaves the unit's id in `dCurrentSender`
([34-progression.md](34-progression.md#what-message-6-does--read-and-measured)).
*Measured*, over the 58 scripts: the variable's value is an operand in
`Fort_Captured` alone, in 23 calls in 14 scripts, which runs straight after its own
event's write; the three switches in `c2m3e`'s `PBM_BASE_DEFENCE_Start` take its
index, 21, as a handler ([The jumps](#the-jumps--read-and-measured)).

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
end of the list when there is none.

One thing the caching does (*read*, `0x10005a3b`–`0x10005a41`): a code whose
`_Start` is already cached is not looked up again, **either name**. A script
that defined a `_Start` and no `_Continue` would have its first raise abandoned
and its second made. *Measured*: no script is in that position — every code's
pair is whole or wholly missing in 58 of 58.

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

So the two numbers a problem is raised with are **a life and a drain**, counted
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
([below](#what-ends-a-problem--read-and-measured)); an earlier reading here
said the last alone.

**21 of the 176 raises are dead** (*measured*), because the script raises a
code whose handler pair it never defines: 17 of `PBM_ROBOT_NEEDED` in `c1m2e`,
`c2m4e`, `c3m4e` and `c4m2e1`, one of `PBM_BASE_DEFENCE` in `c2m1e`, and three
of `PBM_BUILDING_NEEDED` in `c3m1e`, `c3m2e` and `c3m2e2`. The name lookup
fails and the record is dropped, so four of the campaign's enemy clans ask for
warbots they will never plan for. The control is the other 155, whose pairs all
resolve, and the ten `_Start` handlers that sit in a script which never raises
their code — the mirror image, and harmless.

### What ends a problem — *read*, and *measured*

Six things, and five of them are tested in one place: the drain's step,
`0x10004ee0`, which the takt's first walk calls for each problem that has a
code. The sixth is the script's own `fn8`.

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

**The walk, in order** (`0x10005910`). First the clan's own unit list
(`0x10003e40` for each): a unit whose id no object answers, or whose owner word
is no longer the clan's number, is **lost** (`0x10003fc0`) — its mind is freed,
it leaves its problem, and −1 goes into its entry's id and type
(`0x10003ffc`–`0x10004003`), which is what takes it off functions 31 and 34's
count ([34-progression.md](34-progression.md#what-takes-an-object-off-the-clans-own-takt--read)).
Then each problem (`0x10004ee0`):

1. **Solving, and every unit it held has gone** (`0x100056c0`): the count is
   above 0 and every entry it counts is a hole. Asked only of a problem with a
   drain, or a `PBM_MAKE_RESEARCH` (`cmp [ecx], 0xa`).
2. **With a drain above 0, the count at `+0x20`** (`0x10004efa`–`0x10004f15`):
   a **solving** problem that holds **no** unit, or an **unstarted** one
   (`ST_NONE`) that holds **one**. This is the test this page left unfollowed.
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
([65534](#65534-is-a-destroyed-objects-owner--read-and-measured)), so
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
([The top bit](#the-top-bit-is-class_building--measured-and-read)). This page had
the factory given the order and asked what `M_Task_Reload` would make of it; the
routine's third test was the answer, and `M_Task_Reload` never sees a building by
this road.

**A unit's leaving** (`0x10004010`, three callers: a unit lost, a unit attached
elsewhere, a group released). The entry it had becomes a hole, −1; **the count
is not lowered**; and if the unit is marked critical the problem's `+0x30` is
set. The mark is the unit's, the `+0xc` of its own record, written by function
6 alone (`0x10004080`, one caller): a group's fill attaches without it, so a
unit keeps whatever function 6 last said of it. The count goes down in one
place, a group's release, by one for each unit the group lists (`0x1000561e`).

**`fn8`** (`0x10009b0d`, the setter `0x10005710`). For `ST_SOLVED` it calls the
retire `0x10005010` and **then** writes 2 into the freed record; for
`ST_UNSOLVED` it calls `0x10005040` and writes 3; any other value it writes as
it stands. So a solved problem keeps nothing the raise's duplicate test could
match — its code is 0 — and the `_Start` pass, which reads the state back, sees
a 2 and counts the problem started. `ST_UNSOLVED` frees the slot the same way
and reads as *not started*. The setter's other two callers are function 5,
which no script calls, and function 65's routine, which marks a
`PBM_BUILDING_CAPTURE` solved as it latches (`0x1001126b`).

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
  ends** (*derived*, and [run](#the-capture-want-run--read-run-and-seen)). With no capturer to send they raise `PBM_ROBOT_NEEDED` by
  `SELECT_FASTEST`, set `ST_SOLVING` and return — ahead of the two `fn27` calls
  at the handler's end — and no `_Continue` files an action. The problem is
  raised 1 / 0 and its capturers are attached `UNIT_NORMAL`, so it has no
  action to come true, no life to run out and no critical unit to lose: it
  stands for the rest of the mission, its `_Continue` sending a capturer at the
  building each time the last one's order is done, and asking for the clan's
  fastest design every takt there is none. The two that do not are `c1m2e`,
  which returns unstarted and so is tried again, and `c5m1e`, which raises
  nothing.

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

The queue line this answers supposed that nothing but the actions ends a
problem a handler left solving. Three other things in the same step do, and a
solving problem that holds no unit does not last a takt if it has a drain.

### The capture want, run — *read*, *run*, and *seen*

**Who is told** (*read*). `MBehaviour::Capture` (`Behavior.dll:0x10008e40`), for a
building, empties the order list and the task stack (`0x10008f11`, `0x10008f26`),
and then hands the behaviour's slot at `+0xcc` (`0x1000d580`) a record whose first
word is 7 (`0x10008f87`), while `+0x4c` still holds the **old** clan's SuperAI: the
new one is written after it (`0x10008fa0`). So `Fort_Captured` runs in the clan
that has just lost the building, with its id in `dCurrentSender`. The new clan's
list gets its entry from the building's record first (`iron3d.dll:0x10032ffa`); the
old clan's takes it off at its next takt.

**The derivation holds, run in play** on C03 M02 with `Enm1`
(`c03_m02s_capture_want_stands_and_its_flyer_is_drawn_and_never_built`). Its
`PBM_BUILDING_INF_CAPTURE` stands 1 / 0 with no action from the takt after the
capture to the end of the run, and asks at 0.801 by `SELECT_FASTEST` every takt it
has no capturer. What becomes of the asking depends on what the clan has left:

| `Enm1` has | what the want does | |
|---|---|---|
| no free mind | `PBM_ROBOT_NEEDED_Start` answers `ST_SOLVED` at once (node 1) | its six minds fill inside four minutes; nothing stands but the capture problem |
| a build under way, no ore | takes the problem over, weight and `SELECT_*`, and the problem stands | the design already drawn is the one in the factory |
| a free mind, an idle factory, no ore | a flyer is drawn and ordered, and stands at no ore | `speed_cpt` in one run, 90.5 ore; `FreeBotNum` is spent on the clan's first build |
| no factory | `_Start` raises `PBM_BUILDING_NEEDED`, which is dead in `c3m2e`, and returns unstarted | it holds back every lighter problem, as above |

**So the flyer is wanted and is not made, because the capture has taken what makes
it.** `Enm1` holds three buildings: a generator, a mine and a factory, and no storage.
Whichever of them the player takes, a paid build cannot finish. The factory taken,
there is nothing to build in. The mine taken, the distribution has no holder to draw
ore from. The generator taken, the mine's 24 of battery are flat inside half a
minute, a mine under a KPD of 0.1 **sets what it holds to 0**
([23-economy.md](23-economy.md), `Behavior.dll:0x1002cff6`), and at a KPD of 0 it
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
both parts ([34-progression.md](34-progression.md)); whether by this want or by its
timed `PBM_BUILDING_CAPTURE` is not separated.

## Reading a script

With the kinds read, the renderer names the control flow and prints formulas
as the expressions their `.fml` gives. `openparkan behaviour c1m2e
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

Read with the table: take the building this problem was raised for; pick the
capturer that gets there first; if there is none, raise `PBM_ROBOT_NEEDED` a
hair above this problem's weight and stop. Otherwise order it to capture and
attach it. If the problem's third parameter asks for an escort, gather units
by strength to that amount — and if the escort came up short, ask for battle
robots too — then patrol them round the capturer. Either way, record that the
building is to be destroyed or captured and mark the problem as being solved.
The **functions** still print as numbers, because the table index is what the
file holds; the words are the table above.

### Blocks — *read*, and *measured*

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

### Does any script depend on it? — *measured*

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

### The jumps — *read*, and *measured*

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

**A dead end, written down.** This page once read the goto's operand as a
weight, because its commonest value, 26, is `fPry` in `varset.var`, and argued
that a problem's `_Start` returning a priority is how a planner would rank its
work. The operand is a **node index**: 26 is node 26. The switch's `d9`,
`dCurrentSender` and `dBaseFactor` are handlers 19, 21 and 30 — `All_Defence`
wherever it happens to sit — and `f3`, `f4`, `f5` are `Easy`, `Normal` and
`Hard`. The label is not "where a handler stops planning" but where its gotos
land, which is where the bookkeeping sits. There *is* a priority,
and it is the problem's weight, above.

#### Five labels are dead code, and one is not — *measured*

Five of the 57 labels no goto aims at, and one label sits inside a block. This
page used to file the two together as six anomalies. They are **five plus
one**, and the one is not an anomaly.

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

## The `.fml` operators — *read*, and *measured*

The expression language behind a statement's trailer has **13 operators**, and
the shipped corpus uses **three**.

### The table, and the address this page had wrong

The doc used to put the operator table at `0x10037c90`. **Nothing in `ai.dll`
holds that address**, and the copy of the table that begins eight bytes later
is dead. Enumerating every base relocation — **3788** type-3 sites — and
reading the dword at each settles it, with `0x10012380`, the executor's own
jump table, as the positive control: that comes back exactly **once**, at the
executor's `jmp` through it. The only nine pointers anywhere into
`0x10037000..0x10038a68` land in the CRT's own data at the very front of it,
below `0x100371c0`; none reaches the copy at `0x10037c98`, and none reaches the
six type-tag names at `0x10037688` either (all *measured*).

The same sweep finds what the evaluator does use: `0x10047d70`, from
`0x10015cbc` — which is the **arity field of record 0**, indexed `op × 0x110`,
so the code itself dictates the stride and the field offset. The table's first
record therefore begins at **`0x10047c70`**, and the count **13** sits in the
dword at **`0x10047c68`**. It is **byte-identical** to the `0x10037c98` copy
over all 13 records, which is an independent check on the layout.

**The layout, corrected**: `name[0x100]`, then **arity** at `+0x100`, **symbol**
at `+0x104`, a **flag** at `+0x108` and a **priority** at `+0x10c`; stride
`0x110`. The old note had the fields right and landed one record off, because
it started eight bytes before the first name — on the count. The tokeniser
walks the symbol at `0x100153e8`, the flag at `0x10015435` and the priority at
`0x100154a4`.

### What the interpreter implements — *read*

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
(`0x10048a40`, `0x10048a48`, used at `0x10015973` and `0x100159a6`;
`varset.var` happens to declare them 1 and 0 as well, so nothing turns on it).
And it rewrites operator 1 into operator 7 — binary `-` into Sign change — when
a state word it carries is zero (`0x1001541e`–`0x10015429`), which is how the
unary minus is recognised.

~~**What is still not read** is the parser above the arms: the flagged four take
a branch of their own (`0x1001543b`) instead of going through the precedence
stack, which is what priority 100 says, and how that branch differs in detail
was not followed.~~ **The parser is read** ([below](#the-parser-a-shunting-yard-and-four-functions--read)):
the flagged four are functions of one bracketed argument.

### The parser: a shunting-yard, and four functions — *read*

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
unary operator and no flagged one ([below](#what-the-corpus-uses--measured)), no
number led by a point and none with an exponent, no byte from `0x80` up; and all 1379
parse under the game's rules and leave one value (the engine's load of the 58 scripts). The engine parsed by the table's priorities with a recursive descent,
took a flagged operator without its bracket and a unary minus after `*` as
`2 * (-3)`, and evaluated in doubles; it now parses as above into the same postfix,
evaluates it in 4-byte floats arm by arm, and refuses at load a formula the game's
parse refuses, or one whose postfix leaves its evaluator short or with more than one
value, whose value would be memory the game never wrote.

### What the corpus uses — *measured*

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
An engine can implement them from the arms above — [the
engine](../engine/crates/parkan-sim/src/script.rs) does — but play would not
show a wrong one.

## The top bit is `CLASS_BUILDING` — *measured*, and *read*

The 55 constants with the top bit set are **logical ids of buildings**.

- `varset.var` declares `CLASS_BUILDING` as `0x80000000`, and **all 14
  `BUILDING_*` types carry it** while none of the 11 robot, resource and class
  words does. Function 31 tests `type & mask`, so `CLASS_ROBOT` counts every
  robot type (*read*, `0x1000c42a`).
- A mission gives the bit to **568 of 568** placed objects that are not units —
  buildings, vegetation, rocks — and to **0 of 296** units, in their
  `LogicalID` ([04-missions.md](04-missions.md)).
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

## 65534 is a destroyed object's owner — *read*, and *measured*

Function 52 answers **an object's slot 17**, and slot 17 is its owner word:
`ai.dll` compares it with the clan brain's own clan number (`0x100052b9`) and,
elsewhere, with `0xfffe` (`0x1000698d`, *read*). `0xfffe` is what a destroyed
object's owner word is set to ([26-damage.md](26-damage.md)).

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
([26-damage.md](26-damage.md)), and then no object answers its id: function 52
gives `ERROR`. A building is never deleted, so its shell answers 65534 for good.
`c2m1p.scr` ticks *The Iron Monster*'s third objective, the enemy's heavy
warbot, on `ERROR` for logical id 22.

## Naming the functions from the binary

The first pass concluded the binary would not name them: the handlers carry no
strings and index structures with no names. Two things were in the way, and
neither was the binary.

- **The table was miscounted**, so there seemed to be no mapping to find. With
  73 slots the id is the slot, and the operand counts line up 55 of 57.
- **`coverage.py` fused the handlers.** They have no padding and no direct
  caller, so `0x10007fd0`..`0x1000f4d7` came out as two functions of 30 KB, and
  any site read inside one marked the lot read. It now believes a run of six
  or more code addresses stored by code, as it already believed one stored in
  data; that adds exactly the 72 handlers it lacked and two comparators in
  `Ngi32.dll`, and nothing else.

After that the handlers are short and their helpers shorter, and the SuperAI
names its own fields: the constructor links `dMaxBuilder` into `+0x870`, so the
handler that reads `+0x870` for `ROBOT_BUILDER` is checking a limit. What is
not followed is the engine side of the object calls — slot 17 is an owner,
property `0x201` is 1 or 2 on a unit functions 13, 14 and 48 count as a
capturer — which is why the table stops one call deep.

## What is not read here

- **What the helpers below the handlers compute.** ~~A unit's *strength*
  (`0x100065e0`), a distance (`0x10006130`)~~ are now read, and the second was
  not a distance at all: both are the strength formula at `0x1000fc70`, and
  `0x10006130` sums it over a radius ([What the functions
  do](#what-the-functions-do)). ~~What the two floats that formula multiplies
  are — `IControl` property `0x36` and interface `0x204`'s `+4` — and so what a
  strength is worth in the numbers the scripts compare it against~~ is now read
  and measured: **guns over hit points**, where 54 is the life an object could
  have and 38 the life it has, and the guns are the behaviour's own recomputed
  total ([What a strength
  is](#what-a-strength-is--read-and-measured)). ~~What is still not read is which
  two authored gun figures the total divides (`Behavior.dll:0x1001ccb0`'s
  `+0x0c` and `+0x28`).~~ **Read**, and *measured*: `+0x0c` is the damage of the
  round the gun's link made, taken once as the row is filled, and `+0x28` the
  magazine, so a gun counts its round's damage ÷ its magazine × its rounds
  left — a damage, not a rate — and the hero is worth 190, not 0.0589, because
  property 54 divides the nodes' life by what the armour keeps and adds the
  shield. Both are checked against the floats the game itself wrote, 70 of 70
  and 77 of 77. ~~The object at `+0x40c` behind functions 41, 43 and 65~~ is
  the design store, **read** in [What the store holds](#what-the-store-holds--read-and-measured):
  its records, the cache it writes and never reads, and the byte that keeps a
  clan to the designs its tree has researched. ~~The problem's action record
  (`+0x34`)~~ is now **read**: a list of 16-byte records the drain's step tests
  once a takt through one five-armed evaluator, the first to come true retiring
  the problem — and the same step ends a problem on its units too, which is
  what the count at `+0x20` is ([What ends a
  problem](#what-ends-a-problem--read-and-measured)). ~~The store's place list,
  behind functions 40 and 53, is not read.~~ **Read**: the system areal map's
  lodes, each claimed by a mine within 150 of it in x in its own areal, which
  function 18 keeps a site off and function 40's first pass picks the nearest
  unclaimed of ([The place list](#the-place-list--read)); ~~what function 40's
  second pass scores, over the places another clan's mine holds, is not followed~~ is now
  **read**: the strength held within 350 of each hostile clan's mine, the least winning, and the
  pass answers that mine's id, which `PBM_MINE_NEEDED_Start` turns into a capture of it
  ([The place list](#the-place-list--read)). ~~The areal-map list function 32 tests~~ is now read:
  a route's list of the units last reported inside it
  ([34-progression.md](34-progression.md)).
- ~~**The two numbers a problem is raised with** — `fn2`'s third and fourth
  arguments, kept at `+0x24` and `+0x2c` (`25` and `24` above) — and what the
  engine does with a problem once raised: which problem handler runs when, and
  who writes `dCurrentProblem` and `dCurrentSender`.~~ All read. The two are a
  **life counter and a drain**, in clan takts of 7–8 s; `_Continue` runs for a
  problem in `ST_SOLVING` and `_Start` for the heaviest that is not, weight by
  weight **until one will not start** — this line said *until none is left to
  start*, which was the pass's flag read backwards; `dCurrentProblem` is
  written by those two passes alone (`0x10001da4`, `0x10001ea0`) and
  `dCurrentSender` by the event dispatcher (`0x10005d7c`)
  ([The planner](#the-planner-when-a-_start-runs-and-when-a-_continue--read-and-measured)).
  When `Init`, `Mission` and `Problems<n>` run is read in
  [34-progression.md](34-progression.md).
- ~~**What `fn8(ST_SOLVED)` leaves behind, and what the repeated `_Start` pass
  excludes.**~~ Both **read**. The setter retires the problem for `ST_SOLVED`
  and for `ST_UNSOLVED` alike and writes the state into the freed record, so a
  solved problem has no code left for the raise's duplicate test to match, and
  that test never looked at the state; and the pass excludes nothing — it runs
  again only while every handler it ran started or solved its problem, and
  stops at the first that did not ([What ends a
  problem](#what-ends-a-problem--read-and-measured), [The
  planner](#the-planner-when-a-_start-runs-and-when-a-_continue--read-and-measured)).
  41 of the 72 `_Start` handlers can return without a word.
- **Why the recordings' `Enm1` builds what it builds on C03 M02** — *narrowed*.
  The read was gone over from the raise to the factory and stands: on this
  install's files, a free draw among four large tracked, two large wheeled and
  one medium tracked. The 13 builds the recordings name are 5 medium tracked, 4
  medium wheeled, 3 large wheeled and 1 large tracked, which is the same draw
  over a store **without the `AI_*` files** — three, two, one and one in
  seven. What remains is whether the recorded game's `UNITS\UNITS\AI\` holds
  them, which the install cannot say ([`Enm1`'s builds,
  against the read](#enm1s-builds-against-the-read--read-measured-and-not-explained)).
  *Looked at once* 2026-12-20: the one design screen on hand, *training mission 2*'s, names parts
  and the design's class, *LFW-X Warrior*, and no stored design, file or directory, and the game
  names a unit by its class and count alone, so no recording on hand can tell the store's files
  apart ([Nor do the recordings name a stored design](#enm1s-builds-against-the-read--read-measured-and-not-explained)).
  ~~And whether `Enm1` builds the small flyers the read gives it once it has lost a
  building.~~ It wants them and cannot make them: the capture takes its ore or its
  factory ([The capture want, run](#the-capture-want-run--read-run-and-seen)).
- ~~**What a building makes of the order its problem lets it go with**, order 9
  on a factory, and whether a build under way is dropped for it.~~ A building is
  never given it: `0x10003e80` passes over a negative id (`0x10003ea3`), and a
  build under way runs on, the next order waiting behind it ([Letting units
  go](#what-ends-a-problem--read-and-measured)).
- ~~**What lowers function 11's per-type counters.**~~ Nothing: seven `inc`s, seven
  reads and the constructor's zeros are all that address them. They count what was
  ever filed ([Function 11's two bars](#function-11s-two-bars--read-and-measured)).
- ~~**What functions 37 and 67 measure over**, neither taking a radius.~~ The clan's
  **own** strength within 250 ([Places and targets](#what-the-functions-do)), its
  units' alone ([What a place is held by](#what-a-place-is-held-by--read-measured-and-seen)).
- ~~**Channel 2 of the message callback** (function 57), and the `+0x41c` count
  function 69 stores.~~ Both are now read. Channel 2 runs `mission.cfg`'s
  `script`*a* as a debug-console command, and the 14 calls name only lines
  their own missions declare ([Channel 2 runs a
  line](#channel-2-runs-a-line-of-the-missions-script-block--read-and-measured)),
  and what the three commands they ship do is read too ([What the console's
  `create`, `bcreate` and `death`
  do](#what-the-consoles-create-bcreate-and-death-do--read-and-measured));
  `+0x41c` is the design store's spread, how far below the best the AI's next
  build may fall, and the 7 calls set it from `fDifficulty` ([Function
  69](#function-69-sets-how-sloppy-the-ais-design-pick-is--read-and-measured)).
  What `MESSAGE_INFO`'s value selects in `iron3d.dll` was already
  read: a `messages.cfg` id, played as [34-progression.md](34-progression.md)
  describes. ~~Still not read: what the design store **scores** — the six floats
  at the design record's `+0x110` upward that `SELECT_*` chooses between.~~ All
  six arms are now read ([What each `SELECT_*`
  scores](#what-each-select_-scores--read)), and the first reading of two of
  them here was wrong: `SELECT_BEST_COMBAT` is the strength formula, not hit
  points, and `SELECT_SMALLEST` — read a second time wrong, as the weakest by
  that figure — takes **the strongest design of a small chassis**
  (`0x10010b73`). And the candidates were never the whole store: the byte at
  `+0x104` keeps a clan to the designs whose every part its own tree has
  researched, 7 to 44 of the 59 warriors over the nine scripts that build by
  name ([What each clan may build](#what-each-clan-may-build--measured)). What
  is still unread is the one float `SELECT_BEST_RANGE` reads, `+0x11c`, which
  the store's own fill never writes, and which no shipped raise asks for.
- ~~**What writes `fDifficulty`.**~~ Read: the SuperAI's constructor, from a
  six-float table indexed by the game level ([`fDifficulty` is the game
  level](#fdifficulty-is-the-game-level-0-05-or-1--read)).
- ~~**Whether any script depends on a constant landing inside a false block.**~~
  Now answered: **no**, over all 121 (constant, enclosing `if`) pairs, with a
  control that returns 98 on the writes the block does guard ([Does any script
  depend on it?](#does-any-script-depend-on-it--measured)).
- ~~**Five labels no goto aims at**, and why one label sits inside a block.~~
  Now read: the five are one dead label repeated, and the sixth is an ordinary
  common exit ([Five labels are dead
  code](#five-labels-are-dead-code-and-one-is-not--measured)).
- ~~**`.fml` operators the corpus never uses** — beyond their names and
  arities.~~ All thirteen arms are now read ([The `.fml`
  operators](#the-fml-operators--read-and-measured)). ~~What is still not
  followed is the **parser** above them: the branch at `0x1001543b` that the
  four priority-100 operators take instead of the precedence stack.~~ **Read**:
  the four are functions that must be followed by `(`, pushed without popping;
  the rest is a shunting-yard in which the unary `-` and `!` pop like binary
  operators, so `2 * -3` hands the `*` one operand; the stack is of 4-byte floats
  ([The parser](#the-parser-a-shunting-yard-and-four-functions--read)).
- ~~**What a strength written into a `DWORD` looks like**: the result slot is
  four bytes and a `DWORD` destination takes them as they stand, so either the
  handler leaves a whole number or the script reads a float's bit pattern.~~
  **Read**: a whole number. Every handler that measures a strength puts it
  through `_ftol` before it leaves it, in the result slot (38, 44, 45) or
  through the `DWORD` setter in its "out" operand (25, 35–37, 40, 47, 64, 67,
  71); functions 3, 12 and 66, the control, leave a float's bits or use the
  float setter. All 39 calls of 44, 38 and 35 assign to a `DWORD` ([A strength
  reaches the script as a whole number](#what-the-functions-do)).
- **`.trf`**, the research tree — identified above, and read in
  [16-research.md](16-research.md).
