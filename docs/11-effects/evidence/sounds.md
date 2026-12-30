# Evidence: the sounds in an effect

What [sounds.md](../sounds.md) rests on, under the same headings. An address with no
module is `Effect.dll`'s in the first two sections and `Ngi32.dll`'s in the others,
unless its sentence has just named another.

## When a sound plays

### Type 2 is a sound

Status: *read*, and *measured*.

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

## Where a sound comes from

Status: *read*, and *measured*. This too is the work of the update (slot 2, `0x10012eb0`).

- **While a sound plays** (`0x1001300b`) the update hands the server, as message
  `0x38e`, a position lerped from +16 to +28 across the window and carried into
  the owner's frame, a near distance +64 and a far distance +68, and a factor
  lerped from +72 to +76 (`0x10013050`). The lerps of +64 and +68 run from each
  value to itself: they do not change. The factor is the playback rate, not a
  volume ([below](#how-a-sound-is-heard)).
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

## How a sound is heard

Status: *read*, and *measured*. How loud it is, where it stands between the speakers
and the hero's breath have sections of their own below.

**The server.** The emitter's server is a sound world of `Ngi32.dll`'s 3D sound
(vtable `0x100316f0`, made by the 3D sound's slot 4, `0x1000c7d0`; the landscape
keeps it at `Terrain.dll` `+0x7bf4`). Its slots take a sound handle: 4
(`Ngi32.dll:0x1000dad0`) sets parameters, 6 (`0x1000de60`) marks it to play, 7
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
`0x38e` has none of them. The emitter's block, laid out from `Effect.dll:0x10013048`: `+8` the
factor, `+0xc` the position, `+0x18` the owner's velocity (its interface `0x27`),
`+0x3c` near, `+0x40` far, `+0x44` the emitter's float +80. *Measured*: +72 and +76
are 1.0 on 516 of the 517 sound emitters (0.8 → 1.0 on the other), and +80 is 0 on
all 517 — which decides nothing: it is not the buffer's mode, and no buffer's mode is
ever set.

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

**The device and the primary buffer** (`niCreate3DSound`, `Ngi32.dll:0x1000c3e0`, under
`services.dll`'s `0x120`). The default device — a chosen one wants flag `0x20000`
(`Ngi32.dll:0x1000c43c`) — at cooperative level 2, `DSSCL_PRIORITY` (`0x1000c489`). A primary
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
of its own (`Terrain.dll:0x10083bc2`, kept at `+0x194`; vtable `Ngi32.dll:0x10031728`, made by
the 3D sound's slot 3, `0x1000c8c0`). `World3D.dll!stdRenderGame` asks the camera it
is handed for interface `0x108`, which the listener answers (`Ngi32.dll:0x1000d1d0`), and sets
its flags to 1 (`World3D.dll:0x10013c09`–`0x10013c34`), which makes it the current one and takes
the flag off every other (`Ngi32.dll:0x1000d3fb`–`0x1000d451`). That is the setter's one call,
and its mask is 1, the flags alone: the rolloff and
the Doppler factor, which the setter would take under `0x20` and `0x40`, stay the 1.0
the listener was made with, and the distance factor has no mask at all
(`0x1000d123`–`0x1000d129`, `0x1000d370`). Each frame (`0x1000d490`) its position is
the camera matrix's fourth column, its velocity that position's change over the
frame, its **front the first column, the camera's forward axis, and its top the
third, the camera's up** (`0x1000d567`–`0x1000d5c9`; the columns are named in
[03-terrain](../../03-terrain/evidence/water.md#the-reflection-camera)). All four go over with y
and z swapped as the buffers' do (`0x1000d5df`), set at once where they differ
(`0x1000ca06`), and `CommitDeferredSettings` is called every frame after them
(`0x1000ca11`). The swap makes the game's right-handed world Direct3D Sound's
left-handed one, so the listener's right is its front crossed with its top: the
camera's right. With no camera current the 3D sound draws every buffer's minimum
distance in to 0.0025 (`0x1000cd30`–`0x1000cd41`).

## How loud it is

Status: *read*, *measured*, and *documented* where it says so.

**How loud** a sound is goes by Direct3D Sound's own law (*documented*: Microsoft's `DS3DBUFFER`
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
again (`SetCurrentPosition`, `Play`, `0x1000e874`–`0x1000e8cf`).

**The two distances** are the block's +64 and +68 ([running](running.md#inside-a-block)): (3, 40)
on 160 of the 517 blocks and (10, 100) on 120, then (3, 50), (10, 80) and (15, 300), and (20, 200)
on `aim_exp_L`.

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

## Between the speakers

Status: *documented*, and not read: the game hands the placing over.

Microsoft describes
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

openparkan takes the sine of the bearing for that curve, in the listener's own level plane, and
plays no Doppler shift ([STAND-INS](../../../engine/STAND-INS.md)).

## The hero's breath

Status: *read*, and *measured* 2026-12-18.

**It stands 3 m under the hero's mouth, and the recording cannot tell whether it plays.**
`hero_breath` is made by the turret's load group, action 4 on the turret's `H_eff_d`,
`H_eff_w` and `H_eff_h` (points 20, 22 and 21, all three on node 3, at (0, −0.42, 0.052),
unit long along the turret's forward, up and side), and runs in time mode 2, its loop over
the whole window. Its sound block stands at (0, −3, 0), so three times the frame's second axis
off its origin, and that axis is the turret's up: **the loop plays 3 m under the mouth**, about
3.2 m from the eye in the hero's own view, past its near distance of 1 and inside its far of 4,
which Direct3D Sound's law turns into 1 ÷ (1 + 2.2), **about a third of whole, −10 dB**. The
frame's origin is some 0.6 m from the eye, where the breath would be whole.

The recording has no run of the breath that can be found, and at the level an effect reaches it
none could be. **Even as loud as a voice it would show at only some of its starts** (*measured*
again 2026-12-30). The voices sit 11.8 dB under their files, a gain of 0.257. `H_breath.wav` mixed
into the recording at that gain, 22 starts from 100.5 s, stands above the most the recording
scores elsewhere on 3 to 12 of them, by the six plain correlations below; over the whole file and
band, 8 starts of 22, scoring 0.033 to 0.084 against 0.059. All 22 clear it only from a gain of
0.45, and score 0.07 to 0.16 at 0.5. And an effect's sound does not reach the recording even at a
voice's level. Calibrated on the hero's
cannon, whole inside its near distance of 10, the effects come through at a median gain of
**0.120** (37 shots from 134 to 166 s, each found at a normalised correlation of 0.43 to 0.68
and fitted at 0.08 to 0.14), 6.6 dB under the voices. Mixed in at that gain, the breath **whole**
is found at **0 of 22** of its starts (once every 3.04 s, its file's length, from 100.5 s): by a
plain normalised correlation over the whole file and over its first 55 %, each over the whole
band and band-passed to 200–2000 and 250–1000 Hz, where 63 % of its energy lies, its starts
score a median of 0.024 to 0.047 and not one of them reaches what the mixed recording scores off
its starts, 0.059 to 0.134 (the repeat of 2026-12-30 has one that does, 0.061 against 0.059, by
the whole file and band); and a detector that follows the loop from start to start, allowing a frame's gap at each
restart, scores 0.045 at the true phase against a mean of 0.046 at 590 others. At the read's
third of whole it is fainter still. **The control** is the follower at the voices' level, which
finds the breath at 0.100 against at most 0.082 at any other phase.
So the recording does not say whether the game plays the breath at all, and nothing read
silences it. Three things that might have do not: before each tick an
instance whose attach node counts as hidden is switched off unless its header has flag `0x10`
(`Effect.dll:0x10006170`–`0x10006211`), and nothing hides the turret's node 3 in the hero's own view; no
sound is head-relative, a buffer's mode never being set; and the effect's flag `0x800` withholds
a draw, which a sound has none of: its work is done in the manager's tick, seen or not
([sprites](sprites.md#which-draw-reaches-a-units-own-manager)).

openparkan places every sound by its block, and lets the hero's breath sound as read, which is
the player's choice (2026-12-18).
