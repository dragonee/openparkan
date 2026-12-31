# Docks, control pods and ownership

Some spots inside a building do something for whoever stands on them. A red **dock**
charges, repairs and rearms a unit. The green **control pod** gives the building to a new
owner, or opens its screen for the owner it has. The Main Teleport has a spot that takes
the hero off the map. This page is about those spots, about taking a vacant warbot, and
about who owns what.

The proof behind this page is in [evidence.md](evidence.md), under the same headings.
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that turned
out wrong.

## Places in a building

The AI's units find their way through a building along a network of points, its
[hall way](../24-motion/routes.md). Some of those points are marked as **places**:

| place | what happens there | found in |
|---|---|---|
| control pod | the building is captured, or opened | every building in the next table but the large ruin |
| dock | a unit is charged, repaired and rearmed | see the next table |
| loading place | a transport takes ore | mines |
| unloading place | a transport leaves ore | warehouses |
| teleport, in and out | the hero leaves the map | the medium Main Teleport; the large ruin has a way out alone |

| building | control pod | docks indoors | docks at ground level |
|---|---:|---:|---:|
| bunkers, towers | 1 | 1 | – |
| factories | 1 | 1 | 1 |
| Small Generator | 1 | 1 | 2 |
| Outpost | 1 | – | 1 |
| research centres, mines, warehouses, the medium Main Teleport | 1 | – | – |
| the large ruin of *The Last Gate* | – | 1 | – |

Bridges and the other ruins have neither. Every pod is indoors. The large ruin is a
charging station that nobody can capture, because it has no pod.

**A place is an upright cylinder.** Indoors it is 5 m in radius, and at ground level 10 m
and four times as tall. The building looks at who is in each of its places every 0.15 s or
so.

