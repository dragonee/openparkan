# Inside buildings

A building is entered by walking into it. Its own model is the floor and the
walls, its doors open by themselves for whoever comes near on the building's
floor, and somewhere inside most of them is the **control pod**: stand on that
pad until it has opened, and the building is yours.

The proof behind this page is in [evidence/buildings.md](evidence/buildings.md),
under the same headings. What the rooms look like, and how they light a unit, is
in [rooms.md](rooms.md).

## Walking into a building

**A unit standing on any part of a building belongs to that building**, on a
forecourt or an outside ramp as much as in a room. Everything else
follows from that:

- the building's doors notice it, and so does its pod;
- the building's walls push it, and it collides with the other units there;
- it is off the building again as soon as the landscape is the nearer ground.
  Nothing else is needed to leave.

So a door should not open for a unit that is close to it but still on open ground.
That is inferred, not seen.

Two buildings of Mission 02, *The Constructor*, show how much they differ:

| | Large Factory | Outpost |
|---|---|---|
| ways in | a front door and two side doors | no doors: a ramp at each end of its hall |
| floors | entrance hall at ground level | hall 1.9 m up |
| the pod | 12.4 m down | 0.5 m up |
| captured, once the pod starts to open, after | 4.5 s | 3 s |

**Low ceilings do no harm.** Mission C02 M03 puts a medium walker in a Small
Warehouse 6.3 to 7.5 m high, where it only just fits, and the recording shows it
standing upright throughout. If a ceiling does press a machine down, the ground
lifts it back before the frame is drawn.

## Doors

**Every door starts shut, and opens for anyone.** It does not ask whose unit it
is, so a neutral building lets the hero in as readily as his own. The game's code
can lock a door, but nothing in the shipped game does.

How near is near depends on the unit's size and the door's. For the hero it is
about 5 m from the door of a Small Bunker.

1. A unit on the building comes within reach, and the door starts to move. The
   Large Factory's doors take 2.5 s, the Small Bunker's 4 s.
2. **While it moves it is still a wall.** Some doors sink into the floor and some
   slide aside, and the leaf blocks the way wherever it has got to. After nine
   tenths of that time it counts as open, and lets every unit through.
3. It stays open while a unit is in reach, and for at least 5 s.
4. Then it closes. A unit that comes near while it is closing opens it again.

The AI's units do not depend on this. The route a unit is given through a
building opens the doors that stand on it ([routes.md](routes.md)).

**A sinking door can carry a large walker.** The top of the leaf counts as floor.
In openparkan a large walker that reaches the Large Factory's front door half
sunk is lifted 5.6 m onto it and rides it down for about a second. By its code, the
game would do the same.

