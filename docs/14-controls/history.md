# History

## Closed on this page

## Closed from the queue

### Motion, ground and controls

- **Q:** [M3] What handlers do when an active row runs again each update, and who calls the second
  walk/turn ramp's setter (slot 11).

  **A:** closed 2026-09-19; the first half was **stale** (a row with no
  ramp time runs once per key transition, and only a ramp row runs again while its key is held). The
  second half is now a **controlled negative replacing an uncontrolled one** — the doc had said plainly
  that its scan "had no positive control, so it proves nothing". **Nothing calls slot 11.** Its body
  (`0x1000b380`, `ret 0x14`) is referenced nowhere in `World3D.dll` outside the manager's fourteen-slot
  vtable `0x10020b14`, so every call must go through that offset; of the **345** indirect calls at it
  across all sixteen modules, **none** has a receiver that could be this object. The control is the
  identical enumeration at other offsets of the same vtable: slot 2 finds all three places a manual
  manager is sent a message, slot 5 finds the AI poking keys in, slot 4 finds the input update. So
  **the second ramp is dead code**, and every walk and turn takes the row's own ramp time from the
  `.tbl`. *Measured*: of the 116 shipped rows exactly **six** carry a ramp time — two per table, always
  the keypad's `+` and `−`, always 0.05 over 1000 ms — and the other 110 carry 0. The engine was right
  ([14-controls](README.md)).

- **Q:** [M3] A chord with no row of its own, such as Shift+W

  **A:** closed 2026-09-18: **the plain row**,
  unless another row of the same key claims that modifier. There is no best match and no search. A pass
  after loading appends each modifier's scan code to every plain row of any table with the same key; a
  key event then activates a modified row only while its modifier is held, and a plain row only while
  **none** of its listed modifiers is. Measured over the three tables' 116 rows: `SCAN_LSHIFT` is the
  only modifier any of them uses, on 4 rows each, and the pass writes exactly two exclusion entries per
  table — the plain mouse X and mouse Y rows. Every other plain row's list is empty, so Shift+W walks.
  The engine's stand-in agreed with the rule on all 116 shipped rows; it now applies the rule
  ([14-controls](README.md)).

### Mission 03, *The Field Base*

- **Q:** What the quick save and the quick load do

  **A:** closed 2026-10-01, **read**, **measured** and
  **seen**.
  - `CMD_QUICK_SAVE` and `CMD_QUICK_LOAD` are 753 and 754, the last two rows of `iron3d.dll`'s
    command table (`0x100726f8`). **The quick save** (`0x100a5030`) takes the save index's slot 6,
    the seventh, which the save page does not list: it names it string 6245, *"Quick Save"*, clears
    its empty flag, hands its filename to the one save writer (`0x100a1590`), and posts string 6246,
    *"Game saved..."*, from the system. It is refused in the training campaign, a network game and
    unless the state word is 4; a briefing passes no key that far.
  - **The quick load** (`0x100a51e0`) asks whether slot 6's file exists; if not, nothing happens; if
    so the game **exits with code 4**, which nothing else hands the exit, and `iron_3d.exe` runs the
    same game object again with no shell between. It does not ask the state word, so it works on the
    outcome's panel.
  - **The failed panel's L** opens the shell's load-game screen, which lists all seven slots; it
    loads nothing itself.
  - *Measured*: `saveslots.cfg` holds seven slots; six are filled with files on disk, and the seventh
    reads `empty` with no `slot7.sav`, so the quick slot was never written on this install.
  - *Seen*: Part 6's load after the loss at 13:55.8 is ten frames of *"Exiting..."* and the loading
    screen, no shell — F8, where the first pass had it as L. Part 6 26:14.5 and Part 6.5 13:39.0 are
    quick loads too, and Part 6.5 has two more, at 7:22.85 and 7:50.07.
  - **A save does not pause**, and **the clan's takt is on the wall clock** (`ai.dll:0x100017ae`,
    `timeGetTime`); a load restores the clan's seconds clock. The 50 s by which Part 6.5's first raid
    warning trails Part 6's are the two loads, 52 s of play discarded.
  - The engine bound neither key. It now keeps the play itself on F7 and puts it back on F8, a
    stand-in in two rows ([14-controls](evidence.md#quick-save-and-quick-load),
    [17-saves](../17-saves/)).

## Readings since corrected

- **Was:** `MCMD_WALK_F` (19) has no handler: no `cmp edx, 0x13` exists in any of six modules, and every range
  that reaches the walk messages starts at 20.

  **Now:** 2026-09-12: it has one. `World3D.dll`'s row handler takes messages 1 to 21 through one table,
  so nothing is compared with 19. Both halves of the old claim were true and the conclusion was still wrong:
  the search looked for a *constant* in a *dispatcher*, and this dispatch has neither
  ([Walking and driving are one routine](evidence.md#walking-and-driving-are-one-routine)).

- **Was:** `Control.dll`'s 16-way table at `0x1002b9e8` is the controller's movement dispatch, since its range
  is that of `MCMD_` 1 to 16. The gap between the tables and the controller was closed by that count.

  **Now:** 2026-09-13: it answers sixteen figures by id, slot 4 of the control system's `IDeviceManager`
  ([The join with the controller](evidence.md#the-join-with-the-controller)).

- **Was:** messages 20 and 21 of `Control.dll` and `AniMesh.dll` are `MCMD_WALK_B` and `MCMD_LOCK`, by the same
  coincidence of numbers.

  **Now:** 2026-09-13: they are the agent's own, a re-initialisation and a message with a sub-code
  ([Messages 20 and 21](evidence.md#messages-20-and-21-are-the-agents-not-mcmd_walk_b-and-mcmd_lock)).

- **Was:** the globals `0x100234ec` and `0x100234f0` of `World3D.dll` are the mouse's sensitivities.

  **Now:** 2026-09-13: they are the signs that invert its two axes
  ([What a mouse row adds](evidence.md#what-a-mouse-row-adds)).

- **Was:** a gun that has not fired yet answers 0 when its damage a second is asked, since nothing else ever
  writes its `+0x174`.

  **Now:** 2026-12-13: the routine that writes it is the gun's link, slot 1 of its vtable, which makes a
  round to read it as the object loads. So a gun answers from the start
  ([Ids 5 and 6](evidence.md#ids-5-and-6-are-damage-a-second)).

- **Was:** the keys in this install are the ones the game shipped with, among them T for
  `CMD_JAMES_SELECT_FRIEND`.

  **Now:** 2026-12-13: its owner changed them on the *Customize controls* page. The defaults are in the
  `_d` files: F for the friend, A for the auto-driver, R for the repair, and the arrows to walk
  ([The bindings](evidence.md#the-bindings)).
