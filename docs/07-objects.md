# Objects: `objects.rlb`, unit assemblies, and object meshes

Three small formats that together turn a name in a mission file into geometry.

```
mission data.tma  "s_tree_06"                    (scenery)
  -> objects.rlb  STAT record
     -> static.rlb  s_tree_0_06.msh   geometry
     -> static.rlb  s_tree_0_06.wea   texture names

mission data.tma  "UNITS\BUILDS\GENER\gener01.dat"   (building or unit)
  -> the .dat assembly, a list of components
     -> objects.rlb  FORT/INTO/EXTO/... record per component
        -> fortif.rlb / intsys.rlb / turrets.rlb / ...
```

## objects.rlb — resource reference records

590 records. Each is a run of **64-byte slots**, each slot a
`(archive, member)` pair in two 32-byte NUL-padded fields. The NRes tag says
what kind of thing the record describes:

| Tag | Size | Slots | Count | Meaning |
|---|---|---|---|---|
| `STAT` | 384 | 6 | 81 | scenery — `.msh` `.wea` `.cpt` `.ndp` `.ctl` |
| `INTO` | 320 | 5 | 192 | internal part (engines, armour, batteries) |
| `EXTO` | 320 | 5 | 146 | external part (turrets) |
| `BULL` | 320 | 5 | 67 | projectile |
| `BTLU` | 320/448 | 5/7 | 63 | creature |
| `FORT` | 128 | 2 | 34 | fortification / building |
| `WPNS` | 320 | 5 | 5 | weapon |
| `SUNO` | 128 | 2 | 2 | sun |

A scenery record reads:

```
slot 0  static.rlb  s_tree_0_06.msh
slot 1  static.rlb  s_tree_0_06.wea
slot 2  static.rlb  s_tree_0_06.cpt
slot 3  static.rlb  s_tree_0_06.ndp
slot 4  static.rlb  s_tree_a_06.ctl
slot 5  -           -
```

All 405 populated slots across the 81 `STAT` records resolve to real archive
members.

**The material list is the record's, not the mesh's** (*measured*, and *seen*). Of the 554
records with a mesh and a `.wea`, 552 name a list of the mesh's own name; `s_tree_42` and
`s_tree_43` stand `s_tree_0_41.msh` in `s_tree_0_42.wea` and `s_tree_0_43.wea`, whose fourth
material is `TOK43A` and `TOK43DARK` where tree 41's is `TOK43`. The smoking tree by C04 M01's
landing site is an `s_tree_43`, and dark purple in "Let's Play - Parkan: Iron Strategy, Part 8
"Brute Force"" (Q5lESz4E-dw, 1:12); openparkan took the list by the mesh's name, and drew it
orange, until 2026-12-23.

### `.ctl` is a movement controller, not an animation one

The `.ctl` slot was the last one never opened, and the obvious place to look
for the pose a parked unit stands in. It is the wrong place.

`Control.dll` exports `LoadControlSystem`, which allocates a 0x668- or
0x670-byte object; the interface the rest of the engine drives it through is
`IControl`, and `Terrain.dll` names its methods in full when a call fails:
`SetTangAccel`, `SetNormSpeed`, `SetTangSpeed`, `SetWorldSpeed`,
`SetWorldAccel`, `SetNormAngle`, `SetStrafeAngle`, `MakeMovementCorrection`,
`SetControlCalculationMode`. Speeds, accelerations and angles — steering.

The file is that object written out. Its constructor fills four `float32[3]`
slots with ∓FLT_MAX as "no limit", and those exact bit patterns
(`ff ff 7f ff` / `ff ff 7f 7f`) appear in the same order in every controller.
The rest of the fixed header is the same vocabulary: 6.2831 (2π) and 1.5708
(π/2) as angle limits, 0.1, 0.5, 1.0, 2.5, 250, 500, 1000, 10000.

Two measurements say it is not per-node data. A controller's size correlates
**+0.97** with its own leading count field and only **+0.40** with the number
of nodes in the mesh it belongs to, over the 542 records that have both. And
the largest controllers belong to the animals — `a_a_l3.ctl` is 222496 bytes
for a 13-node model — which is behaviour, not geometry. Its body is a run of
156-byte records carrying consecutive intervals (22.875, 23.75, 24.625 …) and
∓ bound triples.

The remaining question the `.ctl` was carrying is
[still open](06-open-questions.md), but it is a question about how a unit
*moves*, not about how it stands.

### `.bas` is a building's ground plan

30 members of `fortif.rlb`, and every one is a run of blocks:

```
int32    1            a marker; constant on all 60 rings
int32    count        corners
float32  x, y, z  x (count + 1)    the ring, closed by repeating the first
int32    triangle x count          where the corner was taken off the model
int32    corner   x count          which of that triangle's three it is
```

**All 30 parse exactly and all hold exactly two rings**, of 3 to 26 corners,
and **all 60 wind anticlockwise**. The z is constant across a ring on 46 of
the 60.

The two rings are the building and a clearance around it. The inner one traces
the model — its XY extent *is* the mesh's own bounding box on 18 of the 30,
`fr_b_bunker` at −47.3..47.3 on both axes, `fr_b_inst` at −55.2..55.2 and
−47.8..63.6 — and the outer one stands off from it, 1.32 to 2.35 times the
area with a median of 1.61. The exceptions are the bridges, whose model is
half a span: `fr_b_brige`'s ring covers y −37.1..0.0 of a mesh that runs to
119.1, which is the half that touches the ground.

Placed and turned by the mission's angle it lands where the building does.
Over the **167 placed buildings** that have one, the terrain under the outline
spans a median 1.93 units from its lowest sample to its highest — buildings
sit on flat ground — and the placement height is a median **0.04** above their
mean. That makes it the one independent check on object *placement* the data
offers, which is why the viewer draws it through the same transform as the
model rather than a baked one: an outline that agreed with the model no matter
what would test nothing. The `Footprints` toggle shows them.

### The block after a ring is where its corners came from

It looked like a header that would not divide evenly. It is a
**back-reference**: `count` int32 triangle indices, then `count` int32
corners, so a ring point is `mesh.triangles[triangle][corner]` of the
building's own mesh. The author traced the outline **on the model**.

It resolves exactly on **15 of the 30** records — 154 points, every one of
them — and on the other 14 no ring point sits on a mesh vertex at all, so
those outlines were traced on geometry the shipped mesh no longer carries.
(`fr_b_ruin` scores one hit out of 18, which is a coincidence rather than a
partial match.)

That also settles why only one of the two rings carries it. **Ring 0 is the
inner one on all 30** — the outline taken off the building — and it is the one
with the back-reference; the outer ring is a clearance the author drew around
the model rather than off it, and has none. What looked like "written only
when another ring follows" was "written only on the ring that was traced".

### `.ndp` is a damage table, one record per node

An `int32` count and then **76 bytes per record**. All 542 shipped members are
exactly `4 + n * 76` bytes, and 541 of them have `n` equal to the node count of
the mesh they belong to.

```
int32    flags        0 on most; 1 on scenery, 112 on projectiles, 32/64 on running gear
float32  durability   hit points; 1000000 where the node cannot be destroyed
float32  density      times the node's volume, its mass; 104 distinct values
char[32] archive      the explosion's library
char[32] member       the explosion, a .exp
```

