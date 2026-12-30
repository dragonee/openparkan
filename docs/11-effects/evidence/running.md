# Evidence: what an effect holds and how it runs

What [running.md](../running.md) rests on, under the same headings. An address with no
module is in the last module named in its paragraph or table row, and in `Effect.dll`
where none is. The two formats, `effects.rlb`'s and the `.exp`, and the graph from a node's
damage record to the sprites and sounds it sets off are re-derived by
`uv run openparkan verify`.

## What an effect file holds

### `FXID` — one effect

923 members of `effects.rlb`, and every one is a **60-byte header followed by
that many typed emitter blocks**. A block opens with a `uint32` whose low byte
is its type; the type fixes the block's length and where inside it the
`(archive, member)` pair sits.

| type | length | resource at | names | blocks |
|---:|---:|---:|---|---:|
| 1 | 224 | — | nothing; parameters only | 618 |
| 2 | 148 | 84 | a sound in `sounds.lib` | 517 |
| 3 | 200 | 136 | a material | 1545 |
| 4 | 204 | 136 | a material | 202 |
| 5 | 112 | 48 | a material | 31 |
| 6 | 4 | — | — | 0 |
| 7 | 208 | 144 | a material | 1161 |
| 8 | 248 | 184 | a material | 237 |
| 9 | 208 | 136 | a material | 266 |
| 10 | 208 | 144 | a material | 160 |

