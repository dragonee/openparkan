# History

## Closed on this page

- **Q:** What view state 4 and the second camera at `+0x68` are for: its update runs
  only in a network game or with the level's `+0xaf5` set, and nothing read
  here sets that state.

  **A:** **Read**: six sites set it — the hero's loss, a level
  with no hero and a lost network session through `0x100a4e50`, the auto-demo's
  set-up and its director, and Alt+D with `DEBUG_KEYS_ON`, the one writer of
  `+0xaf5` (`0x100719c6`). **In single play it is the view after the hero is
  lost** (`0x10075612`): the hero's own matrix, 16 over the highest surface
  under it (mask `0x41a`), looking along the hero's x axis, and still, its
  update not running, in [View state 4](evidence.md#view-state-4-the-second-camera).

- **Q:** The four globals `0x1010bf7c`–`0x1010bf80` the transitions clear, and cursors
  7 and 8 (`0x10104148`), which stop the edge turns and cut the draw.

  **A:** **Read**: the left button's held flag, moved flag and stamp, and a byte
  nothing reads; every transition into a command view clears them, so a press
  made before it grows no band ([The press held down](evidence.md#the-press-held-down)).
  Of the cursor state setter's 27 calls one stores 7, the band (`0x100714bf`),
  and one 8, the Build row's ghost (`0x10079e74`); under the band the edge
  flags keep what they held ([The cursor at an edge](evidence.md#the-cursor-at-an-edge-turns-and-tilts-it)).

- **Q:** What interface `0x201` slot 9 with (`0x20`, 1) does to the bunker left for
  another view or for telepresence, and whether its guns fire on their own
  while command mode is up.

  **A:** **Read**: it gives the Wizard's word `+0x20c` —
  the turret, the guns, the arms and the fight module — to the AI, and (6, 7, 0)
  the Wizard's mode, the pair every exit from a tower's *Manual* sends
  (`0x100640ab`–`0x100643eb`). No handler into mode 4 sends a bunker anything,
  and `CreateObject` makes every object in the AI's mode (`World3D.dll:0x10007db3`),
  so a bunker's guns are its AI's all through command mode and after, in
  [What a bunker's guns do in command mode](evidence.md#what-a-bunkers-guns-do-in-command-mode).

- **Q:** The display's slot 12 that decides whether the system cursor is shown.

  **A:** **Read**: `services.dll`'s display answers its `+0x4fe`
  (`0x10004c10`), which `iron3d.dll` sets from `Iron_3D.ini`'s
  `FORCE_SOFTWARE_CURSOR` read as 0 (`0x10061534`), held to 0 unless the
  chosen Direct3D driver reports `DDCAPS2_CANRENDERWINDOWED`; the install's
  file sets 1, so the game draws its own cursor, in
  [The display's slot 12](evidence.md#the-displays-slot-12-the-system-cursor).

- **Q:** What Alt+F toggles with `DEBUG_KEYS_ON` (`0x10059d30`, `0x100717e3`).

  **A:** **Read**: a debug monitor. Alt+F flips the first byte of an object made only
  with `DEBUG_KEYS_ON` (`0x1010b5cc`, `0x1005cbef`), and the byte has two
  readers among the accessor's 11 calls: Alt+F's own and the game's draw
  (`0x10060bea`). With it set, the draw lays green text from (5, 460) upward:
  the network's bytes a second, six counts (objects, buildings, bots, bullets,
  cameras, research trees), the current and average frame rate, then the view
  state's, the `CState`'s and the mode stack's names. Nothing else in the game
  changes, in
  [Alt+F: the debug monitor](evidence.md#altf-the-debug-monitor).

- **Q:** What the other keys under `DEBUG_KEYS_ON` do, found by the sweep that closed
  Alt+F: the character handler's D, which toggles `all_map`, and I, O, P and `[`,
  which call `Behavior.dll`'s `PressDebugKey`.

  **A:** **Read** 2026-12-15: the table has
  W as well, and the key-down handler has Scroll Lock. D marks every unit and
  building on the map, its switch letting the two map routines skip the clan-sight
  test (`0x10034833`, `0x100776ed`). W draws the scene in wireframe on black
  (`Terrain.dll:0x10084a88`, `0x10081c1e`). Scroll Lock locks the keyboard
  (`World3D.dll:0x10010f04`). `PressDebugKey` (`Behavior.dll:0x10002fa0`) flips
  `Behavior.ini`'s and `ArealMap.ini`'s draw switches: I steps `ShowVectors` and
  `ShowMessage`, O `NoZBuffer` and `HallWay_NoZBuffer`, P `ShowAreals`, and `[`
  `Areal_NoZBuffer`. Their vectors and areals are drawn only by a pass the game runs
  with the key set (`0x10060a86`). The game's `+0xea` has ten readers, all listed,
  and the sweep finds Alt+D's and Alt+F's among them. The install sets the key
  nowhere, and the engine needs none of it, in
  [The other debug keys](evidence.md#the-other-debug-keys).

- **Q:** The following camera's distance logic in mode 3

  **A:** **read**, in
  [An HQ's command mode](evidence.md#an-hqs-command-mode-mode-3). Still
  open: the two attached positions (`+0x3c` 30 above, `+0x40` 90 above) that
  the move routine takes first.

- **Q:** Whether the key-down binding 735 or the character handler's Esc comes
  first

  **A:** **read**: the handler, which is the game listener's key-down handler
  (slot 0, `0x10070db0`), is asked first, and the key-down reaches the bindings
  only when no listener takes it (`0x100a0eb8`, `0x100a0fe5`), in
  [Input](evidence.md#input). Mission 04's recording peels the map and
  the page back one Esc at a time (*seen*).

- **Q:** What telepresence's auto-driver levels 1 and 2 hand to the AI

  **A:** **read**:
  level 1 the walk, level 2 the whole unit, fire and shields included
  (`0x10074ff0`, `Wizard.dll:0x10003890`), in
  [Telepresence](evidence.md#telepresence-mode-2).

- **Q:** Telepresence's remainder: where a bot's auto-driver level is kept between
  takes; that a level 2 reached by the key leaves the camera the player's; the
  AI's repair decision and hit reaction at levels 1 and 2

  **A:** **read**: the
  level is the unit record's `+0x9c`, 0 from its bind, written only by the
  panel's buttons, Y (in modes 1 and 2) and an HQ's 3 → 1, and boarding takes a
  bot at whatever it holds (eight writers of 64 stores, `0x10074dd2`,
  `0x100637c0`). A 2 reached by Y keeps the camera and group 0 the player's; one
  after a letting-go does not. At 1 and 2 the unit's takt runs: the repair
  decision switches the repair system through no word of the Wizard's
  (`0x10019a80`, `0x100067c1`), and a hit asks for its attack at every level
  (`0x100064b0`), in [Where the level is kept](evidence.md#where-the-level-is-kept)
  and [What the AI does at levels 1 and 2](evidence.md#what-the-ai-does-at-levels-1-and-2).


  **Q:** Still open: which units the bind's let-go reaches, by their object id's third
  byte against the level's `+0xad4`.

  **A:** **Read**: the third byte is the player
  number `World3D.dll` files the object under (`0x100055f0`, `0x10007860`), and
  `+0xad4` the level's own, `GetNetPlayerNum`'s, which is the player's clan too
  (`0x1005cbd4`, `0x1005cbe1`); this machine files what it makes under it
  (`ArealMap.dll:0x10015dc9`), so in single play the bind lets every unit go,
  all 249 the 22 single-play missions place, in
  [Which units the bind lets go](evidence.md#which-units-the-bind-lets-go).

- **Q:** What mode 2 does when its unit dies

  **A:** **read**: the unit record's removal
  rolls the stack back in modes 1, 2, 5 and 7 (`0x100755a9`, table
  `0x1007563c`), so telepresence ends with its unit, back to the command view.

- **Q:** **r, the unit record's `+0x98`**, which sets an HQ camera's follow distance at
  8 r: the bound's seventh float, but whether a unit's object keeps its
  chassis mesh's cylinder or a bound worked out over its parts was not traced.

  **A:** **Read**, and **measured**: a bound worked out over its parts. The mesh joins
  every part's header box into one, a hung part's turned by its first node and
  put at its socket, and stands a cylinder along the box's longest side, as
  wide as half the diagonal of the face across it
  (`AniMesh.dll:0x10009941`–`0x10009e47`); r is that radius. The routine has run
  over all the parts before `AddObjectToGame`'s message 1 binds the record
  (`World3D.dll:0x100080a9`, `0x100082ea`). r is 1.449 on Mission 01's hero,
  6.649 on Mission 04's HQ — 53.2 m for its camera — and 8.868 on the L-2f, and
  it is the chassis header's own cylinder on 10 of the 148 unit models placed.
  One figure serves the HQ's camera, the outer camera and the right button's
  ray, in
  [r, the unit record's `+0x98`](evidence.md#r-the-unit-records-0x98).
  The two stand-ins it replaces were the chassis sphere's 61.2 m and the
  chassis box's half-diagonal 1.47. The hero's recording does not tell 1.47 from
  1.449. The HQ's does tell 61.2 m from 53.2: the lifted camera shows the HQ's
  top at y 337 at 53.2 m and 295 at 61.2, and the recording has it at 345.

- **Q:** **What happens when an HQ is lost in its own mode 3**: nothing read rolls the
  stack back.

  **A:** **Read** for an HQ the hero boarded: the game frame's test of
  the boarded bot rolls the stack back to mode 0 once the HQ is gone or its
  turret's body is shot off (`iron3d.dll:0x1005eacf`,
  [When the HQ is lost in mode 3](evidence.md#leaving-an-hqs-view)).

  **Q:** Still open for an HQ whose
  view was reached from a bunker's: nothing read rolls the stack back.

  **A:** **Read**
  2026-12-13: the walk that finds the HQ dead lets the camera go and hands the unit
  to the stack's own removal (`0x1007d506` → `0x10062830`), which rolls the front
  back one mode whatever it is, so the bunker's view comes back
  ([When the HQ is lost in mode 3](evidence.md#leaving-an-hqs-view)).

- **Q:** Why *LWC-1 Comm. Center* reads *[no order]* in its cockpit at 160 s, after
  *[standing]* in its command view at 94 s: whether taking a unit at level 0
  clears its order, or the player ordered it again unseen.

  **A:** **Read**, and *seen*,
  2026-12-13: the take clears it. Esc's 3 → 1 takes the HQ at level 0, its
  behaviour's movement flag turns over, and the mode setter empties the order list
  and the task stack (`Behavior.dll:0x1000689f`–`0x100068b4`). The HQ had been
  *patrolling* since 92.5 s, not standing, and still was at 158 s
  ([A take empties the order list](evidence.md#a-take-empties-the-order-list)).

## Closed from the queue

### Turrets, weapons and camera

- **Q:** Which bound the unit record's `+0x98` is: where the right button's ray starts ([M6]), an
  eighth of how far an HQ's command camera rides behind it ([M13]) and the outer camera's r
  ([M14]) — three stand-ins on one float, taking it as 0, the chassis sphere's radius and the
  half-diagonal of the chassis's box.

  **A:** closed 2026-10-10: **the radius of the cylinder the
  unit's mesh stands in the box of all its parts.** It is the seventh float interface `0x18`
  slot 12 hands the bind (`iron3d.dll:0x1007e5c8`–`0x1007e5d6`, `AniMesh.dll:0x100146a0`), the
  mesh object's `+0x14c` (the store at `0x10009e47`, re-read by the coordinator). One routine,
  `0x10009510`, works it out from the box it joins at `+0x54` out of every part's stream-2
  header box, a hung part's corners turned by its first own node and set down at its socket
  (`0x10009941`–`0x10009ac0`): the cylinder lies along the box's longest side — z unless x or
  y is strictly longer, x over y on a tie — between the middles of the two end faces, and is
  half an end face's diagonal across. The header's own cylinder is copied for part 0 as the
  mesh is made and does not last: the routine runs again after each hung part (`0x10007261`)
  and at each attach, both before message 1 binds the record.
  - *Measured*: the hero **1.449** (a box of 1.502 × 2.478 × 3.372, along z), Mission 04's HQ
    **6.649** (8.948 × 13.111 × 9.837, along y), the L-2f 8.868. Over the 148 placed unit
    models it is the chassis header's own cylinder on 10. The control for the shape: on all
    435 mesh headers the authored cylinder has this shape about its own box, along the longest
    side on 163 and the shortest on 272.
  - **It corrects this queue's 61 m.** The Mission 04 line had the recording favouring the
    chassis sphere's 8 × 7.653; that was read off the HQ's width in the frame, which does not
    tell 53 from 61. Its height does: settled from 79.33 s to 80.73 s the HQ's top is at y 345
    of 720, where the read's own camera rules put it at 337 for 53.2 m, 295 for 61.2 and 439
    for 38.7. *Seen* by the coordinator: the engine's command view at 80 s beside the
    recording's at 80.5 s, the HQ's width and foot and the rocks behind it in place, its top
    within about ten pixels. The hero's 1.449 lies inside the 1.3 to 1.5 m its recording gave.
  - **The engine was wrong in all three places**, and one figure serves them now; the pick's
    margin, the record's `+0x94`, which stood under *Read since*, went in with it. Four rows
    are gone ([40-command-mode](evidence.md#r-the-unit-records-0x98),
    [30-turrets](../30-turrets/), [25-sensors](../25-sensors/)).

### Mission 03, *The Field Base*

- **Q:** [M12] Whether the character handler sees Esc before its binding leaves command mode

  **A:** closed 2026-09-22: the window routine (`iron3d.dll:0x100a0e30`) hands a key-down to the listener chain before the bindings in every view state but 0, and the game's listener's slot 0, `0x10070db0`, is the **key-down** handler (`WM_CHAR` goes to slot 2). Esc peels one thing a press — objectives, placement, a message box, the wingman menu, the game menu, then in state 2 the map and the page — and only then does 735 leave. The engine peeled placement, map and page in command mode only; it now follows the whole order in every view ([40-command-mode](evidence.md#input)).

- **Q:** What view state 4 and the second camera at `+0x68` are for; cursors 7 and 8; the globals `0x1010bf7c`–`0x1010bf80`; the display's slot 12, which picks the system's cursor over the software one.

  **A:** closed 2026-09-29, all four. **View state 4 is the level's second camera**, set from six sites: the hero's loss (`0x100a4e50`, from the unit record's removal `0x10075612`), a level with no hero (`0x100a3da8`), a lost network session (`0x1005fb05`), the auto-demo's set-up and director (`0x100a2971`; `0x1002c673`–`0x1002caa7`), and Alt+D (`0x100719be`) under `DEBUG_KEYS_ON`, which the install's `Iron_3D.ini` does not carry — the one writer of `+0xaf5`. In single play it is the view after the hero dies: the hero's matrix, lifted to 16 over the highest surface under it (mask `0x41a`), looking along its x axis, and still, since its update needs a network game or `+0xaf5` (`0x10037a70`). **Cursors 7 and 8**: of the state setter's 27 calls one stores 7, the band (`0x100714bf`), one 8, the Build row's building (`0x10079e74`); under the band the camera keeps the edge flags it held (`0x10037a8f`, `0x10037c52`). **The globals** are the left button's press — held `0x1010bf7c`, an unread byte, moved `0x1010bf7e`, stamp `0x1010bf80` — cleared by all eleven transitions into a command view. **Slot 12** is `services.dll`'s display byte `+0x4fe`, set from `FORCE_SOFTWARE_CURSOR` read as 0 and held to 0 without `DDCAPS2_CANRENDERWINDOWED` (`Ngi32.dll:0x1000552d`); the install sets 1, so the game draws its own cursor, as the engine does. The engine was wrong on three — it kept the dead hero's eye, re-read the edges under the band and kept a press across a transition — and all three are fixed; Alt+W, C, B, R and P turn the commander's page in a command view (table `0x10071a08`), now too ([40-command-mode](evidence.md#view-state-4-the-second-camera)). The `.ani` system cursor stays a stand-in for a setting of 0.

- **Q:** What interface `0x201` slot 9 with (`0x20`, 1) and message (6, 7, 0) do to a bunker left for another view or for telepresence.

  **A:** closed 2026-09-29: **nothing new — they say again what already holds**. `0x201` is the unit's Wizard; slot 9 with (`0x20`, 1) gives word `+0x20c` (turret, guns, arms, builder and the fight module) to the AI, and (6, 7, 0) sets the Wizard's mode to the AI's. Every exit from a tower's *Manual* sends the same pair, and the four entries into mode 6 send (`0x20`, 3) and (6, 7, 1) — the only four sites of the ten in the mode handlers that push 1, the other six pushing 0. Nothing on the way into mode 4 sends a bunker anything, and `World3D.dll`'s `CreateObject` sends every object (6, 7, 0) as it is made (`0x10007dae`), so a bunker's guns are its AI's while it is the command view's building, during telepresence and after it is left. The engine was right; an install test now pins the bunker firing in all three ([40-command-mode](evidence.md#what-a-bunkers-guns-do-in-command-mode)).

- **Q:** [M12] What telepresence's auto-driver levels 1 and 2 hand to the AI

  **A:** closed 2026-09-22: the takeover (`0x10074ff0`) writes the unit's `Wizard.dll` words through slot 9. Level 1 hands the AI the walk alone (`+0x200`), and the turret, guns, shields, sensors and engines stay the player's; level 2 hands it `+0x200`, `+0x20c` and `+0x208`, sends mode 0 so the rest follow, and clears `+0xa2`. The engine had the player drive the unit whole at every level; it now runs the AI walk at 1 and 2 and the fight at 2, pinned on Mission 03 ([40-command-mode](evidence.md#telepresence-mode-2)). Left: [below](README.md).

- **Q:** [M12] Telepresence's remainder: where a bot's auto-driver level is kept between takes; that a level 2 reached by the key leaves the camera the player's; the AI's repair decision and hit reaction at levels 1 and 2.

  **A:** closed 2026-09-28: the level is the unit record's `+0x9c` and stays there between takes — the take reads it (`0x10075027`), letting go writes nothing, and of 64 stores through `0x9c` in `iron3d.dll` eight reach a unit record, the panel's and the key's among them (the control). Boarding writes no level, so a bot left at 2 by its page is boarded at 2; Y works only in mode 1 or 2 (`0x10072645`). A take at 2 writes neither `+0x210` nor `+0x214`, so a 2 reached by Y leaves the camera, radar, seeker and repair the player's, and a 2 after a letting-go the AI's. At levels 1 and 2 the unit's takt runs: its repair decision switches repair through no Wizard word (`Behavior.dll:0x10019a80`, `0x100067c1`), and a hit asks for its attack at every level (`0x100064b0`). The engine kept one level for the play and dropped every hit on a driven bot; the level lives on each bot now, and repair and hits reach it ([40-command-mode](evidence.md#where-the-level-is-kept)). Left: [below](README.md).

- **Q:** [M12] Telepresence's last part: which units the bind's own let-go reaches, by their object id's third byte against the level's `+0xad4`; and a hit on a bot driven at level 0, which the game gates at once, leaving the attack on the stack for the letting-go, and the engine at the behaviour's first takt after it ([40-command-mode](evidence.md#what-the-ai-does-at-levels-1-and-2)).

  **A:** closed 2026-09-29: an object id's third byte is the player number `World3D.dll` files the object under (built at `0x100055f0`, read back by `GetIGObject`, `0x10007860`); the game stores `GetNetPlayerNum`'s word in both `+0xad4` and `+0xad0`, the player's clan (`0x1005cbd4`, `0x1005cbe1`), and `CreateObjectFromScheme` files units under that same number (`ArealMap.dll:0x10015dc9`). In all 22 single-play missions the hero is clan 0, so **the let-go reaches every unit**: all 249 placed units — 55 of the player's clan, the 22 heroes among them, 144 enemy, 28 nature and 22 neutral — and whatever a factory makes; only a network game's mirrors come under another number. The engine's default already matched. The level-0 hit waited for the first takt after the letting-go; it is now gated as it lands (`Behaviour::hurt_now`), the attack waiting on the stack — **for nothing, corrected 2026-12-13**: the letting-go empties the stack and the attack with it (*Mission 04*) — and the stand-in is gone ([40-command-mode](evidence.md#which-units-the-bind-lets-go)).

- **Q:** Whether the HQ camera's ride holds while an HQ patrols

  **A:** closed 2026-12-15, read, **the
  engine right**, and **a premise of this queue corrected**: the ride's test is Mission 04's HQ
  (`tut4_hq.dat`), not Mission 03's. The mode-3 follow (`iron3d.dll:0x10037e00`) takes its figure from
  the HQ's kind-2 matrix every update (`0x10037e3d`–`0x10037e6e`) and reads nothing else of it, not its
  heading, its order or a patrol's leg; the yaw is the camera's own and the move reads only r
  (`0x100382e9`), so a patrol carries the camera as a go does, lagging only when the HQ moves more than
  3 m on an axis between two updates, which is then chased at the ramped 125 m/s. **The 14 m was the HQ,
  not the camera**: on the engine of 2026-09-29 the patrolling HQ jumped 14.8 m in one tick, and the
  camera closed it in 20 frames by the read's rule; bisected over 154 commits, the jumps went with
  `b3adbc9` (10.9 m to 3.7) and `c16c443` (to 0.24). The test now runs 600 frames of the go and 1,800 of
  the patrol, over 60 m, and holds the camera within 3 m, where the engine keeps it within 0.2; it fails
  on `f438a8e` at 4.4 m. The recording's HQ reads *[patrolling]* from 92.5 to 157 s but its icon keeps
  its place from 120 to 150 s, so the ride is not seen through a patrol
  ([40-command-mode](evidence.md#an-hqs-command-mode-mode-3)).

- **Q:** What Alt+F toggles under `DEBUG_KEYS_ON`

  **A:** closed 2026-12-15, read: **a debug monitor, and
  nothing else**. Alt+F (`iron3d.dll:0x100717de`–`0x1007181c`) flips the first byte of an object kept at
  `0x1010b5cc`, made only with the key on (`0x1005cbef`), hidden at first, and loading six switches from
  a `debugmon.cfg` the install does not have. Its accessor `0x10059d30` has 11 calls and its address is
  never data (the coordinator counted both); the byte's two readers are Alt+F and the game's draw
  (`0x10060bea`–`0x10060c69`). It draws green text upward from (5, 460): a network game's bytes a
  second; the counts of objects, buildings, bots, bullets, cameras and research trees; the frame rate now
  and on average; the view state by the game's own names, 1 TURRET, 2 HQ, 3 OUTER, 4 SPECTATOR, 5
  BRIEFING and 6 BUILDTURRET (`0x1005a810`); and the `CState`'s mode, state and stack. The engine needs
  none; the other debug keys the sweep found are queued
  ([40-command-mode](evidence.md#altf-the-debug-monitor)).

- **Q:** What the other keys under `DEBUG_KEYS_ON` do: plain D's `all_map`, and I, O, P and [ calling
  `PressDebugKey`

  **A:** closed 2026-12-15, read: **seven keys, two more than the line named.** The character
  handler's second table (`iron3d.dll:0x1007124c`, `0x44`–`0x77`) takes D, I, O, P, W and [ only with the
  game's `+0xea` set, and the key-down handler adds Scroll Lock (`0x1007105c`).
  - **D** marks every building and unit on the map. It flips `all_map` (`0x1005a8b0`, its only call),
    whose reader (`0x1005a850`) is called twice (`0x10034833`, `0x100776ed`); both calls skip the
    clan-sight test (`0x1007e660`) while it is on. The monitor's five other switches have no reader.
  - **W** draws in wireframe. The scene camera's flag `0x10` goes to its buffering camera
    (`Terrain.dll:0x10084a88`), which draws with fill mode 2 and no fog (`0x10081c1e`, `0x10081d74`),
    over a screen filled black (`0x10060929`).
  - **Scroll Lock** locks the keyboard: `World3D.dll`'s `stdLockKeyboard`, and keys going down are
    dropped (`0x10010f04`).
  - **I, O, P and [** call `Behavior.dll`'s `PressDebugKey` with 1 to 4 (`0x10002fa0`). It is also gated
    by `Behavior.ini`'s `UseDebugKey`, which the install sets to 1 (the coordinator looked). I steps
    `ShowVectors` and `ShowMessage`; O flips `NoZBuffer` and `ArealMap.ini`'s `HallWay_NoZBuffer`; P
    flips `ShowAreals`; and [ flips `Areal_NoZBuffer`.

  What they show is drawn only by the debug pass (`0x10060a86` → `0x100611e0`), which runs with `+0xea`
  set; a sweep of nine modules finds its two messages, `0x67` and `0x131`, sent nowhere else. `+0xea`
  has 10 readers among 12 accesses. The control is Alt+D (`0x1007182b`) and Alt+F (`0x100717e3`), both
  found. Whether the two `ArealMap.dll` depth switches are read on any other path is not followed. That
  is not queued, since nothing in the install reaches them. The engine needs none of it
  ([40-command-mode](evidence.md#the-other-debug-keys)).

### Mission 04, *Teleport*

- **Q:** [M13] Which bound a unit record's `+0x98` is: 8 × it is how far the camera rides behind
  the HQ. The engine takes the chassis sphere, 61 m, which the recording favours.

  **A:** closed
  2026-10-10 with the record's line under *Turrets, weapons and camera*: the radius of the
  cylinder in the box of all the unit's parts, 6.649 on this HQ, so **53.2 m** — and the
  recording favours that, by where the HQ's top stands in the frame and not by its width
  ([40-command-mode](evidence.md#r-the-unit-records-0x98)).

- **Q:** Why the HQ reads "[no order]" in its cockpit at 160 s after "[standing]" at 94 s.

  **A:** closed
  2026-12-13, read and *seen*: **the take clears the order.** The behaviour's mode setter empties the
  order list and the task stack whenever movement flag `0x10` turns over
  (`Behavior.dll:0x100067b0`, `0x1000689f`–`0x100068b4`), so on a take at level 0, the letting-go from
  it and Y to or from it. **The line's premise was wrong too**: the HQ is *patrolling* from 92.5 s, after
  a click on the map, in all 33 samples to 158 s. The engine kept a taken unit's order and does not now
  ([40-command-mode](evidence.md#a-take-empties-the-order-list)).

## Readings since corrected

- **Was:** the camera's field of view, near and far planes stand at `+0xc`, `+0x10` and `+0x14` of its
  parameter block.

  **Now:** 2026-12-28: at `+0x14`, `+0xc` and `+0x10`, in that order (`0x10036746`, `0x1003674d`,
  `0x1003675b`, [It starts where it was made](evidence.md#it-starts-where-it-was-made)).

- **Was:** this page and its neighbours called the game listener's slot 0, `0x10070db0`, the character
  handler, since `VK_ESCAPE` is `0x1b` and the digit keys are their characters.

  **Now:** 2026-09-22: it is the key-down handler, and `WM_CHAR` goes to slot 2, `0x100711f0`
  ([Input](evidence.md#input)).

- **Was:** the camera falls 14 m behind an HQ that patrols.

  **Now:** 2026-12-15: that was the HQ and not the camera. The engine of 2026-09-29 moved the patrolling HQ
  14.8 m in one tick, and 4.4 m once during the go. The jumps went with two later fixes: to 3.7 m when a
  walk's points came to be timed and booked as the game does it, and to 0.24 m when the ground contact came
  to run once a frame after the collision pass
  ([The camera rides with the HQ](evidence.md#the-camera-rides-with-the-hq)).

- **Was:** the HQ's width in the frame puts its camera about 61 m behind it, and not 39.

  **Now:** 2026-10-10: the width does not tell the distances apart. Where the HQ's top stands does, and it
  puts the camera at 53.2 m ([r, the unit record's `+0x98`](evidence.md#r-the-unit-records-0x98)).

- **Was:** the commander panel's bunkers page pushes mode 4 while in mode 3, an HQ's view.

  **Now:** 2026-12-30: in mode 4 too, from one bunker's view to another's; the click tests the front mode for 4
  before it tests it for 3 ([Entering](evidence.md#entering)).

- **Was:** the view after the hero's loss faces as the hero faced (26-damage).

  **Now:** 2026-12-30: it looks toward his right. The hero's own matrix is handed to a view that looks along a
  matrix's first column, and a unit's forward is its second
  ([View state 4](evidence.md#view-state-4-the-second-camera)).
