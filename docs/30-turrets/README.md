# Turrets

A robot is a chassis with one turret on it, or under it if the robot flies. The turret
carries everything that points: the guns, the radar, the deflector and the camera the
player looks through. It also decides what the robot *is*. A warbot, a transport, a
builder and an HQ differ in their turret, and in nothing else the game looks at.

The proof behind this page is in [evidence.md](evidence.md), under the same headings.
[history.md](history.md) has the closed questions and the readings that turned out wrong.

## What a turret is

Every robot's turret is four devices in one:

- **the turret itself**, which turns and tips;
- **a camera**, the same in all of them. On a 4:3 screen it shows about 74° from side to side
  and 59° from top to bottom;
- **a place for a radar** ([25-sensors](../25-sensors/));
- **a place for a deflector**, the part that holds up a machine's shield
  ([shields](../26-damage/shields.md)).

The radar and the deflector are parts of their own, and a turret takes one size of each, mostly
its own. The Medium Transport takes small ones, and the Tiny Battle a small radar.

**The three can be shot separately.** Losing the radar blinds the unit, and losing the deflector
drops its shield. These are their hit points:

| turret | body | radar | deflector |
|---|---:|---:|---:|
| tiny | 120 | 100 | 75 |
| small | 270 | 190 | 130 |
| small HE | 80 | 190 | 130 |
| medium | 720 | 240 | 190 |
| large battle and transport | 3,000 | 600 | 800 |
| large HQ | 3,000 | 800 | 800 |
| large builder | 1,500 | 350 | 350 |
| Small tower | 3,500 | 1,500 | 1,500 |
| Transformer | 15,000 | 2,500 | 2,000 |
| Monstr C4M1 | 66,000 | 28,000 | 22,000 |
| Monstr C4M2 | 10,000 | 2,500 | 2,000 |
| Monstr C5M1 | 80,000 | 20,000 | 20,000 |

**Two mountings.** There are 28 turrets, and all but the hero's come in two versions: one that
stands on a machine on the ground, and one that hangs upside down under a flyer. The two have the
same name, model, price and hit points, and researching a turret gives both. In the game's files
`e_tur_lt_01` is a standing turret and `e_tur_lb_01` the same one hanging.

## Which guns it takes

A turret has a socket for each gun it can carry, from one to eight. What a socket takes is fixed:

- **One kind of thing.** Some take cannons, some launchers, some either. One socket on each builder
  turret takes only the module it [builds with](../32-builder/).
- **One size.** A turret is always the size of its chassis, and a gun the size of its turret. The
  one exception is the Small tower, which carries the guns of bunkers and towers.

The hero's turret and the three monsters' have no sockets. Their four guns are built in.

**A turret's description can be wrong about its guns.** The Large Transport's says "with 2 battle
slot", and it has one socket. The "hangers" listed in its figures are the right number.

## The turret decides what the unit is

There are battle, transport, builder and HQ turrets, and the hero's own. A robot is whatever its
turret is, and the Transformer, the Small tower and the three monsters count as warbots. This holds
for every design that comes with the game and every unit its missions place. It holds in the robot
constructor too: a new design gets its role from the turret the player picked.

**The role settles how the AI plays the unit**, and which orders the commander can give it:

| orders | offered to |
|---|---|
| Standby, Route, Search and capture, Seek and destroy, Guard, Refit | every robot |
| Transport minerals | transports |
| Search minerals, and building or upgrading a Mine, Warehouse, Factory, Outpost, Res. Center, Light Tower or Heavy Tower | builders |

What each order does is in [31-packages](../31-packages/orders.md).

