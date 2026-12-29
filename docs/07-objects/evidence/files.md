# Evidence: how robots and buildings are put together

What [files.md](../files.md) rests on, under the same headings.

## From a name to a model

Three small formats together turn a name in a mission file into geometry.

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

### objects.rlb — resource reference records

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
"Brute Force"" (Q5lESz4E-dw, 1:12). openparkan takes the record's list; by
the mesh's name the tree would be orange.

### `.ctl` is a movement controller, not an animation one

The `.ctl` slot does not hold the pose a parked unit stands in.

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

The file says how a unit *moves*, not how it stands. Its layout, and what is
left open in it, is in [13-control](../../13-control/evidence.md).

## How a unit is written down

### UNITS/**/*.dat — unit and building assemblies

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
([30-turrets](../../30-turrets/evidence.md#the-turret-decides-what-the-unit-is)).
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

## How parts attach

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

## Control points

### CTPT — control points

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
([11-effects](../../11-effects/evidence/particles.md#a-control-point-frames-axes-are-depth-width-and-height)).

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
  Mask bit `0x10` lays the node along the ground under its contact
  ([28-chassis](../../28-chassis/evidence.md#the-belt-lies-along-the-ground)).

It fits the data (*measured*): on a chassis, where the two differ, the third
is a node below the one the point sits on on **69 of 78** points — every
`weel_*`, every `leg_*`, and most `dust_*` — so a wheel's contact point rides
on the body and dies with the wheel. The other nine name −1 or a node past the
mesh. On guns and rounds, where 156 more points differ, nothing in the ground
contact reads them; whether anything else does was not searched.

The third triple is a direction whose **length carries a magnitude**. `guns.rlb`
and `parts.rlb` do not store scalars such as `Width` in a vector slot. On a frame
or an aim point the vector is unit length — **553 of the 570** named `*_X`, `*_Y`,
`*_Z`, `*Direct` or `*Center` — and on a size it is an axis times that size:
**all 191 points named `Width`, `Height` or `Size` have exactly one non-zero
component**. `parts.rlb`'s `Width_1` at `(0, 0, 0.42)` is 0.42 across the
model's z; its `Dir_1` at `(0, 4.849, 0)` is a barrel axis 4.849 long. One
reading covers every archive.

## Hit points and weight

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
ratio (`0x1000f940`, [26-damage](../../26-damage/evidence/life.md#hit-points));
damage lowers it, clamped at 0 (`0x10010f30`), and a node at 0 is marked
destroyed — and takes the whole object with it if it is node 0 or carries flag
bit 1. A component's powers are scaled by its node's `life / max`
([23-economy](../../23-economy/evidence/power.md#efficiency-is-a-buildings-size)). The size
correlation agrees: the first float correlates
**+0.56** with the node's volume in log space, against **+0.19** for the
second.

**The second float times the node's volume is its mass** — *read*,
`0x1000fac0` ([24-motion](../../24-motion/evidence/speed.md#load)), which makes
it a density by the look of it. That fits what is measured of it: it *falls* as
a node grows.

**Flags 0x20 and 0x40 mark a machine's left and right running gear** —
*measured*, 28 nodes each across 15 chassis and animal tables, every 0x20 node
at x < 0 and every 0x40 node at x > 0 — and the drive averages each side's life
([24-motion](../../24-motion/evidence/speed.md#running-gear-legs-wheels-and-tracks-by-side)).

2203 records name an explosion, and the names say plainly what the table is
for: `explode_tree.exp` and `explode_leaf.exp` on scenery, `explode_frt_b.exp`
and `explode_frt_m.exp` on fortifications, `explode_rbr_l.exp` on large robots,
`selfexp_anl_01b.exp` on animals. Parkan lets you shoot a building apart piece
by piece; this is the table that says what each piece costs and what it looks
like going up. What an `.exp` does to whatever it hits is in
[26-damage](../../26-damage/).

## A building's ground plan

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

The block is a **back-reference**: `count` int32 triangle indices, then `count` int32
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
the model rather than off it, and has none. So the block is written only on the
ring that was traced.

## Standing at the right height

### Local origins

Vegetation and rock are the two kinds the [ground
datum](meshes.md#the-ground-datum-a-models-own-z--0) fits least well:
`s_tree_59` spans z −127.1 to +2.1, almost entirely *below* its origin, and
the missions place it 125 units above the ground, which compensates almost
exactly. Read as "the mission z is the model origin" that is consistent — the
tree is authored hanging below its origin and placed high enough to make up
for it — but it means a mis-set placement is invisible in the data, and it is
why vegetation's residuals are the widest of the four kinds.

The other half of the reason is **scale**. 216 of the 401 vegetation and rock
placements carry a uniform scale, 0.2 to 21, which the engine applies to the
whole object ([04-missions.md](../../04-missions.md#the-scale)).
Measured with the scale applied, only 2 of 134 scaled trees and 2 of 82 scaled
stones have their lowest vertex more than 0.25 above the ground. Measured at
scale 1, 63 and 44 do. `s_tree_59` itself is placed at scale 1 both times.
