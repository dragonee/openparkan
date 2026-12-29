# History

## Closed on this page

- **Q:** What the satellite map's `+0x230` rectangle is, which the column's click tests
  before the buttons.

  **A:** **read**: the exit button at the right end of the
  commander's map's title bar, (605, 43)–(640, 63), stored by the draw from the
  pen after the title (`0x10073968`–`0x1007399b`); a click in it closes the map
  ([What a click on the column does](evidence.md#what-a-click-on-the-column-does),
  [35-hud](../35-hud/evidence/screens.md#the-commanders-variant)).

- **Q:** The record words the icons are tinted and picked by: `+0x30` (1 to 4 for a unit,
  1 to 5 for a building) and a unit's property `0x207`.

  **A:** **read**: `+0x30`
  is the size class the bind stores from property `0x201` for a unit's record
  and a building's alike (`0x1007e549`), tinting a unit's icons by the table at
  `0x100773ec` and a building's by `0x100347dc`. Property `0x207` is the
  behaviour's answer, the chassis profile's `ChassisType`, which picks the
  second icon by `0x100773fc`. All 296 placed units read 1 to 4 on both, and
  all 167 placed buildings 2 to 5 ([The box](evidence.md#the-box),
  [The building pages](evidence.md#the-building-pages-5-to-8)). Still
  open: the caller's colour a value outside the tables would keep, which no
  shipped object reaches.

- **Q:** What slot 7 of a unit's object does 0.6 s after *Explode!*.

  **A:** **read**:
  the object is the unit's `ILifeSystem`, and slot 7 is its kill: node 0 loses
  the object's whole maximum, past the armour, unless the unit is invulnerable
  ([Explode!](evidence.md#explode)).

- **Q:** What `0x10034230` accepts for an upgrade row, and what `0x80000200`, the Type
  given its own building icon, is.

  **A:** **read**: a building of the clan, not of
  five refused Types, not in its sphere, alive, below the top of its scheme,
  whose next `.dat` is researched whole (`0x10034282`–`0x100343d6`), in
  [Which rows it offers](evidence.md#which-rows-it-offers); the research requirement is
  read, no longer derived from Mission 03. `0x80000200` is
  `BUILDING_MAINTELEPORT` (`MISSIONS/SCRIPTS/varset.var`, line 169), the main
  teleport, which the test refuses outright.

- **Q:** The research panel's contents and controls

  **A:** **read**, above.

- **Q:** **The research panel's text colours.** The box's name is drawn in `GAME_FONT`'s
  current colour, set by whatever drew before it. It reads white in the
  recording.

  **A:** **read** 2026-12-13: what drew before it is the page header's title,
  drawn just before the panel in `0xffffffff` (`0x10083afa`), so it is white on every
  machine ([What it draws](evidence.md#what-it-draws)).

- **Q:** The box's clip 5 inside its frame.

  **A:** **corrected** 2026-12-13: there is none. The
  call read as a clip stores the box's own rectangle taken in by 5, and the contents
  are placed from its corner, (56, 25) ([What it draws](evidence.md#what-it-draws)).

- **Q:** What the wingman menu's rows look like beside the commander's.

  **A:** Answered:
  with a number, the row draw (`0x1009c8e6`) puts `ending_text` and a 12-wide
  number box before a 150-wide bar
  ([31-packages](../31-packages/evidence/orders.md#the-wingman-menu-from-first-person)).
  Without one, it starts with `ending_stub` (variant 0, `0x1009c8b2`), not
  `ending_text`. The strip's two ends are `ending_stub` as well (`0x1007b276`,
  `0x1007b32d`).

- **Q:** Which robots answer query 2 (slot 4, `edx` 2) with 0 or less, and so show
  the towers' cell alone (`0x10077342`–`0x100773d1`).

  **A:** **read** and
  **measured**: the query is the device manager's id 2, the batteries'
  capacity, which answers a negative capacity at once (`Control.dll:0x1002b519`)
  and otherwise only a sum above 0. 17 of the 374 robot designs carry one, all
  walking warriors on the *Small Tower* chassis `R_B_06` (its battery −1), and 28
  of the 267 placed robots are among them; 355 answer above 0 and the 2 target
  dummies fail ([The box](evidence.md#the-box)).

- **Q:** The width of the piece a building row's icon stands in.

  **A:** **read**: 19, the
  icon piece `0x1009a7a0` the unit rows use, as wide as `body_text` is tall
  (`0x10096339`), so a row's buttons start at x 85
  ([The building pages](evidence.md#the-building-pages-5-to-8)).

## Closed from the queue

### Mission 02, *The Constructor*

- **Q:** What commander pages 1–4 and 6–8 show from first person.

  **A:** closed 2026-09-21, **stale in substance**: what those pages show is docs/41's ("The pages"). What was left is which are ever up from first person, and it is only 4 and 5: only the pods turn the page in mode 5 (`0x10062723`, `0x1006276a`), the column's buttons work in modes 3 and 4 alone (`0x1008439b`) and the page keys in mode 3 (`0x10071782`), and none of the other 40 calls of the page setter was found turning a page in mode 5. The engine was right ([41-commander](evidence.md#the-pages)).

### Mission 03, *The Field Base*

- **Q:** [M12] A unit record's `+0x30` and property `0x207`, and a building's `+0x30`: they pick and tint the panel's icons.

  **A:** closed 2026-09-28: `+0x30` is the size class, written for unit and building records alike by one bind from property `0x201` (`0x1007e538`–`0x1007e549`). A unit's icons (`0x10077120`) are tinted through the jump table at `0x100773ec` — 1 `0xffffe7ff`, 2 `0xffff8080`, 3 `0xff80ff80`, 4 `0xff8080ff` — and a building's (`0x100344e0`) through `0x100347dc`: 1 white, 2 red, 3 green, 4 and 5 blue. The first unit icon is picked by the Type compared whole; `0x207` is the chassis profile's `ChassisType`, and it picks the second through `0x100773fc`. All 296 placed units fall inside the tables (sizes 13/140/75/68, ChassisTypes 58/127/58/53), and the 167 buildings are 107/27/25/8 for sizes 2–5. The engine gave every unit the flyer's second icon and every building row red; it now picks and tints as read, which the Mission 04 recording's HQ and helicopter rows at 84 s match ([41-commander](evidence.md#the-box)). Left: [below](README.md).

- **Q:** [M12] What slot 7 of a unit's object does 0.6 s after *Explode!*

  **A:** closed 2026-09-22: the record's `+0x48` is the unit's `ILifeSystem`, and its slot 7 is the kill (`Control.dll:0x1000eb70`): unless the invulnerability byte `+0x5ac` is set, node 0 loses the object's whole maximum through `0x10010f30`, past the armour. The takt (`iron3d.dll:0x10075680`) runs it once more than 0.6 s (`0x100e64ec`) have passed since the click's stamp. The engine drew the button and did nothing; it now blows the unit up, pinned on Mission 03 ([41-commander](evidence.md#explode)).

- **Q:** [M12] What `0x10034230` accepts for an Upgrade row, and what Type `0x80000200` is

  **A:** closed 2026-09-22: it refuses five Types (generator, hangar `0x80000040`, main teleport, bridge, ruin; `0x10034282`–`0x100342b5`), then asks property `0x20c` at 0, an owner word other than `0xfffe`, a level `0x209` below the scheme count less one, and **every part of the next level researched**, by the count a Build row uses (`0x1008b130`) — read now, where it was derived from the recording. The click sends each selected unit to its nearest accepted building; the engine sent all to the first. `0x80000200` is `BUILDING_MAINTELEPORT` (`varset.var` line 169) ([41-commander](README.md)).

- **Q:** The research panel's contents and controls (page 4)

  **A:** read and built in M13 ([41-commander](README.md)).

- **Q:** [M12] Which robots answer query 2 (slot 4, `edx` 2, the one that names a *Tiny Tower*) with 0 or less: a walking warrior that does gets the towers' building cell for its first panel icon and a blank second (`0x10077342`–`0x100773d1`), and the engine draws the towers' cell alone ([41-commander](evidence.md#the-box)).

  **A:** closed 2026-09-29: the record's `+0x64` is the unit's `IDeviceManager`, and query 2 its id 2, **the batteries' capacity** (`Control.dll:0x1002b4e9`): over the class-`0x13` components it answers the first capacity below 0 at once (`0x1002b519`), else the sum when that is above 0, else nothing. **17 of the 374 robot designs** under `UNITS` are *Tiny Tower*s, every one a walking warrior on the *Small Tower* chassis `R_B_06`, whose own unslotted battery is −1; the control: 355 answer above 0, and the 2 target dummies, with no battery, answer nothing — the recording names one *SSW-1 Warrior*. 28 of the 267 placed robots are, in 7 missions. A building row's icon stands in the same 19-wide piece (`0x10096339`), its buttons from x 85, not 86. Along the way: every unit the game names raises its clan's count — the hero, animals and *Tiny Tower*s too (`0x10075eb2`) — and the engine skipped the hero, naming Mission 03's builder SWB-1 where the recording shows SWB-2. The engine was wrong on the icons, the piece and the count; all fixed, units counting in the clan they were placed in ([41-commander](evidence.md#the-box)). A *Tiny Tower*'s −1 battery is a line [below](README.md).

### Mission 04, *Teleport*

- **Q:** [M13] The research box's name colour and its clip 5; the part preview draws larger than the
  game's.

  **A:** closed 2026-12-13, read. **There is no clip of 5**: `iron3d.dll:0x100670d0` only stores a
  rectangle, and everything is placed from the corner it leaves. The name is drawn in colour 0, which
  keeps the font's last (`services.dll:0x10001d0d`), and the text before it is the page's title, in
  `0xffffffff` (`0x10083afa`). The preview's camera stands off the part's node sphere, 6.09 on the
  Large Battle Turret where the engine took its vertices' 4.76, and the silhouettes now agree to about
  a pixel ([41-commander](evidence.md#what-it-draws)).

## Readings since corrected

- **Was:** the research box is clipped 5 inside its frame, and its contents are placed from the frame's own
  corner: the name, the preview and the batch button stood 5 too far left and up.

  **Now:** 2026-12-13: there is no clip. The call (`0x100670d0`) stores the box's rectangle taken in by 5, and
  every place is counted from its corner, (56, 25) ([What it draws](evidence.md#what-it-draws)).
