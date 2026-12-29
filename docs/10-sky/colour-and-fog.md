# Light, fog and colour

The colour a hill or a robot has on the screen comes from its texture, the lights that
fall on it, and the fog between it and the camera. The mission's sky sets most of this:
the sun's two lights, the darkest colour a surface in shadow can have, and the colour and
range of the fog. All of them change with the [hour of the sky's day](day.md).

The proof behind this page is in [evidence/colour-and-fog.md](evidence/colour-and-fog.md),
under the same headings.

## How colours are mixed

The game does its sums on colours just as its files store them, in four steps:

1. The texture's colour is multiplied by the light on it.
2. Highlights are added.
3. Anything brighter than full is cut to full.
4. The fog's colour is blended in, more of it the farther away the surface is.

Nothing is converted on the way to allow for how a screen shows brightness. That matters
to anyone who draws the game again. Converting the colours to amounts of light first, and
back at the end, makes a dark patch of ground half lost in fog 22 levels of 255 too pale.

## How a surface is lit

Light is worked out at the corners of a model's triangles and spread evenly between them.
How a surface takes light is written in its **material**. At each corner the game does this:

1. **It adds up the lights.** Each gives its own colour times the material's: most where it
   falls straight on, nothing on a side turned away. The sun is a pair of lights, a main one
   and a counter light shining [the other way](day.md). A point light, such as an effect's,
   fades with distance.
2. **It adds the material's glow**, if it has one.
3. **It lifts what is too dark** to the [scene colour](#the-scene-colour).
4. **It holds back what is too bright.** Of the light beyond full brightness only a sixth
   counts, and all of it together never makes more than twice full. What is still over full
   is laid over the texture, so a very strong light whitens what it falls on.

**Shiny materials also show a highlight**, a bright spot where a light is mirrored toward
the eye. The sun's main light leaves one, and so does the light of every effect. The counter
light never does. A point light's highlight fades with distance as its light does; the
sun's does not fade.

openparkan lights its scenes this way, and comes within a few levels of 255 of the
recordings in most places compared.

## Large and small objects are lit alike

Of the 864 objects the missions place, 134 trees and 82 stones are given a size of their
own, 0.2 to 21 times the one they were made at. Units never are. The size makes no
difference to the sun's light on them: in the briefing of Campaign 02, Mission 03, a tree
at three times its size has the leaf colours that a tree of ordinary size would have.

One part in the game's files would come out too large and too bright, the radar dish of the
Large turret 09. One frame of its animation stretches it to 2.2 times its size. Nothing in
the game ever plays that frame.

## The scene colour

The sky's file gives every hour a **scene colour**, and no lit surface is ever darker than
that before its texture is put on. It is a floor, and it is not added to anything: a surface
the lights bring above it shows nothing of it.

| where and when | scene colour, red, green, blue of 255 |
|---|---|
| Mission 01, the brightest hour | 40, 40, 40 |
| Missions 03 and 04, 02:40 of the sky's day | 104, 57, 65 |
| Missions 03 and 04, 03:40 to 11:00 | 40, 40, 40 |
| Campaign 02, Mission 03, 10 s into the briefing | 96, 128, 78 |
| Campaign 02, Mission 04 | 86, 111, 67 |
| Campaign 03, Mission 02, 54 s into the briefing | 160, 42, 62 |

The chamber of the Main Teleport shows it well. No sun reaches it, its walls are red and its
field glows. Added on top, the scene colour would turn all of it grey. In the recording the
walls stay a dark red and the field blue-green.

There is only one scene colour at a time, for everything the game draws. The small pictures
of units on the HUD and in the warbot designer take it too, and it goes on changing with the
sky's clock while the designer is open. Before any sky has set it, it is a grey of a fifth
of full brightness.

## Fog

**Fog starts at the camera and thickens with the square of the distance.** At its range
nothing of the surface is left:

| distance, as a share of the range | how much of the surface's own colour is left |
|---|---:|
| a quarter | 94% |
| a half | 75% |
| three quarters | 44% |
| the whole range | none |

So things stay clear for longer than in a fog that thickens evenly, and then go quickly. The
range is set by the sky, hour by hour, between 70 and 700 m. On Mission 01 it is between 420
and 700 m.

**The fog has the colour of the horizon the camera faces.** A sky has four horizon colours,
at the four points of the compass, and the fog passes from one to the next as the camera
turns. So whatever is past the range melts into the sky behind it: in the briefing of
Campaign 02, Mission 03, a tall tree 486 m away is nearly the colour of the sky beside it.

Some things take the fog in their own way:

- **The backdrop of the sky and its nebula** take none, and neither does what is laid flat
  over the picture. The [clouds](dome.md) have a range of their own.
- **Glows**, which are drawn by adding light to the picture, fade to black. In the fog's
  colour they would brighten the air around them where they should fade out.
- **Things drawn by darkening the picture** fade to white for the same reason, and one more
  kind of see-through surface fades to a middle grey.

## Infrared

The key N switches the camera to infrared, and a lamp on the [HUD](../35-hud/) shows that it
is on. The whole view turns green, and most of it a glaring green.

Every colour but a texture's or a light's is replaced by a green about seven times as strong
as its average, so one with an average above 36 of 255 already comes out as full green. This
is done to the fog, the sky, the rain, the snow and the pictures effects are made of, and to
the materials and the scene colour before any light is added up. What follows:

- No lit surface is darker than the green in its own texture, not even in the shade.
- Only the green in a light counts. Its red and blue do nothing.
- The reflection in the water is green as well.
- There is no lens flare.
- The fog reaches as far as before.
- The HUD and the pictures of units on it keep their colours.

It is seen in one place in the recordings, for seven tenths of a second in Campaign 02,
Mission 04:

| | a second before | under the infrared |
|---|---|---|
| sky | 181, 214, 64 | 0, 253, 0 |
| sunlit ground | 101, 111, 23 | 0, 252, 0 |
| the shaded face of a hill | 44, 64, 26 | 1, 226, 1 |

All 19 recordings were looked through at one frame every three seconds, so a shorter use
could have been missed.

## The hero's picture in a pod room

A panel on the HUD shows a small figure of the hero. In the recording of Mission 04
it changes as he goes through the tower: reddish on the stair, a flat dull green in the pod
room, and lit again but dimmer in the teleport's chamber.

**It is his camouflage that does it.** A camouflaged machine
[wears the material of the floor it stands on](../07-objects/), and the figure in the panel
wears it too. How much light it gives back is then up to the floor:

| floor | light it gives back: red, green, blue | the figure |
|---|---|---|
| the pod room's glowing floor | none | flat: its own green, and the scene colour for the rest |
| a step of the stair | 87%, 41%, 47% | reddish |
| the arch and the chamber | 71% of each | dimmer |

Without camouflage the figure is lit the same on every floor. Nothing was found in the game
that would light it by the place it stands in.

## The render settings

The game reads 36 settings for its drawing from a file called `shade.cfg`. It ships without
one, so the values built into it hold, except for three that it takes from `Iron_3D.ini`.
These are the ones that say what is drawn:

| setting | as shipped | what it is |
|---|---|---|
| `LightingOn`, `SpecularsOn` | on | lighting, and highlights |
| `UseDXLighting` | off | lighting by Direct3D; the game works out all of it itself |
| `RobShadowsOn` | on | shadows of robots |
| `BldShadowsOn` | off | shadows of buildings |
| `MaxShadowsQty` | 20 | the most shadows in a frame |
| `AtmCloudsOn`, `LensFlareOn` | on | clouds, and the lens flare |
| `UseReflections` | on: `REFLECTIONS=1` in the ini | [reflections in water](../03-terrain/) |
| `UseEMBMReflections` | on: `EMBM=1` in the ini | which of two ways the reflection is drawn |
| `UseEmbossBump` | off: `EMBOSS_BUMP=0` in the ini | emboss bump mapping, relief drawn on surfaces |

**Four settings do nothing**, as no part of the game reads them: `ForceSWFog`,
`MicroTexScale`, `AtmStarsOn` and `ContrLightOn`. The first sounds as if it chose between two
kinds of fog. There is only one, and the game works it out itself.
