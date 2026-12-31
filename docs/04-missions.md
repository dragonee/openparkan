# The MISSIONS directory

Each mission is a folder of its own under `MISSIONS`, and one file in it,
`data.tma`, says nearly everything about how the mission begins: which map it is
played on, who takes part, and where every building, robot, tree and stone
stands. The other files are short texts: the objectives, the words of the
briefing, the sky. There are 29 such folders, and every `data.tma` in them reads
to its last byte.

## What a mission sets

- **The map**, one of the game's 33.
- **The clans**, the sides that take part. Each has a name and a kind (player,
  enemy, neutral or animals), a list of who is its ally, the script it is played
  by, its research tree, and how many robots it may have at once, from 2 to 17.
  The game shows that last number as "Available CPUs" ([Clan](#clan)).
- **What stands where.** 864 objects over the 29 missions: buildings, units,
  trees and stones, each with a place and a heading, and the first two with an
  owner. A unit can start inside a building, as twelve of the heroes do
  ([Object](#object)).
- **How each object starts**: its life, its ore, whether it can be hurt, how many
  robots a factory builds for nothing ([Property](#property)).
- **How large the scenery is.** A tree or a stone can be placed from 0.2 to 21
  times its size, and a larger one has more hit points ([The scale](#the-scale)).
- **The areas the script watches.** They are outlines on the ground, and they are
  how a mission notices that the player has walked into a place
  ([34-progression](34-progression/)).
- **The lodes**, the deposits of ore a mine can dig
  ([Mineral lodes](#mineral-lodes)).

To see it for a mission:

```
uv run openparkan missions              # every mission, its map and contents
uv run openparkan mission Single.01     # one mission in detail
uv run openparkan mission CAMPAIGN/CAMPAIGN.02/Mission.03 --list
```

The rest of this page is the reference for the files.

## What the folder holds

```
MISSIONS/
  dispatcher.ini              campaign completion flags
  Single.01/  Single.02/      standalone scenarios
  Multi.01/ … Multi.06/       multiplayer scenarios
  Autodemo.00/                attract-mode demo
  CAMPAIGN/CAMPAIGN.00..05/Mission.01..04/
  SCRIPTS/                    shared behaviour scripts: *.scr *.fml *.trf
```

Each of the 29 mission directories holds:

| File | Format | Contents |
|---|---|---|
| `data.tma` | binary | clans, object placement, routes, mineral lodes — **fully parsed** |
| `mission.cfg` | text | resources, objectives, minimap |
| `descr` | text | one-line description shown in the menu |
| `sky.wea` | text | skybox texture name table |
| `sky.ske` | binary | the [sky's](10-sky/) timetable |
| `Mistips.mis` | markup | the tips on the help screen's *Mission* page |
| `briefing.cfg`, `messages.cfg` | text | campaign missions only |

## data.tma

Binary, little-endian. Strings are length-prefixed: a `uint32` byte count then
that many bytes, no NUL terminator.

```
uint32   version, always 1
uint32   route count
routes   { uint32 id; uint32 point count; float32[3] × count }
uint32   the clan table's version, 6
uint32   clan count
clans    × clan count
uint32   the object record's version, 10    the scale is read from 10 on
uint32   object count
objects  × object count
trailer
```

The words before the clans and before the objects are **versions**, and the
loader branches on them (*read*, `MisLoad.dll`). The clan table (`0x100015b0`)
accepts 1 to 6 and, below 6, builds the alliance matrix from the clan types
instead of reading it. The object reader (`0x10003900`) takes each field only
from the version that introduced it: the clan index from 3, the logical id from
4, the property table from 6, the instance name from 7, the start flag from 8,
the host building and its vertex from 9, and the scale from 10. An older record
gets a scale of 1. Every shipped mission is 10 (*measured*, 29 of 29).

**The routes are polygons, not paths** (*read*). `IMission` slot 8
(`MisLoad.dll:0x10001380`) makes each one the system areal map's *tactical
areal* of its id. A unit's behaviour reports which of them it stands in, and a
script asks with function 32, which is how a campaign mission notices the
player walking into an area. The clan record's zones are handed over in the
same call as the clan's *migration* areals, and they are not the ones a script
tests. See [34-progression](34-progression/evidence/objectives.md#routes-are-tactical-areals).

### Clan

```
string   name                         "Player", "Clan I", "Plr", "Natur"
int32    always -1
float32  base x, base y
uint32   clan type: 0 nature, 1 player, 2 enemy, 3 neutral
string   AI script                    MISSIONS\SCRIPTS\scr_pl_1
uint32   zone count
zones    { uint32 kind; float32[3] centre; float32 inner; float32 outer }
string   research tree                MISSIONS\SCRIPTS\scream.trf
uint32   minds: how many bots the clan may field, 2..17 -- see below
uint32   relation count
relations { string clan name; uint32 relation }
```

**The clan type** is what the clan is, and not its place in the list
([27-ownership](27-ownership/evidence.md#the-clan-word-is-a-type)).

**The minds are how many bots the clan may have at once** (*read*), the game's
"Available CPUs" (`iron3d.dll` string 3067).

- `MisLoad.dll:0x10003ca0` loads the word into the clan record, `iron3d.dll`
  copies it (`0x10038ebd`) and fills the clan SuperAI's mind list with that many
  free slots (`0x10039266`).
- A factory will not start a bot without a free slot ("No Free mind... cannot
  start constructing", `Behavior.dll:0x10029ba0`). A bot under construction holds
  one until its clan's next takt, and a finished bot until it is destroyed or
  captured.
- When the player has none left, no factory works and the factory page is open, the
  game says `VOICE_NO_CPU`.
- Nothing found raises the number during a mission.

See [23-economy](23-economy/evidence/ore.md#the-bot-limit-is-the-clans-mind-count).

*Measured:* it runs 2..17 over the 101 shipped clans, 5 on 53 of them. No clan
is placed with more `UNITS\UNITS` robots than its minds — two sit exactly at
the limit, `CAMPAIGN.00/Mission.01`'s `Trgt` at 5 and
`CAMPAIGN.02/Mission.04`'s `Enemy` at 17 — while counting every owned object
instead, 18 clans exceed it. The two top clans of `Multi.01` to `Multi.04` get
8 each. It is not the clan's type word, zone count or ally count, and equals the
clan count only by the chance of the common value 5.

**The relation table is an alliance matrix**: every clan lists every clan,
with 1 towards itself and its allies and 0 towards its enemies. **Zones** appear
only on campaign missions, with radius pairs like 20/40 and 10/30.

### Object

```
uint32   kind        0 building, 1 unit, 2 vegetation, 3 rock
uint32   always 0x80000002
string   path
uint32   clan index                   v3; the owner's 0-based clan, = ClanID
int32    logical id                   v4; also repeated as the LogicalID property
float32  x, y, z
float32  turns about x, y, z          radians; x and y are 0 throughout
float32  scale x, y, z                v10; uniform throughout, 1 on 646 of 864
string   instance name                v7; empty for scenery
uint32   start flag                   v8; a building's, see below
int32    host building                v9; a logical id, or -1
int32    hall-way vertex              v9; in the host, or -1
uint32   property table word          v6; 1, read and discarded
uint32   property count
properties × count
```

The six floats after the position are one rotation triple
(`MisLoad.dll:0x10003900`), and the placement matrix is built as Rz·Ry·Rx
(`0x10001d80`), so the two zero words are rotation x and y stored as 0.0.

`path` resolves two different ways depending on `kind`. Buildings and units
name a `.dat` definition file under `UNITS/`; vegetation and rock name a
`STAT` member of `objects.rlb`. **All 864 placed objects across all 29
missions resolve** — 463 files on disk, 401 archive members.

### What the object's words do

Status: *read*, and *measured*.

`iron3d.dll:0x100a3ea0` places a mission: it sorts the records by kind, creates
the buildings first and files each under its logical id, then the units, then
the scenery. `MisLoad.dll` hands it each record through `IMission` slot 10
(`0x10001440`).

- **The word after the path is the owning clan.** `iron3d.dll` indexes its clan
  records with it (`0x100a4097`), and it equals `ClanID` on **463 of 463**
  owned objects. Scenery carries leftovers (−1, 0, 3…) that nothing reads.
- **The three turns are one vector.**
  `MisLoad.dll:0x10001d80` builds the placement as Rz(z)·Ry(y)·Rx(x) with the
  position as its translation. The turns about x and y are 0 on all 864.
- **Only scenery is scaled.** Kinds 2 and 3 go to `World3D.dll`'s
  `AddNewObjectToGame` with the scale, which hands it to the model's interface
  0x18 slot 15 (`0x10008428`): `AniMesh.dll:0x10014770` multiplies the model's
  own x, y and z by the three and its bounding radius by the largest. Buildings
  and units go to `ArealMap.dll`'s `CreateObjectFromScheme`, which takes no
  scale. *Measured*: x = y = z on 864 of 864; 134 trees and 82 rocks are not 1,
  and two animals (`tushka.dat`, 1.5 and 1.25) carry a scale nothing applies.
  See [the scale](#the-scale).
- **A unit can start inside a building.** The host word is a building's logical
  id and the vertex word a vertex of that building's hall-way graph
  ([07-objects](07-objects/)); `CreateObjectFromScheme` logs *"Placing
  Robot inside Building … into Vertex"* and takes the vertex's position
  (`ArealMap.dll:0x10015290`). While the vertex is set, `IMission` slot 10 hands
  out a zero position and zero turns (`0x100014b4`). *Measured*: 13 objects set
  the pair, all units, each naming a building placed in the same mission and a
  vertex inside its graph — 12 heroes in their own clan's bunker and one
  walker in another clan's store; the other 851 set both to −1.
- **The start flag is a building's**, and it keeps the building at the height its
  file gives ([below](#the-start-flag-keeps-a-building-at-its-file-height)).
  `iron3d.dll:0x10033cb0` turns it into bit 0 of `CreateObjectFromScheme`'s
  `dwCreateFlag` (bit 2 says a logical id follows), and that bit sets 2 on the
  building through `IBuilding` slot 12 (`Terrain.dll:0x10056cb0`,
  `CBuilding +0xb8`, 1 by default). A unit's and scenery's flag is not passed
  on. *Measured*: it marks **exactly one half of each of the nine bridge
  pairs** — always the half with the later logical id and the angle π further
  on — and 4 other buildings (two mines, a plant, a generator); 6 units and 4
  trees set it to no effect.
- **The property table's leading word** is read into a local and dropped
  (`0x10003ab0`); it is 1 on all 864.

### The start flag keeps a building at its file height

Status: *read*, and *measured*.

The game sets most buildings down on the ground itself: it moves each to the mean
height of the land along its cut outline, whatever height the mission gives. **A
building whose start flag is set is left at the height in the file.** That is what
the flag is for: a bridge half, which must meet its twin in the middle over a
gorge, and four buildings of Campaign 2 Mission 03, its two mines, its factory
and its generator.

*Measured*, over the 167 placed buildings, with the engine's own cut contour:

- **150 of the 154 without the flag** stand on their mean to a centimetre, the
  other 4 within 0.14, and all 154 do over the landscape as the buildings before
  them have cut it
  ([03-terrain](03-terrain/evidence/building-sites.md#a-building-is-set-down-on-the-mean-of-its-contour));
- **12 of the 13 with it** stand off it, by 0.2 to 5.2, and the 13th, Tut_1's
  flagged bridge half, is 0.004 off
  ([engine test](../engine/crates/parkan-world/tests/install/scene.rs)).

**The flag becomes the building's object state.** `IBuilding`'s vtable is
`Terrain.dll:0x1009b52c`, 22 slots. Slot 12 (`0x10056cb0`, 2 arguments) writes the
interface's `+0xac` and slot 13 (`0x10056cd0`, 1 argument) reads it back. The
interface sits at `CBuilding +0xc`, so `+0xac` is `CBuilding +0xb8`. Every `+0xb8`
memory operand in `Terrain.dll`, mapped to its enclosing function and named by the
assertion string that function carries, gives five `CBuilding` sites and no more:

| site | function | what it does |
|---|---|---|
| `0x100569b4` | `CBuilding::CBuilding()` | writes **1** |
| `0x10056cb9` | slot 12 | writes its argument; the mission's flag makes it 2 |
| `0x10056cd6` | slot 13 | reads it |
| `0x10057868`, `0x1005797e` | `CBuilding::SendMsg()` | each `cmp [this+0xb8], 0`, which a placed building never is |
| `0x10058993` | `CBuilding::SetObjectState()` | writes it from the **last** element of the object's state array, asserting that element's type code is 4 |

`SetObjectState` names the field.

**The landscape insertion is what reads it.** `CLandscape::PlaceBuilding`'s
insertion (`0x1000e430`) asks the building for `0x17` at `0x1000e5fc` and keeps
the answer in a stack slot, `[ebp-0x7ec]`. It calls slot 13 through that slot
twice, and acts only on an answer of 1:

- at `0x10011147`, straight after the mean height of the cut outer contour is
  taken (stored at `0x10011132`), a 1 lays each inner ring's corners at that mean
  (`0x1001115d`–`0x100113b1`), and anything else at their own heights
  (`0x100113c0`);
- at `0x100147cc`, a 1 takes the difference between the base and that mean
  off the building matrix's z (`0x100147d4`–`0x100147e0`) before the matrix
  goes to the building's control and object.

The flag reaches the field through `ArealMap.dll:0x10015a0d`, which tests
`dwCreateFlag` bit 0, asks for `0x17` and calls slot 12 with the literal `2`. The
console's `bcreate` makes a building with the flag clear and a height of its own,
and it is set down like the rest
([15-behaviour](15-behaviour/evidence/functions.md#what-the-consoles-create-bcreate-and-death-do)).

### The rotation's sense

The turn about z turns the object about the map's up axis, and the bridges settle
which way. A bridge is placed as **two halves back to back**: nine pairs
across seven missions, each pair's angles exactly π apart to four decimals —
`+0.0370` and `+3.1786` on Tut_1, `-0.0789` and `+3.0627` on KM_4. Their
roadways have to meet.

Taking the angle as it stands joins the two ends to within a unit on **all
nine pairs** — to 0.00 on eight of them. Negating it joins **none**, and
leaves gaps of 4.9 to 282.8 units. So a renderer that maps game
`(x, y, z)` to a Y-up `(x, z, -y)` applies the angle unchanged about its
Y: the axis swap carries the sense across as it is.

Nothing else in the shipped data tests it. Buildings and units placed at an
arbitrary heading simply face somewhere, and a wrong sense looks like a design
decision. Two objects that must interlock are the only witness.

The loader says the same (*read*): the placement matrix's turn about z is
`[[cos, −sin], [sin, cos]]` over x and y (`MisLoad.dll:0x10001d80`), a positive
angle taking +x towards +y.

### The scale

A placed tree or stone can be larger or smaller than its model. The three scale
floats are **always equal**. **218 of 864** placements carry a
value other than 1, from 0.2 to 21 — shrunk as well as enlarged:

- 134 of 303 vegetation, 0.3 to 11;
- 82 of 98 rock, 0.2 to 21;
- two units, the `tushka` animals on CAMPAIGN.02/Mission.03, at 1.5 and 1.25.

No building is scaled. Mission 01 has 17 scaled placements: `s_tree_04` at 2, 2.5 and 3, and six
stones at 8 to 20.

**Only vegetation and rock are drawn at their scale.** MisLoad reads the scale
from record version 10 on (`MisLoad.dll:0x100039bf`). The placement matrix it
hands out is rotation and translation alone (`0x10001d80`), and the scale
travels beside the matrix (`GetObject`, `0x10001440`, out +0x44).

iron3d gives vegetation and rock to World3D's `AddNewObjectToGame` with the
scale in a parameter block (`iron3d.dll:0x100a4334`). A scale other than
(1, 1, 1) goes to the object's mesh interface `SetScale`
(`World3D.dll:0x100083f4`, `AniMesh.dll:0x10014770`). Units and buildings are
built from their `.dat` with the matrix alone (`iron3d.dll:0x10033cdb`), so
the two animals' scale is never applied.

One reader passes the scale over: a query for the ground under a point takes a
tree's or a stone's faces at the model's own size
([24-motion](24-motion/evidence/ground.md#finding-the-ground)). A flyer's walk
points and a lightning strike ask it.

`SetScale` scales **the object**, not only its drawing:

- every node's matrices are recomposed with the scale;
- the pose walk multiplies each node's translation column by it (`0x10008c8f`
  on the root, `0x10008f8a` on the rest), though the root's is then cleared
  (`0x10008d88`, [07-objects](07-objects/evidence/meshes.md#how-the-engine-plays-it));
- both bounding boxes, the bounding sphere and the cylinder are scaled;
- the node area and volume getters scale by two and three of the factors.

The mesh hit test works in each node's frame
([26-damage](26-damage/)), so a round meets the scaled tree.

Measured against the terrain, taking the lowest level-0 vertex after poses:

| | placements | more than 0.25 above the ground |
|---|---|---|
| scaled trees, at their scale | 134 | **2** |
| the same, at scale 1 | 134 | 63 |
| scaled stones, at their scale | 82 | **2** |
| the same, at scale 1 | 82 | 44 |
| unscaled trees (control) | 169 | 10 |
| unscaled stones (control) | 16 | 2 |

Drawn at scale 1, nearly half the scaled scenery would hang in the air. At its
scale it is dug in, like the control.

**A scaled tree is also tougher** — *read*, and *measured*. Vegetation and rock
do carry node life: their `STAT` records name a `.ndp` and a `.ctl` (81 of 81),
`iron3d.dll` gives them to `AddNewObjectToGame` as **type 10**
(`0x100a4331`), and the agent loader hands every agent, whatever its tag, a
control system and its `ILifeSystem` (`AniMesh.dll:0x100032e7`, `0x1000330d`).
The control system re-reads its mesh's scale on every tick and rescales every
node's life and maximum by **the three factors multiplied**
(`Control.dll:0x10007ac6` → `0x10009ee0`), so a tree at scale 3 has 27 times
its table's hit points and Mission 02's `s_stone_10` at 21 holds 4,630,500,000.
See [26-damage](26-damage/evidence/life.md#vegetation-and-rock-carry-node-life).

**Nothing calls `SetScale` on a unit while the game runs** (*read*). Its four
callers are `World3D.dll`'s object adders, and the only scale any of their callers
hands them is scenery's
([10-sky](10-sky/evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).

### Property

```
uint32   type        0 float32, 1 int32
uint32   value       the per-instance value
uint32   minimum
uint32   maximum     -1 on an int means none
string   name
```

The two words after the value are **its bounds**. Across every property
instance in the shipped missions but one family, the value sits between them,
and the bounds say what the property is:

| property | bounds |
|---|---|
| `Invulnerability`, `Life state`, `MaxSpeedPercent` | `0..1` |
| `FreeBotNum`, `FreeTechnoNum` | `0..INT_MAX` |
| the construction and research times | `2..1000` |
| `MaximumOre` | `0..1e6` |
| `ClanID` | a maximum of `-1`, meaning none |
| `LogicalID`, `Type`, `ChargeRadius` | both the value itself, which locks it |
| `CurrentOre` | a maximum that is **the same object's `MaximumOre`**, on all 463 |

`CurrentOre` is the family that breaks the rule. Its maximum is the one bound that
moves with the object, and its minimum was never initialised: denormal floats like
`6.45e-39` wherever it is not zero. The two routines that answer the bounds say the same:
`Behavior.dll:0x1000b720` gives the least of each property and `0x1000b7f0` the most, and for
`CurrentOre` the first writes nothing at all (`0x1000b7c1`).

**The game never tests a value against its bounds** (*read*). They are the editor's.

So the bounds are constant for a property name on all but four names: `LogicalID`
and `Type` are locked to each instance's own value, `CurrentOre`'s tracks
`MaximumOre`, and `NOT USED` has two pairs.

Each object carries its own property *names*, so the gameplay data model comes
straight out of the mission file: `Invulnerability`, `Life state`, `LogicalID`,
`ClanID`, `Type`, `MaxSpeedPercent`, `MaximumOre`, `CurrentOre`,
`ChargeRadius`, `FreeBotNum`, `FreeTechnoNum`, `FreeConstructionTime`,
`FreeResearchTime`, and six slots literally named `NOT USED`. Twenty-one objects, 18 of them
scenery, carry an older list with an `Energy state` as well.

**`ClanID` is a 0-based index into the clan list**, and not the clan's
[type word](27-ownership/evidence.md#the-clan-word-is-a-type). All 463 owned
objects have a ClanID in range, and on skirmish and multiplayer maps 123 of 125
objects sit nearest the base of the clan they are assigned to.

### What each property does

Status: *read*, *seen*, and *measured* over the 463 buildings and units.

**A building and a unit are given theirs once they are made, and scenery never is.**
`iron3d.dll` hands the new object to `IMission` slot 14 (`0x100a41d0` for a building,
`0x100a45a0` for a unit; `MisLoad.dll:0x10001580` → `0x100040b0`). That asks the object for its
own list, interface 7, takes the mission's value for every name the two lists share, and sets
each property of the object's by its number. So a name the object does not know is passed over,
as `Energy state` is, and one the mission lacks keeps the object's own value.

The object's list is two, one after the other: its control system's eight, whose names are
in `Control.dll`'s string table (`0x1000b280`), and its behaviour's eleven
(`Behavior.dll:0x1000b110`).

| property | what setting it does | what the missions set |
|---|---|---|
| `Invulnerability` | nothing hurts the object any more: property 162 (`Control.dll:0x1000b39c`) | 1 on one, a Small Research Center of `Multi.01` |
| `Life state` | the life put at that share of the whole, property `0x31` (`0x1000b382`). What is lost comes off the last node first (`0x10010d87`) | 1 on all but two: 0.988 on one of the player's two `21swlk1` in *The Iron Monster*, 0.965 on his builder in *The Lost Key* |
| `NOT USED`, six | nothing; asked for, each is 0 | 0 |
| `LogicalID`, `ClanID` | nothing in the game. Both are set only while the behaviour's flag 4 is on, the mission editor's (`Behavior.dll:0x1000b4ae`, `0x1000b4e1`); the game takes the two from the object record's own words | the same as those words |
| `Type`, `MaxSpeedPercent`, `MaximumOre`, `ChargeRadius` | **nothing at all** (`0x1000b575`). Asked for, they are the object's Type, `Behavior.ini`'s `Movement_SpeedPercent`, the most ore its Type holds, and 10,000 | what they are asked for as |
| `CurrentOre` | the ore the object holds (`0x1000b502`) | 2,000 on 11, 200 on 6, 0 on the rest |
| `FreeBotNum` | how many bots a factory makes free ([23-economy](23-economy/evidence/ore.md#the-four-grants-a-mission-gives-a-building)) | 1 to 101 on 27 of the 28 factories |
| `FreeTechnoNum` | how many technologies a research centre researches free | 5 on one, *Teleport*'s |
| `FreeConstructionTime` | kept, and **never read** but to be shown again (`0x1000b6c6`) | 20 to 45 on 10 factories, else 5 |
| `FreeResearchTime` | the seconds each research takes at least | 5 on that same research centre, else 2 |

That nothing reads `FreeConstructionTime` is a search: its field, the behaviour's `+0x9f0`, is
named by the constructor, by the setter and by the getter, and nowhere else in the module by
either of the two bases a method can have. The control is its neighbour `FreeResearchTime`,
which the same search finds read by the research's takt (`0x1002f942`).

**A factory has one free bot before its mission says otherwise** (*read*). A building of Type
exactly `0x80000010` is given `FreeBotNum` 1 as it comes into the world (`0x1000888c`, called at
`0x10005ff2` in the behaviour's second `GMSG_INTERNAL_INIT` handler). That is inside its
creation: a logical id is drawn in the same handler, and the creator goes on to read it
(`ArealMap.dll:0x10015f1a`). The mission's list is applied after it, and only to what the
mission places. So **the first bot of every other factory is free**: one a builder puts up, one
`bcreate` makes, and one an upgrade makes, which is handed its predecessor's level and ore and
not its free bots (`Behavior.dll:0x1003381a`, `0x10033833`). *Measured*: 17 of the 27 factories'
grants are this same 1, and the only factory placed with 0 is *The Field Base*'s.

*Seen*, in "Let's Play - Parkan: Iron Strategy, Part 6" (-yNnsqudMzw), by the sign the factory's
page shows ([36-factory](36-factory/evidence.md)): crates for a free bot, picks for ore needed.
The player has one factory, placed with 1 and upgraded twice, and the page names its size:

| the page names | crates, free | picks, ore needed |
|---|---|---|
| *Small Factory* | the first bot, from 58% at 5:30 to 99% at 5:55 | the second, at 0% at 5:58 |
| *Medium Factory* | nothing in production at 13:09, and the first bot at 5% at 13:12 | a bot at 92% at 15:30 |
| *Large Factory* | nothing in production at 35:08, and the first bot at 4% at 36:12 | the second, at 1% at 37:56 |

The control is the factory of *The Constructor*, placed with 100, whose page shows crates.

**openparkan** applies the two conditions, the ore and the grants, and makes a factory with one
free bot. The most ore a thing holds it takes from the mission's own figure, which agrees with the
game's constants ([23-economy](23-economy/evidence/ore.md)).

### What is set by number while the mission runs

Status: *read*.

`IGameObject` slot 27 (`Behavior.dll:0x1000aa40`) sets one of the behaviour's variables by its
id, as slot 26 answers them (`0x1000a490`). It knows 16 ids, and logs *"Invalid property … set"*
for any other. Over all the modules four are ever set:

| id | what | who sets it |
|---|---|---|
| `0x20a` | 1 clears the walker's queues, 0 starts the task the unit is on again | the mission's load, 1 for the briefing (`iron3d.dll:0x100a2a7e`), and the briefing's end, 0 (`0x1005e802`), on every unit but heroes |
| `0x209` | a building's level | an upgrade, on the new building (`Behavior.dll:0x1003381a`) |
| `0x801` | the building and the vertex a new unit starts at, written to its walker. It logs *"Give default patrol inside building order:"*, and gives no order | the two creators (`Behavior.dll:0x1001e159`, `ArealMap.dll:0x10015fa9`) |
| `0x803` | `FreeBotNum` | the world's records as they are read back (`World3D.dll:0x10009f69`) |

Nothing sets the others: `0x101` to `0x104`, `0x201` the size class, `0x205` the construction
sphere's phase (which would write the size class with it), `0x802`, `0x804` `FreeTechnoNum`,
`0x1001`, `0x1002`, `0x1004` and `0x1005`. `0x802` turns on the developers' recording of a unit
(*"switched to Record mode"*, *"switched to PlayBack mode"*). This is a search for the id pushed
before a call through `+0x6c`; the same search on slot 26 finds 15 ids asked for, in 88 places.

### Trailer

```
string   map path                     DATA\MAPS\SC_3\land
uint32   a word                       1 on the multiplayer maps and Single.01
string   description                  damaged in the shipped data; see below
uint32   the lode table's word, 1
uint32   lode count
lodes    { float32[3] position; uint32 found; uint32 type; float32 amount; uint32 }
```

The map path is how a mission chooses its terrain — `mission.cfg` only names
the *minimap* image.

The lode table's word is passed to the lode reader, which ignores it.

#### Mineral lodes

Status: *read*, and *measured*.

The trailer's records are the mission's deposits of ore.

- **Loading.** `MisLoad.dll` reads the description from object version 2 and the
  lodes from 5 (`0x10001b10`), 28 bytes each (`0x10004040`), and hands out 24 of
  them through `IMission` slots 12 and 13.
- **Into the map.** `iron3d.dll:0x10081880` builds one 24-byte record per lode —
  x, y, a zero z, the found flag, the type `0x10001000` and the amount — and gives
  the list to `ArealMap.dll`'s `SetMineralLode` (`0x10021db0`).
- **What is seen.** `0x10081c10` then draws `effects.rlb`'s `env_mineral` over
  each, a column of light 350 m tall
  ([32-builder](32-builder/evidence.md#a-mine-must-stand-on-a-lode)).
- **Searching.** `0x10001000` is the type the builders' minerals search looks
  for. The search skips a lode whose found flag is set, and sets it when a unit
  gets within 10 m.
- **Mining.** A mine adds up the amounts of every lode within 250 of it as what it
  has to mine, and marks each found
  ([31-packages](31-packages/evidence/tasks.md#mineral-lodes)).

*Measured*: 28 lodes on 13 of the 29 missions; the count equals the clan count
on only 2. 17 start found. The type word is `0x10001000` on 25 and 0 on 3, but
`iron3d.dll` writes its own `0x10001000` whatever the file says; the file's z
is dropped too. The amount runs 1e4 to 1e20. The fourth word (0, or 100.0 as a
float on the three with type 0) never leaves `MisLoad.dll`.

A save keeps its own copy of the lodes, 24 bytes each, read back by
`iron3d.dll:0x10081750`.

#### The word after the map path

Status: *read*, and *measured*.

**Nothing reads it**, so no behaviour of the game's can tell what the editor set
it for. It is 1 on seven of the 29 missions — `Multi.01`…`Multi.06` and
`Single.01` — and 0 on the other 22, `Autodemo.00` and `Single.02` included.

**That nothing reads it** is a search with a control. The word is `IMission` slot
11's: a 16-slot vtable at `MisLoad.dll:0x1000e0e8` (slot 16 null), slot 11 at
`0x10001510`, `__stdcall`, `ret 4`, returning the object's `+0x28`.

1. `MisLoad.dll` exports `CreateMissionData` and, over the import tables of all
   fifteen DLLs and the executable, **`iron3d.dll` is its only importer**.
2. The three calls to the import thunk (`0x100cd06c`) are at `0x100a2041`,
   `0x100a2e3b` and `0x100a37e1`, inside `0x100a1f90`, `0x100a2bd0` and
   `0x100a36a0`, which hand the pointer on only to the placement (`0x100a3ea0`)
   and the lode setup (`0x10081880`).
3. Across all five frames the pointer is **never stored to a global or an object
   field** — every store is `mov [esp+k], reg` into the function's own frame — so
   a call on it has to sit inside one of the five.
4. Those five hold exactly two indirect calls at `+0x2c`, `0x100a257d` and
   `0x100a3aa2`, both pushing three arguments at the object in `[game + 0xae8]`
   rather than one at the mission. **Slot 11 is called nowhere.**

The control: the same one-argument interface-call scan (`push R; call [V+disp]`
where `V` came from `mov V,[R]`), run over every module at `+0x30` and `+0x34`,
returns `iron3d.dll:0x10081893` and `0x1008192c`, the known slot 12 and slot 13
calls that feed `SetMineralLode`. A slot-11 call would have had exactly that
shape. For scale, the same scan at `+0x2c` finds 152 calls across the install.

**Two meanings nearly fit, and each breaks once:**

- *More than one player clan.* The six `Multi` maps are the only missions with
  more than one clan of type `CLAN_PLAYER` (2, 2, 2, 2, 3 and 4), and every
  mission with the word clear has one player clan or none. But `Single.01` has one
  and carries the word, so this is right on 28 of 29.
- *Outside the campaign.* No campaign mission carries it and no `Multi` lacks it.
  But `Single.02` is outside the campaign too and carries 0, so this is right on
  27 of 29.

Routes do not separate them either.

**The game takes `Single.01` for a single mission** by every list and file it
reads. The network game's map list (`iron3d.dll:0x1000e360`) is built on the prefix
`missions/multi.` through the walk every list takes, `"%s%02d/"` from 1 up until a
`descr` will not open (`0x10021950`, `0x10022220`), and then reads each entry's
`mission.cfg` for its object `multiplayer` and that object's `max_players_qty`
(`0x1000e450`); the single missions' list is the same walk on `missions/single.`
(`0x10028f95`). So the game offers `Multi.01`…`Multi.06` for a network game and
nothing else, and `Single.01` beside `Single.02` on the single screen. *Measured*:
a `multiplayer` object is in the `mission.cfg` of the six `Multi` missions, with
`max_players_qty` 2, 2, 2, 2, 3 and 4 — their `CLAN_PLAYER` clans exactly — and of
none of the other 23.

**No count in the files gives the word** (*measured*). Over the 29 missions, 19
counts of each `data.tma` — its routes, clans and clans of each type, objects,
lodes, lodes found and lodes of type 0, zones, default AI scripts, the most and the
fewest minds, relations, hostile and allied relations, the description's length and
the clans with no behaviour — set against the word by every one-sided threshold, 256
rules, agree with it on 28 at the most: *more than one player clan*, broken by
`Single.01`. The two single missions differ in the file only by what tracks the
word nowhere else: `Single.01` names its contents, *"Skirmish 1. Full Base, One
opponent"*, carries 2 clans and two lodes found, and `Single.02` is *"Mission"*, the
editor's default, with 3 clans and two of its four lodes in the older form, type 0
with 100.0 after (as one of `CAMPAIGN.02/Mission.03`'s is).

#### The description is damaged

Its length word is the *capacity* of a fixed-size buffer, and whatever followed the
real text in memory was written out with it: sometimes MSVC's `0xCD` debug fill,
sometimes fragments of other strings. `CAMPAIGN.01/Mission.02` stores
`'Cature the jeepnStrateg.tIL\Missionsr\Ms'` where the text is
`Cature the jeep`. There is no in-band way to find the real end, so use the
mission directory's plain-text `descr` file instead; `Mission.title` does.

## mission.cfg — plain text, and self-explaining

```
object	minimap
 library	= "ui\minimap.lib"
 minimap	= "sc3.tex"
end

object primary_objectives
  objective1  = "1. Destroy all enemy vehicles"
  objective2  = "2. Destroy or capture all enemy buildings"
end
```

CRLF, tab-separated, `#` comments. One shipped comment is a gift:
*"Names of properties are unimportant, but object names are."*

Some of its objects are not free-form at all. An object whose `desc` is
`"resource"` is a **resource descriptor** — a library, a type, and a list of
names bound to its members — and it is the same object in the same syntax that
`ui/*.cfg` and `DATA/TextRes.cfg` use. A mission carries between three and
five of them: its minimap, its ambient theme and variations, and, for a
campaign mission, its briefing and tutorial voices. See
[20-resources.md](20-resources.md).

## Mistips.mis — the mission tips

```
<<interleave=150>>
<<color=255,0,0>>
Mission name:
<<br>>
```

This is the page of tips a player opens on the
[help screen](35-hud/evidence/screens.md#its-three-pages). `color` is RGB and
colours what follows until `<</color>>`, `br` ends a line, and `interleave` is a
line's step in hundredths of the font's height. 28 of the 29 missions have the
file, and two of those are empty.

## SCRIPTS

- **`.scr`** — the [mission AI](15-behaviour/): named handlers over flat node
  lists, all 58 files end to end. `ai.dll` loads and runs them, and openparkan
  runs them too.
- **`.fml`** — plain text formula sets that go with them:
  `FUNCTION( , fTemp + 0.001, )`.
- **`.trf`** — the [research trees](16-research/): NRes archives of 12 streams
  tagged `TRF0`–`TRFB`, all named `ResTree`, nearly all exactly 77448 bytes.
  `Behavior.dll` works with them, and not the scripts.

## How the parse was validated

- **It closes.** All 29 missions consume to the last byte with nothing left
  over. A wrong field width anywhere derails the whole file, so this is the
  main structural proof.
- **The declared object count is right.** The word before the object list
  equals the number of objects the parse then finds, on every mission.
- **The loader agrees field by field.** `MisLoad.dll`'s readers take the same
  fields in the same order, and name what the parse had left as padding.
- **Everything it points at exists**: 29/29 map paths resolve to a real
  `DATA/MAPS` entry, 864/864 object references resolve.
- **Placement agrees with the terrain.** All 864 objects fall inside their
  map's XY extent, and buildings sit at a **median of +0.026 units** above the
  terrain surface sampled from `Land.msh`. Bridges float (median +12.8) and
  bunkers dig in (median −3.0), which is what those things should do.

## What isn't known

- **What the word after the map path was for.** Nothing in the game reads it and
  nothing in the files settles it.
