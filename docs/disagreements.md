# Where the evidence disagrees with itself

Found while these pages were being rearranged, on 2026-12-29. In each case two passages say
different things and nobody has settled which is right, so both were left as they stand. The page
for people says the likelier one, or leaves the figure out.

**When you settle one**, correct the evidence, put the old reading in the subject's `history.md`, and
take the line out of here.

## Where the engine may be wrong

These three were checked against the game's code, and the engine has not been changed.

- **An unarmed unit told to attack.** The game skips the test for having a weapon when the attack
  comes from an order (`Behavior.dll:0x10026fe3`, `0x1003441a`). The engine ends any attack of an
  unarmed unit (`Task::Attack` in `engine/crates/parkan-sim/src/behaviour.rs`).
- **The command camera's zoom.** The game takes 0.1 off the field of view while it is above 0.2, with
  nothing to stop it going past, so it ends at 0.14 rad, about 8° (`iron3d.dll:0x10037b84`). The engine
  stops at 0.2, about 11° (`engine/crates/parkan-world/src/command.rs`).
- **The charge of the animals' guns.** The evidence and [stand-in M9](../engine/STAND-INS.md) say it
  stays at 0 for ever. The gun's constructor writes 1 (`Control.dll:0x100218ee`), and the places cited
  for the 0 are in another object's constructor. The engine shows the bar full, which would then be
  right, and not a stand-in.

## [03-terrain](03-terrain/)

- **Water.** `Terrain.dll:0x1002b8a0`: the evidence says the microtexture's item copies the liquid
  item's +0xf0 block; the code there copies 24 dwords at +0x130. Needs a re-read.
- **Drawing/file.** The ground's own texture repeats every 170 to 256 units (drawing) or 70 to 513
  depending on the map (file).
- **Building-sites.** "Replacing face #%d": the outline says a cut face's pieces are written over
  the deleted faces' slots; the linking section and drawing.md say that log is for copied neighbours
  and new faces go into free slots.

## [07-objects](07-objects/)

- **Meshes.** A robot's internal parts "are drawn" (meshes) or "only visible from inside" (files).
  Pieces with a second damage block: 135 or 145. The face visitor's two callers "both inside the
  segment hit test's node visitors", but `0x100106a4` is in the point-inside test. "The bridges,
  ruins and the Outpost have no inside", yet fr_b_ruin has 2,478 interior triangles.
- **Materials.** "all 905 name a texture" against two flags-0 materials that name none; 15138
  batches here, 15153 elsewhere; "3140 of the 3143 references from a wear" are flags 2, but 140 more
  at flags 4 and 10 at flags 8; "no material above class 5 has a second track", against the two sign
  materials with eight; the buoy's (1.0, 0.24, 0.24) and the lightmap formula add the scene colour,
  which the page says the shipped game never does.
- **Camouflage.** "every sighting of a clan's own cell is on a fresh start", but Tricky Tellus
  mission 3 was not checked for loads; the hiding window: "the 10 s after a fight goes quiet"
  against guns still for 10 s first; the box's colour (19, 18, 8) or (19, 18, 9).

## [10-sky](10-sky/)

- **Colour-and-fog.** The hero's figure on the stair: x 0.83, 0.48, 0.61 in one table, medians of
  about 0.88, 0.78, 0.65 in the other; in the chamber "x 0.77 on all three" against a median green
  of about 0.91 (its brightest green is capped at 255); C02 M04's fog colour (107, 172, 25) against
  a check that works from a green of 169.
- **Dome.** "all four of its draws" and "five draws" about the same pass; 10 day: the lens flare's
  formula makes the largest disc a quarter of the screen across, the text says an eighth.

## [11-effects](11-effects/)

- **Particles.** The level section works its distances at a field of 1.7, which it says is only the
  reflection camera's starting value; the hero's is 1.3.
- **Sounds.** The breath: "found at every start" (2026-09-15) against "only 3 to 9 of the 22 starts"
  by plain correlation (2026-12-18). Perhaps two methods.
- **Running.** Explosion sizes by suffix (_l 2, _m 3, _b 4) against Mission 01's explode_aim_L 15
  and explode_aim_S 5.5. The rule may be for lower-case suffixes only.
- **Sprites.** A lamp "lights nothing" by day, yet f_smalllight_y_1_8's light is listed as still on;
  the count of draw calls finds one that reaches an effect manager and then a second it "read past";
  "5 halve" lists a bolt going from 1.5 to 0.5.

