# History

## Closed on this page

- **What most chunks hold.** The part list is read, the scale and the control
  chunk's first 32 bytes measured;

  **Q:** the rest of the control chunk, the wizard's two
  chunks and the behaviour's four are not.

  **A:** **Read** 2026-12-20: the control chunk is
  119 bytes of the control system's state, every node whose life is not its maximum —
  the 8-byte step — its components' entries and a tail ending on the owner word, 184 of
  184 to the byte; the wizard's two are an empty chunk and its 36-byte state, 100 of 100;
  the behaviour's four its logic data, orders, resource data and name, named by its own
  log lines, 100 of 100
  ([The control chunk](evidence.md#the-control-chunk),
  [The wizard's and the behaviour's](evidence.md#the-wizards-two-chunks-and-the-behaviours-four)).


  **Q:** **Narrowed**: walked to the byte, not every field named. What the 320-byte order record
  and the 16-byte resource record hold, the logic data's first, second and last words, the
  item manager's word in the tail and the component head's `+0x50` and `+0x4c` are not
  read.

  **A:** **Read** 2026-12-20: an order record is a word nothing writes and then the
  316-byte packet its giver built, 41 of 41 with no limit; a resource record a word nothing
  writes and the ore property `0x2000100`, its most and what it holds, 100 of 100; the logic
  data's first word one nothing writes, its second the kind of copy, 3 a save's, and its last
  the clan, the owner word on 100 of 100; the tail's first word the batteries' fill, which
  their capacities and levels give on 100 of 100, `0x00000001` where there are none, and the
  word after it the request code; and a component's `+0x50` its state word and `+0x4c` its
  level, the detect shields' camouflage states on 57 of 57 and no other class, with an index
  that is its controller's record or its external part's on 100 of 100
  ([Which component an index is](evidence.md#which-component-an-index-is),
  [Every word of the behaviour's chunks](evidence.md#every-word-of-the-behaviours-chunks)).


  **Q:** Left of the packet, the smallest handle: what its `+8` is for.

  **A:** **Read** 2026-12-23: a 2
  there has the order filed as it is done and given again to the end of the list, by the
  behaviour's slot 45 (`0x1000557d`) and its takt (`0x10004fe1`–`0x10005014`), and none of
  the 59 places that build a packet sets it
  ([31-packages](../31-packages/evidence/tasks.md#what-an-orders-8-asks)). The search below looked for
  a reader past the task factory, where there is none: the reader takes the word from the
  order list.

  **Q:** Both packet constructors
  set it to 0, and function 15, which fills the order, its parameter, the target and the
  floats, never stores to it (`ai.dll:0x10008054`, its packet at `ebp − 0x140`, nothing at
  `ebp − 0x138`), so it is 0 on all 41 saved; the task factory hands it to
  every task's slot 5, which keeps it at the task's `+0x28` (`0x10001630`), and none of the
  195 methods of the 21 task vtables reads that — a displacement search, whose control is the
  limit's `+0x2c`, which it finds read by slot 9 (`0x1000166c`). Its reader, if any, is not
  traced.

  **A:**

  **Q:** A building's extra 4-byte chunk and a
  research tree's three.

  **A:** **Read** 2026-12-18: the building's object state, its
  `+0xb8`, 1 on 39 of 40 and 2 on a bridge's flagged half; and the tree's researched
  items, every item's progress and its clan's index, 20 of 20 — with the sky's one
  chunk, its place in its day cycle, 6 of 6
  ([The world](evidence.md#the-world)).

  **Q:** The 8-byte step of a scenery
  piece's or round's control chunk is the smallest handle left.

  **A:** Read with the rest of the
  control chunk, above.

- **Q:** **The clan word** before each mind list (`clan record + 0x10`, 1 to 57).
  The next handle is whoever writes that field.

  **A:** **Read** 2026-12-18: how many
  units the clan has named, the count a unit's name takes its number from
  (`0x10075eb2`), read back into the same word; at least the clan's placed units and
  minds on 20 of 20 clans, exactly the placed and the joined on 17
  ([The clan word](evidence.md#the-clan-word-and-the-mind-lists)).

- **Q:** **The 24-byte records** of the game object's `+0x700` member.

  **A:** **Read**
  2026-12-18: the mineral lodes, 6 of 6 their mission's by x, y and amount, and
  none in the four saves of missions without one
  ([The mineral lodes](evidence.md#the-mineral-lodes)).

  **Q:** And **the
  `1, id, id` triple** from the object at `+0x20`.

  **A:** **Read** 2026-12-15: the
  interface's `CState`, a 1 and the logical ids of the unit and the building of the
  mode stack's first mode-1 record (`0x10063130`, read back at `0x10063260`), which
  the load boards again ([Loading](evidence.md#loading)).

- **Q:** **The AI state's layout** beyond its size: which 2000 bytes are fixed.

  **A:** **Read** 2026-12-18: none of them is state. The writer allocates 2020 bytes past
  its four counts and its entries and writes nothing there, and all 2020 are the
  debug heap's `0xCD` in all 20 states
  ([The AI state](evidence.md#the-ai-state)).
  `ai.dll:0x100020f0` is the writer and its slot 20, `0x10002400`, the reader.

  **Q:** And
  what the 28- and 4-byte entries are.

  **A:** **Read** 2026-12-18: a 28-byte entry is a
  problem the writer keeps, of code 14 alone (`PBM_BUILDING_INF_CAPTURE`, `0x1000214b`),
  its seven words the code, the weight, the reload, the drain and *p1* to *p3*; a 4-byte
  entry is a reserved unit's id, given its problem word `0xfffe` again at the load
  (`0x10002552`–`0x10002568`), after the script's variables and the seconds clock
  ([15-behaviour](../15-behaviour/evidence/functions.md#after-a-load-the-counts-start-again-from-what-stands)).

- **Q:** **A quick save's own bytes.** The quick save goes through the one writer
  ([above](evidence.md#saveslotscfg-and-the-seven-slots)), so its file is
  a save like the other six; this installation has no `slot7.sav` to walk.

  **A:** **Read** 2026-12-15: the writer is given the file's name and nothing else
  (`ret 4`, `0x100a1947`), so a quick save's bytes are a slot's, made in play
  rather than under the menu
  ([above](evidence.md#saveslotscfg-and-the-seven-slots)). Still not
  measured: no `slot7.sav` is installed.

- **Q:** **What a save keeps of the interface.** *Seen*, a save made in a command view
  loads on foot ([Loading](evidence.md#loading)). Whether the message box,
  its history or the mode stack is anywhere in the file is not read; the
  unknown chunks above are where they would be.

  **A:** **Read** 2026-12-15: one record
  of the mode stack, the bot the hero boarded from foot, by logical id
  (`0x10063130`); the load boards it again, so a save made aboard loads aboard and
  any other loads on foot ([Loading](evidence.md#loading)).

  **Q:** Not seen: no
  recording looked at loads a save made aboard.

  **A:** **Seen** 2026-12-23, in Part 8
  ([Loading](evidence.md#loading)).

- **Q:** **What a load does with a slot whose file is gone.** The shell's screen and
  the quick load both test the file first; `Run`'s own open (`0x1005de8e`) is
  not followed past a failed `fopen`.

  **A:** **Read** 2026-12-15: `Run` reads from the
  file without testing its open, and the CRT's `fread` faults on the null stream
  with no handler between it and the startup's (`0x1005dea5`, `0x100b4914`); only a
  `saveslots.cfg` whose `filename` is not `slot<n>.sav`, or a file that goes between
  the test and the open, gets there ([Loading](evidence.md#loading)).

- **Q:** Whether a mind list's ids are the units' logical ids: `slot1`'s player list
  holds 12, 27, 28 and 29, and the mission places a hero with logical id 12,
  but the world records carry serials, not logical ids, so nothing in the
  file joins the two yet.

  **A:** **Read** 2026-12-18: they are. A claim writes the
  behaviour's id (`ArealMap.dll:0x10015f1a`) and the load looks each up as a
  logical id (`iron3d.dll:0x100a3135`); 30 of the 32 that are a logical id the
  mission placed name a unit placed in that clan, the other two units taken from
  another, where 9 of the 58 match a world serial
  ([The mind lists](evidence.md#the-clan-word-and-the-mind-lists)).

## Closed from the queue

### Files and formats

- **Q:** Saves: the clan word before each mind list; the 24-byte records; the AI state's layout, which
  of its 2000 bytes are fixed; whether a mind list's ids are logical ids

  **A:** closed 2026-12-18, read
  and measured over the install's saves, four of the line's five parts, **and the AI state's 2000
  bytes found to be no state at all**. The clan word is how many units the clan has named, the
  level's `+0x734 + 0x68 i` (written at `iron3d.dll:0x100a1767`, `0x100a1770`), which every unit
  named raises and takes its number from (`0x10075eb2`) and the loader puts back
  (`0x100a3101`): on all 20 clans it is at least the clan's placed units and its minds, on 17 exactly
  the placed units and those joined since. A mind list holds logical ids: a claim writes the
  behaviour's slot 12 (`ArealMap.dll:0x10015f1a`), and the load looks each up through slot 21 of the
  level's `+0xae8` (`iron3d.dll:0x100a3135`); 32 of the 58 are ids the mission placed, 30 of them in
  the same clan, where read as world serials 9 of 58 match a unit, *the control*. The 24-byte records
  are the mineral lodes, written by the level's `+0x700` member (`0x10081990`): all 6 are their
  mission's lodes by x, y and amount, z 0 and type `0x10001000`, and the 4 saves of missions without
  lodes hold none. The AI state's writer adds `0x14 + 0x7d0` to the size it allocates
  (`ai.dll:0x10002232`, `0x10002252`) and never writes those 2020 bytes; `ai.dll` links the debug
  heap, which fills new memory with `0xCD` (`0x1001ecf1`), and all 2020 are `0xCD` in all 20 states.
  The written part is four counts and the entries between them. `openparkan/save.py` reads the lodes
  and the AI state, and five checks re-derive it; the fifth part, the chunks, is narrowed and stays
  queued ([17-saves](evidence.md#the-clan-word-and-the-mind-lists),
  [17-saves](evidence.md#the-mineral-lodes),
  [17-saves](evidence.md#the-ai-state)).

- **Q:** [M12] What the fields of a save's chunks left unnamed hold

  **A:** closed 2026-12-20, read and
  measured over the six saves; the engine, which loads none of the game's, untouched. A behaviour's
  logic data is five words: one nothing writes, the kind of copy, 3 for a save on 100 of 100, the
  logical id and Type, and the clan, slot 17's answer, the control chunk's owner word on 100 of 100
  (`Behavior.dll:0x100094d0`, `0x10009290`); its order record is a word nothing writes and the
  316-byte packet its giver built (`0x100099b5`, `0x10013fd5`), an `ORDER_` number on all 41, and its
  resource record a word nothing writes and the ore property `0x2000100`, its most and what it holds,
  `Mine_MaxOre`, `Storage_MaxOre` or `Transport_MaxOre` on all 17 holders. A control chunk's tail opens
  on the batteries' fill, the device manager's figure 1 (`Control.dll:0x1002b410`), rebuilt from the
  saved levels and capacities to 1e-5 on 100 of 100 and `0x00000001` on the 84 rounds and scenery
  without a battery, then the request code `+0x1ac`, 0 on 184. A component head's `+0x50` is its state
  and `+0x4c` its level (`0x10021f70`, `0x10022040`), every state a `CIS_` value or 5, the detect
  shields alone holding INFRARED, 57 of 57. The game's load gives each behaviour's orders again from
  the start through `AddOrder` and drops orders 7, 18 and 24 (`0x10004f94`–`0x10004fc7`), where the
  engine's keeps every task. What reads an order packet's `+8` is queued
  ([17-saves](evidence.md#every-word-of-the-behaviours-chunks)).
  *Coordinator re-read*: the order records' copy at `0x100099b5`.

### Mission 03, *The Field Base*

- **Q:** [M12] A save's own bytes: a quick save's file; what a save keeps of the interface, and what a
  load does with a hero saved aboard a bot; and what `Run` does when a slot's file is gone

  **A:** closed
  2026-12-15, all three read and none seen, **the engine wrong for the second**. **A quick save's bytes
  are a slot save's**: the writer `0x100a1590` takes one argument, the file's name (`ret 4` at
  `0x100a1947`), and its three callers push only that (the coordinator counted them); F7 saves in play
  and the page under the paused menu. **A save made aboard loads aboard**: the triple `1, id, id` is the
  interface `CState`'s own save (`0x10063130`), a 1 and the logical ids of the unit and the building in
  the stack's first mode-1 record, the bot boarded from foot, and the loader reads it back
  (`0x10063260`) and enters mode 1 with that unit on a fresh stack (`0x10062bc0`, `0x100a357a`), which
  boards it; any view or menu over the bot is dropped, and every other save loads on foot, as the
  recording's bunker save does. On load the game's object callback puts the hero under `+0xae0`, 12
  over the ground (`0x10060420`), before the boarding takes it out. All 6 installed saves hold
  `1,-1,-1`, the landscape their only parentless record and all 60 units in the tree; no recording shows
  a load aboard, the 13 *"Game saved..."* boxes of Parts 6 and 6.5 all on foot or in a command view. The
  engine now boards the bot again, pinned by a test made from the game menu over the cockpit. **A missing
  slot file ends the game**, *derived*: `Run` opens and reads without testing the open (`0x1005de94`,
  `0x1005dea5`), `fread` reads the null stream's `+0xc` (`0x100b4914`), and neither `Run` (FuncInfo
  `0x100f51f8`) nor the exe's loop (`0x401190`) has a handler; the control is the level's own loader,
  which tests both its open and `SLOT` (`0x100a2cb5`, `0x100a2ced`). The engine refuses such a file and
  says why, a departure kept ([17-saves](evidence.md#loading),
  [14-controls](../14-controls/)).

### C03 Mission 02, *The Convoy*

- **Q:** **The quick save and load in the window.** What the window puts back beside the play, the
  placed objects, the own view and the cockpit, had only been compiled, never run

  **A:** closed
  2026-12-13: run through the window's own path, with units made between the save and the load, and
  **three things were wrong.** The *MISSION FAILED* box stayed up after the load, the looping sounds
  stayed silent, and after a restart the load drew other textures. All three are fixed, and what is
  drawn and named after a load is pixel for pixel what was as it was saved. The save is a file now,
  in the player's own folder and a format of the engine's own
  ([17-saves](README.md)).

## Readings since corrected

- **Was:** a save's sixth byte tells a campaign from a single mission: five saves hold 0 and the one skirmish 1.

  **Now:** 2026-09-13: it is the difficulty, which the writer takes from the settings and the loader puts back.
  The mission's path is what says campaign or single ([The header](evidence.md#the-header)).

- **Was:** the body of a save is length-prefixed blobs throughout, from walking `(int32 length, bytes)` twice
  before it failed.

  **Now:** 2026-09-13: only the world is such a blob, and each clan's AI state at the end. The walk's "second
  blob" was the clan count read as a length — `02 00 00 00`, taking two bytes of the objective count with it —
  and the next "length" it rejected ran into the first objective's text
  ([The sections](evidence.md#the-sections)).

- **Was:** a save does not store where anything stands, on a scan that stepped four bytes at a time and found
  10 matching triples.

  **Now:** 2026-09-13: stepping one byte finds 42, and each is at `+20` of its object's control chunk, in the
  same record as its name ([The placement](evidence.md#the-placement),
  [Positions are off the four-byte grid](evidence.md#positions-are-off-the-four-byte-grid)).

- **Was:** an ammunition part's `+64` in the part list is its round count.

  **Now:** 2026-09-13: it is the id of the gun the clip is in ([The part list](evidence.md#the-part-list)).

- **Was:** what an 8-byte step of the control chunk holds is not established.

  **Now:** 2026-12-20: a node whose life is not its maximum, its index and its life, or, two steps together, a
  component's entry ([The 450-byte record was three chunks](evidence.md#the-450-byte-record-was-three-chunks)).

- **Was:** 2026-10-01: the interface's mode stack is not in the file (*inferred*), from a save made in a
  command view that loads on foot.

  **Now:** 2026-12-15: one record of it is, the bot the hero boarded from foot
  ([Loading](evidence.md#loading)).

- **Was:** openparkan's load keeping each task as it stood is a stand-in.

  **Now:** 2026-12-20: it is a departure with no switch, kept on purpose
  ([The engine's own saves](evidence.md#the-engines-own-saves)).
