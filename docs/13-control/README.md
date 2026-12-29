# The controller file, `.ctl`

A model says what a thing looks like. Its **controller** says what the thing does: how fast it
goes and turns, which parts it has, what plays when a foot lands, and what happens when it
catches fire. Robots, buildings, guns, turrets, rounds, trees and stones have one, and so does
the game's flying camera.

This page is about what the file decides. How a machine moves by it is in
[24-motion](../24-motion/). The proof is in [evidence.md](evidence.md), under the same headings.

## What is in the file

The game ships 531 controllers, in ten archives:

| for | archive | files |
|---|---|---:|
| parts fitted inside a machine | `intsys.rlb` | 128 |
| guns | `guns.rlb` | 124 |
| trees, stones and other scenery | `static.rlb` | 81 |
| rounds | `weapon.rlb` | 66 |
| turrets | `turrets.rlb` | 58 |
| buildings | `fortif.rlb` | 30 |
| chassis | `bases.rlb` | 24 |
| parts bolted on outside, such as deflectors | `parts.rlb` | 13 |
| animals | `animals.rlb` | 5 |
| others | `system.rlb` | 2 |

A file has room for six things, in this order:

1. **Numbers**: top speed, turn rate, payload and the like.
2. **States**: the pieces of movement the machine plays, such as standing or walking, and what it
   costs to go from one to another ([24-motion](../24-motion/states.md)).
3. **Channels**: the pieces of the model that move by themselves, such as a door's leaves or a gun's
   barrel, and how fast.
4. **Components**: the list of parts.
5. **Occasions**: which list of actions to run as the thing appears, as it catches fire, and so on.
6. **Lists of actions**.

**A robot is one controller made of several.** The chassis's is loaded first, and those of its turret
and guns are added to it. Where two of them have a list for the same occasion, the first one loaded
keeps it, so a gun cannot change the dust the chassis raises. The list for appearing is the
exception: each part runs its own.

## The numbers at the front

There are 27 numbers. A file that leaves one alone carries the game's usual value for it.

| what it sets | the usual value |
|---|---|
| **acceleration**, along each axis; the game uses twice the figure | 2.5 |
| **lowest speed** forward that the AI asks of it | 0 |
| **top speed**, along each axis, in m/s | 0 |
| **turn rate**, about each axis | a whole turn a second |
| **righting**: how much of its tilt the hull takes back at each step | all of it |
| **the most it leans**, about each axis | a whole turn, which is no limit |
| **how long it lies there** once it is dead | no time; on others 1, 2 or 5 s |
| **whether steep slopes brake it** | no; on 16 files yes |
| **payload**, in kg | no limit |

The figures for the three axes are nearly always the same. One that differs is the flying camera's
turn rate, ten times slower about one axis than about the other two.

On a round, two more have a meaning. One is its **range**. The other marks what kind of round it is:
whether it is guided, whether its gun starts out selected, and whether the AI minds how far off the
target is ([29-weapons](../29-weapons/)).

These figures are for a machine that is whole and empty. The engine, the load and any damage bring
its speed down ([24-motion](../24-motion/speed.md)). What a machine weighs is not among them. It is
added up from its parts.

## Leaning

A state can lean the body forward and back, or from side to side. It says what the lean goes by: how
fast the machine turns, how fast it goes, or how hard it speeds up. The number at the front says how
far it leans when that is at its fullest.

Only 16 controllers have a state that leans:

| | nose up and down | side to side |
|---|---|---|
| eight flyers and one animal | with climbing and diving | into a turn, by up to 44° |
| the wheeled and tracked chassis | as it speeds up, by 9° to 14° | out of a turn, by 1° to 6° |
| the Tiny Helicopter | with its speed ahead | with its speed sideways |

