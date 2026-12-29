# Evidence: rooms

What [rooms.md](../rooms.md) rests on, under the same headings. A *cell* is a
node of a building's mesh that is drawn on its own: a room, or a piece of the
outside. A *portal* is a quad that names the cell beyond it: most span a doorway
or an opening, and the green signs are portals too.

## What is drawn, from outside and from inside

### A building is drawn cell by cell through its portals

Status: *read*.

`CBuilding` splits its mesh into **cells** and draws only the ones the camera
can see. The lists are built once, as the items are filed
(`Terrain.dll:0x100580b0`):

- node count into `+0xa0`, a byte per node into `+0x98` (drawn this frame) and
  a dword per node into `+0x9c` (the node's stream-1 flags, property `0xe`);
- node 0 always goes into the **exterior** list at `+0x80`;
- every other node whose flags carry **4** is a cell: with flag **1**, the
  interior bit, it joins the **room** list at `+0x74`, otherwise the exterior
  list.

*Measured* on `fr_b_plant`: 0x4 marks `o01`, `o03` and every `i*` room; the
three door nodes `i05`, `i19`, `i21` carry `0xd1` — no 4 — so each is drawn
with the room it hangs under, and `i16`, `i17` (`0x451`) with `i15`.

`CBuilding::Render` (`0x10058b90`) then:

1. culls the building's bounding sphere against the six frustum planes and
   hands the draw to its agent when it is out;
2. clears the drawn bytes and empties the portal queue at `+0x8c`/`+0x90`;
3. **camera outside the building's sphere**: draws the exterior list's entry 0
   and marks every exterior node drawn;
4. **camera inside it**: walks the room list, turns the camera into each room's
   frame (node matrix, property 2) and keeps the rooms whose box it lies in,
   then draws each;
5. drains the queue `CBuilding::PortalDrawNotify` (`0x1005a5d0`) fills as those
   cells draw: a portal names a node, and a node not yet drawn is queued — an
   interior one marks itself drawn, an exterior one marks the whole exterior
   list. Each queued node draws as a room if its flags carry 1, else as the
   exterior.

**The steps, read closer** (*read* 2026-12-15). `Render` is entered on the interface at
`CBuilding +0x10`, so its own offsets are `0x10` short of the object's.
- **The sphere** is the agent's own, `IMesh2` slot 9 asked with 2 (`0x10058c5e`,
  `AniMesh.dll:0x10014580`). The camera counts as **inside** only when its parent
  (`IGameObject` slot 3, `0x10058f01`) answers class 4, a unit (`0x10058ff6`), and the eye
  lies within that sphere (`0x10059122`–`0x1005915b`); a camera with no parent, or another
  class, leaves the kept rooms none, and the building draws as from outside.
- **Which cameras hang on a unit** (*read* 2026-12-15). The cockpit's camera is made under its
  unit's object (`Control.dll:0x10023910`, `CreateObject` with the control's object for parent), and
  the outer camera is attached to the unit it follows (`iron3d.dll:0x100389c8`). A building's own
  camera, the one a tower's or a bunker's guns are looked through, is made the same way under the
  building, class 3, which the camera's own make tells apart
  (`Control.dll:0x100238c0`–`0x100238c9`). The view camera `0x100364a0` hands `AddNewObjectToGame`
  its fifth argument for the parent (`0x100366a5`–`0x100366b4`), and its two makers pass the level's
  `+0xae0`: the command view's two cameras (`0x10036db1`) and the briefing's (`0x10031527`); the
  outer camera's make passes 0 and attaches it later (`0x10038b5e`). `+0xae0` is what the mission
  load's `AddNewObjectToGame` of the landscape answers (`0x100a2322`–`0x100a2327`), and the
  landscape's `IGameObject` slot 11 answers 1 (`Terrain.dll:0x1001f140`). Nothing moves those
  cameras on: an attach refuses a child that has a parent (`Terrain.dll:0x1008a7aa`–`0x1008a7b6`),
  and the three attaches in `iron3d.dll` that pass −1 for the joint are the outer camera's and the
  hero's two (`0x100389c8`, `0x1006045a`, `0x1006392b`). So **the command view, the second camera
  and the briefing never stand in a building**, nor do a tower's or a bunker's guns: from any of
  them every building draws its exterior and what its portals name.
