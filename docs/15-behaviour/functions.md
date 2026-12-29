# The functions a script can call

A [mission script](scripts.md) gets things done by calling functions the game
offers it: give this unit an order, tell me who owns that building, tell the
player the mission is lost. There are 73, and the shipped scripts use 57 of them.
This page says what they are for, and explains those that decide how a mission
goes. It also covers two things that scripts lean on: the game's debug console,
and the number that carries the difficulty level.

The proof behind this page is in [evidence/functions.md](evidence/functions.md),
under the same headings. The full table, function by function, is there too.

## How a script calls a function

A function has no name, only a number from 0 to 72. The descriptions here come
from what its code does.

A script hands a function some values and gets one answer back, which it can keep
in a variable. Some functions also write a second result into one of the variables
they were handed. Each clan has an AI of its own, and a function works for the
clan whose script called it.

**A fraction put into a whole-number variable is cut, not rounded.** This matters
most for [strengths](#how-strongly-a-place-is-held).

## What the functions do

| they are about | what a script can do | functions |
|---|---|---|
| problems | raise a [problem](planner.md), weigh it, say what ends it, give it units and let them go | 2, 6, 7, 8, 12, 27, 29, 45, 50, 62 |
| groups | gather units for a problem and give them all one order | 24, 25, 28 |
| units | give an order; pick a unit, or set one aside; count them; ask what an object is and whose | 11, 13, 14, 15, 31, 34, 38, 39, 49, 51, 52, 58, 61, 66, 72 |
| places and targets | ask where the base is and how far it reaches; measure how strongly a place is held; pick a target; find a place to build | 18, 19, 35, 36, 37, 40, 44, 47, 63, 64, 67, 68, 71 |
| economy | ask how much power is to spare, how much of a resource is held, and how much more would fit | 3, 16, 17 |
| the mission | send the player a message; keep time; ask whether a unit is in an area; draw a random number; run a console command | 30, 32, 57, 59, 60, 70 |
| designs and research | load the store of [designs](designs.md), say how good a choice the AI makes from it, order research | 41, 43, 56, 65, 69 |
| nothing | 0 always answers 1, and 9 does nothing | 0, 9 |

The other sixteen are never called by a shipped script.

### What decides a mission

**Messages** (30) are what a script calls most, in 244 places. They tell the game
how the mission stands. What the player sees of each is in
[34-progression](../34-progression/).

| the script says | the game |
|---|---|
| mission complete, mission failed | plays the voice for it and records the outcome |
| objective complete | shows it, and plays a voice |
| objective failed | shows it |
| objective in progress | updates that objective |
| a message | plays the message with that number |
| the clan's hero is dead | does nothing |

**Time** (59, 60). Each clan has a clock that counts seconds. One function answers
what it will show after a given delay, the other whether that time has passed. The
clock is moved on 7 seconds at each of the [clan's turns](planner.md#a-clans-turn).

**Where a unit is** (32). The script asks whether a unit was last reported inside
one of the areas laid out on the mission's map, which the game calls routes.

**Who owns an object** (52). The answer is the number of a clan, or 65534 for
something destroyed, or an error if there is no such object. This is how scripts
notice that a building has been captured or lost
([scripts.md](scripts.md#buildings-and-dead-objects)).

**How many are left** (31, 34). One counts the units of any clan by broad class, such
as all robots. The other counts the script's own by exact type. A unit that has been
destroyed or captured **is still counted until its old clan's next turn**.

### Giving orders

A script can order any unit of any clan (15), or a whole group (28). The unit has
the [order](../31-packages/) before the script goes on to its next line. The answer
says whether it was taken, refused, or there was no such unit. Few scripts look: 21
of the 236 calls keep the answer. One limit applies: the script of the player's own
clan can give orders only if that clan is number 0.

A script can also ask for a suitable unit (13, 14): one of some type, or one that can
capture. For this, only a tiny or small warbot counts. A small builder can capture
too when it is ordered to, but no script's request ever finds it. Asked for the
*nearest* one, the game answers with the unit that would get there soonest at the
speed it can do now.

A unit can be **set aside** (51). No problem takes it from then on, until the script
frees it again.

### Finding units for a problem

**A problem's weight is its priority.** A unit busy with one problem is taken for
another only if the other weighs more. When a script needs something for a problem,
such as a new robot, it asks for it at a hair more than the problem's own weight.

A group can be filled in three ways (25):

- with every free unit;
- with every warbot that is free or busy with a different kind of problem;
- with **enough warbots to reach a given strength**: free ones first, then those on
  lighter problems, the nearest to the target first. If there are too few, the
  group is made with what there is, and the script is told how strong it is.

With nobody to take, there is no group.

## How strongly a place is held

Before a clan attacks or defends, its script measures how strongly the place is
held. The game adds up the units standing within a given distance. Each counts for
its guns times its hit points, which is its [strength](planner.md#what-a-strength-is).
The same scale says how large a group to send. A tiny warbot is worth 7.6 to 11.3.

**Buildings count for nothing.** A bunker's guns, shield and walls add nothing to the
sum, so a building with no unit near it is held by 0, however well it is armed. By the
same sum a bunker would be worth 5,820 or 7,213.

**The script gets a whole number.** Anything under 1 becomes 0. An unarmed small flyer
is worth 0.065, so if it is all a clan has free, the clan counts as having nothing.
Five scripts check this before they send anyone to capture.

### The weakest target, not the nearest

| the script asks for | what it gets | function |
|---|---|---:|
| a building to capture | an enemy building that no capture is planned for: a generator if there is one, else a factory, a mine, a research centre, a storage, then anything. Of several alike, the least defended | 35 |
| a building of one type | the least defended of the enemy's | 71 |
| an enemy building inside its own base | the least defended | 64 |
| an enemy unit | the least defended | 36 |
| an intruder near its base | the first hero found, or else the strongest unit | 47 |
| a building of its own to guard | the one with the least of the clan's own units within 250 m | 37 |

### An example: *Outflanking Maneuver*

On this mission (Campaign 1, Mission 03) the enemy's script asks each turn for its least
guarded building, and wants a guard on it if the figure is under 25, about three tiny
warbots.

1. On the first turn that is the Generator, with no unit within 250 m. The four
   nearest free warbots are sent.
2. The two warbots left are sent to a second place the script wants held.
3. With the Generator guarded, the least guarded building is the bunker, in spite of its
   guns. The two are called back to patrol round it, out to 150 m.

A recording agrees: 1:52 into play, one of the two is 90 m from the bunker.

## What a clan builds, and where

### How far the base reaches

A clan's base has a centre and a radius. The radius is the distance to its farthest
building, plus 100 m. Buildings beyond a set range, 700 m unless the script changes it,
are not counted, and the radius never exceeds that range. **It only grows**: losing the
outer buildings does not shrink it.

The radius decides which enemy buildings count as inside the base, which of the clan's
buildings may be upgraded, and when it defends itself. A script adds from 0 to 80 m to
it for the last. So an enemy defends the ground its buildings stand on and a little
beyond.

### How many of each

A script can ask whether the clan has enough of a type (11). There are two limits. The
first is a number the script may set. The second is built in and counts **every one the
clan has ever had**, not those still standing:

| type | enough once the clan has had |
|---|---:|
| mine, storage, factory, Outpost, research centre, large tower | 1 |
| medium tower | 3 |

So a clan that loses its mine or its factory does not ask for another. Of the shipped
scripts only two ask this about buildings: one enemy's in Campaign 4, Mission 02, and the
one that runs the enemies of the two single missions. No script sets the first limit for
a building.

Warbots have no limit here. What bounds them is the clan's *minds*: every robot takes one
([23-economy](../23-economy/)).

### Where a building goes

The game searches outward from the middle of the base (18), in rings 150 m apart, the
last at 1,350 m. It is not told what is to be built, so the place is the same for
anything. The first point that passes every test is taken:

- it is on the map;
- the four corners of a square round it, 75 m off each way, are on ground that can be
  walked;
- the ground is fairly level: the corners' average height is within 20 m of the first
  corner's;
- it is at least 250 m from every building, from every [lode](../glossary.md#the-land-and-the-sky)
  without a mine, and from every place given out to any clan in the last minute.

### Where the next mine goes

The nearest lode to the base that no mine has claimed (40). If every lode is claimed, the
script is given **the least defended enemy mine instead, and sets out to capture it**. Only
the script of the two single missions asks.

A mine claims a lode when both are on the same patch of ground and no more than 150 m apart.
The game measures that along one axis of the map only, and never looks at the other.

### What gets upgraded

The game goes through the clan's buildings (58) and offers those that:

- stand inside the base;
- are not a generator, an Outpost, a main teleport, a bridge, a ruin or a bunker;
- are not destroyed or under construction;
- are not at their highest level;
- have every part of the next level researched.

Here too, only the script of the two single missions asks. On the first of them the enemy has
none of the next levels researched when it starts, so it upgrades nothing then.

## After a load

Loading a saved game makes every clan's AI anew. These come back with the save:

- the script's variables and the clan's clock;
- which units were set aside;
- the wish to take back a building the clan has lost.

These are worked out again from what is standing:

- the list of the clan's units and buildings;
- the count of buildings it has ever had;
- how far its base reaches.

Every other problem is forgotten, and every group. The clan's first turn comes at once,
and it raises its problems again.

**This can change what an enemy does.** Take one whose script asks whether it has
[enough buildings](#how-many-of-each). If it has lost its mine or its factory, it does not ask
for a new one as long as you play on. After a load it does, because the count starts again at
what it holds.

Units take orders after a load exactly when they would have without it.

## The debug console

The game has a debug console with ten commands: `truth`, `kill`, `bkill`, `cls`, `summon`,
`?`, `create`, `delete`, `bcreate` and `death`. A mission can list console commands
in its `mission.cfg`, and its script runs them by number (57). This is how some missions
bring in robots after the start. The shipped missions use three:

| command | what it does |
|---|---|
| `create(x, y, heading, clan, file, 0)` | makes a robot, 2 m above the highest surface there |
| `bcreate(x, y, z, clan, file, 0)` | makes a building, already finished |
| `death(x, y, radius, 0)` | kills the trees and stones that reach within the radius of that point, and nothing else |

- **Numbers are whole numbers.** If a field is missing, nothing happens. The last one must
  be there too, though nothing reads it. The game calls it a delay in `death`, and there is
  no delay.
- **The third number of `create` is a heading, in radians.** The game's own help text calls
  it a height. Every shipped line says 10, so all these robots face the same way, 213°.
- **The robot needs a free mind of its clan**, or it is not made. It is counted
  among the clan's units before the script's next line.
- **`bcreate` ignores the height it is given.** The building is set down on the ground.
- The files are looked for in `UNITS\AUTO`.

### Where the missions use it

| mission | what the script makes |
|---|---|
| Campaign 2, Mission 02 | two warriors and a headquarters robot (HQ) for the second enemy, which starts with no robots |
| Campaign 2, Mission 03 | one robot for the second enemy, except on easy, and two for the first |
| Campaign 4, Mission 02 | clears the trees and stones round a site and puts the player's Teleport there; three HQs for the first enemy |
| Campaign 5, Mission 01 | three transformers for the player, made by the enemy's script |

Campaign 3, Mission 02 and one multiplayer map list such lines too, but no script asks for
them.

## The difficulty level

Scripts see the difficulty as one number, `fDifficulty`: **0 on easy, 0.5 on medium, 1 on
hard**. Every clan gets the same one. Whatever a script does differently on another level,
it does by this number.

On Campaign 2, Mission 03 it changes three things for the enemy:

| | easy | medium | hard |
|---|---:|---:|---:|
| how far down its ranking the AI may go when it [picks a design](designs.md#the-draw) | 6 | 4 | 2 |
| defends its base | no | yes | yes |
| strength it wants at a place it guards | 100 | 80 | 60 |

On *The Convoy* (Campaign 3, Mission 02) it moves the times of the two raids, by 300 and
400 seconds.
