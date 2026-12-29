# Models: what things are made of and how they look

Everything placed in the world is drawn from a model: robots, buildings, animals, shots, trees
and stones. This folder says what is in a model's file, how a robot or a building is put
together from several of them, and where its surfaces get their looks.

From a name in a mission to a thing on the screen, this is what happens:

1. The mission names a **tree** or a **stone**, or an **assembly file** that lists the parts
   of a unit or a building.
2. The game's catalogue, `objects.rlb`, says which files each part needs: a model, a list of
   materials, control points, hit points and a controller.
3. The parts are joined at **sockets**: a turret on its chassis, guns on their turret. From
   then on the machine is one model made of many rigid pieces.
4. For every frame the game picks how detailed each piece is, and whether it is whole or
   damaged. It poses the pieces and draws them.
5. The **materials** say how each surface takes the light. Some change with the side the
   thing belongs to, and a camouflaged machine wears the ground instead.
6. A robot also casts a **shadow** on the ground.

## Where to read what

| page | it answers |
|---|---|
| [files.md](files.md) | Which files describe a robot or a building. How parts find their places, and why a flyer's turret hangs upside down. Where hit points and weight are written. |
| [meshes.md](meshes.md) | What is in a model: its pieces, levels of detail, damaged versions and animations. What is drawn from inside a cockpit. Which faces a shot flies through. |
| [materials.md](materials.md) | How a surface gets its picture. What is see-through and what glows, what moves by itself, and how light is painted on walls. |
| [camouflage.md](camouflage.md) | The clan signs on machines and buildings, and when they change. What a camouflaged machine looks like, and what turns it off. |
| [shadows.md](shadows.md) | Who casts a shadow, how large and how dark it is, and which ground it lies on. |

Each page has its proof under the same name in [`evidence/`](evidence/).
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that turned out
wrong.

## Good to know first

- **A piece is the smallest thing that moves or breaks.** The files call it a node. Nothing in
  a model bends. A leg is several pieces, each hanging from the one before, and each has its
  own hit points.
- **What is drawn is not always what is hit.** A shot is tested against the most detailed level,
  whichever is on the screen, and the cockpit seen from inside cannot be hit at all.
- **A building's inside is part of its model.** Only 21 models have one. How its rooms are drawn
  is in [24-motion](../24-motion/rooms.md).
- **The game shortens its names.** A model is an `.msh` file. In file names `r_` is a robot's
  chassis, `e_tur_` a turret, `e_gun_` a gun, `i_` a part fitted inside, `fr_` a building and
  `s_tree_` a tree.

What the parts of a robot do is told elsewhere: the [chassis](../28-chassis/), the
[turret](../30-turrets/), the [weapons](../29-weapons/) and the [controller](../13-control/). A
whole robot on one sheet is in [33-units](../33-units.md).

## What isn't known

Not seen in a recording, though the program says what should happen:

- the HUD's emblems all turning into arrows after a load, which nobody has looked for;
- what other players' buildings wear in a network game;
- the hero's own shadow in his first-person view.

Inferred, or a search that found nothing:

- that scenery always wears the arrow;
- that nothing darkens the inside of a building;
- that it was the player's own key that put the camouflage out in the bunker shaft of
  Part 1;
- that the extra bits in 1,387 faces are leftovers of the export tool.

Not read:

- what one of a model's tables holds, stream 15;
- what a mark does that is cleared for the shapes drawn in the cockpit's view;
- what writes the mark that says a surface takes the baked light;
- whether anything but the ground contact uses the "carrying" piece that a control point
  names. On guns and rounds, 156 points have one that differs.

Not explained:

- why 25 missile packs and clips were made turned by about 120°. It has no effect in the
  game;
- why three parts named in assembly files are missing from the catalogue. They look like cut
  content.

And one thing no file can tell: when more than twenty robots are in view, which of them get a
shadow depends on where they lie in the computer's memory.
