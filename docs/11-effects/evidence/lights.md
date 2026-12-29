# Evidence: lights

What [lights.md](../lights.md) rests on, under the same headings. Unless the text
just before names another module, an address with none is `Effect.dll`'s in *Type 1
is a light* and *Flicker*, and `Terrain.dll`'s elsewhere.

## What a light is

### Type 1 is a light

Status: *read*, and *measured*.

Every agent builds a `CLightManager` (`Terrain.dll:0x1007fa40`) and files it in its interface table
as **`0xe`**, beside its material manager as `0xd` and its effect manager as `0x13`
(`AniMesh.dll:0x1000358f`); the effect manager binds `0xe` at message 4. A type-1 emitter asks that
manager for a light record (slot 12) and then drives it. The record is **Direct3D's `D3DLIGHT2`
layout** — type at +4, colour at +8, position +0x18, direction +0x24, range +0x30, attenuation
+0x38..+0x40, theta and phi +0x44/+0x48, the active bit in +0x4c and `D3DLIGHT_NO_SPECULAR` beside
it as bit 1 — followed by the manager's flags at +0x50, 1 / range at +0x54 and a mask of the world
classes it lights at +0x58 (slots 3, 4, 5, 6, 8, 9, 13, 18 and 21; *derived* from the offsets each
slot writes). The manager's vtable is `0x1009c1f0`, 23 slots. Slot 14 clears flags, and slot 15
frees a record: it switches it off and flags it `0x40000000` for slot 12 to reuse. No code outside
those slots stores into a record
([10-sky](../../10-sky/evidence/colour-and-fog.md#the-scene-colour-is-a-floor-under-every-lit-vertex)).

Each quantity in the block is a **(start, end) pair lerped by the progress
through the window** (`Effect.dll:0x1000f6e0`):

| block | field | measured over the 618 |
|---|---|---|
| +4 | kind: 1 point, flags `0x80000000`; 2 and 5 point; 3 directional; 4 parallel point; 6 point, `0xa0000000`; 7 point, `0x20000000` (`0x1000f649`). `0x80000000` keeps the light to its owner and `0x20000000` keeps it out of the landscape's emulation ([below](#the-managers-flags-every-test-found)) | 5 on 416, 6 on 175, 7 on 14, 1 on 12, 2 on 1 |
| +16 → +28 | position, in the effect's frame, then the owner's | (0, 0, 0) on 427 |
| +40 → +52 | direction | `(1, 0, 0)` at +52 on 542 |
| +64 → +80 | colour, RGBA | overbright starts: (3, 2, 0) on 140, (2, 1, 0) on 110 |
| +96 | colour jitter, a spread for each of the four channels: an update adds a uniform in ± half of each, a draw apiece ([below](#a-lights-jitter-is-five-draws-an-update)) | (0, 0, 0, 0) on 511; the alpha's is 0 on all 618 |
| +112 → +116 | range, its jitter added, × the length of the light's own direction through the instance's matrix (`0x1000f884`, `0x1000f891`, `0x1000fb13`) — the frame stretched by the instance's size times the header's scale, so an explosion's light grows with the explosion — and then **0.01 where it is not above 0** (`0x1000fb7b`–`0x1000fb8c`, a compare against 0.0 at `0x1001e224`, so a range between 0 and 0.01 is kept) | 30 → 3 on the hero's cannon |
| +120 | range jitter, ± half of it, one draw an update, added before the stretch | 0 on 560 |
| +124..+132 | the three attenuation terms, handed on unchanged: the constant, linear and quadratic terms of a falloff on the share of the range left ([below](#what-a-light-does-to-a-surface)) | (0, 1, 0) on 447, (0, 1, 1) on 170, (0, 0, 1) on 1 — never a constant term |

### The manager's flags, every test found

Status: *read*.

`0x80000000` at `Terrain.dll:0x10047a52` — the light is skipped unless the object being drawn is its
owner — and at `0x10047c96`, where the cell's gather skips such a light outright; at `0x1005120f`,
in a routine that sums the lights about a point into one direction and strength (`0x10051020`, which
takes the same three terms on the share of the range left, `0x100513c6`–`0x1005142c`;
`CShade::BeginDraw` calls it at `0x100518eb` for the way and the weight of a robot's shadow, over
the list the shade holds for the object,
[07-objects](../../07-objects/evidence/shadows.md#a-robot-casts-a-shadow-on-the-ground-under-it));
and in the manager itself, where the switch (`0x10080290`, `0x100802cf`), the set-flags slot
(`0x100807ec`, `0x1008083b`) and its twin (`0x100808c1`, `0x10080914`) keep a count of the lights
that are on and not owner-only (`+0x1c`, slot 20, the one the mesh's walk asks of a manager).
`0x20000000` only at `0x1002a200`. `0x04000000` only at `0x10047a74`. `0x08000000`, which the sun's
first light carries ([10-sky](../../10-sky/evidence/day.md#where-the-two-lights-point)), at
`0x100510c1` and `0x100511bd` in that same routine and at `0x10028b05`.

## What a light does to a surface

Status: *read*, and *measured*.

A light record is **0x5c bytes** in the manager's array (`Terrain.dll:0x1002a1ca`), and
the manager's flags sit at **+0x50** (`0x100808b7`). A light reaches a surface two ways.
**Every lit draw item's vertices are lit with the lights the shade gathered for it**, an
object's batch and a landscape cell alike, by the shade's own lighter; and **the landscape
also takes an emulated disc** from each point light the emulation does not pass over.

The first is this section. How the lights of an item are gathered is
[Which lights reach what](#which-lights-reach-what), and why a unit indoors goes without
the sun [Who takes no sunlight](#who-takes-no-sunlight). The second is
[The disc on the ground](#the-disc-on-the-ground). Both are set against the recordings in
[Lights in the recordings](#lights-in-the-recordings).

### The vertices are lit by the shade's own lighter

**The shade lights them, and not the device.** An item's render, `CStridedPrimitive::RenderVB`
(`0x1002fab0`), lights an item whose flags carry `0x10` (`0x1002fe3d`). That is every mesh batch:
the mesh draw adds `0x10` when the batch's stream table has no colours of its own at `+0x10`
(`0x100455d1`–`0x100455f3`), which is stream 16 (`AniMesh.dll:0x100160af`–`0x1001611a`), and **0 of
the 435 shipped meshes carry a stream 16** (*measured*). It is also the landscape's cells (`0x414`,
`0x10044627`) and the emulation's own item (`0x14`, [below](#the-disc-on-the-ground)). The render
then asks the setting **`UseDXLighting`**, the shade's page entry 29 (`0x1002fe50`), and when that
is 0 it calls slot 8 of the shader component it was handed, with the item's material, its light
array and count, its frame and its streams (`0x1002ff31`–`0x1002ffa1`), and clears `0x10`
(`0x1002ffbc`) so that the device lights nothing itself on the draw.

**The setting is 0.** The page's defaults write it so (`0x1005fcce`), no `shade.cfg` ships, the
three presets `RENDER_QUALITY` picks between leave it alone (`0x1005fd70` writes entries 3, 4, 7 to
14, 20, 21 and 24), and no module builds its key: a sweep over the 16 modules for a 16-bit store of
the page, `0x1e`, beside a 16-bit store two bytes on finds the four keys already known —
`AniMesh.dll:0x100071ae` (entry 8) and `iron3d.dll:0x10061736`, `0x1006177b` and `0x10061795` (26,
25 and 30, [10-sky](../../10-sky/evidence/colour-and-fog.md#the-render-settings)) — and none for 29.
Two traps on the way. The first word of the setting's descriptor is 2, a type, and not a value. And
the item's other slot, which a type-0 pass's add calls to learn the vertex buffer the item will use
(`0x10032047`), does clear `0x10` under the same test (`0x1002f995`) — on the way to its choice
only, and it puts the flags back before it returns (`0x1002fa96`).

### What the lighter gives a vertex

Slot 8 is `0x1004df70`, and its panic strings name it **`CShade::ShadeIndexedStrided()`**
(`0x100a23bc`). It gives the item two streams of its own, a diffuse and a specular colour
for each vertex (`0x1004e246`–`0x1004e3a1`), and **walks the whole list**
(`0x1004ea36`–`0x1004ee38`; the bound is the item's count and nothing else). A light of
type 1 goes to `g_FastProc`'s entry `+0xc4` and one of type 3 to `+0xc8` (`0x1004ecc9`,
`0x1004ee17`); any other type is the panic *"Illegal light source type"*. `Ngi32.dll`
fills each entry with one of three builds by processor (`0x100164f0`, `0x10018740` and
`0x10014e10` for the point light, `0x10016070`, `0x10018260` and `0x10014940` for the
directional). The point light's, read from `0x100164f0`:

- a vertex **past the range** takes nothing (d² against range², `0x100165bb`);
- nor does one **turned away**: its normal, three signed bytes, is dotted with the vector
  to the light, and the vertex is passed over unless that is above 0 (`0x1001663d`);
- x = (range − d) × (1 ÷ range) is **the share of the range left**
  (`0x10016678`–`0x10016683`, the reciprocal the record's own `+0x54`), and the falloff
  is **a₀ + a₁ x + a₂ x²** on the record's `+0x38`, `+0x3c` and `+0x40` in that order
  (`0x1001669a`–`0x100166ac`): the block's three terms as they stand;
- the vertex's diffuse sum takes **material diffuse × light colour × cos θ × falloff**
  (`0x10016762`–`0x1001678a`), and, where the item wants a specular and the light is not
  flagged against one (`+0x4c` bit 1, which the manager's slot 18 sets and clears,
  `0x10080a60`), its specular sum takes **material specular × light colour × falloff × sᵏ**
  (`0x100166b5`–`0x10016750`, read through): s is the way to the light mirrored in the
  normal, 2 (n · L) n − L over the length of L, against the vertex's unit vector to the eye;
  a vertex it is not above 0 on takes none (`0x10016705`); and it is squared `power − 1`
  times (`0x10016719`–`0x10016727`), so k is 4, 8, 16 and 32 at the shipped powers 3 to 6.
  **No effect's light is flagged against a highlight**: a light is made with the word 0
  (`Terrain.dll:0x1008076a`), slot 18 is what sets the bit, and `Effect.dll` never calls it. Its light
  emitter calls the manager's slots 12, 13, 6, 11, 8, 9, 3 and 4 (`0x1000f694`–`0x1000fbb8`),
  and a sweep of the whole module for a call through `+0x48` finds **none**, where the same
  sweep finds 91 through `+0x18` and `+0x34`, the emitter's at `0x1000f6a2`, `0x1000f6b1` and
  `0x1000f730` among them. The one light that is flagged is the sun's second
  ([10-sky](../../10-sky/evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).

That is the lighting `D3DLIGHT2` describes, which the record's layout already said. The
range and its reciprocal are put into the item's own units first (`Terrain.dll:0x1004ead5`,
`0x1004ec5f`) and the position into its frame (`0x1004eb49`–`0x1004ec03`).

When the list is done each vertex's colour is **its sum plus the material's ambient, held up to the
scene colour** (`0x1004f225`–`0x1004f23d`: `g_FastProc`'s `+0x50` adds the two and then takes the
larger of that and the scene colour, channel by channel, in all four of its builds —
[10-sky](../../10-sky/evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)), each channel
through the knee the sprites' colour has: as it is up to 1, c ÷ 6 + 5 ÷ 6 above, and 2 from 7 on
(`0x1004f25a`–`0x1004f3cd`). What a channel then has over 1 is **moved into the specular colour**,
and the diffuse held at 1 (`0x1004f3e5`–`0x1004f4a5`); the specular is scaled in its turn, 0.8 of it
up to 1, 0.1 of it plus 0.7 above, and 1 from 3 on (`0x1004f4c3`–`0x1004f648`). The alpha is the
material's ambient alpha times the item's fade, and the specular's alpha carries the fog factor. The
device adds a vertex's specular after the texture
([37-designer](../../37-designer/evidence.md#the-scan-bands)), so **light past 1 whitens a surface
rather than stopping at its texture**.

So a lit vertex, before the knee, is

```
rgb = max(scene colour,
          material ambient
          + material diffuse × Σ light colour × cos θ × (a₀ + a₁ x + a₂ x²))      x = (range − d) ÷ range
```

with the sun's two directional lights in the same sum at a falloff of 1: their routine takes the
cosine against the record's direction and no distance (`Ngi32.dll:0x100160c0`–`0x1001615f`). A batch
that takes a lightmap has had its diffuse made 0 before this
([07-objects](../../07-objects/evidence/materials.md#how-a-lightmapped-batch-is-drawn)), so no
light's diffuse reaches it.

*Measured* over the 618 light blocks: the triple (a₀, a₁, a₂) is (0, 1, 0) on **447**,
(0, 1, 1) on **170** and (0, 0, 1) on **1**, `env_lightning` — nothing but 0 or 1 in any
of the three, and **never a constant term**, so every light is nothing at its range. A
(0, 1, 0) falls in a straight line from the light's colour to nothing; a (0, 1, 1), x + x²,
starts at twice the colour. The colours go well past 1 — (3, 2, 0) on 140 blocks, (13, 12, 0)
on an explosion — so the knee and the specular are what a vertex near a light shows.

### Direct3D's lights are built, and not reached

`RenderVB`'s other branch — taken when `UseDXLighting` is not 0, the camera's infrared is off (bit 0
of the block the shader component's slot 7 answers, `0x1002fe79`) and the item is not one whose
`+0xf4` carries 8 while its `+0x100` is neither 0 nor 2 (`0x1002fe98`–`0x1002ff04`) — calls
`0x10030620` (`0x1002ff27`). That builds the device material
([07-objects](../../07-objects/evidence/materials.md#how-a-material-reaches-the-device)) and then
hands the device **the first eight lights of the item's list** (`0x10030972`–`0x10030993`): for each
a `D3DLIGHT7` on the stack — the type; the record's colour as both the diffuse and the specular, the
specular black on a light flagged against one; a type 3's direction, or else the position and the
range; and **the three attenuation terms in reverse**, the record's `+0x40` as the constant term,
`+0x3c` as the linear and `+0x38` as the quadratic (`0x10030b40`–`0x10030ba9`) — then
`LightEnable(i, 1)` through a cache (`0x10030f60`, the call at `0x10030f95`) and `SetLight` at
`0x10030be6`, the render interface's `+0x94` on the copy at `0x100a5d40`. The slots past the list
are switched off. Direct3D 7 divides by a₀ + a₁ d + a₂ d² on the distance itself, so the reversal
makes a (0, 1, 0) 1 ÷ d and a (0, 1, 1) 1 ÷ (1 + d): a different falloff from the lighter's, for
whoever turns the setting on.

So there is a call at `+0x94` that lands on a render interface; what keeps it from running
is the setting. The four `for i in 0..7` loops, which zero the cache and call
`LightEnable(i, 0)` in each pass's render (`0x1003dbd5`, `0x1003df55`, `0x1003e348`,
`0x1003f281`), are that builder's other half. `Ngi32.dll`'s `SetLight` forwards to the
device's own at `[device+0x48]` (`0x10008b50`) and its `LightEnable` to `+0xb0`
(`0x10008b20`), `IDirect3DDevice7`'s; the exported `n3dSetLighting` is a stub (`ret 8`,
`0x100025a0`).

## Which lights reach what

Status: *read*, and *measured*.

**Which lights an item carries.** The shade keeps one list per draw (`shade+0x1914`, handed
out by slot 24, `0x10045e60`), and both draws copy its count and its array into the item
they file, at `+0x120` and `+0x124` (the mesh draw at `0x100457c5`–`0x100457f8`, the
landscape's cell draw at `0x1004482a`–`0x1004485d`). The entries are copies of the records,
0x5c bytes each, in world space: the manager's slot 7 with space 2 (`0x100802f0`) puts the
position and the direction through its owner's placement and leaves the colour, the range
and the attenuation as they are.

**No light is dropped for want of room**, and a map can need them all: *Interception* has 114 to 117
on in a frame, *The Convoy* 215 and *The Lost Key* 206 (*measured*). *Seen* on *Interception* (Part
7, 0:44 to 0:49): its small cup plants, `s_tree_30`, glow orange wherever they stand. openparkan
hands its shaders one list for the frame, which gives a vertex the same light, a light giving
nothing past its range. It leaves out only a light whose whole reach lies past the fog's end.

### Which lights a gather keeps

- **For a mesh** (slot 13, `0x100478c0`, which `AniMesh.dll`'s render calls once for the object,
  `0x10014dd0`) the shade walks the registered light managers (slot 22, `Terrain.dll:0x100472b0`,
  over the registry slot 10 fills, `0x10046de0`), passing over one with no light on, and one whose
  lights are all owner-only unless the object is its owner (`0x1004761c`–`0x10047631`). **One more
  manager is passed over, under bit 1 of the draw's mode**: one whose registered object — the
  registry's third array, `shade+0x18c8` — answers class 7 (`0x10047633`–`0x10047653`). The mesh's
  render sets that bit where the agent's byte `+0x200` is set or its own argument carries `0x400`
  (`AniMesh.dll:0x10014d9d`–`0x10014daf`), and the byte is set as the agent is attached to a node of
  its parent whose record carries bit 0 at `+0xc` (`0x10007300`–`0x10007367`). **Class 7 is the
  atmosphere** (*read*): its slot 11 is `return 7` (`Terrain.dll:0x1006faa0`), it makes the light
  manager it owns (`0x1006f062`), and the sun's two lights are made on that manager (`0x1007cf12`),
  so the manager passed over is the sky's
  ([35-hud](../../35-hud/evidence/target-panel.md#the-sky-is-the-one-object-of-kind-7)). **The bit
  is the interior**, and [the next section](#who-takes-no-sunlight) is what carries it. What such a
  unit takes instead is its room's: the building's glowing faces, as six owner-only lights of the
  unit's own
  ([24-motion](../../24-motion/evidence/rooms.md#a-buildings-rooms-light-whoever-stands-in-them)).
  Of each manager it keeps (`0x100479c0`) a light that is on (`+0x4c` bit 0); an owner-only one
  (`0x80000000`) only when the object drawn is the manager's owner (`0x10047a52`); one whose
  `0x04000000` agrees with bit 2 of the draw's mode (`0x10047a66`–`0x10047a81`: a light carrying it
  lights only a draw carrying the bit, which the mesh's render sets under `0x200` of its own
  argument, `AniMesh.dll:0x10014d98`, and no effect's light carries it); and one whose class mask,
  record `+0x58`, has the bit of the object's world class (`Terrain.dll:0x10047a85`–`0x10047aa9`,
  against `1 << class` from the table at `0x1009b030`). A point light must also have a range that is
  not 0 (`0x10047ae2`) and a sphere that meets the object's — (radius + range)² at least the squared
  distance between the centres (`0x10047b06`–`0x10047b8b`).
- **For a landscape cell** (slot 20, `0x10047bb0`) it keeps every directional light, and
  every point light with a range that is not 0 whose range box meets the cell's
  (`0x10047df8`–`0x10047f8d`); it drops an owner-only one outright (`0x10047c96`) and asks
  neither the mask nor `0x04000000`.

The mask turns nothing away: the manager's create takes it from a global that a static
initialiser fills with classes 0 to 11, `0xfff` (`0x10080771`, `0x10080d70`), only slot 21
writes it afterwards (`0x10080b00`), which `Effect.dll` never calls — the module has no
call at `+0x54` at all — and the classes the install answers run to 11
([30-turrets](../../30-turrets/evidence.md#what-the-outer-cameras-line-meets)).

**Neither gather asks `0x20000000`.** So a kind-7 light — `mineglow`, the generator's ball,
`f_recharge_*` over the docks ([13-control](../../13-control/evidence.md#a-buildings-load-group)),
the lightning — is in the list of every object and every cell it reaches; a kind 6, every building
lamp, is in its owner's; and so is a kind 1.

## Who takes no sunlight

Status: *read*, and *measured*.

The byte `+0x200`, which has the gather pass over the sky's lights
([above](#which-lights-a-gather-keeps)), is the agent's answer to message 21, event 6, *a parent
took me* (`AniMesh.dll:0x1000729b`: sub-codes 2 to 9 through the table at `0x100073a8`, 6 to
`0x10007300`; 7, *let go*, clears it at `0x100072ef`). It clears the byte, asks its own game object
for its parent (slot 3) and the part it hangs on (slot 16), takes the parent's `IAnimation`
(interface `0xb`) and asks its slot 29 (`0x10005b40`) about that node with the flag 2. Slot 29 fills
a static block at `0x10025bc8` from the node's 0x130-byte record, and its `+0xc` is the word at the
head of **the node's 38-byte stream-1 record** in its mesh file (`0x10005b90`–`0x10005ba7`: the
record's `+0x12c` and `+8`, ×38) — the node flags word whose bit 0
[07-objects](../../07-objects/evidence/meshes.md#nodes-slots-and-levels-of-detail) reads as the
interior. So **an agent hung on an interior node of its parent takes no sunlight**.

- *Measured* over the install's 435 meshes: bit 0 is on **273 of the 1845 nodes**, in **21 meshes**,
  every one in `fortif.rlb` (273 of its 516 nodes) and every one named `i*`; none of the other nine
  archives carries it. The control is the same scan finding bit 5 on the 28 cockpits
  ([07-objects](../../07-objects/evidence/meshes.md#flag-bit-5-marks-the-cockpit-which-only-the-units-own-view-draws))
  and bit 2 on 201 nodes, 177 of them with bit 0 the rooms
  ([10-sky](../../10-sky/evidence/weather.md#the-weather)).
- **What hangs there is whatever stands on the node's floor.** The ground contact places a
  machine on the face it holds through `PlaceObjectOnWorldFace`, which makes it the child of the
  face's object at the face's part, the record's `+4` (`Terrain.dll:0x100262f1`–`0x10026314`,
  [24-motion](../../24-motion/evidence/ground.md#finding-the-ground)). On an `AniMesh` that part is the node
  index the walk-face visitor found the face on — its node counter, `+0x1c`, copied to the
  result's `+4` (`AniMesh.dll:0x10007ef0`, `0x100080ee`–`0x10008107`, `0x1000d1d2`). So a unit, an
  animal or the hero on a building's inside floor is drawn without the sun's two lights, and one
  on a bridge's deck, a roof or the landscape with them. Of `fortif.rlb`'s 15562 walkable level-0
  faces, **8242** are on interior nodes (*measured*).
- **The landscape answers no node** (*read*). Its walk-face query fills the answer with the
  landscape's own id at `+0` — its game object's slot 9 (`Terrain.dll:0x10022527`) — and **−1 at
  `+4`** (`0x1002253c`, stored at `0x1002257c`), where a mesh puts the node.
  `PlaceObjectOnWorldFace` turns away only a part of −2 (`0x10025ff1`), so a machine on open
  ground becomes the landscape's child at joint −1. The landscape's slot 4 is
  `CGameObject::AttachChild` (`0x1008a7a0`, in its vtable `0x1009a468`): it hands the joint to
  the child's `SetParent` (`AniMesh.dll:0x10017510`, kept at `+0xc` and answered by slot 16,
  `0x10017ea0`) and then sends the child event 6. The agent's handler clears the byte
  (`0x10007303`) and **returns on a joint of −1** (`0x10007321`–`0x10007324`) before it asks the
  parent for `IAnimation`. So a unit, an animal or the hero on open ground takes the sun's two
  lights, as every recording shows it.
- **No other attach names a node** (*read*, with its control). An object is hung on another only
  through `IGameObject` slot 4, `AttachChild`. Its three copies, in `Terrain.dll` (`0x1008a7a0`),
  `AniMesh.dll` (`0x10017580`) and `MisLoad.dll`, each send the child event 6, and a building
  hands the call to its agent (`Terrain.dll:0x100569f0`). The install has **1074** calls through
  `+0x10` and **353** of them push three arguments, most of them containers' and hall ways' own
  slot 4. Two ways in separate the attaches from the rest.
  - **What makes an object.** `World3D.dll` exports `CreateObject` (`0x10007cb0`),
    `AddObjectToGame` (`0x10007ea0`) and `AddNewObjectToGame` (`0x10008310`). Each takes a parent
    and a joint and attaches there (`0x10007d56`, `0x10007f93`, `0x10008473`). Their **16** call
    sites, 10 in `iron3d.dll`, 4 in `Control.dll` and 2 in `ArealMap.dll`, pass **−1 at every
    one**. That covers the landscape and the sky, with no parent; scenery, on the landscape; every
    unit and building `CreateObjectFromScheme` makes, on the root (`ArealMap.dll:0x10015536`,
    `0x10015a9a`); a round, on the root; and the cameras and the model views. A factory's host
    building and creation vertex go into the new unit's walker place, not into its attach.
  - **What moves one.** A call at `+0x14`, `DetachChild`, within 80 instructions before a
    three-argument call at `+0x10` in the same function, finds **23** sites. Five of them are
    attaches: `PlaceObjectOnWorldFace`, with the face's part (above); `AddObjectToGame`'s and
    `AddMirrorObjectToGame`'s (`World3D.dll:0x10007f93`, `0x100093f6`), with their caller's joint
    and a network message's; and `Behavior.dll`'s two re-hangs at −1, `0x10014556` and the
    teleport's `0x100145eb`
    ([31-packages](../../31-packages/evidence/tasks.md#which-paths-a-unit-leaves-a-building-by)).
    The other 18 are container inserts and hall-way vertex reads. The control is that this search
    finds the two attaches already read.
  - **A loaded game** hangs each object on the parent its saved id names, at the saved joint
    (`LoadObject`, `World3D.dll:0x1000a0da`). So a unit saved on an interior floor loads sunless,
    and a network mirror is hung at whatever joint its host sent.

  So only the ground contact sets the byte: on a building's face, at the face's node. A teleport
  inside a building re-hangs the unit at −1 and clears the byte until the next contact hangs it on
  its floor again (*derived*). **The engine does as read**. A unit on the landscape is sunlit, and
  one standing on a face of an interior node is not
  (`mission_04::the_hero_on_a_buildings_interior_floor_takes_no_sunlight_and_on_its_pod_floor_does`,
  `motion::the_hero_on_mission_01s_bridge_deck_hangs_on_the_bridge_and_takes_the_sun`).
- **Who passes `0x400`** (*read*, with a control). Of the install's **345** calls through a
  `+0x2c` slot, **3** have an immediate carrying `0x400` in the twelve instructions before them,
  all in `iron3d.dll`: `0x1003605c` with `0x5f0`, the placement ghost (`0x10035f50`, from the
  cursor's draw at `0x100582f9`); `0x10041dd1` with `0x7f0`, a panel's view of a unit; and
  `0x1009f187` with `0x5f0`, the designer's and the factory's model view
  ([35-hud](../../35-hud/evidence/target-panel.md#the-sky-is-the-one-object-of-kind-7)). The same sweep for
  `0x800` and `0x1000` finds `CCamera::Render`'s two calls and nothing else
  (`Terrain.dll:0x10084655`, `0x100847e8`). `CBuilding::Render` turns a `0x400` it is handed into
  the same bit 1 (`0x10058d9e`), and a mesh hands its flags to what hangs on it as they are; the
  world's own draws pass none.

## The disc on the ground

### `EmulatePointLights`

Status: *read*.

**The landscape's disc is laid by `EmulatePointLights`** (`Terrain.dll:0x1002a130`). It walks the
draw's list and reads six fields of a record and no more: the type +4, and it skips
anything but a point light (`0x1002a1da`); the flags +0x50, and it skips a light with
`0x20000000` (`0x1002a200`); the colour +8..+0x14 (`0x1002ad33`); the position +0x18
(`0x1002a3f3`); and the range +0x30 (`0x1002a59c`, `0x1002a7d1`, `0x1002a804`). It does
not read the attenuation, the direction or the reciprocal of the range, which are the
vertex lighter's.

**The range is a hard cut, twice.** A triangle is dropped when the light's distance to its
plane is past the range (`0x1002a59c`, the absolute distance: a light behind the face counts),
and again when the light stands past the range outside any of its three edges' side planes
(`0x1002a7d1`): each edge's outward normal m = normalise(edge × n), with the face's
n = normalise((v₁ − v₀) × (v₂ − v₀)) (`0x1002a37f`, `0x1002a6be`–`0x1002a77d`).

What stands in for a falloff is **an extra additive pass**. The light is projected onto the
triangle's plane, its foot C = P − d n, and a **square of half-side r = sqrt(range² − d²)**
(`0x1002a804`–`0x1002a907`) is spanned by U = r m₀, the outward normal of the edge from the
first vertex to the second, and V = r (m₀ × n) (`0x1002a946`, `0x1002a994`, `0x1002aa2d`):
corners C + U + V, C − U + V, C − U − V, C + U − V with (u, v) (0, 0), (0.99, 0),
(0.99, 0.99), (0, 0.99) (`0x1002aacf`–`0x1002ac1b`). It is clipped to the triangle by the
three edge planes, a Sutherland–Hodgman clip that lerps the (u, v) (`0x100504a0`,
`0x10050420`), and fanned from its first corner (`0x1002afc3`). The pieces of one light over
one batch are one draw item, its frame the batch's (`0x10029960`), depth tested and not written
(`0x1002ad1f`), each corner moved along the eye ray so its depth in the item's pass falls by
8/65535 (`0x1002ec90`: s = K₁ ÷ (K₁ + K₂ z), K₁ = 65535 n f (z₁ − z₀), K₂ = 8 (f − n)), and
filed in **group 1, layer 3** (`0x1002b438`) — after the opaque scene, before the
see-through surfaces and the effects' sprites. The vertices stay in the batch's frame and the
light is brought into it (`0x1002a410`); the range is not scaled there.

The item's material is the shade's light template — `shade+0xc18`, copied to the item's `+0x70` at
`0x1002ae5e` — which is **material 0 of `system.rlb`'s `shade.wea`**, loaded through the shade's own
manager at `+0xc14` (`0x100420c9`, `0x1004690b`): **`LIGHT1`**, flags 8 (mode 2, additive), its
texture `LIGHT1.0` 128 × 128 ARGB4444, white, its alpha 255 at the centre falling to 0 at the rim.
The light's colour **divided by its own length** goes into the template's ambient rgb
(`shade+0xc2c`, `0x1002ae12`) and **0.25 × min(length, 2)** into its ambient alpha (`shade+0xc38`;
the clamp at `0x1002adb4`–`0x1002adc1` comes before the × 0.25 at `0x1002ae35`, so the alpha is at
most 0.5). The item's flags are `0x14` and its own light list is empty (`0x1002acd9`, `0x1002ace6`,
`0x1002acf3`), so [the lighter](#what-the-lighter-gives-a-vertex) gives each of its vertices that
ambient, **held up to the scene colour**: the larger of the two, not their sum, as the recordings
have it ([below](#an-explosions-light-on-the-grass)). So on the disc the shape of the falloff is a
texture across the square, and the overbright is the colour's length rather than its components.

### The disc's plane is off by the normalise's error

Status: *read*, *measured* and *seen* (2026-12-24).

The face's n is made unit by `g_FastProc`'s `+0x34` (`0x1002a3df`), and with SSE that slot is
`Ngi32.dll:0x1001d7b0` or `0x1001d7f0`. Both sum the squares, hold them to `0x02200000` from below,
take `rsqrtss` and multiply, **with no Newton step**; the slot before it, `+0x30`, has one. So n is
1 + ε long, |ε| up to 1.5 ÷ 4096, by the square of the face's cross product alone. C = P − d n with
d = n · (P − v₀) then lies 2 d ε past the face's plane, and the whole square with it: under the
ground where ε is above 0, over it where it is below.

The nudge lifts the item by a share k z of the way to the eye, k = K₂ ÷ K₁ = 2.74 × 10⁻⁴ a unit of depth. A
point of the ground at depth z, the eye h over the face's plane, so shows the disc only where 2 d ε ÷ h < k z.
**A light high over the ground leaves a face dark near the eye**, out to z = 2 d ε ÷ (h k), and lights it
beyond. Low over the ground d is small and nothing shows, which is every explosion. A corner behind the eye is
nudged the other way, z being below 0 for it (`0x1002ef2b`–`0x1002ef50`), so k z holds at every point in view
however the face's corners lie.

*Seen* in *The Epilogue*'s briefing (C05 M02, "Part 10", hR6FlNr1H38, 18:39–18:44 and 19:03.8): the lamp by
the saucer stands 45 m over flat ground, the eye 1.64 m, and as it pulses white one long wedge with straight
edges stays dark. It is `FINAL`'s landscape face 1699. Its neighbours 1698 and 1700 have the same flags, surface
and texture, and are lit. Over 12 moments, the share of the disc's light the recording has on each face, by
depth from the eye:

| face | ε, AMD | dark to | ε, Intel | dark to | 3–6 m | 6–9 | 9–12 | 12–15 | 15–18 | 18–22 | 22–27 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1699 | +8.1 × 10⁻⁵ | 16 m | −6.9 × 10⁻⁵ | — | −0.66 | −0.11 | 0.02 | −0.03 | 0.81 | 1.49 | |
| 1698 | −7.5 × 10⁻⁷ | — | −1.5 × 10⁻⁴ | — | 0.88 | 1.07 | 1.04 | 1.15 | 1.11 | 1.29 | 1.28 |
| 4890 | −6.1 × 10⁻⁵ | — | +1.9 × 10⁻⁴ | 46 m | | | 0.96 | 0.87 | 0.90 | 0.87 | 0.83 |
| 2126 | +2.7 × 10⁻⁵ | 5 m | +1.7 × 10⁻⁴ | 34 m | | | 1.39 | 1.14 | 1.22 | 0.47 | |

**ε is the processor's**: `rsqrtss` promises its error and no more, and Intel's and AMD's answers
differ. Intel's, by the table the Bochs emulator carries, sinks the wrong faces. AMD's puts 1699's
edge at 16 m and leaves the others lit, as the recording has them, so **the recording was made on an
AMD machine** (*inferred*), and on an Intel one the wedge is other faces. AMD's takes the exponent's
parity and the mantissa's top 12 bits, and answers 12. The values are from two published dumps, of a
Zen 2 (AnyPS5's pull request 23747) and of a Zen 4 (skia-rust's 27), which agree on all 8192.
*Measured* on them: each octave is exactly a coarse table of 256, by the top 8 of the 12 bits, less
a fine one of 16 × 16, by the top 4 and the last 4. openparkan has them so (`parkan_sim::estimate`),
whatever it runs on, and draws the wedge where the recording has it at 11, 13.4, 15 and 35 s. Other
users of the slot are not gone through for what the error does there.

### Which lights draw a disc

Status: *read*, and *measured*.

Of the cell's list, the point lights without `0x20000000`: kinds 2 and 5, **417** of the 618 blocks
— the explosions, the guns' flashes, the burning trees and the construction sphere. Kind 7's 14
light the landscape's vertices and draw no disc, and kinds 1 and 6 never reach a cell. A kind 2 or 5
does both: its disc lies over vertices it has already lit.

### What switches the disc on

The landscape's cell draw calls the routine under `0x200` on the word `+0x3c` of the record its face
source (`shade+0xcac`, slot 4) answers for a face (`0x10043ac7`, `0x100440bc`, `0x10044355`,
`0x10044d95`, gated at `0x100444cb`–`0x10044507`; the local the word goes into, `[ebp−0x38]`, is
written there alone and read at those four, each an `and` with `0x200`). **That word is face field
0** — *read*, and *measured*:

- **The face source is the landscape's face query.** `CShade::StartMeshRender`, the shade's slot
  5 (`0x100437c0`), asks the object it is handed for interface 1 into `+0xcac`
  (`0x100437ff`–`0x10043813`), and the landscape's draw hands it the landscape itself
  (`0x1001b95e`, the outer object at `this − 0x138`); the landscape answers interface 1 with its
  sub-object at `+0x13c` (its `QueryInterface`, `0x1001a120`, case 1 at `0x1001a1d6`), whose
  vtable `0x1009a3c4` the constructor installs (`0x10016e9b`). Its slot 4 is `0x1001a470`.
- **What it answers is its own block, `this + 0x18`** (`0x1001b0ef`–`0x1001b0f5`), filled for
  the face asked: the face's pointer from the per-face table at `this + 0x13c` — eight bytes a
  face, a pointer into the block's 28-byte face records (`[block + 0x6c] + 0x1c i`,
  `0x1001e640`–`0x1001e660`) and the block's index — and from it **`this + 0x54`, the record's
  first dword, copied whole at every ask** (`0x1001a52c`–`0x1001a531`). The answer's `+0x3c` is
  that dword: field 0 in its low word, field 1 in its high. Its `+0x18`, the material the draw
  fetches beside it (`0x100444e5`), is the record's byte at `+4` under the ask's `0x100`
  (`0x1001ad83`–`0x1001ada1`), the face's own layer-1 material.
- **Every face carries the bit.** *Measured* over the 33 maps: field 0 carries `0x200` on **all
  275882 faces** (173827 at level 0). The control is the same count finding the bits that vary where
  [03-terrain](../../03-terrain/evidence/file.md#the-face-record-28-bytes-14--uint16) puts them:
  `0x004` on 32450, `0x008` on 3630, `0x2000` on 6102. The faces a building's insertion lays carry
  it too: the footing's are written `0x300` as a dword (`0x1000d9d8`), and a cut face's pieces take
  the cut face's own flags
  ([03-terrain](../../03-terrain/evidence/building-sites.md#what-a-basement-face-wears)).
- **Nothing clears it.** A sweep of `Terrain.dll` for every `or`, `and` and `xor` of a whole
  word with `0x200`, `0xfdff` or `0xfffffdff`, of a high byte with 2 or `0xfd`, and any `bt?`
  of bit 9 finds no store into a face record: the 21 `and`s with `0x200` are tests; of the 21
  `or ?h, 2`s, 17 are stored to a local and one pushed as an argument, and the three past
  `0x10090000` are in the statically linked runtime; and the one `and ah, 0xfd`
  (`0x10084732`) is a camera's `+0x164`. The control is the same sweep finding the two stores
  the insertion is known to make into a face's high bytes: the footing's `or ah, 0x80`
  (`0x1000da02`) and the edge link's `or ch, 0x80` (`0x1000c8e7`).

So every face the cell draw reaches lets the disc on, a footing's among them, and only the setting
below turns it off. openparkan lays the disc over the shipped faces and over the footings' bands; a
cut face's pieces outside a building's contour it still takes whole or not at all, by where the
face's centre falls. The faces are those of the level each square is drawn at, since the call is the
cell draw's own. C04 M01's landing site, three squares from the hill with the geyser, shows it: laid
on level 0's faces, the geyser's light hangs over the crest in two pale sheets, on shoulders that
level 1 does not have. *Seen* in "Let's Play - Parkan: Iron Strategy, Part 8 "Brute Force""
(Q5lESz4E-dw, 1:12): a thin strip on the ground.

*Rendered* in openparkan 2026-12-20: `exp_b_st_mis`, what `fm_h_01.exp` (radius 15) plays on stone, started on
the ground 60 m ahead of the hero on C03 M02's opening night, its light's reach 15 × the radius ×
the header's 0.3, 67.5 m, running down to a third over 0.7 of its 3.5 s, drawn 1440 × 1080 against
the same frame without it: the ground about it and the hill's face behind it gain (+56, +45, +23)
on average at 100 ms, (+25, +20, +12) at 300 ms and (+7, +12, +4) at 600 ms, an orange pool; the
ground off to the left, past its reach, and the sky nothing. (That frame had the scene colour
added to the disc, where the game takes the larger of the two, so these run high.)

The shade's `+0xcc4`, which every call also waits on, is settings entry 3, **`EmulatePointLight`**
(`0x10046c7a`, the page's values at `0x100a6cac`): 1 as compiled, 1 again under the two
upper presets and 0 under the lowest, `RENDER_QUALITY=0` (`0x1005fd9c`, `0x1005fe23`,
`0x1005fea7`); the install's 2 leaves it on.

### No object takes the disc

Status: *read*, with its control.

The mesh draw calls `EmulatePointLights` for a batch when `+0xcc4` is set and the batch's word
carries **`0x800`** (`0x10045d38`, `0x10045d47`); it is the one call outside the landscape's four
(`0x10045d5f`). The word is a local the draw loads once (`0x1004502f`) from the first dword of the
record the mesh's slot 3 answers, and nothing in the draw writes either again — the record's pointer
is only ever read through. Slot 3 has one implementation, `AniMesh.dll:0x100134d0`, which a
building's stand-in forwards to (`Terrain.dll:0x10056c10`); it answers a module static,
`0x100270f8`, with four references in the whole module, all its own: the file's stream-13 dword
stored whole (`0x10013538`), `0x20` or-ed in on a portal batch (`0x10013640`–`0x10013647`), and the
address returned. The stream is the archive's own bytes, and nothing can write them: the model's
`+0x28` is what the nested resource's slot 6 answers for type 13 (`0x1001608a`), the view's base
plus the member's offset (`Ngi32.dll:0x10011f80`), and the view is mapped read-only —
`niOpenResFileEx(…, 4)` at `AniMesh.dll:0x1000a52e`, where bit 1 of the flags is what asks for a
writable one (`PAGE_READONLY` and `FILE_MAP_READ` otherwise, `Ngi32.dll:0x10011c5e`, `0x10011c85`),
and none of the ten calls in the install sets it (4, 0 or 8 at every one). So **the word is the
file's with `0x20` and nothing else**, and *measured* over the 15153 shipped batches it takes 14
values over nine bits — 1 on 183, 2 on 1477, 4 on 112, 8 on 633, `0x10` on 66, `0x40` on 170,
`0x100` on 2953, `0x2000` on 972 and `0x4000` on 307 — and **`0x800` on none**. The control is the
same count finding the 633, the 2953 and the 972 that
[07-objects](../../07-objects/evidence/materials.md#materials-are-per-batch-not-per-face) has too.
No material or texture feeds it: the record's `+4` and `+8` carry the wear's index and the
lightmap's key and its first word nothing of either, and of `Material.lib`'s 905 directory words
only bits 1, 2, 4 and 8 are ever set.

## Flicker

### A light's jitter is five draws an update

Status: *read*, and *measured*.

The update (`Effect.dll:0x1000f6e0`, slot 2 of the emitter's vtable `0x1001e78c`) first
switches the light: on as *t* enters the window, off as it leaves (`0x1000f703`–`0x1000f74c`,
manager slot 6). It then asks the manager for the record's active word (slot 11,
`Terrain.dll:0x10080660`, record `+0x4c`) and **returns at once when the light is off**
(`0x1000f75a`–`0x1000f76d`). So nothing below runs outside the window, and a light that is
off takes no draw.

**The colour takes four draws, one for each channel, and the range a fifth** — in the order
alpha, blue, green, red, range:

| draw | spread | routine | state |
|---|---|---|---|
| alpha | +108 | `0x10002220`, called at `0x1000f8c7` | `0x10024c80` |
| blue | +104 | the same, at `0x1000f90a` | `0x10024c80` |
| green | +100 | the same, at `0x1000f94d` | `0x10024c80` |
| red | +96 | the wrapper `0x10002680`, called at `0x1000f99f` | **`0x10023688`**, the wrapper's own |
| range | +120 | the step inlined at `0x1000fa8e`–`0x1000facc` | `0x10024c80` |

Each is the house generator's `rand16 × v ÷ 65536 − v ÷ 2`, a uniform in ± half of the
spread *v* ([The generator](particles.md#the-generator)); the 1 ÷ 65536 is the float
at `0x1001e248` and the half the one at `0x1001e21c`. `0x10024c80` is the light emitter's
translation unit's state, one of the seven that are ever read, seeded at `0x10010370`. **The
red comes off another stream**: the compiler kept the wrapper for that one channel, and the
wrapper draws from the state of the unit it was compiled in, the one a header's flag-8
offset and a burst's spawn draw from. The five draws are taken **whether a spread is 0 or
not** — there is no test of the spread anywhere in the routine — so every lit light steps
`0x10024c80` four times and `0x10023688` once an update.

The four colour draws make a vector (`0x100102d0`) that is added to the lerped colour
(`0x1000fa4e`–`0x1000fa71`) and handed to the manager's slot 3, which **stores the four
floats as they come** (`Terrain.dll:0x10080040`): nothing holds the colour to 0 or to 1, in
the emitter or in the manager. The range's draw is added to the lerped range before the
frame's stretch multiplies it (`0x1000faf7`, `0x1000fb13`), and the floor of 0.01 comes last.

**How often.** The update is the instance's, which the manager runs once 100 ms have passed since
its last, or on every tick up to a deadline 50 ms on from its draw (`0x1000817a`–`0x100081bc`, [Who
hands a manager its time](running.md#who-hands-a-manager-its-time)). Ten times a second is the pace
of an effect **nobody is drawing**: the instance's draw sets the flag that opens the gate
(`0x10007de5`), so a light whose effect is drawn redraws its five on **every pass**, and shimmers;
only an unseen one holds each value for 100 ms. The draw is not per instance or per window — a light
that stays on redraws for as long as it is on. The pass after a draw always goes through, at
whatever frame rate ([Who hands a manager its time](running.md#who-hands-a-manager-its-time)): **a
lamp shimmers as fast as the frames come**, and nothing in the files sets how fast that is. A
header's flag 1 jitters *t* on the same updates, which moves a light whose colour or range changes
across its window as well.

*Measured* on the C03 M02 briefing ("Part 6", -yNnsqudMzw, 1:30.6 to 1:32.6, 60 frames a second):
the rightmost mast of Enemy 1's Large Factory, lit by its chimneys' `smoke_fr_02` lights — (2, 2,
0.5) with a jitter of (1, 1, 0.2), and flag 1 with a spread of 0.2 — followed across **111 frames**
as the camera pans, below its fins and clear of the flames. Its red changes by a median **8.3 %**
from one frame to the next and its green by 10 %, against 2.0 % in red for the rock 40 pixels to its
left on the 3840-pixel frame, followed the same way; 70 of the mast's 110 steps move its red by more
than 5 %, and 26 of the rock's. Taken off a nine-frame mean, its red is correlated **−0.22** with
the frame before and −0.23 with the one before that: there is no run of held frames, where a value
held for 100 ms — six frames at 60 a second — would make every lag from 1 to 5 positive. So the game
redrew the chimneys' lights on every frame the recording kept, and it drew at least 60 a second on
that machine. openparkan redraws a drawn effect's jitters on every tick, 60 a second, and an unseen
one's every 100 ms, from a gate it keeps per instance
([engine/STAND-INS.md](../../../engine/STAND-INS.md#settled), for the streams the draws come from).

*Measured* over the 618 light blocks: **107** carry a colour jitter and **58** a range jitter
— 111 carry either and 54 both — and the alpha's spread is 0 on every one, as the colour's
alpha is, so the first of the five draws moves nothing. By the block's kind:

| kind | blocks | colour jitter | range jitter |
|---:|---:|---:|---:|
| 1 | 12 | 12 | 12 |
| 2 | 1 | 0 | 0 |
| 5 | 416 | 18 | 8 |
| 6 | 175 | 74 | 37 |
| 7 | 14 | 3 | 1 |

All twelve kind-1 lights carry both: the engine glows `eng_rb_07_*`, `eng_rb_08_bottom`,
`eng_rl_06_*`, `eng_rl_07_*` and `engine_rbr_fly_*`. The kind-6 ones span 66 effects, among
them `HelperLight`, `SignLight` and `PointerLight`, the `breath_anl_*` family, the `*smoke*`
and `tree_light*` effects, `hero_helm_light` and `tur_deflectorlight`. The three of kind 7
are `env_lightning` — (1, 1, 2) on a colour that starts at (7, 7, 10), and 10 on a range of
100 — `f_ol_store_w` and `f_teleport_on`.

Every one of them flickers on the vertices it lights ([above](#what-a-light-does-to-a-surface)).
**22 blocks over 19 effects are of kind 5**, the lights that also draw a disc on the landscape:

- the **construction sphere**, `B_Sphere_Main`, `B_Sphere_Start` and `B_Sphere_Start_BT`, two
  blocks each: (0.3, 0.3, 0.6) on a colour that reaches (5, 5, 10), and no range jitter;
- four **explosions**, `exp_b_be`, `exp_b_be_metal`, `exp_leaf` and `exp_tree_30`: a range
  jitter alone, 0.5, 0.5, 1 and 0.1 on ranges of 10 → 1, 10 → 1, 3 → 12 and 6 → 15;
- twelve **`tree_*`** effects, the burning and the glowing plants: `tree_A_76`, `tree_B_76`
  and `tree_C_76` (0.2 a channel on a white that fades from 5), `tree_firesmoke_71a`,
  `tree_flame`, `tree_flame_06` and `tree_flame_30` (0.1 on (1.2, 1, 0), and 0.03 to 0.2 on
  the range), `tree_light_45a` to `tree_light_48a` (up to (3.5, 1, 1.5) on a magenta of
  (7, 2, 7) to (10, 4, 10)) and `tree_lightDn_79` ((1, 1, 1) on (3, 3, 0.01)).

**No gun's flash carries either**: the other 394 kind-5 lights, `hero_cannon`'s two among
them, have both at 0. On 27 of the 111 the colour's spread can take a
channel below 0 — `tree_lightDn_79`'s blue is 0.01 ± 0.5 — and on 8 the range's can take the
range to 0 or under, where the floor catches it.

## Lights in the recordings

### A mine stands violet about its drill

Status: *seen*.

On C03 M02 ("Let's Play - Parkan: Iron Strategy, Part 6", -yNnsqudMzw, 0:52–0:56): Enemy 1's Medium
Mine stands violet about its drill — its two pillars, the underside of its upper platform and the
face of its tower toward the drill — over the red scene colour, and nothing of the ground does.
`mineglow` is what hangs there: a kind 7, blue (0, 0, 0.9), (0, 1, 1), its range the block's 7 times
the length of the drill's frame, 30.6. openparkan, lit as read, shows the same three surfaces
violet; the red rock about the mine shows nothing of it in either. At 0:52.2 one flash whitens the
rock and the mine together for two frames; that it is `env_lightning`'s light, (7, 7, 10) and a kind
7, taken through the knee into the specular, is *inferred*.

### A Large Factory's masts are yellow where a chimney's flame is mirrored

Status: *measured*, and *seen*.

On the same briefing, at 1:44.5 (briefing time 61.8 s), each mast of Enemy 2's
Large Factory is lavender on its north face, red where the camera looks at it and
yellow-orange on its south face, and at 1:31.6 (48.9 s) Enemy 1's are yellow down their
south faces from the west, where five seconds on, from the south-south-west, the middle one
is red all round: the yellow moves with the eye, so it is a highlight. Two things make it:

- **the skin.** A mast is an eight-sided prism of 16 triangles wearing `B_PLT_01`: diffuse
  (208, 203, 191), no ambient, and a specular of **(255, 245, 239) at power 3**. Of the
  factory's 438 batches 118 wear a `B_PLT` skin with that specular (`_01`, `_02`, `_03` and
  `_06`), 210 a skin of (10, 10, 10) or (11, 11, 11), and 103 one with none. Its texture
  `PLT_01.0` is a white panel beside a red one, so a white face shows a light's own colour;
- **the lights.** The load group hangs `smoke_fr_02` on each chimney's three control points
  ([13-control](../../13-control/evidence.md#a-buildings-load-group)), and its second
  emitter is a light of kind 6: (2, 2, 0.5) with a jitter of (1, 1, 0.2), attenuation
  (0, 1, 0), and a range of 15 through a frame whose first axis is the point's own vector —
  3.73 long on `Smoke_w` and 2.6 on the other two, so 56 over the middle chimney and 39 over
  its neighbours, at the chimneys' tops, 30.7 apart. A top vertex of one mast is 28 from the next
  one's flame, and takes its colour on the specular at 11/39 or 28/56 of it where the eye
  stands in the mirror; the bottom vertices are out of range, and the device carries the two
  down the face.

The lavender is the sun's second light on the diffuse, and only there: that light gives no
highlight, and a point light does. openparkan's masts read, left to right across the first one at
61.8 s, (99, 26, 47), (168, 15, 26) and (230, 89, 44) against the recording's (94, 23, 43), (142,
15, 26) and (224, 90, 47)
([10-sky](../../10-sky/evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)). The factory's
`f_smalllight_y` lamps do not give it: they have a range of 3.5 and stand 2.5 over the ground, so
they reach no mast.

### A Large Factory's roof is blue under its deflector

Status: *read*, *measured* and *seen*.

The "antenna" on each Large Factory's roof is its deflector part. The part runs its own load group
([13-control](../../13-control/evidence.md#a-buildings-load-group)), which hangs two `deflector`
sparks on the vanes. Each spark's third emitter is a light: kind 7, (0, 0, 0.9) with the terms (0,
1, 1), its window 0.75 to 1 of a 1 s mode 1. Its range runs 0 → 7 along the vane's frame, whose
first axis is 4.85 long, so 33.9 at rest. That reaches the whole roof, at nearly twice the colour by
the hub. On C03 M02 the two factories carry two each (*measured* on openparkan). Set against
openparkan's frames at the briefing times that match the recording's ("Part 6", -yNnsqudMzw), mean
colours over the same areas:

| recording | briefing | area | recording | engine |
|---|---|---|---|---|
| 1:37.7 | 55.4 s | Enemy 1's roof by the deflector | (126, 13, 100) | (125, 13, 101) |
| | | the roof further from it | (127, 12, 43) | (127, 13, 55) |
| | | the roof out of its reach | (84, 15, 24) | (80, 15, 23) |
| 1:31.6 | 49.2 s | the roof's band before the deflector | (104, 12, 49) | (101, 12, 50) |
| 0:54.0 | 11.6 s | Enemy 1's Medium Mine, its upper platform's underside | (103, 20, 95) | (101, 22, 92) |
| | | its tower's face | (55, 20, 38) | (53, 22, 37) |
| | | its left pillar | (63, 37, 77) | (61, 35, 72) |

So the roofs and `mineglow` agree to a few units. `mineglow`'s range is 7 along the drill's 30.59,
214, so its (0, 1, 1) is past 1.5 over the whole mine. The recording runs 42.4 s ahead of the
briefing in these frames, ± 0.1, which is where an engine frame correlates best with the recording's
(0.78 to 0.80). The 42.7 s used for the masts,
[above](#a-large-factorys-masts-are-yellow-where-a-chimneys-flame-is-mirrored), puts the camera a
little off on a narrow band.

### What lights the prologue's ground

Status: *read*, *measured* and *seen*.

In C01 M01's briefing ("tricky tellus prologue and mission 1", GOg6Dy_K-F8, recording 76 to 79 s for
briefing 72 to 75 s, matched the same way) the near ground is a half to a third as bright as under
the sun the file's own stamps would put there, 60° up, while the fogged hills agree with it. Nothing
that falls with distance does it. It is **the sun's place**, and the clock that puts it there:

- C01 M01's sky is one of the two that declare a 24-hour day; C05 M02's is the other. The sun
  starts at 00:00 and 22:00 and stops at 20:00 and 24:00, and the clock opens at 09:55
  ([10-sky](../../10-sky/evidence/day.md#how-a-keyframes-clock-becomes-an-event-time)).
- The game scales a stamp by its day in **32 bits**. A two-operand `imul` keeps the product's
  low half, and an unsigned `div` takes that over 86400 (`Terrain.dll:0x1006d545`–`0x1006d553`;
  the same at `0x1006d248`, `0x1006d3a8`, `0x1006dee5`, `0x100707bc` and `0x1006fb29`). On an
  86400 s day a stamp past 13:48:30 overflows. So 20:00 falls at **06:11:29**, 22:00 at
  **08:11:29** and 24:00 at **10:11:29**.
- At the first takt the clock runs from 00:00 to 09:55. It fires the first start, that start's
  stop and the second start. The sun that is up is the second: started 6211 s back, given the
  7200 s to the 24:00 stop, which now lies inside the day and counts. At briefing time 73.5 s it
  is 87 % through its arc, **8° up** and setting. Taken whole, the stamps would keep the first sun
  up, at the top of its arc, 60° up.
- A flat face takes 1.3 × sin 8° = 0.19 of red from the main light. The scene colour, (85, 20, 0),
  holds that at 0.33. So the near ground shows its texture times the floor, and not at full sun.

*Measured* over the install: of the 29 skies' 656 keyframes, the 32-bit product differs from the
whole one on **8**. They are the last four of each 24-hour sky's five. On every other sky the day
is at most 2400 s and no stamp comes near 2³². Both 24-hour skies belong to briefing-only
missions, *The Prologue* and *The Epilogue*, and their five keyframes carry the same colours. So
the wrap moves the sun and nothing else. openparkan scales a stamp as the game does
(`parkan_sim::sky::stamp_seconds`). Its frames against the recording, with the stamps taken whole
and with them wrapped, mean colours over the same areas:

| recording | briefing | area | recording | whole | wrapped |
|---|---|---|---|---|---|
| 1:17.5 | 73.5 s | near ground, left | (31, 8, 1) | (79, 18, 0) | (34, 9, 0) |
| | | near ground, middle | (19, 5, 1) | (51, 13, 0) | (22, 6, 0) |
| | | middle ground | (43, 11, 1) | (90, 21, 0) | (42, 10, 0) |
| | | the Large Factory's front | (104, 17, 4) | (182, 41, 1) | (104, 16, 1) |
| | | the rock pile | (119, 29, 6) | (82, 24, 6) | (121, 30, 5) |
| | | far hill | (146, 42, 9) | (144, 38, 0) | (144, 38, 0) |
| 1:16.0 | 72.0 s | near ground, left | (42, 8, 0) | (91, 16, 0) | (43, 9, 0) |
| 1:19.0 | 75.0 s | near ground, middle | (50, 12, 0) | (152, 34, 0) | (51, 12, 0) |
| | | the left foreground | (44, 8, 1) | (86, 15, 0) | (44, 8, 0) |

The far hills are the fog's, and the wrap leaves them alone. The control is in those rows:
whatever moved the near ground had to leave them be, and the sun's place does. And it is not a
dimming. The rock pile faces the camera, and the low sun stands behind the camera, so the pile
went the other way: (82, 24, 6) to (121, 30, 5), against the recording's (119, 29, 6). **The sky is
not this.** It is (135, 49, 139) in the recording at 73.5 s, and was (99, 8, 59) in openparkan with the
stamps taken either way while its nebula stood still. What makes it bluer is the nebula's slide
([10-sky](../../10-sky/evidence/dome.md#the-layers-drift)).

### An explosion's light on the grass

Status: *measured* and *read*.

**An explosion's light on the ground, alone, is in training mission 1** ("training mission 1
line of fire", 9wNogdbFvec, 30 frames a second). It was found in the work on the lake
([03-terrain](../../03-terrain/evidence/water.md#the-lakes-red-at-150-s-is-a-targets-explosion)). At 147.73,
149.83 and 150.77 s the island's grass turns orange, on in one frame and off in one, for **17 or
18 frames, 0.57 to 0.6 s**, each time: the lake work counts 17, its table's grass 18, an edge
frame part-lit. The sky beside it stays at (174–182, 167–174, 215–221). 0.6 s is
the window `aim_exp_S` and `aim_exp_L` give their light, 0 to 0.2 of 3 s from (2, 1, 0); of the
618 light blocks only `exp_leaf`'s shares both. The audio has `Exp_anl_06.wav`, which only the
two dummies' explosions play, at 149.97 s (the lake work's match). In the second of the three no
fireball is in view and a part flies overhead. Over the grass the lake work measured, its red is
+49 in the first frame, +64 at 0.17–0.27 s, +58 at 0.40 s, +40 at 0.53 s, +37 at 0.57 s and +3
at 0.60 s; at the peak it is (+64, +38, +14) over (107, 102, 49). The read's light falls from
(2, 1, 0) to (0.5, 0.3, 0) while its range grows from 6 to 15 times the radius. On a point 0.6
of the first range out it gives 0.80, 0.91, 0.75 and 0.38 of red at 0, 0.3, 0.6 and 1 of the window, before
the knee: on at once, highest early and falling to the end (*derived*). The recording's grass
has that shape.

**Which dummy, and from where** (*measured* 2026-12-23). Both `M_targ` are shot earlier, at about
128 and 136 s. The one that dies at 147.73 s is the small `l_targ` at (1045.8, 495.2), 125 m off
by the target panel, whose parts all explode with `explode_aim_S`: `aim_exp_S`, radius 5.5. The
two `l_targ` still standing on the skyline, at (1279.3, 592.8) and (1259.8, 458.0), and the shot
one fix the hero by their columns: (920.2, 491.9) at 147.53 s, 125.6 m from the dummy where the
panel reads 125 (the control), and **(950.5, 493.5)** from 149.8 s on, 95 m from it, facing 6.7°
south of east. Drawn from there openparkan stands all three on the recording's columns.

**The three flashes are its four parts** (*measured*, the parts *inferred* from place, outline
and light). A part's blast is 5.5 × its node sphere in size, and its light reaches 6 to 15 times
that:

| flash | what blew up | where | size |
|---|---|---|---:|
| 147.73 s | the base, `ASbs`, sphere 3.23 m | where the dummy stood | 17.8 |
| 149.83 s | `ASd2` and the `ASd3` it took along, 2.1 s into the flight | on the ground, by the dummy's foot | 10.9 and 8.25 |
| 150.77 s | the side panel `ASd1`, damaged, sphere 1.83 m, 3.03 s into the flight | in the air, about (1050, 486, 15.4), 100 m off | 10.1 |

3.03 s is the 3,000 ms a knocked-off part flies
([26-damage](../../26-damage/evidence/wrecks.md#how-a-knocked-off-part-flies)). The panel is ranged
by its own mirror in the lake, 99.6 ± 2.5 m, and by its fall, which fits gravity 10; the blast's
ball is as wide in the recording as openparkan draws it at 10.1, where 8.25 is too small and 10.9
too large.

**openparkan's light against the recording's** (*measured*). Each blast is set off in openparkan
at that place and size and drawn from the hero's place, the unlit frame taken from the lit one,
over 20 to 30 cells of grass, the frames laid on each other by the skyline. These frames had the
scene colour added to the disc, which the game does not do. The mean gain in red,
recording / openparkan:

| seconds in | 0.03–0.07 | 0.1–0.13 | 0.17–0.2 | 0.3–0.35 | 0.4–0.45 | 0.5–0.55 |
|---|---|---|---|---|---|---|
| first | 41 / 49 | 42 / 50 | 44 / 51 | 39 / 46 | 29 / 38 | 23 / 26 |
| second | 46 / 50 | 60 / 67 | 65 / 73 | 63 / 73 | 64 / 69 | 44 / 54 |
| third | | | 36 / 43 | 34 / 39 | 29 / 35 | 22 / 28 |

So a disc with the scene colour added is **1.1 to 1.3 times the recording's**, over all three and
through the whole window, and it falls off across the grass as the recording's does: scaled by one
number a flash, the cells 0.17–0.2 s in agree to 3 to 5 levels of up to 132. The number is 0.86,
0.89 and 0.85. (The third's first frame is left out: the recording's is part-lit, 29 against 53.)
The controls: the second flash with `ASd2` alone gives 0.7 of the recording's red and with `ASd3`
alone 0.5, so both went off, as the read has a destroyed part take its child along; and `aim_exp_L`
with its own radius, 15, in the first's place (size 48.5) gives 2.2 times it and lights the grass
nearly alike, +74 to +108 where the recording's runs +1 to +91. Nearly all of the light is the disc:
with no disc drawn openparkan's vertex light adds 0 to 2 levels to this grass, the blast standing
low over it.

The size and the falloff are as read (*read* 2026-12-20). The damage stage fills a
sphere block from the node (`Control.dll:0x1001153c`–`0x10011578`, its radius at `+0x9c`),
multiplies it by the `.exp`'s radius unless the object is a round (`0x10011744`–`0x1001175f`),
and hands the product to the effect manager as the instance's scale on all three axes
(`0x1001186d`–`0x10011897`). The point-light routine tests d² against the range squared
(`Ngi32.dll:0x100165bb`), dots the byte normal with the unnormalised way to the light and passes
over what is not above 0 (`0x1001663d`), takes 1/d by `rsqrtss` (`0x10016661`), x = (range − d) ×
1/range (`0x1001667c`–`0x10016683`), a₀ + a₁ x + a₂ x² (`0x1001669a`–`0x100166ac`), and adds
diffuse × colour × falloff × (n · L) × 1/d to the vertex (`0x10016762`–`0x10016787`). That is
`point_lights` in `terrain.wgsl` term for term, and openparkan keeps it. A row's slip between the frames moves
the ratio by 0.015 and the blast 5 m farther off by 0.02, and neither closes the last tenth.

**The last tenth is the scene colour, under which the disc is not added but held** (*read* and
*measured* 2026-12-23). The gap is not one number but one a channel, as no fault of place, size or
falloff could make it: the recording has 0.86 to 0.88 of that disc's red, 0.75 to 0.79 of its green
and about all of its blue. The disc's colour is (0.894, 0.447, 0), and under Mission 01's scene
colour of 40/255 the sum is (1, 0.60, 0.16) where the larger of the two is (0.89, 0.45, 0.16):
0.89, 0.74 and 1.00 of it. The lighter takes the larger (`0x1004f225`–`0x1004f23d`, `maxps` at
`Ngi32.dll:0x1001d98d`), on the disc as on every other lit surface. With the disc
coloured so, the same frames against the same frames, recording / openparkan:

| flash | added: red | green | blue | the larger: red | green | blue |
|---|---:|---:|---:|---:|---:|---:|
| first, four frames | 0.86 | 0.76 | 0.89 | 0.96 | 1.00 | 0.89 |
| second, five | 0.88 | 0.75 | 1.03 | 0.98 | 1.00 | 1.03 |
| third, three | 0.86 | 0.79 | 1.15 | 0.97 | 1.03 | 1.14 |

The blue is the weakest of the three, 7 to 18 levels in all. It is also the control, since the
larger of the two leaves it alone: it moves by 0.01 at most.

### A laser's bolt and a gun's flash light no pool

Status: *measured*, 2026-12-20.

**Part 6 at 11:14 shows no light's pool** ("Let's Play - Parkan: Iron Strategy, Part 6",
-yNnsqudMzw), though the ground about a warbot looks orange as it is hit. The player flies *SFC-2
Comm. Center*, its target panel on *MTW-3 Warrior* at 34 m at 674.5 s, and the orange is a **red
laser's bolt**. It is a straight band, red over a yellow core as `NE_Laser_R` lies over
`NE_Laser_Y`, and it widens toward the cockpit's top edge as a beam of one width does seen from its
own gun: on the 960 × 720 game view at 673.83 s it is 80 px across 50 px under the top and 21 px at
its far end, 320 px lower, where it meets the ground short of the warbot. Over 673.93–674.03 s,
where the band crosses the warbot, the green-over-blue excess, which takes the orange and leaves the
night ground at −2 to −13, is 48 to 85 within 20 px of the band's line, about 20 at 80 px and
nothing past 160 px, and the ground about the band's far end carries none. The bolt's hit there,
`exp_l_st_las_r`, lights 1 m falling to 0.1 m. What reads as the warbot lit orange is the band laid
over it and the warbot's own orange-and-green livery. That the gun is the flyer's own red laser, its
design's small one (`e_gun_lc_03`, whose `las_l_tail_r` is 1.2 m and 0.3 m wide), is *inferred* from
the look and from the band's wide end at the cockpit. That laser's sound, `gun_las_01.wav`, is in
the audio at 670.58 and 671.81 s (NCC 0.32 and 0.30, against a 99.9th percentile of 0.13 over
660–690 s), and only faintly at 673.62 s (0.19). Nor is a clearer one in Part 6.5 (9SBZOCWv_vE): all
147 705 of its frames, read at 96 × 54 against their running median, give as their strongest orange
flashes 19:39.8–19:40.6 and 29:06.35, which turn the sky yellow too, so they are an explosion's
sprites before the eye (*inferred*).

**A gun's flash is not seen as a pool either.** In Part 6 at 48:23–48:28 the player is in *MWW-24
Warrior*, its target 246 to 265 m off, and at every shot of its cannon the near ground under the
game view goes red. The cannon is `gun_can152_fx`'s: `gun_can_03.wav` is in the audio at
2903.40 s with NCC 0.98. The red climbs for the 15 frames of each barrel's 250 ms stroke, and
the gun's green tracer leaves 8 frames in, mid-stroke. It goes from +18 to +146, with green
rising 3 for the first 50 of red, and is cut in one frame. The shots come 1.15 s apart, the
gun's 250 + 900 ms. Through the climb the ground texture's contrast stays as it was (7.3 to 8.6
in the red channel's detail, while its mean goes from 38 to 191), so what is added is added, not
multiplied. The read gives that flash's light no such thing. Its colour falls (3, 2, 0.05) →
(0.5, 0.3, 0.01) through the stroke, and its range 10 → 3 times a frame of three 0.15 m axes
(`o_gun_ma_01.cpt`) times 1.5, so 2.25 m at most.

**The red is the flash's own sprite, through the zoom** — *read*, *measured* and *seen*
(2026-12-23). The camera is [zoomed](../../30-turrets/evidence.md#the-zoom) there. The struts
of the Medium Battle Turret stand in the same unit's view until 48:18.5 and again from 48:30, and
between the two the view is 7.6 times closer and holds neither them nor the cannon's barrel.
(It is `23_m1`'s cockpit all through, strut for strut.)

- **What the flash draws.** Emitter 0 of `gun_can152_fx` is `NE_Gun02`, a sprite that faces the
  eye (mode 0), is added, and is drawn over the scene (bit 8). It grows from 6 to 9 frame units
  over the stroke, 1.35 to 2.0 m across, at full fade to the stroke's last frame. Its cell is a
  yellow star with a wide rim of red alone. The muzzle stands 6.1 to 6.3 m ahead of the eye and
  0.94 m below its line, under the zoomed view's foot, and only the rim comes up into the view.
- **openparkan draws the same red** from such a seat, the medium wheeled chassis and that turret
  with the cannon on its middle mount. In the gap between the left panel and the radar, over
  rows 500 to 520 of 540, frames 2 to 9 of the stroke add

  | frame of the stroke | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
  |---|---:|---:|---:|---:|---:|---:|---:|---:|
  | the recording, red | 67 | 73 | 81 | 89 | 95 | 100 | 103 | 107 |
  | openparkan, red | 54 | 65 | 77 | 90 | 102 | 113 | 124 | 130 |
  | the recording, green | 4 | 5 | 5 | 5 | 4 | 2 | 0 | 0 |
  | openparkan, green | 4 | 4 | 5 | 6 | 7 | 8 | 8 | 9 |

  and over rows 420 to 440 red goes from 1 to 43 and from 0 to 48. Both are cut with the
  stroke. From frame 10 on other lights are in both pictures.
- **The control** is the same flash with no zoom, 47:52.50 to 47:52.75 and from 48:30: a small
  red-rimmed star about the muzzle over the radar, no red on the ground, and openparkan's the
  same.
- **Two guns fire**, which the shots' times part: the cannon every 1.15 s in the middle, and a
  white-yellow star from the right every 1.45 s, the Medium Howitzer's 250 + 1200 ms and its
  `bb_m_02`. The satellite map covers the weapons list in each of 30 frames taken a second apart
  over 48:15–48:45.
