# History

## Closed on this page

- **Q:** What the driven unit's property flag bit `0x8` gates while the designer is
  open

  **A:** **read**: the flag word is the game camera's (`CCamera` `+0x164`), not
  a unit's, and bit 8 makes its frame render skip the world
  (`Terrain.dll:0x100845e5`, `0x100846fb`), so the world is not drawn behind the
  designer and nothing is paused by it ([Opening and closing](evidence.md#opening-and-closing)).


  **Q:** Still open: what the game object's `+0x08` value 4 is, and what the word's
  bit 1 does.

  **A:** **Read**: `+0x08` is the game's state word and 4 is *playing*
  ([34-progression](../34-progression/evidence/objectives.md#after-the-outcome)), so
  the designer takes the mouse and Esc only until the mission is won or lost; and
  bit 1 is the view's "placed by the eye", read only by `Control.dll`'s first-person
  eye (`0x100234ec`), which the 9 leaves on ([Opening and closing](evidence.md#opening-and-closing)).

- **Q:** The condition under which fitting a chassis enables Armour (`0x10052491`).

  **A:** **Read**: the chassis gives the Armour tab a row, an `i_arm_`-labelled slot —
  the count the slot loop keeps (zeroed at `0x10051fe4`, raised at
  `0x100521a8`); Turrets and Internal systems take the same test on their own
  counts ([Which tab and row a fit leaves](evidence.md#which-tab-and-row-a-fit-leaves)).

- **Q:** How the font's colour slot turns a row's colour set into its text.

  **A:** **Read**:
  one colour a glyph vertex, top, halfway and foot, a gradient down the glyph —
  `0xffc8c8c8`, white, `0xffc8c8c8` on a selected row, `0xff323296`, white,
  `0xff9696fa` on the rest ([The rows](evidence.md#the-rows);
  [12-rsli](../12-rsli/evidence.md#how-the-text-is-coloured)).

- **Q:** The load list's rows, scroll control and loading, beyond their outline.

  **A:** **Read**: `stdGetValidRobots` lists the `units/*.dat` that read as designs, fit
  the factory's size and are all researched; names holding `bld_unit_`,
  `view_unit_` or `temp_unit` are passed over; four 242 × 21 rows from (200, 320)
  and a scroll control at y 410; a picked file's parts are fitted again in its own
  order, and both panels turn to Chassis. The name field is read with it: 16
  characters in (270, 410)–(370, 430), magenta while typing, saved when the typing
  stops ([The buttons](evidence.md#the-buttons)).

- **Q:** Who fills the recent projects' count (`+0xb8e0`)

  **A:** already **read** in
  [36-factory](../36-factory/evidence.md#projects) and
  [23-economy](../23-economy/evidence/mission-03.md#what-prebuild-does): the filled
  slots, counted again at each push to the front, by an accepted design and by
  `prebuild` ([The buttons](evidence.md#the-buttons)).

  **Q:** Still open: the kinds
  2 and 3 (`fr_`, `a_`): which screen opens the designer for them.

  **A:** **Read**:
  none. The factory's call at `0x1009810a` is the only one to the open, with kind 1,
  and the kind's other writers only zero it ([Opening and closing](evidence.md#opening-and-closing)).

- **Q:** The tooltip's box and timing (`0x1009bbc0`, [35-hud](../35-hud/evidence/screens.md#who-draws-it-and-what-it-hides)).

  **A:** **Read**: it shows after the cursor has held within 2 pixels for more than
  250 ms (`0x1009bc20`), a box of the text plus 8 each way, pale yellow
  `0xfff5f596` outlined black, the text black, 16 below the cursor and turned
  left or up at the screen's edges (`0x1009b970`; [The buttons](evidence.md#the-buttons)).

- **Q:** The destination panel's takt (`0x1004cd00`).

  **A:** Its draw is **read**: `0x1004ccb0`
  is the source's `0x1004bb00` with the side argument 1 and without the source's
  dropping of its preview when the selected tab has no rows. **Read**, the takt: it
  scrolls as the source's, drops its preview when a tab turns on at an empty row,
  and a picked row rebuilds the source's same tab for that row's socket and, when
  it holds a part, the preview ([The rows](evidence.md#the-rows)).

  **Q:** What the fits
  do to the panels' previews (`+0x4dffc`) is not traced.

  **A:** **Read**: 37 stores, two of
  which make a view; every fit and removal drops the destination's, a chassis or a
  turret the source's too, and the row the fit turns on is shown afresh, its turn from 0
  ([What the fits do to the previews](evidence.md#what-the-fits-do-to-the-previews)).

- **Q:** Whether a preview's two lights are turned twice: the gather turns every
  light's stored direction through its owner's placement, and the view already
  sets its two in space 2 each draw.

  **A:** **Read**, and **seen**: neither twice nor
  once. The setter takes a space-2 vector into the owner's frame by the
  placement's transpose (`Terrain.dll:0x1008060f`, `g_FastProc` `+0x8c`) and the
  gather brings it out by the placement (`0x100803e4`, `+0x1c`), so the two
  lights fall the way they were handed, fixed in the view: one from behind the
  model, one from the camera's side. An earlier reading here had them turn with
  the model, from its own two sides. The recording's project keeps the same
  colours through a whole turn ([The previews](evidence.md#the-previews)).


  **Q:** Whether the 3DNow! and SSE builds of `+0x1c` turn as the plain one does.

  **A:** **Read** 2026-12-18: `+0x1c` has three builds, plain, 3DNow! and a second x87 one, and
  SSE installs none; all three are M · v, and every machine's `+0x8c` is Mᵀ · v, so the
  lights stand still on any processor ([The previews](evidence.md#the-previews)).

- **Q:** The scene colour a preview's materials take while the designer is up, and the
  order of the turn and the pitch (*inferred*).

  **A:** **Read**: the world's scene colour,
  one for the game, which the sky sends every takt; and P · T(*c*) · R · T(−*c*), the
  turn clockwise about the model's own centre under the pitch, the centre left off
  the origin by (P − I) · *c* ([The previews](evidence.md#the-previews)).

- **Q:** What writes a row's attach node at `+0x04`

  **A:** **read**, and **measured**:
  the fits' loop over the part's nodes writes its own counter, which runs 1 up to
  the part's node count and skips the nodes with no socket label, so the field is
  the node's own index; all 138 attachments in the 33 `.dat` files the designer
  writes are node 1 or above and every one carries a stream-10 label
  ([A row's record](evidence.md#a-rows-record)).
  **`+0x00` and `+0x24`** are narrowed, not closed: both take the handle the
  project answers for a fitted part (`+0xbc90`'s slot 13, query 6), `+0x24` for the
  part in the row and `+0x00` for the part whose socket the row is, and the unit
  writer emits a row only where `+0x00` is zero. What the handle itself counts was
  not read.

  **Q:** **Which tab each of the four `0x330`-byte row arrays holds**

  **A:** **read**: they are the destination panel's, one a tab, which the panel numbers
  0 Chassis, 1 Turrets, 2 Armour, 3 Internal systems, 4 Weapons, 5 Ammo; the four
  are Turrets (`+0xd220`), Armour (`+0x1a0c4`), Internal systems (`+0x26f68`) and
  Weapons (`+0x33e0c`) ([A row's record](evidence.md#a-rows-record)).

## Closed from the queue

### Sky and rendering

- **Q:** What sets camera flag 8, under which a camera draws neither the sky's pass nor the
  world.

  **A:** closed 2026-10-10: **the warbot designer, on the scene camera, and nothing
  else** — and the line was half stale, [37-designer](README.md) having held the
  writer while [10-sky](../10-sky/) asked for it. The flag word is `CCamera`'s `+0x164`,
  set whole through `ICamera` slot 13 (`Terrain.dll:0x10084a70`); the module stores to it in
  three places and in no constructor — the setter, the render's clearing of `0x200`
  (`0x10084738`) and slot 14's zero (`0x1008542e`). Of the install's 375 calls through `+0x34`,
  29 carry a constant with bit 8 and **one** hands it to the setter as its one value:
  `iron3d.dll:0x10055c9b`, the designer's opening, with 9 (re-read by the coordinator); its
  four closings clear it. So flag 8 marks no kind of camera. It is the scene camera while the
  designer covers it, and the mirror's camera, handed the scene camera's whole word at each
  draw (`0x10083f0e`–`0x10083f20`), draws nothing either. The control: the same sweep for
  `0x200` returns eight, and the one with two values pushed is the known
  `Terrain.dll:0x100599f9` (`analysis/camflags.py`). The engine agrees as seen, the world and
  then the designer's black ground over the whole window, and was not changed; it does not
  skip the draw under it
  ([10-sky](../10-sky/evidence/dome.md#the-skys-first-draw-is-a-screen-wide-quad)).

### Turrets, weapons and camera

- **Q:** What writes the design row's node field, inside the fits' loop over a part's nodes

  **A:** closed
  2026-09-20; `+0x00` and `+0x24` are **narrowed**. The fits' loop is
  `iron3d.dll:0x10052809`–`0x1005290c`: the catalogue is asked how many nodes the part has, the counter
  runs **1 up to that count**, each node's socket label is fetched and a node that answers none is
  passed over — and the counter itself is written into the prototype record at the offset the list
  insert copies to the row's `+0x04`. So **the field is the node's own index, not an ordinal, and node 0
  never opens a row**. *Measured* over the 33 `.dat` files the designer writes: all **138** external
  attachments are node ≥ 1, all 138 name a node carrying a stream-10 label, all 138 rise in node order
  under their host, and **only 60 of the 138** would also fit an ordinal over the host's sockets — which
  is what separates the two readings. `+0x24` **names the part the row holds** and `+0x00` **the part
  whose socket the row is**, both filled from a three-dword request the project answers (query 6 with
  `0x80000020`); what that handle counts was not read. The unit writer's test is confirmed exactly: a
  row is emitted only where `+0x20` ≠ −1 **and `+0x00` == 0**. Left open with it: the turret add appends
  socket rows to the **fourth** row array while the writer reads the **third**, so which tab each array
  is stays unread. (

  **Q:** The Large transport's second slot and the Large builder's module socket

  **A:** closed
  2026-09-18: a socket's kind is its **stream-10 label**, not its node name, and the gun page is the
  label's last two letters after `e_gun_`. The Large transport has one socket, a cannon one; the Large
  builder's module is `Base_LU_02` and its cannon `Base_LU_01`, reversing the rule the small and medium
  builders gave. `objects.dlb`'s hanger rows agree on 48 of 55 turrets; its free text does not and was
  the source of "two battle slots".) ([37-designer](README.md),
  [38-designs](../38-designs/))

- **Q:** Whether the designer's two preview lights are turned twice: the mesh gather turns every
  light's stored direction through its manager's owner's placement, and the designer already
  sets its two lights in space 2 each draw.

  **A:** closed 2026-10-10: **neither twice nor once —
  the two turns undo each other, and the lights stand still in the view.** The setter takes a
  space-2 vector *into* the owner's frame through `g_FastProc`'s `+0x8c`
  (`Terrain.dll:0x10080550`, `0x1008060f`) and the gather brings it out again through `+0x1c`
  (`0x100802f0`, `0x100803e4`), and the two are each other's transpose: `Ngi32.dll:0x100240a0`
  is rows on the vector and `0x10024260` columns, the same 83 bytes but for six matrix offsets
  exchanged, 4 with `0x10`, 8 with `0x20` and `0x18` with `0x24` (compared byte for byte by
  the coordinator). The view sets the placement and then the two directions at every draw
  (`iron3d.dll:0x1009f060`, `0x1009f0cc`, `0x1009f114`), so each light falls as it was handed:
  (−1, 0, −1)/√2 from behind the model and (1, 0, −1)/√2 from the camera's side. The model's
  top takes 2.48 and whichever wall faces the camera 0.56 at every turn, where lights turning
  with the model would give that wall 1.41 or 0. *Seen*: through one whole turn of the
  project's model in *The Constructor*'s recording (113.0–121.4 s, twelve frames) the median
  of its blue paint stays 188–208 and of its yellow 217–239. **The engine was wrong**, turning
  the two through the model's matrix as [37-designer](README.md) had it; the
  designer's, the factory screen's and the research box's previews all take them as handed
  now. Not read: the 3DNow! and SSE builds of `+0x1c`
  ([37-designer](evidence.md#the-previews)).

### Mission 02, *The Constructor*

- **Q:** [M11] Which destination row a tab selects as it turns on, which tab the panels turn to after a fit (only *seen*), and when fitting a chassis enables Armour (`0x10052491`).

  **A:** closed 2026-09-21: **each tab keeps its own row** (panel `+0xcec8` + k × `0xcea4`), and turning one on changes none (`0x10049e50`). A chassis fit opens Turrets, Internal systems and Armour only when it gives them rows (`0x10051f3a`, `0x1005241a`, `0x10052491`) — Armour when the chassis has an `i_arm_` slot, which the engine already had — and turns the panels to Turrets; a turret fit turns them to Weapons only if the turret has a gun socket; every fit and every removal steps its tab to the next row, wrapping. *Measured*: 20 of 24 chassis give all three tabs rows, `r_b_07` and `r_l_06` having no turret socket, and 7 of 55 turrets have no gun socket. The engine's row-per-panel and its tab rules were partly wrong and are fixed ([37-designer](evidence.md#which-tab-and-row-a-fit-leaves)).

- **Q:** [M11] The previews' camera, the scan band's specular, the scene colour a preview's materials take while the designer is up, and the order of the turn and the pitch

  **A:** closed 2026-09-21 (the camera and the band) and 2026-09-22. **One scene colour for the game**: `CID_SHADER` is `terrain.dll CreateShader`, a singleton at `0x100a60e8` whose state block starts at 0.2 grey (`Terrain.dll:0x1004bbcd`); `CShade` hands it to every prim buffer, and of the five mask sends only the sky's `0x50` carries the colour (`0x1007bbc5`), on the atmosphere's takt, not in the draw — so a preview takes the world's colour of the moment even while the designer hides the world. **The engine was right**; its fallback without a sky is now the shader's 0.2, not 0.15. **The placement** is P · T(c) · R · T(−c) (`0x1009efea`–`0x1009f060`): R is a quaternion about +z laid down transposed by `Ngi32.dll:0x10014540`, so the model turns **clockwise from above** about its own centre, and P carries −c (`0x1009ec66`), so the centre lands at (P − I)·c, off the origin; the recording at 108.95–109.95 s shows the clockwise sense. **The engine was wrong** and turned it the other way, centred; fixed and pinned. Besides: the colour filter's slot 5 (`0x1004f900`) is read — green = min(255, 7 × 0.33 × (R+G+B)) ([37-designer](evidence.md#the-previews), [10-sky](../10-sky/)).

- **Q:** The game object's `+0x08` value 4; bit 1 of the camera's flag word; the destination panel's takt (`0x1004cd00`); which screens open the `fr_` and `a_` designers; the load list.

  **A:** closed 2026-09-22. **4 is the game's state word *playing*** (docs/34), and the designer's mouse and Esc handlers act only then (`0x10056004`, `0x10055ea6`, re-read by the coordinator): **the engine was wrong** and took both after the outcome. **Bit 1** means *the eye places this view*: its one reader is `Control.dll`'s first-person eye (`0x100234ec`), against a sweep of 14 modules finding the other bits' tests; nothing to change. **The destination's takt** scrolls as the source's; a picked row rebuilds the source's same tab for its socket (`0x10048220`) and the preview only if the row holds a part (`0x1004d0dd`). **No screen opens the `fr_` and `a_` designers**: the factory's `0x1009810a` is the open's only caller, against the holder's constructor found once, and the kind's three other writers only zero it. **Save and load are read and built** — a 16-character name field on (270, 410)–(370, 430), and a load list of `stdGetValidRobots`' designs less names *containing* `bld_unit_`, `view_unit_` or `temp_unit` (`strstr`: docs/37 had *beginning*), four 242 × 21 rows, a picked design fitted again in the file's order (`0x10055190`); the M11 save/load row is gone. The engine saves to the player's own folder, never the install (`03e9eb3`, `6f57c55`): a departure, `--save-to-game` for the game's ([37-designer](evidence.md#the-buttons)).

- **Q:** [M11] What a fit does to the panels' previews

  **A:** closed 2026-12-15, read, **the engine
  wrong**. A sweep of `iron3d.dll` for every operand at displacement `+0x4dffc`, whatever its base, finds
  37 stores, 36 loads and no `lea`; the panels are objects of their own behind `+0xbc9c` and `+0xbca0`,
  and the control is the takts' two remakes, which the sweep returns. **Two stores make a view**
  (`0x1004be31`, `0x1004d249`), each of the row its takt finds just turned on (`0x100481a0`, a
  control's `+0xb9`) when that row holds a part, carrying the old view's turn or starting at 0. **The
  other 35 drop one**: the chassis and turret fits drop both panels' (`0x10051e07`, `0x10051e2d`,
  `0x100527cc`, `0x100527f2`); the system, gun, clip and armour fits and the removals the
  destination's; a tab turned on at an empty row the destination's (6 stores); an empty source tab the
  source's, every frame (`0x1004bb63`); a load, a recent project, closing and the panels' own lifetimes
  both. The page builder keeps the source tab's row when the new page has one that far down and turns it
  on (`0x10048a1f`–`0x10048a4b`), so the source shows a part from the moment the designer opens. Each
  panel now keeps the view its takt last made with its own turn, pinned by a test drawn through the
  cockpit that fails on the old tree, which showed no source preview at opening
  ([37-designer](evidence.md#what-the-fits-do-to-the-previews)).

### Mission 03, *The Field Base*

- **Q:** The warbot designer's save name field and load list: not built, and how they work is not established.

  **A:** closed 2026-09-29, **stale**: already in the engine since 2026-09-22 and this file was never ticked. [37-designer](evidence.md#the-buttons) read both — `stdGetValidRobots`'s list of the `units/*.dat` that read as designs, fit the factory and are researched whole, passing over names holding `bld_unit_`, `view_unit_` or `temp_unit`, four 242 × 21 rows from (200, 320); the 16-character field in (270, 410)–(370, 430), saved when the typing stops — and `6bed1b9` built them (`NameField`, `LoadList` in `cockpit/designer.rs`), `03e9eb3` writing a saved design to the player's own folder rather than into the install.

## Readings since corrected

- **Was:** The camera's flag word has 18 accesses in `Terrain.dll`.

  **Now:** 2026-10-10: the 18 are the module's every use of the displacement `0x164`; eight are the flag
  word's, and slot 14 of the camera's `+4` interface writes it as `+0x160`
  ([The world is not drawn behind it](evidence.md#the-world-is-not-drawn-behind-it)).

- **Was:** The sphere a preview's camera stands off is the mesh header's, in the count of parts that sit off
  the view's middle and in openparkan, whose picture differed from the recording by a quarter on the Large
  Battle Turret.

  **Now:** 2026-12-13: it is the node sphere, 6.09 in radius where the header's is 5.05, and the two agree to a
  pixel ([The model and the camera](evidence.md#the-model-and-the-camera)).

- **Q:** What the caller of the fourth routine that closes the designer is (`iron3d.dll:0x100628c6`).

  **A:** **read** in [39-boarding](../39-boarding/evidence.md#what-the-frame-rolls-back): the mode stack's own
  removal of a unit that is lost ([What closes it](evidence.md#what-closes-it)).
