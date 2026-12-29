# A building's rooms

The game draws a building piece by piece: from outside its shell, and of its
rooms only those behind a doorway that is near enough and not shut. That is why a far
doorway can look like a black wall. The rooms also light whoever stands in them, so a
machine on an indoor dock turns red.

The proof behind this page is in [evidence/rooms.md](evidence/rooms.md), under the
same headings. Doors, floors and the control pod are in
[buildings.md](buildings.md).

## What is drawn, from outside and from inside

A building's model is made of one or more pieces of outside and a number of rooms.
In each frame the game draws:

- **seen from outside:** the outside;
- **seen from inside:** the room the camera stands in, and any other whose bounds are
  within a metre of it;
- **then, in both cases,** the room behind every doorway it has just drawn, the
  rooms behind that room's doorways, and so on, each room once.

The outside, looked at from a room, is drawn in the same way: through a doorway that
leads to it.

A doorway is not a window frame. Once it is drawn, the whole room behind it is
drawn, and not only the part that shows through.

**Only a camera on a unit counts as inside.** That is the cockpit's view and the
outer camera that follows a unit. The command view, the second camera, the briefing
and the view through a tower's or a bunker's own guns always draw a building as seen
from outside, wherever they stand.

## What a doorway shows

The openings between rooms, and from a room to the outside, have flat panels across
them, and each panel knows which room lies beyond. The signs on the walls are panels
of the same sort. There are three kinds:

| panel | how it looks | the room beyond is drawn |
|---|---|---|
| doorway | clear up to 75 m away, then darker, and solid black from 95 m | up to 95 m away |
| open doorway | always clear | always |
| green sign | clear within 4 m, then stronger, and at its full from 36 m | always |

So the black in a far doorway stands in for a room that has been left out.

**Zooming in moves these distances out.** They are for the normal view. Zoomed
right in, a doorway goes black only from 618 m. The 75 and the 95 are
[render settings](../10-sky/), `PortalNearDist` and `PortalFarDist`.

**The green signs** carry arrows and pictograms, and are the ones *"follow the signs
to the main engine room"* speaks of. In a recording, at the foot of the Large
Factory's stairs, green arrows stand on both walls and a green band at the far end
of the ramp.

## Shut doors

**A shut door hides the room behind it at any distance**, and the black panel is
left out with it. So a door is seen from however far away: in a recording, a
Research Center's from about 220 m.

Every door stands in a small room of its own, with a doorway on either side of it.
Both doorways are tied to the door, and in a double door to both leaves. While the
door is fully shut, neither doorway is drawn, and so neither is the room beyond. As
soon as the door starts to move, they work as any other doorway does.

The door has to be whole for this. One that shows damage hides nothing. Signs and
open doorways are never tied to a door.

## Black patches that are not doorways

The models hold 57 patches of the same black that are not doorways at all. Nothing
in the game leaves them out, so by its code they are drawn, as plain black.
Some are slivers of 10 to 60 cm². The larger ones are:

- **on damaged buildings**, one patch of 10 to 110 m² on each of the three mines,
  the three stores and two of the factories;
- **on buildings seen from far off**, in the simpler models used there: among them
  squares 11.5 m across on three factories, where the full model has its side
  doorways;
- **on two kinds of tree**, a black pyramid at the foot, up to 1.28 m across.

No recording looked at shows the trees' patches.

## How a room lights a unit

A room's own light is painted onto its walls, and paint cannot light a machine that
walks in. So a building with rooms carries its glowing floors, ceilings and lamps a
second time, as lights that fall on units and on nothing else.

- **They light any unit standing on the building**: the hero, a warbot or an
  animal, whatever its clan. A unit on open ground gets nothing.
- **The light is steady**, and makes no sound. It is not the glow of a dock at
  work, which sweeps over the unit on top of it.
- **A bigger lamp gives more light, and a nearer one much more**: at twice the
  distance, a quarter. It also counts how squarely the lamp and the machine's side
  face each other. A side turned away gets a tenth.
- **Walls do not stop it.** Every lamp in the building counts, whichever room it is
  in, so a little comes through from next door.

How strong it is shows in a recording of the hero running down a corridor of an enemy
Light Tower to its dock. The red on his cockpit's shell climbs, while the green and
the blue stay where they were:

| to the dock | red on the shell, of full |
|---:|---:|
| 12 m | 34% |
| 8 m | 45% |
| 6 m | 67% |
| 4 m | 83% |
| 1 m | 96% |

No recording looked at has a warbot on an indoor dock. By the game's code it is lit
like the hero.

## The colour of each room

Rooms are marked by colour, and a unit takes the colour of the one it is in:

| room | colour |
|---|---|
| indoor dock | red floor and ceiling, with yellow lamps |
| a generator's dock | a darker red, with red lamps |
| control pod room | light green floor and ceiling, with red lamps |
| a generator's pod room | dark green, with green lamps |
| where the main teleport, or the large ruin, sets you down | near white and blue |
| halls, stairs and corridors | white, blue, green or yellow |

Outdoor docks, the ore places and the main teleport's entrances have no lamps of
their own. A unit there gets only what comes through from the rooms. The Outpost, the
bridges and the small ruins light nobody.

## The ways through the Large Factory

For the AI, a building holds a net of points to walk along
([routes.md](routes.md#ways-into-and-through-a-building)). The Large Factory's is in
three parts that do not touch: the forecourt and front entrance, the rear, and the
inside with the control pod.

**So the AI does not reach the pod by the front door.** A unit sent there from the
forecourt should go off the building, round it over open ground, and in at the
side. That is worked out from the net, not seen. The inside has three ways in:

| way in | to the pod | for |
|---|---:|---|
| west side door, low | 115.5 m | walkers and flyers |
| west, above it | 161.4 m | flyers only |
| east | 170.3 m | flyers only |

The hero in the recording takes the west side door too.

**There is a way through on foot from the front**, about 240 m long and over a
gallery, for a machine that can take steps of up to 0.6 m. With steps of 0.3 m
there is none. The AI's net does not have it, and the recording does not take it.
