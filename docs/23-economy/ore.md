# Ore: digging, sharing and spending it

A clan digs its ore in mines, and spends it on warbots, research and new
buildings. A mine can feed a factory by itself, but slowly, and a warehouse adds
a second flow. When there is too little, nobody is served first: every building
gets the same part of what it asked for. Ore is not the only limit on an army.
Each robot also takes one of the clan's **CPUs**, and there are never more of
those than the mission gives.

The proof behind this page is in [evidence/ore.md](evidence/ore.md), under the
same headings. For the whole of it at work, see
[Mission 03, from start to end](mission-03.md).

## The buildings and their figures

| building | holds | gives | draws while it works |
|---|---:|---:|---:|
| Mine | 500 ore | 1 ore a second | 1 power a second |
| Warehouse | 4,000 ore | 1 ore a second | – |
| Factory | – | – | 4 power a second |
| Research centre | – | – | 3 power a second |
| Generator | – | 10 power a second | – |
| Bunker | – | 0.07 power a second | – |

The figures are a Small building's. A larger mine, factory or research centre holds
and draws the same, but it has a higher **efficiency** ([power.md](power.md)): it
digs, gives, builds or researches that many times faster.

- **A mine digs 50 ore a second**, times its efficiency, until it holds 500.
- **Only generators make power in earnest.** The bunker's little is the only other
  source.
- **A transport and a builder each carry up to 2,000 ore.** A transport loads and
  unloads at 100 a second.

A builder pays for a building out of the ore it carries. It sets off for the site
once it has 100 aboard, whatever the building costs, and for a mine with less
([32-builder](../32-builder/)).

## How ore reaches the buildings that use it

**Every mine and every warehouse feeds the clan's factories and research centres
directly.** Each gives 1 ore a second, times its efficiency, for as long as it
holds any.

So a base with a mine and no warehouse does work, but slowly. The tutorial says the
same: without a warehouse, "your Factory's production … will be limited by the
Mine's parameters". A warehouse adds two things: a second flow of ore, and a store
of 4,000 that a transport can fill from the mine a hundred times faster than the
mine feeds the factory.

A transport picks the nearest mine that has its loading place free, and the
nearest warehouse. It leaves a mine only part loaded if that mine has not dug its
500 yet. If the warehouse is full, it waits by its mine.

