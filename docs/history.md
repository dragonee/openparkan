# History

Questions closed whose subject is a single page, and those that belong to no page. The
folders have a `history.md` of their own.

## Sky and rendering

- **Q:** Texture header bit `0x4000000`: which batch of exports it marks

  **A:** **partly answered**
  2026-09-20: the batch is characterised, the exporter is a negative with its control. The run is
  members **66–154 of 393** and it is coherent — **all 89 are ARGB8888, all 89 mip-mapped** (`+0x10` =
  32, chains of 4–7), all 89 carry `+0x18` = 0, and their names are machine and building skins (19
  `S*`, 14 `RL_*`, 13 `PG*`, 7 `GEN_*`…), which is why 78 of the 81 are worn by a lit material.
  **Nothing but the bit tells the run's 89 apart**: the eight unmarked ones match on format, mip flag,
  filter, `+0x18` and size, and interleave by name (`PG03/04/06/07` marked, `PG05` not). A new axis
  *does* discriminate a tool: every mip level *k* is the **truncated mean of the matching 2^k × 2^k
  block of level 0**, `sum >> 2k`, in the stored components — **81 of 81** marked pass (*re-measured
  by the coordinator*), and the control is the same test failing on a coherent block of unmarked ones,
  the `L*M.0` and `L*.0` families. It passes on 166 unmarked too, so it names the **tool, not the
  batch**. The **exporter is not identifiable**, a negative with its control: a byte sweep of all 22
  binaries for the literal `Texm` returns **one** hit, `Ngi32.dll:0x10007e7c`, which *builds* a header
  for a texture made from nothing and zeroes both `+0x14` and `+0x18` — so the search can find a writer
  of this header, and the one it finds is the engine's own; no `.tga`, `.bmp`, `.pcx`, `.psd`, `3ds` or
  `Photoshop` string occurs in any of the 22. Two corrections fall out: the 65 textures whose payload
  exceeds the pyramid are **not truncated tails** (the leftover is the `Page` chunk to the byte, and
  all 518 `Texm` members account for every payload byte), and `+0x18` is a **colour**, non-zero on 47
  of 393, on the palettised ones an index whose entry is near the image's own mean
  ([02-texm](02-texm.md)).

## Motion, ground and controls

- **Q:** What keeps a walker upright on a building's floor under a low ceiling

  **A:** **narrowed**
  2026-10-01 by the same read: the ceiling presses C02 M03's `22mwlk1` 0.28 m, not 2.85. What is
  left, where the frame is drawn in the takt, is queued.

## Turrets, weapons and camera

- **Q:** What the landscape face record's `+0x34` points at — the vector the outer camera adds 0.75 of
  to the point its line meets

  **A:** closed 2026-09-20, and it **reinstates a claim this page recorded as
  withdrawn on 2026-09-19**. That round published the normal reading, was sent back by a spot-check,
  repaired both broken links and then withdrew the claim anyway on the ground that **nothing writes
  `+0x34`**. That withdrawal was wrong. The landscape's constructor (`Terrain.dll:0x100166a0`) writes
  `this_outer + 0x7c48` into `this_outer + 0x170` (`0x10018dd0`–`0x10018ddb`) and installs the interface
  vtable `0x1009a3c4` at `this_outer + 0x13c` (`0x10016e9b`) — so `+0x170` **is** the interface's
  `+0x34` and `+0x7c48` **is** its `+0x7b0c`, the very buffer the flag-2 block fills from the face
  record's three `int16` at `+0x14`, scaled by 1/32767. **Re-read by the coordinator** on one continuous
  decode from the constructor's entry to its first `ret` at `0x100190f9`, which contains both sites; a
  second install of the same vtable at `+0x138` (`0x10019463`) lies *past* that `ret`, in another class,
  and does not govern this object. **The sweep missed it because a multi-interface object's constructor
  writes the pair in the most-derived object's coordinates, not the interface's** — a bullet is now in
  [09-method](09-method.md)'s *Searches that do not discriminate*. So the camera stands at the
  point met **plus 0.75 × the struck face's own normal**, 0.75 m out along the surface; the engine had
  brought it back along its own line, and is fixed and pinned. Read for the landscape; the same field on
  a mesh object was not traced. **The outer view's flag `0x20` closes with it**: it is the camera's
  **infrared**, read off the game's view (slot 20) and or-ed into the outer view (slot 13) at
  `0x1003895c`–`0x10038990`, set and flipped by `CIS_INFRARED_ON/_OFF/_INV`
  ([30-turrets](30-turrets/)).

## AI, scripts, packages and economy

