# How the AI finds its way

Before an AI unit moves it plans the whole route: over ground marked as walkable,
round trees, stones and buildings, across bridges, and into a building by its own
ways in. Then, stretch by stretch, it works out how to get round what stands in the
way. That is why some canyons are crossed only by their bridge, why two units sent to
one place may take different ways, and why one sometimes stands at the foot of a
bridge until another is over.

Most of this is about units on the ground. **A flyer over open ground plans
nothing** and goes straight. It plans as the others do when it sets out from a
building or is sent to one.

The proof behind this page is in [evidence/routes.md](evidence/routes.md), under
the same headings. How a machine then drives its route is in
[driving.md](driving.md).

## The map a route is planned on

Every mission has a second map under the one you see. It divides the ground into
polygons called [areals](../08-arealmap.md), and marks each one as walkable or not.
A route goes from one walkable areal to the next across the edge they share, or
through a building by its own net of points.

Each step has a cost:

| step | cost |
|---|---|
| to the next areal | the distance between the middles of the two, plus 1 |
| from the ground onto a building's way in, or off it | 1 |
| from one point to the next inside a building | 3 × the distance, plus 5; a flat 10 at some points |
| from one half of a bridge to the other | 0.1 |

So a metre inside a building counts for about three outside. Height is not counted
between areals.

**Bridges are the only way over some canyons.** In *The Iron Monster* (C02 Mission
01) a canyon runs across the valley, its floor at 18 m between banks at about 50 m.
Everything in it is marked as not walkable, so no route goes down there. A bridge is
two buildings, one on each bank, and the join between them is a step like any other.

## What cuts the map

Things that stand on the ground are cut out of it, and routes go round the hole.

- **A tree or a stone** cuts out the whole box its model fits in, laid flat on the
  ground: a tree's canopy, and not only its trunk. Some are very large. One tree's
  box is 92 × 113 m, and one stone's 64 × 139 m. Shoot one down and its hole goes with
  it, five seconds later.
- **A building** cuts out the outline of its ground plan. While a building's
  construction sphere is up, the hole can be an eight-sided one round the sphere, or
  none for a while.
- **A destroyed building's hole stays for good.** Routes keep going round it. One
  destroyed while it is still going up leaves the hole it had at that moment: none in its
  first 30 s, and after that the eight-sided one, which is wider than the building.

Where two holes overlap they become one. An areal that is cut through falls into
separate pieces, and each piece is then a step of its own, however small: a corner left
over beside a building counts as much as a field. An areal that lies wholly under one
thing is gone. A stone in the middle of an areal leaves its steps as they were.

