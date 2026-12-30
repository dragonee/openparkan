# The factory screen

A factory of the player's own opens a screen when the hero stands on its
[control pod](../27-ownership/README.md#what-a-pod-opens). From it the player opens the warbot
designer, picks one of the last few designs, and starts the factory on it. The finished warbot
walks or flies out by itself. Mission 02, *The Constructor*, teaches it.

What a design is made of is in [38-designs](../38-designs/), the designer's own screen in
[37-designer](../37-designer/), and what a warbot costs in
[23-economy](../23-economy/ore.md#what-a-warbot-costs-to-build).

The proof behind this page is in [evidence.md](evidence.md), under the same headings.
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed.

## How the screen opens

When the pod opens on the hero, all of this happens in one frame:

1. The factory is selected, with its voice if it was not selected already.
2. The [wingman menu](../31-packages/orders.md#the-wingman-menu-from-first-person) closes if it
   was open, and so does the outer camera.
3. The hero is let go: the player no longer drives him.
4. The cockpit's instruments vanish, and the factory's panel and a cursor take their place.

**Taking a factory from somebody else opens it too.** The capture and the screen are one step, so
*"Building is captured"* and the screen come in the same frame. The recording of Mission 02 shows
that.

A research centre's pod does the same, with the [research page](../41-commander/) in the factory
panel's place. In [command mode](../40-command-mode/) the factory panel is one of the pages of the
commander's panel, and it works the same there.

## While the screen is up

**Nothing is paused.** Units go on with their orders, and the mission's scripts run. The same is true
of the designer. Behind the designer the world is not even drawn, but it still runs.

**The hero stands on the pod.** The player's keys do not reach him, and the AI does not move him
either. It only looks after his shields and armour.

**His night sight goes out** when the designer opens. This is worked out from the code.

## What is drawn

The panel is at the top left. Sizes are given on the game's
[640 × 480 screen](../35-hud/cockpit.md#everything-is-drawn-on-a-640--480-screen).

| where | what |
|---|---|
| the header | *Factory*, and a button that closes the screen |
| the box, 318 × 128 | the design being shown: its name in yellow, its figures, and the machine itself turning round |
| the bottom of the box, left | up to five buttons for the recent designs, then one for the warbot being built |
| the bottom of the box, right | a sign that says whether the next warbot is free or needs ore, and the number of *Available CPUs* |
| the row under the box | *Warbot constructor*, a progress bar, and the buttons for batch production and for a single warbot |

With no design at all the box reads *"There are no available projects. Use warbot constructor to
build bots."* With no free CPU, the figure is red and blinks.

**Ore and Energy** are two bars at the top right, the same as in command mode
([what they count](../23-economy/ore.md#what-the-hud-shows)). The colour of the bar follows the
figure:

| the figure | the bar |
|---|---|
| 80% or more | green |
| 20% to 80% | yellow |
| under 20% | red |
| 0 | empty, with the name and the figure in red, blinking |

**The rest of the screen** keeps some things from the cockpit: the satellite map, which lies over the
two bars, the objectives, and the message box, which moves to the lower right. The cursor is always
the plain arrow, since there is nothing in the world to point at here.

**The green, doubled picture behind the panel is not part of the screen.** It is the glass of the pod
round the hero's eyes. It stays when the screen closes, until he steps off.

Out of his cockpit the hero is drawn whole, so the end of his right gun shows in the corner.

## What the controls do

| control | what it does |
|---|---|
| *Warbot constructor* | opens the designer for this factory |
| *Start production* | builds the design shown, once |
| *Start batch production* | builds it again and again |
| *Stop production*, *Stop batch production* | the same two buttons while the factory works. The build is broken off |
| *Recent projects* | shows one of the last five designs |
| *Constructed bot* | shows the one being built |
| *Close*, or Esc | leaves the screen |

- **The two start buttons need** a design in the box and a free CPU. Without them they are grey.
- **Only the button a build was started with stops it.** The other one is grey meanwhile.
- **Esc first closes** the objectives, a message on the screen or the wingman menu, if one is open.

Leaving gives the hero back to the player where he stood. The pod does not open again under him. He
has to step off it, and wait 5 seconds.

## Projects

The five recent designs are the ones made in the [designer](../37-designer/). Accepting a design there
puts it on the panel and shows it, but **does not start building it**. That takes a click on one of the
start buttons.

- **A design with a part that is not researched cannot be picked.**
- **Looking at another design does no harm to a build.** The factory keeps the one it is working on
  apart from the one that is shown.
- **They are kept in [saved games](../17-saves/).**

The game writes both designs into its `UNITS` folder, as `view_unit_….dat` and `bld_unit_….dat` with
the factory's number in the name. The copy studied here still has 16 such pairs. In one of them the
two differ: an M-42t was being built while its player looked at an S-31.

## Production

1. **The order.** The panel tells the factory to build the design, and any order it had before is
   replaced.
2. **The start.** The factory sets a [CPU](../23-economy/ore.md#how-many-bots-a-clan-can-have) aside,
   and works out what it needs: ore, power and time. A
   [free warbot](../23-economy/ore.md#free-bots) needs no ore and 1 power, and its time depends on the
   two sizes.
3. **The build.** The bar shows how far the slowest of the three has come.
4. **The warbot appears** on one marked point inside the factory. It always faces the same way on the
   map, along +x, whichever way the building is turned.
5. **It leaves by itself**, for a [random point in the open](../31-packages/tasks.md#the-escape) within
   150 m. Its status is *escaping* on the way, and *no order* once it is there.

A voice says that the unit is ready. No text comes with it.

**A batch goes on by itself.** As soon as the factory is idle and the clan has a free CPU, it starts on
the same design again. With no CPU free it waits.

**A factory that is captured drops its build.** One recording shows it: the enemy factory in the second
campaign's Mission 01 is taken while it works, and the screen that opens has nothing in production.

## What a factory refuses

| a build does not start when | but |
|---|---|
| the clan has no free CPU | |
| the design's file is missing or broken | |
| the chassis is [larger than the factory](../23-economy/ore.md#what-a-warbot-costs-to-build) | one of the same size, or smaller, is fine |
| the clan has not researched a part | a free warbot is not asked |
| the factory is itself being built or upgraded | |

**It never refuses for want of ore or power.** The build starts and waits, at 0% if there is nothing.

**So a factory with free warbots can build what its clan does not know yet**, until they run out.

**A refused order is gone.** Nothing keeps it for later, and nothing says so. The voice that says no CPU
is free answers the [open factory page](../23-economy/ore.md#how-many-bots-a-clan-can-have), not an order. An AI clan asks
again only when it next [wants a robot](../15-behaviour/designs.md), and may then pick another design.
In the missions as shipped, no AI clan is stuck like this: each that starts with a factory picks only from
designs its factory is large enough for.

The point where warbots appear can be destroyed as well. A factory that has lost it builds nothing.

### A factory that is being upgraded

While its [construction sphere](../32-builder/README.md#the-construction-sphere) is up, a factory takes no
order from anybody. That is 41 seconds for a new one. An
[upgrade](../32-builder/README.md#upgrading-a-building) takes 50, and then the new factory has a sphere of
its own.

**An upgrade throws away the build under way**, with the ore, the power and the time spent on it. The CPU
comes back. It should also end a batch: the factory asks to go on, is refused, and forgets the batch.
That last step is worked out from the code.

## Mission 02

The Large Factory of *The Constructor* starts with 100 free warbots, so the LFW-2 Warrior costs no ore. A
large warbot in a large factory takes **60 seconds**. The player has 2 CPUs and the hero uses one, which
leaves one for the warbot.

| time in the recording | what is seen |
|---|---|
| 1:46 | the factory is captured, and its screen is there |
| 1:47 to 2:36 | the designer |
| 2:36 | the panel again, with one recent design, *LFW-X Warrior* |
| 2:37 | the player starts a batch. The CPU figure turns red at 0, and the bar begins to count |
| 2:38 | the screen closes, with the cursor still on the batch button |
| 3:52 | the warbot is outside, *escaping* |
| 3:54 | *no order* |

## What isn't known

- Whether the pod of a factory that is being upgraded still opens its screen.
- Which design the game shows when the screen is closed and opened again during a build. openparkan shows
  the one being built.
