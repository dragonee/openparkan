# What an effect holds and how it runs

Muzzle flashes, smoke, explosions, lamps, engine plumes, footsteps and shot sounds are
all **effects**. An effect is a small file that lists lights, sounds and pictures and
says when each one is on. The game starts it, hangs it on a machine, a building or the
ground, and lets it run. This page is about what sets it going, how it keeps time, and
what ends it.

The proof behind this page is in [evidence/running.md](evidence/running.md), under
the same headings.

## What an effect file holds

The game has 923 effects, all in `effects.rlb`. Each file begins with a few facts about
the whole effect: how long it lasts, what its time goes by, how large it is, and how it
behaves. After them comes a list of **emitters**. An emitter is one light, one sound, or
one kind of picture. An effect has 5 of them on average, and at most 81. The kinds are
listed in [particles.md](particles.md#the-kinds-of-emitter).

The large explosion of an animal, for example, has seven:

- two bursts of fire
- two glows
- a burst of smoke
- a sound
- a light

A picture names its material and a sound its recording. Every material named is in the
game. One sound is not: `fortif_door_move.wav` was never shipped.

**An explosion's size is not in its file.** The small, medium and large explosions of a
family hold exactly the same emitters. The size comes from whatever sets the effect off
([below](#what-an-explosion-plays)).

## How an effect runs

An effect is loaded once, and then copied each time it is needed. Each copy hangs on a
point of some object and has a number of its own there, so that it can be found again. Every
machine, building, round, tree and stone keeps its own effects, and so do the land and the
sky.

A machine's or a building's [controller file](../13-control/) does most of the work. It
can **start** an effect, have it **run again** each time it ends, **switch it on or off**,
and **delete** it.

The file itself says how the effect behaves:

| the effect | how many of the 923 | for example |
|---|---:|---|
| deletes itself when its time is up | 403 | every impact and explosion |
| lets go of the point it hangs on, and stays where it went off | 409 | explosions |
| keeps running when the part it hangs on is hidden or damaged | 466 | explosions and rounds |
| is drawn only while its owner is in view | 198 | [beacons and breath](sprites.md#which-effects-are-drawn) |
| shows nothing while its own point is out of sight | 114 | [lamps](sprites.md#seen-through-what-stands-in-front) |
| stands still at its beginning by day | 110 | [lamps](sprites.md#lamps-and-beacons) |
| starts switched off | 8 | [fires](#effect-time-from-0-to-1) |

Without the third of these marks, an effect is switched off with the part that carries it.

## Effect time, from 0 to 1

Every effect has a time that runs from 0 to 1. Each emitter has a **window**, a stretch of
that time in which it is on. So an effect is a timeline: the flash of the hero's cannon
shows two pictures in its first half and two others in its second.

What makes the time move is up to the effect:

| its time follows | how many | for example |
|---|---:|---|
| the clock, once through | 540 | impacts, 1.5 seconds; the explosion of a training dummy, 3 |
| the clock, over and over | 115 | the hero's breath, every 3 seconds |
| a value it is given | 131 | a building's screens and chimneys, the construction ray |
| how far a moving part has gone | 52 | the hero's guns |
| its owner's speed, as a share of its top speed | 46 | the plumes of rounds, the jets of flamers |
| its owner's speed or turning, whichever is more | 31 | the dust of walkers, engine glows |
| how much of its owner's life is gone | 8 | the fires of trees and wrecks |

Fifty effects also run there and back, and 56 have their time shaken a little at random.
Those 56 are mostly fires and smoke, with some beacons. The shaking is how a fire
flickers and a lamp blinks unevenly.

**A gun's effect keeps step with its barrel.** The flash, the light and the sound of the
hero's cannon play as the barrel makes its stroke, and nothing has to start them
([29-weapons](../29-weapons/)). The sounds of his arms work in the same way. They are
heard as an arm unfolds, not as the gun fires.

**A burning tree burns forward.** Its fire is made with it and waits, switched off. When
less than three tenths of the tree's life is left, the fire is switched on. It is then
already seven tenths of the way through, and it goes on to the end as the rest of the life
goes. Eight kinds of plant can burn like this.

**An effect that waits for a value stands at 0 until it gets one**, or until something
starts it on the clock instead. What it shows meanwhile depends on its windows. The ray and
the dome over a [building site](../32-builder/) have nothing on at 0, so they are unseen and
unheard until the work begins. Screens and chimneys are on at 0, and nothing ever starts
them, so they run as they are for good.

## How often an effect updates

The whole game hands every effect the same clock, once a frame. Nothing runs slower because
it hangs on a building or on scenery.

- **An effect that is being drawn updates every frame**, at any frame rate.
- **One that is not updates about ten times a second.** It is as far along as it would have
  been, because it goes by the time that has passed. It only moves in larger steps.

**The clock is coarser the longer the computer has been on.** It counts milliseconds since
Windows started, and the game keeps it in a form of number with room for only so many digits.

| computer on for | the clock counts in steps of |
|---|---:|
| under 4.7 hours | 1 ms |
| up to 9.3 hours | 2 ms |
| up to 18.6 hours | 4 ms |
| up to 37.3 hours | 8 ms |
| up to 3.1 days | 16 ms |
| up to 6.2 days | 32 ms |
| up to 12.4 days | 64 ms |

An effect that should drift evenly then hops, because the time between two frames is rounded
now down and now up. Two recordings show it:

- In "Part 7", in the briefing of C03 Mission 03, the volcano's smoke goes about 1.4 times as far as
  usual in one frame of fourteen. That fits a step of 8 ms, so the computer had been on for 18.6 to 37.3
  hours.
- The sparks that rise about a construction ray in "Part 6" go by a step of 2 ms.

Snow and the briefing's camera do not hop. Machines are touched in
[a way of their own](../24-motion/states.md#speed-and-the-computers-uptime).

In openparkan nothing hops, because what an effect draws goes by a clock of its own. Only the
moments at which a [stream](beams.md) lets out its puffs are taken from the coarse clock. For that the
computer counts as just switched on, or as on for the time given by `--uptime HOURS`.

## Which effects run: the settings switch

Every effect belongs to one of twenty switches, such as *Explode*, *Smoke*, *Dust*, *Lights*
or *Gun fire*. An effect whose switch is off neither runs nor is drawn. The switches stand in
four groups:

| group | effects | its switches |
|---|---:|---|
| 0 | 282 | Dust, Smoke, Engine fire, Explode, Shield, Lights |
| 1 | 146 | Dust, Smoke, Explode, Shield, two for Lights |
| 2 | 144 | Smoke, Engine fire, Explode, Gun fire |
| 3 | 351 | Smoke, Explode, Gun fire, Lights |

The names come round again from group to group because a group is not a kind of effect. It is a
**class of detail**. Its two numbers decide how soon bursts and streams lose particles
[with distance](particles.md#what-is-left-out-at-a-distance).

One line of `Iron_3D.ini`, `RENDER_QUALITY`, sets all of this at once:

| `RENDER_QUALITY` | what is off | detail |
|---:|---|---|
| 2, as installed | nothing | full |
| 1 | nothing | bursts and streams lose more of their particles with distance |
| 0 | the dust and smoke of group 0, the dust, smoke and lights of group 1, the smoke and engine fire of group 2, the smoke of group 3 | as at 2 |

A switch's name is how the artists filed an effect, and not a rule about what it is. The hero's
helmet lamp is filed under *Smoke*.

## What an explosion plays

Each part of a machine or a building has an explosion file (`.exp`), which is played as damage wears
the part down. A round has one too, and plays it where it hits. The file says what damage it does
to others ([26-damage](../26-damage/)), and it names up to twelve effects. One is for general use, and
the other eleven are each for one kind of surface:

- **ground**: stone, grass, and three more kinds
- **plants**: bark and leaves
- **water**
- **metal**: the skins of machines and buildings
- **main teleports**
- **birds**
- **shields**

What is seen and heard is settled in four steps:

1. **The game asks what was struck**, by the material of the face that was hit.
2. **It plays the effect for that surface.** Where the material has no kind, or the file has
   nothing for it, it plays the general one.
3. **It places it at the middle of the part that blew up**, turned by one of the part's or the
   object's directions, or by the face that was struck.
4. **It sizes it.** For a round, the size is the number in the explosion file. For anything else it
   is that number times the size of the part.

**Nearly every hit on a machine is sparks on metal.** So is nearly every hit on a building, apart
from the ring of a main teleport and the greenery on a bunker. The ground is asked in the same
way, so a miss throws up what it lands on.

**A round that is stopped by a [shield's bubble](../26-damage/) throws white stars.** So does a
round that another blast destroys in the air, though it has met no shield. A round that has struck
nothing answers as a shield would. That holds for 50 of the 66 kinds of round. The effect then stands
upright, whichever way the round was flying.

**A round that runs out of range** ends in a puff, with no stars.

## Mission 01's effects

- **The hero's turret** carries nine effects from the start: a flash for each of three guns, the
  helmet lamp, the breath, and four sounds for the arms.
- **His rounds** carry their flight with them. The cannon's shell is a picture and two glows. The
  laser is two beams from the muzzle to the round, which stay for 0.75 s after it has stopped. The
  missile has an engine, smoke and a launch.
- **A hit** on a training dummy, or on the hero, is the metal effect for that gun.
- **A round that reaches its range** ends in the air with an effect of its own. The missile's is its
  own blast.
- **The dummies** explode for 3 seconds, with two bursts of fire, two pictures, smoke, a sound and a
  light. One kind's explosion has a size of 5.5 and the other's 15, each times the size of the part
  that blew up.
