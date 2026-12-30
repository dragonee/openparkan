# Ambient sound and music

Two kinds of sound go on under a mission. One is the **ambience**: a background loop,
with a bird, a frog or something like it every 10 to 19 seconds. The other is the
**music**, which comes from the game's CD, one random track after another.

The proof behind this page is in [evidence/sound.md](evidence/sound.md), under the same
headings.

## Ambient sound

A mission's `mission.cfg` names both parts of its ambience:

- **The theme** is one sound that loops for the whole mission, its briefing included. It
  starts again from its beginning as the briefing ends. There are three, and every mission
  uses one of them. The one of the tutorials is so quiet that it is easily missed under
  the voices.
- **The variations** are short sounds played once each, such as birds, frogs and bees. A
  mission has from 2 to 13 of them.

Whether a sound loops is set by the kind it is listed as: `type = 5` loops and `type = 4`
plays once.

The second single mission names its first day variation twice. The second name replaces
the first, so its bees are never heard.

## When a variation plays, and which

The first variation plays at the first frame, and each one after it 10 to 19 seconds
later. The wait is drawn anew every time. A pause stops them. A briefing does not.

The next sound is picked at random from the mission's list, and it is **never the same
one twice running**. The order is different each time the game is started.

## Day or night

Of the 29 missions, 17 have one list of variations for the day and another for the night.
The other 12 have a single list that serves for both.

**It is night when neither the sun nor the moon is up, or when the light of the one that
is up is weak.** The lamps in the world go by the same test
([11-effects](../11-effects/sprites.md)). So a moonlit night has the night's sounds, and
so has the time just after sunrise and just before sunset, while the sun is still weak.
Over the 17 missions' skies, 65% of the time counts as night.

A mission's night list can be empty. *The Prologue* has six sounds for the day and none
for the night, so no variation plays there after dark.

## Music: the CD's tracks

The music is not kept with the game's other sounds. It is audio tracks on the CD, from
track 2 on, as track 1 holds the game's data. The Steam version brings them as nine files
instead, `MUSIC/Track02.ogg` to `Track10.ogg`. A `winmm.dll` from outside the game comes
with them and knows them by those names. What it does with them was not looked into.

Four lines of `Iron_3D.ini` are about it:

| setting | what it does | as installed |
|---|---|---|
| `PLAY_CD_MUSIC` | 0 turns the music off | 1 |
| `CD_VOLUME` | how loud the music is, in hundredths of full volume | 12 |
| `SFX_VOLUME` | how loud the other sounds are, in hundredths of full volume | 12 |
| `FORCE_CD_SOUND` | where the music is opened from | `.\MUSIC\` |

In a recording of Mission 01 the music and the voices are turned down by about the same
amount, as the two equal volumes say they should be.

## Which track plays, and when

**A random one**, but never the one that has just played.

1. **As a mission loads**, a track starts, unless the mission opens with a briefing.
2. **When a briefing starts**, the music stops. A mission can name a track for its
   briefing, which then loops. Only *The Prologue* does.
3. **When the briefing is over**, a random track starts.
4. **Two seconds after a track ends**, the next random one starts.

The main menu plays a random track too.
