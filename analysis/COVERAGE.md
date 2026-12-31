# What has been read, and what to read next

Counted on 2026-12-31, after that day's [round](../docs/rounds.md#2026-12-31). The [ledger](README.md)
says which functions of the game's modules somebody has read. This page says what that adds up to, what
the unread part is, and where to go first. A KB here is 1,000 bytes.

**In short**

- **1.51 of the 2.65 MB of the game's own code has been read, 57%.**
- Of the 1.14 MB not read, 0.47 MB is not worth reading: list classes and templates stamped out for
  each type, and code that nothing seems to lead to. **0.67 MB is left.**
- More than half of that is menus, drawing, the network game and the layers between the game and Windows. What was
  left of the AI has been read: the 53 functions that stood first here.
- **First now: the ground under a building, 22 KB** of `Terrain.dll`, [below](#1-the-ground-under-a-building). An
  open question and a known gap in the docs lead to it.

`coverage.py` itself says 46.4%. It also counts 0.79 MB of Microsoft's runtime library, which is linked
into every module and is nobody's to read.

## Module by module

*Generic* is list classes and templates. *No way in* is code that nothing seems to lead to.

| module | own code, KB | read | generic, KB | no way in, KB | left, KB |
|---|---:|---:|---:|---:|---:|
| `AniMesh.dll` | 94 | 74% | 17 | 0 | 7 |
| `Control.dll` | 193 | 73% | 39 | 0 | 13 |
| `iron_3d.exe` | 1 | 71% | 0 | 0 | 0 |
| `Terrain.dll` | 562 | 68% | 28 | 19 | 132 |
| `Effect.dll` | 76 | 67% | 14 | 1 | 10 |
| `Behavior.dll` | 299 | 64% | 44 | 45 | 19 |
| `iron3d.dll` | 708 | 61% | 48 | 12 | 219 |
| `World3D.dll` | 85 | 60% | 5 | 1 | 28 |
| `Wizard.dll` | 12 | 59% | 3 | 0 | 2 |
| `ai.dll` | 110 | 55% | 13 | 23 | 13 |
| `MisLoad.dll` | 24 | 44% | 8 | 0 | 6 |
| `ArealMap.dll` | 177 | 37% | 70 | 22 | 20 |
| `Ngi32.dll` | 166 | 26% | 7 | 1 | 115 |
| `services.dll` | 114 | 9% | 29 | 18 | 57 |
| `Net.dll` | 27 | 4% | 0 | 0 | 26 |
| `Joystick.dll` | 4 | 0% | 0 | 1 | 4 |
| **all** | **2,652** | **57%** | **325** | **143** | **670** |

## What is covered

- **How machines move, collide and take damage** (`Control.dll`), and how the AI steers them (`Wizard.dll`).
- **What units do**: orders, tasks, reactions, aiming, finding the way (`Behavior.dll`).
- **How a clan plans, and what it knows of the map** (`ai.dll`, `ArealMap.dll`). What is left of `ai.dll` is mostly the
  parser for formulas and variables.
- **The map machines find their way by**: how buildings and trees are cut out of it, how its parts are linked, and what it
  answers (`ArealMap.dll`).
- **The mission as it is played**: cockpit, commander's panel, factory, designer, triggers and saves. This part
  of `iron3d.dll`, `0x10030000`–`0x100a6000`, is 75% read.
- **The land, buildings, sky, effects and models**, in what they look like and in most of how they are drawn.

## What is not

| where | left, KB | what it is |
|---|---:|---|
| `Ngi32.dll` | 115 | Direct3D set-up, and the same sums and pixel loops written again for each kind of processor |
| `iron3d.dll`, menus, `0x10001000`–`0x10030000` | 112 | network login, session and map pages, video and control options, how buttons and lists draw |
| `iron3d.dll`, in play | 80 | many small pieces; the largest are the key bindings, the designer and the message history |
| `services.dll`, and `iron3d.dll` `0x100c2000`–`0x100ce5c8` | 84 | display, timer, resource and network managers, and a reader of configuration files that both modules carry |
| `Terrain.dll`, drawing | 42 | preparing vertices (`0x10035090`–`0x1003d34a`) and sorting faces (`0x10060760`–`0x10066221`) |
| `Terrain.dll`, ground under buildings | 18 | triangulation and contours, `0x10001000`–`0x1000ad92` |
| `Terrain.dll`, the rest | 72 | scattered through the sky, cameras, shading and buildings |
| `ArealMap.dll`, `Behavior.dll`, `ai.dll` | 51 | small pieces, 695 of them; none was picked when the list of the AI was drawn up |
| `World3D.dll` | 28 | 11 KB is tables of key and command names, which `names.py` already takes out; 7 KB is one function on `HERO.TBL` |
| `Net.dll`, `Joystick.dll` | 30 | the network game, left out on purpose, and the joystick |
| the other five modules | 38 | small pieces of each |

**Read in name only.** One cited instruction makes a whole function count as read. 99 functions, 122 KB,
have less than one citation to 300 bytes and no entry of their own. A third of that is `Ngi32.dll`,
and as much again `Terrain.dll`. Most likely to hide something about play:

| function | bytes | places cited |
|---|---:|---:|
| `Terrain.dll:0x1000ade0`, `PlaceBuilding` | 2,331 | 1 |
| `Terrain.dll:0x100150f0`, `StartCheckMaxBasementAngle` | 1,827 | 3 |
| `Control.dll:0x10017400`, a unit's batteries | 834 | 1 |

## What to read first

The order goes by how much a player would notice for each KB read.

### 1. The ground under a building

`PlaceBuilding`, `StartCheckMaxBasementAngle` and the triangulation below them in `Terrain.dll`, about 22 KB. They bear on
whether a site is allowed and what the land becomes under it. The docs do not know
[whether placing a building cuts the water around it](../docs/24-motion/README.md#what-isnt-known), and
[two builders on overlapping sites](../OPEN-QUESTIONS.md#can-two-builders-be-sent-to-sites-that-overlap) is an open question.

### 2. The rest of the mission as it is played

80 KB of `iron3d.dll`, in small pieces. It is what a player sees, but no gap in the docs points at a particular
place in it. Best read by subject, when a question comes up there.

### Only when something calls for it

- **The drawing code of `Terrain.dll`**, when a picture differs from the game's.
- **The menus**, if openparkan is to have the pages it lacks, such as *Tune up controls*.

### Not worth it

- **The network game**, until it is wanted: `Net.dll`, and the login and session pages.
- **`Ngi32.dll`, `services.dll` and `Joystick.dll`**, which stand between the game and Windows. openparkan has its own.
- **List classes and templates.** Nearly all of `Behavior.dll:0x1000ead0`–`0x10014699`, and most of the two large
  unread stretches of `ArealMap.dll`, `0x10002000`–`0x10006e3d` and `0x10024210`–`0x1002b2ea`, are these.
- **Code with no way in**, such as `ArealMap.dll:0x10018d40`–`0x1001cfa4`, mostly an older search for routes, and most of
  `Behavior.dll:0x10043690`–`0x1004c5b7`.

## How far to trust the figures

- **57% is the generous reading.** Counting only functions with an entry of their own, it is 50%.
- **"No way in" is approximate.** It follows calls and tables from each module's exports, entry point and start-up lists.
  Asked of the functions already read, it calls 249 of 4,776 unreachable (5%), 103 of them in `Behavior.dll`.
- **"Generic" is a rule, not a reading.** It takes the slots of the developers' list classes, what only those call, bodies found
  in two modules, and any body whose instructions come in the same order three times or more. The last of these holds for up
  to 14% of a module's read code, so a little of what it sets aside will be the game's own.
- **`Ngi32.dll` differs from the ledger**, which says 44%. `coverage.py` takes its routines for each processor as three
  functions of 18, 7 and 5 KB, and thirteen citations mark all of them read.
- **The counts beyond `coverage.py`'s came from scripts that are not in the repo.** To count again, leave out the runtime library,
  which runs from these addresses to the end of each module:

```
AniMesh   0x10019380    Behavior  0x1004c5b8    MisLoad   0x100074e2    Terrain   0x1008d7eb
ArealMap  0x1002dda9    Control   0x10032d90    Net       0x10007e54    Wizard    0x10004153
ai        0x1001d6a0    Effect    0x1001487a    Ngi32     0x1002a52c    World3D   0x1001675e
Joystick  0x10002136    iron_3d   0x004013a0
iron3d    0x100a6000 to 0x100c2000, and from 0x100ce5c8
services  0x10012333 to 0x10018800, and from 0x10024400
```
