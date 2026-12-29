# The engine's own configuration — five `.ini` files

Five text files sit beside the game's data and say how the program itself behaves: the size
of the picture, the difficulty, which missions are won, what the AI logs. Two of them are the
player's, and the game writes them as it is played. The other three are the developers'. All can
be opened in a text editor.

| file | read by | what it is |
|---|---|---|
| `Iron_3D.ini` | `iron3d.dll` | display, input, multiplayer, difficulty |
| `MISSIONS/dispatcher.ini` | `iron3d.dll` | which missions have been completed |
| `Behavior.ini` | `Behavior.dll` | the AI's logging and debug switches |
| `ArealMap.ini` | `ArealMap.dll` | the navigation mesh's, the same shape |
| `Comp.ini` | `World3D.dll` | the component registry: which DLL makes which kind of object |

**Each belongs to exactly one module** (*measured*): the binary that carries the file's name is
the same one that carries its switches, and no other binary of the installation's 21 carries
either.

`openparkan.settings` reads them, and `uv run openparkan settings` shows them. `uv run openparkan
verify` re-derives what is *measured* here; the export addresses of the [registry](#compini--the-component-address-file)
come from `analysis/registry.py`.

## `Iron_3D.ini` and `dispatcher.ini` — the player's, not the game's

These two are **written by the game**, not shipped. What they hold is one player's settings and
progress, so nothing here treats their contents as a fact about the format; only their shape is
checked.

### `Iron_3D.ini`

It has four sections and 33 keys: `[CS]` the display and input, `[MULTIPLAYER]` a login, `[TEMP]`
two ranges the interface normalises against (`OFFENCE_MIN`/`MAX`, `DEFENCE_MIN`/`MAX`), and
`[LEVEL_RATIO]` three difficulty multipliers. These are the keys these pages follow:

| key in `[CS]` | what it sets | more |
|---|---|---|
| `GAME_LEVEL` | the difficulty | [below](#difficulty) |
| `DISPLAY_WIDTH`, `DISPLAY_HEIGHT`, `WINDOW_MODE` | the picture's size, and its window | [below](#the-window) |
| `REFLECTIONS`, `EMBM` | whether water reflects, and in which of two ways | [03-terrain](03-terrain/water.md) |
| `RENDER_QUALITY` | how much of the effects is drawn | [11-effects](11-effects/running.md) |
| `EMBOSS_BUMP` | emboss bump mapping; without it every lit skin's texture is opaque | [02-texm](02-texm.md) |
| `SUBTITLES` | the briefing's text under its picture | [21-briefing](21-briefing/) |
| `SFX_VOLUME`, `CD_VOLUME`, `PLAY_CD_MUSIC` | the two volumes, in per cent, and the CD | [43-shell](43-shell.md#the-audio-options) |
| `MOUSE_SENS`, `JOY_SENS`, `MOUSE_REV_Y`, `JOY_REV_Y` | the mouse and the joystick | [14-controls](14-controls/) |
| `DEBUG_KEYS_ON` | the developers' keys | [40-command-mode](40-command-mode/README.md#the-developers-keys) |
| `FULL_RESEARCH_TREE` | every part shown, researched or not | [below](#a-key-the-shipped-file-does-not-carry) |

A line that is not there is not always the same as the install's own: the game takes a missing
`REFLECTIONS`, `EMBM` or `SUBTITLES` as 0, off
([03-terrain](03-terrain/evidence/water.md#which-mode-a-machine-runs),
[21-briefing](21-briefing/evidence.md#when-it-runs)).

### Difficulty

`GAME_LEVEL` picks one of the three multipliers in `[LEVEL_RATIO]` (*read*,
`iron3d.dll:0x10076010`):

| `GAME_LEVEL` | key | ratio |
|---:|---|---:|
| 0 | `EASY` | 0.5 |
| 1 | `MEDIUM` | 0.7 |
| anything else | `HARD` | 1.0 |

The ratio scales enemy warriors' hit points, shields and gun damage
([26-damage](26-damage/evidence/life.md#the-difficulty-ratio)).

### The window

**`WINDOW_MODE` is the game's window, and only the file sets it** (*read*). The
window is made once (`iron3d.dll:0x100a0939`–`0x100a09f5`), centred on the
screen, for a picture of `DISPLAY_WIDTH` × `DISPLAY_HEIGHT`:

- **with 0**, a bare topmost one of that size (`WS_POPUP`, `WS_EX_TOPMOST`);
- **with anything else**, one with a title bar around it (`WS_CAPTION | WS_SYSMENU`), which the
  player can move and close but not stretch.

No other code of `iron3d.dll` names the key, so no menu has a row for it: OK on the *Video
options* (`0x1002b900`) writes `CURRENT_D3DCARD`, `DISPLAY_WIDTH`, `DISPLAY_HEIGHT`, `BITDEPTH`,
`RENDER_QUALITY`, `REFLECTIONS`, `EMBOSS_BUMP`, `EMBM`, `FORCE_SOFTWARE_CURSOR`
(the *Hardware cursor* row turned over) and `SUBTITLES`.

openparkan keeps fullscreen under the same key in the player's own file, 0 for
fullscreen and 1 for a window
([43-shell.md](43-shell.md#fullscreen-and-the-window)).

### A key the shipped file does not carry

`[CS] FULL_RESEARCH_TREE` **shows every part whether researched or not** (*read*).
`iron3d.dll:0x1008ac50` reads it as non-zero or not, and it does two things:

- it silences the warning a research tree with debugging information raises
  ([16-research](16-research/));
- four part-list builders of the panels take its inverse as a flag (`0x10048292`, `0x100520ee`,
  `0x10052ac6`, `0x10053321`). The flag is the byte the catalogue collector tests at `0x1008a879`,
  and clear — the key set — the part is taken with no state test at all
  ([38-designs](38-designs/evidence.md#the-catalogue)).

### `dispatcher.ini`

One `[COMPLETE]` section with one key per mission finished, value 1. The shell writes it when a
won mission hands control back ([34-progression](34-progression/evidence/objectives.md#after-the-outcome)).

**The key is the mission's own directory path**, every
separator and dot flattened to an underscore, lowercased, trailing separator
kept:

```
MISSIONS\CAMPAIGN\CAMPAIGN.00\Mission.01\
missions_campaign_campaign_00_mission_01_
```

On the install this was written against, 21 of the 29 missions are marked: all
20 campaign missions and `Single.02`. The eight unmarked are the demo, the six
multiplayer maps and `Single.01` — which is what an install that has played
the campaign looks like, not a statement about the format.

## The two debug files

`Behavior.ini` (14 switches) and `ArealMap.ini` (10) share a **five-switch
logging preamble** — `LogFile`, `SaveLog`, `MaxErrorLevel`, `DefErrorLevel`,
`LookBugMode` — and nothing else. Two modules built on one framework.

The rest is each module's own, and reads as a developer's console:

- **`Behavior.dll`**: `LockBehaviour`, `GiveDefaultOrder`, `DefaultOrderPhase`, `DeterminMode`,
  `ImmortalHero` and `UseWizard`.
- **`ArealMap.dll`**: `ShowAreals`, `Areal_NoZBuffer`, `HallWay_NoZBuffer` and `EdgeUp`, for the
  navigation mesh ([08-arealmap.md](08-arealmap.md)).

**The draw switches have keys.** I, O, P and `[` flip
`ShowVectors`, `NoZBuffer` and the navigation mesh's three in play, but the vectors and
the areals are drawn only with `Iron_3D.ini`'s `DEBUG_KEYS_ON`, which the install does
not set ([40-command-mode](40-command-mode/evidence.md#the-other-debug-keys)).

**`LockBehaviour` locks the layer that gives orders, not the scripts.** `Behavior.dll` is the
strategy layer; what loads and runs the `.scr` scripts is `ai.dll`
([15-behaviour](15-behaviour/)), and `ai.dll` has no configuration file at all.

### The default order, which never comes

`DefaultOrderPhase = 10` looks like it indexes something. It is a phase number compared with a
field (*read*). `Behavior.dll`'s reader (`0x10003080`) keeps it at `0x1005d374` (1 by default)
beside `GiveDefaultOrder` at `0x10066bbc`. Its only reader is the behaviour's tick (`0x10004c40`),
which gives an order when all of these hold:

- `GiveDefaultOrder` is on;
- the behaviour is not locked (`LockBehaviour`, `0x10066bac`, off; two of the behaviour's own
  flags clear);
- **the behaviour's `+0xa00` equals `DefaultOrderPhase`**.

A battle robot (`Type` `0x1008000`) is then given order 13 and a transport (`0x1002000`,
`ROBOT_TRANSPORT`) order 6 — `ORDER_ROBOT_RANDOMGO` and `ORDER_ROBOT_TRANSPORT` by
[31-packages](31-packages/)'s numbering (`0x10004c80`).

*Derived*: the only write to `+0xa00` found is the constructor's 0 (`0x10003a68`; a search over
every base register, and the variable-by-id interface hands out no pointer to
it), so with the shipped 10 — or the default 1 — the default order never
fires even when `GiveDefaultOrder` is switched on.

## `Comp.ini` — the Component Address File

The game is built from kinds of object — a landscape, a building, a camera, a robot — and this
file says which DLL makes each. It has eight rows. The reader in `World3D.dll` (`0x10014790`)
names itself `LoadComponentAddr` in an error string, and its other error calls the file the
*Component Address File*.

```
// Current constants for component identification:
//
//     CID_CLASSIC_LANDSCAPE   0
//     ...
//     CID_RESEARCH            7
//
// Format:
//     CID  DLL-Name  Function_Name   Comments...

0  terrain.dll  LoadLandscape      // comments...
3  animesh.dll  LoadAgent          // comments...
7  misload.dll  LoadResearch       // comments...
```

**How it is read** (*read*):

- the file is opened `"rt"`, a line at a time into a 200-byte buffer;
- a line **under five characters** is skipped, and so is one starting `//`;
- the rest goes through `sscanf` as **`"%d %s %s"`**, which is why a trailing
  comment needs no delimiter and why anything after the function name is free
  text;
- each row becomes a **16-byte record**: the id, the module handle from
  `LoadLibraryA`, and the entry point from `GetProcAddress`;
- the table's counter advances **only on success**, so a row naming a DLL or a
  function that is not there is silently dropped.

**All eight functions are real exports of the DLL beside them** — reproduce it
with `uv run --group analysis python analysis/registry.py`:

| id | name | | |
|---:|---|---|---|
| 0 | `CID_CLASSIC_LANDSCAPE` | `terrain.dll` | `LoadLandscape` `0x10016640` |
| 1 | `CID_CLASSIC_FORT` | `terrain.dll` | `LoadBuilding` `0x100552a0` |
| 2 | `CID_CLASSIC_CAMERA` | `terrain.dll` | `LoadCamera` `0x10083920` |
| 3 | `CID_CLASSIC_PUPPET` | `animesh.dll` | `LoadAgent` `0x10016a00` |
| 4 | `CID_CLASSIC_STATIC` | `animesh.dll` | `LoadAgent` `0x10016a00` |
| 5 | `CID_CLASSIC_ATMOSPHERIC` | `terrain.dll` | `CreateAtmosphere` `0x10069d60` |
| 6 | `CID_SHADER` | `terrain.dll` | `CreateShader` `0x1004b910` |
| 7 | `CID_RESEARCH` | `misload.dll` | `LoadResearch` `0x100025f0` |

Three DLLs, seven distinct entry points: a puppet and a static thing are the
same loader, so to the engine scenery is an agent that does not act.

The `CID_*` names appear in **no binary at all**. The engine dispatches on the
bare number; the names are in the comment header for whoever edits the file.
So this is one of the few places where a vocabulary survives *only* as
documentation, and losing the file would lose the names.

**These ids are easy to mix up with two others:**

- the `CICLS_*` component classes of [14-controls](14-controls/), which number differently
  and mean a part of a machine rather than a kind of scene object;
- the mission object kinds of [04-missions.md](04-missions.md): a mission's kind 1 is a unit where
  `CID_CLASSIC_FORT` is 1.

`CID_SHADER`'s loader is a **singleton factory** — `CreateShader` returns a
kept pointer (`Terrain.dll:0x100a60e8`) if it has one, else allocates 0xb8 bytes and
constructs an object holding two arrays of 200 elements, 8 and 12 bytes wide. It is the
game's one shading state: the scene colour every lit vertex is floored at, the
infrared's filter, which greys a colour into green (interface 4), and the frame's flag word
([10-sky](10-sky/evidence/colour-and-fog.md#the-colour-filter-is-the-cameras-infrared-in-the-shader-component)).

### What the loaders do, and who asks for them

Status: *read*.

**Every loader allocates its object, constructs it with the four arguments it
was given, and returns an interface of it** — a pointer some way into the
object, which `World3D.dll` then asks for interface 6, the game object:

| entry | allocates | constructor | returns |
|---|---:|---|---|
| `LoadLandscape` | 0x7d40 | `CLandscape::CLandscape` (`Terrain.dll:0x100166a0`) | the object |
| `LoadBuilding` | 0xfc | `CBuilding::CBuilding` (`0x10055310`) | `+0x8` |
| `LoadCamera` | 0x1a4 | `CCamera::CCamera` (`0x100839c0`) | `+0x134` |
| `LoadAgent` | 0x7bc | `AniMesh.dll:0x10001000`, then the load `0x10002ff0`; destroyed if that fails | `+0x130` |
| `CreateAtmosphere` | 0x1ac | `CAtmosphere::CAtmosphere` (`0x1006ec30`) | `+0x138` |
| `CreateShader` | 0xb8 | once, then the kept pointer | the object |
| `LoadResearch` | 0x138 | a 0x80-byte `.trf` reader at `+0x130` ([16-research](16-research/)) | the object |

`LoadAgent` refuses a null library or member name. `CBuilding`'s constructor
reads the `FORT` record it is given and loads the record's first slot through
`LoadAgent` — a building is a fortification around an agent
([18-vocabulary.md](18-vocabulary.md)).

**The callers name an object *class*, not a registry id.** `World3D.dll`'s
`0x10007a50` — its error calls it `LoadObjectFromDisk: Illegal Class` — maps a
class from 1 to 11 onto a registry row, and passes the row's loader
`(library, member, 0, player)`:

| class | id | loader | asked for by |
|---:|---:|---|---|
| 1 | 0 | `LoadLandscape` | |
| 2, 4, 9 | 3 | `LoadAgent` | 4 a robot from `CreateObjectFromScheme`; 9 what a controller emits (`Control.dll`) |
| 3 | 1 | `LoadBuilding` | a building from `CreateObjectFromScheme` (`ArealMap.dll:0x10015541`), and `iron3d.dll` |
| 5 | 2 | `LoadCamera` | `iron3d.dll`, `Control.dll` |
| 7 | 5 | `CreateAtmosphere` | the mission's sky (`iron3d.dll:0x100a24b5`) |
| 10 | 4 | `LoadAgent` | mission scenery (`iron3d.dll:0x100a4334`) |
| 11 | 7 | `LoadResearch` | |

Classes 6 and 8 are illegal, and no class reaches id 6: the shader is loaded by
`World3D.dll`'s `LoadComponent` (`0x10014980`), which takes the id itself, and
`Terrain.dll` calls it with 6 from four constructors — `CPrimBuffer`'s
(`0x10032a10`), `CShade`'s (`0x10041370`), `CAtmosphere`'s and `CCamera`'s.
`CreateObjectFromScheme` picks class 3 or 4 by the top bit of the scheme's
type, which a building's carries. Scenery is an agent of class 10.

### What the three constructors read, and where it is written

Status: *read*.

The landscape's, the camera's and the atmosphere's constructors are each read in
the document of what they make; this is the index. Each names itself in its
panics (`CLandscape::CLandscape()`, `CCamera::CCamera()`,
`CAtmosphere::CAtmosphere()`, all `TERRAIN.DLL`), and the panics list what it
cannot do without.

| constructor | reads | where |
|---|---|---|
| `CLandscape` (`Terrain.dll:0x100166a0`, 10844 bytes) | the map's `Land.msh` library, and in it **all nine streams**, each by its type through the library's slot 8 with a panic if it is not there: 3, 4, 5, `0x12` (*"Unable to find microtexture mapping chunk"*, `0x10017600`), `0xe`, `0x15`, 2, 1 and `0xb` (`0x1001742c`–`0x10017c98`) | [03](03-terrain/evidence/file.md#streams) |
| | stream 1's directory entry for the grid, cell 0's box out of stream 2 for the cell size (`0x100178e6`–`0x1001794f`, `0x10017bf4`–`0x10017c78`); stream 21 kept as its face records (`0x100176e6`); the water faces' box (`0x10017e6e`) | [03](03-terrain/evidence/file.md#the-file-states-the-grid-and-the-cell-size-falls-out-of-it), [24](24-motion/), [03](03-terrain/evidence/water.md#the-water-box) |
| | `1.wea` into its material manager (`0x100171e1`, `+0x7be0`) and `2.wea` into the same as a second wear (`0x10017215`); chunks 5 and `0x12` as the draw's two UV pairs (`0x100175b4`, `0x10017641`) | [03](03-terrain/evidence/drawing.md#the-microtexture-is-land2weas), [07](07-objects/) |
| | `.map`, through `ArealMap.dll`'s `CreateSystemArealMap` (`0x10017369`), whose object it asks for interface `0x302` (`0x10017394`, `+0x7bec`) | [08](08-arealmap.md), [24](24-motion/) |
| | an effect manager (`CreateFxManager`, `0x100172fa`, `+0x7be8`); the face query's field (`0x10018dd0`) | [11](11-effects/evidence/running.md#how-an-effect-runs), [30](30-turrets/evidence.md#what-the-outer-cameras-line-meets) |
| `CCamera` (`0x100839c0`, 563 bytes) | **no file**: its name, which is its mode at `+0x1a0` — `REFLECTION_SHIFTED` 2, `REFLECTION` 1, any other 0 (`0x10083a54`); a buffering camera (`LoadBufferingCamera`), the render, the shade and the shader component (`0x10083b72`) | [03](03-terrain/evidence/water.md#the-reflection-camera), [10](10-sky/evidence/colour-and-fog.md#the-colour-filter-is-the-cameras-infrared-in-the-shader-component) |
| `CAtmosphere` (`0x1006ec30`, 1666 bytes) | the mission's `sky.ske` (*"Unable to load atmosphere data from library"*) and `sky.wea`; every section's day summed into one cycle (`0x1006efcd`, `+0x150`) and the clock's start (`0x1006fab0`, `+0x14c`) | [10](10-sky/evidence/day.md#layout), [10](10-sky/evidence/day.md#the-sibling-skywea--the-slot-index-is-the-role), [10](10-sky/evidence/day.md#where-the-clock-starts) |
| | a light manager it owns (`0x1006f057`–`0x1006f062`, `+0x174`), a material manager (`0x1006f080`, `+0x178`), an effect manager (`0x1006f09c`, `+0x17c`), the shader component (`0x1006ef14`) and the 3D sound its rain loops on | [35](35-hud/evidence/target-panel.md#the-sky-is-the-one-object-of-kind-7), [07](07-objects/), [11](11-effects/evidence/running.md#how-an-effect-runs), [10](10-sky/evidence/weather.md#rain) |

### What the landscape does with its other managers

Status: *read* 2026-12-20.

**The landscape holds the world's collision manager, and a sound and a light manager for
the effects it owns**. The constructor makes them beside its effect
manager, each with the landscape's interface at `+4` as its owner
(`0x1001710f`–`0x100172c6`):

| field | what | made by | handed out as |
|---|---|---|---|
| `+0x7bf0` | a collision manager | `Control.dll`'s `CreateCollManager`, asked for `0x203` (`0x1001728f`–`0x100172b1`) | `0x203` (`0x1001a28a`) |
| `+0x7bf8` | the game's 3D sound, *"3D Sound was not initialized"* without it | `Ngi32.dll`'s export 306, `niGet3DSound` (`0x1001710f`) | — |
| `+0x7bf4` | a sound object of the landscape's own | the 3D sound's slot 4, with 0, 0 and the landscape (`0x1001718d`) | `0x109` (`0x1001a2e0`) |
| `+0x7bfc` | a light manager, twenty records | `CreateLightManager` with 0, 0 and the landscape (`0x10017253`, `0x1007fa40`) | `0xe` (`0x1001a2f5`) |

What else the landscape asks of them goes through the methods of its interface at `+4`,
whose `this` is the object plus four, so each reads the field four bytes lower — the trap
of [09-method.md](09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them),
and the shift [11-effects](11-effects/evidence/sprites.md#who-passes-the-draws-pass-argument) found
for the effect manager. Read so:

- **Message 4.** Its `Initialize` (slot 14 there, `0x1001fcd0`), which `World3D.dll` calls
  with 0 once the object is loaded and again with the game time's word
  ([03-terrain](03-terrain/README.md#what-isnt-known)), hands its argument on through slot 2 of the areal map,
  the collision manager, the effect manager, the sound object and the light manager, in
  that order (`0x1001fd08`, `0x1001fd28`, `0x1001fd48`, `0x1001fd68`, `0x1001fd88`). The 3D
  sound is not told.
- **Each takt.** Its slot 13 (`0x1001f030`) takes the queue's broadcast: (6, 1) goes on to
  the effect manager, the sound object and the light manager (`0x1001f072`, `0x1001f090`,
  `0x1001f0ae`), (6, `0x1c`) to the effect manager alone (`0x1001f0d2`).
- **Its release** (`0x10019400`, reached from slot 22 there, `0x100193c0`) releases the
  collision manager, the sound object, the light manager and the 3D sound, each through its
  slot 1 (`0x10019576`, `0x10019593`, `0x100195b0`, `0x100198dd`).

What each is for follows from who asks:

- **The collision manager is the world's.** A collision object joins the manager of the
  first ancestor above its owner that answers `0x203` (`Control.dll:0x1001fe40`,
  [24-motion](24-motion/evidence/collision.md)), and the landscape is the
  root of the world's tree, the queue's slot 12 (`World3D.dll:0x100079d0`). The takt asks
  the queue's slot 12 for that root, asks the root for `0x203` and steps the answer, its slot 3 with
  the clock, between its two broadcasts (`World3D.dll:0x10006c87`–`0x10006cb8`): that is
  the collision pass. A building's agent makes a manager of its own, which what stands on
  it joins instead.
- **The sound object and the light manager are its effects'.** An effect manager, told
  message 4, asks its owner for `0xe` and `0x109` and keeps the answers at its `+0x28` and
  `+0x2c` (`Effect.dll:0x10003fcc`, `0x10003fdb`), and the landscape's effect manager is
  told first. So the lights of the landscape's effects are made in the landscape's light
  manager, and their sounds go through its sound object; lightning's is such an effect
  ([10-sky](10-sky/evidence/weather.md#lightning)). Message 4 with
  0 puts the light manager on the shade's list of managers (its slot 2, `0x1007ffa0`, the
  shade's slot 10, `0x10046de0`), which every object's and cell's gather walks
  ([11-effects](11-effects/evidence/lights.md#which-lights-reach-what)); its
  release calls the shade's slot 11 (`0x1007ff03`). So the flash lights the world. The
  install's one `mov edx, 0x109` before a call is that effect manager's, and the gather is
  `Terrain.dll`'s one ask for `0xe` ([10-sky](10-sky/evidence/colour-and-fog.md#the-scene-colour-is-a-floor-under-every-lit-vertex)).

**The engine needs none of it as a manager of its own.** It runs one collision pass for the
world and one for each building, as [24-motion](24-motion/evidence/collision.md)
reads them, and it lights every object and cell with lightning's flash and plays its
thunder, as the effect's own light and sound
([engine/MILESTONES.md](../engine/MILESTONES.md), M5).

## What isn't known

- What was meant to advance the field `DefaultOrderPhase` is compared with. Nothing but the
  constructor is known to write it.
- Whether the engine accepts more component ids than eight. The registry is a file, but
  `LoadObjectFromDisk` knows only the seven ids its classes map to, so a new id would be reachable
  through `LoadComponent` alone.
