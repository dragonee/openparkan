# What a shot does after it leaves the gun

A **round** is whatever a gun sends out: a bullet, a rocket, a missile, a ball of plasma, a laser
beam. Most fly straight until they hit something or run out of range. Some are **guided**. As a
rule their gun has to lock on to a target before it will fire, and the round then turns after that target.

This page follows a round from the gun to its end. How a gun comes to fire is in
[firing.md](firing.md), what each weapon's figures are in [guns.md](guns.md), and what a hit does to a
machine in [26-damage](../26-damage/).

The proof behind this page is in [evidence/rounds.md](evidence/rounds.md), under the same headings.

## Kinds of round

| round | speed | what it hurts | guided |
|---|---:|---|---|
| bullets, the rail gun's too | 250–500 m/s | the one piece it hits | no |
| lasers and tasers | 10,000 m/s | the one piece it hits | no |
| flame | 40–50 m/s | everything near | no |
| rockets | 75–100 m/s | everything near | no |
| missiles | 35–75 m/s | everything near | yes |
| howitzer shells | 85–100 m/s | everything near | yes, a little |

- **Rockets and missiles start slowly.** They leave at the speed of the machine that fired them and
  work up to their own ([firing.md](firing.md)).
- **A laser and a taser differ only in their figures.** Lasers reach 1,000 m and tasers 90 to 130 m.
  No kind of damage was found beyond *one piece* and *everything near*.
- **The hero's plasma rifle is guided too**, and so are some of the monsters' shots.

## Which target it follows

A guided round goes after the target its gun had as it left, and a gun has the target of the
[turret](../30-turrets/) it sits on.

- **On a machine the AI drives**, the AI picks the target, and the piece of it to aim at
  ([ai-fire.md](ai-fire.md)).
- **On a machine the player drives**, it is the player's own target, the one on the target panel
  ([25-sensors](../25-sensors/)). There always is one while anything is on the radar. The turrets are
  told each time it changes.

Two things are different for the player:

- **Only the guided guns are given the target.** The cannon and the laser know nothing of it.
- **Nobody aims ahead for the player.** An AI turret points at the place where a moving target and
  the round will meet.

## When a turret lets its target go

An AI turret follows the target itself, wherever it is. It keeps no "last place seen", so losing
sight of a target does not make it lose its aim.

| the target | the turret |
|---|---|
| leaves the radar, or gets more than 500 m away | goes on following it |
| changes sides, or is captured | goes on following it |
| is the hero, and he boards another machine | goes on following him, aboard it |
| loses the piece the turret was aiming at | turns to look ahead, until the AI picks another piece |
| dies, or is removed from the mission | turns to look ahead |

What happens to the turret's own machine matters as well:

- **It turns to look ahead** when the machine first comes under the AI, when the player lets it go or
  rides along and leaves the fighting to the AI, and when it is shut down.
- **It looks ahead when the player takes it over** to drive or to shoot, and is then given the
  player's target.
- **It stays as it is on a new order.** A machine that has stopped fighting still looks at its
  last target.

**The AI is slow to change its mind.** It picks a target only every 2 to 3 seconds and keeps to that one
in between. So a machine turns to a new enemy 1.2 s late on average, and may go on choosing one that has
left its radar for up to 2.7 s.

## Waiting for a lock

Before each shot a gun with a guided round checks four things:

1. **There is a target.**
2. **It is in range**: no farther than the round can fly, or than it can see. The distance runs from the
   middle of the machine to the middle of the piece aimed at.
3. **It is in front**, close enough to the line of the barrel.
4. **The lock has run out.** The target has to stay in range and in front for a set time.

If the target goes out of range or too far to the side, the lock starts again from the beginning. It also
starts again after every shot, and when the turret changes targets.

**The lock counts whether or not you hold the button.** It does not count while the gun is in the
middle of a shot. The cockpit shows how far it has got ([35-hud](../35-hud/)).

The hero's four guns:

