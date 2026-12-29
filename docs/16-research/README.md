# Research

A clan gets new parts and buildings by researching them. Every mission gives each
clan a **research tree**: a list of everything there is, which of it the clan
starts with, what the rest requires, and what it costs. The work is done by the
clan's research centres and paid for in ore and energy, the power its generators make. The
player picks what to research on the *Research Center* page of the
[commander panel](../41-commander/).

The proof behind this page is in [evidence.md](evidence.md), under the same
headings.

## What can be researched

Every tree has the same 368 entries: buildings, chassis, turrets, weapons,
ammunition, devices and armour. They stand for 395 parts, because 27 entries give
two. Those are turrets that come in a standing and a hanging version, and are
researched once for both.

What differs from tree to tree is the state each entry starts in:

| state | what it means |
|---|---|
| not in the tree | the clan can never research it in this mission |
| researched | the clan has it from the start |
| open | everything it requires is researched, so it can be ordered now |
| waiting | something it requires is still missing |

An entry can be handed to a clan as researched without the things it requires.

**Only three things mark an entry as researched:** the mission's own file, a
research centre that finishes it, and loading a saved game. No mission script can
hand out a technology.

## The order things open in

An entry opens when everything it requires has been researched. Two ladders hold
back almost everything else, and they are climbed together, because a factory needs
the research centre of its own size as well as the factory below it:

```
Small Research Center RC-17 → Medium RC-30  → Large RC-47  → Enhanced RC-67
Small Factory FB-17S        → Medium FB-30M → Large FB-47L
```

| once this is researched | entries that require it |
|---|---:|
| Large Research Center | 33 |
| Medium Research Center | 28 |
| Large Factory | 19 |
| Medium Factory | 18 |
| Small Research Center | 12 |
| Enhanced Research Center | 11 |
| Small Factory | 10 |

Nothing else is required by more than five.

The rest of the tree is short. A part leads to the next grade of itself: a Small
engine to a better Small engine. Each grade of armour also opens its Tiny, Medium and
Large versions. Weapon lines widen as they go: a cannon leads to a howitzer and to a
rail gun, and each of those to its ammunition.

**The tree is made for the mission.** Of the 29 the game ships, 3 have no
requirements at all and 20 have the ladder of research centres shown here. The other
6 change it. In one, the Large Research Center needs two chassis in place of the
Medium one, and the Medium one needs nothing.

