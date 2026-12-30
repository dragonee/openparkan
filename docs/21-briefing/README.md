# The briefing

A campaign mission opens on a camera flying over its map, while a voice explains what is to be done
and the words run along the bottom. The picture stands between two black bars, with the mission's name
in the upper one. All of it is live: the camera flies over the mission's own landscape, with the units
and the buildings already in their places.

The proof behind this page is in [evidence.md](evidence.md), under the same headings.
[references.toml](references.toml) lists the places in the game's code, and [history.md](history.md)
has the questions that were closed and the readings that turned out wrong.

## When it plays

**All 20 missions of the campaigns have a briefing, and no other mission does.** Two of them have
nothing else: *The Prologue* and *The Epilogue* are won the moment their briefing ends.

It starts as soon as the mission has loaded, and only when the mission is begun afresh. A saved game goes
straight back into play. The briefing's clock starts with the first picture drawn, not with the loading.

**Esc is the only thing that ends it early.** Pause is taken and ignored. Every other key does nothing,
and so do the mouse's buttons and its wheel. A skipped briefing ends as a finished one does:

1. the units are let go, every sound is stopped, a voice still speaking among them, and the music starts;
2. the mission objectives come up, for 7 seconds;
3. the player is in the cockpit.

### The five ways to start the game

The menus tell the game what kind of play is to begin, and the briefing depends on it.

