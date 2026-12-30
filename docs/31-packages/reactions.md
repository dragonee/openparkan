# What a unit does between orders

An order says where a unit goes and what it is there for. The rest it decides for
itself: whether to take up a fight with an enemy that comes near, to turn on whoever
hit it, to go to the help of another unit, or to break off for a refit. What it is
busy with settles most of this. That is why a unit on *Guard* goes for an intruder
and one on *Standby* only shoots at him.

The proof behind this page is in [evidence/reactions.md](evidence/reactions.md),
under the same headings. The orders and the menus are in [orders.md](orders.md), and
how an attack, a patrol or a capture runs is in [tasks.md](tasks.md).

## Between orders

Four things can pull a unit away from what it is doing:

| what happens | what the unit does |
|---|---|
| its radar sees an enemy worth attacking | attacks it |
| it is hit | attacks whoever fired |
| a unit of its clan near it is hit | goes for the enemy nearest that unit |
| its life or charge is below half, or its guns are mostly dry | goes to a dock for a [refit](../27-ownership/) |

The new task is laid on top of the old one. When it is over, the old one starts
again.

### It depends on what the unit is doing

| the unit is | joins a fight | turns on whoever hit it | answers a call for help |
|---|---|---|---|
| without orders, or on *Seek and destroy* | yes | yes | yes |
| on *Guard* | yes | yes | yes |
| on *Follow me*, and armed | yes | yes | yes |
| in a fight it took up by itself | for a better target | if the one who fired is a better target | no |
| on *Attack* | no | no | no |
| on *Route* or *Standby*, carrying ore, capturing, looking for minerals, going for a refit, upgrading a building, leaving one, boarding, or shut down | no | no | no |

Most tasks let a unit go for a refit as long as it can reach a dock. *Standby*, being
shut down, leaving a building and boarding do not. A unit out to capture or to look for
minerals waits until it is down to a fifth of its life or three tenths of its charge.

### What is never pulled away

- **A builder on an order to build.** It does not break off even for a refit.
- **An animal in the middle of an attack.**
- **A building**, and every unit of a neutral clan.
- **A gun tower.** It counts as a unit that cannot move, and takes neither these tasks
  nor orders. It stands for life where the mission put it, with its guns on the
  nearest enemy within 500 m. A tower with a cannon opens fire at 266 m
  ([29-weapons](../29-weapons/)).

A unit without a weapon takes up no attack, and no unit takes one up against its own
clan. Between one interruption and the next there is a pause of 2 to 5 seconds, in
which nothing else pulls the unit away.

### When there are no orders

An animal grazes and a mine digs. A unit left idle on a building walks out of it. A
unit sent to a place, with no order to follow that one, patrols 150 m about the place
once it is there. Any other unit stands where it is.

## Joining a fight

Every 1 to 2 seconds a unit goes over the enemies its [radar](../25-sensors/) lists
and gives each a score. The score is higher for one that is already damaged and for
one with strong guns, and lower the farther off it is. Beyond 500 m it is nothing.

The unit attacks the one with the best score, so **it does not always pick the
nearest**. In our engine, over 20 missions, 26 of 88 fights began with more than one
enemy to choose from, and in 4 of those the unit passed over the nearest.