What that looks like, and how a machine straightens up again, is in
[24-motion](../24-motion/speed.md#the-hull-leans-and-rights-itself).

## The parts list

The files list 1,066 parts between them. Each entry says:

- **what kind of part** it is, and up to sixteen figures whose meaning goes by the kind;
- **which piece of the model it sits on**. The part gets weaker as that piece loses hit points;
- **the state it starts in**, on or off for instance;
- **its power**: what it uses a second, or what a battery gives;
- **what it sends out**, such as a gun's round;
- **which channels it moves**;
- **a label**. On a chassis these are the slots for its internal parts
  ([28-chassis](../28-chassis/)).

| part | what its entry settles | more in |
|---|---|---|
| gun | its round, its energy and its timing | [29-weapons](../29-weapons/guns.md) |
| turret | how it is mounted, and what turns and tips it | [30-turrets](../30-turrets/) |
| camera | the view; the figures are the same on all 61 | [30-turrets](../30-turrets/) |
| engine | its share of the chassis's top speed | [24-motion](../24-motion/speed.md) |
| radar | its range, how often it looks, and what it is sensitive to | [25-sensors](../25-sensors/) |
| detection shield | how well it hides the machine, and its camouflage | [25-sensors](../25-sensors/) |
| fight shield, deflector, armour, repair unit | how much each stops or mends | [26-damage](../26-damage/) |
| seeker, in a guided round | how far and how wide it sees | [29-weapons](../29-weapons/rounds.md) |
| battery | what it holds | [23-economy](../23-economy/power.md) |
| a building's efficiency | how fast it works | [23-economy](../23-economy/power.md) |
| door, and the pod that captures a building | what moves | [24-motion](../24-motion/buildings.md) |
| wheel, track, rotor | what turns it | [28-chassis](../28-chassis/) |

**Wheels and tracks turn by the machine's own movement.** Each side goes at the forward speed, plus or
minus half the turn, so the two sides run at different speeds in a bend. Other pieces follow one thing
only. The engines and wings of four flyers move with the speed ahead, and the steering wheels of two
chassis with the turn.

**A part can be switched while the game runs**: by a key of the player's, by the AI, by a building at
work, or by itself. A detection shield answers to three of them: the player's `H`, two settings the AI
uses, and the shield's own, for when it runs short of power.

A few of the figures are read by nothing in the game, three of the camera's six among them.

## Lists of actions

The game runs a list of actions when:

- the thing appears;
- it enters a state;
- a foot lands;
- the kind of ground under it changes;
- a gun fires, or some other part starts or stops;
- a round hits, reaches the edge of the map or comes to the end of its range;
- the thing catches fire, or the fire goes out;
- a building reaches a stage of its construction.

An action can:

- **make an effect**, on one piece of the model or on points of it. About half of all actions do;
- **start** an effect, **switch** it on or off, or **delete** it;
- **stop** the thing dead, which is the first thing a round does as it ends;
- **remove** it without an explosion, or **kill** it so that it explodes;
- **blow up one piece** of it;
- **set it going**, as a missile is sent straight ahead;
- on a building site, **hide or show** the building, **set it down** on the ground, or **destroy** the
  units, trees and stones that stand there ([32-builder](../32-builder/)).

What the effects themselves are is in [11-effects](../11-effects/running.md).

**An action can have a condition**: the kind of ground the machine stands on, or whether it is
burning. Several can be put together so that the last one runs only if none of the others did. Only 37
of the 2,925 actions have one. The hero's footsteps are the clearest:

| he steps on | what plays |
|---|---|
| metal | the metal step |
| stone | the stone step |
| two other kinds of surface | a step for each |
| grass, or anything else | the grass step |

**A lamp faces the way its point does.** The point it is fixed to has a direction, and the lamp's glow
bulges out along it, off the surface. The length of that direction sets the size. It is 1 on all of
them but one: the ball on the Small Generator is made nine times its own size.

## What starts when a thing appears

The list for appearing makes the effects the thing carries. Some start at once and some wait.

**On a building** these are its lamps, the screens inside, the smoke of its chimneys, the sounds of its
doors and the glow over its docks. The Large Factory makes 17 lamps, 22 screens, 2 dock glows, 3 smokes
and 6 door sounds, besides the dome that covers it while it is built.

**A deflector on a building** brings its own: a jagged blue streak with a spark at each end, a blue light
and a hum. That light is the blue-violet on the Main Teleport's mast and on a factory's roof.

**On a robot** they are its lamps, its radar light, a flyer's jets, the sounds of its engine and its
steps, its dust and its damage smoke. The smoke is made switched off and waits until the machine burns.
The dust and the engine sounds go by the machine's speed or its turning, whichever is nearer to the
limit in the file. A machine slowed by its load never gets that far.

**On trees and scenery**, 222 objects in 18 missions have something: burning plants, volcanoes, smoke
stacks, the markers of a route, and the lamps of the farm in The Prologue.

**An effect goes out with the piece it hangs on**, as soon as damage changes how that piece looks.
About half of the game's effects are marked to go on regardless.

### The glow of a dock

A dock's glow is switched by a small part that the building's work controls:

| place | it glows while |
|---|---|
| a dock | a unit of the building's clan or of an ally stands there, whether or not it needs anything |
| where ore is loaded or unloaded | a transport or a builder of the building's clan stands there |
| the field of the Main Teleport | a clan holds the teleport and all its generators; nobody need be there |

It swells and fades every three seconds. When the unit leaves, it stops at once, wherever it has got
to. Only in the first three seconds does it finish what it began. The red light on a machine in an
indoor dock is not this glow but [the room's own](../24-motion/rooms.md#how-a-room-lights-a-unit).

### Where a door's sound comes from

A door's sounds play at the point its piece of the model is measured from. On many buildings that point
is nowhere near the door itself:

| door | how far away its sound is |
|---|---:|
| mines, warehouses, towers, the Small Bunker, the Small Generator | up to 1.5 m |
| the Large Factory's entrance | 8 m |
| the research centres | 15 m |
| the entrances of the other two factories, and the other bunkers | 19 to 21 m |
| the side doors of all three factories | 31 m |

So a factory's side door plays at a sixth of its loudness for someone standing in the doorway, and can
hardly be heard.

## Feet and wheels

A state lists the points where the machine touches the ground: feet, legs or wheels. The points are the
same in every state, but each state says three things about them.

**Whether the point must be whole.** Some states fit only while a leg is there, and some only once it
is destroyed. That is how four walkers come to limp when a leg is shot off: the Small, Medium and
Large Walking Chs and the Transformer.

**Which points hold the body up**, and which pieces are laid flat along the ground
([24-motion](../24-motion/ground.md#feet-and-wheels)).

**What plays when a foot lands.** The game does not measure the foot's distance from the ground for this.
It goes by the animation:

1. As the machine is made, each state is looked at once. If it ends with a foot within 10 cm of its
   standing height, that state plants the foot.
2. A foot lands when the machine goes from a state that does not plant it to one that does.
3. The foot's list of actions runs, and picks the step by the ground.

The sound follows about 50 ms later, at the foot. How far it carries depends on whose foot it is:

| | full loudness up to | heard up to |
|---|---:|---:|
| the hero | 1 m | 50 m |
| the hero, on metal | 2 m | 60 m |
| robots | 10 m | 80 m |
| the Transformer | 15 m | 350 m |

## Burning

A badly damaged thing catches fire and burns out ([26-damage](../26-damage/life.md#burning)). Its
controller can have a list for catching fire and another for the fire going out, and 32 files do. The
first switches effects on, smoke on machines and flames on plants, and the second switches the same
ones off.

| | it burns when |
|---|---|
| a machine with two or more legs, wheels or tracks | the life left in them adds up to no more than half their number, less one: two wheels' worth out of six, or nothing out of two |
| the hero, a building, any other machine | it is under a fifth of its hit points |
| a tree or a stone | it is under three tenths |

From then on it loses each second a tenth of the hit points it had as it caught fire. The pieces go one by
one, the main one last, and the fire keeps the thing's own repair unit switched off. Where the hit
points decide, the fire goes out only once the thing has more of them than when it caught.

The game looks at this about four times a second, and only when some hit points have changed.
Rounds never burn, and nothing happens to a thing that is invulnerable.

## Who controls the object

The game tells every object who is in charge of it:

| | what follows |
|---|---|
| **the AI, here** | the AI drives it |
| **the player, here** | the player's keys reach it. If he drives all of it himself, [the hull follows the turret](../30-turrets/) |
| **another computer**, in a network game | the ground does not move it here, damage to it is put back, and it has no camera unless it is a building |

In single play every object starts out in the AI's hands. Two things hand one to the player: taking over
a robot with *Manual* or *Gunner*, and choosing *Manual* on a tower
([40-command-mode](../40-command-mode/)).

## What isn't known

- What a few of the numbers at the front are for: a pair that is zero in nearly every file, one that is
  usually −1, and, on anything but a round, the marks kept together in a single number.
- What the figures that nothing reads were meant for: three of the camera's, one on some flyers' moving
  parts, and two on the hero's arms.
- How a dock's glow ends is known from the code. The one visit on film fits it but does not time the
  three seconds, and no recording shows an ore place with a transport on it.
- Whether a cockpit is lit by its own machine's lamps at night, as the code has it. No recording of a
  unit driven at night has been looked at.
