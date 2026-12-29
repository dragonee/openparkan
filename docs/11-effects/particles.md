# Particles

Smoke, sparks, flying rock, the gold ball over a generator and the blue dome over
a building site are all made in the same way. An effect is a list of **emitters**.
Each emitter throws out one kind of thing, for a part of the time the effect runs.
This page is about what they throw out: how it moves, grows, tumbles and thins out
with distance.

The proof behind this page is in [evidence/particles.md](evidence/particles.md),
under the same headings. How an effect starts and stops is in
[running.md](running.md), and how a picture is turned, coloured and sorted is in
[sprites.md](sprites.md).

## The kinds of emitter

There are ten types, and the game's effects use nine of them.

| type | what it is | where it is seen |
|---:|---|---|
| 1 | a [light](lights.md) | |
| 2 | a [sound](sounds.md) | |
| 3 | a **sprite**: one flat picture that moves and grows | muzzle flashes, glows, bullets |
| 4 | a **glow** that keeps about the same size on the screen | lamps on buildings |
| 5 | a [bolt](beams.md#bolts): a row of sprites along a line | the tails of lasers and shock rounds |
| 6 | never used | |
| 7 | a **burst**: groups of particles | smoke, fire, splashes, sparks |
| 8 | a [stream](beams.md#when-a-stream-lets-a-puff-go): one particle after another | dust, missile smoke, chimneys |
| 9 | a **half sphere** | the generator's ball, shield flashes, the construction dome |
| 10 | **debris**: solid lumps | rock and metal thrown by explosions |

An emitter works only during its **window**, a stretch of the effect's running
time. A sprite, a glow or a half sphere lasts as long as its window. The particles
of a burst or a stream each have a shorter life of their own.

## Where a particle goes and how big it is

An emitter that draws pictures says where a particle starts and ends, and how big
it is at both. The particle goes from the one to the other as it ages. It does so
separately in each of three directions, so a cloud can spread sideways and stay
low.

- **No two particles go alike.** Each particle of a burst, a stream or a spray of
  debris has its far end moved a little at random. Sprites, glows and half spheres
  carry no such range.
- **Most move and grow evenly.** About one emitter in eleven does not. Some reach
  full size at once, and some stay small almost to the end.

**The place an effect hangs in stretches it.** Recharge bays, chimneys, mines, the
Main Teleport and the energy bridge each mark such a place with three points, for
its depth, its width and its height. Whatever is drawn there is stretched to those
three lengths. The *Enh Bridge BS-52/30* shows it best. Each of its rays is a sprite
one unit in size, and comes out 150 m long, 1.93 m wide seen from above and
0.41 m seen from the side.

## Bursts

**A burst leaves in groups.** The particles of a group leave together and are
always the same age. The groups follow one another evenly from the moment the
window opens, and the last one's life is over by the time it closes. About half of
all bursts are a single group, and the rest have up to 20. A group has 1 to 30
particles, and the largest burst has 60 in all.

**A burst can fall or rise.** One that falls drops as a body let go does, most
often at full gravity. Smoke and fire that rise do the same upward. Either way it is
straight down or up in the world, whichever way the effect points.

**Smoke and sparks are turned differently.**

- **Smoke and fire face the eye.** Six bursts in ten are like this.
- **Sparks are streaks.** Each lies along the way it has gone since it was last
  drawn, and one that has not moved is not drawn. In a recording of a shot striking
  a robot's hull, three sparks were followed, and each lay within four degrees of
  its own path.

A spark has no earlier place the first time it is drawn. For that one frame it
points away from the map's origin.

## Lumps of debris

The rock and metal an explosion throws are not pictures but small solid shapes
with a material on them. They fly on and fall until the window closes, and then
they are gone. They keep the size they started with.

**They do not fade.** Most of them carry a setting that asks for a fade, but the
game never looks at it. No recording has settled this one way or the other.

### Shapes

Each lump draws its shape at random. There are two sets. The second is used for
metal and for some of the debris that wears its owner's skin.

| set | shape | how often | size | tumbles |
|---|---|---:|---:|---|
| most debris | a four-sided chip | 7 in 8 | 1 | no |
| | an eight-sided lump | 11% | 1.5 | yes |
| | a cube | 1.4% | 2 | yes |
| | a twenty-sided lump | 1 in 512 | 3 | yes |
| metal | a four-sided chip | 15 in 16 | 1 | no |
| | a three-sided rod | 1 in 32 | 3 | yes |
| | a flat plate | 1 in 32 | 3 | yes |

So a blast is mostly chips with a large lump now and then, and that is what a
recording shows. The corners of every lump are moved at random as well, by up to
half their distance from its middle, so each is a stone of its own.

### What they look like

Most explosions name a material for their debris. Some name none, and their lumps
wear the skin of whatever blew up: a tree's bark and leaves, a stone's rock, a
round's own skin. A robot's lumps wear the paint of its chassis, even when it was a
turret or a gun that exploded.

A lump is lit once, the first time it is drawn, and keeps those colours as it
turns. It is shaded as a rounded stone and not as flat facets. As far as can be
worked out it takes the light that falls on the thing that blew up, so debris
thrown inside a building gets no sun.

### Tumbling goes with the frame rate

A lump turns by a fixed angle each time it is *drawn*, up to 22.5° for a cube. So
the more frames a second the game draws, the faster its rocks spin. Full-screen the
game draws at most once per refresh of the display. In a window it draws as fast as
the computer can.

**What is out of view neither turns nor falls.** The fall of a burst is also
counted only when it is drawn. Near water, the debris of a tree, a stone or a
building can be drawn a second time in a frame, for the reflection. It then turns
and falls twice as fast.

## Half spheres and glows

**A half sphere** is a dome with a picture laid on it, drawn from both sides. Two of
them back to back make a **ball**, and nearly half are used that way.

- **The generator's ball** is two gold halves, 5.4 m across and 4.0 m high, 30.8 m
  above the generator. It is brightest at its top and bottom.
- **The construction dome** is a whole ball around the middle of the site, with its
  lower half under the ground. In the six seconds of the effect one ball fades in
  from 2 s to 5 s while it shrinks from one and a half times its final size. A
  second one then stands at full strength for the last second. Every facet shows the
  whole picture, so the dome looks tiled with blue cells a few metres across. The
  dome's size is in [32-builder](../32-builder/).
- The teleports' fields, the shields' flashes and the hits of the alien lasers and
  the monsters' plasma are half spheres too.

**A glow** is a sprite that grows with your distance from it, and reaches its full
size only a long way off. So a lamp on a building looks about as big from afar as it
does from near by. The small bright spot in the middle of the generator's ball is
one: from 80 m it is 2.8 m wide, where its full size would be 60.6 m.

## The picture a particle shows

More than half of what effects draw is animated, with up to 26 frames. Each kind of
emitter picks the frame in its own way:

- **Sprites, glows and half spheres** mostly play the animation once across their
  window. About four in ten play it by the clock instead, most often 5, 9 or 11
  times a second.
- **A burst's particles** play it from the moment their group leaves. Three bursts
  in ten stay on the first frame.
- **A stream's particles** play it once over their life. In about one stream in
  seven each particle picks a frame at random and keeps it.

From one frame to the next the picture changes at once, while the colour laid on it
changes smoothly.

## What is left out at a distance

Each time an effect is drawn, the game works out how large it stands on the screen.
It takes a sphere round everything the effect is drawing and measures its radius in
pixels. That gives a **level of detail**, and the thresholds are stricter for a
building:

| level | on a robot, a round, a tree or the ground | on a building |
|---|---:|---:|
| 0, whole | 70 pixels and over | 120 and over |
| 1 | 30 to 70 | 80 to 120 |
| 2 | 8 to 30 | 40 to 80 |
| 3 | 4 to 8 | 10 to 40 |
| not drawn | under 4 | under 10 |

What the level does depends on the emitter:

- **Bursts and streams lose particles**, as the next table shows.
- **Debris loses its chips first**, those of the first set at level 1 and the metal
  ones at level 2. The largest lumps stay to the last.
- **Half spheres get coarser**, with fewer facets.
- **Sprites, glows and bolts** stay as they are until the effect is not drawn.
- **Lights and sounds** do not depend on it.

How many particles go depends on which
[group of the settings](running.md#which-effects-run-the-settings-switch) the effect belongs to. At the quality the game
is installed with:

| effects with bursts or streams | level 1 | level 2 | level 3 |
|---|---:|---:|---:|
| 111, among them the smoke of chimneys and volcanoes and the dust of walkers | a third gone | two thirds | all |
| 132 | none | none | two in seven |
| 279, many of them explosions | none | none | none |

**In distances**, for an effect with a radius of 5 m, on a screen 1024 pixels wide
and through the hero's normal view:

| | on a robot | on a building |
|---|---:|---:|
| whole to | 56 m | 33 m |
| level 1 to | 131 m | 50 m |
| level 2 to | 493 m | 98 m |
| level 3 to, and then gone | 985 m | 394 m |

A wider screen or the zoom carries all of these farther, the full zoom by 6.5 times.
So it is the small things that thin out and vanish: a lamp, the smoke at a muzzle,
the dust of a walker. Plumes stay. A chimney's smoke is whole to about 2 km.

**A reflection in water has levels of its own**, worked out from a picture only 256
pixels wide. A 5 m effect on a building is missing from it past about 98 m.

## Smoke and fire that stand still

A stream lays each particle along the way its effect has moved. When the effect
stands still there is no such way, and the game puts a direction of the effect's own
in its place. It then takes that direction for a real movement. Its note of where
the effect last was is pushed off along it, and the next few particles bring it
back. So the particles lie **forward and backward along it by turns**.

On nearly every plume this cannot be seen, because the smoke drifts in a direction
that the turning about leaves alone. It shows in two places.

**A flame that leaps.** In the briefing of C03 Mission 03 a flame behind a ridge
leaps up for four seconds and burns flat before and after. In those seconds one
particle in five stands on end. This is common only from 20 to 28 seconds after the
effect began, and only on a computer that has been on for long enough: the effects'
clock [goes by coarser steps](running.md#how-often-an-effect-updates) the longer that
is. The recording fits a
clock that goes by 8 ms, on a computer that had been on for about a day. On one just
switched on the flame burns flat, and so it does in openparkan unless it is started
with `--uptime 24`.

**The construction ray.** While a building is being put up, 34 clouds, 30 to 50 m
across, leave the site one every 0.08 s and travel 100 m each. Most go down into the
ground, where nobody sees them, and only some go up. At 60 frames a second that is
five or six, and two recordings show five each. The faster the game draws, the more
go up: about ten at a thousand frames a second.

## Chance

Everything random in an effect comes from one simple generator of numbers: where a
particle goes, which shape a lump has, how it spins, how a light flickers. It is
started from the computer's clock as the game loads, and all the effects share it.
So an explosion cannot be played again exactly from anything that is kept with it.
