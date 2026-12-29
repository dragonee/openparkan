# The commander's panel

In [command mode](../40-command-mode/) the player works with a panel at the left of the
screen: a column of icons down the edge, and beside it one page at a time. A page lists
the clan's units or buildings of one kind, or what can be researched. For a selected unit
it also shows the orders that can be given.

What the orders do is in [31-packages](../31-packages/orders.md), and pointing at things in
the world is in [42-selection](../42-selection/). The factory's page has a folder of its
own, [36-factory](../36-factory/).

The proof behind this page is in [evidence.md](evidence.md), under the same headings.

## What is on the screen

- **The icon column** stands at the left edge, from the top of the screen to the bottom.
- **The open page** stands beside it, under a title, and takes up half the width of the
  screen.
- **The clan's ore and energy** are at the top right.

While a place for a building is being picked, only the ore and energy stay.

**Two pages also open without the column.** Standing on the
[control pod](../27-ownership/) of a factory or a research center of your own opens its
page alone.

**The panel gets a click first.** What it does not take goes on to the world behind it. A
click on the ore and energy does nothing at all.

## The icon column

From top to bottom:

| icon | what it does | works while |
|---|---|---|
| *Strategic control off* | gives you back the hero's own view | always |
| *Battle units* | opens the page | the clan has a fighting unit or a mobile command center; the hero does not count |
| *Builders* | opens the page | it has a builder |
| *Transports* | opens the page | it has a transport |
| *Research Center* | opens the page | it has a finished research center |
| *Factory* | opens the page | it has a finished factory |
| *Battle tower buildings* | opens the page | it has a finished tower |
| *Bunker buildings* | opens the page | it has a finished bunker |
| *Other buildings* | opens the page | it has a generator, mine, warehouse, outpost or research center, even one still going up |
| *Chat* | shows or hides the chat | the game is played over a network |
| *Satellite map* | opens or closes [the map](../35-hud/screens.md#the-commanders-variant) | always |
| *Game menu* | opens it | always |

A building is finished once its [construction dome](../32-builder/) has gone. A dome over
an upgrade counts as well.

**An icon's colour says how it stands**: grey when it does not work, green when it does,
and white while its page or screen is open. Under the cursor a working icon blinks between
the last two looks. The icon's name appears as a tooltip.

**The lock at the bottom puts the column away.** Click it, and the icons go one by one from
the bottom up, in 0.8 seconds. Only the cap of the column and the lock are left, at the top.
To bring the icons back, rest the cursor on the lock: no click is needed. A page shows only
while the column is fully out.

## The pages

Clicking an icon opens its page, and clicking it again closes it. The button at the right
end of the page's title closes it too, and so does Esc. Five of the pages have
[keys](../40-command-mode/README.md#keys-and-the-mouse).

**Opening a page selects something on it.** If the one unit selected belongs on the page, it
stays selected. Otherwise the first unit of that kind is selected in its place. The building
pages do the same with buildings.

**A page closes by itself when it has nothing to show**: a unit page when the last unit of
its kind is gone, any other when its icon stops working.

## Units

The three unit pages look alike: a box at the top, then a row for each unit, then the
orders.

### The box

It describes the selected unit. With none selected it says *No bots selected*, and with
several only how many there are.

**Two small icons** stand before the name. The first is the unit's work: fighting, building
or carrying ore. The second is how it moves: flying, on legs, on wheels or on tracks. Their
colour is its size:

| size | colour |
|---|---|
| tiny | pale |
| small | red |
| medium | green |
| large | blue |

A *Tiny Tower*, a walking robot on the *Small Tower* chassis, has the icon of a tower
building instead, and no second one.

**Next come its name and what it is doing**, as in *SWB-2 Builder [building]*, and the
figures that [38-designs](../38-designs/) explains.

**The buttons along the bottom:**

| button | what it does |
|---|---|
| *Manual*, *Gunner*, *Automatic* | put you [in the unit's cockpit](../40-command-mode/README.md#driving-a-unit-from-command-mode), with more or less left to the AI |
| *Strategic control* | on a mobile command center only: command mode from there |
| *Explode!* | blows the unit up |

The first three are grey while the unit is busy with an upgrade, or cannot be
[boarded](../39-boarding/).

**Explode! cannot be taken back.** The unit goes 0.6 seconds after the click, whatever its
armour. A second click changes nothing. If the game is paused, the wait is too. A builder at
work on an upgrade survives it, because nothing can hurt it then.

### The rows

A row shows a lamp, the same two icons, and the unit's name and activity over a bar of its
life. The bar is red under 20%, olive under 80%, and green above that. The selected unit's
lamp is lit and its name is white.

A click on a row selects that unit alone.

## Orders

The menu stands right under the last unit, below a strip titled *Orders*. The strip has two
arrows, up and down, that do nothing. The menu never scrolls, and shows only as many rows as
fit on the screen under the list of units.

A click on a row fills it for a second. Some orders are given at once, and others wait until
you [point at a target](../42-selection/README.md#orders-that-need-a-target).

### Which rows it offers

| row | offered |
|---|---|
| Standby, Route, Seek and destroy, Guard, Refit | always |
| Search and capture | if the first unit selected is tiny or small |
| Transport minerals | to transports |
| Search minerals | to builders, while some ore on the map has not been found |
| Build … | to builders, under the conditions below |
| Upgrade … | to builders, under the conditions below |

With several units selected, a row appears if any one of them can have it. The menu looks
again every 2 seconds, so rows come and go while it is open.

### Build and Upgrade

There is a Build row for a Mine, Warehouse, Factory, Outpost, Research Center, Light Tower
and Heavy Tower. One appears only when all of this holds:

- the first unit selected is a builder whose construction beam still works;
- the clan has no building of that kind, not even one going up;
- it had none on any earlier occasion when the menu was opened;
- no builder of the clan is on its way to build one;
- every part of the first building of that kind, the one a builder puts up, has been
  researched.

**So from this menu a clan builds one building of each kind.** The row goes when a builder
is sent, and does not come back once the building stands.

An Upgrade row asks for the same builder, and for a building of its kind that:

- is not under a construction dome;
- has a next level to go to;
- has every part of that next level researched.

Each selected builder is sent to the nearest building that qualifies, so two of them may go
to different ones. *Upgrade Outpost* never appears.

### Two examples

**On Mission 03** the builder is offered Standby, Route, Search and capture, Seek and
destroy, Guard, Refit and Build Mine. Of the seven kinds only the mine has all its parts
researched. The ore on the map is known from the start, so there is no Search minerals. Once
the builder is at work, Build Mine is gone.

**On Mission 04** the mobile command center is large, and gets Standby, Route, Seek and
destroy, Guard and Refit. The tiny helicopter gets Search and capture as well.

## Research

The page has a box at the top and a list under it. How research works is in
[16-research](../16-research/).

**The list** holds what can be researched now: at most 50 items, 12 at a time, with two
arrows that move it by one. An item that costs nothing is never listed, because it is
researched as soon as it can be. A row has a button, the item's name with its short code,
and a bar of its progress in the same three colours as a unit's life. No price is shown.

**The box** shows the selected item: its name, a picture of the part turning round, and
under *DESCENDANTS* up to four of the things it opens the way to.

| click on | what happens |
|---|---|
| a row's button | orders the research, or cancels it if it is ordered already |
| anywhere on a row | selects the item |
| the button in the box, *Mark all items to research* | cancels everything ordered, then orders every item in the list |

**The game chooses the research center.** It takes the one with the fewest orders waiting
and puts the new one last. Centers under a construction dome are passed over. With no other
center, nothing is ordered.

**When an item is done** a message says *Research complete...* with its name, and a voice
says so as well. The item leaves the list, and the first row shown is selected.

## Buildings

The pages of towers, bunkers and other buildings have rows and no box. A building still
under its dome is not listed.

A row shows a lamp, an icon of the kind of building, and its name over a bar of its life.
The icon is red for a small building, green for a medium one, and blue for a large or an
enhanced one. A click selects the building.

Some rows have buttons:

| button | on | what it does |
|---|---|---|
| *Strategic control* | bunkers | moves command mode to that bunker |
| *Manual* | bunkers and towers | puts you at its turret; grey if the turret is destroyed |

## What isn't known

- Whether a row of the order menu can ever be shown and not work. The menu lists only what it
  offers, and a click does not check again.
- What *Chat* brings up in a network game. The button is known to show and hide it, and its
  contents have not been read.
- What colour the icons would take for a unit or building of a size outside the usual ones.
  Nothing in the game has such a size.