A unit on *Guard* scores only the enemies inside the ground it guards
([tasks.md](tasks.md)). A unit on *Route* or *Standby* attacks nobody, but it still
shoots: that is [the fire control's](#the-fire-control) work.

**A wingman on *Follow me* takes up fights of its own**, but only close to its leader.
Once it is more than 60 m from him the attack ends and it comes back, until the pause
is over and the next fight draws it off. In our engine the two wingmen of Mission 01
turn back 60 to 85 m from the hero. No recording we have looked at shows a wingman
leaving its leader for an enemy.

## A hit pulls a unit in

**Every hit tells the unit who fired.** It makes no difference whether a round struck
it, an explosion reached it or a shot went into its shield, or whether any of them did
damage. The unit then does three things:

1. **It attacks whoever fired**, if its task allows it. How far off the enemy is does
   not matter, nor whether the radar sees him.
2. **It holds the hit against his clan.** Each hit lowers what the unit's clan thinks
   of the other. Thirteen hits turn an ally into an enemy, and 42 within 7 to 8
   seconds turn a neutral clan. This is the only thing in the game that changes how
   two clans stand, and it only makes it worse. Hits on a hero do not count.
3. **It calls for help** ([below](#the-call-for-help)).

How far the attack may take the unit depends on what it was doing. Past the limit the
attack is dropped, and the earlier task starts again:

| the unit was | the attack is held within |
|---|---|
| without orders, or on *Seek and destroy* | 1,000 m of where it stood |
| guarding a place or a unit | the radius of its patrol + 60 m |
| guarding a building | the radius of its patrol + 80 m |
| on *Follow me* | 60 m of its leader |

These distances are measured in three dimensions, which matters to a flyer
([Mission 03](#mission-03s-last-battle)).

## The call for help

Every unit that is hit calls for help, the hero too. Buildings do not. The call
reaches every warrior of its clan within 400 m.

**They do not go for whoever fired.** Each goes for the hostile warrior, builder or
transport nearest to the unit that called, among those its clan knows of within
3,000 m. Heroes, headquarters and animals are never picked. So when a hero attacks
alone, the unit he hits turns on him, but the call finds nobody.

- A unit without orders, or on *Seek and destroy*, answers and follows the fight across
  the whole map: nothing limits how far this attack may take it.
- One on *Guard* or *Follow me* answers, but is held to its own ground as after a hit.
  One that guards a unit is let a little farther, to 1.3 times that limit.
- One that is already fighting does not answer.

**A call that finds nobody still costs something.** The unit that answered takes no
notice of anything for 2 to 5 seconds, not even of a hit on itself, and its camouflage
and its repair system have been switched off.

**Seen in a recording** of *Outflanking Maneuver* (C01 M03). Two warbots stand by the
towers' gate, and no script gives them an order. The hero's laser hits another
warbot, 345 and 383 m from them, while he is 460 m or more away. Twenty seconds later
both are some 270 m on their way, and 150 m from the player's one wingman, whose shield
is soon in the red. They never came for the hero.

## Animals and their pastures

Animals belong to nature clans, and most of these clans have pastures. A pasture is a
centre with an inner and an outer radius.

**The whole clan grazes on one pasture at a time.** After one to three minutes another
is drawn at random, which may be the same one again. An animal walks to a point close
to the centre, stands there for 5 to 15 seconds and walks to the next. Without a
pasture it grazes on the spot.

A grazing animal shoots at nothing. It attacks:

- a hostile unit that comes within the inner radius, while the animal itself is within
  the outer one;
- anything that hits it, wherever it is fired from.

After a hit, the attack is held to a time and a circle about the pasture's centre. *On
the pasture* here means within its outer radius:

| the animal is | whoever fired is | it attacks for | within |
|---|---|---:|---|
| on the pasture | off it | 20 s | the outer radius + 20 m |
| on the pasture | between the inner and the outer radius | 25 s | the outer radius + 80 m |
| on the pasture | within the inner radius | 35 s | the outer radius + 100 m |
| off the pasture | anywhere | 10 s | no limit |

Mission 02's two pastures have an inner radius of 20 m and outer ones of 50 m in the
west and 40 m in the east. Fire at an animal there from outside, and it comes after
you for 20 seconds, but no farther than 70 m from the centre in the west and 60 m in
the east.

An attack on a unit that came too near the centre lasts 20 s, and reaches the outer
radius + 80 m.

An animal fights as other units do, but changes its course more often, and three times
in ten it heads straight at its target.

## The fire control

Aiming and shooting is a job of its own, and it goes on whatever the unit's task is.
The task only says what the guns are to be pointed at:

| the unit is | its guns are on |
|---|---|
| attacking, within 200 m of its target | its target |
| attacking a unit from farther off | the nearest enemy |
| shut down, or a grazing animal | nothing |
| doing anything else | the nearest enemy |

The *nearest enemy* is the nearest one its radar lists, within 500 m. A building that a
unit attacks is aimed at from any distance ([tasks.md](tasks.md)).

So a unit on *Route* or *Standby* does not turn aside for an enemy, but it shoots at
him. The target is picked afresh every 2 to 3 seconds, and kept in between.

Buildings with guns work the same way. The radar lists only units, so the guns look
for nothing else. A neutral clan's buildings hold their fire. When the guns then open
up is in [29-weapons](../29-weapons/).

## Mission 03's last battle

*The Field Base* ends with a fight that shows most of this at work. Three enemy flyers
stand shut down on a plateau, where they neither move nor shoot nor answer fire. Once
the player has built four warbots, his own mission script sends them on patrol at the
base: two to a place 140 m from the Small Bunker, and one to a place 74 m from the
Small Generator.

| flyer | guns | reach | damage a second |
|---|---|---:|---:|
| the first of the pair | Small Autocannon | 350 m | 600 |
| the second of the pair | two Small Flame Throwers | 140 m | 420 |
| the one for the generator | Small Red Laser | 1,000 m | 336 |

What follows from the rules:

1. **They come in slowly.** A patrol flies at 80% of the top speed, here 14 to 16 m/s,
   and 15 m over the ground. The 1.4 to 1.7 km take 95 to 107 s.
2. **On the way they only shoot.** A patrol takes up fights inside its own ground, 60 m
   about its place, and they are not there yet.
3. **Hit on the way, they barely turn.** The attack is held within 120 m of the place.
   They are far outside that, so it is dropped at once and the patrol starts over.
4. **At the place they do take up fights.** The script gives the place no height, so the
   120 m are measured from height 0, and the flyers are already 99 and 106 m above it.
   That leaves them about 68 m to either side at the bunker and 57 m at the generator.
5. **The defence.** A player's warbot without orders goes for any enemy within 500 m and
   may chase it for 1,000. On *Standby* it only shoots, and on *Guard* it keeps to its
   ground. A captured Small Bunker has two Huge Flame Throwers that reach 250 m: far
   enough for the pair's place, but not for the generator's.
6. **The end.** The objective is complete when the enemy has no robots left.

**A recording agrees.** On its satellite map the pair closes at 12.7 m/s and the single
flyer at 14.2, where the rules give 13.1 to 13.8 and 14.4. The fight begins 84 s after
the order, with the pair still some 275 m short of its place but already within the
bunker's reach. *Mission complete* is up 11 s later. Who shot them down cannot be told
from the picture.
