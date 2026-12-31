# Orders

An order tells one unit what to do: go there, guard that, take this building. The
player gives orders from two menus, one in command mode and one in first person, and the
mission scripts give the same ones. The game's menus call them *orders*, and its manual
calls them *packages*. Each order starts a **task**, which is what the unit then does,
step by step.

The proof behind this page is in [evidence/orders.md](evidence/orders.md), under the same
headings. Distances are in metres.

## The orders

The game knows 24 orders. A unit is listed with its name and what it is doing, such as
*[moving]*, and these sixteen orders have a word of their own there:

| order | the unit | shown as |
|---|---|---|
| Stop | stops | stopping |
| Go | walks to a place | moving |
| Attack | fights one target | attacking |
| Patrol | guards a unit, a building or a place | patrolling |
| Search | looks for enemies, buildings to take, or minerals | searching |
| Capture | the same search, for buildings only | capturing |
| Transport | carries minerals | transporting |
| Build | puts up a building | building |
| Upgrade | upgrades one | upgrading |
| Reload, Repair | two orders for one task: goes to a dock | refitting, repairing |
| Stay on the ground | holds where it is | standing |
| Follow | keeps near another unit | following |
| Get on board | gets on board | getting onboard |
| Leave | gets off the building it is on | escaping |
| Shut down | does nothing at all | shutting down |

The other eight read *unknown*. Two are research, one a mine's work and one a factory's.
One is the dome a building goes up in, one is what an animal does by default, and one is a
walk to a random place, which nothing in the game gives, nor *Get on board*. The last, *charge*,
has no task at all, and the game answers it with "Incorrect Order".

- **An order has a target**: a unit or a building, a place, a kind of thing, a name, or
  nothing. One of a kind its task does not take is refused, and if it was to replace the rest,
  the unit is left with none.
- **Orders wait in a list.** A new one goes to the end, to the front, or replaces
  everything there. The one at the front is the one shown. With an empty list a unit reads
  *no order*.
- **The menu's Search and capture reads *searching*.** Only a mission script gives the order
  that reads *capturing*.

## The commander's menus

In command mode the menu is about the units selected. A row appears if any one of them can
have it.

| row | offered to | needs a target |
|---|---|---|
| Standby | every robot | |
| Route | every robot | a place, or several in turn |
| Search and capture | robots, while the first one selected is tiny or small | |
| Seek and destroy | every robot | |
| Guard | every robot | a unit or a place |
| Refit | every robot | |
| Transport minerals | transports | |
| Search minerals | builders | |
| Build a Mine, Warehouse, Factory, Outpost, Research Center, Light Tower or Heavy Tower | builders | a place |
| Upgrade one of those, but never the Outpost | builders | |

