# History

## Closed on this page

- **Q:** **Areal flag word 0.** What it means, beyond deciding where a non-flyer
  selection may be sent

  **A:** **read**: it marks a walkable areal
  ([24-motion](../24-motion/evidence/routes.md#the-global-path)).

  **Q:** Still
  open: why the recording shows `PLACE`, not `GUARD`,
  over the bunker's roof at 190.5 s. Narrowed by the pick below: a building is
  taken only where the ray passes within **0.7** of its bounding radius, so
  over a roof's outer part the pick finds no object and a valid place gives
  `PLACE` (*inferred*). Whether the recording's cursor stands outside that
  0.7 there, rather than the frame lagging the cursor, was not measured.

  **A:** **Measured**: the eye is inside the bunker's sphere, which the pick passes
  over, and the 0.7 does not come into it. The sphere is the agent's own, its
  six parts' header spheres joined: 52.58 about (1260.92, 813.89, 84.76). The
  camera fitted to the roof's two signs in the frame stands at (1259.89,
  816.21, 136.09), 51.39 from that centre, with 1.4 pixels' rms. It is inside
  in all 400 fits with each corner read 2 pixels astray. The cursor's ray
  passes 11.6 from the centre, well inside 0.7 × 52.58, so from outside the
  pick would take the bunker and show `GUARD`
  ([Low over a roof](evidence.md#low-over-a-roof-the-eye-is-inside-the-buildings-sphere)).

- **Q:** **The object pick.** Which object classes the world's lists 3 and 4 are, and
  the exact order and nearest-hit rule of `0x100361a0` beyond its frustum and
  sphere tests.

  **A:** **Read**: class 3 is the buildings and class 4 the units,
  walked in that order with one shared nearest distance; a building within 0.7
  of its radius and a unit within all of it, not one holding the eye, and the
  centre nearest the eye wins, a tie keeping the building
  ([The object pick](evidence.md#the-object-pick)).

  **Q:** Still open there: the walk
  passes over an object with no parent (`IGameObject` slot 3), and whether
  that is what keeps the hero from the pick in command mode was not traced.

  **A:** **Read**: nothing keeps the hero from it in a bunker's command view. Slot 3
  is `CGameObject`'s parent (`AniMesh.dll:0x10017570`). The hero loses its
  parent only by boarding (`0x100637fa`) and gets it back on leaving
  (`0x1006392b`), the only slot 3–5 calls in the 36 mode handlers. So on foot
  in the pod it is picked like any unit, kind 7, and a click on it selects
  nothing. Aboard, in an HQ's view, it is passed over
  ([The hero keeps its parent until it boards](evidence.md#the-hero-keeps-its-parent-until-it-boards)).

- **Q:** **The band's draw.** Whether `IDisplay` slot 3, which draws the band, fills
  it or outlines it.

  **A:** **Read**: it outlines it. The band goes to the GUI
  server's slot 3, not the display's (`services.dll:0x10001a60`). That slot
  draws five vertices, the corners and the first again, as a
  `D3DPT_LINESTRIP`, one window pixel wide. The server's slot 4 fills, with a
  four-vertex triangle strip ([The band](evidence.md#the-band)).

- **Q:** **The pending picks not traced here.** What sets pending kind 2 and so the
  attack-target mode, and the orders kinds 2 to 5 give, read here only in
  outline (their `+0x131`–`+0x133` flags and targets).

  **A:** **Read**: nothing sets
  kind 2, so the attack-target mode is never entered. The only writers of a
  unit record's `+0xac` store 1, 3, 4 and 5, and pick mode 1's one writer is
  kind 2's own stage 0 (`0x10079c0f`). Kind 5 is opened only by the executor's
  command 5, which no row of the commander's panel carries. Kind 2 would give
  `ATTACK` (3) and kind 5 `ORDER_ROBOT_CAPTURE` (17), both by logic id. The live
  Guard pick (kind 4) gives `PATROL` (4) of radius 300 to a unit or a place,
  never a building ([What opens them](evidence.md#what-opens-them-and-what-never-does),
  [The Guard row's pick](evidence.md#the-guard-rows-pick)). The Build row's own pick
  is [32-builder](../32-builder/)'s: mode 6 for a mine and 4 for any other
  building, and a good click gives `ORDER_ROBOT_BUILD` with target `0x206`.

- **Q:** **Double clicks.** World3D's message-to-scan converter (`0x10011330`) maps
  `WM_LBUTTONDOWN`/`UP` and the right button, and has no case for
  `WM_LBUTTONDBLCLK`. Whether the window class asks for double clicks was not
  read. Kind 17, a click on the one selected unit, is what opens its page.

  **A:** **Read**: the game's one window class (`RegisterClassA`, `0x100a0818`) has
  style `0x23`, without `CS_DBLCLKS`, so Windows sends none. The window
  handler's jump table (`0x100a1014`) and World3D's two converters send `0x203` and `0x206`
  to their defaults, where they route `0x201`, `0x202`, `0x204` and `0x205`.
  The designer times its own, a second click within 0.2 s; command mode needs
  none ([The mouse's way in](evidence.md#the-mouses-way-in)).

- **Q:** **Spreading a group.** Whether a group sent to one place spreads out, in the
  go task.

  **A:** **Read**: every unit gets the one place (`0x1007931e`), and the go
  task spreads them as it ends. A go to a place that is the unit's only order
  gives it, as it ends, `PATROL` of radius 150 about that place, to the end of
  its list (`Behavior.dll:0x1002b824`–`0x1002b8d7`). Each unit then walks its
  own loop of 15 to 19 points within 150
  ([Spreading a group](evidence.md#spreading-a-group)).

## Closed from the queue

### AI, scripts, packages and economy

- **Q:** **What `death(x, y, r, delay)` kills.**

  **A:** closed 2026-09-30. **Scenery alone, at once, by the
  life system's kill.** The sphere is centred on the probe's surface at (x, y), with nothing added, and
  has radius r. The world's slot 3 (`Terrain.dll:0x10025f40`) is asked for its objects with mask
  **`0x400`**, and each gets interface `0x16` slot 7, the kill (`Control.dll:0x1000eb70`)
  (`iron3d.dll:0x1003dcef`–`0x1003dda2`). The construction sphere's kill is the same with `0x414`. Bit
  *n* is class *n* ([42-selection](README.md) reads `0xa` and `0x41a` so), so `0x400` is
  **class 10, trees and stones**, taken when their own sphere meets the query's, and never a unit, a
  building or the hero. **The delay is converted and never read.** *Measured*, engine: C04 Mission
  02's line fells the stone on the site (radius 277, 20 off) and one tree (radius 88, 140 off), and
  none of the other 15 pieces of scenery
  ([15-behaviour](../15-behaviour/evidence/functions.md#what-the-consoles-create-bcreate-and-death-do)).

### Mission 03, *The Field Base*

- **Q:** Why the recording shows `PLACE`, not `GUARD`, over the bunker's roof at 190.5 s. **Narrowed** 2026-09-22, *inferred*: the pick takes a building only within 0.7 of its radius (read, below), so over a roof's outer part it finds nothing and a valid place shows `PLACE`. Left: the recording's cursor measured against the bunker's sphere.

  **A:** closed 2026-09-29, **the ninth round's inference overturned**: the ray passes 11.6 from the bunker's centre, well inside 0.7 of its radius; the pick found nothing because **the eye stood inside the bunker's sphere** (step 3, `0x100362d8`). The sphere is the agent's own (interface `0x18` slot 9, `AniMesh.dll:0x10014580`), its six parts' header spheres joined as `0x10009510` joins them: 52.58 about (1260.92, 813.89, 84.76). The command camera, fitted to the eight corners of the roof's two `B_LBL_01` signs in the 190.5 s frame, stands at (1259.89, 816.21, 136.09), yaw 2.623, tilt 0.140, 1.4 pixels' rms — 51.39 from the centre, inside in 400 of 400 fits with each corner read 2 pixels astray (50.99–51.73), and 1.7 over the camera's read floor over the turret. The engine was wrong: it took the box over the node spheres, 87.23 about the placement, which held the eye inside up to z 167 where the game lets it out at 137.3; it now takes the agent's sphere, pinned by `PLACE` at the fitted pose and `GUARD` 10 m higher ([42-selection](evidence.md#low-over-a-roof-the-eye-is-inside-the-buildings-sphere)).

- **Q:** [M12] Which objects the world's classes 3 and 4 are, and the object pick's order and nearest-hit rule (`0x100361a0`)

  **A:** closed 2026-09-22: class 3 is the buildings and class 4 the units (`World3D.dll` files each object under the class it answers, and builds it into its id, `0x1000562a`, `0x10005636`). `0x100360f0` walks class 3 at **0.7** of the radius and then class 4 at **1.0** (`0x1003614b`, `0x10036171`) — the engine and docs/42 had the shares the other way round — sharing one best distance; per object it passes one whose sphere holds the eye and keeps the centre strictly nearest **the eye** (`0x100363e3`), not nearest along the ray, a tie keeping the building. Engine fixed ([42-selection](README.md)). Left: [below](README.md).

- **Q:** Whether the band is filled or only outlined; double clicks; whether a group sent to one place spreads out.

  **A:** closed 2026-09-29, all three. **Outlined**: the band goes to the GUI server's slot 3 (`services.dll:0x10001a60`, through `getGUIServer`), not `IDisplay`'s, which hands the renderer five vertices as `D3DPT_LINESTRIP`, one window pixel wide; the control is the server's slot 4, which fills with a four-vertex strip. **No double click reaches the game**, a negative with its control: the one window class (`RegisterClassA`, `iron3d.dll:0x100a0818`, the only importer of 22 modules) has style `0x23`, without `CS_DBLCLKS`; nothing imports `GetDoubleClickTime`; and the window handler's table (`0x100a1014`) and World3D's two converters send `0x203` and `0x206` to their defaults, where the same dispatchers route `0x201`, `0x202`, `0x204` and `0x205`. The designer's double click rests on its own 0.2 s timer (`0x10047f10`). **A group does spread**: each unit gets the same place (`0x1007931e`), but a go that ends at a place as the unit's only order (`IBehaviour` slot 4 answers 1, `Behavior.dll:0x1002b83b`) appends `PATROL` of radius 150 about it (`0x1002b8a8`–`0x1002b8d7`), so each circles a loop of its own. The engine was right on the band and the clicks and wrong on the spread, now fixed — for every lone go to a place, the AI's and the scripts' too ([42-selection](evidence.md#spreading-a-group), [31-packages](../31-packages/evidence/orders.md#what-each-package-does)).

- **Q:** The pending picks not traced: kind 2 (attack-target mode) and the orders kinds 2–5 give.

  **A:** closed 2026-09-28: **kind 2 is never opened**, so the attack-target mode, pick mode 1, is never entered: the executor stores 1, 5, 4 and 3 to `+0xac` and never 2 (a sweep of all 10 stores to `+0xa8`/`+0xac`), and pick mode 1's one writer is kind 2's own first stage (`0x10079c0f`). Kind 5, Capture building, is never opened either: the executor's one caller is the order row's click (`0x1007b65e`), and the HQ table's 22 rows carry no command 4 or 5 — Attack and Capture building are the wingman menu's. Opened, kind 2 would give `ATTACK` only with both its flags set, which no click does, and kind 5 `ORDER_ROBOT_CAPTURE`. **Guard, kind 4, gives `PATROL` with parameter 300** (`0x1007a08c`) on a unit or a place; a building under the cursor answers kind 9, which acts on a unit only (`0x10090337`), and a building guarded from the free mode gets 100. The engine already could not reach 2 or 5, but gave both guards 0, took a building in the Guard pick, and turned an open page to 0 on a unit with none; all three are fixed and pinned through the bunker's pod on Mission 03 ([42-selection](evidence.md#what-opens-them-and-what-never-does)). One quirk is a line [below](README.md).

- **Q:** What the pick's query record (first word `0xa`) asks the world for, so which objects stop the cursor's ray.

  **A:** closed 2026-09-28: the record is `[0xa, 0 × 7]` (`iron3d.dll:0x10035e82`), classes 1 and 3 — the landscape and the buildings — with nothing excluded, to `IWorld` slot 7 (`0x10035ec2`); only the hit's point is kept. So a unit, a tree or a stone never stops the cursor's ray, and a building's shell and a lake's surface do. Control: the one other site that sends a record to slot 7 after `GetWorld`, the outer camera's `0x41a` (`0x10038699`), does admit units. All 167 placed buildings carry the Type's top bit and all 296 units clear it, so they load as classes 3 and 4. The engine used a round's query, so units and scenery stopped its ray and water did not; the pick and the building ghost now share one cursor point, with docs/32's 0.001 map margin ([42-selection](evidence.md#what-stops-the-cursors-ray)).

- **Q:** [M12] Whether the hero has a parent object in command mode: the object pick passes over any object whose `IGameObject` slot 3 answers nothing, and the engine never picks the hero.

  **A:** closed 2026-09-28: slot 3 is `CGameObject`'s parent (`AniMesh.dll:0x10017570`), which the pick asks at `0x100361f6`. Of the 36 handlers in the mode table `0x10104b18`, only boarding's detach (`0x100637f3`) and leaving's re-attach (`0x1006392b`) call slots 3–5 — the known pair, the control — and entering a bunker's view from foot (`0x10063ca0`) calls none. So **on foot the pick takes the hero** like any unit (kind 7, `PICK`), though a click on it selects nothing (`0x1007d0d4` refuses Type `0x1020000`); aboard a bot it is passed over; the satellite map's unit walk (`0x10072b70`) has no hero test. The engine never picked it; it now does on foot and on the map, the hero's place aboard *inferred* ([42-selection](evidence.md#the-hero-keeps-its-parent-until-it-boards)).

- **Q:** The Guard row's place is the first point on the pending unit's list, and nothing empties the list as the pick opens, so a unit still holding another pick's points would patrol about the first of them (*derived*). The engine keeps points only on the pending pick, as for Route ([42-selection](evidence.md#the-guard-rows-pick)).

  **A:** closed 2026-09-29, **the tenth round's derivation overturned**: every order row with a target passes through the executor's tail `0x1007bab8`, which **empties the list** (`0x1007bac4`–`0x1007bad0`) before it sets the pending byte (`0x1007bad5`). The list is an (x, y) vector at `+0xc0`–`+0xc8`, appended by kind 8, kind 12 and Route's first stage, and erased by that tail, the Go (`0x100792f6`), the upgrade (`0x10079106`) and the pending routines after their orders, so the Guard's place is always the one clicked, as the engine had it. One edge the engine had wrong: a band started on a building leaves the Guard pick open with no pick mode and can leave the pending unit out of the selection, and the game then drops the pick with no order (`0x1007a17a`) where the engine ordered it; fixed and pinned ([42-selection](evidence.md#the-guard-rows-pick)).

## Readings since corrected

- **Was:** in the object pick a unit's sphere was the shrunken one, 0.7 of its radius, and a building's
  counted whole; and a unit was taken before any building.

  **Now:** 2026-09-22: a building's counts for 0.7 and a unit's whole (`0x1003614b`, `0x10036171`), and a unit
  is taken only when it is the nearer ([The object pick](evidence.md#the-object-pick)).

- **Was:** this page called the game listener's slot 0, `0x10070db0`, the character handler.

  **Now:** 2026-09-22: it is the key-down handler, and `WM_CHAR` goes to slot 2, `0x100711f0`
  ([40-command-mode](../40-command-mode/evidence.md#input)).

- **Q:** How a selected unit is taken over from command mode, which this page left unread.

  **A:** closed 2026-09-29: read in
  [40-command-mode](../40-command-mode/evidence.md#telepresence-mode-2).
