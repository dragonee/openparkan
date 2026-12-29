# Boarding a warbot

The hero can climb into a large warbot of his own side and drive it. He walks up to it,
Enter puts him in its cockpit from one frame to the next, and Esc sets him down beside it.
Mission 02, *The Constructor*, teaches this: the player builds an LFW-2 Warrior, and flies it
to an island that cannot be reached on foot.

The [game menu](#the-game-menu) is on this page too. To the game, sitting in a warbot and
standing in the menu are two of the same thing: a way of playing laid over the one before.

The proof behind this page is in [evidence.md](evidence.md), under the same headings.
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed.

## Boarding

**Enter** boards the warbot when all of this is true:

- the player is on foot, driving the hero;
- the warbot is the hero's [current target](../25-sensors/);
- it is **less than 20 m away** across the ground, whatever its height;
- it is **large**, size class 4;
- it has a turret, and the turret's body has not been shot to nothing;
- it belongs to the player's own clan. A neutral one is
  [captured first](../27-ownership/README.md#a-neutral-unit-is-taken-by-the-hero), by the same
  press.

Nothing else counts. The warbot need not stand still, a flyer need not land, and it does not
matter what order it is on. The hero can board a flyer that hangs over his head.

A turret is made of several pieces, each with hit points of its own. **Only its main piece
counts here**, the one that carries the turret. The socket it stands in may be gone.

Then, in the same moment:

1. The picture cuts to the warbot's cockpit. Nothing fades and the camera does not travel.
2. The warbot answers with the voice of a large unit that has been selected, unless it was
   selected already.
3. Every key and mouse button still held down is forgotten.
4. The player has its movement, its turret and its guns, and **it forgets its orders**.
   One left with the AI at the wheel is different, as told below.
5. In a training mission, a flyer brings up the message that explains how to fly.

**A warbot remembers who drives.** If it was last left with the AI at the wheel, by a
[button in command mode](../40-command-mode/README.md#driving-a-unit-from-command-mode) or by
the auto-driver's key, it still drives itself when the hero boards it.

## The hero while aboard

**He is out of the world.** Nothing can hit him, bump into him or see him, and he is not
drawn. No radar shows him, friend's or enemy's: what they find is the warbot.

**He still counts as being somewhere.** In every frame the game gives him the warbot's place,
set off to one side by the radius of the warbot's
[node sphere](../glossary.md#machines), which is 11.65 m for the L-2f chassis of Mission 02.
Mission scripts that ask where the hero is get that place, so he completes a
[trigger area](../34-progression/objectives.md#trigger-areas) by flying into it. In the
recording of Mission 02, a message that waits for him in an area plays while he crosses the
lake, 500 m from where he climbed in. The recording is not exact enough to show the 11.65 m.

**His own radar works from the ground.** Between two frames the game also sets him down on the
ground under that place, and that is where his own list of targets is made. The instruments show
the warbot's list and not his.

## Driving

Every warbot is driven with the same keys, and a flyer has two more.

| key | what it does |
|---|---|
| up and down arrows | forward and back |
| left and right arrows | sideways |
| Page Up, Page Down | climb and sink, flyers only |
| mouse | turns the turret, and tilts it up and down |
| comma, dot | turn the hull, while the turret lock is off |
| keypad 5 | turret lock on and off |
| keypad `+`, `-`, `*`, `/` | the cruise speed |

These are the game's defaults. The copy studied here had been changed by its owner to W, S, A
and D, with R and F to climb and sink. The guns, camouflage, repair and infrared have the keys
they have on foot.

- **The hull follows the turret.** With the lock on, as it is when the hero gets in, the
  machine turns to where the mouse points. Keypad 5 lets the turret turn alone.
- **A flyer climbs or sinks while its key is held**, at up to its top vertical speed, and
  keeps its height when the key is let go. Aiming up or down never changes its height.
- **The L-2f chassis** is written down with 110 km/h forward, 15 m/s up and down, and only 4 m/s
  sideways. What a loaded machine reaches is [another matter](../24-motion/speed.md).

**The picture is the warbot's own**: the eye is the camera on its turret, with its cockpit
around it. All the instruments belong to it as well: weapons, status, target and
[radar](../35-hud/cockpit.md#the-radar). The lines at the top left list the units of the
player's clan on *its* radar.

## Leaving

**Esc** leaves. If one of these is open, a press closes that first: the objectives, a message on
the screen, the [wingman menu](../31-packages/orders.md#the-wingman-menu-from-first-person).

**The game looks for a place to put the hero.** It tries eight round the warbot, 45° apart. Each
is as far out as the two machines' radii together, 13.23 m for the hero and the L-2f. The first
one that will do is taken:

- there must be land under it;
- it must not be water, or any other liquid;
- a **flyer must be less than 10 m above it**. A machine on the ground is not asked.

**If none will do, the player stays aboard.** *"Risk area! Landing impossible."* appears with a
voice, and a red lamp lights under the radar for three seconds.

**He is dropped from 8 m** above the ground there, or above the roof if there is a building, and
falls the rest.

**Which way he faces depends on the place.** The first place tried is due +x of the warbot on the
map. From there, and from the one opposite, he looks at the warbot. From the two at right angles
to those he looks straight away from it, and from the four between he stands side-on.

**The warbot goes back to the AI with no orders**, and stays where it was left. If it stands on
a building's grounds, it is sent off [into the open](../31-packages/tasks.md#the-escape).

In a network game the other computers are told both times, so that the hero leaves their world and
comes back to it as he does here.

## When the driven bot is lost

**If the warbot is destroyed, or its turret is shot off, the hero is put out at once.** The
second is true even of a warbot that flies on as before, since he could not have boarded it
like that.

He appears about 1.4 m from the middle of the warbot, 8 m above the highest surface there. The
spot is not tested first, for water or for anything else.

The same check runs in every frame for whatever else the player is in:

| the player is | he is sent back when |
|---|---|
| driving a unit from a command view | the unit is destroyed, or its turret is shot off |
| in the command view of a mobile command center | the same |
| in a bunker's command view | the bunker is destroyed, loses its turret, is being upgraded or changes hands |
| at a tower's guns | the same, for the tower |
| on a factory's or a research centre's screen | never: the screen stays over a destroyed building until Esc |

**He goes back one step**, to what he was doing before. If that too stood on something that is
gone, he goes on to the step before it. The hero in a lost warbot is always put out, with
whatever was opened from inside it.

**One case slips through.** In a command view, a right click drops the selection, and the game
then has nothing to check. A command center that has only lost its turret, or a bunker that has
lost its turret or its owner, keeps its view until Esc. This is worked out from the code.
openparkan checks either way.

## The game view keeps a stack of modes

The game holds the ways of playing as a pile. The top one is what the player sees. Going into
something puts it on top, and Esc takes the top one off.

| mode | how to get there |
|---|---|
| on foot | always at the bottom |
| in a warbot | Enter |
| driving a unit from a command view | the buttons on the unit's page |
| [command view](../40-command-mode/) of a mobile command center | Enter while aboard one, or a button on its page |
| command view of a bunker | its [control pod](../27-ownership/README.md#what-a-pod-opens), or its page in another command view |
| a building's screen, or a tower's guns | the building's pod |
| the game menu | F3 |

So a hero who boards a command center and opens its view has three modes in the pile. With
nothing else open, two presses of Esc put him on the ground again.

A second Enter inside a warbot asks for the command view, and only a command center has one. In any
other warbot it does nothing.

## The game menu

**F3** opens it, and so do **Esc on foot** and the *Game menu* button of the
[commander's panel](../41-commander/). F3, Esc or *Resume game* close it. F3 does nothing while
the help screen or the pause is up, or while a place for a building is being picked.

**The world stands still behind it**, except in a network game. The screen goes dark, and only the
menu is drawn, in a green box in the middle.

| button | what it does |
|---|---|
| *Resume game* | goes back to the game |
| *Save game* | opens the page of saves |
| *Load game* | leaves for the load screen of the main menus |
| *Quit game* | leaves for the main menus |

***Save game* and *Load game* are grey** in the training campaign and in a network game. *Load
game* loads nothing by itself. F8, the quick load, does, and never leaves the game.

### Saving

The page has six slots. The quick save has a seventh of its own, which is not shown here.

1. **A click picks a slot.** Nothing on the screen marks it.
2. **A second click opens it for typing.** A name can have up to 16 letters and digits. The old name
   is not cleared, so typing adds to its end, and Backspace takes letters off.
3. **Enter or *Save* writes the game.** There is no message: the menu goes back to its first
   page, with the game still stopped.

*Cancel* goes back without saving. While the page is open every key belongs to it, so F3 and Esc
do nothing.

The mark that shows where typing goes is meant to blink, on for a second and off for a second. Its
clock is the game's, which the menu has stopped, so as a rule it stays lit. That is worked out from
the code: no recording shows this page.

openparkan keeps saves in files of its own. There an unused slot opens blank, and a save given no
name takes its mission's.

## Against the recording

The recording of Mission 02 has the whole ride, and agrees with what is said above:

| time | what is seen |
|---|---|
| 3:52 | the finished warbot becomes the hero's target, and gets its line at the top left |
| 3:54 | the hero walks to it. It hangs where it stopped after leaving the factory |
| 4:09 | a hard cut to the cockpit, the weapons list with 36, 36 and 30 rounds, and the message about flying |
| 4:15 to 5:22 | the flight to the island, firing on the way |
| 5:26 | the hero sinks beside the Outpost. The altitude falls from 33 to 11 and stops there |
| 5:32 | a hard cut to the hero, on the ground and looking at the warbot |

**Nobody called the warbot over.** Its status reads *(no order)* all the time.

**Eleven is as low as it goes there.** The figure counts from the water, and the machine then rests
on the flat ground of the island. By our working its origin is 9.30 m above that ground, just under
the 10 m at which the hero may get out.

## What isn't known

- What height an enemy would aim at if it were ordered to attack a hero who is aboard. It could
  not hit him.
- What is drawn when a mobile command center is destroyed while its view is open over the player's
  own driving of it. The game is left there with a unit that no longer exists, until Esc.
