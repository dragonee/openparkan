# Evidence: buildings

What [buildings.md](../buildings.md) rests on, under the same headings. Where the text
gives an address with no module, [references.toml](../references.toml) names it.

## Walking into a building

Status: *read*, and *measured*.

Nothing enters a building by command. A unit walks in: the building's faces
are its floors and its walls, and its doors open for whoever stands on the
building near them. The capture that follows is
[27-ownership](../../27-ownership/evidence.md#capture)'s.

### A unit on a building is the building's child

**A unit standing on a building is in the building's own collision manager**
(*read*):

1. Standing on a building's face makes the unit the building's child
   ([Finding the ground](ground.md#finding-the-ground), step 7). `CBuilding`
   passes adding and removing a child to its agent (`Terrain.dll:0x100569f0`,
   `0x10056a20`).
2. Adding a child tells the parent (event 2) and then the child (event 6,
   `AniMesh.dll:0x10017670`); removing one tells the parent 3 and the child 7
   (`0x10017716`). An agent passes each event on as message 21 to its mesh,
   its control system and its collision object (`IGameObject` slot 20,
   `0x10001ba0`).
3. On 6 the collision object leaves its manager and joins the first ancestor
   that answers `0x203`; on 7 it only leaves (`Control.dll:0x1001f585`). Its
   next landscape face adds it back to the landscape's.
4. A building's agent answers `0x203`. Its build makes the building a
   collision manager of its own (`AniMesh.dll:0x10003538`) and files it in the
   agent's interface table (`0x100035ef`), and `CBuilding` passes the request to
   the agent (`Terrain.dll:0x10057cf6`).

**The world's pass runs the building's** (*read*). When the building's own
collision object attaches its interfaces, it asks its owner for `0x203`, keeps
the manager as its entry's pair handler and makes itself that manager's context
entry (`Control.dll:0x1001f600`–`0x1001f616`). In the world's pass:

- a pair of the building's entry and a mover goes to the handler's slot 7
  (`0x1001c22f`), which only lists the mover as a visitor (`0x1001c500`);
- after the pairs, each entry with a handler has the handler's slot 3 run with the frame's
  time (`0x1001c2d3`): the building's own pass (`0x1001c040`), over its members and its
  visitors. Its context is the building, not the landscape, so every one of them goes to the
  ordinary pair against it (`0x1001c1b2`, `0x1001d630`). The building is the larger sphere,
  the obstacle, and its level-0 faces push the unit out ([How the push is worked
  out](collision.md#how-the-push-is-worked-out)). Members and visitors are paired with each
  other the same way, and the visitors are forgotten at the end (`0x1001c2b4`).

So **a building's walls and floors push every unit on it or near it**, the one it stands on
included. The exception is a floor flagged 2, which pushes only a mover whose collision
flags carry 8 ([How the push is worked out](collision.md#how-the-push-is-worked-out)). A
walker standing on a building takes a push that points down whole (message `0x1b`). A
bridge's deck pushes the hero crossing it, except where its faces are flagged 2.

### A low ceiling and a walker on the floor under it

**A low ceiling and a walker on the floor under it** (*measured*, and *seen*
against it). C02 M03's Small Warehouse (`sto_l_n1`) is 6.3–7.5 m high inside:
its floor face stands at 36.62 and its ceiling's faces, on the interior node
`i09`, at 42.88–44.08. The medium walker `22mwlk1` the mission places on that
floor, logical id 28, has an agent sphere of 5.87 about a centre 0.41 above its
origin, which stands 3.04 over its feet: under that ceiling the agent sphere
would be pressed 2.85 m down, and the walker left with its hull at the floor
and its legs through it in every frame the push lands in. **That is not the
sphere the pair pushes out**: it is the node sphere, 3.92 about a centre 0.62
*below* the origin ([Who takes part](collision.md#who-takes-part)), which tops
out 6.34 over the floor, 0.08 into the ceiling's lowest face and clear of the rest.
Where it stands nothing presses it (*measured* on openparkan's engine: its body
stays 3.04 over the floor across ten seconds). The recording shows it
upright on its legs in the briefing and in play, and in **every** frame at
60 fps as the hero walks up to it, with no frame sunk ("Let's Play - Parkan:
Iron Strategy, Part 4", 1:43, 15:13–15:15); and a press would not show in any
case: the frame is drawn after the contact has lifted the push back
([Where it falls in a frame](collision.md#where-it-falls-in-a-frame)).

### What is drawn inside

**What is drawn inside** (*read*, in part). No node is hidden for good by where the camera
is (the draw picks its cells afresh each frame, [rooms.md](rooms.md)): the
node flag the draw skips starts clear (`AniMesh.dll:0x10012407`) and only a destroyed node
sets it ([26-damage](../../26-damage/evidence/hits.md#a-hit-from-the-round-to-the-node)). The
interior's coloured lamps are the building's lightmap on its lit batches
([07-objects](../../07-objects/evidence/materials.md#baked-lighting)): the lightmap replaces the scene's
light on them, times their texture ([How a lightmapped batch is
drawn](../../07-objects/evidence/materials.md#how-a-lightmapped-batch-is-drawn)). Its
consoles, signs, lamps, chimney smoke and dock glow are its controller's load group
([13-control](../../13-control/evidence.md#a-buildings-load-group)).

### The Large Factory and the Outpost of *The Constructor*

**The Large Factory and the Outpost of *The Constructor*** (*measured*, in
model space with z up from the placement):

| | Large Factory, `fr_b_plant` (`lplant01.dat`) | Outpost, `fr_l_angar` (`shang01.dat`) |
|---|---|---|
| way in | to the pod: the west side door `i21` (node 16) at x −26, up an 8° ramp to 0.96 ([below](#the-way-to-the-pod)); the front door `i05` (node 3) across x −11…11 at y 87.5–89.2, z 0–15.4, behind a forecourt floor at z 0 from y 87.4 to 108.5, into the entrance hall | no door: ramps from z 0 to 1.9 at both ends of its hall |
| doors | 3, on nodes 3, 16 and 14 (the entrance and two side doors at x ±26), rate 0.4: open in 2.5 s | none |
| floors | entrance hall `i01` at 0; the pod room at −12.4 | hall at 1.9; under the pod 0.48 |
| pod | node 25 (`i17`), radius 4.77, centre (0.06, −48.66, −9.67): zone 3.82 across | node 2 (`o03`), radius 6.37, centre (19.40, 8.79, 4.79): zone 5.10 across |
| capture fires | 4.5 s after the pod starts opening | 3 s |
| lightmap | on 100 of its 438 batches | none |

Mission 02 places the Large Factory 0.08 above the ground under it, so a unit
walking up to a door is the building's from the forecourt, or the floor before
a side door, on.

**Against the recording** (*seen*, 30 fps). The hero comes up to a side door,
the factory's west one ([below](#the-way-to-the-pod)), not
the forecourt, at 92–94 s. It is in the dark doorway at
94.5 s and under the cross corridor's lamps at 96.5 s. It stands on the pod from
102 s at the latest, and at 106.3 s the
factory screen and "Building is captured" appear in the same frame. The
autocannon and the laser fire at 94.6 s, as the hero reaches the door, both strike
its leaf at 94.77, still shut, and the cannon's count drops from 500 to 499. A door that opens for the
hero needs no shot, he comes within its reach at about the same moment, and the recording does not
show which opened it. He is up against the leaf from about 95.0 s: his panel goes on reading 50, but his
distance stands at 41 m until 96.4, when the leaf is low enough, and he is through at 96.5. Walking out, from
158.2 s to about 167.5, the hero fires nothing. Inside the Outpost, at 334–338 s, it is captured the same way.

### For an engine: a unit in a building, each frame

**For an engine** — *derived*, in this order each frame:

1. A unit whose nearest walkable face is a building's is that building's
   child. The building keeps its children and their bounding-sphere centres.
2. For each child that moved: drop every door's hold. For each door not locked
   shut, for each of its nodes, if the child's centre is within
   (child radius + capsule radius) of the part's capsule's segment, open the
   door (switch its item on, unless already open or opening) and hold it. The
   capsule is the node's level-0 box stood on its longest world axis, from one
   end face's centre to the other's, as wide as half an end face's diagonal
   ([How a door opens and shuts](#how-a-door-opens-and-shuts)).
3. Tick every door: opening → open when its item stops (the time kept);
   open → closing when unheld, not locked open, and 5 s past opening; closing
   → shut when the item stops. A door's item steps like any other
   ([28-chassis](../../28-chassis/)).
4. Collide: a building's faces push every unit on it or touching its sphere,
   the faces of a door that is open excepted; units on the same building push
   each other. Work the pushes out, run each unit's ground contact, and only
   then move the units by their pushes
   ([Where it falls in a frame](collision.md#where-it-falls-in-a-frame)).
5. Tick the pod ([27-ownership](../../27-ownership/evidence.md#capture)): a child in
   the first computer's zone switches it on; when it has opened, and that child
   is still there, the capture callback runs once. For another clan it takes the
   building, shows string 5039 "Building is captured" as a System line with its
   voice, and at once opens the building for the player (a plant's page 5); for
   the player's own clan it only opens it.
6. Leaving is walking out: a door ahead opens as the unit nears it, and once a
   landscape face is nearer the unit is the landscape's again.

## Doors

Status: *read*, *derived* and *measured*.

**Doors** (*read*). `CBuilding` files each class-12 item as a door, with the
nodes its channels play (`Terrain.dll:0x100583a2`–`0x100584e8`), and each
class-13 item as a computer. A door has a state, the time it opened, a lock
flag and value, and a hold.

### How a door opens and shuts

- **Filed, it is shut** (*read*). Once every item is filed, the filing hands
  each door's item, and the **first** computer's, switch word 2 through
  `IItemManager` (interface `0x202`, `CBuilding +0x3c`) slot 6
  (`0x10058532`–`0x1005854f`, `0x100585a1`–`0x100585be`; `Control.dll:0x1002ed30`
  sets the item's property `0x600`, its switch word). That is the word the
  timed close sends (`0x1005766d`). It then puts the door's state at 2, closing,
  and its lock flags and hold at 0; the computer's state at 0. A word of 2 runs
  the progress back from its 0, which is an end at once, so the item holds 0
  and clears its word
  ([28-chassis](../../28-chassis/evidence.md#what-a-devices-value-turns)):
  every door and pod starts shut and still, whatever the constructor's 5.
- **A second computer is left running** (*read*, and *measured*). The filing
  switches index 0 of the computer list alone (`0x1005858e`), and
  `CBuilding::SendMsg` drives that one alone (`0x100577ad`–`0x100577ed`). **18 of
  `fortif.rlb`'s 30 controllers carry two class-13 records**, each second one
  on a single node beside the first's: the Outpost's `o04` beside its pod `o03`,
  the Small Bunker's `i14` beside `i13`. The second keeps the constructor's word
  5, open and wrapping, so its node plays round for ever; 10 of those 18
  channels wrap.
- **It opens for a child that comes near.** A child that moves tells its
  parent (event 1: an object setting its matrix tells its parent,
  `AniMesh.dll:0x10017be1`). The building's notification (`CBuilding` slot 20,
  `0x10059f40`) first drops every door's hold. Then, for each door part, it
  takes the part's capsule from the building's mesh — two points and a radius
  (`0x1005a27f`) — and measures the child's bounding-sphere centre to the
  capsule's segment. Within the child's radius plus the capsule's, the door
  opens (`0x1005b480`) and that child holds it (`0x1005a5a0`). A door locked
  shut (the lock flag with value 1) is passed over. A child that leaves
  (event 3) drops the holds it made.
- **The capsule is the part's box stood on its longest side** (*read*). The
  call is `IJointMesh` (interface `0x20`, `CBuilding +0x38`) slot 5
  (`AniMesh.dll:0x1000fd60`), asked in world space (2) about the door part's
  node. It asks its own slot 4 for that node's level-0 box — the current
  variant's, its eight corners through the node's matrix (`0x1000f760`) — and
  takes the diagonal *E* = corner 7 − corner 0 in the world. The corners are
  laid out as `0x10011850` writes them: 0 the minimum, 7 the maximum, and 1, 2,
  3, 4, 5, 6 taking the maximum on x; x and y; y; y and z; z; x and z.
  - Along **z** when *E*'s z is at least its x and its y (`0x1000fdd3`): from
    the middle of corners 5 and 7 to the middle of 0 and 2, the centres of the
    box's top and bottom faces.
  - Otherwise along **x** when its x is at least its y (`0x1000ff32`): from the
    middle of 1 and 7 to the middle of 0 and 4.
  - Otherwise along **y** (`0x1001007e`): from the middle of 3 and 7 to the
    middle of 0 and 6.
  - The radius is the distance from the first end to corner 7 (`0x100101b1`),
    half the diagonal of the end face.

  *Measured* over `fortif.rlb`'s **56** door parts at rest: 19 run along x,
  25 along y and 12 along z, and the capsule is narrower than the node's
  level-0 sphere on **56 of 56**. The Large Factory's front door `i05` is a
  capsule 22.1 long and 7.73 wide across the doorway at mid-height, against a
  sphere of 13.48; its side doors `i19` and `i21` are 11.5 long and 3.08 wide,
  against 6.53; the Small Bunker's `i03` 9.8 and 2.92, against 5.70.
- **Its states** (`CBuilding::SendMsg`, `0x10057550`). Opening switches the
  item on. Once the item stops, the door is open and the time is kept; the
  building sees it stop when the state word clears, at 0.9 ÷ rate
  ([27-ownership](../../27-ownership/evidence.md#capture)). An open door that nothing
  holds and nothing locks open closes 5000 ms after it opened: the item is
  switched off, and the door is shut once it stops.
- **An open door lets units through.** The push-out asks the building, for a
  face on a door's node, whether that door is open (`IBuilding` slot 17,
  `0x1005b620`), and drops the face when it is
  (`AniMesh.dll:0x1000dd13`–`0x1000dd46`). A shut, opening or closing door
  pushes like a wall, from wherever its channel has moved its node.
  - **A door that sinks pushes down** (*derived*, and *measured* on openparkan's
    engine). The Small Bunker's door `i03` lowers into the floor for 3.6 s. A
    hero pressed against it meanwhile keeps meeting its upper triangles, while
    the floor in front, at 74.63, hides the lower ones whose centroids have gone
    under it. The upper triangles' ends lie above the hero's centre, so their
    push points down and back, and a walker on a building takes a downward push
    whole. The ground contact that ends the frame lifts it again: held on W
    against the leaf, the hero's origin stays 1.25 m or more over the floor in all
    208 frames. An
    engine that runs the ground contact only at state steps lets those pushes
    add up between steps: the hero sank 1.2 m there, its origin to the floor, and
    on one build fell through it.
  - **A sinking leaf is gone before the door is open** (*derived*, and
    *measured* on openparkan's engine, 2026-10-01, when its contact searched afresh
    at each state step). The Large Factory's front
    leaf `i05` sinks its 15.4 m in 2.5 s, and the building counts the door open
    at 2.25. Both of its triangles' centroids are under the floor well before
    that and the floor hides them, and the centre's segment is stopped only by
    a face it crosses. So Mission 02's L-2f, whose pair sphere's centre flies
    8 m over the floor, goes over the leaf once its top is under that centre —
    3.7 m up, 0.27 s before the door reports open. A large walker, its centre
    3.2 m up, reaches the leaf while half of it still stands and is held
    there. Its feet's up pass reaches 7.5 and takes the leaf's top for ground:
    it is lifted 5.6 m onto the leaf and rides it down for a second
    (*measured* on the engine, C03 M02, and again 2026-12-13 with each foot keeping
    the face it holds: the floor's node ends at the sill, so the foot that crosses
    it searches, and takes the leaf's top at 7.2; the collision puts the walker back
    the next frame and it comes down over the next second). **The game's would be too**
    ([below](#a-doors-leaf-is-ground-to-the-walk-face-query)).
- **Two more openers:** a hit struck on a door's node opens it
  (`Control.dll:0x1000ec7e`, [below](#a-shot-opens-a-door)),
  and a hall-way link opens the doors listed on it
  (`ArealMap.dll:0x1000b170`), which is how a unit routed through a building
  gets through.

*Derived*: only the building's children are tested, so a door does not open for
a unit on the landscape outside it. It opens for a walker that stands on the
building's own floor near it, and a closed door it meets pushes it.

### A door's leaf is ground to the walk-face query

Status: *read*, and *measured*.

**The query reads a door's faces as it reads a floor's** (*read* 2026-12-05). A
`CBuilding` passes a request it does not answer itself to its agent
(`Terrain.dll:0x10057cf6`), so the walk-face query's interface `0x25` is the
agent mesh's, and its slot 2 (`AniMesh.dll:0x1000ccb0`):
1. **poses the mesh first** (the pose walk, `0x10008b30`, at `0x1000ccc3`), so
   a leaf stands wherever its channel has moved its node;
2. **visits every node** of level 0 of the current variant (`0x10007e90`) whose
   flags carry all of the query's word 1 and none of its word 2, every batch
   whose word carries all of word 4 and none of word 5, and every triangle
   whose flags carry all of word 6 and none of word 7
   (`0x10007f2e`–`0x10007f48`, `0x10007fdd`–`0x10007ff9`, `0x1000802d`–`0x10008043`).
   The ground contact's query carries 0, 2, 0, 0, `0x208`, 0, 8 in words 1 to 7
   after its type mask (`Control.dll:0x1001a66c`–`0x1001a687`): **no node whose
   flags carry 2**, no batch flagged 8 or `0x200`, no triangle flagged 8;
3. passes over a hidden node and one the point is not within its sphere of
   (`0x1000ce90`), and a face steeper than 80° or out of reach
   (`0x1000cfa0`).

Nothing on that way asks the building about a door. Every call the query and
its visitor make was listed: the pose walk, the visit, the slot lookup
`0x100124d0`, the visitor's own three slots, the shared vector routines
(`[0x100200f4]` slots 6, 7 and 30), the point test `0x1000d220`, and the
object's id for the answer. The control is the push-out's own door test, which
the same listing finds where it is known to be: interface `0x17` asked for at
`0x1000dd1f` and slot 17, `IsDoorOpen`, called at `0x1000dd3f`.

*Measured*: **no node** of the install's 435 meshes carries flag 2. The nodes of
`fortif.rlb`'s 56 door parts all carry `0xd1`, and 56 nodes of the 435 meshes
do. **54 of the 56 leaves have an upward face**, 184 faces in all, at rest —
156 of them flagged 2, the floor, 28 flagged 0 — in batches whose words are
`0x2000` (112) and 0 (72): none the query shuts out. The Large Factory's `i05` has four, its top at
15.36, flagged 2. So the leaf's top is ground to the game's contacts as it
sinks, open or shut, and a walker whose feet's up pass reaches it is lifted onto
it as the engine's is. **The engine** reads a door's faces
this way too. It shuts out the doorway and portal batches as the filter does
(`parkan_sim::solid::GROUND_SKIPS_BATCH`), and it matters: 24 level-0 faces in a
batch flagged 8 face up past 80°, the four institutes' portal quads on `i09`
(normal z 0.46).

### A shot opens a door

Status: *read*, and *seen*.

**The hit's opener** (`Control.dll:0x1000ebc0`, `ILifeSystem` slot 8, *read*)
runs before the hit's kind is looked at
([26-damage](../../26-damage/evidence/hits.md#a-hit-from-the-round-to-the-node)):

1. **The object hit must be a building.** Its agent kind (`+0x50`) must be 3
   (`0x1000ebf7`), and it must have a device list (`+0x38`).
2. **The hit must name a node.** It needs an object (`+0xc`), a node that is
   not a shield sector's −2, and a batch (`+0x14`) that is not −1
   (`0x1000ec01`–`0x1000ec11`).
3. **It looks for a door on that node.** It walks the components from the last
   to the first (`0x1000ec13`–`0x1000ec54`). For each of class 12 it asks
   property `0x200` and stops at the first whose answer is the hit's node.
   **Property `0x200` is the component's node** (*read*). The walk goes through
   the control system's own `IDeviceManager`, which the system asks itself for
   (interface `0x204`) into its `+0x38` as it loads (`Control.dll:0x10007972`):
   slot 3 is the component count (`0x10008830`), slot 8 a component's class
   word (`0x1002c390`), and slot 6 (`0x1002bb40`) the component query by index
   and id, whose case for `0x200` (`0x1002bc1f`) answers the component's `+4`
   with no class test. That `+4` is the `.ctl` record's own node, copied by the
   shared parser ([13-control](../../13-control/evidence.md#the-component-record)). The
   weighing asks the same query the same way and takes the answer for a node
   index: `0x200`, then `0x100` for the mass, which it adds to the node record
   at control `+0x55c` + 44 × the answer (`0x1000fbf5`–`0x1000fc31`,
   [Load](speed.md#load)). So every door component's node, which is
   the node its channel plays on 56 of 56 in `fortif.rlb` (*measured*), is what a
   hit is matched against. (The controller's actions 1 and 2, `IAnimation` slot
   8 with modes `0x200` and `0x201`, are another thing,
   [13-control](../../13-control/evidence.md#the-section-5-record).)
4. **It opens that door** through `IBuilding` slot 14 (`0x1000ec7e` →
   `Terrain.dll:0x1005b5d0`). Slot 10 turns the component into its door, and
   `0x1005b480` runs. A door that is shut (state 0) or closing (2) has its item
   switched on and becomes opening (3). An opening or open door is left as it
   is.

The hit then does its damage like any other.

*Derived* from those steps:
- **Nothing else is asked.** No clan, no hold, no lock: a shot opens any
  building's door, whoever fires. Nothing holds a door a shot opened, so it
  closes 5 s after it has opened unless a child near it holds it
  ([above](#how-a-door-opens-and-shuts)).
- **Any hit that names a node** opens a door: a direct hit, and a blast's,
  which carries the struck face's node. A blast's hit reaches every building
  in range with the same node number, and only the number is compared. A
  nearby building with a door on that node index would open too; this is not
  seen.
- **From any range, and so often first.** The hit's opener has no reach; the
  proximity opener waits for a child of the building within its radius plus the
  capsule's of the door part. A door shot from outside that reach starts to
  open the moment it is hit, as early as the round can get to it. The recording
  shows it happen at both of Mission 03's doors (at the end of this section).
- **Only the node is compared, not the face.** A round's face query excludes triangle flags
  4 and `0x20` and batches flagged 8 and `0x200`
  ([26-damage](../../26-damage/evidence/hits.md#the-query-record-and-what-a-round-excludes)),
  so any door face that carries none of them is struck, and its node opens its door,
  whatever its triangle flags.
- **Enough of them take the door.** Its node has hit points of its own, 3,500 to 100,000 in its
  `.ndp`, and a hit's damage goes on after it has opened the door. A door whose node is gone
  stays as it stood, hidden, and every hall-way link through it is open from then on ([A leg
  inside a building](driving.md#a-leg-inside-a-building-and-its-doors)).

**No door is locked in play** (*read*, as a search). `IBuilding` slot 6
(`0x1005b2f0`) locks a door: bit 1 of its `+0x58` and a value at `+0x60`, where
a value of 0 opens it at once. It is the only code that sets that bit. It has
no direct caller. Within 0x80 bytes after each of the 25 `IBuilding` queries
(interface `0x17`) in the install's DLLs and executable, no call goes through slot 6.
So the proximity opener's lock test (`0x1005a1ca`) never passes a door over.
That opener tests no clan either (`0x10059f40`): a neutral building's door
opens for a hero on its floor as the hero's own does.

**Mission 03's Small Bunker**, `fr_l_bunker` (*measured*, in model space):
- **The door.** One door, `i03`, node 9, component 3, with rate 0.25. It opens in
  4 s, and the building sees it open at 3.6 s. Its channel lowers the node
  from z 2.87 to −2.89, the door's own 5.76 m, into the floor.
- **The ramp.** The door (y −2.5 to 0.3) stands at the foot of the building's
  own ramp. The ramp falls from z 3.47 at y −35 to −5.56 at y −3, and lies
  below the landscape under it from about y −18 on. So a walker coming down
  it stands on the bunker's faces, the bunker's child.
- **The reach.** The door's capsule runs across the doorway along x, from
  (4.58, −2.07, −2.83) to (−5.03, −0.16, −2.83), 2.92 wide
  ([above](#how-a-door-opens-and-shuts)). On the ramp at y −6,
  a hero's centre on the doorway's middle line is 4.8 from its segment, inside
  2.01 + 2.92. So walking down should open the door with no shot (*derived*),
  from about y −6 on.

**Mission 03's Small Generator**, `fr_l_gener` (*measured*): **its sliding doors
are two class-12 doors**, one leaf each: `i32`, node 13, component 4, and `i31`,
node 14, component 5, each driving one channel of rate 0.7 on its own node, at
the south doorway; components 6 and 7 (`i21`, `i22`, nodes 10 and 11) are the
north doorway's pair. The leaves' faces carry triangle flags 0 and their one
level-0 batch the word `0x2000`, so a round strikes them, and a hit on node 13 or
14 opens that leaf. Each leaf's capsule is its box's thin side, 0.89 long across
y −28.84 to −29.72 at x −2.38 (radius 4.44) or 2.64 (4.24), z −2.87: on the
ramp's middle line a hero's centre comes within 2.01 + 4.44 of `i32`'s from
about y −35 on.

**Against the recording** (*seen*, 30 fps, and *measured* off its HUD): **at
both doors the shot came first**, and at each the door was already moving while
the hero was still outside its reach.

- **Where the hero is.** The target panel's figure is the distance between the
  two spheres' centres ([35-hud](../../35-hud/evidence/target-panel.md#distance)), and the radar
  draws each contact 60 × d ÷ R from its centre, R the 250 under the disc (the
  range of `tut3_p.dat`'s radar, where Mission 01's hero carries 300), turned by
  the north mark's angle ([35-hud](../../35-hud/evidence/cockpit.md#the-radar)).
  At the generator the two building marks, the generator's grey and the
  warehouse's blue, give fixes 1 to 5 m apart, and the generator's distance
  agrees with the panel's (67.6 against 67 at 109 s, 47.3 against 47 at 110.5 s).
- **The generator.** The hero comes up from the south-south-west heading 60°,
  crosses the row of the south exits at model y −64.2 at about x −8 (109.2 s),
  and turns onto the ramp's middle line, at model (0.0, −49.7) at 110.25 s and
  (1.7, −47.2) at 110.5 s. The beam first strikes ahead at **110.7 s**, the hero
  at about y −45, some 10 m short of the leaves' reach. By **111.4 s** the green
  corridor shows through the opened doorway, when the hero, at 14 m/s, would
  only just have come within reach, and the hero walks through without a stop:
  the panel's distance falls 3 m every 0.2 s to 111.4 s.
- **The bunker.** The panel reads the transport, which stands west of the
  bunker nearly on the ramp's axis, so the figure counts the hero's way down
  the ramp: 193 m at 166.0 s, rising 2 to 3 m every 0.2 s to 226 m at 168.4 s,
  then 226–227 m to 169.0 s, where the hero stands at the sinking door. The
  beam first strikes the door at **166.93 s**, at about 205.5 m, and the gap
  under the door's top edge first shows at **167.23 s**, at about 210.5 m. The
  hero's stop at the door, its centre about y −4.5, is at 226.5 m, so the beam
  struck with the hero some 21 m back up the ramp (y ≈ −26) and the door moved
  with it 16 m back (y ≈ −20), against the reach from about y −6. **The
  approach would have started the door at about 168.1–168.3 s**, 225 m, some
  1 s after it began to lower; the hero reached it at 168.4 s and waited for it
  to sink until about 171 s, where a door started by proximity would have held
  it about a second longer.

So the recording's hero opened both doors by shooting them, about 0.7 s (the
generator) and 1 s (the bunker) sooner than walking up to them would have. The
walk alone gets through both as well (*measured* on openparkan's engine, which
opens a door either way,
[below](#the-ways-into-mission-03s-small-generator-and-small-bunker)).

**For an engine**: when a hit on a building names a node, open the first door on
that node as proximity would, with no hold. Gate neither opener by clan. The
round has to reach the door first: the black doorway quad stands a step in front
of every door that has one, and a round passes it as a mover does
([The doorways are portal quads](#the-doorways-are-portal-quads)).

### A runner between two sliding leaves

Status: *read*, and *measured* on openparkan's engine. The player who knows the original says the same of it: a door can
pin a machine against a wall or a ceiling, and never throws one.

A generator's two doorways each have two leaves that slide apart, nodes 13 and 14 to the south and 10 and
11 to the north. A hero who runs at them as they open is **held in front of them until the gap lets him in**, and
goes through.

**What holds him is the leaves' fronts** (*read*, `AniMesh.dll:0x1000d56b`–`0x1000d581`). Quads flagged 8 stand
in the doorway before them ([The doorways are portal quads](#the-doorways-are-portal-quads)), and the push-out never
gathers those ([the push-out](collision.md#how-the-push-is-worked-out)), so they hide nothing. *Measured*, from 1.5 in
front of each face of a shut door: such a quad stands between on **all 56** doors of the 20 controllers that have one, on 8 of
a leaf's 20 faces for most. An engine that gathers the quads takes the front off every shut door in the game, and only
the centre's segment stops a machine there.

**Without the fronts the leaves' edges throw him.** He sinks in between, where the two edges push almost straight against
each other: (0.08, −0.77, −0.63) by one and (−0.14, 0.76, 0.63) by the other in one such tick. The sum takes the second
direction's part square to the push so far and lengthens it until the second depth is met, (p − s) ÷ sin θ for two directions θ
off opposite. So at 4° two depths of 0.8 and 0.5 come to 21 m, along the doorway or up, and the clamp of 4*r* leaves 6.4.

| W held at C05 M01's generator, 48 starts | thrown over 1.5 m in a tick | on the roof |
|---|---:|---:|
| the quads gathered, as openparkan had it until 2026-12-31 | 45 | 2 |
| the quads left out, as read | **0** | **0** |

At *The Field Base*'s the longest tick of six such runs is 0.28 m, which is the run itself.

**An open leaf** (*read*). Only a face flagged `0x10` asks the building whether its door is open, and a generator's
leaves carry triangle flags 0, so by the code they push still from where they have slid to. openparkan lets every open leaf by.
*Measured*: the 48 walks end alike either way.

## The ground inside a building

Status: *read* in part, and *measured*.

**The landscape is gone from under a building** (*derived*). Placing it deletes every
landscape face inside or across its `.bas` outer contour, and stitches in new faces only
outside the inner one
([03-terrain](../../03-terrain/evidence/building-sites.md#placing-a-building-cuts-the-landscape)).
So inside the building the walk-face query ([Finding the
ground](ground.md#finding-the-ground)) meets only the building's level-0 faces. Its down
pass takes the nearest walkable face under the body's centre, and its up pass one less than
r₂ above it. A unit can go down to the Large Factory's pod floor at −12.4, although Tut_2's
ground under the building lies only 0.08 below its base. An engine that keeps the landscape
draws sand through the floor, and can hold a walker up on ground that is not there.

### What a building's faces push, and whom

**What the collision query lets through** (*read*). The pair's face query
(`Control.dll:0x1001daf0`) builds its filter from the mover's collision flags
(`+0x10`, `0x1001db1e`):
- It excludes batches flagged `8` always, and `0x200` unless the mover's flags
  carry 4 (`0x1001db25`–`0x1001db48`, into the filter's `+0x14`).
- For the segment, it excludes triangles flagged 4 (`0x1001dbad`).
- For the push-out, it excludes triangles flagged 4, and flagged **2** unless
  the mover's flags carry 8 (`0x1001db2b`, `0x1001dbce`–`0x1001dbd1`, into a
  third filter's `+0x1c`, passed at `0x1001dfdb`).
- The push-out is handed the segment's filter as well, and gathers by it: what that leaves
  out hides nothing either ([the push-out](collision.md#how-the-push-is-worked-out)).

`AniMesh.dll`'s push-out tests each gathered face against the filter: its
batch word at `+0x40` against required and excluded masks `+0x10`/`+0x14`, and
its triangle word at `+0x44` against `+0x18`/`+0x1c` (`0x1000dbd7`–`0x1000dc19`).
A face whose triangle word carries **`0x10`** goes on to the door test
(`0x1000dbba`, `0x1000dc5b`–`0x1000dd46`): the building's `IsDoorOpen` for the
face's node, and the face is dropped while it is open.

*Measured*: triangle flag `0x10` is the **door face**. On 17 of the 20 meshes
that carry it, the flagged triangles lie exactly on the controller's class-12
door nodes. On two institutes they lie on all their door nodes but one. On the
generator they lie on other nodes than its doors.

**What a gathered face carries** (*read*). The push-out copies each gathered
face into a 72-byte record (18 words, `AniMesh.dll:0x1000d75d`):
- its batch word `+0x40` is the first word of what the face source's slot 3
  returns (`0x1000d71f`, stored at `0x1000d724`);
- its triangle word `+0x44` is the first word of the triangle record that the
  source's slot 5 returns for (2, 3) (`0x1000d668`, stored at `0x1000d738`).

No instruction in `AniMesh.dll` writes 8, `0x200` or `0x2000` into a `+0x40`,
because nothing needs to: the word is the batch record's own first dword.

The pair's query builds its filter with a constructor of six words
(`Control.dll:0x10013f60`). Its first word is the OR of five of the mask
globals at `0x1003c1ac` (2, 4, 8, `0x10`, `0x400`): `0x41e` (`0x1001db14`).
What that word selects is not read.

**The batch word is the file's** (*read*, and *measured*). The gathered face's
batch word is the first word of what the face source's slot 3 returns
(`AniMesh.dll:0x1000d71f`), and that slot, interface `0x18`'s
(`0x100134d0`), looks the batch record up in the node's mesh — stream 13, 20
bytes a record — and copies its **first dword** into its answer's first word
(`0x10013534`–`0x10013538`). The ray walker keeps the same dword for its own
batch masks (`0x100081ca`,
[26-damage](../../26-damage/evidence/hits.md#the-query-record-and-what-a-round-excludes)).
So bits 8 and `0x200` are the
file's, and so is the 2 that makes a hider hide both ways (`0x1000d865`).
Across the install's **15153** batches: **8 is on 633**, every one a
`DEFAULT`, `PORTAL_001` or `PORTAL_004` batch of `fortif.rlb` — 567 of its 594
`DEFAULT` batches and all 66 `PORTAL_*` ones, the 27 others lying in
lower levels of detail and damage variants, none at level 0 of the intact
variant — and **`0x200` is on none**. Each of the 633 also names a node in
its record's `+6` halfword, where the other 14520 hold `0xFFFF`
([A building is drawn cell by cell](rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)).

**Who sets a mover's collision flags** (*read*, and *measured*). The flags the query reads
(collision object `+0x30`) are written by the object's slot 5 (`Control.dll:0x1001f670`): 2
from the word's `0x20000`, 4 from its `0x4000000`, and **8 unless the word carries 4**. Its
only callers in the install are the two control dispatchers, at the end of message 4 with a
non-zero argument (`0x10007bd0`, `0x100319c5`), passing the current state's flag word
(`+0x104`, the state's `+0x04` copied to `+0x100`), to the object the control keeps as
interface `0x28` (asked for at its attach, `0x10007966`) — the id the agent's build asks its
new collision object for (`AniMesh.dll:0x10003389`). A sweep of the sixteen modules for
calls through `+0x14` that push no argument and load `edx` finds these two and no other
whose receiver is a control's interface `0x28`. *Measured* over the install's **206**
controllers with states: **none mixes** states with and without bit 4. **99 carry it in
every state** — the 15 chassis of `bases.rlb` that do not fly, the hero's `r_h_02` among
them with 105 of 105; three animals; the 80 trees and stones of `static.rlb`; and one of
`system.rlb` — and so lack 8; **107 carry it in none**: the nine flying chassis (`r_t_02`,
`r_l_02`, `_05`, `_06`, `_07`, `r_m_02`, `r_b_02`, `_07`, `_08`), the animals `a_a_l2` and
`a_a_l3`, the 30 buildings and 66 rounds, and so carry 8. `0x20000` is on no state;
`0x4000000` on 31, all rounds, which pass batches flagged `0x200` (none is).

### How a machine takes the push of a floor

**How the machine takes a building's push** (*read*, `Control.dll:0x1000c990`). With state
bit 4:
- The push is taken whole when the machine's parent answers 3 in slot 11 (a
  building) and the push's z is 0 or less (`0x1000ca08`, against the 0.0 at
  `0x1003b18c`).
- Otherwise its z is dropped, and x and y are scaled by |P| ÷ |P_xy|, at most
  4.0 (`0x1000ca8b`). A push with no x or y part moves nothing.

So a ceiling's push, downward, is taken whole. A flat floor's push, straight up,
moves nothing, and a sloped floor's becomes a push down the slope.

**The floors do not push a walker: flag 2 is the exemption** (*read*,
[How the push is worked out](collision.md#how-the-push-is-worked-out)). The push-out's
filter drops triangles flagged 2 unless the mover's collision flags carry 8.
Every floor on the way to the pod carries 2, so none of them pushes a mover
without 8. The walls, the stairs' 64° side pieces and the portal quads carry no
2, and they still push.

Without that rule the ramps would push the hero back (*derived*). The sphere pushed out
is the hero's node sphere, not the wider one of his agent
([How the push is worked out](collision.md#how-the-push-is-worked-out)): r 1.59. Its centre stands
h = 1.39 above the lowest foot (*measured* over the states of `r_h_02.ctl`, each posed at its
end: 1.39 to 1.41 in 85 of the 105, the lowest 0.90). A floor at slope θ lies h cos θ from the
centre, less than r, so it is always in reach. Its push has depth p = r − h cos θ, a
horizontal part p sin θ, and after the rule the lesser of p and 4 p sin θ:

| floor on the way | depth p | horizontal part | pushed down the slope |
|---|---:|---:|---:|
| flat | 0.20 | 0 | 0 |
| 5°, the pod room | 0.20 | 0.02 | 0.07 |
| 8°, the side ramp | 0.21 | 0.03 | 0.12 |
| 21°, `i13`'s ramp | 0.29 | 0.10 | 0.29 |
| 28°, onto the pod | 0.36 | 0.17 | 0.36 |
| 30°, the stairs | 0.38 | 0.19 | 0.38 |

Such a push would land each time the pass runs, and shove the hero down every
ramp, and back against every one on the way out. The recording shows the hero
walk in at about 12 m/s and run out again from 160.5 s to the side door at 164.8. So the hero's
collision flags lack 8 (*derived*), and the code agrees (*read*): every state of
the hero's controller carries bit 4, and a walker's flags take 8 only from a
state that lacks it ([above](#what-a-buildings-faces-push-and-whom)). A flyer's
states all lack it, so a building's floors push a flyer. Triangle flag 2 marks
exactly the walk-through floors
([07-objects](../../07-objects/evidence/meshes.md#stream-7-is-the-per-face-record)).

### Slopes and steps inside

**The slope brake reads a building's normals, and not its floors** (*read*). The mode-2
brake tests the body's ground normal `+0x194` (`0x100156c6`), whose only writers are the
body's constructor and the lift (`0x10015e47`), which averages the normals of whatever faces
the sphere and the flag-1 contacts stood on, a building's or the landscape's ([Holding the
body](ground.md#holding-the-body-on-the-ground)). But it acts only while the body's `+0x1aa`
is set, and the ground contact clears that on a face whose class carries 2: on a building, a
triangle flagged 2 ([Ground and slope](ground.md#ground-and-slope)). Every floor on the way
to the pod carries 2, the 30° stairs among them (all 191 samples,
[below](#the-way-to-the-pod)), so **a hero climbing out is not braked**, where a hillside as
steep would hold it to 2 (cos 30° − cos 0.6) ÷ (1 − cos 0.6) = 0.47 of its speed
(*derived*). Mission 04's teleport chamber is the same: every face the hero stands on from
the landing to the field carries triangle flag 2, up faces tilted as much as 33° (*measured*
on openparkan's engine, which walks it on the read rule), and the hero is on the field and
the mission won 6.0 s after the landing, where the recording's takes 4.6 s
([27-ownership](../../27-ownership/evidence.md#the-main-teleport)). So the
brake on a building's normals agrees with the recordings' heroes, who climb a building's
stairs and ramps at a walk: the stairs and ramps are floors. The recording's hero leaves the
Large Factory's screen at 158.2 s (*seen* 2026-12-30): he turns about on the pod to 160.3, runs at full
speed from 160.5, and stands before the side door's leaf from 164.8 to 167.0, his panel reading 0 to 2, while it
sinks; at 167.4 he is at full speed again, and outside. Coming in he had fired at the door and it held him
for a second and a half, 95.0 to 96.5. The engine's hero waits 2.3 s there.

**Steps and lift** (*read*,
[Finding the ground](ground.md#finding-the-ground) and
[Holding the body on the ground](ground.md#holding-the-body-on-the-ground)).
- A contact takes the nearest walkable face below it, or one less than r₂ above
  the centre.
- The lift is the largest rise over the flag-1 contacts, whatever its height.
- No step limit is read.

On the way to the Large Factory's pod ([below](#the-way-to-the-pod)) the floor never
rises more than 0.30 between half-metre samples, so neither limit comes into play.

### A flyer over a building's floors

**A level floor only touches the flyer over it** (*derived* from the two reads, and
*measured* 2026-10-01). A flyer's flags carry 8, so the floors push it, and whole. But the
sphere the pair pushes out is the node sphere, held to 7.5 on a robot ([Who takes
part](collision.md#who-takes-part)), and the ground contact holds a flyer's centre — the
same node sphere's centre — the agent sphere's radius, held to 7.5 under 20, over the face
under it ([Holding the body](ground.md#holding-the-body-on-the-ground)). On **140** of the
148 unit models the missions place the first radius is no larger than the second, so the
floor a flyer rests on or is made on lies at or under the foot of its pair sphere. The eight
others are six towers on `R_B_06` and the dummy `l_targ`, which do not fly, and the medusa,
6.50 on a contact of 6.25. Mission 02's L-2f, made 5 m over the Large Factory's hall floor,
is lifted by its own contact to 9.30 over it and takes no push from it; pushed out as its
12.26 m agent sphere it left the hall through the roof, 38 m up, in its first frame
(*measured* on openparkan's engine, the floors kept in both runs).

**A flyer's way down is the hall way's, as a walker's is** (*read*, *measured* and
*seen*, 2026-12-15). A place on a building goes to `TrajectoryInBuilding`
(`Behavior.dll:0x1003fde0`) for a walker and a flyer alike, and takes its point from
the vertex itself (`0x1003fe6a`), at the vertex's own height
([A leg inside a building](driving.md#a-leg-inside-a-building-and-its-doors)).
So a flyer sent to a pod under a floor goes where the hall way's links go: in at an
exit, through the doorways and down the stairs and the ramps, and no floor stands
across its way. Only the links themselves differ, the four flyer's links into the
Large Factory from exits 68 and 69
([The hall-way gates](routes.md#the-hall-way-gates-in-the-shipped-buildings)),
and the search picks among the ways as it does for a walker
([How a walk joins a hall way](driving.md#how-a-walk-joins-a-hall-way)).

*Measured* on openparkan's engine, the floors pushing the helicopter as its flags
are read, on Mission 04, sent on Search and capture from the HQ's command view: it
hovers over exit 67's approach, 15 over the ground, at 67 s, and is counted at the
exit at 71.8 s, at the vertex's 54.8. It then counts itself at 66, 65 (74.8 s), 58
past the side door (78.4 s, the door opening), 59, 37 and 36 down the stairs (82.4 s),
6, 7, 25 and 35 down the ramp (86.9 s), 28, and the pod 31 at 88.9 s; the factory is
taken at 92.5 s. With no floor pushing it, it takes the same vertices at the same
times. The recording's helicopter goes in by exit 67 at 152 s, is 9.5 m from vertex 58
at 156 s, and takes the factory at 175.5 s: 23.5 s, against the engine's 25.2 from the
approach ([31-packages](../../31-packages/evidence/tasks.md#against-the-recording)).

What a floor still does to a flyer is push it out along its normal, taken whole: with the
floors kept, the helicopter put at rest halfway down the 30° stairs is moved 0.75 m across
the ground in its first quarter second, where the contact alone lifts it straight up
(*measured* on openparkan's engine).

**The engine keeps the floors as read** (2026-12-15). A flyer's push-out takes them, its flags
carrying 8; a walker's does not. Every mover's segment, the push's first step, keeps them
(`0x1001dbad`), and so does the wall test a walk asks before it sets off, which is the same segment:
a centre that would cross a floor against its normal is stopped, walker or flyer. The 185 install
tests of the missions' buildings, pods, flyers, boarding and walkers on ramps pass with it.

### The doorways are portal quads

**The doorways are portal quads** (*measured*, *read*, and *seen*). `fr_b_plant`
carries 87 triangles of the material `DEFAULT`, all with triangle flags 0. 80
are at level 0, and 70 of those are on interior nodes. 8 of the 10 on outer
nodes have a coincident twin on an interior node, facing the other way. At the
entrance they are triangles 118 and 119 on node 1 (`o01`) and triangle 2294 on
node 2 (`i06`), all at y 89.3 across x −11…11, z 0…15.4. That is the whole
doorway, a step outside the door `i05`, with a third quad at y 87.4 on the hall
`i01` a step behind it.
- `DEFAULT` is `Material.lib`'s flags-4 material: blend mode 4, a black diffuse,
  the ambient alpha the device sees at 1, and the texture `DEFAULT.0`, 16 × 16,
  black and opaque. `World3D.dll` also falls back to it for a material it cannot
  find (`0x10004354`). `PORTAL_001` and `PORTAL_004` wear `PG23.0` and a bright
  green ambient.
- **How each is drawn is its batch word's** ([A building is drawn cell by
  cell](rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)). One carrying `0x40`
  is never seen: 170 `DEFAULT` quads. A `DEFAULT` doorway without it, 397, is unseen within
  75 of the camera and fades to black by 95, and beyond that the room behind it is not drawn
  at all. The 66 `PORTAL_001` and `PORTAL_004` quads are **signs**, green pictograms that
  fade in from 4 to 36.
- *Seen*: Mission 03's Small Bunker carries a `DEFAULT` quad on its outer node
  `o01` at y −3.4…−1.5, in front of its door `i03` at y −2.5…0.3, and the hero
  comes down the ramp from −y. In the recording at 164.4–166.6 s that door is
  plainly in view, dark with hazard stripes along its foot, and the lit interior
  shows through the windows beside it. That quad's word is `0x148`, never seen.
- The Large Factory's entrance still reads black from outside at 88–93 s because
  the hall behind it is unlit, not because the quad covers it: its quads on
  `o01` are `0x148` too.
- It does not stop a walker either (*read*, and *measured*): every level-0
  doorway and portal batch carries 8 in its batch word, which the query
  excludes for every mover ([above](#what-a-buildings-faces-push-and-whom)).
  **A round passes it too**: the round's query builds its filter the same way
  (`Control.dll:0x1001d9fa`), and with the quad solid a shot at the Large
  Factory's entrance strikes node 1, `o01`, a metre in front of the door, so no
  shot could ever open a door that has a doorway quad (*measured* on
  openparkan's engine).

**Portal quads stand between the rooms** (*measured*). The passages between
the interior's rooms hold pairs of see-through quads with triangle flags 0, like
the doorways. They are `Material.lib` flags-4 materials: `DEFAULT`,
`PORTAL_001` and `PORTAL_004`.
- On the way, four `PORTAL_001` triangles on `i13` cross the ramp's foot at
  y −34.1, before the pod room.
- Across `fortif.rlb`'s level-0 faces, the see-through faces with no flag are
  `DEFAULT` 1240, `PORTAL_001` 140, `PORTAL_004` 112 and the `NE_S…` family 121.
  What the `NE_S…` ones are was not looked at.
- Every see-through face's flags lie within 0, 2, 4 and 32.

## The way to the pod

Status: *measured*, and *seen*.

**The hero goes in by the west side door.** The hall way's shortest way from
the west exit runs through the side door `i21` (node 16) and down to the pod.
Its vertices stand about 1.4 above the floor, and the floor under each is the
walkable level-0 face nearest that height.
- *Model* is model space, z up from the placement.
- *World* is Tut_2's, from the placement (392.42, 788.73, 151.75) turned by
  −0.0246 rad.
- *Along* is the distance along the links.

| vertex | node | model (x, y, z) | floor under it | world (x, y, z) | along |
|---|---|---|---|---|---:|
| 67, the exit | `o03` | (−55.08, −0.04, 2.30) | none: the landscape | (337.36, 790.04, 154.05) | 0 |
| 66 | `o03` | (−39.66, −0.04, 2.30) | none: the landscape | (352.77, 789.66, 154.05) | 15.4 |
| 65 | `o03` | (−28.68, −0.04, 2.96) | 0.70, 8° | (363.75, 789.39, 154.71) | 26.4 |
| 58 | `i10` | (−22.56, −0.04, 2.96) | 0.96, flat | (369.87, 789.24, 154.71) | 32.5 |
| 59 | `i10` | (−22.20, 4.40, 2.96) | 0.96, flat | (370.33, 793.67, 154.71) | 37.0 |
| 37 | `i12` | (−16.86, 4.56, 2.90) | 0.71, 30° | (375.68, 793.70, 154.65) | 42.3 |
| 36 | `i12` | (−6.18, 4.56, −3.58) | −5.52, 30° | (386.35, 793.44, 148.17) | 54.8 |
| 6 | `i13` | (0.00, 4.26, −3.58) | −5.76, flat | (392.52, 792.99, 148.17) | 61.0 |
| 7 | `i13` | (0.00, −4.80, −3.58) | −5.76, flat | (392.30, 783.93, 148.17) | 70.1 |
| 25 | `i13` | (0.02, −10.26, −3.58) | −5.76, flat | (392.19, 778.47, 148.17) | 75.5 |
| 35 | `i13` | (0.02, −32.88, −12.04) | −13.85, 21° | (391.63, 755.86, 139.71) | 99.7 |
| 28 | `i15` | (0.02, −39.24, −12.04) | −14.02, 5° | (391.47, 749.50, 139.71) | 106.0 |
| 31, the pod | `i15` | (0.02, −48.66, −11.02) | −12.40, flat | (391.24, 740.08, 140.73) | 115.5 |

Between the vertices, on half-metre samples:
1. **66 → 58.** A floor at 0 and an 8° ramp up to 0.70 on the outer shell
   `o03`. Then the side door `i21` at x −26 and the cross corridor `i10` at 0.96.
   The doorway's `DEFAULT` quads stand at x −26.9 on `o03` and −25.0 on `i20`.
2. **59 → 36.** The stairs `i12`. Their collision faces are a smooth 30° ramp,
   with 64° side pieces, down to −5.52.
3. **6 → 25.** The corridor `i13` at −5.76.
4. **25 → 35.** A 21° ramp, 24 m long, down to −13.85.
5. **35 → 28.** The pod room `i15`, at 5°, between −13.85 and −14.32.
6. **28 → 31.** A 28° rise of 1.6 onto the pod's floor at −12.4, over the pod
   `i16`/`i17`.

All 191 samples lie on faces flagged 2, and the slopes are 0, 5, 8, 21, 28 and
30°. The floor runs from −14.32 to 0.96 and never changes by more than 0.30
between neighbouring samples. So the way has no step, only ramps.

*Seen*, against the recording:

| time | where the hero is |
|---|---|
| 94.5 s | the dark doorway |
| 96.5 s | the cross corridor's green lamps |
| 98.0 s | `i13`'s arches |
| 99.0 s | `i13`'s ramp, sloping down |
| 100.5 s | the pod room |
| by 102 s | on the pod |

*Derived*: 89 m from the door to the pod in about 7.5 s is 12 m/s on average,
with the door's opening on the way. The recording draws the interior lavender
and white where openparkan's engine draws it red; that is not looked at here.

*Measured on openparkan's engine*, the hero walking the table's waypoints:
- It waits 2.3 s at the side door for the door to open.
- With `DEFAULT` passed and no walkable face pushing, it walks down the stairs and
  the ramp and stops at `PORTAL_001`.
- Passing `PORTAL_*` too, it reaches the pod, and the capture fires 4.4 s after
  it arrives.
- With the rule as read (faces flagged 2 and 4 pass, the rest push), and `DEFAULT` and
  `PORTAL_*` passing, it walks the whole way, the stairs' side pieces included. It takes 7.8
  s from vertex 65, before the door, to the pod (each vertex counted within 2.5), against
  the recording's 7.5 s.

### For an engine: the ground, the walls and the way in

**For an engine**, walking into a building:

1. Cut the landscape under every building
   ([03-terrain](../../03-terrain/evidence/building-sites.md#for-an-engine)): inside the outer ring the
   building's faces are the only ground and the only thing drawn.
2. Find the ground inside by the walk-face query over the building's level-0
   faces (normal z above cos 80°): the nearest below the centre, or one less
   than r₂ above it. Lift the body onto it.
3. Collide against the building's faces, the one stood on included, except:
   - triangles flagged 4;
   - door faces (flag `0x10`) while their door is open;
   - faces whose batch's flags dword carries 8: the `DEFAULT`, `PORTAL_001` and
     `PORTAL_004` quads, and only they.
4. In the push-out, drop faces flagged 2 unless the mover's collision flags
   carry 8: a walker's, every one of whose states carries bit 4, never do, and
   a flyer's do. The floors and ramps are then climbed by the lift alone. The
   stairs' 64° side pieces carry no 2 and still push, and the hero still walks
   the stairs (*measured* on openparkan's engine). A floor does not throw a
   flyer made on it — the pair's sphere only touches it — and a flyer goes down
   to a pod by the hall way, so no floor bars its way
   ([above](#a-flyer-over-a-buildings-floors)).
   openparkan does the same.
5. Take the push as the machine does: with state bit 4, whole when the parent
   is a building and z ≤ 0; otherwise flattened, lengthened to |P| and at
   most ×4.
6. Brake a mode-2 climber by the averaged normal only while the face its
   sphere holds is not flagged 2 ([Ground and slope](ground.md#ground-and-slope)):
   the floors, stairs and ramps never brake it.
7. The way to the Large Factory's pod is the hall way's, over the links the unit may cross:
   for a walker, from the west exit alone, vertices 67, 66, 65, 58, 59, 37, 36, 6, 7, 25,
   35, 28 and 31, in the world as the table above gives them; a flyer may come in at 68 or
   69 as well. The side door opens as the walker nears it (step 2 of [For an engine: a unit
   in a building, each frame](#for-an-engine-a-unit-in-a-building-each-frame)), and takes
   2.5 s to open at rate 0.4.
8. Draw the portal quads by their batch word's fade, the open ones (`0x40`) never, and the
   building cell by cell through them: the `DEFAULT`, `PORTAL_001` and `PORTAL_004` faces
   are the openings between its cells, and a drawn open one would hide the door a step
   behind it and the next room beyond it ([A building is drawn cell by
   cell](rooms.md#a-building-is-drawn-cell-by-cell-through-its-portals)).
9. Pass them with a round as well as with a mover, by the same batch word, so
   a shot reaches the door behind the doorway
   ([A shot opens a door](#a-shot-opens-a-door)).

## The pod and its canopy

Status: *measured*, and *read*.

The faces flagged `0x20` are a bridge's cap
([The cap where two halves meet](ground.md#the-cap-where-two-halves-meet)) and
glass. Of the 260 level-0 faces that carry the bit alone, 26 are the energy
bridge's and **234 are `B_COMP_3G`**, in
two-sided batches whose word is `0x102`. They are a control pod's canopy: on 18
of the 21 buildings with a pod they are on the node its **first computer**'s
first entry plays, and on the three factories on the node its second entry plays,
the one before the first's.

### A pod's canopy and a mover too tall for it

- **A pod waits with its canopy up** (*measured*, *read*, and *seen*). The item plays the
  node between its channel's two frames, and from its first step the channel is at 0: the
  filing's word 2 holds the progress at 0 and the update still sends every channel that 0
  (`Control.dll:0x10020a87`– `0x10020b93`), and a channel flagged 2 plays 1 − v
  (`0x10009950`). Taken through the entry that plays the canopy, on **19 of the 21** pods
  the mesh's own rest pose has the canopy **down** on the pod's floor, which is where the
  item's open end puts it, and the shut end hangs it up: by 5.52 to 5.88 m on eighteen and
  by 8.68 on `fr_l_angar` (`openparkan verify`). `fr_l_gener` rests up and comes down 5.76
  as it opens; `fr_m_mtp`, the main teleport, rests and waits with its ring under its pad's
  floor, its top 0.09 m below it, and raises it 8.76 as it opens. The three factories' first
  entry plays a node beside the canopy whose lowest point does not move. So "opening" for
  whoever stands in the zone ([27-ownership](../../27-ownership/evidence.md#capture)) lowers
  the canopy over them everywhere but at the main teleport, where it rises round them, and
  no pod waits ringed by it. What the red is that closes round the view as the hero steps
  onto a pad in the Light Tower ("Let's Play - Parkan: Iron Strategy, Part 4",
  21:45.1–21:46.4) is not the canopy and not that tower's pod
  ([below](#the-red-on-a-dock-is-not-the-canopy)).
- **Read, the canopy is a wall to a mover**, like the bridge's cap, from its
  front. Standing inside it a mover is behind every face. Coming to it, the hero
  passes under: the pair's sphere, C01 M03's hero standing level on the engine
  (*measured* 2026-12-18), is 1.59 about a centre 1.39 up, and tops out at 2.98.
- **A small wheeled warrior's tops out at 3.56** (*measured* the same day):
  `24swele1.dat`, sent to take C02 M04's plateau tower, has its pair's sphere 2.46
  about a centre 1.10 m up, standing level. On that tower, a Light Tower, the way down passes
  beside the hanging canopy, and that way was not measured with these spheres.

**What more the read and the meshes say** (2026-12-15):
- **The canopy is a ring of walls facing out** (*measured*). All 234 faces stand
  upright, their normals level to within 1e-4, and every one faces away from its
  ring's centre; none faces up or down. On 18 meshes it is a ring of 12 faces, on
  `fr_l_angar`, `fr_l_gener` and `fr_m_mtp` of 6, 5.5 to 8.7 m tall and open above
  and below. So a mover inside the ring is behind all of it, and one outside meets
  the side that faces it.
- **Its two-sided batch does not make it push from behind** (*read*). The
  push-out's gather builds each face's plane from its stream-7 normal and first
  corner and hands `0x1000e900` that plane, the triangle and the sphere
  (`AniMesh.dll:0x1000e0c0`–`0x1000e185`); nothing between the node visit and that
  test reads the batch word, whose 2 only the hider test asks (`0x1000d865`). The
  filter's batch masks exclude 8 and `0x200` (`Control.dll:0x1001db25`), so `0x102`
  passes.
- **Nothing in the push-out leaves it out while it waits** (*read*). The node visit
  passes over a node only for its runtime flag 1, *hidden* (`0x1000dfe9`), which a
  node's last stage and a building's action 1 while it goes up set
  ([26-damage](../../26-damage/evidence/hits.md#what-a-hidden-node-is-left-out-of)); the
  pair's filters carry 0 in both node words
  ([The cap where two halves meet](ground.md#the-cap-where-two-halves-meet)).
- **It waits with its lower edge at the first face over the pad, or just under it**
  (*measured*, the canopy's node at its channel's first frame, against every node's faces at
  rest over the pod's hall-way vertex). On 15 of the pods that hang it up, that edge stands
  5.48 to 5.80 m over the pad's floor, and the first face over the pad is within 0.05 m of
  it on ten — 5.77 over the stores, bunkers, mines and `fr_b_tower`, 8.62 on `fr_l_angar` —
  and 0.48 to 0.52 m above it on the four institutes and `fr_m_tower`, the plateau's Light
  Tower (5.62 against 6.11). Over all 21 (*measured* 2026-12-20), each canopy at the frame
  its own entry plays at 0, against the highest floor (flagged 2) under its ring's centre:
  the lower edge stands **5.48 to 5.80 m** over it on 19, the Small Mine's at 5.78 and the
  three factories' at 5.76 to 5.79 among them, 8.67 on the hangar, and the main teleport's
  under its floor.
- **The Small Mine's waits up like the rest** (*measured* 2026-12-20). `fr_l_mine`'s
  first computer plays its canopy's node over frames 0 to 1, and its keys stand the
  canopy on the floor at frame 0 and 5.8 m up from frame 1 on; but the channel
  carries flag 2, so the item's 0 plays frame 1 and its 1 frame 0, the order
  `fr_b_mine` and `fr_m_mine` reach over frames 1 to 3.

### What lowers the canopy

Status: *read*.

**What lowers the canopy is the pod's own tick, for what already stands in its zone** (*read*
2026-12-18). Computer 0's record, `0x6c` bytes at the building's `+0x68`, keeps a state at its
`+0x50` that `CBuilding::SendMsg` (`Terrain.dll:0x10057550`) steps:

- **0, waiting.** For each object standing on the building it asks the zone
  (`0x10057795` → `0x10059d80`), keeps the one in it at `+0xb0`, and switches the computer's item
  on through the building's item manager, its `+0x3c`, slot 6 with 1 (`0x100577bf`–`0x100577df`),
  state 2;
- **2, opening**, until the item's state word reads 0: then 1, and the capture callback if the
  same object is still in the zone, else slot 4 below (`0x1005795d`–`0x10057a9c`);
- **1, open**, while that object stays in the zone; when it leaves, slot 4 (`0x10057865`–
  `0x100578a0`);
- **3, closing**, until the item's state reads 0, then **4**, and 5,000 ms later 0 again
  (`0x10057aa1`–`0x10057af7`).

The building's start switches each door and computer off, slot 6 with 2 (`0x1005854f`,
`0x100585be`), and `IBuilding` slot 4 (`0x1005b270`) switches computer i off and sets 3.
Those, the door opener's (`0x1005b4ce`, a door at the building's `+0x5c`, with 1), the door
tick's close (`0x1005768e`, with 2) and `0x100577df` are all the calls on the item manager
in `CBuilding`'s code: of the 17 calls through `+0x18` in the `0x8000` bytes up to
`0x1005e000` the rest are the constructor's file reads, two forwards to the agent at
`+0x30`, the basement's, the render's through the joint mesh at `+0x38`, the face query's
and the construction sphere's. The zone test reads the object's sphere centre alone, no size
([27-ownership](../../27-ownership/evidence.md#capture)). So the canopy comes down only
round an object already inside its zone, and nothing lowers it, or raises it further, for
one outside: a unit too tall for the hanging canopy meets it as it waits.

### Which units are too tall for it

Status: *measured* and *seen*.

**No unit the AI may send is too tall for it** (*measured* 2026-12-18). The capture order is
refused above size class 2 (`Behavior.dll:0x100301a9`). Every tiny and small robot the 29
missions place on the ground, **27** models, flyers, animals and heroes left out, stands a second
into its mission with its pair's sphere topping out **2.56 to 4.07 m** over the ground, under
the 5.48 m the lowest waiting canopy hangs at
(`every_tiny_and_small_robot_on_the_ground_passes_under_a_waiting_canopy`). Of the medium ground
models measured the same way 27 of 34 top out above 5.48 m (5.35 to 6.58), and of the large all
31 (6.32 and more). So a unit too tall reaches a pod's zone only driven by the player, or by a
way in that runs beside the hanging canopy, or flying.

**The training and *Tricky Tellus* recordings** (*seen*, as a sweep, 2026-12-18). The System
line was read once a second with OCR over all seven, 3,302 frames of their lower right. *Building
is captured* stands at 107 s of training mission 2, the hero's Large Factory; at 202 s and 392 s
of *Tricky Tellus* mission 2, the hero on foot in a Small Bunker and a Small Factory; and at
273–290, 636–653, 719, 777 and 805–817 s of mission 3, *Unstable Equilibrium*. The first of
those was looked at, 200 to 274 s every 4 s: the player is on the command screen with the clan's
SWW and SFW Warriors on *Search and capture*, and at 274 s the SWW-2 is *escaping*, as a unit is
once it has taken a building. An SWW-X Warrior on `R_L_03`, `tut3_p2.dat`, tops out at 3.53 m on
the engine, so that is a small unit under the canopy and settles nothing; the later ones were
not looked at. None of the seven missions places a mine: the four training missions' buildings
are bridges, generators, factories, a hangar, a bunker, a warehouse, an institute and a main
teleport, and C01's three are bridges, generators, bunkers, factories and a main teleport, where
the same scan of the missions finds `smine01.dat` on C02 M03, C03 M02, C04 M02 and `Single.01`.
Part 2 of the let's play plays *Unstable Equilibrium* too and was not swept.

### What the canopy does to one that is

Status: *read*, *derived* and *measured*.

**What the push-out does with a mover taller than the canopy's lower edge** (*derived*
2026-12-20 from [the push-out as read](collision.md#how-the-push-is-worked-out), every step
of it read). A mover's sphere meets the waiting canopy only in the pair's third step: its
segment runs at the sphere's centre, which on every ground model stands under the 5.48 m
edge, so the face query of the first step crosses no canopy face, and the second takes only
batches flagged 8, which `0x102` is not. The push-out gathers a canopy face where its plane
lies in front of the centre by h, 0 to r (`AniMesh.dll:0x1000e93b`, `0x1000e94d`), and, the
centre's projection lying under the face, takes the nearest point the first edge it lies
beyond gives (`0x1000e9a7`, `0x1000eb70`): for a face standing on its lower edge, the foot
on that edge, s under it, at D = √(s² + h²), which must be within r. The face then pushes
the sphere along the line from that point to its centre by r − D: **out by (r − D) h ÷ D and
down by (r − D) s ÷ D**. So the outward share is greatest part way in and falls to nothing
as the centre comes under the face's plane, where the face, behind it from then on, stops
pushing at all; and the downward share is the ground's to answer. Each frame's push is taken
at the end of that frame's move, so a mover is held at the canopy only where the outward
share it meets exceeds its step, and a sphere that reaches far over the edge is held where
one that barely does slips under: with r 2.5 and the centre 2 m under the edge the outward
share tops out at about 0.13 m, a step at 4 m/s at 30 frames a second. A building has no
contact record, so the mover takes the whole push.

**What the mover does with the push down: takes it, and its contact lifts it back** (*read*
2026-12-20). The push lands in the machine's slot 23 on message `0x1b`
(`Control.dll:0x1000c990`, [Where it falls in a
frame](collision.md#where-it-falls-in-a-frame)). In a state with bit `0x4`, which every
walker's and every wheeled and tracked chassis's state carries, it asks the machine's object
for its parent (slot 3) and the parent's kind (slot 11, `0x1000c9eb`–`0x1000ca08`): where
that is 3, a building, and the push's z is 0 or under (`0x1000ca0d`–`0x1000ca1c`, against
the 0.0 at `0x1003b18c`), it jumps to the whole push (`0x1000ca3b`–`0x1000ca3e`, to
`0x1000cae2`) and adds all three of its parts to the body's three matrices
(`0x1000cae6`–`0x1000cb62`); else it drops z and scales x and y by |P| ÷ |P_xy|, at most 4
(`0x1000ca44`–`0x1000cad8`). A mover at a pod's canopy stands on the pod room's floor, a
face of the building, so it is the building's child ([Finding the
ground](ground.md#finding-the-ground), step 7), and the canopy's push points down: it is
taken whole, out and down. The frame's ground contact runs after it ([Holding the
body](ground.md#holding-the-body-on-the-ground)): a contact that holds the floor walks from
it, finds the floor where it was, and the lift, the largest rise over the flag-1 contacts,
stands the body back up by what the push took it down, in the frame the push lands in — as
it does a medium walker under C02 M03's warehouse ceiling
([above](#a-low-ceiling-and-a-walker-on-the-floor-under-it)). So the step neither drops the
downward share nor clamps it: it keeps it, and the contact undoes it. What moves the mover
is the outward share alone, and it is held where that share meets the frame's step. Off a
building, on open ground, the same push would be flattened and the downward share turned
outward, by up to four times the outward part; no pod's canopy stands over open ground.

**So a medium or large unit driven at a waiting canopy slides under it, unless the room's
ceiling has it first** (*derived* 2026-12-20 from the read, and *measured* on openparkan's
engine). The canopy holds a mover where the outward share it meets reaches the frame's step, and
that share is set by how far the sphere reaches over the lower edge. The ring hangs at the room's
first face over the pad or half a metre under it
([above](#a-pods-canopy-and-a-mover-too-tall-for-it)), so a sphere that reaches more than
0.05 m over its edge on ten pods, or 0.52 m on the other five measured, reaches the ceiling beside
it as well, a face the pair takes as it takes any other. *Derived*, the outward
share of a sphere of 4.38 whose centre is 4.16 under the edge — C02 M04's own medium tracked
warbot, `24mtrk1`, at the plateau Light Tower's 5.62 m ring — tops out at 0.026 m a frame, 1.6
m/s at 60 frames a second, and one of 7.5 reaching 0.5 m over at about 0.07, 4 m/s. Over the 66
medium and large ground models the missions place (35 and 31, each standing level a second into
its mission on the engine), the share against a ring at 5.48 m peaks at 0.003 to 0.33 m a frame on
the 27 medium ones that reach over it, and against one at 5.80 m at 0.001 to 0.20 on 16; the large
ones' peaks run to 4.8, but all 31 stand 6.32 m and more, over the first face over the pad of
every pod room measured but the hangar's, 8.62, under which three stand (6.32 to 7.85) without
reaching its ring at 8.67.
- *Measured*, `24mtrk1` set down on the plateau tower's pod-room floor 10 m out on its open
  side and driven at the pod: its sphere reaches 1.56 m over the ring's edge as it comes to
  the ring; the canopy's push on its sphere, taken there from the tower's own faces, is the
  read's to the millimetre, out 0.026 and down 0.141; at its 18.1 m/s, 0.30 m a frame, it
  slides under and reaches the pod
  (`c02_m04s_medium_tracked_warbot_driven_at_a_light_towers_pod_slides_under_its_waiting_canopy`).
- *Measured*, a unit taller than the room does not reach the canopy. C02 M04's medium walker,
  `24mwlke1`, 4.07 about a centre 2.49, topping out 6.56, set down on the same room's floor, is
  carried up out of it, ending 18.6 m over the pad; driven the small wheeled design's way into
  C02 M03's Large Factory it is held at the foot of the ramp down into the pod room, 15.8 m from
  the pod, and set down in that room at the pad's rim, 8.2 m from it, with the canopy let
  through or not. What the ceiling and the rim do to it is not followed here.

No recording looked at shows a unit too tall for the canopy at a pod, and none is needed to see
what the read gives: the waiting canopy keeps out only a mover that crawls under its edge, slower
than its outward share a frame.

**The engine does as read** (2026-12-20). A face flagged `0x20` is a wall to every mover's
pair whatever its batch, the 234 canopy faces and the energy bridge's cap alike
(`parkan_sim::solid`). The machine takes a downward push whole on a building's floor and its
contact lifts it back. And a face the building's walk strikes from behind, which it does in
a two-sided batch, stops nothing: the pair sets the mover back only where its move runs
against the struck face's normal, (end − start) · n under 0
(`Control.dll:0x1001dd42`–`0x1001dd78`). *The control*: without that test Mission 04's
helicopter, having taken the Research Center at its pod, stands inside the lowered ring for
the whole of its escape, stopped at the glass from behind every frame; with it, it leaves in
15 s
(`squad::a_click_on_the_research_centre_sends_the_helicopter_to_take_it_alone_then_it_escapes`).

### A bunker destroyed under its command view

**What left C04 Mission 02's bunker view was the monster's raid, not the floors a flyer
keeps** ([above](#a-flyer-over-a-buildings-floors)) (*read*, and *measured* on openparkan's
engine, 2026-12-15). With a flyer keeping the floors the view was left at 138.3 s because
the bunker under it was destroyed. `c4m2e1`'s `Problems0` sends the clan's monster,
`42_mons`, logical id 15, once its timer `dTime0` of 60 s is up, by (1467, 1309) and (1528,
855) and onto `CLASS_BUILDING|1`, the player's bunker (nodes 8–28), and `C04M02_I01` warns
of it: *"the machine might be very dangerous"*. Its `bp_b_02` bombs, 120,000 across 45 m,
take 76,839 off the bunker's node 0 of 60,000 at the first that lands; the bunker becomes
nobody's, and the frame's end rolls a bunker's command view back once its building is
destroyed (`iron3d.dll:0x1005ece0`–`0x1005ed37`,
[39-boarding](../../39-boarding/evidence.md#what-the-frame-rolls-back)). A hero left on the
pod is killed in that tick with the pod room's floor `i12`, node 4, which copies the hull's
stage, as every unit hung at a node whose stage changes is (`Control.dll:0x100118ac` →
`0x10011af0`, [26-damage](../../26-damage/evidence/life.md#hit-points)), and the
mission fails; one who walks off the bunker first lives. So **the game leaves the view there
too**, whenever the raid brings the bunker down. The floors moved only the time of it. With
the flyers keeping them the monster's flight over the buildings on its way differs a little:
its bombs land at 138.3 s, against 141.2 s with the floors let by, and the small flyer takes
the research centre at 131.8 s against 131.2. The raid has a test of its own
(`c04_m02s_monster_brings_the_bunker_down_and_its_command_view_with_it`: the view lost at
139.4 s with the hero idle on the pod; the recording's bunker falls at about 156, and since
2026-12-24 the engine's monster is held on its way as the game's is ([A driven machine's
step](driving.md#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep))).

### The red on a dock is not the canopy

Status: *seen* and *read*.

**Part 4's red is the hero's own cockpit, lit red on the tower's dock** (*seen* and *read*
2026-12-20, the 4K recording at 60 frames a second, 21:45.0 to 21:53.0 and 25:57.0 to 26:03.0).
- **It is the cockpit shell.** Every first-person frame carries the hero's fifth slots at
  the foot of the view
  ([07-objects](../../07-objects/evidence/meshes.md#the-fifth-slot-is-what-the-units-own-view-draws)), a
  dashboard whose top edge stands at about 750 of the game view's 1080 rows, with a block at
  the lower left (x 330 to 480). Grey-blue at 21:45.0 (the band over it (83, 71, 76)) and
  again at 21:52.25, it is the same shape in red between: the red's top edge is the
  dashboard's, the lower left block is red, and under the HUD's rings the shell's own panels
  show darker red. A band of it reads red over 200 at every frame from 21:46.3 to 21:49.8,
  and (250–253, 70–75, 60–63) at every tenth of a second from 21:46.7 to 21:49.9, and the
  red moves in the view as the shell does when the hero turns and walks. So what looks like
  red closing round the view is the shell turning red, and its top edge under the eye is the
  dashboard's.
- **The pad is the tower's dock, not its pod.** The pod is two rooms on: at 21:51.5 the hero
  walks toward it down the corridor, its hexagon glowing green, and at 26:01–26:03 in the
  second visit he stands on it, the ring of green hanging over it and then the view going
  green as it comes down. That is `B_COMP_3G`: no diffuse, an ambient of (113, 255, 113),
  four cells of `SUN4.0` looped, blended by its alpha (source alpha over its inverse). The
  engine's frame of the hero on the valley tower's pod at one second into C02 M04 is green
  the same way. The orange-floored room the red comes in is `i05`, whose hall-way vertex
  P009, at (2.87, 24.16, −10.73) in the tower's frame, stands over the three `rech_*_i`
  points (2.88, 24.15, −13.09) the load group hangs `f_recharge_r` on, the dock's glow, id
  2001; P011 and P012 lead on to the pod's P013 and P014 in `i08`.
- **The same red comes at the same dock in the second visit**, and at another: the cockpit is
  grey on the dock's floor at 25:59.75 and bright red half a second on, the hero walking through
  to the corridor; and in
  "Part 6" (-yNnsqudMzw) the hero's cockpit on the Small Bunker's dock goes red, (140, 27, 38)
  over *The Convoy*'s red scene colour with flashes to (229–238, 55–81, 54–81) at 28:26.4,
  28:27.9 and 28:29.1–28:29.4.
- **Not a canopy, a shield, a panel or a warning.** The canopy is green. The tower's shield
  effect, `f_shield_r`, has no light and draws its domes in the world. The row of indicators
  under the radar is the same before, through and after the red: repair, infrared and camouflage
  grey, the figure and the palm lit; and the figure beside it is the speed, 50 → 22 → 0 at
  21:47.25, 7 at 21:49.75 as he turns, 50 by 21:51.5.
- **What can light it there** (*read*). A light reaches the shell as it reaches any of the
  hero's batches, from the list the shade gathers for the hero's mesh
  ([11-effects](../../11-effects/evidence/lights.md#which-lights-reach-what)),
  and a light flagged `0x80000000` only when the object drawn is its manager's own
  (`Terrain.dll:0x10047a52`–`0x10047a62`): every building lamp, kind 6, lights its building
  alone. Of the tower's load-group effects the one red light that is not kept to its owner
  is `f_recharge_r`'s, kind 7: (3, 0.6, 0.6), a range of 0 to 5 times the frame's first
  axis, `rech_d_i`'s 5.56, so to 27.8 m, falling off as x + x². Its lamps, `f_smalllight_r`
  on `Sign_Bound1` and `Sign_Bound2`, are kind 6 and stand outside on `o01`. **Owner-only is
  the object itself, not its children** (*read* 2026-12-20). The mesh's draw hands the shade
  its own interface (`AniMesh.dll:0x10014dbe`–`0x10014dd0`). The gather asks that object
  alone for its light manager (`QueryInterface` `0xe`,
  `Terrain.dll:0x100472f9`–`0x10047317`), passes over a registered manager whose lights are
  all owner-only unless the object registered with it is the one drawn
  (`0x10047619`–`0x10047631`), and keeps an owner-only light only on the same test
  (`0x10047a52`–`0x10047a62`): pointer against pointer, and no parent or child is asked for
  anywhere in the walk. So a hero standing in the tower, its child, takes none of the
  tower's lamps, and openparkan matches an owner-only light to its owner's instances alone
  (`parkan_render::frame::PointLight::owner`). Nor is any lamp of the tower red near the
  dock: the two red ones stand outside, 24.6 and 27.3 m from the dock's points, and reach 7
  m. The hero's own are `hero_helm_light`, warm (1, 0.8, 0.5) over 0.15 to 0.35 m, and the
  guns' flashes, whose `hero_redlaser` (3, 0.2, 0.2) burns only while the laser's barrel
  plays.
- **What lights it is the dock's room** (*read* 2026-12-23): the building's own lamps, which
  its mesh carries as area lights for whoever stands in it ([A building's rooms light
  whoever stands in them](rooms.md#a-buildings-rooms-light-whoever-stands-in-them)).
- **It is not the dock's glow**, the only red an effect's light lets reach the hero in
  that room. The red is seen on the dock and in the corridor from it, grey again as the
  hero comes to the pod room (21:52.25). But by the read the dock serves only units of the
  building's clan or an ally's (`Behavior.dll:0x100192ff`–`0x10019320`), and the valley tower is
  the Enemy's, allied to the Neutral clan alone where the hero is the player's, its frame in the
  world drawn red, hostile, at 21:50.75 and 26:00.25; and the glow is a 3 s ping-pong whose range
  falls to nothing each sweep, where the red holds steady for 3.2 s and Part 6's dock flashes.
- **And the dock's glow was not running** (*seen* in the sound tracks' spectra). It strikes
  `f_recharge.wav` each sweep, a 2.3 s buzz of pulses 0.23 s apart over a line near 200 Hz. In
  "Part 6" it fills the track over the hero on the bunker's dock, 28:26.2 to 28:31.0, the control;
  in Part 4 the stretch from 21:47.6 to 21:49.6, the hero standing on the tower's dock with the
  shell red and no one speaking, holds nothing of it, only a faint tone near 4.9 kHz that runs
  before and after. In the original a dock lights whoever stands on it,
  steadily, with its glow at rest and its building neutral.

## The ways into Mission 03's Small Generator and Small Bunker

Status: *measured*, and *seen*.

*The Field Base* sends the hero into two buildings for their pods: the Small
Generator (`gener01.dat`, `fr_l_gener`) and the Small Bunker (`sbunk01.dat`,
`fr_l_bunker`). **Both ways in are their hall ways' shortest ways from an exit
(flag 1) to the pod (flag `0x40`)**, as the Large Factory's is, and each is
walkable on the rules of [the ground inside](#the-ground-inside-a-building) with
nothing more. The columns are those of [the Large Factory's table](#the-way-to-the-pod);
*world* is Tut_3's, from the placements (651.79, 1051.17, 92.51) turned
by −0.0631 rad and (1260.93, 813.89, 80.35) turned by −1.6016 rad.

### The Small Generator's south way

**The Small Generator** is two mirrored halves: 57 vertices, 56 links, the pod vertex 16. Of
its eleven exits, five reach the pod: 46 and 49 to the north (`o06`, both also ground
places, `0x10000000`), and 51, 53 and 54 to the south (`o07`), 112.5 to 119.7 along. The
three south exits stand in a row across the ramp's mouth at model y −64.24, 54 at x −13.07,
51 at 0 and 53 at 13.07, and all three join the way at 55. **The recording's hero takes the
south way** (*measured* off the radar, [A shot opens a door](#a-shot-opens-a-door)): it
comes from the south-south-west, past the warehouse, crosses the exits' row between 54 and
51, about 5 m from 54 and 8 m from 51, and turns down the ramp on its middle line. The way:

| vertex | node | model (x, y, z) | floor under it | world (x, y, z) | along |
|---|---|---|---|---|---:|
| 51, the exit | `o07` | (0.00, −64.24, 2.72) | none: the landscape | (647.73, 987.06, 95.23) | 0 |
| 55 | `o07` | (0.00, −55.93, 2.72) | none: the landscape | (648.26, 995.35, 95.23) | 8.3 |
| 52 | `o07` | (0.00, −51.32, 2.95) | −0.30, 14° | (648.55, 999.96, 95.46) | 12.9 |
| 56 | `o07` | (0.00, −32.20, −2.21) | −5.14, 14° | (649.76, 1019.04, 90.30) | 32.7 |
| 35 | `i12` | (0.00, −26.50, −3.51) | −6.27, 13° | (650.12, 1024.73, 89.01) | 38.6 |
| 30 | `i12` | (0.00, −15.99, −5.82) | −7.68, flat | (650.78, 1035.22, 86.69) | 49.3 |
| 33 | `i12` | (8.67, −13.79, −5.14) | −7.68, flat | (659.57, 1036.86, 87.37) | 58.3 |
| 32 | `i12` | (13.30, −17.60, −5.85) | −8.17, 9° | (663.95, 1032.77, 86.66) | 64.4 |
| 15 | `i04` | (18.21, −20.11, −6.15) | −8.88, 5° | (668.69, 1029.95, 86.36) | 69.9 |
| 8 | `i04` | (23.54, −19.59, −7.27) | −9.58, 17° | (674.04, 1030.13, 85.24) | 75.3 |
| 7 | `i04` | (27.72, −14.65, −7.80) | −10.55, 6° | (678.53, 1034.81, 84.71) | 81.8 |
| 9 | `i04` | (27.72, −8.01, −7.80) | −10.56, flat | (678.95, 1041.43, 84.71) | 88.5 |
| 6 | `i04` | (20.88, 0.00, −8.20) | −11.97, 10° | (672.62, 1049.86, 84.31) | 99.0 |
| 17 | `i05` | (13.50, 0.00, −10.24) | −12.48, flat | (665.26, 1050.32, 82.27) | 106.7 |
| 16, the pod | `i05` | (7.68, 0.00, −10.12) | −12.48, flat | (659.45, 1050.69, 82.39) | 112.5 |

Along it, on half-metre samples:
1. **51 → 52.** No face of the building under the first 12 m: the way starts
   on the landscape, crosses the inner ring between 55 (between the rings) and
   52 (inside), and the building's floor starts under it at model y −52.3, at
   −0.04.
2. **52 → 56.** A 14° ramp down, 19 m long. Half-way to 35 it passes the
   entrance's `DEFAULT` quads (`o07`, `i30`, `i12`) and the sliding door `i32`
   (node 13, rate 0.7, sliding 5.18 across), the west one of the doorway's two
   leaves: its faces carry triangle flags 0, not the door face's `0x10`, and its
   lower edge gives the only two samples off a floor, a 51° face at −3.80. Both
   leaves are class-12 doors a shot opens
   ([A shot opens a door](#a-shot-opens-a-door)).
3. **35 → 6.** Corridors and ramps of up to 17°, with `DEFAULT` quads between
   `i12` and `i04`.
4. **6 → 16.** `PORTAL_001` quads between `i04` and the pod room `i05`, and the
   pod's floor at −12.48.

203 of the 205 samples lie on faces flagged 2, from −12.48 to −0.04.

### The Small Bunker's one way

**The Small Bunker** is 44 vertices and 51 links with **one exit, 43, and its
pod, 6**, 149.8 along. The way comes down the sunk ramp
([A shot opens a door](#a-shot-opens-a-door)) and through the
bunker's one door:

| vertex | node | model (x, y, z) | floor under it | world (x, y, z) | along |
|---|---|---|---|---|---:|
| 43, the exit | `o01` | (−13.66, −63.24, 6.06) | none: the landscape | (1198.14, 829.49, 86.40) | 0 |
| 42 | `o01` | (−10.30, −51.88, 6.06) | none: the landscape | (1209.39, 825.78, 86.40) | 11.8 |
| 41, the ramp's top | `o01` | (−7.26, −35.24, 6.82) | 3.47, flat | (1225.93, 822.23, 87.17) | 28.8 |
| 40 | `o01` | (−3.58, −17.80, 4.22) | 0.38, 23° | (1243.24, 818.02, 84.56) | 46.8 |
| 39, before the door | `o01` | (−0.86, −3.88, −3.33) | −5.18, 20° | (1257.07, 814.87, 77.01) | 62.9 |
| 37 | `i02` | (1.06, 6.20, −3.33) | −5.75, flat | (1267.09, 812.64, 77.01) | 73.1 |
| 36 | `i02` | (9.70, 4.60, −3.33) | −6.03, 24° | (1265.22, 804.06, 77.01) | 81.9 |
| 25 | `i09` | (21.70, 2.52, −9.09) | −11.35, 23° | (1262.78, 792.13, 71.26) | 95.4 |
| 27 | `i09` | (27.17, 1.43, −9.09) | −11.48, flat | (1261.52, 786.69, 71.26) | 101.0 |
| 28 | `i09` | (28.16, 5.52, −9.09) | −11.50, 15° | (1265.58, 785.58, 71.26) | 105.2 |
| 23 | `i09` | (29.93, 14.34, −11.17) | −13.91, 15° | (1274.34, 783.54, 69.17) | 114.4 |
| 22 | `i09` | (31.45, 22.95, −11.17) | −13.96, flat | (1282.90, 781.75, 69.17) | 123.1 |
| 8 | `i12` | (16.79, 26.03, −13.00) | −13.74, 5° | (1286.42, 796.31, 67.35) | 138.2 |
| 6, the pod | `i12` | (5.66, 28.16, −10.79) | −12.04, flat | (1288.90, 807.37, 69.55) | 149.8 |

Along it:
1. **43 → 41.** No face of the building under the first 17 m: the way crosses
   the inner ring between 42 (between the rings) and 41 (inside), and the
   building's floor starts under it at model y −45.3, at 3.02, and runs flat at
   3.47 to the ramp's top.
2. **41 → 39.** The ramp, 20 to 23°, down to −5.18.
3. **39 → 37.** The door `i03` (node 9, rate 0.25, lowering 5.76): its faces
   carry `0x10`, and `DEFAULT` quads stand on `o01`, `i01` and `i02` at it.
   The two samples at its threshold have no floor.
4. **37 → 22.** The corridors `i02` and `i09`, ramps of up to 24°, `DEFAULT`
   quads between them.
5. **22 → 6.** `PORTAL_001` quads between `i09` and the pod room `i12`, and a
   see-through `B_COMP_3G` face flagged `0x20` before the pod.

All 258 floored samples lie on faces flagged 2, from −13.96 to 3.70.

**Off the way the ramp's mouth has walls** (*measured*). A walker heading east
along world y 815, 9 m south of the way, meets the building at model
(0.18, −41.94): `o01`'s vertical `B_GEN_08` face (normal −x) and a 32°
`B_RL_06` face stand within 0.4 of (0.18, −41.94, 4.45), where a hero's centre
is at world z 84.8.
They carry no flag 2, so they push. *Measured on openparkan's engine*, a hero
started there at (1212, 815) facing east slides along them and walks round the
building.

### Both ways walked, and the recording

*Measured on openparkan's engine*, the hero walking each table's vertices with W
held from the exit, each vertex counted within 1.2:
- **The Small Generator.** On the building's floor 1.22 s in, on the pod at
  8.15 s, and captured at 9.17 s: 8.0 s from the floor to the capture. Its step
  from the landscape onto the floor lifts it 2.8, from 89.50 to 92.28. The door
  `i32` opens as it comes, and objective 1 completes at the next Mission handler.
- **The Small Bunker.** On the building's floor 1.68 s in, the ramp's top at about
  2.4 s, at the closed door from 4.8 to 7.5 s, on the pod at 13.27 s, and in
  command mode at 16.63 s: 14.2 s from the ramp's top. Its step onto the floor
  lifts it 1.6, from 81.98 to 83.55.

*Seen*, the recording at 2 fps:

| time (s) | the Small Generator |
|---|---|
| 104.0 | walking north between the pillars |
| 108.0 | the grey apron under the hero |
| 109.2 | across the south exits' row, at model x about −8, by the radar |
| 109.5 | down the dark ramp |
| 110.7 | the laser strikes the door ahead (30 fps) |
| 111.4 | the green corridor through the opened doorway (30 fps) |
| 111.5 | through the doorway |
| 112.0–114.0 | the green corridors |
| 116.0 | on the pod |
| 116.5 | *"from: System / Building is captured"* |

| time (s) | the Small Bunker |
|---|---|
| 162.5 | the forecourt's grey under the hero |
| 164.0 | at the exit 43's end of the way, model (−16.8, −67.9) by the radar, the tower ahead |
| 166.0–166.2 | the ramp's top, by the target panel's distance |
| 166.93 | the laser strikes the door (30 fps) |
| 167.23 | the door's top edge starts down (30 fps) |
| 168.4 | at the sinking door, until about 171 |
| 178.2 | command mode ([40-command-mode](../../40-command-mode/evidence.md#against-the-recording)) |

The target panel puts the hero at the ramp's top at about 166.1 s
([A shot opens a door](#a-shot-opens-a-door)).

*Derived*: the generator's apron to its capture takes 8.5 s in the recording
and 8.2 on the engine; the bunker's ramp top to command mode about 12.1 s in the
recording and 14.6 on the engine. The recording's hero shot both doors before
they would have opened for it
([A shot opens a door](#a-shot-opens-a-door)), which saved it
about a second at the bunker's door, where the engine's hero, walking with no
shot, waits 3.25 s.

**For an engine**: walk Mission 03's buildings by their hall ways, as step 7 of
[the ground, the walls and the way in](#for-an-engine-the-ground-the-walls-and-the-way-in)
does the Large Factory's: the Small Generator's from 51 (or 46, 49, 53,
54), the Small Bunker's from 43, in the world as the tables give them. The same
rules let a walker through; a walker off the bunker's way meets the ramp's
walls.
