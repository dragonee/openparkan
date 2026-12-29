# The sounds in an effect

Shots, impacts, footsteps, engines, doors and the calls of animals are all played by
effects. An effect's file can hold sounds beside its pictures and lights. The game
decides when each one starts, where it is and how far it carries. Then it hands the
sound to Windows, which does the mixing.

The proof behind this page is in [evidence/sounds.md](evidence/sounds.md), under the
same headings.

## When a sound plays

An effect's time [runs from 0 to 1](running.md#effect-time-from-0-to-1), and its sounds go by
it in one of two ways:

- **A one-shot** starts at the moment the time goes past a set point. If it is still playing from
  the last time, it stops and starts again. There are 411 of these, among them every footstep and
  the four sounds of the hero's arms.
- **A loop** plays for as long as the time is between two points, and begins again each time it
  ends. There are 106 of these: the engines of chassis, doors, the calls and breath of animals, and
  the [hero's breath](#the-heros-breath).

Switching an effect off stops its sounds.

**A one-shot can also play on the way back.** The end of an effect's time counts as its beginning. So
when the time has reached exactly 1 and then falls, the sound's point is passed again and the sound
plays. If the time turns back before it gets to 1, the sound stays silent. This follows from the code
and has not been checked against a recording.

## Where a sound comes from

A sound stands at its effect and moves with it. Nearly all are at the effect's own middle. Only 24 of
the 517 are not. Lightning's stands 1 m off, and 23 loops stand 3 m off: the calls and breath of
animals, some sounds of trees, and the hero's breath. The hero's breath is the only one of them that is
changed much by it, because the others carry so far that 3 m hardly matters.

The file also gives a speed to play the sound at. It is the natural speed for all but one.

## How a sound is heard

**You hear from the camera**, wherever the picture is seen from, and not from the machine you are
driving. Left and right are the camera's own.

For each sound the game hands over its place, how fast its owner is moving, the speed to play it at, and
two distances, *near* and *far*. For the camera it hands over its place, the way it faces and how fast it
is moving. Direct3D Sound, a part of Windows, does the rest. The game has a mixer of its own as well,
but it is never used.

- The sound is stereo, 16 bits, at 22,050 samples a second, on the computer's default device.
- The game never says what speakers there are. That is left to the setting in Windows.
- The two speeds of movement let Windows change the pitch of what rushes past. How strongly it does so is
  not in any file of the game's.

## How loud it is

Loudness goes by the distance from the camera:

| distance | how loud |
|---|---|
| up to *near* | whole |
| twice *near* | half, which is 6 dB down |
| ten times *near* | a tenth |
| past *far* | silent |

**Past *far* nothing plays at all.** A one-shot that gets there is ended. A loop is stopped, and goes on
from where it stood once it is near enough again.

Of the 517 sounds, 160 are whole to 3 m and heard to 40 m, and 120 are whole to 10 m and heard to 100 m.
The next commonest carry from 3 to 50 m, from 10 to 80 m and from 15 to 300 m. The large explosion of an
animal is whole to 20 m and heard to 200 m. The hero's own cannon is whole within 10 m.

The law by which the sound falls off is Microsoft's, from its own documentation. The two distances, and
what happens past the far one, are the game's.

## Between the speakers

This part is Windows's work, and what is said here comes from Microsoft's documentation. The game asks for
the plainest kind of stereo:

- A sound straight to the left comes from the left speaker alone, and one straight to the right from the
  right alone.
- **Height makes no difference**, except that it adds to the distance. A sound straight overhead is in
  the middle.
- **A sound behind you is just like one in front**, as loud and on the same side.
- A sound closer than *near* is whole, and still comes from its own side.

A sound card that could place sounds by itself was given the first chance to do so, and would do it in its
own way.

How a sound shifts between the middle and either side is not known, because no file of the game's holds
it. openparkan takes the sine of the angle, and it does not change the pitch of what rushes past.

## The hero's breath

In the hero's own view his breath should be heard, softly and all the time. It is a recording of 3 seconds
that starts again each time it ends. It plays 3 m under his mouth, about 3.2 m from the eye. Its near
distance is only 1 m and its far one 4 m, so it is heard at about a third of its loudness, 10 dB down.

**No recording settles it.** In the one of Mission 01 the breath cannot be found. But when it is mixed in as
loud as an effect reaches that recording, it cannot be found either, so nothing follows from its absence.
Nothing that was read in the game keeps it silent, and openparkan plays it.
