# The day, the sun and the moon

Every mission has a day of its own. The sky changes colour by the clock, the sun
comes up, crosses and sets, the moon follows it, and on some missions it rains,
snows or storms at set hours. On most missions a whole day goes by in a quarter of
an hour.

The proof behind this page is in [evidence/day.md](evidence/day.md), under the same
headings.

## What the file holds

Each mission's folder has two files about its sky.

**`sky.ske` is the timetable.** It is a list of moments, called **keyframes**, each
with an hour and a minute. A keyframe holds:

- the colours of the sky, the clouds, the fog and the light at that moment;
- how wide and how high the sun or the moon is drawn;
- how strong the light is, and how strong the weather;
- an event, if one falls there: a body rises or sets, or some weather starts or
  stops.

All but two of the missions have at least 12 keyframes. Between two of them the colours
are [blended](dome.md#how-the-colours-change-through-the-day).

**`sky.wea` names the pictures.** It is a list of nine, and the place in the list says
what each is for:

| place | picture | across the 29 missions |
|---:|---|---|
| 0 | the nebula | four different |
| 1 | the stars | always the same |
| 2 | the clouds | four |
| 3 | the sun | five |
| 4 | the moon | four |
| 5, 6 | the lens flare | always the same |
| 7 | snow | two: snowflakes, or dust |
| 8 | rain | always the same |

One picture file can hold several bodies, and the name also says which one to cut
out. Some of the "moons" are planets.

Between them the two files give each campaign its look: a pale violet daylight, a red
sunset, a toxic green world under yellow cloud.

## How long a day lasts

| a day lasts | missions |
|---|---:|
| 9 minutes | 1 |
| 15 minutes | 21 |
| 20 minutes | 2 |
| 40 minutes | 3 |
| 24 hours | 2 |

The hours are spread evenly, so on a 15-minute day noon comes seven and a half
minutes in. The two missions with a 24-hour day keep real time, and nothing in their
sky visibly moves.

**Six missions have two different days.** They are played one after the other, and
then the first comes round again. Mostly they differ in the weather: on five of the
six, the second day rains from 04:40 to 09:00.

## The sky's clock

**Every mission starts with the sun up.** By the game's clock it rises at about 00:30,
and most missions open within an hour of that. The time is set in the file:

| the clock starts at | missions |
|---|---:|
| 00:30 | 6 |
| 01:00 | 6 |
| 01:20 | 5 |
| 01:30 | 10 |
| 09:45 or 09:55 | the two 24-hour skies |

Mission 01, the first of Campaign 0, starts at 01:30, which is 56 seconds into its day.
Whatever was due before that has already happened, so the sun is some way along its path
when the mission opens.

**The clock runs through the briefing**, and through the last of the loading before
it. By the time the player has control, the sky has moved on. Only a pause
stops it: the game menu, the help screen or the Pause key.

**A saved game keeps the hour.** Loading it puts the sky back where it stood.

**Not everything in the sky keeps this clock.** The slow slide of the nebula, the
stars and the clouds [does not](dome.md#the-layers-drift).

**The two 24-hour skies lose track of their evening.** The sum that turns an hour into
a moment is too big for the game's numbers there, and anything after 13:48 comes round
early. A sun due up at 22:00 and down at 24:00 comes up at 08:11 and goes at 10:11
instead. It is the one these missions open with, low and setting.

openparkan's clock runs through the briefing in the same way, but starts with the
briefing's first picture and does not count the loading.

## Events

A keyframe can start or stop one of four things: the sun or the moon, rain, snow, and
lightning. It happens when the clock passes that moment; the game looks once a second
at most. The sky itself needs no event, and is always there.

| what | missions | when |
|---|---:|---|
| the sun | all | about 00:30 to 14:30 |
| the moon | all but the two 24-hour skies | about 15:30 to 23:30 |
| rain | 8 | 04:40 to 09:00 on seven of them |
| snow, or blown dust | 7 | all day on six of them |
| lightning | 8 | all day on six of them |

- **The sun and the moon are never up together.** The 24-hour skies have the sun twice
  and no moon.
- **On the six missions that "snow" all day it is dust**, not snow, and there is
  lightning through it. Snowflakes fall on one mission only, the first of Campaign 5.
- **How hard it rains, snows or storms** is in the keyframes too.

What the weather looks like is in [weather.md](weather.md).

## How the sun and the moon cross the sky

**Their path is the same on every mission.** It is built into the game, and no file
changes it. A mission chooses only when each is up.

Each body travels an arc. It starts below the horizon, climbs to its highest point
half-way through its time, and goes down below the horizon on the other side. The
arcs lean over, so neither passes straight overhead.

| | highest point | starts and ends |
|---|---:|---:|
| the sun | 60° above the horizon | 15.5° below it |
| the moon | 40° | 11.5° below it |

The two paths lie a quarter turn apart.

**A body takes exactly the time it is up to cross.** On Mission 01 the sun takes 525
seconds and the moon 300. One that was already up when the mission began is as far
along as its hour says.

## What the sun and the moon look like

Each is a flat picture laid over the sky, and is not affected by fog.

**They are big.** Almost everywhere the sun is drawn 41° wide and 37° high. Over all the
missions a body's width runs from 7.4° to 61°, and it is never taller than it is wide.
The size is an angle, so it does not depend on the screen or on how wide the view is.

**They fade in and out.** The keyframes give a body a colour and a transparency, and
both are laid over the picture. On Mission 01 the sun comes up as a faint orange, and by mid-morning stands almost white and solid. Where a keyframe
makes a body black it also makes it fully transparent, so a black disc is never seen.

## The lens flare

Looking towards the sun strings twelve soft discs across the screen, along a line from
the sun through the middle of the picture and out the other side. The largest is a quarter of
the screen across, and the smallest a fortieth. The effect is faint on purpose.

How strong it is depends on two things:

- **How near the sun is to the middle of the view.** Past 15° there is none; it is
  strongest dead ahead.
- **How high the sun stands.** The flare begins when the sun is 30° up and is full at
  60°, the top of its path. The moon makes one too, but never more than 0.39 of full
  strength.

**It needs a clear line to the sun.** Anything in the way takes it off: a hill, a
building, a tree, even the frame of the player's own machine. But the game looks only
so far:

| looking from | it looks for something in the way as far as |
|---|---:|
| the cockpit | 500 m |
| the outside camera, command mode, a briefing | 350 m |

A ridge farther off than that does not take the flare away.

**Looking at the sun brightens the world.** With the flare at full, the sun's light on
the whole scene is raised, up to five times. Lose the clear line and it drops back.

There is no flare in the water's reflection, and none with the infrared on.

## The light they give

The sun, or the moon, is what lights the landscape. It gives two lights:

- **The main light** shines from where the body stands, so it moves as the body does.
- **The counter light** shines the opposite way, back at the first. It has a colour of
  its own, and leaves no shine on what it lights.

**The main light fades at both ends of the day.** Its strength runs from 0 to 5. It is
at most 0.2 as a body rises and as it sets. On the first mission of Campaign 4 it
goes from 0.1 at 00:20 to 5.0 at 06:48, and is back to 0.1 at 13:58.

**It is also what tells day from night.** When it grows past a set strength, the lamps
on units and buildings go out, and when it falls below they
[burn again](../11-effects/).

How the light falls on things, and the darkest anything can be, is in
[colour-and-fog.md](colour-and-fog.md).
