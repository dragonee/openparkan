# Evidence: weather

What [weather.md](../weather.md) rests on, under the same headings. An address
with no module is the one last named in its paragraph's, and `Terrain.dll`'s
where none is.

## The three kinds of weather

### The weather

Status: *read*, and *seen*.

The factory's three weather classes are `CRain` (0xc0 bytes, constructor
`Terrain.dll:0x10075d00`), `CSnow` (0xb8, `0x10075560`) and `CLightning`
(0xa0, `0x10071990`) — the "one more" of [the ten opcodes](day.md#the-ten-opcodes).
Each has the same six slots: its interfaces, its delete, a start time (slot 2),
an update with the game time (slot 3), **a draw with a view (slot 4)** and its
type; and behind interface 7 a setter that takes a parameter's index and value.

**What the atmosphere hands them.** Every takt, for every object
(`0x10070a20`): `CAtmData` lerps the type's parameters between the two keyframes
round the clock (the switch at `0x1006cf64`), the setter takes each by its index,
and slot 3 takes the time.

| type | parameter 0 | parameter 1 |
|---|---|---|
| `RAIN` (`0x1006ce00`), `SNOW` (`0x1006cd81`) | the fourth float | slot 19 with each of R, G and B held at `0x50` or above and the alpha set to `0x96` (`0x1006ce63`–`0x1006ceb6`, `0x1006d120`) |
| `LIGHTNING` (`0x1006cef8`) | the fourth float | — |

So rain and snow are both drawn in **the sun light's colour, never darker than
(80, 80, 80), at an alpha of 150**: grey while slot 19 is black, as at the start
of `CAMPAIGN.03`'s day, and red once its sun is up.

## Which missions have weather

Status: *measured*.

All 29 atmosphere files, through their `sky.wea`:

| slot | material | files | of them falling |
|---:|---|---:|---|
| 7, snow | `SNOWFLAKE` (`EFFECT6.0` cell 20, blend 4) | 23 | 1: `CAMPAIGN.05/Mission.01`, three spells |
| 7, snow | `DUST_ADD` (`DUST.0` cell 0, blend 2) | 6 | all 6, the whole day |
| 8, rain | `RAIN_DROP` (`EFFECT6.0` cell 21, blend 4) | 29 | 8 |

15 of the 29 start some weather: 7 snow, 8 rain, 8 lightning. The fourth float
is at most 1.0 on all 656 keyframes. From a spell's start to its stop it is
1.0 on 96 of snow's 104 keyframes, 0.7 on 2 and 0 on 6, the starts and stops
of `CAMPAIGN.05/Mission.01`'s three; on rain's 57 it is 1.0 on 24, 0.8 on 10,
0.5 to 0.7 on 5 and 0 on 18, its nine starts and nine stops, so **rain comes
on and goes off by degrees**; on lightning's 96 it is 1.0 on 90 and 0.6 to
0.8 on 6.

**The hours**, *measured* in
[Where a shower stops, and snow](day.md#where-a-shower-stops-and-snow): the six
that fall `DUST_ADD` are `CAMPAIGN.03`'s four missions, `Multi.01` and
`Multi.03`, from 00:00 to 23:59, with lightning through it from 00:01 to 23:58;
the other two with lightning have it from 05:10 to 08:30 and from 02:40 to 21:10;
rain falls from 04:40 to 09:00 on seven, in the second day on five of them, and
on `Single.01` from 05:40 to 11:00 and from 01:30 to 22:50.

## Where the weather is drawn

**When they draw.** `CAtmosphere`'s draw (`0x10070b90`) takes the pass flags the
world hands it. With `0x800` it draws the objects of type 1, the sky; otherwise
with `0x1000` those of types 2, 3 and 4. The scene camera runs the `0x800` pass
before the world and the `0x1000` pass after it
([03-terrain](../../03-terrain/evidence/water.md#when-it-draws)), so **the weather is drawn
after the whole world**. A reflection camera runs the `0x800` pass like any
other, hands the world `0x120`, and is not handed the `0x1000` pass at all
(`0x10084781`).

**In which views.** The rain's and the snow's draws begin alike (`0x100759b5`,
`0x10076335`): they ask the view for interface `0x12`, `ICamera2`, and return
if its slot 24, the camera's type
([the sky's first draw](dome.md#the-skys-first-draw-is-a-screen-wide-quad)),
is not 0 — which only the water's two mirrors are. Nothing else in them gates
anything: the two draws and the particle system under them call the view, the
render device, the shader's colour filter, the material manager and the game
clock, and **nothing of the landscape, of a building or of the player's unit**.
So the weather falls in every view a scene camera draws: *seen* in every frame
of `CAMPAIGN.03`'s briefings ("Let's Play - Parkan: Iron Strategy, Part 5",
PfAg6zSe-yM, from 0:55; "Part 6", -yNnsqudMzw, 0:55), of the cockpit, of
command mode ("Part 6.5", 9SBZOCWv_vE, 7:05) and of a bunker's guns (9:47).

### Not in a room of a building

Status: *read*, *seen* and *measured*.

The gate is not in the weather; it is on the pass. `CCamera::Render` clears its
flag word's `0x200` before it draws the world (`0x10084732`) and hands the `0x1000` pass over only if the
bit is still clear after it (`0x10084790`–`0x1008479e`); and a building's own
draw sets it. `CBuilding::Render` (`0x10058b90`), for a camera inside its
sphere, turns the camera into each of its rooms' frames and asks whether it
stands in one ([24-motion](../../24-motion/evidence/rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)):
the eye must lie in the room's level-0 box, corner to corner
(`0x100592af`–`0x1005934f`), and the room's mesh must then say it holds it —
interface `0x20` slot 7 (`AniMesh.dll:0x10010550`), which sends a line through
the point across the room's triangles, counts the crossings to each side
(`0x10010995`, `0x100109a5`) and answers whether either count is odd. With the
camera in a room, and pass flags without `0x100` — any camera but a mirror —
the building takes the view's flags, ORs in `0x200` and sets them
(`Terrain.dll:0x100599dc`–`0x10059a06`). It is the one writer found: across the install,
that is the only call through a slot 13 (`+0x34`) with an `or` of `0x200` in
the ten instructions before it.

**The line is the room node's own z** — *read*, and *measured*. The triple at
the mesh's `+0x150` is no direction: it is the mesh's **scale**, `+0x158` of
the object seen from the interface the slot is entered on, eight bytes in
([The lit colour is the game's own](colour-and-fog.md#the-lit-colour-is-the-games-own)),
and the three floats slot 7 compares it with, zeros in the file at
`AniMesh.dll:0x10026b40`, are (1, 1, 1) once their initialiser has run (`0x100121f0`): the
test asks whether the mesh is scaled. The walk's node visitor (`0x100106d0`)
brings the point into the node's frame — the node's matrix at `+0x20`, its
translation taken off and the transpose of its 3 × 3, `g_FastProc`'s `+0x84` —
divides it by the scale where there is one (`0x10010736`–`0x1001074f`) and
answers no outside the slot's sphere (`0x10010756`–`0x1001078e`). The
triangle visitor (`0x100107a0`) passes a face whose stored normal has no z
(`0x10010839`), asks whether the point's x and y lie to one side of all three
edges (`0x10011530`; the axes 0 and 1 at `0x100209d8` and `0x100209e4`, the
next corner (1, 2, 0) at `0x100209e8`), finds the height of the face's plane
there off its normal and first corner (`0x10010947`–`0x1001097f`), and counts
the face under the point or over it. The filter it walks with shuts no face
out ([07-objects](../../07-objects/evidence/meshes.md#who-fills-a-face-querys-filter)).
`CBuilding::Render` hands it the eye as the camera has it and the room's node
(`Terrain.dll:0x10059355`–`0x10059373`), having tested the box through the same `+0x84` on
that node's placement (`0x1005922d`–`0x10059293`). So the line runs along the
z of the room's own frame, which is what the engine takes.

*Measured* (`openparkan verify`): the install has **177 rooms** — nodes past
the first whose flags carry 4 and 1 — in 21 meshes. At 125 points in each
room's box, 22125 in all, 13345 are inside, and the game's reading — the
sphere, the stored normal, the plane's height — and the engine's barycentric
weights agree on every one. So would a line along x or along y, on all 22125:
a room's level-0 slot is a closed shell, and the axis never mattered. The
control opens the shells: with each room's most level face left out, a line
along x and one along z part on 201 of the points.

So **neither rain nor snow is drawn while the camera stands in a room of a
building**, any building, the pod room among them; at a doorway, in the
exterior's cell, it still is. Nothing else stops for it: the particles are
only moved by the draw, the rain's sound is set in the takt, and the lightning
strikes and lights the hall through its doorways as before. *Seen* on
`CAMPAIGN.03`'s Small Bunker (Part 6): at 28:16 the hero is on the threshold,
the frame is the doorway's black and the dust is all over it; at 28:20 and at
28:34, inside, there is none, nor in the frames between at two-second steps;
at 28:42, outside again, it is back.

## How the flakes and drops move

### One particle system, run two ways

Status: *read*.

Rain and snow each own one `0x8e14`-byte system (`0x10072b40`), made with two
flags: snow's are (1, 0), rain's (0, 1) (`0x1007563d`, `0x10075ddd`). The first
gives the particles a flutter, the second draws them as streaks.

**Where they live.** The particles are **points in the world** (the array at
`+0`), and the box they are kept in is the camera's. Each draw builds it from
the view (`0x100759dc`–`0x10075ab4`, and the same at `0x1007635c`):

| | |
|---|---|
| depth | from **2** to **50** ahead of the camera |
| across | ± 50 × tan(*f* ÷ 2), *f* the view's field of view |
| up | ± 50 × tan(*f* × *h* ÷ *w* ÷ 2), *w* × *h* the viewport |

It is a box and not a frustum: as wide at 2 as at 50, so about a third of it
is in view.

**How many.** `1000 × intensity × min(1, V ÷ V₀)`, rounded (`0x10075b3a`–
`0x10075b8f`, `0x100764ba`–`0x1007650f`): *V* is the box's volume and *V₀* that
of the box at a field of 1.3 across and 0.975 up (`0x100757c0`, `0x1009be14`,
`0x1009be18`). So a thousand at full intensity in a 4:3 view 1.3 across or
wider, 722 at 16:9, and 19 zoomed to a field of 0.2. The system's pools hold
1000 screen positions (`0x10072cad`), and no shipped keyframe asks for more
([above](#which-missions-have-weather)).

**Each draw** (`0x10073c10`):

1. if the box is not the one the last draw kept at `+0x8de4`, every particle is
   spawned again in the new one (`0x10073c92`);
2. every particle moves by the system's velocity times the seconds since the
   last draw, the clock being the game queue's (`World3D.dll!GetQueue`, slot 14);
   with the flutter flag it moves again by (*r*, *r*, *r*) times those seconds,
   *r* in 0..1 off the generator at `+0x5e78` — three steps of it, and the
   value after the third on all three axes (`Terrain.dll:0x1007371a`–`0x100738bd`). The
   generator is `Effect.dll`'s ([11-effects](../../11-effects/evidence/particles.md#the-generator)),
   seeded from `NGI32.dll` ordinal 52;
3. every particle is brought into the camera's frame, and one outside the box
   is **wrapped**: moved a whole number of box extents along each axis
   (`0x10073410`, by `floor`). A particle is never deleted and spawned for
   leaving; it comes back in at the far side;
4. the count is brought to the one asked: new particles are spawned anywhere
   in the box, each coordinate `rand() ÷ 32767` of its extent (`0x10073200`;
   the C runtime's `rand`, `0x1008e98c`), and a surplus is dropped from the end.

So the fall follows the camera only by wrapping: turn, and the particles stay
where they are in the world while the box turns under them.

**What is drawn.** The particles are projected to the screen and each becomes a
quad of **pre-transformed vertices**. A particle is left out unless its centre
is inside the viewport less half a full-sized particle, rounded up, on every
side; at most **600** quads are made (`0x258`, `0x100748d2`, `0x10075401`). The
size is the caller's factor times the camera's slot 27, the viewport's width
over the field of view — so a factor of *k* is a particle *k* ÷ *f* of the
screen's width across at the near face — and it shrinks with depth by
1 − (*d* − 2) ÷ 48.

- **A snowflake** (`0x100748ea`) is centred on its particle, its half-size the
  factor's half times the fade, the fade held at **0.1** or above
  (`0x1009be28`). Its index turns it: the low two bits mirror it across and up
  (`0x100a35f8`, `0x100a3608`) and turn its texture a quarter each
  (`0x1009bde4`…), and bit 2 picks a square; without bit 2 it is a diamond,
  the same square on its corner (× √2, `0x100a70a8`).
- **A raindrop** (`0x1007416c`) is a quad from where the particle was drawn
  before the last move to where it is now, its half-width the factor's half
  times the fade, with no floor; both ends must be inside the viewport. A drop
  that has just wrapped has no length.

The quads go to the shader's slot 16 (`0x10028500`, called at `0x10075546`)
with item flags `0xd`, the depth argument 3 — **`ZENABLE` and `ZWRITEENABLE`
both off** — and **group 1, layer 8**: after the effects' layers 3 and 6 and a
doorway's fade quad in layer 5, before the cockpit's layers 9 and 10
([The dome](dome.md#a-pass-carries-its-own-near-plane-far-plane-and-depth-range)). One colour stands for every vertex (a stream of
stride 0): parameter 1, put through the shader's colour filter while the
camera's infrared is on (`0x10075b0b`), with a specular of `0xff000000`, whose
alpha is the fog factor: **no fog**. The flags carry no `0x10`, so no device
material is built and the material's own colours do not enter: the texture
times that colour. The material is the `sky.wea` slot the start carries, asked
for at time 0 every draw (`0x10075870`), so its first entry — `DUST_ADD`'s four
entries, cells 0 to 3 of `DUST.0`, are not played, and the dust is cell 0, a
puff 64 texels square.

## Snow

Status: *read*, and *seen*.

`CSnow::Draw` (`0x100759a0`): a size factor of **0.0195** (`0x1009be70`), a
velocity of **(0.5, 0, −4)** world units a second (`0x10075b92`), the flutter on.
A flake falls 4 a second and drifts 0.5 along x, and the flutter adds between
0 and 1 a second along each axis, the same on all three. At a field of 1.3 the
largest flake is 1.5% of the screen across and the smallest a tenth of that.

*Seen* on `CAMPAIGN.03`, whose snow is `DUST_ADD`: soft squares and diamonds,
two to fifteen pixels across on a 1400-pixel frame, some thirty-five in a
500 × 320 region of sky, grey through the briefing and pink-red in play
(Part 5, 1:55; Part 6, 0:55, 1:50, 2:00), and pink under the moon, whose slot 19
is (244, 154, 183) to (255, 205, 224) (Part 6, 48:40). The engine's frames of
the same mission match in count, size, shape and colour.

**The colour is all that changes with the hour.** The material is the one slot
the start carries, its first entry, and the size a constant, so the dust is the
same puff by night as by day. The white many-pointed stars in the night frames
of Part 6 (48:05, 48:40) are not it
([below](#white-stars-round-a-unit-under-fire)): they stand about the units
fighting, not in the sky, where the dust goes on falling pink.

## Rain

Status: *read*.

`CRain::Draw` (`0x10076320`): a factor of **0.0065** (`0x1009beb8`), a velocity
of **(0.5, 0, −60)** (`0x1007654b`), no flutter, streaks. At 60 frames a second
a drop 26 ahead is a streak a fortieth of the screen's width long and a
four-hundredth wide.

**Its sound.** The constructor opens `sounds.lib`, finds the name the start
carries — *"Unable to find sound"* if it is not there — makes a sound of it
with flags `0x102`, sets its volume to 0 and plays it (`0x10075e37`–
`0x10075fca`). Slot 3, every takt, sets the volume to
`10000 × (intensity^(1/16) − 1)` hundredths of a decibel — four square roots
(`0x100765e5`–`0x10076636`): silence at 0, −4.2 dB at 0.5, full at 1. The
destructor stops and releases it (`0x100761a0`).

**It is a loop, and it is nowhere** — *read*. The call goes to the 3D sound
object itself, not to a sound world: the atmosphere keeps `niGet3DSound`'s
answer at its `+0x164` (`0x1006efee`) and hands it to the rain's constructor,
which calls its slot 7 (`Ngi32.dll:0x1000cab0`). That makes a plain sound, a
`0x2c`-byte object with the vtable `0x1003175c` (`0x1000e980`), and the flags
are its own:

| flag | what it does |
|---|---|
| `0x100` | the buffer is made with `DSBCAPS_CTRLVOLUME`, and the volume slot does nothing without it (`Ngi32.dll:0x1000e9db`, `0x1000eb7e`) |
| `0x200`, `0x400` | `DSBCAPS_CTRLFREQUENCY` and `DSBCAPS_CTRLPAN`, by the same shift (`Ngi32.dll:0x1000e9c9`–`0x1000e9e2`) |
| `0x2` | kept with the others at the object's `+0xc` (`Ngi32.dll:0x1000ea1e`), and handed to the buffer's `Play` as its flags, `DSBPLAY_LOOPING` (`0x1000eb15`–`0x1000eb25`) |

The buffer's description comes out as `0x82` for the rain: static, its volume
settable, and **no `DSBCAPS_CTRL3D`** — no flag of this object asks for one —
so nothing places it and it is heard alike from everywhere. It plays on in a
room, where the drops are not drawn.

No recording of rain is at hand. *Measured*: 8 missions rain, all with
`RAIN_DROP`, cell 21 of `EFFECT6.0`, and `atm_rain1.wav`.

## Lightning

Status: *read*, *measured*, and *seen*.

`CLightning` draws nothing: its slot 4 is an empty routine (`0x100721a0`). It
keeps **one instance of its effect** in the landscape's effect manager, made
and switched off in its constructor (`0x10071a8d`–`0x10071af6`), and its
update decides when to play it.

**When** (`0x10071cb0`, three states):

1. after a strike, nothing for **6000 ms** (`0x10071ce8`);
2. then, the intensity above 0, the next strike's time is drawn
   (`0x10071920`): now + `rand() ÷ 32767` × (1 − intensity) × **60000 ms**,
   the intensity held at **0.95**;
3. at that time, a strike.

So a bolt every 6 to 9 seconds at full intensity, every 6 to 36 at 0.5, and
at full intensity the first within three seconds of the object's start. *Measured* on the
recording: over four minutes of Part 6.5 from a bunker's guns the ground
lights up at 9:09.7, 9:17.5, 9:25.6, 9:32.1, 9:46.9, 9:54.9, 10:41.2, 10:48.0,
10:54.5, 11:50.9, 11:57.0, 12:03.3, 12:10.9 and 12:25.2 — nine gaps between
**6.1 and 8.1 s**, two of 14.3 and 14.8 with a strike unseen between, and the
longer gaps where gunfire hides the count.

**Where** (`0x100720b0`): a point drawn anywhere over the landscape's box —
the corners its `IMesh2` hands out at start (`0x10071c9a`), x and y each
`rand() ÷ 32767` of the box's extent. It is the whole map, not the camera's
surroundings. `CLightning::Init`'s two panics, *"Root object is not a
landscape"* and *"Landscape does not support IMesh2"*, are that request. The
corners are the first 96 bytes of `Land.msh`'s stream 2 as the landscape read
them (`0x1001781c`): the point's x runs from corner 0 to corner 1, its y from
corner 0 to corner 3, and **its z is corner 0's** (`0x1007211e`–`0x1007213d`).
*Measured* on all 33 maps: corner 0 is (0, 0, the lowest vertex's z), corner 1
that moved along x and corner 3 along y. So the strike is looked for from the
map box's floor.

**The ground under it** — *read*, and *measured*. The strike asks the world,
not the landscape: `IWorld` slot 8 (`0x10025b40`, the world from `0x10024ac0`)
with 2 in the register, the z axis and neither direction bit, and a query
whose first word is the static at `0x100a6f54` and whose other seven are 0
(`0x10071d95`–`0x10071e32`). The static is zero in the file and `0xfff` once
the initialiser `0x100723d0` has run — the OR of the twelve bit constants at
`0x1009bb4c`, the same default the other modules build
([24-motion](../../24-motion/evidence/ground.md#finding-the-ground)). So: **all twelve
classes, nothing required and nothing shut out.** Slot 8 starts the answer's
gap at `FLT_MAX` (`0x10025b6e`) and walks the world's tree from its root
(`0x10025ba0`), asking every object whose class the mask holds for interface
`0x18` slot 7 and keeping an answer only where its squared gap to the point is
the smaller (`0x10025c3b`–`0x10025c46`).

The landscape's answer (`0x10021860`) has a turn of its own. A query that
neither asks for nor shuts out world flag `0x200`, the liquid's surface, nor
`0x400`, its bed (`0x100218de`–`0x1002197a`), is run **twice** — once with the
surface shut out and once with the bed (`0x100219b3`, `0x10021a65`–`0x10021a7a`)
— and the second is kept only where its gap is the smaller (`0x10021aaf`). Each
run takes the **first** face of the cell's run, in the file's order, whose
triangle holds the point and whose plane is not on edge, either side of the
point (`0x10021cc6`–`0x100220fa`); the direction bits 4 and 8 are what would
have refused one side (`0x10021ff6`, `0x1002201b`).

*Measured* on the 33 maps, a 60 × 60 lattice over each box (`openparkan
verify`): **every one of the 118800 points has a landscape face**, 111446 one
and 7353 two, a liquid's sheet and its bed on all 7353; one more lies on the
edge two dry faces share, at one height. No point has two dry faces at two
heights, so "first in the run" never has to choose. From the floor the bed is
never the farther — under the sheet on 7341 of the pairs and level with it on
12, ten of them on maps 11 and FINAL, which lay a sheet flat on its bed — so
**a strike over a lake or over lava is measured to the bed**: the effect stands 300 over the
bottom, and its 600 reach up through the sheet. An object answers too, a
building's deck or a warbot's back, and wins only where its face is nearer the
map's floor than the ground's own — under the ground, that is.

**What a strike does** (`0x10071d70`): it asks the world for the ground at
the point, puts the effect **300 above it** in a frame of the world's own axes,
its second axis turned back one time in two (`0x10071f8a`), starts it in time
mode 1, switches it on, and sizes it **(40, 40, 600)** (`0x10072058`). Those
are its only calls: the height query and four slots of the effect manager.
**A bolt hurts nothing.**

**`env_lightning`** is three blocks over **0.75 s**, its time jittered by ±0.2
(header flag 1, spread 0.4) and its sprites' fog factor held at 1 (flag
`0x2000`, on this effect alone):

| block | | |
|---|---|---|
| type 3, a sprite | material `env_lightning`: cell 23 of `EFFECT6.0`, a bolt drawn lying down, 192 × 32 texels, additive | fading 1 → 0; sprite mode **1**, direction (0, 0, 1) |
| type 1, a light | kind 7: a point light, flags `0x20000000` | colour (7, 7, 10) → 0, range 100 → 0, falloff terms (0, 0, 1) |
| type 2, a sound | `atm_light1.wav` | heard whole within 100, to 1500 |

*The sprite.* The block's sprite mode is 1 and its direction (0, 0, 1), and a
mode-1 sprite is a streak with the texture's u along its direction, turned
about it to face the eye
([11-effects](../../11-effects/evidence/sprites.md#a-sprites-mode)). So the
bolt's picture runs **up the frame's third axis**: 600 tall and 40 across, from
the ground up. *Seen* (Part 5, 1:55.0–1:55.6): a jagged white-pink bolt with a
fainter branch, from the top of the frame down behind a hill.

*The light.* It reaches the scene through **the shade's own lighter**, which
[11-effects](../../11-effects/evidence/lights.md#what-a-light-does-to-a-surface)
reads. An item that builds a device material takes one of two roads
(`0x1002fe3d`–`0x1002ffa1`). With setting 29, `UseDXLighting`, on, the builder
at `0x10030620` fills a `D3DLIGHT7` from each of the item's first eight light
records and sets it on the device (`0x10030be6`); the setting's default is 0
(`0x1005fcce`, [the table](colour-and-fog.md#the-render-settings)), so **that
road is not taken**. With the setting off the item's light list goes to the shader's slot 8, whose point
light (`Ngi32.dll:0x100165bb`–`0x100166ac`) leaves out a vertex past the range
or facing away, and scales the rest by `a0 + a1 x + a2 x²` on
*x* = (range − *d*) ÷ range, the three terms the block's own in its own order
(`Effect.dll:0x1000fb9a` into `Terrain.dll:0x100800a0`, record `+0x38`,
`+0x3c`, `+0x40`). `env_lightning`'s (0, 0, 1) is *x*², and its range starts at
100 × the frame's 40 = 4000
([11-effects](../../11-effects/evidence/lights.md#type-1-is-a-light) has the
range's scale): at 1000 from the bolt the light is still 0.56 of (7, 7, 10),
far past what a surface can show, and 4000 is more than most maps measure from
corner to corner: the largest a campaign mission is played on is 2994 a side, 4234
across, and a network map reaches 4192 a side
([03-terrain](../../03-terrain/evidence/file.md#scale)). What is over 1 the lighter moves into
the specular colour, which is added after the texture and whitens it. Its flag `0x20000000` only keeps it out of
the landscape's emulated discs.

*Seen*: for the bolt's half second **every lit surface within reach goes to
its texture's own colours** — the ground, the hills and a unit's own cockpit
pale and white-lilac, slopes facing away still dark, the sky, the dust and the
HUD untouched, the gate's two towers dark (Part 5, 1:55.0–1:55.5; Part 6.5,
9:46.9–9:47.3). A lightmapped batch takes no light at all
([07-objects](../../07-objects/evidence/materials.md#how-a-lightmapped-batch-is-drawn)).
Neither the sky nor the scene colour flashes. The flash is there whether or
not the bolt is in view.

## White stars round a unit under fire

The white many-pointed stars in the night frames of Part 6 (48:05, 48:40) are no
weather: they stand about the player's own muzzle flash and about the unit being
shot twelve metres ahead, not in the sky, where the dust goes on falling pink.
They are white, and they are what every round a shield stops throws
([below](#the-stars-are-a-round-a-bubble-stopped)).

### The stars' picture has six rays

**They are six-pointed**, and that is `EFFECT4.0`'s cells 7 to 9, the three 32-texel squares in
its top right corner: thin white rays about a small core, as the recording's stars have
(*seen*, 48:05.0, its game view brought to 1440 × 1080). Six materials wear those cells,
`NE_Plzm02_B`, `_G`, `_W`, `_BD`, `_BD_1` and `RAILGUN_HIT` (*measured*, `Material.lib`), and
the effects that throw them are streams, type 8: `NE_Plzm02_B` in 11, the plasma guns' own fire
(`hero_prifle`, `rb_07_pcannon`, `rb_08_pcannon`, `rb_08_Cpcannon`, `rb_08_Spcannon`,
`rl_06_pcannon`), the hero's and the monsters' plasma bolts and `B_Sphere_Main`; `NE_Plzm02_W` in
the 32 hits of the `sh` slot and the four tasers' muzzle flashes (*measured* 2026-12-20,
[below](#the-stars-are-a-round-a-bubble-stopped)),
the slot that also plays on a face of class 10, whose nine materials are `NE_SHIELD2`, `NE_SHIELD3`
and their kin and the energy bridge's `B_A_BRIGE`.
Cell 7, the one the white stars wear, has **six long rays** and two or three short ones about a
core in the cell's upper right, the longest to the left and lower left (*measured*, its alpha on
rings 6 to 12 texels out: six peaks at 72°, 90°, 145°, 185°, 232° and 306° from 10 out, eight or
nine nearer the core).

### The stars are a round a bubble stopped

Status: *read*, *measured* and *seen*.

**Every round a shield stops throws them, whatever gun fired it** (*read* 2026-12-20). A round
the bubble stops writes its contact record as the object, node −2 and the sector, with no batch
and no triangle (`Control.dll:0x1000d23f`–`0x1000d283`, over the static `{0, −2, −1, −1, −1}` its
initialiser `0x1000d8c0` writes), and the damage stage gives a record with no face **surface 10**
(`0x10011487`, `0x1001150b`): the `.exp`'s slot 11, the `sh` tag's
([11-effects](../../11-effects/evidence/running.md#what-an-explosion-plays)). Placement 7 turns the
effect along the record's own vector, which the sector pick writes back as the hit less the
bubble's centre, made a unit (`0x1002c5da`–`0x1002c601`, `0x1002c84e`, `0x1002c9fd`).

- **So does a round a blast takes in the air** (*read* 2026-12-23): its record names no object at
  all, as every collision pass leaves it, which is surface 10 again, its vector straight up
  ([11-effects](../../11-effects/evidence/running.md#what-an-explosion-plays)). No recording was
  found to show one.
- *Measured*: 50 of the 144 `.exp` name a slot 11, all in `weapon.rlb` — the bullets', the
  cannons' and howitzers', the lasers', missiles', rockets', flame throwers', tasers' and plasma
  rounds' — and **every one plays there an effect that throws `NE_Plzm02_W`**, one of 32
  (`exp_Msh_bul`, `exp_m_sh_las_r`, `exp_b_sh_roc` …). The other 94 name none.
- The 32 carry **one stream block, byte for byte**, and the tasers' four muzzle flashes another
  that differs from it in its window alone, 0.41 to 0.6 of their second: a particle every 0.05 s
  falling to 0.01 over the first
  fifth of the effect, a ring of 40, each star 0.1 m growing to 0.5 over its life and fading from
  1 to 0.5, flying from the hit to a far end drawn within 5 m of it on each axis (+112 to +120,
  10). The effects differ only in how long they last, 1.5, 2, 3 or 3.5 s, and so in how long the
  stream emits.
- `NE_Plzm02_W` is the one white material of the six, ambient (227, 241, 255), and wears cell 7
  alone; `_B` is (153, 204, 255), `_G` (51, 255, 51), `_BD` and `_BD_1` (0, 102, 255).
- **`RAILGUN_HIT` is never drawn** (*measured*, a negative with its control). Every file of the
  install searched byte by byte, case blind, finds it in `Material.lib` alone; no module carries
  `railgun` or `_hit` at all. The same search finds `gun_rail_fx` in `effects.rlb` and `guns.rlb`,
  and `exp_Msh_bul` in `effects.rlb` and `weapon.rlb`.

**The gun at 48:05 is the player's Medium Cannon** (*measured*, by its sound and its round). The
unit firing is the player's *MWW-24 Warrior* (its own panel), on an enemy *LTW-34 Warrior*, 208 m
off at 47:52.5 and 12 m at 48:05.0 (the target panel). Its picture names no gun — the open map
covers the weapons list — but its report does. The recording's sound from 47:40 to 48:20,
cross-correlated against the first 0.35 s of each of `sounds.lib`'s 30 gun and hit sounds:

- `gun_can_03.wav` matches at **0.99 at 47:52.64**, as the player's barrel flashes (47:52.50 to
  47:52.60), at 0.94 at 47:57.83 and 0.97 at 48:19.53, and at 0.48 to 0.88 eight times from 48:00
  to 48:06. No other gun sound passes 0.42 (`gun_rail.wav`); `gun_plasma.wav` reaches 0.27 and
  the hero's `H_fire_prifle.wav` 0.26. `hit_shld.wav`, the shield flash's, matches at 0.76 at
  47:59.90 and 0.68 at 48:01.80.
- `gun_can_03.wav` is the report of `gun_can152_fx` and `gun_can152How_fx` alone, which
  `o_gun_ma_01` and `o_gun_ma_02` name — the **Medium Cannon** (`e_gun_mc_01`, *M125Can*) and the
  Medium Howitzer (`e_gun_mc_02`) — and the fortification guns `o_gun_fa_01` and `_04`.
- The 47:52.5 shot's tracer leaves the barrel at 47:52.55 to 47:52.60 and its hit sparks at the
  LTW-34, 208 m off, at 47:53.10 to 47:53.15: 0.5 to 0.6 s. The cannon's `bb_m_01` flies at 300
  m/s; the howitzer's `bb_m_02`, at 100, would take 2.1 s.

The unit fires a Medium Howitzer too, from its right mount: its flash stands at the view's right at
47:52.5 with the cannon's, and at 48:23–48:28 the two fire 1.45 s and 1.15 s apart
([11-effects](../../11-effects/evidence/lights.md#what-a-light-does-to-a-surface)).

So the player's rounds at 48:05 are the cannon's `bb_m_01`, whose slot 11 is `exp_Msh_bul`, and the
howitzer's `bb_m_02` beside them, whose slot 11, `exp_m_sh_how`, throws the same stars; and the LTW-34
answers them — `32_l2`, one of the designs its name fits, carries two rocket packs, two missile
packs and a howitzer, whose `sh` effects last 3.5 s. Which round threw which star is *not
separated*: the player leads three wingmen as well, *MWW-20*, *-22* and *-23* (its wingman panel,
47:08).

**What the recording shows** (*seen*, 48:02 to 48:06.5, its game view brought to 1440 × 1080).
The stars come with the LTW-34's red shield flash, the `ENV_wave_R` disc about it (48:04.6 to
48:04.8), and are strewn about it and in front of it, against the mountain and the sky.
Each has six long thin rays and two or three short ones about a core in its upper right, the
longest to the left and lower left, upright: cell 7 as a sprite facing the eye draws it. At
48:05.0, 25 to 30 are out in the view over the panels. The six about the struck unit are white
to 251–255 at the core and 29 to 39 pixels across their level arms, 22 to 28 up them
(*measured*); six measured add (123 to 169, 127 to 190, 136 to 197) to what lies behind their
cores, and their rays reach 29 to 64 px across (where they
stand a quarter of the core's height over the ground about them). A cluster that rose with the
blast at 48:03.6 is out by 48:04.25 and its last over the mountain gone by 48:05.5.

**openparkan's frames of the same** (*measured*, headless at 1440 × 1080, the field 1.3 rad, on C03
Mission 02's night). The engine plays a bubble's stop by slot 11, along the bubble's
normal (`a_round_a_bubble_stops_plays_its_explosions_shield_slot_along_the_bubbles_normal`).

- The hero's own autocannon round stopped on the Light Tower's bubble 14.1 m ahead plays `r_shield_g`
  and `exp_Hsh_bul`, and its stars come out one by one from 0.2 s, **7** of them, 7 px across when
  they leave and 42 px at the last, and are all gone at 1.4 s.
- `exp_Msh_bul`, the player's cannon's, started 12 m ahead throws **9**, out from 0.1 s to 0.4 s,
  0.10 m growing to 0.49 m, the last gone at 1.6 s; `exp_b_sh_roc`, a rocket's, which lasts 3.5 s,
  throws **16**, out from 0.2 s to 0.8 s, the last gone at 2.0 s.
- Four of the hero's rounds a quarter of a second apart, stopped on the bubble 8.8 m ahead, have
  **25** stars out at 1.0 s after the first, 28 at 1.2 s and 21 at 1.4 s, drawn 11 to 90 px wide:
  the recording's 48:05.0 to look at, set side by side, its 25 to 30 white rays strewn over the
  struck unit as these are over the tower.
- Their cores add (118 to 203, 125 to 213, 133 to 219) to the frame from 0.8 to 1.2 s, the
  recording's range, white on the dark and pink-white over the pink sky; their rays are the
  recording's, drawn upright from the same cell; and the same measure of their reach gives 18 to
  33 px at 1.2 s, 10 to 16 m out, where they are drawn 23 to 42 px wide.

So the engine's stars match the recording's in their rays, colour and lifetime. The size and
the count are of the geometry, which the recording does not give: a 0.5 m star is drawn 68 px wide
at 7 m and 118 at 4 m, so the recording's 29 to 64 px of reach, some four fifths of the drawn width
by the engine's frames, fit stars near their full 0.5 m 6 to 13 m out, about the LTW-34's near
side; and its 25 to 30 are two to four hits' worth at 7 to 16 a hit.

### The star cells of `DUST.0` are the builder's gun's

`DUST.0`'s star cells, pages 32 to 37, are worn
by `splash5`, `plas_shoot` and `taser_shoot` — the sprites of the bullet-hit
effects `exp_b_be`, `exp_b_cb` and `exp_b_hc`, of `exp_m_pls_b` and of
`gunf_builder` (*measured*) — and by `SHIELD1`, which nothing names.

The six cells are soft four-point starbursts, 32 texels square, a bright cross over a
round glow. *Measured*: each of the six bullet hits draws
them as one sprite facing the eye (type 3, mode 0), `splash5` cycling the six cells
50 ms apiece, over the first 0.2 or 0.3 of the effect's time, fading from 1 to 0.5;
`exp_m_pls_b` over its whole time, `gunf_builder` from 0.01. The hero's own hits wear
none of them: `exp_Hst_bul` and `exp_Hst_las` throw 30 `splash6` sparks each, `EFFECT4.0`
cells 14 to 19 lying along their flight
([11-effects](../../11-effects/evidence/particles.md#how-a-bursts-particle-is-turned)), 0.12 to
0.15 m across and 0.37 to 0.46 long, and one `splash1`. So the streaks openparkan draws about
the hero's own shots on the ground near it (C03 M02, the hero under the Light Tower's fire) are
those sparks, not the recording's stars.

**The stars are not `splash5`'s** (*measured* 2026-12-20, a negative with its control). Nothing
plays the effects that wear it. Every file of the install searched byte by byte, case blind,
for `exp_b_be`, `exp_b_cb`, `exp_b_hc`, their three `_metal` twins and `exp_m_pls_b` finds
`effects.rlb` alone, which holds them; no `.exp` of the 144 names one in any of its slots; and
no module carries a string that would make one up (`exp_`, `_metal`, `%s_`: `iron3d.dll`'s
`splash` and `splash_param` alone). The control: the same search finds `exp_b_bul` in
`weapon.rlb`, `gunf_builder` in `guns.rlb` and `hero_prifle` in `weapon.rlb` and `turrets.rlb`.
So of `DUST.0`'s star cells only `taser_shoot` is ever drawn, by the builder's gun.

*Seen* beside it: openparkan's `splash5` alone, six of it 12 m ahead on C03 M02's opening night,
is a soft pink burst, not the recording's white rays; the game never draws it.
