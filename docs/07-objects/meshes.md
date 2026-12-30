# What a model holds

A model file holds more than one shape. It has the same thing in up to four levels of
detail, whole and damaged, and sometimes as seen from the unit's own cockpit. It also holds
animations, and marks on the faces that say what is a floor and what a shot flies through. A
building's model has the lamps of its rooms and the paths the AI walks as well.

The proof behind this page is in [evidence/meshes.md](evidence/meshes.md), under the
same headings. What the surfaces look like is in [materials.md](materials.md), and how a
robot is assembled from several models is in [files.md](files.md).

## What a model file holds

The game has 435 models. Each `.msh` file is a small archive of tables:

- **corners**, with the way the surface faces there and the matching spot on the texture;
- **triangles**, three corners each, with a mark, a direction and the three neighbours of
  each one;
- **groups of triangles** that share a material;
- **pieces**, each hanging from another, with their positions and animations;
- **the outer bounds**: a box, a sphere and a cylinder round the whole model.

**Tree leaves are flat.** A crown is made of crossed planes with a picture of leaves on
them, see-through in between. One whole tree, `s_tree_33`, is 12 triangles. So leaves have
to be drawn from both sides. On a closed shape the back of a face can be left out.

One trap for anyone writing a reader: the corner numbers in a triangle count from the start
of its group, not from the start of the file. Read the other way they still look valid, but
the model comes out scrambled.

## Pieces, outside and inside

