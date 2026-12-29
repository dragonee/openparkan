# Command mode

A bunker gives the player a second way to play. The view leaves the hero and
becomes a camera over the base, with a panel beside it that lists every unit and
building the player has. From there the player gives orders, puts up buildings,
and can take over any single unit. *The Field Base* (Mission 03) teaches it. A
mobile command center, met in *Teleport* (Mission 04), gives the same view
wherever it stands.

This page is about the camera, the keys, and the ways in and out. The panel is
[41-commander](../41-commander/), selecting and giving orders is
[42-selection](../42-selection/), and placing a building is
[32-builder](../32-builder/).

The proof behind this page is in [evidence.md](evidence.md), under the same
headings.

## Getting in

**Stand on the [control pod](../27-ownership/) of a bunker of your own.** When it
opens, the picture cuts from the pod's room straight to the camera over the
bunker. Capturing a bunker ends the same way, so taking a neutral one opens
command mode by itself.

At that moment:

- the camera is placed over the bunker, looking north, whichever way the bunker
  faces;
- the hero stays on the pod and stands still, and no longer answers the keys;
- any key or mouse button still held down is forgotten;
- the panel is there with none of its pages open.

**The game does not pause.** Units go on with their work. The bunker's guns aim and
fire by themselves the whole time, as any building's do. The player never has them
in this view.

On foot, the pod is the only way in. To come back after leaving, step off the pod,
wait 5 seconds and step on again.

## The camera

| control | what it does | at full speed |
|---|---|---:|
| keypad arrows | move forward, back, left and right, as the camera faces | 125 m/s |
| Page Up, Page Down | climb and sink | 62.5 m/s |
| cursor at the left or right edge of the screen | turn, all the way round | 86° a second |
| cursor at the top or bottom edge | tilt up toward the horizon, or down | 86° a second |
| Z | zoom in, and out again | |

Every movement takes half a second to reach full speed and dies away within a few
frames. The edge is the outer 6 points of a screen counted as 640 × 480.

**Zoomed in**, the picture is 8° wide instead of 60°, and turning slows to 11° a
second. The zoom closes in over nine frames, and Z is not taken again until it has
finished.

### How far it goes

- **200 m from the bunker** along each of the map's two axes, so its range is a
  square 400 m across. On Mission 03 the ore lies 35 m beyond the western side of
  it: the camera can look at the ore but not hang over it.
- **36 to 236 m above whatever is below it**, ground or roof. The camera follows the
  land as it moves, and rises when it passes over a building.
- **Never quite straight down, and never quite level.**
- **Not up to the map's western and southern borders.** It keeps back from them by a
  distance that grows with its height on the map: 69 m at a height of 120. The other
  two stop it only at the border itself.

### What it shows first

On the first visit in a mission the camera looks 33° below the horizon, so the picture is
all ground and no sky. It keeps its tilt and its zoom for the next visit. Its place
and its heading start over each time.

The recording of Mission 03 shows this first picture, and then the cursor at the
bottom edge bringing the view down onto the bunker's roof in about a second.

## What command mode draws

Over the world, as the camera sees it:

- the markers of the selected units and buildings;
- the panel, with its column of icons at the left and the amounts of ore and energy
  at the top right;
- the message box, moved to the bottom right;
- the satellite map, when it is open, with the camera marked on it in yellow;
- the mission's objectives, when called up, over a darkened picture.

There are no cockpit instruments. While a place for a building is being picked, only
the ore and energy, the map, the message box and the objectives are left. The
[warbot designer](../37-designer/), when open, has the screen to itself.

**The cursor is one the game draws itself.** `FORCE_SOFTWARE_CURSOR` in
`Iron_3D.ini` ([22-settings](../22-settings.md)) can hand it over to the system: at 0,
the system's own cursor is used, if the graphics device can draw in a window. The
install studied here has it at 1.

## Keys and the mouse