| gun | fires at a target up to | and this far off the barrel | after a lock of |
|---|---:|---:|---:|
| plasma rifle | 150 m | 14° | 0.25 s |
| missiles | 350 m | 49° | 4 s |
| cannon | no check | no check | none |
| laser | no check | no check | none |

So the plasma rifle and the missiles do not fire at all without a target, and a missile launcher held
on one fires about 4 s after each launch is over.

**A gun with no guided round** has only the range to check, and only when it has a target. The player's
never have one, so they fire at any distance. An AI machine's do, and hold their fire while it is too far off.

The two spiders' shots are guided too, but have no lock time. Nothing in their guns holds a shot back for want of a target.

## How well it steers

Two figures say how well a guided round follows: how far off its nose it can see, and how fast it
can turn.

| round | sees to either side | up to | turns, a second | lock before firing |
|---|---:|---:|---:|---:|
| missiles, tiny to large | 46–54° | 500 m | 69–92° | 3–5 s |
| huge missile | 90° | 700 m | 74–80° | 3.5 s |
| winged missiles | 40° | 500 m | 29° | 7–10 s |
| howitzer shells | 15° | 350–400 m | 20–23° | 0.5–0.75 s |

- **A target that gets out of its sight is lost** for as long as it stays there, and the round flies
  straight on.
- **It turns cleanly.** Its movement turns with its nose, so it never slides outward in a curve.
- **It aims at the middle of one piece of the target.** For the player's rounds that is the piece all
  the others hang from. For an AI machine's it is the piece the AI chose. When that piece is destroyed the
  round goes for the one the others hang from, and when the target is dead it stops steering.
- **It does not look where it is going.** A winged missile flies straight at its point, so a crest
  between it and a tower on a hill takes the missile.

## How a round ends

| a round that | does this |
|---|---|
| hits something | explodes where it stopped |
| runs out of range | goes off in the air |
| reaches the edge of the map | vanishes, with no explosion |

The map has an edge overhead too, at twice the height of the highest land. The builders' beams are the
exception: they hit without exploding.

**Range is the way flown**, not the distance from the gun. A guided round uses it up along its curve.

**Distance does not weaken a round.** It hits as hard at the end of its range as at the barrel, and not
at all beyond it.

The hero's rounds at the end of their range:

| gun | speed | range | what goes off |
|---|---:|---:|---|
| cannon | 350 m/s | 500 m | a puff |
| plasma rifle | 150 m/s | 150 m | a puff |
| laser | 10,000 m/s | 1,000 m | a puff |
| missiles | 70 m/s | 350 m | a blast: 200 points, 10 m in radius |

The **puff** is 1.5 s of smoke with a glow in it, and hurts nothing. It is drawn only while *Smoke* is on in
the [effects settings](../11-effects/running.md#which-effects-run-the-settings-switch). The missile's
**blast** is a real one, and larger than the one it makes when it hits, which is 170 points in 7 m. In both cases
the round's own hit points are added to the figure ([26-damage](../26-damage/)).

## Beams

Lasers, tasers and the builders' beams are rounds like the others. What you see is a beam drawn from the
muzzle to the round.

- **The near end moves with the machine that fired.** The far end stays where the round stopped.
- **It fades after the round has stopped**, over 0.75 s for a laser or a taser. A laser needs only a tenth of
  a second for its whole 1,000 m, so nearly all you see of the beam is the fading.
- **It fades in small steps**, one every tenth of a second.

The round itself stays in the world for a while, unseen: 3 s for lasers and tasers and 11 s for the
builders' beams. Then it is removed, and the beam with it.

**A laser held down never goes out.** In a recording of Mission 01 the hero's fires about twice a
second, so each beam starts before the last has faded. After the last shot the beam is gone 0.78 s
later.

The hero's beam is two in one, a wide red and a thin yellow. Both add their light to what is behind them, so
over a pale lavender sky the beam looks pink with a white middle. How beams are laid and drawn is in
[11-effects](../11-effects/beams.md#bolts).
