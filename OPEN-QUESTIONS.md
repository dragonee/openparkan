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

- [ ] **[M9] Camouflage's remainders**, narrowed 2026-12-18
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): what draws the dark patch with a
  white highlight on the hero's back in every camouflaged frame of the recordings, which is none of
  the 37 see-through batches (they are the canopy's glass and the Eye), where on the back stand the
  radar's `NH_RADR1` (batch 28) and the deflector's `NH_DEFL1` (batch 26), neither flagged; which of
  the shield's own power test (`Control.dll:0x10026510`) and the generic component setter for a state
  below `0x1000` (`0x10021f30`) puts camouflage out in the bunker's shaft in Part 1, at 13:35.0–13:35.5
  as the hero rises into the pod room, the pod and the capture 15 s later ruled out; and a
  camouflaged machine seen from outside on a floor or a bridge, or an enemy in the ground's texture,
  neither found in a frame. The engine's camouflaged hero was not set against the patch:
  `--tap 2:SCAN_H` turns camouflage on headless, as the pod room's panel figure was drawn
  ([07-objects](docs/07-objects.md#what-a-camouflaged-machine-wears--read-and-seen)).
  *Not advanced 2026-12-18* by the twenty-sixth round: training mission 1 at 218.6–220.3 s shows
  the patch a dark grey, glossy panel with a white streak on the upper torso beside the launcher's
  tube; the shield's two ways were listed again and neither chosen, the set-state slot 3
  (`Control.dll:0x10026570`) handing a state without a `0xf000` bit to `0x10021f30` and the power
  test being slot 6 (`0x10026510`) of the table at `0x1003ca20`; the headless `--outer` frames never
  left the cockpit, so the engine's camouflaged hero is still not set against the patch.
  *Narrowed 2026-12-18* by the twenty-seventh round, by one measurement: in Part 1's shaft, at
  13:30.5–13:39.5, the battery's arc stands at 752 to 754 px of its 703–910, about three quarters
  full as the lamp goes out, so the store is not run down there, and the power test would need the
  power tick's grant to fall for another reason, not followed. The patch was not advanced:
  `--tap 2:SCAN_H --outer 1` off screen still drew the cockpit.
- [ ] **[M10] The lake's red under `REFLECTION`.** *Narrowed 2026-12-18* by the twenty-sixth round,
  computed for the recording's moment: the sky's clock at 150 s with the briefing counted, the
  cockpit opening at 99.3 s, its fog (173, 167, 215) against the recording's horizon of (174, 167,
  215) as the control. The main light is then (1.831, 1.695, 1.587), 41.8° off the vertical, over a
  floor of 0.157, and `WATER_M`'s lit colour on the level sheet comes to (0.530, 1, 1), all ten
  `WATER*` sharing its mean; so the read gives Mission 01's lake (123–134, 228–255, 255) against the
  recording's (157, 242, 252) and (156, 248, 253). Green and blue agree. Red falls short, the read
  keeping about 0.7 of the sky's where the recording keeps about 0.9; what makes the difference is
  not established. The engine draws this install's `REFLECTION_SHIFTED`, and no switch draws the
  other mode ([03-terrain](docs/03-terrain.md#not-established)).
- [ ] [M10] Whether a lamp whose reflection falls on the water goes unlit in the scene, *derived*.
  Left 2026-12-18, when what the mirror's in-view answer does to the scene's draw was read
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)): the answer stands for the rest
  of the manager's tick, and the mirror answers for the instances in its own frustum, so under the
  install's `REFLECTION_SHIFTED` a `0x400` beacon the mirrored eye cannot see is lost from the scene
  as well. *Narrowed 2026-12-18* by the twenty-seventh round: the engine now asks the mirrored eye
  for every instance the mirror draws (`Play::sprites_after_mirror`), its 256 pixels drawing a sign
  light only within 34 m of that eye; over 2501 eyes about Mission 01's bridges that changes 560
  answers, every one the four red sign lights on the pylons, 27 lost and 533 gained. Set against
  training mission 1's opening shot, which ran `REFLECTION`: the two small red lights the mirrored
  eye cannot see are absent, +0 to +2 in red where the engine asking from the eye drew +17 and +18,
  and the green ones both eyes see present, +40 to +66, *the control*; but the engine's frame coded
  by `x264` at a CRF of 28 loses the red lights too, and the recording runs at 1.25 Mbit/s, so it
  does not separate the two
  ([03-terrain](docs/03-terrain.md#a-sprite-that-goes-without-the-depth-test--read-and-measured)).
  *Narrowed again 2026-12-18* by the twenty-eighth round: the mirror's gate is read and in the
  engine. The scene camera's cell draw sets `+0x1671` for a water face (`0x20000`) in a cell it
  sees, at the level it draws there, a cell not wholly inside the six planes asking the face's
  triangle of `Ngi32.dll:0x10018c50` too (`Terrain.dll:0x100441c2`–`0x10044230`,
  `0x1004445e`–`0x10044488`), and the frame's end moves it to `+0x1670` (`0x10046b40`), which the
  next frame's mirror asks; on Mission 01, 1106 of 2328 land views (291 places, 8 headings) meet no
  liquid. The engine, which mirrored in every frame, now mirrors only after a frame that met one
  (`Sight::meets_liquid`), and asks its lamps from the scene's eye in the others. Whether a lamp the
  mirrored eye cannot see goes unlit stays *derived*: no recording on hand separates it
  ([03-terrain](docs/03-terrain.md#when-it-draws--read)).
- [ ] [M1] **Which squares a building's patch lists**, each of which the landscape's draw keeps at
  level 0 at any distance. Raised 2026-12-18 when the engine came to draw each square at the game's
  level ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)): the patch clips a square's faces
  by the building's outer contour through `Ngi32.dll`'s export 203 (`Terrain.dll:0x1001ed45`) and
  lists the building on a square once a clip answers (`0x1001edae`); the clip is not read, and the
  engine keeps at level 0 every square holding a level-0 face the outer contour meets
  ([11-effects](docs/11-effects.md#bolts-streams-and-fades--read-and-measured),
  [03-terrain](docs/03-terrain.md#the-map-is-stored-twice-at-two-levels-of-detail)).

## Effects and sound

[11-effects](docs/11-effects.md#not-resolved)

- [ ] [M4] A type-10 lump's remainders: **whose lights light it**, its owner's interior and its
  owner-only lights not followed, the engine's explosions being the world's; and the 1 → 0 block,
  which no recording shows. *Narrowed 2026-11-10, 2026-12-17 and twice 2026-12-18*
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)): its material, its lighting and its list
  are read and in the engine — every corner lit once, at its first draw, through the shade's lighter,
  by its table vertex made unit (`Effect.dll:0x10009d10` and five more initialisers); and every lump
  of a unit wearing list 0, its own model's wear, the chassis's, a merged part's wear being loaded
  into the same manager after it as list 1 and on (`World3D.dll:0x10002aa0`, `0x10003f80`;
  `AniMesh.dll:0x10003925`–`0x10003936`, `0x1000a71e`–`0x1000a726`). The twenty-eighth round read
  its two clocks. The draw rate is the machine's: a full-screen frame is flipped with `DDFLIP_WAIT`
  alone, on the display's vertical blank (`Ngi32.dll:0x10006e31`–`0x10006e38`), and a windowed one
  blitted with nothing waited for (`0x10006e1b`), so the engine's 60 a second is settled. And the
  spin and the fall's clock are stepped by the emitter's draw (`Effect.dll:0x10001300`,
  `0x10001525`), which the instance's draw reaches only inside the drawing camera's planes and below
  level 8 (`0x10007e0a`–`0x10007e7b`): a lump out of view stands still, and one the water's mirror
  draws too steps twice a frame, where the engine steps once an update, seen or not (the README's
  *Read since*) ([11-effects](docs/11-effects.md#type-10-is-a-lump-of-geometry--read-measured-and-seen)).
- [ ] **Where Part 5's recording stood over C03 M01's volcano, and its glow's brightness there.**
  Raised as *why the engine's glow is half as wide*, and *narrowed 2026-12-18* three times
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)): the twenty-sixth round measured both
  glows, the recording's a median 8.7 m wide and the engine's 4.6 m; the twenty-seventh read the
  depth test away, the game drawing both effects with it and standing them where the engine does,
  0.30 under the ground, the flank's outline hiding the glow. The twenty-eighth found what lets it
  stand: the summit the recording shows pointed is the map's **level 1**. The engine never
  flattened it, drawing the map's level-0 vertices about the crater unmoved, the highest 160.35 at
  (1063.74, 735.67), where level 1 keeps nothing above 159.22; the recording's flanks fall 0.55 and
  0.36 degrees a degree either side of the apex, and traced through the map's own faces from 136
  viewpoints, bearings 250–330° and 300–475 m out, level 0 never comes steeper than 0.42 and 0.27,
  a rounded top, while level 1 gives 0.45–0.75 and 0.28–0.45 from 13, all at bearings 255–270°, about
  20° west of where the recording was *inferred* to stand. The engine now draws each square at the
  game's level (`terrain::Levels`), and from (1022.85, 321.24) its frame shows the pointed summit with
  the glow on it. The recording's own place and the glow's brightness there are not established
  ([11-effects](docs/11-effects.md#bolts-streams-and-fades--read-and-measured)).

## Motion, ground and controls

[24-motion](docs/24-motion.md#not-established), [13-control](docs/13-control.md#not-established),
[14-controls](docs/14-controls.md), [28-chassis](docs/28-chassis.md#not-established)

- [ ] [M8] The local path's own way about a contour: the contour's walk, which the engine does not
  run, walking an areal's triangles instead. *Narrowed a fourth time 2026-12-18* by the
  twenty-eighth round: the sub-areals' shapes and centres are read and in the engine. The tracer
  (`ArealMap.dll:0x1000fe00`, `GenerateSubAreal()`) walks the sub-areal forward and the footprint
  backward between the crossings `0x1000f880` files per edge, pushing each crossing once, the
  sub-areal's corners with their neighbours and the footprint's corners with −1, and drops nothing.
  The centre (`0x100134d0`, and again at each link pass, `0x10023eaf`–`0x100240f9`) is those points'
  mean, heights from the landscape; if that falls outside the outline, the first of up to 100 points
  drawn by the module's `rand()` over the 30 m square about it that lies inside, then of 200 more over
  the 100 m square, and failing all the mean. A record's own centre lies within 0.07 m of its
  corners' mean on all 34662 areals. Over 28 missions the engine's 1589 sub-areals move: the 1041
  that are an areal left whole a median 12 m, and on 228 the mean lies outside its piece. The draws
  are a stand-in, the engine's `rand()` starting at 1 on each cutting of the map
  ([24-motion](docs/24-motion.md#which-points-a-sub-areal-keeps-and-where-its-centre-falls--read-and-measured)).
- [ ] **[M15] Whether a control pod's glass canopy keeps out a medium or large unit driven into
  it.** *Narrowed 2026-12-15 and twice 2026-12-18*
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls)): all 234 `B_COMP_3G`
  faces are upright walls facing out of their ring, open above and below, and the push-out takes them
  whole (only the hider test asks the two-sided bit, `0x1000d865`); on 15 pods the waiting canopy's
  lower edge is 5.48 to 5.80 m over the pad. The twenty-eighth round read that nothing lowers it for
  a unit outside: only the pod's own state machine switches computer 0's item on
  (`Terrain.dll:0x100577df`), in its waiting state, for an object already in its zone, every call on
  the item manager in `CBuilding`'s code checked. And it **corrected the line's premise**: the 27 tiny
  and small ground models the missions place, the only sizes the capture order sends, stand 2.56 to
  4.07 m, under every canopy; the *small wheeled warrior of 5.84 m* was the engine's figure of
  2026-10-10, and `24swele1` stands 3.56 m today. 27 of the 34 medium models and all 31 large ones
  stand over 5.48 m. No recording on hand drives one into a pod: the seven training and *Tricky
  Tellus* recordings, read once a second, 3,302 frames, have buildings taken by the hero on foot and,
  in *Unstable Equilibrium*, by the clan's small warriors, and none of those missions places a Small
  Mine (the same scan finds `smine01` on C02 M03, C03 M02, C04 M02 and Single.01); both *Convoy*
  recordings have one only from 150 m and more. What is red in Part 4 at 21:46.3–21:47.4, rising from
  the foot of the view and resting about 7° under the line of sight, stays open
  ([24-motion](docs/24-motion.md#a-pods-canopy-and-a-mover-too-tall-for-it--measured-and-a-stand-in)).
- [ ] **What holds Mission 03's transport 26 m short of the storage's exit, and the round's other
  4.5 s.** *Narrowed 2026-12-18* twice ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)):
  the map read ten frames a second has the third crossing stand from 387.6 to 389.6 s, nothing on the
  map within 50 m of it. The twenty-eighth round placed the stand at (681.9, 867.6) in the world,
  26.3 m from the exit, on a whole areal, 597, beside areal 67, which the storage's ring breaks:
  where the walk leaves the open land for the broken areals. The engine's three walks to the storage,
  played headless, pass it 1.5 to 9.1 m off at 20 to 24 m/s and turn onto their last straight 23 to
  34 m out, none standing; that the game's walk about the ring's contour holds it is *inferred*, the
  contour's walk being the local path's line above. With the sub-areals measured as read the
  engine's round is 86.5 s, against the recording's 91.0
  ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)).

## Turrets, weapons and camera

[29-weapons](docs/29-weapons.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[28-chassis](docs/28-chassis.md#not-established), [25-sensors](docs/25-sensors.md#not-established)

- [ ] [M8] **Why the engine's raider launches its first pair early.** Raised as *why it comes round
  under its turret late*, and narrowed 2026-12-18 by the twenty-sixth round, *seen*: on the bunker's
  target panel in Part 6 the game's raider tops the rise swinging across its aim, from 40–60° to
  3–6° by 824.3 s, and its pair leaves at 824.5 s within about 10° of its aim, the range falling 412
  to 384 m in 824–826 s. The twenty-eighth round **turned the question round**: played headless over
  seven draws of the walker's search, the engine's raider swings at its path's corner, (286, 797),
  from 43° to 7–9° in 0.3–0.4 s between about 418 and 413 m, within 5 m of where the recording's
  does; its first pair leaves at 417.8–419.3 m on six draws, as the swing begins, and at 434.3 m on
  the seventh, where the game's leaves at about 405 m. So the swing is not late but the launch early,
  and which of the read's waits runs longer in the game is open. A turret taken in the middle of a
  trace swinging its hull, *derived*, no recording shows, and no second raid was found
  ([29-weapons](docs/29-weapons.md#not-established),
  [30-turrets](docs/30-turrets.md#a-turret-handed-to-the-player-looks-ahead--read-and-seen)).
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
- [ ] **What a burnt-out shell's turret and running parts do while a node of 0 hit points holds
  them up**, and the engine's own nodes of 0 hit points. Left 2026-12-18 when what a pod does with a
  shell closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): the game
  never damages such a node, every change of a node's life returning before the destroyed bit when
  the clamped life equals the old (`Control.dll:0x10010f30`, `0x10010fbf`–`0x10010fca`); 221 of
  `fortif.rlb`'s 516 nodes carry 0 hit points, in 22 of its 30 tables, and none of the other
  archives' 1,399, and 58 of the 221 have nodes with hit points below them, which a node 0 shot dead
  leaves standing unless the burn empties them (*derived*). What a shell's turret and running parts
  then do is not followed. The engine's `Life::lose` destroys any node a positive hit reaches, one of
  0 hit points included, and its takt destroys every child of a destroyed node outright, so a round
  or a blast on one of the 58 takes the nodes below it there
  ([26-damage](docs/26-damage.md#not-established)).

## AI, scripts, packages and economy

[15-behaviour](docs/15-behaviour.md#what-is-not-read-here), [31-packages](docs/31-packages.md#not-established),
[23-economy](docs/23-economy.md#not-established), [32-builder](docs/32-builder.md#not-established)

- [ ] **Whether the recorded game's `UNITS\UNITS\AI\` holds the ten `AI_*` designs.** *Narrowed
  2026-10-10* out of Enemy 1's first builds on C03 M02 ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)). The read was
  walked again from the raise to the factory and stands: 44 candidates on `c3m2e.trf`, a spread
  of 6, a free draw among four large tracked, two large wheeled and one medium tracked, so
  *MTW* once in seven and *MWW* never. The 13 builds the two recordings name are 5 *MTW*,
  4 *MWW*, 3 *LWW* and 1 *LTW*. **The same ranking without the `AI_*` files** gives a first
  seven of `32_l2`, `32_l1`, `m_stopper`, `23_m2`, `m_dblhow`, `41mtrk1` and `23_m1` — every
  kind recorded and neither kind that is not, 13 draws expecting 5.6, 3.7, 1.9 and 1.9. In this
  install `AI_L1.dat` and `AI_L2.dat` are byte for byte `32_l1.dat` and `32_l2.dat`, and the
  store's loader tests no name (`ai.dll:0x10010686`–`0x10010715`), so only the files' absence
  does it; that the recording's build lacks them is *inferred*, and the install cannot answer
  it. The install gives no version evidence either, all 79 files in its `UNITS\UNITS\AI\`
  carrying one date, the copy's (2026-12-18). The engine draws as read, from this install's files
  ([15-behaviour](docs/15-behaviour.md#enm1s-builds-against-the-read--read-measured-and-not-explained)).
- [ ] **What held C04 M02's capturer at its landing corner, 66 m from the generator, for about ten
  minutes.** *Seen 2026-12-13 on the engine*, narrowed twice 2026-12-18
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#ai-scripts-packages-and-economy)): nothing in the
  read times out a walk in that does not arrive (`Behavior.dll:0x10030362`, `0x1003098b`), so a
  capturer whose way onto the pod is stood in stays landing; the stall reproduced with the hero on
  generator 14's pod went with the base radius's read. The twenty-eighth round placed the 66 m:
  generator 14's twelve landing corners stand 58.1 to 62.7 m from its centre and 52.9 to 70.1 m from
  its pod, so the flyer was held at its corner before any walk in; and from all twelve a way in is
  found for two of clan 2's SFW Warriors, of 17 to 23 places, so none is refused. The winnable script
  played on medium with every landing timed won at 1,543 s, its landings lasting 25 s, 48 s, under
  20 s and 5 s at the win: the stall was not seen again
  ([31-packages](docs/31-packages.md#each-tick-slot-7-0x10030300--read)).

## Mission progression

[34-progression](docs/34-progression.md#not-established)

Nothing open since 2026-12-18, when the twenty-seventh round closed the last two lines
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-progression)).

## Files and formats

[17-saves](docs/17-saves.md#not-established), [16-research](docs/16-research.md#what-is-not-read-here),
[19-descriptions](docs/19-descriptions.md#what-is-not-read-here), [18-vocabulary](docs/18-vocabulary.md),
[21-briefing](docs/21-briefing.md#not-established), [06](docs/06-open-questions.md), [22-settings](docs/22-settings.md),
[12-rsli](docs/12-rsli.md#not-resolved)

- [ ] [M12] A save's chunks still not read: a model object's control chunk past its first 32 bytes
  and its 8-byte step, its wizard's two chunks and its behaviour's four. *Narrowed 2026-12-18* by
  the twenty-eighth round, which closed the line's four other parts
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#files-and-formats)) and read three chunks: a
  building's extra chunk is its object state, `+0xb8` (`Terrain.dll:0x100588e8`), 1 on 39 of 40 and
  2 on one bridge's flagged half; the sky's is its place in its day cycle in milliseconds
  (`0x100704ab`), 6 of 6 under the cycle; and a research tree's three are its researched items'
  indices, every item's progress, and (0, the clan's index) (`MisLoad.dll:0x100034b0`), 20 of 20
  ([17-saves](docs/17-saves.md#not-established)).
- [ ] What the word after `data.tma`'s map path was for — it marks the free-play maps, but `Single.02`
  disagrees with every reading. (~~what reads a building's start flag back, and the word after the map
  path~~ — closed 2026-09-18, both negatively and with controls: *nothing reads either*. `IMission`
  slot 11 returns the map word and no module calls it; the mission pointer is never stored outside the
  five frames that hold it. **The start flag's half was
  wrong**, corrected 2026-09-30: the landscape insertion calls `IBuilding` slot 13 through an answer it
  keeps on the stack, and the flag keeps a building at its file height
  ([04-missions](docs/04-missions.md#the-start-flag-keeps-a-building-at-its-file-height--read-and-measured)).)
- [ ] What the landscape does with the managers its constructor makes: its collision manager, its
  3D sound and its own light manager (`Terrain.dll:0x10017253`). Left 2026-12-18 when what the
  landscape, camera and atmosphere constructors read closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#files-and-formats),
  [22-settings](docs/22-settings.md#what-the-three-constructors-read--read-and-where-it-is-written)).
- [ ] Which of the engine's centred rows are the game's text box, which rounds its words' place
  across to even, and which its bar, which truncates. Left 2026-12-18 when the rows that centre a
  line closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#files-and-formats)): the text box rounds
  half the box's width less the words' over sx to even (`iron3d.dll:0x1009a07f`–`0x1009a08b`), the
  bar truncates (`0x1009a491`–`0x1009a4ae`, `0x1009a5f7`–`0x1009a608`), and the engine's `centred`
  truncates for both, so a box whose half-difference ends in .5 on an odd whole number puts its
  words a unit left of the game's; not set against the engine site by site
  ([12-rsli](docs/12-rsli.md#not-resolved)).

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
  silence needs unit 14 lost or crippled, which is not seen.
- [ ] **The sparkles about a gun and what it hits: an engine frame of `splash5`'s stars beside 48:05.**
  *Narrowed 2026-12-18*: `DUST.0`'s six star cells are soft four-point starbursts, 32 texels square, as
  the recording's stars are, and each of the six bullet hits draws them as one sprite facing the eye,
  `splash5` cycling the six cells 50 ms apiece over the first 0.2 or 0.3 of its effect. The streaks
  openparkan draws about the hero's own shots on the ground near it are not they: `exp_Hst_bul` and
  `exp_Hst_las` throw 30 `splash6` sparks each, `EFFECT4.0` cells 14 to 19 lying along their flight. No
  frame of the engine's stars was set beside the recording's
  ([10-sky](docs/10-sky.md#snow--read-and-seen)).
  *Not advanced 2026-12-18* by the twenty-seventh round: the recording's stars about the struck unit
  measure white cores of 251–255 with arms 29–39 px across and 22–28 px up, the game's view scaled
  to 1440 × 1080; six `exp_b_be` rendered 12 m ahead on C03 M02's night, 17–84 ms in, draw
  four-point bursts too, but the same frames carry the hits' `L22` lumps and `expl1`'s flash over
  bright snow, and no measurement picked the stars out; a render of `splash5` alone, its effect's
  emitter list cut short, crashed.
- [ ] **The effect light on the ground.** The recording's orange pool about a warbot as it is hit
  (11:14) was not rendered from the same place in the engine; the 100 to 200 m reach of a large
  blast's light is by the read, not by a frame ([11-effects](docs/11-effects.md)).
  *Not advanced 2026-12-18*: the recording's 11:12–11:16 was looked at, and no engine frame
  rendered from the same place.
  *Not advanced again* by the twenty-sixth round: Part 6's 11:12–11:16 is a fight seen from a moving
  flyer's cockpit, and the struck warbot's round and place were not made out.

## Not looked at at all

- [ ] The network protocol.
