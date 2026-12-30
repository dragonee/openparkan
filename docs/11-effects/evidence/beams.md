# Evidence: beams

What [beams.md](../beams.md) rests on, under the same headings. Addresses with no
module are `Effect.dll`'s, except where the sentence names another.

## Bolts

Status: *read*, and *measured*.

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
the same channel a particle's size uses ([A channel is a (low, high, jitter, exponent) run](particles.md#a-channel-is-a-low-high-jitter-exponent-run)).
The 1 is along the beam, where each segment's own length sizes it, so y and z are the
width and the cross-section is square. *Measured* on all 31 bolts: **26 carry the same
value twice** — a width that does not change — 4 halve, (1.5, 0.75), (3, 1.5), (0.6, 0.3)
and (0.9, 0.45), and one goes to a third, (1.5, 0.5). All five are the tasers' tails
(`tas_l_tail`, `tas_m_tail` and three in `tas_b_tail`). `hero_laser_bullet`'s two bolts are 0.4 and 0.1
wide and both are constant.

**The manager's target point is the muzzle.** The gun sets it as it makes the
round (slot `0x44`, `0x10004c50`): the shooter's node 0 and the muzzle point, which
the manager carries with that node on every tick. The 14 effects that take it
are the laser, taser and builder tails, and each of the 23 rounds that carries
one restarts it in time mode 1 as it stops. The beam then stands after the
round has stopped, 0.75 s on a laser
([29-weapons](../../29-weapons/evidence/rounds.md#a-beam-outlives-its-round)).

## When a stream lets a puff go

Status: *read*, and *measured*.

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

## Where a puff goes and which way it lies

Status: *read*, *measured* and *seen*.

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
  ([30-turrets](../../30-turrets/evidence.md#the-first-person-eye)). Where that
  length is not above 0 (`[0x1001e224]`, 0.0) the frame about the first alone stands in
  (`0x100038d0` at `0x10011e75`, orthonormal itself: the direction, its horizontal side
  made unit by `+0x34`, and their cross);
- **third**, the first crossed with the second (`0x10011e07`), a unit since they are;
- and the place the particle left, with (0, 0, 0, 1) under them.

**The test for "exactly nothing" is exact, and a still effect passes it once in a while**
(*read* 2026-12-24). The first emission copies the effect's place, column 3
of the matrix the manager hands it, bit for bit into the emitter's `+0x4c` (`0x10011668`–`0x100116bf`).
Each later one takes the way as the place less that over the time since the stamp, compares its squared
length with 0 (`0x10011b83`), and steps `+0x4c` along the way by one interval (`0x10011c0f`–
`0x10011c63`). The axis
that stands in for a way of nothing is what the step then goes by, so the stamped place leaves an effect
that never moves, and comes back to it over the next few emissions
([A still effect's particles turn about](particles.md#a-still-effects-particles-turn-about)).
There is no tolerance: a difference in the last bit of one coordinate is a whole way, and turns the
particle onto it.

**A stream has a third channel, for the place its particles leave from** (*read*, and *measured*
2026-12-24). Low +40, high +52, jitter +64 and exponents +76 are loaded beside the other two
(`0x10011330`–`0x10011431`), the jitter drawn once, there, into the high end. The update adds the
channel to the effect's place by the progress through the window (`0x10011a8b`–`0x10011aff`), along
the **world's** axes, neither turned nor scaled, before it takes the way. On **all 237** streams its
low, high and jitter are zero and its exponents 1, so it moves nothing and openparkan leaves it out.
The control is the particles' own channel, whose high end is not zero on 179 of the same 237.

So **the matrix carries no length at all**: not the frame's third axis's,
since `+0x98` normalises and does not only measure, and not the instance's scale either,
which is in the instance's matrix and not in this one. A particle's place and size are the block's figures **in metres**,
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
([A sprite's mode](sprites.md#a-sprites-mode)), and the draw hands that routine the
particle's matrix and the eye put into it (`0x10012279`–`0x100122df`). So a stream's particle
faces the eye **in its own matrix's space** and comes out stretched by its size along that
matrix's axes, x along the first, y the second and z the third, as every mode-0 sprite comes out
of its frame: on a still effect whose frame's third axis stands up, x and y size it across and z
up, from whichever side it is seen. *Measured*: **183** of the 237 streams, in 111 effects, give
x and y apart — 38 at an end and 181 by a jitter, which each axis draws for itself — and 62 give z
apart from x. openparkan draws them so. Drawn as streaks along the particle's first axis instead, x long and y
wide and turned toward the eye, they do not look as the recording does
([A streak would stand as a column](#a-streak-would-stand-as-a-column)).

## A volcano's smoke and glow

Status: *read*, *measured* and *seen*, against "Let's Play - Parkan: Iron Strategy, Part 5"
(PfAg6zSe-yM), C03 M01.

### The recording looks at the other volcano

(*Measured* 2026-12-20.) C03 M01 places four
`s_tree_33`: at (1059.89, 744.62, 159.62) under a placed scale of 3,
and at (745.86, 580.96, 121.71) under 2, (340.63, 546.06, 139.60) under 4
and (875.21, 1144.61, 104.72) under 2. From 4:06 to 4:26 Part 5's hero walks under the second,
and the place comes out of the recording's own HUD twice over:

- **The satellite map, 4:06.4–4:12.9.** The map is open over those seconds, the whole map north
  up, a layout unit to 1696.69 ÷ 256 = 6.63 m
  ([35-hud](../../35-hud/evidence/screens.md#the-satellite-map)); its grid lines, every 32 texels, stand at 4.461
  video pixels to the texel across and 4.455 down, which ties the texture to the video, and the
  Small Factory's gears stand where that puts `splant01`. The hero's mark, the filled square in
  its green outline, steps a whole unit at a time, as the read rounds it; on the frame where both
  its x and its y step, 4:12.65, it crosses the corner (1057.1, 308.2). From 4:06.9 to 4:12.65 it
  goes 73 m, 12.7 m/s, north-west and then north, and its heading line points north-west.
- **The radar, 4:19.0–4:25.75.** The disc turns with the camera and lays a contact 60 × d ÷ R from
  its middle, R the 250 its figure reads ([35-hud](../../35-hud/evidence/cockpit.md#the-radar)). Three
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

### The smoke rises at the read's pace

**The read pace is the recording's** (*seen*). C03 M01's volcanoes (`s_tree_33`,
`tree_light_33a`) smoke by a ring of 20 at 0.08 s, 1.6 s of life over 100 ± 30 m.
Nothing in the read slows an ambient stream
([Who hands a manager its time](running.md#who-hands-a-manager-its-time)), and measured
with a scale that does not lean on the puffs the recording agrees with the read:

- **A whole plume, with no scale at all** (19:25.1–19:28.3, the volcano seen
  whole from a bot). Its smoke is seen to about 400 px over the crater — where
  its darkness against the sky beside it has fallen to a tenth of its peak — and
  four billows followed by hand over 0.13 to 0.23 s rise 225, 230, 262 and
  279 px/s. A billow crosses the plume in **1.4 to 1.8 s**. The read's life is
  1.6 s, and the block's fade reaches 0 at its end, so the top of the plume is
  the end of a life; at 0.63 of the pace it would take 2.5 s and at half 3.2.

- **The near view** (4:20.1–4:25.4), of the mission's second `s_tree_33`, at (745.86,
  580.96), 408 to 335 m off over those seconds by the radar's places
  ([above](#the-recording-looks-at-the-other-volcano)): 4.6 to 5.6 px to the metre at
  3840 × 2160, where the field's 1.3 rad spans the game view's 2855 px. The speeds here
  are worked out at 5.0–5.3 px to the metre, which lies inside that, so they stand to a
  tenth; the crater's glow, `tree_light_33b`'s 8 to 10 m sprites, is 39–46 px across,
  which agrees. Over the **80–140 px** above the crater, clear of the
  flame, the smoke's own structure moves up 210–308 px/s over lags of one to
  eight frames: **39 to 62 m/s** against the read's 62.5 for a particle of the
  mean reach (44 to 81 across the jitter), 0.63 to 0.99 of it. Half pace is 31.
  This view alone does not tell the read from 0.63; the first does.
- **The flame under it is the slower stream.** `tree_light_33a`'s second block
  rises 15 ± 7.5 m in 0.64 s, 12 to 35 m/s, and a puff of it followed by hand
  goes 165–175 px/s in both views, 31–35 m/s at the near view's scale: the read's
  fastest, and twice what half pace allows. Under 80 px over the crater those
  puffs share the strip with the smoke, and the same measure there gives
  180–240 px/s.

**The flame's flicker.** Its brightness shows no
line at the interval's 12.5 Hz in either view — 4.5 to 9 % of the 4–20 Hz power
lies in 12–13 Hz, where an even spread is 6 % — and the near view's power is
mostly under 6 Hz. Each puff draws its own far end and size, which would smear
such a line; that is not measured against the engine. *Not measured*: a second
ambient stream in another mission, and a gun's or a round's — the read hands them
all one clock, and no recording was set against it for them.

### The crater's glow

**The measure.** In each frame, the pixels with red over 200 and green over 120, the yellow of
the glow, which the red sky and the dark smoke never reach; their width between the 3rd and 97th
percentiles, and the green over 60 summed in a box about them, over 390 frames at 60 a second,
the relative wobble taken about a half-second running mean.

**The glow in the recording** (*measured*), 4:19.0–4:25.5 at 3840 × 2160, the second volcano 423 to
331 m off by the radar's places, where the picture holds 4.44 to 5.68 px to the metre: it is **33 to
49 px** across (5th to 95th of the frames), **7.4 to 8.6 m**, as the crater climbs from 490 to 716 px
over the picture's middle, the sight's centre. That height does not give the scale: the crater stands
80 m over the eye, and the recording's sight is pitched 3 to 5° under level. The glow's brightness
wobbles by 0.092 of its mean; 9 % of its 2–30 Hz power lies in 12–13 Hz, and the width's line at
**12.46 Hz** holds 38 % — so the stream's 12.5 Hz *is* there, in the glow's size more than its
brightness.

**From where the recording stood the engine's glow is the recording's** (*measured* 2026-12-20). The same measure as above,
red over 200 and green over 120 in the 60-px square about the yellow's middle, on the game view
brought to 1440 × 1080 by BT.709, and openparkan at 1440 × 1080 from each fitted place and
heading with the mission as old:

| | 4:19.0 | 4:19.5 | 4:20.0 | 4:23.0 | 4:24.5 | 4:25.0 | 4:25.5 |
|---|---:|---:|---:|---:|---:|---:|---:|
| the recording | 262 | 260 | 322 | 475 | 392 | 429 | 485 |
| openparkan, its particles drawn as streaks | 252 | 250 | 263 | 339 | 340 | 459 | 450 |
| openparkan, its particles facing the eye, as read | 262 | 240 | 320 | 389 | 423 | 625 | 518 |

0.71 to 1.07 of it as streaks, and 0.82 to 1.46 as read. At 4:08.0, from the map's place (1082.5, 251.7)
facing the same volcano 473 m off, the recording has **183** and openparkan, as streaks, **186**. The frames left out are those the
recording's order menu covers, 4:20.25 to 4:22.5, where the glow under it reads 87 to 124, and
three engine runs in which the hero, stood on one spot from the mission's start, was killed.
*Control on the encoding*: the HUD's orange gauge bars, (255, 180, 80) over their art, have a
median (183, 137, 66) in the recording's frames at 4:19 and (181, 137, 66) in openparkan's.

The depth test, the effects' place and the summit's level are the game's on both volcanoes
([below](#what-hides-a-glow-on-a-summit)), and the engine's glow is as bright as the recording's from
where the recording stood.

### A streak would stand as a column

**The glow's shape tells the two apart** (*measured*). At the same threshold, between the 3rd and
97th percentiles, on the same seven frames, the recording's yellow is **16 to 25 px across and
16 to 26 tall**, **7.0 to 9.0 m** across at the radar's distances, and openparkan's, drawn as
streaks, **10 to 15
across and 22 to 39 tall**, 4.5 to 6.1 m: about 0.65 of the width, and a column 1.6 to 2.8 times
as tall as it is wide where the recording's is 0.8 to 1.4.

**The column is the streak's** (*read*, and *measured* 2026-12-20). A stream's particle
is a mode-0 sprite in its own matrix
([above](#where-a-puff-goes-and-which-way-it-lies)). The streaks are every particle whose x and y
sizes differ laid along that matrix's first axis instead, x long and y wide, turned
toward the eye. Each of `tree_light_33b`'s and of `tree_light_33a`'s flame's particles draws its
own size jitter on each axis, so every one of them is a streak then: on the volcano the matrix's first
axis is `Exp_X`'s (1, 0, 0) turned by the placed 0.219 rad, which the view at 4:19 looks along
within 40°, so the glow's 8 to 10 m along it show half of themselves across and its 8 to 10 m
of width stand up. Drawn as the read has it:

| at 4:19.0 | frames | yellow pixels | across | tall | tall ÷ across |
|---|---:|---:|---:|---:|---:|
| the recording, 4:19.0–4:20.0 at 60 a second | 60 | 219–313, 261 | 15–18, 17 | 14–26, 17 | 0.82–1.64, 1.00 |
| openparkan, its matrix turned (ticks 9720–9774) | 10 | 227–301, 271 | 14–16, 15 | 15–28, 22 | 0.99–1.90, 1.41 |
| openparkan, as streaks, one frame | 1 | 252 | 10 | 27 | 2.70 |

the 5th and 95th percentiles and the median, in pixels at 1440 × 1080, the recording's frames
brought to that size from 4K as before. On the seven frames along the walk openparkan's yellow is
14 to 20.5 px across, 6.3 to 7.8 m, against the recording's 7.0 to 9.0, and at 4:08.0 from the
map's place 11 to 12 px and 130 to 179 pixels over five frames against the recording's 6 to 13
and 102 to 202 over 14. What is left is a median 2 px narrower and 5 px taller at 4:19, within
both spreads; bringing openparkan's frames up to the video's 2855 px and back moves neither.

### What hides a glow on a summit

Status: *read*, and *measured* over `Land.msh` of map 31.

A glow at a crater is cut by the volcano's own top wherever that stands before it. `tree_light_33a`
hangs on `Exp`, (0.5, −0.5, −0.371) on node 0, and `tree_light_33b` on `ExpB`, (0.5, −0.5, 0.05) on
node 1, which sits 0.421 under node 0; so both stand at −0.371. On the first volcano, at the placed
scale of 3, that is 1.11 m under `s_tree_33`'s own place (159.62), at 158.50, where the landscape's
peak under them is 158.80, and the depth test hides every glow sprite's lower half.

- **The game draws them with the depth test.** None of the two effects' three streams carries
  bit 8; a tree's mesh draw files its manager's sprites in layer 6 (`CShade` slot 8 with 0,
  [Which draw reaches a unit's own manager](sprites.md#which-draw-reaches-a-units-own-manager)); and the item builder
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
- **The landscape is drawn at level 1 beyond three squares** (*read*), as openparkan
  draws it. The draw gives a square level 1 when its squared distance in squares from the eye's square
  is 9 or more (`Terrain.dll:0x1001c024`–`0x1001c060`), and level 0 all the same while the
  camera's field of view is under 0.5 (its slot 17, `0x1001c066`–`0x1001c084`), where the
  square's level-1 word is 255 (on 0 of the 7488 shipped squares), or where a building's patch
  has reached it (the square's list at `+0x7b68`, `0x1001c25f`–`0x1001c29e`, which
  `CLadnscape::Patch` fills, `0x1001edae`, for every square whose closed box one of the faces
  the building's insertion laid meets,
  [03-terrain](../../03-terrain/evidence/drawing.md#which-squares-a-buildings-patch-lists)). From the mission's start the first volcano's square, (9, 7), stands
  at 10 from the eye's (12, 8): level 1. The summit
  stands on the corner of four 106 m squares, though, and (10, 6), which holds level 0's highest
  vertex, 160.35 at (1063.74, 735.67), stands at 8 and is drawn at level 0: from the start the
  summit is drawn half at each level.
- **What hides the glow is the flank, not the summit** (*measured*, `Land.msh` of map 31). From
  the start, the eye 3 m over the ground, the line over the cone touches the ground 14.9 m short of
  the effects, at 155.12, and passes 161.72 over their place, 3.2 m above them — **at both
  levels**, the same vertex. So the level does not change openparkan's frames from there. From
  further off on that line less is hidden, 160.58 at 350 m.
- **A pointed summit is level 1's** (*measured* 2026-12-18). openparkan moves none of the map's
  vertices. About the first crater level 0 stands as stored, the highest within 25 m 160.35, and its
  ground there is that level's face; level 1 keeps no vertex above 159.22 there, the 160.35 among
  those it drops. The outline traced through the map's own faces from 136 places, every 5° of
  bearing from 250° to 330° about that crater and every 25 m from 300 to 475 m, 3.5 m over the
  ground: with the apex within 0.4° of the crater, **level 0's flanks never fall faster than 0.42 and
  0.27 of a degree a degree**, left and right (59 places), a rounded top, and level 1's fall 0.45 to
  0.75 and 0.28 to 0.45 from 13 places.
- **The recording's summit is pointed, and so is openparkan's from there.** At 4:19.0 its two flanks,
  fitted on the columns clear of the smoke 1 to 4 degrees either side of the apex, fall 0.55 and 0.36
  of a degree a degree, the apex over the glow. The second volcano's crater stands in square (7, 5),
  13 in squared squares from the eye's (10, 3) at 4:19.0, so it too is drawn at level 1 from there:
  its ground under the effects is 119.07 at level 1 and 120.80 at level 0, under the effects' 120.97.
  openparkan draws each square at the game's level for it (`parkan_world::terrain::Levels`), its frame
  from the radar's place shows that summit pointed, as the recording's is, and the 214 yellow pixels
  of the recording's 4:19.0, 20 px across on a game view 1430 px wide, are the glow's whole draw from
  there.

## How a puff fades

Status: *read*, *measured* and *derived*.

**A fade value.** A burst particle hands the renderer
**+8 + (+12 − +8) × age^+16** (`0x100013c2`), a stream particle
+4 + (+8 − +4) × age^+12 (`0x10012322`), a sprite +20 + (+24 − +20) ×
progress^+28 (`0x10010881`). The renderer draws nothing at 0
(`Terrain.dll:0x1002887e`), and type 10's lumps never hand it theirs
([Type 10 is a lump of geometry](particles.md#type-10-is-a-lump-of-geometry)). *Measured*: 1197 of the 1321 burst blocks fall
from start to end, 118 hold and 6 rise; 233 of the 237 streams fall and 4
hold.

**The value stands in for the material's ambient alpha** (*derived*):

- The renderer copies the state the value arrives in (`Terrain.dll:0x100288e1`,
  `0x10029aa0`) into the draw item's material block (`0x10028287`). That block's
  `+0x20` is the entry's ambient alpha
  ([07-objects](../../07-objects/evidence/materials.md#how-a-material-reaches-the-device)).
- The device material makes it its diffuse alpha (`0x100308af`), so the value
  scales the texture's alpha.
- An effect sprite's draw item carries draw flags 4 (`0x100282a3`), without the
  `0x10` that turns Direct3D's lighting on. `Ngi32.dll` draws such an item as
  pre-lit vertices, FVF `0x1e2` (`0x100075fb`), and their colour is the material's
  ambient with the ambient alpha as its alpha
  ([How an effect sprite is coloured](sprites.md#how-an-effect-sprite-is-coloured)).
- *Measured*: 233 of the 243 materials the effects draw carry a black diffuse and
  an ambient colour, the unlit glow of
  [07-objects](../../07-objects/evidence/materials.md#how-a-material-reaches-the-device).
- *Seen*: the hero's laser is red and pink, while its `LASER.0` is grey and only
  its materials' ambient is red.
- **A blend adds to what the surface holds** (*derived*). Direct3D's fixed-function
  blend states work on the render target's stored values, with no conversion
  from display space. The game draws to a 16-bit surface
  ([05-engine.md](../../05-engine.md)), so an additive sprite adds its colour times its
  alpha to the display-space pixel. Over Mission 01's lavender sky that saturates
  red wherever the laser's texture alpha is above about a third. *Seen*: the
  recording's beam is a broad pink band, and yellow `NE_Laser_Y` makes its core
  white, not yellow.
- *Seen*, not explained: near the camera the recording's beam looks broader than a
  0.4 m strip whose alpha peaks in the middle quarter. The width is not the answer —
  `hero_laser_bullet`'s +24 and +28 are 0.4 and 0.4 (*measured*, above).