A mine that has dug its 500 stays full, whatever is taken from it. Why is told in
[Mission 03](mission-03.md#the-mine).

## Sharing when there is too little

Several times a second the game adds up what the clan can give and what its
buildings ask for. Then it shares:

- **If there is enough**, each building gets all it asked for. What is left over is
  not drawn.
- **If there is not**, each building gets the same fraction of what it asked for.
  When the clan can give half of the total, everyone gets half.

Power is shared by the same rule, but separately. A building asks for power to top
up its batteries, and for ore to go on with its work.

The game does have a priority for each building, and a way to lock it. They could
serve one building before the others. But nothing was found that ever
changes them, so all buildings of a clan always count alike.

## What a warbot costs to build

A build needs three things, and collects them side by side:

- **ore**, the sum of its parts' prices ([38-designs](../38-designs/)), divided by
  the factory's efficiency;
- **power**, also from its parts, at up to 4 a second times the efficiency;
- **time**, 5 seconds, whatever the bot.

Its progress is that of whichever is furthest behind. In practice that is ore or
power, not time.

**A build asks for little ore at first.** During the first fifth the factory asks
gently, through the middle it asks for more as the build gets on, and over the last
fifth it asks hardest. Once the power is in, it stops drawing power.

**A factory never refuses for want of ore or power.** The build waits for them.

**Size matters.** A factory builds a chassis of its own size or smaller:

| factory | chassis |
|---|---|
| Small | tiny, small |
| Medium | tiny, small, medium |
| Large | all |

### Free bots

Some missions give a factory a number of free bots; 27 factories have them. A factory put up
during the mission has one, and so has one that has just been upgraded, whatever it had before. A free
bot costs no ore and only 1 power, and it may use parts the clan has not
researched. It is not quicker. Its time depends on the sizes:

| factory | tiny | small | medium | large |
|---|---:|---:|---:|---:|
| Small | 30 s | 60 s | – | – |
| Medium | 20 s | 35 s | 60 s | – |
| Large | 10 s | 20 s | 40 s | 60 s |

Missions also carry a setting for the time a free construction takes, which the game
keeps and never uses.

## What research costs

Research works as a build does. It needs ore, power and time, and goes at the pace
of the one furthest behind. The time is 2 seconds for every technology, so ore and
power decide.

**A research centre cannot use all the ore it is sent.** It collects at most about
0.45 ore a second for each point of its efficiency, and the clan pays for the rest
all the same. On *The Convoy* a small centre collected 0.47 a second and a medium
one 1.37. [16-research](../16-research/) has the details.

One research centre in the whole game gives free technologies: the one in Mission
04, whose first five cost no ore and no power. There a technology takes at least 5
seconds.

## How many bots a clan can have

The factory screen shows this as **Available CPUs**. Each mission gives each clan
between 2 and 17, and nothing was found that adds more during a mission.

**Every robot takes one**: the hero, builders, transports and warbots alike.
Buildings take none. Nor does a unit the hero has captured by entering it. So a clan
with 5 CPUs can have at most 5 robots besides such captures, and its factories stop
until one is lost.

**A CPU comes back** when a robot is destroyed, or captured by another clan, or
when a build is broken off.

**A build holds a CPU for a few seconds only.** It reserves one as it starts, but
every 7 to 8 seconds the game clears all reservations. The number on the screen
then goes up by one, though the build is still going on. The new bot takes a CPU
when it is finished. If other bots have taken them all by then, the build ends as
if it were complete, and no bot comes out.

**With no CPU free, a factory refuses the order**, and does not keep it for later. One
that was waiting behind another is refused only when its turn comes. The player cannot
even give it: the start buttons on the factory page are grey.

**A voice says that no CPU is free**, but not in answer to an order. It speaks in command
mode with the factory page open, once no CPU is free and no factory of the clan has worked
for a second. It says it once, until one of these changes.

**An AI clan gives up in the same way.** Most do not even ask their factory when no
CPU is free. The clan tries again only when something in its plan next wants a
robot. It builds one bot of a type at a time, and begins the next within 8 seconds
of finishing the last.

## What the HUD shows

In command mode two bars stand at the top right, each with a percentage.

**Ore** is what the clan's mines and warehouses hold, out of 4,500. That is one
full mine and one full warehouse:

| the clan has | the bar reads |
|---|---:|
| one full mine | 11% |
| one full warehouse | 89% |
| both | 100% |

**Energy** is not a store. It is the clan's part of all the power made on the map,
less what its own buildings are asking for at the moment. With one of three equal
generators it reads 33%, as it does on *The Convoy*. It dips while batteries
charge.

It also wavers. Two clans with one generator each should read 50%, but the game
compares amounts that were added up over slightly different times, so anything from
43% to 57% can show. On *The Silver Eye* a recording has 47% to 54%.

The numbers do not jump. They move a point at a time, about 15 points a second
at 60 frames a second, and a bar at 0 flashes.

## What it comes to in play

- **A base short of ore or power builds slowly**, and so does its research. Whichever
  is shorter sets the pace. A shortage of power is felt only once a building's
  batteries are down to a few percent.
- **A working factory slows research**, because the two share the ore. On *The
  Convoy*, a medium centre with a single mine to feed it went from 0.93 ore a second
  to 0.72 while the factory was building.
- **A lone mine shows as 11%** once it has dug its 500, and stays there.
- **When factories stop, look at the CPUs.** A clan that has used them all must lose
  a robot before it can build another.
