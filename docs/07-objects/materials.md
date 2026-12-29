# Materials

Every surface in the game, a hull, a wall, a patch of grass or a puff of smoke, wears a
**material**. A material names a picture, its *texture*, and says how the surface takes
light, whether you can see through it, whether it glows and whether it moves. The game
ships 905 of them, all in one file, `Material.lib`.

Some materials have several looks to choose from. How an object picks one, and what a
camouflaged machine wears instead of its own, is on [camouflage.md](camouflage.md).

The proof behind this page is in [evidence/materials.md](evidence/materials.md), under
the same headings.

## From a model to a texture

The triangles of a model are sorted into **batches**, and each batch wears one material.
One of the bunkers has 224 batches and uses 39 materials. A picture is found in four
steps:

1. **The model** gives each batch a number.
2. **The model's own list of materials**, a `.wea` file, turns the number into a name.
3. **`Material.lib`** holds the material of that name, and the material names a texture.
4. **`Textures.lib`** holds the texture.

One texture file can hold several pictures side by side, called **cells**. A material
shows either one cell or the whole file. The beam that marks an objective flickers
through several pictures, and they are all cells of one file.

A material holds one or more **entries**. Each is a complete description of a surface:

| an entry says | what it does |
|---|---|
| the texture, and the cell | the picture on the surface |
| the surface's own colour | how much of the red, green and blue light falling on it comes back |
| its glow | light of its own, whatever falls on it |
| its highlight, a colour and a sharpness | the bright spot where a light is mirrored |
| its strength | how solid the whole surface is, from 0 to 100% |

A material with one entry never changes. Most of the others [move](#moving-textures).

## Solid, see-through or glowing

Each material is drawn in one of three ways:

| | materials | how it is drawn | what wears it |
|---|---:|---|---|
| **solid** | 471 | it covers what is behind it | hulls, walls, most of the ground |
| **see-through** | 220 | it is laid over what is behind it, more or less strongly at each point as its texture says | smoke, dust, leaves, instrument glass, most of the sky |
| **added** | 214 | its light is added to what is behind it, so it can only make it brighter | jets, shots, lasers, splashes, shields and explosions |

In the last two, the points where the texture is fully clear are not drawn at all.

**A solid surface ignores the see-through part of its texture.** Many solid textures have
one all the same, and on most of them it is a map of where the machinery is glossy.
Anyone who draws the game again has to know this: used as holes, it eats through the
walls of buildings.

**Leaves are see-through with hard edges.** Most trees' leaves still hide the leaves
behind them, except where they are clear. The palm's do not. They are drawn with the other
see-through surfaces, from the farthest to the nearest, and lie over one another.

**The debris of an explosion is always solid**, whatever its material says
([11-effects](../11-effects/particles.md#lumps-of-debris)). An effect's
[sprites](../11-effects/sprites.md) are drawn the way their material says, and every one
the game ships is see-through or added.

## Colour and light

What a lit surface shows is worked out in this order:

1. The light that falls on it is multiplied by the surface's own colour.
2. Its glow is added.
3. Where the sum is darker than the mission's
   [scene colour](../10-sky/colour-and-fog.md#the-scene-colour), the scene colour takes its
   place.
4. The texture is multiplied by the result, and the highlight is laid on top.

The whole of it, with the fog, is in
[10-sky](../10-sky/colour-and-fog.md#how-a-surface-is-lit).

**The surface's own colour can do most of the work.** The texture of the water is a
neutral grey ripple, and all the blue is in its material. Lava is a dull pattern tinted
red. 761 of the 905 materials have a colour other than white.

**More than half the materials take no light at all.** 494 are black to light and have a
glow instead, so sun and shade make no difference to them. Nearly everything that is
added is made this way, and so is most of what is see-through.

**Highlights belong to solid surfaces such as hulls.** 261 of the solid materials have
one, and none of those that are added.

**Only one material uses its strength**, `FIRESTORM`, which fades in from nothing to
full. All the others are at 100%, and what you see through them is up to their texture.

**A model's surfaces are drawn from both sides.**

An entry holds one more colour, which drawing the surface never uses. It is the colour
that a building's glowing surfaces throw on the units in a room
([meshes.md](meshes.md)).

## Moving textures

A material with several entries usually plays them as a short film, called a **track**.
Each step of the track says which entry is shown and until when. From one step to the
next **the picture jumps and the colours glide**.

A track can be played in four ways:

- **over and over**, which most do;
- **forward and back**;
- **once**, stopping on the last step. No model wears one of these;
- **at random**, jumping from place to place. The game ships one such material and draws
  it nowhere.

Of the 373 materials that models wear, 73 move: 66 over and over and 7 forward and back.
The shortest take a tenth of a second, 31 of them take a fifth, and the longest take 14
seconds.

**The objective buoys of Mission 01 are a good example.** The beam goes through three
pictures and back in a fifth of a second, changing every twentieth. Its glow slides from
red to a pale orange and back in the same time. So it is a translucent pinkish red that
flickers toward a pale orange-white. The lamp and the ring round the foot run on the same
beat: solid surfaces that glow red and pulse five times a second.

**A model's film starts when the object is loaded.** An object placed by the mission
starts while the mission loads, and one made in play starts as it is made. So two of a
kind that were loaded apart show the same loop out of step. openparkan starts them all
at once, so its loops keep step.

Effects use neither the four ways nor the time of loading. An effect tells its material
how far along to be, from 0 to 1
([11-effects](../11-effects/particles.md#the-picture-a-particle-shows)).

**Forty-five materials have several tracks**, and these are not films. Each track is one
still look, and whoever draws the surface picks one:

- 43 are grounds. Their second look is the fine grain laid over a stretch of land
  ([03-terrain](../03-terrain/drawing.md#the-fine-texture-over-the-ground)).
- 2 are the clans' emblems, with eight looks each
  ([camouflage.md](camouflage.md#clan-signs)).

## Baked lighting

Twenty-one of the building models have light painted on in advance. Besides its texture,
such a surface wears a second picture, a **lightmap**, made for that one building. It is
a mosaic of small patches in strong greens, oranges and purples, as if coloured lamps
shone on the walls.

**On these surfaces the lightmap replaces the light of the scene.** Neither the sun nor
any lamp reaches them. What shows is the texture, times the lightmap, times the surface's
own colour, which the scene colour can only brighten. Where the surface's own colour is
white, as it is on over half of them, it looks the same by day and by night.

**The rest of the same building is lit like anything else.** The sun reaches those
surfaces indoors as it does outdoors. Nothing was found in the game that darkens the
inside of a building, though that is only a search that came back empty.

In a recording of *The Constructor*, the inside of the factory shows the effect: dark
grey metal under green lamps, and lavender walls.

The green glass of a building's [pod](../24-motion/buildings.md#the-pod-and-its-canopy)
has no lightmap. It is a see-through shell with a green glow, and from inside it tints
everything behind it.

## What kind of ground it is

A material also says what kind of ground it makes. The drawing takes no notice of this.
The game reads it where a machine touches the ground, and where a damaged piece plays its
explosion.

| number | materials of this kind |
|---|---|
| 0 to 4 | the ground |
| 5 | the skins of objects |
| 6 | plants |
| 7 | water |
| 8 to 10 | three small families |
| none | 376 materials |

Two more figures go with it:

- **A factor on a machine's speed.** It is 1 in every material, so no surface is fast or
  slow.
- **The hit points the surface takes each second** from whatever touches it: 10,000 on
  the two beds that lie under liquid, and 1,000 on two damaged bases.

What this means for a machine is in
[24-motion](../24-motion/ground.md#slopes-and-surfaces).