- **From outside, node 0 is drawn with everything under it.** `IJointMesh` slot 6
  (`AniMesh.dll:0x100101d0`, called at `0x10058b2c`) draws a node's slot unless the node is
  hidden, then visits every later node whose parent it is (`0x100103c0`–`0x1001042b`),
  passing over a room, flags 5 (`0x100103e5`), and visiting nothing under a node whose
  flags carry `0x10` (`0x10010394`). *Measured* over `fortif.rlb`'s 30 meshes and 516
  nodes: node 0's walk reaches 243 and the rooms' walks 273, **none both and none
  neither**. So a door node, `0xd1`, and the pod's `0x451` are drawn with the room they hang
  under, and nothing under them is.
- **The rooms kept from inside** (`0x10059166`–`0x1005986a`), in the list's order: the first
  must hold the eye in its level-0 box, in its own frame, **and** in its mesh, the count of its
  triangles along its z (`IJointMesh` slot 7, `AniMesh.dll:0x10010550`, the test
  [10-sky](../../10-sky/evidence/weather.md#the-weather) reads for the rain); each after it only its
  box grown by 1.0 on every side (`0x1009a168`, `0x10059583`–`0x1005964c`). With none kept the
  building draws as from outside. A kept room draws at level 0 (`0x10058b63`).
- **The queue** is drained after them, its count read again on each pass
  (`0x10059ac9`–`0x10059ae1`), so a queued room's own portals queue more the same frame, to
  any depth, each node once. A queued room draws at level 0 (`0x10059b32`), a queued exterior
  node by node 0's walk (`0x10059b4b`).
- **The fade runs as each portal batch is filed**, inside `CShade`'s mesh draw (`0x10045d30`,
  before its `ret` at `0x10045e38`), so the far test
  ([How a portal quad is drawn](#how-a-portal-quad-is-drawn)) is per batch and per frame.

### What a building draws, in all

**A building draws**: from outside its sphere, or to any camera not on a unit, its
exterior; from inside, the rooms the camera stands in; and then every room a drawn portal
names, as the portal's batch is drawn
([What a doorway shows](#what-a-doorway-shows)) — always through a sign or an open portal, and through
a `DEFAULT` doorway only while the camera is within far of it and the door the doorway is tied
to, if any, is not shut ([Shut doors](#shut-doors)).

**The engine** draws a building cell by cell as the game does, node by node, for the eye it draws
with, and each portal quad by the fade, the eye's own field of view taking the zoom
(`parkan_sim::cells`, 2026-12-15). It ties each building's doorways to its doors as the load does
(`parkan_sim::cells::doorways`) and names no room through a tied doorway while every door it is tied
to holds its channel at 0, whole and shown. Each tied quad faces its door from 0.001 to 0.93 m off
(*measured*, the tie's own segment). And only the cockpit's camera and the outer camera on a unit
count as inside (`Play::camera_on_a_unit`; both 2026-12-15). *Measured* on Mission 04's Large
Factory: from the HQ, some 550 m off, its exterior and the rooms `i06`, `i18` and `i20` that open
portals and signs name are drawn, and not the hall `i01` nor the pod room `i15`; 30 m in front of
the entrance the hall is not drawn while the front door is shut, and is once it moves; 300 m in
front of it the hall is not, and is at a field of 0.2; on the pod its room is. From Mission 03's
bunker command view the bunker draws as from outside, where the hero's own eye on its pod stands in
a room
(`the_bunkers_command_view_draws_the_bunker_as_from_outside_and_the_hero_on_its_pod_does_not`).

## What a doorway shows

### What a portal names

Status: *read*, and *measured*.

`PortalDrawNotify` is slot 4
of the interface at `CBuilding +0x10` (vtable `0x1009b4ec`, whose slot 11 is
`Render`), and takes one argument, a face handle. It hands that to the
building's `IMesh2`, interface `0x18` (`CBuilding +0x2c`, so named by its
constructor's panic at `0x10055efa`; the notify reads it as its own `+0x1c`),
slot 3 (`AniMesh.dll:0x100134d0`), and reads the node
from the answer's `+0x18` (`0x1005a5ed`–`0x1005a5fc`). That slot fills `+0x18`
with the face's **batch record's `+6` halfword** plus its part's first node
(`0x1001353e`–`0x10013550`), and the notify refuses a node past the count
(*"Illegal joint #"*, `0x1005a60d`). *Measured*: that halfword is `0xFFFF` on
14520 of the install's 15153 batches and a node index on the other 633 — the
batches flagged 8, every doorway and portal quad — and on **625 of the 625** of
those that lie in a level-0 slot it is another node than the batch's own: the
room beyond. On `fr_b_plant` the entrance quads on `o01` name `i06`, `i06`'s
name `o01` and `i01`, and the `PORTAL_001` pair at the ramp's foot names `i15`
from `i13` and `i13` from `i15`.

### Who calls the notify

Status: *read*. `CShade`'s portal fade does, as each portal batch is drawn.

Interface `0x18` is `IMesh2`'s, and
`CBuilding` answers it with this interface at `+0x10` (its inner
`QueryInterface`, `0x10057c20`, jump table `0x10057d13`): a stand-in for its
real mesh at `+0x2c` whose slots pass on to the mesh's (slot 3, `0x10056c10`)
except slot 4, the notify, slot 6 (`GetFirstIntersectedFace`, `0x1005a6c0`) and
slot 11, `Render`. `AniMesh.dll`'s own `IMesh2` slot 4 is a bare `ret 4`
(`0x10007e80`), so for every mesh but a building's the notify does nothing.
1. `Render` hands that interface to `CShade` as the mesh it is drawing:
   `StartMeshRender`, `CShade` slot 5 (`0x100437c0`, called at `0x1005991f`),
   keeps it at `CShade +0xcb0`.
2. `CShade`'s mesh draw, slot 21 (`0x10044ea0`), asks that mesh for each
   batch's record (slot 3, `0x10045016`) and reads its first word. A batch
   carrying 8 and `0x20` is skipped whole (`0x10045044`–`0x1004505a`); one carrying 8 or
   `0x100` is filed translucent ([07-objects](../../07-objects/evidence/materials.md#what-a-blended-batch-writes-and-the-alpha-tests-reference)).
3. Once the batch's primitive is built, a batch carrying 8 goes to
   `0x1002c4d0` (`0x10045d30`, its only caller), which sets the primitive's
   alpha and calls the mesh's slot 4 with the batch's face (`0x1002c65e`) —
   or does not.

### How a portal quad is drawn

Status: *read*, and *measured*.

`0x1002c4d0` takes `d`, the distance
from the camera, `CShade +0xb98` (column 3 of the camera's matrix,
`0x1004651f`), to the primitive's first vertex, the first corner of its first
triangle (the primitive's slot 5, `0x1003c340`, a length through `Ngi32.dll`'s
reciprocal square root, `g_FastProc` entry 11). `f` is the camera's field of
view across, in radians (`ICamera` slot 7's `+0x14`, the angle slot 6 sets,
`0x100848a0`): **the field the frame is drawn with** (*read* 2026-12-15). A view hands
itself to `CShade` as its draw begins (its slot 3, `Terrain.dll:0x10081ba0`, calls
`CShade::StartOfFrame`, slot 30, `0x10045ef0`, at `0x10081be5`), which keeps the camera at
`+0xc` (`0x10045f3c`), the eye at `+0xb98` and a copy of slot 7's field at `+0xbb4`
(`0x100465d8`); slot 7 itself reads the view's own field afresh on each call
(`0x10084918`–`0x1008492f`). The doorway's branch reads `+0xbb4` (`0x1002c44c`,
`0x1002c463`), the sign's asks slot 7 (`0x1002c52f`). So it is 1.3 on the cockpit's camera,
whose value 2 is 1.3 on all 61 controllers, and on the outer camera
([10-sky](../../10-sky/evidence/day.md#the-lens-flare)), and it is **what the zoom has made it**: at the zoom's
0.2 ([30-turrets](../../30-turrets/evidence.md#the-zoom)) a doorway is black and its
room left out only from 1.3 × 95 ÷ 0.2 = 618 on (*derived*). By the batch word:
- **`0x10`**: the alpha runs from 0 where √d is 2.6 ÷ f to 1 where it is 7.8 ÷ f
  (`0x1009a8ec`, `0x1009a8f4`), and the room beyond is always drawn;
- **`0x40`**: the alpha stays 0 and the room beyond is always drawn;
- **neither**: from `0x1002c410`, near = 1.3 × `PortalNearDist` ÷ f and
  far = 1.3 × `PortalFarDist` ÷ f (`0x1009a908`), **75 and 95 at the game's 1.3
  rad**; the alpha is 0 within near, 1 beyond far and runs between, and **beyond
  far the notify is not called**, so the room beyond is not queued.

The alpha is written to the primitive's `+0x90` (`0x1002c63a`), its copy of the
material's ambient alpha (the material block at `+0x70`, `0x10029aa0`, whose
`+0x20` the draw also tests against 1 at `0x10045567`), which is the alpha the
device takes ([07-objects](../../07-objects/evidence/materials.md#how-a-material-reaches-the-device)):
0 is not drawn at all, the alpha test dropping it, and 1 is opaque. So a
`DEFAULT` doorway is gone near by and a black wall far away, the black standing
in front of the room left undrawn behind it; and a sign is gone within 4 of the
camera and whole from 36 on, at 1.3 rad.

*Measured*, over the 633 batches flagged 8: **397** carry neither `0x10` nor
`0x40`, every one `DEFAULT`; **66** carry `0x10`, all 36 `PORTAL_001` and all 30
`PORTAL_004`, and no other batch in the install carries `0x10`; **170** carry
`0x40`, all `DEFAULT`. None carries `0x20` in the file; all carry `0x100`, and 307 `0x4000`.
`fr_b_plant`'s level 0 holds 32 of the 397, 4 signs and 9 open quads, the two
at the entrance on `o01` among them (`0x148`). `PG23.0` is an atlas of arrows
and pictograms, which the `PORTAL_*` materials' green ambient lights: these are
the signs *"follow the signs to the main engine room"* speaks of.

`PortalNearDist` and `PortalFarDist`, registered as variables at
`0x1005f24d` and `0x1005f26f`, are the render settings' entries 27 and 28, 75 and 95 by default
([10-sky](../../10-sky/evidence/colour-and-fog.md#the-render-settings)), and `CShade` copies them to
`+0x1660` and `+0x1664` (`0x10046d77`, `0x10046d8e`) for the fade.
`Ngi32.dll` exports `n3dGetPortalClipRect` and no module imports it: a portal
does not clip what is drawn through it.

*Seen*: in the recording at 98–99 s, at the foot of the Large Factory's stairs,
green arrow signs stand on both walls of `i13` and a green band at the far end
of its ramp, and a green translucent sheet fills the left of the frame.
openparkan draws them from the same place.

## Shut doors

### A doorway is tied to the door in it, and passed over while the door is shut

Status: *read*, and *measured*, 2026-12-15.

The `0x20` the draw skips a portal batch by is the face source's
(`AniMesh.dll:0x100135d4`–`0x10013647`), over items the mesh's load files:
1. **The load ties the doorways** (`0x1000af10`, the last step of every `IAnimation` slot 2 load,
   `0x10007268`, `0x1000728c`). It poses the mesh at rest (`0x10008b30`) and walks every level-0
   triangle of a node flagged 4, a cell, in a batch whose word carries 8 (`0x10007e90` with the words
   at `0x1000afd7` and `0x1000afe7`). For each, the visitor (`0x1000b050`) casts a segment from the
   triangle's centroid along its own normal, one unit long (the stored normal over 32767,
   `0x1000c650`), through the mesh's own segment query (`IMesh2` slot 6, `0x1000b208`) with a filter
   of nodes flagged **`0x80`** and no batch flagged 8 (`0x1000b1c7`–`0x1000b1dd`). The node it strikes
   first is filed against the portal's batch (`0x1000b20f`–`0x1000b255`, the 16-byte items at the
   mesh's `+0x1d4`) and marked `0x1000` in its runtime flags (`0x1000b25a`–`0x1000b279`).
2. **A channel on a struck node takes `0x100`** (`Control.dll:0x10009a7e`–`0x10009a93`, as a state
   is set), and as its item plays it sets its node's runtime `0x20` while its value is 0 and clears
   it otherwise (`0x10021c9a`–`0x10021cd0`, `IAnimation` slot 8 with `0x20`). A door filed shut holds
   0 ([Walking into a building](buildings.md#walking-into-a-building)).
3. **The face source marks the batch** when it has an item and every item's node carries `0x20`,
   lacks the hidden flag 1 and stands at stage 0 (`+0x1c`, the block its damage draws,
   [26-damage](../../26-damage/evidence/life.md#hit-points)), and the mesh draw skips it whole
   (`Terrain.dll:0x10045044`–`0x1004505a`): no black quad, and no room named.

*Measured* over the install (`openparkan verify`): of the **625** level-0 portal batches on cells,
**102** are tied, every one a `DEFAULT` doorway with neither `0x10` nor `0x40`, by **112** ties to
**all 56** door nodes, `0xd1`, the only nodes in the install flagged `0x80`. Each door stands in a
doorway room (`0x445`) with one tied doorway on either side of it, naming the room beyond: the Large
Factory's `i06` holds the front door `i05` and the doorways to `o01` and to the hall `i01`, `i18`
and `i20` the side doors `i19` and `i21` and the doorways to `o03` and to `i10`. `fr_b_ruin`'s,
`fr_b_tower`'s and `fr_l_gener`'s double doors tie both leaves to each doorway. No sign and no open
portal is tied, where the same search ties the 102. So **a shut door hides the room behind it**,
whatever the distance: through the Large Factory's open entrance quads the eye reaches `i06`, and no
further by that way while `i05` is shut. And it **shows from any distance**, the quad that would
black it out from afar being the one passed over: *seen* in "Let's Play - Parkan: Iron Strategy,
Part 9 "Dead City"" (jCwaTHDE8RM, 0:54, 0:59 and 28:38) on the Research Center from about 220 m and
on the Large Factory. openparkan passes the quad over too (2026-12-23).

## Black patches that are not doorways

### `DEFAULT` without the portal bit is an ordinary black batch

Status: *measured* 2026-12-15, and *read*.

624 of the install's batches wear `DEFAULT`: 567 carry 8, and **57** do not. All 57 carry
the word `0x100` and nothing else, and each is one triangle, or two on three of them:

| where | batches | what they are |
|---|---:|---|
| level 0 of the whole model | **26** | |
| — `static.rlb`: `s_tree_0_80`, `_86`, `_92` | 6, 1, 6 | a pyramid 1.28 m across at the foot of `s_tree_0_80`'s box, another 0.32 m across at the foot of `s_tree_0_92`'s, and a sliver of 0.006 m² |
| — `intsys.rlb`: `o_dsh_b_03`, `o_eng_l_01`, `o_pws_f_01`, `o_pws_f_df` | 2, 4, 4, 2 | slivers of 0.001 to 0.003 m², and the bottoms of the two `o_pws_f_*` boxes |
| — `turrets.rlb`: `o_tur_ha_02`, the hero's turret | 1 | a sliver of 0.006 m² on its `Eye` node |
| level 0 of a damage variant | 8 | one on each of the three mines, the three stores and two factories, 10 to 110 m² |
| a lower level of detail | 23 | 19 on the buildings, among them squares 11.5 m across at x ±25.9 on three factories' `o03`, where level 0 has its side doors' doorway quads, and 4 on two bunker turrets |

Nothing read in the draw passes them over: the mesh draw skips a batch by its word only for 8
with `0x20` ([Who calls the notify](#who-calls-the-notify)), and `DEFAULT` is a
material `Material.lib` holds, blended on alpha with a black diffuse and an opaque black
texture. So **they are drawn black**, and filed among the see-through surfaces by their `0x100`.
Only two missions' scenery could show the trees', C01 Mission 01's one `s_tree_92` and one
`s_tree_86`, the pyramid at the foot of a box 59 m tall; no recording looked at shows either.
openparkan draws them so.

## How a room lights a unit

### A building's rooms light whoever stands in them

Status: *read*, *measured* and *seen*.

**A dock lights a unit standing on it, steadily and whatever the building's clan** (*seen*
2026-12-21, in the original): *The Field Base*'s generator, `gener01` on `fr_l_gener`, clan 2's,
lights the hero's body on its indoor dock (vertex 28, `0x620`, on node 7) with no glow drawn, no
`f_recharge.wav` and no pulse. That is Part 4's red, the hero's cockpit shell on the valley Light
Tower's dock, the Enemy's ([A pod's
canopy](buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)). **It is not the dock's light but
its room's** (*read* 2026-12-23). A building's rooms are lit by their lightmaps, which a unit in
them cannot take, so the building's mesh carries its glowing faces as area lights as well, stream 20
([07-objects](../../07-objects/evidence/meshes.md#stream-20-is-a-buildings-glowing-faces-as-lights)),
and a unit's draw asks the building it stands on what they shine on it. A dock's room has a red
floor and a red ceiling.

**What a unit has.** A mesh whose agent answers class 2, 3 or 4 makes six directional lights of its
own at its set-up, along both ways of its own three axes, flagged owner-only (`0x80000000`) and
against a specular, and off (`AniMesh.dll:0x100070c9`–`0x1000718a`;
[35-hud](../../35-hud/evidence/target-panel.md#the-sky-is-the-one-object-of-kind-7)). They light that unit alone and
leave no highlight.

**What its draw asks** (`0x1000b480`, its one call at `0x10014db9`). Each draw whose flags carry no
`0x200`, so every one but a panel's view:
- takes the unit's parent (`IGameObject` slot 3) and the node it hangs on (slot 16), and asks nothing
  where there is no parent or the node is −1 (`0x1000b4b4`–`0x1000b4bf`), which is a unit on the
  landscape. **Standing on a face makes the unit the building's child at that face's node**
  ([Finding the ground](ground.md#finding-the-ground)), whatever node it is, indoors or out;
- takes the **centre of its own node sphere** in the world (`IJointMesh` slot 3 with the request at
  `0x10026528`, {`0xfff`, 0, 1, 2}, the default one, `0x1000b4f6`–`0x1000b516`), and turns the six
  ways by its own matrix, `+0x164` (`0x1000b51d`–`0x1000b54a`);
- hands them to the parent's `IJointMesh` slot 11 (`0x1000b581`). Where it answers 0 the six stay
  off; otherwise each takes its colour and goes on (`0x1000b5c9`, `0x1000b5d7`) until the draw has
  filed its batches (`0x10015153`–`0x1001517f`).

**What the building answers** (`0x10011260`). It takes the mesh the node belongs to, answers 0 where
that has no stream 20 (`0x10011306`), and otherwise adds up **every** record of it, each through its
own node's matrix as posed. With *v* the way from the light to the unit's middle, *n* the light's
normal and *w* the way one of the six travels, that one gains

    colour × 3 × area × (v · n) × (v · w) ÷ |v|⁴

where v · n is above 0, and v · w × −0.1 stands in for v · w where that is below 0 (3 at
`0x10020a38`, −0.1 at `0x10020a3c`): the light of a flat lamp, both cosines over the square of the
distance, with a tenth of it on the unit's far side. There is no reach, no test of which room the
unit is in and nothing standing in the way, so a unit takes a little through the walls.

So **it lights units and nothing else**, the hero, a warbot and an animal alike; it is steady, takes
no notice of clans or of speed, and makes no sound. A dock at work sweeps its glow's light over it,
on another manager, and neither gives way: Part 6's shell on the Small Bunker's dock holds
(140, 27, 38) with flashes to (229–238, 55–81, 54–81) at 28:26.4 to 28:29.4.

**The engine does as read** (2026-12-23): the mesh reader
keeps stream 20 (`parkan_formats::mesh::RoomLight`), `parkan_sim::room_light` adds it up,
`Play::room_light` asks for whoever stands on a building, and the model's shader takes the six on
the material's diffuse, in the world's views and not the panels'. *Measured* on it, the hero on the
valley tower's dock takes (181.5, 0.1, 0) on a face turned down and (32.5, 0.4, 0) on one turned up,
both far past the 7 the knee ends at; on *The Field Base*'s (69.3, 0.6, 0) and (14.2, 0.2, 0); 8 m
out on the tower's corridor (2.8, 0.4, 0) on a face to the dock; a medium tracked warbot on the
dock (155.7, 0.1, 0) (`campaign::a_dock_room_lights_whoever_stands_in_it_red_steadily_and_whatever_its_clan`).

#### Set against Part 4

*Seen* and *measured* 2026-12-23, the 4K recording, ten frames a second. The
hero runs in along the corridor from the east at 14 m/s and stops on the dock. The shell's panel
under its rail, and its flat face under that, against the engine's from the same corridor by the
distance to the dock:

| recording | panel | face | engine, m out | panel | face |
|---|---|---|---|---|---|
| 21:45.7 | (87, 114, 94) | (53, 68, 67) | 12 | (78, 106, 78) | (43, 57, 51) |
| 21:46.0 | (116, 114, 95) | (62, 57, 59) | 8 | (91, 106, 78) | (50, 57, 51) |
| 21:46.1 | (172, 111, 92) | (102, 61, 62) | 6 | (163, 106, 78) | (94, 57, 51) |
| 21:46.2 | (212, 110, 91) | (127, 54, 56) | 4 | (229, 106, 78) | (145, 57, 51) |
| 21:46.5 | (244, 114, 94) | (246, 55, 56) | 1 | (255, 106, 78) | (251, 57, 51) |

Green and blue stand still while red climbs from under them to the top: a pure red light on a shell
the other lamps light evenly, which is what the read's two flat lamps of (1, 0, 0), 119 m² each over
the floor and the ceiling, give. The steps are the run's: 0.4 s from 12 m to 6 m is 14 m/s.
Walking out toward the pod the red goes the same way, (240, 112, 95) and (246, 48, 51) at 21:51.4,
(224, 94, 80) and (160, 47, 51) at 21:51.7 against (250, 106, 78) and (162, 59, 53) 8 m out in the
engine, and by 21:52.2 the shell is the corridor's brown.

#### What it is not

*Read* 2026-12-21. The red comes at seven times the speed a place
counts an occupant at (`Behavior.dll:0x10018924`, `0x10018492`), so it was never the dock's work:
- **Not the dock's glow.** A dock serves its building's clan and a clan its behaviour calls friendly
  (`Behavior.dll:0x100192ff`–`0x10019320`; `MBehaviour` slot 53, `0x1000d4f0`: the same clan,
  or a relation of 1 or 2 and the second record's 2), and only an occupant it counts. The glow's
  light is made switched off (`Effect.dll:0x1000f6ab`–`0x1000f6b1`, its latch `+0x24` at 0 by
  `0x1000f4c5`). Mode 0's *t* is the instance's `+0x28` (`0x10005cd1`), which only the
  constructor (`0x100074a7`) and the manager's slot 7 (`0x100047c6`) write, and ping-pong takes
  0 to 0 (`0x100060dd`–`0x100060f0`). A stopped glow falls back to its own mode at its end
  (`0x10008134`), and an instance switched off runs every emitter at *t* = −1 (`0x10007a30`),
  which turns the light off (`0x1000f490`). The class-25 item, its word clear and its latch at 0,
  runs neither group (`Control.dll:0x1002091a`–`0x10020922`). Nor is it heard: `f_recharge.wav`
  correlates at 0.654 at 28:27.37 over Part 6's own dock, *the control*, and at 0.058 at best over
  Part 4's 21:35–22:00, where the same sweep finds `f_door_move.wav` (0.687), `Step_hm.wav` (0.409)
  and `i_radar.wav` (0.514).
- **Not the dock's own work.** The occupancy refresh (`Behavior.dll:0x10018310`) asks what it
  counts for two interfaces, its velocity and its origin, and writes only its id into the place's
  own list (`0x100184d1`).
- **Not an effect's.** Every lamp effect of either building stands 18.1 m and more from its indoor
  dock and lights its owner alone. The mesh is among
  those that ask for a light manager, interface `0xe`: what it makes there is the six lights above.

**Not established.** Whether the recordings show a warbot lit so in a room: by the read it is, and no
clip looked at has one on an indoor dock.

## The colour of each room

**Which rooms light what** (*measured* over the 21 buildings that have an interior). The rooms are
marked by colour:

| room | the lamps' colour | area, m² |
|---|---|---|
| the ten indoor docks | red, over the floor and the ceiling, and yellow lamps | 238.9–241.3 and 46–97 |
| the generator's dock, of the ten | a darker red, (0.49, 0, 0), and red lamps | 184.2 and 16.3 |
| the nineteen pod rooms | light green, (0.63, 1, 0.48), over floor and ceiling, and red lamps | 178.5–218.3 and 28–59 |
| the generator's pod room, of those | dark green, (0.01, 0.5, 0.01), and green lamps | 184.2 and 16.3 |
| the main teleport's and the large ruin's out places | near white and blue | 305–306 and 81.0 |
| halls, stairs and corridors | white, blue, green or yellow | 9–224 |

The outdoor docks, the ore places and the main teleport's in places (`0x8000`) are on exterior nodes
and have no lamp of their own, so a unit there takes only what comes through from the rooms; the
Outpost, a bridge and the small ruins carry no stream 20 and light no one.

## The ways through the Large Factory

### The Large Factory's hall way is three groups with no link between them

Status: *measured*, and *read* where it says so.

The three are the forecourt and entrance, 9 vertices on nodes 1 and 4; the
interior with the pod, 62 vertices; and the rear, 13. Counting all 85 links,
the four gated ones among them
([The hall-way gates](routes.md#the-hall-way-gates-in-the-shipped-buildings)),
the groups stay apart, with three lone vertices (18, 19, 20) beside them. The
front group never reaches the pod. The interior group does, from its three
side exits (flag 1): vertex 67 on the west at z 2.3, 68 above it at 9.4, and 69
on the east. Along the links their ways to the pod are 115.5, 161.4 and
170.3 m.

**For a walker only the low west exit leads in** (*measured*). The four gated
links are all a flyer's (`0x10000`) and all inside the interior group: 69–60
and 60–46 on the east, 68–64 and 64–41 on the west. With them out of the graph
68, 69, 60 and 64 stand alone, and the interior is 58 vertices whose one exit
is 67. So the only way to the pod the search gives a walker is 67's, through
the west side door `i21`, which the recording's hero takes; 68 and 69 are a
flyer's.

**What joins the groups is the areal map** (*read*). An exit is linked to the walkable areal under
it at a cost of 1 (`ArealMap.dll:0x1002363f`, [The global path](routes.md#the-global-path)), and
each group has its own: the front group's 2, 78 and 79 (flag `0x10000001`, any size), the rear
group's 70, 73 and 76, and the interior's 67. On Tut_2 all nine exits stand over areals whose word
is 1 (*measured*, the placement turning them into the world as the table in [The way to the
pod](buildings.md#the-way-to-the-pod) does: 67 lands at (337.4, 790.0)). So a walker sent to the pod
from the forecourt is led off the front group, over the areals round the building and in at 67
(*derived*).

From the front there is a way on the faces alone (*measured*). A flood over
the walkable level-0 faces on a half-metre grid, from the forecourt at 0,
reaches the pod floor only when a step may rise more than 0.3 m. With steps of
up to 0.6 m it gets there in about 240 m, over a gallery at 7.1. The recording
does not take it.

### The hall way's second word is the vertex's node

Status: *measured*. A building's hall way is its graph of places to walk
([the global path](routes.md#the-global-path)).

Posed through
the node it names, a vertex lands where it belongs:
- the Outpost's pod place on node 1 lands 0.3 from its pod's centre across the
  ground;
- the Large Factory's pod place (node `0x17`) lands at (0.02, −48.66, −11.02),
  over the pod floor.

Raw, the same vertices sit tens of metres off.
