# History

## Closed on this page

- **Q:** The mechanism that puts the capture and the screen on one frame on Mission 02

  **A:** **read**, and already in [27-ownership](../27-ownership/evidence.md#capture)
  before this line was queued: the ownership change ends in the opening
  (`0x100a4e2d`), so one pod firing both takes the plant and opens it
  ([How the screen opens](evidence.md#how-the-screen-opens)).

- **Q:** The stat lines `0x1006fc00` draws in the box, and the preview's camera and
  turn rate

  **A:** **read**, in the designer's docs: the lines are the unit box
  ([38-designs](../38-designs/evidence.md#the-unit-box)), and the camera
  stands on −x looking along +x, its 60° across the view's width
  ([37-designer](../37-designer/evidence.md#the-previews)). What scene colour
  a preview's materials take while the screen is up is still open there.

- **Q:** What handing the hero back does to it while the screen is up, beyond clearing
  `+0xa2`, and whether the player's keys still move it

  **A:** **read**: its Wizard
  goes to the AI's mode, in which no key row runs, and with its own word at 3
  and every other at 2 neither the player nor its AI moves it; only its shields
  and armour stay the AI's
  ([What the hero does](evidence.md#what-the-hero-does-while-the-screen-is-up)).

- **Q:** Whether the designer pauses the world (bit 8 of the level's flag word,
  `0x10055c9b`, `0x10055d27`)

  **A:** **read**: it does not. The word is the view's
  camera flags, and 8 stops the world being drawn behind the designer; nothing
  on a building's screen or in the designer writes the pause byte, so the
  `Mission` handler runs
  ([The designer does not pause the world](evidence.md#the-designer-does-not-pause-the-world)).

- **Q:** How the cursor is shown in mode 5 (`0x100a4fc0` in state 1 was not
  followed)

  **A:** **read**: as in command mode, the screens' draw turning it on and
  the frame drawing it, always `ARROW` because the pick answers nothing in view
  state 1; `0x100a4fc0` is the mouse filter's zoom
  ([The cursor in mode 5](evidence.md#the-cursor-in-mode-5)). Whether it is the
  system's cursor or the software strip is the display's slot 12, which
  [42-selection](../42-selection/README.md#what-isnt-known) has not read.

- **Q:** The heading the escape leaves the new bot with, and whether a flyer climbs on
  its way out.

  **A:** **read** on 2026-09-22. The escape sets no heading of its
  own: the bot is made facing +x and ends facing along the Wizard's heading
  curve, a Hermite cubic from the hull's forward axis to the point's heading
  (`Wizard.dll:0x10003d80`,
  [24-motion](../24-motion/evidence/driving.md#the-heading-curve)). A flyer climbs: the
  walker cuts its leg into a point every 20 across the ground and stands each
  15 over the ground under it, or 100 over a building's, a tree's or a stone's
  top (`Behavior.dll:0x10040f20`, `0x100146b0`,
  [24-motion](../24-motion/evidence/driving.md#a-flyers-walk-points)), so
  Mission 02's escape point over the Large Factory's hall stands 115 m over its
  roof. `Movement_FlyHeight` and `Movement_FlyNearLandHeight` reach no point:
  their one reader (`0x100153a0`) is called by nothing.

- **Q:** What commander pages 1–4 and 6–8 show from first person; only page 5 is read
  here

  **A:** **read**: from first person only pages 4 and 5 are ever up. Mode 5
  reaches no other page: the column works only in modes 3 and 4 and the page
  keys only in mode 3 ([What is drawn](evidence.md#what-is-drawn)). What
  the other pages show is command mode's, in
  [41-commander](../41-commander/evidence.md#the-pages).

- **Q:** What `M_Task_Construct`'s start refuses besides a missing mind and a chassis
  too big, and whether a clan whose pick is refused ever builds

  **A:** **read**, and
  *measured*: four things in order — no free mind, a scheme that will not open,
  a size larger than the factory's or of no known letter, and for a **paid** bot
  alone a part the clan's tree has not researched; never ore or power, and never
  the technology of a free bot. A refused order is dropped and the clan draws
  again at its next want, and over the 9 clans placed with a factory every
  design their spread reaches fits it, 35 of 35 on the easy level
  ([What the start refuses](evidence.md#what-the-start-refuses)). An earlier line of
  this page gave both of the task's entry points one address; `0x100299a0` is
  its `SetTarget` and `0x10029ba0` its start.

## Closed from the queue

### Mission 02, *The Constructor*

- **Q:** [M11] How the cursor is shown in view mode 5 (the engine: the system's cursor), and the fill colour the resource rows hand their bar (the engine: the weapons list's).

  **A:** closed 2026-09-21. **The cursor is ARROW, drawn as command mode draws it**: mode 5's case of the screens' draw sets the cursor-shown byte `0x1010b5c8` (`0x1008d4f1`) and raises the system's cursor only when the display's slot 12 answers (`0x1008d508`); the frame then runs the chooser (`0x10058710` at `0x10060c95`), whose pick answers kind 0 in view state 1 and over the designer (`0x1008daa4`–`0x1008dae5`), so the state is 1. `0x100a4fc0`, the line's lead, is the mouse filter's zoom, not the cursor. **The engine was wrong** and now draws ARROW's software strip last. **The fill is the weapons list's**, picked by the bar primitive from the percentage alone (`0x1009a530`–`0x1009a54c`), so the engine was right; the same read found the factory's progress bar is handed its percentage and fills to it (`0x10097709`–`0x1009772f`), which the engine never drew and now does ([36-factory](evidence.md#the-cursor-in-mode-5), [the resource rows](evidence.md#the-resource-rows)).

- **Q:** Whether the designer pauses the world (the level's flag bit 8), and whether the `Mission` handler runs while a building's screen or the designer is up (the pause byte `+0xe8`).

  **A:** closed 2026-09-21: **nothing pauses**. The designer's 9 goes to the level's `+0`, the view the world is drawn from (`0x100a4fb2`), which is `Terrain.dll`'s `CCamera` flag word `+0x164`; `CCamera::Render` tests the 8 twice and skips the world's passes (`0x100845e5`, `0x100846fb`). So bit 8 draws no world behind the designer. The pause byte `+0xe8` has two writers in `iron3d.dll`, the constructor (`0x1005c512`) and the setter `0x1005f620`, whose five calls are the Pause toggle, Esc, the help screen and a widget's show slot, none on mode 5's path or the designer's — control: the same scan finds the setter's own store (`0x1005f630`) — so the `Mission` handler runs. The engine was right; the 9 also replaces infrared's `0x20`, so the engine now puts the hero's night sight out when the designer opens ([36-factory](evidence.md#the-designer-does-not-pause-the-world)).

- **Q:** What handing the hero back does to it while the screen is up, and whether the player's keys still move it.

  **A:** closed 2026-09-21: **nothing moves it**. The hand-back sends (6, 7, 0), the Wizard's AI mode (`Wizard.dll:0x10001ced`), in which the manual manager that runs the key rows is never updated (`0x10001ca2`); the 0→5 transition then sets the unit's own group word to 3 (`0x10064480`), so its AI does not follow its path either, and clears the keyboard (`0x10064452`). The engine was right ([36-factory](evidence.md#what-the-hero-does-while-the-screen-is-up)).

### Mission 03, *The Field Base*

- **Q:** Whether a production order reaches a factory whose own task is still its construction sphere's

  **A:** closed 2026-12-15, read, **the engine wrong**: **it is refused.** `0x100299a0` is
  `M_Task_Construct`'s `SetTarget` (vtable `0x10059b24`, slot 3), finding the creation vertex its first
  step, so both readings of it stand. While a building's head task answers order 18 (`ShowUpgrade`,
  `0x10035ee0`), `MakeNewOrder` (`0x10004280`) tests that before the insert mode and lets only another 18
  through (`0x100044ab`–`0x100044c3`, re-read by the coordinator), answering 0 to anything else, and
  `AddOrder` (`0x10004a90`) hands a building straight to it: the factory panel's order 12
  (`iron3d.dll:0x10087181`), the batch loop's restart (`0x10086f7f`) and function 15's order are refused,
  not queued and not started, the panel clearing its file and batch word (`0x1008718c`–`0x1008722a`) and
  function 15 answering 0. An upgrade's 18, given replacing (`0x100335df`), clears the task stack and
  stops a build under way, whose stop frees the clan's reserved mind (`0x10029983`). The engine had
  started builds on factories going up, answered 1 and let an upgrade run over a build; a unit test and
  two Mission 03 install tests pin the read ([36-factory](evidence.md#what-a-factory-going-up-takes),
  [26-damage](../26-damage/evidence/hits.md#what-a-hidden-node-is-left-out-of)).

## Readings since corrected

- **Q:** Whether the cursor over the factory's screen is the system's or the software strip.

  **A:** closed 2026-09-29: as everywhere, the system's when `FORCE_SOFTWARE_CURSOR` is 0 and the chosen
  Direct3D device renders in a window, and the game's own otherwise
  ([The cursor in mode 5](evidence.md#the-cursor-in-mode-5),
  [40-command-mode](../40-command-mode/evidence.md#the-displays-slot-12-the-system-cursor)).

- **Was:** the letter keys that turn the commander panel's page act only in mode 3.

  **Now:** 2026-12-29: in modes 3 and 4. The handler tests the stack's front against 4 first
  (`0x10071753`) and then against 3 (`0x10071782`), as 40-command-mode has it
  ([What is drawn](evidence.md#what-is-drawn)).

- **Was:** the widget whose show slot pauses the game (vtable `0x100e61ec`) is the game menu's, a *guess* from
  the transition into mode 7.

  **Now:** 2026-09-29: it is, *read* from its constructor on
  ([39-boarding](../39-boarding/evidence.md#the-game-menu)).

- **Was:** the construction raises the callback that plays `VOICE_UNIT_READY`, *derived* from its being the only
  thing that adds a robot at run time.

  **Now:** 2026-09-30: the console's `create` adds robots too, and the callback is a building's: each building
  record registers it on its own object ([Production](evidence.md#production)).
