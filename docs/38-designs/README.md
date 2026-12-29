# Warbot designs

A design is the plan of a warbot: a chassis, a turret, its guns and their ammunition,
and the parts inside. The player makes one in the warbot constructor that a factory
opens. This page says which parts it offers, what fitting one does, and where every
number it shows comes from. The screen itself, with its pages and buttons, is
[37-designer](../37-designer/).

The proof behind this page is in [evidence.md](evidence.md), under the same
headings.

## Which parts are offered

**Every place on a robot is labelled with the parts it takes**, by kind and by size:

- **A turret socket** takes the turrets of its size. A flyer's takes those that hang, and
  the other chassis' those that stand.
- **A gun socket** is one of four kinds. One takes cannons and their like, such as flame
  throwers. One takes the other weapons, such as rocket launchers. One takes both. The
  fourth takes only the module of a [builder](../32-builder/).
- **A slot inside** takes one kind of part, such as an engine or a battery
  ([28-chassis](../28-chassis/README.md#the-slots-for-parts)).

Each page of the constructor lists the parts that fit the chosen place, and only
those the clan has [researched](../16-research/). It never shows a part that is still
to be researched, and it takes no notice of the price.

| page | what it lists |
|---|---|
| chassis | every size up to the factory's own: tiny and small at a Small Factory, medium too at a Medium one, all four at a Large one |
| turrets | what the chassis's socket takes |
| weapons | what the turret's socket takes; where it takes both groups, cannons come first |
| armour, internal systems, ammunition | what the slot takes |

A page holds at most 64 parts. The hero's chassis is never offered.

On Mission 02 the player has 32 parts to work with: one chassis (the Large Flying L-2f), one
turret, two guns and their clips, the large internal parts in marks 1 and 2, armour in marks
1 to 3, and six brain modules that no page lists.

A setting in `Iron_3D.ini`, `FULL_RESEARCH_TREE`, makes the constructor offer everything,
researched or not. The shipped file does not have it ([22-settings](../22-settings.md)).

## Fitting

**Choosing a chassis starts the design, and fills it.** Every slot inside gets the basic
version of its part, provided the clan has it. A turret comes with its radar and its
deflector in the same way, and a gun with a clip. That is why the Large Flying
chassis reads 26 t as soon as it is chosen, though its body weighs 10.

From there:

- **A part chosen for a filled slot replaces the one in it.** This goes for the
  armour, the parts inside and the clips.
- **A turret or a gun is never replaced.** The old one has to be taken off first.
- **Clicking another chassis does nothing** once a design exists.
- **Nothing can be the wrong size or kind**, because a page shows only what the place takes.

## Taking a part off

Everything that hangs on a part goes with it:

| taken off | what goes too |
|---|---|
| the chassis | the whole design, and the constructor starts afresh |
| the turret | its radar and deflector, and every gun with its clip |
| a gun | its clip |
| a part inside, or a clip | nothing |

So a design never has a gun without a turret, or a clip without a gun.

## Accepting a design

A design can be accepted when it has a turret and some payload to spare. Guns are not
needed.

The weight line turns red when nothing is left to spare. The box rounds to whole tonnes, so
two designs can both read *0 t* and only one of them be accepted: in a recording *65 / 0 t* has
0.47 t left and is allowed, and *66 / 0 t* is red and refused.

Saving a design has no such conditions.

## The unit box

The box beside the model shows five figures. The game takes them from the model on the screen,
with the same code that later runs the robot.

| line | what it is |
|---|---|
| Weight | the whole robot, and what it could still carry, in tonnes. The chassis's own body does not count against the payload |
| Max. speed | how fast it goes with this engine and this load, in km/h |
| Defence | how much its body and its shield can take, in percent |
| Offence | how much damage its guns do in a second, in percent |
| Sensor range | the range of its radar in metres, and 0 without one |

**Speed.** The chassis has a top speed. The engine multiplies it, by 0.7 for a mark 1
and 0.8 for a mark 2, and the load takes up to half of the rest:

```
speed = top speed × engine × (1 + spare payload ÷ payload) ÷ 2
```

It is never more than the chassis's top speed ([24-motion](../24-motion/speed.md)).

**Defence** adds two things:

- the hit points of the body, divided by the share of a small hit that the
  [armour](../26-damage/life.md#armour) lets through. The body here is one piece of the robot
  and not all of them together;
- what one side of the [shield](../26-damage/shields.md) can hold, times the first figure of the
  deflector. This counts only when both the shield generator and the deflector are fitted.

**Offence** is the damage of each gun's round times the rounds it fires in a second, added up
over the guns. With a clip fitted, the round and the rate are the clip's.

**The percentages** run from 0 to a ceiling written in `Iron_3D.ini`: 24,400 for defence and
6,550 for offence. Anything over that shows 100%. With `NORMALIZE` set to 0 in the same file the box
prints the raw numbers.

This is the box in a recording of Mission 02, as the player builds a large flyer:

| what is fitted | weight and spare, t | km/h | defence | offence | sensors |
|---|---|---:|---:|---:|---:|
| the chassis and its basic parts | 26 / 39 | 66 | 12% | 0% | 0 m |
| a Large Battle Turret | 37 / 28 | 58 | 23% | 0% | 350 m |
| two rocket launchers and two flame throwers | 58 / 7 | 43 | 23% | 25% | 350 m |
| armour mark 3 | 62 / 3 | 40 | 27% | 25% | 350 m |
| mark 2 of everything inside | 66 / 0, red | 44 | 28% | 25% | 400 m |
| one flame thrower taken off | 59 / 6 | 48 | 28% | 17% | 400 m |

The last is the design the player accepts.

## A part's box

A part has a box of its own. Which lines it has is written in the
[research tree](../16-research/README.md#the-file), and the values come from the part itself,
as new. Every number is printed with one decimal.

| figure | parts that have it | examples |
|---|---|---|
| weight | chassis, turrets, guns, engines | Large Flying chassis 10.0 t, Large Battle Turret 5.0, Large Rocket launcher 2.8 |
| payload, top speed | chassis | 55.0 t and 110.0 km/h for the Large Flying |
| wattage | guns: the energy of one shot; other parts: their power | launcher 0.2, Large engine mark 1 4.5 |
| rate of fire | guns | launcher 1.3 a second, flame thrower 0.7 |
| range, damage | guns | launcher 250.0 m and 225.0, flame thrower 200.0 m and 790.0 |
| blast, rounds | clips | 300.0 rounds |
| power | engines | 3.1 for the Large engine mark 1: its 4.5 times its strength, 0.7 |
| capacity, throughput | batteries: what they store, in thousands, and their power | |
| regeneration | shields and repair units | 60.0 hit points a second |
| strength | shields | 3,500.0 hit points |
| efficiency | deflectors | 85.0% |
| density | armour | mark 1 17.5 kg for a square metre, mark 2 22.5 |
| sensor range | radars | 400.0 m |

**A clip's blast can mislead.** It is how far the round's explosion reaches, but 14 kinds of
clip whose rounds hurt only what they hit still read 1.0 m. The packs of winged missiles read a
little more than their explosion's radius, 60.7 m for 60 and 45.5 for 45, because the
figure counts from one piece of the missile to the far edge of another's blast.

## The name

The title over the box, *LFW-X Warrior*, is put together from the design:

| place | says | letters |
|---|---|---|
| first | the size | T tiny, S small, M medium, L large |
| second | the chassis | F flying, S walking, W wheeled, T tracked |
| third | what it is for | W warrior, B builder, T transport, C Comm. Center |
| after the dash | its number | X while it is a design |

**The turret decides what a robot is for** ([30-turrets](../30-turrets/)). Before it has one, the
Large Flying chassis reads *LF?-X Unknown*.

**A robot gets its number when it is built.** It is one more than the count of units its clan
has named so far, and everything counts, the hero too. So the first robot the player builds on
Mission 02 is *LFW-2*.

## The files

Designs are kept as `.dat` files in the game's `units` folder:

| file | written by |
|---|---|
| `temp_unit.dat` | the constructor, when a design is accepted |
| `<name>.dat` | the player, saving a design |
| `view_unit_N.dat` | the factory with number *N*, as a copy of the design it is given |
| `bld_unit_N.dat` | the same factory, when it can start building it |

**Loading does not list every file.** It leaves out the constructor's and the factories' own, and
any design that is too big for this factory or has a part the clan has not researched.

The files have the same layout as the robots the game ships
([07-objects](../07-objects/files.md)). The kind of robot comes first, then a record for each
part. A part is followed by what is fitted in it, the slots before the sockets: the chassis,
its engine and the rest, then the turret, its radar and deflector, and each gun with its clip.

## The price

A design costs what its parts cost to build, added up, the chassis included. There is a sum in
ore and one in power, and both come from the clan's research tree. The factory then divides the
ore by its own [efficiency](../23-economy/ore.md#what-a-warbot-costs-to-build), so a bigger
factory pays less.

The large flyer accepted on Mission 02 adds up to 411 ore and 226.5 power.

If any part is not researched, the factory refuses the design with *"Technology to create ..."*.
Only a [free bot](../23-economy/ore.md#free-bots) is let through.

## What isn't known

- **How the game rounds a figure that falls exactly on a half.** The box is taken to round to
  the nearest even number, as the program's settings suggest. No recording shows such a case.
- **The constructor's other two layouts**, one for buildings and one for animals. Nothing in the
  game opens them, so this page describes only the one for robots.