## [15-behaviour](15-behaviour/)

- **Designs.** Equal scores: "The sort" says its exchanges alone order them, "Enm1's builds" says
  equals stay in the store's order.

## [16-research](16-research/)

- "277 items cost nothing: they are what you start with", but 1,318 free items start out waiting
  over the 29 trees. "Eleven researches run long enough to fit a line": the table has eleven
  stretches of nine researches. The history calls the 0.40 stretch of Part 6 the Large Factory's
  research; the evidence table has it as the Medium Research Center RC-30.

## [23-economy](23-economy/)

- **Ore.** Its table gives a Warehouse no power use; the profile table in its evidence gives
  prof_storage 1.
- **Mission-03.** The Power section counts four Energy dips in the recording, the build table lists
  five. Every stand at the corner lasts 0.75 s in the 600-walk count, but an earlier sample of 43
  has one of 0.98 s. Comments on the two transport tests in parkan-world/tests/install/base.rs still
  give older timings.
- **Ore / 36.** With no free CPU a factory refuses the order "and a voice tells the player" (23), or
  is silent (36). The voice's site, `iron3d.dll:0x1005ee43`, is reached only in modes 3 to 5 with
  the panel on page 5, so it looks tied to the open factory page. Needs a re-read.

## [24-motion](24-motion/)

- **Buildings.** The table of how far ramps would push the hero uses his agent sphere (2.18); what
  is pushed out is his node sphere (1.59).
- **Buildings.** Mission 02's side door: one passage says the recording does not show whether the
  shot or the approach opened it, another that he shot it at 94.5 s; his walk out ends at 166.5 s
  but he stands at the door until 167.3.
- **Buildings.** C02 M04's plateau tower is fr_m_tower, "Light Tower"; one passage also says "Small
  Tower".
- **Speed.** "the wheeled and tracked chassis follow the slope and the rest stand upright" against
  its own counts (Large Walking, Tiny Spider, two animals).
- **States.** A new machine's first state: "plays the path to the cheapest anchor" and "the first
  state it plays is that anchor".
- **Ground.** Dust: "a wheeled or tracked chassis", but three of the nine listed are walkers.
- **Driving.** The evidence says the local path generator answers 0 while it waits for a booked
  vertex; in the code both checks for a booked place go to `Behavior.dll:0x1003a453`, which answers
  1. Needs a re-read.
- **Driving.** Mission 04's helicopter without the lean: 198.9 s at the median of 150 draws in one
  passage, 209.2 at the median of 60 in another.

## [26-damage](26-damage/)

- **Hits.** "four guns' blast is 15 m or more" against ba_b_04/05 (15 or 20 m, which 29 gives guns)
  and the bp_b_02 bomb at 45 m. The tower case: "no round or blast of the mission does more than
  680" against lasers up to 750 and the tower's own flamers 790. A hit is "queued on the object that
  exploded" in one place, "in the target's own queue" in another. `Ngi32.dll:0x10037220` holds about
  -1.2e-37, not 0.0; the SSE build reads only `0x10037224`, which is 0.0.
- **Wrecks/life.** Never-hidden nodes: 60 on the 33 bu_* records, 56 on the 30 building meshes with
  a damage table (probably two bases).
- **Life.** Invulnerability cites the byte at +0x5ac; hits and 13 say +0x5b0 (probably the same byte
  counted from the interface at +4). "Nobody repairs anybody else" calls `Control.dll:0x1000d212`
  and `0x1000d2f9` "collision"; the ledger names the function round them as a round meeting a bubble
  or a face.

## [27-ownership](27-ownership/)

- A capturer "must stop on the pod" (derived) in the dock section, but the pod reads position only,
  not speed (read). "every one of the 25 pods" against 21 buildings with a pod.
  `Behavior.dll:0x10004100` is called a constructor's, but lies in the same function as
  `0x10004144`, called the destructor's. Enter on a neutral unit that can't be boarded: "a message
  is shown" or a voice.

## [28-chassis](28-chassis/)

- `Behavior.dll:0x10035aa0` "the constructor of a class with a table of its own" is a destructor in
  the code; `Control.dll:0x10027110` is listed among constructors but looks like the turret
  component's destructor. Two-word calls through +0x20: 84, 86 or 80. Fitted parts and clips: 3,828
  or 3,832. Flag 1 is on "the four belts of the M-42t and the L-42t", but the suspension table puts
  the L-42t's on the node each belt hangs from. "Five chassis" have the second store, four named
  here (the fifth is the S-6f).

