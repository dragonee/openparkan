# Evidence: wrecks

What [wrecks.md](../wrecks.md) rests on, under the same headings. Addresses with no module are
`Control.dll`'s.

## How damage shows

### What a damaged node, a destroyed part and a dead unit draw

Status: *read*, and *measured*.

`Control.dll` keeps a node's life in a 44-byte record (`+0x55c`): `+4` its
parent, `+8` life, `+0x14` life ÷ maximum, `+0x18` its stage, `+0x1c` its
stage count, `+0x24` its explosion, `+0x28` its status. It tells the unit's
mesh what to draw through `IAnimation` (`+0x20`), whose `AniMesh.dll` node
records are 0x130 bytes (`+0x1a8`): `+8` the mesh node, `+0x14` a flags word,
`+0x18` the parent, `+0x1c` the stage value, `+0x124` life ÷ maximum.

**What the loader takes from the mesh** (`0x1000f940`).

- The parent: query `0xd`, the mesh record's `+0x18` (`AniMesh.dll:0x1000523d`).
- Status bits from query `0xe`, **the mesh node's own flags word**:
  `0x200` → status 1, a vital node (`0x1000f9aa`, `test ah, 2`); **`0x100` →
  status 2, a node that is never hidden** (`0x1000f9bd`); `0x400` → 4 and `0x1`
  without `0x80` → 8, a node that copies its parent's life fraction or its stage
  (`0x1000f9d0`, `0x1000f9e3`; `0x1001130e`–`0x10011344`). *Measured* 2026-12-20: the two
  are on 221 of the install's 1,912 nodes, exactly `fortif.rlb`'s nodes of 0 hit points
  ([Hit points](life.md#hit-points)).

  **That query `0xe` is the mesh word, and not the runtime record's own, is
  read.** `AniMesh.dll:0x100051f0` is the node query: it strides the 0x130-byte
  records from `+0x1a8` and dispatches ids `0xa`–`0x10` through the table at
  `0x100052fc`, anything else answering nothing (`0x100052f5`). Id `0xa` answers
  the **runtime** record's flags word, its `+0x14` (`0x10005221`) — the word
  `IAnimation` slot 8 writes, whose bit 1 is *hidden* and bit 4 *flying*
  ([The stage](#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw) and
  [Parts knocked off](#parts-knocked-off), below).
  Id `0xe` (`0x10005242`) is a different word: it takes the pointer at the
  record's `+0x12c`, dereferences it, indexes it by the record's `+8` at a
  **stride of 38 bytes** and reads the `uint16` at offset 0, zero-extended —
  the mesh's stream-1 node record and its first field
  ([07-objects](../../07-objects/evidence/meshes.md#nodes-slots-and-levels-of-detail)). Ids `0xd`,
  `0xf` and `0x10` are the parent, the area and the volume, as above. The four
  bits the loader tests settle it from the other side: bit 0 of the mesh word is
  the documented *interior* bit, measured on 1564 sub-objects, while bit 0 of
  the runtime word is *hidden*, which nothing is at load — read that way status
  8 could never be set on anything.
- **The stage count**: `IAnimation` slot 18 (`AniMesh.dll:0x10005840`) counts
  variants 0, 1 and 2 in a row whose level-0 slot exists; none gives 1
  (`0x1000fa0b`).

**The stage** (`0x10011220`) is `N − ceil(N × life / max)`, held to *N*
(`0x10011346`–`0x10011389`). When it changes, a rise plays the node's `.exp`
when it names one (`0x100113b2`–`0x100113be`). Then:

- **The block drawn.** `IAnimation` slot 17 is given the stage held below *N*,
  `min(stage, N − 1)` (`0x100118b1`–`0x100118c4`), into the node's `+0x1c`
  (`AniMesh.dll:0x10005810`). The mesh draw asks every node for
  `slot_index[stage × 5 + level]` (`0x100124d0` with variant −1, which reads
  `+0x1c`; `0x10014e65`), and a node with no slot there draws nothing.
- **The last stage hides the node.** At stage *N* — which only a life of 0
  gives — a node without status 2 goes through `0x10011920` with 0
  (`0x100118cd`–`0x100118e2`). That sets status `0x20`, and sets **flag 1 in
  the mesh record's flags word** through `IAnimation` slot 8 (`0x10011a52`;
  slot 8 is `AniMesh.dll:0x10005500`, which clears the flags it is given when
  its operation word is odd and sets them otherwise). It also takes the node's area,
  its volume and **everything its record weighs, the devices on it included**, out of
  the totals, and recomputes the live limits
  ([24-motion](../../24-motion/evidence/speed.md#what-a-nodes-last-stage-takes-out-of-the-load)).
  Leaving stage *N* again, under repair, clears flags 1 and 4
  (`0x1001199e`).
- **A node with flag 1 is gone from the world.** The mesh draw skips it
  (`AniMesh.dll:0x10014e57`, and the second draw loop at `0x100150a2`). So do
  the node visitors of the two walk-face queries (`0x1000ce90`, `0x10015b60`),
  the collision push (`0x1000dfe0`), the segment query (`0x10010dc0`) and the
  point-in-part test (`0x100106d0`), each answering nothing for it, and the
  subtree draw a building's parts go through (`0x100101d0`). A hidden part is
  not drawn, not stood on, not collided with and not struck. Its object's
  sphere is not changed
  ([What a hidden node is left out of](hits.md#what-a-hidden-node-is-left-out-of)).

**In the shipped files** (*measured*):

- **Stage counts** across the 2340 nodes of the meshes the library's records
  name: 1 on 1598, 2 on 130, 3 on 15, and no level-0 slot on 597 (counted as
  1).

## What goes with a destroyed part

Status: *read*.

**Children go with their parent** (`0x10011130`). After a tick's hits the
walk runs from node 0 down (`0x10013127`, `0x10013136`). A node whose stage
rose, or which is destroyed, hands each child a hit of minus its life
(`0x100111df`–`0x100111ed`). The child is marked `0x80` when the parent is
flying off (status `0x40` or `0x80`) and `0x100` otherwise
(`0x100111ab`–`0x100111d4`).

## Parts knocked off

Status: *read*.

**A destroyed part is first knocked off** (*read*). Before that walk, every
node with status `0x10` is offered to the control system's main-interface
slot 25 (`0x100102a0`, from `0x10012fce`–`0x10012fe2`). It takes a node:

- with a parent (`+4` not −1), on an agent that is not a building (kind 3);
- whose status has none of `0x1ce` (`0x100102dc`) — not never-hidden, not
  copying, not already flying or marked;
- while the byte at `0x100424a0` is set. The static initialiser
  `0x10006350` (listed at `0x1003e1bc`) sets it to 1 and `0x100424a4` to
  3000.0, and nothing else writes either.

The part gets status `0x40`, flag 4 in its mesh flags word (`0x10010741`),
and a 0x88-byte flight record in the list at `+0x568` (`0x10010720`) that
ends 3000 ms on (`0x10010613`). **While it flies its stage is skipped**
(`0x10011306`), and so is that of each child it takes down (`0x80`). They
stay drawn, and they hang off the flying part (*derived*: a child's model
matrix is its parent's times its own,
[07-objects](../../07-objects/evidence/meshes.md#node-poses)). The flight update
(`0x100131da`–`0x100135b6`) moves the part, lowers its velocity's z each tick
(`0x100133a2`) and hands its matrix to the mesh (`IAnimation` slot 5,
`0x100133fe`). At its end time
(`0x10013494`), or earlier when a world query ends it (`0x100134c1`), the
record goes and the part's status turns `0x40` into `0x100`
(`0x10013568`–`0x1001357c`). The walk from node 0 then runs (`0x100135b6`): the
part reaches stage *N*, **its `.exp` plays and it is hidden**, and its
children with it. What the push, the turn and the query are is read
[below](#how-a-knocked-off-part-flies).

### How a knocked-off part flies

Status: *read*.

*Read* 2026-12-18, the knock-off (`0x100102a0`), the box it measures by (`0x10010760`) and the
flight update (`0x10013180`).

**Which hit sends it.** The knock-off is handed a node and the **hit record** that offered it.
A direct hit offers the node it struck once it is destroyed (`0x1000ee2e`–`0x1000ee4e`), a blast
every destroyed node of each object it reaches (`0x1000ed83`–`0x1000edba`) and of the object that
went off (`0x10012fce`), each after the hit is dealt. A node destroyed by no hit — the burn, the
ground's loss — is offered nothing and takes its last stage where it stands; one a parent's walk
takes is marked `0x80` or `0x100`, which bar it.

**What it weighs, and the box.** `0x10010760` sums the life record's `+0x20` — density ×
volume, armour, the devices on it ([24-motion](../../24-motion/evidence/speed.md#what-a-nodes-last-stage-takes-out-of-the-load))
— of the node and, down from it, of every child without status `0x10` (`0x100107ec`), and takes
the box of each: interface `0x20` slot 4, the eight corners of its level-0 slot box in its
current variant through its matrix (`AniMesh.dll:0x1000f760`). A node with no standing child keeps
its own eight; one with some starts from two opposite corners of its own and takes in all eight of
each child's, the box round them standing for its eight (`0x100121a0`, `0x10012310`).

**The launch**, the hit's damage `D` (`+0x34`, the whole of it), its centre `h` (`+0x1c`), the
mass `M`, the box's middle `c` and the node's origin `p`:

| | | |
|---|---|---|
| push | `s = D × 0.08 ÷ max(M, 1)`, m/ms | `0x10010398`–`0x1001041d` |
| its way | `d = (c − h)` made unit | `0x100103b9`–`0x100103fa` |
| velocity | `d × min(s, 0.03)` — at most 30 m/s | `0x10010562`, `0x10010655` |
| turn | `u × d`, `u` = `s` along the hit's own axis `+0x28` for a direct hit, along `(p − h)` made unit for a blast | `0x1001044c`–`0x10010558` |
| its rate | `min(|u × d|, 0.01)` rad/ms — at most 10 rad/s; under `1e-4` no turn at all (the byte `+0x68`) | `0x10010595`, `0x100105d2` |
| pivot | `c − p` | `0x10010433` |

A direct hit's own axis is what its `.exp`'s placement picks off the round
([11-effects](../../11-effects/)): the round's second axis, its flight, on 25 of the 54 kind-2
`.exp` (placement 0), and the struck face's vector on the other 29 (placement 7) (*measured*).
**Under a push and a turn of `1e-5` both, nothing is knocked off** (`0x100105aa`–`0x100105cc`):
`|u × d|` is never more than `s`, so that is a hit under 1/8,000 of the mass it would move, which
then takes its last stage where it is. The record (0x88 bytes) keeps the time it was last moved
(`+0`), the angle (`+4`), the rate (`+8`), the axis (`+0xc`), the pivot (`+0x18`), the node's
matrix as it left (`+0x24`, `IAnimation` slot 4 in frame 2), the node (`+0x64`), the turn byte,
the end, now + 3,000 (`+0x6c`), how far it has moved (`+0x70`) and the velocity (`+0x7c`).

**The update** runs from the controller tick alone (`0x1000c833`, its one caller), every record
from the last:

1. `dt` = now − `+0`, and `+0` = now.
2. Turning, the angle grows by the rate × `dt` (`0x10013243`), and the matrix is the one it left
   with times a turn about the pivot: `M₀ · T(r) · R · T(−r)` (`0x10013298`–`0x10013346`; `M₀ · R`
   for a pivot under `1e-6`), `R` the matrix `g_FastProc`'s `+0x38` makes of (cos, sin × axis) of
   half the angle (`0x100141c0`). Otherwise `M₀` (`0x10013367`).
3. The velocity's z loses the world's gravity × `dt` × `1e-6` (`0x100133a2`, gravity from the
   world's slot 4 at `0x100131d1`), and `+0x70` gains the velocity × `dt` (`0x100133ae`) — the
   velocity first.
4. The matrix's translation gains `+0x70` (`0x100133bb`–`0x100133f5`), and `IAnimation` slot 5
   takes it (`0x100133fe`).
5. **It ends** once its end time has passed (`0x10013494`), or when `IWorld` slot 8
   (`Terrain.dll:0x10025b40`), asked along z in both directions (register 2) from the centre of the
   node's own sphere at its new matrix (interface `0x20` slot 3 with the request at `0x10043918`,
   whose fourth word its initialiser sets to 1, `0x10013ed5`), finds a face whose point stands
   above the sphere's bottom, centre z − r (`0x100134c8`–`0x100134d9`). The query is
   `{0xa, 0, 0, 0, 0, 8}` (`0x10013449`–`0x10013481`): the landscape and the buildings, world flag 8
   shut out — the landscape's `0x20`, on no shipped face, and a building's doorway batches — and
   the nearest face above or below wins (`Terrain.dll:0x10025c3b`). Over a lake the landscape
   answers twice and the sheet is the nearer from above it
   ([10-sky](../../10-sky/evidence/weather.md#lightning), the lightning's query),
   so a part falling into water ends on its sheet.
6. A dead object's death time becomes at least the latest end among the flights still going plus
   its controller's `+92` (`0x100135bb`–`0x10013607`): **a unit is not deleted while a part of it
   is in the air**, nor for its `+92` after the last one ends.

So the push and the spin are measured in the world, the hit's centre and the box's middle being
the world's, and turned about in the node's own frame (`M₀ · T(r) · R`): for a unit facing as its
model does the two agree; for one turned, its part spins about an axis and a pivot turned with it
(*derived*). And **a round's part never flies**: a round's tick (`0x1000cbb0`) calls no flight
update ([What a blast reaches](hits.md#what-a-blast-reaches)).

*Measured on openparkan's engine*: Mission 01's `l_targ` side panel `ASd1` weighs 840 kg, and a
light bullet's 150 from 2 m before it sends it off at 0.0143 m/ms, 14 m/s, along the line, with no
turn; it lands 1.32 s on. **openparkan** offers, launches, flies and ends a part as read, and holds
a dead unit's deletion for its parts in the air; the box's corners are taken in the binary order,
its first and last the slot box's lowest and highest through the pose, which the read assumes and
does not settle (*inferred*). The hero's parts, which openparkan poses afresh each frame, do not
fly.

## When a unit dies

Status: *read*, and *measured*.

**A dead unit is deleted** (*read*). When node 0 or a vital node is destroyed
and the agent is not a building (`0x100110ab`) nor carries `+0x104` bit
`0x10000000`:

- the owner word becomes `0xfffe`;
- the death time `+0x59c` becomes now + **the controller's `+92`**, in ms
  (`+0x4b8`, [13-control](../../13-control/evidence.md#the-frame-is-the-live-objects-parameter-block);
  `0x100110b1`–`0x100110ce`; the clock `+0xe4` counts milliseconds);
- message `0x15` with 7 goes to the object at `+0x34` (`0x100110ee`);
- node 0 takes a hit of minus the unit's total life, and its stage runs
  (`0x10011105`–`0x1001110f`).

That last step is what a **vital** node's death buys: node 0 is taken with it,
and the walk from node 0 then takes everything else. The vital bit is not one of
the `0x1ce` that bar a knock-off, so the vital node itself is offered to the
knock-off like any other destroyed part.

The control tick compares the death time with the clock and, once it has
passed, calls `World3D.dll!KillGameObject` with the object's id
(`0x1000c93f`–`0x1000c977`, `0x1000d080`–`0x1000d0af`). That looks the object
up and deletes it (`World3D.dll:0x100088a0` → `0x100087e0`). Node 0 dying has
already destroyed and hidden every node below it that is not never-hidden, so
**a unit vanishes with its explosions and is removed a moment later**. A
building is only marked, and its never-hidden nodes stay as
[the shell](#the-shell-of-a-building).

**In the shipped files** (*measured*):

- **The controller's `+92`**: 0 on 333 records, then 5000 on 118, 1000 on 42,
  2000 on 22, 3000 on 21, 11000 on 3. On the chassis: 2000 on 20, 5000 on 2,
  3000 and 1000 on one each.
- **Vital** (mesh node flag `0x200`) on **90 nodes of 1845**, on **9 of the 435
  meshes**, in three archives, and it is a coherent 90: every one of them is a
  geometry-bearing segment of an **articulated limb or body chain**.

  | mesh | vital / nodes | which |
  |---|---:|---|
  | `R_H_02` (the hero chassis) | 9 / 10 | the body `B_Dn` and both legs, `LL_Up`…`FL_Dn`; only the empty socket `Base_TL` is not |
  | `R_B_05` (the Transformer) | 12 / 32 | the two leg spines `LUU`…`LDD`, `RUU`…`RDD`; not node 0, the body panels or the foot pads |
  | `R_B_07` (the L-7f monster) | 4 / 11 | the body chain `Mnst1`…`Mnst4`; not the shells or the turbines |
  | `A_L_01`, `A_L_02`, `A_L_04`, `A_L_05` | 13/16, 7/19, 17/27, 17/27 | body, neck, head, tail, legs and wings; not the last segment of a tail or wing |
  | `o_tur_ha_02` (the hero turret) | 8 / 36 | its two arm segments each side and the body `B_Md`, `B_Up`; not a gun pod, the radar, the deflector or an empty pivot |
  | `o_tur_la_06` | 3 / 10 | `LTdu`, `LTdl`, `LTdr` |

  No building carries the bit — 0 of the 273 `fortif.rlb` nodes — and neither
  does any wheeled or tracked chassis. The bit is disjoint from every other one
  the loader reads: 0 of the 90 also carry `0x100`, `0x400` or `0x1`. It is not
  a variant of the unexplained `0x10`, which is broad where this is narrow —
  `0x10` is on **861 of the 1845** nodes and in all nine archives, `0x200` on
  90 in three, and they coincide on 8, each of them the leaf of a flagged chain
  (`0x210`). **What the flag buys**: the hero's 2,881 hit points over ten nodes,
  `a_l_05`'s 130,010 over 27 or the L-7f's 1,050,001 over eleven need not be
  chewed through node by node — shoot any one limb off and the thing is
  finished. *Not established*: why the
  bit falls on these nine models and not on the other walkers, whose legs
  (`R_B_01`, `R_M_01`, `R_L_01`) carry it nowhere.

## The shell of a building

Status: *read*, and *measured*.

A building is not deleted: its death only marks it ([above](#when-a-unit-dies)). What stands afterwards is its
nodes of status 2, which the last stage does not hide
([The stage](#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw)). What becomes of the rest of it, and
what a shell stops doing, is in [life.md](life.md#a-destroyed-building-is-a-shell).

- **Never hidden** (mesh node flag `0x100`) on 56 nodes of 29 meshes, all of them buildings': the
  shells. Counted by the `objects.rlb` record it is 60 nodes on 33 of the 34 `bu_*` ones, for the
  34 name 30 meshes: the three sizes of light tower share `fr_m_tower` and the three of heavy tower
  `fr_b_tower`, with one such node each. The 34th record, `bu_l_mtp`, has none.

## An example: the dummies of Mission 01

Status: *measured*, and *derived*.

**Mission 01's dummies.** Neither has a vital node or a never-hidden node,
and every node names an explosion.

| chassis | node | parent | stages | hit points | explosion | controller `+92` |
|---|---|---|---:|---:|---|---:|
| `r_h_01` (`l_targ.dat`) | 0 `ASbs` | — | 1 | 500 | `explode_aim_S` | 3000 |
| | 1 `ASd1` | 0 | 2 | 800 | `explode_aim_S` | |
| | 2 `ASd2` | 0 | 2 | 800 | `explode_aim_S` | |
| | 3 `ASd3` | 2 | 2 | 600 | `explode_aim_S` | |
| `r_h_03` (`M_targ.dat`) | 0 `ALbs` | — | 1 | 1400 | `explode_aim_L` | 5000 |
| | 1–5 `ALd1`…`ALd5` | 0 | 2 | 1000 each | `explode_aim_L` | |

**So, shooting a dummy** (*derived* from the reads above):

- A part at or below half its life draws its damaged block, with an
  explosion.
- At 0 it is knocked off. It flies, drawn, for three seconds, then explodes
  and is gone.
- `ASd2` reaching its damaged block kills its child `ASd3`: `ASd3` explodes and
  is hidden where it stands, since its parent is not flying.
- `ASd2` destroyed takes `ASd3` along on its flight.
- The base, node 0, reaching 0 hides it and every part still standing, each
  with its explosion. The unit is deleted three seconds later on `l_targ`,
  five on `M_targ`.
