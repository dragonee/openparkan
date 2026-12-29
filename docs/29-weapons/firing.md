# Firing

Between pressing the button and a round leaving the barrel, a gun goes through several steps. It must be
selected, and ready, and have the energy and the ammunition. Then its barrel starts to move, and the round
leaves when the barrel is halfway. So no shot is quite instant, and how fast a gun can fire depends on its
barrel as much as on the figures of its stat panel.

The proof behind this page is in [evidence/firing.md](evidence/firing.md), under the same headings. What a
gun is made of is in [guns.md](guns.md), and what happens to the round in the air in [rounds.md](rounds.md).

## The button reaches the selected guns

Holding the left mouse button fires every gun that is **selected**, all of them together. The keys 1 to 8
each switch one gun on or off, and 0 selects them all. The game also has commands for firing one given gun,
or every gun, selected or not.

**What is selected at the start:**

- On the hero, the cannon and the laser. The plasma rifle and the missiles are not. So in Mission 01 the
  button fires the cannon and the laser together, until a number key changes that.
- On any other machine, every gun.

**The hero's guns sit on arms.** Selecting a gun unfolds its arm, and deselecting it folds the arm away.
Either takes half a second. As a mission begins, the arms of the cannon and the laser unfold, and the other
two stay folded. No other machine has such arms.

## Who may drive a unit's guns

Every unit can be driven by the player or by the AI, and the game shares it out between them in groups of
parts. The turret, the guns and the hero's arms are one group. The camera and the radar are another, the
engines a third, and the shields and armour a fourth.

- **The hero** belongs to the player whole. None of the AI's parts run on him.
- **A robot the player takes over** is handed to him, guns and all. The game can also leave the driving to
  the AI while the player has the rest, or leave the AI the driving, the weapons and the shields.
- **When the player lets go**, all of it goes back to the AI.

There is also a state in which neither of them drives.

The button works on a robot's guns once the player has taken it over, and the selection then says which
of them it reaches.

## From one shot to the next

Before it starts a shot, a gun checks these things, in this order:

