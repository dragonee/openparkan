# How a mission moves on

A mission is a map, some clans, and a small script for each clan. The player's script is
what makes it a mission: it notices where the hero has got to and who is left, speaks to
the player, ticks off the objectives, and says when it is over.

It goes round like this:

1. **Units report where they are**, every few seconds. The mission has areas drawn on its
   ground, and the game keeps a list of who stands in each.
2. **Each clan keeps count** of its robots and buildings. What is destroyed or captured
   drops off the list a few seconds later.
3. **Every two seconds the player's script runs.** It asks about both, plays its messages
   and completes, fails or reopens objectives.
4. **When the last main objective is complete, the mission is won.** It is lost with the
   hero, or when the script says so.
5. **The world plays on** behind a panel until the player presses Esc. Then the menus come
   back, and the win opens the next mission.

## Where to read what

| page | it answers |
|---|---|
| [objectives.md](objectives.md) | Why a message comes a little late. What counts as being in an area. How a mission is won or lost, and what wins each of the last six. What Esc, R, L and F8 do at the end. What opens the next mission. |
| [missions.md](missions.md) | How the four training missions and *The Convoy* run from start to end, set against recordings. Why the enemy's raids in *The Convoy* come when they do. How medusas and large flyers behave there. |
| [sound.md](sound.md) | What makes the birds and frogs in the background, and when they change to the night's. Which music plays, and when. |

Each page has its proof under the same name in [`evidence/`](evidence/).
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that
turned out wrong.

## Good to know first

- **Only the player's script has objectives and messages to see to.** The enemy's scripts
  decide what to attack and build, once every 7 to 8 seconds
  ([15-behaviour](../15-behaviour/)).
- **Losing the hero always loses the mission.** Losing a warbot he is riding in does not.
- **Bonus objectives never hold a mission back.**
- **There is no timer behind the end panel.** The player can stay as long as he likes.
- **Missions are numbered from the folders.** Campaign 0 is the training, so *Mission 01*
  with no campaign named is its first, *Line of Fire*. C03 M02 is the second mission of
  campaign 3.

Nearby subjects have folders of their own: the [briefing](../21-briefing/) before a
mission, [taking buildings and the Teleport](../27-ownership/), the
[message box](../35-hud/), [saves](../17-saves/), and the
[menus](../43-shell.md).

## What isn't known

Not seen in a recording, though the code or the rules say what should happen:

- a lost unit still being counted until its clan's next turn. The recordings cannot show a
  delay that short;
- a hero who dies after a win turning it into a failure;
- what a medusa does when it is away from its pasture;
- a flyer ordered past enemies that have not been fought. It should be shot down;
- a warbot set down on raised ground, such as the Teleport's plateau, and Mission 04's own
  flyer in flight.

Seen, and not explained:

- what drew *The Convoy*'s second raider away from its post;
- the key pressed on *The Convoy*'s failed panel. It is taken to be F8, but it is not on the
  screen;
- what the factory screen's Energy figure climbs towards in Mission 02.

Not read, or a guess:

- how often the game calls the routine that draws the end panel;
- what one of the settings of a type 7 sound asks for. No shipped file uses that type;
- what the Steam version's `winmm.dll` does with the music files;
- that a blast cannot destroy Mission 02's factory or Outpost.
