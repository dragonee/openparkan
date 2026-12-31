# How machines move

Everything that moves on its own in the game moves by the same rules: the hero,
the warbots, flyers, animals, and the shots in the air. This folder says how.

A machine's controller file gives it a set of animation **states**, its speeds
and limits, and the parts that drive it. Over and over, a frame at a time, the
game does this:

1. It works out how fast the machine should go, from the player's keys or from
   the AI's route.
2. It picks the state that fits that speed, and moves the machine by it.
3. It checks what the machine has run into, and pushes it out.
4. It sets the machine on the ground.
5. It draws it.

## Where to read what

| page | it answers |
|---|---|
| [states.md](states.md) | What a walk or a run is made of. Why the hero runs faster on a computer that has been on for a day. |
| [speed.md](speed.md) | How fast each chassis goes, and what slows it: engine, load, damage. What the keys do. Why flyers lean. |
| [ground.md](ground.md) | Slopes, water and lava. How feet and wheels find the ground. How high flyers fly. Bridges, and the edge of the map. |
| [collision.md](collision.md) | What happens when two things bump, who gives way, and which doors a machine fits through. |
| [buildings.md](buildings.md) | Going into a building: doors, floors, ramps, and the way to the control pod. |
| [rooms.md](rooms.md) | How a building's inside is drawn, and why a unit on a dock turns red. |
| [routes.md](routes.md) | How the AI finds a way: over land, through buildings, round obstacles. |
| [driving.md](driving.md) | How the AI follows its way: speed, corners, waiting at doors, and big flyers that creep. |

Each page has its proof under the same name in [`evidence/`](evidence/).
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that
turned out wrong.

## Good to know first

- **A unit is a metre-scale thing.** Distances are in metres, speeds in metres a
  second, weights in kilograms, unless a table says otherwise.
- **The hero is a machine too.** He is weighed, pushed and held on the ground like
  a warbot. But his engine costs nothing to run, and nothing slows him except
  steep ground and damage.
- **The AI does not press keys.** It gives a machine its speed directly, so some
  things that hold the player back, such as slopes, do not hold the AI.

## What isn't known

Not seen in a recording, though the code says what should happen:

- whether the hero can walk through a buoy, as nothing found stops him;
- whether a door ignores a unit that is near it but still on open ground;
- whether a generator's two sliding leaves throw a hero who runs in between them as they open,
  as openparkan's do
  ([open question](../../OPEN-QUESTIONS.md#does-a-generators-sliding-door-throw-a-runner));
- a unit too tall for the canopy standing on a pod;
- a warbot lit red by an indoor dock;
- the black pyramids that two kinds of tree should have at their feet;
- a flyer shut out of a pod room, or one hovering at a building's corner;
- a tushkan stuck standing, or a ground unit held up by a point laid over a tree;
- the game hanging at the first laser shot on a computer that has been on for more
  than 3.1 days, and what a guided missile does when it is asked for a turn that is
  not a number.

Not read in the code, or not settled:

- whether a flat battery slows a machine: a search found nothing that does it, which
  is not a proof;
- what would ever set the two marks on a piece of ground that make a machine looking for
  the ground under it pass over that piece, as no shipped map has them;
- whether placing a building cuts the water around it;
- what a pod room's ceiling and the rim of the pad do to a medium walker too tall for
  the room, and whether a tall unit can pass beside the hanging canopy in the Small
  Tower;
- where a "go" order into a building sends a unit exactly;
- how a network client's trees and stones are placed;
- what the see-through `NE_S…` faces in buildings are, and why openparkan draws the
  Large Factory's inside red where a recording shows lavender and white;
- which clock two of the recordings ran on (Part 6.5 and *Unstable Equilibrium*);
- how common the monster's four-second creep is, as one flight has been timed.