**An HQ is also a command center that moves.** Its turret carries a mark that lets the player open
a [command view](../40-command-mode/#a-mobile-command-center) riding with it, with Enter when
aboard, or with *Strategic control* on the unit's page. The hanging version of the Small HE turret
carries the mark as well, and the standing one does not. That looks like a slip, and none of the
game's own designs uses either.

## How a turret turns

A turret turns all the way round, and tips up and down between two limits:

| turret | lowest | highest |
|---|---:|---:|
| the hero's | −30.5° | +79.4° |
| the Small tower | −15° | +75° |
| every other robot's | −10° | +80° |

It moves at a steady rate, and goes round by the shorter way. Most turrets make from 0.5 to 0.85 of
a full turn in a second, and tip across their whole range in 1.3 to 3.3 seconds. Three, the
hero's among them, are set to 100 turns a second, which is as good as at once.

**With the mouse**, right turns the view right and down lowers it, on the ground and in the air
alike. An option turns up and down round. The mouse's up and down moves the sight and nothing
else: a flyer keeps its height through a whole sweep of it. One count of the mouse tips the hero's
sight by about 0.2°, and it moves at 83° a second at most.

The hero's turret never turns to the side by the mouse. His whole body does.

**While the player [strafes](../24-motion/speed.md#from-input-to-motion)**, the turret turns back by
as much as the hull has turned, so the sight stays ahead.

**A turret handed to the player does not start level.** It goes to the middle of its range:

- the hero looks 24° up;
- most standing turrets look 35° up;
- most hanging ones look 35° **down**.

This happens whenever the player gets a turret to aim: as a mission starts, as he boards a machine
or leaves one, and as he takes over a tower. In a recording, *Outflanking Maneuver* opens with the
horizon near the foot of the screen until the player brings the sight down.

## What it aims at

**When the AI has the turret**, it is given a target and one piece of that target, and it points at
the middle of the piece. The AI
[picks the piece](../29-weapons/ai-fire.md#which-target-and-which-part-of-it), which is nearly
always the deflector. If the target moves, the turret points
[ahead of it](../29-weapons/ai-fire.md#leading-a-moving-target).

The turret does not ask whose the target is, how far off it is, or whether the radar still sees it,
so it goes on following a target its unit has lost. It stops when the piece is destroyed or the
target is gone, and then turns back to straight ahead
([when a turret lets its target go](../29-weapons/rounds.md#when-a-turret-lets-its-target-go)).

If the target is too high or too low, the turret goes as far as it can and stays there. It keeps
count of how nearly it is on target, and the AI's guns
[wait for that](../29-weapons/ai-fire.md#aim).

**When the player has the turret**, all its guns shoot at what lies under the crosshair. The game
draws a line from the middle of the turret along the sight, and the first thing the line meets is
where the rounds go. A point nearer than 100 m is moved out to 100 m
([firing.md](../29-weapons/firing.md#where-the-round-leaves-and-which-way)).

## The hull follows the turret

In a machine the player drives, the mouse turns the turret and not the hull. The hull then
comes round under it by itself, and the sight keeps its heading meanwhile. When the
two are in line again, the turret looks straight ahead over the hull.

This is the game's *turret lock*. **Keypad 5** switches it off and on.

- **It comes on** when the player takes a machine over and drives all of it himself, on *Manual*. With
  [*Gunner* or *Automatic*](../40-command-mode/#driving-a-unit-from-command-mode) it stays off.
- **The hero never has it**, since his body turns with the mouse, and neither does a machine the AI
  drives.
- **While it is on, the `,` and `.` keys do nothing.** While it is off, the turret turns alone and
  those keys turn the hull.
- **It works the same** on legs, wheels, tracks and in the air.

The hull turns at up to 0.7 of the fastest the machine can turn at the moment, which goes by its
[engine, load and damage](../24-motion/speed.md#how-fast-a-machine-goes). The turret is quicker, so
it reaches the new heading first and the hull catches up in about a second:

| undamaged machine | the hull follows at | a quarter turn takes |
|---|---:|---:|
| Mission 02's flying warbot (L-2f) | 108° a second | 0.83 s |
| Mission 04's helicopter (T-2) | 76° | 1.19 s |
| Mission 04's HQ, on wheels (L-32) | 61° | 1.47 s |

**A machine taken over in the middle of a fight** should have its turret thrown round to some odd
heading, and its hull swinging after it, because the game takes the target's place on the map for
an angle. This is worked out from the code, and no recording of it has been found.

## The player's eye

The camera sits at a fixed point of the turret and looks along the line the guns aim by. The hero's
eye is 0.88 m above the foot of his turret and 0.16 m forward, and it does not move as he looks up
or down.

**The view is steady.** The hero's body swings 10° to each side as he runs, and his chest turns back
by as much, so the view holds its heading to within half a degree. A sudden change in a machine's speed
shakes the eye, by 2 cm at most.

**Free look.** Holding Shift lets the mouse turn the view alone, all the way round and 90° up or
down, while the sight and the hull stay where they are. Letting go brings the view back at once. By
the code, up and down are the opposite way round from normal here. That has not been tried in the
game.

### The zoom

`Z` zooms in, and `Z` again zooms out. The view narrows from 74° to 11°, which makes things in the
middle about 7.6 times larger. There is no sound to it.

- **It takes eleven steps, one for each frame drawn.** That is about a fifth of a second at 60 frames a
  second, and less on a faster computer. A press while it moves does nothing.
- **The mouse slows down.** While zoomed it has one fixed speed, half of what the game is
  shipped with.
- **Each machine keeps its own zoom.** The camera of a building the player looks through zooms in the
  same way. The [command view](../40-command-mode/#the-camera) has a zoom of its own, and the outer
  camera has none.

## The outer camera

`C` shows the hero, or the machine he is driving, from behind. Each press goes on to the next
place, and the fifth goes back into the cockpit:

| press | the machine is seen from | turned by | how far back, for the hero |
|---:|---|---:|---:|
| 1 | the right, near | 23° | 3.6 m |
| 2 | the right, far | 11° | 6.5 m |
| 3 | the left, far | 11° | 6.5 m |
| 4 | the left, near | 23° | 3.6 m |
| 5 | back in the cockpit | | |

- **The distance grows with the machine.** It is 2.5 or 4.5 times a radius taken from the
  machine's own size, 1.45 m for the hero.
- **It looks where the machine looks**, from a little below the eye on the ground (0.2 m for the
  hero), and from above it on a flyer.
- **A move takes 0.4 s**, and the way back into the cockpit 0.24 s. A press during a move does nothing.
- **The displays stay** as they are in the cockpit. So does the infrared, and `N` goes on switching it.
  The zoom does not work.

**It does not go into the ground or through a wall.** If something stands between the eye and the
camera, the camera is set 0.75 m off the surface that is in the way. The surface of a lake and
the leaves of a tree do not count. The bottom of the lake and the trunk do.

**It turns itself off** when the machine is lost, and whenever the player starts doing something
else: boarding or leaving a machine, or going into command mode. The game menu is the exception.

## Every turret

A cost is energy / ore, and — is free. "Guns" counts the sockets for guns.

| turret | code | role | guns | cost |
|---|---|---|---:|---:|
| Tiny Battle | 2T1 | warbot | 2 | 2.5 / 5 |
| Small Battle | 2s1 | warbot | 2 | 6 / 15 |
| Small Battle | 3s2 | warbot | 3 | 6 / 18 |
| Small Builder | Bs1 | builder | 1 + module | 3 / 5 |
| Small Transport | Ts1 | transport | 1 | 8 / 6 |
| Small HQ * | HQs1 | HQ | 3 | 4 / 7 |
| Small HE * | Se1 | warbot | 1 | 45 / 85 |
| Medium Battle | 3m1 | warbot | 3 | 9 / 22 |
| Medium Battle | 4m1 | warbot | 4 | 10 / 25 |
| Medium Builder | Bm1 | builder | 1 + module | 8 / 25 |
| Medium Transport | Tm1 | transport | 1 | 15 / 30 |
| Medium HQ * | HQm1 | HQ | 3 | 7 / 14 |
| Medium HQ * | HQm2 | HQ | 4 | 10 / 17 |
| Medium HQ * | HQm3 | HQ | 5 | 12 / 20 |
| Large Battle | 4L1 | warbot | 4 | 12 / 35 |
| Large Battle | 5L1 | warbot | 5 | 15 / 40 |
| Large Battle | 6L1 | warbot | 6 | 17 / 45 |
| Large HQ | HQL1 | HQ | 4 | 20 / 40 |
| Large HQ | HQL2 | HQ | 5 | 25 / 45 |
| Large HQ | HQL3 | HQ | 6 | 30 / 50 |
| Large Transport | TL1 | transport | 1 | 18 / 35 |
| Large Builder * | BL1 | builder | 1 + module | 20 / 45 |
| Transformer | TR1 | warbot | 8 | — |
| Small tower | TT1 | warbot | 1 | — |
| Monstr C4M1 | M1 | warbot | 4 built in | — |
| Monstr C4M2 | M2 | warbot | 4 built in | — |
| Monstr C5M1 | M3 | warbot | 4 built in | — |
| HERO TURRET MK2 | HERO 2 | hero | 4 built in | — |

\* None of the designs that come with the game uses it.

Bunkers and gun towers have turrets too. Theirs are only a turret and a camera, with the
guns and the radar made for buildings.

### The turrets the player never builds

The last six in the table cost nothing, because the missions place them and nobody builds them.
Five are given to enemies, but for one neutral Transformer, and the hero's to the player.

The constructor lists a part only when it has been researched **and** is in the research tree of the
mission ([16-research](../16-research/)). None of the 17 trees a player is given has any of the five.
The hero's turret does pass, in six of the trees. But a turret is picked after its chassis, and the
hero's chassis is on no factory's list, whatever its size.

A setting in `Iron_3D.ini`, `FULL_RESEARCH_TREE`, makes the constructor skip the test. By the code it
would then list the monsters' turrets, and still not the hero's.

## What isn't known

Worked out from the code, and not seen in the game:

- that up and down are reversed in free look;
- that a machine taken over in the middle of a fight has its turret thrown round.

Not settled:

- **How often a frame came** on the computers the game was made for. Nothing in the game caps the rate,
  and both the zoom and the outer camera's way of easing into place go by the frame. The recording of
  Mission 01 fits 60 a second.
- **The camera's angle of view.** Two links in how it was found are guesses. The size of a
  target dummy in the recording, before and after the zoom, bears it out only roughly.
- **What three of the six numbers every camera carries are for.** Nothing was found that reads them.
- **Why the hanging Small HE turret is marked as an HQ.** A slip is a guess.
- **Whether the outer camera stands off a wall as it does off the ground.** The 0.75 m is read for
  the ground, and taken to be the same for a building or a tree.
