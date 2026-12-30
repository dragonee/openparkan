# Evidence: hits

What [hits.md](../hits.md) rests on, under the same headings. Addresses with no
module are `Control.dll`'s, or belong to the module a passage has just named.

## How a round finds what it hits

### The hit test

Status: *read*, and *measured*.

**One pass a frame.** The world's frame (`World3D.dll:0x10006bf0`) runs in four
steps, with no substeps:

1. It sends every object message 1, the tick; a round moves and spends its
   range here (`Control.dll:0x1000cbb0`).
2. It runs the collision pass once (`Control.dll:0x1001c040`), whose last act
   is message `0x1b` to every object whose contact record was filled, sent at
   once through the queue's slot 8 (`0x1001c318`), which a round takes as its
   collision response (`0x1000d0c0`).
3. It sends message `0x1c`.
4. It delivers what was posted to the queue (slot 7)
   ([24-motion](../../24-motion/evidence/collision.md)).

**Who takes part.** Every agent has a collision object: a kind, an owner, a
swept sphere — a start, an end and a radius — and the object's geometry. The
kind comes from the `objects.rlb` tag (`AniMesh.dll:0x1000317f`):

| tag | records | kind |
|---|---|---|
| `BULL` | 67 | 9, a round |
| `BTLU` | 63 | 4, a unit |
| `WPNS` | 5 | 2 |
| `STAT` | 81 | 10 |
| any other | — | the kind of the object it hangs on |

The parent comes first: an agent with a parent takes the parent's kind
whatever its own tag (`0x10003174`), and a building's agent hangs on
`Terrain.dll`'s `CBuilding`, which answers 3 (`Terrain.dll:0x10057da0`).

Only rounds and units carry a contact record.

**The sweep runs from where the object was to where its tick left it** —
*read*. A collision object sets its start and end to its agent's world
bounding-sphere centre on message 1 (`Control.dll:0x1001fec0`) and moves its end there on
message `0x1c` (`0x10020010`). The agent hands message 1 to its components in
a fixed order (`AniMesh.dll:0x10001370`): the behaviour, the wizard, **the
collision object** — start = end = the centre now — then **the control
system**, whose tick moves the object, and then, still inside message 1,
**message `0x1c` to the collision object** alone (`0x1000145a`), which moves
the end to the centre after the move. So when the world's pass runs, the
segment is this frame's motion of the sphere centre, and the world's own
`0x1c` broadcast afterwards only writes the same end again.

