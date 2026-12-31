# How the AI drives a machine

The AI presses no keys. It is given a place and a speed, works out a
[route](routes.md), and lays a trail of points along it, each with the time the
machine should be there. The machine is then steered along a smooth curve from
one point to the next. Most of what a player notices follows from that trail:
units that swing wide out of a corner, flyers that rise far over a roof, a
machine that arrives and stands a moment before it does anything.

The proof behind this page is in [evidence/driving.md](evidence/driving.md),
under the same headings. Where it says *our engine*, the figure was measured on
openparkan and not on the game.

## How fast the AI asks to go

An order asks for a share of the speed the machine can do *now*, which its
engines and its load set ([speed.md](speed.md)). The built-in shares are:

| order | share of the current top speed |
|---|---:|
| go somewhere, build, carry ore, patrol round a unit | 100% |
| patrol a place | 80% |
| finding a way close to a building | 80% |
| attack | at least 70% |

The answer is then held between two limits. It is never over the current top
speed (or 600 m/s), and never under 2 m/s.

**Difficulty does not slow the AI's machines.** The game has a setting for it,
and a file that would set it to 70%, but nothing ever loads that file.

## From a route to timed points

1. **The route** comes as a list of places.
2. **Each stretch between two places is cut into points.** A flyer gets one about
   every 20 m. A walking, wheeled or tracked machine gets a single point at the
   far end, however long the stretch is.
3. **Each point gets a position, a speed and a time.** At least three points are
   kept ready ahead of the machine.
4. **The machine is steered along a curve** that starts where it is and arrives at
   the next point at the right speed and moment.

Because a ground machine rides a whole stretch as one curve, it swings wide of
the straight line out of a corner, and the longer the stretch the wider it
swings.

### How much time a point is given

| point | time allowed |
|---|---|
| the first of several | the distance, at the average of the speed it starts with and the speed asked for, and the time the turn takes; at least 0.2 s |
| one in the middle | the distance at the speed asked for |
| the last, or a ground machine's only one | the distance, at the average of the speed asked for and the speed it should end at; nothing for turning |

A flyer that starts a long stretch from almost standing still first gets time to
turn on the spot, twice what the turn needs.

### Steering

The curve's speed is given to the machine directly. It does not have to build
up to it, but it still cannot go faster than its top speed. So a point that comes
too late to be reached makes the machine go flat out and fall short. It cannot
fling it forward.

**Ground machines only go forward and back** along their points, and turn. Flyers
also slide sideways and climb. The Tiny Helicopter on Mission 01, for example,
can do 33 m/s forward, 20 m/s sideways and 35 m/s up.

**The way it faces has a curve of its own.** It starts from where the hull already
points, swings onto the line to the next point, and arrives facing the way it is
going. A machine at right angles to a point 20 m ahead, with 2 s to get there,
faces within 23° of it after a tenth of a second (our engine). It cannot turn
faster than its turn rate allows.

The steering lets go when the unit is given to the player.

### Arriving

The speed at the end of a walk is 0, and the machine is held there 0.7 s longer.
The AI then has to notice: it looks only every 0.45 to 0.9 s. That is why a unit
stands a moment before its next task begins. A new walk does not wait like this.
It is planned in the next frame.

A machine told to stop on the way slows evenly over one second.

## How high a flyer flies

The height comes from the points and not from the order. **Each point stands 15 m
over whatever is under it**, and what is under it is not always the ground:

| under the point | the point stands |
|---|---|
| open ground | 15 m over it |
| water | 15 m over the surface |
| a building, a tree or a stone | 115 m over its top |

So a flyer whose way leads over a factory climbs far above it. On Mission 02,
when the place the new warbot is sent to happens to lie inside the Large
Factory's outline, it leaves by the front door, turns back, and hangs more than
100 m over the roof (our engine). That place is picked at random: the warbot in
the recording hangs off the factory's end instead, low over the ground.

Two kinds of walk keep a height of their own:

- **Following** a leader: 5 m above the leader's own height.
- **Getting on board**: the game never fills the height in, so it is whatever was
  left in memory.

