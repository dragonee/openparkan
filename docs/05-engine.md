# The shipped engine

The game's own program is fifteen DLLs beside a small `.exe` that starts them.
Each has a job of its own — the land, the AI, the effects, the sound and picture —
so the list is a map of what a reimplementation has to cover, and of where to look
for each behaviour in the disassembly.

It draws with DirectX 7, from before graphics cards ran programs of their own.
There are no shaders in it: every surface is one or two textures, sometimes three,
combined in one of fourteen fixed ways.

## Binaries

`iron_3d.exe` is a 13 KB stub; everything is in DLLs. All are 32-bit x86 (PE
machine type `0x14c`).

| Module | Code | Exports | What it does |
|---|---|---|---|
| `iron3d.dll` | 929 KB | 8 | game core: menus, cockpit, mission set-up; pulls in every other module |
| `Terrain.dll` | 623 KB | 13 | the land, buildings and their placement, the sky, cameras, how the scene is drawn |
| `Behavior.dll` | 357 KB | 3 | what units and buildings do: [orders and tasks](31-packages/), finding the way, building, the [research tree](16-research/) (`ResTree`, the `.trf` archives) |
| `services.dll` | 232 KB | 6 | support services: the display, the timer, the [resource manager](20-resources.md) |
| `Control.dll` | 235 KB | 5 | [controllers](13-control/), `IControl`: how a machine and its devices move |
| `ArealMap.dll` | 226 KB | 9 | the [areal map](08-arealmap.md) — navigation / regions (`Land.map`) |
| `ai.dll` | 207 KB | 2 | the clans' AI, and the loader for the [`.scr` behaviour scripts](15-behaviour/), `varset.var` and `.fml` |
| `Ngi32.dll` | 195 KB | 145 | **Nikita Graphics Interface** — the platform layer |
| `AniMesh.dll` | 126 KB | 2 | [animated meshes](07-objects/) |
| `World3D.dll` | 126 KB | 72 | world / scene management |
| `Effect.dll` | 115 KB | 2 | [particle and visual effects](11-effects/) |
| `Net.dll` | 52 KB | 37 | multiplayer |
| `MisLoad.dll` | 52 KB | 2 | loading [missions](04-missions.md) and research trees |
| `Wizard.dll` | 43 KB | 1 | [steers a machine the AI drives](24-motion/driving.md) |
| `Joystick.dll` | 15 KB | 6 | joystick input |

**Total: 3.59 MB of x86 code.**

The split maps almost one-to-one onto the subsystems a reimplementation needs.

Note the export counts. `Ngi32` (145) and `World3D` (72) expose flat C APIs;
the rest export 1–13 symbols, which is the signature of a factory function
returning a COM-style vtable. That makes "replace one DLL at a time on
Windows" possible in principle, but only after reversing those vtables.
(`Net.dll`, with 37, is the exception.)

## Data layout

```
Textures.lib   57 MB   393 Texm textures
voices.lib     23 MB   speech
sounds.lib     10 MB   167 RIFF/WAVE effects
MUSIC/         70 MB   9 Ogg Vorbis tracks
fortif.rlb    7.1 MB   fortification objects
static.rlb    3.3 MB   static objects
turrets.rlb   2.9 MB   turrets
lightmap.lib  2.7 MB   lightmaps
bases.rlb     2.7 MB   bases
intsys.rlb    2.1 MB   interface system
DATA/MAPS/     33 map directories
UNITS/         unit and building definitions (*.dat)
MISSIONS/      29 missions
```

Music is already Ogg Vorbis and the game ships `libogg`/`libvorbis` DLLs, so
audio needs no format work at all.

## Graphics

`Ngi32.dll` imports **`DDRAW`** and **`DSOUND`** only, and exports:

```
niCreate3DRender      niGet3DRender
niGetD3DDriverAmount  niGetD3DDriverCaps
niGetD3DVideoModeList niSelectD3DDriver
```

plus a `DisableD3DCalls` switch and a `Software\Nikita\NgiTool` registry key.
`World3D.dll` imports `DINPUT`. So the stack is DirectDraw + Direct3D
immediate mode + DirectSound + DirectInput: fixed-function DirectX 7 with a
software fallback.

That is good news for a reimplementation: there are no shaders to reproduce.
`Iron_3D.ini` shows the whole feature set:

