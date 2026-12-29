# Effects

An **effect** is anything that flashes, smokes, glows or makes a noise for a while: a
shot, an explosion, a chimney's smoke, a lamp on a wall, the dust at a walker's feet, the
sound of its steps. Lightning is one too. Snow and rain are not, and belong to
[the sky](../10-sky/).

An effect is a small file with a list of parts called **emitters**. An emitter is a light,
a sound, or one kind of picture, and each is on for some stretch of the effect's time.
From start to end:

1. A machine or a building makes an effect and hangs it on a point of its model. Or
   something is hit, and its explosion file names the effect for the surface that was
   struck.
2. The effect's time begins to run from 0 to 1, by the clock, by the stroke of a gun's
   barrel, by its owner's speed, or by the damage its owner has taken.
3. As the time goes by, the emitters come on and go off. They place their pictures, light
   what is near and play their sounds.
4. The pictures of all the effects in view are drawn over the finished world, the farthest
   first.
5. An explosion deletes itself when its time is up. A lamp stays as long as what carries it.

## Where to read what

| page | it answers |
|---|---|
| [running.md](running.md) | What sets an effect going, how it keeps time and what ends it. What the settings switch off. What an explosion plays on metal, water or a shield. |
| [particles.md](particles.md) | The ten kinds of emitter. Smoke, sparks, flying rock and domes: how they move, grow and tumble, and what is left out at a distance. |
| [sprites.md](sprites.md) | How a picture is placed, turned, coloured and stacked. Why a lamp goes out when something stands in front of it. |
| [beams.md](beams.md) | Laser beams. Trails of smoke and dust, and the volcano's plume. How a picture fades. |
| [lights.md](lights.md) | What an effect's light does to machines and to the ground, how far it reaches, and why it flickers. |
| [sounds.md](sounds.md) | When a sound plays, how far it carries, and which speaker it comes from. |

Each page has its proof under the same name in [`evidence/`](evidence/).
[references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that turned
out wrong.

## Good to know first

- **The effects are in one archive**, `effects.rlb`, 923 of them. The explosion files, `.exp`,
  are in five others, most of them in `weapon.rlb`.
- **An effect's size is not its own.** What starts it says how large it is, so one file serves
  a small explosion and a large one.
- **An effect that nobody sees goes on.** It keeps time, lights what is near and can be heard. Only
  its pictures are left out.
- **The camera is where you see and hear from**, not the machine you drive.

## What isn't known

Not seen in a recording, though the code says what should happen:

- debris that is told to fade, which by the code stays whole to the end;
- a building raised by day with its lamps lit until the sun next turns;
- a unit teleported into a building and still sunlit until it touches the floor;
- the hero's breath, which should be heard, softly. The one recording checked cannot
  show it either way.

Inferred, or fitting badly:

- An explosion can be turned by the face that was struck. That this is square to the
  face is a guess, and so is why most tested points sit a little off an effect's middle.
- How a light falls off on a lump of debris is taken from routines that look alike.
- With the plain `REFLECTION` setting, the picture size the water's mirror works its
  detail from is taken to be the screen's.
- In Part 6 the construction ray's clouds rise at even gaps of eight, which the reading
  fits poorly. That building's sphere was not worked out.
- In a recording the hero's laser looks broader near the camera than its 0.4 m, and why
  is not known.
- Whether the white flash over the mine at 0:52 of Part 6 is the lightning's own light,
  and whether the recording of *The Epilogue* was made on an AMD machine, are inferred.

Not read, or not looked at:

- what clears an effect's "drawn" mark between the water's reflection and the scene;
- how a square of the landscape is bounded when its lights are gathered, and the order
  the sources of light come in;
- what the approximate arithmetic that hides a light's disc under some triangles does
  in the other places that use it;
- what sets the one setting that would make the game mix its own sounds;
- streams timed against a recording, apart from the smoke and flame of C03 M01's
  volcanoes.

In none of the game's files: how a sound moves between the speakers, and how much the
pitch of a passing one changes. Both are Windows's own work.
