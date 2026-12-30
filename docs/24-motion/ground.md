# How machines stand on the ground

Everything on legs, wheels or tracks falls until something under it touches the
ground, and rides up and down with the land from then on. A flyer keeps the height
it has: only its own keys move it up or down, or the ground coming up under it.
Steep hills hold back the machine a player drives, lakes and lava kill the hero in
about a second, and nobody can jump.

The proof behind this page is in [evidence/ground.md](evidence/ground.md), under the
same headings.

## Slopes and surfaces

**Going uphill, a player's machine is braked.** The slope starts to tell at about
24°. From there the speed it is held to shrinks, and past 34° it is braked towards a
stop. Going downhill it is never braked.

| slopes brake | slopes do nothing to |
|---|---|
| the hero | the Large Walking Chassis |
| every wheeled and tracked chassis | the Tiny Spider |
| the small and medium walkers | every flyer |
| the Transformer and the Small Tower | |

Two things are let off:

- **The floors of buildings**, which never brake.
- **Machines the AI drives.** Nothing slows them on a slope. What keeps them off
  steep ground is [where they are sent](driving.md): the places the AI walks between
  are nearly all flat.

**No surface is slow or fast.** Every material has a figure that scales a machine's
top speed, and in every one the game ships it is 1. Sand, grass, stone and water
all drive alike.

What a surface does change is the **dust**. Nine of the chassis raise it, the wheeled and
tracked ones, the small and medium walkers and the Transformer, on sand and
grass only, once they pass a fifth of their top speed. On stone, the commonest
ground, there is none.

## Water and lava

**The bottom of a lake or a lava pool takes 10,000 hit points a second** from any
unit that touches it. Two other materials do the same at 1,000 a second.

On Mission 01 the hero has about 7,360 hit points, so he lasts about three quarters of a
second. How exact that is depends on the camera, because life is not taken off
continuously:

| the unit is | it loses life | the hero dies after |
|---|---|---|
| the one the player looks out of | every frame | 0.74 s |
| seen from outside, or anyone else's | every 0.22 to 0.28 s | 0.45 to 1.0 s |

- **Shields and armour do not help.**
- **Nothing falls off first.** Every part loses the same share of its life at the
  same moment, so they all run out together.
- **Wading is enough.** The bottom counts as touched as soon as the water comes high
  enough up the machine. For the hero that is worked out as feet within about 0.9 m
  of the water line.
- **Water does not slow a machine** on its way in.
- **A flyer is safe** as long as it stays clear of the surface.
- **Leaving is not enough.** A unit that comes off the bottom and touches nothing
  goes on losing life until it touches harmless ground.

## Finding the ground

**The landscape and the buildings are ground**, bridges and factory floors among
them. Trees, stones and other units are not: a machine bumps into those
([collision.md](collision.md)) but never stands on one. The surface of the water is
not ground either, only the bottom under it.

A machine is held on the ground as if it were a ball round its middle. The ball's
radius counts as at most 7.5 m, unless it is 20 m or more. The game looks for the ground
straight under the ball's centre, once a frame:

1. **It follows on from the last frame.** It goes from the piece of ground it stood on
   to the next one, and on, until it is under the machine again.
2. **When that fails, it searches.** This happens at the edge of a floor, in a
   doorway, or where a building's floor meets the land. It looks a little way *up*
   first, in case the machine has sunk in, and then takes the nearest ground below.

It never follows the ground onto anything steeper than 80°. Hardly any land is: 323
pieces out of 173,827 on all the maps.

Each foot, wheel and track does the same for itself. Because it follows its own piece
of floor, a foot is not confused by the storey above it or by a door beside it.

