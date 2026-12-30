# Hits

Every shot is a small object of its own, called a **round**: a bullet, a rocket, and a
laser bolt too. It flies, and frame by frame the game looks for what it has run into.

What it runs into is made of rigid pieces, each with [hit points of its own](life.md). When
the round goes off, it either damages the one piece it struck, or makes a **blast** that
damages every piece of everything near. Walls are no shelter from a blast, and friends are
hurt like enemies.

The proof behind this page is in [evidence/hits.md](evidence/hits.md), under the same
headings.

## How a round finds what it hits

In every frame a round first moves. Then the game looks along the whole line from where it
was to where it is now. So a fast round skips nothing: a laser bolt flies at 10,000 m/s and
is checked in the same way as a slow rocket.

1. **The ground.** The game finds the nearest piece of land the line meets.
2. **Everything else**, one object at a time. A round has a size, 0.10 to 1.41 m in radius,
   and it is used to tell which objects are near enough to look at.
   - First comes the [shield](shields.md)'s bubble.
   - Then the line is tried against the object's model: its most detailed version, as
     damaged as it is at that moment. The nearest face wins, and the game notes which piece
     it belongs to.

**A face is solid from the front only.** A round that comes at it from behind goes through.
The flat pieces that trees and buildings are partly made of are marked as solid from both
sides.

The model of the cockpit's inside, which only the unit's own first-person view draws,
cannot be struck.

## What stops a round, and what doesn't

| the round meets | what happens |
|---|---|
| a shield weaker than itself | it goes through, and loses as much strength as the shield had |
| a shield as strong or stronger | it stops on the bubble, and the shield pays |
| the ground, or a face of something else | it goes off there (3 of the 66 kinds just vanish) |
| the surface of water | nothing: it goes on, and strikes the bed |
| some faces of trees and of mines | nothing |
| the robot that fired it | nothing, whichever piece is in the way |
| the edge of the map | it is taken away with no explosion |
| the end of its range | most kinds end in a puff in the air; a missile goes off with its full blast |

## What a hidden piece escapes

A piece of a model can be hidden. It happens to a piece that has been destroyed, and to a
whole new building until it appears, 40 seconds after its construction begins.

A hidden piece:

- is not drawn;
- stops no round. Nor does it stop the lines the game follows for the mouse pointer, for a
  gun's sight and for the outer camera;
- cannot be stood on, and pushes nothing away.

Some checks use only a ball round the object or the piece, and never ask whether it is
hidden. So a building that has not appeared yet **is hurt by a blast** like a finished one,
and in [command mode](../42-selection/) it can still be picked.

The AI needs a certain spot in a building, and passes the building over when the piece that
holds the spot is hidden. That goes for a dock to refit at, the place where a factory puts
out its units, and the mine and the store a transport works between.

A new building's construction ends a second after it appears, at 41 seconds. In that second
a transport may already choose it, and then waits. It waits in the same way for a mine or a
store that is being [upgraded](../32-builder/).

## What a hit does

When a round goes off, its explosion file (`.exp`) says what kind of hit it makes:

| kind | made by | what it does |
|---|---|---|
| direct hit | bullets, lasers | the whole damage to the one piece struck |
| blast | rockets, howitzers, flamers, missiles | damage to every piece in reach |
| effect only | robots, buildings, animals and scenery as they break up | nothing; it is there to be seen and heard |

