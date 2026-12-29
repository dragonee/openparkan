# The menus

What the game shows before and between missions: the main menu and the pages
under it, the wipe to black, and the loading screen. Every page is laid out on a
screen of 640 × 480 and stretched to yours.

`iron3d.dll` calls it the *shell* (`createShell`, `getIShell`). How the executable runs the
shell and the game by turns, and where a mission comes back to, is in
[34-progression](34-progression/evidence/objectives.md#after-the-outcome).

**Every claim is tagged**: *measured* is re-derived by `openparkan verify`
(`check_shell`), *read* comes from the disassembly at the address given (all
`iron3d.dll`), *derived* follows from those, and *seen* is the recording
`Let's Play … Part 1 [9_rcJkRzgZQ].webm`, whose first two minutes are the menus
at 1920 × 1440 and which comes back to them at 5:15. What openparkan does differently
is said with each page, and [near the end](#what-the-engine-does) where it belongs to none.

## The pages

| page | what it is for |
|---|---|
| *Main menu* | the way to the rest |
| *Start* | the way to the campaigns and the single missions |
| *Campaigns*, and a campaign's missions | [picking a mission](#which-missions-are-open) |
| *Load game* | [the saves](#load-game) |
| *Options* | the way to the pages of settings after it |
| *Video options* | [the picture](#the-video-options) |
| *Audio options* | [the two volumes and the CD](#the-audio-options) |
| *Customize controls* | [which key does what](#customize-controls) |
| *Credits* | [the credits, scrolled](#what-credits-scrolls) |
| *Are you sure you want to quit?* | leaving |

The six campaigns are *TARA. THE HOME BASE*, *TRICKY TELLUS*, *THE ALARI GORGE*, *THE FLAME OF
LOGY*, *THE LABYRINTHS OF TIMANGO* and *THE BLACK TOWER OF LAKS*, with 4, 4, 4, 4, 2
and 2 missions. The lists' rows are the directories'
([34-progression](34-progression/evidence/objectives.md#missionsdispatcherini-and-how-the-lists-are-built)).
A list's frame has room for six, so no list of missions scrolls.

## Which missions are open

Status: *read*.

A campaign opens once every mission of the one before it is won, a mission once
the one before it is, and the single missions always are; what is shut is
greyed out
([34-progression](34-progression/evidence/objectives.md#missionsdispatcherini-and-how-the-lists-are-built)).
The wins are kept in `MISSIONS/dispatcher.ini`.

**openparkan keeps them in the player's own folder**, under the same name and
the same keys, and does not read the install's (a departure). This install's
has all 20 campaign missions won already, and an install need not be writable.
`--save-to-game` uses the install's. `[COMMON] ALL_AVAILABLE=1` in whichever
file it is opens everything, and so does `--all-missions` without it.

## Load game

Status: *read*.

The page lists the seven slots of the save index, each by its `name`, and greys out one that is
`empty` ([17-saves](17-saves/evidence.md#loading)). It is the one shipped list longer than its
frame, and scrolls by one.

It is the page the main menu's third row opens (`0x10012ce0`), and the game's exit code 3
([34-progression](34-progression/evidence/objectives.md#after-the-outcome)): the
campaigns' frame, x 42 to 488 and y 42 to 269, with the same list in it, titled
string 6116, over `load_game`'s background, `Pl00` (`ui/shell_ctrls.cfg`).

**openparkan's rows have the mission's name after the save's** (a departure), for a
save's is letters and digits alone, sixteen at most. A save that is refused
([17-saves](17-saves/evidence.md#the-engines-own-saves)) comes back to this page, with
the reason in the box the engine says such things in; one whose head cannot be
read has the reason for its row.

## The audio options

Status: *read* and *seen*.

- **A volume is per cent.** `SFX_VOLUME` and `CD_VOLUME` are read as whole
  numbers and divided by 100 (`0x1005ba73`), and written back times 100
  (`0x10001988`).
- **An arrow held moves it by 1 every `volume_scroll_interval`**, 0.1 s, a
  click at each step (`0x10018d20`–`0x10018f29`), and each step is heard at
  once (`0x10001a32`–`0x10001a83`).
- **OK keeps** the two volumes and `PLAY_CD_MUSIC` in the ini; **Cancel puts
  back** what was heard before.
- **With neither volume in the ini** the sounds stay at the mixer's own level
  and the CD goes to a quarter of it (`0x1005b98f`).

## The video options

The game's page has eight rows, and its OK writes all of them to the ini
([22-settings.md](22-settings.md#iron_3dini-and-dispatcherini--the-players-not-the-games)).
In openparkan:

| row | key | in the engine |
|---|---|---|
| the adapter | `CURRENT_D3DCARD` | grey: the one drawn with |
| the size | `DISPLAY_WIDTH`, `DISPLAY_HEIGHT` | the window's, by its arrows, through the common sizes its monitor has room for; it says the pixels drawn. Grey in fullscreen, whose size is the monitor's |
| *Render quality* | `RENDER_QUALITY` | grey |
| *Water reflections* | `REFLECTIONS` | on: water shows the world above it. Off: it is drawn with its own material, as the ground is, which is what the game does with the setting off ([03-terrain](03-terrain/evidence/water.md#how-a-water-face-draws)) |
| *EMBM* | `EMBM` | on: the reflection is a small picture shown through the bump map. Off: the world is drawn upside down under the liquid at the screen's own size, as both recordings have it, and lava is much brighter ([03-terrain](03-terrain/evidence/water.md#both-modes-drawn-beside-the-recordings)). Grey while the reflections are off |
| *Emboss bump mapping* | `EMBOSS_BUMP` | grey |
| *Hardware cursor* | `FORCE_SOFTWARE_CURSOR` | grey: the game's cursor is always drawn by the engine |
| *Briefing text subtitles* | `SUBTITLES` | the briefing's text under its picture |
| ***Fullscreen (Alt+Enter)*** | `WINDOW_MODE` | the engine's own row, under the game's eight, whose places it leaves as they are; the icons go down by one |

- **A change is seen at once**, the window's at least: the reflections and the
  subtitles are a mission's, and no mission is up under the menus.
- **OK keeps** them in the player's own `Iron_3D.ini`; **Cancel and Esc put
  back** the window there was. Alt+Enter is kept as it is pressed, and Cancel
  leaves it.
- **The three switches, where the player has not set them,** are as the install's ini has
  them.
- **When the ini has no line for a switch**, the game reads it as 0, so the reflections, *EMBM*
  and the subtitles are each off without theirs
  ([03-terrain](03-terrain/evidence/water.md#which-mode-a-machine-runs),
  [21-briefing](21-briefing/evidence.md#when-it-runs)). openparkan has *EMBM* off too, but the
  reflections and the subtitles on (the subtitles are M10 in
  [STAND-INS.md](../engine/STAND-INS.md)).

## Customize controls

Status: *read*. No recording opens the page.

The page lists commands with the key each has. Pick a row, and the next key pressed is that
command's.

- **There are four sets of commands**, each from its own file: `ui_hero.man`,
  `ui_bots.man`, `ui_hq.man` and `ui_other.man` (`0x10004310`). Four icons at the
  title's right end pick one: *Human*, *Warbots*, *HQ-mode* and *Miscellaneous*.
- **Picking a row waits for its key** (`0x10020ca0`): the row flashes, and the
  next key, mouse button or joystick's button is the command's (`0x10004f40`,
  `0x10004e80`, `0x10004ee0`). Pause and the Windows keys are passed over (the
  list at `0x100e44bc`). The mouse's and the joystick's axes cannot be changed,
  and are in a dark green, `0xff32aa32`.
- **A key that two commands have** makes both red, `0xffeb3232`, and turns their
  sets' icons to `_alert` (`0x10020e80`, `0x100210f0`). The sets that share a key
  are asked together: the hero's with the rest, the warbots' with the rest, the
  command view's with the rest, and not the hero's with the warbots'.
- **OK is refused while two commands have the same key** (`0x10021519`,
  `0x10004231`). Otherwise it writes the four files, and `addition.man`,
  `hero.man`, `table_1.man` and `table_2.man` after them (`0x10004310`), which
  the next mission is played by ([14-controls](14-controls/evidence.md#three-schemes)).
- **The other icons under the list** are Cancel and `setdef_button`, 6229
  *Restore defaults*, which are the four `_d` files (`0x10004c1f`–`0x10004d55`).

### How it is laid out

The page (`0x10003c30`, background `Opts`) is a list in the rectangle (42, 42)
to (590, 275): a title, six rows and the icons, spaced as the mission lists'
are (*derived*).

- **The sets' icons** (`0x1001e8d0`) are `hero_btn`, `grbot_btn`, `flybot_btn` and
  `othbot_btn` from the left, the last 92 in from the edge and 34 to each, with strings 6230
  to 6233, the four names above, for their tooltips.
- **A row** (`0x1001f650`) is a lamp at either end, split at 65% of its width by
  a stub on each side of the line. The command is at the left, in
  `Command.dsc`'s words, and its key right of the split, in `ScanCode.dsc`'s,
  both from 2 in. With no key it is 6101, *< empty >*.

### openparkan's page

What the player changes is kept in `keys.man` in their own folder
([14-controls](14-controls/evidence.md#the-keys-the-engine-has)). It is another page in this:

- **a command has its key on foot and aboard alike**, so the walk is in two
  sets and changing it in one changes it in the other;
- **a key is one command's**: it is taken from what had it, which is red and
  its set with it only if that leaves it none, and OK is never refused;
- **Restore defaults** gives the engine's list
  ([14-controls](14-controls/evidence.md#the-keys-the-engine-has)), or the keys as they
  were last made in the game;
- the mouse's movement is not listed, and the engine's own commands are;
- the commands the engine does not answer are not listed;
- **a line under the icons** says what is waited for, whose a key was, the
  name of the icon under the cursor and otherwise the set's;
- a left or right arrow turns the sets, and the wheel scrolls.

## What *Credits* scrolls

Status: *read*, *measured* and *seen*.

The credits climb from the foot of the page to its head and fade at both ends. When the last row
has come in, the page closes by itself. Esc, the space bar or a click leave at any time
(`0x10010530`, `0x10010590`), and each opening starts at the top. In openparkan Enter leaves it as
well, since its menus have Enter and the space bar as one key.

**The text is `DATA/credits.txt`**: 253 lines of plain text with tags in it.

| tag | what it does |
|---|---|
| `<<interleave=125>>`, `<<align=center>>` | the line spacing and the alignment; each stands once, at the head |
| `<<color=r,g,b>>` | a colour, until `<</color>>` |
| `<<br>>` | ends a line, and nothing else does |

The text is green, (0, 255, 0), its title yellow and its headings white, and 28 empty lines come
before the title.

**The page** (*read* 2026-12-24: made at `0x10010650`, stepped at `0x10010d60`, drawn at
`0x10010c30`). On the 640 × 480 page the text has (42, 20) to (589, 460) (`0x10010c54`–`0x10010ca2`), in
`MENU_FONT`. Its backdrop is the four `Crdt` pages. Over the text go two strips of the same picture,
`Crdt_uu` over the top 120 rows and `Crdt_dd` over the bottom 120, whose alpha is what fades a line in at
the foot and out at the head. Each is a page of 256 with the left part of its strip in its upper half and
the right in its lower. The cursor is not shown.

**Cutting the text** (`0x100933c0`, its pieces cut by `0x10092af0` and its tags answered by `0x10092d50`):

- the end of a line of the file counts for nothing; a row ends at `<<br>>`, or before a word that would take
  it past 0.98 of the page's width. Spaces do not start a row;
- a row starts with the colour, the place and the interleave in force. A tag that opens inside it changes
  that row, and one that closes counts from the next row on;
- with no tag a row is white, at the left, and 100;
- a row's height is the font's times its interleave ÷ 100, cut to a whole number.

**The climb** (`0x1006bc70`). The text goes up one pixel of the screen in a frame that comes more than
`credits_scroll_interval`, 0.02 s, after the last that moved it. At 60 frames a second that is every other
frame, so 30 pixels a second whatever the screen's height.

**How it ends** (`0x1006bd20`). The page closes back to the main menu as soon as the first row
shown and the count of rows shown come to the count of all, which is as the last row comes in at the foot.
This install's text makes 243 rows, and on a screen 480 high they take
113 s in openparkan.

***Seen*** in "Let's Play - Parkan: Iron Strategy, Part 10 "The Last Gate" (Final)" (hR6FlNr1H38), 21:28.2 to
21:30.4:

- The page has a backdrop of its own and none of the menu's rows.
- The text starts at the page's top, so the empty lines put the title half way down as it opens.
- The whole climbs from the first moment, and a line fades in at the foot of the page.
- It climbs about 47 pixels a second on a picture 2160 high, which is 31 on one of 1440.

The player leaves after two seconds, so the end is not seen.

## The wipe

Status: *read*, *measured* and *seen*.

The screen goes to black and comes out of it on a grid of eight by eight cells
(`0x1005bdf0`–`0x1005c2fe`). It runs when a mission is started or the game is left
(`0x10008e90`), and when the shell opens, after a mission too. The cursor stays lit over it.

- **The cells** are painted into a 32 × 32 texture with 4 bits of alpha, which
  is stretched over the whole screen: each cell is flat but for a soft edge a
  texel, 20 × 15 units, wide.
- **Sixteen records** of eleven words at `0x101044e8` say how: eight starts —
  the bottom, the top, the left, the right and the four corners — out of black,
  and the same eight into it. A cell takes 15 steps, and each row and column
  starts 2 steps after the one before it, so a wipe from a corner is 45 steps
  and one from a side 29 or 31.
- **A step** is taken on the first frame more than 0.025 s after the last one.
  *Seen*: the recording's takes one every other frame at 60 a second, 33 ms,
  for a second and a half in all.
- **The start is `rand()`'s** low three bits as the main menu first opens
  (`0x10007056`), and the wipe into black comes from the other side or corner
  (`0x1005c270`); one from the top or the bottom alone goes the same way both
  times. *Seen*: *The Prologue* goes black from the bottom left.
- **Both ways it plays `MISSION_START`**, `i_go.wav` (`0x100070ad`,
  `0x10008eee`). *Seen*: the recording's sound holds its first 0.6 s at 122.30 s
  (normalised correlation 0.98), as *The Prologue* is pressed, and at 315.51 s
  (0.99), as the menus come back.

**A track of the CD plays** as the shell opens, `main_menu_track`, whose −1 is a
random one ([34-progression](34-progression/evidence/sound.md#music-the-cds-tracks)).
Starting a mission does not stop it; the mission's briefing, or its own first
track, does.

## The loading screen

Status: *read* and *seen*.

Once the screen is black the game draws its own (`0x10069c00`), again after
each thing it has done:

- ***Loading...*** (string 5091) in `MENU_FONT`, (100, 255, 100), in the middle
  over the screen's centre line;
- **a bar** under it from the centre line, a thirtieth of the screen high and as
  wide as the words and 8 pixels, rounded up to eight whole blocks; a block is
  (50, 225, 50) with 2 pixels clear after it, inside a frame of (50, 255, 50) 3
  pixels out (`0x10069ef0`);
- **what is done**, the last seventeen lines of it in `GAME_FONT` at x 5, the
  list's foot at y 460, each line (2, 2, 2) darker than the one over it
  (`0x1006a080`). The lines are strings 4500 to 4516 but 4513: *Engine
  initiated...*, *Timer*, *GUI*, *Input devices*, *World created...*, *Clans
  added...*, *Landscape*, *Atmosphere*, *Lodes*, *Buildings*, *Statics*,
  *Warbots*, *Other objects*, *AI initialized...*, *Cameras initiated...*, *World
  creation completed...*

*Seen*: the recording's is up for 0.43 s, from 124.3 s, and has fourteen lines
and a full bar when the briefing takes the screen.

**openparkan's lines say what this engine does** (a departure), in the game's words
where it does the same thing, one redrawn screen for each, with at least 29 ms
between them: the whole load takes it a fifth of a second.

## What it is drawn from

Status: *read* and *measured*.

- **The page is 640 × 480** whatever the screen, each axis stretched to it
  (`0x1008f970`).
- **`ui/menu_resources.cfg`** names the art, the fonts by screen size and the
  sounds. **`ui/shell_ctrls.cfg`** names the parts the rows are built from, the
  intervals, and which background each page has.
- **A background** is five pages of 256 × 256 (`Main_lu`, `_ru`, `_ld`, `_rd`,
  `_side`), all 32 pages of `ui/ui_back.lib` being that size. The four quarters
  are each pressed into 256 × 240, and the side's left half stands beside the
  upper two and its right half beside the lower (`0x10027db0`).
- **The words** are `MENU_FONT` in the size `menu_resources.cfg` has for the
  screen, drawn as it is: on the recording's 1920 × 1440 the 1024 × 768 font's
  letters are 20 pixels high, not 60.

Where everything stands, with every control 25 high:

| page | background | controls from x to x | title at y | rows at y | icons at y |
|---|---|---|---:|---|---:|
| *Main menu* (`0x10006370`) | `Main` | 62–398 | 77 | 108, 136, 164, 192, 220, then 251 | |
| *Start* (`0x100284e0`) | `Main` | 42–488 | 42 | 73, 101, 129, then 160 | 191 |
| *Campaigns* (`0x10003460`), and a campaign's missions (`0x1000b120`) | `Main`, `Pl00` | 42–488 | 42 | from 73, 28 apart | 31 after the last |
| *Options* (`0x1000fa00`) | `Opts` | 62–398 | 77 | 108, 136, 164, 192 | 223 |
| *Video options* | `Opts` | 42–590 | 42 | eight from 73 | 300 |
| *Audio options* (`0x10001040`) | `Opts` | 42–590 | 42 | 73, 101, 132 | 163 |
| *Are you sure you want to quit?* (`0x10011d30`) | `Main` | 92–540 | 163 | 194, 222 | |

All of it is *seen* but the last line: against the
recording's frames of the six pages it shows, the rows' middles are within a
pixel and a half of these figures at 2.25 pixels a unit.

## How a row is built

Status: *read* and *seen*.

Each part is stretched across its place and mirrored for the right end
(`0x1008f970`), sampled smoothly from half a texel in (`0x1008f830`).

| row | parts from the left | drawn at |
|---|---|---|
| a title | `title_ending`, 58 wide; `tile`; the ending mirrored | `0x1001e8d0` |
| a button | `lamp`, 58; `tile`; `lamp` mirrored | `0x10015c60` |
| a choice or a volume | `lamp1`, 58; `arrow_left`, 34; `stub`, 17; `tile`; the stub mirrored; `arrow_right`; `lamp1` mirrored | `0x1001a350`, `0x10018210` |
| a switch | the same with a light for the left arrow and `tile_not_text` for the right | `0x10016f00` |
| the icons | `title_not_text_ending`, 58; icons 34 wide, 33 apart from the left and 34 from the right; `tile_not_text` between the two | `0x1001b250` |

- **Three states:** the one under the cursor is lit with white words, the
  others are as they are with green words (`text_flash`, 100, 255, 100), and
  one that cannot be used has grey lamps, grey words and, for a switch,
  `light_neytral`.
- **A button under the cursor flashes** between its lit and its plain parts
  every `focus_flash_interval`, 0.25 s, its words staying white. *Seen*: five
  frames in twenty a second each way. A volume's lamps do not flash; its two
  arrows do, in turn, until the cursor is on one.
- **A volume's bar** is (50, 200, 50) at half alpha, 4 in from the row's top
  and bottom, over its share of the tile (`0x10018599`).
- **A control acts as the button goes down** (`0x10016020`), to `BUTTON_CLICK`;
  coming under the cursor plays `HILIGHT` (`0x10014440`) and a switch
  `CHECKBOX` (`0x100175a0`). Enter and the space bar press as the button does
  (`0x10016220`).

## What the engine does

`parkan` with no mission on its command line opens the menus, and a mission
started there comes back to them. One named on the command line closes the
window when it is left.

**After a mission:**

- **A win is kept as the mission is won**, before the player leaves it, so
  closing the window or quitting the program over the panel loses nothing. With
  `--play-on` a failure can still replace a win, as the game's clears its won
  flag (`iron3d.dll:0x10060e38`), so there it is kept as the mission is left or
  the program closes. A mission that is its briefing alone is won as that ends.
- **A mission won leads to the next** (a departure, asked for from play). The
  menus come back on the next mission's row, so Enter starts it. After the last
  of a campaign they come back on the campaigns, on the one it has opened. One
  that was lost or left, and a single mission, come back on their own row.
  `--same-row` comes back there always, as the game does.

**In the menus:**

- **A campaign opened with Enter** has its first mission not yet won under the
  focus, so a second Enter starts it. Opened with the mouse it has none.
- **Greyed out**, as the engine has nothing behind them: *Autoplay*,
  *Multiplayer*, *Tune up controls*, and four rows of the *Video options*
  ([above](#the-video-options)). *Credits* is too where the install has no
  `DATA/credits.txt`.
- **What the player sets** — the game level, the two volumes, the CD on or off,
  the window and its picture — is kept in `Iron_3D.ini` in the player's own
  folder, never in the install. The
  install's own volumes are not taken: both start whole.
- **On a screen of another shape** the page keeps its own, in the middle of
  black; `--stretch-hud` stretches it as the game does. Above 1440 pixels high
  the words grow with the page, so they are never smaller beside it than the
  recording's.

What is special to one page is with that page: [the saves](#load-game),
[the video options](#the-video-options), [the keys](#openparkans-page),
[the credits](#what-credits-scrolls) and [the loading screen](#the-loading-screen).

## Fullscreen and the window

openparkan's own: the game's window is what its ini says for as long as it runs
([22-settings.md](22-settings.md#the-window)).

- **Alt+Enter** goes between a window and fullscreen, in the menus, a briefing
  and a mission alike, and so does the system's own key: F11 on Windows and
  Linux, Ctrl+Cmd+F on a Mac, whose F11 shows the desktop. `ui_other.man`,
  `addition.man` and `hero.tbl` bind neither. The Enter of it reaches neither the
  menus nor the mission, and every other key held comes up.
- **Fullscreen is the whole of the window's monitor**, at the size that monitor
  is at: nothing changes its mode, so another window can come in front.
- **Which it was is kept** as `[CS] WINDOW_MODE` in the player's own
  `Iron_3D.ini`. `--fullscreen` and `--windowed` open it so for one run and keep
  nothing. Until the player has said, it is a window: the mouse is not taken from
  whatever else is on the screen, and one that hangs can be put aside.

**In fullscreen the mouse is the game's.** Where the menus, a command view or a
building's screen show a cursor it cannot leave the screen, so one held at an
edge to turn the camera ([40-command-mode](40-command-mode/evidence.md#the-cursor-at-an-edge-turns-and-tilts-it))
does not slide to a second monitor; on foot and aboard a unit the mouse is taken
without the click a window waits for. Cmd or the Windows key lets it go until
the next click, and so does leaving the window. Windows, X11 and Wayland keep
their own cursor inside. A Mac has no such thing to ask for: there the system's
cursor stands still and the game's is moved by what the mouse moves, which also
keeps the menu bar and the Dock from sliding in at the edges.

**The window:**

- **Its size** is kept too, as it was last when neither fullscreen nor
  stretched over the screen, in the game's `DISPLAY_WIDTH` and `DISPLAY_HEIGHT`.
  It is in the system's own units: on a display with two pixels to one, 1280 ×
  720 is drawn in 2560 × 1440.
- **One of no kept size**, or of one its monitor has no room for, takes the
  largest of a list of common sizes that fits in four fifths of the monitor each
  way: 1920 × 1080 on 2560 × 1440, 1366 × 768 on 1920 × 1080. It opens in the
  middle of the system's first monitor.
- **It goes no smaller than 640 × 480**, the game's layout at a unit to a unit.
- **Its icon** is the package's, in the window's corner and the taskbar on
  Windows and on X11; Wayland finds the one of `openparkan.desktop` by the
  program's name, and a Mac shows its bundle's.

## What isn't known

- What share of the bar each line of the loading screen stands for.
- Which row the game has under its focus as a campaign's page opens.
- What the *Buy* page is, which the demo has behind one of its strings (6236, *\* Buy \**).
- How the *Customize controls*'s icons that are 78 wide in `ui/shell_ctrls.cfg`,
  `grbot_btn_on_active` and `othbot_btn_on_active`, are drawn; here 34 of it is,
  as of the others.
- What is on the pages this does not cover: *Tune up controls* and the network game's three.
