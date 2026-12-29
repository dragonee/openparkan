# The cockpit's display

Everything the game writes over the world while you drive a machine: how you are, what you
are shooting at, what is near, and what your guns are doing. This folder says what each part
shows and what makes it change.

On the screen while you play:

- **bottom left**, your target; **bottom right**, yourself;
- **bottom middle**, the radar, with small lamps under it for the machine's systems;
- **top right**, the list of weapons;
- **the middle**, a green reticle;
- **the top**, a box with the latest message, for 20 seconds.

Called up with a key:

- **M** lays the satellite map over the weapons list;
- **F12** shows the mission's objectives in place of everything else;
- **F1** opens the help screen and pauses the game.

## Where to read what

| page | it answers |
|---|---|
| [cockpit.md](cockpit.md) | What a line of the weapons list says. What the four corners closing on a target mean. How the radar is read, and what the lamps under it are. What the dot beside the reticle is for. How long a message stays. |
| [target-panel.md](target-panel.md) | What the coloured arcs and segments stand for. Why a part of the little machine is red. What *MFW-1 Warrior* means, and why some units are *Dangerous!* How the frame round a target is sized. |
| [screens.md](screens.md) | When the objectives come up by themselves. What is on the three pages of help. What the marks on the satellite map are, which things get one, and why some vanish. |

Each page has its proof under the same name in [`evidence/`](evidence/).
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that turned out
wrong.

## Good to know first

- **Everything is laid out for a screen of 640 × 480** and stretched to the real one. Where
  these pages give a size in pixels, it is on that screen.
- **Colours mean clans.** One rule colours a machine on the radar, on the map and in the frame
  round a target: light blue for yours, red for a hostile clan ([25-sensors](../25-sensors/)).
- **What you see of others comes from radar.** The radar in the middle shows what your own
  machine has found. The satellite map shows what any machine of your clan has.
- **The display is the driven machine's.** Board a warbot, and the panels, the weapons and the
  radar are the warbot's.

The commander's screens are elsewhere: the panel with its pages in
[41-commander](../41-commander/), and the pointer and the orders in
[42-selection](../42-selection/).

## What isn't known

Not seen in a recording:

- the corners of the guided lock. The player in the recordings of Missions 01 and 03 never
  fires a guided gun;
- the radar's sweep ring, which is too faint to make out. Only its ping can be heard;
- the help screen, which no recording opens;
- which strafe key sends the reticle's dot to which side. It is worked out from the code;
- whether the map shows a unit whose detection shield is on within 4% of the radar's range.

Not read:

- what the statistics screen of a network game shows on F12, and how its chat is drawn;
- what the blinking square on the satellite map is for, in one of the game's modes;
- when the game's demo opens the satellite map;
- in which views the three parts of the cockpit are drawn;
- what becomes of a message of a kind other than the four that are known. It makes no box;
- whether the little picture in a panel clears the depth behind it first;
- what three numbers kept with the screens hold.

Not explained:

- why the lines of the objectives screen read a little brighter in the recording than their
  colour: their shadow, or the video's compression;
- what the letter *U* for a chassis stands for.
