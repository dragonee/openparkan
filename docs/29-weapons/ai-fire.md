# How the AI aims and fires

A machine or a building that the AI runs never chooses a weapon. It chooses one target, points every
turret at it, and lets each gun fire on its own as soon as that gun has a good enough shot. This is why an
enemy opens up with its laser from far off, and starts on its rockets only when it is close.

The proof behind this page is in [evidence/ai-fire.md](evidence/ai-fire.md), under the same headings. The
figures that say when a gun fires come from the game's code. The [last section](#what-the-recordings-show)
says which of the rules have been seen at work.

## How the AI fires

The AI goes through these steps over and over for each machine:

1. It picks one target, and one part of that target to aim at.
2. It checks once whether the machine has a clear line to that part. All its guns share the answer.
3. It points every turret at the part, ahead of it if the target moves.
4. It gives each gun a **score** for the shot. The gun may fire when the score is over a set **bar**.
5. A gun over the bar still waits for a timer of its own, and for the clear line. Then it fires one shot.

Animals are judged by a simpler rule ([below](#animals)), and a machine standing on a building is
sometimes let off the score ([below](#firing-without-aim)).

## Which target, and which part of it

**The target** is picked again every 2 to 3 seconds. Depending on what the unit has been told to do, it
aims at nothing, at a target it was given, or at one it picks for itself, such as the nearest enemy on its
radar, out to 500 m ([25-sensors](../25-sensors/)).

**The part** is the one that weighs most in this list. A damaged part weighs more than a whole one, up to
twice as much when it is nearly gone, and a destroyed one weighs nothing.

| part | weight when whole |
|---|---:|
| shield deflector | 30 |
| turret | 20 |
| gun | 15 |
| engine, radar | 14 |
| power store | 10 |
| legs, wheels or tracks | 7.5 |
| fight shield | 7 |
| repair system | 3 |
| anything else | 1 |

So the AI goes for the **deflector** first on almost everything: 435 of the game's 458 machines and
buildings. On a warbot it sits in the turret, and on the Small Bunker it stands on the roof. With the
deflector gone, the turret is next on a machine that is otherwise whole. A turret at 40% of its life is aimed
at even before a whole deflector.

The turret, the guns' range and the guided missiles all go by the middle of that one part. When it is
destroyed and the AI moves on to another, every guided gun has to start its lock again. The player's own
target is always the first piece of the thing aimed at, such as a machine's chassis.

**A lost target is not forgotten.** When the target leaves the radar, the turret goes on following it. It
follows the target itself, wherever that goes, and not the place where it was last seen. It turns back to
look ahead when the target dies or is removed ([rounds.md](rounds.md#when-a-turret-lets-its-target-go)).

## The line of fire

One straight line decides for the whole machine. It runs from the first turret to the part aimed at. Every
gun waits for it to be clear, whether it fires a laser, a guided missile or a flame thrown in an arc.

| in the way | the line is |
|---|---|
| the ground, a lake's surface, a building, a tree or a stone | blocked |
| another machine of the same owner | blocked |
| another enemy machine | clear |
| a machine of an allied clan | clear |

When the line is shorter than 20 m, the surfaces of trees and mines that shots pass through do not
block it.

**An example** is the enemy that attacks the player's Small Bunker with winged missiles on *The Convoy*. The
bunker is sunk into a plateau, and the ground hides its base until the attacker is 106 m away. The deflector
on its roof comes into view much earlier, as the attacker tops a rise 423 m off. In the recording the attacker
fires from about 405 m, and its pair of missiles hits 9.7 seconds later. Three things have to come together for that
shot: a lock of 7 seconds, the clear line, and the gun's timer. In openparkan the first missile leaves
between 404 and 439 m, depending on the timer.

## Leading a moving target

A turret aims ahead of a moving target, at the place where the target and the shot will meet. It allows for
its own machine's movement too. But one turret has one aim, and it is worked out for its **fastest** gun.

The slower guns on the same turret fire along that line too, so they are aimed too little ahead. Next to a
laser or a taser, whose shots are too fast to need any lead, the others get none at all. Of the 407 turrets in
the game's files, 160 carry guns of different speeds, and 91 of those are aimed for a laser or a taser.

openparkan's turrets do not aim ahead yet.

## When a gun opens fire

A gun's score is three numbers multiplied together: one for the distance, one for how well the turret is
aimed, and one for the gun itself.

### Distance

**Missiles, howitzer shells, flames and plasma score full marks at any distance.** Only the end of their own
range stops them.

**Other guns are scored by the speed of their shots.** The score is full out to about half as many metres as
the shot flies in a second, and falls to nothing at about twice as many. It also drops inside the last 5 m.

| speed of the shot | full score out to | fires at a target standing still from | at one running across at 14 m/s from |
|---:|---:|---:|---:|
| 75 m/s | 38 m | 55 m | 9 m |
| 200 m/s | 100 m | 146 m | 110 m |
| 500 m/s | 250 m | 363 m | 331 m |
| 10,000 m/s, lasers and tasers | 5,000 m | any distance in range | any distance in range |

The last two columns are for a warbot or a building. The speed that matters is the one **across** the line of
fire, and 14 m/s is the hero's top speed. A hero who runs round a cannon is harder to open fire on than one
who runs straight at it. Height makes no difference.

### Aim

- **The turret** has to be on its target, or nearly. About 16° to the side or 4° up or down still counts as
  on target. Outside that, the score falls the quicker the farther off and the smaller the target is.
- **The gun** has to be ready: loaded, charged, in range, not in the middle of a shot, and with its lock done
  if it is a guided one.

A turret that cannot turn far enough therefore holds its guns. The Small Bunker looks no lower than 15° below
level, and does not fire at anything more than about 4° under that.

### The bar

| who fires | the score has to be over |
|---|---:|
| a warbot, or anything else on the ground that can go 0.5 m/s or more | 0.85 |
| a building | 0.85 |
| a flyer | 0.45 |
| a gun tower | 0.45 |
| a machine so damaged that it can no longer go 0.5 m/s | 0.45 |

A machine shot down to a crawl is less careful than a healthy one.

### Heavy weapons

A shot that does more than 10,000 damage is fired only at a building. Three launchers fire such shots, all of
them **winged SSMs**: one Medium and two Large. The next gun down does 3,000.

### The wait between shots

Each gun also has a timer, on top of its own rate of fire:

| shots in its magazine | it waits |
|---|---|
| 3 or more | 30 ÷ that number in seconds, and up to as much again at random |
| 1 or 2 | 0.5 to 2 s |
| no limit | nothing |

With a clip of 18 rockets that is 1.7 to 3.3 seconds. The code can divide the wait by a figure for the
difficulty, but no unit is ever given one, so it is the same on every level. Nearly half the guns of the machines and buildings in the missions, 258 of 551, have no
limit and so no wait.

The timer is used up even when the line is blocked. A gun whose line has just cleared does not always fire at
once. It fires when its next wait is over.

### Range

A gun that is not guided does not fire past its range. For a building's guns that starts with the second
target, or the second part of the first one. The guns of three animals, the medusa, the tushkan and the bird,
have no range at all. A medusa was seen spitting from 285 m with a shot that reaches 200 m and bursts short.

## Firing without aim

A unit that **stands on a building**, such as a bridge, a landing pad or a factory's floor, fires every gun
without looking at its aim or its distance. It does so when its task is to go somewhere, to attack or to
search, and as long as its line is clear. Only the timers then hold its guns back.

In the open this never happens. A warbot sent to attack waits for its score there like any other. Buildings
do not do it either, because they are given no tasks.

## Animals

An animal is not asked for a score, whatever its distance or its aim. It has to **face its target**, with its
nose within about 32° of it, seen from above. After that it waits for the timer and the clear line as a
machine does.

- An animal that is standing idle is given no order to fire.
- Once given, an order stays until the shot is made. The small spider can therefore turn away and spit later,
  as soon as its target is back in front of its gun. Its shot is guided, and its gun allows up to 46°.

## How far towers fire

The missions place 28 gun towers, all on the Small Tower chassis. They count as very slow units and not as
buildings, so their bar is the low one, 0.45. A tower takes no orders and has no tasks. It simply fires at the
nearest enemy, as far as its gun, its radar and the AI's limit of 500 m let it.

| the tower's gun | how many | missions | opens fire at |
|---|---:|---|---|
| cannon, 200 m/s | 8 | *Outflanking Maneuver*, *The Silver Eye*, *Interception*, *Foggy Island* | 266 m |
| missiles | 10 | *The Silver Eye*, *Foggy Island*, *The Dead City*, and Campaign 2's Mission 02 | 339 to 500 m, by its radar |
| laser | 9 | *Foggy Island*, and one multiplayer map | 339 or 500 m, by its radar |
| flame | 1 | *Foggy Island* | about 202 m, as far as the flame flies |

A hero who runs round a cannon tower at 14 m/s can come as near as 248 m before it opens fire. A missile tower
needs 3.5 seconds more to lock.

**Real buildings with guns wait longer.** The Light Tower on *Interception* has the same cannon but counts as a
building, so its bar is 0.85. It fires from 146 m at most, and later at a hero who is running across.

## What the recordings show

| rule | seen? |
|---|---|
| In the open, an attacking unit holds a gun until its score is good enough | yes, on three units. A flying monster on *Brute Force* came from 205 m to 54 m twice with its plasma firing and its rockets silent |
| On a building, it fires without aim | no. No recording has such a unit in view |
| An animal holds its fire while it faces away | yes. A large spider on *The Convoy* was silent for 8.7 seconds, with its enemy up to 64° to one side. Where exactly the limit lies cannot be told |
| A turret goes on following a target its unit has lost | yes, on two of the player's own warbots. One walked for 50 seconds with its turret on an enemy 900 to 1,100 m away, when its radar reaches 350 m |
| A cannon tower opens fire at 266 m | yes. One on *Outflanking Maneuver* let the hero walk from 318 m to 267 m over 11 seconds, and fired at 254 m |
| A target running across is harder to open fire on | yes. The Light Tower on *Interception* had the hero in its sights from 175 m on, and fired both guns at once at 121 m, just as he turned toward it |

Not seen either: a taser or a flamer that holds its fire on its first target because that is out of range.
