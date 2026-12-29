# The sky, the light and the weather

Every mission has a sky with a day of its own, usually a quarter of an hour long. The
sun and the moon cross it, clouds and a nebula drift over it, and some missions have
rain, snow or lightning at set hours. The sky also sets the light: how bright the land
is, what colour the fog has, and how far off it hides everything.

It works like this:

1. A mission's folder has a **timetable** of its day, in a file called `sky.ske`. It lists
   moments, each with its colours, the strength of its light and any event, such as a
   sunrise or the start of rain. A second file, `sky.wea`, names the pictures to use.
2. A **clock** runs through that day, starting at an hour the timetable gives. The game
   blends the two moments on either side of it.
3. The blended colours go to the **sky dome** round the camera, to the **fog**, and to the
   two **lights** the sun or the moon gives.
4. Everything in the world is then drawn in that light and that fog.
5. **Rain and snow** are drawn round the camera, over the finished picture.

## Where to read what

| page | it answers |
|---|---|
| [day.md](day.md) | How long a day lasts and when a mission starts in it. Where the sun and the moon go, how big they are, and what they light. When the lens flare shows. |
| [dome.md](dome.md) | What the sky is made of. Why the nebula comes out at night, why clouds show only overhead, and what lies past 700 m. |
| [colour-and-fog.md](colour-and-fog.md) | How a surface gets its colour on the screen. How the fog thickens, how dark it can get, and what the infrared view changes. |
| [weather.md](weather.md) | Rain, snow, dust and lightning: which missions have them, and how each is drawn. |

Each page has its proof under the same name in [`evidence/`](evidence/).
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that
turned out wrong.

## Good to know first

- **Hours are the game's, minutes are yours.** Where a page says 04:40 it means the
  mission's own clock. Seconds and minutes are real time.
- **The sky is not a picture of a place.** It is a set of layers that move with the
  camera, so it is never nearer or farther.
- **The sun's path is the same on every mission.** Only its hours and its colours change.
- **Settings are the shipped ones.** The game has 36 settings for how it draws. No file of
  them ships with it, so the pages describe what the built-in values give.

## What isn't known

Not seen in a recording:

- the stars, or any mission with rain, so how both look comes from the program and its
  files alone;
- whether the infrared is used anywhere else in the recordings, for less than the three
  seconds between the pictures that were checked.

Not read, or not traced:

- who uses the way the game has of jumping the sky's clock to a given moment;
- whether anything besides bump mapping, shadows and highlights tells the sun's two
  lights apart;
- which of the game's views share the infrared switch. openparkan applies it in every
  view but the briefing's;
- which object's list of lights the clouds are lit with. It makes no difference to see.

Not worked out:

- which of the shots in the air made which white star at 48:05 of Part 6;
- the names of seven of the eight missions with rain, and of the two with lightning and
  no dust. The files would tell.
