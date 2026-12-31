# What has been read, and what to read next

Counted on 2026-12-31. The [ledger](README.md) says which functions of the game's modules somebody
has read. This page says what that adds up to, what the unread part is, and where to go first.
A KB here is 1,000 bytes.

**In short**

- **1.49 of the 2.65 MB of the game's own code has been read, 56%.**
- Of the 1.16 MB not read, 0.47 MB is not worth reading: list classes and templates stamped out for
  each type, and code that nothing seems to lead to. **0.69 MB is left.**
- More than half of that is menus, drawing, the network game and the layers between the game and Windows. What is
  left of the AI is small.
- **First: 49 functions of the AI, 17 KB**, [listed below](#1-what-is-left-of-the-ai). Three known gaps in the
  docs lead straight to them.

`coverage.py` itself says 45.8%. It also counts 0.79 MB of Microsoft's runtime library, which is linked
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
| `Behavior.dll` | 299 | 62% | 45 | 46 | 24 |
| `iron3d.dll` | 708 | 61% | 48 | 12 | 219 |
| `World3D.dll` | 85 | 60% | 5 | 1 | 28 |
| `Wizard.dll` | 12 | 59% | 3 | 0 | 2 |
| `ai.dll` | 110 | 54% | 13 | 23 | 14 |
| `MisLoad.dll` | 24 | 44% | 8 | 0 | 6 |
| `ArealMap.dll` | 177 | 30% | 71 | 22 | 31 |
| `Ngi32.dll` | 166 | 26% | 7 | 1 | 115 |
| `services.dll` | 114 | 9% | 29 | 18 | 57 |
| `Net.dll` | 27 | 4% | 0 | 0 | 26 |
| `Joystick.dll` | 4 | 0% | 0 | 1 | 4 |
| **all** | **2,652** | **56%** | **327** | **144** | **688** |

## What is covered

- **How machines move, collide and take damage** (`Control.dll`), and how the AI steers them (`Wizard.dll`).
- **What units do**: orders, tasks, reactions, aiming, finding the way (`Behavior.dll`).
- **How a clan plans** (`ai.dll`). What is left there is mostly the parser for formulas and variables.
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
| `ArealMap.dll`, `Behavior.dll`, `ai.dll` | 69 | the AI's leftovers |
| `World3D.dll` | 28 | 11 KB is tables of key and command names, which `names.py` already takes out; 7 KB is one function on `HERO.TBL` |
| `Net.dll`, `Joystick.dll` | 30 | the network game, left out on purpose, and the joystick |
| the other five modules | 38 | small pieces of each |

**Read in name only.** One cited instruction makes a whole function count as read. 109 functions, 133 KB,
have less than one citation to 300 bytes and no entry of their own. Nearly a third of that is `Ngi32.dll`,
and as much again `Terrain.dll`. Most likely to hide something about play:

| function | bytes | places cited |
|---|---:|---:|
| `Behavior.dll:0x10033a80`, makes a task from an order | 2,704 | 7 |
| `Terrain.dll:0x1000ade0`, `PlaceBuilding` | 2,331 | 1 |
| `Terrain.dll:0x100150f0`, `StartCheckMaxBasementAngle` | 1,827 | 3 |
| `ArealMap.dll:0x1001cfb0`, sets up the areal map | 1,450 | 1 |
| `Behavior.dll:0x1000aa40`, sets a unit's properties | 1,236 | 3 |
| `Behavior.dll:0x1000b110`, a mission's property list | 850 | 1 |
| `Control.dll:0x10017400`, a unit's batteries | 834 | 1 |

## What to read first

The order goes by how much a player would notice for each KB read.

### 1. What is left of the AI

49 functions, 17 KB: about one round. 28 of them are called straight from code already read, and the others are
reached through a class's table or from one another. Sampled, not read: they were picked by who calls them and what strings they hold.

| module | what | functions |
|---|---|---|
| `Behavior.dll` | choosing a target, and what an attack follows | `0x100256e0` `0x10028330` |
| | run by every unit's and building's tick | `0x1001c3e0` `0x1001b6d0` |
| | weapons, ore and reloading | `0x1001bd30` `0x1001bc70` `0x1001c9a0` |
| | tasks and routes | `0x1002e570` `0x1002b290` `0x10035fb0` `0x100212a0` `0x10015000` `0x100429b0` |
| | not placed yet | `0x1000b720` `0x10014d70` |
| `ArealMap.dll` | cutting a building's outline out of the ground | `0x10010430` `0x10011e90` `0x10012f00` `0x10012040` `0x10011cf0` `0x10007760` `0x10007c50` `0x10017990` |
| | questions the map answers | `0x100217a0` `0x10021c10` `0x10020ab0` `0x1001fa20` `0x10020f10` `0x1001e8c0` |
| | what a clan knows of the map | `0x10001760` `0x10001140` `0x10001be0` `0x10001c70` `0x10001d40` |
| | ways through buildings, and links between areals | `0x100099c0` `0x10009ef0` `0x1001e790` `0x1001ee30` |
| | names given to places | `0x100243d0` `0x10024680` `0x10024860` `0x100250b0` |
| `ai.dll` | the clan's tick, its problems, enemies near the base | `0x100063f0` `0x10002ba0` `0x10006670` `0x10004d00` `0x10013390` |
| | upgrades | `0x10010100` `0x10010350` |

They bear on gaps the docs already list:

- which object an attacker sometimes follows, instead of going to a point
  ([31-packages](../docs/31-packages/README.md#what-isnt-known)): `0x10028330` is what gives it;
- the shape of the hole a building leaves when it is killed while still being built
  ([24-motion](../docs/24-motion/README.md#what-isnt-known));
- what the game does below a script function's first step
  ([15-behaviour](../docs/15-behaviour/README.md#what-isnt-known)).

Take the four functions of `Behavior.dll` and `ArealMap.dll` in the table above along with these.

### 2. The ground under a building

`PlaceBuilding`, `StartCheckMaxBasementAngle` and the triangulation below them in `Terrain.dll`, about 22 KB. They bear on
whether a site is allowed and what the land becomes under it. The docs do not know
[whether placing a building cuts the water around it](../docs/24-motion/README.md#what-isnt-known), and
[two builders on overlapping sites](../OPEN-QUESTIONS.md#can-two-builders-be-sent-to-sites-that-overlap) is an open question.

### 3. The rest of the mission as it is played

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

- **56% is the generous reading.** Counting only functions with an entry of their own, it is 49%.
- **"No way in" is approximate.** It follows calls and tables from each module's exports, entry point and start-up lists.
  Asked of the functions already read, it calls 244 of 4,706 unreachable (5%), 99 of them in `Behavior.dll`.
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