```
RENDER_QUALITY=2
REFLECTIONS=1
EMBOSS_BUMP=0
EMBM=1
BITDEPTH=32
```

`EMBM` is environment-mapped bump mapping, a DX6-era feature. Everything here
maps onto modern Metal / Vulkan / WebGPU without difficulty. `REFLECTIONS` and
`EMBM` are what water is drawn with: see [03-terrain](03-terrain/evidence/water.md#water-reflects).

The same file proves the Steam build already runs at modern resolutions
(`DISPLAY_WIDTH=1920`, `DISPLAY_HEIGHT=1080`), so resolution is not among the
reasons to reimplement.

What follows are facts about the binaries rather than about the shipped data, so
`uv run openparkan verify` does not cover them; the addresses are where to look.
See [09-method.md](09-method.md).

### The device is `IDirect3DDevice7`

`Ngi32.dll` binds DirectDraw by name at run time (`DirectDrawCreate`,
`DirectDrawCreateEx`) and drives everything through one COM-style object
whose vtable is at `0x100315e0`; `niGet3DRender` hands it out and every other
DLL calls it.

Which Direct3D interface it holds falls out of the call sites. The vtable offsets
it calls through are the **`IDirect3DDevice7`** layout exactly, with no offset left
over:

| index | call |
|---:|---|
| 11 | `SetTransform` |
| 13 | `SetViewport` |
| 20 | `SetRenderState` |
| 22, 23 | `Begin`/`EndStateBlock` |
| 25 | `DrawPrimitive` |
| 35 | `SetTexture` |
| 37 | `SetTextureStageState` |
| 39 | `ApplyStateBlock` |

The driver GUID it compares against at `0x10031378` is `IID_IDirect3DHALDevice`.

The engine declares **six vertex formats**, and their FVF codes and strides
check each other:

| FVF | Meaning | Stride |
|---|---|---|
| `0x1c2` | `XYZ \| DIFFUSE \| SPECULAR \| TEX1` | 28 |
| `0x2c2` | `XYZ \| DIFFUSE \| SPECULAR \| TEX2` | 36 |
| `0x1c4` | `XYZRHW \| DIFFUSE \| SPECULAR \| TEX1` | 32 |
| `0x2c4` | `XYZRHW \| DIFFUSE \| SPECULAR \| TEX2` | 40 |
| `0x112` | `XYZ \| NORMAL \| TEX1` | 32 |
| `0x212` | `XYZ \| NORMAL \| TEX2` | 40 |

Every stride is what its bits imply, to the byte. There are three layouts, each
with a one-texture form and its two-texture twin, so drawing with two textures at
once is not incidental to the engine: it has its own vertex declaration.

### The render phase table

A **render phase** is one way of combining a surface's textures and its lighting:
one texture alone, two multiplied, one laid over another. The card does the work in
numbered *stages*, one texture to each. There are 14 phases, 0 to 13.

`Ngi32.dll` holds them in a table of **20 records of 44 bytes at `0x10036a30`**. A
record carries the phase it implements, a capability requirement, a
filtering-quality index, a list of `{stage, state, value}` triples, and a
four-entry array saying which of the call's texture arguments each stage takes.

**The best way the card can manage is chosen once.** At start-up the engine walks
the table once per phase and keeps the **first record whose requirement the device
meets**, recording its triples into a D3D state block. So a phase that needs more
than the hardware offers is re-expressed over more stages rather than dropped, and
`ApplyStateBlock` is then all a draw costs.

**Setting a phase is one call**, `render->SetPhase(mode, tex0, tex1)`, vtable
index 30. The stage array decides the binding, and **every two-texture phase
reads `[0, 1, …]`: argument 0 to stage 0, argument 1 to stage 1.**

What the two-texture phases compute:

| Phase | Result |
|---|---|
| 3 | `tex0 · tex1 · diffuse` |
| 4 | `lerp(tex0, tex1, tex1.a) · diffuse` |
| 5 | `lerp(tex0, tex1, diffuse.a) · diffuse` |
| 9 | `tex0 · tex1 · 2 · diffuse` — `MODULATE2X`, whose identity value is 128 |
| 10, 11 | `BUMPENVMAP` / `BUMPENVMAPLUMINANCE`, the `EMBM=1` path |
| 12, 13 | three textures: modulate, bump, then add |

Phases 1, 2, 7 and 8 are the single-texture ones and 0 is untextured. Phase 6
is the odd one: it binds **one** texture to stages 0, 1 and 3 with
`TEXCOORDINDEX` 0, 1 and 0, so two UV sets over one image.

**How many stages it will fill** is `min(device stages, 4)`, held in the render
object. The registry value `Disable MultiTexturing` under
`HKCU\Software\Nikita\NgiTool` forces it to 1. Beside that value are
`DisableMipmap`, `Force 16-bit textures`, `DisableD3DCalls`, `UseFirstCard` and
`ForceCpu`. `Iron_3D.ini`'s `BITDEPTH` and `RENDER_QUALITY` have nothing to do with
it: they live in `iron3d.dll` and never reach a stage.

**`Terrain.dll`'s `CShade::ConfigureTextureAndAlphaBlendModes` is the consumer.**
It asks the renderer which phases exist on this device (`IsPhaseSupported`,
vtable index 31) and caches one mode per drawing role, falling back to phase 1
where the device cannot do better; it warns *"TEXTUREMODE_MODULATE not
supported"* if even phase 1 is missing. Where two textures have to be
combined it either sets phase 3 and puts the second texture in stage 1, **or**,
when phase 3 is missing, builds a second surface and draws a second pass.

**A surface, as the renderer sees it, is five fields**: two textures, a
[cell](02-texm.md#the-page-chunk--a-textures-own-sub-images) for each (`-1` for the
whole texture), and the phase. `CCamera::DrawMaterialStrided2` reads exactly those
and makes one `SetPhase` call. A `MAT0` entry supplies one texture and one cell, so
a material fills half of one; see
[03-terrain](03-terrain/evidence/drawing.md#the-m-twin-is-the-materials-second-track).

## The engine's own class names

A release build with no symbols still carries its assertion text, and an
assertion names the function it sits in. `analysis/coverage.py --names`
recovers **119 function names over 40 classes** that way, each tied to one
address. They are the developers' names, not ours. Two spellings give
that away: `CLadnscape` is a typo living alongside `CLandscape`, and
`CBuilding::AlikItem2VladItem` converts between two programmers' idea of what
an item is.

The classes sort the engine cleanly, with the `C` prefix on the world and the
`M` prefix on the simulation:

| module | classes |
|---|---|
| `Terrain.dll` | `CLandscape`, `CTerrain`, `CWorld`, `CBuilding`, `CAtmosphere`, `CAtmData`, `CSun`, `CRain`, `CLightning`, `CCamera`, `CBufferingCamera`, `ICamera`, `CShade`, `CPrimBuffer`, `CStridedPrimitive`, `CLightManager`, `CDynamicPageHeap`, `CSettings` |
| `Behavior.dll` | `MBehaviour`, `MWalker`, `MTaskStack`, `M_Task_Attack`, `M_Task_Construct`, `M_Task_Mine`, `M_Task_Reload`, `M_Task_Research`, `MGraph`, `MWorldGraph`, `MResearchCenter`, `MVarSet` |
| `ArealMap.dll` | `M_ISystemArealMap`, `M_IArealMap`, `MHallWay`, `MLandHexaGris`, `MBrokenAreal` |
| `AniMesh.dll`, `MisLoad.dll`, `Terrain.dll` | `CGameObject` |

What some of them are:

- `CShade::InitAlphaBlendModeTranslateTable` is the renderer turning a blend mode
  into a device state, the other end of the `MAT0` flags byte in
  [07-objects](07-objects/).
- `CWorld::PlaceObjectOnWorldFace`, `FindWorldFace` and `GetWorldFace` are the
  placement path behind the heights in [04-missions.md](04-missions.md).
- `CLandscape::CheckMaxBasementAngle` says *basement* is the engine's word for a
  building's footing.
- `CGameObject::SetParent`, `PlaceObject`, `GetPlacement` and `GetChildren` are the
  attachment tree.
- `MGraph::FormPath` and `MWorldGraph::AddNeighbourToFront` are the
  [pathfinder](24-motion/routes.md).
- The `M_Task_*` family is the order vocabulary the `.scr` scripts drive
  ([15-behaviour](15-behaviour/)).

A name is a place to start, not an answer: the [ledger](../analysis/README.md)
marks these `read = false` until somebody has actually read the function.
