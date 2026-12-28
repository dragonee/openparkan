# Effects: `effects.rlb` and the `.exp` explosions

Two small formats that together say what happens when something is destroyed.
They are the animated half of the renderer, and nothing in a static scene
draws them — what they give you is the whole graph, from a mesh node's damage
record through to the sprites and sounds it sets off.

Everything below is re-derived by `uv run openparkan verify`.

## `.exp` — what an explosion sets off

144 members across five archives — 119 in `weapon.rlb`, then `animals.rlb`
(12), `system.rlb` (8), `static.rlb` (4) and `turrets.rlb` (1). An `.exp` is
**what a hit does**, and every one is 792 bytes:

```
int32    kind        1 nothing, 2 a direct hit, 3 an area blast (Control.dll:0x1000ebc0)
float32  damage      0 to 800,000
float32  radius      2 on every _l, 3 on every _m, 4 on every _b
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
and 6, `sh` the shields (10). See [What an explosion plays](#what-an-explosion-plays--read-and-measured).

**This page read the first word as a count until the damage code was read**
([26-damage.md](26-damage.md)). It matches the filled slots on only 26 of the
144, and the "stale names past the count" it explained are the surface slots.
The **radius** tracks the size suffix in the record's own name across every
family: `explode_frt_l` 2, `explode_frt_m` 3, `explode_frt_b` 4, and the same
for `explode_rbr_*` — a multiple of the exploding node's bounding radius.

## `FXID` — one effect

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

That table walks **all 923 effects to the byte**, 4737 emitters in total.

It was arrived at twice. First it was fitted from the data: 338 records have a
resource pair in every block, which pins those lengths directly, and the rest
fell to a search for the table that walks the most records — 922 of 923 at the
first pass, then all 923 once type 4 was corrected from 200 to 204. The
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
point](#bit-8-and-the-tested-point--read-and-measured).

Types 7 and 10 allocate the same 0x48-byte object and install different
vtables, so they are sibling classes rather than unrelated ones.

## Inside a block

The sound emitter was the first one read off the data. Type 2 keeps a **near and far audible
distance** as two `float32` at +64 and +68: the first is never greater than
the second on any of the 517 blocks, and the pairs are exactly what a 3D sound
wants — (3, 40) on 160 of them, (10, 100) on 120, then (3, 50), (10, 80),
(15, 300). `aim_exp_L`'s explosion is audible from 20 to 200 units. Two more
`float32` at +8 and +12 sit in 0..1, most often (0.0, 0.1), and +72 is 1.0 on
516 of the 517.

## Which floats are live

The other nine types keep only a pointer to their block — at `this+0x18` for
most of them, `+0x1c` for type 1, `+0x24` for the sound — so the fields that
matter are whatever each class's own virtual methods load through that
pointer. That set can be recovered: walk the class's vtable, taint the
register the block pointer lands in, and record every `fld` off it.

**181 of the 441 four-byte slots across the ten block types are loaded as a
float straight off the block pointer.** That is a **lower bound** on what is
live, not the whole of it. Reading the classes' code for this page found two
kinds of load the walk cannot see: a field **copied as a dword** before it is
used (type 1's start colour and position, the start of a particle's fade, a
bolt's sprite count), and a field read **through a pointer into the block** —
the per-axis exponent triples of types 3, 4 and 9 at +64..+72 and +124..+132
(`add esi, 0x40` and `add ebx, 0x7c` at `0x100106f6`, `0x10010784`), and type
8's at +124..+132 and +172..+180 (`0x10012185`). Of the 122 slots outside the
map, 103 hold a sane float on every block, though many of those are simply
zero throughout; see [the emitter types](#emitter-types--read-and-measured)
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
pointer to the block, at `+0xfc` (`0x100108f9`), which an earlier walk did not
follow. Type 1 also reads `+8` and `+12`, its window, and `+120`, its range
jitter (`0x1000fa9a`), in an update the first sweep did not decode
(`0x1000f6e0`); the map missed `+120` until the light was read.

One field was identified by its shape before the code named it: **types 1 and
2 keep a unit vector at `+52`** — unit length on 597 of 618 and 517 of 517
blocks, and exactly `(1, 0, 0)` on 542 and 517 of them. A direction with a +X
default; on the light it is the end of the light's direction (below). The
drawing types keep something else there: on type 8 not one block of 237 is
unit length, and all 237 are zero, the high end of a channel that moves nothing
([below](#bolts-streams-and-fades--read-and-measured), "A stream has a third channel").

Type 3's `+40..+48` and `+52..+60` are a component-wise (low, high) pair of
`float32[3]` on 1427 of 1545 blocks, which is the shape a particle spread
takes — and the engine reads exactly those six, which is the data and the code
agreeing without either being derived from the other. Types 7 and 10 read a
`float32[3]` at `+56`, `+80`, `+104` and `+128`, in their own methods rather
than through a helper: those are the second and fourth triple of each of their
two channels, 12 bytes apart throughout
([below](#a-channel-is-a-low-high-jitter-exponent-run--read-and-measured)).

**None of that names a field.** It says which of the 30 to 60 floats in a
block are live, which classes share a layout, and which two hold a direction.
The types' own code names the light, the bolt, the stream's rate and the
fades — see [the emitter types](#emitter-types--read-and-measured); the runs of
four triples that place and size what a type draws are
[below](#a-channel-is-a-low-high-jitter-exponent-run--read-and-measured), and
most of the rest is still open.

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

## A third witness to the read map, and what shape the floats have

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

### The motif is a component-wise (low, high) triple

Type 3's `+40..+48` against `+52..+60` was the first one found, and it is not
special. Searching every type for a pair of disjoint triples that is ordered
on nearly every block **and identical on a good share of them** — an emitter
that does not randomise a quantity writes the same value twice — turns up the
same shape elsewhere. The two strongest are in type 10: `+80..+88` against
`+128..+136`, ordered on 154 of 160 blocks and *identical* on 154, and
`+92..+100` against `+104..+112`, ordered on all 160 and identical on 158.
Type 4's `+100..+108` against `+112..+120` is ordered on all 202.

Where several triples happen to be ordered the partner is ambiguous, so this
is a motif rather than a field list. It says what the block *is*: a parameter
sheet of randomised ranges.

### Two handles followed, one of them dead

`Effect.dll` imports three things that would name a value if a float reached
them — `ngiGetClocks`, `ngiGetSinCos` and `g_FastProc`'s matrix routines.

**The clock is a dead end.** All 13 of its call sites are the same three
instructions — `call ngiGetClocks; mov [state], eax; ret` — seeding a
pseudo-random generator, one per translation unit
([below](#the-generator--read-and-measured)). Nothing in the DLL compares a block
float against elapsed time, so a lifetime cannot be found that way.

**`ngiGetSinCos` is called from exactly one place**, at `0x1000c293`, and that
routine is the emitter's **random direction**: it draws from the generator,
scales the integer by 1/65536, offsets it, feeds the result to sin/cos, scales
a vector by three separate factors and hands it to `g_FastProc`'s transform
with a matrix at the object's `+0xc0`. So the engine's emitters do randomise a
direction within a spread, and the values that shape it pass through here —
but the routine takes them as arguments rather than reading the block itself,
so the offsets are one call further out.

## The chain, end to end

A mesh node carries a durability and an explosion in its
[`.ndp`](07-objects.md); the explosion names effects; an effect names
materials; a material names a texture. All of it holds:

**2189 of the 2203** `.ndp` explosion references walk the whole way to an
effect whose every material resolves. The 14 that do not are the references
to `exp_t_sn_mis` and its neighbours.

## How an effect runs — *read*

**Who owns effects.** `CreateFxManager` (`0x100140c0`) builds a manager; every
agent makes one for itself (`AniMesh.dll:0x100033ba`) and so does the landscape
(`Terrain.dll:0x100172fa`). A controller reaches its agent's manager at `+0x3c`.
The manager loads an `FXID` once by `(archive, member)` and hands out a
**template** (slot `0x10`, `0x10004320`); an **instance** of a template is made
on an object and an attach point under a 32-bit **key** (slot `0x14`,
`0x10004590`). A controller's key is its part's high word × 0x10000 plus the
record's id.

**The 60-byte header** (`0x10007650`, `0x10005c60`, `0x10008120`):

| off | type | field | shipped |
|---|---|---|---|
| +0 | u32 | emitter count | 0 to 81 |
| +4 | u32 | **time mode**, below | 0 on 131, 1 on 540, 2 on 115, 4 on 47, 5 on 46, 14–17 on 44 (*measured*) |
| +8 | f32 | **duration**, s: end = start + 1000 × it, in ms | 0 to 5 (0.75 on the hero's guns, 1.5 on impacts, 3 on the dummies' explosions) |
| +0xc | f32 | spread of a random jitter on *t* (flag 1) | |
| +0x10 | u32 | **flags**, below | explosions 0x16, rounds 0x10 |
| +0x14 | u32 | **the settings switch** the effect belongs to; off, the instance neither updates nor draws ([below](#which-effects-run-the-settings-switch--read-and-measured)) | 18 of the 20 ids; `0x312` "Gun fire" on the hero's guns |
| +0x18 | f32×3 | random offset amplitudes (flag 8) | |
| +0x24 | f32×3 | **the tested point**, in the instance's frame: the camera's view of it decides bit 8 and flag 0x400 ([below](#bit-8-and-the-tested-point--read-and-measured)) | (0, 0, 0) on 462, (1, 0, 0) on 368, (0.5, 0, 0) on 93 |
| +0x30 | f32×3 | **scale**; the size a controller or `.exp` asks for is multiplied by it | 0.1 on the hero's muzzle effects |

**The flags** (`0x10006170`, `0x10007650`, `0x10007d10`, `0x10008120`; counts
*measured* over the 923):

| flag | effects | what it does |
|---:|---:|---|
| 0x1 | 58 | **jitter *t*** by a uniform in ±half of +0xc, before the clamp (`0x1000830e`); the spread is 0.1 on 31, 0.2 on 23, and 0 on 2 ([below](#the-jitter-flag-1-and-the-dead-flag-8--read-and-measured)) |
| 0x2 | 403 | **delete once *t* ≥ 1** (`0x100062a6`) |
| 0x4 | 409 | **let go of the attach point**: after its first tick the instance bakes its world frame into its own and forgets the point (`0x10006324`), so an explosion stays where it went off; 402 of the 409 are time mode 1 |
| 0x8 | 57 | a random offset of ±half of +0x18, +0x1c and +0x20 (`0x100083a0`) — **0 on all 923**, so it moves nothing ([below](#the-jitter-flag-1-and-the-dead-flag-8--read-and-measured)) |
| 0x10 | 466 | keep running when the attach point's node is hidden, flying or damaged (`0x100061ba`–`0x10006211`, [13-control.md](13-control.md#a-units-load-groups--read-measured-and-seen)) |
| 0x20 | 50 | ping-pong |
| 0x40 | 8 | start switched off |
| 0x80 / 0x100 | 0 / 110 | hold *t* at 0 **by night** / **by day**: while the manager's bit 0, which message 23 sets and 24 clears, is clear / set ([below](#a-lamp-burns-by-night--read-measured-and-seen)) |
| 0x200 | — | × linear progress |
| 0x400 | 114 | **draw nothing while the tested point is hidden** (`0x10008016`): the building and robot beacon lights, `f_*light*`, `rb_*light*` |
| 0x800 | 198 | **drawn only by a draw call that passes a nonzero pass argument** (`0x10007d44`; the manager skips such a call outright when all its instances are 0x800, `0x10004061`) — which the world's two managers always are, and a unit's own only while its owner is seen ([below](#which-draw-reaches-a-units-own-manager--read-and-measured)). What it withholds is the draw, so the sprites of the beacons and the breath: the lights and the sounds among them go on in the tick |
| 0x1000 | 14 | **hand the emitters the manager's target point** every manager tick (`0x10006349`, manager slot `0x44`); a type-5 bolt takes it for its start (`0x10003070`). Exactly the 14 effects with a bolt, all bolt-only |
| 0x2000 | 1 | passed to the renderer as effect draw flag 4 (`0x1001088c`, and the same `shr 0xd` in the other three drawing classes at `0x100016c2`, `0x10002fe3`, `0x10012326`), which **holds the sprite's fog factor at 1** instead of taking it from the distance (`Terrain.dll:0x10028417` into the shader's colour call, `0x1004f841` against `0x1004bf20` — [above](#how-an-effect-sprite-is-coloured--read-and-measured)); `env_lightning` alone |
| 0x8000 | 5 | skip the attach point's second test, `IAnimation` slot 16: keep running on a damaged node (`0x100061ce`–`0x100061e2`); the five burning plants' |
| 0x10000 | 1 | **no reader**: nothing in `Effect.dll`'s own code isolates bit 16 of the word, where the same three sweeps find bits 11, 12 and 13 ([below](#who-passes-the-draws-pass-argument--read)); `aim_tail_S` |

**Effect time *t*** runs 0 to 1 (`0x10005c60`, 18 modes):

| mode | *t* |
|---|---|
| 0 | a value set from outside (slot `0x1c`), **0 until set** — and a start in another mode replaces it ([below](#time-mode-0-waits-for-a-start--read-and-measured)) |
| 1 | (now − start) / (end − start): once through |
| 2 | its fractional part: looping |
| 3 | 1 − mode 1 |
| 4 | **the animation value of an owner's mesh node** (action 14), through the owner's interface `0xb`, slot 9 — [below](#time-mode-4-is-a-nodes-animation-value--read-and-measured) |
| 5 | **|v| ÷ |limits|**: the owner's velocity, property `0x21`, over the limits record property `0x11` returns, whose `+0x18`, `+0x1c`, `+0x20` are the top speed per axis (`0x10005d56`, `0x10005d8e`). 6, 7, 8 are the same axis by axis |
| 9–12 | the same for **spin** (property `0x24` over the same record's `+0x24`, `+0x28`, `+0x2c`; `0x10005e2e`). The owner's interface `0xa` is its control system's (`AniMesh.dll:0x100032f5`): `0x24` is the spin it integrates, `+0x1d4`, z the yaw (`Control.dll:0x1000de98`), `0x21` the velocity `+0x1c8` (`0x1000dde5`), and `0x11` its frame's parameter block (`+0x46c`, `0x1000dd5c`), whose `+0x18` and `+0x24` are the frame's triples 3 and 4, the top speed and **the turn rate** ([13-control.md](13-control.md#the-212-byte-frame)) |
| 13 | 1 − the value of the **attach point** the instance hangs on (interface at `+0x24`, point id at `+0x58`, slot 3; `0x10005f06`) |
| 14 | 1 − the owner's **life fraction**, property `0x31` — its control system's total life over its total at load, `+0x590 ÷ +0x58c` (`Control.dll:0x1000df55`, [35-hud.md](35-hud.md#total-health-the-teal-arc--read)) (`0x10005f2d`); a tree's and a stone's as a machine's, since their agents carry a control system |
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

**What lights a mode-14 fire** (*read*, and *measured*). All eight carry flag `0x40`, and they
are the only 8 of the 923 that do: a load group makes them switched off. Block entry 6 switches
them on as their owner's control system becomes critically damaged and entry 7 off as it
recovers, and that is reachable for a tree: an agent of kind 10 goes from its control tick
straight to the life update (`Control.dll:0x1000c294` → `0x1000c74a` → `0x10012a40`), which runs
entry 6 once its life is under 0.3 of its total
([13-control.md](13-control.md#critical-damage-block-entries-6-and-7--read-and-measured)). Of the
32 controllers with an entry 6, 8 are the burning plants' — `s_tree_a_04`, `_05`, `_30`, `_31`,
`_40` to `_43`, the controllers of `s_tree_04`, `_05`, `_30`, `_31`, `_40` to `_43` — and each
switches on its `tree_flame` and its sound, ids 1 and 2. So a plant shot under three tenths of its
life catches fire at *t* above 0.7, past the 0.65 its light's window opens at, and burns on
toward 1 as it loses the rest. The 31 mode-15 effects hang on robots' and animals' chassis
([13-control.md](13-control.md#a-units-load-groups--read-measured-and-seen)), where
the spin is the turn of the machine; none of the 923 is in modes 9 to 13.

**Every emitter has a window** of *t*, a `(low, high)` pair — the first thing
each class's update compares — and does nothing outside it (table below). So an
effect is a **timeline**: `hero_cannon` flashes two sprites over 0.01–0.5 and
two more over 0.51–1.

**Starting, ending, switching** — the manager's slots, and the controller
action that calls each ([13-control.md](13-control.md#the-section-5-record--read-and-measured)):

- **start** (slot `0x2c`, action 10, `0x10007b00`): start = now, end = now +
  duration, time mode = the record's v5.
- **restart** (slot `0x30`, action 11, `0x10007b40`): the next update after
  *end* starts it again in the header's own mode (`0x10008134`).
- **on / off** (slots `0x3c` / `0x40`, actions 18 / 19, `0x10007a30`): off runs
  every emitter once with *t* = −1.
- **delete** (slot `0x18`, action 8).
- an instance with flag 2 **deletes itself** once *t* ≥ 1 (`0x100062a6`): every
  impact and explosion carries it.

**The manager ticks** on message 28 with the time in milliseconds
(`0x10003d54`), and the emitters' own clock is **seconds since the instance
started** (`0x1000846c`), which is what a phase "in seconds when negative" and a
stream's interval count. Who sends the message, with which clock, and what opens
the two 100 ms gates behind it is
[below](#who-hands-a-manager-its-time--read-and-seen).

### Who hands a manager its time — *read*, and *seen*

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
| an agent: a unit, a round, a tree or a stone — and a building's, the agent it aggregates, which its own `CBuilding::SendMsg` ~~is taken to pass the message to (*inferred*, not followed)~~ passes the message to: **read** 2026-12-20, the building's slot 13 hands every interface-6 message, sub-code and argument untouched, to slot 13 of its agent at `+0x30` (`Terrain.dll:0x10057b30`–`0x10057b55`), and goes on to its own handler only for sub-codes 1, `0x14` and `0x80000020` ([03-terrain.md](03-terrain.md#a-sprite-that-goes-without-the-depth-test--read-and-measured)) | its sub-code table (`AniMesh.dll:0x1000157d`, table `0x10001964`) sends it to its control system (`+0x158`), to `+0x15c` and to **its effect manager at `+0x174`** (`0x100015ba`–`0x100015f9`) |
| the landscape | to the manager at its `+0x7be8` (`Terrain.dll:0x1001f0b1`–`0x1001f0d2`) |
| the atmosphere | to the manager at its `+0x17c` (`Terrain.dll:0x100702ff`–`0x10070320`) |

So a volcano's smoke, a chimney's, a gun's and a round's are all handed the same
argument, the game clock, on every pass, and **nothing between the queue and a
manager divides it, scales it or skips it**: there is no slower clock for an
effect that hangs on a building or on scenery. The mission loop is not capped
([14-controls.md](14-controls.md#a-row-that-stays-down--read)), so a pass is a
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
every 100 ms.** The "100 ms, or within 50 ms of a command" this page had for
every instance is the pace of the unseen ones, and the command is the draw. Either
way an emitter is handed elapsed seconds, so the gate changes how finely an
effect moves and not how fast: a stream catches up on what it missed
([below](#bolts-streams-and-fades--read-and-measured)).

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

### The clock is the machine's uptime, in a single — *read*, *measured* and *seen*

The number the queue sends is `timeGetTime`'s, the milliseconds since Windows started, less what was
spent paused. A game that begins sets the paused total to 0 (`World3D.dll:0x1000525e`), only a network
session writes the base ([10-sky](10-sky.md#not-resolved)), and a load puts the clock back to what it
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
([21-briefing](21-briefing.md#against-the-recording--measured), "The game's own clock").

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
  ([24-motion.md](24-motion.md#the-state-clock-is-a-single--read-measured-and-heard)).

**openparkan** counts the uptime from 0, a machine just switched on, or from `--uptime HOURS`, and takes a
stream's stamps off that clock as a single. What an effect *draws* goes on the play's own clock, so nothing hops.
Since 2026-12-28 its machines, guns and rounds add up their steps on that clock too.

### Time mode 0 waits for a start — *read*, and *measured*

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
the dome again in mode 3 ([32-builder.md](32-builder.md#what-the-buildings-controller-does-with-the-codes--read-and-measured)).
The control is a building's screens and chimneys, which nothing starts: `f_pict_13`,
`f_pict_08` and `smoke_fr_02` are mode 0 as well, and every one of their four blocks
opens its window at 0, so they run at *t* = 0 for good
([13-control.md](13-control.md#a-buildings-load-group--read-and-measured)).

### The jitter, flag 1, and the dead flag 8 — *read*, and *measured*

Both header randomisations draw from the module's generator ([below](#the-generator--read-and-measured)).

- **Flag 1** takes the header's `+0xc` as a spread, draws a uniform in ±half of
  it through `0x10002680`, adds it to *t* and then clamps to 0..1
  (`0x1000830e`–`0x10008364`), in the update past the manager's gate, so it is drawn
  anew on every pass while the effect is drawn and every 100 ms while it is not
  ([Who hands a manager its time](#who-hands-a-manager-its-time--read-and-seen)).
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

### Time mode 4 is a node's animation value — *read*, and *measured*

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
([29-weapons.md](29-weapons.md#the-guns-takt-a-stroke-then-the-interval)), and
`hero_cannon`'s flash, light and `H_fire_cannon.wav` (at 0.01) play across it
with no start command. The `_sfx` effects are **not shot sounds**: they follow
the arms, and `H_gh_cannon.wav` plays as the cannon's arm passes 0.15. Read as
channel numbers instead, the seven name a channel on that node twice.

## Emitter types — *read*, and *measured*

| type | class | window (block offsets) | what the code shows | what it is |
|---:|---|---|---|---|
| 1 | 0xf0, vtable `0x1001e78c` | +8..+12 | creates a light in the owner's light manager, interface `0xe` (`0x1000f4b0`), switches it on inside the window and off outside, and hands it a position, direction, colour, range and attenuation every update (`0x1000f6e0`) | a **light** — [below](#type-1-is-a-light--read-and-measured) |
| 2 | 0xa0, `0x1001f048` | trigger +8, window +8..+12 | +4 of 0: plays as *t* crosses +8 going up; +4 of 2 or 3: plays while *t* is inside the window (`0x10012eb0`) | the **sound**; near/far at +64/+68 — [below](#type-2-is-a-sound--read-and-measured) |
| 3 | 0xfc, `0x1001e770` | +32..+36 | a phase *a* + (*b* − *a*)·*x*^*g* from +8/+12/+16, *x* the progress through the window or seconds when +8 < 0 (`0x100105f0`); its position +40 → +52 shaped by the powers at +64 and its size +100 → +112 by those at +124; a 0..1 value +20..+24 to the power +28 and the phase's fractional part go to the draw (`0x100106c0`); **+4 is the mode** that turns it and +76 → +88 the direction it is turned by (`0x100103d2`, `0x1001077e`) | a **sprite** that moves (+40/+52) and grows (+100/+112) over its window — muzzle flashes, glows, bullets — facing the eye, lying along its direction or square to it, by its mode ([below](#a-sprites-mode--read-measured-and-seen)) |
| 4 | 0x104, `0x1001e754` | +32..+36 | type 3's phase (`0x100108f0`); its update scales the window's progress by the eye's distance in the frame over +200 (`0x100109b0`) | a **glow** that keeps its size on the screen — [below](#type-4-is-a-glow-sized-by-the-eyes-distance--read-and-seen) |
| 5 | 0x54, `0x1001e360` | +12..+16 | a phase from +40, seconds when negative (`0x10002a20`); a start point, and sprites along the line from it to where the effect is now, each lerp(+24, +28) wide by the progress (`0x10002be0`) | a **bolt**: laser and shock tails, `hero_laser_bullet` — [below](#bolts-streams-and-fades--read-and-measured) |
| 6 | 0x1c, `0x1001e738` | — | — | never shipped |
| 7 | 0x48, `0x1001e228` | +20..+24 | +0x24 **groups** of +0x28 particles, each running +44 → +56 in place and +92 → +104 in size over its life, both jittered at the high end and shaped by the powers at +80 and +128 (`0x10001720`, `0x10001300`); a group's age = (progress − its spawn) / +0x1c, and it is gone past 1; a fall from +140, and a fade value from +8/+12/+16 | a **particle burst** — smoke, fire, splashes — [below](#a-burst-is-groups-that-leave-one-after-another--read-and-measured) |
| 8 | 0xac, `0x1001e71c` | +16..+20 | one particle every +24..+28 seconds into a ring of +36 while *t* is inside the window (`0x100115c0`), each running +88 → +100 in place and +136 → +148 in size, shaped by the powers at +124 and +172; the particles out are drawn until their turn of the ring is over, window or no (`+0x8c` is their count) | a **particle stream** — dust, missile smoke — [below](#bolts-streams-and-fades--read-and-measured) |
| 9 | 0x100, `0x1001e700` | +32..+36 | type 3 with its own update (slot 3, `0x100138c0`), which hands the draw a shape code from +200 in place of the quad's, a level and +204's bit | a **half sphere** in place of the quad, its pole on the sprite's own z — [below](#type-9-is-a-half-sphere--read-measured-and-seen) |
| 10 | 0x48, `0x1001e24c` | +20..+24 | type 7's update and draw (`0x10001230`, `0x10001300`) with its own load (`0x10001a40`), which clears the flag that ends a group at an age of 1 (`0x10001ab1`) and makes each particle a class of its own, `0x1ec` bytes (`0x1000bb40`, vtable `0x1001eb90`) | **debris**: lumps of geometry that fly on and fall for as long as the window is open (`NE_Gibs_Stn`) — [below](#type-10-is-a-lump-of-geometry--read-measured-and-seen) |

*Measured*: the window is an ordered span inside 0..1 on **4736 of 4737**
emitters; read four bytes early or late, 705.

A type-7 block with +4 = 1 draws its particles in sprite mode 3, streaks along
their own travel, and any other value in mode 0 (`0x100019d0`), which faces the eye
([below](#how-a-bursts-particle-is-turned--read-measured-and-seen)).

### A channel is a (low, high, jitter, exponent) run — *read*, and *measured*

Every drawing emitter but type 10 builds the same **particle**: a 0xcc-byte class whose
vtable is `Effect.dll:0x1001eb08` and whose constructor is `0x100092d0`. A type-3, 4 or 9
sprite embeds one at its `+0x30` (`0x10009246`); types 7 and 8 allocate an array of them; a
bolt's sprites are a 0x14c-byte derivation with the same slots (`0x1001eb2c`). The class
keeps **three lerped `float32[3]` channels** — a base, a delta and the value they make —
at `+0x60`/`+0x6c`/`+0x78`, `+0x84`/`+0x90`/`+0x9c` and `+0xa8`/`+0xb4`/`+0xc0`. Each has
a setter that takes one lerp parameter (slots 2, 4, 6: `0x1000d4b0`, `0x1000d510`,
`0x1000d580`) and one that takes **a parameter per axis** (slots 3, 5, 7: `0x1000d390`,
`0x1000d3f0`, `0x1000d450`).

The draw names them. The first channel's value is the particle's **position** — the
billboard is turned by the camera less it (`0x100093fc`) — the third is a **per-axis
scale** on its matrix (`0x1000d0c0`, called at `0x100098c0`), and the second is a
**direction**, which sprite modes 1 and 2 turn the sprite by (`0x10009739`; `0x1000d110`
at `0x1000986c`; [below](#a-sprites-mode--read-measured-and-seen)). **So the per-axis exponents shape position and size**, which this page had
as a guess.

A channel's floats are four consecutive triples — **low, high, jitter, exponents** — and
each type reads its two at:

| type | position: low, high, jitter, exponent | size: low, high, jitter, exponent | the pow calls |
|---:|---|---|---|
| 3, 4, 9 | +40, +52, —, **+64** | +100, +112, —, **+124** | `0x100106f6`, `0x10010784`; 4 and 9 tail into 3's draw at `0x10010a5a`, `0x10013920` |
| 7, 10 | +44, +56, +68, **+80** | +92, +104, +116, **+128** | `0x10001684`, `0x10001693` |
| 8 | +88, +100, +112, **+124** | +136, +148, +160, **+172** | `0x100121f8`, `0x10012276` |

Each axis is `low + (high − low) × x^e`, with *x* the progress through the window on a
sprite and a bolt and the particle's age on a burst and a stream; an exponent of exactly
1.0 is taken straight rather than through `pow` (`0x10011170`). Where a jitter triple
exists the spawn adds a uniform in ±half of it to the **high** end (`0x1000186a`,
`0x1000195b`, `0x10011ee1`, `0x10011f60`; the generator at `0x10002680` returns
`rand16 × v / 65536 − v / 2`, and `rand16` is
[below](#the-generator--read-and-measured)). Type 8 has a third channel at +40, +52, +64 and +76, which
is zero on every stream ([below](#bolts-streams-and-fades--read-and-measured)). Types 3, 4 and 9 have
a third channel at +76 → +88 with no
exponent, and the run ends exactly where the block's `(archive, member)` pair begins —
+136 for types 3, 4 and 9, +184 for type 8, which is `RESOURCE_AT` twice over.

*Measured* over the **3571** drawing blocks: the position triple is exactly (1, 1, 1) on
**3518** and the size triple on **3300**, so **324 of the 7142 channels** are bent —
**320** blocks over **208** effects, 28 of them a position and 182 a size. By type the
position is bent on 22 of the 1545 type 3, 25 of the 1161 type 7 and 6 of the 160 type 10,
and on none of type 4, 8 or 9; the size on 100, 135, 21 of type 9, 11 of type 8 and 4 of
type 4. **192 of those 7142 triples differ across their axes**, so the per-axis part earns
its name: (0.5, 1, 1) on 134 blocks, (1.5, 1.5, 0.5) on
13, `B_Sphere_Main`'s (1, 0.1, 0.1) on 3. The two ends of the range are worth naming:
**0** puts the value at its high end from the first update, since `x^0` is 1 — the size of
`aim_light_L` and `aim_light_S`, the position of `env_lightning` — and **2** holds it near
its low end almost to the end of the window, which is what `B_Sphere_Sign` and
`B_Sphere_Start` open with.

### A burst is groups that leave one after another — *read*, and *measured*

A type-7 or type-10 block's two counts are not one product. **+0x24 is a number
of groups and +0x28 the particles in each** (the load helper both share,
`0x10001000`): the emitter keeps a spawn and a clock for every group (`+0x28`,
`+0x30`) and a detail number for every particle (`+0x2c`,
[below](#an-instances-level--read-and-measured)).

**A group's spawn is fixed at the load, and nothing is drawn for it.** Group *i*
of *n* leaves at

```
(1 − +28) × i ÷ n
```

of the way through the window (`0x1000118a`–`0x100011b3`), and the draw ages it
as (progress − that) ÷ +28 (`0x1000135b`–`0x10001364`): **+28 is a group's life
as a share of the window**, the groups leave evenly from the window's opening, and
the last leaves so that its life ends inside it. Every particle of a group shares
that age. A group whose age is still under 0 is not drawn (`0x10001376`), and one
past 1 is not drawn either while the emitter's `+0x3c` is set (`0x1000137c`) —
which the shared load sets (`0x10001023`) and **type 10's own load clears**
(`0x10001ab1`). So a type-7 group is gone at the end of its life, and type-10
debris flies on past it for as long as the window is open, its place's channel
running on beyond its high end.

A particle's material stands at **(progress − spawn) ÷ +32**, the same
difference before it is divided by the life (`0x10001618`–`0x10001664`;
[below](#a-phase-is-where-its-materials-animation-stands--read-and-measured)).

**+140 is a fall.** The load keeps `+140 × g ÷ 2` (`0x1000120a`–`0x10001220`),
*g* the world's gravity from `IWorld` slot 4, 10.0
([24-motion.md](24-motion.md#gravity--read-and-measured)), and each time a group
is drawn its clock takes the step of the last update (`0x10001525`) and the
group's place in the world drops by that figure × the clock squared
(`0x10001507`–`0x100015c8`): a body let go, in the world's z, whichever way the
effect's frame points. A negative +140 rises.

*Measured* over the **1321** burst blocks (1161 of type 7, 160 of type 10):

- **754** are one group and **567** more, up to 20; a group is 1 to 30 particles,
  and the largest block is 60 in all. +28 is exactly 1 on **318**, under 1 on the
  other 1003 (0.85 on 253, 0.7 on 164, 0.5 on 158) and over 1 on none.
- **539** blocks in **315** effects have both more than one group and a life
  under 1, so their groups really leave apart — all of them type 7. The last
  group leaves 0.05 to 0.887 of the way through; on 183 blocks, ten groups living
  0.85, at 0.135.
- All **160** type-10 blocks are one group with a life of 0.25 (112), 0.45 (42) or
  0.2 (6): three quarters of the window is spent past the age of 1. 118 give a fade
  that reaches 0 by then and 42 one that holds at 1, and **no lump reads either**, so
  all 160 are drawn the whole way
  ([below](#type-10-is-a-lump-of-geometry--read-measured-and-seen)).
- **+140 is 0 on 660**, above 0 on **486** — 1.0 on 375, and every one of the 160
  type-10 blocks — and below 0 on **175**, all type 7, the smoke and fire that
  rise (−0.35 on 61, −0.15 on 43). 319 effects carry a burst that falls or rises.

**What a fade below 0 draws** (*read*, and *measured*). What the renderer would do with
one is read: its test is for exactly 0, `test ah, 0x40` after the compare, where a test for
0 or less is `0x41` (`Terrain.dll:0x1002887e`–`0x10028889`), and the Shader then multiplies
the value by 255, stores it as a 64-bit integer, rounded, and shifts the low word 24 up
(`0x1004f862`–`0x1004f871`), with no clamp on the way, so **it wraps as a byte**: −0.004 is
alpha 255, −0.5 is 128, and −1.004 is 0 again. And **nothing shipped hands it one**. The
only particle whose age passes 1 is type 10's, and its draw never reads the fade
([below](#type-10-is-a-lump-of-geometry--read-measured-and-seen)). A type-7 group is dropped
at 1; a sprite's progress is the window's; a stream's slot is at most (+36 − 1) ÷ +36 old
and the time since the last emission adds under one more part in +36 (`0x1001209e`), since
the ring is stepped on for as long as a particle is live. And *measured*, **0 of the 3571**
fading blocks (1545 type 3, 202 type 4, 266 type 9, 1161 type 7, 160 type 10, 237 type 8) has
either end outside 0..1, so between its ends none leaves that range. The same wrap would
take a fade over 1 to almost nothing; nothing shipped gets there either.

### How a burst's particle is turned — *read*, *measured* and *seen*

**It is a sprite of the instance's frame, as a stream's particle is.** The load writes the
sprite mode into every particle's `+0xc`: 3 where the block's `+4` is 1 and 0 for any other
value (`0x100019d0`–`0x100019fb`). The draw takes the instance's matrix and the eye in the
instance's space (`0x100014c9`–`0x100014fd`), lowers the one by the group's fall and moves the
other to match (`0x10001507`–`0x100015c8`), gives the particle its place and size (`0x10001684`,
`0x10001693`) and calls the draw every sprite goes through, `0x100093d0`, with both
(`0x10001698`–`0x100016a4`). Nothing on the way asks what the frame was built from. So:

- **Mode 0 faces the eye** in the frame's space and comes out stretched by its size along the
  frame's axes ([below](#a-sprites-mode--read-measured-and-seen)), whatever the frame.
- **Mode 3 is a streak along the way the particle went since its last draw.** Each draw leaves the
  particle's place in the world at its `+0x54` (`0x100098f7`–`0x10009905`). The next takes that
  into the frame as the eye was taken (`0x100095bb`), and *d* is the unit vector from it to where
  the particle is now (`0x100095f7`). The basis is mode 1's with that *d*, and the size stretches
  **the basis** and not the frame (`0x100098ab`–`0x100098c0`): x along the travel and y across it,
  whichever way that lies. A particle that has not moved is not drawn (`0x10009608`), nor one whose
  *v* · *d* is exactly ±1 (`0x10009681`). The constructor leaves the place at (0, 0, 0)
  (`0x100092eb`–`0x100092f1`), so a particle's first draw points it away from the map's origin,
  for one frame.

*Measured* over the **1161** type-7 blocks: `+4` is 0 on **696**, in 357 effects, and 1 on **465**,
in 304. The 696 are smoke and fire (`smoke_ADD` 91, `smoke_dark` 60, `Smoke_W2` 57) and the 465
sparks (`splash6` 197, `splash_metal` 42, `NE_FIRE_E` 35, `water_drop_r` 34). x and y differ, at an
end or by their jitter, on all 465 and on **537** of the 696, in 283 effects.

*Seen*, in "Let's Play - Parkan: Iron Strategy, Part 6" at 48:06.0–48:06.3, where the *MWW-24*'s
shot strikes the LTW-34 12 m ahead. Its sparks are `splash_metal`, ten of which either of its
guns' hits on metal throws (`exp_Mmt_bul`, `exp_m_mt_how`), and they fly up off the hull against
the sky, each a streak with its broad end first. Three were followed over six frames each, the
view's own turn, 2 px a frame by the mountain beside them, taken off:

| spark | goes | lies |
|---|---:|---:|
| left | 131° | 132° |
| middle | 113° | 112° |
| right | 58° | 59–62° |

in degrees up from the view's right. They lie 72° apart, so no one axis of the effect's is what
they lie along. openparkan drew every such particle along its frame's first axis, all ten of a hit
parallel, and a mode-0 particle with x and y apart the same way unless its frame was three control
points'; it draws both as read since 2026-12-23. For the smoke the two pictures are near alike from
the side, and part when the eye looks along the frame's first axis.

### Type 10 is a lump of geometry — *read*, *measured* and *seen*

**A type-10 particle is not a sprite.** Its load allocates `0x1ec`-byte particles
(`0x10001a68`), constructed by `0x1000bb40` with the vtable `0x1001eb90`, where a type-7's
are the 0xcc-byte sprite particle (`0x10001774`). The shared draw (`0x10001300`) calls the
same slots on either. Slot 1, the draw, is handed six words, the fade and the material's
phase among them (`0x100016c8`–`0x100016dd`), and **`0x1000bd10` reads neither**: it takes
the material by the index it keeps, with phase 0 (`0x1000bd59`), and hands the shade a
triangle list (slot 16, `Terrain.dll:0x10028500`, called at `0x1000bf1e`). So the 118 blocks
that fade a type-10 block "to 0" fade nothing. A lump is whole until its window shuts, and
the instance ends it.

**The size is the low end, kept.** The load makes the particle's scale the block's +92 plus
a draw of the jitter +116 (`0x10001d10`–`0x10001e06`), and the particle's own slots for the
size channel are a bare `ret 4` (slots 4 to 7, `0x1000d6d0`). So **+104 is read by nothing
in type 10**. *Measured*: on 158 of the 160 it equals +92 anyway (0.1 on 83 blocks, 0.07 on
38, 0.2 on 20), and the two that differ end at (0.05, 0.05, 0.5) and (0.06, 0.06, 0.06). 40
carry a jitter, 0.1 on 39.

**The place runs as a burst's**: slot 3 (`0x1000d610`) lerps +44 to its jittered +56 by the
age raised to +80..+88, past 1 and on; slot 2 and the fall are the shared draw's.

**The shape.** The particle's constructor draws a uniform from a generator of its own
(`0x10024810`) and takes one of six tables that static initialisers build
(`0x10009c30`–`0x1000b600`), by the block's +4: 0x20 the second column, anything else the
first (`0x10001b7a`–`0x10001b95`). The number the routine returns is kept as the particle's
**detail number** (`0x10001b95`), in place of the settings' one a burst's gets, so the
level's thinning falls on the shapes.

| block's +4 | the draw | shape | vertices, faces | scale | spins | detail |
|---|---:|---|---:|---:|---|---:|
| not 0x20 | over 1/8 | tetrahedron | 4, 4 | 1 | no | 0 |
| | 1/64 to 1/8 | octahedron | 6, 8 | 1.5 | yes | 1 |
| | 1/512 to 1/64 | cube | 8, 12 | 2 | yes | 2 |
| | under 1/512 | icosahedron | 12, 20 | 3 | yes | 3 |
| 0x20 | over 1/16 | tetrahedron | 4, 4 | 1 | no | 1 |
| | 1/32 to 1/16 | a three-sided rod, ±3 long and ±0.2 thick | 12, 20 | 3 | yes | 3 |
| | under 1/32 | a plate, ±1 across and ±0.1 thick | 18, 32 | 3 | yes | 3 |

(`0x1000bf30`–`0x1000c194`.) So seven in eight of a stone's particles are the little
tetrahedra, gone at the first level, with a larger one the odd time: the big lump a recording
shows among a spray of chips is what the odds give. *Measured*: +4 is 0x10 on **143** of the
160 and 0x20 on **17**: all 5 blocks of the metal `R_RL_06`, and 12 that name no material. The
material named is `NE_Gibs_Aln`, `NE_Gibs_Ice`, `NE_Gibs_Anm` or `NE_Gibs_Stn` on 105
of them, the ground's `L00` or `L22` on 25, `R_RL_06` on 5, and **no name on 25**.

**A block with no name wears its owner's own materials** — *read*, and *measured*. An earlier
reading here had it take a uniform pick of its manager's whole list. The load looks the name up
(`0x10006400`: an empty name or library answers −1), and on −1 asks the manager's `+0x10`
how many materials its list 0 holds (slot `0x28` with 0, `0x10001ad4`). That `+0x10` is the
interface `0xd` the manager asked its owner for as it was set up (`0x10003fbc`), **the owner's
own material manager**, its model's wear ([below](#what-an-explosion-plays--read-and-measured)).
The draw is one 16-bit u from the bursts' generator (`0x10023688`), and the index is
(u ÷ 65536 − ½) × (count − 1), rounded to the nearest by `fistp` and compared unsigned with
count − 1, so **an index under 0 is held to the last** (`0x10001ad7`–`0x10001b53`). The last
material is drawn a little under half the time and the first half of the list shares the rest;
the second half but the last is never drawn. It is drawn once, before the particles, and every
particle of the block wears it — opaque, whatever the material's own mode says, as every lump is
drawn ([07-objects.md](07-objects.md#how-a-material-draws-is-in-the-archive-directory)).

Whose manager that is: an `.exp`'s effect is made on the exploding object's own manager, the
control system's `+0x3c` (`Control.dll:0x100117d9`, `0x100117f7`), so a lump wears **the
exploding object's** skin. *Measured*: the 25 nameless blocks are in 25 effects, of which 23 are
named by 32 `.exp` files — `explode_tree`, `explode_tree_30` and `explode_stone` in `static.rlb`,
`explode_rbr_b` and `_l` in `system.rlb`, `explode_rbr_bomb` in `turrets.rlb`, the animals'
six `selfexp_anl_*` and twenty of `weapon.rlb`'s rounds' — and those are named by the node tables
of **309** records: 80 `STAT` trees and stones, 27 `BTLU` chassis and animals, 18 `BULL` rounds, and
126 `EXTO` and 58 `INTO` parts. A stone's list is its two or three `STONE0x` or `B_RU0x`, a tree's
its bark and leaves (`s_tree_31`'s one `TOK31`, `s_tree_04`'s `TF1` and `TF2`), a chassis's its
paint (`r_l_01`: `R_NSS_PG`, then `R_ENG_PG` the last), and a round's its own skin, nothing but
`R_PG30` and `R_PG31` on 16 of the 18. A part's
nodes are merged into its unit's model, so its explosion plays on the unit's manager, and ~~whose
wear the unit's list 0 is — the first part the merge loads, taken to be the chassis — is
*inferred*~~ — **read** 2026-12-18: list 0 is **the agent's own model's wear**, the root part's,
a robot's chassis. `LoadMatManager` (`World3D.dll:0x10002aa0`) makes the manager with no list
(`+0x23c` 0, `0x10002ac3`) and loads the record's wear into it through its own slot 6
(`0x10002b0b`), which the agent loader calls with its own record's wear (`AniMesh.dll:0x10003291`–
`0x100032a4`); slot 6 (`0x10003b10`) hands the wear to slot 7 (`0x10003f80`), which appends it and
answers the count less one (`0x100042e9`–`0x100042fa`), the new list's index. Each `EXTO` part's
wear is then loaded into the same manager as the part is attached (`AniMesh.dll:0x10003925`–
`0x10003936`), and the index that comes back is the merge record's `+0x48`
(`0x100039a0`–`0x100039be`), which the merge shifts 16 up into the part's nodes' wear base
(`0x1000a71e`–`0x1000a726`). So a turret's or a gun's faces wear lists 1 and on, and the nameless
lumps of any of the unit's explosions wear the chassis's paint. The engine hands them its first
part's wear (`Play::owner_materials`), which is that list. `exp_aim_l` and `exp_m_wing_pizdec3`
are named by no `.exp`.

**Each is its own stone.** Each vertex is the table's plus a displacement of ± half of itself
on each axis, a fresh one every vertex — every 3 on a rod, so its four rings move whole, and
every 2 on a plate, so its two faces do — and all of it times the shape's scale
(`0x1000c42a`–`0x1000c5ab`). The table's normals and texture coordinates are not moved.

**The spin is per draw.** A spinning shape draws an axis from three uniforms in ±0.5 and an
angle uniform in ±(π ÷ 4) ÷ its scale, makes the quaternion and keeps it as a matrix
(`0x1000c1ba`–`0x1000c2f4`; π ÷ 2 is the static at `0x1000ce90`), and **every call of slot 0
multiplies it in** (`0x1000bc24`–`0x1000bc49`). So a lump turns by one small fixed angle at
each draw, however long that draw took: a cube up to 22.5°, about one axis. The angle and the
axis are the lump's own, drawn once as it is made; no constant of the module sets a rate. Its
tumbling follows the frame rate, and the mission loop is not capped
([14-controls.md](14-controls.md#a-row-that-stays-down--read)), so how many draws a second the
game made is the machine's and in no file of the game's. **What bounds it is the display's**
(*read* 2026-12-18): the render device's end of frame (`Ngi32.dll:0x10006d00`) blits the frame to
the window's client rectangle with `DDBLT_WAIT`, which waits for the blitter alone
(`0x10006df8`–`0x10006e1b`), where the mode it was set to carries `0x10`, a window's (`+0x114`,
set from it at `0x100084c7` and `0x1000858a`–`0x100085a2`), and otherwise flips, `Flip(NULL, DDFLIP_WAIT)` (`0x10006e31`–
`0x10006e38`), without the `DDFLIP_NOVSYNC` that would let DirectDraw flip off the vertical
blank. So full-screen the game draws at most once a refresh of the display, and in a window as
fast as the machine can; the recordings run at 60 frames a second.

**And only where the instance is drawn** (*read* 2026-12-18). The spin is multiplied in, and a
group's fall clock stepped (`0x10001525`), by the type-7/10 draw, slot 3 of the emitter
(`0x10001300`), which the instance's draw calls for each emitter at its end (`0x100080e9`–
`0x100080f8`). It gets there only for an instance whose sphere is not wholly outside one of the six
planes of the camera whose draw the shade last began (`0x10007e0a`–`0x10007e4f`) and which is
drawn at a level under 8 (`0x10007e6d`–`0x10007e7b`); otherwise it returns before any emitter
(`0x10008106`). So a lump out of view neither turns nor falls, and one in a manager the water's
mirror draws as well — the landscape's, a building's, a tree's or a stone's, inside the mirror's
planes and big enough in its 256 pixels, in a frame after one whose scene met a liquid's face
([03-terrain.md](03-terrain.md#when-it-draws--read)) — turns twice and falls two steps that frame.
Inside the draw the clock is stepped for each group out — a type-7's not past an age of 1, which
type 10 clears (`0x1000137c`–`0x10001392`) — before the particles are walked, and a particle the
level passes over (`0x100015eb`–`0x10001612`) is not handed to slot 0 (`0x100016a4`): a lump turns
only at a draw whose level its detail number lets through, where its group falls at every draw.

**openparkan does so** (2026-12-20). Each frame the scene asks which instances its camera draws
— the owner's pass, the sphere inside the camera's six planes, the level under 8 — and which the
water's mirror draws first, and each such draw adds the steps its updates took since the frame
before to its groups' clocks and one to the count a lump turns by, at the level it was drawn at
(`Play::effects_drawn`, `Instance::drawn_at`). The spin is no longer reckoned from the clock at 60
draws a second: a lump turns once at each of openparkan's own draws, as the game's does at the
game's. A picture's rehearsal draws nothing, so each of its ticks stands for a frame drawn through
the hero's eye. *Run*, `exp_b_be` 30 m off on Mission 01 for a second, drawn each tick: its twenty
`L22` lumps fall 7.5 m with the camera on them, 1.5 × 10 ÷ 2, and not at all with its back to
them, and those that spin have turned only in the first.

**It is lit once.** On its first draw it copies the material's four colours and asks the
shade for its colours through slot 32 (`0x100290a0`, `0x1000be08`), and keeps them
(`0x1000be5f`–`0x1000bead`): the draw flags it files with, `0x404`, do not ask for lighting
again (`0x10028500`). So what a lump's facet looks like is fixed as it leaves. **Slot 32 is the
shade's lighter over the list it last gathered** (*read*): it takes the shade's current list
through its own slot 24 (`+0x60`, `0x100290df`; the list at `shade+0x1914`), builds the frame
from the matrix it is handed (`0x100291a0` with 2), and calls the shader component's slot 3
(`0x1004c480`, which names itself `CShade::ShadeIndexedStrided()` in its panics as slot 8 does)
with the block at `shade+0xb58`, the frame, the list and its count, and the four words it was
handed (`0x10029133`–`0x1002916f`). That walks the whole list by type, as slot 8 does, through
`g_FastProc`'s `+0x48` and `+0x4c` (`0x1004d4b4`, `0x1004d5f2`), which `Ngi32.dll` fills from the
same builds' tables as `+0xc4` and `+0xc8` (`0x10016230` and `0x10015e90` beside `0x100164f0`
and `0x10016070`), and ends each vertex through `+0x50` and `+0x54`, the scene colour's floor
and the bytes ([above](#what-a-light-does-to-a-surface--read-and-measured)). So a lump's vertex
takes the sum a mesh's does — the sun's two lights and the effects' in reach — over the list in
force at its first draw. A lump is drawn inside its manager's draw, which an agent's mesh makes
after its own nodes and after its one gather for the draw (`AniMesh.dll:0x10014dd0`), so it is
lit with **its owner's lights** (*derived*): without the sun's two inside a building, by the rule
above. That the `+0x48` and `+0x4c` builds fall off as `+0xc4` and `+0xc8` do is *inferred*, from
the record fields they read (the range `+0x30`, the position `+0x18`); they are not read through.

**Its normals are its table's vertices made unit**, so it is lit as a rounded stone and not as
flat facets — *read*. The static initialisers that fill the six shapes' tables give each vertex a
normal of three signed bytes, and every one of the **60** is the undisplaced table vertex put
through `g_FastProc`'s `+0x34` and packed × 127 (`[0x1001e834]`): 56 inline — the tetrahedron's
4 at `0x10009d10`, the octahedron's 6 at `0x1000a004`, the cube's 8 at `0x1000a440`, the
icosahedron's and the rod's 12 each at `0x1000aa84` and `0x1000b06e`, and the plate's first 14 at
`0x1000b7d1`, packed by `0x1000cc70` where they are not packed in place — and the plate's last
four through `0x1000d2f0`, which does the same. The displacement each vertex takes as the lump is
made does not touch them (above). So a corner's light is the light on the direction from the
lump's centre to where the table put it, the same on the three facets that meet there, and the
device carries the colours across a facet between its corners.

**Whose list that is** — *measured*. An explosion's own lights are never owner-only: the 144
`.exp` files of the install name 352 effects, and every one of the 322 light blocks in them is of
kind 5, which lights everything (`point_light_flags`), 158 of them in the 146 of those effects that
throw lumps; 2 more of them throw lumps and light nothing. The owner-only lights are the owners'
own: kind 1 in 12 effects, all of them robot engines (`eng_rb_07_light`, `eng_rl_06_main`,
`engine_rbr_fly_m_m` and their like), and kind 6 in 167, the buildings' interior lamps (`I*`),
the helpers' and signs' lights, the animals' breath and the balls of light. So what a node's
explosion's lumps take from their owner's list beside every other object's is the owner's engine
glow and its interior lamps — and, inside an interior, no sun.

**What openparkan draws.** Each corner of a lump is lit once, the first frame it is drawn, by that
arithmetic — the sun's two lights on the material's diffuse, the first leaving a highlight on its
specular; every point light that lights everything, by its cosine and its falloff at the corner;
the ambient added, the scene colour a floor under the sum, the knee, and what passes 1 spilled
into the specular — and keeps those colours until its instance ends. ~~That an explosion's lump
takes its owner's list is not followed: the engine's explosions are the world's, so a lump inside
a building's interior takes the sun's two, and an owner's own owner-only lights reach none.~~ Since
2026-12-20 a node's explosion keeps its object (`fx::Exploded`, the hero's or a target's), and its
lumps take that object's owner-only lights beside those that light everything, and neither of the
sun's two where the object stands on an interior node (`Play::sunless`). A round's lumps take the
lights that light everything alone, as its other owner-only lights light nothing here; and a light
is taken by its reach at the corner, where the game's gather takes one whose sphere meets the
owner's ([engine/README.md](../engine/README.md#read-since-the-stand-in-was-written)).

*Seen*: "Let's Play - Parkan: Iron Strategy, Part 8" (Q5lESz4E-dw), 3:45.2–3:45.6, where a
blast throws stones against the sky at 4K: a solid faceted lump with a material on it, its
outline changing between each pair of frames 0.1 s apart as it turns, among half a dozen small
dark three-sided chips, none of them a quad and none fading. **That settles the geometry and
the spin and not the fade**: which of the 923 that blast was is not established, and if it is one
of the 42 blocks that hold their fade at 1, it would look the same with the fade read. The read
above is what says the fade is not.

### A control-point frame's axes are depth, width and height — *measured*

An action-4 effect hangs on **three** control points, and the frame it makes takes
their centroid as its origin and **their direction vectors as its three axes**
([13-control.md](13-control.md#a-buildings-load-group--read-and-measured)). Those
vectors carry their own lengths — a `.cpt` direction's length is a magnitude, not a
unit ([07-objects.md](07-objects.md#ctpt--control-points)) — so the frame is a box,
and which axis is which decides how big what hangs in it is drawn.

The points say so themselves. **47** triples across the install are named `*_d`,
`*_w` and `*_h` — `rech_d/w/h` on every recharge bay, `Smoke_d/w/h` on every
chimney, `Mineglow_d/w/h` on the three mines, `Tele_d/w/h` on the Main Teleport,
`RayD_n`/`RayW_n`/`RayH_n` on the energy bridge — and on **45** of the 47 the three
directions lie on three distinct model axes. **43 of the 51** action-4 records built
on such a triple name it in **d, w, h** order; the eight that do not are the four
factories' and the ruin's chimney plumes, which name it w, h, d and are type-8
streams, whose frame the draw only turns.

So **the frame's first axis is depth and its second and third are width and
height**. The first is the axis its position channel travels — which is the same
layout a bolt's size channel has, `(1, +24, +24)` with the 1 along the beam
([below](#bolts-streams-and-fades--read-and-measured)) — and all three go into the
quad, because a sprite is drawn **through** the frame
([below](#a-sprite-is-drawn-through-its-frame--read)).

`fr_e_brige`, the *Enh Bridge BS-52/30*, is the clearest case: its five `f_brige_ray`
sprites sit on triples of (0, 150, 0), (1.932, 0, 0) and (0, 0, −0.414), and the block
is a mode-1 streak along the frame's depth, a unit in size
([below](#a-sprites-mode--read-measured-and-seen)), so a ray is 150 m long, 1.93 wide
seen from above and 0.41 seen level from the side — three of them along the span and
one up each tower. Sized by the first axis in every direction instead they come out
150 m square, and two of them fill half the sky.

### A sprite is drawn through its frame — *read*

The frame is not three numbers the draw picks a size from: **it is a matrix**, and the
quad is a camera-facing unit square in its space rather than on the screen.

**Action 4 builds it as a matrix.** The handler (`Control.dll:0x10002d8d`) copies the
identity out of `0x10041cd0` and writes each of the three points' directions into an
axis of it, `0x10003780` taking the axis in `edx` — 0, 1, 2 — and then the centroid
into the fourth, 3. **Each direction comes times the object's placed scale**, as its position does:
the point's routine multiplies all six by the control system's copy, `+0x53c` to `+0x544`
(`Control.dll:0x1001b4fa`–`0x1001b555`), so the frame of a plant placed at 3 has axes three times
its points' (*read* 2026-12-24; this page had the scale on the positions alone). *Measured*: of the
missions' placed objects only plants, stones and two `tushka.dat` carry one, 134 of 303, 82 of 98 and 2
of the 296 units, and it shows on four things: the sphere the level is asked with, which
is that many times as wide ([An instance's level](#an-instances-level--read-and-measured)); the light 8 m
over a cup plant or a burning one, which stands that times the scale off, on the 28 scaled plants that carry
one; the nine sprites of one `s_tree_43`, as many times the size; and how often a still stream's particle
stands up ([below](#a-still-effects-particles-turn-about--read-measured-and-seen)). A stream's particle is
otherwise in metres, its matrix being unit. An axis *n* is floats *n*, *n* + 4 and *n* + 8 of the sixteen
(`0x10003787`), so the translation sits at 3, 7 and 11 and a point goes through the
matrix as each row's first three floats times it, plus the fourth
(`Ngi32.dll:0x1001f6b0`). That matrix goes to the effect (slot 0xa, `0x10002e06`); the
instance keeps it scaled, each axis by the size asked for times the header's scale
(`Effect.dll:0x10007c90`), and under its owner's node at `+0xa4` (`0x10008469`). The
three other branches of that handler are for
degenerate triples: the same direction on all three points (`0x10002c42`), which
builds a frame about that direction, the direction on its first axis
([13-control.md](13-control.md#a-frame-about-one-direction--read-and-measured)); and
the same on two of them, or two directions parallel (`0x10003620`), which build one
from the two directions they have (`0x10004070`), since the matrix would not
invert. *Measured* over the install's action-4 records: **189** name three distinct
points, and of those exactly **one** has its directions in a plane — `r_h_01`'s
`aim_fire_S`, whose `Smoke_X` and `Smoke_Z` are both (1, 0, 0). **690** name the same
point three times, every sign, lamp and console screen among them, and **none** names
two. So the matrix branch is the rule for a real triple and the degenerate branches
cover the rest.

**The draw is handed it.** The manager's emitter loop (`Effect.dll:0x100080e9`) builds
a context on its stack and passes it to every emitter's update: the instance's matrix
lands at `+8` (`rep movsd` from `+0xa4` at `0x10008050`) and the eye at `+0x48`. A
type-3 sprite's update (`0x10010805`) hands those two to the particle's draw
(vtable slot 0, `0x100093d0`), the matrix as its second argument and the eye as its
first.

**And the draw multiplies both together.** The draw switches on the particle's sprite
mode at `+0xc` (`0x100093ed`, four cases) and each case builds a **basis** in the
instance's own space ([below](#a-sprites-mode--read-measured-and-seen)). Then,
whichever mode ran, the tail (`0x10009871`) puts the particle's position through the
instance matrix (`g_FastProc` slot `0x18`, `0x1000989a`), copies that matrix and scales
the copy's three axes by the size channel — axis 0 by the size's x, 1 by its y, 2 by
its z (`0x1000d0c0`, on the copy for modes 0 to 2 and on the basis for a burst's mode
3, `0x100098ab`) — multiplies it by the basis, the instance's matrix on the left
(slot `0x5c`, `Ngi32.dll:0x1001fbe0`, at `0x100098db`), and writes the position it put
through over the product's translation (`0x100098ea`). That is the particle's own
matrix, `+0x14`, which the shade draws its unit quad with.

**So the size is laid along the frame's axes, not the sprite's.** Whichever way the
mode turns a sprite inside its frame, its size's x stretches what lies along the
frame's first axis, y the second and z the third; and the sprite's place is the
position channel put through the frame alone, unscaled by the size.

So a mode-0 sprite faces the camera **in the frame's own space** — the position channel
is in that space, and so is the eye the context carries — and comes back out stretched
by the frame. A frame whose axes are all one length draws the square the size channel
asks for, whichever way it is seen, which is every glow on a frame about one point.

**The eye is put there by projection** (*read*). The emitter loop hands
`g_FastProc` slot `0x68` the instance's matrix and the camera's place
(`Effect.dll:0x100080da`), and that slot (`Ngi32.dll:0x100248f0`; `0x1001bfc0` is its
3DNow! twin) takes the translation off the point and then, for each of the matrix's
three axes, the dot product with the axis **divided by the axis's squared length**.
That is the inverse of a matrix whose axes are square to one another whatever their
lengths, which every frame about one direction is and 45 of the 47 `_d`/`_w`/`_h`
triples are; a skewed frame gets the projection, not its inverse. The instance's scale
is in that matrix, so it divides the eye's coordinates as an axis's length does.

### A sprite's mode — *read*, *measured* and *seen*

**A type-3, 4 or 9 block's `+4` is its sprite mode.** The sprite's load copies it to
the `+0xc` of the particle it embeds (`Effect.dll:0x100103d2`: the particle sits at the
sprite's `+0x30`, and the store is to `+0x3c`), and the particle's draw (`0x100093d0`)
bounds it at 3 and jumps four ways on it (`0x100093ed`, table `0x10009918`). This page
had that word as never written; it is written once, as the block loads.

Each case makes a basis in the instance's own space: where the sprite's own x, y and z
go. The shade's quad is the unit square of the sprite's **xy** plane, u running with x
and v with y — corners (−½, ½), (−½, −½), (½, −½), (½, ½) carrying (0, 0.99), (0, 0),
(0.99, 0), (0.99, 0.99) (`Terrain.dll:0x10027a30`–`0x10027b88`) — so the basis says
which way the quad lies and which way its texture runs:

| mode | sprite's x | y | z | where |
|---:|---|---|---|---|
| 0 | the side of *v* | *v* × side | *v*, the unit vector from the sprite to the eye | `0x100093f4`–`0x1000956b`; nothing drawn where *v* has no length (`0x1000943e`) |
| 1 | *d* | *w*, the unit *v* × *d* | *d* × *w* | `0x10009739`–`0x10009835`, *v* here not normalised; nothing drawn where *v* · *d* is exactly ±1 (`0x100097a6`), and the frame about *d* where *w* has no length (`0x10009850`, `0x100038d0`) |
| 2 | the side of *d* | *d* × side | *d* | `0x1000985e`, `0x1000d110` |
| 3 | *d'*, the way it went since its last draw | the unit *v* × *d'* | *d'* × *w* | `0x10009575`–`0x10009734`, a burst particle's alone ([above](#how-a-bursts-particle-is-turned--read-measured-and-seen)); the size scales the basis, not the frame |

*d* is the block's **direction channel**, +76 → +88, lerped straight by the progress
through the window (the particle's slot 4, called at `0x1001077e`) and used as it
stands, not normalised. The **side** of a vector is its horizontal perpendicular
(−y, x, 0), normalised where the vector has a z; where the vector's x is exactly 0 it
is the x axis instead, and where its y is and its x is not, the y axis (`0x1000d119`–
`0x1000d1c8`; the two triples at `0x100247c8` and `0x100247d8`, written (1, 0, 0) and
(0, 1, 0) at `0x1000d060` and `0x1000d080`). It is the rule `Control.dll` builds a
frame about one direction with
([13-control.md](13-control.md#a-frame-about-one-direction--read-and-measured)).

So:

- **Mode 0 faces the eye**, in the frame's space, and comes out stretched by the frame
  ([above](#a-sprite-is-drawn-through-its-frame--read)).
- **Mode 1 is a streak along its direction** that turns about it toward the eye, its
  texture's u running along its length. A bolt's sprites are in it too, the load
  setting it outright (`0x10002932`).
- **Mode 2 is square to its direction**, whatever the eye: a disc, a ring or a lamp's
  face lying flat on what it is fixed to, and edge-on from the side.

*Measured* over the **2013** sprite blocks: type 3 carries mode 0 on **773**, 1 on
**251** and 2 on **521**; all **202** type-4 glows are mode 0; type 9 is mode 2 on
**258** and 0 on **8**; none carries 3. The direction is one of the six axis
directions on all but one block, a type-4 glow's zero, and (1, 0, 0), the frame's
depth, on **1689**; it moves over the window on two.

What the modes are for shows in how the effects are put together:

- **A muzzle flash** is all three. `hero_cannon`: a mode-0 glow at the muzzle and a
  mode-1 flame `NE_Gun01`, sized (5, 3, 3) → (20, 4, 4) and running from 2 to 10 out
  along the barrel, under a header scale of 0.1. `hero_redlaser`: two mode-0 glows, two
  mode-2 discs `NE_Laz_*` square to the barrel, and two mode-1 jets `NE_PFire_*` along
  it.
- **A building's lamp** (`f_smalllight_*`, `f_signlight_*`, `f_blinklight_*`) is a
  mode-2 `lamp` face 0.01 off its surface, a mode-2 `ball_*` 0.02 off, a type-9 half
  sphere bulging off it ([below](#type-9-is-a-half-sphere--read-measured-and-seen)) and
  a mode-0 type-4 glow 0.3 off — on a control point whose direction is the surface's
  normal.
- **`mineglow`** is a mode-1 `shook_b` streak filling its frame's depth and a mode-2
  `shook_bc` disc at each end of it.
- **The construction sign and ray** (`B_Sphere_Sign`, `B_Sphere_Start`) are stacks of
  mode-2 `NE_Plzm01_B` rings square to the sphere's first axis, which stands up
  ([32-builder.md](32-builder.md#what-the-buildings-controller-does-with-the-codes--read-and-measured)):
  level rings falling down the ray.
- **A shock wave** (`env_wave*`, 208 of its 216 blocks) is a mode-2 ring, square to
  its effect's first axis on most.

*Seen*, with the engine drawing the modes as read:

- **The cannon's flash is a flame, not a ball.** "training mission 1 line of fire"
  (9wNogdbFvec), 2:14.6–2:14.8: an orange tongue from the lower right, widest and
  brightest at its base and pointed at its far end. Drawn facing the eye with its
  texture across it, it was a round blob with its bright end away from the gun.
- **The sign's and the ray's rings lie level.** "training mission 3 The field base"
  (DW8XuX10y0U), 230.5–231 s: thin level streaks over the site, rings seen from near
  the ground. Drawn facing the eye they were pale discs standing over it — the
  "faint shell" a round of comparing took for the dome.
- **The lamps show from the side.** "Let's Play - Parkan: Iron Strategy, Part 6.5"
  (9SBZOCWv_vE), 34.9 s, the briefing's 8.5 s: yellow lamps round the Medium Mine's
  landing pad and the generator's recharge pads, and red ones on the generator's
  horns.

### Type 9 is a half sphere — *read*, *measured* and *seen*

A type-9 block is type 3 with one more step in its update (vtable `0x1001e700`, slot 3
`Effect.dll:0x100138c0`): before it tails into type 3's, it writes the particle's
**shape code** (`+8`, which a sprite's constructor leaves at 1):

- the block's **+200** of 0, 1 or 2 gives shape 3, 5 or 6 (`0x100138c8`–`0x100138e7`);
  any other value leaves without drawing;
- the instance's **level**, the context's `+0x60`, goes into the code's top two bits
  (`0x100138ec`–`0x10013909`); a level over 3 leaves without drawing, where a plain
  sprite draws up to 7 (`0x100106e2`);
- the block's **+204** of 0 sets bit `0x8000000` (`0x1001390e`).

`CShade::RenderEffect` takes the code apart (`Terrain.dll:0x100288b7`): shape 1 is the
unit quad, 4 a triangle, and **3, 5 and 6 are three hemispheres** the shade builds once,
in its constructor (`0x10027a20`), at four levels of detail each:

| +200 | shape | segments by level | rings by level |
|---:|---:|---|---|
| 0 | 3 | 8, 6, 5, 4 | 3, 3, 2, 1 |
| 1 | 5 | 16, 12, 10, 8 | 6, 5, 4, 3 |
| 2 | 6 | 24, 20, 16, 10 | 9, 8, 6, 4 |

(tables `0x1009a750` and `0x1009a780`). **The mesh is a half sphere of radius 1 in the
sprite's own space, its pole at (0, 0, 1) and its rim the unit circle of the xy plane.**
A vertex at polar angle θ and φ around is (sin θ sin φ, sin θ cos φ, cos θ), φ running
the whole turn in `segments` steps and θ from 0 to **π/2** in `rings` (`0x1009a7e8`
holds π/2 and `0x1009a218` 2π): each segment is a triangle from the pole to the first
ring (`0x100273b0`) and a quad for every ring after it (`0x100276a0`). Nothing is made
below the rim — it is a true half, not a whole sphere half drawn. Every piece goes to
the layer as its own item with the sprite's one matrix (`0x10028c64`, `0x10028d88`),
and the item's draw flags are 4 (`0x100282a3`), which turns culling off
([07-objects.md](07-objects.md#how-a-material-reaches-the-device--read-and-measured)):
**it is drawn from both sides**.

**Its texture is laid on one of two ways.** With bit `0x8000000` — a block whose +204
is 0 — each vertex takes (u, v) = ((x + 1) / 2, (y + 1) / 2) (`0x100275ff`,
`0x10027959`): the texture is the dome **seen down its pole**, its middle on the pole
and its inscribed circle on the rim. Without it every piece takes the whole texture, a
quad's own (u, v) on each quad and (0.5, 0.99), (0, 0), (0.99, 0) on each triangle
(`0x10028bbe`, `0x10028ce2`).

**So the pole is the sprite's z, which its mode sets**
([above](#a-sprites-mode--read-measured-and-seen)): the direction channel in mode 2,
and the line to the eye in mode 0, where the dome bulges toward whoever looks at it.
The size channel is laid along the frame's axes as a quad's is, but **as radii**: a
quad of size *s* is *s* across and a dome 2*s*.

*Measured*: **266** type-9 blocks in **126** effects. **258** are mode 2 and **8** mode
0 (two each in `B_Sphere_Start`, `B_Sphere_Start_BT`, `exp_m_build_pizdec` and
`exp_m_wing_pizdec`). +200 is 0 on **177**, 1 on **88** and 2 on **1**; +204 is 0 on
**254** and set on the **12** construction domes (`B_Sphere_Main`'s four,
`f_build_sph`, `ws_al_build_sph` and `ws_hm_build_sph`'s two each and one in each
`B_Sphere_Start`). The directions are (1, 0, 0) on 130, (−1, 0, 0) on 77, (0, 0, ±1) on
49 and (0, ±1, 0) on 10. And **122 of the 266 have a twin** in their own effect — the
same material and window, the opposite direction — in **42** effects: two half spheres
back to back, a **ball**, which is what the artists called them (`*_balllight_*`,
`f_gener_ball`), and the construction sphere and the teleports' fields
(`f_teleport_on`, `IMTP_field`) among them.

Where they hang (*measured* over every controller's records): **47** of the 126 effects
are named by a controller — on 275 action-4 records that name one point three times, 53
that name three distinct points, and the 72 action-5 records of the construction sphere
— and the other **79** by none: the eight shield flashes, which a generator's record
names; the hits of the alien lasers and the monsters' plasma on each surface
(`exp_al_las_*`, `exp_an_las_*`, `exp_mn*_pls`), which an `.exp` places on a frame about
one direction; and lamps and ball lights no shipped object carries.

**The generator's ball.** `f_gener_ball`'s two `laser_y_hit` blocks differ in two bytes,
the sign of the direction's x at +76 and +88: (−1, 0, 0) and (1, 0, 0). Both are mode 2,
shape 0, sized (0.3, 0.4, 0.4) under a header scale of 0.75. The effect hangs on
`fr_l_gener`'s `Sign_Type1`, a point named three times whose direction is (0, 0, 8.98),
so its frame's first axis stands up, 8.98 long
([13-control.md](13-control.md#a-frame-about-one-direction--read-and-measured)): the
first block's pole hangs **down** 0.3 × 8.98 × 0.75 = 2.02 m and the second's stands
**up** 2.02 m, and their shared rim is level, 0.4 × 8.98 × 0.75 = 2.69 m out. A ball
5.4 m across and 4.0 m high, 30.8 m over the generator, its `laser_y_hit` star laid on
each half down the pole, so it is brightest at its top and bottom.

**The construction sphere.** `B_Sphere_Main`'s four blocks are two such pairs of
`NE_Shield3`, shape 1 (16 × 6), mode 2, on directions (1, 0, 0) and (−1, 0, 0) of a
frame whose first axis is the world's z and whose axes are the sphere's radius long
([32-builder.md](32-builder.md#what-the-buildings-controller-does-with-the-codes--read-and-measured)):
a whole sphere about the site's centre, the upper half standing over the ground as a
dome and the lower half under it. The first pair runs the window 0.333–0.833 of the
effect's 6 s, shrinking from 1.5 to 1 radii and fading in as its progress to the power
10; the second holds 1 radius at full strength from 0.833 to the end. `NE_Shield3` is a
16-key track over the 64 × 64 textures `2FIELD00.0`–`2FIELD15.0`, blended
`SRCALPHA`/`INVSRCALPHA` at an ambient alpha of 1, and the blocks' phase (−1, 1, 1) is
clocked in seconds: the track plays through once a second. Their +204 is set, so
**every one of the 96 facets of each half carries the whole texture**: a facet at
the rim is 0.39 of the sphere's radius wide and 0.26 high, so the texture's own cells
show a few metres across.

*Seen*:

- **The ball is round.** "Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw),
  64:50: a gold ball between the generator's horn tips, a little wider than high,
  faceted, bright along its top and bottom and darker round its middle, with a small
  bright spot at its centre (the type-4 glow). Part 5 (PfAg6zSe-yM), briefing time
  15 s, and Part 6.5 (9SBZOCWv_vE), 8.5 s, show the same on two other generators.
  The engine drew the top half alone, both blocks on it.
- **The construction dome is tiled.** Part 6, 33:32 and 32:00, and "training mission 3
  The field base" (DW8XuX10y0U), 235.5 s: an opaque blue dome whose facets each show
  the whole cell texture, cyan veins round dark blue cells. The engine had one copy of
  the texture wrapped round the whole dome, a smooth swirl.

The level in the code's top two bits is the instance's, and the next section reads
where it comes from: a dome is at its finest while its effect stands 70 pixels or
more on the screen, or 120 on a building.

### An instance's level — *read*, and *measured*

**One writer, and it is the draw.** Every time the manager draws an instance
(`Effect.dll:0x10007d10`) it asks the shade for a level — `CShade` slot 19,
`Terrain.dll:0x10047fe0`, on the object the manager took from `GetShade`
(`0x10007e6d`) — and puts the answer in the context it hands each emitter's draw,
at `+0x60` (`0x10008084`). Nothing keeps it between draws and no setter reaches
it: the instance has no level of its own. At **8 or over the instance draws
nothing** (`0x10007e79`).

**What the shade is handed**: the camera, the instance's sphere, and the
instance's `+0xc` — the **world class of the manager's owner**, which the
instance's constructor asks the owner for once (slot 11, `0x10007481`). An agent's
class is its archive tag's — `BTLU` 4, `BULL` 9, `WPNS` 2, `STAT` 10 — or its
owner's where something aggregates it, as a building does (3)
(`AniMesh.dll:0x1000314c`–`0x100031c5`); the landscape answers 1.

**The sphere** is the one about the instance's drawing emitters, worked out by
the update (`Effect.dll:0x10008662`–`0x100087aa`): each emitter that is inside
its window answers a sphere, and they are merged two at a time — the larger where
they share a centre or one holds the other, the sphere about both otherwise. The
sounds are merged apart, into a second sphere the draw only tests the eye
against. An emitter's own:

| type | centre | radius, in the block's own numbers |
|---:|---|---|
| 3, 4, 9 | the instance's origin | the longer of the size's two ends as vectors, plus the largest component of the position's two ends (`0x10010515`–`0x100105d8`, at the load) |
| 7, 10 | the origin, less the fall | the longer of the position's two ends, plus the largest size component of either end, plus the largest size jitter, plus the position jitter's length (`0x10001068`–`0x10001178`) |
| 8 | midway between where the particle about to be overwritten left and where the stream is | the same sum (`0x10011434`–`0x10011576`), plus **a quarter of that distance**: half the way from the middle to where the stream is (`0x1001198b`–`0x10011a2d`) |
| 5 | midway along the bolt | half its length (`0x10002b91`–`0x10002bc0`) |
| 1 | — | **none**: the emitter's constructor zeroes the four words (`0x100076e8`, `0x100091a7`–`0x100091b0`), and neither the light's load nor its update writes them, where the same sweep over a bolt and a stream finds `0x10002bc0` and `0x10011a2d`; a radius of 0 is passed over (`0x10008676`) |

Once they are merged the update multiplies the radius by **the length of the
longest of the instance's matrix's three axes** (`0x100087d8`–`0x100088a5`) —
the frame's axis times the size asked for and the header's scale — so a sphere
is in the world's metres whatever frame the effect hangs in. The jitters go in
whole, so it is generous: `tree_light_33a`'s smoke answers 100 + 80 + 4 + 66.3 =
250.3 m on a unit frame, and 751 on the C03 M01 volcano that is placed at 3 (corrected
2026-12-24: a frame of control points [carries the placed scale](#a-sprite-is-drawn-through-its-frame--read)),
so it keeps every puff to 6475 m and not to 2157. An instance whose sphere has no radius is not drawn
at all (`0x10007df3`), and one outside any of the shade's six planes is not
either (`0x10007e2f`). That costs an effect of lights alone nothing: its emitters are
updated by the manager's tick, not by the draw
([below](#which-draw-reaches-a-units-own-manager--read-and-measured)).

**The size the level is cut from is in pixels.** The shade takes the viewport's
width from the camera (slot 4, right less left) and the eye from its matrix
(slot 37). With the eye inside the sphere the size is that whole width; outside
it is

```
size = pixels per radian × atan2(r, sqrt(d² − r²))
```

(`0x100480d9`–`0x10048146`) — the angle the sphere's radius subtends, times
camera slot 27, the viewport's width over its field of view
([10-sky.md](10-sky.md#the-sun-and-the-moon-are-drawn)).

**The window is the drawing camera's own** (*read*). The camera is the one the draw was
handed — the instance's draw passes its own first argument (`0x10007d66`, pushed at
`0x10007e6b`), which the manager's draw had from the landscape's, the atmosphere's or a
mesh's draw — and both of its slots ask the camera's own view, the `CBufferingCamera` at
its `+0x19c`: slot 4 (`0x10083de0`) copies out the view's rectangle (view slot 15,
`0x100820c0`, the four ints at `+0x10`), and slot 27 (`0x100851c0`) divides that rectangle's
width by the view's field (slot 17, `0x10082120`, the float at `+0x234`). Nothing is fixed:

- **the rectangle** is written by view slot 8 (`0x10081ed0`), which camera slot 3
  (`0x10083db0`) forwards to; the view's constructor leaves it (0, 0, 320, 200)
  (`0x100817b1`–`0x100817d8`). `iron3d.dll` gives the cameras it makes — `World3D.dll`'s
  `AddNewObjectToGame` type 5, asked for interface 8 — the rectangle (0, 0, *w*, *h*) of the
  display, `IDisplay` slots 7 and 8 (`services.dll:0x10004ab0`, `0x10004ac0`, its `+0x504` and
  `+0x508`, which the display mode writes at `0x10004eb8`): at `0x10036700`–`0x10036732`, and
  its twin at `0x100369f8`–`0x10036a2a`. Those are two of the ten calls at slot 3 that
  `analysis/slotcalls.py 8 3` finds on a pointer that may be a camera, and the other eight,
  read one by one, set no rectangle: four post message `0x53` or read a float, one draws a
  frame in a colour, two set render states, and one (`Terrain.dll:0x10046917`) pushes three
  arguments where the camera's slot takes one. The landscape sets its reflection camera's
  through the view's own slot 8 (`Terrain.dll:0x1001ff95`), the square of its texture, 256
  under `REFLECTION_SHIFTED` ([03-terrain.md](03-terrain.md#the-reflection-camera--read));
- **the field** is the view's own: 1.0 from its constructor (`0x100814c3`), the value its
  camera part hands it — 1.3 by the hero's camera part's numbers
  ([30-turrets.md](30-turrets.md#a-turret-is-a-turret-a-radar-a-camera-and-a-deflector--measured-and-read)) — and what
  the zoom steps it to through view slot 10 (`0x10081f60`), down to 0.2
  ([30-turrets.md](30-turrets.md#the-zoom--read-and-measured)). The 1.7 this page had for
  "the game's" is the reflection camera's start (`Terrain.dll:0x1001ffd7`), which its draw
  replaces with the scene camera's.

So the level follows the **resolution and the zoom**: through the hero's 1.3 a 1024-pixel
view has 788 pixels to the radian and a 640-pixel one 492, and zoomed to 0.2 every effect
stands 6.5 times the pixels it did. ~~A reflection's draw, if it reaches the managers, cuts its
levels from its own 256 pixels; whether it does is not followed here.~~ **The water's mirror
reaches them** (*read*, 2026-12-17): it draws the landscape's manager with no class asked
(`Terrain.dll:0x1001c921`–`0x1001c93e`), the atmosphere's in the sky's `0x800` pass
(`0x10070cd5`–`0x10070cec`) and a building's or a tree's through the mesh's draw where its
object mask takes the class (`AniMesh.dll:0x10014ccc`), and each instance asks the shade with
the mirror's camera. Under `REFLECTION_SHIFTED` that camera's rectangle is its texture's
square, (0, 0, 256, 256) at any real screen (`Terrain.dll:0x1001ff65`–`0x1001ff95`), its field
the scene camera's (`0x10083ee5`–`0x10083efc`) and its eye the mirrored one: **197 pixels to
the radian through the hero's 1.3**, a quarter of a 1024-pixel view's, from an eye as far
below the water as the scene's is above it. A building's 5 m sphere is not drawn in the
mirror past about 98 m of that eye. Under `REFLECTION` the rectangle is the one slot 23 of
`Ngi32.dll`'s export 302 answers (`0x1001fdf9`–`0x1001fe34`), *inferred* to be the screen's.
What the mirror then shows of a sprite is the liquid's depth's to say
([03-terrain.md](03-terrain.md#what-the-mirror-draws--read-and-measured)).

**Two arms, by the owner's class** (`0x10048174`, the table at `0x10048291`):

| owner's class | the size is scaled by | not drawn | 3 | 2 | 1 | else |
|---|---|---|---|---|---|---|
| 1, 2, 4, 7, 9, 10 — the landscape, a unit, a round, scenery | `RobotDetail`, 1.0, and only under 70 | under **4** (before scaling) | under **8** | under **30** | under **70** | 0 — or 1 where `RobotBestLOD` is 0 |
| 3 — a building | `BuildingDetail`, 1.0 | under **10** | under **40** | under **80** | under **120** | 0 |
| 5, 6, 8, and anything over 10 | — | | | | | the answer is **not written**: the routine returns its local as it found it (`0x10048288`) |

The three settings are `Terrain.dll`'s own page, entries 7, 8 and 14, as compiled
— no `shade.cfg` ships
([10-sky.md](10-sky.md#the-render-settings)) — which the shade copies to its
`+0x1648`, `+0x1644` and `+0x164c` (`0x10046cd6`–`0x10046d32`). No effect
manager's owner answers 5, 6 or 8: every agent is 4, 9, 2 or 10 or takes its
owner's 3. **The atmosphere is 7**: it hands itself to `CreateFxManager` as the owner, the
last of the three words (`Terrain.dll:0x1006f091`–`0x1006f09c`, kept at `Effect.dll:0x100140d1`),
and its slot 11 is `return 7` (`Terrain.dll:0x1006faa0`,
[35-hud.md](35-hud.md#the-sky-is-the-one-object-of-kind-7--read)). The table's seventh entry is
the robots' (`0x10048291`, `0x1004817b`), so **the lightning takes the robots' thresholds**.

**What the level gates** — the five readers of the context's `+0x60`, which a
sweep for that displacement over the module's draws returns, and the manager's
own test:

| reader | what it does |
|---|---|
| the instance's draw, `0x10007e79` | **8 or over: nothing of the instance is drawn** |
| a burst's draw, `0x100015eb`–`0x10001612` | passes a particle over while the level is **more than the particle's detail number** |
| a stream's draw, `0x100120cc`–`0x100120ea` | the same |
| a type-9 dome, `0x100138ec` | the level picks the hemisphere's detail; **over 3 it is not drawn** |
| a sprite and a type-4 glow, `0x100106e2`, `0x100109cb` | not drawn at 8 or over, which the instance's own test has already seen to |

A bolt, a light and a sound do not read it. **So the level thins bursts and
streams**, which matters far more than a dome's quad count. A particle's detail
number is drawn once, as it is made — a burst's at the load (`0x100011d5`), a
stream's as it leaves (`0x10011d5d`) — by the settings page
(`0x1000ec50`): a uniform in 0..1 times its group's "LOD distribution", less its
group's "High quality LOD"
([below](#which-effects-run-the-settings-switch--read-and-measured)). At the
install's `RENDER_QUALITY=2` that is 0 to 3 in groups 0 and 1, 2 to 5.5 in group
2 and 3 to 8.5 in group 3, and the level is 0 to 3, so:

| group | level 1 | level 2 | level 3 |
|---:|---|---|---|
| 0, 1 | a third of the particles gone | two thirds | all |
| 2 | none | none | two in seven |
| 3 | none | none | none |

*Measured* over the 923 effects: of the **1558** burst and stream blocks,
**215** in **111** effects are in groups 0 and 1 and thin from level 1 — 73 bursts
and 142 streams, the chimneys' and volcanoes' smoke and the walkers' dust among
them; **531** in 132 effects are in group 2 and thin only at level 3; and **812**
in 279 effects are in group 3 and never do — group 3's `0x311` "Explode" alone is
on 237 effects. All **266** domes take their detail from it.

How far that is, at 1024 pixels across a field of 1.7, 602 to the radian — through the
hero's 1.3 every distance below is 1.31 times as far, and zoomed to 0.2 6.5 times. A sphere
of 5 m on a robot is whole
within 43 m, at level 1 to 100 m, 2 to 376 m, 3 to 752 m and gone past that; on a
building it is whole within 25 m, at 1 to 38 m, 2 to 75 m, 3 to 301 m and gone
past that. A chimney's smoke is far larger: `smoke_fr_02`'s block answers
124.6 m and its frame's axes are 2.6 long, 324 m, which on a building's arm
stays whole to 1640 m and loses its first third of puffs only from there.
`tree_light_33a`'s 250 m keeps a volcano's smoke whole to 2160 m. So on the
shipped maps it is the small effects that thin and go — a lamp, a muzzle's
smoke, a walker's dust — and the plumes stay whole.

### The generator — *read*, and *measured*

Every random number `Effect.dll` draws comes from one routine, `0x10002220`, and it
is not a library `rand`. **It is the engine's house generator**, the same pair of
16-bit words already read in two other modules — `Control.dll`'s animation jitter
over the state at `0x10042230`
([24-motion.md](24-motion.md#the-jitter-draws-from-a-pair-of-16-bit-words--read))
and the patroller's draw over `0x10066bfc`
([31-packages.md](31-packages.md#the-loop-of-points-0x1002dd90)) — reached here for
the first time as a *routine* rather than inlined. It takes a pointer to a 32-bit state in `ecx`, reads
it as two 16-bit halves, and steps

```
lo = (lo << 1) ^ hi
hi = (hi >> 1) ^ lo
```

returning the new `hi`. That is the `rand16` every caller scales: `0x10002680` is
the convenience wrapper this page already had — `rand16 × v / 65536 − v / 2`, a
uniform in ±half of *v* — and the other callers inline the same step and scale it
themselves (`0x10001ad7` for a burst's spawn, `0x10002dfc` for a bolt, `0x10007f9b`
for the view test's next-test time, `0x1000bf8d` for the random direction,
`0x1000ec50` for the settings page's LOD draw, `0x1000fa8e` for a light's colour
and range jitter, `0x10011d84` for a stream particle's own number).

**The state is a module global, not a per-manager one.** Thirteen copies of it sit
in `.data`, one per translation unit — `0x10023688`, `0x100238c0`, `0x10023b48`,
`0x10023ed8`, `0x10024110`, `0x10024810`, `0x10024a48`, `0x10024c80`, `0x10024eb8`,
`0x100250f0`, `0x10025328`, `0x10025560`, `0x10026c40` — each with two scratch
floats after it that the inlined scaling uses. Each has its own
three-instruction **seeding stub** — `call ngiGetClocks; mov [state], eax; ret` —
and those stubs are exactly the thirteen call sites of the clock import this page
had already found and read as one seeding (`0x10002660` and its twelve twins).
**No instruction in `.text` calls any of them**: a sweep for each stub's address
over every immediate in the module returns nothing, and the address appears once
apiece in a `.data` table at `0x10020058` and on that lists the module's functions
in address order. They are **static initialisers**, which is what `Control.dll`'s
twin of this generator was already read to be — a static initialiser at
`0x10006330` writing its whole dword from `ngiGetClocks`
([24-motion.md](24-motion.md#the-jitter-draws-from-a-pair-of-16-bit-words--read)) —
and the consequence if they did not run is the one that page names: every state
would stay 0, which is a fixed point of the recurrence that draws nothing but 0.

Seven of the thirteen states are ever read; the other six are seeded and never
drawn from. Nothing hands a
manager, a template or an instance a state of its own, so **every effect in the
process shares these seven streams** and a particular particle's jitter cannot be
reproduced from anything the instance holds.

*Measured* on the recurrence itself — and this holds for the other two copies
too, since it is the same map: the map is linear over GF(2),
its matrix has
rank 31, and its minimal polynomial factors as *x* · (*x*+1) · (a degree-7
irreducible) · (a degree-23 irreducible). So after **one** transient step the state
runs a cycle of exactly **1 065 353 089 = 127 × 47 × 178 481** — verified by
stepping the matrix that many times and by none of the three prime quotients
closing it — and the zero state is a fixed point that only ever draws 0. Over a
million draws the mean is 0.4995 of 65536 and the sixteen equal buckets hold
61 728 to 63 034 against 62 500, so it is uniform enough for what it is asked to do.

### Type 4 is a glow sized by the eye's distance — *read*, and *seen*

A type-4 block is type 3 with its own update (vtable `0x1001e754`, slot 3 `0x100109b0`), and
its constructor (`0x100108c0`) keeps one more value: **1 ÷ the block's +200** at `+0x100`
(`0x100108d9`). The update takes the context's eye — which is in the instance's own space
([below](#a-sprite-is-drawn-through-its-frame--read)) — and its length, the eye's distance
from the frame's origin in the frame's units, and multiplies the window's progress by it and
by `+0x100`, holding the product at 1 (`0x100109d5`–`0x10010a14`). It writes that back over the
progress (`+0x1c`), so **everything the sprite draws runs on it**: its place, its size, its
fade, and its phase where +8 is not negative (`0x10010a17`–`0x10010a53`); then it tails into
type 3's draw.

So a glow is near its low size up close and grows with the distance, whole only from +200
frame units on. *Measured*: the buildings' light glows — `glow_y`, `glow_g` and `glow_r` in
`f_gener_ball`, `f_smalllight_*`, `f_signlight_g` and `f_blinklight_r` — all carry +200 = 500
and a size of 0.2 → 9 over a window of 0.75–1. Their effects are made by the load group and
never started, so they run their header's mode 1 to *t* = 1 and stay there at the window's
end: read as type 3 they would stand at size 9 for good.

**A frame of one point named three times is scaled by that point's direction.** The handler's
branch for three equal directions (`Control.dll:0x10002c42`) takes the direction's length,
builds a frame about the unit direction (`0x10003ef0`) and scales it alike on all three
axes by that length (`0x10002c7b`–`0x10002cfd`, `0x10003ea0`); the direction is its first
axis ([13-control.md](13-control.md#a-frame-about-one-direction--read-and-measured)). C03
M02's generator ball hangs on `Sign_Type1`, whose direction is 8.98 long, so its glow's size
9 × the effect's 0.75 scale would be 60.6 m wide. **The effect's scale is in the instance's
matrix** (`Effect.dll:0x10007c90`), so it divides the eye's distance as the direction's
length does: from 80 m the eye is 80 ÷ (8.98 × 0.75) = 11.9 units off and the glow 0.41 of
them, 2.8 m. *Seen* in "Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw, 64:50) and
Part 6.5 (9SBZOCWv_vE, briefing time 8.5 s): a small bright spot at the middle of the gold
ball between the generator's horns
([above](#type-9-is-a-half-sphere--read-measured-and-seen)).

### A phase is where its material's animation stands — *read*, and *measured*

Every drawing emitter keeps a **phase** beside its channels, and the phase is not a
second clock: it is the position in its **material's own animation track** that the
sprite draws at.

The draw takes the phase's **fractional part** (`0x10010817` for a sprite,
`0x10002f96` for a bolt) and hands it, with the material id, to the material
manager's `GetMaterialPhase` — **vtable slot 5, `World3D.dll:0x10003680`**, the
fetch [07-objects.md](07-objects.md#who-picks-an-object-meshs-material-track--read)
names. There it is multiplied by
**the last key's time**, the track's whole length (`0x1000374c`), and the two keys
that bracket the product are interpolated. So the fraction is of the animation as a
whole: 0 is its first key and 1 comes back round to it. A fraction outside 0..1 is
replaced by **0.5** (`0x100036cc`), and the particle draw has already clamped it
into range (`0x1000993f`).

The product is cut to whole milliseconds toward 0 before the keys are sought
(`World3D.dll:0x10003748`–`0x10003753`), and the fetch reads neither the track's mode
nor the material's start stamp: it has no jump table, so the 44 mode-2 tracks — 34 of
them on materials effects name, none on one a wear names — play by the fraction as a loop
does (*measured*), and nothing an effect draws depends on
when its material was loaded
([07-objects.md](07-objects.md#the-start-stamp-is-the-objects-load--read-and-measured)).
The draw asks for **track 0** (`Effect.dll:0x10009989`). What the fetch hands back is
key *i*'s texture and cell, whole, with the masked colours glided toward the next
key's ([How an effect sprite is coloured](#how-an-effect-sprite-is-coloured--read-and-measured)).

How each type works the phase out:

| type | the phase | where |
|---:|---|---|
| 3, 4, 9 | `base + (+12 − base) × x^(+16)`, `base` = max(+8, 0), *x* the progress through the window — or **the seconds since the instance started** when +8 < 0 | `0x100104d4` (the load), `0x100105f0` (the update) |
| 5 | the same from +40 and +44, its exponent fixed at 1.0 | `0x100029f0`, `0x10002a5f` |
| 7, 10 | the progress through the window since the particle's group left — its age **before** it is divided by the life at +28 — over **+32** when +32 ≤ 1, else the fractional part of that × +32; a value at 1 or over is held at **0.99** | `0x10001618`–`0x10001664` |
| 8 | the particle's age **to the power of +32** — or, when +32 < 0, a number drawn for the particle as it left and kept for its life (`0x10011d84`) | `0x10012165`, `0x1001217f` |

*Measured*: **2062 of the 3577** material references the emitters make name a
material whose track 0 has more than one key — 165 distinct materials, the longest
26 frames — so most of what an effect draws is animated art, not a still. And the
phase moves on **all 2013** type 3, 4 and 9 blocks: its end differs from its start
on every one. The commonest settings are `(0, 1, 1)` on **1087** — one pass through
the animation across the window — and `(−1, 9, 1)` on **387**, `(−1, 5, 1)` on 164
and `(−1, 11, 1)` on 116, which are clocked in seconds and run the animation nine,
five and eleven times a second. **832 of the 2013 are clocked in seconds** rather
than by the window. Type 7's +32 is −1 on **350** of its 1161 blocks, which sends
the fraction negative and pins those particles on their material's first key; 1.0
on 131, 0.6 on 297, 0.8 on 159 and 1.5 on 118. All 160 type-10 blocks carry 1.0,
and of the 237 streams 190 carry 1.0, 34 a −1 and 13 a 0.3.

### Type 1 is a light — *read*, and *measured*

Every agent builds a `CLightManager` (`Terrain.dll:0x1007fa40`) and files it in
its interface table as **`0xe`**, beside its material manager as `0xd` and its
effect manager as `0x13` (`AniMesh.dll:0x1000358f`); the effect manager binds
`0xe` at message 4. A type-1 emitter asks that manager for a light record
(slot 12) and then drives it. The record is **Direct3D's `D3DLIGHT2` layout** —
type at +4, colour at +8, position +0x18, direction +0x24, range +0x30,
attenuation +0x38..+0x40, theta and phi +0x44/+0x48, the active bit in +0x4c and
`D3DLIGHT_NO_SPECULAR` beside it as bit 1 — followed by the manager's flags at
+0x50, 1 / range at +0x54 and a mask of the world classes it lights at +0x58
(slots 3, 4, 5, 6, 8, 9, 13, 18 and 21; *derived* from the offsets each slot
writes). The manager's vtable is `0x1009c1f0`, 23 slots. Slot 14 clears flags,
and slot 15 frees a record: it switches it off and flags it `0x40000000` for slot 12
to reuse. No code outside those slots stores into a record
([10-sky.md](10-sky.md#the-scene-colour-is-a-floor-under-every-lit-vertex--read-and-measured)).

Each quantity in the block is a **(start, end) pair lerped by the progress
through the window** (`0x1000f6e0`):

| block | field | measured over the 618 |
|---|---|---|
| +4 | kind: 1 point, flags `0x80000000`; 2 and 5 point; 3 directional; 4 parallel point; 6 point, `0xa0000000`; 7 point, `0x20000000` (`0x1000f649`). `0x80000000` keeps the light to its owner and `0x20000000` keeps it out of the landscape's emulation ([below](#what-a-light-does-to-a-surface--read-and-measured)) | 5 on 416, 6 on 175, 7 on 14, 1 on 12, 2 on 1 |
| +16 → +28 | position, in the effect's frame, then the owner's | (0, 0, 0) on 427 |
| +40 → +52 | direction | `(1, 0, 0)` at +52 on 542 |
| +64 → +80 | colour, RGBA | overbright starts: (3, 2, 0) on 140, (2, 1, 0) on 110 |
| +96 | colour jitter, a spread for each of the four channels: an update adds a uniform in ± half of each, a draw apiece ([below](#a-lights-jitter-is-five-draws-an-update--read-and-measured)) | (0, 0, 0, 0) on 511; the alpha's is 0 on all 618 |
| +112 → +116 | range, its jitter added, × the length of the light's own direction through the instance's matrix (`0x1000f884`, `0x1000f891`, `0x1000fb13`) — the frame stretched by the instance's size times the header's scale, so an explosion's light grows with the explosion — and then **0.01 where it is not above 0** (`0x1000fb7b`–`0x1000fb8c`, a compare against 0.0 at `0x1001e224`; an earlier reading here had "clamped to at least 0.01", and a range between the two is kept) | 30 → 3 on the hero's cannon |
| +120 | range jitter, ± half of it, one draw an update, added before the stretch | 0 on 560 |
| +124..+132 | the three attenuation terms, handed on unchanged: the constant, linear and quadratic terms of a falloff on the share of the range left ([below](#what-a-light-does-to-a-surface--read-and-measured)) | (0, 1, 0) on 447, (0, 1, 1) on 170, (0, 0, 1) on 1 — never a constant term |

### A light's jitter is five draws an update — *read*, and *measured*

The update (`Effect.dll:0x1000f6e0`, slot 2 of the emitter's vtable `0x1001e78c`) first
switches the light: on as *t* enters the window, off as it leaves (`0x1000f703`–`0x1000f74c`,
manager slot 6). It then asks the manager for the record's active word (slot 11,
`Terrain.dll:0x10080660`, record `+0x4c`) and **returns at once when the light is off**
(`0x1000f75a`–`0x1000f76d`). So nothing below runs outside the window, and a light that is
off takes no draw.

**The colour takes four draws, one for each channel, and the range a fifth** — in the order
alpha, blue, green, red, range:

| draw | spread | routine | state |
|---|---|---|---|
| alpha | +108 | `0x10002220`, called at `0x1000f8c7` | `0x10024c80` |
| blue | +104 | the same, at `0x1000f90a` | `0x10024c80` |
| green | +100 | the same, at `0x1000f94d` | `0x10024c80` |
| red | +96 | the wrapper `0x10002680`, called at `0x1000f99f` | **`0x10023688`**, the wrapper's own |
| range | +120 | the step inlined at `0x1000fa8e`–`0x1000facc` | `0x10024c80` |

Each is the house generator's `rand16 × v ÷ 65536 − v ÷ 2`, a uniform in ± half of the
spread *v* ([The generator](#the-generator--read-and-measured)); the 1 ÷ 65536 is the float
at `0x1001e248` and the half the one at `0x1001e21c`. `0x10024c80` is the light emitter's
translation unit's state, one of the seven that are ever read, seeded at `0x10010370`. **The
red comes off another stream**: the compiler kept the wrapper for that one channel, and the
wrapper draws from the state of the unit it was compiled in, the one a header's flag-8
offset and a burst's spawn draw from. The five draws are taken **whether a spread is 0 or
not** — there is no test of the spread anywhere in the routine — so every lit light steps
`0x10024c80` four times and `0x10023688` once an update.

The four colour draws make a vector (`0x100102d0`) that is added to the lerped colour
(`0x1000fa4e`–`0x1000fa71`) and handed to the manager's slot 3, which **stores the four
floats as they come** (`Terrain.dll:0x10080040`): nothing holds the colour to 0 or to 1, in
the emitter or in the manager. The range's draw is added to the lerped range before the
frame's stretch multiplies it (`0x1000faf7`, `0x1000fb13`), and the floor of 0.01 comes last.

**How often.** The update is the instance's, which the manager runs once 100 ms have passed
since its last, or on every tick up to a deadline 50 ms on from its draw
(`0x1000817a`–`0x100081bc`,
[Who hands a manager its time](#who-hands-a-manager-its-time--read-and-seen)). This page
had the first half alone, and a jittered light stepping ten times a second. That is the
pace of an effect **nobody is drawing**: the instance's draw sets the flag that opens the
gate (`0x10007de5`), so a light whose effect is drawn redraws its five on **every pass**,
and shimmers; only an unseen one holds each value for 100 ms. The draw is not per instance
or per window — a light that stays on redraws for as long as it is on. The pass after a
draw always goes through, at whatever frame rate
([Who hands a manager its time](#who-hands-a-manager-its-time--read-and-seen)): **a lamp
shimmers as fast as the frames come**, and nothing in the files sets how fast that is. A
header's flag 1 jitters *t* on the same updates, which moves a light whose colour or range
changes across its window as well.

*Measured* on the C03 M02 briefing ("Part 6", -yNnsqudMzw, 1:30.6 to 1:32.6, 60 frames a
second): the rightmost mast of Enemy 1's Large Factory, lit by its chimneys' `smoke_fr_02`
lights — (2, 2, 0.5) with a jitter of (1, 1, 0.2), and flag 1 with a spread of 0.2 —
followed across **111 frames** as the camera pans, below its fins and clear of the flames.
Its red changes by a median **8.3 %** from one frame to the next and its green by 10 %,
against 2.0 % in red for the rock 40 pixels to its left on the 3840-pixel frame, followed the
same way; 70 of the mast's 110 steps move its red by more than 5 %, and 26 of the rock's.
Taken off a nine-frame mean, its red is correlated **−0.22** with the frame before and −0.23
with the one before that: there is no run of held frames, where a value held for 100 ms —
six frames at 60 a second — would make every lag from 1 to 5 positive. So the game redrew
the chimneys' lights on every frame the recording kept, and it drew at least 60 a second on
that machine. The engine now redraws a drawn effect's jitters on every tick, 60 a second,
and an unseen one's every 100 ms, from a gate it keeps per instance (engine README,
*Stand-ins*, for the streams the draws come from).

*Measured* over the 618 light blocks: **107** carry a colour jitter and **58** a range jitter
— 111 carry either and 54 both — and the alpha's spread is 0 on every one, as the colour's
alpha is, so the first of the five draws moves nothing. By the block's kind:

| kind | blocks | colour jitter | range jitter |
|---:|---:|---:|---:|
| 1 | 12 | 12 | 12 |
| 2 | 1 | 0 | 0 |
| 5 | 416 | 18 | 8 |
| 6 | 175 | 74 | 37 |
| 7 | 14 | 3 | 1 |

All twelve kind-1 lights carry both: the engine glows `eng_rb_07_*`, `eng_rb_08_bottom`,
`eng_rl_06_*`, `eng_rl_07_*` and `engine_rbr_fly_*`. The kind-6 ones span 66 effects, among
them `HelperLight`, `SignLight` and `PointerLight`, the `breath_anl_*` family, the `*smoke*`
and `tree_light*` effects, `hero_helm_light` and `tur_deflectorlight`. The three of kind 7
are `env_lightning` — (1, 1, 2) on a colour that starts at (7, 7, 10), and 10 on a range of
100 — `f_ol_store_w` and `f_teleport_on`.

Every one of them flickers on the vertices it lights
([below](#what-a-light-does-to-a-surface--read-and-measured)). **22 blocks over 19 effects
are of kind 5**, the lights that also draw a disc on the landscape:

- the **construction sphere**, `B_Sphere_Main`, `B_Sphere_Start` and `B_Sphere_Start_BT`, two
  blocks each: (0.3, 0.3, 0.6) on a colour that reaches (5, 5, 10), and no range jitter;
- four **explosions**, `exp_b_be`, `exp_b_be_metal`, `exp_leaf` and `exp_tree_30`: a range
  jitter alone, 0.5, 0.5, 1 and 0.1 on ranges of 10 → 1, 10 → 1, 3 → 12 and 6 → 15;
- twelve **`tree_*`** effects, the burning and the glowing plants: `tree_A_76`, `tree_B_76`
  and `tree_C_76` (0.2 a channel on a white that fades from 5), `tree_firesmoke_71a`,
  `tree_flame`, `tree_flame_06` and `tree_flame_30` (0.1 on (1.2, 1, 0), and 0.03 to 0.2 on
  the range), `tree_light_45a` to `tree_light_48a` (up to (3.5, 1, 1.5) on a magenta of
  (7, 2, 7) to (10, 4, 10)) and `tree_lightDn_79` ((1, 1, 1) on (3, 3, 0.01)).

**No gun's flash carries either**: the other 394 kind-5 lights, `hero_cannon`'s two among
them, have both at 0. On 27 of the 111 the colour's spread can take a
channel below 0 — `tree_lightDn_79`'s blue is 0.01 ± 0.5 — and on 8 the range's can take the
range to 0 or under, where the floor catches it.

### What a light does to a surface — *read*, and *measured*

A light record is **0x5c bytes** in the manager's array (`Terrain.dll:0x1002a1ca`), and
the manager's flags sit at **+0x50** (`0x100808b7`). A light reaches a surface two ways.
**Every lit draw item's vertices are lit with the lights the shade gathered for it**, an
object's batch and a landscape cell alike, by the shade's own lighter; and **the landscape
also takes an emulated disc** from each point light the emulation does not pass over. An
earlier reading here had the second alone, and so had the buildings' lamps, the generator's
ball and `mineglow` light nothing.

**Which lights an item carries.** The shade keeps one list per draw (`shade+0x1914`, handed
out by slot 24, `0x10045e60`), and both draws copy its count and its array into the item
they file, at `+0x120` and `+0x124` (the mesh draw at `0x100457c5`–`0x100457f8`, the
landscape's cell draw at `0x1004482a`–`0x1004485d`). The entries are copies of the records,
0x5c bytes each, in world space: the manager's slot 7 with space 2 (`0x100802f0`) puts the
position and the direction through its owner's placement and leaves the colour, the range
and the attenuation as they are.

**No light is dropped for want of room**, and a map can need them all: *Interception* has 114 to
117 on in a frame, *The Convoy* 215 and *The Lost Key* 206 (*measured*). *Seen* there (Part 7, 0:44 to
0:49): its small cup plants, `s_tree_30`, glow orange wherever they stand. openparkan hands its
shaders one list for the frame, which gives a vertex the same light, a light giving nothing past its
range; until 2026-12-23 it kept the 64 whose reach came nearest the eye, and the cups were dark until
the camera was near. It leaves out only a light whose whole reach lies past the fog's end.

- **For a mesh** (slot 13, `0x100478c0`, which `AniMesh.dll`'s render calls once for the
  object, `0x10014dd0`) the shade walks the registered light managers (slot 22,
  `0x100472b0`, over the registry slot 10 fills, `0x10046de0`), passing over one with no
  light on, and one whose lights are all owner-only unless the object is its owner
  (`0x1004761c`–`0x10047631`). **One more manager is passed over, under bit 1 of the draw's
  mode**: one whose registered object — the registry's third array, `shade+0x18c8` —
  answers class 7 (`0x10047633`–`0x10047653`). The mesh's render sets that bit where the
  agent's byte `+0x200` is set or its own argument carries `0x400`
  (`AniMesh.dll:0x10014d9d`–`0x10014daf`), and the byte is set as the agent is attached to
  a node of its parent whose record carries bit 0 at `+0xc` (`0x10007300`–`0x10007367`).
  **Class 7 is the atmosphere** (*read*): its slot 11 is `return 7` (`0x1006faa0`), it makes
  the light manager it owns (`0x1006f062`), and the sun's two lights are made on that manager
  (`0x1007cf12`), so the manager passed over is the sky's
  ([35-hud.md](35-hud.md#the-sky-is-the-one-object-of-kind-7--read)). **The bit is the
  interior**, and below is what carries it. What such a unit takes instead is its room's: the
  building's glowing faces, as six owner-only lights of the unit's own
  ([24-motion.md](24-motion.md#a-buildings-rooms-light-whoever-stands-in-them--read-measured-and-seen)).
  Of each manager it keeps (`0x100479c0`) a light that is on
  (`+0x4c` bit 0); an owner-only one (`0x80000000`) only when the object drawn is the
  manager's owner (`0x10047a52`); one whose `0x04000000` agrees with bit 2 of the draw's
  mode (`0x10047a66`–`0x10047a81`: a light carrying it lights only a draw carrying the bit,
  which the mesh's render sets under `0x200` of its own argument, `AniMesh.dll:0x10014d98`,
  and no effect's light carries it); and one whose class mask, record `+0x58`, has the bit of
  the object's world class (`0x10047a85`–`0x10047aa9`, against `1 << class` from the table
  at `0x1009b030`). A point light must also have a range that is not 0 (`0x10047ae2`) and
  a sphere that meets the object's — (radius + range)² at least the squared distance
  between the centres (`0x10047b06`–`0x10047b8b`).
- **For a landscape cell** (slot 20, `0x10047bb0`) it keeps every directional light, and
  every point light with a range that is not 0 whose range box meets the cell's
  (`0x10047df8`–`0x10047f8d`); it drops an owner-only one outright (`0x10047c96`) and asks
  neither the mask nor `0x04000000`.

**Who takes no sunlight** — *read*, and *measured*. The byte is the agent's answer to message
21, event 6, *a parent took me* (`AniMesh.dll:0x1000729b`: sub-codes 2 to 9 through the table at
`0x100073a8`, 6 to `0x10007300`; 7, *let go*, clears it at `0x100072ef`). It clears the byte,
asks its own game object for its parent (slot 3) and the part it hangs on (slot 16), takes the
parent's `IAnimation` (interface `0xb`) and asks its slot 29 (`0x10005b40`) about that node with
the flag 2. Slot 29 fills a static block at `0x10025bc8` from the node's 0x130-byte record, and
its `+0xc` is the word at the head of **the node's 38-byte stream-1 record** in its mesh file
(`0x10005b90`–`0x10005ba7`: the record's `+0x12c` and `+8`, ×38) — the node flags word whose
bit 0 [07-objects.md](07-objects.md#nodes-slots-and-levels-of-detail) reads as the interior. So
**an agent hung on an interior node of its parent takes no sunlight**.

- *Measured* over the install's 435 meshes: bit 0 is on **273 of the 1845 nodes**, in **21
  meshes**, every one in `fortif.rlb` (273 of its 516 nodes) and every one named `i*`; none of
  the other nine archives carries it. The control is the same scan finding bit 5 on the 28
  cockpits ([07-objects.md](07-objects.md#flag-bit-5-marks-the-cockpit-which-only-the-units-own-view-draws))
  and bit 2 on 201 nodes, 177 of them with bit 0 the rooms
  ([10-sky.md](10-sky.md#the-weather--read-and-seen)).
- **What hangs there is whatever stands on the node's floor.** The ground contact places a
  machine on the face it holds through `PlaceObjectOnWorldFace`, which makes it the child of the
  face's object at the face's part, the record's `+4` (`Terrain.dll:0x100262f1`–`0x10026314`,
  [24-motion.md](24-motion.md#finding-the-ground--read)). On an `AniMesh` that part is the node
  index the walk-face visitor found the face on — its node counter, `+0x1c`, copied to the
  result's `+4` (`AniMesh.dll:0x10007ef0`, `0x100080ee`–`0x10008107`, `0x1000d1d2`). So a unit, an
  animal or the hero on a building's inside floor is drawn without the sun's two lights, and one
  on a bridge's deck, a roof or the landscape with them. Of `fortif.rlb`'s 15562 walkable level-0
  faces, **8242** are on interior nodes (*measured*).
- **The landscape answers no node** (*read*). Its walk-face query fills the answer with the
  landscape's own id at `+0` — its game object's slot 9 (`Terrain.dll:0x10022527`) — and **−1 at
  `+4`** (`0x1002253c`, stored at `0x1002257c`), where a mesh puts the node.
  `PlaceObjectOnWorldFace` turns away only a part of −2 (`0x10025ff1`), so a machine on open
  ground becomes the landscape's child at joint −1. The landscape's slot 4 is
  `CGameObject::AttachChild` (`0x1008a7a0`, in its vtable `0x1009a468`): it hands the joint to
  the child's `SetParent` (`AniMesh.dll:0x10017510`, kept at `+0xc` and answered by slot 16,
  `0x10017ea0`) and then sends the child event 6. The agent's handler clears the byte
  (`0x10007303`) and **returns on a joint of −1** (`0x10007321`–`0x10007324`) before it asks the
  parent for `IAnimation`. So a unit, an animal or the hero on open ground takes the sun's two
  lights, as every recording shows it.
- **No other attach names a node** (*read*, with its control). An object is hung on another only
  through `IGameObject` slot 4, `AttachChild`. Its three copies, in `Terrain.dll` (`0x1008a7a0`),
  `AniMesh.dll` (`0x10017580`) and `MisLoad.dll`, each send the child event 6, and a building
  hands the call to its agent (`Terrain.dll:0x100569f0`). The install has **1074** calls through
  `+0x10` and **353** of them push three arguments, most of them containers' and hall ways' own
  slot 4. Two ways in separate the attaches from the rest.
  - **What makes an object.** `World3D.dll` exports `CreateObject` (`0x10007cb0`),
    `AddObjectToGame` (`0x10007ea0`) and `AddNewObjectToGame` (`0x10008310`). Each takes a parent
    and a joint and attaches there (`0x10007d56`, `0x10007f93`, `0x10008473`). Their **16** call
    sites, 10 in `iron3d.dll`, 4 in `Control.dll` and 2 in `ArealMap.dll`, pass **−1 at every
    one**. That covers the landscape and the sky, with no parent; scenery, on the landscape; every
    unit and building `CreateObjectFromScheme` makes, on the root (`ArealMap.dll:0x10015536`,
    `0x10015a9a`); a round, on the root; and the cameras and the model views. A factory's host
    building and creation vertex go into the new unit's walker place, not into its attach.
  - **What moves one.** A call at `+0x14`, `DetachChild`, within 80 instructions before a
    three-argument call at `+0x10` in the same function, finds **23** sites. Five of them are
    attaches: `PlaceObjectOnWorldFace`, with the face's part (above); `AddObjectToGame`'s and
    `AddMirrorObjectToGame`'s (`World3D.dll:0x10007f93`, `0x100093f6`), with their caller's
    joint and a network message's; and `Behavior.dll`'s two re-hangs at −1, `0x10014556` and the
    teleport's `0x100145eb`
    ([31-packages.md](31-packages.md#which-paths-a-unit-leaves-a-building-by--read-and-measured)).
    The other 18 are container inserts and hall-way vertex reads. The control is that this search
    finds the two attaches already read.
  - **A loaded game** hangs each object on the parent its saved id names, at the saved joint
    (`LoadObject`, `World3D.dll:0x1000a0da`). So a unit saved on an interior floor loads sunless,
    and a network mirror is hung at whatever joint its host sent.

  So only the ground contact sets the byte: on a building's face, at the face's node. A teleport
  inside a building re-hangs the unit at −1 and clears the byte until the next contact hangs it
  on its floor again (*derived*). **The engine does as read**. A unit on the landscape is sunlit,
  and one standing on a face of an interior node is not
  (`mission_04::the_hero_on_a_buildings_interior_floor_takes_no_sunlight_and_on_its_pod_floor_does`,
  `motion::the_hero_on_mission_01s_bridge_deck_hangs_on_the_bridge_and_takes_the_sun`).
- **Who passes `0x400`** (*read*, with a control). Of the install's **345** calls through a
  `+0x2c` slot, **3** have an immediate carrying `0x400` in the twelve instructions before them,
  all in `iron3d.dll`: `0x1003605c` with `0x5f0`, the placement ghost (`0x10035f50`, from the
  cursor's draw at `0x100582f9`); `0x10041dd1` with `0x7f0`, a panel's view of a unit; and
  `0x1009f187` with `0x5f0`, the designer's and the factory's model view
  ([35-hud.md](35-hud.md#the-sky-is-the-one-object-of-kind-7--read)). The same sweep for
  `0x800` and `0x1000` finds `CCamera::Render`'s two calls and nothing else
  (`Terrain.dll:0x10084655`, `0x100847e8`). `CBuilding::Render` turns a `0x400` it is handed into
  the same bit 1 (`0x10058d9e`), and a mesh hands its flags to what hangs on it as they are; the
  world's own draws pass none.

The mask turns nothing away: the manager's create takes it from a global that a static
initialiser fills with classes 0 to 11, `0xfff` (`0x10080771`, `0x10080d70`), only slot 21
writes it afterwards (`0x10080b00`), which `Effect.dll` never calls — the module has no
call at `+0x54` at all — and the classes the install answers run to 11
([30-turrets.md](30-turrets.md#what-the-outer-cameras-line-meets--read)).

**Neither gather asks `0x20000000`.** So a kind-7 light — `mineglow`, the generator's
ball, `f_recharge_*`, the lightning — is in the list of every object and every cell it
reaches; a kind 6, every building lamp, is in its owner's; and so is a kind 1.

**The vertices are lit by the shade's own lighter, not by the device.** An item's render,
`CStridedPrimitive::RenderVB` (`0x1002fab0`), lights an item whose flags carry `0x10`
(`0x1002fe3d`). That is every mesh batch: the mesh draw adds `0x10` when the batch's stream
table has no colours of its own at `+0x10` (`0x100455d1`–`0x100455f3`), which is stream 16
(`AniMesh.dll:0x100160af`–`0x1001611a`), and **0 of the 435 shipped meshes carry a stream
16** (*measured*). It is also the landscape's cells (`0x414`, `0x10044627`) and the
emulation's own item (`0x14`, below). The render then asks the setting **`UseDXLighting`**,
the shade's page entry 29 (`0x1002fe50`), and when that is 0 it calls slot 8 of the shader
component it was handed, with the item's material, its light array and count, its frame and
its streams (`0x1002ff31`–`0x1002ffa1`), and clears `0x10` (`0x1002ffbc`) so that the device
lights nothing itself on the draw.

**The setting is 0.** The page's defaults write it so (`0x1005fcce`), no `shade.cfg` ships,
the three presets `RENDER_QUALITY` picks between leave it alone (`0x1005fd70` writes
entries 3, 4, 7 to 14, 20, 21 and 24), and no module builds its key: a sweep over the 16
modules for a 16-bit store of the page, `0x1e`, beside a 16-bit store two bytes on finds
the four keys already known — `AniMesh.dll:0x100071ae` (entry 8) and
`iron3d.dll:0x10061736`, `0x1006177b` and `0x10061795` (26, 25 and 30,
[10-sky.md](10-sky.md#the-render-settings)) — and none for 29. This page had its default
as 2, which is its descriptor's first word, a type, and not a value. One trap on the way:
the item's other slot, which a type-0 pass's add calls to learn the vertex buffer the item
will use (`0x10032047`), does clear `0x10` under the same test (`0x1002f995`) — on the way
to its choice only, and it puts the flags back before it returns (`0x1002fa96`).

Slot 8 is `0x1004df70`, and its panic strings name it **`CShade::ShadeIndexedStrided()`**
(`0x100a23bc`). It gives the item two streams of its own, a diffuse and a specular colour
for each vertex (`0x1004e246`–`0x1004e3a1`), and **walks the whole list**
(`0x1004ea36`–`0x1004ee38`; the bound is the item's count and nothing else). A light of
type 1 goes to `g_FastProc`'s entry `+0xc4` and one of type 3 to `+0xc8` (`0x1004ecc9`,
`0x1004ee17`); any other type is the panic *"Illegal light source type"*. `Ngi32.dll`
fills each entry with one of three builds by processor (`0x100164f0`, `0x10018740` and
`0x10014e10` for the point light, `0x10016070`, `0x10018260` and `0x10014940` for the
directional). The point light's, read from `0x100164f0`:

- a vertex **past the range** takes nothing (d² against range², `0x100165bb`);
- nor does one **turned away**: its normal, three signed bytes, is dotted with the vector
  to the light, and the vertex is passed over unless that is above 0 (`0x1001663d`);
- x = (range − d) × (1 ÷ range) is **the share of the range left**
  (`0x10016678`–`0x10016683`, the reciprocal the record's own `+0x54`), and the falloff
  is **a₀ + a₁ x + a₂ x²** on the record's `+0x38`, `+0x3c` and `+0x40` in that order
  (`0x1001669a`–`0x100166ac`): the block's three terms as they stand;
- the vertex's diffuse sum takes **material diffuse × light colour × cos θ × falloff**
  (`0x10016762`–`0x1001678a`), and, where the item wants a specular and the light is not
  flagged against one (`+0x4c` bit 1, which the manager's slot 18 sets and clears,
  `0x10080a60`), its specular sum takes **material specular × light colour × falloff × sᵏ**
  (`0x100166b5`–`0x10016750`, read through): s is the way to the light mirrored in the
  normal, 2 (n · L) n − L over the length of L, against the vertex's unit vector to the eye;
  a vertex it is not above 0 on takes none (`0x10016705`); and it is squared `power − 1`
  times (`0x10016719`–`0x10016727`), so k is 4, 8, 16 and 32 at the shipped powers 3 to 6.
  **No effect's light is flagged against a highlight**: a light is made with the word 0
  (`0x1008076a`), slot 18 is what sets the bit, and `Effect.dll` never calls it. Its light
  emitter calls the manager's slots 12, 13, 6, 11, 8, 9, 3 and 4 (`0x1000f694`–`0x1000fbb8`),
  and a sweep of the whole module for a call through `+0x48` finds **none**, where the same
  sweep finds 91 through `+0x18` and `+0x34`, the emitter's at `0x1000f6a2`, `0x1000f6b1` and
  `0x1000f730` among them. The one light that is flagged is the sun's second
  ([10-sky.md](10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)).

That is the lighting `D3DLIGHT2` describes, which the record's layout already said. The
range and its reciprocal are put into the item's own units first (`0x1004ead5`,
`0x1004ec5f`) and the position into its frame (`0x1004eb49`–`0x1004ec03`).

When the list is done each vertex's colour is **its sum plus the material's ambient, held
up to the scene colour** (`0x1004f225`–`0x1004f23d`: `g_FastProc`'s `+0x50` adds the two and
then takes the larger of that and the scene colour, channel by channel, in all four of its
builds — [10-sky.md](10-sky.md#the-lit-colour-is-the-games-own--read-and-measured); this
page used to add the scene colour in), each channel through the knee the sprites' colour has:
as it is up to 1, c ÷ 6 + 5 ÷ 6 above, and 2 from 7 on (`0x1004f25a`–`0x1004f3cd`). What
a channel then has over 1 is **moved into the specular colour**, and the diffuse held at
1 (`0x1004f3e5`–`0x1004f4a5`); the specular is scaled in its turn, 0.8 of it up to 1,
0.1 of it plus 0.7 above, and 1 from 3 on (`0x1004f4c3`–`0x1004f648`). The alpha is the
material's ambient alpha times the item's fade, and the specular's alpha carries the fog
factor. The device adds a vertex's specular after the texture
([37-designer.md](37-designer.md#the-scan-bands--read-and-seen)), so **light past 1
whitens a surface rather than stopping at its texture**.

So a lit vertex, before the knee, is

```
rgb = max(scene colour,
          material ambient
          + material diffuse × Σ light colour × cos θ × (a₀ + a₁ x + a₂ x²))      x = (range − d) ÷ range
```

with the sun's two directional lights in the same sum at a falloff of 1: their routine
takes the cosine against the record's direction and no distance (`Ngi32.dll:0x100160c0`–
`0x1001615f`). A batch that
takes a lightmap has had its diffuse made 0 before this
([07-objects.md](07-objects.md#how-a-lightmapped-batch-is-drawn--read-and-measured)), so
no light's diffuse reaches it.

*Measured* over the 618 light blocks: the triple (a₀, a₁, a₂) is (0, 1, 0) on **447**,
(0, 1, 1) on **170** and (0, 0, 1) on **1**, `env_lightning` — nothing but 0 or 1 in any
of the three, and **never a constant term**, so every light is nothing at its range. A
(0, 1, 0) falls in a straight line from the light's colour to nothing; a (0, 1, 1), x + x²,
starts at twice the colour. The colours go well past 1 — (3, 2, 0) on 140 blocks, (13, 12, 0)
on an explosion — so the knee and the specular are what a vertex near a light shows.

*Seen* on C03 M02 ("Let's Play - Parkan: Iron Strategy, Part 6", -yNnsqudMzw, 0:52–0:56):
Enemy 1's Medium Mine stands violet about its drill — its two pillars, the underside of
its upper platform and the face of its tower toward the drill — over the red scene colour,
and nothing of the ground does. `mineglow` is what hangs there: a kind 7, blue (0, 0, 0.9),
(0, 1, 1), its range the block's 7 times the length of the drill's frame, 30.6. Lit by
this reading the engine's frame shows the same three surfaces violet, where before it
showed none; the red rock about the mine shows nothing of it in either. At 0:52.2 one flash
whitens the rock and the mine together for two frames; that it is `env_lightning`'s light,
(7, 7, 10) and a kind 7, taken through the knee into the specular, is *inferred*.

**The masts of a Large Factory are yellow where a chimney's flame is mirrored** — *measured*
and *seen*. On the same briefing, at 1:44.5 (briefing time 61.8 s), each mast of Enemy 2's
Large Factory is lavender on its north face, red where the camera looks at it and
yellow-orange on its south face, and at 1:31.6 (48.9 s) Enemy 1's are yellow down their
south faces from the west, where five seconds on, from the south-south-west, the middle one
is red all round: the yellow moves with the eye, so it is a highlight. Two things make it:

- **the skin.** A mast is an eight-sided prism of 16 triangles wearing `B_PLT_01`: diffuse
  (208, 203, 191), no ambient, and a specular of **(255, 245, 239) at power 3**. Of the
  factory's 438 batches 118 wear a `B_PLT` skin with that specular (`_01`, `_02`, `_03` and
  `_06`), 210 a skin of (10, 10, 10) or (11, 11, 11), and 103 one with none. Its texture
  `PLT_01.0` is a white panel beside a red one, so a white face shows a light's own colour;
- **the lights.** The load group hangs `smoke_fr_02` on each chimney's three control points
  ([13-control.md](13-control.md#a-buildings-load-group--read-and-measured)), and its second
  emitter is a light of kind 6: (2, 2, 0.5) with a jitter of (1, 1, 0.2), attenuation
  (0, 1, 0), and a range of 15 through a frame whose first axis is the point's own vector —
  3.73 long on `Smoke_w` and 2.6 on the other two, so 56 over the middle chimney and 39 over
  its neighbours, at the chimneys' tops, 30.7 apart. A top vertex of one mast is 28 from the next
  one's flame, and takes its colour on the specular at 11/39 or 28/56 of it where the eye
  stands in the mirror; the bottom vertices are out of range, and the device carries the two
  down the face.

The lavender is the sun's second light on the diffuse, and only there; the engine had taken
its highlight too, and no point light's. With both put right its masts read, left to right
across the first one at 61.8 s, (99, 26, 47), (168, 15, 26) and (230, 89, 44) against the
recording's (94, 23, 43), (142, 15, 26) and (224, 90, 47), where it had (192, 78, 138),
(168, 15, 27) and (150, 15, 25)
([10-sky.md](10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)). The factory's
`f_smalllight_y` lamps, which an earlier reading here gave the yellow to, have a range of
3.5 and stand 2.5 over the ground: they reach no mast.

**A Large Factory's roof is blue under its deflector** — *read*, *measured* and *seen*. The
"antenna" on each Large Factory's roof is its deflector part. The part runs its own load group
([13-control.md](13-control.md#a-buildings-load-group--read-and-measured)), which hangs two
`deflector` sparks on the vanes. Each spark's third emitter is a light: kind 7, (0, 0, 0.9)
with the terms (0, 1, 1), its window 0.75 to 1 of a 1 s mode 1. Its range runs 0 → 7 along the
vane's frame, whose first axis is 4.85 long, so 33.9 at rest. That reaches the whole roof, at
nearly twice the colour by the hub. On C03 M02 the two factories carry two each (*measured* on
openparkan). The briefing frames this page first set beside the engine's, on 2026-10-03,
showed the roof violet-blue in the recording and not in the engine, and `mineglow` stronger
there. A part's load group has run here only since 2026-12-13, so the roof's difference was
that (*inferred*); which later change closed the mine's was not traced. Set against them again
at the briefing times that match the recording's frames ("Part 6", -yNnsqudMzw), mean colours
over the same areas:

| recording | briefing | area | recording | engine |
|---|---|---|---|---|
| 1:37.7 | 55.4 s | Enemy 1's roof by the deflector | (126, 13, 100) | (125, 13, 101) |
| | | the roof further from it | (127, 12, 43) | (127, 13, 55) |
| | | the roof out of its reach | (84, 15, 24) | (80, 15, 23) |
| 1:31.6 | 49.2 s | the roof's band before the deflector | (104, 12, 49) | (101, 12, 50) |
| 0:54.0 | 11.6 s | Enemy 1's Medium Mine, its upper platform's underside | (103, 20, 95) | (101, 22, 92) |
| | | its tower's face | (55, 20, 38) | (53, 22, 37) |
| | | its left pillar | (63, 37, 77) | (61, 35, 72) |

So the roofs and `mineglow` agree to a few units. `mineglow`'s range is 7 along the drill's
30.59, 214, so its (0, 1, 1) is past 1.5 over the whole mine. The recording runs 42.4 s ahead of
the briefing in these frames, ± 0.1, which is where an engine frame correlates best with the
recording's (0.78 to 0.80). The 42.7 s used above puts the camera a little off on a narrow
band.

**What lights the prologue's ground** — *read*, *measured* and *seen*. In C01 M01's briefing
("tricky tellus prologue and mission 1", GOg6Dy_K-F8, recording 76 to 79 s for briefing 72 to
75 s, matched the same way) the near ground was two to three times as bright in the engine as in
the recording, while the fogged hills agreed. Nothing that falls with distance did it. It is
**the sun's place**, and the clock that puts it there:

- C01 M01's sky is one of the two that declare a 24-hour day; C05 M02's is the other. The sun
  starts at 00:00 and 22:00 and stops at 20:00 and 24:00, and the clock opens at 09:55
  ([10-sky.md](10-sky.md#how-a-keyframes-clock-becomes-an-event-time)).
- The game scales a stamp by its day in **32 bits**. A two-operand `imul` keeps the product's
  low half, and an unsigned `div` takes that over 86400 (`Terrain.dll:0x1006d545`–`0x1006d553`;
  the same at `0x1006d248`, `0x1006d3a8`, `0x1006dee5`, `0x100707bc` and `0x1006fb29`). On an
  86400 s day a stamp past 13:48:30 overflows. So 20:00 falls at **06:11:29**, 22:00 at
  **08:11:29** and 24:00 at **10:11:29**.
- At the first takt the clock runs from 00:00 to 09:55. It fires the first start, that start's
  stop and the second start. The sun that is up is the second: started 6211 s back, given the
  7200 s to the 24:00 stop, which now lies inside the day and counts. At briefing time 73.5 s it
  is 87 % through its arc, **8° up** and setting. Taken whole, the stamps had kept the first sun
  up, at the top of its arc, 60° up.
- A flat face takes 1.3 × sin 8° = 0.19 of red from the main light. The scene colour, (85, 20, 0),
  holds that at 0.33. So the near ground shows its texture times the floor, where the engine had
  it at full sun.

*Measured* over the install: of the 29 skies' 656 keyframes, the 32-bit product differs from the
whole one on **8**. They are the last four of each 24-hour sky's five. On every other sky the day
is at most 2400 s and no stamp comes near 2³². Both 24-hour skies belong to briefing-only
missions, *The Prologue* and *The Epilogue*, and their five keyframes carry the same colours. So
the wrap moves the sun and nothing else. The engine now scales a stamp as the game does
(`parkan_sim::sky::stamp_seconds`). Its frames against the recording, mean colours over the same
areas:

| recording | briefing | area | recording | before | after |
|---|---|---|---|---|---|
| 1:17.5 | 73.5 s | near ground, left | (31, 8, 1) | (79, 18, 0) | (34, 9, 0) |
| | | near ground, middle | (19, 5, 1) | (51, 13, 0) | (22, 6, 0) |
| | | middle ground | (43, 11, 1) | (90, 21, 0) | (42, 10, 0) |
| | | the Large Factory's front | (104, 17, 4) | (182, 41, 1) | (104, 16, 1) |
| | | the rock pile | (119, 29, 6) | (82, 24, 6) | (121, 30, 5) |
| | | far hill | (146, 42, 9) | (144, 38, 0) | (144, 38, 0) |
| 1:16.0 | 72.0 s | near ground, left | (42, 8, 0) | (91, 16, 0) | (43, 9, 0) |
| 1:19.0 | 75.0 s | near ground, middle | (50, 12, 0) | (152, 34, 0) | (51, 12, 0) |
| | | the left foreground | (44, 8, 1) | (86, 15, 0) | (44, 8, 0) |

The far hills are the fog's, and the wrap leaves them alone. The control is in those rows:
whatever moved the near ground had to leave them be, and the sun's place does. And it is not a
dimming. The rock pile faces the camera, and the low sun stands behind the camera, so the pile
went the other way: (82, 24, 6) to (121, 30, 5), against the recording's (119, 29, 6). **The sky is
not this.** It is (135, 49, 139) in the recording at 73.5 s and (99, 8, 59) here, before and
after alike, and what makes it bluer is not followed here
([10-sky.md](10-sky.md#the-dome)).

**Direct3D's lights are built, and not reached.** `RenderVB`'s other branch — taken when
`UseDXLighting` is not 0, the camera's infrared is off (bit 0 of the block the shader
component's slot 7 answers, `0x1002fe79`) and the item is not one whose `+0xf4` carries 8
while its `+0x100` is neither 0 nor 2 (`0x1002fe98`–`0x1002ff04`) — calls `0x10030620`
(`0x1002ff27`). That
builds the device material
([07-objects.md](07-objects.md#how-a-material-reaches-the-device--read-and-measured)) and
then hands the device **the first eight lights of the item's list**
(`0x10030972`–`0x10030993`): for each a `D3DLIGHT7` on the stack — the type; the record's
colour as both the diffuse and the specular, the specular black on a light flagged
against one; a type 3's direction, or else the position and the range; and **the three
attenuation terms in reverse**, the record's `+0x40` as the constant term, `+0x3c` as the
linear and `+0x38` as the quadratic (`0x10030b40`–`0x10030ba9`) — then `LightEnable(i, 1)`
through a cache (`0x10030f60`, the call at `0x10030f95`) and `SetLight` at `0x10030be6`,
the render interface's `+0x94` on the copy at `0x100a5d40`. The slots past the list are
switched off. Direct3D 7 divides by a₀ + a₁ d + a₂ d² on the distance itself, so the
reversal makes a (0, 1, 0) 1 ÷ d and a (0, 1, 1) 1 ÷ (1 + d): a different falloff from
the lighter's, for whoever turns the setting on.

An earlier reading here had **no** call at `+0x94` landing on a render interface, and so
nothing ever setting a Direct3D light. The call is there; what keeps it from running is
the setting. The four `for i in 0..7` loops it had found, which zero the cache and call
`LightEnable(i, 0)` in each pass's render (`0x1003dbd5`, `0x1003df55`, `0x1003e348`,
`0x1003f281`), are that builder's other half. `Ngi32.dll`'s `SetLight` forwards to the
device's own at `[device+0x48]` (`0x10008b50`) and its `LightEnable` to `+0xb0`
(`0x10008b20`), `IDirect3DDevice7`'s; the exported `n3dSetLighting` is a stub (`ret 8`,
`0x100025a0`).

**The landscape's disc: `EmulatePointLights` (`Terrain.dll:0x1002a130`).** It walks the
draw's list and reads six fields of a record and no more: the type +4, and it skips
anything but a point light (`0x1002a1da`); the flags +0x50, and it skips a light with
`0x20000000` (`0x1002a200`); the colour +8..+0x14 (`0x1002ad33`); the position +0x18
(`0x1002a3f3`); and the range +0x30 (`0x1002a59c`, `0x1002a7d1`, `0x1002a804`). It does
not read the attenuation, the direction or the reciprocal of the range, which are the
vertex lighter's.

**The range is a hard cut, twice.** A triangle is dropped when the light's distance to its
plane is past the range (`0x1002a59c`, the absolute distance: a light behind the face counts),
and again when the light stands past the range outside any of its three edges' side planes
(`0x1002a7d1`): each edge's outward normal m = normalise(edge × n), with the face's
n = normalise((v₁ − v₀) × (v₂ − v₀)) (`0x1002a37f`, `0x1002a6be`–`0x1002a77d`). An earlier
reading here had the second test as "no vertex within range".

What stands in for a falloff is **an extra additive pass**. The light is projected onto the
triangle's plane, its foot C = P − d n, and a **square of half-side r = sqrt(range² − d²)**
(`0x1002a804`–`0x1002a907`) is spanned by U = r m₀, the outward normal of the edge from the
first vertex to the second, and V = r (m₀ × n) (`0x1002a946`, `0x1002a994`, `0x1002aa2d`):
corners C + U + V, C − U + V, C − U − V, C + U − V with (u, v) (0, 0), (0.99, 0),
(0.99, 0.99), (0, 0.99) (`0x1002aacf`–`0x1002ac1b`). It is clipped to the triangle by the
three edge planes, a Sutherland–Hodgman clip that lerps the (u, v) (`0x100504a0`,
`0x10050420`), and fanned from its first corner (`0x1002afc3`). The pieces of one light over
one batch are one draw item, its frame the batch's (`0x10029960`), depth tested and not written
(`0x1002ad1f`), each corner moved along the eye ray so its depth in the item's pass falls by
8/65535 (`0x1002ec90`: s = K₁ ÷ (K₁ + K₂ z), K₁ = 65535 n f (z₁ − z₀), K₂ = 8 (f − n)), and
filed in **group 1, layer 3** (`0x1002b438`) — after the opaque scene, before the
see-through surfaces and the effects' sprites. The vertices stay in the batch's frame and the
light is brought into it (`0x1002a410`); the range is not scaled there.

The item's material is the shade's light template — `shade+0xc18`, copied to the item's
`+0x70` at `0x1002ae5e` — which is **material 0 of `system.rlb`'s `shade.wea`**, loaded through
the shade's own manager at `+0xc14` (`0x100420c9`, `0x1004690b`): **`LIGHT1`**, flags 8 (mode
2, additive), its texture `LIGHT1.0` 128 × 128 ARGB4444, white, its alpha 255 at the centre
falling to 0 at the rim. The light's colour **divided by its own length** goes into the
template's ambient rgb (`shade+0xc2c`, `0x1002ae12`) and **0.25 × min(length, 2)** into its
ambient alpha (`shade+0xc38`; the clamp at `0x1002adb4`–`0x1002adc1` comes before the × 0.25
at `0x1002ae35`, so the alpha is at most 0.5 — an earlier reading had min(0.25 × length, 2)).
The item's flags are `0x14` and its own light list is empty (`0x1002acd9`, `0x1002ace6`,
`0x1002acf3`), so the lighter above gives each of its vertices that ambient, **held up to the
scene colour**: ~~the scene colour plus that ambient~~, as this page had it until 2026-12-23, is
the sum the lighter does not make (below, "What took the last tenth"). So on the disc the shape of the falloff is a texture across the square, and the
overbright is the colour's length rather than its components.

**The disc's plane is off by the normalise's error** — *read*, *measured* and *seen* (2026-12-24). The n above
is made unit by `g_FastProc`'s `+0x34` (`0x1002a3df`), and with SSE that slot is `Ngi32.dll:0x1001d7b0` or
`0x1001d7f0`. Both sum the squares, hold them to `0x02200000` from below, take `rsqrtss` and multiply, **with
no Newton step**; the slot before it, `+0x30`, has one. So n is 1 + ε long, |ε| up to 1.5 ÷ 4096, by the
square of the face's cross product alone. C = P − d n with d = n · (P − v₀) then lies 2 d ε past the
face's plane, and the whole square with it: under the ground where ε is above 0, over it where it is below.

The nudge lifts the item by a share k z of the way to the eye, k = K₂ ÷ K₁ = 2.74 × 10⁻⁴ a unit of depth. A
point of the ground at depth z, the eye h over the face's plane, so shows the disc only where 2 d ε ÷ h < k z.
**A light high over the ground leaves a face dark near the eye**, out to z = 2 d ε ÷ (h k), and lights it
beyond. Low over the ground d is small and nothing shows, which is every explosion. A corner behind the eye is
nudged the other way, z being below 0 for it (`0x1002ef2b`–`0x1002ef50`), so k z holds at every point in view
however the face's corners lie.

*Seen* in *The Epilogue*'s briefing (C05 M02, "Part 10", hR6FlNr1H38, 18:39–18:44 and 19:03.8): the lamp by
the saucer stands 45 m over flat ground, the eye 1.64 m, and as it pulses white one long wedge with straight
edges stays dark. It is `FINAL`'s landscape face 1699. Its neighbours 1698 and 1700 have the same flags, surface
and texture, and are lit. Over 12 moments, the share of the disc's light the recording has on each face, by
depth from the eye:

| face | ε, AMD | dark to | ε, Intel | dark to | 3–6 m | 6–9 | 9–12 | 12–15 | 15–18 | 18–22 | 22–27 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1699 | +8.1 × 10⁻⁵ | 16 m | −6.9 × 10⁻⁵ | — | −0.66 | −0.11 | 0.02 | −0.03 | 0.81 | 1.49 | |
| 1698 | −7.5 × 10⁻⁷ | — | −1.5 × 10⁻⁴ | — | 0.88 | 1.07 | 1.04 | 1.15 | 1.11 | 1.29 | 1.28 |
| 4890 | −6.1 × 10⁻⁵ | — | +1.9 × 10⁻⁴ | 46 m | | | 0.96 | 0.87 | 0.90 | 0.87 | 0.83 |
| 2126 | +2.7 × 10⁻⁵ | 5 m | +1.7 × 10⁻⁴ | 34 m | | | 1.39 | 1.14 | 1.22 | 0.47 | |

**ε is the processor's**: `rsqrtss` promises its error and no more, and Intel's and AMD's answers differ. Intel's,
by the table the Bochs emulator carries, sinks the wrong faces. AMD's puts 1699's edge at 16 m and leaves the
others lit, as the recording has them, so **the recording was made on an AMD machine** (*inferred*), and on an
Intel one the wedge is other faces. AMD's takes the exponent's parity and the mantissa's top 12 bits, and
answers 12. The values are from two published dumps, of a Zen 2 (AnyPS5's pull request 23747) and of a Zen 4
(skia-rust's 27), which agree on all 8192. *Measured* on them: each octave is exactly a coarse table of 256, by
the top 8 of the 12 bits, less a fine one of 16 × 16, by the top 4 and the last 4. openparkan has them so
(`parkan_sim::estimate`), whatever it runs on, and draws the wedge where the recording has it at 11, 13.4, 15
and 35 s. Other users of the slot are not gone through for what the error does there.

**Which lights draw a disc.** Of the cell's list, the point lights without `0x20000000`:
kinds 2 and 5, **417** of the 618 blocks — the explosions, the guns' flashes, the burning
trees and the construction sphere. Kind 7's 14 light the landscape's vertices and draw no
disc, and kinds 1 and 6 never reach a cell. A kind 2 or 5 does both: its disc lies over
vertices it has already lit.

**What switches the disc on.** The landscape's cell draw calls the routine under `0x200` on
the word `+0x3c` of the record its face source (`shade+0xcac`, slot 4) answers for a face
(`0x10043ac7`, `0x100440bc`, `0x10044355`, `0x10044d95`, gated at `0x100444cb`–`0x10044507`;
the local the word goes into, `[ebp−0x38]`, is written there alone and read at those four, each
an `and` with `0x200`). **That word is face field 0** — *read*, and *measured*:

- **The face source is the landscape's face query.** `CShade::StartMeshRender`, the shade's slot
  5 (`0x100437c0`), asks the object it is handed for interface 1 into `+0xcac`
  (`0x100437ff`–`0x10043813`), and the landscape's draw hands it the landscape itself
  (`0x1001b95e`, the outer object at `this − 0x138`); the landscape answers interface 1 with its
  sub-object at `+0x13c` (its `QueryInterface`, `0x1001a120`, case 1 at `0x1001a1d6`), whose
  vtable `0x1009a3c4` the constructor installs (`0x10016e9b`). Its slot 4 is `0x1001a470`.
- **What it answers is its own block, `this + 0x18`** (`0x1001b0ef`–`0x1001b0f5`), filled for
  the face asked: the face's pointer from the per-face table at `this + 0x13c` — eight bytes a
  face, a pointer into the block's 28-byte face records (`[block + 0x6c] + 0x1c i`,
  `0x1001e640`–`0x1001e660`) and the block's index — and from it **`this + 0x54`, the record's
  first dword, copied whole at every ask** (`0x1001a52c`–`0x1001a531`). The answer's `+0x3c` is
  that dword: field 0 in its low word, field 1 in its high. Its `+0x18`, the material the draw
  fetches beside it (`0x100444e5`), is the record's byte at `+4` under the ask's `0x100`
  (`0x1001ad83`–`0x1001ada1`), the face's own layer-1 material.
- **Every face carries the bit.** *Measured* over the 33 maps: field 0 carries `0x200` on **all
  275882 faces** (173827 at level 0). The control is the same count finding the bits that vary
  where [03-terrain.md](03-terrain.md#the-face-record-28-bytes-14--uint16) puts them: `0x004` on
  32450, `0x008` on 3630, `0x2000` on 6102. The faces a building's insertion lays carry it too:
  the footing's are written `0x300` as a dword (`0x1000d9d8`), and a cut face's pieces take the
  cut face's own flags ([03-terrain.md](03-terrain.md#what-a-basement-face-wears--read-and-measured)).
- **Nothing clears it.** A sweep of `Terrain.dll` for every `or`, `and` and `xor` of a whole
  word with `0x200`, `0xfdff` or `0xfffffdff`, of a high byte with 2 or `0xfd`, and any `bt?`
  of bit 9 finds no store into a face record: the 21 `and`s with `0x200` are tests; of the 21
  `or ?h, 2`s, 17 are stored to a local and one pushed as an argument, and the three past
  `0x10090000` are in the statically linked runtime; and the one `and ah, 0xfd`
  (`0x10084732`) is a camera's `+0x164`. The control is the same sweep finding the two stores
  the insertion is known to make into a face's high bytes: the footing's `or ah, 0x80`
  (`0x1000da02`) and the edge link's `or ch, 0x80` (`0x1000c8e7`).

So every face the cell draw reaches lets the disc on, a footing's among them, and only the
setting below turns it off. openparkan lays the disc over the shipped faces and over the
footings' bands; a cut face's pieces outside a building's contour it still takes whole or not
at all, by where the face's centre falls. The faces are those of the level each square is drawn
at, since the call is the cell draw's own. openparkan laid it on level 0's everywhere until
2026-12-23, and from C04 M01's landing site, three squares from the hill with the geyser, the
geyser's light hung over the crest in two pale sheets, on shoulders that level 1 does not have.
*Seen* in "Let's Play - Parkan: Iron Strategy, Part 8 "Brute Force"" (Q5lESz4E-dw, 1:12): a thin
strip on the ground.
*Rendered* 2026-12-20: `exp_b_st_mis`, what `fm_h_01.exp` (radius 15) plays on stone, started on
the ground 60 m ahead of the hero on C03 M02's opening night, its light's reach 15 × the radius ×
the header's 0.3, 67.5 m, running down to a third over 0.7 of its 3.5 s, drawn 1440 × 1080 against
the same frame without it: the ground about it and the hill's face behind it gain (+56, +45, +23)
on average at 100 ms, (+25, +20, +12) at 300 ms and (+7, +12, +4) at 600 ms, an orange pool; the
ground off to the left, past its reach, and the sky nothing. (The disc was still drawn with the
scene colour added then, so these run high.) The
shade's `+0xcc4`, which every call also waits on, is settings entry 3, **`EmulatePointLight`**
(`0x10046c7a`, the page's values at `0x100a6cac`): 1 as compiled, 1 again under the two
upper presets and 0 under the lowest, `RENDER_QUALITY=0` (`0x1005fd9c`, `0x1005fe23`,
`0x1005fea7`); the install's 2 leaves it on.

**What the recordings show of it** — *measured*, 2026-12-20.

- **Part 6 at 11:14 shows no light's pool** ("Let's Play - Parkan: Iron Strategy, Part 6",
  -yNnsqudMzw). This page had there "an orange pool of light on the ground about a warbot as it is
  hit". The player flies *SFC-2 Comm. Center*, its target panel on
  *MTW-3 Warrior* at 34 m at 674.5 s, and the orange is a **red laser's bolt**. It is a straight
  band, red over a yellow core as `NE_Laser_R` lies over `NE_Laser_Y`, and it widens toward the
  cockpit's top edge as a beam of one width does seen from its own gun: on the 960 × 720 game
  view at 673.83 s it is 80 px across 50 px under the top and 21 px at its far end, 320 px lower,
  where it meets the ground short of the warbot. Over 673.93–674.03 s, where the band crosses the
  warbot, the green-over-blue excess, which takes the orange and leaves the night ground at −2 to
  −13, is 48 to 85 within 20 px of the band's line, about 20 at 80 px and nothing past 160 px, and
  the ground about the band's far end carries none. The bolt's hit there, `exp_l_st_las_r`,
  lights 1 m falling to 0.1 m. What reads as the warbot lit orange is the band laid over it and the
  warbot's own orange-and-green livery. That the gun is the flyer's own red laser, its design's
  small one (`e_gun_lc_03`, whose `las_l_tail_r` is 1.2 m and 0.3 m wide), is *inferred* from the
  look and from the band's wide end at the cockpit. That laser's sound, `gun_las_01.wav`, is in
  the audio at 670.58 and 671.81 s (NCC 0.32 and 0.30, against a 99.9th percentile of 0.13 over
  660–690 s), and only faintly at 673.62 s (0.19). Nor is a clearer one in Part 6.5
  (9SBZOCWv_vE): all 147 705 of its frames, read at 96 × 54 against their running median, give as
  their strongest orange flashes 19:39.8–19:40.6 and 29:06.35, which turn the sky yellow too, so
  they are an explosion's sprites before the eye (*inferred*).
- **An explosion's light on the ground, alone, is in training mission 1** ("training mission 1
  line of fire", 9wNogdbFvec, 30 frames a second). It was found by this round's work on the lake
  ([03-terrain.md](03-terrain.md), "The lake's red at 150 s is a target's explosion"). At 147.73,
  149.83 and 150.77 s the island's grass turns orange, on in one frame and off in one, for **17 or
  18 frames, 0.57 to 0.6 s**, each time: the lake work counts 17, its table's grass 18, an edge
  frame part-lit. The sky beside it stays at (174–182, 167–174, 215–221). 0.6 s is
  the window `aim_exp_S` and `aim_exp_L` give their light, 0 to 0.2 of 3 s from (2, 1, 0); of the
  618 light blocks only `exp_leaf`'s shares both. The audio has `Exp_anl_06.wav`, which only the
  two dummies' explosions play, at 149.97 s (the lake work's match). In the second of the three no
  fireball is in view and a part flies overhead. Over the grass the lake work measured, its red is
  +49 in the first frame, +64 at 0.17–0.27 s, +58 at 0.40 s, +40 at 0.53 s, +37 at 0.57 s and +3
  at 0.60 s; at the peak it is (+64, +38, +14) over (107, 102, 49). The read's light falls from
  (2, 1, 0) to (0.5, 0.3, 0) while its range grows from 6 to 15 times the radius. On a point 0.6
  of the first range out it gives 0.80, 0.91, 0.75 and 0.38 of red at 0, 0.3, 0.6 and 1 of the window, before
  the knee: on at once, highest early and falling to the end (*derived*). The recording's grass
  has that shape.

  ~~**From the same place** (2026-12-20): the radar puts the hero at (955, 443), the dummy is the
  big one, `M_targ` at (1058.7, 445.7), and openparkan's `aim_exp_L` lays 1.1 to 2.5 times the
  recording's red on the grass.~~ **Corrected** 2026-12-23: it was the wrong dummy, its effect the
  wrong one of the two, and the hero 50 m from there.

  **Which dummy, and from where** (*measured* 2026-12-23). Both `M_targ` are shot earlier, at about
  128 and 136 s. The one that dies at 147.73 s is the small `l_targ` at (1045.8, 495.2), 125 m off
  by the target panel, whose parts all explode with `explode_aim_S`: `aim_exp_S`, radius 5.5. The
  two `l_targ` still standing on the skyline, at (1279.3, 592.8) and (1259.8, 458.0), and the shot
  one fix the hero by their columns: (920.2, 491.9) at 147.53 s, 125.6 m from the dummy where the
  panel reads 125 (the control), and **(950.5, 493.5)** from 149.8 s on, 95 m from it, facing 6.7°
  south of east. Drawn from there openparkan stands all three on the recording's columns.

  **The three flashes are its four parts** (*measured*, the parts *inferred* from place, outline
  and light). A part's blast is 5.5 × its node sphere in size, and its light reaches 6 to 15 times
  that:

  | flash | what blew up | where | size |
  |---|---|---|---:|
  | 147.73 s | the base, `ASbs`, sphere 3.23 m | where the dummy stood | 17.8 |
  | 149.83 s | `ASd2` and the `ASd3` it took along, 2.1 s into the flight | on the ground, by the dummy's foot | 10.9 and 8.25 |
  | 150.77 s | the side panel `ASd1`, damaged, sphere 1.83 m, 3.03 s into the flight | in the air, about (1050, 486, 15.4), 100 m off | 10.1 |

  3.03 s is the 3,000 ms a knocked-off part flies
  ([26-damage.md](26-damage.md#how-a-knocked-off-part-flies--read)). The panel is ranged by its
  own mirror in the lake, 99.6 ± 2.5 m, and by its fall, which fits gravity 10; the blast's ball
  is as wide in the recording as openparkan draws it at 10.1, where 8.25 is too small and 10.9
  too large.

  **openparkan's light against the recording's** (*measured*). Each blast is set off in openparkan
  at that place and size and drawn from the hero's place, the unlit frame taken from the lit one,
  over 20 to 30 cells of grass, the frames laid on each other by the skyline. The mean gain in red,
  recording / openparkan:

  | seconds in | 0.03–0.07 | 0.1–0.13 | 0.17–0.2 | 0.3–0.35 | 0.4–0.45 | 0.5–0.55 |
  |---|---|---|---|---|---|---|
  | first | 41 / 49 | 42 / 50 | 44 / 51 | 39 / 46 | 29 / 38 | 23 / 26 |
  | second | 46 / 50 | 60 / 67 | 65 / 73 | 63 / 73 | 64 / 69 | 44 / 54 |
  | third | | | 36 / 43 | 34 / 39 | 29 / 35 | 22 / 28 |

  So the engine's is **1.1 to 1.3 times the recording's**, over all three and through the whole
  window, and it falls off across the grass as the recording's does: scaled by one number a flash,
  the cells 0.17–0.2 s in agree to 3 to 5 levels of up to 132. The number is 0.86, 0.89 and 0.85. (The third's
  first frame is left out: the recording's is part-lit, 29 against 53.)
  The controls: the second flash with `ASd2` alone gives 0.7 of the recording's red and with
  `ASd3` alone 0.5, so both went off, as the read has a destroyed part take its child along; and
  `aim_exp_L` with its own radius, 15, in the first's place (size 48.5) gives 2.2 times it and
  lights the grass nearly alike, +74 to +108 where the recording's runs +1 to +91. Nearly all of
  the light is the disc: with no disc drawn openparkan's vertex light adds 0 to 2 levels to this
  grass, the blast standing low over it.

  The size and the falloff are as read (*read* 2026-12-20). The damage stage fills a
  sphere block from the node (`Control.dll:0x1001153c`–`0x10011578`, its radius at `+0x9c`),
  multiplies it by the `.exp`'s radius unless the object is a round (`0x10011744`–`0x1001175f`),
  and hands the product to the effect manager as the instance's scale on all three axes
  (`0x1001186d`–`0x10011897`). The point-light routine tests d² against the range squared
  (`Ngi32.dll:0x100165bb`), dots the byte normal with the unnormalised way to the light and passes
  over what is not above 0 (`0x1001663d`), takes 1/d by `rsqrtss` (`0x10016661`), x = (range − d) ×
  1/range (`0x1001667c`–`0x10016683`), a₀ + a₁ x + a₂ x² (`0x1001669a`–`0x100166ac`), and adds
  diffuse × colour × falloff × (n · L) × 1/d to the vertex (`0x10016762`–`0x10016787`). That is
  `point_lights` in `terrain.wgsl` term for term, and openparkan keeps it. A row's slip between the frames moves
  the ratio by 0.015 and the blast 5 m farther off by 0.02, and neither closes the last tenth.

  **What took the last tenth is the scene colour, which the engine added to the disc** (*read* and
  *measured* 2026-12-23). The gap was not one number but one a channel, as no fault of place, size or
  falloff could make it: the recording had 0.86 to 0.88 of the engine's red, 0.75 to 0.79 of its green
  and about all of its blue. The disc's colour is (0.894, 0.447, 0), and under Mission 01's scene
  colour of 40/255 the sum is (1, 0.60, 0.16) where the larger of the two is (0.89, 0.45, 0.16):
  0.89, 0.74 and 1.00 of it. The lighter takes the larger (`0x1004f225`–`0x1004f23d`, `maxps` at
  `Ngi32.dll:0x1001d98d`), as the engine already had it on every other lit surface. With the disc
  coloured so, the same frames against the same frames, recording / openparkan:

  | flash | red before | green | blue | red now | green | blue |
  |---|---:|---:|---:|---:|---:|---:|
  | first, four frames | 0.86 | 0.76 | 0.89 | 0.96 | 1.00 | 0.89 |
  | second, five | 0.88 | 0.75 | 1.03 | 0.98 | 1.00 | 1.03 |
  | third, three | 0.86 | 0.79 | 1.15 | 0.97 | 1.03 | 1.14 |

  The blue is the weakest of the three, 7 to 18 levels in all. The blue the fix leaves alone is the
  control: it moves by 0.01 at most.
- **A gun's flash is not seen as a pool either.** In Part 6 at 48:23–48:28 the player is in *MWW-24
  Warrior*, its target 246 to 265 m off, and at every shot of its cannon the near ground under the
  game view goes red. The cannon is `gun_can152_fx`'s: `gun_can_03.wav` is in the audio at
  2903.40 s with NCC 0.98. The red climbs for the 15 frames of each barrel's 250 ms stroke, and
  the gun's green tracer leaves 8 frames in, mid-stroke. It goes from +18 to +146, with green
  rising 3 for the first 50 of red, and is cut in one frame. The shots come 1.15 s apart, the
  gun's 250 + 900 ms. Through the climb the ground texture's contrast stays as it was (7.3 to 8.6
  in the red channel's detail, while its mean goes from 38 to 191), so what is added is added, not
  multiplied. The read gives that flash's light no such thing. Its colour falls (3, 2, 0.05) →
  (0.5, 0.3, 0.01) through the stroke, and its range 10 → 3 times a frame of three 0.15 m axes
  (`o_gun_ma_01.cpt`) times 1.5, so 2.25 m at most.
- **The red is the flash's own sprite, through the zoom** — *read*, *measured* and *seen*
  (2026-12-23). The camera is [zoomed](30-turrets.md#the-zoom--read-and-measured) there. The struts
  of the Medium Battle Turret stand in the same unit's view until 48:18.5 and again from 48:30, and
  between the two the view is 7.6 times closer and holds neither them nor the cannon's barrel.
  (This page took their absence for another turret's; it is `23_m1`'s cockpit, strut for strut.)
  - **What the flash draws.** Emitter 0 of `gun_can152_fx` is `NE_Gun02`, a sprite that faces the
    eye (mode 0), is added, and is drawn over the scene (bit 8). It grows from 6 to 9 frame units
    over the stroke, 1.35 to 2.0 m across, at full fade to the stroke's last frame. Its cell is a
    yellow star with a wide rim of red alone. The muzzle stands 6.1 to 6.3 m ahead of the eye and
    0.94 m below its line, under the zoomed view's foot, and only the rim comes up into the view.
  - **openparkan draws the same red** from such a seat, the medium wheeled chassis and that turret
    with the cannon on its middle mount. In the gap between the left panel and the radar, over
    rows 500 to 520 of 540, frames 2 to 9 of the stroke add

    | frame of the stroke | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
    |---|---:|---:|---:|---:|---:|---:|---:|---:|
    | the recording, red | 67 | 73 | 81 | 89 | 95 | 100 | 103 | 107 |
    | openparkan, red | 54 | 65 | 77 | 90 | 102 | 113 | 124 | 130 |
    | the recording, green | 4 | 5 | 5 | 5 | 4 | 2 | 0 | 0 |
    | openparkan, green | 4 | 4 | 5 | 6 | 7 | 8 | 8 | 9 |

    and over rows 420 to 440 red goes from 1 to 43 and from 0 to 48. Both are cut with the
    stroke. From frame 10 on other lights are in both pictures.
  - **The control** is the same flash with no zoom, 47:52.50 to 47:52.75 and from 48:30: a small
    red-rimmed star about the muzzle over the radar, no red on the ground, and openparkan's the
    same.
  - **Two guns fire**, which the shots' times part: the cannon every 1.15 s in the middle, and a
    white-yellow star from the right every 1.45 s, the Medium Howitzer's 250 + 1200 ms and its
    `bb_m_02`. The satellite map covers the weapons list in each of 30 frames taken a second apart
    over 48:15–48:45.

**No object takes the disc** — *read*, with its control. The mesh draw calls the routine
for a batch when `+0xcc4` is set and the batch's word carries **`0x800`** (`0x10045d38`,
`0x10045d47`); it is the one call outside the landscape's four (`0x10045d5f`). The word is
a local the draw loads once (`0x1004502f`) from the first dword of the record the mesh's
slot 3 answers, and nothing in the draw writes either again — the record's pointer is only
ever read through. Slot 3 has one implementation, `AniMesh.dll:0x100134d0`, which a
building's stand-in forwards to (`Terrain.dll:0x10056c10`); it answers a module static,
`0x100270f8`, with four references in the whole module, all its own: the file's stream-13
dword stored whole (`0x10013538`), `0x20` or-ed in on a portal batch (`0x10013640`–
`0x10013647`), and the address returned. The stream is the archive's own bytes, and
nothing can write them: the model's `+0x28` is what the nested resource's slot 6 answers
for type 13 (`0x1001608a`), the view's base plus the member's offset
(`Ngi32.dll:0x10011f80`), and the view is mapped read-only — `niOpenResFileEx(…, 4)` at
`AniMesh.dll:0x1000a52e`, where bit 1 of the flags is what asks for a writable one
(`PAGE_READONLY` and `FILE_MAP_READ` otherwise, `Ngi32.dll:0x10011c5e`, `0x10011c85`), and
none of the ten calls in the install sets it (4, 0 or 8 at every one). So **the word is
the file's with `0x20` and nothing else**, and *measured* over the 15153 shipped batches it
takes 14 values over nine bits — 1 on 183, 2 on 1477, 4 on 112, 8 on 633, `0x10` on 66,
`0x40` on 170, `0x100` on 2953, `0x2000` on 972 and `0x4000` on 307 — and **`0x800` on
none**. The control is the same count finding the 633, the 2953 and the 972 this page and
[07-objects.md](07-objects.md#materials-are-per-batch-not-per-face) already had. No
material or texture feeds it: the record's `+4` and `+8` carry the wear's index and the
lightmap's key and its first word nothing of either, and of `Material.lib`'s 905 directory
words only bits 1, 2, 4 and 8 are ever set.

**The manager flags, every test found.** `0x80000000` at `0x10047a52` — the light is
skipped unless the object being drawn is its owner — and at `0x10047c96`, where the cell's
gather skips such a light outright; at `0x1005120f`, in a routine that sums the lights about
a point into one direction and strength (`0x10051020`, which takes the same three terms on
the share of the range left, `0x100513c6`–`0x1005142c`, ~~and whose caller is not read
here~~ — *read*: `CShade::BeginDraw` calls it at `0x100518eb` for the way and the weight of a
robot's shadow, over the list the shade holds for the object,
[07-objects.md](07-objects.md#a-robot-casts-a-shadow-on-the-ground-under-it--read-and-measured));
and in the manager itself, where the switch (`0x10080290`, `0x100802cf`), the set-flags slot
(`0x100807ec`, `0x1008083b`) and its twin (`0x100808c1`, `0x10080914`) keep a count of the
lights that are on and not owner-only (`+0x1c`, slot 20, the one the mesh's walk asks of a
manager). `0x20000000` only at `0x1002a200`. `0x04000000` only at `0x10047a74`.
`0x08000000`, which the sun's first light carries ([10-sky.md](10-sky.md#where-the-two-lights-point--read)),
at `0x100510c1` and `0x100511bd` in that same routine and at `0x10028b05`.

### Type 2 is a sound — *read*, and *measured*

**At load** (slot 1, `0x10012d10`) the emitter takes the sound server from its
manager (`+0x18`), opens its sound (`0x100065a0`, a handle at `+0x98`, −1 when
the member does not load) and stops it at once (server slot 7), and sets its
**previous time** `+0x9c` to 0. Block **+4** picks one of two behaviours: 2 or 3
set the byte `+0x94` (`0x10012d3e`), anything else clears it.

**Each update** (slot 2, `0x10012eb0`), with *t* the effect time:

- **+4 not 2 or 3: a one-shot.** A *t* of exactly 1.0 is taken as 0
  (`0x10012f2d`, the constant at `0x1001e220`). The sound plays when
  previous ≤ *t*, previous ≤ trigger (+8) and trigger < *t*
  (`0x10012f42`–`0x10012f73`). A sound still playing is stopped first and
  started again (server slots 11, 7 and 6). Either way *t*, with 1.0 taken as
  0, becomes the previous time.
- **+4 of 2 or 3: a loop.** While low (+8) ≤ *t* ≤ high (+12) a sound that is
  not playing is started (`0x10012fca`–`0x10012fe8`), so it plays again each
  time it ends. Outside the window a playing sound is stopped
  (`0x10013008`).
- **While a sound plays** (`0x1001300b`) the update hands the server, as message
  `0x38e`, a position lerped from +16 to +28 across the window and carried into
  the owner's frame, a near distance +64 and a far distance +68, and a factor
  lerped from +72 to +76 (`0x10013050`). The lerps of +64 and +68 run from each
  value to itself: they do not change. The factor is the playback rate, not a
  volume ([below](#how-a-sound-is-heard--read-and-measured)).
- **The place is the block's, through the instance's matrix** (*read* 2026-12-18). The load
  keeps +16 and the difference +28 − +16 (`0x10012d44`–`0x10012da7`); the update takes the
  progress (*t* − +8) ÷ (+12 − +8), not held to 0..1 (`0x1001302a`–`0x1001303a`), lerps the
  two into the emitter's `+0x40` (`0x10013050`–`0x100130b4`) and puts that through
  `g_FastProc`'s `+0x18` with the context's matrix, `+8` of the emitter loop's context
  (`0x100130bd`–`0x100130d7`) — the frame's axes with their lengths, and the instance's scale.
  *Measured* over the 517 sound blocks: the two ends agree on all of them, and **24 stand off
  the frame's origin** — 23 loops at (0, −3, 0), the animals' calls and breath, the three
  `tree_*_76` and `tree_light_46a` to `48a`, `tree_smoke_42` and `_43`, `ba_a_04_Backward` and
  `hero_breath`, and `env_lightning`, a one-shot, at (0, 0, −1). All 23 but the hero's have a
  near distance of 8 to 50, so 3 m moves little of what they sound like; the hero's has 1.
- **Switched off** (slot 5, `0x10013170`), a playing sound is stopped.

So a one-shot **plays again on the way down** once it has sat at 1.0
(*derived*). A time of exactly 1.0 leaves the previous time at 0, so the first
update below 1.0 crosses the trigger from 0. A one-shot that falls from
anything short of 1.0 stays silent, and a mode-1 effect that ends at 1.0 plays
nothing more while it holds there.

*Measured* over the 517 sound emitters: +4 is 0 on 411 and 2 on 106, and 3 on
none. The 106 loops are what hums or breathes: the chassis engines
(`eng_rb_*`, `eng_rl_*`), the doors, the animals' sounds and breath, and the
hero's `hero_breath`, `H_breath.wav` looping from 1 to 4 m over the whole of
its 3-second time. Every `step_*` effect and all four hero arm sounds are
one-shots.

### How a sound is heard — *read*, and *measured*

**The server.** The emitter's server is a sound world of `Ngi32.dll`'s 3D sound
(vtable `0x100316f0`, made by the 3D sound's slot 4, `0x1000c7d0`; the landscape
keeps it at `Terrain.dll` `+0x7bf4`). Its slots take a sound handle: 4
(`0x1000dad0`) sets parameters, 6 (`0x1000de60`) marks it to play, 7
(`0x1000def0`) stops it, 11 (`0x1000df90`) answers whether it plays. Each sound
is a `0x88`-byte record whose `+8` is a Direct3D `DS3DBUFFER`.

**Message `0x38e` is a mask**, one bit a field (`0x1000dad0`): `2` the factor
(`+8` of the block → record `+0x5c`), `4` the position (`+0xc` → `+0xc`), `8` the
velocity (`+0x18`), `0x80` the near distance (`+0x3c` → `flMinDistance`), `0x100`
the far distance (`+0x40` → `flMaxDistance`), and `0x200` the block's `+0x44` —
which goes **not** to `dwMode`, at the record's `+0x44`, but to the record's `+0x54`,
past the `DS3DBUFFER` (`0x1000dd4d`), where only the matching getter reads it
(`0x1000de4b`). Three more bits carry the cone — `0x10` its two angles, `0x20` its
orientation, `0x40` its outside volume (`0x1000dc28`–`0x1000dcd0`) — and the emitter's
`0x38e` has none of them. The emitter's block, laid out from `0x10013048`: `+8` the
factor, `+0xc` the position, `+0x18` the owner's velocity (its interface `0x27`),
`+0x3c` near, `+0x40` far, `+0x44` the emitter's float +80. *Measured*: +72 and +76
are 1.0 on 516 of the 517 sound emitters (0.8 → 1.0 on the other), and +80 is 0 on
all 517 — which decides nothing: an earlier reading here had it as the buffer's mode,
and no buffer's mode is ever set.

**The factor is a rate.** The 3D sound's update (`0x1000e2c0`) multiplies the
sample's own frequency by record `+0x5c` and hands it to the buffer's
`SetFrequency`, held to the device's range (`0x1000e443`).

**Two paths, one taken.** The 3D sound object keeps at `+0x7c` bit 16 of the flags
it was made with (`0x1000c667`). With it set the update mixes by itself; with it
clear it hands each buffer its `DS3DBUFFER` whole through `SetAllParameters`
(`0x1000e74e`) and the listener its own each frame (`0x1000ca06`), and Direct3D
Sound places the sound. **The object is made once**, by whoever asks first
(`niCreate3DSound`, `0x1000c3e0`, returns the one there is):

- `services.dll`'s sound server makes it with flags **`0x120`**
  (`0x10011919`), from `iron3d.dll`'s `createSubsystems` (`0x1005b6d0`,
  `0x1005b835`), which the executable calls at start;
- `World3D.dll!stdInitGame` (`0x10013f5e`) would make it with its settings'
  flags, whose sound mode starts at `0x10000` (`0x10014c30`; setting 110,
  `0x1000a91f`, which nothing found sets), but it runs when a mission loads,
  after the object exists.

So the game takes **the Direct3D Sound path** (*derived*), and what a sound does
between the speakers is the work of Microsoft's mixer, a system file and not one of
the game's. What the game's own files hold is everything it hands that mixer, and
all of it is read:

**The device and the primary buffer** (`niCreate3DSound`, `0x1000c3e0`, under
`services.dll`'s `0x120`). The default device — a chosen one wants flag `0x20000`
(`0x1000c43c`) — at cooperative level 2, `DSSCL_PRIORITY` (`0x1000c489`). A primary
buffer of flags `0x11`, `PRIMARYBUFFER | CTRL3D` (`0x1000c4c3`), set to PCM,
**stereo**, 16 bits — 8 wants flag `0x10` — at **22050 Hz**, which is the flag
`0x100`; without it, 44100 (`0x1000c4e6`–`0x1000c550`). The listener is asked of that
buffer (`0x1000c571`). **Nothing sets the speaker configuration**: the 3D sound's code
(`0x1000c000`–`0x1000f000`) makes 70 indirect calls through 20 slot offsets, and the
four at `+0x24`, where `IDirectSound` keeps `SetSpeakerConfig`, are each a getter
handed one address, a buffer's `GetStatus` (`0x1000cb46`, `0x1000e56a`, `0x1000e808`,
`0x1000ec33`); the control is the same tally's `SetCooperativeLevel` at `+0x18` and
`CreateSoundBuffer` at `+0xc`. `Ngi32.dll` is the one module of the install's
twenty-one that names DirectSound at all. So the speakers are whatever the system's
own setting says they are.

**A sound's buffer** (`0x1000e150`, the one place a description is built for one).
Its flags are **`0x70010`**: `CTRL3D`, `GETCURRENTPOSITION2`, `MUTE3DATMAXDISTANCE`
and `LOCDEFER`, with `CTRLFREQUENCY` or-ed in where the record's `+0x7c` lets its rate
move (`0x1000e1cf`, `0x1000e1f9`). Its 3D algorithm is entry 0, 1 or 2 of a table of
three (`0x10036e40`), picked by the 3D sound's flags `0x100000` and `0x200000`
(`0x1000c69b`–`0x1000c6c5`), and `0x120` has neither: entry 0,
**`DS3DALG_NO_VIRTUALIZATION`** (`{C241333F-1C1B-11D2-94F5-00C04FC28ACA}`; the
other two are the light and the full HRTF). The record's `DS3DBUFFER` is read back
out of the new buffer (`GetAllParameters`, `0x1000e298`), so whatever the game never
sets stays Direct3D Sound's own default: the cone, which only the three unused mask
bits could narrow, and the mode. Each update the record's block, y and z swapped in
its position, velocity and cone orientation (`0x1000e4a7`), is compared with what the
buffer holds and, where it differs, set whole with `dwApply` 0, at once
(`0x1000e720`–`0x1000e74e`). A buffer is played with `DSBPLAY_TERMINATEBY_DISTANCE`,
and `LOOPING` where its record loops (`0x1000e8bf`).

**The listener is the camera the frame is drawn through.** Every `CCamera` makes one
of its own (`Terrain.dll:0x10083bc2`, kept at `+0x194`; vtable `0x10031728`, made by
the 3D sound's slot 3, `0x1000c8c0`). `World3D.dll!stdRenderGame` asks the camera it
is handed for interface `0x108`, which the listener answers (`0x1000d1d0`), and sets
its flags to 1 (`0x10013c09`–`0x10013c34`), which makes it the current one and takes
the flag off every other (`0x1000d3fb`–`0x1000d451`). That is the setter's one call —
an earlier pass here found none — and its mask is 1, the flags alone: the rolloff and
the Doppler factor, which the setter would take under `0x20` and `0x40`, stay the 1.0
the listener was made with, and the distance factor has no mask at all
(`0x1000d123`–`0x1000d129`, `0x1000d370`). Each frame (`0x1000d490`) its position is
the camera matrix's fourth column, its velocity that position's change over the
frame, its **front the first column, the camera's forward axis, and its top the
third, the camera's up** (`0x1000d567`–`0x1000d5c9`; the columns are named in
[03-terrain.md](03-terrain.md#the-reflection-camera--read)). All four go over with y
and z swapped as the buffers' do (`0x1000d5df`), set at once where they differ
(`0x1000ca06`), and `CommitDeferredSettings` is called every frame after them
(`0x1000ca11`). The swap makes the game's right-handed world Direct3D Sound's
left-handed one, so the listener's right is its front crossed with its top: the
camera's right. With no camera current the 3D sound draws every buffer's minimum
distance in to 0.0025 (`0x1000cd30`–`0x1000cd41`).

**How loud** is then Direct3D Sound's own law (*documented*: Microsoft's `DS3DBUFFER`
and `DSBUFFERDESC` pages): whole within the minimum distance, and beyond it the gain
falls as *min* ÷ (*min* + *R* × (*d* − *min*)), 6 dB a doubling for the rolloff *R* of
1 — and, the buffer being made with `MUTE3DATMAXDISTANCE`, **silent past the
maximum**. The game does not leave that to the mixer:

**Past the far distance nothing plays.** The update marks a record whose distance is
above `flMaxDistance` (`0x1000e51b`, the record's `+0x83`). A one-shot is ended there
and then (`+0x7d` clear: `0x1000e539`–`0x1000e54a`). A loop stays marked to play, and
the pass that starts the buffers (`0x1000e7b0`) **stops a playing one that is past
its far distance and keeps where it stood** (`GetCurrentPosition` into `+0x6c`, then
`Stop`, `0x1000e817`–`0x1000e847`), and plays it on from there once it is inside
again (`SetCurrentPosition`, `Play`, `0x1000e874`–`0x1000e8cf`). An earlier reading
here had a loop play on, at its far level.

**Between the speakers** (*documented*, not read). Microsoft describes
`DS3DALG_NO_VIRTUALIZATION` as 3D output mapped onto ordinary left and right stereo
panning: a sound 90° to the left comes out of the left speaker alone, one 90° to the
right out of the right alone; the vertical axis is ignored but for the distance; the
Doppler shift and the volume scaling still apply; no 3D filtering is done (the
`guid3DAlgorithm` table of its `DSBUFFERDESC` page). The same page has the algorithm
as the software mixer's alone — a buffer made with `LOCDEFER` is given a free 3D voice
of the sound card first, and placed as the card places it — and has any speaker
configuration but stereo or headphones processed as two speakers. With the cone left a
whole sphere that is all of it. A sound behind the listener is as loud
as one in front, and pans as its mirror image in front does; one straight overhead
sits in the middle; one inside its minimum distance is whole and is still panned.
**What is in no file of the game's is the curve between the middle and either side**
— the mixer's own — and the size of the Doppler shift, which the listener's and each
sound's velocities drive at a factor of 1.

**The other path**, for the record (`0x1000e615`–`0x1000e6ff`): silent past the
far distance, else `1000 × log2(min ÷ (min + R × (d − min)))` hundredths of a
decibel inside it, 0 within the near distance, held above −10000; and a pan of
−4000 times the sound's direction against the cross of the listener's front and
top.

*Measured* in Mission 01's recording, where the sound server's levels are known
(a voice, `T01_T01`, sits 11.8 dB under its file's own level): the hero's cannon
(`H_fire_cannon.wav`, within its near 10) is found at normalised correlation
0.64–0.74 at every shot from 126 s to 166 s, and the radar's ping every 1.51 s
from 106.8 s on.

**The hero's breath stands 3 m under its mouth, and the recording cannot hear it either way**
— *read*, and *measured* 2026-12-18; an earlier reading here had it measured silent.
`hero_breath` is made by the turret's load group, action 4 on the turret's `H_eff_d`,
`H_eff_w` and `H_eff_h` (points 20, 22 and 21, all three on node 3, at (0, −0.42, 0.052),
unit long along the turret's forward, up and side), and runs in time mode 2, its loop over
the whole window. Its sound block stands at (0, −3, 0), so three times the frame's second axis
off its origin, and that axis is the turret's up: **the loop plays 3 m under the mouth**, about
3.2 m from the eye in the hero's own view, past its near distance of 1 and inside its far of 4,
which Direct3D Sound's law turns into 1 ÷ (1 + 2.2), **about a third of whole, −10 dB**. This
page had it some 0.6 m from the eye and whole: that was the frame's origin, where openparkan put
every sound until 2026-12-18.

And the recording's silence was measured at the wrong level. The 2026-09-15 measurement mixed
`H_breath.wav` into the recording at the voices' level, which sit 11.8 dB under their files
(a gain of 0.257), and found it at every start where the recording itself has no such run. But
an effect's sound does not reach the recording at a voice's level. Calibrated on the hero's
cannon, whole inside its near distance of 10, the effects come through at a median gain of
**0.120** (37 shots from 134 to 166 s, each found at a normalised correlation of 0.43 to 0.68
and fitted at 0.08 to 0.14), 6.6 dB under the voices. Mixed in at that gain, the breath **whole**
is found at **0 of 22** of its starts (once every 3.04 s, its file's length, from 100.5 s): by a
plain normalised correlation over the whole file and over its first 55 %, each over the whole
band and band-passed to 200–2000 and 250–1000 Hz, where 63 % of its energy lies, its starts
score a median of 0.024 to 0.047 and not one of them reaches what the mixed recording scores off
its starts, 0.059 to 0.134; and a detector that follows the loop from start to start, allowing a frame's gap at each
restart, scores 0.045 at the true phase against a mean of 0.046 at 590 others. At the read's
third of whole it is fainter still. **The control** is the follower at the voices' level, which
finds the breath at 0.100 against at most 0.082 at any other phase; the plain ones find 3 to 9
of the 22 starts there.
So the recording does not say whether the game plays the breath at all, and nothing read
silences it. What was read for that stands, and is not what silences it: before each tick an
instance whose attach node counts as hidden is switched off unless its header has flag `0x10`
(`0x10006170`–`0x10006211`), and nothing hides the turret's node 3 in the hero's own view; no
sound is head-relative, a buffer's mode never being set; and the effect's flag `0x800` withholds
a draw, which a sound has none of: its work is done in the manager's tick, seen or not
([below](#which-draw-reaches-a-units-own-manager--read-and-measured)).

openparkan places every sound by its block now, and since 2026-12-18 lets the hero's breath
sound as read. It had kept it silent from 2026-09-15 for the player's report of an unneeded sound
repeating with the hero selected, a report made while the breath played whole 0.6 m from the eye;
asked whether the game's −10 dB, 3 m under the mouth, was what they remembered, the player chose
the read.

### Bolts, streams and fades — *read*, and *measured*

**A type-5 bolt's length is not in its block.** The update keeps a **start
point** — the effect's position on its first tick, or the manager's target
point, which header flag 0x1000 hands every emitter each tick — and the
effect's current position (`0x10002a20`). The draw measures the distance
between the two and lays **floor(length / +36) sprites** along it, at least
one and at most +20 (`0x10002c53`); +4 → +8 is the fade value across the
window. *Measured* on all 31 bolts: +20 is 20, +36 is 50, 150, 200 or 250, +40
is −1 (a phase in seconds) and +4 → +8 is 1 → 0. The fade runs straight across
the window (`0x10002dd4`). Each sprite's texture runs along the beam, one repeat
every +32 (`0x10002e79`, `0x10009b90`); +32 is 5 on the hero's laser.

**A bolt's +24 and +28 are its width at the two ends of its window**, not at the two ends
of its beam. The load lays every sprite's size channel out with a base of (1, +24, +24) and
a delta of (0, +28 − +24, +28 − +24) (`0x10002944`–`0x100299be`), and the draw hands that
channel the progress through the window (`0x10002fb4`, the scalar setter `0x1000d580`) —
the same channel a particle's size uses ([above](#a-channel-is-a-low-high-jitter-exponent-run--read-and-measured)).
The 1 is along the beam, where each segment's own length sizes it, so y and z are the
width and the cross-section is square. *Measured* on all 31 bolts: **26 carry the same
value twice** — a width that does not change — and 5 halve: (1.5, 0.75), (3, 1.5),
(1.5, 0.5), (0.6, 0.3) and (0.9, 0.45). `hero_laser_bullet`'s two bolts are 0.4 and 0.1
wide and both are constant.

**The manager's target point is the muzzle.** The gun sets it as it makes the
round (slot `0x44`, `0x10004c50`): the shooter's node 0 and the muzzle point, which
the manager carries with that node on every tick. The 14 effects that take it
are the laser, taser and builder tails, and each of the 23 rounds that carries
one restarts it in time mode 1 as it stops. The beam then stands after the
round has stopped, 0.75 s on a laser
([29-weapons.md](29-weapons.md#a-beam-outlives-its-round--read-and-measured)).

**A type-8 stream emits by interval.** While (last emission + lerp(+24, +28,
window progress)) is before now, it emits one more particle, spaced along the
path the effect moved, into a ring of +36 (`0x10011a6c`, `0x10011230`).
A stream particle's age runs 0 to 1 over the ring, so **it lives +36
intervals** (`0x1001209e`). *Measured* on the 237 streams: intervals from 0.005
to 0.2 seconds — (0.08, 0.08) on 80, (0.05, 0.01) on 48 — rings of 6 to 40,
and lives of 0.05 to 4.5 s; the hero cannon's smoke puffs every 0.05 s falling
to 0.02, ten at a time, so each lives 0.5 s falling to 0.2.

**The emission catches up, and the age counts emissions** (*read*). While the
last emission plus the interval is before now, the loop steps the ring's head
on (`0x10011bf5`, modulo +36), lays the particle out and moves the last emission
on by one interval (`0x10011c72`), and tests again (`0x1001201c`). The draw
(`0x10012030`) ages slot *i* as (head − *i*) ÷ +36, wrapped, plus (now − last)
÷ (interval × +36) (`0x1001209e`–`0x10012147`), so a particle lives +36
intervals of the stream's own clock, which is the context's first word: the
seconds since the instance started (`0x1000846c`, where the manager builds the
context it hands the emitter's update, the time argument less the start, times
0.001).

**The stamp starts unset, and the first update inside the window only sets it**
(*read*). The stamp of the last emission is the emitter's `+0x24`, and **0 is
that stamp unset**:

- the load writes 0 (`0x10011257`), and so does every update that finds *t*
  outside the window with no particle live (`0x10011628`–`0x10011655`);
- an update that finds it 0 makes it *now*, notes where the effect is, and
  **leaves without emitting** (`0x10011668`–`0x100116bf`);
- one that finds it ahead of *now* — a start has moved the instance's clock
  back — pulls it back to *now* (`0x100116c0`–`0x100116ce`), and the particles
  already out stay in the ring;
- only then does the loop run, and its test is strict: stamp + interval **<**
  now.

So a stream's first particle leaves on the first update **more than an interval
after** the first update inside its window — never at the window's opening, and
never a ring's worth at once for an effect that began long before it was first
updated. An update whose clock is exactly 0, the one an instance gets in the
millisecond it starts, stamps a 0 and so leaves the stamp unset for the next.

**Two intervals, and a ring that turns after the window shuts** (*read*). The
test adds lerp(+24, +28) by the **progress through the window**, held to 0..1
(`0x10011a30`–`0x10011a78`); the step that moves the stamp on adds lerp(+24, +28)
by the effect's ***t* itself** (`0x10011c66`–`0x10011c7b`). They are one number
where the window is 0..1 or the two ends agree, and differ on **90** of the 237
streams, whose interval changes across a window that is not 0..1 — the walkers'
dust at (0.09, 0.07) over 0.001..0.999 among them (*measured*). Each step marks
the slot it reaches live or not by whether *t* is inside the window
(`0x10011cde`–`0x10011d0f`), keeps a count of the live ones at `+0x8c`, and
makes a particle only in a live slot. While that count is not 0 the update runs
and the draw draws whatever *t* is (`0x10011628`, `0x1001203e`): **outside its
window a stream stops making particles and the ones it has out live their turn
of the ring**, one going each interval.

**The read pace is the recording's** — *seen*, and a correction. This page had
C03 M01's volcano (`s_tree_33`, `tree_light_33a`: a ring of 20 at 0.08 s, 1.6 s
of life over 100 ± 30 m) rising at about 0.63 of the read speed "against its
puffs' width" in "Let's Play - Parkan: Iron Strategy, Part 5" (PfAg6zSe-yM,
4:19.4–4:24.4), and the engine ran every ambient stream at half pace for it.
Nothing in the read slows one
([above](#who-hands-a-manager-its-time--read-and-seen)), and measured again with
a scale that does not lean on the puffs the recording agrees with the read:

- **A whole plume, with no scale at all** (19:25.1–19:28.3, the volcano seen
  whole from a bot). Its smoke is seen to about 400 px over the crater — where
  its darkness against the sky beside it has fallen to a tenth of its peak — and
  four billows followed by hand over 0.13 to 0.23 s rise 225, 230, 262 and
  279 px/s. A billow crosses the plume in **1.4 to 1.8 s**. The read's life is
  1.6 s, and the block's fade reaches 0 at its end, so the top of the plume is
  the end of a life; at 0.63 of the pace it would take 2.5 s and at half 3.2.
- **The near view, by the crater's height** (4:20.1–4:25.4). The crater stands
  632–678 px over the picture's middle for the 127 m it stands over an eye on the
  player's base (158.5 against about 32), 5.0–5.3 px to the metre with the camera
  level; the crater's glow, `tree_light_33b`'s 8 to 10 m sprites, is 39–46 px
  across, which agrees. Over the **80–140 px** above the crater, clear of the
  flame, the smoke's own structure moves up 210–308 px/s over lags of one to
  eight frames: **39 to 62 m/s** against the read's 62.5 for a particle of the
  mean reach (44 to 81 across the jitter), 0.63 to 0.99 of it. Half pace is 31.
  This view alone does not tell the read from 0.63; the first does.
  *Corrected* 2026-12-20: the crater this view shows is not the one on the player's base but
  the mission's second `s_tree_33`, at (745.86, 580.96), 408 to 335 m off over 4:20.1–4:25.4
  by the radar's places ([below](#bolts-streams-and-fades--read-and-measured), "The recording
  looks at the other volcano"): 4.6 to 5.6 px to the metre at 3840 × 2160, where the field's
  1.3 rad spans the game view's 2855 px. The 5.0–5.3 used lies inside that, so the speeds
  stand to a tenth.
- **The flame under it is the slower stream.** `tree_light_33a`'s second block
  rises 15 ± 7.5 m in 0.64 s, 12 to 35 m/s, and a puff of it followed by hand
  goes 165–175 px/s in both views, 31–35 m/s at the near view's scale: the read's
  fastest, and twice what half pace allows. Under 80 px over the crater those
  puffs share the strip with the smoke, and the same measure there gives
  180–240 px/s — the band the earlier figure most likely came from (*inferred*,
  from its taking its scale from the puffs' width).

What is left of the earlier note is the flame's flicker. Its brightness shows no
line at the interval's 12.5 Hz in either view — 4.5 to 9 % of the 4–20 Hz power
lies in 12–13 Hz, where an even spread is 6 % — and the near view's power is
mostly under 6 Hz. Each puff draws its own far end and size, which would smear
such a line; that is not measured against the engine. *Not measured*: a second
ambient stream in another mission, and a gun's or a round's — the read hands them
all one clock, and no recording was set against it for them.

**The crater's glow, set against the engine's** — *measured* 2026-12-18, and it still differs.
The same measure taken of both: in each frame the pixels with red over 200 and green over 120,
the yellow of the glow, which the red sky and the dark smoke never reach; their width between
the 3rd and 97th percentiles, and the green over 60 summed in a box about them, each over 390
frames at 60 a second, the relative wobble taken about a half-second running mean.

- **The recording**, "Part 5" (PfAg6zSe-yM) 4:19.0–4:25.5 at 3840 × 2160, the hero walking
  toward `s_tree_33` from the base: the glow is **33 to 49 px** across (5th to 95th of the
  frames) as the crater climbs from 490 to 716 px over the picture's middle, the sight's centre.
  Taking the eye 128 m under the crater and the camera level, as above, that is **7.7 to 9.5 m,
  8.7 m the median**, and 8.6 to 8.7 m in each third of the run, as the hero closes in. Its
  brightness wobbles by 0.092 of its mean; 9 % of
  its 2–30 Hz power lies in 12–13 Hz, and the width's line at **12.46 Hz** holds 38 % — so the
  stream's 12.5 Hz *is* there, in the glow's size more than its brightness.
  *Corrected* 2026-12-20: the crater is the mission's second volcano, 423 to 331 m off over the
  run by the radar's places ([below](#bolts-streams-and-fades--read-and-measured), "The
  recording looks at the other volcano"), where the picture holds 4.44 to 5.68 px to the metre;
  the 33 to 49 px are then **7.4 to 8.6 m**. The height over the middle does not give the scale:
  the crater stands 80 m over the eye, not 128, and the recording's sight is pitched 3 to 5°
  under level.
- **openparkan**, the hero on C03 M01's start (1310, 900.6), 294 m from the crater, sight level,
  2048 × 1536 (4.59 px to the metre there): the glow is **18 px, 3.9 m**, 8 s into the mission;
  27 px, 5.9 m, at 70 s; and **21 px, 4.6 m**, at 280 s, when the sky's clock stands where the
  recording's colours do (its horizon (192, 20, 0) at 08:00, fog to 700). Its brightness wobbles
  by 0.19, 0.30 and **0.12**; its width puts 5 to 16 % of its power in 12–13 Hz.

So the glow is **about half as wide** as the recording's, 4.6 m against 8.7, and its brightness
wobbles **about 1.3 times** as much at a matched hour — not the three times the first note had — and neither
has "almost nothing" at 12.5 Hz. ~~What makes the width is not established.~~ — the engine drew a
stream's particles as streaks where the read has them face the eye in their own matrix
([below](#bolts-streams-and-fades--read-and-measured), "The column was the engine's streak"). One difference shows
in the frames: openparkan's glow is cut by the volcano's own top. `tree_light_33a` hangs on
`Exp`, (0.5, −0.5, −0.371) on node 0, and `tree_light_33b` on `ExpB`, (0.5, −0.5, 0.05) on node
1, which sits 0.421 under node 0; so both stand at −0.371, and at the placed scale of 3, 1.11 m
under `s_tree_33`'s own place (159.62), at 158.50, where the landscape's peak under them is 158.80
(*measured*, `Land.msh` of map 31). The depth test then hides every glow sprite's lower half.
The recording's glow stands whole on the peak. ~~Whether the game's object, its depth buffer
or its sprite reaches higher is not read.~~ — **read** 2026-12-18, and neither the depth test nor
the place is where they part:

- **The game draws them with the depth test.** None of the two effects' three streams carries
  bit 8; a tree's mesh draw files its manager's sprites in layer 6 (`CShade` slot 8 with 0,
  [below](#which-draw-reaches-a-units-own-manager--read-and-measured)); and the item builder
  writes `ZENABLE` 1 into the item's `+0x12c` unless the shade's `+0x172c` or effect draw flag 1
  is set (`Terrain.dll:0x100282b0`–`0x100282e6`), which `CCamDistSortLayerVB::Render` hands the
  device item by item as render states 7 and 14 (`0x1003e54c`–`0x1003e59d`).
- **And stands them where openparkan does.** Action 4 asks for its three points in mode 1
  (`Control.dll:0x10002b32`): the point times the control system's copy of the mesh's scale,
  `+0x53c`–`+0x544`, and no node (`0x1001b4f0`–`0x1001b59f`). That copy is taken afresh from the
  mesh's interface `0x18` slot 14 (`0x10009ee0`, at `0x10007ac6`) on the control system's first
  tick just before the load group runs (`0x10007bae`), by when `AddNewObjectToGame` has set the
  scale (`World3D.dll:0x1000842a`). The manager's slot `0x28` is handed the same mode, under
  which `IAnimation` slot 4 answers the identity (`AniMesh.dll:0x10005320`), so the frame stands
  as built (`Effect.dll:0x10004930`, its translation the points' own, `0x10007c90`) under its
  first point's node's world matrix (mode 2, `+0x20`, `0x1000625a`), whose axes carry no scale:
  `SetScale` scales the nodes' translations alone (`AniMesh.dll:0x10014770`). Both effects stand
  at 158.50, 0.30 under the ground there.
- **The landscape is drawn at level 1 beyond three squares** (*read*), ~~which openparkan does not
  do~~ as openparkan draws it now (2026-12-18). The draw gives a square level 1 when its squared distance in squares from the eye's square
  is 9 or more (`Terrain.dll:0x1001c024`–`0x1001c060`), and level 0 all the same while the
  camera's field of view is under 0.5 (its slot 17, `0x1001c066`–`0x1001c084`), where the
  square's level-1 word is 255 (on 0 of the 7488 shipped squares), or where a building's patch
  has reached it (the square's list at `+0x7b68`, `0x1001c25f`–`0x1001c29e`, which
  `CLadnscape::Patch` fills, `0x1001edae`, for every square whose closed box one of the faces
  the building's insertion laid meets,
  [03-terrain.md](03-terrain.md#which-squares-a-buildings-patch-lists--read-and-measured)). From the start the volcano's square, (9, 7), stands
  at 10 from the eye's (12, 8): level 1, ~~where openparkan draws level 0 everywhere~~. The summit
  stands on the corner of four 106 m squares, though, and (10, 6), which holds level 0's highest
  vertex, 160.35 at (1063.74, 735.67), stands at 8 and is drawn at level 0: from the start the
  summit is drawn half at each level.
- **What hides the glow is the flank, not the summit** (*measured*, `Land.msh` of map 31). From
  the start, the eye 3 m over the ground, the line over the cone touches the ground 14.9 m short of
  the effects, at 155.12, and passes 161.72 over their place, 3.2 m above them — **at both
  levels**, the same vertex. So the level does not change openparkan's frames from there. From
  further off on that line less is hidden, 160.58 at 350 m.
- **Where the recording stood** (*seen*, and *inferred*). At 4:19.0 the glow is 196 px left of
  the sight and 239 px above it, on a game view 1430 px wide at 1080 lines, with a unit 75 px right
  of the sight; at 4:25.0 it is 362 px left and 343 above, the unit dead ahead and twice the
  size; and the target panel's *Small Factory* is 83 m off, then 159 m. ~~Taking the factory for clan
  2's `splant01` and the unit for clan 4's `31mons`, the two bearings put the hero at (1188, 356)
  and (1182, 444), 408 m and then 323 m from the crater, south-south-east of it, and openparkan's
  frame from the first place puts the unit and the crater where the recording does.~~ — *corrected*
  2026-12-20: the satellite map and the radar put the hero at (1110.5, 366.8) at 4:19.0 and
  (1049.8, 428.2) at 4:25.0, and the crater in view is another volcano's
  ([below](#bolts-streams-and-fades--read-and-measured), "The recording looks at the other
  volcano"); the unit was not `31mons`. What follows was measured from (1188, 356) about the
  first volcano, and holds of that place alone. There the
  read's line passes **161.4 to 163.4** over the effects' place at the game's levels (162.7 to
  163.4 at level 0 alone): more of the glow hidden than from the start, not less. openparkan's
  frame there shows the flame's top over a flat summit and almost none of the yellow: 1 pixel with
  red over 200 and green over 120 about the crater, and 19 with the whole landscape drawn at level
  1 (8 s into the mission, at 1430 × 1060); the recording shows a bright yellow core standing on a
  pointed summit, 214 such pixels, 20 px across.

So the depth test and the place are the game's, the engine's comparison was made from another
side of the cone, and from the recording's own the read hides more of the glow than the recording
does. ~~What lets the recording's glow stand on the peak is not established; the summit's outline is
where the two frames part.~~

**The pointed summit is level 1's** (*measured* 2026-12-18). The engine moves none of the map's
vertices: about the crater it drew level 0's as stored, the highest within 25 m 160.35, and its
ground there is that level's face; level 1 keeps no vertex above 159.22 there, the 160.35 among
those it drops. Read against the recording's outline: at 4:19.0 its two flanks, fitted on the
columns clear of the smoke 1 to 4 degrees either side of the apex, fall 0.55 and 0.36 of a degree a
degree, left and right, the apex over the glow. The same outline was traced through the map's own
faces from 136 places, every 5° of bearing from 250° to 330° about the crater and every 25 m from
300 to 475 m, 3.5 m over the ground: with the apex within 0.4° of the crater, **level 0's flanks
never fall faster than 0.42 and 0.27** (59 places), a rounded top, and level 1's fall 0.45 to 0.75
and 0.28 to 0.45 from 13 places, every one at a bearing of 255° to 270°, south and a little west of
the crater. So the recording's summit is level 1's, seen from some 20° west of the place the two
bearings put it at, which lies on a corner where level 1's apex stands 1° off the crater. From
those places the line over the crater passes 0.9 to 4.3 m over the effects at level 1 and 0.9 to
5.5 m at level 0. openparkan now draws each square at the game's level for it
(`parkan_world::terrain::Levels`), and its frame from 425 m on the bearing of 265°, at (1022.85,
321.24), shows the pointed summit with the glow standing on it; from (1188, 356) it shows the 19
yellow pixels that drawing the whole landscape at level 1 gave. ~~*Not separated*: where the
recording stood, and so whether the 214 yellow pixels it shows are the glow's whole draw from
there, which turns on the flicker's moment as well.~~ — *separated* 2026-12-20: the outline above
was traced about the first volcano, and the recording's summit is the second's, so the 13 places
say nothing of where it stood. The second's crater stands in square (7, 5), 13 in squared squares
from the eye's (10, 3) at 4:19.0, so it too is drawn at level 1 from there: its ground under the
effects is 119.07 at level 1 and 120.80 at level 0, under the effects' 120.97 (`Land.msh` of map
31). openparkan's frame from the radar's place shows that summit pointed, as the recording's
is, and the 214 yellow pixels are the glow's whole draw from there (below).

**Searched on that arc, and not found there** (*measured* 2026-12-20). openparkan's hero stood
facing the crater at 280 s, 1430 × 1080, in 22 frames from 17 places on bearings 250° to 275°,
350 to 475 m out. With its sight
where the mission's start leaves it, pitched up, the crater stood 2 to 8° under the sight's middle
in all 12 frames from 350 and 425 m; the recording's at 4:19.0 stands 239 px over it, with the
plain's horizon through the sight, so the recording's hero had levelled it. From the arc the
crater is 14 to 16° up from 425 and 475 m: every place there but the arc's western end — 250° at
425 and 475 m, 255° at 475 m — stands on the plain at 33 to 37 m (`Land.msh` of map 31), as the recording's does. With the sight level
(`--sight-level`), from 425 and 475 m on 255° to 275°, nine frames show the volcano as the
recording does (the tenth looks into a building), each apex pointed, and about the apex
**2 to 32 yellow pixels** — red over 200 and green over 120 — and 2100 to 5700 of green over 60 in
the 60-px square about them. The recording's in the same box, on its game view brought to 1440 ×
1080, over the five frames 4:19.0 to 4:19.4: **209 to 296**, 19 to 20 px across, and 37 700 to
47 000. Side by side, 265° and 425 m against 4:19.2, the engine's glow is a small blob mostly behind
the apex and the recording's a bright core 20 px across standing on a broader top. So no place on
the arc gives the recording's glow, the yellow there a tenth of it and less; ~~where the recording
stood, and what stands its glow on the top whole, are not established.~~ — the arc was about the
wrong volcano (below), and from where the recording stood the engine's glow is the recording's.

**The recording looks at the other volcano** (*measured* 2026-12-20). C03 M01 places four
`s_tree_33`: at (1059.89, 744.62, 159.62) under a placed scale of 3, the one everything above
was measured about, and at (745.86, 580.96, 121.71) under 2, (340.63, 546.06, 139.60) under 4
and (875.21, 1144.61, 104.72) under 2. From 4:06 to 4:26 Part 5's hero walks under the second,
and the place comes out of the recording's own HUD twice over:

- **The satellite map, 4:06.4–4:12.9.** The map is open over those seconds, the whole map north
  up, a layout unit to 1696.69 ÷ 256 = 6.63 m
  ([35-hud.md](35-hud.md#the-satellite-map)); its grid lines, every 32 texels, stand at 4.461
  video pixels to the texel across and 4.455 down, which ties the texture to the video, and the
  Small Factory's gears stand where that puts `splant01`. The hero's mark, the filled square in
  its green outline, steps a whole unit at a time, as the read rounds it; on the frame where both
  its x and its y step, 4:12.65, it crosses the corner (1057.1, 308.2). From 4:06.9 to 4:12.65 it
  goes 73 m, 12.7 m/s, north-west and then north, and its heading line points north-west.
- **The radar, 4:19.0–4:25.75.** The disc turns with the camera and lays a contact 60 × d ÷ R from
  its middle, R the 250 its figure reads ([35-hud.md](35-hud.md#the-radar--read-and-seen)). Three
  buildings show on it as the 5-unit squares, the Small Factory (1136.21, 291.29), the generator
  (1271.5, 493.76) and the bunker `sbunk02` (974.27, 511.42), and the one place and heading that
  lays all three on their marks fits them to 0.2–1.0 m (rms) on each of 28 frames at 4 a second:
  **(1110.5, 366.8) at 4:19.0, the camera's heading 137.8° from east**, and (1042.9, 435.5) at
  4:25.75, 96 m on at 14.3 m/s, heading 133°. The north mark's own angle gives 137.7° at 4:19.0.
  From the map's last corner to the radar's first it is 79 m in 6.35 s. *Control*: at 4:08.0 the
  radar holds one building, the factory, 65.9 m off; the map's mark puts it 66.7 ± 4.7 m off.

From (1110.5, 366.8) the second volcano's crater stands 423 m off and 11.8° left of the heading,
and the first's 381 m off and 40° right, outside the field's half of 37°; the recording's glow
stands 12.5° left of the sight (208 px of 947.2 to the radian, 1440 wide), and over the 28 frames
0.7 to 1.2° further left than the fit puts the second crater. The target panel's 84 m and 159 m
are the factory's 80 m and 162 m across the ground from the 4:19.0 and 4:25.0 places, its node
sphere higher. openparkan's frame from (1110.5, 366.8), turned to 137.8° and the mission 162 s
old (its objectives screen opens at about 1:37), draws what the recording's does: the volcano left of
the sight with the lower hill to its right, the unit just right of the sight, the radar's marks
where the recording's are. The recording's sight is pitched 3 to 5° under level: the crater
stands 55 to 90 px higher in its frames than in openparkan's levelled ones.

**From there the engine's glow is the recording's** (*measured*). The same measure as above,
red over 200 and green over 120 in the 60-px square about the yellow's middle, on the game view
brought to 1440 × 1080 by BT.709, and openparkan at 1440 × 1080 from each fitted place and
heading with the mission as old:

| | 4:19.0 | 4:19.5 | 4:20.0 | 4:23.0 | 4:24.5 | 4:25.0 | 4:25.5 |
|---|---:|---:|---:|---:|---:|---:|---:|
| the recording | 262 | 260 | 322 | 475 | 392 | 429 | 485 |
| openparkan, as it drew a stream then | 252 | 250 | 263 | 339 | 340 | 459 | 450 |
| openparkan now (below) | 262 | 240 | 320 | 389 | 423 | 625 | 518 |

0.71 to 1.07 of it then, and 0.82 to 1.46 now. At 4:08.0, from the map's place (1082.5, 251.7)
facing the same volcano 473 m off, the recording has **183** and openparkan had **186**. The frames left out are those the
recording's order menu covers, 4:20.25 to 4:22.5, where the glow under it reads 87 to 124, and
three engine runs in which the hero, stood on one spot from the mission's start, was killed.
*Control on the encoding*: the HUD's orange gauge bars, (255, 180, 80) over their art, have a
median (183, 137, 66) in the recording's frames at 4:19 and (181, 137, 66) in openparkan's.

So the tenth was the wrong volcano: the first, seen from the arc, and the second, in the
recording. The depth test, the effects' place and the summit's level are the game's on both, and
the engine's glow is as bright as the recording's from where the recording stood.

**What still differed was its shape** (*measured*). At the same threshold, between the 3rd and
97th percentiles, on the same seven frames, the recording's yellow is **16 to 25 px across and
16 to 26 tall**, **7.0 to 9.0 m** across at the radar's distances, and openparkan's, as it drew a
stream then, **10 to 15
across and 22 to 39 tall**, 4.5 to 6.1 m: about 0.65 of the width, and a column 1.6 to 2.8 times
as tall as it is wide where the recording's is 0.8 to 1.4.

**The column was the engine's streak** (*read*, and *measured* 2026-12-20). A stream's particle
is a mode-0 sprite in its own matrix ([below](#bolts-streams-and-fades--read-and-measured),
"And the particle is a mode-0 sprite in it"), and openparkan drew every particle whose x and y
sizes differ as a streak along that matrix's first axis instead, x long and y wide, turned
toward the eye. Each of `tree_light_33b`'s and of `tree_light_33a`'s flame's particles draws its
own size jitter on each axis, so every one of them was a streak: on the volcano the matrix's first
axis is `Exp_X`'s (1, 0, 0) turned by the placed 0.219 rad, which the view at 4:19 looks along
within 40°, so the glow's 8 to 10 m along it showed half of themselves across and its 8 to 10 m
of width stood up. Drawn as the read has it:

| at 4:19.0 | frames | yellow pixels | across | tall | tall ÷ across |
|---|---:|---:|---:|---:|---:|
| the recording, 4:19.0–4:20.0 at 60 a second | 60 | 219–313, 261 | 15–18, 17 | 14–26, 17 | 0.82–1.64, 1.00 |
| openparkan, its matrix turned (ticks 9720–9774) | 10 | 227–301, 271 | 14–16, 15 | 15–28, 22 | 0.99–1.90, 1.41 |
| openparkan as it was, one frame | 1 | 252 | 10 | 27 | 2.70 |

the 5th and 95th percentiles and the median, in pixels at 1440 × 1080, the recording's frames
brought to that size from 4K as before. On the seven frames along the walk openparkan's yellow is
now 14 to 20.5 px across, 6.3 to 7.8 m, against the recording's 7.0 to 9.0, and at 4:08.0 from the
map's place 11 to 12 px and 130 to 179 pixels over five frames against the recording's 6 to 13
and 102 to 202 over 14. What is left is a median 2 px narrower and 5 px taller at 4:19, within
both spreads; bringing openparkan's frames up to the video's 2855 px and back moves neither.

**Each particle draws its own far ends as it leaves** (*read*, and *seen*).
After the number for its material's phase (`0x10011d84`) the spawn draws the
position jitter +112..+120, z first, and adds it to the high end +100..+108
(`0x10011e81`–`0x10011f33`), then the size jitter +160..+168, z first, onto
+148..+156 (`0x10011f60`–`0x10011f7f`), each a uniform in ±half, and keeps both
with the particle (`0x10012bf0`). The volcano's smoke ends 100 ± 30 m up and
± 10 m to each side, a chimney's 50 ± 15 m up; so no two puffs travel the same
line, and a plume breaks into the separate billows the recording shows (4:19.4
on), where puffs all on one line had made a smooth cone.

**And a matrix of its own, every axis a unit long** (*read*, and *seen*). The spawn
also keeps a matrix with each particle (`0x10011daf`–`0x10011e73`, into the ring's
64-byte slots at `+0x34`), which the draw copies out and turns it through in place
of the instance's (`0x10012279`–`0x10012298`; the eye is put into it by `g_FastProc`'s
`+0x68` at `0x100122c6`). Its columns, as the builder `0x100030d0` lays them, are:

- **first**, the way the effect moved since the last emission, the position less
  the stamped one over the time between (`0x10011b04`–`0x10011b62`) — or, where that is
  exactly nothing, the frame's own first axis (`0x10011b83`–`0x10011bb1`, the column
  reader `0x100031b0` with 0) — made unit by `g_FastProc`'s `+0x34` (`0x10011bd6`);
- **second**, the frame's **third** axis (`0x100031b0` with 2, `0x10011daf`) crossed
  with the first (`0x10003150` at `0x10011dd5`), and then put through `g_FastProc`'s
  **`+0x98`** (`0x10011de4`). That slot **normalises the vector in place and answers the
  length it had**: the plain build `Ngi32.dll:0x10024a50` writes the three scaled
  components back (`0x10024ad5`–`0x10024ada`) and leaves the length on the stack, and the
  SSE builds `0x1001dfa0` and `0x1001df50` store the vector with `movhps`/`movss` and return
  length² × its reciprocal root — the same slot the camera's frame uses
  ([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)). Where that
  length is not above 0 (`[0x1001e224]`, 0.0) the frame about the first alone stands in
  (`0x100038d0` at `0x10011e75`, orthonormal itself: the direction, its horizontal side
  made unit by `+0x34`, and their cross);
- **third**, the first crossed with the second (`0x10011e07`), a unit since they are;
- and the place the particle left, with (0, 0, 0, 1) under them.

**The test for "exactly nothing" is exact, ~~and a still effect passes it~~** (*read* 2026-12-24)
**— a still effect passes it once in a while**. The first emission copies the effect's place, column 3
of the matrix the manager hands it, bit for bit into the emitter's `+0x4c` (`0x10011668`–`0x100116bf`).
Each later one takes the way as the place less that over the time since the stamp, compares its squared
length with 0 (`0x10011b83`), and steps `+0x4c` along the way by one interval (`0x10011c0f`–
`0x10011c63`). ~~So a place that never changes gives 0 every time and the frame's first axis.~~ The axis
that stands in for a way of nothing is what the step then goes by, so the stamped place leaves an effect
that never moves, and comes back to it over the next few emissions
([A still effect's particles turn about](#a-still-effects-particles-turn-about--read-measured-and-seen)).
There is no tolerance: a difference in the last bit of one coordinate is a whole way, and turns the
particle onto it.

**A stream has a third channel, for the place its particles leave from** (*read*, and *measured*
2026-12-24). Low +40, high +52, jitter +64 and exponents +76 are loaded beside the other two
(`0x10011330`–`0x10011431`), the jitter drawn once, there, into the high end. The update adds the
channel to the effect's place by the progress through the window (`0x10011a8b`–`0x10011aff`), along
the **world's** axes, neither turned nor scaled, before it takes the way. On **all 237** streams its
low, high and jitter are zero and its exponents 1, so it moves nothing and openparkan leaves it out.
The control is the particles' own channel, whose high end is not zero on 179 of the same 237.

So **the matrix carries no length at all**: not the frame's third axis's, which an
earlier reading here had on the second and third axes because it took `+0x98` for a
length alone, and not the instance's scale either, which is in the instance's matrix
and not in this one. A particle's place and size are the block's figures **in metres**,
laid along the way the effect went. That is what the recording shows: the Large
Factory's plume dark to about 29 m over the chimney and 31 across, the block's own
50 ± 15 m and 30 fading as it does, where 2.6-long axes would have made it 130 and 78.
*Measured*: 47 of the 237 streams are in the 45 effects whose header scale is not 1,
and the 32 effects that carry one and the same `NE_Plzm02_W` block, byte for byte — a
spark trail 0.1 m growing to 0.5 — carry header scales from 0.03 to 3; by the read the
trail is the same size behind all of them. A frame of the other hand turns the second
axis round: it is the third crossed with the first, not the frame's own second.

**And the particle is a mode-0 sprite in it** (*read* 2026-12-20). The load writes 0 into the
`+0xc` of every particle of the ring (`0x1001158d`, its material's handle beside it at `+0x10`),
which is the word the particle's draw switches on
([above](#a-sprites-mode--read-measured-and-seen)), and the draw hands that routine the
particle's matrix and the eye put into it (`0x10012279`–`0x100122df`). So a stream's particle
faces the eye **in its own matrix's space** and comes out stretched by its size along that
matrix's axes, x along the first, y the second and z the third, as every mode-0 sprite comes out
of its frame: on a still effect whose frame's third axis stands up, x and y size it across and z
up, from whichever side it is seen. *Measured*: **183** of the 237 streams, in 111 effects, give
x and y apart — 38 at an end and 181 by a jitter, which each axis draws for itself — and 62 give z
apart from x. openparkan drew those 183 as streaks along the particle's first axis, x long and y
wide, turned toward the eye; it draws them as the read has them now
([above](#bolts-streams-and-fades--read-and-measured), "The column was the engine's streak").

**A fade value.** A burst particle hands the renderer
**+8 + (+12 − +8) × age^+16** (`0x100013c2`), a stream particle
+4 + (+8 − +4) × age^+12 (`0x10012322`), a sprite +20 + (+24 − +20) ×
progress^+28 (`0x10010881`). The renderer draws nothing at 0
(`Terrain.dll:0x1002887e`), and type 10's lumps never hand it theirs
([above](#type-10-is-a-lump-of-geometry--read-measured-and-seen)). *Measured*: 1197 of the 1321 burst blocks fall
from start to end, 118 hold and 6 rise; 233 of the 237 streams fall and 4
hold.

**The value stands in for the material's ambient alpha** (*derived*):

- The renderer copies the state the value arrives in (`Terrain.dll:0x100288e1`,
  `0x10029aa0`) into the draw item's material block (`0x10028287`). That block's
  `+0x20` is the entry's ambient alpha
  ([07-objects.md](07-objects.md#how-a-material-reaches-the-device--read-and-measured)).
- The device material makes it its diffuse alpha (`0x100308af`), so the value
  scales the texture's alpha.
- An effect sprite's draw item carries draw flags 4 (`0x100282a3`), without the
  `0x10` that turns Direct3D's lighting on. `Ngi32.dll` draws such an item as
  pre-lit vertices, FVF `0x1e2` (`0x100075fb`), and their colour is the material's
  ambient with the ambient alpha as its alpha
  ([below](#how-an-effect-sprite-is-coloured--read-and-measured)).
- *Measured*: 233 of the 243 materials the effects draw carry a black diffuse and
  an ambient colour, the unlit glow of
  [07-objects.md](07-objects.md#how-a-material-reaches-the-device--read-and-measured).
- *Seen*: the hero's laser is red and pink, while its `LASER.0` is grey and only
  its materials' ambient is red.
- **A blend adds to what the surface holds** (*derived*). Direct3D's fixed-function
  blend states work on the render target's stored values, with no conversion
  from display space. The game draws to a 16-bit surface
  ([05-engine.md](05-engine.md)), so an additive sprite adds its colour times its
  alpha to the display-space pixel. Over Mission 01's lavender sky that saturates
  red wherever the laser's texture alpha is above about a third. *Seen*: the
  recording's beam is a broad pink band, and yellow `NE_Laser_Y` makes its core
  white, not yellow.
- *Seen*, not explained: near the camera the recording's beam looks broader than a
  0.4 m strip whose alpha peaks in the middle quarter. The width is not the answer —
  `hero_laser_bullet`'s +24 and +28 are 0.4 and 0.4 (*measured*, above).

### A still effect's particles turn about — *read*, *measured* and *seen*

A stream's particle lies along the way its effect went, and one whose effect stands still along the
frame's first axis ([above](#bolts-streams-and-fades--read-and-measured)). It does so only by turns, and
on a few plants a particle now and then **stands straight up**. That is the flame of `s_tree_34` in C03
M03's briefing, which leaps over its ridge for four seconds and burns flat before and after.

**The step goes by the axis that stood in** (*read* 2026-12-24). The update works its way out into three
words on its stack. Where that is exactly nothing it writes the frame's first axis **over** them, with
the length the axis has (`Effect.dll:0x10011b90`–`0x10011bb1`); it normalises a copy for the particle
(`0x10011bb5`–`0x10011bd6`); and the step of the stamped place multiplies the three words themselves by
the interval (`0x10011c14`–`0x10011c2c`). So an emission that finds no way pushes the stamped place an
interval of the axis off the effect, 0.08 m on a unit axis at 0.08 s. The next finds that much of a way
back, against the axis, and brings the stamp home by the share of the time since the last emission that
an interval is; what is left is that much less, and less again, until the last bits round away and the way
is nothing once more. The way is worked out once an update, before the loop, and the particle leaves from
the stamped place after the step.

- **A particle's first axis is by turns the frame's and its opposite.** Its second turns with it and its
  third does not, so a sprite sized alike both ways looks the same, and a particle that drifts along its x
  goes to one side and the other. The library is made for it (*measured*): of the 81 streams that scenery's
  and buildings' controllers name, **77** drift along the third axis alone. The other four are
  `tree_smoke_64`'s two, 0.4 m aside, and one each in the construction ray's `B_Sphere_Start` and
  `B_Sphere_Start_BT`, whose clouds go 100 m along the first: up into the sky and down into the ground,
  and [two recordings show it](#the-construction-rays-clouds-go-up-one-at-a-time--read-measured-and-seen).
- **The last way home is along one coordinate.** The stamped place is three singles, and they do not step
  alike: 0.00012 m between neighbours at 1241.7 and 1870.3, 0.0000076 at 98.7. The remainder shrinks by the
  same share on each, so the coordinate that began with the most steps is the last to come home, and the
  particle that leaves then lies along it. On a level first axis that is x or y. On a leaning one it can be
  the height: where the axis's z over the step of singles at the plant's height is more than its x and its
  y over theirs. *Measured* over the campaign's plants and stones, that is so of **5** of 349 streams, and
  all five are `tree_light_34`, three in C03 M04 and two in C03 M03.
- **How often it happens hangs on the clock.** The clock is whole milliseconds, by steps of 1, 2, 4, 8 or
  more as the machine has been on
  ([above](#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen)), and the stamp a single to
  which 0.08 is added each time. Between 2 and 32 s each addition loses 0.076 µs, so by 20 s the stamp
  stands 17 µs behind the millisecond and by 28 s 25. A particle due on a millisecond that has a pass in it
  leaves that much late, and the remainder shrinks in one step to 0.0002 of itself. On this plant, whose
  first axis is 3 long and starts it off with 1695, 984 and 2442 steps of its three singles, that is 0.4,
  0.2 and 0.6 of a step: nothing, nothing and one. **So for some eight seconds, and only then, every third
  particle can be an upright one**, if a pass falls on each one's own step of the clock. Before, the remainder is gone at once; after 32 s the stamp gains 1.8 µs
  an addition and sweeps the whole millisecond, and one comes now and then.

So it is the clock's step that decides it, and not only the pace of the passes. 80 ms is a whole number of
steps of 1, 2, 4, 8 or 16 ms, so every particle is due on a step, and the coarser the steps are the more of
them a pass at 60 a second lands on. The share of upright ones over the effect's age, from the recurrence run
in singles with a pass every 16.68 ms, each off its time by 0.3 ms (one standard deviation, chosen and not
measured), means of sixty starts (*measured*, on the read, not the game):

| the clock's step | 8–16 s | 20–24 s | 24–28 s | 28–32 s | 128–200 s |
|---|---:|---:|---:|---:|---:|
| 1 ms | 0.00 | 0.00 | 0.00 | 0.00 | 0.01 |
| 2 ms | 0.00 | 0.00 | 0.00 | 0.00 | 0.02 |
| 4 ms | 0 | 0 | 0 | 0 | 0.03 |
| **8 ms** | 0 | **0.09** | **0.07** | 0 | 0.02 |
| 16 ms | 0 | **0.31** | **0.21** | 0 | 0 |
| 32 ms | 0 | **0.16** | **0.14** | 0 | 0.02 |
| 64 ms | 0 | 0 | 0 | 0 | 0.10 |

At 8 ms a start has 0 to 0.21 in the shot, by where the steps fall on the passes. `tree_light_45b` on C04 M01's
`s_tree_48`, whose z is not the last home, has **none** at any of the seven, at any age to 200 s.

**The recording shows them leave one by one** (*seen*, and *measured* 2026-12-24, "Let's Play - Parkan:
Iron Strategy, Part 7 "Interception, Foggy Island"", SClHxo5ydjQ, every frame of 0:35.4 to 0:39.4, each
laid on the one before by the camera's own turn). A flat particle leaves unseen behind the crest. An
upright one is a patch of new flame over it, whole on its first frame, and there are ten: 0:35.62,
0:35.85, 0:36.42, 0:36.65, 0:37.53, 0:37.77, 0:38.33, 0:38.57, 0:39.13 and 0:39.37. In emissions of 0.08 s
they are **3, 7, 3, 11, 3, 7, 3, 7 and 3 apart**: 10 of 48.

**That is a clock of 8 ms at one pass a refresh, and no other** (*measured* 2026-12-27, on the read). Five
emissions are 24 refreshes at 60 Hz, so where the passes fall on the steps comes round every five. At 8 ms two or
three emissions running have a pass on their own step and the rest one 8 ms later. A particle that leaves
on its step brings the place all but home from the push before it, and the next stands up; one that leaves
8 ms late leaves an eleventh of the way to go, and two or three more go by before it is home. From that come threes and sevens by
turns, and one longer gap where the refresh, not quite 60 Hz, moves the steps on by an emission. Of 32,000 starts at a
refresh of 16.662 to 16.698 ms, with the passes 0 to 1 ms uneven, **451 have the ten to the emission and no
others among the 48, and 3804 differ from it in two places at most. Of 32,000 at each of 1, 2, 4, 16, 32 and 64 ms, none comes
within two.** And 8 ms is what the plume moves by eight seconds later in the same briefing
([above](#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen)).

~~That is a share of 0.21, so the game drew far more often than the recording's 60 a second (*inferred*): a
pass every 16.7 ms would give one or none, one every 8.3 ms three, and one every 1 to 4 ms five to twelve.~~
That was reckoned on a clock that tells every millisecond, which a machine on for a day has not
([21-briefing](21-briefing.md#against-the-recording--measured), "The game's own clock"). Nothing paces a
briefing otherwise: the mission loop runs one takt a pass in both (`iron3d.dll:0x1005ea69`).

**Both controls hold**:

- *The plant in play.* At 8 ms the recurrence says one in 40 to 100 from half a minute on. In 5:30.5
  to 5:37.0 of the same recording, 81 emissions of the same flame, **two** throw such a patch over it, at
  5:33.08 and 5:33.57, six emissions apart: one in 40.
- *The same kind of flame, on `s_tree_48`.* None at the shot's age, 28.8 to 31.2 s, whatever the clock's step.
  The shape of its glow is
  the read's ([Not resolved](#not-resolved), the entry on `tree_light_34`). Frame by frame it says little:
  over the 155 of 1:03.1–1:05.7 of Part 8, four change by more than 2.2 times the median, each a lobe at
  the glow's edge and none a column, and the glow is bright enough to hide one.

**openparkan** keeps a stamped place in each stream and steps it as read, on the singles the game has, once a
tick, as a pass does, in a briefing and in play alike. Its machine is one just switched on, so the shot burns
flat; with `--uptime 24` nine of 47 stand up in it. Until 2026-12-27 it
updated a stream on every millisecond in a briefing, a stand-in.

### The construction ray's clouds go up one at a time — *read*, *measured* and *seen*

`B_Sphere_Start` and `B_Sphere_Start_BT` hold the same ninth block: from 1.2 to 4.0 s of the ray a cloud 30
to 50 m across every 0.08 s, 34 in all, each going 100 m along its first axis in 0.64 s and fading as it goes.
The frame's first axis is the world's height, as long as the construction sphere's radius
(`Control.dll:0x10002e72`–`0x10002f8a`, [32-builder.md](32-builder.md#the-construction-sphere--read-and-measured)).
It is handed over once, at the load, no builder's beam has a part in it, and the building is neither shown nor
placed until the ray is off, so **the effect is still**. The stamped place is pushed up, 7.5 m over the Small
Mine's site, and comes home from above over the next emissions, and every cloud that leaves on the way home
goes **down**. The first of the 34 goes up, then one each time the stamp is home, and never two running. The
clouds that go down are in the ground and are not seen.

How many go up is the pace of the passes, for the later a cloud leaves on its interval the more of the way is
left. For the Small Mine of Mission 03, 93.5 m in radius at a height of 84.3, with the passes 0.3 ms uneven and
the clock's step 1 ms:

| a pass every | clouds up, of 34 | apart, on average |
|---|---:|---:|
| 1 ms | 9.8 | 3.7 |
| 4 ms | 8.6 | 4.1 |
| 8.3 ms | 6.7 | 5.3 |
| 16.7 ms | 5.7 | 6.4 |
| 33.3 ms | 5.0 | 7.4 |

**Two recordings show it** (*seen*, and *measured* 2026-12-24). What the read makes of them, and the 34 in an
unbroken column that openparkan drew before, were written down before a frame was looked at. `build_ray.wav`
found the rays: of nineteen soundtracks three hold it, at 0.19, 0.53 and 0.80 against a noise of 0.05.

- "training mission 3 The field base" (DW8XuX10y0U), the mine above, from an eye 266 m off fitted to six of
  its features within 3.5 px. In the strip of open sky beside the column, 7 to 23 m left of it, **five**
  clouds climb, at 3:52.07, 52.64, 53.35, 53.91 and 54.41, with sky as it was between them: about 7, 9, 7 and
  6 emissions apart.
- "Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw), another building, through the factory page's
  glass: **five**, at 15:28.53, 29.17, 29.81, 30.46 and 31.09, each 8 emissions after the last.
- "Part 6.5" (9SBZOCWv_vE), 9:00.4, looks down on the site, and the clouds leave by the top of the frame. It
  does not tell.

Drawn from the same eye, openparkan's clouds climb at the recording's slope, so the streaks are these and no
other block's. All 34 sent up fill the strip from 1.6 s to the dome. **So most go down, as read.**

**Over these rays the game drew about 60 times a second, not hundreds.** The five of Mission 03 come out, each
within one emission, in 14 plays of a hundred at 16.7 ms, in three or four at 25 and 33, and in none at 8.3 ms
or less, on a clock of 1 ms. In Part 6 none of 220 frames is a
repeat and the unit turning on the page turns alike in each, to a twentieth. Its even eights are a poor fit all
the same: one play in sixteen at the best, and only for a site near 20 m high; that building's sphere was not
worked out. Nor can the machine have been on for long: at a step of 8 ms or more a ray's later clouds
go up three to five apart, and of 2000 plays at each such step, with the passes up to 0.3 ms uneven, none has
either recording's five (*measured* 2026-12-27, on the read). Part 6's own step is 2 ms
([above](#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen)). That the ring holds eight too is chance: Mission 03's five span 29 emissions, not 32.

**openparkan**, as first mended, updated a stream on every whole millisecond everywhere, and sent up ten. On
its tick it sends five or six, the first three on Mission 03 where the recording has them.

### How an effect sprite is coloured — *read*, and *measured*

**The device material is never built for one.** `CStridedPrimitive::RenderVB` gates both
the device material (`Terrain.dll:0x10030620`) and the software shade that stands in for it
on draw flag `0x10` (`0x1002fe3d`), and an effect sprite's item carries 4. With the flag
clear the draw goes straight to the unlit vertex paths chosen at `0x10030104`: a buffer of
FVF **`0x1c2`** — `XYZ | DIFFUSE | SPECULAR | TEX1`, 28 bytes a vertex — for one texture
stage (`0x1002f1e0`) and `0x2c2` for two (`0x1002f3a0`, `0x1002f480`), against `0x112`
(`XYZ | NORMAL | TEX1`) and `0x212` on the lit side. The expansion copies the item's colour
stream into each vertex's diffuse and its specular stream into the specular
(`0x1003534f`, `0x100355bd`). `Ngi32.dll` then sets the format from the same flags:
`0x1c4` for flag 8, `0x112` for flag `0x10` and **`0x1e2`** otherwise (`0x100075fb`).

**The item carries one colour, not a stream.** Building it (`0x10028260`), `CShade` copies
the material entry to the item's `+0x70`, sets the draw flags to 4 (`0x100282a3`) and then
**overrides what the caller passed**: it writes one `D3DCOLOR` at the item's `+0x19c` and
one at `+0x1a0` and points the diffuse and specular streams at them **with a stride of 0**
(`0x1002845b`–`0x100284a1`), so all four vertices of the quad carry the same pair. (What
the emitter passes instead is an all-zero descriptor — `Effect.dll:0x1001e860`, the
particle's slot 8 — so nothing of its own reaches the vertices.)

**Where the pair comes from.** `CShade::RenderEffect` (`Terrain.dll:0x10028840`, the
shade's interface slot 27, which `Effect.dll` calls at `0x100099df`) is handed the material
entry the manager gave the sprite, with the fade already written into the entry's **ambient
alpha `+0x20`** (`Effect.dll:0x100099a8`); it draws nothing at exactly 0 (`0x1002887e`), and
takes anything else on, wrapped into a byte if it is under 0
([above](#a-burst-is-groups-that-leave-one-after-another--read-and-measured)).
The item builder then asks the **Shader** component — `Comp.ini` names component 6
`terrain.dll!CreateShader` — through `shade+0xbd0` slot 4 (`0x10028220`, `0x1002824e`),
which is `0x1004f710`, with the entry, the distance to the eye (`0x1003c340`) and effect
draw flag 4. It reads three components at the block's `+0x14`, `+0x18` and `+0x1c`
(`0x1004f71c` and on) and the alpha at `+0x20` (`0x1004f82f`), which is the slot the fade
arrives in:

```
diffuse  = knee(ambient.r), knee(ambient.g), knee(ambient.b), ambient alpha   x 255
           knee(c) = c              c <= 1
                     c/6 + 5/6      1 < c <= 7
                     2              c > 7
specular = 0, 0, 0, fog             x 255
           fog = 1                              d^2 <= near^2   (0x1004bf20)
                 0                              d^2 >= far^2
                 1 - (d^2 - near^2) x k         between
```

so an effect sprite fogs **linearly in the squared distance**, as every lit item does
([10-sky.md](10-sky.md#fog)): half way to a fog ending at 500 it keeps three quarters of
itself, where a fog linear in the distance keeps half.

**One factor for the whole sprite, at its first vertex's distance** (*read*). The distance
the shader component is handed is item slot 5's answer (the call at `0x10028436`), the
routine the sorted layer files the item by: `0x1003c340` takes the vertex the item's first
index names, carries it into the world by the item's matrix, and answers its distance from
the point it is handed — d² times `g_FastProc`'s `+0x2c` of d² (`0x1003c461`–`0x1003c476`),
which is a reciprocal square root (an `rsqrtss` in `Ngi32.dll`'s SSE build, `0x1001d6d0`,
and a table in the other, `0x10024660`, which the slot at `0x1003a084` is set to at
`0x100040a8` and `0x100034a1`), so *d* itself, which `0x1004bf20` squares again
(`0x1004bf4b`). The point is `CShade+0xb98`, the fourth column of the camera's matrix, which
the shade copies there as it takes the camera (`0x100464f1`–`0x1004653c`): **the eye**, not
the eye-space depth and not the sprite's middle. On the shade's unit quad the first vertex is
the corner (−½, ½) ([Effect sprites are drawn far to near](#effect-sprites-are-drawn-far-to-near--read-and-seen)),
on a dome's piece its own first, and the one factor goes into the specular word every corner
of the item shares (stride 0, above). Direct3D's vertex fog then has four equal factors to
interpolate, so the whole quad keeps the same share of itself: a sprite 40 m deep, seen
edge-on from 100 m with its near corner first, is fogged at 100 m to its far edge. The engine
does the same now, from the distance it files the quad by; it had fogged each pixel at its own
distance.

Effect draw flag 4 — header flag `0x2000`, which only `env_lightning` carries — forces the
factor to 1, so that effect never fogs. One branch is left over: with the shader's own `+0x3c`
bit 0 set the diffuse is replaced by green alone at `(r + g + b) × 0.33 × 7` held at 255 (`0x1004f900`),
a monochrome mode nothing found switches on.

**So a fade scales alpha, not colour** (*read*). The colour on every vertex is the
material's ambient — the unlit glow of
[07-objects.md](07-objects.md#how-a-material-reaches-the-device--read-and-measured) — with
no scene colour added, and the fade is the alpha the texture stage multiplies the texture's
alpha by. *Measured* over the **243** materials the effects draw: **all 1598 of their
entries carry an ambient alpha of 1.0**, so the fade is the whole of a sprite's alpha, and
not one entry has an ambient component above 1, so the knee never fires on a shipped
effect; 1583 of the 1598 carry a black diffuse, which this path would not read anyway.

**The ambient glides between keys** (*read*, and *measured*). The entry `RenderEffect` is
handed is the block `GetMaterialPhase` filled, whose colours are the lerp toward the next
key by the track's mask (`World3D.dll:0x1000392a`,
[07-objects.md](07-objects.md#how-a-material-reaches-the-device--read-and-measured));
its texture and cell are key *i*'s, whole, and the cell reaches the device as a mesh
batch's does. Of what glides, a sprite shows the ambient alone: the alpha the lerp gives
is overwritten by the fade (`Effect.dll:0x100099a8`), and the diffuse and specular are
not read. Of the 165 animated materials the emitters name, **60 carry the ambient's bit
in their mask, and every one of the 60 has keys whose ambients differ** — `SMOKE_ADD`
(95 references), `SMOKE_DARK` (70), `FIRE_SMOKE2` (60), `SMOKE_R2_ADD` (45),
`SMOKE_G_ADD` (43), `SPLASH_METAL` (42) among them — so their sprites change colour
smoothly across a key, and the last key's glides back toward the first: `FIRE_R3_ADD`'s
23 keys run from `#ffffcc` through orange to black, and from black its last interval
brightens toward the first. The other 105 step. The engine does the same now, carrying
the glided ambient as the sprite's own colour over a white copy of the key's look; it had
drawn each key's colour whole.

### Effect sprites are drawn far to near — *read*, and *seen*

**Every effect sprite goes into one sorted list.** The renderer that draws an
effect sprite (`Terrain.dll:0x10028220`) files its item under the renderer's
group and layer at `+0x1724` and `+0x1728` (`0x100284ab`–`0x100284e5`), which
the shade's render setup sets to **group 1, layer 6** (`0x10042202`–
`0x1004221d`). That layer's descriptor is **type 3**, a `CCamDistSortLayerVB`
([10-sky.md](10-sky.md#the-dome)):

- its add slot (`0x1003e090`) passes over an item whose fade value (item
  `+0x90`) is 0, asks the item for its distance from the camera (item slot 5,
  with the camera at the layer's `+0xc4`), and inserts it into the layer's list
  by a binary search that puts a nearer item **further down**
  (`0x1003e0fa`–`0x1003e1bc`);
- its render (`0x1003e1d0`) walks that list from the top.

So a far sprite is drawn before a near one **whatever each blends with**:
additive, see-through and bit-8 sprites share the one list, and bit 8 only
turns the depth test off for its own item. Nothing writes depth, so the order
is all that decides which lies over which.

*Seen*, on Mission 03, *The Field Base*: with the lode's plume
(`env_mineral`, additive `smoke_r2_add`) between the camera and the Large
Factory, the engine drew the chimneys' black `fire_smoke` crisp through the
nearer plume, because it drew every additive sprite first. Drawn far to near,
the plume lies over the smoke.

**What a layer does with its items' order is its type** (*read*). The factory
(`CreatePrimLayer`, `0x10031760`) jumps six ways on a descriptor's type word (table
`0x10031ae6`) and builds one of five classes on one base (vtable `0x1009adbc`: the
descriptor, the device and the camera). Slot 0 files an item and slot 3 draws the
layer:

| type | vtable | files an item (slot 0) | draws (slot 3) | layers |
|---:|---|---|---|---|
| 0 | `0x1009acfc` | appends it with a key: the shared vertex buffer its format draws through (item slot 1, `0x1002f8e0`), then its vertex and its index bytes (`0x10032030`) | **sorts by that key** and draws (`0x1003f120`; the compare is `0x10040650`): by buffer, not by distance | group 0's four; 9 and 11 of group 1 |
| 1 | `0x1009ad5c` | inserts it by its distance (`0x1003e090`) | walks the list from its top, an item at a time (`0x1003dd10`): **far to near** | **5** |
| 2 | `0x1009ad8c` | appends it (`0x10031ca0`) | walks the array from its start (`0x1003d990`): **as filed** | 0 to 4, 8, 10, 13 |
| 3 | `0x1009ad2c` | type 1's | `CCamDistSortLayerVB::Render` (`0x1003e1d0`): type 1's order, through shared vertex buffers | 6, 7 |
| 4 | — | the factory's panic, *"Illegal primitive sort type"*, and no layer | | |
| 5 | `0x1009accc` | type 2's | type 2's, and **only while setting 26, `UseReflections`, is on** (`0x10032940`) | 12 |

Type 3's class is built on type 1's — its case installs `0x1009ad5c` and then its own
table over it (`0x10031952`, `0x1003195f`) — and type 5's on type 2's (`0x10031a8c`,
`0x10031a99`), which is how the control comes back: the search that finds
`CCamDistSortLayerVB` and its add finds the same add under type 1. Both adds pass over
an item whose fade is 0 (`0x10031cba`, `0x1003e0a8`); type 0's does not ask.

**So the see-through surfaces are drawn far to near too.** Layer 5 is type 1: every
batch `CShade`'s mesh draw files see-through
([07-objects.md](07-objects.md#what-a-blended-batch-writes-and-the-alpha-tests-reference--read))
— a batch whose word carries `0x100`, which is every batch of 46 materials, the palm's
leaves and the glass among them, and a doorway's fade — is an item of its own in one
sorted list, drawn with the depth test and without the depth write, after the whole of
group 0 and before every effect sprite. The water is not among them. A water batch
goes to layer 1, or to layer 12 where `UseReflections` is on and `UseEMBMReflections`
is off (`0x10044510`–`0x1004454b`), neither of them sorted, and it draws opaque
([03-terrain.md](03-terrain.md#the-ground-draws-opaque--read-and-measured)) but in the
mirror, where it is a tenth over what it mirrors
([03-terrain.md](03-terrain.md#how-a-water-face-draws--read)): layer 12
is the plain reflection's, which is why its type hangs on that setting.

**The distance is to the item's first vertex** (*read*). Item slot 5 (`0x1003c340`,
one routine for all four strided kinds of item) asks slot 6 for the position of the
vertex the item's **first index** names — positions + index[0] × stride
(`0x1003c4e0`, `0x1003cc20`) — takes it into the world by the item's own matrix where
it has one (`g_FastProc` slots `0x18` and `0xb0`, by the word at the item's `+0x6e`),
and answers how far that is from the camera's place, which the layer took off the
camera's matrix as the camera was set (`0x10031ec0`, the layer's `+0xc4`). Not the
item's middle. A mesh batch is filed by its first triangle's first corner, and a
sprite by the corner (−½, ½) of the shade's unit quad, whose index list runs 0, 1, 2,
2, 3, 0 (`0x10027cf9`–`0x10027d44`). A type-9 dome's pieces are each an item, made
with the dome's one matrix and filed quads first and then the triangles of its cap
(`0x10028b4b`–`0x10028d8d`), each by its own first vertex — on a quad the corner on
its upper ring and its second segment (`0x10027861`), on every triangle the pole
(`0x100274b6`) — so a dome's far side goes under its near one. The sprite's fog is
taken from the same distance (`0x10028436`).

**A tie goes to the item filed later.** The add's search probes the middle of what is
left of the list (`0x1003e0fa`): a nearer item goes on below the probe, a farther one
above it, and one exactly as far **takes the probe's place**, ahead of the item it
tied with (`0x1003e135`); where the search closes on one item, the new one goes below
it only if it is nearer (`0x1003e169`–`0x1003e193`). So two sprites on one matrix are
drawn the second under the first, and a longer run of equals is left in no one order.

**Layer 7 is for the camera's own unit**
([below](#which-draw-reaches-a-units-own-manager--read-and-measured)).

## Which effects run: the settings switch — *read*, and *measured*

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
level keeps ([above](#an-instances-level--read-and-measured)).

*A correction.* This page had the number as read by nothing in the shipped data,
on a count of 0 negative exponents among 21426. That was a second per-particle
array misread as this one: a stream's `+0x2c` holds the number drawn at
`0x10011d84`, which its material's phase takes in place of `age^(+32)` where +32
is negative (`0x10012125`,
[above](#a-phase-is-where-its-materials-animation-stands--read-and-measured)),
and the count of what the burst compares was taken for a count of something
else; it is the level, the draw context's `+0x60`.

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

## Who passes the draw's pass argument — *read*

**The slot.** The manager's draw is slot 3, `0x10004050`, and it ends `ret 0x10`: four
stack arguments — the manager itself, the camera object, a **key** and the **pass**. The
key −2 draws every instance; any other value draws the instances whose key matches it
(`0x1000410c`). The pass is what flag 0x800 waits for: at 0 the manager returns at once
unless its own flag 2 is set (`0x10004061`), and the instance's draw skips a 0x800 effect
(`0x10007d44`). The interface is named by the panic that greets its absence — *"Unable to
obtain IEffectManager interface"*.

**Two callers that certainly hold a manager, and both pass 1.** Those two are the only
sites in any module that push the key −2 before an indirect call, and each takes its
receiver from the field its constructor filled with `QueryInterface(0x13)` on a
`CreateFxManager` — `CLandscape+0x7be8` (`Terrain.dll:0x100172fa`) and
`CAtmosphere+0x17c` (`0x1006f09c`):

| caller | key | pass |
|---|---|---|
| `CLandscape`'s draw (`Terrain.dll:0x1001b7b0`, the call at `0x1001c93e`) | −2 | **1** (`0x1001c921`) |
| `CAtmosphere`'s draw (`Terrain.dll:0x10070b90`, the call at `0x10070cec`) | −2 | **1** (`0x10070cd5`) |

Each is the last thing its draw does, after the terrain and the objects it holds, and each
first tells the shade which layer the sprites go to (`CShade` slot 8 with 0, `0x1001c91e`,
`0x10070cd2`). **Those two never pass a 0. The third caller does**: a call of the same
shape, `AniMesh.dll:0x100151ea` in an object's draw, passes 1 while the object's sphere
clears the camera's six planes (`0x10014c70`) and the draw's flag 1 is clear, else 0
(`0x100151c6`), with the key −2, or −1 by the draw's flag 8 (`0x10014d0f`) — and its
receiver is the object's own manager
([below](#which-draw-reaches-a-units-own-manager--read-and-measured)).

So **a 0x800 effect in one of the world's two managers always draws, and one on an object
draws only while the object is seen**: out of view the object draws none of its sprites.
~~Its lights, looped sounds, breath and beacons go with them~~ — **the lights and the sounds
do not**: neither has a draw at all
([below](#which-draw-reaches-a-units-own-manager--read-and-measured)).

**`Terrain.dll:0x1001f178` is not one of them**, and there is no stack mismatch. That call
belongs to a method of the interface `CLandscape` installs at its **`+4`** (the table at
`0x1009a468`, whose release adjusts `ecx − 4` at `0x1001a0d0` and whose `QueryInterface`
reads the outer object at `+0x270`). Its `this` is the object plus four, so its
`[this+0x7be8]` is `CLandscape+0x7bec` — what the constructor fills with
`QueryInterface(0x302)` on `CreateSystemArealMap`'s object (*"Unable to obtain
ISystemArealMap interface"*), not the effect manager four bytes earlier at `+0x7be8`. The
same interface's methods read that manager as `[this+0x7be4]`, and only ever to release it
or to post it a message: 1 and 28 at `0x1001f072`/`0x1001f0d2`, 4 at `0x1001fd48`. The
areal map's slot 3 takes the three arguments the call pushes — the object, and 2 to add it
or 3 to remove it.

### Which draw reaches a unit's own manager — *read*, and *measured*

**The mesh's own draw does.** An agent makes its manager (`AniMesh.dll:0x100033ba`), keeps
it at `+0x174` and files it under `0x13` in its interface table at `+0x1e4`
(`0x10003601`–`0x10003607`; the table `0x100012d0` indexes by `(id >> 8) × 48 + (id & 0xff)`):
the one a controller reaches at its `+0x3c` and drives with slots `0x10` to `0x44`. The
agent's animated mesh (`0x100068a0`, `0x2f0` bytes, made at `0x10003228`) asks its
aggregate for eight interfaces as it is initialised (message 4, `0x10006fc0`), and the last
two are `0x204` into its `+0x34` and **`0x13` into its `+0x38`** (`0x10007053`–`0x1000706d`).
Its draw is slot 11 of the interface it answers `0x18` with, which sits at its **`+4`**
(vtable `0x1002053c`; `0x10014b30`, `ret 0x10`: the mesh, the camera, the draw's flags and
one word more), so the draw's `[this+0x34]` is the mesh's `+0x38`: **the receiver of the
call at `0x100151ea` is the agent's own effect manager.** The earlier reading here took the
offset in the object's coordinates, met `0x204` there and called the receiver inferred. It
is the mistake [09-method.md](09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them)
names: a field read through the wrong interface.

**The control is the enumeration.** A manager's draw takes its `this` on the stack with
three words more, so a call of it is four pushes, the receiver last, before
`call [vtable + 0xc]`. Of the **1221** indirect calls at `+0xc` in the install's modules,
**57** have that shape where the compiler loads the receiver once
(`analysis/stdcalls.py 0xc 4`); read one by one, 56 hand property ids, buffers or flag
words to other interfaces, and one hands a camera, a key and a pass to a manager,
`AniMesh.dll:0x100151ea`. `Terrain.dll`, built unoptimised, loads a receiver twice and
answers for none of the 57: its 185 calls at `+0xc` hold the two the table above has, the
only two anywhere that push the key −2. All ten sites in `AniMesh.dll` that touch the
agent's own `+0x174` release it or post it a message, and that stands: the draw goes
through the mesh's copy.

**What the call is given** (`0x10015188`–`0x100151ea`):

| | |
|---|---|
| whether it is made | the camera draws the object's class — its interface `0x12` hands out a word of class bits, tested against the table at `0x10020ad0`, bit *class* for each (`0x10014cc6`); a camera that does not answer `0x12` draws every class — and the mesh holds a manager, and the draw's flag `0x10` is clear |
| the layer | `CShade` slot 8 (`Terrain.dll:0x10042930`) with 1 where the mesh is drawn at its own-view level, the camera being one of the mesh's own (`0x10005f60`; [07-objects.md](07-objects.md#the-fifth-slot-is-what-the-units-own-view-draws)), else 0 |
| the key | −2, every instance; −1 under the draw's flag 8 |
| the pass | 1 where the mesh's sphere is inside all six of the camera's planes (`0x10014c3d`–`0x10014c70`) and the draw's flag 1 is clear; else **0** |

**There is a second such call**, which the enumeration above read past: the per-part draw
behind the mesh's interface `0x20` slot 6 (`AniMesh.dll:0x100101d0`) ends in a manager draw
with the part's own node for its key and the pass 1 unless the flag 1 is set, its planes asked
of nobody (`0x1001042d`–`0x1001044b`), which is what the keys are for: an instance's key is the
node it hangs on, and −1 once it has let go of it (`Effect.dll:0x1000633c`).

The mesh draws once a frame (its byte `+0x1fe`, `0x10014b3e`): its own nodes, then its
manager, then the meshes hung on it with the same camera and flags (`0x1001523e`,
`0x10015270`).

**Who calls the mesh's draw, and with which flags.** `CLandscape`'s draw is the same slot of
the same interface (`Terrain.dll:0x1001b7b0`), and `CCamera::Render` calls it three times a
frame: with flags `0x800`, then 0 — `0x120` through the reflection's camera — then `0x1000`
(`0x10084655`, `0x1008477e`, `0x100847e8`). Under `0x800` or `0x1000` it only hands the call
on to a list of objects of its own (`0x1001b7c7`). Otherwise it keeps a map of what to draw
(`0x100a5980`). Every object of class 9 in the world — `BULL`, a round — goes into it unseen
(`0x1001be21`–`0x1001bed2`); every object of every cell the draw walks goes in as seen as
its cell is, and one in several cells is seen if any of them is (`0x1001c56f`–`0x1001c79f`).
When the cells are done **every object of the map is drawn: a seen one with the flags the
landscape was given, an unseen one with those flags and 1** (`0x1001c89d`–`0x1001c900`).

**Which cells.** The camera's interface `0x12` hands the draw five points, the eye first
(`0x1001b9ac`). The grid cells of those five points' bounding rectangle, held to the grid, are
what the draw walks and no others (`0x1001b9f1`–`0x1001bc1f`): a cell is one of `Land.msh`'s
([03-terrain.md](03-terrain.md#the-file-states-the-grid-and-the-cell-size-falls-out-of-it--read-and-measured)),
and its box is its own slot's in x and y, from −100 to 500 in z (`0x1001bf1e`–`0x1001c019`). A
cell is **seen** unless all eight of its box's corners lie outside one of the camera's six
planes (`0x1001c10d`–`0x1001c1b8`), and the eye's own cell is seen without asking
(`0x1001c0b4`, the first point's, ~~which is taken for the eye: *inferred*, from its going
first and being asked alone~~ — which **is** the eye, *read* 2026-12-18, below). So an object out of that rectangle is not in the map and is not drawn at all,
every effect it holds with it, and an object within it but in a cell wholly past one plane
goes in unseen.

**The mesh's sphere** is what its interface `0x18` slot 9 answers for 2 (`0x10014580`): its own,
its parts' spheres joined (`0x10009510`), through its world matrix `+0x160`. Its radius is
raised by the mesh's `+0x150`, the farthest a placed node has stood from the mesh's origin
since the last draw (`0x1000546d`–`0x1000549d`), which the draw takes and clears
(`0x10014b8e`–`0x10014ba9`).

**A building.** `CBuilding::Render` (`Terrain.dll:0x10058b90`, which its assertion names at
`0x10058ee9`) asks the same sphere of its agent (`0x10058c5e`). With its byte `+0xb1` set, or the
draw's flag 1 or 8, it hands the agent's mesh the flags as they are. **Outside any of the six
planes it adds 3** (`0x10058d4e`): the pass 0 and the key −2, the whole manager. Otherwise it
draws its exterior or its rooms, part by part, and **adds `0x48` to the agent's own draw**
(`0x10059d16`): the flag 8 is the key −1, so the manager draws only what has let go of its node,
and the flag `0x40` keeps the hung meshes back. What hangs on a node of a building is drawn by
the per-part draw above, as that part is drawn.

**A gun hung on a turret does not count the camera as its own.** A mesh asks its own list of
views (`AniMesh.dll:0x10014bdb`, `0x10005f60`), its slot 33 adds to that list with no walk of
what hangs on it (`0x10005ec0`), and a mesh drawing what hangs on it passes the flags and the
camera as they are (`0x1001523e`, `0x10015270`). The one call that registers a view is the
camera component's on its own control system's mesh (`Control.dll:0x1002399a`), and *measured*, of
the 530 control files in the install's archives **0 of `guns.rlb`'s 124 carries a camera** and
none of `weapon.rlb`'s 66, where all 58 of `turrets.rlb`'s do, with 2 of `animals.rlb`'s and 1 of
`bases.rlb`'s. So a gun's mesh draws at its distance's level and its manager's sprites go to the
world's layer 6, depth test and all.

**So, for what is seen:**

- **A unit's sprites are in the world's one list.** Slot 8 with 0 sets the group 1 and
  layer 6 the render setup began with (`0x1004293f`–`0x10042958`), so a gun's flash, an
  engine's glow and a damaged node's smoke are filed with the landscape's own sprites and
  sorted with them far to near
  ([Effect sprites are drawn far to near](#effect-sprites-are-drawn-far-to-near--read-and-seen)),
  whichever manager they hang in. They are filed as the objects draw, ahead of the
  landscape's own, which only a tie can show.
- **The camera's own unit's are apart.** Slot 8 with 1 sets the layer to **7** and the
  byte `+0x172c`, which the sprite's item reads to turn its **depth test off**
  (`0x100282b0`–`0x100282e6`). Layer 7 is sorted as 6 is and runs after it, and its pass has
  a near plane of 0.2 where the world's has 0.5 ([10-sky.md](10-sky.md#the-dome)). So what
  hangs in the manager of the unit the camera rides is drawn over every sprite and every
  surface of the world, however near the eye, and under the cockpit, whose layers 9 and
  10 come after.
- **`0x800` is "only while my owner is seen", and it is the sprites alone.** The pass is 0
  for an object outside the camera's planes and for one the landscape draws unseen. The
  manager's draw then returns at once unless it holds a live instance without the flag — its
  flag 2, which each instance's tick sets where the header's `0x800` is clear
  (`Effect.dll:0x1000635e`–`0x10006376`) — and an instance with the flag is passed over
  (`0x10007d44`). ~~An emitter updates inside its instance's draw, a sound and a light as a
  sprite does, so an unseen object's `0x800` effect does none of the three. A loop already
  playing is not stopped by that: it stops being moved.~~ — **read, and taken back**: the
  instance's update (`0x10008120`) has one caller, the instance's tick (`0x1000629e`), and that
  has one, the manager's tick on message 28 (`0x10003e90`). Neither asks the pass, and the only
  two readers of the flag are the two above. A light's draw slot and a sound's is the bare `ret`
  at `0x100026f0` (slot 3 of `0x1001e78c` and `0x1001f048`), so what a light and a sound do they
  do in the tick: **an unseen owner's lights stay lit and its loops go on being moved**, every
  100 ms where they are not being drawn ([above](#who-hands-a-manager-its-time--read-and-seen)).
  The control is the sprite's slot 3, which is its draw (`0x100106c0`).
- **A culled unit's other effects still draw**, as long as the landscape draws the unit at
  all: one in a cell it walks, or a round anywhere. The mesh is not drawn — flag 1 is also
  what keeps its nodes back (`0x10014cea`) — and its manager is, with the pass 0: a
  chimney's smoke goes on rising in view over a building whose cell is not.

*Measured*: `0x800` is on **198** of the 923 effects, which hold **147 of the 618** light
emitters and **29 of the 517** sound emitters — all 29 loops, of the 106: the animals' calls
and breath, three chassis' engine loops and `hero_breath` — with 246 type-3 sprites, 157
type-9 domes, 88 type-4 glows, 33 streams and 11 bursts. **It is those 535 that an unseen owner
withholds**, and of the 198 effects, the ones that hold nothing but a light or a sound withhold
nothing at all.

Not read: what clears the instances' drawn bytes between the reflection's draw and the scene's
(manager slot 20, `Effect.dll:0x10004d50`); how an object comes to be in several cells' lists
at the walk, which [26-damage.md](26-damage.md) reads for a sphere; and ~~**what the five points
are**, which is what openparkan waits on to walk the cells as the game does. The landscape asks
for them through slot 19 of the camera's interface (`call [eax + 0x4c]`, `Terrain.dll:0x1001b9ac`),
and slot 19 of `CBufferingCamera`'s table (`0x1009c3b0`) is `0x10082180`, which names itself
`CBufferingCamera::GetFrustum()` in its assertion (*derived*: the table is taken for the one the
landscape's camera answers with, by the slot and the name); its 1721 bytes, and so the distance
its far corners stand at, are not read (2026-12-18)~~ — both **read** 2026-12-18, below.

**The five points are the eye and the far rectangle's corners, 700 off** (*read*).
`GetFrustum` fills a frustum of its own (`Terrain.dll:0x100821b4`–`0x10082819`): the camera's
matrix (`0x1008243c`–`0x10082462`), its viewport and the viewport's height over its width
(`0x1008247a`–`0x100825c5`), its field of view `+0x234`, and its near and far planes — not the
camera's own but those of the prim buffer's layer (0, 0), which the landscape asks for with the
pair (0, 0) it passes (`0x1001b974`–`0x1001b997`): the buffer's slot 3 answers group 0's layer 0
(`0x10032aa0`), whose slot 5 hands out its descriptor (`0x10031bd0`), and `+4` and `+8` of that
are taken for near and far (`0x1008263f`–`0x100826d1`). Group 0's passes are all **near 0.5, far
700** ([10-sky.md](10-sky.md#the-dome)). The frustum's points (`0x1008c3a9`–`0x1008c484`) are
then the camera matrix's fourth column, the eye; four at the far plane's depth along the
camera's forward axis, each to a side by the far times the tangent of half the field, and up or
down by that times the height over the width; and the point on the axis at the near — all but
the eye carried into the world by the matrix (`g_FastProc`'s `+0x78`). The landscape takes the
first five (its loop to 5, `0x1001b9f1`). The planes are made from them in the same routine:
four through the eye and two neighbouring corners and the far through three corners, by the
index triples `GetFrustum` lays out (`0x1008233e`–`0x100823a0`, the loop at `0x1008c4c4`), and
the sixth the far's turned round, through the near point (`0x1008c6d0`–`0x1008c755`).

So through the hero's field of 1.3 on a 4:3 view the walked rectangle reaches 700 ahead and the
far rectangle is 1064 across, whatever the camera's own far; a unit's own camera's 1000
(10-sky's table) does not enter it. An object is filed in the cells the square about its sphere
covers, held to the grid (`0x1001f40b`–`0x1001f537`, the sphere from its interface `0x18` slot 9
with 2; one with no geometry by its own place), and it is filed again as it moves.

**openparkan walks the cells as read** (`parkan_world::fx::Sight`): the five points from the
camera it draws with, the far corners put 700 along its forward axis; the rectangle about them,
each of its cells seen unless its box, −100 to 500 high, lies wholly past one of the six planes,
the eye's own seen; and an owner drawn from the cells the square about its agent's sphere covers,
seen from a seen one. Under a briefing the camera's planes are its viewport's, 75 pixels in from the
picture's top and bottom ([21-briefing.md](21-briefing.md)), not the picture's. An owner in none is not drawn, its sprites with or without `0x800`; a round
is drawn wherever it is, seen only from a seen cell. *Measured* on Mission 02, by the install test
`a_building_in_no_cell_the_landscape_walks_draws_none_of_its_sprites`: a building's chimney
smoke, `smoke_fr_02`, which carries no `0x800`, had all 72 of its sprites drawn with the camera's
back to it from a cell and a half off, and now has none.

### Header flag `0x10000` has no reader — *read*, a controlled negative

Three sweeps over `Effect.dll` look for bit 16 of the header's flags word: every
`shr`/`sar` by 16, every `test`/`and`/`cmp` whose immediate carries `0x10000`, and every
byte access at the `+2` of the two places the word is kept (`+0x10` of the template,
`+0x64` of the emitter's draw block). The four shifts by 16 and every immediate with the
bit are in the module's statically linked CRT — string scans and 16-bit splits at
`0x1001b45b`, `0x1001bfde`, `0x1001bfe8`, `0x1001c634` — and no byte access lands on the
word at all. **The control is in the same sweeps**: they do find the readers of the
neighbouring bits, `0x800` at `0x10007d44` and `0x10006364`, `0x1000` at `0x10006349`,
`0x2000` at `0x100016c2`, `0x10002fe3`, `0x1001088c` and `0x10012326`, and `0x8000` at
`0x100061df`. So the one effect that carries `0x10000`, `aim_tail_S`, carries a bit the
engine never looks at.

## Bit 8 and the tested point — *read*, and *measured*

When the factory builds an instance it marks it for a **visibility test** if
any emitter has bit 8 or the header has flag 0x400 (`0x10007984`). At
intervals (`0x10007fa1`) the instance's draw carries header +0x24 into the
world through its frame and casts a ray to it from the camera through the
world (`0x10007eb5`, `0x10007f7f`): no hit, and the point is **in view**.

- **Flag 0x400** draws nothing while the point is hidden (`0x10008016`).
- **Bit 8**: while the point is in view the emitter's sprites are drawn with
  effect draw flag 1 (`0x10009930`), which makes the renderer turn
  **`ZENABLE` off** for them (`Terrain.dll:0x100282c6`, set at
  `0x1003e54c`) — a glow seen through what stands in front of its sprites
  once its centre is visible. Hidden, the sprites are depth-tested like any
  other. Every sprite that goes through that draw carries flag 2 as well,
  **`ZWRITEENABLE` off**.

*Measured*: bit 8 is on 1811 emitters, all of them drawn — 1088 of type 3, 660
of 7, 39 of 9, 20 of 8, 4 of 4 — and never on a light, a sound, a bolt or type
10. Header +0x24 lies on +x on all 923: (0, 0, 0) on 462, **(1, 0, 0) on 368**
and (0.5, 0, 0) on 93, and 359 of the 467 effects with a flagged emitter lift
it off their origin. An impact is aimed along the struck face's vector
(placement 7, below); if that vector becomes the effect's x axis, (1, 0, 0)
keeps the test point clear of the face the effect sits on — a *guess*.

### How often the point is tested, and what the ray meets — *read*

**How often: every tick.** The instance's draw keeps a deadline at its `+0x30` and
skips the test while the manager's clock `+0x38` has not passed it (`0x10007ea1`).
After each test it sets the next one to

```
now + I + uniform(−I × 0.25 / 2, +I × 0.25 / 2)
```

— the interval `I` from `0x10026a7c`, the quarter from `0x1001e7c8`, and the
uniform from the generator at state `0x10024110` inlined at `0x10007f9b`–`0x10008009`
([above](#the-generator--read-and-measured)). **`0x10026a7c` is never written.** It
is a `.data` float, zero at load, and the only two instructions in the module that
name it are the two reads in this very sum (`0x10007fa4`, `0x1000800b`). So `I` is
0, the jitter is ±0, and the deadline is set to *now*: the next draw with a later
manager clock tests again. The control is the same sweep over the same computation
— it finds the writer of every other global in it, the generator state at
`0x10024110` and its two scratch slots at `0x10024114` and `0x10024118`, all
written three instructions apart. The manager's clock is the millisecond count
message 28 hands it (`0x10003d6e`), so the test runs **once per manager tick**.

**Where the ray starts and ends** (*read* 2026-12-13). It starts **one unit out from
the eye** towards the point, the direction made unit by `g_FastProc`'s `+0x34`
(`0x10007ee1`–`0x10007f4f`), and ends on the point itself, with no margin. *Measured*:
the point is the header's (0, 0, 0) on 21 of the 114 effects with flag `0x400` —
`f_balllight_*`, `f_blbllight_*`, the eight radar lights, `tree_RedLight_50a` and `_50b`
and `bld_repair_out` — and half a unit out along the frame's first axis, clear of what the
lamp stands on, on the other 93. A lamp of the 21 may have its point **on the face it
stands on**, and the triangle test has no margin either
([26-damage.md](26-damage.md#the-triangle-test-exactly--read-and-measured)), so the last
bits of a float say whether the surface hides its own lamp. The Main Teleport's two
`f_balllight_r` are that case: points 14 and 15 of `fr_m_mtp.cpt` are the very vertices at
the arch's two tips, four faces at a distance of 0. *Seen*: the game draws both, from above
and from the ground, in Mission 04's briefing and in C02 M04's, and this engine does too. An
earlier reading here had those last bits put C02 M04's out at 16:16.5–16:22.5; it was the
hour ([below](#a-lamp-burns-by-night--read-measured-and-seen)).

**What the ray meets**: the draw carries header +0x24 into the world through the
instance's frame, builds a query record on its stack, and calls **`IWorld` slot 7**
— `[manager + 0x34]`'s vtable `+0x1c` (`0x10007f7f`) — which is the entry the
**sight ray** uses ([29-weapons.md](29-weapons.md#where-the-round-leaves-and-which-way)),
not the slot-6 mesh test a round's ground query runs. The record is eight dwords,
four written by the helper at `0x10008e90` and four beside it at
`0x10007f5f`–`0x10007f6b`:

| | effect's test | a round's ground query (`Control.dll:0x1001d9d0`) | a sight ray (`Control.dll:0x1002a68e`) |
|---|---|---|---|
| +0 class mask | **`0x41a`** (`0x1001e628`, `0x1001e610`, `0x1001e60c`, `0x1001e604` ORed: classes 1, 3, 4, 10) | `0x41e` (classes 1, 2, 3, 4, 10) | `0xfff`, every class |
| +4..+0x10 | 0 | 0 | 0 |
| +0x14 excluded world flags | **`8`** | `0x208` | 0 |
| +0x18 | 0 | 0 | 0 |
| +0x1c excluded class | **0** | `0x24` | 0 |

Two differences carry the answer.

- **It excludes no face class at all.** A round's excluded class `0x24` is what keeps
  its ground test off the water: against the landscape that pair becomes the surface
  word's `0x02` and `0x01`, and `0x02` is the water sheet on exactly 3630 of the
  275882 shipped faces
  ([26-damage.md](26-damage.md#the-query-record-and-what-a-round-excludes--read-and-measured)).
  The effect's `+0x1c` is **0**, so nothing is excluded, and **a lake's surface stops
  the effect's ray exactly as it stops a sight ray** — a glow under water, or seen
  across a lake at a low angle, counts as hidden. Its one excluded world flag, `8`,
  becomes the landscape flags word's `0x20`, which is on **0 of the 275882**, so that
  exclusion does nothing against the ground either. This is the shape the answer was
  expected to take, and it came out on the sight ray's side of the two.
- **Its class mask is narrower than a round's**: `0x41a` drops class 2, which
  `0x41e` holds, and far narrower than the sight ray's `0xfff`. It still admits the
  landscape (1), buildings (3), units (4) and scenery (10), so everything a glow can
  stand behind is tested. Class 2 is an agent loaded from a `WPNS` record, and no
  object of the shipped game is one, so dropping it changes nothing
  ([32-builder.md](32-builder.md#what-the-buildings-controller-does-with-the-codes--read-and-measured)).

**It leaves out no object, the hero's among them** (*read*, and *seen* 2026-12-24). The record names
none, and the hero is a unit, class 4, so a point inside the hero's own body is hidden by it.
`hero_breath` is the case that shows: its type-7 smoke has bit 8 and its point is its own origin, at the
hero's mouth. In "Let's Play - Parkan: Iron Strategy, Part 10 "The Last Gate" (Final)" (hR6FlNr1H38) the hero
faces the briefing's camera from 0:29.6 to 0:47.6 with no smoke in 36 frames. openparkan had passed the hero
over in this query, as a round of the hero's own does. The point was then in view, the smoke went without its
depth test, and a puff stood before the hero's chest at briefing time 14, 16 and 19 s. With the hero met it
is depth-tested, and the body hides it. The hero's gun flashes from the cockpit do not change by a pixel, on
foot in C01 M03 and C02 M04. The sun's ray has the same record
([10-sky.md](10-sky.md#the-lens-flare)), so the machine the player sits in can take the flare away too: its
own frame stands in 4 to 7 in a hundred of the rays from the hero's eye into the sky, over six missions
(*measured* on openparkan).

### A beacon light's glow — *read*, and *measured*

The lamps buildings and robots carry are the other side of the test. *Measured*:
header flag 0x400 is on 114 effects, and **112 of them have no bit-8 emitter**;
110 of those carry `0xd00` or `0xd20` (0x800, 0x400, 0x100, and ping-pong on the
blinkers), the `f_*light*`, `rb_*`, `rl_*` and `rm_*` beacons. `f_signlight_g`,
two of which each of Mission 01's bridges starts, is the lamp's ring (`LAMP`,
`S15`, 1 wide), a ball (0.65), a spark (0.4), a **glow 9 across** (`GLOW_G`,
additive) and a light. Only `B_Sphere_Sign` and `f_build_sign` pair 0x400 with
bit 8.

So a beacon's sprites never take effect draw flag 1: while its point is hidden it
draws nothing, and while it is in view its sprites go through the renderer
depth-tested like any other. The two gates in front of it decide **whether** it
draws, never with what depth state (*read*): the instance's draw skips a 0x800
effect when its pass argument is 0 (`0x10007d3a`), and the manager's draw returns
at once for a pass argument of 0 unless its flag 2 is set (`0x10004061`) — and
every call the game makes passes 1
([above](#who-passes-the-draws-pass-argument--read)). The manager starts with
flags 8 (`0x10003b9a`); message 23 sets its bit 0 and message 24 clears it
(`0x10003f2e`, `0x10003f46`), which holds a 0x100 effect's *t* at 0.

*Seen*: drawn depth-tested in the scene pass, as the engine drew it, the 9 m glow
on the bridge's pylon top is cut by the pylon's own faces and shows only through
the gaps between them; a player's report on Mission 01 calls that wrong, and the
read says the game cuts it the same way.

#### A lamp burns by night — *read*, *measured*, and *seen*

**Messages 23 and 24 are the sun's** (2026-12-13). Its draw takes the length of its main
light's colour, slot 19 over 255 times the third float, before the flare's lift
(`CSun +0x84`, `Terrain.dll:0x1007e6e8`–`0x1007e737`), and calls it day while that is
**over 1.1** (`0x1009bb48`). When the answer differs from the one it last gave (`+0x9e0`),
and once at its first draw (`+0x9e4`, set by its constructor, `0x1007c92a`), it sends message
6 with 23 for day or 24 for night (`0x1007e78c`–`0x1007e7a0`) to every object on the queue's
lists 4 and 3, the units and the buildings (`0x1007d7e0`). Each hands it to its effect
manager (`AniMesh.dll:0x10001619`), where 23 sets bit 0 and 24 clears it
(`Effect.dll:0x10003f2e`, `0x10003f46`), and there an effect with header flag 0x100 has its
*t* at 0 while the bit is set, before its mode is looked at (`0x10005c7d`–`0x10005ca3`).

*Measured*: flag 0x100 is on **110 effects and 0x80 on none**: `f_*`, `rb_*`, `rl_*` and
`rm_*` lights, the turret's radar lights and six more. At *t* = 0 the only emitters inside
their windows are the lamp's own rim, `LAMP`, on those that have one, the first of
`bld_repair_out`'s sprites and the light of `f_smalllight_y_1_8`; the balls, the glows and the
other lights open at 0.1 to 0.75. So a lamp is put out by day, and lights nothing.

| sky | by night until | by day until |
|---|---|---|
| the training missions', from 01:30 | 02:45, 47.6 s in | 11:54, 390.5 s in |
| C02 M04's, from 01:20 | 01:42, 14.3 s in | 10:30, 343.9 s in |

*Seen*, four times:

- Mission 04's briefing (xoPlGMdKVSY): the teleport's two red balls and its yellow one burn at
  45.7 s, and at 45.8 s all three are out in one frame, the yellow one's rim left.
- The same recording, past dusk: the balls are lit again as the teleport comes into view at
  397.5 s.
- C02 M04's briefing (Part 4, Qqs8_i9IeUU): the orange balls on the same teleport's arch burn
  from 937.5 s, another building's lamp still at 942.7 s, and from 943.0 s on, the arch in
  full view, there are none.
- Mission 04's Large Factory has a red lamp on each chimney at 31 s, and none at 312–321 s.

The recordings turn earlier than the table by 3.1 s and by 0.3 to 0.6 s. Most of the first is
the sky's clock and not the 1.1: at five instants of Mission 04's briefing, 9 to 12 s and
32.5 s, the colour of the sky itself puts that clock 2.2 to 2.6 s ahead of the camera's
(*measured*; two more, at 7 and 8 s as the picture fades in, give 0.6 and 1.6, and three could
not be read). That the clock starts as the mission loads, and the camera after, would do it
(*derived*). The 0.5 to 0.9 s left is within what a level of the recording's colour is worth
there, about 0.7 s. C02 M04's sky moves 0.2 of a level a second, too little to date it by.

**Only what stands at the turn is told.** A manager starts with the bit clear
(`0x10003b9a`), so a building raised or a unit built by day has its lamps lit until the sun
next turns. That is the read; no recording was found to show it.

## What an explosion plays — *read*, and *measured*

A node's damage stage plays its `.exp` (`Control.dll:0x10011220`):

1. **The surface.** It takes the exploding object's contact record. With a
   world face it asks the face's owner for its material manager and reads the
   face material's class byte (`Control.dll:0x100114fd`), the same query as the
   ground contact ([24-motion.md](24-motion.md#ground-and-collision--read-and-measured)).
   A record with no face gives **10** (`0x1001150b`); no record, or an owner
   with no manager, leaves it unset. A round a bubble stops writes such a
   record, the object, node −2 and the sector (`0x1000d23f`–`0x1000d283`), so
   it plays slot 11, whose effect throws `NE_Plzm02_W`'s white stars on all 50
   `.exp` that name one ([10-sky.md](10-sky.md#the-stars-are-a-round-a-bubble-stopped--read-measured-and-seen)).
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

openparkan played slot 0 for a round a blast took, along its flight; it plays slot 11 now, on
end, and keeps a range's end at slot 0
(`a_round_a_blast_takes_in_the_air_plays_its_explosions_shield_slot_on_end`: the hero's missile
taken by another's 7 m plays `exp_Hsh_mis`, where it played `exp_Hst_mis`; its plasma out of range
`pls_h_end`, along its flight).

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
[07-objects.md](07-objects.md#how-a-lightmapped-batch-is-drawn--read-and-measured)).
So the base has a zero low word by construction, the OR only writes the byte into
it, and **the batch's material byte alone indexes the model's own wear** — which is
what the drawing does and what this project's reader already did.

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

## Mission 01's effects — *measured*

- **The hero's turret** (`o_tur_ht_02`) binds nine effects at load on
  control-point triples: `hero_cannon` (11, 12, 13), `hero_prifle` (15, 16, 17),
  `hero_redlaser` (4, 5, 6), `hero_helm_light`, `hero_breath` and four `_sfx`
  sounds; action 14 times the three guns' effects from their barrel nodes 13,
  9 and 22 and the sounds from the arm nodes 11, 7, 19 and 15. All seven are
  time mode 4, so they play as those nodes' channels run: the guns' effects
  through each barrel stroke, the `_sfx` as the arms unfold
  ([above](#time-mode-4-is-a-nodes-animation-value--read-and-measured)).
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

## Not resolved

- ~~**The sound server's slots**, what message `0x38e`'s +80 float is, and how
  near, far and volume become gain.~~ Answered: a sound world of `Ngi32.dll`'s
  3D sound; ~~+80 is the `DS3DBUFFER` mode,~~ the "volume" is a playback rate, and
  Direct3D Sound's distance law applies
  ([How a sound is heard](#how-a-sound-is-heard--read-and-measured)). Taken back in
  part: +80 is kept past the `DS3DBUFFER`, where nothing reads it, and a sound past
  its far distance is silent, a loop too.
- ~~**What silences the hero's breath** in its own view. Not a head-relative mode: no
  buffer's mode is ever set. Not the pass its flag `0x800` waits for, which a sound never asks:
  a sound's work is done in the tick, seen or not
  ([Which draw reaches a unit's own manager](#which-draw-reaches-a-units-own-manager--read-and-measured)).~~
  Answered: nothing need. Its sound block stands at (0, −3, 0) on its frame, whose second axis is
  the turret's up, so it loops 3 m under the mouth and 3.2 m from the eye, past its near distance
  of 1: a third of whole. And the recording was never shown to lack it: its effects reach it at
  the hero's cannon's gain, 0.120, and the breath mixed in whole at that gain is found at 0 of 22
  starts by seven detectors that find it at the voices' 0.257
  ([How a sound is heard](#how-a-sound-is-heard--read-and-measured)).
- ~~**How Direct3D Sound pans** a sound about the listener.~~ Answered as far as the
  game's files go: every buffer asks for `DS3DALG_NO_VIRTUALIZATION`, which Microsoft
  documents as plain left and right stereo panning, hard over at 90° and blind to
  height; the cone is never set, the speaker configuration is never set, and the
  listener is the camera the frame is drawn through, its front and top the camera's
  forward and up ([How a sound is heard](#how-a-sound-is-heard--read-and-measured)).
  What is left is the mixer's own curve between the middle and either side, which is
  in no file of the game's.
- ~~**What the eye the sprite draw is handed has been transformed by.** The emitter
  loop's context carries the instance's matrix at `+8` and a point at `+0x48`
  (`0x10008050`, `0x100080aa`), and the draw takes that point for the eye
  (`0x100093fc`). A sprite's position channel is in the frame's own space, so the
  eye must be too, and `[0x1001e0bc]` slot `0x68` — called with the matrix in `ecx`
  and the point in `edx` just before (`0x100080da`) — is where it would be put
  there; that slot is in the maths interface, outside this module, and is not read.~~
  Answered: slot `0x68` is `Ngi32.dll:0x100248f0`, which takes the matrix's
  translation off the point and projects it on each axis over that axis's squared
  length — the inverse of a frame whose axes are square to one another, scale and
  all ([A sprite is drawn through its frame](#a-sprite-is-drawn-through-its-frame--read)).
- ~~**Which of the four sprite modes anything but 0, 1 and 3 uses.** Mode 2, which
  orients a sprite by its direction channel (`0x1000d110` at `0x1000986c`), is
  reached by nothing found: a bolt's sprites take mode 1 (`0x10002932`), a type-7
  burst takes 3 when its block's `+4` is 1 and 0 otherwise (`0x100019d0`), and a
  type-3, 4 or 9 sprite's own `+0xc` is never written, so it keeps whatever the
  particle was constructed with.~~ Answered: it **is** written — the sprite's load
  copies the block's `+4` there (`0x100103d2`) — and of the 2013 sprite blocks 983
  are mode 0, 251 mode 1 and 779 mode 2
  ([A sprite's mode](#a-sprites-mode--read-measured-and-seen)).
- ~~**Which of the frame's axes a type-9 dome's pole ends on**, how its texture runs
  over it, and whether it is a half or a whole.~~ Answered: a unit half sphere whose
  pole is the sprite's own z — the block's direction channel in mode 2, the line to
  the eye in mode 0 — drawn from both sides, its texture laid on down the pole or
  whole on every facet by the block's +204; 122 of the 266 blocks pair up, opposite
  directions, into balls, the generator's among them
  ([Type 9 is a half sphere](#type-9-is-a-half-sphere--read-measured-and-seen)).
  ~~Still open: what gives an instance the level that picks a dome's detail and drops
  it at 4 and over.~~ Answered: the draw asks the shade each time, with the camera,
  the sphere about the instance's drawing emitters and its owner's world class.
  The level is cut from the sphere's size on the screen in pixels — under 4 not
  drawn, then 3, 2, 1 under 8, 30, 70 for a unit's, a round's, scenery's and the
  landscape's effects; under 10 not drawn, then under 40, 80, 120 for a
  building's. Besides the 266 domes it **thins bursts and streams**: 215 of the
  1558 blocks lose a third of their particles at level 1, two thirds at 2 and all
  at 3, 531 lose two in seven at 3, and 812 none
  ([An instance's level](#an-instances-level--read-and-measured)).

- **The rest of each emitter's floats.** The window, the phase, the sprite's
  moving and growing triples, the light, the bolt's segments, the stream's
  interval and lifetime, and the fade values are read, and the fade value is the
  material's ambient alpha ([above](#bolts-streams-and-fades--read-and-measured)).
  ~~Still unnamed: what the (low, high) triples a particle's per-axis
  exponents shape are — position and size is a *guess* (types 7 and 10: +80
  and +128; type 8: +124 and +172, `0x10012030`) — and a bolt's widths +24/+28
  (a width at each end is a *guess*).~~ Answered: they shape **position and size**,
  each channel a (low, high, jitter, exponent) run the particle class lerps per axis,
  and a bolt's +24 and +28 are its width at the two ends of its *window*
  ([above](#a-channel-is-a-low-high-jitter-exponent-run--read-and-measured)).
  ~~When each of a burst's particles spawns, and when a stream emits its first.~~
  Answered: a burst is +36 groups of +40 particles, group *i* leaving
  (1 − +28) × *i* ÷ +36 of the way through the window and its particles sharing
  its age — 539 of the 1321 blocks leave in more than one — with +140 a fall under
  the world's gravity, and type 10's debris not dropped at an age of 1
  ([A burst is groups](#a-burst-is-groups-that-leave-one-after-another--read-and-measured));
  a stream's stamp starts unset, its first update inside the window only sets it,
  and its first particle leaves more than an interval after that
  ([Bolts, streams and fades](#bolts-streams-and-fades--read-and-measured)).
  With the fall a burst's block is read whole: +140 is its last float before the
  material's name at +144.
- ~~**How an effect sprite's pre-lit vertices are coloured** (draw flags 4, FVF
  `0x1e2`): the unlit branch of `CStridedPrimitive::RenderVB` picks its vertex
  path at `0x10030104`, and none of them was followed.~~ Answered: one colour on
  every vertex of the quad — the material's ambient, with the ambient alpha, where
  the fade lands, as its alpha, and the fog factor in the specular's
  ([above](#how-an-effect-sprite-is-coloured--read-and-measured)). *Seen*: the laser
  is red, as its materials' ambient colours are.
- ~~**How the shade lights with a type-1 light** — the falloff over range and
  attenuation (`EmulatePointLights`, `Terrain.dll:0x1002a130`, and the Direct3D
  path), and what the manager flags `0x80000000` and `0x20000000` mean beyond
  the two tests found.~~ Answered: every lit item's vertices, an object's and the
  landscape's, take the lights the shade gathered for it through the shade's own lighter,
  `CShade::ShadeIndexedStrided` (`0x1004df70`), at light colour × cos θ × (a₀ + a₁ x + a₂ x²)
  on the share x of the range left; the landscape takes an emulated disc besides, from the
  point lights without `0x20000000`; and `0x80000000` keeps a light to its owner
  ([above](#what-a-light-does-to-a-surface--read-and-measured)).
  ~~Still open: **what a light's attenuation triple is for**, since no path found
  reads it, and whether anything reaches `Ngi32.dll`'s `SetLight` (`0x10008b50`).~~
  Answered, and an earlier answer here taken back: the triple is the vertex lighter's
  falloff, not dead data; and a builder does hand Direct3D the item's first eight lights
  (`0x10030620`, `SetLight` at `0x10030be6`), under the setting `UseDXLighting`, which is 0
  as compiled and which nothing sets, so it does not run.
- ~~**Whether an object takes an effect's light**: no shipped batch carries the `0x800`
  the emulation waits for on a mesh, and no writer of it was found.~~ Answered both ways.
  **No object takes the emulated disc**: the word is the file's, served out of a read-only
  view with `0x20` alone or-ed in, and 0 of the 15153 batches carry `0x800`. **Every object
  takes the lights on its vertices**, the lamps' and `mineglow`'s among them, which is what
  stands C03 M02's mine violet
  ([above](#what-a-light-does-to-a-surface--read-and-measured)).
- ~~**What the lighter's other routines do.** The directional light's (`g_FastProc`'s `+0xc8`)
  is read only as far as its call, and the point light's specular only in outline.~~
  Answered: the directional routine takes the cosine against the direction as the shade
  hands it over, unnormalised, and its highlight as the mirrored travel against the way to
  the eye squared `power − 1` times (`Ngi32.dll:0x10016070`–`0x10016220`); the point light's
  highlight is the same mirror on the way to the light, times its falloff
  (`0x100166b5`–`0x10016750`); the two colours go out as bytes, × 255 and rounded to the
  nearest (`+0x54`, `0x1001d940`); and the sun's second light is the one light flagged
  against a highlight
  ([above](#what-a-light-does-to-a-surface--read-and-measured),
  [10-sky.md](10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)).
  Still open: how a landscape cell is bounded for its gather, and the order the light
  managers register in — which decides the eight the Direct3D builder would take.
- ~~**Which manager the gather passes over under bit 1 of the draw's mode.** One whose
  registered object answers class 7 (`0x10047633`–`0x10047653`), for an agent attached to a
  parent's node whose record carries bit 0 at `+0xc`, or a draw whose argument carries
  `0x400`. What answers class 7 — no agent's kind is~~ — **read**: the sky's. The atmosphere
  answers 7 at slot 11 (`Terrain.dll:0x1006faa0`), owns a light manager (`0x1006f062`), and
  the sun's two lights are made on it (`0x1007cf12`)
  ([35-hud.md](35-hud.md#the-sky-is-the-one-object-of-kind-7--read)). So an agent attached
  under such a node, and a draw carrying `0x400`, take no sunlight. ~~Still open: which nodes
  carry the bit.~~ Answered: the record is the node's stream-1 record in its mesh, which slot 29
  of the parent's `IAnimation` hands back (`AniMesh.dll:0x10005b40`), and bit 0 is the interior:
  **273 of the install's 1845 nodes**, every `i*` node of 21 `fortif.rlb` buildings and nothing
  else. What hangs on one is whatever stands on its floor — the ground contact makes a machine
  the child of the node its face is on — so a unit or the hero inside a building takes no
  sunlight; and the draws that pass `0x400` are the placement ghost, a panel's view and the
  model views, 3 of the install's 345 calls through `+0x2c`
  ([above](#what-a-light-does-to-a-surface--read-and-measured)).
  ~~Still open: what the landscape answers the attach with, and any attach that names a node
  other than the ground's.~~ Answered: the landscape names **no node**. Its walk-face answer
  carries −1 at `+4` (`Terrain.dll:0x1002253c`), and the agent's handler returns on a joint of
  −1 before it asks for `IAnimation` (`AniMesh.dll:0x10007324`), so open ground is sunlit. And
  nothing else names one. The 16 calls that make an object pass −1. Of the 23 detach-then-attach
  sites, the attaches are the ground contact's placement, two re-hangs at −1 and the
  creators'. A loaded game re-hangs each object at its saved joint. The engine did as read
  ([above](#what-a-light-does-to-a-surface--read-and-measured)).
- ~~**What lights the masts of C03 M02's Large Factory lavender.**~~ — the sun's second
  light, on their diffuse alone; the yellow-orange of their other side is the highlight of
  the chimneys' own `smoke_fr_02` lights on `B_PLT_01`'s specular, which the engine did not
  take ([above](#what-a-light-does-to-a-surface--read-and-measured)).
- ~~**C03 M02's Large Factories' roofs, and the mine's glow**: the roofs violet-blue under
  their antennas in the recording and not in the engine, and `mineglow` stronger there than
  here (*seen* 2026-10-03).~~ Answered: the antenna is the deflector. Its part's own load group
  hangs two `deflector` sparks whose lights, kind 7, (0, 0, 0.9) on (0, 1, 1), range 33.9 over
  the roof. Since the part's group runs in the engine, the roofs and the mine agree with the
  recording to a few units at matched briefing times: (126, 13, 100) against (125, 13, 101) by
  Enemy 1's deflector. The camera match is 42.4 s, not 42.7. Nothing was left to fix
  ([above](#what-a-light-does-to-a-surface--read-and-measured)).
- ~~**The prologue's ground**: in C01 M01's briefing at 72 to 75 s the near ground two to three
  times as bright in the engine as in the recording, the far hills agreeing (*seen*
  2026-12-13).~~ Answered: the sun's place. The game scales a keyframe's stamp by its day in 32
  bits (`Terrain.dll:0x1006d545`), and on the two 24-hour skies a stamp past 13:48:30 wraps. So
  the sun up through the prologue is its second, 8° up and setting, not its first at 60°, and
  the flat ground is held at the scene colour. The engine scaled the stamps whole; it now wraps
  them, and the near ground reads (22, 6, 0) against the recording's (19, 5, 1)
  ([above](#what-a-light-does-to-a-surface--read-and-measured)). The sky's own colour there is
  not this, and is left.
- ~~**A light's colour and range jitter** (+96, +120): which stream each is drawn from,
  how often, one draw or one a channel, and whether the result is held to a bound.~~
  Answered: five draws on every update of a light that is on — alpha, blue, green and the
  range from the light emitters' state `Effect.dll:0x10024c80`, the red through the wrapper
  from the bursts' `0x10023688` — each a uniform in ± half of its spread, redrawn on every
  update, which is every pass while the effect is drawn and every 100 ms while it is not,
  added to the lerped value and not held to anything but the range's floor of 0.01
  where it is not above 0; 111 of the 618 blocks carry a jitter, 22 of them of the kind the
  landscape's emulation draws
  ([A light's jitter is five draws an update](#a-lights-jitter-is-five-draws-an-update--read-and-measured)).
  *Measured* since: the pass after a draw always updates, so a drawn lamp shimmers at the frame
  rate, and a Large Factory's chimney lights change on every frame of a recording at 60 a
  second, with no held run among 111 (same section).
- ~~**Who passes the draw's pass argument** that flag 0x800 waits for (manager
  slot 3, `0x10004050`; the landscape's call at `Terrain.dll:0x1001f178` pushes
  one argument fewer than the slot takes), what draw flag 4 (header
  0x2000) changes in the texture choice, and header flag 0x10000.~~ Answered:
  `CLandscape`'s and `CAtmosphere`'s draws, both with the key −2 and the pass **1**,
  and nothing anywhere passes 0; `0x1001f178` is a call on the areal map, not the
  manager, and takes the three arguments it pushes; draw flag 4 holds the sprite's
  **fog factor at 1**; and `0x10000` has no reader
  ([above](#who-passes-the-draws-pass-argument--read)). ~~Still open: which draw
  reaches a **unit's own** manager, the one a controller drives at its `+0x3c`.~~
  Answered: the unit's own mesh's, at `AniMesh.dll:0x100151ea` — the receiver once
  taken for the `0x204` interface is the mesh's copy of the agent's manager — with the
  pass 1 only while the unit is seen, so **something does pass a 0**, and `0x800` means
  "only while my owner is seen"; its sprites go to the world's layer 6, or to layer 7
  with the depth test off for the unit the camera rides
  ([Which draw reaches a unit's own manager](#which-draw-reaches-a-units-own-manager--read-and-measured)).
  ~~Still open: what "seen" is measured by — which cells the landscape's draw walks, the
  sphere a mesh answers with, and which flags `CBuilding::Render` adds when — and whether a
  mesh hung on another, a gun on a turret, counts the camera as its own.~~ Answered: the cells
  in the bounding rectangle of the camera's five points, each seen unless its box lies wholly
  past one plane; the mesh's parts' spheres joined, its radius raised by how far a placed node
  has gone; 3 outside the planes and `0x48` inside; and a gun does not. **And what it stops was
  overstated**: an instance's update is the tick's and no draw's, and a light and a sound have no
  draw, so an unseen owner keeps its lights lit and its loops playing, and loses its sprites
  ([Which draw reaches a unit's own manager](#which-draw-reaches-a-units-own-manager--read-and-measured)).
  ~~Still open: what the five points are.~~ Answered 2026-12-18: the eye and the four corners of
  the far rectangle, 700 along the camera's forward axis by group 0's pass, whatever the camera's
  own far, spread by its field and its viewport; and openparkan walks the cells so now, an owner
  in none of them drawing nothing (same section). What stays apart is the camera's own unit's
  layer 7, which waits on the cockpit's pass.
  ~~Who sets the manager's target point that bolts start from.~~ Answered: the
  gun, as it makes the round: the muzzle on the shooter's node 0
  ([29-weapons.md](29-weapons.md#a-beam-outlives-its-round--read-and-measured)).
- ~~**What the four settings groups are**, and the group floats `+0x1084` and
  `+0x1294` and the page's `+0x14a4` that the presets set.~~ Answered: a group is a
  detail class, its two floats are the settings the page names "LOD distribution"
  and "High quality LOD", and together they give each particle of a burst or a
  stream a number — ~~which the shipped data then never reads, since that needs a
  negative exponent and none of the 21426 is~~ which the draw sets against the
  instance's level, passing the particle over while the level is the larger: the
  earlier "never read" took a stream's other per-particle array for this one. The
  page's `+0x14a4`, 50, 250 or 1000 by preset, has no reader at all
  ([above](#which-effects-run-the-settings-switch--read-and-measured)).
- ~~**The effect manager's random generator**, and whether its state is shared or
  per manager.~~ Answered: one routine, `Effect.dll:0x10002220`, a pair of 16-bit
  shift registers whose cycle is 1 065 353 089 after one transient step; thirteen
  module-global copies of the state, seeded from `ngiGetClocks` as the DLL loads,
  seven of them ever read, and **nothing per manager, template or instance**
  ([The generator](#the-generator--read-and-measured)).
- ~~**An effect's jitter (flag 1), and the owner values of time modes 5–15.**~~
  Answered: flag 1 adds a uniform in ±half of the header's `+0xc` to *t* before the
  clamp, on 58 effects of which 56 have a spread to draw, and its twin flag 8 has a
  `(0, 0, 0)` amplitude on all 923 so it moves nothing; modes 5–8 read the velocity
  over the per-axis top speed, 9–12 the spin, 13 one minus the attach point's value,
  14 one minus the owner's **life fraction** and 15 the larger of 5 and 9 — and of
  those, only 5, 14 and 15 are used, on 46, 8 and 31 effects, modes 6–13 on none
  ([The jitter, flag 1, and the dead flag 8](#the-jitter-flag-1-and-the-dead-flag-8--read-and-measured)).
  ~~Still open: what answers the spin and the life fraction for the owners that carry them, and
  what runs a fire's switch.~~ Answered: the owner's control system — the spin `+0x1d4` over the
  frame's turn rate, the life left `+0x590` over the life at load `+0x58c` — a tree's as a
  machine's; and block entry 6, which a tree's life update runs under 0.3 of its life, switches
  the eight mode-14 fires on, all of them made off by flag `0x40`
  ([How an effect runs](#how-an-effect-runs--read)).
- ~~**A phase's animated texture frames**: whether a phase ever advances past frame
  0, and what drives it.~~ Answered: the phase's fractional part **is** the
  fraction of its material's animation track the sprite draws at, through the
  material manager's `GetMaterialPhase` (`World3D.dll:0x10003680`); 2062 of the 3577
  material references an emitter makes name an animated material and every one of
  the 2013 sprite blocks moves its phase
  ([A phase is where its material's animation stands](#a-phase-is-where-its-materials-animation-stands--read-and-measured)).
- ~~**How often an effect instance tests its point's view, and what that ray
  meets.**~~ Answered: once per manager tick — the interval the next-test time is
  built from, `Effect.dll:0x10026a7c`, is 0 and nothing in the module writes it —
  and the ray goes into `IWorld` slot 7, the sight ray's own entry, with the query
  `[0x41a, 0, 0, 0, 0, 8, 0, 0]`, which excludes **no face class**, so the water
  sheet a round's excluded class `0x24` lets it through stops the effect's ray
  ([How often the point is tested](#how-often-the-point-is-tested-and-what-the-ray-meets--read)).
- ~~**What a building answers for a strike's material, and a node's wear base.**~~
  Answered: a `CBuilding` answers five interface ids itself and forwards the rest,
  `0xd` among them, to the agent it aggregates, so a building answers as a unit
  does — 898 of `fortif.rlb`'s 1034 wear materials are class 5 and play `mt`; and
  the wear base is the wear list's index shifted 16 up, so the batch's material byte
  alone indexes the model's own wear
  ([What an explosion plays](#what-an-explosion-plays--read-and-measured)).
- Snow and rain are **not** here. There is no FXID whose name mentions either,
  and `sky.wea`'s slots name the materials `SNOWFLAKE` and `RAIN_DROP`
  directly — see [10-sky.md](10-sky.md).
- ~~**What a burst's fade below 0 draws.**~~ Answered: nothing, since nothing hands one over.
  The renderer would wrap it into the alpha's byte, and type 10, the one particle past its age
  of 1, is a lump of geometry whose draw reads no fade and whose +104 nothing reads
  ([Type 10 is a lump of geometry](#type-10-is-a-lump-of-geometry--read-measured-and-seen)).
  ~~Still open beside it: what lights a lump, how far it turns at a draw, and which list a block
  that names no material draws from.~~ Answered in part: it is lit once, at its first draw, by
  the shade's lighter over the list in force — its owner's draw's — through the shader
  component's slot 3; it turns by an angle and about an axis of its own, drawn as it is made; and
  a nameless block wears **its owner's own** materials, list 0 of the material manager its
  manager took from the owner, the last of them a little under half the time and one of the first
  half otherwise — not a uniform pick, and not the effects' list. The 25 nameless blocks are
  played by the explosions of 309 records, trees, stones, chassis, animals, rounds and parts
  ([Type 10 is a lump of geometry](#type-10-is-a-lump-of-geometry--read-measured-and-seen)).
  Still open: ~~how many draws a second the game made, which no file sets~~ — no file sets it,
  and the one recording measured for it drew at least 60 a second: a Large Factory's chimney
  lights, redrawn on every pass, change on every one of the Part 6 recording's 60 frames a
  second ([A light's jitter is five draws an update](#a-lights-jitter-is-five-draws-an-update--read-and-measured));
  **read** 2026-12-18: full-screen the frame is flipped with `DDFLIP_WAIT` alone, on the display's
  vertical blank (`Ngi32.dll:0x10006e31`–`0x10006e38`), and windowed it is blitted with nothing
  waited for (`0x10006e1b`), so the rate is the display's refresh or the machine's; ~~and the
  engine's 60 stays~~ and since 2026-12-20 openparkan turns a lump at each of its own draws, at
  its own display's rate, as the game does at its
  ([Type 10 is a lump of geometry](#type-10-is-a-lump-of-geometry--read-measured-and-seen));
  ~~whether a group's fall
  clock, stepped at each draw by the last update's step, ever runs ahead of the update's own —
  *narrowed* 2026-12-17: it does wherever a manager is drawn twice between two updates, and the
  install's water mirror is such a draw (*derived*). The mirror's camera, `REFLECTION_SHIFTED`,
  draws the landscape's manager and those of the buildings, trees and stones in the same frame
  as the scene's, and no robot's or round's
  ([03-terrain.md](03-terrain.md#what-the-mirror-draws--read-and-measured)); a tree's or a
  stone's explosion plays on its own manager (above); so near water in view its lumps' clock,
  and their spin with it, would run at twice the update's while the mirror runs. No recording was
  set against that.~~ **Read** 2026-12-18, the derivation's every step: the clock and the spin are
  stepped by the emitter's draw, which the instance's draw reaches only inside the drawing
  camera's six planes and under level 8 (`Effect.dll:0x10007e0a`–`0x10007e7b`, `0x100080f8`), and
  the mirror is drawn only after a frame whose scene met a liquid's face
  ([03-terrain.md](03-terrain.md#when-it-draws--read)). So a lump in a manager the mirror takes,
  inside its planes and big enough in its 256 pixels, turns twice and falls two steps a frame; and
  one out of every view stands still. ~~The engine steps both at each update, seen or not, which
  stays a stand-in.~~ **In the engine** 2026-12-20: each draw of the scene's camera and of the
  mirror steps them, and an instance out of view takes none
  ([Type 10 is a lump of geometry](#type-10-is-a-lump-of-geometry--read-measured-and-seen)).
  ~~Not followed: whose lights a lump inside its owner's interior takes.~~ **Followed** 2026-12-20:
  a node's explosion's lumps take its object's owner-only lights, its engine glow or its interior
  lamps, and no sun where the object stands on an interior node; an explosion's own 322 lights,
  in 352 effects, are all kind 5 and light everything
  ([Type 10 is a lump of geometry](#type-10-is-a-lump-of-geometry--read-measured-and-seen)). Left:
  a round's lumps and the round's own owner-only lights, and a light taken by its reach at each
  corner where the gather takes it by the owner's sphere. And no recording shows a block whose
  fade runs 1 → 0, so that it holds whole to the end rests on the read.
  ~~How a lump's vertices take the lighter's colours.~~ Answered: by **the table's normals, each
  the undisplaced table vertex made unit**, all 60 of the six shapes', so a lump is lit as a
  rounded stone; openparkan lights each corner so once, at its first draw, and keeps the colours
  ([Type 10 is a lump of geometry](#type-10-is-a-lump-of-geometry--read-measured-and-seen)).
- ~~**What takes the frame's length out of a stream particle's matrix**, where the read had its
  second and third axes as long as the frame's third and the Large Factory's recording shows the
  block's own size.~~ Answered: `g_FastProc`'s `+0x98`, which the read took for a length, also
  **normalises the side in place** (`Ngi32.dll:0x10024a50`), so all three axes are a unit long
  and the matrix carries neither the frame's lengths nor the instance's scale: a stream draws its
  block's metres, laid along the way it went
  ([Bolts, streams and fades](#bolts-streams-and-fades--read-and-measured)).
- ~~**Which record's word switches a point light's disc on over a landscape face**: the gate is
  `0x200` on the `+0x3c` of what the shade's face source answers, *derived* to be face field
  0.~~ Answered: the face source is the landscape's face query, interface 1 at `+0x13c`, and its
  answer is its own block, whose `+0x3c` is the face record's first dword copied at every ask
  (`Terrain.dll:0x1001a52c`–`0x1001a531`), so the word is **field 0**; it carries `0x200` on all
  275882 shipped faces and on every footing face, and nothing in the module clears it
  ([What a light does to a surface](#what-a-light-does-to-a-surface--read-and-measured)).
- ~~**The effect light on the ground**: the recording's orange pool about a warbot as it is hit
  (Part 6, 11:14), its round and place not made out; openparkan's `exp_b_st_mis` rendered, and not
  set against a recording's pool from the same place.~~ **Answered in part** 2026-12-20: there is
  no pool at 11:14. The orange is the flyer's own red laser's bolt, a band that widens toward the
  cockpit, 80 px to 21 px down the view, with nothing off it past 160 px and nothing about its end.
  An explosion's light on the ground alone is in training mission 1, at 147.73, 149.83 and
  150.77 s. Each time the island's grass is lit for 17 or 18 frames, within a frame of the 0.6 s
  window of the dummies' `aim_exp_S` and `aim_exp_L` light: on at once, highest at 0.2 s and falling to the end, as the
  read's falling colour and growing range give
  ([What a light does to a surface](#what-a-light-does-to-a-surface--read-and-measured)).
  ~~Still open: which of the dummy's parts blew up at 150.77 s, how far out and at what size;
  openparkan lays 1.1 to 2.5 times the recording's red.~~ **Answered** 2026-12-23: the small dummy
  `l_targ` at (1045.8, 495.2), seen from (950.5, 493.5) and not (955, 443): its base at 147.73 s,
  `ASd2` with `ASd3` at 149.83 s, and the panel `ASd1` in the air 100 m off at 150.77 s, at size
  10.1. The 2.5 was the big dummy's effect from the wrong place; with the right ones openparkan's
  red is 1.1 to 1.3 times the recording's and spread as it is, ~~and that remainder is not
  established~~ which was the scene colour added to the disc and not held under it: without it the red
  is 0.96 to 0.98 of openparkan's and the green 1.00 to 1.03 (same section). ~~Still open: what the red is that climbs through each 250 ms
  stroke of Part 6's *MWW-24* cannon at 48:23–48:28: the read and openparkan fade that flash's
  light over 2.25 m (same section).~~ **Answered** 2026-12-23: no light, but the red rim of the
  flash's own sprite, `NE_Gun02`, seen through the zoom from 0.94 m above the muzzle; openparkan
  draws it too (same section).
- ~~**Whether a burst's particle faces the eye as a stream's does** (raised 2026-12-20). A stream's
  particle is drawn facing the eye in its own matrix, stretched by its size on each axis
  ([Bolts, streams and fades](#bolts-streams-and-fades--read-and-measured), "The column was the
  engine's streak"), and openparkan has drawn it so since. Counted the same day, 537 of the 696
  mode-0 bursts, in 283 effects, can draw x and y apart, at an end or by their jitter; on a frame
  not built from three control points openparkan still draws such a burst's particle as a streak
  along its frame's first axis, as it drew a stream's. The burst's own draw is not read.~~ —
  **read** 2026-12-23: it does, on the 696 blocks of mode 0, and on the other 465 each particle is
  a streak along its own travel, as Part 6's sparks are
  ([How a burst's particle is turned](#how-a-bursts-particle-is-turned--read-measured-and-seen)).
- ~~**What a round a blast destroys in the air plays** (raised 2026-12-20). openparkan plays its
  explosion's slot 0 (`Event::Blown`). A round the bubble stops writes its contact record over the
  static (0, −2, −1, −1, −1) the initialiser sets (`Control.dll:0x1000d8c0`), and a record without
  a face gives surface 10, the `.exp`'s slot 11, the shield's stars (`0x10011487`, `0x1001150b`;
  [10-sky](10-sky.md#the-stars-are-a-round-a-bubble-stopped--read-measured-and-seen)). Whether a
  round destroyed in the air is left holding that static, and so throws the stars too, is not
  traced.~~ — **read** 2026-12-23: it holds one like it, object 0 and node −2, which its collision
  object is made with and every collision pass puts back (`0x1001f3ae`, `0x1001c0bb`), so it plays
  **slot 11**, the stars, on the 50 rounds of 66 that name one, standing on end
  ([What an explosion plays](#what-an-explosion-plays--read-and-measured)). openparkan does now.
- ~~**Why the flame of `tree_light_34` stands so high in one briefing** (raised 2026-12-23 from checking
  C03 M03 against "Let's Play - Parkan: Iron Strategy, Part 7 "Interception, Foggy Island"",
  SClHxo5ydjQ; *narrowed* 2026-12-24).~~ — **answered** 2026-12-24: from 20 to 28 s after the effect was
  made up to a third of its particles stand straight up, hardly any do before or after, and the shot
  falls in those seconds. The step that brings a still effect's stamped place home goes by the axis that
  stood in for its way, and on this plant the height is the last of the three coordinates to arrive; its
  placed scale of 3 and the stamp's drift off the millisecond make that common just then
  ([A still effect's particles turn about](#a-still-effects-particles-turn-about--read-measured-and-seen)).
  ~~What moves it on every 4 ms or less, as the count then asked~~ — **nothing does** (**answered** 2026-12-27):
  the game drew once a refresh, and its clock went by 8 ms, the machine having been on for a day
  ([The clock is the machine's uptime](#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen)).

  The plant is the `s_tree_34` at (1239.8, 1870.8), behind the
  ridge of the briefing's shot from 21.4 s. Its type-8 stream lays particles 10 to 12 m long and wide
  and 3.5 to 6 m tall within 6 m to each side and 3.5 up. ~~Over twelve frames the recording's flame is
  10 px tall over the crest and openparkan's 4.5, and a particle whose first axis stands straight up is
  the nearest in kind.~~ Over the whole shot it is neither flat nor upright: it leaps and sinks, low at
  one moment and round puffs 7.5 m over the crest at the next.

  **In play the same plant burns flat** (*seen*, and *measured*), but for one particle in forty. In the same
  recording at 5:31–5:37, from about (995, 1830), it is a steady tilted ellipse 60 to 108 px across and
  22 to 38 tall at 2855 px, and openparkan's from there is 58 to 68 by 23 to 30 with the same tilt; at
  2:20.5, before the game was loaded again, it is as flat, 45 to 47 by 18 to 19. So the plant's lean,
  its frame's first axis and the sprite's mode are right, and what differs belongs to that one shot.

  The briefing's shot at 1440 px across, the means of 18 frames while the eye is still and of 18 to 23
  after it sets off:

  | | yellow pixels | yellow tall | orange tall |
  |---|---:|---:|---:|
  | the recording | 75, 215 | 4.9, 8.1 | 13.7, 14.5 |
  | openparkan before, every particle flat | 24, 73 | 2.0, 4.3 | 5.4, 6.8 |
  | the same from eight other seeds | 10–45, 37–97 | 1.1–3.3, 2.6–5.3 | 3.2–7.2, 5.3–8.4 |
  | every first axis straight up | 202, 590 | 10.4, 16.6 | 16.5, 22.8 |
  | each particle's first axis ±x, ±y or ±z at random | 84, 232 | 5.6, 8.9 | 11.6, 13.6 |

  | openparkan updating on every millisecond, its own seed | 74, 120 | 5.3, 5.9 | 10.0, 10.2 |
  | the same from eight other seeds, 9 and 10 to 12 frames each | 65–112, 180–324 | 5.7–7.6, 8.4–11.5 | 10.9–14.7, 12.9–17.6 |

  The recording is inside what openparkan's nine runs span on five of the six, and on the sixth, the yellow
  while the eye is still, a little under all nine: its even passes stand up a few more particles than the
  game's did.

  ~~About one particle in three with an upright first axis would draw it, which is what a place that
  flickered in its last bit would give. That is a fit to one shot and **not a mechanism**: no source of
  such a flicker was found, and **two controls are against a general one**. openparkan keeps the read.~~
  The fit was near, and the place does not flicker: it is the stamped one that differs from it in the last
  bits.

  - **Another flame that stands along the ground burns as read in a briefing** (*measured* 2026-12-24).
    `tree_light_45b` is the same kind of effect, a slab of particles 24 to 30 m across and 15 to 21 tall
    within 18 m to each side, on `s_tree_48` and `s_tree_46` of C04 M01, state mode `0x5003d` like
    `s_tree_34`. "Let's Play - Parkan: Iron Strategy, Part 8 "Brute Force"" (Q5lESz4E-dw) has both in the
    briefing, and what the read makes of them was worked out before the frames were looked at. In the
    closing shot, 1:03.2–1:05.6 (28.8–31.2 s of the briefing), `s_tree_48` is 176 m off. Its glow, by the
    pixels whose green and blue are both over 100 at 1440 across, the recording's 25 frames against
    twelve seeds of 17 frames each, the mean of the seeds and their range:

    | | pixels | across | tall ÷ across | the same, its highest frame |
    |---|---:|---:|---:|---:|
    | the recording | 6657 | 163 | 0.35 | 0.42 |
    | openparkan before, every particle flat | 6645, 6353–7006 | 168, 156–176 | 0.33, 0.30–0.39 | 0.40, 0.36–0.45 |
    | openparkan now, six seeds | 6731, 6378–7053 | 170, 164–177 | 0.33, 0.31–0.34 | 0.43, 0.41–0.46 |
    | the axis at random | 6119, 5541–6530 | 153, 145–166 | 0.39, 0.34–0.43 | 0.58, 0.49–0.71 |
    | one in three along ±z | 6184, 5966–6619 | 153, 147–159 | 0.40, 0.38–0.45 | 0.63, 0.46–0.82 |

    The recording is within one standard deviation of the read on every one, and outside all twelve
    seeds of one in three along ±z. The opening shot, 0:43.4–0:46.1, says the same less sharply: 0.44 as
    tall as wide against 0.41–0.44 as read over four seeds, 0.47–0.53 at random and 0.76 upright.
    `s_tree_46` is too small in either to tell them apart.
  - **The wreck of C01 M02**, `s_tree_50`, in the same state mode, sends its plumes up whole in its own
    briefing ("Part 1", 5:34–5:51), as openparkan draws them (*seen*); with the axis at random they break
    up to the sides.

  Ruled out: chance, by the eight seeds; the test for a way and the stream's third channel
  ([Bolts, streams and fades](#bolts-streams-and-fades--read-and-measured)); header flag 8, whose triple
  is 0; the depth test, which the stream takes, its word `0x8` being its type alone, with bit 8
  (`0x100`) clear ([Bit 8 and the tested point](#bit-8-and-the-tested-point--read-and-measured)); the
  plant's lean, twice it and three times it
  ([24-motion.md](24-motion.md#a-tree-or-a-stone-is-set-down-once--read-measured-and-seen)); the size's
  z as large as its x; the number of lights; the level of detail; the camera and the skyline; another
  effect on the plant, which has one stream and a sound; and another burning plant on the bearing.

  **Nor is the plant set down again under the briefing** (*read*, and *measured* 2026-12-24). A tree or a
  stone with no parent would be, on every tick (`Control.dll:0x1000c280`–`0x1000c28f`, into
  `0x10018800`), and the tick does run there: the takt goes by the **game's** state word, `+8`, which is
  4 from the loop's start (`iron3d.dll:0x1005e6a1`, `0x1005ea53`–`0x1005ea69`), and not by the level's
  `+0x710`, which is what the briefing sets to 5. But a plant has a parent from before it is first set
  down until it goes:

  - The mission's load names the landscape for it (`iron3d.dll:0x100a431b`, made and kept at `+0xae0` by
    `0x100a2327`), and `AddNewObjectToGame` hands the plant its matrix (`World3D.dll:0x1000844b`), then
    hangs it on that parent (`0x10008473`), and only then sends the message with the clock that sets it
    down (`0x10008580`).
  - The set-down ends by handing the plant to `PlaceObjectOnWorldFace` where it has a parent
    (`Control.dll:0x100194f0`–`0x1001958d`), which returns where the face is the same parent's at the
    same joint (`Terrain.dll:0x10026121`–`0x1002613d`), and otherwise takes it off one and hangs it on
    the other in one go (`0x100262ee`, `0x10026314`).
  - Only the three copies of `AttachChild` and `DetachChild` call `SetParent` (`AniMesh.dll:0x10017635`,
    `0x100176cc`; `Terrain.dll:0x1008a855`, `0x1008a8ec`; `MisLoad.dll:0x10004e25`, `0x10004ebc`). No call
    that takes a plant off the landscape for good was found but its deletion; the install's 658 calls at
    `DetachChild`'s slot were sorted by what they push, and only those near the takt, the mission's load
    and the cameras read one by one. The next two do not lean on that.
  - One that had been taken off would not be drawn at all: the landscape files what hangs on it in the
    cells of its grid and drops it from them as it goes (`Terrain.dll:0x1001f150`), and its draw gathers
    the scenery out of the same cells (`0x1001c550`). The flame is on the screen.
  - *Measured*: in the six installed saves **all 37** trees and stones hang on the landscape at joint −1,
    `s_tree_45`, `_46` and `_48` among them. The control is the units, 4 of which hang on a building's
    node.

  So whether a second set-down would give the same sixteen words is not worked out here: there is none.
  A collision's push moves only a side with a contact record of its own in the pair, which a plant has
  not ([24-motion.md](24-motion.md#collision-between-objects--read)). And the mesh keeps the world matrix
  it was last handed: the byte that would have `GetMatrix` work it out afresh from the parent's
  (`AniMesh.dll:0x1000249e`) is set as the mesh is made (`0x1000113e`) and written at no other fixed
  offset, and `SetMatrix` returns at once when it is handed the same sixteen words (`0x10001fe5`). So the
  effect's place is the same sixteen words on every pass, which is what the answer needs. ~~**Not
  established**: how often the game drew in that shot, which sets how many of the particles stand. Ten of 48
  needs a pass every 4 ms or less, and over a construction ray the same player's game drew
  [about 60 a second](#the-construction-rays-clouds-go-up-one-at-a-time--read-measured-and-seen).~~ It drew
  about 60 a second here too, on a clock that went by 8 ms
  ([A still effect's particles turn about](#a-still-effects-particles-turn-about--read-measured-and-seen)).
- ~~**What else in the game goes by the uptime kept in a single** (raised 2026-12-27). The control system's
  message 1 puts the same number in one before its takt (`Control.dll:0x1000787a`–`0x10007884`), so a unit's
  motion may step by 8 ms after a day and by 32 after four. That takt was not read for it, nor any recording
  measured.~~ — **answered** 2026-12-28: every machine, with its guns, its devices and its rounds, and the menus.
  A machine in even motion hops, as an effect does, and it does not stop at that: the end of a state's step is a sum
  in singles, so a step of 10 ms is one of 8 on a computer on for a day, and what plays it goes a quarter
  faster. Five recordings run by it. The behaviours, the sky, the materials and the briefing's camera keep whole
  numbers ([24-motion.md](24-motion.md#the-state-clock-is-a-single--read-measured-and-heard)).