How wide the doors are, and which units pass them, is in
[collision.md](collision.md#which-doors-a-unit-fits-through).

### Shooting a door open

A hit on a door opens it, from any range and whoever fires, as well as damaging
it. Nobody is holding a door opened this way, so it shuts 5 s after it has opened
unless somebody comes near.

It is quicker than walking up. In the recording of Mission 03 the hero shoots both
of the doors he uses:

| door | hit from | sooner than walking up, by |
|---|---|---:|
| Small Generator | about 10 m outside its reach | 0.7 s |
| Small Bunker | about 21 m up the ramp | 1 s |

**A door can also be destroyed.** Doors have 3,500 to 100,000 hit points of their
own. Once one is gone, the way through stays open.

## The ground inside a building

**There is no landscape under a building.** Placing a building cuts it away, so
inside, the building's floors are the only ground. That is how a pod can lie 12 m
below the surface.

| | stops a walker | stops a flyer |
|---|---|---|
| a wall | yes | yes |
| a floor, a ramp or stairs | carries it, and never pushes it | yes |
| a door that is not fully open | yes | yes |
| an open door | no | no |
| the face across a doorway, or a green sign between rooms | only big machines at narrow ones | the same |

**Floors do not push walkers.** They only hold them up. If they pushed as walls
do, every ramp would shove the hero back down it.

**Slopes inside do not slow anyone.** The stairs to the Large Factory's pod are as
steep as 30°. A hillside like that would hold the hero to about half his speed;
in a building he climbs at a walk ([ground.md](ground.md)). No limit on the height of
a step has been found.

**Flyers use the doors and the stairs too.** Floors push them, so they cannot drop
through one. The AI's flyers follow the same way in as its walkers: in at an
entrance, through the doorways and down the stairs. In the recording of Mission 04
a helicopter takes a Large Factory like this in 23.5 s.

**Doorways have a face across them that you pass straight through.** So do shots.
Only [large machines at narrow doorways](collision.md#how-the-push-is-worked-out)
are stopped. Some of these faces are never seen. The others are invisible from close
by and fade to black between 75 and 95 m away, and beyond that the room behind is not
drawn. The green pictograms between rooms are the same kind of thing, and fade in
from 4 to 36 m.

## The way to the pod

In Mission 02 the hero takes the Large Factory by its west side door. The way is
115 m long, 89 m of it from the door on, and has no steps, only slopes:

| part of the way | slope | floor, from ground level | in the recording |
|---|---:|---:|---:|
| ramp up to the side door | 8° | 0 to +1.0 m | 94.5 s, in the doorway |
| cross corridor, with green lamps | flat | +1.0 m | 96.5 s |
| stairs | 30° | down to −5.5 m | |
| corridor of arches | flat | −5.8 m | 98.0 s |
| long ramp, 24 m | 21° | down to −13.9 m | 99.0 s |
| pod room | 5° | about −14 m | 100.5 s |
| rise onto the pod | 28° | −12.4 m | by 102 s |
| *"Building is captured"* | | | 106.3 s |

From the door to the pod he averages about 12 m/s, although the side door, sinking,
holds him up for a second and a half. On the way out it holds him for more than two.

**This is also the only way in for the AI's walkers.** Its flyers may use two more
entrances.

## The pod and its canopy

**A pod answers to whoever stands in its zone.** It opens, and if the same unit is
still there when it has finished, the building changes hands. A building that is
already the player's opens its screen instead. When the unit leaves, the pod
closes, and 5 s later it is ready again. Who may capture what is in
[27-ownership](../27-ownership/evidence.md#capture).

**The canopy is a ring of green glass** that hangs over the pad and comes down
round the unit as the pod opens.

- It waits with its lower edge 5.5 to 5.8 m above the pad, or 8.7 m in the
  Outpost.
- It is a wall from outside, and nothing at all from inside, so nobody is shut in.
- Only a unit already in the zone brings it down.
- The main teleport does it the other way up: its ring waits under the floor and
  rises.

**It is not what keeps big machines out.**

| ground units placed in the missions | height they reach |
|---|---|
| tiny and small, the sizes the AI may send to capture | 2.6 to 4.1 m |
| medium | 5.4 to 6.6 m |
| large | 6.3 m and more |

The small ones pass under. A taller machine that is driven at the ring slides
under its edge, because in one frame the glass pushes it back less than it moves
forward. Only one that crawls is held.

The room is the real limit. Its ceiling is level with the ring or about half a metre
above it, and every large unit is taller than every pod room measured except the
Outpost's. This is worked out from the code and tried in openparkan. No recording
looked at shows a unit too tall for the canopy at a pod.

**Red light is something else.** If the cockpit turns red as you step onto a pad,
you are on one of the building's docks, not its pod. The room does it
([rooms.md](rooms.md)).

**Do not stand on the pod of a building that is about to fall.** A bunker that is
destroyed ends its command view, and a hero left on its pod is killed with it. One
who has walked off the bunker first survives. In mission C04 M02 a monster with bombs
sets out for the player's bunker after a minute.

## The ways into Mission 03's Small Generator and Small Bunker

*The Field Base* sends the hero into both for their pods.

| | Small Generator | Small Bunker |
|---|---|---|
| ways to the pod | five: two from the north, three from the south | one |
| length | 113 to 120 m | 150 m |
| doors | a pair of sliding leaves at each end | one, which sinks into the floor |
| steepest slope | 17° | 24° |
| the pod | 12.5 m down | 12.0 m down |
| the recording's hero | 8.5 s, from the apron to the capture | about 12 s, from the ramp's top to command mode |
| openparkan's hero, not shooting | 8.2 s | 14.6 s, 3.25 of them at the door |

**The Small Generator** is two mirrored halves. The recording's hero comes from the
south: down a 19 m ramp to the sliding doors, through the green corridors, and
round to the pod.

**The Small Bunker** is entered down a sunken ramp with its door at the foot. Past
the door two corridors slope on down to the pod room. The mouth of the ramp has
walls, and a walker that misses it slides along them.
