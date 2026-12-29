# Damage, shields, armour and repair

Robots, buildings, animals, trees and stones all take damage by the same rules. Each is built
of rigid **pieces**, and each piece has hit points of its own. So a machine is seldom worn
down as a whole: it loses a leg here and a gun there, and it dies when the piece that holds
the rest together goes.

From a shot to a wreck, this is what happens:

1. A round goes off. It makes either a **direct hit** on the one piece it struck, or a
   **blast** that reaches everything near.
2. The target's **shield** stops what it can, if the shot comes from outside it.
3. **Armour** takes a share of what is left. It helps against small hits and not against big
   ones.
4. The pieces that were hit lose **hit points**. A piece may change its look on the way down,
   and at 0 it is destroyed, with everything that hangs from it.
5. When a unit loses its root, or another vital piece, it is dead and is soon removed. A
   building that loses its root stays standing as an empty **shell**.
6. A **repair unit**, when it is switched on, slowly gives its own machine hit points back.

## Where to read what

| page | it answers |
|---|---|
| [hits.md](hits.md) | How the game decides what a shot struck. What shots pass through. How far a blast reaches, and why walls do not help. Whether you can hurt your friends or yourself. |
| [shields.md](shields.md) | What makes a shield, how much each of its six sides can stop, how it recharges, and what is seen when it is hit. |
| [life.md](life.md) | How many hit points things have. What the difficulty level changes. How armour and repair work, when things burn, and why a control pod is a dangerous place. |
| [wrecks.md](wrecks.md) | What a damaged machine looks like. How a part flies off, which machines have a weak spot, and what is left when something dies. |

Each page has its proof under the same name in [`evidence/`](evidence/).
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that turned out
wrong.

## Good to know first

- **A shot is a thing in the world.** It has hit points, and a blast can destroy it in the air.
  Laser bolts are shots like the rest.
- **A hit never asks whose side anyone is on.** It spares only the one who fired it.
- **The difficulty level changes the enemy's fighting units, and never yours.** On easy they
  have half the hit points and half the shield, and hit half as hard.
- **No machine can repair another.** Only a dock mends others.
- **Crashing does no harm.** Two machines that bump only push each other
  ([24-motion](../24-motion/collision.md)).

## What isn't known

Not seen in a recording, though the code says what should happen:

- the shots of a salvo setting each other off, and a blast bringing down a missile;
- a flyer over a building not being lost with it;
- a generator burning out.

Not read, or found by no search:

- what the two unused numbers in every explosion file were meant for. They are 1.0 in all
  144;
- where a round gets the mark that lets it pass straight through a shield;
- what sends a living unit the message that deletes it;
- what calls the function that can set an object's life and make it invulnerable. That it
  is the mission's own settings is a guess;
- whether the effects a deflector loads for itself run in a loop.

Not explained:

- why only nine models have pieces whose loss kills the machine, when the legs of the
  other walkers do not;
- one mark on 861 of the 1,845 pieces of the game's models, which nothing that was read
  looks at when it works out hit points;
- in which order the game takes the corners of the box round a flying part. It is inferred.
