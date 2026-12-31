# Hit points, armour and repair

Every robot, building, tree and stone in the game is built of rigid pieces, and each piece has hit
points of its own. A machine is seldom worn down evenly. It loses a leg, a gun, a panel, and it dies
when the piece that holds the rest together goes. This page is about what those hit points are, what
makes them last longer, and what gives them back.

What a hit takes is in [hits.md](hits.md), what a shield stops before that in
[shields.md](shields.md), and how a thing looks as it breaks up in [wrecks.md](wrecks.md). The proof
behind this page is in [evidence/life.md](evidence/life.md), under the same headings.

## Hit points

**A piece at 0 is destroyed**, and everything that hangs from it goes with it. Short of that it
still works, but less well: many of the figures of a part are multiplied by the share of hit points
left in the piece it sits on.

**The root is the piece that matters.** All the others hang from it. A unit whose root is destroyed
is dead, however whole the rest of it was. A few machines have other pieces that are just as
[vital](wrecks.md#when-a-unit-dies). A building that loses its root is not removed. It becomes [a
shell](#a-destroyed-building-is-a-shell).

This is what the root has:

| | hit points of the root |
|---|---|
| tiny robots | 90–120 |
| small robots | 190–450, and one chassis of 83,000 |
| medium robots | 480–1,100 |
| large robots | 1,500–4,500, and two chassis of 10,000 and 80,000 |
| the hero and the target dummies | 380–1,400 |
| guns | 120 for small and medium ones, 500 for big ones, up to 3,000 |
| a part fitted inside a machine | 1 |
| bunkers, research centres, towers | 40,000–100,000 |
| bridges | 120,000–200,000 |
| mines, factories, warehouses, generators, Outposts, the medium Main Teleport | 1, but the pieces round it have 40,000–500,000 |

A whole machine has a good deal more than its root. A Small Wheel chassis has 2,621 hit points over
12 pieces.

**A piece may change its look on the way down**, once or twice, usually with an explosion
([wrecks.md](wrecks.md#how-damage-shows)). On a building that change can kill whoever is [standing
there](#standing-on-a-building-that-is-hit).

**Dead is dead.** The game marks a dead object as belonging to nobody, and the mark cannot be taken
off. Radar, the target list and the panels pass over it from then on.

## Trees and stones

Trees and stones have hit points as machines do. They have no armour and no shield.

- **Stones** are one piece of 500,000 or 1,000,000.
- **Trees** are one to eleven pieces, of 1 to 1,500,000. One kind is a trunk of 3,000 with ten
  leaves of 1 each. Three kinds have only 100, so a single light bullet, worth 150, fells one.

**Size counts, and it counts three times over.** Trees and stones are the only things the maps
stretch or shrink, and their hit points are multiplied by the scale cubed. Of the 401 that the
missions place, 216 are not at their normal size:

| | scale | hit points |
|---|---:|---|
| a tree in Mission 01 | 3 | 81,000 in the trunk instead of 3,000 |
| another tree in Mission 01 | 0.4 | 64 instead of 1,000 |
| a stone in Mission 02 | 21 | 4,630,500,000 |

A felled tree lies for five seconds and is removed. A few kinds cannot be shot at all, because
rounds fly straight through them. That is 29 of the 401.

## What the difficulty level changes

The difficulty is one number: 0.5 on easy, 0.7 on medium and 1 on hard. The game is shipped set to
medium. For the enemy's **warriors, HQs and heroes** that number multiplies three things:

- their hit points;
- the strength of their shields;
- the damage of the rounds they fire.

So on easy an enemy warrior has half the hit points and half the shield, and hits half as hard. An
enemy is anyone whose clan is not allied with the player's. Builders, transports and explorers are
the same at every level, and the player's own machines never change.

The scripts of the missions read the same setting, and may do something else because of it
([15-behaviour](../15-behaviour/)).

**The AI itself is the same at every level.** The game's files do hold five ready-made characters
for it, named *strong*, *normal*, *weak*, *slow* and *stupid*. They would change a unit's top speed,
how often it fires and when it repairs itself. Nothing in the game ever loads one, and every unit
runs on the same built-in values.

## Armour

Armour works on every hit that gets past the shield, whichever piece it lands on. **It is good
against small hits and useless against big ones.** Only a set share of a small hit gets through. The
share grows with the size of the hit, and past a certain size the armour stops nothing.

| armour for | gets through of a small hit | a hit this big gets through whole |
|---|---|---|
| tiny robots | 57–85% | 1,822–2,713 |
| small robots | 45–74% | 2,373–2,892 |
| medium robots | 34–62% | 2,688–3,035 |
| large robots | 22–51% | 2,464–2,790 |

So armour is worth having against a light bullet's 150, and does nothing against a bomb of 120,000.

A chassis has no armour of its own until some is fitted. Only one armour part works at a time: if a
machine has two, the last one fitted counts. Armour is also weight, reckoned by the area it covers
([24-motion](../24-motion/speed.md#what-a-machine-carries)).

## Repair

**A robot mends itself, and nobody else.** Every robot carries one repair unit, apart from two
target dummies. `G` switches the player's on and off, and a voice says which. It starts switched off
in every machine.

While it is on:

- **It fills one piece at a time**, always in the same order, and each to the full before the next
  gets any.
- **It cannot bring back what a robot has lost.** A destroyed piece of a robot is passed over. A
  *building's* repair does rebuild destroyed pieces, in the same fixed order. A turret comes back
  before the guns on it.
- **It costs power**: a little all the time, and more for every point it mends. When the
  [battery](../23-economy/power.md) cannot pay for it all, it mends as much as the charge will buy.
- **It slows down with damage** to the piece the repair unit itself sits on, and stops when that is
  destroyed.

The unit's *Regeneration*, in the catalogue, is the points it mends in a second:

| repair unit | Mk1 | Mk2 | Mk3 | Mk4 | charge for each point | charge a second when idle |
|---|---:|---:|---:|---:|---:|---:|
| small | 11 | 13 | 15 | 17 | 0.04 | 0.08–0.11 |
| medium | 30 | 32 | 34 | 36 | 0.05 | 0.18–0.21 |
| large | 50 | 60 | 70 | 80 | 0.06 | 0.27–0.31 |
| for buildings | 80 | 110 | 150 | 200 | 0.0006–0.0003 | 0.01 |

Repair is slow, and cheap. To bring that Small Wheel chassis back from almost nothing takes a small
Mk1 unit 238 s, and a Mk4 154 s. Either way it costs about 4% of what a small Mk1 battery holds.

**No machine can repair another one**, and there is no order for it. The orders to reload and to
repair are the same order: go to a dock. A [dock](../27-ownership/) does mend others. It gives the
unit in it 10% of its full hit points every second, destroyed pieces included, and 10% of its
shield, its battery and its ammunition.

## When the AI repairs

The AI uses the same switch, for robots and buildings alike.

- **A robot** starts to repair below 50% of its hit points, **a building** below 90%.
- Either starts at once, whatever it has left as a whole, when a gun of it is down to a fifth, its turret, engine or
  radar to three tenths, or its legs, wheels or tracks to three fifths.
- Either starts only while its battery is over 30% full.
- Once on, repair stays on until the battery falls under 10%.

**Every new task switches a robot's repair off.** An order, an attack of its own or a trip to a dock
all do. The AI turns it on again soon after if the robot is still that badly off. A robot that has got
past it by then stays as it is.

**A bot the player drives is left alone.** The AI touches its switch only when the player has handed
it part of the work, by [telepresence](../40-command-mode/). The hero's switch is always the
player's. The units of a neutral clan never repair themselves.

**The two Light Towers of C02 M04** show the rule at work. A tower whose turret is shot off, and
nothing else, has lost only 7 or 8% of its hit points. It begins to repair at once all the same, because the
turret is gone. The turret grows back, and then what stood on it:

| | mends a second | turret whole | first gun | second gun | radar |
|---|---:|---:|---:|---:|---:|
| the plateau's tower | 110 | 32 s | 86 s | 141 s | 214 s |
| the valley's tower | 80 | 44 s | 144 s | 244 s | 344 s |

The turret has some life again within the first second, so the guns can be manned again almost at
once. These times hold when the turret and what stands on it are all that is left to mend. Damage to
the hull is mended first.

A recording shows the valley tower at 87% when its turret goes. By the rules it was repairing, but
too slowly for that to show on the panel.

## Burning

**A thing that has lost most of its hit points burns out by itself.** The limit is a fifth of the
whole, or three tenths for a tree or a stone. From then on it loses a tenth of what it had left
every second, so it is gone in about ten seconds. The fire takes the pieces one after another, from
the last to the root, and each explodes as it goes.

Machines with several legs, wheels or tracks are judged by those instead of by their hit points as a
whole. The fewer they have, the less can be left: a machine with one on each side burns only when
both are gone. The hero is judged by his hit points.

**Its own repair cannot save it.** Fire switches the repair unit off again and again. Only a dock
can put a fire out, by giving back more than it takes. A building cannot go to a dock, so **a
building under a fifth of its hit points is always lost.**

A generator can die in no other way. When it burns out, the teleport it feeds shuts for good
([27-ownership](../27-ownership/)). None of the recordings on hand shows it happen.

## Standing on a building that is hit

**When a piece of a building changes its look or is destroyed, everything standing on it dies.** Hit
points, shield and armour do not matter. Only a machine that cannot be hurt at all is spared. It happens as
the piece gets worse, and also when repair makes it better.

This makes a building's inside much more dangerous than it looks. In most of them the floor and the
pod have no hit points of their own, and follow the hull. The hull changes its look at half its hit
points, and at that moment the whole inside goes. So whoever is on the [control
pod](../24-motion/buildings.md#the-pod-and-its-canopy) dies with the building **half whole**:

| building | whoever is on the pod dies |
|---|---|
| bunker, tower, factory, mine, warehouse, research centre, Outpost | when the hull is down to half |
| the medium Main Teleport | when the piece under the pod, of 500,000, is down to half |
| the small generator | when it burns out |

A hero who looks out through a bunker or fires its guns is still standing on its pod, and dies in
the same way. In C04 M02, *The Dead City*, the monster's bomb takes the player's bunker from whole
to its damaged look in one blow. On openparkan's engine that is 138 to 142 s into the mission. It is
also [what killed the hero](hits.md#the-hero-lost-on-the-towers-pod) in the valley tower of C02 M04.
Sixteen of the 20 campaign missions have a pod somewhere.

**A flyer passing over is safe.** A machine counts as standing on a building only when its whole
ball, the sphere that encloses it, is inside the building's. Over the middle of a Small Generator
that means below 70 m for a small flyer. The AI flies over buildings at 115 m above their tops. A
flyer that is landing, or low among the walls, does go with the building. No recording shows a case
either way.

## A destroyed building is a shell

A building that dies is not removed. A few pieces of it are made never to disappear, and they stay
standing. Everything else goes: the guns, the turrets, the doors and the whole inside.

**The shell is solid.** It can be stood on and bumped into, and rounds still strike it, but they do
nothing. It is never cleared away.

**It is nobody's.** It leaves its clan, and radar, the target list and the selection no longer find
it. It makes nothing, repairs nothing and shoots at nobody. Its pod never opens again, so it cannot
be captured ([27-ownership](../27-ownership/)).

**Some buildings cannot be shot dead.** The root of a mine, a factory, a warehouse, the generator,
the Outpost or the medium Main Teleport has a single hit point, but there is nothing of it to hit.
No round can strike it and no blast can reach it. The other pieces can be shot away one after
another, and the building is still not dead. It dies when it has lost four fifths of its hit points
and [burns out](#burning), because the fire comes to the root last.

Bunkers, research centres, towers and bridges have a root that can be hit like any other piece.