That table walks **all 923 effects to the byte**, 4737 emitters in total. What each
type is, its own code says ([the emitter types](particles.md#emitter-types)): 1 a
light, 2 a sound, 3 a sprite, 4 a glow that keeps its size on the screen, 5 a bolt,
7 a burst of particles, 8 a stream of them, 9 a half sphere and 10 lumps of debris.

It was arrived at twice. First it was fitted from the data: 338 records have a
resource pair in every block, which pins those lengths directly, and the rest
fell to a search for the table that walks the most records, which is all 923. The
independent confirmation was that on every record that walks, **every block
ends where a `(archive, member)` pair begins**, which a wrong stride breaks
immediately.

Then it was read off the engine, which agrees exactly. `Effect.dll`'s emitter
factory does:

```
mov edx, [edi]      ; the block's first dword
and edx, 0xff       ; the low byte is the type
lea eax, [edx - 1]  ; types are 1-based
cmp eax, 9
ja  <skip>
jmp [eax*4 + <table>]
```

and each of the ten branches allocates its class, stores the block pointer,
and advances `edi` by exactly the stride above — `add edi, 0xe0` for type 1,
`0x94` for type 2, and so on. Two things follow that the data could not give:
**type 6 is a real type with a 4-byte block**, which no shipped effect uses,
and **bit 8 is a flag rather than part of the type** — right after the switch
the factory computes `(word >> 8) & 1` and stores it as a byte on the emitter.
It is set on 1811 of the 4737 emitters, and it draws the emitter over the scene
while the effect's point is in view — see [bit 8 and the tested
point](sprites.md#bit-8-and-the-tested-point).

Types 7 and 10 allocate the same 0x48-byte object and install different
vtables, so they are sibling classes rather than unrelated ones.

### Inside a block

The sound emitter was the first one read off the data. Type 2 keeps a **near and far audible
distance** as two `float32` at +64 and +68: the first is never greater than
the second on any of the 517 blocks, and the pairs are exactly what a 3D sound
wants — (3, 40) on 160 of them, (10, 100) on 120, then (3, 50), (10, 80),
(15, 300). `aim_exp_L`'s explosion is audible from 20 to 200 units. Two more
`float32` at +8 and +12 sit in 0..1, most often (0.0, 0.1), and +72 is 1.0 on
516 of the 517.

### Which floats are live

The other nine types keep only a pointer to their block — at `this+0x18` for
most of them, `+0x1c` for type 1, `+0x24` for the sound — so the fields that
matter are whatever each class's own virtual methods load through that
pointer. That set can be recovered: walk the class's vtable, taint the
register the block pointer lands in, and record every `fld` off it.

**181 of the 441 four-byte slots across the ten block types are loaded as a
float straight off the block pointer.** That is a **lower bound** on what is
live, not the whole of it. There are two kinds of load the walk cannot see: a field **copied as a dword** before it is
used (type 1's start colour and position, the start of a particle's fade, a
bolt's sprite count), and a field read **through a pointer into the block** —
the per-axis exponent triples of types 3, 4 and 9 at +64..+72 and +124..+132
(`add esi, 0x40` and `add ebx, 0x7c` at `0x100106f6`, `0x10010784`), and type
8's at +124..+132 and +172..+180 (`0x10012185`). Of the 122 slots outside the
map, 103 hold a sane float on every block, though many of those are simply
zero throughout; see [the emitter types](particles.md#emitter-types)
for what is named:

| type | block | offsets it loads |
|---:|---:|---|
| 1 | 224 | 8, 12 · 28, 32, 36 · 52, 56, 60 · 80, 84, 88, 92 · 112, 116, 120 |
| 2 | 148 | 8, 12 · 28, 32, 36 · 52, 56, 60 · **64, 68** · 72, 76 |
| 3 | 200 | 8, 12 · 24, 28, 32, 36 · 40–60 · 100–120 |
| 4 | 204 | the same eighteen as 3 |
| 5 | 112 | 4, 8, 12, 16 · 24–44 |
| 6 | 4 | — |
| 7 | 208 | 12–32 · 44–140 |
| 8 | 248 | 8–32 · 52, 56, 60 · 88–120 · 136–168 |
| 9 | 208 | the same eighteen as 3 |
| 10 | 208 | the same thirty-one as 7 |

Two things check the map. **The sound emitter is the control**: its `+64` and
`+68` were read off the data long before this existed, and the map contains
them — along with the `+8`, `+12` and `+72` the data had also flagged. And
**not one of the 181 offsets lands inside a block's `(archive, member)`
pair**, though the read map comes from the code and `RESOURCE_AT` came from
the data; an error on either side would collide somewhere.

The families fall out of it. **Types 3 and 9 read the same eighteen
offsets** — type 9's constructor installs type 3's vtable and then overrides
it, so it inherits the layout. **Types 7 and 10 read the same thirty-one**,
which is the sibling relationship the factory already suggested. Type 4 reads
the same as type 3 as well: its `+32` and `+36` are read through a second
pointer to the block, at `+0xfc` (`0x100108f9`). Type 1 also reads `+8` and `+12`,
its window, and `+120`, its range jitter (`0x1000fa9a`), in its update
(`0x1000f6e0`).

One field was identified by its shape before the code named it: **types 1 and
2 keep a unit vector at `+52`** — unit length on 597 of 618 and 517 of 517
blocks, and exactly `(1, 0, 0)` on 542 and 517 of them. A direction with a +X
default; on the light it is the end of the light's direction
([lights](lights.md#type-1-is-a-light)). The
drawing types keep something else there: on type 8 not one block of 237 is
unit length, and all 237 are zero, the high end of a channel that moves nothing
([beams](beams.md#where-a-puff-goes-and-which-way-it-lies), "A stream has a third channel").

Type 3's `+40..+48` and `+52..+60` are a component-wise (low, high) pair of
`float32[3]` on 1427 of 1545 blocks, which is the shape a particle spread
takes — and the engine reads exactly those six, which is the data and the code
agreeing without either being derived from the other. Types 7 and 10 read a
`float32[3]` at `+56`, `+80`, `+104` and `+128`, in their own methods rather
than through a helper: those are the second and fourth triple of each of their
two channels, 12 bytes apart throughout
([particles](particles.md#a-channel-is-a-low-high-jitter-exponent-run)).

**None of that names a field.** It says which of the 30 to 60 floats in a
block are live, which classes share a layout, and which two hold a direction.
The types' own code names them, the light, the bolt, the stream's rate and the
fades among them: see [the emitter types](particles.md#emitter-types), and for the
runs of four triples that place and size what a type draws
[particles](particles.md#a-channel-is-a-low-high-jitter-exponent-run).

One negative result worth keeping: **an explosion's size is not in its
effect.** `exp_frt_l`, `exp_frt_m` and `exp_frt_b` share their emitter blocks
byte for byte; the 2, 3 and 4 that separate them are the radius in their
`.exp`, which scales the whole thing at run time.

**Every one of the 3577 material references resolves** through `Material.lib`,
and 516 of the 517 sounds are in `sounds.lib` — the exception is
`fortif_door_move.wav`, which was never shipped.

`aim_exp_L`, the large explosion an animal makes, is a good example of the
shape:

```
 0  type  7 flagged  material.lib/fire_smoke
 1  type  7 flagged  material.lib/fire_add
 2  type  4          material.lib/spittle_g_add
 3  type  4          material.lib/glow_eng
 4  type  7          material.lib/smoke_g_add
 5  type  2          sounds.lib/Exp_anl_06.wav
 6  type  1          -
```

Five sprite layers, a sound, and one parameter block.

### A third witness to the read map, and what shape the floats have

The read map came out of `Effect.dll`'s vtables and knows nothing about the
data, which makes the data an independent test of it — and the sharpest form
of the test is simply whether a slot the engine loads as a float *holds* one.

**All 99605 reads of the 181 live slots are a real float**: finite, and either
exactly zero or between 1e-6 and 1e6 in magnitude. The 122 dead slots manage
**92.2%** — 5395 of their reads are NaN, denormal or absurd, which is what an
editor's uncleared buffer looks like. Nothing in the recovery used the values.

Sorting the live slots by the shape of their values across the library gives:

| shape | slots |
|---|---:|
| signed | 37 |
| positive | 60 |
| 0..1 | 36 |
| integral | 33 |
| always zero | 15 |

The 15 that are always zero are read by the engine and never set by the
editor — a parameter the artists left alone throughout.

#### The motif is a component-wise (low, high) triple

Type 3's `+40..+48` against `+52..+60` was the first one found, and it is not
special. Searching every type for a pair of disjoint triples that is ordered
on nearly every block **and identical on a good share of them** — an emitter
that does not change a quantity writes the same value twice — turns up the
same shape elsewhere. The two strongest are in type 10: `+80..+88` against
`+128..+136`, ordered on 154 of 160 blocks and *identical* on 154, and
`+92..+100` against `+104..+112`, ordered on all 160 and identical on 158.
Type 4's `+100..+108` against `+112..+120` is ordered on all 202.

Where several triples happen to be ordered the partner is ambiguous, so this
is a motif rather than a field list. The types' code settles it
([particles](particles.md#a-channel-is-a-low-high-jitter-exponent-run)): a value
runs from the low triple to the high one, over the window or a particle's life, and
what is random about it is a third triple, the jitter. So type 10's `+92..+100` and
`+104..+112` are a pair, the size's two ends, and its `+80..+88` and `+128..+136`
are not: they are the exponents of the position and of the size.

#### Two handles followed, one of them dead

`Effect.dll` imports three things that would name a value if a float reached
them — `ngiGetClocks`, `ngiGetSinCos` and `g_FastProc`'s matrix routines.

**The clock is a dead end.** All 13 of its call sites are the same three
instructions — `call ngiGetClocks; mov [state], eax; ret` — seeding a
pseudo-random generator, one per translation unit
([particles](particles.md#the-generator)). Nothing in the DLL compares a block
float against elapsed time, so a lifetime cannot be found that way.

**`ngiGetSinCos` is called from exactly one place**, at `0x1000c293`, and that
routine is the emitter's **random direction**: it draws from the generator,
scales the integer by 1/65536, offsets it, feeds the result to sin/cos, scales
a vector by three separate factors and hands it to `g_FastProc`'s transform
with a matrix at the object's `+0xc0`. So the engine's emitters do randomise a
direction within a spread, and the values that shape it pass through here —
but the routine takes them as arguments rather than reading the block itself.
Its seven calls are all in `0x1000bf30`, the routine that shapes a lump of
debris, and none of them was seen to read an effect's record.

## How an effect runs

Status: *read*.

The values its time can take are in [the next section](#effect-time-from-0-to-1), and how often
it is updated in [the one after](#how-often-an-effect-updates).

**Who owns effects.** `CreateFxManager` (`0x100140c0`) builds a manager; every
agent makes one for itself (`AniMesh.dll:0x100033ba`) and so does the landscape
(`Terrain.dll:0x100172fa`). A controller reaches its agent's manager at `+0x3c`.
The manager loads an `FXID` once by `(archive, member)` and hands out a
**template** (slot `0x10`, `Effect.dll:0x10004320`); an **instance** of a template is made
on an object and an attach point under a 32-bit **key** (slot `0x14`,
`0x10004590`). A controller's key is its part's high word × 0x10000 plus the
record's id.

**The 60-byte header** (`0x10007650`, `0x10005c60`, `0x10008120`):

| off | type | field | shipped |
|---|---|---|---|
| +0 | u32 | emitter count | 0 to 81 |
| +4 | u32 | **time mode**, [below](#the-time-modes) | 0 on 131, 1 on 540, 2 on 115, 4 on 47, 5 on 46, 14–17 on 44 (*measured*) |
| +8 | f32 | **duration**, s: end = start + 1000 × it, in ms | 0 to 5 (0.75 on the hero's guns, 1.5 on impacts, 3 on the dummies' explosions) |
| +0xc | f32 | spread of a random jitter on *t* (flag 1) | |
| +0x10 | u32 | **flags**, below | explosions 0x16, rounds 0x10 |
| +0x14 | u32 | **the settings switch** the effect belongs to; off, the instance neither updates nor draws ([below](#which-effects-run-the-settings-switch)) | 18 of the 20 ids; `0x312` "Gun fire" on the hero's guns |
| +0x18 | f32×3 | random offset amplitudes (flag 8) | |
| +0x24 | f32×3 | **the tested point**, in the instance's frame: the camera's view of it decides bit 8 and flag 0x400 ([sprites](sprites.md#bit-8-and-the-tested-point)) | (0, 0, 0) on 462, (1, 0, 0) on 368, (0.5, 0, 0) on 93 |
| +0x30 | f32×3 | **scale**; the size a controller or `.exp` asks for is multiplied by it | 0.1 on the hero's muzzle effects |

**The flags** (`0x10006170`, `0x10007650`, `0x10007d10`, `0x10008120`; counts
*measured* over the 923):

| flag | effects | what it does |
|---:|---:|---|
| 0x1 | 58 | **jitter *t*** by a uniform in ±half of +0xc, before the clamp (`0x1000830e`); the spread is 0.1 on 31, 0.2 on 23, and 0 on 2 ([below](#the-jitter-flag-1-and-the-dead-flag-8)) |
| 0x2 | 403 | **delete once *t* ≥ 1** (`0x100062a6`) |
| 0x4 | 409 | **let go of the attach point**: after its first tick the instance bakes its world frame into its own and forgets the point (`0x10006324`), so an explosion stays where it went off; 402 of the 409 are time mode 1 |
| 0x8 | 57 | a random offset of ±half of +0x18, +0x1c and +0x20 (`0x100083a0`) — **0 on all 923**, so it moves nothing ([below](#the-jitter-flag-1-and-the-dead-flag-8)) |
| 0x10 | 466 | keep running when the attach point's node is hidden, flying or damaged (`0x100061ba`–`0x10006211`, [13-control](../../13-control/evidence.md#a-units-load-groups)) |
| 0x20 | 50 | ping-pong |
| 0x40 | 8 | start switched off |
| 0x80 / 0x100 | 0 / 110 | hold *t* at 0 **by night** / **by day**: while the manager's bit 0, which message 23 sets and 24 clears, is clear / set ([sprites](sprites.md#a-lamp-burns-by-night)) |
| 0x200 | — | × linear progress |
| 0x400 | 114 | **draw nothing while the tested point is hidden** (`0x10008016`): the building and robot beacon lights, `f_*light*`, `rb_*light*` |
| 0x800 | 198 | **drawn only by a draw call that passes a nonzero pass argument** (`0x10007d44`; the manager skips such a call outright when all its instances are 0x800, `0x10004061`) — which the world's two managers always are, and a unit's own only while its owner is seen ([sprites](sprites.md#which-draw-reaches-a-units-own-manager)). What it withholds is the draw, so the sprites of the beacons and the breath: the lights and the sounds among them go on in the tick |
| 0x1000 | 14 | **hand the emitters the manager's target point** every manager tick (`0x10006349`, manager slot `0x44`); a type-5 bolt takes it for its start (`0x10003070`). Exactly the 14 effects with a bolt, all bolt-only |
| 0x2000 | 1 | passed to the renderer as effect draw flag 4 (`0x1001088c`, and the same `shr 0xd` in the other three drawing classes at `0x100016c2`, `0x10002fe3`, `0x10012326`), which **holds the sprite's fog factor at 1** instead of taking it from the distance (`Terrain.dll:0x10028417` into the shader's colour call, `0x1004f841` against `0x1004bf20` — [sprites](sprites.md#how-an-effect-sprite-is-coloured)); `env_lightning` alone |
| 0x8000 | 5 | skip the attach point's second test, `IAnimation` slot 16: keep running on a damaged node (`0x100061ce`–`0x100061e2`); the five burning plants' |
| 0x10000 | 1 | **no reader**: nothing in `Effect.dll`'s own code isolates bit 16 of the word, where the same three sweeps find bits 11, 12 and 13 ([sprites](sprites.md#who-passes-the-draws-pass-argument)); `aim_tail_S` |

**Starting, ending, switching** — the manager's slots, and the controller
action that calls each ([13-control](../../13-control/evidence.md#the-section-5-record)):

- **start** (slot `0x2c`, action 10, `0x10007b00`): start = now, end = now +
  duration, time mode = the record's v5.
- **restart** (slot `0x30`, action 11, `0x10007b40`): the next update after
  *end* starts it again in the header's own mode (`0x10008134`).
- **on / off** (slots `0x3c` / `0x40`, actions 18 / 19, `0x10007a30`): off runs
  every emitter once with *t* = −1.
- **delete** (slot `0x18`, action 8).
- an instance with flag 2 **deletes itself** once *t* ≥ 1 (`0x100062a6`): every
  impact and explosion carries it.

## Effect time, from 0 to 1

Status: *read*, and *measured*.

### The time modes

**Effect time *t*** runs 0 to 1 (`0x10005c60`, 18 modes):

| mode | *t* |
|---|---|
| 0 | a value set from outside (slot `0x1c`), **0 until set** — and a start in another mode replaces it ([below](#time-mode-0-waits-for-a-start)) |
| 1 | (now − start) / (end − start): once through |
| 2 | its fractional part: looping |
| 3 | 1 − mode 1 |
| 4 | **the animation value of an owner's mesh node** (action 14), through the owner's interface `0xb`, slot 9 — [below](#time-mode-4-is-a-nodes-animation-value) |
| 5 | **|v| ÷ |limits|**: the owner's velocity, property `0x21`, over the limits record property `0x11` returns, whose `+0x18`, `+0x1c`, `+0x20` are the top speed per axis (`0x10005d56`, `0x10005d8e`). 6, 7, 8 are the same axis by axis |
| 9–12 | the same for **spin** (property `0x24` over the same record's `+0x24`, `+0x28`, `+0x2c`; `0x10005e2e`). The owner's interface `0xa` is its control system's (`AniMesh.dll:0x100032f5`): `0x24` is the spin it integrates, `+0x1d4`, z the yaw (`Control.dll:0x1000de98`), `0x21` the velocity `+0x1c8` (`0x1000dde5`), and `0x11` its frame's parameter block (`+0x46c`, `0x1000dd5c`), whose `+0x18` and `+0x24` are the frame's triples 3 and 4, the top speed and **the turn rate** ([13-control](../../13-control/evidence.md#the-212-byte-frame)) |
| 13 | 1 − the value of the **attach point** the instance hangs on (interface at `+0x24`, point id at `+0x58`, slot 3; `0x10005f06`) |
| 14 | 1 − the owner's **life fraction**, property `0x31` — its control system's total life over its total at load, `+0x590 ÷ +0x58c` (`Control.dll:0x1000df55`, [35-hud](../../35-hud/evidence/target-panel.md#total-health-the-teal-arc)) (`Effect.dll:0x10005f2d`); a tree's and a stone's as a machine's, since their agents carry a control system |
| 15 | the larger of modes 5 and 9 (`0x10005f50`) |
| 16, 17 | mode 4 that only rises (or drops to 0) / only falls (or jumps to 1): the value is kept only when it moved the right way, or when it is exactly 0 for 16 and 1 for 17, and otherwise the previous one stands (`0x10006063`, `0x10006087`, against the record's `+0x34`) |

then flag 0x200 multiplies it by mode 1, and flag 0x20 folds it
(*t* < 0.5 ? 2*t* : 2(1 − *t*)). With flag 1, *t* moves by a random amount up to
±half of +0xc before it is clamped to 0..1 (`0x1000830e`).

***Measured*, which of the eighteen the library uses**: mode 1 on 540, 0 on 131,
2 on 115, 4 on 47, **5 on 46**, **15 on 31**, **14 on 8**, 16 on 3 and 17 on 2 —
and **modes 6–13 on 0 of the 923**. So the per-axis speeds, every spin mode and
the attach point's inverse are shipped dead, and of modes 5 to 15 only three run.
Mode 5 is the rounds' engine plumes and flamer jets, mode 15 the walkers' dust
and engine glows, and **mode 14 is damage**: `aim_fire_S`, `smoke_fr_01`,
`smoke_rtr_01`, `tree_flame`, `tree_flame_06`, `tree_flame_30` and the two
`tree_flame_sound*` — a tree's or a wreck's fire runs *forward* as the thing
burns down, since *t* is 1 − its life.

### What lights a mode-14 fire

Status: *read*, and *measured*.

All eight mode-14 effects carry flag `0x40`, and they
are the only 8 of the 923 that do: a load group makes them switched off. Block entry 6 switches
them on as their owner's control system becomes critically damaged and entry 7 off as it
recovers, and that is reachable for a tree: an agent of kind 10 goes from its control tick
straight to the life update (`Control.dll:0x1000c294` → `0x1000c74a` → `0x10012a40`), which runs
entry 6 once its life is under 0.3 of its total
([13-control](../../13-control/evidence.md#critical-damage-block-entries-6-and-7)). Of the
32 controllers with an entry 6, 8 are the burning plants' — `s_tree_a_04`, `_05`, `_30`, `_31`,
`_40` to `_43`, the controllers of `s_tree_04`, `_05`, `_30`, `_31`, `_40` to `_43` — and each
switches on its `tree_flame` and its sound, ids 1 and 2. So a plant shot under three tenths of its
life catches fire at *t* above 0.7, past the 0.65 its light's window opens at, and burns on
toward 1 as it loses the rest. The 31 mode-15 effects hang on robots' and animals' chassis
([13-control](../../13-control/evidence.md#a-units-load-groups)), where
the spin is the turn of the machine; none of the 923 is in modes 9 to 13.

### Every emitter has a window

**Every emitter has a window** of *t*, a `(low, high)` pair — the first thing
each class's update compares — and does nothing outside it
([the table of types](particles.md#emitter-types)). So an
effect is a **timeline**: `hero_cannon` flashes two sprites over 0.01–0.5 and
two more over 0.51–1.

### Time mode 0 waits for a start

Status: *read*, and *measured*.

A header's time mode is only the mode an instance **starts life in**. Action 10
hands the manager's start (slot `0x2c`) the record's v4 and v5 (`Control.dll:0x10002f9d`),
and the start takes v5 as the mode, so a controller that starts an effect picks its
clock whatever the header says. An instance made and not yet started runs in the
header's mode, and in mode 0 its *t* is the value slot `0x1c` sets
(`Effect.dll:0x100047b0`, into the instance's `+0x28`) — 0 until something sets it.

**Nothing in `Control.dll` sets it** (*read*, a controlled negative): a sweep for
calls through the controller's manager (`[ebp+0x3c]`, then an indirect call within
twelve instructions) finds 22 calls at 13 slots — the start at `0x10002fad`, action
4's and action 5's slot `0x28` at `0x10002e06` and `0x10002f8a`, the switch and delete
among them — and none at `0x1c`.

**So a mode-0 effect shows what its windows hold at 0**, and the construction
sphere's three are made to show nothing. `B_Sphere_Sign`, `B_Sphere_Main`,
`B_Sphere_Start` and `B_Sphere_Start_BT` are mode 0, and all **133** of their blocks
open their windows above 0, the lowest at 0.001 (*measured*). A building's load group
makes them (action 5) and they wait there, drawn and heard not at all, until the
construction codes start them — the sign in mode 2, the ray and the dome in mode 1,
the dome again in mode 3 ([32-builder](../../32-builder/evidence.md#what-the-buildings-controller-does-with-the-codes)).
The control is a building's screens and chimneys, which nothing starts: `f_pict_13`,
`f_pict_08` and `smoke_fr_02` are mode 0 as well, and every one of their four blocks
opens its window at 0, so they run at *t* = 0 for good
([13-control](../../13-control/evidence.md#a-buildings-load-group)).

### Time mode 4 is a node's animation value

Status: *read*, and *measured*.

Action 14's v5 (`Control.dll:0x10003031`) is **a mesh node**, not a control
point. The controller adds the index of its part's first node, less one
(`AniMesh.dll` slot 14, `0x10005780`), and the manager keeps it for the
instance (slot `0x34`). Time mode 4 then asks the owner's interface `0xb` — the
`AniMesh` object itself — for slot 9 (`0x10005600`), which returns **that
node's animation value**, record `+0x114`. The value is what a channel writes
when it animates the node: the channel update (`Control.dll:0x10021c97`, and
`0x10009a7b` at load) hands `AniMesh` slot 10 (`0x10005630`) the channel's
value, wrapped or clamped and inverted by its flags, and the node plays frame
`+0x100` lerped toward `+0x104` by it.

*Measured* on the hero's turret, where all seven action-14 nodes are animated
by a channel:

| effect | node | animated by |
|---|---|---|
| `hero_cannon` | 13 `Gun02_m1o1` | channel 3, the cannon's barrel (gun component) |
| `hero_prifle` | 9 `Plz02_m1o1` | channel 8, the plasma rifle's barrel |
| `hero_redlaser` | 22 `Lz02_m1o1` | channel 22, the laser's barrel |
| `hero_cannon_sfx` | 11 `RVin_m1o1` | channel 13, a class-24 arm |
| `hero_prifle_sfx` | 7 `LVin_m1o1` | channel 16, an arm |
| `hero_redlaser_sfx` | 19 `Lz00_m1o1` | channel 19, an arm |
| `hero_missile_sfx` | 15 `Rk00_m1o1` | channel 23, an arm |

So a gun's effect **runs with its barrel's stroke**: the stroke takes the
channel 0 → 0.5 → 1 and snaps it back to 0
([29-weapons](../../29-weapons/evidence/firing.md#the-guns-takt-a-stroke-then-the-interval)), and
`hero_cannon`'s flash, light and `H_fire_cannon.wav` (at 0.01) play across it
with no start command. The `_sfx` effects are **not shot sounds**: they follow
the arms, and `H_gh_cannon.wav` plays as the cannon's arm passes 0.15. Read as
channel numbers instead, the seven name a channel on that node twice.

### The jitter, flag 1, and the dead flag 8

Status: *read*, and *measured*.

Both header randomisations draw from the module's generator ([particles](particles.md#the-generator)).

- **Flag 1** takes the header's `+0xc` as a spread, draws a uniform in ±half of
  it through `0x10002680`, adds it to *t* and then clamps to 0..1
  (`0x1000830e`–`0x10008364`), in the update past the manager's gate, so it is drawn
  anew on every pass while the effect is drawn and every 100 ms while it is not
  ([Who hands a manager its time](#who-hands-a-manager-its-time)).
  *Measured*: the flag is on **58** effects, and
  their spread is 0.1 on 31, 0.2 on 23, 0.05 on 1, 0.4 on 1 and **0 on 2** — so
  56 of the 58 really wobble. A further **137** effects carry a non-zero `+0xc`
  without the flag, where nothing reads it. The flagged set is the burning and
  smoking family — `tree_*`, `*smoke*`, `IFlame_Smoke`, `b_ruin_fire` — plus the
  beacons `SignLight`, `PointerLight` and `HelperLight`: a jitter on *t* is how
  a fire flickers and a lamp blinks unevenly.
- **Flag 8** is the same shape on the *place* rather than the time: the same
  block reads `+0x20`, `+0x1c` and `+0x18` and offsets the instance by ±half of
  each (`0x100083a0`–`0x100083d9`). It is set on **57** effects — and the triple
  at `+0x18` is `(0, 0, 0)` on **all 923**. **Nothing in the library moves by
  it.** The control is flag 1 in the same header: the same scan finds 56 of its
  58 spreads non-zero, so a zero here is the data's, not the reader's.

## How often an effect updates

**The manager ticks** on message 28 with the time in milliseconds
(`0x10003d54`), and the emitters' own clock is **seconds since the instance
started** (`0x1000846c`), which is what a phase "in seconds when negative" and a
stream's interval count. Who sends the message, with which clock, and what opens
the two 100 ms gates behind it is below.

### Who hands a manager its time

Status: *read*, and *seen*.

**One clock, for every manager.** `stdCalculateGame` runs the game object
queue's takt once a pass (`World3D.dll:0x10006bf0`). The takt reads
`timeGetTime`, adds the clock's base and takes off what was spent paused
(`0x10006c11`–`0x10006c44`), and sends that one number, in milliseconds, to every
object in the queue's registry **twice**: as `send(6, 1, clock)` (`0x10006c6f`)
and then, once the collision manager has been stepped with it (`0x10006cb8`), as
`send(6, 0x1c, clock)` (`0x10006ce1`). The second is the effect managers' tick,
and each owner hands it on with its argument untouched:

| the owner | where message `0x1c` goes |
|---|---|
| an agent: a unit, a round, a tree or a stone — and a building's, the agent it aggregates, which its own `CBuilding::SendMsg` passes the message to (*read* 2026-12-20): the building's slot 13 hands every interface-6 message, sub-code and argument untouched, to slot 13 of its agent at `+0x30` (`Terrain.dll:0x10057b30`–`0x10057b55`), and goes on to its own handler only for sub-codes 1, `0x14` and `0x80000020` ([03-terrain](../../03-terrain/evidence/water.md#a-sprite-that-goes-without-the-depth-test)) | its sub-code table (`AniMesh.dll:0x1000157d`, table `0x10001964`) sends it to its control system (`+0x158`), to `+0x15c` and to **its effect manager at `+0x174`** (`0x100015ba`–`0x100015f9`) |
| the landscape | to the manager at its `+0x7be8` (`Terrain.dll:0x1001f0b1`–`0x1001f0d2`) |
| the atmosphere | to the manager at its `+0x17c` (`Terrain.dll:0x100702ff`–`0x10070320`) |

So a volcano's smoke, a chimney's, a gun's and a round's are all handed the same
argument, the game clock, on every pass, and **nothing between the queue and a
manager divides it, scales it or skips it**: there is no slower clock for an
effect that hangs on a building or on scenery. The mission loop is not capped
([14-controls](../../14-controls/evidence.md#a-row-that-stays-down)), so a pass is a
drawn frame. A sweep for the constant does not find these: across the 21 modules
only one site loads `0x1c` into `edx` within ten instructions of a call through a
`+8` slot, `AniMesh.dll:0x1000145a` — and that one is the agent's (6, 1) arm
posting its **collision object** at `+0x170`, four bytes before the manager
(`Control.dll:0x10020010`), not the manager's tick. The three above forward the
sub-code they were handed, in a register.

**Two gates, and the draw opens both.** The manager keeps the time of its last
update and passes a tick over until **more than 100 ms** have gone by
(`Effect.dll:0x10003e5a`) — unless its flag 8 is set, which puts a deadline 50 ms
on and lets every tick up to it through (`0x10003e41`–`0x10003e58`). The
manager's own draw sets flag 8 once it is past its first test — a pass argument,
or a live instance without `0x800` (`0x10004061`, `0x1000408d`) — and an update
clears it (`0x10003e74`). An instance has the same pair: 100 ms since its last update
(`0x100081a7`), or a deadline 50 ms on from its flag `0x40` (`0x1000817e`), which
its constructor sets (`0x10007502`) and its draw sets again whenever it is called
with a pass argument, or with the eye inside its sounds' sphere (`0x10007de5`),
and once more when its level lets it draw (`0x10007e8e`).

**So an effect that is being drawn updates on every pass, and one that is not,
every 100 ms.** Either way an emitter is handed elapsed seconds, so the gate changes how finely an
effect moves and not how fast: a stream catches up on what it missed
([beams](beams.md#when-a-stream-lets-a-puff-go)).

**Every pass, at any frame rate** (*read*). The update does not wait for the
deadline to come round: finding flag `0x40` set, it puts the deadline 50 ms on
from **now** (`0x1000817e`–`0x1000818b`, the 50 at `0x1001e4e8`), clears the flag
(`0x10008198`) and then asks whether now is before it (`0x1000818e`–`0x100081a5`),
which it always is; past the deadline it asks whether the 100 at `0x1001e4e4` have
gone by since the last update that went through (`0x100081a7`–`0x100081bc`), and the
one that does stamps itself as that last (`0x100081d5`). The manager's own gate is
the same shape (`0x10003e41`–`0x10003e6b`), except that it wants **more** than 100.
So the pass after a draw always updates, however long the frame took, and an effect
that leaves the view keeps the pace for 50 ms more and then falls to the 100. The
draw raises the flag before it asks the sphere, the planes or the level for anything
when it is handed a pass argument, and when it is not, while the eye stands inside the
sounds' sphere — each playing sound's place out to its far distance, written by the
sound's update (`0x1001314a`–`0x10013157`) and tested at `0x10007dd0`–`0x10007de5` — and
then once more as the level lets it draw (`0x10007e8e`). An effect of lights alone, whose
sphere has no radius, is drawn by nothing, but in one of the world's managers or a seen
unit's it is handed the pass, and updates every pass all the same.

*Seen*: "Let's Play - Parkan: Iron Strategy, Part 5" (PfAg6zSe-yM), 19:26.5 —
over fourteen consecutive frames at 60 a second a puff of a volcano's flame
moves on in every one, where an update every 100 ms would hold it for six.

### The clock is the machine's uptime, in a single

Status: *read*, *measured* and *seen*.

The number the queue sends is `timeGetTime`'s, the milliseconds since Windows started, less what was
spent paused. A game that begins sets the paused total to 0 (`World3D.dll:0x1000525e`), only a network
session writes the base ([10-sky](../../10-sky/README.md#what-isnt-known)), and a load puts the clock back to what it
was as the game was saved (`0x10009e4e`–`0x10009e6b`). So an effect manager is handed the machine's
**uptime**, and it keeps it as a **single**: `fild` of the whole number, `fstp` to its `+0x38`
(`Effect.dll:0x10003d68`–`0x10003d6e`). The instance's start is a copy of that (`0x100045d1`,
`0x10007499`), and its emitters' clock the difference of the two (`0x1000846c`).

A single holds every whole number up to 2²⁴ and no further. So the clock of every effect goes by steps
that grow with the time the machine has been on (*derived*):

| on for | the clock's step |
|---|---:|
| under 4.66 h | 1 ms |
| to 9.3 h | 2 ms |
| to 18.6 h | 4 ms |
| to 37.3 h | 8 ms |
| to 3.1 days | 16 ms |
| to 6.2 days | 32 ms |
| to 12.4 days | 64 ms |

The time between two frames is a whole number of steps, one number or the next: at a refresh of 16.68 ms and
a step of 8, 16 ms on eleven frames and 24 on the twelfth. An effect that moves evenly hops. What takes
its time as a difference of whole numbers does not: the snow (`Terrain.dll:0x100735a8`) and the timer a
briefing's camera flies by (`services.dll:0x100058cc`), which goes by 16, 17 and 18 ms a frame
([21-briefing](../../21-briefing/evidence.md#against-the-recording), "The game's own clock").

**Two recordings show it, and not alike** (*measured* 2026-12-27), by how far a thing of the effects' moves
from one frame to the next at 60 frames a second:

- **"Let's Play - Parkan: Iron Strategy, Part 7"** (SClHxo5ydjQ), 0:44.0 to 0:46.4, the volcano's plume in C03
  M03's briefing, its shift up the picture found by least squares in five sets of windows and taken over the
  running median. Of 144 frames **ten go 1.28 to 1.55 times as far as the rest, 1.41 on average**, the rest
  staying at 0.99 ± 0.08, and they come 23, 10, 14, 10, 13, 12, 13, 23 and 9 frames apart. Two more, at 1.19 and
  1.20, stand in the two gaps of 23. A step of 8 ms wants 1.5, every 11.8 frames. **The machine had been on
  for 18.6 to 37.3 hours.**
- **"Part 6"** (-yNnsqudMzw), 15:29.8 to 15:31.2, the sparks that rise about a construction ray, 43 of them
  followed in the factory page's glass, seven to a frame. Of 70 frames 45 go 0.959 ± 0.030 of the even pace and
  25 go 1.073 ± 0.022: 16 ms and 18 of 16.68 are 0.959 and 1.079. Five are between 1.00 and 1.04, where the
  17 of a clock of 1 ms would put two in three, and none goes by 24. **A step of 2 ms, a clock at 4.7 to 9.3
  hours.**
- *The control for the plume*: the same kind of plume in the same player's "Part 5" (PfAg6zSe-yM), 1:22.0 to
  1:25.8, by the same windows. Of 229 frames one goes past 1.28, and the next stands still.
- **The hero's feet agree with both** (*measured* 2026-12-28): his machine adds up its steps on the same clock in a
  single, and his running cycle is heard at 384.9 ms in Part 7 and at 400.1 in Part 6, where 8 ms makes it 384 and
  2 ms 400. By them, by his legs on his own panel and by his guns every recording's clock is known: 1 ms or less in
  Parts 9 and 10, 2 in Part 5, Part 6 and five of the seven older ones, 4 in Parts 1 to 4 and 4.5, 8 in
  Parts 7 and 8 and
  *Outflanking Maneuver*, and 8 or more in Part 6.5 and *Unstable Equilibrium*
  ([24-motion](../../24-motion/evidence/states.md#the-state-clock-is-a-single)).

**openparkan** counts the uptime from 0, a machine just switched on, or from `--uptime HOURS`, and takes a
stream's stamps off that clock as a single. What an effect *draws* goes on the play's own clock, so nothing hops.
Its machines, guns and rounds add up their steps on that clock too.

## Which effects run: the settings switch

Status: *read*, and *measured*.

Header +0x14 is a **settings id**. `Effect.dll` registers a settings page with
the game's settings (`InitializeSettings`, `0x10014090`, id `0x14`) whose
switches are named by the DLL's own string table under the very same ids
(`0x1000e9c0`); an instance whose switch is off neither updates nor draws
(`0x1000ec40` returns table[id & 0xff], `0x10007d59`, `0x1000825e`). The high
byte is the group the switch is listed under:

| group | switches |
|---|---|
| 0 | `0x000` Dust, `0x001` Smoke, `0x002` Engine fire, `0x003` Explode, `0x004` Shield, `0x005` Lights |
| 1 | `0x106` Dust, `0x107` Smoke, `0x108` Explode, `0x109` Shield, `0x10a` Lights, `0x10f` Lights |
| 2 | `0x20b` Smoke, `0x20c` Engine fire, `0x20d` Explode, `0x20e` Gun fire |
| 3 | `0x310` Smoke, `0x311` Explode, `0x312` Gun fire, `0x313` Lights |

Each group also carries a "LOD distribution" and a "High quality LOD" name
(`0x?f0`, `0x?f1`), and **those two names are the group's two floats**: the
page's getter answers `0x?f0` with `page + group × 4 + 0x1084` and `0x?f1` with
`page + group × 4 + 0x1294` (`0x1000daf8`, `0x1000dad6`), taking the group from
the id's high byte exactly as the switch table takes the switch from its low
byte. A group is therefore a **detail class**, not a category: the four carry the
same switch names over and over, and what differs between them is the pair of
numbers below.

**What the two floats do** (*read*). One call reads them (`0x1000ec50`, a method
of the page taking a settings id): it draws a 16-bit random number, scales it by
`distribution[group] / 65536` and subtracts `highQuality[group]`. A burst
(`0x100011d5`) and a stream (`0x10011d5d`) call it **once for each particle** as
it is made, and keep the answer for it — a burst in its array at `+0x2c`, a
stream at `+0x38`. It is the particle's **detail number**: the draw compares the
instance's level with it and passes the particle over while the level is the
larger (`0x100015eb`–`0x10001612` in a burst's draw, `0x100120cc`–`0x100120ea`
in a stream's), so the two floats set how many of an effect's particles each
level keeps ([particles](particles.md#an-instances-level)).

**A stream keeps a second number for each particle, and it is not this one.** Its
`+0x2c` holds what is drawn at `0x10011d84`, which its material's phase takes in
place of `age^(+32)` where +32 is negative (`0x10012125`,
[particles](particles.md#a-phase-is-where-its-materials-animation-stands)). The
exponents of position and size, 21426 in all, are never negative. What the draw
compares the detail number with is the level, the draw context's `+0x60`.

**The page's `+0x14a4`** is set by all three presets — 1000 for preset 3, 250 for
preset 2, 50 for preset 1 (`0x1000e865`, `0x1000e8fe`, `0x1000e997`) — and
**nothing reads it**. The control is the same sweep over every access to the
page's fields, which finds both the writes and the reads of `+0x1084` and
`+0x1294` beside it.

**The presets.** The page's slot 8 (`0x1000e7c0`) sets all twenty at once:
presets 1 and 2 turn every switch on; preset 3 turns off the dust and smoke of
group 0, the dust, smoke and lights of group 1, the smoke and engine fire of
group 2 and the smoke of group 3. `iron3d.dll` reads `Iron_3D.ini`'s
`RENDER_QUALITY` and asks every page for preset 3, 2 or 1 for the values 0, 1
and 2 (`0x100616f0`, through `World3D.dll:0x1000a600`); the page itself starts
on preset 1. Each preset writes the four groups' floats as well:

| preset | `RENDER_QUALITY` | LOD distribution, by group | High quality LOD | `+0x14a4` |
|---|---|---|---|---|
| 1 | 2 | 3, 3, 3.5, 5.5 | 0, 0, −2, −3 | 50 |
| 2 | 1 | 1.5, 1.5, 1.75, 2.75 | 0, 0, −2, −3 | 250 |
| 3 | 0 | 3, 3, 3.5, 5.5 | 0, 0, −2, −3 | 1000 |

so at the install's `RENDER_QUALITY=2` a particle of a group-0 or group-1 effect
draws its number from 0 to 3, one of group 2 from 2 to 5.5 and one of group 3
from 3 to 8.5 — and lowering the quality to 1 halves the spread without moving
the floor.

*Measured*: **every one of the 923 effects names one of the twenty** — 18 of
them in use, `0x311` "Explode" on 237 and `0x5` "Lights" on 120 — and the
install's `RENDER_QUALITY=2` leaves them all on. The hero's guns are `0x312`
"Gun fire". `hero_helm_light` is `0x107` "Smoke", so a switch's name is the
artists' filing rather than a rule. By group the 923 fall **282, 146, 144 and
351**, so every group is in use.

## What an explosion plays

Status: *read*, and *measured*.

### `.exp` — what an explosion sets off

144 members across five archives — 119 in `weapon.rlb`, then `animals.rlb`
(12), `system.rlb` (8), `static.rlb` (4) and `turrets.rlb` (1). An `.exp` is
**what a hit does**, and every one is 792 bytes:

```
int32    kind        1 nothing, 2 a direct hit, 3 an area blast (Control.dll:0x1000ebc0)
float32  damage      0 to 800,000
float32  radius      1 to 80: metres on a round, else a multiple of the node's bounding radius
float32  1.0
float32  1.0
int32    placement   7 on 63 records -- at the point of impact; 0 on 81
12 x     char[32] archive, char[32] member   slot 0 the effect; 1-11 by surface struck
```

The names fill 1 slot or all 12 (and none on two). On the 50 full records,
slots 1–11 carry the surface in one order — `sn st gr sw ic mt gr wt al an
sh`, 550 of 550, the flame family's catch-all `mn` standing in for 32 — and
690 of the 692 names are real `FXID` members. **Slot *s* + 1 is the effect for
ground surface *s***, the class byte of the material struck: `wt` is water
(class 7), `mt` the machine and building skins (5), `gr` the grass classes 2
and 6, `sh` the shields (10). See [What an explosion plays](#what-an-explosion-plays).

**The first word is a kind and not a count** ([26-damage](../../26-damage/)). It
matches the number of filled slots on only 26 of the 144, and the names past that
number are the surface slots.
The **radius** follows the size letter in the record's own name on six of the 144 and no
others (*measured*): `explode_frt_l` 2, `explode_frt_m` 3, `explode_frt_b` 4, and the same
for `explode_rbr_*`, the building's and the robot's part explosions, where it is a multiple of
the exploding node's bounding radius. The two dummies' `explode_aim_S` and `explode_aim_L`,
the only other names that end in a size, have 5.5 and 15. The rest:

| records | radius |
|---|---|
| `explode_tree`, `_tree_30`, `_leaf` and `_stone` | 2 |
| the 12 `selfexp_anl_*` of the animals | 1 to 30: 10 to 30 but for the first animal's 2 and 1 |
| 54 rounds of kind 2 | 1 |
| the 63 blasts of `weapon.rlb`, kind 3 | 2 to 80; a size letter does not fix it (`br_l_01` 2, `bm_l_01` 6) |
| `bm_self_exp`, `br_self_exp` | 2 |
| `explode_rbr_bomb`, in `turrets.rlb`, kind 3 | 75 |

### The chain, end to end

A mesh node carries a durability and an explosion in its
[`.ndp`](../../07-objects/); the explosion names effects; an effect names
materials; a material names a texture. All of it holds:

**2189 of the 2203** `.ndp` explosion references walk the whole way to an
effect whose every material resolves. The 14 that do not are the references
to `exp_t_sn_mis` and its neighbours.

### The slot, the place and the size

A node's damage stage plays its `.exp` (`Control.dll:0x10011220`):

1. **The surface.** It takes the exploding object's contact record. With a
   world face it asks the face's owner for its material manager and reads the
   face material's class byte (`Control.dll:0x100114fd`), the same query as the
   ground contact ([24-motion.md](../../24-motion)).
   A record with no face gives **10** (`0x1001150b`); no record, or an owner
   with no manager, leaves it unset. A round a bubble stops writes such a
   record, the object, node −2 and the sector (`0x1000d23f`–`0x1000d283`), so
   it plays slot 11, whose effect throws `NE_Plzm02_W`'s white stars on all 50
   `.exp` that name one ([10-sky](../../10-sky/evidence/weather.md#the-stars-are-a-round-a-bubble-stopped)).
   So does a round that has met nothing (below).
2. **The slot.** Surface 0..10 plays slot surface + 1; unset, or a slot that
   does not load, plays **slot 0** (`Control.dll:0x100117d0`, `0x100117f7`).
3. **Where.** At the node's bounding-sphere centre, with its axis picked by the
   placement word (`Control.dll:0x100115e3`): 0 the node's second axis, 1 and 2
   its first, 3 its third, 4–6 the object's axes, **7 the struck face's
   vector** (the face's `+8`), or the contact's own vector when it has no face
   — that this is the impact normal is a *guess*.
4. **How big.** Scale = the `.exp` radius on a round (agent kind 9), the radius
   × the node's bounding radius on anything else (`Control.dll:0x10011749`).

### A round that struck nothing plays slot 11

**A round that struck nothing has a record too** (*read* 2026-12-23), so one a
blast takes in the air plays slot 11. A round's collision object, and that of
nothing else but kind 4, is made with a contact record (`Control.dll:0x1001f335`–
`0x1001f346`, `0x1001f3a0`), and it is filled at once from a static of object 0,
node −2 and three words of −1 (`0x1001f3ae`, written by `0x1001fa80`), its
distance the largest float and its vector (0, 0, 1) (`0x1001fdc0`). Every collision pass
puts the same values back into the record of each of its members before it sweeps one
(`0x1001c077`–`0x1001c10f`, from `0x1001c9d0`'s and `0x1001cd10`'s). The damage stage asks the
collision object for the record (its slot 7, `0x1001fe30`), and one whose object is 0 takes the
branch of a record with no face (`0x1001147e`–`0x10011481` → `0x1001150b`): surface 10, and the
record's own vector. Slot 0 by way of *no record* (`0x1001146e`) is left to what is not a round.
- **Taken by a blast.** Slot 8 deals the blast to the round's nodes, node 0's death sends the
  collision object message `0x15` with 7 (`0x100110ee`), which takes it off its manager's list
  and touches nothing in the record (`0x1001fea0`, `0x1001c410`), and the stage runs from the
  same walk (`0x1001110f`, `0x1000edce`). A blast is dealt in a queue walk, not inside a collision
  pass, so the record is as the pass left it: object 0. *Measured* over the 66 rounds
  (`bm_b_02`'s `.ndp` is not in the archive): node 0's `.exp` names a slot 11 on **50**, among
  them every bullet, howitzer, flamer, laser, rocket and taser round, so they throw the shield's
  stars and what else their `sh` effect holds; on **11** it names slot 0 alone, which plays (the
  monsters' `ba_a_02`–`05`, `ba_a_all`, `ba_m_04`, `ba_m_05`, `bp_b_02` and `bp_b_03`, and the
  winged missiles `bm_b_04` and `bm_m_04`); on 2, `ba_b_04` and `ba_b_05`, it names nothing; and
  the 3 builder beams have no `.exp`. Under placement 7, all but the two winged missiles', the
  effect stands on end, its axis (0, 0, 1), whatever way the round flew.
- **Out of range**, *the control*: action 27 runs the same stage on the same record (`0x1000332d`),
  and what it names on the 58 rounds that run it as their range ends, 54 of placement 0 and 4 of
  placement 7, **always** leaves slot 11 empty, where 50 of the 63 rounds' own fill it. So every
  one falls back to its slot 0 (`0x100117f2`), and a round that runs out is a puff and no stars.

openparkan plays slot 11 for a round a blast takes, on end, and slot 0 at a range's end
(`a_round_a_blast_takes_in_the_air_plays_its_explosions_shield_slot_on_end`: the hero's missile
taken by another's 7 m plays `exp_Hsh_mis`; its plasma out of range `pls_h_end`, along its flight).

### What a unit and a building answer for their material

**A unit answers for its material** (*read*). A round's contact record keeps
the object, node, batch and triangle it struck; a contact with an object id
and no −1 among them goes to `CWorld::GetWorldFace` (`Control.dll:0x1001147e`,
`Terrain.dll:0x10024d70`). That asks the struck object for its geometry,
interface `0x18` — on a unit its `AniMesh` (`AniMesh.dll:0x10006e50`) — whose
slot 3 gives the triangle's record, with the **material id** at `+0x34`: the
node's wear base ORed with the struck batch's material byte
(`AniMesh.dll:0x100135c8`). The damage stage then asks the object for interface
`0xd`, and **a unit has one**: its loader keeps the material manager it loads
for its own model at `+0x14c` and files it in its interface table under `0xd`
(`AniMesh.dll:0x100032a4`, `0x1000358f`), which both its `QueryInterface`s
serve (`0x10001320` when the agent has no outer object; `0x100012d0` always).
Units have no outer object — `World3D.dll`'s loader passes 0
(`0x10007bc8`); only a `CBuilding` aggregates its agent. So a hit on a unit
plays the slot of the **struck batch's material class**.

*Measured*: the 1150 wear materials of the 63 `BTLU` units are class 5 on 992,
unset on 92 (slot 0), 6 on 30, 8 on 25, 9 on 8, 10 on 2 and 1 on 1; the Mission
01 dummies `r_h_01`, `r_h_03` and the hero's `r_h_02` are class 5 throughout,
so a hit on them plays the **`mt`** effect (slot 6).

**A building answers the same way** (*read*). Its agent's `QueryInterface` is the
delegating one: with an outer object set, every id but `0x15` is forwarded to that
outer object (`AniMesh.dll:0x10001320`). The outer object is the `CBuilding`, whose
own `QueryInterface` (`Terrain.dll:0x10057d50`) hands the query to its inner
interface at `+8` (`0x10057c20`), and **that one answers only five ids** — 0, 6,
`0x11`, `0x17` and `0x18`, through a byte table at `0x10057d2b` over a jump table at
`0x10057d13`. Everything else, `0xd` among them, falls to the default case, which
forwards it to the object at the inner interface's `+0x2c` (`0x10057cf6`) — **the
agent it aggregates**, whose non-delegating query then serves it out of the agent's
own table (`AniMesh.dll:0x100012d0`, at `+0x68` of the interface sub-object rather
than `+0x198` of the agent). So the loop closes on the same material manager a
unit's query reaches, and **a strike on a building plays the slot of the struck
batch's material class, exactly as on a unit**.

*Measured* over `fortif.rlb`: its **34** building models carry **1034** wear
materials — class 5 on **898**, unset on **92**, 8 on **25**, 6 on **18** and 10 on
**1**. So 898 of a building's skins play slot 6, **`mt`**; the 92 unset ones fall to
slot 0; the 25 class-8 skins, the main teleports' `B_MTP_*`, play slot 9 `al`; the
18 foliage ones slot 7; and one skin slot 11 `sh`. A hit on a building is the same
sparks-on-metal a hit on a bot is, except on a teleport's ring and a bunker's
greenery.

**A node's wear base is the wear list, not an offset into it** (*read*). The
material id `GetWorldFace` returns is `[node's mesh + 0x10] | batch material byte`
(`AniMesh.dll:0x100135c8`, and the same OR at `0x100135a0` and `0x100135b7` for the
two neighbouring fields). That `+0x10` is written from an argument **shifted 16 up**
(`0x1000a726`: `shl eax, 0x10`, then passed into the level's record at
`0x100123e0`), and the manager splits an id back the same way — `id >> 16` picks the
list it holds and `id & 0xffff` indexes into that list (`World3D.dll:0x10003697` and `0x100036a4`,
`0x100036ee`; the same split in `GetMaterialPhase` and in the lightmap fetch
[07-objects](../../07-objects/evidence/materials.md#how-a-lightmapped-batch-is-drawn)).
So the base has a zero low word by construction, the OR only writes the byte into
it, and **the batch's material byte alone indexes the model's own wear** — which is
what the drawing does and what this project's reader already did.

### Which surface each slot is

*Measured*, which surface each slot is — the material classes carry the tags'
names:

| slot | tag | class | its materials |
|---:|---|---:|---|
| 1 | `sn` | 0 | `L08`, `L09` |
| 2 | `st` | 1 | `STONE00/01`, `B_FOUND`, `L02`… (the commonest ground) |
| 3 | `gr` | 2 | `L00`, `L01`, `L19`, `L20`, `L28`, `L32`, `L40` |
| 4 | `sw` | 3 | `L23`, `L26` |
| 5 | `ic` | 4 | `L18`, `L27`, `NE_GIBS_ICE` |
| 6 | `mt` | 5 | 342 machine and building skins |
| 7 | `gr` | 6 | trees, bark, grass, leaves |
| 8 | `wt` | 7 | `WATER`, `WATER_M` |
| 9 | `al` | 8 | `B_MTP_*`, the main teleports |
| 10 | `an` | 9 | `BIRD_*`, `R_PG9` |
| 11 | `sh` | 10 | `NE_SHIELD2/3`, `NE_MASLO` |

Read one slot either way, none of the seven name witnesses agrees.

## Mission 01's effects

Status: *measured*.

- **The hero's turret** (`o_tur_ht_02`) binds nine effects at load on
  control-point triples: `hero_cannon` (11, 12, 13), `hero_prifle` (15, 16, 17),
  `hero_redlaser` (4, 5, 6), `hero_helm_light`, `hero_breath` and four `_sfx`
  sounds; action 14 times the three guns' effects from their barrel nodes 13,
  9 and 22 and the sounds from the arm nodes 11, 7, 19 and 15. All seven are
  time mode 4, so they play as those nodes' channels run: the guns' effects
  through each barrel stroke, the `_sfx` as the arms unfold
  ([above](#time-mode-4-is-a-nodes-animation-value)).
- **The rounds** carry their flight effects: `hero_cannon_bullet`
  (a sprite and two glows), `hero_laser_bullet` (two type-5 bolts from the
  muzzle, riding on the hero's body, to the round, run over 0.75 s once it
  stops), `hero_prifle_bulletA/B`, and the
  missile's engine, smoke and launch.
- **A hit.** Each round's node explodes through its `.ndp` `.exp`: `bb_h_01`,
  `bl_h_01`, `bp_h_01` kind 2 and `bm_h_01` kind 3, all with placement 7 and
  eleven surface slots (`exp_H??_bul`, `_las`, `_pls`, `_mis`). The dummies'
  and hero's skins are all class 5, and a unit answers for its material, so a
  hit on them is the **`mt`** effect.
- **Every switch is on**: the hero's guns are `0x312` "Gun fire", and the
  install's `RENDER_QUALITY=2` picks preset 1.
- **Range end** plays `bb_h_01_end`, `bl_h_01_end`, `pls_h_end` or the missile's
  own blast `exp_m_mis` in the air (slot 0, their `.exp` naming no slot 11).
- **The dummies** explode with `explode_aim_S` (`r_h_01`, radius 5.5) and
  `explode_aim_L` (`r_h_03`, 15), kind 1: `aim_exp_S/L`, 3 s, two fire bursts,
  two sprites, smoke, a sound and a light.
