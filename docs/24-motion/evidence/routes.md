# Evidence: routes

What [routes.md](../routes.md) rests on, under the same headings. An *areal* is one
polygon of the areal map ([08-arealmap.md](../../08-arealmap.md)); a *sub-areal* is
what a footprint has left of one; a *hall way* is a building's own graph of places to walk.

## The map a route is planned on

### The global path

Status: *read*, and *measured*.

The global path is the search a walker's walk starts with: over the areals and
the buildings' hall ways, link by link. The links are here. The search itself is under
[Choosing the way](#choosing-the-way), with the goals a walker refuses; what a
step from one areal into the next queues is under
[From one areal to the next](#from-one-areal-to-the-next).

**The areal map links only walkable areals** (`ArealMap.dll:0x10023240`,
run at load at `0x1001e657` and again as a static object is added or
removed). An areal whose record's first flag word (`+0x20`,
[08-arealmap.md](../../08-arealmap.md)) is 0 gets no links at all
(`0x100232ab`). Across each edge, a neighbour whose word is 0 is skipped
(`0x100232f4`). The engine's own strings call such an areal
*Non-Walkable*. So the word is the one command mode tests before it sends a
non-flyer anywhere ([42-selection](../../42-selection/evidence.md#a-valid-place)).

**What the links cost:**

| link | cost | where |
|---|---|---|
| areal to areal across an edge | the distance between the two records' centres, across the ground, + 1 | `0x1002342b` |
| a walkable areal to a building's exit over it, and the exit back to it — two links, made at different times ([Who relinks a hall way](#who-relinks-a-hall-way)) | 1 | `0x1002363f` (in), `0x1000b56f` (out) |
| hall-way vertex to vertex | 3 × the distance + 5; 10 when either vertex has flag 2 | `0x1000a1dd` |
| a vertex with flag 4 to another building's with flag 4, closer than 50 | 0.1 | `0x1000b663`, `0x1000b6bc` |

An exit is a hall-way vertex with flag 1 over a walkable areal. **A building
cuts the areals with its ground ring**
([A building is a static too](#a-building-is-a-static-too)), as a tree or a stone
(object kind 10) cuts the ones it stands on with its box
([A tree or a stone](#a-tree-or-a-stone-cuts-the-areals-it-stands-on)).

**A bridge's halves meet at their flag-4 vertices.** *Measured*: each of the
four half-span `fr_*_brige` hall ways has three or five exits at its landward
end and one vertex with flag 4 toward the joint. On Tut_1 and KM_4 every exit stands on a
walkable areal, and the two halves' flag-4 vertices are 6.96 and 8.24 apart.
So the only link across either canyon runs over the deck.

### How the map is set up

Status: *read*.

`CreateSystemArealMap` (`ArealMap.dll:0x10014440`) makes the object, 0x2ac bytes, through its
constructor (`0x1001cfb0`) and then loads the map's `Land.map` into it (`0x1001e0d0`,
[08-arealmap.md](../../08-arealmap.md)). The constructor asks the landscape nothing, draws no
random number and seeds none, and reads no switch and no limit. What it leaves:

- **Every list empty**: the areals, their cells, the mineral lodes, the tactical areals, the
  clans' types, the names (which [nothing ever registers](../../08-arealmap.md#the-names)), and the
  ids of the trees and stones filed. With no clan type set, a clan's type reads 3 (`GetClanType`, `0x10020a10`).
- **The logical ids' table** (`0x1002b0c0`), 32 lists of buildings and 128 of units. Its two
  counters start at 0 and are bumped before they are used, so each kind's ids begin at 1. An id is
  24 bits of the counter, 7 of the machine's player number (`0x1002b1a5`–`0x1002b1b4`) and the top
  bit for a building.
- **The twelve build schemes**, read afresh from `BuildDat.lst` for every map (`0x1001d358`). For
  each of the twelve names in the module's own order (`0x1001ce90`,
  [32-builder](../../32-builder/evidence.md)) it reads on to a line that holds the name, `//` and what
  follows cut off, takes the number after it, and then that many lines' quoted paths
  (`0x1001d3b5`–`0x1001d52e`). So a scheme out of that order, or one left out, runs the file to its
  end; that, a missing file and an empty path all end in *"SystemArealMap panic: BuildDat.lst is
  corrupted"*. There is no default for any of it.

**The engine** starts the same way in what bears on play: the same twelve schemes, ids from 1 with
the top bit on a building, and a map with nothing cut out of it.

### The shape of the areals

**The areals are not all convex** (*measured*). 10,441 of the 34,662 areals
turn back by more than 0.6° at some corner, many by a right angle. A
straight line between two points of one of them can leave it.

**KM_4's canyon** (*measured*). *The Iron Monster* (C02 M01) has a canyon
across its valley. Its floor under the bridge lies at 18 m, the plateaus
either side at about 50 m. Every areal of the canyon floor and walls has the word 0,
and the plateaus either side have 1. So the walker finds no way down into
it, and none across but over the bridge.

## What cuts the map

### A tree or a stone cuts the areals it stands on

Status: *read*, and *measured*.

**Which objects** (*read*, and *measured*). The system areal map's slot 3
(`ArealMap.dll:0x1001f660`) hears of every child the landscape gains, loses or
moves: the landscape's child handler (`Terrain.dll:0x1001f150`) hands it the
object and the event before anything else (`0x1001f178`), 2 as the child is
added, 3 as it is removed, 0 and 1 around a move. Slot 3 keeps an object of
kind 10, a tree or a stone (`0x1001f68e`), and asks one thing more:
- **The gate is the module's own `GetSystemArealMap`** (`0x1001f697` →
  `0x10014580`, the export). It takes the game queue's first class-1 object,
  the landscape (`World3D.dll!GetQueue`, slot 12, `0x100079d0`), and asks it
  for interface `0x302`, which the landscape answers with the map its
  constructor made (`Terrain.dll:0x1001a2a2`, filled at `0x10017394`, where the
  constructor panics *"Unable to obtain ISystemArealMap interface"* without
  it). Nothing else writes that field. So the gate shuts out nothing once the
  landscape is in the game; the answer is not even used.
- **An add files the object by its id** (`IGameObject` slot 9) and does
  nothing for one already filed; a new one is logged *"static N Attached"* and
  goes to `OnAddStatic` (slot 44, `0x10022580`). A remove finds it, logs
  *"Detached"* and goes to `OnRemoveStatic` (slot 45, `0x10022d80`)
  (`0x1001f6c0`–`0x1001f960`). Event 1, after a move, takes the add's path and
  so re-files nothing, and event 0 is passed over.

**A felled tree or stone is taken off as it leaves the world**, 5 s after it falls on 79 of the 81
kinds ([26-damage](../../26-damage/evidence/life.md#vegetation-and-rock-carry-node-life)).
`DeleteGameObject` hands it to its parent to detach (`World3D.dll:0x1000886c`), the landscape tells
its child handler 3 (`Terrain.dll:0x1008a913`), and slot 3 calls `OnRemoveStatic`
(`ArealMap.dll:0x1001f7b0`): each areal it was filed on is built again without it, and it and its
walkable neighbours are linked again. **The engine** does so (2026-12-31,
`a_felled_trees_hole_is_taken_off_the_areals_as_it_leaves_the_world`).

**Every tree and stone a mission places reaches it.** `iron3d.dll`'s mission
load makes the landscape first, class 1 with no parent (`0x100a2322`), and from
the same routine (`0x100a26c3` → `0x100a3ea0`) the mission's records sorted by
kind: the buildings, then every record of kind 2 and of kind 3 as class 10 from
`objects.rlb` with the landscape for its parent (`0x100a4334`, `0x100a43e4`),
then the units. `AddNewObjectToGame` hands each to that parent's slot 4
(`World3D.dll:0x10008473`), which is the event 2. The agent of a `STAT` record
answers kind 10 (`AniMesh.dll:0x100031c5`, its slot 11 at `0x10002fd0`).
*Measured*: the 29 missions place **401** trees and stones, 303 of kind 2 and
98 of kind 3, of 71 models, and **every one** names a `STAT` record. No size,
flag or margin keeps one out. The routine makes the scenery only when its
second argument is set (`0x100a427d`), which its caller takes from the game's
`+0xe7` (`0x100a1fb4`), the byte
[34-progression](../../34-progression/evidence/objectives.md#the-parameter-blocks-modes) calls
the session's server and the game's constructor sets to 1
(`iron3d.dll:0x1005c531`); a network client's scenery is not followed here.
**The engine** cuts a footprint for each of the 401.

**Its footprint** (`0x1000f660`). The object's interface `0x18` answers slot
10 with mode 2. A mesh (`AniMesh.dll:0x10014620`) gives the 8 corners of its
header's box, each through its world matrix, and the areal map keeps the
first 4. *Measured*: on all 68 meshes of `static.rlb` those 4 are the box's
bottom face, (lo, lo), (hi, lo), (hi, hi), (lo, hi), counter-clockwise. So
the footprint is the model's whole box across the ground, turned and scaled
as it is placed: a tree's canopy, not its trunk. Height plays no part. Some
boxes are huge: `s_tree_0_87`'s is 92 × 113 m, `s_stn_0_13`'s 64 × 139 m.

**Which areals** (`0x10022580`). A walkable areal is broken when its box
overlaps the footprint's and its polygon meets it (`0x10018150`: a corner of
either inside the other, or two edges crossing). Each broken areal keeps the ids
filed on it in a tree, by id, and is given one sub-areal, the areal's own corners
(`0x10007760`). It is built again from the start whenever its list of ids changes: the
sub-areals reset to the whole areal (`0x10025b10`), every contour dropped, and then one
`Divide` for each id still filed, **in rising order of the id** (`0x10011900`). An object's id has
its class in its high bits ([40-command-mode](../../40-command-mode/evidence.md#which-units-the-bind-lets-go)),
so the buildings, class 3, are cut before the trees and stones, class 10, and each kind by its place
in the queue. The areal, its walkable neighbours and the areals under
hall-way vertices are then linked again (`0x10023240`). An areal left with
no static is made whole (`0x10007920`).

### How a footprint is cut out of an areal

Status: *read*, and *measured*.

`MBrokenAreal::Divide` (`0x10010b10`) runs once per static on the broken areal's three lists: its
sub-areals (`+0x30`), its **holes** (`+0x44`) and its **inflated contours** (`+0x58`). Everything is
flat, in x and y. Areals and footprints both turn counter-clockwise (*measured*: 34,662 areals, the
rings of the 32 designs of `BuildDat.lst` and of every building the missions place, and the 68 meshes
of `static.rlb`), nothing turns one that does not, and the rules below need it.

**First the footprint is merged with the holes**, each hole asked once, in order
(`0x10010c28`–`0x10010f9d`):

- the footprint lies inside the hole: it becomes the hole;
- the two cross: it becomes the outer contour of their union (`0x10010430`);
- the hole lies inside the footprint: the hole is dropped;
- otherwise the hole is kept as it is.

"Inside" is every corner inside (`0x10017b90`) and no two edges crossing, and "cross" is two edges
crossing strictly within both (`0x10017f80`), so contours that only touch stay two.

**The union** starts from the leftmost corner of the two contours, the hole's or the footprint's, and
of two as far left the footprint's first. It goes forward, and at every crossing turns onto the
other contour, going forward again, until it is back at the corner it began at. Every corner and
every crossing passed is kept, in that order. So a gap the two enclose between them is filled in.
Nothing but coming back ends the walk: it marks no crossing and has no count.

**Then each sub-areal is weighed against what came of it** (`0x10010fc1`–`0x10011700`):

| the footprint and the sub-areal | what becomes of the sub-areal | the summary's count |
|---|---|---|
| cross | replaced by the pieces left of it outside the footprint | `nHit` |
| the footprint wholly inside | kept, and **the footprint is filed as a hole** | `nInside` |
| the sub-areal wholly inside the footprint | dropped | `nKill` |
| apart | kept | `nOutside` |

**So a hole is only ever a contour that lies wholly inside one sub-areal.** A footprint that crosses a
sub-areal's edge, or one merged with a hole that then does, is no hole: it is part of the outlines of
what is left. What is kept of it apart from that is its inflated contour, one copy for each piece: the
static's own footprint, before any merging, with each corner moved 1.5 m out along the normal of its two
edges' directions summed (`0x10011543`–`0x10011594`, `0x10013190`). That classifies points and gives a
walker standing there a way out ([Walking out](driving.md#walking-out)), and does nothing else.

**The crossings** (`0x1000f880`) are worked out edge against edge, the first contour's edges in order
and the second's within each, and filed in a tree for each edge, ordered along it (`0x10011e90` puts
one in; `0x10012040`, `0x100120e0` and `0x100126f0` find an edge's first and the next). Each holds its
point, the other contour's edge, its twin there, how far along the edge it lies, and whether it has been
passed.

- Two edges whose directions' cross product is within 10⁻⁶ of 0 give none, and log *"Lines are
  parallel... warning"*. So outlines that share a stretch of edge meet at their other edges only.
- A crossing strictly inside both edges counts. One at an end counts by which way the second contour
  passes over the first there, so that a corner lying on an edge is taken once and not twice. Going to
  the left over it, the first's edge counts at its start and not at its end; going to the right, at
  its end and not at its start. In a cut the second's edge goes by the same end as the first's, and in
  a union by the other (`0x1000fa02`–`0x1000fad4`, the last argument, 1 and 0).

**A piece** is traced from the first crossing not yet passed, by the sub-areal's edges in order, until
none is left ([Which points a sub-areal keeps](#which-points-a-sub-areal-keeps-and-where-its-centre-falls)).
**Nothing is dropped for being small, and nothing is joined**: there is no least area, no least width
and no snapping of points.

**What can fail.** The trees' errors (*"MTree<T>::Get()"*, *"MTree::FindNext Error"*, *"MTree::FindPrev
Error"*) and *"MBrokenAreal::Divide()"*, a hole and a footprint that cross and file no crossing, are
thrown. `OnAddStatic` and `OnRemoveStatic` each catch them (`0x10022cce`, `0x10023188`), log *"\*\*\*
Error: M_ISystemArealMap::OnAddStatic( … ) raised an exception:"*, both under that name, and return
there and then: the areals not yet built again stay as they were, and no link is made again. The
tracer's *"GenerateSubAreal(): Logical Error"* (`0x100100ea`, `0x1001024e`) is only logged, and the walk
goes on.

*Measured*, by these rules over the 28 missions with a hero: the 564 footprints break 1394 areals, 1773
times over, and nothing fails. Of the sub-areals weighed, 1521 were crossed, 128 held the footprint
whole, 99 lay inside it and 147 stood apart. 406 pairs of edges are parallel, and **no crossing falls
on an edge's end**. What is left is **1592 sub-areals** and **113 holes** on 60 areals: 1044 areals in one
piece, 252 in two or more, and **98 with nothing left**, 98,432 m² in all, each inside a footprint.

**The engine** cuts the footprints into the areals' triangles instead (a stand-in,
[In the engine](#in-the-engine)). Its pieces are the same on 1388 of the 1394. On four the game has a
sliver of its own or a corner clipped by less than 0.2 m; on one the engine leaves a strip 0.02 m wide
along the areal's edge, under the footprint; and on areal 108 of `Tut_1` two parts joined by a neck
0.02 m wide are one sub-areal in the game and two pieces here. Since 2026-12-31 it keeps for holes only
the contours that lie wholly inside an areal, where it took every footprint on it for an obstacle of the
local path.

**Links.** A broken areal gets no links of its own. A sub-areal's edge links
only where it lies on one of the areal's own edges. It links to the walkable
areal across, or, if that areal is broken, to its sub-areal whose edge ends
match within 2.0 (*read* 2026-12-20: each end against the other's opposite end,
`0x10023a99`–`0x10023af6`, the sub-areal's edge listed against the areal's at
`+0x70`). **A whole areal links to a broken neighbour only across an edge that
holds one sub-areal** (*read* 2026-12-20, `0x100232fd`–`0x10023357`): it looks the
twin edge up in the broken areal's table of edges (`+0x78`, 20 bytes an edge), and
where that edge's count of sub-areal edges is not 1, a footprint having cut it in
two, it logs *"!!! Logical Error: Non-BrokenAreal's edge … is equal to BrokenEdge
of BrokenAreal …"* and links nothing across it. The sub-areals either side still
link to it, so the edge is crossed out of the broken areal and not into it. A
whole areal with two edges on one neighbour links to it once
(`0x1002335f`–`0x100233b9`). A footprint that cuts an edge in two straddles it, so
it breaks the areal on the near side as well: *measured* over the 28 missions with a
hero, none of the 2400 edges from a whole walkable areal onto a broken one holds other
than one run outside the footprints, where a footprint across an edge between two
squares gives that edge two (`footprints_that_meet_on_an_areal_are_one_hole_the_outer_contour_of_their_union`,
the control). **The engine** shuts such an edge as read, and otherwise links a piece to
the pieces its triangles touch across the areal's edges (a stand-in,
[The local path](#the-local-path)). The cost is the distance between the centres across the
ground + 1 (`0x10017660`, which reads x and y alone), and a
sub-areal's centre is its vertices' average. *Measured* by these rules over the same missions: every
sub-areal edge on an areal's edge finds its counterpart, and every link has its like the other way.

**What a point on a broken areal is** (`0x10024110` → `0x10011cf0`, `0x10011de0`): the first sub-areal
whose outline holds it, unless one of the areal's holes holds it too, which makes it a hole (kind 9);
in no sub-areal, the first inflated contour that holds it (kind 10); and in none of these, the broken
areal itself (kind 8), which is what an areal swallowed whole answers, no piece having been traced on
it and so no contour kept (93 of the 98).

***Ballen's Crossing*'s central stone** (*measured*). On C02 M02,
`s_stone_07` stands at (1026, 1031). Its box, 68.6 × 56.3 m, reaches off to
the south-west over ground the areal map leaves walkable. The laser walker's
patrol runs past it.

### Which points a sub-areal keeps, and where its centre falls

Status: *read*, and *measured*.

*Read* 2026-12-18. `Divide` hands `GenerateSubAreal()` the sub-areal S it cuts, with S's
points at its `+0x5c` and the neighbour across each of its edges at `+0x70`, the footprint P,
and for each contour one tree per edge of the points where the two cross, filled by
`0x1000f880`: a crossing strictly inside both edges, or at an end by a rule on the two
directions' cross product, so that a crossing at a corner is counted once (`0x1000fa02`–
`0x1000fad4`), and two edges in line logged *"Lines are parallel... warning"*. From an
unvisited crossing (`0x100111e6`–`0x10011308`), on S or on P by the sign of the two edges'
cross product (`0x10011413`–`0x10011458`), the tracer (`0x1000fe00`):

- **on S, walks forward**: pushes the crossing it stands on, with the neighbour across S's edge
  there, and marks it visited (`0x10010045`–`0x10010104`); goes on to the next crossing on that
  edge, or past the edge's end, pushing the corner there with the next edge's neighbour, to the
  first crossing of a later edge (`0x1001010a`–`0x10010212`); marks that one visited and steps
  across to P at its twin (`0x10010214`–`0x10010295`);
- **on P, walks back**: pushes the crossing with no neighbour, −1 (`0x1000fe4b`–`0x1000fedd`),
  and goes to the crossing before it on that edge, or past the edge's start, pushing P's corner
  there with −1, to the last crossing of an earlier edge (`0x1000fedd`–`0x1000fff9`); then
  steps across to S at its twin (`0x1000fffb`–`0x10010040`);
- and stops on coming back to the crossing it began at (`0x10010299`–`0x100102ad`), logging
  *"GenerateSubAreal(): Logical Error"* on meeting a visited crossing again.

So a traced sub-areal is the polygon of S − P with every point the walk passes: each crossing
once, S's corners outside P, and P's corners inside S, in order, and nothing dropped, merged or
added. A sub-areal reset to the whole areal takes the areal's own corners (`0x10022acd`–
`0x10022adb` → `0x10025b10`), so a broken areal left in one piece, a stone wholly inside it, is
a sub-areal of the areal's corners.

**Its centre is those points' mean, unless that falls outside it** (`0x100134d0`, at the end of
the rebuild, `0x10011b10`; and the same code again at the end of every link pass over the broken
areal, `0x10023eaf`–`0x100240f9`). The rebuild first sets each point's height from the
landscape, its slot 8 asked at the point's x and y (`0x10011b70`), and the centre is the mean of
the points in x, y **and z**. Where the
mean lies outside the sub-areal's outline (the crossing test `0x10017b90`, the holes not asked),
the centre is the first of up to 100 points drawn by the module's own `rand()` (`0x1002e4b2`,
from 1, also stepped by its timers, its migration areals and every link pass) uniformly over the
square 30 m about the mean, `mean + 30 − r ÷ 32767 × 60` on each axis, that lies inside; failing
those, of up to 200 over the square 100 m about it; failing all 300, the mean (`0x100135c6`–
`0x10013712`). The height stays the mean's. A whole areal's centre is its record's, at height 0
(`0x1001eab0`), and the record's centre lies within 0.07 m of its corners' mean on all 34662
areals (*measured*, 2 cm at the median and 1 mm or less on only 65). The estimate measures in
three dimensions (`Behavior.dll:0x100431eb`–`0x1004320d`), so it sees a sub-areal at its ground's
height and a whole areal at 0; the links' cost does not.

**Nothing seeds the draws, and the map's load takes the first of them** (*read* 2026-12-20). The
module's `rand()` keeps its state at `0x1003ffcc`, 1 in the file, and its own two instructions are
the state's only references (`0x1002e4b2`, `0x1002e4c2`): no `srand` is linked in, and none of the
module's imports is one. The control is the same search in the five other modules that link a
`rand()`: `Terrain.dll` and `iron3d.dll` each have a third reference, a store from their `srand`
(`0x1008e986`, `0x100b47ca`), and `World3D.dll`, `ai.dll` and `Behavior.dll`, like this module,
none. `ArealMap.dll` is a static import of `iron3d.dll`, which `iron_3d.exe` loads once as it starts
(`0x401080`) and frees only as it ends (`0x401328`), so the state is 1 as the game starts and runs
on through every mission of the run. **The first draws are the map's load's**: as it reads each
areal (`0x1001e2cb`), the load tests the record's centre against the areal's own outline
(`0x1001e30a`, the crossing test `0x10017b90`) and, where it lies outside, draws exactly as for a
sub-areal, 100 points over the 30 m square and 200 over the 100 m one, and writes the first inside
over the record's centre (`0x1001e39b`); failing all 300 it leaves the record's
(`0x1001e317`–`0x1001e44b`). The link pass the load ends with (`0x1001e657`) draws only in its pass
over a broken areal's sub-areals (`0x10023eaf`–`0x100240f9`), of which there are none yet.
*Measured*, over the 33 maps: **the record's centre lies outside its areal on 1029 of the 34,662,
274 of them walkable**, and 18 slivers, 4 of them walkable, take none of the draws
(`every_areal_whose_record_centre_lies_outside_it_is_measured_from_a_point_drawn_inside`). So a
whole areal's centre, which the links' cost and the estimate read, is the drawn point on those 1011,
and the first mission of a run cuts its first static with the state where its 1029 areals' draws
left it. What a later mission starts from is the earlier missions' draws, their timers'
(`0x1002d530`, `0x1002d570`), their migration areals' (`0x1002227f`) and a pick at `0x1000bdfb`,
which the engine does not follow.

*Measured on openparkan's engine*, which cuts the footprints into the areals' triangles and
traces each piece's outline back to these points, over the 28 missions with a hero: 1589
sub-areals, 1041 of them an areal left in one piece; the mean of **228** lies outside its piece,
and each of those takes one of the 300 draws. Drawn from 1, and not from where the load's draws
leave off, one of them, a sliver of 74 m², takes none. Of the 1041 left in one piece, the
centre stands a median 12.0 m from the record's, 37.7 m at the ninetieth percentile and 114 m at
most, where a stone wholly inside would move it 0.07 m at most (`a_broken_areals_pieces_are_measured_from_the_corners_the_game_traces_them_by`).

**The engine** (2026-12-18) measures a piece of a broken areal as this: the mean of its outline's
corners, a corner of the areal or of a footprint or a point where a footprint's edge crosses the
areal's or another footprint's, the points where a footprint's edge was cut into the areal's own
triangles left out, and where the mean falls outside it, the first point drawn as above. A whole
areal's centre is the one the load leaves (2026-12-20), drawn from 1 areal by areal as above, and
each cutting draws on from where the load left the state, as a run's first mission's first cutting
does: a stand-in still for the order the game cuts its statics in and for every later mission of a
run. A corner's height is the areal's own, not the landscape's. On Mission 03, with these centres
and [the local path](#the-local-path) run as read, the transport's walks are 401.3 and 400.2 m and
its round 87.8 s ([23-economy](../../23-economy/evidence/mission-03.md#a-transports-round)), and it
stands nowhere short of the storage's exit.

### A building is a static too

Status: *read*, and *measured*.

`OnAddStatic` has a second caller (*read* 2026-12-13): **a
building's own behaviour**, with the building's id.

- **As it attaches.** The behaviour's second handler of `GMSG_INTERNAL_INIT`
  (`Behavior.dll:0x10005e60`, slot 63 of `0x10059250`, called at `0x10005a78`), for a logic id
  with the top bit (`0x10006002`–`0x10006014`), runs its hall way's slot 21, logs
  *"CreateGraph()[…]: Attached Time"* and calls the system areal map's **slot 44**
  (`0x10006069`–`0x10006078`).
- **As its construction sphere runs** (`0x10006220`, the call at `0x10006243`): at each phase
  that writes its contour, and at the end (`0x10031355`, `0x10031386`, `0x10031759`,
  `0x1003178e`, `0x10031a91`).

The search that found both was for calls through slots 44 and 45 (`+0xb0`, `+0xb4`) in every
shipped DLL: the two above, and `ArealMap.dll:0x1001f960` and `0x1001f7b0`, the tree's and the
stone's. Four more calls at those offsets in `Behavior.dll` are through the
behaviour's own table.

**Its footprint is its contour.** `0x1000f660` has a branch for class 3 that asks the building's
variable `0x203` (`0x1000f728`–`0x1000f75c`): the `.bas` outer ring standing, eight points about
the construction sphere while its phase writes 2, or none
([31-packages](../../31-packages/evidence/tasks.md#the-plan-slot-15-0x100306f0)). So **the ground under a
building is a hole of the areals**: a walk goes round it, one to a point inside it is refused, and a
unit idle inside it walks out.

**Its exits are outside it.** *Measured* on the 42 building designs the missions place: an exit lies 2.7
to 31.6 m outside its own ring, but for `mplant01`'s 67, 9.2 inside, the main teleport's 4 and 10,
on the ring, and `e_ruin`'s 8, 7.1 inside.

**A building destroyed leaves its hole, for good** (*read* 2026-12-15). Only a building's own
behaviour takes its ring off, and only while it stands:

- **Filing a static takes it off first.** `OnAddStatic` opens as `OnRemoveStatic` does: it
  goes over every areal, looks the id up in the broken areal's tree of static ids (at the record's
  `+4`, its nodes at `+0x14` and its keys at `+0x28`), marks it gone and lists the areal
  (`ArealMap.dll:0x100225ee`–`0x100226a6`; `OnRemoveStatic`'s at `0x10022deb`–`0x10022eaf`). Only
  then does it ask for the contour (`0x100226c3` → `0x1000f660`), and with none it goes straight on to
  the areals it listed (`0x100226ca`, `0x100226d5` → `0x10022a3a`). So a building that files itself
  with no contour takes its own hole off.
- **Each listed areal is built again from the statics still filed on it**: made whole with none
  left (`0x10007920`), else each one looked up by its id in the game queue (slot 11, `0x10011994`),
  asked for its contour (`0x1000f780`) and cut in (`0x100119ec`). An id the queue no longer
  answers gives nothing (`0x1000f788`). The three routines have the two statics' routines for
  their only callers.
- **A building's contour is one state word.** Its behaviour answers variable `0x203`
  (`Behavior.dll:0x1000a611`) from its `+0x968`: 1 the `.bas` outer ring, 2 the octagon, anything
  else none (`0x1000a764`). The word has nine writers: the constructor's 1 (`0x1000397f` →
  `0x10003a1f`), and eight in the construction sphere's task, *"ShowUpgrade"*. Five of the eight file the
  building again at once through slot 50: 2 at `0x10031342` and `0x10031746`, 0 at `0x10031377` and
  `0x1003177b`, and the 1 that ends the show (`0x10031a7e`). Three write 1 and file nothing: the task's
  set-up (`0x10031177`), a start with no phase (`0x10031646`) and **the task's own clearing**
  (`0x100310bb`), which its destructor runs (`0x10035f3c`). So **what takes a ring off is a phase of the
  building's own construction sphere**, and the show's end puts it back.
- **A death touches none of it.** The death path stops for a building before the death time and
  message `0x15` (`Control.dll:0x100110ab`,
  [26-damage](../../26-damage/evidence/life.md#hit-points)), so its shell stays in the queue
  under its id. The behaviour's next takt sees the owner word `0xfffe`, sets flag `0x1000`
  (`Behavior.dll:0x10004d79`) and, for an object with no machine of its own at `+0x70`, which is every
  building, returns (`0x10004d76`–`0x10004d83`); every later takt returns at once (`0x10004d54`). It
  never comes to the clear a unit's death gets (`0x10004dc2`), which destroys the tasks. `+0x968` stays
  what it was, and no string in any module names a ruin, a wreck or debris.

**A building killed while its sphere runs keeps the hole of that moment, for good** (*read*). Its
show's task is neither run again nor destroyed, so no later phase writes the word, nothing files it, and
an areal built again asks the shell and gets the same answer. By the phase it died in
([32-builder](../../32-builder/evidence.md#the-construction-sphere)):

| | killed after | its hole |
|---|---|---|
| a new building | 0 to 30 s | none; it was taken off as the sphere started, and the ground under the shell is walked over |
| | 30 to 41 s | the octagon round its sphere, radius ÷ cos(π/8) + 20 |
| a building being upgraded | 0 to 25 s | its ring |
| | 25 to 50 s, when the new one takes its place | the octagon |
| the building an upgrade made | 0 to 4 s | the octagon |

A new building can be killed so early, though no round meets it: a blast hurts it hidden
([26-damage](../../26-damage/evidence/hits.md#what-a-hidden-node-is-left-out-of)).

**A capture leaves the word and the map apart** (*read*). It destroys every task of a building
(`0x10008f26`), so one captured while its sphere runs has its word back at 1 with nothing filed: the hole
stays what the phase had cut until a static next breaks one of those areals, and is the ring after that.

**A building taken out of the world tells nobody.** An upgrade deletes the old one at the swap
(`0x10033703`), slot 3 passes over class 3, and nothing calls `OnRemoveStatic` for it. Its id stays
filed and answers nothing from then on (`ArealMap.dll:0x1000f788`), so its octagon goes from each areal as
that is next built again. The new building does that at once: it files its ring as it attaches and an
octagon as its own sphere starts, and *measured* over the 20 upgrade steps of the twelve schemes the old
octagon stands out of the new one by 0.42 m at most.

So a building destroyed with no sphere up keeps its ring cut, and when a later static breaks one of the
same areals the rebuild asks the shell, gets its ring, and cuts the same hole again. The search: every call
through `+0xb0` and `+0xb4` (slots 44 and 45) in every module, a pointer loaded into a register
first counted too, returns the four on the areal map — the tree's and the stone's
(`ArealMap.dll:0x1001f960`, `0x1001f7b0`) and the building's two filings (`Behavior.dll:0x10006078`,
`0x10006243`) — and none other: `Behavior.dll:0x1000580d`, `0x1000585f`, `0x10017c0e` and
`0x10017c4d` are on the behaviour's own table, and `Behavior.dll:0x10043515`, `iron3d.dll:0x100cd2e5`
and `Terrain.dll:0x10053d63` on tables of functions. Its control is the building's filing
itself, which it finds; and the same sweep at `+0xc8` in `Behavior.dll` returns the show's five
calls of slot 50 and one call on another object (`0x10043117`).

**The engine** cuts each live building's contour, cuts them all again when one changes, and keeps
a destroyed building's as it was last filed, one killed under its sphere among them, as the game does
(`a_building_killed_under_its_construction_sphere_leaves_the_hole_its_phase_had`). Since 2026-12-31 an
upgraded building has its own ring for a hole and nothing else
(`c03_m01s_factory_leaves_no_hole_of_the_old_one_once_it_is_upgraded`): the engine had kept the old
one's octagon for good, with the new building's exits under it.

## Ways into and through a building

### The hall-way gates, in the shipped buildings

Status: *read*, and *measured*.

**A vertex's gate is its own flag word**, the one the file carries at +0xc of
its 20-byte record. The loader keeps it at the live vertex's `+0x10`
(`ArealMap.dll:0x1000a4fb`–`0x1000a534`, 92 bytes a vertex), and the search
reads it back through `MHallWay` slot 4. *Measured* over the **29 hall ways,
1056 vertices and 1096 links** the install ships, all of them in `fortif.rlb`:

| gate | vertices | where |
|---|---:|---|
| `0x10000000`, any size | 165 | every bridge vertex (9, 9, 9, 10), the mines' and stores' yards, the hangar, the Small Generator, the factories' approaches |
| `0x20000000`, the building's own size | 7 | the three factories alone — `fr_b_plant` 2, `fr_l_plant` 3, `fr_m_plant` 2 |
| neither, size class 2 or less | 884 | everything else |

So the gate says what the capture rule says. **All 21 control pods are
"size 2 or less"** vertices, which is the same bound the capture order puts on
a capturer ([27-ownership](../../27-ownership/evidence.md#capture)) — the path graph
refuses a medium or large bot the pod a second time. Of the 124 exits (flag
1), 66 are ground-level and 58 are not. The missions place **190 units and
buildings of size class 3 or 4** against 222 of size 1 or 2, so the gate is
shut to nearly half of what is on a map.

**The link flags come from the link's own tail.** The loader builds a 56-byte
link and copies the file's forty bytes — start, end and eight further words —
to its front, the eight as four pairs at `+8`..`+0x24`
(`ArealMap.dll:0x1000a568`–`0x1000a5a0`). The neighbour the search is handed
takes `0x20000` when **both** the link's `+0xc` and `+0x1c` are zero and
`0x10000` when the first is zero and the second is not (`0x1000a274`,
`0x1000a294`, and the same pair for the other direction at `0x1000a2d4`,
`0x1000a2f4`) — so they are the file's tail words 1 and 5.

*Measured*, over all 1096 links: **1078 carry neither, 18 carry `0x10000` and
none carries `0x20000`.** The eighteen sit on the three mines (2 each) and the
three factories (4 each), and are the only links in the shipped game a walker
may not cross; a flyer may, and nothing in the install is shut to everything.
The tail takes three shapes: all −1 on 1034, (−1, 0, −1, 0, −1, −1, −1, −1) on
the eighteen, and a node index with 1 beside it, four times over, on 44. So the tail is not `0xFFFFFFFF`
throughout.

**So the doors a passage opens are in the building's file** (*read*). The tail is four pairs, a node and a
mask of states, and the four dwords at the live link's `+0x28`, past the forty bytes the load copies, are
the items that play those four nodes, looked up as the building's behaviour attaches: `MHallWay` slot 21
(`0x1000bce0`) asks each door and elevator of the building which nodes its channels play and puts its item
beside each pair that names one (`0x10009910`). The opener (`0x1000b170`) takes each of the four that is
not −1, asks the building for that item's class and, on class 12, `CICLS_DOOR`, opens it. What a link then
asks of its door is under [A leg inside a building](driving.md#a-leg-inside-a-building-and-its-doors).

**The load asks nothing more of the file.** After the links it makes the hall way's list of **exits**
(`0x10009ef0`, `0x1000a5c6`): one record of 56 bytes for each vertex with flag 1, 4, `0x20000` or
`0x40000`, holding the vertex and no link yet, and its place in the list kept at the vertex's `+0x58`, −1
on the others. That list is what slot 11 walks.

**What a link's item answers, by its class** (`0x10009cb0`): class 12 the door's test (`0x10009b40`), class
11 an elevator's (`0x100099c0`), and any other class, or no item, 0, which is shut. An elevator's answer is
one bit of nine. Standing, it is `0x10` to `0x100`, by which of five levels its progress, property `0x71`
with its sign turned, rounds to. Moving, it is `0x200` to `0x1000`, by the run between two levels it is in
and which way its switch word sends it, and 0 off either end. It also hands back the time left, the part of
the step not yet done × property `0x70`; a door that stands hands back 60. Nothing ships an elevator (0 of
1066 components, against 56 doors), and every shipped mask is −1, 0 or 1, none of them an elevator's bit.

### Who relinks a hall way

Status: *read*.

**A building does, as its own behaviour attaches** (*read* 2026-12-13,
[A building is a static too](#a-building-is-a-static-too)): it goes
to `OnAddStatic` by its own id, so the areals under its own exits are linked in and
every building's exits are linked out.

A link between the ground and an exit is two links, one each way, and they are
made in different places at different times (*read* 2026-12-05).

**The way out: `MHallWay` slot 11** (`0x1000b390`; the vtable is `0x10039420`,
installed by `CreateHallWay` at `0x10009749`). It walks the hall way's exit list
(`+0x50`, `+0x48` records of 56 bytes, each naming a vertex of the array at
`+0x28`) and gives each record its links afresh:
- its own vertex (`0x1000b49c`);
- for a vertex with flag 1, **the walkable areal or sub-areal under it**, a
  place of kind 1 or 2 whose areal's word is not 0, at a cost of 1
  (`0x1000b4db`–`0x1000b56f`);
- for a vertex with flag 4, every vertex with flag 4 of every other building,
  closer than 50, at 0.1 (`0x1000b593`–`0x1000b719`);
- for a vertex with flag `0x20000` or `0x40000`, a third pass over the buildings
  that adds no link at all (`0x1000b745`–`0x1000b7df`).

A hall way whose own building answers no id is passed over (`0x1000b3e4`).
**Two sites in the whole install call slot 11**, both in `ArealMap.dll` and
both at the end of the same pass: `OnAddStatic` (`0x10022cae`) and
`OnRemoveStatic` (`0x10023168`). Each takes the game queue's class-3 list,
every building, and runs slot 11 on the hall way of every one that answers
interface `0x303`: no flag or kind of building is chosen among them. So **every
building's exits are linked out to the ground whenever a static is added or taken
away** ([A tree or a stone](#a-tree-or-a-stone-cuts-the-areals-it-stands-on)), and a
building's own attaching is such a time.

**The way in: the areal link pass** (`0x10023240`). The only links from the
ground to an exit are made there, as the pass relinks one areal: for every
building in the class-3 list with a hall way and an id, each vertex with flag 1
that resolves to this areal itself (kind 1, logged *"LINK: Areal-Out"*,
`0x10023666`) or to one of its sub-areals (kind 2, *"LINK: SA-Out"*,
`0x10023db5`) gets a link from it at a cost of 1. Those are the module's only
two `LINK:` lines, and the pass has three calls and no pointer kept to it:
- **the map's load**, every areal (`0x1001e657`), inside `CreateSystemArealMap`,
  which the landscape's constructor calls (`Terrain.dll:0x10017369`).
  `iron3d.dll` makes the landscape (`0x100a2322`) before it makes any building
  (`0x100a26c3`, [A tree or a stone](#a-tree-or-a-stone-cuts-the-areals-it-stands-on)),
  so **at load there is no building to link in**;
- **`OnAddStatic` and `OnRemoveStatic`** (`0x10022c70`, `0x1002312a`), on the
  areals the static breaks, their walkable neighbours, one step out
  (`0x10022b1c`–`0x10022ba7`), and the areals under the static's own hall-way
  vertices — the static looked up by its own id (the game queue's slot 11,
  `0x10022bbc`). A tree or a stone has none; **this part is for a building**, whose
  exits stand outside its ring.

*Measured* over the 28 missions with a hero to play: 1075 exits, 28 of them off
walkable ground, and 11 of the other 1047 inside a building's ring, so **1036 are linked**.
266 of the 1047 stand on an areal a placed tree or stone relinks, and 7 of the missions place
none. On Tut_4 the recording's helicopter goes into the Large Factory by exit 67, at
(733.1, 1022.2), which is linked in as the factory itself attaches: the map's one tree relinks the
areal under exit 70 and no other exit's.

**The engine** links every live building's exits both ways, and the flag-4 vertices of
two buildings to each other. A unit's walk is searched over all of them.

## Choosing the way

### The search

Status: *read*. It is `MWorldGraph`'s, `Behavior.dll:0x10042c10`.

1. It is A\*, its open list ordered by the cost so far plus the distance from
   a node's centre to the goal's (`Behavior.dll:0x100431c0`); an areal's centre is its
   record's `+0`..`+8`, at height 0, as the map's load leaves it: a record whose centre lies
   outside its areal has a drawn point written over it
   ([Which points a sub-areal keeps](#which-points-a-sub-areal-keeps-and-where-its-centre-falls)).
2. Each link's new cost is (the cost so far + the link's) × (1 + `rand()` ÷
   32767 × 0.7). The 0.7 is the graph's `+0x38` (`0x1003642b`, `0x10042e0b`).
   The factor compounds along the path.
3. It stops as soon as it reaches the goal (`0x10043011`, "Reached"). It
   fails after taking 2048 nodes off its open list (`0x100207df`).
4. A flag `0x20000` on a link is never crossed; `0x10000` only with `CanFly`
   (`0x10036934`). Links between areals carry `0xffff`.
5. A hall-way vertex also gates the unit by size (`0x10042d08`): flag
   `0x10000000` passes; `0x20000000` passes when the building's property
   `0x201` is at least the unit's `+0x960`; otherwise only a unit whose
   `+0x960` is at most 2.
   Before that it refuses a vertex **on a node that shows its damage** to everyone
   (`0x10042d44`, *read* 2026-12-13): `MHallWay` slot 4 fills the record's `+0x28` from
   the node's stage value, the building's `IAnimation` slot 29 `+8`
   (`ArealMap.dll:0x1000a735`–`0x1000a748`, `AniMesh.dll:0x10005b87`), which is 0 while
   the node is whole
   ([31-packages](../../31-packages/evidence/tasks.md#the-escape)). A unit already there may walk off.
   `+0x960` is the **size class** — T 1, S 2, M 3, L 4 — which the behaviour
   takes from the root component's member name, a unit's third letter and a
   building's fourth (`Behavior.dll:0x1000cee0`), so the gate measures a unit
   against the building it is walking into.

The function names itself: both its bug lines read
*"\*\*\* Bug!!!: MWorldGraph::AddNeighbourToFront()"* (`0x10042d7d`,
`0x10042d84`).

**The search runs from the unit's end.** The walker hands it the unit's place
first and the goal second (`Behavior.dll:0x10036865`–`0x1003695a`), it starts
from the first (`0x10020915`–`0x10020986`), and each step takes the links of the
node it is on (`0x10042c80`). So a walk **into** a building needs a link in,
and a walk out a link out.

### The zones, which nothing asks for

Status: *read*, and *measured*.

**The game numbers the parts of the map that hang together.** At the end of the map's load, and of every
static added or taken off (`ArealMap.dll:0x1001e65f`, `0x10022cb6`, `0x10023170`), `0x1001e790` puts −1 in
every areal's `+0x24` and every sub-areal's `+0x2c`. Then, areal by areal, from each walkable areal or
sub-areal that still has none, it takes the next number, from 1, and spreads it (`GrowLinkedZone`,
`0x1001ee30`). That goes out in rings along every link of the node it is on, whatever the link's flags, a
building's exits and points among them, and numbers what has none. What already has another number is left as
it is, with *"\*\*\* M_ISystemArealMap::GrowLinkedZone(): Logical error"* logged.

**Inside a building the number is written once.** A vertex keeps its own at `+0x4c`, −1 from the building's
file (`0x1000a553`) and reset by nothing. So after the first static that finds the building linked, a zone
stops at its exits, and the two banks of a canyon stop being one zone over their bridge.

**Nothing reads it.** The search takes no zone and compares none: a goal it cannot reach is found out by
running out of links, or of its 2048 nodes ([The search](#the-search)). Inside the module the two fields
are read by the numbering alone, to see whether a node still has none (`0x1001e872`, `0x1001e82a`). Of the
three ways to the number from outside:

- slot 51 of the areal map answers where it is kept, and its two calls are the spreading's own
  (`0x1001ee41`, `0x1001eed1`);
- `MHallWay` slots 24 and 25 answer a vertex's `+0x4c` and `+0x50`, and the one call of either is slot 51's
  (`0x1001ed00`);
- slot 6 hands out an areal, whose number would be `+0x20` of what it answers. Each read at `+0x20` in a
  function that asks slot 6 goes through the areal's record first, and so reads its *walkable* word. That
  word's readers, 19 of them in four modules, are the control: `Behavior.dll:0x1003bd67` is one.

`MHallWay` has a `GrowLinkedZone` of its own (`0x1000b950`), over a building's points alone, for the number at
`+0x50`. No call reaches it and no table holds it, where the same search finds the areal map's two callers.

*Measured*: the 33 maps have 92 zones as they load, with nothing cut out of them. Ten have one, and 15 more
than one over 2500 m². The largest holds over 0.99 of the walkable ground on 18, and least of it, 0.40, on
*Mission.03.bis*. Cut about their statics, the maps of the 28 missions with a hero go from 80 zones to 102;
their bridges, taken as links, make it 95. So on *The Iron Monster*'s KM_4 the larger bank is 0.59 of the
walkable ground, and the two banks together 0.999.

**The engine** keeps no zones, and needs none.

### Where a walker may be sent

Status: *read*.

`MWalker::SetTarget` first empties the three
queues, and answers 1 only once the global path is found (`0x1003bfdf`).
It then looks up the areal under the goal (system areal map slots 7
and 6). It refuses the goal when there is none, or when the areal's word is 0
and the chassis profile lacks `CanFly` (`0x1003bd5d`). A flyer is not
searched at all on open ground: `SetTarget` copies `CanFly` into walker
`+0x28` (`0x1003bb94`) and queues the goal straight (`0x10036915`). It clears
`+0x28` when either place is on a building (`0x1003bfcc`).

### Off a non-walkable areal

Status: *read*, `Behavior.dll:0x1003dde0`.

A walker idle on an areal with
word 0 logs "Cannot leave Non-Walkable Areal" (`0x1003e2dc`). It then tries 50
random points in a square about itself, of half-width 30 (`0x1003e2f4`). Each
round adds 3 to the half-width, while it stays under 500 (`0x1003e400`). It takes
the first point on a walkable areal, empties its queues and goes there straight,
not by the search ([Walking out](driving.md#walking-out)). With none it logs "Warbot
is absolutely in non-walkable". The square doubles its half-width on every try
for an animal, a unit whose slot 14 answers `0x20000000`.

## From one areal to the next

### The waypoints

Status: *read*, `Behavior.dll:0x10036a80`.

Each step from one areal into the next finds a point on an edge the two share. Where the straight
line to the goal crosses that edge, the point is the crossing. Otherwise it is one of the edge's
ends moved 3 along it (`0x10036cc5`): the one that makes the way through it, from the last point to
the goal, shortest. The line runs from where the walk stands, which after a step is the point it
queued last (the second of the two points below), and the edges asked are the whole areal's own with
the next areal across, whether or not that areal is broken (`0x10036aeb`). A crossing is taken
whatever came before it, and an end where its way through is shorter than the best so far, which a
crossing counts from itself to the goal alone (`0x10036ba6`–`0x10036c8c`, `0x10036d99`).

**The waypoint is not queued: a point either side of it is** (*read* 2026-12-20,
`0x10036f6f`–`0x10037436`).
From a whole areal the step goes on:

1. **The second crossing search** (`0x10036f9e`–`0x10037082`). The way from
   where the walk stands to the waypoint is tested against every other edge of
   the areal, both ends of each included (`0x10022060`). Where it crosses one, the
   walk asks every building in the game queue's class-3 list for its contour,
   variable `0x203`, and whether the way meets one of its edges or has an end
   inside it (`0x100418c0`, the edge test `0x100416b0`, a crossing within both
   segments' boxes). A tree's or a stone's box is not asked. With both, it logs
   *"bCrosBadAreal:0"* and **queues the areal's corners**, from the one nearest
   where the walk stands towards the waypoint's edge, each 1 m in along the unit
   normal of the chord between the corners either side, up to and not including
   the edge's own first corner, so that the way back round queues the edge's other
   end and the way on does not (`0x1003743b`–`0x100377d1`). It goes
   on round, by rising index, where the edges from that corner to the edge's end
   come to less than the other way's sum, and **that sum is two edges**: the one
   behind the nearest corner and the one behind the waypoint's edge, the loop
   stepping straight to the edge's own corner where it should step to the corner
   before (`0x100375a8`, `mov esi, ebp` with `ebp` the edge). So an areal round
   which the honest way back is shorter is walked round the long way.
2. **A point either side** (`0x10037088`–`0x10037436`). The waypoint is moved
   along the edge's left normal, into the areal, by 0.2, 0.4, … while below 2,
   to the first the areal's polygon holds (`0x100214a0`), or to the last tried,
   and queued with the areal's id. Every shipped areal turns counter-clockwise
   (*measured*: all 34,662), so the left of an edge is its own areal. Then the
   waypoint is moved the other way by 0.5, 0.7, … while below 3, to the first
   the next areal's own polygon holds, whether that areal is broken or not, and
   queued with the next areal's id and, for a sub-areal, its index. The walk
   measures the next step from this second point. Both points are queued at
   height 0 and with no rest mark.

From a sub-areal the step is the same in kind (`0x100377d6`–`0x100381ef`,
[Waypoints from a sub-areal](#waypoints-from-a-sub-areal)): its
waypoint, the walk round the sub-areal, `0x10041a00`, from where the walk stands to
the waypoint, and the two points, the first from 0.2 while below 2 inside the
sub-areal and the second from 0.2 while below 4 inside the next sub-areal, or the
next areal where that is whole.

### Waypoints from a sub-areal

Status: *read*, `Behavior.dll:0x100377d6`.

The edges asked are the
sub-areal's whose neighbour entry names the next node's areal and, where the next node
is a sub-areal, its index too (`0x10037935`–`0x1003794d`).
Where the line to the goal crosses the edge, the point is the crossing. Otherwise it
is an end moved 0.2 × the edge's length in, and an edge whose fifth is under 0.05 m
gives none (`0x10037b17`–`0x10037b2c`). *Read* 2026-12-20 (`0x10037dea`–`0x100381ef`): the
waypoint is not queued. The walk round the sub-areal goes first, from where the walk
stands to the waypoint; then a point 0.2, 0.4, … while below 2 into the sub-areal's
own polygon, with its ids; then one 0.2, 0.4, … while below 4 into the next
sub-areal's polygon, or the next areal's where that is whole, with the next node's
ids, from which the next step measures
([The waypoints](#the-waypoints)).

### The walk round a sub-areal

Status: *read* 2026-12-20, `Behavior.dll:0x10041a00`.

It does nothing
for a whole areal (`0x10041a26`). Where the way from its start to its end meets an
edge of the sub-areal (`0x100416b0`) and a building's contour (`0x100418c0`), it
queues the sub-areal's corners from the one nearest the start, the shorter way round
by the edges' lengths both ways, to the corner it is handed, or, handed none, the
one nearest the end, not including it (`0x10041b3f`–`0x10041c92`). Each is pushed in
along the unit normal of the chord between its neighbours by **the last** of −3,
−2.79, … below 6 that leaves it inside the sub-areal's polygon, so as deep as 5.82
m (`0x10041cff`–`0x10041e6b`); failing all, by the first of 100 points drawn about
the corner by `rand()`, each axis moved by ±1 and never within 0.2 of 0, that lies
inside (`0x10041e85`–`0x10041f3d`); failing those, 0.1 in (`0x10041f97`). Each is
queued at height 0 with the sub-areal's ids. Three places ask it: a step out of a
sub-areal, handed the corner at its waypoint's edge (`0x10037e74`); a step onto a
hall way's exit, to the exit's approach (`0x10038511`); and the goal, where its node
is a sub-areal (`0x10038cb1`–`0x10038d15`). The polygon the corners are pushed into
holes nothing: a sub-areal a building lies wholly inside is the areal's own
corners, and a corner may be pushed into the building.

**The engine** crosses from areal to areal as read (2026-12-20; `Graph::cross`, `round_whole`,
`round_piece`; `a_step_queues_a_point_either_side_of_its_waypoint_and_none_on_the_edge`,
`a_way_that_leaves_a_whole_areal_across_a_building_goes_round_its_corners_the_two_edge_way`,
`a_way_out_of_a_piece_that_meets_a_building_goes_round_the_pieces_corners_pushed_deepest_in`),
its building contours the ones it cuts the areals by.
Its `rand()` is not the game's (a stand-in it has for the search's draws), and a
piece's edges are its triangles' ([The local path](#the-local-path)).

## Round an obstacle

### The local path

Status: *read*.

The generator (`0x10038e00`, from the takt at `0x1003d719`) takes the head of the
global queue as its finish, and the place the last leg ended as its start. Its outline
is the sub-areal's polygon or the whole areal's, and its obstacles every hole of a broken
areal (`0x10039002`–`0x10039089`), which are the contours that lie wholly inside one sub-areal
([How a footprint is cut out of an areal](#how-a-footprint-is-cut-out-of-an-areal)): one that crosses
an edge is part of the outline. An unbroken areal gives it none, and a leg across one
that is not convex still has the outline to turn by. It logs a start or a finish inside
an obstacle contour (`0x10039365`, `0x10039337`).

1. **Each pass** tests the line from start to finish against the outline and every
   obstacle (`0x100223b0`, which counts crossings and logs an odd count as an error) and
   keeps the nearest crossing. A flyer takes no contours (walker `+0x28`, `0x10039156`).
   *Read* 2026-12-20: a contour is hit only where the line crosses it **twice or more**
   (`0x1003921f`, `0x100393cd`), so a line that ends inside an obstacle does not hit it. The
   crossing test (`0x10022060`) takes both ends of the line and of each edge inclusively and
   passes over an edge within 10⁻⁶ of parallel; it hands back the first crossing along the
   line and its edge, the last and its edge (`0x100224ca`–`0x10022520`). The outline is tested
   first and taken whatever its distance; an obstacle replaces it only where its first
   crossing lies strictly nearer the start (`0x1003941a`–`0x10039426`).
2. **A clear line** queues the finish locally, moves the start to it, and takes the
   global finish again (`0x100394cb`–`0x10039571`).
3. **A hit** chooses a way about that contour by which run is shorter
   (`0x10022650` for the outline, `0x10022540` for an obstacle), and walks its corners
   in that sense from the crossing until the corner where the line from the start no
   longer falls inside (`0x10039652`–`0x10039716`). An obstacle's run (*read*
   2026-12-15) is a length: from a point to the corner it starts at, along the
   contour's edges corner by corner, one way or the other round it, to the corner it
   ends at, and on to a second point (`0x10022540`–`0x10022636`); a corner out of the
   contour's range gives 0. The outline's (`0x10022650`, *read* 2026-12-18) is **an angle, not a
   length**: seen from the point it is handed, it sums the signed angle each edge
   subtends, corner by corner one way or the other from the corner it starts at to
   the one it ends at, and then the angle from that corner to a second point
   (`0x100226a7`–`0x100228c4`). Each angle is the arc-cosine of the two directions'
   normalised product (`0x1004cfd0`), π where it is −1 or less, 0 where it is 1 or
   more or either direction is shorter than 10⁻⁶, signed by `0x10021270`; a corner out
   of the outline's range gives 0 (`0x1002265e`–`0x10022682`). The generator runs it
   both ways (`0x1003959a`, `0x100395c6`) and keeps the way whose sum is the smaller
   in size (`0x100395cb`–`0x100395f9`). So about its outline the generator goes the way
   that sweeps the smaller angle about that point, and about an obstacle the shorter way.
   *Read* 2026-12-20, in full:
   - **What the runs are handed.** The point is the first crossing; the second point the
     last. Back round the contour runs from the first crossing's edge's own corner to the
     corner after the last crossing's edge; on round it, from the corner after the first
     crossing's edge to the last crossing's edge's own corner (`0x10039576`–`0x1003963e`,
     an edge k running from corner k to k + 1). The outline's sum has a third term:
     before the corners, the angle from the second point to
     the first corner (`0x100227c4`–`0x100228c0`), so it is the winding of the loop the
     second point, the corners and the second point again make about the first. The
     outline goes on round where that sum is no larger in size than back round's
     (`0x100395fb`, `test ah, 0x41`), an obstacle only where its length is strictly the
     shorter (`0x10039649`, `test ah, 5`).
   - **Where the corners stop.** Going back, from the first crossing's edge's own corner,
     and going on, from the corner after it, the walk steps to the next corner while the
     start lies on the side of the edge it steps along that the contour faces: (c − s) ×
     (c − c₋₁) for a corner c reached going back, (c − s) × (c₊₁ − c) going on, times +1
     for an obstacle and −1 for the outline, below 0 (`0x10039652`–`0x10039716`,
     `0x10039976`–`0x10039a44`). So it stops at the corner past which the start sees no
     more of an obstacle, or round which an outline's notch opens; and at most once round.
4. **The new finish stands off that corner by the sum of the unit normals of its two edges**
   (`0x100397b4`–`0x1003986c`), √2 at a right angle, less on a shallow corner: each edge made a unit
   across the ground (`0x10021150`, z set to 0) and turned to its right for an obstacle, to its left
   for the outline, so out of a counter-clockwise obstacle and into the outline. **Where that point
   falls out of the outline or into an obstacle, the generator walks the contour instead** (*read*
   2026-12-20). It logs the fall (`0x100398d3`, `0x10039910`), and the log clears a flag
   (`0x100398de`, `0x1003991c`), and with it clear (`0x10039944`) it queues the first crossing
   (`0x10039a49`–`0x10039ac1`); then the contour's corners, each pushed off by its two edges'
   normals as above; then the last crossing (`0x10039fdf`–`0x1003a044`); and starts again 1 mm past
   the last crossing, on from the first (`0x1003a047`–`0x1003a0ea`, "Hardly generated vNowStart"),
   making for the global finish. **The corners walked are not the way it chose, as read.** Going on,
   they are those from the corner after the first crossing's edge up to, and not including, the last
   crossing's edge's own corner (`0x10039ad6`–`0x10039d5a`); going back, from the last crossing's
   edge's own corner down to, and not including, the corner after the first crossing's edge
   (`0x10039d5f`–`0x10039fd9`). Of the corners the way on passes between the two crossings, the walk
   on queues all but the last and the walk back all but the first, in reverse; neither queues the
   corners of the way back. Across a square from one side to the opposite, the way on passing two
   corners, either walk queues one of them.
5. It ends when the start is within 3 of the global finish across the ground
   (`0x1003a1f0`), and after 100 passes logs *"Infinite Cycle detected in LocalPath
   generator"* and queues the finish straight (`0x1003a27f`), **taking back what it queued
   in the meantime** (*read* 2026-12-20): the local queue's slot 5 drops everything past
   the count it held as the generator began, `[esp+0x16c]` (`0x1003a3bd`–`0x1003a3d5`).

### Which place it passes over

Status: *read* 2026-12-18.

The takt runs the generator only when the
leg cutter (`0x1003a480`) finds nothing left in the local queue (`0x1003d6b7`–`0x1003d719`). It
hands it, for its start, the trajectory's last record with the areal the areal map finds under it
(slot `0xc0`, `0x1003d540`–`0x1003d63f`); the finish is the global queue's head, `+0xf4`, copied
whole (`0x10038e38`–`0x10038ea1`), its areal in `+0xc`.
- **A place a clan mate holds** is its first test, before any other
  ([Waiting for a clan mate](#waiting-for-a-clan-mate)).
- **A head or a start on a hall way** goes to the hall-way leg (`0x10038ebf`, `0x10038ece`).
- **A walker's head in another areal than the start's** is queued locally as it is, with no
  outline and no test of distance (`0x10038ed7`–`0x10038f3c`, walker `+0x28` clear).
- **Otherwise**, a walker's head in the start's areal and any head of a flyer's, the first test
  is the 3 m one (`0x100390a3`–`0x100390fd`): within 3 m of the start across the ground, the
  head is dropped from the global queue and nothing is queued for it (`0x1003a207`–`0x1003a23f`).
  Its rest mark, `+0x18`, goes onto the last local place, which here is none, the local queue
  being empty; only the same test after a clear line (`0x1003a1f0`), on the head that follows the
  one just queued, hands the mark on.
- **What areal a head carries.** A waypoint's is the search's node at the step, `[esp+0x64]`
  (`0x100371c4`); an exit's approach and the exit are one record queued twice, with the rest mark
  and one areal, `[esp+0x2c]` at the step (`0x100384f1`, `0x1003852b`, `0x10038570`). That areal is
  **the step's first** (*read* 2026-12-18): the areal the walk is in on its way there. The path's
  loop keeps the node it comes from, its type word and its id, handed on at the loop's end from the
  node it stepped to (`0x10038ae7`– `0x10038af9`, read at the top as `eax` and `edi`), and reads the
  next from the path's record, `+0x10` and `+0x14` (`0x100369cd`–`0x100369e4`). A step between two
  areals stores the first's id in `[esp+0x64]` when its node type is one of 1, 2, 4, 5, 8, 9 and 10,
  and −1 else, and the second's in `[esp+0x68]` (`0x100369fd`–`0x10036a5d`); the waypoint takes the
  first into its `+0xc` (`0x100371a0`–`0x100371c4`). A step onto a hall-way exit, type 3, stores the
  first's id the same way at `[esp+0x10]` (`0x100381fe`–`0x1003822c`), which is the `[esp+0x2c]` the
  approach is queued with, read under the 28 bytes pushed for the call (`0x10038497`–`0x100384a8`).
  **The goal carries the areal under itself** (*read* 2026-12-18). The record queued at `0x10038d1a`
  is the walker's own goal, `+0xb8` (`[esp+0x78]`, made at `0x100367d4`–`0x100367eb`), and its
  `+0xc`, the walker's `+0xc4`, is written by `MWalker::SetTarget` and `AppendTarget` from the areal
  map's slot `0xc0` asked of the goal point itself: the areal's id for a node type of 1, 2, 4, 5, 8,
  9 or 10, else −1 (`0x1003bd8a`–`0x1003bdd7`, `0x1003c215`–`0x1003c259`), and its `+0x10` the
  sub-areal's index for a type of 2 or 5, else −1 (`0x1003bdd3`–`0x1003bdf3`, `0x1003c275`). The
  task's own record is copied in with its `+0xc` first and then overwritten; the walk helper every
  task walks through hands −1 there anyway (`0x10001960`). Before a goal in a sub-areal the walk
  goes round the sub-areal's corners where the way to it meets a building's contour
  (`0x10038cb1`–`0x10038d15`, the walk round, `0x10041a00`), and not at all for a walk whose walker
  `+0x28` is set (`0x10038b16`).

So a walker passes over a waypoint or an approach within 3 m where the areal map finds the last
leg's end in the areal the walk was in on its way there, and walks a short leg to one where it
finds it in the next. The goal is passed over so near only where the areal map finds the last
leg's end in the goal's own areal. The engine does so (2026-12-18), and a walk given
straight ([Which legs it runs on](#which-legs-it-runs-on)) passes over any so near
(`a_walker_passes_over_a_place_within_three_metres_in_the_areal_it_carries_and_a_straight_walk_any`); its
goal carries the areal under it, so a walker
walks a short leg to a goal within 3 m in another areal than its last leg's end.

### Which legs it runs on

Status: *read* 2026-12-20.

**The generator runs on every leg inside one areal, and never across an edge.** A step queues no
point on the edge it crosses but one either side of it, each with the areal it was moved into, and a
point the areal's polygon holds by 0.2 m and more ([The waypoints](#the-waypoints)). The leg to the
first starts in the areal it carries, and the generator runs; the hop to the second starts in the
areal before, and goes as it is; the leg from the second starts in the areal it carries again.
Neither end of a leg the generator takes lies on its outline, so the crossings it counts at a line's
ends are none. Only a scan that finds no point inside within its run, 1.8 m into the areal left or
2.9 m (3.8 m from a sub-areal) into the next, leaves a point outside, and the hop or the leg after
it then goes straight. And the flag every test of a flyer asks is walker `+0x28`, not `CanFly`
(`0x10038ed7`, `0x10039156`, `0x10038b16`), which `SetTarget` clears wherever the search runs
(`0x1003bfcc`): **a flyer whose walk was searched is a walker to the local path**, its contours
taken and its places passed over as a walker's, and only one given straight, from open ground to
open ground, has them all passed over within 3 m. The leg cutter's 20 m cuts are the chassis
profile's `CanFly` (`0x1003a5e5`).

*Measured on openparkan's engine*, played as *Brute Force*'s install test plays it on the medium
level: with the pass-over the neutral warbot's hunt of `41_mons` from 150 m takes 2.6 to 6.2
thousand of its life a round and its guns run dry after the 26th round with 182,499 of 245,462
left, from 80 m 176,273; without it the same hunt takes about 4.7 thousand a round and one blow in
the 16th takes the last 172,074. Easy and hard are won either way. So the medium win without it rests on
that blow, and the pass-over changes the fight's course enough to lose it.

### The unit's size

Status: *read*.

**The size of the unit plays no part**: the routine's only calls on the behaviour are for
the areal map, and no read of `+0x960`, of a radius or of a sphere stands in it. A big unit
rounds a corner the same 1.4 m off as a small one, and the collision pass answers for the
rest. What it takes for a corner is the footprint's, which is a tree's whole box, so
the trunk stands well inside.

A walker whose place is in a hole or an inflated contour logs "Leave Obstacle !!!!!!!!"
and fetches that contour to walk out of ([Walking out](driving.md#walking-out)).

### In the engine

**The engine** (2026-12-20) runs the generator as read before each place of a walker's walk on the
ground (`parkan_sim::local`): inside the outline the game traces the piece by, round every contour
that lies wholly inside the areal (2026-12-31), or inside the whole areal's polygon with none
(`the_outline_is_rounded_at_the_corner_of_its_notch_pushed_in`,
`an_obstacle_is_rounded_by_its_shorter_side_off_each_corner_the_start_sees_past`,
`a_corner_pushed_into_another_obstacle_has_the_contour_walked_from_crossing_to_crossing`). It runs
it only where the areal map finds the leg's start in the place's areal, as the game does
(`0x10038edc`), counts a crossing at a line's ends as the game does
(`a_crossing_at_the_lines_own_ends_is_counted`), and queues each step's two points; a flyer whose
walk it searches walks the local path as a walker
(`a_walker_passes_over_a_place_within_three_metres_in_the_areal_it_carries_and_a_straight_walk_any`);
and footprints that meet on an areal are one obstacle, the outer contour of their union, as the game
keeps them. One thing stands in: **the pieces are the triangles that hang together**, so a piece
links to every piece its triangles touch across the areal's edges, and a piece's edges, which a
step's waypoint lies on, are its triangles' edges, where the game's are its traced outline's.

## Waiting for a clan mate

### A place a clan mate holds

Status: *read* 2026-12-20.

The [local path](#the-local-path) generator's first test, before any other (`0x10038ea8`; and
`0x1003a418` for a hall-way head), asks `0x10040f90` whether any of the global queue's next two
places, or of the run of hall-way places after them, is a hall-way vertex (`MHallWay` slot 9) held
by another unit, and with one returns having cut nothing (`0x1003a453`). It passes over a holder of
another clan (`0x1004106a`), and a holder of the walker's own clan only where the walker's head task
is type `0x14`, the escape (`0x10041086`–`0x10041089`): every other walker waits for it. The places
are held as a run only from a hall-way head (`LockNextPath`, `0x100410c0`, called at `0x1003a423`),
and handed back as the dropper passes them ([Dropping the points a unit has
passed](driving.md#dropping-the-points-a-unit-has-passed)). So a walker on open ground two places
short of a building another of its clan is booked into runs out its points and stands until the run
is free. A booking is exclusive: `LockNextPath` books only a vertex no other unit holds, and logs
*"\*\*\* MWalker::LockNextPath(): Logical error"* for one another holds (`0x10041152`–`0x1004117d`).
**What gives a booking back** (*read* 2026-12-20): the dropper, the place the walker held and each
place of the stretch it drops (`0x1003c654`, `0x1003c706`–`0x1003c785`), and `0x100411e0`, which
frees every vertex the walker holds itself, its own place and the first four places of the global
queue, of the local queue and of the trajectory with the run of hall-way places after each (slot 10
with −1 where slot 9 answers its own id), and which `MWalker::SetTarget` (`0x1003bc5d`), the place
written outright (`0x1003c4e6`), the walker's clears (`0x1003c57e`, `0x1003dc99`, which a death
runs) and the dropper's plans made again (`0x1003c8d5`, `0x1003ceb2`) all call; `MWalker::UnLockOne`
(`0x10041520`) gives back one, the walker's own place, at the dropper's tail. **The engine** does
this: each unit's walk keeps the vertices it holds, booked from a hall-way head where no other unit
holds them and given back as passed and whenever its walk is set afresh, and every walker but an
escaping one waits for its clan mate's
(`a_walker_books_the_run_from_a_hall_way_head_and_gives_each_vertex_back_as_it_passes_it`,
`a_walker_waits_for_its_clan_mates_vertex_among_its_next_two_places_but_not_its_local_points`). C02
M01's two wingmen cross the bridge so: the second waits 22 s on the first's run and both cross, the
two never waiting at once
(`c02_m01s_wingmen_follow_the_hero_over_the_bridge_and_keep_out_of_the_canyon`): the first books the
run as it comes onto the deck at about 28 s and holds the second half's last two vertices, (27, 1)
and (27, 0), from 41.5 s until its Wizard's clock passes them at 49.5 and 50.0 s, and the second
sets off from the bridge's foot at about 52 s.

**Where it waits** (*measured on openparkan's engine*, 2026-12-20). Every shipped mission played
150 s with no input, a unit counted as waiting while a live clan mate holds a vertex of its run,
an escaping one not: three units in two missions wait, all warbots on patrol crossing a bridge
behind a patrol mate. On C02 M03, unit 17 stands 14.6 s at (1311, 1053) while unit 49 crosses the
bridge of buildings 22 and 23, and unit 48 waits 6.2 s at the foot of 24 and 25 while unit 5 is on
it, walking out the points it had; on C03 M01, unit 26 stands 17.8 s at (613, 1371) while unit 24
crosses the bridge of buildings 0 and 1. No other mission waits in those 150 s. So the rule moves
C02 M01's wingmen and these patrols; with a player's orders it can move any two of one clan sent
over one bridge or through one building's hall way within a run of each other: transports at one
mine or storage, units out of one factory, a squad sent through a pod or a gate.
