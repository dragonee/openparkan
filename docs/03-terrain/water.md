# Water and lava

A lake in this game is a mirror. The land, the buildings and the sky are drawn a second
time, as they would look from under the surface, and that picture is what you see on the
water. Lava works the same way.

There are two ways of doing it, and one line of a settings file picks between them. The
copy of the game this project reads has the one with ripples. Both series of recordings
were made with the other, which has none, and in which lava is much brighter.

The proof behind this page is in [evidence/water.md](evidence/water.md), under the same
headings.

## Water reflects

Eleven of the game's maps have a liquid: seven have water and four have lava. This page
calls the two ways the **small mirror** and the **full mirror**.

| | the small mirror | the full mirror |
|---|---|---|
| in `Iron_3D.ini` | `EMBM=1`, as the game's own file has it | `EMBM=0`, or no such line |
| the mirrored picture | 256 × 256 pixels for all the liquid on the map | the size of the screen |
| ripples | yes | no |
| the liquid's own texture | barely seen | plain, over the mirrored picture |
| robots and shots in it | no | yes |
| where it can be seen | the game as installed | both series of recordings |

The game asks nothing of the graphics card before it chooses. The file decides.

`REFLECTIONS=0` in the same file turns both off, and so does leaving that line out. The
liquid is then drawn with its own texture, like the ground.

