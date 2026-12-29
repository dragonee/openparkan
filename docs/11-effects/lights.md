# Lights

Many effects carry a light: an explosion turns the grass orange, a mine glows violet
about its drill, a chimney's flame shimmers on the metal beside it. Some of these
lights fall on everything in reach, and some only on the thing that carries them.
Explosions, gunfire and burning trees also lay a soft disc of colour on the ground.

The proof behind this page is in [evidence/lights.md](evidence/lights.md), under the
same headings. The sun and the colours of the day are in [10-sky](../10-sky/).

## What a light is

A light is one of the parts an effect can be made of, beside its
[sprites](sprites.md), [particles](particles.md) and [sounds](sounds.md). The game's
effects hold 618 of them. Each has:

- **a place**, which moves with whatever the effect hangs on;
- **a colour**, often brighter than full. The commonest starts at three times full red
  and twice full green;
- **a range**, past which it gives nothing;
- **a time** in the effect at which it comes on, and one at which it goes off.

Place, colour and range each have a value to start from and one to end at, and glide from
the first to the second while the light is on. The range is also stretched by the size of the
effect, so the light of a bigger explosion reaches farther.

## What a light does to a surface

Models and the landscape are made of triangles. The game works out the light at the
corners of each, and the colour runs smoothly from corner to corner. At a corner, every
light in the list for that object or piece of ground is taken in turn:

1. **Out of range, or behind the surface**, it gives nothing.
2. **Otherwise it adds its colour**, tinted by the surface's own. It gives less the more it
   comes in at a slant, and less the farther away it is.
3. **On a shiny skin it adds a highlight too**, which moves as the viewer moves.

How fast a light fades depends only on how much of its range is left:

| lights | right at the light | half way out | at its range |
|---|---|---|---|
| 447 of them | its colour | half | nothing |
| 170 | twice its colour | three quarters | nothing |
| 1, the lightning | its colour | a quarter | nothing |

Three things then happen to the sum:

- **It has a floor.** No lit surface is darker than the mission's
  [scene colour](../10-sky/). The two are not added. The game takes the larger, for red,
  green and blue apart, so where all the light together is weaker than the scene colour, it
  changes nothing.
- **It has a soft ceiling.** Light past full is squeezed together, and grows no more once
  it reaches seven times full.
- **What is over full whitens the surface.** It is added on top of the texture, so a very
  bright light washes out the picture on it.

A surface with a *lightmap*, whose light is painted on beforehand, takes no colour from
these lights.

**The graphics card is not asked.** The game can also hand it the job, with at most eight
lights to a draw and a different fall-off. That needs a setting, `UseDXLighting`, which is
off, and nothing in the game turns it on.

## Which lights reach what

| lights | they fall on | how many |
|---|---|---:|
| explosions, guns' flashes, burning trees, the construction sphere | everything in range, with a [disc on the ground](#the-disc-on-the-ground) | 417 |
| a mine's glow, the generator's ball, the glow over a dock, lightning | everything in range | 14 |
| a building's lamps, engine glows | only the object that carries them | 187 |

So a lamp on a building lights the building, and neither the ground under it nor a
machine parked beside it.

Before it draws an object, the game collects the lights whose range meets the sphere
round it. For the landscape it does the same with each square of ground.

**There is no limit to how many.** *Interception* has 114 to 117 lights on at once, *The
Lost Key* 206 and *The Convoy* 215, and all of them count. In a recording of
*Interception* the small cup-shaped plants glow orange wherever they stand.

## Who takes no sunlight

