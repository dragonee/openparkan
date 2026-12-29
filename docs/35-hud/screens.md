# The objectives, the help screen and the satellite map

Three things can be called up over the view while you play:

| key | brings up | meanwhile |
|---|---|---|
| **F12** | the mission's objectives | the game goes on |
| **F1** | help: tips, keys and old messages | the game is paused |
| **M** | the satellite map | the game goes on |

The objectives also come up by themselves when a mission starts.

The proof behind this page is in [evidence/screens.md](evidence/screens.md), under the same
headings.

## The objectives screen

The view goes dark and a list is written over it: *Primary objectives* in green, and one
line for each with its state. If the mission has bonus objectives they follow lower down,
under *Additional objectives*. *Press F12 to close* stands at the bottom.

| state | written in |
|---|---|
| in progress | grey |
| complete | nearly white |
| failed | red |

**When it opens.** It comes up as the briefing ends and closes itself seven seconds later.
Opened with F12, it stays until you close it with F12 or Esc. F12 does nothing in the game
menu, on the help screen, or while the game is paused. A game loaded in the middle of play
should not open it, by the code.

**What it hides.** On foot or driving a machine, you see nothing else of the interface: no
panels, no radar, no weapons list, no map, no messages. In a command view the map and the
message box stay, and the view is darkened more.

**The mission goes on behind it**, by the code, and you can still turn the view. A message
that arrives is spoken at once. Its text shows only when the screen closes, for what is left
of its 20 seconds.

In a network game the same key shows the players' statistics instead.

## The help screen

F1 opens and closes it. The game is paused behind it, and your machine takes no keys. F1
does nothing in the game menu, while the game is paused, or while you are placing a building.
No recording shows the screen, so all of this is from the code.

It fills the screen with one box and three tabs, and opens on the page you last looked at.

| page | what is on it |
|---|---|
| *Mission* | tips for this mission, or *No mission tips*. 28 of the 29 missions have a file of them, `mistips.mis`, and two of those are empty |
| *Controls* | the keys, by set |
| *Message history* | every message so far, with who sent it. This is what the message box means by *Press F1 to see more* |

**The *Controls* page** starts with the three keys used most: F1 for help, F3 for the game
menu and F12 for the objectives. Then come four sets, one after another: the hero's
controls, the warbots', the HQ's, and the rest. Each line is a command and its key. Where a
command needs a second key held down, the page leaves that one out.

**Getting about:**

| to go to | use |
|---|---|
| the next page | Tab or the right arrow |
| the page before | the left arrow |
| a page by name | a click on its tab |
| the next line up or down | the up and down arrows, or the two buttons at the bottom, which go on while held |
| two lines up or down | one notch of the wheel |
| the game again | F1, Esc, or the button in the top right corner |

**openparkan does a few things otherwise.** When there is a message in the box, F1 opens
the history at its end. Lines wrap a little earlier, where the game's run over the box's
frame. The *Controls* page lists openparkan's own commands, with every key each one has. And
the screen does not open once the mission is over.

## The satellite map

M opens and closes it. In the cockpit it is a green, see-through square in the top right
corner, a little over half the height of the screen. It lies where the weapons list was,
and the list is not drawn while the map is up.

**It always shows the whole mission map, with north at the top.** It does not turn with you
and has no zoom. On a 640 × 480 screen one pixel of it is 6.6 m of Mission 04's ground and
7.8 m of Mission 03's. The compass in the lower corner has a blue arrow for north and a red
one for south.

**How solid it is** can be changed while it is open: **]** makes it more solid and **[** more
see-through, by about 5% a press. It goes from 12% to fully solid, and starts at half. The
figure shows in the corner for a second, and the game remembers it. The key settings have the
two the wrong way round: what they call *Increase map transparency* makes the map more solid.

**Other things open and close it too.** Giving a Route order opens it. In the commander's
view Esc closes it, and so does a right click in the world when there is nothing else to
cancel.

## What the map marks

| mark | what it is |
|---|---|
| a square | a unit on the ground |
| a cross | a flyer |
| an icon | a building |
| a small dark yellow square | a deposit of ore that has been found |

Units and buildings take the colour of their clan: light blue for yours, grey for a neutral
one ([25-sensors](../25-sensors/) has them all).

**The icons** tell the kind of building:

| icon | building |
|---|---|
| a capacitor with a plus | generator |
| a shovel and a pick, crossed | mine |
| stacked crates | warehouse |
| two gears | factory |
| a flag | bunker |
| a wrench | outpost |
| a pair of compasses | research center |
| a tower | light or heavy tower |
| an arrow up over bars | teleport |

Bridges and ruins have none.

**What is selected stands out:**

- **A building of yours** that is selected turns white. Taking a building selects it, so its
  icon turns white at that moment.
- **A unit** you have selected gets a white outline and a short white line pointing the way it
  faces. If its orders send it to a place, a pale green line runs there, with a pale yellow
  square at each stop.
- **The hero** has the outline and the line even when he is not selected, and then they are
  green. Aboard a warbot he has no mark of his own, and the warbot is the one selected.

**On the commander's map** a yellow square with a cross in it is the camera, with a short line
for the way it looks.

### What you can see on it

Your own clan is always there. **Anything else is there only while one of your machines has it
on its radar.** Your bunkers and towers have radars too.

- **The map does not remember.** A factory your flyer has passed is gone from it once the flyer
  is out of range.
- **It can be up to three quarters of a second late**, both in showing a thing and in dropping
  it, because that is how long a radar's answer stands. The marks themselves move all the time.
- **How far that is** depends on the radar. In the recordings the helicopter and the hero of
  Mission 04 bring things onto the map at 250 m, and Mission 03's Small Bunker at 500 m.
- **A machine with its [detection shield](../25-sensors/) on** shows a little later, from 96% of
  the range at the least. One under camouflage can come as near as a third of it.
- **An enemy unit under orders to shut down** is left out.

## The commander's variant

In the commander's view the map is the same size but stands lower, under a title bar that
reads *Satellite map* and has a button to close it.

**A line under the map names what the pointer is on.** It is about the marks under the
pointer, not about what is selected. It is empty over open ground, over an animal and over a
ruin. Otherwise it shows, from left to right:

1. the sign of its clan, red if your clan is hostile to it, grey if neutral, light blue if it is
   an ally or your own;
2. what it is, as one icon for a building and two for a unit, such as a warrior's crossed
   swords and the sign of a flyer;
3. its name on a bar that shows its health. A unit's order follows in brackets, as in
   *SFW-2 Warrior [patrolling]*.
