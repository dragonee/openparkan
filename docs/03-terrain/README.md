# The land

Every mission is played on a map: a square of land, some 800 m wide at the least. There are
33 maps, and eleven of them have water or lava. This folder is about that land: what
its file holds, how it is drawn, what a building does to it, and how a lake mirrors what stands
round it.

It fits together like this:

1. **A map's file** holds the land as a mesh of triangles. Each knows its neighbours and what it
   is made of. The map is divided into squares, and each square lists its triangles twice, in
   full and simplified.
2. **As a mission begins, its buildings are placed** one after another. Each cuts a hole in the
   land and lays a footing round it. A building put up later does the same.
3. **In every frame the land is drawn** square by square: in full near the camera, simplified far
   away.
4. **Water and lava are mirrors.** The world is drawn a second time, from under the surface,
   to make the picture they show.

The same triangles are the ground machines stand on. That side of it is in
[24-motion](../24-motion/ground.md).

## Where to read what

| page | it answers |
|---|---|
| [file.md](file.md) | What is in a map's folder. How big the maps are. What the game knows about each triangle of the ground, and how it marks water and lava. |
| [drawing.md](drawing.md) | Why the ground has fine grain up close and broad colour from afar. How it is lit and fogged. Why a far hill can change shape as you come nearer. |
| [building-sites.md](building-sites.md) | What happens to the ground under a building. Why buildings stand on a band of stone, and at what height. |
| [water.md](water.md) | How a lake or a pool of lava mirrors the world, why the recordings show it differently from the game as installed, and why a lamp near water can go dark. |

Each page has its proof under the same name in [`evidence/`](evidence/).
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that
turned out wrong.

## Good to know first

- **Heights and distances are in metres.** *z* is up, and *y* grows toward the north.
- **Maps go by the names of their folders**, such as `SC_3` or `Tut_2`. The names of missions are
  others: *The Last Bastion* is played on `KM_6bis`.
- **The holes under buildings are not in the map's file.** The game cuts them as it places each
  building.
- **A material is not a picture.** It names one, and adds a colour and sometimes an
  animation. The land names materials only.
- **The AI has a map of its own**, another file in the same folder
  ([08-arealmap.md](../08-arealmap.md)).

## What isn't known

- Whether the graphics card counts a step of the ripple pattern out of 127 or 128. On
  Mission 01's lake it is worth about 4 cm.
- What the upright streaks in the water under the island's cliff are, 240 s into the
  recording of Mission 01: the cliff's texture, or the water's second one.
- Whether a lamp is ever put out by the water's own surface. None has been found in a
  recording.
- Whether any effect that belongs to the land or the sky itself shows over the water in
  the small mirror. They have not been gone through.
- What decides which triangles of a building's footing carry one of their marks, and how
  89 triangles on two maps came by a mark in the drawing order that nothing reads.
- Why openparkan's cut round a building differs from the game's in the last digits of some
  corners. What DirectX does to the processor's rounding cannot be read from the install.
