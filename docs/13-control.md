# The controller — `.ctl`

The fifth slot of a `STAT` record, and the file that says how a thing *moves*.
`Control.dll` exports `LoadControlSystem`, and `AniMesh.dll` — the animated
mesh, the engine's "agent" — is the only module that imports it. Everything a
static picture needed lived in the mesh, which is why this file went unread
until the renderer was finished.

**531 members** carry the tag `CTLD`, spread over ten archives:

| Archive | Members | | Archive | Members |
|---|---:|---|---|---:|
| `intsys.rlb` | 128 | | `fortif.rlb` | 30 |
| `guns.rlb` | 124 | | `bases.rlb` | 24 |
| `static.rlb` | 81 | | `parts.rlb` | 13 |
| `weapon.rlb` | 66 | | `animals.rlb` | 5 |
| `turrets.rlb` | 58 | | `system.rlb` | 2 |

Everything below is re-derived by `uv run openparkan verify`.

## The 212-byte frame

Every member begins with a **128-byte frame**: five counts, then a 27-dword
parameter block. An 84-byte block follows it *in the file only when nothing
lies between them* — sections 1, 2 and 4 sit in the gap. Six members have
nothing in the gap and are exactly 212 bytes, `0xFF` from +128 to the end,
the same "not set" fill the `MAT0` loader uses. That is why 212 is the floor,
and why the 84-byte block read as a trailer until the layout was recovered.

```
0x00  int32[5]   section counts
0x14  float[3]   +20   triple 1   acceleration
0x20  float[3]   +32   triple 2   not read in Control.dll; zero on 518; y the AI's speed floor
0x2c  float[3]   +44   triple 3   top speed, m/s
0x38  float[3]   +56   triple 4   turn rate; two-pi on 364
0x44  float[3]   +68   triple 5   how fast the hull rights itself; 1.0 on 418
0x50  float[3]   +80   triple 6   the most the body leans, rad; two-pi on 422
0x5c  int32      +92   ms a dead object lasts; 0 on 324, else 1000, 2000, 5000
0x60  float[2]   +96   zero on 512
0x68  int32      +104  0, 2 or 3; 2 brakes on slopes
0x6c  float      +108  -1.0 on 465
0x70  float      +112  the slope cone; pi/2 on 509
0x74  int32      +116  0 on 342, else 3, 4, 16
0x78  float      +120  -1.0 on 433
0x7c  float      +124  payload, kg; FLT_MAX on 502
0x80  ...        +128  the 84-byte block, or 0xFF
```

**The block is floats where it says it is.** All **12744** reads across its 24
float slots, over all 531 members, are finite — the same witness the effect
blocks were held to, and the reason the slot map above can be trusted without
a single named field.

**The six triples are per-axis.** Their three components hold the same value
on 440, 521, 438, 484, 504 and 502 members respectively — 2889 of 3186 — which
is what a default written across `x`, `y` and `z` looks like.

**The defaults are the engine's own.** A whole turn (the file's `6.28`) on all
three components of triple 6 on 422 members; `pi/2` at +112 on 509; `FLT_MAX`
at +124 on 502; `-1.0` at +108 and +120 on 465 and 433. A limit of a whole
turn is the same as no limit, which is why it reads as a default rather than
as a rate.

## `IControl`, named by the people who wrote it

`Terrain.dll` carries a table of stub implementations at `0x100191a0`, one
every 32 bytes, each of which does nothing but log its own name. That table is
the interface, in order, with its arity given by each stub's `ret`:

| Method | Stack args | | Method | Stack args |
|---|---:|---|---|---:|
| `SetTangAccel` | 8 | | `SetTargetObject` | 12 |
| `SetNormSpeed` | 8 | | `GetControlPlace` | 12 |
| `SetTangSpeed` | 8 | | `SetControlPlace` | 12 |
| `SetWorldSpeed` | 8 | | `SetBaseProperty` | — |
| `SetWorldAccel` | 8 | | `SetNetSynchroMode` | — |
| `SetControlCalculationMode` | 8 | | `MakeMovementCorrection` | — |
| `SetWorldDirect` | 8 | | `SetObjectTransformation` | — |
| `SetStrafeAngle` | 8 | | `SetNormAngle` | 4 |

So the engine's own vocabulary for movement is **tangential**, **normal** and
**world** — a speed in each of the three (`SetTangSpeed`, `SetNormSpeed`,
`SetWorldSpeed`), an acceleration in two of them, two angles, and a
calculation mode. That is a better description of the file's shape than
`(x, y, z)`: a triple whose components are usually equal fits *tang, norm,
world* exactly as well as it fits three axes, and the interface names the
former.

Two matches are worth stating and neither is proved. `SetControlCalculationMode`
is a mode, and the int at **+104** takes exactly three values across the 531
members — 0 on 509, 2 on 16, 3 on 6. And the two triples that default to a
whole turn are the file's only angular quantities, against the interface's two
angle setters, `SetNormAngle` and `SetStrafeAngle`.

The stubs are dead ends for the mapping itself: each is a "not implemented"
log, so no argument ever reaches one. Whoever calls them with values out of a
`.ctl` is in `AniMesh.dll`, and that is where a field-by-field mapping has to
come from.

### What the numbers look like

