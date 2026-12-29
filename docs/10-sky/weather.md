# Weather

About half the game's missions have weather: rain, snow, a falling dust, or lightning,
switched on and off by the hour of the mission's [day](day.md). What falls is drawn round
the camera, over the finished picture. Lightning strikes somewhere on the map every few
seconds, lights up the land, and hurts nothing.

The proof behind this page is in [evidence/weather.md](evidence/weather.md), under the
same headings.

## The three kinds of weather

Rain, snow and lightning are separate things, and a mission can have more than one at a
time. While one is on, the mission's sky file gives it two values, which slide gradually
from one hour's to the next:

- **A strength**, from 0 to 1. It sets how many drops or flakes there are, how loud the
  rain is, and how often lightning strikes.
- **A colour**, for rain and snow only. It is the colour of the sun's or the moon's light at
  that hour, and never darker than a dark grey. So in Campaign 03 the same dust is grey
  before dawn, red once the red sun is up, and pink under the moon.

What falls as snow is chosen for each mission: snowflakes, or soft puffs of **dust**.

## Which missions have weather

15 of the 29 have some.

| what | missions | hours on the mission's clock |
|---|---|---|
| dust | 6: all four of Campaign 03, and multiplayer missions 1 and 3 | all day |
| snowflakes | 1: Campaign 05, Mission 01 | three spells |
| rain | 8, the standalone mission `Single.01` among them | 04:40–09:00 in seven, five of which have it on their second day; two spells in `Single.01`, 05:40–11:00 and 01:30–22:50 |
| lightning | 8: the six with dust, and two more | all day with the dust; 05:10–08:30 and 02:40–21:10 in the other two |

Rain and snowflakes start from nothing and die away to nothing. The dust is there at the
first minute of the day and is never below 0.7 of its full strength. Between its beginning
and its end, rain is at full strength at some hours and at 0.5 to 0.8 of it at others.

## Where the weather is drawn

Rain and snow are laid over the finished picture of the world, after every hill, building
and unit, and before the cockpit round the player. Nothing in the world hides them: a flake
40 m away is drawn over a wall 10 m away. Fog does not touch them either.

They fall in every view: from the cockpit, in the briefing, in command mode, and from a
bunker's guns. There are two exceptions:

- **Inside a building.** While the camera stands in a room, nothing falls. In a doorway it
  still does. The rain can still be heard inside, and lightning still lights the room
  through its doorways.
- **In water.** The reflection in a lake shows no rain or snow.

## How the flakes and drops move

Rain and snow are the same mechanism with different settings: up to 1,000 points, kept in a
box in front of the camera. The box runs from 2 m to 50 m ahead, and is everywhere as wide
and as high as the view is at 50 m.

- **The points hang in the world, not on the screen.** Turn, and they stay where they are
  while the box turns with you.
- **A point that leaves the box comes back in at the far side.** That is how the weather
  follows the camera wherever it goes.
- **When the box changes size**, as it does when the view zooms, all the points are
  scattered again at random.

How many points there are depends on the strength and on how much the view takes in. At full
strength:

| view | points |
|---|---:|
| 4:3 screen, 1.3 radians (74°) across or wider | 1,000 |
| 16:9 screen, 1.3 radians across | 722 |
| 4:3 screen, zoomed in to 0.2 radians (11°) | 19 |

Only about a third of the box is on the screen at any moment, and the game never draws more
than 600 points at once. Each is largest at 2 m and shrinks steadily with distance.

## Snow

Snowflakes and dust move alike:

| | speed |
|---|---|
| falling | 4 m/s |
| drifting sideways, always the same way | 0.5 m/s |
| a random flutter on top | up to 1 m/s |

Each is a flat picture that faces the screen. Half of them are squares and half are
diamonds, and the picture on them is turned and mirrored so that they do not all look alike.
The largest is about 1.5% of the screen's width, and the farthest a tenth of that.

In the recordings of Campaign 03 the dust shows as soft squares and diamonds, 2 to 15
pixels across on a picture 1,400 pixels wide. It is the same puff by night as by day; only
its colour changes with the hour.

## Rain

A drop falls at 60 m/s, fifteen times as fast as a flake, with the same slight drift and no
flutter. It is drawn as a streak from where it was a frame ago to where it is now, so a
slower frame rate gives longer streaks. At 60 frames a second a drop 26 m away is a streak
about a fortieth of the screen's width long, and a tenth as wide as that.

**The sound** is one recording, played over and over for as long as the rain is on. It has no
place in the world, so it is equally loud everywhere. Its loudness follows the strength of
the rain: silent at 0, 4.2 dB below full at half strength, and full at 1.

There is no recording of a rainy mission to compare with. What this page says of rain comes
from the program and its files alone.

## Lightning

**When.** After a strike there is none for 6 seconds. Then the game picks a further wait at
random, longer when the lightning is weak:

| strength | time between strikes |
|---|---|
| full | 6 to 9 s |
| half | 6 to 36 s |

In four minutes of a recording, most gaps between strikes are 6.1 to 8.1 seconds.

**Where.** Anywhere on the map, at random, wherever the camera is. The bolt stands on the
ground, or on the bottom of a lake or a lava pool, reaching up through the surface. It is
600 m tall and 40 m wide, and one bolt in two is mirrored left to right.

**What it does.** A bolt lasts about three quarters of a second, and fades as it goes. It
hurts nothing: it is a picture, a light and a sound.

- **The light** reaches 4,000 m, farther than most maps are across, so the flash is seen whether
  or not the bolt is in view. For about half a second every surface turned toward it goes
  pale, to a whitish lilac: ground, hills, units and the player's own cockpit. Slopes turned
  away stay dark. The sky, the dust and the instruments do not change, and neither do walls
  whose lighting is [painted on in advance](../07-objects/).
- **The thunder** is at its loudest within 100 m, and cannot be heard beyond 1,500 m. A
  distant strike lights up the land in silence.

## White stars round a unit under fire

In a recording of a night battle in Campaign 03, small white stars hang round a unit that is
being shot at. They could be taken for the falling dust, but they are not weather. **Every
round that a [shield](../26-damage/) stops throws them**, whatever gun fired it. So does a
round that a blast destroys in the air, though no recording was found to show one.

Each star has six long thin rays. It flies off to a point within 5 m of the hit in each
direction, growing from 0.1 m to half a metre and fading to half its brightness. In
openparkan one hit throws 7 to 16 of them, more for a rocket than for a bullet, because a
rocket's go on coming for longer. The 25 to 30 seen at once in the recording would be two to
four hits' worth.

A taser throws the same stars from its muzzle.
