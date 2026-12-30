# Evidence: materials

What [materials.md](../materials.md) rests on, under the same headings. An address with no
module is in the one its sentence is about; [references.toml](../references.toml) files each
under its own. `openparkan/materials.py` reads the library.

## From a model to a texture

### Materials are per batch, not per face

**There is no per-face material field.** Stream 13 groups the index buffer into
draw batches and names a material for each.

```
uint32  flags             the batch word: 2 struck from behind, 8 a portal
uint16  material          low byte indexes the wear; high byte 0xFF or 0x00
uint16  node              0xFFFF, or on a portal the room beyond it
uint16  index count       3 x the triangles in this batch
uint16  first index       offset into stream 6
uint16  0
uint16  vertex count
uint16  first vertex
uint16  0
```

The batches tile the index buffer exactly — index counts sum to `3 × triangles`
and the offsets are contiguous — on all 435 meshes. `fr_b_bunker` has 224
batches over 39 materials and uses every one of them.

The element count comes from the stream's own NRes directory entry, which is
also what gives the 20-byte stride.

**The first dword is the batch word every face query tests, and the `+6`
halfword names a portal's room** (*read*, and *measured*). `AniMesh.dll`'s face
source hands a face's batch record back through interface `0x18` slot 3
(`0x100134d0`): its first dword as the answer's first word, which the
collision's push-out keeps as the face's batch word, and its `+6` halfword,
plus the part's first node, as the node `CBuilding::PortalDrawNotify` reads.
Over the install's **15153** batches the word carries 2 on 1477, 8 on **633**
and `0x200` on none; the 633 are `fortif.rlb`'s `DEFAULT`, `PORTAL_001` and
`PORTAL_004` batches — the doorway and portal quads a mover passes — and the
`+6` halfword is a node on exactly those, `0xFFFF` on the other 14520
([24-motion](../../24-motion/evidence/buildings.md#the-ground-inside-a-building)).

**The word a draw sees is the file's, with `0x20` alone or-ed in** (*read*, and
*measured*). Slot 3 answers a module static (`AniMesh.dll:0x100270f8`) into which it
stores the stream's dword whole (`0x10013538`) and or-s `0x20` on a portal batch
(`0x10013647`), and the stream is the archive's own bytes in a view mapped read-only
(`niOpenResFileEx(…, 4)`, `0x1000a52e`; `Ngi32.dll:0x10011c5e`), so nothing can write it.
Over the 15153 batches the word takes 14 values over nine bits — 1 on 183, 2 on 1477, 4 on
112, 8 on 633, `0x10` on 66, `0x40` on 170, `0x100` on 2953, `0x2000` on 972 and `0x4000`
on 307 — and **`0x800`, under which the shade's mesh draw would lay an effect's light on a
batch as a disc, on none**. What lights a batch is its vertices: the shipped setting sends
every lit item to the shade's own lighter and never to the device material's builder
([How a material reaches the device](#how-a-material-reaches-the-device);
[11-effects](../../11-effects/evidence/lights.md#what-a-light-does-to-a-surface)).

### The material chain

A batch names an index into the model's wear; the wear names a material; the
material names a texture:

```
mesh stream 13 batch -> .wea entry -> Material.lib MAT0 -> Textures.lib Texm
```

**15150 of the 15153 batches** of the 435 models reach a real texture that way (*measured*).
The three that do not are on `MTCHECK`, the one model in `system.rlb`, whose wear names
`GR00_01`, `GR01_01` and `GR02_01`, which `Material.lib` does not hold. Without it the
other 434 models have 15138 batches, and every one resolves.

A `MAT0` record is a **14-byte header, then the entries, then a table of
animation tracks over them** — and all 905 parse to the byte with nothing left
over:

```
+0   uint16   entry count
+2   uint16   track count      the engine refuses more than 20
+4   uint8    class            \
+5   uint8    unused            |  version-gated
+6   float32                    |
+10  uint32                    /
+14  entry[]  34 bytes each
     track[]  a uint32, a uint16 key count, then 6 bytes per key
```

The version those last four fields are gated on **is not in the record**. It
is the archive directory entry's second count field, and the parser
substitutes a default below each threshold: `0xFF` for the two bytes below
version 2, 1.0 for the float below 3, 0 for the dword below 4. Every shipped
record declares **version 6**, so all four are present and the header is 14
bytes on every one — which is what fixes where the entries start. That
default is also why `0xFF` in the class byte means *not set* rather than a
twelfth class: it is exactly what the parser writes when the record is too
old. Byte 5 is `0xFF` on all 905 and byte 4 on 376.

An entry is a **`D3DMATERIAL7` written as bytes**, and that is why it is 34
long:

```
+0   uint8[3] ambient  rgb      +3  uint8 ambient  alpha, per cent
+4   uint8[3] diffuse  rgb      +7  uint8 diffuse  alpha, over 255
+8   uint8[3] specular rgb      +11 uint8 specular alpha, over 255
+12  uint8[3] emissive rgb      +15 uint8 emissive alpha, over 255
+16  uint8    specular power
+17  int8     sub-image, -1 for the whole texture
+18  char[16] texture name
```

The parser multiplies the **ambient** alpha byte by 0.01 and the other fifteen colour and
alpha bytes by 1/255 (`World3D.dll:0x100046ba` against `0x10004628`). **Not one of the 12572
alpha bytes exceeds 100** — a test no wrong stride and no wrong header length survives. Only
the ambient alpha ever reaches the device, as the diffuse alpha
([How a material reaches the device](#how-a-material-reaches-the-device)), so the other
three scales change nothing on screen. Read by offset, every texture name an entry gives is
in `Textures.lib`: 903 of the 905 materials give at least one, and `BLACK` and `B_LIGHT`, of
one entry each, leave the name empty. Five more leave it empty on one entry of three or four
(`B_MN_01R`, `_01G`, `_01B`, `_01Y` and `R_RMW_9`). An empty name loads as handle −1
([How a material reaches the device](#how-a-material-reaches-the-device)).

The diffuse colour is not decoration: `WATER`'s texture is a neutral grey
ripple and all of the blue is in its `#4d6aff`, and lava is a dull pattern
tinted `#b41e00`. 761 materials carry a diffuse other than white. The
**ambient alpha** is the only one that ever varies — 3138 of 3143 entries are
at 100, and the exception gives it away: `FIRESTORM` runs **0, 60, 80, 90,
95, 100** across its frames, which is a fade-in.

### Texture coordinates and cells

Status: *read*, and *measured*.

**Object UVs are over 1024.** The strided expansion (`Terrain.dll:0x10038400`) reads stream
5's `uint16` pair and computes `u0 + uint16 × (du × K)` (`0x10038a01`), with `K = 1/1024`
set by the static initialiser at `0x10035070`. `AniMesh.dll` hands stream 5 over with a
stride of 4 (`0x100160cc`, from the slot filled at `0x10016035`), and its own hit query
decodes the same stream with its own 1/1024 (`0x10013d08`). The beam of
[Mission 01's buoys](#mission-01s-buoys-worked-through) shows it: its raw UVs run 0..1024 ×
0..1018, **exactly one cell** at 1/1024, and four cells wide by two tall at 1/256
(*measured*). Of the 3399 object batches whose material asks for a cell, 2626 reach no
further than 1024 (*measured*).

**The cell is a UV rewrite**, not a texture matrix. `Ngi32.dll`'s page setup (`0x1000ff60`)
keeps a rectangle per cell — record 0 the whole texture `(0, 1, 0, 1)`, record *i*+1
`(x/W, w/W, y/H, h/H)` from the `Page` table — and `SetCell`, texture slot 7 (`0x100101d0`),
picks one; `CStridedPrimitive::RenderVB` calls it at `Terrain.dll:0x100301f6`. Slot 13
(`Ngi32.dll:0x100101c0`) hands the rectangle back and the draw rewrites stage 0's
coordinates in place, `u' = u0 + u × du`, `v' = v0 + v × dv` (`0x100076d0`). The strided
path asks both stages' textures for their rectangles itself (`Terrain.dll:0x10038815`) and
applies them as it expands the streams.

## Solid, see-through or glowing

### How a material draws is in the archive directory

Nothing inside the record says how a material blends. The **directory entry**
does. Its first count field — where every other archive keeps an element
count — is a flags byte here, and it is the one `World3D.dll`'s loader
branches on: bit 1 into one field of the loaded material, bits 2 to 5 into
another, bit 0 into a local flag one record sets and bit 6 into one none does.

It takes five values, and they sort the library by how the material is drawn:

| flags | n | what it holds |
|---|---|---|
| 0 | 54 | opaque and lit. 52 of the 54 name a texture with **no alpha channel at all**; the other two, `BLACK` and `B_LIGHT`, name no texture |
| 2 | 417 | the ordinary lit skin — **3140 of the 3295** references from a model's wear land here, and 261 carry a specular colour |
| 4 | 219 | see-through: smoke, dust and most of the sky. 175 of the 219 carry a black diffuse, so they draw unlit |
| 5 | 1 | `ENV_STARS`, which is 4 with bit 0 as well |
| 8 | 214 | **additive** |

The additive reading is the firmest, and it comes from four directions at
once. **44 of the 46 materials the artists themselves named `*_add`** carry
flags 8, and so does every `JET*`, `SHOOT*`, `LASER_*` and `SPLASH*`. **210 of
the 214** carry a black diffuse, so the scene light never reaches them — which
is what you want for a glow. **Not one** carries a specular colour, against
261 of the 417 flags-2 skins. And the population is right: the materials an
effect's emitters name are **2519 at flags 8 and 980 at flags 4** — the
additive glows and the smoke — against 24 ordinary skins.

Who names what agrees everywhere else too. The terrain's layer tables are 196
at flags 0 against 74 elsewhere; the install's 439 model wears make 3295 references,
3140 at flags 2, with the 140 at flags 4 being bunker portals and instrument glass,
the 10 at flags 8 being `PI_LIGHT`, `PI_TELE` and the bridge glows, and 5 at flags 0
(three names more, `MTCHECK`'s, are in no library); `sky.wea`'s slots are 4, 5
and 8 and never 0 or 2.

The word *additive* is the engine's as well as the data's, with every link from
a binary:

| where | what |
|---|---|
| `World3D.dll:0x10004415` | `material[0x168] = (flags >> 2) & 0xF` |
| the manager's index 3 | returns `&material[0x164]`, so that field is the block's `+4` |
| `Terrain.dll:0x10028907` | uses the block's `+4` to index a five-entry table |
| `CShade::InitAlphaBlendModeTranslateTable`, `0x10046a60` | fills it with mode ids `0, 4, 2, 3, 5`, falling back to the last supported mode where the device refuses one |
| `Ngi32.dll:0x100346e0` | six 40-byte records of `{D3D render state, value}` — the modes |

Decoding the table gives the blend functions themselves:

| mode | SRCBLEND | DESTBLEND | alpha test |
|---|---|---|---|
| 0 | `ONE` | `ZERO` | off |
| 1 | `SRCALPHA` | `ZERO` | on |
| **2** | **`SRCALPHA`** | **`ONE`** | on |
| 3 | `ZERO` | `SRCCOLOR` | on |
| **4** | **`SRCALPHA`** | **`INVSRCALPHA`** | on |
| 5 | `DESTCOLOR` | `SRCCOLOR` | on |

So the flags byte resolves to exactly what the data said: **0 and 2 reach mode
0** and do not blend at all, **4 and 5 reach mode 4** and blend on alpha, and
**8 reaches mode 2 — `SRCALPHA/ONE`, which is additive.** The engine's own
name for mode 0 is in its assertion text: `BLEND_DISABLE`.

One thing the data could not have told us: **every mode but 0 turns alpha
testing on**, with `ALPHAFUNC = GREATEREQUAL`. The engine alpha-tests whenever
it blends, and never when it does not. `Material.blend_function` returns the
triple.

**No material reaches mode 1.** The table holds 0, 4, 2, 3 and 5, and a mode the device
refuses takes the last one before it that the device does take, or 0
(`0x10046ad6`–`0x10046b2c`), so `SRCALPHA`/`ZERO` is in no material's reach on any device.

**An effect sprite takes its material's mode as it is** — *read*. `CShade::RenderEffect`
translates the entry's index through the same table into its phase block's `+0x5c`
(`Terrain.dll:0x10028907`, the table at the shade's `+0xbfc`), the item builder copies the
block whole to the item's `+0x70` (`0x10028287`), and the item's render hands its `+0xcc` to
the render device's slot 6 (`0x100302d0`–`0x100302de`), `Ngi32.dll:0x10008680`, which sets the
record's five states. Nothing between overrides it. **Mode 0's record is `ONE`, `ZERO`,
`ALPHAFUNC` `ALWAYS`, `ALPHATESTENABLE` 0 and `ALPHABLENDENABLE` 0**: a sprite in it writes its
whole quad, the texels of alpha 0 too, and its alpha — where an effect's fade lands
([11-effects](../../11-effects/evidence/sprites.md#how-an-effect-sprite-is-coloured)) — reaches
nothing, so **an opaque sprite's fade does not show**; it is there at full strength until the
fade is exactly 0, which draws nothing (`0x1002887e`).

*Measured*, over the 3577 material references of the 923 effects: **no sprite** names a
material of mode 0 or 1 — the 3442 references of blocks of types 3, 4, 5, 7, 8 and 9 are 2519
at mode 2 and 923 at mode 4 — and **the only effect draws in mode 0 are type-10 lumps**, 78
blocks of 78 explosions (`exp_b_be`, `exp_Hgr_bul`, `exp_m_st_las_r`, …) on five materials,
`L00`, `L22` and `NE_Gibs_Ice` at flags 0, `NE_Gibs_Stn` and `R_RL_06` at flags 2. A lump
does not go through `RenderEffect` and does not keep its material's mode at all: its draw
writes **0** into the block it hands the shade's slot 16 (`Effect.dll:0x1000bdd5`, the block at
the particle's `+0x16c`, which nothing else in the module writes), so all 160 blocks draw
opaque — the 57 on `NE_Gibs_Aln` and `NE_Gibs_Anm`, which say 4 over textures whose alpha is
under 255 on 93% of their texels, and the 25 that name none among them. A lump reads no fade
either ([11-effects](../../11-effects/evidence/particles.md#type-10-is-a-lump-of-geometry)),
so the two agree: a stone is solid until its window shuts.

**The engine** draws a sprite of mode 0 opaque with no alpha test and one of mode 1
`SRCALPHA`/`ZERO`, drops a texel of alpha 0 in every mode but 0, and draws every lump in
mode 0 (`parkan_render::sprites`, `parkan_world::fx::LUMP_BLEND_MODE`).

This is the field a renderer needs; the record's own
[class byte](#the-class-byte-is-the-grounds-surface-id) at +4 is not.

### Two signals, and both are used

The flags byte says how a material **composites**; the texture says what its
alpha **means**. They are not the same question, and a renderer needs both.

241 of the 393 textures carry an alpha channel and on most of them it is a
gloss map over solid machinery — alpha-testing that punches holes through a
building, which is why the reader drops the channel by default. The flags byte
is what says when not to. Of the 219 see-through materials, **166 name a
graded alpha** and 32 name a silhouette; of the 417 ordinary skins, only 4 are
silhouettes. So:

- **additive** (flags 8) blends additively whatever the alpha's shape — an
  explosion or a shield is a glow;
- **see-through** (flags 4) blends when the alpha is graded, but takes the
  alpha *test* when it is a silhouette. Those 32 are the foliage — `FTREE1`,
  `HTREE1`, `GRASS`, `ELKA` — and a tree wants a hard edge and a depth write,
  not sorting;
- everything else keeps the old cutout heuristic, and its alpha never leaves
  the reader.

### What a blended batch writes, and the alpha test's reference

Status: *read*.

The six mode records set five states each, `SRCBLEND`, `DESTBLEND`,
`ALPHAFUNC`, `ALPHATESTENABLE` and `ALPHABLENDENABLE` (render states `0x13`,
`0x14`, `0x19`, `0xf`, `0x1b`), through `Ngi32.dll`'s cached setter
(`0x10008680`, the cache at `+0x11c + state × 4`). None of them touches the
depth states or the reference, so those come from elsewhere:

- **The reference is 1.** `Ngi32.dll`'s device reset (`0x10006be0`) writes
  `ALPHAREF` (`+0x17c`) 1, `ALPHAFUNC` 7 (`GREATEREQUAL`), `ZENABLE` 1 and
  culling off into the cache, then pushes every state that differs to the
  device (`0x10006c52`). Its constructor set `ZWRITEENABLE` (`+0x154`) 1 as
  well, and `ALPHAREF` again (`0x100060de`, `0x1000611a`, `ebx` 1 from
  `0x10005e45`), so the cache entry's two writers agree. The six mode records
  are 30 `{state, value}` pairs over five states, and **neither `ALPHAREF`
  (24) nor `ZWRITEENABLE` (14) is among them** (*measured*), so **a blended
  draw drops exactly the texels whose alpha is 0** and keeps every other.
- **The depth states belong to the draw item.** `CShade`'s mesh draw gives each
  batch's item `ZENABLE` at `+0x12c` and `ZWRITEENABLE` at `+0x12d`
  (`Terrain.dll:0x10045b1e`): 1 and 1; 1 and **0** when the item is filed under
  layer 5; and 0 and 0 under the cockpit's mode 2. The primitive's render
  (`0x100302e1`) hands the two bytes to render states 7 and `0xe` before it
  draws, and a layer's render puts back the values it saved (`0x1003dc59`).
- **Layer 5 is translucency, not the blend mode.** A batch is filed
  see-through (`0x1004552a`) when its phase's ambient alpha is below 1.0
  (`0x10045567`), or its batch word carries 8 or `0x100`; the blend mode does
  not enter. A see-through item goes to layer 5 of the queue's second list
  (`0x10032f3c`, `+0x1c`), everything else to its layer of the first (`+0x14`),
  and the queue renders one list per call (`0x10032c60`).

*Measured*: the ambient alpha is below 1.0 on one material of 905, `FIRESTORM` (its
fade-in), and every foliage material — `FTREE1`, `HTREE1`, `GRASS`, `ELKA`, `TF2` — carries
1.0. So **by its material a tree's leaves are an ordinary item: they blend
`SRCALPHA/INVSRCALPHA`, drop their alpha-0 texels and write depth**, and a leaf drawn first
hides the leaves behind it where its texels are not clear. **The palm's are not ordinary all
the same**: the test's other arm is the batch word, and all 704 `TF2` batches carry `0x100`,
as every batch of 46 materials does, so a palm's leaves are filed see-through in layer 5,
write no depth, and lie over one another by the layer's far-to-near order
([11-effects](../../11-effects/evidence/sprites.md#effect-sprites-are-drawn-far-to-near)).
`TF2`, the palm's texture, has an alpha of 0 on 30,413 of its 65,536 texels and 255 on
21,113; `FTREE1` and `HTREE1` are 4-bit, 0 on 38% and 50%.

**The batch word the draw tests is the batch record's own first dword** (*read*), the
one the push-out reads ([Materials are per batch](#materials-are-per-batch-not-per-face)):
the draw asks the mesh's slot 3 for the batch record and takes its first dword
(`Terrain.dll:0x1004501e`–`0x1004502d`), whose 8 sends the batch to the portal fade
([24-motion](../../24-motion/evidence/rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)).
It carries 8 on 633 batches and `0x100` on 2953. So the 2953 batches carrying either —
every one of the 633 carries `0x100` as well, and 1430 more are two-sided `0x102` ones —
are the ones tested.

**A layer's sort type decides the order of its items** (*read*). `CreatePrimLayer`
(`Terrain.dll:0x10031760`) takes a type from 0 to 5, and the types are the descriptors'
([10-sky](../../10-sky/evidence/dome.md#a-pass-carries-its-own-near-plane-far-plane-and-depth-range)).

- **Type 3**, `CCamDistSortLayerVB`, whose render is `0x1003e1d0`, draws far to near. Group
  1's layers 6 and 7 are of it, and every effect sprite is filed in layer 6.
- **Type 1**, the see-through surfaces' layer 5, draws far to near as type 3 does, by each
  item's first vertex.
- **Types 2 and 5** draw as filed, and type 0 by shared vertex buffer.

See [11-effects](../../11-effects/evidence/sprites.md#effect-sprites-are-drawn-far-to-near).

## Colour and light

### How a material reaches the device

Status: *read*, and *measured*.

A batch's texture coordinates are under
[Texture coordinates and cells](#texture-coordinates-and-cells), and how a track picks and
blends its entries is under [Playing a track](#playing-a-track).

**Loading** (`World3D.dll:0x100045f7`..`0x100049b7`). The 34-byte file entry
becomes a 76-byte `D3DMATERIAL7` plus two fields:

| file | loaded | scale |
|---|---|---|
| +0..+2 ambient rgb | +0x10..+0x18 | ÷255 |
| +3 ambient alpha | +0x1c | ×0.01 |
| +4..+6 diffuse rgb, +7 alpha | +0x00..+0x0c | ÷255 |
| +8..+11 specular | +0x20..+0x2c | ÷255 |
| +12..+15 emissive | +0x30..+0x3c | ÷255 |
| +16 power | +0x40 | int |
| name | +0x44 | texture handle (`0x10004b10`); −1 when the name is empty |
| +17 cell | +0x48 | int8; −1 when the name is empty |

A track's word splits at `0x100049ff` into **mode = word & 7** and **lerp mask
= word >> 3**; each key keeps its entry as a dword and its time as the
`uint16`. Across the 962 tracks the modes are 821 × 0, 96 × 1, 44 × 2 and
1 × 3, and the masks 848 × 0, 106 × 1, 3 × 3, 3 × 7, 1 × 17 and 1 × 2
(*measured*).

**The device material** is built per draw item (`Terrain.dll:0x10030819`,
under `CStridedPrimitive::RenderVB` at `0x1002ff27`) from the phase the mesh
draw copied to the item's `+0x70` (`0x10029aa0`):

```
diffuse.rgb  = entry diffuse          diffuse.a  = entry AMBIENT alpha
ambient      = 0, 0, 0, 1
specular.rgb = entry specular         specular.a = 1
emissive.rgb = scene colour + entry AMBIENT rgb
power        = 1 << entry power
```

The scene colour is the sky's property 16
([10-sky](../../10-sky/evidence/colour-and-fog.md#the-scene-colour-is-a-floor-under-every-lit-vertex)).
**The entry's own emissive is never read** — the `+0x14..+0x1c` of the item block is the
ambient colour. (It is the exporter's lamp colour, and reaches a unit in the room through
[stream 20](meshes.md#stream-20-is-a-buildings-glowing-faces-as-lights).) No module sets
`D3DRS_AMBIENT` (no `push 0x8b` in `Terrain.dll`, `Ngi32.dll` or `AniMesh.dll`), so the
material's ambient term multiplies zero anyway: **the ambient colour of a material is its
self-light.** Lighting itself is `D3DRS_LIGHTING = (draw flags >> 4) & 1`
(`Ngi32.dll:0x10007630`); a mesh batch draws with flags `0x404`, plus `0x10` when its
record's `[+0x20]+0x10` is 0 (`Terrain.dll:0x100455e4`). Flag 4 turns culling off
(`Ngi32.dll:0x10007662`), so every mesh batch is two-sided. A batch whose ambient alpha is
below 1 is queued as translucent (`Terrain.dll:0x10045567`).

So for a lit batch, with the texture stage modulating:

```
rgb   = texture.rgb × clamp(scene + ambient + Σ lights × diffuse + specular)
alpha = texture.a × ambient alpha
```

**That is the device material, and the shipped game never builds it.** The
routine has one caller, behind the setting `UseDXLighting`, which is compiled
0 and written by nothing; with it 0 the shade lights each vertex itself and
hands the device two vertex colours instead. What a batch then shows is

```
lit   = max(ambient + Σ lights × diffuse, scene colour)        kneed past 1
rgb   = texture.rgb × min(lit, 1) + specular, the lights' highlights and what lit has over 1
```

— the scene colour a **floor** under the lit colour and not a term of it, and
the whole of it on stored values, fogged by the specular's alpha
([10-sky](../../10-sky/evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).

The blend mode only says what is done with it: flags 0 and 2 write it
(`ONE/ZERO`), 4 and 5 blend it over (`SRCALPHA/INVSRCALPHA`, alpha-tested),
8 adds it (`SRCALPHA/ONE`, alpha-tested). A black diffuse carrying an ambient
colour is the unlit glow, and it is common: 210 at flags 8, 171 at 4, 112 at
2 and 1 at 5 (*measured*).

## Moving textures

### The second count is animation tracks, not layers

The second `uint16` counts **animation tracks**, not texture layers. The engine caps it
at 20 with the message *"Too many animations for material."*, and each track is a flags
word, a key count, and one 6-byte key per keyframe: the entry to show, when to show it,
and a word that is zero on all 3147 shipped keys. Playing a track walks its
keys and interpolates the two entries that bracket the clock — which is why
an entry is a whole `D3DMATERIAL7` and not just a name.

`WATER_M` is one track of ten keys 200 apart, and `WATER_BOT` is **two tracks of
one key each**. 860 materials have a single track, 43 have two and two have eight.

Every one of the 102 tracks across the 45 materials that have more than one
holds a **single key, and track *i* names entry *i***. So the extra tracks are
not later frames — they are alternative renderings of the same surface, and
the caller picks one:

- the **43** two-track materials are the ground, and track 1 is the `M` twin
  the landscape lays over the base as a second texture stage, the base being
  another material's — see
  [03-terrain](../../03-terrain/evidence/drawing.md#who-asks-for-track-1);
- the **two** eight-track ones, `B_LBL_01` and `R_LBL_01`, are the clans' signs: each names
  cells 0, 6, 5, 4, 3, 2, 1 and 7 of the one sheet `PG27` on its tracks 0 to 7. They are one
  sheet and not a blue and a red one: both name `PG27.0`, and they differ in their diffuse,
  `#cdcdcd` against `#e6e6e6`, and their specular, `#0a0a0a` against `#818181`. `B_` is on
  buildings and `R_` on robots
  ([camouflage](camouflage.md#who-picks-an-object-meshs-material-track)).

### Playing a track

Status: *read*, and *measured*.

The material manager (`World3D.dll`) has two fetches:

- **slot 3** (`0x100031f0`) takes the world clock in milliseconds
  (`[0x10032a38]`, the low dword of `0x10029c88`) less the material's start
  stamp (its list record `+4`, set by slot 4 at `0x10003ae0` and by the wear's
  load, [below](#the-start-stamp-is-the-objects-load)). The period is
  the **last key's time**, and the mode picks through the table at
  `0x10003668`: **0 loops** (time mod period), **1 ping-pongs**, **2 plays
  once** and holds the last key, **3 jumps** to `rand() % period`;
- **slot 5** (`0x10003680`), which its own panic names `GetMaterialPhase`
  (`0x10023610`), takes a fraction instead: outside 0..1 it becomes
  0.5, and the time is last-key-time × fraction, cut to whole milliseconds
  toward 0 (`0x10003748`–`0x10003753`, the CRT's `ftol`). It reads neither the
  start stamp nor the track's mode: no jump table, so a fraction plays a
  mode-2 track as it plays a loop.

Either way the brackets are the same (`0x10003758`): the key *i* is the
largest with `key[i-1].time <= t < key[i].time`, and *i* = 0 when none is. The
material shown is `lerp(key[i].entry, key[i+1 mod n].entry, f)` with
`f = (t - key[i-1].time) / (key[i].time - key[i-1].time)` and
`key[-1].time = 0`. So **a key's time is when its interval ends**, and the
next key's entry has arrived by then: the loop is continuous, and it wraps
back to key 0's entry at the period. A single-key track shows its entry as is.

The lerp (`0x10003030`) is per mask bit — **1 ambient rgb, 2 diffuse rgb, 4
specular rgb, 8 emissive rgb, 0x10 ambient alpha** — and every other field,
the power, the **texture and the cell**, comes from `key[i].entry` unchanged.
The texture and cell therefore **step**; only colours glide.

**An effect sprite takes its key's cell the same way** — *read*.
`GetMaterialPhase` fills one static block, `World3D.dll:0x1013eab0`, and hands it back:
the lerped `D3DMATERIAL7` from `+4`, then at `+0x48` the texture key *i*'s entry
names, looked up from its handle (`0x1000393a`), and at `+0x4c` that entry's
cell (`0x10003952`–`0x10003960`; a one-key track's at `0x10003a32`–`0x10003a5f`).
`CShade::RenderEffect` builds the item's material from the block with the
routine the mesh draw uses (`Terrain.dll:0x100288e1`, `0x10029aa0`): the texture
to its `+0x48` and the cell to its `+0x50`, which the item builder copies on to
the item's `+0xb8` and `+0xc0` (`0x1002828f`, 32 dwords from `+0x70`). And
`RenderVB` sets the item's `+0xc0` on its stage-0 texture, `SetCell`, for every
item that has one (`0x100301c8`–`0x100301f6`), past the vertex path an unlit
item takes (`0x10030104`): an effect's flags 4 as a mesh batch's. So a sprite shows key *i*'s
cell whole, and of the colours the lerp glided, the ambient — the only one its
draw reads
([11-effects](../../11-effects/evidence/sprites.md#how-an-effect-sprite-is-coloured)).

### The start stamp is the object's load

Status: *read*, and *measured*.

**The manager's slots** sit in the vtable its one constructor installs,
`0x100209e4` (`LoadMatManager`, `World3D.dll:0x10002abd`): 0 its
`QueryInterface`, which answers 0xd and asks its owner first (`0x10002ce0`), 1
`Release`, 3 the clock fetch, **4 the stamp** (`0x10003ae0`), 5
`GetMaterialPhase`, **6 the wear loader** (`0x10003b10`) and 9 the class
block (`0x10003ab0`). A material handle is a list index over 16 and a record
index; a list record is 8 bytes, the material at `+0` and the stamp at `+4`.

**Two writers, and one of them never runs.**
- **The wear loader stamps every entry as it reads it**: the record's `+4` is
  the game clock at that moment (`0x10003dca`–`0x10003dcf`). `LoadMatManager`
  makes a new manager for each caller and loads that caller's wear into it
  (`0x10002b0b`), so each object has a list of its own: `LoadAgent`'s load
  calls it for every object it makes (`AniMesh.dll:0x1000329a`, kept at the
  agent's `+0x14c`), and `Terrain.dll` three times, for the landscape
  (`0x100171e1`, `+0x7be0`), `CShade`'s own (`0x100420d3`, `+0xc14`) and the
  atmosphere's (`0x1006f080`, `+0x178`). A building's mesh asks its agent for
  0xd and gets the agent's.
- **Slot 4 sets one record's stamp to the clock now, and nothing calls it.**
  Its address is held once in the image, at `0x100209f4` (the relocations), so
  any caller is an indirect call at `+0x10`. Of the install's 1074, the 85
  that push two words since the call before — slot 4's arity, the manager and
  a handle — were read one by one, and so was every one in `World3D.dll` (32),
  `AniMesh.dll` (28) and `Effect.dll` (16): none is on a manager. The fields
  a manager is kept in are no receiver at `+0x10` either, and the two
  functions in `Control.dll` that ask an object for 0xd call slot 9 on it and
  nothing else (`0x100114fd`, `0x1001aaf5`). The control is the same searches
  for slots 3 and 5: by arity they find `CShade`'s `0x100444fe` and
  `0x10045521` (slot 3) and `0x100454e6` (slot 5), and by field the same three
  on `+0xcb8` and `CShade`'s own manager at `0x10046917`. The arity search
  misses a call whose function saved registers just before it — `Effect.dll`'s
  slot-5 call at `0x10009995` pushes eight — which is why those three modules
  were read whole; `Terrain.dll`'s 108 were each listed with their receiver
  and pushes, which in that unoptimised module are the arguments alone.

So **an object's tracks run from when its wear was loaded**: a placed object's
from its share of the mission's load, and one made in play from the moment it
was made. The game clock is `timeGetTime` plus a base (written at
`0x1000727c` and `0x10007507`) less the time spent paused
(`0x10006c11`–`0x10006c44`; `PauseGameTime` and `ResumeGameTime`,
`0x10005160` and `0x10005190`, keep the paused total), so a stamp is in the
same milliseconds as every fetch. An effect never sees one: its sprites go through slot 5
([11-effects](../../11-effects/evidence/particles.md#a-phase-is-where-its-materials-animation-stands)).

**What a stamp can change** (*measured*): a phase, and no more. The 439 wears
in the install's archives name 373 materials, and 73 of them have a track 0 of
more than one key: **66 loop and 7 ping-pong; none plays once and none
jumps**, so no shipped mesh material has a start to be seen. Their periods run
from 100 ms (4) and 200 ms (31) to 14.1 s (`INH_FACE01`, `VINFOPN`, `MHHEAD2`
and `NH_FACE01`, ten keys each). Two objects that load apart show the same loop
out of step by the gap. **The engine** starts every model's track at the world clock's 0
instead ([STAND-INS.md](../../../engine/STAND-INS.md)), so its copies of a loop keep step.

**Mode 3's `rand()`** is `World3D.dll`'s own copy of the C runtime's
(`0x1001749f`: × 214013 + 2531011, bits 16–30). Its state at `0x10026c60` is 1
in the file and is touched by nothing but `rand()` itself — its two
relocated references are in the instructions at `0x1001749f` and `0x100174af` —
so the sequence is the runtime's from seed 1, which slot 3 draws on afresh at every fetch of a mode-3
material and stores as the stamp (`0x1000328d`–`0x100032a2`), and which one
other caller shares (`0x10006e45`). **No shipped material is drawn in mode
3**: `DEFL_G`, the one track that is, is named in the install by
`Material.lib` alone, where the same search finds `HLP_RAY_R` in `static.rlb`
too (*measured*).

### Mission 01's buoys, worked through

Status: *read*, and *measured*.

Mission 01's objective buoys (`s_tree_29`) show the whole way from file to screen: the
beam is `HLP_RAY_R` (16 batches), the lamp `HLP_LAMP_R` (2) and the base ring
`HLP_PLACE_R` (6), from the model's wear (*measured*).

**The beam.** `HLP_RAY_R` is flags 4 (blended), texture `SUN4.0` — 256 × 256 ARGB4444 whose
cells 0 to 2 are the 64 × 128 strips at (0,0), (64,0) and (0,128) — with a black diffuse,
ambient alpha 1 and ambient `#dc1414`, `#f00019` and `#ffb97d` on cells 0, 1 and 2. Its one
track is mode 0, mask 1, keys (entry 0, 50), (1, 100), (2, 150), (1, 200) (*measured*). So
over a 200 ms loop the cell steps 0, 1, 2, 1 every 50 ms while the ambient glides 0 → 1 → 2
→ 1 → 0, and the beam draws `SUN4.0 strip × max(ambient, scene colour)`, blended on the strip's
own alpha: no light reaches a black diffuse, so what is left is the larger of the ambient and
the scene colour, and at Mission 01's 40/255 grey that is (0.86, 0.16, 0.16), (0.94, 0.16, 0.16)
and (1.0, 0.73, 0.49) — **a translucent red, flickering towards a pale orange**, one strip per
face.

**The lamp and the ring.** `HLP_LAMP_R` (flags 2, `S12N2.0`, whole texture) and `HLP_PLACE_R`
(flags 2, `COMP_2.0`, whole texture) are the same track over ambients
`#dc0000` → `#ff3c19` → `#ffa587` and `#dc0000` → `#f08c19` → `#ffb97d`: opaque
surfaces that glow red and pulse five times a second (*derived*).

## Baked lighting

`lightmap.lib` is 25 `Texm` pages named after buildings, 128 or 256 pixels
square, RGB565. A `.wea` names one in a second keyword section:

```
39
0 B_PG4
...
38 R_NP13

LIGHTMAPS
1
0 fr_l_bunker_00.0
```

and **mesh stream 18 is the UV set that addresses it**. The correlation is
total: of the 435 object meshes, 21 carry both a `LIGHTMAPS` section and
stream 18, and **none carries one without the other**.

The UVs are `uint16` over **1024**, as stream 5's are
([Texture coordinates and cells](#texture-coordinates-and-cells)), and since they address
one atlas page they never leave 0..1. Every one of the 21 tops out at exactly
`round((1 - 0.5 / width) * 1024)` for the width of its own page -- 1022 for a 256-pixel
lightmap, 1020 for a 128 -- which is the half-texel inset an atlas is authored with, and
which pins the divisor and the pairing at the same time.

The pages are not soft grey shading: they are dense mosaics of per-triangle
patches in saturated greens, oranges and purples, which is what a building
lit from inside by coloured lamps bakes down to.

### The batch material's high byte marks the lit batches

A draw batch's material word carries the material index in its low byte and
either `0x00` or `0xFF` in its high byte -- 972 batches against 14181. It says
whether the batch takes the model's lightmap:

- the **21** meshes with a `0x00` batch are exactly the 21 with a lightmap;
- every vertex a `0x00` batch reaches carries a non-zero lightmap UV,
  **51324 of 51324**, against 1268 of 85347 under `0xFF`.

So a building's lit surfaces and its unlit ones are separate batches, and a
renderer binds the lightmap per batch rather than per model.

### How a lightmapped batch is drawn

Status: *read*, and *measured*.

**The lightmap replaces the scene's light on a lit batch.** `CShade`'s mesh
draw (`Terrain.dll`, the batch loop from `0x10044fcf`) takes each batch record
the mesh hands it (`+0xcb0` slot 3). Bit `0x2000` of the record's flags word
marks a lit batch (`0x10045098`), and for one the draw also expands the UV set
at stream-table `+0x28` (`0x10045963`). That is stream 18: `AniMesh.dll` puts
stream 18 there with a stride of 4 (`0x10016135`), next to stream 5 at `+0x20`.
Once the draw item is built, it asks the mesh's material manager for the
lightmap's texture and hands it to `0x1002c1a0` (`0x10045d64`–`0x10045d97`).

- **The texture.** The call is manager slot 8 (vtable `0x100209e4` + 0x20,
  `World3D.dll:0x100031a0`). It takes the record's `+8` as a key: the wear's
  index in the high word and a lightmap's index in its `LIGHTMAPS` list in the
  low word. It returns that lightmap's texture handle. The wear loader filled
  the list from the section's names (`0x10003e1c`), each loaded through
  `0x10004cb0` from `lightmap.lib` like any texture (`0x10003f24`). *Measured:*
  all 21 `LIGHTMAPS` sections hold exactly one page, so every lit batch takes
  index 0. That index 0 is the material word's high byte, with `0xFF` for
  none, is *derived*; the writer of the flag was not traced.
- **The material is rewritten** (`0x1002c1a0`, before anything else, on the
  draw item's copy of the entry): the diffuse rgb becomes the self-light rgb,
  the diffuse rgb becomes 0, and the power word becomes 0. The shade then lights the item
  as it does any other
  ([10-sky](../../10-sky/evidence/colour-and-fog.md#what-the-shade-writes-on-a-vertex)):
  - with a black diffuse and no power it does not go through the lights at all
    (`0x1004e99f`), so neither a light nor a highlight reaches the batch;
  - each vertex is the larger of the entry's **diffuse**, now its self-light, and the scene
    colour, and nothing of that is over 1 to spill into the specular;
  - its alpha is still the entry's ambient alpha.

  (The device material, which only `UseDXLighting` would build, would add the scene colour to
  the diffuse instead.)
- **Where the device can combine two textures in one pass**, which is where
  `IsPhaseSupported(3)` answered yes into `CShade+0x1918` (`0x100411d2`), the
  same item gets:
  - the lightmap as its **second texture** (`+0xbc`);
  - the whole page as its second cell (`+0xc4` = −1);
  - render phase **3** (`0x1002c219`);
  - blend mode `+0xbf4`, which is the translate table's entry 0, mode 0 `ONE/ZERO` (`0x100411f2`).

  Phase 3 (`Ngi32.dll`'s phase table, record 4) is:
  - stage 0 `MODULATE(TEXTURE, DIFFUSE)`, alpha `SELECTARG2`;
  - stage 1 `MODULATE(TEXTURE, CURRENT)`, alpha `SELECTARG2`;
  - no alpha test.
- **Otherwise** a second item draws the lightmap over the first, unlit
  (flags `0x404`, `0x1002c353`):
  - its only texture is the page, on stream 18's UVs;
  - its vertex colour is the constant `0xffffffff`;
  - its phase is `CShade+0x1920`: 7, `MODULATE(TEXTURE, DIFFUSE)`, where the device has it,
    else 1 (`0x1004112e`);
  - its blend is the table's entry 3, mode 3, `ZERO/SRCCOLOR`, which multiplies what is
    already drawn.

  The first item keeps its own phase and blend. The colour comes out the same
  (*derived*).

So, on the one-pass path:

```
rgb   = texture.rgb × lightmap.rgb × max(material diffuse, scene colour)
alpha = material ambient alpha            (the texture's alpha is not used)
```

drawn opaque, with no alpha test, fogged like any batch (nothing on this path
touches the fog state, [10-sky](../../10-sky/)). The page is `RGB565` decoded
as any texture: each channel 0..1, so white leaves a surface as its texture
has it and the rest darken and tint it. There is no ×2.

*Measured* over the 21 lightmapped meshes of `fortif.rlb`:
- **What the rule covers.** All 972 lit batches use flags-2 materials, the
  ordinary lit skin ([How a material draws](#how-a-material-draws-is-in-the-archive-directory)),
  so the opaque blend changes nothing any of them had.
- **Their diffuse** is `#ffffff` on 518 and `#cdcdcd` on 361 of the 972. A
  white one is the larger whatever the scene colour, so it shows
  texture × lightmap at full strength, day or night.
- **The other batches.** The same buildings' 4,469 unlit batches (3,390 at flags 2, 1,079 at
  flags 4) draw as any model does
  ([How a material reaches the device](#how-a-material-reaches-the-device)). The sun's
  lights reach them indoors as out. Nothing on this path tests where the camera is; that
  nothing else darkens an inside is a search, not a proof.
- **`fr_b_plant_00.0`**, the Large Factory's page, is 256 × 256. A third of
  its texels have a channel at 250 or more, its median brightness is 115 and
  its mean is (129, 121, 93): saturated green, orange and purple patches over
  white.

*Seen*, on *The Constructor*'s recording (95–108 s): the factory's inside is
dark grey metal under green lamps and lavender walls, as a surface
modulated by those patches is.

**The phase-6 path never takes a lit batch.** It draws two UV sets over one
image, and needs `CShade`'s setting 25 (`+0xcc8`) and a device with phase 6.
The draw takes it only when the lightmap flag is clear (`0x1004569e`). Setting 25 is
`UseEmbossBump`, which `Iron_3D.ini` ships off
([10-sky](../../10-sky/evidence/colour-and-fog.md#the-render-settings)).

**For an engine:**
1. Load each wear's `LIGHTMAPS` pages. Keep stream 18's UVs, over 1024.
2. For a batch whose material word's high byte is `0x00`, draw with the
   lightmap as a second texture on those UVs, and shade the vertex as the larger, channel by
   channel, of the material's diffuse and the scene colour; no light and no highlight
   applies. Multiply the texture, the lightmap and that
   colour; alpha is the material's ambient alpha. Draw it opaque and fogged.
3. Draw every other batch of the building as any model's.

### The pod's green glass is no lightmap

The pod's green glass is not a lightmap either. The pod's nodes 24 and 25
(`i16`, `i17`) draw 22 batches of `B_COMP_3G`:
- flags 4, blended `SRCALPHA/INVSRCALPHA`;
- a black diffuse, so unlit, over an ambient `#71ff71`;
- the texture `SUN4.0`.

It is a translucent green shell, and from inside it tints everything behind it.

## What kind of ground it is

### The class byte is the ground's surface id

The record's byte 4 sorts the library into eleven groups — the ground in 0 to
4, object skins in 5, foliage in 6, water in 7, and three smaller families in
8, 9 and 10, with `0xFF` on the other 376 meaning *not set* rather than a
twelfth group. It has the shape of a shader id, and it is not one: it is **the
surface id a unit reads from the ground it stands on**.

A loaded material is a 368-byte record in a global array in `World3D.dll`, and
the class byte lands at its `+0x154`:

```
+0x000  a flag, initialised to -1      +0x154  the record's class byte
+0x008  entry count                    +0x158  the record's byte 5
+0x00c  entries, 76 bytes each         +0x15c  the record's float, 1.0
+0x010  track count                    +0x160  the record's dword
+0x014  the tracks                     +0x164  the block index 3 hands out
```

An entry is 76 bytes because a `D3DMATERIAL7` is 68, plus the texture and the
cell — which is the same shape the file's 34-byte entry carries, written for
the API rather than for disk.

Three instructions in the whole of `World3D.dll` name the class field's
address: two loader stores, and one accessor that computes
`&material[id].class` and returns it. That accessor is **slot 9 of the
material manager's eleven-slot vtable**, a two-argument call, and
**`Control.dll` calls it** — in the ground contact (`0x1001aaf5`) and again
where a node's damage stage plays its explosion (`0x100114fd`). Each time it
asks the object that owns a face for interface 0xd — the terrain answers with
its manager field `+0x7be0` (`Terrain.dll:0x1001a25a`) — and passes the face's
material id. It takes the class, the float (a speed factor, 1.0 on every
material) and the dword (hit points lost per second: 10000 on the two liquid
beds, 1000 on two damaged bases); see
[24-motion](../../24-motion/evidence/ground.md).

So a *renderer* that ignores the class byte loses nothing measurable — the simulation does
not — because the only distinction it draws that a renderer would act on is which materials
carry the ground's second track, and **all 43 of those have a class below 5**. The only other
materials with more than one track are the two clan signs, of class 5 with eight, and none of
class 6 or more has a second. So the track count says it already.