**A ground unit cannot be sent to a point inside a hole.** One that stands idle in a
hole walks out of it ([driving.md](driving.md#walls-holes-and-bad-ground)).

## Ways into and through a building

A building has a net of points to walk along, joined by links: its **hall way**. Some
of the points are **exits**, which join the net to the ground outside. Nearly all of
them stand outside the building's own hole, by 2.7 to 31.6 m. In the missions with a
hero to play, 1,036 of the 1,075 exits can be reached from the ground.

**Most points let only small units through.** Each has a limit:

| who may pass | where |
|---|---|
| any size | bridges, the yards of mines and stores, the hangar, the Small Generator, the approaches to the factories |
| up to the building's own size | a few points of the three factories |
| tiny and small units only | everywhere else, with every control pod |

So a medium or a large unit is never given a route to a control pod. The same limit
stops it from [capturing one](../27-ownership/). Nearly half of the
units and buildings the missions place are medium or large.

**Some links are for flyers only**: two in each kind of mine and four in each kind of
factory.

**A damaged part is closed.** Where a part of the building shows damage, the points
on it are refused to everyone. A unit already standing there may walk off.

Doors are no obstacle here: they open for a unit on its way through
([buildings.md](buildings.md#doors)).

## Choosing the way

The search starts from the unit and always follows the most promising way first:
the cost so far, plus the straight distance still to go.

**The way it finds is not always the cheapest.** At every step the whole cost so far
is raised by a random amount, up to 70%. Two units sent to the same place may
therefore go differently, and so may one unit sent twice.

A goal is refused when:

- there is no areal under it, or the areal is not walkable and the unit cannot fly;
- it lies inside a hole, for a ground unit;
- no way is found. The search gives up after looking at 2,048 places.

Nothing tells the search beforehand that there is no way. The game does number the parts
of a map that hang together, and never looks at the numbers. On 23 of the 33 maps there is
more than one such part.

The old route is thrown away before the new one is looked for, so a unit whose goal is
refused is left with neither.

**A unit that finds itself on ground it should not be on** looks for a way off at
random. It tries 50 spots within 30 m to each side, then 50 more in a square 3 m
wider each way, and so on up to 500 m. It goes straight to the first spot that is
walkable. An animal's square doubles at every try.

## From one areal to the next

A route is a list of areals, and has to be turned into places to go to. For each
step the game looks at the edge between the two areals:

1. **If the straight line to the goal crosses the edge**, the unit goes through
   there.
2. **If it does not**, the unit goes through one end of the edge, 3 m in from the
   corner. It takes the end that makes the way to the goal shorter. Out of a piece of
   a cut areal, the place is a fifth of the edge's length in.
3. **Two places are set down**, and neither is on the edge: one just before it, by
   0.2 m or more, and one just after it, by 0.5 m or more (0.2 m out of a piece).

The next step is worked out from the second of the two.

**Areals can be bent.** Of the 34,662 in the game, 10,441 turn inwards at some
corner, so a straight line across one can leave it. Where such a line also runs into
a building, the unit goes round by the areal's corners, 1 m in from each. The game
compares the two ways round to take the shorter, but adds one of them up wrongly, so
it sometimes takes the longer. In a piece of a cut areal it keeps as much as 5.8 m
in, and nothing stops that from landing inside the building.

## Round an obstacle

The last part is worked out on the way, one areal at a time, just before the unit
crosses it:

1. It draws a straight line to the next place. If nothing is in the way, it goes.
2. If the line runs through a hole, or out of the areal and back, it deals with the
   nearest of these first. It goes round a hole by the shorter way, and round a bend
   in the areal's own edge by the smaller turn. A hole that reaches over the areal's
   edge counts as part of that edge.
3. It heads for the last corner it can see on that side, and stands off it: by about
   1.4 m at a right angle, by less at a blunter one. From there it starts again.
4. If the spot beside the corner lies in another hole, or outside the areal, it goes
   along the obstacle's own outline instead. There it leaves out one of the corners.
5. After 100 tries it gives up and goes straight.

A place less than 3 m away in the same areal is skipped.

**The unit's size plays no part.** A large walker rounds a corner as closely as a
small one, and if it touches something, the [collision](collision.md) pushes it
clear. Round a tree there is room to spare: the hole is the size of the whole canopy,
and the trunk stands well inside it.

A flyer sent straight from open ground to open ground ignores all of this. One whose
route was planned goes round obstacles as a walker does.

## Waiting for a clan mate

A point on a bridge or in a building can be booked, by one unit at a time. A unit
that comes to a bridge or a building books the points ahead of it, and gives each back
as it passes.

**A unit waits for others of its own clan.** If a clan mate holds one of its next two
places, or a point in the run right after them, it walks to the end of what it has
already planned and stands there until the points are free. It does not wait for
another clan's units, and a unit that is [escaping](../31-packages/) waits for nobody.

In openparkan this shows mostly at bridges. The hero's second wingman in *The Iron
Monster* waits 22 s for the first to cross. When every mission was left to run for
150 s with nobody at the controls, three warbots waited, in C02 Mission 03 and C03
Mission 01, each on patrol behind another at a bridge, for 6 to 18 s. With orders
from a player it can happen to any two units of a clan sent over one bridge or into
one building.