A tree or a stone that a map places larger or smaller than its model counts here
at the model's own size. Points therefore stay high past the visible edge of a
shrunken stone, and are low over most of an enlarged one.

The AI's settings hold a flying height of 40 m and a near-ground height of 15 m.
Nothing in the game uses either.

### A ground unit under a tree

Ground units get the same heights and cannot climb to them. But the time a
stretch is given counts its length in three dimensions. A point under a tall tree
stands some 200 m up, so a warbot 27 m away from it is given 33 s, and stands
still until they have passed. This happened on our engine, and has not
been seen in a recording.

## Animals

**An animal's points stand 45 to 95 m over the ground**, drawn afresh for each
one. That holds for all 29 animals the missions place, fliers and walkers alike:
9 birds and 9 medusas, 5 tushkans and 6 lobsters.

**Medusas.** A hovering medusa can start moving only at one moment every 3.8 s,
and only if the speed asked of it just then is modest: up to 10 m/s forward and
5.5 m/s up. A steep first climb keeps the forward speed low, so it gets away. On a
level course the speed passes 10 m/s after about 2.4 s, and if its moment comes
later than that it hovers through the whole walk. In the recording of Mission 02
the medusas are already high before the hero's first shot, one at least 42 m up
and the other at least 50.

**Walking animals** cannot climb to their points. The height only lengthens the
time they are given, and slows the speed asked of them along the ground.

**Tushkans get stuck standing.** From a stand they can begin to walk only while the
speed asked for is between 0.6 and 6 m/s, and they check every quarter of a
second. A walk that starts faster than that misses its chance. Their run would fit
the speed, but no movement leads into it, so the animal stands until it is asked
to go slower. On our engine tushkans on *Ballen's Crossing* and *The Lost Key*
stand like this for minutes. The game's should too, by the same rules, but no
recording shows one.

## When a machine falls behind

Points are crossed off **by the clock**, whether or not the machine got there.
When a point's time is up, the unit counts itself as being at that point.

**If it is more than 10 m away, the whole way is planned again** from where it
really stands. On a building the limit is the unit's own radius, but at least
2.5 m. A unit that is shoved, held up or simply late therefore keeps getting a
fresh route.

**A fresh route can turn a unit back.** It may start at a corner behind the unit,
and coming out of the turn there the unit is late again, plans again from the same
place, and can drive to and fro for minutes. By the rules read the game should do this
too. openparkan does not: the second time a unit plans from about the same place, it
goes straight on round what stands in its way.

**A second miss with no new plan in between is a reset.** This is rare. The machine
is stopped and everything it had planned is thrown away. If it is in a building
other than a bridge, it is moved at once to the nearest point of the passages
there. Then it plans again.

## Through a building

Inside, a machine keeps to the building's own network of passages: points joined
by links, some of them through doors ([rooms.md](rooms.md)).

**Going in.** One search covers the open ground and the passages together, and the
entrance is whichever the search reaches first. Nothing compares the entrances,
and the search has some chance in it, so two walks to the same
[control pod](../27-ownership/) can use different doors. The machine first goes
to a spot 3 m outside the entrance, in line with the passage, and then walks in.

**Along the passages.** It cuts each corner, from 3.5 m before it to 3.5 m after.
It reserves the next two places ahead, and any passage points that follow them, and
gives each back as it passes. Another unit of the same clan waits for a reserved
place, unless it is escaping.

**At a door.** The way through is planned only once the door is open and still.
Until then the machine comes to the end of its points, asks the door to open, and
waits. A flyer that has drifted more than 1.5 m goes back to its waiting place.

- Every door has hit points of its own: 5,000 for most, 3,500 for the Small
  Generator's, 10,000 for the factories' front doors and 100,000 for the Large
  Ruin's. A door can also go with the wall it hangs in
  ([26-damage](../26-damage/)).
- **A destroyed door counts as open.** A warbot passed one on Mission 02 in 2.4 s,
  where a working door took it 4.5 s (our engine).

