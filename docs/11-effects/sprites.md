# Sprites

A muzzle flash, a lamp, a shock wave and the rings of a construction ray are all built
from **sprites**: flat pictures placed in the world. Some turn to face whoever is
looking, some lie flat on what they are fixed to, and all of them glow with a colour of
their own. This page is about how they are placed, turned, coloured and stacked, and
when the game leaves them out.

The proof behind this page is in [evidence/sprites.md](evidence/sprites.md), under the
same headings.

## Where a sprite stands and how big it is

An effect hangs on a model by its [control points](../glossary.md#machines). Most are hung
on a single point, and so is every lamp, sign and console screen. The rest are hung on
three, and stand in the middle of them.

The points give the effect three directions of its own, each with a length. Every place
and size inside the effect is measured along them. When one direction is longer than the
others, the whole effect is stretched that way, whichever way its sprites are turned. On
a single point all three are equal, so a glow there is as wide as it is tall from every
side.

**Many plants and stones are placed at a scale of their own**, and their effects are
scaled with them. The light over a burning plant stands 8 m off it at a scale of 1, and
three times as far at a scale of 3. The puffs of a smoke trail are the exception: they are
always in metres ([beams.md](beams.md#where-a-puff-goes-and-which-way-it-lies)).

## Which way a sprite faces

Each sprite lies in one of three ways:

| a sprite that | looks like | used for |
|---|---|---|
| **faces the eye** | a patch turned to you from every side | every glow, and the puffs of a [stream](beams.md) of smoke or dust |
| **is a streak** along its direction, turning about it toward the eye | a tongue or a jet | the flame along a gun's barrel, a laser's beam |
| **lies flat**, square to its direction, whoever is looking | a disc or a ring, and a thin line from the side | a lamp's face, a construction ray's rings, most of a shock wave |

About half of all sprites face the eye, and most of the rest lie flat. A
[burst](particles.md) has one more way for its particles: a streak along the path each one
is flying.

Most effects mix them:

- **The cannon's flash** is a glow at the muzzle and a flame along the barrel, which grows
  four times as long as it runs out. In a recording it is an orange tongue, widest and
  brightest at its base and pointed at its far end.
- **The red laser's flash** is two glows, two discs square to the barrel and two jets along
  it.
- **A building's lamp** is a flat face on the surface, a flat ball just over it, a half
  sphere bulging out and a glow in front.
- **The construction sign and ray** hold a stack of level rings, falling down the ray
  ([32-builder](../32-builder/)). From near the ground they are thin level streaks over the
  site.

## What colour a sprite is

**A sprite gives its own light.** Its colour comes from its material, and the light of the
scene adds nothing to it.

**Smoke and fire change colour as they go.** Their materials run through a row of colours:
one fire goes from pale yellow through orange to black. About a third of the animated
materials, several kinds of smoke among them, glide from each colour to the next. The
others jump.

**Fading makes a sprite more transparent, not darker**
([beams.md](beams.md#how-a-puff-fades)).

**Fog takes a sprite as a whole.** The game measures the distance from the eye to one of
its corners and fogs all of it by that much, however deep it is. Fog thickens with the
square of the distance: halfway to a fog that ends at 500 m, a sprite still keeps three
quarters of itself. Lightning is the one effect that is never fogged.

## Which sprite lies over which

The game draws the sprites of all effects as one list, the farthest first, so **a nearer
sprite always lies over a farther one**. On Mission 03 the plume of the lode covers the
black smoke of the Large Factory's chimneys when it stands in front of them. The distance
is to one corner of the sprite, not to its middle. Of two at exactly the same distance,
the one the game comes to second goes underneath.

Seen among the rest of the picture, sprites come in this order:

1. The land and everything solid.
2. See-through surfaces such as leaves and glass, the farthest first. Water is not one of
   them; it is drawn as solid.
3. The sprites of the world's effects, the farthest first.
4. The effects of the machine the camera rides in.
5. The cockpit.

Solid things in front of a sprite hide it, unless it is of the kind that
[shows through](#seen-through-what-stands-in-front). A sprite covers only what was drawn
before it.

## Which effects are drawn

The land is divided into a grid of squares. For each picture the game takes the squares
in a rectangle round the camera and the far edge of its view, 700 m ahead, and goes through
what stands in them. With the hero's view on a 4:3 screen that far edge is 1,064 m across.

| the owner of the effect is | its body | its effects | effects marked *only while seen* |
|---|---|---|---|
| in view | drawn | drawn | drawn |
| in one of those squares, but out of view | not drawn | drawn | not drawn |
| anywhere else | not drawn | not drawn | not drawn |

So a chimney's smoke can still be seen rising from a building that is itself out of view.
**Rounds** need no square: the game always goes through them, wherever they are.

**About a fifth of all effects are marked *only while seen***: the beacon lamps and the
hero's breath are among them. The mark holds back pictures alone. A lamp out of view goes on
lighting what is round it, and a looped sound goes on playing.

**The effects of the player's own machine are drawn over the whole world**, however near
something else stands, and under the cockpit. Its guns are not part of that. A gun does not
count the camera as its own, so its flash is one of the world's sprites, and something nearer
can hide it.

## Seen through what stands in front

Many effects have a **tested point**: one spot, at the effect's middle or just off it, that
the game checks can be seen. Each time the effect moves on, the game runs a line from the
eye to that point. What happens next depends on the kind of effect:

| | the point is in view | the point is hidden |
|---|---|---|
| **sprites marked to show through**, such as the hero's breath | drawn whole, over anything in front of them | drawn, and hidden by what is in front like anything else |
| **lamps and beacons** | drawn, and hidden by what is in front like anything else | not drawn at all |

The line is stopped by the land, buildings, machines, plants and stones, and by **the surface
of water**. A glow under water, or one seen low across a lake, counts as hidden.

**No machine is let off, the hero included.** The smoke of his breath has its point at his
mouth, inside his own body. In the briefing of *The Last Gate* he faces the camera and no
breath is seen, because his body is in front of it.

Most of these effects have the point set a little way off their middle. That may be to keep
it clear of the surface a hit leaves its effect on, but it is a guess.

## Lamps and beacons

The lamps on buildings and robots are effects like any other. The sign lamp on Mission 01's
bridges is a ring 1 m wide, a ball, a spark, a glow 9 m across and a light.

**What stands in front of a lamp cuts its glow.** The glow on top of a bridge's pylon is cut
by the pylon's own faces, and shows only in the gaps between them. A player's report calls
that wrong, but it is what the game's code does.

**Lamps burn by night and go out by day.** It is day while the sun's light is above a set
strength. When that changes, every unit and building is told at the same moment, and all their
lamps turn together. By day a lamp shows only its rim, if it has one. Just one, a small lamp
used on buildings, keeps its light on.

| the sky | its clock starts at | the lamps go out | they come on again |
|---|---|---|---|
| of the training missions | 01:30 | at 02:45, 48 s in | at 11:54, 6 min 31 s in |
| of C02 M04 | 01:20 | at 01:42, 14 s in | at 10:30, 5 min 44 s in |

In the recording of Mission 04's briefing the two red lamps and the yellow one on the teleport all
go out in a single frame. Recordings have the lamps turn up to 3 s earlier than the table, most
likely because the sky's clock starts before the camera's.

**Only what stands at that moment is told.** A building raised or a unit built during the day
has its lamps lit until the sun next turns. This follows from the code, and has not been seen in
a recording.