**A unit counts only while it stands**, at 2 m/s or less. The teleport's places do not ask
for that, and [the pod has a test of its own](#capture).

**A place stops working when the piece of the building it is on is damaged.** This can
happen to the ore places of every mine and warehouse, to the Main Teleport's ways in, and
to some of the docks.

## What a dock gives

A dock serves the units of its own clan and of that clan's allies. Each second it gives:

| to | a second |
|---|---|
| the battery | 10% of a full charge |
| hit points | 10% of full life |
| the shield | 10% of a full shield, most of it to the sides that lack most |
| each gun | 10% of its magazine, one round at least, and 10% of its [capacitor](../29-weapons/) |

**So any unit is full in ten seconds**, whatever it is and however large.

- **A dock gives nothing to a unit driving through.** It has to stop. That is inferred from
  the rule about standing.
- **All docks do the same.** The Outpost is the nearest the game has to a repair depot, but
  a factory's dock, a bunker's or a tower's repairs just as well.
- **The missions' `ChargeRadius` setting does nothing.** The game answers 10,000 whatever is
  written there.

## Sending a bot to a dock

A robot goes to a dock when it is given the [Refit](../31-packages/orders.md#refit) order.
It also sends itself, unless its clan is neutral or an animals' one, when any of these is
true:

- it has less than half its hit points;
- something it goes or fights by is worn: its legs, wheels or tracks are down to less than three fifths on
  average, a gun to less than a fifth, or its turret, engine or radar to less than three tenths;
- its battery is less than half full;
- more than four fifths of its guns are under a fifth of their magazine.

A gun that takes no clip counts as a full one. So a robot with a laser beside its cannons never goes for
ammunition: that holds for all 81 in the game's files that carry both.

**It goes only to a dock at ground level**: an Outpost's, a factory's or a generator's. It
never picks one in a bunker or a tower. Those serve whoever walks in. Each building has just
one dock that is ever picked, and it is the same for a tiny unit and a large one.

**It takes the one that is easiest to reach**, among those of its own clan and its allies.
The way is judged as for any [route](../24-motion/routes.md): there is some chance in it, and
the number of its links counts for more than its length. So it is not always the nearest dock.
Nothing asks whether another unit is using it already.

**Then it waits until it is ready**: hit points and charge over 98%, and no gun under a fifth of its
magazine. So one that came for ammunition may leave with little more than that. If it is not
ready after ten seconds, it picks a dock again and sets off again. When it is, it walks off to a
random spot within 100 m, or within 300 m if it finds none nearer.

What can go wrong:

- **No dock to go to, or no way to one**: the order fails at once. A flyer gets a second
  try: it takes the nearest building with a dock, flies to its corner and walks in from there.
- **The building is lost, or is under construction again, before the unit gets there**: the
  refit ends.
- **The easiest dock is an ally's**: the unit picks it, and the refit ends as soon as it
  begins, because the walk accepts only its own clan's buildings. The unit stands where it
  is and tries again and again, until its own repair has mended it or chance favours a dock
  of its own. This follows from the code and has not been seen.

## Capture

**Stay on a building's control pod until it has opened, and the building is yours.** This
works for the hero and for any other unit that gets there, the enemy's included.

1. A unit comes into the pod's zone. The zone is a circle a little smaller than the pod,
   4 to 5 m in radius on the buildings measured, and only as high as the pod's own room.
   Somebody on the floor above does not count.
2. The pod begins to open.
3. When it is open, the building looks whether the *same* unit is still there. If so, it
   changes hands. The unit need not stand still, as it must in a dock: only where it is counts.
4. The pod closes once the unit has left. Five seconds later it can work again.

| building | captured after |
|---|---:|
| factories, Medium Bunker | 4.5 s |
| Small and Large Bunker, research centres | 3.6 s |
| Outpost | 3 s |
| medium Main Teleport | 2.3 s |
| mines, warehouses, towers | 1.8 s |
| Small Generator | 1.3 s |

It can take up to a tenth of a second more. How the pod looks as it opens, with its canopy
of green glass, is in [24-motion](../24-motion/buildings.md#the-pod-and-its-canopy).

**Nothing else is asked.** It does not matter whether the building is damaged, has power or
is defended. An ally's building is taken just as an enemy's is.

**Only tiny and small units are sent to capture.** The hero counts as small. The limit is in
the order and in the way a unit finds its route, not in the pod. After a capture the unit
[walks out again](../31-packages/tasks.md#the-escape), or goes on to the next building,
depending on its order.

### What changes

The building drops what it was doing. It leaves its old clan's
[power supply](../23-economy/power.md) and joins the new one's, and the emblem on its walls
becomes the new owner's.

When the player's clan gains a building, the game says *"Building is captured"* and plays
a voice. The voice depends on who had it:

| the old owner | voice |
|---|---|
| a neutral clan, or one that is neutral to the player's | `VOICE_NBUILD_CAPTURE` |
| an enemy | `VOICE_EBUILD_CAPTURE` |
| any other, an ally among them | `VOICE_BUILD_CAPTURE` |

It does not have to be the hero who took it. When the player *loses* a building there is the
last of these voices and no text.

### A burnt-out building cannot be captured

The pod has no hit points of its own. It takes its condition from a larger piece of the
building, in most the hull, and in a
[shell](../26-damage/life.md#a-destroyed-building-is-a-shell) that piece is lost. So the pod
never opens again, for anybody.

## What a pod opens

The pod of a building that is the player's already opens the building for him. After a
capture the same thing follows at once: a hero who takes a factory is looking at its screen
while the message is still showing.

The building is always selected first. Then it depends on the kind:

| building | what the player gets |
|---|---|
| factory | the [factory screen](../36-factory/) |
| research centre | the [research page](../41-commander/) |
| bunker | the [command view](../40-command-mode/) |
| tower | the tower's guns, fired by hand |
| generator, mine, warehouse, Outpost, Main Teleport | no screen |

**It opens for the player's own unit alone**: the hero, or a unit he is driving from a
command view. A robot of his clan that stands on a pod by itself opens nothing, and nor does
one he only rides along in while the AI drives. If he has driven a robot onto the pod of a
generator, a mine, a warehouse or an Outpost, that robot is selected and not the building.

**A unit driven from a command view is let go** while a factory's or research centre's
screen, a tower's guns or another bunker's view is open. Esc gives it back. If the bunker is
the one the player is driving from, its pod simply ends the drive.

**A tower refuses while its turret is shot off.** That seldom lasts. The tower begins to mend itself at once,
and the turret has some life again within a second, unless the hull has to be mended first. So it holds only that
long, or while the tower's batteries are under 30% or its repair unit is destroyed.
The turret has 3,500 hit points on the Light Tower and 6,000 on the Heavy Tower.

**The hero goes on standing on the pod** while a screen is open or he looks out through the
building. So the pod stays open under him, and does not work a second time when he comes back.
It also means [he dies with it](../26-damage/life.md#standing-on-a-building-that-is-hit).

## The main teleport

The Main Teleport takes the hero off the map, which is how several missions are won. It is an
arch to walk under, with a tower beside it. Buried beneath lies a chamber that no path leads
to.

1. **Take it.** The pod is in the tower, up the stair. It works like any other.
2. **Walk under the arch.** If the teleport and the power are the hero's, he is in the chamber
   the next moment. There is no flash, no sound and no fade. He faces the way he did, and drops
   the last 1.8 m to the floor.
3. **Walk to the far end**, 69 m, where a blue hexagon stands.
4. **Touch it.** This tells the script of the clan that owns the teleport. In the campaign
   every script that listens ends the mission with a win;
   [*The Last Gate*](../34-progression/objectives.md#the-last-six-missions-and-what-wins-each)
   counts the player's generators first.

In the recording of Mission 04, *Teleport*, the capture shows 2.4 s after the hero has reached
the pod room. The way through the chamber takes him 4.6 s.

### What the arch asks

- **Only the hero on foot goes through.** A robot does not, not even one he is aboard.
- **The teleport must be his clan's.**
- **Every generator on the map must be his clan's too**, and there must be one. A single
  generator in other hands shuts the arch, a neutral's as well as an enemy's. While the
  owner has them all, a glowing field fills the arch.
- **A generator that has burnt out shuts it for good.** The wreck still counts as a
  generator, and it belongs to nobody. So an enemy's generator has to be captured, not shot
  to pieces.

The hexagon asks for none of this. It only wants the hero.

| mission | the teleport is | generators at the start |
|---|---|---|
| Training Mission 04 | neutral | 1, the player's |
| C01 M04 | the enemy's | 1 the player's, 1 the enemy's |
| C02 M04 | the enemy's | 2, the enemy's |
| C03 M04 | the enemy's | 1, the enemy's |

The small Main Teleport in C01 M01 has none of these places and takes nobody anywhere.
*The Last Gate* (C05 M01) has a way out in its large ruin instead, which asks for nothing but
the hero either.

### Taking it with something else than the hero

No order sends a unit to the Main Teleport. But a small machine that is *driven* into its pod
room takes it like any other building, and the hero can then walk through.

What decides is the tower's door. It lets a ball of 3.17 m in radius through. Every tiny
machine fits, and nearly every small one. No medium or large one does. In Mission 04 that
means the helicopter, driven from the mobile headquarters.

## A neutral unit is taken by the hero

Some missions have vacant warbots standing about, which belong to a neutral clan. The hero can
take them without a pod.

1. **He comes near.** The first time such a unit is within his sensor range, the game says
   *"Vacant vehicle detected..."* and makes it [his target](../25-sensors/).
2. **He walks up to it**, to within 20 m, on foot.
3. **He presses Enter**, with the unit as his target. It is the player's at once.

**If it is a large warbot with its turret still working, he is also in it.**
[Boarding](../39-boarding/) is the same key. Any other unit answers with one of the voices that
acknowledge an order.

- **Only neutral units can be taken like this**, never an enemy's or an ally's.
- **It costs none of the clan's CPUs**, the
  [limit on how many robots a clan may have](../23-economy/ore.md#how-many-bots-a-clan-can-have).
- **Its emblem changes** to the player's.
- **The AI does not seem to do this.** A search found no way for the computer's clans to take a
  neutral unit. That is not a proof.

The campaign has 22 neutral units: 18 warriors, two mobile headquarters, a builder and a
transport. One of the headquarters is in Mission 04. The first Enter takes it and puts the
hero aboard, and a second opens its [command view](../40-command-mode/).

## Clans and owners

Every clan in a mission has a type:

| type | clans in the shipped missions |
|---|---:|
| nature, the animals | 15 |
| player | 37 |
| enemy | 30 |
| neutral | 19 |

The type is not the same as how two clans feel about each other, which a mission sets
separately ([25-sensors](../25-sensors/)). It decides a few things by itself:

- The AI does not pick animals or neutrals as targets on its own.
- Their robots never send themselves to a dock.
- The hero can take a neutral clan's units.

**Neutral clans own buildings too**, 28 of them: factories, an Outpost, a bunker and a
generator in the training missions, and bridges. On four of the multiplayer maps a research
centre, a mine or generators lie between the players. One multiplayer map has a clan named as a
neutral that is of the enemy type.

**What is destroyed belongs to nobody, for ever.** A dead unit or building loses its owner,
and nothing can give it another: no capture and no script. That is how the rest of the game
knows it is dead. The radar, the map, the target keys, the lists and the menus all pass over
it.

## What isn't known

Not seen in a recording, though the code says what should happen:

- a robot whose refit ends as it begins because the dock it picked is an ally's;
- a generator burning out, and the teleport shutting for good;
- a unit on the pod of a burnt-out building;
- a machine other than the hero taking the Main Teleport, whether the player drives it there or
  it strays onto the pod.

Not read in the code, or not settled:

- whether a medium or large machine that the player drives could get to a pod in any building
  but the Main Teleport, the only one whose door was measured;
- which computer carries out a capture in a network game. It looks to be the building owner's;
- whether opening a building first closes the wingman menu. It looks that way;
- what makes the game's interface tie its record of a unit or a building to the object itself.
