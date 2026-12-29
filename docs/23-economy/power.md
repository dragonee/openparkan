# Power: buildings, batteries and what machines spend

Generators make power for a whole clan, but nothing runs on it directly. Buildings and machines run
on **batteries** of their own. A building's are small and are filled up again several times a
second. A robot's are large, and only a dock refills them. When a clan makes too little power, its
factories, research centres and mines do not stop. They slow down.

How the clan's power is shared among its buildings is in
[ore.md](ore.md#sharing-when-there-is-too-little), and what each building uses in [the table
there](ore.md#the-buildings-and-their-figures). The proof behind this page is in
[evidence/power.md](evidence/power.md), under the same headings.

## Efficiency is a building's size

A bigger building does the same work faster. The game has one number for it, the building's
**efficiency**:

| | small | medium | large | enhanced |
|---|---:|---:|---:|---:|
| research centre | 1 | 3 | 5 | 7 |
| factory | 1 | 3 | 5 | – |
| mine | 1 | 3 | 5 | – |

Every other building has 1. This is what the number does:

- **A mine** digs 50 ore a second times its efficiency: 50, 150 or 250. It also gives its ore out
  that many times faster.
- **A factory and a research centre** collect ore and power that many times faster.
- **A factory** also pays less. The ore price of a bot is divided by the efficiency, so a Large
  Factory pays a fifth of what a Small one does. Research is not made cheaper in this way.

**Damage lowers it.** The efficiency belongs to one piece of the building, and falls with that
piece's [hit points](../26-damage/life.md): at half of them, the building works at half speed. In
some buildings that piece cannot be destroyed.

**So does a lack of power**, as the next section tells.

## A power shortage lowers efficiency, once the batteries run down

A building at work empties its batteries, and the clan's generators fill them again. When the clan
is short, every building gets only part of what it lacks, so its batteries sink a little further
each time.

**At first nothing happens.** The building works at full speed for as long as its batteries hold
enough for the next quarter of a second. Only when they are nearly empty does its efficiency drop.
Then all its work slows down: collecting ore and power, digging, building and research.

Generators and bunkers are outside all this. They have [batteries that never run
out](#batteries-that-never-run-out).

## What is served first

About four times a second a building or a machine adds up what its batteries can give, and hands it
out in a fixed order:

1. engines, or a building's efficiency;
2. doors, elevators, computers and the repair unit;
3. radar, camera, shields of both kinds, deflectors and armour;
4. turrets and guns.

Each group takes what it needs before the next is served. If there is not enough for a group,
everything in it gets the same share of what it asked for, and the groups after it get nothing.

**In a building, efficiency comes first and has its group to itself.** It keeps its full power until
the batteries hold less than this:

| | charge at which it slows down |
|---|---:|
| Small Factory | 6.3% |
| Large Factory | 3.1% |
| small research centre | 4.7% |
| Small Mine | 1.6% |

Below that the efficiency falls in step with the charge.

## A building's batteries

Most buildings have two, three or four batteries. Each one holds 8 and can give 500 a second, so a
building holds 16, 24 or 32 in all. The Large Factory has 32. The Small Mine and the Small Warehouse
have 16.

That is very little. A Small Factory at work uses 4 a second, so its 16 would last it four seconds.
It is only because they are topped up all the time that the work goes on.

A building the player has built gets the same batteries as one that was on the map from the start.

## How often power is shared out

Two clocks run side by side, and neither waits for the other:

- the clan shares out its power every 0.19 to 0.26 s;
- each building spends from its batteries every 0.22 to 0.28 s.

Both intervals vary a little at random, and no two runs of the game go through quite the same ones.

**A full building asks for nothing.** Only the buildings that are using power share a shortage. If
the clan makes less than they use, their batteries sink until the efficiency drops, and it settles
at

> what the clan makes ÷ what its working buildings use

For example, one generator makes 10 a second. Three Small Factories building at once use 12. They
settle at 83% speed, with about 5% left in their batteries. This is worked out from the rules and
was not seen in a recording.

## The first share covers the whole briefing

The clan's clock for sharing power starts while the mission is still loading. The next share comes
only when the briefing is over, and it counts the time since the clock started. So a clan with a
generator is credited with the power of the **whole briefing at once**.

An AI clan makes its first decisions at that same moment. If it has a generator, it finds that it
has power to spare, however little the generator makes.

*The Dead City* shows what this does. One of the enemy clans there checks for a shortage of power.
It sees none, and starts straight away on warbots of its best designs. In a recording two of them
are out by about 120 s, the third by about 140 and the seventh by about 312.

## What a machine spends power on

A robot runs on the battery fitted to it:

| battery | holds | gives at most, a second |
|---|---:|---:|
| small | 3,000–4,080 | 5–6.8 |
| medium | 9,600–12,000 | 12–15 |
| large | 22,000–31,000 | 25.5–34.5 |

**The clan's generators never refill it.** Only a [dock](../27-ownership/) does, by a tenth of the
full charge every second.

Five chassis have a second store of 1,000,000 besides: the Transformer, the L-7f, the L-8f, the S-6f
and the S-7f.

This is where the power goes:

| | what it uses |
|---|---|
| engine | 0.75 to 11.2 a second at full speed, less when slower, nothing at rest; the hero walks for free ([24-motion](../24-motion/speed.md#what-a-full-speed-minute-costs)) |
| shield generator | a little all the time, and more for each point it restores: 0.06 for a large one |
| repair unit | a little all the time, and more for each hit point it mends: 0.06 for a large one ([26-damage](../26-damage/life.md#repair)) |
| guns | nothing at rest; each shot takes a set amount, which is then made up ([29-weapons](../29-weapons/)) |
| detection shield | the same all the time, and more while its camouflage is on ([25-sensors](../25-sensors/)) |
| doors, computers, radar, deflector | the same all the time |

**Guns are served last, so they feel a shortage first.** What a battery can give in a second matters
more here than what it holds. A small one cannot keep up with a small red laser at its full rate of
fire, which takes 7.1 a second.

**The fuller and the less damaged a battery is, the more it gives.** A damaged one is also wasteful.
With every piece at half its hit points, the hero's battery drains twice as fast while he stands
still: 4.8 a second instead of 2.4.

**Buildings pay almost nothing** for the same things. Restoring a point of shield costs a building
0.00015, and mending a hit point 0.0002.

## Batteries that never run out

A few batteries have no limit to what they hold. They give the same amount every second for ever,
and on the target panel they always read full.

| who has one | it gives, a second |
|---|---:|
| the *Tiny Towers*, robots on the Small Tower chassis | 1,000 |
| the animals | 250 |
| small bunkers | 15 |
| medium bunkers | 20 |
| large bunkers | 25 |
| the generator | 55 |

A Tiny Tower uses about 11 a second at most, so it is never short. A bunker has enough for its
shield, its repair and its guns. What these batteries give does fall as the piece they sit on is
damaged.

**A tower's guns run on ordinary batteries**, which the clan has to refill, and they come after
everything else in the tower. But a shot takes so little that only a tower whose batteries are all
but empty fires more slowly.
