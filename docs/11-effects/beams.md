# Bolts, streams and fades

A laser's beam is a **bolt**: a row of sprites laid from the gun to the round. Smoke, dust
and spark trails are **streams**: puffs let go one after another, each left behind to live
out its own short life. This page is about how the two are laid and timed, and how every
[sprite](sprites.md) fades.

The proof behind this page is in [evidence/beams.md](evidence/beams.md), under the same
headings.

## Bolts

A bolt runs from a start point to where its effect is now. The lasers, the tasers and the
builders' beams start at the **muzzle**, and the start moves with the machine that fired.

- **It is laid as a row of sprites** along the line, one for every 50 to 250 m by the kind of
  bolt: at least one, and at most 20.
- **Its picture repeats along the beam**, every 5 m on the hero's laser.
- **Its width is the same from end to end.** The hero's laser is two bolts in one, 0.4 m and
  0.1 m wide. Most bolts keep their width. A few narrow as they age, to a half or a third.
- **It fades evenly**, from full to nothing.
- **It outlives its round.** When the round stops, the beam starts its time over and stands
  there while it fades, for 0.75 s on a laser ([29-weapons](../29-weapons/)).

In a recording the hero's laser looks broader than 0.4 m near the camera. Why is not known.

## When a stream lets a puff go

A stream lets go of one puff at a steady interval, between 0.005 and 0.2 s. It keeps a set
number of them, from 6 to 40, and each lives until that many more have followed it. So the
interval and the number together say how long a puff lasts: from 0.05 to 4.5 s.

| stream | one puff every | puffs at a time | each lives |
|---|---|---:|---|
| the hero's cannon, its smoke | 0.05 s, falling to 0.02 s | 10 | 0.5 s, falling to 0.2 s |
| a volcano's smoke | 0.08 s | 20 | 1.6 s |

- **It catches up.** After a long frame it lets go every puff it owes at once, spaced out
  along the way the effect has come. How fast the game draws changes nothing in the pace.
- **The first puff is late.** When a stream is first worked out it only notes the time, and
  the first puff leaves more than an interval after that. A stream that began long before it
  was first looked at does not start with a cloud.
- **The end is gradual.** When its time is up it makes no more puffs, and those already out go
  one at each interval.

## Where a puff goes and which way it lies

**A puff belongs to the place it left from.** It drifts and grows from there, however the
effect moves on.

**No two puffs go the same way.** Each draws by chance how far it will drift and how big it
will grow. A volcano's smoke ends 70 to 130 m up and as much as 10 m to either side, a
chimney's 35 to 65 m up. That is why a plume breaks into separate billows, and is not a smooth
cone.

**Its directions come from the way the effect was moving** as it left. When the effect stands
still they come from the effect's own directions, and now and then a puff is turned another way
([particles.md](particles.md)).

**It faces the eye**, and its three sizes stretch it along those directions. In most streams
each size is drawn by chance on its own, so a puff is seldom exactly as wide as it is tall.

**Its size is in metres**, whatever the scale of the effect or of the object it hangs on. The
same spark trail, growing from 0.1 m to 0.5 m, is used behind 32 different effects and is the
same size behind all of them.

## A volcano's smoke and glow

C03 M01 has four volcanoes, and in one recording the hero walks toward the second. It shows most
of what is above at work:

- **The smoke** leaves the crater as a puff every 0.08 s, twenty at a time, and climbs about
  100 m in 1.6 s. In the recording a billow crosses the whole plume in 1.4 to 1.8 s.
- **The flame** under it is slower: 7.5 to 22.5 m up in 0.64 s.
- **The glow** on the crater is made of puffs 8 to 10 m wide. In the recording it is 7 to 9 m
  across, and its size flickers 12.5 times a second, once for each new puff.

**The mountain can hide its own glow.** The glow is hidden by whatever solid stands in front of
it, and on one of the four volcanoes it stands 0.3 m *under* the peak, so the top of the mountain
cuts away its lower half. From where the hero starts the mission, the side of the cone hides more of
it still.

The shape of the peak changes with distance too. The land is drawn in squares of 106 m, and from
three squares away in its coarser version
([03-terrain](../03-terrain/)). On that volcano this turns a rounded summit into a pointed one.

## How a puff fades

Every puff, bolt and sprite has a strength that runs from one value to another over its life.
Nearly all puffs fade out, a few hold and a very few grow stronger. At nothing, the sprite is not
drawn at all.

- **Strength is transparency.** The colour stays that of the material
  ([sprites.md](sprites.md#what-colour-a-sprite-is)). The hero's laser is red and pink by its
  material, though the picture it is drawn with is grey.
- **Some sprites add their light to what is behind them**, and do not cover it. Over the
  lavender sky of Mission 01 the laser adds up to a broad pink band, and its yellow middle comes
  out white.
- **Lumps of debris do not fade** ([particles.md](particles.md)). They are solid shapes and not
  sprites.
