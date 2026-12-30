# Speed, turning and load

A chassis sets how fast a machine can go, how fast it turns and how fast it
gathers speed. Its engine, its load, the damage it has taken and the ground under
it then bring the speed and the turning down. Most warbots run at under half of
the "Max speed" on their chassis's stat panel.

The proof behind this page is in [evidence/speed.md](evidence/speed.md), under the
same headings.

## How fast a machine goes

A machine is told what part of its top speed to go at, by the player's keys or by
the AI. Its speed moves toward that at a fixed rate and stops there. The rate is
the chassis's acceleration, and neither load nor damage changes it.

**The top speed** is the chassis's own, times four things, and never more than the
chassis's own:

- **The engine**: 0.7 for a Mk1, 0.8 for a Mk2, 0.9 for a Mk3 and 1.0 for a Mk4. A
  robot has one engine.
- **The damage to the body and the running gear.** Every chassis's engine sits on
  its body, so a robot whose body is down to half its hit points has half its
  speed. The hero is no exception. The average life of the
  [running gear](#running-gear-legs-wheels-and-tracks-by-side) counts in the same
  way.
- **The load**: from 1 when empty down to a half when fully loaded.
- **The ground** ([ground.md](ground.md)).

**Turning** goes by the engine and the damage in the same way. Load matters more:
with a sound Mk4 engine, an empty machine turns at twice the chassis's figure and
a full one at half of it.

**A flat battery does not slow a machine**, as far as can be found. Its engine
gets less power, but nothing was found in the game that turns that into a lower
speed.

The limits are worked out again whenever a part is damaged or lost. This is what
some of the units in the training missions get, undamaged and on ordinary ground:

| unit | engine | share of the payload free | chassis's top speed | its own |
|---|---:|---:|---:|---:|
| the hero | 1.0 | 99.97% | 14.0 m/s | 14.0 m/s |
| Mission 01's Tiny Spider | 0.7 | 19% | 26.4 | 11.0 |
| Mission 01's helicopter | 0.8 | 6% | 33.3 | 14.1 |
| Mission 01's M-2f flyer | 1.0 | 10% | 34.7 | 19.0 |
| Mission 03's three enemy flyers | 0.8 | 0 to 13% | 44.4 | 17.8 to 20.0 |
| Mission 03's transport | 1.0 | 44% | 33.3 | 24.0 |
| Mission 04's HQ | 1.0 | 11% | 26.4 | 14.7 |

## The chassis, in the game's own units

These are the figures before engine, load and damage. The slope is the angle past
which a machine the player drives is braked ([ground.md](ground.md)).

| chassis | code | max speed, km/h | acceleration, m/s² | payload, t | slope |
|---|---|---:|---:|---:|---|
| Tiny Spider Chs | T-12w | 95 | 32 | 3.25 | — |
| Tiny Helicopter Chs | T-2 | 120 | 40 | 2.775 | — |
| Small Walking Chs | S-12w | 100 | 34 | 6 | 34° |
| Small Wheel Chs | S-31 | 120 | 50 | 6.5 | 34° |
| Small Track Chs | S-42t | 105 | 40 | 7.5 | 34° |
| Small Flying Chs | S-2f | 160 | 50 | 4.25 | — |
| Small Flying Chs | S-4f | 135 | 80 | 5.5 | — |
| Small Flying Chs | S-6f | 126 | 50 | 10 | — |
| Small Flying Chs | S-7f | 108 | 60 | 1,000 | — |
| Medium Walking Chs | M-12 | 90 | 30 | 28 | 34° |
| Medium Wheel Chs | M-32 | 110 | 40 | 32 | 34° |
| Medium Track Chs | M-42t | 95 | 30 | 36 | 34° |
| Medium Flying Chs | M-2f | 125 | 50 | 24 | — |
| Large Walking Chs | L-12w | 85 | 20 | 65 | — |
| Large Wheel Chs | L-32 | 95 | 40 | 70 | 34° |
| Large Track Chs | L-42t | 90 | 26 | 80 | 34° |
| Large Flying Chs | L-2f | 110 | 44 | 55 | — |
| Large Flying Chs | L-7f | 108 | 44 | 1,000 | — |
| Large Flying Chs | L-8f | 72 | 12 | 1,000 | — |
| Transformer Chs | L-22w | 90 | 12 | 500 | 34° |
| Small Tower | L-22w | 0.72 | 2 | 1,000 | 34° |
| the hero | HERO | 50.4 | 140 | 10,000 | 34° |

The Small Tower does carry the Transformer's code. A payload of 1,000 or
10,000 t seems to stand for no limit.

## What a machine carries

A unit's weight, the "Weight" on its stat panel, is the sum of:

- the body of every part, worked out from its size;
- its armour, by the area it covers;
- its internal parts, 100 to 40,000 kg each;
- its ammunition clips, 6.25 to 6,000 kg each.

The chassis's own body does not count against the payload, but the armour on it
does. A unit can be loaded past its payload, and ten of the 382 shipped ones are.
It then goes as a full one does.

A stronger engine is heavier and draws more:

| engine | Mk1 | Mk2 | Mk3 | Mk4 |
|---|---|---|---|---|
| small | 450 kg, 0.75 a second | 675, 1.2 | 900, 1.5 | 1,350, 1.85 |
| medium | 1,200 kg, 2 a second | 1,800, 2.5 | 2,400, 3.1 | 3,000, 3.75 |
| large | 1,600 kg, 4.5 a second | 2,400, 6.8 | 3,700, 9 | 4,800, 11.2 |

**A part that is shot away takes its weight with it**, along with its armour and
everything mounted on it. The machine's speed and turning are worked out again
with the lighter load. A part that is still falling counts until it lands and is
gone, and one that stays in view when destroyed keeps its weight.

## From input to motion

The keys named here are openparkan's. In the game as first installed the arrows do what `W`,
`A`, `S` and `D` do here.

**Walking.** `W` and `S` send the machine forward or back at its full top speed,
which is 14 m/s for the hero. Letting go stops it.

**Strafing.** `A` and `D` do not move the machine sideways. They turn its hull and
walk it that way, while the turret turns back by the same amount, so the sight
stays ahead.

| keys | the hull turns | and goes |
|---|---|---|
| `A` | 90° left | left |
| `W` and `A` | 45° left | forward and left |
| `S` and `A` | 45° **right**, walking backward | back and left |

`D` is the mirror of `A`. If `W` is let go while `A` is held, the strafe carries on
at full speed.

**The mouse** queues up a turn, and the hull makes it as fast as it can. One count
of the mouse is 0.32°. The hero turns so fast that he keeps up with any hand.

**The keypad** is a cruise control. `*` is full ahead and `/` is stop. `+` and `−`
move the speed toward full ahead or full back for as long as they are held. Let go,
and the speed stays where it got to.

The ramp of `+` and `−` goes by frames and not by time. A stopped machine takes 31
frames to reach full speed, about half a second at 60 frames a second and a whole
second at 30. The full list of keys is in
[CONTROLS.md](../../CONTROLS.md), and how the game handles them in [14-controls](../14-controls/).

## The hull leans and rights itself

Which way a machine leans depends on its kind:

| | nose | sideways |
|---|---|---|
| flyers | up in a climb, down in a dive | into a turn |
| the Tiny Helicopter | down as it goes forward | the way it slides |
| wheels and tracks | up as it pulls away | out of a turn |
| walkers, the hero and four of the five animals | never leans | never leans |

The fifth animal leans as the flyers do. Flyers lean by at most 6° to 44°,
depending on the chassis. Wheeled and tracked machines pitch by 9° to 14° at most
and roll by 1° to 6°.

**Righting** turns the hull a little toward level at each step of its
[state](states.md#playing-a-state). Some chassis are level again at once, others
only slowly, and the L-8f hardly at all. "Level" is one of two things:

- **along the ground**: the six wheeled and tracked chassis, the Large Walking Chs
  in all but one of its states, the Tiny Spider in about half of its own, and two
  of the animals;
- **upright**: everything else, the hero and all the flyers among them, but for the
  Transformer in one state of its 131.

**A lean steers a machine the AI drives.** The AI gives a machine its speed
relative to the leaning hull, and the game applies it relative to the hull without
the lean. So a leaning machine does not go quite the way it was asked. A climbing
flyer turns part of its climb into speed ahead, and a diving one part of its dive.
A flyer the player drives is not affected, though he sees it lean.

The AI also sets the speed at once, with no gathering of speed to squat by. So a
wheeled or tracked machine it drives leans out of its turns and never squats.

In Campaign 4's Mission 02 this is part of what slows the monster on its raids:
with the lean, openparkan's first raid takes 87.2 s instead of 81.4, where the
recording's takes 89.4. The lean itself is seen too. In Part 3 the player's L-2f
banks 22° in half a second as he turns it.

## Running gear: legs, wheels and tracks by side

Legs, wheels and tracks belong to the left or the right side. Each side has the
average life of its parts.

- The average of the two sides slows the machine.
- The difference between them makes it veer toward the damaged side.

Twelve chassis have running gear: every walking, wheeled and tracked one, the
Transformer, the Tiny Spider, and one flyer, the S-2f. The hero and the other
flyers have none, so they never veer.

## What a full-speed minute costs

An engine at full speed draws its own figure from the table
[above](#what-a-machine-carries) every second, unless the machine's
[state](states.md#what-a-state-costs-the-engine) says otherwise.

| | a minute at full speed | of its battery |
|---|---:|---:|
| a small Mk1 engine and battery | 45 of 3,000 | 1.5% |
| a large Mk4 engine and battery | 672 of 31,000 | 2.2% |

Half speed costs half as much. The hero walks for free.

Five chassis carry a second store besides the battery fitted to them: the
Transformer, the L-7f, the L-8f, the S-6f and the S-7f have a further 1,000,000,
which gives up to 1,000 a second. The Small Tower has a generator.

## When a unit can no longer be ordered

A unit whose own top speed drops below about 0.5 m/s is given up by the AI. It is
no longer driven and refuses every order. It never goes after an enemy, turns on an
attacker, answers a call for help or goes to refit. A mission script that is
refused marks its problem as solved. Buildings are exempt.

On a machine that moves, this takes the loss of the engine or of both sides of its
running gear: its speed has to fall under 5% of what the chassis can do.

Three chassis are built that slow, at 0.2 m/s: the **Small Tower** and the two
dummies of the shooting range. The missions place 28 such towers and five dummies.
None of them can ever be given an order. A tower shoots at whoever passes all the
same, because its guns need no order ([29-weapons](../29-weapons/)).