## [29-weapons](29-weapons/)

- **Guns.** The gun with the most shots in its capacitor: e_tur_bb_11 (guns) or e_tur_bt_11
  (history). The eleven enemy variants "repeat the player's numbers", but _PumL has 200 damage
  against LPumL's 1,300. firing.md: every guided gun has a lock; rounds.md: 17 of the 20 seekers do.
- **Ai-fire.** A 70 m/s missile scores fully only to 35 m and nothing past 142, against "every bm_*
  missile scores 1.1 at any distance". The raid's launch range: 410-432 m (24 draws) with the
  recording's 405 "at the near end", though it lies outside it.
- **Ai-fire.** "both waits are divided by the difficulty value at `0x1001b5ec` and `0x1001b650`":
  only the second divides. "from the go and attack tasks at `0x1003be2f` and `0x1003c2b1`": those
  are inside MWalker::SetTarget and AppendTarget.

## [30-turrets](30-turrets/)

- 63 camera components here, 61 cameras in 13 (perhaps two bases). "39 reachable turrets and none of
  the six": 44 turret files are not free, so five paid ones are also unreachable, unnamed. "Across
  all 458 assemblies the turret decides the Type", but only 372 robots carry a turret.

## [31-packages](31-packages/)

- **Reactions.** Mission 03's flyers are sent when objective 4 completes (evidence) or objective 3
  (history). The table of what each task answers to a hit leaves out refit and upgrade, which both
  answer 0 in the code (`Behavior.dll:0x1002e710`, `0x10033200`).
- **Orders.** "the 58 scripts name orders 318 times", but its two main sources make 321 and its
  table 372. Follow me's target: the commander's logic id in the menu table, the driven unit's in
  the wingman section and openparkan's tests.
- **Tasks.** "in play an escape follows every capture" does not fit the Mission 04 recording, where
  the helicopter goes straight from the factory to the Research Center. Letting a robot go on a part
  of a building with no hall-way point: "gets no escape", against "any idle unit on a building gets
  one". Mission 04's opening escape: 24 driving has the 2026-12-27 figures (39.5 s median), here all
  150 runs are at 41.0 to 46.5 s (2026-12-28).

## [32-builder](32-builder/)

- "every first building but the mine fits in the 2,000 a builder carries", but the cost table has
  the first mine at 540. "The ruins and main teleports, which nothing builds", but MainTeleport is
  one of the twelve schemes a builder can put up, at 395 ore.

## [34-progression](34-progression/)

- **Missions.** Mission 04's flyer: 68 km/h by the designer, "its design's 58 km/h" in the Route
  passage. How far an idle unit reaches: 500 m in one Convoy passage, 1,000 m in another and in the
  flyer section. The second raid's timer in Part 6.5: 22:08-22:33 or 22:09-22:34.
- **Objectives / 27.** The event dispatcher `ai.dll:0x10005d70` "does nothing while a handler is
  running" (27) or writes the unit's id into dCurrentSender first (34, 15). 34 sound: the theme is
  handed to the sound server at mission load and again after a briefing; 21 says none plays until
  the briefing ends; neither says what keeps the first silent.

## [35-hud](35-hud/)

- **Target-panel.** "only a distance above 0 is shown", yet "0 m" is seen at a few metres. The
  hero's radar: the 4% rim as 8 m (a 200 m radar), 250 m in the same section, 300 m on Mission 01 in
  the history. Mission 04's icons: the factory's at 117.8 s or "from 120", the research centre's at
  124.5 or "from 128". Selected warbots' route in Part 9: on the commander's map (evidence) or the
  cockpit's (history).

## [38-designs](38-designs/)

- A clip's blast "over the 58 clips": 44 + 14 + 6 add up to 64.

## [39-boarding](39-boarding/)

- The L-2f's node sphere: 11.84 in a 2026-09-22 answer in the history, 11.65 in the evidence and 24.

## [40-command-mode](40-command-mode/)

- The view after the hero's loss (`iron3d.dll:0x100a4e50`) looks along the hero's own x axis, his
  right (40), or "facing as the hero faced" (26 hits and the ledger). The bunkers page pushes mode 4
  "while in mode 3" (40 evidence) or in 4 or 3 (41, and the code). "the system cursor" in one item,
  the game's own cursor in the rest.
