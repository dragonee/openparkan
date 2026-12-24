# RsLi — `gamefont.rlb` and `sprites.lib`

Two files out of the 118 the game ships are not [NRes](01-nres.md), and between
them they hold a whole 2D half of it: the cockpit, the interface art, the
cursors, the logo, two geyser animations, and a font. The engine calls the
format **RsLi** — `Ngi32.dll` compares an in-memory copy against the literal
`'RsLi'` — and its loader is at `0x100194cd` in that DLL.

They are also, it turns out, the software renderer's 2D half, and
**[nothing in the shipped game opens either of them](#neither-archive-is-opened-by-the-shipped-game--measured)**.
The font the game draws with is `sys.lib`'s, and the interface's are
`ui/font.lib`'s; what is read here about how a glyph is drawn was checked
against all eleven.

Every claim below about what is *in* these files — the header, the cipher, the
storage, the eleven fonts' metrics and their code pages — is re-derived by
`uv run openparkan verify`. The claims about what the engine *does* with them
carry the addresses they came out of.

## Header, 32 bytes

```
0x00  char[2]  'NL'
0x02  uint8    0            reserved
0x03  uint8    1            version
0x04  int16    count        entries
0x06  int16    count        the same value again
0x0E  uint16   0xABBA       set when the entry table is already sorted
0x10  uint32   total        the unpacked sizes summed
0x14  uint32   seed         the entry table's cipher key
0x18  uint32   zero, twice
```

The loader checks the first four bytes exactly as written here — `'NL'`, then
a zero, then a 1 — and `count` twice over. `total` is confirmed: the members'
declared sizes sum to it exactly on both files, 87096 and 1573632.

## The entry table is encrypted

This is what makes these two archives look like noise, and it is why the
"payload" appeared to start in the middle of nothing. `count` entries of 32
bytes follow the header, and every byte of them is XORed with a keystream
generated from two bytes of state:

```
a = seed & 0xFF
d = (seed >> 8) & 0xFF

for each byte of the table:
    a = ((a << 1) & 0xFF) ^ d
    d >>= 1
    plain = cipher ^ a
    d ^= a
```

The state carries across record boundaries without resetting, so nothing short
of the whole table decrypts — and a partial guess gives you nothing to check
against. Decrypted, an entry is:

```
0x00  char[12] name         uppercase ASCII, NUL-padded
0x0C  uint8[4] unread       the loader steps over it
0x10  int16    flags        storage method
0x12  int16    order        this entry's place before the table was sorted
0x14  uint32   unpacked size
0x18  uint32   offset from the start of the file
0x1C  uint32   packed size
```

and the names come out at once:

| archive | members |
|---|---|
| `gamefont.rlb` | `PAL.PAL`, `ARIALTEX.TFT` |
| `sprites.lib` | `COCKPIT.TEX`, `LOGO.TEX`, `SPRITES.TEX`, `SELECTS.TEX`, `INTERF1`–`INTERF8.TEX`, `GEIZER1`–`GEIZER6.TEX`, `2GEIZER1`–`2GEIZER6.TEX` |

## Storage

`flags` picks how a member is packed. The engine defines seven methods — raw,
a byte transform, LZSS, transform + LZSS, adaptive Huffman + LZSS, transform +
Huffman + LZSS, and raw Deflate — and the shipped data uses two: all 24
sprites are `0x100` raw Deflate, and the font's pair are `0x040` LZSS.

**Both are read.** All 24 sprites inflate to exactly the size their entry
declares, and both font members unpack through the LZSS to exactly theirs.

`sprites.lib::INTERF8.TEX` declares one byte more than the file holds; the
deflate stream ends before it, so a short read is harmless. fparkan
[documents the same quirk](https://fparkan.popov.link/reference/rsli/), which
is a pleasing independent confirmation that the table decrypts correctly.

### The LZSS, and why the first attempt was wrong

The bit packing was right the first time: a flag byte, eight items, least
significant bit first, a set bit a literal and a clear bit a two-byte match
whose low nibble of the high byte plus three gives the length and whose
remaining twelve bits give the offset. What was wrong was what the offset
*means*.

**It is an absolute index into the ring buffer, not a distance back.** Both
the copy source and the write position then walk forward through the ring,
each masked to 4096. And the ring is not empty when a member starts: it is
**pre-filled with spaces** and the write position starts at **0xFEE** —
4096 − 18, the classic `N − F` of Okumura's LZSS.

Miss any one of those three and a member still decodes for a few kilobytes
before drifting, which is exactly what made the first attempt convincing:
it reproduced `ARIALTEX.TFT`'s `Tfnt` header and landed a `Texm` magic at
4116, where arithmetic says one belongs, and only then began emitting
maximum-length matches from the wrong place. The size check could not catch
it because the output is truncated to the declared length and then trivially
matches it. **A size check on a truncated decode proves nothing** — what
settled it this time was decoding the atlas and looking at it.

The routine came out of `Ngi32.dll`, and the reason the first search missed
it is worth recording. `rsLoadFast` tests `flags & 0x1e0` — a **mask over the
four "packed" bits** — and hands anything set to `rsLoad`, which switches on
the same masked value: 0 raw, 0x20 transform, 0x40 the plain LZSS, 0x60
transform + LZSS, and above that the Huffman variants. The earlier sweep
looked for the seven storage constants one at a time and never for the mask
over them. The same decoder handles `0x080` by driving the ring through an
adaptive Huffman tree of 627 nodes and starting it at 0xFC4 instead; nothing
ships that way, so `openparkan` does not implement it.

## What is inside

Every one of the 24 sprite members is an ordinary [`Texm`](02-texm.md) once
unpacked — ARGB4444 at 64 × 64, 128 × 128 or 256 × 256 — so it goes straight
through the existing decoder:

```
uv run openparkan ls sprites.lib
uv run openparkan textures sprites.lib --out /tmp/ui --alpha
```

`COCKPIT.TEX` is the radar screen and reticle; `INTERF1.TEX` is window frames,
buttons, the cursor arrow and the check and cross icons.

`gamefont.rlb`'s two are the font and its palette, and both open now.

**`ARIALTEX.TFT`** is a `Tfnt`: a 20-byte header, 256 glyph records of 16
bytes, and an ordinary `Texm` at 4116. A record is `u0`, `u1`, `v0` as texture
coordinates and an `int32` advance, and the two agree — on **all 123** glyphs
the font actually draws, the span `(u1 − u0) × 128` is exactly `advance + 1`.
The other 133 records are a placeholder with an advance of 8. The glyphs sit
in **seven rows 18 pixels apart**, Latin and Cyrillic.

Its atlas is **pixel format 2**, which appears nowhere else in the game: one
byte per pixel, indexing an *external* palette rather than carrying one.

**`PAL.PAL`** is that palette, and it says so. 1024 bytes of BGRA with the
fourth byte always zero, then the literal tag **`Ipol`**, then a 256 × 256
byte table. The table is **symmetric on all 65536 cells** and `table[i][i] ==
i` on 237 of 256 — the other 19 being indices the palette never uses. It is an
interpolation table: given two palette indices it returns the index of their
mixture, which is how an 8-bit renderer blends. Every lit pixel of the font is
index 73, and index 73 is `(255, 255, 255)`, so the glyphs are white and the
engine tints them — and the atlas has **only those two indices**, 2575 pixels
of 73 against 13809 of 0.

```
uv run openparkan font --out font.png
uv run openparkan font --glyphs
```

## Neither archive is opened by the shipped game — *measured*

This is the first thing to know about both files, and it took until the text
pass to notice. **The byte string `gamefont` occurs in no file of the install,
and neither does `sprites`.**

The control is the same search over the other twenty shipped archives, and
every one of them is named somewhere: `Textures.lib` in five files,
`objects.rlb` in 508, `sounds.lib` in 36 mission configs, `Material.lib` in
four, down to `parts.rlb`, `intsys.rlb` and `turrets.rlb`, which only
`objects.rlb` names. `ARIALTEX.TFT` itself is named — in `iron3d.dll` and in
`sys.lib` — but the archive it is fetched from is `sys.lib`, at
`iron3d.dll:0x1005ca97`.

What these two are is the **software renderer's** copy of the 2D half, and the
shipped `Ngi32.dll` has no software renderer. **79 of its 145 exports are dead
stubs**, each a `ret imm16` (some with an `xor eax, eax` first) sized to its own
argument list and folded by the linker onto one of fourteen addresses between
`0x10002590` and `0x10002660`. `vrtTextOut` is `ret 0x18` at `0x10002600`, an
address it shares with `vrtRectangle`, `vrtSetFadeTable`, `vrtStretchNgb` and
`n3dPrimitive`; `ngiSetPalette`, `rsLoadFadeTable`, `rsLoadTexture` and
`rsLoadBitmap` are `ret 0xc` at `0x100025b0`; `vrtPutDib` and 23 others are
`ret 8` at `0x100025a0`. Every `vrt`, `n3d` and `bsp` export is among them.

The control is that the RsLi reader this chapter is about is *not* a stub:
`rsOpenLib` (`0x10019420`), `rsLoadFast` (`0x10019880`), `rsLoad`
(`0x10019900`) and `rsGetInfo` (`0x10019d60`) are real functions, and they are
what the D3D texture loader calls (`0x1000fbd4`, `0x1000fbdd`).

So **nothing in the shipped game reads `PAL.PAL`'s `Ipol` table.** It is the
8-bit blend table of a renderer that was taken out. The D3D font path below
needs no blend table: the glyph's own grey ramp is in the atlas.

## The eleven fonts, and which the game draws with — *read*

`World3D.dll`'s `stdInitGame` takes an archive name, a palette name and a font
name; `iron3d.dll` passes `sys.lib`, `pal.pal` and `ARIALTEX.TFT`
(`0x1005ca97`, `0x1005ca92`, `0x1005ca8d`; the call at `0x1005cadb`).
`sys.lib` is an ordinary NRes with those same two member names, and its
`PAL.PAL` is byte-identical to `gamefont.rlb`'s — but **its `ARIALTEX.TFT` is
a different font**: 21556 bytes against 20532, a header of (8, 7, 8/128, 1)
against (15, 17, 18/128, 1), and an atlas in pixel format **0**, carrying its
own 1024-byte palette rather than borrowing `PAL.PAL`. That one is the
**debug font**: `camGetDebugFont` hands back the
global it is stored in (`World3D.dll:0x10004e50`, `0x1079517c`),
`camPutDebugStr` draws with it (`0x10004e60`), and the loader sets its colour
to `0x000fff0f` on all six vertices (`0x1001363b`) — the bright green debug
text is that constant.

The fonts the interface and the HUD actually draw with are `ui/font.lib`'s
nine, chosen through `ui/menu_resources.cfg`'s font substitutes
([34](34-progression.md)): `gf_`, `tf_` and `mf_` at each of the three screen
sizes are that file's `GAME_FONT`, `TOOL_FONT` and `MENU_FONT`. (It names a
fourth, `HELP_FONT`, that the `fonts` resource has no entry for.)

So **eleven** `Tfnt` ship, and everything below was checked on all eleven.

## The header's four words are the font's metrics — *read*, and *measured*

The 20-byte header is `'Tfnt'` and four words, and the loader copies them into
the font object out of order (`Ngi32.dll:0x1000fbfd`–`0x1000fc1b`), along with
the 4096 bytes of glyph records, which go to `font + 0x38`:

| word | kept at | what it is | getter |
|---|---|---|---|
| 0 | `+0x1038` | the cell a fixed-pitch run gives every glyph (`0x10010e73`) | slot `+0x10`, `0x10010dd0` |
| 1 | `+0x103c` | the glyph's **height**; the cell drawn is one more | slot `+0x0c`, `0x10010d50` |
| 2 | `+0x1048` | that cell's height in **texture coordinates** (`0x10011287`) | — |
| 3 | `+0x1040` | what the pen adds after every glyph's advance | set by slot `+0x14`, `0x10010db0` |

*Measured* on all eleven: word 3 is **1** everywhere; word 2 × the atlas height
is exactly word 1 + 1 — 18 on `gamefont.rlb`'s, 8 on `sys.lib`'s and on
`gf_640`, 13 on `mf_640`, 20 on `mf_1024`; and that same number is the atlas's
**row pitch**, so the rows are packed with nothing between them. The font is
therefore drawn one texel to the pixel in both directions: `(u1 − u0)` × the
atlas width is `advance + 1` on every drawn glyph of all eleven (123, 149 and
165 × 9 of them), and the quad the engine builds is `advance + 1` wide.

## How a glyph is drawn — *read*

The font object is 0x1060 bytes (`0x10007dd0`, the 3D render interface's slot
`+0x58`), its constructor is `0x10010c10` and its vtable `0x10031858` is
installed there at `0x10010c69`:

```
+0x00    vtable
+0x04    the atlas's texture object
+0x08    six ARGB colours, 0xff808080 from the constructor
+0x20    six more, the vertices' specular, zero from the constructor
+0x38    the 256 glyph records, 16 bytes each
+0x1038  the header's four words, as above
+0x1044  the 3D render the font draws through
+0x104c  1 while the translation table applies
+0x1050  the z range, +0x1058 and +0x105c the z and rhw every vertex takes
```

**Text-out is slot `+0x1c`, `0x10010e40`** — `camPutDebugStr` calls it at
`World3D.dll:0x10004ec8` — and it draws one line at the (x, y) it is given, in
whole pixels. Per character it writes **six D3D TL vertices of 32 bytes and
twelve indices**, a triangle strip 0-1-2-3-4-5 expanded to four triangles
(`0x10010f63`), so the glyph is two stacked quads:

| | left column, `tu` = `u0` | right column, `tu` = `u1` |
|---|---|---|
| row 0, `tv` = `v0` | x = X − 0.5, y = Y − 0.5 | x = X − 0.5 + advance + 1 |
| row 1, `tv` = `v0` + word 2 ÷ 2 | y = Y − 0.5 + (word 1 + 1) ÷ 2 | |
| row 2, `tv` = `v0` + word 2 | y = Y − 0.5 + word 1 + 1 | |

The half-pixel is the usual D3D sample offset; the 1.0 added to the right edge
is the literal at `0x10031684` (`0x10011187`). The three rows exist so that the
six colours at `+0x08` can be a gradient down the glyph; `camSetFontColor` and
the loader set all six the same, and the warbot designer's rows do set one,
colour *i* on vertex *i* (`iron3d.dll:0x10046c5e`,
[37-designer.md](37-designer.md#the-rows--read-and-seen)).

**The pen then moves `advance + word 3`** — `0x10011118` adds the header word,
`0x1001113f` adds the record's advance — and the string-width routine (slot
`+0x18`, `0x10010de0`) computes exactly `word 3 × length + Σ advance`
(`0x10010dff`, `0x10010e2a`). With word 3 = 1 on every shipped font, **a glyph
steps its advance plus one**, and since the cell is also `advance + 1` wide the
glyphs tile the line with no gap and no overlap.

*Seen*, and it is worth recording how: a frame of a recording of training
mission 1 has `TSW-1 Warrior` and `Human` in the cockpit's name panels. Taking
each glyph's ink columns out of the atlas and fitting the drawn positions
against the frame's, `gf_1024` at 0.9375 screen pixels per font pixel with the
step `advance + 1` places all twelve runs of `TSW-1 Warrior` to within **0.56
px, mean 0.24**, and all five of `Human` to within 0.50; the same fit with the
step `advance` alone is out by up to 4 px, and `gf_640` at 1.5 or `gf_800` at
1.2 by 4 to 14 px whichever step is used. That also settles which font and
which screen size the recording used — **1024 × 768**, not the 640 × 480 an
earlier round assumed when it measured "MISSION COMPLETE !" on `mf_640` and
concluded the step was the advance alone. It is not; the earlier measurement
was calibrated against the wrong font.

Line spacing is **not the font's**: the routine draws one line, at the y its
caller names, and there is no newline in it. What the font offers a caller is
its height through slot `+0x0c`, which is word 1 — one less than the cell.

## Which byte draws which glyph — *read*, and *measured*

There is no character mapping worth the name. The routine loads the string byte
zero-extended and indexes the 256 records by it (`0x100110e6`, then `shl 4` at
`0x10011100`); the width routine does the same (`0x10010e1a`). **Nothing is
ever replaced by `?`** — every byte reaches a record, and a byte the font has
no glyph for lands on a placeholder that draws nothing and steps the pen its
own advance, which on all eleven fonts is about half the line height.

The one transformation is a **256-entry `int16` table at
`Ngi32.dll:0x10036e50`**, applied only while the font's flag at `+0x104c` is 1
(`0x100110e9`, `0x100110f2`; `0x10010e17`, `0x10010e1f` in the width routine).
It is **Windows-1251 to CP866**:

| from | to | |
|---|---|---|
| 0xC0–0xDF | 0x80–0x9F | А–Я |
| 0xE0–0xEF | 0xA0–0xAF | а–п |
| 0xF0–0xFF | 0xE0–0xEF | р–я |
| 0xA8, 0xB8 | 0xF0, 0xF1 | Ё, ё |

and the identity on the other **190 of 256** entries, ASCII included.

The constructor sets that flag (`0x10010c43`), and the interface's font loader
**clears it on every font it makes**: `services.dll` creates a font through
render slot `+0x58` and immediately calls the font's slot `+0x20`
(`Ngi32.dll:0x10011380`, which writes `+0x104c`) with 0 — at `0x10007cc2` and
again at `0x100099e9`, the two places in that module that make one. So
`ui/font.lib`'s nine are indexed by the raw byte, and the table is there for
the CP866 fonts.

The data says the same from the other side. *Measured* over the drawn records:

- the nine `ui/font.lib` fonts draw an identical set of **165** glyphs, of
  which 79 are above 0x7f — **0xC0–0xFF solid**, plus 0x80, 0x82, 0x85, 0x87,
  0x8A, 0x8C–0x8E, 0x90–0x92, 0x95, 0xA0, 0xA5 and 0xAE. That is Windows-1251's
  Cyrillic block and its punctuation, and **not** CP866's, which would put
  А–Я at 0x80.
- `sys.lib`'s `ARIALTEX.TFT` draws 64 above 0x7f and `gamefont.rlb`'s 56, and
  both draw **only** inside 0x80–0xAF and 0xE0–0xEF — CP866's places, and
  nothing in 0xB0–0xDF or 0xF2–0xFF.

And the strings the game has to draw are Windows-1251. *Measured* over the
install's text: of the **24740** strings in the 112 shipped text resources —
every mission's `mission.cfg`, `briefing.cfg`, `messages.cfg` and `Mistips.mis`,
the six `ui/*.cfg`, the `.man`, `.tbl`, `.lst`, `.dsc` and `.ini` tables, and
`objects.dlb`'s 395 part descriptions — **none carries a byte above 0x7f**:
this is the English release and its text is ASCII. The displayed prose lives in
`DATA/TextRes.dll`'s 13 `STRINGTABLE` leaves, fetched with `LoadStringA`
(imported by `iron3d.dll` and `services.dll`), so the byte the font sees is the
system code page's. Of those **173** strings **3** hold a character above
U+007F, and one of them is `U+00C0` in `"Àskold"` — a Cyrillic **А** left
behind by the translation, and 0xC0 is А in Windows-1251, not in CP866. *Seen* as an A in
"Let's Play - Parkan: Iron Strategy, Part 1" (9_rcJkRzgZQ, 5:33 to 5:44), the first subtitle of
C01 M02.

## How the text is coloured — *read*

The colour is the vertices' **diffuse**, set through slot `+0x08`
(`0x10010cc0`), which takes two arrays of six dwords: the first becomes the six
diffuse colours at `+0x08` with `0xff000000` ORed in, the second the six
speculars at `+0x20` verbatim. `camSetFontColor` fills the first with one value
and the second with zeros (`World3D.dll:0x10004f00`), as does the loader with
`0x000fff0f`.

Before it draws, text-out hands the atlas to the render's slot `+0x78`
(`0x10008750`) with **phase 8** (`0x100110a4`), and phase 8 is record 13 of
`Ngi32.dll`'s phase table at `0x10036a30` (`0x10036c6c`), whose 25
`{stage, state, value}` triples at `0x10034a00` decode to:

| | |
|---|---|
| stage 0 colour | `MODULATE` of `TEXTURE` by `DIFFUSE` |
| stage 0 alpha | `SELECTARG1` — the texture's alone |
| stages 1–7 | `COLOROP` and `ALPHAOP` `DISABLE` |
| filters | `MAGFILTER` and `MINFILTER` `POINT`, `MIPFILTER` `NONE` — from filter class 8 at `0x10036e20`, the only class the record admits |
| alpha test | `ALPHATESTENABLE` 1, `ALPHAFUNC` `GREATEREQUAL`; the reference is the device's 1 ([07](07-objects.md)) |

and the draw itself (`0x10007b40`) sets `CULLMODE` to `NONE` and toggles
`CLIPPING` (render state 136) by whether the whole run fits the clip rectangle
— `0xd` when it does, `0xc` when it does not — then draws a `TRIANGLELIST`.

So **the run's colour multiplies the atlas; it does not replace it**, and there
is no alpha blending in the record at all. What keeps the cell's background off
the screen is the alpha test, and what gives the atlas an alpha is a header bit:
every one of the eleven fonts has `0x1000000` in its `Texm` header at `+0x14`,
which is one of the four things that put a texture on an **alpha surface**
(`0x1000fe39`), and there the palette's **index 0 is cleared to alpha 0**
(`0x1000f698`) while 1–255 are made opaque (`0x1000f6b0`). Index 0 is the
corner pixel of all eleven atlases and the background of every glyph cell.
([02-texm.md](02-texm.md#what-the-loader-does-with-alpha--read-and-measured)
says no shipped texture sets that bit; that is true of `Textures.lib` and
`Material.lib`, and the eleven fonts are the exception.)

So the glyph is drawn as **its own shading times the run's colour**, written
opaque, with index 0 dropped. That shading is not anti-aliasing: *measured*, an
atlas uses **2 to 5 indices**, index 0 always among them and always its corner
pixel, and the two that carry the glyph are 254 and 51, whose palette colours
are the white `(255, 255, 255)` and the dark grey `(64, 64, 64)` — a white body
and a **shadow at a quarter of it**, on **7 of the 11**. Multiplied by the
run's colour the shadow comes out a quarter-strength shade of the same hue,
which is what a recording of Mission 01's win shows. The other four have no
shadow: the three `tf_` tool fonts are white alone, and `gamefont.rlb`'s own
has 0 and 73, where 73 is also white.

Nothing converts out of display space anywhere along that path ([05](05-engine.md)).

## Where a caller puts the next line — *read*, and *measured*

**Each control steps its own lines, by the font's height and a constant of its
own.** Text-out draws one line, and the interface draws it through the GUI
server's text call (`services.dll:0x10001cf0`), which sets the colour and calls
the font's slot `+0x1c` once (`0x10001dce`): neither knows of a second line. A
control that stacks lines asks the font for its height, slot `+0x0c`, which
answers the header's word 1 (`0x10010d50`, `+0x103c`) — one less than the
cell — adds its constant, divides by the vertical scale and rounds.

*Read*, every call in `iron3d.dll` of that shape: a COM slot-3 call with the
interface pushed alone, its answer then used as a number. There are **36**. The
two already read elsewhere are among them, the message box's `+ 2`
(`0x1007ff32`) and the briefing's `+ 1` (`0x10031763`), and they are the
control: the search tells a 1 from a 2. By what they do with the height:

| stacks lines by | callers |
|---|---|
| height + 1, the cell | 6: the briefing's subtitles (`0x10031763`); the research panel's descendants (`0x10089213`); the designer's three-line hint (`0x1004fb8b`); a pair of lines (`0x1006c27a`) and a text wrapped 640 wide by the message box's wrap (`0x1006c327`, `0x10093140`), whose screens are not named here; the debug console, from the height its constructor keeps at its `+0x58` (`0x10059754`, stepped at `0x10059afa`) |
| height + 2 | 7: the message box (`0x1007ff32`); the unit lines, from height + 3 below their name (`0x1006fc74`, [37](37-designer.md)); the factory panel's two lines (`0x10097a47`); the outcome panel (`0x1009fab7`, [34](34-progression.md)); the designer's part-box rows (`0x1006fa09`); a list of up to 17 lines from y 460 up (`0x1006a0a5`); the debug overlay, in pixels (`0x1005a4c6`) |
| 1.5 × the height | 1: a `MENU_FONT` list from y 180 (`0x100114d3`, the 1.5 at `0x100e4cd0`) |
| the height × a per-cent of the line's own | 1: the help screen's list (`0x1006bbb7` in `0x1006bb10`): a line of words steps the height × its per-cent ÷ 100, truncated, 100 or 150 (`0x1006bea0`) |
| one line, or a box | 21: a label at height + 1 or + 2 above something (`0x10074695`, `0x10078216`, `0x10034ce5`), the map's label box (`0x1007476f`), a tooltip box and its like at height + 8 (`0x1009b9b6`, `0x10014630`); the loading screen's *Loading...*, height + 7 over the centre line (`0x10069d97`, [43](43-shell.md#the-loading-screen--read-and-seen)); a caret, the save slot's the cell high (`0x100661d0`) and the menus' edit box's from 0.63 of the height down to it (`0x10015264`); and **twelve that centre a line in a row** — the menus' seven row draws (`0x10015130`–`0x1001f9cb`), the two pen primitives every compound piece's words go through (`0x1009a02e`, `0x1009a452`), the designer's name field and load row (`0x10045658`, `0x10046006`) and a network game's score table (`0x1006b4e7`), [below](#where-a-line-stands-in-a-row--read-measured-and-seen) |

Two controls step by a figure that is not the font's at all: the objectives
screen by 20 ([35](35-hud.md)) and the wingman panel by 19. **So the cell is
the step of 6 of the 15 that stack by the height, and height + 2 of 7.** Every
one of the 36 is followed; the ten a first pass left are in the table's rows
above.

*Seen*, twice, at 1024 × 768, where `gf_1024`'s height is 11 and the scale 1.6:
the message box's lines are 8 apart ([35](35-hud.md#the-message-box--read-and-measured))
and the unit box's 8 ([41](41-commander.md#the-box)), round(13 ÷ 1.6); the
cell's 12 would set them 9 apart. The engine had read "the font's height" in
these places as the cell, and set every one of its stacked lines a pixel too far
apart; its controls ask for the height now, and add their own constant.

### Where a line stands in a row — *read*, *measured* and *seen*

**A row centres its words by the font's height too, not by the cell.** Twelve of
the 36 put one line in a row, and every one takes half of the row's height less
the font's:

- **The two pen primitives** that put words in a compound piece — the text box
  (`0x10099f60`) and the bar (`0x1009a380`), through which go the weapons list, the
  wingman lines and their order rows, the commander's unit and building rows and its
  order menu, the factory's header, resource rows and panel, the research rows, the
  satellite map's title and the line under it, the help screen's tabs and the game
  menu's title, buttons and save slots — take the piece's height from its sprite's
  `+0x88` (`0x1008f867`, the `height` of `ui/compaund.cfg`), less the font's height,
  halve it with a signed shift, multiply it by the vertical scale and round it
  (`0x1009a02e`–`0x1009a0b0`; `0x1009a452`–`0x1009a4cb`). The result is added to the
  row's top, in the GUI server's units, which the server scales again
  (`services.dll:0x10001da9`). *Measured*: **33 of the file's 39 pieces are 19
  high**, the other six the frame's corners and edges, so the words stand
  trunc((19 − 7) ÷ 2) = **6** down on `gf_640`; `gf_800`'s height of 9 and
  `gf_1024`'s of 11 give 5 × 1.25 and 4 × 1.6, which round to 6 as well.
- **The menus' rows** (the seven at `0x10015130`–`0x1001f9cb`: the title, the
  button, the choice and the volume, the switch, a command's row and the edit box,
  [43](43-shell.md#how-a-row-is-built--read-and-seen)) do the same over a row 25
  high in `MENU_FONT`: round(sy × trunc((25 − h) ÷ 2)). That is 6 at 640 × 480,
  (25 − 12) ÷ 2, and 5 at 1024 × 768, `mf_1024`'s 19 leaving 3, which the scale
  makes 4.8.
- **The designer's two** do it in their own code. A load row puts its label
  trunc((21 − h) ÷ 2) down, **7**, and 320 less half its width, truncated
  (`0x10046006`–`0x10046069`); the name field puts its text half of its 20 less h ÷
  sy down and half of its 100 less the text's width across, each **rounded to
  even** (`0x10045658`–`0x10045711`), and its caret trunc((20 − h) ÷ 2) in from
  the field's top and foot (`0x10045742`–`0x100457e6`).
- **A network game's score table** (`0x1006b470`, drawn in the objectives
  screen's place while the game object's `+0xe4` is set) puts its names
  trunc((32 − round(h ÷ sy)) ÷ 2) down rows 32 high (`0x1006b4e7`–`0x1006b61c`).

The one that is not a centring is a caret: the save slot's is the cell high,
round((h + 1) ÷ sy) (`0x100661d0`–`0x100661fe`), from the text's top, and the GUI
server's filled rectangle takes its corners as they are (`0x10001c67`).

That mixes units — a height in the font's pixels taken from a row in the page's,
and the difference scaled twice — so it is not the cell's middle at any size in
general. On the 19-high pieces the 6 units are half a unit under the middle of
`gf_640`'s cell of 8, 5.5, and at 1024 × 768 9.6 pixels where `gf_1024`'s cell of
12 has its middle at 9.2. On the menus' rows of 25 the two agree at 640 × 480, 6,
and part at 1024 × 768: 8 pixels against 10.

*Seen* at 1024 × 768, in a frame of training mission 1's recording at 150 s
(960 × 720, 0.9375 of the game's pixels): `gf_1024`'s capitals and figures are
white on rows 1 to 10 of their 12-row cell, so 6 units down puts the weapons
list's first row's ink on the game's pixels 11 to 20 and the second's on 41 to 50,
which are the frame's rows 10 to 19 and 38 to 47 — and those are the rows its ink
is on. The engine's figure until now, the cell's middle truncated to 5 units,
puts them on 8 to 17 and 36 to 45, and 7 units on 11 to 20; the frame has no ink
on rows 8, 9, 36 or 37, and a strong row on 10.

The engine had centred the cell in every one of these: its cockpit's words stood
a unit too high in each 19-high piece, the designer's load rows a unit too high,
and the save slot's caret a unit too tall. They take the height now; the menus'
rows take the game's figure where the words are drawn at a size of the game's
own, and keep the cell in the middle where they grow with the page.

### Where a row puts its words across — *read*, and *measured*

**Three roundings, not one.** Across, the two pen primitives part, and the code that
centres its own words does a third thing:

- **The text box** (`0x10099f60`) takes the words' width over the horizontal scale
  from the box's width, halves it and rounds it by `fistp`, to the nearest and a half
  to even, and adds that to the pen (`0x1009a06c`–`0x1009a08b`). A box given no width
  makes itself 1.1 times the words, rounded (`0x1009a056`–`0x1009a068`).
- **The bar** (`0x1009a380`) takes the bar's width times the scale, rounded, less the
  words in pixels, and halves it with `cdq`, `sub`, `sar` (`0x1009a491`–`0x1009a4ae`),
  which truncates toward zero; that over the scale is added to the pen and rounded
  (`0x1009a5f7`–`0x1009a608`). At the layout's scale of 1 it is the truncated half: a
  half dropped, and words wider than the bar standing half their excess out, rounded
  toward it.
- **The gauges, the panels and the designer** centre their own words and round the
  whole place: `fistp` of x plus half the room less the words. The altitude and the
  speed, 28 wide from 226 and 388 (`0x1003f787`–`0x1003f799`, `0x1003fa19`–`0x1003fa2b`);
  the radar's range figure, 37 from 303 (`0x100406b4`–`0x100406c6`); a panel's name and
  status, 138 from its edge, and its range, 31 from 112 (`0x100423a5`–`0x100423b5`,
  `0x1004247c`–`0x1004248c`, `0x10042638`–`0x1004264a`); the designer's four prompts, 320
  less half the words rounded (`0x1004fd80`, `0x1004ff1c`, `0x100500bd`, `0x10050310`), and
  its hint, 325 less the words over twice the scale, rounded (`0x1004fa42`–`0x1004fa52`,
  `0x1004fbe5`–`0x1004fbfc`). From an even x that is the box's place; the range figure's
  303 is odd, and a half there goes left where the box's would go right.

*Read*, every caller: the text box has 16 and the bar 12, and each pushes its width.

| | callers, by the width pushed |
|---|---|
| text box | the game menu's button, its rectangle less 10 (`0x10065ed0`); its slots, its title bar and the save page's title, 215 (`0x10066137`, `0x100668fa`, `0x10066e0a`); the help screen's tabs, 179 (`0x10067dfd`); the Ore and Energy rows' values, 35 (`0x1006d73c`, `0x1006d820`); the satellite map's title, 226, and two empty boxes, 19 and 57 (`0x1007393a`, `0x10073b30`, `0x10073e9b`); the order menu's strip, 158 (`0x1007b2a0`); the commander's page header, 278 (`0x10083b13`); the number of a wingman order row, a wingman line and a gun, 12 (`0x1009c914`, `0x1009da71`, `0x1009d4f6`), and a gun's rounds, 24 (`0x1009d552`) |
| bar | the Ore and Energy rows' labels, 205 (`0x1006d78c`, `0x1006d87c`); the line under the commander's map, 183 (`0x10073bff`, `0x10073dd7`, `0x10073f7f`); a research row, 262 (`0x1008871a`); a unit row, 248 (`0x10095db4`); a building row, to x 354 (`0x10096520`); the factory panel's progress, 136 (`0x1009772f`); an order row, 247 in the commander's menu and 150 in the wingmen's (`0x1009c8dc`, `0x1009c973`, both to `0x1009c980`); a wingman line's name, 135 (`0x1009db77`); and a gun's name, 120 (`0x1009d59b`) |

*Measured*, on Mission 01's weapons list in `GAME_FONT`: the keys, 4, 6, 7 and 6 wide in
their boxes of 12 from x 623, stand at 627, 626, 625 and 626; the rounds in theirs of 24
from 580, `" 500"` at 579, `" 150"` at 580, `INF` at 584 and the missiles' `"   4"`, 21
wide, at **582** — 1.5 rounded to 2, where a truncation puts it at 581; and the names in the
bar of 120 from 445, `AWB MISSILE`, 69 wide, at 470, 25.5 truncated.

The engine had one centring for all of them, the whole place truncated, which is the bar's
for words no wider than it and a unit left of the box's and the gauges' wherever a half is
rounded up. Each site now does as its caller does (`cockpit::box_left`, `bar_left`,
`rounded_left`), and the designer's hint, which floored, rounds.

## Not resolved

- ~~**Where a caller of text-out puts the next line.** The font offers its height
  and the routine draws one line; which of the interface's text controls stacks
  lines by the height, by the height plus one, or by something of its own is not
  read. On all eleven fonts the atlas's row pitch is the cell height, so a line
  set at the cell leaves no gap.~~ **Read**: each control adds a constant of its
  own to the height the font's slot `+0x0c` answers, which is one less than the
  cell: of the 36 such calls in `iron3d.dll`, 5 stack lines at height + 1, the
  cell, 7 at height + 2 and 1 at 1.5 × the height, 13 place one line or a box,
  and 10 are not followed
  ([Where a caller puts the next line](#where-a-caller-puts-the-next-line--read-and-measured)).
- ~~**The ten callers not followed, and the rows that centre a line.** Of the 36,
  ten were not followed, and the engine centred a line in a row by the cell where
  the game's centring reads take the height.~~ **Read, measured and seen**: the ten
  are the two pen primitives, the designer's field and load row, the save slot's
  and the menus' edit box's carets, the debug console, the loading screen, a
  network game's score table and the help screen's list. Every row takes half its
  height less the font's height, truncated and scaled: 6 units on the 19-high
  pieces at each of the three screen sizes, 7 on the designer's load rows; a frame
  of training mission 1 shows the weapons list's names 6 down
  ([Where a line stands in a row](#where-a-line-stands-in-a-row--read-measured-and-seen)).
- ~~**Where a row puts its words across.** The text box primitive rounds half of the
  box's width less the words' over sx to even (`0x1009a07f`–`0x1009a08b`), the bar
  truncates half of the box's width times sx, rounded, less the words', in pixels,
  and divides it by sx (`0x1009a491`–`0x1009a4ae`, `0x1009a5f7`–`0x1009a608`), and
  the designer's load row takes 320 less half the words' width truncated
  (`0x10046052`–`0x10046060`), which the engine now does; the engine's `centred`
  truncates for the other two, so a box whose half-difference ends in .5 on an odd
  whole number puts its words a unit left of the game's. Not set against the
  engine site by site.~~ **Read, site by site**: of the engine's 31 centred lines, 11 stand
  for the text box's 16 callers, which round the half to even, 11 for the bar's 12, which
  truncate it, and 8 for code that centres its own words and rounds the whole place to
  even — the altitude and speed gauges, a panel's name, status and range, and the
  designer's prompts; one more, why a save failed, is the engine's own. With the radar's
  range figure and the designer's hint, which the engine had rounded away from zero and
  floored, they are the game's now. Mission 01's missiles'
  rounds, `"   4"`, stand at 582, a unit right of where truncating put them
  ([Where a row puts its words across](#where-a-row-puts-its-words-across--read-and-measured)).
- **The fixed-pitch and justified modes.** Text-out takes a cell width and a
  flag (`0x10010e63`–`0x10010eae`, `[esp+0x13]`) and will centre each glyph in a
  cell of at least header word 0; which callers pass them is not read.
- **What `sprites.lib` was for.** Its 24 members decode, but with nothing in the
  install naming the archive, which of them the software build drew where is a
  question about a renderer that is not in this game.

## Prior art

fparkan's [RsLi reference](https://fparkan.popov.link/reference/rsli/) named
the format and gave the entry layout and the list of storage methods, which is
what turned a high-entropy blob into a specific question. The keystream is not
in it; that came out of `Ngi32.dll`. As always with fparkan, everything was
checked against the shipped data — see [09-method.md](09-method.md).
