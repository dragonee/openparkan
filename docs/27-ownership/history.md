# History

## Closed on this page

- **Q:** **What a pod does with a shell** (queued 2026-12-18). Whether a burnt-out building's pod fires
  and its capture callback takes it (`iron3d.dll:0x10061050`, which compares the taker's clan
  with the record's) is not followed, nor what the record's cached `+0x24`, the taker's list and
  *"Building is captured"* then make of it; the owner word keeps its `0xfffe` whatever happens, the
  setter refusing (`Control.dll:0x1000f1f0`), so a teleport stays shut
  ([Teleport in](evidence.md#teleport-in-0x8000)). The engine hands the shell's clan to
  its taker (`play.rs`, `pod_fired`), which the teleport's walk does not ask.

  **A:** **read**
  2026-12-18: it fires. Nothing on its way asks the building's life, and the pod's node carries
  0 hit points on all 21, which no hit lowers; its floor stands on all 21. The callback compares
  the taker with the record's `+0x24`, which nothing writes `0xfffe` into, so the shell's old
  clan only opens it and another takes the record: filed with the taker until its next takt,
  told *"Building is captured"*, signed with the taker's emblem, while the word stays `0xfffe`.
  openparkan handed the shell the taker's clan and now keeps the record's apart
  ([What a pod does with a shell](evidence.md#what-a-pod-does-with-a-shell)). —
  **Corrected** 2026-12-20: it never fires. The pod's node of 0 hit points copies the fraction
  of a hull the shell has lost (statuses 4 and 8, `Control.dll:0x1001130e`–`0x10011344`, on
  all 221 such nodes and no other), so its item, switched on, never steps (`0x10020900`,
  `0x10021820`); what the callback would make of a shell is read and never reached. openparkan's
  shell pod stays shut now
  ([What a pod does with a shell](evidence.md#what-a-pod-does-with-a-shell)).

- **Q:** What the game view's states 1, 3 and 6 show (`iron3d.dll:0x10062bc0`), and
  what `0x10033e40` refuses on a tower.

  **A:** Answered: the eight modes and their 8 × 8
  handler table are [39-boarding](../39-boarding/evidence.md#the-game-view-keeps-a-stack-of-modes)'s,
  40 of the 64 cells filled; mode 5 draws the building's page over the cockpit
  view with the hero handed back, and mode 6 puts the level's view state into a
  state of its own and sends the tower the same "you are driven" message a
  boarded bot gets. `0x10033e40` refuses a dead building, or one whose first
  class-1 item is missing or has no node life — which on the shipped files
  means only a tower whose turret has been shot off, since all 9 towers carry
  one with 3,500 or 6,000 hit points
  ([What `0x10033e40` refuses](evidence.md#what-0x10033e40-refuses-on-a-tower),
  [What the modes show](evidence.md#what-the-modes-show)). Still open: the record's
  `+0x54` object, whose slot 9 both handlers call with a mask and 3.


  **Q:** What `0x1007d0a0` and `0x100a5660` open for a
  generator, mine, storage or Outpost

  **A:** **read**: no screen; they are handed the unit
  that took it, and the building is selected before them, as every building is
  (*corrected* 2026-12-13, [Capture](evidence.md#capture)).

- **Q:** **What a pod opens for a unit the player drives.** The opening acts for any record of
  the player's with `+0xa2` set, not the hero's alone (`iron3d.dll:0x1006268b`), and the mode
  table has handlers from telepresence, mode 2, to a bunker's view, a building's screen and a
  tower's guns (`0x10063f30`, `0x10064520`, `0x10064310`). So a small unit driven into the
  player's own plant's pod opens the plant's screen (*derived*); openparkan selects the
  building, as the game does first ([Capture](evidence.md#capture)), and opens nothing over the unit.

  **A:** **read**: from telepresence at level 0 or 1 the plant's or research centre's screen
  (2 → 5), the tower's guns (2 → 6) and another bunker's view (2 → 4) open, each letting the
  unit go, and Esc takes it back at its level (5 → 2 `0x10064570`, 6 → 2 `0x100643b0`, 4 → 2
  `0x10063e90`); the bunker it was driven from is rolled back to; at level 2 nothing opens; a
  bot boarded on foot has no cell into any of them
  ([What the modes show](evidence.md#what-the-modes-show)). openparkan does the same.

- **Q:** A captured **building's** emblem has not been seen in a recording. That it
  becomes the taker's is *read*
  ([Capture](evidence.md#capture)), and a captured unit's is *seen*
  ([A neutral unit is taken by the hero](evidence.md#a-neutral-unit-is-taken-by-the-hero)).

  **A:** **seen**: the Large Factory of training mission 4 wears cell 6 before the
  player takes it and the arrow after, with no load between
  ([07-objects](../07-objects/evidence/camouflage.md#who-picks-an-object-meshs-material-track)).

- **Q:** What gives another clan's building its sign in a network game, where the
  game frame steps only the player's own clan's building records
  (`iron3d.dll:0x1007db57`).

  **A:** **read**: nothing does. The step is the only
  caller of the sign's setter a building has, so on each machine a building
  that is not the player's keeps the constructor's 0, or the sign of the last
  frame the player held it; units are signed on every machine
  ([07-objects](../07-objects/evidence/camouflage.md#in-a-network-game-and-after-a-load)).

- **Q:** The other four writers of a unit record's `+0xa2` (`0x1005e7e8`,
  `0x10074dbf`, `0x1007e2ad`, `0x100a2a73`).

  **A:** The briefing's end, the
  record's binding and constructor, and the briefing's start
  ([39-boarding](../39-boarding/evidence.md#the-other-writers-of-0xa2)).

- **The main teleport**
  ([above](evidence.md#the-main-teleport)):
  -

  **Q:** What a class-25 part does with the state `0x20` the power byte sets

  **A:** **read**, in [13-control](../13-control/evidence.md#a-buildings-load-group);


  **Q:** and a class-29 part with the 1 the first tick sets

  **A:** **read**, in
    [28-chassis](../28-chassis/evidence.md#what-stops-a-towers-mast-at-the-top).
  -

  **Q:** What the building's interface `0xb`, slot 16, asks about a place's node.

  **A:** **Read**: the node's stage held below its count, so a place on a damaged node of
    more than one stage is out of use
    ([Who stands in a place](evidence.md#who-stands-in-a-place)).
  -

  **Q:** What `World3D.dll`'s queue list 3 holds beyond the generators the walk
    looks for, and whether every generator on the map is always in it.

  **A:** **Read**:
    every registered object of class 3, until it is deleted, so a dead generator stays
    and refuses the hero, and only the wreck's burn kills one
    ([Teleport in](evidence.md#teleport-in-0x8000)). Whether a building's agent is registered
    beside it was not read, and changes nothing the walk counts.
  -

  **Q:** What property `0x208`, the behaviour's `+0xa64`, is named. The network
    mirror is a *guess*.

  **A:** **Read**: `bMirror`, as `Capture`'s log has it; the mode message
    with 2 and the synchroniser's `SetState` set it, and it is 0 in single play
    ([Teleport in](evidence.md#teleport-in-0x8000)).
  -

  **Q:** Whether anything sets or calls `MBehaviour`'s `pTeleFunc` (`+0xa50`).
    `Behavior.dll` only tests it; `iron3d.dll` was not searched.

  **A:** **Read**: `iron3d.dll`
    sets it to 0 on every record, through `MBehaviour`'s slot 37, and nothing sets it to
    anything else or calls it ([Teleport out](evidence.md#teleport-out-0x4000)).
  -

  **Q:** Whether a unit the player drives, and not the hero, can stand in the pod
    room and take the teleport.

  **A:** **Read**, and **measured**: any tiny or small machine can
    and does, and no medium or large one gets in at the door
    ([Taking it](evidence.md#taking-it)).
  -

  **Q:** Why the recording's hero panel dims in the pod room (408–411 s).

  **A:** **Narrowed**
    2026-12-13: not the clock. The figure's own lights give it nothing there, and elsewhere
    they are scaled by what fits the diffuse of the floor the hero stands on, which is black
    in the pod room; what does it is not read
    ([10-sky](../10-sky/evidence/colour-and-fog.md#the-scene-colour-is-a-floor-under-every-lit-vertex)).

## Closed from the queue

### Turrets, weapons and camera

- **Q:** Whether a burnt-out generator shuts its teleport for good

  **A:** closed 2026-12-18, **read at
  every step**, where it was *derived*, and not seen; the engine right. The arc's walk asks each
  generator's owner word through `IGameObject` slot 17, which answers the control system's word as
  it is (`ILifeSystem` slot 11, `Behavior.dll:0x10009290`), and sets the whole word against the
  hero's (`0x10018dce`–`0x10018dd5`), whose low word has just been tested not to be `0xfffe`
  (`0x10018d55`–`0x10018d66`); the power byte is the same walk with the teleport's owner
  (`0x10018c47`–`0x10018c55`). The setter refuses to write over `0xfffe` (`Control.dll:0x1000f1f0`),
  `MBehaviour::Capture` included, and the shell is never deleted, so it stays in queue 3 and the
  teleport stays shut. *The Last Gate* (Part 10), where the enemy sends its monster onto the
  generator, was read a frame every 5 s up to the hero's teleport at 18:20: the generator keeps
  both its flames through the fight beside it (16:40–17:35) and after, so no recording shows one
  burnt out. `mission_04s_teleport_shuts_for_good_once_its_one_generator_has_burnt_out` pins it. A
  remainder is queued: the engine hands a shell's clan to whoever takes its pod, where the game's
  word stays `0xfffe` ([27-ownership](evidence.md#teleport-in-0x8000)).
  *Coordinator re-read*: the setter's two compares with `0xfffe` at `0x1000f1f0`.

- **Q:** What a pod does with a shell

  **A:** closed 2026-12-18, read and measured, **and the engine
  wrong**: it fires, and a taker gets its record and its emblem while its owner word stays `0xfffe`.
  **Overturned 2026-12-20** by the twenty-ninth round: it never opens. The pod's node and the floor
  under it are of 0 hit points, but such nodes copy their parent's life fraction or stage
  (`Control.dll:0x1001130e`–`0x10011344`), and on all 21 pods the chain runs up to a node with hit
  points, which a shell has lost; this entry read the life change's early return and not the copy
  (Turrets, *What a burnt-out shell's turret and running parts do*, below). As it was closed:
  Nothing on the pod's way asks the building's life: `CBuilding`'s slot 13 hands every message 1 to
  its `SendMsg` (`Terrain.dll:0x10057b30`), and the only owner word it asks is the occupant's
  (`0x100574e0`); a building's death writes the word and stops (`Control.dll:0x100110ab`), so the
  time driver and the pod item's update (`0x10020900`) run on, the update stopping only on its node's
  life fraction at 0 (`0x10021820`). The pod's node carries 0 hit points on all 21 buildings with a
  pod, and such a node is never damaged: every change of a node's life goes through `0x10010f30`,
  which returns before the destroyed bit, the fraction and the stage when the clamped life equals the
  old (`0x10010fbf`–`0x10010fca`). 221 of `fortif.rlb`'s 516 nodes carry 0 hit points and none of the
  other archives' 1,399; the pod room's floor, the pod's parent on all 21, is of 0 hit points on 19
  and never hidden on the other two, and all 715 floors under the 916 hall-way vertices stand in a
  shell, where 1,476 of the 12,571 walkable faces lie on nodes a shell loses, *the control*. The
  capture callback compares the taker with the record's `+0x24` (`iron3d.dll:0x100610ad`–`0x100610c2`),
  which nothing sets to `0xfffe`, the module holding that value in its 37 compares alone: the shell's
  old clan only opens it, and another clan takes the record, filed on its SuperAI's list with no owner
  test (`ai.dll:0x10001880`), `Capture` run whole but for the word, which the setter refuses
  (`Control.dll:0x1000f1f0`), *"Building is captured"* said and the taker's emblem shown
  (`iron3d.dll:0x10033072`). The engine handed a shell its taker's clan, owner word and all, so a hero
  at a burnt-out factory's pod made it his again; it now keeps a shell's record clan apart
  (`Play::shell_clans`), and two Mission 02 tests that failed before pin it. Its remainder, what a
  shell's turret and running parts do on their nodes of 0 hit points and the engine's handling of
  such nodes, is queued
  ([27-ownership](evidence.md#what-a-pod-does-with-a-shell),
  [26-damage](../26-damage/evidence/life.md#hit-points)).

### Damage, sensors and ownership

- **Q:** The game view's states 1, 3, 4, 5 and 6, and what pods open on a generator, mine, storage or
  Outpost; also what `0x10033e40` refuses on a tower.

  **A:** closed 2026-09-20; the middle clause was
  already struck in [27-ownership](README.md) (no screen: those two calls select the building
  and make it current). The switch is the **mode stack's**, an 8 × 8 handler table at `0x10104b18`
  indexed *front × 8 + new*, **40 of whose 64 cells are filled** — there is no way into a building's
  screen from mode 1, and none from mode 5 to 6. Modes 0–4 and 7 were already in docs/39 and docs/40;
  **mode 5** (`0x10064430`) turns the outer camera off, clears the selection, **hands the hero back**,
  makes the building current and sets the level's view-state word to **1, the cockpit**, so the page
  draws over the ordinary view; **mode 6** (`0x10063fd0`) clears the driven unit, sets the word to
  **6** — of the module's 39 calls of `0x100a4f90` only the four handlers into mode 6 pass 6 — a state
  the per-frame camera update has no case for, and sends the tower's object `IGameObject` slot 13 with
  **(6, 7, 1)**, byte for byte the message the takeover sends a bot. **So entering a tower drives its
  guns exactly as boarding drives a bot's.** **`0x10033e40`** refuses on: owner word `0xfffe`; no
  `IControl`; no class-1 item; or that item's node life ≤ 0 — confirming docs/41's reading, and it is
  the third copy of a predicate the boarding and builder-beam tests also use. *Measured*: **0 of the
  30** `fortif.rlb` building controllers carries a class-1 item, so it is always a fitted part; **24 of
  the 68** building assemblies carry one — the 15 bunkers and the **9 towers** — and on all 24 it is a
  turret with life (3,500 on the 6 medium, 6,000 on the 3 large). **All 9 shipped towers can be entered
  until their turret is shot off** ([27-ownership](README.md)).

- **Q:** [M14] Which dock a refit picks (`Behavior.dll:0x10023b60`), and when its walk is over

  **A:** closed 2026-12-05, read and measured, what is left queued, and the engine was wrong on every count.
  **The pick** (`0x100156b0`) keeps a class-3 object not going up (`0x20c`), of the unit's clan or a
  clan its behaviour calls friendly (slot 53, `0x1000d4f0`), whose Type is `0x80000040`, `0x80000010`
  or `0x80000002` (`0x10015772`–`0x10015788`) — the Outpost, the factories and the generator, never a
  bunker, a tower or the large ruin. **One dock each**: the first hall-way vertex with a bit of
  `0x620` and the ground-level bit (`GetBestVertexOfType`, `0x10023cf9`); the unit's size class is
  compared with 2 at `0x10023cc6` and nothing reads the answer, so a small unit and a large one take
  the same dock. **Weighed by the walk**: the walker's own global search from the unit's place
  (`0x100364a0`), the goal's cost so far (`0x10020c05`), −1 passing a dock over, the least winning,
  and nothing asks who stands in it. **It is there** once the walker's queues are empty
  (`0x1003dd80`), wherever it stopped, not in the place's cylinder; **it ends at once** if the
  building is any clan's but the unit's own, an ally's included (`0x1002ebe5`); after 10 s it picks
  again, and full past 0.98 it walks off within ±100, then ±300. `Task_Stop` clears the walker too
  (`0x10031db0`, `0x10031e10`). *Measured*: the generator's vertex 40 (`0x10000620`) is taken and 48
  (`0x10000020`) never, and 10 models have indoor docks alone. The engine picked the nearest dock its
  size fit, and sent a small bot indoors to a bunker's; the Mission 03 test now pins the read, a small
  warbot walking past the bunker to the factory's ground-level dock. *Coordinator re-read*: the clan
  compare at `0x1002ebe5`, the unread `cmp eax, 2`, and the three Types
  ([27-ownership](evidence.md#which-dock-a-refit-picks)).

### AI, scripts, packages and economy

- **Q:** What the refit's dock pick leaves: what reads the pick object's timer at `+0x28`, the pick's
  other caller at `0x100061f9`, and what `SetTarget` accepts for the point a full unit walks off
  to

  **A:** closed 2026-12-18, **read**. The timer (the behaviour's `+0xa4`), restarted at every pick
  (`Behavior.dll:0x10023c02`), is **read by nothing**: none of the 30 calls to the module's timer
  check (`0x1004c550`) is handed it, and the control is the same sweep finding the radar module's and
  the interrupt gate's timers at `+0x28` of their own objects. The other caller is `TimeInit`, which
  runs the pick once and drops the answer, the refit's start picking again before it reads `+0x34`;
  all that lasts of it is the global search's random draws spent at init, one search a dock
  (*derived*). `SetTarget` (`0x1003bad0`) takes a walk-off point for a flyer going straight on an
  areal under it alone, and for anything else only once the global path is found from where the
  unit counts itself (`0x1003bfdf`). The engine tested the areal alone; it asks the walker's search
  from the dock's vertex now
  ([27-ownership](evidence.md#which-dock-a-refit-picks)).

### Mission 02, *The Constructor*

- **Q:** What puts the capture and the factory screen on one frame.

  **A:** closed 2026-09-21, **stale**: read in docs/27 on 2026-09-14 (`a30258c`), the day before the line was queued. The pod's callback (`0x10061050`) calls the ownership change (`0x100a48a0`), whose every branch shows System line 5039, makes the factory record (`0x100a4c02`) and joins at `0x100a4e1e` to end in the opening `0x10062630` (`0x100a4e2d`), so the line, the record and mode 5 come out of one building tick. The engine's `pod_fired` already did all of it in one call ([27-ownership](evidence.md#capture), [36-factory](../36-factory/evidence.md#how-the-screen-opens)).

### Mission 04, *Teleport*

- **Q:** Why the Teleport's map icon looks white at about 412 s, as if selected, when a main teleport's
  capture selects nothing.

  **A:** closed 2026-12-13, read and *seen*: **it is selected.** The opening
  selects any building before it asks its Type (`iron3d.dll:0x100626b1`–`0x100626ba` → `0x1007db80`),
  and the switch after it only opens nothing for a main teleport. At 410.43 s the Teleport turns from
  grey to white and the factory from white to light blue in one frame. docs/27's *selects nothing* was
  wrong, and the engine with it ([27-ownership](evidence.md#taking-it)).

- **Q:** [M13] What a building's pod opens for a unit the player drives, read and waiting on the engine

  **A:** closed 2026-12-15, re-read, **the engine wrong**, and a second bug with it. The switch is from
  whichever mode heads the stack: `0x10062bc0` calls the cell *front × 8 + new* of the table at
  `0x10104b18`, after `0x10062a40` has looked the stack over for the mode already there and rolled back
  to it, mode 4 found by its building and 2 and 3 by their unit. Row 2 holds all three
  (the coordinator read the table): 2 → 5 (`0x10064520`) lets the unit go and puts the screen over its
  own view; 2 → 6 (`0x10064310`) is 0 → 6 with the unit in the hero's place; 2 → 4 (`0x10063f30`) holds
  the command camera round the new bunker. The ways back take the unit again at its record's level
  (`0x10064570`, `0x100643b0`, `0x10063e90`), the bunker the telepresence came from being already on the
  stack. Level 2 opens nothing, its take clearing `+0xa2` (`0x10075092`), and mode 1, a bot boarded on
  foot, has no cell into 4, 5 or 6. The engine now opens all three from telepresence and Esc gives the
  unit back. **And the hero stays in the building**: it had been dropped from the building's children
  whenever any unit was driven, so a pod closed under it during a telepresence and fired again as the
  view came back, where only boarding detaches it (`0x100637ed`). Two C04 M02 install tests fail on the
  old tree ([27-ownership](evidence.md#what-the-modes-show)).

- **Q:** [M14] The places besides a dock's and a main teleport's (loading places) do not tick by the place rule yet; and whether a destroyed generator stays in `World3D.dll`'s queue 3.

  **A:** closed 2026-10-31, read, the timer's stream queued. The tick acts on `0x8000`, `0x4000`, a dock's bits, `0x8` and `0x10`, and a transport's arrival is the walker done with its place holding that building and vertex (`Behavior.dll:0x10032620`–`0x1003264e`), not a cylinder, so the engine's own arrival was right; it lacked the pass-over on a damaged node, 16 of the 47 places riding a node of more than one stage. **Queue 3 keeps a dead generator**: lists are added to at two sites (`World3D.dll:0x100057ea`, `0x100059d2`) and taken from only by `Unregister`, whose 2 callers are the delete (`0x10008887`, `0x10013af4`), the control being slot 13's 21 callers found by the same sweep; a building is never deleted for dying, so it stands with word `0xfffe` and ends the power walk. Nothing aimed kills a generator, a round not striking node 0 and a blast meeting radius 0 (`AniMesh.dll:0x1000f432`, `Control.dll:0x10010125`), 0 of 30 building controllers carrying the kill against 69 in `weapon.rlb`; the wreck's burn does, under a fifth of its total (`0x10012bdc`–`0x10012c37`) ([27-ownership](evidence.md#the-places), [26-damage](../26-damage/)).

- **Q:** What building interface `0xb` slot 16 asks about a place's node; what property `0x208` is;
  whether anything sets `pTeleFunc`.

  **A:** closed 2026-12-13, the first read since 2026-10-31. `0x208` is
  **`bMirror`**: `Capture` logs *"Capture(): bEditorMode || bMirror"* over it (`Behavior.dll:0x100090dc`)
  and a behaviour names itself *"%X Mirror"*. `pTeleFunc` has a setter, `MBehaviour` slot 37
  (`0x1000c730`), and is always 0: of 35 calls at that offset ten are on a behaviour, and both records'
  runs file 0 as number 1. The control is numbers 2, 4 and 5 of the same runs, which get functions
  ([27-ownership](evidence.md#taking-it)).

- **Q:** Whether a player-driven small unit can take the Teleport's pod.

  **A:** closed 2026-12-13, read and
  measured: **yes**, the engine right. The zone takes any object's centre (`Terrain.dll:0x10059d80`) and
  the callback compares clans alone (`iron3d.dll:0x100610c2`). The door is the limit, a sphere of 3.17 m
  at most: all 21 tiny designs fit and 136 of the 143 small, the rest six animals and a monster, no
  medium and no large. Only the hero can then go through. What a pod *opens* for a driven unit is queued
  ([27-ownership](evidence.md#taking-it)).

- **Q:** [M14] The place timer's stream.

  **A:** closed 2026-12-13, **no question any more**: the generator's
  state (`Behavior.dll:0x10063c1c`) is named twice, both in the generator, so nothing seeds, saves or
  loads it and the game itself differs each run. What the phase can move is 254 ms and a frame at most,
  over the 267 acting places of 136 of 167 buildings. The row is gone
  ([27-ownership](evidence.md#who-stands-in-a-place)).

### C03 Mission 02, *The Convoy*

- **Q:** **A unit that stands still on its way to a refit.** Seen once on the engine, 2026-10-01:
  Enemy 2's SWW-5, sent to refit at Enemy 1's dock, stops at (727, 950) for minutes

  **A:** closed
  2026-12-05, partly answered: the sighting did not come back, its mechanism did and is gone, and
  **by the read the trip could not happen.** An hour of C03 M02 on easy on the unchanged engine
  finished every refit, Enemy 2's small warbot hurt at (727, 950) walking to Enemy 1's Large Factory
  and refitted at 339 s; a three-unit variant that seemed to stand at (514, 1180) was a dead unit,
  its task frozen. Which commit stopped the sighting was not bisected. The standstill itself was the
  engine's: a walk its walker refused left it idle, and the refit's takt sent the same walk again
  every takt for ever — Mission 02's large wheeled warbot hurt at (1207.7, 654.2), with no way to
  either dock, stood 120 s of 120 — and a refit with no reachable dock now fails at its start. And a
  refit to an ally's dock ends at its first takt (`Behavior.dll:0x1002ebe5`), so Enemy 2 at Enemy 1's
  dock was never the game's: the new test has the unit make for its own generator's ground-level
  dock, refitted at 348 s
  ([27-ownership](evidence.md#which-dock-a-refit-picks)).

## Readings since corrected

- **Was:** the clan record's word after the base position is a 1-based index of the clan.

  **Now:** 2026-09-13: it is the clan's type, 0 nature, 1 player, 2 enemy, 3 neutral. It equals the
  clan's 1-based position only on 61 of the 101, because players come first and enemies second
  ([The clan word is a type](evidence.md#the-clan-word-is-a-type)).

- **Was:** of the 328 units in `UNITS/UNITS`, the monster `41_mons` fits through the Main Teleport's
  tower door with the small ones. The node sphere was taken without the monster's node 0.

  **Now:** 2026-12-13: with the node sphere read as its nodes' own spheres joined, the monster's is
  15.36 and it does not fit; 136 of the 143 small units do
  ([Taking it](evidence.md#taking-it)).

- **Q:** The hero's target field (record `+0x38`, `+4`) and what sets it.

  **A:** closed 2026-09-14: **read**. `+0x38` is the unit record's target list and `+4` in it the
  current target. The list is rebuilt from the radar's contacts, and the target is set by the
  nearest-first rule, the target keys, the right button, and a vacant vehicle selecting itself
  ([25-sensors](../25-sensors/evidence.md#the-players-target)).

- **Q:** The record's `+0x54` object, whose slot 9 the handlers into modes 5 and 6 call with a mask and
  3, left open when the game view's modes were closed.

  **A:** closed 2026-09-29: **read**. It is the object's interface `0x201`, `Wizard.dll`'s, and the slot
  writes who drives a group of its devices, 3 the player and 1 the AI
  ([40-command-mode](../40-command-mode/evidence.md#what-a-bunkers-guns-do-in-command-mode)).

- **Q:** Why the recording's hero panel dims in the Teleport's pod room, narrowed on 2026-12-13 to what
  is read of the floor.

  **A:** closed 2026-12-18: **read**. The hero is camouflaged there, and a camouflaged figure takes the
  floor's material, which is black in the pod room
  ([10-sky](../10-sky/evidence/colour-and-fog.md#the-heros-picture-in-a-pod-room)).

- **Was:** a unit capturing a building had to stop on its pod, as one in a dock has to stop.

  **Now:** 2026-12-30: it need not. The dock's rule belongs to the places a building's behaviour keeps, and that
  does nothing at a pod. The pod's own test, asked when it starts to open and again when it is open, reads only
  where the unit is ([What a dock gives](evidence.md#what-a-dock-gives),
  [The building's computer fires it](evidence.md#the-buildings-computer-fires-it)).

- **Was:** the behaviour's `+0xa4` was met in two constructors, and Enter on a neutral unit the hero cannot board
  showed a message.

  **Now:** 2026-12-30: the second of the two is `MBehaviour`'s destructor
  ([What the pick leaves](evidence.md#what-the-pick-leaves)), and the unit answers with a voice and no text
  ([A neutral unit is taken by the hero](evidence.md#a-neutral-unit-is-taken-by-the-hero)).

- **Was:** a bot sends itself to a dock for three things: its life under half, its battery under half, or more than 80%
  of its guns under a fifth. Its refit is over with life, charge and ammunition all over 98%, which was taken as
  full magazines.

  **Now:** 2026-12-31: the first is a test of six parts, *needs service*: worn running gear, a worn turret, gun,
  engine or radar send it as well. A gun without limit counts among the 80% as a full one. The ammunition a refit
  waits for is the share of guns with a fifth or more, so it leaves with no gun under a fifth and not with
  full ones. openparkan had all three as they stood here, and does as read now
  ([The three tests](evidence.md#the-three-tests)).

- **Was:** a tower without its turret begins to mend itself below 90% of its hit points.

  **Now:** 2026-12-31: at once, for the turret that is gone
  ([What `0x10033e40` refuses on a tower](evidence.md#what-0x10033e40-refuses-on-a-tower)).