- **Q:** **What `bcreate` makes.**

  **A:** closed 2026-09-30. **A building standing finished, for the clan
  the fourth field names, under a new id, set down on the ground whatever z it is given.** The matrix is
  unturned with translation (x, y, z) as given, handed to the mission loader's building maker
  (`0x10033cb0`) with the start flag 0 and id −1, and the handler files the building as slot 4's
  **event 2** (`0x1003dad8`). **No construction sphere**: `CreateObjectFromScheme` gives order 18 only
  on create bit 1 (`ArealMap.dll:0x10015df3`), which `0x10033cb0` never sets; the control is the
  builder's call, which passes 2 (`Behavior.dll:0x10029268`) and gets the sphere. Sent no code, its
  controller plans from the constructor's record to the code-0 anchor, and on **all 30** `fortif.rlb`
  controllers the first state on that way runs **action 20**, placing it in the landscape at once, and
  none runs action 1 (*measured* through the engine's planner). The insertion then **sets it down on
  the mean of its cut contour**, its start flag clear: C04 Mission 02 asks for z 10 over ground at 51.1
  (the map's lowest vertex 49.0), and the Teleport's origin comes to 47.82, its base on the mean, as
  Tut_4's placed Main Teleport stands 3.7 under its ground. **This corrected
  [04-missions](04-missions.md#the-start-flag-keeps-a-building-at-its-file-height)**,
  below ([15-behaviour](15-behaviour/evidence/functions.md#what-the-consoles-create-bcreate-and-death-do)).

## Mission progression

- **Q:** [M6] The order the resource manager looks a sound's name up in, when two descriptors bind
  it

  **A:** closed 2026-12-18, read, a **negative with its control**: the engine's order was the other way
  about, and nothing shipped turns on it. Sound descriptors, types 4, 5 and 7, go on one list in the
  order they are read (`services.dll:0x10009c1a`), and slot 6 (`0x1000a520`) takes the first that binds
  the name; `ui/game_resources.cfg` is read (`iron3d.dll:0x1005c887`) before the mission's `mission.cfg`
  (`0x1005f7fd`), so the game's own names are asked first. *Measured*: the missions' sound descriptors
  bind 415 names, none of them bound by `ui/game_resources.cfg` too, nor twice in its own file; the
  control, `ui/game_resources.cfg` and `ui/menu_resources.cfg` bind 3 names both, to the same members.
  The engine asks `ui/game_resources.cfg` first now, and only the sound types. Whether a name's match
  ignores case is queued ([20-resources](20-resources.md#type--five-values-one-of-them-borrowed),
  [34-progression](34-progression/evidence/objectives.md#messages)).

- **Q:** Whether the resource manager's match of a name ignores case

  **A:** closed 2026-12-18, read and
  measured: **it does not**, and the toolkit and the engine were wrong and are fixed. Every map the
  manager keeps compares two names byte for byte, `repe cmpsb` over the shorter and then their
  lengths (`services.dll:0x1000ec70`, the maps' less-than, all 106 of its callers, and `0x1000ed20`),
  and nothing changes a name's case on its way in; only the loader's own words, `desc`, `type`,
  `library` and `libtype`, and `desc`'s value against `resource`, go through `_stricmp`. It decides
  nothing in the install: the 751 bindings bind 315 names, none two a case apart, and 916 values in
  the `.cfg` files and 66 strings in `iron3d.dll` name one exactly as it is bound. *The control*:
  the one string in a binary that matches only ignoring case, `iron3d.dll`'s `splash`, is found, a
  key of `ui/shell_ctrls.cfg` and no name asked. The toolkit and the engine had matched exactly and
  then, failing that, ignoring case; both match exactly now, and `verify` pins the compares and the
  count ([20-resources](20-resources.md#a-name-matches-byte-for-byte)).
  *Coordinator re-read*: the `repe cmpsb` at `0x1000ec9c` and its 106 callers.

## Files and formats

- **Q:** Which of the `bb`/`bl`/`bm`/`bp`/`br`/`ba`/`bf`/`bt` building prefixes is which

  **A:** closed
  2026-09-18, and **they are not buildings**. All 61 records under those prefixes are `BULL` records —
  rounds — with their meshes in `weapon.rlb`, and none is placed in any mission. `b` is the tag's own
  letter and the second letter is the weapon family: bullet, laser, missile, plasma rifle, rocket, animal,
  flamer, taser, each settled by what fires it, by the trail effect its controller plays and by its
  flight ([18-vocabulary](18-vocabulary.md)).

- **Q:** What the words behind `objects.dlb`'s `A` and `N` are, and why twelve clip-less guns carry `A4`
  and `A5`

  **A:** closed 2026-12-18, **negatively, with a control**: nothing the install holds grades
  them, the words having been found unrecoverable on 2026-09-18. Eleven of the twelve are their
  clip-fed twin in every file but one, sharing `guns.rlb`'s mesh, textures and control points and
  every firing value but the magazine, −1 on all twelve, ten of the eleven firing the same round; and
  all eleven carry another grade than their twin, +1 on seven and +2, +3 and +4 on three. The six
  launchers share one damage table under three grades. No property is a function onto the twelve
  grades — the own size letter, the round's letter, the sub-kind, the mark, the barrels, the tech
  level — and no firing or round figure rises or falls with the grade; the same test finds the
  known rules, the round's letter grading the 40 other round-firing guns, builders aside, and the
  own letter all 275 parts that are not armament, *the control*. The game never reads the token
  ([19-descriptions](19-descriptions.md#the-twelve-guns-that-nothing-grades)).

- **Q:** What the landscape, camera and atmosphere component constructors read

  **A:** closed 2026-12-18,
  read, mostly where it already stood. `CLandscape` (`Terrain.dll:0x100166a0`) reads all nine of
  `Land.msh`'s streams through the library's slot 8, panicking on its own when the microtexture's
  `0x12` is missing (`0x1001742c`–`0x10017c98`), `1.wea` and `2.wea` as two wears and `Land.map`
  through `CreateSystemArealMap` (`0x10017369`), and makes an effect manager; `CCamera`
  (`0x100839c0`) reads no file, its mode being its name; `CAtmosphere` (`0x1006ec30`) reads
  `sky.ske` and `sky.wea` and makes its own light, material and effect managers. 22-settings indexes
  where each is written, and strikes its stale *what a shader component is*, which 10-sky reads. The
  landscape's collision manager, its 3D sound and its own light manager (`0x10017253`) are queued
  ([22-settings](22-settings.md#what-the-three-constructors-read-and-where-it-is-written)).

- **Q:** What the landscape does with the managers its constructor makes: its collision manager, its
  3D sound and its own light manager (`Terrain.dll:0x10017253`)

  **A:** closed 2026-12-20, read, **the
  engine right**. The collision manager (`+0x7bf0`, `CreateCollManager`, answering `0x203`) is the
  world's: a collision object joins the first ancestor that answers `0x203` (`Control.dll:0x1001fe40`),
  the landscape is the tree's root, and the takt steps it between its two broadcasts
  (`World3D.dll:0x10006c87`–`0x10006cb8`). The 3D sound (`+0x7bf8`, `niGet3DSound`, `Ngi32.dll`'s
  export 306) makes a sound object (`+0x7bf4`) handed out as `0x109`, and the light manager (`+0x7bfc`)
  is handed out as `0xe`; an effect manager binds its owner's `0xe` and `0x109` (`Effect.dll:0x10003fcc`,
  `0x10003fdb`), so lightning's flash and thunder go through the landscape's own. Methods on the
  landscape's `+4` interface read each field four bytes lower; so read, `Initialize` hands message 4 to
  the areal map, the collision manager, the effect manager, the sound object and the light manager
  (`0x1001fd08`–`0x1001fd88`), which puts the light manager on the shade's list every gather walks
  (`0x1007ffa0`, the shade's slot 10). The engine already runs the world's and each building's
  collision passes, lights and plays lightning, and needs none of it as a manager of its own
  ([22-settings](22-settings.md#what-the-landscape-does-with-its-other-managers)).

- **Q:** What the word after `data.tma`'s map path was for — it marks the free-play maps, but
  `Single.02` disagrees with every reading

  **A:** closed 2026-12-20, **as what the files cannot answer**.
  Nothing reads it (closed 2026-09-18, with a control). The network game's map list
  (`iron3d.dll:0x1000e360`, through `0x10022220`) builds only `missions/multi.NN` and reads
  `max_players_qty` from a `multiplayer` object that only the six Multi missions' `mission.cfg`
  carry, for 2, 2, 2, 2, 3 and 4 players, so the game takes `Single.01` for a single mission; and over
  19 counts of each `data.tma`, the 256 rules of one threshold agree with the word on at most 28 of 29
  missions, the best, *more than one player clan*, broken by `Single.01`
  ([04-missions](04-missions.md#datatma)).

## Mission 02, *The Constructor*

Added on 2026-09-15 against `4f3a16e`, after the Outpost island's landing was fixed in M14.
Audited on 2026-09-21 against `72c72aa` for lines already answered: of 27 open, 2 were stale
outright and 7 more stale in part; 19 closed, 8 narrowed or partly answered.
Worked on 2026-09-22 as the eighth round, against `0715e11`: of the 9 still open, 7 closed and
2 narrowed, with 4 new lines for what the answers left.
Worked again on 2026-12-15 as the nineteenth round, against `aee5268`: of the 7 still open, 5
closed and 2 narrowed.
Worked a third time on 2026-12-15 as the twentieth round, against `a8d63ef`: the 3 still open
closed, and the section left the queue.
[34-progression](34-progression/README.md#what-isnt-known), [36-factory](36-factory/README.md#what-isnt-known),
[37-designer](37-designer/README.md#what-isnt-known), [38-designs](38-designs/README.md#what-isnt-known),
[39-boarding](39-boarding/README.md#what-isnt-known), [24-motion](24-motion/README.md#what-isnt-known),
[31-packages](31-packages/README.md#what-isnt-known)

- **Q:** [M14] The 16 of 167 placed buildings that do not stand on their cut contour's mean height, and
  who calls the flag's setter, slot 12

  **A:** closed 2026-09-30, and **it overturned a premise**: this
  queue had closed "what reads a building's start flag back" on 2026-09-18 as *nothing*. The insertion
  asks the building for `IBuilding` at `Terrain.dll:0x1000e5fc` and keeps it on the stack (`[ebp-0x7ec]`),
  and calls **slot 13** through it twice, at `0x10011147` and `0x100147cc`. The first lays the inner
  rings at the final outer contour's mean and the second takes the drop off the matrix, each **only on 1**.
  `ArealMap.dll:0x10015a0d` calls slot 12 with 2 on the start flag, so **the flag keeps a building at
  its file height**. The earlier pass followed an answer only while it stayed in a register.
  *Measured*, with the engine's cut contour: **150 of the 154** buildings without the flag stand on
  their mean to a centimetre, the other 4 within 0.14; **12 of the 13** with it stand off it by 0.2 to
  5.2, the 13th 0.004. Those 12 are the 8 bridges and C02 Mission 03's two mines, factory and
  generator. The setter's caller was already read
  ([04-missions](04-missions.md#the-start-flag-keeps-a-building-at-its-file-height),
  [03-terrain](03-terrain/evidence/building-sites.md#a-building-is-set-down-on-the-mean-of-its-contour)).
  The four unflagged ones are queued.

## Mission 03, *The Field Base*

Added on 2026-09-15 against `950af7e`, after M12 made the mission winnable end to end.
Worked on 2026-12-15 as part of the nineteenth round, against `aee5268`: of the 7 still open, 6
closed and 1 narrowed, with 1 new line for the other debug keys.
Worked again as the twentieth round, against `a8d63ef`: the 2 still open closed, the section
left the queue, and 1 remainder went to *Motion, ground and controls*.
[40-command-mode](40-command-mode/README.md#what-isnt-known), [41-commander](41-commander/README.md#what-isnt-known),
[42-selection](42-selection/README.md#what-isnt-known), [32-builder](32-builder/README.md#what-isnt-known),
[23-economy](23-economy/README.md#what-isnt-known), [31-packages](31-packages/README.md#what-isnt-known),
[34-progression](34-progression/README.md#what-isnt-known), [37-designer](37-designer/README.md#what-isnt-known)

- **Q:** A Mission 03 transport walks about 33 m/s where docs/23 gives 24

  **A:** closed in M13: the live limits now come from the unit's engine and load, and it walks 23.98. The recording's round being 13 s longer than two full-speed walks is still open.

## Mission 04, *Teleport*

Added on 2026-09-15 against `f26ffd8`, after M13 made the mission winnable end to end along the
briefing's route. The 7 lines the eighteenth round left were worked in the nineteenth, on 2026-12-15:
4 closed and 3 narrowed, with 1 new line for a design's speed. The 4 left were worked as the
twentieth round, against `a8d63ef`: all 4 closed, the section left the queue, and 2 remainders went
to *Sky and rendering* and *AI, scripts, packages and economy*. [40-command-mode](40-command-mode/README.md#what-isnt-known),
[16-research](16-research/README.md#what-isnt-known), [27-ownership](27-ownership/README.md#what-isnt-known),
[31-packages](31-packages/README.md#what-isnt-known), [34-progression](34-progression/README.md#what-isnt-known),
[24-motion](24-motion/README.md#what-isnt-known), [30-turrets](30-turrets/README.md#what-isnt-known),
[35-hud](35-hud/), [41-commander](41-commander/README.md#what-isnt-known)

- **Q:** [M13] A contour vertex's areal flag word, which the engine has no areals for

  **A:** closed in M14: the engine reads the areal map, and a vertex counts on a walkable areal.

## Not looked at at all

- **Q:** **The 61 stand-ins refiled on 2026-09-21.** From Engine M6 on, `engine/README.md` filed new
  stand-ins under *Read since the stand-in was written*, and this file's rule leaves those rows out as
  waiting only on the engine, so most never reached it: of a sample of 24 of their subjects, 19 have no
  line here.

  **A:** closed 2026-12-13: all 104 rows of the README's two tables were set against the
  queue, since many of the 61 had been reworded or had left. 39 of the 92 under *what is unknown* still
  are, and the 18 of those with no line have one; 36 were read already, 13 can never close and 4 went
  ([the README](../engine/STAND-INS.md#stand-ins)).

- **Q:** Whether any other read in the docs takes one stack slot for two.

  **A:** closed 2026-12-28, raised 2026-12-27 from C03 M03's Light Tower: **one more does,
  and the engine had followed it.** What an AI attack weighs against `Attack_MaxFireDistance`, 200, is the way to its *target* across the ground, and not to the point it has just drawn 50 to
  100 short of it. The point's out block is handed over as `[esp + 0x5c]` with 16 bytes pushed (`Behavior.dll:0x10027836`), so it lies at `[esp + 0x4c]`, and the `[esp + 0x5c]` read after the call (`0x10027841`) is the target's
  place. The stretch run in an emulator on 200 made-up pairs answers the way to the target to 6e-5 m, and 61 of them fall on the other side of 200. So a unit 200 to about 290 m off its target nears it at its whole speed
  with its guns on the nearest hostile, where the engine had it fight; and an animal has no rule of its own there. **The sweep** follows `esp` through 16,973 of 17,428 functions and asks each load twice where its value was stored, by the
  slot and by the print: 30,956 of 137,612 differ, 1,613 of them meet something cited, and of the 836 claims that rest on those **none is wrong**. **The control**, the pair behind the AI's score, comes out. The one
  error lay outside, where a page describes a stretch and cites no load of it. What the sweep could not vouch for is queued.
  *Coordinator re-read*: the pushes from the target's copy to the compare, both callees' own pops, and the takt that picks the fire by what the last pick settled
  ([09-method](09-method.md#one-stack-slot-under-two-names), [31-packages](31-packages/evidence/tasks.md#the-attack-tick-by-tick)).

- **Q:** The functions the sweep for a mistaken stack slot could not vouch for.

  **A:** closed 2026-12-28, raised the same day: **662 read, and one page had named a slot by its
  print.** A building's property `0x202` is its construction sphere's *radius*, where the page had the height of the sphere's centre (`Behavior.dll:0x1000a5ec`: a register popped between the call and the load); run on three
  made-up spheres it answers the radius. Its two askers want it above 0, so a sphere whose centre lies under 0 refuses all the same, as the engine has it. Of the rest 283 rest no claim on such a load, 375 are right,
  and three are wrong some other way. **The first test had a hole**: it asked for a load *at* a cited instruction, and this one is cited at the head of its case. Pairing each cited address with the loads after it, 509 pairs in 210 functions the
  test had passed, finds no other slot and three claims wrong otherwise. **The controls**: the planted pair comes out, and twenty claims drawn from those passed as right hold by another road, seventeen of
  them in an emulator. Of the 27 cited functions not followed 8 are left, read by hand, five of them the C runtime's: a catch block's `ret` had been taken for the function's, and one function was no function.
  **Three things the engine drew wrong came of setting pages beside code**: a lode's plume is a column of light 350 m tall, on the ground at its record's size before, its two rays not drawn at all; a found lode is a dark yellow square
  2 × 2 on the maps, where there was none; and the frame about a far target is held to a scale of 0.025, where it jumped to 0.1. The plume and the square are *seen* (DW8XuX10y0U, 2:12 and 3:13; jCwaTHDE8RM, 17:21). And a fourth thing it asked wrongly: a
  lightning strike and a knocked-off part in the air meet every face over the point, steep ones and ceilings, and none past its edge.
  *Coordinator checked*: the `pop`, the 0.025, the plume's height and scale, the square's corners and the one reader of cos 80°; looked at both recordings; and built the sweep again on the merged tree
  ([09-method](09-method.md#one-stack-slot-under-two-names), [32-builder](32-builder/evidence.md#a-mine-must-stand-on-a-lode)).

## Readings since corrected, page by page

### [01-nres](01-nres.md)

- **Was:** the directory record's word at `+4` is zero in every shipped file.

  **Now:** 2026-09-07: it is the element count, non-zero on 2119 of 5928 members. It is zero on most, which is how it
  first passed for padding. `ArealMap.dll` reads its areal count from it and from nowhere else
  ([01-nres](01-nres.md#things-worth-knowing), [08-arealmap](08-arealmap.md#how-the-layout-was-found)).

- **Was:** the `TRF0` to `TRFB` members of `MISSIONS/SCRIPTS/*.trf` are the streams of behaviour graphs.

  **Now:** 2026-09-11: they are the research tree, every member named `ResTree` ([16-research](16-research/)).

### [02-texm](02-texm.md)

- **Was:** the 65 textures whose payload is longer than their mip pyramid have a truncated tail.

  **Now:** 2026-09-20: none is truncated. The leftover is the `Page` chunk, to the byte, and every declared level is
  present in all 518 `Texm` members of the install ([Mip chains](02-texm.md#mip-chains)).

- **Was:** a material's cell number is an index into a square grid. `SUN.0`, whose four cells are a 2 x 2 grid, fits it.

  **Now:** 2026-09-08: it is an entry of the texture's `Page` table. `EFFECT6.0` has 26 pages of four sizes in one table
  ([The `Page` chunk](02-texm.md#the-page-chunk--a-textures-own-sub-images)).

- **Was:** no texture sets header `+0x14` bit `0x1000000` or `0x2000000`, so no palettised texture is colour-keyed.

  **Now:** 2026-09-20: that holds for `Textures.lib`, the archive it was measured over, and not for the install. All
  eleven font atlases are palettised and set `0x1000000`, and the key on index 0 is how a glyph's background is cut
  out ([What the loader does with alpha](02-texm.md#what-the-loader-does-with-alpha)).

- **Q:** What pixel formats `88` and `556` are, which `Ngi32.dll:0x10007e50` can make and no shipped texture declares

  **A:** closed 2026-12-05, read: the device's two bump-map formats, `V8U8` and `L6V5U5`. Only the water's bump map
  asks for one, `88` ([The two bump-map formats](02-texm.md#the-two-bump-map-formats)).

- **Q:** What load flag `0x200000` does, which `World3D.dll` sets for `ENV_STARS` alone and no immediate scan of the
  texture code finds

  **A:** closed 2026-09-18, read: it is the texture stage. `Ngi32.dll` isolates bit 21 with a shift and not with a
  mask, which is why the scan missed it, and writes it to `dwTextureStage`
  ([Load flag `0x200000`](02-texm.md#load-flag-0x200000-is-the-texture-stage)).

### [04-missions](04-missions.md)

- **Was:** the words "always 6" before the clans and "always 10" before the object count are constants.

  **Now:** 2026-09-13: they are versions, of the clan table and of the object record, and the loader branches on them
  ([data.tma](04-missions.md#datatma)).

- **Was:** the clan record's `.trf` path is a behaviour tree.

  **Now:** 2026-09-11: it is the clan's research tree; the `.scr` named before it is its AI script
  ([Clan](04-missions.md#clan), [16-research](16-research/evidence.md#what-an-ai-clans-tree-gates)).

- **Q:** What the word after a clan's `.trf` path is, 2 to 17, 5 on 53 of the 101 clans

  **A:** closed 2026-09-13, read: the clan's minds, how many bots it may have at once. Before the construction code was
  read this was measured not to be the clan's type, zone count or ally count, and guessed to be a clan strength or an
  AI level. It is a strength of a kind: a cap on the army ([Clan](04-missions.md#clan)).

- **Was:** a bot under construction holds a mind until it is finished.

  **Now:** 2026-12-29: it holds one until its clan's next takt; whichever bot is finished last without a free one is not made
  ([23-economy](23-economy/evidence/ore.md#the-bot-limit-is-the-clans-mind-count)).

- **Was:** the two words after a property's value are constant for each property name.

  **Now:** 2026-09-13: they are its minimum and maximum, and on four names, `LogicalID`, `Type`, `CurrentOre` and
  `NOT USED`, they differ from object to object ([Property](04-missions.md#property)).

- **Was:** `ClanID` is the clan's type word, read as a 1-based index into the clan list.

  **Now:** 2026-09-13: it is a 0-based index, and the clan record's word is its type
  ([27-ownership](27-ownership/evidence.md#the-clan-word-is-a-type)).

- **Was:** the trailer's records are a viewpoint for each clan.

  **Now:** 2026-09-13: they are mineral lodes, 28 on 13 of the 29 missions
  ([Mineral lodes](04-missions.md#mineral-lodes)).

- **Was:** what reads a lode's amount is not found.

  **Now:** 2026-09-13: a mine does: it adds up the amounts of the lodes within 250 of it as what it has to mine
  ([31-packages](31-packages/evidence/tasks.md#mineral-lodes)).

- **Was:** `env_mineral` is drawn on the ground under each lode.

  **Now:** 2026-12-28: it is drawn over it, a column of light 350 m tall
  ([32-builder](32-builder/evidence.md#a-mine-must-stand-on-a-lode)).

- **Was:** *the start flag changes nothing*. A pass over every `QueryInterface(0x17)` site in the install, `mov edx,
  0x17` then `call [vtable]` with an out-pointer, 23 sites across `AniMesh`, `ArealMap`, `Behavior`, `Control`,
  `Terrain` and `iron3d`, and over every vtable offset then called on the answer, rejecting any call whose argument run
  does not match the slot's own `ret n`, gave slot 3 (2 arguments) one caller, slot 12 (2) two, slot 14 (2) one, slot
  15 (3) twelve, slot 16 (2) six, and slot 13 (1) none. Its control was the writer of the same field,
  `ArealMap.dll:0x10015a0d`. So the only reader seemed to be `SendMsg`, which cannot tell 1 from 2.

  **Now:** 2026-09-30: the flag keeps a building at the height its file gives. The pass followed the answer while it
  stayed in a register; the landscape insertion spills it to the stack, so its two calls of slot 13 were never seen.
  The pass is sound for what it followed. The console's `bcreate`, which makes a building with the flag clear and a
  height of its own, is what sent the page back to it
  ([The start flag](04-missions.md#the-start-flag-keeps-a-building-at-its-file-height)).

- **Was:** where the start flag is clear, the insertion lays each edge of the *final outer contour* at the contour's
  mean height, and where it is set it takes another way, not followed.

  **Now:** 2026-12-29: it lays the corners of each *inner ring* there, and where the flag is set at their own heights
  (`Terrain.dll:0x1001115d`, `0x100113c0`), as
  [03-terrain](03-terrain/evidence/building-sites.md#a-building-is-set-down-on-the-mean-of-its-contour) had it.

- **Q:** What each property a mission gives a unit does, and which are never read

  **A:** closed 2026-12-31, read. `Type`, `MaxSpeedPercent`, `MaximumOre` and `ChargeRadius` do nothing when set,
  `LogicalID` and `ClanID` only in the editor, and `FreeConstructionTime` is kept and never read
  ([What each property does](04-missions.md#what-each-property-does)).

- **Was:** a factory's `FreeBotNum` is 0 until a mission sets it; in openparkan a factory put up in play had none.

  **Now:** 2026-12-31: it is 1, given to every factory as it is made, so the first bot of a factory a builder puts up,
  or an upgrade makes, is free ([What each property does](04-missions.md#what-each-property-does)). The constructor's 0
  had been read, and not the second handler of `GMSG_INTERNAL_INIT`, which runs before the mission's list. A
  recording of *The Convoy* shows the sign for it after an upgrade.

- **Was:** that the mission's settings are what sets an object's life and makes it invulnerable is a guess of
  [26-damage](26-damage/). openparkan read neither.

  **Now:** 2026-12-31: they are, through `IMission` slot 14
  ([What each property does](04-missions.md#what-each-property-does)). Two units start a little hurt, and one building
  is invulnerable.

- **Q:** Whether anything calls `SetScale` on a unit while the game runs

  **A:** closed, read: nothing does. Its four callers are `World3D.dll`'s object adders, and they are handed scenery's
  scale alone ([The scale](04-missions.md#the-scale)).

- **Q:** Whether `Single.01` is in the game's multiplayer map list, which could have settled what the word after the map
  path is for

  **A:** closed 2026-12-20, read: it is not; the list is `missions/multi.` alone
  ([The word after the map path](04-missions.md#the-word-after-the-map-path)).

- **Was:** `Mistips.mis` is the briefing's text, and its `interleave` a typewriter delay.

  **Now:** 2026-12-13: it is the tips on the help screen's *Mission* page, and `interleave` is a line's step in hundredths of the
  font's height ([35-hud](35-hud/evidence/screens.md#its-three-pages)).

- **Was:** `.trf` files are loaded by `ai.dll` as part of the behaviour scripts, and making the scripts' nodes behave as
  the game's do is untouched.

  **Now:** 2026-09-11: `.trf` is the research tree, which `Behavior.dll` works with ([16-research](16-research/)), and openparkan
  runs the scripts.

### [05-engine](05-engine.md)

- **Was:** `Wizard.dll` is a mission or scenario wizard, by its name.

  **Now:** 2026-09-13: it drives a machine for the AI: it follows the movement points the walker hands it and writes the
  machine's velocity and spin ([24-motion](24-motion/evidence/driving.md#how-the-ai-drives-a-machine)).

### [08-arealmap](08-arealmap.md)

- **Was:** the areals are convex polygons.

  **Now:** 2026-09-17: a third of them are not. 10,441 of 34,662 turn back by more than 0.6° at some corner
  ([What it looks like](08-arealmap.md#what-it-looks-like)).

- **Q:** What an areal edge's second `int32` is. It ranges beyond the areal count, so it is no second areal

  **A:** closed 2026-09-13, measured: it is an *edge*, the twin of this one in the neighbour's own list, right on 193418
  of 193418 shared edges ([The two words of an edge](08-arealmap.md#the-two-words-of-an-edge)).

- **Was:** an areal has a fixed size of 196 bytes. A hex dump of a 7-vertex areal shows that stride, and guesses made
  from it almost worked.

  **Now:** 2026-09-07: it is `56 + V*20` bytes when it has no sub-blocks ([Layout](08-arealmap.md#layout)).

- **Was:** the statics cut out of the areals are the trees and the stones.

  **Now:** 2026-12-13: so is every building
  ([What is cut out of them](08-arealmap.md#what-is-cut-out-of-them)).

- **Q:** What the areal map answers in its nine questions not read before, who asks them, and what the names are that
  it keeps

  **A:** closed 2026-12-31, read, a **negative with its control** for six of the nine: no module asks for a building at
  a point, for the side of an outline a line crosses, for a building to be made, or for a name to be filed, forgotten or
  looked up. The same search finds 69 calls of the slot that gives an object by its logic id. The other three
  are asked by the game queue, by a clan's own map and by the walker's search
  ([What the game asks the map](08-arealmap.md#what-the-game-asks-the-map)). The engine needs no names.

### [20-resources](20-resources.md)

- **Was:** types 4 and 5 were guessed to tell a sampled sound from a streamed one.

  **Now:** 2026-09-18: they tell a sound played once from one that loops
  ([What 4 and 5 decide is the loop](20-resources.md#what-4-and-5-decide-is-the-loop)).

### [09-method](09-method.md)

- **Was:** the NRes directory field at +4 was documented as "zero in every shipped file".

  **Now:** it is the element count of the member's payload. It is zero on most members, which is how the
  error survived; `ArealMap.dll` reads its areal count from it
  ([09-method](09-method.md#it-cuts-both-ways), [01-nres](01-nres.md)).

- **Q:** How `Land.map` is laid out.

  **A:** read from its loader in `ArealMap.dll`, in about an hour. Three rounds of inference from the data
  had said only what the file is not, with a partial reading of the first 5% that could not be walked
  reliably: the record size depends on a field, and the element count is not in the payload at all. This is
  where the project began to disassemble ([08-arealmap](08-arealmap.md)).

- **Was:** each face of an object's mesh had a material field, not yet found; three rounds of inference from
  the data had looked for it.

  **Now:** there is none. Stream 13 is a list of draw batches with a stride of 20 bytes, by the NRes element
  count, and not of 12 as a hex dump suggested ([09-method](09-method.md#what-the-binaries-volunteer)).

- **Was:** "nothing clears a SuperAI list entry's id", for a round, on a sweep of stores within twelve
  instructions of the list's `operator[]`.

  **Now:** a method entered with the entry as `this` writes −1 into it (`ai.dll:0x10003ffc`,
  [34-progression](34-progression/evidence/objectives.md#what-takes-an-object-off-the-clans-own-takt)).

- **Was:** the sweep for a mistaken stack slot first followed 16,973 functions, and left 27 of the cited ones
  out; `analysis/filters.py` had depth zero at every `ret` on 16,048 functions of 17,079.

  **Now:** 2026-12-28: 17,231 of 17,426 and 8 of the cited, and 16,064 of 17,079. What did it is following a
  catch block's `ret`, and one count of pops to a method
  ([09-method](09-method.md#what-following-esp-gets-wrong)).

### [18-vocabulary](18-vocabulary.md)

- **Was:** the number in `i_c01` … `i_c18` is the engine's `CICLS_` component class id, because the range
  lines up and `World3D.dll`'s resolver leaves 6, 7, 14 and 16–18 unnamed.

  **Now:** it is a weapon-type id, shared by a gun and its clips. All 588 clips of the shipped assemblies
  hang off a gun with the same number and size letter, and `i_c08` is a howitzer clip, no radar. Two small
  sequential numbers happened to overlap
  ([18-vocabulary](18-vocabulary.md#i_cnn-is-ammunition-and-nn-names-the-weapon)).

- **Was:** `bu_` and `fr_` are two sets of building models, guessed to be two architectural styles, one to a
  side.

  **Now:** there is one set and no side in the names. An `fr_` building is a `FORT` record that points at its
  `bu_`, the agent it is wrapped around ([18-vocabulary](18-vocabulary.md#fr_-and-bu_-a-building-and-its-body)).

- **Was:** a member record in a save holds, at `+64`, an ammunition part's quantity, and `+72` counts along a
  group. The table averaged the 1158 records a scan finds.

  **Now:** the records are three populations. In a model's part list `+64` is the id of the part this one hangs
  off, so an ammunition part's is its gun's, and `+72` is the part's own id, handed out lowest-free
  ([18-vocabulary](18-vocabulary.md#the-member-record-in-a-save), [17-saves](17-saves/evidence.md#the-part-list)).

### [19-descriptions](19-descriptions.md)

- **Was:** the second of each pair of figures in a research-tree record was argued to be a duration, from the
  shape of the corpus.

  **Now:** the four are the research and build costs in energy and ore, as `objects.dlb` names them; 304 of 329
  items match all four exactly ([19-descriptions](19-descriptions.md#the-four-costs)).

- **Q:** What the tech level in `objects.dlb`'s first line gates.

  **A:** closed, negatively: nothing. The game never reads that file's text, and the research tree it does read
  has no field for the level ([19-descriptions](19-descriptions.md#what-the-game-takes-from-this-file)).

- **Q:** What the closing `A<n>` of a part's classification line is.

  **A:** a size grade: the part's own letter on 358 of 395, and on a weapon the size of the round it fires, which
  accounts for 25 of the 37 that differ. Eight more keep their own letter, and twelve clip-less guns fit neither
  ([19-descriptions](19-descriptions.md#the-closing-an-is-a-size-grade-and-on-a-weapon-it-is-the-rounds)).

### [22-settings](22-settings.md)

- **Q:** What the component loaders `Comp.ini` names do.

  **A:** read, one level deep: what each allocates, constructs and returns, and which object class reaches which
  ([22-settings](22-settings.md#what-the-loaders-do-and-who-asks-for-them)).

- **Q:** What a shader component is, `CID_SHADER`.

  **A:** read: one state for the whole game, whose interface 4 greys a colour into the infrared's green and holds
  the frame's flag word. Its four loaders, the prim buffer, the shade, the atmosphere and the camera, all in
  `Terrain.dll`, ask for component 6 every time
  ([10-sky](10-sky/evidence/colour-and-fog.md#the-colour-filter-is-the-cameras-infrared-in-the-shader-component)).

- **Q:** What `Behavior.ini`'s `DefaultOrderPhase` indexes.

  **A:** nothing. It is a phase compared with a field of the behaviour, which nothing but the constructor is known
  to write, so the default order never fires ([22-settings](22-settings.md#the-default-order-which-never-comes)).

- **Q:** What `FULL_RESEARCH_TREE` does to the part lists.

  **A:** read: it skips the catalogue's test that a part is researched and in the tree, so every part is shown
  ([22-settings](22-settings.md#a-key-the-shipped-file-does-not-carry)).

### [33-units](33-units.md)

- **Was:** the unit sheet leaves out the whole unit's spare payload because it is not established.

  **Now:** it is read: the payload and the chassis's own body, less the whole weight, never below 0
  ([24-motion](24-motion/evidence/speed.md#load), [38-designs](38-designs/evidence.md#the-unit-box)). The sheet
  still does not print it ([33-units](33-units.md#what-the-sheet-shows)).

### [43-shell](43-shell.md)

- **Q:** What *Credits* scrolls, and whether the text comes round again.

  **A:** closed 2026-12-24, *read*, *measured* and *seen*: `DATA/credits.txt`, 253 lines with tags in them. It does
  not come round: the page closes to the main menu as the last row comes in at the foot
  ([43-shell](43-shell.md#what-credits-scrolls)).

- **Was:** the credits climb near a pixel a step of `credits_scroll_interval`, 0.02 s, inferred from the
  recording's 47 pixels a second on a picture 2160 high.

  **Now:** 2026-12-24: a pixel in a frame that comes more than 0.02 s after the last that moved it, so every other
  frame at 60 a second, 30 pixels a second whatever the screen's height
  ([43-shell](43-shell.md#what-credits-scrolls)).

- **Was:** the game takes a missing `REFLECTIONS` or `SUBTITLES` line of `Iron_3D.ini` as on, and only a missing
  `EMBM` as off.

  **Now:** 2026-12-29: all three are off, for a key that is not there reads as 0. openparkan had the first two
  on, and since 2026-12-30 only the subtitles ([43-shell](43-shell.md#the-video-options),
  [03-terrain](03-terrain/evidence/water.md#which-mode-a-machine-runs)).

### [06-open-questions](06-open-questions.md)

- **Q:** What the four words after an object's instance name in `data.tma` are, 0, −1, −1 and 1 on nearly every
  object, and the word after its path

  **A:** closed 2026-09-13, read, with the names `MisLoad.dll` gives them: a building's start flag, the logical id of
  the building a unit starts inside, the hall-way vertex it stands at there (13 units), and the property table's own
  leading word. They had been taken for constants. The word after the path is the object's clan index
  ([04-missions](04-missions.md#what-the-objects-words-do)).

- **Q:** Which axis each of an object's three scale floats is for

  **A:** closed 2026-09-13, read: x, y and z scale the model's own axes, and the radius takes the largest. The data
  cannot show it, as the three are equal on all 864 placements. The game applies them to trees and stones alone
  ([04-missions](04-missions.md#the-scale)).

- **Q:** What the second `int32` of an areal's edge is

  **A:** closed 2026-09-13, measured: the twin edge, the index of the same edge in the neighbouring areal. It is right
  on 193418 of 193418 shared edges, and −1 on every boundary edge ([08-arealmap](08-arealmap.md#layout)).

- **Q:** What an areal's sub-blocks are, the `B` in its record

  **A:** closed 2026-09-13, read: carried and never used. A sub-block is three more edge pairs and a list of points;
  the loader (`ArealMap.dll:0x10007640`) steps over both and keeps no field for `B`, and no shipped map has one
  ([08-arealmap](08-arealmap.md#layout)).

- **Q:** Where the path graph that `MHallWay` walks is kept

  **A:** closed 2026-09-07: in the building's own model, mesh stream 17
  ([07-objects](07-objects/evidence/meshes.md#buildings-carry-an-interior-path-graph)).

- **Q:** What the second `float32` of an `.ndp` record is

  **A:** closed 2026-09-13, read: a density. Times the node's volume it is the node's mass. It falls as a node grows,
  which had once ruled a mass out, and is what a density does ([24-motion](24-motion/evidence/speed.md#load)).

- **Q:** What a pose key's `time` is

  **A:** closed 2026-09-13, measured: the frame at which its run first names the key, which is what a player of the
  animation interpolates between ([07-objects](07-objects/evidence/meshes.md#animation-stream-19-over-stream-8)).

- **Q:** Why 25 of the 1414 attachments have a socket that turns the part by 120°

  **A:** closed 2026-09-13, read, as far as the game goes: the turn never reaches the picture. Mounting drops the
  part's root node and hangs its children on the socket (`AniMesh.dll:0x1000a7dd`), and the roots of all 1417 mounted
  parts are empty ([07-objects](07-objects/evidence/files.md#how-parts-attach)). Why the artists turned them is not
  known.

- **Q:** What bit `0x80` of the ground's draw order does, set on 76 faces of `ILKON` and 13 of `SC_3`

  **A:** closed 2026-09-13, read: nothing. The landscape's draw reads bit `0x10` of the byte alone
  (`Terrain.dll:0x1004399a`), and the game's own rebuilders write the other bits as `0x48` through masks that leave
  bit 7 as it was ([03-terrain](03-terrain/evidence/file.md#what-the-engine-does-with-the-byte)).

- **Q:** Who loads a texture without its alpha

  **A:** closed 2026-09-14, read: `World3D.dll`'s material loader, for every ordinary lit skin (directory flags bit 1)
  unless `EMBOSS_BUMP` is on. So 171 of the 279 textures in a format with alpha are loaded without it
  ([02-texm](02-texm.md#who-loads-a-texture-opaque)).

- **Q:** What makes a piece of a model draw lit or unlit: the draw asks whether the batch record's `[+0x20]+0x10` is 0
  (`Terrain.dll:0x100455e4`)

  **A:** closed 2026-10-01, read and measured: whether the model has vertex colours of its own, stream 16, which none
  of the 435 shipped models has. So every piece of every model is lit
  ([11-effects](11-effects/evidence/lights.md#the-vertices-are-lit-by-the-shades-own-lighter)).

- **Q:** Who sets flag 4 of a batch's word, which has the draw take the batch's material at a given moment of its
  animation (slot 5, the record's `+0x1c`) and not by the world's clock (slot 3)

  **A:** narrowed 2026-10-01, read and measured: the model's file, on 112 of the 15153 batches. The word a draw sees
  is the file's, with `0x20` alone added on a doorway's
  ([07-objects](07-objects/evidence/materials.md#materials-are-per-batch-not-per-face)). What gives the moment is
  still open ([06](06-open-questions.md#on-no-other-page)).

- **Q:** Whether the ground's texture coordinates are over 1024 as a model's are: the landscape's vertex build
  multiplies the pair it is handed by 1/1024 (`Terrain.dll:0x1002bcdd`), where the ground was drawn over 256

  **A:** closed 2026-10-01, read and measured: they are
  ([03-terrain](03-terrain/evidence/file.md#the-uv-unit-is-1024)).

### The to-do list, and the 3D viewer

- **Was:** an object's angle was turned the other way about the vertical, so every placed object faced wrong. Only the
  bridges could show it: their halves did not meet.

  **Now:** 2026-09-08: the angle applies as it stands. The two halves of all nine bridges join to within a unit, where
  the negated angle joins none ([04-missions](04-missions.md#the-rotations-sense)).

- **Was:** the byte of a `MAT0` entry that is 100 on 3138 of the 3143 entries is a marker.

  **Now:** 2026-09-09: it is the alpha of the entry's ambient colour, in per cent. `FIRESTORM`'s frames run 0, 60, 80,
  90, 95 and 100, a fade-in. The 34-byte entry was settled against twelve other pairs of start and stride: only under
  it does none of the 12572 alpha bytes pass 100
  ([07-objects](07-objects/evidence/materials.md#the-material-chain)).

- **Was:** the names of a material's textures, taken out by pattern, took in the byte in front of them where it was a
  letter or a digit. `B_MTP_04`'s texture read as `qqds.7` where it is `MTP_04.0`, and `FIRE_SMOKE`'s frames as
  `0FAIR.0` to `7FAIR.0` where all fourteen name `FAIR.0`: the digits were the frames' cells. 891 of the 905
  materials named a texture that exists.

  **Now:** 2026-09-09: read by offset, all 905 do
  ([07-objects](07-objects/evidence/materials.md#the-material-chain)).

- **Was:** a batch's first vertex and vertex count were expected to divide a model's vertices among its batches, and
  did on only 69 of the 435 models.

  **Now:** 2026-09-10: they are Direct3D's `BaseVertexIndex` and `NumVertices`, how far the batch's indices reach. The
  count is the largest index plus one on all 15153 batches, and two batches may use the same vertices
  ([07-objects](07-objects/evidence/meshes.md#indices-are-batch-relative)).

- **Q:** How much of the ground blends from one material into another

  **A:** 2026-09-07, measured: stream 14, the second material's strength, is under 1.0 on 19663 of the 41404 vertices
  a face with two materials touches, and exactly 1.0 on the other 258046
  ([03-terrain](03-terrain/evidence/file.md#a-faces-second-material)).

- **Was:** `Behavior.dll` loads the `.scr` scripts.

  **Now:** 2026-09-11: `ai.dll` does ([15-behaviour](15-behaviour/evidence/scripts.md#the-file)). `Behavior.dll` has
  the research tree ([16-research](16-research/evidence.md)).

- **Was:** a save refers to parts by their research ids as well: four of its references were in no archive, and the
  ids were said to be stored where the member's name goes.

  **Now:** 2026-09-12: the four were names in another case, `R_L_03` for `r_l_03`. The search had asked for the exact
  letters, and the explanation was made up to fit. It had also missed a fifth of the references, those with the member
  128 bytes after the archive's name and not 32. All 1342 resolve
  ([17-saves](17-saves/evidence.md#the-member-references)).

- **Was:** the second byte of a save's header tells a campaign's save from a single mission's.

  **Now:** 2026-09-13: it is the difficulty; the mission's path is what says campaign or single
  ([17-saves](17-saves/evidence.md#the-header)).

- **Q:** Which numbers of an emitter shape its random direction, which `Effect.dll` works out in one routine
  (`0x1000c1a0`) that is handed three factors

  **A:** not found, 2026-09-12: the routine's calls (`0x1000c02d` and `0x1000c188` among them) hand it small whole
  numbers, a float, a flag and four pointers to memory that is empty in the file, and none of them reads an effect's
  record there. Following the pointers showed that `analysis/pe.py` mapped addresses wrongly, which was mended
  ([11-effects](11-effects/evidence/running.md#two-handles-followed-one-of-them-dead)).

- **Q:** How the 3D viewer chooses a model's level of detail

  **A:** 2026-09-09: by its size on the screen. It changes level at set multiples of the model's own radius, so a lamp
  post and a factory change at the same size and not at the same distance. With a whole map in view that draws 189,804
  triangles of the 864 placed models where level 0 alone is 641,530, for 2.1 MB more in the file. *Detail levels* turns
  it off.

- **Q:** How the 3D viewer opens a building

  **A:** 2026-09-10: *Cut away* leaves out the outside pieces (`o*`) of the 21 models that have an inside. Every
  placement shares its model's triangles, so one change opens all of a kind. A model with nothing inside is left
  whole, as cutting it would make it vanish.

- **Q:** How the 3D viewer moves its models

  **A:** 2026-09-09: each piece is a bone, and a gun hangs from the bone of the piece it is mounted on, so a walking
  chassis carries its guns. A moving model's corners are stored in a cube and not in its own box, because a turn does
  not survive a scale that differs from axis to axis. All copies of a model move in step, each playing the one track
  its file has from end to end. *Animate* turns it off.

- **Q:** In what order the 3D viewer draws what can be seen through

  **A:** 2026-09-09: the dome, the stars and the clouds; everything solid; the water, the rain and the ground plans;
  and the lens flare last, over the picture. The water writes no depth. That is safe because a map's liquid is one flat
  sheet, so it never covers itself.

- **Was:** the ground in the 3D viewer flickered. Its two materials were drawn as two sheets in the same place, whose
  depths came out a hair apart.

  **Now:** 2026-09-07: both are drawn at once, the triangles sorted by their pair of materials, in 5 to 8 groups a map
  where there were 3 to 5. What still flickered was the map's second level of detail, drawn with the first
  ([03-terrain](03-terrain/evidence/drawing.md#drawing-both-makes-the-ground-flicker)).

- **Was:** a bunker's base and the ground under it changed places as the 3D viewer's camera went round. Ordinary depth
  tells apart about half a unit at 3 km, in a scene that runs from a chassis of 1.5 units to a sky dome of 26,000.

  **Now:** 2026-09-09: the viewer asks for a logarithmic depth buffer, which tells apart about 0.002 units there.
