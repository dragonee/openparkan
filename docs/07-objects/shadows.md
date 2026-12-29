# The shadow under a robot

Every robot casts a shadow on the ground. It is not a round blob: it is the outline of the machine as
its light sees it, and it lies over the slopes under it. It fades as the robot climbs away from the
ground, and it is deeper in bright sun than at dawn. Buildings cast no shadow.

The proof behind this page is in [evidence/shadows.md](evidence/shadows.md), under the same headings.

## Who casts a shadow

**Robots do**, and to the game an HQ or a monster is a robot too. Buildings do not, and neither do the
guns that stand on them. The game could draw a building's shadow, but the
[setting for it](../10-sky/colour-and-fog.md#the-render-settings) is off as shipped.

A robot goes without a shadow when:

- **it is well out of view**: more than 100 m past the edge of what the camera sees;
- **it is very small on the screen**: under 4 pixels;
- **no light counts for it**;
- **twenty others have theirs already.** Twenty shadows is the most a frame takes, and they go to the
  first twenty robots the game comes to as it draws. That order is not nearest first. It hangs on where
  each robot happens to lie in the computer's memory.

In the hero's own view, from inside, his shadow should be there as well. That is inferred: he is drawn as
any robot is.

## How large it is, and which way it falls

The shadow is a picture on a square. The square is as wide as the sphere round the whole machine: about
4.4 m for the hero, whose sphere has a radius of 2.18 m. It stands about the middle of the robot and
faces the light, and from there it is carried along the light down to the ground.

**By day the light is the sun**, taken as a little steeper than it is.

**A lamp pushes the shadow away from itself.** It does so if it is switched on, has a range of at least
10 m, and reaches the middle of the robot. The sun and all such lamps are added up into one direction, so
a robot has one shadow and not one for each light.

## The robot's outline

The game draws the robot in black, as seen from the light, into a small picture, and lays that picture on
the square.

- **The picture is 64 pixels square** for a robot that is large on the screen, and 32 for a smaller one.
  There is room for 12 of the first kind and 16 of the second. When one kind runs out, a robot may get
  the other.
- **It is drawn afresh every second frame.** In between, the last one is used again.
- **Its edge is softened by one pixel.**

## Which ground it lies on

A shadow falls on the landscape, and on the surface of water. Buildings, trees and other machines take
none: the search for the ground does not see them.

**Most robots** have a radius under 10 m. The game looks along the light from each of the square's four
corners, from four of the robot's radii above the corner to 100 m below it, and takes the piece of ground
each look meets. Between two corners it adds the pieces that lie round a point the two share. If they
share none, nothing is added between them.

**Large robots**, of a radius of 10 m or more, take all the ground under them, at any height. That is 54
of the 296 units the missions place, the HQs and the monsters among them. The bottom of a lake is left
out, and its surface is not.

The square is then cut to fit each piece of ground, so the shadow bends with the slopes and stops at the
edge of the last piece.

## How dark it is

Three things decide how much light a shadow takes from the ground:

1. **How bright the light is.** On Mission 01 the shadow of a robot standing on the ground takes 14% of
   the ground's brightness at dawn, when the sun is low and dim, and 66% by the middle of the morning.
2. **How far down the ground is.** The shadow keeps 94% of its depth after 25 m along the light, 75%
   after 50 m, 44% after 75 m, and nothing after 100 m. The distance is counted from where each look
   starts, above the robot. Large robots are let off: their shadow does not fade with height.
3. **How the ground is turned.** A slope that faces the light takes the whole shadow, and one turned
   away takes less.

If several lights count, the strongest sets the brightness.

The shadow only darkens. It has no colour of its own, and fog lies over it as it does over the ground.
See-through surfaces and effects are drawn on top of it.

## In a recording and in openparkan

A recording of the first training mission shows the hero from outside, 221 seconds in. His shadow is a
soft-edged band from his feet. The grass keeps 50 to 55% of its brightness in the middle of the band, and
37% nearer the feet, where the rules on this page give 36%. The grass itself is as uneven as that
difference, so this shows that the depth is right and no more.

openparkan draws shadows by the same rules, with three differences:

- the twenty shadows go to the nearest robots;
- lamps do not push a shadow yet;
- the [new ground laid round a building](../03-terrain/building-sites.md) takes none.
