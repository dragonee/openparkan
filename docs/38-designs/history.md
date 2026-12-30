# History

## Closed on this page

- **Q:** **The grade's source.** That the factory record's `+0x30` holds the
  building's size class is derived from its other readers, not from its writer.

  **A:** **Read**, and **measured**: the record's bind (`0x1007e3c0`, slot 3 of every
  record) stores property `0x201` there (`0x1007e549`), the behaviour's size
  class, a building's from its root's fourth letter; the 28 placed factories are
  grades 4, 3 and 2 ([The catalogue](evidence.md#the-catalogue)).

- **Q:** **`Epower`.** The engine's "Power" figure, device value `0x79` (LEng1 3.1
  MWt), is not traced to a record value.

  **A:** **Read**: component query `0x1200`,
  a class-5 engine's power figure × its value 0 × its condition
  (`Control.dll:0x1002c23c`); LEng1's 4.5 × 0.7 prints 3.1, as the recording's
  box does ([A part's box](evidence.md#a-parts-box)).

- **Q:** **The part box's number format.** The recording prints one decimal on every
  template; the formatter that ignores the template's decimals field was not
  read.

  **A:** **Read**: the row draw formats every value `"%6.1f"` (`0x1006eb5e`)
  and never reads the template's width or decimals
  ([A part's box](evidence.md#a-parts-box)). With it, the properties behind
  `capacity` (113, the batteries' summed value 0), `throughput` (164, device 0's
  power figure), `shotnum` (`0x800`, a gun's magazine) and `blast` (`0x900`, the
  reach of the round a gun makes as it links) are read, and `regener`'s was
  already ([26-damage](../26-damage/evidence/life.md#repair-a-units-own-repair-unit-switched-on-and-off)).

- **Q:** **The turret and gun fits.** They were read only as far as their `_df`
  lookups (`0x10052a92`, `0x100532ed`) and the turret flag. What they do to
  guns already on a replaced turret, or to clips when a gun is swapped, is not
  read. `openparkan.designs` drops the old turret's subtree and a socket's old
  gun.

  **A:** **Read**: neither fit is ever handed a filled socket — the takt adds a
  turret or a gun only into an empty row (`0x100509ba`, `0x10050a0e`) — and the
  removal that must come first takes a turret's radar, deflector, guns and their
  clips, and a gun's clip, rows and all (`0x10053df0`, `0x10054210`;
  [Fitting](evidence.md#fitting)).

- **Q:** **What the design state's `+0x370` is.** All three readers of the design's
  `Type` begin with `cmp byte ptr [ecx], 0x61` on it and answer `0x20000000`,
  an animal, when it matches (`0x1004f318`, `0x100514fb`, `0x100544f9`).

  **A:** **Read**: it is the **destination panel's** (the designer's `+0xbca0`), the
  Chassis tab's string (`+0x36c`, its text at `+0x370`), and it holds the
  designer's kind string. The layout (`0x1004dff0`) copies the string it is
  given to `+0xb668` and hands it to both panels' builders (`0x1004ebca`,
  `0x1004ebd6`); the destination's builder (`0x1004bf70`) copies it into that
  string (`0x1004ca24`–`0x1004ca91`). The factory lays the designer out with
  `"r"`, and a clear with `r_`, `fr_` or `a_` (`0x100513c5`), so the test finds
  `a` in the animal designer alone, which nothing opens. The line in
  [30-turrets](../30-turrets/evidence.md#the-turret-decides-what-the-unit-is) that read it
  as the chassis's name is corrected there.

## Closed from the queue

### Turrets, weapons and camera

- **Q:** What the design state's `+0x370` is — the string all three readers of a design's `Type` test
  before anything else, answering `0x20000000`, an animal, when it begins with lower-case `a`.

  **A:** **stale**, answered in [38-designs](README.md#what-isnt-known) since `55aa79d`
  (2026-09-21) and never ticked here: it is the destination panel's Chassis tab string (`+0x36c`,
  its text at `+0x370`), which holds the designer's kind string; the factory lays the designer out
  with `"r"`, so the test finds `a` in the animal designer alone, which nothing opens.
  [30-turrets](../30-turrets/) is corrected there.

- **Q:** Where the unit constructor's page item names (`+0xc4`) come from.

  **A:** **stale**, answered in
  [38-designs](evidence.md#fitting) since `a11a504` (2026-09-14), while
  [28-chassis](../28-chassis/README.md#what-isnt-known)'s own list still asked it. Re-read by the
  coordinator and struck there (`a32487d`): choosing a chassis makes each row with the row
  constructor (`iron3d.dll:0x10046610`) and assigns into its `+0xc4` a node's label for the turret
  page (`0x10051e8a`) and, past the `i_brn_` slots, a controller slot's label for the armour and
  internal pages (`0x10052066`).

### Mission 02, *The Constructor*

- **Q:** [M11] That the factory record's `+0x30`, the grade the chassis page is taken over, is the building's size class.

  **A:** closed 2026-09-21: the writer is found. `iron3d.dll:0x1007e3c0`, slot 3 of the base record's vtable `0x100e6548`, is called first by the building record's bind (`0x10032d69`) and the unit record's (`0x10074d68`) and by nothing else; it asks the object's interface `0x10` slot 26 for `0x201` and stores the first dword at `+0x30` (`0x1007e538`–`0x1007e549`, checked). `MBehaviour` answers with `+0x960`, the size class, a building's from the fourth letter of its root name (`Behavior.dll:0x1000cee0`: l 2, m 3, b 4, e 5). *Measured*: the 28 placed factories are 16 `fr_b_plant` (4), 2 `fr_m_plant` (3) and 10 `fr_l_plant` (2). The engine was right; the same bind answers the unit record's `+0x30`, docs/31's old line ([38-designs](evidence.md#the-catalogue)).

- **Q:** [M11] The part box: `Epower`, the properties behind `regener`, `capacity`, `throughput`, `shotnum` and `blast`, and the formatter that prints one decimal whatever the template asks.

  **A:** closed 2026-09-21; `regener` was **stale**, component query `0x1100` in docs/26 (`577891e`) before the line was queued. The row draw `0x1006ea50` pushes the constant `"%6.1f"` (`0x10104d98`, its one reference at `0x1006eb5e`, checked) and never reads the template's width or decimals. `Epower` is query `0x1200`, a class-5 engine's power × its value 0 × its condition — LEng1's 4.5 × 0.7 prints the recording's 3.1; `capacity` the sum of every battery's value 0 (property 113); `throughput` device 0's power (property 164); `shotnum` the magazine (query `0x800`), printed as a float; `blast` the gun's `+0x178`, filled from its round's `0xa5` — node 0's `.exp` radius raised by how far each other node's blast reaches. *Measured* over 58 clips: 14 direct-hit rounds print 1.0, the winged SSMs 60.7 and 45.5; no tree names `Adfactor` or `product`. **The engine was wrong** on `Epower`, `shotnum`, `blast` and the columns' right edges (x+125 and x+128, not 120 and 123), and is fixed ([38-designs](evidence.md#a-parts-box)).

- **Q:** [M11] What the turret fit does to guns on a turret it replaces, and the gun fit to a clip on a gun it replaces.

  **A:** closed 2026-09-21: **neither fit is ever given a filled socket**. The takt adds a turret or a gun only into an empty row (`0x100509ba`, `0x10050a0e`), and to change a part the player takes it off first: a turret's removal (`0x10053df0`) takes its radar, deflector and each gun with it through `0x10053a50`, and a gun's (`0x10054210`) its clip. The engine behaved so already, its interface fitting only empty slots; `fit_turret`, `fit_gun` and `openparkan.designs` now refuse a filled one ([38-designs](evidence.md#fitting)).

## Readings since corrected

- **Was:** [07-objects](../07-objects/) had a mesh's stream 10 as one zero `uint32` a sub-object.

  **Now:** 2026-09-14: it is a label a node, and a zero is an empty one. A socket's label is the prefix of the parts it
  takes ([Sockets carry the part prefix they take](evidence.md#sockets-carry-the-part-prefix-they-take)).

- **Was:** 44 of the 58 clips fire a round of one node that blasts.

  **Now:** 2026-12-30: 38 do. With the six winged missiles' packs, whose rounds have four nodes, 44 fire a blast, and
  the other 14 a direct hit ([A part's box](evidence.md#a-parts-box)).
