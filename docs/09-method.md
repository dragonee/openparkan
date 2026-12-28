# Method, and what changed when we started disassembling

Most of this project was derived by observing the shipped data files: parse a
format, predict something it implies, and check the prediction against the
whole install. That worked for the container, textures, terrain, missions and
object geometry.

It stopped working for `Land.map`. Three rounds of inference established what
the file was *not* — not a raster, not a fixed-stride record array, not
run-length encoded — and produced a partial reading of the first 5% that could
not be walked reliably. The blocker was structural: the record size depends on
a field, and the element count is not in the payload at all.

So from that point on, `ArealMap.dll` was disassembled. The format in
[08-arealmap.md](08-arealmap.md) came out of the loader in about an hour, after
three rounds of guessing had failed.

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

## It cuts both ways

Disassembly also **corrected** things inference had got wrong, and confirmed
things it had got right:

- The NRes directory field at +4, documented as "zero in every shipped file",
  is an **element count**. It is zero on most members, which is how the error
  survived. `ArealMap.dll` reads its areal count from it.
- That field then independently confirmed the terrain parse: for every terrain
  stream on every map, the engine's element count equals the vertex or face
  count derived from the stream data alone — 5692 and 4601 on SC_3.
- The loader looks up chunk type 12 and strides the directory by 64 bytes,
  matching the container model built from data.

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

That thread ran further than expected. `MHallWay panic: cannot load path
graph` led to `MHallWay::LoadFromResource`, whose loader reads chunk type 17
of a nested resource — which turned out to be an object-mesh stream that is
non-empty on buildings and nowhere else.

And the per-face texture assignment, which three rounds of data inference had
failed to find, fell out of a detail the binary supplied rather than the
disassembly proper: the NRes element-count field. It gave stream 13 a stride of
20 bytes rather than the 12 a hex dump suggested, and at 20 bytes the stream is
plainly a list of draw batches. There was never a per-face material field to
find.

### Searches that do not discriminate, so nobody repeats them