**The radius is the mesh header's sphere** — *read*. Each part of an agent
keeps its mesh's stream-2 header — box, sphere, cylinder
(`AniMesh.dll:0x1000a891`) — and the agent's sphere is recomputed from them at
the current pose: the parts' centres weighted by their radii, a radius reaching
the farthest part's sphere, then the centre times each scale and the radius
times the largest (`0x10009510`). That runs at the attach, as each part is
loaded and as one is removed, and at no frame's step
([24-motion](../../24-motion/evidence/ground.md#finding-the-ground)). Interface `0x18` slot 9 hands that sphere
out, its centre moved to world space and its radius as it is
(`0x10014580`), and message 1 stores that radius. A round is one part, so its
radius is its header's radius — 0.103 to 1.41 on the 67 `BULL` rounds, 0.121
on the hero's cannon shell and laser bolt (*measured*).

**The pass** does three things:

- **A round against the ground.** A round's segment is clipped to the map box,
  whose top is doubled (`Control.dll:0x1001e1e0`), and run through the landscape's
  `GetFirstIntersectedFace` (`Terrain.dll:0x100205c0`). That walks the grid
  cells along the segment from its start, tests each cell's faces with a
  one-sided segment–plane test and a point-in-triangle test, and returns the
  nearest hit in the first cell that has one (`0x1001dbe0`). The cells are
  **the landscape's own**, not a constant
  ([below](#the-query-record-and-what-a-round-excludes)).
- **Every pair, once.** A pair goes further only if one side has a contact
  record and the two swept spheres touch within the frame (`0x1001e9f0`).
- **A round against an object** (`0x1001d630`):
  - **its own shooter is skipped** — a unit whose id is the round's owner gives
    no contact at all (`0x1001d6af`). The owner is the whole robot that fired
    it, not the gun (`0x1002a3ed`,
    [29-weapons](../../29-weapons/evidence/firing.md#the-rounds-start)), so a turret's round never
    strikes its own robot;
  - a unit's or a building's **bubble** gives a contact, kept in order of
    distance: a unit's agent sphere, a building's construction sphere
    ([Shields](shields.md#shields-a-generator-a-deflector-six-sectors));
  - then the round's segment is run through the object's mesh, whatever the
    sphere gave (`0x1001d982`–`0x1001d990`), unless the object's flags carry 2.

  No clan is consulted here, and none later: the one object a hit spares is the
  object that fired it, by its id
  ([below](#whose-hit-it-is-and-whom-it-spares)).

**The mesh test** (`AniMesh.dll:0x10013ef0`) takes every node once, and for
each node the triangles of **level 0 of its current variant**, in the node's
frame (`0x10010a50`): a plane from the stream-7 face normal, one-sided, and a
point in the triangle (`0x10011090`). The nearest hit by squared distance from
the segment's start wins, and the record keeps **the object, the node, the
batch, the triangle and the world point** — on the ground, the face, with the
node −1.

A round's query **passes through triangles flagged 4 or 32**, through batches
flagged 8, and through batches flagged `0x200` unless the round's type carries
`0x4000000` (`Control.dll:0x1001d9fa`, and the record is laid out
[below](#the-query-record-and-what-a-round-excludes)). Flags 2
and 16 are struck, and **no shipped batch carries `0x200`** — 0 of 15153, so
that exception never fires (*measured*). The fifth
mesh slot and the 28 cockpit nodes that have nothing else are never tested:
the fifth slot is what a unit's own first-person view draws, not collision
geometry ([07-objects](../../07-objects/evidence/meshes.md#the-fifth-slot-is-what-the-units-own-view-draws)).

|  | *measured* |
|---|---|
| cockpit nodes a round can strike | none — 0 of 28 have a level 0 in any variant |
| level-0 triangles a round passes through | 1306 of 129542, on 30 meshes: trees and the mines |
| `r_h_01` / `r_h_03` / hero `r_h_02` | 4 / 6 / 9 nodes to hit, 104 / 174 / 230 triangles, none passed |

### The triangle test, exactly

Status: *read*, and *measured*.

`0x10011090` is the whole per-triangle test, and it borrows both halves from
`Ngi32.dll`.

**The plane half is one-sided and has no epsilon.** It builds the plane from
the face's three vertices and its stream-7 normal (`0x100110d9`), then calls
`g_FastProc` slot `0xb4` — `0x1001d560` on an SSE machine, `0x10024410` on the
FPU path, four builds of the same test (`0x1000344f`, `0x100037e6`,
`0x10003cca`, `0x10004094`). With `v = p₁ − p₀` and `d(p) = n·p + k`, a
crossing needs all three of these, and the builds differ only at a tie:

| | SSE, `0x1001d560` | 3DNow!, `0x1001bbf0` | x87, `0x10024410`, and P6, `0x1001fa00` |
|---|---|---|---|
| runs against the normal | `n·v < 0` | `n·v < −1.2e-37` | `n·v < −1.2e-37` |
| starts in front | `d(p₀) > 0` | `d(p₀) > 0` | `d(p₀) ≥ 0` |
| ends behind | `d(p₁) ≤ 0` | `d(p₁) ≤ 0` | `d(p₁) < 0` |

The SSE build compares all three with the dword at `Ngi32.dll:0x10037224`, which holds
0.0. The other three take `n·v` against the one before it, `0x10037220`, which holds
`0x82200000`, −1.2e-37: 0 for any face and any step a round makes. So a segment that
reaches a face from **behind** meets nothing, and the hit point is
`p₀ + v · d(p₀)/(−n·v)`, the SSE build reciprocating with `rcpss` and one
Newton step.

**A batch flagged 2 is two-sided.** Before the plane test, `0x1001110c` reads
the covering batch's flags dword — the walker keeps the stream-13 record at
its `+0xc` (`0x100081ca`, stride 20) — and where **bit 1** is set it runs the
test a second time with the segment's ends swapped (`0x10011136`). So those
faces are struck from either side. The push-out's face walk reads the same bit
the same way (`0x1000d865`, and see
[24-motion](../../24-motion/evidence/collision.md)). It is set on
**1477 of the 15153 shipped batches** (*measured*), 946 of them in
`static.rlb` and 440 in `fortif.rlb` — the trees and the buildings, whose flat
cross-planes would otherwise be invisible from one side.

**The containment half is `mrnPointInPoly`** (`Ngi32.dll` ordinal 202,
`0x10001e60`), called with the plane, the three vertex pointers, a count of 3
and the hit point (`0x100111ac`). It is **not** barycentric:

- It drops one axis and works in the other two. The axis comes from **two**
  comparisons, not a maximum: `|n.x|` against `|n.y|`, then the loser's
  neighbour against `|n.z|`. So x is dropped when `|n.x| ≥ |n.y| ≥ |n.z|`, y
  when `|n.x| < |n.y| ≥ |n.z|`, and z otherwise — which is not always the
  largest component, but is never a zero one, so the projection never
  degenerates.
- For each of the three edges it computes the 2D cross product of the edge
  with the point less the edge's first vertex, **multiplies it by the normal's
  component along the dropped axis**, and requires the result `≥ 0`. All three
  must pass.
- The comparison is against **exactly 0.0** (`0x100311d4`) with **no epsilon**,
  and `≥` passes, so a point lying on an edge is inside.

Multiplying by the normal's component is the same thing as the full dot
product with the normal, up to a positive factor, for a point on the plane —
so the test is an edge test signed by **the face's own normal**, the one the
plane test used, and not by the cross product of its winding. Those differ on
the 8 mesh faces (of 241887) whose stream-7 normal disagrees with their
winding. `parkan_sim::hit::inside` takes the normal for that reason.

## What stops a round, and what doesn't

### The query record, and what a round excludes

Status: *read*, and *measured*.

Every one of these searches carries the same **eight-dword query**
(`Control.dll:0x1001bd50` fills all eight, `0x1001bca0` the first four):

| dword | what it is |
|---|---|
| +0x00 | the classes to visit, as `1 << class` (`Terrain.dll:0x1002510f`, the table of `1 << N` at `0x1009a5f0`) |
| +0x04, +0x08 | a required and an excluded mask on the object's own word |
| +0x0c | 1 skips the mesh walk's per-part pass (`AniMesh.dll:0x10010a8b`) |
| +0x10, +0x14 | a required and an excluded **flags** mask: mesh batches, or world face flags |
| +0x18, +0x1c | a required and an excluded **class** mask: mesh triangles, or landscape face classes |

`AniMesh` tests +0x10/+0x14 against the batch's flags dword and +0x18/+0x1c
against the face record's first word (`0x100081fa`, `0x1000824a`). The
landscape translates both pairs into **its own** 32-bit face mask — the file's
flags word in the low half, its surface word in the high half — inline in
`GetFirstIntersectedFace` (`Terrain.dll:0x100209a9` for the flags, `0x100208e3`
for the class; the same mapping as `0x10022da0`,
[24-motion](../../24-motion/evidence/ground.md#finding-the-ground)).

**A round's ground query** (`0x1001d9d0`, built at `0x1001d9fa`–`0x1001da4f`)
is `[0x41e, 0, 0, 0, 0, 0x208, 0, 0x24]`: classes 1, 2, 3, 4 and 10; nothing
required; **excluded world flags `0x208` and excluded class `0x24`**. Against a
mesh those last two are the batch bits 8 and `0x200` and the triangle flags 4
and 32 — what the round passes through, as above. Against the landscape they
become the **flags word's `0x20` and `0x80`** and the **surface word's `0x02`
and `0x01`**.

- Surface `0x02` is the **water surface**, on exactly the 3630 water faces of
  the 33 maps. **So a round's ground test does not strike it**: a shot into a
  lake passes the sheet and splashes on the bed.
- The other three are on **no shipped face** — 0, 0 and 0 of 275882 — and the
  control is the same scan over the same two fields, which finds the 3630
  (*measured*, `openparkan verify`).
- The round's `0x208` is the walker's; only the class differs (the walker
  excludes class 8, the surface word's `0x04`).

**The landscape's own cell.** `CLandscape` finds the cell under a point by
`floor((x − x₀) × inv)` on x and y (`0x100205d5`), `x₀` being corner 0 of the
stream-2 header and `inv` the reciprocal of a size it computes once in its
constructor: the grid is **cells across from the square stream's second count
field in the NRes directory, and its element count divided by that**
(`0x100178e6`–`0x1001794f`), and the cell is **cell 0's own box**, which it
takes from the stream-2 records and inverts at `0x10017c3f`. Measured over the
33 maps: 16 × 16 on 28 and 8 × 8 on 5, agreeing with the distinct cell corners
on all 33; cell 0's box is the map's extent over that grid on all 33; and the
cell is **49.90 world units on map 41 to 311.28 on `SC_3`** — a per-map figure,
never a constant. openparkan indexes the ground over the map's own grid
(`parkan_sim::ground`).

**What the round does** (`0x1000d0c0`):

- **Bubbles.** It walks its bubble contacts nearer than its face hit. Where its
  life exceeds the sector's strength
  ([shields](shields.md#shields-a-generator-a-deflector-six-sectors)) it
  passes through and loses that strength (`0x1000d1b4`). Otherwise it stops on
  the bubble, runs its hit action group (`+0x4e4`) and spends all its life.
- **A face or the map edge.** It moves to the recorded point and runs its
  `+0x4e4` group for a face (`0x1000d35b`) or `+0x4e8` for the edge
  (`0x1000d36e`).
- **What the groups do** (*measured* on all 66 rounds, the actions *read* in
  [13-control](../../13-control/evidence.md#the-section-5-record)): the
  face group ends or replays its flight effect (19, 8 or 10) and **kills the
  round** — action 17 on 63, invulnerability off and `ILifeSystem` slot 7, so
  node 0's `.exp` plays and deals the hit; 15 on 3; the edge group always **removes** it (15), with no
  explosion. At the **end of its range** (`0x1000d069`, block entry 4,
  `0x1000d390`) 58 rounds explode node 0 with their own `*_end.exp` (action 27)
  — a puff in the air, or for a missile its full blast — and the other 8 are
  killed or removed.

**Beams are rounds.** A laser flies at 10,000 m/s, but every test is a segment
or a swept sphere over the frame, so nothing is sampled and nothing tunnels. 54
of 66 rounds move further than their own radius even in a 0.01 s tick
(*measured*).

## What a hidden piece escapes

### What a hidden node is left out of

Status: *read*.

**Flag 1 of a node's record hides it.** The records are `0x130` bytes, at the
object's `+0x1a8` (count `+0x1ac`), the flags word at `+0x14` and the parent
at `+0x18`. `IAnimation` slot 8 (`AniMesh.dll:0x10005500`) sets and clears the
flag, and with mode bit `0x200` does the same to every node whose parent is
that node, down the tree (`0x100055be`–`0x100055ea`). Slot 7 (`0x100054e0`)
hands the word out. The flag is set by two things:
- a node's last stage ([Hit points](life.md#hit-points));
- a building's action 1 while it goes up, which action 2 clears
  ([32-builder](../../32-builder/evidence.md#actions-1-and-2-hide-and-show-the-building)).

**The sweep.** Over `AniMesh.dll`'s `.text`, every `test` or `and` on a
`[… + 0x14]` operand with bit 0 in its mask, and every `bt` of bit 0 there,
finds **9 sites**. The control is the draw's two, `0x10014e57` and
`0x100150a2`, which it finds. A second sweep, for a load of `[reg + 0x14]`
whose bit 0 is tested within four instructions, finds none at `+0x14`; the
same sweep at any displacement finds 21.

The object's interfaces are set by its constructor (`0x10006b38`–`0x10006b5b`).
`CBuilding`'s errors name two of them: *"Could not obtain IMesh2"* and
*"IJointMesh"* (`Terrain.dll:0x10055ee1`, `0x10055fbd`).

| interface | at | vtable |
|---|---|---|
| `IAnimation` (`0xb`) | `+0` | `0x1002057c` |
| `IMesh2` (`0x18`) | `+4` | `0x1002053c` |
| `IJointMesh` (`0x20`) | `+8` | `0x1002050c` |
| `0x25` (unnamed) | `+0xc` | `0x100204fc` |
| `0x26` (unnamed) | `+0x10` | |

The nine sites:

| routine | where | what it is | a flagged node |
|---|---|---|---|
| `0x10014b30` (`0x10014e57`, `0x100150a2`) | `IMesh2` slot 11 | the mesh's draw | is not drawn |
| `0x100101d0` (`0x10010251`) | `IJointMesh` slot 6 | a subtree draw, which hands each node's batches and matrix to the render queue; `CBuilding` draws its parts through it (`Terrain.dll:0x10058b2c`, `0x10058b7a`) | is not drawn; its children are walked, and carry the flag too |
| `0x10010dc0` (`0x10010dcd`) | the node visitor of `IJointMesh` slot 10 (`0x10010a50`), vtable `0x10020a2c` | the **segment query**, which `IMesh2` slot 6 (`0x10013ef0`) runs per node, with the triangle test `0x10011090` | has no triangle tested: no hit |
| `0x100106d0` (`0x100106d9`) | the node visitor of `IJointMesh` slot 7 (`0x10010550`), vtable `0x10020a20` | a **point-inside test** by crossing parity: the triangle test counts crossings (`0x10010995`, `0x100109a5`), and slot 7 answers the low bit (`0x100106a9`–`0x100106bc`). `CBuilding`'s own query uses it (`Terrain.dll:0x1005ab4d`) | answers "not inside" |
| `0x1000ce90` (`0x1000ce99`) | the node visitor of interface `0x25` slot 2 (`0x1000ccb0`), vtable `0x10020954` | the walk-face query with its 0.5 margin ([24-motion](../../24-motion/evidence/ground.md#finding-the-ground)) | is not stood on |
| `0x10015b60` (`0x10015b69`) | the node visitor of `IMesh2` slot 7 (`0x10013fe0`), vtable `0x10020b84` | the walk-face query along its axis, with no margin | is not stood on |
| `0x1000dfe0` (`0x1000dfe9`) | the node visitor of interface `0x25` slot 3 (`0x1000d410`), vtable `0x10020980` | the push-out ([24-motion](../../24-motion/evidence/collision.md)) | pushes nothing out |
| `0x1001db51` | no vtable | not a node: `[ebp + 0x14]` is a flags argument of a statically linked CRT string-to-integer routine | — |

The segment query's visitor is `0x10010dc0` alone; `0x100106d0` is the
point-inside test.

**The visitors are asked first.** Two node walks call a visitor's slot 0 before
any batch or triangle, and skip the node when it answers 0:
- the flat walk `0x10007e90` (`0x10007f52`), which the push-out, the two
  walk-face queries and the load's `0x1000af10` use;
- the one-node walk `0x10008120` (`0x10008173`), which `IJointMesh` slots 7 and
  10 use.

The one visitor that takes every node, `0x1000b040` (`mov al, 1`), is the
load's. It runs from `IAnimation` slot 2 only (`0x100070c4`, `0x10007268`,
`0x1000728c`), not in play.

**The sphere reads no node.** `IMesh2` slot 9 (`0x10014580`) copies the sphere
that `0x10009510` worked out at `+0x110` and moves it into the world
(`0x100145b5`–`0x100145ec`). Neither sweep hits it or `0x10009510`. So a query
by sphere still meets an object whose nodes are all hidden:
- the command-mode object pick
  ([42-selection](../../42-selection/evidence.md#what-a-building-going-up-is-left-out-of));
- the world's sphere walk that a building's kill asks (`Terrain.dll:0x10025d10`,
  `0x10025d51`), where the mask takes its class.

**Outside `AniMesh.dll`.** Across `iron3d`, `Terrain`, `Control`, `World3D`,
`Effect`, `Behavior` and `Wizard`, slot 7's word has bit 0 tested at five
sites. One is `Effect.dll:0x100061ba`, an effect's hidden attach point
([11-effects](../../11-effects/evidence/sprites.md#a-beacon-lights-glow)).
The other four are in `Behavior.dll`. Each takes a hall-way vertex, asks slot 7
about the vertex's joint, and passes the building over when the bit is set:
- the refit's dock pick (`0x10023d5e`, in `0x10023b60`);
- a factory's creation vertex (`0x10029a71`, in `0x100299a0`), which is
  [36-factory](../../36-factory/)'s *"Plant creation node destroyed"*;
- the transport's mine, vertex flag 8 (`0x10032ad8`, in `0x10032a00`);
- the transport's storage, flag `0x10` (`0x10032d28`, in `0x10032c50`).

`IAnimation` slot 3's query `0xa`, which also answers the word (`0x10005221`),
is asked nowhere: a sweep of slot-3 calls pushing `0xa` finds none, and the
same sweep finds `Control.dll`'s `0xd` and `0xe` (`0x1000f97f`, `0x1000f9a1`).

**Which of them also read the sphere's `0x20c`** (*read* 2026-11-10). A new
building is shown at 40 s and its sphere's task ends at 41 s, and property
`0x20c` reads 1 while that task runs
([32-builder](../../32-builder/evidence.md#upgrading-a-building)). `push 0x20c` stands
at 11 sites in `Behavior.dll`, in six routines: the leave check (`0x1002c100`),
the refit task's slot 7 (`0x1002eaa0`, `M_Task_Reload`, vtable `0x10059be0`), the
transport's tick and route (`0x10032000`, `0x10032870`), the upgrade
(`0x10033410`) and `0x100156b0`. None is inside the four searches above.
- **The refit's dock pick** draws its buildings from `0x100156b0` (called at
  `0x10023c55`), which walks the world's class-3 objects and passes over one whose
  `0x20c` reads 1 (`0x10015732`–`0x10015740`) before it keeps Outposts, plants and
  generators of the clan or an ally. So a building going up is no dock for its
  whole sphere, 0 to 41 s, and the hidden vertex adds nothing.
- **The transport's mine and storage picks** read no `0x20c`; the route that
  calls them (`0x10032870`) asks it of the building it picked — the storage with
  ore aboard, the mine without (`0x10032917`, `0x10032944`) — and, while it reads
  1, clears the walker (`0x1003c540`) and returns 0, so the task stays in state 0
  and runs the route again with the mine and storage it holds; states 1 and 3 ask
  again each tick and go back to state 0 the same way (`0x100324d3`,
  `0x100325dd`). So in the second between 40 and 41 s a transport may **take** a
  new mine or storage, and stands until its sphere ends; and a building an upgrade
  is running, never hidden, is taken and waited on while its sphere runs.
- **The factory's creation vertex** (`0x100299a0`, the construction task's
  `SetTarget`) reads no `0x20c`, and needs none: no production order reaches a
  factory whose own task is still the sphere's. The sphere's order 18 heads the
  factory's list, and `MakeNewOrder` refuses a building so headed every order but
  another 18, whatever its insert mode (`0x100044ab`–`0x100044dd`), so the panel's
  build, the batch loop's and a script's are all answered 0
  ([36-factory](../../36-factory/evidence.md#what-a-factory-going-up-takes)).

**So a building going up**, hidden from its first plan to its code-0 state:
- **is not drawn**;
- **stops no ray.** The world's segment walk (`Terrain.dll:0x100250c0`) asks the
  object for `IMesh2` (`0x1002512f`) and calls slot 6 (`0x1002545e`), which
  reaches `AniMesh.dll:0x10010dc0`. `CBuilding`'s own slot 6
  (`Terrain.dll:0x1005a6c0`) either
  forwards to its mesh (`0x1005a724`) or asks its parts through `IJointMesh`
  slots 7 and 10. Either way a hidden building gives no face. That covers the
  cursor's ray ([42-selection](../../42-selection/evidence.md#what-stops-the-cursors-ray)),
  the sight ray and the outer camera's line. **A round passes through it**
  the same way: its mesh test is `IMesh2` slot 6 (`Control.dll:0x1001da6b`).
  The broad phase still pairs their spheres, but the mesh gives no contact;
- **is not stood on, and pushes no walker out**;
- **is taken by the object pick**, whose kinds table then answers 2, and never
  by its own kill, whose mask has no class 3;
- **is hurt by a blast** (*read* 2026-11-10). The falloff takes each node's
  sphere from interface `0x20` slot 3 (`Control.dll:0x100100ea`) with the request
  at `0x100436e0`, whose fourth word its initialiser sets to 1 (`0x100126f5`): the
  one-node path (`AniMesh.dll:0x1000f3c5`), which takes the node's matrix
  (`IAnimation` slot 4) and its level-0 slot for its current stage (`0x100124d0`,
  from the record's mesh index `+8` and stage `+0x1c`), and answers radius 0 only
  where there is no such slot (`0x1000f40e`–`0x1000f432`). Neither routine tests
  the flag word: the sweep for bit 0 at `+0x14` finds its 9 sites again, the draw's
  two among them, and none in `0x1000f3b0`–`0x1000f6c0`, `0x100124d0` or
  `0x10005320`. With the gather, which asks the agent's sphere, and the falloff's
  own tests — the destroyed bit and radius 0 — reading no node flag either, a

## What a hit does

### The life system

Everything a hit does happens in `Control.dll`, in the same control system that
runs a building's power ([23-economy](../../23-economy/)). The object hands it
out as **`ILifeSystem`** — interface id `0x16` in its `QueryInterface`
(`0x100076f0`), the sub-object at `+4`, vtable `0x1003b59c` — and `Behavior.dll`
refuses to run a unit without it ("Behaviour panic: Cannot receive
ILifeSystem"). Bots and buildings go through the same code.

### A hit, from the round to the node

Status: *read*.

**The `.exp` is the damage.** Its first word is the **hit kind**
(`0x1000ebc0`):

| kind | shipped | what it does |
|---|---|---|
| 1 | 26 — animals, scenery, building and robot debris, `aim` | nothing but the effect |
| 2 | 54 — `bb_*_01` bullets, `bl_*` lasers, `bt_*`, `bp_h`, `bp_l`, `rg_b`; damage 1 on all | the whole damage to the one node struck |
| 3 | 64 — `ba`, `bf`, `bm`, `br`, the big `bb` and `bp`, `fm`, `fr`, `explode_rbr_bomb`; damage 1–800,000 | a blast: shields, then every node in reach |
| 4 | none | handled: shields only, never a node |

and the first two floats are the **damage** and the **radius** — absolute on a
round (agent kind 9), times the node's bounding radius otherwise. When a node
reaches a new damage stage it sends a hit whose damage, with the
[level ratio](life.md#the-difficulty-ratio), is

    level ratio × .exp damage + the life the node lost since its last stage

(`0x10011794`). A round dies from full health, so **a round hits for
`ratio × (its .ndp hit points + the .exp damage)`**. The data bears that out
(*measured*): all 29 direct-hit rounds have an explosion damage of 1 and hit
points ending in 9 — 149, 899, 1,699 — so that the sum is round on 28 of them,
where the hit points alone are round on none. A light bullet `bb_l_01` hits
for 150, a big one `bb_b_01` for 900, lasers for 200–1,700.

**The hit is queued on the object that exploded**, in that object's own list (`+0x578`, its data at
`+0x57c` and its count at `+0x580`), by the damage stage that made it (`0x100117c5`), and that object's
next tick goes through the list (`0x10012ce0`) and hands each hit out:

- **Kind 2** goes to the object and node the round struck. The hit learns
  them from the round's own collision object: when node 0's stage explodes, it
  takes the contact record's face reference — object, node, batch, triangle in
  batch, triangle, as the mesh test wrote it (`Control.dll:0x1001d9d0`) — and
  copies its **first three** into the hit's `+0xc`, `+0x10` and `+0x14`
  (`0x10011479`). A round stopped by a shield bubble wrote that reference
  itself (`0x1000d23f`): the object, node **−2** and the **sector** in the
  third place — which is how a hit "names no node of its own and carries its
  sector" ([shields](shields.md#shields-a-generator-a-deflector-six-sectors)).
- **Kind 3** hits the exploding object's own nodes, then **every object whose
  sphere meets the blast's**, through `ILifeSystem` slot 8
  ([What a blast reaches](#what-a-blast-reaches)).
- **Before anything, the hit tells its object who fired** (message `0x19`,
  `0x1000ebdf`), whatever it goes on to do
  ([31-packages](../../31-packages/evidence/reactions.md#a-hit-pulls-a-unit-in)).
- A hit does nothing if the object that fired it no longer exists, nothing to
  the nodes of **the object that fired it**
  ([Whose hit it is, and whom it spares](#whose-hit-it-is-and-whom-it-spares)),
  and nothing to the nodes of a target that is **invulnerable** (property 162, the control system's
  byte `+0x5b0`, which slot 8, entered at `+4`, reads as `+0x5ac`
  — the `[CS] INVULNERABILITY` debug key sets it on the hero, `iron3d.dll:0x1005e487`,
  and a unit is invulnerable from its arrival at a building it upgrades until
  the new level stands, `0x1003356f`, [32-builder](../../32-builder/evidence.md#upgrading-a-building)).

### What nothing reads in an `.exp`

Status: *read*, as a search.

An `.exp` is 792 bytes on all 144 (*measured*), and every one of them is
accounted for: a 0x18-byte header — kind, damage, radius, **two floats**,
placement word — and twelve 64-byte name pairs, `0x18 + 12 × 64 = 792` exactly.
The two floats at `+0xc` and `+0x10` are **1.0 on all 144**, and **nothing in
the shipped modules reads them**. The search is exhaustive rather than merely
unlucky, and it runs like this:

1. **The bytes only ever reach one pointer.** `.exp` records live in one cache
   in `Control.dll`, the object at `0x10042750`. The index-to-record getter
   `0x1000a200` is called three times in the module, and the other two use the
   `.ndp` cache at `Control.dll:0x10042700` (`0x10008bc0`, `0x10008c56` — 0x4c-byte records,
   which is the `.ndp` stride). So `0x100113db` is the only fetch of an `.exp`,
   and no other module can reach one: `Control.dll` exports `CreateCollManager`,
   `CreateCollObject`, `InitializeSettings`, `LoadControlSystem` and
   `LoadPhysicalModel`, and nothing else, and no module holds the string `.exp`
   at all — the record is found by its `objects.rlb` slot name.
2. **What the fetcher reads.** Tracking the returned pointer through the damage
   stage (`0x100113e0`–`0x10011900`), it is read at `+0x14` (`0x100115d6`, the
   placement word), `+8` (`0x10011749`, `0x1001175c`, the radius), `+4`
   (`0x100117a7`, the damage) and `+0x18`/`+0x38` (`0x100117fa`–`0x10011803`,
   the name pairs) — and nowhere else. It is then stored **at offset 0 of the
   hit record** by the hit's constructor (`0x100129f0`).
3. **Where a hit goes.** A hit is 0x48 bytes and waits in the queue of **the object that
   exploded**, never in its target's: data at `+0x57c`, count at `+0x580`. One place puts a hit
   there, the damage stage, on the object whose node's stage it is (`0x100117c5`). One
   function reads them, the queue walk `0x10012ce0` (`0x10012d17`, `0x10012de0`,
   `0x10012eb2`, `0x10013007`, `0x100130b8`, `0x100130d6`). What else touches the queue is the
   constructor (`0x1000710f`), the destructor (`0x100075f5`), and the two ticks that
   ask its count before they call the walk (`0x1000c80e`, `0x1000cf64`). The target
   is handed the hit itself, by a pointer, through the one interface entry that takes one,
   `ILifeSystem` slot 8, `0x1000ebc0` (vtable `0x1003b59c`), and deals with it there and then.
4. **What they read of it.** The hit's `+0` is dereferenced in exactly four
   functions — the blast-centre average `0x10012d24`, the queue walk
   `0x10012f1f`, slot 8 `0x1000ec81` and the blast `0x10010093` / `0x100100ed` —
   and every one of them reads the record's **first dword only**, the kind.
   `0x1000ff00`, the sector pick, reads the hit's `+0xc` and `+0x10` (its object
   and its node) and never touches the `.exp` at all. The blast's
   `fadd [eax+4]` and `fmul [eax+8]` at `0x10010235`/`0x10010226` are the
   **armour's** linear and square factors, not the explosion's.

**The control**: the same enumeration finds every other field. It finds the
kind at the four hit sites, the damage, the radius and the placement word at the
addresses in step 2, and all twelve names — four of the six scalars and the
whole tail. A search that comes back with that and misses two adjacent floats
between the radius and the placement word is not blind to them; they are not
read.

**What they are for** is a *guess* the format supports and the code does not
settle. They sit between the two magnitudes a hit uses — the damage and the
radius — and the word that steers the effect, and 1.0 on every record is what an
editor writes for a factor nobody touched. A pair of unit multipliers on the
damage and the radius is the reading the layout suggests; a second, unshipped
pair of magnitudes is as consistent with it. Neither is established.

## Whom a hit spares

### Whose hit it is, and whom it spares

Status: *read*, and *measured*.

**A hit names one object as its firer**, an id at the hit's `+0x18`. The damage
stage fills it (`0x10011766`–`0x1001177b`) with the exploding object's `+0x54c`
when that is not 0, and with the exploding object's own id otherwise.

`+0x54c` is **property `0x7f`**. The constructor leaves it 0 (`0x100070c1`); the
property's setter writes it (`0x1000e9d2`, `ILifeSystem` slot 6 through the
thunk at `0x10008000`) and then calls the collision object's slot 6 (`+0x34`);
and one place sets the property — the gun, on the round it has just created,
with the id of the object its own control system belongs to
(`0x1002a398`–`0x1002a3ed`). *Measured*, as a search: `push 0x7f` stands at 12
sites over the 21 modules of the install, and `0x1002a3e8` is the only one in
front of a property call; the rest are three plain arguments of direct calls
in `iron3d.dll` and eight `push`/`pop` pairs of the C runtime, four in
`iron3d.dll` and four in `services.dll`. The scan is by the immediate, so a set
whose id sat in a register would not show; the one it does find is the one the
gun was already known to make.

| what explodes | the firer its hit names |
|---|---|
| a round | the object whose gun fired it: the whole robot, whose parts share one control system ([29-weapons](../../29-weapons/evidence/firing.md#the-rounds-start)), or the building |
| anything else — a node of a unit, of a building, of a tree | the object itself |

**A hit whose firer is gone is worth nothing.** The stage looks the id up — the
queue's slot 11, `GetIGObject` by its own panic string
(`World3D.dll:0x10007860`, called at `Control.dll:0x10011783`) — and asks the
object slot 21 (`0x1001178d`), which answers the agent's `+0x6f0`, the byte
control message 7 sets for an object that is not simulated here
(`AniMesh.dll:0x10002fe0`, `0x10001492`,
[13-control](../../13-control/evidence.md#control-message-7-says-who-simulates-the-object)).
With no object, or a mirror, the damage is 0 (`0x100117b8`) in place of
`ratio × .exp damage + lost life`. The queue walk passes over a hit that is not
above 0 before it looks at its kind (`0x10012f0b`–`0x10012f19`), so such a hit
goes through neither the falloff nor slot 8: no node takes it, on this object or
on another, and nobody is told of it. Its effect is started all the same
(`0x100117d0`–`0x10011897`). A dead unit is deleted the
controller's `+92` ms after it dies
([wrecks](wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw)),
through `KillGameObject` (`World3D.dll:0x100088a0`), so **a round still in the
air when the unit that fired it is deleted goes off for nothing**. A building
is not deleted, and its rounds keep their worth after it is a shell.

**The target's side, in order** (`ILifeSystem` slot 8, `0x1000ebc0`). A kind-3
or kind-4 hit runs:

1. message `0x19` to the target's object, with the firer's id (`0x1000ebdf`);
2. on a building, the door a struck node opens (`0x1000ebf7`–`0x1000ec7e`,
   [24-motion](../../24-motion/evidence/buildings.md#a-shot-opens-a-door));
3. **the shield step**, on a copy of the hit (`0x1000ed26` → `0x1000ff00`),
   which takes what the sector stops off the copy's damage;
4. nothing left of it, and the hit ends (`0x1000ed2b`–`0x1000ed3a`);
5. the target invulnerable, and it ends (`0x1000ed40`–`0x1000ed48`);
6. **the target's id equal to the hit's firer, and it ends**
   (`0x1000ed4e`–`0x1000ed59`). The id is the one the world keeps the object
   under: the system's `IGameObject` at `+0x1c`, slot 9, the agent's `+0x120`
   (`AniMesh.dll:0x10017d60`), which a building passes on to its agent
   (`Terrain.dll:0x100573f0`);
7. every node through the falloff (`0x1000ed5f`–`0x1000ed81`), and then the
   push each destroyed node is given (`0x1000ed83`–`0x1000edb8`, slot 25,
   `0x100102a0`).

A kind-2 hit that names a node runs 1, 2, 5 and 6 and then that one node
(`0x1000edfe`, `0x1000ee0c`–`0x1000ee17`, `0x1000ee29`); one that carries a
bubble's sector runs 1 and the shield step alone (`0x1000ee97`–`0x1000ef3c`).

What follows from the order:

- **It is one id against another, and no clan is asked.** Neither slot 8, the
  queue walk, the shield step nor the falloff reads the owner word (`+0x550`). A
  round is given its gun's at its start (`0x1002a3cb`–`0x1002a3dc`, slot 10),
  and nothing on a hit's way looks at it. A blast hurts the firer's own side as
  it does any other, and so does a direct hit.
- **It spares every node of the firer.** The test stands before the first node,
  on the object, and the object is the whole unit.
- **The firer's shield still pays.** The shield step comes first, so a blast
  that crosses the firer's own bubble from outside is stopped by its sector for
  what the sector holds, and the firer is told of the hit, naming itself.
- **It applies to a direct hit as well**, where it has nothing left to do: the
  collision pass has already given the round no contact with its shooter
  ([The hit test](#the-hit-test)).
- **The hero is an object like the rest.** Its guns are on its own control
  system, so a rocket at its feet costs it a shield sector and no node. At a
  tower's guns it is not the tower: the tower's rounds carry the tower's id,
  and the hero standing in the pod room is struck by them as anyone is.
- **The exploding object's own nodes are not on this path at all.** The queue
  walk hits them itself, before it turns to the others, through the falloff
  alone: no shield step, no invulnerability test, no firer test
  (`0x10012f3b`–`0x10012f59`). The falloff passes over the node that exploded
  (`0x10010066`–`0x1001006e`), a destroyed node and a node whose parent is
  destroyed (`0x10010052`, `0x10010074`–`0x1001008d`). The object is then
  passed over in the list of the others by its id (`0x10012f63`–`0x10012f85`).
  So a unit whose node explodes as a blast takes it on its other nodes, and is
  its own firer to everything else in reach: the firer test never matches there.

**What the data holds** (*measured*):

- **Rounds.** 35 of the 66 readable `BULL` rounds explode as a blast at node 0
  (the 67th, `bm_b_02`, names a `.ndp` and a `.ctl` that `weapon.rlb` does not
  hold), with radii of 2 to 60 m.
- **Guns that are parts.** 62 of the 71 `e_gun_*` records name a round, and 34 of the 62 fire a
  blast. Four of them blast 15 m or more: `e_gun_bl_17` (`bm_b_04`, 60 m and
  100,000), `e_gun_bl_18` and `e_gun_ml_18` (`bm_m_04`, the winged SSM, 45 m and
  60,000) and `e_gun_fl_09` (`fm_h_01`, 15 m and 3,000).
- **Guns built into a machine's or an animal's own controller** are none of those 62: 35 class-2
  components, 28 on seven `e_tur_*` records and 7 on six `BTLU` ones. Three more of the wide blasts are theirs:
  the C04 M02 monster's `bp_b_02` (45 m and 120,000), the C05 M01 monster's `bp_b_03` (50 m and
  820,000) and the large spider's `ba_b_05` (20 m and 1,040). `ba_b_04`, 15 m, is loaded by no gun.
- **No near limit.** Nothing in the data keeps a firer clear of any of them. A gun's target gate has a far limit and none
  near ([29-weapons](../../29-weapons/)),
  and the nearest thing to a minimum range is the AI's distance score
  ([29-weapons](../../29-weapons/evidence/ai-fire.md#how-the-ai-fires)): 22 of the 35 carry
  frame flag `0x10` or 8 and score the same wherever the target stands, and
  the other 13 lose their score only over the last 5 m, where 4 of them blast
  wider than that (`ba_a_02` and `ba_a_04` 10 m, `ba_a_05` 15 m, `br_b_03`
  6 m). So the firer test is what stands between such a round and the unit
  that fires it at a target close by.
- **Everything else.** The `objects.rlb` records name 504 distinct `.ndp`
  members, 12 of which their archives do not hold. The 427 that belong to no
  round hold 1,828 nodes: 1,699 name a kind-1 `.exp`, the effect and nothing
  more, 128 name none, and **one names a blast** — node 1 of `o_tur_la_06`, the
  table the turrets `e_tur_lb_06` and `e_tur_lt_06` share, 80 hit points and
  `explode_rbr_bomb`: 20,000 in 75 of the node's radii, which is 43.4 m on its
  0.579 sphere. **0 of the 458 shipped designs carries either turret.** So no
  placed unit's and no building's death is a blast: a tower that dies under a
  unit standing in it plays an effect and hurts nothing by it. (What stands on a
  node whose stage changes is killed another way:
  [What hangs on a node](life.md#what-hangs-on-a-node-goes-with-its-stage).)
- **What such a node's blast does** (*read* 2026-11-10). The stage that rises
  makes the same hit a round's does (`0x100113e0`–`0x100117c0`): centred on the
  node's own sphere (interface `0x20` slot 3 asked for the node,
  `0x1001158a`), its radius the `.exp`'s times that sphere's (`0x10011755`),
  and worth `ratio × damage + the life lost since the last stage check`
  (`0x10011794`–`0x100117b2`; the life record's `+0xc`, which the routine sets
  to the life as it ends, `0x100118ea`). The object is its own firer
  (`0x10011766`). The queue walk takes its other nodes through the falloff alone
  and then everything in reach, the rounds in the air among them. So the turret's
  node 1, shot to its last stage, would hurt its own unit past its shield and
  everything within 43.4 m for 20,000 × the level ratio. openparkan deals the
  hit a frame after the stage rises.

## How far a blast goes

### How a blast falls off

Status: *read*.

**A blast falls off with overlap** (`0x10010030`). For a node whose bounding
sphere has radius *r* and centre at distance *d* from a blast of radius *R*:

| | damage |
|---|---|
| `d ≥ R + r`, or a node sphere of radius 0 | 0 |
| one sphere strictly inside the other, `d < R − r` or `d < r − R` | the whole blast |
| otherwise | `damage × ((R + r − d) / 2R)³` |

*Derived* from the table: for a node smaller than the blast, the damage jumps
where its sphere comes to lie wholly inside the blast's, from `(r / R)³` of the
whole to all of it: `br_m_01`'s 680 in 3.5 m is 680 on a node of 0.5 m up to 3 m
away, and `680 × (1 / 7)³` = 2 at 3 m. For a node larger than the blast there is
no jump: it runs from the whole at `d = r − R` to 0 at `d = R + r`.

### What a blast reaches

Status: *read*.

**One sphere for the tick's blasts.** The queue walk (`0x10012ce0`) goes over
its hits of kind 3 and 4 first: their centres' mean weighted by their radii
(`0x10012d17`–`0x10012dda`), and about it the radius that holds every one of
them, the largest distance plus radius (`0x10012de0`–`0x10012e42`). One blast
gives its own sphere.

**The world gathers by class and by sphere.** The sphere goes to `CWorld` slot 3
(`Terrain.dll:0x10025f40`, called at `Control.dll:0x10012e82`) with a class mask
of **`0x61c`**: the `1 << class` words of 2, 3, 4, 9 and 10
(`0x10012e44`–`0x10012e6c`) — the `WPNS` objects, buildings, units, rounds and
`STAT` scenery, and not the landscape, which is 1. Slot 3 starts at the world's
root, which is the landscape (the queue's slot 12, `World3D.dll:0x100079d0`),
and walks the tree of objects (`Terrain.dll:0x10025d10`):

- an object is **taken** when its class's bit is in the mask
  (`0x10025d1b`–`0x10025d3a`, the table at `0x1009a5f0`), it answers interface
  `0x18`, and its sphere — slot 9 asked with 2, the agent's sphere in the world
  ([The hit test](#the-hit-test)) — comes within the sum of
  the two radii of the blast's centre, `d² ≤ (r + R)²`
  (`0x10025d89`–`0x10025dff`);
- taken or not, it is **asked for its children** near the sphere (`IGameObject`
  slot 15, `0x10025ef4`), and each of those is walked the same way.

Slot 15 is one body on the landscape and on an agent (`Terrain.dll:0x1008b020`,
`AniMesh.dll:0x10017e00`), and a building hands the call to its agent
(`Terrain.dll:0x10056ae0`): the object's own interface `0x18` slot 8, with the
centre twice and the radius — a swept sphere that does not move.

- The landscape's (`Terrain.dll:0x1001cc70`) walks the cells of its object grid
  that the sphere covers (that interface's `+0x7a38`, 12 bytes a cell) and
  keeps each object in them whose sphere meets the blast's, once
  (`0x1001cfdd`–`0x1001d090`, `0x1001d0e1`).
- An agent's (`AniMesh.dll:0x100142d0`) goes over the list its mesh keeps of the
  children attached to it that answer `0x18`, and keeps each whose sphere meets
  the blast's (`0x10014388`–`0x100143fe`). The mesh adds a child to that list
  on event 2 of message 21, a child attached, and takes it out on event 3
  (`0x10007378`, `0x1000738f` → `0x1000b620`).

**Then each object's nodes, by their spheres.** Every object gathered but the
exploding one is handed the hit through slot 8 (`0x10012f9a`–`0x10012fb4`), and
each of its nodes takes the falloff above against the node's own sphere,
interface `0x20` slot 3 (`0x100100ea`).

**No line is drawn and nothing stands in the way** — *read*, as a search with a
control. The four routines a blast runs through are the queue walk
(`0x10012ce0`–`0x1001317b`), slot 8 (`0x1000ebc0`–`0x1000ef4b`), the shield step
(`0x1000ff00`–`0x1001001f`) and the falloff (`0x10010030`–`0x10010298`), and
between them they call: the gather; an object's id (`IGameObject` slot 9) and
the object an id stands for (`GetIGObject`); the life system of each object
gathered (interface `0x16`) and its slot 8; a node's sphere (interface `0x20`
slot 3); the shield's sphere, sector and strength (the device list's slots 12
to 15, `+0x38`); a building's door (interface `0x17` slot 14); the node update
(`0x10010f30`), a destroyed node's push and the two walks from a node
(`0x10011130`, `0x10011220`); and the queue's own memory. The world's
segment query is `CWorld` slot 7 (`Terrain.dll:0x10024fd0`), the mesh's is
interface `0x18` slot 6 (`AniMesh.dll:0x10013ef0`) and the landscape's
`GetFirstIntersectedFace` (`Terrain.dll:0x100205c0`), and none of the four
calls any of them; nor do the gather's own routines, which ask slot 9 for a
sphere and nothing that takes a face. Two of the callees were not read through
here: the node's sphere, a getter the gun's gate and a seeker use for an aim
point ([29-weapons](../../29-weapons/evidence/rounds.md#a-guided-gun-waits-for-a-lock)),
and the node update, which is handed an amount already settled.

**The control** is the same enumeration over all of `Control.dll`: every call
through a vtable taken from a pointer that was itself loaded from a `+0x44`
field, which is where a control system keeps the world, slot by slot. It finds
slot 7 **once**, at the gun's sight ray (`0x1002a768`); slot 4, gravity, at the
integrator's read (`0x10015887`,
[24-motion](../../24-motion/evidence/ground.md#gravity)); and slot 3 at ten
sites, the queue walk's `0x10012e82` among them. A search that finds the
sight's line where it is known to be drawn, and none in a hit's routines, is
not blind to one there.

So **a blast is stopped by nothing but distance**:

- **A unit in a building's room is reached as one in the open is.** It is the
  building's child while it stands on a face of it, or hovers inside its sphere
  ([24-motion](../../24-motion/evidence/buildings.md#walking-into-a-building)), so
  the walk comes to it through the building's slot 15, and its sphere and its
  nodes' spheres are all that is asked of it: not the roof over it, not the
  walls, not the ground between. And it dies with the node it stands on when that
  node's stage changes ([What hangs on a node](life.md#what-hangs-on-a-node-goes-with-its-stage)).
  A blast of 45 m on a Small Bunker's roof gives every node of a hero in the pod room, 17 m from the burst, the whole of
  it, the node's sphere lying wholly inside the blast's.
- **A round in the air is reached** too
  ([Rounds caught in a blast](#rounds-caught-in-a-blast)).
- **Everything gathered is told who fired**, hurt or not: the message comes
  before the nodes, and the gather's sphere is the object's, not a node's.

What killed the hero in C02 M04's valley Light Tower was no blast
([The hero lost on the tower's pod](#the-hero-lost-on-the-towers-pod)).

## Rounds caught in a blast

### The walk comes to a round in the air

Status: *read* 2026-11-10.

The blast's mask has the rounds' bit. A round is an agent of class 9 with a life system and
hit points on its nodes, so a round the walk comes to inside a blast takes it
like any object, and one whose stage rises goes off where it is. And the walk
does come to it:

- **A round is the landscape's child from its making.** The gun creates it
  through `CreateObject` 9 with the world's root for its parent — the queue's
  slot 12, the class-1 object (`Control.dll:0x1002a368`–`0x1002a387`,
  `World3D.dll:0x100079d0`) — and `CreateObject` adds it as that parent's child
  (`0x10007d56`). `AddObjectToGame` then names no parent (`push 0` at
  `Control.dll:0x1002a57e`) and adds none (`World3D.dll:0x10007f71`).
- **The landscape files every child in its object grid, and refiles it as it
  moves.** A child added tells its parent event 2 (`Terrain.dll:0x1008a87c`),
  and an agent setting its matrix tells it 0 before and 1 after
  (`AniMesh.dll:0x1000209e`, `0x10002427`). The landscape's handler
  (`Terrain.dll:0x1001f150`) sets aside only classes 6 and 7, and for the rest
  switches on the event (`0x1001f576`): on 1 it takes the child out of and puts
  it back into each cell its sphere covers (`0x1001f57d`–`0x1001f766`), on 2 it
  files it, on 3 it drops it. No class 9 test stands on that way.
- **The control** is the same reading where a blast is known to reach: a unit
  or a building `CreateObjectFromScheme` makes is given the same root for its
  parent (`ArealMap.dll:0x100154e1`–`0x100154ec`, the queue's slot 12 again) and
  comes into the grid the same way. And the enumeration of `Control.dll`'s world
  calls ([What a blast reaches](#what-a-blast-reaches)), which finds the sight's slot 7 once and
  the gather among ten slot-3 calls, finds `PlaceObjectOnWorldFace`, slot 11, at two sites alone: the
  ground contact, run for agent kind 4 (`0x1000cb90`, `0x1001b4c3`), and
  `0x10018800`, run only while an object has no parent (`0x1000c286`,
  `0x1001958d`). Nothing there takes a round off the landscape.

So **a blast sets off the rounds flying through it**: every round whose sphere
meets the blast's is told who fired and its node takes the falloff against its
life, its hit points at the level ratio (149 on a light bullet at 1). The firer
test spares none of them, a round never being any hit's firer, so (*derived*) a
salvo's rounds can set each other off and a missile can be brought down by a
blast near it.

### When a round the blast takes goes off, and how it ends

Status: *read* 2026-12-05.

- **At once, in the blast's own queue walk.** Slot 8 runs the falloff on each of
  the round's nodes, offers each destroyed one to the knock-off, and then, the life
  having changed, the walk from node 0 (`0x1000ed5f`–`0x1000edce`). So node 0's stage
  rises there and then: its `.exp` plays and its hit is made about node 0's sphere
  and queued on the round (`0x10011220`), and the round's own tick makes it at its
  queue walk (`0x1000cf70`), a tick on. **No life update is on the way**: a round
  runs none ([13-control](../../13-control/evidence.md#critical-damage-block-entries-6-and-7),
  "Not a round's").
- **No block entry runs.** Node 0 dying marks the round, sets its death time to now
  and its controller's `+92` (`0x100110b1`–`0x100110ce`; 1,000 to 11,000 ms on the 66,
  *measured*: 1,000 on 6, 2,000 on 2, 3,000 on 20, 5,000 on 35, 11,000 on 3), and sends
  its collision object message `0x15` with 7 (`0x100110ee`), which **takes it out of
  its collision manager** (`0x1001fea0`, through the manager's slot 6, `0x1001c410`: out of
  the array the collision pass walks, `0x1001c057`). Entries 2 and 3 are the
  collision response's, for a face or the map's edge (`0x1000d35b`, `0x1000d36e`), and
  a round no manager holds meets neither. Nothing stops its body either — action 0 is
  the groups' — so its tick goes on moving it and spending its range
  (`0x1000cf5f`, `0x1000cf75`–`0x1000d07a`): it flies on, its node 0 hidden at its last
  stage, its flight effects with it, until its range ends — entry 4 then runs
  (`0x1000d390`), its action 0 stopping it and its action 27 dealing node 0 minus a life
  of 0, so nothing plays — or its death time comes and `KillGameObject` takes it and its
  effects (`0x1000d080`–`0x1000d0af`), whichever is first.
- **The sphere is node 0's own.** The falloff asks interface `0x20` slot 3 for each
  node's sphere (`0x100100ea`): its level-0 slot's through its pose. *Measured* over
  the meshes of all 67 `BULL` records: **63** have one node, and on all 63 its slot
  sphere is the header's, centre and radius, to 10⁻⁴; the other four have more.

### The four rounds of more than one node

Status: *measured*, and *read*.

- `ba_b_04` and `ba_b_05`, 8 nodes: a root `Main` of 10 hit points whose own sphere is 0.058 m
  about the origin, a body `Body` of 690 and 890 under it, and six parts of 10 under the body,
  every one a blast of 10 in 15 or 20 m and every one carrying `.ndp` flags `0x70`.
- `bm_b_04` and `bm_m_04`, the winged missiles, 4 nodes: node 0 and three wings on it, each
  5,000 hit points and a blast of 20,000 in 60 m or 10,000 in 45 m.

The walk from
node 0 takes the others whenever node 0 dies (`0x10011130`), each its own stage, `.exp`
and hit — at once when a blast does it, in slot 8's walk; on a hit or at the range end,
where the kill and action 27 run node 0's stage alone (`0x1000eb95`–`0x1000ebaa`,
`0x1000330d`–`0x10003319`), at the round's next queue walk (`0x10013136`). So a winged
missile **deals four blasts**, 4 × (20,000 + 5,000) = 100,000 at a ratio of 1 — the
stat panel's sum ([29-weapons](../../29-weapons/)) — and `ba_b_04` eight, 840 in all.

### A node knocked off a round

Status: *read* 2026-12-18.

**A blast that ends one of the others while node 0 stands knocks it off, for good.**
Slot 8 takes each node of the round in turn by its own sphere, passing
one destroyed or whose parent is (`0x10010052`–`0x1001008d`), and then offers every destroyed
node to the knock-off (`0x1000ed83`–`0x1000edba`). A round's node has a parent and a round is
no building, and the push is never too small: the four rounds' 24 nodes all carry density 1.0,
their level-0 volumes summing to 0.81 at most (`bm_b_04`; `ba_b_04` 0.32), so the mass is held
to 1 and the push is the blast's damage × 0.08, against the `1e-5` that would keep a node on
(*measured*, [How a knocked-off part flies](wrecks.md#how-a-knocked-off-part-flies)). So the node
gets status `0x40` and a flight record. But **a round's tick runs no flight update**: the
update's one caller is the controller tick (`0x1000c833`, in `0x1000bcf0`), and the round's
own slot 22 (`0x1000cbb0`) calls none of it. The flight never ends, so the node stays
flying: its stage is skipped (`0x10011306`), and the walk that follows marks each node under
it carried (`0x100111bd`), skipped too. **None of them goes off** — no `.exp`, no hit — not
then, and not when node 0 later does, for the walk leaves a node marked `0x40` as it is
(`0x100111ae`).

**Nor is it hidden, and it rides on with the round** (*read*). The mesh draw
passes over a node on its own flag 1 and nothing else, in both its loops
(`AniMesh.dll:0x10014e57`, `0x100150a2`): no parent of it is asked. Flag 4 only keeps the
node's own pose from being read again from its frames — the marker `0x1000a2a0` clears every
node's posed byte `+0x110` but one flagged 4 or 8 (`0x1000a2c0`) — and the pose walk's second
half makes every node's world matrix its parent's times its own pose, posed byte or not,
whenever the object has moved (`0x10009153`–`0x1000925a`), which the agent's matrix message
marks (`+0x1fd`, `0x100072de`). So once node 0 has gone off, hidden at its last stage, the
knocked-off node is still drawn, where it hung on node 0 at its last pose, and goes on with
the round until its range ends or its `+92` is up, when `KillGameObject` takes the lot.

**A node the blast leaves standing** goes off with node 0 as before, for the life it has left
(its hit is `ratio × damage + ` its life at its last stage check, `0x10011794`). Node 0 is
taken first, so a blast that ends node 0 passes over every node whose parent node 0 is — a
winged missile's three wings — and they go off; `ba_b_04`'s body is passed over the same way,
but its six parts, whose parent is the body, take the falloff by their own spheres, and one of
10 hit points it ends is knocked off and never goes off.

**In openparkan.** It sets a blown round off where its node 0's sphere is, there and then, makes its
hit at its next step, and flies it on hidden and out of the collision pass until its range
ends or its `+92` is up; it takes a round's blast on each node by the node's own sphere, node 0
first, passing one whose parent is gone; a node the blast ends while node 0 stands is knocked
off with everything under it and never goes off; the others go off a step after node 0, for
the life they have left. A blown round draws nothing but the nodes a blast knocked off before,
each at its rest pose on the round, flying on with it.

## The hero lost on the tower's pod

Status: *read*, *measured* and *seen*, 2026-12-18 and 2026-12-20.

In C02 M04 the hero is lost on the control pod of the valley Light Tower ("Let's Play -
Parkan: Iron Strategy", Part 4). **No round killed it: the tower's own step did**
([What killed the hero](#what-killed-the-hero)).

### No gun of the mission did it

Every gun of the clans' machines the mission places has a blast of 3.5 m or less: the medium rocket `br_m_01`, 3.5 m and 680 (two each on `24mtrk1` and
`24mwel1`, the two that start beside the hero, and on the four `24mtrke2`), the howitzer
`bb_m_02` and the flamer `bf_m_01`, 2.5 m; the two small walkers 65 and 90 m from the tower
carry autocannons, a direct hit of 150, and the lasers hit directly for 235 to 750 (12 of the
14 unit designs placed, *measured*; the other two are the hero, whose own missile blasts 7 m, and
`bird`, whose `ba_a_02` does 500 in 10 m to 300 m, and whose two start 1,274 and 1,292 m from the tower). So no unit's round bursting outside the tower
reaches the pod room: one that killed the hero would have had to burst within a few metres of
it, inside, or strike it. The recording, 1312.5–1313.5 s at 30 frames a second, shows the hero walking onto the pod, its figure whole and green on the
panel to the last frame, a white flash over the floor before it at 1313.3 s, and *Mission
failed* at 1313.5 s: one hit, not a wearing down. Seen again at 20 frames a second from 1312.0
s, the pod room's walls and the floor stand clear in every frame until the white rises from the
bottom of the view at 1313.1 s; nothing crosses the view before it.

- **The towers' own guns are not it** (*measured* 2026-12-18). Three buildings of the mission
  carry guns. The valley tower `mtow01` itself carries two `e_gun_fc_08` Huge Flame Throwers,
  `bf_f_01`, 790 in a blast of 6 m to 250 m, the one blast in reach wider than a unit's; but
  they hang on its turret's `Base_R` and `Base_L`, children of the socket node whose loss took
  the turret at 1290.75 s, and the walk from a destroyed node hands each child a hit of minus
  its life (`0x100111df`–`0x100111ed`), a building's part never being knocked off
  (`0x100102a0`), so both were destroyed and hidden 22.75 s before; a gun with no life fires
  nothing ([29-weapons](../../29-weapons/evidence/firing.md#where-the-takt-stores-the-report), report 5). The
  plateau tower `mtow02`'s two `e_gun_fc_01`, 640 in 2.5 m to 500 m, stand 1,018 m off, and the
  Small Bunker `sbunk01`'s two flamers, `mtow01`'s own kind, 539 m off against their 250.
- **One hit is enough at any life** (*measured*). `hero24`'s chassis `R_H_02` has 9 vital nodes
  of its 10 and its turret `o_tur_ha_02` 8 of its 36, 200 to 380 hit points each, against some
  7,350 for the whole: any one destroyed ends the hero
  ([What a damaged node draws](wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw)),
  with its life arcs at about 95% or more and, the node going from whole to nothing in the one hit,
  no frame of the panel showing it damaged. So the panel's whole figure does not ask for a
  great blast: a direct hit of 200 to 380 on one limb, after the shield and the armour, is
  enough, which a laser's 235 to 750 or a rocket's 680 is and an autocannon's 150 is not.
  A wingman's rocket or a laser through the door has no way in
  ([below](#what-killed-the-hero)), and the hero's shield stands in front of both.

### In the tick the hero is lost, the tower falls to its hull

Status: *measured* and *seen* 2026-12-20, *derived* where marked.

Four measures of the last second meet.

- **Its sound.** Matched over the whole of Part 4's sound track, 2,662 s, by normalised
  cross-correlation against the 167 members of `sounds.lib`, `Exp_frt.wav` stands above 0.5
  once: at 1313.638 s, 0.987 over its first 0.6 s, out of half a second of near silence (RMS
  about 100). It is a building's sound: the effects `exp_frt_b` and `exp_frt_m` alone name it,
  and `explode_frt_b.exp` and `explode_frt_m.exp` alone name them — every `fortif.rlb` table,
  all 18 nodes of `fr_m_tower` among them, and `parts.rlb`'s 13 building parts, the radar dishes,
  building deflectors and mine upgrades; no module names any of the four, and `intsys.rlb`'s
  parts, the hero's internal ones, name no explosion at all. The death view's first frame is
  1313.483 s, so the sound comes **0.155 s after it**. *The control* is Part 6, whose two hero
  deaths in the Small Bunker's pod room under a raid's winged missile give `Exp_frt` **0.17 and
  0.18 s after their death views** (834.33 s after 834.150, 1482.04 s after 1481.867), the
  missile's one blast having reached both the bunker and the hero; and whose 2417.14 s gives
  one at a building's explosion, with play going on and nobody lost. So a building node rose a
  stage **in the tick the hero was lost**. No launch, flight or hit of any gun is matched above 0.4 in
  1310–1313.6 s, but Part 6's killing missile's own `hit_mis_metal.wav` is not matched either,
  so that absence is no evidence; nor is the hero's own `Exp_rbr.wav`, heard at neither of
  Part 6's deaths.
- **The white under the cockpit is the pod's.** It rises from 1313.1 s as the hero steps on;
  the reload's take shows the same white on the same pod from 1562.5 s, before the capture
  puts the player at the tower's gun at 1564.0 s. At 60 frames a second, 1311.0–1313.467 s,
  nothing else crosses the view.
- **The hull was at half its life.** The target panel's life arc
  ([35-hud](../../35-hud/evidence/target-panel.md#total-health-the-teal-arc)) stands full until 1284.3 s and
  falls in single frames: at 1284.3 and 1288.9 s after the hero's cannon (`H_fire_cannon.wav`
  at 1283.7–1284.2 and 1288.2 s), at 1290.8 and 1291.3 s with the turret, and then at
  1293.5, 1295.4, 1300.4, 1302.9, 1307.7, 1309.7 and 1311.9 s, with the hero inside and no gun of
  its own heard. Read by the rows of its own sprite it leaves **about 86% after the turret and 78% at 1312 s**
  ([C02 M04's two Light Towers](life.md#c02-m04s-two-light-towers)). And the panel draws each node by its life,
  (0.5, 0, 0) + life × (−0.5, 0.5, 0) ([35-hud](../../35-hud/evidence/target-panel.md#the-unit-in-the-middle)):
  the tower's base, its widest band, goes from red − green = −126 at 1260–1275 s, whole, to
  −87 at 1295 s, −53 at 1302 s, −22 at 1308 s and **−9 at 1312.0 s** — by that rule a node at
  **about 0.54 of its life** (*inferred*, the light taken to add alike to red and green). With
  the turret's 27,506 that is 83% of the tower's 329,509; the arc's 78% is 15,000 less, the deflector's 12,001 and some 3,000 besides, gone by 1290.8 s: what the tower lost
  after its turret, some 28,000, went into node 0, the hull, 60,000 in two stages, which leaves
  the first at half.
- **The last view is lit by a large building node's explosion.** The view at the hero's loss
  is the command camera at the hero's x and y, 16 m over the top surface there, level and
  looking toward the hero's right ([40-command-mode](../../40-command-mode/evidence.md#view-state-4-the-second-camera);
  `iron3d.dll:0x100a4e50`, the surface `0x100a14d0`, the 16.0 at `0x100e5c8c`), and
  it holds still: the cliff ahead and the ground under it are lit yellow-white. An
  `exp_frt_b`'s light is (2, 1, 0) with a range of 15 × the explosion's scale, which on a
  building node is the `.exp` radius × the node's bounding radius
  ([11-effects](../../11-effects/evidence/running.md#what-an-explosion-plays)): 1,985 m on the
  hull, 290 to 880 m on the interior's nodes; a deflector node's `explode_frt_m`, 3 × 0.88,
  lights 40 m. Part 6's two death views are lit the same way.

So (*inferred* from the four) **the hull left its first stage as the hero was lost**, and
(*derived*) **the tower went with it.** The walk from a node whose stage rose hands every child
minus its life (`Control.dll:0x100111df`): nodes 1 to 3 and 12 to 17 with hit points, the deflector on node
17, and the interior's nodes of 0 hit points, which copy the hull's stage
([life.md](life.md#a-node-of-0-hit-points-copies-its-parent)) — the pod room's floor, node 9, and the pod,
10 and 11, that the hero stood on. The hull is left alone, under a fifth, and burns out. The
engine does this as read: 0.826 → 0.090 in the tick, a shell 10.1 s on
(`c02_m04s_valley_tower_falls_to_its_hull_as_the_hull_passes_half_its_life`). The
91.7% the tower keeps without its turret and all that hangs on it
([life.md](life.md#c02-m04s-two-light-towers)) has the hull whole: it is
the tower before the next 28,000.

### What killed the hero

Status: *read* 2026-12-20.

**Nothing struck the hero: the tower's step killed it.** The hero on the pod stood on the pod room's floor, `i08`, node 9, one of the interior's nodes that copy the
hull's stage, and so was the tower's child hung at it. As that node took the hull's step, the
stage check handed each child hung at it the life system's kill
([What hangs on a node](life.md#what-hangs-on-a-node-goes-with-its-stage)), which empties node
0 past shield and armour and writes the owner word `0xfffe`: the first of the two ways below.
So the full sectors, the whole figure and a death in the tick of the tower's fall are what the
read gives, the one sound in the tick a building's.

The search that ruled a round out stands. The hero is lost when its record goes (`0x1007d4e0` → `0x100751a0`), and a record goes two ways: the frame's record update
finds its owner word `0xfffe` (`iron3d.dll:0x1007d6e0`–`0x1007d729`), which only a destroyed
node 0 or vital node writes (`Control.dll:0x10011098`) — a hit or the life system's kill; or
its object is deleted, `DeleteGameObject` sending game message 2 (`World3D.dll:0x10008855`,
the callback's case at `iron3d.dll:0x10060732`), which for a live unit only the agent's own
message (6, `0x16`) asks (`AniMesh.dll:0x10001602`), whose sender is not established: of the
install's 197 calls through `[eax…edx + 0x34]`, the slot the message goes through, none has 6 and `0x16`
pushed in the ten instructions before it, where the same search finds the state message (6, 7)
at 21; a sender that keeps either in a register or a field would not show. The room going from
under it is neither by itself.

To the last frame the panel shows its six sectors full, its battery nearly so and its life arc
whole; a sector holds 1,850 × 0.9 = 1,665, more than any one round or blast of the mission brings
(*measured*, 790 at most, the flamers' of the tower and of the Small Bunker; 750 of a unit's, a laser's), so a killing blast would have had to go off inside the hero's bubble, 2.18 m, or
something to pass the bubble. Kind-1 hits, which every node of the tower and of the hero names, do
nothing (`0x10012f23`–`0x10012f2c`). No round from the air comes near: from 120 m out toward
the hero on the pod, every one of 774 directions over the ground meets the roof 13 m over it,
the nearest 12.27 m from a vital node's sphere
(`c02_m04s_valley_towers_pod_room_is_out_of_reach_of_every_round_from_the_air`), and from the
hero's eye no line runs out of the room but 27 to 44 m up the ramp behind it. The radar holds
no enemy within its 400 m from 1290 s on — the generator and the tower, and two of the
player's own units 24 to 52 m off. Every blast that reaches the hero reaches the hull whole,
whose sphere holds the whole tower, so one blast would do both, as the missile did in Part 6;
none was needed.
