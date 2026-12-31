# History

## Closed on this page

- **Q:** **The ore take.** Whether property `0x2000100`'s get is the centre's ore held
  or what the distribution step has delivered.

  **A:** **Read**: both, because each
  takt writes 0 over the property after its take, so what it holds is what the
  distribution brought since the last, and what is over the take is burnt: a
  small centre collects 0.44 ore a second at the most
  ([The ore a centre takes](evidence.md#the-ore-a-centre-takes)). **Seen** 2026-12-13:
  two recordings of *The Convoy* take 0.467 a second at a small centre over 120 ore
  and 1.37 at a medium one over 110, against 0.463 and 1.39 at 60 frames a second
  ([Against the recordings](evidence.md#against-the-recordings)).

- **Q:** **Who else completes a technology.** Only the takt and the routine itself call
  `0x10023aa0` (*read*, as a search). Calls to the tree's slot 7 made through
  its table, from a script or a save, were not searched.

  **A:** **Read**, as a search:
  a save's load, and nothing else
  ([Who marks an item researched](evidence.md#who-marks-an-item-researched)).

- **Q:** **What happens to a research when its centre is captured, upgraded or
  destroyed** mid-way. Not followed, on the task's side. On the plan's, an AI
  clan's `PBM_MAKE_RESEARCH` lets go of a centre it has lost at its next takt
  ([What an AI clan's tree gates](evidence.md#what-an-ai-clans-tree-gates)).

  **A:** **Read**: a capture empties the order list and destroys every task, each research
  clearing its ore request and power use, and the progress stays in the old owner's
  tree; an upgrade's order 18, given to replace, does the same as its sphere starts,
  and the new building starts empty on the behaviour's own grants; a destroyed
  centre's task is neither run nor destroyed, a building's death returning before the
  clear a unit's gets
  ([A centre captured, upgraded or destroyed](evidence.md#a-centre-captured-upgraded-or-destroyed)).

- **Q:** **How often a building's takt runs**, which fixes how late the message can
  be.

  **A:** **Read**: on the first frame past a timer of 64 to 127 ms, so the message
  comes at most about 0.13 s behind a research's time budget
  ([How often a building's takt runs](evidence.md#how-often-a-buildings-takt-runs)).

- **Q:** Whether a design a clan researched is built in play: with the hero idle `Enm2`'s
  first research finishes at 275 s on hard, and its store's ranking was still unmarked at
  900 s with no build order after it

  **A:** (queued by the fifteenth round). **Measured**
  2026-12-18: it is, once a mind is free, and the store was never left unmarked. Function
  41 runs again as each research ends, at 276.8, 322.9 and 428.1 s, and the book marks 46,
  47 and 48. What held the build back was the read's mind count,

  **Q:** seven SFW-X Warriors and the
  transport holding all 8 from 63 s

  **A:** , an army of openparkan's own making (corrected 2026-12-23). The "unmarked" ranking was the engine's
  factory copy of the bytes, which it takes from the book only at a build order
  ([In play](evidence.md#what-function-41-does-for-a-clan)).

- **Q:** **Whether a research has a duration at all**

  **A:** **closed**: it has one,
  and it is not in the tree. The research centre's `FreeResearchTime` is the
  time budget of every research it runs
  ([23-economy](../23-economy/evidence/ore.md#research)).

- **Q:** `TRF6` and `TRFB`

  **A:** **closed**, above: `TRFB` maps each of the 395 parts
  onto the item that researches it, and 27 items take two parts each.

- **Q:** **`TRF9`**

  **A:** **closed**: the record's `+0x18` is an offset into it, and
  the 218 items without a description point at an empty string.
  **`TRFA`**'s template syntax is [read](../19-descriptions.md).

- **Q:** The `TRF0` record's **id** at `+0x18`

  **A:** **closed**: not an id, the
  `TRF9` offset.

- **Q:** **What three of the six bytes at `+0x22`..`+0x27` mean**

  **A:** **closed**:
  `+0x23`..`+0x25` are `objects.dlb`'s kind, sub-kind and a building's second
  sub-kind, and `iron3d.dll` derives an object `Type` from them.

- **Q:** **What `TRF1`'s directory flag switches**

  **A:** **narrowed**: it marks a tree
  as carrying debugging information, and its one reader found is the warning
  `FULL_RESEARCH_TREE` silences. No shipped archive sets it.

- **Q:** What `iron3d.dll:0x1008a690` does with the small number it derives from a
  part's bytes, and whether anything but the part lists reads a part's
  derived `Type`

  **A:** **closed**: the number is the **warbot designer's part
  category**, 0–7 with −1 for none, and it is a jump table index in the only
  two places that ask for it, the fit (`0x100519e0`) and unfit (`0x10053a50`)
  dispatches. The derived `Type` has six call sites in three functions, all
  three the designer's — the unit box title, Accept, and the unit writer —
  and neither function's address occurs in any vtable or data table in the
  install ([above](evidence.md#0x1008a690-is-the-designers-part-category)). Over
  the 395 parts of every one of the 29 trees the categories fall 27/74/67/
  104/58/34/6/24 with one part, `R_H_01`, uncategorised, and 293 of the 395
  derive `Type` 0.

- **Q:** Which tree an AI clan holds, with what state, and whether a clan's research
  changes what it may build

  **A:** **read**, and *measured*: its own `.trf` with
  the flags the file ships, handed to its SuperAI as the mission loads
  (`iron3d.dll:0x100605fc`); the design store marks a design buildable once
  every part of it is researched there and marks again each time the clan
  orders a research, and a factory asks the same of a paid bot. Over the nine
  trees of the clans that build by name, 7 to 44 of the 59 warrior designs are
  researched whole, and on six of the nine every other design has a part out of
  the tree ([What an AI clan's tree gates](evidence.md#what-an-ai-clans-tree-gates)).

## Closed from the queue

### AI, scripts, packages and economy

- **Q:** Function 41, a clan's research order, in the engine; and whether anything besides the task marks an item researched (scripts, saves), and the AI clans' own research orders (order 16).

  **A:** closed 2026-10-31, the first out of this section's line and the second out of Mission 04's. Only three things set the researched bit: the file, a centre's completion, and a save's load (`MisLoad.dll` slot 26, `0x1000365f`, `0x1000372f`). Of the 414 calls at `+0x1c`, one of `Behavior.dll`'s 74 is on the tree and none of `ai.dll`'s 36, the control being slot 3's known callers found by the same search. Function 41's walk (`ai.dll:0x10010f90`) prices an open design by the research ore of its unresearched parts alone, and order 16 lists them (`Behavior.dll:0x10023790`). Over the 77 records `c4m2e2` goes from 43 designs to 50 in five orders for 247.5 ore and `scream` from 9 to 16 in three for 30; function 56 stays 0 on both. **In the engine now**, `research::Book` and `progress::Desk`, for C04 M02's `Enm2`, Single.01's `Enemy` and Single.02's two. Whether a researched design gets built in play is queued ([16-research](evidence.md#what-function-41-does-for-a-clan), [16-research](evidence.md#who-marks-an-item-researched)).

- **Q:** Whether a design a clan researched is built in play

  **A:** closed 2026-12-18, *measured* on C04
  M02 on hard with the hero idle: **it is, once a mind is free.** `Enm2`'s function 41 runs again as
  each research ends, the book's buildable count going from 43 to 46 at 276.8 s, 47 at 322.9 s
  (`AI_LW_31`) and 48 at 428.1 s; no build follows only because seven SFW-X Warriors and the
  transport hold all 8 minds from 63 s, as read. With the transport exploded at 330 s, the next
  build, at 338.1 s, draws from a `SELECT_BEST_COMBAT` ranking headed by `AI_LW_31` and picks
  `AI_LS_21`, the second of the hard level's two. The engine had it right. The queue's "still
  unmarked at 900 s" was the engine's factory copy of the design bytes, synced from the book only at
  a build order; in the game they are one record
  ([16-research](evidence.md#what-function-41-does-for-a-clan)).

- **Q:** What function 3, a clan's spare power, answers at the clan's first takt

  **A:** (raised 2026-12-23
  from checking C04 M02 against a recording) — closed 2026-12-23: **the power of the whole briefing,
  against one step's needs**. A clan's `Init` starts its distributor's clock inside the mission's load
  (`ai.dll:0x10001af9`, `Behavior.dll:0x1001add4`–`0x1001ade8`), nothing steps it while the briefing
  plays (`iron3d.dll:0x1005ed78`), and the first step after, at the head of the first takt, is over all
  the time since, held to nothing (`Behavior.dll:0x1001adfd`–`0x1001ae24`). The control is the
  recording: *The Dead City*'s `Enm2` has ground units alone, where openparkan, whose first step was over
  no time, had it build seven small flyers by 64 s ("Let's Play - Parkan: Iron Strategy, Part 9 "Dead
  City"", jCwaTHDE8RM). It corrects the seven SFW-X Warriors of
  [16-research](evidence.md#what-function-41-does-for-a-clan), which were
  openparkan's ([23-economy](../23-economy/evidence/power.md#how-often-and-where-it-settles)).

### Files and formats

- **Q:** What `iron3d.dll:0x1008a690` does with a part's derived number, and what else reads a part's
  `Type`.

  **A:** closed 2026-09-20: it is a **leaf of compares** turning the record into a **part category
  0–7, or −1**, and the number is a **jump-table index and nothing else**. Kind 9 sub 32 → 0, sub 33 →
  1; kind 8 by its *second* sub-kind (`BLD`→5, `TUR`/`UPG`/`DEF`→1, `RDR`→2); kind 12 → 2; kind 11
  `BRN` → 6, `ARM` → 7; kind 10 → 4; the tail at `0x1008a761`–`0x1008a770` gives 3 for any other device
  and −1 for the rest — so **a building is filed by its branch**, a bunker's turret fitting as a turret
  and a tower's radar as a gun. The only two askers are fitting (`0x100519e0`, bound `cmp eax, 6`) and
  unfitting (`0x10053a50`, `cmp eax, 7`), and two consequences fall out: category 0 and −1 both fall
  past the fit bound, so **clicking a chassis once a project exists does nothing**, and on the unfit
  side 0 and 5 both reach `0x10053b00`, which **throws the whole project away**. **Who reads the
  derived `Type`**: six call sites in three functions, *all three the designer's* — the unit box title,
  the takt's Accept, the unit writer — and **nothing else reaches it**, a negative whose control is that
  the same raw scan does find `Terrain.dll:0x1007ed40` and `0x10080550` in the vtables the docs say
  they sit in. *Measured*: all **29** trees carry the same 395 parts and the same split — 27 chassis,
  74 turrets, 67 guns, 104 devices, 58 clips, 34 buildings, 6 brains, 24 armours — with exactly **one**
  uncategorised (`R_H_01`, the hero target) and **293 of the 395** deriving `Type` 0. The engine was
  already right for the range it covers ([16-research](README.md),
  [38-designs](../38-designs/)).

- **Q:** What `TRF1`'s directory flag does beyond the debug warning.

  **A:** this line was **stale**,
  caught by the coordinator's own check rather than spent on an agent: it is already **narrowed** where
  it stands in [16-research](README.md) to marking a tree as carrying debugging information,
  whose one reader found is the warning `FULL_RESEARCH_TREE` silences, and **no shipped archive sets
  it** — near enough a settled negative that an agent's time went to the briefings instead.

### Mission 04, *Teleport*

- **Q:** [M13] Whether a centre's ore take reads the ore it holds or the ore delivered to it.

  **A:** closed 2026-10-31, read and re-read by the coordinator, **the engine wrong**: both, since each takt writes 0 over it after the take, so it holds only what the distribution brought since its last. The setter takes an id, a value and a most (`Behavior.dll:0x100269e0`), and the centre's write pushes 0 for the value and its request for the most (`0x1002fc1e`–`0x1002fc27`), whatever is above `KPD × Use_Ore × dt` being burnt. The factory is the control: it writes the same 0 (`0x1002a604`), but its take (`0x10015540`) moves up to what it asked, so it loses nothing. One takt meets each 192–255 ms step, in a gap of 99 ms on average, so a centre collects at most 0.443 × KPD × Use_Ore a second, *derived*: a small one 0.44, paying about 4.5 ore for each from a mine and a storage. **This corrects *35 ore in 5 s***, at best 11 s. What it looks like in play is queued ([16-research](evidence.md#the-ore-a-centre-takes)).

- **Q:** [M13] How often a building's takt runs (the engine: every tick), which bounds how late "Research complete" can come.

  **A:** closed 2026-10-31, read: **every 64 to 127 ms, tested once a frame.** `stdCalculateGame` → queue slot 4 (`World3D.dll:0x10006bf0`) → message 6, 1 → the building (`Terrain.dll:0x10057b55`) → behaviour slots 65 and 55 → `0x100054a0`, which tests timer `+0x930` (`0x100054d4`, `0x1004c550`) before the task stack (`0x100054fd`), for research, construction and mines alike. dt is measured, so nothing is lost: Mission 04's free 5 s completes 4.995 to about 5.12 s after the order, and the recording's stop cross and box stand 5.00 s apart, a check and no proof, since a takt every frame would fit it too. The engine ran every tick, and now takes the timer ([16-research](evidence.md#how-often-a-buildings-takt-runs)).

- **Q:** What becomes of a research when its centre is captured, upgraded or destroyed mid-way (the
  engine keeps the queue with the building)

  **A:** closed 2026-12-05, read, and the engine was wrong for
  two of the three. **Captured**: `MBehaviour::Capture` (`Behavior.dll:0x10008e40`) zeroes the order
  list (`0x10008f17`) and clears the task stack (`0x10008f26` → `0x10017c20`), each task's deleting
  destructor run (`0x1000dd80`), the research task's (`0x10036090` → `0x1002f400`) setting its ore
  request and power use to 0, and only then switches the tree to the new clan's (`0x10008fe3`); the
  default order gives a centre nothing, so the item's progress stays in the old owner's tree and the
  centre stands idle. **Upgraded**: the builder gives the old centre order 18 to replace
  (`0x100335df`), the same clear (`0x100046ec`), so the queue goes as the sphere starts, and the new
  building gets order 18, its level and the ore alone (`0x10033800`–`0x10033833`). **Destroyed**: a
  building has no machine at `+0x70`; its death sets the killed flag and returns
  (`0x10004d76`–`0x10004d83`) before the clear a unit gets (`0x10004dc2`), and its takt returns at
  once, so the research is neither run nor dropped, as the engine had it. Not followed: `SetClan`'s
  editor and network-mirror path past its panic (`0x1000917c`), and the power and ore a wreck's
  research still draws. The engine drops a centre's research on a pod capture and as an upgrade's
  sphere starts, pinned on Single.01's Enemy centre
  ([16-research](evidence.md#a-centre-captured-upgraded-or-destroyed)).

- **Q:** What a small centre's 0.44 ore a second looks like in play.

  **A:** closed 2026-12-13, *seen*, the
  engine right. *The Convoy*, Parts 6 and 6.5: a small centre's 120 ore in 256.8 s, 0.467 a second
  (the engine 258.4 s); a medium one's 110 in 80.5 s and 45 in 32.0, 1.37 and 1.41 (77.8 and 32.0).
  Were the ore kept between takts the first would take 120 s. The bound is 0.443 with no frame time and
  0.463 at 60 frames a second, and the burn shows only in the pace. All 19 local recordings were
  searched for the page: it is up in Parts 6, 6.5 and 9 and Mission 04 alone, a match scoring 0.97 or
  more and everything else 0.42 or less. Left, queued: one stretch at 0.40, and Part 9's, not timed
  ([16-research](evidence.md#against-the-recordings)).

- **Q:** One stretch of Part 6's research of the Medium Research Center RC-30, 16:38 to 17:46, at 0.40 ore a second; Part 9's
  research page not timed

  **A:** narrowed 2026-12-15, *seen*: **Part 9's research runs at each grade's
  bound**, so Part 6's stretch is the exception. Read every half second over its 23 stretches at 60 fps,
  Part 9's rates are 0.443 ore a second against a small centre's 0.463, 1.38 against a medium's 1.39,
  and 2.03 to 2.66 on nine later stretches against a large's 2.31, its two longest 2.43 and 2.44, the
  grade *inferred* from the rate. Its Ore row reads 11 % at 7:20, 12:30 and 16:00, nothing stored: **no
  warehouse is drawn down**. Part 6 from 16:40 to 18:10 is the Small Bunker's guns in Manual through three
  fights, no page and no resource row on screen, Ore at 11 % either side and Energy 24 % before and 30 %
  after; 0.401 is 0.86 of 0.467, and what took the rest is queued
  ([16-research](evidence.md#against-the-recordings)).

- **Q:** What drew Part 6's research of the Medium Research Center RC-30 down to 0.40 ore a second from 16:38
  to 17:46, where the whole of the Large Factory's runs at 0.467

  **A:** closed 2026-12-15, *seen* and measured, **the engine right**: **the Medium
  Factory beside it, building the player's *SFC-X Comm. Center* in batch.** The recording shows the
  batch on either side of the stretch:
  - an SFC-X at 92 % at 15:30, with the batch's stop button up;
  - only SFC-7 and SFC-8 on the Battle units page from 16:00 to 16:10, while the research ran at 0.478;
  - SFC-9, -10 and -11 made by 18:27, SFC-11 at 75 to 94 % from 18:20 to 18:25.

  Its box, 5 / 2 t, 61 kph, 19 %, is the S-4f with the Small HQ Turret and three small guns: 74.5 or
  74.0 ore, so 24.8 at the factory's KPD of 3. The engine, with that factory building in batch beside
  the small centre on one mine, takes RC-30 from 45.8 % at 0.408 ore a second, and at 0.471 with the
  factory idle. The loss falls at a research's end, when the centre's halved request drops to the
  factory's. Ruled out by the read: the bunker's guns draw neither ore nor power (their battery is the −1
  that reads full, and their rounds come from their own magazines), and Energy at 24 and 30 % either side
  rules out a shortage. An install test pins the 0.40. A building's KPD leaving out its efficiency part's
  life, which this found and which plays no part here, is marked as a stand-in (`08f0c7a`)
  ([16-research](evidence.md#against-the-recordings)).

- **Q:** Whether Mission 04's tuned design reads 60 or 68 km/h at 344.5 s

  **A:** closed 2026-12-15, *seen* and
  computed, **68**, **the engine right, and docs/16's 60 corrected**. Read at 10 frames a second over 337
  to 344 s, every slot of the LFW-X goes up a mark, and its engine is the LEng3 (`i_eng_b_02`, efficiency
  0.9); the coordinator saw it fitted at 344.5 s. The designer's formula gives all nine boxes the
  recording shows, 58, 56, 71, 70, 70, 70, 68, 68 and 68, the last 67.88. The control is the glyph: the
  disputed digit matches the box's own 8 (from 58) at 0.978 and its own 0 (from 70) at 0.853, and the
  same two templates tell the spare figure's 8 in 28 from its 0 in 20. An install test has the engine's
  designer rate it ([16-research](evidence.md#against-the-recordings)).

## Readings since corrected

- **Was:** the four floats that begin a `TRF0` record were read, from the corpus alone, as two pairs, one for
  researching an item and one for building it, with the second member of each a duration: `v1` was offered as the
  research time.

  **Now:** 2026-09-11: the pairing was right and the duration wrong. `objects.dlb` names the four, and they are
  costs in energy and ore
  ([The four floats are two resources](evidence.md#the-four-floats-are-two-resources-charged-twice)).

- **Was:** nothing in `MisLoad.dll` was thought to index a 40-byte record. The search covered `imul` and `lea`+`shl`,
  and missed `lea eax, [eax + eax*4]` with an `*8` in the addressing mode.

  **Now:** 2026-09-12: ten getters of `IResearch` read the record's fields
  ([The interface over the record](evidence.md#the-interface-over-the-record)).

- **Was:** the last six bytes of a `TRF0` record were read as two packed words.

  **Now:** 2026-09-12: they are six fields, each with a getter of its own
  ([The interface over the record](evidence.md#the-interface-over-the-record)).

- **Was:** the research object's table and the reader's were read as one of 55 slots, so the reader's slot numbers were
  23 too high.

  **Now:** 2026-09-13: they are two, of 23 and 32 slots, and `IResearch`'s own numbers count from the second
  ([The interface over the record](evidence.md#the-interface-over-the-record)).

- **Was:** in openparkan C04 M02's `Enm2` built seven SFW-X Warriors, `speed_cpt` and `speed_c4`, at its first wants'
  `SELECT_FASTEST`, and with its transport they held all 8 of its minds from 63 s.

  **Now:** 2026-12-23: that was openparkan's own. It had function 3 answer 0 at the first takt, where the game gives a
  whole briefing's power, and it holds that power now
  ([What function 41 does for a clan](evidence.md#what-function-41-does-for-a-clan)).

- **Was:** 277 items cost nothing to research because they are what a clan starts with.

  **Now:** 2026-12-30: 277 is the free items of one tree, in 21 of the 29. Over all 29 there are 8,038, and
  3,217 of them are researched from the start
  ([The four floats are two resources](evidence.md#the-four-floats-are-two-resources-charged-twice)).

- **Q:** What being given a clan in the mission editor or in a network game, and not by a capture, does to a
  research centre's research.

  **A:** closed 2026-12-31, read: nothing. The object's clan changes and it loses its clan's map, but it keeps the
  tree it had and its tasks (`Behavior.dll:0x10009244`,
  [A centre captured, upgraded or destroyed](evidence.md#a-centre-captured-upgraded-or-destroyed)).