| the player starts | briefing | what else is different |
|---|---|---|
| a mission of any campaign but the training one, or a single mission | in the campaigns; no single mission has one | |
| a mission of the training campaign, *Tara. The Home Base* | yes | there is no [quick save](../14-controls/#quick-save-and-quick-load), and two [messages](#messages-during-a-mission) are given only here |
| the demonstration, from the menu or after the menu has stood idle | never | it always plays a mission of its own |
| a network game | only the campaigns' missions have one | |

The fifth is no game at all, while the menus are up.

## From stop to stop

A briefing is a list of **stops**. Each says where the camera is and what it looks at. It also says how long
the camera waits there, and how it goes on to the next. *Line of Fire*, the first mission, has 26 stops
and lasts 98 seconds. The longest briefing is *The Prologue*'s, with 37 stops and 190 seconds, and the
shortest, *Foggy Island*'s, is over in 33.

At each stop the game does this:

1. **It arrives.** The stop's voice starts, and its words replace the ones before.
2. **It waits**, for the time the stop gives. If it gives none, the camera goes straight on.
3. **It leaves** for the next stop. The way there, and the time it takes, belong to the stop being left.

After the last stop the camera holds for as long as that stop's way out would take, and the briefing is
over.

### The ways to the next stop

| way | used | what the camera does |
|---|---:|---|
| **straight** (`linear`) | 243 times | goes in a straight line at an even speed, and what it looks at moves the same way |
| **curved** (`spline`) | 89 | goes along a smooth curve, and turns slowly at first and at the end |
| **cut** (`jump`) | 46 | stands still while the picture goes black, and is at the next stop when it comes back |

A cut is black exactly halfway through its time.

**How a curve ends depends on the stop it leads to.** If that stop is left along a curve too, the camera
arrives still moving, the way it came. If the camera is to circle there, it comes in along the circle. At
any other stop it comes to rest.

**How a curve begins depends on the way before it**, and two of the four cases are odd:

- After a circle the camera goes on as it was moving.
- After a cut it starts from rest.
- After another curve it keeps its direction but not its speed, which is multiplied by the number of seconds
  the curve before took. So the camera runs on the way it came before it turns to where it is going.
- After a straight way it keeps its speed but not its direction. The curve sets off equally along all three
  of the map's axes, whichever way the camera had been flying.

The recordings show both of the last two.

### Waiting and circling

There are three kinds of stop. Two of them, `continuous` and `stay`, do the same while the camera waits:
nothing. They differ only in how a curve arrives, since a curve into a `stay` always ends at rest.

At the third, `flyaround`, **the camera circles the thing it looks at**. It keeps the height and the
distance it arrived with, and turns anticlockwise as seen from above. There are 11 such stops, and each
lasts for one full turn.

### Fading

Every stop has a darkness, from 0, clear, to 100, black. On arrival the picture begins to change
from this stop's darkness to the next one's, over a time the stop gives. All 20 briefings begin
and end in black. A fade to black lasts exactly as long as the way out of its stop, so the picture is
black as the camera arrives.

## What is on the screen

- **The picture**, with the fade over it.
- **Two black bars** over the fade, each 75 of the screen's 480 lines high.
- **The title**, in grey at the left of the upper bar. It is the mission's name, from the first line of the
  mission's `descr` file.
- **The words**, in smaller grey letters in the lower bar. A line breaks where the next word would pass
  98% of the screen's width. There is no limit to the number of lines.

Nothing of the cockpit is drawn: no map, no messages and no objectives.

The camera takes in about 60° from left to right, and never tilts to the side. It sees 700 m
far, if that is what one of its numbers stands for, which is a guess. The file can also ask for a zoom
and for night vision, and no briefing does.

## The voice and the words

A stop names a voice and a text, and either may be missing. There are 165 voices in the 20 briefings.
Every one is there, and none runs into the next by more than a twentieth of a second.

**The words show only if *Briefing text subtitles* is on** in the [options](../43-shell.md). If the
game's settings file has no line for it, they are off.

**Two lines of *The Epilogue* are spoken without words.** The game's English text has no entry for them.
The line before them stays up instead, and is there for some 17 seconds in all. A stop with *no* text
clears the words, but one whose text cannot be found leaves the old ones.

## The world meanwhile

- **Every unit but the hero is held still.** None has orders, radar or fire control.
- **The buildings are not.** Their guns and radar work as they do in play, and in one briefing the
  enemy's Teleport can be seen switched on.
- **The hero stands where he will begin.** In *Line of Fire* the camera looks right at him.
- **The clans' scripts wait**, so nobody plans, builds or sends messages until the briefing is over.
- **The sun moves.** The 98 seconds of *Line of Fire* carry the sky from half past one at night to about ten
  past four, which is why it opens in purple and ends in pale light.
- **There is no music**, except in *The Prologue*, which names a track of its own. The
  [sounds of the surroundings](../34-progression/sound.md) go on: the mission's background loop, and
  over it a bird or a frog every 10 to 19 seconds. They are very quiet in the tutorials.

## Against the recording

The rules above give the time of every event. *Line of Fire* runs like this, in seconds from its first
picture:

| seconds | what happens |
|---:|---|
| 0 | the title and the first words, over black |
| 3.7 | the picture comes up, over 3 s |
| 9.8 | a cut, at its darkest |
| 31.9 | a fade to black, over 2.1 s |
| 34.5 | the picture comes back, over 2 s |
| 36.5 | the camera comes to the hero; the third text |
| 65.0 | *Battle Mission:* |
| 89.3 | the last text |
| 95.4 | the last fade to black, over 2.1 s |
| 98.0 | the end |

In a recording all of it is there, in this order, and a little late: a tenth of a second at the first
cut and a third of a second near the end. The reason is that a stop is left on the first picture *after* its
time is up, and the next stop counts from that picture. That loses about 14 thousandths of a second at
each stop.

*Teleport*, the fourth mission, lasts 68.1 seconds by the same rules. Its five cuts are at their darkest
within a tenth of a second of the recording's. Two more missions were compared picture by picture, to see
where the curves go. In *Line of Fire* and *Teleport* the objectives came up less than half a second after
the computed end.

## The file

A briefing is a text file, `briefing.cfg`, in the mission's own folder. It can be read and changed in any
text editor. One stop looks like this:

```
object WayPoint0
    CameraX = 767.965        where the camera is
    CameraY = 164.519
    CameraZ = 118.899
    TargetX = 967.457        where it looks
    TargetY = 610.348
    TargetZ = 11.945
    EdgeType = "spline"      how it leaves
    WaitType = "continuous"  what it does here
    EdgeTime = 3.70
    ...
end
```

The places are the map's own coordinates, the same the mission's units and buildings are given in.
All 378 stops of the 20 briefings have all 24 lines.

| line | what it is |
|---|---|
| `CameraX`, `Y`, `Z` | where the camera is |
| `TargetX`, `Y`, `Z` | what it looks at |
| `EdgeType` | the way to the next stop: `linear`, `spline` or `jump` |
| `EdgeTime` | how long that way takes, in seconds |
| `WaitType` | what the camera does here: `continuous`, `stay` or `flyaround` |
| `WaitForTime`, `WaypointTime` | whether it waits here, and for how many seconds |
| `RotateTime` | the seconds one turn of a `flyaround` takes |
| `FadePercent`, `FadeTime` | the darkness here, and the seconds it takes to change to the next stop's |
| `ZoomOn`, `ZoomTime` | the zoom, which works as the fade does; off everywhere |
| `NightVisionOn` | night vision; off everywhere |
| `TextResID`, `SoundResID` | the words and the voice |
| `LoopIndex` | the stop to go to in place of the next; −1, for none, everywhere |

**Four more lines are read and never used**: `WaitForText`, `WaitForSound`, `WaitForClick` and
`NoisePercent`. So a briefing cannot be made to wait for a click or for the end of a voice.

A curved way must have a time and a `flyaround` a `RotateTime`, or the game refuses the file. A mission
whose file is refused starts without a briefing.

## Messages during a mission

Sixteen of the 20 missions have a second file, `messages.cfg`, with the messages that arrive during play. There
are 99 in all. Each has a number, a text and a voice.

**The mission's script asks for a message by its number.** The number is a name and not a place in the
list, so there can be gaps. The game itself asks for two, and only in the training campaign:

- **number 22**, when the player picks a building and its model comes under the cursor (*The Field Base*);
- **number 100**, when the machine the player takes over is a flyer (*The Constructor*).

The voices of messages wait for each other and play one at a time. A message that is asked for again is not
played again: the game says that it is in the history already. More about them is in
[34-progression](../34-progression/objectives.md).

## What isn't known

- What the game changes on the hero as the briefing starts and ends. It sets two marks and makes a call
  each time, and what those do was not read.
- What the first three numbers are that the briefing's view is created with, and whether the 3 and the 700
  that follow are its nearest and farthest distance, as they seem to be.
- Whether the birds and frogs can be heard under the voices. No recording was measured for them.
- What would switch on two text fields that are made with the mission. A field that is on could take a key
  during a briefing.
- What the four unused lines were meant to do. This version of the game cannot tell.
- Whether anything but the menus ever sets the kind of play. Nothing was found that does.
