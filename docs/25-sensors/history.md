# History

## Closed on this page

- **Q:** How the mission file's 0/1 relation words become the runtime's 0 and 2.

  **A:** Answered: the file holds 0, 1 and 2, and they pass straight through
  ([Clan relations](evidence.md#clan-relations-the-files-words-straight-through)).

- **Q:** How the HUD marks the player's target, and what plays `TARGET_READY` and
  `TARGET_ZOOM`.

  **A:** Answered: the cockpit radar outlines its mark and the target
  panel frames it, in one colour rule by clan; the guided lock's corners play
  both sounds
  ([How the game colours what it marks](evidence.md#how-the-game-colours-what-it-marks)).
  Still open there:
  -

  **Q:** the radar mark's shape (`0x10075f70`)

  **A:** , answered in
    [35-hud](../35-hud/evidence/cockpit.md#the-radar);
  -

  **Q:** the target panel frame's scale

  **A:** , answered in [35-hud](../35-hud/);
  -

  **Q:** the unit marker's gap (the record's slot 5)

  **A:** **read**: 44 × max(60 ÷ d,
    0.3) for the camera d from the unit; with it the bar frame (page9's (0, 0)
    27 × 16, tinted blue), the clan's sign (clan *i*'s is `icons`' 32 × 32 cell
    *i* along y 224) and where the name, sign, icon and bars stand
    ([The unit marker's layout](evidence.md#the-unit-markers-layout));
  -

  **Q:** what fills the clan record's list at `+0x54`, which decides which other
    clans' units get a marker

  **A:** **read**: the clan's units' radar contacts,
    rebuilt on each pass of the run loop
    ([35-hud](../35-hud/evidence/screens.md#what-the-map-marks)).

- **Q:** What the unit record's `+0x98` is: the right button's ray's start.

  **A:** **Read**, and **measured**: the radius of the unit's bounding cylinder, the
  seventh float interface `0x18` slot 12 hands the record's bind
  (`iron3d.dll:0x1007e5c8`–`0x1007e5d6`). The mesh stands the cylinder along
  the longest side of the box it joins from every part's header box, and its
  radius is half the diagonal of the face across (`AniMesh.dll:0x10009941`–
  `0x10009e47`): 1.449 on Mission 01's hero, 6.649 on Mission 04's HQ, 8.868 on
  the L-2f
  ([40-command-mode](../40-command-mode/evidence.md#r-the-unit-records-0x98)).


  **Q:** Its `+0x94`, the margin

  **A:** **read**: the radius the sphere interface
  `0x20` slot 3 answers as the record is bound, the unit's node sphere
  (`0x1007e5f2`–`0x1007e60e`), 11.65 on the L-2f; leaving and the game frame
  read it too ([39-boarding](../39-boarding/evidence.md#where-the-hero-goes)).

- What the player's map and radar display show. `IArealMap`'s side of the
  radar report is answered ([above](evidence.md#what-the-ai-does-with-it)), but
  `iron3d.dll`'s drawing was not read. One negative, as a search:
  `iron3d.dll` never makes the two radar queries the behaviour makes —
  `IControl` slot 10 with id `0x10` for the contact list, slot 4 with id 8 for
  the range — where the same search finds both in `Behavior.dll`
  (`0x1002336b`, `0x10023243`); so the cockpit does not draw the radar
  component's scan in that form.

  **Q:** The cockpit radar

  **A:** is answered in
  [35-hud](../35-hud/evidence/cockpit.md#the-radar): it draws the driven unit's
  target list about the camera's heading, and its `RADAR` string
  (`0x1004011d`) is a sound's name, not a label.

  **Q:** The map

  **A:** is answered in
  [35-hud](../35-hud/evidence/screens.md#the-satellite-map): the minimap tinted green at the
  top right, with the player's own units and buildings marked in the rule's
  colours.

- **Q:** What asks an AI machine's device manager to switch camouflage *on*.

  **A:** Answered: the unit takt's engagement check
  ([When the AI wears it](evidence.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again)),
  and **seen** on two wingmen in training mission 1, and 2026-12-20 on an enemy's:
  *Interception*'s two transports, which have no gun, in the ground's rock until the hero is
  within 150 m (Part 7, 144.5–146.983 s;
  [07-objects](../07-objects/evidence/camouflage.md#what-a-camouflaged-machine-wears)).

- **Q:** The three signatures, and who the rule hides at a radar's range.

  **A:** **Measured**: 0 of
  382 go unseen; a rim of at most 4% with the shield on, and down to 0.33 of the range under
  camouflage ([Who the rule hides](evidence.md#who-the-rule-hides)).

- **Q:** How much a building weighs, for the mass a radar weighs: it has no root controller.

  **A:** **Read**, and **measured**: its agent's, the `bu_*` record its `FORT` record names, whose
  life system the building hands out for its own (`Terrain.dll:0x10055e95`, `0x10057cf6`);
  74 of the 76 assemblies weigh 75.8 million kg or more, and the other two cannot be loaded
  and are placed nowhere ([Who the rule hides](evidence.md#who-the-rule-hides)).

- **Q:** Whether scenery is among a radar's contacts.

  **A:** **Read**: never. The player's list asks its
  radar for world classes 3 and 4, the AI's for 4 alone, and a tree or a stone is class 10
  ([A scan is a sphere](evidence.md#a-scan-is-a-sphere-a-falloff-and-three-tests)).

- **Q:** Why the target dummies are not on the recording's radar.

  **A:** **Seen**: they are, from
  136.1 s, once inside the hero's 300 m; at 128 s none was
  ([Who the rule hides](evidence.md#who-the-rule-hides)).

- **Q:** Where the radar module's list of every kept contact (`+0x3c`) is
  emptied.

  **A:** Answered: nowhere, and its only reader is dead code
  ([above](evidence.md#what-the-ai-does-with-it)).

- **Q:** Class 17 on projectiles.

  **A:** Answered in
  [29-weapons](../29-weapons/evidence/rounds.md#guided-rounds-differ-in-how-hard-they-steer):
  a missile's seeker, `cos(value 0)` its cone. It does not use the detection
  test above.

- **Q:** What would move a SuperAI's attitude from one relation band to another:
  nothing was found writing the two change fields its takt applies
  (`ai.dll:0x10005f46`, `0x10005f60`).

  **A:** Answered: **being shot, and nothing
  else**. The decrease field has one writer in the whole install,
  `ai.dll:0x10001fe0` (the SuperAI's vtable slot 13, `0x100341b8 + 0x34`),
  which adds a fixed 0.004 for every hit a unit takes and ignores the amount
  `Behavior.dll:0x1000658c` passes it; the increase field is written only to 0.
  The earlier search missed it because the compiler folds the array's base into
  the index (`add eax, 0x44; shl eax, 4`), so neither offset is an operand
  anywhere ([What moves an attitude](evidence.md#what-moves-an-attitude-being-shot-and-nothing-else)).


  **Q:** *Not established*: the random source of the takt's 0–999 ms jitter.

  **A:** **Read**:
  `ai.dll`'s own `rand()`, never seeded
  ([34-progression](../34-progression/evidence/objectives.md#when-the-mission-handler-runs)).

## Closed from the queue

### Turrets, weapons and camera

- **Q:** **In what order the radar's scan lists its contacts, and what changes it**

  **A:** closed 2026-12-23,
  read, measured and seen, **the engine wrong and fixed**: by the landscape's cells. The world's walk asks
  the landscape for what a sphere meets, and it goes over the cells of the map's grid the sphere's box
  covers, x in the outer loop, taking each object at the first cell it is met in
  (`Terrain.dll:0x1001cec0`–`0x1001d15a`). An object is taken out of its cells before a move and put at
  the end of the ones it covers after it (`0x1001f150`), and not at all where its matrix is unchanged
  (`0x1008a9b0`). On C03 M03 the MWW-4 starts one cell south of the other two and is first, as in the
  recording at 0:59.6; in their cell it is last, as at 1:06. openparkan listed them as the mission places
  its objects (`c03_m03s_wingmen_are_listed_by_their_cell_and_a_unit_that_comes_into_one_is_its_last`,
  which fails on that) ([25-sensors](evidence.md#the-order-a-scan-finds-things-in)).

### Damage, sensors and ownership

- **Q:** What moves a SuperAI's attitude from one relation band to another.

  **A:** closed 2026-09-20 as a
  **positive and a controlled negative together**, and the engine gained a model it never had. The
  record is 16 bytes × 64 at the SuperAI's `+0x43c` — attitude, a decrease, an increase, the word. **The
  earlier search failed because the compiler folds the base into the index**: the write is `add eax,
  0x44; shl eax, 4`, so neither `0x440` nor `0x444` is a displacement anywhere. Sweeping all sixteen
  modules for the eight object- and interface-relative displacements *and* enumerating all 80 `shl reg,
  4` sites in `ai.dll` leaves exactly one non-zero writer: **`ai.dll:0x10001fe0`, slot 13 of vtable
  `0x100341b8`**, which adds a fixed **0.004** (`0x10034284`) to the *decrease*; its caller
  (`Behavior.dll:0x1000658c`) pushes an amount of its own, 1.0, that the slot never reads (`ret 0xc`).
  **Re-read by the coordinator**, instruction by instruction, including the bounds check against 64 and
  the constant. **The increase field is written only to 0** — control: the same sweep does find the
  writers of all three neighbouring fields. So **a relation can only ever fall**: 13 hits lose an ally,
  42 inside one takt make a neutral clan hostile, and a hostile one can never rise. Implemented in a new
  `relations` module with 8 unit tests and an install test
  ([25-sensors](README.md), [31-packages](../31-packages/)).

- **Q:** [M6] How much a building weighs, for the mass a radar weighs

  **A:** closed 2026-12-05, read and
  measured, and the engine was worse than its stand-in said: **a building weighs its agent.**
  `CBuilding` loads its agent from the `bu_*` record its `FORT` record names (`Terrain.dll:0x10055e95`)
  and hands interface `0x16` to it (`0x10057cf6`), so the radar's mass is the agent's `+0x538`
  (`Control.dll:0x1000e1fe`), summed by `0x1000fac0` over `fortif.rlb`'s `fr_*` meshes and `.ndp`.
  *Measured*: every building body has density 1000, and 74 of the 76 building files weigh 75.8
  million kg or more, `mtow01` the lightest at 75,848,287 and `b_ruin` 2.3 × 10¹²; the other two root
  on `FORT` records `objects.rlb` lacks, which no mission places; all 167 placed buildings weigh.
  **This corrects the 2026-10-31 count** under *Mission 04*, 71 of 76 at 20,000 kg or more. The
  engine's weigher did not follow the `FORT` record, so every bunker and tower weighed 0 kg, its
  three signatures 0, and was on no radar; it follows it now
  ([25-sensors](evidence.md#who-the-rule-hides)).

- **Q:** [M6] Whether scenery is among a radar's contacts

  **A:** closed 2026-12-05 beside the dummies,
  read, a negative, and the engine was right: **never.** The player's list asks its radar for mask
  `0x18`, world classes 3 and 4 (`push 0x18` at `iron3d.dll:0x10090bd9`, into `ILifeSystem` slot 9),
  and the AI's for `0x10`, class 4 (`Behavior.dll:0x1002336b`), and a tree or a rock is class 10 — the
  control being the buildings and units the same masks do list. *Coordinator re-read*: both
  immediates ([25-sensors](evidence.md#the-players-target)).

### Mission 03, *The Field Base*

- **Q:** [M12] A unit marker's gap figure (the record's slot 5), its bar frame on page9, the clan's sign, and where its name, icon and bars stand

  **A:** closed 2026-09-22: slot 5 (`0x10075650`) answers 60 over the camera's distance to the unit, never below 0.3, and the gap is 44 times it; the clan sign (`icons` y 224, cell by clan) and the class icon stand right of the right bracket, the page9 frame (0, 0, 27 × 16) under the left one holds a green life bar over an orange battery bar of the unit's real fill, and the name, own clan only, stands over the left bracket (`0x10077d80`); signs and name are drawn for no nature or neutral clan (`0x10077f46`). The engine's projected-radius gap, blue box and full battery bar are gone ([25-sensors](README.md)).

### Mission 04, *Teleport*

- **Q:** [M13] The maps' contact list: the engine marks what lies in a player unit's radar range, not the list each unit's takt refills; and the scan's three signatures.

  **A:** closed 2026-10-31 for the rule, its frame queued. Computed over the 382 assemblies with a root controller against a fitted radar part (0.05, 0.7, 25) at full level, **0 go unseen**: with a shield on the least share of the range is 0.9595 at rest and the median 0.9972, the worst being the T-2 helicopter, seen to 239.9 of 250 m; under camouflage 43 stand under 0.9 at rest and 19 going, all heroes, the least 0.333, so a camouflaged hero is found at 93 m by a 250 m part. 71 of the 76 buildings weigh 20,000 kg or more — **wrong, corrected 2026-12-05**: a radar weighs a building through the agent its `FORT` record names, and 74 of the 76 weigh 75.8 million kg or more (*Damage, sensors and ownership*). **This refutes docs/35's guess** that a dummy gives off no signature: they weigh 8,025 and 74,538 kg. `Radar::sees` now runs the read test, and camouflage really hides the hero ([25-sensors](evidence.md#who-the-rule-hides)).

- **Q:** [M14] The AI's camouflage in play.

  **A:** closed 2026-12-13, read again and in the engine: every 0.96
  to 1.9 s a machine turns it on while its radar lists a hostile, none within 150 m across the ground,
  and 10 s have passed since a gun of its own last *fired* (`Behavior.dll:0x10017e70`, `0x10025009`), and
  off otherwise and as any task starts. 225 of the 259 placed machines that are no hero carry a shield,
  178 a MK1 that cuts nothing and still wears the ground. *Seen* on two of the player's wingmen in
  training mission 1, at 244.8 and 245.3 s; no enemy was found wearing it
  ([25-sensors](evidence.md#the-detection-shield-hides-all-three-and-camouflage-hides-them-again)).

## Readings since corrected

- **Was:** The radar passes over wrecks only as a guess: a target whose owner word is `0xfffe` is never
  detected.

  **Now:** 2026-09-20: **read**. `0xfffe` is what a death writes over the owner, and every reader of the word
  skips the dead by it ([27-ownership](../27-ownership/evidence.md#the-owner-word-and-0xfffe)).

- **Was:** 71 of the 76 building assemblies weigh 20,000 kg or more and the ruins nothing. The count had
  summed each component's own model, which a `FORT` record has not got, and so weighed only the devices;
  openparkan took an unweighed building for 1,000,000 kg.

  **Now:** 2026-12-05: a building weighs what its agent weighs, and 74 of the 76 are 75.8 million kg or more
  ([Who the rule hides](evidence.md#who-the-rule-hides)).

- **Was:** The target dummies of Mission 01 give off no signature (a guess of [35-hud](../35-hud/)), and
  openparkan, which has no turret on them to make them robots, took them for 1,000,000 kg.

  **Now:** 2026-12-05: they weigh 8,024.7 and 74,538.4 kg and are on the recording's radar once within its
  300 m; the engine weighs them as their chassis ([Who the rule hides](evidence.md#who-the-rule-hides)).

- **Was:** An AI machine puts its camouflage on once 10 s have passed since its fire control last handed its
  turret a target. In openparkan the hero's shield kept the camouflage up on a flat battery.

  **Now:** 2026-12-13: since it last let a gun fire (`Behavior.dll:0x10025009`), and the hero's shield drops it
  for want of power like any other ([When the AI wears it](evidence.md#when-the-ai-wears-it)).

- **Was:** No enemy's machine has been seen in the ground's texture.

  **Now:** 2026-12-20: *Interception*'s two transports and *Brute Force*'s sleeping Transformer are
  ([When the AI wears it](evidence.md#when-the-ai-wears-it)).

- **Was:** The radar module asks the clan SuperAI's slot 10 for a clan's type.

  **Now:** 2026-09-13: it asks the system areal map's `GetClanType`; the SuperAI's slot takes no clan
  ([What the AI does with it](evidence.md#what-the-ai-does-with-it)).

- **Was:** The order the behaviour's own tick issues against the best hostile contact is an attack only as a
  guess.

  **Now:** **read** in [31-packages](../31-packages/evidence/reactions.md#joining-a-fight): a task with
  reason 0, an attack.

- **Was:** The frame about a far target is made 0.1 where its scale falls below 0.025.

  **Now:** 2026-12-28: it is held to 0.025
  ([35-hud](../35-hud/evidence/target-panel.md)).

- **Q:** The building marker (`iron3d.dll:0x10034900`), beside the unit marker.

  **A:** closed 2026-12-28: read; brackets, frame, bars and name as a unit's, with one icon by its Type
  ([The unit marker's layout](evidence.md#the-unit-markers-layout)).

- **Q:** What figures a clan's map keeps for each unit, and how two of the AI's ways to choose a target weigh
  the distance against them.

  **A:** closed 2026-12-31: life whole and left, the guns' damage a second and one round's damage of each gun,
  copied from the live object at each refresh
  ([What a clan's map keeps of each thing](evidence.md#what-a-clans-map-keeps-of-each-thing)). One way takes the
  strongest contact and the other the weakest, and no unit is ever set to either
  ([The two weighted pickers](evidence.md#the-two-weighted-pickers-which-no-unit-uses)).