**The first float is the node's hit points** — *read*. `Control.dll` builds one
node record per `.ndp` record (`0x1000b240`) and at reset sets each node's life
to that float times the object's volume scale and the difficulty's level
ratio (`0x1000f940`, [26-damage.md](26-damage.md#hit-points--read-and-measured));
damage lowers it, clamped at 0 (`0x10010f30`), and a node at 0 is marked
destroyed — and takes the whole object with it if it is node 0 or carries flag
bit 1. A component's powers are scaled by its node's `life / max`
([23-economy.md](23-economy.md#efficiency-is-a-buildings-size)). The size
correlation that stood here alone before agrees: the first float correlates
**+0.56** with the node's volume in log space, against **+0.19** for the
second.

**The second float times the node's volume is its mass** — *read*,
`0x1000fac0` ([24-motion.md](24-motion.md#load--read-and-measured)), which makes
it a density by the look of it. That fits what was measured of it before: it
*falls* as a node grows.

**Flags 0x20 and 0x40 mark a machine's left and right running gear** —
*measured*, 28 nodes each across 15 chassis and animal tables, every 0x20 node
at x < 0 and every 0x40 node at x > 0 — and the drive averages each side's life
([24-motion.md](24-motion.md#running-gear-legs-wheels-and-tracks-by-side--read-and-measured)).

2203 records name an explosion, and the names say plainly what the table is
for: `explode_tree.exp` and `explode_leaf.exp` on scenery, `explode_frt_b.exp`
and `explode_frt_m.exp` on fortifications, `explode_rbr_l.exp` on large robots,
`selfexp_anl_01b.exp` on animals. Parkan lets you shoot a building apart piece
by piece; this is the table that says what each piece costs and what it looks
like going up. What an `.exp` does to whatever it hits is in
[26-damage.md](26-damage.md).

## UNITS/**/*.dat — unit and building assemblies

458 files, all the same shape:

```
uint32   magic, always 0x0000F0F1
uint32   class word: the unit's Type (0x1008000 a warbot ... 0x8000xxxx a building)
components × N, 112 bytes each:
    char[32]  archive name, always "objects.rlb"
    char[32]  record name
    uint32    flags, 1 throughout
    int32     attachment: a node of the parent's mesh for a turret or gun, the
              index of the parent controller's slot for an internal part or
              clip; -1 on the root
    char[32]  display name
    uint32    class
    int32     child count
```

The class says what a part is and, with it, what it hangs off:

```
0  chassis     the root
1  turret      bolts to the chassis
2  armour      modelled, but only visible from inside
3  internal    engine, battery, shield, sensor, deflector -- likewise
4  gun         bolts to the turret
5  ammunition  a clip belonging to the gun above it
```

The class word is the unit's **Type**, and a robot's turret decides it
([30-turrets.md](30-turrets.md#the-turret-decides-what-the-unit-is--measured-and-read)).
The part classes are not strict: **26 guns are written with class 2**, not 4
(11 in `AI`, 8 in `BATTLE`, 7 in `AUTO`), so find a unit's guns by their
`e_gun_` prefix.

The component list is **a tree written depth first**: a record owns the next
`child_count` records' subtrees. That reading consumes all 458 shipped
assemblies exactly, and it is what makes the attachment field usable — a
child's node index is into *its own parent's* mesh, not the chassis's.

**A unit is an assembly of parts**, which is the game's central mechanic
written straight into the data. `UNITS/UNITS/BATTLE/w_b_trk1.dat` is 18
components:

```
R_B_04       Large Track Chs (L-42t)
i_arm_b_02   ARMOUR LA.Mk3 (ARM 3)
i_eng_b_03   Large engine (LEng4)
i_pws_b_03   Large Battery (LBt4)
i_fsh_b_df   Lrg Shld generator (LSG1)
i_dsh_b_df   Large detect.shld (LDS1)
...
```

The display names are the strings the game's UI shows, so the whole parts
catalogue is readable without touching the executable.

### How parts attach

A mesh carries **geometry-less `Base_*` nodes**: `Base_TM` and `Base_TL` on a
chassis, `Base_LU_01` / `Base_RU_01` / `Base_gun` on a turret, `Base_RDR` and
`Base_DF` for a radar and a deflector. They exist only to hold a pose, and a
component's attachment field is the index of one of them. Across all 458
assemblies, **946 of 946 guns and 468 of 468 turrets** land on a `Base_*`
node, the one exception being a chassis with no mesh at all.

**Mounting makes the part's root node take the socket's pose**, so the
transform that places a part is `socket ∘ root⁻¹`. Two facts make that read
cleanly. Every mounted part's root node sits at its own origin — a translation
of exactly zero on all 1414 attachments — so the socket's position and its
rotation are independent contributions. And a socket usually carries the same
rotation as the root of the part that plugs into it, on 1306 of the 1414, so
`socket ∘ root⁻¹` reduces to the socket's position there and composing the two
naively would turn the part twice.

The 108 sockets that say something the part does not are the interesting ones,
and they are not noise. **83 of them are exactly 180°, and every single one is
on a chassis whose own name says so**: `R_L_02` "Small Flying Chs (S-2f)",
`R_T_02` "Tiny Helicopter Chs (T-2)", `R_B_02` "Large Flying Chs (L-2f)",
`R_M_02` "Medium Flying Chs (M-2f)". Not one tracked or walking chassis is
among them. An aircraft's turret hangs under the belly, upside down, and the
socket is where that is written down.

The geometry agrees. On a tracked chassis the turret socket sits at the top of
the hull — `R_L_01` puts `Base_TL` at z 0.12 under a roof at 0.20, `R_B_01` at
1.28 under 1.48. On a flying one it sits at the *bottom*: `R_L_02` at −0.43
against a belly at −0.53, `R_B_02` at −2.00 against −2.08. Taking only the
socket's position buries the turret whole inside the hull — on `R_M_02` all
1.38 of its height overlaps — while the socket's own pose hangs it below with
**zero** overlap, its top at −0.84 meeting the belly at −0.85.

Across the 404 distinct `(chassis, socket, part)` mounts, applying the
socket's rotation lowers a part's overlap with its hull on 22 and **raises it
on none**; the other 382 are unchanged, bit for bit, because the two rotations
agree there. A bunker's turret still lands at z 16.49 on a bunker whose roof
is at 16.49.

The remaining 25 disagreements are 120° about (1, 1, 1) — a cyclic axis
permutation — and two at 126°, all of them missile packs and shell clips on
`e_gun_bl_17` "Large Winged SSM" and its kin.

**They do not matter, because the engine throws the root away** — *read*.
Mounting an external part merges its mesh into the unit's (`AniMesh.dll`
`0x1000a460`, from the part attach at `0x100038db`): it takes one node fewer
than the part has (`0x1000a719`), skipping node 0, and hangs every node whose
parent was node 0 on the socket instead (`0x1000a7dd`). The root's own pose,
rotation and all, never reaches the picture, so wherever socket and root
disagree the socket wins — which is `socket ∘ root⁻¹` applied to the root's
children, the rule above. Nor could the root hide geometry: **1417 of the 1417**
external parts mounted in the shipped assemblies have a root node with no slot
at all (*measured*). Why those 25 roots were authored turned is a question
about the artists' tool, not about the game.

All 458 files parse on the 112-byte stride, giving 5708 components. **5705
resolve** in `objects.rlb`; three do not — `fr_l_mast`, `fr_l_tele` and
`u_tel_def_a_03` — which look like content cut before release.

## MESH — object geometry

An object mesh is **an NRes archive nested inside an archive member**, using
the same numeric-type-as-stream-selector convention as the terrain and the
same per-vertex encodings. All 68 meshes in `static.rlb` carry the same 14
streams:

| Stream | Stride | Indexed by | Contents |
|---|---|---|---|
| 3 | 12 | vertex | position, `float32` x/y/z, **Z up** |
| 4 | 4 | vertex | normal, `int8` x/y/z ÷ 127, plus a padding byte |
| 5 | 4 | vertex | UV, `uint16` over 1024 ([below](#how-a-material-reaches-the-device--read-and-measured)) |
| 6 | 6 | face | triangle, three `uint16` indices — **relative to the batch** |
| 9 | 32 | sub-object | sub-object name |
| 1 | 38 | node | flags, parent, `slot_index[lod * 5 + group]` |
| 7 | 16 | face | face record: flags, edge neighbours, normal, winged-edge link |
| 13 | 20 | batch | draw batch: material, index range, vertex range |
| 17 | 20 | node | building interior path graph — see below |
| 10 | — | node | a label a node: `uint32` length, the bytes and a NUL; empty throughout `static.rlb`, a socket's part prefix on units ([38-designs.md](38-designs.md#sockets-carry-the-part-prefix-they-take--measured-and-read)) |
| 2 | 68 | slot | 140-byte header, then triangle and batch ranges |
| 20 | 48 | light | a building's glowing faces as area lights ([below](#stream-20-is-a-buildings-glowing-faces-as-lights--read-and-measured)) |
| 8, 15, 19 | — | — | animation keys and auxiliary streams, unresolved |

Streams 4 and 5 use exactly the encodings established for the terrain, which
is a useful independent confirmation of both: the normals come out unit-length
to within 0.013 across all 68 meshes.

### `o*` and `i*` are external and internal *components*, not two models

`fr_b_bunker` has nodes `o01`…`o04` and `i01`…`i14`, and flag bit 0 splits them
exactly along that naming (1564/1564 sub-objects across six archives). The
tempting reading — that `o*` is the outside and `i*` the walk-in interior — is
**wrong for rendering**, and acting on it makes buildings far too short:

| mesh | `o*` at LOD 0 | `i*` at LOD 0 |
|---|---|---|
| `fr_l_bunker` | −5.71 .. 12.54 | −8.25 .. **44.00** |
| `fr_l_plant` | −32.95 .. 32.95 | −35.74 .. **53.28** |

A building's tall structure lives in its `i*` nodes. The flag matches
`objects.rlb`'s `INTO` / `EXTO` tags, which distinguish a robot's internal
parts (engine, battery, armour) from its external ones (turrets, guns) — both
of which are drawn. So `ObjectMesh.select()` draws every node by default and
takes `interior` only as an optional filter.

Stream 1 carries one 38-byte header per sub-object:

```
uint16   flags        bit 0 set = interior
uint16   parent       sub-object index, 0xFFFF for a root
uint16   ...          a list of part indices into stream 2, 0xFFFF-terminated
```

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
The 8 that carry a graph without internal nodes are the bridges, ruins and the
Outpost (`fr_l_angar`), which you cross rather than enter.

So `select(interior=True)` is a cutaway, `select()` is the building, and
`select(interior=False)` is a shell that is far too short to be one.

### Flag bit 5 marks the cockpit, which only the unit's own view draws

28 nodes across the shipped archives carry flag bit `0x0020`, and **every one
of them is named `CP_m1o1` (19) or `BTCP_m1o1` (9)**. Nothing else carries the
bit. Six further `CP_m1o1` nodes do not, and all six are empty — the bit goes
on the ones that have geometry. All 28 are in `turrets.rlb`.

They were written up here as collision hulls. They are the **cockpit**: the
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
against 145. Twelve models is also exactly the set that no choice of animation
frame could fix, which is how the hulls were found: the residual was never a
pose problem.

`ObjectMesh.select()` and the viewer both skip them, as a third-person view
of the game does. 18402 triangles.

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
  [below](#a-layer-is-a-pass-and-the-cockpits-two-are-a-frustum-of-their-own--read).
- The per-part draw behind the mesh's interface `0x20` slot 6
  (`AniMesh.dll:0x100101d0`) takes the level as an argument and applies the
  same two modes at level 4 (mode 0 for an agent of kind 3).

So from inside, a unit is its fifth slots: the cockpit shell, and whatever of
the hull and guns the artist gave a fifth slot to be seen from there. A round's
hit test takes level 0 (`AniMesh.dll:0x10010c33` → `0x100124d0`), never this,
so a cockpit is never struck
([The hit test](26-damage.md#the-hit-test--read-and-measured)).

This also corrects why level 0 falls back to the fifth slot in this library:
the only nodes it happens to are cockpits, which a survey does not draw.
`ObjectMesh.select` and the viewer skip them; `Subobject.cockpit_slot` names
the slot.

### A layer is a pass, and the cockpit's two are a frustum of their own — *read*

A draw item is filed by a **group** and a **layer**, and the layer is the index
of the pass it joins inside that group's pass list
([10-sky.md](10-sky.md#the-dome)). The mesh draw picks both together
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

That took two attempts, and the first one was wrong in a way worth recording.
`posed_positions(lod)` used to pose only the vertices *that level* reached,
which is fine if you draw the level you asked for — and a trap if you do not.
Reading levels 1 to 3 back out of `posed_positions(0)` returns them in raw
node-local space, which makes them look as though they live in a different
frame: level 1 appeared to fit the authored box on only 129 of 283, and
`o_bnt_rdr_l_01` appeared to have its level 1 centred on the origin where its
level 0 rests on the ground. Both were artefacts of the unposed read.

`posed_positions` now poses **every** slot, which is unambiguous: **no vertex
of any of the 435 meshes is reached by two slots whose nodes pose it
differently**, so there is never a choice to get wrong.

Each slot also states its own axis-aligned box, and that is what pinned the
decode down: a slot's declared box matches the vertices decoded for it exactly
on **1451, 1011, 952, 535 and 288 slots** — every slot of every level, with
the box stated in node-local space.

### The later blocks are damage states

1479 nodes fill block 0, **135 fill block 1 and 15 fill block 2**, and no node
ever fills a later block without the earlier ones (1790 of 1790). They are
concentrated where you would expect: 97 of the 135 are in `fortif.rlb`, the
buildings.

A later block is the same part with pieces gone. `s_tree_0_04`'s crown drops
from 212 triangles topping out at z 22.12 to 104 at 10.39. `fr_b_bunker`'s
`o01` goes 396 → 282 and 10.59 → 7.22. Where a third block exists the sequence
continues: `fr_l_gener`'s four pylons run 88 / 66 / 14 triangles at z 22.70 /
9.31 / **−16.88**, the last sunk below the ground. Triangle counts fall on 121
of the 145 nodes that have both, and the materials are identical on all of
them — the damage is modelled, not textured.

The `.ndp` damage table settles which direction the sequence runs. **Every one
of the 145 nodes that carries a second block names an explosion**, and the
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
[26-damage.md](26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured).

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
([40-command-mode.md](40-command-mode.md#r-the-unit-records-0x98--read-and-measured)).

The box is the useful part, because **it is stated in posed space**. That
makes it the oracle that decides whether a pose reading is right: with poses
applied the drawn geometry reaches it on 305 of 434 meshes, without them on
237.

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
([10-sky.md](10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)).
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
them — which is how the twelve stragglers turned out not to be a pose question. The
earlier "106 of 157 against 81 for the fallback" was the same measurement taken
over all fifteen slot indices, before the slot index was understood; it was
comparing two piles of superimposed levels of detail.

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
([below](#how-the-engine-plays-it--read)), and the controller moves the body
by the same distance instead.

#### How the engine plays it — *read*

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
([24-motion.md](24-motion.md#playing-a-state--read-and-measured)). Everything
hung below the root turns with it, a mounted turret and its camera included
([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)).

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
  `Eye` ([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)).

Two guns have one as well, `o_gun_la_11` and `o_gun_ma_16`, a node `BGmn` turned up to 80°,
which openparkan leaves at rest.

**A node can have its own segment.**

- **Where it comes from:** a controller channel gives its node one
  (`0x10005500` bit 3).
- **What it holds:** frames A = −1 and B = the channel's first and last, at
  weight 1.
- **How it plays:** the node plays first + v × (last − first) for the
  channel's value v, whatever state the body is in
  ([13-control.md](13-control.md)).

`ObjectMesh.track(node)` returns the key per frame; `animated` says whether
there is anything to play.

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
data itself gives — see [Local origins](#local-origins) below. More than half
of their placements are scaled, and z = 0 lands on the placement height only
after the scale is applied.

The figures moved slightly when the terrain gained its levels of detail:
`height_at` samples the fine level alone now, and the placement checks
improved with it — buildings within two units of the ground went from 96 of
167 to **100**, and units within one from 194 of 296 to **223**.

This only reads that way **once node poses are applied**. Before that a
building's parts pile up on their own origins, its geometry comes out roughly
symmetric about z = 0, and it looks half-buried — which is what earlier drafts
of this document described, and why they recommended resting a model on
`-min(z)`. That heuristic lifts `fr_b_bunker` 23 units into the air.

Buildings whose exterior does go below z = 0 are the ones that should: bunkers
and towers are dug in, and a bridge spans a canyon. The ones that do not are
exactly the ones you would expect — `fr_b_plant` −0.00, `fr_b_store` 0.00,
`fr_l_angar` −0.00, and the turrets in `turrets.rlb` at +0.08.

### Units are authored at the same scale as everything else

An earlier draft recorded that chassis meshes were about 1/20 the scale of
buildings, from `r_h_02` fitting in a 0.7 × 0.8 × 1.26 box. That was measured
before poses were applied and is wrong: posed, `r_h_02` spans 1.5 units
vertically, `R_B_02` is 17.6 × 15.4 × 3.9, and `R_B_08` is 29.7 units tall,
against buildings of 40 to 215. The placement statistics above settle it
independently — if units were twenty times too small their bases would not
land on the terrain at all.

### Vegetation is billboards

Rendering the decoded geometry untextured makes rocks look like rocks, but
trees look like sparse skeletons — because that is what they are. `s_tree_33`
is 24 vertices and **12 triangles**: a pair of crossed planes. `s_tree_05` has
ten sub-objects named `lf11_m1o1` through `lf33_m1o1` — leaf clusters. The
foliage is alpha-textured planes, so it needs the texture assignment to read
correctly.

### Materials are per batch, not per face

This is why the assignment resisted every search of the face record: **there
is no per-face material field.** Stream 13 groups the index buffer into draw
batches and names a material for each.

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
also how the 20-byte stride was pinned down; a hex dump alone suggested 12.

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
([24-motion.md](24-motion.md#the-ground-inside-a-building--read-in-part-and-measured)).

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
below ([11-effects.md](11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).

### Stream 7 is the per-face record

The last stream the reader carried unread. **One 16-byte record per triangle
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
is ([03-terrain.md](03-terrain.md#field-13-is-the-winged-edge-link)): three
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
`Control.dll:0x1001d9fa` ([26-damage.md](26-damage.md#the-hit-test--read-and-measured)).
The collision push-out drops faces flagged 2 unless the mover's collision flags
carry 8, and its door test takes 16 — *read*,
`Control.dll:0x1001dbce`, `AniMesh.dll:0x1000dbba`
([24-motion.md](24-motion.md#collision-between-objects--read)). So a floor does
not push a walker standing on it. The collision's triangle mask is 4 where a
round's is `0x24`, so a face flagged `0x20` is a wall to a mover that is paired
with it. The energy bridge's join cap carries the bit and is crossed all the
same: it lies under a mover on the deck, and a mover on one half is never
paired with the other
([24-motion.md](24-motion.md#the-cap-where-two-halves-meet--measured-and-read)).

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

**Flag 16 is the leaf's face, not the leaf** (*measured*), which sharpens the
door test [24-motion.md](24-motion.md#a-shot-opens-a-door--read-and-seen)
already reads. All 384 are vertical once posed (|normal z| < 0.1, 384 of 384).
They sit on 52 nodes, **every one interior**, 50 of them animated; the two that
are not are `fr_l_gener`'s `i20_m1o1` and `i30_m1o1` — the same generator
docs/24 already flags as the one mesh whose flagged triangles sit on other nodes
than its doors. Each mesh takes them from a single wear entry: `R_NP13` on 18
meshes (320 faces), `B_GEN_05` on `fr_b_ruin` (40) and `B_MTP_01` on
`fr_l_gener` (24). Grouped by shared vertices they are back-to-back pairs of
thin planar slabs with opposite normals — `fr_m_tower`'s at y = ∓0.72, each
7.66 × 6.34; `fr_b_store`'s at x = −0.60 and +0.61. Within a door node's level-0
slot only **the two broad sides** are flagged — 8 triangles of 20 on 34 of the
52 nodes, 4 of 12 on twelve small ones, 10 of 16 on four and 12 of 36 on two —
never the slab's rim.

**What reads them** — *read*. Three places in the install, all in
`AniMesh.dll`: the triangle visitor `0x10008120`, which loads the flags word and
tests it against its filter's last two words, a required and an excluded mask
at `+0x18` and `+0x1c` (`0x1000824a`, `0x10008255`); the push-out's test of a
gathered face's `+0x44` against the same two words (`0x1000dbfb`,
`0x1000dc0e`); and the door test's required `0x10` (`0x1000dbba`). An earlier
draft put the visitor's pair at `+4` and `+8`: those it tests against the
**node's** word, the first of its 38-byte record (`0x1000814b`–`0x10008169`),
and `+0x10` and `+0x14` against the batch's flags (`0x100081fa`), as
[26-damage.md](26-damage.md#the-query-record-and-what-a-round-excludes--read-and-measured)
lays the record out. The visitor has exactly two callers, `0x100106a4` and
`0x10010c91`, both inside the segment hit test's node visitors, and it is **not
exported** — `AniMesh.dll` exports `LoadAgent` and `LoadAniMesh` and nothing
else. (Control: the same direct-call and whole-section dword scan does find the
data references for `0x1000ce90`, `0x1000dfe0`, `0x100106d0` and `0x10010dc0` as
single vtable entries, so it finds pointers where there are any.)

Two narrowings follow. **The walk-face query does not read flag 2**: the face
tests docs/24 already reads (interface `0x25` slot 2, interface `0x18` slot 7 —
`0x1000d0ef`, `0x10013fe0`, `0x10015ca0`) ~~select ground by the normal's z
against `0.173648`~~ pick a face by its plane and its height with **no
triangle-flag test at all**, so the flagged floors
are chosen for the collision **push-out**, not for the ground search
(*corrected* 2026-12-28: `0.173648`, at `AniMesh.dll:0x1002096c`, has one reader,
`0x1000d0ef`, in the first of the two; slot 7 takes a face however steep and passes
over only one that stands along the axis it looks down, `0x10015d77`). And the
six-word filter constructor `Control.dll:0x10013f60` has four call sites —
`0x10013481`, `0x1001db67`, `0x1001dbb8`, `0x1001dc03` — the last three the
collision pair query already read, the first writing 0 into both triangle masks.

~~Still open: whether anything **outside `Control.dll`** hands a face query a mask
carrying 2 or 16. The round's filter is built inline rather than through the
constructor, so enumerating the constructor's callers is not a complete
enumeration of filters.~~ — **read**: nothing does. Flag 2 is in one filter in
the install and flag 16 in one, both the push-out's
([below](#who-fills-a-face-querys-filter--read)).

#### Who fills a face query's filter — *read*

**34 filters are filled in the install, in seven modules, and 32 of them carry
neither flag.** Three of the 34 came in 2026-10-31 and are read
[below](#the-filters-the-first-enumeration-could-not-see--read); the listing's own count is
31. `analysis/filters.py` follows `esp` through every function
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
5 of table `0x1009a3c4`), ~~for which no caller was found~~ of which the first has
one caller and the second none
([below](#the-filters-the-first-enumeration-could-not-see--read)).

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
  ([26-damage.md](26-damage.md#the-query-record-and-what-a-round-excludes--read-and-measured));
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
    [below](#the-filters-the-first-enumeration-could-not-see--read): the sun's ray, the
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
from a field, ~~which were not read one by one~~ **none of which is a filter**
([below](#the-filters-the-first-enumeration-could-not-see--read)). A sweep for the fill
itself — whole dwords stored at k + `0x10` to k + `0x1c` off one base that is not the
stack, with a constant carrying 2 or 16 in a triangle word — does not
discriminate ([09-method.md](09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them)).

##### The filters the first enumeration could not see — *read*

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
| `iron3d.dll:0x1001525a`, `0x100154ad`, `0x1001a797`, `0x1001eb0d`, `0x1004566b`, `0x1006aa97`, `0x1006aaea`, `0x1009a024`, `0x1009a448`, `0x1009b9ab`, `0x1009f3e0` | a font's slot 6, a text's width ([35-hud.md](35-hud.md)), on the stack | a string's start, its length after it |
| `Terrain.dll:0x1005854f`, `0x100585be` | `IItemManager` slot 6, a building's item ([24-motion.md](24-motion.md)) | the door's or the computer's item, switch word 2 after it |
| `Behavior.dll:0x10025377` | `IItemManager` slot 6, the `+0x68` a `QueryInterface` for `0x202` fills (`0x10005ce6`) | the gun an order names, `CIS_SINGLEFIGHT` after it |
| `Terrain.dll:0x1007d056`, `0x1007d071` | the light manager's slot 6 (`0x10080190`) | `CSun`'s two lights, enabled |
| `Effect.dll:0x1000f465`, `0x1000f4a3` | the same | an effect's light, disabled |
| `Control.dll:0x10025d05` | the effect manager's slot 8, the shield's hit ([26-damage.md](26-damage.md)) | the instance, a pointer to its scale after it |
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
  away ([10-sky.md](10-sky.md#the-lens-flare)).
- **The four rays of `CShade::EndDraw`** (`0x10052d60`, the world's slot 7 again), by a
  six-word constructor (`0x100551d0`, `0x10052ce1`) and two stores: {2, 0, 0, 0, 0, `0x8008`,
  **0, 0**}. ~~What they test is not read.~~ **Read**: they lay a **robot's shadow** on the
  ground. Each drops a corner of the shadow's square along the light onto the landscape, the
  one class its mask names, and the `0x8008` it shuts out is on no shipped landscape face
  ([A robot casts a shadow](#a-robot-casts-a-shadow-on-the-ground-under-it--read-and-measured)).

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
[03-terrain.md](03-terrain.md)). Its request is {`0xfff`, 0, 0, 0, 0, 0}: the first word a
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

which is the compact-word frame [03-terrain.md](03-terrain.md) took from fparkan, for the
six bits it does not compact. Nothing in the install hands either translator a request with a
triangle bit: of the three requests, the landscape's and `EndDraw`'s carry 0 there, and the
sun's excluded `0x20` is a surface bit, 8.

**So the line closes.** Flag 2 is in one filter in the install and flag `0x10` in one, as the
first enumeration said; the three it could not see carry neither, and no value loaded from a
field is a filter. **The engine** agreed on what a filter carries; what it did not have is
the sun's ray at all, which it now asks through the effects' clear line
([10-sky.md](10-sky.md#the-lens-flare)).

**The engine** agrees on all of them: a round's and the outer camera's line
pass `0x24` (`parkan_sim::hit::ROUND_SKIPS_FACE`), the sights pass nothing
(`SIGHT_SKIPS_FACE`), and the push-out passes 4, and 2 unless the mover keeps
floors (`parkan_sim::solid`). It no longer passes the bridge's `0x20`, which
no filter in the install hands the push-out and which the pair's own sphere
and the pass's own membership each make unnecessary
([24-motion.md](24-motion.md#the-cap-where-two-halves-meet--measured-and-read));
what it still passes is a control pod's glass canopy, a stand-in
([24-motion.md](24-motion.md#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in)).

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

### The material chain

A batch names an index into the model's wear; the wear names a material; the
material names a texture:

```
mesh stream 13 batch -> .wea entry -> Material.lib MAT0 -> Textures.lib Texm
```

All 15138 batches reach a real texture that way.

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

The parser multiplies the **ambient** alpha byte by 0.01 and the other fifteen
colour and alpha bytes by 1/255 (`World3D.dll:0x100046ba` against
`0x10004628`; an earlier draft had all four alphas per cent). **Not one of the
12572 alpha bytes exceeds 100** — a test no wrong stride and no wrong header
length survives. Only the ambient alpha ever reaches the device, as the
diffuse alpha (below), so the other three scales change nothing on screen. The stride used to be
read as 40 with the entries starting at 12, which is why the names were
extracted by pattern and why eight materials looked like they named textures
nobody shipped. They do not: read by offset, all 905 name a texture in
`Textures.lib`.

The diffuse colour is not decoration: `WATER`'s texture is a neutral grey
ripple and all of the blue is in its `#4d6aff`, and lava is a dull pattern
tinted `#b41e00`. 761 materials carry a diffuse other than white. The
**ambient alpha** is the only one that ever varies — 3138 of 3143 entries are
at 100, and the exception gives it away: `FIRESTORM` runs **0, 60, 80, 90,
95, 100** across its frames, which is a fade-in.

### How a material draws is in the archive directory

Nothing inside the record says how a material blends. The **directory entry**
does. Its first count field — where every other archive keeps an element
count — is a flags byte here, and it is the one `World3D.dll`'s loader
branches on: bit 1 into one field of the loaded material, bits 2 to 5 into
another, bit 0 into a local flag one record sets and bit 6 into one none does.

It takes five values, and they sort the library by how the material is drawn:

| flags | n | what it holds |
|---|---|---|
| 0 | 54 | opaque and lit. 52 of the 54 name a texture with **no alpha channel at all**; the other two name no texture |
| 2 | 417 | the ordinary lit skin — **3140 of the 3143** references from a model's wear land here, and 261 carry a specular colour |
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
at flags 0 against 74 elsewhere; a model's wear is 3140 at flags 2, with the
140 at flags 4 being bunker portals and instrument glass and the 10 at flags 8
being `PI_LIGHT`, `PI_TELE` and the bridge glows; `sky.wea`'s slots are 4, 5
and 8 and never 0 or 2.

The word *additive* used to be read off the data rather than out of the
engine. It is now out of the engine, with every link from a binary:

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
refuses takes the last one before it that the device does take, or 0 (`0x10046ad6`–`0x10046b2c`), so `SRCALPHA`/`ZERO`
is in no material's reach on any device.

**An effect sprite takes its material's mode as it is** — *read*. `CShade::RenderEffect`
translates the entry's index through the same table into its phase block's `+0x5c`
(`Terrain.dll:0x10028907`, the table at the shade's `+0xbfc`), the item builder copies the
block whole to the item's `+0x70` (`0x10028287`), and the item's render hands its `+0xcc` to
the render device's slot 6 (`0x100302d0`–`0x100302de`), `Ngi32.dll:0x10008680`, which sets the
record's five states. Nothing between overrides it. **Mode 0's record is `ONE`, `ZERO`,
`ALPHAFUNC` `ALWAYS`, `ALPHATESTENABLE` 0 and `ALPHABLENDENABLE` 0**: a sprite in it writes its
whole quad, the texels of alpha 0 too, and its alpha — where an effect's fade lands
([11-effects.md](11-effects.md#how-an-effect-sprite-is-coloured--read-and-measured)) — reaches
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
either ([11-effects.md](11-effects.md#type-10-is-a-lump-of-geometry--read-measured-and-seen)),
so the two agree: a stone is solid until its window shuts.

**The engine** drew a sprite of mode 0 or 1 alpha-blended, a stand-in, and a lump in its
material's mode, so its `NE_Gibs_Aln` chips were see-through. It now draws mode 0 opaque with
no alpha test and mode 1 `SRCALPHA`/`ZERO`, drops a texel of alpha 0 in every mode but 0, and
draws every lump in mode 0 (`parkan_render::sprites`, `parkan_world::fx::LUMP_BLEND_MODE`).

This is the field a renderer needs; the record's own class byte at +4, below,
is not.

### What a blended batch writes, and the alpha test's reference — *read*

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

*Measured*: the ambient alpha is below 1.0 on one material of 905, `FIRESTORM`
(its fade-in), and every foliage material — `FTREE1`, `HTREE1`, `GRASS`,
`ELKA`, `TF2` — carries 1.0. So **by its material a tree's leaves are an
ordinary item: they blend `SRCALPHA/INVSRCALPHA`, drop their alpha-0 texels and
write depth**, and a leaf drawn first hides the leaves behind it where its texels
are not clear. **The palm's are not ordinary all the same** — corrected
2026-10-03: the test's other arm is the batch word, and all 704 `TF2` batches
carry `0x100`, as every batch of 46 materials does, so a palm's leaves are filed
see-through in layer 5, write no depth, and lie over one another by the layer's
far-to-near order
([11-effects.md](11-effects.md#effect-sprites-are-drawn-far-to-near--read-and-seen)).
`TF2`, the palm's texture, has an alpha of 0 on 30,413 of its 65,536 texels and
255 on 21,113; `FTREE1` and `HTREE1` are 4-bit, 0 on 38% and 50%.

Not established: ~~where a batch word's 8 and `0x100` come from (the same
unwritten word the push-out reads, [24-motion.md](24-motion.md#not-established))~~
— the push-out's word is **read** to be the batch record's own first dword
([Materials are per batch](#materials-are-per-batch-not-per-face)), which
carries 8 on 633 batches and `0x100` on 2953; ~~whether the word `CShade`'s mesh
draw tests is that same dword~~ — **read**: the draw asks the mesh's slot 3 for
the batch record and takes its first dword (`0x1004501e`–`0x1004502d`), whose 8
sends the batch to the portal fade
([24-motion.md](24-motion.md#a-building-is-drawn-cell-by-cell-through-its-portals--read)),
so the 2953 batches carrying either — every one of the 633 carries `0x100`
as well, and 1430 more are two-sided `0x102` ones — are the ones tested;
~~which sort type each of the queue's layers is created with (`CreatePrimLayer`,
`0x10031760`, takes 0 to 5, and type 3 is `CCamDistSortLayerVB`, whose render is
`0x1003e1d0`), and so whether a layer's items are drawn in distance order~~ —
**read** for the layers that matter here: the types are the descriptors'
([10-sky.md](10-sky.md#the-dome)), so group 1's layers 6 and 7 are type 3, and
every effect sprite is filed in layer 6
([11-effects.md](11-effects.md#effect-sprites-are-drawn-far-to-near--read-and-seen)),
whose items are drawn far to near; ~~what a type-1, 2 or 5 layer does with its
items' order — the see-through surfaces' layer 5 among them — is not read~~ —
**read**: type 1, the see-through surfaces' layer 5, draws far to near as type 3
does, by each item's first vertex; types 2 and 5 draw as filed, and type 0 by
shared vertex buffer
([11-effects.md](11-effects.md#effect-sprites-are-drawn-far-to-near--read-and-seen)).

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
[24-motion.md](24-motion.md#ground-and-collision--read-and-measured).

An earlier search called the accessor unused, and how it missed is worth
keeping. It assumed only the modules that *store* a manager could call one —
`Terrain.dll`, in three object fields, and `AniMesh.dll` in one — and in those
it found calls through slots 1, 2, 3 and 6 and none through 9, even enumerating
**every** indirect call at that vtable offset (87). It never looked in
`Control.dll`, which gets a manager by `QueryInterface` into a stack local at
the moment it needs one, so a search of where the pointer is kept could not
reach it. See [../analysis/README.md](../analysis/README.md).

So a *renderer* that ignores the class byte loses nothing measurable — the
simulation does not — because the only distinction it draws that a renderer
would act on is which materials carry the
ground's second track, and **all 43 of those have a class below 5 while no
material above it has a second track at all** — the track count says it
already.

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

### The second count is animation tracks, not layers

The second `uint16` counts **animation tracks**, not texture layers, which is
what an earlier draft called it. The engine caps it at 20 with the message
*"Too many animations for material."*, and each track is a flags word, a key
count, and one 6-byte key per keyframe: the entry to show, when to show it,
and a word that is zero on all 3147 shipped keys. Playing a track walks its
keys and interpolates the two entries that bracket the clock — which is why
an entry is a whole `D3DMATERIAL7` and not just a name.

So the counts read the other way round from the old guess. `WATER_M` is one
track of ten keys 200 apart, and `WATER_BOT` is **two tracks of one key
each**. 860 materials have a single track, 43 have two and two have eight.

Every one of the 102 tracks across the 45 materials that have more than one
holds a **single key, and track *i* names entry *i***. So the extra tracks are
not later frames — they are alternative renderings of the same surface, and
the caller picks one:

- the **43** two-track materials are the ground, and track 1 is the `M` twin
  the landscape lays over the base as a second texture stage — see
  [03-terrain.md](03-terrain.md#who-asks-for-track-1--read-and-measured);
- the **two** eight-track ones, `B_LBL_01` and `R_LBL_01`, are the clans'
  signs: each names cells 0, 6, 5, 4, 3, 2, 1 and 7 of the one sheet `PG27` on
  its tracks 0 to 7. They are not a blue and a red sheet, as an earlier draft
  had it: both name `PG27.0`, and they differ in their diffuse, `#cdcdcd`
  against `#e6e6e6`, and their specular, `#0a0a0a` against `#818181`. `B_` is
  on buildings and `R_` on robots
  ([below](#who-picks-an-object-meshs-material-track--read)).

See `openparkan/materials.py`.

### Who picks an object mesh's material track — *read*

An object mesh does not fetch its materials itself; `CShade` does, and the
mesh tells it which track. At the start of a draw (`AniMesh.dll:0x10014b30`,
interface `0x18` slot 11) the mesh calls `CShade::StartMeshRender`
(`Terrain.dll:0x100437c0`, at `AniMesh.dll:0x10014e0a`) with a material
manager and a track; `CShade` keeps them at `+0xcb8` and `+0xcbc` and passes
the track to the manager's slot 5 (`Terrain.dll:0x100454e6`) or slot 3
(`0x10045521`) for every batch.

**The track is the clan's sign** — *read*.

- **Where the draw gets it.** The mesh asks its object's `ILifeSystem` slot 15
  (`AniMesh.dll:0x10014dee`; the interface is at the mesh's `+0x30`, taken by
  `QueryInterface` 0x16 at `0x10007048`). Slot 15 answers the control system's
  `+0x554` (`Control.dll:0x10008800`). Nothing else is read at draw time: a
  mesh wearing another surface draws track 0 instead (below).
- **Who writes it.** The constructor sets it to 0 (`0x100070d1`), and
  `ILifeSystem` slot 16 (`0x10008810`) is its only other writer: the setter's
  address is held in three tables, slot 16 of the system's three `ILifeSystem`
  vtables (`0x1003b59c`, `0x1003b888`, `0x1003d254`), and nowhere else.
  ~~No caller of slot 16 has been found~~ — **read**: it has three, all in
  `iron3d.dll`, each on the `ILifeSystem` a unit or building record keeps at
  its `+0x48`.
  - **A building record's step** (`0x10033020`, at `0x10033072`) writes it
    first thing, before its first-run gate: the clan record's `+0x14` of the
    clan the record holds at `+0x24`. The game frame runs the step for every
    building record (`0x1005eaa0` → `0x1007db30`). In a network game it runs
    only the player's own clan's (`0x1007db57`; [below](#in-a-network-game-and-after-a-load--read-and-seen)).
  - **A unit record's takt** (`0x10075680`, at `0x10075727`) writes the same
    word each game frame (`0x1007d6e0`), once past its dead check.
  - **A unit record's bind** (`0x10074d30`, slot 3 of the record's vtable
    `0x100e64d0`) writes the record's clan **index** as both the owner word
    (slot 10, `0x10074d99`) and the track (`0x10074da0`). The takt replaces it
    with the sign on the next frame.
- **The value.** The clan record's `+0x14` is the clan's sign, the index of
  its emblem on the HUD
  ([25-sensors.md](25-sensors.md#the-unit-markers-layout--read-and-measured)).
  A single-player game gives clan *i* sign *i* as a mission **starts**
  (`0x100a2420`); a network game takes each from the session's table
  (`0x100a23e1`). So in the campaign the track is the clan's index, and the
  two words the question could not tell apart are the same number — until a
  save is loaded ([below](#in-a-network-game-and-after-a-load--read-and-seen)).
- **A track a material has not got is track 0.** Both of the manager's fetches
  compare the track with the material's count and take 0 at or past it, or
  below 0 (`World3D.dll:0x1000322f`, `0x10003709`). So a sign changes only a
  batch whose material has that many tracks, and every one-track skin draws
  the same for every clan.
- **A capture changes it** — *read*. Both writers take the sign from the clan
  the record holds, every frame, and a capture rewrites that clan: a building's
  at `0x10033012`, in the owner change `0x10032fd0`
  ([27-ownership.md](27-ownership.md#capture--read)); a unit's through the
  record's slot 2 (`0x100355a0`, called by Enter at `0x10072035`). The next
  frame draws the new clan's sign.
- **A unit is one mesh**, its parts merged into it
  ([How parts attach](#how-parts-attach)), so a turret's sign is the unit's.
- **Scenery keeps 0** (*inferred*): the three writers are a building record's
  and a unit record's, and a placed tree or rock has neither. How the records
  are made was not read here.

**How the callers were found, and why they were missed.** Slot 16 is reached
only through a pointer an object answered `QueryInterface` with, which a
search that starts from a stored global cannot follow.
`analysis/slotcalls.py` lists every `call [reg + 0x40]` in the install, 116
of them, and keeps those whose receiver was loaded from a field a
`QueryInterface` for 0x16 fills, or that sit in a function that asks for
0x16: 10 sites. Read one by one, three are the writers above, and the other
seven are calls on another object in a function that also asks for the
interface. The control is slot 10, the owner word's setter: the same search
over the 223 calls at `+0x28` finds `MBehaviour::Capture`'s three
(`Behavior.dll:0x10008f7b`, `0x10009058`, `0x100090c3`) and the bind's
(`iron3d.dll:0x10074d99`). No `jmp [reg + 0x40]` or register call reaches the
slot either (one `jmp` at that offset, on a `this` in `ecx`).

**What wears a sign** — *measured*, `openparkan verify`'s `check_insignia`:

| material | tracks | batches | meshes |
|---|---:|---:|---|
| `R_LBL_01` | 8 | 108 | 42: 23 turrets (`turrets.rlb`), 12 chassis (`bases.rlb`: `R_B_01`–`04`, `R_L_02`–`05`, `R_M_01`–`04`), 7 scenery (`s_tree_60`–`65`, `68`) |
| `B_LBL_01` | 8 | 37 | 19 buildings (`fortif.rlb`) |
| `L00`, `L18`, `L23` | 2 | 4 each | one scenery mesh, `s_tree_80` |

- Those 157 are all of the 15153 batches, in 435 object meshes, that draw a
  material with more than one track. The other 40 two-track materials are in
  no object batch.
- **329 of the 361 robot assemblies** carry `R_LBL_01` in a chassis or a
  turret, **48 of the 76 buildings** `B_LBL_01`, and **0 of the 21 heroes**
  either.
- The 29 missions place 133 such buildings of 167, owned by clans 0 to 4 as
  44, 57, 25, 6 and 1, and 209 such robots of 254, as 43, 125, 29, 10 and 2.
  None of the 42 placed heroes wears one.
- A mission has at most 6 clans, against the sheet's 8 cells.
- Ten placed scenery objects wear `R_LBL_01` (`s_tree_60` three times, `61`,
  `62` and `65` twice, `68` once): track 0, the arrow, by the rule above.
  `s_tree_63`, `64` and `80` are placed nowhere.

**Seen**, each emblem in the diamond its quad is cut to:

- **A building wears its owner's.** In "Let's Play - Parkan: Iron Strategy,
  Part 6.5" (9SBZOCWv_vE) on C03 M02, Enemy 1's Medium Mine wears cell 6, a
  wedge over two leaves, which reads as a filled triangle over a bar from
  afar: track 1 (37.4 s). The player's Small Bunker wears cell 0, the arrow
  (2:15). Campaign 02's Outpost, the enemy's on C02 M01, wears cell 6 too
  ("Part 3", UfyUzq8k2kY, 1:22).
- **A unit wears its clan's.** The vacant LWW-2 Warrior of C03 M02 (`32_l_pl`,
  the neutral clan 3) wears cell 4 on its turret, a disc low in the ring,
  track 3 (Part 6.5, 3:37, from 25 m).
- **A capture changes it.** In the first run of the same mission the same
  placed warbot wears the arrow, cell 0, once the hero has taken it with Enter
  and stepped out again ("Part 6", -yNnsqudMzw, 7:30, from 16 m, its panel
  reading *[searching]*). Before the capture that run shows it only from the
  front, where the turret's sides do not show (7:04–7:09).
- ~~**Not seen**: a captured building's emblem. No frame in the passages looked
  through shows one legibly (Part 6 at 8:21–8:26 and 53:30–54:20, Part 6.5 at
  2:16–4:10 and 20:00–22:35, Part 5 at 7:50–10:20, Part 4 at 2:20–3:50,
  26:14–27:30 and 38:00–41:30).~~ — **seen**, where those passages did not
  look. **A captured building wears its taker's.**
  - "training mission 4 teleport" (xoPlGMdKVSY), C00 M04: the neutral clan 1's
    Large Factory (`lplant01`, `fr_b_plant`) wears cell 6 in the briefing
    (0:36, the sign on its roof slope face on). The player's flyer takes it at
    2:55.5, and from the ground at 59 m it wears the arrow, cell 0 (5:22.3,
    5:23.3). The recording has no load between: no black interval from 1:09 to
    7:05.
  - "Tricky Tellus mission 3 Unstable equilibrium" (CxlS0fqCI5M), C01 M04:
    the enemy's Small Outpost (`shang03`) wears cell 6 in the briefing
    (0:29–0:31), is taken at 13:25, and wears the arrow at 14:29–14:30.5 from
    120 m. This recording was not checked for loads.
  - The two cells cannot be mistaken for each other from the wrong side: cell
    6's middle is dark and cell 0's pale. Both were set against each cell
    laid on the building's own `B_LBL_01` quad through its texture
    coordinates.

#### In a network game, and after a load — *read*, and *seen*

**In a network game a building of another clan is never signed** — *read*.
The frame's walk over the building records (`iron3d.dll:0x1007db30`) reads the
game's `+0xe4`, and with it set steps a record only when the clan at its
`+0x24` is the player's, the mission's `+0xad0` (`0x1007db57`–`0x1007db64`).
The step is the one caller of slot 16 a building has
([above](#who-picks-an-object-meshs-material-track--read)), so nothing else
signs it: not a message from its owner, not the host, not the object's own
takt.

- On each machine the control system of a building that is not the player's
  keeps the constructor's **0**, and draws track 0 — or keeps the sign of the
  last frame the player held it (*derived*).
- A capture there travels as `GMSG_CHANGE_OBJECT_OWNER`, whose handler calls
  `Capture` ([27-ownership.md](27-ownership.md#capture--read)), and `Capture`
  sets the owner word, slot 10, not the sign.
- **Units are signed everywhere.** The walk over the unit records
  (`0x1007d6e0`) has no such test: it calls the takt for every record whose
  owner word is not `0xfffe` (`0x1007d7c8`), and the takt writes the sign
  (`0x10075727`).
- The signs themselves come from the session: its table as the game is set up,
  a joining player's record after, and the player's own from the parameter
  block ([below](#in-a-network-game-and-after-a-load--read-and-seen), every
  store).

**After a load every clan's sign is 0** — *read*, and *seen*. The loop that
gives clan *i* sign *i* is in the mission's set-up, `0x100a1f90`, and the level
calls that only on a **fresh start**: with the parameter block's `+0x154` set
(`0x100a1e24`–`0x100a1e81`). With it clear the level calls the save's loader
instead (`0x100a2bd0`, [17-saves.md](17-saves.md#loading--read-and-seen)).

- **The record is made with 0.** The mission's constructor builds nine clan
  records of `0x68` bytes at its `+0x724` (`0x100a120b`–`0x100a1219`, the
  vector constructor handed `0x10038c40`), and that constructor zeroes `+4` to
  `+0x20`, the sign at `+0x14` among them (`0x10038c70`).
- **The loader leaves it.** It fills each record from the mission's clan
  through `0x10038ea0` (at `0x100a2f23`), which the fresh start calls too
  (`0x100a2095`) and which stores `+4`, `+8`, `+0xc`, `+0x20` and the name at
  `+0x24`; and it stores the save's one word of the record at `+0x10`
  (`0x100a3101`). Of its 16 stores through a register that is the only one
  into a clan record's own words, and a save holds no sign.
- **Every store into the field** is then the constructor's and eight more:
  - the fresh start's (`0x100a2420`), the one a single-player game reaches;
  - seven behind the network game's flag or its session: the session table's
    (`0x100a23f2`, `0x100a25e2`; and `0x100a3bbd`, `0x100a3c05` in `0x100a36a0`,
    the set-up a fresh start runs in place of `0x100a1f90` when the block's
    `+0x156` is 1), a joining player's (`0x10060029`, `0x10060057`), and the
    player's own from the block's `+0x104` (`0x1005e6d8`).
- **How they were found**, since the first sweep missed three. The sign is at
  the mission's `+0x738 + 0x68 i`, and `iron3d.dll` has 13 operands with the
  displacement `0x738`: five stores, the two writers' reads (`0x10033059`,
  `0x10075712`), two more reads (`0x10073a83`, `0x10073d08`) and four on another
  class's member at that offset. But a record is also reached by its own
  address, `+0x724 + 0x68 i`, and then the sign is `[reg + 0x14]`: of the 112
  operands with the displacement `0x724`, 59 are a `lea`, and three of those are
  followed within thirteen instructions by a store at `+0x14` through the
  register. Of the 21 routines beside the record's constructor
  (`0x10038c40`–`0x100396ff`) only the constructor stores at `+0x14`. A
  record's address parked in a local and stored through later would still be
  missed
  ([09-method.md](09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them),
  "the wrong coordinates").
- **Seen.** In "Let's Play - Parkan: Iron Strategy, Part 2" (LjjOqRyCV7o) on
  C01 M04 the enemy's Medium Factory (`mplant01`) wears cell 6 at 2:55 and
  5:19, before any load. The player loads at 6:32.5, and at 7:21 the factory,
  the enemy's by its red gear on the map, wears the **arrow**, track 0; again
  at 11:27, after what a contact sheet shows as a second load at about 9:03.
- The emblem on the HUD reads the same field, so after a load every clan's is
  emblem 0 (*derived*; not looked for).
- Every sighting above of a clan's own cell is on a fresh start, and so is the
  captured warbot's (Part 6, the mission's first run) — ~~not re-checked for a load
  before it~~, **checked** 2026-12-18. Part 6 starts the mission from the campaign's
  list (*THE FLAME OF LOGY*, *The Convoy* chosen at 0:34), and between its loading
  screen and 7:50 no load comes: the game area's mean brightness, every frame at
  60 a second, falls to a loading screen's (under 22 of 255) only on the mission's
  own load (0:40–0:48) and at three black cuts of the briefing (1:26.7, 1:40.5,
  1:47.8), all before play begins at 1:52. The same measure finds Part 2's quick
  load at 6:32.4–6:33.0 (its least 16.2), the control. So the arrow at 7:30 is the
  taker's own sign on a fresh start: the hero's clan 0, whose sign the fresh start
  makes 0 (`0x100a2420`), handed to the warbot with the clan by the capture
  (`0x100355a0`), as it is to a building. The engine does the same: a captured
  unit's `insignia` is its new clan's index. The other recordings were not swept
  for loads.
- **The engine** keeps a clan's index as its sign across its own load
  (`parkan_world::Play::insignia`), which the game does not.

**The manager** is the mesh's own (`+0x24`, `QueryInterface` 0xd, taken at
`0x10007022`) — unless IAnimation slot 27 (`AniMesh.dll:0x10005970`) has given
it another. Slot 27 takes a face reference, asks the object that owns the face
for *its* manager (`0x100059e3`, into mesh `+0x204`) and keeps the face's
material handle at `+0x208`. From then on the mesh draws every batch in that
one material (interface `0x18` slot 3, `0x10013595`) with the owner's manager
and track 0 (`0x10014ddf`: a handle other than −1 skips slot 15). A reference
with no face puts the mesh's own manager back and the handle to −1
(`0x10005993`).

~~Who calls slot 27 is not established~~ — **read**: the ground contact, and
it is what camouflage looks like.

- `Control.dll`'s ground contact (`0x1001a450`, the control system's slot 24,
  run for an agent of kind 4,
  [24-motion.md](24-motion.md)) calls it at `0x1001a95d` on the system's
  `+0x20`, its interface `0xb` (taken at `0x10007912`).
- It has one other caller, the mesh itself: its set-up hands its own slot 27
  an empty reference (`AniMesh.dll:0x100070ae`, the zeroed `0x10026008`),
  which is what first puts the handle to −1.
- These two are all `analysis/slotcalls.py` finds. The address `0x10005970`
  is held in one table, the mesh's vtable `0x1002057c`, and of the 54
  `call [reg + 0x6c]` in the install two are on a pointer that may be
  interface `0xb`. The control: the same search for that interface's slot 16
  finds `Effect.dll:0x100061ce`, on the interface an effect keeps at `+0x1c`.
- The contact asks for the system's first class-10 item, the detection shield
  (`0x1001a903`), and that item's state, property `0x600`. When the state
  reads **`0x1000`, camouflage on** (`0x1001a923`,
  [25-sensors.md](25-sensors.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again--read-and-measured)),
  the reference is the contact's `+0xa4`, the world face under the machine.
- Otherwise it is the empty reference at `0x10046338`, which undoes it.
- So **a camouflaged machine is drawn in the material of the ground it stands
  on**, every batch, sign and all, and in its own skin again when the shield
  is switched off. The names say so: `CMD_CAMOUFLAGE_WEAR`,
  `CIS_CHAMELEON_INV`, `VOICE_CHAMELEON_SYS_ON`.
- ~~*Not read*: which of the face's two layers the handle names (the world
  face's `+0x74`), and what a machine standing on a building's floor wears.
  *Not seen*: no recording looked at shows a machine with its camouflage on.~~
  — **read**, and **seen**: the face's first material, the floor's batch's own,
  and the hero of training mission 1 from outside
  ([below](#what-a-camouflaged-machine-wears--read-and-seen)).

#### What a camouflaged machine wears — *read*, and *seen*

**The face** slot 27 takes is the five-word record a world query answers with:
an object, a node and three words more. It is empty when the object is 0, the
node −2 or any of the three −1 (`AniMesh.dll:0x10005979`–`0x10005991`), which
is the record a search that met nothing leaves. The ground contact hands on the
one it holds at `+0xa4` (`Control.dll:0x1001a92d`–`0x1001a95d`).

**The material is what the world answers for that face.** Slot 27 asks
`CWorld::GetWorldFace` with 8 (`Terrain.dll:0x10024d70`, at
`AniMesh.dll:0x100059b8`) and keeps the answer's `+0x74`. That word is the
`+0x34` of what the face's owner answers from interface `0x18` slot 3
(`Terrain.dll:0x10024dd3`, `0x10024e2e`–`0x10024e31`):

- **The landscape's is the face's first material** (`0x100200d0`). Its `+0x34`
  is a copy of its `+4`, the fetched record's `+0x18`
  (`0x1002025c`–`0x10020271`), and the fetch fills that from byte 4 of the
  file's face, the low byte of word 2 (`0x1001add0`–`0x1001adeb`). The second
  material, byte 5, goes to the record's `+0x58` (`0x1001adf1`–`0x1001ae06`)
  and no further. Nothing is mixed: a face under a second layer at full alpha
  still gives the first.
- **A building's footing gives slot 0.** The faces its insertion lays between the
  two contours are landscape faces like any, and the insertion writes each one's byte 4,
  tex1, as 0 (`Terrain.dll:0x1000d9c4`,
  [03-terrain.md](03-terrain.md#what-a-basement-face-wears--read-and-measured)): a machine
  standing on one wears the map's layer-1 slot 0, on Tut_2 `B_S0` on `B_FOUND.0`, a grey
  concrete. The pieces of the faces the outer contour cut keep their own face's pair.
- **A mesh's is the struck batch's own** (`AniMesh.dll:0x100134d0`): the
  node's wear base with the batch's material byte (`0x100135c8`–`0x100135ce`).
  So on a building's floor, a bridge's deck or another machine it is that
  batch's material, fetched through that object's own manager (`0x100059e3`).
- **A building hands the face on to its mesh.** Its own slot 3
  (`Terrain.dll:0x10056c10`, table `0x1009b4ec`) is a call of slot 3 on the
  interface it keeps at `+0x1c` (`0x10056c2d`), so a floor answers as a mesh
  does.
- It is the word the ground contact reads the surface from
  (`Control.dll:0x1001aaee`,
  [above](#the-class-byte-is-the-grounds-surface-id)), so a machine wears the
  material whose dust it raises.

**The draw swaps one word of each batch.** The mesh builds a batch's
descriptor in `0x100134d0`, and with a handle set its `+4`, the material, is
the handle in place of the batch's own (`0x10013595`–`0x100135b2`). The batch's
flags, its vertex and index ranges and its second byte, at `+8`, are as they
were. So:

- **every batch takes it**: hull, guns, the fifth slot's cockpit, the lights
  and the sign;
- **the texture coordinates and the normals are the mesh's own**: the ground's
  texture at the model's scale, shaded as the machine is;
- **track 0**, the sign not asked for
  ([above](#who-picks-an-object-meshs-material-track--read));
- a batch keeps its own flags, and what the material's alpha and blend decide
  is now the ground's.

**No face, no camouflage.** An empty record puts the mesh's own manager back
and the handle to −1 (`0x10005993`). A flyer's contact holds the face its
ground search finds below it, so it wears that in flight (*seen*, below).

**What turns it off is the shield's state**, and what turns that is in
[25-sensors.md](25-sensors.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again--read-and-measured):
the key, a power level that no longer covers the shield's plain draw, and for
the AI its engagement check and every new task. The contact asks for the state
and nothing else (`0x1001a923`): not the shield's value 3, which is 0 on a MK1.

**Seen**, with the HUD's third indicator lit
([35-hud.md](35-hud.md#the-indicators--read-and-seen)):

- **From outside.** "training mission 1 line of fire" (9wNogdbFvec), 3:38.4
  to 3:40.4, the outer camera on the hero. Launcher tube, shoulder pods, torso,
  arms, legs and feet are all in the island's olive grass and nothing of the
  silver and blue skin shows. The figure is opaque, its silhouette whole against
  the sky, and its faces are shaded each by its own normal. The mottling is
  finer than the ground's beside it and turns with each part. The cyan and red
  lights of its own skin are gone. At 3:40.43, the indicator out, it is in its
  own skin, whole and at once.
- **The view's own geometry takes it.** In "Let's Play - Parkan: Iron
  Strategy, Part 1" (9_rcJkRzgZQ) the gun bar across the bottom of the cockpit
  is cyan, white and pink through 12:32.90 and olive from 12:32.95, the frame
  the indicator lights.
- **It follows the ground.** The same bar is olive over grass (12:36–13:16),
  orange over sand (13:20, 13:24) and sand-brown (13:28).
- **On a floor it takes the floor's, face by face.** Part 1 on the bunker:
  grey-lilac stripes, dark purple, lilac-grey (13:29–13:31). Part 2
  (LjjOqRyCV7o), a boarded flyer inside the factory: green, grey-brown, bright
  green, the yellow and white hazard stripes, red-brown (3:03–4:06).
- **A flyer in flight wears the ground under it** (Part 2, from 2:21; Part 4,
  Qqs8_i9IeUU, 2:38–3:36).
- **Firing and being hit do not put it out.** "Tricky Tellus mission 2"
  (1X-DyyPw0_w): the indicator is lit in all 725 samples from 1:20.5 to 7:33.5,
  through the fights at 1:33–2:15 and 6:51–7:15.
- **On a MK1 shield too** (*inferred*). Part 2's flyer is the only one clan 0
  has on C01 M04, `13fly1`, whose shield is `i_dsh_l_df`.
- **On an AI's machine**: two of the player's wingmen in training mission 1, at
  242 to 245 s, both on a MK1
  ([25-sensors.md](25-sensors.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again--read-and-measured)).
- ~~*Not seen*: a camouflaged machine from outside on a floor or a bridge~~ — **seen**
  2026-12-20, on a building's footing. In "training mission 2 The constructor"
  (VUOXXTEuxeQ), 331.75 to 336 s, the LFW-2 Warrior the hero has just stepped out of,
  *[no order]*, 13 to 18 m off, is grey and dark all over and nothing of the vivid blue and
  yellow of its own skin shows, which it wears at 248.0 leaving the factory, 32 m off: its
  turret's front (22, 24, 25) at 332.0, and at 332.75 its hull's side (27, 25, 24), its upper
  slope (45, 45, 48) and its nose (35, 32, 34), the colour across them never more than 4 to
  14 levels from grey. Its two lamps' glare stays, as the hero's streak does. It wore
  camouflage while the player flew it (the lamp lit from 256 to 331.5 s), and a machine let
  go keeps its shield as it stands
  ([25-sensors.md](25-sensors.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again--read-and-measured)).
  - **It stands on the Outpost's footing, and wears `B_S0`.** Its altitude reads 11, the
    island's ground at 151.67 under its origin 9.30 up
    ([39-boarding.md](39-boarding.md#against-the-recording--seen)); the hex plates its
    cockpit looks down at as it sets down (328–331 s) are the Outpost's own deck ahead of
    it. The radar fixes the rest: south on the left and north on the right of the hero's
    disc as it steps out, so the hero looks west at the bot, as the exit's first place, due
    +x, has it; its target figure reads 13 m as it lands 3 m up and 14 m at 332.0, against
    14.4 m from the exit's place standing. The engine sets it down there, at (1312, 765),
    south-east of the Outpost and inside its outer contour, on a face of the footing.
  - **openparkan drew it in its own skin** there: a footing face is no piece of a map face,
    and the dress asked only a map face's or a solid's. Now it wears the footing's slot 0.
    From the exit's place at the recording's hour (the sky's clock moved on by a probe, not
    kept), its pixels, found against the same frame in its own skin, are **(29, 31, 38)**,
    median luminance 24, 13 levels from grey, where its own skin was (40, 39, 73), 67 from
    grey: the recording's grey within 8 levels, the engine's a little bluer, at about
    10:09 on Tut_2's clock, 325 s into the mission
    (`mission_02s_camouflaged_flyer_let_go_on_the_outposts_footing_wears_its_foundation`).
    The hero stepped out 13 m east, past the footing's edge, wears the island's `L11`.
  ~~*Not seen* still: **any enemy in the ground's texture**~~ — **seen** 2026-12-20, where
  the read says to look: on *Interception*'s convoy, in "Let's Play - Parkan: Iron Strategy,
  Part 7" (SClHxo5ydjQ), at full size and 60 frames a second.
  - **Where the read points.** An AI unit asks for camouflage when its radar holds a hostile,
    none within 150 m, and its guns have been still 10 s
    ([25-sensors.md](25-sensors.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again--read-and-measured)).
    Every enemy unit the campaign places after training mission 1 carries a detection shield
    but *Brute Force*'s lobster, an animal, and a MK1 wears the ground as well as any; so the
    design rules none out, and the moment does. Its radar finds the hero uncamouflaged to
    0.968 of its range (242 m for a 250 m radar, 678 m for a 700 m one) and camouflaged to
    0.374 (0.333 for `41hero`): under
    150 m for every radar up to 400 m, so against a camouflaged hero alone only the 450 m to
    700 m radars of C01 M03, C02 M01 and every mission from C03 M01 on ever hide. And an armed
    one mostly fires from as far as it finds him: of the 119 armed placements whose rounds
    `units` reads (it reads none of the four monsters' turrets), 110 reach past their radar's
    find of an uncamouflaged hero, so its window is the few seconds between finding him and
    its first shot, and the 10 s after a fight goes quiet. Only three placed enemies with a
    shield have no gun: training mission 1's spider `tut1_e1` and *Interception*'s two transports `34tbwlk1`
    (a 700 m radar, a large MK4 shield); the five dummies have neither. Those never fire, so
    they hide whenever a hostile is between 150 m and their radar's find, from the mission's
    tenth second on.
  - **Seen.** At 144.5 to 147 s the hero, his third lamp dark, walks at the two transports
    across the red plain, his target panel on the one he targets reading 198 m at 143.0 s,
    151 m at 146.0 and 149 m at 146.1. Both are in the ground's rock: brown and textured as the slope
    behind them, grey stone under the lilac flash at 144.8–145.1 s, the targeted one's cargo
    box (57, 10, 6) at 146.567 against the ground under it, (62, 11, 7). **Each turns to its
    own blue, orange and purple whole, from one frame to the next**: the targeted one at
    146.583 s, (85, 18, 23), 0.53 s after its panel passed 150 m, at 142 m; the other at
    146.983 s, (88, 24, 28) from (64, 13, 11). Two checks of their own, as the read has them,
    and as the training wingmen turned 0.5 s apart. At 151.5 s and after, fought at 4 to 47 m,
    both are in their own skin. `tut1_e1`, which the rule hides at training mission 1's 201 m,
    stands behind the cliff, its marker in the rock (239–257 s).
  - **The sweep before it** found nothing, and could not have: every keyframe of the twelve
    4K Parts, one each 5.07 s, 4,239, with its lamp row read (2,619 carry the HUD, 302 the
    third lamp lit, all views from a cockpit), and the seven `.mkv` recordings twice a second,
    6,607 samples; an enemy 150 m off is a few pixels at the size swept, and an armed one's
    window a few seconds.
  - **openparkan does it**
    (`interceptions_transports_wear_the_ground_while_the_hero_is_past_150_metres_and_drop_it_inside`):
    the escorts sent off, the hero 220 m north, both transports wear the map's `L20` by the
    mission's twelfth second, and with him set 100 m off each takes its own skin at its own
    check, 1.3 and 2.3 s on.

  ~~*Not established*: what the dark patch with a white highlight is, where the
  hero's backpack lights sit, in every camouflaged frame of training mission 1
  — *narrowed* 2026-12-20 (below) to the deflector's box alone: the streak is an
  effect's sprite openparkan draws there too.~~ — **read**, and **measured**
  2026-12-20: the box wears the ground's material as every batch does, and is dark
  because its faces turn down from a sun 56° to 60° up; openparkan draws it so at
  the recording's hour ([below](#what-a-camouflaged-machine-wears--read-and-seen),
  "Why the box is dark").
  ~~And what puts it out in Part 1 between 13:32 and 13:36, at the bunker's
  pod~~ — **narrowed** 2026-12-18 (below): not the pod, nor the capture; and
  2026-12-20 not the power test, and nothing but the player's own key reaches a
  hero's shield (below, "Which it was").
- *Measured*, for that patch: the training hero (`tut1_p`: `r_h_02` and
  `o_tur_ha_02`) draws 164 batches, **none** with a lightmap byte, so no baked
  light stays over the ground's material; **37** of the turret's 133 carry
  `0x100` in their word, 36 of them `NH_GLS`, and the swap leaves a batch's
  word as it is. ~~Whether the patch is one of those is not established~~ —
  **measured** 2026-12-18, **it is not**. The model faces +y (its feet reach
  0.33 forward and 0.27 back). The 18 of the 37 on the turret's level-0 upper
  body (`B_Up_m1o1`, batches 8 to 25) are the canopy's glass, their centres
  at y −0.06 or more and every normal's y +0.16 or more: none faces back, the
  ones at the sides turned out by |x| 0.5 to 0.88; the Eye's one `DEFAULT` faces up; the other
  18 are the same glass in the lower levels. The patch is on the hero's back,
  seen from behind at 3:38–3:40, and what the turret has there is the radar's
  `NH_RADR1` (batch 28, 4 triangles, centre y −0.39, z 0.97, normal
  (0, −0.70, 0.46)) and the deflector's `NH_DEFL1` (batch 26, 8, y −0.42,
  z 0.46), neither flagged, their (u, v) spanning their textures as the
  hull's do. ~~What draws them dark under the ground's material is not read.~~ —
  **read**: their faces' slope under a high sun (below, "Why the box is dark").
  *Narrowed* 2026-12-20, the engine's camouflaged hero **set against the patch**:
  openparkan draws the hero from the outer camera off screen
  (`--sight-level --tap 2:SCAN_H --outer 1 --screenshot`, below), from behind and beside
  it, as training mission 1 has it at 218.6–220.3 s. Three things of the patch part. The
  **white streak** is an effect's sprite at the back box's edge beside the launcher's tube:
  openparkan draws it there too, the same with camouflage on and off, and in neither is it
  in the ground's texture. The **piece above** the box, with the radar's cell, takes the
  ground's texture in both, the recording's olive (109, 105, 44), its luminance spread 14.5
  over 35 × 35 pixels at 218.8 s. The **box** itself, the deflector's, does not in the
  recording: it is dark and flat, (19, 18, 8) with a spread of 1.9 over 26 × 40 pixels in
  the same frame, and no cyan of its own skin shows; openparkan draws it in the ground's
  texture like the rest, as the read has every batch. ~~What keeps that one box out of the
  ground's material, and dark, is not read: its node, `Defl_m1o1`, carries the mesh flag
  `0x10` as the radar's `Radar_m1o1` above it does, and both are the turret's, so neither the
  flag nor the mesh tells them apart. The engine is left as read.~~ — **read**, and
  **measured** 2026-12-20: nothing keeps it out; it is the ground's material turned from the
  sun (next).
- **Why the box is dark** — *read*, and *measured* 2026-12-20. **It wears the ground's
  material, as the read has every batch.** The descriptor the draw asks of the mesh for each
  batch (`Terrain.dll:0x1004501e`, slot 3 of interface `0x18`) takes the handle in place of
  the material before it reads anything of the node (`AniMesh.dll:0x10013595`), and the
  mesh's walk over its nodes passes over a node flagged 1 alone (`0x10014e57`): no flag
  `0x10`, no node's own material, and no draw of the deflector's by another path enter it.
  **What darkens it is which way its faces look.** Both nodes stand in their rest pose
  unturned on the torso, which only yaws (`Turn_m1o1`; the pitch channels move the arms and
  the guns). The deflector's face a camera behind the hero sees leans back at the top, its
  normal (0, −0.92, −0.38), 22° below level; its sides, (±0.63 to ±0.73, −0.61 to −0.72,
  −0.30), and its bottom, (0, −0.30, −0.95), look further down. The radar's faces look up:
  (0, −0.82, 0.57) and (±0.73, −0.58, 0.35).
  - **The sun is high at that hour.** Training mission 1's day is 15 minutes long and its
    clock opens at 1:30 (`sky.ske`); the briefing fills 5.5 to 35.5 s of the recording, so
    218.8 s of it is 183 to 213 s into the mission, 6:22 to 7:10 on the clock, and the sun,
    up from 0:30 to 14:30, stands 0.42 to 0.48 of its way, **56° to 60° high**
    (`openparkan.sky.body_direction`). A face like the box's back takes at most 0.13 to 0.20
    of it, at the one heading that turns it to the sun, and the radar's up to 0.92.
  - **So the box shows the scene colour's floor.** The sky's slot 20 is (40, 40, 40) through
    the day, and the olive grass at the hero's start is `L00` (what the engine's hero wears
    there, below), white diffuse and no ambient (`Material.lib`), on `L00.0`, whose mean is
    (102, 99, 37): an unlit face in it is 0.157 of that, **(16, 16, 6)**, and the recording's
    box is (19, 18, 9). The radar's piece, lit, shows the texture whole, (109, 105, 44).
    Which face the recording's hero stands on at 218.8 s was not read; its lit colour is
    `L00.0`'s within 7 levels.
  - **Flat because it is dark.** The ground's texture's spread of 14.5 at full light is 2.3
    at the floor; the recording's flattest 26 × 40 windows on the box read 1.4 to 2.2.
  - **The same frame's other faces turned from the sun are as dark and as flat**, the
    control: the radar head's back, (14, 14, 5) with a spread of 2.4 over 22 × 26 px, and the
    right hand's, (19, 15, 10) with 1.2 over 26 × 30.
  - **openparkan draws it so** (*measured*). The frame the last round set beside the
    recording was the mission's first second, the sun still 2° under the horizon (its arc
    starts a tenth of a turn below and has gone 7% of the way), where the radar's piece was
    dark too, (42, 22, 12). With the sky's clock moved on to the recording's hour, 182, 200
    and 212 s (a probe, not kept), the hero on the olive ground at the start turned to 0 and
    to π/2, and each batch's pixels found by drawing it again in its own skin, the box's
    flattest 26 × 40 is **(16–20, 16–20, 7–9)**, spread 2.3 to 5.7, and the radar's piece's
    35 × 35 **(99–124, 95–119, 37–54)**: against the recording's (19, 18, 9) and
    (109, 105, 44). At the eight headings by eighths, at 200 s, the radar's piece is lit at
    four, (98–125, 94–120), and dark at two, (21, 20, 7), and the box is never lighter than
    (38, 37, 22). **The engine was right**, and nothing in it changed.
- **What puts it out at the bunker** — *measured*, narrowed 2026-12-18, Part 1
  (9_rcJkRzgZQ) sampled ten times a second. The third lamp's mean over its icon
  falls from 96 to 63 between 13:35.0 and 13:35.5 while the repair lamp, the
  control, holds at 121 to 122, and the gun bar takes its own cyan and white in
  the same frames (13:35.2): it is the shield's state, not the look alone. The
  hero has come down through the bunker's roof into a dark shaft (13:32.5) — the
  altitude and the speed above the lamps read 0 from 13:34 — and is rising into
  the pod room as it goes out. The bunker is taken 15 s later (the assistant's
  *"Excellent, captain…"* at 13:50), so **neither the pod nor the capture puts it
  out**. The control is "Tricky Tellus mission 2": the hero walks into the Small
  Generator and takes it at its pod, 7:27 to 7:32, with the lamp lit throughout
  (89 to 90 against the repair lamp's 122 to 123) until the HUD goes at 7:34.
- *Read*, for the same: besides the key's toggle (`0x4000`) and the AI's device
  manager, what moves the shield off `0x1000` is its own power test
  (`Control.dll:0x10026510`), whose `push 0x2000` at `0x10026561` is the only one of
  the install's 29 that is not `MEM_RESERVE` handed to `VirtualAlloc` in a module's
  runtime heap; and a state below `0x1000` goes to the generic component setter
  (`0x10021f30`). ~~Which of the two the shaft sets off is not established.~~ —
  **read**, and **measured** 2026-12-20: neither (below, "Which it was").
  *Measured* 2026-12-18, against the power test: the battery is not run down there. The own
  panel's orange arc, the batteries' fill ([35-hud.md](35-hud.md#battery-the-orange-arc--read)),
  runs from 703 to 910 px down the 1080-line frame (its 314 to 408 of 480), and in the dark shaft,
  sampled twice a second from 13:30.5 to 13:39.5, its top stands at 752 px to 13:34.5 and at 754
  from 13:35.0 on: about three quarters full, and two pixels lower across the frame the lamp goes
  out. ~~So if it is the power test, it is the level the power tick grants the shield that falls
  under its plain draw's share, with the store that full, and that is not followed; the setter
  stays the other candidate.~~ — **followed**: that level did not fall (next).
- **Which it was** — *read*, and *measured* 2026-12-20, frame by frame in the 4K recording.
  At 60 frames a second the third lamp falls from 87 to 45 between **13:35.183 and
  13:35.200**, in one frame, while the repair lamp holds at 119.5. The hero is rising out of
  the dark into the pod room, whose floor's edge it has been passing since 13:35.0.
  - **Not the power test.** The test takes the level the power tick hands the shield's
    slot 6, and the tick serves channels 2 and 5 as one group at one level, which the radar,
    the detection shield and the deflector are each handed (`Control.dll:0x1002d3f3`–
    `0x1002d40a`, `0x1002dca0`; the deflector keeps it at `+0x4c`, `0x10021890`). The HUD's
    six shield sectors are that same level times each sector's fill (`0x1002c430`), so
    they watch it. The hero's shield (`hero_t`: 0.11 plain, 0.3 more worn) puts camouflage
    out below 0.11 ÷ 0.41 = 0.27, where a full sector would draw red. Across the switch the
    own panel's sectors do not move: all 120 frames from 13:34.50 to 13:36.48 show the full
    top sector green, (23–31, 126–132, 24–30), and the part-full front and side ones as they
    were. Nor could the budget fall so far: the hero's battery gives 6.8 a second full and
    5.2 at the arc's three quarters, against 0.08 for the radar, 0.41 for the shield worn,
    2.2 for the bubble idle and 0.6 more recharging, and 0.7 for the repair — 4.0 before
    the guns, which are served after (`0x1002d422`).
  - **Nothing sends a detection shield a state below `0x1000`**, so the generic setter is
    never reached through it (*read*, as a search). What sends a class-10 component a state
    is three things, and the search finds all three, which is its control: the input
    tables, whose one class-10 row in `hero.tbl`, `m1.tbl` and `m2.tbl` is `H`'s
    `CIS_CHAMELEON_INV`, `0x4000`; `Behavior.dll`'s device manager, which sends its class-10
    list (filled at `0x10018825`) `0x1000` or `0x2000` and nothing else (`0x10019a10`); and
    the test's own `0x2000` (`0x10026561`). Inside `Control.dll`, of the 82 calls through
    `+0xc`, the one on a component from the device list (`+0x5b0`) is the property-`0x600`
    setter's (`0x1002c32f`), and that property's four senders there address class 24 with 1
    (`0x10007c7d`, `0x10031ab2`), class 15 with 0 (`0x10012c87`, the burn), and the
    interface `0x202`'s slot 6 that the outside calls (`0x1002ed48`). Firing does not reach
    it either: the left button's release sends `CIS_SWITCHOFF` to class 2, the guns, and the
    lamp stays lit through every fight of "Tricky Tellus mission 2" (above).
  - **And the device manager does not drive a hero.** Its engagement check runs only from
    the unit takt, which runs only with the behaviour's movement flag `0x10`
    (`Behavior.dll:0x100050aa`), and the hero's take gives every word to the player
    ([40-command-mode.md](40-command-mode.md#telepresence-mode-2--read)). A task's start
    sends *off* through the latch `+0xae`, which sends only a change (`0x10019a19`), and
    which only the constructor's 0 (`0x100037c2`) and the sender write.
  - **So it is the player's own key, `H`** (*inferred*, by elimination): the power test did
    not fire, and nothing else that can move a hero's shield did. The key itself is not in
    the recording: no keyboard is in frame, and the audio's high band (over 3 kHz) is at its
    floor, under 0.25 × 10⁻³, from 13:34.80 to 13:35.28, where a mono burst starts, 3 to
    6 kHz for 0.1 s and then 0.3 to 1 kHz for 0.16 s, 0.1 s after the lamp. The cue the
    game plays at any change of the lamp, `VOICE_CHAMELEON_SYS_OFF` (`vc_010.wav`, 2.2 s;
    `iron3d.dll:0x100a5508`), is not clearly in the audio: its best match is 0.20 at the
    burst, and at training mission 1's own switch, 220.43 s, no cue of the four matches over
    0.09, so the recordings' mix may not carry the cues at all.
  - The engine does the same: a hero's camouflage goes out on its key or on the power test,
    and the shaft does nothing to it.

The earlier line here, that no recording shows camouflage on, had not looked:
the indicator is lit on 279 of 299 cockpit samples of that one recording.

**Why three rounds saw the cockpit.** A run given both `--headless` and `--screenshot`
wrote no picture: the screenshot was drawn only without `--headless`, and the run said
nothing of it, so a picture already at that path was read as the outer view's (found
2026-12-20). The outer view did take: the camera stood 3.6 m behind the hero after its half
second. It looks along the hero's own look, which starts 24.4° up, so the hero stands below
the frame's foot until the sight is brought down. openparkan now draws the picture with
`--headless` too
(`a_headless_run_writes_its_screenshot_and_the_outer_camera_shows_the_camouflaged_hero`).

**The engine** dresses every machine: `parkan_world::Play::camouflage_of` names
the material, and every batch of its nodes, its own view's and the hull another
eye sees, takes that material's look on track 0 (`Model::wear_ground`), the
hero's, a boarded bot's and the AI's alike; on a building's footing, layer-1 slot 0
(since 2026-12-20; it had been nothing there).

The landscape draws through the same call with its own manager and track 0
(`Terrain.dll:0x1001b95e`).

### How a material reaches the device — *read*, and *measured*

Mission 01's objective buoys (`s_tree_29`) are the worked example: the
beam is `HLP_RAY_R` (16 batches), the lamp `HLP_LAMP_R` (2) and the base ring
`HLP_PLACE_R` (6), from the model's wear (*measured*).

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

**Playing a track.** The manager has two fetches:

- **slot 3** (`0x100031f0`) takes the world clock in milliseconds
  (`[0x10032a38]`, the low dword of `0x10029c88`) less the material's start
  stamp (its list record `+4`, set by slot 4 at `0x10003ae0` and by the wear's
  load, [below](#the-start-stamp-is-the-objects-load--read-and-measured); an
  earlier draft called the setter slot 10). The period is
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

#### The start stamp is the object's load — *read*, and *measured*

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
([11-effects.md](11-effects.md#a-phase-is-where-its-materials-animation-stands--read-and-measured)).

**What a stamp can change** (*measured*): a phase, and no more. The 439 wears
in the install's archives name 373 materials, and 73 of them have a track 0 of
more than one key: **66 loop and 7 ping-pong; none plays once and none
jumps**, so no shipped mesh material has a start to be seen. Their periods run
from 100 ms (4) and 200 ms (31) to 14.1 s (`INH_FACE01`, `VINFOPN`, `MHHEAD2`
and `NH_FACE01`, ten keys each). Two objects that load apart show the same loop
out of step by the gap.

**Mode 3's `rand()`** is `World3D.dll`'s own copy of the C runtime's
(`0x1001749f`: × 214013 + 2531011, bits 16–30). Its state at `0x10026c60` is 1
in the file and is touched by nothing but `rand()` itself — its two
relocated references are `0x100174a0` and `0x100174b0` — so the sequence is the
runtime's from seed 1, which slot 3 draws on afresh at every fetch of a mode-3
material and stores as the stamp (`0x1000328d`–`0x100032a2`), and which one
other caller shares (`0x10006e45`). **No shipped material is drawn in mode
3**: `DEFL_G`, the one track that is, is named in the install by
`Material.lib` alone, where the same search finds `HLP_RAY_R` in `static.rlb`
too (*measured*).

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
([10-sky.md](10-sky.md#the-scene-colour-is-added-to-every-material)). **The
entry's own emissive is never read** — the `+0x14..+0x1c` of the item block is
the ambient colour. (It is the exporter's lamp colour, and reaches a unit in the room through
[stream 20](#stream-20-is-a-buildings-glowing-faces-as-lights--read-and-measured).) No module sets `D3DRS_AMBIENT` (no `push 0x8b` in
`Terrain.dll`, `Ngi32.dll` or `AniMesh.dll`), so the material's ambient term
multiplies zero anyway: **the ambient colour of a material is its self-light.**
Lighting itself is `D3DRS_LIGHTING = (draw flags >> 4) & 1`
(`Ngi32.dll:0x10007630`); a mesh batch draws with flags `0x404`, plus `0x10`
when its record's `[+0x20]+0x10` is 0 (`Terrain.dll:0x100455e4`). Flag 4
turns culling off (`0x10007662`), so every mesh batch is two-sided. A batch whose ambient alpha is below 1 is
queued as translucent (`0x10045567`).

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
([10-sky.md](10-sky.md#the-lit-colour-is-the-games-own--read-and-measured)).

and the blend mode only says what is done with it: flags 0 and 2 write it
(`ONE/ZERO`), 4 and 5 blend it over (`SRCALPHA/INVSRCALPHA`, alpha-tested),
8 adds it (`SRCALPHA/ONE`, alpha-tested). A black diffuse carrying an ambient
colour is the unlit glow, and it is common: 210 at flags 8, 171 at 4, 112 at
2 and 1 at 5 (*measured*).

**The cell** is a UV rewrite, not a texture matrix. `Ngi32.dll`'s page setup
(`0x1000ff60`) keeps a rectangle per cell — record 0 the whole texture
`(0, 1, 0, 1)`, record *i*+1 `(x/W, w/W, y/H, h/H)` from the `Page` table —
and `SetCell`, texture slot 7 (`0x100101d0`), picks one; `RenderVB` calls it at
`0x100301f6`. Slot 13 (`0x100101c0`) hands the rectangle back and the draw
rewrites stage 0's coordinates in place, `u' = u0 + u × du`,
`v' = v0 + v × dv` (`0x100076d0`). The strided path asks both stages'
textures for their rectangles itself (`Terrain.dll:0x10038815`) and applies
them as it expands the streams.

**An effect sprite takes its key's cell the same way** — *read*.
`GetMaterialPhase` fills one static block, `0x1013eab0`, and hands it back:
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
([11-effects.md](11-effects.md#how-an-effect-sprite-is-coloured--read-and-measured)).

**Object UVs are over 1024, not 256.** The strided expansion
(`Terrain.dll:0x10038400`) reads stream 5's `uint16` pair and computes
`u0 + uint16 × (du × K)` (`0x10038a01`), with `K = 1/1024` set by the static
initialiser at `0x10035070`. `AniMesh.dll` hands stream 5 over with a stride
of 4 (`0x100160cc`, from the slot filled at `0x10016035`), and its own hit
query decodes the same stream with its own 1/1024 (`0x10013d08`). The beam
shows why this matters: its raw UVs run 0..1024 × 0..1018, **exactly one
cell** at 1/1024, and four cells wide by two tall at 1/256 (*measured*). Of
the 3399 object batches whose material asks for a cell, 2626 reach no further
than 1024 (*measured*).

**The buoy.** `HLP_RAY_R` is flags 4 (blended), texture `SUN4.0` — 256 × 256
ARGB4444 whose cells 0 to 2 are the 64 × 128 strips at (0,0), (64,0) and
(0,128) — with a black diffuse, ambient alpha 1 and ambient
`#dc1414`, `#f00019` and `#ffb97d` on cells 0, 1 and 2. Its one track is mode
0, mask 1, keys (entry 0, 50), (1, 100), (2, 150), (1, 200) (*measured*). So
over a 200 ms loop the cell steps 0, 1, 2, 1 every 50 ms while the ambient
glides 0 → 1 → 2 → 1 → 0, and the beam draws
`SUN4.0 strip × clamp(scene + ambient)`, blended on the strip's own alpha:
at Mission 01's 40/255 grey that is about (1.0, 0.24, 0.24) — **a
translucent pinkish red, flickering towards a pale orange-white**, one strip
per face. `HLP_LAMP_R` (flags 2, `S12N2.0`, whole texture) and `HLP_PLACE_R`
(flags 2, `COMP_2.0`, whole texture) are the same track over ambients
`#dc0000` → `#ff3c19` → `#ffa587` and `#dc0000` → `#f08c19` → `#ffb97d`: opaque
surfaces that glow red and pulse five times a second (*derived*).

### Baked lighting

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

The UVs are the same `uint16` as stream 5 but over **1024**, not 256, because
they address one atlas page and never leave 0..1. Every one of the 21 tops out
at exactly `round((1 - 0.5 / width) * 1024)` for the width of its own page --
1022 for a 256-pixel lightmap, 1020 for a 128 -- which is the half-texel inset
an atlas is authored with, and which pins the divisor and the pairing at the
same time.

The pages are not soft grey shading: they are dense mosaics of per-triangle
patches in saturated greens, oranges and purples, which is what a building
lit from inside by coloured lamps bakes down to.

### The batch material's high byte marks the lit batches

A draw batch's material word carries the material index in its low byte and
either `0x00` or `0xFF` in its high byte -- 972 batches against 14181, an open
question in earlier drafts. It says whether the batch takes the model's
lightmap:

- the **21** meshes with a `0x00` batch are exactly the 21 with a lightmap;
- every vertex a `0x00` batch reaches carries a non-zero lightmap UV,
  **51324 of 51324**, against 1268 of 85347 under `0xFF`.

So a building's lit surfaces and its unlit ones are separate batches, and a
renderer binds the lightmap per batch rather than per model.

### How a lightmapped batch is drawn — *read*, and *measured*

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
  the diffuse rgb becomes 0, and the power word becomes 0. In the terms of
  [How a material reaches the device](#how-a-material-reaches-the-device--read-and-measured),
  the device material gets:
  - diffuse 0, so no light reaches the batch;
  - emissive = scene colour + the entry's **diffuse**;
  - specular unchanged, at power 1;
  - diffuse alpha still the entry's ambient alpha.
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
  - its phase is `CShade+0x1920`: 7, `MODULATE(TEXTURE, DIFFUSE)`, where the device has it, else 1 (`0x1004112e`);
  - its blend is the table's entry 3, mode 3, `ZERO/SRCCOLOR`, which multiplies what is already drawn.

  The first item keeps its own phase and blend. The colour comes out the same
  (*derived*).

So, on the one-pass path:

```
rgb   = texture.rgb × lightmap.rgb × clamp(scene + material diffuse + specular)
alpha = material ambient alpha            (the texture's alpha is not used)
```

drawn opaque, with no alpha test, fogged like any batch (nothing on this path
touches the fog state, [10-sky.md](10-sky.md)). The page is `RGB565` decoded
as any texture: each channel 0..1, so white leaves a surface as its texture
has it and the rest darken and tint it. There is no ×2.

*Measured* over the 21 lightmapped meshes of `fortif.rlb`:
- **What the rule covers.** All 972 lit batches use flags-2 materials, the
  ordinary lit skin ([How a material draws](#how-a-material-draws-is-in-the-archive-directory)),
  so the opaque blend changes nothing any of them had.
- **Their diffuse** is `#ffffff` on 518 and `#cdcdcd` on 361 of the 972. A
  white one saturates the clamp whatever the scene colour, so it shows
  texture × lightmap at full strength, day or night.
- **The other batches.** The same buildings' 4,469 unlit batches (3,390 at
  flags 2, 1,079 at flags 4) draw as any model does
  ([How a material reaches the device](#how-a-material-reaches-the-device--read-and-measured)).
  The sun's lights reach them indoors as out. Nothing on this path tests where
  the camera is; that nothing else darkens an inside is a search, not a proof.
- **`fr_b_plant_00.0`**, the Large Factory's page, is 256 × 256. A third of
  its texels have a channel at 250 or more, its median brightness is 115 and
  its mean is (129, 121, 93): saturated green, orange and purple patches over
  white.

*Seen*, on *The Constructor*'s recording (95–108 s): the factory's inside is
dark grey metal under green lamps and lavender walls, as a surface
modulated by those patches is.

**The pod's green glass** is not a lightmap either. The pod's nodes 24 and 25
(`i16`, `i17`) draw 22 batches of `B_COMP_3G`:
- flags 4, blended `SRCALPHA/INVSRCALPHA`;
- a black diffuse, so unlit, over an ambient `#71ff71`;
- the texture `SUN4.0`.

It is a translucent green shell, and from inside it tints everything behind it.

**The phase-6 path never takes a lit batch.** It draws two UV sets over one
image, and needs `CShade`'s setting 25 (`+0xcc8`) and a device with phase 6.
The draw takes it only when the lightmap flag is clear (`0x1004569e`). Which
setting 25 is was not read.

**For an engine:**
1. Load each wear's `LIGHTMAPS` pages. Keep stream 18's UVs, over 1024.
2. For a batch whose material word's high byte is `0x00`, draw with the
   lightmap as a second texture on those UVs, and shade the vertex as
   `clamp(scene + material diffuse)`. Add the specular term if you draw one;
   no light's diffuse applies. Multiply the texture, the lightmap and that
   colour; alpha is the material's ambient alpha. Draw it opaque and fogged.
3. Draw every other batch of the building as any model's.

### A robot casts a shadow on the ground under it — *read*, and *measured*

`CShade::BeginDraw` (`Terrain.dll:0x10051590`) and `CShade::EndDraw` (`0x10052630`, both
named by their panics) bracket an object's draw with its **shadow**. The offsets below are
of the interface the two are entered on, `+4` into the shade.

**Who has one.** The object's class (its game object's slot 11, `0x100515fd`) picks the
switch: class 4, a robot, takes `RobShadowsOn`, anything else `BldShadowsOn`
(`0x10051609`–`0x1005163e`; the shade's settings read, `0x10046b90`, copies settings 9 and 15
to `+0x15f4` and `+0x15f8` at `0x10046ca2` and `0x10046cb9`), and a frame takes at most `MaxShadowsQty`
(`0x10051653`–`0x1005166a`). No `shade.cfg` ships, so the defaults stand
([10-sky.md](10-sky.md#the-render-settings)): 1, 0 and 20 — **a robot casts a shadow and
a building does not**. *Seen* in the recordings already cited: a hovering bot's shadow on the
ground under it ([39-boarding.md](39-boarding.md)), and a bot's own shadow across the sand
([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)).

**Which twenty.** The count `MaxShadowsQty` is held against goes up once a robot has passed
the frustum and its level and been given a cell (`0x10051885`–`0x10051891`), and goes back to 0
at the frame's end, so a frame's twenty are **the first twenty its draw reaches** — *read*
2026-12-18. The landscape's draw reaches its objects in a set it fills every frame and empties
first (a function-static `std::set` at `Terrain.dll:0x100a5980`, emptied at `0x1001bdcb`): each
object of the squares it walks is asked for its interface `0x18`, which is the key
(`0x1001c56f`–`0x1001c598`, the lookup `0x10024660` comparing node `+0xc` with `<`, unsigned),
and the set is drawn from its first node on (`0x1001c7d2`–`0x1001c900`), a seen object with the
draw's flags and one of a square out of view with 1 added. So robots are drawn, and take their
shadows, **in the order of their interface's address in memory**, the mesh object's `+4`,
which the allocator sets and no file does.

**Its square.** `BeginDraw` asks the object for its bounding sphere (slot 9 with 2, into
`+0x15e4`, the radius *r* at `+0x15f0`) — ~~which sphere is not read~~ **read** 2026-12-18:
the object is the one the mesh's draw hands it as its third argument, its own `+0x20`
(`AniMesh.dll:0x1001506c`–`0x1001507b`), which the mesh's message 4 fills with the aggregate's
interface `0x18` (`0x10007006`–`0x10007013`; `BeginDraw` asks that for interface 6 to read the
class, `0x100515c7`). Its slot 9 is `0x10014580`: **the agent's sphere**, its parts' stream-2
header spheres joined (`0x10009510`), its centre through the world matrix `+0x160`, the radius
as it is ([26-damage.md](26-damage.md#the-hit-test--read-and-measured)) — not the sphere about the
vertices drawn, and without the reach a posed node adds to the draw's own copy
(`0x10014b8e`–`0x10014ba9`). The hero's is 2.18; of the 296 units the 29 missions place, 54 have
one of 10 or more (30 designs, the HQs, Mission 01's `M_targ` at 15.45 and the monsters among
them), *measured*. `BeginDraw` asks `0x10051020` for a direction and a weight
(into `+0x158c`, `0x100518eb`), which it makes of the lights in the list the shade holds for
the object (its own slot 24, `0x10051048`), each a 0x5c-byte `CLightSrc` record
([10-sky.md](10-sky.md#where-the-two-lights-point--read)) — *read* 2026-12-17, where it was
*inferred*. The object's class, which `BeginDraw` keeps at `+0xd28` (`0x100518c7`), picks how:

- **a building (class 3)** takes the first light that is directional (type 3), switched on
  (`+0x4c` bit 0) and flagged `0x8000000` — the sun's main light
  ([10-sky.md](10-sky.md#what-the-sun-does-with-its-seven-values)) — its direction with 0.3
  taken off z (`0x1009b358`) and made unit, and its colour's length as the weight
  (`0x1005104b`–`0x1005110c`);
- **anything else, a robot,** adds up every light that counts (`0x1005111c`–`0x1005155e`):
  - each such directional light's direction with 0.3 taken off z, its colour's length a weight;
  - each point light (type 1) switched on, not owner-only (`+0x50` bit 31 clear) and of a range
    of at least 10 (`0x1009b2c8`) whose range reaches the sphere's centre: the way from the
    light to the centre with its z set to −0.3 (`0xbe99999a`, `0x10051479`) and made unit,
    times the light's strength there — its colour's length by its three terms on the share
    of the range left, × 1.5 ÷ 15 (`0x1009b49c`, `0x1009b498`) — times its range over 2*r*,
    held to 2 (`0x1009a204`, `0x10051494`–`0x100514a4`); its strength × 1.5 a weight.

  The weight is the largest of them. With no light that counts, the object casts no shadow
  that frame (`0x100518f9`). So **by day a robot's shadow falls along the sun's light tipped
  down by 0.3, and a lamp near it pushes it away from the lamp**. It builds a
frame of that direction (`0x10051c4e`–`0x10051ed5`): the third axis the direction negated,
pointing back at the light; the first two perpendicular to it and to each other, each 2*r*
long, crossed from whichever of the object's own axes lies least along the light; the
origin the sphere's centre. `EndDraw` puts the corners of the unit square, (±½, ±½, 0),
through that frame (`0x100527a2`–`0x100528fa`): **a square 2*r* across, square to the
light, about the object's middle.**

**What it carries is the robot's own silhouette** (*read* 2026-12-17). The shade makes one
256 × 256 texture for its shadows (`CTexture`, size `0x100` with the flags `0x20000000 | 0x100`,
`0x10050b75`–`0x10050ca6`, kept at `+0xd24`, the constructor's `+0xd28` of the whole shade).
`BeginDraw` first tests the sphere, its radius plus 100, against the camera's six planes and
casts nothing outside them (`0x10050f10`); otherwise slot 6 of the same interface (`0x100482c0`)
answers a size class from the sphere and the camera, which picks a cell of that
page (`0x100520c0`, from the table at `+0xd38`): cells 0 to 11 or 12 to 27, so twelve cells of 64
texels and sixteen of 32, which fill the 256 square. ~~*Inferred* from the two ranges and the
page's size~~ — **read** 2026-12-18: the shade hands the render's slot 28 a `Page` record with
the page (`0x100507e3`–`0x10050b32`, `0x10050ca6`), a tag, 28, and 28 cells of four words, which
`Ngi32.dll` turns into the cells' rectangles as it does a texture's own `Page` chunk, *x*,
width, *y*, height (`0x1000ff60`, reached through `0x10010310` and `0x1000f480`;
[02-texm.md](02-texm.md#the-page-chunk--a-textures-own-sub-images)). The 64s fill three quarters
of the page a quarter at a time, at (0, 0), (0, 128) and (128, 0), and the 32s the fourth at
(128, 128) a 64 square at a time, each four going down, across and back up: cell 1 at (0, 64),
2 at (64, 64), 3 at (64, 0), 12 at (128, 128) and 27 at (224, 128). It changes no picture.
~~Slot 6 not followed~~ — **read** 2026-12-18: it is the level an object is drawn
at ([11-effects.md](11-effects.md#an-instances-level--read-and-measured)), the sphere's size on
the screen as the camera's pixels per radian times the angle its radius subtends; a robot under 4
pixels is level 8 and casts nothing (`0x100516cf`), levels 0 and 1 look among the large cells
first, with a cell six frames undrawn free to take, and then among the small ones with one a
frame undrawn; levels 2 and 3 among the small, then among all 28 (`0x100516f2`–`0x100517ac`). A
cell its owner held is found again; a new one is stamped with the runtime's `rand()`
(`0x10052180`). Every cell ages a frame at the frame's end, and the count of shadows taken goes
back to 0 (`0x10054970`, called from the shade's slot 31 at `0x10046b77`). Every frame the refresh mask lets through — `RobShdwRefreshMask` 1 or
`BldShdwRefreshMask` 3 against the frame count, `0x100517e3`–`0x1005184b`
([10-sky.md](10-sky.md#the-render-settings)) — it selects and clears the cell (`+0xd24`'s slots
7 and 10, `0x10052040`, `0x100520a9`) and the mesh's shadow pass hands it every node not
hidden, one by one (`AniMesh.dll:0x10015096`–`0x1001512d`, slot 4 of the shade's interface,
`0x10052250`), each of whose batches is drawn **black, `0xff000000`**, through the light's frame
(`0x100525f3`). On the other frames the cell keeps what it had. So the square is not a blob:
it is the robot seen from its light, drawn black, and the cell is what the square is textured
with.

**The four rays** (`0x10052a32`–`0x10052d60`). For a robot whose *r* is under 10
(`0x10052c95`–`0x10052cb6`), each corner is dropped along the light: the world's slot 7 from
4*r* up the third axis above the corner to 100 below it (4 at `0x1009b2d8`, 100 at
`0x1009b494`), under the filter {2, 0, 0, 0, 0, `0x8008`, 0, 0}
([above](#the-filters-the-first-enumeration-could-not-see--read)). Class mask 2 is class 1
alone, **the landscape**; the excluded flags `0x8008` are, by the landscape's mapping
(`0x10022da0`: world `0x8` to `0x20`, `0x8000` to `0x200000`), the flags word's `0x20` and
the surface word's `0x20`, which are on **0 of the 275882** faces of the 33 maps — the
control is the same scan over the same two words, which finds the surface word's `0x02`,
the water, on 3630, and the flags word's `0x2000`, the bed under it, on 6102 (*measured*,
`openparkan verify`). So a ray asks for the first face of the ground under its corner, a
liquid's sheet included, and sees nothing standing on it. A robot whose *r* is 10 or more,
and any building with the switch on, asks no ray: ~~the landscape hands it every face its
bounding sphere meets~~ the landscape's `ITerrain`, interface 5, slot 6 (`0x100539f2`), hands it
— *read* 2026-12-18 — **every face of the fine level in each square the sphere's box reaches
on the ground, whatever its height, but a liquid's bed**. Slot 6 (`0x1001b100`) takes the
squares under *x* ± *r* and *y* ± *r* (`0x1001b10b`–`0x1001b258`), and from each the run of its
first cell, the fine one ([03-terrain.md](03-terrain.md#stream-1-the-square-table)), and the
faces an insertion laid there (`+0x7a30`), once each, passing over a face an insertion took out
(`0x1001b32b`, `0x1001b4db`). It tests each face's flags and surface, as one word, against the
filter's fifth and sixth words as they stand (`0x1001b352`–`0x1001b37a`): here {2, 0, 0, 0, 0,
`0x2000`} (`0x10053979`–`0x100539ba`), nothing required and the landscape's `0x2000`, the bed,
shut out. So **the water's sheet is among them, and a bed is not**. What stands between a face
and the light is the cut's own test: a face takes the square only where all four corners'
segments, from 4*r* up the light to 100 down it, cross its plane (below), which is the same
pair of ends the rays run (`0x10052b67`–`0x10052c8d`, built before the two branch).

**What the hits feed.** Three things:

- **The faces the shadow is laid on.** Each corner's face goes into a list at `+0x15fc`,
  once (`0x10052f73`–`0x10052fad`), and is set against the next corner's (the table at
  `0x1009b464`): where it is the same face nothing more is listed (`0x1005301b`–
  `0x100530a7`); otherwise the world's slot 6 is asked with 4 for the face's neighbours
  (`0x1005319b`–`0x100531ab`) and each is matched against the next corner's
  (`0x100531d0`, `0x1005327d`, `0x10053329`). ~~The walk past the first neighbour not
  followed~~ — **read** 2026-12-18: where none of the three is the next corner's face, the
  shade walks round one of the first face's vertices at a time (`0x100533ba`–`0x10053913`).
  From the face's edge *j* it steps to the neighbour across it, and goes on out of each face by
  the edge before the one it came in by — the face record's back index at `+0x48`, through the
  table {2, 0, 1} at `0x1009b3a4` — which turns it about the vertex edge *j* ends at; each face
  it stands on goes into a list of its own at `+0x1608`, once. It stops on the first face again,
  on a missing neighbour, or after 50 steps (`0x1005354b`). If it stopped on the next corner's
  face, the faces it crossed — the first among them, the next not — are added to the shadow's
  list and the walk is done (`0x1005386f`–`0x10053905`); otherwise it tries the next edge. So
  **two corners whose faces share a vertex are joined by the fan about it**, and two whose
  faces share none are not joined at all.
- **How the square is cut to them** (*read* 2026-12-17, where it was *inferred*). For each
  listed face, each of the square's four corners is carried down its own segment along the
  light onto that face's plane (`g_FastProc`'s `+0xb4`, a segment against a plane,
  `0x10053d63`; `Ngi32.dll:0x10024410` writes the point where the segment crosses the
  plane, and a face any segment does not cross is passed over, `0x10053d78`). The four
  points are then clipped by the three planes that stand on the face's edges, each the edge
  across the face's normal made unit, through the edge's first corner
  (`0x10053df3`–`0x10053fe7`), with a polygon clipper over 32-byte vertices
  (`0x100504a0`, called at `0x10054015` with 4 vertices and 3 planes). What is left is drawn on
  that face as a fan, (*n* − 2) × 3 indices, *n* − 2 at most 7 (*"Verts qty in shadow exceeds
  upper limit!"*, `0x10054309`–`0x10054334`). So the square lies on each face it covers and
  stops at its edges, face by face.
- **How dark it is.** A hit's answer keeps the squared distance from the ray's start at
  `+0x20` (the landscape's face test, `0x1001e0de`), and each hit gives
  1 − 0.0001 *d*², held to 0..1 (`0x10052dbe`–`0x10052e23`; 0.0001 at `0x1009b460`): 1 at
  the start, 0 at 100 along. The mean over the hits, times 0.2 and the weight, held to 1
  (`0x10053ae0`–`0x10053b1a`), is the shadow's strength (`0x100540a0`). So a robot's
  shadow fades as it rises: a corner 100 − 4*r* over the ground along the light gives
  nothing.

So they are no lens test, no sun occlusion and no camera push: the sun's own clear line is
another query ([10-sky.md](10-sky.md#the-lens-flare)), and these are a robot's shadow
finding the ground.

#### How the cell is laid and blended — *read*

~~How the cell is laid on the square and blended with the ground (the item at `0x100544b4`) is
not read~~ — **read** 2026-12-18. For each listed face whose cut leaves a polygon, `EndDraw` takes a
draw item from the shade's pool (`0x1005408e`) and fills it (`0x100540a0`–`0x100544ee`). The
offsets are of the interface the two are entered on, `+4` into the shade, as above.

- **Its material is the shade's own shadow block**, `+0x1594`, set once at the shade's
  construction (`0x10050da8`–`0x10050eb0`, in the whole shade's coordinates `+0x1598` on): a
  diffuse of (0, 0, 0), an ambient of (1, 1, 1), a specular of 0, the page's texture
  (`CTexture +4`) and the cell picked for this robot (`+0x15e0`, written from `+0xd2c` at
  `0x10054075`). The block is copied whole to the item's `+0x70` (`0x100540b9`, `0x10029aa0`).
- **The strength is its ambient alpha.** `+0x15b4`, the block's `+0x20`, is written for each
  face before the copy (`0x10054094`–`0x100540a0`): the shadow's strength, below, times the
  **square root** of the cosine between the way back to the light and the face's normal
  (`0x1005402e`–`0x10054063`, the CRT's `sqrt` at `0x1008e030`). A face turned from the light
  would take a root of a negative.
- **Its render phase is 2** where the device has it, else 1 (`+0x1924`, the whole shade's
  `+0x1928`, which `ConfigureTextureAndAlphaBlendModes` sets to 2 where `IsPhaseSupported(2)`
  and otherwise to its `+0x1924`, 1, `0x10041138`–`0x10041179`; into the item's `+0xc8` at
  `0x100540d9`): one stage, colour and
  alpha both the texture times the diffuse ([10-sky.md](10-sky.md#the-sun-and-the-moon-are-drawn)).
- **Its blend mode is 4, `SRCALPHA`/`INVSRCALPHA`** (`+0xbf4`, the translate table's entry 1
  that `0x10041347`–`0x10041357` stores at the whole shade's `+0xbf8`, into the item's `+0xcc` at
  `0x100540fa`; the table in [03-terrain.md](03-terrain.md#the-ground-draws-opaque--read-and-measured)), with
  the alpha test every mode but 0 carries.
- **Its flags are `0x10`** (`0x100544b4`): Direct3D's lighting on, so the item gets a device
  material ([How a material reaches the device](#how-a-material-reaches-the-device--read-and-measured)):
  diffuse 0, its alpha the strength, and an emissive of the scene colour plus (1, 1, 1), which
  the device holds at white. So the colour is the texel's and the alpha the texel's times the
  strength. Without flag 4 the draw culls clockwise faces (`Ngi32.dll:0x100075e0`).
- **The depth**: `ZENABLE` 1 and `ZWRITEENABLE` 0 (`+0x12c`, `+0x12d`, `0x1005449a`,
  `0x100544a7`). Every corner is moved toward the eye so its depth falls by **16**/65535 of the
  buffer (`0x1002ec90` with 16, `0x100543bc`; a light's disc takes 8), and the item's own fog
  range (`+0xf0 + 0x28`, `+0x2c`) is the camera's less the first corner's shift
  (`0x10054448`–`0x10054481`), so the fog is the one the unmoved point would have.
- **It is filed in group 1, layer 4** (`0x100544d6`–`0x100544ee`, the queue's slot 2 with 1 and
  4): after the lights' discs and before the see-through surfaces and the effects.
- **Its vertices** are the clipper's 32-byte ones, a point, the face's normal packed in bytes
  × 127 (`0x10053c90`–`0x10053cf1`) and the (u, v) — FVF `0x112`. The square's corners take
  (0, 0), (0.99, 0), (0.99, 0.99) and (0, 0.99) (`0x10053b21`–`0x10053b6b`), the clipper carries
  them along a cut, and the draw turns them into the cell's own by the page's table of cells
  (`Ngi32.dll:0x100075e0`). The silhouette's draw puts a point through the inverse frame and
  adds ½ (`Ngi32.dll:0x10010916`, `0x1001093f`), so the robot's picture and the square's
  corners agree: the light, the robot and the ground are carried by one parallel projection,
  and a foot on the ground has its shadow under it.
- **The page is a 4444 surface** the shade writes in software (`Ngi32.dll`'s texture object
  `0x10031818`, made by the render's slot 28 for the flag `0x20000000`): slot 10 fills the cell
  with a colour (`0x10010a40`, `0` on each refresh at `0x100520a9`), and slot 9 fills the
  robot's triangles with `0xff000000` through the frame (`0x10010820`), alpha 15 and black.

So on a face **the ground keeps 1 − a × s of itself**, where *a* is the cell's alpha there,
0 to 1, and *s* the strength on that face; the shadow adds no colour of its own, and the fog
falls on what is left.

**How strong.** For a robot under radius 10 the mean of the rays' fades, times 0.2 and the
light's weight, held to 1 (`0x10053ae0`–`0x10053b1a`); none of the rays hitting leaves it 0. For
one of radius 10 or more, which asks no ray, the mean is set to 1 first (`0x10053acf`): 0.2
times the weight, held to 1. The weight is the light's colour's length, so it follows the sun:
0.71 at the start of Mission 01, where `sky.wea` has the sun low and dim, and 3.36 at 221 s,
when it is lifted to (2.04, 1.94, 1.82) — **a shadow 14% deep at dawn and 66% at mid-morning**,
before the face's root cosine (*derived*, from the engine's own sky).

#### What `RobShadowSmooth` does — *read*

~~What `RobShadowSmooth` does to the cell is not read~~ — **read** 2026-12-18. On a frame that
draws the cell again, `EndDraw` reads setting 13, `RobShadowSmooth`, for a robot or setting 19,
`BldShadowSmooth`, for anything else (`0x1005267b`–`0x100526b1`), and where it is not 0 hands
the page's slot 11 the setting less one (`0x100526c6`–`0x100526f4`). Slot 11
(`Ngi32.dll:0x10010ae0`) calls the routine the CPU check put at `0x1003a368`, `0x10024510` or its
MMX twin `0x10025d70`, over the cell's texels:

- **one pass always**: every texel but the last column's and the last row's becomes the mean of
  itself, the one to its right and the two below it, each 4-bit channel to the mean's floor,
  worked in place from the first texel, so each reads neighbours not yet changed
  (`0x10024529`–`0x1002457f`);
- **a second pass back the other way when the argument is not 0** (`0x10024581`–`0x100245e7`),
  which the default's 1 − 1 = 0 does not ask for.

So the default softens the silhouette's edge by one texel of its 64 or 32: a covered texel
beside a clear one reads 7 or 11 of 15, a corner's 3. `BldShadowSmooth`'s 0 leaves a building's
cell hard, had a building one.

#### Seen

*Seen*, the hero's shadow, against the read: "training mission 1 line of fire" (9wNogdbFvec) at
221.0 s, the hero from outside in its own skin on the island's grass, its shadow a soft-edged
band from its feet. Mean colours over two pairs of windows, in and beside it: the grass keeps
0.50 to 0.55 of itself in the band's middle — (61, 54, 21) against (116, 113, 49) above it and
(105, 100, 37) below — and 0.37 nearer the feet — (48, 44, 12) against (130, 125, 60). The read
gives 1 − 0.64 = 0.36 for full cover there, with the engine's sun at that time (3.36, the
light's way 23° off the vertical). The grass's own mottle is as wide as the difference, so this
says the shadow is as deep as the read's, and no more.

**The engine** lays it as read (`parkan_sim::shadow`, `parkan::scene::robot_shadows`): every
robot — each unit drawn node by node, and the hero on foot — takes a cell of a 256 page by its
level, draws its silhouette there in software every other frame by its stamp and smooths it
once, and lays the square down the sun's main light onto the faces its four rays find and the
fans between them, cut to each, as quads in group 1's layer 4 blended `SRCALPHA`/`INVSRCALPHA`
at the read's strength, moved 16/65535 toward the eye. Since 2026-12-18 the sphere is the
agent's (`Robot::collision`), a robot of radius 10 or more takes every face but a bed of the
squares its box reaches (`Ground::terrain_faces_in`), the cells lie where the page's table puts
them, and a building's guns, class 3, cast nothing, where the engine had taken the sphere about
the vertices drawn, the dry faces within *r* of the centre's plane, cells in rows, and an
emplacement for a robot. Two stand-ins are left: the twenty a frame are the nearest, where the
game's are the first in the order of their address, which no file sets; and a lamp's push on
the way is not built. Faces an insertion laid in a square are not laid upon. That the hero in its
own first-person view casts one is *inferred*: its draw is a robot's, bracketed as any.

### Winding is consistent, so culling is safe

On **434 of the 435** object meshes, over 95% of triangles wind the same way
as their own vertex normals (median 100%, worst mesh 92.9%); the terrain is at
99.4%. Front-face culling is therefore correct for closed shells. Foliage
still needs two-sided drawing -- a tree is a pair of crossed planes, and half
of each plane faces away.

### Stream 20 is a building's glowing faces as lights — *read*, and *measured*

A building's rooms are lit by their lightmaps, which a unit in them cannot take. So the mesh carries
the rooms' lamps a second time, as flat area lights for whoever stands there. The model takes the
stream by its type, 20, as a pointer and a count (`AniMesh.dll:0x10016164`–`0x100161a6`, at `+0x30`
and `+0xa0` of the model), and one method reads it: `IJointMesh` slot 11 (`0x10011260`), which a
unit's draw asks of the building it stands on
([24-motion.md](24-motion.md#a-buildings-rooms-light-whoever-stands-in-them--read-measured-and-seen)).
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
([How a material reaches the device](#how-a-material-reaches-the-device--read-and-measured)), and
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
See [27-ownership.md](27-ownership.md).

The second `uint32` is **the node the vertex hangs on** (*measured*). A vertex's
position is in that node's frame, and posed through the node it lands on its
place: the pod places of the Large Factory and the Outpost land over their pods
([24-motion.md](24-motion.md#the-ground-inside-a-building--read-in-part-and-measured)).
Taken raw, in the model's frame, they sit tens of metres off.

## CTPT — control points

Every record with geometry has a `.cpt` slot. The format is **two parallel
arrays, not an array of records**, which is why the total is always
`4 + count × 68`:

```
uint32   count
count × float32[9]     numeric data      (36 bytes each)
count × char[32]       names             (32 bytes each)
```

All 284 `CTPT` members across ten archives parse, giving **3599 control points,
every one of them named**. The names say what the format is for:

| Archive | Names | Meaning |
|---|---|---|
| `static.rlb` | `Root`, `Exp_X/Y/Z`, `Eff1_X/Y/Z`, `Up1Light` | origin, explosion and effect frames, light positions |
| `turrets.rlb` | `TurretCenter`, `TurretDirect` | turret mount and aim direction |
| `guns.rlb` | `Dir_1`, `Width_1` | barrel direction and spread |
| `bases.rlb` | `foot_fl`, `foot_fl_d` | walker foot positions |
| `fortif.rlb` | `P000`, `P001`, … | numbered points around a building |

A triple of points named `Exp_X`, `Exp_Y`, `Exp_Z` shares one position and
carries unit directions `(1,0,0)`, `(0,1,0)`, `(0,0,1)` — **three named points
describing one attachment frame**. That is the clearest evidence for what the
nine floats are.

The reading is `(zero, position, vector)`, and the first triple is **exactly
zero on 3432 of the 3599** points.

**A `_d`/`_w`/`_h` triple is one frame's three axes** (*measured*). 47 triples
across the install share a stem and end in `_d`, `_w` and `_h` — `rech_`,
`Smoke_`, `Mineglow_`, `Tele_`, and the energy bridge's `RayD_n`/`RayW_n`/`RayH_n`
— and on 45 of them the three directions lie on three distinct model axes. An
action-4 effect names them in that order on 43 of the 51 records that build a
frame from one, so a frame's first axis is the **depth** whatever hangs in it
travels and its second and third are its **width** and **height**
([11-effects.md](11-effects.md#a-control-point-frames-axes-are-depth-width-and-height--measured)).

**Where it is not zero, it is not floats.** Its second slot is an **int32: the
node the point sits on** — a node of the same-stem mesh on 2984 of the 2985
points that have one (*measured*, `ControlPoint.nodes`). The third slot holds
the same number on 3338 of the 3599. On the hero turret `CameraCenter` names
node 35 (`CP_m1o1`) and `TargetDirect` 34 (`GP_m1o1`).

**The two nodes do two jobs** — *read*:

- **The second slot places the point.** Loading a part's `.cpt`, the control
  system builds one 12-byte entry per point — the record, the part it came
  with, and a node — and the node is the second slot and only the second slot
  (`Control.dll:0x1000b22a`). A part's node 0 becomes its socket, and any other
  node is shifted to where the part's nodes landed in the merged mesh
  (`0x10008be8`). The point's world position and direction come from that node
  (`0x1001b4f0`).
- **The third slot is the node that carries it.** The ground contact reads it
  for each of a state's contact points: it sets node mask bit `0x10` on that
  node through IAnimation slot 8 (`0x1001a3aa`), and a contact point whose
  third-slot node is destroyed — node record `+0x28` bit `0x10`, set when its
  life reaches 0 (`0x10011071`) — no longer touches the ground (`0x1001ac0d`).
  What mask bit `0x10` does in the mesh is not read.

It fits the data (*measured*): on a chassis, where the two differ, the third
is a node below the one the point sits on on **69 of 78** points — every
`weel_*`, every `leg_*`, and most `dust_*` — so a wheel's contact point rides
on the body and dies with the wheel. The other nine name −1 or a node past the
mesh. On guns and rounds, where 156 more points differ, nothing in the ground
contact reads them; whether anything else does was not searched.

The third triple is a direction whose **length carries a magnitude**, which is
what an earlier draft missed when it said `guns.rlb` and `parts.rlb` "store
scalars such as `Width` in a vector slot". They do not. On a frame or an aim
point the vector is unit length — **553 of the 570** named `*_X`, `*_Y`,
`*_Z`, `*Direct` or `*Center` — and on a size it is an axis times that size:
**all 191 points named `Width`, `Height` or `Size` have exactly one non-zero
component**. `parts.rlb`'s `Width_1` at `(0, 0, 0.42)` is 0.42 across the
model's z; its `Dir_1` at `(0, 4.849, 0)` is a barrel axis 4.849 long. One
reading covers every archive.

## Local origins

Vegetation and rock are the two kinds the ground datum fits least well:
`s_tree_59` spans z −127.1 to +2.1, almost entirely *below* its origin, and
the missions place it 125 units above the ground, which compensates almost
exactly. Read as "the mission z is the model origin" that is consistent — the
tree is authored hanging below its origin and placed high enough to make up
for it — but it means a mis-set placement is invisible in the data, and it is
why vegetation's residuals are the widest of the four kinds.

The other half of the reason is **scale**. 216 of the 401 vegetation and rock
placements carry a uniform scale, 0.2 to 21, which the engine applies to the
whole object ([04-missions.md](04-missions.md#the-scale)).
Measured with the scale applied, only 2 of 134 scaled trees and 2 of 82 scaled
stones have their lowest vertex more than 0.25 above the ground. Measured at
scale 1, 63 and 44 do. `s_tree_59` itself is placed at scale 1 both times.
