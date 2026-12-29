# History

## Closed on this page

- **Q:** **Where a caller of text-out puts the next line.** The font offers its height
  and the routine draws one line; which of the interface's text controls stacks
  lines by the height, by the height plus one, or by something of its own is not
  read. On all eleven fonts the atlas's row pitch is the cell height, so a line
  set at the cell leaves no gap.

  **A:** **Read**: each control adds a constant of its
  own to the height the font's slot `+0x0c` answers, which is one less than the
  cell: of the 36 such calls in `iron3d.dll`, 5 stack lines at height + 1, the
  cell, 7 at height + 2 and 1 at 1.5 × the height, 13 place one line or a box,
  and 10 are not followed
  ([Where a caller puts the next line](evidence.md#where-a-caller-puts-the-next-line)).

- **Q:** **The ten callers not followed, and the rows that centre a line.** Of the 36,
  ten were not followed, and the engine centred a line in a row by the cell where
  the game's centring reads take the height.

  **A:** **Read, measured and seen**: the ten
  are the two pen primitives, the designer's field and load row, the save slot's
  and the menus' edit box's carets, the debug console, the loading screen, a
  network game's score table and the help screen's list. Every row takes half its
  height less the font's height, truncated and scaled: 6 units on the 19-high
  pieces at each of the three screen sizes, 7 on the designer's load rows; a frame
  of training mission 1 shows the weapons list's names 6 down
  ([Where a line stands in a row](evidence.md#where-a-line-stands-in-a-row)).

- **Q:** **Where a row puts its words across.** The text box primitive rounds half of the
  box's width less the words' over sx to even (`0x1009a07f`–`0x1009a08b`), the bar
  truncates half of the box's width times sx, rounded, less the words', in pixels,
  and divides it by sx (`0x1009a491`–`0x1009a4ae`, `0x1009a5f7`–`0x1009a608`), and
  the designer's load row takes 320 less half the words' width truncated
  (`0x10046052`–`0x10046060`), which the engine now does; the engine's `centred`
  truncates for the other two, so a box whose half-difference ends in .5 on an odd
  whole number puts its words a unit left of the game's. Not set against the
  engine site by site.

  **A:** **Read, site by site**: of the engine's 31 centred lines, 11 stand
  for the text box's 16 callers, which round the half to even, 11 for the bar's 12, which
  truncate it, and 8 for code that centres its own words and rounds the whole place to
  even — the altitude and speed gauges, a panel's name, status and range, and the
  designer's prompts; one more, why a save failed, is the engine's own. With the radar's
  range figure and the designer's hint, which the engine had rounded away from zero and
  floored, they are the game's now. Mission 01's missiles'
  rounds, `"   4"`, stand at 582, a unit right of where truncating put them
  ([Where a row puts its words across](evidence.md#where-a-row-puts-its-words-across)).

## Closed from the queue

### Files and formats

- **Q:** [M5] How the game turns a string's characters into the font's glyph indices

  **A:** closed
  2026-09-20, **and the engine was wrong**. **The game does not map characters at all**: `Ngi32.dll`'s
  text-out (`0x10010e40`) loads each string byte zero-extended and indexes the 256 records at
  `font+0x38` by it, and the width routine does the same. **Nothing is ever replaced by `?`**, which the
  stand-in had guessed. The one transformation is a 256-entry `int16` table at **`0x10036e50`**, applied
  only while the font's flag at `+0x104c` is 1, and it is **Windows-1251 → CP866** — *re-read and
  round-tripped by the coordinator through Python's own codecs: **0 disagreements** across 0xC0–0xFF
  plus Ё/ё, and **190 of 256** entries are the identity.* The constructor sets the flag and
  `services.dll` clears it on every font it makes. *Measured*: the nine `ui/font.lib` fonts draw **79**
  glyphs above 0x7f while `sys.lib`'s and `gamefont.rlb`'s draw **64** and **56**; and of **24740**
  strings in 112 shipped text resources **none** carries a byte above 0x7f, this being the English
  release ([12-rsli](README.md)).

- **Q:** [M5] How tall a glyph is drawn, how far apart lines are, and how far the pen moves after a
  glyph

  **A:** closed 2026-09-20 for the glyph and the pen, **narrowed for the spacing**, and **the engine
  was wrong on the pen**. The header's four words are the metrics, copied into the font object *out of
  order*: the fixed-pitch cell, the glyph **height**, that height in texture coordinates, and **what the
  pen adds after every glyph's advance**. *Re-measured by the coordinator over every font the archives
  hold*: the pen extra is **1 on all of them**, and the texture-coordinate height × the atlas height is
  **exactly height + 1** on all of them (8, 10, 12, 13, 16, 20, and 18 on `gamefont.rlb`'s) — which is
  also the atlas's row pitch, so the font is drawn **one texel to the pixel**. The pen therefore moves
  **advance + 1**, and the engine had been moving it by the advance alone, overlapping glyphs by a
  pixel. **A premise of an earlier round is corrected**: the recording measurement that justified the
  old row was **miscalibrated** — it assumed `mf_640` at 640 × 480 where the recording is **1024 ×
  768**; refitting against `gf_1024` places all twelve runs of "TSW-1 Warrior" to within **0.56 px**
  with `advance + 1`, while the advance alone is out by up to 4 px. **Line spacing is not the font's**:
  the routine draws one line at the y its caller names, and that is the one row left standing
  ([12-rsli](README.md)).

- **Q:** [M5] How the game draws its font: its 8-bit blend table and the text's colour

  **A:** closed
  2026-09-20, **and the engine was wrong**. Text draws through **phase 8**, whose state record sets
  stage 0 colour to **`MODULATE(TEXTURE, DIFFUSE)`**, stage 0 alpha to the texture's, point filtering
  and no mip, and the alpha test on at `GREATEREQUAL` against reference 1 — **so the run's colour
  multiplies the atlas, it does not replace it**, and the key is the atlas's own alpha. All eleven fonts
  set `0x1000000` in their `Texm` header's `+0x14`, the alpha-surface bit, where **palette index 0 is
  cleared to alpha 0** and 1–255 made opaque; an atlas uses 2 to 5 indices, 0 always its corner, so 7 of
  the 11 draw a white body and a shadow a quarter as bright. Nothing converts out of display space.
  **And the `Ipol` blend table is dead**: it is the 8-bit renderer's, and **79 of `Ngi32`'s 145 exports
  are stubs** folded onto fourteen addresses — `vrtTextOut` is a bare `ret 0x18` — against the control
  that `rsOpenLib`, `rsLoadFast`, `rsLoad` and `rsGetInfo` are real and the Direct3D texture loader
  calls them. A negative worth its own line came with it: **nothing in the install opens `gamefont.rlb`,
  and nothing opens `sprites.lib`** — the byte strings occur in no file, against the control that every
  one of the other twenty archives' names does occur somewhere. The game's on-screen text is
  `ui/font.lib`'s nine ([12-rsli](README.md)).

- **Q:** [M5] Where a caller of text-out puts the next line: the font gives its height and the
  routine draws one line

  **A:** (a stand-in row with no line here) — closed 2026-11-10, read, measured
  and seen, **and the engine was wrong.** Text-out draws one line and the GUI server calls it once a
  line (`services.dll:0x10001dce`); a control that stacks lines asks the font's slot `+0x0c`, which
  answers header word 1 (`Ngi32.dll:0x10010d50`), **one less than the glyph cell**, and adds a
  constant of its own. Of the **36** calls of that shape in `iron3d.dll`, 5 step by height + 1, the
  cell — the briefing's subtitles, the research box's descendants, the designer's hint and two more;
  7 by height + 2 — the message box, the unit lines, the factory panel, the outcome panel, the part
  box, a 17-line list and the debug overlay; 1 by 1.5 × the height, a `MENU_FONT` list; 13 place one
  line or a box; and 10 are not followed. The control is the two sites already read, the message
  box's + 2 (`0x1007ff32`) and the briefing's + 1 (`0x10031763`), both found, so the search tells +
  1 from + 2. The objectives screen and the wingman panel step by fixed figures and ask no font.
  *Seen*: the message box's and the unit box's lines are 8 apart at 1024 × 768, round((11 + 2) ÷
  1.6), where the cell would give 9. The engine took the font's height for the cell, so its stacked
  lines stood a pixel too far apart in seven controls and two boxes stood a pixel too tall;
  `GameFont::height()` is header word 1 now, each control adds its read constant, and the stand-in
  row is gone. The ten not followed, and the rows the engine still centres by the cell, are queued
  ([12-rsli](evidence.md#where-a-caller-puts-the-next-line)).

- **Q:** The ten text-out callers not followed, and the rows that centre a line

  **A:** closed
  2026-12-18, read, measured and *seen*, **and the engine wrong**. The ten are placed: of the 36
  calls that ask the font's height and draw, 6 step their lines by the cell, 7 by the height and 2, 1
  by 1.5 heights, 1 by a per-cent of the height, and 21 place one line or a box. Twelve centre a line
  in a row by the font's height, half the row's height less the height truncated, times sy, rounded:
  the text box's and the bar's pens (`iron3d.dll:0x1009a02e`, `0x1009a452`), the shell's seven row
  draws, the designer's load row and name field, and a network game's score table. Every compound
  piece is 19 high, 33 of 39 and the other six frame parts, which puts the words 6 units down at 640,
  800 and 1024 alike, where the engine took the cell's middle, 5; training mission 1's frame at 150 s
  puts the weapons list's ink on rows 10–19 and 38–47, which 6 fits and 5 and 7 do not. The engine
  now stands every 19-high row's words by `Ink::piece_down` — the weapons list, the wingmen, the
  commander, the factory, the research box, the map, the help tabs and the game menu — the
  designer's load rows 7 down at x 320 less half the width truncated, its name field rounded to even,
  the save slot's caret a cell high (`0x100661d0`), and the shell's `text_at` the game's figure where
  its font is drawn at scale 1, 8 px at 1024 × 768 where it drew 10. Two tests that failed before pin
  it. Its remainder, the text box rounding across to even where the engine truncates, is queued
  ([12-rsli](evidence.md#where-a-line-stands-in-a-row)).

- **Q:** Which of the engine's centred rows are the game's text box, which rounds its words' place
  across to even, and which its bar, which truncates

  **A:** closed 2026-12-20, read, **the engine wrong
  and fixed**. All 16 callers of the text box (`iron3d.dll:0x10099f60`) round half the room left over
  to even, through `fistp` under the processor's rounding to nearest (`0x1009a07f`–`0x1009a08b`), and
  all 12 of the bar truncate, `cdq` and `sar` (`0x1009a491`–`0x1009a4ae`, `0x1009a5f7`–`0x1009a608`);
  the gauges, the panels and the designer's prompts centre their own words and round the whole place
  to even. Of the engine's sites, 11 now take `Ink::boxed`, 11 `Ink::barred` and 8 a rounding
  `Ink::centred`, one, why a save failed, being the engine's own text; the radar's range figure, which
  rounded away from zero, and the designer's hint, which floored, are fixed too. Mission 01's missile
  rounds, `"   4"`, stand at 582 where they stood at 581
  ([12-rsli](evidence.md#where-a-row-puts-its-words-across)).
  *Coordinator re-read*: the halving, `fistp` and the `cdq`/`sar` at `0x1009a07f`–`0x1009a0a2`.

## Readings since corrected

- **Was:** the offset of an LZSS match is a distance back. The bit packing was right the first time, and the
  decode gave `ARIALTEX.TFT`'s `Tfnt` header and a `Texm` magic at 4116 before it went wrong. The size check
  could not catch it, because the output is cut to the declared length.

  **Now:** 2026-09-09: it is an absolute index into the ring, which starts filled with spaces and is written from
  0xFEE. Decoding the atlas and looking at it settled it. The first search for the routine missed it, looking for
  the seven storage constants one at a time and never for the mask over them, `flags & 0x1e0`
  ([The LZSS](evidence.md#the-lzss)).

- **Was:** the pen steps a glyph's advance alone, from *"MISSION COMPLETE !"* measured in a recording on `mf_640`,
  which took it for 640 × 480.

  **Now:** 2026-09-20: it steps the advance and one more. The recording is at 1024 × 768, so that measurement was
  set against the wrong font ([How a glyph is drawn](evidence.md#how-a-glyph-is-drawn)).

- **Was:** openparkan stacked its lines and centred its rows by the glyph's cell, and centred words across in one
  way everywhere, the whole place truncated.

  **Now:** the lines since 2026-11-10 and the rows since 2026-12-18 go by the font's height, one less than the
  cell: the cockpit's words had stood a unit too high in each 19-high piece, the designer's load rows a unit too
  high, and the save slot's caret a unit too tall. Across, each site has rounded as its caller does since
  2026-12-20; the bar's way was right for words no wider than it, and a unit left of the box's and the gauges'
  wherever a half is rounded up
  ([Where a caller puts the next line](evidence.md#where-a-caller-puts-the-next-line),
  [Where a row puts its words across](evidence.md#where-a-row-puts-its-words-across)).

- **Was:** of the callers that step by the cell, the pair of lines at `iron3d.dll:0x1006c27a` and the wrapped text at
  `0x1006c327` belong to screens not named.

  **Now:** 2026-12-18: they are the help screen's two drawers, a pair of a command and its key, and a plain line
  ([35-hud](../35-hud/evidence/screens.md#the-controls-page)).
