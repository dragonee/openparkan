# The target panel and the player's own unit

Two panels stand in the bottom corners of the screen while you drive a machine. The
left one is about your target and the right one about yourself. Each shows the machine
itself in the middle of a green dial, coloured by how damaged it is, with its health,
its battery and its shield drawn round it and its name underneath. The target also gets
a square frame round it in the world.

The proof behind this page is in [evidence/target-panel.md](evidence/target-panel.md),
under the same headings.

## What the panels show

| | what it tells | where it is |
|---|---|---|
| the small machine | which part is damaged, by its colour | in the middle |
| the teal arc | health | on the panel's inner side, toward the middle of the screen |
| the orange arc | battery | on the panel's outer side |
| six segments, red to green | what is left of the shield on each side | round the machine |
| the name, and a line under it | who it is, and what it is doing | at the bottom |
| the distance in metres | how far away it is | in a black box, on the target's panel only |

The two panels mirror each other, so the health arcs face each other across the screen
and the battery arcs run down its edges. A small icon beside each arc marks which is
which.

**With no target** the left panel keeps its dial, its two icons and an empty name box.

What a panel shows depends on what the machine has. In Mission 01:

| | health | battery | shield |
|---|---|---|---|
| the hero | yes | yes | six segments |
| the three machines *MFW-1*, *TFW-2* and *TSW-1* | yes | yes | six segments |
| the target dummies | yes | an empty arc | none |

## Health and battery

**Health** is the whole machine's: the hit points left in all its pieces together, out of
what they had when it was whole ([26-damage](../26-damage/life.md#hit-points)). The arc
empties from the top.

**The battery** is the charge in all its batteries together, out of what they can hold.

- A machine with no battery shows an empty arc.
- Some batteries never run out, and their arc is always full. Animals, bunkers,
  generators and *Tiny Towers* have one
  ([23-economy](../23-economy/power.md#batteries-that-never-run-out)).

**Two spoken warnings** go with your own panel. One plays when your health is under 20%
and the other when your battery is. Neither is repeated within 20 seconds.

## Shields: six sectors

A shield has six sides, each with a store of its own
([26-damage](../26-damage/shields.md#six-sectors)), and the panel has a segment for each.
A segment is green when its side is full and turns to red as it empties.

| segment | side of the machine |
|---|---|
| the outer one at the top | top |
| the inner one at the top | front |
| left and right | left and right |
| the inner one at the bottom | back |
| the outer one at the bottom | underside |

**They are the machine's own sides.** The target's front is the inner segment at the top
whichever way the target is facing. The segments are not mirrored between the two panels
either.

The colour counts more than what is left in the store. It also drops when the machine is
short of power and its deflector gets less than it asks for, and, it seems, when the
deflector is damaged.

**No segments** means no working shield: it takes a shield generator and a deflector, and
without both nothing is drawn. Buildings have shields as well, and 61 of the 76 kinds of
building carry both parts. In the recordings the Small Bunker, the Medium Factory and the
Small Outpost show all six segments, and the Small Generator and the Teleport none.

## The unit in the middle

The picture is a live view of the real machine through a camera of its own.

- **You see yourself from behind**, the way you are facing.
- **You see the target from where you stand**, so the side in the picture is the side
  turned toward you. A building is never shown from below.
- **The camera moves with the machine** and keeps it the same size, filling about four
  fifths of the view. A running machine stays in place with its legs moving.

**Each part is coloured by its own hit points**, from green when it is whole to red when it
is destroyed. So the picture tells you which piece is about to go.

**The machine is drawn from a simplified model**, coarser than the one in the world. In a
building the rooms are left out: the Teleport's picture has its arch and its tower, but not
the chamber under the ground.

## How the unit is lit

The picture has no textures and does not take the light of the place the machine stands in:
neither the sun nor any lamp or effect reaches it. Every machine carries two lights of its
own that shine in this picture only. They turn with it. The main one falls on its right, its
back and its top, and a weaker one on the opposite sides. The game sets the pair up twice for
every machine and building in a mission, so they shine twice as strongly as one pair would.

Two things from outside still show:

- **The time of day.** The sky sets a colour for each hour, and no surface that takes light
  is drawn darker than that ([10-sky](../10-sky/colour-and-fog.md#the-scene-colour)). The
  green of a sound part has no red or blue of its own, so the sky's shows through. On one
  mission the same machines look tan and cream by day and mint by night.
- **Camouflage.** A camouflaged machine
  [takes on the material of the floor under it](../07-objects/camouflage.md#what-a-camouflaged-machine-wears), and
  its picture takes the light as that floor would. When the camouflaged hero stands in the
  Teleport's pod room, whose floor gives back no light, his
  [picture goes flat](../10-sky/colour-and-fog.md#the-heros-picture-in-a-pod-room).

## Name and status

**A robot's name is a code, a number and a word**, such as *MFW-1 Warrior*. The three
letters are its size, its chassis and its job:

| | letters |
|---|---|
| size | **T** tiny, **S** small, **M** medium, **L** large |
| chassis | **F** flying, **S** walking, **W** wheeled, **T** tracked |
| job | **W** warrior, **B** builder, **T** transport, **C** command center, **H** hero |

There are two more chassis letters. *A* belongs to a worm, which no shipped chassis is, and
what *U* stands for is not known.

**The number counts the clan's units** in the order they were named, and every unit counts,
whatever it is called. In the recordings the hero is the first of the player's clan, so his
first wingman is number 2.

**Three kinds of unit have a plain name instead**: the hero is *Human*, an animal is
*Animal*, and a robot whose battery never runs out is *Tiny Tower*. Every *Tiny Tower* is a
warrior on the Small Tower chassis. There are 28 of them, in seven missions.

**A building is named by what it is and how large**, such as *Small Mine*, *Large Factory*,
*Enhanced Res. Center* or *Light Tower*. Ruins, bridges and teleports have one name each at
every size.

**The line under the name** depends on whose the unit is:

- **One of yours** shows the order it is carrying out, in brackets: *[following]*,
  *[searching]*, or *[no order]* ([31-packages](../31-packages/orders.md#the-orders)).
- **Anyone else's** shows *Dangerous!* in red if it has a working gun whose last round
  carried 10,000 points of damage or more. A raider with two missile launchers of 60,000 a
  round is marked so.
- **The hero and buildings** show nothing there.

## The distance, and the frame round the target

**The distance** is a straight line from the middle of your machine to the middle of the
target, height included, in whole metres.

**The frame** is a square outline round the target, in the same colour as everything else the
game marks of that clan ([25-sensors](../25-sensors/)).

- When the target comes into view, the frame starts as a large square in the middle of the
  screen and closes in on the target over one second.
- After that it follows the target. It grows as you come nearer and as you zoom in.
- For its size, a unit gets a frame three times as large as a building does.
- On a 640 × 480 screen it is never smaller than 10 pixels across or larger than 440.
