# History

## Closed on this page

## Closed from the queue

### Sky and rendering

- **Q:** [M2] Whether a blended material writes depth, and the alpha test's reference value

  **A:** this
  line was **stale**: an earlier round answered it (`27172f2`), a blended batch drops only alpha 0 and
  writes depth, and the engine implements it. Re-read independently 2026-09-18 and it holds:
  `ALPHAREF` is 1 and `ALPHAFUNC` is `GREATEREQUAL`, written by two agreeing writers, and the six
  blend-mode records are 30 `{state, value}` pairs over five states, among which neither `ALPHAREF`
  nor `ZWRITEENABLE` appears ([07-objects](README.md)).

- **Q:** [M3] What draw layers 10 and 9, which a fifth slot is filed under, do
  (`Terrain.dll:0x1004553b`); and `CShade` slot 15.

  **A:** closed 2026-09-20: **a layer is the index of the
  pass inside its group**, so a layer is a frustum and a depth range, not a sort key. The mesh draw picks
  both together (`0x1004552a`–`0x100455bc`): an ordinary opaque surface gets group 0 layer 0 (near 0.5,
  far 700, z 0.1–0.99), a see-through one group 1 layer 5 (the same frustum), and **a fifth slot group 1
  layers 9 and 10 — near 0.05, far 10, viewport z 0.0 to 0.1**. So the depth buffer is cut in three: the
  first-person geometry owns the front tenth, the world 0.1–0.99 and the sky 1.0, and a cockpit closer
  than the world's own near plane is neither clipped by it nor ever occluded. *Re-read by the
  coordinator* at `0x100a1e40` and `0x100a1e58`. **`CShade` slot 15 is `0x100437a0`** (vtable
  `0x1009b17c`, installed `0x10041f94` — and `0x1009b13c` one table over is the *item manager's*, the
  trap that has cost this file two slot numbers): it writes one byte to `CShade+0xca8`, which the mesh
  draw reads at `0x100455fe` and uses to set the item's flag bit 0 **only when it is zero**, so
  AniMesh's "slot 15 with 1" clears that bit on the fifth-slot draws. What bit 0 then does is **not
  established** — the renderer masks it off at `0x1003056a` and no test was found, against the control
  that bits 3, 4 and `0x400` all turn up at once. The engine still draws the fifth slots as ordinary
  scene instances; the row moves to the README's *Read since the stand-in was written*
  ([07-objects](README.md)).

