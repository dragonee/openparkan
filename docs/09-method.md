# Method: how this was done

What these pages say was worked out from the shipped game: from its data files,
from its program, read with a disassembler, and from recordings of it being
played. A few facts came first from [another project's notes](#reading-other-peoples-work).
What is taken is **facts**: how a file is laid out, what a number means, what
happens when. None of the game's code is copied, and none of its data is in this
repository.

The first half of this page is for someone deciding whether to trust the work:
where the line is drawn, how a claim is checked, and where the facts come from.
The second half, from [Tools](#tools) on, is for someone doing the same kind of
work: the searches that look sound and are not.

## What we take from a binary, and what we don't

**Taken:** facts about the file format — field offsets, record sizes, the order
of reads, the meaning of a flag, the constants a loop compares against. These
are facts about a data layout, not expression.

**Not taken:** code. Nothing is transcribed, translated or paraphrased from
disassembly into `openparkan/`. The readers are written from the documented
layout, in the project's own idiom, and every one of them is checked against
the shipped data rather than against the binary.

The `analysis/` directory holds the scaffolding used to do this — a small PE
loader and a capstone wrapper. It is not part of the library and nothing in
`openparkan/` imports it.

## Why this is a reasonable thing to do

Reverse engineering for interoperability is long-settled ground: EU Software
Directive 2009/24/EC Article 6, DMCA §1201(f) in the US, and *Sega v. Accolade*
(9th Cir. 1992). It requires a lawfully obtained copy — this repository
contains no game data and expects you to point it at your own installation.

The distinction that matters in practice is the one above: a file format is
not copyrightable, an implementation of it is. Keeping the readers clean of
copied code is what preserves the value of the work, not avoiding the
disassembler.

## How a claim is checked

**Each claim says how it is known.** The tags are these, and
[WRITING.md](WRITING.md#evidence) has the rules for them:

| tag | how it is known |
|---|---|
| *measured* | counted over the shipped files; `openparkan verify` re-derives most of these on your own copy |
| *read* | from the disassembly, at the address given |
| *seen* | in a recording of the game |
| *derived* | follows from those |
| *guess* | fits, and is not established |

**A "nothing does this" carries a control.** Finding nothing proves nothing if the
search could not have found it. So the same search is also asked for something
that is known to be there, and has to find it.

**What turned out wrong is kept**, with its date, in [history.md](history.md) and
in each folder's own `history.md`. The pages themselves say what is true now.

To check a claim yourself, start with [the toolkit](toolkit.md).

## The files first, then the disassembler

Most of this was derived by observing the data files: parse a format, predict
something it implies, and check the prediction against the whole install. That
is enough for the container, the textures, the terrain, the missions and the
geometry of objects.

It is not enough for `Land.map`, the map the AI finds its way by. The size of a
record there depends on a field, and the number of elements is not in the payload
at all. Three rounds of inference established only what the file is *not*: not a
raster, not a fixed-stride record array, not run-length encoded. Its loader in
`ArealMap.dll` gave the format in [08-arealmap.md](08-arealmap.md) in about an
hour.

### It cuts both ways

The files and the program check each other:

- **The program explains a field the files cannot.** An NRes directory entry has a
  field at +4 that is zero on most members, and so looks unused. It is an
  **element count**: `ArealMap.dll` reads its areal count from it.
- **The files then confirm the reading.** For every terrain stream on every map,
  that count equals the vertex or face count derived from the stream data alone:
  5692 and 4601 on SC_3.
- **The program confirms what the files showed.** The loader looks up chunk type 12
  and strides the directory by 64 bytes, matching the container model built from
  data.

## What the binaries volunteer

The DLLs were shipped with names and diagnostics intact, which does much of the
work:

- **Exports are named**: `CreateArealMap`, `CreateSystemArealMap`,
  `CreateHallWay`, `GetSystemArealMap`.
- **Debug dumps name the fields**: `Areals number`, `CellStartIndex`,
  `CellItemNum`, `Overal vertices number`, `Minimum number verices` (sic).
- **Panics name the invariants**: *"ArealMap Cells are empty"*, *"Incorrect
  ArealMap"*, *"->CellArray is broken"*, *"->Hole in ArealGeometry"*,
  *"has center that outside contour"*.
- **One source path survived**:
  `C:\ESTARIOL\IronStrategy\ArealMap\SystemArealMap.cpp`.

Two examples of how far such a thread runs:

- The message `MHallWay panic: cannot load path graph` leads to
  `MHallWay::LoadFromResource`, whose loader reads chunk type 17 of a nested
  resource. That is an object-mesh stream which is non-empty on buildings and
  nowhere else.
- The texture of each face was not to be found by inference from the data in three
  rounds, because there is no per-face material field to find. The NRes element
  count gives stream 13 a stride of 20 bytes, not the 12 a hex dump suggests, and
  at 20 bytes the stream is plainly a list of draw batches.

## Reading other people's work

Disassembly is not the only source of facts. `Land.map`'s cell array and the
mesh batch list came out of the binaries. The mesh **slot** layout came out of
[fparkan](https://github.com/valentineus/fparkan)'s format reference. This project
had failed to find it, even by an exhaustive search over `header + count * unit +
tail` layouts, which never tried a fixed 140-byte header.

The same discipline applies as with a binary. Every borrowed fact was checked
against the shipped data before being relied on: `140 + 68 * count` accounts
for stream 2 exactly on all 434 meshes, and every node slot index addresses a
real slot.

That check is not a formality. It is what turns someone else's claim into
something this project knows.

### The second consultation went the other way

fparkan's notes were read again for two bits this project could not name: the
terrain surface word's `0x10` and the draw order's `0x80`. **Neither is named
there either.** That is worth writing down: it saves the next person the same trip.

What the notes did give is a frame for the first of them:

- The surface word is a **16-bit compaction of a 32-bit engine mask** with a
  documented bit mapping, so the unnamed `0x10` is the engine's `0x00001000`.
- The engine packs a **six-bit surface class** from six more of those bits, which is
  what face field 13 is. That reading was checked before it was used: every one of
  the 275882 faces holds a field-13 value below 64.
- It also explains why field 13 is no patch id: a bitfield's groups have no reason
  to be spatial or to track a material.

And in two places the reading here goes further. fparkan leaves the face
record's last eight bytes uninterpreted, six of which are the face's own
normal, and it describes stream 11 only as "cell accelerator data", where it
is the draw order with a batch-start bit. Both are checked on all 275882
faces.

The exchange is not one-directional, and recording which way it ran each time
is part of the same honesty as recording where a fact came from.

## Tools

`analysis/pe.py` wraps `pefile` and `capstone`: section and export listing,
string extraction, raw cross-reference search over `.text` (linear sweep
desynchronises on this binary, so references are found by scanning for the
little-endian address), a prologue-walker, and an annotating disassembler.

```
uv sync --group analysis
uv run python -c "
import sys; sys.path.insert(0, 'analysis')
from pe import Binary, string_annotator
from openparkan import gamedir
b = Binary(str(gamedir.find() / 'ArealMap.dll'))
print('\n'.join(b.disasm(0x1001e0d0, 40, annotate=string_annotator(b))))
"
```

[analysis/README.md](../analysis/README.md) has the rest of them.

## Searches that do not discriminate, so nobody repeats them

A search does not discriminate when its answer looks the same whether or not the
thing is there. Several of these cost a round of research or more before anyone
noticed. They come in two kinds:
those that return hundreds of hits and separate nothing, and, worse, those that
return nothing and are believed.

| the search | what it misses | instead |
|---|---|---|
| [a filter by its constant pair](#looking-for-a-filter-by-its-constant-pair) | everything: hundreds of unrelated hits | list who reads the field, then who calls them |
| [a constructor's callers](#listing-a-small-constructors-callers-as-the-things-it-builds) | the filters made without it | go from the write, as for a filter |
| [a field's writer, by its offset](#looking-for-a-fields-writer-in-the-wrong-coordinates) | a store made through another base | find the constructor first |
| [a flag by its constant](#looking-for-a-flag-by-its-immediate) | a bit tested by a shift | search for shifts by the bit's index too |
| [a class by its comparisons and returns](#looking-for-a-value-that-is-stored-not-compared-or-returned) | a value kept in a field | look at what the getter returns |
| [a setter's callers, by the stored pointer](#following-a-pointer-that-comes-from-queryinterface) | a pointer asked for and used at once | search from the request |
| [a slot's callers, one way](#asking-who-calls-a-slot-by-its-constant-or-by-the-one-way-a-pointer-is-kept) | a value or a receiver kept some other way | go by the slot's arity, and test the tool on known callers |
| [a static's bytes in the file](#reading-a-statics-bytes-out-of-the-file) | what an initialiser writes | look for the store |
| [a small number in a listing's text](#matching-a-listings-text-for-a-small-number) | the same number printed in decimal | spell it as the disassembler does |
| [a stack slot by its printed offset](#reading-a-stack-slot-by-its-printed-offset-with-arguments-already-pushed) | pushes made in between | name each slot once |

### Looking for a filter by its constant pair

A face query's filter is six words, of which two are a required and an excluded
triangle mask four bytes apart. Scanning every module for a pair of dword immediate
stores four bytes apart with a candidate mask returns several hundred hits,
dominated by unrelated `0x10`s in `ArealMap.dll` and `Behavior.dll`, and separates
nothing.

**What works** is going the other way: enumerate the readers of the field, and then
the callers of each. The enumeration that closed it goes from the write instead, and
only on the stack: follow `esp` through every function, so that `[esp + k]` names one
slot wherever it is stored to, and print the eight words of every block handed to a
call at a face-query slot (`analysis/filters.py`). It lists 31 filters, and passes over
three in `Terrain.dll`, because that unoptimised module's constructors do not look
like constructors
([07-objects](07-objects/evidence/meshes.md#the-filters-the-first-enumeration-could-not-see)).

The same shape **off** the stack separates nothing again. Whole dwords stored at
k + `0x10` to k + `0x1c` off one register or a static, with a constant carrying 2 or
16 in the last two, is 126 of 6819 runs, 94 of them in `ArealMap.dll` and
`Behavior.dll`, whose containers keep a `0x10` beside three zeros.

### Listing a small constructor's callers as the things it builds

The six-word constructor a filter is made with is a shape, not a type. Every module
carries its own copy, and the round fills its filter without one. The four-word one's
third caller in `Control.dll` builds a quaternion (`0x10015a6b`). Its callers are
neither all the filters nor only filters.

### Looking for a field's writer in the wrong coordinates

A C++ object with several interfaces is addressed through whichever sub-object a
method was entered on, and a constructor writes the whole thing through the
most-derived pointer. So one field has a different offset in each.

*The example.* A field the landscape's face query reads as `this+0x34`, pointing at
`this+0x7b0c`, is set once as `this_outer+0x7c48` into `this_outer+0x170`
(`Terrain.dll:0x10018dd0`), because that interface sits `0x13c` into the object. A
sweep for the immediate `0x7b0c` finds three sites and none of them the assignment,
which reads as "nothing writes it"
([30-turrets](30-turrets/evidence.md#what-the-outer-cameras-line-meets)).

**What works**: find the constructor first — the routine that installs the vtables —
and shift every offset by where the interface it installs sits.

Two more forms of the same trap have no interface in them:

- **An array of records in an object.** A clan record's sign is the mission's
  `+0x738 + 0x68 i`, and a sweep for `0x738` finds five of its eight stores. The other
  three reach the record by its own address, `+0x724 + 0x68 i`, and store at
  `[reg + 0x14]`; and the constructor's zero is in the record's own routine, with no
  mission offset at all
  ([07-objects](07-objects/evidence/camouflage.md#in-a-network-game-and-after-a-load)).
- **A record's own method, a call deeper.** A sweep of stores within twelve
  instructions of a list's `operator[]` says that nothing clears a SuperAI list entry's
  id. The store is in a method entered with the entry as `this`, from a walk that
  reaches the list off another object's offset (`ai.dll:0x10003ffc`,
  [34-progression](34-progression/evidence/objectives.md#what-takes-an-object-off-the-clans-own-takt)).

### Looking for a flag by its immediate

A plain immediate scan finds a mask only where the compiler kept it as one.
`Ngi32.dll`'s texture loader isolates bit 21 of its load flags with a shift and an
`and 1`, so the constant `0x200000` is nowhere in the module, while every neighbouring
load flag is ([02-texm.md](02-texm.md#who-loads-a-texture-opaque)).

**What works**: a sweep for shifts by the bit's index, across all the modules at once.
It is short enough to read: by `0x15` it returns seven sites, six of them one statically
linked CRT routine.

### Looking for a value that is stored, not compared or returned

World class 2 can be hunted by every `GetClass` reader that compares against a constant,
and by every stub whose body is `return N`. Neither can see a class a getter reads out of
a field. An agent's slot 11 answers its `+0x6d8` (`AniMesh.dll:0x10002fd0`), which the
loader stores from the `objects.rlb` tag, `WPNS` 2 (`0x100031b2`)
([30-turrets](30-turrets/evidence.md#what-the-outer-cameras-line-meets)).

**What works**: when both sweeps come back empty, look at what the getter returns before
concluding that nothing answers the value.

### Following a pointer that comes from `QueryInterface`

A setter that seemed to have no caller has three. Each takes the interface from a
`QueryInterface` on a record's object and calls the slot at once, so no stored global
leads to it.

**What works**: `analysis/slotcalls.py` searches from the request instead — every
`call [reg + slot]` on a pointer that may be the interface asked for — and its control
is a slot whose callers are known
([07-objects](07-objects/evidence/camouflage.md#who-picks-an-object-meshs-material-track)).

### Asking who calls a slot by its constant, or by the one way a pointer is kept

`ICamera2`'s slot 23 has 38 candidate calls, and two searches that each say "no caller":

- the search for a constant in `edx` cannot see a value read out of a field;
- `analysis/slotcalls.py` cannot see the receiver. It is kept from a `QueryInterface`
  whose answer's address is made with an `add` rather than a `lea`
  (`Terrain.dll:0x10083acd`, the module is not optimised), and is read back at `+0x198`
  of the interface the method was entered on, not the `+0x19c` the constructor wrote.

**What works** is the slot's own **arity**. It takes its value in a register and ends in
a bare `ret`, and 36 of the 38 push an argument first (`analysis/slotcalls.py --bare
23`); that separates the one call from the 37. The control is the slot beside it, whose
eight callers the same sweep returns and nothing else
([10-sky](10-sky/evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).

The same tool misses a call whose receiver is loaded from a field of another object:
`analysis/slotcalls.py 0xe 3`, asked for the light manager's colour setter, lists nine calls
and not the two known to set a unit's own lights' colours (`AniMesh.dll:0x10005a7a`,
`0x1000b5c9`), whose receiver comes from the mesh's `+0x28`. A "nothing else calls it" from
it wants those two in its answer first ([10-sky](10-sky/README.md#what-isnt-known)).

### Reading a static's bytes out of the file

A static whose bytes are zero in the file is not thereby zero: a static initialiser may
write it before anything reads it. Three request records that are all zero in the file are
`{0xfff, 0, 1, 2}` once their initialisers have run, and the landscape's UV unit, 0 in the
file, is 1 ÷ 1024 (`Terrain.dll:0x10035070`).

**What works**: look for the store before trusting the bytes
([24-motion](24-motion/evidence/ground.md#finding-the-ground)).

This trap and the wrong coordinates can meet in one field. The triple a room's mesh test
reads at `+0x150` looks like a direction with no writer. It is the mesh's scale, written by
`SetScale` as `+0x154` of the interface it is entered on (`AniMesh.dll:0x100147ca`), and
the zeros it is compared with at `0x10026b40` are (1, 1, 1) once their initialiser has run
(`0x100121f0`). So it is a test for *unscaled*, not for *no direction*
([10-sky](10-sky/evidence/weather.md#the-weather)).

### Matching a listing's text for a small number

A tool that searches the disassembler's own text has to spell a constant as the
disassembler does, and capstone prints an immediate below ten in decimal: `mov edx, 8`,
never `mov edx, 0x8`. Asked for an interface's id in hex, `analysis/slotcalls.py` answers
for interface 8, the camera's, that none of the install's 375 calls through `+0x34` can be
on one, where eight are.

**What works** is the control a hand search has: before a tool's "no caller" is believed, a
slot whose callers are known, on an interface whose id is of the same size
([10-sky](10-sky/evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).

### Reading a stack slot by its printed offset with arguments already pushed

`[esp + N]` names another slot after every push. The AI's distance score, read by the
print, seems to fall with the height between a gun and its target: the module stores that
height at `[esp + 0x78]`, and 43 instructions on writes something else to `[esp + 0x80]`
with two arguments pushed, which is the same slot (`Behavior.dll:0x10024381`,
`0x10024422`). A recording 4.7 s off the read showed it.

**What works**: running the few instructions in an emulator on made-up inputs settles such
a reading in a minute ([29-weapons](29-weapons/evidence/ai-fire.md#how-the-ai-fires)). Every
function the docs cite has been swept for others: the next section.

## One stack slot under two names

Status: *read* and *measured* 2026-12-28.

A listing prints `[esp + N]` as the instruction encodes it. Which slot that is depends on
how much has been pushed by then, so one slot has several printed names, and one printed
name means several slots. It goes wrong in two shapes:

- **A load paired with a store by the print.** The reader gets a wrong value that looks
  like any other.
- **A call's out block.** Its address is taken with arguments already pushed, and after the
  call a local with the same print is a different one.

### How to read past it

Give every slot one name: the offset it would print with nothing pushed inside the
function. A listing that prints that name beside each access, with the bytes pushed at the
time, shows both shapes at once. By hand:

1. at a load, find the last store to the *slot*, not to the print;
2. at a call, work out where its out block lies before reading anything after it;
3. where a value decides something, run the stretch in an emulator on made-up inputs.

### The sweep over everything the docs cite

It follows `esp` through every function of the 16 modules, and then asks each load
off `esp` twice where its value was stored: once by the slot, once by the offset as printed,
as a reader does who forgets the pushes. Where the two answers differ, the load is one that
can be misread.

| | |
|---|---:|
| functions | 17,426 |
| followed: nothing left on the stack at any `ret`, and every way into a block agreeing | 17,231 |
| loads off `esp` in them | 142,442 |
| made with something pushed, so printed under another slot's name | 18,984 |
| whose two answers differ | 30,963 |
| functions the docs, the ledger or the engine cite | 3,433 |
| of those, not followed | 8 |

30,963 is far too many to read, and says nothing about the docs. What discriminates is the
citations: a load whose value, by either answer, is stored, read or used **at an instruction
something here cites**. Those are **1,613 loads in 357 functions**, with 330 left out where
the answers differ only in the constant a slot was first set to, and 836 claims in the docs
rest on them. The control is the pair above: the load at `Behavior.dll:0x10024dbe` comes out
with `0x10024422` for its slot and `0x10024381` for its print.

### What the sweep found

**At the citations, nothing wrong.** All 836 claims were read against the slots, and none is
wrong.

**One error lay outside them**, where a page says what a stretch does and the loads it rests on
have no address on the page: what the AI's attack measures against 200 m is the way to its
target, and not to the point it has drawn
([31-packages](31-packages/evidence/tasks.md#the-attack-tick-by-tick)). It is the out-block shape
(`Behavior.dll:0x10027836`, `0x10027841`), and 200 made-up inputs in an emulator settled it. A
list of that shape alone — a load whose print is the address a call was handed under pushes, and
whose slot is another — is 519 calls in 264 cited functions. In 68 of them two or more of the
loads after the call are so. Those were read too: the list finds that error again, and no other.

**The functions with no citation at such a load** were read as well (later the same day). 714 more
cited functions hold loads that can be misread so with no citation at one. 52 had been read whole;
the other 662 were read against what the pages, the ledger and the engine's comments say of each:
331 in `iron3d.dll` and 331 in the thirteen others.

| | functions |
|---|---:|
| rest no claim on such a load, by a rule and not by eye: the text only names the function or what it calls, or an immediate, or a register's value; or the loads only restore `fs:[0]`, or free or copy a string | 283 |
| right | 375 |
| wrong by the slot | 1 |
| wrong otherwise | 3 |

The one wrong by the slot is `Behavior.dll:0x1000a5ec`: a building's property `0x202` is the radius
of its construction sphere and not the height of the sphere's centre ([32-builder](32-builder/)).

### Two lessons from the one that was wrong

**The test had a hole, and the wrong one lay in it.** It asks whether a load is used *at* an
instruction something cites, and `0x202` is cited at the head of its case (`0x1000a587`), `0x65`
bytes before its load. So each cited address was paired with the misreadable loads after it, up to
the next cited one, in the functions the first test had passed as well: 509 such pairs in 210
functions. None is a slot named by its print. Three claims are wrong all the same, a constant, an
order and a direction, which setting a page beside its own code finds whatever one was looking for.

**A listing read alone passes.** The reader who had `0x202` first wrote "a radius" from the listing,
called it right, and never set it against the page, which said a height. Write down what the *page*
says, then what the slot is, and only then compare them.

The controls: the planted pair comes out right by the way each of the two readers read; and ten claims
of each reader's, drawn at random from those passed as right, were gone over again by another road,
seventeen of the twenty in an emulator on made-up inputs and three at a caller or a reader. All twenty
held.

### What following `esp` gets wrong

**"Followed" is no proof of the middle.** A call through a pointer pops a number the listing does not
give. The sweep takes it from what was pushed since the last call, then moves it until every way into a
block and every `ret` agree. With the pops of every *direct* call hidden and worked out the same way,
1.6% of the stack operands came out on a wrong slot in functions that still ended at 0 (1,610 of
102,884, in 289 functions). `analysis/filters.py check` tests the end alone, so it says no more than
that. What shows the wrong ones:

- **One method pops one count.** Of the 84 methods `iron3d.dll` calls more than once through an object
  it can name, 7 came out with two counts, at 20 sites, and 19 of 805 such calls in the other modules'
  cited functions were wrong (2.4%). In `iron3d.dll` it was mostly the display's getters, which had taken
  the pushes of the call after them. Learned from the other sites, and read from the callee's own `ret N`
  where its table is known, none is left with two.
- **A `ret` that is not the function's.** A C++ catch block ends `mov eax, <where to go on>; ret`, and that
  `ret` hands the runtime an address. 23 callees have one before a `ret` of their own that pops more, and
  `analysis/filters.py` follows them: it has depth zero at every `ret` on 16,064 functions of 17,079.
- **An access no compiler makes**, to the return address or to an argument past the function's own
  `ret N`, finds the same places.
- **A constant can hold padding.** The `CC CC CC` inside `mov eax, 0xcccccccd` reads as the padding
  between two functions. It cut `MBehaviour`'s state setter in two at `Behavior.dll:0x10009cac`, and one
  function of `services.dll`.

### What the sweep does not say

- About 5,700 calls through a pointer keep the sweep's own count, no other site or table saying
  otherwise.
- **The 8 not followed** were gone through by hand: four are the C runtime's with no claim on them,
  `iron3d.dll:0x100b713a` is its too, and `Behavior.dll:0x100430d0`, `Control.dll:0x100141c0` and
  `iron3d.dll:0x100359b0` are as the pages have them. 757 of the cited functions keep a frame in `ebp`,
  and a local off `ebp` has one name.
- 520 loads of a string or a vector and 32 of a map's look-up in `iron3d.dll`, and 59 pairs only a test or
  a tool cites, were left out by rule.
- **It sees slots, not meaning.** The right slot under a wrong idea of what the call wrote there
  passes.
