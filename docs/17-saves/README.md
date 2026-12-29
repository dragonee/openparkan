# Saved games

A saved game holds a mission as it stood at one moment: every unit, building and tree, every
round in the air, the goals, and what each clan's AI had in mind. The game keeps up to seven of
them in its `SAVE` folder. openparkan has saves of its own and does not read the game's.

The proof behind this page is in [evidence.md](evidence.md), under the same headings, with the
layout of every record. [references.toml](references.toml) lists the places in the game's code,
and [history.md](history.md) has the questions that were closed and the readings that turned out
wrong.

## The seven slots

| file | written by | loaded by |
|---|---|---|
| `slot1.sav` to `slot6.sav` | the save page of the [game menu](../39-boarding/README.md#saving) | the menus' *Load game* screen |
| `slot7.sav` | the quick save, F7 | F8, or the seventh row of the *Load game* screen |
| `saveslots.cfg` | the game, each time it opens the list | the save page and the *Load game* screen |

**A quick save is a save like the others.** Nothing in the file says that it is one. The only
difference is the moment: F7 saves in the middle of play, and the save page while the menu holds
the game still.

**Nothing can be saved in the training campaign or in a network game.**

**`saveslots.cfg` is the list of slots**, in plain text. For each slot it has the name the player
gave it, the file it is in, and whether it is empty:

```
OBJECT slot1
	name		=	"emptyfde"
	filename		=	"slot1.sav"
	empty		=	FALSE
END
```

A slot that was never used is called `empty`. The game does not clear that before you type, so a
new save's name tends to begin with it, as this one does. A name can have up to 16 characters.

## How a save is put together

A save is a row of sections in a fixed order, with nothing between them to mark where one ends.
Each has a fixed length, or says how long it is or how many entries it has, with
[one exception](#reading-a-save-yourself).

| | section | what is in it |
|---:|---|---|
| 1 | the header | the letters `SLOT`, a version (always 1), the difficulty (0 easy, 1 medium, 2 hard) and the mission's folder |
| 2 | the world | every object in the mission, and the game's clock |
| 3 | the goals | each one's text, whether it is open, complete or failed, and whether the mission can be won without it |
| 4 | the clans' units | for each clan, how many units it has named so far, and the units that hold its CPUs |
| 5 | the ore | the mission's lodes |
| 6 | the designs | the recent projects of the [factory's](../36-factory/) screen, each written out part by part as in an [assembly file](../07-objects/files.md#how-a-unit-is-written-down) |
| 7 | the hero's bot | the bot the hero is driving, if he boarded it from foot |
| 8 | the clans' AI | for each clan, what its script remembers |

The six saves examined are between 20 and 106 KB.

**A good part of the bytes means nothing.** The game copies its own memory into the file as it
stands. A name sits in a field of fixed length, and whatever was in the rest of the field before
is saved with it.

## The objects in the world

There is one record for each object. An object that is attached to another comes after it.

| kind | what is kept besides its place |
|---|---|
| units and creatures | everything in [the next section](#what-each-object-keeps) |
| buildings | the same |
| rounds in flight | their movement, their pieces and their seekers |
| trees, stones and other scenery | the damage they have taken |
| the landscape | only the name of its file |
| the sky | [the hour](../10-sky/day.md#the-skys-clock), so a load puts the sun back where it was |
| a clan's [research tree](../16-research/) | what has been researched, and how far each item has got |

**Each record names the model it is drawn with**: an archive, such as `objects.rlb`, and an entry
in it. That is not the name the mission uses. A mission places a generator as `gener01.dat`, and
the save calls it `fr_l_gener`, which is that design's main part.

**A unit or a building also has its list of parts.** For each part it gives the entry in the
archive, a number of the part's own, the number of the part it hangs from, and the place where it
is attached. A clip hangs from its gun, for example. So a save holds each machine with the parts
it has at that moment.

**A destroyed unit is not saved.** The shell of a destroyed building is.

## What each object keeps

Anything with a model keeps these:

- **Where it is**: its position, which way it faces, and its scale.
- **How it moves**: its speed, its spin, and the commands it was following.
- **Its damage**: the hit points left on each piece that is not at its full. A piece that is not
  listed is whole.
- **Its devices**: for every turret, gun, battery, shield and so on, the state it is in, such as
  switched on or off, and how much of the [power](../23-economy/power.md) it asked for it is
  getting. A gun adds the rounds left and the charge in its capacitor, and a shield a figure for
  each of its sectors.
- **How full its batteries are**, all together.
- **Whose it is.**

A unit or a building has more:

- **the name it is shown by**, such as *LFW-7 Warrior*;
- **its number and its type**;
- **its [orders](../31-packages/orders.md)**, each with its target, exactly as they were given;
- **its ore**: the most it can hold, and what it holds now;
- **a few settings of the part of the game that steers it**.

Trees and stones do not stand quite where the mission file puts them. They are up to 5.7 m off,
and 30 of the 37 examined are tipped. The likely reason is that they settle onto the ground, but
that is a guess.

## The clans and the mission

**The number of units named** is what the next unit's [name](../35-hud/target-panel.md#name-and-status)
is counted from. It is saved so that the numbers carry on after a load.

**The list of CPUs** has one place for each [CPU](../23-economy/ore.md#how-many-bots-a-clan-can-have)
the clan has. It holds the number of the unit that has the CPU, or −1. The evidence calls a CPU a
*mind*.

**What a clan's AI remembers** is short:

- every variable of its script, 231 of them;
- the clan's own clock, in seconds;
- the units its script has set aside;
- each building it wants to capture back.

It does not hold the rest of the AI's plans. Those are
[made anew after a load](../15-behaviour/functions.md#after-a-load).

**A lode** is saved with its place, its amount and whether it has been found.

## What a load brings back

**A load is a mission started in the usual way, with a save laid over it.** The game reads the
mission's folder from the save's header, loads the mission from its own files, and then opens the
save again and puts everything in it in place.

F8 does the same with slot 7. It ends the game that is running and starts another, without going
through the menus.

**The clocks go back too**: the sky's, and the one a clan's script times its events by. So an
attack due four minutes from the save is still four minutes away after a load, however long you had
played on.

Some things do not come back as they were:

- **What you were looking at.** A save made in a bot that you had boarded from foot loads in its
  cockpit. Any other loads on foot, one made in a bunker's command view, by telepresence or on a
  building's screen among them. Recordings show a load in a cockpit, and one on foot from a
  bunker's command view.
- **How far each unit had got with its orders.** Every unit is given its orders again from the
  beginning.
- **Three things a builder or a building was doing.** A building being put up, the
  [construction sphere](../32-builder/README.md#the-construction-sphere) round a site, and an upgrade are
  not ordered again.

**A missing file should end the game with a system error**, since the game does not check that the
file opened. This follows from the code and has not been seen. Both ways to load look for the file
first, so it takes a changed `saveslots.cfg`, or a file deleted at just the wrong moment.

## Reading a save yourself

openparkan's tools can take the game's saves apart:

```
uv run openparkan saves             # each save: its mission, difficulty, goals and objects
uv run openparkan saves --members   # and every archive entry it names
```

From Python, `openparkan.save.read(path, game)` gives the whole file as objects.

To write a reader of your own, it helps to know this:

- **You need the mission as well.** The length of each clan's list of CPUs is not in the save. It
  is in the mission's `data.tma`. The world can be read without it, and nothing after the world
  can.
- **Records start anywhere.** They follow parts of any length, so they do not fall on every fourth
  byte. A search for the 42 objects that stand where the mission placed them finds only 10 if it
  steps by four.
- **Stop at the end of a name.** The bytes after it in the field are leftovers.
- **Ignore anything that looks like a pointer.** Objects refer to each other by number.
- **Comparing two saves byte by byte tells you little.** Two saves of the same mission differ
  mostly in leftovers.

## The engine's own saves

openparkan neither loads the game's saves nor writes them. Its own have the same file names, and
stand in a `SAVE` folder in the player's own data folder. It never puts one in the game's.

| in the file | |
|---|---|
| a mark and a version | the letters `OPARKSAV`, and a number |
| a short description | the mission, the difficulty, the slot's name, when it was saved and by which program, and a fingerprint of the game files it was made with |
| the state | everything the mission holds in play, compressed |
| a check | a fingerprint of all the rest |

There is no list of slots. What a slot is called and which mission it holds is read from its file.

**What is left out**:

- whatever the game's own files have, such as models, textures and sounds. The mission is loaded
  from them first;
- whatever can be worked out from the rest;
- your settings. The controls, the mouse and the video options are the ones you have now;
- the screens and menus. As in the game, a load puts you in the bot you had boarded from foot, or
  else on foot. The help screen's list of past messages is kept.

**Every unit goes on with what it was doing**, a half-finished building or upgrade included. That
is better than what the game does, and so it is a
[difference kept on purpose](../../engine/STAND-INS.md#departures).

**Played on from a save, a mission goes just as it would have gone.** Tests save each of 21
missions a minute and a half in, load it, and play both on with the same keys. A minute later
nothing differs.
The one exception is the clans' AI, which is made anew, as it is in the game.

**A save is refused, and the reason given**, when it comes from another version of the format or
another program, when it is damaged, when it is one of the game's own, or when it was made with
other game files. What you were playing goes on.

**The old save is safe until the new one is written.** The new file is finished beside it, and only
then takes its place.

A save made two minutes into a mission is 90 to 550 KB. On an M5 Pro it takes 7 to 29 thousandths
of a second to write, which is a frame or two, and 70 to 420 to load.

## What isn't known

- What some of the numbers saved for a device mean. Their length is known.
- Why trees and stones are saved a little away from where the mission puts them. That they settle
  onto the ground is a guess.
- Whether a real quick save holds anything unexpected. The game's code writes it as any other, but
  the installation examined has no `slot7.sav` to look at.
- Why one builder was saved holding −540 ore.
- What the game does on screen when a save's file is missing. The crash is worked out from the code.
