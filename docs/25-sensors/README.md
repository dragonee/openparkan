# Sensors: who sees whom

Every robot carries a radar and a detection shield. The radar lists the units and
buildings near it. The shield makes its owner harder to find, and **camouflage**, which
is one of the shield's modes, makes it harder still. What is on the list decides what the
player can target and what the AI attacks.

In play very little is hidden. A machine without camouflage is found at 96% of a radar's
range or more.

The proof behind this page is in [evidence.md](evidence.md), under the same headings.

## What a radar is

A robot's radar is a part, fitted in its turret. All the radar parts are equally
sensitive, and all of them look every 0.75 seconds. They differ in range, which climbs
with the size and the mark:

| | MK1 | MK2 | MK3 | MK4 |
|---|---:|---:|---:|---:|
| small | 250 m | 300 m | 400 m | 600 m |
| medium | 300 m | 350 m | 450 m | 650 m |
| large | 350 m | 400 m | 500 m | 700 m |

The game shows this figure as *Sensor range*.

- **Bunkers and towers** have a radar too, of 500, 600 or 750 m. It is ten times as
  sensitive to weight as a robot's part, and less sensitive to the other two things a
  [target gives away](#what-a-target-gives-away).
- **Animals** have one built in, of 500 m.
- **No other building can see.** Factories, power plants, mines, warehouses, research
  centres, Outposts, teleports and bridges have no radar at all.

**The dish on a turret is only for show.** It turns once every two seconds, and the radar
sees all round whichever way it points. The dish stops when the radar is switched off or
destroyed, but not when it is short of power. Two of the large turrets have two dishes,
one slow and one fast. The hero's turret has none.

## How a radar looks

Every 0.75 seconds the radar takes everything within its range and tests each thing by
what it [gives away](#what-a-target-gives-away). A radar that is off or destroyed finds
nothing.

**Nothing gets in the way.** Hills and buildings do not block a radar, and there is no
jammer in the game. All that counts is the radar, the target and the distance between them.

**Some things are never found:**

- trees, stones and shots in flight;
- wrecks;
- a hero riding in a robot. The robot is found instead;
- buildings, when it is an AI unit that looks. The player's radar lists both units and
  buildings.

**Damage and lack of power weaken a radar.** They make it less sensitive, so that things
are found nearer. The range itself stays the same.

### The order of the list

The list has an order, and it shows. The rows you choose a wingman from follow it, and so
do the digits that pick one and the keys that step from target to target.

The radar goes over the map square by square; on *Interception* a square is 175 m wide.
Within a square, what stands still keeps its turn, and what has moved last comes last. So
the rows change places as the machines move about. In a recording of *Interception* three
wingmen change their order five times in under two minutes.

## What a target gives away

Three things, and one of them is enough for a radar to find it:

| | grows with | a radar part's sensitivity to it |
|---|---|---:|
| **weight** | the machine's mass | 0.05 |
| **electronics** | its surface, and the power its cameras, radar, shields, computers and repair systems ask for | 0.7 |
| **drive and weapons** | its volume, and the power its engines, turrets, guns, computers and repair systems ask for | 25 |

The names of the last two are ours. That the sizes are surface and volume is inferred from
how they grow with the machine.

Power counts as it is asked for, moment by moment. So a machine that stands still with its
guns charged gives away next to nothing by its drive and weapons, and one whose shield is
recharging gives away more by its electronics. This is worked out, not seen.

## The detection shield and camouflage

**A detection shield** is a part in the chassis, and every robot with a turret has one. It
cuts all three signals the whole time. This is what is left of each while the shield is
whole and has all its power:

| shield | weight | electronics | drive and weapons |
|---|---:|---:|---:|
| small | 10% | 55% | 99% |
| medium | 10% | 38% | 99% |
| large | 2% | 1.8% | 95% |

**Camouflage** cuts what is left once more, and by the same share for all three. How much
stays depends on the mark:

| shield | MK1 | MK2 | MK3 | MK4 |
|---|---:|---:|---:|---:|
| small | 100% | 16% | 9% | 6.7% |
| medium | 100% | 2% | 1.2% | 0.9% |
| large | 100% | 5.2% | 2.8% | 2.05% |

- **A MK1 shield hides nothing more.** It still puts on the look of the ground
  ([camouflage.md](../07-objects/camouflage.md#what-a-camouflaged-machine-wears)), and
  spends power on it.
- **The catalogue's figure is only text.** It prints a *Supression* of 0, 20, 35 or 50% by
  mark, which is not worked out from the real cuts.
- **It costs power**, 0.1 to 0.55 a second on top of what the shield uses. When the shield
  gets too little even for its plain work, the camouflage switches itself off. For a small
  MK2 that is at 31% of the power it asks for.
- **A voice says** when the player's camouflage goes on or off.

### When the AI uses it

A unit the AI drives looks again every 1 to 2 seconds. It turns its camouflage on when all
three of these are so, and off when one is not:

1. there is an enemy on its radar;
2. no enemy is within 150 m, measured across the ground;
3. none of its guns has fired for 10 seconds.

Starting a new task turns it off as well. Units of a neutral clan never do this, and
neither do buildings.

**It is mostly a matter of looks.** Of the 225 machines in the shipped missions that can do
it, heroes left out, 178 have a MK1. In the whole campaign, *Interception* is the only
mission where an enemy is found later because of it. Recordings do show machines wearing
the ground, and dropping it as an enemy comes close. When that happens is told in
[camouflage.md](../07-objects/camouflage.md#when-the-enemy-hides).

## How far away a machine is seen

Every signal fades with distance and is gone at the edge of the range. How far it carries
depends on its strength, the signal left by the shield times the radar's sensitivity to it:

| strength | is found out to |
|---:|---:|
| 10 | 95% of the range |
| 2 | 71% |
| 1 or less | nowhere |

From the design files we worked out how far every shipped machine shows to a robot's radar
that is whole and has all its power:

| standing still | the hardest to find | half of them are found at |
|---|---:|---:|
| detection shield on | 96% of the range | 99.7% or more |
| camouflage on | 33% | 99% or more |

- **Without camouflage only a thin rim is lost.** The worst case is the T-2 helicopter,
  found at 240 m by a radar of 250. Weight alone is enough to give every machine away.
- **Camouflage does hide the hero.** He is found at 97% of the range without it and at 37%
  with it: at 93 m by a radar of 250 m, and at 262 m by one of 700 m.
- **It does not hide him from a bunker or a tower.** Their radars still find him at 95% of
  their 500 to 750 m.
- **Moving gives most machines away.** Under camouflage only the heroes stay hard to find
  once they are going.
- **A building is found at the very edge.** All but two weigh 75,000 tonnes or more, and
  those two are in no mission.
- **A weak radar loses more.** At 40% of its power it finds the T-2 at 90% of its range
  instead of 96%.

The target dummies of Mission 01 weigh 8 and 75 tonnes, so they are found as well. In a
recording the first comes on the hero's 300 m radar at 286 m.

## What the AI sees

Every 0.5 to 2 seconds a unit goes over what its radar has found and sorts it into enemies
and friends. Machines its clan is neutral to go in neither list. It leaves out itself, all
buildings, animals, and the machines of neutral clans. An animal takes every clan but its
own for an enemy.

**It picks its targets from the enemies on that list**, and only within 500 m. Which one it
attacks is told in [31-packages](../31-packages/reactions.md#joining-a-fight), and which
one its guns turn to in
[29-weapons](../29-weapons/ai-fire.md#which-target-and-which-part-of-it). It follows that:

- a unit whose radar is destroyed picks no targets of its own;
- no unit picks a building by itself. It has to be ordered to attack one;
- camouflage does not shake off a missile that is already flying. A missile follows the
  target it was given and does not use the radar's test.

We found nothing that makes an AI unit run away from what its radar shows.

**The clan's map is another matter.** Every 2 to 5 seconds a unit reports where it is and
how far its radar reaches. The clan then notes every unit and building on the
[patches of land](../08-arealmap.md) round it, hidden or not. So a camouflaged machine
drops off the enemy's radars, but not off the map the enemy searches by.

Of each thing the map keeps its kind, its owner, its place, the life it has and would have
whole, and its guns. That is what a clan goes by when it measures
[how strongly a place is held](../15-behaviour/functions.md#how-strongly-a-place-is-held). The
map is taken afresh as a whole at least every 6 seconds. In between, a machine that has just
moved can be on it twice, and a place then counts it twice (worked out from the code, not seen).
Nothing was found that shares a map between allied clans.

## Clan relations

To each other, two clans are **hostile**, **neutral** or **allied**. The mission says which,
and three rules go before it:

- a clan is always its own ally;
- a neutral clan is neutral to everybody, and everybody to it;
- a clan the mission's file does not mention counts as hostile. *Outflanking Maneuver*
  needs this: no other clan in its file has a line about the player.

In the shipped missions the feeling is always the same both ways. Of the pairs of clans, 69
are hostile, 69 neutral and 14 allied.

**Relations only ever get worse, and only shooting does it.** Behind each stands a number
from 0 to 1. Below a third it means hostile, above two thirds allied. Every hit on a unit
takes 0.004 off what its clan thinks of the one who fired. Hits on buildings and on the hero
do not count. Every 7 to 8 seconds the clan looks at the number again, and it drifts a
little toward the resting place of its band.

| they are | what turns them |
|---|---|
| **allied** | 13 hits make them neutral, however far apart, once the alliance is about four minutes old. That number never climbs back. |
| **neutral** | 42 hits within 7 to 8 seconds make them hostile. A slow trickle is almost forgotten: at one hit every 7 to 8 seconds it takes half an hour. |
| **hostile** | They stay hostile. |

A relation always breaks on both sides at once. The hit counts are worked out from the
rules, not seen in play.

## The player's target

What the player can target is the list of the radar on the machine he drives. Left out of
it are his own hero, bridges, ruins, and enemy robots that are shut down.

**He has a target whenever there is anything on the radar.** With none, the game picks one:

1. the nearest enemy;
2. failing that, the nearest unit of his own clan;
3. failing that, the nearest thing on the list.

The target is dropped when it is destroyed, when it leaves the world, or when it is
farther off than the radar's range. All these distances are measured across the ground.

| key | what it does |
|---|---|
| Tab | the next thing on the list |
| E | the nearest enemy; if the target is one already, the next enemy on the list |
| T | the same for units of his own clan. An ally's units do not count. |
| right mouse button | whatever the middle of the view points at |

- **The right button** takes the nearest thing along the line of sight. If there is none it
  takes the one closest to the middle of the view. Pressing it again picks the next thing
  along the line. With nothing to pick it clears the target. The keys leave it as it was.
- **On Mission 01** there is one enemy, so E finds only that. The target dummies are
  neutral.
- **A vacant robot selects itself.** The first time the hero comes within radar range of a
  neutral clan's unit, it becomes his target. The game says *"Vacant vehicle detected..."*,
  and Enter then [captures it](../27-ownership/README.md#a-neutral-unit-is-taken-by-the-hero).
- **A voice warns** when an enemy comes onto a list that had none.

## Colours and markers

One rule colours everything the game marks. The first line that fits decides:

| whose it is | colour |
|---|---|
| the player's own clan | light blue |
| animals | yellow |
| a neutral clan's, such as a vacant robot | grey |
| a clan neutral to the player | magenta |
| an ally | cyan |
| an enemy | red |

It colours the marks on the [cockpit radar](../35-hud/cockpit.md#the-radar), the frame in the
[target panel](../35-hud/target-panel.md#the-distance-and-the-frame-round-the-target), the
marks on the maps, and the markers below. The corners of a
[guided lock](../35-hud/cockpit.md#the-guided-lock) are always green.

**In the cockpit nothing is drawn round the target in the world itself.** It shows by the
outline of its mark on the radar, by the frame in the target panel, and by the lock's
corners when a guided gun is selected.

### Markers in the command view

In the [command view](../40-command-mode/) a machine that is selected, or is under the mouse,
gets a marker:

- **a bracket on either side**, in the rule's colour. The gap between them closes with
  distance until the camera is 200 m away, and then stays;
- **the clan's sign and an icon** to the right of them: crates for a transport, a crane for
  a builder, crossed swords for anything else;
- **two bars** below on the left: green for life, and orange for the battery if it has one;
- **its name** above in green, if it is the player's own.

Animals and neutral machines get only the brackets and the bars. The player's own hero gets
no marker. Nor does a machine of another clan that none of the player's units, bunkers and
towers has on its radar. A building's marker is the same, with one icon for its kind in
place of the sign and the icon.

## What isn't known

- No recording we have looked at shows a machine dropping off a radar because of its
  camouflage.
- *Outflanking Maneuver* has five clans, and each lists its relations to four. Whether the
  game reads four lines there or five, and so what it makes of a fifth, is not known.
- That no AI unit runs away from what it sees rests on a search of the code, not on a proof.
- The marker's measurements come from the code. They have not been checked against a
  recording.
