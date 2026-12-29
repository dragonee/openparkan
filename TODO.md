# To do: the pictures

What is left to do on what the 3D viewer draws, and one fault of the engine's that was never
explained. The viewer (`uv run openparkan viewer`) shows the game's maps, and the objects a mission
puts on them, in a web browser.

Most of what this list once held is done, and the subjects' pages in [docs/](docs/README.md) say how
each thing works. Two other lists sit beside it:

- where the engine still does something other than the game does:
  [engine/STAND-INS.md](engine/STAND-INS.md);
- what nobody knows yet about the game: [What isn't known](docs/06-open-questions.md).

## The 3D viewer

The first two show in the picture. The other two can wait.

- [ ] **Blend the ground as the game does.** Where two kinds of ground meet, the game draws the
      second over the first, and both come from the map's first list of materials, `Land1.wea`. The
      viewer still takes the second from the other list, `Land2.wea`, and lays it underneath.
      What `Land2.wea` really holds is the fine grain the game lays over the ground, which the viewer
      leaves out ([how the ground is drawn](docs/03-terrain/drawing.md)).
- [ ] **Draw snow and lightning.** Rain falls in the viewer, and the others do not show. Seven
      missions have snow, which on six of them is dust, all day long. The page already gets the
      picture for it and the hours it falls. Eight missions have lightning
      ([weather](docs/10-sky/weather.md)). The sky's other differences from the game are
      [listed with the dome](docs/10-sky/dome.md#what-the-viewer-draws).
- [ ] **Skip the ground that is out of sight.** A map is stored in squares, 16 by 16 or 8 by 8, each
      with its own triangles and a coarser copy for far away. The viewer draws every square, and picks
      the coarse ground with a button. That is no loss yet: its camera looks at the whole map, and the
      largest has 6,259 triangles. It would matter to a camera that stands on the ground, which should
      also choose the level square by square ([the map file](docs/03-terrain/file.md)).
- [ ] **Show effects.** All 923 are read, and the viewer draws none of them. An explosion is over in a
      moment, and in a scene where nothing happens there is no place for one
      ([effects](docs/11-effects/)).

## The engine: a picture that differed after a quick load

On 2026-12-15, for the length of one change, a quick load of *The Convoy* (C03 M02) drew its first
pictures slightly wrong: about 3,000 pixels at the lower left were off by 2 levels in 255. A lobster
was walking jerkily in the target frame, 84 m away.

It has not come back since that change (`d3298e4`) was replaced (`5bb074f`), but its cause was not
found:

- The save is not at fault. The game's state before the save and after the load differed only in the
  handles of the effects' sounds.
- So it is something the drawing keeps for itself, which `resumed()` does not set up again after a
  load. The clock that eases the target frame is not it.

The tests that compare pictures before and after a load would catch it if it returned.

## Values the readers pass on without a meaning

The Python readers hand these on as they stand in the file. None of them changes a picture. Each is
also at the end of its subject's page, under *What isn't known*.

| what | where |
|---|---|
| what a few of the numbers in a controller file (`.ctl`) are for | [13](docs/13-control/README.md#what-isnt-known) |
| what most of a script's functions do beyond their first step | [15](docs/15-behaviour/README.md#what-isnt-known) |
| the mark that says a research tree holds debugging information, beyond the warning it brings up | [16](docs/16-research/README.md#what-isnt-known) |
| what some of the numbers saved for a device mean | [17](docs/17-saves/README.md#what-isnt-known) |
| what five kinds of component were for, which nothing in the game carries | [18](docs/18-vocabulary.md#what-isnt-known) |
| what the size letters `A` and `N` of the parts database stand for, and what its tech level was for | [19](docs/19-descriptions.md#what-isnt-known) |
| what was to move the game on to the phase `DefaultOrderPhase` waits for | [22](docs/22-settings.md#what-isnt-known) |
