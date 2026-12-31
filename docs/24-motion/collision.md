# Collision between objects

When two objects touch, the game works out one push that would separate them and
shares it out by weight. That is all a collision does. Nobody takes damage and
nobody loses speed, so units slide around each other and the lighter one gives
way.

The proof behind this page is in [evidence/collision.md](evidence/collision.md),
under the same headings.

## Who takes part

Everything placed in the world can be bumped into: units, buildings, trees,
stones. Only units and rounds can be *moved* by it, so a pair is looked at only
when it has one of them in it. Two buildings, or a tree and a stone, are never
compared.

A pair is first tested as spheres, and most objects have one. Units and
buildings have two:

| | first sphere | second sphere |
|---|---|---|
| a unit | encloses the whole machine; says whether a pair is close enough to look at | the tighter one, drawn round its parts; this is what is stopped and pushed. A flyer is also [held over the ground](ground.md#holding-the-body-on-the-ground) by its centre, while a machine on legs, wheels or tracks stands on those |
| a building | encloses the whole building | a dome over its ground plan, reaching 5 m past the farthest corner (20 m for a mine), that only rounds meet: it is where a [shield's bubble](../26-damage/evidence/shields.md#a-round-meets-a-bubble) stands |
| anything else | encloses the object | none |

**A unit inside or on a building belongs to that building.** It collides with
the building and with the units and rounds that are there too, and with nothing
outside. This is what lets a machine cross the join between two halves
of a bridge ([ground.md](ground.md#standing-on-a-bridge)).

The landscape is not part of this. The [ground](ground.md) holds units up by
rules of its own.

## How the push is worked out

The larger sphere of the pair is the **obstacle** and the smaller is the
**mover**. The mover's sphere is tried against the triangles of the obstacle's
most detailed mesh, in three steps:

1. **A wall stops it.** If the way it moved this frame runs into the front of a
   face, it is put back where the frame began.
2. **Narrow doorways stop big machines.** Every doorway is spanned by a face
   that small units walk through. If its shortest side is under about 15.3 m it
   stops size class 4, and if under about 12.6 m it stops class 3 as well. The
   hero is class 2.
3. **The shape pushes it out.** Each face the sphere overlaps pushes from its
   nearest point, the closest face first. A face adds only what the faces before
   it have not already given. A face hidden behind another does not push, and
   the whole push is never longer than four times the sphere's radius.

Tree leaves are marked so that they neither stop nor push. Nor does the invisible face that spans
a doorway hide the door behind it, so a shut door holds a machine off with its whole front. A door
can pin a machine against a wall or a ceiling. It does not throw it.

**A robot's sphere counts as at most 7.5 m in radius here**, however big the
robot is. That limit is what lets large robots out of the factories that build
them ([below](#which-doors-a-unit-fits-through)). Animals have no such limit.

## How the push is shared

By the **square** of the mass, where the mass is the "Weight" on the unit's stat
panel. Shipped units weigh from 271 kg, a small animal, to 4,805 t, the Small
Tower.

| the hero (3,300 kg) meets | the hero takes |
|---|---|
| an enemy of 3,239 kg | 49% of the push |
| a flyer of 25,699 kg | 98% |
| a tree, a stone or a building | all of it |

## Where it falls in a frame

1. The machine moves.
2. Collisions are found, and the pushes made.
3. The [ground contact](ground.md#holding-the-body-on-the-ground) sets the body
   on the ground.
4. The frame is drawn.

So a push into the floor is lifted back before anyone sees it, and only its
sideways part shows.

A push moves the machine's position and leaves its velocity alone. Flyers take it
as it is. A machine on legs, wheels or tracks is pushed only sideways: the
up-and-down part is dropped and the rest stretched to make up the length, by
four times at most. The exception is a push downward while it stands on a
building, which it takes whole.

**What is drawn is between two places.** A machine moves in steps longer than a
frame, and is drawn part of the way along its current one. A machine driven by
its speed is drawn along a straight line. A walker is drawn where its animation
has its body, which is why its planted feet do not slide.

## What it comes to in play

- On Mission 01 the hero is smaller than everything there is to bump into, so it
  is always the one that moves.
- A push straight up does almost nothing, because there is no sideways part to
  stretch.
- Units slide along buildings, stones and trunks, and walk through leaves.

## Which doors a unit fits through

What has to fit is the sphere that is pushed: at most 15 m across for a robot,
and its top no higher than the lintel.

| door | wide | high |
|---|---:|---:|
| Large Factory, front | 22.1 m | 15.4 m |
| Medium Factory, front | 19.2 m | 12.9 m |
| Small Factory, front | 15.4 m | 7.6 m |
| the factories' side doors | 11.5 m | 5.9 m |
| bunkers | 8.1–9.8 m | 5.7–5.8 m |
| mines and warehouses | 9.1–9.5 m | 5.8 m |

- **Large robots leave the Large Factory** with 3.5 m to spare on either side.
  With the sphere round the whole machine, 20 of the 37 the missions place would
  be too wide for its door.
- **Small walkers fit everywhere.** A medium or a large walker is too tall for a
  bunker, a mine, a warehouse, or a factory's side door.
