# A machine's animation states

Every unit in the game is always playing a **state**: standing, walking,
running, turning on the spot. A state is a short piece of movement with
rules for when it fits, and a machine plays them one after another. The hero has
105 of them; a wheeled chassis has one. Trees, buildings and rounds in flight
have states too.

The proof behind this page is in [evidence/states.md](evidence/states.md), under
the same headings.

## What a state is

A unit's controller file lists its states, and what it costs to go from each one
to each other. A state says:

- **which speeds it is for.** The Small Walking Chs stands at up to 0.6 m/s,
  walks from 0.6 to 12 and runs from 12 to 25, and has the same again for going
  backward. Turning on the spot has a range of turning speeds;
- **which frames of the animation it plays.** Some states blend two sets of
  frames by how fast the machine is going;
- **how long a step of it lasts**, or that its speed should decide;
- **how it leans and rights itself** ([speed.md](speed.md#the-hull-leans-and-rights-itself));
- **what it costs the engine** ([below](#what-a-state-costs-the-engine));
- **which feet, wheels or legs it needs whole, or destroyed.** This is how a
  damaged walker comes to limp.

About a third of the states are **anchors**. An anchor is a state the machine can
choose to go to. The ones in between only lead from one anchor to another.

## Playing a state

Each machine keeps a clock of its own, which moves on by one **step** at a time.
For each step:

1. a machine the AI drives is told what speed and turn it should have now;
2. at an anchor, the way to the next state is planned;
3. the next state is taken, and any actions that go with it are run;
4. the machine moves by one step, and the clock moves on by the step's length.

| the state | how long its step lasts |
|---|---|
| gives a length and has no motion, as a building's do | that length |
| gives a length | that length, cut short where the machine would go more than 5 m |
| gives none | as long as it takes to cover the animation's stride at the present speed |

Unless it has no motion, a step lasts at least 0.01 s and at most 5 s. Thirty
states also vary theirs at random, by up to an eighth either way.

**Feet do not slide**, because of the last row. A walk plays one stride of
animation for one stride of ground, however fast the machine goes.

**Speed and turning are worked out once a step**, not once a frame. Between
steps the machine is drawn part of the way along the current one, and a blend of
two sets of frames eases over in the first quarter of a step.

Rounds, trees and stones play states that lift the usual limits on speed and
turning. No chassis or animal has one.

## Which state comes next

Only an anchor plans. The states between anchors are played out first, so a
machine changes its gait only when it reaches one.

1. **If the anchor still fits**, the machine plays the way back to it: one whole
   cycle of the walk or run. It fits while the speed and the turning are in its
   range and its parts are as it needs them.
2. **If it does not**, the machine takes the cheapest way to another anchor that
   does.
3. **If none fits**, it plays a whole cycle back to where it is.

The cost of each move is in the file, and the game raises it the further the next
state's speed and turning are from this one's. That keeps a gait going. At the
end of the hero's forward run, running on costs 5 and changing to the backward
run costs 17.

**A new machine** begins in the first state in its file. On every robot that state is
an anchor that fits a machine at rest, so it is also the first one played. A building's
waits to be asked for, so a building starts by going to the one that fits.

**Some states can be used only so often.** Every tree and stone that has a state
has just one, half a second long, which can be played 30 times. After 15 seconds
it no longer fits, and the object stops planning.

**Some wait to be asked for.** Six of each building's states answer to a code. A
finished building applies one of them from the start, the one that stops the
construction ray. The other five wait for the task that constructs it to send
their codes ([32-builder](../32-builder/)).

## The hero's walk and run

| | speed | one cycle covers | and takes |
|---|---|---:|---|
| standing | up to 2 m/s | | |
| walking | 2 to 10 m/s | 2.45 m | 0.49 s at 5 m/s |
| running | 6 to 14 m/s | 5.67 m | 0.41 s at 14 m/s, his top speed |

Between 6 and 10 m/s either gait fits. Walking backward plays the same frames in
reverse. There are two ways from standing into the walk, each two steps of an
eighth of a second, and the run is entered through half-frames blended toward the
standing pose.

## What a state costs the engine

An engine's draw goes by three things: its power, how close the machine is to its
top speed, and a factor the state gives.

| factor | states that have it |
|---:|---|
| 0 | standing still; **every** state of the hero, and of four of the five animals |
| 1 | walking and turning; the one state of every wheeled and tracked chassis and most flyers |
| 1.5 | some of the Small Walking Chs's and one animal's |
| 2 | some of the Small and Medium Walking Chs's, and one state of that animal's |

So the hero walks for nothing, and a machine standing in a state of factor 0 uses
nothing whatever engine it has. What a minute at full speed costs the others is in
[speed.md](speed.md#what-a-full-speed-minute-costs).

## Speed and the computer's uptime

A machine's clock is the number of milliseconds since the computer was switched
on, less any pauses. The game keeps it in a short form of number that has room
for only so many digits, so the longer the computer has been on, the coarser the
clock.

| computer on for | the clock counts in steps of |
|---|---:|
| under 4.7 hours | 1 ms |
| up to 9.3 hours | 2 ms |
| up to 18.6 hours | 4 ms |
| up to 37.3 hours | 8 ms |
| up to 3.1 days | 16 ms |
| up to 6.2 days | 32 ms |

The end of every step is rounded to that clock, but the movement in it is not. On
an 8 ms clock a step of 10 ms is over in 8, so the machine makes five steps in the
time of four and goes a quarter faster than it should. It is rounded the same way
every time, so the error never evens out.

How fast things go, as a multiple of their proper speed:

| what | its step | 1 ms clock | 2 ms | 4 ms | 8 ms | 16 ms |
|---|---:|---:|---:|---:|---:|---:|
| lasers; the L-7f flying fast | 10 ms | 1.00 | 1.00 | 1.25 | 1.25 | 0.63 |
| most missiles | 25 ms | 1.00 | 1.04 | 1.04 | 1.04 | 0.78 |
| the hero running | 33–35 ms | 1.00 | 1.01 | 0.99 | 1.06 | 1.06 |
| wheeled and tracked chassis; every flyer but the L-7f | 250 ms | 1.00 | 1.00 | 1.01 | 1.01 | 0.98 |

- **After 3.1 days the game should hang at the first laser shot.** The clock is
  then too coarse for a 10 ms step to move it, so the shot's first step never
  ends. This is worked out, and not seen in a recording.
- **A guided missile can be asked for a turn that is not a number**, when a frame
  is shorter than the clock's step. What that looks like is not known.
- **Many things are not touched**, because they take the difference of two times
  before rounding anything: the AI's decisions and timers, mining, the sky, the
  water, the snow, the sounds and the briefing's camera.

openparkan plays as on a computer just switched on. Started with
`--uptime HOURS`, it adds up its steps as the game would after that long.

## Which clock each recording ran on

A speed read off a recording carries the clock of the computer it was made on. The
hero gives that clock away: twelve steps make his run cycle, which should last
405.4 ms and comes out at 406 on a 1 ms clock, 400 on 2, 408 on 4, and 384 on 8 or
more. It was measured from his legs on his own panel, from the sound of his
footsteps, and from the time between shots of a gun held down.

| recording | the clock's step | computer on for |
|---|---|---|
| Parts 9 and 10 | 1 ms or less | under 4.7 hours |
| Parts 5 and 6; training missions 1 to 4; *The Arrival* | 2 ms | 4.7 to 9.3 hours |
| Parts 1 to 4, and 4.5 | 4 ms | 9.3 to 18.6 hours |
| Parts 7 and 8; *Outflanking Maneuver* | 8 ms | 18.6 to 37.3 hours |
| Part 6.5 | 8 or 16 ms | 18.6 hours to 3.1 days |
| *Unstable Equilibrium* | 8 ms or more | over 18.6 hours |

In these docs 49 figures taken from recordings depend on this clock. Of those, 31
are within 1% of what they should be, or perhaps 2.3% for two of them. Two are
5.6% too fast, both of them the hero's running speed in Parts 7 and 8, and no
conclusion rests on the difference. None of openparkan's constants was fitted to a
recording that is out.

## A held gun loses what its frames leave over

A gun held down fires a little slower than its figures say. After a shot, one part
of its wait can only begin when a frame does, so the time until the next frame is
lost.

| gun | by its figures | at 60 frames a second | on an 8 ms clock |
|---|---:|---:|---:|
| the hero's cannon | 250 ms | 267 ms | 280 ms |
| the hero's laser | 450 ms | 456 to 464 ms | 467 ms |

The cannon should fire four shots a second. It fires 3.75, or 3.57 on a computer
that has been on for a day. The recordings agree to about a millisecond, and
two animals whose shots were timed off the picture show the same small delay.
