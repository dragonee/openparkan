# Evidence: the day, the sun and the moon

What [day.md](../day.md) rests on, under the same headings. Addresses with no
module are `Terrain.dll`'s.

## What the file holds

### `sky.ske` is an atmosphere, not a skybox

Every mission directory has a `sky.ske` beside its `data.tma`. `Terrain.dll`
calls it an *atmosphere* file and names the tool that wrote it:

```
SunDll panic : Old version ske file
 ReSave in SunEditor
```

alongside `CAtmosphere`, `CAtmData`, `CSun`, `CreateAtmosphereObject`,
`"Illegal atmosphere object type"`, and the settings `AtmSkyDetail`,
`AtmStarsOn`, `AtmCloudsOn`, `LensFlareOn`.

What it holds is one or two **day cycles**: lists of keyframes, each stamped
with an hour and a minute, carrying the colours and intensities the sky takes
at that moment and the weather event that fires there. All 29 shipped files
parse to the byte (*measured*).

### Layout

Status: *read*.

The deserialiser is an unoptimised run of `MFile` reads, so the order reads
straight off it: the file at `Terrain.dll:0x100672d0`, a section at
`0x100660c0`, a keyframe at `0x10066230`, and the 32-byte time they all use
at `0x10086570`.

```
int32   -1                          magic
int32   5                           version
int32   section count, 1 or 2
for each section:
    int32   1                       section version
    int32   keyframe count
    time    23:59                   read, never asked for
    time    the day length          hours and minutes of real time
    keyframe x count
time    the clock's start           section, hour and minute
int32   0                           read, never asked for
int32   0 or 1                      the sky's sixth parameter, never read
```

and one keyframe is

```
int32   3                           keyframe version
time    the keyframe's clock stamp
int32   the event opcode            0..9
88 bytes                            22 slots: BGRA colours, two float32
6 x string                          the object's name in the first
float32[4]                          the sun's two extents, the light, the weather
int32 n, n x string                 up to four effect names
```

A **time** is six `uint32` and eight more bytes. Three of its fields are ever
asked for: the section at `+0`, the hour at `+0xc` and the minute at `+0x10`.
A **string** is an `int32` length followed by that many bytes with no
terminator.

The keyframe reader also takes **version 2**, which has no effect list, and
**version 1**, which stores twenty slots and makes slots 20 and 21 from slot
19 at 0.3 a channel; both print *"Warning! Atmosphere file version is not up
to date"*. Every shipped keyframe is version 3 (*measured*, 656 of 656).

After loading, `0x10067500` bubble-sorts each section by `hour * 60 +
minute`. All 35 shipped sections are stored in order already (*measured*).

### What the numbers are

