# Open questions still to research

Compiled on 2026-09-14 against `a5e0188` from every doc's *Not established*,
*Not resolved* and *What is not read here* section, [TODO.md](TODO.md),
[docs/06-open-questions.md](docs/06-open-questions.md) and the unknowns in
[engine/README.md](engine/README.md#stand-ins). Each doc stays the source of
truth; this is the queue.

**[M1]–[M5]** marks a question the engine currently answers with a stand-in,
by milestone. Those come first. Left out: behaviour already read and waiting
only on the engine (the README's *Read since the stand-in was written*), what
nothing in the game's files can answer (its *Settled*), and engineering such as
terrain culling or drawing the sky's textures. **Every row of the README's first
table has a line here**, set against this file row by row on 2026-12-13
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#not-looked-at-at-all)).

A line stays here until it is researched enough to close. A closed line moves to
[COMPLETED-QUESTIONS.md](COMPLETED-QUESTIONS.md) with its answer, under the same
section, and the record of the rounds that closed lines goes there too; a
remainder a closed line names stays here as a line of its own.

## Sky and rendering

[10-sky](docs/10-sky.md#not-resolved), [02-texm](docs/02-texm.md),
[07-objects](docs/07-objects.md), [06](docs/06-open-questions.md)

- [ ] **[M9] Camouflage's remainders**: what keeps the deflector's box (`Defl_m1o1`, node
  `NH_DEFL1`) out of the ground's material, dark and flat in training mission 1 at 218.8 s, (19, 18,
  8) with a luminance spread of 1.9 over 26 × 40 px, where the engine dresses it in the ground's
  texture as the read has every batch; it carries the mesh flag `0x10` the radar's node does, and the
  radar's piece above it takes the ground's texture in both, the recording's (109, 105, 44). Which of
  the shield's power test (`Control.dll:0x10026510`) and the generic setter for a state below `0x1000`
  (`0x10021f30`) puts camouflage out in Part 1's shaft at 13:35.0–13:35.5, the battery three quarters
  full; and a camouflaged machine seen from outside on a floor or a bridge, or an enemy in the
  ground's texture, neither found in a frame. *Narrowed 2026-12-20* by the twenty-ninth round, which
  set the engine's camouflaged hero against the recording at last: `--headless` with `--screenshot`
  had written no picture, so three rounds had looked at an old cockpit's, and the outer camera looks
  along the hero's look, 24.4° up, until `--sight-level`. The white streak on the back is an effect's
  sprite at the box's edge, which the engine draws there too, camouflage on and off. Narrowed three
  times 2026-12-18 ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds),
  [07-objects](docs/07-objects.md#what-a-camouflaged-machine-wears--read-and-seen)).
- [ ] **[M10] The lake's red under `REFLECTION`**: what keeps the recording's red at about 0.9 of the
  sky's where the read keeps about 0.7, green and blue agreeing — Mission 01's lake read as (123–134,
  228–255, 255) against the recording's (157, 242, 252) and (156, 248, 253), computed for the
  cockpit's opening at 150 s on the sky's clock, its fog (173, 167, 215) against the recording's
  horizon of (174, 167, 215) as the control (narrowed 2026-12-18). *Narrowed 2026-12-20* by the
  twenty-ninth round, **negatively**: nothing in the read moves red alone. The doubling's red is
  `WATER_M`'s diffuse, 99 of 255 on all ten entries, under the main light, every entry with a
  specular of (0, 0, 0), power 0 and no ambient or emissive (`Material.lib`); `WATER0`–`WATER9.0` are
  grey, (181–182, 180–181, 183), and the `DESTCOLOR`/`SRCCOLOR` blend takes no alpha; the
  microtexture's fog runs to 127 grey and pulls all three together, a fog that lifts red to 0.9
  bringing green from 1.45 to about 0.94; and the mirror under `REFLECTION` is the dome, the sun and
  the moon without the fog quad, the sky already in the sum. What makes the difference lies outside
  the read. The engine draws this install's `REFLECTION_SHIFTED`
  ([03-terrain](docs/03-terrain.md#not-established)).
- [ ] [M10] Whether a lamp whose reflection falls on the water goes unlit in the scene, *derived*:
  under the install's `REFLECTION_SHIFTED` the mirror's in-view answer stands for the rest of the
  manager's tick, so a `0x400` beacon the mirrored eye cannot see is lost from the scene as well. The
  engine does as read, asking the mirrored eye for every instance the mirror draws
  (`Play::sprites_after_mirror`) and mirroring only after a frame that met a liquid's face
  (`Sight::meets_liquid`), both 2026-12-18. No recording separates it: training mission 1's opening
  shot lacks the two small red lights the mirrored eye cannot see, but the engine's frame coded at
  the recording's rate loses them too. *Not advanced 2026-12-20* by the twenty-ninth round: none of
  the seven `.mkv` recordings runs at a better rate, all 960 × 720 at 30 frames a second and 0.67 to
  1.58 Mbit/s, the fastest, *Tricky Tellus* mission 2 on map 11 with its water, a quarter above
  training mission 1's 1.25 ([03-terrain](docs/03-terrain.md#when-it-draws--read),
  [COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)).
- [ ] [M1] **How the game rounds at a square's edge** when a building's patch asks of a square whose
  closed box a laid face only touches. Left 2026-12-20 when which squares the patch lists closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): of the 761 squares the 167
  placed buildings list, 247 are reached only within a millimetre of an edge, where single-float
  rounding of a corner on the cell line decides, 3,208 of 9,602 such pairs of a face and a square
  coming out in. That the processor runs in single precision there is *inferred* from DirectDraw's
  `DDSCL_FPUSETUP` (`Ngi32.dll:0x10006676`); rounding the centre once instead moves 84 of the 761; and
  47 squares hang on faces no corner decides, which the export settles by its edges and the box's
  diagonal in floats (`0x10001300`), not followed; the engine settles them exactly
  ([03-terrain](docs/03-terrain.md#which-squares-a-buildings-patch-lists--read-and-measured)).

## Effects and sound

[11-effects](docs/11-effects.md#not-resolved)

- [ ] **Where Part 5's recording stood over C03 M01's volcano, and its glow's brightness there.** The
  summit the recording shows pointed is the map's level 1, which the engine draws square by square as
  the game does (`terrain::Levels`), the recording's flanks matching it from about bearings 255–270°
  (narrowed three times 2026-12-18, [COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)).
  *Narrowed 2026-12-20* by the twenty-ninth round: from 17 places on bearings 250–275°, 350 to 475 m
  out, 22 frames at 280 s, no place on that arc gives the recording's glow. With the sight pitched up
  as the mission starts it the crater sits 2 to 8° under the middle of the view, where the recording's
  horizon at 4:19 runs through the sight, its player having levelled it; levelled, nine frames show
  the pointed summit as the recording does, but 2 to 32 yellow pixels (red over 200, green over 120)
  against the recording's 209 to 296 over 4:19.0–4:19.4, measured alike. Where the recording stood,
  and what makes its glow ten times the engine's, are not established
  ([11-effects](docs/11-effects.md#bolts-streams-and-fades--read-and-measured)).

## Motion, ground and controls

[24-motion](docs/24-motion.md#not-established), [13-control](docs/13-control.md#not-established),
[14-controls](docs/14-controls.md), [28-chassis](docs/28-chassis.md#not-established)

- [ ] [M8] **Which legs of a walk the local path runs on**, now that its walk about a contour is read
  and in the engine. *Narrowed a fifth time 2026-12-20* by the twenty-ninth round
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)): the generator
  (`Behavior.dll:0x10038e00`) counts a contour hit only where the line crosses it twice or more
  (`0x1003921f`, `0x100393cd`), the outline first and an obstacle only where its first crossing is
  strictly nearer; it picks the way round by a winding sum whose third term, from the last crossing to
  the first corner (`0x100227c4`–`0x100228c0`), the last round missed, and walks the corners until the
  start no longer sees the next edge from the contour's side (`0x10039652`–`0x10039716`,
  `0x10039976`–`0x10039a44`); a corner that falls outside the outline or in an obstacle is not logged
  and left but queues the first crossing, the corners between and the last, and the walk starts again
  1 mm past it (`0x10039a49`–`0x1003a0ea`), the 100th pass taking back what it queued (`0x1003a3bd`).
  `ArealMap.dll`'s `rand()` is never seeded, its state at `0x1003ffcc` having only the routine's two
  references, where `Terrain.dll`'s and `iron3d.dll`'s have a third, their `srand`, *the control*;
  and the map's load draws a centre for the 1029 of 34,662 areals whose record's lies outside them
  (`0x1001e30a`–`0x1001e44b`). The engine runs the generator (`local.rs`). What is left: the game
  runs it only where the areal map finds the leg's start in the areal the place carries
  (`0x10038edc`), and what the global path queues about the edge two areals share is read in part, a
  step out of a sub-areal queueing a point either side of it (`0x10037dea`–`0x100381d5`) and a step
  between whole areals running a second crossing search past its waypoint (`0x10036f6f` on); a
  crossing at the line's own ends, which the engine does not count; and the pieces of a broken areal,
  still the triangles that hang together
  ([24-motion](docs/24-motion.md#the-local-path--read)).
- [ ] **[M15] Whether a control pod's glass canopy keeps out a medium or large unit driven into
  it.** All 234 `B_COMP_3G` faces are upright walls facing out of their ring, a pod's waiting canopy
  5.48 to 5.80 m over its pad and lowered only round an object already in its zone
  (`Terrain.dll:0x100577df`); the 27 tiny and small ground models the missions place stand 2.56 to
  4.07 m, under every canopy, and 27 of 34 medium and all 31 large stand over it; no recording on hand
  drives one into a pod (narrowed 2026-12-15 and twice 2026-12-18,
  [COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls)). *Narrowed 2026-12-20* by
  the twenty-ninth round, *derived* from the read: a face pushes a sphere whose centre lies under its
  lower edge from that edge's nearest point (`AniMesh.dll:0x1000e900`, `0x1000eb70`), out by
  (r − D) h ÷ D and down by (r − D) s ÷ D, so the outward share falls to nothing as the centre comes
  under the face, and a mover is held only while that share outweighs its step — with r 2.5 and the
  centre 2 m under the edge, about 0.13 m. What the ground does with the push down is not followed.
  The red in Part 4 does not leave the cockpit at 21:47.5, as was said: it stays across the foot of the
  view as the hero turns to another wall and goes as he walks off the pad through it; what it is is not
  established
  ([24-motion](docs/24-motion.md#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in)).
- [ ] **What holds Mission 03's transport 26 m short of the storage's exit, and the round's other
  3.2 s.** The map read ten frames a second has the third crossing stand from 387.6 to 389.6 s at
  (681.9, 867.6), on a whole areal, 597, beside the storage's broken 67, nothing within 50 m
  (narrowed twice 2026-12-18, [COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)). *Narrowed
  2026-12-20* by the twenty-ninth round, and **the last round's inference corrected**: the contour's
  walk does not hold it. The way in runs from a waypoint on areal 76's edge, (683.9, 859.3) or (688.9,
  857.1), 8 m from the stand, to the exit's approach at (663.1, 853.5), and that leg clears the ring, so
  the generator queues nothing on it; with the walk in, 24 walks to the storage over 8 draws stand
  nowhere between 4 and 40 m of the exit, and the round is 87.8 s against the recording's 91.0, 401.3 m
  to the mine in 24.5 s and 400.2 m back in 22.7 s. What is left is the global path's: what it queues
  about a step into a broken areal (`Behavior.dll:0x10036f6f` on, `0x10037dea`–`0x100381d5`), and
  whether the game runs the local path on that leg at all, the M8 line above
  ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)).
- [ ] [M8] **What a walker routed through a building waits for at a door whose node is gone.** Raised
  2026-12-20 when a building's nodes of 0 hit points were read to go with their parents
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): the game's item update
  does nothing while the door's node's life fraction reads 0 (`Control.dll:0x10020900`,
  `0x10021820`), so the door stays as it stood, its node hidden; whether the hall way's link still
  waits on it is not read. The engine steps a door whatever its node's life, a building's other items
  stopping with theirs ([26-damage](docs/26-damage.md#not-established)).

## Turrets, weapons and camera

[29-weapons](docs/29-weapons.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[28-chassis](docs/28-chassis.md#not-established), [25-sensors](docs/25-sensors.md#not-established)

- [ ] **Which round killed the hero in C02 M04's valley Light Tower**, a rocket or a laser through
  the door. *Narrowed a third time 2026-12-18*
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): no building's gun did.
  The valley tower's own two flamers (`bf_f_01`, 790 in a 6 m blast to 250 m), the only blast in
  reach wider than 3.5 m, hang under its turret's socket, lost at 1290.75 s, and each child of a
  destroyed node is handed a hit of minus its life (`Control.dll:0x100111df`–`0x100111ed`), a
  building's part never knocked off (`0x100102a0`), so both were dead 22.75 s before; the plateau
  tower's cannons stand 1,018 m off against a reach of 500, and the Small Bunker's flamers 539 m off
  against 250. One hit is enough at any life: `hero24` has 17 vital nodes (9 of `R_H_02`'s 10, 8 of
  `o_tur_ha_02`'s 36) of 200 to 380 of its about 7,350, and ending one kills the hero with its arcs
  near 95 % and its figure never drawn hurt, as the panel shows. At 20 frames a second over
  1312.0–1313.6 s nothing crosses the pod room before the white rises from the foot of the view at
  1313.1 s ([26-damage](docs/26-damage.md#what-a-blast-reaches--read)).
  *Not advanced 2026-12-20* by the twenty-ninth round, but for one thing: the valley tower stood at
  91.7 % with its hull whole, so under the read that a building's interior goes with its hull its pod
  room stood, as the recording shows, and that rule does not explain the death.

## AI, scripts, packages and economy

[15-behaviour](docs/15-behaviour.md#what-is-not-read-here), [31-packages](docs/31-packages.md#not-established),
[23-economy](docs/23-economy.md#not-established), [32-builder](docs/32-builder.md#not-established)

Nothing open since 2026-12-20, when the twenty-ninth round closed the last two lines
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#ai-scripts-packages-and-economy)).

## Mission progression

[34-progression](docs/34-progression.md#not-established)

Nothing open since 2026-12-18, when the twenty-seventh round closed the last two lines
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-progression)).

## Files and formats

[17-saves](docs/17-saves.md#not-established), [16-research](docs/16-research.md#what-is-not-read-here),
[19-descriptions](docs/19-descriptions.md#what-is-not-read-here), [18-vocabulary](docs/18-vocabulary.md),
[21-briefing](docs/21-briefing.md#not-established), [06](docs/06-open-questions.md), [22-settings](docs/22-settings.md),
[12-rsli](docs/12-rsli.md#not-resolved)

- [ ] [M12] **What the fields of a save's chunks left unnamed hold**: a behaviour's 320-byte order
  record and 16-byte resource record, its logic data's first, second and last words, the item
  manager's word in a control chunk's tail, and a component head's `+0x50` and `+0x4c`. *Narrowed
  2026-12-20* by the twenty-ninth round, which walked every chunk to its last byte
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#files-and-formats)): a model object's control chunk
  (`Control.dll:0x10017750`) is 119 bytes of state, an 8-byte step of (index, life) for every node
  whose life is not its maximum, then −1, each component last first as its index and what its slot 14
  writes, then −1, and a 16-byte tail ending on the owner word `+0x550` and the sign `+0x554` — 184 of
  184 read to the last byte on the six saves, 1,622 components walked, 45 of 45 steps a node below its
  table's maximum, the 36 rounds whose node 0 is down all holding `0xfffe` and the 37 pieces of scenery
  `0xffff`; the wizard's (`Wizard.dll:0x100020e0`) are an empty chunk and the 36 bytes at `+0x1f8`,
  100 of 100; and the behaviour's four (`Behavior.dll:0x100094d0`) are its logic data, 20 bytes with
  the logical id and the Type, which all 58 placed by the mission carry from their placement, its
  orders, 320 bytes each and 0 to 2 an object, its resource data, one 16-byte record, and its name,
  on 98 of 100, a bridge's two halves without. `openparkan/save.py` decodes all three and `verify`
  checks them ([17-saves](docs/17-saves.md#not-established)).

## C03 Mission 02, *The Convoy*

[playthrough-feedback](playthrough-feedback/feedback.md), [14-controls](docs/14-controls.md),
[29-weapons](docs/29-weapons.md), [31-packages](docs/31-packages.md), [26-damage](docs/26-damage.md),
[11-effects](docs/11-effects.md), [32-builder](docs/32-builder.md)

What was left on 2026-10-01 of the list made by setting the mission against "Let's Play - Parkan:
Iron Strategy, Part 6" (-yNnsqudMzw) and its bonus "Part 6.5" (9SBZOCWv_vE). Lines of that list
already queued in their own areas: Enemy 1's builds, narrowed 2026-10-10 to the `AI_*` designs
the recorded game seems to lack, and function 41 (*AI, scripts, packages and economy*); a save's own bytes (*Mission 03*); C03 M01's lava, the lit colour's remainders with the
Outpost's lavender face, and a captured building's emblem (*Sky and rendering*); the Large
Factory's masts (*Effects and sound*).

**Seen in the recordings and not yet set against the engine**

- [ ] **The second raid's warning in Part 6.5: whether unit 14 was dead or only held.** *Narrowed
  2026-12-18* by the twenty-fifth round: it was due and not said. Part 6.5 says I01 at 13:19, saves at
  13:36 and loads at 13:39; the second timer passes 72 takts later, at 7.3 to 7.65 s a takt between
  22:08 and 22:33, and the message box, read every second, is empty from 20:52 to 23:21, the bunker
  standing. The second raid tests each of its three orders `== 1`, and function 15 answers 5 where no
  object answers the id (`ai.dll:0x10008376`), so it says nothing for a unit 14 that is gone, or that
  lives and is refused for want of its leave to be ordered; the first raid tests `!= 0` and warns for a
  raider already lost, as the engine now pins. Unit 14's post, (896.9, 128.5), is 320 m from Enemy 2's
  Large Factory, the player's on the satellite map at 21:50 and not at 19:55: inside the 500 m within
  which an idle unit takes up a hostile. No frame names an LWW-3
  ([34-progression](docs/34-progression.md#the-convoys-two-raids--read-and-measured)).
  *Narrowed 2026-12-18* by the twenty-eighth round, on the engine: function 15 answers 1 for an
  order taken, 0 refused and 5 for no such object (`ai.dll:0x100086d4`–`0x100086f0`), and `AddOrder`
  (`Behavior.dll:0x10004a90`) refuses only on its float test, a missing leave flag `0x800` (a live
  top speed under 0.5 m/s) or what `MakeNewOrder` refuses, so for unit 14 only a drive brought under
  0.5 m/s. On easy with the hero idle and the bunker kept standing, as Part 6.5 shows it, the
  engine's unit 14 lives at 1,198 s, its live top speed never under 11.14 m/s, takes its order and
  I02 plays; left wholly alone the first raid destroys the bunker, Enemy 2 takes the factory, and the
  second raid is silent a third way, none of its three `fn71` finding a target. So the recording's
  silence needs unit 14 lost or crippled, which is not seen. *Not advanced 2026-12-20* by the
  twenty-ninth round, which took one frame of Part 6.5's satellite map at about 21:50 and drew nothing
  from it.
- [ ] **The sparkles about a gun and what it hits at 48:05: an engine frame of the plasma streams'
  stars beside the recording's.** *Narrowed 2026-12-20* by the twenty-ninth round, and **the earlier
  rounds' attribution corrected**: the stars are not `splash5`'s, which the game never draws. No file
  in the install but `effects.rlb` names the six effects that wear it, nor `exp_m_pls_b`, and no module
  builds such a name, where the same search finds `exp_b_bul`, `gunf_builder` and `hero_prifle` where
  they are named, *the control*. The recording's stars have six thin rays, as `EFFECT4.0`'s cells 7 to
  9 do, which the `NE_Plzm02_*` streams wear — the plasma guns' muzzles and bolts, and 36 hits on
  class-10 surfaces — and `RAILGUN_HIT`; that they are a plasma cannon's is *inferred*. The crash the
  last round met rendering `splash5` alone was its probe's, a running `exp_b_be` swapped for a
  one-emitter effect, and the engine now passes over a stream, burst or sound whose emitter is gone;
  `splash5` alone draws a soft pink burst. No engine frame of the plasma stars was set beside the
  recording's ([10-sky](docs/10-sky.md#snow--read-and-seen)).
- [ ] **The effect light on the ground**: the recording's orange pool about a warbot as it is hit
  (Part 6, 11:14), seen from a moving flyer's cockpit, its round and place not made out (*not
  advanced* 2026-12-18, twice). *Narrowed 2026-12-20* by the twenty-ninth round, rendered:
  `exp_b_st_mis`, what `fm_h_01.exp` plays on stone, radius 15 and reach 67.5 m, started 60 m ahead on
  C03 M02's night, adds (+56, +45, +23) to the ground and the hill at 100 ms, (+25, +20, +12) at 300 ms
  and (+7, +12, +4) at 600 ms, an orange pool, the ground past its reach and the sky taking nothing.
  All 147,705 frames of Part 6.5, read at 96 × 54, give no clearer light: their strongest orange
  flashes, 19:39.8–19:40.6 and 29:06, turn the sky yellow too, so they are sprites before the eye,
  *inferred*. Not set against a recording's pool from the same place
  ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).

## Not looked at at all

- [ ] The network protocol.
