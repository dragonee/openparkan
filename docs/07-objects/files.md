# How robots and buildings are put together

A robot is not one model. It is a chassis with a turret bolted on, guns bolted to the
turret, and an engine, a battery and shields inside, and each of these parts has files
of its own. A tree or a stone is a single model. This page says which files describe a
thing, and how its parts find their places.

The proof behind this page is in [evidence/files.md](evidence/files.md), under the same
headings. What is inside a model is in [meshes.md](meshes.md).

## From a name to a model

A mission places things by name. What the game does with the name depends on what it is:

- **A tree or a stone** has a name like `s_tree_06`. The game looks it up in its
  catalogue, `objects.rlb`, and the entry there says which files to load.
- **A unit or a building** has the name of an assembly file, like
  `UNITS\BUILDS\GENER\gener01.dat`. That file lists the parts, and each part is then
  looked up in the catalogue.

The catalogue has 590 entries: scenery, the parts inside a robot and outside it, rounds,
creatures, buildings, weapons and the suns. An entry for a tree names five files:

| file | what it holds |
|---|---|
| `.msh` | the model ([meshes.md](meshes.md)) |
| `.wea` | the list of its materials ([materials.md](materials.md)) |
| `.cpt` | its [control points](#control-points) |
| `.ndp` | the [hit points and weight](#hit-points-and-weight) of each piece |
| `.ctl` | its controller, which says how it moves ([13-control](../13-control/)) |

**The entry chooses the materials, not the model.** So two things can share a model and
look different. The smoking tree by the landing site in *Brute Force* is dark purple. It has
the model of another tree, and in that tree's own materials it would be orange.

## How a unit is written down

The game has 458 assembly files, one for each ready-made unit and building. A file gives
the unit's type, and then its parts. For each part it says:

- which catalogue entry it is;
- where on its parent it is attached;
- its name, as the game shows it to the player;
- what kind of part it is;
- how many other parts hang from it.

The list is a tree written out in order: a part, then everything that hangs from it, then
the next.

| kind of part | where it goes |
|---|---|
| chassis | everything else hangs from it |
| turret | on the chassis |
| armour | inside the chassis. It has a model of its own, but the robot never shows it: it is seen only where the part is shown by itself, as in the [designer](../37-designer/) |
| internal: engine, battery, shield, sensor, deflector | the same, the sensor and the deflector inside the turret |
| gun | on the turret |
| ammunition | a clip, in the gun it is listed under |

`w_b_trk1.dat`, for example, is a Large Track Chs (L-42t) with 17 more parts, among them
ARMOUR LA.Mk3 (ARM 3), a Large engine (LEng4) and a Large Battery (LBt4). The whole of it
is laid out in [33-units](../33-units.md).

**The turret decides what a robot is**: a warrior, a transport or a builder
([30-turrets](../30-turrets/)).

Two oddities, for anyone reading the files:

- In seven files the kind is wrong: 26 guns are listed as armour, and 23 of their clips as
  guns. The game does not mind. It takes a part for what the part's own catalogue entry says
  it is, and never looks at the kind in the file.
- Three parts, `fr_l_mast`, `fr_l_tele` and `u_tel_def_a_03`, are not in the catalogue.
  They look like things cut before the game was released.

## How parts attach

A model has **sockets**: pieces with nothing to draw, which only mark a place and a
direction. Their names begin with `Base_`.

| on | sockets | for |
|---|---|---|
| a chassis | `Base_TM`, `Base_TL` | the turret |
| a turret | `Base_LU_01`, `Base_RU_01`, `Base_gun` | guns |
| a turret | `Base_RDR`, `Base_DF` | the radar and the deflector |

The assembly file says which socket a part goes on. The part is moved to the socket's
place and turned the way the socket is turned. Its pieces are then joined to the unit's,
so a finished robot is one model.

**A flyer's turret hangs upside down under its belly.** The socket says so. On the flying
chassis and the helicopter it sits at the bottom of the hull and is turned right over. On a
tracked chassis it sits at the top, and the turret stands on it. No walking or tracked
chassis has a socket turned over.

## Control points

A **control point** is a named spot on a model, for something to be attached to or
measured from. The names say what they are for:

| on | names | what they mark |
|---|---|---|
| scenery | `Root`, `Exp_X`, `Eff1_X`, `Up1Light` | its origin, where explosions and effects stand, lights |
| turrets | `TurretCenter`, `TurretDirect` | the mount, and which way the turret aims |
| guns | `Dir_1`, `Width_1` | which way the barrel points, and a width |
| chassis | `foot_fl` | a walker's foot |
| buildings | `P000`, `P001` | numbered points round the building |

A point has a place and a direction. For a size, the length of the direction is the size:
a point named `Width_1` with a length of 0.42 means 0.42 across.

Often three points stand on the same spot and give three directions. Together they tell an
effect which way is its depth, its width and its height
([11-effects](../11-effects/)).

**A point moves with a piece of the model, and can be lost with another.** The point where
a wheel touches the ground is fixed to the hull, but stops working when the wheel is
destroyed ([24-motion](../24-motion/ground.md#feet-and-wheels)).

## Hit points and weight

A model is made of rigid pieces, and a table beside it, the `.ndp` file, has a row for each:

- **Hit points.** A piece with 1,000,000 cannot be destroyed. The figure is multiplied by
  how far the object's volume was scaled, and by a ratio set by the difficulty level.
- **Density.** Multiplied by the piece's volume, it gives the weight. Large pieces tend to
  be less dense than small ones, and to have more hit points.
- **An explosion**, for when the piece goes. Trees, leaves, buildings, large robots and
  animals each have their own.
- **A mark for running gear.** Legs, wheels and tracks are marked as left or right, because
  the game averages the damage of each side
  ([24-motion](../24-motion/speed.md#running-gear-legs-wheels-and-tracks-by-side)).

This table is why a building can be shot apart piece by piece. Damage lowers a piece's hit
points until, at 0, it is destroyed. The whole object goes with it if it is the first piece
or one marked as [vital](../26-damage/wrecks.md#when-a-unit-dies). Short of that, a part
whose piece is damaged [does its work less well](../26-damage/life.md#hit-points).

## A building's ground plan

Each of 30 building models has a ground plan with two outlines, of 3 to 26 corners:

- **the inner one** follows the building itself;
- **the outer one** leaves a clearance round it, and takes in about 1.6 times as much
  ground.

The authors drew the inner outline on the model, corner by corner, and the file still
records which corner of which face each point came from. On about half the buildings the
model has since been changed, and the points no longer match it.

**A bridge's model is half a span**, and its plan covers only the end that rests on the
ground.

The missions place 167 buildings that have a plan. They stand on nearly flat ground: under
the outline it typically rises and falls by less than 2 m. What the game does to the land
round a new building is in [03-terrain](../03-terrain/building-sites.md).

To see the plans in openparkan's viewer, turn on `Footprints`.

## Standing at the right height

A mission gives the height of a model's own zero point, wherever on the model that is. For
most things it is near the ground
([meshes.md](meshes.md#size-and-standing-on-the-ground)). Some trees are made hanging far
below it: `s_tree_59` reaches from 127 m under its zero point to 2 m over it, and the
missions place it 125 m above the ground to make up.

More than half of the trees and stones are also scaled, from a fifth of their size to 21
times ([04-missions](../04-missions.md#the-scale)). With the scale counted in, all but
four of the 216 scaled ones reach the ground, or come within 0.25 m of it.