- **Q:** Who sets an object's material track (`ILifeSystem` slot 16), and who calls IAnimation slot 27

  **A:** closed 2026-10-01, **read**, and **seen** for a building, a unit and a captured unit. The published
  "no caller of slot 16" was false.
  - **Three callers, all in `iron3d.dll`**, each on the `ILifeSystem` a record keeps at `+0x48`. The
    building record's step (`0x10033020`, at `0x10033072`) and the unit record's takt (`0x10075680`,
    at `0x10075727`) write the clan record's `+0x14`, its **sign**, of the clan the record holds at
    `+0x24`, **every game frame**; the unit record's bind (`0x10074d30`, at `0x10074da0`) writes that
    clan's index, which the takt replaces a frame later. A single-player game sets clan *i*'s sign to
    *i* (`0x100a2420`); a network game takes it from the session table (`0x100a23e1`).
  - **A capture changes it**: it rewrites the record's clan (`0x10033012` for a building; the unit
    record's slot 2, `0x100355a0`, which Enter calls at `0x10072035`), and the next frame writes the
    new sign.
  - **The draw** reads it at one place, the mesh draw's slot 15 call (`AniMesh.dll:0x10014dee`), and
    both manager fetches turn a track past the material's count into 0 (`World3D.dll:0x1000322f`,
    `0x10003709`), so only the two eight-track materials change with the clan.
  - **Slot 27** (`AniMesh.dll:0x10005970`) is camouflage: the ground contact calls it with the face
    under the machine while its detection shield's state `0x600` reads `0x1000`
    (`Control.dll:0x1001a95d`), and with an empty reference otherwise.
  - **How it was missed, and the control.** The pointer comes from `QueryInterface`, which a search
    from a stored global cannot follow. `analysis/slotcalls.py` searches from the request: 116
    `call [reg+0x40]` in the install, 10 on a pointer that may be interface `0x16`, 3 of them the
    writers. The control is slot 10, where the same search finds `MBehaviour::Capture`'s three calls
    and the bind's among 223.
  - *Measured*: 905 materials, 860 of one track, 43 of two, 2 of eight (`B_LBL_01`, `R_LBL_01`, both
    on `PG27.0`, tracks 0–7 naming cells 0, 6, 5, 4, 3, 2, 1, 7). 157 of 15153 batches draw a
    multi-track material. Placed in the 29 missions: 133 of 167 buildings and 209 of 254 robots wear
    one, 0 of 42 heroes.
  - *Seen*: Enemy 1's Medium Mine wears cell 6 and the player's Small Bunker cell 0 ("Let's Play -
    Parkan: Iron Strategy, Part 6.5", 37.4 s, 2:15); the vacant LWW-2, of the neutral clan 3, wears
    cell 4 (3:37) and the arrow once captured (Part 6, 7:30). Campaign 02's Outpost emblem (Part 3,
    1:22) is cell 6 in the emblem's own diamond quad, the enemy's sign.
  - The engine drew a building on its owner's track, a unit on track 0, and changed nothing on a
    capture: units now wear their clan's sign and a capture re-looks the target
    ([07-objects](evidence/camouflage.md#who-picks-an-object-meshs-material-track),
    [27-ownership](../27-ownership/)). Remainders, queued: a captured building's emblem is unseen,
    a network game's signs, and what camouflage wears.

- **Q:** Whether any caller besides the round's hit test and the collision pass hands a face
  query a triangle mask carrying 2 or 16

  **A:** closed 2026-10-03 by read: **nothing else does**.
  31 filters are filled in the install, in seven modules, and 29 carry neither flag. Flag 2 is
  **excluded** by one, the collision pair's face filter (`Control.dll:0x1001dbce`, the
  push-out's fourth argument at `0x1001e007`), unless the mover's flags carry 8; flag 16 is
  **required** by one, the door test the push-out builds from a copy of that argument
  (`AniMesh.dll:0x1000dba2`, `0x1000dbba`).
  - The search (`analysis/filters.py`) is built on the write, not on the constructor's call: it
    follows `esp` through every function and prints the eight words of every stack block
    handed to a call at a face-query slot — interface `0x18` slots 6, 7 and 8, the world's
    slots 10 and 12, interface `0x20` slot 10 and interface `0x25` slot 3. 3581 indirect calls
    at those six offsets; 34 pass a filled filter and one more reaches the visitor directly.
    15 are stored word by word, the round's among them, and 16 go through a constructor.
  - By their triangle words: 0/`0x24` on two (the round, `Control.dll:0x1001d9d0`, and the
    outer camera's line, `iron3d.dll:0x100384d0`); 0/4 on the pair's segment; 0/8 on the
    walker's three ground queries; 0/0 on 23 — every sight, every placement, an effect's view
    test. **The control**: the round's inline filter and the collision pair's three are all
    listed.
  - The limit, queued: a filter filled off the stack and passed as a loaded pointer is not
    seen, and 20 such arguments were not read one by one.
  - **The engine was right.** Corrected on the way: docs/07 had the visitor testing the
    triangle against its filter's `+4`/`+8`; those are the node's masks, and the triangle's are
    `+0x18`/`+0x1c` ([07-objects](evidence/meshes.md#who-fills-a-face-querys-filter)).

- **Q:** A captured building's emblem, and a network game's.

  **A:** closed 2026-10-03, **seen** and
  **read**, and it raised a line of its own.
  - *Seen*: in "training mission 4 teleport" (xoPlGMdKVSY) the neutral clan 1's Large Factory
    wears cell 6 in the briefing (0:36); the player's flyer takes it at 2:55.5, and from 59 m
    it wears the arrow, cell 0 (5:22.3), with no load between. "Tricky Tellus mission 3"
    (CxlS0fqCI5M) shows the same on the enemy's Small Outpost (cell 6 at 0:29, taken 13:25,
    the arrow at 14:29); that recording was not checked for loads.
  - *Read*, the network game: the frame's walk over building records
    (`iron3d.dll:0x1007db30`) tests the game's `+0xe4` and then steps a record only when its
    clan is the player's (`0x1007db57`–`0x1007db64`, re-read by the coordinator), and the step
    is the only caller of the sign's setter a building has; so a building that is not the
    player's keeps the constructor's 0 on that machine. Units are signed everywhere: their
    walk (`0x1007d6e0`) has no such test.
  - *Read* and *seen*, a load: every clan's sign is 0 after one — queued as a line of its own.
  - **The round corrected itself**: its first commit had the five stores with displacement
    `0x738` as every store into the sign; they are five of eight, three more reaching the
    record by its own address (`0x1005e6d8`, `0x100a3bbd`, `0x100a3c05`), all behind the
    network flag or session, so the conclusion stands. The trap is a bullet in docs/09.
  - **The engine was right** on a capture
    ([07-objects](evidence/camouflage.md#in-a-network-game-and-after-a-load),
    [27-ownership](../27-ownership/evidence.md#capture)).

- **Q:** What a camouflaged machine wears.

  **A:** closed 2026-10-03 for the hero, **read** and
  **seen**; its remainders are queued.
  - **The face's first material, and nothing mixed.** `IAnimation` slot 27
    (`AniMesh.dll:0x10005970`) asks `CWorld::GetWorldFace` with 8 and keeps the answer's
    `+0x74`, which the landscape (`Terrain.dll:0x100200d0`) fills from byte 4 of the file's
    face (`0x1001add0`–`0x1001adeb`); the second material goes to the record's `+0x58` and no
    further. On a floor or a bridge it is the struck batch's own material
    (`AniMesh.dll:0x100135c8`), a building forwarding the query to its mesh
    (`Terrain.dll:0x10056c10`).
  - **The draw swaps one word of each batch's descriptor**, the material
    (`0x10013595`–`0x100135b2`, re-read): every batch takes it, with the mesh's own texture
    coordinates, normals and flags, on track 0, so no emblem. What turns it off is the
    shield's state alone (`Control.dll:0x1001a923`).
  - *Seen*: "training mission 1 line of fire" (9wNogdbFvec), 3:38.4–3:40.4, outer camera —
    every part of the hero in the island's olive grass, opaque, shaded by its own normals, its
    lights gone; its own skin at 3:40.43. A flyer in flight wears the ground under it. Firing
    and being hit do not put it out (725 of 725 samples of "Tricky Tellus mission 2").
  - **This queue's "no recording looked at shows camouflage on" had not looked**: the lamp is
    lit on 279 of 299 cockpit samples of training mission 1.
  - **The engine was wrong**, drawing nothing; the hero now wears the first material of the
    face its ground search holds, in its own view and from the outer camera. Still stood in
    for: a boarded bot, the AI's machines, and camouflage's cut of the signatures
    ([07-objects](evidence/camouflage.md#what-a-camouflaged-machine-wears)).

- **Q:** The face filters the enumeration could not see: 20 values loaded from a field among the 159 non-stack arguments at the six face-query slots, and the landscape's two translating wrappers (`Terrain.dll:0x1001e280`, `0x1001e400`) with no caller found.

  **A:** closed 2026-10-31, read: **none of the 20 is a filter.** A query takes its object in `ecx` and these all push theirs: 11 a string at a font's slot 6, 3 an item at `IItemManager` slot 6, 4 a light at the light manager's slot 6, 1 an effect instance at slot 8, 1 a surface at `SetRenderTarget`. `analysis/filters.py receivers` sorts by it, and the 28 known blocks are its control: 23 in `ecx`, 5 not followed, 0 pushed. The wrappers sit in `QueryInterface` 1 and pop seven words: slot 11 has one caller of 344 calls at its offset (`0x1001a413`, the face under a point for `PlaceBuilding`), slot 5 has none of 658, the same search finding slot 11's as the control. The sort turned up two filters the listing passed over, that makes 34: the sun's ray (`0x1007e4c2`), and four rays of `CShade::EndDraw`, queued. **The engine agreed on what every filter carries and lacked the sun's ray**: a face on it sends the draw to the plain colour, with no flare and no lift of the main light (`0x1007e7d4`, `0x1007eba3`), now `scene::sun_line_clear`; that is on the read, set against no recording ([07-objects](evidence/meshes.md#the-filters-the-first-enumeration-could-not-see)).

- **Q:** [M4] How a sprite whose material says opaque blends

  **A:** (a stand-in row with no line here) —
  closed 2026-11-10, read and measured, **and the engine was wrong, though no shipped sprite reaches
  it.** An effect sprite keeps its material's mode: `RenderEffect` turns the index through the
  shade's table at `+0xbfc` (`Terrain.dll:0x10028907`) into the phase's `+0x5c`, the item copies it
  (`0x10028287`), and the render hands it to the device's slot 6 (`0x100302d0`),
  `Ngi32.dll:0x10008680`, which sets the record's five states. **Mode 0 is ONE/ZERO with blending
  and the alpha test off**: the whole quad is written, its alpha-0 texels too, so an opaque sprite's
  fade does not show — it draws whole until its fade is exactly 0, and then not at all. Mode 1,
  SRCALPHA/ZERO, no material reaches: the table holds 0, 4, 2, 3 and 5. *Measured* over the 3577
  references of the 923 effects, **no sprite block names a mode-0 or mode-1 material** — types 3, 4,
  5, 7, 8 and 9 are 2519 at mode 2 and 923 at mode 4 — and the control, the same scan, finds mode 0
  on the 78 type-10 blocks that name `L00`, `L22`, `NE_Gibs_Ice`, `NE_Gibs_Stn` or `R_RL_06`.
  **Every lump draws in mode 0 whatever its material says**: `Effect.dll:0x1000bdd5` writes 0 into
  the block it hands slot 16, so all 160 draw opaque, the 57 on `NE_Gibs_Aln` and `NE_Gibs_Anm`,
  whose materials say 4, and the 25 nameless among them. The engine drew modes 0 and 1
  alpha-blended; mode 0 replaces now, mode 1 is SRCALPHA/ZERO, every other mode drops alpha-0
  texels, and a lump has a look of its own at mode 0
  ([07-objects](evidence/materials.md#how-a-material-draws-is-in-the-archive-directory)).

- **Q:** [M8] A material's start stamp, from which its track is played

  **A:** closed 2026-12-17, read and
  measured, and **the setter was misnumbered**: it is slot 4, not slot 10 — the manager's vtable is
  `World3D.dll:0x100209e4`, and `0x10003ae0` stands at `0x100209f4` alone (the coordinator read the
  table). The stamp has two writers. The wear loader, slot 6 (`0x10003b10`), writes the game clock —
  `timeGetTime` and a base, less the time paused — into every entry as it reads it (`0x10003dca`),
  and `LoadMatManager` makes a manager per caller: every object `LoadAgent` makes loads its own
  (`AniMesh.dll:0x1000329a`), and `Terrain.dll` three more, the landscape's, `CShade`'s and the
  atmosphere's. Slot 4 has no caller: of the install's 1074 indirect calls at `+0x10`, the 85 with its
  arity and every one in `World3D.dll`, `AniMesh.dll` and `Effect.dll` were read, and none is on a
  manager; the control is the same searches for slots 3 and 5, which find `CShade`'s `0x100444fe`,
  `0x10045521` and `0x100454e6`. Mode 3 jumps by `World3D.dll`'s own `rand()` (`0x1001749f`), from
  seed 1; `DEFL_G`, the one mode-3 track, is named by `Material.lib` alone, where the same scan finds
  `HLP_RAY_R` in `static.rlb`. Of the 73 animated materials the 439 wears name, 66 loop and 7
  ping-pong, so the stamp shifts a phase and no more. `GetMaterialPhase`, slot 5, reads neither the
  stamp nor the mode, so the effect sprite's half was right, and it cuts its time to whole
  milliseconds (`0x10003748`–`0x10003753`), which the engine now does too. A model's track still
  starts at the world clock's 0; that row is read and waits on the engine (`0d10197`, `2265244`;
  [07-objects](evidence/materials.md#the-start-stamp-is-the-objects-load)).

- **Q:** [M9] Camouflage's remainders: the patch on the hero's back, and what puts camouflage out at the
  bunker's pod in Part 1

  **A:** narrowed 2026-12-18, measured and read; what is left is queued. **The
  patch is none of the 37 see-through batches**: the model faces +y, its feet reaching 0.33 forward
  and 0.27 back, and the 18 level-0 `NH_GLS` batches on `B_Up_m1o1` (8 to 25) are the canopy, their
  centres at y ≥ −0.06 and every normal's y +0.16 or more, none facing back; the Eye's `DEFAULT` faces
  up, and the other 18 are the same glass in the lower levels. On the hero's back stand the radar's
  `NH_RADR1` (batch 28, normal (0, −0.70, 0.46)) and the deflector's `NH_DEFL1` (batch 26), neither
  flagged, and what draws them dark is not read. **Camouflage goes out in the bunker's shaft, not at
  its pod** (Part 1, sampled ten times a second): the camouflage lamp falls from 96 to 63 between
  13:35.0 and 13:35.5 while the repair lamp, the control, holds at 121–122, and the gun bar takes its
  own skin in the same frames (13:35.2), so the shield's state changes, not only its look. The hero
  went down through the bunker's roof into a dark shaft at 13:32.5, its altitude and speed 0 from
  13:34, and camouflage goes out as it rises into the pod room; the bunker is taken 15 s later
  (13:50), so neither the pod nor the capture does it. The control is "Tricky Tellus mission 2", where
  the hero enters the Small Generator and takes it at its pod (7:27–7:32) with the lamp lit
  throughout, 89–90 against the repair lamp's 122–123. Besides the key and the AI's device manager,
  two things move the shield off `0x1000`: its own power test (`Control.dll:0x10026510`), whose
  `push 0x2000` at `0x10026561` is the one of the install's 29 that is not `MEM_RESERVE` for a runtime
  heap's `VirtualAlloc`, and the generic component setter for a state below `0x1000` (`0x10021f30`).
  Which of the two the shaft trips is queued. The engine was not set against the patch (`c56587c`;
  [07-objects](evidence/camouflage.md#what-a-camouflaged-machine-wears)).

- **Q:** A loaded game's emblems: whether docs/07's own sighting of a captured warbot's arrow (Part 6,
  7:30) follows a load

  **A:** closed 2026-12-18, measured, **the engine right**. Part 6 starts *The
  Convoy* fresh from the campaign list (*THE FLAME OF LOGY*, chosen at 0:34), and no load comes before
  7:50: the game area's mean brightness, read on every frame at 60 a second, falls to a loading
  screen's level (under 22 of 255) only at the mission's own load (0:40–0:48) and at three black cuts
  in the briefing (1:26.7, 1:40.5, 1:47.8), all before play begins at 1:52. The control is the same
  measure finding Part 2's quick load at 6:32.4–6:33.0 (its minimum 16.2). So the warbot's arrow at
  7:30 is its taker's sign on a fresh start: the start gives clan 0 sign 0 (`iron3d.dll:0x100a2420`),
  and the capture hands the warbot its new clan (`0x100355a0`). The engine gives a captured unit its
  new clan's index as its `insignia`. Its keeping a clan's index across a load, where the game leaves
  every sign at 0, stands as the deliberate departure it was, the player's call; the other recordings
  were not swept for loads (`432acd5`;
  [07-objects](evidence/camouflage.md#in-a-network-game-and-after-a-load)).

- **Q:** [M2] A robot's shadow: how its cell is laid on the square and blended with the ground, what
  `RobShadowSmooth` does, and which faces the walk between the corners lists

  **A:** closed 2026-12-18,
  read and measured, and **the engine casts one now**; four smaller unknowns are queued in its place.
  The item (`Terrain.dll:0x10054028`–`0x100544ee`) is the shade's own shadow block, diffuse 0 and
  ambient (1, 1, 1) over the page's texture and the robot's cell, drawn in phase 2 with blend mode 4,
  `SRCALPHA`/`INVSRCALPHA`, flags `0x10`, depth-tested and not written, its corners moved 16/65535
  toward the eye (`0x1002ec90`), and filed in group 1, layer 4. Its ambient alpha is the strength: the
  mean of the rays' fades × 0.2 × the light's colour length, held to 1, then × √cos between the way
  back to the light and the face's normal (the coordinator re-read the dot product and its store into
  the block's ambient alpha, `+0x15b4`); a robot of radius 10 or more takes the mean as 1. So the
  ground keeps 1 − *a·s* of itself where the cell's alpha is *a*. `RobShadowSmooth`, setting 13,
  hands the page's slot 11 a 0, and `Ngi32.dll:0x10024510` takes each texel but the last row and
  column to the floor of its 2 × 2 block's mean, in place, once. The page is a 4444 surface filled in
  software, cleared to 0 and the robot's triangles drawn `0xff000000` through the inverse frame plus ½
  (`0x10010820`); the cell follows the robot's level (slot 6, `0x100482c0`), 64 texels for levels 0–1
  and 32 for 2–3, and the cells age a frame at each frame's end (`0x10054970`). The walk between the
  corners is the fan about one of the first face's vertices, which tries each edge in turn, leaves
  each face by the edge before the one it came in by (the table {2, 0, 1} at `0x1009b3a4`), and stops
  after 50 steps (`0x100533ba`–`0x10053913`). In training mission 1 at 221 s the hero's shadow keeps
  0.37–0.55 of the grass beside it, and the read gives 0.36 under the engine's sun of that moment
  (weight 3.36). `parkan_sim::shadow` builds the square, the cell's raster and smoothing, the rays, the
  faces with their fans and the cut, and `parkan::scene::robot_shadows` draws them on the sprite pass,
  pinned by eight unit tests and an install test on Mission 01's ground; a lamp's push on the
  shadow's way is read and not built, a row of *Read since*. That the hero casts one in its own
  first-person view is *inferred* (`0e22e36`;
  [07-objects](evidence/shadows.md#a-robot-casts-a-shadow-on-the-ground-under-it)).

- **Q:** **[M2] A robot's shadow: its four remainders**

  **A:** closed 2026-12-18, read, **the engine wrong
  on three and fixed**, and a fourth wrong it was not asked about. *The sphere*: the draw asks the
  mesh's `+0x20` (`AniMesh.dll:0x1001506c`), the aggregate's interface `0x18`
  (`0x10007006`–`0x10007013`), whose slot 9 (`0x10014580`) answers the agent's sphere, the parts'
  header spheres joined; the engine had taken the sphere about the vertices it draws, and takes
  `Robot::collision` now, 2.18 m on the hero. 54 of the 296 units the 29 missions place, of 30 designs,
  have a radius of 10 or more. *The faces*: `ITerrain` slot 6 (`Terrain.dll:0x1001b100`), asked with
  {2, 0, 0, 0, 0, `0x2000`}, hands every fine face in the grid squares under x ± r and y ± r at any
  height, a liquid's bed left out and the water sheet in, the faces an insertion took skipped, and the
  cut keeps a face where all four corner segments cross its plane; the engine had taken the dry faces
  within r of the centre's plane. *The page*: the shade hands a `Page` record (`0x100507e3`) in the
  Texm order x, width, y, height, the 64-texel cells filling three quarters of it and the 32-texel
  cells the fourth, each 2 × 2 group going down, across and back up; the engine follows it, and no
  picture changes. **Found on the way**: the draw casts for class 4 alone, and a building's guns are
  class 3, so the engine's emplacements cast shadows the game's do not; they cast none now. *The
  order of the twenty* is the order the landscape draws its objects in, a `std::set` made each frame
  and keyed by each object's interface `0x18` address (`0x1001c593`, `0x10024660`, `0x1001c7d2`), so
  the allocator's and no file's: the engine keeps the nearest twenty, a settled stand-in
  ([07-objects](evidence/shadows.md#a-robot-casts-a-shadow-on-the-ground-under-it)).

- **Q:** [M9] Camouflage's remainders: what keeps the deflector's box out of the ground's material,
  which setter puts camouflage out in Part 1's shaft, and a camouflaged machine seen from outside

  **A:** closed 2026-12-20, read, measured and seen, **the engine right on the box and wrong on a footing**.
  Nothing keeps the box out: the descriptor slot 3 builds for each batch (`Terrain.dll:0x1004501e`)
  takes the ground's handle in place of the material before it reads the node
  (`AniMesh.dll:0x10013595`), and the walk skips only a node flagged 1 (`0x10014e57`), so mesh flag
  `0x10` plays no part. It is dark because its face looks 22° below level, (0, −0.92, −0.38), with
  training mission 1's sun 56–60° up at 218.8 s: unlit, the scene's (40, 40, 40) times `L00.0`'s mean
  gives (16, 16, 6) against the recording's (19, 18, 9), the radar head's back and the right hand as
  dark in the same frame, *the control*; the engine, its sky's clock at 182–212 s, draws the box
  (16–20, 16–20, 7–9) and the radar's piece (99–124, 95–119, 37–54) against (109, 105, 44). The
  twenty-ninth round had compared the mission's first second, the sun 2° under the horizon. In
  Part 1's shaft the third lamp drops in one frame, 13:35.183–13:35.200, and neither candidate did it:
  the power test would fire below 0.27 of a group's level, which would turn a full sector red, and the
  top sector stays green over 13:34.50–13:36.48; nothing sends a detection shield a state below
  `0x1000`, its three senders the `H` row's `0x4000`, the device manager's `0x1000`/`0x2000`
  (`Behavior.dll:0x10019a10`) and the power test's `0x2000` (`Control.dll:0x10026561`), all found by
  the one search. So the player's own key is *inferred*, by elimination. A camouflaged machine seen
  from outside is training mission 2's let-go *LFW-2* at 331.75–336 s, on the Outpost's footing, not a
  deck, its altitude 11 and the target figure 13–14 m against 14.4 computed: grey all over, (22–45,
  24–45, 24–48), where the engine wore its own blue and yellow, a footing face having no map face;
  the insertion stamps footing faces with layer-1 slot 0 (`Terrain.dll:0x1000d9c4`), `B_S0` on Tut_2,
  and the engine now wears that, (29, 31, 38)
  (`mission_02s_camouflaged_flyer_let_go_on_the_outposts_footing_wears_its_foundation`). An enemy in
  the ground's texture is *seen* where the read sends one: *Interception*'s two gunless transports,
  `34tbwlk1`, walk in the slope's rock in Part 7, (57, 10, 6) on (62, 11, 7), until the uncamouflaged
  hero comes within 150 m, and turn to their own skins at checks of their own, 146.583 and 146.983 s;
  the engine does the same
  (`interceptions_transports_wear_the_ground_while_the_hero_is_past_150_metres_and_drop_it_inside`)
  ([07-objects](evidence/camouflage.md#what-a-camouflaged-machine-wears),
  [13-control](../13-control/)). *Coordinator re-read*: the material override at
  `AniMesh.dll:0x10013595`.

### Mission 02, *The Constructor*

- **Q:** The chimney smoke is orange where the recording's plumes are black

  **A:** closed in M14: an effect sprite takes its material entry's cell as a mesh batch does, and plays its track from its own start, so a puff leaves the chimney on `fire_smoke`'s first, orange cells and is on its later, black ones a quarter of a second on. Its plume's size went with it: a stream's particle walks and grows in metres, which the recording's 29 m over the chimney and 31 m across measure, where the control points' 2.6-long axes had made it 130 and 78. What a sprite's material starts from, and that the effect draw takes the entry's cell at all, are still stand-ins ([07-objects](evidence/materials.md#how-a-material-reaches-the-device)).

## Readings since corrected

- **Was:** a captured building's emblem is not seen. No frame in the passages looked through shows one legibly: "Let's Play - Parkan: Iron Strategy", Part 6 at 8:21–8:26 and 53:30–54:20, Part 6.5 at 2:16–4:10 and 20:00–22:35, Part 5 at 7:50–10:20, Part 4 at 2:20–3:50, 26:14–27:30 and 38:00–41:30.

  **Now:** 2026-10-03: it is seen elsewhere, on the Large Factory of training mission 4 and the Small Outpost of C01 M04, and it is the taker's ([07-objects](evidence/camouflage.md#a-capture-hands-on-the-takers-sign)).

- **Was:** openparkan's camouflaged hero could not be drawn from outside: three rounds asked for the outer camera's picture and saw the cockpit.

  **Now:** 2026-12-20: a run given both `--headless` and `--screenshot` wrote no picture. The screenshot was drawn only without `--headless`, and the run said nothing of it, so a picture already at that path was read as the outer view's. The outer view did take: the camera stood 3.6 m behind the hero, who stands below the frame's foot until the sight is brought down. The picture is now drawn with `--headless` too ([07-objects](evidence/camouflage.md#drawing-the-camouflaged-hero-in-openparkan)).

- **Was:** what puts the hero's camouflage out in Part 1, between 13:32 and 13:36, is the level the power tick grants the shield, which would have to fall under the shield's plain draw with the battery three quarters full, or else the generic component setter.

  **Now:** 2026-12-20: neither. The own panel's shield sectors watch that level and do not move, and nothing sends a detection shield a state below `0x1000`. What is left is the player's own key, *inferred* ([07-objects](evidence/camouflage.md#part-1s-shaft-at-1335)).

- **Was:** openparkan took an object's material list by its mesh's name, and drew the smoking tree by
  C04 M01's landing site orange.

  **Now:** 2026-12-23: the list is the one its `objects.rlb` record names, and the tree is dark purple as
  in the recording ([evidence](evidence/files.md#objectsrlb--resource-reference-records)).

- **Was:** `guns.rlb` and `parts.rlb` store scalars such as `Width` in a control point's vector slot.

  **Now:** 2026-09-10: the third triple is a direction whose length carries the magnitude, in every archive
  ([evidence](evidence/files.md#ctpt--control-points)).

- **Was:** the block after a ground plan's ring looked like a header that would not divide evenly, written
  only when another ring follows.

  **Now:** 2026-09-10: it is a back-reference to the triangles the corners were traced from, and stands
  after the traced ring alone
  ([evidence](evidence/files.md#the-block-after-a-ring-is-where-its-corners-came-from)).

- **Was:** what node mask bit `0x10` does in the mesh, which the ground contact sets on a control point's
  carrying node, is not read.

  **Now:** 2026-09-18: it lays the node along the ground under its contact
  ([28-chassis](../28-chassis/evidence.md#the-belt-lies-along-the-ground)).

- **Was:** the `.ctl` file was the last one unread, and thought to hold the pose a parked unit stands in.

  **Now:** it says how a unit moves; the rest pose is in the mesh
  ([evidence](evidence/files.md#ctl-is-a-movement-controller-not-an-animation-one),
  [13-control](../13-control/)).

- **Was:** a batch record of stream 13 is 12 bytes long, from a hex dump.

  **Now:** 2026-09-07: 20 bytes, by the element count in the stream's own directory entry ([07-objects](evidence/materials.md#materials-are-per-batch-not-per-face)).

- **Was:** what the high byte of a batch's material word says, `0x00` on 972 batches and `0xFF` on 14181, is not known.

  **Now:** 2026-09-07: `0x00` marks a batch that takes the model's lightmap ([07-objects](evidence/materials.md#the-batch-materials-high-byte-marks-the-lit-batches)).

- **Was:** a `MAT0` entry is 40 bytes and the entries start at 12, so the texture names were taken out by pattern, and eight materials looked like they named textures nobody shipped.

  **Now:** 2026-09-09: an entry is 34 bytes and the entries start at 14; read by offset, all 905 name a texture in `Textures.lib` ([07-objects](evidence/materials.md#the-material-chain)).

- **Was:** the second count of a `MAT0` record counts texture layers.

  **Now:** 2026-09-09: it counts animation tracks ([07-objects](evidence/materials.md#the-second-count-is-animation-tracks-not-layers)).

- **Was:** the accessor of a material's class byte, slot 9 of the material manager, is used by nothing. The search assumed that only a module that *stores* a manager could call one, `Terrain.dll` in three object fields and `AniMesh.dll` in one. In those it found calls through slots 1, 2, 3 and 6 and none through 9, even going through every indirect call at that vtable offset (87).

  **Now:** 2026-09-13: `Control.dll` calls it, from the ground contact and from a node's damage stage. It gets the manager by `QueryInterface` into a stack local at the moment it needs one, so a search of where the pointer is kept could not reach it ([07-objects](evidence/materials.md#the-class-byte-is-the-grounds-surface-id), [analysis/README.md](../../analysis/README.md)).

- **Was:** all four alpha bytes of a material's entry are per cent.

  **Now:** 2026-09-14: the ambient's alone is; the other three are over 255 ([07-objects](evidence/materials.md#the-material-chain)).

- **Was:** an object's texture coordinates are over 256, and only a lightmap's are over 1024.

  **Now:** 2026-09-14: both are over 1024 ([07-objects](evidence/materials.md#texture-coordinates-and-cells)).

- **Q:** Where a batch word's 8 and `0x100` come from, and whether the word `CShade`'s mesh draw tests is the one the push-out reads.

  **A:** closed 2026-09-21: it is one word, the first dword of the batch record in the mesh's stream 13. It carries 8 on 633 batches and `0x100` on 2953 ([07-objects](evidence/materials.md#what-a-blended-batch-writes-and-the-alpha-tests-reference)).

- **Q:** Which sort type each of the render queue's layers is created with, and so whether a layer's items are drawn in distance order.

  **A:** closed 2026-09-30 for the effect sprites' layer 6, type 3, far to near, and 2026-10-03 for the rest: type 1, the see-through surfaces' layer 5, draws far to near as well, types 2 and 5 as filed, and type 0 by shared vertex buffer ([07-objects](evidence/materials.md#what-a-blended-batch-writes-and-the-alpha-tests-reference)).

- **Was:** a palm's leaves are an ordinary draw item, which writes depth, as every other tree's are.

  **Now:** 2026-10-03: all 704 of its batches carry `0x100`, so they are filed see-through in layer 5, write no depth, and are drawn far to near ([07-objects](evidence/materials.md#what-a-blended-batch-writes-and-the-alpha-tests-reference)).

- **Was:** the two signs' materials, `B_LBL_01` and `R_LBL_01`, are a blue sheet and a red one.

  **Now:** 2026-10-01: both name the one sheet `PG27.0`, and `B_` is on buildings and `R_` on robots ([07-objects](evidence/materials.md#the-second-count-is-animation-tracks-not-layers)).

- **Was:** which setting `CShade`'s 25, one of the two gates of the draw's phase-6 path, is, is not read.

  **Now:** 2026-09-14: it is `UseEmbossBump`, which `Iron_3D.ini`'s `EMBOSS_BUMP=0` turns off ([10-sky](../10-sky/evidence/colour-and-fog.md#the-render-settings)).

- **Was:** the 28 nodes named `CP_m1o1` and `BTCP_m1o1`, and a node's fifth slot, are collision hulls.

  **Now:** 2026-09-13: they are the cockpit, which only the unit's own view draws
  ([evidence](evidence/meshes.md#the-fifth-slot-is-what-the-units-own-view-draws)).

- **Was:** the twelve animated models that did not fit their authored box were a question of the pose.

  **Now:** 2026-09-08: no choice of frame fits them, because the cockpits were being drawn; without them
  all 157 fit ([evidence](evidence/meshes.md#node-poses)).

- **Was:** a node's first frame puts 106 of 157 animated meshes inside their box, and its fallback key 81.

  **Now:** that was measured over all fifteen slot indices at once, piles of superimposed levels of detail.
  At level 0, without the cockpits, every frame puts all 157 inside
  ([evidence](evidence/meshes.md#node-poses)).

- **Was:** a sub-object's header is its flags, its parent and a list of part indices into stream 2, ended by
  `0xFFFF`.

  **Now:** 2026-09-07: after the parent come the start of its frames, its fallback key and fifteen slot
  indices, three variants of five
  ([evidence](evidence/meshes.md#nodes-slots-and-levels-of-detail)).

- **Was:** streams 8 and 19 are unresolved.

  **Now:** 2026-09-07: they are the pose keys and the frame map
  ([evidence](evidence/meshes.md#node-poses)). Stream 15 is still unresolved.

- **Was:** the coarser levels of detail live in a frame of their own: level 1 fitted the authored box on only
  129 of 283 meshes, and `o_bnt_rdr_l_01`'s level 1 was centred on the origin where its level 0 rests on
  the ground.

  **Now:** 2026-09-09: both came of reading those levels unposed. `posed_positions` had posed only the
  vertices of the level it was asked for, and now poses every slot
  ([evidence](evidence/meshes.md#every-level-is-a-simplification-in-place)).

- **Was:** a building looks half-buried, its geometry symmetric about z = 0, and should be rested on
  `-min(z)`.

  **Now:** 2026-09-07: that was before the node poses were applied. A model's own z = 0 goes to the
  placement height ([evidence](evidence/meshes.md#the-ground-datum-a-models-own-z--0)).

- **Was:** 96 of the 167 placed buildings are within two units of the ground, and 194 of the 296 units within
  one.

  **Now:** 2026-09-10: 100 and 223, once the terrain's height is taken from its fine level alone
  ([evidence](evidence/meshes.md#the-ground-datum-a-models-own-z--0)).

- **Was:** chassis are authored at about 1/20 the scale of buildings, from `r_h_02` fitting in a
  0.7 × 0.8 × 1.26 box.

  **Now:** 2026-09-07: that was measured before poses were applied; posed, units and buildings are at one
  scale ([evidence](evidence/meshes.md#units-are-authored-at-the-same-scale-as-everything-else)).

- **Was:** the walk-face queries select ground by the normal's z against `0.173648`.

  **Now:** 2026-12-28: only interface `0x25` slot 2 does. Interface `0x18` slot 7 takes a face however steep,
  and passes over only one that stands along the axis it looks down
  ([evidence](evidence/meshes.md#what-reads-the-flags)).

- **Was:** openparkan lets a machine through a control pod's glass canopy, a stand-in.

  **Now:** 2026-12-20: the canopy is a wall to a mover, as read
  ([evidence](evidence/meshes.md#who-fills-a-face-querys-filter),
  [24-motion](../24-motion/evidence/buildings.md#a-pods-canopy-and-a-mover-too-tall-for-it)).

- **Was:** the way a robot's shadow falls, and the cut of its square to the ground's faces, were *inferred*.

  **Now:** 2026-12-17: both read. The direction is summed over the lights that count, and the square is
  clipped by the planes on each face's edges
  ([How large it is, and which way it falls](evidence/shadows.md#how-large-it-is-and-which-way-it-falls),
  [Which ground it lies on](evidence/shadows.md#which-ground-it-lies-on)).

- **Was:** the landscape was said to hand a robot of radius 10 or more every face its bounding sphere meets.

  **Now:** 2026-12-18: it hands every fine face of the squares under the sphere's box, at any height, a
  liquid's bed left out ([Which ground it lies on](evidence/shadows.md#which-ground-it-lies-on)).

- **Was:** the page's twelve cells of 64 texels and sixteen of 32 were *inferred* from two ranges of cell numbers
  and the page's size, and openparkan laid them in rows.

  **Now:** 2026-12-18: read from the `Page` record the shade hands over
  ([The robot's outline](evidence/shadows.md#the-robots-outline)). No picture changed.

- **Was:** a building's tall structure lives in its `i*` nodes, so leaving them out makes a building far
  too short.

  **Now:** 2026-12-29: that was measured on the vertices before the nodes' poses. Posed, the outside tops
  the inside on all 21 models that have both
  ([evidence](evidence/meshes.md#o-and-i-are-external-and-internal-components-not-two-models)).

- **Was:** a robot's internal parts, its armour, engine and the rest, have models that can be seen only from inside.

  **Now:** 2026-12-30: the robot never takes them: attaching a part, the game merges a mesh for an external one alone,
  and an internal part's model is drawn only in a preview of the part by itself
  ([evidence](evidence/files.md#an-internal-parts-model-is-not-drawn-on-the-robot)).

- **Was:** a damaged piece wears the materials of the whole one on every node, so the damage is modelled and not
  textured; and 97 of the 135 nodes with a damaged version are in `fortif.rlb`.

  **Now:** 2026-12-30: only 27 of the 135 keep the same materials, and 112 are in `fortif.rlb`. The 145 the page also had
  are the same nodes counted by catalogue record, where three records share a model
  ([evidence](evidence/meshes.md#the-later-blocks-are-damage-states)).

- **Was:** both callers of the face visitor are the segment hit test's.

  **Now:** 2026-12-30: one is; the other is the test of whether a point is inside a node's mesh
  ([evidence](evidence/meshes.md#what-reads-the-flags)).

- **Was:** 3140 of the 3143 references from a model's wear are at flags 2. 3143 is the number of entries in
  `Material.lib`.

  **Now:** 2026-12-30: 3140 of 3295, with 140 at flags 4, 10 at 8 and 5 at 0
  ([evidence](evidence/materials.md#how-a-material-draws-is-in-the-archive-directory)).

- **Was:** the beam of Mission 01's buoys is about (1.0, 0.24, 0.24), its ambient with the scene colour added, and a
  lightmapped batch shows its diffuse with the scene colour and a specular added.

  **Now:** 2026-12-30: the scene colour is a floor there as everywhere: the beam is (0.86, 0.16, 0.16), and a lightmapped
  batch the larger of its diffuse and the scene colour, with no highlight
  ([the buoys](evidence/materials.md#mission-01s-buoys-worked-through),
  [the lightmap](evidence/materials.md#how-a-lightmapped-batch-is-drawn)).

- **Was:** an AI machine's chances to hide are the seconds before its first shot and the 10 s after a fight goes quiet.

  **Now:** 2026-12-30: through those 10 s it does not hide; it may from the end of them
  ([evidence](evidence/camouflage.md#the-rule-and-the-enemies-it-leaves)).

- **Was:** the parts a unit's file mounts were counted by the class number the file gives them: 946 guns and 468 turrets on
  `Base_*` nodes, 1414 in all, 1306 of them turned as their socket is, 108 not, and of those 83 a flyer's turrets and 25
  missile packs and shell clips.

  **Now:** 2026-12-30: the game goes by the record's tag, and by it there are 1417, 949 of them guns; 1332 are turned as
  their socket is and 85 are not, the 83 turrets and the two Medium Main Teleports' deflector. The class number takes 23
  clips for guns and 26 guns for armour, in seven files, and the 25 were those 23 clips and the deflectors
  ([The game goes by the tag](evidence/files.md#the-game-goes-by-the-tag-and-not-by-the-class-number),
  [How parts attach](evidence/files.md#how-parts-attach)).
