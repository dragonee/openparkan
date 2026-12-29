# The controls

What each key does, and how a press of it becomes a step, a shot or a page of the interface. The game
keeps all of this in seventeen plain text files in its own folder, so any key can be given other work. What
every key does in openparkan is in [CONTROLS.md](../../CONTROLS.md); this page is about how the game's own
controls work.

The proof behind this page is in [evidence.md](evidence.md), under the same headings.
[references.toml](references.toml) lists the places in the game's code, and [history.md](history.md)
has the questions that were closed and the readings that turned out wrong.

## The files

| file | what it holds | a line of it |
|---|---|---|
| `ScanCode.dsc` | 174 keys, and what the game calls each | `SCAN_ESC`: *Esc* |
| `Command.dsc` | 72 commands, and what each does | `CMD_OBJ_MOVE_LEFT`: *Move object left* |
| twelve `.man` files | which key gives which command | `CMD_OBJ_MOVE_LEFT SCAN_NULL SCAN_A` |
| three `.tbl` files | what a key sends to the machine you control | see [below](#how-a-key-becomes-a-command) |

The mouse is in the list of keys too, its buttons and its movement both, and so is the joystick.

**A `.man` line** is a command, a second key to hold with it (`SCAN_NULL` for none), and the key. There
are 275 such lines, and 65 of the 72 commands have a key somewhere.

- `ui_hero`, `ui_bots`, `ui_hq` and `ui_other` are the four sets of the game's
  [*Customize controls* page](../43-shell.md): on foot, in a warbot, in the command view, and the rest.
- **Each of the four has a twin that ends in `_d`**, with the keys the game came with.
- `hero`, `table_1`, `table_2` and `addition` are written by the same page.

**The three tables** are `hero.tbl` for the pilot on foot, and `m1.tbl` and `m2.tbl` for machines. A chassis
names the one it uses. They seem to be made again from the `.man` files each time a mission loads.

The keys the game came with are [in a table further down](#openparkans-keys). They are not those of the copy
these pages were written from, whose owner had changed them. The training missions agree with the
`_d` files: they tell you to press *Up* or *Down* to walk, and *PageUp* and *PageDn* in a flyer.

## The commands

**The commands are of two kinds**, and different parts of the program answer them.

| what answers | commands |
|---|---|
| **the machine you control** | moving, turning, speeding up and slowing down, stopping; the turret; the camera; choosing weapons and firing; camouflage, repair, spotlight |
| **the game** | the command view's camera; picking a target; the wingmen's menu; the pager; the chat; getting into and out of a warbot; how see-through the map is; the game menu and help; quick save and quick load |

Infrared is in both. There is one command more in the program than in its files: a second way to fire the
chosen weapons. No key can be given to it, because `Command.dsc` does not have it. By its name it is a
single shot, where the one in use keeps firing.

Four commands [pick a target](../25-sensors/): Tab for the next one, E for an enemy, F for a friend, and the
right mouse button for what you look at. With Shift held, the right button centres the camera.

## How a key becomes a command

What a key sends to the machine is a line of its table. It says:

- which key, and which second key if there is one;
- whether the line is for the key going down or coming up;
- what it is for: the machine itself, its guns, its camera, its turret, its detection shield or its
  repair system;
- what to do, and how much of it.

**Pressing sends a value, and letting go sends the same command with 0.** The key for a step to the left sends
*left, 1* as it goes down and *left, 0* as it comes up. A key held down sends nothing in between: the
machine goes on doing what it was last told. Going back is sent with a minus.

Six of the 27 lines for a key coming up are different. They are the camera's, and they send one half,
which is the middle: the view swings back to the front.

### Once a frame

The game goes through the active lines once for every frame it draws. A key's line is carried out on the frame
after the press, and a mouse button's at once. **If the game misses a frame of this, it lets go of every key.**

**Only the keypad's `+` and `−` work for as long as they are held.** They move the
[cruising speed](../24-motion/speed.md#from-input-to-motion) by a step a frame. The step grows during the
first second, up to a twentieth of full speed. The game sets no limit to its frames, so on a faster
computer these two keys work faster.

Walking and turning have a gradual start of the same kind built in, but nothing in the game ever switches
it on.

## Keys pressed together

**Shift and W walks, as W alone does.** A key with a second one held does its usual work, unless its table has
a line for just that pair. Then the pair does its own work, and the plain key is silent for as long as the
second key is held.

In the game's tables only the left Shift is ever used as a second key, and only with the mouse:

| with Shift held | does |
|---|---|
| moving the mouse | turns the camera, and not the machine or its turret |
| the right button | centres the camera |

It works in the middle of a movement too. Press Shift while the mouse is moving, and the camera takes over at
once.

## The mouse

On foot, moving the mouse sideways turns the hero. In a machine it turns the turret. Moving it up and down
tilts the turret, which stops at its limits.

Each frame the movement goes through these steps:

1. It is multiplied by the sensitivity.
2. It is smoothed a little: 95% is this frame's movement, and 5% is what the last frame came to.
3. Up and down count 1.2 times as much as sideways.
4. The result is scaled down, and limited, so that one frame can only turn so far.
5. The table's line has the last word, with a factor of its own: 0.15 for turning the hero and 0.25 for
   tilting his turret.

Four lines of `Iron_3D.ini` change this, two for the mouse and two for the joystick:

| line | what it does |
|---|---|
| `MOUSE_SENS` | the mouse's sensitivity in hundredths; 100 as shipped |
| `JOY_SENS` | the joystick's, the same way |
| `MOUSE_REV_Y` | turns the mouse's up and down round, and the joystick's *sideways* with it |
| `JOY_REV_Y` | turns the joystick's up and down round |

While the view is [zoomed](../30-turrets/) the mouse's sensitivity is one half, whatever the setting. With the
setting at 100 the mouse is then half as fast.

## Leaving the window lets every key up

If you switch to another program with a key held down, the game never hears that you let it go. So it does
not wait. When its window is left, it lets go of everything that is held: the hero stops walking, the guns
stop firing, and the view that Shift was holding aside swings back.

**The mission goes on without you.** Nothing is drawn, and the game goes through about ten steps a second. The
hero can be shot meanwhile.

In openparkan the mission stands still instead, with its sounds and its music, and goes on when you come back.
A click within a quarter of a second after that is taken for the one that brought the window back, and does
not fire. Started with `--run-on`, openparkan has the mission go on as the game does.

## Quick save and quick load

F7 saves and F8 loads, with nothing asked.

| | F7, quick save | F8, quick load |
|---|---|---|
| in the training campaign | no | no |
| in a network game | no | no |
| during a briefing or the demonstration | no | no |
| once the mission is won or lost | no | yes |

**The quick save has a place of its own**, a seventh, which the game menu's save page does not list. Each one
overwrites the one before. *"Game saved..."* appears in the message box, from *System*, and play goes on. The
picture stands still for less than a tenth of a second.

**F8 loads the quick save and nothing else**, even if a save in one of the six places is newer. If there is no
quick save, nothing happens: no message and no sound.

**Loading leaves the game and starts it again.** *Exiting...* shows for about ten frames, then the loading
screen comes, and within a second and a half you are playing again. No menu is seen on the way. A game
saved aboard a warbot goes on aboard. One saved in a command view goes on on foot, in the same building.
What a save holds is in [17-saves](../17-saves/).

openparkan's F7 and F8 work the same way, with a file of its own. There is no *Exiting...* and no loading
screen: the last picture stands for a few tenths of a second.

## openparkan's keys

openparkan has the game's keys, but walks with the left hand on the letters. `--game-keys` plays with
the game's own.

| command | the game's key | openparkan's |
|---|---|---|
| walk forward, back, left, right | the arrows | W, S, A, D, and the arrows |
| climb, sink | Page Up, Page Down | R, F, and those two |
| target a friend | F | T |
| auto-driver | A | Y |
| repair system | R | G |
| faster, slower | keypad `+`, `-` | those, and `=`, `-` |
| full speed | keypad `*` | that, and Backspace |
| stop | keypad `/` | that, and `/` |
| turret to the middle, turret lock | keypad `5` | that, and X |
| quick save, quick load | F7, F8 | those, and K, O |

The last five rows are for a laptop without a keypad, and for a Mac, where F7 and F8 are the music's keys. What
the training missions say to press still works.

**Keys you have changed in the game are kept.** openparkan sees it when one of the four sets differs from its
`_d` twin, and takes the install's keys.

**Keys you change in openparkan** go into a file of your own, `keys.man`, and the game's files are never
written ([CONTROLS.md](../../CONTROLS.md#your-own-keys)). It has two differences from the game:

- A command has its keys everywhere. The game can have one key for walking on foot and another in a warbot.
- A key you give to one command is taken from the one that had it, if both work in the same place: in the
  cockpit, or in the command view.

**Some keys cannot be changed**: Esc, so that there is always a way out; F11 and Alt with Enter, which are the
window's; R after a lost mission; the digits of the open wingmen's menu; and the movement of the mouse.

## Also on this page

### What a machine can be asked

Other parts of the game can ask any machine for one of sixteen figures. They are how full its batteries are and
how much they hold, two figures of how much energy it uses a second, two of the damage it does a second, how
full its shield is and three more about the shield, its radar's range and period, three about its seeker (a
guided round has one), and whether its turret is a command centre's.

**The AI and the builders weigh a unit up by its damage a second.** For each gun it is the damage of one round
times the shots a second. A gun that fires several rounds in one shot is counted as if it fired one, so it is
worth more than the figure says.

### `BuildDat.lst`

Another plain text file in the same folder. It lists 12 kinds of building, and for each the files of its
sizes, from the smallest up: 32 files in all. A building is [upgraded](../32-builder/) along its list. The
file's own first lines say that there must be 11.

The other text files there are the game's settings, and are described in [22-settings](../22-settings.md).

## What isn't known

- What a freshly installed game has in its tables and in `addition.man`. The copy studied here had been changed
  by its owner.
- How the tables are made from the `.man` files. That they are is worked out from which files are read and
  handed on; the writing was not followed.
- What the 0.5 and the 2.0 are that the game keeps for both sensitivities. They look like the two ends of a
  slider.
- Where the game's clock is set again when a save is loaded. One place in the code fits, and that is a guess
  from what it does.