**A round's own hit points are part of its damage.** A round has hit points as a machine does,
and it hits for those and its explosion's damage together. For a bullet or a laser they are all
but 1 of it. On shots from the enemy's fighting units the sum is scaled by the difficulty setting
([life.md](life.md#what-the-difficulty-level-changes)). Before that:

| round | damage | reach of the blast |
|---|---:|---:|
| light bullet | 150 | – |
| big bullet | 900 | – |
| lasers | 200–1,700 | – |
| medium rocket | 680 | 3.5 m |
| Huge Flame Thrower | 790 | 6 m |
| winged missile | 60,000 | 45 m |
| the largest winged missile | 100,000 | 60 m |

At the target, things happen in this order:

1. The target is told who fired. This comes first, so it knows even when the hit then does
   nothing ([31-packages](../31-packages/)).
2. If the target is a building and a door was struck, the door opens
   ([buildings](../24-motion/buildings.md)).
3. The [shield](shields.md) takes what it can of a blast. If nothing is left, that is all. A
   direct hit has already met the shield on its way in.
4. If the target cannot be hurt, or is the one who fired, that is all too.
5. Each piece that was hit loses hit points, after the armour ([life.md](life.md)).

What cannot be hurt is the hero, once a debugging key has said so, and a unit upgrading a
building, from its arrival there until the new level stands.

An explosion file also holds two numbers that nothing in the game reads. Both are 1.0 in all
144 files. What they were meant for is not known.

## Whom a hit spares

**Only the one who fired it.** The game compares the target with the firer, and never asks
whose side anyone is on. Your shots hurt your friends, and theirs hurt you.

- **The firer is the whole robot**, or the whole building whose gun it was. None of its
  pieces is hurt.
- **Its shield still pays.** A rocket that bursts just outside your own bubble takes
  strength from it.
- **The hero at a tower's guns is not the tower.** The tower's rounds can hurt him, even
  while he stands inside it.

No gun has a shortest range, so this rule is all that protects a machine that fires a large
missile at something close by.

**A round is worth nothing once its firer is gone.** A dead robot is removed a short while
after it dies. Rounds of its own that are still in the air then go off with their flash and
noise, and hurt nobody. A dead building is not removed, so its last rounds still count.

**Things that die do not blow up their neighbours.** The explosions of a unit or a building
as it breaks up are for show. In all the game's files one piece would go off as a real blast,
20,000 in 43 m, and it belongs to a turret that no shipped design carries. Standing on a
building as it breaks is dangerous for another reason
([below](#the-hero-lost-on-the-towers-pod)).

## How far a blast goes

A blast is a ball, and those of rounds are 2 to 60 m in radius. The game takes each object
whose own ball the blast touches, and then does the same with each piece of it. It asks
nothing else.

**So nothing stands in the way of a blast**, neither walls, nor a roof, nor the ground. When
a missile with a 45 m blast bursts on the roof of a Small Bunker, a hero in the pod room 17 m
away takes the whole of it, on every piece.

It reaches units, buildings, trees, stones, and [rounds in the air](#rounds-caught-in-a-blast).

**Every piece takes the blast for itself.** How much depends on how the two balls overlap:

| the piece | what it takes |
|---|---|
| wholly inside the blast, or with the blast wholly inside it | all of the damage |
| partly inside | a share: the depth of the overlap ÷ the blast's width, cubed |
| outside | nothing |

For a small piece there is hardly anything in between. A medium rocket does 680 in 3.5 m. A
piece half a metre in radius takes all 680 up to 3 m from the burst, and 2 just beyond that. A
piece larger than the blast, such as a building's hull, takes less and less with distance.

## Rounds caught in a blast

A round in the air has hit points, so a blast can destroy it. It then goes off where it is.
By the code, the rounds of one salvo can set each other off, and a blast near a missile can
bring it down. It makes no difference who fired the round.

What becomes of such a round:

1. It explodes at once, and deals its own damage a moment later.
2. Its body is not stopped. It flies on unseen, meeting nothing, with its flight effects still
   on it.
3. It is taken away at the end of its range, or 1 to 11 seconds later, depending on the kind,
   if that comes first.

**A winged missile has four blasts**: its body has one, and so has each of its three wings.
When the body goes, all four go off. The larger missile's 100,000 is four times 25,000,
and the stat panel shows the sum.

If a blast destroys a wing while the body holds, that wing is knocked loose and never goes
off. It does not fall away: it is drawn riding along with the missile, even after the rest has
exploded.

Two other kinds of round have eight pieces and follow the same rules.

## The hero lost on the tower's pod

In a recorded playthrough of mission C02 M04, the hero steps onto the control pod in the
valley's Light Tower and is lost at once, with his shield full and no piece of him damaged. No
shot killed him:

- **From outside there is no way in.** Whatever direction a round comes from, it meets the
  roof first, 13 m over his head. The largest blast of any machine that fights there reaches 3.5 m.
- **The tower's own guns were gone**, shot off with its turret 23 seconds earlier. The guns of
  the other buildings were out of range.

**The tower killed him.** It had been losing life while he was inside, and at that moment its
hull fell to half. When that happens, everything inside the tower breaks up at once, the
floor of the pod room and the pod with it. Whatever stands on a piece of a building when that
piece changes its state of damage is killed outright, and neither shield nor armour counts
([life.md](life.md#standing-on-a-building-that-is-hit)).

The recording fits. A building's explosion is heard 0.16 s after the picture changes, the
tower's panel shows its hull at about half, and the last view is lit by a large explosion.
