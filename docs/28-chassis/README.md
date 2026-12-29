# Chassis

A chassis is what a robot is built on: its body, with the legs, wheels, belts or
engines that move it. It carries one turret, the guns sit on the turret, and the
engine, the battery, the shields and the armour go inside. The chassis decides how
the robot moves, how large its parts are and how much it can carry.

How fast each one goes is in [speed.md](../24-motion/speed.md). The proof behind
this page is in [evidence.md](evidence.md), under the same headings.

## The families

There are four ways to move and four sizes. These are the fifteen chassis with a
price in the [research tree](../16-research/):

| | tiny | small | medium | large |
|---|---|---|---|---|
| walking | Tiny Spider, T-12w | S-12w | M-12 | L-12w |
| flying | Tiny Helicopter, T-2 | S-2f and S-4f | M-2f | L-2f |
| wheeled | — | S-31 | M-32 | L-32 |
| tracked | — | S-42t | M-42t | L-42t |

Seven more cannot be bought:

- **the hero**, who counts as a walker;
- **the Transformer and the Small Tower**, both walkers to the game;
- **the L-7f, the L-8f and the S-7f**, large and small flyers with a very strong body;
- **the S-6f**, a flyer that no robot uses.

The game's files also describe a fifth way to move, a worm's. No chassis has it.

**A turret is always of its chassis's size.** That holds for every robot in the game.
Nothing checks it when a robot is loaded. The robot constructor, the screen where designs
are made, keeps to it by offering only the parts that fit ([38-designs](../38-designs/)).

## The slots for parts

A chassis has six slots inside, one for each kind of part:

- an engine;
- a battery;
- a shield generator ([shields](../26-damage/shields.md));
- a detection shield, which makes the robot harder to see
  ([25-sensors](../25-sensors/));
- a repair unit;
- armour.

The radar and the deflector have their slots on the turret
([30-turrets](../30-turrets/)).

**A slot takes parts of one size only.** Mostly that is the chassis's own size. Where it is
not, the table has it in bold:

| chassis | shield generator and armour | the other parts |
|---|---|---|
| tiny | tiny | **small** |
| small | small | small |
| medium | medium | medium |
| large | large | large |
| the hero | small | small, with an engine built in |
| the S-7f | **large** | **large** |

The two target dummies have a slot for an engine and no other.

**A fitted part replaces what the slot had.** Every slot comes with figures of its own,
and they count only as long as it is empty. A battery slot, for example, holds 10,000 and
gives 250 a second. Fit a small battery and the slot's figures are gone: the robot has
the battery's own, 3,000 to 4,080 at 5 to 6.8 a second. On the shipped robots only three
slots are empty: the Small Tower's armour, and the engines of the two dummies.

**A few chassis have something built in**, which stays whatever is fitted:

- the hero has his engine;
- five chassis have a second store of 1,000,000 that gives up to 1,000 a second, the
  Transformer, the L-7f, the L-8f and the S-7f among them;
- the Small Tower has a generator.

## What a chassis weighs

A robot's weight is the sum of four things:

- the body of the chassis, the turret and the guns, worked out from their volume;
- the armour, by the area it covers: 0.125 to 30 kg for each unit of area, depending on the
  armour;
- each internal part;
- each ammunition clip.

**The chassis's own body does not count against its payload.** Everything else does.

| chassis | code | its body, kg | payload, t |
|---|---|---:|---:|
| Tiny Spider | T-12w | 600 | 3.25 |
| Tiny Helicopter | T-2 | 275 | 2.775 |
| Small Walking | S-12w | 1,375 | 6 |
| Small Flying | S-2f | 1,125 | 4.25 |
| Small Flying | S-4f | 1,272 | 5.5 |
| Small Wheel | S-31 | 1,875 | 6.5 |
| Small Track | S-42t | 2,050 | 7.5 |
| Medium Walking | M-12 | 4,500 | 28 |
| Medium Flying | M-2f | 4,006 | 24 |
| Medium Wheel | M-32 | 5,000 | 32 |
| Medium Track | M-42t | 6,000 | 36 |
| Large Walking | L-12w | 12,500 | 65 |
| Large Flying | L-2f | 10,000 | 55 |
| Large Wheel | L-32 | 17,500 | 70 |
| Large Track | L-42t | 20,000 | 80 |