The 88-byte block is **colours stored BGRA** — the same DirectDraw convention
as the textures — with slots 5 and 6 read as floats. Every slot but two
has a *read* destination; see
[the table of properties](dome.md#how-a-keyframe-reaches-the-sky).
Reading them that way produces coherent, art-directed skies:

| mission | brightest keyframe | slot 1 | slot 7 | slot 18, the clouds |
|---|---|---|---|---|
| CAMPAIGN.00 | 07:00 | `#afa5dc` | `#d7d7ff` | `#f0f5ff` |
| CAMPAIGN.01 / Mission.01 | all five equal | `#962800` | `#ff6312` | `#821800` |
| CAMPAIGN.02 | 06:00 | `#7bab0f` | `#ebff77` | `#ffff00` |

— a pale violet daylight, a red sunset, and a toxic green world under yellow
cloud.

The four floats (*read*, `0x1006ac9a`, `0x1007dfdf`, `0x1006ce00`):

| float | what | shipped |
|---:|---|---|
| 1 | the sun sprite's extent across | 2.2 almost everywhere |
| 2 | the sun sprite's extent up | 2.0 almost everywhere |
| 3 | the light: the sun object's main light is slot 19 × this | 0.0 to 5.0 |
| 4 | the running weather's intensity | 0 unless a spell runs |

**The light fades out as a body sets.** On all 66 sun and moon windows with
keyframes inside, the third float at the start and at the stop is no higher
than anywhere between — 0.0 to 0.2, against up to 5.0 (*measured*; control,
with each keyframe given the opcode of the one after it, 0). On `CAMPAIGN.04/Mission.01` it runs 0.1 at the sun's
start at 00:20, 5.0 at 06:48, and 0.1 again at its stop at 13:58. Between a
body's stop and the next one's start it stands at 1.0 on many files, where
no body is up to use it.

### The sibling `sky.wea` — the slot index is the role

Plain text in the same format model wears use, and **the position in the list
is what the entry means**. All 29 missions fill the same nine slots in the
same order:

| slot | role | example | constant across missions |
|---|---|---|---|
| 0 | nebula | `ENV_NEBULA_0` | four variants |
| 1 | stars | `ENV_STARS` | **yes** |
| 2 | clouds | `ENV_CLOUDS` | four variants |
| 3 | sun | `ENV_SUN_3` | five variants |
| 4 | moon | `ENV_MOON` | four variants |
| 5 | lens flare | `ENV_FLARE_00` | **yes** |
| 6 | lens flare | `ENV_FLARE_01` | **yes** |
| 7 | snow | `SNOWFLAKE`, `DUST_ADD` | two variants |
| 8 | rain | `RAIN_DROP` | **yes** |

Not one of those names is in `Textures.lib`. They are **material** names, and
they go through `Material.lib` exactly as the terrain's layers do — all
**261 slot names across the 29 missions** resolve that way.

### A material picks a sub-image as well as a texture

The byte immediately before a material entry's texture name is `0xFF` on 427
of the 905 materials and a small number on the rest. `0xFF` means *the whole
texture*; anything else is a cell of a sprite sheet, an index into the
texture's own `Page` table of rectangles
([02-texm.md](../../02-texm.md#the-page-chunk--a-textures-own-sub-images)).

The sky is where this is unmistakable. `SUN.0` is one 256-pixel image holding
a sun corona in its top-left quarter and a rocky moon in its bottom-left, and
**`ENV_SUN` asks for cell 0 while `ENV_MOON` asks for cell 2** — which is
exactly where each one is. `SUN1.0` holds four bodies, three stars and a moon;
its three `ENV_SUN_*` materials name cells 0, 1 and 3, the three stars, and
leave cell 2, the moon, alone. `SUN3.0` holds a star and three planets, and
its three `ENV_MOON_*` materials name cells 1, 2 and 3 — the planets.

`ENV_SUN_2` and `ENV_MOON_5` both name `SUN4.0`, with cells 4 and 5. Its table
holds six rectangles, no grid: four strips 64 wide and 128 high in the left half,
0 to 3, and two squares of 128 in the right, 4 above 5, where `SUN4.0`'s two
sprites sit (*measured*). A reader falls back to the whole texture for an index
a table does not hold; no shipped cell is one.

## How long a day lasts

Status: *read*, and *measured*.

The second time in each section header is **how long that section's day
lasts in real time**. For the first section its hour and minute sit at file
bytes **64 and 68**. 21 of the 29 missions run a day in a quarter of an hour:

| hours, minutes | seconds | files |
|---|---|---|
| 0, 15 | 900 | 21 |
| 0, 40 | 2400 | 3 |
| 0, 20 | 1200 | 2 |
| 0, 9 | 540 | 1 |
| 24, 0 | 86400 | 2 |

The chain is traced to the byte. The section reader keeps the time at
section `+0x40` (`0x10066111`); the reader interface's slot 4 (`0x100695b0`)
returns its hour and minute from `+0x4c` and `+0x50`; `CAtmData::CAtmData`
(`0x1006a070`) keeps `hours * 3600 + minutes * 60` per section and hands the
array out as its slot 3 (`0x1006a5d0`).

A keyframe's 24-hour stamp is mapped onto its section's day linearly, in
integers — `clock_seconds * day_seconds / 86400` (`0x1006d460`) — so on a
15-minute day noon falls 450 seconds in.

The two files declaring a full **24 hours** are the check: a sky that keeps
real time never visibly moves, and those two carry **5 keyframes against a
minimum of 12** everywhere else.

### A file's sections are played one after another

Status: *read*.

Six files carry a second section, and nothing chooses between them: **the
atmosphere plays section 0's day, then section 1's, then section 0's again.**

- `CAtmosphere::CAtmosphere` sums every section's day length into one cycle,
  in milliseconds, at `+0x150` (`0x1006efcd`).
- A position on the clock is a pair, *(section, seconds into its day)*.
  `CAtmData::GetTimeDiffInSec` (`0x1006a850`) measures from one position to
  another forward only: out of the first section, through every section
  between, into the second, wrapping round the whole cycle.
- Each takt (`CAtmosphere::SendMsg`, message 6 subcode 1, `0x10070040`) takes
  the time since the atmosphere's epoch modulo the whole cycle, and walks it
  through the sections from section 0.

So a two-section file is a **two-day cycle**. Both sections of all six run
00h to 24h, and in five of them the second reuses 16 of the first's 17
distinct colour blocks at different times (*measured*). The difference is
the weather: on five files the second day rains from 04:40 to 09:00.

## The sky's clock

### Where the clock starts

Status: *read*, and *measured*.

The time that closes the file is the start. `0x1006fab0` asks `CAtmData`
(slot 7, `0x1006ec00`) for it, which asks the reader (slot 5, `0x10069630`)
for its section, hour and minute. It scales the stamp by that section's day
length and measures from *(0, 0)* to it; `CAtmosphere::CAtmosphere` keeps the
answer × 1000 at `+0x14c`. The component's slot 6 (`0x10070330`), given the
game time, sets the epoch that far back, and resets the last event position
to *(0, 0)*.

*Measured*, all 29 files start in section 0:

| start | files |
|---|---:|
| 01:30 | 10 |
| 00:30 | 6 |
| 01:00 | 6 |
| 01:20 | 5 |
| 09:55, 09:45 | 1 each, the two 24-hour skies |

Every one of them is inside the sun's window, so **every mission opens with
the sun up**. Mission 01 starts at 01:30 of a 900-second day: 56 seconds in.

Because the last event position starts at *(0, 0)*, the first takt fires every
event stamped before the start — the sun's start at 00:30 included — so the
bodies and weather due by then exist as the mission begins.

**The briefing does not stop it** — *read*, and *measured*. The clock is
`World3D.dll`'s game time less the epoch: message 6's subcode 1 carries the game
time, and the atmosphere's takt measures from its `+0x144` (`0x100700b1`). That
time stands still only through `World3D`'s `PauseGameTime`, which `iron3d.dll`
calls, with `ResumeGameTime`, from one routine (`0x1005f620`; the imports' only
calls are its two thunks) with five callers:
the game menu (`0x100656d3`), the help screen opening and closing (`0x10067895`,
`0x10067935`), the Pause key (`0x100710e9`, through `0x1008d830`) and Esc with
the interface's pause byte set (`0x1008d85c`). The briefing's start
(`0x10031130`) calls none of them, and in its state 5 the Pause key's case
answers at once ([21-briefing](../../21-briefing/evidence.md#when-it-runs)). So the
briefing's seconds count on the sky, as the recordings' skies show
([21-briefing](../../21-briefing/evidence.md#the-world-meanwhile)), and so
does the loading before its camera's first frame: Mission 04's colours put the
sky's clock 2.2 to 2.6 s past the camera's
([11-effects](../../11-effects/evidence/sprites.md#a-lamp-burns-by-night)).
The nebula's slide is not on this clock but on the machine's
([The layers drift](dome.md#the-layers-drift)).
openparkan's sky reads the play's clock, which runs under the briefing with the
units paused and the hero not, and Esc leaves it where it stands: its cockpit
opens on the sky the briefing has carried on to, as the game's does, and
`--skip-briefing --ticks N` is a briefing skipped at once. Its clock starts with
the camera's, without the loading.

Two other ways to move the clock are in the code. `CAtmosphere::SetObjectState`
(`0x10070520`) writes `+0x14c` from a four-byte state record, and **a load is
what calls it** (*read* 2026-12-18): the world's load hands each object its saved
state through slot 18 (`World3D.dll:0x1000a0a6`), and the sky's is its place in
its day cycle in milliseconds, written by slot 17 (`0x10070480`), so a load puts
the sky back where it stood ([17-saves](../../17-saves/)). The interface at `+0x130`
has a slot 9 (`0x100705a0`) that jumps the clock to a given *(section, seconds)*
and runs a takt; who calls it is not established.

### How a keyframe's clock becomes an event time

```
t = (hour * 3600 + minute * 60) * day_seconds / 86400
```

in integers, where `day_seconds` is **the keyframe's own section's declared
day length** (`CAtmData` slot 3, `0x1006a5d0`, called by the collector at
`0x1006d510`).

**The product is 32 bits** (*read* 2026-12-18). A two-operand `imul` keeps its low half and an
unsigned `div` takes that over 86400 (`0x1006d545`–`0x1006d553`; the same at `0x1006d248`,
`0x1006d3a8`, the lifetime search's `0x1006dee5`, `0x100707bc` and the clock's start,
`0x1006fb29`). Only a day of more than 49710 s overflows, and only the two 24-hour skies have
one. There a stamp past 13:48:30 wraps: 20:00 falls at 06:11:29, 21:00 at 07:11:29, 22:00 at
08:11:29 and 24:00 at 10:11:29. That is 8 of the 656 keyframes (*measured*). So on those two
skies the 24:00 stop fires and counts, and the sun up as the clock opens is the second, low and
setting ([11-effects](../../11-effects/evidence/lights.md#what-lights-the-prologues-ground)).

A keyframe fires when the clock passes it: `GetEvents` takes the keyframes
with `from <= t < to` between the last position and the current one; a span
that leaves its section is split at the section's end and continued from the
start of the next (`0x1006d740`). A takt only asks when at least a second has
passed (`0x1007026c`). A keyframe stamped 24:00 has `t` equal to the day
length and never fires: 27 of the 29 carry opcode 7 anyway. The other two are
the 24-hour skies' closing sun stops, and those wrap to 10:11:29 and fire, as above.

## Events

Status: *read*, and *measured*.

### The ten opcodes

`Terrain.dll`'s factory is a five-way switch — **SUN, SKY, RAIN, SNOW,
LIGHTNING** — allocating classes of 0x9e8, 0x560, 0xc0, 0xb8 bytes and one
more. `CAtmosphere`'s event handler at `0x1006fbb0` dispatches a type through
a jump table at `0x10070024`, and each case copies that type's name into a
buffer for its log line:

| | 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|
| | `SUN` | `SKY` | `RAIN` | `SNOW` | `LIGHTNING` |

`CAtmData::GetEvents` (`0x1006dc10`) dispatches on a ten-valued opcode through
the jump table at `0x1006e829`, and each case **writes** a phase and a type
into a 20-byte event record — `{phase, type, two words of position, a pointer
to a parameter block}`:

| opcode | | opcode | | opcode | |
|---:|---|---:|---|---:|---|
| 0 | start `SUN` | 1 | stop `SUN` | 2 | *nothing* |
| 3 | start `RAIN` | 4 | stop `RAIN` | | |
| 5 | start `SNOW` | 6 | stop `SNOW` | 7 | *nothing* |
| 8 | start `LIGHTNING` | 9 | stop `LIGHTNING` | | |

**2 and 7 share the switch's default and do nothing**, and **`SKY` has no
case**: the sky is created directly by `CAtmosphere`, with a hardcoded `1`,
so every mission has one and no keyframe has to ask. Phase **0 is the create
side**: the handler that takes it resolves the type name, looks the object
up, and warns *"Atmosphere object already exists - %s"*.

What each start case hands its object:

| start | parameter block | from the keyframe |
|---|---|---|
| `SUN` | lifetime, azimuth, tilt, `sky.wea` slot | the name, compared with `"sun"` |
| `RAIN` | **8** and a sound name | the first effect name, or *"Rain background sound not specified"* |
| `SNOW` | **7** | nothing |
| `LIGHTNING` | an effect name | the first effect name, or *"Lightning effect not specified"* |

The two constants are *read*; that they are `sky.wea` slots is *derived*:
they are the rain and snow entries of `SLOT_ROLES`, as the sun's 3 and 4 are
its sun and moon.

### The opcode is the word ahead of slot 0

The collector (`0x1006d460`) fills a 0x98-byte event record from each
240-byte runtime keyframe (the filler is `0x100692d0`); the runtime keyframe
is the file's keyframe as the reader lays it out, time at `+0x8`, the
opcode word at `+0x28`, slot 0 at `+0x2c`. The filler copies `+0x28` to the
record's `+0x00` (`0x100694bd`), and that is the word `GetEvents` switches on.

*Measured*, over the shipped keyframes:

- the sun and the moon are named on 140 keyframes, and **138 carry opcode 0
  or 1**; the other two are the middle keyframes of the two 24-hour skies,
  which name the sun on all five keyframes. Control: the same word read
  off the next keyframe gives 11;
- all **9 rain starts** name `atm_rain1.wav` first and all **8 lightning
  starts** name `env_lightning` first — the two things `GetEvents` refuses to
  run without;
- **every start is stopped later in its own section**: sun 37 of 37, moon 33
  of 33, rain 9 of 9, snow 9 of 9, lightning 8 of 8.

`env_lightning` is an effect name, not an object name: it sits in the counted
list with the rain sound, never in the six name strings.

### Where a shower stops, and snow

**A shower stops at its stop opcode** — 4 for rain, 6 for snow, 9 for
lightning — on a keyframe that names nothing, which is why a stop was never
found by name. *Measured*:

| weather | missions | spells |
|---|---:|---|
| rain | 8 | 04:40–09:00 on seven (the second day on five of them), and Single.01's 05:40–11:00 and 01:30–22:50 |
| snow | 7 | 00:00–23:59 on six, and three spells on `CAMPAIGN.05/Mission.01` |
| lightning | 8 | 00:01–23:58 on six, 05:10–08:30 and 02:40–21:10 |

**Snow is shipped.** No keyframe *names* it; snow needs no name. The six missions that snow all day —
`CAMPAIGN.03`'s four, `Multi.01` and `Multi.03` — are exactly the six whose
`sky.wea` puts `DUST_ADD` rather than `SNOWFLAKE` in its snow slot: a dust
storm the length of the day, with lightning through it. `CAMPAIGN.05/Mission.01`
snows `SNOWFLAKE` three times.

The **fourth float** is what the weather runs at: rain and snow take it with a
colour made from slot 19, lightning takes it alone (`0x1006ce00`,
`0x1006cd81`, `0x1006cef8`). It is non-zero on 137 keyframes, all inside a
spell or on its stop, and 0 on all 495 outside one (*measured*).

## How the sun and the moon cross the sky

### Where the sun stands, and it is not in a file

Where a body stands is in no file:
**`CSun`'s two angles are constants in `Terrain.dll`**, and the only thing the
mission chooses is *when* the sun is up.

On the start-`SUN` opcode `GetEvents` compares the keyframe's first name
against the literal `"sun"` and fills a four-`int32` block in the DLL's own
data from that one test:

| field | `name == "sun"` | anything else | what `CSun` does with it |
|---|---:|---:|---|
| +0 | the sun's lifetime | the moon's | `× 1000`, kept as milliseconds |
| +4 | 90 | 0 | × π/180 → `this+0x30`, an azimuth |
| +8 | 30 | 50 | × π/180 → `this+0x34`, a tilt from the zenith |
| +C | 3 | 4 | the `sky.wea` slot to draw with |

The event record carries a pointer to that block at `+0x10`, and
`CreateAtmosphereObject` hands it to the constructor. Everything below falls
out of those four fields.

**The fourth field is the slot table.** 3 and 4 are `sun` and `moon` in
`SLOT_ROLES` — read out of `sky.wea` quite separately, from the nine slots all
29 missions fill in the same order. The engine and the data agree on the
index without either having been derived from the other.

**The two angles are an azimuth and a tilt.** `CSun::Render` builds
`Rodrigues(axis = (cos A, sin A, 0), B)` and multiplies it by a rotation of
`A` about the vertical, which is `Rz(A) · Rx(B)` (`0x1007d2e3`), and keeps it
at `this+0x38`. Its third column is `(sin A sin B, −cos A sin B, cos B)`. So:

| | azimuth | tilt | third column (game axes, z up) | above the horizon |
|---|---:|---:|---|---:|
| sun | 90° | 30° | (0.5, 0, 0.866) | **60°** |
| moon | 0° | 50° | (0, −0.766, 0.643) | **40°** |

### The body travels that matrix's arc

Status: *read*.

The two angles are never rewritten, but they place an **arc**, not a body.
Every takt the sun object's slot 3 (`0x1007ed40`) takes the fraction of its
lifetime that has run — `(now − this+0x28) ÷ this+0x2c`, clamped to 1
(`0x1007ed4c`–`0x1007ed85`) — forms

```
θ = (1.2 × fraction − 0.1) × π
```

from the constants `1.1` and `−0.1` (`0x1009bb48`, and `0x1009c1ac`, which sits
immediately past the object's vtable), writes `(cos θ, 0, −sin θ)` to `this+0x78`
(`0x1007edc9`) and turns it through the matrix at `this+0x38` (`0x1007ede6`).
The result is the direction the body's **light travels**:

```
(cos A cos θ − sin A sin B sin θ,  sin A cos θ + cos A sin B sin θ,  −cos B sin θ)
```

At θ = 90° — halfway through the lifetime — that is the third column negated,
so the table above is where each body stands at the **top** of its arc. The
ends, θ = −18° and θ = 198°, put the body below the horizon: −15.5° for the
sun, −11.5° for the moon, the same at both ends (*measured*, from the two
angles). **The sun rises, crosses and sets**, on a plane the azimuth and the
tilt tip out of the vertical.

**And that is where the flare's second gate comes from.** It ramps on the
height of that same vector — `this+0x78`, whose third component is the `+0x80`
the gate negates and compares — between `cos 60° = 0.5` and `cos 30° = 0.866`.
Negated, the height is `cos B × sin θ`, which peaks at `cos B`: the sun's peak
*is* `cos 30°`, to the last bit, so it reaches exactly the top edge of the ramp
at its zenith and falls off it as it rises and sets; the moon's peak of 0.643
gives 0.390 and never more. The two gate constants were chosen to bracket the
two bodies at their highest, which is what identifies what the gate measures.

That also settles what `CSun` does with the lifetime it is handed: it is the
**span of the crossing**. Mission 01's sun has 525 seconds of a 900-second day
to cross, and its moon 300.

What the mission does choose is **when**, and the data backs the reading.
**33 of the 35 shipped sections hold exactly one sun window and one moon
window**, opcode 0 to opcode 1 — the sun up from about 00:30 to 14:30, the
moon from 15:30 to 23:30. **No section has them up at once**, which is what
makes two arcs only a quarter turn apart coherent: they are never
in the sky together. The other two sections are the 24-hour skies, which run
the sun twice and never the moon.

### A body's lifetime

On a `SUN` start (`0x1006dcb7`), `GetEvents` looks for the body's end
itself, testing each keyframe's record for opcode 1 (`0x1006de7b`): the
**first stop-`SUN` keyframe at or after the start**, in the start's section
and then the later ones, and before the end of the cycle — the last
section's full day. It **does not wrap back to section 0**, and a
stop stamped 24:00 lies on that end and does not count. The lifetime is the
forward distance between the two positions. When nothing is found the block
keeps whatever the previous search left. No shipped start leaves it so: the
second sun start of the two 24-hour skies, with their stamps wrapped, finds the
24:00 stop, 7200 s on, and every other finds a stop of its own.

Mission 01's sun is given 525 seconds (00:30 to 14:30 of a 900-second day)
and its moon 300 (15:30 to 23:30). What `CSun` does with the lifetime once it
has it (`× 1000` at `+0x2c`) is **pace the body across the sky**: the fraction
of it that has run is θ along the arc
([above](#the-body-travels-that-matrixs-arc)). The clock it measures
against is `this+0x28`, stamped by the object's slot 2 from the time its caller
hands it (`0x1007d168`). It is **the game time
at which the keyframe fell** (*read* 2026-12-18): the handler that makes an object asks
`CAtmData`'s slot 6, `GetTimeDiffInSec`, for the whole seconds from the event's keyframe to the
clock's position now, and hands the new object's slot 2 the game time less that × 1000
(`0x1006ff6e`–`0x1006ffe1`). So a body the first takt makes for a keyframe before the clock's
start is as far along its arc as its keyframe puts it, as openparkan has it
(`parkan_sim::sky::bodies_aloft`).

## What the sun and the moon look like

### The sun and the moon are drawn

Everything a body's sprite needs is read, and openparkan draws it. The
pieces come together from different places:

- **Which body, and when.** The start-`SUN` opcode names it, and it is up for
  its lifetime ([above](#a-bodys-lifetime)).
- **Where it stands.** Its own arc, from the fraction of that lifetime that has
  run ([above](#the-body-travels-that-matrixs-arc)).
- **What it draws with.** Its `sky.wea` slot — 3 for `sun`, 4 for anything
  else — which is a **material** name, and the material names both a texture
  and a **cell** of it ([above](#a-material-picks-a-sub-image-as-well-as-a-texture)).
- **How big.** The keyframe's first two floats, its extent across and up.
- **What colour.** One for all four corners: the sprite's stream block gives its
  diffuse as `CSun +0x95c` with a stride of 0 (`0x1007cd98`–`0x1007cdaa`), which
  is property 5, **slot 17**, and its specular as the `0xff000000` at `+0x960`
  (`0x1007cd7e`), no fog. The item is filed with flags `0xc` (`0x1007e69d`),
  pre-transformed and unlit like the sky's quad, so that colour is all it has
  beside its texture. *Measured*: slot 17 is black on 12 of the 545 keyframes
  that lie inside a body's window and on 72 of the 111 that lie outside every one
  ([below](#a-black-slot-17-and-a-bodys-window));
  the commonest of the rest are a mauve `(130, 115, 162)`, an orange
  `(255, 74, 0)` and a pale `(255, 235, 210)`. Its alpha is the one the flare's
  lift of the main light reads ([below](#the-lens-flare)), 255 on 197 of the 656
  and 50 or less on 249.
- **And the colour and the alpha both reach the frame.** The constructor gives the
  sprite's material block render phase **2** (`0x1007cabf`, the shade's slot 7,
  `0x10042850`, whose `+0x192c` is 2 on a device with that phase and 1 otherwise,
  `0x10041198`–`0x100411ad`); slot 16 of the shade copies the block to the item
  (`0x1002852f`), and the item's `+0xc8` is what `SetPhase` is handed (`0x10030386`). Phase 2
  is `Ngi32.dll`'s records 2 and 3 (`0x10034cb0`, `0x10034b30`), and either way the stage
  **modulates both**: colour texture × diffuse, alpha texture × diffuse. So under the
  material's blend 4 the disc is

  ```
  frame = T.rgb × slot 17's rgb × a + frame behind × (1 − a)        a = T.a × slot 17's alpha
  ```

  which is what the keyframes are written for: on C00 M01 the sun comes up an orange at 50
  of 255 and stands (255, 245, 230) at 255 by mid-morning. A black slot 17 never paints a
  black disc (*measured*): of its 84 keyframes the 54 at 255 lie outside every body's
  window, and the 30 others carry an alpha of 0
  ([below](#a-black-slot-17-and-a-bodys-window)). The flare's two blocks take the same phase (`0x1007cbc4`, `0x1007ccc9`), which is the control: its intensity
  is an alpha on its vertices and nothing else (below), and it would do nothing otherwise.

  *Seen*: C02 M03's sun at briefing time 10 s, slot 17 at (228, 239, 39) and 114 of 255
  between its keyframes, against "Part 4" (Qqs8_i9IeUU, 0:42), mean colours over the same
  areas with the video's own matrix, the sky's as the control:

  | area | recording | openparkan |
  |---|---|---|
  | the disc's core | (143, 183, 34) | (142, 185, 34) |
  | its lower edge | (136, 173, 36) | (143, 181, 36) |
  | its left limb | (114, 161, 33) | (123, 170, 34) |
  | the brightest pixel in it | (162, 192, 44) | (163, 192, 39) |
  | the sky to the right | (106, 152, 35) | (109, 154, 38) |

### A black slot 17 and a body's window

Status: *measured*.

**A body is up from the keyframe that starts it to the keyframe that stops it.** The start
opcode's handler makes the object and the stop's deletes it — *"Unable to delete atmosphere
object"* is its panic (`CAtmosphere::HandleEvents`, `0x1006ffe6`–`0x1007000d`) — and the
lifetime only paces the arc ([above](#the-body-travels-that-matrixs-arc)). Counted that
way, both keyframes inside, over the 656 of the 29 files:

| window | inside | black inside | outside | black outside |
|---|---:|---:|---:|---:|
| **start to stop**, what the object lives through | 545 | **12**, all at alpha 0 | 111 | **72**: 54 at 255, 18 at 0 |
| start and lifetime | 541 | 12 | 115 | 72 |
| any start opcode's window, the weather's too | 576 | 31: 24 at 0, **7 at 255** | 80 | 53 |

The first is the one the claim rests on, and `openparkan verify` counts it. The second
differs from it on four keyframes and on no black one: the 22:00 sun start and the 24:00
stop of the two 24-hour skies. That row takes the stamps whole, and a stop at 24:00 taken whole
is one that never fires and that a lifetime does not count
([A body's lifetime](#a-bodys-lifetime)); the game wraps those two skies' late stamps, and the stop
fires ([How a keyframe's clock becomes an event time](#how-a-keyframes-clock-becomes-an-event-time)).
All twelve black keyframes inside a window are its first or its last — six starts and six
stops, none strictly between — and each carries an alpha of 0, so where a body's window opens
or closes on black, the body comes up out of nothing or goes back to it, its colour and its
alpha meeting 0 together.

**The third is the control.** It asks every start opcode's window, rain, snow and
lightning with the bodies, and the six skies that snow `DUST_ADD` or storm all day put whole
days "inside": 31 of 576. Its 7 black keyframes at 255 inside a window are all in a weather
window and in no body's. So the same scan, asked where a window does not mean a body, finds
black at 255 inside, and asked where it does, finds none.

**The cell matters.** `ENV_SUN_3` names `SUN1.0`, which holds **four** bodies; a
quad taking the whole sheet draws all four at once, in a square. *Measured* over the 29 shipped files: every slot 3
resolves to an `ENV_SUN*` material and every slot 4 to an `ENV_MOON*` or
`ENV_SUN*` one, and all of them carry **blend mode 4**,
`SRCALPHA`/`INVSRCALPHA` ([07-objects](../../07-objects/)), so a body is blended
on its texture's alpha and not added.

**The extents are a factor, not a length.** *Measured* over all 656 keyframes:
across runs 0.4 to 3.3 and up 0.4 to 3.0, and **across is at or above up on all
656**, so a body is never drawn taller than it is wide. Nothing that small is a
world size.

**The base they scale is an angle, and it is 0.325 radians** — *read*. The takt
takes camera slot 27 and multiplies it by 0.325 and then by 0.5
(`0x1007dfdf`); the products are the sprite's two half-extents, and the four
corners it writes at `CSun+0x21c`..`+0x278` are **screen pixels** at *z* =
0.999, the same pre-transformed quad the sky's first draw uses. **Camera slot
27 is pixels per radian**: `CCamera`'s slot 27 (`0x100851c0`, vtable
`0x1009c620` installed at `0x10083a2b`) asks its view for the viewport
rectangle (slot 15, `0x100820c0`, the four ints at view `+0x10`), takes
`right − left`, and divides it by the view's field of view (slot 17,
`0x10082120`, the float at view `+0x234`, which the view's projection puts at
`+0xc` of the 100-byte camera block, `0x10081a92`). That field really is an
angle in radians: `Ngi32` halves it and takes its sine and cosine
(`0x10007055`, `ngiGetSinCos`), writing `cos(fov/2)` into the projection's
`m[0]`, `(width/height)·cos(fov/2)` into `m[5]` and `sin(fov/2)` into `m[11]` —
a cotangent projection with a full horizontal field of view of `fov`. The
reflection camera sets it to **1.7 rad**, 97°, at `0x1001ffd7` (view slot 10,
`0x10081f60`; the constructor's default is 1.0), and the hero's camera part
hands its view 1.3 ([30-turrets](../../30-turrets/),
[11-effects](../../11-effects/evidence/particles.md#an-instances-level)); what
follows does not turn on it.

The screen width and the field of view therefore cancel: a body's **half-width
is `extent × 0.1625 radians`**, whatever the resolution and whatever the view
is set to. A body at extent 1 is **18.6° across**, and the shipped 0.4 to 3.3
span **7.4° to 61°**. The sheets hold **planets** as well as suns, which a sky
hangs large. The game lays the angle out
linearly in pixels (it is a pixels-per-radian scale, not a tangent), so a body
near the edge of a 97° view is drawn a little smaller than a true projection
would draw it.

## The lens flare

`CSun::RenderFlare` is short and reads straight through. It strings **twelve
sprites along the line from the sun's position on screen through the centre of
the screen**, taking each one's place, size, colour and texture from four
parallel tables in `Terrain.dll`'s data:

| # | position | size | colour | texture |
|---:|---:|---:|---|---:|
| 0 | 1.2 | 0.2 | `#FFB090A3` | 0 |
| 1 | 0.7 | 0.3 | `#FF5A58BB` | 0 |
| 2 | 0.5 | 0.2 | `#9630BE52` | 1 |
| 3 | 0.2 | 0.1 | `#96C93432` | 1 |
| 4 | 0.0 | 0.1 | `#FF30BE52` | 0 |
| 5 | −0.2 | 0.3 | `#96969664` | 1 |
| 6 | −0.3 | 0.3 | `#FFB090A3` | 0 |
| 7 | −0.5 | 0.7 | `#FF7C6BC9` | 0 |
| 8 | −0.6 | 0.4 | `#96306452` | 1 |
| 9 | −0.8 | 1.0 | `#FF0B17B9` | 0 |
| 10 | −1.0 | 0.3 | `#FFB626B1` | 0 |
| 11 | −1.1 | 0.2 | `#FF7CC5C9` | 0 |

Position 1 is the sun itself and 0 the middle of the screen, so the chain
starts just past the sun and runs out the far side. A ghost's half-size is
`0.25 * (viewport width / 2) * size` (`0x1007d643`–`0x1007d656`), and its corners
stand that far either side of its middle, which makes the largest of them, size 1.0, a
**quarter of the screen across**. The colours are `D3DCOLOR` constants; the engine
scales **only their alpha** by the flare's intensity and leaves the RGB alone,
which is visible in the helper that does it — it shifts the top byte out,
multiplies, and ORs the other three back unchanged.

**The texture column is `sky.wea`'s slot 5 and slot 6, in that order** (*read*).
`RenderFlare` branches on the column into `CSun`'s material block `+0x11c` when
it is 0 and `+0x19c` otherwise (`0x1007d753`), and the constructor fills those
two from the slot list by index: `push 5` into `+0x11c` (`0x1007cb05`) and
`push 6` into `+0x19c` (`0x1007cc0a`) — the same 0x80 block stride the sky's
own materials use. So the eight ghosts on texture 0 draw `ENV_FLARE_00` and the
four on 1 draw `ENV_FLARE_01`, which the names had already suggested.

Both are cells of `SUN.0`, the same 256-pixel sheet the sun and the moon come
from: cell 1 is a soft disc whose alpha peaks at **25 of 255** and cell 3 a
brighter one peaking at 146 (*measured*). Added over a daylit sky the chain is
faint on purpose — rendering a frame with and without it moves 88579 of the
2359296 bytes of a 1024×576 capture, over 240 rows, by at most 19.

Intensity has two gates. The first: the flare is off
once the sun is more than **15°** off the view axis, ramps linearly to full
on-axis, and the ramp is then squared. The second ramps on **how high the body
stands at that moment**, which rises and falls as it crosses — see
[above](#the-body-travels-that-matrixs-arc). Both sets of cosines
are cached at load from constants of 15, 30 and 60 degrees.

The whole flare is skipped when the first gate falls below **0.1**. The same
gates also **brighten the sun's main light**, not its sprite: the colour handed to the light manager (`0x1007eb9e`) is
`lerp(c, 5c, gate1² × gate2 × slot 17's alpha / 255)` (`0x1007ea14`), so a
sun on the view axis lights the scene at up to five times its colour.

**And it needs a clear line to the body** — *read* 2026-10-31, one of the face filters of
[07-objects](../../07-objects/evidence/meshes.md#the-filters-the-first-enumeration-could-not-see).
The draw asks the world's slot 7 for the first face from half a metre out of
the eye (`0x1007e2a0`–`0x1007e3f4`, the direction made unit by `g_FastProc`'s `+0x34`, the 0.5
at `0x1009a1fc`) towards a point along the body's way (`0x1007dd5c`–`0x1007dd8c`,
`0x1007de64`), with a request of its own, {`0x41a`, 0, 0, 0, 0, `0x20`}, kept at `CSun +0x9c8`
(`0x1007c8d7`–`0x1007c913`) and translated into the query's filter (`0x1007e377`–`0x1007e3a1`).
Any face takes the flare away and the lift with it: the answer's 0 goes to the same plain
colour the infrared takes (`0x1007e4ca`, `0x1007e7d4`, `0x1007eba3`). So a sun behind a hill,
a building or a tree throws no flare and lights the scene at its own colour. The record leaves out no object,
so neither does a sun behind the frame of the machine the player sits in
([11-effects](../../11-effects/evidence/sprites.md#how-often-the-point-is-tested-and-what-the-ray-meets)).

**The point stands half the camera's far plane off the eye** — *read*. The draw is handed the
camera it draws for and asks its slot 7 for the camera's parameter block (`0x1007d9a1`;
`CCamera`'s `0x10084910` copies the eight words at its `+0x13c` out, the sixth refreshed from
the view's field of view first), and `ebp − 0x60c` is that block's fifth word, `+0x10` of the
block, `CCamera +0x14c`. Its fourth, fifth and sixth go to the draw's own projector together
(`0x1007f290`, into its `+0x50`, `+0x54` and `+0x58`), and the projector's point test names
them: it takes a point only with *near* ≤ depth ≤ *far*, `+0x50` and `+0x54`, and writes its z
as *far* (depth − *near*) ÷ (depth (*far* − *near*)) (`0x1008bca0`), the perspective depth,
where `+0x58` is halved and its tangent taken (`0x1007f2d6`, an `fptan`) as a field of view's
is; its defaults before the camera's are 1, 100 and 1 (`0x1007d9f2`–`0x1007da06`). So the
length is the far plane, and the ray's end is `eye − ½ far × travel`, the body's travel a unit vector
(`0x1007dcca`–`0x1007dd8c`, `0x1007de64`). That gives the order of a camera's three values
too: the block's `+0xc`, `+0x10`, `+0x14` are near, far and
field. The cameras give it:

| camera | made at | near, far, field | the ray's reach |
|---|---|---|---:|
| a unit's own, its class-4 component | `Control.dll:0x10023937`, values 0–2 | 0.1, **1000**, 1.3 on all 61 | **500** |
| the outer camera | `iron3d.dll:0x10038b5e` | 0.5, **700**, 1.3 | **350** |
| command mode's two | `iron3d.dll:0x10036dba` | 3, **700**, 1.04 | **350** |
| the briefing's | `iron3d.dll:0x10031532` | 3, **700**, 1.04 | **350** |

So the flare looks no further for a hill than 500 from the cockpit and 350 from behind or
above: a ridge further off than that leaves the sun its flare. openparkan asks the same, half
the far of the camera it draws through (`parkan_sim::sky::sun_ray`).

**Only a scene camera's own frame gets it.** `RenderFlare` returns at any
camera type but 0 (`0x1007d558`), and the sun's draw returns at once in a
camera of type 2, body and all (`0x1007d8f6`): the water's mirror has no flare
and, as the install runs it, no body
([Which cameras draw what](dome.md#a-cameras-type-is-its-name)). And with the
camera's infrared on the draw puts the body up and then passes over the whole
of the rest — the gates, the flare and the lift — handing the light manager
the plain colour instead (`0x1007e7ee`–`0x1007e7f9`, `0x1007eba3`,
[What the infrared does to a frame](colour-and-fog.md#what-the-infrared-does-to-a-frame)).

## The light they give

### What the sun does with its seven values

The sun case (`0x1006ac9a`) makes seven values, and `CSun`'s setter stores
them (`0x1007ef10`):

| property | value | `CSun` | used by |
|---:|---|---|---|
| 0–2 | slot 19's R, G, B ÷ 255 × the third float | `+0x84`..`+0x8c` | the main light's colour |
| 3 | the first float | `+0x94` | the sprite's extent across |
| 4 | the second float | `+0x98` | the sprite's extent up |
| 5 | slot 17 | `+0x95c` | its alpha scales the flare's boost of the main light |
| 6 | slot 21 | `+0x964` | the second light's colour |

**The sun object is two directional lights.** Its constructor asks the light
manager (`CreateLightManager`, `0x1007fa40`) for two lights of type 3 —
`D3DLIGHT_DIRECTIONAL` (slot 12, `0x100806b0`) — and flags the first
`0x8000000` and the second `0x10000000` (slot 13, `0x100807a0`). Every takt
(`0x1007d8b0`) it sets the first's colour to the first three values, lifted by
the flare gates as [above](#the-lens-flare), and the second's to slot 21
(slot 3, `0x10080040`). The emboss bump-mapping pass,
`CShade::EmbossBumpMap` (`0x1002ce40`), passes over a `0x10000000` light
(`0x1002cf87`), and the first's flag is the one the shadow code asks for before a
building casts by it ([07-objects](../../07-objects/evidence/shadows.md)). The second
leaves no highlight on what it lights
([The lit colour is the game's own](colour-and-fog.md#the-lit-colour-is-the-games-own)).
Whether anything else tells the two apart is not traced.

**The sun says when it is day.** The draw tells every unit and building as the length of
properties 0–2 crosses 1.1, and their lamps go out by day and burn by night
([11-effects](../../11-effects/evidence/sprites.md#a-lamp-burns-by-night)).

The sun's on-screen half-extents are `float 1 × 0.1625 × camera slot 27`
across and `float 2 ×` the same up (`0x1007dfdf`), which the takt tests
against the screen's edges; slot 27 is pixels per radian, so the two are
`extent × 0.1625` **radians**
([above](#the-sun-and-the-moon-are-drawn)).

### Where the two lights point

Status: *read*.

A `CLightSrc` record is **0x5c bytes**, in an array at the manager's `+0xc`
with the count at `+0x10` (`CLightSrc::CheckLightSrcNo`, `0x1008006e`). A
type-3 light's direction is
the three floats at record `+0x24`, both where the Direct3D light is built
(`0x10030ab3`, against `+0x18` and `+0x30` for the other types) and in the
emboss pass (`0x1002d08d`). Its writer is the manager's **slot 9**,
`0x10080550` — `SetDirection(id, space, x, y, z)`: space 0 stores the vector
as given (`0x100805a8`), space 2 first takes it **into** the frame of the
manager's own object, by the transpose of that object's world placement
(`0x100805be`–`0x10080629`, `g_FastProc`'s `+0x8c` at `0x1008060f`), and any
other space does nothing. So space 2 brings a world vector into the owner's
frame, and the gather brings it out again through `+0x1c` (`0x100803e4`), the
transpose of `+0x8c`
([37-designer](../../37-designer/evidence.md#the-previews)). The sun's own
manager is the atmosphere's, the one object of class 7
([35-hud](../../35-hud/evidence/target-panel.md#the-sky-is-the-one-object-of-kind-7)).

`CSun` calls it twice every takt, from the same slot 3 that walks the arc
([above](#the-body-travels-that-matrixs-arc)): the **first** light
(`this+0x20`) gets the vector at `this+0x78` in space 0 (`0x1007edfd`–
`0x1007ee2a`), and the **second** (`this+0x24`) gets it negated
(`0x1007ee2d`–`0x1007eea8`). So the main light shines the way the body's light
travels and the second shines back at it — a counter light, which is what the
unread setting `ContrLightOn` is named for.

*Measured*, over the whole module: of the **72** sites in `Terrain.dll` that
stride a light record by `0x5c`, the record offsets ever written are 4, 8, 0xc,
0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x3c, 0x40,
0x44, 0x48, 0x4c, 0x50, 0x54 and 0x58 — and `+0x24` is written at exactly
**three**: slot 9's two branches, and `CLightManager::CLightManager` at
`0x1007fde1`, which gives every light it makes the default direction
**(1, 0, 0)** and the colour white. Nothing outside the module can reach a
record except through the manager's 23 slots, and no other slot writes `+0x24`.
