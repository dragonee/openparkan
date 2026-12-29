# The warbot designer

The designer is the screen where the player builds a warbot out of parts. It opens from the
factory. The parts on offer are in a panel on the left, the robot stands in the middle, and
the parts it already has are in a panel on the right. A double click moves a part across.

This page is about the screen itself. Which parts are offered and fit together, how a design
is rated and what it costs are in [38-designs](../38-designs/), and what the factory does
with a finished design is in [36-factory](../36-factory/).

The proof behind this page is in [evidence.md](evidence.md), under the same headings.

## Opening and closing

**The constructor button on the factory's screen opens it**, and nothing else does. The game
holds leftovers of two more designers, one of them for bases, that no screen opens.

The designer covers the whole screen in place of the factory's. The world behind it is not
drawn, but it is not paused either. Opening the designer switches off night sight, and it is
still off when you come back.

**Four things close it:**

- the exit button;
- **Escape**. While the name field or the list of saved designs is up, Escape closes only
  that;
- the accept button, which hands the design to the factory;
- the game itself, when a unit is lost and it has to take the player out of the views that
  stood on it ([39-boarding](../39-boarding/)).

Once the mission is won or lost, the designer takes no more clicks and no Escape.

## The screen, piece by piece

The layout is 640 × 480, stretched to the size of the display. Three columns share it, with a
faint green tint over their windows:

| column | from the left | what is there |
|---|---|---|
| *Source panel* | 0–183 | the parts on offer |
| the project | 185–455 | the robot, its figures and the buttons |
| *Destination panel* | 457–640 | the parts already in the robot, and its empty slots |

The two side panels are alike. From the top down each has:

1. **its title** in yellow. When the chosen tab is empty it reads *NO ITEMS AVAILABLE*;
2. **six tabs**;
3. **a list** of up to six rows, with a scroll bar under it when there are more;
4. **a preview**, where the chosen part turns;
5. **a box with the part's figures**, such as its weight. Without a part it says *No data
   available* in red.

## The tabs

At first only Chassis can be opened. The others wait for a part that has room for them:

| tab | opens once you have fitted |
|---|---|
| Chassis | – |
| Turrets | a chassis that takes a turret |
| Weapons | a turret that takes a gun |
| Armour (optional) | a chassis that takes armour |
| Internal systems (optional) | a chassis or a turret with slots for them |
| Ammo (optional) | a weapon |

- **Both panels always show the same tab.** Choosing one on either side turns the other side
  to it.
- **A click has to land on the icon**, not on the frame round it.
- **The lamp over an icon** is green on the open tab and blinks on the one under the cursor.
  On the others it is dark. The icon of a tab that cannot be opened is dim.
- **Removing a part** closes the tabs that are left with nothing in them.

## The rows

Each row is one part, by its name and code. The chosen row has a bright green lamp and pale
grey text. The others are written in blue and white.