**Four of the triples are now named** ([24-motion.md](24-motion.md)):
`Control.dll:0x1000fca0` makes the live limits from triple 1 (+20, the
acceleration, doubled), triple 3 (+44, the top speed in m/s) and triple 4
(+56, the turn rate). Triple 6 bounds the body's lean
([below](#the-lean-and-triple-6--read-and-measured)). Triple 5 is multiplied
into the spin integrator (`0x10014b15`): the share of the hull's tilt righted
each step ([24-motion.md](24-motion.md#the-hull-leans-and-rights-itself--read-and-measured)).
**Triple 2 is never read in `Control.dll`** (*read*): no code there reaches +32..+40 in the authored
block (the `+0x46c` pointer and the body's `+0x1ac`), the live copy
(`+0x47c`..`+0x484`, the body's `+0x1b0`) or the property interface, while
the same scan finds triples 1, 3, 4, 5 and 6. 518 of the 531 files leave it
zero (*measured*). Outside it, `Behavior.dll:0x1003bed0` reads its forward
component as the AI walker's speed floor
([24-motion.md](24-motion.md#how-the-ai-asks-for-speed--read)). Three members side by side:

| | `ctl_cam_fly` | `o_c01_l_01` (a gun) | `fr_b_plant` (a factory) |
|---|---|---|---|
| +20 | 20, 20, 20 | 2.5, 2.5, 2.5 | 1, 1, 1 |
| +44 | 100, 100, 100 | 0, 0, 0 | 0, 0, 0 |
| +56 | 6.28, **0.6**, 6.28 | 6.28, 6.28, 6.28 | 0, 0, 0 |
| +80 | 6.28, 6.28, 6.28 | 6.28, 6.28, 6.28 | 6.28, 6.28, 6.28 |
| +92 | 1000 | 0 | 1000 |

The flying camera is the legible one: 100 on triple 3 against 20 on triple 1
is a speed against an acceleration, and the **0.6 in the middle component of
triple 4** is the one place in 531 files where a single axis's turn rate is
set on its own. This page once read it as a pitch limit; triple 4 is a rate,
so it is a slow turn about one axis.

### The lean, and triple 6 — *read*, and *measured*

A machine **leans**: the motion body keeps a per-axis tilt at `+0xa0`
(controller `+0x254`) and turns it into its tilt quaternion `+0x90`
(`0x10015251`). A state's bytes **+0x08, +0x09, +0x0a** say what leans it about
x, y and z (`0x10014e8d`; table `0x1001538c`):

| selector | source, about or along x, y, z |
|---:|---|
| 1, 2, 3 | the turn made this step ÷ (dt × authored triple 4) |
| 4, 5, 6 | the velocity ÷ authored triple 3 |
| 7, 0 | nothing |
| 8, 9, 10 | the step's change of velocity (body `+0x170`, `0x10015906`) ÷ authored triple 1 |
| + `0x80` | negated |

The lean heads for *source × live triple 6* at *dt × live turn rate* and is
held within ±triple 6 (`0x100151ae`). So **triple 6 is the most the body leans
about each axis, in radians**, reached at full speed, turn or acceleration.
A state with no selector does not lean, which is why the default whole turn
does no harm.

**The lean is in the matrix the machine is posed by, and so it steers a machine the AI drives**
(*read* 2026-12-27): the Wizard writes the velocity in that frame, and the step turns it back by the
hull without the lean
([24-motion.md](24-motion.md#the-lean-steers-a-driven-machine--read-measured-and-seen)). A machine
whose velocity is written gains none by the integrator (`0x100153f4`), so sources 8 to 10 are 0 on it and
an AI's wheels and tracks do not squat.

*Measured*: 28 states in 16 controllers select a lean, and every axis they
lean carries an authored triple-6 limit (32 of 32); z, which none leans, keeps
6.28 on all 16.

- **The flyers and the animal `a_a_l2`** (9 controllers, `0x86, 0x03`): about
  x from the negated vertical speed, and about y — **a bank** — from the yaw
  turn, up to 0.76 rad.
- **The six- and four-wheelers** (`r_*_03`, `r_*_04`, `0x89, 0x83`): about x
  from the negated forward acceleration and about y from the negated yaw turn,
  0.15–0.25 rad and 0.02–0.1.
- **`r_t_02`** (`0x05, 0x84`): about x from the forward speed, about y from the
  negated sideways speed.

**Which way a positive lean tips the model** is now traced through the
quaternion: a positive angle about x tips the **nose down**, about y the **top
to the left**, about z the **nose to the left**. The turn triple goes to three
axis-angle quaternions (`0x100141c0`, q = (cos a/2, sin a/2 x axis) from
`ngiGetSinCos`), and `g_FastProc` slot `+0x3c` (`Ngi32.dll:0x10014450`) builds
from them not R but **S . R . S with S = diag(1, 1, -1)**: `M02`, `M12`, `M20`
and `M21` carry the sign a right-handed R does not. So the x and y rotations
run left-handed and the z one right-handed
([24-motion.md](24-motion.md#the-hull-leans-and-rights-itself--read-and-measured)).
That is what the righting needs: the settle angles are added to the spin, so
they can only stand the hull up if a positive pitch tips the nose down.

The only other reader of the lean is a generic device's input
([below](#the-entries-are-channels-and-a-devices-inputs--read-and-measured)),
which no shipped device selects; `0x1001789a` and `0x10017d9b` only serialise
it.

## The frame is the live object's parameter block

The earlier note that "the file is that object written out" is now exact.
`Control.dll`'s initialiser at `0x10006689` writes a default into every field
of the controller it builds, and **the value it writes is the commonest value
in the shipped files, on all 27 slots**:

| File | Object | Default written | Files carrying it |
|---|---|---|---:|
| +20, +24, +28 | `+0x470`–`+0x478` | 2.5 | 324 |
| +32, +36, +40 | `+0x47c`–`+0x484` | 0 | 518–527 |
| +44, +48, +52 | `+0x488`–`+0x490` | 0 | 434–505 |
| +56, +60, +64 | `+0x494`–`+0x49c` | 6.28 | 364–365 |
| +68, +72, +76 | `+0x4a0`–`+0x4a8` | 1.0 | 418–444 |
| +80, +84, +88 | `+0x4ac`–`+0x4b4` | 6.28 | 422–451 |
| +92 | `+0x4b8` | 0 | 324 |
| +96, +100 | `+0x4bc`, `+0x4c0` | 0 | 512 |
| +104 | `+0x4c4` | 0 | 509 |
| +108 | `+0x4c8` | -1.0 | 465 |
| +112 | `+0x4cc` | 1.57079 | 509 |
| +116 | `+0x4d0` | 0 | 342 |
| +120 | `+0x4d4` | -1.0 | 433 |
| +124 | `+0x4d8` | FLT_MAX | 502 |

So **object offset = file offset + 0x45c**, and a shipped controller that
leaves a slot alone is carrying the engine's own compiled-in value rather than
anything an artist chose. The five counts below +20 are not part of the block:
the object keeps pointers in those slots (`+0x45c` holds one the constructor
sets, `+0x46c` another that later code follows).

Two of the constants are worth noticing, because they are not the mathematics
they look like. The "whole turn" is **6.28**, and the "half cone" is
**1.57079** — decimals somebody typed, not `2*pi` and `pi/2`. The reader keeps
the engine's bits rather than the real values, since the point is to match the
file.

This does not name the fields — [24-motion.md](24-motion.md) names the ones
the motion code uses. What it does settle is that there is nothing else to find about the
*shape*: the frame has no hidden structure, it is one C++ object's floats, and
anything further has to come from what reads them.

### How the block is loaded, in the engine's own order

The copy is at `0x10008ea0`. It reads **five `int32`** from the record one at a
time, then:

```
lea eax, [ebx + 0x470]        ; the object's parameter block
mov ecx, 0x1b                 ; 27 dwords -- 108 bytes
mov esi, ebp                  ; the record, now at +20
mov [ebx + 0x46c], ebp        ; keep a pointer to the source
rep movsd
...
add ebp, 0x6c                 ; on to the next record, 128 bytes on
```

Five ints and 27 dwords is 128 bytes, read in exactly the order this document
gives them. That is the frame confirmed from the read side as well as from the
defaults.

Note what it keeps at `+0x46c`: a pointer to the **source** record at file +20,
not to the copy. Thirteen sites later follow it, so an offset `[ptr + N]` in
that code is file offset `20 + N`.

### What reads the block

Every access to the block in `Control.dll` outside the initialiser, by file
offset:

| File offset | How it is used |
|---|---|
| +0 | written, and its address taken |
| +4, +8 | read, 5 sites |
| +16 | the source pointer — 13 reads, 1 write |
| +20 | address taken (the copy's destination) |
| +44, +48, +52 | `fcomp`, and multiplied into the live top speed (`0x1000fd5d`); +48's address is also taken |
| +56 | `fcomp` |
| +88, +104 | read as dwords |
| +92 | read, 3 sites: the death delay, ms, added to the clock when the object dies ([26-damage.md](26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured)) |
| +108 | read, 5 sites |
| +116 | `test byte ptr [ptr + 0x60], 1` — a **bitfield**, bit 0 |
| +124 | 8 reads and **2 writes** in the integrator at `0x1000f412` |

Two things follow. **`+124` is the payload**, in kg. This page once called it
not a parameter because it is written at run time; the writes are to the live
copy at `+0x4d8`, which holds the payload still spare
([24-motion.md](24-motion.md#load--read-and-measured)). And **`+116` is a bitfield**: every one of the 531 values is below
32, bits 0 to 4 are used, and bit 0 — the one the engine tests — is set on 111.

**The list of slots "never touched" that stood here was wrong.** It followed
only the `+0x46c` pointer and plain displacements. The motion body keeps two
pointers of its own (`+0x1ac` authored, `+0x1b0` live), and code steps through
them with pointer arithmetic: +24, +28, +60 and +64 are read at `0x1000fca0`,
+68 to +76 at `0x10014b15`, +112 at `0x100157ac`. No untouched list is claimed
now.

### The property interface is not where the names are

The object carries a property interface — `[esp+0x1c] - 1`, `cmp eax, 0xb3`,
so **ids 1 to 180**, dispatched at `0x1000dcc0` through a byte index table at
`0x1000e5e8` into a jump table at `0x1000e554`. It looked like the place field
names would come from. It is not, and this is the count rather than the spot
check that stood here before.

There are **37 distinct cases**. **143 of the 180 ids fall to the default at
`0x1000e002`**, which returns zero — so the class implements 37 properties out
of an interface-wide id space of 180. Of those 37:

- **six reach the parameter block**, and they are three fields through three
  get/set pairs: **17 and 18** → file **+20**, **144 and 145** → file **+48**,
  **136 and 137** → file **+124**. One of each pair goes through the source
  pointer at `+0x46c`, the other through the copy at `+0x470`, and both land on
  the same field.
- **twelve hand out something else in the object** — `+0x2c`, `+0xf0`,
  `+0x1a0`, `+0x1bc`, `+0x1c8`, `+0x1d4`, `+0x1e0`, `+0x1f4`, `+0x200`,
  `+0x538` (twice) and `+0x660`. The pair `104` and `124` is that `+0x538`
  (`0x1000e0ac`), which is **what the machine weighs in kg** — the sum the
  weigh routine accumulates there (`0x1000fac0`,
  [24-motion.md](24-motion.md#load--read-and-measured)), the "Weight" the stat
  panel shows and the mass a colliding pair shares its push by the square of
  ([24-motion.md](24-motion.md#collision-between-objects--read)). It is not the
  file's `+124`: that is the authored payload, and the pair `136`/`137` above
  is what hands it out.
- **nineteen are not a plain pointer** at all: they compute or convert rather
  than hand out a field.

So the interface exposes **three** of the block's thirty-two slots; the
motion code reads the rest directly.

## The sections

The loader at `0x10008b10` reads the five counts one at a time, copies the
parameter block, and then walks the body. That walk is the layout:

| Order | Governed by | Size |
|---|---|---|
| section 1 | `counts[0]` = A, `counts[1]` = B | A states of `156 + 16*B`, then an `A*A` table of floats |
| section 2 | `counts[2]` = C | C records of 36 bytes: **channels** — the node at +0, frames, initial value, control points at +16 and +20, rate, span, flags ([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)) |
| section 4 | `counts[3]` = D | D component records, each **type-dispatched** |
| the block | — | a fixed **84 bytes**, copied into the object: 21 section-5 group indices ([24-motion.md](24-motion.md#the-eleven-surface-groups-switch-the-dust--measured)) |
| section 5 | `counts[4]` = E | E groups: an int32 `n`, then `n` records of 100 bytes |

Section 1's span is worth showing because the engine writes it twice. The
parse walks A records of `16*B + 156` and then adds `A*A*4`; the skip path
computes `A * (A + 4*B + 39) * 4` in one go. Those are the same number, which
is how the arithmetic was confirmed before any file was opened.

**This settles two old misreadings.** The "body of 156-byte records" in the
original note was section 1 with B = 0 — right about the number, wrong about
what it counted. And the "84-byte trailer" is not padding: the loader `rep
movsd`s it into the object and then reads section 5 after it.

Checked against the data: **all 531 members are consumed to the byte**, once
the component record below is added.

## The component record

A section-4 record is one shape for every type. The factory at `0x1002d4b0`
dispatches its first `int32` — **a type id from 1 to 30** — through a byte
index table at `0x1002d864` into fourteen cases, which build objects of
fourteen different sizes. But thirteen of the fourteen classes parse their
record with the *same* code at `0x10021d50`, and the fourteenth (type 2, which
type 30 shares) calls that code first and then does more with the object. So
the record's extent is common to all of them:

```
0x00  int32      type id, 1..30
0x04  int32      the model node it sits on, an index into the object's .ndp
0x08  uint32     flags, per class: a gun's 0x2000000 fires every barrel at once;
                 a turret's 0x4000000 is its ground mounting, 0x8000000 an HQ
0x18  int32      the initial state (CIS_ switch values); -1 keeps the class's default
0x20  float      power: a consumer's draw a second, a battery's output
0x24  float[2]   a generic device's two input weights
0x2c  float[16]  the component's values, copied whole into the object
0x6c  char[32]   archive        what this part emits
0x8c  char[32]   member
0xac  int32      N -- how many 4-byte entries follow
0xb0  int32[N]   the entries: the section-2 channels it drives
      int32      L
      char[L+1]  a label, where L is not zero
```

**All 531 members now walk end to end**, 1066 component records among them,
every one carrying an id in 1..30 — 20 of the 30 ids are used.

**The node at `+4` is what the component query's id `0x200` answers** (*read*).
The shared parser keeps the record's `+4` at the component's own `+4`
(`0x10021d72`), and the loader rebases it for every part but the chassis
([39-boarding.md](39-boarding.md#the-turrets-life-is-its-bodys-node-1--read-and-measured)).
The control system's `IDeviceManager` (interface `0x204`, which it asks itself
for into its `+0x38` as it loads, `0x10007972`) answers a component by index and
id through slot 6 (`0x1002bb40`); the case for `0x200` (`0x1002bc1f`) hands back
that `+4` whatever the class, next to `0x100`, the mass
([24-motion.md](24-motion.md#load--read-and-measured)), and `0x400`, the life
left on the same node. Two readers take it as a node: the weighing adds each
component's mass to node record `0x200`'s answer (`0x1000fbf5`), and a hit on a
building opens the class-12 component whose answer is the struck node
([24-motion.md](24-motion.md#a-shot-opens-a-door--read-and-seen)). It is not the
controller's actions 1 and 2, `IAnimation` slot 8's modes `0x200` and `0x201`
([below](#the-section-5-record--read-and-measured)), nor the contact flag `0x200`
([below](#section-1s-conditions-are-contacts--read-and-measured)).

**The type id is the engine's `CICLS_` class.** Every label family below sits
on exactly one id, and each family the input tables have a name for sits on
that name's number: `i_pws` on 19 (`POWERSTOR`), `i_fsh` on 9, `i_dsh` on 10,
`i_eng` on 5, `i_rdr` on 8, `i_rps` on 15, and every `i_cNN` gun on 2
(`MULTIGUN`). The float at `+0x20` is the class's **power figure** — zero on
all 64 turrets, 152 guns and every door and computer, 0.01 on each building's
efficiency component, 5 to 1000 on batteries — and each class draws on one of
six power channels served in a fixed order. The int at `+4` is the part's
**node**: all 781 components beside a same-named `.ndp` index inside it, and
the part's powers scale with that node's remaining life. An engine's draw
divides its speed by the largest component of the frame's **third triple**,
the per-axis top speed — the flying camera's 100. See
[23-economy.md](23-economy.md#a-power-shortage-lowers-efficiency-once-the-batteries-run-down--read-and-measured)
and [24-motion.md](24-motion.md).

The label is the good part. **All 57 distinct labels are a prefix of an
`objects.rlb` member, and every one of the 186 members they reach is an
`INTO` record** — an internal part. `i_pws_f` is a power supply, `i_rdr_b` a
radar, `i_eng_l` an engine, `i_fsh_f` a fight shield. So section 4 is the
controller's **parts list**, and a component's label says which family of
internal part it stands for. 395 of the 1066 records carry one. On a chassis
the six `i_*_<size>` labels are its **slots**: all 1,889 internal parts fitted
to shipped robots start with one of their chassis's labels
([28-chassis.md](28-chassis.md#a-chassis-declares-its-slots--measured-and-read)).

### The 64 bytes are the component's values

**Sixteen floats**, and all 17056 of them across the 1066 records are finite.
Every component class answers a *value id* through its vtable slot 4,
`Control.dll:0x10021d00`, which takes the id's low byte as an index into these
sixteen, multiplies by the owner's per-component figure when bit `0x100` is set,
and by a run-time level at `+0x4c` when bit `0x200` is. So id `0x300` is value 0
with both factors applied, and `0x300`–`0x305` are the first six. Which value
means what depends on the class. Class **26**, a building's efficiency, is
read end to end in [23-economy.md](23-economy.md); class **8**, the radar
(values 0–2 sensitivities to a target's mass, electronics and drive, value 3
its range, value 4 its rescan period), and class **10**, the detection shield
and its camouflage, in [25-sensors.md](25-sensors.md).

**Where each class's values are read** (*measured*: which of the sixteen are
ever non-zero):

| class | values set | read in |
|---|---|---|
| 2 gun, 30 builder's beam | 0–3 | [29-weapons.md](29-weapons.md) |
| 4 camera | 0–5, the same six on all 61 | 0–2 in [30-turrets.md](30-turrets.md); 3–5 not read |
| 5 engine | 0 | [24-motion.md](24-motion.md) |
| 8 radar, 10 detect shield | 0–4 | [25-sensors.md](25-sensors.md) |
| 9 fight shield, 15 repair, 21 deflector, 27 armour | 0–2, 0–1, 0–5, 0–2 | [26-damage.md](26-damage.md) |
| 17 seeker | 0–2 | 0–1 in [29-weapons.md](29-weapons.md); 2 reaches `IDeviceManager` id 12 |
| 19 battery, 26 efficiency | 0 | [23-economy.md](23-economy.md) |
| 3 generic device | 0 (0.5 on 8 flyer records) | not read; its update (`0x10020900`) never takes a value ([28-chassis.md](28-chassis.md#what-a-devices-value-turns--read-and-measured)) |
| 24 the hero's arms | 1 and 4 | not read |
| 1, 12, 13, 25, 29 | none | — |

### The values nothing reads — *read*, and *measured*

Three entries in that table say *not read*, and the search that says so is the
same one for all three, so it is written down once.

**A value leaves a component one way.** Every class answers a value id through
its vtable slot 4, `Control.dll:0x10021d00`, which indexes
`[this + 4*(id & 0xff) + 0x54]`; the sixteen floats live at the component's
`+0x54`, so value *N* is `+0x54 + 4N`. A reader therefore either calls that
slot with an id or reaches the floats itself.

**The camera never asks for more than three.** Enumerating every access in
`[0x54, 0x94)` across the camera class's constructor (`0x100233d0`) and all
sixteen slots of its vtable (`0x1003c720`, installed at `0x10023459`) finds
the indexed read inside the getter itself and three `lea`s of the block whole,
in the shared slots 7, 14 and 15 that move it as a block (`0x10021d8e`,
`0x10021fe0`, `0x100220b5`) — and nothing else, no slot naming a value of its
own. What the camera does do is ask **itself** through the getter,
with the literal ids **0, 1 and 2** (`0x10023937` and its neighbours in
`0x100238b0`), and hand the three to the view it creates.

**And nothing else asks a camera at all.** Sweeping all fourteen modules for
an immediate pushed in front of an indirect call at vtable `+0x10`, which is
where the getter sits, the ids 3, 4 and 5 turn up at **18** sites, all in
`Control.dll`, and every one is inside the radar (`0x10024390`, `0x10024620`),
the detect shield (`0x100264b0`), the gun (`0x10029ca0`, `0x1002a190`) or the
two `IDeviceManager` summaries (`0x1002b410`, `0x1002bb40`, which ask the
deflector for `0x303`–`0x305`). The control is that the same sweep finds the
camera's own three asks, and 100, 196 and 28 sites for ids 0, 1 and 2.
*Measured*: values 3, 4 and 5 are **1, 150 and 1 on every one of the 61**
cameras, the whole six-value row being the same on all of them.

**The generic device reads none of its sixteen.** Classes 3 and 24 are both
built as the one device (`0x1002d6ec`, constructor `0x10020800`), and the same
sweep over its constructor and update (`0x10020900`, `0x10020d90`,
`0x10020ea0`) returns a single hit — `fld dword ptr [edx + ecx*4 + 0x54]` at
`0x10020c7a` — which is **not a value**: the index is scaled by 23 dwords
(`lea ecx, [eax + eax*2]; shl ecx, 3; sub ecx, eax`), the 0x5c-byte stride of
the ground-contact array at control `+0xc4`, and `+0x54` is a field inside one
of those. A sweep that took it for a value would have been counting contacts.

*Measured*: class 3 is **72 records in 12 controllers**, and its value 0 is
0.5 on eight and zero on the other 64. Class 24 is **four records, all on the
hero's turret `o_tur_ht_02`**, on nodes 12, 8, 19 and 15 — the four nodes its
four guns hang beside — each driving two or three section-2 channels and
starting in state 33. Their value 1 is 300, 150, 0 and 2, and their value 4 is
2 on all four. Nothing reads either.

So the only values not yet read are class 3's value 0, the camera's 3–5 and
the arms' 1 and 4 — and now they are not "not yet": **they are read by
nothing**.

### The entries are channels, and a device's inputs — *read*, and *measured*

**A component's entries are channel indices.** The parser adds the part's
first section-2 channel to each and keeps it as a 20-byte channel link in the
component's list at `+0x1c` (`Control.dll:0x10021de7`): a gun's barrels, a
turret's yaw and pitch, a door's leaves, a wheel. *Measured*: all **885**
entries, on 474 components, index a channel of their own controller, and 861
of the 991 channels are driven by some component. No frame field feeds a
channel: a channel moves at its own rate toward what its component asks.

**The generic device takes its rate from the motion.** The factory builds
classes 3, 6, 7, 11–14, 16, 18, 20, 22–25, 28 and 29 as one device
(`0x1002d6ec`, `0x10020800`). Its update adds two inputs, selected by the flags
word's bytes 1 and 2 and weighted by the floats at `+0x24` and `+0x28`
(`0x10020985`); a non-zero byte 0 selects an input that sets the progress
outright. A selector *s* (`0x10020d90`, `0x10020ea0`):

| *s* | input |
|---:|---|
| 2, 3, 4 | spin about x, y, z |
| 5, 6, 7 | the same, negated |
| 8, 9, 10 | the lean ÷ authored triple 6 |
| 11, 12, 13 | the velocity ÷ authored triple 3 |
| 14 | the speed ÷ the authored top speed, as lengths |
| other | the default: 1 as the first input, 0 as the second, the progress unchanged as byte 0 |

*Measured*, over the 276 generic devices: selectors 12 (39), 4 (20), 7 (14)
and 1 (24), nothing else. **The running gear of the wheeled and tracked
chassis** (`r_*_03`, `r_*_04`) is 28 class-3 records whose rate is forward
speed ÷ top speed plus or minus half the yaw rate — (12, 7) on the records
whose flags' top byte is 1 and (12, 4) on those with 2, weights 1.0 and 0.5 on
all 28 — so the two sides turn at different speeds in a turn. Eleven records
on `r_b_02`, `r_l_02`, `r_l_05` and `r_m_02` set their progress from
selector 12, forward speed, and six on `r_l_03` and `r_m_03` from 4, the yaw
rate. This is the frame reaching a channel: through triple 3, never directly.

### Who sets a component's state — *read*

**A component's state is its `+0x50`**, the record's `+0x18` at load unless that is −1
(`0x10021d86`), and at run time **its class's slot 3**. Three classes take some states
themselves and hand the rest to the generic setter, which stores the word and marks the
component changed, bit `0x10000` of `+0x34`, when it differs (`0x10021f30`): the repair
system (`0x10022ca7`), the camera (`0x10023a9d`) and the detection shield
(`0x100265b2`), which keeps `0x1000`, `0x2000` and `0x4000` for its camouflage and passes on
any state with no bit of `0xf000`.

- **From outside**, slot 3 is reached through the device manager's property `0x600`
  (`0x1002c31d`): the outside calls interface `0x202` slot 6 (`0x1002ed30`, the push at
  `0x1002ed48`), and three senders inside the module address one class each — the hero's
  arms, class 24, with 1 (`0x10007c7d`, `0x10031ab2`), and the repair system with 0 when the
  machine burns (`0x10012c87`, [below](#critical-damage-block-entries-6-and-7--read-and-measured)).
  Of the module's 82 calls through `+0xc`, the setter's is the one on a component taken
  from the device list at `+0x5b0` (`0x1002c32f`).
- **From within**, the detection shield calls its own slot 3 with `0x2000` when its power
  level falls under its plain draw's share (`0x10026561`).
- **So a detection shield's state comes from three places**: `H`, the one class-10 row of
  the three tables, with `0x4000`; `Behavior.dll`'s device manager with `0x1000` or `0x2000`
  (`0x10019a10`); and the shield's own power test. None sends it a state below `0x1000`
  ([07-objects.md](07-objects.md#what-a-camouflaged-machine-wears--read-and-seen), "Which it
  was").

## The section-5 record — *read*, and *measured*

Nine `int32`, **then** the name pair:

```
0x00  int32      flags: 0x40000000 / 0x20000000 test the conditions,
                 0x80000000 opens a run, 0x10000000 closes it (below)
0x04  int32      the condition mask: one bit per condition byte
0x08  int32      the inversion: the masked bytes that count when clear
0x0c  int32      the action, 0..27 (Control.dll:0x10002800, table 0x10003590)
0x10  int32[4]   v4..v7, the action's arguments
0x20  int32      read by nothing (below)
0x24  char[32]   archive
0x44  char[32]   member
```

**Int 8 is read by nothing** — *read*, with a control, and *measured*. The
interpreter `0x10002800` is the only code that walks the records, and it
walks them in `esi`: the group's count is at the base, the first record four
bytes on, and the cursor is stepped 100 bytes a record by
`lea eax, [eax + eax*4]; lea ecx, [eax + eax*4]; lea esi, [esi + ecx*4 + 4]`
(`0x100028a0`). Inside the loop it reads `[esi]` twice for the run flags
(`0x80000000`, `0x10000000`), hands the record to the condition test
(`0x100022c0`, which is where ints 1 and 2 go), then `+0xc` for the action and
`+0x10`, `+0x14`, `+0x18` and `+0x1c` for v4..v7, and takes the two names at
`+0x24` and `+0x44`. **`+0x20` is never one of them.** The three
`[esi + 0x20]` in the function are all inside handlers that have first done
`add esi, 0x24` (`0x100030e8`), so they address the *member* name's first
byte, not int 8 — which is the control: the same sweep, honestly filtered,
does find every neighbouring int.

*Measured*: **2923 of the 2925 records leave it zero.** The two that do not
are action-3 records naming `eng_rb_07_snd` and `eng_rb_08_snd` on `r_b_07`
and `r_b_08`, and both hold `0x3f800000` — 1.0 read as a float. A field the
engine never looks at, with an artist's stray value in it twice.

A group is a list of actions run in order: when a state is entered (its `+0x90`),
when a contact lands (its `+8`, [below](#section-1s-conditions-are-contacts--read-and-measured)),
from the 84-byte block (entry 0 at load, 2 to 4 on a round's hit, edge and range
end, 6 and 7 at critical damage, 9 on control message 12, 10 to 20 by the
ground's surface), by a component (a gun's `+0xc`; a generic device's `+0x10`
and `+0x14` as it starts and stops working, `0x10020951` and `0x10020931`), or
by a building's construction codes.
The actions (*read*; counts *measured* across the 2925 records):

| action | records | does |
|---:|---:|---|
| 0 | 202 | **stop the body**: its command, velocity, spin and step velocity go to zero (`0x10014400`); first in every round group |
| 1, 2 | 80, 30 | **hide / show the object**: `IAnimation` (`+0x20`) slot 8 with node 0, mode `0x200` / `0x201` and flag 1, which sets / clears node flag 1 down the whole node tree, and the draw passes over a flagged node ([32-builder.md](32-builder.md#actions-1-and-2-hide-and-show-the-building--read)) |
| 3 | 217 | **an effect** by name on **node** v4, id v7 (`0x10002972`): v4 is rebased by the part's first node through `AniMesh` slot 14, as action 14's is (`0x100029bb`) |
| 4 | 1203 | **an effect** by name on three control points v4..v6, at their centroid, id v7 (`0x10002a8d`); the three directions become the axes of the matrix the effect hangs on ([11-effects.md](11-effects.md#a-sprite-is-drawn-through-its-frame--read)), and one point named three times gives a frame about its direction ([below](#a-frame-about-one-direction--read-and-measured)) |
| 5 | 72 | **an effect** by name in the world at the sphere `+0x38` gives — a building's construction sphere — scaled by its radius, id v7 (`0x10002e0e`); `fortif.rlb` only |
| 7 | 0 | node v4 takes its whole life as damage (`0x10003087`) |
| 8 | 22 | delete effect v4 (`0x10002fd4`) |
| 10 | 462 | start effect v4 in time mode v5 |
| 11 | 52 | restart effect v4 in its own mode once it has finished |
| 12, 13 | 14, 0 | `IControl` slots 3 / 4 with (v4, v5, v6) × 0.001 — the missiles' (0, 1, 0) |
| 14 | 11 | effect v4 takes its time from control point v5 (`0x10003031`) |
| 15 | 75 | **remove the object** with no explosion (`0x10003341`) |
| 17 | 69 | **kill it**: invulnerability off, then `ILifeSystem` slot 7, so its node 0 explodes (`0x100033d0`) |
| 18, 19 | 42, 196 | switch effect v4 on / off |
| 20 | 60 | **place the building**: on an agent of kind 3, the object's parent's `ITerrain` (interface 5) slot 3, `CLandscape::PlaceBuilding` (`0x1000352e`, `Terrain.dll:0x1000df10`); `fortif.rlb` only, in every building's construction states |
| 21 | 60 | kill every object of classes 2, 4 and 10 — units, trees and stones — in the construction sphere that is not invulnerable ([32-builder.md](32-builder.md#the-construction-sphere--read-and-measured)) |
| 27 | 58 | **explode node v4** with the named `.exp` (`0x100030ce`) |

Only actions 3, 4 and 5 name an effect in `effects.rlb`, and 27 an `.exp` in
`weapon.rlb`; no other record carries a name. Codes 6, 9, 16 and 22–26 fall to
the default and carry nothing. The effects themselves are in
[11-effects.md](11-effects.md#how-an-effect-runs--read).

This reader had that the other way round until the sections were walked:
anchoring on the names put the ints where the names are, which is also where
the old note about "three of the nine reading as ASCII on 41 records" came
from. There are **2925** such records and **1432** of them are named.

Across both places a controller names **1769** resources and **every one
resolves**. The 219 on components are what the part emits — a gun's projectile
is named there, which is why all 158 `objects.rlb` references are `BULL`
records, carried only by the four archives that hold things which shoot.

### A record's condition, and runs — *read*, and *measured*

A controller keeps **sixteen condition bytes** at `+0x378`, and a record's
ints 1 and 2 test them (`0x100022c0`):

| byte | set when |
|---:|---|
| 0–10 | the machine stands on ground surface id *i* — one of them, rewritten whenever the id changes (`0x10002790`, `0x1001ab21`) |
| 7 | then overwritten with the face's world flag `0x400`, **the liquid bed** (`0x1001ab2d`) |
| 14 | the machine is critically damaged ([below](#critical-damage-block-entries-6-and-7--read-and-measured)) |
| 15 | a copy of `+0x618`, taken before each group runs (`0x1000286d`); control message 7 with argument 2 sets it (`0x100319ff`, and on a round `0x10007bf7`); with it set, node damage passed with its third argument set is added to the node's `+0x10` and the life put back (`0x10010fe6`) |
| 11–13 | never |

Condition *i* **holds** when bit *i* of the mask is set and byte *i* is set —
or clear, where bit *i* of the inversion is set. A record flagged
**`0x40000000` runs when any masked condition holds**, one flagged
`0x20000000` when all of them do, and a record with neither always runs.

Records group into **runs** (`0x100028b2`). `0x80000000` opens one; the next
`0x10000000` record closes it, and runs on its own condition **or when no
record since the opening one has run** — an *else*. So a run is a switch.

*Measured*: 37 records test conditions, all with `0x40000000` and a single
mask bit, on bytes 0, 1, 2, 5, 7, 8, 9 and 10; every inversion lies inside its
mask. Eight runs open and eight close, none left open. The hero's footstep
groups are the clearest (`r_h_02`, one per foot):

| surface (tag) | step effect |
|---|---|
| 5 (`mt`) | `step_hm` |
| 1 (`st`) | `step_hs` |
| 2 (`gr`) | `step_hg` |
| 8 (`al`) | `step_ha` |
| 10 (`sh`; also a face whose owner has no materials) | `step_hf` |
| 9, and the else | `step_hg` |

— metal, stone and grass by the surface's own tag, 8 of the 12 effect letters
against 2 with the surfaces shifted by one. The critically damaged hero
starts `smoke_fr_01` only while byte 7 is clear: no smoke over a liquid bed
(*derived*).

### Control message 7 says who simulates the object — *read*

Message 7 takes one argument. The agent sets its own `+0x6f0` to (argument = 2) and
forwards the message to three sub-objects (`AniMesh.dll:0x10001492`; `0x1000149d`,
`0x100014b2` and `0x100014cb`): its control system (`+0x158`), its behaviour (`+0x17c`)
and its Wizard (`+0x178`).

**Two classes take it in `Control.dll`** (*corrected* 2026-12-15). `LoadControlSystem`
makes a round, agent kind 9, a control system of the base class and every other kind the
derived one (`0x10032290`, [below](#critical-damage-block-entries-6-and-7--read-and-measured)).
The base class's dispatcher, `IControl` slot 2 (`0x10007830`), handles message 7 at
`0x10007bdc`, and this page once read that handler as every object's. The derived class's
slot 2 (`0x100314f0`, vtable `0x1003d298`) takes messages 4 and 7 itself and passes the rest
to `0x10007830` (`0x100319d2`–`0x100319de`). So a round's message 7 is `0x10007bdc`, and a
unit's, a building's, a tree's and a stone's is `0x100319ed`. Both begin with the byte behind
condition 15:

```
+0x618 = (argument == 2)                        0x10007bf7, 0x100319ff
argument == 2  -> clear 0x10000000 in +0x61c    0x10007c1a, 0x10031a1b
argument != 2  -> set it, unless the agent kind +0x50 is 2
                  (the base class: 2 or 9)
if +0x618 changed, refresh (0x1002dc20)         0x10007c32, 0x10031a33
```

`+0x50` is the agent kind the control system was loaded with (`0x10006c56`), not the
current state, as this page once had it.

**The derived class then sets the turret lock** (`0x10031a38`–`0x10031a4b`): `+0x65c`, the
byte property 179 holds, becomes 1 for argument 1 on a unit (kind 4), and 0 for anything
else ([30-turrets.md](30-turrets.md#the-hull-follows-the-turret--read-and-measured)).
Arguments **0 and 1** then go on in both classes (`0x10007c37`, `0x10031a49`; 2 and
anything else stop there). The derived class first clears the strafe angle (`IControl`
slot 20, `0x10004560`, with zeros, `0x10031a79`). Then the object's `+0x38` interface is
walked backwards, every item whose kind (slot 8) is `0x18` has its property `0x600` set to
1 (slot 7), and the turret component at `+0x5c8` is given `0x10028130`.

**Who sends which.** Enumerating every site in the install that pushes 7 and 6
next to each other — the message and the agent's id-6 arm — gives 21, all in
`iron3d.dll` and `World3D.dll`, and the argument is the push in front:

| argument | sent by |
|---:|---|
| 2 | `World3D.dll`'s `CreateMirror` (`0x100091fe`), `AddNewMirror` (`0x10009619`, *"AddNewMirror: Illegal player number"*) and the queued `ChangeOwner` (`0x10005031`) |
| 0 | `LoadObject` (`0x1000a064`), the `GMSG_CHANGE_OBJECT_OWNER` handler (`0x100067b8`), `CreateObject` (`0x10007dae`) and `0x100084b9`; `iron3d.dll:0x1007508a`, `0x10075111`, and six of the mode handlers from `0x10063df0`: `0x10063ed1`, `0x100640b5` and `0x100643e6` after a push of 0, and `0x10063e41`, `0x100641ab` and `0x100642ab` after a push of `ebx`, which is 0 there (`0x10063e08`) |
| 1 | `iron3d.dll:0x100750c1` and four of the mode handlers, the entries into mode 6 (`0x1006402a`, `0x10064125`, `0x10064235`, `0x10064366`) |
| its argument | `World3D.dll:0x10005e34`, inside the export `SetStateForGameObjects` (`0x10005d50`), which sends every object of one player the state it is handed. It is handed **0** by `iron3d.dll:0x100a3cd2`, for the player's own clan as a level starts, and by two of `World3D.dll`'s player messages (`0x10005bc9`; `0x10005d31`, beside *"Can't pause remote player."*), and **2** at `0x10008e5a` |

The same search for message 12 finds the agent's forward of it and ten pushes of 12
before a 6: it sees both forms where they are. Moved out of the `push`es' reach (a `push 7` up to four
instructions before a `push 6`, an `edx` of 7 up to thirteen before a call at `+8`), it
finds no message 7 the table lacks.

So **argument 2 means the object is not simulated here** — a mirror of another
player's, or one part way through changing hands — and 0 and 1 hand it back.
That is what the byte's readers do with it: fourteen functions in
`Control.dll` read `byte ptr [X + 0x618]`, and the three that are traced all
switch off a piece of the simulation while it is set. The group runner copies
it into condition byte 15 before every group (`0x1000286d`); the ground
contact does not move the body at all (`0x1001b3f7`); node damage with the
third argument set is added to the node's `+0x10` and the life put back
(`0x10010fe6`); and **the camera makes no view** unless the owner's scene node
is kind 3, a building (`0x100238db`, `0x10023a1f`). The serialiser writes both
`+0x618` and `+0x61c` (`0x10017d29`, `0x10017d3c`), so the state is saved.

**And 1 means the player here, 0 the AI here** (*read*). Three of the four that take the
message tell 0 from 1; the agent's `+0x6f0` does not.

- **The control system** sets the turret lock for 1 alone, above. A take at auto-driver
  level 1 sends 1 (`0x100750c1`) and then writes property 179 as 0 (`0x100750fd`), so only
  a take at level 0 keeps it.
- **The Wizard** (`Wizard.dll:0x10001cd1`) keeps the argument as its mode, `+0x1fc`, unless
  it is 2, which sets `+0x1f6` instead and leaves the mode as it was (`0x10001ce5`,
  `0x10001ced`). Its message 1 hands the frame to the manual manager, the unit's `.tbl`,
  only while the mode is 1 and `+0x1f6` is clear (`0x10001ca2`–`0x10001cc5`), and its
  refresh (`0x10003890`, run at `0x10001d10`) gives every group whose word is 0 to the side
  the mode names
  ([29-weapons.md](29-weapons.md#who-may-drive-a-units-guns--read),
  [40-command-mode.md](40-command-mode.md#what-a-bunkers-guns-do-in-command-mode--read)).
  Leaving a mirror's 2 for 0 also hands every group word to the AI (slot 9 with `0xfff`
  and 1, `0x10001d0b`).
- **The behaviour** (`Behavior.dll:0x10006250`, its slot 64) tells them apart only on the
  way out of a mirror's 2. Then 1 reloads its SuperAI (`0x10008c70`, *"MBehaviour::
  ReloadSuperAI() called"*). 0 does that too, then reloads its profile (slot 60,
  `0x10008a80`, the `prof_*.var` of `behpsp.res`), runs slot 58 and, where its `+0xaf8`
  carries bit 31, slot 59 (`0x100088f0`, *"Give default order for mine"*), and sets
  `+0xa68` to 1.0. An object that was not a mirror is not touched by either.

The only senders of 1 are `iron3d.dll`'s: the take of a bot at level 0 or 1, and a
tower's *Manual*. In single play every object is in the AI's mode from `CreateObject` on
(`0x10007db3`) and the level's start, and only those two hand one to the player.

Still open: no shipped section-5 record tests condition byte 15, so nothing an artist
wrote turns on it.

### Section 1's conditions are contacts — *read*, and *measured*

A state's `counts[1]` 16-byte conditions are its **contacts** — a foot, a
wheel, a leg — and the same points in every state (961 of 961, *measured*).
The engine keeps one 0x5c-byte entry per contact at `+0xc4`
([24-motion.md](24-motion.md#finding-the-ground--read)):

```
+0   int32   a control point of the object's .cpt; the node is its third slot
+4   uint32  flags
+8   int32   the section-5 group run when the point lands, or -1
+12  int32   0 in every file; the load writes the planted gap here
```

| flag | meaning |
|---|---|
| `0x100` | the state applies only while this point's node is **intact** (`0x10001107`) |
| `0x200` | … only while it is **destroyed** — a node at 0 life, status `0x10` (`0x1001106c`, `0x1001ac39`) |
| `0x4` | a destroyed point falls back to the next control point whose node is intact (`0x1001ac75`) |
| `0x1` | the point's ground gap, point and normal count toward the body's (`0x1001b00a`) |
| `0x2` | the node the point **carries** is laid along the ground under it, through `IAnimation` slot 31 and node mask `0x10` (`0x1001affd`, `0x1001a3af`) — authored on the tracked chassis's twelve belts, and nothing else ([28-chassis.md](28-chassis.md#the-belt-lies-along-the-ground--read-and-measured)) |
| `0x1000` | set on the states whose last pose holds the point within 0.1 of its rest height (`0x1001a328`) |
| `0x10` | derive `0x1` from that too (`0x1001a314`); **no shipped contact carries it**, 0 of 2634 |
| `0x20` | derive `0x2` from the point's axis standing within 0.05 of upright in that same pose (`0x1001a331`). **2410 of the 2634 carry it** — every walking chassis's feet — and the pose places 2217 ([24-motion.md](24-motion.md#a-walkers-feet-lie-flat-where-the-animation-lays-them--read-and-measured)) |

**A contact that lands runs its group**: an intact point in a `0x1000` state
that was not planted in the one before runs `+8` (`0x1001b08f`). Those are the
**footsteps**: 22 groups in `bases.rlb` and `animals.rlb` are reached from
nowhere else.

**The state test, then, is about damage**, not about the ground. *Measured*:
2634 contacts on 961 states; the 1363 on controllers with a same-stem `.cpt`
all index it (`LeftFoot`, `foot_fl`, `leg_fl`, `weel_fr`, `Placement`); `+12`
is zero on all 2634. 102 states need a destroyed contact — 81 on `r_b_05`, 11
on `r_l_01`, 9 on `r_m_01`, 1 on `r_b_01` — and every contact on them sits on a
running-gear node, 103 left (`.ndp` `0x20`) and 103 right (`0x40`): **the
walkers limp** when a leg is shot off.

### A footstep, end to end — *read*, and *measured*

**Which states plant a foot** is worked out once for every state, as the machine is
**attached** (`0x10019df0`, from `0x10007b99` and `0x10031982`; *corrected* 2026-12-13,
this page had it as each state is taken:
[24-motion.md](24-motion.md#holding-the-body-on-the-ground--read-and-measured)), in the
same pass that measures the state's stride (`0x1001a2d5`–`0x1001a328`). For each contact the
pass poses the mesh at the state's last pose — pair B's last frame, all of the
weight on B — and finds the contact point, its height carried back up by the
root's own height at that pose. When that height lies within 0.1 (`0x1003c03c`)
of the height the live contact record holds (`+0x14`), the contact gains
`0x1000`. Flag `0x10` then sets or clears `0x1` to match, and `0x20` sets or
clears `0x2` by whether the point's axis stands within 0.05 of upright. The
answer depends on nothing but the state, so working it out once per state, as
the engine does, comes to the same thing.

**The height a foot is held to is its height at frame 0** (*read*, and *measured*
2026-12-15). The live record's `+0x14` is written by the same pass, before its loop
over the states, and the pass poses the mesh itself first:

1. both frame pairs to (0, 0), `IAnimation` slot 26 (`AniMesh.dll:0x100058f0`, called
   at `0x10019e2c`);
2. time and weight to 0, slot 25 (`0x10005890`, at `0x10019e39`). Slot 25 stores
   nothing when the time is unchanged, the weight included (`0x100058a3`), but with
   both pairs at frame 0 the weight it leaves blends frame 0 with itself;
3. the root's own travel at that pose, slot 32 (`0x10005df0`, at `0x10019e54`).

Then, for each of the first state's contacts, it reads the point through its node
(`0x1001b4f0`, mode 0, at `0x1001a017`), adds the root's travel (`0x1001a01c`–`0x1001a053`)
and copies the record into the live list (`0x1001b6a0`, at `0x1001a07a`). A contact node
that a controller channel plays a segment of its own on, runtime flag 8
([07-objects.md](07-objects.md#how-the-engine-plays-it--read)), has the flag cleared while
its point is read and set again after (`0x10019fc1`, `0x1001a092`). So whatever the mesh
held before the attach, no pose yet, a state played or a save's, does not enter.

*Measured*: frame 0 is the rest key of every node in the install, 1845 of 1845 on the 435
meshes, so the height is the rest height as well. Over the 98 controllers that
`objects.rlb` pairs with a mesh and control points, the same 1546 of their 2633 contacts
plant from either.

**A foot lands** in the ground contact's pass over the contacts
(`0x1001b081`–`0x1001b0be`), with no ground distance in the test:

1. a contact whose node is gone (`+0x59` clear) is passed over;
2. if its live **planted** byte `+0x5a` is clear and the current state's contact
   carries `0x1000`, its group `+8` runs (`0x10002800`) and the byte is set;
3. if the byte is set and the state's contact lacks `0x1000`, the byte is
   cleared.

So a step sounds once each time the machine enters a state that ends on that
foot after one that did not.

**What the group plays.** The ground's surface id sets condition bytes 0–10 one
at a time, byte *i* to (id = *i*) (`0x10002790`), when the id changes; byte 7 is
then the liquid bed's flag instead
([24-motion.md](24-motion.md#finding-the-ground--read)). `r_h_02`'s two
groups are a single run each: action 10 starts effect 101, 201, 301, 401 or
501 (+ the foot, 1 or 2) in time mode 1 for bytes 5, 1, 2, 8 and 10, and 301
for byte 9 or when nothing else ran. The load group (block entry 0) created
them with action 3 on nodes 4 and 8, the feet `LeftFoot` and `RightFoot` sit
on: `step_hm`, `step_hs`, `step_hg`, `step_ha` and `step_hf`. So the step plays
**at the foot's node** (*measured*).

**What a step is** (*measured*, all nine `step_*` effects): header mode 0 and
0.5 s, and one one-shot sound whose trigger is 0.1 — `step_h?.wav` from 1 to
50 m (2 to 60 for metal), `step_r?.wav` from 10 to 80, `step_rh.wav` from 15 to
350 on the transformer. Started in mode 1, its time crosses 0.1 about 50 ms
after the foot lands, within the effect manager's 100 ms updates
([11-effects.md](11-effects.md#how-an-effect-runs--read)).

*Measured* across the install:

- all 183 action-3 records of controllers with a same-stem mesh name a node of
  it, while 18 of them lie past the same-stem `.cpt`;
- the contact groups hold only action 10 in mode 1 (800 contacts) or actions 10
  and 11 in modes 0 and 1 (368).

*Heard* 2026-12-28: a running hero's steps come once a cycle at 384, 400 or 408 ms by the recording, where
his strides make it 405, and tell how long the player's computer had been on; the legs of the figure on his own
panel go round in the same time, in the recordings with no step to hear as well
([24-motion.md](24-motion.md#the-state-clock-is-a-single--read-measured-and-heard)).

*Derived* on `r_h_02`, with frame 0's height as the live record's (above): at a
run, whose cycle takes 12 states, the left foot lands entering states 90 and 78
and the right entering 78; at a walk, 24 states, the right foot lands entering 9
and 12 and the left entering 18. Most feet clear 0.1 by a wide margin at a run
(0.13–0.55), but the left foot at state 78 sits 0.0991 from rest, and at a walk
the lifts are 0.1003 to 0.1218. So how often the walk sounds depends on float
rounding.

### A building's load group — *read*, and *measured*

**A building runs its load group like any controller.** Block entry 0's group runs
once, as the control system starts (`0x10007bae`). It does not ask what the owner is. A building's agent loads
its record's `.ctl` like any agent's; `CBuilding` walks that same control
system's items for its doors and pods
([27-ownership.md](27-ownership.md#capture--read)). So the section-5 effects in
a `fortif.rlb` controller's load group are created as the building is placed.
They hang on the building's own control points and nodes, as the hero's
turret's hang on its (*derived*, [29-weapons.md](29-weapons.md)).

**And every part bolted to it runs its own** (*read* 2026-12-13, *measured*, and
*seen*). `0x10009408`, which this page had for the building's, is the part's: the
loader that merges a part into the control system runs **that part's** entry 0 as it
finishes, unless the part's id is 0, the root's (`0x100093f9`–`0x10009408`, the id from
the message's `+0xc0`, `0x10008b21`). Three things follow.

- **A merged block fills only what is missing.** The 21 group indices of the part are
  copied into the control system's `+0x4dc` one by one, each only where the system
  holds −1 (`0x100093f4` → `0x1000b110`). So a chassis's surface groups outlive its
  turret and guns, and for any entry but 0 the first part that has one keeps it.
- **An effect is keyed by its part.** The key handed to the manager is the part's id ×
  0x10000 plus the record's v7 (`0x10002acc`–`0x10002acf`; the starts of actions 10 and
  11 the same, `0x10002fa6`, `0x10002fc5`), so id 0 of a part is not id 0 of its
  building.
- **What the parts bring** (*measured* over the 458 assemblies): of the external parts
  on buildings, **63 deflectors** have a load group, one on each building that carries
  one, with 139 `deflector` sparks and 63 hums `fort_defl_s`; so have 51 guns, whose
  flashes are [29-weapons.md](29-weapons.md#what-a-shot-plays--read-and-measured)'s; and
  no turret or radar of a building.

A deflector's `deflector` is mode 1 over 1 s and no flag, so it runs to 1 and stays
there: `defl_b`, a jagged blue streak from the hub to a vane, a spark at each end, and a
blue light (0, 0, 0.9) reaching 7 with its window at 0.75–1. **That light is the
blue-violet on the Main Teleport's mast** and on a factory's roof.

**And it steps its components like any controller too.** `CBuilding` picks classes
12 and 13 out of the list, but the component factory has already filed every one of
them in the controller's timed list, which the time driver serves whatever the owner
is ([28-chassis.md](28-chassis.md#every-component-is-stepped-not-only-a-device--read-and-measured)).
That is what turns a mine's rotors, the Main Teleport's rings and the energy
bridge's hub, and what raises a tower's gun mast out of the ground — once: the
mast's record says open and bounce, and the tower's behaviour sends its item
open-and-stop within its first eighth of a second
([28-chassis.md](28-chassis.md#what-stops-a-towers-mast-at-the-top--read-and-seen)).
A building's own controller plays a node from its channel's first frame, not
from the mesh's rest pose, which is why a control pod waits with its canopy up
([24-motion.md](24-motion.md#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in)).
A reader has
to draw such a building **node by node** to show it: a building with no damage
table — the bridges, the generators, the small Main Teleport and the ruins — has
no other reason to be drawn that way, and drawn whole its played nodes stand
still while the effects hung on their control points move.

*Measured*: 28 of the 30 `fortif.rlb` controllers have a load group. Their
most common effects are:
- the screens `f_pict_13` (81), `f_pict_08` (50), `f_pict_11` (28) and `f_pict_10` (23);
- the small lights `f_smalllight_r` (65), `_y` (48) and `_g` (40), and `f_signlight_g` (30);
- the door sounds `door_open_01` and `door_close_01` (52 each);
- the construction sphere `b_sphere_*`;
- `f_recharge_r` over docks (15), and `smoke_fr_02` (6);
- the bridges' `f_brige_ray` (5) and `f_brige_light_b` (3).

**The Large Factory's** (`fr_b_plant.ctl`, 55 records):

| action | effect | on | ids |
|---|---|---|---|
| 4 | `f_signlight_g` ×4, `f_blinklight_r` ×2, `f_smalllight_y` ×4, `f_smalllight_r` ×6, `f_blinklight_g` | control points 99–113, 120, 121 (`Sign_Entrance*`, `Sign_Type1`, …) | 11–27 |
| 4 | `f_pict_08`, `_10`, `_11`, `_13` ×22 | points 0–21, the consoles | 1000–1021 |
| 4 | `f_recharge_r` ×2 | points 114–116 and 117–119 (`Rech_*`), the dock | 2000, 2001 |
| 4 | `smoke_fr_02` ×3 | points 122–130 (`Smoke*`), the three chimneys | 3300–3302 |
| 5 | `b_sphere_start`, `b_sphere_sign`, `b_sphere_main` | the construction sphere | 9001, 9002, 9100 |
| 3 | `door_open_01`, `door_close_01` on each door | nodes 3, 16, 14 | 8000–8005 |
| 10 | start 3000, 3001 in mode 2 | — | no record of the group makes either id |

What those effects are ([11-effects.md](11-effects.md#how-an-effect-runs--read), *measured*):
- **The lights** are mode 1 (1 s) or, for the blinkers, mode 2 (2 s) with
  ping-pong. They carry flags `0x400` and `0x800`: drawn only while their
  tested point is in view, and only by the draw pass that passes its argument.
- **The screens and the smoke** are mode 0, whose time stays 0 until
  something sets it, so the emitters whose windows hold 0 run.
- **The door sounds** are modes 16 and 17: the door node's animation value
  while it only rises, or only falls. So the open sound plays as the door
  opens and the close sound as it closes.
- **Every one is switched on** at the default preset: Lights, Shield or Smoke
  ([11-effects.md](11-effects.md#which-effects-run-the-settings-switch--read-and-measured)).

*Seen*: in *The Constructor*'s recording the factory's chimneys smoke from the
briefing on (12 s), and its consoles glow inside (100 s).

**What drives a dock's glow** — *read*, *measured*, and *seen*. Not a value from
outside: nothing sets a `f_recharge_*`'s *t* at all
([11-effects.md](11-effects.md#time-mode-0-waits-for-a-start--read-and-measured)).
It is started and stopped from its own controller, by a component of class 25 that
the place's work switches.

- **The part.** Every one of the install's **24** class-25 records, on 18 buildings,
  has word 0, no channel, and in its `+0x10` and `+0x14` two groups of one record
  each that the load group's block does not name: action 10 on one effect id in time
  mode 2, and action 11 on that id (*measured*). The effect is `f_recharge_r` on 15,
  `f_recharge_b` on 6 (the three mines and three storages) and `f_teleport_on` on 3
  (`fr_m_mtp`), and all 24 of them are 3 s, ping-pong and mode 0, with every window
  opening above 0. So at rest each stands at *t* = 0 and shows nothing. A unit on an indoor dock is
  red all the same, whatever the building's clan: that is the room's own light, not the dock's
  ([24-motion.md](24-motion.md#a-buildings-rooms-light-whoever-stands-in-them--read-measured-and-seen)).
- **The place's byte.** `MBehaviour`'s place set files the class-25 items
  (`Behavior.dll:0x1001879c`–`0x100187c4`). Each place starts its tick with the byte
  clear (`0x10018b3a`) and sets it on an occupant it serves:
  a dock on any unit of the building's clan or an ally's (`0x10019348`), whether or
  not it lacks anything; a loading or an unloading place on a transport or a builder
  of its own clan (`0x1001950f`, `0x10019646`). An in place sets it on no occupant at
  all, whenever its clan is not neutral and holds every generator (`0x10018c6c`).
- **On a change** the byte is kept at the place's `+0x38` and each class-25 item
  whose node (`IItemManager` slot 12, its record's `+4`) is the place's second word
  is sent switch word `0x20`, or 0 (`0x10019772`–`0x10019814`). An in place sends it
  to every item it has (`0x100197dd`), which is how `fr_m_mtp`'s field on `o01`,
  named by no place, is powered.
- **The node is the join** (*measured*). 15 of the 16 docks and all 6 ore places name
  a class-25 item's node; the one that does not is the generator's second
  ground-level dock, node 19, which has no glow. 23 of the 24 items are on a place's
  node, and the other is that field on `o01`. Each item's group starts the effect the
  load group hung over that same place.
- **The item runs its groups.** With no channel its step is 100 ms
  (`Control.dll:0x10020d72`), and its update runs `+0x10` on the first step with the
  word set and the node alive, and `+0x14` on the first without
  (`0x10020951`, `0x10020931`, under the latch `+0x99`).
- **Action 10 loops it.** Mode 2 and the ping-pong sweep *t* 0 → 1 → 0 every 3 s,
  which runs the two sprites and the light and strikes `f_recharge.wav` as *t* passes
  0.1 rising.
- **Action 11 ends it, at the first update past its first sweep.** It sets flag `0x20`
  (`Effect.dll:0x10007b40`), and the update, finding that flag with `+0x24`, the end,
  passed, starts the instance again in its header's mode (`0x10008134`). The end is the
  one the start set and a loop never moves it, so inside the first 3 s the glow sees
  that sweep out, and after them it stops at the next update, mid-sweep. A start does
  not clear the flag (`0x10007b00`): started again within those 3 s, it still falls
  back when the end comes, and stays down until the place stops and starts once more.
  **A round of a transport's hardly does that** (*measured* on openparkan, 2026-12-13): over a
  whole round of Mission 03's, each ore place's word goes on once and off once a visit,
  and the two stand 20 s apart, the load. Since 2026-12-24, when a step moves a unit along
  the hull it finds ([24-motion.md](24-motion.md#playing-a-state--read-and-measured)), a
  transport turning away may take one step at under the bound while still in the place, and
  the word goes on again for 0.1 s, 0.3 s after it went off. A queue line had a parked transport's speed
  flicker about the place's bound of 2; that was a test that set the machine down again on
  every tick. A visit of under 3 s would do it, a unit that comes to rest in a dock and
  leaves at once. No local recording has an ore place in shot while a transport is at it
  (Mission 03's, the one that plays a round from the mine to the storage, looks away at
  both loads, 303–323 and 395–415 s), so this stands on the read.

*Seen*: "Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw), the hero on the
Small Bunker's dock. The view comes to rest at 28:25.5. Sampled ten times a second,
the red wall above the window holds at R 53 for the half second after that, and from
28:26.1 to 28:29.7 flashes six times to R 87–126, each for a few samples, where it had
stood steady; the hero walks off at 28:30.9. That fits a light the stop has started.
One visit does not time the 3 s, and the flashes are not told from the sprites here.

*Seen*, of the teleport's: "Let's Play - Parkan: Iron Strategy, Part 4" (Qqs8_i9IeUU),
C02 M04's briefing at 16:16.5–16:22.5, the enemy holding the teleport and both
generators. The arch's opening is filled by a pale blue-white face that thins and
thickens, and the floor and the arch's feet under it pulse violet: the two type-9 domes
of `f_teleport_on`, in `B_TELEPORT2`, whose ambient is (107, 228, 255), over *t* 0.001–1,
and its violet light, (0.3, 0, 0.9), which comes and goes with the sweep. In Mission 04's own recording the
same arch is empty while the teleport is neutral (briefing, 0:48 and 1:04) and full at
414.5 s, when the hero next faces it, the player's since 410.4 s. **So the byte is worked during a briefing**:
a briefing pauses the units and not the buildings
([21-briefing.md](21-briefing.md#the-world-meanwhile--read-and-derived)).

**Where an action-3 effect stands** (*read*, and *measured*). The instance is
made on the owner and an attach point of (object, node)
(`Control.dll:0x100029ee`; the node is v4 plus the part's first node, less one),
and each tick it takes the node's matrix, property 2, as its own frame
(`Effect.dll:0x1000625a`). Every emitter of the four door effects sits at
(0, 0, 0) in it, so the sound plays at the **node's authored origin**.

That origin is often nowhere near the geometry the node draws. *Measured* over
the 112 action-3 door effects in `fortif.rlb`, as the distance from the node's
origin to the centre of its level-0 bounding sphere:

| buildings | origin to sphere |
|---|---:|
| the mines, stores, towers, ruins, `fr_l_bunker`, `fr_l_gener` | 0.0 to 1.5 m |
| `fr_b_plant` entrance | 8.1 m |
| `fr_l_plant` entrance | 19.4 m |
| `fr_m_plant` entrance, the bunkers | 20.0 to 21.2 m |
| the institutes | 14.6 to 15.0 m |
| the three factories' side doors | 30.8 m |

68 of the 112 stand more than 10 m out. A door sound is audible from 5 m to
60 m ([11-effects.md](11-effects.md#how-a-sound-is-heard--read-and-measured)),
so at 30.8 m it plays at a sixth of its gain — all but inaudible standing in
the doorway, while the Small Generator's, whose origins are on its doors, plays
whole.

**The node's matrix is its world matrix** (*read*). The effect manager keeps
its owner's interface `0xb` at `+0x1c` (asked for at `Effect.dll:0x10003f81`)
and, for an instance on a node, calls its slot 4 with the node and 2
(`0x1000625a`). That slot,
`AniMesh.dll:0x10005320`, runs the pose walk (`0x10008b30`) and hands back the
node record's `+0x20` for 2 (`0x1000535a`–`0x10005375`), its `+0x60` for 0,
and a fixed matrix for 1. The walk builds `+0x20` as the object's world matrix
(`+0x164`, from `IGameObject` slot 8 at the attach) times the root's `+0x60`,
and each other node's as its parent's `+0x20` times its own keyed pose `+0xa0`
(`0x10009096`–`0x100090a2`, `0x10009186`–`0x100091a3`). So the frame is the
node's pose in the world as it plays now, and its translation the node's own
origin, carried by the door's animation. Where no node is named the instance
takes the owner's world matrix instead (interface 6 slot 8, `0x1000626c`).
openparkan stands an action-3 effect there, on its node's origin, so the three
factories' side-door sounds play 30.8 m from their doors as the game's do. The
same slot, asked with 2, is what carries a beam's muzzle with its shooter
([29-weapons.md](29-weapons.md#a-beam-outlives-its-round--read-and-measured)).

**Trees and stones run theirs too** (*measured*, and *seen*). The loader does
not ask what the owner is, and `static.rlb`'s controllers carry load groups as
`fortif.rlb`'s do: of the placed trees and stones of the 29 missions, **222**
in 18 missions reach one with effects, through **47** controllers — the
route pointers of eight missions (`s_tree_29`, `PointerCircle` and
`PointerLight`) and two buoys (`s_tree_28`), burning plants (`s_tree_04`, `_05`, `_30`, `_31`, `_40`
to `_43`, `tree_flame*`), volcanoes (`s_tree_33`, `tree_light_33a` and `_33b`),
smoke stacks, the prologue's farm and ship lights (`s_tree_81` to `_94`).
*Seen* on *The Silver Eye* in "Let's Play - Parkan: Iron Strategy, Part 5"
(PfAg6zSe-yM): the dish-shaped plant by the bridge (`s_tree_31`) burns under
an orange flame and smoke in the briefing (1:21–1:25), and the volcanoes'
craters glow under black smoke in play (4:10–4:25, 19:20–20:10); and on *The
Prologue* in "Part 1" (9_rcJkRzgZQ), the farm's lamps on their posts
(2:52–3:08). Those effects hang on the object's own nodes and points as a
building's do, and go when it is felled and removed.

**For an engine:** when a building is placed, run its controller's load group
as the hero's turret's is run, and that of each part bolted to it. That means the effects of actions 3 and 4 on
the building's nodes and control points, each placed through the building's
placement and node pose, and actions 10 and 11 by id. Leave action 5 to
construction.

### A unit's load groups — *read*, *measured*, and *seen*

**A unit runs them as a building does** (2026-12-13): its chassis's as its control system
starts, and then each turret's and gun's as it is merged
([above](#a-buildings-load-group--read-and-measured)). *Measured*: of the 382 unit
assemblies, 365 have a chassis with one, 372 a turret and 546 fitted guns. The chassis's
and the turrets' make 3,438 effects: the lamps (`r?_smalllight_*`, `r?_lightblinker_*`),
the turret's `r?_radarlight_*`, a flyer's jets (`eng_rb_07_*`, `ray_*`), the wheels' and
walkers' engine sounds (`eng_*`), the `dust_*`, the steps (`step_*`) and the damage smoke
`smoke_fr_01`, which is made switched off and waits for
[critical damage](#critical-damage-block-entries-6-and-7--read-and-measured).

*Seen*: Mission 04's recording, 26.75 s, the HQ in the briefing: a small white lamp burns
under the front of each of its turret's two tubes, the two `rb_smalllight_w` on points 22
and 23 of `r_b_03`, and openparkan now puts them on the same pixels.

**What drives the ones that are not simply on**:

- **Mode 15, the larger of speed and spin.** 31 effects, the dust and the engine sounds, on
  chassis alone. The two ratios are the body's velocity and its angular velocity over the
  lengths of its own frame's triples 3 and 4, the **authored** block's (property `0x11` is
  the pointer at `+0x46c`, [11-effects.md](11-effects.md#how-an-effect-runs--read)), so a
  machine that its load slows never reaches 1.
- **Mode 4 and action 14.** A gun built into a turret or a body hangs its flash on its
  barrel's node, or names it with action 14 (the two `sht_anl_04` of `a_a_l4` on nodes 8
  and 10).
- **The node.** An effect goes out while the node it hangs on is hidden or flying
  (`IAnimation` slot 7, bits 1 and 4) **or damaged** (slot 16 not 0: on a node of more than
  one stage, any but the first), unless its header carries `0x10`, and on a damaged one
  alone unless it carries `0x8000` (`Effect.dll:0x100061ae`–`0x10006211`). Its manager
  passes it over, and its emitters are put out (`0x10007ac0`). *Measured*: 466 of the 923
  carry the first and 5 the second, the burning plants' `tree_flame`s. So a lamp, a spark,
  a jet, a screen or a chimney's smoke dies with its node's first stage. The node is action
  3's, or the one action 4's first control point hangs on (`Control.dll:0x10002ad8`).

**A cockpit is lit by its unit's own lamps, at night.** By the read a cockpit is nodes of its
unit's mesh and takes the lights the unit keeps to itself. *Seen* by day: at 160.0 s of
Mission 04's recording the HQ's cockpit struts stand at (19, 14, 28), and openparkan's at
(29, 20, 38) with its turret's `rb_radarlight_0`, (0.5, 0.5, 1) over 9 m, held by the hour
([11-effects.md](11-effects.md#a-lamp-burns-by-night--read-measured-and-seen)); lit, it would
make them (50, 39, 82). No recording with a unit driven at night was looked at.

#### Who runs an action 11 — *read*, and *measured*

All **52** records, each by the group it stands in:

| run by | records | on | as |
|---|---:|---|---|
| a class-25 part's stop group | 24 | `f_recharge_*`, `f_teleport_on` | [above](#a-buildings-load-group--read-and-measured) |
| a block entry for a ground surface, 0 and 2 | 22 | the `dust_*` of nine chassis | [24-motion.md](24-motion.md#the-eleven-surface-groups-switch-the-dust--measured): given back to mode 15 on sand and grass, where the other surfaces' action 10 holds them at mode 0 |
| a landed contact | 4 | the `dust_03` of `r_b_01`'s four feet | the group's one run: a foot that lands on surface 0 holds its dust at mode 0, and one that lands on any other gives it back, surface 2 by holding it first |
| a gun's shot group | 2 | `sht_anl_04` and `_03` of `a_a_l2` and `a_a_l3` | action 10 in mode 1 and then action 11, on one id: the shot plays the spit once and it falls back to its own mode as the end passes |

So the same pair of actions is a switch in the first three and a one-shot in the last. The
26 of `bases.rlb` are the 22 and the 4; a queue line had them all on the surface groups.

### A frame about one direction — *read*, and *measured*

Action 4 takes three control points, and a record may name the same one three times.
The handler compares the three directions it has fetched, each already carried into the
world through its node and scaled by the object (`0x1001b4f0`), component by component
for exact equality (`0x10002c09`–`0x10002c75`). Three distinct directions go to the
matrix of [11-effects.md](11-effects.md#a-sprite-is-drawn-through-its-frame--read). Three
equal ones go here (`0x10002c7b`):

1. the direction's length, the square root of its own dot product (`0x10003650`,
   `0x10002c84`), and the direction over it, a unit vector (`0x10002c8b`–`0x10002cb5`);
2. **a frame about that unit vector** at the points' centroid (`0x10003ef0`, called at
   `0x10002ccd`);
3. all three of its axes scaled by the length (`0x10003ea0` with the length three times
   over, `0x10002cd2`–`0x10002cfd`).

**The direction is the frame's first axis.** `0x10003ef0` writes sixteen floats whose
axis *n* is floats *n*, *n* + 4 and *n* + 8 — the layout action 4's own matrix has, its
translation at 3, 7 and 11 — and fills them, in order, with the direction, its **side**,
the cross product direction × side, and the place it was handed
(`0x1000400b`–`0x1000405b`); the last row is (0, 0, 0, 1). So a point named three times
puts its direction where a triple's first point, the depth, goes
([11-effects.md](11-effects.md#a-control-point-frames-axes-are-depth-width-and-height--measured)).

**The side is the direction's level perpendicular, or an axis.** For a direction
(x, y, z) it is (−y, x, 0), normalised where z is not zero and left as it is where it
is, a unit direction with no z making that vector unit already
(`0x10003f18`–`0x10003f63`). **Where x is exactly zero it is the world's x axis**
instead, and where y is and x is not, **the y axis** (`0x10003f65`–`0x10003fa8`; the
triples at `0x10041d80` and `0x10041d90`, written (1, 0, 0) and (0, 1, 0) by the static
initialisers at `0x10003e40` and `0x10003e60`). So the routine never fails: a direction
straight up or down, which is parallel to the z the perpendicular is taken about, has
no x and takes the x axis. What the axes cost is a sign: a direction along +y takes
+x where its perpendicular would be −x, and one along −x takes +y where its
perpendicular would be −y, so those frames are rolled half a turn about their first
axis against their neighbours'.

| direction | first axis | second | third |
|---|---|---|---|
| (0, 0, 1), up | +z | +x | +y |
| (0, 0, −1), down | −z | +x | −y |
| (0, ±1, 0) | ±y | +x | ∓z |
| (±1, 0, 0) | ±x | +y | ±z |
| (0.6, 0.8, 0) | itself | (−0.8, 0.6, 0) | +z |

The routine is not this handler's alone: an explosion's effect is placed with it
(`0x1001181a`, [26-damage.md](26-damage.md#a-hit-from-the-round-to-the-node--read)),
the camera falls back on it where its look and its up are parallel
([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)), and
`Effect.dll` carries its own copy (`0x100038d0`) and the same side rule in its sprite
modes ([11-effects.md](11-effects.md#a-sprites-mode--read-measured-and-seen)).

*Measured* over the install's load groups: **690** action-4 records name one control
point three times, on **101** objects — 495 on 28 of `fortif.rlb`'s buildings, 105 on
55 of `turrets.rlb`'s turrets, 85 on 17 of `bases.rlb`'s chassis and 5 on one
`weapon.rlb` gun — against 189 that name three distinct points, and none that names
two. **The direction is a unit long on 689 of them**, so the frame is a plain
orientation and the effect draws at its own size; the one other is `fr_l_gener`'s
`Sign_Type1`, (0, 0, 8.98), which carries the generator's ball, `f_gener_ball`, and
sizes it ([11-effects.md](11-effects.md#type-9-is-a-half-sphere--read-measured-and-seen)).
As the models have them, 119 of the directions point straight up and 12 straight down,
246 more have no x and 74 no y, 17 more are level and 222 have all three components;
a placed object's yaw turns every one that is not vertical, so which of the routine's
branches a given lamp takes in the world is the mission's doing. **251** of the 690
carry an effect with a type-9 half sphere in it — the lamps of the buildings and the
warbots — which is what makes the frame's first axis show: the lamp's dome bulges
along the point's direction, off the surface it is fixed to.

**An effect on a node has no sprite to turn** (*measured*). Of the 217 action-3 records
not one names an effect with a type 3, 4 or 9 block — they are sounds, lights, bursts
and streams — against 855 of action 4's 1203 and all 72 of action 5's, the control. So
the frames a sprite's mode is worked in are a control-point frame, the construction
sphere's, and the ones a gun's round and an explosion are given.

**For an engine:** build the frame about the unit direction with the side rule above,
the direction first, and scale all three axes by the direction's length. The second
and third axes matter only to what is not round about the first; a lamp's dome and
the generator's ball are.

### Critical damage: block entries 6 and 7 — *read*, and *measured*

After a node takes damage the node update (`0x10012a40`) decides whether the
machine is **critical**:

- **with running gear** (`.ndp` flags `0x70`, *n* nodes): when their life
  fractions sum to *n* / 2 − 1 or less (`0x10012ad6`) — on a machine with one
  gear node a side, both gone (*derived*);
- **without**: below 20% of its full hit points, 30% for an agent of kind 10
  (`0x10012bda`, `0x1000fa85`).

Becoming critical runs **block entry 6** and sets condition byte 14
(`0x10012bfb`); from then on the machine **burns**, losing 10% of the life it
had at that moment times the update's dt (`0x10012c1c`). Recovering runs
**entry 7** and clears the byte (`0x10012b12`).

*Measured*: 32 controllers set entry 6, all set entry 7, and every entry-6
group switches effects on (action 18) that the entry-7 group switches off
(19): `smoke_fr_01` on 21, flames on the trees, `aim_fire_S` on four.
Entry 9 runs on control message 12 (`0x10007cab`); entries 1, 5 and 8 are
read by nothing, and no shipped controller sets 1, 5, 8 or 9.

**The life update, read through** (`0x10012a40`):

- **Who runs it.** Its one caller is the control tick (`0x1000c7f5`), handed the time since the
  last as **seconds** (× 0.001, `0x1000c7e6`). The tick sends an agent of kind 10 — a tree or a
  stone — straight there, past the states and the devices (`0x1000c294` → `0x1000c74a`). So **a
  tree's entries 6 and 7 run as a machine's do**.
- **Every 218.75 to 281.25 ms** (*read* 2026-12-05). The tick runs it once the wait since the last,
  `+0xec`, has passed (`0x1000c7c1`–`0x1000c7cc`), or on every tick while the counter `+0xd4` is
  above 0. The wait is the 250 at `0x10042480` (written at `0x10006364`) less 31.25, its quarter
  (`0x1003b378`, 0.25) halved, plus a 16-bit draw of the module's shift register times that quarter
  over 65,536 (`0x1003b374`; `0x1000c756`–`0x1000c7b5`) — the jitter
  [23-economy.md](23-economy.md#how-often-and-where-it-settles--read-with-a-derived-settle-point)
  reads for the power tick, which **is** this tick: the power tick is called straight after the
  life update with the same seconds (`0x1000c7fd`). ([24-motion.md](24-motion.md#water-and-lava-beds-kill--read-and-measured)'s
  "250 plus a 16-bit random times 250/65536, less 125" takes the 0.25 for 1.)
  **The draw is made at every tick, before the test** (*read* 2026-12-18): the register is
  stepped and the wait computed at `0x1000c74a`–`0x1000c7b5`, which every tick that gets past
  its sub-steps reaches (`0x1000c722`, and `0x1000c298` for kind 10), whether the update then
  runs or not. So the wait an update meets is a fresh draw at each tick, the register steps
  once a tick for every control system in the process, and an update runs at the first tick
  whose draw the time since the last has passed — sooner, on the whole, than one draw held from
  the last update would have it. The counter `+0xd4` is set only through `IControl` slot 8
  ([28-chassis.md](28-chassis.md#when-the-picture-moves-between-steps--read-and-seen)): the
  unit the player looks out of runs both at every tick.
- **Not a round's.** `LoadControlSystem` makes an agent of kind 9 a control system of the base
  class (`0x10032290` → `0x10007330`, 0x668 bytes) and every other kind the derived one
  (`0x10031490`, [15-behaviour.md](15-behaviour.md)). The message-1 tick is slot 22 of each:
  `0x1000bcf0`, the tick read here, on the derived class (vtable `0x1003d298`, the slot at
  `0x1003d2f0`), and `0x1000cbb0` on the base (`0x1003b8cc`, `0x1003b924`), which steers, moves and
  spends the range, walks the hit queue (`0x1000cf70`) and calls none of the life update. *Read*,
  as a search: the life update's one call site is `0x1000c7f5`, inside `0x1000bcf0`. So **a round
  never burns** and never runs entries 6 and 7.
- **A dead object's too, until it is deleted** (*read* 2026-12-23). The tick has two ways past the
  update, its 1 ms step (`0x1000bd14`) and an object not started (`0x1000bd2f`), and neither asks
  after a death: nothing in it reads the owner word `+0x550`, and the death time `+0x59c` is read at
  its end alone, past the update (`0x1000c93f`–`0x1000c977`). So a unit whose controller's `+92` is
  longer than the wait has the update that sees its death, which turns it critical; the hero among
  them, and so the engine does. The power tick follows it as ever (`0x1000c7fd`) and asks no more
  after a death (`0x1002d340`–`0x1002d4a3`): a battery on a destroyed node gives nothing
  (`0x100229a0`), so every channel still asked of is served at 0.
- **Only after a change.** It returns at once unless the control system's byte `+0x598` is set,
  and clears it (`0x10012a83`–`0x10012a95`). ~~That a loss of life sets it, the burn's own among
  them, is *inferred*~~ — **read**: the node update sets it whenever it changes a node's life,
  a loss or a gain (`0x10010f30`, the store at `0x1001102f`), and every loss and gain, the burn's
  and a repair's, goes through it.
- **The running gear's test needs two nodes of it.** The gear's life fractions are summed over
  the nodes whose `.ndp` flags carry `0x70` (`0x10012ab2`–`0x10012ad4`), and with **more than one**
  such node the machine is critical when the sum is *n* / 2 − 1 or less (`0x10012ad6`–`0x10012b04`);
  with one or none it is critical when its life left, `+0x590`, is under the mark `+0x594`
  (`0x10012bdc`–`0x10012bed`), which the load makes 0.3 of the total for kind 10 and 0.2 for
  anything else ([26-damage.md](26-damage.md#vegetation-and-rock-carry-node-life--read-and-measured)).
  *Measured*: **0 of `static.rlb`'s 72** tables carry `0x70` on any node, nor `r_h_02`'s 10, where
  12 of `bases.rlb`'s 24 do and 3 of `animals.rlb`'s 5; so a tree, a stone and the hero take the
  life test.
- **Becoming critical** (byte 14 clear): entry 6 runs (`+0x4f4` through `0x10002800`), the byte is
  set and **the mark moves to the life left** (`0x10012bfb`–`0x10012c16`) — only then. Then, at
  this update and every one after it while critical, the burn: a loss of 0.1 (`0x100424b0`, which
  the static initialiser writes, `0x100063d9`, and only the burn reads) × the mark × the seconds
  (`0x10012c1c`–`0x10012c37`), a tenth a second of the life it had as it went critical.
- **The burn is taken from the last node down** (*read* 2026-12-05). It goes to the shared
  loss, `0x10010ba0`, with its first flag set and its second clear. A loss is held to the life
  left (`0x10010c6f`), and with the first flag set it is taken **whole from the last node down
  to node 0** (`0x10010d87`–`0x10010e07`): each node is handed minus the lesser of its life and
  what is still owed, through the node update (`0x10010df3`). Then the walk from node 0
  (`0x10010e13`), and again from the life
  update once the byte is set (`0x10012c49`). So each node the burn empties is destroyed in turn,
  last first: its stage rises and its `.exp` plays, a node with children takes them with it, and
  **node 0 goes last**, when the object is marked as any is whose node 0 dies — a unit dead, a
  building a shell ([26-damage.md](26-damage.md#hit-points--read-and-measured)). The ground's loss
  goes through the same routine with both flags clear, every node a share
  ([24-motion.md](24-motion.md#water-and-lava-beds-kill--read-and-measured)).
- **It switches the object's own repair off** (*read* 2026-12-05). Every update that takes the
  critical branch then walks the device manager (`+0x38`) from its last device down and sends
  each of class 15 (slot 8, `0x10012c71`) property `0x600` with 0 (slot 7, `0x10012c8e`), which the
  manager hands to the device's own slot 3 (`0x1002c31d`) — on the repair system
  `0x10022c90` (vtable `0x1003c648`), which stores it as its state, `CIS_SWITCHOFF`
  ([26-damage.md](26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured)).
  The power tick follows at once (`0x1000c7fd`) and finds it off. The AI's device manager sends
  a state only when it differs from the last it sent (`+0xaf`), so one that had switched repair
  on sends nothing more; the player's key toggles the device itself. So **a burning object's
  own repair never runs**, and once the burn has switched it off it stays off past a recovery
  until something sends it on again.
  **What sends it on again** (*read* 2026-12-18): the manager, and only at a change. Its latch
  `+0xaf` (the behaviour's `+0x47f`, the manager sitting at `+0x3d0`) is written in two places, its
  constructor's 0 (`Behavior.dll:0x100037c8`) and the sender itself (`0x10019a9b`), and nothing
  writes a word over it (`+0x47c`–`+0x47f`, 0 sites). The sender has three callers: the repair
  decision's on and off (`0x10017cfc`, `0x10017d3e`), and **every task's start**, which sends off
  (`0x10034976`, in `MTaskStack::StartTask`, with the camouflage's off beside it). So a unit's
  repair stays off past its recovery until a task starts — an order, an attack or refit it gives
  itself, or the task beneath one that ended (`0x10034b0f`) — and comes on at the first decision
  after that which asks for it: life under half, its charge over 30%
  ([26-damage.md](26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured)).
  Nothing else reaches it. Entry 7 switches effects off and nothing more — action 19 on all 42 of
  its records in the 32 controllers that set it (*measured*, the control the same count's 42
  action-18 records in entry 6) — and a dock's gain is property `0x31` on the life system
  (`0x1001816a`), which no device sees. A unit a dock lifts over its mark, then, repairs again
  only once its refit has ended and the task beneath it starts, by which time the dock has it over
  98%; a building, with no dock to stand in, burns out.
- **Recovering** — not critical, byte set: entry 7 runs (`+0x4f8`) and the byte is cleared
  (`0x10012b0a`–`0x10012b20`). With the mark moved, that is a gain back over the life it caught
  fire at. What can give it: a dock, 10% of the whole a second against the burn's at most 2%
  ([26-damage.md](26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured),
  "Nobody repairs anybody else"); `Behavior.ini`'s `DeterminMode` fill and the mission property
  handler, neither in single play. Nothing else that raises a node's life reaches a burning object.
- **Invulnerable, nothing runs.** An object whose byte `+0x5b0` is set — property 162, the debug
  key's, and a unit upgrading a building — returns at the update's first test (`0x10012a47`): no
  ground loss, no critical test, no burn.

So a plant shot under three tenths of its life catches fire at once, its `tree_flame` switched on
by entry 6, and burns out in ten seconds (*derived*) unless something gives it life back, its fire
running on as it goes
([11-effects.md](11-effects.md#how-an-effect-runs--read)); and so does every unit under a fifth of
its life that takes the life test, and every building, whose node 0 the burn reaches last. A
building has no dock to stand in, so **a building under a fifth of its life burns out**, its
repair switched off, about ten seconds after it goes critical — the update that turns it burns
the seconds since the one before (*derived*, and so the engine does).
openparkan runs the life update for every target, the hero's included, at its read pace, and the
burn with it; entries 6 and 7 run a tree's, a stone's, a building's and the hero's load-group
effects, and every one is handed its owner's life fraction
([26-damage.md](26-damage.md#hit-points--read-and-measured)).

### What the loader is handed

`LoadControlSystem` takes **three `(archive, member)` pairs** from the agent's
`+0x80`, `+0xc0` and `+0x100` (`AniMesh.dll:0x100032e7`), plus a kind. The
message it sends is `0x80000020`, handled at `0x10007830`, which calls the
loader `0x10008b10`. The pairs are **the `.ctl`**, **the `.ndp`**, read at 76
bytes a record into the node records (`0x10008c6b`), and **the `.cpt`**, read
at 36 bytes into the control-point table at `+0x54` (`0x10008be1`), whose
entries keep the point's node (`0x1000b210`). The 36-byte stride this page
once matched against the reference record is the control point's.

The control system with that dispatcher installs six vtables
(`0x1000728d`): `0x1003b5e0` at +0 (`IControl`), `0x1003b59c` at +4
(`ILifeSystem`), `0x1003b544` at +8 (interface `0x202`), `0x1003b4fc` at +0xc
(`IDeviceManager`, `0x204`), `0x1003b4e8` and `0x1003b4e0`. The six this page
listed before (`0x1003d198` at +0x14, `0x100314da`) are a second class's, and
its +0xc vtable `0x1003d1b4` has the same slot 4. **The 16-way jump table once
taken for the controller's `MCMD_` dispatch is that slot 4**, a getter by id —
see [14-controls.md](14-controls.md#the-join-with-the-controller--read). Input
reaches the controller through `IControl`'s setters and the component
interface, and walking through `World3D.dll`'s own table, so no frame field
is wired to a message.

### Not established

- ~~What the game drives a dock's `f_recharge_*` glow with, whose own time mode is 0, a
  value set from outside~~ — **read**, and **measured**: nothing sets its time. A class-25
  part on the dock's node starts it looping and lets it fall back, on the word the place's
  byte sends it, and the same part runs a mine's and a storage's `f_recharge_b` and the
  main teleport's `f_teleport_on`
  ([A building's load group](#a-buildings-load-group--read-and-measured)).
- ~~Triple 5 (+68): multiplied into the spin integrator (`0x10014b15`); what it
  stands for~~ — **read**: how fast the hull rights itself
  ([24-motion.md](24-motion.md#the-hull-leans-and-rights-itself--read-and-measured)).
- ~~Class 3's value 0 (0.5 on eight records), the camera's values 3–5, the
  hero's arms' values 1 and 4.~~ — **read**, with a control, and **measured**:
  all three are read by nothing, and the camera's three are 1, 150 and 1 on
  every one of the 61
  ([The values nothing reads](#the-values-nothing-reads--read-and-measured)).
- ~~The section-5 record's int 8 (`+0x20`): not read by the interpreter, the only
  code that walks the records; 1.0 as a float on the two `eng_rb_0?_snd`
  records.~~ — **read**, with a control, and **measured**: the interpreter's
  record cursor never reaches it, and 2923 of the 2925 records leave it zero
  ([The section-5 record](#the-section-5-record--read-and-measured)).
- ~~Which way a positive lean tips the model on screen.~~ — **read**: a
  positive pitch tips the nose down, a positive roll the top to the left and a
  positive yaw the nose to the left, since the rotation the turn triple builds
  is S . R . S with S = diag(1, 1, -1)
  ([above](#the-lean-and-triple-6--read-and-measured)).
- ~~What control message 7's arguments 0, 1 and 2 stand for, and so what byte 15
  and `+0x618` mean; no shipped record tests byte 15.~~ — **read**: argument 2
  says the object is not simulated here — `CreateMirror`, `AddNewMirror` and
  the queued `ChangeOwner` are what send it — and 0 and 1 hand it back
  ([Control message 7](#control-message-7-says-who-simulates-the-object--read)).
  ~~Still open there: what separates 0 from 1, which `Control.dll` treats alike.~~ —
  **read**: 1 is the player here and 0 the AI. `Control.dll` treats them alike only in the
  base class's handler (`0x10007bdc`), which a round's alone reaches; every other control
  system's class takes the message at `0x100319ed` and sets the turret lock `+0x65c` for 1
  on a unit (`0x10031a38`). The Wizard keeps the argument as its mode (`Wizard.dll:
  0x10001ced`), which decides whether the unit's `.tbl` runs and whom the groups left at 0
  follow, and the behaviour leaving a mirror's 2 reloads its profile and orders only for 0
  (`Behavior.dll:0x10006297`). Only `iron3d.dll`'s take of a bot at level 0 or 1 and a
  tower's *Manual* send 1; `SetStateForGameObjects`, the one sender whose argument was not
  traced, is handed 0 or 2
  ([Control message 7](#control-message-7-says-who-simulates-the-object--read)).
- ~~`IDeviceManager` ids 5 and 6: what the gun's `+0x174` (the round's property
  `0x35`) is.~~ — **read**: the damage of the last round the gun made, so the
  two ids answer the unit's **damage a second**
  ([14-controls.md](14-controls.md#the-join-with-the-controller--read)).
- ~~Which axis of the frame action 4 builds about one direction, a point named three
  times, takes the direction, and how the other two are made.~~ — **read**, and
  **measured**: the first; the second is the direction's level perpendicular
  (−y, x, 0), or the x axis where the direction has no x and the y axis where it has
  no y, so a vertical direction never fails; the third is direction × second. 690
  records on 101 objects get such a frame, a unit long on all but the generator's
  ball's ([A frame about one direction](#a-frame-about-one-direction--read-and-measured)).
- ~~The height a live contact record holds at `+0x14` when the loader compares
  each state's last pose with it: the record is filled from the point's
  position at load (`0x1001a017`, copied in by `0x1001b6a0`), and which pose the
  mesh holds then is not read. The rest pose is assumed above.~~ — **read**, and
  **measured**: frame 0's. The pass poses the mesh itself before it reads the points,
  both pairs (0, 0) and time and weight 0 (`IAnimation` slots 26 and 25, at
  `0x10019e2c` and `0x10019e39`), and adds the root's frame-0 travel back (slot 32,
  `0x10019e54`), so no earlier pose enters. Frame 0 is the rest key of all 1845 nodes
  of the install's 435 meshes, and the same 1546 of 2633 contacts plant from either
  ([A footstep, end to end](#a-footstep-end-to-end--read-and-measured)).
