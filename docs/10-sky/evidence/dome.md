# Evidence: the sky dome

What [dome.md](../dome.md) rests on, under the same headings. Addresses with no
module are `Terrain.dll`'s, but in a passage about another module they are that
module's.

## The dome

Status: *read*.

The atmosphere builds the sky from a parameter block (`0x1006f1ba`): 10000,
π/4, 1.0, 16, 5, and a flag from the file's last `int32`. The sky copies the
six words to `+0x548` (`0x1007824a`) and reads four of them; the 16 is
replaced by `AtmSkyDetail`, and **nothing reads the flag** — the other
functions that touch offset `0x55c` in `Terrain.dll` belong to larger
objects and read `+0x560` and `+0x564` beside it.

**The shape** (`0x100787f0`) is a spherical cap.

| | value |
|---|---|
| height | *W* = 10000 |
| cap angle | *A* = π/4 |
| sphere radius | *R* = *W* ÷ (2 sin²(*A*/2)) = 34142.1 |
| rings | 5 |
| segments | 2 to the power of the `AtmSkyDetail` setting (`0x1007ac8f`); 16 at the default 4 |

The vertices:

- vertex 0 is the apex, at *z* = *W*;
- ring *r* of segment *j* sits at θ = *r*/5 · *A* and φ = *j* · 2π/segments,
  at (*R* sinθ sinφ, *R* sinθ cosφ, *R* cosθ + *W* − *R*);
- the rim, ring 5, is at *z* = 0 with a radius of 24142.

**Where it is drawn.** The dome is drawn at the camera's position
(`0x1007a17d`), so its rim lies at eye height.

**Its colours** (`0x1007ac60`):

- the apex and ring 1 take property 12;
- rings 2, 3 and 4 take the three compass groups, from the top down;
- within a ring, quadrant *k* runs from group[*k*] to group[*k* + 1], a
  segment at a time;
- the rim takes the fog colour every takt.

How the sky is drawn past the world's far plane is under
[The sky is drawn behind the world](#the-sky-is-drawn-behind-the-world).

## The layers, from the back to the front

### The three layers and their texture coordinates

Status: *read*.

The cap builder (`0x100787f0`) lays out, per vertex, one position array
(`+0x34`, 12 bytes), one colour array (`+0x38`, 4) and one **normal** array
(`+0x3c`, 4: the unit vector out from the sphere's centre as three signed
bytes at 127, `0x10078c39`–`0x10078edd` — (0, 0, 1) at the apex) — and then
**three** eight-byte arrays, `+0x40`, `+0x44` and `+0x48`. They are texture coordinates,
and all three are the same thing: the vertex **projected straight down on to
the horizontal plane, in radii**, times one constant each
(`0x10078f2f`, `0x10078fa9`, `0x10079023`):

```
u = x / R * K     v = y / R * K
```

| array | *K* | drawn by |
|---|---:|---|
| `+0x48` | 1 | the nebula |
| `+0x44` | 3 | the clouds |
| `+0x40` | 15 | the stars, as the nebula's second texture ([below](#the-stars-ride-the-nebulas-draw)) |

The rim is at *R* sin(π/4), so a set reaches 0.707 *K* at the horizon: the
nebula never leaves one tile of its sheet and the clouds cross three.

**Which layer takes which** falls out of the vertex-stream blocks the draws
name. The builder fills four of them, each a run of `{pointer, stride}` pairs
(`0x100792fc` onwards):

| block | position | normal | colour | specular | texture coordinates |
|---|---|---|---|---|---|
| `+0xd4` | `+0x34` | none | `+0x38`, per vertex | `0xff000000` | none |
| `+0x74` | `+0x34` | none | a constant white | `0xff000000` | `+0x40`, *K* 15 |
| `+0x134` | `+0x34` | `+0x3c`, per vertex | none | none | `+0x44`, *K* 3 |
| `+0x194` | `+0x34` | none | a constant white | `0xff000000` | `+0x48`, *K* 1 |

A block's pairs are, in order, the position, the normal (`+8`), the diffuse
colour (`+0x10`), the specular colour (`+0x18`) and the two texture stages'
coordinates (`+0x20`, `+0x28`), which is how the shade reads them
(`0x1004e743`–`0x1004e781`). So `+0x3c` is the clouds' normals and not their
colours: it sits in the **normal** place of its block
(`0x100794ac`–`0x100794bb`, pointer at `+0x13c`, stride 4), and the block has
no colour stream at all — the shade makes one for it. The constant white is
the sky's `+0x6c` (`0x100792f5`) and the constant specular its `+0x5c`
(`0x100792bc`), each handed over with a stride of 0.

The sky's four draws, in the order it queues them:

| draw | material | from | matrix | vertices |
|---|---|---|---|---|
| `0x1007a37a` | `+0x484` | — | fixed | a four-vertex quad, `+0x1f4` |
| `0x1007a408` | `+0x384` | **slot 0**, the nebula | at the camera | `+0x194`, *K* 1 |
| `0x1007a49e` | `+0x404` | — | at the camera | `+0xd4`, no texture |
| `0x1007ab51` | `+0x304` | **slot 2**, the clouds | 5000 below | `+0x134`, *K* 3 |

The material blocks are filled from `sky.wea` by index, each a copy into its
own 0x80-byte block: index 1 to `+0x284` (`0x1007828c`), index 2 to `+0x304`
(`0x1007838e`), index 0 to `+0x384` (`0x10078496`). `+0x404` and `+0x484` take
no slot: their texture fields are zeroed and only their blend modes asked for,
of `CShade`'s translate table at index 1 and index 0 (`0x100785a2`,
`0x100785f5`: blend modes, not texture handles), so those two draws are untextured — the vertex-colour dome, blended
on its alpha, and an opaque quad over the viewport.

So **the nebula is drawn first and the coloured dome over it**, which is what
makes the dome's alpha matter.

### The dome's alpha shows the nebula through

Status: *read*, and *measured*.

The colour slots are BGRA, and their alpha is not padding. *Measured* over all
656 shipped keyframes: the apex is **alpha 0 on 355** of them and the four
horizon colours are **255 on 2594 of their 2624**. The control is in the same
read — slot 20, the scene colour, is 255 on all 656.

Read against a mission's clock it is a day. `CAMPAIGN.00/Mission.01`:

