# Evidence: what a model holds

What [meshes.md](../meshes.md) rests on, under the same headings.

## What a model file holds

### MESH — object geometry

An object mesh is **an NRes archive nested inside an archive member**, using
the same numeric-type-as-stream-selector convention as the terrain and the
same per-vertex encodings. All 68 meshes in `static.rlb` carry the same 14
streams:

| Stream | Stride | Indexed by | Contents |
|---|---|---|---|
| 3 | 12 | vertex | position, `float32` x/y/z, **Z up** |
| 4 | 4 | vertex | normal, `int8` x/y/z ÷ 127, plus a padding byte |
| 5 | 4 | vertex | UV, `uint16` over 1024 ([materials](materials.md#texture-coordinates-and-cells)) |
| 6 | 6 | face | triangle, three `uint16` indices — **relative to the batch** |
| 9 | 32 | sub-object | sub-object name |
| 1 | 38 | node | flags, parent, `slot_index[lod * 5 + group]` |
| 7 | 16 | face | face record: flags, edge neighbours, normal, winged-edge link |
| 13 | 20 | batch | draw batch: material, index range, vertex range |
| 17 | 20 | node | building interior path graph ([below](#buildings-carry-an-interior-path-graph)) |
| 10 | — | node | a label a node: `uint32` length, the bytes and a NUL; empty throughout `static.rlb`, a socket's part prefix on units ([38-designs](../../38-designs/evidence.md#sockets-carry-the-part-prefix-they-take)) |
| 2 | 68 | slot | 140-byte header, then triangle and batch ranges |
| 20 | 48 | light | a building's glowing faces as area lights ([below](#stream-20-is-a-buildings-glowing-faces-as-lights)) |
| 8 | 24 | key | pose keys ([below](#node-poses)) |
| 19 | 2 | frame | the frame map: an index into stream 8 for each frame of an animated node ([below](#animation-stream-19-over-stream-8)) |
| 15 | — | — | an auxiliary stream, unresolved |

Streams 4 and 5 use exactly the encodings established for the terrain, which
is a useful independent confirmation of both: the normals come out unit-length
to within 0.013 across all 68 meshes.

### Indices are batch-relative

Stream 6's indices are **relative to the covering batch's `first_vertex`**, the
DirectX `DrawIndexedPrimitive` convention: the real vertex is
`batch.first_vertex + index`.

This is easy to get wrong, and a naive range check does not catch it. Relative
indices are small — the largest on `fr_m_brige` is 243 in a 1458-vertex mesh —
so they *also* look like valid absolute indices, and "every index is inside the
vertex array" passes while the geometry is scrambled.

The decisive test is **vertex reachability**: a correct reading must use every
vertex the file stores. Resolved through the batches, the indices reach
**100% of vertices on all 435 meshes**. Read as absolute they reach 41% on
average and as little as 6% on `fr_l_gener` — a mesh does not store 5461
vertices in order to draw 330 of them. Two further confirmations: every index
is below **its own batch's** `vertex_count` (435/435), and the batch windows
end exactly at the vertex count (`max(first_vertex + vertex_count) == 1458` on
the bridge).

Edge-length statistics, by contrast, *prefer* the wrong answer — the absolute
reading produces tighter triangles because it keeps re-using one small corner
of the vertex array. Plausibility is not verification.

### Winding is consistent, so culling is safe

On **434 of the 435** object meshes, over 95% of triangles wind the same way
as their own vertex normals (median 100%, worst mesh 92.9%); the terrain is at
99.4%. Front-face culling is therefore correct for closed shells. Foliage
still needs two-sided drawing -- a tree is a pair of crossed planes, and half
of each plane faces away.

### The stream 2 header is the model's authored extent

The 140 bytes before the first slot are 35 floats:

```
float32  box corner[8][3]        the model's bounding box, in posed space
float32  sphere centre[3], radius
float32  axis low[3], axis high[3], radius
```

The last seven are a bounding **cylinder**, and its radius is exact: 11.6771
on `R_B_02` is `sqrt(8.791² + 7.687²)`, 28.3412 on `fr_b_brige` is
`sqrt(25.6² + 12.16²)`, 66.927 on `fr_b_bunker` is `47.325 × sqrt(2)`.

**The cylinder stands in the box** (*measured*). On all 435 headers its two
axis points are the middles of two opposite faces of the header's own box, and
its radius is half that face's diagonal. It is about the box's longest side on
163 and its shortest on 272, never the middle one. The game does not keep it:
an agent works its own cylinder out of its parts' boxes joined, always about
the longest side, and that is the bound a unit's record holds
([40-command-mode](../../40-command-mode/evidence.md#r-the-unit-records-0x98)).

The box is the useful part, because **it is stated in posed space**. That
makes it the oracle that decides whether a pose reading is right: with poses
applied the drawn geometry reaches it on 305 of 434 meshes, without them on
237.

### Vegetation is billboards

Rendering the decoded geometry untextured makes rocks look like rocks, but
trees look like sparse skeletons — because that is what they are. `s_tree_33`
is 24 vertices and **12 triangles**: a pair of crossed planes. `s_tree_05` has
ten sub-objects named `lf11_m1o1` through `lf33_m1o1` — leaf clusters. The
foliage is alpha-textured planes, so it needs the texture assignment to read
correctly.

## Pieces, outside and inside

### `o*` and `i*` are external and internal *components*, not two models

`fr_b_bunker` has nodes `o01`…`o04` and `i01`…`i14`, and flag bit 0 splits them
exactly along that naming (1564/1564 sub-objects across six archives).

**A building's tall part is its outside** (*measured*). With each node's vertices put
through its pose, the `o*` nodes top the `i*` nodes on all 21 models that have both:

| mesh | `o*` at LOD 0 | `i*` at LOD 0 |
|---|---|---|
| `fr_l_bunker` | −5.71 .. **16.49** | −16.23 .. 0.05 |
| `fr_l_plant` | 0.00 .. **71.76** | −18.49 .. 15.60 |

The heights have to be posed ones. Read as they stand in the file, before the poses, the
same vertices give −5.71 .. 12.54 against −8.25 .. 44.00 on the bunker, and −32.95 .. 32.95
against −35.74 .. 53.28 on the factory, which puts the tall part inside.

The flag matches `objects.rlb`'s `INTO` / `EXTO` tags, which distinguish a robot's internal
parts (engine, battery, armour) from its external ones (turrets, guns). A part's tag and a
node's flag are two things all the same: the flag is on building models alone, and **an
internal part's own model is never drawn on the robot**
([files](files.md#an-internal-parts-model-is-not-drawn-on-the-robot)).
`ObjectMesh.select()` draws every node by default and takes `interior` only as an optional
filter.

Stream 1 carries one 38-byte header per sub-object. It begins with a `uint16`
of flags, bit 0 set for an interior one, and the `uint16` index of its parent
sub-object, `0xFFFF` for a root; the rest is
[below](#nodes-slots-and-levels-of-detail).

**Flag bit 0 agrees with the `o*` / `i*` naming on all 1564 sub-objects across
six archives.** The parent field gives a hierarchy: on the bunker, the
interiors hang off `o01`, and `o03`, `o04`, `Base_TL` chain off `o02`.

This explains `objects.rlb`'s `INTO` and `EXTO` record tags — interior and
exterior objects — and why only buildings have a path graph.

**But the flag is exactly what a cutaway needs.** 21 of the 435 meshes carry
internal nodes, and the inside is most of the model: **29460 triangles of
interior against 10725 of shell**, with `fr_b_ruin` alone at 2478 against 450.
Hiding the `o*` nodes opens a building up — the bunker turns out to be an
octagonal chamber with corridors running off it — and the cross-check holds:
**all 21 of the meshes with an interior also carry a path graph** to walk it.
The 8 that carry a graph without internal nodes are the four bridges, the small, medium
and great ruins (`fr_l_ruin`, `fr_m_ruin`, `fr_e_ruin`) and the Outpost (`fr_l_angar`), which you cross rather than enter. The large
ruin, `fr_b_ruin`, is one of the 21, with 15 internal nodes; `FR_L_MTP`, the Small Main
Teleport, has neither an inside nor a graph.

So `select(interior=True)` is a cutaway, `select()` is the building, and
`select(interior=False)` is its shell.

## Levels of detail and damage

### Nodes, slots and levels of detail

A node's 38-byte record is:

```
uint16   flags            bit 0 set = interior
uint16   parent           node index, 0xFFFF for a root
uint16   animation map start   into stream 19, 0xFFFF if not animated
uint16   fallback key     index into stream 8
uint16   slot_index[15]   addressed as [variant * 5 + lod], 0xFFFF = none
```

and stream 2 is a **140-byte header followed by 68-byte slots**:

```
uint16   first triangle, triangle count
uint16   first batch, batch count
float32  aabb min[3], aabb max[3]
float32  bounding sphere centre[3], radius
float32  area            what armour is weighed by (28-chassis.md)
float32  volume          the bounding box's; density x this is the node's mass
uint32   x3
```

`140 + 68 * count` accounts for stream 2 exactly on **all 434 meshes**.

The 15 slot indices are **three blocks of five**, and each block is one
variant: within a block the first four triangle counts fall monotonically on
**1157 of 1161** chains, and only 869 once the fifth slot is counted, so the
fifth is not a level. `s_stn_0_01` is the clearest case — one node, three
slots of 58, 22 and 14 triangles, which is a level ladder and not three parts.

So **one node draws one slot**: `slot_index[variant * 5 + lod]`. Reading the
five as parallel groups draws four levels of detail on top of one another,
which is what makes a model look like scrambled geometry — not the `i*` nodes.
Across the placed missions it inflated the drawn geometry from 229k triangles
to 381k.

Two things pin the reading down beyond the monotonicity:

- level 0 of variant 0 alone reproduces the authored bounding box **exactly on
  302 of 434 meshes**, against 231 when all five slots are drawn together;
- 28 nodes carry only the fifth slot of their block. No node lacks geometry
  in variant 0 but has some in a later variant.

### Every level is a simplification in place

The ladder is real by triangle count — **137445, 34843, 14033 and 5039**
across the four levels, over 434, 283, 282 and 197 meshes — and then slot 4
goes back *up* to 13763 over only 103, which is the other half of the argument
that the fifth is not a level.

The coarse levels sit exactly where level 0 sits. Posed, each level's centre
is within a median **0.000 to 0.011** of the model's size of level 0's, and
its extent within **0.001 to 0.037**. Against the model's own authored box:
level 0 fits on 434 of 434, level 1 on 257 of 283, level 2 on 232 of 282,
level 3 on 134 of 197 and slot 4 on 101 of 103. The stragglers are trees and
stones, where a simplification legitimately changes the silhouette.

`posed_positions` poses **every** slot, not one level's alone: a level read in raw
node-local space looks as though it lived in a different frame. Posing them all is
unambiguous: **no vertex of any of the 435 meshes is reached by two slots whose nodes pose it
differently**, so there is never a choice to get wrong.

Each slot also states its own axis-aligned box, and that is what pins the
decode down: a slot's declared box matches the vertices decoded for it exactly
on **1451, 1011, 952, 535 and 288 slots** — every slot of every level, with
the box stated in node-local space.

### The later blocks are damage states

Counted over the 435 models, 1479 nodes fill block 0, **135 fill block 1 and 15 fill
block 2**, and no node ever fills a later block without the earlier ones. They are
concentrated where you would expect: 112 of the 135 are in `fortif.rlb`, the
buildings, 9 in `static.rlb`, 8 in `bases.rlb` and 6 in `parts.rlb`.

Counted over the records of `objects.rlb` instead, each with its own `.ndp` table, the
135 are **145**: five of the nodes are on three models that three records share, one tree
(`s_tree_41` to `43`) and the two towers.

A later block is the same part with pieces gone. `s_tree_0_04`'s crown drops
from 212 triangles topping out at z 22.12 to 104 at 10.39. `fr_b_bunker`'s
`o01` goes 396 → 282 and 10.59 → 7.22. Where a third block exists the sequence
continues: `fr_l_gener`'s four pylons run 88 / 66 / 14 triangles at z 22.70 /
9.31 / **−16.88**, the last sunk below the ground. The first damaged level 0 has fewer
triangles than the whole one on 90 of the 135 nodes, as many on 23 and more on 22.

**The damage is in the materials too.** Only 27 of the 135 nodes wear the same materials
whole and damaged. On the other 108 some change, and what comes in is mostly a few
shared ones: `B_S0A2` on 79 nodes, `B_RL_21` on 54 and `B_RL_20` on 45.

The `.ndp` damage table settles which direction the sequence runs. **Every one
of the 145 records' nodes that carry a second block names an explosion**, and the
names are not ambiguous: `s_tree_0_04`'s tree node has 3000 durability and
`static.rlb/explode_tree.exp`; `s_tree_0_06`'s three leaf nodes have 1000 and
`explode_leaf.exp`. A tree is not built, so this is destruction, not
construction.

The geometry is authored separately rather than derived: a later block's
vertices are wholly disjoint from block 0's on all 135, never a subset. A
renderer that draws intact scenery wants block 0 and nothing else, which is
what `slots_for_lod` takes by default; nothing is missing from the picture.

**Which block a damaged node draws** (*read*). The mesh draw picks
`slot_index[stage × 5 + level]`, the stage being the value the node's life
system handed the mesh (`AniMesh.dll:0x100124d0` with variant −1). The life
system counts a node's stages as its blocks in a row with a level-0 slot
(`0x10005840`, *measured*: 1 on 1598 nodes, 2 on 130, 3 on 15, none on 597)
and hands the mesh its stage held below that count. At its last stage, a
life of 0, the node is hidden from the draw unless its flags word carries
`0x100`, which only the 60 shell nodes of the `bu_*` building records do. See
[26-damage](../../26-damage/evidence/wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw).

## The cockpit

### Flag bit 5 marks the cockpit, which only the unit's own view draws

28 nodes across the shipped archives carry flag bit `0x0020`, and **every one
of them is named `CP_m1o1` (19) or `BTCP_m1o1` (9)**. Nothing else carries the
bit. Six further `CP_m1o1` nodes do not, and all six are empty — the bit goes
on the ones that have geometry. All 28 are in `turrets.rlb`.

They are the **cockpit**: the
geometry a unit's first-person view sees of the unit it sits in, and nobody
else sees at all — see [the fifth slot](#the-fifth-slot-is-what-the-units-own-view-draws).
The turret's `CameraCenter` control point sits on one on **54 of the 54**
turret records whose mesh has one (*measured*).

Drawn in a survey, a cockpit is a crude oversized box around the part it
belongs to, and it is conspicuous. On `o_bnt_la_01` the model's real geometry tops out at
z = 1.60, exactly the top of the authored box; its `CP_m1o1` reaches 3.55 —
more than twice the building's height, wrapped around it as a translucent
slab. On the twelve worst meshes the model's *bottom* matches the box's bottom
to 0.00 and only the top overshoots, which is the signature of one extra node
rather than a wrong pose.

The box settles it. Level 0 with poses applied fits inside the extent the file
itself states on **434 of 434** models once these nodes are skipped, against
**422** while they are drawn — and on the animated meshes alone, 157 of 157
against 145. The twelve are also exactly the models that no choice of animation
frame brings inside the box.

`ObjectMesh.select()` and the viewer both skip them, as a third-person view
of the game does. 18402 triangles.

### The fifth slot is what the unit's own view draws

Those 28 nodes are **exactly the 28 flagged `0x20`** — every one named `CP_*`
or `BTCP_*` — so a cockpit keeps its geometry in the fifth slot and nowhere
else. On the 288 ordinary nodes that carry both a level 0 and a fifth slot,
the fifth is **always a separate slot**, never one of the node's levels reused:
a same-sized copy of level 0 on 141, a coarser shape on 137 (closest to level
1 on 83 of those), and finer on 10 (*measured*). The meshes that carry fifth
slots are 54 guns, 28 turrets, 11 chassis, 5 parts and 5 buildings.

**What reads it** — *read*:

- **The view registers.** A turret's camera component creates the unit's
  first-person view (`Control.dll:0x100238b0`, `World3D.dll!CreateObject` type
  5) and hands that view to the unit's mesh through IAnimation slot 33
  (`0x1002399a`), a list at mesh `+0x1c8`; it takes it back through slot 35
  when the view goes (`0x100239cd`, and the component's destructor
  `0x1002349a`). The component's mesh is the whole unit's: the control system
  asks its aggregate for IAnimation (`Control.dll:0x1000791d`) and hands that
  to every component (`0x100079e2`).
- **The mesh asks.** Drawing, the mesh asks slot 34 whether the view drawing it
  is in that list (`AniMesh.dll:0x10014bdb`). If it is, the level is **4**
  (`0x10014be5`) instead of the one `CShade` picks by distance.
- **Every node draws slot `variant × 5 + 4`** (`0x100124d0`, no fallback), so a
  node with no fifth slot is **not drawn at all** in that view. A node flagged
  `0x20` is handed to `CShade`'s mesh draw with mode 2 and any other with mode
  1 (`0x10014e9a`), which that draw files under layers 10 and 9 where an
  ordinary surface gets 0, or 5 when see-through (`Terrain.dll:0x1004553b`),
  and in place of `CShade::SetClipStateForJoint` the mesh calls `CShade` slot
  15 with 1 (`0x10014f85`). What those layers are, and what slot 15 does, is
  [below](#a-layer-is-a-pass-and-the-cockpits-two-are-a-frustum-of-their-own).
- The per-part draw behind the mesh's interface `0x20` slot 6
  (`AniMesh.dll:0x100101d0`) takes the level as an argument and applies the
  same two modes at level 4 (mode 0 for an agent of kind 3).

So from inside, a unit is its fifth slots: the cockpit shell, and whatever of
the hull and guns the artist gave a fifth slot to be seen from there. A round's
hit test takes level 0 (`AniMesh.dll:0x10010c33` → `0x100124d0`), never this,
so a cockpit is never struck
([The hit test](../../26-damage/evidence/hits.md#the-hit-test)).

In this library level 0 falls back to the fifth slot. The only nodes that
happens to are cockpits, which a survey does not draw. `ObjectMesh.select` and the viewer skip them; `Subobject.cockpit_slot` names
the slot.

### A layer is a pass, and the cockpit's two are a frustum of their own

Status: *read*.

A draw item is filed by a **group** and a **layer**, and the layer is the index
of the pass it joins inside that group's pass list
([10-sky](../../10-sky/evidence/dome.md#a-pass-carries-its-own-near-plane-far-plane-and-depth-range)). The mesh draw picks both together
(`0x1004552a`–`0x100455bc`): mode bit 0 gives group 1, layer 9; mode bit 1
group 1, layer 10; and otherwise the see-through test gives group 1, layer 5 or
group 0, layer 0. Every pass overrides the camera's near plane, far plane and
viewport z range for its own length, so what the four choices mean is:

| what | group | layer | near | far | viewport z |
|---|---:|---:|---:|---:|---|
| an ordinary opaque surface | 0 | 0 | 0.5 | 700 | 0.1 – 0.99 |
| a see-through one | 1 | 5 | 0.5 | 700 | 0.1 – 0.99 |
| a fifth slot, ordinary node | 1 | 9 | **0.05** | **10** | **0.0 – 0.1** |
| a fifth slot, the cockpit | 1 | 10 | **0.05** | **10** | **0.0 – 0.1** |

So the fifth slots are **not** drawn with the scene. They get a near frustum of
their own — 0.05 to 10 units, against the world's 0.5 to 700 — mapped to the
front tenth of the depth buffer, while the world owns 0.1 to 0.99 and the sky
is pinned at 1.0. A cockpit shell closer to the eye than the world's own 0.5
near plane is neither clipped by it nor ever occluded by anything in the
world, and the two first-person layers depth-test against each other alone.
Group 1 runs after group 0, so they are drawn over the finished scene.

**`CShade` slot 15 is a one-byte setter** (`0x100437a0`, `ret 8`; the vtable
`0x1009b17c` is installed at `0x10041f94`): it writes its argument into
`CShade+0xca8`. The mesh draw reads that byte at `0x100455fe` and, **when it is
zero**, sets bit 0 of the draw item's flag word (`0x10045608`). So
`AniMesh`'s "slot 15 with 1" is exactly *clear bit 0 on this draw*, and it
stands in for `CShade::SetClipStateForJoint` (slot 14, `0x10043680`), which the
ordinary path calls to hand the joint's clip planes to the material manager.
What bit 0 then does is **not established**: the item renderer masks it off
again before passing the flags to the device (`and edx, 0xfffffffe`,
`0x1003056a`), an item copied for another draw has it cleared with bit `0x400`
(`0x1002c6ce`), and no test of it was found — against the control that the
neighbouring bits do turn up at once, bit 3 at `0x10030043`, bit 4 at
`0x1002fe3d` and bit `0x400` at `0x1003ecb9`.

## Animation

### Node poses

Stream 8 is an array of 24-byte keys:

```
float32  translation[3]
float32  time, in frames
int16    rotation[4]      w, x, y, z over 32767
```

**34038 of the 34049 keys the game ships are unit quaternions** to within
0.1%. Of the other eleven nine are all zero and two are neither, and each is
read as the matrix the game builds from it turns, which normalises nothing:
the identity for ten of them, and a turn of 116.57° for the last, with a
stretch the reader leaves out
([10-sky](../../10-sky/evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).
The game is left-handed — Z up, DirectX — so the matrix it
builds from a quaternion is the transpose of the right-handed one, and the
same four numbers denote the **conjugate** rotation here. Reading them
straight through instead costs a factor of ten in the box error (median 1.48%
of the model diagonal against 0.10%).

A node's pose composes down the parent chain: the parent's rotation turns the
child's translation, translations sum, rotations multiply. `fr_l_gener`'s four
corner pylons sit at (±20.74, ±20.74, 22.58) once composed, and on top of each
other without it.

Stream 19 is the **frame map**: `link_count` entries per animated node, each an
index into stream 8, starting at the node's `anim_start`. The runs are laid out
node-major — consecutive animated nodes' `anim_start` differ by exactly
`link_count` — so frame *f* of a node is `anim_start + f`. A node's
`fallback_key` is the **last** frame of its own run — true on all 817 animated
nodes — so using it as a rest pose leaves a turret swung round to wherever its
animation ended.

Frame 0 of the run is the rest pose, and once the
[cockpit nodes](#flag-bit-5-marks-the-cockpit-which-only-the-units-own-view-draws)
are skipped it puts **157 of 157** animated meshes inside their own authored
box. So does the fallback key, and so does every other frame: the box does not
discriminate between frames, because an animation stays inside it. What the
box does discriminate is whether the cockpits are drawn — 145 of 157 with
them.

### Animation: stream 19 over stream 8

**157 of the 435 meshes carry one.** Stream 8 is the pose keys and stream 19
the frame map: `frame_count` indices per animated node, laid out consecutively
from that node's `anim_start`, one entry per frame. `frame_count` is the
archive entry's own second count.

Three things make it playable, and each is checked over every animated mesh:

- **It is rigid, one node to a vertex.** Every one of the 296379 vertices those
  meshes hold is reached by exactly one node, so a bone per node at a single
  weight plays the whole thing and there is nothing to blend.
  (`ObjectMesh.node_of_vertex`.)
- **A key's `time` is the frame at which its run first names it** — on all
  **33020** keys. The map repeats a key to hold it, so the times are what a
  player interpolates between rather than a per-frame table to step through.
  A turret's nine frames are six keys with holds in between; stepping them
  jumps 90° at a time.
- **An animated node's rest pose is its own first frame**, on all 817 of them.
  That is what lets a bind pose be taken from the rest pose and the animation
  begin exactly on it.

The rigs read as rigs. `R_H_02`'s ten nodes are `B_Dn` (the body) with
`LL_Up`, `LL_Dn`, `FL_Up`, `FL_Dn` down one leg and `LR_*`, `FR_*` down the
other, and **only the body's key translates** — every limb bone's translation
is the same in all 124 frames, which is what a jointed skeleton looks like.
Nine of the 34 rigs move their root more than a unit; `R_H_02`'s lunges 5.7
forward and comes back to zero, so the loop closes. A few of the creatures'
do not. None of that travel is drawn: the engine clears a root's translation
([below](#how-the-engine-plays-it)), and the controller moves the body
by the same distance instead.

### How the engine plays it

Status: *read*.

`AniMesh.dll` poses a node at a fractional frame f (`0x10012880`):

- **The key** is the run's entry at round(f − 0.5).
- **Past the run**, on a node that is not animated, or where the entry is at
  or beyond the node's fallback key, the **fallback key alone** is the pose
  (`0x10012ba2`), with no interpolation at all. That branch matters: the
  fallback key is the last key of the node's *own* run, so the key after it in
  stream 8 belongs to the next node, and interpolating on into it sends the
  node anywhere. A controller's channel reaches those frames often — the frame
  map repeats the last key to hold it, and the channel's frame range runs to
  the end of that hold on 27 of the 32 building models any mission places.
- **Between keys** it takes that key or the next one in stream 8 when f equals
  its time. Otherwise it interpolates between them by time: a lerp of the
  translation and a slerp of the rotation. The key is below the fallback key
  here, so the next one is still the node's own.

A controller hands the mesh **two frames and a weight**:

- **The frames:** frame A and frame B, each a lerp across its state's pair.
- **The weight** w (`0x10012560`): frame A alone at w = 0 or when B is
  negative, frame B alone at w = 1 or when A is negative, and a slerp and lerp
  between the two otherwise, the short way round.

**The root turns but does not travel** (*read*). The pose walk
(`0x10008b30`) poses each node into a 4×4 whose column 3 is the translation:
`0x10012560` stores the key's translation there (`0x1000b8e0`, column 3), and
`0x1000b600` reads a column back the same way, as elements 3, 7 and 11.

- **The root.** For the first node, when it has no parent, the walk zeroes
  elements 3, 7 and 11 (`0x10008d88`) before it copies the matrix to the
  node's model matrix at `+0x60`. The rotation stays.
- **Every other node.** Its model matrix is its parent's times its own
  (`0x10009002`).
- **The world.** A node's world matrix at `+0x20` is the object's placement
  (`+0x164`) times its model matrix (`0x100090a2`).
- **Handing it out.** IAnimation slot 4 (`0x10005320`) runs the walk, then
  hands out the model matrix for mode 0, the world matrix for mode 2 and the
  identity for mode 1.

So a machine's body node sways in the picture but never carries it forward:
its travel is the stride the controller moves the body by
([24-motion](../../24-motion/evidence/states.md#playing-a-state)). Everything
hung below the root turns with it, a mounted turret and its camera included
([30-turrets](../../30-turrets/evidence.md#the-eye-holds-the-heading-while-the-body-turns-under-it)).

**A mounted part's nodes play the body's frames** (*read* 2026-12-23). The attach merges
a part's mesh into the unit's, all of it but node 0 (`0x1000a719`, `0x1000a7dd`), so there is
one walk over one list of nodes. It gives each node the frames A and B and the weight the
body's state plays, unless the node's `+0x112` says it has a segment of its own
(`0x10008cdd`–`0x10008d1d`). So **a turret's node that no channel names plays whatever its own
mesh holds at the body's frame**, and a mesh made for one body is keyed to that body's states.
*Measured* over the install, two turrets have such a node that ever leaves its rest:

- **the Transformer's, `o_tur_ba_09`**, the one turret mesh of 102 frames, on the one chassis
  of 102, `r_b_05`: its two arms, `RTSup` to `RTSdd` and `LTSup` to `LTSdd`. Standing, state 0
  holds frame 2, where the arms are straight up and carry the two rocket launchers over the
  hull. *Seen* in "Let's Play - Parkan: Iron Strategy, Part 9 "Dead City"" (jCwaTHDE8RM, 1:09 to
  1:12.5) and Part 8 (Q5lESz4E-dw, 6:49 to 6:53);
- **the hero's, `o_tur_ha_02`**: his torso `B_Md` and `B_Up`, his four gun mounts and his
  `Eye` ([30-turrets](../../30-turrets/evidence.md#the-eye-holds-the-heading-while-the-body-turns-under-it)).

Two guns have one as well, `o_gun_la_11` and `o_gun_ma_16`, a node `BGmn` turned up to 80°,
which openparkan leaves at rest.

**A node can have its own segment.**

- **Where it comes from:** a controller channel gives its node one
  (`0x10005500` bit 3).
- **What it holds:** frames A = −1 and B = the channel's first and last, at
  weight 1.
- **How it plays:** the node plays first + v × (last − first) for the
  channel's value v, whatever state the body is in
  ([13-control](../../13-control/)).

`ObjectMesh.track(node)` returns the key per frame; `animated` says whether
there is anything to play.

## Size, and standing on the ground

### The ground datum: a model's own z = 0

A mission places an object by putting model **z = 0** at the placement height,
and that is all there is to it — no offset. Measured across the 864 placed
objects in the shipped missions, against the terrain height under each:

| kind | origin − terrain | lowest exterior vertex − terrain |
|---|---|---|
| building | **+0.03** | −0.68 |
| unit | +1.56 | **−0.00** |

A building's origin lands on the ground; a unit's mission z is set so its
wheels or feet do. Both are the same rule seen from two ends, and both are
tight: 75% of units put their lowest vertex within one unit of the terrain,
and the median unit is **0.03** off it.

Vegetation and rock are the two kinds this fits least well, for reasons the
data itself gives — see [Local origins](files.md#local-origins). More than half
of their placements are scaled, and z = 0 lands on the placement height only
after the scale is applied.

The terrain height is the fine level's alone, which is what `height_at` samples.
Against it, **100** of the 167 buildings are within two units of the ground, and
**223** of the 296 units within one.

This only reads that way **once node poses are applied**. Without them a
building's parts pile up on their own origins, its geometry comes out roughly
symmetric about z = 0, and it looks half-buried. Resting a model on `-min(z)` is
no way round that: it lifts `fr_b_bunker` 23 units into the air.

Buildings whose exterior does go below z = 0 are the ones that should: bunkers
and towers are dug in, and a bridge spans a canyon. The ones that do not are
exactly the ones you would expect — `fr_b_plant` −0.00, `fr_b_store` 0.00,
`fr_l_angar` −0.00, and the turrets in `turrets.rlb` at +0.08.

### Units are authored at the same scale as everything else

Posed, `r_h_02` spans 1.5 units
vertically, `R_B_02` is 17.6 × 15.4 × 3.9, and `R_B_08` is 29.7 units tall,
against buildings of 40 to 215. (Unposed, `r_h_02` fits in a 0.7 × 0.8 × 1.26
box.) The placement statistics above settle it
independently — if units were twenty times too small their bases would not
land on the terrain at all.

## What a face says about itself

### Stream 7 is the per-face record

**One 16-byte record per triangle
on all 435 meshes**, 241887 in all, and it is the object mesh's version of the
terrain's face record:

```
+0   uint16   flags
+2   uint16   neighbour across edge 0   (0xFFFF = none)
+4   uint16   neighbour across edge 1
+6   uint16   neighbour across edge 2
+8   int16    normal x, over 32767
+10  int16    normal y
+12  int16    normal z
+14  uint16   the winged-edge link in its low six bits
```

**The normal is exact.** Read as `int16` over 32767 it is unit length on all
241887 faces and points the same way as the cross product of the triangle on
241879 — the same encoding, to the constant, that the terrain's fields 10 to
12 use.

**The adjacency is exact too**, and it is checked the strong way rather than
by mutuality: of the 674206 in-range neighbours, **674200 share two vertex
positions** with the face that names them. Six do not, all in `s_stn_0_13`,
and 362 share all three, which is a pair of coincident triangles. 51455 of the
725661 slots are `0xFFFF`, the open edges of the model.

**The last word is the winged-edge link**, exactly as the terrain's field 13
is ([03-terrain](../../03-terrain/evidence/file.md#field-13-is-the-winged-edge-link)): three
2-bit codes, edge *e* at `(word >> 2e) & 3`, each the index of the matching
edge back in the neighbour, 3 where there is none. Here it is checked by
geometry rather than mutuality — the code names the neighbour's edge with the
same two vertex positions on **674206 of 674206** in-range neighbours, and
reads 3 on all **51455** open edges (*measured*). 240500 faces hold nothing
above the six bits; the other 1387 do, and the extra bits recur at the same
record positions across unrelated models — faces 120, 123 and 124 of a node's
run on most trees carry `0x28c0`, `0x8800` and `0x4dc0` above their link —
which is what an exporter's uncleared buffer looks like (*guess*).
`ObjectMesh.edge_twin` reads it.

**The flags word** takes six values — 0 on 233714 faces, then 2, 4, 16, 32 and
34 (*measured*):

| flag | faces | where |
|---|---|---|
| `0x02` | 6166 | **the walkable surfaces of the buildings you walk through**: on exactly the 29 `fortif.rlb` meshes with a path graph and nowhere else |
| `0x04` | 1355 | foliage (`TF2`, 707) and see-through glass and teleports in buildings; 1033 name a see-through material |
| `0x10` | 384 | **the broad faces of door leaves**, on 20 `fortif.rlb` buildings; 320 of them `R_NP13` |
| `0x20` | 274 | building glass (`B_COMP_3G`, 234) and the bridge's additive `B_A_BRIGE` |

A round passes through faces flagged 4 or 32 and strikes 2 and 16 — *read*,
`Control.dll:0x1001d9fa` ([26-damage](../../26-damage/evidence/hits.md#the-hit-test)).
The collision push-out drops faces flagged 2 unless the mover's collision flags
carry 8, and its door test takes 16 — *read*,
`Control.dll:0x1001dbce`, `AniMesh.dll:0x1000dbba`
([24-motion](../../24-motion/evidence/collision.md)). So a floor does
not push a walker standing on it. The collision's triangle mask is 4 where a
round's is `0x24`, so a face flagged `0x20` is a wall to a mover that is paired
with it. The energy bridge's join cap carries the bit and is crossed all the
same, since a mover on one half is never paired with the other
([24-motion](../../24-motion/evidence/ground.md#the-cap-where-two-halves-meet)).

**Flag 2 is a walkable surface, and a chosen one** (*measured*). All 6166 faces
lie in a **level-0** slot — 4562 in the first variant's, 1480 in the second's,
124 in the third's — and nowhere else. Posed into model space the normal's z is
above the engine's own cos-80° ground threshold `0.173648` on **6100 of 6166**,
of which 4258 are within 10° of level; 66 lie at or below zero. So it covers
**ramps and stairs**, not just flat floor. 3306 sit on exterior nodes and 2860
on interior ones, and the meshes that carry most are `fr_b_plant` (453),
`fr_m_plant` (443), `fr_l_plant` (423) and `fr_l_bunker` (398). And it is a
**subset somebody chose**: against the 4562 flagged faces of the first variant's
level-0 slot, **1802 more faces of that same slot** point within 10° of up and
carry nothing at all.

**Flag 16 is the leaf's face, not the leaf** (*measured*); the door test that asks
for it is in [24-motion](../../24-motion/evidence/buildings.md#a-shot-opens-a-door).
All 384 are vertical once posed (|normal z| < 0.1, 384 of 384).
They sit on 52 nodes, **every one interior**, 50 of them animated; the two that
are not are `fr_l_gener`'s `i20_m1o1` and `i30_m1o1` — the same generator
docs/24 names as the one mesh whose flagged triangles sit on other nodes
than its doors. Each mesh takes them from a single wear entry: `R_NP13` on 18
meshes (320 faces), `B_GEN_05` on `fr_b_ruin` (40) and `B_MTP_01` on
`fr_l_gener` (24). Grouped by shared vertices they are back-to-back pairs of
thin planar slabs with opposite normals — `fr_m_tower`'s at y = ∓0.72, each
7.66 × 6.34; `fr_b_store`'s at x = −0.60 and +0.61. Within a door node's level-0
slot only **the two broad sides** are flagged — 8 triangles of 20 on 34 of the
52 nodes, 4 of 12 on twelve small ones, 10 of 16 on four and 12 of 36 on two —
never the slab's rim.

## Who asks about faces

### What reads the flags

**What reads the per-face flags** — *read*. Three places in the install, all in
`AniMesh.dll`: the triangle visitor `0x10008120`, which loads the flags word and
tests it against its filter's last two words, a required and an excluded mask
at `+0x18` and `+0x1c` (`0x1000824a`, `0x10008255`); the push-out's test of a
gathered face's `+0x44` against the same two words (`0x1000dbfb`,
`0x1000dc0e`); and the door test's required `0x10` (`0x1000dbba`). The visitor
tests its filter's `+4` and `+8` against the
**node's** word, the first of its 38-byte record (`0x1000814b`–`0x10008169`),
and `+0x10` and `+0x14` against the batch's flags (`0x100081fa`), as
[26-damage](../../26-damage/evidence/hits.md#the-query-record-and-what-a-round-excludes)
lays the record out. The visitor has exactly two callers, `0x100106a4` and
`0x10010c91`, one in each of two methods of `IJointMesh`, interface `0x20`: slot 7
(`0x10010550`), whether a point is inside a node's mesh, by the count of faces a line from
it crosses; and slot 10 (`0x10010a50`), a segment against one node, which the hit test runs
node by node. Each comes with a visitor of its own (`0x100106d0` and `0x10010dc0`,
[26-damage](../../26-damage/evidence/hits.md#what-a-hidden-node-is-left-out-of)). It is **not
exported** — `AniMesh.dll` exports `LoadAgent` and `LoadAniMesh` and nothing
else. (Control: the same direct-call and whole-section dword scan does find the
data references for `0x1000ce90`, `0x1000dfe0`, `0x100106d0` and `0x10010dc0` as
single vtable entries, so it finds pointers where there are any.)

Two narrowings follow. **The walk-face query does not read flag 2**: the face
tests docs/24 already reads (interface `0x25` slot 2, interface `0x18` slot 7 —
`0x1000d0ef`, `0x10013fe0`, `0x10015ca0`) pick a face by its plane and its height with **no
triangle-flag test at all**, so the flagged floors
are chosen for the collision **push-out**, not for the ground search. The limit on
the slope, `0.173648`, at `AniMesh.dll:0x1002096c`, has one reader,
`0x1000d0ef`, in the first of the two; slot 7 takes a face however steep and passes
over only one that stands along the axis it looks down (`0x10015d77`). And the
six-word filter constructor `Control.dll:0x10013f60` has four call sites —
`0x10013481`, `0x1001db67`, `0x1001dbb8`, `0x1001dc03` — the last three the
collision pair query's, the first writing 0 into both triangle masks.

Nothing **outside `Control.dll`** hands a face query a mask
carrying 2 or 16. The round's filter is built inline rather than through the
constructor, so enumerating the constructor's callers is not a complete
enumeration of filters; the one that is
([below](#who-fills-a-face-querys-filter)) finds flag 2 in one filter in
the install and flag 16 in one, both the push-out's.

### Who fills a face query's filter

Status: *read*.

**34 filters are filled in the install, in seven modules, and 32 of them carry
neither flag.** The listing's own count is 31; the three it does not see are
[below](#the-filters-the-first-enumeration-could-not-see).
`analysis/filters.py` follows `esp` through every function
(depth zero at every `ret` on 16064 of 17079) so that a store names the same
stack slot wherever it is made, and lists every call at a face-query slot with
the eight words of the block it is handed.

**The slots** are what its `closure` reaches from the three readers, through
the tables in `AniMesh.dll` and `Terrain.dll` that hold them:

| slot | whose | the filter is |
|---|---|---|
| interface `0x18` slot 6 | the mesh's (`AniMesh.dll:0x10013ef0`), the building's (`Terrain.dll:0x1005a6c0`, table `0x1009b4ec`), the landscape's `GetFirstIntersectedFace` (`0x100205c0`, table `0x1009a3f8`), and one in `iron3d.dll` that hands it on (`0x10070bd0`, table `0x100e6458`) | pushed argument 2 of 3 |
| slot 7 | the world's segment query (`Terrain.dll:0x10024fd0`, table `0x1009a630`, which walks every object's slot 6 from `0x100250c0`); on a mesh, the walk-face query | 2 of 3 |
| slot 8 | the world's (`0x10025b40`), the building's (`0x10056b10`) | 2 of 3 |
| slot 10 | a segment through one node, interface `0x20` (`AniMesh.dll:0x10010a50`); the world's ground query (`Terrain.dll:0x10026b20`) | 3 of 4 |
| slot 12 | the world's (`0x10025540`, walking from `0x10025630`) | 2 of 5 |
| interface `0x25` slot 3 | the push-out (`AniMesh.dll:0x1000d410`) | 3 and 4 of 5 |

The install makes 3581 indirect calls at those six offsets. **34** pass a
block filled as a filter is, and one more reaches the visitor directly
(`AniMesh.dll:0x100106a4`). Six pass a **copy** of the caller's own filter:
the mesh's slot 6 to each node with `+0xc` set to 1 (`0x10013fa8`), the
building's to its parts (`Terrain.dll:0x1005ae9f`, `0x1005af13`, `0x1005b1bd`)
and the landscape's slot 7 (`0x10021a09`, `0x10021aa0`), both with the batch
mask narrowed and the triangle words as they came. Two more are the
landscape's own translating wrappers (`0x1001e280`, `0x1001e400`, slots 11 and
5 of table `0x1009a3c4`), of which the first has
one caller and the second none
([below](#the-filters-the-first-enumeration-could-not-see)).

**The filters**, by the triangle words they carry:

| required, excluded | filters | who |
|---|---|---|
| 0, `0x24` | 2 | the round (`Control.dll:0x1001d9d0`, eight stores inline, handed on at `0x1001da6b`); the outer camera's line (`iron3d.dll:0x100384d0`, at `0x10038699`) |
| 0, 4 | 1 | the collision pair's segment (`Control.dll:0x1001daf0`, at `0x1001dd24`, and the push-out's third argument at `0x1001e007`) |
| 0, 4 and **2** unless the mover's flags carry 8 | 1 | the pair's face filter, the push-out's fourth argument (`0x1001dbce`, `0x1001e007`) |
| **`0x10`**, the caller's | 1 | the door test, inside the push-out: a copy of that fourth argument (`AniMesh.dll:0x1000dba2`) with `0x10` required (`0x1000dbba`) |
| 0, 8 | 3 | the walker's ground queries into the world's slot 10 (`Control.dll:0x100195a0`; the ground contact `0x1001a450`, twice) |
| 0, 0 | 26 | everything else |

- **0, 8 excludes nothing on a mesh.** 8 is a landscape surface class there
  ([26-damage](../../26-damage/evidence/hits.md#the-query-record-and-what-a-round-excludes));
  as a triangle flag it is on 0 of 241887 faces.
- **The 26 that carry nothing** are every sight and every placement:
  - `Control.dll`: the pair's small-face query (`0x1001de0b`), the guns' sight
    (`0x1002a610`), the ground contact's query into slot 8 (`0x1001aa8e`) and
    `0x10013180`;
  - `iron3d.dll`: the builder's cursor (`0x10035e40`), `0x10063350` and
    `0x100a14d0`;
  - `Behavior.dll`: the fight module (`0x10023ff0`), `MakeGoCommand`
    (`0x10027580`), `0x100146b0` (two) and `0x1001d440`;
  - `ArealMap.dll`: `0x1000e7a0`, `0x10011b70` (two), `0x10015290` and
    `0x10021490`;
  - `Effect.dll`: an effect's view test (`0x10007d10`);
  - `Terrain.dll`: `CheckMaxBasementAngle` (`0x10014c60`), the strike
    (`0x10071d70`), a **static** filter at `0x100a6038`, filled by its
    initialiser (`0x10040e90`) and handed on at `0x1004669c`, and the three
    [below](#the-filters-the-first-enumeration-could-not-see): the sun's ray, the
    four rays of `CShade::EndDraw`, and the face under a building's corner;
  - `AniMesh.dll`: `0x1000b050`, and interface `0x20` slot 7 (`0x10010550`).
- So **a sight ray strikes glass and leaves**, flags 4 and `0x20`, which a
  round passes; and no query but the push-out's can tell a floor or a door's
  leaf from any other face.
- **How they are built.** 15 are stored word by word, the round's among them.
  16 go through one of three small constructors, which every module carries
  its own copy of: three by the eight-word one, seven by the six-word one and
  two stores, five by the four-word one and four stores, and the door test's by
  a copy and two. The constructors are not a list of filters either way: the
  four-word one's third caller in `Control.dll` (`0x10015a6b`) builds a
  quaternion.

**The controls** are the round's inline filter and the collision pair's three,
all of which the listing gives. **What it cannot see** is a filter filled off
the stack and passed as a loaded pointer. One static is passed by its address
and found (above); of the other 159 arguments at those slots that are not on
the stack, 138 are static addresses in six of `Behavior.dll`'s setting readers
(two looked at: the names `Patrol_Place_SpeedPercent` and `Type`), one is a
field of a resource entry (`AniMesh.dll:0x10003936`), and 20 are values loaded
from a field, **none of which is a filter**
([below](#the-filters-the-first-enumeration-could-not-see)). A sweep for the fill
itself — whole dwords stored at k + `0x10` to k + `0x1c` off one base that is not the
stack, with a constant carrying 2 or 16 in a triangle word — does not
discriminate ([09-method.md](../../09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them)).

### The filters the first enumeration could not see

Status: *read*.

**What separates a query from the rest of its slot's calls is how it takes its object.**
A face query takes it in `ecx`; `analysis/filters.py receivers` sorts every call at the six
offsets by that, and a call through `[ecx + k]`, or one that pushes last the pointer it read
its table out of, gives its slot an object on the stack and hands the query's second pushed
word to something that is not a filter. The control is the blocks and copies the listing
already had: of the 28 at the slots that take it so, 23 have the object in `ecx`, 5 reach it by
a path the tracker does not follow, and **0 push it**; the push-out, interface `0x25` slot 3,
is the one query that does take its object on the stack (`AniMesh.dll:0x1000d410`), as the
collision pair hands it (`Control.dll:0x1001e007`).

**The 20 values loaded from a field are these, and not one is a filter**:

| sites | what it is called on | what the word is |
|---|---|---|
| `iron3d.dll:0x1001525a`, `0x100154ad`, `0x1001a797`, `0x1001eb0d`, `0x1004566b`, `0x1006aa97`, `0x1006aaea`, `0x1009a024`, `0x1009a448`, `0x1009b9ab`, `0x1009f3e0` | a font's slot 6, a text's width ([35-hud](../../35-hud/)), on the stack | a string's start, its length after it |
| `Terrain.dll:0x1005854f`, `0x100585be` | `IItemManager` slot 6, a building's item ([24-motion.md](../../24-motion)) | the door's or the computer's item, switch word 2 after it |
| `Behavior.dll:0x10025377` | `IItemManager` slot 6, the `+0x68` a `QueryInterface` for `0x202` fills (`0x10005ce6`) | the gun an order names, `CIS_SINGLEFIGHT` after it |
| `Terrain.dll:0x1007d056`, `0x1007d071` | the light manager's slot 6 (`0x10080190`) | `CSun`'s two lights, enabled |
| `Effect.dll:0x1000f465`, `0x1000f4a3` | the same | an effect's light, disabled |
| `Control.dll:0x10025d05` | the effect manager's slot 8, the shield's hit ([26-damage](../../26-damage/)) | the instance, a pointer to its scale after it |
| `Ngi32.dll:0x1000911b` | `IDirect3DDevice7`'s `SetRenderTarget`, index 8 | the surface |

The sort leaves seven more of the slots' calls to read, among the 267 the listing calls
*other* because their word is neither a block nor a loaded field. Five are not filters: the
sky clock's (`Terrain.dll:0x1006fad9`), a class of `iron3d.dll`'s own slot on itself, handed
what a name's lookup returns (`0x10068a7f`, `0x1006907c`), and a window message's two halves
(`0x100a0f95`, `0x100a0fb3`). The two in `Terrain.dll` that are left **are** filters, which
`shaped` passed over: this module's
constructors are unoptimised, each store through a local of its own, so the tracker's
`CTORS` does not take them for constructors and the block shows no stores:

- **The sun's ray** (`0x1007e4c2`, the world's slot 7 on `CSun +0x18`) from half a metre out of
  the eye towards the body, its request a six-word record `CSun`'s constructor fills
  (`+0x9c8`, `0x1007c8d7`–`0x1007c913`) and three translators copy (`0x10022a20`, `0x1007f3b0`,
  `0x1007f660`): {`0x41a`, 0, 0, 0, 0, 8, **0, 0**}, the outer camera's first word, in the
  effects' view test's shape. A face on it takes the flare and its lift of the main light
  away ([10-sky](../../10-sky/evidence/day.md#the-lens-flare)).
- **The four rays of `CShade::EndDraw`** (`0x10052d60`, the world's slot 7 again), by a
  six-word constructor (`0x100551d0`, `0x10052ce1`) and two stores: {2, 0, 0, 0, 0, `0x8008`,
  **0, 0**}. They lay a **robot's shadow** on the
  ground. Each drops a corner of the shadow's square along the light onto the landscape, the
  one class its mask names, and the `0x8008` it shuts out is on no shipped landscape face
  ([A robot casts a shadow](shadows.md#a-robot-casts-a-shadow-on-the-ground-under-it)).

**The wrappers.** The table they stand in is `QueryInterface` 1 of the landscape, at its own
`+0x13c` (`0x1001a1d6`, id 1 through the byte table `0x1001a357`), and each takes its object on
the stack with six words after it and returns with `ret 0x1c` (`0x1001e3f9`). So a caller
pushes seven. Over the install's calls at their two offsets, what pushes seven is:

| slot | offset | calls in all | pushing seven |
|---|---|---:|---|
| 11, `0x1001e280` | `+0x2c` | 344 | **1**, `Terrain.dll:0x1001a413` |
| 5, `0x1001e400` | `+0x14` | 658 | 3, and none its: `iron3d.dll:0x100243b6`, `0x100aa7c1` and `services.dll:0x1001e242`, each with its object in `ecx`, a stream's character conversion (*inferred*) |

Neither is reached any other way: no direct call or jump in the module and no other dword
in it holds either address, and of the install's five tail jumps through those offsets four
have their object in `ecx` (`iron3d.dll:0x1006973e`, `services.dll:0x10005c9c`, `0x10006455`,
`0x10011973`) and the fifth forwards three words (`World3D.dll:0x1000a4e9`, `ret 0xc`). The
search's control is its own result: slot 11's one caller is what it found. That caller, `0x1001a3b0`, asks for the face under a point and has
two callers of its own, both `PlaceBuilding`'s (`0x1000b162`, the contour's point, *"Contour
of building ran out of landscape"*; `0x1000ee99`, the first corner,
[03-terrain](../../03-terrain/)). Its request is {`0xfff`, 0, 0, 0, 0, 0}: the first word a
static its initialiser makes all twelve classes (`0x100229c0`, `0x100a5a10`), which is the
file's 0 until then. **Slot 5 has no caller in the install.**

What a wrapper adds is the translation. It takes a six-word request whose last two words are a
required and an excluded mask in the engine's 32-bit form, and makes both the filter's words
of them: the surface words by one routine (`0x10022b00`: 1 to 1, 8 to 2, `0x10` to 4,
`0x20` to 8, `0x1000` to `0x10`, `0x4000` to `0x20`, 2 to `0x40`, and on) and the triangle words
by another (`0x10022a60`, the mapping named nowhere else):

| full mask bit | triangle flag |
|---:|---:|
| `0x100` | 1 |
| `0x8000` | 2, the floor |
| `0x10000` | 4, glass |
| `0x40000` | 8 |
| `0x80000` | `0x10`, a door's leaf |
| `0x80` | `0x20` |

which is the compact-word frame [03-terrain](../../03-terrain/) took from fparkan, for the
six bits it does not compact. Nothing in the install hands either translator a request with a
triangle bit: of the three requests, the landscape's and `EndDraw`'s carry 0 there, and the
sun's excluded `0x20` is a surface bit, 8.

**So** flag 2 is in one filter in the install and flag `0x10` in one, as the
listing has it; the three it does not see carry neither, and no value loaded from a
field is a filter. **The engine** asks the sun's ray through the effects' clear line
([10-sky](../../10-sky/evidence/day.md#the-lens-flare)).

**The engine** agrees on all of them: a round's and the outer camera's line
pass `0x24` (`parkan_sim::hit::ROUND_SKIPS_FACE`), the sights pass nothing
(`SIGHT_SKIPS_FACE`), and the push-out passes 4, and 2 unless the mover keeps
floors (`parkan_sim::solid`). It does not pass the bridge's `0x20`, which
no filter in the install hands the push-out and which the pair's own sphere
and the pass's own membership each make unnecessary
([24-motion](../../24-motion/evidence/ground.md#the-cap-where-two-halves-meet)).
A control pod's glass canopy, flagged `0x20` too, is a wall to a mover as read
([24-motion](../../24-motion/evidence/buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)).

## Inside a building

### Stream 20 is a building's glowing faces as lights

Status: *read*, and *measured*.

A building's rooms are lit by their lightmaps, which a unit in them cannot take. So the mesh carries
the rooms' lamps a second time, as flat area lights for whoever stands there. The model takes the
stream by its type, 20, as a pointer and a count (`AniMesh.dll:0x10016164`–`0x100161a6`, at `+0x30`
and `+0xa0` of the model), and one method reads it: `IJointMesh` slot 11 (`0x10011260`), which a
unit's draw asks of the building it stands on
([24-motion](../../24-motion/evidence/rooms.md#a-buildings-rooms-light-whoever-stands-in-them)).
A record is **48 bytes**:

| offset | type | field |
|---|---|---|
| `+0x00` | `uint32` | the node it is in the frame of |
| `+0x04` | `float32[3]` | the patch's middle |
| `+0x10` | `float32[3]` | the way it shines, a unit normal |
| `+0x1c` | `float32[4]` | its colour, red, green, blue and an alpha that is 0 on every one |
| `+0x2c` | `float32` | its area, in square metres |

*Measured* over the install's 435 meshes (`verify.check_room_lights`): **1146 records on 21 meshes**,
exactly the buildings of `fortif.rlb` that have an interior, and every one on an interior node. **They
are the interior's glowing faces**: the level-0 faces of interior nodes whose material's *emissive*
is not black, the portals' apart. A record's normal is its faces' to 2.9e-4, its colour is that
emissive over 255, and mesh by mesh the records' areas add up to those faces' to 2e-8 of them,
15878 m² in all. Four records are off by their colour alone, on `fr_e_inst` and `fr_l_inst`: they
hold (132, 255, 123) where the material has (160, 255, 123).

So **the emissive of a material is the exporter's lamp colour**. The draw never reads it
([How a material reaches the device](materials.md#how-a-material-reaches-the-device)), and
what it says reaches the game here.

### Buildings carry an interior path graph

Stream 17 is non-empty on **29 of the 30 meshes in `fortif.rlb` and nowhere
else** — only a building has an inside to walk around. The engine calls it a
*hall way*; `MHallWay::LoadFromResource` in `ArealMap.dll` reads it.

```
nodes × 20 bytes    float32 x, y, z; uint32 ×2
links × 40 bytes    uint32 start node, end node; uint32 ×8 (0xFFFFFFFF)
```

Both counts come from the directory entry: nodes from the element-count field
at +4, links from the field at +8. `size = 20*nodes + 40*links` holds on all
29. Every link joins two real nodes (1096/1096).

A node's first `uint32` is a **flag word**: some bits make the vertex a place —
a charging dock, the control pod a capturer walks to, a mine's loading place.
See [27-ownership](../../27-ownership/).

The second `uint32` is **the node the vertex hangs on** (*measured*). A vertex's
position is in that node's frame, and posed through the node it lands on its
place: the pod places of the Large Factory and the Outpost land over their pods
([24-motion](../../24-motion/evidence/buildings.md#the-ground-inside-a-building)).
Taken raw, in the model's frame, they sit tens of metres off.
