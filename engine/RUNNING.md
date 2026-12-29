# Running the engine

This page has the flags, keys and options of the engine's program, `parkan`, grouped by what they are for.
[README.md](README.md#running-it) has the few that most people need, and [CONTROLS.md](../CONTROLS.md) has
every key for a player. The comment at the head of `crates/parkan/src/main.rs` lists the flags too, with a
few that are not here.

| you want to | look under |
|---|---|
| copy a command that works | [Commands to start from](#commands-to-start-from) |
| find a flag | [Flags](#flags): [the program](#the-program-and-its-window), [starting a mission](#starting-a-mission), [placing the hero](#placing-the-hero), [keys and mouse without hands](#keys-and-mouse-without-hands), [screenshots and headless runs](#screenshots-and-headless-runs), [command mode](#command-mode-flags), [the designer](#designer-flags), [the game's own way](#playing-it-the-games-own-way), [faults](#a-fault-on-purpose) |
| know what a screen or a key does | [Playing](#playing): [menus](#the-menus), [window](#window-and-fullscreen), [on foot](#on-foot), [weapons and targets](#weapons-targets-and-wingmen), [screens](#the-briefing-and-the-screens), [views](#the-zoom-and-the-outer-camera), [bots](#driving-a-bot), [buildings](#taking-buildings), [command mode](#command-mode), [the HQ](#the-hq-on-mission-04), [designer](#the-warbot-designer), [teleport](#the-main-teleport-on-mission-04), [saves](#saving-and-loading) |
| know why it stopped | [When something goes wrong](#when-something-goes-wrong) |

## Commands to start from

```
cd engine
cargo run --release -p parkan                                  # the main menu, and the missions from there
cargo run --release -p parkan -- --all-missions                # the same with every campaign and mission open
cargo run --release -p parkan -- --mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01   # one mission, in the hero's cockpit
cargo run --release -p parkan -- --fly                         # a debug camera instead
cargo run --release -p parkan -- --headless --ticks 180 --hold SCAN_W   # play 3 s holding W, no window
cargo run --release -p parkan -- --screenshot run.png --ticks 120 --hold SCAN_W --mouse 6,-8
cargo run --release -p parkan -- --hold SCAN_W,SCAN_LMOUSE --mouse 4,1 --trace   # the window, hands off
cargo run --release -p parkan -- --screenshot m1.png           # one frame to a PNG, no window
cargo run --release -p parkan -- --screenshot map.png --top-down --size 768x768
cargo run --release -p parkan -- --screenshot tank.png --look 705,885,24,734,906,10   # from X,Y,Z at TX,TY,TZ
cargo run --release -p parkan -- --screenshot menu.png --menu missions=1 --cursor 265,85   # a page of the menus
cargo run --release -p parkan -- --headless --log --level easy --ticks 36000   # what happens in ten minutes, on easy
cargo run --release -p parkan -- --version                     # what this build is called
```

The shorter examples further down give the flags alone. Put them after
`cargo run --release -p parkan --`.

## Flags

Three words come back in the tables:

- a **tick** is a sixtieth of a second: `--ticks 180` is three seconds of play;
- **NAME** is the end of a mission object's path, such as `sbunk01.dat`;
- **SCAN** is a key's scan name, such as `SCAN_W`. The names are those of `ui_other.man` and
  `addition.man`; Enter's is `SCAN_W_ENTER`.

### The program and its window

| flag | what it does |
|---|---|
| `--game DIR` | uses the game in that folder, and looks for no other ([where it looks otherwise](README.md#where-the-game-is-looked-for)) |
| `--choose-game` | asks for the game's folder again |
| `--fullscreen`, `--windowed` | open the window so for this one run |
| `--silent` | opens no sound device |
| `--version` | prints what this build is called |

### Starting a mission

With no mission named, and no flag that places its hero, the [menus](#the-menus) open.

| flag | what it does |
|---|---|
| `--mission PATH` | starts that mission, in the hero's cockpit. The window closes when the mission is left |
| `--all-missions` | opens the menus with every campaign and mission open |
| `--menu SCREEN` | opens the menus on one page: `--menu missions=1`, `--menu credits` |
| `--level easy`, `medium` or `hard`, or 0 to 2 | plays at that game level, in place of `[CS] GAME_LEVEL` in `Iron_3D.ini`. The clans' scripts take their `fDifficulty` from it, and the other clans' units their hit points |
| `--skip-briefing` | starts a campaign mission in the cockpit |
| `--load SLOT` | starts with the [save](#saving-and-loading) in that slot, 1 to 7: in the window, or with `--headless`, `--screenshot` or `--frames` |
| `--outcome won` | has the mission won from its start, to try what comes after |
| `--uptime HOURS` | has the machine on for that long as the mission starts; `--uptime 24` is a day. The effects' clock goes by it ([11](../docs/11-effects/evidence/running.md#the-clock-is-the-machines-uptime-in-a-single)), and every machine, gun and round adds up its steps on it. After a day the hero runs 5.6% faster ([24](../docs/24-motion/evidence/states.md#the-state-clock-is-a-single)) |
| `--fly` | flies a debug camera instead. W/A/S/D and Q/E fly, holding the right mouse button turns, and Shift flies faster |

### Placing the hero

These also start the hero aboard something, or in command of it. They take effect before `--ticks` play.

| flag | what it does |
|---|---|
| `--at X,Y,YAW` | stands the hero anywhere on the ground |
| `--at X,Y,YAW,Z` | the same, on the highest floor at or below Z |
| `--face NAME,DISTANCE` | stands the hero that far from the object, facing it |
| `--pod NAME` | starts the hero on the control pod of that building, which takes it |
| `--sight-level` | brings the hero's sight down to level as it is placed |
| `--drive PATH` | makes a unit of that design beside the hero, and boards it |
| `--hq` | takes and boards the mission's first HQ, and opens its command view |
| `--take NAME` | after `--hq`, takes over that unit of the player's |
| `--wingmen` | takes both of Mission 01's warbots as wingmen |

### Keys and mouse without hands

| flag | what it does |
|---|---|
| `--hold SCAN,…` | holds these keys down: while `--ticks` play, or in the window for as long as it is open |
| `--press N`, `--release N` | put the `--hold` keys down, and let them up, after N of the `--ticks` |
| `--tap TICK:SCAN,…` | presses a key at that tick of `--ticks` and lets it go two ticks on |
| `--mouse DX,DY` | moves the mouse by so many counts every tick |
| `--keys MS:KEY,…` | works the window without hands, by the milliseconds since it opened: the menus' keys (`2000:down`), a mission's key by its scan name (`MS:SCAN_F7`), or `MS:fullscreen` to switch the window |
| `--tilde` | opens the wingman menu, after `--ticks` |
| `--zoom` | presses Z after `--ticks` play and a quarter of a second more, for a screenshot |
| `--outer N` | presses C N times, half a second apart, after `--ticks` play |
| `--trace` | in the window, prints every second where the hero is, how far apart the frames were and how long each was at work ([How fast it runs](README.md#how-fast-it-runs)) |

Without a window `--hold`'s keys run the game's chords as the window's do: Enter's take and board, the
weapon keys, the target picks. A mission worked by `--hold`, `--mouse`, `--keys` or `--trace` goes on
while another window has the keyboard.

This takes the vacant warbot, boards it and drives it off:

```
--mission MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.02 --skip-briefing --headless --log --face 32_l_pl.dat,12 --tap 60:SCAN_W_ENTER --hold SCAN_W --press 120 --ticks 600
```

This draws one shot's beam under the sky of 65 s in:

```
--skip-briefing --face l_targ.dat,60 --hold SCAN_LMOUSE --press 3900 --release 3904 --ticks 3920 --screenshot beam.png
```

### Screenshots and headless runs

| flag | what it does |
|---|---|
| `--screenshot FILE` | draws one frame to a PNG, with no window |
| `--headless` | plays with no window and no picture. It prints a line a second, and where the hero got to |
| `--ticks N` | plays the hero for N ticks, at 60 a second, before the screenshot or with `--headless` |
| `--log` | with `--headless`, prints a line as each thing happens in place of the line a second |
| `--frames SECONDS` | plays for so long with no window and no sound, and prints how long the frames took ([How fast it runs](README.md#how-fast-it-runs)) |
| `--size WIDTHxHEIGHT` | the picture's size |
| `--look X,Y,Z,TX,TY,TZ` | draws from the point X,Y,Z, looking at TX,TY,TZ |
| `--top-down` | draws the map from above |
| `--cursor X,Y` | where the cursor stands on a page of the menus |
| `--briefing-at SECONDS` | draws the briefing that many seconds in: `--screenshot b.png --briefing-at 36.8` |
| `--objectives`, `--map` | draw the objectives screen, or the satellite map. A screenshot draws the cockpit without either unless one is given |
| `--help-screen PAGE` | draws the help screen on its page `mission`, `controls` or `history` |

With `--screenshot`, `--menu credits --ticks N` shows the credits N frames on.

What `--log` prints a line for: a unit made, lost or captured; a building changing hands or losing a
quarter of its life; a robot taking up another task; an objective changing state; the hero hurt or lost;
the mission's end. This plays *The Convoy*'s first raid out, with the hero in its bunker:

```
--mission MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.02 --skip-briefing --headless --log --level easy --pod sbunk02.dat --ticks 48000
```

### Command mode flags

| flag | what it does |
|---|---|
| `--page N` | draws [command mode](#command-mode) on that page |
| `--camera-yaw RAD` | turns its camera to that yaw, in radians |
| `--ghost X,Y` | draws the mine being placed there. `--ghost X,Y,ROW` places another building, by its Build row: 1 the warehouse's, to 6 the heavy tower's |
| `--build X,Y` | orders the first builder to build a mine there, before `--ticks` play |
| `--upgrade NAME` | orders the player's first builder, or one made beside the hero, to upgrade that building of the player's |
| `--capture` | gives every unit of the player's clan that may capture *Search and capture*, before `--ticks` play |

The first three flags draw command mode's screenshots after `--pod sbunk01.dat --ticks 400` on Mission 03. This
draws Mission 04's map with both buildings taken:

```
--mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.04 --skip-briefing --capture --ticks 3000 --map
```

### Designer flags

| flag | what it does |
|---|---|
| `--designer` | draws a screenshot with the [warbot designer](#the-warbot-designer) open on the first factory |
| `--design PART,…` | fits those parts in turn. Among them `accept`, `save` and `load` click those buttons, and `type=TEXT` types into the name field, `\r` for Enter |

A screenshot's saves stay in memory.

### Playing it the game's own way

The engine does some things its own way, for comfort. Each of these flags brings the game's way back. They
are explained under [Departures](STAND-INS.md#departures), with those that have no flag.

| flag | what it brings back |
|---|---|
| `--game-keys` | the game's keys alone: it leaves out both the player's own `keys.man` and the engine's second keys |
| `--stretch-hud` | the HUD stretched over a wide window |
| `--capture-idle` | a captured bot is left with no order. Otherwise it stands by until it is ordered |
| `--fire-below` | a building's guns fire on a target however far below them it stands |
| `--run-on` | a mission left for another window goes on |
| `--play-on` | a won mission stays in the player's hands under its panel |
| `--same-row` | the menus come back on the row of the mission just played |
| `--save-to-game` | designs are written to the game's own `units/`, and wins to the install's `MISSIONS/dispatcher.ini` |

### A fault on purpose

`--panic WHERE` breaks the program, to try what [the player then sees](#a-panic).

| WHERE | when it breaks |
|---|---|
| `start` | before there is a window |
| `frame` | as a frame is drawn |
| `thread` | on another thread |
| `frame-callback`, `thread-callback` | the same two, where Rust stops the program on the spot, as in the calls the system makes on macOS |
| `device` | takes the graphics card away |

## Playing

### The menus

A mission started from the menus comes back to them ([43-shell.md](../docs/43-shell.md)). The level, the
volumes and the CD's switch set there are kept in the player's own `Iron_3D.ini`, and the volumes hold for
a mission from the command line too. Each mission won is kept beside it as it is won, in
`MISSIONS/dispatcher.ini`, and opens the next ones.

This starts *Line of Fire*, skips its briefing and comes back:

```
--trace --menu missions=0 --keys 2000:down,2100:enter,6000:escape,7000:escape
```

### Window and fullscreen

Alt+Enter goes between a window and fullscreen anywhere, and so do F11 on Windows and Linux and Ctrl+Cmd+F
on a Mac. Which it was is kept in the player's own `Iron_3D.ini`, under the game's `WINDOW_MODE`. The
window's size is kept beside it; the first time, the window is as large as leaves its monitor some room.

The *Video options* set the same, the window's size, the water's reflections and the briefings' subtitles
([43-shell.md](../docs/43-shell.md#the-video-options)).

- **In a window** a click grabs the mouse.
- **In fullscreen** the mouse is taken without a click, and its cursor cannot leave the screen. Cmd or the
  Windows key lets it go.
- **Cmd** frees the cursor and lets every key up too. So a macOS shortcut such as Cmd-Shift-4, which takes
  the keyboard without the window losing focus, leaves nothing held.
- **Leaving the window** lets every key up, as the game does. The mission stands still until you come back,
  unless `--run-on` is given.

The HUD keeps its layout's shape on a wide window, with its panels on the window's corners.

### On foot

In the cockpit the hero's own `hero.tbl` drives it.

| key | what it does |
|---|---|
| W, S | walk forward and back |
| A, D | strafe |
| Q | walks straight on, and off again, without a key held. This key is the engine's own. Any strafe or a walk back ends it |
| the mouse | turns the hull and tilts the turret |
| Shift with the mouse | looks around while the guns hold their aim. Letting Shift go, or leaving the window, centres the view again |
| Escape | opens the game menu, which lets the mouse go |

[CONTROLS.md](../CONTROLS.md) has the rest. The tests hold it to the install's files and to
`parkan_world::keys`, the commands the engine answers. The player's own keys are `keys.man` in their own
folder, which the menus' *Customize controls* writes; it goes over the install's.

### Weapons, targets and wingmen

| key | what it does |
|---|---|
| 1 to 4 | select guns |
| the left button | fires |
| Tab | targets the next unit listed |
| E | targets the next or nearest enemy |
| T | targets a friend |
| the right button | targets what the view points at |
| Enter | captures a neutral unit within 20 m, or boards a large bot of the player's clan |
| the tilde | opens the wingman menu, over the lines the wingmen show at the top left |
| G, H | switch the repair system and the camouflage |
| N | switches the infrared the world is drawn through |
| Y | steps the auto-driver |

The picks are the game's own chords, from `ui_other.man`. A selected plasma rifle or missile launcher
closes its lock's corners on the target, and beeps as it locks.

| to draw | flags |
|---|---|
| the missiles half locked | `--face l_targ.dat,60 --hold SCAN_W_4 --ticks 150` |
| the wingman menu, with both of Mission 01's warbots taken | `--wingmen --ticks 90 --tilde` |

### The briefing and the screens

A campaign mission opens on its briefing, and Esc skips it. The objectives screen then shows for 7 s.

| key | what it does |
|---|---|
| F12 | opens and closes the objectives screen |
| F1 | opens the help screen over the paused world: the mission's tips, the keys and every message so far |
| F2 | hides the message box, or shows it again |
| M | opens the satellite map |
| ] and [ | change the map's opacity |

### The zoom and the outer camera

Z zooms the view of the unit the player drives to a field of 0.2, in eleven updates, and slows the mouse to
half. Z again widens it back. C steps the outer camera round the unit and back into the cockpit.

| to draw | flags |
|---|---|
| a target zoomed in on | `--skip-briefing --face m_targ.dat,150 --ticks 30 --zoom` |
| Mission 01's hero from the right far place | `--skip-briefing --ticks 60 --outer 2` |

### Driving a bot

Enter boards a large bot of the player's clan the hero has targeted within 20 m, and Esc gets out.
`--drive 'UNITS\bld_unit_-2147483647.dat'` starts aboard one.

Aboard a bot, or taking one over from command mode, the mouse turns its turret, and the hull comes round
under it at up to 0.7 of its yaw rate.

| key | what it does |
|---|---|
| keypad 5 or X | switches the turret lock off and on |
| `,` and `.` | spin the hull, with the lock off |
| R and F | climb and sink a flyer; nothing else does |

Every machine's top speed and turn rate come from its fitted engine, its load and the life left in its
body, worked out again each tick. Mission 03's transport runs at 24 m/s, and a unit shot to half its body's
hit points runs at half speed.

### Taking buildings

Standing on a building's control pod captures it: `--pod lplant01.dat` on Mission 02. What the pod then
opens depends on the building.

| building | what its pod opens | to see it |
|---|---|---|
| a bunker | [command mode](#command-mode) | `--pod sbunk01.dat --ticks 400` on Mission 03 |
| a factory | the factory's screen, and from its warbot constructor button [the designer](#the-warbot-designer) | `--designer` |
| a research centre | its research screen, once the centre is the player's | `--pod einst01.dat --ticks 400` on Mission 04 |
| a tower | its guns; Esc gives them back | `--mission MISSIONS/CAMPAIGN/CAMPAIGN.02/Mission.04 --skip-briefing --pod mtow02.dat --ticks 600` |

On the research screen a row's button orders or cancels its research, the batch button orders every row,
the arrows scroll, and exit or Esc closes it. Command mode's page 4 shows the same screen.

### Command mode

Taking a bunker's pod opens it.

| key or mouse | what it does |
|---|---|
| the arrows, PageUp and PageDown | move the camera |
| the cursor at a screen edge | turns the camera |
| Z | zooms |
| the icon column | opens the unit and building pages |
| a click | selects and orders, in the world or on the map (M) |
| a drag | bands units |
| the right button | undoes |
| Esc | peels back the map and the page before leaving |

### The HQ on Mission 04

Enter by the HQ takes and boards it, and Enter aboard opens its command view. The camera rides with the HQ:
the cursor at an edge swings it round, Z zooms, and the arrows do nothing. Esc steps back to the HQ's
cockpit, and again to the hero on foot.

This opens the view on page 1:

```
--mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.04 --skip-briefing --hq --ticks 120 --page 1
```

With `--hq`, `--take tut4_f1.dat --hold SCAN_W --ticks 360` flies the helicopter up the valley's west slope.

### The warbot designer

On a factory's screen the warbot constructor button opens it.

- **To fit a part**, double click its source row, or its preview. A double click on a destination row takes
  a chassis, turret or gun out.
- **The tabs** page through the slots. A chassis turns the panels to Turrets, and a turret to Weapons. On
  the tabs they stay on, a fit steps the destination to the next slot, so the guns, the armour, the systems
  and the clips fill one after the other.
- **Accept** hands the design to the factory. Exit or Esc closes the designer.
- **Save** opens the name field. Type a name and press Enter, or click the field, and the design is written
  to `units/<name>.dat` in the [player's own folder](README.md#where-your-own-files-go), never into the
  install unless `--save-to-game` is given. Esc drops the field.
- **Load** lists the saved designs the factory can build, from the game's `units/` and the player's folder,
  four rows at a time. A click on one fits its parts again.

Once the mission is won or lost the designer takes neither the mouse nor Esc.

### The Main Teleport on Mission 04

Once the hero has taken the Main Teleport at its pod (`--pod mtp_m_n1.dat`), walking under its arc drops the
hero into the chamber below, and walking up the chamber to its field wins. This draws the field under the
won panel:

```
--mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.04 --skip-briefing --at 1172.2,1245.6,-2.434,80 --outcome won --screenshot won.png
```

### Saving and loading

| key | what it does |
|---|---|
| F7, or K | saves the game where it stands; the message box says *"Game saved..."* |
| F8, or O | loads that save, from any mission and over the *MISSION FAILED* panel too. The hero comes back on foot, or aboard the bot the save was made aboard |
| L, after a loss | leads to the menus' *Load game* |

The game menu's *Save game* has six slots more. Click one to select it, again to type its name, and then
*Save* or Enter. The menus' *Load game* lists all seven, and the game menu's *Load game* leads there.

- The training campaign is not saved, as the game's is not.
- The saves are the engine's own ([17](../docs/17-saves/evidence.md#the-engines-own-saves)): `SAVE/slot1.sav` to
  `slot7.sav` in the [player's own folder](README.md#where-your-own-files-go). One made by another version
  of the engine is not loaded.
- With `--headless` or `--screenshot`, F7 and F8 keep to the run's memory.

## When something goes wrong

### The log

A run with a window leaves `openparkan.log` in the [player's own folder](README.md#where-your-own-files-go),
and the run before's beside it as `openparkan.previous.log`. In it are:

- at its head, the build, the system, the command line, where the game was found, the graphics card with its
  driver and what it is reached through, and the window's size and whether it is fullscreen;
- then each mission as it starts, and how it stood when it was left;
- and every fault, with the seconds since the start.

The player's home folder is written as `~`, for the log is there to be shown to others. A fault that comes
again and again is one line and a count, and a log of a mebibyte takes no more. If the log cannot be written,
the run goes without. A run with `--headless`, `--screenshot` or `--frames` has its terminal, and leaves the
log alone.

### A panic

A panic writes its message, its place and a backtrace to the log. Then a dialog tells the player what
happened and where the log is, and offers to show it.

- **On the main thread** it ends the program first, so that the window is gone from under the dialog.
- **On another thread**, the sound's for instance, the dialog is the main thread's to open and the game goes
  on, out of fullscreen while the dialog is up.

The dialog is for a player alone. A run in a terminal has printed it, and one that flags work (`--keys`,
`--hold`, `--ticks`, `--trace` and their like) has nobody to read it. [`--panic`](#a-fault-on-purpose) tries
all this.

### Faults the game goes on after

What goes wrong and leaves the game to be played is said in the menus, in a box under the rows of whatever
page is open, until the next mission is started (`engine/crates/parkan/src/notice.rs`):

- a mission or a save that will not load;
- no sound;
- a player's folder that takes no files;
- no graphics card but the processor;
- an archive or a key table that the game's folder lacks or has cut short (`gamedir::damage`). A mission
  starts without many of these and says nothing.

A mission with no script, no messages or no HUD does not start, since it could not be played to an end. A
panic while one loads comes back to the menus as an error does. Menus with no art or no font end the
program, with a dialog that names the file and says that Steam and GOG Galaxy can check and repair the
game's.

### The graphics

What wgpu would panic over is logged, and the frame is the poorer. Two things end the program with words: a
card that is lost or out of memory, and a window that gives no frame for ten seconds while it is in sight
and has the keyboard. `--panic device` takes the card away to try it. With no card that will do, or no
screen, the dialog says what the program needs.

### The names in a backtrace

The packages keep the names of the program's functions for that backtrace, which is worthless without them.

| package | where the names are |
|---|---|
| macOS and Linux | in the program: 0.7 MB of the download, without line numbers |
| Windows | in `parkan.pdb` beside it, with line numbers, since some names are missing there without them |

The lines are left out elsewhere because they would double the download. The panic's own place has one, and
the log has the build.

### For whoever writes the code

Code that reports a fault uses `parkan_formats::fault!` in `eprintln!`'s place, which prints the line and
logs it. `parkan_formats::note!` logs alone. What the libraries under the program warn of through the `log`
crate is logged too, wgpu's reasons for passing over a graphics driver among it.

Code that writes a file asks `parkan_formats::userdir::resolve` for its place in the player's own folder, with
the install path it would read the game's own at.
