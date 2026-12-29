# Selecting and ordering

In [command mode](../40-command-mode/) the player points at things: at a unit to select it,
then at a target to send it there. The cursor changes shape to say what a click would do.
All of this works on the satellite map as well as in the world.

What a unit does with its order is in [31-packages](../31-packages/orders.md). The panel's
own list of orders is in [41-commander](../41-commander/#orders).

The proof behind this page is in [evidence.md](evidence.md), under the same headings.

## Selecting

| to select | do this |
|---|---|
| one unit | click it in the world, on the map, or in the [panel](../41-commander/#units) |
| several units | hold the left button and draw a rectangle round them |
| a building | click it while no units are selected; one at a time |

- **A click always starts afresh.** Whatever was selected before no longer is. Shift and Ctrl
  add nothing, and the number keys hold no groups.
- **Units and buildings are never selected together.**
- **Only your own, and never the hero.** Other clans' units cannot be selected either.
- **Taking a building selects it**, and so does standing on the pod of one you have.

A voice answers when a unit is newly selected. The unit gets a marker in the world and a
white outline on the map.

### The rectangle

It appears once the button has been held for more than 0.35 seconds and the mouse moves. It is
a thin green outline.

- **It takes** every unit of yours whose place in the picture is inside it. On the open map it
  takes those standing in that part of the map.
- **It closes the panel's page**, and replaces the old selection.
- **Under 10 pixels** wide or high, it does nothing.
- **A right click** cancels it, and it cannot be drawn while a route is being picked.
- **The press that starts it counts as a click too**, and has already done what a click does
  there.

## The cursors

| cursor | a click |
|---|---|
| a white arrow | does nothing, or opens the page of what is already selected |
| green brackets, closing | selects |
| two green arrows pointing down | sends the selected units there |
| a red circle with a bar | does nothing: they cannot go there |
| a red sight, closing | attacks |
| a red flag | captures the building |
| a green shield, shrinking | guards |

Which one shows depends on what is under it and what is selected:

| under the cursor | nothing selected, or a building | units selected |
|---|---|---|
| a unit of yours | brackets | brackets |
| a building of yours | brackets | shield |
| the only unit or building selected | arrow | arrow |
| another clan's unit | arrow | sight |
| another clan's building | arrow | flag, if every selected unit is tiny or small; otherwise sight |
| open ground | arrow | green arrows, or the red circle |
| a building still under its [construction dome](../32-builder/) | red circle | red circle |

**A neutral or an ally counts as another clan here.** The sight appears over an ally's
warbot, and a click gives the order to attack it.

While a place for a building is being picked there is no cursor, only the model of the
building. The game also has a cursor for upgrading, a green builder's sign, and nothing you
can point at brings it up.

**The files.** `ui/cursor.cfg` names the cursors, and the `.ani` files beside it hold them.
Each has four steps, 0.15 seconds apart.

## Clicking in the world

An order given by a click goes to every selected unit and replaces whatever they were doing.
The last of them answers by voice.

**Clicking a unit of yours** selects it, and if a page of the panel is open, turns it to that
unit's page. **Clicking a building of yours** selects it too, unless units are selected: they are
then told to guard it. **Clicking the only one selected** opens its page, or the page of its kind
of building.

### Sending a group

All the units get the same point, and all of them walk to it. A unit that has come within 30 m
of it, and has no other order waiting, starts to patrol: it walks a round of its own, within
150 m of the point along each of the map's two axes. So a group sent to one place spreads out
over a square 300 m across and keeps moving. A single unit does the same.

### The right button

Apart from finishing a route, the right button only takes things back, one at a click. It does
the first of these that applies:

| when | a right click |
|---|---|
| a rectangle is being drawn | cancels it |
| a route is being picked | finishes the route and gives it |
| a building is being placed | gives it up: *"Building was cancelled by user"* |
| units are selected | lets them go and closes their page |
| a building is selected | lets it go and closes its page, or leaves the screen its pod opened |
| a page of the panel is open | closes it |
| the satellite map is open | closes it |

Esc gives up a building being placed as well.

## Orders that need a target

Most rows of the panel's order menu are carried out at once. Three wait for the player to
point at something: Route, Guard and Build.

**Only one unit gets the order**, however many are selected. It is the first of them in the
game's own list, which need not be the one you selected first.

**Selecting a unit in the panel calls off a Route or a Guard** that is still waiting for its
target.

### Route

1. The satellite map opens.
2. Each click, on the map or in the world, adds a point where the unit can go.
3. A right click ends the route, and the unit sets off to the points in turn.

### Guard

The cursor is the shield. Click one of these:

- **a unit**, of any clan, the hero included;
- **a place** the unit can go to.

The unit then patrols within 300 m of it. A click on a building does nothing, though the
cursor stays a shield, and the game goes on waiting.

**To guard a building of yours, click it without the Guard row.** That order goes to every
selected unit. [31-packages](../31-packages/orders.md#guard) says how far out a guard walks.

If a rectangle drawn meanwhile leaves the unit out of the selection, the next good click calls
the order off.

### Build

The building's model follows the cursor until you click on a good site
([32-builder](../32-builder/README.md#placing-a-building)).

### Attack and Capture building

These have no row in command mode. Point at the enemy itself, with the sight or the flag. The
two rows are in the [menu used while driving](../31-packages/orders.md#the-wingman-menu-from-first-person).

## What is under the cursor

**In the world** the game does not look at the exact shape of things. Every unit and building
has a sphere round it, and the cursor is on the thing if its line of sight passes through the
sphere. For a building only the inner 70% of the sphere's radius counts. If it passes through
several, the one whose middle is nearest the camera is taken.

This has some odd effects:

- **Just over a roof, the building is not found.** The camera is then inside the building's
  sphere, and such a sphere is skipped. In the recording of Mission 03 the cursor over the
  Small Bunker's roof shows the green arrows and not the shield. Straight above the bunker, the
  camera has to be 3 m over its lowest height to find it.
- **The hero on foot can be pointed at**, and shows the brackets, but a click does not select
  him. He can be the target of a Guard. Aboard a warbot he is not found.

**On the map** the game takes a unit within 40 m of the point, and if there is none, a building
within 80 m. With several that near, it takes the first in its own list and not the nearest. It
finds only your clan's things and those your clan can see at the moment. The hero is found here
even aboard a warbot.

**Nothing is found** while the cursor is over the panel, the ore and energy, or the frame and
title of the map, or while the objectives or the [warbot designer](../37-designer/) are on the
screen.

## Where a click lands

The place you point at is the first point of the land or of a building under the cursor. Units,
trees and stones are looked through, to the ground behind them. The surface of a lake is not.

**Walkers, wheels and tracks can be sent only where the map marks the ground as walkable**
([08-arealmap](../08-arealmap.md)). A roof over such ground will do. If every selected unit
flies, any place on the map will do.

On Mission 03 only 13% of the map is walkable. Everything on the player's side stands on that
part. The three enemy warbots on the plateau do not.

A building going up stays invisible for its first 40 seconds, and the cursor looks through it to
the ground. The game still knows it is there, and shows the red circle.

## The mouse

- **A click acts when the button goes down**, and a rectangle when it comes up.
- **There are no double clicks.** The game never gets them from Windows. The second click on a
  unit opens its page however long after the first it comes.
- **The panel gets a click before the world does.** While a building is being placed, every
  click goes straight to the world.
- **Some clicks are lost**: those on the ore and energy, and any made while the objectives are on
  the screen.

## What isn't known

- What a building hangs from in the game's own tree of objects. The search under the cursor skips
  whatever hangs from nothing, and it finds buildings, so they hang from something. What that is
  was not followed.