This is how it adds up on one of the game's large tracked robots:

| | t |
|---|---:|
| the chassis's body | 20 |
| the turret and the guns | 20.5 |
| the internal parts and the clips | 21.6 |
| the armour, a Mk3 | 18.5 |
| **the whole robot** | **80.6** |

Without the 20 t of the body it carries 60.6 t of its 80, and has 19.4 t to spare.

**Ten of the 374 shipped robots carry more than their payload**: nine large ones and one
medium walker. The worst has 121 t on a chassis made for 70. They are left with half their
top speed, as any [fully loaded robot](../24-motion/speed.md#how-fast-a-machine-goes) is.

## What a chassis costs, and who builds it

Prices are energy first, then ore. *Free* means that a player has it from the start. The hit points
are those of the chassis's body.

| chassis | code | hit points | research | build |
|---|---|---:|---:|---:|
| Tiny Spider | T-12w | 120 | free | 6 / 15 |
| Tiny Helicopter | T-2 | 90 | free | 5 / 12 |
| Small Walking | S-12w | 450 | 7 / 20 | 7 / 20 |
| Small Flying | S-2f | 190 | 10 / 15 | 10 / 15 |
| Small Flying | S-4f | 190 | 15 / 15 | 15 / 15 |
| Small Wheel | S-31 | 320 | free | 5 / 22 |
| Small Track | S-42t | 320 | free | 6 / 26 |
| Medium Walking | M-12 | 1,100 | 20 / 45 | 15 / 45 |
| Medium Flying | M-2f | 480 | 25 / 50 | 25 / 45 |
| Medium Wheel | M-32 | 950 | 15 / 60 | 15 / 55 |
| Medium Track | M-42t | 950 | 15 / 75 | 15 / 70 |
| Large Walking | L-12w | 4,000 | 25 / 95 | 25 / 95 |
| Large Flying | L-2f | 1,500 | 35 / 85 | 35 / 85 |
| Large Wheel | L-32 | 3,000 | 15 / 110 | 15 / 100 |
| Large Track | L-42t | 4,500 | 20 / 150 | 20 / 120 |

**Research climbs one kind at a time.** In the usual tree the Medium Wheel needs the
Small Wheel, the Large Wheel needs the Medium one, and so on. Each also needs the factory and
the research centre of its size. The Small Walking follows the Tiny Spider, the S-2f the Tiny
Helicopter, and the S-4f the S-2f.

**The S-4f can be bought, but no mission places one.**

**The chassis without a price**, the hero's aside, are probably set pieces made for the
missions. That is a guess. In 25 to 28 of the 29 research trees each of them is left out, so
nobody can come to research it there.

| chassis | hit points | used by |
|---|---:|---|
| the hero | 380 | the player |
| Transformer, L-22w | 4,000 | enemies, neutrals |
| Small Tower, L-22w | 4,000 | enemies |
| L-7f | 10,000 | enemies |
| L-8f | 80,000 | enemies |
| S-7f | 83,000 | enemies |
| S-6f | 200 | nobody |

A factory refuses a design if any part of it is not researched. Only a bot that the mission
gives for free is let through ([36-factory](../36-factory/)).

## Parts that move by themselves

A walker's legs move by its animation, one [state](../24-motion/states.md#playing-a-state)
after another. Wheels, belts and rotors do not wait for that. Each has a small device of its
own, which reads how the machine is moving and turns the part to match.

| what moves | on | by what |
|---|---|---|
| drive wheels and belts | all wheeled and tracked chassis | the speed forward, less half the turning on one side and plus half on the other |
| steering wheels | two on the S-31, four on the M-32 | how fast it is turning |
| suspension | five wheeled and tracked chassis | the ground under each wheel or belt ([below](#suspension-and-belts)) |
| engines and wings that tilt | four flyers | they switch over at a set speed |
| two rotors | the Tiny Helicopter | nothing: they always turn, 7.3 times a second and in opposite ways |
| the radar dish, on the turret | most robots | nothing: once every two seconds |

**The M-2f changes shape at half its top speed.** Slower than that, or hovering, its wings
lie flat and its side engines are in. Faster, the wings sweep in one second and the side
engines swing out in five. This is worked out from the game's rules and its files, and not from a
recording.

A device stops when the piece it sits on is destroyed.

**Belts slow down on a computer that has been on for long.** The game counts time from when
the computer was started, and counts it more coarsely the longer it has been on. The belts
that turn fastest suffer first:

- the S-42t's go at about half their pace after 18.6 hours, and hardly move after 37;
- the M-42t's go at about half after 37 hours, and hardly move after three days.

Everything on a building keeps its pace. In openparkan the belts always turn as they should.

**On Mission 01** very little moves this way: the neutral helicopter's two rotors and dish,
the neutral M-2f's engines, wings and dish, and the dish on the enemy's Tiny Spider. The hero
has no such part.

## Suspension and belts

**Each wheel rides the ground under it.** On level ground it stands in the middle of its
travel. Where the ground is higher it rises, and over a hollow it drops. It follows quickly:
the whole travel takes a quarter to a third of a second.

| chassis | what is hung | its whole travel, m |
|---|---|---:|
| S-31 | 4 wheels | 0.64 |
| M-32 | 6 wheels | 0.9 |
| L-32 | 6 wheels | 1.2 |
| M-42t | 4 belts | 0.32 |
| L-42t | 4 belts | 0.9 |

The S-42t has no suspension.

**A belt does not turn; its picture runs.** A belt is one solid piece, and the game steps
the picture on it. The picture goes with the drive, so it stops when the machine stands, runs
backwards when it backs up, and runs opposite ways on the two sides when it turns on the spot.
It goes round once for every 0.29 m driven on the S-42t, 0.51 m on the M-42t and 1.30 m on the
L-42t.

**A belt lies along the ground.** Each tracked chassis has four, and each one tilts to the
patch of ground under it, while the hull keeps its own angle. The feet of walkers are laid on
the ground by the same rule ([ground.md](../24-motion/ground.md#feet-and-wheels)).

## Moving parts on buildings

Buildings use the same devices. They turn the rotors of the three mines, the rings of the
Main Teleport, the hub of one kind of bridge, and the doors. A deflector on a building's roof
has a hub with vanes, which goes round once in two seconds. The missions put one on 63
buildings.

**What turns also blocks.** The faces of a rotor or a ring move with it. A machine that
walks into one is stopped and pushed where the rotor is at that moment.

**A tower raises its gun mast once.** The Light Tower and the Heavy Tower open their hatches
and lift the mast in the first five seconds. It then stays up as long as the tower stands,
even when the turret on it is shot off. In a recording the mast of a Light Tower seems to sink
after its turret is gone. It does not: the player has walked round the tower, and its drum
hides most of the mast.

**Inside a building a machine meets one room at a time.** The game checks its way against
the faces of the room it is in, and against the next room's once the way leads through a
doorway. Outside, it checks against the outer faces.

From outside, that check misses many of a shut door's faces. The door still holds, because the
[push that follows](../24-motion/collision.md#how-the-push-is-worked-out) takes in the whole
building, and the leaf of a shut door pushes like a wall.

## What is off the screen moves in jumps

A device works in steps. In one step a rotor goes through as much as 162°.

- **While a machine or a building is drawn**, and for 100 frames after, its parts are moved
  every frame. The player sees them turn smoothly.
- **After that** they are moved only when a new step starts. An unwatched rotor jumps 162° at a
  time, and so do the faces that others can walk into.

**The machine the player looks out of gets one thing more.** Its hit points and its power are
worked out every frame. For every other machine that happens about four times a second.

openparkan moves every part in every frame, seen or not.

## What isn't known

- What the S-6f was meant for. It is a whole unit in one piece, with a turret and two guns of
  its own, and no robot, mission or program of the game uses it.
- Whether the chassis without a price were always meant for the missions alone.
- Three places in the game might also keep a machine's parts moving smoothly when it is off the
  screen. Nothing suggests that they do, but they were not followed to the end.
