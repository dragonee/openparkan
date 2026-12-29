# Evidence: particles

What [particles.md](../particles.md) rests on, under the same headings. An
address with no module is `Effect.dll`'s or, in a sentence about another module, that
one's.

## The kinds of emitter

### Emitter types

Status: *read*, and *measured*.

| type | class | window (block offsets) | what the code shows | what it is |
|---:|---|---|---|---|
| 1 | 0xf0, vtable `0x1001e78c` | +8..+12 | creates a light in the owner's light manager, interface `0xe` (`0x1000f4b0`), switches it on inside the window and off outside, and hands it a position, direction, colour, range and attenuation every update (`0x1000f6e0`) | a **light** — [lights](lights.md#type-1-is-a-light) |
| 2 | 0xa0, `0x1001f048` | trigger +8, window +8..+12 | +4 of 0: plays as *t* crosses +8 going up; +4 of 2 or 3: plays while *t* is inside the window (`0x10012eb0`) | the **sound**; near/far at +64/+68 — [sounds](sounds.md#type-2-is-a-sound) |
| 3 | 0xfc, `0x1001e770` | +32..+36 | a phase *a* + (*b* − *a*)·*x*^*g* from +8/+12/+16, *x* the progress through the window or seconds when +8 < 0 (`0x100105f0`); its position +40 → +52 shaped by the powers at +64 and its size +100 → +112 by those at +124; a 0..1 value +20..+24 to the power +28 and the phase's fractional part go to the draw (`0x100106c0`); **+4 is the mode** that turns it and +76 → +88 the direction it is turned by (`0x100103d2`, `0x1001077e`) | a **sprite** that moves (+40/+52) and grows (+100/+112) over its window — muzzle flashes, glows, bullets — facing the eye, lying along its direction or square to it, by its mode ([sprites](sprites.md#a-sprites-mode)) |
| 4 | 0x104, `0x1001e754` | +32..+36 | type 3's phase (`0x100108f0`); its update scales the window's progress by the eye's distance in the frame over +200 (`0x100109b0`) | a **glow** that keeps its size on the screen — [below](#type-4-is-a-glow-sized-by-the-eyes-distance) |
| 5 | 0x54, `0x1001e360` | +12..+16 | a phase from +40, seconds when negative (`0x10002a20`); a start point, and sprites along the line from it to where the effect is now, each lerp(+24, +28) wide by the progress (`0x10002be0`) | a **bolt**: laser and shock tails, `hero_laser_bullet` — [beams](beams.md#bolts) |
| 6 | 0x1c, `0x1001e738` | — | — | never shipped |
| 7 | 0x48, `0x1001e228` | +20..+24 | +0x24 **groups** of +0x28 particles, each running +44 → +56 in place and +92 → +104 in size over its life, both jittered at the high end and shaped by the powers at +80 and +128 (`0x10001720`, `0x10001300`); a group's age = (progress − its spawn) / +0x1c, and it is gone past 1; a fall from +140, and a fade value from +8/+12/+16 | a **particle burst** — smoke, fire, splashes — [below](#a-burst-is-groups-that-leave-one-after-another) |
| 8 | 0xac, `0x1001e71c` | +16..+20 | one particle every +24..+28 seconds into a ring of +36 while *t* is inside the window (`0x100115c0`), each running +88 → +100 in place and +136 → +148 in size, shaped by the powers at +124 and +172; the particles out are drawn until their turn of the ring is over, window or no (`+0x8c` is their count) | a **particle stream** — dust, missile smoke — [beams](beams.md#when-a-stream-lets-a-puff-go) |
| 9 | 0x100, `0x1001e700` | +32..+36 | type 3 with its own update (slot 3, `0x100138c0`), which hands the draw a shape code from +200 in place of the quad's, a level and +204's bit | a **half sphere** in place of the quad, its pole on the sprite's own z — [below](#type-9-is-a-half-sphere) |
| 10 | 0x48, `0x1001e24c` | +20..+24 | type 7's update and draw (`0x10001230`, `0x10001300`) with its own load (`0x10001a40`), which clears the flag that ends a group at an age of 1 (`0x10001ab1`) and makes each particle a class of its own, `0x1ec` bytes (`0x1000bb40`, vtable `0x1001eb90`) | **debris**: lumps of geometry that fly on and fall for as long as the window is open (`NE_Gibs_Stn`) — [below](#type-10-is-a-lump-of-geometry) |

*Measured*: the window is an ordered span inside 0..1 on **4736 of 4737**
emitters; read four bytes early or late, 705.

A type-7 block with +4 = 1 draws its particles in sprite mode 3, streaks along
their own travel, and any other value in mode 0 (`0x100019d0`), which faces the eye
([below](#how-a-bursts-particle-is-turned)).

## Where a particle goes and how big it is

### A channel is a (low, high, jitter, exponent) run

Status: *read*, and *measured*.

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
at `0x1000986c`; [sprites](sprites.md#a-sprites-mode)). **So the per-axis exponents shape position and size.**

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
[below](#the-generator)). Type 8 has a third channel at +40, +52, +64 and +76, which
is zero on every stream ([beams](beams.md#where-a-puff-goes-and-which-way-it-lies)). Types 3, 4 and 9 have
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

### A control-point frame's axes are depth, width and height

Status: *measured*.

An action-4 effect hangs on **three** control points, and the frame it makes takes
their centroid as its origin and **their direction vectors as its three axes**
([13-control](../../13-control/evidence.md#a-buildings-load-group)). Those
vectors carry their own lengths — a `.cpt` direction's length is a magnitude, not a
unit ([07-objects](../../07-objects/evidence/files.md#ctpt--control-points)) — so the frame is a box,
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
([beams](beams.md#bolts)) — and all three go into the
quad, because a sprite is drawn **through** the frame
([sprites](sprites.md#a-sprite-is-drawn-through-its-frame)).

`fr_e_brige`, the *Enh Bridge BS-52/30*, is the clearest case: its five `f_brige_ray`
sprites sit on triples of (0, 150, 0), (1.932, 0, 0) and (0, 0, −0.414), and the block
is a mode-1 streak along the frame's depth, a unit in size
([sprites](sprites.md#a-sprites-mode)), so a ray is 150 m long, 1.93 wide
seen from above and 0.41 seen level from the side — three of them along the span and
one up each tower. Sized by the first axis in every direction instead they come out
150 m square, and two of them fill half the sky.

## Bursts

### A burst is groups that leave one after another

Status: *read*, and *measured*.

A type-7 or type-10 block's two counts are not one product. **+0x24 is a number
of groups and +0x28 the particles in each** (the load helper both share,
`0x10001000`): the emitter keeps a spawn and a clock for every group (`+0x28`,
`+0x30`) and a detail number for every particle (`+0x2c`,
[below](#an-instances-level)).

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
[below](#a-phase-is-where-its-materials-animation-stands)).

**+140 is a fall.** The load keeps `+140 × g ÷ 2` (`0x1000120a`–`0x10001220`),
*g* the world's gravity from `IWorld` slot 4, 10.0
([24-motion](../../24-motion/evidence/ground.md#gravity)), and each time a group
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
  ([below](#type-10-is-a-lump-of-geometry)).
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
([below](#type-10-is-a-lump-of-geometry)). A type-7 group is dropped
at 1; a sprite's progress is the window's; a stream's slot is at most (+36 − 1) ÷ +36 old
and the time since the last emission adds under one more part in +36 (`0x1001209e`), since
the ring is stepped on for as long as a particle is live. And *measured*, **0 of the 3571**
fading blocks (1545 type 3, 202 type 4, 266 type 9, 1161 type 7, 160 type 10, 237 type 8) has
either end outside 0..1, so between its ends none leaves that range. The same wrap would
take a fade over 1 to almost nothing; nothing shipped gets there either.

### How a burst's particle is turned

Status: *read*, *measured* and *seen*.

**It is a sprite of the instance's frame, as a stream's particle is.** The load writes the
sprite mode into every particle's `+0xc`: 3 where the block's `+4` is 1 and 0 for any other
value (`0x100019d0`–`0x100019fb`). The draw takes the instance's matrix and the eye in the
instance's space (`0x100014c9`–`0x100014fd`), lowers the one by the group's fall and moves the
other to match (`0x10001507`–`0x100015c8`), gives the particle its place and size (`0x10001684`,
`0x10001693`) and calls the draw every sprite goes through, `0x100093d0`, with both
(`0x10001698`–`0x100016a4`). Nothing on the way asks what the frame was built from. So:

- **Mode 0 faces the eye** in the frame's space and comes out stretched by its size along the
  frame's axes ([sprites](sprites.md#a-sprites-mode)), whatever the frame.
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
they lie along. openparkan draws both modes as read. Smoke that faces the eye and smoke streaked along
its frame's first axis look near alike from the side, and part when the eye looks along that axis.

## Lumps of debris

### Type 10 is a lump of geometry

Status: *read*, *measured* and *seen*.

#### A lump is geometry, and does not fade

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

#### The six shapes and their odds

**The shape.** The particle's constructor draws a uniform from a generator of its own
(`0x10024810`) and takes one of six tables that static initialisers build
(`0x10009c30`–`0x1000b5e0`), by the block's +4: 0x20 the second column, anything else the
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

#### A block with no name wears its owner's own materials

*Read*, and *measured*. The load looks the name up
(`0x10006400`: an empty name or library answers −1), and on −1 asks the manager's `+0x10`
how many materials its list 0 holds (slot `0x28` with 0, `0x10001ad4`). That `+0x10` is the
interface `0xd` the manager asked its owner for as it was set up (`0x10003fbc`), **the owner's
own material manager**, its model's wear ([running](running.md#what-an-explosion-plays)).
The draw is one 16-bit u from the bursts' generator (`0x10023688`), and the index is
(u ÷ 65536 − ½) × (count − 1), rounded to the nearest by `fistp` and compared unsigned with
count − 1, so **an index under 0 is held to the last** (`0x10001ad7`–`0x10001b53`). The last
material is drawn a little under half the time and the first half of the list shares the rest;
the second half but the last is never drawn. It is drawn once, before the particles, and every
particle of the block wears it — opaque, whatever the material's own mode says, as every lump is
drawn ([07-objects](../../07-objects/evidence/materials.md#how-a-material-draws-is-in-the-archive-directory)).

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
nodes are merged into its unit's model, so its explosion plays on the unit's manager. That
manager's list 0 is **the agent's own model's wear** (*read* 2026-12-18), the root part's,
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
(`Effect.dll:0x1000c42a`–`0x1000c5ab`). The table's normals and texture coordinates are not moved.

#### The spin and the fall are per draw

**The spin is per draw.** A spinning shape draws an axis from three uniforms in ±0.5 and an
angle uniform in ±(π ÷ 4) ÷ its scale, makes the quaternion and keeps it as a matrix
(`Effect.dll:0x1000c1ba`–`0x1000c2f4`; π ÷ 2 is a static that `0x1000ce90` fills), and **every call of slot 0
multiplies it in** (`0x1000bc24`–`0x1000bc49`). So a lump turns by one small fixed angle at
each draw, however long that draw took: a cube up to 22.5°, about one axis. The angle and the
axis are the lump's own, drawn once as it is made; no constant of the module sets a rate. Its
tumbling follows the frame rate, and the mission loop is not capped
([14-controls](../../14-controls/evidence.md#a-row-that-stays-down)), so how many draws a second the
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
(`Effect.dll:0x10001300`), which the instance's draw calls for each emitter at its end (`0x100080e9`–
`0x100080f8`). It gets there only for an instance whose sphere is not wholly outside one of the six
planes of the camera whose draw the shade last began (`0x10007e0a`–`0x10007e4f`) and which is
drawn at a level under 8 (`0x10007e6d`–`0x10007e7b`); otherwise it returns before any emitter
(`0x10008106`). So a lump out of view neither turns nor falls, and one in a manager the water's
mirror draws as well — the landscape's, a building's, a tree's or a stone's, inside the mirror's
planes and big enough in its 256 pixels, in a frame after one whose scene met a liquid's face
([03-terrain](../../03-terrain/evidence/water.md#when-it-draws)) — turns twice and falls two steps that frame.
Inside the draw the clock is stepped for each group out — a type-7's not past an age of 1, which
type 10 clears (`0x1000137c`–`0x10001392`) — before the particles are walked, and a particle the
level passes over (`0x100015eb`–`0x10001612`) is not handed to slot 0 (`0x100016a4`): a lump turns
only at a draw whose level its detail number lets through, where its group falls at every draw.

**openparkan does so** (2026-12-20). Each frame the scene asks which instances its camera draws
— the owner's pass, the sphere inside the camera's six planes, the level under 8 — and which the
water's mirror draws first, and each such draw adds the steps its updates took since the frame
before to its groups' clocks and one to the count a lump turns by, at the level it was drawn at
(`Play::effects_drawn`, `Instance::drawn_at`). So a lump turns once at each of openparkan's own draws, as the game's does at the
game's. A picture's rehearsal draws nothing, so each of its ticks stands for a frame drawn through
the hero's eye. *Run*, `exp_b_be` 30 m off on Mission 01 for a second, drawn each tick: its twenty
`L22` lumps fall 7.5 m with the camera on them, 1.5 × 10 ÷ 2, and not at all with its back to
them, and those that spin have turned only in the first.

#### A lump is lit once

**It is lit once.** On its first draw it copies the material's four colours and asks the
shade for its colours through slot 32 (`Terrain.dll:0x100290a0`, called at `Effect.dll:0x1000be08`), and keeps them
(`0x1000be5f`–`0x1000bead`): the draw flags it files with, `0x404`, do not ask for lighting
again (`Terrain.dll:0x10028500`). So what a lump's facet looks like is fixed as it leaves. **Slot 32 is the
shade's lighter over the list it last gathered** (*read*): it takes the shade's current list
through its own slot 24 (`+0x60`, `Terrain.dll:0x100290df`; the list at `shade+0x1914`), builds the frame
from the matrix it is handed (`0x100291a0` with 2), and calls the shader component's slot 3
(`0x1004c480`, which names itself `CShade::ShadeIndexedStrided()` in its panics as slot 8 does)
with the block at `shade+0xb58`, the frame, the list and its count, and the four words it was
handed (`0x10029133`–`0x1002916f`). That walks the whole list by type, as slot 8 does, through
`g_FastProc`'s `+0x48` and `+0x4c` (`0x1004d4b4`, `0x1004d5f2`), which `Ngi32.dll` fills from the
same builds' tables as `+0xc4` and `+0xc8` (`0x10016230` and `0x10015e90` beside `0x100164f0`
and `0x10016070`), and ends each vertex through `+0x50` and `+0x54`, the scene colour's floor
and the bytes ([lights](lights.md#what-a-light-does-to-a-surface)). So a lump's vertex
takes the sum a mesh's does — the sun's two lights and the effects' in reach — over the list in
force at its first draw. A lump is drawn inside its manager's draw, which an agent's mesh makes
after its own nodes and after its one gather for the draw (`AniMesh.dll:0x10014dd0`), so it is
lit with **its owner's lights** (*derived*): without the sun's two inside a building, by the rule
in [lights](lights.md#what-a-light-does-to-a-surface). That the `+0x48` and `+0x4c` builds fall off as `+0xc4` and `+0xc8` do is *inferred*, from
the record fields they read (the range `+0x30`, the position `+0x18`); they are not read through.

**Its normals are its table's vertices made unit**, so it is lit as a rounded stone and not as
flat facets — *read*. The static initialisers that fill the six shapes' tables give each vertex a
normal of three signed bytes, and every one of the **60** is the undisplaced table vertex put
through `g_FastProc`'s `+0x34` and packed × 127 (`Effect.dll:0x1001e834`): 56 inline — the tetrahedron's
4 at `0x10009d10`, the octahedron's 6 at `0x1000a010`, the cube's 8 at `0x1000a440`, the
icosahedron's and the rod's 12 each at `0x1000aa90` and `0x1000b070`, and the plate's first 14 at
`0x1000b7e0`, packed by `0x1000cc70` where they are not packed in place — and the plate's last
four through `0x1000d2f0`, which does the same. The displacement each vertex takes as the lump is
made does not touch them. So a corner's light is the light on the direction from the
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

#### In openparkan and in a recording

**What openparkan draws.** Each corner of a lump is lit once, the first frame it is drawn, by that
arithmetic — the sun's two lights on the material's diffuse, the first leaving a highlight on its
specular; every point light that lights everything, by its cosine and its falloff at the corner;
the ambient added, the scene colour a floor under the sum, the knee, and what passes 1 spilled
into the specular — and keeps those colours until its instance ends. A node's explosion keeps its object (`fx::Exploded`, the hero's or a target's), and its
lumps take that object's owner-only lights beside those that light everything, and neither of the
sun's two where the object stands on an interior node (`Play::sunless`). A round's lumps take the
lights that light everything alone, as its other owner-only lights light nothing here; and a light
is taken by its reach at the corner, where the game's gather takes one whose sphere meets the
owner's ([engine/README.md](../../../engine/STAND-INS.md#read-since-the-stand-in-was-written)).

*Seen*: "Let's Play - Parkan: Iron Strategy, Part 8" (Q5lESz4E-dw), 3:45.2–3:45.6, where a
blast throws stones against the sky at 4K: a solid faceted lump with a material on it, its
outline changing between each pair of frames 0.1 s apart as it turns, among half a dozen small
dark three-sided chips, none of them a quad and none fading. **That settles the geometry and
the spin and not the fade**: which of the 923 that blast was is not established, and if it is one
of the 42 blocks that hold their fade at 1, it would look the same with the fade read. The read
above is what says the fade is not.

## Half spheres and glows

### Type 9 is a half sphere

Status: *read*, *measured* and *seen*.

A type-9 block is type 3 with one more step in its update (vtable `Effect.dll:0x1001e700`, slot 3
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
([07-objects](../../07-objects/evidence/materials.md#how-a-material-reaches-the-device)):
**it is drawn from both sides**.

**Its texture is laid on one of two ways.** With bit `0x8000000` — a block whose +204
is 0 — each vertex takes (u, v) = ((x + 1) / 2, (y + 1) / 2) (`0x100275ff`,
`0x10027959`): the texture is the dome **seen down its pole**, its middle on the pole
and its inscribed circle on the rim. Without it every piece takes the whole texture, a
quad's own (u, v) on each quad and (0.5, 0.99), (0, 0), (0.99, 0) on each triangle
(`0x10028bbe`, `0x10028ce2`).

**So the pole is the sprite's z, which its mode sets**
([sprites](sprites.md#a-sprites-mode)): the direction channel in mode 2,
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
([13-control](../../13-control/evidence.md#a-frame-about-one-direction)): the
first block's pole hangs **down** 0.3 × 8.98 × 0.75 = 2.02 m and the second's stands
**up** 2.02 m, and their shared rim is level, 0.4 × 8.98 × 0.75 = 2.69 m out. A ball
5.4 m across and 4.0 m high, 30.8 m over the generator, its `laser_y_hit` star laid on
each half down the pole, so it is brightest at its top and bottom.

**The construction sphere.** `B_Sphere_Main`'s four blocks are two such pairs of
`NE_Shield3`, shape 1 (16 × 6), mode 2, on directions (1, 0, 0) and (−1, 0, 0) of a
frame whose first axis is the world's z and whose axes are the sphere's radius long
([32-builder](../../32-builder/evidence.md#what-the-buildings-controller-does-with-the-codes)):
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
- **The construction dome is tiled.** Part 6, 33:32 and 32:00, and "training mission 3
  The field base" (DW8XuX10y0U), 235.5 s: an opaque blue dome whose facets each show
  the whole cell texture, cyan veins round dark blue cells.

The level in the code's top two bits is the instance's
([An instance's level](#an-instances-level)): a dome is at its finest while its effect stands 70 pixels or
more on the screen, or 120 on a building.

### Type 4 is a glow sized by the eye's distance

Status: *read*, and *seen*.

A type-4 block is type 3 with its own update (vtable `0x1001e754`, slot 3 `0x100109b0`), and
its constructor (`0x100108c0`) keeps one more value: **1 ÷ the block's +200** at `+0x100`
(`0x100108d9`). The update takes the context's eye — which is in the instance's own space
([sprites](sprites.md#a-sprite-is-drawn-through-its-frame)) — and its length, the eye's distance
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
axis ([13-control](../../13-control/evidence.md#a-frame-about-one-direction)). C03
M02's generator ball hangs on `Sign_Type1`, whose direction is 8.98 long, so its glow's size
9 × the effect's 0.75 scale would be 60.6 m wide. **The effect's scale is in the instance's
matrix** (`Effect.dll:0x10007c90`), so it divides the eye's distance as the direction's
length does: from 80 m the eye is 80 ÷ (8.98 × 0.75) = 11.9 units off and the glow 0.41 of
them, 2.8 m. *Seen* in "Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw, 64:50) and
Part 6.5 (9SBZOCWv_vE, briefing time 8.5 s): a small bright spot at the middle of the gold
ball between the generator's horns
([above](#type-9-is-a-half-sphere)).

## The picture a particle shows

### A phase is where its material's animation stands

Status: *read*, and *measured*.

Every drawing emitter keeps a **phase** beside its channels, and the phase is not a
second clock: it is the position in its **material's own animation track** that the
sprite draws at.

The draw takes the phase's **fractional part** (`0x10010817` for a sprite,
`0x10002f96` for a bolt) and hands it, with the material id, to the material
manager's `GetMaterialPhase` — **vtable slot 5, `World3D.dll:0x10003680`**, the
fetch [07-objects](../../07-objects/evidence/camouflage.md#who-picks-an-object-meshs-material-track)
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
([07-objects](../../07-objects/evidence/materials.md#the-start-stamp-is-the-objects-load)).
The draw asks for **track 0** (`Effect.dll:0x10009989`). What the fetch hands back is
key *i*'s texture and cell, whole, with the masked colours glided toward the next
key's ([How an effect sprite is coloured](sprites.md#how-an-effect-sprite-is-coloured)).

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

## What is left out at a distance

### An instance's level

Status: *read*, and *measured*.

#### The level is worked out at each draw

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

#### The sphere it is cut from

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
250.3 m on a unit frame, and 751 on the C03 M01 volcano that is placed at 3, since a frame of
control points [carries the placed scale](sprites.md#a-sprite-is-drawn-through-its-frame): that one
keeps every puff to 6475 m, where a unit frame's would to 2157. An instance whose sphere has no radius is not drawn
at all (`0x10007df3`), and one outside any of the shade's six planes is not
either (`0x10007e2f`). That costs an effect of lights alone nothing: its emitters are
updated by the manager's tick, not by the draw
([sprites](sprites.md#which-draw-reaches-a-units-own-manager)).

#### The size in pixels

**The size the level is cut from is in pixels.** The shade takes the viewport's
width from the camera (slot 4, right less left) and the eye from its matrix
(slot 37). With the eye inside the sphere the size is that whole width; outside
it is

```
size = pixels per radian × atan2(r, sqrt(d² − r²))
```

(`0x100480d9`–`0x10048146`) — the angle the sphere's radius subtends, times
camera slot 27, the viewport's width over its field of view
([10-sky](../../10-sky/evidence/day.md#the-sun-and-the-moon-are-drawn)).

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
  under `REFLECTION_SHIFTED` ([03-terrain](../../03-terrain/evidence/water.md#the-reflection-camera));
- **the field** is the view's own: 1.0 from its constructor (`0x100814c3`), the value its
  camera part hands it — 1.3 by the hero's camera part's numbers
  ([30-turrets](../../30-turrets/evidence.md#a-turret-is-a-turret-a-radar-a-camera-and-a-deflector)) — and what
  the zoom steps it to through view slot 10 (`0x10081f60`), down to 0.2
  ([30-turrets](../../30-turrets/evidence.md#the-zoom)). The reflection camera starts at 1.7
  (`Terrain.dll:0x1001ffd7`), which its draw replaces with the scene camera's.

So the level follows the **resolution and the zoom**: through the hero's 1.3 a 1024-pixel
view has 788 pixels to the radian and a 640-pixel one 492, and zoomed to 0.2 every effect
stands 6.5 times the pixels it did.

**The water's mirror cuts levels of its own** (*read*, 2026-12-17): it draws the landscape's manager with no class asked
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
([03-terrain](../../03-terrain/evidence/water.md#what-the-mirror-draws)).

#### The thresholds

**Two arms, by the owner's class** (`0x10048174`, the table at `0x10048291`):

| owner's class | the size is scaled by | not drawn | 3 | 2 | 1 | else |
|---|---|---|---|---|---|---|
| 1, 2, 4, 7, 9, 10 — the landscape, a unit, a round, scenery | `RobotDetail`, 1.0, and only under 70 | under **4** (before scaling) | under **8** | under **30** | under **70** | 0 — or 1 where `RobotBestLOD` is 0 |
| 3 — a building | `BuildingDetail`, 1.0 | under **10** | under **40** | under **80** | under **120** | 0 |
| 5, 6, 8, and anything over 10 | — | | | | | the answer is **not written**: the routine returns its local as it found it (`0x10048288`) |

The three settings are `Terrain.dll`'s own page, entries 7, 8 and 14, as compiled
— no `shade.cfg` ships
([10-sky](../../10-sky/evidence/colour-and-fog.md#the-render-settings)) — which the shade copies to its
`+0x1648`, `+0x1644` and `+0x164c` (`0x10046cd6`–`0x10046d32`). No effect
manager's owner answers 5, 6 or 8: every agent is 4, 9, 2 or 10 or takes its
owner's 3. **The atmosphere is 7**: it hands itself to `CreateFxManager` as the owner, the
last of the three words (`Terrain.dll:0x1006f091`–`0x1006f09c`, kept at `Effect.dll:0x100140d1`),
and its slot 11 is `return 7` (`Terrain.dll:0x1006faa0`,
[35-hud](../../35-hud/evidence/target-panel.md#the-sky-is-the-one-object-of-kind-7)). The table's seventh entry is
the robots' (`0x10048291`, `0x1004817b`), so **the lightning takes the robots' thresholds**.

#### What the level gates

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
([running](running.md#which-effects-run-the-settings-switch)). At the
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

#### How far that is

At 1024 pixels across a field of 1.7, 602 to the radian; through the
hero's 1.3 every distance below is 1.31 times as far, and zoomed to 0.2 6.5 times that. A sphere
of 5 m on a robot is whole
within 43 m, at level 1 to 100 m, 2 to 376 m, 3 to 752 m and gone past that; on a
building it is whole within 25 m, at 1 to 38 m, 2 to 75 m, 3 to 301 m and gone
past that. Through the hero's 1.3 those are 56, 131, 493 and 985 m on a robot, and 33, 50, 98
and 394 on a building (*derived*). A chimney's smoke is far larger: `smoke_fr_02`'s block answers
124.6 m and its frame's axes are 2.6 long, 324 m, which on a building's arm
stays whole to 1640 m and loses its first third of puffs only from there.
`tree_light_33a`'s 250 m on a unit frame keeps its smoke whole to 2160 m, and the volcano placed at
3 three times as far. So on the
shipped maps it is the small effects that thin and go — a lamp, a muzzle's
smoke, a walker's dust — and the plumes stay whole.

## Smoke and fire that stand still

### A still effect's particles turn about

Status: *read*, *measured* and *seen*.

A stream's particle lies along the way its effect went, and one whose effect stands still along the
frame's first axis ([beams](beams.md#where-a-puff-goes-and-which-way-it-lies)). It does so only by turns, and
on a few plants a particle now and then **stands straight up**. That is the flame of `s_tree_34` in C03
M03's briefing, which leaps over its ridge for four seconds and burns flat before and after.

#### The step goes by the axis that stood in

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
  and [two recordings show it](#the-construction-rays-clouds-go-up-one-at-a-time).
- **The last way home is along one coordinate.** The stamped place is three singles, and they do not step
  alike: 0.00012 m between neighbours at 1241.7 and 1870.3, 0.0000076 at 98.7. The remainder shrinks by the
  same share on each, so the coordinate that began with the most steps is the last to come home, and the
  particle that leaves then lies along it. On a level first axis that is x or y. On a leaning one it can be
  the height: where the axis's z over the step of singles at the plant's height is more than its x and its
  y over theirs. *Measured* over the campaign's plants and stones, that is so of **5** of 349 streams, and
  all five are `tree_light_34`, three in C03 M04 and two in C03 M03.
- **How often it happens hangs on the clock.** The clock is whole milliseconds, by steps of 1, 2, 4, 8 or
  more as the machine has been on
  ([running](running.md#the-clock-is-the-machines-uptime-in-a-single)), and the stamp a single to
  which 0.08 is added each time. Between 2 and 32 s each addition loses 0.076 µs, so by 20 s the stamp
  stands 17 µs behind the millisecond and by 28 s 25. A particle due on a millisecond that has a pass in it
  leaves that much late, and the remainder shrinks in one step to 0.0002 of itself. On this plant, whose
  first axis is 3 long and starts it off with 1695, 984 and 2442 steps of its three singles, that is 0.4,
  0.2 and 0.6 of a step: nothing, nothing and one. **So for some eight seconds, and only then, every third
  particle can be an upright one**, if a pass falls on each one's own step of the clock. Before, the remainder is gone at once; after 32 s the stamp gains 1.8 µs
  an addition and sweeps the whole millisecond, and one comes now and then.

#### The clock's step decides how many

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

#### The recording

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
([running](running.md#the-clock-is-the-machines-uptime-in-a-single)).

On a clock that tells every millisecond a pass every 16.7 ms would give one upright particle or none, one
every 8.3 ms three, and one every 1 to 4 ms five to twelve; a machine on for a day has no such clock
([21-briefing](../../21-briefing/evidence.md#against-the-recording), "The game's own clock"). Nothing paces a
briefing otherwise: the mission loop runs one takt a pass in both (`iron3d.dll:0x1005ea69`).

**Both controls hold**:

- *The plant in play.* At 8 ms the recurrence says one in 40 to 100 from half a minute on. In 5:30.5
  to 5:37.0 of the same recording, 81 emissions of the same flame, **two** throw such a patch over it, at
  5:33.08 and 5:33.57, six emissions apart: one in 40.
- *The same kind of flame, on `s_tree_48`.* None at the shot's age, 28.8 to 31.2 s, whatever the clock's step.
  The shape of its glow is
  the read's ([history](../history.md), the question on `tree_light_34`). Frame by frame it says little:
  over the 155 of 1:03.1–1:05.7 of Part 8, four change by more than 2.2 times the median, each a lobe at
  the glow's edge and none a column, and the glow is bright enough to hide one.

**openparkan** keeps a stamped place in each stream and steps it as read, on the singles the game has, once a
tick, as a pass does, in a briefing and in play alike. Its machine is one just switched on, so the shot burns
flat; with `--uptime 24` nine of 47 stand up in it.

### The construction ray's clouds go up one at a time

Status: *read*, *measured* and *seen*.

`B_Sphere_Start` and `B_Sphere_Start_BT` hold the same ninth block: from 1.2 to 4.0 s of the ray a cloud 30
to 50 m across every 0.08 s, 34 in all, each going 100 m along its first axis in 0.64 s and fading as it goes.
The frame's first axis is the world's height, as long as the construction sphere's radius
(`Control.dll:0x10002e72`–`0x10002f8a`, [32-builder](../../32-builder/evidence.md#the-construction-sphere)).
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

**Two recordings show it** (*seen*, and *measured* 2026-12-24). What the read makes of them, and
what an unbroken column of all 34 would look like, were written down before a frame was looked at. `build_ray.wav`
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
([running](running.md#the-clock-is-the-machines-uptime-in-a-single)). That the ring holds eight too is chance: Mission 03's five span 29 emissions, not 32.

**openparkan** updates a stream once a tick, and sends up five or six, the first three on Mission 03 where the recording has them.

## Chance

### The generator

Status: *read*, and *measured*.

Every random number `Effect.dll` draws comes from one routine, `0x10002220`, and it
is not a library `rand`. **It is the engine's house generator**, the same pair of
16-bit words that two other modules draw from — `Control.dll`'s animation jitter
over the state at `0x10042230`
([24-motion](../../24-motion/evidence/states.md#the-jitter-draws-from-a-pair-of-16-bit-words))
and the patroller's draw over `Behavior.dll:0x10066bfc`
([31-packages](../../31-packages/evidence/tasks.md#the-loop-of-points-0x1002dd90)) — but here it is
a *routine*, where they have it inlined. It takes a pointer to a 32-bit state in `ecx`, reads
it as two 16-bit halves, and steps

```
lo = (lo << 1) ^ hi
hi = (hi >> 1) ^ lo
```

returning the new `hi`. That is the `rand16` every caller scales: `0x10002680` is
the convenience wrapper — `rand16 × v / 65536 − v / 2`, a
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
and those stubs are exactly the module's thirteen call sites of the clock import
(`0x10002660` and its twelve twins).
**No instruction in `.text` calls any of them**: a sweep for each stub's address
over every immediate in the module returns nothing, and the address appears once
apiece in a `.data` table at `0x10020058` and on that lists the module's functions
in address order. They are **static initialisers**, as is the seeding of `Control.dll`'s
twin of this generator, which is at
`0x10006330` writing its whole dword from `ngiGetClocks`
([24-motion](../../24-motion/evidence/states.md#the-jitter-draws-from-a-pair-of-16-bit-words)) —
and if they did not run, the consequence is the one that page names: every state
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