A model is made of rigid pieces, called **nodes**. Each hangs from another, up to one root,
and moves with it. Each has its own [hit points](files.md#hit-points-and-weight).

A mark on every piece says whether it belongs to the outside or the inside. The names
follow: outer pieces begin with `o` and inner ones with `i`. Only 21 models have an inside,
and all of them are buildings. There the inside is most of the model, with nearly three times
as many triangles as the outside.

Leaving the outer pieces out opens a building up. A bunker turns out to be an eight-sided
chamber with corridors running off it. Which rooms the game itself draws, and
when, is in [24-motion](../24-motion/rooms.md).

## Levels of detail and damage

**A piece has up to four levels of detail.** The game picks one by distance. Over all the
models, the second level has a quarter of the triangles of the first, and the fourth less
than a twentieth. Every level stands in the same place and has nearly the same size, so
only the detail goes. Trees and stones are the exception: their outline changes too.

A shot is always tested against the most detailed level
([26-damage](../26-damage/hits.md)).

**Some pieces also have damaged versions**, one or two, each with levels of its own. Most of
them belong to buildings. The damage is in the shape, where parts are gone, and on four
pieces in five in the materials as well: some of the whole piece's give way to others, mostly
the same few on every building.

- A tree's crown falls from 22 m high to 10 m.
- The pylons of one generator go from 22.7 m to 9.3 m, and then sink below the ground.

When each version is shown is in [26-damage](../26-damage/wrecks.md#how-damage-shows). A piece
with no hit points left is not drawn at all, except for the pieces that make up a dead building's
shell.

## The cockpit

Besides its four levels, a piece can have a fifth shape, which only the unit's own
first-person view draws. Seen from the cockpit, a unit is these shapes and nothing else:

- **the cockpit itself**, a shell round the camera. It is a piece of the turret that has no
  other shape, so nobody outside ever sees it;
- **whatever else of the hull and the guns** was given a fifth shape. A piece without one is
  not drawn in this view.

The fifth shape is a separate model of the piece, not one of its four levels. About half are
as detailed as the first level, and nearly all the others are coarser.

**The cockpit is drawn over the finished picture**, with a range of its own:

| | nearest | farthest |
|---|---:|---:|
| the world | 0.5 m | 700 m |
| the cockpit | 0.05 m | 10 m |

So the shell can stand closer to the eye than anything in the world could, and nothing in
the world can cover it.

**The cockpit cannot be hit**, because a shot looks only at the first level.

## Animation

157 of the 435 models have an animation. Nothing in them bends: each piece keeps its shape,
and only moves and turns. The file gives each piece a place and a turn at certain frames,
and the game works out what lies between.

- **A machine blends two moments.** What a machine is doing gives the game two frames and a
  weight, and each piece is drawn between the two
  ([24-motion](../24-motion/states.md#playing-a-state)).
- **An animation does not carry the machine forward.** The root piece turns with the
  animation, but its movement is left out. The machine is moved by its controller, by the same
  distance.
- **A turret follows the body's animation.** Its pieces play the same frames as the
  chassis. This shows on two turrets. While the Transformer stands, its two arms point
  straight up and carry the rocket launchers over the hull. The hero's turret has his torso,
  his four gun mounts and his eye.
- **A piece can have a stretch of frames of its own**, given by its controller. It then plays
  them whatever the body is doing ([13-control](../13-control/)).

Two guns, `o_gun_la_11` and `o_gun_ma_16`, also have a piece that follows the body's frames
and turns by up to 80°. openparkan leaves it at rest.

## Size, and standing on the ground

**Everything is made to one scale**, in metres. A Large Flying Chs (L-2f) is 17.6 m by
15.4 m and 3.9 m high. The L-8f, another flyer, is 29.7 m tall, and buildings measure
from 40 to 215 m.

**A mission gives the height of the model's own zero point**, and nothing is added to it:

- **A building's zero point is at ground level.** The typical one in the missions is
  3 cm off the land. What lies under it is meant to be dug in, as on bunkers and
  towers, or to reach down into a canyon, as on bridges.
- **A unit's is higher up**, typically 1.6 m above the land, so that its feet or wheels are on
  the ground. Three quarters of the units have their lowest point within a metre of the land,
  and half of them within 3 cm.

Trees and stones fit this less well. The reasons are in
[files.md](files.md#standing-at-the-right-height).

## What a face says about itself

Every triangle knows which way it faces and which triangles lie across its three edges, as
the [land's](../03-terrain/) do. It also has a mark. Most have none. The rest have one of
these:

| mark | where it is | what it does |
|---|---|---|
| floor | floors, ramps and stairs of the buildings a machine can walk through | carries a walker and never pushes it; a flyer it pushes |
| see-through | leaves, and see-through glass and teleports in buildings | shots and machines pass |
| door | the two broad sides of a door's leaf, not its rim | is a wall until the door has opened |
| glass | glass in buildings, and the glowing surface of the energy bridge | shots pass, machines do not |

- **Somebody chose which faces are floors.** Many level faces of the same buildings have no
  mark.
- **The energy bridge is crossed in spite of its mark.** The marked face lies under the
  machine, and a machine on one half of a bridge never collides with the other
  ([24-motion](../24-motion/ground.md#standing-on-a-bridge)).

## Who asks about faces

Many things in the game send a line through the world and ask what it meets. Each may say
which marks it wants to pass over. The game has 34 places that ask, and few of them use the
marks:

| what is asked | faces it passes over |
|---|---|
| what a shot hits | see-through and glass |
| what stands between the hero and the outer camera | see-through and glass |
| what stops a machine | see-through |
| what [pushes a machine out](../24-motion/collision.md#how-the-push-is-worked-out) | see-through, and floors unless it flies |
| whether a machine is touching a door | all but doors |
| everything else | none |

"Everything else" is a long list: the sights of the guns and of the AI, the search for a place to
build, the builder's cursor, whether an effect can be seen, and whether something hides the
sun. This has two results:

- **A line of sight is stopped by leaves and glass that a shot would fly through.**
- **The search for the ground does not know a floor from a door.** It takes a face by where
  it lies, whatever its mark. So the top of a door that is sinking into the floor [can carry a
  machine](../24-motion/buildings.md#doors).

## Inside a building

**Lamps.** A room's light is painted on its walls, and paint cannot light a machine that
walks in. So each of the 21 buildings with an inside has a second list of its glowing faces:
where each is, which way it shines, its colour and its area. They light
[whoever stands in the building](../24-motion/rooms.md#how-a-room-lights-a-unit).

**Paths.** 29 of the 30 building models have a network of points and links, which the game
calls a *hall way*. The AI's machines [find their way](../24-motion/routes.md) by it. Some of
the points are places with a purpose: a charging dock, a control pod, the spot where a mine
loads ore ([27-ownership](../27-ownership/)). Eight of the 29 have no inside: the bridges,
some of the ruins, and the Outpost. A machine crosses these and does not go in.