| key | in a command view |
|---|---|
| Z | zoom |
| N | infrared |
| M | the satellite map |
| F1, F2, F3, F12 | help, the message box, the game menu, the objectives |
| comma, dot | turn the building being placed, about 3° at a time; hold to go on turning |
| Alt+W, C, B, R, P | open the panel's page of battle units, transports, builders, the research center or the factory |
| Enter | nothing |
| Esc | go back |

**Esc puts away one thing at a press**, and leaves the view only when nothing is left.
It takes them in this order:

1. the help screen;
2. the objectives;
3. a building being placed;
4. a message on the screen;
5. the satellite map;
6. the panel's page.

**A mouse button pressed before the view changed does not count after it.** The click
on a button that opens a command view therefore never starts drawing a selection
rectangle. While a rectangle is being drawn, the edges of the screen do not start a
turn, and a turn already under way goes on.

### The developers' keys

`DEBUG_KEYS_ON` in `Iron_3D.ini` switches on a set of keys the developers used. The
install does not set it, so a player has none of them. None of them changes anything
in the world.

| key | what it does |
|---|---|
| Alt+F | shows counts of objects, the frame rate and the name of the view, in green text |
| Alt+D | puts a loose camera 25 m south of the hero and 20 m above him, which the camera's keys move; again, puts the view back |
| D | marks every unit and building on the map, seen or not |
| W | draws the world in wireframe |
| I, O, P, [ | draw the workings of the AI and of its [map of the ground](../08-arealmap.md) |
| Scroll Lock | locks the keyboard |

## Leaving

Esc, with nothing left to put away, gives the hero back to the player. He is where he
was, on the pod, and whatever was selected no longer is.

**Going to another bunker** does not mean leaving. *Strategic control* on the
[panel's page of bunkers](../41-commander/) puts the camera over that one, facing north
again.

## Driving a unit from command mode

A unit's page on the panel has three buttons that put the player in its cockpit. They
differ in what the AI keeps:

| button | movement | turret and guns | shields, camouflage | camera, radar, repair |
|---|---|---|---|---|
| *Manual* | player | player | player | player |
| *Gunner* | AI | player | player | player |
| *Automatic* | AI | AI | AI | AI |

With *Gunner* the player shoots for a unit that goes where its orders take it, and
with *Automatic* only rides along. The buttons work for any unit that can be
[boarded](../39-boarding/) and is not being upgraded.

**One key steps through the three** while driving: A by the game's defaults, Y in the
install studied here. It works the same in a warbot boarded on foot. A unit that has been
stepped to *Automatic* by the key leaves its camera, radar and repair switch with the
player.

**The unit remembers.** Each starts at *Manual* and keeps what it was last set to. A
warbot left at *Automatic* and boarded later on foot still drives itself.

### What becomes of its orders

A unit forgets all its orders when the player takes over its movement, and again when
the player gives it back. After *Manual* it reads *[no order]* until it is given a new one. At
*Gunner* and *Automatic* the AI has the movement throughout, and the orders go on.

### When it is hit

At *Gunner* and *Automatic* it does what [any unit
does](../31-packages/reactions.md#a-hit-pulls-a-unit-in) and turns on whoever fired. With
a gunner aboard, the AI walks it at the enemy while the player keeps the guns.

The AI also switches the unit's repair system: on when the unit needs service or is under
half its life, if it has more than 30% of its charge, and off when the charge falls under
10%. The player's repair key, where it still works, switches the same system in between.

At *Manual* a hit still calls for help and still counts against the firer's clan, but the
unit never makes an attack of its own out of it.

### Coming back

Esc returns to the command view the unit was taken from. Over a bunker, the camera is
where the player left it. The same happens when the unit is destroyed, or loses its
turret. A unit driven onto the pod of another bunker opens that bunker's view.

## A mobile command center

A mobile command center is a warbot with a turret of a special kind. Mission 04 has one,
neutral, 66 m from where the hero starts: a large wheeled machine, *LWC-1 Comm. Center*.

1. **Enter, within 20 m of it**, captures it and puts the hero inside. It drives like
   any other wheeled warbot.
2. **Enter again** opens the command view. In any other warbot this second Enter does
   nothing.
3. **Esc** goes back to its cockpit, once the map and the panel's page are put away. One
   more Esc puts the hero down beside it.

*Strategic control* on its page opens the view as well, from a bunker or from another
command center. The hero cannot open it on foot.

**While its view is open the command center belongs to its AI.** Fresh from the cockpit it
has no order, and it takes them from its page like any unit. In the recording it is told
to stand by, and then to guard a generator. Going back to the cockpit takes it over at
*Manual*, so those orders are lost: its line turns from *[patrolling]* to *[no order]* in
the very frame the cockpit appears.

**Other units can be driven from it too.** Esc comes back to the command center, with the
camera starting afresh from it. The panel's hero button goes all the way back to the
hero on foot, through the cockpit. He is put down beside the machine, or refused with
*Risk area!*

**If it is destroyed, or its turret is shot off, the view closes.** A hero who was aboard
is put out beside it. If the view was opened from a bunker, the bunker's view comes back.

**Enter also opens its view while it is being driven from a command view.** That lays the
new view over the old: Esc goes back to driving it, and the next Esc to where that began.
It is also the one case in which the loss of the machine does not close its view
([39-boarding](../39-boarding/)). Only one single-player mission, Campaign 4's Mission 02,
has both a bunker and a command center from the start. Elsewhere one of the two has to be
built first.

## The command center's camera

This camera has no square to stay in. It rides behind the command center, looking at it.

- **It starts at the machine and backs away**, a metre in each frame, so the faster the
  computer the sooner it is there. The recording takes 0.8 s.
- **It stops at eight times the machine's radius**, 53 m for Mission 04's, and never more
  than 200 m. The radius is that of a cylinder drawn round the whole machine along its
  longest side. The [outer camera](../30-turrets/) goes by the same radius.
- **The cursor at an edge swings it round the machine**, or higher and lower over it.
- **The arrows, Page Up and Page Down do nothing.** Z still zooms.
- **It goes along wherever the machine goes**, on any order. Only a jump of more than 3 m
  between two frames leaves it behind, and then it chases at up to 125 m/s.
- **It too keeps 36 to 236 m above the ground.** Over high ground it is lifted, and the
  machine sits in the lower half of the picture.

The recording agrees on where the machine comes to rest in the picture: its top is at
line 345 of 720, and these rules put it at 337.

## After the hero is lost

When the hero dies the mission has failed, and the view moves to another camera. It
stands 16 m over the spot where he fell, or over whatever roof or treetop is highest
there, and looks out level, toward what was his right. In single play it does not move and
answers no keys. What the panel says then is in [34-progression](../34-progression/).

The same camera serves a mission without a hero, where it stands over the player's base,
and a network game that has lost its connection. The game's self-running demonstration
shows the player's units by turns, and draws from this camera between them.

## What isn't known

- How high the camera stands in the recording of Mission 03, and how fast it turns:
  nothing in the picture gives a scale. Only the tilt could be timed.
- Whether the command center's camera backs away at the pace given here: the recording's
  own frame rate is not known.
- How the ride looks on a patrol. In the recording the command center reads *[patrolling]*
  but is not seen to move.
- What would hang the camera 30 m or 90 m straight above something. It has two such
  places, and what uses them was not read.
- What one of the marks does that tell a unit's AI how much of the unit it has. The others
  stand for moving and for fighting.
- Where a second file with the camera's keys, `ui_hq.man`, is used. In play the keys come
  from `addition.man`, which has the same eight.
- Whether two of the developers' switches, which draw the AI's map in front of everything,
  do anything without the developers' keys.
- Whose player number two of the game's own ways of making an object file it under, in a
  network game.