- **One click chooses a row.** Its part appears in the preview, and its figures in the box.
- **A second click within 0.2 seconds** makes it a double click, which
  [moves the part](#moving-a-part).
- **A click in the preview** counts as a click on the first row shown, so a double click
  there works too. A recorded player adds his chassis that way.

**Choosing a slot on the right changes what is offered on the left.** The source panel then
lists only the parts for that slot.

**An empty slot has no picture of its own.** If you click an empty row on the right, the last
part shown there stays up. If you open a tab on an empty row, the preview goes.

## Moving a part

| you double-click | on the left | on the right |
|---|---|---|
| a chassis | it is added, if the project has none | it is taken off |
| a turret or a weapon | it is added, if the slot chosen on the right is empty | it is taken off |
| armour, an internal system or ammunition | it is added | nothing happens |

**A design leads you through its slots.** When a part goes in or comes out, the right panel
steps to the tab's next slot, and from the last one back to the first. The left panel offers
the parts for that slot. The panels also turn to the next tab by themselves:

1. A chassis turns them to **Turrets**. It comes with armour and internal systems of its own
   already in place.
2. A turret turns them to **Weapons**.
3. A weapon opens **Ammo**, but the panels stay where they are.

Each tab remembers its own row, so going back to one shows the slot you left.

**Some parts have fewer slots.** Of the 24 chassis, 20 open Turrets, Internal systems and
Armour. Two of the others take no turret, and the hero's two take neither a turret nor
armour. Of the 55 turrets, 7 take no gun. With any of these the panels stay on the tab they
were on.

**The previews are cleared as parts move.** Adding a chassis or a turret clears both, and
every other change only the right one. The left one comes back at once with a part from the
new list. The right one stays empty until the slot chosen there holds a part.

## The project

**The view** at the top shows the whole robot, turning on a green grid. A line over it says
what to do next:

| when | it says |
|---|---|
| there is no project | *SELECT CHASSIS* |
| the Turrets tab is open | *SELECT TURRET* |
| the Weapons tab is open | *SELECT WEAPON* |
| Armour, Internal systems or Ammo is open | *TUNE UP OR ACCEPT TO PRODUCTION* |

With no project, the box under the view tells you how to begin: *Use the mouse to click on
the item in the source panel to add the item to the project...*

**The box** then holds the design's name and five figures: weight, top speed, defence,
offence and sensor range. How each is worked out, and when it turns red, is in
[38-designs](../38-designs/).

**A green line** joins the chosen slot on the right to its place on the robot, with a square
round it. It is drawn for turrets, weapons and ammunition.

## The buttons

Five buttons stand under the project.

| button | what it does | can be used |
|---|---|---|
| *Accept to production* | hands the design to the factory and closes the designer | once there is a turret and the figures allow it |
| *Clear project* | throws the project away and starts afresh | always |
| *Save project to file* | asks for a name | while there is a project |
| *Load project from file* | lists the saved designs | always |
| *Leave bot constructor* | closes the designer | always |

A button that cannot be used is dim. As with the tabs, the click has to land on the icon. If
the design cannot be written, accept still closes the designer, and the game says *Cannot
build warbot!*

**A tooltip** gives the name of a button or a tab. It comes up when the cursor has been still
for a quarter of a second. The game's other screens use the same tooltips.

## Saving and loading

**To save**, type a name of up to 16 characters and press Enter. A click on the field does the
same, and Escape gives up. The field is narrow, so with wide letters fewer than 16 fit. A name
left empty is saved too, as a file with no name.

**To load**, click a row of the list. It shows four designs at a time and scrolls. A design in
the game's `units` folder is on it only if:

- its file can be read as a design;
- its chassis is no bigger than this factory builds;
- every one of its parts has been researched.

The game's own working files are left out. If no design is left, the list does not come up.

Loading puts the parts on again one by one, in the order of the file. Parts that are not in
the mission's research tree are left out. Both panels end up on Chassis.

**Recent projects** are up to five small green buttons at the foot of the view. A click loads
one. The game adds a design to them each time you accept one. A mission can put some there
from the start, and a saved game keeps them.

**In openparkan** designs are saved to the player's own folder and never into the game's.
Started with `--save-to-game`, it writes them where the game does.

## The previews

The two parts and the robot are drawn in the same way.

- **They turn** clockwise, seen from above, once every 8.4 seconds. In a panel a new part
  takes up the turn of the one it replaces. If there was none, the turn starts afresh.
- **The camera looks slightly down** and stands just far enough away for the whole thing to
  fit. A large part and a small one therefore look the same size.
- **The light stands still** while the model turns. One lamp shines from behind it and one
  from the camera's side, both from above. So the top is always bright, and whichever side
  faces you has the same colour all the way round.
- **The darkest shade** comes from the sky of the mission at that moment, as it does out in
  the world.

**A noisy green band sweeps down the windows** every four seconds, for one second each time.
It crosses the robot first, and two seconds later both parts at once.

## What isn't known

- Inside the program every slot holds a number that says which fitted part it belongs to. What
  that number counts has not been read.
- By the code, some parts turn a little off the middle of their window, the worst by a fifth
  of half its width. That is too small to measure in the recording.
