# Orders and tasks

A unit that nobody drives lives by its orders. The player, the mission scripts and the
computer's clans hand them out. This folder says what orders there are, how a unit carries
one out, and what it does of its own accord in between.

It works like this:

1. **An order arrives** and joins the unit's list, or replaces the list.
2. **The first order on the list becomes a task**: the steps the unit goes through, such as
   finding the nearest building, walking to it, and standing on its control pod.
3. **Something may break in.** An enemy comes near, the unit is hit, a clan mate calls for
   help, or it needs repair. Each task has its own answer to each of these. If it gives way,
   the unit puts a task of its own on top, and goes back to the first one when that is done.
4. **The guns go their own way.** While the task moves the unit, its guns pick a target, or
   take the one the task names, and fire by themselves.
5. **When the task ends, the next order starts.** A unit with none left stands where it is, and
   takes on enemies that come near. If it is standing in a building, it walks out first.

## Where to read what

| page | it answers |
|---|---|
| [orders.md](orders.md) | Which orders there are, and what each does. The commander's menu and the wingman menu. Which units can be given which. |
| [tasks.md](tasks.md) | How a unit gets out of a building, takes one, attacks and patrols, step by step. Where it looks for enemies, buildings and minerals. |
| [reactions.md](reactions.md) | When a unit breaks off to fight or to refit. What a hit and a call for help set off. How animals graze. What the guns aim at. |

Each page has its proof under the same name in [`evidence/`](evidence/).
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that turned out
wrong.

## Good to know first

- **Three words for nearly one thing.** The game's menus say *order* and its manual says
  *package*. An order is what is asked for. A **task** is what the unit does about it.
- **The enemy's units think like the player's.** A neutral clan's do not think at all until
  somebody takes them.
- **Size matters.** Only tiny and small units can capture a building. The hero is small.
- **A unit knows what its clan knows.** It looks for enemies and buildings on a map its whole
  clan shares, not on its own radar.
- **Gun towers take no orders.** They count as warriors, but they cannot move, so they stand
  and shoot for as long as they live.
- **Building, upgrading and carrying ore** are orders too, but have a folder of their own,
  [32-builder](../32-builder/). How a clan's AI decides what to order is in
  [15-behaviour](../15-behaviour/).

## What isn't known

About orders and menus:

- whether the lines of the wingman menu can be clicked, as those of the HQ's menu can;
- what the game asks of a small unit told to guard another clan's building, besides what
  [orders.md](orders.md) says;
- whether the guard speed of 80 for a building was meant as 0.8;
- which order the player gave Mission 04's helicopter at 285.7 s of the recording. That it
  was *Refit* is worked out from what it did next;
- what a factory does with a new bot's number as it makes it.

About tasks:

- which object an attacker sometimes follows, instead of going to a point;
- one of the two times that let a unit that has fought for long try a point close to its target;
- from when a task's time limit is counted;
- what gives a unit on *Search and capture* its escape after a capture, if anything does;
- whether the point an escape goes to is always off the building. Nothing tests it;
- whether a capturer's retreat, counted from the corner of the map, is a slip;
- whether Mission 04's helicopter always comes to rest inside the factory's outline.

Not seen in a recording, though the code says what should happen:

- a wingman on *Follow me* leaving its leader for an enemy;
- a capturer hanging about a ruin, picking it again and again;
- the guns of a machine left with the wingman menu open that can no longer be picked.

Seen, and not explained:

- why *TSW-4* in the recording of *Outflanking Maneuver* walks east, to where the two
  warbots at the gate can hear its call;
- who shoots down the flyers in Mission 03's last battle, and why they run 4 to 6 seconds
  late.
