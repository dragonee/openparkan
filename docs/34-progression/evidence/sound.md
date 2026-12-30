# Evidence: sound

What [sound.md](../sound.md) rests on, under the same headings.

## Ambient sound

Status: *read*, and *measured*.

- **The theme.** `mission.cfg`'s `ambient_music_loop` `THEME` goes to the sound
  server's slot 2 at mission load (`iron3d.dll:0x1005e2e1`), and again out of
  the briefing object's destructor, which drops the resource cache, stops every sound
  and then plays it (`0x10030fca`, [21-briefing](../../21-briefing/evidence.md#when-it-runs)).
- **So it plays through the briefing too**, and starts afresh as the briefing ends. Nothing
  between the two silences it: slot 2's one gate is the sound server's switch, which is on
  from its making (`services.dll:0x1001192d`) and which only a roll back of the mode stack
  turns off and on again (`iron3d.dll:0x10062d17`, `0x10062ecd`).
  *Measured* 2026-12-30, by laying the three theme files, looped, against the
  recordings' sound:

  | recording | the briefing | after it |
  |---|---|---|
  | *training mission 1* | `atm_c1_lp.wav` from its first second to 99 s, one unbroken run of a 2.879 s loop | the same file from 99.7 s, 0.48 s off that run's beat |
  | *prologue and mission 1* | *The Prologue*, `atm_c2_lp.wav`, one run; *The Arrival*, `atm_c1_lp.wav`, one run from 202 to 259 s | `atm_c1_lp.wav` from 260 s, off that run's beat |

  In each stretch the mission's own theme stands at 7 to 80 times the spread of the other
  offsets, and the other files, the control, at under 7 everywhere.
- **It is quiet.** `atm_c1_lp.wav` is −44 dBFS as it lies in the library, 17 dB under
  `atm_c2_lp.wav` and 18 under `atm_c3_lp.wav`. In the 4.5 s with no voice at the end of
  Mission 01's briefing it is all there is to hear: 0.91 of a perfect match, at 13 dB under
  its file.
- **The variations.** `ambient_music_variation`'s names are gathered as
  `DEFAULT_`, `DAY_` and `NIGHT_` + `VARIATION1`, `2`, … for as long as the
  key exists (`0x1005f8f1`), into three lists keyed 0, 1 and 2 by the prefix
  (`0x1008e650`). That runs in the mission's set-up (`0x1005f650`, called from
  `0x1005e091`), before the loop and so before any briefing.
- Both the theme and a variation go to the **same** call, `ISoundServer` slot 2
  (`0x1005e2e1` and `0x1005ec03`, `services.dll:0x10011bb0`), with the resource
  name alone and no loop flag.

When a variation plays, and how it is picked, is
[When a variation plays, and which](#when-a-variation-plays-and-which); the part of
the day it goes by is [Day or night](#day-or-night).

*Measured*, over all 29 shipped `mission.cfg`:

- every one declares both objects; `ambient_music_loop` is `type = 5` on all
  29 with exactly one `THEME`, and `ambient_music_variation` is **`type = 4`**
  on all 29 — the variations are ordinary sounds, not music;
- the 29 write **171 variation lines** binding **170 names**, 2 to 13 each:
  `Single.02` writes `DAY_VARIATION1` twice, `atm_bees.wav` and then
  `atm_bird2.wav`, and since the loader binds each line with `map[name] = sound`
  the second replaces the first — `atm_bees.wav` is built and dropped, and never
  plays in that mission. It is the only repeated key in the 29;
- **17 missions** use `DAY_`/`NIGHT_` (5 to 9 day names, and 0 to 4 night ones
  — C01 Mission 01 names six day variations and no night one, so its nights are
  silent) and **12** use `DEFAULT_` (2 or 3); **none mixes** `DEFAULT_` with the
  others, so the day/night branch ([Day or night](#day-or-night)) never falls back;
- no mission goes past `VARIATION9`; **three themes** serve all 29
  (`atm_c1_lp.wav` on 8, `atm_c2_lp.wav` on 15, `atm_c3_lp.wav` on 6), and the
  variations are the same handful of `atm_bird*`, `atm_frog*`, `atm_bees`,
  `atm_c2_*` and `atm_c3_*` members of `sounds.lib`.

### What makes a sound loop

Status: *read*.

**A type-5 descriptor does loop its sound** — *read*, end to end.
`services.dll`'s loader switches on the `type` **twice**, and the second switch
is the one that matters:

- the descriptor's **object** comes from the table at `0x1000a17c`
  (`0x100096e1`), where types 4, 5 and 7 share one case (`0x100097ff`, a
  0x20-byte resource of kind 3, vtable `0x1003a498`), so it does not tell them
  apart;
- each **binding** then goes through a second table, `0x1000a198`
  (`0x10009909`), and there the three part. The cases are the same code but for
  one immediate, the flags handed to the sound: **0** for type 4
  (`0x10009ab2`), **2** for type 5 (`0x10009ae3`) and `0x200` for type 7
  (`0x10009b14`). Each then calls `niGet3DSound`'s slot 7
  (`Ngi32.dll:0x1000cab0`) to build the sound, and stores it in the resource's
  name map with `map[name] = sound` (`0x10009b32` into `0x1000b6b0`, the
  `operator[]`, stored at `0x10009b37`).
- The flag survives: the sound's constructor (`Ngi32.dll:0x1000e980`) keeps it
  masked by `0x702` at the sound's `+0xc`, and the play — the resource's slot 3,
  the one `ISoundServer` slot 2 tail-jumps to (`services.dll:0x10011bdd`) —
  shifts that word right by one and masks it to 1 (`0x1000eb15`–`0x1000eb1c`),
  handing it to `IDirectSoundBuffer::Play` as its flags. **Bit 1, the value 2,
  is `DSBPLAY_LOOPING`.**

So the theme loops because its descriptor is type 5, and a variation does not
because its descriptor is type 4 — the one thing the two types decide. What
type 7's `0x200` is for is not read, and no shipped descriptor uses it
([20-resources.md](../../20-resources.md)).

## When a variation plays, and which

Status: *read*.

**When one plays** — *read*. The game frame keeps a stamp (`+0x90`) and a wait
(`+0x94`). Each frame it asks `services.dll`'s `ITimer` how many seconds have
passed since the stamp (slot 3), and when that is more than the wait
(`0x1005eb57`) it takes a new stamp (slot 2), draws a new wait of
**10 + `rand()` % 10 seconds** — the float 10.0 at `0x100e5d6c`, `rand()` at
`0x100b47d0`, the CRT's, seeded once from `timeGetTime()` (`0x1000798f`) —
and plays one variation (`0x1005eb7a`–`0x1005ec03`). Both stamp and wait start
at 0, so the **first frame plays one**, and the rest are **10 to 19 s** apart.
The only gates above it in the frame are the pause byte `+0xe8` and the game's
state word at 3 (`0x1005ea7f`, `0x1005ea8d`): no test of the briefing's state
word 5 stands between them and the tick, so the variations play during a
briefing as well.

**Which one** (`0x1008e690`): the list is chosen first, by
[Day or night](#day-or-night), and then a name from it.

- **The pick.** An empty list plays nothing; a list of one always plays it.
  With more, two 16-bit words at the object's `+0x10` and `+0x12` step as
  `s0 ← (s0 << 1) ⊕ s1`, `s1 ← (s1 >> 1) ⊕ s0`, and the index is `s1 mod n`,
  drawn again while it equals the last index (`+0x1c`). **A variation never
  repeats immediately**, as a CD track does not. The two words are the halves of
  one `ngiGetClocks`, the processor's clock as the game object is made
  (`0x10061ea0`, called at `0x1005c3b8` and `0x1005c3fb`, *read* 2026-12-13), so
  the order differs from one run to the next. The wingmen's acknowledgements draw
  through the same routine ([31-packages](../../31-packages/evidence/orders.md#the-wingman-menu-from-first-person)).

## Day or night

Status: *read*, and *measured*.

- **The list** is chosen by the part of the day (`0x1008e760`). When the
  mission gathered no `DAY_` and no `NIGHT_` name, it is the `DEFAULT_` list.
  Otherwise the level's `+0xae4` is asked for its interface 3 and that
  interface for a flag (its slot 6); the flag picks the `NIGHT_` list and its
  absence the `DAY_` one. With no object there, or no interface, it is the
  `DEFAULT_` list again (`0x1008e82e`), which no mission meets.
- **The flag is the atmosphere's night** — *read*. The level's `+0xae4` is what
  the mission load's `AddNewObjectToGame` of class 7 answers
  (`0x100a24b5`–`0x100a24c3`), the atmosphere
  ([35-hud](../../35-hud/evidence/target-panel.md#the-sky-is-the-one-object-of-kind-7)), which no
  outer object aggregates: its loader is handed 0 for one
  ([22-settings.md](../../22-settings.md#what-the-loaders-do-and-who-asks-for-them)).
  Every interface's `QueryInterface` comes to one (`0x1006f870`), which gives id 3 the sub-object at `+0x130` (`Terrain.dll:0x1006f9c8`,
  the byte table at `0x1006fa71`), whose slot 6 (`0x10070710`):
  1. asks the `+0x134` interface's slot 1 (`0x100709b0`) for the first object on
     the atmosphere's list whose type, its slot 5, is 0 — a `SUN`, the sun's or the
     moon's body ([10-sky](../../10-sky/evidence/day.md#the-ten-opcodes)) — and copies that
     body's `+0x84`, or three zeros when no body is up (`0x100709f3`);
  2. answers **night while the length of those three is not over 1.1**
     (`0x1009bb48`, `test ah, 0x41`).

  `+0x84` is properties 0–2 the atmosphere hands every body of the type alike,
  slot 19's colour ÷ 255 × the third float: the main light's colour before the
  flare lifts it ([10-sky](../../10-sky/evidence/day.md#what-the-sun-does-with-its-seven-values)).
  It is the same length against the same 1.1 the sun's draw tells the lamps by
  ([11-effects](../../11-effects/evidence/sprites.md#a-lamp-burns-by-night)),
  with **no body up counted as night**.

*Measured*, the night against a simpler test, *no celestial body is up*,
over the 17 missions that gather `DAY_` and `NIGHT_` names, each second of one
whole cycle of each sky: **69,583 of 107,640 seconds are night** as read, where
the simpler test has 58,662. The 10,921 between, on 16 of the 17, are **6,023 with
the moon up** — a moonlit night, which the simpler test would fill from the `DAY_`
list — and 4,898 with the sun up and its light not yet, or no longer, over
1.1. Only C01 M01's sky never differs. The read is never day where the simpler
test is night: no body up is night both ways. The engine asks the read
(`parkan_sim::sky::night`).

## Music: the CD's tracks

Status: *read*, and *measured*.

The music is not a sound resource. It is **audio CD tracks**, which the Steam
install ships as `MUSIC/Track02.ogg` to `Track10.ogg` (nine files) beside a
`winmm.dll` whose only string about them is `%s\Track%02d.ogg`: a CD track *n*
is `Track`*nn*`.ogg` (*measured*; the `winmm.dll` is third-party and not read).
Track 1, the data track, has no file.

**The player.** `iron3d.dll`'s `createSubsystems` (`0x1005b6d0`) makes a CD
player object (`0x1008e260`, one global at `0x1010b608`):

- it reads `Iron_3D.ini`'s `PLAY_CD_MUSIC` as an integer, and a 0 there turns
  every play into a no-op (`0x1008e2dd`–`0x1008e329`);
- it opens the CD through `Ngi32.dll`'s 3D sound (`0x1008e390`, its slot 9,
  `0x1000cc30`) with `FORCE_CD_SOUND` (`0x1005bb8b`), and keeps the track count
  and whether track 1 is audio (the CD object's slots 6 and 8, `0x1000ef30` and
  `0x1000f050`; `MCI_STATUS_NUMBER_OF_TRACKS`, and `MCI_CDA_STATUS_TYPE_TRACK`
  against `MCI_CDA_TRACK_AUDIO`);
- it reads `SFX_VOLUME` and `CD_VOLUME` as integers and hands each on × 0.01
  (`0x1005ba69`–`0x1005ba80`, `0x1005bb41`–`0x1005bb58`), which `Ngi32.dll` sets
  as that share of a mixer control's range (`0x1000cf5c`–`0x1000cfec`).

The install sets `PLAY_CD_MUSIC=1`, `SFX_VOLUME=12`, `CD_VOLUME=12` and
`FORCE_CD_SOUND=".\MUSIC\"` (*measured*).

**Playing a track** (`Ngi32.dll`'s CD object, vtable `0x1003178c`). It opens
MCI's `cdaudio` in tracks-minutes-seconds-frames (`0x1000ec50`). Play
(`0x1000ed60`) plays track index + 1 from its start to the next track's; its
flag 2 marks the track as looping, and it notes when the track will have run,
now plus the track's length (`0x1000ee25`). Each tick of the 3D sound
(`0x1000ca42`–`0x1000ca85`), 2 s past that time and once MCI's mode reads 2, a
looping track is played again from its start, and any other is marked
finished (`+0x3c`).

## Which track plays, and when

Status: *read*, and *measured*.

**Which track** (`0x1008e4d0`, with a loop flag). With one track that is audio,
track index 0; with two and track 1 not audio, index 1; with more, `rand()` over
the count until the pick differs from the track playing and is not index 0
unless track 1 is audio. So the install's CD plays a random one of tracks 2 to
10, never the same twice running. `rand()` is the C library's
(`0x100b47d0`), seeded once from `timeGetTime()` (`0x1000798f`).

**When** (`iron3d.dll`):

- **At a mission's load**, unless a briefing is running (state word 5), a random
  track (`0x1005e1ca`).
- **At a briefing's start** the CD stops (`0x10031431`), and the `briefing`
  object's `cd_track` in `mission.cfg`, when there is one, plays looping as a track
  index, so CD track `cd_track` + 1 (`0x10031500`; its argument 1 becomes the loop
  flag 2).
- **Every game frame outside a briefing**, when the player's track is marked
  finished, another random track (`0x1005ea34`–`0x1005ea4e`, no loop).

So a mission with no `cd_track` is silent through its briefing and starts a
random track on the first frame after it, and moves to another random track
2 s after each ends (*derived*). *Measured*: only `CAMPAIGN.01/Mission.01`
names a `cd_track` (3), and it is a briefing alone; `ui/shell_ctrls.cfg`'s `main_menu_track` is −1, "play
random track".

**Against Mission 01's recording** (*measured*): `Track07.ogg`'s first 20 s is
found in the recording's audio at 99.65 s (normalised correlation 0.44; no other
track above 0.07), the moment the briefing hands over. Twenty seconds on, the
recording is 9.8 dB under the file's own level over the same span, where a voice
sits 11.8 dB under its file: music and sounds come out alike, as the equal
`CD_VOLUME` and `SFX_VOLUME` say.
