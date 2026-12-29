# How machines and buildings come apart

Every machine and building is built of rigid pieces, called **nodes**, and each has
[hit points of its own](life.md). A piece that is badly hurt may change its look. One that runs out is knocked off
the machine: it flies for up to three seconds, explodes and is gone. A dead machine leaves no wreck. It goes with
its explosions, and a moment later it is removed. A building leaves a shell.

The proof behind this page is in [evidence/wrecks.md](evidence/wrecks.md), under the same headings.

## How damage shows

A piece has one, two or three looks, from whole to badly damaged, and its hit points are divided evenly between
them:

| looks | it changes at | and is gone at |
|---:|---|---|
| 1 | — | 0 |
| 2 | half its hit points | 0 |
| 3 | two thirds, and one third | 0 |

**Most pieces have only one look**, so they show nothing until they are gone. Of the 2,340 in the game's models,
130 have two and 15 have three.

**Each change plays the piece's explosion**, if it has one.

**A piece that is gone is gone from the world.** It is not drawn, and it cannot be stood on, bumped into or hit. The
machine is lighter by the piece and by everything fitted on it, and what it can do is worked out afresh
([24-motion](../24-motion/speed.md)). Repair can bring it back.

## What goes with a destroyed part

Pieces hang from one another, as the links of a limb do. **When a piece changes its look or is
destroyed, everything hanging from it is destroyed too.** So a piece does not have to be hit to be lost.

What happens to those pieces depends on the one they hang from:

- if it is knocked off, they fly away with it;
- if not, they explode where they are.

## Parts knocked off

A piece destroyed by a hit does not disappear at once. It is thrown clear, and is still drawn while it flies.

- **It flies away from the hit.** Its speed in metres a second is 80 times the damage of the hit, divided by the
  weight of what is thrown in kilograms, and never more than 30. A bullet of 150 points sends an 840 kg panel off
  at 14 m/s.
- **It tumbles**, unless the hit went straight through its middle. The fastest it can turn is about one and a half
  times a second.
- **It falls** like anything else.
- **It ends** after 3 seconds, or earlier when it comes down on the ground, a building or the surface of a lake.
  Then it explodes and is gone, with everything still hanging from it.

Some pieces are never thrown, and go where they stand:

- the pieces of a building;
- a piece destroyed by something other than a hit, such as burning, or ground that does damage;
- a piece too heavy for the hit, when the damage is less than 1/8,000 of its weight in kilograms;
- the piece all the others hang from, since losing it kills the machine.

## When a unit dies

A machine dies when it loses either of these:

- the **root**, the piece that all the others hang from;
- a **vital** piece.

Everything left on it then explodes and vanishes. The machine itself is removed a set time later: 2 s for most
chassis, and 1 to 5 s for the rest. If parts of it are still in the air, it stays at least that long after the last
of them has come down.

**Vital pieces make some machines much easier to kill** than their hit points suggest. The L-7f has 1,050,001 in
11 pieces, but losing one of four finishes it. Only these have any:

| machine | its vital pieces |
|---|---|
| the hero | the body and every piece of both legs |
| the hero's turret | the body and both arms, but not the guns, the radar or the deflector |
| the Transformer | the two legs, but not the feet or the panels of the body |
| the L-7f monster | the four pieces of its body, but not its shells or turbines |
| four of the animals | body, neck, head, legs, wings and tail, but not the tips of a wing or tail |
| one other turret (`o_tur_la_06`) | three of its ten pieces |

No wheeled or tracked chassis has a vital piece, and no building.

## The shell of a building

A building that dies is not removed. Some of its pieces are marked never to disappear, and they stay standing as its
**shell**. Everything else in it goes. What a shell stops doing is in [life.md](life.md).

## An example: the dummies of Mission 01

The first mission has two kinds of practice dummy, and neither has a vital piece. The smaller one has a base of 500
hit points, two panels of 800 fixed to it, and a third panel of 600 fixed to one of those two. Shoot at it, and
this is what follows from the rules above:

1. **A panel at half its hit points** explodes once and shows its damaged look.
2. **If that is the panel with the third one on it**, the third explodes at once and is gone.
3. **A panel at nothing** flies off, and explodes where it lands or after three seconds.
4. **The base at nothing** takes everything still standing with it. The dummy is removed 3 s later.

The larger dummy has a base of 1,400 and five panels of 1,000, all fixed to the base. It is removed 5 s after it
dies.