**What stands on a building belongs to it.** From then on it collides with that
building and what is on it, not with the world outside. (The exception is a machine
that reaches out past the sphere round the whole building.) If the building is deleted,
the unit goes with it, without an explosion and without counting as a kill. When that
can happen is in [32-builder](../32-builder/evidence.md#upgrading-a-building).

**The ball does not change in battle.** It is worked out as the unit is put together.
A machine that loses its turret stands exactly as it did.

**A scaled tree or stone has two sizes.** A flyer working out its route, or a
lightning strike, meets it at its model's own size, not at the size it is drawn. One
drawn at 0.7 reaches past what is seen of it.

## Holding the body on the ground

Once a frame, after the machine has moved and any
[collision](collision.md#where-it-falls-in-a-frame) has pushed it, the game sets it on
the ground it has found:

- **On legs, wheels or tracks** it falls, at 10 m/s², until one of its feet, wheels or
  tracks would go into the ground. It is then lifted straight up by as much as the
  deepest one needs.
- **A flyer** is lifted out of the ground if its ball sinks in, and is never pulled
  down.

Neither changes the machine's speed.

**A foot or a wheel looks only so far up for its ground**, for most machines by less
than the radius of the ball. This matters on a ramp that goes down under a floor. A
machine nosing down it still has its back wheels just under the floor it has left. If
they looked farther up they would find that floor and hoist the machine back, and it
would be stuck there.

**Gravity is 10 m/s² everywhere**, and nothing in the game changes it.

**There is no jumping.** The game's files have a setting called `CanJump`, but the
game never looks at it, and there is no command for it.

## Feet and wheels

**A walker's foot lies flat on the slope under it.** The foot is turned to the ground
and the leg above it stays as the animation has it. This is left out in the steps
that end with the foot on its side. The belts of the tracked chassis are laid
along the ground in the same way.

**A wheel touches the ground at the bottom of its tyre.** On most wheeled chassis that
point is fixed to the hull and does not follow the wheel, but it is lost when the
wheel is destroyed.

**The wheel on the highest ground carries the machine.** On broken ground the others
hang in the air. Across the campaign one six-wheeled chassis stands up to 0.67 m clear
of the ground this way, and one walker up to 0.98 m.

## A flyer's height

**Only R and F change it.** R climbs, F sinks, and with neither held the flyer keeps
its height. W flies level, wherever the sight points: looking up or down
does not move the machine.

**The ground can lift it.** A flyer skimming a hillside is pushed up as the land
rises, and stays up when the land falls away again. To the player, the altitude
figure climbs by itself and never comes back down without F. Recordings show this.

**The speed figure tells the two apart**, because it counts the climb too. For one
Large Flying L-2f in a recording:

| keys | speed shown | height |
|---|---:|---|
| W | 48 | steady |
| W and R | 54 | up 6.6 m a second |
| F alone | 24 | down 6.6 m a second |

If the altitude climbs while the speed stays at its level figure, it is the ground.

**The ceiling** is 20 m above the top of the [map's box](#the-map-edge).

**A flyer the AI drives** aims for 15 m over the ground, and 115 m over a building, a
tree or a stone. One that follows a leader flies 5 m above him.

How fast each chassis can climb, at best. A real design can be slower:

| chassis | climb, m/s | time to reach it |
|---|---:|---:|
| Tiny Helicopter T-2 | 35 | 1.17 s |
| Small Flying (`r_l_05`) | 35 | 0.70 s |
| Small Flying (`r_l_02`, `r_l_06`) | 20 | 0.67 s |
| Small Flying (`r_l_07`) | 15 | 0.50 s |
| Medium Flying M-2f | 20 | 0.67 s |
| Large Flying L-2f | 15 | 0.75 s |
| Large Flying (`r_b_07`) | 15 | 0.50 s |
| Large Flying (`r_b_08`) | 6 | 1.50 s |

## Standing on a bridge

A bridge is a building, so its deck is ground like any floor. On Mission 01 the deck
starts 0.32 m above the bank and climbs 11.2 m over 56 m, a slope of about 11°. Without
it there is no way over: the bed lies 28.7 m below the bank, under water.

**Every bridge is two halves**, set end to end, and a machine belongs to the half it
stands on. It passes to the other as its centre crosses the join.

**A wall at the join stops no one.** Each half is closed at its far end by a low cap.
On three of the four kinds of bridge, collisions pass it by. On the fourth, the *Enh
Bridge BS-52/30* of Campaign 2's Mission 04, it does count as a wall. It still stops
nobody, because a machine collides only with the half it stands on, and that half's cap
faces away from it. The cap is no higher than the deck, except at the kerbs, but that
would not be enough: the ball a machine collides as reaches below its feet, the hero's
by 0.2 m.

## Trees, stones, dummies and buoys

**Trees and stones are set down once**, as the mission loads. All are moved onto the
ground, which for most takes less than a millimetre. Of the 401 in the game, 151 are
also **leaned** to stand along the slope, though the mission files have every one
upright. Nineteen lean more than 10°. The most is a stone on *The Iron Monster*'s
cliff, at 65.7°.

**The target dummies of *Line of Fire* stand on their poles.** They are held on the
ground like any robot, by the foot of the pole. The mission places the three small ones
too high and the two big ones too low, so the small ones drop 3.2 m and the big ones
are lifted 5.4 m.

**A buoy may not stop a walker.** Nothing found in the game stops the hero at a small
sloped object like the five buoys of Mission 01. As the rules read, walking straight
at one lets him creep forward at about an eighth of his pace until he slides round it.
Whether the original does this has not been seen.

## The map edge

The world is a box, and units are kept inside it:

- **Within 80 m of a side** a unit is pushed back, harder the closer it comes.
- **At the side itself** it is stopped.
- **Above the top** it is pushed down, and 20 m above is as high as it gets.

Nothing pushes a unit up from below. Shots are not pushed back: they are removed when
they leave the box, whose top for them is twice as high.
