# Camouflage and clan signs

A robot or a building looks the same whoever owns it, but for one thing: the **sign** of
its clan, painted on it like a badge. A machine with its **camouflage** on gives up its
looks altogether, and wears the ground it stands on.

Neither changes the model. What changes is the [material](materials.md) on it, or which
of the material's looks is shown.

The proof behind this page is in [evidence/camouflage.md](evidence/camouflage.md), under
the same headings.

## Clan signs

The sign is an emblem in a diamond, on a robot's turret or chassis or on a building. The
HUD marks a clan with the same emblem.

There is one sheet of eight emblems, and no mission has more than six clans. In the
campaign the first clan has the first emblem, the second clan the second, and so on.
Three of them have been made out in recordings:

| clan | emblem |
|---|---|
| the first, the hero's | an arrow |
| the second, often the enemy | a wedge over two leaves; from afar, a filled triangle over a bar |
| the fourth | a disc low in the ring |

Most things a clan owns carry its sign:

| | designs that carry one | of those the missions place |
|---|---:|---:|
| robots | 329 of 361 | 209 of 254 |
| buildings | 48 of 76 | 133 of 167 |
| heroes | none of 21 | none of 42 |

Everything else on them is the same for every clan.

Ten pieces of scenery carry a sign as well. It should always be the arrow, because nothing
gives scenery any other. That is inferred.

## When a sign changes

**A capture changes it at once.** The sign follows the owner, and the next frame shows the
new one.

- In training mission 4 the Large Factory wears the wedge in the briefing. After the
  player's flyer has taken it, it wears the arrow.
- In *The Convoy* a vacant warbot wears the disc, and the arrow once the hero has taken
  it.

**Loading a saved game turns every sign into the arrow.** Clans are given their signs only
when a mission starts afresh, and a save does not hold them. In one recording the enemy's
Medium Factory wears its wedge until the player loads, and the arrow from then on. The
emblems on the HUD come from the same number, so they should all be arrows too, but nobody
has looked. openparkan keeps the signs through a load, on purpose.

**In a network game, other players' buildings are never signed.** Each computer puts signs
only on its own player's buildings. Anyone else's shows the arrow, or the sign it had when
the player last held it. Robots are signed for everybody. This is worked out from the
program alone.

## What a camouflaged machine wears

Camouflage is one of the modes of the *detection shield*, the part that hides a machine
from radar ([25-sensors](../25-sensors/)). While it is on, every surface of the machine
is drawn in the material under its feet: the hull, the guns, the lights, the clan's sign,
and the parts of the cockpit the player sees from inside.

| where it is | what it wears |
|---|---|
| on open ground | the ground's material |
| where the ground blends two materials | the first alone, even where the second covers it completely |
| on the floor of a building, a bridge or another machine | the material of the very piece it stands on, so it changes from one stripe of a factory floor to the next |
| on the band of stone round a building | the first material in the map's list, a grey concrete in training mission 2 |
| in the air | the ground below |
| with nothing under it | its own skin |

It is the same material that decides
[what dust the machine raises](materials.md#what-kind-of-ground-it-is).

**Only the picture is borrowed.** It is laid on at the size of the machine's own skin and
turns with every part, and each part is lit as it always is.

**The look has nothing to do with how good the shield is.** On a MK1 the camouflage takes
nothing off what a radar picks up, and the machine wears the ground all the same.

openparkan dresses the hero, a boarded machine and the AI's machines this way.

## How it looks

**From outside**, in a recording of training mission 1, the hero is olive grass from his
launcher to his feet. Nothing is left of his silver and blue, and his cyan
and red lights are gone. You cannot see through him, and his outline stands whole against
the sky. The pattern on him is finer than on the grass beside him. When the camouflage
goes off, his own skin is back at once and all together.

**From the cockpit**, the bar with the guns along the foot of the screen changes: olive
over grass, orange over sand, and inside a building the colour of whatever piece of the
floor is underfoot. The third [indicator](../35-hud/cockpit.md#the-indicators) is lit for as long
as it lasts.

Two things can make it look as if a part had been left out:

- **A white streak stays on the hero's back.** It is a [sprite](../11-effects/sprites.md),
  and not one of his surfaces. The glare of a machine's lamps stays too.
- **The box beside that streak is nearly black.** It wears the grass like everything else,
  but its sides lean down, away from a high sun, so hardly any light falls on it. Other
  parts of him that are turned from the sun are as dark.

**A machine keeps its camouflage when its player steps out.** In training mission 2 a
flyer left on the stone round the Outpost stands there grey all over, where its own skin
is a vivid blue and yellow.

## When the enemy hides

A machine the AI drives turns its camouflage on when all three of these are so:

1. its radar has found an enemy;
2. none is within 150 m;
3. its guns have been silent for 10 seconds.

After training mission 1, every enemy unit in the campaign has a detection shield but the
lobster of *Brute Force*. Even so, you hardly ever see one hiding:

- **Most enemies shoot as soon as they find the hero.** They hide for the few seconds
  between finding him and the first shot, and again once their guns have been silent for 10
  seconds.
- **Many never find a camouflaged hero from far enough off.** A radar finds him at 97% of
  its range when his camouflage is off, and at 37% when it is on. For any radar with a range
  of up to 400 m that is less than 150 m, and by then he is too close for it to hide.
  Radars that reach farther are found in the third mission of Campaign 01, the first of
  Campaign 02, and from Campaign 03 on.

**Enemies without guns are the ones to look for.** There are three: the spider of training
mission 1 and the two transports of *Interception*. They have nothing to shoot with, so
they hide whenever an enemy is between 150 m and the edge of what their radar finds.

A recording shows the two transports doing it. As the hero walks at them from 198 m they are
brown rock, like the slope behind them. When he has come inside 150 m, each turns blue,
orange and purple again, all at once, the second 0.4 seconds after the first. The spider is
behind a cliff in its recording.

## What turns it off

- **The player's key, `H`**, which turns it on as well.
- **Too little power.** It goes off when the shield gets less power than it needs for its
  plain work. For the hero that is 27% of what it asks for with the camouflage on.
- **The AI's own rule**, for the machines it drives, and every new task it gives them.

**Shooting, being hit and capturing a building do not.** In one recording the hero's
camouflage stays on for more than six minutes, through two fights and the capture of a
Small Generator.

In another recording it goes off for no reason you can see, as the hero comes up a dark
shaft into the pod room of a bunker. The power was not short, and the bunker was not taken
until 15 seconds later. Nothing else in the game can turn a hero's camouflage off, so the
player probably pressed `H`. That is inferred; the recording has no sign of the key.
