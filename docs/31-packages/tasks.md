# What a unit does, step by step

An order gives a unit a **task**, and the task is what you see on the map: an attacker
that never stands still, a guard walking its round, a helicopter that stops at the corner
of a factory before it goes in, a unit that walks out of the building it has just taken.
This page follows each of these from beginning to end.

Tasks are stacked. The unit works on the top one, and when that is over the one beneath
starts again. It looks at its task once or twice a second, and each such look is a *tick*.

The proof behind this page is in [evidence/tasks.md](evidence/tasks.md), under the same
headings. The orders themselves are in [orders.md](orders.md), and what a unit takes up
by itself is in [reactions.md](reactions.md).

## The attack, tick by tick

An attack has two phases. Which one a unit is in depends on how far it is from its
target, measured across the ground:

| distance to the target | phase | speed |
|---|---|---|
| 200 m or more | closing in | full |
| under 200 m | fighting | 70 to 100% of full, drawn afresh for each move |

In both phases it moves the same way:

1. It picks a point 50 to 100 m short of the target and up to 80 m to one side.
2. It goes there.
3. After 8 to 16 seconds, or when it has nearly arrived, it picks another.

So **an attacker never holds still**: it circles in front of its target. The distances are
the same whatever guns it carries. While it closes in its guns are on the nearest enemy,
and only within 200 m are they on its own target
([reactions.md](reactions.md#the-fire-control)).

**Every ten seconds or so of a fight it goes right up to its target**, to a point at most
27.5 m off on each axis, and then draws off again. It does not if its guns fell silent within
the first ten seconds.

**A target inside a building is gone in after.** A tiny or small unit goes in by the
building's own ways to where its target stands. Larger ones are let onto bridges, but not into
rooms. Such a unit goes to a corner of the building, and if a wall hides its target it **fires
on the building**, unless that is its own clan's. An animal goes in nowhere. And a unit
standing in a ruin attacks no unit outside it.

**An animal** picks a new point sooner, every 4 to 8 seconds as it closes in and every 5
to 10 as it fights. Three times in ten it goes straight at its target.

**A building is attacked from close by.** The unit goes at full speed to a point 5 to 20 m
inside the sphere round the building, and picks another once it is there. Its guns are on
the building from the start, at any distance.

**It ends** when the target is gone, or has become its own clan's. An attack that names no
target takes the nearest one, and is cancelled when there is none. An attack a unit takes up by
itself is also cancelled when it has no weapon. An ordered one skips that test.

Some figures the game has names for do nothing: a least fighting distance of 30 m, a
closing speed of 80 to 100%, a patrol's attack range of 400 m.

## The patrol, tick by tick

A patrol guards a place, a building or a unit of its own clan. It is what *Guard* gives,
and the order mission scripts give most. The unit draws a loop of points and walks it
round and round, until a timer runs out and it draws a new loop.

| guarding | points in the loop | where | speed | new loop after |
|---|---|---|---:|---|
| a place | 15 to 19 | at random, up to 60 m from it on each axis | 80% | 20 to 30 s |
| a unit | 3 to 7 | at random, up to 60 m from where it is, on each axis | full | 5 to 15 s |
| a building | one for each corner of its ground plan | 30 m out from the corner | full | 60 to 120 s |

An order may give a radius of its own in place of the 60 m. For a building it moves
none of the points, and only sets how near an enemy must come and how far the unit may go
after him.

**It takes up fights only on its own ground**: with an enemy inside the radius, measured
from what it guards and not from the unit. A patrol of 60 m about a place ignores an enemy
61 m from that place, however close he is to the unit. For a building the radius is 30 m
unless the order gives another. About a guarded unit it reaches farther, to some 86 m,
because distances there count for only 0.7. Its guns shoot at the nearest enemy within
500 m all the while.

**A patrol never ends by itself.** It fails when the unit or the building it guards is
gone. Otherwise only another order takes it away. Some cases are special:

- **A tiny or small unit told to guard another clan's building**, an ally's too, captures it
  first, walks out, and then guards it. So it also takes back its own once lost. With more
  orders waiting it just goes on to the next.
- **A place with no walkable ground about it** leaves a ground unit standing where it is,
  for good. One of the places a script of *The Lost Key* (C02 M03) names is like that.
- **A unit already on a building** when it is told to guard one stays where it is, with
  its guns on the nearest enemy.

## Where a search looks

*Search and capture*, *Seek and destroy* and *Search minerals* are one task with
different goals. It does not use the unit's own [radar](../25-sensors/). It looks at **its
clan's map**, which holds every unit and building in the mission, whether a radar has seen
it or not. That map is brought up to date every 2.9 to 5.9 seconds, and sooner around the
clan's radars.

| search | what it looks for | which it picks |
|---|---|---|
| *Search and capture* | a finished building of any other clan, of the [kinds it may take](orders.md#search-and-capture); never a main teleport or a bridge | the nearest; a generator counts at half its distance |
| *Seek and destroy* | enemy warriors, builders and transports within 3,000 m | the nearest it can get to |
| *Search minerals* | [lodes](#mineral-lodes) nobody has found | the nearest |

**Heroes and headquarters are never hunted.**

**With nothing to go for, the unit roams.** It walks to a random point on walkable ground,
at least 100 m from the edge of the map. It looks again when it gets there, or when its
timer runs out: after 3 to 6 seconds on *Search and capture*, after 15 to 30 on the
others. So a capturer with nothing left to take keeps turning back and forth.

**A capturer with enemies near should run, and mostly cannot.** With nothing left to take
and enemies within 300 m, it works out the way that leads away from them. But it counts
that way from the corner of the map and not from where it stands. On 26 of the 33 maps
there is no walkable ground there, so it roams. This is probably a slip in the game, but
that is a guess.

## The capture, tick by tick

Only tiny and small units can capture. *Capture building*, a click on a building and a
mission script send a unit to one building. *Search and capture* sends it from one to the
next.

1. **It picks a building**, and does not look for a better one on the way.
2. **A flyer first goes to a corner**: the corner of the building's ground plan nearest to
   it, of those on walkable ground. It stops there. A unit on the ground skips this step.
3. **It goes in** by the building's own ways, a flyer too, to the control pod
   ([routes.md](../24-motion/routes.md#ways-into-and-through-a-building)). A building that
   is still going up cannot be entered.
4. **Standing in the pod takes the building** ([27-ownership](../27-ownership/)). If the
   pod is not open yet, the unit tries again at every tick.
5. **Then it depends on the order.**
   - Sent to one building, its task is over, and it [walks out](#the-escape).
   - On *Search and capture* it sets off for the next building from where it stands. A
     flyer does not stop at a corner this time. With none left, it roams.

If somebody else of its clan takes the building first, or it is destroyed, a unit sent to
one building is done, and one on *Search and capture* picks another.

**Nothing gives up a blocked way in.** A unit whose way to the pod is stood in goes on
trying for as long as it is. In two plays of *The Dead City* (C04 M02) on our engine, the
longest of nine captures by flyers took 49.5 s from the corner on.

## Mission 04's two captures

*Teleport*, the fourth training mission, shows all of this. The player sends his Tiny
Helicopter out on *Search and capture*, and it takes two neutral buildings.

It goes for the Large Factory first, 549 m from where the mission puts it, and then for
the Research Center, 591 m from there.

| | the recording | our engine |
|---|---:|---:|
| from the order to the factory's corner | 42 s | 39.6–41.9 s |
| from the order to the factory taken | 89.5 s | 89.3–92.8 s |
| from there to the Research Center taken | 80.5 s | 71.8–81.9 s |

**It waits about eight seconds at the factory's corner.** It has come to rest just inside
the outline of the building, and that outline is a hole in the map units find their way by
([driving.md](../24-motion/driving.md#walls-holes-and-bad-ground)). So it turns, goes a
few metres out, turns back and only then sets off round the factory to its way in. On our
engine it sometimes stops just outside the outline instead, and then takes the factory
some eight seconds sooner.

**It goes straight from one building into the other**, without stopping at the Research
Center's corner.

**Nobody is sent to take the Teleport.** *Search and capture* skips it and *Capture
building* refuses it. No unit could walk there either: the valley, the middle plateau and
the Teleport's plateau are three separate pieces of the map that routes are found on. A flyer sent there
with *Route* arrives, but does not go onto the pod by itself.

Later in the recording the player gives the helicopter another order. It goes to a dock,
comes out and stands still. That fits a *Refit*, but the click itself cannot be made out.

## Mineral lodes

A **lode** is a spot with ore under it. The mission file lists them, each with a position,
an amount and a mark that says whether it has been found.

- **A unit on *Search minerals*** walks to the nearest one not found, and marks it when it
  is within 10 m.
- **A [mine](../23-economy/)** adds up every lode within 250 m across the ground, and marks
  them all as found. That sum is what it has to dig.

There are 28 lodes, in 13 of the 29 missions, and no mission has more than four. Of the 28,
17 are marked as found from the start. Every mine that a mission places stands within
250 m of one. The amounts run from 10,000 to a 1 with twenty zeros.

## The escape

The escape takes a unit off a building and out into the open. The status line reads
*escaping*. No menu offers it and no mission script asks for it. The game gives it by
itself:

| when | where it goes |
|---|---|
| a unit stands on a building with nothing to do, or with an order to stop | a random point in the open |
| a factory has just made it | a random point in the open |
| the player lets go of a robot that stands on a building, or raises its auto-driver from level 0 to 1 there | away from that building |
| a small unit has captured the building it was told to guard | away from that building |
| a building's construction sphere goes up, for every unit inside it or within 15 m of it, and again at each of its steps, within 20 m | away from that building |
| a flyer with nothing to do is over ground nothing can walk on | a random point in the open |
| a flying transport finds no way to its mine or its warehouse | a random point in the open |

**A random point in the open** is on walkable ground, within 150 m of the unit on each
axis. If 400 tries find none, the unit looks within 300 m, then 400 and then 1,000.
**Away from a building** is 20 to 70 m beyond its
[construction sphere](../32-builder/), in any direction.

The unit goes at full speed, and **nothing interrupts it**, neither a fight nor a refit.
The escape is over when it arrives. One from under a construction sphere lasts until the
sphere has cleared its area, and for a flyer until the sphere is gone.

**A unit that falls idle gets no escape** on a ruin, on a destroyed building, or on a part
of a building that shows damage.

**A robot loses its orders** when you take it with the auto-driver at level 0, and again
when you let it go from there.

After a capture the escape follows when the task ends, as it does after *Capture
building*. *Search and capture* does not end there, so such a unit gets no escape. It goes
from the building it has taken straight to the next one, as Mission 04's helicopter does
in the recording.

## Which paths a unit leaves a building by

A building has one net of paths, its **hall way**, and a unit on the ground leaves by it.
It knows which point of the net it is at. One made in a factory starts out at the point
where it was made.

**A unit that has lost its place is put back.** The game moves it, at once and with
nothing to show for it, to the nearest point of the net on the same part of the building.
This happens:

- when a unit on its way to a random point in the open is still on the building after 20
  seconds;
- when the player lets go of a robot on a building;
- when a unit in a building has strayed too far from its path. On a bridge it is left
  where it is.

Of the 390 parts of buildings a unit can stand on, 211 have no point of the net. From
there an escaping unit draws a new point to go to, and tries again 20 seconds later. A
robot let go of there is not moved, and escapes from where it stands to a random point in
the open, as any unit with nothing to do on a building.

**A flyer counts as on a building only once it has been wholly inside the sphere round
it.** One that comes over a roof from outside is not on it, and gets no escape. One that
climbs out still belongs to the part it was last over, until it has open land under it.

Mission 04's helicopter begins with an escape. On our engine its first point lies over
the Small Generator, it is still up there after 20 seconds, and it flies on to another
point: 41 to 46.5 seconds in all. In the recording its first point lay in the open, and it
was there in under 12.

## A task's limits

A task can carry limits: a time, a circle about a place, or a distance from a unit. Past
any of them it ends, and the task beneath starts again. The time counts from the task's last
start, and the distances are measured in three dimensions, so height counts.

An order from a script carries no limits. They are for the attacks a unit takes up by
itself, and come from what it was doing before:

| the unit was | the attack is held within |
|---|---|
| without orders | 1,000 m of where it stood |
| guarding a place | the patrol's radius + 60 m of it: 120 m by default |
| guarding a building | the radius + 80 m of it: 110 m by default |
| guarding a unit | the radius + 60 m of it: 120 m by default |
| guarding a unit, and answering a [call for help](reactions.md#the-call-for-help) | 1.3 × the radius + 78 m of it: 156 m by default |

A guard drawn past its limit drops the attack and starts its patrol again, with a new loop.

**Two things in an order do nothing.** A mission script can give an order four figures, for
success, survival, time and independence, and none of them reaches the task. An order can
also be marked to be given again once it is done, but nothing in the game sets that mark.