- **Looking for a filter by its constant pair.** A face query's filter is six
  words, of which two are a required and an excluded triangle mask four bytes
  apart. Scanning every module for a pair of dword immediate stores four bytes
  apart with a candidate mask returns several hundred hits, dominated by
  unrelated `0x10`s in `ArealMap.dll` and `Behavior.dll`, and separates nothing.
  What did work was going the other way: enumerate the readers of the field, and
  then the callers of each.
  The enumeration that closed it went from the write instead, and only on the
  stack: follow `esp` through every function, so that `[esp + k]` names one
  slot wherever it is stored to, and print the eight words of every block
  handed to a call at a face-query slot (`analysis/filters.py`; 31 filters, and three
  in `Terrain.dll` that it passed over because that unoptimised module's constructors
  do not look like constructors,
  [07-objects.md](07-objects.md#the-filters-the-first-enumeration-could-not-see--read)). The
  same shape **off** the stack separates nothing again: whole dwords stored at
  k + `0x10` to k + `0x1c` off one register or a static, with a constant
  carrying 2 or 16 in the last two, is 126 of 6819 runs, 94 of them in
  `ArealMap.dll` and `Behavior.dll`, whose containers keep a `0x10` beside
  three zeros.
- **Listing a small constructor's callers as the things it builds.** The
  six-word constructor a filter is made with is a shape, not a type: every
  module carries its own copy, the round fills its filter without one, and the
  four-word one's third caller in `Control.dll` builds a quaternion
  (`0x10015a6b`). Its callers are neither all the filters nor only filters.
- **Looking for a field's writer in the wrong coordinates.** A C++ object with
  several interfaces is addressed through whichever sub-object a method was entered
  on, and a constructor writes the whole thing through the most-derived pointer. A
  field the landscape's face query reads as `this+0x34`, pointing at `this+0x7b0c`,
  is set once as `this_outer+0x7c48` into `this_outer+0x170`
  (`Terrain.dll:0x10018dd0`), because that interface sits `0x13c` into the object.
  A sweep for the immediate `0x7b0c` finds three sites and none of them the
  assignment, and a round was spent publishing "nothing writes it" as a fact
  ([30-turrets.md](30-turrets.md#what-the-outer-cameras-line-meets--read)). The fix
  is to find the constructor first — the routine that installs the vtables — and to
  shift every offset by where the interface it installs sits.
  An array of records in an object is the same trap without an interface: a clan
  record's sign is the mission's `+0x738 + 0x68 i`, and a sweep for `0x738` finds
  five of its eight stores. The other three reach the record by its own address,
  `+0x724 + 0x68 i`, and store at `[reg + 0x14]`; and the constructor's zero is in
  the record's own routine, with no mission offset at all
  ([07-objects.md](07-objects.md#in-a-network-game-and-after-a-load--read-and-seen)).
  A record's own method is the same trap a call deeper: "nothing clears a SuperAI
  list entry's id" stood for a round on a sweep of stores within twelve
  instructions of the list's `operator[]`, and the store is in a method entered
  with the entry as `this`, from a walk that reaches the list off another
  object's offset (`ai.dll:0x10003ffc`,
  [34-progression.md](34-progression.md#what-takes-an-object-off-the-clans-own-takt--read)).
- **Looking for a flag by its immediate.** A plain immediate scan finds a mask
  only where the compiler kept it as one. `Ngi32.dll`'s texture loader isolates
  bit 21 of its load flags with a shift and an `and 1`, so the constant
  `0x200000` is nowhere in the module, while every neighbouring load flag is
  ([02-texm.md](02-texm.md#who-loads-a-texture-opaque--read-and-measured)). A
  sweep for shifts by the bit's index, across all the modules at once, is short
  enough to read: by `0x15` it returns seven sites, six of them one statically
  linked CRT routine.
- **Looking for a value that is stored, not compared or returned.** World class 2
  was hunted for two rounds by every `GetClass` reader that compares against a
  constant, and every stub whose body is `return N`: neither can see a class a
  getter reads out of a field. An agent's slot 11 answers its `+0x6d8`
  (`AniMesh.dll:0x10002fd0`), which the loader stores from the `objects.rlb` tag,
  `WPNS` 2 (`0x100031b2`)
  ([30-turrets.md](30-turrets.md#what-the-outer-cameras-line-meets--read)). When
  both sweeps come back empty, look at what the getter returns before concluding
  that nothing answers the value.

- **Following a pointer that comes from `QueryInterface`.** A setter with "no caller"
  had three: each takes the interface from a `QueryInterface` on a record's object and
  calls the slot at once, so no stored global leads to it. `analysis/slotcalls.py`
  searches from the request instead — every `call [reg + slot]` on a pointer that may
  be the interface asked for — and its control is a slot whose callers are known
  ([07-objects.md](07-objects.md#who-picks-an-object-meshs-material-track--read)).
- **Asking who calls a slot by its constant, or by the one way a pointer is kept.**
  `ICamera2`'s slot 23 had 38 candidate calls and "no caller" for two rounds. The
  search for a constant in `edx` could not see a value read out of a field; and
  `analysis/slotcalls.py` could not see the receiver, which is kept from a
  `QueryInterface` whose answer's address is made with an `add` rather than a `lea`
  (`Terrain.dll:0x10083acd`, the module is not optimised) and is read back at
  `+0x198` of the interface the method was entered on, not the `+0x19c` the
  constructor wrote. What separated the one call from the 37 was the slot's own
  **arity**: it takes its value in a register and ends in a bare `ret`, and 36 of
  the 38 push an argument first (`analysis/slotcalls.py --bare 23`). The control is
  the slot beside it, whose eight callers the same sweep returns and nothing else
  ([10-sky.md](10-sky.md#the-skys-first-draw-is-a-screen-wide-quad--read)).
  The same tool misses a call whose receiver is loaded from a field of another object:
  `analysis/slotcalls.py 0xe 3`, asked for the light manager's colour setter, lists nine calls
  and not the two known to set a unit's own lights' colours (`AniMesh.dll:0x10005a7a`,
  `0x1000b5c9`), whose receiver comes from the mesh's `+0x28`. A "nothing else calls it" from it
  wants those two in its answer first ([10-sky.md](10-sky.md#not-resolved)).
- **Reading a static's bytes out of the file.** A static whose bytes are zero in the
  file is not thereby zero: a static initialiser may write it before anything reads
  it. Three request records read as "all zero" are `{0xfff, 0, 1, 2}` once their
  initialisers have run, and the landscape's UV unit, 0 in the file, is 1 ÷ 1024
  (`Terrain.dll:0x10035070`). Look for the store before trusting the bytes
  ([24-motion.md](24-motion.md#finding-the-ground--read)).
  This trap and the wrong coordinates met in one field: the triple a room's
  mesh test reads at `+0x150` was queued for a round as *a direction whose
  writer is not read*. It is the mesh's scale, written by `SetScale` as `+0x154`
  of the interface it is entered on (`AniMesh.dll:0x100147ca`), and the zeros it
  is compared with at `0x10026b40` are (1, 1, 1) once their initialiser has run
  (`0x100121f0`) — a test for *unscaled*, not for *no direction*
  ([10-sky.md](10-sky.md#the-weather--read-and-seen)).
- **Matching a listing's text for a small number.** A tool that searches the
  disassembler's own text has to spell a constant as the disassembler does, and
  capstone prints an immediate below ten in decimal: `mov edx, 8`, never
  `mov edx, 0x8`. `analysis/slotcalls.py` asked for an interface's id in hex, so
  for interface 8, the camera's, it answered that none of the install's 375 calls
  through `+0x34` could be on one, where eight are. A tool's "no caller" wants
  the same control a hand search does: a slot whose callers are known, on an
  interface whose id is of the same size
  ([10-sky.md](10-sky.md#the-skys-first-draw-is-a-screen-wide-quad--read)).

- **Reading a stack slot by its printed offset with arguments already pushed.** `[esp + N]` names
  another slot after every push. The AI's distance score was read as falling with the
  height between a gun and its target: the module stores that height at `[esp + 0x78]`, and 43
  instructions on writes something else to `[esp + 0x80]` with two arguments pushed, which is the same
  slot (`Behavior.dll:0x10024381`, `0x10024422`). A recording 4.7 s off the read showed it. Running the
  few instructions in an emulator on made-up inputs settles such a reading in a minute
  ([29-weapons.md](29-weapons.md#how-the-ai-fires--read)).
  Every function the docs cite has been swept for others: the next section.

### One stack slot under two names

*Read* and *measured* 2026-12-28. A listing prints `[esp + N]` as the instruction encodes it. Which
slot that is depends on how much has been pushed by then, so one slot has several printed names and
one printed name means several slots. A reader who pairs a load with a store by the print gets a
wrong value that looks like any other. The other shape of it is a **call's out block**: its address
is taken with arguments already pushed, and after the call a local with the same print is a
different one.

**How to read past it.** Give every slot one name: the offset it would print with nothing pushed
inside the function. A listing that prints that name beside each access, with the bytes pushed at
the time, shows both shapes at once. By hand: at a load, find the last store to the *slot*, not to
the print; at a call, work out where its out block lies before reading anything after it; and where
a value decides something, run the stretch in an emulator on made-up inputs.

**The sweep.** It follows `esp` through every function of the 16 modules, and then asks each load
off `esp` twice where its value was stored: once by the slot, once by the offset as printed, as a
reader does who forgets the pushes. Where the two answers differ, the load is one that can be
misread.

| | |
|---|---:|
| functions | 17,426 |
| followed: nothing left on the stack at any `ret`, and every way into a block agreeing | 17,231 |
| loads off `esp` in them | 142,442 |
| made with something pushed, so printed under another slot's name | 18,984 |
| whose two answers differ | 30,963 |
| functions the docs, the ledger or the engine cite | 3,433 |
| of those, not followed | 8 |

The first sweep followed 16,973 and left 27 of the cited; what let it do better is
[below](#what-following-esp-gets-wrong). 30,963 is far too many to read, and says nothing about the docs. What discriminates is the
citations: a load whose value, by either answer, is stored, read or used **at an instruction
something here cites**. Those are **1,613 loads in 357 functions**, with 330 left out where the answers
differ only in the constant a slot was first set to, and 836 claims in the docs rest on them. The
control is the pair above: the load at `Behavior.dll:0x10024dbe` comes out with `0x10024422` for its
slot and `0x10024381` for its print.

**What it found.** All 836 were read against the slots, and **none is wrong**. The one error was
outside them, where a page says what a stretch does and the loads it rests on have no address on the
page: what the AI's attack measures against 200 m is the way to its target, where
[31-packages.md](31-packages.md#the-attack-tick-by-tick--read) had the way to the point it had drawn.
It is the out-block shape (`Behavior.dll:0x10027836`, `0x10027841`), and 200 made-up inputs in an
emulator settled it. A list of that shape alone — a load whose print is the address a call was handed
under pushes, and whose slot is another — is 519 calls in 264 cited functions. In 68 of them two or
more of the loads after the call are so. Those were read too: the list finds that error again, and
no other.

**The functions with no citation at such a load, read** (later the same day). 714 more cited functions
hold loads that can be misread so with no citation at one. 52 had been read whole; the other 662 were
read now, each against what the pages, the ledger and the engine's comments say of it: 331 in
`iron3d.dll` and 331 in the thirteen others. 283 rest no claim on such a load, by a rule and not by
eye: the text only names the function or what it calls, or an immediate, or a register's value; or the
loads only restore `fs:[0]`, or free or copy a string. **375 are right, and one was wrong by the slot**:
`Behavior.dll:0x1000a5ec`, a building's property `0x202`, is the radius of its construction sphere and not
the height of the sphere's centre
([32-builder.md](32-builder.md)). Three more were wrong otherwise.

**The test had a hole, and the wrong one lay in it.** It asks whether a load is used *at* an
instruction something cites, and `0x202` is cited at the head of its case (`0x1000a587`), `0x65` bytes before its
load. So each cited address was paired with the misreadable loads after it, up to the next cited one, in
the functions the first test had passed as well: 509 such pairs in 210 functions. None is a slot
named by its print. Three claims are wrong all the same, a constant, an order and a direction, which
setting a page beside its own code finds whatever one was looking for.

**A listing read alone passes.** The reader who had `0x202` first wrote "a radius" from the listing,
called it right, and never set it against the page, which said a height. Write down what the *page* says,
then what the slot is, and only then compare them.

The controls: the planted pair comes out right by the way each of the two readers read; and ten claims of each reader's,
drawn at random from those passed as right, were gone over again by another road, seventeen of the
twenty in an emulator on made-up inputs and three at a caller or a reader. All twenty held.

#### What following `esp` gets wrong

**"Followed" is no proof of the middle.** A call through a pointer pops a number the listing does not
give. The sweep takes it from what was pushed since the last call, then moves it until every way into a
block and every `ret` agree; with the pops of every *direct* call hidden and worked out the same way,
1.6% of the stack operands came out on a wrong slot in functions that still ended at 0 (1,610 of
102,884, in 289 functions). `analysis/filters.py check` tests the end alone, so it says no more than
that. What shows the wrong ones:

- **One method pops one count.** Of the 84 methods `iron3d.dll` calls more than once through an object
  it can name, 7 came out with two counts, at 20 sites, and 19 of 805 such calls in the other modules'
  cited functions were wrong (2.4%). In `iron3d.dll` it was mostly the display's getters, which had taken the
  pushes of the call after them. Learned from the other sites, and read from the callee's own `ret N` where
  its table is known, none is left with two.
- **A `ret` that is not the function's.** A C++ catch block ends `mov eax, <where to go on>; ret`, and that
  `ret` hands the runtime an address. 23 callees have one before a `ret` of their own that pops more, and
  `analysis/filters.py` follows them now: it has depth zero at every `ret` on 16,064 functions of 17,079,
  where it had 16,048.
- **An access no compiler makes**, to the return address or to an argument past the function's own
  `ret N`, finds the same places.
- **A constant can hold padding.** The `CC CC CC` inside `mov eax, 0xcccccccd` cut `MBehaviour`'s state
  setter in two at `Behavior.dll:0x10009cac`, and one function of `services.dll`.

**What it does not say.**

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

## Reading other people's work

Disassembly is not the only source of facts. `Land.map`'s cell array and the
mesh batch list came out of the binaries; the mesh **slot** layout came out of
[fparkan](https://github.com/valentineus/fparkan)'s format reference, after
this project had spent a round failing to find it — including an exhaustive
search over `header + count * unit + tail` layouts that never tried a fixed
140-byte header.

The same discipline applies as with a binary: every borrowed fact was checked
against the shipped data before being relied on — `140 + 68 * count` accounts
for stream 2 exactly on all 434 meshes, and every node slot index addresses a
real slot.

That check is not a formality. It is what turns someone else's claim into
something this project knows.

### The second consultation went the other way

fparkan's notes were read again for two bits this project could not name: the
terrain surface word's `0x10` and the draw order's `0x80`. **Neither is named
there either**, which is worth writing down — a negative result from the other
project saves the next person the same trip.

What it did give was a frame. The surface word turns out to be a **16-bit
compaction of a 32-bit engine mask** with a documented bit mapping, so the
unnamed `0x10` is the engine's `0x00001000`; and the engine packs a **six-bit
surface class** from six more of those bits, which is what face field 13 is.
That reading was checked before it was used: every one of the 275882 faces
holds a field-13 value below 64. It also settled an older negative — a
bitfield's groups have no reason to be spatial or to track a material, which
is exactly why field 13 failed as a patch id.

And in two places the reading here goes further: fparkan leaves the face
record's last eight bytes uninterpreted, six of which are the face's own
normal, and it describes stream 11 only as "cell accelerator data", where it
is the draw order with a batch-start bit. Both are checked on all 275882
faces.

The exchange is not one-directional, and recording which way it ran each time
is part of the same honesty as recording where a fact came from.
