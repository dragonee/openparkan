# History

## Closed on this page

- **Q:** Mode 2 of the stack

  **A:** telepresence
  ([40-command-mode](../40-command-mode/evidence.md#telepresence-mode-2)). When
  their unit is lost, mode 2 rolls back like mode 1 (the removal's table
  `0x1007563c`);

  **Q:** what modes 3, 4 and 6 then do is not read — nothing in that
  path pops them

  **A:** . Mode 3 over an HQ the hero boarded goes with the game
  frame's test of the boarded bot (`0x1005eacf`,
  [When the driven bot is lost](evidence.md#when-the-driven-bot-is-lost)).

  **Q:** Mode 3
  reached from a bunker's view, and modes 4 and 6, are still not read.

  **A:** **Read**
  2026-12-13: the stack has its own removal of a lost unit, called right after that
  path (`0x1007d506` → `0x10062830`), which rolls the front back whatever its mode;
  and the frame's end asks the driven unit in modes 2 and 3 (`0x1005eccf`) and the
  view's building in 4 and 6 (`0x1005ecfd`–`0x1005ed37`)
  ([What the frame rolls back](evidence.md#what-the-frame-rolls-back)).

- **Q:** The facing: the heading above follows the column convention the placement
  matrices use elsewhere. That the leaving matrix is read the same way is
  *derived*, not traced into `IControl` slot 8's mode 5 or `IGameObject` slot 7.

  **A:** **Read**: `IControl` slot 12 and `IGameObject` slot 7 keep the matrix word for
  word, and the kind-2 world matrix it becomes is the one whose y column the own
  panel takes for a unit's forward axis, so the hero faces (F.x, −F.y): towards
  the bot from the places due ±x, away from it from those due ±y
  ([Leaving](evidence.md#leaving)). Slot 8's mode 5 hands the object at control
  `+0x34` its slot 3 (`Control.dll:0x1000477d`) and takes no matrix.

- **Q:** Whether a detached hero stays in the collision manager's or the areal map's
  lists.

  **A:** **Read** for both: its collision object leaves its manager on the
  detach and joins the world's on the re-attach, and the areal map's attach hook
  passes over everything but trees and stones
  ([What becomes of the hero](evidence.md#what-becomes-of-the-hero)).

  **Q:** Still open: how the hero's
  route follows the bot, when its own report would hold the world matrix it
  boarded with.

  **A:** **Read**: the game frame gives the hero's object the boarded
  bot's world matrix every frame, its y lowered by the bot's node-sphere
  radius (`0x1005ead6`–`0x1005eb39`), and the game takt reaches the detached
  hero's behaviour through the queue's registry, not the tree
  (`World3D.dll:0x10006c6f`), so the report reads that place
  ([What becomes of the hero](evidence.md#what-becomes-of-the-hero)).

- **Q:** Why the recording's bot came to the hero between 236 and 249 s: an order the
  player gave, or its own behaviour after production.

  **A:** **Neither**: the hero
  walks to it (*seen*). The bot hovers off the factory's end, where the escape
  the factory gives every new bot left it at 234.5 s
  ([Against the recording](evidence.md#against-the-recording)).

- **Q:** Whether a boarded hero's control system writes its object's place while the bot
  carries it, and so what a clan's areal map and an AI order that names the hero read.

  **A:** **Read** 2026-12-15: every calculation, still or not. Its machine tick
  (`Control.dll:0x1000bcf0`) waits only for its 1 ms step and its started byte, and for an
  object with no parent it runs the parentless placement (`0x1000c27a`–`0x1000c28f` →
  `0x10018800`): the body is set down along world up on the ground its contact points find
  under them, and handed to the object (`0x100194e7`) with no `PlaceObjectOnWorldFace`, which
  waits for a parent (`0x100194f8`); the frame-time pose writes it again (`0x10005a85`). So the
  hero stands at the frame's place until its control's tick and on the ground under it after,
  the same x and y on an upright hull. A clan areal map's entries copy the object's x, y and z
  (`ArealMap.dll:0x10006f39`–`0x10006f69`) and the AI measures from x and y alone
  (`ai.dll:0x10006213`–`0x10006233`): the frame's either way. The hero's own target list, asked
  in the unit records' walk between the tick and the frame's write, reads the place set down,
  and openparkan now asks it from there
  ([What else reads the boarded hero's place](evidence.md#what-else-reads-the-boarded-heros-place)).
  An AI order naming the hero reads the object through the queue (*inferred*), the frame's x and
  y either way; its height is not followed, and none of its rounds can strike the hero.

- **Q:** **The game menu's save page** ([The game menu](evidence.md#the-game-menu)): its
  draw (`0x10066d50`), its six slots' records and what the level's
  `0x100a1590` writes under `/save/`.

  **A:** **Read**: the page is a title, six slot
  widgets 21 apart from y 202, *Save* and *Cancel*; the slots are the first six
  of the seven in `save/saveslots.cfg`, each a `name`, a `filename` and an
  `empty` flag, and the writer is handed the selected slot's `filename`
  ([The game menu](evidence.md#the-game-menu),
  [17-saves](../17-saves/evidence.md#saveslotscfg-and-the-seven-slots)).
  The seventh slot is the quick save's
  ([14-controls](../14-controls/evidence.md#quick-save-and-quick-load)).


  **Q:** A slot's typing field is not followed to the pixel.

  **A:** **Read** 2026-12-15:
  nothing marks the slot selected, an open slot's text and caret take the cursor's
  colour and `0x80149614`, and the caret's timer runs on the game's clock, which
  the menu stops, so it does not blink (`0x10066090`–`0x10066352`,
  [The game menu](evidence.md#the-game-menu)).

- **Q:** What game messages `0x3f1` and `0x3f2` do on other machines.

  **A:** **Read**:
  the receiving queue's consumer (slot 8, `World3D.dll:0x10006460`) dispatches a
  game message's code above `0x3ee` by subtraction (`0x1000695d`); `0x3f1`
  detaches the object with that id from its parent (`0x100069c5`), `0x3f2`
  attaches a parentless one under the queue's root (`0x10006974`)
  ([On the other machines](evidence.md#on-the-other-machines)). **What they carry is read**: the
  hero's object id (its record's `+0x28`, `IGameObject` slot 9 as the record
  is bound, `0x1007e51c`), posted to −1 on `World3D.dll`'s
  queue (`GetQueue`, slot 28) — `0x3f1` as the hero is detached (`0x10063817`),
  `0x3f2` as it is put back (`0x10063949`; and `0x10060474`, where a case of the
  game's message callback attaches a player's parentless object under the
  level's `+0xae0`). `World3D.dll`
  posts `0x3f2` itself when `SetStateForGameObjects` finds a player's hero (Type
  `0x1020000`) with no parent and attaches it to the queue's root
  (`0x10005de5`–`0x10005e2a`), so the pair says which hero left the world and
  came back. An earlier sweep of `iron3d.dll`, `World3D.dll`, `Net.dll` and
  `Behavior.dll` for either code as an immediate found those four sends and
  `Net.dll`'s dialog control ids (`0x10001ed4`), and no compare: the consumer
  never holds either code as a constant.

## Closed from the queue

### Damage, sensors and ownership

- **Q:** The other four writers of a unit record's `+0xa2`.

  **A:** this line was **stale**, found by the
  coordinator's own check rather than spent on an agent: it is read in
  [39-boarding](evidence.md#the-other-writers-of-0xa2) as a six-row table — the record's
  constructor and its binding to an object (0), the briefing's start (0) and end (1), and the help
  screen opening (0) and closing (1) — and was already struck where it stands in
  [27-ownership](../27-ownership/).

### Mission progression

- **Q:** Whether the hero reports its route from inside a boarded bot

  **A:** **stale**, closed
  2026-09-30: it does, and [39-boarding](evidence.md#boarding) already has it *read*
  and *seen*: the game frame keeps the hero's object on the bot, at its x and its y less its node
  sphere's radius, so its route report follows the bot (engine since `a29793a`). Seen again in "Let's
  Play - Parkan: Iron Strategy, Part 3": C02 Mission 02's *"Reach the last marker left by Ballen"*
  completes at 19:25 with the hero aboard the LFW-2 over the last buoy, having been told *"Risk
  area! Landing impossible."* at 19:23; the engine completes it the same way.

### Mission 02, *The Constructor*

- **Q:** [M11] The heading the hero is given on leaving, read as (F.x, −F.y) under an assumed matrix layout; the engine turns the hero to face the bot, as the recording shows.

  **A:** closed 2026-09-21: the layout is read, and **(F.x, −F.y) stands**. `IControl` slot 12 copies all sixteen words unchanged into the hull's `+0x264`, `+0x2a4` and `+0x2e4` (`Control.dll:0x10004690`, checked), `IGameObject` slot 7 copies it on into the world matrix (`AniMesh.dll:0x1000212b`), and the own panel's camera reads a unit's facing from its elements 1, 5 and 9 (`iron3d.dll:0x1004186f`–`0x10041884`, checked on a continuous decode). So the hero faces the direction to the bot mirrored about x: toward it from the places due ±x, away from it due ±y, side-on from the diagonals. **The recording did not discriminate** — its exit is from place 0, due +x, where both readings agree — and **the engine was wrong**: it now takes the read heading ([39-boarding](evidence.md#leaving)).

- **Q:** [M11] Which of a turret's nodes the boarding test's property `0x52` reads the life of.

  **A:** closed 2026-09-21: **the body, node 1**. `0x52` goes through interface `0x202` slot 3 to `IDeviceManager` value `0x400` (`0x1002bc3c`), which asks `ILifeSystem` for the life over maximum of the node the device keeps at `+4`; the loader rebases that node for every part but the chassis so that node 0 is the socket the part hangs on and node k the part's first node − 1 + k (`0x1000906a`–`0x10009095`). *Measured* over 64 class-1 components: all 58 in `turrets.rlb` and `r_l_06`'s name node 1, the 5 animals' node 0, and all 60 turret parts have a 1-hit-point socket as node 0 and their body at node 1. **The engine was wrong**, reading the socket, and now reads the node the first class-1 component names ([39-boarding](evidence.md#the-turrets-life-is-its-bodys-node-1)).

- **Q:** Why the recording's bot came to the hero between 236 and 249 s: an order the player gave, or its own behaviour after production.

  **A:** closed 2026-09-21: **neither — the hero walked to the bot.** Frame by frame, once a second from 234 to 248 s, the Large Factory grows in view while the bot hovers off the factory's end, its shadow under it. That the bot had finished its escape and stood with no order was already in docs/36 ("[escaping]" at 232.5 s, "[no order]" by 234.5 s). The engine was right ([39-boarding](evidence.md#against-the-recording)).

- **Q:** How a boarded hero's route follows the bot, and what a receiving machine does with `0x3f1` and `0x3f2`.

  **A:** closed 2026-09-22, both halves, and **a premise of docs/39 overturned**: the detached hero is **not frozen** and **is ticked**. The game frame (`iron3d.dll:0x1005e680`), after the calculation, reads the bot boarded from foot (`CState +0x28`); a bot the component test `0x10076d30` passes has its kind-2 world matrix read, element 7 (y) lowered by the bot record's `+0x94` — its node sphere's radius, 11.84 on the L-2f — and given to the hero's object (`0x1005ead6`–`0x1005eb39`, re-read by the coordinator). World3D's queue takt sends the game takt to every object in its registry, not down the tree (`0x10006c49`–`0x10006c85`), so the hero's behaviour still reports: route 4 reads (bot x, bot y − 11.84, bot z). A bot the test refuses — gone, or its turret's body at no life — rolls the stack back to mode 0 (`0x1005eacf`). **The engine was wrong** on both: it reported the hero from the bot's own place, and kept the hero aboard a bot whose turret was shot off; two install tests pin them. `0x3f1`/`0x3f2` travel as type-9 network packets, and the receiving queue's consumer (`World3D.dll:0x10006460`) dispatches codes above `0x3ee` **by subtraction** (`0x1000695d`), which is why no immediate sweep found a compare: `0x3f1` detaches the object with that id, `0x3f2` attaches a parentless one under the root; single play sends neither ([39-boarding](evidence.md#boarding)). Still open: what else reads the boarded hero's object place, other clans' sensors among them — the engine keeps the hero's own body where it boarded.

- **Q:** What else reads a boarded hero's object place, other clans' sensors among them

  **A:** narrowed
  2026-12-15, read: **no radar finds a hero aboard**, and the engine was right on every row. A radar's
  sphere is the world's slot 3 (`Terrain.dll:0x10025f40`): it starts at the queue's root
  (`0x10025f55`), asks each object its children (slot 15, `0x10025ef4`) and recurses (`0x10025f2d`), and
  boarding takes the hero out of that tree, so no clan's radar lists it, at the bot or where it
  boarded: the AI radar modules' lists the target pickers walk, the unit records' target lists and the
  clan list at `+0x54`. The bot is the contact; the hit test, the ground search, the collision and the
  draw miss the hero too. The route lists read the frame's place through the hero's own report, and the
  clans' scripts run at `0x1005ed85`, after the frame's write at `0x1005eb39`; the camera and the
  listener are the bot's, the hero's view switched off as it boards (`0x10075160`). An install test
  pins it: a radar part 50 m from Mission 02's L-2f lists the bot and not the hero aboard, and lists
  both once the hero is out beside it. What the hero's own control system writes is queued
  ([39-boarding](evidence.md#what-else-reads-the-boarded-heros-place),
  [25-sensors](../25-sensors/)).

- **Q:** Whether a boarded hero's control system writes its object's place while the bot carries it, and so
  what a clan's areal map and an AI order that names the hero read

  **A:** closed 2026-12-15, read, **the
  engine wrong for one reader**: **it does, every calculation, still or not.** The hero's machine tick
  (`Control.dll:0x1000bcf0`, slot 22 of class `0x1003d298`) waits only on its 1 ms step
  (`0x1000bd09`–`0x1000bd14`) and its started byte `+0xe0`, which only `IControl` slot 8's mode 4 clears
  (`0x10004772`), called once, by the designer's model view (`iron3d.dll:0x1009e84c`). With no parent the
  tick runs the parentless placement (`0x1000c27a` → `0x10018800`): it sets the body down along world up
  onto the walkable faces under its contacts (`0x100195a0`) and writes it into the object (`0x100194e7`).
  `PlaceObjectOnWorldFace` waits for a parent (`0x100194f8`), so the hero stays out of the tree, and the
  frame-time pose writes the frame's place again (`0x10005a85`). So within a calculation the hero stands
  at the frame's place until its tick and on the ground under it after, x and y the same. A clan areal
  map's entries copy all three (`ArealMap.dll:0x10006f39`–`0x10006f69`), and the AI's strength measures x
  and y alone (`ai.dll:0x10006213`–`0x10006233`). An AI order naming the hero reads the object through
  the queue, *inferred*: its height is not followed, and none of its rounds can strike the hero. The
  hero's own target list is asked between the tick and the frame's write, so from the set-down place.
  The engine asked it from the frame's place, and now asks it from `Play::hero_set_down`; an install test
  measures it 15.9 m under Mission 02's L-2f hovering at 170
  ([39-boarding](evidence.md#what-else-reads-the-boarded-heros-place)).

### Mission 03, *The Field Base*

- **Q:** [M12] The chat overlay; the game menu's screen (mode 7); tooltips.

  **A:** closed 2026-09-29 as far as single play needs. **Chat** is enabled only in a network game (`+0xe4`) and stays disabled. **The game menu is built**: F3, Esc on foot or the column's button open it and F3, Esc or *Resume game* close it; showing it pauses the game (`0x1005f620` → `PauseGameTime`) and the screens' draw draws it alone (`0x1008d211`) — the screen darkened with `0x99000000`, a box (200, 150)–(440, 330) filled `0xcc328032`, 5085 *Game Menu* over *Resume game*, *Save game*, *Load game* and *Quit game* (3080–3083) at y 210, 235, 260 and 285. *Save game* and *Load game* are disabled in the training campaign (`+0xe6`), so Mission 03 offers Resume and Quit. **Tooltips are built** from docs/37's read: the manager is cleared each frame (`0x10060aac`), 23 of its 26 callers hand it a text, and the engine wires the column, the unit box, the building rows, the map's *Close*, the factory panel and the designer ([39-boarding](evidence.md#the-game-menu), [37-designer](../37-designer/evidence.md#the-buttons)). The save page and the shell that *Load game* and *Quit game* hand the mission to are a line [below](README.md).

- **Q:** [M12] The game menu's save page and the shell that *Load game* and *Quit game* hand the
  mission to

  **A:** closed 2026-10-01, **read**. The page (`iron3d.dll:0x100669a0`, draw `0x10066d50`)
  is the title 5086, six slot widgets, *Save* and *Cancel*; typing appends letters and digits to the
  name already there up to 16, which is why the six installed names are "empty" and three to eight
  letters. The index object (`0x1008c300`) rewrites `saveslots.cfg` whole from its constructor,
  destructor and each setter. The exit codes are enumerated, seven callers of `0x10061a30`: 3, 1, 1,
  1, 2, 3 and 4. What is left is queued: a quick save's own bytes, what a save keeps of the
  interface, and what `Run` does when a slot's file is gone
  ([39-boarding](evidence.md#the-game-menu), [17-saves](../17-saves/)).

- **Q:** [M12] How the save page shows which slot is selected, and its caret's timer

  **A:** closed
  2026-12-15, read, **the engine wrong for both**. **Nothing marks the selected slot**: a slot's colour
  comes only from its hit test of the cursor (`0x100660ef`–`0x100660fb`), and the page's draw
  (`0x10066d50`) reads no index. An open slot draws its text in that colour and its caret as a filled
  rectangle from one past the text to six past, the font's height and one tall, in `0x80149614`. The
  caret shows while less than `+0x40`, 1.0 s, has passed since its stamp `+0x3c` by `getTimer` slot 3,
  and a draw that finds more than 2 s gone stamps it again (`0x10066166`–`0x10066352`). `getTimer` runs
  on World3D's game time (`0x10032a38`), which only the queue's takt moves (`0x10006c44`) and
  `stdCalculateGame` skips while `PauseGameTime` holds (`0x10013a3e`): the menu pauses the game, so **the
  caret holds still** from its second draw (*derived*). No recording shows the page. The engine had the
  selected slot white and the caret blinking each half second of real time; it now follows the read on
  the play's clock, the stamp made with the page each time it opens, a departure only for a slot opened 1
  to 2 s of play after the last ([39-boarding](evidence.md#the-game-menu)).

### Mission 04, *Teleport*

- **Q:** [M13] What the game does when an HQ reached from a bunker's command view is lost in its mode 3
  (nothing read pops it), and how the stack reads after Enter in telepresence aboard an HQ.

  **A:** closed
  2026-12-13, read, and **the premise was wrong: something does pop it**. The frame walks the unit
  records for owner word `0xfffe` (`iron3d.dll:0x1005eaae` → `0x1007d6e0`) and hands each to the mode
  stack's own removal (`0x10062830`), which takes the front back one mode whatever it is (`0x100628f1`);
  after the boarded bot's test it asks the driven unit in modes 2 and 3 (`0x1005ecc6`) and the view's
  building in view states 2 and 6 (`0x1005ece0`–`0x1005ed37`). So a bunker's view comes back, and a
  view ends with its unit's turret too. Enter in telepresence aboard an HQ stacks 3 on 2, and Esc
  returns to the telepresence. The engine was wrong and follows it but for one case, kept as a
  departure: an HQ lost under the player's own telepresence leaves the game's mode 2 naming a freed
  record until Esc. Of the 22 single-play missions one places both an HQ and a bunker, C04 M02
  ([39-boarding](evidence.md#what-the-frame-rolls-back),
  [40-command-mode](../40-command-mode/evidence.md#enter-in-telepresence-aboard-an-hq)).

## Readings since corrected

- **Q:** Whether the interface's own key-down handlers ever take Esc before the bindings do.

  **A:** closed 2026-09-22: they do, and always first. The key-down handler `0x10070db0` closes one thing
  at a press, the objectives screen, a building being placed, a shown message box, then the wingman menu,
  and only an Esc it does not take reaches the binding that leaves
  ([Leaving](evidence.md#leaving), [40-command-mode](../40-command-mode/evidence.md#input)).

- **Q:** The wingman line's own layout (`0x1009d970`).

  **A:** closed 2026-09-15: it is read in
  [31-packages](../31-packages/evidence/orders.md#the-lines-on-the-panel), nine pieces from the left, 230
  wide.

- **Was:** a bot the hero leaves carries on with its order.

  **Now:** 2026-12-13: it has none. Taking it at level 0 emptied its order list, and letting it go empties
  it again ([The bot afterwards](evidence.md#the-bot-afterwards)).

- **Was:** Mission 02's help text, which has a flyer climb and sink with Page Up and Page Down, disagrees with
  the tables, which have R and F.

  **Now:** 2026-12-13: the tables of this install are its owner's, changed in the game. The text agrees with
  the game's defaults ([Driving](evidence.md#driving),
  [14-controls](../14-controls/evidence.md#the-bindings)).

- **Was:** the two writes of `+0xa2` at `0x1006788a` and `0x1006792a` are the hero's body shown and hidden
  (27-ownership).

  **Now:** 2026-09-14: they are the help screen opening and closing
  ([The other writers of `+0xa2`](evidence.md#the-other-writers-of-0xa2)).

- **Was:** the L-2f's node sphere, whose radius sets a boarded hero's place off from the bot's and the leaving
  hero's from it, is 11.84.

  **Now:** 2026-12-13, and counted from the files again 2026-12-30: 11.65. The 11.84 was worked out with node 0 left out and with half the
  diagonals of the nodes' boxes for their own spheres
  ([What becomes of the hero](evidence.md#what-becomes-of-the-hero),
  [24-motion](../24-motion/evidence/ground.md#finding-the-ground)).
