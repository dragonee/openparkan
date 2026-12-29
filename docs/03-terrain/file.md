# The map file

Each of the game's 33 maps is a folder, and the shape of its land is one file in it,
`Land.msh`: a mesh of a few thousand triangles, with everything the game needs to paint
them, to stand a machine on them, and to find the right one quickly. This page says what
the file holds.

The proof behind this page is in [evidence/file.md](evidence/file.md), under the same
headings.

## What is in a map's folder

The maps are under `DATA/MAPS`, a folder each.

| file | what it holds |
|---|---|
| `Land.msh` | the land itself |
| `Land1.wea` | a numbered list of materials, the ones the land is painted with |
| `Land2.wea` | a second list, just as long: for each material of the first, the one its [fine grain](drawing.md#the-fine-texture-over-the-ground) comes from |
| `Land.map` | another map of the same ground, by which the AI finds its way ([08-arealmap.md](../08-arealmap.md)) |

`Land.msh` is made of nine tables:

| for each | the tables say |
|---|---|
| corner | where it is, which way the ground faces there, where it falls on the two textures over the ground, and how much of a [second material](#the-grounds-textures) shows there |
| triangle | its [record](#what-a-triangle-records), and its place in the [drawing order](#the-order-triangles-are-drawn-in) |
| square of the map | [which triangles lie in it](#the-grid-of-squares) |

openparkan's tools can show any of it. The first of these lists every map with its size, the
second draws one from above, and the third makes a page to look at maps in 3D:

```
uv run openparkan maps
uv run openparkan heightmap SC_3 --out sc3.png
uv run openparkan viewer SC_3 Tut_1 --out viewer.html
```

## How big a map is, and which way is north

**Every map is square.** The smallest is 798 m on a side. `SC_3` is 2,490 m.

**The mesh is coarse and uneven.** On `SC_3` there is about one triangle for every 35 × 35 m
of ground, and the corners do not stand on a regular grid.

**North is up on the minimap.** In the file, *y* grows toward the north and *z* is height.
The game carries a ready-made minimap of each map. A picture of the heights made from
`Land.msh` matches it on all four maps compared, and on `SC_3`, where the other ways round
were tried as well, only with north at the top.

## What a triangle records

- **Its three corners.**
- **Its neighbours**: which triangle lies across each of its edges, or that none does,
  because the mesh ends there. Neighbours always name each other.
- **Which edge of the neighbour is the shared one.** So anything that crosses from one
  triangle to the next knows at once which side it has come in by.
- **The direction it faces.**
- **One or two materials**, by their numbers in `Land1.wea`.
- **A few marks**: that it has a second material, that it is the surface of a liquid, that it is
  the bed under one, and whether it is lava.

The neighbours are what lets a machine
[follow the ground](../24-motion/ground.md#finding-the-ground) from one triangle to the next
instead of searching for it every time.

## Water, lava and what lies under them

Eleven of the 33 maps have a liquid. Each has two layers:

- **The surface** is a perfectly flat sheet, at one height all over the map. On `SC_3` that is
  54.9 m.
- **The bed** lies under it. A lake's is the lowest ground on its map.

**The bed is what kills.** Its material takes 10,000 hit points a second from whatever
stands on it, the same under water as under lava
([24-motion](../24-motion/ground.md#water-and-lava)).

**The blue of water is its material's.** The pictures it is made with are grey: ten patterns
of ripples, shown in turn. Water is not see-through, though the bed under it may suggest it
([water.md](water.md#opaque-and-drawn-from-both-sides)).

**Lava is marked by a mark that is missing.** On 29 of the maps every triangle carries it but
lava and the bed under lava. The other four maps have no lava and never use the mark. A program
that reads the file has to ask first whether a map uses it at all, or it will take those
four for lava from end to end.

## The ground's textures

**A triangle names a material, not a picture.** The material says which picture to use, what
colour to give it, and whether it is animated, just as on a robot or a building
([07-objects](../07-objects/)).

Two pictures lie over the ground, and how they are put together is told in
[drawing.md](drawing.md#the-fine-texture-over-the-ground):

| | one copy covers |
|---|---|
| the material's own picture | 70 to 513 m, depending on the map: 200 m on `SC_3`, 256 m on *The Last Bastion*'s |
| the fine grain over it | 20 m, on every map |

The first is laid flat over the whole map, as if from straight above. Where a point falls on
it depends on its place on the map and not on its height.

**Where two kinds of ground meet, one fades into the other.** Between 8% and 30% of a map's
triangles have a second material drawn over the first. Each corner says how much of the
second shows there, from none to all. Along the edge where such a triangle meets plain
ground of its first material, none does. Along the edge where it meets ground of its
second, it covers the first completely. The change happens in between, within the one
triangle.

## The grid of squares

A map is divided into equal squares, 16 by 16 on 28 of the maps and 8 by 8 on five. The file
says which. A square is between 50 m and 311 m wide.

**The grid is how the game finds the ground.** It works out straight from a place on the map
which square that is in, and so which triangles to look at. There are no smaller squares
inside the squares.

**Each square lists its ground twice**: once in full and once simplified, for when it is far
away ([drawing.md](drawing.md#the-map-is-stored-twice-at-two-levels-of-detail)). The file has room for
fifteen lists to a square, and no map uses more than these two.

## The order triangles are drawn in

The file also gives an order to draw each square's triangles in. It puts those with the same
materials next to each other, so that the game changes material as few times as it possibly can,
and it marks where each new material begins.

**The game makes this order again when a building is placed**, since a building
[changes the ground](building-sites.md).

One mark in this table does nothing. 89 triangles carry it, 76 on the map `ILKON` and 13 on
`SC_3`, and nothing in the game looks at it. How it got there is not known.
