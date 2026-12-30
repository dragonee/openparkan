# History

## Closed on this page

- **Q:** **The sound server's slots**, what message `0x38e`'s +80 float is, and how
  near, far and volume become gain.

  **A:** Answered: a sound world of `Ngi32.dll`'s
  3D sound;

  **Q:** +80 is the `DS3DBUFFER` mode,

  **A:** the "volume" is a playback rate, and
  Direct3D Sound's distance law applies
  ([How a sound is heard](evidence/sounds.md#how-a-sound-is-heard)). Taken back in
  part: +80 is kept past the `DS3DBUFFER`, where nothing reads it, and a sound past
  its far distance is silent, a loop too.

- **Q:** **What silences the hero's breath** in its own view. Not a head-relative mode: no
  buffer's mode is ever set. Not the pass its flag `0x800` waits for, which a sound never asks:
  a sound's work is done in the tick, seen or not
  ([Which draw reaches a unit's own manager](evidence/sprites.md#which-draw-reaches-a-units-own-manager)).

  **A:** Answered: nothing need. Its sound block stands at (0, −3, 0) on its frame, whose second axis is
  the turret's up, so it loops 3 m under the mouth and 3.2 m from the eye, past its near distance
  of 1: a third of whole. And the recording was never shown to lack it: its effects reach it at
  the hero's cannon's gain, 0.120, and the breath mixed in whole at that gain is found at 0 of 22
  starts by seven detectors that find it at the voices' 0.257
  ([How a sound is heard](evidence/sounds.md#how-a-sound-is-heard)).

- **Q:** **How Direct3D Sound pans** a sound about the listener.

  **A:** Answered as far as the
  game's files go: every buffer asks for `DS3DALG_NO_VIRTUALIZATION`, which Microsoft
  documents as plain left and right stereo panning, hard over at 90° and blind to
  height; the cone is never set, the speaker configuration is never set, and the
  listener is the camera the frame is drawn through, its front and top the camera's
  forward and up ([How a sound is heard](evidence/sounds.md#how-a-sound-is-heard)).
  What is left is the mixer's own curve between the middle and either side, which is
  in no file of the game's.

- **Q:** **What the eye the sprite draw is handed has been transformed by.** The emitter
  loop's context carries the instance's matrix at `+8` and a point at `+0x48`
  (`0x10008050`, `0x100080aa`), and the draw takes that point for the eye
  (`0x100093fc`). A sprite's position channel is in the frame's own space, so the
  eye must be too, and `[0x1001e0bc]` slot `0x68` — called with the matrix in `ecx`
  and the point in `edx` just before (`0x100080da`) — is where it would be put
  there; that slot is in the maths interface, outside this module, and is not read.

  **A:** Answered: slot `0x68` is `Ngi32.dll:0x100248f0`, which takes the matrix's
  translation off the point and projects it on each axis over that axis's squared
  length — the inverse of a frame whose axes are square to one another, scale and
  all ([A sprite is drawn through its frame](evidence/sprites.md#a-sprite-is-drawn-through-its-frame)).

- **Q:** **Which of the four sprite modes anything but 0, 1 and 3 uses.** Mode 2, which
  orients a sprite by its direction channel (`0x1000d110` at `0x1000986c`), is
  reached by nothing found: a bolt's sprites take mode 1 (`0x10002932`), a type-7
  burst takes 3 when its block's `+4` is 1 and 0 otherwise (`0x100019d0`), and a
  type-3, 4 or 9 sprite's own `+0xc` is never written, so it keeps whatever the
  particle was constructed with.

  **A:** Answered: it **is** written — the sprite's load
  copies the block's `+4` there (`0x100103d2`) — and of the 2013 sprite blocks 983
  are mode 0, 251 mode 1 and 779 mode 2
  ([A sprite's mode](evidence/sprites.md#a-sprites-mode)).

- **Q:** **Which of the frame's axes a type-9 dome's pole ends on**, how its texture runs
  over it, and whether it is a half or a whole.

  **A:** Answered: a unit half sphere whose
  pole is the sprite's own z — the block's direction channel in mode 2, the line to
  the eye in mode 0 — drawn from both sides, its texture laid on down the pole or
  whole on every facet by the block's +204; 122 of the 266 blocks pair up, opposite
  directions, into balls, the generator's among them
  ([Type 9 is a half sphere](evidence/particles.md#type-9-is-a-half-sphere)).


  **Q:** Still open: what gives an instance the level that picks a dome's detail and drops
  it at 4 and over.

  **A:** Answered: the draw asks the shade each time, with the camera,
  the sphere about the instance's drawing emitters and its owner's world class.
  The level is cut from the sphere's size on the screen in pixels — under 4 not
  drawn, then 3, 2, 1 under 8, 30, 70 for a unit's, a round's, scenery's and the
  landscape's effects; under 10 not drawn, then under 40, 80, 120 for a
  building's. Besides the 266 domes it **thins bursts and streams**: 215 of the
  1558 blocks lose a third of their particles at level 1, two thirds at 2 and all
  at 3, 531 lose two in seven at 3, and 812 none
  ([An instance's level](evidence/particles.md#an-instances-level)).

- **The rest of each emitter's floats.** The window, the phase, the sprite's
  moving and growing triples, the light, the bolt's segments, the stream's
  interval and lifetime, and the fade values are read, and the fade value is the
  material's ambient alpha ([above](evidence/beams.md#how-a-puff-fades)).


  **Q:** Still unnamed: what the (low, high) triples a particle's per-axis
  exponents shape are — position and size is a *guess* (types 7 and 10: +80
  and +128; type 8: +124 and +172, `0x10012030`) — and a bolt's widths +24/+28
  (a width at each end is a *guess*).

  **A:** Answered: they shape **position and size**,
  each channel a (low, high, jitter, exponent) run the particle class lerps per axis,
  and a bolt's +24 and +28 are its width at the two ends of its *window*
  ([above](evidence/particles.md#a-channel-is-a-low-high-jitter-exponent-run)).


  **Q:** When each of a burst's particles spawns, and when a stream emits its first.

  **A:** Answered: a burst is +36 groups of +40 particles, group *i* leaving
  (1 − +28) × *i* ÷ +36 of the way through the window and its particles sharing
  its age — 539 of the 1321 blocks leave in more than one — with +140 a fall under
  the world's gravity, and type 10's debris not dropped at an age of 1
  ([A burst is groups](evidence/particles.md#a-burst-is-groups-that-leave-one-after-another));
  a stream's stamp starts unset, its first update inside the window only sets it,
  and its first particle leaves more than an interval after that
  ([Bolts, streams and fades](evidence/beams.md#when-a-stream-lets-a-puff-go)).
  With the fall a burst's block is read whole: +140 is its last float before the
  material's name at +144.

- **Q:** **How an effect sprite's pre-lit vertices are coloured** (draw flags 4, FVF
  `0x1e2`): the unlit branch of `CStridedPrimitive::RenderVB` picks its vertex
  path at `0x10030104`, and none of them was followed.

  **A:** Answered: one colour on
  every vertex of the quad — the material's ambient, with the ambient alpha, where
  the fade lands, as its alpha, and the fog factor in the specular's
  ([above](evidence/sprites.md#how-an-effect-sprite-is-coloured)). *Seen*: the laser
  is red, as its materials' ambient colours are.

- **Q:** **How the shade lights with a type-1 light** — the falloff over range and
  attenuation (`EmulatePointLights`, `Terrain.dll:0x1002a130`, and the Direct3D
  path), and what the manager flags `0x80000000` and `0x20000000` mean beyond
  the two tests found.

  **A:** Answered: every lit item's vertices, an object's and the
  landscape's, take the lights the shade gathered for it through the shade's own lighter,
  `CShade::ShadeIndexedStrided` (`0x1004df70`), at light colour × cos θ × (a₀ + a₁ x + a₂ x²)
  on the share x of the range left; the landscape takes an emulated disc besides, from the
  point lights without `0x20000000`; and `0x80000000` keeps a light to its owner
  ([above](evidence/lights.md#what-a-light-does-to-a-surface)).


  **Q:** Still open: **what a light's attenuation triple is for**, since no path found
  reads it, and whether anything reaches `Ngi32.dll`'s `SetLight` (`0x10008b50`).

  **A:** Answered, and an earlier answer here taken back: the triple is the vertex lighter's
  falloff, not dead data; and a builder does hand Direct3D the item's first eight lights
  (`0x10030620`, `SetLight` at `0x10030be6`), under the setting `UseDXLighting`, which is 0
  as compiled and which nothing sets, so it does not run.

- **Q:** **Whether an object takes an effect's light**: no shipped batch carries the `0x800`
  the emulation waits for on a mesh, and no writer of it was found.

  **A:** Answered both ways.
  **No object takes the emulated disc**: the word is the file's, served out of a read-only
  view with `0x20` alone or-ed in, and 0 of the 15153 batches carry `0x800`. **Every object
  takes the lights on its vertices**, the lamps' and `mineglow`'s among them, which is what
  stands C03 M02's mine violet
  ([above](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** **What the lighter's other routines do.** The directional light's (`g_FastProc`'s `+0xc8`)
  is read only as far as its call, and the point light's specular only in outline.

  **A:** Answered: the directional routine takes the cosine against the direction as the shade
  hands it over, unnormalised, and its highlight as the mirrored travel against the way to
  the eye squared `power − 1` times (`Ngi32.dll:0x10016070`–`0x10016220`); the point light's
  highlight is the same mirror on the way to the light, times its falloff
  (`0x100166b5`–`0x10016750`); the two colours go out as bytes, × 255 and rounded to the
  nearest (`+0x54`, `0x1001d940`); and the sun's second light is the one light flagged
  against a highlight
  ([above](evidence/lights.md#what-a-light-does-to-a-surface),
  [10-sky](../10-sky/evidence/colour-and-fog.md#the-lit-colour-is-the-games-own)).
  Still open: how a landscape cell is bounded for its gather, and the order the light
  managers register in — which decides the eight the Direct3D builder would take.

- **Q:** **Which manager the gather passes over under bit 1 of the draw's mode.** One whose
  registered object answers class 7 (`0x10047633`–`0x10047653`), for an agent attached to a
  parent's node whose record carries bit 0 at `+0xc`, or a draw whose argument carries
  `0x400`. What answers class 7 — no agent's kind is

  **A:** **read**: the sky's. The atmosphere
  answers 7 at slot 11 (`Terrain.dll:0x1006faa0`), owns a light manager (`0x1006f062`), and
  the sun's two lights are made on it (`0x1007cf12`)
  ([35-hud](../35-hud/evidence/target-panel.md#the-sky-is-the-one-object-of-kind-7)). So an agent attached
  under such a node, and a draw carrying `0x400`, take no sunlight.

  **Q:** Still open: which nodes
  carry the bit.

  **A:** Answered: the record is the node's stream-1 record in its mesh, which slot 29
  of the parent's `IAnimation` hands back (`AniMesh.dll:0x10005b40`), and bit 0 is the interior:
  **273 of the install's 1845 nodes**, every `i*` node of 21 `fortif.rlb` buildings and nothing
  else. What hangs on one is whatever stands on its floor — the ground contact makes a machine
  the child of the node its face is on — so a unit or the hero inside a building takes no
  sunlight; and the draws that pass `0x400` are the placement ghost, a panel's view and the
  model views, 3 of the install's 345 calls through `+0x2c`
  ([above](evidence/lights.md#what-a-light-does-to-a-surface)).


  **Q:** Still open: what the landscape answers the attach with, and any attach that names a node
  other than the ground's.

  **A:** Answered: the landscape names **no node**. Its walk-face answer
  carries −1 at `+4` (`Terrain.dll:0x1002253c`), and the agent's handler returns on a joint of
  −1 before it asks for `IAnimation` (`AniMesh.dll:0x10007324`), so open ground is sunlit. And
  nothing else names one. The 16 calls that make an object pass −1. Of the 23 detach-then-attach
  sites, the attaches are the ground contact's placement, two re-hangs at −1 and the
  creators'. A loaded game re-hangs each object at its saved joint. The engine did as read
  ([above](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** **What lights the masts of C03 M02's Large Factory lavender.**

  **A:** the sun's second
  light, on their diffuse alone; the yellow-orange of their other side is the highlight of
  the chimneys' own `smoke_fr_02` lights on `B_PLT_01`'s specular, which the engine did not
  take ([above](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** **C03 M02's Large Factories' roofs, and the mine's glow**: the roofs violet-blue under
  their antennas in the recording and not in the engine, and `mineglow` stronger there than
  here (*seen* 2026-10-03).

  **A:** Answered: the antenna is the deflector. Its part's own load group
  hangs two `deflector` sparks whose lights, kind 7, (0, 0, 0.9) on (0, 1, 1), range 33.9 over
  the roof. Since the part's group runs in the engine, the roofs and the mine agree with the
  recording to a few units at matched briefing times: (126, 13, 100) against (125, 13, 101) by
  Enemy 1's deflector. The camera match is 42.4 s, not 42.7. Nothing was left to fix
  ([above](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** **The prologue's ground**: in C01 M01's briefing at 72 to 75 s the near ground two to three
  times as bright in the engine as in the recording, the far hills agreeing (*seen*
  2026-12-13).

  **A:** Answered: the sun's place. The game scales a keyframe's stamp by its day in 32
  bits (`Terrain.dll:0x1006d545`), and on the two 24-hour skies a stamp past 13:48:30 wraps. So
  the sun up through the prologue is its second, 8° up and setting, not its first at 60°, and
  the flat ground is held at the scene colour. The engine scaled the stamps whole; it now wraps
  them, and the near ground reads (22, 6, 0) against the recording's (19, 5, 1)
  ([above](evidence/lights.md#what-a-light-does-to-a-surface)). The sky's own colour there is
  not this, and is left.

- **Q:** **A light's colour and range jitter** (+96, +120): which stream each is drawn from,
  how often, one draw or one a channel, and whether the result is held to a bound.

  **A:** Answered: five draws on every update of a light that is on — alpha, blue, green and the
  range from the light emitters' state `Effect.dll:0x10024c80`, the red through the wrapper
  from the bursts' `0x10023688` — each a uniform in ± half of its spread, redrawn on every
  update, which is every pass while the effect is drawn and every 100 ms while it is not,
  added to the lerped value and not held to anything but the range's floor of 0.01
  where it is not above 0; 111 of the 618 blocks carry a jitter, 22 of them of the kind the
  landscape's emulation draws
  ([A light's jitter is five draws an update](evidence/lights.md#a-lights-jitter-is-five-draws-an-update)).
  *Measured* since: the pass after a draw always updates, so a drawn lamp shimmers at the frame
  rate, and a Large Factory's chimney lights change on every frame of a recording at 60 a
  second, with no held run among 111 (same section).

- **Q:** **Who passes the draw's pass argument** that flag 0x800 waits for (manager
  slot 3, `0x10004050`; the landscape's call at `Terrain.dll:0x1001f178` pushes
  one argument fewer than the slot takes), what draw flag 4 (header
  0x2000) changes in the texture choice, and header flag 0x10000.

  **A:** Answered:
  `CLandscape`'s and `CAtmosphere`'s draws, both with the key −2 and the pass **1**,
  and nothing anywhere passes 0; `0x1001f178` is a call on the areal map, not the
  manager, and takes the three arguments it pushes; draw flag 4 holds the sprite's
  **fog factor at 1**; and `0x10000` has no reader
  ([above](evidence/sprites.md#who-passes-the-draws-pass-argument)).

  **Q:** Still open: which draw
  reaches a **unit's own** manager, the one a controller drives at its `+0x3c`.

  **A:** Answered: the unit's own mesh's, at `AniMesh.dll:0x100151ea` — the receiver once
  taken for the `0x204` interface is the mesh's copy of the agent's manager — with the
  pass 1 only while the unit is seen, so **something does pass a 0**, and `0x800` means
  "only while my owner is seen"; its sprites go to the world's layer 6, or to layer 7
  with the depth test off for the unit the camera rides
  ([Which draw reaches a unit's own manager](evidence/sprites.md#which-draw-reaches-a-units-own-manager)).


  **Q:** Still open: what "seen" is measured by — which cells the landscape's draw walks, the
  sphere a mesh answers with, and which flags `CBuilding::Render` adds when — and whether a
  mesh hung on another, a gun on a turret, counts the camera as its own.

  **A:** Answered: the cells
  in the bounding rectangle of the camera's five points, each seen unless its box lies wholly
  past one plane; the mesh's parts' spheres joined, its radius raised by how far a placed node
  has gone; 3 outside the planes and `0x48` inside; and a gun does not. **And what it stops was
  overstated**: an instance's update is the tick's and no draw's, and a light and a sound have no
  draw, so an unseen owner keeps its lights lit and its loops playing, and loses its sprites
  ([Which draw reaches a unit's own manager](evidence/sprites.md#which-draw-reaches-a-units-own-manager)).


  **Q:** Still open: what the five points are.

  **A:** Answered 2026-12-18: the eye and the four corners of
  the far rectangle, 700 along the camera's forward axis by group 0's pass, whatever the camera's
  own far, spread by its field and its viewport; and openparkan walks the cells so now, an owner
  in none of them drawing nothing (same section). What stays apart is the camera's own unit's
  layer 7, which waits on the cockpit's pass.


  **Q:** Who sets the manager's target point that bolts start from.

  **A:** Answered: the
  gun, as it makes the round: the muzzle on the shooter's node 0
  ([29-weapons](../29-weapons/evidence/rounds.md#a-beam-outlives-its-round)).

- **Q:** **What the four settings groups are**, and the group floats `+0x1084` and
  `+0x1294` and the page's `+0x14a4` that the presets set.

  **A:** Answered: a group is a
  detail class, its two floats are the settings the page names "LOD distribution"
  and "High quality LOD", and together they give each particle of a burst or a
  stream a number —

  **Q:** which the shipped data then never reads, since that needs a
  negative exponent and none of the 21426 is

  **A:** which the draw sets against the
  instance's level, passing the particle over while the level is the larger: the
  earlier "never read" took a stream's other per-particle array for this one. The
  page's `+0x14a4`, 50, 250 or 1000 by preset, has no reader at all
  ([above](evidence/running.md#which-effects-run-the-settings-switch)).

- **Q:** **The effect manager's random generator**, and whether its state is shared or
  per manager.

  **A:** Answered: one routine, `Effect.dll:0x10002220`, a pair of 16-bit
  shift registers whose cycle is 1 065 353 089 after one transient step; thirteen
  module-global copies of the state, seeded from `ngiGetClocks` as the DLL loads,
  seven of them ever read, and **nothing per manager, template or instance**
  ([The generator](evidence/particles.md#the-generator)).

- **Q:** **An effect's jitter (flag 1), and the owner values of time modes 5–15.**

  **A:** Answered: flag 1 adds a uniform in ±half of the header's `+0xc` to *t* before the
  clamp, on 58 effects of which 56 have a spread to draw, and its twin flag 8 has a
  `(0, 0, 0)` amplitude on all 923 so it moves nothing; modes 5–8 read the velocity
  over the per-axis top speed, 9–12 the spin, 13 one minus the attach point's value,
  14 one minus the owner's **life fraction** and 15 the larger of 5 and 9 — and of
  those, only 5, 14 and 15 are used, on 46, 8 and 31 effects, modes 6–13 on none
  ([The jitter, flag 1, and the dead flag 8](evidence/running.md#the-jitter-flag-1-and-the-dead-flag-8)).


  **Q:** Still open: what answers the spin and the life fraction for the owners that carry them, and
  what runs a fire's switch.

  **A:** Answered: the owner's control system — the spin `+0x1d4` over the
  frame's turn rate, the life left `+0x590` over the life at load `+0x58c` — a tree's as a
  machine's; and block entry 6, which a tree's life update runs under 0.3 of its life, switches
  the eight mode-14 fires on, all of them made off by flag `0x40`
  ([How an effect runs](evidence/running.md#how-an-effect-runs)).

- **Q:** **A phase's animated texture frames**: whether a phase ever advances past frame
  0, and what drives it.

  **A:** Answered: the phase's fractional part **is** the
  fraction of its material's animation track the sprite draws at, through the
  material manager's `GetMaterialPhase` (`World3D.dll:0x10003680`); 2062 of the 3577
  material references an emitter makes name an animated material and every one of
  the 2013 sprite blocks moves its phase
  ([A phase is where its material's animation stands](evidence/particles.md#a-phase-is-where-its-materials-animation-stands)).

- **Q:** **How often an effect instance tests its point's view, and what that ray
  meets.**

  **A:** Answered: once per manager tick — the interval the next-test time is
  built from, `Effect.dll:0x10026a7c`, is 0 and nothing in the module writes it —
  and the ray goes into `IWorld` slot 7, the sight ray's own entry, with the query
  `[0x41a, 0, 0, 0, 0, 8, 0, 0]`, which excludes **no face class**, so the water
  sheet a round's excluded class `0x24` lets it through stops the effect's ray
  ([How often the point is tested](evidence/sprites.md#how-often-the-point-is-tested-and-what-the-ray-meets)).

- **Q:** **What a building answers for a strike's material, and a node's wear base.**

  **A:** Answered: a `CBuilding` answers five interface ids itself and forwards the rest,
  `0xd` among them, to the agent it aggregates, so a building answers as a unit
  does — 898 of `fortif.rlb`'s 1034 wear materials are class 5 and play `mt`; and
  the wear base is the wear list's index shifted 16 up, so the batch's material byte
  alone indexes the model's own wear
  ([What an explosion plays](evidence/running.md#what-an-explosion-plays)).

- **Q:** **What a burst's fade below 0 draws.**

  **A:** Answered: nothing, since nothing hands one over.
  The renderer would wrap it into the alpha's byte, and type 10, the one particle past its age
  of 1, is a lump of geometry whose draw reads no fade and whose +104 nothing reads
  ([Type 10 is a lump of geometry](evidence/particles.md#type-10-is-a-lump-of-geometry)).


  **Q:** Still open beside it: what lights a lump, how far it turns at a draw, and which list a block
  that names no material draws from.

  **A:** Answered in part: it is lit once, at its first draw, by
  the shade's lighter over the list in force — its owner's draw's — through the shader
  component's slot 3; it turns by an angle and about an axis of its own, drawn as it is made; and
  a nameless block wears **its owner's own** materials, list 0 of the material manager its
  manager took from the owner, the last of them a little under half the time and one of the first
  half otherwise — not a uniform pick, and not the effects' list. The 25 nameless blocks are
  played by the explosions of 309 records, trees, stones, chassis, animals, rounds and parts
  ([Type 10 is a lump of geometry](evidence/particles.md#type-10-is-a-lump-of-geometry)).
  Still open:

  **Q:** how many draws a second the game made, which no file sets

  **A:** no file sets it,
  and the one recording measured for it drew at least 60 a second: a Large Factory's chimney
  lights, redrawn on every pass, change on every one of the Part 6 recording's 60 frames a
  second ([A light's jitter is five draws an update](evidence/lights.md#a-lights-jitter-is-five-draws-an-update));
  **read** 2026-12-18: full-screen the frame is flipped with `DDFLIP_WAIT` alone, on the display's
  vertical blank (`Ngi32.dll:0x10006e31`–`0x10006e38`), and windowed it is blitted with nothing
  waited for (`0x10006e1b`), so the rate is the display's refresh or the machine's;

  **Q:** and the
  engine's 60 stays

  **A:** and since 2026-12-20 openparkan turns a lump at each of its own draws, at
  its own display's rate, as the game does at its
  ([Type 10 is a lump of geometry](evidence/particles.md#type-10-is-a-lump-of-geometry));


  **Q:** whether a group's fall
  clock, stepped at each draw by the last update's step, ever runs ahead of the update's own —
  *narrowed* 2026-12-17: it does wherever a manager is drawn twice between two updates, and the
  install's water mirror is such a draw (*derived*). The mirror's camera, `REFLECTION_SHIFTED`,
  draws the landscape's manager and those of the buildings, trees and stones in the same frame
  as the scene's, and no robot's or round's
  ([03-terrain](../03-terrain/evidence/water.md#what-the-mirror-draws)); a tree's or a
  stone's explosion plays on its own manager (above); so near water in view its lumps' clock,
  and their spin with it, would run at twice the update's while the mirror runs. No recording was
  set against that.

  **A:** **Read** 2026-12-18, the derivation's every step: the clock and the spin are
  stepped by the emitter's draw, which the instance's draw reaches only inside the drawing
  camera's six planes and under level 8 (`Effect.dll:0x10007e0a`–`0x10007e7b`, `0x100080f8`), and
  the mirror is drawn only after a frame whose scene met a liquid's face
  ([03-terrain](../03-terrain/evidence/water.md#when-it-draws)). So a lump in a manager the mirror takes,
  inside its planes and big enough in its 256 pixels, turns twice and falls two steps a frame; and
  one out of every view stands still.

  **Q:** The engine steps both at each update, seen or not, which
  stays a stand-in.

  **A:** **In the engine** 2026-12-20: each draw of the scene's camera and of the
  mirror steps them, and an instance out of view takes none
  ([Type 10 is a lump of geometry](evidence/particles.md#type-10-is-a-lump-of-geometry)).


  **Q:** Not followed: whose lights a lump inside its owner's interior takes.

  **A:** **Followed** 2026-12-20:
  a node's explosion's lumps take its object's owner-only lights, its engine glow or its interior
  lamps, and no sun where the object stands on an interior node; an explosion's own 322 lights,
  in 352 effects, are all kind 5 and light everything
  ([Type 10 is a lump of geometry](evidence/particles.md#type-10-is-a-lump-of-geometry)). Left:
  a round's lumps and the round's own owner-only lights, and a light taken by its reach at each
  corner where the gather takes it by the owner's sphere. And no recording shows a block whose
  fade runs 1 → 0, so that it holds whole to the end rests on the read.


  **Q:** How a lump's vertices take the lighter's colours.

  **A:** Answered: by **the table's normals, each
  the undisplaced table vertex made unit**, all 60 of the six shapes', so a lump is lit as a
  rounded stone; openparkan lights each corner so once, at its first draw, and keeps the colours
  ([Type 10 is a lump of geometry](evidence/particles.md#type-10-is-a-lump-of-geometry)).

- **Q:** **What takes the frame's length out of a stream particle's matrix**, where the read had its
  second and third axes as long as the frame's third and the Large Factory's recording shows the
  block's own size.

  **A:** Answered: `g_FastProc`'s `+0x98`, which the read took for a length, also
  **normalises the side in place** (`Ngi32.dll:0x10024a50`), so all three axes are a unit long
  and the matrix carries neither the frame's lengths nor the instance's scale: a stream draws its
  block's metres, laid along the way it went
  ([Bolts, streams and fades](evidence/beams.md#where-a-puff-goes-and-which-way-it-lies)).

- **Q:** **Which record's word switches a point light's disc on over a landscape face**: the gate is
  `0x200` on the `+0x3c` of what the shade's face source answers, *derived* to be face field
  0.

  **A:** Answered: the face source is the landscape's face query, interface 1 at `+0x13c`, and its
  answer is its own block, whose `+0x3c` is the face record's first dword copied at every ask
  (`Terrain.dll:0x1001a52c`–`0x1001a531`), so the word is **field 0**; it carries `0x200` on all
  275882 shipped faces and on every footing face, and nothing in the module clears it
  ([What a light does to a surface](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** **The effect light on the ground**: the recording's orange pool about a warbot as it is hit
  (Part 6, 11:14), its round and place not made out; openparkan's `exp_b_st_mis` rendered, and not
  set against a recording's pool from the same place.

  **A:** **Answered in part** 2026-12-20: there is
  no pool at 11:14. The orange is the flyer's own red laser's bolt, a band that widens toward the
  cockpit, 80 px to 21 px down the view, with nothing off it past 160 px and nothing about its end.
  An explosion's light on the ground alone is in training mission 1, at 147.73, 149.83 and
  150.77 s. Each time the island's grass is lit for 17 or 18 frames, within a frame of the 0.6 s
  window of the dummies' `aim_exp_S` and `aim_exp_L` light: on at once, highest at 0.2 s and falling to the end, as the
  read's falling colour and growing range give
  ([What a light does to a surface](evidence/lights.md#what-a-light-does-to-a-surface)).


  **Q:** Still open: which of the dummy's parts blew up at 150.77 s, how far out and at what size;
  openparkan lays 1.1 to 2.5 times the recording's red.

  **A:** **Answered** 2026-12-23: the small dummy
  `l_targ` at (1045.8, 495.2), seen from (950.5, 493.5) and not (955, 443): its base at 147.73 s,
  `ASd2` with `ASd3` at 149.83 s, and the panel `ASd1` in the air 100 m off at 150.77 s, at size
  10.1. The 2.5 was the big dummy's effect from the wrong place; with the right ones openparkan's
  red is 1.1 to 1.3 times the recording's and spread as it is,

  **Q:** and that remainder is not
  established

  **A:** which was the scene colour added to the disc and not held under it: without it the red
  is 0.96 to 0.98 of openparkan's and the green 1.00 to 1.03 (same section).

  **Q:** Still open: what the red is that climbs through each 250 ms
  stroke of Part 6's *MWW-24* cannon at 48:23–48:28: the read and openparkan fade that flash's
  light over 2.25 m (same section).

  **A:** **Answered** 2026-12-23: no light, but the red rim of the
  flash's own sprite, `NE_Gun02`, seen through the zoom from 0.94 m above the muzzle; openparkan
  draws it too (same section).

- **Q:** **Whether a burst's particle faces the eye as a stream's does** (raised 2026-12-20). A stream's
  particle is drawn facing the eye in its own matrix, stretched by its size on each axis
  ([Bolts, streams and fades](evidence/beams.md#a-streak-would-stand-as-a-column), "The column was the
  engine's streak"), and openparkan has drawn it so since. Counted the same day, 537 of the 696
  mode-0 bursts, in 283 effects, can draw x and y apart, at an end or by their jitter; on a frame
  not built from three control points openparkan still draws such a burst's particle as a streak
  along its frame's first axis, as it drew a stream's. The burst's own draw is not read.

  **A:** **read** 2026-12-23: it does, on the 696 blocks of mode 0, and on the other 465 each particle is
  a streak along its own travel, as Part 6's sparks are
  ([How a burst's particle is turned](evidence/particles.md#how-a-bursts-particle-is-turned)).

- **Q:** **What a round a blast destroys in the air plays** (raised 2026-12-20). openparkan plays its
  explosion's slot 0 (`Event::Blown`). A round the bubble stops writes its contact record over the
  static (0, −2, −1, −1, −1) the initialiser sets (`Control.dll:0x1000d8c0`), and a record without
  a face gives surface 10, the `.exp`'s slot 11, the shield's stars (`0x10011487`, `0x1001150b`;
  [10-sky](../10-sky/evidence/weather.md#the-stars-are-a-round-a-bubble-stopped)). Whether a
  round destroyed in the air is left holding that static, and so throws the stars too, is not
  traced.

  **A:** **read** 2026-12-23: it holds one like it, object 0 and node −2, which its collision
  object is made with and every collision pass puts back (`0x1001f3ae`, `0x1001c0bb`), so it plays
  **slot 11**, the stars, on the 50 rounds of 66 that name one, standing on end
  ([What an explosion plays](evidence/running.md#what-an-explosion-plays)). openparkan does now.

- **Q:** **Why the flame of `tree_light_34` stands so high in one briefing** (raised 2026-12-23 from checking
  C03 M03 against "Let's Play - Parkan: Iron Strategy, Part 7 "Interception, Foggy Island"",
  SClHxo5ydjQ; *narrowed* 2026-12-24).

  **A:** **answered** 2026-12-24: from 20 to 28 s after the effect was
  made up to a third of its particles stand straight up, hardly any do before or after, and the shot
  falls in those seconds. The step that brings a still effect's stamped place home goes by the axis that
  stood in for its way, and on this plant the height is the last of the three coordinates to arrive; its
  placed scale of 3 and the stamp's drift off the millisecond make that common just then
  ([A still effect's particles turn about](evidence/particles.md#a-still-effects-particles-turn-about)).


  **Q:** What moves it on every 4 ms or less, as the count then asked

  **A:** **nothing does** (**answered** 2026-12-27):
  the game drew once a refresh, and its clock went by 8 ms, the machine having been on for a day
  ([The clock is the machine's uptime](evidence/running.md#the-clock-is-the-machines-uptime-in-a-single)).

  The plant is the `s_tree_34` at (1239.8, 1870.8), behind the
  ridge of the briefing's shot from 21.4 s. Its type-8 stream lays particles 10 to 12 m long and wide
  and 3.5 to 6 m tall within 6 m to each side and 3.5 up.

  **Q:** Over twelve frames the recording's flame is
  10 px tall over the crest and openparkan's 4.5, and a particle whose first axis stands straight up is
  the nearest in kind.

  **A:** Over the whole shot it is neither flat nor upright: it leaps and sinks, low at
  one moment and round puffs 7.5 m over the crest at the next.

  **In play the same plant burns flat** (*seen*, and *measured*), but for one particle in forty. In the same
  recording at 5:31–5:37, from about (995, 1830), it is a steady tilted ellipse 60 to 108 px across and
  22 to 38 tall at 2855 px, and openparkan's from there is 58 to 68 by 23 to 30 with the same tilt; at
  2:20.5, before the game was loaded again, it is as flat, 45 to 47 by 18 to 19. So the plant's lean,
  its frame's first axis and the sprite's mode are right, and what differs belongs to that one shot.

  The briefing's shot at 1440 px across, the means of 18 frames while the eye is still and of 18 to 23
  after it sets off:

  | | yellow pixels | yellow tall | orange tall |
  |---|---:|---:|---:|
  | the recording | 75, 215 | 4.9, 8.1 | 13.7, 14.5 |
  | openparkan before, every particle flat | 24, 73 | 2.0, 4.3 | 5.4, 6.8 |
  | the same from eight other seeds | 10–45, 37–97 | 1.1–3.3, 2.6–5.3 | 3.2–7.2, 5.3–8.4 |
  | every first axis straight up | 202, 590 | 10.4, 16.6 | 16.5, 22.8 |
  | each particle's first axis ±x, ±y or ±z at random | 84, 232 | 5.6, 8.9 | 11.6, 13.6 |

  | openparkan updating on every millisecond, its own seed | 74, 120 | 5.3, 5.9 | 10.0, 10.2 |
  | the same from eight other seeds, 9 and 10 to 12 frames each | 65–112, 180–324 | 5.7–7.6, 8.4–11.5 | 10.9–14.7, 12.9–17.6 |

  The recording is inside what openparkan's nine runs span on five of the six, and on the sixth, the yellow
  while the eye is still, a little under all nine: its even passes stand up a few more particles than the
  game's did.



  **Q:** About one particle in three with an upright first axis would draw it, which is what a place that
  flickered in its last bit would give. That is a fit to one shot and **not a mechanism**: no source of
  such a flicker was found, and **two controls are against a general one**. openparkan keeps the read.

  **A:** The fit was near, and the place does not flicker: it is the stamped one that differs from it in the last
  bits.

  - **Another flame that stands along the ground burns as read in a briefing** (*measured* 2026-12-24).
    `tree_light_45b` is the same kind of effect, a slab of particles 24 to 30 m across and 15 to 21 tall
    within 18 m to each side, on `s_tree_48` and `s_tree_46` of C04 M01, state mode `0x5003d` like
    `s_tree_34`. "Let's Play - Parkan: Iron Strategy, Part 8 "Brute Force"" (Q5lESz4E-dw) has both in the
    briefing, and what the read makes of them was worked out before the frames were looked at. In the
    closing shot, 1:03.2–1:05.6 (28.8–31.2 s of the briefing), `s_tree_48` is 176 m off. Its glow, by the
    pixels whose green and blue are both over 100 at 1440 across, the recording's 25 frames against
    twelve seeds of 17 frames each, the mean of the seeds and their range:

    | | pixels | across | tall ÷ across | the same, its highest frame |
    |---|---:|---:|---:|---:|
    | the recording | 6657 | 163 | 0.35 | 0.42 |
    | openparkan before, every particle flat | 6645, 6353–7006 | 168, 156–176 | 0.33, 0.30–0.39 | 0.40, 0.36–0.45 |
    | openparkan now, six seeds | 6731, 6378–7053 | 170, 164–177 | 0.33, 0.31–0.34 | 0.43, 0.41–0.46 |
    | the axis at random | 6119, 5541–6530 | 153, 145–166 | 0.39, 0.34–0.43 | 0.58, 0.49–0.71 |
    | one in three along ±z | 6184, 5966–6619 | 153, 147–159 | 0.40, 0.38–0.45 | 0.63, 0.46–0.82 |

    The recording is within one standard deviation of the read on every one, and outside all twelve
    seeds of one in three along ±z. The opening shot, 0:43.4–0:46.1, says the same less sharply: 0.44 as
    tall as wide against 0.41–0.44 as read over four seeds, 0.47–0.53 at random and 0.76 upright.
    `s_tree_46` is too small in either to tell them apart.
  - **The wreck of C01 M02**, `s_tree_50`, in the same state mode, sends its plumes up whole in its own
    briefing ("Part 1", 5:34–5:51), as openparkan draws them (*seen*); with the axis at random they break
    up to the sides.

  Ruled out: chance, by the eight seeds; the test for a way and the stream's third channel
  ([Bolts, streams and fades](evidence/beams.md#where-a-puff-goes-and-which-way-it-lies)); header flag 8, whose triple
  is 0; the depth test, which the stream takes, its word `0x8` being its type alone, with bit 8
  (`0x100`) clear ([Bit 8 and the tested point](evidence/sprites.md#bit-8-and-the-tested-point)); the
  plant's lean, twice it and three times it
  ([24-motion](../24-motion/evidence/ground.md#a-tree-or-a-stone-is-set-down-once)); the size's
  z as large as its x; the number of lights; the level of detail; the camera and the skyline; another
  effect on the plant, which has one stream and a sound; and another burning plant on the bearing.

  **Nor is the plant set down again under the briefing** (*read*, and *measured* 2026-12-24). A tree or a
  stone with no parent would be, on every tick (`Control.dll:0x1000c280`–`0x1000c28f`, into
  `0x10018800`), and the tick does run there: the takt goes by the **game's** state word, `+8`, which is
  4 from the loop's start (`iron3d.dll:0x1005e6a1`, `0x1005ea53`–`0x1005ea69`), and not by the level's
  `+0x710`, which is what the briefing sets to 5. But a plant has a parent from before it is first set
  down until it goes:

  - The mission's load names the landscape for it (`iron3d.dll:0x100a431b`, made and kept at `+0xae0` by
    `0x100a2327`), and `AddNewObjectToGame` hands the plant its matrix (`World3D.dll:0x1000844b`), then
    hangs it on that parent (`0x10008473`), and only then sends the message with the clock that sets it
    down (`0x10008580`).
  - The set-down ends by handing the plant to `PlaceObjectOnWorldFace` where it has a parent
    (`Control.dll:0x100194f0`–`0x1001958d`), which returns where the face is the same parent's at the
    same joint (`Terrain.dll:0x10026121`–`0x1002613d`), and otherwise takes it off one and hangs it on
    the other in one go (`0x100262ee`, `0x10026314`).
  - Only the three copies of `AttachChild` and `DetachChild` call `SetParent` (`AniMesh.dll:0x10017635`,
    `0x100176cc`; `Terrain.dll:0x1008a855`, `0x1008a8ec`; `MisLoad.dll:0x10004e25`, `0x10004ebc`). No call
    that takes a plant off the landscape for good was found but its deletion; the install's 658 calls at
    `DetachChild`'s slot were sorted by what they push, and only those near the takt, the mission's load
    and the cameras read one by one. The next two do not lean on that.
  - One that had been taken off would not be drawn at all: the landscape files what hangs on it in the
    cells of its grid and drops it from them as it goes (`Terrain.dll:0x1001f150`), and its draw gathers
    the scenery out of the same cells (`0x1001c550`). The flame is on the screen.
  - *Measured*: in the six installed saves **all 37** trees and stones hang on the landscape at joint −1,
    `s_tree_45`, `_46` and `_48` among them. The control is the units, 4 of which hang on a building's
    node.

  So whether a second set-down would give the same sixteen words is not worked out here: there is none.
  A collision's push moves only a side with a contact record of its own in the pair, which a plant has
  not ([24-motion](../24-motion/evidence/collision.md)). And the mesh keeps the world matrix
  it was last handed: the byte that would have `GetMatrix` work it out afresh from the parent's
  (`AniMesh.dll:0x1000249e`) is set as the mesh is made (`0x1000113e`) and written at no other fixed
  offset, and `SetMatrix` returns at once when it is handed the same sixteen words (`0x10001fe5`). So the
  effect's place is the same sixteen words on every pass, which is what the answer needs.

  **Q:** **Not
  established**: how often the game drew in that shot, which sets how many of the particles stand. Ten of 48
  needs a pass every 4 ms or less, and over a construction ray the same player's game drew
  [about 60 a second](evidence/particles.md#the-construction-rays-clouds-go-up-one-at-a-time).

  **A:** It drew
  about 60 a second here too, on a clock that went by 8 ms
  ([A still effect's particles turn about](evidence/particles.md#a-still-effects-particles-turn-about)).

- **Q:** **What else in the game goes by the uptime kept in a single** (raised 2026-12-27). The control system's
  message 1 puts the same number in one before its takt (`Control.dll:0x1000787a`–`0x10007884`), so a unit's
  motion may step by 8 ms after a day and by 32 after four. That takt was not read for it, nor any recording
  measured.

  **A:** **answered** 2026-12-28: every machine, with its guns, its devices and its rounds, and the menus.
  A machine in even motion hops, as an effect does, and it does not stop at that: the end of a state's step is a sum
  in singles, so a step of 10 ms is one of 8 on a computer on for a day, and what plays it goes a quarter
  faster. Five recordings run by it. The behaviours, the sky, the materials and the briefing's camera keep whole
  numbers ([24-motion](../24-motion/evidence/states.md#the-state-clock-is-a-single)).

## Closed from the queue

### Sky and rendering

- **Q:** What a type-1, 2 or 5 pass does with its items' order.

  **A:** closed 2026-10-03 by read.
  `CreatePrimLayer` (`Terrain.dll:0x10031760`, table `0x10031ae6`) builds five classes. **Type
  1** inserts an item by its distance and walks the list from the top, **far to near**
  (`0x1003e090`, `0x1003dd10`; the add's binary search over 8-byte entries re-read by the
  coordinator); **type 2** appends and draws as filed (`0x10031ca0`, `0x1003d990`); **type 5**
  is type 2, drawn only while setting 26, `UseReflections`, is on (`0x10032940`); type 0 sorts
  by the vertex buffer an item draws through, not by distance (`0x1003f120`); type 4 is the
  factory's panic. The control: type 3's `CCamDistSortLayerVB` is built on type 1's class and
  shares its add, so the search that finds the one finds the other.
  - **The distance is to the item's first vertex**, the one its first index names (item slot
    5, `0x1003c340`, slot 6 `0x1003c4e0`), not its middle; a tie goes under the item filed
    later (`0x1003e135`).
  - **What is in layer 5** is mostly the batches whose word carries `0x100` (`0x1004557d`,
    re-read): 2953 of 15153, every batch of 46 materials and no batch of any other, the palm's
    704 `TF2` batches among them. Water is not: it goes to layer 1, or to layer 12 with
    `UseReflections` on and `UseEMBMReflections` off (`0x10044510`).
  - **The engine was wrong**, drawing the second list mode by mode in instance order and
    taking only word 8 and an ambient alpha below 1 as see-through. Each see-through batch is
    an item of its own now, far to near by its first vertex; sprites are filed by their first
    corner. **A palm's leaves stop writing depth again**, which takes back `ff28d5c`'s answer
    to the feedback's "z-layering of leaves seems reverse": rendered before and after from
    three views by the coordinator, the nearer leaves still lie over the farther, and 1274 of
    786,432 pixels differ in a crown's close-up. *Not seen* in a recording
    ([11-effects](evidence/sprites.md#effect-sprites-are-drawn-far-to-near)).

- **Q:** Which nodes carry bit 0 at their record's `+0xc`, under which a hung part takes no
  sunlight.

  **A:** closed 2026-11-10, read and measured, **and the engine was wrong for every unit
  indoors.** The record is the node's 38-byte stream-1 record: the attach
  (`AniMesh.dll:0x10007300`–`0x10007367`, message 21, event 6) asks its parent's `IAnimation` slot
  29 (`0x10005b40`) about the node it hangs on, and slot 29's block carries the node's flags word at
  `+0xc` (`0x10005b90`–`0x10005ba7`). **Bit 0 is the interior**: it is on **273 of the install's
  1845 nodes**, in 21 meshes, every one an `i*` node of `fortif.rlb` — *counted again by the
  coordinator from the raw stream-1 words, without the toolkit's parser* — against bit 5 on the 28
  cockpits and bits 0 and 2 together on 177 rooms. What hangs there is whatever stands on the node's
  floor: `PlaceObjectOnWorldFace` makes a machine the child of its face's object at the face
  record's `+4`, which on an `AniMesh` is the walk-face visitor's node counter (`0x10007ef0`,
  `0x100080ee`–`0x10008107`, `0x1000d1d2`), and 8242 of `fortif.rlb`'s 15562 walkable level-0 faces
  lie on interior nodes. `0x400` is passed by **3 of the install's 345** calls through `+0x2c`, all
  in `iron3d.dll` — the placement ghost, a panel's view and the model views — where the same sweep
  for `0x800` and `0x1000` finds `CCamera::Render`'s two. Those three were already sunless here; a
  unit or the hero on a building's interior floor took the sun and now does not, the hero's cockpit
  with it. What the landscape answers the attach with is queued
  ([11-effects](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** What the landscape answers a unit's attach with, and any attach that names a node other than
  the ground's

  **A:** closed 2026-12-18, read, **the engine right**. The landscape answers no node: its
  walk-face query puts its own id at `+0` and −1 at `+4`, where a mesh puts the node
  (`Terrain.dll:0x10022527`, `0x1002253c`, `0x1002257c`). `PlaceObjectOnWorldFace` turns away only −2,
  so the unit is hung on the landscape at joint −1 (`CGameObject::AttachChild`, `0x1008a7a0`), and the
  agent's event-6 handler clears the interior byte and returns on −1 before it asks for `IAnimation`
  (`AniMesh.dll:0x10007321`–`0x10007324`): open ground is sunlit. No other attach names a node.
  `World3D.dll`'s three exports that make an object, `CreateObject`, `AddObjectToGame` and
  `AddNewObjectToGame`, take a parent and a joint, and all 16 of their callers (10 in `iron3d.dll`, 4
  in `Control.dll`, 2 in `ArealMap.dll`) pass −1. Of the install's 1074 calls through `+0x10`, 353
  take three arguments and 23 have a `DetachChild` within 80 instructions before them; five of those
  are attaches, the ground contact's placement, `AddObjectToGame`, `AddMirrorObjectToGame` and two
  re-hangs at −1 in `Behavior.dll` (`0x10014556`, the teleport's `0x100145eb`), and the control is
  that the sweep finds the two attaches already read. A loaded game hangs each object again at its
  saved joint (`World3D.dll:0x1000a0da`). The install tests
  `mission_04::the_hero_on_a_buildings_interior_floor_…` and
  `motion::the_hero_on_mission_01s_bridge_deck_…` hold the engine to it (`17a5049`;
  [11-effects](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** C03 M02's Large Factories' roofs, and the mine's glow

  **A:** closed 2026-12-18, measured, **the
  engine right since 2026-12-13**. The recording's antenna is the factory's deflector part, whose own
  load group hangs two `deflector` sparks, each a kind-7 light, (0, 0, 0.9) on (0, 1, 1), its range 7
  along the 4.85-long vane, 33.9, over the whole roof. The engine has run a part's load group since
  `2d6ee7c` (2026-12-13), after the sighting of 2026-10-03; that this was the roof's difference is
  *inferred*, and which change closed the mine's was not traced. The recording runs 42.4 ± 0.1 s ahead
  of the briefing, not the 42.7 the docs had. At matched times the roof by Enemy 1's deflector is
  (126, 13, 100) in the recording and (125, 13, 101) in the engine, the roof's band at 49.2 s
  (104, 12, 49) against (101, 12, 50), and under `mineglow` at 11.6 s (its range 7 × 30.59 = 214) the
  platform's underside (103, 20, 95) against (101, 22, 92) and the tower's face (55, 20, 38) against
  (53, 22, 37). A scene test pins the roof (`2607549`;
  [11-effects](evidence/lights.md#what-a-light-does-to-a-surface)).

### Effects and sound

- **Q:** [M4] The rest of the emitter floats

  **A:** closed 2026-09-18, and the guess was right: the
  triples shape **position and size**. Every drawing emitter builds one particle class (`Effect.dll`
  vtable `0x1001eb08`) holding three lerped `float32[3]` channels, of which the draw reads the first
  as the particle's position (`0x100093fc`) and the third as a per-axis scale on its billboard
  (`0x1000d0c0`); and a channel turns out to be **four consecutive triples — low, high, jitter,
  exponents**, a reading that checks itself, because each run ends exactly where the block's
  `(archive, member)` pair begins. So the sprite powers at `+64` and `+124` are the position and
  size exponents. *Measured*: **6818 of 7142 channels carry (1, 1, 1)**, 324 are bent over 208
  effects and **192 triples differ across their axes** — the shipped data does bend them (counted
  here independently). A bolt's `+24`/`+28` are its width at the two ends of its **window**, not of
  its beam (`0x10002944`, `0x10002fb4`): on all 31 bolts 26 write the same width twice and 5 halve,
  none widens, and `hero_laser_bullet`'s are a constant 0.4 and 0.1 — so the recording's broad beam
  is the additive blend, not the width. And **a fade scales alpha, not colour**: no device material
  is ever built for an effect sprite, because `CStridedPrimitive::RenderVB` gates the material path
  on draw flag `0x10` and an effect item carries 4, so it takes the unlit path; the item builder
  overrides the streams with two `D3DCOLOR`s at **stride 0**, so all four vertices carry one pair,
  which the Shader component makes at `0x1004f710` from the entry's **ambient rgb** — kneed (c ≤ 1
  kept, then c/6 + 5/6 up to 7, then 2; the constants read out here) — with the **ambient alpha**,
  where the fade is written, as its alpha. *Measured*: all 1598 entries of the 243 materials the
  effects draw carry ambient alpha 1.0, so the fade is the whole of a sprite's alpha, and none has a
  component above 1, so the knee never fires. Fixed: a burst's particle had been modelled as a
  velocity from the origin and is a lerp in place ([11-effects](README.md)).

- **Q:** [M4] How the shade lights a type-1 light (falloff, attenuation) and the manager flags
  `0x80000000` and `0x20000000`

  **A:** closed 2026-09-18: **there is no analytic falloff at all.**
  `EmulatePointLights` (`Terrain.dll:0x1002a130`) reads six fields of the 0x5c-byte record and no
  more — type `+4`, manager flags `+0x50`, colour `+8`, position `+0x18` and range `+0x30` — cuts on
  the range **twice** (the plane distance, then any vertex), and then **projects the light onto the
  triangle's plane as a disc of radius sqrt(range² − d²)** (`0x1002a804`–`0x1002a994`), clipped and
  queued as an extra pass whose colour is normalised into the ambient rgb and whose ambient alpha is
  that length × 0.25 held at 2. **The attenuation triple `+0x38`..`+0x40` is never read**, a
  negative whose control is that the same walk does find the range and the colour the routine
  plainly uses. Both manager flags are now enumerated: `0x80000000` at `0x10047a52`, `0x10047c96`
  (a second loop skips such a light outright) and `0x100808c1`/`0x10080914`; `0x20000000` only at
  `0x1002a200`. The engine still lights with none of it, and its row now says why rather than
  promising `1 / (a₀ + a₁d + a₂d²)`: a texture on a projected disc is not an attenuation term
  ([11-effects](README.md)).

- **Q:** What an effect light's attenuation triple `+0x38`..`+0x40` is for, which nothing reads, and
  whether anything reaches `Ngi32.dll`'s `SetLight`

  **A:** closed 2026-09-19 as a **negative with its
  control**, and a slot number is corrected with it. The render interface's vtable is installed at
  **`0x100315e0`** (`Ngi32.dll:0x10005eec`), not `0x10031600`, so `SetLight` (`0x10008b50`) sits at
  **`+0x94`** and `LightEnable` (`0x10008b20`) at `+0x90` — "slot 29" had been counted eight slots into
  the table. (Re-read by the coordinator: `+0x94` → `0x10008b50`, while the old base yields data, not
  code pointers.) Across all sixteen modules **no call at `+0x94` lands on a render interface**; the
  control is the same sweep at `+0x90`, which finds it **four** times, each a
  `for i in 0..7 { lights[i] = 0; LightEnable(i, 0) }` in `CShade`. So the shade **switches all eight
  device lights off and never sets one**, and with `EmulatePointLights` not reading the triple either
  it is **dead data**. *Measured* over all **618** light blocks: (0, 1, 0) on **447**, (0, 1, 1) on
  **170**, (0, 0, 1) on **1** (`env_lightning`) — never a constant term, and no component but 0 or 1.
  The artists wrote Direct3D's linear falloff on 617 of them for a renderer that never asks
  ([11-effects](README.md)).

- **Q:** [M4] Header flag `0x800` and the rest of the draw path

  **A:** closed 2026-09-19, and **a premise
  of this line was false**. The manager's draw is slot 3 (`Effect.dll:0x10004050`, `ret 0x10`): four
  arguments, key −2 drawing every instance, and pass 0 making the manager return at once unless its
  flag 2 is set and the instance's draw skip a `0x800` effect. **Nothing anywhere passes 0** — the two
  callers that certainly hold a manager both push **1** (`CLandscape`'s draw at `Terrain.dll:0x1001c93e`
  and `CAtmosphere`'s at `0x10070cec`, the only two `push -2` before an indirect call in any module),
  and the one computed pass (`AniMesh.dll:0x100151ea`) is 1 while the object's sphere clears the
  camera's six planes. **`Terrain.dll:0x1001f178` is not a call into the manager and there is no stack
  mismatch**: it belongs to the `ISystemArealMap` interface `CLandscape` installs at its `+4`, whose
  slot 3 takes exactly the three arguments pushed — this file had been chasing a phantom. **Draw flag
  4** (header `0x2000`, `env_lightning` alone of the 923) is not a texture choice but a **fog
  override**, holding the sprite's factor at 1.0 (`0x1004f841`) instead of the distance curve.
  **Header `0x10000`** (`aim_tail_S` alone) has **no reader**, controlled by the same sweeps finding
  the readers of bits 11, 12, 13 and 15.

  **Q:** who sets the target point a bolt starts from

  **A:** was
  **stale** — answered in an earlier round: the muzzle on the shooter's node 0. Still open, narrowed:
  which draw reaches a **unit's own** manager, the one an agent makes at `AniMesh.dll:0x100033ba` and a
  controller drives at its `+0x3c` ([11-effects](README.md)).

- **Q:** The four settings groups, the group floats `+0x1084` and `+0x1294`, and the page's
  `+0x14a4`.

  **A:** closed 2026-09-19: a group is the switch id's **high byte**, and the four are **detail
  classes**, not categories, since the switch names repeat across them and only these numbers differ.
  The two floats are the page's own named settings — the getter answers `0x?f0` with
  `page + group×4 + 0x1084` and `0x?f1` with `+0x1294` (`0x1000daf8`, `0x1000dad6`) — so `+0x1084` is
  **"LOD distribution"** and `+0x1294` is **"High quality LOD"**. One call reads them (`0x1000ec50`):
  `rand16 × distribution[group] ÷ 65536 − highQuality[group]`, drawn once per particle **per channel**
  as a burst or a stream spawns, and taken as that particle's lerp parameter only where the block's
  exponent is **negative**. *Measured*: **0 of the 21426** position and size exponents are negative, so
  **no shipped effect takes that path**, and the 923 effects fall **282, 146, 144 and 351** by group.
  The page's **`+0x14a4` is 50, 250 or 1000 by preset** and **has no reader** — control: the same sweep
  over the page's fields finds both the writes and the reads of `+0x1084` and `+0x1294` beside it
  ([11-effects](README.md)).

- **Q:** [M4] The effect manager's random generator and jitter, the owner values of time modes 5–15, and
  a phase's animated frames.

  **A:** closed 2026-09-20, all four parts, **and the engine was wrong on three
  of them**. **The generator** is `Effect.dll:0x10002220`, a pair of 16-bit shift registers — `lo =
  (lo << 1) ^ hi`, then `hi = (hi >> 1) ^ lo`, returning the new `hi` — the engine's house generator,
  already read inlined in `Control.dll` and the patroller and reached as a routine for the first time.
  **Verified independently by the coordinator**: as a GF(2) map it has **rank 31**, so one transient
  step, and its cycle is exactly **1 065 353 089 = 127 × (2²³ − 1) = 127 × 47 × 178 481**, with none of
  the three prime quotients closing it. Thirteen copies of the state sit in `.data`, **seven ever read,
  six seeded and never drawn from**, and nothing gives a manager or an instance a state of its own, so
  the streams are shared process-wide. **Flag 1** adds a uniform in ±half of the header's `+0xc` to *t*
  and clamps, on **58** effects; **137 more carry a spread the flag never reads**. Flag 8 is the same
  shape on the *place* on 57 effects, and that triple is `(0,0,0)` on **all 923** — a negative whose
  control is flag 1's spread in the same header, non-zero on 56 of its 58. **Time modes**: 5–8 are
  velocity over the per-axis top speed, 9–12 the spin, **13** is 1 − the attach point's value, **14** is
  1 − the owner's **life fraction**, 15 the larger of 5 and 9. *Measured* over the 923: mode 5 on **46**,
  15 on **31**, 14 on **8** (the five `tree_flame*` among them) and **modes 6–13 on none** — so a burning
  tree's fire runs forward as it burns down, which the stand-in's "all read speed" got wrong. **A phase
  is not a second clock**: its fractional part is **where its material's own animation track stands**,
  multiplied by the track's whole length by `GetMaterialPhase` (`World3D.dll:0x10003680`), a fraction
  outside 0..1 becoming 0.5. *Measured*: **2062 of 3577** material references name a material with more
  than one key, and the phase moves on **all 2013** type 3/4/9 blocks, **832 of them clocked in
  seconds**. That frames advance at all was already right — that half of the row was stale
  ([11-effects](README.md)).

- **Q:** [M4] How often an effect tests its point's view, and what that ray meets.

  **A:** closed
  2026-09-20, **and the engine was wrong about the ray**. *How often*: the draw keeps a deadline at
  `+0x30` and after each test sets the next to `now + I + uniform(±I × 0.25 / 2)`, with `I` from
  `0x10026a7c` — **a zero `.data` float that nothing writes**. *Re-checked by the coordinator*: it has
  exactly **two** references in the module, `fld` at `0x10007fa4` and `fadd` at `0x1000800b`, both
  reads, against the control of the generator state `0x10024110` three instructions away, which the same
  sweep finds with **six** references including two plain writes. So the interval and its jitter are
  both 0, the deadline is set to *now*, and "every frame" was right and is now exact. *What it meets*:
  the ray goes into **`IWorld` slot 7**, the **sight ray's** entry, not the slot-6 mesh test a round's
  ground query uses, with the record `[0x40a, 0, 0, 0, 0, 8, 0, 0]` against a round's `[0x41e, …,
  0x208, …, 0x24]`. It **excludes no face class at all**, so the water sheet a round passes through
  (3630 of 275882 faces) **stops an effect's view test**, and its one excluded world flag, 8, is the
  landscape flags word's `0x20`, on **0 of the 275882**. The engine had cast a round's query; fixed, and
  pinned by a test that the same ray is stopped by water where a round's is not
  ([11-effects](README.md)).

- **Q:** [M4] What a building answers for a strike's material, and a node's wear base.

  **A:** closed
  2026-09-20: **a building answers exactly as a unit does, and the engine was half wrong.** A
  `CBuilding`'s own `QueryInterface` (`Terrain.dll:0x10057d50` → `0x10057c20`) answers only five ids —
  0, 6, `0x11`, `0x17`, `0x18` — through a byte table at `0x10057d2b`; everything else, **`0xd` among
  them**, falls to the default arm, which forwards to the agent it aggregates at `+0x2c` (`0x10057cf6`),
  whose own table serves it. *Measured* over `fortif.rlb`: its **34** building models carry **1034**
  wear materials — class 5 on **898**, unset on **92**, 8 on **25**, 6 on **18**, 10 on **1** — so a hit
  on a building plays slot 6 `mt` on 898 of its skins and slot 0 only on the 92 unset. The engine's
  `struck_class` turned a building away and played slot 0; that early return is gone, and an install
  test drops 48 rays through Mission 01's two bridge halves and asserts class 5 (it fails with the early
  return restored). **The wear base was already right**: the material id is `[mesh+0x10] | batch
  material byte`, and `+0x10` is written from an argument shifted 16 up (`0x1000a726`), which the
  manager splits back as `id >> 16` and `id & 0xffff`, so the base has a zero low word by construction
  and **the batch's material byte alone indexes the wear** ([11-effects](README.md)).

- **Q:** The colour and range jitter of an effect light (block `+96`, `+120`)

  **A:** raised and closed
  2026-10-01, **read** and **measured**. `Effect.dll`'s light update (`0x1000f6e0`) returns at once
  when the manager's record is off (`0x1000f75a`) and otherwise takes **five draws on every instance
  update**: the colour's alpha, blue and green on the light emitters' own state (`0x1000f8c7`,
  `0x1000f90a`, `0x1000f94d`), its red through the bursts' state (`0x1000f99f`), and the range's
  (`0x1000fa8e`). Each is a uniform in ± half of its spread, taken whether the spread is 0 or not;
  the update is the instance's, every 100 ms (`0x100081a7`), so a jittered light steps ten times a
  second. The range's floor is 0.01 where it is not above 0, not "at least 0.01". Of the 618 light
  blocks 107 carry a colour jitter and 58 a range jitter; the 22 point lights among them are the
  construction sphere's three, four explosions and twelve `tree_*` fires and glows, and no gun's
  flash. The engine left both out and now draws them in the game's order, held 100 ms
  ([11-effects](README.md)).

- **Q:** Whether an object takes an effect's light, and what writes a batch word's `0x800`

  **A:** raised
  and closed 2026-10-01: **nothing writes it, and objects are lit all the same**, on their vertices.
  - **The negative, with its control.** The word the mesh draw tests for `0x800`
    (`Terrain.dll:0x10045d47`) is loaded once (`0x1004502f`) from the record the mesh's slot 3
    answers; the one implementation (`AniMesh.dll:0x100134d0`) stores the file's stream-13 dword and
    ors in `0x20` alone. The stream is the archive's bytes in a view no call maps writable. Over the
    15153 batches the word takes 14 values over nine bits: `0x800` on none, against 633 with 8, 2953
    with `0x100` and 972 with `0x2000`. So no object takes the emulated **disc**.
  - **The lighter.** Every draw item carries the shade's gathered list (`0x100457c5` for a mesh,
    `0x1004482a` for a landscape cell), and `RenderVB` hands it to `CShade::ShadeIndexedStrided`
    (`0x1004df70`): nothing past the range or on a vertex turned away, otherwise material diffuse ×
    light colour × cos × (a₀ + a₁x + a₂x²), x = (range − d) ÷ range, the block's own three terms.
    Neither gather asks `0x20000000`, which only keeps a light out of the disc.
  - **Three statements of docs/11 are taken back**: kinds 6 and 7 do not "light nothing"; the
    attenuation triple is not dead data; and a Direct3D light *is* built (`0x10030620`), but only
    under `UseDXLighting`, which is 0 as compiled (`0x1005fcce`) — docs/11 had taken the descriptor's
    type word, 2, for its default.
  - *Seen*: C03 M02's Medium Mine is washed violet by `mineglow`'s blue light over the red scene
    (Part 6, 0:52–0:56), and the engine now is. The engine lit no vertex by an effect's light; it now
    carries the frame's 64 nearest and lights model and landscape vertices by the read falloff
    ([11-effects](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** Which way a type-9 dome's pole points, and what a sprite's mode is

  **A:** closed 2026-10-01,
  **read** and **measured**. A type-9 block is type 3 with one more step (`Effect.dll:0x100138c0`),
  and `CShade::RenderEffect` (`Terrain.dll:0x100288b7`) draws it as a mesh built once: **a true half
  sphere of radius 1, its pole at (0, 0, 1) of the sprite's own space**, 8 × 3, 16 × 6 or 24 × 9,
  drawn from both sides. The sprite's own z is set by the **sprite mode, the block's `+4`**
  (`Effect.dll:0x100103d2`): mode 0 faces the eye, mode 1 is a streak along the block's direction
  channel, mode 2 is square to it (`0x1000d110`). Of 2013 sprite blocks 983 are mode 0, 251 mode 1
  and 779 mode 2; of the 266 type-9 blocks 258 are mode 2, and **122 have a twin of the opposite
  direction in the same effect**: balls. `f_gener_ball`'s two blocks differ in two bytes, the sign of
  the direction's x. A block whose `+204` is set gives every facet the whole texture
  (`Terrain.dll:0x10028bbe`), which is the construction sphere's cells. *Seen*: the generator's whole
  gold ball (Part 6, 64:50) and the construction dome's opaque blue cells (33:32). The engine stood
  both halves on one axis and wrapped one texture round a dome
  ([11-effects](README.md)).

- **Q:** [M4] When a stream emits its first particle, and where burst and stream particles go.

  **A:** closed 2026-10-03, **read** and **measured**. Where they go stood already: position and
  size are (low, high, jitter, exponent) channels, and each stream particle draws its own far
  ends as it leaves.
  - **A stream.** The stamp of its last emission is the emitter's `+0x24`, and 0 is the stamp
    unset: the load writes 0 (`Effect.dll:0x10011257`), and so does every update that finds
    *t* outside the window with no particle live (`0x10011655`). An update that finds it 0
    makes it *now* and leaves without emitting (`0x10011668`–`0x100116bf`, re-read by the
    coordinator), and the loop's test is strict, so **the first particle leaves on the first
    update more than an interval after the first one inside the window** — never at the
    opening, never as a catch-up burst. The test adds lerp(+24, +28) by window progress and
    the step by *t* itself (`0x10011a30`, `0x10011c66`), two numbers on 90 of the 237 streams.
    Outside its window a stream makes no more, and the particles out live their turn of the
    ring.
  - **A burst.** A type-7 or type-10 block is +36 **groups** of +40 particles
    (`0x10001000`): group *i* leaves (1 − +28) × *i* ÷ groups of the way through the window
    (`0x1000118a`) and its particles share its age (`0x1000135b`); no generator draw goes into
    it. Of the 1321 blocks 754 are one group and 539, in 315 effects and all type 7, really
    leave staggered. Type 10's load clears the flag that ends a group at age 1 (`0x10001ab1`),
    and all 160 type-10 blocks live 0.2 to 0.45 of their window, so debris flies on past it.
    Found on the way: +140 is a fall, +140 × gravity (10) ÷ 2 × seconds² in world z
    (`0x1000120a`, `0x10001507`), 0 on 660 blocks, positive on 486 and negative on 175.
  - **The engine was wrong on both**, and is fixed and pinned; both M4 rows are gone, and one
    is left for what a fade below 0 draws
    ([11-effects](evidence/particles.md#a-burst-is-groups-that-leave-one-after-another)).

- **Q:** What slows an ambient stream.

  **A:** closed 2026-10-03: **nothing does, and the recording
  measured again does not show it**. The twelfth round's half pace is taken back.
  - *Read*: `stdCalculateGame`'s queue takt reads `timeGetTime` into the game clock and sends
    every object `(6, 0x1c, clock)` once a pass (`World3D.dll:0x10006bf0`, `0x10006ce1`); an
    agent's sub-code table hands that to its effect manager at `+0x174` untouched
    (`AniMesh.dll:0x100015ba`), and the landscape and the atmosphere do the same
    (`Terrain.dll:0x1001f0b1`, `0x100702ff`). A building's, a tree's, a stone's, a unit's and a
    round's manager all get the same milliseconds on every pass, with no divider, scale or
    distance gate.
  - **The 100 ms is an unseen effect's.** The manager's gate is opened by its own draw (flag
    8, `Effect.dll:0x1000408d`) and the instance's by its own (flag `0x40`, `0x10007de5`), so
    a drawn effect updates on every pass; the page had 100 ms for both.
  - *Measured* again (Part 5, PfAg6zSe-yM): with the whole plume in view, 19:25.1–19:28.3,
    four billows followed by hand rise 225–279 px/s over about 400 px, 1.4 to 1.8 s to cross
    against the read's 1.6 s life and half pace's 3.2. In the near view, scaled by the
    crater's 127 m over the eye, the smoke clear of the flame rises 39–62 m/s against the
    read's 62.5; that view alone does not separate the read from the 0.63 the twelfth round
    took from it, where the flame's slower puffs share the strip.
  - **The coordinator's control**, the same measure on the engine: how long a billow takes to
    cross the plume as far as it is seen, by cross-correlating its darkness along the axis at
    lags of 0.1, 0.2 and 0.3 s. The recording, 19:25.1–19:26.7: seen to 390 px, 260–300 px/s,
    **1.40 s**. The engine with the crater in view: **1.41 s** at the read pace and **3.06 s**
    at half. The measure tells the two paces apart by their factor of two, and the recording
    sits with the read.
  - Not measured: a second ambient stream in another mission, and the flame's beat, which is
    queued. **The engine's stand-in was wrong** and is removed with its row
    ([11-effects](evidence/running.md#who-hands-a-manager-its-time)).

- **Q:** What gives an effect's instance its level.

  **A:** closed 2026-10-03, **read** and
  **measured**. One writer, the draw: each time an instance is drawn the manager asks `CShade`
  slot 19 (`Effect.dll:0x10007e6d`, `Terrain.dll:0x10047fe0`) and keeps the answer at the draw
  context's `+0x60`. It is asked with the camera, the sphere about the instance's drawing
  emitters, and the world class of the manager's owner, and it answers by the sphere's size on
  screen: pixels per radian × atan2(r, √(d² − r²)), so it follows the resolution.
  - The thresholds (re-read by the coordinator, the constants at `0x1009b2bc`–`0x1009b2d8`):
    for classes 1, 2, 4, 7, 9 and 10 — the landscape, a unit, a round, scenery — scaled by
    `RobotDetail`, not drawn under **4** px, level 3 under **8**, 2 under **30**, 1 under
    **70**; for class 3, a building, scaled by `BuildingDetail`, **10**, **40**, **80** and
    **120**.
  - **It gates more than a dome's detail**: a burst's and a stream's particle is passed over
    while the level exceeds the detail number it drew when it was made (`0x1000ec50`,
    `0x100015eb`, `0x100120cc`). Of the 1558 burst and stream blocks 215, in 111 effects, lose
    a third of their particles a level, 531 lose two in seven at level 3 and 812 lose none;
    all 266 domes take their detail from it. A 5 m sphere on a robot is gone past 752 m; the
    volcano's 250 m sphere holds to 2160 m.
  - **A premise corrected**: the settings section had that detail number as *never read*; it
    had confused a stream's two per-particle arrays.
  - **The engine was wrong**, drawing everything at level 0, and is fixed and pinned
    ([11-effects](evidence/particles.md#an-instances-level)).

- **Q:** What lights the masts of C03 M02's Large Factory lavender.

  **A:** closed 2026-10-03, by
  the reading that closed the lit colour's fourth remainder ([above](README.md)). The
  lavender is the sun's **second light on the masts' diffuse alone**; the engine had added
  that light's highlight, which the game does not take. The yellow-orange is the **highlight
  of the chimneys' own `smoke_fr_02` lights** — kind 6, (2, 2, 0.5), range 15 through frames
  3.73, 2.6 and 2.6 long, so 56 and 39 — on the masts' skin `B_PLT_01`, specular
  (255, 245, 239) at power 3, and not the `f_smalllight_y` lamps, range 3.5, as the page had
  it; it moves with the eye, which is what gave it away.
  - The first mast at briefing time 61.8 s, north face, the face to the camera, south face:
    recording (94, 23, 43), (142, 15, 26), (224, 90, 47); engine before (192, 78, 138),
    (168, 15, 27), (150, 15, 25); after (99, 26, 47), (168, 15, 26), (230, 89, 44). Paired
    again by the coordinator at 54 s and 61.8 s.
  - **The engine was wrong twice over**, and is fixed. Seen in the same frames and queued: the
    factories' roofs and the mine's glow
    ([11-effects](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** [M5] How Direct3D Sound places a sound between the speakers.

  **A:** closed 2026-10-03 **as
  far as the game's files go**: everything the game hands DirectSound is read, and what is
  left is Microsoft's own mixer, which is in none of them.
  - *Read*: the default device at `DSSCL_PRIORITY` (`Ngi32.dll:0x1000c489`), the primary
    buffer PCM stereo 16-bit at 22050 Hz (`0x1000c50f`); each buffer `CTRL3D |
    GETCURRENTPOSITION2 | MUTE3DATMAXDISTANCE | LOCDEFER` with algorithm-table entry 0,
    `DS3DALG_NO_VIRTUALIZATION` (`0x1000e1c3`), played with `TERMINATEBY_DISTANCE`, its
    parameters applied at once. **The speaker configuration, a cone and a mode are never
    set** — a controlled negative: the sound code's 70 indirect calls go through 20 slot
    offsets, the four at `+0x24` are each a buffer's `GetStatus`, and the same tally finds
    `SetCooperativeLevel` and `CreateSoundBuffer`. The listener is the camera the frame is
    drawn through, its front and top the camera matrix's first and third columns
    (`0x1000d567`); the rolloff, Doppler and distance factors stay 1.
  - *Documented, not read* (Microsoft's `DSBUFFERDESC` page): plain left and right panning,
    one speaker alone at 90°, the vertical axis ignored. So a sound behind is not attenuated
    and one overhead sits in the middle.
  - **Three statements of the page are taken back**: +80 is not the buffer's mode — the
    setter keeps it past the `DS3DBUFFER`, where only the getter reads it (`0x1000dd4d`); the
    listener's setter does have a caller; and a loop past its far distance does not play on —
    the game stops the buffer where it stands and resumes it once inside
    (`0x1000e817`–`0x1000e8cf`).
  - **The engine was partly wrong**: its pan took height into account and now projects into
    the listener's level plane, and a loop past far is paused and resumed. The M5 row names
    only the mixer's curve and the Doppler shift, which the engine does not play
    ([11-effects](evidence/sounds.md#how-a-sound-is-heard)).

- **Q:** Which draw reaches a unit's own manager

  **A:** closed 2026-10-03 by read: **the unit's own
  mesh draws it.** The mesh keeps `QueryInterface(0x13)` at its `+0x38`
  (`AniMesh.dll:0x10007062`); its draw is slot 11 of the interface at its `+4`
  (`0x10014b30`), so the draw's `[this+0x34]` is that field, and the call at `0x100151ea` is
  on the agent's own manager. The earlier "*inferred*, interface `0x204`" took the offset in
  the object's coordinates.
  - The enumeration (`analysis/stdcalls.py`): 1221 indirect calls at `+0xc` in the install, 57
    with the manager's four-push shape, and this one site the only manager draw among them;
    the control finds the listener's one setter call, and the landscape's and the
    atmosphere's two known callers are the only ones pushing the key −2.
  - **Something does pass 0.** The pass is 1 only while the mesh's sphere is inside the
    camera's six planes and the draw's flag 1 is clear, and the landscape draws an object of
    no seen cell with `flags | 1` (`Terrain.dll:0x1001c8d7`). So header flag `0x800` means
    *only while my owner is seen*: it is on 198 of the 923 effects, holding 147 of the 618
    lights and 29 of the 517 sounds, all 29 of them loops. An unseen unit still draws its
    other effects, by the manager's flag 2 (`Effect.dll:0x1000635e`).
  - **The layer**: `CShade` slot 8 (`Terrain.dll:0x10042930`) picks it — a unit's sprites go
    to the world's layer 6 and sort with everything else, the camera's own unit's to layer 7,
    near 0.2 with the depth test off, under the cockpit.
  - **The engine is wrong in two ways and neither is fixed**; both are marked and tabled. The
    own unit's layer 7 waits on the cockpit's own pass, and the `0x800` gate on what *seen*
    is, which is queued
    ([11-effects](evidence/sprites.md#which-draw-reaches-a-units-own-manager)).

- **Q:** [M4] What a burst's fade below 0 draws: type-10 debris is not dropped at an age of 1, 118 of its 160 blocks fade to 0 there and below it after, and the renderer draws nothing at 0.

  **A:** closed 2026-10-31, **its premise corrected: nothing shipped hands the renderer a fade below 0, because a type-10 particle reads no fade.** It is a class of its own, `0x1ec` bytes, vtable `Effect.dll:0x1001eb90`, whose draw `0x1000bd10` hands the shade a triangle list and reads neither the fade nor the phase. The renderer would take one: its test is for exactly 0 (`Terrain.dll:0x10028886`) and the Shader wraps the rest into the alpha's byte (`0x1004f86b`), so −0.5 is 128. 0 of the 3571 fading blocks end outside 0..1, a type-7 group is dropped at 1, and a stream's slot stays under 1 by the ring's stepping, that last argued from the read. A lump is a tetrahedron, octahedron, cube, icosahedron, rod or plate. *Seen*: Part 8 at 3:45.2–3:45.6 has a solid textured lump changing outline among small dark chips, which settles the geometry and the spin and **not the fade**, which of the 923 effects that blast was not being established. The engine was wrong: `burst` is type 7 alone, and `debris` draws triangles, the 25 nameless blocks with them ([11-effects](evidence/particles.md#type-10-is-a-lump-of-geometry)).

- **Q:** [M4] An instance's level, its remainders: a moving stream's share of its instance's sphere, a light's sphere, and the atmosphere's owner class.

  **A:** closed 2026-10-31, read, **the engine right on all three**, comments only. A moving stream's radius adds half the distance from its middle to where it is now, a quarter of the way it has come (`Effect.dll:0x1001198b`–`0x10011a2d`). A light answers no sphere: its constructor zeroes the words (`0x100076e8`, `0x100091a7`–`0x100091b0`), nothing in its load or update writes them, and a radius of 0 is passed over (`0x10008676`), the control being the same field's writes at `0x10002bc0` and `0x10011a2d`. The atmosphere hands itself to `CreateFxManager` and answers 7 (`Terrain.dll:0x1006faa0`), the shade's entry for which is the robots' arm (`0x10048291`). The row narrows to the window's width ([11-effects](evidence/particles.md#an-instances-level)).

- **Q:** [M4] What *seen* is for a unit's own effect manager, so the 198 effects carrying `0x800`, 147 lights and 29 looped sounds among them, stop with their owner unseen: which cells the landscape walks, the mesh's sphere, which flags `CBuilding::Render` adds, and whether a gun on a turret counts the camera as its own.

  **A:** closed 2026-10-31 for the read, **and it corrects the line and [11-effects](README.md): they do not stop.** The instance's update has one caller, its tick (`Effect.dll:0x1000629e`), and that has one, the manager's (`0x10003e90`), and a light's and a sound's draw slot is the bare `ret` at `0x100026f0`, so `0x800` withholds a draw alone, on the 535 blocks that have one: an unseen owner's lights and loops go on every 100 ms. Cells are those in the rectangle round the camera's five points, each seen unless its box, −100 to 500 in z, lies wholly past one plane; `CBuilding::Render` adds 3 outside the planes and `0x48` inside; a second manager draw, per part and keyed by node, has no plane test (`AniMesh.dll:0x1001044b`), which is what the doc's *the only manager call* had missed; and a gun does not count the camera its own, 0 of `guns.rlb`'s 124 control files and of `weapon.rlb`'s 66 carrying one against all 58 of `turrets.rlb`'s. The engine had the lights and sounds right and now holds back an unseen owner's `0x800` sprites; the remainder is queued ([11-effects](evidence/sprites.md#which-draw-reaches-a-units-own-manager)).

- **Q:** [M4] The owner values of time modes 9–14: the spin over the top spin, and one minus the
  owner's life fraction (property `0x31`), which nothing set, so nothing burned and a shot tree
  never caught fire

  **A:** (a stand-in row with no line here) — closed 2026-11-10, read and measured,
  **and the engine was wrong: a plant shot under three tenths of its life catches fire.** Property
  `0x31` is the control system's `+0x590 ÷ +0x58c` (`Control.dll:0x1000df55`), a tree's as a
  machine's; the spin is property `0x24`, `+0x1d4` (`0x1000de98`), over the frame's turn rate.
  **Block entries 6 and 7 reach a tree**: the control tick sends kind 10 straight to the life update
  (`0x1000c294` → `0x1000c74a` → `0x10012a40`) every 250 ms ± a quarter, and only after a change of
  life (`+0x598`); with two or more running-gear nodes their fractions decide, and otherwise the
  object is critical under 0.3 of its total for kind 10 and 0.2 for anything else. Onset runs entry
  6, sets condition byte 14 and moves the mark to the life left; recovery runs entry 7. The 8
  mode-14 effects are exactly the 8 flagged `0x40`, and 8 of the 32 entry-6 controllers are the
  burning plants', each switching on its `tree_flame` and its sound. **0 of `static.rlb`'s 72**
  `.ndp` tables carry running gear, against **12 of `bases.rlb`'s 24**. The engine ran neither entry
  and fed no life fraction; `parkan_sim::critical` now switches the fires on and off for trees,
  stones, buildings and the hero's chassis and hands each effect its owner's life fraction, and C03
  M01's plant catches fire at *t* ≈ 0.75, within its flag-1 jitter. The wreck's burn was read on the
  way, a tenth of the onset life a second. The spin and the life update's pace are read and wait on
  the engine, queued as a line of their own
  ([11-effects](evidence/running.md#how-an-effect-runs),
  [13-control](../13-control/evidence.md#critical-damage-block-entries-6-and-7)).

- **Q:** [M4] How fast a lamp shimmers

  **A:** closed 2026-12-05, read and measured, and the engine was
  wrong: **a drawn lamp redraws its light on every pass, at any frame rate, and an unseen one every
  100 ms.** The instance's update gate (`Effect.dll:0x1000817a`–`0x100081d5`) puts a deadline 50 ms on
  from *now* while its flag `0x40` is set (`0x1000817e`, the 50 at `0x1001e4e8`) and passes before
  it, so the pass after any draw updates; past the deadline it waits the 100 at `0x1001e4e4` since its
  last. The draw sets `0x40` with a pass argument before it tests the sphere, the planes or the
  level, without one when the eye stands inside its sounds' sphere (`0x10007dd0`–`0x10007de5`), and
  again where the level lets it draw (`0x10007e8e`); a light's five draws and header flag 1's jitter
  on *t* (`0x1000830e`) sit behind the gate. *Measured*: the Large Factory's mast lit by
  `smoke_fr_02` in C03 M02's briefing ("Part 6", -yNnsqudMzw, 1:30.6–1:32.6, 60 fps) changes its red
  by a median 8.3% a frame over 111 frames, against 2.0% for the rock beside it, 70 of 110 steps over
  5% against 26, its lag-1 autocorrelation −0.22 detrended where a 100 ms hold would make lags 1 to
  5 positive. The engine held every light 100 ms; each instance now keeps the game's gate. The
  streams the draws come from stay a stand-in, module-wide in the game (`0x10024c80`, `0x10023688`)
  and stepped by every light and burst in the process. *Coordinator re-read*: the 50.0, the 100.0
  and the `or al, 0x40` at `0x10007deb`
  ([11-effects](evidence/lights.md#a-lights-jitter-is-five-draws-an-update)).

- **Q:** [M4] How an effect sprite fogs

  **A:** closed 2026-12-05, read, and the engine was wrong: **one
  factor for the whole sprite, at the eye's distance to its item's first vertex.** The distance is
  item slot 5 (`Terrain.dll:0x10028436` → `0x1003c340`), from `CShade +0xb98`, the camera matrix's
  fourth column copied at `0x100464f1`–`0x1004653c`, to the first vertex carried into the world by
  the item's matrix — d² times `g_FastProc +0x2c`, a reciprocal square root (`Ngi32.dll:0x1001d6d0`),
  which `0x1004bf20` squares again — and the factor goes into the item's `+0x1a0` colour, which
  every corner shares at stride 0. It is the distance the sorted layer keys on, not the eye-space
  depth nor the sprite's centre. The engine fogged a pixel at a time; every corner now takes the
  quad's one depth, a light's disc and a lump keeping theirs
  ([11-effects](evidence/sprites.md#how-an-effect-sprite-is-coloured)).

- **Q:** [M14] The window an effect's level is cut from

  **A:** closed 2026-12-05, read, and the engine
  was right: **the drawing camera's own viewport and field.** The shade asks the camera its draw was
  handed (`Effect.dll:0x10007d66`, pushed at `0x10007e6b`); camera slots 4 and 27
  (`Terrain.dll:0x10083de0`, `0x100851c0`) read that camera's view at `+0x19c`, its rectangle at
  `+0x10`, written through camera slot 3 (`0x10083db0`), and its field at `+0x234`; `iron3d.dll` sets
  the rectangle to the display's (0, 0, w, h) at `0x10036700`–`0x10036732` and its twin
  `0x100369f8`, and of the 10 slot-3 calls a sweep finds those two alone set one, the other eight read
  one by one. The engine cuts by the window's width and the eye's field, zoom and all. **This
  corrects docs/11**, which had 1.7 rad as the game's field: it is the reflection camera's start
  (`0x1001ffd7`), and the hero's camera part hands its view 1.3, 788 pixels to the radian at 1024
  across ([11-effects](evidence/particles.md#an-instances-level)).

- **Q:** [M4] The spin of an effect's owner, read and waiting on the engine.

  **A:** closed 2026-12-13, with the
  dust's line under *Mission 04*: every unit runs its own controllers' load groups now, so the 31
  effects in mode 15 take the machine's speed and spin, and the row is gone
  ([11-effects](evidence/running.md#how-an-effect-runs), [13-control](../13-control/evidence.md#a-units-load-groups)).

- **Q:** The scale a stream particle's own matrix carries

  **A:** closed 2026-12-17, read and measured, and
  **it corrects the read of 2026-10-03**, which took `g_FastProc`'s `+0x98` for a length alone: it
  normalises its vector in place and returns the length it had (`Ngi32.dll:0x10024a50`, the SSE
  builds `0x1001dfa0` and `0x1001df50`; called at `Effect.dll:0x10011de4`), as docs/30 already read it
  for the camera, and the coordinator read its reciprocal square root. So the particle's matrix is
  orthonormal — the way the effect moved, or the frame's first axis; the frame's third axis crossed
  with that, made unit; and their cross — and carries neither the frame's 2.6 nor the instance's
  scale: a stream draws its block's metres, which is what the Large Factory's recording shows. 47 of
  the 237 streams are in the 45 effects whose header scale is not 1, and the 32 effects that share one
  `NE_Plzm02_W` block byte for byte span header scales of 0.03 to 3. The engine multiplied a stream's
  place and size by the instance's scale and took the frame's own axes; it now builds the game's
  matrix, with no scale, and its streams lie along their way (`0ef4bf6`;
  [11-effects](evidence/beams.md#where-a-puff-goes-and-which-way-it-lies)).

- **Q:** [M11] Which cell of its material an effect sprite samples

  **A:** closed 2026-12-17, read and
  measured; the cell was right and the colour was not. `GetMaterialPhase`'s block carries key *i*'s
  texture and cell (`World3D.dll:0x1000392f`–`0x10003960`), `CShade::RenderEffect` builds the item's
  material from it with the mesh draw's routine (`Terrain.dll:0x10029aa0`, the cell to the item's
  `+0xc0`), and `RenderVB` sets that cell for every textured item (`0x100301f6`): the key's cell, as
  the engine drew it. The masked lerp it left out is drawn: 60 of the 165 animated materials effects
  name carry the ambient's bit in their mask, every one with keys whose ambients differ (`SMOKE_ADD`,
  `SMOKE_DARK`, `FIRE_SMOKE2`, …), and a sprite now carries the glided ambient as its colour over a
  white copy of its key's look (`0d10197`;
  [11-effects](evidence/sprites.md#how-an-effect-sprite-is-coloured)).

- **Q:** [M4] Which record's word switches a point light's disc on over a landscape face

  **A:** closed
  2026-12-17, read and measured, and the engine's gate was right. `CShade::StartMeshRender`
  (`Terrain.dll:0x100437c0`) keeps the landscape's interface 1 at `+0xcac`, the sub-object at `+0x13c`
  (QueryInterface `0x1001a120`, vtable `0x1009a3c4`), whose slot 4 (`0x1001a470`) answers its own
  block; that block's `+0x3c` is the face record's first dword, copied at every ask
  (`0x1001a52c`–`0x1001a531`). So the word is face field 0, as *derived*. `0x200` is set on all
  275,882 faces of the 33 maps (173,827 at level 0); the control, the same count, finds `0x004` on
  32,450, `0x008` on 3,630 and `0x2000` on 6,102. A footing face is written `0x300` (`0x1000d9d8`),
  and no store in `Terrain.dll` clears the bit, where the same sweep finds the insertion's
  `or ah,0x80` (`0x1000da02`) and `or ch,0x80` (`0x1000c8e7`). The engine now lays discs over the
  footings' bands too, which an install test pins; that it takes a cut face whole or not by where its
  centre falls is read since and waits on the engine (`0ef4bf6`;
  [11-effects](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** [M14] What silences the hero's breath in its own view

  **A:** closed 2026-12-18, read: **nothing
  does, and the engine was wrong about where it plays**; whether it stays silent is queued, the
  player's to say. A type-2 block's place is lerped from its `+16` to its `+28` by (t − `+8`) ÷ (`+12`
  − `+8`) and put through the instance's matrix (`Effect.dll:0x10012d44`–`0x10012da7`,
  `0x1001302a`–`0x100130d7`): of the 517 sound blocks the two ends agree on all, and 24 stand off the
  frame's origin, 23 loops at (0, −3, 0) and `env_lightning` at (0, 0, −1). `hero_breath` hangs on the
  turret's `H_eff_*` points on node 3, whose second axis is the turret's up, so it loops 3 m under the
  mouth, 3.2 m from the eye, past its near distance of 1 and inside its far of 4: a third of whole,
  −10 dB. The engine put every sound on its frame's origin, the breath 0.6 m from the eye and whole;
  `Instance::sound_position` now places all 24, by 1 to 3 m. **The recording never showed the breath
  absent**: the 2026-09-15 check mixed it in at the voices' level, a gain of 0.257, where an effect
  reaches Mission 01's recording at the hero's cannon's, a median of 0.120 over 37 shots (0.08 to
  0.14), 6.6 dB lower. Mixed in whole at 0.120 it is found at none of its 22 starts, by six correlation
  detectors or by one that follows the loop from start to start, 0.045 at the true phase against a
  mean of 0.046 over 590 others; at the voices' level that one finds it, 0.100 against at most 0.082
  elsewhere (*the control*). *Coordinator re-read*: the block's `+0x1c` less its `+0x10`
  ([11-effects](evidence/sounds.md#how-a-sound-is-heard)).

- **Q:** [M14] Whether the hero's breath stays silent, which is the player's to say

  **A:** closed
  2026-12-18, **decided by the player: it sounds as read.** The engine had kept it silent since
  2026-09-15 for the report of an unneeded sound repeating with the hero selected, made while it
  played whole 0.6 m from the eye; it now loops from the hero's first tick 3 m under the mouth at a
  third of whole, and the stand-in and its row are gone. `the_heros_breath_loops_once_while_its_steps_are_heard`
  and `mission_01s_heros_breath_stands_3_m_under_its_mouth_past_its_near_distance` hold it, and
  Mission 01 with the hero in hand still starts nothing but the ping, the steps and that one loop
  ([11-effects](evidence/sounds.md#how-a-sound-is-heard)).

- **Q:** [M4] *Seen*'s remainders

  **A:** closed 2026-12-18, read, **the engine wrong and fixed**; what
  is left of it, the camera's own unit's sprites in layer 7 under the cockpit, is read and waits on
  the cockpit's own pass (the README's M3 row). The camera's five points are its eye and four far
  corners: `CBufferingCamera::GetFrustum()` (`Terrain.dll:0x10082180`) takes its near and far not
  from the camera but from the prim buffer's layer (0, 0), group 0's pass, 0.5 and 700
  (`0x100823e6`–`0x10082427`), and the frustum (`0x1008c3a9`–`0x1008c484`) sets the eye first and
  the four corners 700 along the forward axis, far × tan(field/2) across and that × height/width
  up, so the walked rectangle reaches 700 ahead and 1064 m across at the hero's field of 1.3; the
  four sides and the far plane come from index triples (`0x1008233e`–`0x100823a0`), the near plane
  the far turned round through the near point (`0x1008c6d0`–`0x1008c755`), and an object is filed in
  the cells its sphere's square covers (`0x1001f40b`–`0x1001f537`). The engine walks those cells now
  (`fx::Grid`, `fx::Sight`): an owner in no walked cell draws nothing, `0x800` or not, and a round,
  always drawn, is seen only from a seen cell.
  `scene::a_building_in_no_cell_the_landscape_walks_draws_none_of_its_sprites` failed first, a
  Mission 02 building's `smoke_fr_02` drawing all 72 of its sprites with the camera's back to it;
  it draws none. The stand-in and its *Read since* row go
  ([11-effects](evidence/sprites.md#which-draw-reaches-a-units-own-manager)).
  *Coordinator re-read*: the near and far fetched through the prim buffer at `+0x220`.

- **Q:** [M4] A type-10 lump's remainders: whose lights light it, its owner's interior and its
  owner-only lights not followed; and the 1 → 0 block

  **A:** closed 2026-12-20, read and measured, **the
  engine wrong on both its clocks and fixed**. Its material, its lighting by the table's normals, its
  list and its two clocks were read on 2026-11-10 and three times 2026-12-17 and 2026-12-18. The
  twenty-ninth round put the clocks in: the burst draw (`Effect.dll:0x10001300`) adds the last
  update's step to each live group's fall clock (`0x10001525`) and hands each particle the level lets
  through (`0x100015eb`–`0x10001612`) to slot 0, which turns a lump by its own small angle
  (`0x100016a4`, `0x1000bc49`), and the instance reaches its emitters only inside the drawing
  camera's six planes and under level 8 (`0x10007e0a`–`0x10007e7b`). The engine now asks each frame
  which instances its camera and the water's mirror draw (`Play::effects_drawn`) and steps each as
  drawn (`Instance::drawn_at`): `exp_b_be`'s 20 lumps fall 7.5 m in a second with the camera on them
  and not at all with its back turned (`a_lump_out_of_view_neither_falls_nor_turns_and_one_in_view_does`).
  Whose lights: an explosion's own lights light everything, all 322 light blocks in the 352 effects the
  144 `.exp` files name being kind 5, where the owner-only kinds are 1, 12 robots' engine effects, and
  6, 167 effects of interior lamps, signs and breath; a node's explosion now keeps its object
  (`fx::Exploded`), and its lumps take that object's owner-only lights, and no sun where it stands on an
  interior node (`AniMesh.dll:0x10007300`). What the engine still does otherwise — a round's lumps
  without the round's own owner-only lights, and a light taken by its reach at each corner where the
  game's gather takes it by the owner's sphere — is read, and a row of the README's *Read since*; and
  no recording shows a block whose fade runs 1 → 0, so that it holds whole to the end rests on the
  read ([11-effects](evidence/particles.md#type-10-is-a-lump-of-geometry)).

- **Q:** Where Part 5's recording stood over C03 M01's volcano, and its glow's brightness there

  **A:** closed 2026-12-20, measured, **the engine wrong in the glow's shape and every earlier round's
  volcano the wrong one**: from 4:06 to 4:26 the recording looks at the map's second `s_tree_33`, at
  (745.86, 580.96) under a scale of 2, not the first. The satellite map, open 4:06.4–4:12.9, ties its
  32-texel grid to the video; three buildings on the radar fit one place and heading to 0.2–1.0 m on
  each of 28 frames, (1110.5, 366.8) facing 137.8° at 4:19.0, the factory 65.9 m off by the radar at
  4:08 and 66.7 ± 4.7 by the map, *the control*; from there the crater stands 11.8° left of the
  heading, 423 m off, where the recording's glow is 12.5° left, the first volcano 40° right and out
  of view. Its brightness was never the gap: the engine's yellow there was 0.71 to 1.07 of the
  recording's before any change, the gauge bars (181, 137, 66) against (183, 137, 66), *the control*
  on the coding. Its shape was: `Effect.dll` draws every particle of a stream facing the eye in its
  own matrix, stretched by its size on each axis (the load's mode 0 at `0x1001158d`, the draw
  `0x10012279`–`0x100122df`), where the engine streaked any whose x and y sizes differ, 183 of the
  237 streams, the crater's `tree_light_33b` a column 10 px wide and 27 tall against 16 by 17. Now
  0.82 to 1.46 of the recording's yellow and 14–16 px across against 15–18
  (`c03_m01s_crater_glow_faces_part_5s_eye_its_size_across_and_up`). Bursts may streak the same way,
  queued ([11-effects](evidence/beams.md#a-streak-would-stand-as-a-column)).
  *Coordinator re-checked*: the four `s_tree_33` placements, and the bearing and range from the fitted
  place.

- **Q:** **Whether a burst's particle faces the eye as a stream's does**

  **A:** closed 2026-12-23, read,
  measured and seen, **the engine wrong and fixed**: it does, unless its block's `+4` is 1. The load
  writes sprite mode 3 there and mode 0 for any other value (`Effect.dll:0x100019d0`–`0x100019fb`), and
  mode 3 is a streak along the way the particle went since its last draw
  (`0x10009575`–`0x10009734`), whatever the frame was built from. Of the 1161 type-7 blocks 696 are
  mode 0, smoke and fire, and 465 mode 3, sparks. *The control* on the streaks: three sparks followed off
  the LTW-34 in Part 6 at 48:06.0–48:06.3 go at 131°, 113° and 58° and lie at 132°, 112° and 59–62°,
  72° apart, where the engine drew all ten of a hit parallel; that mode 0 faces the eye rests on the
  read (`a_hits_sparks_lie_along_their_own_ways_out_and_its_smoke_faces_the_eye`)
  ([11-effects](evidence/particles.md#how-a-bursts-particle-is-turned)).
  *Coordinator re-read*: the mode's write and mode 3's direction.

- **Q:** **What takes the last tenth or so off the red an explosion lays on the grass**

  **A:** closed
  2026-12-23, read and measured, **the engine wrong and fixed**: the scene colour. Taken a channel at a
  time the gap was not one number: over the three flashes of training mission 1 the recording had 0.86 to
  0.88 of the engine's red, 0.75 to 0.79 of its green and about all of its blue, which no fault of place,
  size or falloff makes. The engine added the scene colour to the light's disc; the game's lighter holds
  the disc's colour up to it (`Terrain.dll:0x1004f225`–`0x1004f23d`, `maxps` at `Ngi32.dll:0x1001d98d`),
  as the engine had it on every other lit surface. The sum is (1, 0.60, 0.16) under Mission 01's 40/255
  and the larger (0.89, 0.45, 0.16), 0.89, 0.74 and 1.00 of it. Drawn again, the recording has 0.96 to
  0.98 of the red and 1.00 to 1.03 of the green; *the control*, the blue, which the fix leaves alone, moves
  by 0.01 at most (`a_lights_disc_has_the_scene_colour_under_it_and_not_in_it`)
  ([11-effects](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** What keeps the smoke of `hero_breath` off the picture.

  **A:** closed 2026-12-24, raised the same day from
  checking C05 M01 against a recording ("Let's Play - Parkan: Iron Strategy, Part 10 "The Last Gate" (Final)",
  hR6FlNr1H38). **The hero's own body.** It was neither the pass nor the six planes the line asked about: the
  smoke's bit 8 takes its depth test off only while the effect's point is in view, the query that asks leaves
  out no object (`Effect.dll:0x10007eb5`–`0x10007f7f`, class mask `0x41a`), and the point is inside the hero.
  openparkan passed the hero over there, as a round of the hero's own does. Now met, the body hides the smoke at 14,
  16 and 19 s, and the hero's gun flashes from the cockpit are the same to the pixel, which is the control
  ([11-effects](evidence/sprites.md#how-often-the-point-is-tested-and-what-the-ray-meets)).

- **Q:** Which face of the ground a light passes over, and why.

  **A:** closed 2026-12-24, raised the same day from
  checking C05 M02 against the same recording. **Face 1699 of `FINAL`'s landscape, and no light passes it over**:
  its disc is drawn 7 mm under the ground. The face's normal is made unit by `rsqrtss` with no Newton step
  (`Ngi32.dll:0x1001d7b0`), so it is 1 + ε long, and the disc's plane is 2 d ε off the face's, d = 45 m there. The
  vertex nudge lifts it by less than that nearer than 16 m to the eye. *Measured* over 12 moments: no disc on that
  face to 15 m and all of it from 18 on. The control is the eight other faces with light enough to score, which the
  same arithmetic leaves lit. It does so with AMD's `rsqrtss` and not with Intel's, whose estimate would darken two
  others out to 34 and 46 m, so the recording was made on an AMD machine (*inferred*). openparkan takes AMD's
  whatever it runs on
  ([11-effects](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** What stands the flame of `tree_light_34` up in one shot of C03 M03's briefing.

  **A:** closed 2026-12-24,
  raised 2026-12-23 from checking C03 M03 against a recording, and **the engine was wrong**. An effect that
  stands still does not lay its particles one way. Where a stream's way is exactly nothing the update writes the
  frame's first axis over it (`Effect.dll:0x10011ba9`–`0x10011bb1`), and the stamped place then steps by those
  same words (`0x10011c14`–`0x10011c2c`): it is pushed off the effect and comes home over the next emissions, a
  coordinate at a time, and a particle that leaves on the height alone stands straight up. On this plant, placed at a scale
  of 3 which its control points' directions carry (`Control.dll:0x1001b52b`), the height is the last home, and the stamp's
  drift off the millisecond makes that common from 20 to 28 s of the effect's age, where the shot falls. *Seen*:
  ten upright of 48 in the shot, 3, 7, 3, 11, 3, 7, 3, 7 and 3 emissions apart, never nearer than the three the read
  allows. **The controls** were worked out before the frames were looked at: one in 25 to 100 in play, where the
  recording has 2 of 81; none for `s_tree_48` in C04 M01's briefing, whose glow keeps the flat shape. The
  shot over nine runs now spans the recording on five of its six figures. **The same rule turned up in a second
  place, which nobody had asked about**: a construction ray's 34 clouds go up one at a time and the rest into the
  ground, five in "training mission 3 The field base" (3:52 to 3:54.4) and five in "Part 6" (15:28.5 to 15:31),
  where openparkan sent up all 34 in a sheet.

  **Q:** How often the briefing's flame is updated is queued.

  **A:** Once a drawn frame, on a
  clock that went by 8 ms: closed 2026-12-27, below.
  *Coordinator re-read*: the test, the write and the step, the scaling of all six numbers, and the recurrence
  itself, run apart from the listing: with passes 1 to 4 ms apart 2 to 16 upright of 47 at a scale of 3, none at 60 a second, and none at a scale of 1,
  all on a clock that tells every millisecond, which the recording's did not
  ([11-effects](evidence/particles.md#a-still-effects-particles-turn-about)).

- **Q:** What has C03 M03's briefing move its burning crater's flame on every 4 ms or less.

  **A:** closed 2026-12-27, raised
  2026-12-24 from the flame's own line, and **the premise was the mistake: nothing does**. The number the object queue sends
  an effect manager is `timeGetTime` less the pauses, the machine's uptime, and the manager keeps it as a **single**
  (`Effect.dll:0x10003d68`–`0x10003d6e`). So its clock goes by 1 ms to 4.66 hours on, 2 to 9.3, 4 to 18.6, 8 to 37.3 and so on,
  and the count of 4 ms was reckoned on a clock that tells every millisecond. At one pass a refresh on a clock of 8 ms the
  recurrence stands the flame up at the recording's very ten of 48 in 451 of 32,000 starts; at 1, 2, 4, 16, 32 and 64 ms none of
  192,000 comes within two places. *Seen* apart from the flame: a volcano's plume in the same briefing ("Part 7", 0:44.0 to 0:46.4) goes
  1.41 times its step on 10 frames of 144, 16 ms and 24, a machine on for 18.6 to 37.3 hours; and the sparks about "Part 6"'s
  construction ray go by 16 ms and 18, a clock of 2. **The controls**: the same kind of plume in "Part 5" has 1 long step in 229; the
  plant in play is up 2 times in 81 where the model says one in 40 to 100; `s_tree_48`'s flame never, at any of the seven
  steps. The engine's stand-in, a briefing's streams updated on every millisecond, is gone. How long a player's machine was on is in no
  file, so it counts from 0, on the player's word (2026-12-27), and the crater burns flat; `--uptime 24` has it leap.
  *Coordinator re-read*: the load and the store, and the recurrence written again from the doc's prose: 12 of 1000 starts at 8 ms have the
  recording's nine gaps, and 0 of 250 at each of 1, 2, 4, 16 and 32
  ([11-effects](evidence/running.md#the-clock-is-the-machines-uptime-in-a-single)).

### Motion, ground and controls

- **Q:** What the eye the sprite draw is handed has been transformed by

  **A:** closed 2026-10-01,
  **read**: `g_FastProc` slot `0x68` (`Ngi32.dll:0x100248f0`), the projection on each axis of the
  matrix over that axis's squared length; the instance's scale is in the matrix
  (`Effect.dll:0x10007c90`). The engine's assumed transform was the right one in kind and is now the
  read's ([11-effects](evidence/sprites.md#a-sprite-is-drawn-through-its-frame)).

### Turrets, weapons and camera

- **Q:** How the camera applies the colour it is handed in mode 2

  **A:** closed 2026-10-01 but for one
  figure, **read**, **measured** and **seen**. Raised by two frames of "Let's Play - Parkan: Iron
  Strategy, Part 6.5" (8:13.0, 8:15.5) in which a building's placement ghost is one flat colour, red
  (253, 23, 42) then green (129, 253, 42): the ghost's colour over (129, 23, 42), C03 M02's scene
  colour at that hour.
  - **Mode 2 makes the camera's colour every batch's self-light and takes its texture away.**
    `CShade`'s mesh draw (`Terrain.dll:0x10044ea0`) asks the camera its mode per draw item
    (`0x1004570f`); on 2 it writes the colour over the item's material ambient
    (`0x1004574c`–`0x1004576e`) and sets both textures to none.
  - **The scene colour is a floor, not an addend.** The shade's lighter calls `g_FastProc` `+0x50`
    (`0x1004f225`–`0x1004f23d`) with the vertex's light sum, the material ambient and the scene
    colour, and all four builds add the first two and keep the larger of that and the third, channel
    by channel (`Ngi32.dll:0x100248a0`, `0x1001ffc0`, `0x1001bdd0`, `0x1001d980`: `addps`, `maxps`).
    [11-effects](README.md) and the engine's world path had the three summed.
  - **A panel's view is lit by the shown unit's own two lights and nothing else.** Draw flag `0x200`
    gives the shade's gather flags 1 and 4 (`Terrain.dll:0x100478c0`): the object's own light manager
    alone, and only lights flagged `0x4000000`. A mesh makes two such at set-up
    (`AniMesh.dll:0x100070c9`–`0x1000723b`): (−1, 1, −1) in grey 0.25 and (1, −1, 1) at 0.35 of it.
    **The ghost is flat because its `0x5f0` lacks `0x200`.**
  - *Measured*: an unlit patch of the hero's own figure at 1:52.5 of Part 6 reads (151, 127, 57)
    under a scene colour of (156, 40, 59) — green is the node's 0.5 alone, where an addend would give
    167. Docs/35's old (39, 162, 41) on C00 M01 is (0, 128, 0) over that mission's (40, 40, 40).
  - The engine drew both lifted toward white with no scene colour; the same patch is now (154, 127,
    58) and the dummy (40, 163, 40) ([35-hud](../35-hud/), [32-builder](../32-builder/)).
    Queued: what lights a unit of more than one part, which the recordings show about twice as
    bright as one pair gives.

### Mission 03, *The Field Base*

- **Q:** [M12] The construction sphere's look: its effects' time mode 0 and slot `0x1c`

  **A:** closed 2026-09-22: mode 0 is only an idle instance's resting mode, which action 10's start mode replaces (`Control.dll:0x10002f9d`); nothing in `Control.dll` calls slot `0x1c` (control: the same sweep finds 22 calls at 13 slots through the controller's manager, the start at `0x10002fad` among them), and all 133 blocks of the four sphere effects open above t = 0, so an idle one shows nothing. The dome showed partly because the engine laid it on its side, half under the ground, and looped it; it now stands up and runs in the mode its code starts, checked against the recording's frames at 203–237 s ([11-effects](README.md), [32-builder](../32-builder/evidence.md#the-construction-sphere)).

### C03 Mission 02, *The Convoy*

- **Q:** **The effect light on the ground**, an explosion's own light on the grass from the place it was
  seen

  **A:** closed 2026-12-23, measured, **the engine unchanged, and the dummy, its effect and the hero's
  place all wrong before**: the one that dies is the small `l_targ` at (1045.8, 495.2), not the big one at
  (1058.7, 445.7), its effect `aim_exp_S`, and the hero stands at (950.5, 493.5), not (955, 443), fixed by
  the two dummies still on the skyline and the panel's 125 m, *the control*. The three flashes are its four
  parts: the base at 147.73 s, 17.8 in size; `ASd2` and the `ASd3` it took along at 149.83, 10.9 and 8.25;
  and the panel `ASd1` at 150.77, in the air about 100 m out, 10.1, 3.03 s into the 3 s a knocked-off part
  flies. Set off so in the engine they lay 1.1 to 1.3 times the recording's red, spread over the grass as it
  is, not 2.5; *the controls*, `ASd2` alone gives 0.7 of the second flash's and `aim_exp_L` in the first's
  place 2.2. What takes off the last tenth or so is queued
  ([11-effects](evidence/lights.md#what-a-light-does-to-a-surface)).

- **Q:** **The red under Part 6's *MWW-24* at 48:23–48:28**

  **A:** closed 2026-12-23, read, measured and seen,
  **the engine right and the docs wrong**: no light, but the flash's own sprite. `gun_can152_fx`'s emitter 0,
  `NE_Gun02`, faces the eye, and the camera is zoomed 7.6 times from 48:18.5 to 48:30 and stands 0.94 m
  above the muzzle, so only the sprite's red rim comes up into the foot of the view: the recording's red
  goes 67 to 107 there and the engine's 54 to 130. *The control* is the same flash unzoomed, from 48:30, a
  small star in both. The struts taken to be missing are only outside the zoomed view
  ([11-effects](evidence/lights.md#what-a-light-does-to-a-surface)).

## Readings since corrected

- **Was:** C03 M01's volcano smoke rises at about 0.63 of the read speed in "Part 5" (PfAg6zSe-yM), 4:19.4–4:24.4, scaled by the width of its puffs, so every ambient stream runs at half pace.

  **Now:** 2026-10-03: it rises at the read's pace, and nothing slows a stream. The 0.63 most likely came from the strip under 80 px over the crater, which the smoke shares with the flame's slower puffs (*inferred*, from its taking its scale from the puffs' width) ([11-effects](evidence/beams.md#the-smoke-rises-at-the-reads-pace)).

- **Was:** an effect that stands still passes the test for "exactly nothing" every time, since a place that never changes gives 0, and its particles always lie along the frame's first axis.

  **Now:** 2026-12-24: it passes once in a while. The axis that stands in for the way is what the stamped place steps by, so the stamp leaves the effect and comes back over the next emissions ([11-effects](evidence/particles.md#a-still-effects-particles-turn-about)).

- **Was:** the crater in "Part 5"'s near view, 4:19–4:25, is the volcano by the player's base, so its height over the picture's middle gives the scale, and openparkan's glow is about half as wide as the recording's (2026-12-18).
  - The scale: the crater 632–678 px over the middle for the 127 m it stands over an eye on the base (158.5 against about 32), the camera level, 5.0–5.3 px to the metre. With the eye 128 m under the crater the recording's glow, 33 to 49 px, came to 7.7 to 9.5 m, 8.7 m the median and 8.6 to 8.7 in each third of the run.
  - openparkan, the hero on the mission's start (1310, 900.6), 294 m from the first crater, sight level, 2048 × 1536 (4.59 px to the metre there): the glow 18 px, 3.9 m, 8 s into the mission; 27 px, 5.9 m, at 70 s; 21 px, 4.6 m, at 280 s, when the sky's clock stands where the recording's colours do (its horizon (192, 20, 0) at 08:00, fog to 700). Its brightness wobbled by 0.19, 0.30 and 0.12, its width had 5 to 16 % of its power in 12–13 Hz. So 4.6 m against 8.7, and a wobble 1.3 times the recording's at a matched hour, where a first note had three times, and "almost nothing" at 12.5 Hz for one of them, which neither has.

  **Now:** 2026-12-20: the crater in view is the mission's second volcano, 423 to 331 m off, and the glow is 7.4 to 8.6 m across. What made openparkan's narrower was that it drew the particles as streaks ([11-effects](evidence/beams.md#the-craters-glow)).

- **Was:** "Part 5"'s hero stands at (1188, 356) at 4:19.0 and (1182, 444) at 4:25.0, south-south-east of the first volcano, 408 m and then 323 m from it, and what lets the recording's glow stand whole on the peak is not established (2026-12-18).
  - The bearings: the glow 196 px left of the sight and 239 px above it at 4:19.0, on a game view 1430 px wide at 1080 lines, with a unit 75 px right of the sight; 362 px left and 343 above at 4:25.0, the unit dead ahead and twice the size; the target panel's *Small Factory* 83 m off, then 159 m. The factory was taken for clan 2's `splant01` and the unit for clan 4's `31mons`, which it was not.
  - From (1188, 356) the line over the cone passes 161.4 to 163.4 over the effects' place at the game's levels (162.7 to 163.4 at level 0 alone), so more of the glow is hidden than from the start. openparkan's frame there showed the flame's top over a flat summit and 1 yellow pixel, 19 with the whole landscape at level 1 (8 s into the mission, at 1430 × 1060), where the recording has 214.
  - By the summit's outline the place was then put some 20° further west: level 1's flanks match the recording's from 13 places at bearings of 255° to 270°, south and a little west of the crater, where (1188, 356) lies on a corner that stands level 1's apex 1° off the crater. The line over the crater passes 0.9 to 4.3 m over the effects at level 1 from those places and 0.9 to 5.5 m at level 0. openparkan's frame from 425 m on the bearing of 265°, at (1022.85, 321.24), showed the pointed summit with the glow standing on it.
  - That arc was then searched (2026-12-20): 22 frames at 280 s, 1430 × 1080, from 17 places on bearings 250° to 275°, 350 to 475 m out. With the sight as the mission's start leaves it, pitched up, the crater stood 2 to 8° under the sight's middle in all 12 frames from 350 and 425 m, where the recording's stands 239 px over it with the plain's horizon through the sight, so its hero had levelled it. The crater is 14 to 16° up from 425 and 475 m, and every place there but the western end (250° at 425 and 475 m, 255° at 475 m) stands on the plain at 33 to 37 m, as the recording's does. With `--sight-level`, from 425 and 475 m on 255° to 275°, nine frames showed the volcano as the recording does (the tenth looks into a building), each apex pointed, with 2 to 32 yellow pixels about it and 2100 to 5700 of green over 60 in the 60-px square. The recording has 209 to 296 there over 4:19.0 to 4:19.4, 19 to 20 px across, and 37 700 to 47 000. Side by side, 265° and 425 m against 4:19.2, the engine's glow is a small blob mostly behind the apex and the recording's a bright core 20 px across on a broader top. No place on the arc gave a tenth of the recording's yellow.

  **Now:** 2026-12-20: the arc was about the wrong volcano. The recording's own satellite map and radar put the hero at (1110.5, 366.8) at 4:19.0 and (1049.8, 428.2) at 4:25.0, looking at the second one, and from there openparkan's glow is as bright as the recording's ([11-effects](evidence/beams.md#the-recording-looks-at-the-other-volcano)).

- **Was:** a lit vertex takes the scene colour added to its lights' sum.

  **Now:** 2026-10-01: the larger of the two, channel by channel
  ([evidence](evidence/lights.md#what-the-lighter-gives-a-vertex)).

- **Was:** the disc's second test on the range is "no vertex within range".

  **Now:** 2026-10-01: the light standing past the range outside any of the triangle's three edges'
  side planes ([evidence](evidence/lights.md#emulatepointlights)).

- **Was:** the disc's alpha is min(0.25 × length, 2), the length being the light's colour's.

  **Now:** 2026-10-01: the length is held at 2 before the quarter is taken, so the alpha is at most 0.5
  ([evidence](evidence/lights.md#emulatepointlights)).

- **Was:** openparkan gave a frame the 64 lights whose reach came nearest the eye, and the small cup
  plants of *Interception* were dark until the camera was near.

  **Now:** 2026-12-23: every light but one whose whole reach lies past the fog's end, as the game
  drops none ([evidence](evidence/lights.md#which-lights-reach-what)).

- **Was:** openparkan laid a light's disc on level 0's faces everywhere, so that from C04 M01's landing
  site the geyser's light hung over the crest in two pale sheets.

  **Now:** 2026-12-23: on the faces of the level each square is drawn at, since the call is the cell
  draw's own ([evidence](evidence/lights.md#what-switches-the-disc-on)).

- **Was:** a control-point frame was taken not to carry the scale its object is placed at, so the C03 M01 volcano's
  smoke, placed at 3, had a sphere of 250 m and kept every puff to 2157 m.

  **Now:** 2026-12-24: the frame carries the scale, the sphere is 751 m and the smoke is whole to 6475 m
  ([How far that is](evidence/particles.md#how-far-that-is)).

- **Q:** Whose materials a unit's list 0 is, which a nameless lump of debris wears; it was inferred to be the first part
  the merge loads, taken to be the chassis.

  **A:** closed 2026-12-18, read: the agent's own model's wear, the root part's, a robot's chassis. Every other part's is
  appended after it
  ([A block with no name wears its owner's own materials](evidence/particles.md#a-block-with-no-name-wears-its-owners-own-materials)).

- **Q:** Whether a reflection's draw reaches the effect managers, and cuts their levels from its own 256 pixels.

  **A:** closed 2026-12-17, read: it does both, the landscape's, the atmosphere's and a building's or a tree's, at 197
  pixels to the radian through the hero's field of 1.3 ([The size in pixels](evidence/particles.md#the-size-in-pixels)).

- **Was:** ten upright particles of 48 in C03 M03's briefing are a share of 0.21, so the game was inferred to draw far
  more often than the recording's 60 a second.

  **Now:** 2026-12-27: it drew about 60 a second, on a clock that went by 8 ms. The share had been reckoned on a clock that
  tells every millisecond ([The recording](evidence/particles.md#the-recording)).

- **Was:** openparkan sent up all 34 of the construction ray's clouds in an unbroken column; then, updating a stream on
  every whole millisecond, ten.

  **Now:** it updates a stream once a tick, in a briefing too since 2026-12-27, and sends up five or six, as two recordings
  show ([The construction ray's clouds](evidence/particles.md#the-construction-rays-clouds-go-up-one-at-a-time)).

- **Was:** the first word of an `.exp` was taken for a count of the names after it, and the names past
  that count for stale ones.

  **Now:** 2026-09-13: it is a kind of hit, and matches the number of names on only 26 of the 144. The names
  past it are the slots for what surface was struck
  ([`.exp`](evidence/running.md#exp--what-an-explosion-sets-off)).

- **Was:** the first table of emitter lengths had type 4 at 200 bytes, and walked 922 of the 923 effects.

  **Now:** 2026-09-08: type 4 is 204 bytes long, and the table walks all 923
  ([`FXID`](evidence/running.md#fxid--one-effect)).

- **Was:** the map of the floats the engine loads left out type 4's `+32` and `+36`, which are read through a
  second pointer to the block, and type 1's `+8`, `+12` and `+120`, in an update the first sweep had not
  decoded.

  **Now:** 2026-09-13 and 2026-09-14: they are in it, `+120` as the light's range jitter
  ([Which floats are live](evidence/running.md#which-floats-are-live)).

- **Was:** the ordered pairs of triples in a block were taken for ranges a value is drawn from at random, and
  type 10's `+80..+88` and `+128..+136`, the same on 154 of 160 blocks, for the strongest of them.

  **Now:** 2026-09-18: a pair is the two ends a value runs between, and what is random is a triple of its own,
  the jitter. Those two of type 10 are no pair: they are the exponents of its position and its size
  ([The motif](evidence/running.md#the-motif-is-a-component-wise-low-high-triple),
  [particles](evidence/particles.md#a-channel-is-a-low-high-jitter-exponent-run)).

- **Was:** every effect was updated every 100 ms, or within 50 ms of a command.

  **Now:** 2026-10-03: that is the pace of the ones not being drawn, and the command is the draw. One that is
  being drawn updates on every pass
  ([Who hands a manager its time](evidence/running.md#who-hands-a-manager-its-time)).

- **Was:** that a building hands the frame's message on to its effects was inferred, and not followed.

  **Now:** 2026-12-20: it is read, `Terrain.dll:0x10057b30`: every message goes on to the building's agent
  unchanged ([Who hands a manager its time](evidence/running.md#who-hands-a-manager-its-time)).

- **Was:** openparkan played an explosion's slot 0, along the round's flight, for a round a blast took: the
  hero's missile taken by another's 7 m played `exp_Hst_mis`.

  **Now:** 2026-12-23: it plays slot 11, on end, and that missile `exp_Hsh_mis`
  ([What an explosion plays](evidence/running.md#what-an-explosion-plays)).

- **Was:** nothing was found to call the setter of a sound listener's parameters.

  **Now:** 2026-10-03: the drawing of a frame does, once, and it only makes the camera's listener the current
  one ([How a sound is heard](evidence/sounds.md#how-a-sound-is-heard)).

- **Was:** the hero's breath was taken to be measured silent in Mission 01's recording, because it could be
  found there when it was mixed in as loud as a voice.

  **Now:** 2026-12-18: an effect's sound reaches that recording 6.6 dB quieter than a voice, and mixed in at
  that level the breath cannot be found either, so the recording does not say
  ([The hero's breath](evidence/sounds.md#the-heros-breath)).

- **Was:** the scale an object is placed at multiplies the positions of its effect's three control points alone, and not their directions.

  **Now:** 2026-12-24: the point's routine multiplies all six numbers, so the frame of a plant placed at 3 has axes three times its points' (`Control.dll:0x1001b4fa`–`0x1001b555`) ([11-effects](evidence/sprites.md#a-sprite-is-drawn-through-its-frame)).

- **Was:** the first of the camera's five points is the eye, *inferred* from its going first and being asked alone; what the other four are, and how far off, is not read.

  **Now:** 2026-12-18: the first is the eye, *read*, and the others are the corners of the far rectangle, 700 off ([11-effects](evidence/sprites.md#the-five-points-the-cells-are-taken-from)).

- **Was:** the Main Teleport's two red lamps go out in C02 M04's briefing, 16:16.5–16:22.5 of "Part 4", because the last bits of a float say its own arch hides them.

  **Now:** 2026-12-13: it is day by then, and a lamp burns by night ([11-effects](evidence/sprites.md#a-lamp-burns-by-night)).

- **Was:** the hero's breath, mixed into Mission 01's recording as loud as a voice, is found at every one of its starts.

  **Now:** 2026-12-30: at a voice's gain of 0.257 it is found at 3 to 12 of 22, by the six plain correlations tried. Every
  start shows only from 0.45, and the scores first given for them, 0.08 to 0.15, are those of a gain of about 0.5
  ([The hero's breath](evidence/sounds.md#the-heros-breath)).

- **Was:** an explosion's radius is 2 on every record ending in `_l`, 3 on every `_m` and 4 on every `_b`.

  **Now:** 2026-12-30: on six of the 144, `explode_frt_*` and `explode_rbr_*`, and on no other
  ([`.exp`](evidence/running.md#exp--what-an-explosion-sets-off)).

- **Was:** one call in the install outside `Terrain.dll` draws an effect manager, the mesh's draw.

  **Now:** 2026-12-30: two do, both in `AniMesh.dll` and both in the list of 57 the search gives; the draw of one part ends
  in the other ([Which draw reaches a unit's own manager](evidence/sprites.md#which-draw-reaches-a-units-own-manager)).

- **Was:** of the 31 bolts 26 keep their width and 5 halve it.

  **Now:** 2026-12-30: 4 halve it and one, a taser's, goes from 1.5 to 0.5
  ([Bolts](evidence/beams.md#bolts)).