**High exits.** Some exits of mines and factories open more than 10 m above the
ground. Ground units stay away from them because the links there are marked for
flyers alone. The height itself is never looked at.

**Hovering at a corner.** A flyer sent to a corner outside a building hovers there,
15 m over the ground, and does not touch down. No recording shows this moment.

### A flyer that cannot get in

A flyer held up on its way to a pod can be left outside the pod room's wall for
good. The clock says it has reached the pod, so its way there is one straight
line, into the wall. Nothing in its task looks at where it really is. Only
something from outside frees it: a new order, a hit it answers, or the building
changing hands. On our engine this befell Mission 04's helicopter in one or two runs
of 150. It has not been seen in a recording.

## Walls, holes and bad ground

**No route crosses a building.** Its outline is cut out of the ground the search
may use, so a route goes round. A machine that does end up against a wall gets no
help from planning again: the new way leads into the same wall.

**Ground it may not walk on.** An idle ground unit standing there finds a place
to go ([routes.md](routes.md)) and walks straight to it, with no search, at 12 m/s,
or 20 m/s for an animal, whatever its own speed.

**Inside the outline of a tree, a stone or a building.** An idle unit that does not
count itself inside the building walks out from the nearest corner of the outline,
7 m at a square corner, at 7 m/s. If the outline covers the whole piece of the map it
stands on, it goes back towards the last piece it was on instead.

An order given during either walk waits until it is over.

**Flyers** leave such an outline the same way, and have two moves of their own:

- Idle over ground that cannot be walked on, a flyer gives itself the order to
  escape. Mission 04's helicopter does this at the start, before the player has
  given it any order.
- Idle on top of a building, it goes to a random spot 70 m or more away, 50 m
  higher than it is.

**A place that cannot be reached.** A route that ends inside such an outline is
refused, as one across a canyon is. The machine stops within a second and does not
try again by itself. What comes next is up to its task: a plain go order fails.

## Why a big flyer creeps

The monster of *The Dead City* flies most of its way at 28 m/s, and then crawls for
seconds at a time at 5. The crawl comes from how machines change speed.

A machine's movement is a set of [states](states.md), and each accepts a range of
speeds. The monster's chassis, the L-7f's, has four:

| state | forward | sideways | up or down |
|---|---|---|---|
| slow | 4 m/s back to 4 forward | up to 0.5 m/s | up to 15 m/s |
| two in between | 4 to 5 m/s | up to 0.5 m/s | up to 15 m/s |
| fast | 5 to 30 m/s | up to 0.5 m/s | up to 15 m/s |

It changes state only when the speed it is *asked for* fits the new one, and what
it is asked for can be more than it can do. If nothing fits, it stays as it is. In
the fast state that costs nothing: it goes on at its top speed of 28.7 m/s. In the
others it is held at 4 or 5 m/s.

A big flyer is often asked for too much. The monster rides about 30 m over the
ground, while its points stand 15 m over it, so each new point asks it to dive;
and once it is late it is asked for 30 to 60 m/s forward. So it creeps from the
start of a stretch until a moment comes when its forward speed and its climb both
fit, most often after its way has been planned again.

**The recording shows it.** On its second raid the monster sets off at 5 m/s for
about 4 s and only then speeds up to 28. It creeps again over the first 20 m of the
next stretch. All the time it loses is at the ends of the stretches.

Two more things shape its flight:

- **It leans**, and the lean turns part of each climb and dive into speed forward
  ([speed.md](speed.md)).
- **It climbs over the stones on its way**, by the rule for
  [heights](#how-high-a-flyer-flies).

With both in place our engine comes close to the recording:

| | recording | our engine, typical | our engine, range |
|---|---:|---:|---|
| second raid, 380 m of its first stretch | 24.0 s | 25.8 s | 21.7 to 40.2 s |
| first raid, the bunker falls, on the mission clock | 155.8 s | 154.8 s | 145.4 to 166.7 s |

No two raids take the same time. How long the creep lasts depends on where the
machine's steps happen to fall when the order comes.
