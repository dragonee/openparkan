# Evidence: the shadow under a robot

What [shadows.md](../shadows.md) rests on, under the same headings. Addresses with no module are
`Terrain.dll`'s, or the module's named just before it.

## Who casts a shadow

### A robot casts a shadow on the ground under it

Status: *read*, and *measured*.

`CShade::BeginDraw` (`Terrain.dll:0x10051590`) and `CShade::EndDraw` (`0x10052630`, both
named by their panics) bracket an object's draw with its **shadow**. The offsets on this page are
of the interface the two are entered on, `+4` into the shade.

**Who has one.** The object's class (its game object's slot 11, `0x100515fd`) picks the switch:
class 4, a robot, takes `RobShadowsOn`, anything else `BldShadowsOn` (`0x10051609`–`0x1005163e`; the
shade's settings read, `0x10046b90`, copies settings 9 and 15 to `+0x15f4` and `+0x15f8` at
`0x10046ca2` and `0x10046cb9`), and a frame takes at most `MaxShadowsQty`
(`0x10051653`–`0x1005166a`). No `shade.cfg` ships, so the defaults stand
([10-sky](../../10-sky/evidence/colour-and-fog.md#the-render-settings)): 1, 0 and 20 — **a robot
casts a shadow and a building does not**. *Seen* in the recordings already cited: a hovering bot's
shadow on the ground under it ([39-boarding](../../39-boarding/)), and a bot's own shadow across the
sand ([30-turrets](../../30-turrets/evidence.md#a-turret-handed-to-the-player-looks-ahead)).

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

## How large it is, and which way it falls

Status: *read*, and *measured*.

**Its square.** `BeginDraw` asks the object for its bounding sphere (slot 9 with 2, into `+0x15e4`,
the radius *r* at `+0x15f0`). Which sphere that is (*read* 2026-12-18): the object is the one the
mesh's draw hands it as its third argument, its own `+0x20` (`AniMesh.dll:0x1001506c`–`0x1001507b`),
which the mesh's message 4 fills with the aggregate's interface `0x18`
(`AniMesh.dll:0x10007006`–`0x10007013`; `BeginDraw` asks that for interface 6 to read the class,
`Terrain.dll:0x100515c7`). Its slot 9 is `AniMesh.dll:0x10014580`: **the agent's sphere**, its
parts' stream-2 header spheres joined (`AniMesh.dll:0x10009510`), its centre through the world
matrix `+0x160`, the radius as it is ([26-damage](../../26-damage/evidence/hits.md#the-hit-test)) —
not the sphere about the vertices drawn, and without the reach a posed node adds to the draw's own
copy (`AniMesh.dll:0x10014b8e`–`0x10014ba9`). The hero's is 2.18; of the 296 units the 29 missions
place, 54 have one of 10 or more (30 designs, the HQs, Mission 01's `M_targ` at 15.45 and the
monsters among them), *measured*.

**The way it falls.** `BeginDraw` asks `0x10051020` for a direction and a weight (into `+0x158c`,
`0x100518eb`), which it makes of the lights in the list the shade holds for the object (its own slot
24, `0x10051048`), each a 0x5c-byte `CLightSrc` record
([10-sky](../../10-sky/evidence/day.md#where-the-two-lights-point)) (*read* 2026-12-17). The
object's class, which `BeginDraw` keeps at `+0xd28` (`0x100518c7`), picks how:

- **a building (class 3)** takes the first light that is directional (type 3), switched on (`+0x4c`
  bit 0) and flagged `0x8000000` — the sun's main light
  ([10-sky](../../10-sky/evidence/day.md#what-the-sun-does-with-its-seven-values)) — its direction
  with 0.3 taken off z (`0x1009b358`) and made unit, and its colour's length as the weight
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
  down by 0.3, and a lamp near it pushes it away from the lamp**.

**The square.** `BeginDraw` builds a frame of that direction (`0x10051c4e`–`0x10051ed5`): the third
axis the direction negated, pointing back at the light; the first two perpendicular to it and to
each other, each 2*r* long, crossed from whichever of the object's own axes lies least along the
light; the origin the sphere's centre. `EndDraw` puts the corners of the unit square, (±½, ±½, 0),
through that frame (`0x100527a2`–`0x100528fa`): **a square 2*r* across, square to the light, about
the object's middle.**

## The robot's outline

Status: *read*.

**What the square carries is the robot's own silhouette** (*read* 2026-12-17). The shade makes one
256 × 256 texture for its shadows (`CTexture`, size `0x100` with the flags `0x20000000 | 0x100`,
`0x10050b75`–`0x10050ca6`, kept at `+0xd24`, the constructor's `+0xd28` of the whole shade).
`BeginDraw` first tests the sphere, its radius plus 100, against the camera's six planes and casts
nothing outside them (`0x10050f10`); otherwise slot 6 of the same interface (`0x100482c0`) answers a
size class from the sphere and the camera, which picks a cell of that page (`0x100520c0`, from the
table at `+0xd38`): cells 0 to 11 or 12 to 27, so twelve cells of 64 texels and sixteen of 32, which
fill the 256 square (*read* 2026-12-18): the shade hands the render's slot 28 a `Page` record with
the page (`0x100507e3`–`0x10050b32`, `0x10050ca6`), a tag, 28, and 28 cells of four words, which
`Ngi32.dll` turns into the cells' rectangles as it does a texture's own `Page` chunk, *x*, width,
*y*, height (`Ngi32.dll:0x1000ff60`, reached through `Ngi32.dll:0x10010310` and `0x1000f480`;
[02-texm.md](../../02-texm.md#the-page-chunk--a-textures-own-sub-images)). The 64s fill three
quarters of the page a quarter at a time, at (0, 0), (0, 128) and (128, 0), and the 32s the fourth
at (128, 128) a 64 square at a time, each four going down, across and back up: cell 1 at (0, 64), 2
at (64, 64), 3 at (64, 0), 12 at (128, 128) and 27 at (224, 128). Where a cell lies changes no
picture.

**Which cells a robot may take.** Slot 6 (*read* 2026-12-18) is the level an object is drawn
at ([11-effects](../../11-effects/evidence/particles.md#an-instances-level)), the sphere's size on
the screen as the camera's pixels per radian times the angle its radius subtends; a robot under 4
pixels is level 8 and casts nothing (`0x100516cf`), levels 0 and 1 look among the large cells
first, with a cell six frames undrawn free to take, and then among the small ones with one a
frame undrawn; levels 2 and 3 among the small, then among all 28 (`0x100516f2`–`0x100517ac`). A
cell its owner held is found again; a new one is stamped with the runtime's `rand()`
(`0x10052180`). Every cell ages a frame at the frame's end, and the count of shadows taken goes
back to 0 (`0x10054970`, called from the shade's slot 31 at `0x10046b77`).

**When it is drawn again.** Every frame the refresh mask lets through — `RobShdwRefreshMask` 1 or
`BldShdwRefreshMask` 3 against the frame count, `0x100517e3`–`0x1005184b`
([10-sky](../../10-sky/evidence/colour-and-fog.md#the-render-settings)) — it selects and clears the
cell (`+0xd24`'s slots 7 and 10, `0x10052040`, `0x100520a9`) and the mesh's shadow pass hands it
every node not hidden, one by one (`AniMesh.dll:0x10015096`–`0x1001512d`, slot 4 of the shade's
interface, `0x10052250`), each of whose batches is drawn **black, `0xff000000`**, through the
light's frame (`0x100525f3`). On the other frames the cell keeps what it had. So the square is not a
blob: it is the robot seen from its light, drawn black, and the cell is what the square is textured
with.

### What `RobShadowSmooth` does

Status: *read*.

*Read* 2026-12-18. On a frame that draws the cell again, `EndDraw` reads setting 13,
`RobShadowSmooth`, for a robot or setting 19, `BldShadowSmooth`, for anything else
(`0x1005267b`–`0x100526b1`), and where it is not 0 hands the page's slot 11 the setting less one
(`0x100526c6`–`0x100526f4`). Slot 11 (`Ngi32.dll:0x10010ae0`) calls the routine the CPU check put at
`Ngi32.dll:0x1003a368`, `0x10024510` or its MMX twin `0x10025d70`, over the cell's texels:

- **one pass always**: every texel but the last column's and the last row's becomes the mean of
  itself, the one to its right and the two below it, each 4-bit channel to the mean's floor,
  worked in place from the first texel, so each reads neighbours not yet changed
  (`0x10024529`–`0x1002457f`);
- **a second pass back the other way when the argument is not 0** (`0x10024581`–`0x100245e7`),
  which the default's 1 − 1 = 0 does not ask for.

So the default softens the silhouette's edge by one texel of its 64 or 32: a covered texel
beside a clear one reads 7 or 11 of 15, a corner's 3. `BldShadowSmooth`'s 0 leaves a building's
cell hard, had a building one.

## Which ground it lies on

Status: *read*, and *measured*.

**The four rays** (`0x10052a32`–`0x10052d60`). For a robot whose *r* is under 10
(`0x10052c95`–`0x10052cb6`), each corner is dropped along the light: the world's slot 7 from
4*r* up the third axis above the corner to 100 below it (4 at `0x1009b2d8`, 100 at
`0x1009b494`), under the filter {2, 0, 0, 0, 0, `0x8008`, 0, 0}
([meshes.md](meshes.md#the-filters-the-first-enumeration-could-not-see)). Class mask 2 is class 1
alone, **the landscape**; the excluded flags `0x8008` are, by the landscape's mapping
(`0x10022da0`: world `0x8` to `0x20`, `0x8000` to `0x200000`), the flags word's `0x20` and
the surface word's `0x20`, which are on **0 of the 275882** faces of the 33 maps — the
control is the same scan over the same two words, which finds the surface word's `0x02`,
the water, on 3630, and the flags word's `0x2000`, the bed under it, on 6102 (*measured*,
`openparkan verify`). So a ray asks for the first face of the ground under its corner, a
liquid's sheet included, and sees nothing standing on it.

**A robot whose *r* is 10 or more**, and any building with the switch on, asks no ray: the
landscape's `ITerrain`, interface 5, slot 6 (`0x100539f2`), hands it — *read* 2026-12-18 — **every
face of the fine level in each square the sphere's box reaches on the ground, whatever its height,
but a liquid's bed**. Slot 6 (`0x1001b100`) takes the squares under *x* ± *r* and *y* ± *r*
(`0x1001b10b`–`0x1001b258`), and from each the run of its first cell, the fine one
([03-terrain](../../03-terrain/evidence/file.md#stream-1-the-square-table)), and the faces an
insertion laid there (`+0x7a30`), once each, passing over a face an insertion took out
(`0x1001b32b`, `0x1001b4db`). It tests each face's flags and surface, as one word, against the
filter's fifth and sixth words as they stand (`0x1001b352`–`0x1001b37a`): here {2, 0, 0, 0, 0,
`0x2000`} (`0x10053979`–`0x100539ba`), nothing required and the landscape's `0x2000`, the bed, shut
out. So **the water's sheet is among them, and a bed is not**. What stands between a face and the
light is the cut's own test: a face takes the square only where all four corners' segments, from
4*r* up the light to 100 down it, cross its plane (below), which is the same pair of ends the rays
run (`0x10052b67`–`0x10052c8d`, built before the two branch).

**What the hits feed.** Three things: the faces the shadow is laid on, how the square is cut to
them, and how dark it is ([below](#how-dark-it-is)).

- **The faces the shadow is laid on.** Each corner's face goes into a list at `+0x15fc`,
  once (`0x10052f73`–`0x10052fad`), and is set against the next corner's (the table at
  `0x1009b464`): where it is the same face nothing more is listed (`0x1005301b`–
  `0x100530a7`); otherwise the world's slot 6 is asked with 4 for the face's neighbours
  (`0x1005319b`–`0x100531ab`) and each is matched against the next corner's
  (`0x100531d0`, `0x1005327d`, `0x10053329`). The walk past the first neighbour
  (*read* 2026-12-18): where none of the three is the next corner's face, the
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
- **How the square is cut to them** (*read* 2026-12-17). For each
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

So the rays are no lens test, no sun occlusion and no camera push: the sun's own clear line is
another query ([10-sky](../../10-sky/evidence/day.md#the-lens-flare)), and these are a robot's shadow
finding the ground.

## How dark it is

Status: *read*, and *derived* where it says so.

**What the rays give.** A hit's answer keeps the squared distance from the ray's start at
`+0x20` (the landscape's face test, `0x1001e0de`), and each hit gives
1 − 0.0001 *d*², held to 0..1 (`0x10052dbe`–`0x10052e23`; 0.0001 at `0x1009b460`): 1 at
the start, 0 at 100 along. The mean over the hits, times 0.2 and the weight, held to 1
(`0x10053ae0`–`0x10053b1a`), is the shadow's strength (`0x100540a0`). So a robot's
shadow fades as it rises: a corner 100 − 4*r* over the ground along the light gives
nothing.

### How the cell is laid and blended

Status: *read*.

*Read* 2026-12-18. For each listed face whose cut leaves a polygon, `EndDraw` takes a
draw item from the shade's pool (`0x1005408e`) and fills it (`0x100540a0`–`0x100544ee`). The
offsets are of the interface the two are entered on, `+4` into the shade, as on the rest of this
page.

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
- **Its render phase is 2** where the device has it, else 1 (`+0x1924`, the whole shade's `+0x1928`,
  which `ConfigureTextureAndAlphaBlendModes` sets to 2 where `IsPhaseSupported(2)` and otherwise to
  its `+0x1924`, 1, `0x10041138`–`0x10041179`; into the item's `+0xc8` at `0x100540d9`): one stage,
  colour and alpha both the texture times the diffuse
  ([10-sky](../../10-sky/evidence/day.md#the-sun-and-the-moon-are-drawn)).
- **Its blend mode is 4, `SRCALPHA`/`INVSRCALPHA`** (`+0xbf4`, the translate table's entry 1 that
  `0x10041347`–`0x10041357` stores at the whole shade's `+0xbf8`, into the item's `+0xcc` at
  `0x100540fa`; the table in
  [03-terrain](../../03-terrain/evidence/water.md#the-ground-draws-opaque)), with the alpha test
  every mode but 0 carries.
- **Its flags are `0x10`** (`0x100544b4`): Direct3D's lighting on, so the item gets a device
  material ([How a material reaches the device](materials.md#how-a-material-reaches-the-device)):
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
  `0x10031818`, made by the render's slot 28 for the flag `0x20000000`): slot 10 fills the cell with
  a colour (`Ngi32.dll:0x10010a40`, `0` on each refresh at `Terrain.dll:0x100520a9`), and slot 9
  fills the robot's triangles with `0xff000000` through the frame (`Ngi32.dll:0x10010820`), alpha 15
  and black.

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

## In a recording and in openparkan

### Seen

*Seen*, the hero's shadow, against the read: "training mission 1 line of fire" (9wNogdbFvec) at
221.0 s, the hero from outside in its own skin on the island's grass, its shadow a soft-edged
band from its feet. Mean colours over two pairs of windows, in and beside it: the grass keeps
0.50 to 0.55 of itself in the band's middle — (61, 54, 21) against (116, 113, 49) above it and
(105, 100, 37) below — and 0.37 nearer the feet — (48, 44, 12) against (130, 125, 60). The read
gives 1 − 0.64 = 0.36 for full cover there, with the engine's sun at that time (3.36, the
light's way 23° off the vertical). The grass's own mottle is as wide as the difference, so this
says the shadow is as deep as the read's, and no more.

### What openparkan draws

**The engine** lays it as read (`parkan_sim::shadow`, `parkan::scene::robot_shadows`): every robot —
each unit drawn node by node, and the hero on foot — takes a cell of a 256 page by its level, draws
its silhouette there in software every other frame by its stamp and smooths it once, and lays the
square down the sun's main light onto the faces its four rays find and the fans between them, cut to
each, as quads in group 1's layer 4 blended `SRCALPHA`/`INVSRCALPHA` at the read's strength, moved
16/65535 toward the eye. The sphere is the agent's (`Robot::collision`), a robot of radius 10 or
more takes every face but a bed of the squares its box reaches (`Ground::terrain_faces_in`), the
cells lie where the page's table puts them, and a building's guns, class 3, cast nothing. Two
stand-ins are left: the twenty a frame are the nearest, where the game's are the first in the order
of their address, which no file sets; and a lamp's push on the way is not built. Faces an insertion
laid in a square are not laid upon. That the hero in its own first-person view casts one is
*inferred*: its draw is a robot's, bracketed as any.
