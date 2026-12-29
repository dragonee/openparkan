# How a base runs: Mission 03 from start to end

*The Field Base* is the mission that teaches the economy. The hero captures a Small
Generator and a Small Bunker. A builder puts a Small Mine on a lode, a transport
carries the ore to the Small Warehouse, and the Large Factory builds warbots from it.

This page follows that base step by step, with the times. They were checked against
a recording of the mission: the rules below give the end of each warbot's build to
within a second.

The proof behind this page is in [evidence/mission-03.md](evidence/mission-03.md),
under the same headings. The general rules are in [ore.md](ore.md) and
[power.md](power.md).

## What the mission starts with

| what | whose | |
|---|---|---|
| Large Factory | yours | efficiency 5; no free bots |
| Small Warehouse | yours | empty, room for 4,000 ore |
| transport | yours | empty, room for 2,000 |
| builder | yours | 200 ore aboard |
| Small Generator | nobody's | 10 power a second, once captured |
| Small Bunker | nobody's | 0.07 power a second, once captured |
| one lode | – | on the map from the start, and never used up |

You also have 7 CPUs, the number of robots you may have
([ore.md](ore.md#how-many-bots-a-clan-can-have)).

**Two designs wait in the factory.** The mission puts them in the designer's list of
recent projects, and every part of both is already researched.

| design | speed | ore | power |
|---|---:|---:|---:|
| SSW-X Warrior | 43 km/h | 125.6 | 72.7 |
| SWW-X Warrior | 64 km/h | 118.6 | 63.7 |

## Power

After both captures the clan makes 10.07 power a second. A building that is doing
nothing draws almost none, 0.01 a second. A mine at work draws 1 more, and a factory
draws 4 more while it collects the power for a bot.

The Energy bar shows what is left over, as a part of what is made. Nobody else on
this map has power, so it is easy to follow:

| at work | Energy |
|---|---:|
| nothing | over 99% |
| the mine | 90% |
| the mine and the factory | 50% |

The recording shows just that: 100%, then 88 to 89% once there is a mine, and a dip to
about 50% for 3 to 4 seconds as each build starts.

## The mine

**It is told to dig the moment it is made.** But for its first 41 seconds it stands in
its construction sphere, and that comes first. All that time it draws its power and
digs nothing.

**Then it digs 50 ore a second**, times its efficiency. After about ten seconds it holds
500, which is the most a mine can.

**From then on it stays full.** A mine keeps a count of what it has dug, and about ten
times a second it sets its store to that count. Ore that is taken away is simply back
at the next count. That is how a transport can load 2,000 from a mine that holds 500,
while the Ore bar does not move from 11%.

**It digs from every lode within 250 m.** If there is none, it does not work. Each
mine the missions place has exactly one.

**No lode in the game runs out.** A mine takes only those first 500 from it, and even
the poorest lode that a placed mine stands by has about a million. On a lode of under
1,000 a mine would stop early, having dug about half of it.

**A mine can lose its ore.** If its efficiency falls below a tenth, its count and its
store both go to 0. What lowers efficiency is told in [power.md](power.md).

## Ore on its way to the factory

The mine gives the factory 1 ore a second. The warehouse gives another 1 a second, but
only once it has some. So in this mission a build gets:

- **1 ore a second** until the transport's first load arrives;
- **2 ore a second** after that.

The factory asks for more than this nearly all the way, so the supply sets the pace.
This is what the mission's message means when it says that without a warehouse the
factory is limited by the mine.

## A transport's round

| step | time |
|---|---:|
| loading 2,000 at the mine | 20 s |
| the way to the warehouse | 22 to 25 s |
| unloading | 20 s |
| the way back | 22 to 25 s |

In the recording a round takes 90.7 seconds, and two loads fill the warehouse. In
openparkan it takes 90.9.

**The way is longer than it looks.** The two places are 380 m apart, but the transport
leaves each building by its exit and enters the other by its exit, which makes 411 to
438 m. It starts and ends at rest, and slows down for the exits. It is over 20 m/s for
only 12 to 16 seconds of each trip. In a straight line at its top speed, 24 m/s, the
round would take 71.5 seconds.

**Standing in the right place moves ore too.** Apart from the loading, a mine gives a
transport or a builder in its loading place 1 ore a second, times its efficiency. A
warehouse gives 1 a second to a builder in its unloading place, but nothing to a
transport. If several units stand there, they share it. Beside the transport's own 100
a second it hardly counts.

## Where a transport stops

**At each building's exit.** On its way in it stops there for one to three seconds and
turns on the spot. It reaches its place 4 to 5.5 seconds after it reached the exit.

**At its place, before anything happens.** A unit looks at its task only every 0.45 to
0.9 seconds. At one look it sees that it has arrived, and not until the next does it
move any ore. So 1 to 2.5 seconds pass between its stopping and the first ore.

**Once, for no reason one can see.** On one of its two trips to the warehouse, the
recording's transport stands still for about 1.5 seconds in the open, some 20 m short of
the building's exit. No other unit is in its way. Its route there cuts across a narrow
corner where three patches of ground meet, and it has four points close together round
that corner. The machine passes them sooner than it was meant to, runs out of points, and
waits until its next look gives it more.

About 13% of routes to the warehouse go through that corner. In openparkan a transport
stops on 9% of those, for 0.75 seconds. Why the recorded stop is twice as long is not
known.

## Building the warbots

The player in the recording orders the *SSW-X Warrior* in a batch, so each build starts
as the last one ends. In the Large Factory one bot needs:

- **25.1 ore**, a fifth of its price: 25 seconds with the mine alone, 12.6 with the
  warehouse as well;
- **72.7 power**, collected at 20 a second: 3.6 seconds;
- **5 seconds** at the least.

This is how it went, in seconds from the start of the recording:

| at | what happens | the rules say |
|---:|---|---:|
| about 194 | the mine is made; Energy drops to 89% | |
| 217.8 | the first build starts; its power is in by 221.4, and then it waits for ore | |
| 235.3 | the mine starts to dig, and is full by 246 | |
| 237.1 | the builder is gone, it seems by its *Explode!* button | |
| 260.7 | the first warbot is done | 260.4 |
| 286.6 | the second | 285.8 |
| 304.9 | the transport starts to unload: 2 ore a second from here | |
| 308.3 | the third | 308.3 |
| 320.7 | the fourth | 320.9 |
| 341 | the fifth is seen; when it was done does not show | 333.3 |

**Then it stops, for want of CPUs.** The hero, the builder and the transport hold three
of the seven. That leaves four, and the lost builder's makes five: one for each warbot,
and none for a sixth.

## The whole base in one list

1. **A mine** draws 1 power a second from the moment it is made. After its construction
   sphere it digs 50 ore a second, times its efficiency, up to 500, and stays full.
2. **Four to five times a second** each mine and warehouse offers 1 ore a second, times
   its efficiency, and the buildings that need ore share it alike.
3. **A build** costs its ore price divided by the factory's efficiency. Its power comes
   in at 4 a second times the efficiency. It is done when ore, power and 5 seconds are
   all in.
4. **A transport** loads and unloads at 100 ore a second, up to 2,000 at a time, and
   walks from rest to rest by the buildings' exits.
5. **The Ore bar** is what the mines and warehouses hold, out of 4,500.
6. **The Energy bar** is what the clan makes less what its buildings have used since the
   last count, out of all the power made on the map.
7. **CPUs**: each robot holds one. A build holds one only until the clan's next count,
   which comes every 7 to 8 seconds. A finished bot with no CPU left for it is not made.
