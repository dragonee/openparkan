# Command mode — the bunker's camera and the commander's view

What the player gets by taking a bunker: a free camera over the base, the
commander panel with its icon column, and from there every unit and building.
*The Field Base* (`CAMPAIGN.00/Mission.03`) teaches it. Its tip T03_H062 says
the camera "can move in a limited radius around the Bunker", turns when the
cursor is at a side of the screen, moves on the arrows and climbs on PageUp and
PageDown. This page reads how. Capture itself is
[27-ownership.md](27-ownership.md#capture--read)'s. The panel's pages are
[41-commander.md](41-commander.md)'s. Selecting units and giving orders with the
cursor, in the world and on the map, is
[42-selection.md](42-selection.md)'s. Placing a building is
[32-builder.md](32-builder.md)'s.

**Every claim is tagged**, as in [23-economy.md](23-economy.md): *measured* is
re-derived by `openparkan verify` (`check_command_mode`, `check_command_views`),
*read* comes from the disassembly at the address given (all `iron3d.dll`),
*derived* follows from those, *seen* is the recording
`training mission 3   The field base [DW8XuX10y0U].mkv` (960 × 720), and
*guess* fits the evidence without being established.

## Three words: the mode, the view state and the camera — *read*

**The mode stack** is the interface's `CState`
([39-boarding.md](39-boarding.md#the-game-view-keeps-a-stack-of-modes--read)).
Command mode is two of its modes, and a third sits on top of them:

| mode | what | its record holds |
|---:|---|---|
| 2 | **telepresence**: driving a unit from command mode ([below](#telepresence-mode-2--read)) | the unit |
| 3 | an HQ unit's command view ([30-turrets.md](30-turrets.md#an-hq-unit-in-play--read)) | the HQ unit |
| 4 | **a bunker's command view** | the bunker |

**The level's view state word** (`+0x710`) picks the view the world is drawn
from (`0x100a1c30`, table `0x100a1c7c`):

| view state | view | who sets it |
|---:|---|---|
| 1 | the driven unit's camera (`0x1007e6a0` on `+0xaec`) | on foot, in a bot, telepresence |
| **2** | **the command camera**, the level's `+0x104` (the camera object at `+0x100`) | modes 3 and 4 |
| 3 | the outer camera, `+8` ([30-turrets.md](30-turrets.md#the-outer-camera--read-and-measured)) | `CMD_JAMES_OUTER_CAMERA` |
| 4 | the level's second camera, `+0x6c` (at `+0x68`) | the hero's loss, a level with no hero, the auto-demo, a lost network session, and a debug key ([below](#view-state-4-the-second-camera--read)) |
| 5 | the briefing's | [21-briefing.md](21-briefing.md) |
| 6 | the building's camera (`0x1007e6a0` on `+0xaf0`) | a tower's screen |

**The command camera** is a `+0x100` member of the level, one class
(`0x10036d60`–`0x10037dd0`) with two instances: `+0x100` for state 2, `+0x68`
for state 4. Its fields:

| field | what |
|---|---|
| `+0x08` | its view (World3D object type 5, interface 8) |
| `+0x0c`, `+0x10` | the field of view now, and its widest |
| `+0x1c`–`+0x24` | position x, y, z |
| `+0x28`, `+0x2c`, `+0x30` | roll, pitch and yaw handed to the view |
| `+0x34` | zoom on |
| `+0x38` | the distance it follows an HQ unit at: 30 when made, 0 when a follow starts ([below](#an-hqs-command-mode-mode-3--read-and-seen)) |
| `+0x44` | an HQ unit it follows (mode 3) |
| `+0x48` | **the building it is held around** |
| `+0x4c` | the tilt: 0 straight down, π/2 level |
| `+0x50`, `+0x54`, `+0x58` | velocity sideways, forward and up |
| `+0x5c`, `+0x60` | tilt rate and yaw rate |
| `+0x64`–`+0x74` | per axis, the time of the last update |
| `+0x78`–`+0x88` | per axis, the time its key or edge last changed |
| `+0x8c`–`+0x91` | the six keys held: left, right, forward, backward, up, down |
| `+0x92`, `+0x93` | shorten and lengthen the follow distance; only the constructor writes them, 0 (`0x10036f8c`) |
| `+0x94`–`+0x97` | the cursor at the right, left, bottom and top edge |

## Entering — *read*

**A bunker's pod opens it.** The pod's same-clan callback
([27-ownership.md](27-ownership.md#capture--read), `0x10062630`) selects the
building (`0x1007db80`), closes the wingman menu, and sends the three bunker
Types, `0x80010000`, `0x80020000` and `0x80040000`, to
`0x10062bc0(4, building, 0)` (`0x10062779`–`0x10062797`). Because a capture
always ends in that callback, **taking a neutral bunker from its pod opens
command mode at once** (*derived*).

**Nothing else pushes mode 4 from on foot** (*measured*: the twelve calls of
`0x10062bc0` and the mode each pushes). The one other push of 4 is the
commander panel's bunkers page while in mode 3, an HQ unit's view
(`0x100862b3`–`0x100862d6`). Enter, `CMD_ENTER_STATE` (730), does nothing in
view state 2 (`0x10071f08`: it acts only in view states 1 and 3, or from mode 1
or 2). So **the way back into command mode after leaving is the pod again**,
which fires only after its occupant has left and 5 s have passed
([27-ownership.md](27-ownership.md#capture--read)) (*derived*).

**A mode already on the stack is not pushed twice.** Before pushing,
`0x10062a40` looks through the stack for a record of the same mode (the same
building for 4, the same unit for 2 and 3). If it finds one it rolls the stack
back to it (`0x10062ce0`) and pushes nothing.

**Mode 0 → 4** (`0x10063ca0`, table `0x10104b18` entry 4), in order:

1. finds the player's hero record (Type mask `0x1020000`);
2. turns the outer camera off (`0x10038ad0`);
3. clears the keyboard: `World3D.dll`'s `stdClearKeyboard` drops every pending
   key and mouse message ([39-boarding.md](39-boarding.md#boarding--read));
4. clears the left button's press: its held flag `0x1010bf7c`, its moved flag
   `0x1010bf7e`, its stamp `0x1010bf80`, and `0x1010bf7d`, which nothing reads
   ([The press held down](#the-press-held-down--read));
5. **lets the hero go** (`0x10074ff0` with 0): its `+0xa2` cleared and its
   overrides all off, so it stands where it is, with no AI
   ([31-packages.md](31-packages.md#the-escape--read));
6. **holds the camera around the building** (`0x10037da0`: `+0x48` = the
   bunker, the velocities and the up and down keys cleared);
7. clears the driven unit (`+0xaec`) and makes the bunker the view's building
   (`+0xaf0`);
8. **sets view state 2**;
9. **places the camera at the bunker's record position** (`+4`, `+8`, `+0xc`)
   with roll 0, pitch 0 and **yaw π/2**, facing +y, north, whatever way the
   bunker faces (`0x10036ae0`). The tilt `+0x4c` and the zoom are not touched;
10. turns the commander panel to page 0 if it is on another (`0x10084d80`).

**The world is not paused**: nothing in the transition pauses it (*derived*).
The recording's builder walks while the camera watches.

## The camera — *read*

**Each frame** the level updates the camera of its view state
(`0x100a55c0`): state 2 runs `0x10037a50` on `+0x100`. That update:

1. works out the edge turn rates from the edge flags (`0x100373d0`);
2. steps the zoom;
3. follows an HQ unit in mode 3 (`+0x44`,
   [below](#an-hqs-command-mode-mode-3--read-and-seen));
4. sets the four edge flags from the cursor;
5. works out the velocities from the keys (`0x10037130`);
6. moves, turns, clamps and hands the frame to the view (`0x100375b0`).

**Time** is the services timer's: slot 2 the time now in ms, slot 3 the seconds
since a stamp ([35-hud.md](35-hud.md#the-message-box--read-and-measured)).
Every rate below is per real second.

### It starts where it was made

The level's set-up makes both cameras (`0x10036d60`, from `0x100a29c8` and
`0x100a29da`):
- the view: **field of view 1.04 rad, near 3, far 700**
  (`0x100364a0`; the parameter block's ~~`+0xc`, `+0x10`, `+0x14`~~ `+0x14`, `+0xc` and `+0x10` in
  that order, *corrected* 2026-12-28: `0x10036746`, `0x1003674d`, `0x1003675b`), so the camera's
  `+0x0c` and `+0x10` are 1.04. The world is drawn with a near of 0.5 all the same, its passes'
  own ([10-sky.md](10-sky.md#the-dome));
- **the tilt `+0x4c` = 1.0**, or 1.25 while the game's byte `+0xe5` is set.
  That byte also makes Esc quit the game (`0x10070e03`), so it is clear in
  ordinary play (*derived*);
- yaw π/2, everything else 0, and the follow distance `+0x38` 30.

### Keys set velocities, which ramp up and die away

`CMD_JAMES_HQ_MOVE_*` reach the game's command handler (`0x10071cd0`). In view
state 2 each sets its flag on the camera at `+0x100` (in state 4, on `+0x68`),
and the key's release clears it (`0x10072740`):

| command | key (`addition.man`) | flag | velocity |
|---|---|---|---|
| 723 `MOVE_LEFT` | keypad ← | `+0x8c` | sideways −S |
| 724 `MOVE_RIGHT` | keypad → | `+0x8d` | sideways +S |
| 727 `MOVE_FORWARD` | keypad ↑ | `+0x8e` | forward +S |
| 728 `MOVE_BACKWARD` | keypad ↓ | `+0x8f` | forward −S |
| 725 `MOVE_UP` | PageUp | `+0x90` | up +S/2 |
| 726 `MOVE_DOWN` | PageDown | `+0x91` | up −S/2 |

- **S is 125** (m/s), or 80 while `+0xe5` is set (`0x10037141`, `0x1003714b`).
- **A flag stamps its time when it changes.** While held, with t the seconds
  since the key went down, the speed is 2t × S until t passes 0.5 s, then S.
  Up and down reach S/2 the same way: t × S for the first half second, then
  S/2. Left wins over right, forward over backward and up over down.
- **With neither key of a pair held**, a velocity that is not 0 is multiplied
  each update by (0.5 − dt), dt the seconds since that axis last moved the
  camera, and set to 0 once dt reaches 0.5. At 60 updates a second that is
  × 0.48 an update (*derived*): the camera coasts to a stop within a few
  frames, faster at a higher frame rate.

**The move** (`0x100375b0`), with θ the yaw `+0x30` and dt the seconds since
that axis last moved:
- sideways: x += dt·v sin θ, y −= dt·v cos θ;
- forward: y += dt·v sin θ, x += dt·v cos θ;
- up: z += dt·v.

So at yaw π/2 forward is +y, north, and right is +x, east (*derived*).

**Each coordinate is kept above a margin.** A new x (or y) is taken only while
it is **above tan(½ field) × z** and **below the map's side** (the land
record's `+8`, [35-hud.md](35-hud.md)); otherwise that coordinate stays. The
lower bound grows with the camera's height z, not its height above ground
(*read*; at z 120 and field 1.04 it is 69 m, *derived*).

### The cursor at an edge turns and tilts it

The cursor's position (`0x1010414c`, `0x10104150`) is divided by the display's
scale (`services.dll` `IDisplay` slots 4 and 5) into the 640 × 480 layout
(`0x10037c5f`):

| cursor | flag | rate |
|---|---|---|
| x ≤ 6 | `+0x95`, left | yaw +R |
| x ≥ 634 | `+0x94`, right | yaw −R |
| y ≤ 6 | `+0x97`, top | tilt +R, up toward level |
| y ≥ 474 | `+0x96`, bottom | tilt −R, down |

- **R is 1.5 rad/s**, 0.5 while `+0xe5` is set, and **0.2 while zoomed**
  (`0x100373d4`).
- The rate ramps and dies away as the keys' velocities do: 2t × R for the
  first half second, then R, and × (0.5 − dt) once the cursor leaves the edge.
- **Under the band the edge flags keep what they held.** Cursor state 7
  (`0x10104148`) is the band: of the state setter's 27 calls (`0x100571a0`),
  one stores 7, the mouse-move handler's once the left button has been held
  0.35 s in view state 2 (`0x100714bf`,
  [42-selection.md](42-selection.md#the-band--read)). While it is up the update
  skips the four flags and goes straight to the keys (`0x10037a8f`,
  `0x10037c52` → `0x10037d53`), so a turn under way when the drag became a band
  goes on, and the cursor reaching an edge during the drag starts none
  (*derived*).
- **The yaw is not limited.** **The tilt is kept strictly between 0 and π/2**:
  a step that would reach either end is not taken (`0x10037835`).

### Height: 36 to 236 over what is below

After moving, with h the highest landscape or building surface at the camera's
x, y (`0x100a14d0`, mask 2 | 8; in view state 4 scenery and units too):
- **z below h + 36** is raised to h + 36;
- **z above h + 236** is lowered to h + 236.

So the height follows the ground as the camera moves, and a move over a roof
lifts it (*derived*). PageUp and PageDown move it within that band.

### The box around the bunker

With a building held (`+0x48`), **x and y are kept within 200 of the
building's record position**: an axis further than 200 (its difference rounded
to an integer) is set to the building's ± 200 on its side
(`0x100378a6`). So "a limited radius" is a square 400 m across
(*read*), and each axis is held separately.

*Measured*, on Mission 03: the Small Bunker (`sbunk01.dat`, Type `0x80010000`,
clan 2, neutral) stands at (1260.9, 813.9). The mission's one lode is
(−234.8, +128.8) from it, 35 m west of the box's edge, so the camera can look at
the lode but not stand over it (*derived*). The builder `tut3_b` at
(1106.6, 914.4) is inside the box.

### Zoom

`CMD_JAMES_ZOOM_MODE` (738, Z) in view state 2 toggles `+0x34`, but only while
the field is at one end: at most 0.2, or at least its widest
(`0x1007244a`). Each update then steps the field by 0.1 toward
0.2 when zoomed, or back toward the widest, stopping once past the end
(`0x10037b84`), and hands it to the view (interface `0x12` slot
10). It is per update, not per second.

### The frame

The pitch handed to the view is **π/2 − tilt** (`0x10037943`). The matrix
(`0x10037943`, as `0x10036ae0` builds it) is R_z(yaw) · R_y(pitch)
· R_x(roll) with the position in its last column, and it goes to the view's
slot 7. Its first column, (cos yaw cos pitch, sin yaw cos pitch, −sin pitch),
is the look, as in the unit cameras
([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured))
(*derived*). So:
- tilt 1.0 looks 32.7° below the horizon, tilt 1.25 18.4° below (*derived*);
- taking the field across the frame, as the briefing's is
  ([21-briefing.md](21-briefing.md)), a 4 : 3 frame's vertical half-field is
  23.2°, so the first view shows from 9.5° to 56° below the horizon and no sky
  (*derived*; the recording agrees, below).

## What command mode draws — *read*

The screens' draw (`0x1008d200`) switches on the mode; **modes 3 and 4 share
`0x1008d51c`**:

1. **The system cursor is shown** (`ShowCursor` until it counts up), when the
   display's slot 12 answers ([below](#the-displays-slot-12-the-system-cursor--read-and-measured)).
   Otherwise the game frame draws its own
   ([42-selection.md](42-selection.md#the-cursor-shows-a-state--read-and-measured)).
2. If the warbot designer is open, only the designer is drawn
   ([37-designer.md](37-designer.md)).
3. Otherwise:
   - the markers over the selected units (`0x1007d5e0`) and buildings
     (`0x1007db00`), [42-selection.md](42-selection.md);
   - **the commander panel with its icon column** (`0x100836f0` with 0 and 0):
     the resource rows, the column, the page header and the page
     ([41-commander.md](41-commander.md));
   - the satellite map in its commander's variant, (374, 63)–(640, 329) with
     its title bar at (374, 43), marking the camera in yellow
     ([35-hud.md](35-hud.md#the-satellite-map));
   - the message box, which **in view state 2 moves to (374, 352), 266 wide**
     ([35-hud.md](35-hud.md#the-message-box--read-and-measured));
   - the game's `+0x30` overlay;
   - the objectives screen, dimmed to 80% in modes 3–5
     ([35-hud.md](35-hud.md#the-objectives-screen)).

**No cockpit HUD** is drawn: that is the path of modes 0–2 and 6
(`0x1008d37f`). While cursor 8 is up, only the resource rows, the map, the box
and the objectives are drawn (`0x1008d326`). Cursor 8 is the building ghost:
of the state setter's 27 calls one stores 8, the Build row's pick as it opens
(`0x10079e74`, beside pick mode 4 or 6,
[32-builder.md](32-builder.md)), and leaving the state ends the ghost
(`0x10057ec0`).

### The display's slot 12: the system cursor — *read*, and *measured*

**The display is `services.dll`'s** (`getDisplay`, `0x10004270`, the object at
`0x100462e0`, vtable `0x1003a1f8`). Slot 12 (`0x10004c10`) answers its byte
`+0x4fe`.

- **Slot 21 sets it** (`0x10004ef0`): the argument, forced to 0 unless the byte
  slot 13 answers, `+0x4ff`, is set.
- **`+0x4fc`–`+0x500` are the current Direct3D driver's flags.** They are bytes
  `+0x18`–`+0x1c` of the 32-byte driver record at `+0x4e4`, which slot 18
  (`0x10004d10`) copies whole from the list slot 25 builds (`0x10001040`), one
  record a driver `Ngi32.dll` enumerates.
- **`+0x4ff` is a device that renders in a window.** Slot 25 sets the record's
  `+0x19` and `+0x1b` from bit `0x100000` of the driver's caps
  (`niGetD3DDriverCaps`, `Ngi32.dll:0x10005460`), which `Ngi32.dll` sets from
  bit `0x80000` of the driver record's `+0x29c` (`0x1000552d`). That word is
  `dwCaps2` of the `DDCAPS` at `+0x294`, 0x17c bytes, which `IDirectDraw` slot 11,
  `GetCaps`, fills (`0x10004e42`–`0x10004e5b`); `0x80000` is
  `DDCAPS2_CANRENDERWINDOWED`. `+0x1a`, slot 12's byte, starts 0.
- **`iron3d.dll` hands slot 21 the setting** (`0x1006151d`–`0x10061534`):
  `Iron_3D.ini`'s `[CS] FORCE_SOFTWARE_CURSOR` through `atoi`, and 1 when that
  reads 0. It is the one caller.

So **the system's cursor is used when `FORCE_SOFTWARE_CURSOR` is 0 and the
chosen Direct3D device renders in a window**; otherwise the game draws its own
(*derived*). *Measured*: the install's `Iron_3D.ini` carries
`FORCE_SOFTWARE_CURSOR=1`, so the game draws the software cursor, `new_ui1`'s
sprites ([42-selection.md](42-selection.md#the-files--measured)). Slot 12 has
36 readers in `iron3d.dll` (*measured*, a scan for its call after `getDisplay`).
Among them: the cursor setter's eight cases for a state with a cursor object
call `SetCursor` with its handle only when it answers (`0x10057294`–
`0x10057606`); the software draw returns at once when it does (`0x1005706c`);
the screens' draw shows or hides the system cursor by it as a cursor mode
starts or ends (`0x1008d22c`–`0x1008d535`, eight); and a tooltip stands 12
under the cursor with the system's and 16 with the game's own (`0x1009b9d5`,
[37-designer.md](37-designer.md#the-buttons--read-and-seen)).

### The press held down — *read*

The left button's state lives in four globals the game's listener keeps
([42-selection.md](42-selection.md#the-mouses-way-in--read)):

| global | written | read |
|---|---|---|
| `0x1010bf7c`, held | 1 as it goes down (`0x100714d7`), 0 as it comes up (`0x10070b74`) | the band's test (`0x10071488`) |
| `0x1010bf7d` | 0, by the transitions alone | nothing |
| `0x1010bf7e`, moved | 1 by any mouse move (`0x10070ad2`), 0 as the left or right button goes down (`0x100714de`, `0x100716b8`) and as the game frame starts (`0x1005e72d`) | nothing |
| `0x1010bf80`, the press's stamp | the time as it goes down (`0x100714f1`), 0 as it comes up and while cursor 8 is up (`0x10071433`) | the band's 0.35 s (`0x1007149f`) |

**Every transition into a command view clears all four**: 1 → 3, 2 → 3, 3 → 3,
0 → 4, 4 → 4, 2 → 4, 6 → 4, 6 → 3, 3 → 4, 4 → 3, and 7 → 3 and 4
(`0x10063a3a`, `0x10063c0e`, `0x10064920`, `0x10063cd6`, `0x10063e0d`,
`0x10063f5f`, `0x100641ca`, `0x100642ca`, `0x10064893`, `0x100647f8`,
`0x10064752`; *measured*, the eleven writers of `0x1010bf7c` among them). A
click that moves the view, as a bunker row's *Strategic control* does, runs
inside the press's own handler, after it set the held flag
([42-selection.md](42-selection.md#the-mouses-way-in--read)), so **a press made
before a transition grows no band**, the click that made it among them
(*derived*).

## View state 4: the second camera — *read*

The level's second camera (`+0x68`, view `+0x6c`) is the command camera's class,
made beside it by the level's set-up: outside the auto-demo with the very
arguments the command camera is made with next (`0x100a29c8`, `0x100a29da`),
so with its field, 1.04, and its near and far planes, 3 and 700; in the
auto-demo over the player clan's base (`0x100a295e`). What draws from it is view
state 4, which six sites set:

| where | when |
|---|---|
| `0x100a4e50`, from the unit record's removal (`0x10075612`) | **the player's hero is lost**, just before the game's own fail (`0x100618a0`) |
| `0x100a4e50`, from the level's set-up (`0x100a3da8`) | the level has no hero: the camera over the player clan's base |
| `0x100a4e50`, from the game's message callback (`0x1005fb05`) | a network session is lost, the state word set to 2 ([34-progression.md](34-progression.md#after-the-outcome--read-and-measured)) |
| the level's set-up, `0x100a2971` | the auto-demo (the game's `+0xe5`): the camera made over the player clan's base |
| the demo's director, the game's `+0x3c` (`0x1002c620`, run only while `+0xe5` is set, `0x1005ec35`) | it drives the player clan's units by turns, and between them draws from the camera (`0x1002c673`, `0x1002c6e0`, `0x1002c73e`, `0x1002c795`, `0x1002caa7`) |
| the game listener's `WM_SYSKEYDOWN` handler (slot 8, `0x10071710`; `0x104` reaches slot 8 at `0x100a0f1f`), Alt+D, `0x44` | only with `Iron_3D.ini`'s `[CS] DEBUG_KEYS_ON` set (the game's `+0xea`, `0x1005c742`): Alt+D places the camera 25 south of the hero and 20 above it (`0x10071898`–`0x100718be`), sets state 4 and the level's `+0xaf5` (`0x100719be`, `0x100719c6`); again, it puts the last state back (`0x100a4f70`) and clears `+0xaf5` |

*Measured*: the install's `Iron_3D.ini` carries no `DEBUG_KEYS_ON`.

**The camera's update** (`0x10037a50`, on the camera of the view state,
`0x100a55c0`) in state 4 runs only in a network game or with `+0xaf5` set
(`0x10037a70`–`0x10037a82`), and then only the edges, the keys and the move: no
zoom and no following. The level's constructor writes `+0xaf5` 0
(`0x100a1291`); the debug key is its one other writer. So **in single play the
second camera holds still** (*derived*).

**Where the hero's loss puts it** (`0x100a4e50`, with the unit's record):
- the hero object's kind-2 world matrix (`IGameObject` slot 8) is copied whole;
- its height, element 11, is replaced by the highest surface at its x, y that
  the level's query finds with its three flags set, mask `0x41a` — landscape,
  buildings, scenery and units (`0x100a14d0` with 1, 1, 1) — plus **16**
  (`0x100e5c8c`);
- the camera is let go (`0x10037dd0`) and the matrix handed to its view as it is
  (slot 7 with kind 2, `0x10036c10`); view state 4 is set.

The view looks along the matrix's first column (*The frame*, above), so the
camera stands 16 over where the hero fell, **level, looking along the hero's own
x axis**, its right-hand side (*derived*); with no record it takes the matrix
kept at `0x1010c490`, moved to the player clan's base (`0x100a4e81`). The
mission has failed by
then, and what the panel then shows is [34-progression.md](34-progression.md#after-the-outcome--read-and-measured)'s.

## Input — *read*, and *measured*

**In play the game's commands come from `addition.man`.** The game loads four
binding files into its `+0x28` table, in order `table_1.man`, `table_2.man`,
`hero.man` and `addition.man` (from `0x1005ce90`); each load returns
its group's index (`0x1003ac00`). A window message the interface's handlers do
not take ([39-boarding.md](39-boarding.md)) goes to `0x10071c10`, which looks
its key up in **group 3**, `addition.man` (`0x10071c5a`): a key-up (`0x101`,
`0x105`, `0x202`, `0x205`, or `0x484`–`0x4a3`) goes to the release handler
`0x10072740`, anything else to the command handler `0x10071cd0`. It does
nothing during a briefing or while `+0xe5` is set. Nothing on the way asks
whether the key was already down, so a key-down the system repeats while the
key is held reaches the handler as the first did
([32-builder.md](32-builder.md#turning-it)).

*Measured*: **`ui_hq.man`'s eight rows are all in `addition.man`** (31 rows):
the six camera moves and `CMD_JAMES_BASE_ROTLEFT` / `_ROTRIGHT` on comma and
dot. `ui_hq.man` is named only where the four `ui_*` files are loaded together
(`0x10004434`, `0x10004af3`, `0x10068dd9`; not followed), not on the path of
the play dispatch (*read*).

**What the keys do in view state 2** (the command handler's cases):

| command | in view state 2 |
|---|---|
| 723–728 camera moves | as above |
| 738 `ZOOM_MODE` (Z) | zoom, as above |
| 35 `CMD_CAMERA_INFRARED` (N) | the command camera's infrared, in states 2 and 3 |
| 741, 742 `BASE_ROTLEFT` / `_ROTRIGHT` (, .) | turn the building being placed by 0.05 rad, in the commander's place modes 4 and 6 ([32-builder.md](32-builder.md)) |
| 739 `SATELLITE_MAP` (M), 731 `MISSION_OBJ` (F12), 729 `PAGER` (F2), 749 `HELP` (F1), 748 `GAME_MENU` (F3) | as elsewhere |
| 730 `ENTER_STATE` (Enter) | nothing |
| 735 `ROLLBACK_STATE` (Esc) | **rolls the mode back** ([below](#leaving--read)) |

**The hero's own table does not move it**: it has been let go (step 5 above)
(*derived*).

**Alt and a letter turn the panel's page** (*read*). A key held with Alt comes
as `WM_SYSKEYDOWN`, which the window message routine hands the listeners' slot 8
(`0x100a0f13`–`0x100a0f1f`); the game's (`0x10071710`), with mode 4 or 3 at the
stack's front, turns the page by the key (table `0x10071a08`) and opens the
column at once (`0x10084d80` with the page and 1, then `0x10083c20`,
[41-commander.md](41-commander.md#the-lock-the-column-slides-in-and-out)):

| keys | page |
|---|---|
| Alt+W | 1, battle units |
| Alt+C | 2, transports |
| Alt+B | 3, builders |
| Alt+R | 4, the research centre |
| Alt+P | 5, the factory |

No button's enabled flag is asked. The handler answers 0, so the key goes on to
the bindings as well (*derived*). Its other keys, Alt+D and Alt+F, act only with
`DEBUG_KEYS_ON` ([View state 4](#view-state-4-the-second-camera--read),
[Alt+F](#altf-the-debug-monitor--read)).

**Esc** has a second reader, and it reads the key first (*read*). The window
message routine (`0x100a0e30`) hands a message to the input listeners before
the bindings, in every view state but 0 (the level's `+0x710`, `0x100a0e71`):
a key-down, `0x100`, goes to the listener chain's slot 0 (`0x100a0eb8`), which
asks each listener in turn and stops at the first to answer 1
(`0x100709f0`); only when none does is the same message passed on to
`0x10071c10` (`0x100a0fe5` → `0x100a0fe7`), whose lookup gives 735. The game's
own listener (vtable `0x100e6490`, registered at `0x10070d5c`) has at slot 0
the handler `0x10070db0`, which this page and its neighbours have called the
character handler. **It is the key-down handler**: it takes two arguments,
the key-down's `wParam` and `lParam` (`ret 8`), and switches on the virtual-key
code, `0x13` (`VK_PAUSE`) to `0x91` through its index at `0x10071168`.
`VK_ESCAPE` is `0x1b` and the digit keys are their characters, which is why the
name fitted. The character itself, `WM_CHAR` (`0x102`), goes to slot 2,
`0x100711f0`, a different handler. So in command mode the key-down handler
answers Esc in this order, taking the key at the first that applies (from
`0x10070dea`), and Esc leaves only when none applies:
1. the pause; quitting with `+0xe5` set or once the mission is over
   ([34-progression.md](34-progression.md#after-the-outcome--read-and-measured));
   the help screen; the briefing;
2. an open objectives screen closes;
3. cursor 8 is put away (`0x1008fb00`);
4. a shown message box is hidden (729);
5. the wingman menu has the tilde's 740, which closes it or, with wingmen picked,
   goes on to their orders ([31-packages.md](31-packages.md#the-wingman-menu-from-first-person--read-and-measured));
6. in mode 0, the game menu opens (748);
7. **in view state 2, an open satellite map closes** (`0x10071027`);
8. **in view state 2, a panel on a page other than 0 turns to page 0**
   (`0x1007104b`).

Otherwise the key is not taken (`0x10071088` answers 0) and the binding has it.
Steps 2, 4, 5, 7 and 8 are skipped while the game menu, mode 7, is on the stack's
front (the `0x10044190` tests). So **Esc in command mode peels those back one
press at a time before 735 leaves** (*read*), and **Mission 04's recording shows
the same** (*seen*): from an HQ's command view, one Esc a second closes the map,
then the page, then leaves ([below](#leaving)). The objectives screen, a
building being placed and a message box on screen come off first, in that
order, in every view.

### Alt+F: the debug monitor — *read*

**Alt+F shows and hides a block of green text at the bottom left: counters, the
frame rate and the names of the view's states.** It changes nothing in the
world, the camera or the draw of the scene. The install never sets
`DEBUG_KEYS_ON`, so a player never sees it.

**The key.** In the same `WM_SYSKEYDOWN` handler, `0x46` with the game's `+0xea`
set (`0x100717de`–`0x1007181c`) flips the first byte of one object and answers
1, so the key goes no further (*derived*). Without `+0xea` it answers 0.
- **The object** is kept at `0x1010b5cc` and handed out by `0x10059d30`. It is
  made at the game's set-up only when `+0xea` is set (`0x1005cbef`,
  `0x10059d40`, 0x1c bytes), with the byte cleared (`0x1005cbf9`), so the
  monitor starts hidden. It is freed at `0x1005f06e`.
- **The rest of it** is a map of six switches and a list of text lines. The
  switches are 0 to 5, `debug_info`, `all_map`, `camera`, `render`, `window`
  and `gameplay`, which its constructor reads from `debugmon.cfg`'s
  `predefined` (`0x10059ef0`). *Measured*: no file of that name is in the
  install.

**The byte has two readers.** The accessor `0x10059d30` has 11 calls, and the
global it returns is touched by the accessor and the object's making and
freeing alone (six sites), and the accessor's address is nowhere in the module
as data. Of the 11 calls:
- **Alt+F's own** read, at `0x100717f2`, with its two writes;
- **the game's draw**, after the interface in each frame
  (`0x10060bea`–`0x10060c69`). With the byte set it has the object compose and
  draw its lines (`0x1005a480`), then empties the list.

None of the object's own routines reads the byte. The other six calls are the
set-up's clear, the list's use by the mode stack's line (`0x100625a8`), and
switch 1, `all_map`. That switch is read at `0x10034833` and `0x100776ed`, where
it lets a test of what a clan sees (`0x1007e660`) pass. The character handler's
D toggles it, also only with `+0xea` (`WM_CHAR`, `0x100712ad`), and so every unit
and building is marked on the map
([The other debug keys](#the-other-debug-keys--read)). The sweep's control is
Alt+F's three calls, which it finds beside the others.

**What it draws** (`0x1005a9e0`, `0x1005b190`). The text is green,
`0xff00ff00`, at x 5 on the 640 × 480 layout, its lines rising one by one from
y 460. In order:
- in a network game (`+0xe4`) *"Net (bytes/sec): %d"*;
- *"Objects"*, *"Buildings"*, *"Bots"*, *"Bullets"*, *"Cameras"* and
  *"Research trees"*, each with its count;
- *"Current FPS"*, taken over each ten frames, and *"Average FPS"*;
- a rule of `=`, then the lines the frame gathered:
  - the view state by the game's own names (the level's `+0x710`, table
    `0x1005a810`): 1 *TURRET*, 2 *HQ*, 3 *OUTER*, 4 *SPECTATOR*,
    5 *BRIEFING*, 6 *BUILDTURRET*;
  - the `CState`'s mode, *FREE_MODE*, *SELECT_ATTACK_TARGET_MODE* and the
    rest (`0x1010c388`);
  - its state, *STATE_NOTHING*, *STATE_MECH_SELECTED* or
    *STATE_BUILD_SELECTED* (`0x1010c384`);
  - the mode stack (`0x10062440`).

### The other debug keys — *read*

**`DEBUG_KEYS_ON` opens seven more keys, and every one of them is a developer's.**
None changes what the world does. D shows every unit on the map, W draws the scene in
wireframe, Scroll Lock stops the keyboard, and the other four draw the AI's and the
navigation mesh's workings. The install never sets the key, so a player has none of
them, and openparkan has none either.

**Where they are.** The character handler (`WM_CHAR`, slot 2, `0x100711f0`) first
takes R and L after a failure ([34-progression.md](34-progression.md#after-the-outcome--read-and-measured)).
Any other character, with the game's `+0xea` set, goes through a second table
(`0x1007124c`; index `0x100713d8`, targets `0x100713bc`, characters `0x44` to
`0x77`): D, I, O, P, W and `[`, upper and lower case alike, and nothing else. Each
answers 1, so the key goes no further. The key-down handler (slot 0) has one more,
Scroll Lock (`0x91`, `0x1007105c`).

| key | what it reaches | what it does |
|---|---|---|
| D | the debug monitor's switch 1, `all_map` (`0x100712ad`; `0x1005a8b0`, its one call) | **every building and unit is marked on the map.** The switch's reader (`0x1005a850`) has two calls, the map's buildings and its units (`0x10034833`, `0x100776ed`), and with it on each skips the test of what the player's clan sees (`0x1007e660`) |
| W | the scene camera's flag `0x10`: the level's `+0`, slots 20 and 13 (`0x100712c2`; `0x10035c80` tests it, `0x10035ca0` sets it, `0x10035cc0` clears it) | **wireframe.** `CCamera`'s setter hands the bit to its buffering camera (`Terrain.dll:0x10084a88`, that object's slot 25 → `+0x228`). That camera then draws with `D3DRS_FILLMODE` 2 and fog off, and puts both back after (`0x10081c1e`, `0x10081d74`). The interface pass's other call fills the 640 × 480 layout black with the fill mode solid (`0x10060929`–`0x100609cb`) |
| I | `Behavior.dll`'s `PressDebugKey` with 1 (`0x10071275`) | `Behavior.ini`'s `ShowVectors` and `ShowMessage` step through off, the vectors, the vectors with their messages, and off again (`Behavior.dll:0x10002ff2`–`0x10003036`) |
| O | `PressDebugKey` with 2 | `NoZBuffer` flips (`0x10002fd6`), and so does `ArealMap.ini`'s `HallWay_NoZBuffer` (`ArealMap.dll:0x10013f39`) |
| P | `PressDebugKey` with 3 | `ShowAreals` flips (`0x10013f24`) |
| `[` | `PressDebugKey` with 4 | `Areal_NoZBuffer` flips (`0x10013f0f`) |
| Scroll Lock | the game's `+0x44` object's byte `+0x24`, then `World3D.dll`'s `stdLockKeyboard` or `stdUnlockKeyboard` (`0x10044d30`) | **the keyboard locks.** With the lock on, `World3D.dll`'s handler of a key going down drops it (`0x10010f04`–`0x10010f0b`) |

**`PressDebugKey`** (`Behavior.dll:0x10002fa0`, the export `iron3d.dll` imports for
these four keys and calls nowhere else) logs *"Pressed "* and the number. It does
nothing more unless `Behavior.ini`'s `UseDebugKey` is set (`0x10066bc8`, written only
by the file's reader, `0x100034d9`). The install's file sets it to 1, so in the
shipped game `DEBUG_KEYS_ON` is the one gate shut. Then it hands the same number to
`ArealMap.dll`'s `ShowDebugVector` (`0x10013f00`), which flips one switch for each of
2, 3 and 4, and does nothing for 1. The six switches are first read from the two
`.ini` files (`Behavior.dll:0x10003080`, `ArealMap.dll:0x10013f50`). The install's files
set five of them to 0. `ShowMessage`, which `Behavior.ini` does not name, stays at the 0
it starts with.

**What the switches draw, and only here.** The interface pass calls the debug pass
(`0x100611e0`) only with `+0xea` set (`0x10060a86`–`0x10060a9c`). That pass:

- sends message `0x67` to the level's `+0xae8`. `ArealMap.dll` answers `0x67` at slot 2
  of the vtable `0x10039810` (`0x1001fe00`): with `ShowAreals` on it draws each areal
  in turn through slot 61 of the same vtable (`0x10021340`). The draw that slot calls
  reads `Areal_NoZBuffer` (`0x100212c2`, `0x10021310`), and the hall ways' draw reads
  `HallWay_NoZBuffer` (`0x1000af32`, `0x1000b017`). With either on, that draw has the
  depth test off (`D3DRENDERSTATE_ZENABLE`, 7, to 0);
- sends `0x131` to the behaviour of every object the world lists under classes 3 and 4
  (`0x1006125a`, `0x100612aa`). The behaviour's message slot (`Behavior.dll:0x10005880`,
  slot 2 of `0x10059250`) draws its vectors on `0x131` only with `ShowVectors` on
  (`0x10005b2e`, `0x100073a0`). Those are lines in red and green, with fog off, and
  `NoZBuffer` turns the depth test off for them (`0x10007810`). `ShowMessage` adds a
  line of text in a colour by the behaviour's slot 17 (`0x10007faa`–`0x1000801d`).

So **`ShowVectors`, `ShowMessage`, `NoZBuffer` and `ShowAreals` draw nothing without
`DEBUG_KEYS_ON`**, whatever the files say. `ShowVectors` and `ShowAreals` are each read
once, on the debug pass's two messages (`0x10005b2e`, `ArealMap.dll:0x1001fe38`). The
other two are read only inside the vector draw: `ShowMessage` twice and `NoZBuffer`
four times. A sweep of nine modules for the two messages passed in a register finds
three sends, `0x67` once and `0x131` twice, all three in the debug pass. Whether the
areal and hall-way draws, which read the other two depth switches, run on any other
path was not followed.

**Every reader of the gate** (*measured*). The game's byte `+0xea` is touched 12
times in `iron3d.dll`. Two are writes: the constructor's 0 (`0x1005c51e`) and the
file's key (`0x1005c742`). The ten reads are:

- Alt+D and Alt+F (`0x1007182b`, `0x100717e3`);
- the character table and Scroll Lock (`0x1007124c`, `0x1007105c`);
- the monitor's making and its draw (`0x1005cbe7`, `0x10060bdc`);
- the two map routines' `all_map` (`0x10034820`, `0x100776d6`);
- the wireframe's black fill (`0x10060911`);
- the debug pass (`0x10060a86`).

The sweep's control is Alt+D's and Alt+F's reads, known before it, which it finds
among the others.

**The monitor's other five switches have no reader.** `debug_info`, `camera`,
`render`, `window` and `gameplay` are read from `debugmon.cfg` and never asked. The
switch reader's two calls both pass 1, and the toggle's one call passes 1, from D.
Neither routine is called from inside the monitor's own code.

**The engine** needs none of it. The install does not set the key, and openparkan
adds no debug keys.

## Leaving — *read*

**Mode 4 → 0** (`0x10063d60`, on 735's rollback `0x10062ff0`):

1. finds the hero record and turns the outer camera off;
2. **takes the hero back** (`0x10074ff0` with 1);
3. clears the selection (`0x1007d270`);
4. makes the hero the driven unit, clears the view's building, **sets view
   state 1**;
5. lets the camera go (`0x10037dd0`: the building, velocities and up and down
   keys cleared);
6. clears the `CState`'s `+0x31`, stamps its `+0x2c` with the time, and clears
   the keyboard.

**The hero is where it was, in the bunker's pod**, as after the factory screen
([36-factory.md](36-factory.md#what-the-controls-do--read)) (*derived*). The
camera keeps its tilt and zoom for next time; the next entry puts it back over
the bunker facing north.

**Between command views.** 4 → 4 (another bunker, `0x10063df0`) selects the new
bunker, re-places the camera over it and holds it there. 4 → 3 (`0x100647e0`)
does the same for an HQ unit, which it also lets go, and 3 → 4 (`0x10064880`) places
and holds the camera without selecting anything: after an Esc from an HQ's view the
HQ is still the selected one. 4 → 4 and
4 → 2 also send the bunker being left interface `0x201` slot 9 with (`0x20`, 1)
and its object message (6, 7, 0).

### What a bunker's guns do in command mode — *read*

**The pair hands a building's guns to its AI.** A record's `+0x54` is its
object's interface `0x201` (the bind, `0x1007e4bc`), the `Wizard.dll` object
whose slot 9 (`0x10002070`) the take writes the words through
([Telepresence](#telepresence-mode-2--read)): mask `0x20` is the word `+0x20c`,
group 4 — the turret, the guns, the arms and the builder — and the fight
module's flags `0x20` and `0x40`, and 1 gives it to the AI. Message (6, 7, 0)
sets the Wizard's mode to the AI's ([31-packages.md](31-packages.md#the-escape--read)).

**It is the pair that takes a tower's guns back.** Every write of that word and
every mode message in the mode handlers (*measured*, as a scan of `0x10062000`–
`0x10065000`) pairs up:

| handler | the building | slot 9, mask `0x20` | message (6, 7, *p*) |
|---|---|---|---|
| into 6, a tower's *Manual*: 0 → 6, 2 → 6, 3 → 6, 4 → 6 | the tower entered | 3, the player's (`0x10064020`, `0x1006435c`, `0x1006422b`, `0x1006411b`) | 1 |
| out of 6: 6 → 0, 6 → 2, 6 → 3, 6 → 4 | the tower left | 1, the AI's (`0x100640ab`, `0x100643dc`, `0x100642a2`, `0x100641a2`) | 0 |
| 4 → 4, 4 → 2 | the bunker left | 1 (`0x10063e38`, `0x10063ec7`) | 0 |

No handler into mode 4 sends a bunker anything, and none but the four into 6
sends a building the player's pair. **Every object starts in the AI's mode**:
`World3D.dll`'s `CreateObject` (`0x10007cb0`), through which `ArealMap.dll`'s
`CreateObjectFromScheme` makes every placed and every built building and unit
(`ArealMap.dll:0x1001556a`), sends it (6, 7, 0) (`0x10007db3`). A building's
words are the Wizard constructor's 0, which follow the mode, until a handler
into mode 5 or 6 writes one: of the 20 word writes in `iron3d.dll` with a
constant value (*measured*, a scan for slot 9's call), 12 are the mode
handlers' above and the two into mode 5 (mask 1, `0x10064485`, `0x10064550`),
and 8 the take's, a unit record's (`0x10074ff0`).

So **a bunker's guns are its AI's all through command mode** (*derived*): while
it is the command view's building they aim and fire on their own, as any
building's with guns do once its clan is not neutral
([29-weapons.md](29-weapons.md#how-the-ai-fires--read)), and the pair 4 → 4 and
4 → 2 send the bunker left only says so again. It would matter only for a bunker
whose guns the player had been handed, which nothing does.

## Telepresence: mode 2 — *read*

T03_H07 calls it "manual control of a warbot". **A unit page's three buttons
push mode 2** (`0x100848b0`–`0x10084966`), each for a unit that passes the
boardable test (`0x10076d30`) and whose current order is not 24,
`ORDER_ROBOT_UPGRADE`:

| button rectangle | auto-driver level `+0x9c` |
|---|---|
| `+0x534` | 0: movement, turret and guns the player's |
| `+0x550` | 1: movement to the AI |
| `+0x56c` | 2: movement, weapons and shields to the AI |

The levels are [31-packages.md](31-packages.md#the-escape--read)'s. The
button's layout and art are [41-commander.md](41-commander.md)'s. A fourth
button (`+0x588`) is shown for an HQ unit and pushes mode 3.

**What each level hands the AI** (*read*). Taking a bot (`0x10074ff0` with 1,
`0x10075027`–`0x100750c9`) writes the unit's `Wizard.dll` words through its
slot 9 (`0x10002070`: mask bit 0 → `+0x200`, 1 → `+0x204`, 4 → `+0x208`,
5 → `+0x20c`, 6 → `+0x210`, 7 → `+0x214`, 8 → `+0x218`, 9 → `+0x21c`), each
3 for the player, 1 for the AI and 0 to follow the mode message 7 sets. The
Wizard (`0x10003890`) then gives each side its bits: the behaviour's mode word
bit 2 from `+0x200`, which the mode set makes flag `0x10`, movement; bits 4 and
8 from `+0x20c`, flags `0x20` and `0x40`, the fight module; bit 1 from `+0x204`
(not followed); each component by its power group (interface `0x204`
slot 9, [29-weapons.md](29-weapons.md#who-may-drive-a-units-guns--read)) — 4,
the turret, guns, arms and builder, from `+0x20c`; 5, shields and armour, from
`+0x208`; 2, camera, radar and seeker, from `+0x210`; 0 from `+0x214`; 3, the
engines, from `+0x218`; 1 from `+0x21c`; and the unit's own rows (component −1)
their input bit from `+0x200` and their fire bit from `+0x204`
(`0x10003a67`–`0x10003a9a`).

| level | `+0x200`: the unit's rows, movement | `+0x20c`: turret and guns, fight | `+0x208`: shields | `+0x210`, `+0x214` | mode (message 7) | `+0xa2` | turret lock (179) |
|---:|---|---|---|---|---|---|---|
| 0 | player | player | player | player | 1, player | 1 | 1 |
| 1 | **AI** | player | player | player | 1, player | 1 | 0 |
| 2 | **AI** | **AI** | **AI** | not written | **0, AI** | 0 | 0 |

So **level 1 gives the AI the walk**: the behaviour's flag `0x10` is on, so its
unit takt runs the unit's orders and walker, and the player's movement rows
take no input; the turret, guns, shields, sensors and engines stay the
player's, the fight module off. **Level 2 gives the AI the unit**: movement,
turret and guns with the fight module, shields and armour, and by message 7
with 0 every word left to follow the mode: `+0x204`, the engines' and group
1's. The two words level 2 does not write, `+0x210` (camera, radar, seeker) and
`+0x214`, keep what was last written: 1 after a letting-go, which writes 1 into
every word (`0x10075131`), and 3 when the key steps a driven unit from 1 to 2,
so the sensors then stay the player's. Before its first take a unit's Wizard
has been through three hands: its constructor writes every word 0 and the mode
1 (`Wizard.dll:0x10001992`–`0x100019eb`); `World3D.dll`'s `CreateObject` sends
every object it makes the AI's mode, (6, 7, 0) (`0x10007db3`); and the unit
record's bind lets the unit go (`0x10074d8d`: every word 1 and message 7 with 0)
when the third byte of its object id is the level's `+0xad4` — in single play
every unit ([Which units the bind lets go](#which-units-the-bind-lets-go--read-and-measured)).
So a take at 2 leaves those two words to the AI. The player rides along in the
unit's cockpit. The hero ignores the level: its take gives every word 3
(`0x10075018`). `CMD_JAMES_AUTO_DRIVER` (744) steps the level 0 → 1 → 2 → 0 and
takes the unit again at the new one (`0x10075fc0`).

**Mode 4 → 2** (`0x10063e90`): clears the selection and selects the unit; sends
the bunker the (`0x20`, 1) and (6, 7, 0) above; **takes the unit**
(`0x10074ff0` with 1); lets the camera go; makes the unit the driven unit,
clears the view's building, **sets view state 1**; clears the `CState`'s
`+0x31`, stamps `+0x2c` and clears the keyboard. The screens then draw mode 2
as on foot: the cockpit HUD for the unit.

**Mode 2 → 4** (`0x10063f30`, on Esc's rollback): turns the outer camera off,
clears the selection and the four globals, clears the keyboard, **lets the unit
go** (with 0), clears the driven unit, makes the bunker the view's building,
**holds the camera around it again without moving it** (`0x10037da0`), **sets
view state 2** and redraws the panel's page. So the camera is where the player
left it. The same cell takes a unit driven into another bunker's pod to that bunker's
view ([27-ownership.md](27-ownership.md#what-the-modes-show--read)).

**There is no mode 2 → 0 or 2 → 1** in the table: telepresence always returns
to its command view, and so does the unit's death, the unit record's removal
rolling the stack back in modes 1, 2, 5 and 7 (`0x100755a9`), and the loss of its
turret, which the end of the next frame sees
([39-boarding.md](39-boarding.md#what-the-frame-rolls-back--read)). Nor is there
a 1 → 4: its table entry is 0, and `0x10062bc0` calls the entry without a test,
so the game does not expect a driven bot in a bunker's pod (*derived*; large
bots are not routed to pods, [27-ownership.md](27-ownership.md#capture--read)).

### A take empties the order list — *read*, and *seen*

**The behaviour drops every order when its movement changes hands.** Each write of
the Wizard's words, and each message 7, ends in the routine that hands the
behaviour its mode word (`Wizard.dll:0x100020d3`, `0x10001d10` → `0x10003890` →
`IBehaviour` slot 10, `Behavior.dll:0x100067b0`). That setter works flag `0x10`,
movement, out of bit 2 and compares it with what it was (`0x1000687b`–`0x10006880`).
**Where it has turned over, either way, on a unit with a machine** (`+0x70`), it
stops the walker, then empties the order list (`0x1000689f`–`0x100068ab`: the array
at `+0xa10`, its slot 1, `0x10020230`, which zeroes the count) and the task stack
(`0x100068b4` → `0x10017c20`). It is the pair a capture runs on a building
([16-research.md](16-research.md#a-centre-captured-upgraded-or-destroyed--read)).
What the stack was doing of its own accord, an attack on whoever fired among it,
goes with the orders. The escape of a unit let go on a building is put in after
(`0x10006f48`).

| | flag `0x10` | the unit's orders |
|---|---|---|
| taken at level 0 from its AI | on → off | **emptied** |
| taken at level 1 or 2 from its AI, and let go from there | stays on | go on |
| Y from 0 to 1 | off → on | emptied, with whatever came in at 0 |
| Y from 2 to 0 | on → off | **emptied** |
| let go from level 0 | off → on | emptied, with whatever came in at 0 |

So **a unit the player has driven reads *no order***, from the moment it is taken
until it is ordered again: its status line is the head of that list, and the empty
list's is 6180 ([31-packages.md](31-packages.md#the-orders--measured)). An HQ's
3 → 1 writes level 0 before its take, so leaving an HQ's command view always empties
the HQ's list; boarding it does too, unless its record holds 1 or 2.

*Seen*, `training mission 4   teleport`, the HQ's line on the Battle units page read
every 2 s and its orders frame by frame:

| time (s) | the HQ | what the player does |
|---|---|---|
| 78.0 | *[no order]* in its cockpit | boarded |
| 83.5–88.0 | *[no order]* on its page | |
| 88.5 | *[standing]* | a click on *Standby* |
| 92.5 | ***[patrolling]*** | a click on the *Small Generator* on the satellite map, under the guard cursor |
| 92.5–158 | *[patrolling]*, in every one of the 33 samples | selects the TFW-2 Warrior at 108 s, gives no order |
| 159.8 | ***[no order]*** in its cockpit, the first frame of it | Esc, at 159.0 the page and then the view |
| 162.0 | *[no order]* on the hero's target panel | on foot beside it |

The line changes across the take and nowhere else, with no order given in between.
That the letting-go at 78.4 empties it as well cannot be told there: it was empty.

### Which units the bind lets go — *read*, and *measured*

**An object id carries the player number it was filed under.** `World3D.dll`'s
queue files every object it is given under a player number below 8 (slot 2,
`0x100055f0`) and makes its id from it: the object's class in bits 24–27 with
bit 28 set, **the player number in the third byte**, bits 16–23, and its index
in that player's table in the low 16 bits (`0x10005633`–`0x10005659`).
`GetIGObject` (slot 11, `0x10007860`) takes the player back from the third byte
and refuses one of 8 or more (*"GetIGObject: Illegal player number"*).

**This machine files what it makes under its own number.**
- `CreateObjectFromScheme`, which makes every placed and every built unit and
  building, hands `AddObjectToGame` `GetNetPlayerNum()` (`ArealMap.dll:0x10015dc9`–
  `0x10015dd0`; the add, `World3D.dll:0x10007f24`).
- `iron3d.dll`'s own `AddNewObjectToGame` calls pass the level's `+0xad4`
  (`0x100a24b5`, `0x100a4334`, `0x100a43e4`) or `GetNetPlayerNum()`
  (`0x10039249`); two more pass a register not followed (`0x100366b4`,
  `0x100a2322`).
- Only a network game's mirrors come under another player's number
  (`AddMirrorObjectToGame`, `AddNewMirrorToGame`).

**`+0xad4` is that number.** `stdInitGame` hands back `GetNetPlayerNum`'s word
(`World3D.dll:0x1001418d`–`0x10014196`, the global `0x100a5940`), and the game
stores it in both `+0xad4` and `+0xad0` (`0x1005cbd4`, `0x1005cbe1`): **the
level's player number and the player's clan are one number.** The queue's
set-up writes it 0 (`0x100053bf`); only a network game's host data writes
another (`0x100072b8`, `0x100098c1`).

*Measured*, the control: over the 22 single-play missions (the 20 campaign
missions and `Single.01`–`02`) the hero belongs to clan 0 and the one player
clan stands at index 0; the six `Multi` maps place heroes of clans 0 and 1, 0
to 2 and 0 to 3, one a player clan each, as a player's number would name them.

So **in single play the bind lets every unit go** (*derived*): every one of the
249 units the 22 missions place — 55 of the player's clan, the 22 heroes among
them, 144 of enemy clans, 28 of nature clans and 22 of neutral ones — and every
unit a factory makes, gets every word 1 and the AI's mode as its record is
bound. In a network game it lets go the units this machine made and not the
mirrors of another player's.

### Where the level is kept — *read*

**The level is the unit record's `+0x9c`, and it stays there between takes.**
The take reads it (`0x10075027`, `0x10075072`, `0x100750d0`), and letting go
(`0x10074ff0` with 0, `0x1007510c`–`0x1007514f`) does not write it. A sweep of
`iron3d.dll`'s code for stores through displacement `0x9c` (`analysis/pe.py`)
finds 64. Of them, 48 go into stack locals, 6 are `fst`s in a float routine
(`0x100cdc43`–`0x100ce891`), one goes into a building record's own field
(`0x10032f27`) and one into a string table (`0x100b7308`). **Eight reach a unit
record** (the ten `mov`s through a register are re-derived by
`check_command_mode`):

| where | writes | when |
|---|---|---|
| `0x1007e2bf` | 2 | the base record's constructor (vtable `0x100e6548`) |
| `0x10074dd2` | 0, or 2 while the game's `+0xe5` is set | the unit record's bind (`0x10074d30`), after the base bind |
| `0x1005e7f8` | 0 | the briefing's end, on the driven unit, the hero |
| `0x1008495a` | 0, 1 or 2 | a unit page's A, B or C button, before it pushes mode 2 |
| `0x10075fd3`, `0x10075fe5`, `0x10075ff5` | the next level | Y, on the driven unit |
| `0x10063b20` | 0 | mode 3 → 1, on the HQ |

The control is in the table: the sweep finds the panel's and the key's writers,
which this section had read by other routes.

- **In play every unit record starts at 0.** The bind overwrites the
  constructor's 2, and `+0xe5` is clear in ordinary play
  ([The camera](#it-starts-where-it-was-made)) (*derived*).
- **Boarding takes a bot at whatever its record holds.** Mode 0 → 1
  (`0x100637c0`) takes the bot (`0x10063851`) and writes no level. So a bot
  taken at level 2 from a unit page and let go is boarded at level 2: its AI
  drives it and fights, and the player rides along (*derived*). Only an HQ's
  3 → 1 sets 0 first.
- **Y steps the driven unit alone, and only with mode 1 or 2 at the front**
  (`0x10072632`–`0x10072650`: the front's mode must be above 0 and at most 2).
  On foot, in a command view or at a building's screen it does nothing, and the
  hero's level stays 0.
- **The indicators read the driven unit's `+0x9c`**
  ([35-hud.md](35-hud.md#the-indicators--read-and-seen)): the bot's level while
  it is driven, the hero's 0 on foot.

**So a level 2 reached by the key keeps the camera the player's, and one
reached otherwise does not** (*derived*, from the words above).
- The take at 2 writes neither `+0x210` (group 2: camera, radar and seeker)
  nor `+0x214` (group 0, which holds the repair system, class 15).
- Y reaches 2 only from 1, whose take wrote both 3. The player keeps the
  camera's look, N's infrared and G's repair switch.
- A take at 2 from a unit page, or a boarding of a bot whose record holds 2,
  comes after a letting-go, which wrote every word 1. The Wizard gives those
  groups to the AI, and the player's rows for them do nothing
  (`Wizard.dll:0x10003b3b`–`0x10003b87`).
- The shields' word `+0x208`, which holds H's camouflage (class 10, group 5),
  goes to the AI at 2 either way.

### What the AI does at levels 1 and 2 — *read*

The behaviour's flag `0x10` is on at both levels, so the unit's takt
(`Behavior.dll:0x10005110`, gated at `0x100050aa`) runs as it does for a unit
nobody drives.

- **The repair decision runs**
  ([26-damage.md](26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured)).
  - Its device manager sends each class-15 component `CIS_SWITCHON` or
    `CIS_SWITCHOFF` when its decision changes (`+0xaf`, `0x10019a80`), through
    the behaviour's `+0x68` slot 6.
  - No word of the Wizard's is on that path. The Wizard hands the behaviour
    each component's bits through its mode setter too, and the setter returns
    at once for any component but −1 (`0x100067be` → `0x10007009`).
  - So **the AI switches the repair system under the player's hand**: on when
    the unit needs service or its life is under 0.5 and its charge is over
    30%, off when its charge falls under 10%. The player's G, where it
    reaches the system, toggles the same state in between.
- **A hit turns the unit on its firer.**
  - The behaviour's hit handler (slot 67, `0x100064b0`) tests only the editor's
    bit (`+0xa04 & 4`), the mirror's property `0x208` (`+0xa64`) and the building bit
    (`0x100064f2`–`0x1000651f`).
  - The gate (`0x100179c0`) and its speed test (`0x10034510`, bit `0x800` of
    `+0xa04`) test none of the flags a take sets.
  - So at every level the hit asks for its reason-1 attack, costs its clan's
    attitude and calls for help
    ([31-packages.md](31-packages.md#a-hit-pulls-a-unit-in--read)).
  - At 1 and 2 the attack runs at once. At 1 the AI walks the unit at the
    firer while the player keeps the guns.
  - At 0 the unit's takt does not run, so the attack waits on its stack, ~~until
    the unit is let go~~ and is never run: letting the unit go empties the stack
    ([above](#a-take-empties-the-order-list--read-and-seen)) (*derived*;
    **corrected** 2026-12-13).

## An HQ's command mode: mode 3 — *read*, and *seen*

*Teleport* (`CAMPAIGN.00/Mission.04`) gives the player a mobile command centre.
Its help line T04_H01 (message 15) says command mode is "Enter" inside the
warbot and "Escape" out, and that "the mobile command center's camera only
moves in sync with the warbot". This section reads how. *Seen* here is the
recording `training mission 4   teleport [xoPlGMdKVSY].mkv` (960 × 720);
*measured* is `check_hq_command_mode`.

**The HQ** (*measured*):
- Mission 04's unit with logical id 1, `tut4_hq.dat` at (422.5, 518.2),
  belongs to `Ntrl`, a clan of type 3, neutral. Its Type is `0x1010000`.
- Its chassis `R_B_03` is wheeled and of size letter `b` (class 4), and drives
  with `m1.tbl`.
- Its turret `e_tur_bt_04` is its class-1 component. The turret word
  `0xc000000` carries the HQ bit `0x8000000` beside the upright mounting.
- The hero starts 65.7 m from it.
- Of the campaign's HQ units, a neutral clan owns two: this one and
  `CAMPAIGN.02/Mission.02`'s `23lhq1.dat`.

### Getting in: one Enter takes it, a second opens the view

- **The first Enter captures and boards it.** This HQ passes every test of the
  hero's Enter ([39-boarding.md](39-boarding.md#boarding--read),
  [27-ownership.md](27-ownership.md#a-neutral-unit-is-taken-by-the-hero--read-and-measured)):
  its Type is within `0x103e000`, its size class is 4, and it has a class-1
  turret. So Enter within 20 m captures it for the player's clan and pushes
  mode 1 with it (*derived*).
  - Driving it is driving any wheeled bot: `m1.tbl`, the turret's camera and
    its cockpit.
  - Nothing in mode 1 asks `IsHQ` (`0x10076f50`) but Enter. Its seven calls
    (*measured*, as a call scan) are the push's refusal (`0x10062c2e`), the
    three handlers into mode 3 (`0x10063a52`, `0x1006480c`, `0x10064934`),
    Enter in telepresence (`0x10071f4e`), and the unit page's D button, drawn
    (`0x10085b5e`) and clicked (`0x100847d5`).
- **The second Enter pushes mode 3.** `CMD_ENTER_STATE`'s case
  (`0x10071f08`) does nothing in view state 4.
  - With mode 1 at the front, it pushes mode 3 with the driven unit (`+0xaec`,
    `0x100720f2`–`0x10072104`).
  - With mode 2 at the front, it does the same if the driven unit passes
    `IsHQ` (`0x10071f43`–`0x10071f55`).
  - The push refuses a unit that fails `IsHQ` (`0x10062c2e`), so Enter aboard
    any other bot does nothing.
- **The other way in** is the unit page's D button, *Strategic control*, shown
  for an HQ ([41-commander.md](41-commander.md#the-pages--read)). It calls
  `0x10062bc0(3, 0, unit)` and turns to page 0 (`0x100847ef`), from mode 4 or
  from another HQ's mode 3.
- **There is no handler for 0 → 3**: the table's entry is 0, so the hero on
  foot cannot open an HQ's view.

**The handlers** (*measured*, table `0x10104b18` at *front* × 8 + *new*):

| front → new | handler | reached by |
|---|---|---|
| 1 → 3 | `0x10063a20` | Enter aboard the HQ |
| 3 → 1 | `0x10063ad0` | Esc |
| 3 → 2 | `0x10063b40` | a unit page's A, B and C buttons |
| 2 → 3 | `0x10063bf0` | Esc from telepresence; Enter in telepresence aboard an HQ |
| 3 → 3 | `0x10064900` | D on another HQ |
| 4 → 3, 3 → 4 | `0x100647e0`, `0x10064880` | D from a bunker's view; the bunkers page, or Esc back to the bunker |
| 3 → 6, 6 → 3 | `0x10064210`, `0x10064280` | a tower's *Manual*; Esc back |
| 3 → 7 | `0x10064650` | the game menu |
| 0 → 3, 3 → 0 | none | |

**Mode 1 → 3** (`0x10063a20`), in order:
1. turns the outer camera off, and clears the four globals
   `0x1010bf7c`–`0x1010bf80`;
2. stops there for a unit that fails `IsHQ`;
3. **places the camera at the HQ's record position** (`+4`, `+8`, `+0xc`) with
   roll 0, pitch 0 and yaw π/2 (`0x10036ae0`). The tilt and the zoom are kept;
4. **sets the camera to follow the HQ** (`0x10037d70`): `+0x44` = the HQ and
   `+0x48` = 0, so no building box. It also clears the up and down keys, the
   velocities and the follow distance `+0x38`;
5. keeps the HQ as the driven unit (`+0xaec`), clears the view's building, and
   **sets view state 2**;
6. **lets the HQ go** (`0x10074ff0` with 0). It goes back to its AI with every
   override on ([31-packages.md](31-packages.md#the-escape--read)), and with no
   order ([above](#a-take-empties-the-order-list--read-and-seen));
7. turns an open page to 0 (`0x10084d80`).

**What 1 → 3 leaves alone** (*derived*):
- The selection is not touched. The HQ was selected alone when it was boarded,
  so it stays selected and marked.
- The hero stays out of the world, as it was aboard.
- Unlike 0 → 4, the keyboard is not cleared.

### The camera rides with the HQ

Each frame, while `+0x44` is set, the command camera's update (`0x10037a50`)
runs two steps before its ordinary ones ([The camera](#the-camera--read)).

**1. The target** (`0x10037e00`). The terms:
- θ is the yaw, τ the tilt and d the follow distance;
- (X, Y, Z) is the HQ object's position, the last column of its matrix
  (interface `+0x3c`, slot 8, kind 2).

The target is

  target = (X − d sin τ cos θ, Y − d sin τ sin θ, Z + d cos τ).

That is the point d back along the view's look from the HQ (*derived*: the
look is (cos θ sin τ, sin θ sin τ, −cos τ)).

**The figure is the HQ's place this update, and nothing else of it** (*read*).
The routine asks the record's object for its kind-2 matrix each time and takes
its translation (`0x10037e3d`–`0x10037e6e`). Of the HQ it reads nothing more:
not its heading, not its order, not a patrol leg's target; the yaw θ is the
camera's own, and the move after it reads only r (`0x100382e9`). So a go, a
patrol leg and a push all reach the camera the one way, as the HQ's object
moves.

For each axis, the camera's distance from the target is compared with a limit:
**3 m** for x and y, **2 m** for z (`0x100e5c14`, `0x100e5c0c`).
- **Within the limit**, the coordinate is **set to the target's**, its velocity
  cleared and both its keys let up.
- **Beyond it**, the key toward the target is pressed and the other let up:
  right for a target at greater x and left for less, forward for greater y and
  backward for less, up or down for z.

The keys' velocities are then worked out as for the player's keys
(`0x10037130`): S × min(2t, 1), with S = 125.

**2. The move** (`0x100380e0`):
- x += dt·v<sub>x</sub> and y += dt·v<sub>y</sub>, **along the world's axes,
  not the yaw's**. Each new value is taken only while above tan(½ field) × z
  when the velocity is negative, and below the map's side − tan(½ field) × z
  when it is positive.
- z += dt·v<sub>z</sub>, and yaw += dt × the yaw rate.
- z is raised to at least **2.5** above the highest landscape or building top
  at x, y (`0x100a14d0`, `0x100e5d04`).

**The follow distance** is then stepped:
- d −= 1 when d > 8 r, where r is the HQ record's `+0x98` (`0x100382e2`; the 8
  is at `0x100e5d00`);
- d −= 1 when a building is held and d > 200, which never happens in mode 3;
- d += 1 when d < 200.

So d grows by 1 a frame from 0 until it passes 8 r, then stays (*derived*).
**The camera pulls back out of the HQ to its orbit over the first frames**,
faster at a higher frame rate. The update also reads `+0x92` and `+0x93`, which
would shorten or lengthen d by 1 a frame, but nothing sets them (*read*, as a
search: their only writes are the constructor's). The move then hands the
frame to the view, as the ordinary move does.

**The ordinary update then runs as in mode 4**: edge flags, velocities from
the keys, and the move (`0x100375b0`).
- Its dt for each axis is the time since the follow's move stamped that axis,
  so it moves the position by next to nothing (*derived*).
- Its tilt step still applies, and so does its **h + 36 … h + 236 height band**.
- The box does not apply, since no building is held.

**What follows** (*derived*):
- **The camera stays on the HQ.** A unit at 95 km/h moves 0.44 m in a 60 Hz
  frame, well inside 3 m. So the camera sits on the target every frame and
  moves with the HQ, as T04_H01 says.
- **The player's camera keys do nothing.** They set the same key flags, but the
  follow resets every flag each frame before the velocities are read. The
  arrows, PageUp and PageDown are lost; Z still zooms.
- **The cursor at an edge swings the camera round the HQ.** The yaw and tilt
  turn as in mode 4, and the target is worked out from them afresh each frame,
  so the camera circles the HQ at distance d, and rises or sinks over it.
- **The height band wins over the orbit.** Where the ground under the camera is
  higher than Z + d cos τ − 36, the camera is lifted, and the HQ sits below the
  middle of the view.
- **A patrol is ridden as a go is.** Nothing in the follow knows the order, so
  the patrol of 150 a lone go leaves
  ([42-selection.md](42-selection.md#spreading-a-group--read)) carries the
  camera as the go did. The ride falls behind only when the HQ moves more than
  3 m on an axis between two updates: that axis is then chased at the ramped
  key speed, 125 m/s after half a second, rather than set (*derived*).

**Through a patrol** (*measured*, Mission 04's HQ, the install test
`enter_aboard_mission_04s_hq_…`): the HQ is sent 70 m with a go, and the test
runs 600 frames of the go and 1,800 of the patrol after it, in which the HQ
covers more than 60 m. The camera's distance across the ground from the HQ
stays within **0.2 m** of d sin τ in both, and the test holds it to 3 m.
- **The 14 m once seen here was the HQ, not the camera.** The engine of
  2026-09-29 moved the patrolling HQ 14.8 m in one tick (and 4.4 m once during
  the go); the camera, chasing by the rule above, closed the gap in 20 frames.
  The jumps went with two later fixes, by a bisection of the engine: to 3.7 m
  when a walk's points came to be timed and booked as the game does it, and to
  0.24 m when the ground contact came to run once a frame after the collision
  pass. The same test fails on that engine, at 4.4 m during the go.
- **The recording shows no patrol leg to set it against** (*seen*, a
  negative). From 92.5 s to 157 s the HQ reads *[patrolling]* and its marker
  keeps the bottom middle of the 960 × 720 frame (x 490–520, y about 705 at
  105, 120 and 150 s). But on the satellite map its icon keeps one place
  against the generator's from 120 to 150 s, (670, 388) against (742, 263), so
  the HQ is not seen to move, and the recording neither confirms the ride
  through a patrol nor contradicts it.

### r, the unit record's `+0x98` — *read*, and *measured*

**It is the radius of the unit's bounding cylinder, and the cylinder stands in
the box of all the unit's parts.** On Mission 04's HQ it is **6.649**, so the
camera rides **53.2 m** behind; on Mission 01's hero it is **1.449**; on the
L-2f, 8.868.

**The record takes it once, as it is bound** (*read*). The bind asks the
object's interface `0x18` slot 12 with 2 for seven floats and keeps the last
(`iron3d.dll:0x1007e5c8`–`0x1007e5d6`). That store is the only
`mov [esi + 0x98], eax` in the module, and it is in the base record's bind
(`0x1007e3c0`), so a building's record keeps the same figure of its own
object. Three things read a unit's:

| reader | what it does with r |
|---|---|
| `0x100382e9` | an HQ's command camera rides 8 r behind (the 8 at `0x100e5d00`) |
| `0x100387c5` | the outer camera stands r × its place's distance back and r × its drop down ([30-turrets.md](30-turrets.md#the-outer-camera--read-and-measured)) |
| `0x1009135e` | the right button's ray starts r out along the view ([25-sensors.md](25-sensors.md#the-players-target--read-and-measured)) |

**Slot 12 hands out the mesh's cylinder** (`AniMesh.dll:0x100146a0`): two
points and a radius at `+0x130`, `+0x13c` and `+0x148` of the interface, which
sits 4 into the mesh object, so `+0x134`, `+0x140` and `+0x14c` of the object.
Asked with 2 it puts the two points through the object's matrix and leaves the
radius as it is.

**Where the cylinder comes from** (*read*). The mesh works its bounds out in one
routine, `0x10009510`: the agent's sphere, then a box at `+0x54`, then the
cylinder, then the node sphere
([24-motion.md](24-motion.md#finding-the-ground--read)).

1. **The box is every part's header box, joined** (`0x10009941`–`0x10009ac0`).
   Each part keeps the 120 bytes that head its mesh's stream-2 header: eight
   corners and a sphere
   ([07-objects.md](07-objects.md#the-stream-2-header-is-the-models-authored-extent)).
   - The agent's own mesh, part 0, gives its eight corners as they are.
   - A hung part's go through a matrix made of two nodes of the merged model:
     the **rotation of the part's first own node** and the **place of that
     node's parent**, the socket (`0x10009967`–`0x100099ba`: the node's matrix
     is copied and its translation column overwritten with the parent's). The
     part's node 0 is left out of the merge, so its first own node is its
     node 1 ([07-objects.md](07-objects.md)).
   - Each corner then widens a box kept as a least and a greatest corner
     (`0x1000c3b0`), which writes its eight corners back in the header's own
     order.
2. **The cylinder lies along the box's longest side** (`0x10009ac6`–`0x10009c09`).
   The three sides are compared: z is taken unless x or y is strictly longer,
   and x over y where those two tie.
3. **Its two ends are the middles of the box's two end faces**, into `+0x134`
   and `+0x140` (`0x10009afe`, `0x10009c0f`, `0x10009d0f`, a branch for each
   axis).
4. **Its radius is half an end face's diagonal**, the distance from the first
   end to the box's greatest corner, into `+0x14c` (`0x10009e47`).
5. A scaled object's ends are scaled, and its radius is multiplied by the
   largest of the three scales (`0x1000a1fe`–`0x1000a270`). Only scenery is
   scaled.

**A header's own cylinder is copied first, and does not last** (*read*). The
mesh's factory sends it part 0 as it is made (`0x10016a70`, message
`0x80000020` at `0x10016b6d`). For that part alone the load copies the header's
box, sphere and cylinder straight into the object (`0x1000a87b`–`0x1000a8c3`).
Every load also marks the bounds stale (`+0x202`, `0x1000a9f9`), and the routine
above runs:
- after each hung part's load (`0x10007254`–`0x10007261`);
- at each attach made with the game clock, message 4 with an argument that is
  not 0 (`0x100070bd`,
  [35-hud.md](35-hud.md#what-mode-2-does-with-the-colour--read-measured-and-seen)).

`World3D.dll`'s `CreateObject` makes such an attach as it makes the object
(`0x10007e6e`), and `AddObjectToGame` makes another (`0x100080a9`) before it
sends the game's message 1 (`0x100082ea`). Message 1 is what makes a unit's
record and binds it (`iron3d.dll:0x1006052c` → `0x1007d2f0` → `0x1007d354`). A
mission's unit has all its parts by then: the sub-items load
(`ArealMap.dll:0x100158d6`) before the object is added to the game
(`0x10015dd0`). **So every record keeps the worked-out cylinder, a one-part
unit's too.**

*Measured*:
- **The three units.**

  | unit | parts | the joined box's sides | along | r | 8 r |
  |---|---|---|---|---|---|
  | Mission 01's hero, `tut1_p.dat` | 2 | 1.502 × 2.478 × 3.372 | z | **1.449** | |
  | Mission 04's HQ, `tut4_hq.dat` | 4 | 8.948 × 13.111 × 9.837 | y | **6.649** | 53.2 m |
  | the L-2f, `bld_unit_-2147483647.dat` | 6 | 17.581 × 15.373 × 8.847 | x | **8.868** | |

- **Over the 148 unit models the missions place**, the cylinder lies along y on
  84, z on 50 and x on 14, and r runs from 1.449, the hero's, to 41.898.
- **It is not the chassis mesh's authored cylinder.** r equals that header's
  cylinder radius on 10 of the 148. The HQ's chassis header has 4.832, the
  hero's 1.017, the L-2f's 11.677 (about z, where the worked-out one lies along
  x). Seven of the 148 are one part.
- **A mount's pose would do for the matrix.** With each part's mount pose in
  place of its first node's rotation at the socket's place, r is the same on all
  148.
- **The authored cylinder has the same shape** (the control for the shape).
  On all 435 mesh headers the cylinder runs between the middles of two opposite
  faces of the header's own box and is half that face's diagonal across. It is
  about the box's longest side on 163 and its **shortest on 272**, never the
  middle one. The game's routine takes the longest always, so the tool that
  wrote the headers chose its axis by another rule. All 435 hold their eight
  corners in the order `0x1000c3b0` writes them.

**Against the two recordings** (*seen*, from figures already here):
- **The hero.** Mission 01's outer views put r at about 1.3–1.5 m
  ([30-turrets.md](30-turrets.md#the-outer-camera--read-and-measured)); 1.449
  is inside that.
- **The HQ.** The view settles at 79.33 s, and from then through 80.73 s the
  HQ's painted hull keeps one box on the 960 × 720 frame, to the pixel:
  x 398–593, y 345–497 (the marker's two icons join its right edge at 79.53 s).
  Nothing tilts the view in that time, so it stands at the tilt the camera is
  made with, 1.0.
  - **Where the read puts it** (*derived*, from the install). The HQ stands
    where Mission 04 places it, turned −3.819 rad. The camera faces north, d
    back along its look, and is lifted to 36 over the ground under it, which is
    53.2 to 54.3 there; at each of the four distances below the lift is what
    sets its height. With a field of 1.04 rad across the frame, the HQ's
    highest drawn vertex shows at:

    | r | 8 r | the HQ's top, y of 720 |
    |---|---|---|
    | 4.832, the chassis header's cylinder | 38.7 m | 439 |
    | **6.649, the record's** | **53.2 m** | **337** |
    | 7.653, the chassis sphere | 61.2 m | 295 |
    | 8.144, the chassis box's half-diagonal | 65.2 m | 277 |

  - **The recording's is 345.** The read's r is 8 pixels off; the chassis
    sphere, which the engine used until the read, 50 high. A shorter d leaves
    the lifted camera looking over the HQ, so the HQ sits lower in the frame:
    that is what tells the distances apart, and it is why the HQ settles in the
    lower middle.
  - **Its width does not tell them apart.** The paint is 195 pixels across; all
    the drawn vertices span 208 at 53.2 m and 187 at 61.2 m, the dark wheels
    among them, which the grass's shadow hides in the frame. An earlier pass
    here set 61 against 39 by the width alone.

### What the player has in mode 3

- **The same screen as a bunker's.** Modes 3 and 4 share their draw
  (`0x1008d51c`, [What command mode draws](#what-command-mode-draws--read)).
  The panel's buttons act in either mode
  ([41-commander.md](41-commander.md#what-a-click-on-the-column-does)). A page
  is enabled by what the clan holds, not by the view. *Seen* from 83.5 s: the
  Battle units page lists *LWC-1 Comm. Center* and *TFB-2 Warrior*.
- **The HQ carries out its own order.** It was let go on entry, so its AI
  drives it, and the player orders it from its page like any unit. *Seen* at
  88.5 s: *LWC-1 Comm. Center [no order]* becomes *[standing]* after a click
  on Standby, and at 92.5 s *[patrolling]* after a click on the generator. A Route
  would carry the camera along with it (*derived*).
- **Telepresence works from mode 3.**
  - A unit page's A, B and C buttons push mode 2 (3 → 2, `0x10063b40`). The
    handler clears the selection and selects the unit, lets the HQ go (with 0)
    and takes the unit (with 1), and makes the unit the driven unit. It lets the
    camera go, sets view state 1, clears the `CState`'s `+0x31` and stamps its
    `+0x2c`, and clears the keyboard.
  - **Esc comes back to mode 3** (2 → 3, `0x10063bf0`). The handler lets the
    unit go and **places the camera on the HQ again, facing north, following it
    from distance 0**. It makes the HQ the driven unit, sets view state 2,
    clears the keyboard and redraws the page.
  - Unlike 2 → 4, which leaves the camera where it was, 2 → 3 pulls the camera
    back out of the HQ once more.
- **Enter does nothing** in mode 3. The front is neither 1 nor 2, and the
  hero's test wants view state 1 or 3 (*derived*, as in mode 4).
- **The hero button** rolls the stack back to mode 0 (`0x10062ce0` with 0,
  [41-commander.md](41-commander.md#what-a-click-on-the-column-does)). That goes
  through 3 → 1, then 1 → 0, which puts the hero down beside the HQ or refuses
  with *Risk area!* ([39-boarding.md](39-boarding.md#leaving--read))
  (*derived*).

### Enter in telepresence aboard an HQ — *read*

Enter with mode 2 at the front and an HQ driven asks for mode 3 with the driven unit
(`0x10071f43`–`0x10072104` → `0x10062bc0(3, 0, unit)`). What the stack then reads is
the push's own rule: it looks for a place of the same mode and unit first
(`0x10062a40`, [Entering](#entering--read)).

| the telepresence was begun from | the stack | Enter | the stack after |
|---|---|---|---|
| a bunker's view | 0, 4, 2 | pushes: 2 → 3 (`0x10063bf0`) lets the HQ go and places the camera on it | 0, 4, 2, **3** |
| the HQ's own view, boarded | 0, 1, 3, 2 | rolls back to the 3 that is there, by the same handler | 0, 1, **3** |
| another HQ's view | 0, 1, 3, 2 | pushes, this unit's being another | 0, 1, 3, 2, **3** |

So **it goes on top**, and the telepresence stays under it. From 0, 4, 2, 3:
- **Esc goes back to the telepresence** (3 → 2, `0x10063b40`): the HQ selected, let
  go and taken again at the level its record holds — where 3 → 1 writes 0 — the
  camera let go and view state 1. The next Esc is 2 → 4, the bunker's view with the
  camera where the player left it;
- **a unit page's A, B or C on that HQ** finds its mode 2 on the stack and rolls back
  to it, at the level the button wrote;
- if the HQ is lost there, the stack's own removal slips
  ([39-boarding.md](39-boarding.md#what-the-frame-rolls-back--read)).

**Where it can be met** (*measured*): of the 22 single-play missions 4 place an HQ
unit and 11 a bunker, and **one both**, `CAMPAIGN.04/Mission.02`, the player's
`sbunk02.dat` and `42_l_trk.dat`. Elsewhere one of the two has to be built first.

### Leaving

**Esc** (735) rolls the stack back. From mode 3 the record below is the HQ's
mode 1. **Mode 3 → 1** (`0x10063ad0`), in order:
1. turns the outer camera off;
2. selects the HQ (`0x1007d0a0` with 1);
3. makes it the driven unit, clears the view's building, and **sets view state 1**;
4. lets the camera go (`0x10037dd0`);
5. **sets the HQ's auto-driver level `+0x9c` to 0 and takes it**
   (`0x10074ff0` with 1);
6. clears the keyboard (`stdClearKeyboard`, its tail jump).

So **Esc returns to the HQ's cockpit**, with the player driving it, and a
second Esc puts the hero down beside it (*derived*). Before either, Esc's
key-down handler closes an open satellite map and turns a page to 0, first
([Input](#input--read-and-measured)).

*Seen*, 157–162 s, four cuts about a second apart:
- 158.0 s: the satellite map closes;
- 159.0 s: the Battle units page closes;
- 160.0 s: the HQ's cockpit, with two struts, target *Small Generator*, own
  panel *LWC-1 Comm. Center [no order]*, and weapons *LFT, LFT*;
- 162.0 s: the hero on foot beside the HQ, *Human*.

So **the map and the page do peel back one Esc at a time before 735 leaves.**

**When the HQ is lost in mode 3** (*read*). The unit record's removal
(`0x100751a0`) rolls the stack back only when the lost unit is the driven one and
the front is mode 1, 2, 5 or 7; its case table at `0x1007563c` gives modes 3, 4 and 6
nothing (*measured*). ~~Nothing else read does~~ — **corrected** 2026-12-13. The game
frame does, four ways, in
[39-boarding.md](39-boarding.md#what-the-frame-rolls-back--read)'s order:
- **The walk that finds the dead HQ lets the camera go of it** (`0x1007d78c`–
  `0x1007d79a`: the level's `+0x144` is the camera's `+0x44`), before anything else
  is done with the record, so the follow never reads a record that is gone.
- **The stack's own removal of the unit** (`0x1007d506` → `0x10062830`) rolls the
  front back, whatever its mode: for an HQ reached from a bunker's view 3 → 4, **the
  bunker's view again**, placed over it facing north; for one reached from another
  HQ's, that HQ's. Then the driven unit is cleared if it was the HQ (`0x1007d540`).
- **An HQ the hero boarded** goes to mode 0 by that walk and the frame's next test
  (`0x1005eab3`–`0x1005eacf`,
  [39-boarding.md](39-boarding.md#when-the-driven-bot-is-lost--read)): 3 → 1, then
  1 → 0, which puts the hero at (x − 1, y − 1) beside the broken HQ, untested
  (*derived*). That is Mission 04's way in, Enter aboard the HQ.
- **An HQ that lives but has lost its turret's body** is tested at the frame's end
  with mode 3 at the front (`0x1005ecbd`–`0x1005ecdb`), and the view goes back one
  mode.

So nothing of mode 3 is left pointing at a removed HQ but in one arrangement, the
HQ's view standing on its own telepresence.

### Against the recording — *seen*

| time (s) | what |
|---|---|
| 76.5–77.5 | the hero walks to the HQ; target *LWC-1 Comm. Center*, 5 m |
| 78.0 | **a cut into the HQ's cockpit**: two struts against the sky; own panel *LWC-1 Comm. Center [no order]*; weapons *LFT* ×2; target *TFB-2 Warrior [escaping]*. The box still shows *"Good job, Cadet!…"* (T04_I01) |
| 78.4 | **a cut to the command view**: the icon column, *Ore* and *Energy 5%*, the message box at the bottom right. The camera is low at the HQ, looking north at a rock face, with blue and yellow at the bottom edge |
| 78.8–79.2 | **the HQ rises into view from the bottom edge and settles** in the lower middle, bracketed and named in green, as the camera backs away |
| 79.5 | the box changes to T04_H01, from the Information assistant |
| 81.5 | the satellite map opens |
| 82.5–83.0 | the view swings off the HQ toward the rock: an edge turn |
| 83.5– | the Battle units page |
| 84–90 | the TFB-2 Warrior is ordered to *Search and capture* |
| 88.5 | the HQ is ordered to *Standby* |
| 92.5 | and, by a click on the generator on the map, to guard it: *patrolling* |
| 157–162 | leaving, above |

**The pull-back takes about 0.8 s** from the cut, 78.4 to 79.2 s; frame by
frame, the HQ's hull enters at the foot at 78.73 s and has settled by 79.33 s.
At 1 m a frame, reaching the 53.2 m that 8 r is
([above](#r-the-unit-records-0x98--read-and-measured)) in 0.8 s takes about 66
frames a second. The recording's own frame rate is not known, so the timing
neither confirms r nor contradicts it (*derived*). Where the HQ settles in the
frame does.

### For an engine

1. **Board** Mission 04's HQ with Enter as any large bot: capture it if it is
   neutral, push mode 1, and drive it with `m1.tbl`.
2. **Enter aboard an HQ** (a unit whose turret carries `0x8000000`), or
   aboard one in telepresence, pushes mode 3. Enter in any other bot does
   nothing. Mode 3:
   - the camera at the HQ's position, yaw π/2, tilt and zoom kept, following
     the HQ from distance 0, with no building box;
   - the HQ handed back to its AI, with no order: the take had emptied its list;
   - view state 2 with the commander panel on page 0;
   - the HQ still selected.
3. **Each frame in mode 3**, before the ordinary camera update:
   - target = HQ − d (sin τ cos θ, sin τ sin θ, −cos τ);
   - per axis: within 3 m (x and y) or 2 m (z), snap to the target and stop;
     otherwise drive toward it at the ramped key speed S × min(2t, 1), along
     the world axis;
   - z at least 2.5 above the ground or building top;
   - d += 1 a frame (not a second) until it passes 8 r, and d ≤ 200;
   - then the ordinary update: the edges turn yaw and tilt, the height band is
     h + 36 … h + 236, and there is no box. The player's move keys are
     overridden; Z zooms.

   r is the radius of the HQ's bounding cylinder: join the header boxes of its
   chassis, turret and guns at rest, take the box's longest side as the axis,
   and r is half the diagonal of the face across it
   ([above](#r-the-unit-records-0x98--read-and-measured)). 8 r is 53.2 m on
   Mission 04's HQ.
4. **Panel and orders** work as in mode 4. The HQ may be ordered like any unit,
   and the camera rides with it.
5. **Telepresence** works from mode 3 as from mode 4. Esc returns to mode 3
   with the camera placed back on the HQ and pulled out again. Enter in telepresence
   aboard an HQ puts mode 3 on top of it, or rolls back to the HQ's mode 3 if that is
   on the stack already.
6. **Esc** peels back the map, then the page, then leaves 3 → 1: the HQ is
   selected and taken at auto-driver level 0, the view is its cockpit, and held
   keys are dropped. A further Esc leaves the HQ as it would any bot.
7. **The hero button** goes to mode 0 through mode 1.
8. **An HQ the hero boarded, lost in mode 3** or its turret's body shot off,
   rolls the stack back to mode 0 through mode 1, and the hero is put down at
   (x − 1, y − 1) beside it. An HQ reached from a bunker's view, lost or with its
   turret's body shot off, goes back to the view below.

## Selecting and ordering in the world

Clicks in the world and on the satellite map, the cursors, the markers and the
pick modes are [42-selection.md](42-selection.md)'s.

## Against the recording — *seen*

| time (s) | what |
|---|---|
| 166 | the hero shoots the bunker's door and walks in |
| 172–177 | the pod's room; the view goes green as the pod closes |
| 178.20 → 178.23 | **a hard cut, frame to frame, from the pod to the command camera**, on the frame *"from: System / Building is captured"* appears: over the bunker's roof edge, looking down at grass with no horizon; the icon column at the left, the resource rows at the top right with Energy counting up from 1%, the message box at the bottom right, the arrow cursor. The camera does not move in the next half second |
| 180 | the Builders page ([41-commander.md](41-commander.md)) |
| 184–186 | the red, then green, mine outline ([32-builder.md](32-builder.md)) |
| 187.0–188.0 | **the cursor at the bottom edge**: the view tilts from the grass to nearly straight down onto the bunker's roof in about a second, and stays |
| 191.0–192.0 | **the cursor at the top edge**: the view tilts back up to the horizon with the lode's plume |
| 194– | the camera has moved west over the base toward the builder |

The tilt down and back each take about a second: 1 rad at 1.5 rad/s after the
half-second ramp is 0.92 s (*derived*). The recording never leaves command
mode.

## For an engine

1. **Modes.** Keep the stack of [39-boarding.md](39-boarding.md) with mode 4
   (a bunker, its record) and mode 2 (telepresence, its unit). A push of a mode
   whose building or unit is already stacked rolls back to it.
2. **Enter** when the player's hero fires the pod of a bunker of its own clan,
   including the capture's own firing: select the bunker, let the
   hero go (it stands, no AI, not driven), clear held keys, hold the camera
   around the bunker, place it at the bunker's position facing north (yaw π/2),
   show the cursor (the game's own, as the install's `Iron_3D.ini` has it), turn
   the panel to page 0, hide the cockpit HUD, move the message box to
   (374, 352) × 266, and drop a press held down. Do not pause the world.
3. **Camera state:** position; yaw; tilt (0 down .. π/2 level), 1.0 at the
   mission's start and kept between visits; field 1.04 rad (near 3, far 700),
   zoomed toward 0.2 by 0.1 an update; velocities per axis with key-down and
   last-move times.
4. **Each frame**, in real seconds:
   - keys: pressing sets the axis's start time. Held, v = S × min(2t, 1) for the
     plane (S = 125) and S/2 × min(2t, 1) for up and down; released, v ←
     v × (0.5 − dt), 0 once dt ≥ 0.5;
   - edges on the 640 × 480 layout (x ≤ 6, ≥ 634; y ≤ 6, ≥ 474): yaw rate and
     tilt rate ±R × min(2t, 1), R = 1.5 (0.2 zoomed), dying away the same way;
   - move: sideways (sin θ, −cos θ), forward (cos θ, sin θ), each new x or y
     taken only if above tan(field/2) × z and below the map's side;
   - yaw += rate × dt; tilt += rate × dt unless that leaves (0, π/2);
   - z held to [h + 36, h + 236], h the highest landscape or building top at x, y;
   - x and y each held to the bunker's ± 200;
   - view matrix Rz(θ) Ry(π/2 − tilt), position last; look along its first column.
5. **Draw** the world from that camera; the selection markers, the commander
   panel with its column, the commander's satellite map, the message box and the
   objectives screen (80% dim) over it; the system cursor.
6. **Keys** in command mode, from `addition.man`: keypad arrows, PageUp and
   PageDown, Z, N, M, F12, F2, F1, F3; comma and dot turn a building being
   placed by 0.05 rad. Enter does nothing.
7. **Esc** leaves (mode 4 → 0): take the hero back where it stands, clear the
   selection, back to the cockpit, drop held keys. Its key-down first puts away,
   one press each, an objectives screen, a building being placed, a message box
   on screen, an open satellite map, then a page other than 0; only then does
   the binding leave.
8. **Telepresence**: a unit page's three buttons set the unit's auto-driver
   level 0, 1 or 2 and push mode 2 (take the unit, cockpit view). At 0 the
   player drives it whole; at 1 its AI walks it on its orders and the player
   has the turret and guns; at 2 its AI has it whole, fire included, and the
   player rides along. Esc returns to the command view, the camera where it was.
   - Keep the level on the unit: it starts at 0, letting go leaves it, and
     boarding takes the bot at it. Y steps it only while a bot is driven.
   - Empty the unit's orders and tasks as it is taken at 0, as Y steps it to or from 0,
     and as it is let go from 0; at 1 and 2 they go on.
   - Keep with it whether the camera's and group 0's words are the player's:
     a take at 0 or 1 makes them so, a letting-go gives them to the AI, a take
     at 2 leaves them. At 2 they decide whether the mouse's look, N and G still
     reach the unit.
   - At 1 and 2 run the unit's takt as for a unit nobody drives: its repair
     decision switches the repair system when it changes its mind, and a hit
     turns it on the firer. At 0 a hit is gated as it arrives, and the attack it
     lets through waits on the stack, which the letting-go empties.
9. **After the hero's loss** draw the world from a still camera 16 over the
   highest surface where the hero fell, level, along the hero's x axis, with the
   command camera's field.
10. **Alt+W, C, B, R and P** in a command view turn the panel to pages 1 to 5
   and open the column at once. F3 and the column's *Game menu* button open the
   game menu ([39-boarding.md](39-boarding.md#the-game-menu--read)).

## Not established

- ~~What view state 4 and the second camera at `+0x68` are for: its update runs
  only in a network game or with the level's `+0xaf5` set, and nothing read
  here sets that state.~~ **Read**: six sites set it — the hero's loss, a level
  with no hero and a lost network session through `0x100a4e50`, the auto-demo's
  set-up and its director, and Alt+D with `DEBUG_KEYS_ON`, the one writer of
  `+0xaf5` (`0x100719c6`). **In single play it is the view after the hero is
  lost** (`0x10075612`): the hero's own matrix, 16 over the highest surface
  under it (mask `0x41a`), looking along the hero's x axis, and still, its
  update not running, in [View state 4](#view-state-4-the-second-camera--read).
- ~~The four globals `0x1010bf7c`–`0x1010bf80` the transitions clear, and cursors
  7 and 8 (`0x10104148`), which stop the edge turns and cut the draw.~~
  **Read**: the left button's held flag, moved flag and stamp, and a byte
  nothing reads; every transition into a command view clears them, so a press
  made before it grows no band ([The press held down](#the-press-held-down--read)).
  Of the cursor state setter's 27 calls one stores 7, the band (`0x100714bf`),
  and one 8, the Build row's ghost (`0x10079e74`); under the band the edge
  flags keep what they held ([The cursor at an edge](#the-cursor-at-an-edge-turns-and-tilts-it)).
- ~~What interface `0x201` slot 9 with (`0x20`, 1) does to the bunker left for
  another view or for telepresence, and whether its guns fire on their own
  while command mode is up.~~ **Read**: it gives the Wizard's word `+0x20c` —
  the turret, the guns, the arms and the fight module — to the AI, and (6, 7, 0)
  the Wizard's mode, the pair every exit from a tower's *Manual* sends
  (`0x100640ab`–`0x100643eb`). No handler into mode 4 sends a bunker anything,
  and `CreateObject` makes every object in the AI's mode (`World3D.dll:0x10007db3`),
  so a bunker's guns are its AI's all through command mode and after, in
  [What a bunker's guns do in command mode](#what-a-bunkers-guns-do-in-command-mode--read).
- ~~The display's slot 12 that decides whether the system cursor is shown.~~
  **Read**: `services.dll`'s display answers its `+0x4fe`
  (`0x10004c10`), which `iron3d.dll` sets from `Iron_3D.ini`'s
  `FORCE_SOFTWARE_CURSOR` read as 0 (`0x10061534`), held to 0 unless the
  chosen Direct3D driver reports `DDCAPS2_CANRENDERWINDOWED`; the install's
  file sets 1, so the game draws its own cursor, in
  [The display's slot 12](#the-displays-slot-12-the-system-cursor--read-and-measured).
- ~~What Alt+F toggles with `DEBUG_KEYS_ON` (`0x10059d30`, `0x100717e3`).~~
  **Read**: a debug monitor. Alt+F flips the first byte of an object made only
  with `DEBUG_KEYS_ON` (`0x1010b5cc`, `0x1005cbef`), and the byte has two
  readers among the accessor's 11 calls: Alt+F's own and the game's draw
  (`0x10060bea`). With it set, the draw lays green text from (5, 460) upward:
  the network's bytes a second, six counts (objects, buildings, bots, bullets,
  cameras, research trees), the current and average frame rate, then the view
  state's, the `CState`'s and the mode stack's names. Nothing else in the game
  changes, in
  [Alt+F: the debug monitor](#altf-the-debug-monitor--read).
- ~~What the other keys under `DEBUG_KEYS_ON` do, found by the sweep that closed
  Alt+F: the character handler's D, which toggles `all_map`, and I, O, P and `[`,
  which call `Behavior.dll`'s `PressDebugKey`.~~ **Read** 2026-12-15: the table has
  W as well, and the key-down handler has Scroll Lock. D marks every unit and
  building on the map, its switch letting the two map routines skip the clan-sight
  test (`0x10034833`, `0x100776ed`). W draws the scene in wireframe on black
  (`Terrain.dll:0x10084a88`, `0x10081c1e`). Scroll Lock locks the keyboard
  (`World3D.dll:0x10010f04`). `PressDebugKey` (`Behavior.dll:0x10002fa0`) flips
  `Behavior.ini`'s and `ArealMap.ini`'s draw switches: I steps `ShowVectors` and
  `ShowMessage`, O `NoZBuffer` and `HallWay_NoZBuffer`, P `ShowAreals`, and `[`
  `Areal_NoZBuffer`. Their vectors and areals are drawn only by a pass the game runs
  with the key set (`0x10060a86`). The game's `+0xea` has ten readers, all listed,
  and the sweep finds Alt+D's and Alt+F's among them. The install sets the key
  nowhere, and the engine needs none of it, in
  [The other debug keys](#the-other-debug-keys--read).
- ~~The following camera's distance logic in mode 3~~ — **read**, in
  [An HQ's command mode](#an-hqs-command-mode-mode-3--read-and-seen). Still
  open: the two attached positions (`+0x3c` 30 above, `+0x40` 90 above) that
  the move routine takes first.
- ~~Whether the key-down binding 735 or the character handler's Esc comes
  first~~ — **read**: the handler, which is the game listener's key-down handler
  (slot 0, `0x10070db0`), is asked first, and the key-down reaches the bindings
  only when no listener takes it (`0x100a0eb8`, `0x100a0fe5`), in
  [Input](#input--read-and-measured). Mission 04's recording peels the map and
  the page back one Esc at a time (*seen*).
- ~~What telepresence's auto-driver levels 1 and 2 hand to the AI~~ — **read**:
  level 1 the walk, level 2 the whole unit, fire and shields included
  (`0x10074ff0`, `Wizard.dll:0x10003890`), in
  [Telepresence](#telepresence-mode-2--read).
- ~~Telepresence's remainder: where a bot's auto-driver level is kept between
  takes; that a level 2 reached by the key leaves the camera the player's; the
  AI's repair decision and hit reaction at levels 1 and 2~~ — **read**: the
  level is the unit record's `+0x9c`, 0 from its bind, written only by the
  panel's buttons, Y (in modes 1 and 2) and an HQ's 3 → 1, and boarding takes a
  bot at whatever it holds (eight writers of 64 stores, `0x10074dd2`,
  `0x100637c0`). A 2 reached by Y keeps the camera and group 0 the player's; one
  after a letting-go does not. At 1 and 2 the unit's takt runs: the repair
  decision switches the repair system through no word of the Wizard's
  (`0x10019a80`, `0x100067c1`), and a hit asks for its attack at every level
  (`0x100064b0`), in [Where the level is kept](#where-the-level-is-kept--read)
  and [What the AI does at levels 1 and 2](#what-the-ai-does-at-levels-1-and-2--read).
  ~~Still open: which units the bind's let-go reaches, by their object id's third
  byte against the level's `+0xad4`.~~ **Read**: the third byte is the player
  number `World3D.dll` files the object under (`0x100055f0`, `0x10007860`), and
  `+0xad4` the level's own, `GetNetPlayerNum`'s, which is the player's clan too
  (`0x1005cbd4`, `0x1005cbe1`); this machine files what it makes under it
  (`ArealMap.dll:0x10015dc9`), so in single play the bind lets every unit go,
  all 249 the 22 single-play missions place, in
  [Which units the bind lets go](#which-units-the-bind-lets-go--read-and-measured).
- ~~What mode 2 does when its unit dies~~ — **read**: the unit record's removal
  rolls the stack back in modes 1, 2, 5 and 7 (`0x100755a9`, table
  `0x1007563c`), so telepresence ends with its unit, back to the command view.
- ~~**r, the unit record's `+0x98`**, which sets an HQ camera's follow distance at
  8 r: the bound's seventh float, but whether a unit's object keeps its
  chassis mesh's cylinder or a bound worked out over its parts was not traced.~~
  **Read**, and **measured**: a bound worked out over its parts. The mesh joins
  every part's header box into one, a hung part's turned by its first node and
  put at its socket, and stands a cylinder along the box's longest side, as
  wide as half the diagonal of the face across it
  (`AniMesh.dll:0x10009941`–`0x10009e47`); r is that radius. The routine has run
  over all the parts before `AddObjectToGame`'s message 1 binds the record
  (`World3D.dll:0x100080a9`, `0x100082ea`). r is 1.449 on Mission 01's hero,
  6.649 on Mission 04's HQ — 53.2 m for its camera — and 8.868 on the L-2f, and
  it is the chassis header's own cylinder on 10 of the 148 unit models placed.
  One figure serves the HQ's camera, the outer camera and the right button's
  ray, in
  [r, the unit record's `+0x98`](#r-the-unit-records-0x98--read-and-measured).
  The two stand-ins it replaces were the chassis sphere's 61.2 m and the
  chassis box's half-diagonal 1.47. The hero's recording does not tell 1.47 from
  1.449. The HQ's does tell 61.2 m from 53.2: the lifted camera shows the HQ's
  top at y 337 at 53.2 m and 295 at 61.2, and the recording has it at 345.
- ~~**What happens when an HQ is lost in its own mode 3**: nothing read rolls the
  stack back.~~ **Read** for an HQ the hero boarded: the game frame's test of
  the boarded bot rolls the stack back to mode 0 once the HQ is gone or its
  turret's body is shot off (`iron3d.dll:0x1005eacf`,
  [When the HQ is lost in mode 3](#leaving)). ~~Still open for an HQ whose
  view was reached from a bunker's: nothing read rolls the stack back.~~ **Read**
  2026-12-13: the walk that finds the HQ dead lets the camera go and hands the unit
  to the stack's own removal (`0x1007d506` → `0x10062830`), which rolls the front
  back one mode whatever it is, so the bunker's view comes back
  ([When the HQ is lost in mode 3](#leaving)).
- ~~Why *LWC-1 Comm. Center* reads *[no order]* in its cockpit at 160 s, after
  *[standing]* in its command view at 94 s: whether taking a unit at level 0
  clears its order, or the player ordered it again unseen.~~ **Read**, and *seen*,
  2026-12-13: the take clears it. Esc's 3 → 1 takes the HQ at level 0, its
  behaviour's movement flag turns over, and the mode setter empties the order list
  and the task stack (`Behavior.dll:0x1000689f`–`0x100068b4`). The HQ had been
  *patrolling* since 92.5 s, not standing, and still was at 158 s
  ([A take empties the order list](#a-take-empties-the-order-list--read-and-seen)).
- The recording's camera height and turn rates, beyond the tilt's timing:
  nothing in view gives a scale.
