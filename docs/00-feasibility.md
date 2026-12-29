# Can Parkan: Iron Strategy's engine be reimplemented?

**Yes.** As engine reimplementations go this is a friendly target, friendlier
than OpenRA or OpenMW had when they started. The data formats are simple,
several describe themselves, and one of them ships its own schema. What is *not*
cheap is the gameplay simulation, which is where the decade of work lives.

This page was written in September 2026, before there was an engine. It is kept
as the assessment it was: where it says "next" or "still", it means then.

## What has happened since

[The engine](../engine/README.md) was begun on 13 September 2026, and its
[milestones](../engine/MILESTONES.md) M0 to M20 are in. Its README has the state
of each mission. In short:

- **It plays.** The training campaign and *Tricky Tellus* are playable, in the
  cockpit and from the commander's map. The other campaigns load, and no person
  has yet played their last six missions through; a test brings each of those
  six to its win.
- **The simulation is being done.** Movement, combat, the economy, research and
  the enemy's planning are in, each with a list of the places where the engine
  still [guesses at the game](../engine/STAND-INS.md).
- **What held back a playable build is read**: how parts are
  [mounted on a chassis](07-objects/), and how the
  [behaviour scripts](15-behaviour/) run.
- **The game's code has been read as well as its files.** That began with
  `Land.map`. Facts are taken from it and code is not: see
  [09-method.md](09-method.md#what-we-take-from-a-binary-and-what-we-dont).

The detail is in the other pages, and `uv run openparkan verify` re-derives what
they claim about the shipped files.

## What makes it tractable

**One container format, and it is trivial.** All 116 archives — `.rlb`, `.lib`,
`.dlb`, `.res`, `.trf`, and the per-map files — are `NRes`: a 16-byte header
and a 64-byte-per-entry directory at the end of the file. It took about twenty
lines of Python to list all 6697 members. See [01-nres.md](01-nres.md).

**The texture format documents itself.** `Texm`'s pixel-format field spells the
channel widths as a decimal number: `8888`, `888`, `565`, `4444`, or `0` for
palettised. No guessing was needed; all 393 textures decode. See
[02-texm.md](02-texm.md).

**Much of the content needs no format work at all.** Sounds are plain
RIFF/WAVE. Music is already Ogg Vorbis, and the game ships
`libogg`/`libvorbis`. `mission.cfg`, `descr`, `*.wea` and `*.fml` are readable
text. One shipped comment even explains its own conventions: *"Names of
properties are unimportant, but object names are."*

**The missions carry their own schema.** `data.tma` is binary, but each object
is followed by its property *names* in plain text — `LogicalID`, `ClanID`,
`MaxSpeedPercent`, `MaximumOre`, `ChargeRadius`, `FreeConstructionTime`. The
gameplay data model came straight out of the mission files, with no
disassembly. See [04-missions.md](04-missions.md).

**The DLL split is free architecture documentation.** `Terrain`, `World3D`,
`ArealMap`, `Behavior`, `ai`, `Control`, `Effect`, `Net`, `MisLoad`, `Ngi32`:
that list maps almost one-to-one onto the modules a new engine needs. See
[05-engine.md](05-engine.md).

**There are no shaders to reproduce.** `Ngi32.dll` imports only `DDRAW` and
`DSOUND`; `World3D.dll` imports `DINPUT`. This is fixed-function DirectX 6/7.
The most exotic feature in `Iron_3D.ini` is `EMBM`, environment-mapped bump
mapping. All of it maps cleanly onto modern Metal, Vulkan or WebGPU.

**Terrain is already solved.** All 33 maps parse: geometry, normals, UVs,
both texture layers and their blend, water planes, face adjacency, the cell
grid and the two levels of detail the map is stored at. The parse is confirmed
against the game's own pre-rendered minimaps at Pearson r = +0.88 to +0.97.
See [03-terrain](03-terrain/).

**One geometry format, used twice.** Object meshes turn out to be NRes
archives nested inside archive members, using the same stream convention and
the same `int8`/127 normals and 8.8 fixed-point UVs as the terrain. Cracking
the terrain therefore cracked most of the object format too. See
[07-objects](07-objects/).

**The parts catalogue is in the data.** A unit is an assembly of components,
each naming an `objects.rlb` record and carrying the display name the game's
UI shows — "Large Track Chs (L-42t)", "ARMOUR LA.Mk3 (ARM 3)". All 458
assemblies and 5708 components read without touching the executable.

## What is genuinely hard

**The simulation, not the parsing.** Damage model, economy, capture rules,
pathfinding, and the FPS/RTS hybrid where the player drops into a mech. None of
that is in the data files. It is 3.59 MB of x86 code across the DLLs, with
`iron3d.dll` (929 KB) and `Terrain.dll` (623 KB) as the bulk.

**Behaviour graphs** are the main obstacle, and the weekend half of them is
[done](15-behaviour/). A `.scr` is a set of named handlers over flat node
lists; all 58 read end to end, and every operand resolves by name against
`varset.var`, the plain-text symbol table shipped beside them. What is left is
what the estimate said it would be: making the nodes *behave* the same is the
multi-month part, and it is `ai.dll` (207 KB) that runs them.

**Navigation is no longer a blocker.** `Land.map` is a navigation mesh — 242 to
4990 areals per map with mutual adjacency and a 128 × 128 lookup grid — and it
reads on all 33 maps. See [08-arealmap.md](08-arealmap.md).

**The hybrid partial-replacement trick probably will not help.** The engine is
split into DLLs, which suggests swapping one at a time on Windows. But most
export only 1–13 symbols — a factory returning a COM-style vtable — so this
needs those vtables reversed first, and it is Windows-only, which defeats the
point.

## The honest alternative

If the goal is just to *play it on a Mac*, a reimplementation is the expensive
path. This is a 32-bit DirectDraw title. CrossOver and Wine run those through
their 32-on-64 layers; it is the fragile end of what they do, but it is days of
fiddling against person-years of engineering. `Iron_3D.ini` already reads
`DISPLAY_WIDTH=1920`, so modern resolutions are not a reason to rebuild.

A reimplementation earns its keep for the other things: native Apple Silicon,
moddability, a map editor, deterministic multiplayer, and preservation.

## Roadmap

| Step | Scope | Status then |
|---|---|---|
| 1 | Asset toolkit: NRes, textures, sounds | **done** |
| 2 | Terrain viewer: render a real map | **done** |
| 3 | Mission loader: place every object from `data.tma` | **done** |
| 4 | Static simulation: camera, selection, minimap, no AI | next |
| 5 | Gameplay: movement, combat, economy, then `.scr` behaviours | the long tail |

Steps 1–3 are a realistic solo side project. Step 5 is where OpenRA-class
projects spend a decade.

**What steps 1–3 gave:**

- **`data.tma` is fully parsed.** All 29 missions consume to the last byte, 864
  objects are placed, and every reference they make resolves. Buildings land at
  a median of +0.026 units above the terrain, which is the check that ties
  mission space and terrain space together.
- **Every one of those 864 objects resolves to real geometry**, so a scene can be
  drawn from the game's own meshes rather than placeholders.
- **All 33 navigation meshes read**, and they tile their maps exactly. That one
  needed the disassembler; see [09-method.md](09-method.md).
- **Textures resolve through the game's own chain**: a mesh's draw batch names a
  material in its wear, the material names a texture, and 99.4% of batches reach
  a real one.

**Step 4 is mostly engineering rather than reverse engineering**: a scene graph,
camera, selection and a minimap over data that is already readable.

What still blocks a playable build is how components bind to a chassis when a
unit is assembled, and the behaviour graphs. (Both have been read since. What
is open now is in [06-open-questions.md](06-open-questions.md).)

## Legal position

Reimplementing an engine is clean as long as assets stay in the user's own
copy of the game — the OpenMW and OpenRA model. This repository contains no
game data. When this page was written nearly everything in it had been derived
by observing data files; what has been read from the binaries since is facts
about formats and behaviour, and never code
([09-method.md](09-method.md#why-this-is-a-reasonable-thing-to-do)).

## Prior art

[valentineus/fparkan](https://github.com/valentineus/fparkan) is a Rust
monorepo, 528 commits, actively maintained: lossless NRes and RsLi handling,
validated static MSH geometry, `Texm`/`WEAR`/`MAT0`, `Land.msh` terrain, a
headless runtime, and a basic Vulkan renderer. It explicitly stops short of
engine parity. [AlexKimov/parkan-file-formats](https://github.com/AlexKimov/parkan-file-formats)
is thinner and mostly covers Parkan 1's `.lib`.

Nobody had done the gameplay simulation. That was the whole project.