A row with no target goes to every selected unit at once. The others wait for the player to
point at something first, and then go to one unit
([42-selection](../42-selection/README.md#orders-that-need-a-target)). A builder told to
upgrade goes to the nearest building that qualifies. Either way the new order replaces what
the unit was doing. When a Build or an Upgrade row shows is in
[41-commander](../41-commander/README.md#which-rows-it-offers).

Build and Upgrade rows also depend on what the clan has researched, and on the builder: if
its construction beam is broken, they are refused.

*Attack*, *Capture building* and *Follow me* are not in this menu. They belong to the next
one.

## The wingman menu from first person

While the player drives, the **tilde** key gives orders to the units around him. A
**wingman** is any unit of his clan that is on the radar of the machine he is driving. Each
has a line at the top left of the screen, with its number, two icons, and its name over a
bar of its life. The lines stay there with the menu closed, and are in the radar's order,
so they can change places as the units move.

| key | what it does |
|---|---|
| tilde | picks every wingman and opens the orders |
| Shift and tilde | lets the player pick: number keys add or drop a wingman, and the tilde goes on to the orders |
| 1 to 7, with the orders open | gives that order and closes the menu |
| tilde, with the orders open | closes them without giving any |
| Escape | does what the tilde does, while the menu is up |

The menu does not open with no wingman about, or in a bot at
[auto-driver level 2](../40-command-mode/), where the AI drives.

| key | row | needs |
|---:|---|---|
| 1 | Standby | |
| 2 | Follow me | |
| 3 | Search and capture | every wingman picked is tiny or small |
| 4 | Seek and destroy | |
| 5 | Attack | a target that is not of the player's clan |
| 6 | Capture building | such a target that is a building but not a main teleport; and every wingman picked tiny or small |
| 7 | Refit | |

A row that cannot be given is grey. The target is whatever the player's own machine has
targeted, and nothing more has to be picked. *Follow me* means the machine he is driving,
which need not be the hero.

A wingman's lamp is green once he is picked, yellow while he could be, and black otherwise.
When the order is given, the last of those picked answers with one of five phrases. Small,
medium and large units have voices of their own, and the same phrase is never played twice
running.

**The number keys also pick guns**, but not while this menu is up. They work again a moment
after it closes. One loose end follows from the code: if the player changes machines
with the menu open, the one he left cannot have its guns picked until a menu has been
opened and closed in it again. openparkan keeps the menu open instead.

## What each package does

### Standby

The unit stays where it is, and nothing it sees or suffers makes it leave. Its guns still
aim and fire on their own ([reactions.md](reactions.md#the-fire-control)). That fits the
game's own tip, which calls it a "fixed firing point".

### Route

The unit walks to each place clicked, in turn. A place counts as reached within 30 m. If it
is off the map, or there is no way to it, the order fails.

After the last place the unit does not stand still: it patrols within 150 m of it. A unit on
its route does not turn aside to fight, but it may go for a refit.

### Seek and destroy

The unit makes for the nearest enemy warrior, builder or transport that its clan knows of,
within 3,000 m, and goes to where that enemy was last seen. The task itself attacks nobody.
It leaves the unit free to join any fight it comes across, and that does the rest
([reactions.md](reactions.md#joining-a-fight)).

It never ends. With no enemy known, the unit roams the map.

### Search and capture

Only tiny and small units can do this. The commander's menu offers it to larger ones too,
and their order fails. The hero is small.

The unit goes to the nearest building that is not its own clan's, walks to the control pod,
and takes it. Then it picks the next. The order never ends by itself.

- **Any other clan will do**: an enemy, a neutral or an ally.
- **A generator counts as half as far away as it is**, so it may be chosen over a nearer
  building.
- **Some are never picked**: heavy towers, power masts, teleports and bridges, and any
  building still inside its construction dome.
- **Nothing else counts**: not what the building is worth, who defends it, or whether another
  unit is on its way there already.
- **A flyer lands first**, at the nearest corner of the building it can stand at, and walks in.
- **It does not stop to fight**, and leaves for a refit only when its life is down to 20% or
  its charge to 30%.

With nothing to take, it looks again every 3 to 6 seconds. A ruin has no pod, but it is
picked all the same. So a unit may hang about one, picking it again and again. That follows
from the code and has not been seen.

### Capture building

The same, for one building the player points at. It can be a heavy tower, but not a main
teleport. The order ends when the building is the clan's. The unit, now without an order
and standing in the building, then walks out of it ([tasks.md](tasks.md)).

### Guard

The unit walks from point to point round what it guards, and from time to time draws itself
a new round:

| guarding | how far out | a new round every | speed |
|---|---:|---|---|
| a unit | 60 m | 5 to 15 s | full |
| a building | 30 m | 1 to 2 minutes | full |
| a place | 60 m | 20 to 30 s | 80% |

An order may ask for another distance, and the commander's Guard asks for 300 m. A building's
round stays at 30 m from its walls all the same.
[tasks.md](tasks.md) follows a patrol step by step.

**A tiny or small unit told to guard another clan's building takes it first**, even an ally's.
Then it walks out and begins its round. Going by its files, *The Dead City* (C04 M02) opens
so: two small flyers of one enemy clan are told to guard the other's Research Center.

### Refit

The unit goes to a dock at ground level and waits there until its life, charge and
ammunition are all at 98%. Outposts, factories and generators have docks. It picks the one
that is easiest to get to, and with none to go to the order fails at once. By the code an
ally's dock can be picked and is never reached
([27-ownership](../27-ownership/README.md#sending-a-bot-to-a-dock)).

The computer's clans give this order too: when one of their plans ends, every robot that was
on it is sent to refit ([15-behaviour](../15-behaviour/planner.md)).

### Follow me

The follower keeps within 20 m of its leader. The menu asks for 50, but the task takes only
figures between 20 and 30, and falls back to 20.

While it is on the move it checks the distance every 5 to 6 seconds. If the leader is more
than 40 m away, or more than 30 m above or below, it picks a random spot near him that it can
walk to, and goes there at full speed. It keeps to that spot for 7 to 9 seconds before it
picks another. When the leader stands on a bridge, most spots near him are over the canyon
and are refused.

The order fails if the leader is lost or changes sides. In openparkan, two flyers left 130 m
behind the hero were within 27 m of him 20 seconds later.

### Attack

The unit goes for one target until that is dead. It does not walk right up to it. It picks a
point 50 to 100 m short of the target and up to 80 m to one side, goes there, and picks
another every 8 to 16 seconds. Within 200 m it moves at 70 to 100% of its speed, and farther
out at full speed. [tasks.md](tasks.md) has the rest.

### Search minerals

The builder goes to the nearest mineral deposit that nobody has found yet, wherever it is on
the map, whether its clan has seen it or not. Within 10 m of it the deposit is found, for
every clan, and the order ends. The game then says *"Minerals found..."*, whichever clan the
unit belongs to. Only in a network game are other players' finds left out.

If somebody else finds the deposit first, the builder makes for the next. With none left, it
wanders.

### Transport minerals, Build, Upgrade

These are the work of transports and builders, in [32-builder](../32-builder/).

### How fast a unit goes on an order

At its own full speed at most, whatever the task asks for. The figure for guarding a
building is 80 *times* the unit's speed, and comes out as full speed. Whether 0.8 was meant,
as for guarding a place, cannot be told from the code.

## Who may run which

What a unit is comes from the mission: a transport, a builder, a battle unit, an HQ, a hero
or an animal. The game has a file for each, and the file lists the tasks that kind of unit
may do. A builder's list leaves out attacking, searching, guarding and carrying ore.

**Nothing in the game reads those lists.** A builder with a gun fights like anyone else. What
does set limits is this:

- **The menus.** Only transports are offered *Transport minerals*, and only builders the rows
  for building and for finding minerals.
- **Size.** Only tiny and small units capture.
- **Weapons.** A unit without one does not start an attack by itself. It does take an order to
  attack.

## Which objects run a behaviour

Every unit and building of a clan that is not neutral thinks for itself, and the enemy's do
it exactly as the player's own do. A unit the player takes over stops, as far as he drives it
himself ([40-command-mode](../40-command-mode/)).

- **A neutral unit does nothing.** It has no radar, takes no orders, and never fires. A
  neutral building's guns never fire either.
- **A building's guns fire only at units**, never at other buildings.
- **A unit with no order stands where it is**, but not idly. It takes on any enemy unit
  that comes within 500 m, and may go up to 1,000 m from its place to fight.
- **A unit that is shut down** neither moves, aims nor fires, even when it is shot at.

## How the missions use them

Among the 58 mission scripts, the orders given most are:

| order | times | in scripts |
|---|---:|---:|
| Patrol | 133 | 24 |
| Attack | 70 | 15 |
| Capture | 34 | 14 |
| Go | 34 | 4 |
| Shut down | 27 | 11 |

Every other order is given nine times or fewer. No script gives repair, leave, charge, refit,
boarding, or the menu's *Standby* and *Follow me*.

### Mission 01

The hero can take two neutral flyers here for wingmen. *MFW-1 Warrior* is
of medium size, too big to capture buildings. *TFW-2 Warrior* is tiny and could, but the
mission has no building to take, only a bridge. That leaves these orders with little to do,
going by the mission's files:

- *Search and capture* finds nothing, and the unit roams.
- *Capture building* is never available.
- *Refit* fails at once, as there is no dock.
- *Seek and destroy* can find one enemy, the only one there is.
