# Evidence: the objectives, the help screen and the satellite map

What [screens.md](../screens.md) rests on, under the same headings. An address with
no module is `iron3d.dll`'s, unless its sentence is about another module.

## The objectives screen

The mission's objectives, centred over a dimmed view: *"Primary objectives"*
in green, a line an objective with its state, and *"Press F12 to close"*. It
opens by itself when a mission starts and closes 7 seconds later; F12 opens
and closes it at will.

### Who draws it, and what it hides

Status: *read*.

**The interface's screens** are one object, the game's `+0x2c`, built as the
mission loads (`0x1008ce90`, called at `0x1005e0f1`):

| field | built by | size | what it is |
|---|---|---|---|
| `+0x04` | `0x100433a0` | 0x15c | the cockpit HUD ([cockpit.md](cockpit.md#everything-is-drawn-on-a-640--480-screen)) |
| `+0x10` | `0x1006a210` | 0x594 | **the objectives screen** |
| `+0x14` | `0x10072f90` | 0x264 | **the satellite map** ([below](#the-satellite-map)) |
| `+0x1c` | `0x100672c0` | 0x290 | the help screen, titled `Help:` ([below](#the-help-screen)) |
| `+0x20` | `0x10065230` | 0x460 | the eight clans' signs, 32 × 32 cells of `icons` along y 224, which the unit marker draws ([25-sensors](../../25-sensors/evidence.md#the-unit-markers-layout)) |
| `+0x24` | a byte of its own | 1 | the pause byte Esc clears first ([34-progression](../../34-progression/evidence/objectives.md#after-the-outcome)) |

The other fields (`+0x08`, `+0x0c`, `+0x18`) were not read.

**Its draw** (`0x1008d200`) runs in the interface pass while the mission is
being played ([34-progression](../../34-progression/evidence/objectives.md#after-the-outcome)).
During a briefing (the level's state word `+0x710` is 5) it draws only the
briefing (`0x1008d319`). Otherwise it switches on the `CState` mode
([30-turrets](../../30-turrets/)): 0 on foot, 1 driving a bot, 2 a unit driven from a command
view, 3 an HQ's command view, 4 a bunker's, 5 and 6 a building's screen, 7 the game menu
([39-boarding](../../39-boarding/evidence.md#the-game-view-keeps-a-stack-of-modes)). In modes 0–2 and 6 (`0x1008d37f`) it draws,
in order:

1. the HUD's widgets (`0x10043b20`), when the player drives a unit;
2. the satellite map (`0x10073750`);
3. the message box (`0x1007f4f0`);
4. the game's `+0x30` overlay (its slot 7, not read), which the commander's Chat button shows
   in a network game ([41-commander](../../41-commander/evidence.md#what-enables-a-button-and-what-lights-it));
5. the objectives screen (`0x1006a9d0`), which draws nothing unless it is up
   (its byte `+0x592`).

**While the screen is up, it alone is drawn** in those modes: the test of
`+0x592` at `0x1008d3ac` jumps past steps 1–4 (`0x1008d3f6`, `0x1008d411`).
No HUD, no map, no message box. In modes 3–5 (`0x1008d51c`, `0x1008d444`) the
map and the message box still draw, under it.

**What else stops** (*read*):
- the interface's mouse handlers return at once (`0x1008d6ef` in
  `0x1008d690`; `0x1008dad8` in the cursor pick `0x1008da40`);
- the tooltip timer (`0x1009bc20`) is not run (`0x10060c7e`);
- `CMD_JAMES_WINGMAN_MENU` (740) does nothing (`0x1007255b`).

The mission is not paused: the game frame's tests
([34-progression](../../34-progression/evidence/objectives.md#when-the-mission-handler-runs))
do not look at the screen (*derived*). The player's controls go through the
unit's control table and still turn the view (*seen*, 100–106 s). A message
that arrives meanwhile voices at once. Its box is made then and is 20 s old
from that moment, so it shows for what is left of its 20 s once the screen
closes (*derived*; *seen*: a box at 107 s).

### What it shows

Status: *read*, and *seen*.

**Built once** (`0x1006a210`):
- the footer from 1017 *"Press %s to close"* and the name of the key bound to
  `CMD_JAMES_MISSION_OBJ`, 731 (`0x1006a2b5`);
- the header 3062 *"Primary objectives"*, and 3061 *"Additional objectives"*.

In a network game (the game's `+0xe4`) the header is 6247 *"Multiplayer
statistics"*, with `ui/hq.cfg`'s `objpanel_icon_hero` and
`objpanel_icon_system` sprites. That game's statistics (`0x1006b470`) are not
read.

**Drawn each frame** (`0x1006a9d0`, the list `0x1006ac10`), on the 640 × 480
screen, all in `MENU_FONT` (the game's `+0x14`) through the GUI server's text
with a shadow (slot 5):

| what | where | colour | text |
|---|---|---|---|
| the dim | a filled rectangle (0, 0)–(640, 480), slot 4, alpha kept | black at `0x99`, 60%; at `0xcc`, 80%, in `CState` modes 3–5 | — |
| the header | y 80 | `0xff00ff00`, green | 3062 |
| each primary objective | y 110 + 20 *i* | by its state | `"%s : %s"`, the objective's text and its state word |
| the bonus header, when there is a bonus objective | y 260 | green | 3061 |
| each bonus objective | y 290 + 20 *i* | by its state | as above |
| the footer | y 450 | white | 1017 with the key |

- **Centred on x 320.** A text starts at 320 − round(*w* ÷ sx × 0.5). *w* is
  the font's width for it in screen pixels (the font's slot 6), and sx is the
  display's horizontal scale
  ([How the radar draws](cockpit.md#how-the-radar-draws)). The bonus header
  halves after rounding, 320 − ⌊round(*w* ÷ sx) ÷ 2⌋.
- **The step is a fixed 20**, not the font's height.
- **Which list** an objective is in follows its exempt word: 0 primary, 1
  bonus ([34-progression](../../34-progression/evidence/objectives.md#objectives-and-the-end-of-a-mission)).
- **The text is `mission.cfg`'s as written.** Mission 01's carry their own
  numbers: *"1. Destroy all the targets on the island"*.
- **The state word** (`0x1006af90`):

  | state | word | colour |
  |---:|---|---|
  | 1 | 1014 *complete* | `0xffebebeb` |
  | −1 | 1027 *failed* | `0xffff6464` |
  | anything else, 0 open | 1015 *in progress* | `0xff787878` |

*Seen* in the recording at 103 s:
- the header's top is at 81.3, centred on 319.0;
- the three lines' tops are at 110.7, 130.7 and 151.3, centred on 319.7;
- the footer's top is at 451.3;
- the header reads (15, 237, 16) and the footer white;
- the lines' brightest pixels are about 127 grey, where `0xff787878` is 120. Why is not known:
  their shadow, or the video's compression;
- the view behind is visibly darker than before and after.

### When it opens and closes

Status: *read*, and *seen*.

**When a mission starts** (`0x1005e117`), the screen opens and arms its
closing: `+0x592`, `+0x590` and `+0x591` are all set to 1. That needs both:
- the parameter block's `+0x154` set. A load from inside the game clears it
  ([34-progression](../../34-progression/evidence/objectives.md#after-the-outcome)),
  so at least a game loaded that way does not open it (*derived*);
- the game's `+0xe5` clear, parameter mode not 3.

**It closes by itself 7 seconds after it is first drawn** (`0x1006ab94`):
1. The first draw with `+0x591` set stamps the time into `+0x58c` and clears
   `+0x591`.
2. Every later draw asks the timer for the seconds since
   ([The message box](cockpit.md#the-message-box)).
3. Once they pass 7.0 (the float at `0x100e63a8`), `+0x592` and `+0x590` are
   cleared.

The draw does not run during a briefing, so the 7 s run from its end
(*derived*). *Seen*: in the recording the screen is up from 99.55 s to
106.65 s (±0.05), 7.1 s, starting on the first frame after the briefing's fade.

**F12**, `CMD_JAMES_MISSION_OBJ` (731, `0x1007210e`), toggles `+0x592`. It is
refused in `CState` mode 7, while the help screen is up, or while the game is
paused (the screens object's `+0x24`).
- **Closing** clears `+0x590`, which disarms the timer.
- **Opening** leaves `+0x590` as it was, so a screen opened with F12 stays up
  until it is closed (*derived*).

**Esc** (the key-down handler, `0x10070e85`) closes the screen when it is up
and the `CState` mode is not 7. The earlier uses of Esc come first
([34-progression](../../34-progression/evidence/objectives.md#after-the-outcome)):
lifting a pause, leaving after an outcome, the help screen, a briefing.

## The help screen

Status: *read*.

F1 (`CMD_HELP`, 749) opens and closes it (`0x100722dc`), but not over the game
menu, under the pause or while a building is being placed. The message history
that the message box's *Press F1 to see more* speaks of and the screen titled
`Help:` are **the same thing**: the history is its third page. While it is up
the game is paused and the unit the player drives takes no input
([39-boarding](../../39-boarding/evidence.md#the-other-writers-of-0xa2)). No recording
opens it.

### Its three pages

**Its three pages** are kept by name, `mission`, `controls_help` and the
history (`0x1006768f`–`0x100676cc`). It opens on the page it was last on, the
first at the start (`0x1006789a`).

| tab | string | what is on it |
|---|---|---|
| 1 | 5087 *Mission* | the mission's `mistips.mis` (`0x10069310`), or *"No mission tips"* |
| 2 | 5088 *Controls* | 6209 *FREQUENTLY USED KEYS*, 6210 *"To Save, Load or Quit use %s key."* with the key of 748, and the four sets of the *Customize controls* page with their keys, under 6163, 6161, 6162 and 6164: *HUMAN CONTROLS*, *WARBOT CONTROLS*, *HQ-MODE CONTROLS*, *MISCELLANEOUS CONTROLS* (`0x10068960`) |
| 3 | 5090 *Message history* | 6167 *No messages*, or for each message (`0x10068480`) a line in yellow of 6168 *Message %d* and whom it is from, as the message box heads it, its text in white, and an empty line |

**`mistips.mis`** is plain text in the mission's folder with four tags:
`<<br>>` ends a line, `<<color=R,G,B>>` colours what follows until `<</color>>`,
and `<<interleave=N>>` is a line's step in hundredths of the font's height. Its
own line ends are none. *Measured*: 28 of the 29 missions have one, two of them
empty, 26 set `interleave` once, to 150, and no other tag is in any.

### The help screen's layout

**The layout** (`0x10067bc0`), on the 640 × 480 screen:

- **the whole screen** black;
- **the tabs** from (2, 2), (199, 2) and (396, 2): `lamp_text_ending`, a text
  box 179 wide, the lamp mirrored. The page's own is `_pressed` with white words;
  the others are `_normal` with `0xff00ff00`, and under the cursor turn between
  the two every 250 ms, with white and `0xff64ff64`;
- **the exit button** at (593, 2), with the tooltip 6169 *Close*;
- **the box** (2, 24)–(637, 454), framed as the message box is and filled in
  `0xff004000`;
- **the lines** from (15, 35) to y 430 in `GAME_FONT`, wrapped to 628, as many
  as the box has room for from the page's first one on;
- **a bottom row** at y 458: `ending_stub`, a blank 526 wide, `scroll_up_icon`
  and `scroll_down_icon` on long buttons, and the end mirrored.

### The *Controls* page

**The *Controls* page** (*read* 2026-12-18, `0x10068960`). The page is a list of lines of
three kinds, each with its colour, the font and its step in hundredths of the font's height
(the page's slots 9 and 10, `0x1006bd50`, `0x1006be60`); the page's draw (`0x1006bb10`) hands
each to a drawer of its kind from the top of the box, and moves down by its step times the
lines it wrapped to. A blank is a line of five spaces, which wraps to one empty line, where the
wrapper answers −1 for an empty string (`0x1009317d`). In order:

1. 6209 *FREQUENTLY USED KEYS* in yellow, `0xffffff00`, and a blank in yellow;
2. **three pairs**, each a command in `Command.dsc`'s words and its key in `ScanCode.dsc`'s,
   both looked up in the play bindings, group 3, `addition.man` (`0x100612f0`,
   `0x100612d0`; `0x1003b130`, `0x1003b070`, `0x1003b0d0`): **749, 748 and 731** —
   *Help screen on/off*, *Game menu on/off* and *Mission objectives on/off*, which the
   install's `addition.man` puts on F1, F3 and F12 (`0x10068a34`–`0x10068a86`);
3. three white blanks, 6210 with the key of 748 in a grey, `0xffe6e6e6`, and four white
   blanks;
4. **the four sets**, from a binding table of their own that loads `ui_hero.man`,
   `ui_bots.man`, `ui_hq.man` and `ui_other.man` as its groups 0 to 3
   (`0x10068b79`–`0x10068ea1`), under 6163, 6161, 6162 and 6164 in turn: each a title and a
   blank in yellow, a pair for **every binding of the file**, in its order — its command's
   words and the name of its key alone, the modifier not named (the binding's `+8`;
   `+4` is the modifier, `0x1003b012`) — and four yellow blanks (`0x10069011`–`0x100690fd`).

A plain line steps 1.0, a pair 1.5 (the `0x96`, `0x1006bea0`). **A pair is drawn by a routine of
its own** (`0x1006c250`, the drawer at the page's `+0x1c`, vtable `0x100e63ac`): the command at
the line's x and **its key 250 to the right of it** (`0x1006c2c5`), so at x 265, both in the
line's colour and **one line and a pixel down its step** — at y plus the font's height and 1,
over the screen's scale (`0x1006c27a`–`0x1006c2a6`), where a plain line's first line is drawn at
its y (`0x1006c2f0`). The key is not aligned to a column's right edge.

### What works it

A click on a tab, the exit or a scroll button, which goes on
a line every 50 ms while it is held (`0x10067a20`, `0x10068160`); Tab and the
right arrow for the next page and the left for the one before, and the up and
down arrows for a line (`0x10067950`, its index at `0x100679e8`); and the wheel,
two lines a notch (`0x10067b70`). Esc closes it
([40-command-mode](../../40-command-mode/evidence.md#input)).

### What openparkan does otherwise

With a message in the box at the top, F1
opens the history at its end, which is what the box says to press it for (a
departure). A line wraps at 612, where the game's 628 runs over the box's frame.
After the mission is over it does not open. A set on the *Controls* page lists the
commands of openparkan's own *Customize controls* with every key each has, a chord named
whole, where the game's lists each binding of the set's file with its key alone.

## The satellite map

A 266-unit square at the top right, over where the weapons list was: the
mission's minimap tinted green and see-through, a compass in its corner, and
marks for the player's units and buildings.

### The object

Status: *read*.

It is the screens object's `+0x14` (`0x10072f90`, vtable `0x100e64bc`).

**Its rects** (`0x100560b0` builds (x₀, y₀, x₁, y₁)):

| field | rect | used |
|---|---|---|
| `+0x1bc` | (374, 0)–(640, 266) | **in the cockpit** |
| `+0x1f8` | (374, 63)–(640, 329) | in the commander's views |
| `+0x214` | (374, 43)–(640, 350) | around that one, with its title bar |

**The alpha** (`+0x90`) is `iron_3d.ini`'s `[CS]` `MAP_ALPHA`, 128 when it is
absent, held to 30–255. The destructor (`0x10073360`) writes it back. The
shipped `Iron_3D.ini` says 128.

**Loaded with the mission** (`0x10073550`, from `0x1008d5d0`):
- the minimap: the whole 256 × 256 of the texture `mission.cfg`'s `minimap`
  resource names, which the resource manager's slot 3 opens (`0x100736e7`).
  Every map in `ui/minimap.lib` is 256 × 256 (*measured*), and Mission 01's is
  `tut1.tex` ([04-missions.md](../../04-missions.md));
- `exit_icon` and `map_compass_icon`, from the skin at the game's `+0xac`:
  `ui_menu` (241, 70) 13 × 13, and page6 (132, 106) 21 × 42. That skin is
  `ui/hq.cfg`, the one file that names them (*derived*);
- 5074 *"Satellite map"*, the commander's title.

### Opening it

Status: *read*.

- **M**, `CMD_JAMES_SATELLITE_MAP` (739, `0x100724dd`), opens it
  (`0x100740f0` sets `+0x261`) or closes it (`0x10074100` clears `+0x261` and
  `+0x262`). Nothing else is tested.
- **] and [**, `CMD_INC_MAP_ALPHA` (751, `0x10072657`) and `CMD_DEC_MAP_ALPHA`
  (752, `0x1007266b`), work only while it is open:
  - the alpha gains 12 (`0x10074550`) or loses 12 (`0x100745b0`), held to
    30–255;
  - `+0x262` is set and the time stamped, so the alpha's label shows for 1 s.

  So *Increase map transparency*, as `Command.dsc` calls 751, makes the map
  more opaque (*derived*).
- **The weapons list** draws no rows while it is open
  ([The weapons list](cockpit.md#the-weapons-list)).
- **What else opens or closes it:**
  - the commander's column: its map button (`0x10084630`) does both, and the title bar's exit
    button (`0x1008437d`) closes it ([The commander's variant](#the-commanders-variant));
  - a Route order's pick opens it (`0x10079993`,
    [42-selection](../../42-selection/evidence.md#an-order-row-leaves-a-pick-open));
  - a right click in the world with nothing selected and no page open closes it
    (`0x1008fd18`, [42-selection](../../42-selection/evidence.md#a-right-click)), and so does
    Esc in view state 2 (`0x10071027`);
  - the auto-demo's director opens it (`0x1002c778`, in a routine that `0x1002c620` jumps to,
    [40-command-mode](../../40-command-mode/evidence.md#view-state-4-the-second-camera)). When it does was not followed.

### The panel in the cockpit

Status: *read*, and *seen*.

**Each frame while open** (`0x10073750`):
1. It picks the variant by the level's view state `+0x710`.
   - 1, 3, 4 and 6 are the cockpit's
     ([25-sensors](../../25-sensors/evidence.md#how-the-game-colours-what-it-marks)).
     They take the panel at `+0x1bc` (`0x100737c0`).
   - Any other state takes the commander's (`0x10073830`).
2. It draws the marks (`0x10074220`, [What the map marks](#what-the-map-marks)).

**The panel** (`0x100748a0`), on (x₀, y₀, x₁, y₁) = (374, 0, 640, 266):

1. **The frame**, `0x1009abf0` (the message box's without its fill). With
   `ui/compaund.cfg`'s 8 × 8 corners and 47 × 5 edges, every piece white:

   | piece | from | to |
   |---|---|---|
   | `frame_corner_1` | (x₀, y₀) | (x₀ + 8, y₀ + 8) |
   | `frame_corner_2` | (x₁ − 8, y₀) | (x₁, y₀ + 8) |
   | `frame_corner_3` | (x₁ − 8, y₁ − 8) | (x₁, y₁) |
   | `frame_corner_4` | (x₀, y₁ − 8) | (x₀ + 8, y₁) |
   | `frame_edge_h`, top | (x₀ + 8, y₀) | (x₁ − 8 + 1, y₀ + 5) |
   | `frame_edge_h`, bottom, flipped | (x₀ + 8, y₁) | (x₁ − 8 + 1, y₁ − 5) |
   | `frame_edge_v`, left, mirrored | (x₀ + 5, y₀ + 8) | (x₀, y₁ − 8 + 1) |
   | `frame_edge_v`, right | (x₁ − 5, y₀ + 8) | (x₁, y₁ − 8 + 1) |

   Each row gives the two corners the sprite draw is handed, in its order. A
   "to" left of or above its "from" mirrors the piece that way. The 8s and 5s
   are each sprite's own width and height (`+0x84`, `+0x88`): an edge is as
   thick as its height, `frame_edge_v` included.
2. **The minimap**, on (x₀ + 5, y₀ + 5)–(x₁ − 5, y₁ − 5), that is (379, 5)–(635,
   261): one texel a unit.
   - Its colour is the alpha over `#37ff37`, (alpha << 24) | `0x37ff37`
     (`0x10074940`), with blend 1.
   - The grey image is tinted green and at 128 lets half the view through.
3. **The alpha's label**, while `+0x262` is set (`0x10074640`), described after this list.
4. **`map_compass_icon`**, white: (x₁ − 5 − 21 − 1, y₁ − 5 − 42 − 1)–(x₁ − 5 −
   1, y₁ − 5 − 1), that is (613, 218)–(634, 260). Its art is a blue triangle
   pointing up over a green ring over a red one pointing down: north up and
   south down, as on the radar.

**The alpha's label** (`0x10074640`), in `GAME_FONT` (the game's `+0x10`):
- **The text.** alpha × 100 ÷ 255, rounded down to a multiple of 5, then `%`.
- **The place.** x = x₀ + 5 + 6. The top is y₁ − 5 − 6 − (the font's height +
  1) ÷ sy, rounded.
- **The box behind it**, filled `0xff007300`: from 3 left of and 3 above the
  text, to 2 + its width ÷ sx right of x and 4 + its height ÷ sy below its top.
- **The text colour** is `#37ff37`.
- **It hides** once 1.0 s has passed since the alpha changed (`+0x25c`).

**Where a point goes** (`0x100741a0`). The world (x, y), rounded to whole
units, goes to (x₀ + 5 + round(256 x ÷ L), y₁ − 5 − round(256 y ÷ L)).
- *L* is the float at `+8` of the level's `+0x718` record. The map-edge test
  compares positions with the same float (`0x10035eeb`), so it is the map's
  side (*derived*).
- **The whole map, north up.** There is no zoom or turning.
- On Tut_1, *L* is its terrain's side, 1746.59 (*derived*: the minimaps cover
  their terrain's full extent,
  [03-terrain](../../03-terrain/evidence/file.md#the-strongest-check-the-games-own-art)).
- The inverse (`0x10074110`) serves a click on the map
  (`0x10073fd0`, `0x1008dbd8`).

*Seen*, the recording at 118.5 s, on 960 × 720:
- **The frame** is dark from x 561 to 566, and the green starts at 568 (374 to
  377 and 379 on the layout). The right edge is dark from 954 to 958, the top
  from 0 to 5, the bottom from 394 to 397.
- **The compass.** Its blue triangle lies in (620–627, 224–231) and its red in
  (620–626, 248–254), inside the icon's (613, 218)–(634, 260).
- **One mark** at (453, 192): a light-blue square in a green outline with a
  short tick. That is the hero, the one unit of the player's clan; Mission 01's
  bridges take no icon.
- **The green over the sky** reads (126, 224, 141). Half of `#37ff37` over a
  near-white texel, plus half the sky (192, 192, 224), gives (122, 216, 138),
  blended in display space as the HUD's art is (*derived*).

## What the map marks

Status: *read*, and *seen*.

The marks are drawn by `0x10074220`, in this order: the lodes, the buildings, the units, the
camera.

### The lodes

**Every entry of the level's `+0x700` list** (`0x10081a70`): a 2 × 2 filled
square, (x − 1, y − 1)–(x + 1, y + 1) (`0x10081b06`,
`0x10081b0e`), in `0xff646400`. The entry's
(x, y) is at `+0`, `+4`, and it must answer non-zero at `+0xc`: **a mineral
lode that has been found** — the list is the lodes, as a save holds them
([17-saves](../../17-saves/evidence.md#the-mineral-lodes)), and `+0xc`
their found word. Mission 01 has none. *Seen* in Part 9 of the Let's Play (C04 M02,
`jCwaTHDE8RM`, 17:21), 4K at 4.46 pixels a layout unit: the lode at (330.8, 1516.4) is a square
10 pixels wide and 9 to 10 tall of (102, 101, 5), where the 3 × 3 squares of the routes beside it
are 13 to 14.

### The buildings

**Every building** (`+0x71c`, `0x100347f0`): an icon by its type, drawn 20 ×
20 about its place, (x − 10, y − 10)–(x + 10, y + 10).
- **The colour** is the clan rule's, or white when the player's own
  building is selected (`+0x80`). Taking a building selects it, a main teleport too
  ([27-ownership](../../27-ownership/evidence.md#capture)), so its icon turns white on the
  frame it is taken and the one selected before turns light blue.
- **The icons** are 24 × 24 cells of the `icons` page (`0x10064f10`; type to
  index `0x1009f4c0`):

  | type (`varset.var`) | icon cell | the picture (*seen*, `ui/ui.lib`'s `icons.tex`) |
  |---|---|---|
  | `BUILDING_GENERATOR` `0x80000002` | (0, 24) | a capacitor with a plus |
  | `BUILDING_MINE` `0x80000004` | (24, 24) | a shovel and a pick, crossed |
  | `BUILDING_STORAGE` `0x80000008` | (48, 0) | stacked crates |
  | `BUILDING_PLANT` `0x80000010` | (72, 24) | two gears |
  | `BUILDING_BUNKER_SMALL`, `_MEDIUM`, `_LARGE` | (96, 24) | a flag |
  | `BUILDING_HANGAR` `0x80000040` | (120, 24) | a wrench |
  | `BUILDING_INSTITUTE` `0x80000400` | (48, 24) | a pair of compasses |
  | `BUILDING_TOWER_MEDIUM`, `_LARGE` | (168, 24) | a tower |
  | `BUILDING_MAINTELEPORT` `0x80000200` | (216, 24) | an arrow up over bars |
  | anything else, the bridge and the ruin included | no mark | |

  The names the game shows for these Types are in
  [target-panel.md](target-panel.md#a-buildings-name). `BUILDING_HANGAR` is the outpost.

  The cells are white art; the colour tints them. They are drawn with
  `0xff000000` as the specular and blend 1 (`0x100348ca`).

### The units

**Every unit** (`+0x720`, `0x10077690`), in screen pixels (GUI slot 0 set to
0): its map point (x, y) goes to (round(x · sx), round(y · sy)).
- **A flyer** (the `0x207` test, as on the radar) is a cross in the clan
  rule's colour. Its arms are 4 · sx wide and 4 · sy tall, each rounded and
  then made even.
- **Any other unit** is a filled square 3 · sx by 3 · sy, rounded, from
  half its size left of and above the point.
- **A selected unit** (`+0x80`):
  - a white outline, from 2 px left of and above the mark to 2 px (the
    cross) or 1 px (the square) beyond it;
  - a white line from the mark's centre, 1.8 × its size along the record's
    (`+0xd8`, −`+0xdc`). Those are the x and y of the second column of the
    unit's world matrix (`+4`, `+0x14` of interface `+0x3c` slot 8, kind 2),
    its local +y axis, which is its forward. The record's bind copies them
    (`0x10074e27`–`0x10074e33`), and so does its takt each time it runs
    (`0x10075761`–`0x1007576d`), with the position beside them;
  - its route, lines in `0xff64c864` with 3 × 3 squares in `0xffc8c864` at
    the points, starting from the unit. **The points** (`0x100777e8`–`0x10077923`)
    are the unit's own point list, `+0xc0`, while that holds any: a Route or a Guard
    pick being made ([42-selection](../../42-selection/evidence.md#an-order-row-leaves-a-pick-open)).
    Otherwise they are the places of its orders, in the list's order: of each whose
    code is 2, `GO`, or whose target is by place, `0x202`.
  - The route goes down first, then the mark, then the outline and the line. *Seen*,
    Mission 04 from 112 s to 158 s: the helicopter's light-blue cross in a white
    square outline a pixel clear of it, with a short white line along its nose, and the
    HQ's outline gone once it is not the one selected; no route, its search naming no
    place. From 282 s on, not selected, it is the bare cross.
- **The hero** (`Type` `0x1020000`), when it is not a flyer, gets the
  outline and the line even when not selected, then in green `0xff00ff00`.
  Aboard a bot it has no mark: its object hangs on no parent, which skips a unit
  (`0x1007770c`, [below](#which-get-a-mark)), and the bot it boarded is selected
  ([39-boarding](../../39-boarding/evidence.md#what-the-boarding-does)).

### A selected unit's route against a recording

**The route is *seen*** (2026-12-15), on the commander's map in Part 9 of the
Let's Play (C04 M02, *Dead City*, `jCwaTHDE8RM`), 4K, where one layout unit is
4.46 pixels. From 17:14 to 17:35 (1034 to 1055 s) four selected light-blue warbots
each have a pale green line from the middle of the mark to a pale yellow square;
the lines run under the marks and into the squares. At 17:32 all four lines turn
to one new square at the top, the place the four have just been sent to, and the
units close on it. The same shows at 1:41, from 10:59 to 11:24 and at 12:35.

- **The squares** read (200, 198, 101) at their middle, 336 pixels over three of
  them, against `0xffc8c864`'s (200, 200, 100), and are 13 to 14 pixels a side,
  three layout units.
- **The lines** read (82 to 103, 151 to 178, 80 to 98) at their greenest pixel
  over five lines on dark and on light ground, against `0xff64c864`'s (100, 200,
  100). Red and blue are the read's. That the lower green is the video's is
  *inferred*: the line is one pixel of the game's screen, scaled up to the video,
  whose colour is kept at half its resolution. The white heading lines beside them,
  also one pixel but with no colour to lose, read 246 to 255 at their whitest. The
  map's title, `#37ff37` in the font's broader strokes, reads (58, 250, 60).
- **The sweep that found them.** Every keyframe of the twelve Let's Play videos,
  about one in 5 s, and two frames a second of the seven 960 × 720 recordings, 2483 frames
  with a map open. The search was for clusters of the squares' colour away from the
  camera's yellow. Seven keyframes of Part 9, the times above, are routes. The rest
  are the camera, a yellow clan's units, or not a map. Selected units' white outlines
  and heading lines with no route show in Parts 4, 6 and 9. No training or *Tricky
  Tellus* recording shows a route.

### The camera

**In view states 2 and 4 only**, the camera, in yellow `0xffffff00`: a
square (x ± 2, y ± 2) with its two diagonals, and a tick from 2 to 7 units
out along its view.

**In game mode 8** the map's draw goes to a routine of its own (`0x10074430`), a square that
blinks, 1 to 6 pixels wide, every 0.1 s. It was not followed.

### Which get a mark

The unit or building must be the player's clan's, or
**on a contact list of one of the player's machines** (`0x1007e660`,
*read*):

- **The test.** It passes at once when the record's owner (`+0x24`) is the
  player's clan. Otherwise it looks for the record's object id (`+0x28`, taken
  from `IGameObject` slot 9 as the record binds, `0x1007e51f`) in the player
  clan record's id list, `+0x54`–`+0x58` (`0x10039370`).
- **Who fills the list.** Every record's takt runs its target list's takt, which
  rebuilds that list from the machine's radar contacts
  ([25-sensors](../../25-sensors/evidence.md#the-players-target)) and then, on
  every record and not only the driven one (`0x10090c09`), appends each listed id that
  is not yet there to the list of **the record's own clan** (`0x10090da8` →
  `0x100393a0`). The list's takt has two callers: the unit record's (`0x1007572d`,
  every live unit, the hero's among them, `0x1007d6e0`–`0x1007d7d2`) and **the building
  record's** (`0x100333fc`, *read* 2026-12-13). So a bunker and a tower, the buildings
  that carry a radar, put what they see on their clan's maps as its units do.
- **Who empties it.** The game's run loop, which pumps the window messages
  and runs until its state is 3 (back-edge `0x1005ef9e`), empties every clan's
  list on each pass (`0x1005e780` → `0x10039410`).
- **So the 750 ms are the radar's, and they are the only memory** (*read*
  2026-12-13). The clan's list and the machines' own are made again on every pass; what
  lasts between passes is the radar's answer, which is handed out again until its
  period has passed and the same class mask asks (`Control.dll:0x100243b3`–`0x100243cf`,
  [25-sensors](../../25-sensors/evidence.md#a-scan-is-a-sphere-a-falloff-and-three-tests)).
  An entry comes with the first scan that finds it and goes with the first that does
  not, up to 750 ms after either happened, and at once when every machine that had it is
  gone; the mark itself moves every frame, with the object.
- **A unit its AI runs is scanned oftener.** The target list asks with the mask `0x18`,
  units and buildings, and the AI's radar module with `0x10`, units, every 0.45 to 1.9 s;
  each ask under another mask is a new scan, so the list is made again on the pass after
  the AI's. The hero's and a driven bot's, which no AI asks, hold their 750 ms out.
- **So** another clan's building shows while a machine of the player's clan has
  it on its radar, and goes when none does (*derived*, and *seen* [below](#the-marks-against-the-recordings)). A building,
  heavy and with no shield, shows to all but 10⁻⁷ of the range
  ([25-sensors](../../25-sensors/evidence.md#who-the-rule-hides)), a unit to 0.96 at least
  with its shield on and to 0.33 under camouflage. That the refill runs between the
  emptying and the draw is *derived* from the recordings, which show other clans' marks.
- **openparkan** keeps each of the player's machines' answer as the radar does, for its
  period, and asks at the frame nothing; what it does not follow is the AI's own asks,
  which run on the game's random stream, so a list of an AI's unit may stand up to
  750 ms where the game's was made again sooner.

**With a developer's switch on, all get one.** When the game's `+0xea` byte, the ini's
`DEBUG_KEYS_ON`, is set and its D key has turned `all_map` on (`0x1005a850`), the test is
skipped and every building and unit is marked
([40-command-mode](../../40-command-mode/evidence.md#the-other-debug-keys)).

**Skipped besides:**
- an owner word of `0xfffe`;
- a unit whose `+0x3c` object answers 0 at slot 3;
- a hostile clan's unit whose first order is `0x13`, `ORDER_ROBOT_SHUTDOWN`.

### The marks against the recordings

What follows is *seen* (2026-12-13). One map pixel of the 640 × 480 layout
is 6.6 m on Tut_4 and 7.8 m on Tut_3, so a mark gives a place to ± 3.3 m or ± 3.9 m in
x and in y, and a distance to about ± 5.

- **The helicopter's 250 m**, "training mission 4", its mark outlined and followed at 10
  frames a second from 109 s to 158 s. The factory's gears come on at 117.8 s with it
  245–254 m off across the ground; the research centre's compasses at 124.5 s, 248–255 m
  off. Set there in openparkan, the helicopter shows the same icons on each of eight
  frames from 112 s to 152 s.
- **The hold.** Leaving, the centre's icon stands three video frames, 137.93 to 138.00 s,
  with the helicopter's mark already at 254–263 m from it, and is gone on the next with the
  helicopter where it was: past the range, on an answer not yet renewed.
- **The hero's 250 m.** The Teleport's arrow comes on at 378.5 s, 243–248 m from the
  green square across the ground.
- **A bunker's 500 m**, "training mission 3": the patrol's first two flyers come on
  together at 395.8 s at (1417, 1268) and (1458, 1263), **481 and 491 m** from the
  player's Small Bunker across the ground. The nearest of the player's units is 373 m from
  the first of them, and how far those see the third flyer tells: it comes on at 403.6 s,
  560 m from the bunker and 270 m from the nearest unit.

**What one frame can tell.** A mark or its absence more than a pixel either side of the
range: whether a machine is of the player's, which radar sees, and that range. Not the
last 4% of it: the rim the detection rule hides from a unit with its shield on, 10 m of
the 250 that the T-2 and the heroes of these two missions have, is a pixel to a pixel and a half, and the hold moves the edge by as
much, 750 ms at 14 m/s being 10.5 m, outward on leaving and inward on coming. Two frames
either side of a crossing bound the edge and still do not part the two. A target standing
still between 0.96 and 1 of a still machine's range for over 750 ms would; no recorded
frame was found that has one. Camouflage's third of the range it would show at a glance,
and no recorded unit wears it.

*Seen*, the recording of *Teleport* (Mission 04, `Tut_4`, L = 1697), on both
variants:

- **At 84 s**, in the commander's map, the only marks are at the player's
  start, in light blue: the generator's capacitor, the HQ's square (outlined
  in white, being selected) and the helicopter's small cross, with the yellow
  camera. There is nothing yet at the
  neutral factory (778, 990) or research centre (960, 874).
- **As the helicopter nears them**, their icons appear in grey (160, 160,
  160), the neutral clan's colour: the factory's gears from 117.8 s and the
  research centre's compasses from 124.5 s, each there on the frame named and not a tenth of a second before. Each lies within about 10 m of its
  building's place.
- **At 144 s the research centre's icon is gone**, with the helicopter about
  270 m from it, beyond its 250 m radar. At 136 s it had been about 240 m away.
- **The factory's icon turns light blue** between 175.0 and 175.5 s, as
  *"Building is captured"* shows.
- **The white icon follows the last building entered.** The research centre's is white
  from 302.6 s, when its screen comes up for the hero on its pod, the factory's from
  335 s, when its does, and stays so in the cockpit after the screen is closed.
- **The teleport's arrow** appears in grey at 378.5 s, once the walking hero has
  come near.
- **At 410.43 s it turns white**, (255, 254, 253) from (165, 164, 171), and on the same
  video frame the factory's gears go from white to the light blue (153, 141, 241) of the
  player's own; both stay so to the mission's end. That is the cockpit's satellite map,
  with no cursor up and nothing clicked: the hero on the teleport's pod has just taken
  it, and the taking selects it.

## The commander's variant

Status: *read*, and *seen*.

In view state 2, the command camera's (any state but the cockpit's 1, 3, 4 and
6), the map is `0x10073830`'s: a title bar, the panel on
`+0x1f8`, (374, 63)–(640, 329), with its marks and the camera, and a line under
it. The pieces are the pen primitives'
([Everything is drawn on a 640 × 480 screen](cockpit.md#everything-is-drawn-on-a-640--480-screen)),
and their sizes `ui/compaund.cfg`'s: `ending_text` 5 × 19, the exit buttons
35 × 19.

### The title bar

**The title bar**, the pen from (374, 43) (`0x1007390c`, `0x10073914`):

| x | piece | what |
|---|---|---|
| 374–379 | `ending_text` (`0x10099a30`) | |
| 379–605 | a text box 226 wide (`0x10099f60`) | 5074 *Satellite map* centred in `GAME_FONT`, in `#37ff37` (`0x10073921`) |
| 604–610 | `ending_text` again, mirrored | the pen turned right to left (`0x100999b0` with 1), moved 5 on, and the end drawn back from 610; then turned back (`0x1007393f`–`0x10073963`) |
| 605–640 | the exit button (`0x1009a260`), variant 1 | `exit_button_normal`, and `exit_icon` 13 × 13 at (+15, +3), (620, 46)–(633, 59), tinted `0xfff0f0f0` |

- **The exit button's rectangle is the map's `+0x230`.** The draw stores it
  from the pen as it reaches the button (`0x10073968`–`0x1007399b`): x from
  605, y from 43, to 35 right and 20 down, (605, 43)–(640, 63). Its fields are
  `+0x238`, `+0x23c`, `+0x244` and `+0x248` of an object whose vtable
  (`0x100e42f0`) the constructor sets at `+0x230` (`0x10073128`).
  - **A click in it closes the map.** The commander's column click tests it
    second, after the lock, while the map is open (`+0x261`), with the
    object's half-open rectangle test (`0x10035bd0`), and closes the map
    (`0x10074100`, `0x10084343`–`0x1008437d`,
    [41-commander](../../41-commander/evidence.md#what-a-click-on-the-column-does)).
  - **The cursor on it shows *Close***: the draw hands the tooltip manager
    (`0x1009bbc0`) the map's `+0x24c` (`0x100739a6`–`0x100739d9`), a tooltip
    the constructor made with 6169 *Close* (`0x10073196`–`0x100731bc`).
  - In the map's own code (`0x10072f90`–`0x10074a00`) the draw is the only
    writer of its corners, so the click can answer only once the commander's
    variant has drawn (*derived*).
- **The mirrored end caps the box.** The button is drawn after it, over all
  but its first column (*derived*).
- **The button's variant sets its lamp and its icon's tint.** The primitive
  tints the icon `0xff808080` for variant 0, `0xfff0f0f0` for 1, white for 2
  (`0x1009a29b`–`0x1009a2bb`). A page's header draws the same button with
  variant 2, `_pressed` and a white icon, and no mirrored end: its box runs
  straight into the button ([36-factory](../../36-factory/evidence.md#the-page-header)).

### The line under the map

**The line under the map**, the pen from (374, 330) (`0x10073a1e`, `0x10073c38`,
`0x10073e15`). It names **the object under the cursor, when the cursor's pick
came from the map**: the cursor object at game `+0x24` with its `+0x1c` set
([42-selection](../../42-selection/evidence.md#the-pick-under-the-cursor)).

**Its clan colour is the player's word towards the object's clan** (*read*).
The two tests are the clan record's relation helpers (`0x10039440`,
`0x10039460`), called on the player's clan record with the object's owner
(`0x10073a36`–`0x10073a54`). Each asks the record's SuperAI (`+0x50`) slot 8 for
its word towards that clan
([25-sensors](../../25-sensors/evidence.md#clan-relations-the-files-words-straight-through))
and answers whether it is 0 and whether it is 1:

| the player's word towards the object's clan | colour |
|---|---|
| 0, hostile (`0x10039440`) | red `0xffff0000` |
| 1, neutral (`0x10039460`) | grey `0xff808080`, from `0xffffff81 + 0xff8080ff` (`0x10073a59`–`0x10073a60`) |
| anything else: 2, allied, and the player's own clan, which the loader gives 2 towards itself | light blue `0xff8080ff` |

Unlike the marks' colour rule
([25-sensors](../../25-sensors/evidence.md#how-the-game-colours-what-it-marks))
it asks no clan type, so a neutral clan is grey by its word, 1 towards everyone.

**Its sign is the clan's emblem** (*read*). The table at the game's `+0x2c` →
`+0x20` is the screens object's eight clans' signs, 32 × 32 cells of `icons`
along y 224 ([Who draws it](#who-draws-it-and-what-it-hides)), and the
line takes entry `+0x14` of the owner's clan record (`0x738` − `0x724`), each
0x8c bytes, a sprite (`0x10073a80`–`0x10073a97`). That is the index the unit
markers draw their sign by, which a single-player mission sets to the clan's own
([25-sensors](../../25-sensors/evidence.md#the-unit-markers-layout)).
The line asks no clan type for it either.

**An icon piece** (`0x1009a7a0`) is a `body_text` square as wide as the piece is
tall, its `+0x88`, 19: the piece is drawn white from the pen to 19 on, its
sprite from 2 in to 2 short of the far corner, 15 × 15, in the colour handed in,
and the pen moves 19 (`0x1009a827`–`0x1009a8db`). A 32 × 32 sign is so drawn at
15 × 15.

| the object | pieces, left to right |
|---|---|
| a building (node kind 3), not the ruin `0x80002000` | `ending_text`; an icon piece with the clan's sign in the clan colour; an icon piece with the building's icon, tinted by its size class (`0x100344e0`, [41-commander](../../41-commander/evidence.md#the-building-pages-5-to-8)); an empty text box 19 wide; the end mirrored back from the pen over the box's last 6 (`0x10073b4a`–`0x10073b6d`); `ray_emitter_off`; a bar 183 wide with its name (interface `0x10` slot 41) over its life (`0x1007e980`), the text white; `ray_ending` |
| a unit, not an animal | the same, with its two icons (`0x10077120`) in place of the building's and no empty box; the end drawn back from 5 past the pen (`0x10073d7b`–`0x10073d9c`), under the emitter; and in the bar `"%s [%s]"` of its name and its head order's status (`0x10076f90`) |
| nothing, an animal or a ruin | `ending_text`, an empty text box 57 wide, the mirrored end, `ray_emitter_off`, an empty bar 183 wide, `ray_ending` |

Every kind puts its emitter at x 436, 374 + 5 + 3 × 19 or 374 + 5 + 57, and its
bar from 446 to 629 (*derived*).

So the line is not the selection's. It is a readout of what the pointer rests
on over the map (*derived*).

### The commander's map against the recordings

*Seen*, Mission 04's recording at 84 s, on 960 × 720 divided by 1.5, with the
map open over the Battle units page:
- **The title.** *Satellite map* in green over x 458.7–524.0: its middle is
  491.3 against the box's 492. It sits on a black box that ends at about 606.
- **The exit button.** A green lamp at about 612–615, and the icon's white at
  621–630.
- **The page header's exit** at 340–352 has a white lamp: the pressed variant.
- **The line under the map** is the empty one. A dark box runs from 375 to
  433, the mirrored end to about 437, the emitter to 446, and an empty bar from
  446. Nothing lies under the cursor on the map.

*Seen*, *The Field Base* at 421 s, the cursor over the base's marks at the top of
the commander's map, on 960 × 720 divided by 1.5:
- **The line reads *"SFW-2 Warrior [patrolling]"*** on a green bar, the enemy's
  second flyer, `Enm` towards whom the player's word is 0.
- **The sign** is a red emblem over x 382.7–394.7, inside the piece's
  15-wide sprite at 381–396: red, the hostile word's colour.
- **The two icons** are pale red, a small unit's `0xffff8080`: the warrior's
  crossed swords over 401.3–414.0 and the flyer's over 420.0–433.3, against
  400–415 and 419–434 as read.
- **The dark box ends at 435.3**, the emitter runs to about 446, and the bar's
  green starts at 446.7: the 436 and 446 [read](#the-line-under-the-map).

From 417 s to 420 s the same line is the empty one.