**The size of the centre doing the work is never checked.** A Small Research Center
can research anything that is open. Bigger centres matter because other entries
require them, and because they work [faster](#how-fast-ore-is-collected).

## What a technology costs

Each entry has two prices, both in energy and ore: one to research it, and one to
build the thing afterwards. The higher grades of a part cost more of both. For a
building the second price is much the larger: a factory takes 20 energy and 120 ore to
research, and 20 energy and 1,250 ore to build.

The same entry can cost more in one mission than in another. The Large Factory takes
120 ore to research on *The Convoy* and 60 on *Dead City*.

**No technology has a duration of its own.** The time belongs to the research centre
and is the same for everything it researches: 2 seconds, or 5 at the one centre in
[Mission 04](#mission-04s-tree). How long a research takes is therefore decided by its
ore and energy.

**An entry that costs nothing is researched the moment it opens.** It never waits in a
queue. If that opens another free one, that one follows at once.

## How a centre works through a research

1. **The order goes to the end of one centre's queue.** A centre researches one thing at
   a time. The player's page gives each order to the centre with the fewest, so two
   centres work on two technologies at once.
2. **The price is settled as the research starts.** If a mission has granted the centre
   free technologies, one is used up, and this research costs no ore and no energy.
   Otherwise it costs what the tree says.
3. **Ore, energy and time are collected side by side.** Progress is that of whichever
   is furthest behind.
4. **When all three are complete, the technology is researched.** What it was holding
   back opens, and the centre turns to the next order.

A centre looks at its work every 64 to 127 thousandths of a second, so *"Research
complete..."* comes at most about an eighth of a second late.

What follows from this:

- **Cancelling keeps the progress.** It stays with the technology, and starting again
  needs only the rest. Nothing already collected is given back. If the
  research was one of the centre's free ones, starting again uses up another.
- **Any centre of the clan can go on with it**, since the progress is not the
  centre's.
- **Two centres never research the same thing twice.** If one finishes a technology
  another is working on, the other drops it.
- **Without ore, only free research is ever finished.** On a map with no ore a priced
  technology never completes.
- **A bigger centre is quicker** at collecting ore and energy, and no quicker with the
  time. Its [efficiency](../23-economy/power.md) is 1 for a small centre, 3 for a
  medium, 5 for a large and 7 for the enhanced one.

Ore is usually what holds a research up. At an enhanced centre the 12 energy of a Large
Battle Turret would take 0.6 seconds, and its 35 ore at least 11.

## How fast ore is collected

**A research centre cannot save up ore.** The clan's ore arrives in deliveries, about
four or five a second ([23-economy](../23-economy/ore.md)). Each time the centre
looks at its work, it takes what it can use for the moment that has passed. Whatever is
left of the delivery is lost, though the clan has paid for it.

So each size of centre has a most it can collect, however much ore the clan has. One
small mine or warehouse gives 1 ore a second:

| centre | the most it collects | with one small mine | with two sources |
|---|---:|---|---|
| Small | 0.44 a second | 0.44, and 0.56 lost | 0.44, and 1.56 lost |
| Medium | 1.33 | 1, none lost | 1.33, and 0.67 lost |
| Large | 2.2 | 1, none lost | 2, none lost |
| Enhanced | 3.1 | 1, none lost | 2, none lost |

A Small Research Center with a mine and a warehouse behind it pays about 4.5 ore for each
one it collects. A technology of 35 ore takes it 79 seconds, however full the warehouse is.

These figures leave out the time between frames, which makes a centre slightly
faster: at 60 frames a second a small one collects 0.46.

**Recordings of the game agree.** The first three are from *The Convoy*:

| centre | what was researched | ore | it took | ore a second |
|---|---|---:|---:|---:|
| Small, one mine | Large Factory | 120 | 257 s | 0.47 |
| Medium, two mines | Large Wheel chassis | 110 | 80.5 s | 1.37 |
| Medium, two mines | Medium Walking chassis | 45 | 32 s | 1.41 |
| Large, going by its pace | Large Factory, on *Dead City* | 60 | half of it timed | 2.44 |

**A factory at work slows research down**, because it draws on the same mines and
warehouses. On *The Convoy* a small centre fell from 0.47 ore a second to 0.40 while the
Medium Factory beside it was building Comm. Centers in batch. A research loses
most near its end, once it asks for no more than the factory does.

**The ore lost does not show on the Ore row.** On *The Convoy* the row read one full mine
throughout, and two once the player had a second. The clan had nothing stored, and a full
mine is not emptied by what is taken from it. Only the slow pace gives the loss away.

## A centre captured, upgraded or destroyed

Progress stays with the clan that made it. What becomes of the queue depends on what
happened:

| the centre is | its queue | afterwards |
|---|---|---|
| [captured](../27-ownership/) | is dropped | It stands idle, and researches from its new owner's tree. The old owner keeps the progress, and can go on at another centre. |
| [upgraded](../32-builder/README.md#upgrading-a-building) | is dropped as the construction dome starts, 50 seconds before the new centre stands | It takes no research orders meanwhile. The new centre starts with an empty queue and no free technologies. |
| destroyed | stays on the wreck and is never worked again | Another centre of the clan can go on from the same progress. |

## What the AI researches

A computer clan has a tree of its own, as the player does, and nothing gives it more than
its mission's file says. What it has researched decides two things: which
[designs](../15-behaviour/designs.md#what-research-allows) its script may choose, and
which its [factories](../36-factory/) will build, except for a bot the factory is granted
free.

**A computer clan researches a whole design, not a technology.** Its script asks for the
next one, and the game picks the design whose missing parts cost the least ore. It
considers only designs that could be finished now: every part must be in the tree and
open, or researched already. The clan's centre then researches the missing parts one after
another. When it has finished, the script asks again.

Only four clans in the game ever do this:

| mission | clan | what it needs first | designs it may build |
|---|---|---|---|
| Campaign 4, Mission 02 | Enemy 2 | nothing, but it waits: 600 s on easy, 150 s on medium, not at all on hard | 43, rising to 50 for 247.5 ore |
| Single mission 1 | the enemy | nothing | 9, rising to 16 for 30 ore |
| Single mission 2 | both enemies | to build a research centre | 9, rising to 16 for 30 ore |

In the two single missions this changes what the player meets. The enemy's best warrior is
a tiny spider until its second research is done, and a small flyer afterwards.

For most of the other clans there would be nothing to research. Six of the trees were
written for a single enemy clan, and in those every warrior design is either researched
whole or has a part the clan can never have.

**Finishing a research builds nothing.** The new design joins the choice the next time the
clan wants a warbot and has a [CPU](../23-economy/ore.md#how-many-bots-a-clan-can-have) free.

## Mission 04's tree

The tutorial *Teleport* asks the player to *"research the missing components of the large
flying warbot and construct it in the Factory"*. There is one missing component: the
**Large Battle Turret 4L1**.

- **The tree is almost empty.** Of the 368 entries 341 are not in it. The player starts
  with 26, among them the Large Flying chassis, the large devices and armour that go in it,
  the Large Research Center and the Large Factory. There is no gun of any kind.
- **The turret is the only one open.** Until it is researched, the chassis has no turret
  to take, and [a design without a turret cannot be accepted](../38-designs/).
- **It would cost 12 energy and 35 ore, and the map has no ore.** But this enhanced
  research centre is the only one in the game with free technologies: five, at 5 seconds
  each. So the turret costs nothing. In a recording it takes 5.00 seconds.
- **The page also shows a descendant, the 5L1.** It is not in the tree and can never be
  researched.

The flyer it makes has no guns, since the turret has no place for one. The factory builds it
as a free bot, for no ore, 1 power and 60 seconds.

## The file

The trees are the 29 `.trf` files in `MISSIONS/SCRIPTS/`. A
[mission](../04-missions.md#clan) names one for each of its clans, and several clans can use
the same one. Each file is an [NRes archive](../01-nres.md) of twelve members, all named
`ResTree` and told apart by a tag:

| tag | what it holds |
|---|---|
| `TRF0` | a record for each entry: its four prices, where its texts are, and its kind, size and level |
| `TRF1` | the state each entry starts in |
| `TRF2`, `TRF3` | how many things each entry requires, and which |
| `TRF4`, `TRF5` | how many things each entry unlocks, and which |
| `TRF6` | the names of the 395 parts |
| `TRF7`, `TRF8` | the short code and the name the game shows |
| `TRF9` | descriptions; 150 of the 368 entries have one |
| `TRFA` | the lines of figures for the part's [box](../38-designs/README.md#a-parts-box) |
| `TRFB` | which entry researches each part |

`TRF3` and `TRF5` say the same thing from both ends. They are the only two the game can do
without, and the three trees with no requirements lack both. If any other is missing the
tree does not load.

The kind in an entry's record is also what the [warbot designer](../37-designer/) goes by
when it decides where a part belongs.

## What isn't known

- When the AI prices a design, the routine it uses can also count a part that is not open
  yet. How it adds what such a part requires was not followed. The AI never asks it to.
- Whether a destroyed centre still draws power and ore for the research it was doing.
- A tree can be marked as holding debugging information, and the game then shows a warning.
  Nothing else was found that reads the mark, and no shipped tree carries it.
- An object in the mission editor or in a network game can be given a clan by another path
  than a capture, and what that does to its research was not followed.
- No recording shows a warehouse being drained by research. In all three where a paid
  research was found, the clan had no ore stored.