**A machine standing on the floor inside a building is drawn without the sun.** So is an
animal, and so is the hero. What lights it instead is
[the glow of the building's rooms](../24-motion/rooms.md#how-a-room-lights-a-unit).

What decides is the floor under it, not whether there is a roof over its head. A
bridge's deck, a roof and open ground are all outdoors, and a unit on them takes the sun.

After a teleport inside a building a unit is sunlit until it next touches its floor. That
is worked out from the game's code and has not been seen in a recording.

Three pictures leave the sun out wherever they are drawn: the ghost of a building being
placed, a unit shown in a panel, and the model in the designer and the factory.

## The disc on the ground

Explosions, guns' flashes, burning trees and the construction sphere light the
ground twice. Its corners take their light like any other surface, and then the game
lays a disc of light over it.

The disc is a white spot, full in the middle and clear at the rim, tinted with the
light's colour. It is added over the ground after everything solid is drawn, and
under see-through surfaces and the effect's own sprites.

- **Its size** follows from the range and from how high the light stands. From a light on
  the ground the disc reaches out to the full range. With a range of 10 m and a height of
  6 m, it is 8 m in radius. A light higher than its range makes none.
- **Its strength** is a quarter of the light's brightness, and never more than half of
  full.
- **Only the ground takes it.** The game could lay it on models too, but no model it
  ships asks for that. Units and buildings are lit at their corners alone.
- **It can be turned off.** The setting is `EmulatePointLight`. It is on in the two upper
  quality presets and off in the lowest, `RENDER_QUALITY=0`.

**A light hung high can leave a dark wedge near the viewer.** The game works out which way
each triangle of ground faces with a quick approximation, and the error sinks the disc a
few millimetres under some of the triangles. Close to the eye, that is enough to hide it.

This shows in the briefing of *The Epilogue*. The lamp by the saucer pulses 45 m over flat
ground, and one long wedge with straight edges stays dark, out to about 16 m from the
camera. Which triangles go dark depends on the processor. The recording fits an AMD one,
so it was probably made on such a machine. On an Intel one the wedge would be elsewhere.

## Flicker

Of the 618 lights, 111 flicker. Each time such a light is updated, a random amount is
added to its red, its green, its blue and its range, each on its own. The chimney lights
of a Large Factory, for example, have a red of 2 that wanders between 1.5 and 2.5.

**How fast it flickers depends on who is looking:**

- **A light whose effect is being drawn** changes with every frame. It shimmers as
  fast as the computer draws, and nothing in the game's files says how fast that is.
- **One that nobody sees** changes ten times a second.

In a recording at 60 frames a second, the red on a factory's mast beside its chimneys
changes by 8.3% from one frame to the next, as a median. On the rock next to it, it
changes by 2.0%.

| these flicker | these do not |
|---|---|
| the twelve engine glows that light only their own machine | any gun's flash |
| many lamps, smokes and clouds of breath | most explosions: only four do, and only in range |
| twelve burning and glowing plants | |
| the construction sphere | |
| lightning | |

## Lights in the recordings

How far some of these lights reach:

| light | range |
|---|---:|
| the glow at a mine's drill | 214 m |
| the blast of a target dummy's base | 107 m, growing to 267 m |
| a Large Factory's chimney flames | 56 m the middle one, 39 m the others |
| the sparks on a Large Factory's deflector | 34 m |
| a factory's small yellow lamps | 3.5 m |
| the flash of the *MWW-24*'s cannon | 2.25 m at most |
| the hit of a small red laser | 1 m, falling to 0.1 m |

**In the briefing of *The Convoy*** three of them can be told apart:

- **The Medium Mine is violet about its drill**, on its pillars, on the underside of its
  platform and on the near face of its tower. That is the mine's own blue glow over a red
  scene.
- **The Large Factory's roof is violet-blue** round its "antenna". That part is the
  factory's deflector, and two blue sparks on its vanes light the whole roof.
- **The Large Factory's masts are yellow down one side.** This is the chimneys' flames
  mirrored in shiny paint, and it moves with the camera. The lavender on the other side is
  the second of the sun's two lights.

**An explosion on the grass** shows by itself in the first training mission, when a
target dummy blows up in three flashes. Each time the grass goes orange in a single
frame, is brightest after about a fifth of a second, and is dark again after 0.6 s. Nearly
all of that is the disc. The light fades while its range grows.

**Two things look like light on the ground and are not:**

- **A laser's bolt**, most likely the player's own. It is a straight orange band that seems
  to light the warbot it crosses. The ground at its far end shows nothing.
- **A cannon's flash seen through the zoom.** The ground goes red at every shot of the
  *MWW-24*. It is the red rim of the flash's own sprite, which stands just under the
  zoomed view. Without the zoom it is a small star at the muzzle, and the ground stays
  as it was.

**The prologue's ground is dark because the sun is low.** Its sky runs on a 24-hour day, and
on so long a day the game's sum for the time overflows: any time after 13:48:30 comes out too
early. So the sun that is up is the day's second, 8° up and setting, and not the first, high
in the sky. Flat ground takes so little from it that it stays at the scene colour. Only
*The Prologue* and *The Epilogue* have such a day.
