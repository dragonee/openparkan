# How the ground is drawn

The ground of a map is a mesh of triangles with two pictures laid over it: a broad one that
gives a hillside its colour, and a fine one that gives it grain up close. The sun lights
it, the fog hides it with distance, and far from the camera a simpler version of the mesh
takes its place.

The proof behind this page is in [evidence/drawing.md](evidence/drawing.md), under the same
headings. Water and lava are drawn in another way, told in [water.md](water.md).

## The fine texture over the ground

Every piece of ground wears two textures:

| | how large one copy is | what it gives |
|---|---|---|
| the ground's own texture | [70 to 512 m](file.md#the-grounds-textures) across, by the map; most often 200 or 256 | broad shapes and colour |
| the **microtexture** | 20 m across | the fine grain |

The two are multiplied together and the result is doubled. A microtexture is close to
mid-grey for this reason: where it is exactly mid-grey it changes nothing, where it is
lighter the ground gets lighter, and where it is darker the ground gets darker.

**The microtexture belongs to another material.** Each map has two lists of materials,
`Land1.wea` and `Land2.wea`. A piece of ground takes its own texture from the first list,
and its microtexture from the same place in the second. On *The Last Bastion*, mossy rock is
drawn under gravel. Eight materials serve as the grain of eighteen others.

Where a piece of ground blends two materials, the second is drawn the same way, with a
microtexture of its own.

The microtexture is on unless the setting `MicroTexturingOn` is turned off, and nothing in
the game as shipped does that.

## How the landscape is lit and fogged

The ground takes light exactly as a robot or a building does
([Light, fog and colour](../10-sky/colour-and-fog.md)). Three things matter most to how it looks:

- **There is a least brightness.** A slope that no light reaches is lifted to the
  mission's [scene colour](../10-sky/colour-and-fog.md#the-scene-colour) and no further. A
  slope the light does reach shows that light alone, with nothing added.
- **Very bright light whitens the ground.** The ground has no shine of its own, but light
  beyond full brightness is laid over its texture.
- **Fog thickens slowly at first.** It grows with the square of the distance, so the middle
  distance stays much clearer than with a fog that thickens evenly.

The band of ground laid round a building takes its light from the slopes of its own new
faces ([building-sites.md](building-sites.md)).

openparkan draws the ground this way. Set beside a recording of *The Last Bastion*'s
briefing, its colours are within about ten levels of 255 all over the ground.

## The map is stored twice, at two levels of detail

A map is divided into squares, 8 by 8 or 16 by 16 of them. For each square the map's file
holds the same ground twice: **the full mesh**, as it was made, and **a simplified one**
with fewer triangles. The simplified mesh uses only corners that the full one has.

Over all 33 maps the full meshes have 173,827 triangles and the simplified ones 102,055. In
about one square in seven the two have the same number.

## Which of the two is drawn

**The full mesh is drawn near the camera, and the simplified one from three squares away.**
The distance is counted from the square the camera is over. How far that is depends on the
map: a square is 50 m wide on the finest and 311 m on the coarsest.

The full mesh is drawn at any distance in two cases:

- **When the view is zoomed in** to less than half a radian, about 29°, across.
- **Where a building stands**, in the squares its site has changed
  ([below](#round-a-building)).

So the shape of a far hill can change as the camera comes nearer. On gentle ground the
two meshes are a fraction of a metre apart, but on steep ground they part by up to 70 m.

Only one of the two may be drawn at a time. Drawn together, they show through each other:
flat ground flickers along thin seams, and streaks appear on the ridges.

## Round a building

When a building is placed, the game cuts a hole in the ground for it and lays new triangles
round it ([building-sites.md](building-sites.md)). **Every square that one of the new
triangles touches is drawn in full detail from then on**, however far away the camera is.

Touching the edge of a square is enough. Many new triangles have a corner exactly on the
line between two squares, and whether such a square counts comes down to how the computer
rounds the last digit. The missions place 167 buildings, and by openparkan's working they
hold 766 squares at full detail. In 252 of those a triangle does no more than reach the edge.