In openparkan the two lines are switches in the
[video options](../43-shell.md#the-video-options).

## The mirrored eye

To make the picture, the game puts a second camera straight below the player's, as far
under the surface as the player's is above it. What that camera sees is what a mirror
would show. Anything more than half a metre below the surface is left out of it.

**The small mirror's camera looks straight up**, whichever way the player looks. Its
picture covers the rectangle that holds all the map's liquid, so every point of the
surface has a place of its own in it. How sharp the picture is depends on the size of
that rectangle:

| map | one pixel of the mirror covers |
|---|---|
| Mission 01 | 4.3 × 5.0 m |
| the finest | 0.5 × 2.6 m |
| the coarsest, a network map whose rectangle is the whole map | 14.8 m |

**The full mirror's camera looks where the player looks**, turned upside down. Its picture
goes straight into the frame.

**The order of a frame** differs too:

1. The small mirror is drawn first, before anything else.
2. The sky is drawn.
3. The full mirror is drawn over the sky.
4. The world is drawn, and with the full mirror the liquid is left out of it. The hole
   that leaves is where the mirror shows through.

**The mirror is skipped when no liquid was in view** in the frame before. That is often: on
Mission 01, looking eight ways from points all over the land, nearly half of the views
meet no water. The first frame of a mission never has a mirror.

## The surface of a lake

**With the small mirror**, the water shows the mirrored picture, moved a little by the
ripples and multiplied by the colour of the liquid in the light of the moment. The scene
draws neither of the water's own textures. The mirrored picture does hold the liquid
itself, but only as a tenth of the mix.

**With the full mirror**, three things are laid over each other:

1. the mirrored world;
2. the liquid's own texture, as a tenth of the mix;
3. the liquid's second texture, which brightens or darkens what is under it. Its middle
   grey changes nothing, a lighter spot brightens, a darker one darkens.

The third is why lava shows its bright cells there, and why a lake can be greener and
bluer than the sky it mirrors.

**With reflections off**, the liquid is drawn as a plain surface, with the same second
texture over it.

**The bottom of a lake is never drawn while the camera is above the water.** When the
camera goes under, it turns round: the bottom is drawn and the surface is not. With
reflections off, both are drawn from below. What the bottom does to a machine is told in
[24-motion](../24-motion/ground.md#water-and-lava).

## Ripples

Only the small mirror has them. They come from one small pattern of waves, 32 × 32 pixels:

- it repeats 100 times across the map's rectangle of liquid, each way, so about every 11 m
  by 13 m on Mission 01;
- it drifts slantwise, by one repeat every 10 seconds;
- it moves the mirrored picture by at most half a hundredth of the rectangle: about 5.5 m
  on Mission 01, or 1.3 of the mirror's pixels.

The files do not settle that last figure to the end. The graphics card has a small say in
it, worth about 4 cm on Mission 01.

The full mirror is not bent at all. What changes on its water is the second texture, which
steps through ten grey pictures.

## Opaque, and drawn from both sides

**Water is not see-through.** Nothing under a lake is ever mixed into its colour, with
reflections or without. Lava's material does ask to be blended with what is behind it, but
the ground is drawn without looking at that, and a liquid is drawn as part of the ground.

**Everything is drawn from both sides**: the ground, the water, models, the sky and the
pictures effects are made of. So the mirrored camera, looking up at the shore from below, sees
the underside of the land. The only thing found that is drawn from one side is a robot's
shadow, and no mirror shows that.

## What the mirror draws

| | the small mirror | the full mirror |
|---|---|---|
| the land, buildings, trees and stones | yes | yes |
| robots and other units, and shots in flight | **no** | yes |
| flashes, smoke and lamps | hidden, but for the case below | yes |
| see-through parts of models | hidden | yes |
| the clouds and the colours of the sky | yes | yes |
| the sun and the moon | no | yes |
| the glare round the sun, and the weather | no | no |
| the shadow under a robot | no | no |
| the inside of a building, seen through its door | no | no |
| the bottom of the lake | no | no |

**Effects are hidden in the small mirror by the liquid itself.** Seen from below, the
surface is nearer than anything it mirrors, and in that picture it is drawn as a solid
sheet. One kind of effect gets past it, the kind drawn
[over whatever stands in front](../11-effects/sprites.md#seen-through-what-stands-in-front).
Of everything the missions place on maps with a liquid, only a tree has one that this mirror
can show: the flash and fire as it falls. When the tree stands by the shore, they should show
in a band along the edge of the water. This follows from the code and has not been seen in a
recording, and openparkan leaves it out. The effects that belong to the land itself have not
been gone through for others of the kind.

**Small effects go sooner in the small mirror.** Whether an effect is big enough to draw is
judged by its size in the picture, and there it comes out a quarter of the size it would be on
a screen 1,024 pixels wide.

## Lamps near water

**The mirror can put out a lamp that is in plain view.** The lamps on buildings and bridges are
drawn only while one spot in the lamp can be seen
([11-effects](../11-effects/sprites.md#seen-through-what-stands-in-front)). The game checks that
once and keeps the answer until its effects next move on. The mirror is drawn before the world,
so the mirrored camera is the first to ask, and the scene goes by its answer.

So what counts is the line from the mirrored camera up to the lamp:

| the line | the lamp |
|---|---|
| goes through the surface of the water | is dark |
| comes up through the land and meets nothing more | is lit |
| meets a building, a tree or the face of a hill on its way | is dark |

The ground does not stop the line from below. The water does, because it is the only part
of the land that is solid from both sides.

It works the other way as well. A lamp hidden from the player by the deck of a bridge can
count as seen, because the mirrored camera sees it from below. It is then drawn like
anything else, behind what stands in front of it.

**Only lamps in the mirrored picture are affected**, and only those big enough to be drawn
there. With the small mirror that means a bridge's sign lamp within 313 m of the mirrored
camera, and a small lamp within 156 m. The full mirror judges them as the scene does. Any
other lamp is checked from the player's own camera.

It is not rare. From 2,501 viewpoints about the two bridges of Mission 01, each of the four
green sign lamps high on the pylons is put out in more than 1,080 of them.

**Smoke and flashes are not lost this way.** One whose point the mirrored camera cannot see is
still drawn in the scene, and hidden by what is in front of it like anything else.

**It has been seen.** In the briefing of *The Arrival*, a green lamp on a bridge pylon goes dark
for 2.4 seconds with the top of its pylon bare against the sky, while a rise of the ground
cuts the mirrored camera's line to it. In the same shot a red lamp on the deck stays dark
throughout, and its twin on the other half of the bridge, 30 m away, burns. A lamp put out by
the water's own surface has not been found in a recording.

## In the recordings

**Both series were made with the full mirror**, on two different machines.

- **Mission 01.** The hero's shots burst on the shore of the island, and the bursts are
  mirrored in the lake. The small mirror never holds a shot or a unit.
- **The Let's Play.** The lava of *The Silver Eye* (C03 M01) shows its own bright cells, with
  the building beside it mirrored in them.
- **The brightness of lava.** Of the same patch in *Foggy Island*, as red, green and blue out of
  255:

| | red | green | blue |
|---|---:|---:|---:|
| the recording | 181 | 0 | 18 |
| openparkan, full mirror | 184 | 2 | 20 |
| openparkan, small mirror | 141 | 1 | 25 |

**The lake of Mission 01** comes out as the rules above say it should:

| the open water | red | green | blue |
|---|---|---|---|
| in the recording | 115–129 | 212–228 | 239–249 |
| worked out | 123–134 | 228–255 | 255 |

Three times about 150 seconds into the recording the lake turns redder for just over half a
second. That is the light of a small target dummy blowing up on the island, one part after
another.

One thing is not settled. Later in the same recording the water under the island's cliff is
smeared in vertical streaks. They may be the texture of the cliff or the water's second
texture over it.
