# How a clan plans

A clan with a mission script keeps a list of what it wants: a robot to build, a
building to take back, a place to guard. Every 7 to 8 seconds it goes over the
list, drops what is finished and starts on the most pressing thing it can. The
game calls each want a **problem**. This is what sends a robot to take back the
building you have just captured, and what keeps a factory turning out warbots.

The proof behind this page is in [evidence/planner.md](evidence/planner.md),
under the same headings. What a script looks like is in [scripts.md](scripts.md),
what its functions do in [functions.md](functions.md), and how a design is picked
for the factory in [designs.md](designs.md).

## What a problem is

A problem on the list has:

- **a kind**: a robot or a building is needed; capture a building, or take back
  a lost one; protect a building or a place; defend the base; attack a unit or a
  building; do research;
- **a weight**, which says how pressing it is;
- **three details**, such as which building it is about, what sort of robot to
  build, or how strong a force to send;
- **a life and a drain**: how long it stands before it runs out;
- **the units working on it**, any of which can be marked *critical*;
- **its goals**, which end it when they come true;
- **a state**: not started, being worked on, or solved.

For each kind it deals with, the script has two pieces of its own: one that
starts such a problem, and one that carries it on.

## A clan's turn

Every 7 to 8 seconds (a clan's [takt](../glossary.md#the-program)), in this
order:

1. **Take stock.** Units that were destroyed or captured are struck off. Every
   problem has its drain taken off its life, and those that are over are dropped
   ([below](#what-ends-a-problem)).
2. **Carry on.** For every problem being worked on, the script's piece for
   carrying it on runs.
3. **Look around.** The script's general piece runs. This is where scripts raise
   their standing wants again.
4. **Start something new.** The heaviest problems not yet started are tried
   first, all those of the same weight together. If every one of them could be
   started, the next weight is tried, and so on down.

The last step stops at the first weight where something could not be started. So
**a want the clan cannot start holds back every lighter one.** A clan that wants
a robot and has no factory is the usual case. Its script asks for a factory
instead, a hair more pressingly, and leaves the robot unstarted, and nothing
lighter is tried that turn. This lasts until the robot is started or solved,
or until its problem runs out, two turns after the script last asked for it.

## Raising a problem

A script raises a problem by giving its kind, weight, details, life and drain.
**The same want is never listed twice.** If a problem of the same kind, with the
same first two details, is already on the list, the weights decide:

| the new one is | what happens |
|---|---|
| lighter | nothing |
| as heavy, or heavier | the standing problem takes the new weight and the new third detail, and its life is topped up |

So a more pressing want takes the standing one over, and from then on the lighter
one no longer keeps it alive. On C03 M02 Enemy 1 asks every turn, at weight 0.52,
for the robot that is best in combat. When it has lost a building it also asks for
its *fastest* robot, at 0.801. That takes over, and the first request does nothing
while it stands.

### How long a problem stands

Each turn takes the drain off the life. The shipped scripts raise problems in 176
places:

| life / drain | places | stands, if not raised again |
|---|---:|---|
| 25 / 24, and others one apart | 85 | two turns, about 15 s |
| 5 / 2 | 37 | three turns |
| 3 to 30 / 1 | 26 | 21 s to 4 min |
| 1 / 0 | 28 | for ever |

A problem of two turns is a request the script has to keep repeating. In 70 of
these places it is for a robot. The ones that never run out are to guard a
building or a place, and to take back a lost building. They end in one of the
other ways [below](#what-ends-a-problem).

### Wants that come to nothing

A problem is made only if the script has both pieces for its kind. Of the 176
places, 21 ask for a kind the script has no pieces for, and the game drops the
request. So **four of the campaign's enemy clans ask for warbots they will never
plan for** (the scripts `c1m2e`, `c2m4e`, `c3m4e` and `c4m2e1`).

## What ends a problem

A problem is over when:

- its life has run out;
- one of its goals has come true;
- every unit it had is gone;
- it is being worked on and has no unit at all, or it has a unit and was never
  started (neither is asked of a problem with no drain);
- a critical unit is lost, and no other unit of it is critical;
- the script itself says it is solved.

All but the last are looked at once a turn, before anything else happens. The
goals a script can set are these:

| goal | comes true when |
|---|---|
| destroy it | the object no longer exists |
| wait until it has nothing to do | it is there, and has no orders, or the order it is on is to stop, to show its construction sphere or to shut down |
| capture the building | the building belongs to the clan |
| destroy the group | none of the group is left |
| wait until the group has nothing to do | every unit of the group that is left has no orders |

**A destroyed building never counts as gone**, because its shell stays. So a
problem that guards a building and waits for its destruction stands as long as
the mission does. This is inferred from the rules above, and was not seen.

### What becomes of the units

When a problem of a computer-run clan ends, **each of its units is sent to
refit**, whatever it was doing. Units of the player's own clan are given nothing,
and neither is a building.

### A robot, from the request to the factory door

1. The script orders the factory to build. It makes the factory the problem's
   critical unit, and waits for it to have nothing to do.
2. While the factory works, the problem stands, and the script asks again every
   turn.
3. On the turn after the robot is done, the goal is true. The problem ends and the
   factory is let go. In the same turn the script asks again, and the next design is
   drawn.
4. If the factory is captured or destroyed, the problem ends on the next turn.

A problem can also run out while its robot is being built, when a more pressing
want has taken it over and then stopped asking. The factory is not disturbed: it
finishes the robot, and a new order waits its turn behind it.

## When a clan loses a building

The clan that has just lost a building is told, and its script raises a problem to
take it back. If the clan has a robot that can capture, it is sent. If it has
none, the script asks for the clan's fastest design.

**In 12 of the 14 scripts with a piece for this, the second case leaves a problem
that nothing ends.** It has no goal, no critical unit and a life that never runs
out. It stands for the rest of the mission. Each time the last robot's order is done
it sends another at the building, and every turn there is none to send it asks for
the fastest design.

On C03 M02 this should have Enemy 1 building small flyers once you take its
generator. Neither of the two recordings we have shows a small flying warbot, and
the reason is what the clan has lost. It holds one generator, one mine and one
factory, and no warehouse. Whichever you take, the build cannot be finished:

| you take | so |
|---|---|
| the factory | there is nothing to build in |
| the mine | there is no ore to draw |
| the generator | the mine's batteries are flat within half a minute, and it loses the ore it holds |

In our engine the same clan, left alone, goes from two warbots to six in four
minutes.

## What a strength is

Scripts compare forces by one number, a unit's **strength**:

```
strength = (gun damage + 0.8) × hit points ÷ 100,000
```

- **Hit points** are the life of all the unit's pieces, made larger by its armour,
  plus its shield. An armour that lets 62% of a small hit through makes the life
  count 1.6 times over.
- **Gun damage** is the damage of one round from each gun, less as its magazine is
  shot off, and nothing once it is empty. A gun with unlimited rounds always counts
  one whole round. How *fast* a gun fires plays no part.
- **The 0.8** is what a unit is worth with no gun at all.

One of the computer's own designs has 5,414 points of life. Its armour makes them
8,682 and its shield adds 8,160, so it counts as 16,842.

**Which hit points are used depends on whose strength it is:**

| asked | counted with |
|---|---|
| how strongly a place is held against the clan | the life and shield its defenders have left |
| what the clan's own group is worth | what they would have undamaged |

The difficulty level does not change the strengths a clan ranks its designs by.

## What strengths come to

| unit | strength |
|---|---:|
| an unarmed small flyer | 0.065 |
| the tiny warbots | 7.6–11.3 |
| an armed small one | 13–147 |
| the hero, over his 19 assemblies | 183–229 |
| a medium one | 250–459 |
| a large one | 2,573–14,878 |

The warbots here are the computer's stored designs. Those that carry winged missiles
are far above all of these.

When a script gathers a group, it names the strength it wants. So **25 is one armed
small warbot, 150 is the strongest small one, and 500 is two mediums.** The hero,
undamaged and alone, is worth about 190.

The shipped scripts gather a group by strength in 74 places. The amount comes from:

- the problem's third detail, in 30;
- a figure the author chose for guarding a building or a place, less one the script
  has just worked out, in 27;
- a strength the game has just measured, in 17: what stands about a place, or what
  all the clan's fighting units come to.

The authors' figures are mostly small, from 10 to 500, and three of them change with
the difficulty.
