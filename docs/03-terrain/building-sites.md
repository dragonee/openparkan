# Building sites

A building does not stand on the land. It is let into it. When a building is placed, the
game cuts a hole in the ground to fit, lays a band of grey stone round the hole, and sets the
building down at the average height of the ground there. That band is the **footing**. The
hole is what lets the control pod of a Large Factory lie 12 m below the surface.

The proof behind this page is in [evidence/building-sites.md](evidence/building-sites.md),
under the same headings.

## What placing a building does

Every kind of building has a ground plan with two outlines. The **inner outline** is traced
from the building itself. The **outer outline** leaves some clearance round it. In Mission 02,
*The Constructor*, the band between the two is about 10 m wide:

| | Large Factory | Outpost |
|---|---:|---:|
| inside the inner outline | 13,389 m² | 2,874 m² |
| inside the outer outline | 19,249 m² | 6,140 m² |
| triangles of the ground it cuts into | 13 | 5 |

The game then does this:

1. It finds the triangles of the ground that lie inside the outer outline, and those the
   outline cuts across.
2. It takes all of them out. Of those that were cut, it puts back the part outside the
   outline.
3. It fills the band between the outlines with the footing.
4. It joins the new triangles to each other and to the land round them.
5. It works out how the new ground catches the light.
6. It moves the building up or down to the average height of the ground along the outer
   outline.

**Inside the inner outline nothing of the land is left.** The building's own floors are the
only ground there ([24-motion](../24-motion/buildings.md#the-ground-inside-a-building)).

**If it does not work, the building is turned a little and tried again**, by about half a
degree at a time, all the way round if need be. It fails, for one, where the outline runs off the
edge of the land. A building that fits goes in at the angle it was given.

**A building put up during play is let in the same way** as one that is there when the mission
begins. For one a [builder](../32-builder/) puts up, that happens 40 seconds into the construction.

## How the ground is cut

**The cut follows the outline exactly.** The part of a triangle that stays is divided into
smaller triangles, with the same materials as before, and these reach right up to the
outline and no farther.

**The outer outline is laid over the ground.** It gets an extra corner wherever it crosses
from one triangle of the land to another, and each corner lies on the ground. The Large Factory's outline has
14 corners in its plan and 29 once it is laid on the ground of Mission 02.

**The footing fills the band and nothing else.** The band is divided into triangles so that
none of them crosses either outline. (The method is known as a *constrained Delaunay
triangulation*. The parts left of the cut triangles are divided in the same way.)

## The footing

**The footing is a slab of grey stone.** Each map keeps the first place on its list of
materials for it, and no triangle of the land as shipped uses that place. The stone's
picture repeats every 15 m, where the ground's own is
[70 m across or more](file.md#the-grounds-textures). The ground's fine grain is not drawn
over it.

**On uneven ground a footing slopes.** Its outer edge follows the ground, and its inner edge is
at the height of the building's base. When a [builder](../32-builder/) is given a site, the game
works out a footing in the same way, to measure how steep it would be.

## How the footing is lit

The game lights the ground by the direction it faces at each corner. For the new ground it has to
work that direction out: it takes the average over the new triangles that meet at the corner.

**Not all of them count.** In some places the light runs smoothly from one triangle of the footing
to the next, and in others the edge between them shows. Which it is depends on two things that
have nothing to do with the shape of the ground:

- where the picture of the stone begins to repeat;
- the order in which the game happened to make the triangles.

**A recording shows lit footings.** In the briefing of *The Field Base*, openparkan's footings
are 3 to 4 levels of 255 off the recording when they are lit, and 9 to 17 when they are
not. The recording cannot settle which triangles share their light: the ways tried differ by
less than a level. Light that runs smoothly over the whole band fits it worst.

## How the new ground joins the old

A machine follows the ground from each triangle [to its neighbour](file.md#what-a-triangle-records).
So the new triangles are given neighbours too:

- the parts left of the cut triangles are joined to each other, and to the land round the
  hole;
- the footing is joined to them all along the outer outline.

A machine therefore walks from the land onto a footing, and off it again, as if it were all one
ground.

**The inner edge of the footing is joined to nothing.** The land ends there. A machine that
steps over it has to look for the ground afresh, and finds the
[building's floor](../24-motion/ground.md#finding-the-ground).

**Some cuts cannot be joined up.** When two neighbouring triangles are both cut, and the edge they
share lies wholly outside the outline, the game gives up on that cut. It turns the building a
little and tries again.

## The height a building is set down at

**A building's base goes to the average height of the corners of its outer outline**, as it was
laid over the ground. The surface of water does not count as ground for this.

The missions place 167 buildings, and 154 of them follow this rule. Their files already have
them at that height, so nothing moves when a mission begins.

**The other 13 are marked to keep the height their mission gives them.** Nine are
bridges. The other four are in Campaign 2, Mission 03: two mines, a factory and a generator.
All but one of the 13 stand 0.2 to 5.2 m off the average. How the mark works is in
[04-missions.md](../04-missions.md#the-start-flag-keeps-a-building-at-its-file-height).

**The order buildings are placed in matters a little.** When two stand close together, the
outline of the second can cross a triangle that the first has already cut. It then
crosses more edges, gets more corners, and has a slightly different average. This happens to
8 of the 167. Four of them stand 3 to 14 cm from where they would on uncut ground, and the other
four stay where they were. The outlines themselves never overlap.

## In openparkan

The ground that machines walk on is cut and joined as described here, building by building.
What is drawn differs in three small ways:

- **The hole is cut out of the picture of the ground**, in small squares, and not by dividing
  the triangles. A strip buried under the ground hides the ragged edge.
- **More triangles share their light at a footing's corners** than in the game. openparkan goes
  by where the stone's picture repeats, and not by the order the triangles were made in.
- **A building made with the console** is set down by the average over the ground as it was
  before any building was placed.

For anyone writing an engine of their own, the evidence has the whole procedure in seven steps
under this heading.