| clock | apex | ring 2 | ring 3 | horizon |
|---|---:|---:|---:|---:|
| 00:00 | 0 | 0 | 120 | 255 |
| 01:30 | 45 | 0 | 140 | 255 |
| 03:40 – 11:00 | 255 | 255 | 255 | 255 |
| 13:15 | 45 | 70 | 230 | 255 |
| 15:00 | 0 | 0 | 120 | 255 |

— clear overhead at night, solid by day, and solid at the rim throughout.
That is a nebula that comes out after dark and is washed out at noon, which is
what the four `ENV_NEBULA_*` sheets are for; and the four are **256-pixel
`RGB565` images with no alpha at all** (*measured*), so the layer under the
dome is a backdrop, not a wash. `CAMPAIGN.01/Mission.01` keeps its apex at 0
on every one of its five keyframes, so its nebula is up the whole mission.

### The stars ride the nebula's draw

Status: *read*.

Slot 1 is `ENV_STARS` on all 29 missions, its material is copied into the
sky's `+0x284`, and the cap carries a third set of texture coordinates at
*K* 15 in the block at `+0x74`. **The
nebula's draw carries both**, as its second texture and its second set of
coordinates, on a device with render phase 4. The constructor asks the render
device for that phase (render slot 31 with 4, `0x1007861e`–`0x10078633`) and
keeps the answer at `+0x540` (`0x10078639`); nothing else writes the field.
Where it is set, the cap's builder gives the nebula's material block `+0x384`
the stars' texture and cell as its second ones — `+0x3d0` from the stars'
block's `+0x2cc`, `+0x3d8` from its `+0x2d4` — and phase 4 in its phase word
`+0x3dc`, and the nebula's vertex stream the *K* 15 set in its second slot,
`+0x1bc` from `+0x94` (`0x100795e4`–`0x10079657`). The layout is the block's
own: the gradient's, `+0x404`, is zeroed at `+0x44c`, `+0x450` and `+0x45c`,
its two textures and its phase (`0x1007857e`–`0x10078598`). Phase 4 is
lerp(texture 0, texture 1, texture 1's alpha) × the vertex colour
([05-engine.md](../../05-engine.md#the-render-phase-table)): its record takes stage
1's colour as `BLENDTEXTUREALPHA` of the stage's own texture over the current,
and stage 2's alpha as the vertex's. So wherever `STAR0.0`'s alpha is not 0 a
star stands over the nebula, fifteen tiles of them to the cap's radius, and the
gradient hides them by day as it hides the nebula
([The dome's alpha](#the-domes-alpha-shows-the-nebula-through)).

A search for the block's `+0x284` as an immediate finds it at its setup alone,
where the other two blocks are found at their setup and their draw, and is no
evidence that the stars go undrawn: the draw names their texture through the
nebula's block, at `+0x2cc`, which the search cannot see. The read agrees with what `World3D.dll` makes of
the material: its directory bit 0, which `ENV_STARS` alone carries, loads
`STAR0.0` with flag `0x200000`, and that creates its surface for **texture stage
1** ([02-texm.md](../../02-texm.md#load-flag-0x200000-is-the-texture-stage)),
the stage phase 4 binds the second texture to. `AtmStarsOn` is still one of the
four settings [nothing reads](colour-and-fog.md#nobody-reads-forceswfog), while
`AtmCloudsOn` gates the cloud draw (`0x1007a4cb`), `AtmSkyDetail` the segment
count (`0x1007ac8f`) and `LensFlareOn` the flare (`0x1007d521`): what draws the
stars is the device's phase, not the setting.

`STAR0.0` is 256 pixels square, `ARGB8888`, alpha 0 on 65441 of its 65536
pixels, a sparse star field. openparkan draws it so, over the nebula by its own
alpha. *Not seen*: no recording looks high enough into a night sky to show a
star, and near the horizon fifteen tiles to the radius shrink one below a pixel;
over C01 M01's prologue they move the frame by less than a level.

### What each sky material blends with

Status: *measured*.

Every `sky.wea` slot of all 29 missions, through `Material.lib`:

| slot | material | texture | cell | blend |
|---:|---|---|---|---|
| 0 | `ENV_NEBULA_*` | `NEBULA_0..3.0` | whole | 4, `SRCALPHA`/`INVSRCALPHA` |
| 1 | `ENV_STARS` | `STAR0.0` | whole | 4 |
| 2 | `ENV_CLOUDS*` | `S_03/05/06.0`, `TOK51.0` | whole | 4 |
| 3 | `ENV_SUN*` | `SUN*.0` | 0, 3, 4 or whole | 4 |
| 4 | `ENV_MOON*`, `ENV_SUN*` | `SUN.0`, `SUN3.0`, `SUN4.0` | 2, 3, 4, 5 | 4 |
| 5 | `ENV_FLARE_00` | `SUN.0` | **1** | **2, `SRCALPHA`/`ONE`** |
| 6 | `ENV_FLARE_01` | `SUN.0` | **3** | **2** |
| 7 | `SNOWFLAKE`, `DUST_ADD` | `EFFECT6.0`, `DUST.0` | 20, 0 | 4, 2 |
| 8 | `RAIN_DROP` | `EFFECT6.0` | 21 | 4 |

So the sky blends on alpha everywhere but the flare, which is added. `ENV_STARS`
is the one material in the game with **bit 0** of the flags byte set. It does not
change the mode: it puts the texture on stage 1, which is where the nebula's draw
takes the stars from ([above](#the-stars-ride-the-nebulas-draw)).

## How the colours change through the day

### How a keyframe reaches the sky

Each takt, the atmosphere works through three steps:

1. It interpolates the two keyframes around the clock for each object's type
   (`CAtmData`, `0x1006a970`). Colours are lerped channel by channel, floats
   linearly.
2. It hands the values to the object as numbered properties (`0x10070a20`).
3. The object stores them. Its property interface is the one at object `+4`
   (`QueryInterface` 7); the sky's setter is `0x1007bd70`, the sun's
   `0x1007ef10`. Their field offsets are relative to that interface, so the
   object's own are four more.

Following the file's slots through the reader (`0x10066230`), the record
filler (`0x100692d0`) and the sky case (`0x1006b2bc`) gives:

| property | file slots | what the sky does with it |
|---|---|---|
| 0–3 | 2, 3, 1, 4 | the **horizon**: ring 4 of the dome, and the fog colour |
| 4–7 | 7, 10, 8, 9 | ring 3 |
| 8–11 | 11, 14, 12, 13 | ring 2 |
| 12 | 15 | the apex and ring 1 |
| 13 | 5 (float) | fog start ÷ 700 |
| 14 | 6 (float) | fog end ÷ 700 |
| 15 | 18 | the **cloud layer's colour** ([below](#what-colours-the-clouds)) |
| 16 | 20 | the **scene colour** ([colour-and-fog](colour-and-fog.md#the-scene-colour-is-a-floor-under-every-lit-vertex)) |

Each group of four is a compass: property *k* belongs to the dome segment at
*k* × 90° from +y towards +x.

**Two slots go nowhere.** The record filler copies no field from the runtime
keyframe's `+0x2c`, so **slot 0** never leaves the reader; across the 656
keyframes it holds 18 distinct values that look like heap addresses
(`0x09ab0b57`, `0x0043d7e0`), editor memory saved by accident (*measured*).
**Slot 16** is copied to the record's `+0x50`, and no case of the
interpolation reads that field.

## The clouds

### What colours the clouds

Status: *read*, and *measured*.

**The clouds' colour.** Only with `AtmCloudsOn` (`0x1007a4cb`), the sky puts
property 15's R, G and B ÷ 255 at `+0x308`..`+0x310` and zeroes
`+0x318`..`+0x320` (`0x1007a4de`–`0x1007a5b3`), then queues the cloud layer
with `+0x304` as its material block (`0x1007ab51`). The draw item keeps that
block at `+0x70`: its `+4` is the diffuse colour and its `+0x14` the material's
**ambient** colour. So the clouds' material is slot 18 in diffuse and nothing
in ambient, and the layer is lit: what a vertex of it shows is in
[The clouds are lit](#the-clouds-are-lit-and-fogged-on-a-range-of-their-own).
The slot's alpha is not read; the block's ambient alpha stays the entry's.
*Measured*: on 24 of the 27 files whose light varies, slot
18 is at its brightest where the light is — `#f0f5ff` at Mission 01's
brightest keyframe, `#ac2800` as its sun rises. Control: slot 16, 6.

**The clouds** use the same cap with its origin 5000 below the camera
(`0x1007a08e`), and carry their own fog, from 5000 to 11380.7 (`0x1007a5d4`), which the next
section has.

### The clouds are lit, and fogged on a range of their own

Status: *read*, and *measured*.

The cloud layer is the one sky draw filed **lit** — item flags `0x14`
(`0x1007aaf1`) — so it goes through the shade like a mesh
([The lit colour is the game's own](colour-and-fog.md#the-lit-colour-is-the-games-own)):

- its **material** is `sky.wea`'s slot 2 with the diffuse overwritten by the
  keyframe's cloud colour and the ambient zeroed (`0x1007a4de`–`0x1007a5b3`).
  The ambient alpha is the entry's own, and *measured* it is 1.0 on all three
  cloud materials the 29 missions name (`ENV_CLOUDS` on 12, `ENV_CLOUDS_2` on
  10, `ENV_CLOUDS_4` on 6; the 29th names `TOK51`, a 16-pixel texture whose
  alpha is 0 throughout, which is no clouds at all);
- its **normals** are the cap's own, out of the sphere and so upward. A vertex
  takes whichever of the sun object's two lights comes down at it — the main
  one while the body is above the horizon, the second while it is below — on
  the cloud colour, and the scene colour is the floor under that;
- its **lights** are whatever list the shade last gathered: the item is
  filed with the list the shade hands out (`0x1002863d`, slot 24), and the
  sky's draws are filed after the world's (`CCamera::Render` asks the world
  first, `0x1008477e`, and the queue's second drawable with pass flags
  `0x1000` after it, `0x100847e8`). That list is the last drawn object's or
  cell's, with the sun's two lights in it; *which* object's it is, and so
  which point lights ride along, is **not read** — and *measured*, it does
  not matter to what is drawn. The lighter passes over a vertex past a
  light's range (`Ngi32.dll:0x100165bb`), and the cap's nearest vertices stand
  5000 over the eye, the apex, and 4580 over it 5341 out, the first ring.
  Of the 618 light blocks the largest range is 300 (`r_lightray_w`) and no
  other block's passes 162.5 with its header's scale; an instance's frame
  stretches it, and of the lights standing on C03 M02 at briefing time 61.8 s
  the largest comes to 214, `mineglow`'s 7 through a drill frame 30.6 long.
  **Only the lightning's comes near**: `env_lightning`'s 100 ± 5
  through a bolt frame 40 wide is 4000 ± 200 as the flash starts, on a light
  standing 300 over the ground it strikes
  ([Lightning](weather.md#lightning)). That reaches the apex
  only from ground 500 above the eye at the eye's own place, where the eye
  could not be, and a first-ring vertex only from a strike 5341 away on
  ground more than 80 above the eye, and there it gives the square of what is
  left of its range: under a hundredth of its colour for 300 of relief. The
  clouds' material has no specular either, power 0 on all three, so no
  highlight reaches them;
- its **fog** is its own record's: from 5000 — the dome's height less the
  drop, `0x10077c43` — to a third of the sphere's radius, 11380.7
  (`0x10077c73`), toward the frame's fog colour, the horizon ahead. The
  distances are from the eye, which stands 5000 over the cap's origin:

| vertex | distance | fog keeps |
|---|---:|---:|
| apex | 5000 | 1 |
| ring 1, 40.6° up | 7035 | 0.77 |
| ring 2, 17.5° up | 11063 | 0.07 |
| ring 3, 4.7° up, and out | 15553 + | 0 |

  So the layer is itself overhead and **the horizon's own colour from the
  cap's third ring out to the rim**, and between the rings the device carries
  the two vertex colours across the face.

Its texture is blended on its own alpha, mode 4. *Measured*: `S_03.0`,
`S_05.0` and `S_06.0` are 256-pixel `ARGB4444`, so the alpha has 16 levels —
`S_05` is 0 on 66% of its texels and 35 of 255 in the mean, `S_06` is never 0
and 207 in the mean, a nearly solid sheet. A fogged vertex keeps its alpha,
so below the second ring a solid sheet **paints the fog colour over the
dome's gradient**, and the lower sky is one smooth colour.

*Seen*, with the frames converted by the video's own matrix. C02 M04's
briefing at 43.5 s ("Part 4", Qqs8_i9IeUU, 16:12.5) looks level, and its sky
is one green, (105, 169, 22), where the fog colour ahead is (107, 172, 25);
C03 M02's at 29 s ("Part 6", -yNnsqudMzw, 1:11.7) is one red, (158, 8, 21).
Lit and fogged so, openparkan's sky reads (107, 171, 24) and (161, 9, 22);
drawn unlit and unfogged, the control, the first shows yellow streaks with
stepped edges across that green and the second a grey-brown band.

## The layers drift

Status: *read*, and *measured*.

The coordinates the builder lays out are not the ones drawn. Every takt the
atmosphere hands each object the game time in milliseconds (`0x10070b21`–
`0x10070b3f`, the message's own time, pushed at `0x100702d8`), and the sky's
update — slot 3 of `CSky`'s vtable `0x1009c020`, `0x1007ac60` — writes all three
sets afresh, every vertex's (*K x* / *R* + *o*, *K y* / *R* + *o*), each with an
offset of its own (`0x1007b96a`–`0x1007bbab`):

| set | *K* | *o* | one tile every |
|---|---:|---|---:|
| the nebula's, `+0x48` | 1 | (Δ mod 300000) × 1/300000, on both coordinates (`0x1007aba0`, the factor at `0x1009bf28`) | **300 s** |
| the stars', `+0x40` | 15 | (Δ mod 100000) × 1/100000, on both (`0x1007abe0`, `0x1009bf2c`) | 100 s |
| the clouds', `+0x44` | 3 | (Δ mod 50000) × 1/50000, on the first alone (`0x1007ac20`, `0x1009bf30`) | 50 s |

Δ is that time less the sky's `+8` (`0x1007abaf`, `0x1007abef`, `0x1007ac2f`), a difference and a
remainder of whole numbers, so the slide does not coarsen as the computer stays on, and neither does the
day (`0x1007049a`), where a machine's steps do
([24-motion](../../24-motion/evidence/states.md#the-state-clock-is-a-single)). So the nebula
slides along the diagonal, a whole tile — the cap's radius, 34142 units — every
five minutes; the stars slide the same way, a fifteenth of that every 100 s; and
the clouds blow along +*x*, a third of it every 50 s.

**Where the slide starts is the machine's** (*read* 2026-12-18). Nothing writes the sky's `+8`.
`CAtmosphere`'s constructor makes the sky itself, through the five-way factory with a 1
(`0x1006f1ba`), and the sky's constructor (`0x10078180`) installs its two vtables at `+0` and
`+4` and writes `+0xc` on, never `+8`. Of `Terrain.dll`'s 1159 stores to `[reg + 8]`, none in
the sky's routines reaches the object: those in its constructor, its takt and its update fill
material blocks, vertex arrays and the stack (`0x100782ae`–`0x100784fc`, `0x1007a20d`–
`0x1007aacf`, `0x1007bd29`), and no slot of either vtable writes it, slot 2 of the first being a
bare `ret 4` (`0x10079720`) and the second's slots stubs and the property setter, whose 17 cases
store at `+0x500` and up and `+0x5c` (`0x1007bd70`). No block copy in the atmosphere's routines
lands on it. The control is the same search for `+0xc`, which returns the constructor's store
(`0x10078224`). The object comes from `operator new` (`0x1008dc40`), which for its 0x560 bytes,
over the small-block heap's 0x3f8, is `HeapAlloc` with no flags (`0x1008ea28`–`0x1008ea30`): the
field holds what the heap left there. And the time it is taken from is `World3D.dll`'s game
time, `timeGetTime` less the time spent paused (`0x10006c11`–`0x10006c44`), whose offset only a
network session's time message writes (`0x1000727c`, `0x10007507`) and whose setter,
`SetGameTime`, no module imports. So the layers' phase at any moment is the machine's uptime
less its pauses and less four bytes nobody wrote: no file and no mission sets it, and another
run shows another sky. The prologue's fit, next, is one run's phase.

**The prologue's nebula shows the slide** (*measured*). C01 M01's briefing
looks south over the stacks under `NEBULA_1.0` alone. A throwaway build wrote
each sky pixel's (*u*, *v*) in sixteen bits, and two more the gradient's
colour and alpha over a black and a white nebula; composed again with the
texture, they give the engine's own frame within 0.3 levels, the control. The
recording ("tricky tellus prologue and mission 1", GOg6Dy_K-F8, the briefing 4 s
behind it) fits the cap's (*u*, *v*) with **one offset added to both**: 0.130 at
35 s, 0.252 at 72 s, 0.258 at 73.5 s and 0.260 at 74.5 s, at 1.9 to 2.1 levels
over 16671 to 64537 sky pixels, where the cap as laid out stands 24.5 to 47.6
off. Searched free in both coordinates, the offset lands on the diagonal, (0.12,
0.12) at 35 s and (0.26, 0.26) at the other three. 300 s times it is the
briefing's time plus 3.5 to 4.0 s, the same at all four instants, as one run's
constant phase is: that run's, the machine's uptime less a field nobody writes,
as above, which stood a few seconds ahead of the briefing's camera there. A turn
of 19° to 23° at 0.85 to 0.90 of the radius fits worse, at 11.6 to 15.0: through
the thin arc of sky over the horizon a shift and a turn about the apex look
alike. openparkan slides the three sets on its
sky's clock, and its frame at 73.5 s stands 8.3 levels from the recording's over
the sky both hold (37.9 without the slide); the boxes (260–360, 118–132),
(600–760, 118–140) and (780–950, 118–140) read (169, 81, 174), (125, 43, 125)
and (92, 6, 59) against the recording's (168, 84, 171), (132, 46, 135) and (93,
7, 61), where the unslid cap put (141, 62, 147), (101, 10, 66) and (119, 32, 92).
What is left is a phase no file holds: openparkan starts the slide at its
sky's clock, the briefing's camera at 0, a stand-in that stays
([engine/README.md](../../../engine/STAND-INS.md#settled)); the recording's run stood 3.5 to
4.0 s further on, and another run would stand elsewhere.

## Behind everything, the colour of the fog

### The sky's first draw is a screen-wide quad

Status: *read*.

The draw at `0x1007a37a` is built from the viewport rectangle the view hands
back (`0x1007a1a6`): four corners at *z* = 1.0 written into the sky's own
`+0x254`, `+0x260`, `+0x26c` and `+0x278`, six indices, the vertex format at
`0x100a3800`, item flags `0xc` — pre-transformed vertices, the depth test and
the depth write both off. It is filed into group 1 layer 0 like the rest of the
sky and, being filed first, is drawn first within that pass.

**It paints the fog colour** — *read*, and *seen*. The colour is in its vertex
stream, not its material. The quad's stream block is the sky's `+0x1f4`,
filled with the other four (`0x10079661`–`0x10079708`): the positions at
`+0x254` with a stride of `0xc`, **the diffuse at the sky's `+0x70` with a
stride of 0** (`0x10079698`), the specular at `+0x5c`, the `0xff000000` the
unfogged layers share, and one pair of texture coordinates at `+0x64`. `+0x70`
has one writer, the sky's draw itself (`0x10079b3f`), three instructions after
it has made the same value the device's `FOGCOLOR` (`0x10079b33`): the
horizon's colour in the camera's heading, its alpha forced to 255
([Fog](colour-and-fog.md#fog)), after the infrared has had it where that is on. The item's
flags carry no `0x10`, so the shade never sees it and no material colour
reaches it: a pre-transformed item is drawn in the diffuse it brings
(`0x10030043` → `0x1002f2c0`).

Its material block, the sky's `+0x484`, gives it what is left. The only fields
anything writes in it are `+0x20` (1.0, the ambient alpha, `0x10078614`),
`+0x48` and `+0x4c` (both 0, so no texture), `+0x58` (0) and `+0x5c`, the blend
mode: `CShade`'s slot 3 asked with `edx` 0 (`0x100785f5`), index 0 of its
translate table, **mode 0, opaque** — where the gradient's block beside it asks
with 1 and gets `SRCALPHA`/`INVSRCALPHA` (`0x100785a2`). That the block has no
colour written in it anywhere does not leave the quad the **scene colour**: a
block's colours never reach an unlit item, and the quad's is in its stream.

**It is all the clearing the frame gets** — *read*. `World3D.dll!stdRenderGame`
(`0x10013bd0`) opens a frame with the render device's slot 10 and `edx` 0
(`0x10013ca1`) and then its begin-scene (slot 12, `0x10013cac`), and slot 10
(`Ngi32.dll:0x10007ca0`) is one `IDirect3DDevice7::Clear` with flags **2**,
`D3DCLEAR_ZBUFFER`, a colour of 0 it does not use and z 1.0
(`0x10007d24`–`0x10007d32`). `CCamera::Render` calls the same slot after its
reflection draw. *Measured* over `Ngi32.dll`, the one module that holds the
device: three calls through `+0x28`, of which that one is the device's `Clear`
— the control, since the sweep does find it — and the other two are the
DirectDraw object's as it shuts down (`0x100049a6`) and the sound listener's
(`0x1000ca06`); and of its eleven calls through `+0x14`, three are a surface's
blit, two the frame's presentation with `DDBLT_WAIT` alone (`0x10006e1b`,
`0x10006f51`) and one a copy handed no effects block (`0x10008a58`), which a
colour fill needs. So **the colour buffer is never cleared**, and the quad —
opaque, over the whole viewport, first of the frame — is what stands where
nothing else is drawn. That is also why the one view that draws over a
finished frame has to skip it ([Which views have a sky](#which-views-have-a-sky)).

*Seen*, with the frames converted by the video's own matrix. C02 M04's briefing
at 43.5 s ("Part 4", Qqs8_i9IeUU, 16:12.5) looks down about 4° from a height
of 158, by its waypoints, so the dome's rim, at eye height, stands some 67
pixels above the middle of a 1400-pixel frame, and the far ground's edge 100
pixels below the rim at the frame's left and 60 at its right. That band is
**(106, 172, 22)**, row after row, and so is the sky above the rim; the file's
horizon ahead is (107, 172, 25) and its scene colour **(86, 111, 67)**. C03
M02's opening shot ("Part 6", -yNnsqudMzw, 0:49.7), about 12° down from a
height of 100, is one red, (108, 1, 19), from the top of the picture through
the rim to the fogged ground some 140 pixels under it — the shot is still
fading in, at 0.66 of its (164, 1, 30) — where the scene colour would put
(84, 54, 73).

## The sky is drawn behind the world

### How the sky is queued

Status: *read*.

The sky's layers go through the shader's slot 16
(`0x10028500`, `CShade`'s vtable `0x1009b17c`, installed at `0x10041f94`) into
group 1, with the static render record at `0x100a7138` — its own class's
vtable and flags 0, both written at `0x1007c07d`. The record only reaches the
item at all when the item's own flag word carries `0x10`, the lit flag
(`0x100285a2`), which of the sky's draws only the clouds do, and the clouds
hand over a record of their own with flags `0x40` and fog 5000 to 11380.7
(`0x1007a5c3`–`0x1007a607`). The other draws are unlit, so the shade never
sees them, and they carry their fog factor themselves: a constant specular of
`0xff000000` (`0x100792bc`), alpha 255, which is **no fog at all**
([Fog](colour-and-fog.md#fog)). Bits 0
and 1 of another argument become the draw item's `ZENABLE` and `ZWRITEENABLE`
bytes (`+0x12c`, `+0x12d`, each set when its bit is clear, `0x10028664`), which
the item renderer sets as render states 7 and 14 (`0x100302fb`, `0x10030318`):

| draw | material block | matrix | flags | `ZENABLE` | `ZWRITEENABLE` |
|---|---|---|---:|---:|---:|
| `0x1007a37a` | `+0x484` | `0x100a7168` | `0xc` | 0 | 0 |
| `0x1007a408`, `0x1007a49e` | `+0x384`, `+0x404` | at the camera | `4` | 1 | 0 |
| `0x1007ab51` | `+0x304` | dropped 5000 | `0x14` | 1 | 0 |

So the layers drawn at the camera are depth-tested and write no depth. Flag bit
3 of that word is the **pre-transformed** vertex path, FVF `0x1c4`
(`0x10030043` → `0x1002f2c0`), and only the first draw sets it.

### What a render layer is, and which pass the sky gets

Status: *read*.

The two last arguments of that call, the shader's slot 16, are a **group** and a
**layer**, and the sky passes
group 1, layer 0 on all four of its draws, the clouds included (`0x1007a32d`,
`0x1007a3a4`, `0x1007a43a`, `0x1007aaeb`). **The sun's or the moon's sprite goes there
too**, filed by `CSun`'s own draw through the same slot (`0x1007e697`–`0x1007e6e5`), so the
pass holds five draws while a body is up and four while none is. Group 1's layer 0 is
a pass that **overrides the camera to near 700, far 50000 and viewport z 1.0 to
1.0** for its own length. That is how a 34142-radius dome gets drawn at all.

The item's group and layer go to `CPrimBuffer::AddItem` (slot 2,
`0x10032f10`), which appends it to `passes[group][layer]` — the array at the
buffer's `+0x14` when the group is 0 and at `+0x1c` otherwise — after asking
the item's own slots 2 and 3 whether it is to be drawn at all. The item itself
comes from the draw-item manager's `Alloc(kind, group)` (slot 0, `0x10032f90`,
vtable `0x1009b13c` installed at `0x100422f2`, the manager in the global
`0x100a6000`): five item kinds, each with a pool per group, so the **pool is
the group**. The sky takes kind 0 (`0x10028508`), the mesh draw kind 1
(`0x100455bc`).

A view then draws in two rounds (`0x10081c70`): it runs the pass list's group 0
(`0x10081ca6`), resets pool 0 (`0x10081cab`), runs group 1 (`0x10081cd5`) and
resets pool 1 (`0x10081ce8`). So group 1 is drawn **after** everything in group
0, and within a group the passes run in order. What a pass does with its own
items is its type: a type-2 or type-5 pass draws them in the order they were
filed, a type-1 or type-3 pass far to near, and a type-0 pass by the vertex
buffer they share
([11-effects](../../11-effects/evidence/sprites.md#effect-sprites-are-drawn-far-to-near)).
The sky's pass is type 2, so its draws go down as they are filed.

**The reset touches no render state at all** — *read*, with a control. Slot 1
of the manager (`0x100332b0`, `ret 4`) runs from `0x100332b0` to `0x100336ea`
and contains **no `call` instruction**: it walks the two chunked arrays of the
named pool, zeroes each item's `+4` and then the pool's count. It cannot touch
the fog, or anything else. The control is the same scan over its sibling,
`CPrimBuffer::Draw` (`0x10032c60`), which has six calls in its first 130
instructions.

### A pass carries its own near plane, far plane and depth range

Status: *read*.

At its start (`0x1003d760`) a pass asks the render device for the current camera
into a 100-byte block of its own (`GetCamera`, `Ngi32.dll:0x100073f0`, which
names the block: size `0x64` at `+0`, near at `+4`, far at `+8`, the field of
view at `+0xc`, the camera matrix pointer at `+0x14`, the viewport rectangle at
`+0x3c` and its min and max z at `+0x4c` and `+0x50`), overwrites the near, the
far and both z bounds from its own six-word descriptor (`slot 5`,
`0x10031bd0`), and hands the block back through the device's `SetCamera` (slot
25, `Ngi32.dll:0x10007170`). At its end (`0x1003d920`) it restores all four and
sets the camera again. A descriptor is `{type 0..5, near, far, min z, max z,
flag}`, 24 bytes, and the type picks which of six pass classes the factory
makes (`0x10031760`; the jump table is at `0x10031ae6`, and type 4 falls to its
default and makes nothing).

**Who calls `SetPasses`** — *read*. Nothing calls `0x10032ae0` directly; it is
slot 0 of `CPrimBuffer`'s vtable `0x1009ae18`, installed by
`CPrimBuffer::CPrimBuffer` at `0x10032a25`. `CShade`'s render setup
(`0x10041370`) makes **two** prim buffers, keeps them in the globals
`0x100a60c0` and `0x100a60c4`, and gives each the same two descriptor arrays
(`0x1004217a`, `0x100421e0`):

```
SetPasses(this, 4, 0x100a6060, 14, 0x100a1d68)
```

— **four** passes in group 0 and **fourteen** in group 1. Both arrays live in
`.data` and are filled at load, group 0's by `0x10040a00` and group 1's by
`0x10040b10`, from the float constants at `0x1009b0ec`..`0x1009b120`. Group 0
is four copies of one pass — type 0, near 0.5, far 700, z 0.1 to 0.99, the flag
byte 1 on the first and 0 on the rest. Group 1 is the interesting one:

| layer | type | near | far | z range | filed by |
|---:|---:|---:|---:|---|---|
| 0 | 2 | **700** | **50000** | **1.0 – 1.0** | the sky's four draws, and the sprite of the body that is up |
| 1–4 | 2 | 0.5 | 700 | 0.1 – 0.99 | layer 1: a water batch, unless `UseReflections` is on with `UseEMBMReflections` off (`0x1004453b`) |
| 5 | 1 | 0.5 | 700 | 0.1 – 0.99 | a see-through surface (`0x100455b2`) |
| 6 | 3 | 0.5 | 700 | 0.1 – 0.99 | every effect sprite but the camera's own unit's |
| 7 | 3 | 0.2 | 700 | 0.1 – 0.99 | the sprites of the unit the camera rides (`CShade` slot 8, `0x1004294b`) |
| 8 | 2 | 0.5 | 700 | 0.1 – 0.99 | |
| 9 | 0 | **0.05** | **10** | **0.0 – 0.1** | a fifth slot, ordinary node |
| 10 | 2 | **0.05** | **10** | **0.0 – 0.1** | a fifth slot, the cockpit |
| 11 | 0 | 0.5 | 700 | 0.1 – 0.99 | |
| 12 | 5 | 0.5 | 700 | 0.1 – 0.99 | a water batch with `UseReflections` on and `UseEMBMReflections` off (`0x1004452f`); the layer is drawn only while `UseReflections` is on |
| 13 | 2 | 0.5 | 700 | 0.1 – 0.99 | |

So the depth buffer is cut into three: the first-person passes own 0.0 to 0.1,
the world owns 0.1 to 0.99, and the sky is pinned at 1.0. The sky's pass begins
exactly where the ordinary far plane ends and reaches past the dome's 34142,
and because its whole output lands at 1.0 it fills only the pixels the scene
left — group 1 runs after group 0. The fifth slots are in
[07-objects](../../07-objects/evidence/meshes.md#the-fifth-slot-is-what-the-units-own-view-draws).

**A second set of the same descriptors is never read.** The static
initialiser at `0x1007c450` fills the same fourteen descriptors at
`0x100a3828`, in the same order and with the same values, and four more at
`0x100a7410`; nothing reads either, and they stay written and unused. The live
arrays are `0x100a6060` and `0x100a1d68`, and a raw search for their addresses
finds only the two `push`es apiece, because the initialisers write each field
by its own absolute address (`0x100a1d6c`, `0x100a1d70`, …) and never name the
array's base. `0x100a3800`, which the dome's own draw pushes, is not a camera
descriptor at all — it is the quad's **vertex format**, which the queue stores
at the draw item's `+0x194` between the vertex count at `+0x190` and the index
count at `+0x198` (`0x100286ab`–`0x100286c9`).

### Nothing of the world past 700 is drawn

Status: *read*, and *seen*.

Every pass of group 0 and
every one of group 1 but the sky's carries a far plane of 700
([the table](#a-pass-carries-its-own-near-plane-far-plane-and-depth-range)), so ground
standing more than 700 along the view is clipped and the sky's layers show where it would be.
*Seen* on C01 M01's briefing at 35 s ("tricky tellus prologue and mission 1", GOg6Dy_K-F8,
39 s): over the right of the frame the recording shows the nebula where the ground under
(700, 190) and (800, 195) lies 794 and 822 along the view; the fog ends by 700 on every
mission ([Fog](colour-and-fog.md#fog)), so a frame that drew that ground would show the fog colour there. *Seen*
again from 28 to 44 s of the same briefing in "Let's Play - Parkan: Iron Strategy, Part 1"
(9_rcJkRzgZQ, 2:33 to 2:49): the sky stands open behind the portal, a far dish against it, where
a hill of the fog's colour would hide both.

**The near plane shows on the factory's screen** — *seen* in the same recording, 17:20 to 17:23 and
18:09. The screen draws the hero whole from their own eye ([36-factory](../../36-factory/evidence.md#what-is-drawn)),
whose camera's near value is 0.1, and the glass of their visor stands nearer than the pass's 0.5:
the recording has the room's walls clear of it, and the end of the hero's right gun in the lower
corner. openparkan draws the world from 0.5 too; drawn from 0.1, the glass lies over all of the picture.

## Which views have a sky

### Which cameras draw the quad

Status: *read*.

**The draw is gated** (`0x1007a325`): the sky asks the view (interface
`0x12`, `ICamera2`) for its type — slot 24, `0x10083010`, the field `+0x280`
that slot 23 sets and the view's constructor leaves 0 — and **skips the quad
when the type is 1**.

**The scene's own camera is type 0, so there the quad is drawn.** Group 1 runs
after group 0, and a screen-wide quad with the depth test off would paint over a
finished scene, but there is none yet: `CCamera::Render` runs the sky's `0x800`
pass **and ends that render** before it draws the world at all
([03-terrain](../../03-terrain/evidence/water.md#when-it-draws)): the quad is the first
thing of the frame, and the world is drawn over it. The `REFLECTION` camera is
the one that cannot have it — its render comes after the scene's own sky pass,
into the same frame (`0x1008468e`–`0x100846a9`), and a quad would wipe it.

### A camera's type is its name

Status: *read*, and *measured*.

`CBufferingCamera`'s own word for it is *type* —
*"Invalid camera type"* is the panic of its slot 30, `GetObjectMask`
(`0x100830b0`), which hands out one of three masks by it — and it is set once,
by the camera that owns the view. `CCamera::CCamera` (`0x100839c0`) keeps at
its `+0x1a0` a number it makes of the name it is built with (`0x10083a54`–
`0x10083aa6`): **2** for `REFLECTION_SHIFTED`, **1** for `REFLECTION`, **0**
for any other name or none. Slot 14 of its game-object interface
(`0x100852e0`), called with an argument that is not null, hands that number to
its view's slot 23 (`0x10085365`) beside the render device and the prim buffer,
and ends by zeroing the camera's flag word (`0x1008542e`).

**Who calls slot 14** — *read*. Two callers, and one of them matters.
`World3D.dll` calls slot 14 of every object it makes: `CreateObject` with 0
once the object is loaded (`0x10007d1a`) and again, before it returns, with
the word `SetGameTime` keeps at `0x10032a38` (`0x10007e6e`, the store at
`0x10005144`), and `AddObjectToGame` and its siblings likewise (`0x100080a9`,
`0x10008580`, `0x100092ba`, `0x10009717`). A scene camera is such an object,
class 5 ([22-settings.md](../../22-settings.md#what-the-loaders-do-and-who-asks-for-them)),
and the type it hands its view is the 0 the view was made with. The mirror's
camera is no object of `World3D.dll`'s. The **landscape's** own slot 14
(`0x1001fcd0`, the entry at `0x1009a4a0`) builds it by name (`0x1001fe75`,
`0x1001fec9`), keeps it at `0x100a6004`, calls **its** slot 14 with the
argument it was called with itself (`0x1001ff0e`) — the one call in the game
that gives a view a type other than 0 — and then sets its flag word to 1
(`0x1001fff7`). So:

| type | camera | the sky's quad | the weather | a body | its flare | object mask |
|---:|---|---|---|---|---|---|
| 0 | every scene camera | drawn | drawn | drawn | drawn | classes 0–11, `0xfff` |
| 1 | `REFLECTION`, the water's mirror drawn into the frame | **skipped** (`0x1007a328`) | not drawn | drawn | not drawn | classes 0–11 |
| 2 | `REFLECTION_SHIFTED`, the mirror drawn into a texture, which the install runs ([03-terrain](../../03-terrain/evidence/water.md#the-reflection-camera)) | drawn | not drawn | **not drawn** (`0x1007d8f6`) | not drawn | **classes 1, 3, 7, 10, `0x48a`** |

The object mask is what `GetObjectMask` hands out, one a type, filled in the
buffering camera's constructor (`0x100814ed`–`0x1008157f`; the full one is made
by the static initialiser at `0x10083390`), and a mesh draws nothing of itself
whose class is not in it (`AniMesh.dll:0x10014ccc`): the install's mirror
holds the landscape, buildings, the sky and scenery, and no robot and no round
([03-terrain](../../03-terrain/evidence/water.md#what-the-mirror-draws)).

The weather's two draws and `RenderFlare` return at any type but 0
(`0x100759d3`, `0x10076353`, `0x1007d558`), and `CShade` keeps the type of the
camera it is drawing for at its `+0xbcc` (`0x10045f53`–`0x10045f65`), which is
the 0 its water tests ask for
([03-terrain](../../03-terrain/evidence/water.md#how-a-water-face-draws)).

A type-2 camera looks straight up out of the water, so its own heading means
nothing: the sky takes the fog colour's heading from the view it was handed as
its parent instead (slot 31, `0x10083120`, the field the reflection draw sets
through slot 32 at `0x10083f2e`; asked at `0x100797ca`–`0x10079812`). And
every camera, whatever its type, runs the sky's `0x800` pass unless its flag
word carries 8 (`0x100845eb`, `0x10084643`–`0x10084655`), which is how the
mirror has a sky at all.

*Measured*: the install holds **38** calls through a slot 23 (`+0x5c`). Slot 23
of `ICamera2` takes its value in `edx` and nothing on the stack — it ends in a
bare `ret` (`0x10083002`) — and **36** of the 38 push at least one argument
first, 35 since the call before them and one, `World3D.dll:0x100075bb`, ahead
of a branch it shares with a `+0x58` call: 13 are calls into `Ngi32.dll`'s
`g_FastProc` table with a matrix in `edx` (five in `AniMesh.dll`, three each in
`Terrain.dll` and `MisLoad.dll`, two in `Effect.dll`), ten are `World3D.dll`'s
own, and the rest COM-style calls with `this` pushed. Of the two that push
nothing, `Control.dll:0x10007cda` calls its own object from a jump table with
only the vtable in `edx`, and `Terrain.dll:0x10085365` is the one
(`analysis/slotcalls.py --bare 23`). It carries no constant because the value
is a field. A search by interface misses it twice over: the view is kept from a
`QueryInterface` whose answer's address is made with an `add`, not the `lea`
[`analysis/slotcalls.py`](../../../analysis/slotcalls.py) looks for (`0x10083acd`),
and the call reads it at `+0x198` of the interface the method was entered on,
where the constructor wrote `+0x19c` ([09-method.md](../../09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them)).
The control is slot 24, the getter, on the same view: of the install's **65**
calls through `+0x60` the same sweep by arity keeps **8**, all in
`Terrain.dll` and all this getter — the sky's two, the snow's, the rain's, the
sun's two, the flare's and `CShade`'s (`--bare 24`).

### What sets flag 8

Status: *read*, and *measured*.

The flag word is `CCamera`'s
`+0x164`. `ICamera` — interface 8, the object itself — sets it whole through
slot 13 (`0x10084a70`) and reads it through slot 20 (`0x10084ad0`), and
`Terrain.dll` stores to it in three places and in no constructor: the setter
(`0x10084a79`), the render's own clearing of `0x200` (`0x10084738`), and slot
14's zero above, which is `+0x160` of the interface it is entered on. The
render tests bit 8 twice: set, it skips the sky's pass (`0x100845eb`) and then
the world and the weather's pass with it (`0x10084701`, to `0x100847eb`).
**One call in the install sets it**, `iron3d.dll:0x10055c9b`: the warbot
designer's opening, which writes 9 — 8, and the 1 that lets the eye place the
view — to the game's own scene camera, and its four closings take the 8 off
again (`0x1005149b`, `0x1005183e`, `0x10055d22`, `0x10055eff`;
[37-designer](../../37-designer/evidence.md#opening-and-closing)). So flag 8 marks
no kind of camera: it is the scene's, for as long as the designer's black
screen stands over it. The mirror's draw is not gated by the bit
(`0x1008458f`–`0x100845aa`, `0x1008468e`–`0x100846a9`), but it begins by
handing the mirror's camera the scene camera's whole word
(`0x10083f0e`–`0x10083f20`), so behind the designer the mirror draws no sky
and no world either.

*Measured*: the install holds 375 calls through `+0x34`. 29 have a constant
carrying 8 pushed, ORed in or loaded since the call before them, and **one**
of those pushes two values, the constant and the receiver, which is all the
setter takes (`ret 8`, `0x10084ac7`); 25 push three or four and the other
three one, six and eight, other interfaces' slot 13
(`analysis/camflags.py`). The control is `0x200`: the same sweep returns
eight, and the one with two values pushed is `CBuilding::Render`'s
`or ah, 2` (`Terrain.dll:0x100599f9`,
[The weather](weather.md#the-weather)).

**The engine** draws the world under the designer and then the designer's
black ground over the whole window, so its picture is the game's; it does not
skip the draw.

## What the viewer draws

The 3D viewer (`uv run openparkan viewer`) draws a simpler sky:

- The **nebula** on the dome, multiplied by a gradient from the keyframe's
  apex (slot 15) to its horizon at heading zero (slot 2), so one draw gives
  "this sky at this hour". The game's dome carries four compass horizons and
  two rings between; the viewer keeps one of each.
- The **stars** over it, additive, fading in as the day's light drops. This one
  is the viewer's own: the game draws them
  [as the nebula's second texture](#the-stars-ride-the-nebulas-draw), laid
  over it by their own alpha and not added.
- The **clouds** over that, tiled four times and tinted by their own colour,
  slot 18. The game tiles them **three** times, and over a cap dropped 5000.
- The **sun** and **moon** as billboards, each at its own fixed place, the top of
  its [arc](day.md#the-body-travels-that-matrixs-arc), and
  only while the keyframes' opcodes have it up.
- **Rain** while a rain spell runs: the drops are its own `RAIN_DROP` sprite,
  cell 21 of `EFFECT6.0`, falling in a 900-unit box that rides with the
  camera — the viewer's own figures, not [the game's](weather.md#the-weather).
  Snow is marked in the payload and not drawn; lightning is neither.
- The **lens flare**, as a 2D overlay drawn after the scene — it is in the
  lens, not the world, so it takes no depth test. The twelve elements and
  their tables are the game's, and so is the second gate — full for the sun,
  0.39 for the moon, nothing when neither is up. Only the first gate is
  adapted: its 15° cone is calibrated to the game's field of view and would
  almost never open against an orbiting camera that looks down at the terrain,
  so the same linear-then-squared ramp is driven by the sun's distance from
  the centre of the screen instead.

The time-of-day control walks the first section's keyframes and opens on the
one in force when the mission's clock starts. The scene's one directional light
comes from the fixed place of the body that is up; the game's comes from where
that body stands on its arc, with a second light back at it
([Where the two lights point](day.md#where-the-two-lights-point)).
