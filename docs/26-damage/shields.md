# Shields

A shield is a bubble round a machine or a building that takes damage before anything inside it does.
It has six sides, and each side has a store of its own, so a machine can be worn down from one direction while
the other five are still full. Nothing of it is seen until it is hit. Then it flashes for half a second.

What gets past a shield goes on to [the armour and the hit points](life.md).

The proof behind this page is in [evidence/shields.md](evidence/shields.md), under the same headings.

## Two parts and a bubble

A shield needs two parts, and there is a bubble only while both are fitted and not destroyed:

- the **shield generator** holds the store of each side and refills it;
- the **deflector** decides how much of that store stops damage.

There is no switch for either. They are always on.

**Round a machine** the bubble is a sphere that takes in the whole of it. **Round a building** it is a dome
over the ground plan, reaching 5 m past its farthest corner
([24-motion](../24-motion/collision.md#who-takes-part)). The Large Factory's is 118.8 m in radius.

## Six sectors

The six sides are called **sectors**: front, back, left, right, top and bottom. They are the machine's own
sides, so they turn with it. A hit counts against the one side it comes from most.

The cockpit shows all six, for the player's machine and for the target ([35-hud](../35-hud/)).

## How much a sector stops

What a sector can stop at this moment is four things multiplied together:

- what is left in its store;
- the deflector's figure, from 0.36 to 1;
- how whole the deflector is;
- how much of the power it asks for it is getting.

**A poor deflector is wasteful.** The store pays for what is stopped divided by the deflector's figure, so with
one of 0.5 the shield spends two points for each point it stops.

What happens then depends on what hit it:

| | the sector is strong enough | it is not |
|---|---|---|
| **a round** | it stops at the bubble | it goes through, weaker by what the sector had left, and the sector is empty |
| **a blast** | nothing gets through | the rest goes on to the pieces inside |

An empty sector stops nothing, and a round that passes through it loses nothing. The same goes for a shield
whose deflector is destroyed or has no power.

## Recharge and power

**The generator refills all six sectors at once**, each in proportion to what it lacks. There is no pause
after a hit: a shield under fire goes on refilling. It refills more slowly as the generator is damaged.

**It costs power.** The generator draws some all the time, and more for each point it puts back. The
[battery](../23-economy/) serves the engines first, then the shields, then the weapons.

**When power runs short** two things go wrong:

- the sectors stop less, in step with the share of its power the deflector gets;
- if the generator does not get even what it needs to stand idle, the sectors drain, the fullest losing the
  most.

## Where a shot meets the bubble

A round is stopped on the surface of the bubble, and **only on its way in**:

- **A shot fired from inside a bubble meets no shield.** From 40 m in front of the Large Factory's front door
  the building's shield is in the way. From 30 m it is not.
- **A blast that goes off inside** meets none either.
- **A machine's own shots** pass out through its own shield.
- **Under the ground** a building's bubble stops nothing. Only the dome above it counts.

## What a hit looks like

Two things flash for half a second, and a sound goes with them that is heard up to 100 m away:

- **a bright patch** where the shot met the bubble, curved like a shell, about four tenths of the bubble across;
- **a faint ring** a little larger than the bubble, which looks like the edge of a transparent sphere.

In a recording of Campaign 3's second mission the Light Tower is shot at from 262 m, and its green ring is
about 110 m across.

**A hit flashes when there is something left to stop it**, even if the round then goes through. An empty
sector does not flash. Up to three flashes show at once, and a fourth hit starts the first one over.

**The colour tells the generator's model** and not how full the shield is:

| generator | colour |
|---|---|
| the basic model of each size | red |
| the model `01` | green |
| the model `02` | blue |
| the model `03` | yellow |

A building's own generator, and the basic model of the one fitted in its place, flash red with a patch half the
size. The colours that run from red to green as a shield fills are the cockpit's.

## The shields there are

Figures for each of the six sectors:

| generator | store | refills, a second | power for a point |
|---|---:|---:|---:|
| tiny | 350–1,200 | 4–10 | 0.03 |
| small | 1,500–1,950 | 11–17 | 0.04 |
| medium | 2,500–3,000 | 30–36 | 0.05 |
| large | 3,350–3,800 | 50–80 | 0.06 |
| a building's own | 8,000 | 80 | 0.00015 |
| a fortification's, fitted | 10,000–14,000 | 80–200 | 0.0003–0.0006 |

| deflector | figure |
|---|---:|
| tiny and small | 0.7–1.0 |
| medium | 0.85–1.0 |
| large | 0.8–1.0 |
| a building's | 0.36 |

A machine's store grows with the [difficulty ratio](life.md) as its hit points do.

**Some that carry one:**

| | store | refills, a second | deflector | flash |
|---|---:|---:|---:|---|
| the hero, on Mission 01 | 1,850 | 15 | 0.9 | blue |
| two tiny machines on Mission 02 | 350 | 4 | 0.7 | red |
| a Small Tower, on Mission 03 | 3,800 | 80 | 1.0 | yellow |
| a Small Bunker | 11,000 | 120 | 0.36 | green |

**Buildings.** 61 of the 76 kinds of building have a shield. The bridges, the generators, the mast, the
ruins and the teleports have none.
