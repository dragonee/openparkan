# Evidence: the cockpit

What [cockpit.md](../cockpit.md) rests on, under the same headings. Addresses with no module are
`iron3d.dll`'s, or the module's named just before it.

*Seen*, on this page, marks what a gameplay recording of Mission 01 shows (960 × 720, so 1.5 × the
HUD's space), unless another is named. `openparkan verify` cannot re-derive it.

## Everything is drawn on a 640 × 480 screen

Status: *read*.

**The builder** (`iron3d.dll:0x100433a0`) makes the cockpit's widgets. Their
draw methods run each frame from `0x10043b20`; `0x10043c70` files a widget by
its id.

| HUD field | built by | size | id | what it is |
|---|---|---|---|---|
| `+0x14` | `0x10042d10` | 0x1b0 | 8 | the reticle: page9's circle (77, 0) 64 × 64, corner arc (54, 28) 23 × 23 and ruler (168, 0) 82 × 15, drawn about (320, 240) in `#37ff37` ([below](#the-reticle)) |
| `+0x10` | `0x1003ed60` | 0x610 | 5 | the indicators under the radar ([below](#the-indicators)) |
| `+0x0c` | holder, then `0x1009c9f0` | 0x10 + 0x5a0 | 6 | **the weapons list** and the guided lock ([below](#the-guided-lock)) |
| `+0x18` | `0x1003f340` | 0x3c8 | 0 | the radar (draw `0x1003fb90`, [below](#the-radar)) |
| `+0x1c` | `0x10040a60` | 0x2f0 | 1 | the target panel |
| `+0x20` | `0x10040a60` | 0x2f0 | 2 | the player's own unit |
| `+0x24` | `0x1003eb30`, its 16 lines by `0x1009d910` | 0x314 | 10 | the wingman panel: a line per wingman 19 apart from (0, 0) ([31-packages](../../31-packages/evidence/orders.md#the-wingman-menu-from-first-person)) |
| the panel's `+0x310` | `0x1007a4c0` | 0x194 | — | its order menu, a scrolling list with `scroll_up_icon` and `scroll_down_icon` |

The message box is not one of them. It is a single object the game keeps
beside the HUD ([below](#the-message-box)).

Three of these widgets draw the middle of the screen:
- **the radar**: widget id 0, constructor `0x1003f340`, draw `0x1003fb90`, with
  its two gauges `0x1003f6a0` and `0x1003f900`;
- **the row of indicators** under it: id 5, `0x1003ed60`, draw `0x1003f150`;
- **the reticle**: id 8, `0x10042d10`, draw `0x10042ed0`.

**Coordinates** are those of a 640 × 480 screen:

- **A sprite is cut** from a page by `0x1008f830`, with arguments (page, page
  size 256, x, y, w, h, quarter turns). The UVs start half a texel in.
- **It is drawn** by `0x1008f970` with (x₀, y₀, x₁, y₁, colour, specular, and
  two flags) as a quad. Corner (x₀, y₀) takes the sprite's (u₀, v₀), so **a
  quad given x₁ < x₀ draws the sprite mirrored**.
- **Screen scale.** Every coordinate is multiplied by two queries of the
  display object before it reaches the device: `services.dll`'s `getDisplay`,
  slots 4 and 5, one per axis. Text widths are divided by the same two. The
  two are the display mode's width ÷ 640 and height ÷ 480
  ([below](#how-the-radar-draws)).

**The compound-control skin** is `ui/compaund.cfg`: 39 named pieces, each a
texture name, an offset, a size and an optional rotation. The texture
`ui_menu` is `game_resources.cfg`'s entry 10, `ui_menu1.tex` (*measured*).

- **The loader** (`0x100989b0`) reads 37 of the 39 names into a table of
  0x8c-byte slots, 39 loads in all (*measured*). `ccres_long_button_off` and
  `_normal` are read twice, into slots 17–18 and 22–23. The two radio buttons
  are never read, and slot 13 is never filled.
- **The lookup** (`0x10098850`) takes a kind and a variant:

| kind | slot | pieces |
|---:|---|---|
| 0 | 24 + v | `ending_stub`, `ending_text` |
| 1 | 26 + v | `lamp_stub_ending_off` / `_normal` / `_pressed` |
| 2 | 29 + v | `lamp_text_ending_off` / `_normal` / `_pressed` |
| 3 | 32 + v | `separator_left_text`, `separator_double_text` |
| 4 | 20 + v | `body_stub`, `body_text` |
| 5 | 5 + v | `ray_emitter_off` / `_normal` / `_pressed` |
| 6 | 9 | `ray_body` |
| 7 | 8 | `ray_ending` |
| 8 | v | lamps: 0 red, 1 yellow1, 2 yellow2, 3 green, 4 black |
| 9 | 34 + v | `frame_corner_1`–`_4` |
| 10 | 38 + v | `frame_edge_v`, `frame_edge_h` |
| 11, 12, 13 | 10, 14, 17 + v | exit, short and long buttons |
| 14 | 22 + v | the second copy of the long buttons |
| 15, other | 40, 24 | an empty slot; `ending_stub` |

Every piece lies on its page and holds art (*measured*). The name bar's
`ray_body` and `ray_ending` are dark green (0, 102, 0) at 20% alpha, so the
bar is translucent. The lamps and `body_text` are opaque.

**A row is built with a pen** (`0x100999b0`–`0x1009a9d7`). Each primitive
draws its piece at the pen and moves the pen by the piece's width. Direction 1
runs right to left: the piece covers pen − w − 1 to pen, mirrored, and the pen
moves back by w.

The primitives are:

| primitive | piece |
|---|---|
| `0x10099a30` | kind 0 |
| `0x10099b60` | kind 2 |
| `0x10099c90` | kind 3 |
| `0x10099d80` | kind 5 |
| `0x10099e70` | kind 7 |
| `0x1009a8f0` | kind 8, a lamp |
| `0x10099f60` | a text box: `body_text` stretched to a width, the text centred in `GAME_FONT` |
| `0x1009a380` | a bar: `ray_body` stretched to a width, a fill, and a centred text |

A text box or bar given no width takes 1.1 × its text's width.

### How the radar draws

Status: *read*.

**The two scales.** `services.dll` keeps them in the display mode's record
(`0x10004610`):
- `sx`, the mode's width × 1/640, which `IDisplay` slot 4 returns
  (`0x10004a80`);
- `sy`, its height × 1/480, from slot 5 (`0x10004a90`).

So at a wider aspect the HUD stretches rather than keeping its shape
(*derived*).

**The sprite draw's other arguments** (`0x1008f970`, after the corners):
- **Colour** is the vertex colour. It multiplies the art (*seen*: the gauges'
  grey art shows orange).
- **Blend** 1 selects `Ngi32.dll`'s blend mode 4 (`SRCALPHA`/`INVSRCALPHA` with
  alpha test, [07-objects](../../07-objects/); slot 6, `0x10008680`). Blend 0
  selects mode 0.
- **Stage** picks slot 30's stage set, 7 or 1 ([below](#the-stage-sets-and-how-a-page-is-sampled)).
  Every sprite here passes 0, set 1.
- **Four corners.** `0x1008fa30` draws a cut on four given corners.

**Lines, circles, rectangles and text** come from `services.dll`'s GUI server,
the display's `+8` (vtable `0x1003a198`):

| slot | what | arguments |
|---:|---|---|
| 0 | coordinates are HUD units (1, the default) or screen pixels (0) | flag |
| 1 | a line | x0, y0, x1, y1, colour, clip |
| 2 | a circle outline, 20 segments | x, y, r, colour, clip |
| 3 | a rectangle outline | x0, y0, x1, y1, colour, keep alpha |
| 4 | a filled rectangle | x0, y0, x1, y1, colour, keep alpha |
| 5 | text with a black shadow | font, string, x, y, colour |
| 6 | a triangle outline, apex up at `y − r` | x, y, r, colour |

The addresses are `0x100022b0`, `0x100017f0`, `0x10001910`, `0x10001a60`,
`0x10001bc0`, `0x10001cf0` and `0x10001de0`. Unless told to keep it, a
rectangle's alpha is forced to 255.

### The stage sets, and how a page is sampled

Status: *read*, and *measured*.

**Slot 30** of the render device (`Ngi32.dll:0x10008750`) takes a set in `edx`,
a texture and a second argument, binds each stage the texture the set's record
names (`0x100088b0`–`0x100088c5`; `SetTexture` at `0x10008c35`) and applies the
set's **state block** (`ApplyStateBlock`, `0x100088df`); sets 10 and 11 read
their texture argument as a block of two textures and a bump matrix instead
(`0x100087b1`–`0x10008887`). The blocks
are recorded once, as the device is made (`0x10006940`), from 20 candidate
records of `0x2c` bytes at `0x10036a30`, each a set number, a list of
`(stage or −1, state, value)` triplets and a place to start in a table of nine
filter triples at `0x10036da0`. For each of the 14 sets the first candidate the
device supports is taken, its magnification, minification and mip filters
replaced by the first triple from its start that the device's caps allow
(`0x10006490`–`0x10006500`, against the `D3DPTFILTERCAPS` bits of the linear and
anisotropic filters) and that
`ValidateDevice` passes (`0x10006a8f`), and the whole recorded between
`BeginStateBlock` and `EndStateBlock` (`0x10006b3d`, `0x10006ba4`). The values
are the file's: the candidates' address is held twice, both in the builder, and
the triples' twice, the builder and the caps check (the relocations), and slot 30
reaches the chosen record through the device's copy of its address (`+0x80`).

| set | stage 0 colour | stage 0 alpha | filters from |
|---:|---|---|---|
| 0 | off | off | — no texture |
| 1 | texture × diffuse | **the texture's** | triple 0 |
| 7 | texture × diffuse | **the diffuse's** (either of its two candidates) | triple 0 |
| 8 | texture × diffuse | the texture's | triple 8 |

The triples (magnification, minification, mip) are anisotropic, anisotropic,
linear; then linear, linear, linear; linear, point, linear; linear, linear,
point; linear, linear, none; linear, point, point; linear, point, none; point,
point, point; and point, point, none. **So sets 1 and 7 sample linearly** on
any card that can, anisotropically where it can do that — and as no set touches
`MAXANISOTROPY`, which stays at the device's 1, that samples as linear does —
and between mip levels linearly, of which an interface page has none to offer:
all 100 pages the `textures` resources name, `ui/ui.lib`'s 15,
`ui/ui_back.lib`'s 32 and `ui/minimap.lib`'s 53, carry one level, where 157 of
`Textures.lib`'s 393 carry seven (*measured*). **Set 8 samples point-wise**, with no mip
filter, on every card. No set touches the texture's address mode, which stays
at the device's default, wrap, nor does any other call in `Ngi32.dll`: its
twelve `SetTextureStageState` calls are the builder's four, set 10's and 11's
six bump states and two of stage 1's coordinate index (`0x1000757e`,
`0x100078f5`).

**Who picks which.**
- **Set 1**: the sprite draw (`iron3d.dll:0x1008f970`) and the four-cornered
  one (`0x1008fa30`) with a stage argument of 0. Of their 221 calls, **220
  pass 0** — a constant, or `ebx` or `edi` zeroed before the call — the menus'
  rows among them ([43-shell.md](../../43-shell.md#how-a-row-is-built)).
  The radar's disc sets it directly (`0x1003fe78`), and the target panel too
  (`0x10041d49`).
- **Set 7**: one call, **the satellite map's minimap** in the cockpit panel
  (`0x1007494e`, stage 1 and blend 1, its colour the panel's alpha over
  `#37ff37`). Its alpha is the vertex colour's alone, which is what lets the
  slider show the view through it: all **53** pages of `ui/minimap.lib` are
  opaque, every texel at 255, where the same scan finds alpha below 255 on all
  15 of `ui/ui.lib`'s.
- **Set 8**: the font's text-out (`Ngi32.dll:0x100110a4`,
  [12-rsli](../../12-rsli/)), whose glyphs are drawn a texel to a pixel.
- **Set 0**: the GUI server's lines and rectangles (`services.dll:0x100018e7`,
  `0x10001b97`, `0x10001ccd`), which have no texture.

**What a sprite then shows.** Set 1 takes its alpha from the art alone: a
sprite's vertex alpha changes nothing, and blend 1 and the alpha test see the
art's. The engine multiplies the art's alpha by the vertex's, and every textured
sprite it draws but the minimap passes a vertex alpha of 1, so the product is set
1's alpha on all of them and set 7's on the minimap's opaque page.

**The half texel.** The cut (`0x1008f830`) starts a sprite's coordinates half a
texel in, `(x + 0.5, y + 0.5)`, and ends them at `(x + w, y + h)`
(`0x1008f879`–`0x1008f8ac`, the 0.5 at `0x100e4ccc`). With Direct3D 7's pixel
centres on whole coordinates, a quad's first pixel samples its first texel's
centre, and its last stays inside the cell while the sprite is drawn at most
`2 − 1/w` times its size: linear sampling takes nothing of the art beside it.
openparkan samples linearly, and holds each sample to the cell's outer texel
centres.

## The weapons list

Status: *read*, and *measured*.

**What is listed** (`0x10075680`, once per unit record, flag `+0xa4`). The
unit record's `+0x68` holds a 36-byte entry for each of its unit's devices of
type 2, a gun, in device order (`0x1009fe50`). Each entry keeps:

| entry | what |
|---|---|
| `+4`, `+8` | the gun's component index, the turret before it ([29-weapons](../../29-weapons/evidence/rounds.md#the-players-target-reaches-the-turret)) |
| `+0xc` | the gun's rounds left when the list was built: −1 for an unlimited magazine |
| `+0x10` | its rounds left, rewritten every takt (`0x10075cf5`) |
| `+0x14` | its name |
| `+0x20` | selected |
| `+0x21`, `+0x22`, `+0x23` | latches: no rounds, no energy, destroyed |

- **Rounds left** come from interface `0x202`'s property `0x53`, which is
  interface `0x204`'s `0x700` (`Control.dll:0x1002e734`).
- **The name.** On the hero (`ROBOT_HERO`), the guns take `iron3d.dll`'s
  strings 3071–3074 in turn, filled at `0x10074b71`: *AUTOCANNON 25mm*,
  *PLASMA RIFLE LS*, *BATTLE LASER ER* and *AWB MISSILE*. Any other unit
  names a gun by the **research code of the part its device belongs to**, and
  falls back to *NONAME* (*read*, `0x10075a61`–`0x10075ac9`):
  1. interface `0x202` slot 16 (`Control.dll:0x1002eca0`) gives the device's
     `+8`, the part the load message named when the factory built it
     (`0x1002d7a5`). A clip fitted to a gun re-parses the gun's device and
     leaves `+8` alone (`0x1002d890`), so a clipped gun is still its gun part;
  2. the object's interface `0x24` slot 2 (`AniMesh.dll:0x100025e0`) finds that
     part in the agent's part table and gives its member name, the
     `objects.rlb` record — `e_gun_bl_15`;
  3. `iron3d.dll:0x1008a470` hands the name to the player clan's tree at `0x1010c380`
     ([16-research](../../16-research/)), `IResearch` slot 2
     (`MisLoad.dll:0x10002a40`): the first `TRFB` entry whose `TRF6` part id
     matches under `_stricmp` (`0x1000d950`) gives its item, else −1;
  4. `iron3d.dll:0x1008a4b0` asks slot 13 (`MisLoad.dll:0x10002e70`) for that item's `TRF7` short
     code, which answers 0 for an item out of range — and the name stays
     *NONAME*.

  So a fitted gun reads its own code, a gun built into a turret or an animal
  its turret's or its chassis's — the seven turrets with guns of their own are
  `e_tur_bb_11`, `_12`, `e_tur_bt_11`, `_12`, `e_tur_lb_07`, `e_tur_lt_07` and
  the hero's `e_tur_ht_02` — and a part the player's tree does not list reads
  *NONAME*. *Measured*: no part id is listed twice in any of the 29 trees, so
  the first match is the only one. Mission 02's warbot reads LRL36S, LRL36S and
  LFT from `e_gun_bl_15` twice and `e_gun_bc_06` in `tut2_pl.trf`, as the
  recording shows from 249.4 s
  ([39-boarding](../../39-boarding/evidence.md#against-the-recording)).

**Where.** The id-6 holder (`0x1003ecb0`) draws one row a gun, while the unit
has guns:

- the right edge is at x 640 and row *i* is at y 19 *i*;
- each row is 19 high (`0x1009cd30`);
- no rows are drawn while the satellite map is open. That is
  `CMD_JAMES_SATELLITE_MAP`, 739, which sets byte `+0x261` of the game's `+0x2c`
  → `+0x14` object (`0x100740f0`, `0x10074100`). The lock still runs then.

**A row, right to left from x 640** (`0x1009d4a1`–`0x1009d5b6`). *derived*
spans on the 640 × 480 screen:

| piece | width | spans | shows |
|---|---:|---|---|
| `ending_text` | 5 | 634–640 | |
| `body_text` | 12 | 622–635 | the row's key, *i* + 1, centred |
| a lamp | 19 | 603–623 | the gun's state, below |
| `body_text` | 24 | 579–604 | the rounds, centred |
| `separator_left_text` | 5 | 574–580 | |
| `ray_emitter_off` | 10 | 564–575 | |
| `ray_body`, the bar | 120 | 444–565 | the name, centred, over the charge fill |
| `ray_ending` | 6 | 438–445 | |

- **The rounds** are `"%4d"` of `+0x10`, padded to four characters before
  centring. They read string 5094, *INF*, instead when `+0xc` is −1. They also
  read *INF* when the first word of the game's `+0x20` list is 6: that list
  is the interface's `CState` mode stack
  ([39-boarding](../../39-boarding/evidence.md#the-game-view-keeps-a-stack-of-modes)), and 6 a tower's
  manual control ([27-ownership](../../27-ownership/evidence.md#what-the-modes-show)).
- **The bar is the gun's charge, not its ammunition.** The fill is interface
  `0x202`'s property `0x62`, the component's level (`0x204` id 1,
  `Control.dll:0x1002bbb1`). For a gun the level is capacitor ÷ value 1
  ([29-weapons](../../29-weapons/evidence/guns.md#a-gun-is-a-capacitor-a-magazine-and-a-clock)).
  - The fraction is taken as 0 when it is below 0 or above 1, and made a
    percentage *p*, rounded.
  - The fill is a rectangle anchored at the bar's right edge (`0x1009a380`).
    Across, it runs from 2 in from that edge to *p* % of 120 in from it. Down,
    it runs from 3 below the row's top to 3 above its bottom. With *p* = 0
    there is no fill.
  - Its colour is ARGB `0x80800000` (half-alpha dark red) under 20 %,
    `0x80808000` (olive) from 20 % to under 80 %, and `0x80008000` (green)
    from 80 %.
- **The lamp** is black while the gun is not selected. That is bit 4 of the
  manual controller's slot 6 (`World3D.dll:0x1000f000`), read into `+0x20`
  each frame. A selected gun's lamp comes from its report word
  ([29-weapons](../../29-weapons/evidence/firing.md#the-guns-takt-a-stroke-then-the-interval)),
  through interface `0x202` slot 10 and the case table `0x1009d8cc`:

  | report | the gun | lamp | name |
  |---:|---|---|---|
  | 0 | ready, not asked to fire | green | |
  | 1 | its target inside the gate, locking | yellow2 | |
  | 2 | no target for a lock | yellow2 | string 6250 *OUT OF RANGE*, `#ff5c5c` |
  | 3 | a stroke under way | yellow2 | |
  | 4 | waiting its interval | yellow1 | |
  | 5 | destroyed, or no rounds | red | |
  | 6 | its capacitor short of a shot | yellow1 | |
  | 7 | not ready (arm folded), or the target beyond value 8 | yellow2 | *OUT OF RANGE* |
  | 8 | the target off the barrel | yellow2 | *OUT OF RANGE* |

  The word is what the gun's takt last stored, held while the gun sleeps: 4 stands through a
  whole interval though the magazine has just run dry, and 3 through a stroke though the arm
  folds under it ([29-weapons](../../29-weapons/evidence/firing.md#where-the-takt-stores-the-report)).

- **The key box is a label.** It shows *i* + 1, the number that selects the
  gun ([29-weapons](../../29-weapons/evidence/firing.md#the-button-reaches-the-selected-guns)). It
  has no pressed state; the `_pressed` pieces are not used here.
- **Text** is `GAME_FONT`, white.
  - While the wingman selector is on (the HUD's `+0x40`, state not 0), every
    row's text is grey `#808080` and every lamp black (`0x1009b700`, the
    widget's `+0x21`).
  - The key and the rounds use the row colour; the name uses the name colour.
- **Voices** (`0x1009d5ba`–`0x1009d834`) play only for the unit record at
  the world's `+0xaec`, in view states 1, 3 and 6 — the unit's own camera, the outer camera
  and a tower's — each once as its latch rises:
  - `VOICE_WEAPON_DESTR` when report 5 comes with the gun's node destroyed
    (interface `0x204` id `0x300`, `Control.dll:0x1002bc00`);
  - `VOICE_WEAP_AMMO_OUT` when the rounds reach 0;
  - `VOICE_WEAP_ENERGY_OUT` when the charge falls under 0.01.

**Against the recording of Mission 01** (960 × 720, 1.5 × the screen; not
re-derived by `verify`):

- The rows are 19 apart from the top.
- The name bar runs 444.7–565.3.
- The four names and the counts *493*, *150*, *INF* and *4* read as above.
- At 150 s the lamps of the cannon and the laser are lit and the plasma
  rifle's and missiles' are dark, as the guns that start selected
  ([29-weapons](../../29-weapons/evidence/firing.md#the-button-reaches-the-selected-guns)).
- The laser's fill stops short of the bar's left end.

## The guided lock

Status: *read*.

The routine that draws a weapon row (`0x1009cd30`) first draws that gun's
**lock**. It draws four corners that close on the target while a guided gun
locks, and it plays the lock's two sounds. The holder (`0x1003ecb0`) calls it
for every gun of the driven unit, in list order. A counter *k* starts at 0 each
frame and grows by 4 after each lock drawn. Unlike the row, the lock runs while
the satellite map is open.

**When it draws.** The lock draws only when all of these hold:

- **The gun's report word** (interface `0x202` slot 10, `+0x11c`) is 0 or 1
  (`0x1009ce00`): locked and waiting, or locking.
- **The gun's round is marked 16.** Property `0x64` answers a gun with its
  `+0x9c` (`Control.dll:0x1002e60b`), which holds the 27 words it copied from its
  round's frame at link (`0x100297a4`). Its `+0x60` is the frame's `+116`. It
  must read `0x10` (`0x1009ce0d`). *Measured* over `weapon.rlb`'s 66 rounds:
  exactly the 20 that carry a seeker read 16 there. Of the others, 36 read 4, 6
  read 0 and 4 read 12. So only a guided gun draws a lock: the hero's plasma
  rifle and missiles, not its cannon or laser.
- **The driven unit has a target** (the record's `+0x38` list, `0x1009ce18`).
- **The gun is selected** (the entry's `+0x20`) **and has rounds** (`+0x10`
  above 0 unsigned, so an unlimited −1 passes).
- **The lock's share *f* is not 0.** It is slot 10's float: the gun's property
  `0xf00`, `+0x17c` ([29-weapons](../../29-weapons/evidence/rounds.md#a-guided-gun-waits-for-a-lock)).
- **The target's point projects** through the main camera (`0x100cd1a0`). Its
  (x, y) is divided by the display's two scales, so it lies on the 640 × 480
  layout.

**The point is the target's origin** (*read*, 2026-12-18). The list's `+4` is the current target's
record, and the lock hands the camera that record's `+4`, `+8` and `+0xc`
(`0x1009ce47`–`0x1009ce77`). A unit record fills those three from the object's world matrix,
`IGameObject` slot 8 asked with 2: the translation column, `+0xc`, `+0x1c` and `+0x2c` of the
matrix, as it binds (`0x10074e08`–`0x10074e5a`) and again on every one of its takts
(`0x10075742`–`0x1007579a`), which the game loop runs through the unit list (`0x1005eaae` →
`0x1007d6e0`); the same takt keeps the matrix's second column, the unit's forward axis, at `+0xd8`.
A building record copies the translation once, as it is set up (`0x10032e58`–`0x10032e82`). So the
corners close on the object's own origin, and not on the sphere the target panel's frame is sized by
([target-panel.md](target-panel.md#the-frame-around-the-target-in-the-world)). The radar's contacts
are placed by the same `+4`, `+8` ([The radar](#the-radar)).

openparkan takes the origin too. The centre of the target's sphere is another place, 2.19 m above
the origin on a Mission 01 dummy.

**Where the corners go.** Each corner is 9 × 9. With *f* from 0 to 1, each edge
is rounded to the nearest pixel (`fistp`):

| edge | at *f* = 0 | at *f* = 1 | formula |
|---|---|---|---|
| left, L | 30 − *k* | x − 20 − *k* | (x − 50) *f* + 30 − *k* |
| top, T | 30 − *k* | y − 20 − *k* | (y − 50) *f* + 30 − *k* |
| right, R | 630 + *k* | x + 20 + *k* | (x − 610) *f* + 630 + *k* |
| bottom, B | 450 + *k* | y + 20 + *k* | (y − 430) *f* + 450 + *k* |

- The corners are drawn in turn (`0x1008f970`, flag 1, specular black): (L, T)–(L
  + 9, T + 9), (R − 9, T)–(R, T + 9), (R − 9, B − 9)–(R, B) and (L, B − 9)–(L + 9,
  B).
- So the corners start at the HUD's (30, 30)–(630, 450). As the lock counts they
  close on a 40-pixel square about the target. A second locking gun's corners
  stand 4 further out.

**The art.** The weapons list's constructor (`0x1009c9f0`) cuts one 9 × 9 piece
of `page9` four ways (`0x1009cc50`–`0x1009ccde`):

| corner | widget | cut from | quarter turns |
|---|---|---|---:|
| top left | `+0x36c` | (0, 32) | 0 |
| top right | `+0x3f8` | (0, 32) | 1 |
| bottom right | `+0x484` | (−1, 31) | 2 |
| bottom left | `+0x510` | (−1, 31) | 3 |

**The colour** is `0xff14GG14`, with GG = 205 − round(*f* × −50)
(`0x1009ce84`–`0x1009cea0`). It runs from (20, 205, 20) as a lock starts to
(20, 255, 20) when it is done.

**The sounds.** After a lock is drawn, the widget reads the time since its stamp
`+0x59c`. The stamp is one for all the rows. It uses `getTimer`'s slot 3, which
gives the milliseconds since the stamp × 0.001 (`services.dll:0x10005890`):

- **Report 1, locking:** past 0.35 s the stamp is renewed and `TARGET_ZOOM`
  plays (`0x1009d06e`).
- **Report 0, locked:** past 0.2 s the stamp is renewed and `TARGET_READY` plays
  (`0x1009d109`).
- Both go through the sound server's slot 2, as the theme does.

`ui/game_resources.cfg` binds `TARGET_ZOOM` to `i_trg_zoom.wav`, a 35 ms beep,
and `TARGET_READY` to `i_trg_ready.wav`, 97 ms, both 22,050 Hz mono in
`sounds.lib` (*measured*). So a locking gun beeps about three times a second,
and a locked one about five times.

**What the share is** (`Control.dll:0x10029be0`, the gun's slot 10). The time
driver calls it for each component every frame, after the component's events
(`0x1002d317`). In report 1 it writes 1 − lock left ÷ value 9, or 1 when value 9
is not positive. In report 4 it writes the wait's progress. In any other report
it leaves the share as it was. The result is held to 0..1. So *f* grows from 0
as a locking gun's lock counts down. A lock that has just refilled reads 0 and
draws nothing. **The share reaches 1** (*read* 2026-12-18): the wake that takes the lock to
0 or under is still in report 1, and slot 10 runs after it (`0x1002d317`), so 1 − lock ÷
value 9 passes 1 and is held there (`0x10029c40`–`0x10029c7d`); the next wake reports 0 and
leaves it. So a locked gun's corners stand on the 40-pixel square in full green.

*Seen*: the player of the Mission 01 and Mission 03 recordings never fires the
plasma rifle or the missiles. Their counts stay at 150 and 4 throughout, so no
recording shows the lock.

## The message box

Status: *read*, and *measured*.

**One box at a time** (the game's pointer `iron3d.dll:0x1010c07c`, shown byte
`0x1010c080`).

- **When a message arrives** (`0x1007ed50`), a message of kind 1–4 goes into
  the history (`0x1007f060`). The current box is deleted, and a new one is made
  from the newest message and shown (`0x1007f580`).
- **Where messages come from.**
  - A script's `MESSAGE_INFO` gives kind 4 when the message sets
    `info_system`, and 3 otherwise
    ([34-progression](../../34-progression/evidence/objectives.md#messages)).
  - The game's own lines, such as 3040 *Vacant vehicle detected...*, are kind
    2 (`0x1007eb60`).
  - Records of other kinds go to slot 20 of `World3D.dll`'s `GetQueue` object
    and make no box (not followed).
- **The header** (`iron3d.dll:0x1007f750`, table `0x1007f9a0`):

  | kind | header |
  |---:|---|
  | 1 | 6171 *from: %s*, a name the `GetQueue` object's slot 19 gives for the record's `+0xc` |
  | 2 | 1541 *from: System* |
  | 3 | 3057 *from: Training assistant* |
  | 4 | 6214 *from: Information assistant* |

- **Lifetime.** Each frame (`0x1007f4f0`) deletes the box once 20 seconds have
  passed since it was made. That is the timer's slot 3, seconds since a
  millisecond stamp (`services.dll:0x10005890`). In the recording, two boxes
  that no later message replaced left 19.75 s and 20.0 s after their text
  appeared.
- **Hiding.** `CMD_PAGER` (729, F2) hides the box, or shows it again while it
  lives (`0x10071ed5`). `CMD_HELP` (749, F1) opens the help screen, whose third
  page is the history ([screens.md](screens.md#the-help-screen)).

**The text** (`0x1007fad0`):

- **Wrapping.** The text is wrapped in `GAME_FONT` to the box's width less 10.
- **At most six lines.** A text of more than six keeps six. The sixth then loses
  words from its end until it and *...* fit 0.95 of that width, and *...* is
  added.
- **The footer.** A truncated text gets a footer, 6208 *Press %s to see more*,
  with the key bound to `CMD_HELP`.

**The box** (`0x1007fe80`), on the 640 × 480 screen:

- **Position.** x 230, y 0, width 182.
  - When the view is in state 2, the command camera's
    ([40-command-mode](../../40-command-mode/evidence.md#three-words-the-mode-the-view-state-and-the-camera)),
    or the game's `+0x20` list starts with 5, a building's own screen
    ([27-ownership](../../27-ownership/evidence.md#what-the-modes-show)), it moves to x 374, y 352,
    width 266.
  - That is re-tested each frame; a change re-wraps the text.
- **The line step** *l* is `GAME_FONT`'s height + 2, over the vertical scale,
  rounded.
- **The height.** With *n* lines and *k* = 1, or 2 with a footer, the box runs
  to y + (*n* + *k*) *l* + ⌊*k l* / 2⌋ + 16.
- **The frame** (`0x1009afa0`, `0x1009abf0`):
  - `frame_corner_1`–`_4` (8 × 8, turned 0°, 90°, 180°, 270°) at the corners;
  - `frame_edge_h` and `_v` (47 × 5, stretched) along the sides between them,
    placed as [the satellite map's frame](screens.md#the-panel-in-the-cockpit)
    reads;
  - the inside filled from 5 in, in `0x80008000`, green at half alpha.
- **The header** is white at (x + 8, y + 9).
- **The lines** are `#dcdcdc`, from 1.5 *l* below the header, *l* apart.
- **The footer** is white, 1.5 *l* below the last line.
- The box plays no sound; the message's voice is the message's own.

**Against the recording** (not re-derived):

- The box spans 230–412 across and 1–87 down.
- The six lines are 8 apart, so *l* = 8 there. The box's bottom at
  (6 + 2) × 8 + 8 + 16 = 88 agrees.
- The header sits 12 above the first line, 1.5 *l*.
- The footer sits 12 below the last line, *l* + *l* / 2.
- The text *"Special systems of the battle suit"...* ends its sixth line in
  *...* above *Press F1 to see more*.

## The radar

Status: *read*, and *seen*.

**The art.** The radar's centre is `(320, 396)`, held at the widget's `+0xc` and
`+0x10` (`0x1003f3a5`). Every sprite is blended.

| what | page | source | destination | colour |
|---|---|---|---|---|
| the disc, left half | page6 | (156, 0) 99 × 153 | (320, 327) → (221, 480), mirrored | white |
| the disc, right half | page6 | (155, 0) 100 × 153 | (320, 327) → (421, 480) | white |
| the altitude icon | ui_menu3 | (215, 0) 15 × 28 | (230, 383) → (245, 411) | white |
| the speed icon | ui_menu3 | (199, 0) 15 × 28 | (396, 383) → (411, 411) | white |
| the altitude bar | page6 | (121, e) 31 × (105 − e) | (271, 347 + e) → (240, 452), mirrored | (255, 180, 80) |
| the speed bar | page6 | (121, e) 31 × (105 − e) | (370, 347 + e) → (401, 452) | (255, 180, 80) |
| the view wedge | page7 | a fan about (192, 64), radius 64 | a triangle about the centre, radius 75 | white |
| north and south | page6 | (192, 154) 9 × 11 | four corners on the ring | blue, red |

- **The art is the disc's right half.** Its straight left edge is the disc's
  middle; the left half is the same art mirrored.
- **The disc's art also holds** the boxes for the two figures and the slots for
  the indicators' lamps.
- **`page6`, `page7` and `ui_menu3`** are `ui_tex6.tex`, `ui_tex7.tex` and
  `ui_menu3.tex` (*measured*).

**The order** (`0x1003fb90`):
1. the two halves and the two icons;
2. the altitude (`0x1003f6a0`), then the speed (`0x1003f900`);
3. the view wedge;
4. north and south;
5. the sweep ring;
6. the contacts;
7. the range figure.

**The view wedge is the camera's field of view.**
- **The camera.** `0x1007e6a0` finds the unit's first class-4 component. It
  keeps that component's view (interface 8) at the record's `+0x4c`.
- **The angle.** The view's slot 7 fills a parameter block. Its `+0x14` is the
  camera's value 2, which `Control.dll:0x100238b0` writes there beside values 0
  and 1 at `+0xc` and `+0x10`. That value is 1.3 rad on every camera
  ([30-turrets](../../30-turrets/)).
- **The shape.** The wedge is one triangle (`0x1003fd40`). Its apex is at the
  centre. Its far corners are 75 from it at π/2 ± half the angle, measured with
  y up, so **the wedge always points up**. Their UVs take the same angles on
  page7's fan, radius 64 about (192, 64).
- **Its width.** A 1.3 rad view makes it 74.5° wide (*derived*).

**The disc turns with the camera** (*read*, `0x1003fe9c`).
- **The heading.** θ is the angle of the first column (x, y) of the camera
  matrix, from the view's interface 6, property 2 (`[+0]`, `[+0x10]`). It is an
  arctangent of y ÷ x, less π when x ≤ 0, so it is `atan2`.
- **North and south.** North is drawn at θ − π/2, clockwise from up; south is
  opposite.
- **A contact.** A contact at bearing β (the angle of the vector to it) is drawn
  at β − θ + π/2 counter-clockwise from the right, with y up
  (`0x100402ef`).
- **Which axis faces** (*seen*). That this column is the direction the camera
  faces is *seen*: at 128 s the hero still faces its targets to the east, and
  the north mark stands on the left.

**North and south** (`0x1003ffa0`, `0x10040078`).
- **The shape.** page6's arrow is drawn on four corners. Its top row is at radius
  68 and its bottom row at radius 56, at its angle ± 5°, so it points outward.
- **The colours.** North is blue (10, 10, 225) and south red (225, 10, 10).

**The contacts** are the entries of the driven unit's target list
([25-sensors](../../25-sensors/evidence.md#the-players-target)).
- **Its record.** Each id is looked up among the game's units (`0x10072d10`),
  then its buildings (`0x100728a0`). Which list is which is *derived* from what
  each branch calls.
- **What is skipped.** An entry with neither record is skipped, and so is one
  whose owner word is `0xfffe` or `0xffff`.
- **The colour.** It is the clan rule's (`0x10065440`).
- **The place.** `d` is the distance across the ground from the translation of
  the unit's own matrix to the record's `+4`, `+8`. The contact goes at
  `60 × d ÷ R` from the centre, where `R` is the sensor range: property `0x50`,
  through `0x10091b30`, and 1 m without a radar. Nothing clamps it. The list
  holds only what the radar found within its range, so a contact lands inside
  the 60-unit disc (*derived*).
- **The marks** are drawn in screen pixels (GUI slot 0 set to 0):

  | mark | when | size |
  |---|---|---|
  | a cross | a unit whose chassis profile's `ChassisType` is 1, a flyer | arms `int(4·sx)` wide and `int(4·sy)` tall, each rounded down to even |
  | a filled square | any other unit | `int(3·sx)` × `int(3·sy)` |
  | a filled square | a building | `int(5·sx)` × `int(5·sy)` |
  | a rectangle outline | the list's current target (`+4`) | from 2 px left of and above the mark to 2 px (the cross) or 1 px (the squares) beyond it, unscaled |
  | a magenta triangle outline | a unit chosen in the wingman selector (`0x1006df50`) | radius `int(5·sx)`, GUI slot 6 |

  - **Which chassis flies.** The test is `0x10075f70`. It reads the unit
    behaviour's variable `0x207`, which `Behavior.dll:0x1000a571` answers with
    the chassis profile at `+0x7c0`; `ChassisType` is that profile's first
    field.
  - **Seen, 150 s.** `helic`, a flyer, is a grey cross.
  - **Seen, 230 s.** Both captured flyers are light-blue crosses and the
    current target is outlined; `tut1_e1` is a red square.
  - **Seen, 128 s.** The target dummies do not show at all — **because none is in range**:
    the hero's Small sensor module reaches 300 m and it starts 613 to 854 m from them, and
    the target panel holds nothing either. **Seen, 136.1 s**: the first comes on, a magenta
    square at the disc's rim as the panel names it *SSW-1 Warrior* at 286 m, and at 141 s it
    stands 220 m off, inside the disc
    ([25-sensors](../../25-sensors/evidence.md#who-the-rule-hides)).

**The sweep ring and its ping** (`iron3d.dll:0x10040094`).
- **When it runs.** Only while the unit answers property `0xa9`. The machine
  getter (`Control.dll:0x1000e6c0`) sends that id to the device getter as 9, the
  radar's value 4, its period, via `0x1000e831` ([14-controls](../../14-controls/)).
- **Its length.** `P` is that period × 0.002 s, so 750 ms gives 1.5 s.
- **The ring.** Each frame a circle of radius `int(60 × t ÷ P)` is drawn about
  the centre, in HUD units, in (0, 155, 0) at alpha 140.
- **The ping.** When `t` passes `P` the stamp restarts. Unless the game object's byte `+0xe5` is
  set, which is the auto-demo's
  ([40-command-mode](../../40-command-mode/evidence.md#view-state-4-the-second-camera)), the sound
  `RADAR` (`i_radar.wav`, `game_resources.cfg`) plays.
- **Seen.** `i_radar.wav` matches in the recording's audio at gaps that are
  multiples of 1.51 s, from 110 s to 255 s. The ring is too faint to pick out in
  the video.
- **The string `RADAR`** at `0x1004011d` is that sound's name, not a label.

**The range figure** (`iron3d.dll:0x1004061d`).
- **The value.** `R`, rounded.
- **The look.** `GAME_FONT`, green (0, 255, 0), at y 467.
- **The place.** It is centred in the 37 units from x 303:
  `x = round(303 + (37 − width ÷ sx) ÷ 2)`, where the width comes from the
  font's slot 6 in pixels.
- **On the hero.** Its radar reads 300 m ([33-units.md](../../33-units.md)), the
  recording's 300. Mission 03's hero, `tut3_p.dat`, carries a 250 m radar, and
  its recording's range figure reads 250
  ([34-progression](../../34-progression/evidence/missions.md#seen-in-a-recording)).

**The altitude** (left, `iron3d.dll:0x1003f6a0`).
- **The figure.** `a = round(z − W)`, in white `GAME_FONT` at y 446, centred in
  the 28 units from x 226.
  - `z` is the unit record's `+0xc`.
  - `W` is the world's `+0xad8`. The world fills it once at load, from the
    landscape's `ITerrain` slot 11 (`iron3d.dll:0x100a1ec6`).
- **What W is.** Slot 11 (`Terrain.dll:0x10019180`) returns the z of the first
  vertex of the first face whose surface has bit `0x02`, water. It is −1 on a
  map with none (`0x10017d60`, `0x10017df7`).
  - Water is one flat plane per map (`check_water`), so **the altitude is
    height above the water** (*derived*).
  - Tut_1's water lies at −1.725 m (*measured*).
- **The bar.**
  - `p = (a + 100) × 100 ÷ 200`, held to 0..100, and
    `e = (100 − p) × 105 ÷ 100`, both in integers.
  - The bar's art starts `e` rows down, so it fills from the bottom: empty at
    100 m below the water, half at the water, full 100 m above.
- **Seen.** 25 falling to 22 while the hero walks down the island at 126–129 s.

**The speed** (right, `0x1003f900`).
- **The figures.**
  - `v = round(speed × 3.6)`, where `speed` is property `0x28`, the length of
    the step velocity ([24-motion](../../24-motion/)).
  - `top = round(top speed × 3.6)`, where `top speed` is property `0x90`
    (`Control.dll:0x1000dd8c`): the controller block's forward top speed at
    file `+48`, which the stat panel prints as "Max speed".
- **The look.** White `GAME_FONT` at y 446, centred in the 28 units from x 388.
- **The bar.** `p = v × 100 ÷ top` (0 with no top), held to 0..100; then as the
  altitude.
- **Seen.** 50 while the hero runs at 14 m/s (50.4 km/h), and 0 standing.

## The indicators

Status: *read*, and *seen*.

Eight slots share one draw (`0x1003f270`), given a slot and a state 0, 1 or 2:

- **The lamp.** page6's (202 + 18 × state, 154), 17 × 20, drawn white and
  blended at `(x, 459) → (x + 18, 484)`. The three lamps are dark, lit white and
  lit red.
- **The icon.** 15 × 15, at `(x + 1, 463) → (x + 16, 478)`. It is tinted grey
  (128, 128, 128) for state 0, white for 1 and red (255, 0, 0) for 2.

| slot | x | icon | state 1 (2 for slot 4) when | key |
|---:|---:|---|---|---|
| 0 | 222 | ui_menu (97, 126), a wrench | the repair system is on: the first class-15 component in state `0x20` (`0x10076e10`) | G, `CMD_REPAIRSYS_ON` |
| 1 | 240 | ui_menu (238, 222) | the camera's infrared is on: the view's flag `0x20` (`0x10035c20`) | N, `CMD_CAMERA_INFRARED` |
| 2 | 258 | ui_menu (239, 126) | camouflage is on: the class-10 component in state `0x1000` (`0x10076e40`) | H, `CMD_CAMOUFLAGE_WEAR` |
| 3 | 280 | ui_menu (223, 142), a figure | the interface's `CState` mode is 0, on foot, or 1, driving a bot | — |
| 4 | 344 | ui_menu3 (180, 27) | red for 3 s after *"Risk area! Landing impossible."* | — |
| 5 | 366 | ui_menu (113, 94), a palm | the unit's auto-driver level (`+0x9c`) is 0 | Y, `CMD_JAMES_AUTO_DRIVER` |
| 6 | 384 | ui_menu (113, 110) | the level is 1 | Y |
| 7 | 402 | ui_menu (81, 94) | the level is 2 | Y |

- **Infrared.** The camera class (`Control.dll:0x10023a00`) sets the view's flag
  `0x20` on state `0x1000`, clears it on `0x2000` and flips it on `0x4000`.
  That last is `CIS_INFRARED_INV`, which `hero.tbl` sends on N. The flag is what
  `CCamera::Render` hands the shader component for the length of its own
  render, and off again before the HUD is drawn: the world goes to seven times
  its mean as green alone, and the HUD and its model views stay as they are
  ([10-sky](../../10-sky/evidence/colour-and-fog.md#what-the-infrared-does-to-a-frame)).
  *Seen* once: the lamp is white from 3:14.9 to 3:15.5 of "Let's Play - Parkan:
  Iron Strategy, Part 4.5" (C9kZR__WpIQ), the view green under it — 1 of the
  4995 cockpit frames sampled, one every 3 s, across the 19 recordings.
- **The mode.** The `CState` is the game object's `+0x20`, and its mode is the
  front of its stack ([30-turrets](../../30-turrets/)); what each mode is, is in
  [39-boarding](../../39-boarding/evidence.md#the-game-view-keeps-a-stack-of-modes).
- **The warning.**
  - `0x10063500` shows string 6211 with `VOICE_RISK_AREA`, sets the `CState`'s
    byte `+0x31` and stamps the time.
  - The `CState` takt (`0x10062950`) clears the byte once 3 s have passed.
  - Slot 4 is otherwise grey.
- **The auto-driver.** Y steps the level 0 → 1 → 2 → 0
  ([31-packages](../../31-packages/evidence/tasks.md#the-escape)). At 0 the player has the
  movement, the turret and the guns; at 1 the AI has the movement; at 2 it has the movement, the
  weapons and the shields
  ([40-command-mode](../../40-command-mode/evidence.md#telepresence-mode-2)).
- **The keys** in the table are this install's, two of which its owner changed. The game's
  defaults have the auto-driver on A, in `ui_other_d.man`, and the repair on R; openparkan has
  them on Y and G
  ([14-controls](../../14-controls/evidence.md#the-keys-the-engine-has)).
- **Seen.**
  - Grey icons read about 133 in the recording and lit ones 255.
  - Repair (slot 0) and camouflage (slot 2) turn from grey to lit between 112 s
    and 118 s, while the tutorial goes through the battle suit's systems.
  - The figure and the palm stay lit throughout; the other slots stay grey.

## The reticle

Status: *read*.

All of it is green (55, 255, 55) and blended (`0x10042ed0`):

| piece | page9 source | destinations |
|---|---|---|
| the circle | (77, 0) 64 × 64 | (288, 208) → (352, 272) |
| the corner arcs | (54, 28) 23 × 23 | (279, 260) → (300, 281); (279, 220) → (300, 199); (361, 260) → (340, 281); (361, 220) → (340, 199) |
| the tick strips | (168, 0) 82 × 15 | (232, 233) → (314, 248); (408, 233) → (326, 248) |

- **The corner arcs** are one art, mirrored into the four corners.
- **The tick strips** are the same art twice, the second mirrored.
- **A dot.** Last comes a 2 × 2 filled green (0, 255, 0) square about `(320 − 24·a, 240 − 24·b)`,
  each edge rounded, where `a` and `b` are `[+0]` and `[+0x10]` of the camera view's interface 6,
  property 0 (`0x10042f1d`–`0x10042f58`; the box `0x10043065`–`0x100430ea`, 24 at `0x100e5e88`, the
  half-width 1 at `0x100e59cc`). The box's first corner is `320 − round(24 a − 1)` across.

**The dot shows which way the unit points against the view** (*read*, and
*seen*). The view is the unit's first class-4 component's camera object, made in
`World3D.dll` as kind 5 with the unit's object for its parent and no node
(`Control.dll:0x10023910`). Property 0 of any game object is its placement in
its parent, the matrix at its `+0x1c` when it hangs on no node
(`CGameObject::GetPlacement`, `Terrain.dll:0x1008aeae`); 1 is the same matrix
read against the parent's node and 2 the world matrix. The camera component
writes property 0 on every tick (`Control.dll:0x10023879`, and `0x10023896` in
its other mode), with the look it builds from its nodes and, in mode `0x200`,
its own two free-look turns. So `[+0]` and `[+0x10]` are the first column's x
and y, the way the camera looks in the unit's own frame, as the world matrix's
are the radar's heading ([The radar](#the-radar)):
looking down the unit's forward axis, y, the dot stands 24 above the middle,
and the camera turned on its unit by φ, at 24 from the middle and φ round. On
foot that is the hull's walk against the turret: a strafe turns the hull
half a right angle while walking and a right angle standing, and the
turret holds the view
([24-motion](../../24-motion/evidence/speed.md#from-input-to-motion)).

*Seen*, in "Let's Play - Parkan: Iron Strategy, Part 1" (9_rcJkRzgZQ), a frame
every 5 s from 400 s to 1240 s, the solid green square looked for round the
reticle at about 4.45 video pixels to the game's: of 168 frames, 132 show the
dot, every one 23.0 to 25.1 from the middle — 82 straight above, 37 up and to
the left and 6 up and to the right at 45°, 3 level beside it at 90° and 4
between, on their way round — and **none in the middle**. The 35 without one
are not the cockpit, and one more found a green patch 234 pixels across, not a
dot. Which strafe key sent it to which side is not seen.

**`A` sends the dot left and `D` right** (*derived* 2026-12-18, from read links and
measured frames alone). The side wants only the camera's look across its unit, and every
step from the key to it is read: `A` hands `SetStrafeAngle` + f × π/2 and `D` − f × π/2, f
being 1 standing, ½ walking forward and −½ backing up (`World3D.dll:0x10020b60`,
`0x10020b58`, [24-motion](../../24-motion/evidence/speed.md#from-input-to-motion)); the
control takt hands the turret −(that angle) and the turret keeps it ÷ its yaw span, negated
when hung (`Control.dll:0x10005ab8`, `0x10028990`); the yaw channel adds it before it inverts
(`0x10021bd0`); and a yaw frame fraction of 0.75 faces the unit's +x on all 55 robot
turrets (*measured*, [30-turrets](../../30-turrets/evidence.md#the-yaw-and-pitch-channels)),
and on the hero's as openparkan poses its keys. So standing on `A` the upright hero's
channel plays 0.5 − 0.25, its frame fraction is 0.75, the camera looks along the unit's +x,
and the dot stands level to the left of the middle, 24 × the cosine of the sight's pitch from
it. Walking forward the angle is π/4: `W` with `A` puts the dot up and to the
left at 45°, `W` with `D` up and to the right. Backing up mirrors it: `S` with `A` puts the
dot up and to the right, `S` with `D` up and to the left. None of this turns on which way a
turn shows on the screen — the dot is drawn by the camera's look in its unit, not in the
world — so the only figures it rests on that are not read are the turret's measured frames.
openparkan's motion model puts it there by the same links, and its install test
(`the_reticles_dot_stands_above_the_middle_and_goes_round_toward_a_strafe`) pins W and A at
−45° and W and D at +45°. Part 1's split, 37 up-left against 6 up-right, then says the player
walked forward on `A` far more than on `D`, or backed on `D`; the recording has no keys to
tell those two apart.
