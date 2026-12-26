# The briefing flythrough — `briefing.cfg`

A campaign mission opens on a camera flying over the map while a voice talks
and subtitles run. That sequence is plain text in the mission's own directory,
in the same `object … end` syntax as `mission.cfg`:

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
    WaypointTime = 0.000
    RotateTime = 0.000
    FadeTime = 0.000
    ZoomTime = 0.000
    WaitForText = false      the holds it asks for
    WaitForSound = true
    WaitForTime = true
    WaitForClick = false
    TextResID = "T01_T01"    the subtitle
    SoundResID = "T01_T01"   the voice
    NoisePercent = 0         and the picture
    FadePercent = 100
    ZoomOn = false
    NightVisionOn = false
    LoopIndex = -1
end
```

**All 20 campaign missions carry one, and no other mission does** — the same
20 whose `mission.cfg` declares a `briefing_sounds` descriptor
([20-resources.md](20-resources.md)). Between them: **378 waypoints, every one
carrying all 24 fields.** Read by `openparkan.briefing`, shown by
`uv run openparkan briefing`.

## The path is in world coordinates

This is the structural proof, and it is a strong one. **All 378 camera
positions and all 378 targets fall inside their own map's XY extent** — the
closest 31 units from an edge — and **all 378 cameras sit above the terrain
sampled from `Land.msh`**, a median of 17.3 units of clearance and never less
than 1.0.

A wrong frame, a wrong axis order or a wrong scale would scatter them; instead
the briefing camera lives in exactly the space `data.tma` places objects in
([04-missions.md](04-missions.md)), which means a renderer can fly it as it
stands.

## The fields

| field | | what it is |
|---|---|---|
| `CameraX/Y/Z`, `TargetX/Y/Z` | | eye and look-at, world space — *measured* |
| `EdgeType` | | how the camera **leaves** this stop: `linear` 243, `spline` 89, `jump` 46 — *read* |
| `WaitType` | | what it does while here: `continuous` 362, `stay` 5, `flyaround` 11 — *read* |
| `EdgeTime` | | seconds the edge leaving this stop takes — *read* |
| `WaypointTime` | | seconds of dwell, when `WaitForTime` is set — *read* |
| `RotateTime` | | seconds per revolution of a `flyaround` — *read*, *measured* |
| `FadeTime`, `ZoomTime` | | seconds to move the fade or the zoom from this stop's value to the next stop's — *read* |
| `WaitForTime` | | whether the dwell lasts `WaypointTime` — *read* |
| `WaitForText/Sound/Click` | | loaded, copied, never consulted — *read* |
| `TextResID`, `SoundResID` | | the subtitle and the voice, resolved below |
| `FadePercent` | | the black overlay's opacity, 0 clear to 100 black — *read*, *measured* |
| `NoisePercent` | | loaded as a fraction, never consulted — *read*; 0 on all 378 |
| `ZoomOn`, `NightVisionOn` | | two camera effects, off on all 378 |
| `LoopIndex` | | the stop to go to after this one, in place of the next — *read*; **−1 on all 378** |

`EdgeTime + WaypointTime` summed over a briefing is a *floor* on its length.
The longest briefing by that floor is `CAMPAIGN.01/Mission.01` at 190 seconds
over 37 waypoints.

## How the player runs it — *read*

`iron3d.dll` loads a waypoint into a 116-byte record (`0x1002d140`) and plays
the list from a per-frame update (`0x1002f480`) that alternates two phases: a
**dwell** at waypoint *i*, then an **edge** out of it.

- **An edge belongs to the waypoint it leaves.** On leaving *i*
  (`0x100308a0`) the camera starts from where it is and heads for the next
  stop — `LoopIndex` if it is not −1, otherwise *i + 1* — and the edge
  (`0x1002f6d0`) runs *i*'s `EdgeType` over *i*'s `EdgeTime`. When it is done
  the destination becomes the current stop (`0x1002f0d0`). The last
  waypoint's edge has nowhere to go: the camera holds for its `EdgeTime` and
  the briefing ends. The reading this document used to give, travel *into* a
  waypoint, was the wrong way round. Esc skips the rest (`iron3d.dll:0x10070e75`),
  and a mission whose `mission.cfg` says `only_briefing` is won the moment its
  briefing ends ([34-progression.md](34-progression.md#after-the-outcome--read-and-measured)).
- **`linear`** interpolates eye and look-at over `EdgeTime`; **`spline`**
  builds a curve for each (`0x10030a10`) whose end tangent depends on the
  destination — still moving, the way it came, into a `continuous` stop whose
  own edge is a spline, along the orbit into a `flyaround`, at rest into
  anything else; **`jump`** holds the
  camera where it is for half of `EdgeTime` while the picture goes to black,
  cuts to the destination, and comes back to the destination's `FadePercent`
  over the other half.
- **The dwell** ends at once unless `WaitForTime` is set, and then lasts
  `WaypointTime`. `WaitForText`, `WaitForSound` and `WaitForClick` are copied
  with the record and read by nothing: every function in `iron3d.dll` that
  indexes the waypoint list was checked, with `WaitForTime`'s read as the
  positive control.
- **`flyaround`** (`0x1002fec0`) orbits the waypoint's **target**: level, at
  the camera's height on arrival and its horizontal distance from the target,
  starting from its bearing, turning `2π / RotateTime` radians a second and
  always looking at the target (`0x100305c0` takes the radius, height and
  bearing). The loader refuses a `flyaround` with a `RotateTime` of 0, and
  takes a fifth word, `flyby`, as the same code when `RotateTime` is positive.
  `stay` and `continuous` do nothing during the dwell; they differ only in
  the spline tangent above.
- **The fade** is a full-screen black rectangle whose alpha is the fade level
  × 255 (`0x100315b0`). On arriving at *i* (`0x100305c0`) the player takes
  *i*'s `FadePercent` and the next stop's and moves from one to the other
  over *i*'s `FadeTime` (`0x10030120`); the zoom does the same between
  `ZoomOn` values over `ZoomTime`, and `NightVisionOn` switches its effect on
  arrival.
- The **voice** starts on arrival, from `SoundResID`; the **subtitle** drawn
  is the current waypoint's `TextResID`.
- **`NoisePercent`** is read as a whole number times 0.01 into the record's
  `+0x28` and never read again.

The shipped files agree with every part of that (*measured*):

- `RotateTime` is set on exactly the 11 `flyaround` waypoints and on no other,
  and **each of the 11 dwells for one revolution** — `WaypointTime` within
  0.05 s of `RotateTime`, `WaitForTime` set. All 89 `spline` edges have a
  positive `EdgeTime`, as the loader demands.
- **Every change of `FadePercent` between a waypoint and the next, 76 of 76,
  carries a `FadeTime` on the earlier one.** All 38 fades to black last
  exactly that waypoint's `EdgeTime` — the fade runs over the edge leaving it
  and is black as the camera arrives — and the 38 fades back in are no
  longer. All 46 jumps sit between two clear waypoints and dip on their own.
  All 20 briefings open and close black.
- `NoisePercent` is 0, `ZoomOn` and `NightVisionOn` false and `ZoomTime` 0 on
  all 378.

## How the briefing is shown — *read*, and *measured*

What follows is enough to play a briefing frame for frame: when it starts and
ends, what it draws on the 640 × 480 screen the 2D calls take
([35-hud.md](35-hud.md#everything-is-drawn-on-a-640--480-screen--read)), the
camera it looks through, the exact curve of every edge, and what the rest of
the world does meanwhile. *Measured* here means against a 960 × 720 recording
of Mission 01, 1.5 × that screen, whose first frame of the briefing is at
1.20 s.

### When it runs — *read*

**Starting** (`iron3d.dll:0x100a29f3`–`0x100a2aa5`). Unless the attract-mode
demo is running — the game's `+0xe5`, which is **launch mode 3**
([below](#the-launch-mode-and-what-mode-4-is--read-and-measured)); an earlier
reading of this document took that byte for a save being loaded — the mission
set-up creates the briefing object (`0x10030dd0`, one global at `0x1010a148`)
and starts it (`0x10031130`):

1. It looks up `mission.cfg`'s `briefing` object and its `filename`, and loads
   the waypoints ([above](#how-the-player-runs-it--read)). **A mission without
   one, or a file that fails to load, has no briefing**: the object is
   destroyed and play starts at once.
2. It copies the game's `+0xd4` string, **the first line of the mission
   directory's `descr` file**, as the title. The mission loader reads that line
   with `fgets` into 128 bytes (`0x1005dfb1`–`0x1005e08a`); Mission 01's is
   *Line of Fire*.
3. It reads `Iron_3D.ini`'s `[CS] SUBTITLES` as an integer: subtitles show
   when it is not 0. **Without the key they do not show** (*read* 2026-12-13): the
   reader hands `GetPrivateProfileStringA` the default `error`
   (`0x10005470`, `0x10005513`, the string at `0x10102a70`), and that reads as 0.
4. It stops the CD music (`0x1008e620`) and plays `mission.cfg`'s `cd_track`
   if there is one.
5. It creates the camera (`0x100364a0`) and aims it at waypoint 0: at its
   `CameraXYZ`, looking at its `TargetXYZ` (`0x10030220`).

Then every unit but the hero is paused (below), a shown cursor is hidden
(`0x100a2aaa`), and the level's state word `+0x710` becomes **5**.

**The first frame.** The per-frame update does nothing while no waypoint is
current. The first time the screen is drawn (`0x100315b0`, its `+0x1a9`
latch) it sends the player to waypoint 0 at the timer's time now (`ITimer`
slot 2, milliseconds). **The clock of the flythrough starts on that frame.**

**Each frame in state 5.** The game frame updates the player with the timer's
time (`0x100a55c0`, the state-5 case) and the screen layer draws the briefing
screen **and nothing else** (`0x1008d302`): no HUD, no message box, no
objectives screen, no map.

**Esc ends it, Pause is swallowed, and no other key does anything** (*read*
2026-12-18). A window message takes three ways in, and state 5 shuts two of them:

- **To the hero's table** (`World3D.dll`'s `UpdateManualEventsList`, the rows of
  [14-controls.md](14-controls.md#a-row-that-stays-down--read)): the message routine
  hands it on only in view states 1, 3 and 6, and not under the pause byte
  (`iron3d.dll:0x100a0e42`–`0x100a0e6a`; the import's one caller). In state 5 no key and
  no mouse move reaches the hero, though the hero alone is not paused.
- **To the game's commands**: the bindings' lookup returns at once in state 5, as in the
  attract-mode demo (`0x10071c21`, `0x10071c2e`), so no `.man` command runs — no F1, F3,
  F7 or F8, no chat and no map.
- **To the input listeners**, in every state but 0 (`0x100a0e71`), each asked in turn
  until one takes it. The game's own key-down handler (`0x10070db0`) has four cases,
  through its index at `0x10071168`:

  | key | in state 5 |
  |---|---|
  | Esc (`0x1b`) | after the pause byte, the demo, a game not being played and the help screen, none of which a briefing can have, **sets the player's finished byte** (`0x10070e64`–`0x10070e75`) |
  | Pause (`0x13`) | **taken and dropped**: the case answers 1 at once in state 5 (`0x10071094`–`0x1007109b`), so the briefing does not pause |
  | the digits 1 to 9 | only in view states 1 and 3 (`0x100710fa`–`0x10071108`); not taken |
  | Scroll Lock (`0x91`) | only with `DEBUG_KEYS_ON` (`0x1007105c`), which the install does not set ([40-command-mode.md](40-command-mode.md#the-other-debug-keys--read)) |

  Its other handlers act no more: R and L as characters only once the mission is lost
  (`0x100711f0`), D, I, O, P, W and `[` only with `DEBUG_KEYS_ON`; Alt with W, C, B, R or P
  only in `CState` modes 3 and 4, a command view, and Alt+D and Alt+F only with
  `DEBUG_KEYS_ON` (`0x10071710`). The other five listeners take a key only while they are
  up: the warbot designer (`0x10055e80`, its `+0x2c`), the game menu's save page
  (`0x10065be0`) and the help screen (`0x10067950`), each opened by a command or a building's
  screen, neither of which state 5 has; and two edit fields the mission set-up makes
  (vtable `0x100e5ec0`, `0x1005e3ac`, `0x1005e3ff`), while their `+0x40` is 1, whose setter
  was not followed.

**No mouse button does anything either** (*read* 2026-12-18). A button takes the same three
ways in. The hero's table and the bindings shut it out in state 5 as they shut out a key, and of
the game's listener's slots ([42-selection.md](42-selection.md#the-mouses-way-in--read)):

- **The left button going down** (slot 4, `0x100714d0`) sets the held flag and its stamp, which
  only the band's 0.35 s test reads, and the band starts only in view state 2 (`0x10071476`). It
  passes the click to the interface's handler (`0x1008d690`) unless the demo runs or the view
  state is 1 with a cockpit or 6 with a building -- and **that handler swallows it while the
  objectives screen is up** (its `+0x592`, `0x1008d6e1`–`0x1008d6ef`), answering it taken, so
  the band's anchor is not set either. The screen is up throughout every briefing: the game's
  set-up opens it (`0x1005e117`–`0x1005e15a`) on the two conditions a briefing needs, the
  parameter block's `+0x154` set and the demo byte `+0xe5` clear, before the level is loaded and
  the briefing with it (`0x1005e194` → `0x100a1d60`, which loads a save instead when `+0x154` is
  clear, `0x100a1e24`); and only its own draw takes it down, 7 s after its first, a draw state 5
  does not make ([35-hud.md](35-hud.md#when-it-opens-and-closes--read-and-seen)). F12, the one
  other way, is a command, and the bindings run none in state 5.
- **The left button coming up** (slot 5, `0x10071620`) clears the held flag and acts only on a
  band, the cursor in state 7, which a briefing never has.
- **The right button going down** (slot 6, `0x100716b0`) goes to the right button's handler
  (`0x1008fb00`) in state 5, and that does the first of its seven things that applies
  ([42-selection.md](42-selection.md#a-right-click--read)): none does. There is no band; the
  pick mode and the selection's kind are 0, as the set-up leaves them (`0x1005c78a`,
  `0x1005c790`) and as only a click, a band, a panel's row, a pod or a change of the interface's
  mode sets them otherwise; and the satellite map is shut, as its constructor leaves it
  (`0x10073169`) and as only a command, a panel's click, an order's route or the demo's
  director opens it (the four callers of `0x100740f0`).
- **The right button coming up and the wheel** (slots 7 and 9, `0x10065cf0`, `0x10065d90`)
  answer 0 at once in every state.

So a briefing can be skipped by Esc alone.

**Ending.** The player sets its finished byte (`+0x1a4`) when the last edge
is done, and Esc sets it at any time (`0x10070e75`). The next game frame
(`0x1005e7a4`):

1. destroys the briefing object (`0x10030ed0`). Its destructor
   (`0x10030f10`) asks the resource manager to drop its cache (slot 10,
   `services.dll:0x10008e70`), calls slot 11 of `Ngi32.dll`'s 3D sound object
   (`niGet3DSound`, not followed), and **plays the mission's `THEME`** through
   the sound server's slot 2;
2. sets the driven unit's record (`+0xaec`) back to `+0xa2` = 1 and `+0x9c` =
   0, and calls its `+0x50` object's slot 10 (the start called slot 9; neither
   followed);
3. un-pauses every object (below) and sets the state word to **1**;
4. wins the mission if `mission.cfg` says `only_briefing`
   ([34-progression.md](34-progression.md#after-the-outcome--read-and-measured)).

A skip is the same ending one frame after Esc. **The fade goes with the
screen**: it is drawn only in state 5.

**The objectives screen that follows** is not the briefing's. The mission
set-up opens it before the briefing starts when not loading a save and the
parameter block's `+0x154` is 1 (`0x1005e11f`–`0x1005e147`; the executable
sets it, and a load from inside the game clears it,
[34-progression.md](34-progression.md#after-the-outcome--read-and-measured)).
It shows once the state word is no longer 5. In the recording it is up at 99.6 s, 0.4 s
after the model's end (*measured*).

### The world meanwhile — *read*, and *derived*

- **Every unit but the hero is paused, and no building.** `0x100a1ca0` walks
  **one** of the queue's lists, class 4's (`push 4` at `0x100a1cb8` into slot 13,
  `0x100a1cbb`: the units), and sets property `0x20a` to 1 on each whose `Type`
  is not `0x1020000`, and to 0 at the end. This page had it walk every object
  (corrected 2026-12-13); the buildings are list 3, which the main teleport's
  power walk asks for by the same slot
  ([27-ownership.md](27-ownership.md#teleport-in-0x8000--read)). So a building's
  behaviour goes on under the briefing — its places, its radar and its guns, its
  own takt — and C02 M04's shows it: the enemy's teleport has its field on at
  49.5 s ([13-control.md](13-control.md#a-buildings-load-group--read-and-measured)).
  `MBehaviour` keeps the property at `+0xa08` (`Behavior.dll:0x1000ab0d`). Setting it stops the unit (`0x1003c540` on its
  walker). Clearing it sends the unit's task planner to where it stands
  (`0x10034930`). While it is set, the behaviour takt returns early
  (`0x10004f20`): no default or restored orders, no places, **no radar, no
  unit takt and no fire control**.
- **The clan scripts wait.** The game frame calls no SuperAI `Mission` handler
  and no clan takt in state 5
  ([34-progression.md](34-progression.md#when-the-mission-handler-runs--read)),
  so no mission message plays until the briefing is over (*derived*). Their
  distributors' clocks run on under it, started as the mission loads, so a clan's
  first takt opens on a distribution step as long as the briefing
  ([23-economy.md](23-economy.md#how-often-and-where-it-settles--read-with-a-derived-settle-point)). It also
  skips the driven unit's loss test (`0x1005ed75`).
- **Nothing in the briefing moves a unit.** The hero stands at its spawn: the
  camera of waypoints 8–12 looks at (433.119, 477.063, 14.099), the hero's
  (433.0, 477.1, 14.1), and the recording shows it there.
- **The sky's clock runs.** *Measured*: the sky above the recording's view is
  (110, 61, 82) at 9.5 s, (95, 66, 90) at 30 s, (166, 154, 199) at 70 s and
  (182, 169, 208) at 85 s. Mission 01's day is 900 s and starts at 01:30
  ([10-sky.md](10-sky.md#where-the-clock-starts)), so the briefing's 98 s
  carry it to about 04:10: from `#642d3c` at 01:30 through `#aa7896` at 02:40
  to `#beaad2` at 03:40. The early purple is dawn (*derived*).
- **Music.** No `THEME` plays until the end. In the recording the sound is
  near silent, some 40 dB under the voices, from 94.5 s to 99.5 s, and music
  starts at 99.65 s (*measured*).

### The launch mode, and what mode 4 is — *read*, and *measured*

The byte that gates the briefing is one of five **launch modes**, and the set
is worth writing out here: one of them stops a briefing playing, and one of
them is the long-open question of what game mode 4 is.

The mode is the **first word of the shell's parameter block** — the block the
shell hands the game, `[game + 4]`, the same one whose `+0x154` says whether a
saved game is being loaded and whose `+4` holds the mission directory. The
mission set-up loads it at `0x1005c73a` and turns it into three bytes on the
game at `0x1005c748`–`0x1005c766` — `cmp [eax], 2` → `+0xe4`, `cmp [eax], 3` →
`+0xe5`, `cmp [eax], 4` → `+0xe6`. Every address in this section was reached by
a continuous decode from its own function's entry.

Every writer of that word is in the shell, and between them they name the
modes:

| mode | written at | what it is |
|---:|---|---|
| 0 | `0x10008fad` | no game: the shell's page transition (`0x10008e90`) clears the word when its argument is 0 or 2 |
| 1 | `0x10028f42`; `0x1000387c` | a **single mission** (`missions/single.`), and a campaign mission from any campaign but the first |
| 2 | `0x10007334` | **multiplayer** — the function at `0x100071b0` that asks for `LOGIN` and `PASSWORD` |
| 3 | `0x10006d77`, `0x10007183` | the **attract-mode demo**, from a menu item and from the idle timer whose interval is `demo_run_interval` (`0x10006523`) |
| 4 | `0x1000387c` | a mission of **campaign 0** |

**Mode 4 is the training campaign** (*read*). The campaign screen's command
handler (`0x10003740`) fetches the block and computes the word from the chosen
campaign's index in five instructions at `0x1000386e`–`0x1000387c`:
`mov ecx, esi` · `neg ecx` · `sbb ecx, ecx` · `and ecx, 0xfffffffd` ·
`add ecx, 4`, which is **4 when the index is 0 and 1 otherwise**. Campaign 0 is
`MISSIONS/CAMPAIGN/CAMPAIGN.00`, *TARA. THE HOME BASE* — *Line of Fire*, *The
Constructor*, *The Field Base* and *Teleport*, the four training missions. So
the reading this document called a guess is now read out of the shell, and it
is exactly the training campaign rather than campaigns in general.

*Measured*, from the other side: the two messages the game asks for itself in
mode 4 — id 22 as a build command (`0x10058015`) and id 100 when the unit the
player takes over is a flyer (`0x100638a9`) — are each defined in exactly
**one of the install's 16 `messages.cfg` files**, `CAMPAIGN.00/Mission.03` and
`CAMPAIGN.00/Mission.02`. Both live in the one campaign the shell gives mode 4.

**Mode 3 forces the mission** (*read*). With `+0xe5` set, `0x1005ddc8`–
`0x1005ddf8` overwrites the parameter block's mission directory at `+4` with
`missions\autodemo.00\`, which is a real directory in the install. That is what
makes `+0xe5` the demo rather than a save being loaded: a save is what
`+0x154` = 0 means, and the two sites that set mode 3 both set `+0x154` to 1.
It is also the byte the briefing tests, so **the demo plays its mission with no
briefing**.

### The screen — *read*, and *measured*

The screen draw (`0x100315b0`) makes these GUI-server calls
([35-hud.md](35-hud.md#how-the-radar-draws--read)'s table), in this order:

| # | call | arguments | what |
|---:|---|---|---|
| 1 | filled rectangle, alpha kept | (0, 0) – (display width, display height), `0x00000000` + alpha round(fade × 255) | the fade, over everything drawn before it |
| 2 | filled rectangle | (0, 0) – (640, 75), `0xff000000` | the top bar |
| 3 | filled rectangle | (0, 405) – (640, 480), `0xff000000` | the bottom bar |
| 4 | text with a shadow | `MENU_FONT` (the game's `+0x14`), the title, (20, 20), `0xff808080` | the title |
| 5 | text with a shadow, per line | `GAME_FONT` (`+0x10`), line *i*, (10, 410 + *i* × *l*), `0xff808080` | the subtitle, only when `SUBTITLES` is on |

- **The fade is under the bars and the words**, which are drawn after it. The
  recording shows the title and the first subtitle over black from 1.20 s.
- **The line step** *l* is round((`GAME_FONT`'s height + 1) ÷ *sy*), the height
  in pixels, *sy* the display's height ÷ 480 (`0x10031763`–`0x10031786`).
  Every line of the text is drawn; there is no cap.
- **The text** is the current waypoint's `TextResID`, looked up through the
  resource manager, and is re-wrapped only when that id changes
  (`0x10031840`). An empty id clears it. The wrap (`0x10093140`, the same one
  the message box uses) fills a line while its words fit **0.98 × 640 × *sx***
  pixels (*sx* the display's width ÷ 640), and breaks at a newline.
- After drawing, the draw puts the 3D viewport back to (0, 75) – (display
  width, display height − 75) in pixels (`0x100317ee`), the rectangle the
  camera was created with (`0x100319e0`). At 640 × 480 that is exactly the gap
  between the bars; above that it reaches under them.
- That rectangle is also what the camera takes in. Its six planes and its far
  rectangle are its viewport's (`Terrain.dll:0x1008247a`–`0x100825c5`), so a tree
  that stands under it is not seen, and an effect that draws only while its owner
  is (`0x800`) is not drawn, though the frame's own shape would have it in. *Seen* in
  "Let's Play - Parkan: Iron Strategy, Part 9 "Dead City"" (jCwaTHDE8RM, 0:41.5 to 0:45.5):
  the plume of the tree `s_tree_43` at (1021, 320), whose sphere of 24.8 reaches a whole
  4:3 frame's lower edge from 16 to 19.7 s and never this rectangle's, is in none of
  its frames. openparkan drew it along the picture's lower edge until 2026-12-23.

*Measured* at 960 × 720:
- the bars cover y < 112 and y ≥ 608;
- the title's ink is x 30–140, y 31–47, 1 px below its pen at (30, 30);
  "MISSION COMPLETE !" sits the same way below its pen in the same recording;
- the subtitle's lines start at x 15 and y 616, 626, 636, 648, 658 and 668,
  which is 10.5 px (a step of 7) rounded;
- the widest of its lines ends at x 943, inside 15 + 0.98 × 960;
- both texts are grey, ink up to (147, 147, 147).

### The camera — *read*, and *measured*

**What it sees.** `0x10031130` creates the view with a near and far of **3
and 700** and an angle of **1.04 rad** (`0x10031532`–`0x1003153c`). Those land
in the view's parameter block at `+0xc`, `+0x10` and `+0x14`, where the unit
camera puts its 0.1, 1000 and 1.3 ([30-turrets.md](30-turrets.md)), so the
angle is horizontal. That near and far are what the two numbers are is the
same *guess* as there. The near of 3 clips nothing: each pass that draws the world puts its
own, 0.5, over the camera's ([10-sky.md](10-sky.md#the-dome)). *Seen* in "Let's Play - Parkan:
Iron Strategy, Part 8 "Brute Force"" (Q5lESz4E-dw): C04 M01's camera closes on the hero, who
stays whole until he slides out of the frame (1:00.2–1:01.8, 25.6 to 27.2 s in); openparkan,
drawing with the 3, cut him open from 26.0 s until 2026-12-23. Each frame the zoom sets the angle to
(1 − *z*) × 1.04 + 0.2 × *z* (`0x10036c90`), and *z* is 0 on every shipped
waypoint.

*Measured*, from the waypoint-1 camera at 9.5 s:
- the targets `M_targ` 15 and 16 and the trees at (771.0, 394.9) and
  (875.3, 568.8) project, through 1.04 rad across 960 pixels centred on
  (480, 360), within about 10 px of where the recording shows their bases;
- 1.3 rad would put `M_targ` 15 80 px nearer the middle;
- **the pixels are square**: the vertical scale is the horizontal one, and the
  letterbox only clips.

**How it is aimed** (`0x1002f6d0`, `0x1002fec0`, `0x10030220`, `0x100303d0`,
all *read*). With the eye *E* and the look-at point *A*:
- F = normalise(*A* − *E*);
- R = normalise((0, 0, 1) × F);
- U = F × R.

The camera's matrix columns are F, R, U and *E*: x forward, y left, z up. **The
world's z is always up, so a briefing camera never rolls**, and one looking
straight up or down has no R.

### Every frame of the path, exactly — *read*

The fields are the record's ([above](#how-the-player-runs-it--read)). Times are
the timer's milliseconds × 0.001. The player keeps:
- the time of arrival *t*ₐ and of leaving *t*ₗ;
- the eye *P*₀ when it left;
- the look-at *A*₀, which is **the leaving waypoint's own `TargetXYZ`**, not
  where the camera was looking;
- the destination's camera *P*₁ and target *A*₁, which are *P*₀ and *A*₀ again
  when there is no next stop;
- a velocity *V*.

The update (`0x1002f480`) does this each frame:

1. **The fade and the zoom** (`0x10030120`), by *t* − *t*ₐ:
   - level = *f*ᵢ + (*f*ₙ − *f*ᵢ) × (*t* − *t*ₐ) ÷ `FadeTime` while that is
     under 1;
   - after that, or with `FadeTime` 0, the next stop's *f*ₙ at once;
   - on a `jump` waypoint the level is *f*ᵢ, and the edge overrides it.
2. **The dwell.**
   - A `flyaround` places the eye (below).
   - The dwell ends when `WaitForTime` is clear, or when *t* − *t*ₐ ≥
     `WaypointTime`.
   - Leaving (`0x100308a0`) takes *P*₀ from the camera, *A*₀, *P*₁, *A*₁ and
     *t*ₗ = *t*, builds the spline if the edge is one, and runs the edge in
     the same frame (`0x1002f600`).
3. **The edge**, with *s* = *t* − *t*ₗ and *T* = `EdgeTime`. When *s* ≥ *T*
   the destination is arrived at in the same frame (`0x1002f0d0`):
   - its voice, *t*ₐ = *t*, *f*ᵢ and *f*ₙ, the orbit;
   - then its fade and dwell;
   - with no destination, the player stops and the briefing ends.
   - Arrival runs its dwell, and its edge if the dwell is already over, at
     once. If that edge is over in the same frame, which only an `EdgeTime` of
     0 would do, the player stops and the briefing ends there; a zero edge
     left in a later frame goes straight on to the next stop instead. No
     shipped waypoint has a zero `EdgeTime` (*measured*, 0 of 378).

**The edges** (`0x1002f6d0`):

- **`linear`**, while 0 ≤ *s* < *T* (and *T* > 0):
  - with *u* = *s* ÷ *T*, eye = *P*₀ + *u*(*P*₁ − *P*₀) and look-at = *A*₀ +
    *u*(*A*₁ − *A*₀);
  - otherwise eye *P*₁ and look-at *A*₁;
  - *V* = (*k*, *k*, *k*) with *k* = |*P*₁ − *P*₀| ÷ *T* whenever *T* > 0, at
    and past the end too, **one speed in all three components**, not a vector;
    0 when *T* is 0.
- **`jump`**, *V* = 0. *f*ᵢ and *f*ₙ are this waypoint's and the next's
  `FadePercent`, and *h* = *T* ÷ 2:
  - for *s* < *h*: eye *P*₀, look-at *A*₀, fade *f*ᵢ + (1 − *f*ᵢ) *s* ÷ *h*;
  - for *h* ≤ *s* < *T*: eye *P*₁, look-at *A*₁, fade 1 + (*f*ₙ − 1)(*s* − *h*) ÷ *h*;
  - after that: *P*₁, *A*₁ and *f*ₙ.
- **`spline`** (`0x1002cc50` builds, `0x1002ce90` evaluates, `0x1002cfa0`
  differentiates):
  - the curve H(*p*₀, *p*₁, *a*, *b*; *u*) = *p*₀ + *a u* + *c*₂ *u*² + *c*₃ *u*³;
  - *c*₂ = 3(*p*₁ − *p*₀) − 2*a* − *b* and *c*₃ = *a* + *b* − 2(*p*₁ − *p*₀);
  - *u* = *s* ÷ *T*, clamped to the ends: a cubic Hermite with end tangents
    *a* and *b*;
  - eye = H(*P*₀, *P*₁, *T V*₀, *T V*₁; *u*);
  - look-at = H(*A*₀, *A*₁, 0, 0; *u*), which eases in and out;
  - *V* = (*a* + 2*c*₂*u* + 3*c*₃*u*²) ÷ *T* inside the edge, but *T V*₀ at its
    start and ***T V*₁ at its end**.

  *V*₀ is whatever *V* the previous phase left. *V*₁ is set by the destination
  (`0x10030a10`):
  - a `continuous` destination whose own edge is a `spline` gets
    (*P*₁ − *P*₀) ÷ (*T* + *T*ₙ), with *T*ₙ the destination's `EdgeTime`: along
    the edge into it, at that edge's length over both edges' times;
  - a `continuous` destination whose own edge is `linear` gets 0;
  - a `flyaround` destination gets its orbit's tangent (−ω *d*ᵧ, ω *d*ₓ, 0),
    with *d* = its camera − its target and ω = 2π ÷ `RotateTime` (the loader
    keeps ω at `+0x6c`);
  - anything else, and an edge with no destination, gets 0.

  The first two are what a longer sum comes to, one written as if for a tangent
  shared with the edge after: normalise(â + b̂) × (|*a*| + |*b*|) ÷ (*T* + *T*ₙ),
  a unit vector of 0 for a length of 0, and *b* ÷ *T*ₙ for the `linear` stop.
  *a* is *P*₁ − *P*₀ (`0x10030a9e`). But *b* is not the way to the stop after: it is
  the *destination's own* camera less *P*₁ (`0x10030acb`, and `0x10030c6f` for the
  `linear` one), and *P*₁ is that camera, so *b* is 0. The function works out one
  stop's index, the destination's (`0x10030a48`–`0x10030a83`), and never the one
  after; so it asks for none either, and a last stop whose own edge is a `spline`,
  as C01 M04's is, is arrived at moving. This document had *b* reach the stop
  after until 2026-12-23
  ([Against the recording](#against-the-recording--measured), "Where a spline goes").
- **`flyaround`**, during the dwell (`0x1002fec0`). Arrival keeps the eye's
  bearing about the target, θ₀ = atan2(*E*ᵧ − *A*ᵧ, *E*ₓ − *A*ₓ) (0 when
  closer than 0.0001), its horizontal distance *r* and its height *z*. Then:
  - θ = θ₀ + ω(*t* − *t*ₐ);
  - eye = (*A*ₓ + *r* cos θ, *A*ᵧ + *r* sin θ, *z*), looking at the target;
  - *V* = (−ω*r* sin θ, ω*r* cos θ, 0);
  - so the orbit turns anticlockwise seen from above.

**The voice** starts on arrival through the sound server's slot 2
(`0x10030836`), which plays it at once past the message queue and stops
nothing ([34-progression.md](34-progression.md#messages--read-and-measured)).

- *Measured*: under the model, 164 of the 165 briefing voices end before the
  next voice starts or the briefing ends. The one that does not,
  `CAMPAIGN.02/Mission.03`'s `C02M03_T01`, runs 0.05 s over. So whether a
  voice cuts another never shows.
- In the recording, the sound rises 0.08 to 0.17 s after the subtitle changes on
  nine of the ten voiced waypoints after the first, and 0.47 s before it on
  T01_T03. The recording's sound and picture are not locked closer than that;
  that is a *guess*.

### Against the recording — *measured*

Mission 01 lasts **97.965 s** under the model. The recording's events, found
by frame differencing, against the model's arrival times + 1.20 s:

| waypoint | what changes | model | recording |
|---:|---|---:|---:|
| 0 | title and T01_T01 over black | 1.20 | 1.20 |
| 1 | T01_T02; fade in over 3.024 s | 4.90 | 4.93; the picture rises from 5.03 to 8.0 |
| 2 | `jump`: black at its middle | 10.98 | 11.07 |
| 5 | fade out over 2.071 s | 33.14 – 35.21 | black by 35.27 |
| 7 | fade in over 2.038 s | 35.71 | rising from 35.83 |
| 8 | T01_T03 | 37.74 | 37.83 |
| 12 | T01_T04 | 60.05 | 60.17 |
| 13 | `jump`, subtitle cleared | 64.11 | 64.30 |
| 14 | MIS_OBJ, *Battle Mission:* | 66.18 | 66.37 |
| 15–17 | T01_T05, T01_T06, T01_T08 | 68.23, 70.79, 73.29 | 68.43, 70.97, 73.47 |
| 18 | `jump`, cleared | 77.31 | 77.60 |
| 19, 20 | T01_T09, T01_T10 | 78.84, 85.92 | 79.17, 86.23 |
| 21 | `jump`, cleared | 88.97 | 89.27 |
| 22 | T01_T11 | 90.53 | 90.87 |
| 24 | cleared; fade out over 2.052 s | 96.61 | 96.97; black by 99.0 |
| — | the end | 99.17 | the objectives screen at 99.6 |

**The recording falls behind by about 14 ms a waypoint**, 0.35 s over 25. That
is *derived* from the update. A phase ends on the first frame past its time,
and the next phase counts from that frame, so each change loses part of a
frame; 14 ms is half a frame at about 35 frames a second.

**The game's own clock can be read off a 60 fps recording** (*measured* 2026-12-24). While the eye
stands still and only the look-at turns, the picture's shift from one frame to the next is the rate of the
turn times the time the game took to be between them. Over stop 8 of C03 M03, whose eye rests for the
5 s of its `linear` edge, the shift of a 600-pixel strip of the ground ("Let's Play - Parkan: Iron Strategy,
Part 7", SClHxo5ydjQ, 191 frames of 0:33.7–0:36.8) comes to **16, 17 or 18 whole milliseconds** a frame,
with 0.12 ms left over: the timer's milliseconds, one new game frame in each of the recording's, 3186 ms over
191. Such steps leave two paces (*derived*): one pass a refresh of the display, or passes about a
millisecond apart. Passes 3 ms apart would step by 15 and 18. **It was one pass a refresh** (*measured*
2026-12-27). One flame in that shot, ~~which needs passes of 4 ms or less~~, stands up its ten particles where the
recording has them with a pass a refresh and in no other way that was tried
([11-effects](11-effects.md#a-still-effects-particles-turn-about--read-measured-and-seen)). The effects go by the
same clock kept as a single, which on this machine stepped by 8 ms, and the plume of 0:44 to 0:46 moves by 16
ms a frame and every twelfth by 24
([11-effects](11-effects.md#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen)).

**Mission 04 needs nothing the first two did not** (*measured*).

- **The path.** Its 22 waypoints use `spline`, `linear` and `jump` edges, and
  `continuous` and `flyaround` dwells, all of which Missions 01 and 02 already
  use. The two `flyaround`s, 17 and 19, dwell one turn each: 5.50 and 5.54 s
  against `RotateTime` 5.52 and 5.55.
- **The length.** It lasts **68.1 s**.
- **Against its recording.** The darkest frame of each of its five `jump`s
  falls at the jump's middle, the model's arrival + 1.2 s + half the edge:

  | waypoint | model | recording |
  |---:|---:|---:|
  | 4 | 22.31 | 22.23 |
  | 8 | 30.06 | 29.97 |
  | 14 | 44.40 | 44.40 |
  | 16 | 50.04 | 50.00 |
  | 18 | 59.60 | 59.70 |

- **What follows.** The objectives screen is up at 69.4 s, 0.1 s after the
  model's end, and the cockpit follows 7.0 s later.

**Where a spline goes** (*measured* 2026-12-23), the end tangent read as above against the
stop-after reading this document had:

- **The eye.** C01 M02's edge 5, against 138 of the eyes fitted to the bridge's four green
  sign lights in "Let's Play - Parkan: Iron Strategy, Part 1" (9_rcJkRzgZQ, every frame of
  368.38 to 369.48 and 370.82 to 371.98 s;
  [03-terrain.md](03-terrain.md#a-sprite-that-goes-without-the-depth-test--read-and-measured),
  "Seen in a recording"). The edge's start is put at 365.13 s, the next jump's darkest frame
  (376.93 s) less half its 2.549 s and the 10.529:

  | end tangent | eye, rms | look, rms | highest z |
  |---|---:|---:|---:|
  | along the edge into the stop | 2.66 m | 0.34° | 140.5 |
  | shared with the stop after | 65.0 m | 18.4° | 186.7 |

  The recorded eyes hold z 140.3 to 141.8. Left free, the start that fits best is 365.12 s.
- **The picture.** Frames of C01 M02 rendered at the recording's seconds (its briefing's 0 at
  330.40 s), 640 × 480, the correlation of the two pictures' edges and the shift that aligns
  them best:

  | briefing, s | as read | shared with the stop after |
  |---:|---|---|
  | 5 | 0.22, 4 px off | 0.12, 57 px |
  | 6 | 0.31, 3 px | 0.15, 54 px |
  | 8 | 0.39 | 0.20 |
  | 12 | 0.42 | 0.14 |
  | 13 | 0.60, 0 px | 0.19 |
  | 38.5 | 0.24, 5 px | 0.01, no match |
  | 41.5 | 0.39, 2 px | 0.18, 8 px |
  | 44.5 | 0.67, 0 px | 0.41, 1 px |

  Seconds 5 to 13 are stop 1's edge, 80.6 m from where it was, and 38.5 to 44.5 stop 5's.
  The read's picture is the nearer at each of the 18 seconds compared, though from 32.0 to
  37.0 s both correlate poorly, 0.11 to 0.14 against 0.03 to 0.10.
- **A second mission.** C02 M04's stop 12, whose 98 m spline goes 19.0 m from where it was, in
  "Part 4" (the briefing's 0 at 929.0 s): 0.39, 0.54, 0.50 and 0.59 at 29.6, 30.0, 30.4 and
  30.8 s, 0 or 1 px off, where the other reading gives 0.24, 0.35, 0.33 and 0.34, and 1, 5, 7
  and 4 px. *The control*, an edge the correction leaves alone, at 24.0 s: the same 0.24 from
  both.
- **The start after a `linear` edge**, the (*k*, *k*, *k*) above, shows on the same mission's
  stop 14, which the correction leaves alone too. At 37.0 s the recorded picture is 2 px off the
  rendered one in height, where a start from rest would stand 92 px off it for far things, and
  one along the edge before, 77 (*derived*). It is 26 px off across, and 49 at 38.0 s, both 0.07 s
  at the rate the picture turns there: a render plays a frame a tick and has lost 0.09 s to its
  stops by then, and the recording 0.02 and 0.05 s at the jumps either side.
- **How many.** Of the 89 splines, 32 arrive at a `continuous` stop left by a spline, 24 at one
  left by a `linear` edge, 17 at one left by a `jump`, 2 at a `stay`, 1 at a `flyaround`, and 13
  have no destination. **40 move**, by 1.6 to 83.6 m at their widest, in 14 missions: C00 M01,
  M02 and M04, C01 M02 to M04, and all of C02's and C03's four. Ten of the 40 join two stops at
  one camera, where it now stands still and used to wander by up to 56 m; C01 M04's last edge,
  0.5 s with no destination, drifts 4.9 m out and back where it used to stand. No time moves:
  arrivals, voices, fades and the end are the dwells' and the edges' alone.

### For an engine

1. Load the waypoints, the title from `descr` and the subtitle switch. Set
   property `0x20a` on every unit but the hero: stop it, and give it no
   orders, radar, fire or scripts. Skip the clan scripts' `Mission` and takts.
   Keep the sky's clock running. Draw no HUD.
2. On the first drawn frame, arrive at waypoint 0 at the time now.
3. Each frame run the update above:
   - draw the world through the eye and look-at with a 1.04 rad horizontal
     angle, square pixels, z up and no roll;
   - over it, the fade, the two bars, the title and the wrapped subtitle.
4. When the last edge ends, or on Esc:
   - un-pause the objects;
   - start `THEME`;
   - open the objectives screen if it was asked for;
   - hand the view to the cockpit.

## What it says, and in whose voice

Both ids resolve, by the two routes [20-resources.md](20-resources.md)
describes:

```
TextResID  = "T01_T01"  →  DATA/TextRes.cfg  →  string 8 of TextRes.dll
SoundResID = "T01_T01"  →  mission.cfg's briefing_sounds  →  t01_t01.wav in voices.lib
```

**165 of 165 voices resolve**, every one through the mission's own
`briefing_sounds` descriptor — never through `tutorial_voices`, which serves
the in-mission messages instead. The two roles do not overlap.

**275 of 278 subtitles resolve.** The three that do not are all in the final
campaign mission, `CAMPAIGN.05/Mission.02`: `ISFINAL_04`, `ISFINAL_05`, and a
waypoint whose `TextResID` is a lone backtick. `TextRes.cfg` carries
`ISFINAL_01` to `ISFINAL_03` and stops. The **voices for all of them are
present** and resolve, so the finale plays its dialogue with two subtitles
missing — a gap in the shipped English build, not in the reader. The backtick
waypoint has `WaitForText = false` and no sound, so it is a placeholder for
*no text* that was typed wrong.

**A stop whose id has no string leaves the last subtitle up** (*seen*, "Let's Play - Parkan: Iron
Strategy, Part 10 "The Last Gate" (Final)", hR6FlNr1H38). `ISFINAL_02`'s line comes up at 19:29.7 and
goes at 19:46.4, briefing time 60.9 to 77.6 s. That is through the stops of `ISFINAL_04` and `ISFINAL_05`,
from 68.8 s, and up to the one after them, whose id is empty. So an empty id clears the line and one that
is not found does not.

**Why** (*read* 2026-12-24). The briefing's frame compares the stop's id with the last one it looked up, and
does nothing while they are the same (`iron3d.dll:0x10031840`). For an empty id it clears the lines
(`0x10031909`). For any other it asks the resource manager for the string (`services.dll`, slot 7,
`0x1000a730`), which answers the empty string for an id it does not know (`0x1000a7aa`, the string at
`0x100462f4`), and hands that to the wrap. The wrap returns −1 on an empty text **before** it clears the
lines it was given (`0x10093140`, the test at `0x1009317d`–`0x10093194`), so the old ones stay up. openparkan
does the same: *The Epilogue*'s last line is up from 60.7 to 77.6 s.

## `messages.cfg` — the in-mission dialogue

Sixteen of the twenty carry one beside the briefing:

```
object  message1
  message_index   = 0
  text_resource   = "T01_T01"
  voice_resource  = "T01_T01"
end
```

**99 messages, and every text resource resolves.** Those 16 are exactly the
missions whose `mission.cfg` declares `tutorial_voices`.

`message_index` is an **id, not a position** — three files prove it: one skips
6, one skips 20, and one jumps from 14 to 100.

**The clan scripts ask for a message by that id** (*read*). `iron3d.dll`
builds a map from `message_index` to message when the mission loads
(`0x10094e90`) and plays one by id (`0x10094e30`). It is asked from two
places:

- **The game callback** every clan's SuperAI is created with (`0x10060ce0`,
  pushed at `0x100391a5`). A script calls it with two values, and the first is
  one of `varset.var`'s own `Messages` constants: `SYSTEM_MESSAGE` 0 records
  the mission's result (`MISSION_FAILED` / `MISSION_COMPLETE`),
  **`MESSAGE_INFO` 1 plays the message whose id is the second value**,
  `CLAN_HERO_KILLED` 2 does nothing in this build, and `OBJECTIVE_COMPLETE`,
  `OBJECTIVE_FAILED` and `OBJECTIVE_PROGRESS`, 3 to 5, set an objective's
  state ([17-saves.md](17-saves.md)). In `ai.dll` the call is made by the
  handler stored at the interpreter's `+0x78` (`0x1000c266`), which evaluates
  two operands and passes them on.
- **`iron3d.dll` itself**, in game mode 4: id 22 as a build command puts the
  building's model under the cursor (`0x10058015`, in `0x10057f00`,
  [34-progression.md](34-progression.md#what-the-scripts-ask--read-and-measured-1))
  and id 100 from `0x100638a9`.

**How a message plays** is [34-progression.md](34-progression.md#messages--read-and-measured)'s
(*read*):
- the first request voices it through the sound server's queue, so voices
  play one after another, and files its text in the message history;
- a repeat only adds "Recieved message is already in history";
- a message can set a fourth key, `info_system`, on 46 of the 99.

Measured against the scripts: **every call a script makes with a message
constant goes through one function id, `fn30`** — 244 calls, 99 of them
`MESSAGE_INFO` — and **all 22 literal ids** the clan scripts of 13 missions
pass with `MESSAGE_INFO` are `message_index` values of that mission's
`messages.cfg`; the training missions mostly pass a counter, `dMCount`,
instead. The two ids the game asks for itself are each in exactly one file,
both in the training campaign — 22 in `CAMPAIGN.00/Mission.03`, 100 in
`CAMPAIGN.00/Mission.02` — which is why those files skip to them.

## Not established

- ~~What `flyaround` orbits~~ — **the waypoint's target**, level, once per
  `RotateTime` (*read*; 11 of 11 dwell one revolution).
- ~~Which end of an edge `EdgeTime` belongs to~~ — **the end it leaves**
  (*read*; every fade to black lasts it).
- ~~What `RotateTime` rotates~~ — the `flyaround` orbit, and nothing else.
- ~~Whether `NoisePercent` is static or interference~~ — **neither: this build
  never reads it** after loading. What a value was meant to do cannot be
  learned from this binary.
- ~~What `LoopIndex` other than −1 would do~~ — send the camera to that
  waypoint after this one, instead of the next; an index at or before the
  current one loops the flythrough (*read*; no shipped briefing sets one).
- ~~Who asks for a message by `message_index`~~ — the clan script, through
  the SuperAI's game callback with `MESSAGE_INFO`, and the game itself for 22
  and 100.
- ~~**What game mode 4 is.**~~ — **closed**: a mission of **campaign 0**, the
  training campaign. The word is the shell's parameter block's first, and the
  campaign screen computes it from the chosen campaign's index — 4 for index 0,
  1 for any other — in five instructions at `0x1000386e`–`0x1000387c`
  ([The launch mode](#the-launch-mode-and-what-mode-4-is--read-and-measured)).
  The guess this line used to record was right, and the same reading names the
  other four modes: 0 the shell idle, 1 a single mission, 2 multiplayer, 3 the
  attract-mode demo. The one thing the enumeration does not settle is whether
  any writer sets the word from outside the shell; none was found in
  `iron3d.dll`. Message 100 is still asked when the unit the player takes
  over is a flyer (`0x10075f70`), and a recording of Mission 02 played from the
  campaign shows it as the hero boards its warbot
  ([34-progression.md](34-progression.md#seen-in-a-recording)).
- ~~How a briefing is skipped~~ — Esc sets the player's finished byte and
  the next frame ends it as if the path had run out
  ([How the briefing is shown](#when-it-runs--read)). ~~**What `WaitForClick`
  was for**~~ — **the same answer as `NoisePercent`'s**: this build loads it
  and never reads it, so what a value was meant to do cannot be learned from
  this binary. The control is that the loader's own use of the name is
  findable: `WaitForClick` occurs in exactly one of the install's 22 binaries,
  `iron3d.dll` at `0x101037a8`, and its only references are four inside the
  waypoint loader `0x1002d140` — `0x1002d7c9` and `0x1002e37e`–`0x1002e38f` —
  which parse it exactly as `WaitForTime` at `0x101037b8` is parsed from the
  same function, and `WaitForTime`'s slot *is* read by the dwell.
- ~~The spline's own curve~~ — **a cubic Hermite over `EdgeTime`**, the
  look-at's with zero end tangents
  ([Every frame of the path](#every-frame-of-the-path-exactly--read)).
- **Whether a voice still speaking stops** when the briefing ends or is
  skipped. The destructor drops the resource manager's cache and calls slot
  11 of `Ngi32.dll`'s 3D sound object; neither was followed.
- **What the driven unit's record does with its `+0x50` object's slots 9 and
  10**, called as the briefing starts and ends, and what its `+0xa2` and
  `+0x9c` hold.
- ~~**Which keys do anything in state 5** besides Esc~~ — **read** 2026-12-18: none
  that the install lets act. Pause is taken and dropped, the hero's table and the
  commands' bindings get nothing in state 5, and the rest of the game's own keys ask a
  view state, a mode or `DEBUG_KEYS_ON` that a briefing does not have
  ([When it runs](#when-it-runs--read)). ~~What a mouse button does there is not read.~~
  **Read** 2026-12-18: nothing. The left press goes to the interface's handler, which swallows
  it while the objectives screen is up, as it is throughout every briefing; the right press finds
  no band, pick mode, selection or open map to act on; the rest answer 0
  ([When it runs](#when-it-runs--read)).
  ~~And whether the timer the
  player reads (`ITimer` slot 2) stops when the game is paused~~ — **read**
  2026-12-13: it does, running on the game queue's clock
  ([35-hud.md](35-hud.md#not-established)).
- **The first twelve bytes of the briefing view's parameter block**, which
  `0x100364a0` does not write before handing it over, and the names of the
  near and far planes (a *guess*, as for the unit camera).
- ~~**Whether the ambient variations play** during the briefing.~~ Answered:
  they do. The timer at `0x1005eb44` plays `mission.cfg`'s
  `ambient_music_variation` names, gathered in the mission's set-up
  (`0x1005f650`, called from `0x1005e091`) before the briefing starts, one
  every 10 + `rand()` % 10 s from the first frame on
  ([34-progression.md](34-progression.md#ambient-sound--read-and-measured)).
  The only gates above it in the frame are the pause byte `+0xe8` and the state
  word at 3 (`0x1005ea7f`, `0x1005ea8d`), neither of which a briefing sets. The
  recording does not contradict it: its near-silent stretch is 5 s long and the
  variations are 10 to 19 s apart, so one need not fall in it.
- **Whether a variation is audible over the briefing's voices.** They are
  chirps and frog calls a few dB up from nothing, and the recording was not
  measured for them.
- ~~**How C01 M02's stop 5 leaves its place.**~~ — **read** 2026-12-23: along the way it
  came to it. Both terms `0x10030a10` takes for the edge after a stop are that stop's camera
  less itself, 0, so edge 4 arrives at its own 34.0 m over the two edges' 14.588 s, 2.33 m/s,
  and `0x100308a0` hands that on untouched. Times 4.059 s at the edge's end and 10.529 s in the
  next, as the read had it, that starts edge 5 with (55.7, −80.6, 17.5), where the fit to the
  recorded eyes asked for (55.1, −85.9, 25.5). The multiplying twice was right; the stop after
  was misread. 40 of the 89 shipped splines move, in 14 missions
  ([Against the recording](#against-the-recording--measured), "Where a spline goes").

Everything above is re-derived by `uv run openparkan verify`.