1. it has not been destroyed;
2. it has a round left;
3. it has the energy for a shot in its [capacitor](guns.md#a-gun-is-a-capacitor-a-magazine-and-a-clock);
4. it is [ready](#a-gun-is-ready-once-its-arm-is-out);
5. its target is in range and in front of the barrel, if it has a target to mind
   ([rounds.md](rounds.md#waiting-for-a-lock));
6. the button is held, or the AI asks for a shot.

Then the barrel makes one **stroke**. It moves halfway, the round leaves, and it moves the rest of the way
and snaps back. Only now are the round and the energy taken off, and the gun waits its **interval**.

A stroke that has begun always finishes. If the button is let go in the middle, or the gun is destroyed,
the round still leaves.

**So the time from shot to shot is the stroke and the interval together.** For the hero's guns:

| gun | stroke | interval | one shot | shots a second |
|---|---:|---:|---:|---:|
| cannon | 250 ms | none | 250 ms | 4 |
| laser | 250 ms | 200 ms | 450 ms | 2.22 |
| plasma rifle | 500 ms | 250 ms | 750 ms | 1.33 |
| missiles, first tube | 1,000 ms | 1,250 ms | 2,250 ms | 0.51 over both tubes |
| missiles, second tube | 400 ms | 1,250 ms | 1,650 ms | |

The plasma rifle and the missiles also need a [lock on their target](rounds.md#waiting-for-a-lock) before
each shot, so they may fire less often than this.

The stat panel's rate of fire counts the interval alone. In play a gun held down is a little slower still,
because its stroke waits for a frame of the picture halfway through. In recordings the hero's cannon is
heard every 267 ms and not every 250
([24-motion](../24-motion/states.md#a-held-gun-loses-what-its-frames-leave-over)).

**What a gun reports.** As it goes through these steps, a gun notes where it has got to. The lamp in the
[weapons list](../35-hud/) shows the note, and the AI goes by it too:

| the gun says | when |
|---|---|
| ready | everything is in order and nobody is asking for a shot |
| locking | its target is in range and in front of it, and it waits for its lock |
| no target | it needs a lock and has nothing to lock on |
| firing | a stroke is under way |
| waiting | the shot is done, and the interval runs |
| empty | it has no rounds, or is destroyed |
| short of energy | its capacitor holds less than one shot |
| not ready, or too far | its arm is not out, or its target is out of range |
| off the barrel | the target is too far to the side |

A gun checks itself only when its next step is due, so the note can be a little out of date. *Waiting* stays
through the whole interval, even if the last round has just gone.

## A gun is ready once its arm is out

**On the hero**, a gun is ready half a second after its number key, when its arm has unfolded. The same
goes for the cannon and the laser as a mission begins. The plasma rifle and the missiles are never ready
until they are selected. A deselected gun stops being ready as soon as its arm begins to fold.

**On other machines** there are no arms to wait for. Each gun sits on a mount that tips up and down with
the turret.

**Flames are lobbed.** The rounds of the flame throwers fall as they fly. So when the AI has the turret, the
mount raises the gun above the straight line to the target, by the lower of the two arcs that reach it. If
no arc does, the gun is not ready and does not fire. A turret the player steers gets no such help.

**Nineteen of the guns on the game's machines have no mount**: those of three animals (the tushkan, the bird
and the tent animal), the gun in a builder's battle slot, and the second beam of the builder modules. They
are always ready, and shoot the way their barrels point. They are never told of the turret's target either,
so they fire without minding how far off it is. All of them shoot straight, so none needs the lift.

## Where the round leaves, and which way

A round leaves from the end of its own barrel, but **all the guns of a turret aim at one point**:

1. The game draws a line from the middle of the turret, the way the turret looks.
2. The first thing the line meets is the aim point. If that is nearer than 100 m, the point is moved out
   to 100 m.
3. Each round flies from its own barrel straight at that point.

If the line meets nothing, the rounds go the way their barrels point. So do lobbed flames, always. The
player's shots get no random spread, and are not aimed ahead of a moving target.

**The line stops at more than a round does.** It stops at the ground, at every kind of object, at the leaves
of trees and at the surface of a lake. A round flies through leaves and through water. So a gun aimed at a
lake aims at its surface, and the round goes on to the bottom.

## The round's start

The round belongs to the whole machine that fired it. It cannot hit that machine, and does it no harm
([26-damage](../26-damage/)). It is also told its shooter's clan and, if it can steer, the gun's target.

**How fast it leaves** depends on what it is:

- **Bullets, shells, beams and flames** leave at their full speed, with the shooter's own speed added.
- **Rockets and missiles** leave at the shooter's speed and no more, and then speed up by themselves. Of the
  66 rounds in the game, 14 do. They gain 10 to 150 m/s in each second. A rocket is at full speed after 0.4
  to 0.8 seconds. A winged SSM fired from rest takes 4.5 seconds to reach its 45 m/s.

What the shooter's movement adds lasts in part. A bullet fired forward from a moving machine stays faster
for good, as nothing holds a round to its own full speed. A missile is brought back to its full speed by its
own engine. Any sideways drift fades, by 3 m/s each second.

**A slow missile turns badly.** Its steering grows with its speed. Fired from a machine going 12 m/s, a winged
SSM first turns at a quarter of its rate.

One recording lets this be checked. In Part 6 of the let's play, a winged SSM strikes 9.7 seconds after it
leaves a machine 405 m away. Worked out by the rules above, it should take 10.2.

On a computer that has been on for a long time, rounds fly a little faster or slower than their figures
([24-motion](../24-motion/states.md#speed-and-the-computers-uptime)).

## What a shot plays

The flash and the sound of a shot are [effects](../11-effects/) that hang on the gun. Most of them are made
once, with the machine, and then follow the barrel. While the barrel rests they show nothing. As it moves,
they play.

**On robots and towers:**

- **Cannons** flash and sound through each stroke. The Huge Cannon is heard from up to 100 m. Its smoke is
  a separate effect, and a gun fed by a [clip](guns.md#energy-or-clips) never makes it. So most cannons and
  howitzers do not smoke. The 32 guns that take no clip and have such smoke, the *LSW-1 Warrior*'s among
  them, should make it at every shot. That has not been seen in a recording.
- **Lasers and tasers** play a sound of their own at each shot, heard from up to 100 m. A laser's comes
  twice, 0.375 seconds apart. In the recordings some shots have the second sound and some do not, which
  probably depends on the frame rate.
- **Flame throwers** sound through each stroke, as cannons do.

**On the hero:**

- **The cannon** has one flash until the round leaves and another from there on, with smoke and
  its sound all through.
- **The laser and the plasma rifle** start their sound a quarter of the way into the stroke.
- **The missiles** show nothing at the barrel. The sound of the launch belongs to the missile.

**The hero's arms have sounds too**, heard up to 20 m away. One plays as a gun is selected, just after its arm
starts to unfold, and again as the gun is deselected. An arm folded before it was all the way out makes no
second sound. This is worked out from the code, and one step of it has not been read.
