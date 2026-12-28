# Mission progression — routes, the Mission handler, messages and objectives

A campaign mission moves on through its player clan's script. That script's
`Mission` handler runs every two seconds. Each run it asks where units stand
and how many robots each clan still has, and from the answers it plays
messages and completes objectives. The mission is won when every primary
objective is complete. This page reads that loop end to end, and walks
Mission 01, *Line of Fire*, through it.

**Every claim is tagged**, as in [15-behaviour.md](15-behaviour.md):
- *measured* is re-derived by `openparkan verify`;
- *read* comes from the disassembly at the address given;
- *derived* follows from the two;
- *guess* fits and is not established.

## Routes are tactical areals — *read*, and *measured*

`data.tma` opens with a list of routes ([04-missions.md](04-missions.md)):
an id and a run of points. They are not paths. They are **polygons on the
ground**, and the areal map calls them *tactical areals*.

- **One areal per route.** `IMission` slot 8 (`MisLoad.dll:0x10001380`) is
  handed the system areal map. It calls `SetTacticArealNum` with the route
  count (`ArealMap.dll` slot 29, `0x10021ec0`). For each areal *i* it then
  gives `SetTacticArealVertexNum` (slot 31, `0x10021f60`) the points of the
  route whose id is *i*.
- **Clan zones are something else.** The same slot hands each clan's zones to
  slot 35 (`0x100220e0`, "Create migration areals for clan"). They are not the
  areas a script tests.
- **The inside test** (`ArealMap.dll:0x10017b90`) counts crossings in x and y
  only:
  - a ray runs from the point toward +x, against the outline closed from its
    last point back to its first;
  - an edge counts when one end is at or above the point's y and the other
    below, and it meets the ray at or to the right of the point;
  - an odd count is inside.
  - `openparkan.mission.Route.contains` is this test.

*Measured*: 34 routes on the 29 missions, and on every mission their ids run
0 to *n* − 1. So every route becomes the tactical areal of its own id.

## Who stands in a route — *read*

A unit's behaviour reports its position, and the areal map keeps a list of
logical ids per tactical areal.

- **The report** (`Behavior.dll:0x1000af70`) runs only for a unit that has a
  logical id. The ticks that call it are listed below.
  - It sends a report when the unit has moved **more than 5 by |dx| + |dy|**
    since its last report, or when its navigation areal has changed.
  - The report is system areal map slot 18 (`ArealMap.dll:0x1001fb40`). It
    takes the id out of every tactical areal's list ("Robot … has been removed
    from tactical areal …"). It then adds the id to the list of each areal
    whose outline holds the unit's x and y ("… has been inserted to tactical
    areal …").
  - After the report, the behaviour tells **message 6** once for each areal
    whose outline holds it: a record whose first word is 6, then the unit's x,
    y and z and the areal's index (`0x1000b0cf`–`0x1000b0f1`). See
    [What message 6 does](#what-message-6-does--read-and-measured).
- **When it runs.**
  - Once, as soon as the id is attached (`0x10005f91`).
  - After that, on `MBehaviour` message 1, the object takt (`0x100059f5`,
    slot 65 at `0x10006350`). That takt needs only flag 2, set when the id is
    attached (`0x10005fc5`), and not the AI's movement or fight flags.
  - The takt fires on a randomised timer: next = now + 31 × 64 +
    rand8 × 46 × 64 ÷ 256 (the words at `0x100039c2`; the timer is
    `0x1004c550`).
  - **The clock is milliseconds** — *read*. The takt's argument is the
    parameter of `MBehaviour::SendMsg`'s message 1, which the game names
    `NEW_GAME_TAKT`: `Terrain.dll`'s atmosphere handles the same message with
    the same parameter (`CAtmosphere::SendMsg(), NEW_GAME_TAKT`,
    `0x10070058` tests the id against 1), and spends it against a span it
    builds as `CAtmData::GetTimeDiffInSec()` **× 1000** (`0x10070134`,
    `0x100701d2`). It is the world's *game* clock, not the wall's: `World3D.dll`
    exports `PauseGameTime` and `ResumeGameTime`, and `Behavior.dll` imports no
    clock at all. The chain is `AniMesh.dll:0x100013cf`, which passes its own
    message 1's parameter on to the behaviour unchanged.
  - So a takt comes **1984 to 4916 ms** after the last, 1.98 to 4.92 s (the
    share is truncated, `sar` by 8).
  - **`rand8` is the low byte of `Behavior.dll`'s own `rand()`** — *read*. The
    timer draws it at `0x1004ce3c`, the CRT's linear generator
    (`seed = seed × 0x343fd + 0x269ec3`, the answer `seed >> 16` held to 15
    bits), masked to 8 bits at `0x1004c574`. Its state at `0x10063c1c` is **1**
    in the shipped file and the only other instruction that touches it is the
    generator's own store, so nothing ever calls `srand` on it: every behaviour
    timer in the module draws from one deterministic stream, the same on every
    run.
  - **A unit's first takt runs at once** — *read*. The timer record's next-run
    dword starts at 0 (`0x100039bc`, beside the 31 and the 46), and
    `0x1004c550` fires on a 0 as well as on a time already past. So the first
    object takt a unit is given reports, and only the waits after it are
    spaced.
- **So the list lags** (*derived*).
  - A unit is re-placed at most every 2 to 5 s, and only once it has moved
    5 m or crossed into another areal.
  - A unit that stops stays on the list where it was last reported.
  - A dead unit reports no more, and **stays on the list until it is
    deleted**, its controller's `+92` ms after it died
    ([What takes a dead unit off](#what-takes-a-dead-unit-off-a-route--read)).
- **The player's hero reports too** (*derived*). Taking a unit over clears
  only the AI's flags `0x10`, `0x20` and `0x40`
  ([29-weapons.md](29-weapons.md#who-may-drive-a-units-guns--read)), not
  flag 2. And 32 of the 36 route tests the scripts make name the hero, which
  the player drives the whole mission (below).

### What message 6 does — *read*, and *measured*

**It is a notice, not a message to itself.** The send is through the
behaviour's own vtable (`0x10059250`), slot 51 (`0x1000d580`), which every
event of a behaviour goes through — an order done (3), a capture (7), a build
refused (`0x102`) or failed (`0x103`), an upgrade's place not found (`0x101`).
It hands the record on twice:

1. to its clan's SuperAI, `+0x4c`, slot 18 (`0x1000d59a`, *"SuperAI
   notified"*), with the unit's logical id;
2. to the game's callback number 5, `+0xa60` (`0x1000d5c7`, *"GamePlay
   notified"*), which `iron3d.dll` files on every unit's and building's record
   (`0x1007e730`, [27-ownership.md](27-ownership.md#teleport-out-0x4000--read)).

**Neither does anything with a 6.**

- **The SuperAI.** Slot 18 (`ai.dll:0x100020a0`) hands the event to the
  dispatcher `0x10005d70`, whose first act is to write the id into
  `dCurrentSender` (`0x10005d7c`), before it tests whether a handler runs
  (`+0x78`) — whatever the event. Then a unit's id runs a handler for events 1,
  2, 3 and 8 alone: event 6 is the table's sixth entry (`0x10005e34`), the
  return at `0x10005e2c`. A building's id runs one for 3 and 7 alone
  (`0x10005da6`–`0x10005dae`).
- **The callback** reads the record's first word and acts on 2, *mine found*
  ([31-packages.md](31-packages.md#the-minerals-search-tick-by-tick--read)),
  and `0x104`, *low resources*, alone (`iron3d.dll:0x1007e776`–`0x1007e79e`).

So a unit standing in a route leaves its id in its clan's `dCurrentSender`,
every report, and nothing else. *Measured*, over the 58 scripts: the variable's
**value** is read in `Fort_Captured` alone — 23 calls in 14 scripts — and
the dispatcher runs that handler straight after writing the captured
building's id into it, with no report in between. The control is the same sweep
asking for the variable as an operand of any kind: it finds those 23 and the
three switches of `c2m3e`'s `PBM_BASE_DEFENCE_Start`, which take the
variable's **index**, 21, as a handler, never its value
([15-behaviour.md](15-behaviour.md#the-jumps--read-and-measured)). Nothing a
script reads sees message 6, and the engine sends none.

### What takes a dead unit off a route — *read*

**Its deletion.** A dead unit is deleted its controller's `+92` ms after it
died, through `KillGameObject`
([26-damage.md](26-damage.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw--read-and-measured)),
and the chain from there reaches the route lists:

1. `DeleteGameObject` ends in the object's slot 1 (`World3D.dll:0x1000888e`;
   one asked for while the world's frame steps its objects is queued, and done
   straight after the step in the same frame, `0x10013a56`–`0x10013b00`);
2. that is `AniMesh.dll`'s `delete this` (`0x10017500`), slot 22, whose
   destructor (`0x100011b0`) releases the behaviour, its slot 1
   (`0x100011de`);
3. the release (`Behavior.dll:0x100057d0`), for a behaviour with a logical id,
   hands the id to the system areal map's **slot 16** (`0x100057fd`);
4. slot 16 (`ArealMap.dll:0x10020e30`) reports the id through **slot 18 with no
   position** (`0x10020e3c`–`0x10020e42`) and then drops it from the
   logical-id map (`0x1002b660`).

Slot 18 with no position takes the id out of every tactical areal's list as a
report does, puts it in none (the test at `0x1001fc15`–`0x1001fc1d`), and
clears where the map keeps it (`0x1001fd28`–`0x1001fd33`). So a dead unit
**stays in the routes it was last reported in** from its death to its
deletion: 2,000 ms on 20 of the 24 chassis, 0 to 11,000 over every controller,
and longer while a part it shed is still in the air
([26-damage.md](26-damage.md#how-a-knocked-off-part-flies--read)). A building's
shell is never deleted, and stays where it reported.

**The search that says nothing else does.** The tactical areals sit at the
system areal map's `+0x98`, `0x2c` bytes apart. `ArealMap.dll` reaches that
displacement at 24 places; those on the system areal map are its constructor
(`0x1001d07a`) and destructor (`0x1001d7a3`), slots 29 to 33 — the count, the
outlines, and slot 33, which hands function 32 the list by value — and **slot
18**, the one that moves an id; the rest are other records' own `+0x98`, such
as an areal node's 16-byte links (`0x100238b3`). The control is the report's
own removal, which the same sweep finds in slot 18 (`0x1001fbaa`). Slot 18 has three callers: the report
(`Behavior.dll:0x1000b02a`) and the behaviour's slot 11 (`0x100086ba`), both
with a position, and slot 16, without. The death itself asks the areal map
nothing: the behaviour's takt sets its killed flag and clears its tasks and
walker (`0x10004d65`–`0x10004df4`).

Function 32 asks for no object: it scans the list slot 33 hands it for the id
(`ai.dll:0x1000c4e3`–`0x1000c51e`). So **a script finds a dead unit in its
route until it is deleted**. Four of the 36 route tests name a unit other than
the hero, any of which can die there: `tut4_pl2`'s second unit, `c3m2p`'s
neutral transformer — whose presence in route 0 completes objective 2 — and
`c3m3p`'s two enemy walkers ([Function 32](#function-32-is-a-unit-in-a-route--read-and-measured)).
The engine took a dead unit off at once; it now keeps it there until its
deletion, as read.

## Function 32: is a unit in a route — *read*, and *measured*

`fn32(route, id)` asks system areal map slot 33 (`0x10022040`) for tactical
areal *route*'s list, and answers 1 when *id* is on it (`ai.dll:0x1000c446`).

- **Arguments.** The first argument is a route and the second a logical id.
- **A correction.** [15-behaviour.md](15-behaviour.md) once read the function
  as two clan numbers. A clan number could not even cover the calls: Mission
  01's script passes 0 to 4 against four clans.

*Measured* over the 36 calls in scripts that missions name, with each operand
resolved to its pool constant or the literal its handler last wrote to it:

- **The first argument** is one of that mission's route ids on 36.
- **The second** is the logical id of a unit placed in that mission on 36.
- **Whose id.** 32 name the mission's hero. The four others are:
  - `tut4_pl2`'s own second unit;
  - a neutral transformer in `c3m2p`;
  - two enemy walkers in `c3m3p`.

## Function 31: how many robots a clan has — *read*

- **The count.** `fn31(clan, mask)` takes the SuperAI that clan *clan*
  created (the per-clan table `0x10055398`, filled by the constructor at
  `0x100016ae`). It counts the entries of that SuperAI's unit list (`+0x8c`)
  whose logical id is set — not −1, which is what the clan's takt leaves in an
  entry it has found lost ([below](#what-takes-an-object-off-the-clans-own-takt--read))
  — and whose type shares a bit with *mask* (`0x1000c2fd`).
- **How units join.** A placed unit joins its clan's list when it is created:
  `iron3d.dll:0x10077511` sends that clan's SuperAI slot 4 event 1 with the
  unit's id.
- **A building is on that list too**, so `CLASS_BUILDING` (`0x80000000`)
  counts a clan's buildings and not its robots. The list `fn31` walks is the
  one function 34 counts by type, the SuperAI's own `+0x8c` (Mission 03,
  [What the scripts ask](#what-the-scripts-ask--read-and-measured-1)), and
  slot 4's event 2 files a building on it beside the units, its type word at
  `+8` and its logical id at `+4` (`0x10001880`, `0x100018ba`, `0x10001934`).
  `fn31` reads those two fields and no other (`0x1000c408`, `0x1000c427`), so
  nothing tells a building from a unit but the type.
- **What reads the buildings.** Four missions end a bonus objective on
  `fn31(enemy, CLASS_BUILDING) == 0` — the enemy base captured or destroyed:
  `c1m4p` (C01 Mission 04), `c2m3p` (C02 Mission 03, "the enemy camp"),
  `c3m1p` (C03 Mission 01) and `c4m2p` (C04 Mission 02). `scr_pl_1`
  (Single.01) and `scr_pl_2` (Single.02) pair it with `CLASS_ROBOT`, for an
  objective that wants the enemy gone entirely. A count that leaves the
  buildings out completes the four bonus objectives as the mission starts.
- **An object leaves the count at its clan's next takt** — *read*: the takt
  walks the list and marks lost every entry whose object is gone or no longer
  the clan's, and a capture files the object with its taker at once. This page
  read the opposite for a round — that nothing ever takes an entry off — from a
  search that could not see the store
  ([below](#what-takes-an-object-off-the-clans-own-takt--read)).
- **What Mission 01 needs** (*derived* from the objectives' text): destroyed
  and captured robots leave their old clan's count, and a captured one joins
  the player's. That is what the game does, and the engine does it the same
  way.

*Measured*, on Mission 01:

- **The mask.** `CLASS_ROBOT` (`0x01000000`) is set on all 9 units' `Type`,
  the hero's `0x1020000` included.
- **Robots by clan** at the start:
  - Plr, the hero alone: 1;
  - Trgt, the five targets: 5;
  - Enm, one warrior: 1;
  - Ntrl: 2, both warriors (`tut1_mf1.dat` and `helic.dat`).

### What takes an object off: the clan's own takt — *read*

**The list is never shortened.** It is an `MArray` (the class names itself in its
own bounds assert, `MArray<T>(%d)::operator[%d]` at `0x10038cd0`) of 32-byte
records. `ai.dll` names the offset `0x8c` in 135 instructions; of the calls that
follow one straight away, **99 are `operator[]` (`0x10002e20`) and 23 are the
count (`0x10002970`)**, and the rest are slot 4's own two. The one insert
(`0x10002da0`, add-if-absent) has exactly **two** call sites, slot 4's events 1
and 2, and there is no erase and no clear.

**What empties an entry is the clan's takt.** Slot 3 (`0x10001780`), once its
deadline has passed, calls `0x10005910` on the clan's brain (`0x1000182d`)
before it runs any handler. That routine walks the list — as the brain's
`+0x10`, the brain sitting at the SuperAI's `+0x7c` — and hands every entry
whose id is not −1 (`0x1000593f`) to `0x10003e40`:

1. it asks the clan areal map's slot 7 for the object by the entry's id
   (`0x10003e55`), and the object's slot 17 for its owner word (`0x10003e61`);
2. an object that answers and whose owner is the brain's own clan number
   (`0x10003e64`) is kept, and handed to `0x100040a0`, which the record's
   constructor calls on a found object too (`0x10003dcb`; not followed);
3. any other entry is **lost** (`0x10003fc0`): its mind is freed (`0x10006530`,
   [23-economy.md](23-economy.md#the-bot-limit-is-the-clans-mind-count--read-and-measured)),
   it leaves its problem (`0x10004010`), and **−1 goes into its id and its type
   word** (`0x10003ffc`–`0x10004003`).

`fn31` and `fn34` pass over an entry whose id is −1 (`0x1000c408`,
`0x10009cd2`), so that is where an object leaves the count. A destroyed
object's owner word reads 65534
([15-behaviour.md](15-behaviour.md#65534-is-a-destroyed-objects-owner--read-and-measured)),
a deleted unit answers no id, and a captured object's owner word is its
taker's: each is lost at its clan's **first takt after it went**, 7 to 8 s at
most, and is counted until then (*derived*). Every clan's SuperAI is started,
with 1 or 2 (`iron3d.dll:0x100a2750`), so every clan's takt runs and every
list is walked; all 101 clans of the 29 missions carry a script (*measured*).

**The taker counts it at once.** A capture files the object on the new clan's
list as it happens: a building's record does it as slot 4's event 2
(`iron3d.dll:0x10032ffa`, from its owner change `0x10032fd0`), and the hero's
Enter does it for a neutral unit as event 1 (`0x1007204d`), straight after the
record takes the player's clan (`0x10072035`) — the "not followed" site
`0x10071cd0` of the table under Mission 03. Slot 4 files nothing an entry of the
clan's still names (`0x100018d5`): a building given back before its old clan's
takt has found it lost is the same entry, counted once; one given back after it
takes a new entry, and event 2 steps function 11's count of its type again
([15-behaviour.md](15-behaviour.md#function-11s-two-bars--read-and-measured)).

**The lost routine has two more callers**, both on an object no id answers: the
let-go (`0x10003e80` at `0x10003ebc`), as a problem lets a unit go, and
`0x10003f20` (`0x10003f54`), which has no direct caller. For the hero's type,
`0x1020000`, it also calls the mission callback with channel 1, kind 2 and the
clan's number (`0x10003fe0`–`0x10003ff3`); `iron3d.dll`'s callback acts on
channels 0 and 2 alone (`0x10060d15`–`0x10060d22`), so that call does nothing.
The game fails a mission on the hero's loss itself
([After the outcome](#after-the-outcome--read-and-measured)).

**Why this page read the opposite for a round.** The search was every store to
a `+4` within twelve instructions of an `operator[]` on one of these lists. The
store is in a method of the record, entered with the record as `this` two calls
below the `operator[]` that found it, and the walk reaches the list as the
brain's `+0x10`, not the SuperAI's `+0x8c`: the trap
[09-method.md](09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them)
calls the wrong coordinates, twice over. Its control was no control for a
record's method either: it found the task slot `+0x14` set to −1 at
`0x1000511a` and `0x1000e0be`, and not at `0x10004073`, where `0x10004010` sets
it from inside the record. The only write of −1 to an id the first reading did
find stands: the record constructor's *object not found* path (`0x10003db9`),
whose record slot 4 refuses to insert (`0x10001913`, `0x10001a1b`).

**Seen**, on C03 M02, in "Let's Play - Parkan: Iron Strategy, Part 6"
(-yNnsqudMzw) and its bonus "Part 6.5" (9SBZOCWv_vE) — both counts fall, as the
walk has them:

- **For a captured building.** `c3m2p` completes its first objective on
  `fn34(BUILDING_GENERATOR) == 3` and calls `OBJECTIVE_PROGRESS` when the count
  is anything else. The objective completes at 53:57 in Part 6, once the third
  generator is the player's. Enemy 2 takes its generator back, and *"Objective
  is completed"* shows again a second or two after the player retakes it
  (59:17). Part 6.5 does the same: complete at 24:35, and again at 32:21. So
  the player's count fell when the building left it, and rose at once when it
  came back: the taker's filing is immediate, and the next `Mission` run, at
  most 2 s on, sees it.
- **For a destroyed unit.** In Part 6.5 a lone *"Objective is completed"* shows
  at 33:32, after objective 1 at 32:21 and before the warbot is taken at 36:10.
  The one objective it can be is the bonus, which `c3m2p` completes on
  `fn31(1, CLASS_ROBOT) == 0` and `fn31(2, CLASS_ROBOT) == 0`. So both enemies'
  robot counts fell to 0 as their robots were destroyed.
- What the recordings cannot show is the lag: a count that falls goes
  unannounced (`OBJECTIVE_PROGRESS` reopens without a word), and when the last
  robot died before 33:32 is not established.

So the objectives that end on a count of 0 are reachable as authored:
`scr_pl_1`'s (Single.01), which completes on `fn31(1, CLASS_ROBOT) == 0` and
*un*completes with `OBJECTIVE_PROGRESS` when the count rises again, the
`CLASS_BUILDING` one beside it and `scr_pl_2`'s pair, and the four campaign
missions' bonus objectives. The engine keeps each clan's list as the game does,
walks it at the head of the clan's takt, and files a capture with the taker at
once (`parkan-sim`, `Progress::walk`).

## When the Mission handler runs — *read*

`iron3d.dll`'s game frame (`0x1005ed85`) does two things, unless the game is
paused (its byte `+0xe8`), the game's state word `+8` is 3
([After the outcome](#after-the-outcome--read-and-measured)), or the level's
state word `+0x710` is 5:

1. It calls SuperAI slot 9 for **the local player's clan only** (the clan
   record at `+0xad0`).
2. It calls slot 3 for every clan.

- **Slot 9** (`ai.dll:0x10001b80`) runs the `Mission` handler.
  - It runs when `timeGetTime` has reached a next-run time, and then sets that
    time to now + 2000 ms.
  - The next-run time is one word for the whole module (`0x10054c68`). That
    is harmless while the frame calls the slot for one clan. Four more calls
    through a `+0x50` pointer's slot 9 in `iron3d.dll` (`0x10064604`,
    `0x10064629`, `0x10067887`, `0x100a2a6a`) were not followed, and may not
    be on a SuperAI.
- **Slot 3** (`0x10001780`) is the clan's takt.
  - It runs every 7000 + rand % 1000 ms, on the wall clock as slot 9 does: it
    runs once `timeGetTime` has passed the deadline at the SuperAI's `+0x860`
    (`0x100017ae`–`0x100017ca`) and sets the next to `timeGetTime` + 7000 +
    `rand` % 1000 as it runs (`0x100017df`–`0x100017f9`). So a late takt moves
    every later one, and a pause, which skips the frame, costs a clan what the
    pause lasted beyond its deadline. A quick save does not pause
    ([14-controls.md](14-controls.md#quick-save-and-quick-load--read-and-seen)).
  - **A unit or a building filed on the clan's list brings the next takt 1.4 s
    nearer** (*read*): slot 4, called for an object that is there and not yet
    on the list, takes 1400 off the deadline as it returns, whichever its event
    (`0x10001a9d`–`0x10001abc`, a 64-bit add of −1400 to `+0x860`). So a
    clan's first takt after a build is the sooner for it.
  - `rand` there is the module's own and **never seeded**: its state starts at
    1 in every game and every clan's takt, function 70 and the design draw step
    the one stream
    ([15-behaviour.md](15-behaviour.md#function-69-sets-how-sloppy-the-ais-design-pick-is--read-and-measured)).
    The first jitter any clan draws is 41 ms.
  - Each run adds 7 to the seconds clock that function 59 reads
    ([15-behaviour.md](15-behaviour.md)), then runs `Problems<n>`.
- **Slot 5** (`0x10001ae0`) runs `Init`, once.
- **The four handlers** the SuperAI looks up by name at construction
  (`0x1000160b`) are `Mission`, `Problems0`, `Mech_GeneratorFound` and
  `Fort_Task_Complete`. Which of the others run, and when, is not read.

So a player script's `Mission` handler sees the world every 2 s. From the
frame, an enemy's or a neutral's `Mission` handler never runs (*derived*), and
an enemy clan does what it does out of its problem handler on its own takt —
[The Convoy's two raids](#the-convoys-two-raids--read-and-measured) is the
plainest case of it.

The engine keeps both clocks: `Progression::tick` runs every clan's takt, which
steps that clan's seconds clock 7 s on and runs its `Problems0`, and then the
player clan's `Mission` handler when it is due.

The handler's variables belong to the SuperAI (`+0x18`,
[15-behaviour.md](15-behaviour.md#how-a-handler-runs)). They keep their values
from one run to the next, and a save writes them
([17-saves.md](17-saves.md)). Mission 01's latches depend on that.

## Messages — *read*, and *measured*

`messages.cfg` maps a `message_index` to a text and a voice
([21-briefing.md](21-briefing.md#messagescfg--the-in-mission-dialogue)).

**The loader** (`iron3d.dll:0x10094e90`) reads four keys from each object:
- `message_index`, `text_resource` and `voice_resource`;
- an optional `info_system` flag (`0x100950dc`). The message history files a
  message that sets it as kind 4 rather than 3 (`0x10095519`); what that
  changes on screen is not read.
- *Measured*: 46 of the 99 messages set `info_system`. They are all 27
  training-campaign lines named `_H` (the help texts, such as Mission 01's
  `T01_H02`…`T01_H08`), and all 19 messages outside the training campaign.
  No briefing line or instructor line (`_I`) of the training missions sets it.

**Playing one.** `MESSAGE_INFO` hands the id to `0x10094e30`, which finds the
message and plays it (`0x100952d0`).

- **The first time**, the message is marked played and its text goes into the
  message history. Its voice goes to `0x10061ac0`.
  - With no speaker given, as here, `0x10061ac0` passes the voice name as
    written to the sound server's slot 4.
  - With a speaker, it appends `_S` or `_B` to the name by the speaker's kind.
- **Any later time**, nothing is voiced. The history gets `iron3d.dll`'s
  strings 6170 and 6223 instead: *"Recieved message is already in history"*
  and *"Press %s to see it."* (spelling the binary's), the key being the one
  bound to `CMD_HELP`, 749, F1 (`0x10095374`, *read* 2026-12-13).
  - **They are not joined: they are the record's two texts** (*read*). A
    history record carries two (`+0x10` and `+0x1c`, filled at
    `0x1009553c` and `0x10095554`). A message's first time gives it its text
    and the empty string at `0x1010a08c`. Heard again, the first is string 6170
    as it stands (`0x1009536f`), and the second is 6223 put through the
    game's `sprintf` into a 256-byte buffer (`0x100c25b0`) with the key's name
    for its `%s` (`0x1009541e`), so *"Press F1 to see it."*.
  - **The box** wraps the first text into its lines and copies the second into
    its footer (`0x1007fb24`–`0x1007fb3b`), where a text cut at six lines puts
    6208, *Press %s to see more*, instead; a box with a footer is a line taller
    (`0x1007ff74`, [35-hud.md](35-hud.md#the-message-box--read-and-measured)). So
    the line is the box's body and *Press F1 to see it.* its white footer,
    1.5 lines under it.
  - **The header** is the message's own: the record's kind is 3, or 4 with
    `info_system`, on both ways through (`0x10095510`), so *from: Training
    assistant* or *from: Information assistant*, never *from: System*.
  - **The help screen's history** is given no line for it. The record goes on
    the list the box is made from, and the page's line (`0x10068480`) is added
    only while the first-time flag handed in `dl` is set (`0x10095559`,
    `0x1007f314`–`0x1007f31a`).

**Voices queue** (`services.dll`, `ISoundServer`, vtable `0x1003a4a4`):

- **Slot 4** (`0x10011ab0`) looks the name up through the resource manager and
  appends the sound to a queue. It starts the sound at once only when the
  queue was empty.
- **Slot 6** (`0x100119e0`) pops the front sound once it has stopped playing,
  and starts the next.
- **Slot 2** (`0x10011bb0`) plays at once, past the queue.
- So two messages asked for in one handler run play one after the other,
  never over each other.

**Which descriptor answers a name** — *read*. `services.dll`'s resource
manager files each descriptor it reads on one of four lists by its `type`
(the loader's third switch, `0x1000a1b4`): 1 at `+4`, 2 at `+0x10`, 3 at
`+0x28`, and **4, 5 and 7 together on the sound list at `+0x1c`**, appended in
the order they are read (`0x10009c1a`). Its slot 6 (`0x1000a520`), which slot 4
above asks, walks that list from its head and asks each descriptor whether it
binds the name (its slot 1); the **first** that does answers with its sound,
and no later one is asked. The game's set-up (`iron3d.dll:0x1005c6c0`) reads
`ui/game_resources.cfg` (`0x1005c887`) before it runs the mission's set-up,
which reads the mission's `mission.cfg` (`0x1005f7fd`, called at `0x1005e091`):
**the game's own descriptors are asked first**, the mission's after them. The
shell reads `ui/menu_resources.cfg` (`0x10007a48`) and its teardown empties
every list (IShell slot 2, `0x100091e0`, the manager's slot 1 at `0x1000926d`).

*Measured*, the control that the order matters or not: the 29 missions' sound
descriptors bind 415 names, a name written twice in one descriptor taken once,
and **none** is bound by `ui/game_resources.cfg`'s 56 or twice in its own
`mission.cfg`. The two interface files bind three names both —
`button_click`, `checkbox` and `hilight` — and bind them alike. So no sound
name in the install resolves differently either way round. The engine asked the
mission's first; it now asks as the game does, the sound list alone.

**Where the voice comes from** (*measured*). The name resolves through the
mission's own resource descriptors ([20-resources.md](20-resources.md)). All
80 messages of the four training missions resolve to a member of `voices.lib`:
- through `briefing_sounds` exactly when the message is a line the briefing
  flythrough speaks;
- through `tutorial_voices` otherwise.

In Mission 01:
- ids 0–10 (`T01_T01`…`T01_T11`) are the briefing's lines;
- ids 11–21 (`T01_I01`…`T01_I03`, `T01_H02`…`T01_H08`) are the ones its
  script asks for;
- every text resolves through `TextRes.cfg` ([20-resources.md](20-resources.md)).

## Objectives and the end of a mission — *read*, and *measured*

**The list.** `mission.cfg`'s `primary_objectives` object gives the objectives
in file order, with exempt 0 (`iron3d.dll:0x1006a79b`). `bonus_objectives`
appends its own, with exempt 1 (`0x1006a96a`). A script names an objective by
its position in that combined list.
- `openparkan.mission.objectives` reads the list.
- Until this reading, `load_cfg` took a line like `objective1 = …` for an
  object header, because it starts with "object". The objectives came out
  empty.

**A script's call.** On channel 0 of the mission callback (`0x10060ce0`):

- **The three objective kinds** work one word, the objective record's state at
  `+0xc` (0 open, 1 complete, −1 failed, [17-saves.md](17-saves.md)), read by
  `0x1006b440` and written by `0x1006b450`. The callback's switch
  (`0x10060d6f`, table `0x10061038`) sends kind 3 to `0x10060e66`, 4 to
  `0x10060f80` and 5 to `0x10060e44`. Neither helper bounds the index.
- **`OBJECTIVE_COMPLETE`** on an objective still open, state 0
  (`0x10060e74`); a failed one is not completed:
  - shows string 5040, *"Objective is completed"*;
  - voices `VOICE_OBJ_COMPLETE` (`vc_obj_cpl.wav` through
    `ui/game_resources.cfg`);
  - sets the objective's state to 1 (`0x10060e89`).
- **The completion test** follows every `OBJECTIVE_COMPLETE`, open objective
  or not (`0x10060f5e`). It runs `0x1006b130`: every objective whose exempt
  word is 0 must be at state 1. When the test passes, the callback sends
  itself `SYSTEM_MESSAGE` with `MISSION_COMPLETE`.
- **`MISSION_COMPLETE`** (`0x10060d9f`):
  - voices `VOICE_MISSION_COMPLETE` (`vc_mis_cpl.wav`);
  - records the outcome, setting the game's state word `+8` to 0 and the won
    flag, the parameter block's `+0x157`, to 1.
- **`MISSION_FAILED`** voices `VOICE_MISSION_FAIL` and records the other
  outcome: state word 1, won flag 0.
- What follows either is [After the outcome](#after-the-outcome--read-and-measured).
- **`OBJECTIVE_FAILED`** on an objective not failed already (`0x10060f8c`)
  shows string 5041, *"Objective has failed"*, with no voice, and sets its
  state to −1 (`0x10060ffd`).
- **`OBJECTIVE_PROGRESS`** on an objective whose state is not 0 sets it back to
  0 (`0x10060e44`–`0x10060e5c`): no string, no voice, and no completion test.
  It is how a script uncompletes an objective whose count has fallen back.
  *Seen* on C03 M02 ("Let's Play - Parkan: Iron Strategy, Part 6",
  -yNnsqudMzw): the generators objective completes at 53:57, nothing shows as
  Enemy 2 takes its generator back, and *"Objective is completed"* shows again
  when the player retakes it (59:17).

Bonus objectives never hold the mission back. A mission with no objectives
would pass the test, but only an `OBJECTIVE_COMPLETE` ever runs it.

*Measured*, over the scripts missions name:
- **A repeated key is still an objective.** The loader walks an objective
  object's property records by index, 40 bytes each (`0x1006a832`–`0x1006a8ec`),
  and never looks up a key. Two files repeat one:
  - Mission 04's `primary_objectives` names `objective4` twice. The game's
    objectives screen lists all six lines (*seen*,
    [below](#mission-04-teleport-end-to-end--derived)).
  - `CAMPAIGN.02/Mission.03`'s `bonus_objectives` names `objective1` twice.
  A reader that keeps one value per key loses a line from each.
  `openparkan.mission.objectives` and the engine's `cfg::objectives` read
  every line (`load_cfg_lines`, `Block::lines`); `load_cfg` and a block's
  `properties` still keep one value per key.
- **Counting every line, all 92** literal objective values fit their mission's
  primary + bonus list. Counting a key once, 90 fit: `c2m3p`'s
  `OBJECTIVE_COMPLETE 2` and `OBJECTIVE_PROGRESS 2` fall past a list of 2,
  where the file has 3.
- Nothing bounds the index (`0x1006b440`).
- Mission 01 lists three primary objectives and no bonus, and its script
  completes 0, 1 and 2.

## Mission 01, *Line of Fire*, end to end — *derived*

`tut1_pl2`'s `Mission` handler, every 2 s. Every route test is on logical
id 1, the hero, which starts inside route 0 (*measured*: a four-point square
whose corners lie at most 2.6 m from its start).

**The route tests.** A route message plays only on a run in which the hero is
in some route after a run in which it was in none. The latch is
`dcl0`/`dcl1`: `dcl0` marks this run, `dcl1` the one before. If the hero is in
two routes at once, both messages play. Walking straight from one route into a
touching one plays nothing.

| run finds | then | message says |
|---|---|---|
| the hero in route 0, its start | messages 11 and 14 | `T01_I01` welcome; `T01_H02` movement, and the message history |
| the hero in route 1 (x 441–713, y 322–677) | 21 | `T01_H08` zoom, infravision and the map |
| the hero in route 2 (x 671–1020, y 268–667) | 16 | `T01_H03` selecting guns 1–4 and firing |
| the hero in route 3 (x 610–1008, y 666–938; both neutrals stand in it, *measured*) | 18 | `T01_H05` capturing a neutral warbot |
| the hero in route 4 (x 364–969, y 961–1392, the north) | 20 | `T01_H07` ordering an attack |

**The count tests.** Each plays once, held by its own `df` flag.

| run finds | then | message says |
|---|---|---|
| Trgt robots < 5 | 17 | `T01_H04` guided missiles |
| Trgt robots = 0 | objective 0, then 12 | `T01_I02` targets done, find some troops |
| Ntrl robots = 0 and Plr robots ≥ 2 | objective 1, then 13 and 19 | `T01_I03` go north; `T01_H06` the troops menu |
| Enm robots = 0 | objective 2 | — |

The objectives are those of `mission.cfg`: "Destroy all the targets on the
island", "Capture the neutral warbots", "Destroy the enemy warbot".

- **The end.** The mission is complete on the run that completes the last of
  the three, in any order.
- **Capturing alone does not win it.** Objective 1 wants Ntrl to have no
  robots left, both `tut1_mf1` and `helic` gone. It also wants Plr to have
  two: the hero and at least one captured warbot. A capture wins the mission
  only when it is the last of the three objectives done.
- **The voices of a completion** all go through the one queue, in the order
  they are asked for:
  1. `VOICE_OBJ_COMPLETE`;
  2. straight after it, `VOICE_MISSION_COMPLETE`, when that was the last
     objective;
  3. then the messages the handler asks for next.

## Mission 02, *The Constructor*, end to end — *derived*

`CAMPAIGN.00/Mission.02` on Tut_2: capture a factory, build a warbot in it,
fly the warbot to an island and capture the Outpost there. The mechanics it
leans on have their own pages — entering and taking a building
([27-ownership.md](27-ownership.md)), the factory's screen and its production
(36-factory.md), the designer (37-designer.md, 38-designs.md), boarding and
flying a bot (39-boarding.md). This section is the mission as its files and
its script drive it.

### What the mission places — *measured*

| clan | index | type | minds | script | zones |
|---|---:|---|---:|---|---|
| `Plr` | 0 | 1, player | 2 | `tut2_pl2` | — |
| `Anml` | 1 | 0, nature | 5 | `tut2_en` | (1068.8, 1076.8) inner 20, outer 40; (915.1, 990.0) inner 20, outer 50 |
| `Ntrl` | 2 | 3, neutral | 5 | `tut2_nt` | — |

`Plr` and `Anml` are hostile to each other both ways; `Ntrl` is neutral to
both, and both to it ([04-missions.md](04-missions.md)).

| logical id | what | clan | where |
|---|---|---|---|
| 1 | the hero, `tut2_p.dat` | `Plr` | (300.3, 556.1) |
| 2, 3 | two medusas, `tent.dat` | `Anml` | (924.3, 987.4), (908.2, 986.5) |
| `CLASS_BUILDING`\|1 | the Large Factory, `lplant01.dat` (`fr_b_plant`, Type `0x80000010`) | `Ntrl` | (392.4, 788.7) |
| `CLASS_BUILDING`\|3 | the Outpost, `shang01.dat` (`fr_l_angar`, Type `0x80000040`, with a shield generator) | `Ntrl` | (1289.1, 793.5), on the island |
| `CLASS_BUILDING`\|5 | a generator, `gener01.dat` | `Plr` | (874.0, 330.4) |

Four trees make up the rest. There is no mine or storage, so the factory
screen's Ore reads 0% the whole mission ([23-economy.md](23-economy.md#what-the-hud-shows--read)).
The player's two minds are one for the hero and one to spare — the hero takes
its entry as the mission places it, *read* — so the player
can have **one bot besides the hero** ([23-economy.md](23-economy.md#the-bot-limit-is-the-clans-mind-count--read-and-measured)).

**The island is ringed by a lake bed.** Tut_2's water is 126 faces, all at
z 150. Under it 103 level-0 faces carry the bed bit, z 115.8 to 150. The
bed-free ground joined to the Outpost's face is 52 faces, x 1219.5–1368.6,
y 729.0–954.4, z 150 to 151.67, and it touches the mainland nowhere: the
shortest way off crosses 49 m of bed. A walker whose sphere meets a bed under
shallow water dies ([24-motion.md](24-motion.md#water-and-lava-beds-kill--read-and-measured)),
so the island can only be reached by air.

### What the scripts ask — *read*, and *measured*

**Only the player's script does anything.** `tut2_en` and `tut2_nt` call
function 19 in `Init` and have no other node. The medusas and the neutrals run
on their behaviour's defaults. `tut2_pl2` calls functions 19, 30, 31, 32 and
**52**, the one the others do not: a building's owner.

**Function 52** (`ai.dll:0x1000e0e4`) asks the clan areal map (the SuperAI's
`+0x3d8`) for the object with the logical id. That map's slot 7 hands the
question to the system areal map's slot 21, the object by logical id
(`ArealMap.dll:0x10001a40` → `0x10021020`). No object gives `ERROR`,
`0xffffffff` (`0x1000e153`); otherwise the answer is the object's slot 17
(`0x1000e165`), its owner word
([15-behaviour.md](15-behaviour.md#65534-is-a-destroyed-objects-owner--read-and-measured)).

- **The argument.** `dT1 = CLASS_BUILDING|1` is the constant `0x80000001`,
  the Large Factory's `LogicalID`, and `CLASS_BUILDING|3` the Outpost's.
- **The answer is a clan's index** (*derived*). The script compares it with
  `d0`, 0, which `varset.var` also names `PLAYER_CLAN`. Players come first in a
  mission's clan list: on all 28 missions with a player clan, index 0 is one
  (*measured*). A destroyed building answers 65534, and only an id with no
  object answers `ERROR`.
- **The failure branches never fire in play** (*derived*). A building that
  dies keeps its object, whose owner word reads 65534
  ([26-damage.md](26-damage.md)), so its id never stops answering. Nor can
  either building die of rounds: a plant's and a hangar's node 0 has no
  level-0 geometry to strike, and that a blast cannot reach it is docs/26's
  *guess*. The hero's death still fails the mission
  ([After the outcome](#after-the-outcome--read-and-measured)).
- **For an engine that answers 0 to a function it does not know**, both
  captures read done on the first run.

**The route tests** are Mission 01's latch, on the hero's id 1: a message
plays on a run that finds the hero in some route after a run that found it in
none. The hero starts inside route 0, a square whose corners lie 9.7–9.9 m
from it.

| run finds | then | message says |
|---|---|---|
| the hero in route 0, its start | 6 | `T02_I01` capture the Large Factory, the building with three pipes |
| the hero in route 1 (x 146–671, y 593–844, about the factory; a notch x 347–438, y 698–823 leaves the building out) | 10 | `T02_H01` capturing buildings: go inside, get on the green platform |
| the hero in route 2 (x 207–616, y 874–1008, north of the factory) | 12 | `T02_H03` the factory's assembly line and repair station |
| the hero in route 3 (x 509–651, y 1054–1236) | 13 | `T02_H04` the animals' habitat and the medusas |
| the hero in route 4 (x 919–1289, y 665–1127, from the medusas' eastern pasture, which it holds, over the lake's western half onto the island's western part) | 14 | `T02_H05` large warbots: Tab, Enter, and Escape to get out |

**The count tests**, each held by its own `df` flag:

| run finds | then | message says |
|---|---|---|
| function 52 of the factory = 0 | objective 0, then 7 and 11 | `T02_I02` the factory runs itself; `T02_H02` the constructor button |
| `Plr` robots = 2 | objective 1, then 8 | `T02_I03` get out: the warbot comes out through the factory gates |
| function 52 of the Outpost = 0 | objective 2 | — |
| `Anml` animals (`CLASS_ANIMAL`) = 0 | objective 3, then 9 | `T02_I04` the enemy is done for |

- **"= 2" is exact, and cannot be overshot.** The hero is one robot and the
  minds allow one more, so the count reaches 2 with the first bot built and
  stays there (*derived*).
- **The objectives** are `mission.cfg`'s three primary ones — "Capture the
  Large Factory", "Build a warbot", "Capture the Outpost on the island" — and
  one bonus, "Destroy hostile animals". The script completes 0 to 3, so the
  mission is won on the run that completes the last of 0, 1 and 2; the medusas
  may be left alive.
- **Messages 0–5** (`T02_T01`…`T02_T06`) are the briefing's lines.
- **Message 100**, `T02_H06` — flying a warbot, PageUp and PageDn — is never
  asked for by the script. `iron3d.dll` asks for it itself (`0x100638a7`) in
  game mode 4 when the unit the player takes over is a flyer: `0x10075f70`
  tests the unit's property `0x207`, its chassis type, for 1. That call is
  part of boarding (39-boarding.md).

### The medusas — *read*, and *measured*

`tent.dat` is one record, `A_L_03`, "L Brainless Tentacle": a `BTLU` creature
with the flyer profile `chas_fly.var`, Type `CLASS_ANIMAL`.

- **Its controller**, `a_a_l3.ctl`: a battery, an engine, a turret, a radar
  of range 500, and one gun. Top speed 13 m/s forward and 2 across and up
  ([24-motion.md](24-motion.md)).
- **The gun** never runs dry and fires every 0.83 s, 0.333 of stroke and 500 ms of interval, with no
  wait of the AI's on top ([29-weapons.md](29-weapons.md#how-the-ai-fires--read)): *seen* here, 12
  spits in 9.1 s (VUOXXTEuxeQ, 3:21.45–3:30.6). Its round, `ba_a_03`, flies at 90 m/s for 200 m and
  does 400 in a blast of radius 5; no follower takes the gun, so it has no target of its own and no range, and it is seen to
  spit from about 285 m, short.
- **Its nodes**: 13; node 0 has 2,500 hit points, eleven have 500, one has 1,
  and node 0 blows up with `selfexp_anl_03a.exp`.

**What they do.** With no order an animal migrates
([31-packages.md](31-packages.md#migrate-an-animals-pasture--read-and-measured)).
Both medusas start 7.7 and 9.6 m from the centre of the western pasture, and
their clan changes pasture every 60–180 s at random. A grazing medusa shoots at
nothing. It attacks a hostile unit — the hero, or the player's warbot — that
comes within 20 m of the current pasture's centre (*derived*), and anything that
hurts it, whatever its radar holds: shot from off its pasture it goes for the
firer for 20 s, held within 70 m of the western pasture's centre or 60 m of the
eastern's (*read*, [31-packages.md](31-packages.md#a-hit-pulls-a-unit-in--read)).
The briefing's `T02_T03` says as much: they attack only those who trespass on
their territory.

**How fast a medusa can be asked to fly** (*measured*, then *derived*).
`a_a_l3.ctl` is a mode-2 controller of 216 states, every one driven by
velocity, and 24 of them anchors
([24-motion.md](24-motion.md#section-1-is-the-animation-state-graph--read-and-measured)).
Twelve anchors hover, with a velocity box of ±0.1 m/s on every axis. The twelve
that move take a forward speed of 0.1 to 7 m/s or 5 to 10 m/s with a sideways and
an upward part of −0.1 to 5.5, or the same boxes mirrored backwards, down and to
the left: a medusa can climb only going forward and sink only going back, at
5.5 m/s or less. The planner only moves to an anchor whose boxes hold the
machine's velocity (`Control.dll:0x100051c0`), and with none to go to it queues
the path back to the anchor it is in (`0x1000531a`).

**What it is asked for** (*read*). Its walk's speed is its full 13 m/s:
`Speed_MaximumFactor` is 1 for every behaviour, the difficulty block's compiled
default, since no `diff_*` profile is ever loaded
([26-damage.md](26-damage.md#the-difficulty-block-every-behaviour-holds--read-and-measured)).
And its walk points are not at the pasture centre's height: the walker gives an
animal's each 45 to 95 m over the ground, drawn afresh
([24-motion.md](24-motion.md#a-flyers-walk-points--read-and-measured)).

**Whether a walk leaves the hover** (*read*, and *measured* on openparkan's
engine). A hovering medusa plans only at an anchor, and its hover's anchors are
states 0 and 23 of a cycle of 24 states of 166.7 ms, so one comes round 3.83 s
after the last (`Control.dll:0x100051c8`). ~~The velocity the planner tests is held
to the live top speed, 2 across, 13 forward and 2 up, so the climb is always
inside a moving box;~~ — *corrected* 2026-12-24: it tests the velocity as the Wizard asks
it, and the step holds it after. The climb, to 5.5 m/s, and the forward speed are inside one
while the walk's first segment from rest ramps through 0.1 to 10 m/s
([24-motion.md](24-motion.md#a-flyers-walk-points--read-and-measured)). Past
10 the segments after it start from the walk's 13 m/s, and the hover holds the
whole walk, drifting at 0.1 m/s; caught inside, the medusa flies on in its moving
anchor, which the planner keeps while none applies (`0x1000531a`), until the
walk's stop. A first leg to a point 45 to 95 m up is steep, its forward ramp slow,
and the anchor catches it: placed 10 m over the ground, unprovoked, Mission 02's
medusas stand 16 and 15 m over it after 60 s, 21 and 23 after 120 s and 35 and 69 after
200 s (2026-12-24, one draw; 25 and 40, 31 and 48 before that day's planner). A level
leg ramps past 10 m/s about 2.4 s in, and its walk leaves the hover only if it
began within that much of the next anchor.

**Seen frame by frame** (2026-12-15, at the field of view of 1.3 rad across,
631 pixels to a radian on the 960-wide frame). From 196.0 to 199.0 s, both
medusas hang against the sky 10.9° to 14.2° above the highest ground beneath them
in the frame. The hero runs toward them at 50 km/h from 193 s, its autocannon has
read 499 since 100 s, and its first shot is at 199 to 200.5 s. At 203.5 s the
target panel reads the farther one at 229 m, so at 196 to 199 s it was at least
that far, and at least 42 m over the ground under it (32 m at a field of view of
60°); the nearer one is not ranged then. At 203.5 s the targeted one, 229 m off at the sight's centre, is 13.2°
above the bottom of all the sky the HUD leaves in its column: at least 50 m over
the ground. The panel reads 215 to 226 m from 204.5 to 221.5 s, and the hero
stands still from 204.5 to 208 s. **So the recording's medusas hang high before
anything provokes them**, at the walker's heights, and fight from there. The dark
domed shape low over the valley floor at 193–194.5 s is on the floor still at
224.5 s, after the last medusa's target panel emptied at 222 s: not a medusa. By
elimination it is one of the mission's four trees (an `s_tree_29` stands at
(673.6, 1146.0), by route 3).

**Remembered by the player** (2026-09-22): the game's medusas *"usually stay in
one place until provoked by attacking them"*, and are not remembered flying. The
engine once held them low on that account, each walk point kept at the walk's own
height and at least 15 over the ground, a stand-in; ~~what holds the game's
medusas low is not established~~ — **nothing does** (2026-12-15): the recording
shows the farther at least 42 m up before any fight, and the stand-in is gone. Its level
legs were what held its medusas in their hovers. Hanging high over their pasture,
openparkan's medusas stay within about 20 m of it until the clan's timer moves
them on.

**A medusa off its pasture** (*read*, *measured* on openparkan's engine, and
*seen*). The migrate task's point always lies in the clan's current pasture
(`Behavior.dll:0x1002cba0`), for the walk it starts with and for the one that
follows a fight, so as read a medusa off its pasture is always sent there; what
moves it is the lottery above. On C01 M02, *The Arrival*, whose clan may pick a
pasture 500 m from its medusas, the engine at `aee5268` held one medusa's
hover for its first, level walk: the anchor 3.83 s in found 10.2 m/s forward, and
the medusa drifted 4 m across and 3.4 m up in 45 s. Its next walk was caught at
52.8 s at 4.75 m/s forward and flew off towards the pasture; shot at 60 s, it fought,
and the walk after the fight was found at 74.4 s at 10.3 m/s forward, −0.7 across
and −1.1 up, and held. The queued case, a grazing walk held and a fought one
flown, was the same draw the other way: at `9d6784a` the same probe holds both,
the first anchor finding an unclamped climb of 14.4 m/s (the top-speed clamp was
read later), and nothing in that commit told the two walks apart. With the
walker's heights the first walk's leg is steep, the anchor 3.83 s in finds
1.57 m/s forward, and the medusa flies the 500 m to the pasture in about a minute,
82 m over the ground at the end. What the game did is **not seen**: in both
recordings of *The Arrival* the one medusa targeted that fights the hero
(`GOg6Dy_K-F8`, 308–314 s, 246 to 219 m off, closing about 1 m/s while the hero
stands) dies at 314.5 s, and Part 1's (433–458 s) is never fought. **The engine
follows the read**: shown the recording's heights and this, the player chose on
2026-12-15 that a medusa off its pasture flies there unprovoked, as the migrate task
sends it, over the 2026-09-22 memory of medusas staying in one place.

**Its turret is its chassis's own** (*read*, and *measured*). An animal carries no turret
part: `a_a_l3.ctl` holds the turret component, entries 1 and 2, beside the states. So do the
other four animals' and one chassis no unit file uses, `r_l_06`: 6 of the 63 `BTLU`
records in `objects.rlb` (*measured*). Their channels pose the mesh as any controller's do. The part load
runs the channel init over every part's controller (`Control.dll:0x1000903c` →
`0x10009950`), which gives each channel not flagged 4 its node's own segment, frames A = −1
and B its first and last, and the node plays first + v × (last − first) whatever state the
rest of the body plays ([07-objects.md](07-objects.md#how-the-engine-plays-it--read)).

| animal | yaw channel | pitch channel | its point | the gun's barrel point |
|---|---|---|---|---|
| `a_l_01`, the tushkan | node 1, frames −1, flags 5 | node 7 `GP`, frames 1–3, from 0.275, 1.919 rad | none | `Dir` on `GP` |
| `a_l_02`, the bird | node 0, frames −1, flags 5 | node 18 `GP`, the same | none | `Gun_Y` on `GP` |
| `a_l_03`, the medusa | node 0, frames −1, flags 5 | node 12 `GP`, the same | none | `Gun_Y` on `GP`, 2.55 ahead |
| `a_l_04` and `a_l_05`, the spiders | node 0, frames −1, flags 5 | node 7 or 9, frames 43–45, from 0.5, 2.442 rad, a follower (8) | `GunM_Y`, `GunB_Y` | the same, on it |

So the yaw channel, flagged 4, poses nothing on any of the five: the body turns, not a
turret. The pitch channel tilts a `GP` node that carries no geometry (all its slots `0xffff`),
and on the medusa and the bird `GP` hangs straight off node 0. On the spiders the bite's
barrel channel and the three that take its value (`0x40`) play the fangs, frames 46 to 48.

**How its gun aims** (*read* 2026-12-18). The turret hands each gun the yaw channel's
second point and the pitch channel's point as its sight (`0x10028130`: `+0x114` and
`+0x110`). The shot converges on what the sight meets only where neither is −1
(`0x1002a316`–`0x1002a32b`); otherwise the round leaves its barrel's control point along that
point's own direction (`0x1002a302`–`0x1002a310`). On the tushkan, the bird and the medusa the
pitch channel names no point, so the round goes where `GP`, tilted by the pitch channel's
value, points it, and across the ground where the body faces.

**What the trace asks of the channels is what it asks of any turret's.** In `CIS_POINTTRACE`
the takt fetches the yaw channel's two points and no other (`0x10027545`, `0x1002755a`): the
pitch's angle takes `TurretCenter`'s position and direction and the traced point, and nothing of
the pitch channel but its first value and span (`0x10027826`–`0x10027933`), so a pitch channel
with no point is asked as one with a point is
([30-turrets.md](30-turrets.md#aiming-and-the-camera--read-and-measured)). Nor do the two yaw
points stand in one place on three of the five (*measured*, `animals.rlb`'s `.cpt`):

| animal | `TurretCenter`, its direction | `TurretDirect` from it | the yaw asked |
|---|---|---|---|
| the tushkan | on node 6, +z | 0.28 m along −y | its bearing ÷ 1 rad |
| the bird | on node 0, −z | 2.76 m along −y | the same |
| the medusa | on node 0, −z | 0.79 m along −x | the same |
| the two spiders | on node 0, +z | none: both at the origin | 1.5708, a quarter turn of a 1-rad span, whatever the point |

On a spider the first point less the origin is nothing, and every build of `g_FastProc`'s
normalise leaves nothing as it is: the x87 table gives a large finite reciprocal
(`Ngi32.dll:0x100246b0`), the 3DNow! and P6 builds put 1 for a square of 0 (`0x1001bd10`,
`0x1001fdd0`), and the two SSE builds hold the square to `0x02200000` before `rsqrtss`
(`0x1001d7b0`, `0x1001d7f0`). So the dot is 0, the angle its acos, π/2, and positive, the cross
being nothing (`0x10027013`): the spider's yaw is asked 0 + π/2 ÷ 1, which its step wraps to
0.5708. The yaw channels pose nothing on any of the five, so what the yaw asks moves nothing; it
counts only in the share of the aim the fight module reads, its gap closing as the channel steps
to it. **The pitch is the traced point's rise over `TurretCenter`'s level**, + 0.275 on a span of
1.919 rad on the three, + 0.5 on 2.442 on the spiders, whose pitch channel is a follower.

*Measured on openparkan's engine*, the three with no sight attacking the hero from about 60 m off,
20 s each: the barrel's rise is within a median 0.5° of the line to the hero on the medusa
(C01 M02; −5.4° to 2.9°), 1.7° on the bird and 2.6° on the tushkan (C02 M03; the tushkan's
gait swings it −22° to 19°). So the pitch the trace asks tilts `GP` to the target's height. But
openparkan's animals faced elsewhere while they fought, the barrel's bearing 99° to 121° off the
hero's at the median, and ~~what turns an animal's body to its target is not read~~ it is
read now: its walk ([below](#what-turns-an-animals-body--read-and-measured)).

**The engine** poses an animal's channels so since 2026-12-18
(`c03_m01s_spiders_bite_on_their_channels_own_segments_while_their_bodies_play_their_states`);
it had played the chassis's states on every node, and posed the gun's points through a turret
part's chain at rest, which put the tushkan's and the spiders' a head's or a neck's sway off.
Its trace asks every animal's channels as read (`c01_m02s_medusa_shot_by_the_hero_turns_on_it`,
the medusa's barrel at the hero's height), where it had asked the three with no sight nothing
and the spiders by a nudge. ~~Its three with no sight still fire straight at the traced point,
not along the barrel, since their bodies do not face it.~~ Since 2026-12-18 their rounds leave
along the barrel, an animal's attack takes its target's own place on three picks in ten and picks
again on its own timers, as read
(`an_animal_goes_straight_at_its_target_on_three_picks_in_ten_and_re_picks_sooner`).

**Destroying both** empties `Anml`'s count, which completes the bonus
objective with `T02_I04`. A dead medusa leaves the count at `Anml`'s first takt
after it dies, its owner word then 65534
([What takes an object off](#what-takes-an-object-off-the-clans-own-takt--read));
the recording below shows it happen.

#### What turns an animal's body — *read*, and *measured*

**Nothing aims it at its target: its walk alone turns it** (*read* 2026-12-18).

- **A unit the AI drives turns by the Wizard's spin.** The Wizard writes (0, 0, s) through
  `IControl` slot 4 each takt, s turning the hull toward the heading of its movement curve
  (`Wizard.dll:0x10003750`, [24-motion.md](24-motion.md#how-the-ai-drives-a-machine--read-and-measured)),
  and its 21 slots (`0x1000c190`) are its messages, its takt, movement points and their clearing,
  and no-ops (`0x10002b20`): none takes a heading or a point to look at. In the three modules the AI runs in, nothing else turns
  a unit: of the calls at `+0x10` (slot 4) and `+0x48` (slot 18, `SetNormAngle`) that may be on
  interface `0xa` (`analysis/slotcalls.py 0xa 4`, `0xa 18`), `Wizard.dll` has its one, `ai.dll`
  none, and of `Behavior.dll`'s 14 at `+0x10` ten take their object in `ecx`, push three words or
  pass a value in a register, and are no spin, and four are a network mirror's motion (`0x1001fc00`, reached from `MBehaviour`
  slot 7, `0x1000cad0`, only for a behaviour with bit `0x10` of `+0xa04`, `bMirror`); none at
  `+0x48`. Outside them the calls that may be on it are the player's input rows
  (`World3D.dll:0x1000fb40`), the gun's shot on the round it spawns (`Control.dll:0x1002a59a`),
  set-up and draw code, and `iron3d.dll`'s game-message callback (`0x1005fa50`), ~~which was not
  followed~~ which turns nothing (*read* 2026-12-18, below). The turret lock, which brings a
  hull round under its turret, is a driven unit's alone
  ([30-turrets.md](30-turrets.md#the-hull-follows-the-turret--read-and-measured)).
- **The game-message callback calls neither slot** (*read* 2026-12-18). `slotcalls.py` charges it
  with 14 calls at `+0x10` and 5 at `+0x48`, because its coverage runs the routine on into the
  next, which nothing calls directly. Read whole, `0x1005fa50`–`0x100608f0` switches on its second
  argument, 0 to 14 (the table `0x10060804`), and its own calls at those offsets are:
  - the five at `+0x48` (`0x1005fb1f`, `0x1005fb82`, `0x1005fde0`, `0x1005ff99`, `0x100600d5`),
    each on what `services.dll`'s `getNetManager` answers (`0x100cd036`), in the network cases 4,
    6, 7, 10 and 12;
  - three at `+0x10`: the new owner's SuperAI's slot 4, event 2 for a building (`0x10060418`) and
    event 1 for a unit (`0x1006058d`), and the landscape's `AttachChild` with −1 for a parentless
    unit (`0x1006045a`), all in case 1, an object come into the world, which a load and the
    world's own adds send (`World3D.dll:0x100082ed`, `0x100087c4`, `0x100094c3`, `0x1000974a`,
    `0x1000a139`).

  The other 11 at `+0x10` lie in `0x100608f0`, the interface pass, a callback the game pushes
  for its draws: render-state reads and the GUI server's black box. The callback's one query for
  interface `0xa` (`0x100604c4`) is that same parentless unit's, and it calls slots 12 and 8 on
  it, the matrix with its rotation copied unchanged and 12 m over the surface under it
  ([17-saves.md](17-saves.md)). Case 2, an object gone, drops records and strikes it off the target
  lists, and case 14, the editor's select, hands a target to turrets through interface `0x202`
  (`0x10091a80`): no case turns a body. The control is the same tool asked the same: it finds
  the Wizard's spin at `+0x10` on the interface it keeps at `+0x5c` (`Wizard.dll:0x10003883`).
- **Where an animal's attack walks** (`0x10027f80`). Against a unit, its target's place less the
  direction to it × 50 to 100 and up to 80 to either side, as any attacker's; but an animal
  (type bit `0x20000000`) draws first, and under 0.3 of `rand()` ÷ 32767 takes **the target's
  place itself** (`0x100281c8`–`0x100281f4`). It picks again every 5 to 10 s while it fights
  and every 4 to 8 s while it nears (`0x10027091`–`0x100270c0`, `Attack_Nearing_ChangeTrajectory`
  not doubled), where any other unit's two are 8 to 16
  ([31-packages.md](31-packages.md#the-attack-tick-by-tick--read)).
- **It shoots only while it walks, and only at what it faces.** The fire control does nothing for
  an animal whose walker is idle (`0x10024069`), and lets its gun fire only with its body within
  31.8° of its target across the ground (`0x10024f3f`,
  [29-weapons.md](29-weapons.md#how-the-ai-fires--read)). An order given while it faced its
  target stays on its gun, whose gate a spider's guided round holds to 45.8° of the barrel, and that is what
  a recording shows of it
  ([29-weapons.md](29-weapons.md#an-animals-body--read-seen-and-measured)).

So an animal that fights from afar flies toward its target, its body within the angle that its
point's 80 m aside makes, and its round, leaving along the barrel, goes that way at the target's
height. Within about 100 m its points fall beside it or behind it, three picks in ten excepted,
and it holds its spit while it faces away. The tushkan, the bird and the medusa aim nothing across the
ground but by walking.

*Measured on openparkan's engine* since 2026-12-28, when its gun lost a wait it never had and its fire control
gained the timer it picks its target by: C01 M02's medusa, shot from 120 m over eight draws, spits 0 to 12 times
in the attack that follows, 50 in all, every round along its barrel and across the ground a median 13° off the hero.
Four of the 50 are more than 32° off, 41° to 106°, and each left within 0.6 s of its facing him: an order waits out the
gun's interval while the body turns on (`c01_m02s_medusa_spits_along_its_barrel_where_its_walk_has_turned_it`). With the wait, over six draws
of its stream, it spat 3 to 9 times from there and 0 to 7 from 60 m, never more than 37° off him. Before
2026-12-24 it was not asked to face him: 9 or 10 on every draw, from 60 m as much as 178° off.

### Seen in a recording

Timings from a 30 fps recording of the mission, played through. Each line is
the first frame that shows it, sampled every 2 s, or every 0.1 to 0.5 s where a
time is given to a tenth.

| time | what |
|---|---|
| 0–69.5 s | the briefing, ending in black |
| 70.5–76.5 s | the objectives screen, "Primary objectives" and "Additional objectives" ([35-hud.md](35-hud.md#the-objectives-screen)) |
| 76.5 s | the cockpit, `T02_I01` already up: asked while the objectives screen hid it |
| 88 s | `T02_H01`, route 1 |
| 106.4 s | the factory screen opens, its message box reading "Building is captured" from the System. Objective 0, `T02_I02` and `T02_H02` are not seen: the designer covers the screen from 107.8 s, and when the factory screen is back the box's 20 s are long past |
| 107.8–155.5 s | the designer |
| 156–157 s | the factory screen, the design listed |
| 178 s | `T02_H03`, route 2 |
| 194 s | `T02_H04`, route 3 |
| 196–222 s | two medusas hanging high, the farther at least 42 m over the ground, unprovoked from 196 to 199 s; the hero fights them from 199 s, 215 to 229 m off, and green acid lands around it ([The medusas](#the-medusas--read-and-measured)) |
| 219.0 s | objective 1 and `T02_I03`: the warbot exists |
| ~227 s | objective 3 and `T02_I04` |
| 236 s | "Recieved message is already in history": a route the hero had been in before |
| ~249 s | the hero boards the LFW-2 Warrior; `T02_H06`, message 100 |
| 268–286 s | "already in history" again, in flight |
| ~312 s | `T02_H05`, route 4, with the hero inside the warbot over the lake |
| 340.5 s | "Building is captured": the Outpost |
| 341.5 s | "MISSION COMPLETE !" |

Three things follow from it.

- **The hero's route follows the bot it rides.** Route 4 lies 500 m east of the
  factory, where the hero boarded, and its message plays while the hero is
  aboard.
- **The warbot took 63 s** from the design's acceptance (about 156 s) to the
  handler run that counted it. A free bot of a large chassis in a large
  factory is timed at 60 s ([23-economy.md](23-economy.md#construction--read)),
  and the plant has `FreeBotNum` 100; the handler runs every 2 s.
- **The screenshot's "Energy 5%" is a moment in a climb.** As the factory
  screen opens, Energy reads 1% at 106.4 s and 20% at 107.7 s, about 15 points
  a second, while Ore flashes 0% on and off each half second. The display steps
  a point toward its target at most every 0.05 s
  ([23-economy.md](23-economy.md#what-the-hud-shows--read)); if that is tested
  once a frame, at 30 frames a second a step waits every other frame, 15 a
  second (*derived*). The target itself is not derived here.

### For an engine

1. **Answer function 52**: by logical id, the owner's clan index — 65534
   once destroyed, `ERROR` for an id with no object.
2. **Count what the missions count.** A bot the factory builds joins `Plr`,
   and a dead medusa leaves `Anml` at `Anml`'s next takt.
3. **Report the hero's route from the bot** while it rides one: from the bot's
   place with its y lowered by the bot's node-sphere radius, 11.65 on the L-2f,
   where the game frame puts the hero's object every frame
   ([39-boarding.md](39-boarding.md#boarding--read)).
4. **Let the medusas graze and defend** as above, from `Anml`'s two zones.
5. **Ask for message 100** the first time the player takes over a flyer, in a
   training mission (game mode 4 is a mission of campaign 0, *read*:
   [21-briefing.md](21-briefing.md#the-launch-mode-and-what-mode-4-is--read-and-measured)).
6. **Win** when objectives 0, 1 and 2 are all complete, whatever objective 3 is.

## Mission 03, *The Field Base*, end to end — *derived*

`CAMPAIGN.00/Mission.03` on Tut_3. The hero captures a generator and a bunker,
has the builder put up a mine, builds four warbots and destroys the enemy
patrol that comes for the base. The mechanics it leans on have their own pages:
- taking a building by its pod
  ([27-ownership.md](27-ownership.md#capture--read)) and walking in through its
  doors ([24-motion.md](24-motion.md#walking-into-a-building--read-and-measured));
- building a building ([32-builder.md](32-builder.md));
- the factory and the designer (36-factory.md, 37-designer.md);
- command mode, which the bunker opens, and its commander panel (40, 41).

This section is the mission as its files and its script drive it.

### What the mission places — *measured*

| clan | index | type | minds | script | base |
|---|---:|---|---:|---|---|
| `Plr` | 0 | 1, player | 7 | `tut3_pl2` | (521, 978) |
| `Enm` | 1 | 2, enemy | 5 | `tut3_en` | (1458, 1550) |
| `Ntrl` | 2 | 3, neutral | 5 | `tut3_nt` | (1075, 900) |

`Plr` and `Enm` are hostile to each other both ways; `Ntrl` is neutral to
both, and both to it.

| logical id | what | clan | where |
|---|---|---|---|
| 1 | the hero, `tut3_p.dat` | `Plr` | (461.2, 694.6) |
| 6 | the builder, `tut3_b.dat` (SWB-2, a wheeled S-31 with a builder's beam) | `Plr` | (1106.6, 914.4) |
| 7 | the transport, `tut3_t.dat` (SWT-3, the same chassis) | `Plr` | (1032.5, 836.8) |
| 3, 4, 5 | the enemy patrol, `tut3_f1`–`f3.dat`: three S-2f flyers: an autocannon, a laser, and two flame throwers | `Enm` | about (1860, 1885), on the plateau at z 250 |
| `CLASS_BUILDING`\|1 | the Small Warehouse, `sstore01.dat` (`fr_l_store`) | `Plr` | (619.4, 805.3) |
| `CLASS_BUILDING`\|5 | the Large Factory, `lplant01.dat` | `Plr` | (1192.2, 612.3) |
| `CLASS_BUILDING`\|7 | the Small Generator, `gener01.dat` (`fr_l_gener`) | `Ntrl` | (651.8, 1051.2) |
| `CLASS_BUILDING`\|4 | the Small Bunker, `sbunk01.dat` (`fr_l_bunker`) | `Ntrl` | (1260.9, 813.9) |

There is no scenery.

- **One mineral lode**, at (1026.1, 942.7), already marked found. It is 85 m from
  the builder, where the briefing's "fiery plume" stands.
- **The player's minds.** The hero, the builder and the transport take three of
  the seven, so **exactly four bots can be built**
  ([23-economy.md](23-economy.md#the-bot-limit-is-the-clans-mind-count--read-and-measured)).
- **The prebuilt designs.** `mission.cfg`'s `prebuild` object names
  `tut3_p1.dat` and `tut3_p2.dat`. They are warriors (`Type 0x1008000`) in
  `UNITS\UNITS\PREBLD\`: a walking S-12w with two autocannons, and a wheeled
  S-31 with two guided missile launchers. On a fresh mission start (the
  parameter block's `+0x154` is 1,
  [21-briefing.md](21-briefing.md#when-it-runs--read)),
  the designer's holder loads each `model` key's file into the list of recent
  projects (`iron3d.dll:0x10055a29` → `0x1004dd70`; path
  `units\units\prebld\`, five at most, *read*). The factory screen lists them
  from the first time it opens
  ([36-factory.md](36-factory.md#the-factory-panel)).

**Routes** (x and y extents, rounded):

| route | spans | holds |
|---|---|---|
| 0 | a square about the hero's start, corners 7.1–8.7 m away | the hero |
| 1 | x 436–731, y 620–884 | the Small Warehouse |
| 2 | x 561–782, y 932–1196 | the Small Generator |
| 3 | x 889–1138, y 868–1154 | the lode |
| 4 | x 1079–1129, y 881–940 | the builder |
| 5 | x 995–1079, y 788–877 | the transport |
| 6 | x 1085–1420, y 649–946 | the Small Bunker |

### What the scripts ask — *read*, and *measured*

**`tut3_pl2`** calls functions 15, 19, 30, 31, 32, 34 and 52. `Init` counts
the player's robots into `df5`, then sets `df5 = df5 + 4` and `df6 = df5 − 3`.
The count is 3 (*derived*: the recording plays message 21 with the first bot
built and objective 3 with the fourth, below). So **`df6` is 4 and `df5` is 7**.

**The route tests** are Mission 01's latch on the hero's id 1. A message plays
on a run that finds the hero in a route after a run that found it in none.

| run finds | then | message says |
|---|---|---|
| the hero in route 0, its start | 10 | `T03_I01` welcome; find the generator, north-north-east |
| the hero in route 1 | 15 | `T03_H01` the Warehouse |
| the hero in route 2 | 19 | `T03_H05` the Power Generator |
| the hero in route 3 | 18 | `T03_H04` lodes |
| the hero in route 4 | 17 | `T03_H03` the Builder |
| the hero in route 5 | 16 | `T03_H02` the Transport |
| the hero in route 6 | 23 | `T03_H061` bunkers, the base's headquarters and command mode |

**The count tests**, each held by its own `df` flag:

| run finds | then | messages say |
|---|---|---|
| function 52 of `CLASS_BUILDING`\|7, the generator, = 0 | objective 0, then 11 | `T03_I02` the base has energy; the generator's repair facilities |
| function 52 of `CLASS_BUILDING`\|4, the bunker, = 0 | objective 1, then 24 and 12 | `T03_H062` the bunker's camera; `T03_I03` order the builder to build a mine |
| function 34 of `BUILDING_MINE` = 1 | objective 2, then 13 and 25 | `T03_I04` the mine works slowly; `T03_H09` transporting minerals |
| `Plr` robots ≥ `df6`, 4 | 21 | `T03_H07` controlling warbots in command mode |
| `Plr` robots ≥ `df5`, 7 | objective 3, then 14, then the patrol's orders | `T03_I05` you'll need your army to defend the base |
| `Enm` robots = 0 | objective 4 | — |

- **Either building answering `ERROR`** sends `SYSTEM_MESSAGE` with
  `MISSION_FAILED`. As on Mission 02 it cannot happen in play
  ([above](#what-the-scripts-ask--read-and-measured)).
- **Messages 0–9** (`T03_T01`…`T03_T10`) are the briefing's lines. There is no
  message 20.
- **Message 22**, `T03_H08`, is about placing a building: the model, `<` and
  `>` to turn it, red and green. The script never asks for it. `iron3d.dll`
  asks for it itself, when a build command puts the building's full-size model
  under the cursor. That starter (`0x10057f00`, called from the command
  execution at `0x10079eda`) ends by asking for 22 while the game's byte
  `+0xe6` is set (`0x10058013`), the same gate as Mission 02's message 100.
- **The objectives** are `mission.cfg`'s five primary ones, with no bonus. The
  script completes 0 to 4, so the run that completes the fifth wins.

**The patrol's orders** (function 15, all `INSERT_ORDER_REPLACE` and
`ORDER_ROBOT_PATROL` by place, with the four floats `fSuccess`…`fIndependence`
at their `varset.var` 0.5):

| id | place | lies in |
|---|---|---|
| 3 | (1124, 783) | route 6, 140 m west of the bunker |
| 4 | (606, 993) | route 2, 74 m from the generator |
| 5 | (1124, 783) | route 6 |

A patrol of a place picks a new point within 60 of it every 20 to 30 s, and
fights what it meets
([31-packages.md](31-packages.md#what-each-package-does--read)). The flyers
start 1,325 and 1,549 m away.

**Function 15 orders any clan's unit** (`ai.dll:0x10008054`, *read*).
- **Finding the unit.** It looks the id up through the clan areal map's slot 7,
  as function 52 does (`0x1000835e`). The object may be anyone's, so the
  player's script orders the enemy's patrol. With no object it answers 5
  (`0x10008376`).
- **The packet.** A `TARGET_BY_PLACE` target's two words become floats, x at the
  packet's `+0x10` and y at `+0x14` (`0x100083ea`). The four floats go to
  `+0x12c`.
- **Giving it.** The unit's slot 3, `MBehaviour::AddOrder`
  (`Behavior.dll:0x10004a90`), takes the packet and the insert mode
  (`0x100086d4`), and **the answer is what it returns**: 1 for anything but 0,
  0 for 0 (`0x100086d7`–`0x100086f0`).

**Function 15's answer, and when the order lands** — *read*, and *measured*.
The handler clears the result to 0 (`0x1000808f`) and leaves it there, without
reading an operand, for a SuperAI started as the local player's whose clan is
not 0 (`0x1000809c`). Then:

| answer | when | where |
|---:|---|---|
| 5 | no object answers the id | `0x10008376` |
| 0 | a build by name whose design store finds no design, and no order is given | `0x10008692` |
| 0 | `AddOrder` refuses | `0x100086e1` |
| 1 | `AddOrder` takes it | `0x100086f0` |

**The order reaches the unit inside the call**, not after the handler: the
handler calls `AddOrder` and reads its answer before it returns. `AddOrder`
refuses a unit that is not a building and has lost its leave to be ordered,
behaviour flag `0x800` (`0x10004b1f`–`0x10004b48`,
[24-motion.md](24-motion.md#flag-0x800-is-the-units-leave-to-be-ordered--read-and-measured)),
and before that a **Tiny Tower**, whatever its flag
([below](#addorders-float-test-refuses-a-tiny-tower--read-and-measured)). Otherwise it hands the order to
`MBehaviour::MakeNewOrder` (slot 28, `0x10004b5a`) and returns its answer. An
order that replaces the list, goes to its start, or is its only entry is
started there and then, so a start that fails — a factory's build with no free
mind, a scheme that will not open, a chassis too big, a part not researched —
answers 0; one queued behind another answers 1 and fails, if it does, when it
comes up ([23-economy.md](23-economy.md#the-bot-limit-is-the-clans-mind-count--read-and-measured)).
A build that starts holds its mind from that moment, and function 49 counts the
free entries each time it is asked (`ai.dll:0x1000db7e`), so it answers one fewer
for the rest of the run.

*Measured*, over the 58 scripts: **236 calls of function 15, 21 of which keep
the answer, and all 21 test it**, in 9 scripts. The 85 calls of function 28 keep
none.

| what is ordered | calls | the test | on a refusal |
|---|---:|---|---|
| `ORDER_BUILDING_CONSTRUCT`, to the end of a factory's list, in `PBM_ROBOT_NEEDED_Start` | 9 | `!= 1` on 8, `== 0` on `c1m3e` | `fn8(ST_SOLVED)` |
| `ORDER_ROBOT_CAPTURE`, replacing, in `PBM_BUILDING_CAPTURE_Start` | 6 | `!= 1` | `fn8(ST_SOLVED)` |
| `ORDER_ROBOT_BUILD`, replacing, in `PBM_BUILDING_NEEDED_Start` (`c4m2e2`, `scream`) | 2 | `!= 1` | `fn8(ST_SOLVED)` |
| `ORDER_ROBOT_ATTACK` on the player's buildings, `c3m2e2`'s two raids | 4 | `!= 0` on the first, `== 1` on the second's three | no message |

So 5, *no such unit*, reads as a refusal everywhere but two places: `c1m3e`'s
`== 0` takes it for an order given, and the first raid's `!= 0` plays its
warning, message 0, for a raider that is no longer there
([The Convoy's two raids](#the-convoys-two-raids--read-and-measured)).

#### `AddOrder`'s float test refuses a Tiny Tower — *read*, and *measured*

`AddOrder` (`Behavior.dll:0x10004a90`) makes three tests before the leave to be
ordered, and a unit that fails the third is refused there, `AddOrder`
answering 0 without reaching `MakeNewOrder`:

1. a building, its Type carrying `0x80000000` through slot 14, skips the float
   test (`0x10004aa7`–`0x10004ab1`), and the leave's test lets it by on the same
   Type (`0x10004b37`);
2. the behaviour's item manager, `+0x68`, is asked for interface `0x204`, the
   device manager (`0x10004ac3`–`0x10004ad9`), and an animal, Type exactly
   `0x20000000` (`0x10004ae8`), skips the test;
3. the device manager's slot 4, the figure getter, is asked for **id 2, the
   batteries' capacity** (`0x10004aef`–`0x10004b04`), and an answer of **0 or
   less** refuses the order (`0x10004b06`–`0x10004b1c`: `test ah, 0x41` takes
   below and equal alike; an unordered answer passes).

Id 2 answers a capacity below 0 the moment its walk meets one, and otherwise
the sum only when it is above 0 (`Control.dll:0x1002b519`, `0x1002b541`), so
the test refuses **a unit carrying a battery of negative capacity** — every
one shipped is −1, the battery a generator's and a bunker's are never drained
by ([23-economy.md](23-economy.md#a-battery-no-capacity-holds--read-and-measured)).
The animals carry it too, which is what step 2 lets through. Among robots that
is the **Tiny Tower**: *measured*, 17 of the 374 robot designs under `UNITS`,
every one on the Small Tower chassis `R_B_06`, and **28 of the 267 robots the
missions place** — 2 on C01 M03, 2 on C02 M02, 4 on C03 M01, 3 on C03 M03, 7
on C03 M04, 4 on C04 M02 and 6 on Multi.05, each its mission's enemy's or, on
Multi.05, the neutral clan's ([35-hud.md](35-hud.md#name-and-status--read-and-seen)).

`R_B_06` is one of the three chassis that can never carry the leave to be
ordered ([24-motion.md](24-motion.md#flag-0x800-is-the-units-leave-to-be-ordered--read-and-measured)),
so the flag would refuse a Tiny Tower too — but only once its first unit takt has
cleared the bit its constructor sets (`0x10003c95`, `0xff8`). The float test
refuses it from the start, `Init`'s orders included.

*Measured*, against the scripts that could reach one: of the 72 calls of
function 15 in the clans' scripts of the seven missions that place a Tiny
Tower, **54 name a literal logical id, and none is a Tiny Tower's**; the other
18 name what functions 13 and 14 pick — a factory, a transport, a builder, or a
capturer of size class 1 or 2, where a Tiny Tower is 4. What does reach them is
function 28: a group function 25 fills with battle units, Type `0x1008000`, which
a Tiny Tower is, in `c1m3e`, `c3m1e`, `c3m4e` and `c4m2e1` (8, 9, 2 and 4
calls). There each Tiny Tower refuses and stays where it stands, and function
28 answers 0, which none of its 85 calls keeps.

The engine judges the float test at the call, and hands a refused order
nowhere. From the call on it holds the order at the head of the unit's list as
`MakeNewOrder` leaves it — replacing, at the start, or into an empty list —
so a second order to the same unit in the same run is judged against the first:
a second build to an idle factory is queued behind the first and answers 1
without a mind, as the game's does, where the engine had answered it as a
second start. It still hands the order to the unit's tasks after the
progression's tick, nothing in the world moving between, so no script can tell.
It answers 5 and the gate as read, and judges at the call an idle factory's build
with no free mind, which then holds one, a task that will not take its target,
and any order but 18 to a building whose sphere runs; a unit that has lost its
leave, or a factory refusing the design it draws, still answers 1
([engine/README](../engine/README.md)).

**`tut3_en`'s `Init`** calls function 0, a stub that leaves 1
(`0x10008049`). It then gives ids 3, 4 and 5 `ORDER_ROBOT_SHUTDOWN`,
replacing. A shut-down unit's fire control asks for no target, and its task
lets no engagement through
([31-packages.md](31-packages.md#the-fire-control--read)), so **the patrol waits
on its plateau until the player's fourth bot sends it**. `tut3_nt` calls only
function 19.

**Function 34 counts a type exactly** (`ai.dll:0x10009c30`, *read*). It walks
the running SuperAI's own unit list (`+0x8c`). It counts the entries whose type
equals the argument and whose logical id is set (`0x10009cbb`, `0x10009cd2`).
**A building is on that list.** SuperAI slot 4's event 2 (`0x10001880`) files
it, and also counts it by type, a mine at `+0x3e0` (`0x10001974`), a count nothing
lowers and function 11 reads
([15-behaviour.md](15-behaviour.md#function-11s-two-bars--read-and-measured)). "= 1"
is exact, so a second mine before the handler's next run would miss the test
(*derived*).

**A builder's building is filed as it is made** (*read*, with a search). Only
`iron3d.dll` reads the level's clan table at `+0x774`, where each clan's SuperAI is
kept; the same sweep over the other twelve modules finds nothing. Of its reads, those
followed by a call through slot 4 are:

| site | event | what sends it |
|---|---:|---|
| `0x10032ffa` | 2 | a capture: the object's new clan (`0x10032fd0`), the control |
| `0x10033d01` | 2 | the loader's building creation (`0x10033cb0`), in single play (`0x100a40ee`) |
| `0x10060418` | 2 | game message 1 for a class-3 id, a building just added to the game — but not in single play with the parameter block's `+0x154` set, as it is on a fresh start ([21-briefing.md](21-briefing.md#when-it-runs--read)) |
| `0x100333f6` | 2 | a building record's first pass through the game frame (`0x10033020`, once, behind its byte `+0xa4`) |
| `0x10077511` | 1 | a placed unit's record at the load |
| `0x1006058d` | 1 | game message 1 for a class-4 id, but not with the parameter block's `+0x154` set outside a network game (`0x10060538`–`0x1006054a`), as on a fresh single-player start: so a unit the world gives back at a load, and any in a network game ([15-behaviour.md](15-behaviour.md#after-a-load-the-counts-start-again-from-what-stands--read)) |
| `0x100334f5`, `0x1007204d` | 1 | a building's message-2 handler (`0x10033490`); and the hero's Enter taking a neutral unit (`0x10071cd0`), which files it with the player's clan ([What takes an object off](#what-takes-an-object-off-the-clans-own-takt--read)) |
| `0x1003d560` | 1 | the console's `create`, the unit it has just made ([15-behaviour.md](15-behaviour.md#what-the-consoles-create-bcreate-and-death-do--read-and-measured)) |
| `0x1003dad8` | 2 | the console's `bcreate`, the building it has just made |

The last two were missing from this table as first written. A sweep of all 17
reads of `+0x774` in `iron3d.dll`, each followed up to 30 instructions to a
call through `+0x10`, finds these ten and no more. The eight above are the
control.

A builder's building comes through the third and fourth. `CreateObjectFromScheme`
hands the new object to `World3D.dll`'s `AddObjectToGame`, which ends by sending the
game message 1 with its id (`World3D.dll:0x100082ea`); the class-3 case makes the
building's record and puts it on the level's building list (`0x1007d960`), and in a
fresh single-player mission leaves the filing to that record's first step, which the
game frame runs for every record on the list (`0x1005eaa0` → `0x1007db30`). So the
building is on its clan's list, and counted by type, **from the frame after it is
made**, 40 s before it is finished
([32-builder.md](32-builder.md#building-a-building-tick-by-tick--read-and-seen)). The
recording agrees: the mine appears between 194.5 and 195.0 s and objective 2 is
reported at 196 s, 40 s before the mine stands at 236 s.

### Seen in a recording

Timings come from a 30 fps recording of the mission, played through at
960 × 720. Each line is the first frame that shows it, sampled every 2 s, or
more finely where a time is given to a tenth.

| time | what |
|---|---|
| 0–81 s | the briefing: 26 waypoints, 81.5 s of camera |
| 82–88 s | the objectives screen: five objectives, each "in progress" |
| 90 s | the cockpit, `T03_I01` up (route 0) |
| 94 s | `T03_H01`, route 1, passing the Small Warehouse |
| 110 s | `T03_H05`, route 2, at the generator |
| 116 s | "Building is captured": the generator, from its pod inside |
| 118 s | objective 0, `T03_I02` |
| 142–160 s | the hero walks straight from the lode toward the bunker, heading 339.5°, at 14.1 m/s: in route 3 from about 142 s to 149.4 s, then in none until route 6 at about 160.4 s, passing 8 m north of route 4 and 21 m south of route 5 (the radar, below) |
| 144 s | `T03_H04`, route 3; the lode's pillar of fire stands beside the transport |
| 164 s | `T03_H061`, route 6, at the bunker's forecourt; on the ramp's top at about 166.1 s |
| 166.93 s | the laser strikes the bunker's closed door; its top edge drops from 167.23 s, the hero reaches it at 168.4 s, and is in the corridor by 171.5 s ([24-motion.md](24-motion.md#a-shot-opens-a-door--read-and-seen)) |
| 178 s | "Building is captured": the bunker; the view is command mode's camera over the bunker's roof, with the icon column and the Energy row |
| 180 s | objective 1, `T03_I03`; `T03_H062` was asked first and is not seen |
| 182 s | `T03_H08`, message 22, as Build Mine is chosen on the Builders page; the model is red at 184 s and green at 186 s |
| 186–192 s | the builder "(building)" |
| 194 s | the Transports page: Transport minerals |
| 196 s | objective 2, `T03_H09`; the builder "(no order)"; the Ore row appears |
| 204–230 s | the builder "(escaping)"; cyan sparks on the ground at the lode, no building standing |
| 212 s | the warbot designer |
| 232 s | a blue construction sphere at the lode |
| 236 s | the Small Mine stands |
| 240 s | the Factory page with a warrior project |
| 288 s | `T03_H07`, message 21: the first bot built |
| 334 s | objective 3, `T03_I05`: the fourth |
| 396–416 s | the patrol's marks cross the satellite map toward the base |
| 418–428 s | the fight at the base |
| 429 s | "MISSION COMPLETE !" over the sky, the command panel gone |
| 432 s | the campaign menu, *The Field Base* done |

What follows from it:

- **The mine counts from its creation.** The builder reached the lode about
  190 s: it starts 85 m away and drives at 82 km/h once the order is given at
  about 185 s. The count took the mine by 196 s, while the building was seen
  standing only at 236 s. Its construction sphere runs in between
  ([32-builder.md](32-builder.md#the-construction-sphere--read-and-measured)).
- **Neither `T03_H03` nor `T03_H02` is seen, because the hero never stands in
  route 4 or 5** (*measured*). Nothing else gates them: each is the route test
  on the hero's id with the latch, and no objective, flag or earlier message is
  asked ([What the scripts ask](#what-the-scripts-ask--read-and-measured-1)); a
  message asked for behind another is queued, never dropped
  ([Messages](#messages--read-and-measured)). Route 4 is a quadrilateral about
  50 by 60 m round the builder, route 5 one about 85 by 90 m round the transport,
  and they touch neither route 3 nor route 6. The radar puts the hero on a
  straight line between them:
  - **How.** The radar draws each contact 60 × d ÷ R from its centre, R the 250
    under the disc, `tut3_p.dat`'s radar range, turned by the north mark's angle
    ([35-hud.md](35-hud.md#the-radar--read-and-seen)); the transport and the
    builder stand still until 185 s, so each of their two marks gives a fix for
    the hero. Over 143.5–158.5 s at 0.25 s steps, 41 frames give both fixes within
    6 m of each other; their mean fits one line with 1.1 m of scatter about it,
    heading 339.5° at 14.1 m/s, the hero's 50 km/h.
  - **Where.** The line enters route 3 at about 142 s (the message at 144 s),
    leaves it at 149.4 s, and passes **8.2 m north of route 4's west corner and
    8.3 m north of its north corner** (the fixes 7.2 to 9.1 m off at 154.5–157 s)
    and **21.3 m south of route 5's south corner** (20.7 m at 152.25 s), into
    route 6 at about 160.4 s. The target panel agrees: the transport, 141 m off at
    144 s, comes no nearer than about 60 m at 152 s.
  - So between the lode and the bunker the only run that finds the hero in a
    route after one in none is route 6's, `T03_H061` at 164 s. Before, the hero
    comes to the lode from the generator in the west, and routes 4 and 5 lie
    east of route 3. After, the hero stays at the bunker's pod, in route 6: the command panel
    is up in every frame sampled 12 s apart from 180 s to 420 s.
- **The patrol took about 84 s** from its orders to the fight, and nothing is
  missing from it. The orders go out on the `Mission` run that completes
  objective 3, seen at 334 s: the three function-15 calls (nodes 120, 124 and
  128) follow `OBJECTIVE_COMPLETE` and message 14 in the same run. The fight
  starts at 418 s. The flyers fly at 0.8
  of their *live* top speed, 14.3 to 16.0 m/s, 15 m over the ground, and the
  satellite map shows them coming in at 12.7 and 14.2 m/s across the ground,
  within 4 to 6 s of that prediction; they meet the base's defence some 275 m
  short of (1124, 783)
  ([31-packages.md](31-packages.md#seen-in-a-recording)). The 37 to 44 s once
  given here took the chassis's authored 160 km/h.
- **The win came within 2 s of the last explosion**, the handler's period.

### For an engine

1. **Place the prebuilt designs** among the factory's recent projects at the
   start.
2. **Count robots after the placed units have joined** their clans, so `Init`
   reads 3, and objective 3 needs the four bots the minds allow.
3. **Answer function 34** by exact type over the clan's own list, counting a
   building from the moment it is created.
4. **Answer function 15 for any clan's unit**. Give `SHUTDOWN` (no fire, no
   engagement, no move) and `PATROL` of a place.
5. **Capture the generator and the bunker at their pods**
   ([27-ownership.md](27-ownership.md#the-zones-height-is-the-pod-nodes-parents-box--read-and-measured)).
   The bunker's pod opens command mode.
6. **Ask for message 22** when a build command puts a building's model under the
   cursor.
7. **Win** when objectives 0–4 are complete. Fail on the hero's death.

## Mission 04, *Teleport*, end to end — *derived*

`CAMPAIGN.00/Mission.04` on Tut_4, the last training mission. The steps:

1. The hero takes a neutral mobile HQ.
2. Its command mode sends the helicopter to capture the Large Factory and the
   Research Center.
3. The Research Center develops the missing turret, and the Factory builds a
   large flyer.
4. The hero takes the Main Teleport and goes through it.

The mechanics have their own pages:

- the hero's capture of a unit
  ([27-ownership.md](27-ownership.md#a-neutral-unit-is-taken-by-the-hero--read-and-measured));
- an HQ's command view
  ([30-turrets.md](30-turrets.md#an-hq-unit-in-play--read),
  [40-command-mode.md](40-command-mode.md));
- search and capture
  ([31-packages.md](31-packages.md#what-each-package-does--read));
- the teleport
  ([27-ownership.md](27-ownership.md#the-main-teleport--read-measured-and-seen)).

This section is the mission as its files and its script drive it.

### What the mission places — *measured*

| clan | index | type | minds | script | base |
|---|---:|---|---:|---|---|
| `Plr` | 0 | 1, player | 3 | `tut4_pl2` | (817, 1044) |
| `Ntrl` | 1 | 3, neutral | 5 | `tut4_nt` | (886, 1018) |

`Plr` and `Ntrl` are neutral to each other both ways.

| logical id | what | clan | where |
|---|---|---|---|
| 1 | the mobile HQ, `tut4_hq.dat`: a Large Wheel L-32 with the HQ turret HQL1 and two large flame throwers, "LWC-1 Comm. Center" | `Ntrl` | (422.5, 518.2), 65.7 m from the hero |
| 2 | the hero, `tut4_p.dat` | `Plr` | (483.2, 492.9) |
| 3 | the helicopter, `tut4_f1.dat`: a T-2 Tiny Helicopter with two tiny lasers, "TFW-2 Warrior" | `Plr` | (477.9, 530.6) |
| `CLASS_BUILDING`\|1 | the Main Teleport, `mtp_m_n1.dat` (`fr_m_mtp`) | `Ntrl` | (1153.7, 1265.9, 96.3) |
| `CLASS_BUILDING`\|2 | the Large Factory, `lplant01.dat` | `Ntrl` | (778.1, 990.4) |
| `CLASS_BUILDING`\|3 | the Research Center, `einst01.dat` | `Ntrl` | (959.6, 873.6) |
| `CLASS_BUILDING`\|5 | the Small Generator, `gener01.dat` | `Plr` | (449.5, 412.0) |

- **Scenery and lodes.** One tree stands on the map (`s_tree_58`), and there
  are no lodes.
- **The only generator** is the player's from the start. So the teleport's
  power rule, every generator the hero's clan's, holds as soon as the teleport
  is taken
  ([27-ownership.md](27-ownership.md#teleport-in-0x8000--read)).
- **Robots.** The player starts with 2, the hero and the helicopter, against 3
  minds.

**Routes** (x and y extents, rounded):

| route | spans | holds |
|---|---|---|
| 0 | a square about the hero's start, corners 14–16 m away | the hero |
| 1 | x 846–1341, y 1047–1508 | the Main Teleport |
| 2 | x 844–1048, y 762–977 | the Research Center |

### What the scripts ask — *read*, and *measured*

**`tut4_pl2`** calls functions 0, 19, 30, 31, 32 and 52; `tut4_nt` calls only
19.

- **`Init`** clears `df0`–`df4`, `df8` and `df9`, and sets
  `df5 = fn31(d0, CLASS_ROBOT) + 2`. With the placed units counted first, as on
  Mission 03, that is 2 + 2 = **4**.
- **The route tests** are Mission 01's latch: a message plays on a run that
  finds its unit in a route after a run that found it in none. The hero's
  three tests share one latch (`dcl0`, `dcl1`); the helicopter's has its own
  (`df8`, `df9`).

| run finds | then | message says |
|---|---|---|
| the hero (id 2) in route 0 | 9 | `T04_I01` welcome to the fourth sector; a mobile command center near here, "a Bunker on wheels" |
| the hero in route 1 | 17 | `T04_H03` the Planetary Teleport, "enter the force field located under the Teleport's arc" |
| the hero in route 2 | 16 | `T04_H02` the Field Research Center |
| the helicopter (id 3) in route 2 | 16 | the same |

With its own latch each of the two asks for message 16 as it comes in, so it plays for
the first and the second is told it is already in the history (*derived*; the engine's
test holds it, with the HQ and a built unit in the route asking for nothing).

**The ownership and count tests**, each held by its own `df` flag:

| run finds | then | messages say |
|---|---|---|
| function 52 of id 1, the HQ, = 0 | objective 0, then 10 and 15 | `T04_I02` press Enter to access command mode; `T04_H01` Enter inside the warbot opens command mode, Escape leaves it, and "the mobile command center's camera only moves in sync with the warbot" |
| function 52 of `CLASS_BUILDING`\|2, the Factory, = 0 | objective 1, then 11 | `T04_I03` the Factory lacks parts; the Research Center develops them |
| function 52 of `CLASS_BUILDING`\|3, the Research Center, = 0 | objective 2, then 12 | `T04_I04` "a suitable tower is the only thing that you still need"; look for the Teleport meanwhile |
| function 52 of `CLASS_BUILDING`\|1, the Teleport, = 0 | objective **4**, then 14 | `T04_I06` "dive under the Teleport arc and head on home" |
| `Plr` robots ≥ `df5`, 4 | objective **3**, then 13 | `T04_I05` "rush this thing over to your plateau" |

- **Any of the four answering `ERROR`** sends `MISSION_FAILED`. As on Missions
  02 and 03, that cannot happen in play: a destroyed object answers 65534.
- **`Hero_Teleported`** sends `SYSTEM_MESSAGE` with `MISSION_COMPLETE`. A hero
  at the teleport's out place raises it
  ([27-ownership.md](27-ownership.md#teleport-out-0x4000--read)).
- **Messages 0–8** (`T04_T01`…`T04_T09`) are the briefing's lines, and 15–17 set
  `info_system`.
- **Any robot is the fourth** (*derived*). Function 31 counts every Type with
  `CLASS_ROBOT`, so the large flyer the briefing asks for is not tested for.

**The objectives: six lines, and the script completes five.** `mission.cfg`
names `objective4` twice. The game keeps both lines
([Objectives](#objectives-and-the-end-of-a-mission--read-and-measured)):

| index | line | completed by |
|---:|---|---|
| 0 | 1. Capture the mobile HQ | the HQ's owner |
| 1 | 2. Find and capture the big Factory on the plateau | the Factory's owner |
| 2 | 3. Find and capture the Research Center | its owner |
| 3 | 4. Develop and build a large flying warbot | the robot count |
| 4 | 5. Find and capture the Teleport | the Teleport's owner |
| 5 | 6. Get to the Teleport and leave the training grounds | nothing |

**So the completion test never passes** (*derived*): objective 5 stays open.
The mission is won by `Hero_Teleported` alone, whatever else is done.

A reader that keeps one value per key lists five objectives. It puts "6. Get
to the Teleport…" at index 4. The Teleport's capture would then complete it,
and with 0–3 already done, the mission would be won at the capture, before the
hero goes through. The readers here keep every line.

**The minds.** `Plr` has 3. The hero and the helicopter take two, if each holds
one as on Mission 03
([23-economy.md](23-economy.md#the-bot-limit-is-the-clans-mind-count--read-and-measured)).
Once the HQ is taken, the recording's factory panel still shows **1 free**
(*seen*, below), and then 0 when the build starts. So of the hero, the
helicopter and the HQ, one holds no mind, and it is the **HQ**: every unit a
mission places takes a free entry as it is made, and the `Capture` that Enter
runs on a unit writes none
([23-economy.md](23-economy.md#the-bot-limit-is-the-clans-mind-count--read-and-measured)).

### Seen in a recording

Timings come from a 30 fps recording of the mission, played through at
960 × 720. Each line is the first frame that shows it, sampled every 1 to
3 s, or more finely where a time is given to a tenth.

| time | what |
|---|---|
| 0–69.3 s | the briefing: 22 waypoints, 68.1 s of camera |
| 69.4 s | the objectives screen: **six** objectives, each "in progress" |
| 76.4 s | the cockpit beside the HQ. The hero starts 65.7 m from it, so the recording is cut here |
| 78.2 s | the HQ's cockpit, "LWC-1 Comm. Center (no order)": captured and boarded |
| 78.6 s | command mode's camera and the icon column; `T04_H01` |
| 83 s | the helicopter "(searching)" on the Battle units page |
| 175 s | "Building is captured": the Factory |
| 176 s | `T04_I03`, objective 1 |
| 236 s | `T04_H02`, route 2 |
| 255 s | "Building is captured": the Research Center |
| 256 s | `T04_I04`, objective 2 |
| 272–276 s | the objectives screen: 1–3 complete, 4–6 in progress |
| about 300–312 s | the Research Center's screen, then "Research complete" |
| 344–347 s | the Factory's screen with an "LFW-X Warrior", an L-2f flyer with no guns: free minds 1, then 0 and 1% as it starts |
| 399 s | `T04_H03`, route 1 |
| 408.6 s | `T04_I05`, objective 3: the fourth robot, 62 s after the build started |
| 410.4 s | "Building is captured": the Teleport |
| 411.0 s | `T04_I06`, objective 4 |
| 416.8 s | the teleport's chamber |
| 421.4 s | "MISSION COMPLETE !" over the chamber's field, the HUD gone |
| 428 s | the campaign menu, *Teleport* done |

What follows from it:

- **The recording's player does not fly.** The hero walks from the Research
  Center to the Teleport. The large flyer is built, but the hero never boards
  it.
- **The win follows `Hero_Teleported`**, 4.6 s after the hero reaches the
  chamber, with objective 5 still open.

**The briefing's route, piece by piece** (2026-12-13). The briefing sends the large
flyer to the HQ and the player aboard it up to the Teleport. This recording walks, so
each piece is set beside the nearest thing a recording on hand has:

| piece | openparkan (*measured*) | the nearest recording (*seen*) |
|---|---|---|
| the build | the L-2f 60.0 s after the click | this one: its design without guns, 62 s from the 1% to `T04_I05`, the script's message |
| its flight to the HQ | routed there by its AI, 56 s over 690 m, 12.3 m/s on average: 8 to 89 m over the ground, 19 at the middle of its seconds | ~~no large flyer timed to a place~~ Part 3's on its Route, 312 m in 17.1 s, which the engine flies in 17.7 (2026-12-15, [below](#seen-in-a-recording-2)). Part 3's L-2f with the 4L1, *Ballen's Crossing*'s `23lfly1`, its command page reading 77 km/h (18:11), goes on Route ("[moving]", 18:21.5) and on Follow ("[following]", 19:00.5–19:03.5), and closes on the standing hero at 18.7 m/s, 47 to 33 m in 0.75 s from 19:02.75: at least 87% of its top speed. Smaller flyers its AI takes to a place: Part 6's small flying HQ SFC-26, 794 m in 51 s, 15.6 m/s against its box's 16.9, about 16 m over the ground (3468–3519 s); Mission 01's M-2f `tut1_mf1` on Seek and destroy, at least 18.6 m/s against its live top speed of 19.03 (228.5–236.5 s) |
| boarding it | one Enter, the hero 12 m under it and 9 off | Mission 02's, 249.3 s, on the ground; and C02 M02's LFW-2 at 19:03 of the let's play's Part 3, from 22 m under it |
| the climb, level flight and the descent | Mission 02's accepted design: 54 at 6.61 m a second, 48, and 24 at 6.61 on F alone | Mission 02's: 54 at 6.62, 48, and 24 at 6.6 ([24-motion.md](24-motion.md#a-flyers-height--read-and-measured)) |
| setting down and getting out | at less than 11 over the plateau | Mission 02's island, at altitude 11; Part 3 is refused over rough ground, "Risk area! Landing impossible.", 19:23; and *Foggy Island*'s L-2f with the 4L1 beside its Main Teleport, at (1720.3, 1640.3) on low ground, refused at altitude 34 and 13 km/h (Part 7, 15:44.5), its hero on foot by 15:45.5 and through the Teleport at 16:10 |

So the parts of the flight the player flies are as the recordings have them, on another
map. ~~**Not seen in any**: a large flyer its AI takes to a place or to an HQ; the
Teleport's plateau from the air, or any bot set down on it; and this mission's design, the
L-2f with the Large Battle Turret, whose speeds its weight would change.~~ — **partly
seen** (2026-12-15, every recording on hand swept, *seen*):

- **The L-2f with the Large Battle Turret 4L1 flies at its panel's figures.** Two let's-play
  players ride one: *Ballen's Crossing*'s `23lfly1` (Part 3, level 77 km/h, climbing 85,
  17:30–17:37) and *Foggy Island*'s neutral `3ffly1n`, taken by the hero's Enter (Part 7,
  level 42 at altitude 41 throughout 15:31.0–15:35.0, climbing 47 from 41 to 49 in 1.5 s).
  openparkan's engine flies both at those figures (*measured*: 77 and 85, 42 and 47). This
  mission's own design, the same chassis and turret with no gun, is seen only in this
  recording's designer, 45 / 20 t at 344.5 s, ~~its speed read 60 or 68 km/h (in the box's font
  the 0 and the 8 differ by a stroke)~~ **68 km/h** (2026-12-15, *seen* and *measured*: each
  slot a mark up, the engine LEng3, and the designer's formula gives 67.9 and every box before
  it; the glyph matches the box's 8 and not its 0,
  [16-research.md](16-research.md#mission-04s-tree--measured-and-seen)); it is never flown.
- **The Teleport's plateau from the air** is this recording's own briefing: waypoints 15–16
  at 45.5–49.5 s, the camera at (966, 1251, 164) and (1067, 1251, 134) looking at (1162.5,
  1256.6, 100), and 19–21 at 60.5–68.5 s, from (1304–1319, 1250, 146–151): the tower and the
  dome on their pad on a grassy hilltop.
- ~~**Not seen in any**: a large flyer its AI takes to a place or to an HQ over a distance a
  mission file gives, and a bot set down on a plateau. The control: the same 5- to 15-s
  sheets catch Mission 02's LFW-2 off its factory (235–245 s), Part 2's, Part 4's and Part 6's
  small flyers, and Part 3's and Part 7's L-2f flyers above. *Dead City* (Part 9) and *The
  Last Gate* (Part 10), swept every 10 s, are played on foot and in command mode, and
  Part 10's enemy flyers come at the hero (2:00–3:20) and are never timed to a place.~~
  **Closed as far as the recordings on hand can say** (2026-12-15, *measured*, a sweep):
  the one large flyer its AI takes to a place is found and timed, and the engine flies it in
  the recording's time; no bot is set down on a plateau in any of them.

**The sweep.** Every recording on hand, one file after another: the twelve *Let's Play*
parts at every keyframe, 5.07 s apart (4.17 s in Part 7), **4,239 samples over 21,048 s**;
and the seven 960 × 720 recordings a frame every 2 s, **1,656 over 3,304 s**. Two bands of
each sample's game picture, at the recording's own size, were read by OCR: the top 46 %
between 10 and 70 % of its width, where the command pages, the squad list and the message
box print a unit's name and order; and the bottom 6 %, the target's panel and the own
unit's, the second read again alone. A unit's name is its size, chassis and class letters,
a dash and a number, so a flyer's is *T*, *S*, *M* or *L*, then *F*. Looked for: (1) a large
flyer's name, *LF·-n*, beside an order; (2) the own panel reading a flyer, and what it
reads next. **The controls are found**: Part 6's *SFC-26 Comm. Center \[moving\]* at
57:50.7–58:00.8, and Part 3's *LFW-2* from 17:18.7. Not read by it: the designer's box and
Mission 04's factory page, which stand outside the bands; Mission 04's *LFW-X* is there and
nowhere else, and is never flown.

- **Large flyers named: four recordings.** Part 3's *LFW-2*, *Ballen's Crossing*'s
  `23lfly1` (17:18.7–19:20.3); Part 7's, *Foggy Island*'s `3ffly1n`, the hero's target and
  then his own (13:52.8–15:41.1); Part 10's enemy *LFW-?*, the hero's target as it fights him
  on foot from close by (12:55.2–17:38.9, 20:46.4–20:51.5); and Mission 02's *LFW-2*, off its
  factory and then the player's own (3:54–5:40). Only Part 3's is given an order to a place.
- **Part 3's Route, timed** (*seen*, and *measured* against the engine). The player lays it
  on the Battle units page from 18:06, the flyer reading *\[escaping\]* until it reads
  *\[moving\]* at 18:18. Its mark on the satellite map, read at 6 frames a second and put back
  into the world by the map's rule
  ([35-hud.md](35-hud.md#the-satellite-map), the side *L* 1996.1 m on map 23, so a map
  pixel is 7.8 m), leaves (756.3, 1124.3) at 1096.3 s and stands on the route's first point,
  (905.7, 1398.8), from 1113.4 s: **312 m in 17.1 s**, 18.3 m/s, each end to a map pixel and
  a sixth of a second. Its middle 172 m take 9.0 s, 19.1 m/s, against its 77 km/h of 21.4.
  It waits there 4.2 s and flies on to (1055.1, 1439.1), 155 m in 11 s, until the hero's
  *Follow me* brings it back. openparkan's go flies the same leg, from a hover 10 m up, in
  **17.7 s**, the middle in **8.9 s**, and in 17.9 and 8.95 on a computer on for 12 hours, as this player's was
  ([24-motion.md](24-motion.md#the-state-clock-is-a-single--read-measured-and-heard); one run, 2026-12-28)
  (`ballens_crossings_l_2f_flies_its_routes_first_leg_in_the_recordings_time`). So a large
  flyer under its AI goes to a place at the recording's pace, and the engine's 56 s over
  690 m for Mission 04's, its design's 58 km/h, is that pace on another map.
- **The same Route past the enemy: shot down, not stopped** (*measured* on openparkan's
  engine, 2026-12-18, each piece the read's). The test above hands clan 1's units to the
  player, as the recording's player had fought them by 18:06. Left in place, the L-2f's go
  walks on every frame until, 14.0 s after the order, it is destroyed 117.5 m short of the
  route's first point; it then stands where it died until it is deleted, which a trace of its
  place reads as a stop. Three of clan 1's warbots, on a patrol that takes them past the
  route's start (two `23mwhl1e` and a `23mwlk1e`, radars of 350, `bl_m_01` of 749 a shot),
  empty the two shield sectors that face them while it hovers and climbs, and take 493 of
  node 0's 1,500 some 7 s after the order. The route's first point stands 100 and 101 m from the mission's two
  `23tower`s, each a radar of 350 and a homing `fm_h_01` of 2,500, range 700. They fire
  at 10.7 and 10.8 s, from 266 and 278 m, and the first missile lands at 14.0 s on an
  emptied sector, through it, and takes the 1,236 left in node 0
  (`ballens_crossings_l_2f_on_its_route_past_the_enemy_is_shot_down_by_a_towers_missile`).
  Those figures are the engine's of 2026-12-18 before the twenty-fifth round. Since the
  Wizard's dt is the state step its machine last began, as read
  ([24-motion.md](24-motion.md#how-the-ai-drives-a-machine--read-and-measured)), the same
  flyer, the same patrol and the same towers bring it down at 17.3 s, 45.2 m short; the
  test holds it between 30 and 140 m. Each step is the read's: a go answers 0 to an engagement, so the flyer does not turn on
  them, while a stop, the towers', engages anything hostile within 1,000 and a patrol
  always ([31-packages.md](31-packages.md#which-objects-run-a-behaviour--read)). **So the game's, as
  read, would be shot down too.** Not seen: no recording on hand flies a unit past those
  units unfought.
- **Set down: on no plateau.** The own panel reads a flyer in 41 stretches in seven
  recordings (Part 2 9, Part 3 2, Part 4 4, Part 6 8, Part 6.5 16, Part 7 1, Mission 02 1).
  Twelve are followed within a minute by the panel reading the hero. Ten of those are the
  player coming back to the hero from a unit driven from afar: the hero stands in a building
  or by the HQ, nowhere near the flyer (*seen*, each looked at). The other two are the two
  set-downs already known, which are the control: Mission 02's on its island, which no
  walker reaches either but which lies at the lake's surface (z 150 to 151.7), and Part 7's,
  its hero out on the low ground beside *Foggy Island*'s Main Teleport. Part 3's last flight
  is refused, *"Risk area! Landing impossible."*, at 19:23. No recording on hand sets a bot
  down on raised ground, which is what Mission 04's plateau is; the engine's set-down there,
  at less than 11 m over it, stands on Mission 02's island alone.

### For an engine

1. **Keep a repeated `mission.cfg` key** in the objective lists, so Mission 04
   has six objectives.
2. **Count robots after the placed units have joined** their clans, so `Init`
   reads 2 and objective 3 needs a fourth robot.
3. **Leave a mind free** for the build after the HQ is taken; the recording
   shows one.
4. **Answer function 52** by owner for the HQ, the three buildings and the
   teleport. **Answer function 32** for the hero and the helicopter.
5. **Win only on `Hero_Teleported`**: the teleport's out place, reached through
   its in place once the player holds it
   ([27-ownership.md](27-ownership.md#for-an-engine)).

## The Convoy's two raids — *read*, and *measured*

C03 Mission 02, *The Convoy*, is the first campaign mission whose enemy does
something on a clock rather than in answer to the player, and it is the plainest
case of what a clan's takt is for.

Six clans: the player is clan 0 (`c3m2p`), and two enemies hold the rest of the
map, `Enm1` (clan 1, `c3m2e`) and `Enm2` (clan 2, `c3m2e2`). Neither enemy
script has a node in its `Mission` handler — the frame would not run it for them
anyway — and both work out of `Problems0`, which runs from each clan's own
takt. The player holds three buildings — a Small Bunker
(`sbunk02`, logical id `0x80000001`, type `BUILDING_BUNKER_SMALL`), a generator
and a factory — and they are what `Enm2` comes for.

**`c3m2e2`'s `Init` starts three timers** (`uv run openparkan behaviour c3m2e2
Init`), each `fn59` of a delay against the clan's seconds clock:

| variable | delay, s | what it drives |
|---|---|---|
| `dTime0` | 900 − 400 × `fDifficulty` | a `PBM_BUILDING_CAPTURE` on an enemy building |
| `dTime1` | 622 − 300 × `fDifficulty` | the first raid |
| `dTime2` | 1120 − 400 × `fDifficulty` | the second |

`Init` also reserves three units from the problem system with `fn51` — 15, 14
and 8 — so no problem can take them away from what it has in mind for them, and
sends 8 out on patrol to (893, 146).

**The player's own script sets the large spider on him, but not on the easy level** (`c3m2p`; *read*
2026-12-28). `Init` keeps unit 12, the spider, still, and once the hero is in route 1 `Mission` orders it to
attack him, `ORDER_ROBOT_ATTACK`. Where `fDifficulty` is 0 the next line puts an `ORDER_ROBOT_PATROL` of 20 m about
(316, 996) in that order's place. "Part 6" and "Part 6.5" are both on that level
([29-weapons.md](29-weapons.md#parts-6-and-65-looked-through--seen-measured-and-read)).

**Each raid is one `fn60` behind a latch.** The first, at `dTime1`:

```
26  dTemp = fn60(dTime1)
27  if dTemp == d1
28    if df0 == d0
29      df0 = 1
30      fTemp = 100
31      dX = fn71(fTemp, BUILDING_BUNKER_SMALL, fTemp3)
32      if dX == ERROR
33        dX = fn71(fTemp, BUILDING_PLANT, fTemp3)
34      end
35      dT = 15
36      dT1 = fn15(dT, ORDER_ROBOT_ATTACK, INSERT_ORDER_REPLACE, …, TARGET_BY_LOGIC_ID, dX)
37      if dT1 != d0
38        fn30(MESSAGE_INFO, d0)
```

`fn71` asks for the enemy's least defended object of **exactly**
`BUILDING_BUNKER_SMALL`, scoring each by the strength standing within 100 of it
([15-behaviour.md](15-behaviour.md#what-the-functions-do)); the player's bunker is
the only one in the mission. Unit 15 is then ordered onto it, its whole order
list replaced, and the message plays if the order was taken. The second raid, at
`dTime2`, is the same with unit 14 and three targets: the bunker replaces its
list, and the player's factory and mine are queued behind it — the player holds
no mine, so `fn71` answers `ERROR` for that one and only two orders are built.

**The two units are the mission's heaviest** (`uv run openparkan unit 32_m_w2`):

| id | unit | what it carries |
|---:|---|---|
| 15 | `32_m_w2`, Medium Wheel Chs M-32 | two Medium winged SSMs (guided, 700 m, 60000 a round) and a Medium Taser |
| 14 | `32_m_w1`, Large Wheel Chs L-32 | four Large Winged SSMs, 18462 dmg/s |

So the mission's shape, from the player's side, is two warbots with winged
missiles arriving out of nothing, about eight and fifteen minutes in, and going
for the bunker.

### For an engine

1. **Run every clan's takt**, not just the player's `Mission` handler: step the
   clan's seconds clock 7 s and run `Problems0`
   ([When the Mission handler runs](#when-the-mission-handler-runs--read)).
2. **Answer 59 and 60** against that clock. 60's test is unsigned and strict, so
   a timer set to *t* fires on the first takt whose clock is above *t*.
3. **Answer 71** by type word, exactly, over the enemy's objects alone.
4. **Let another clan's `fn30` reach the player's message box.** `iron3d.dll`
   hands every SuperAI the same callback, so `MESSAGE_INFO 0` raised by clan 2
   is what warns the player its bunker is under attack.
5. **Hand another clan's `fn15` orders to its units** as the player clan's are
   handed: the packet is found by logical id through the areal map, whatever
   clan owns it.

6. **Tell a clan what it loses.** The objective has the player take both enemies'
   generators, and each clan's `Fort_Captured` raises a capture want. `Enm2` has
   capturers and goes after it. `Enm1` has none, asks for its fastest design, and
   cannot make it, the capture having taken its ore or its factory
   ([15-behaviour.md](15-behaviour.md#the-capture-want-run--read-run-and-seen)).
   *Seen*: Part 6 takes `Enm1`'s generator at 44:16, its mine at 44:54 and its
   factory at 52:55; Part 6.5, a fresh start of the mission, takes the factory first,
   at 13:00.

`uv run openparkan verify` re-derives all of this from the install: the three
formulas and the units `fn51` holds back, what each raid asks `fn71` for and
what it sends, the one Small Bunker in the mission being the player's while the
raiders are the enemy's, and the winged SSMs each raider carries.

With `fDifficulty` at `varset.var`'s own 0.5 the timers stand at 472 and 920 s,
and a clock stepping 7 s every 7 to 8 s passes them at 476 and 924 — 68 and 132
takts in, about 8 and 15 minutes of play (*derived*). Each latch (`df0`, `df1`)
holds after its raid, so each runs once. A raider lost before its timer is ordered
nothing, and only the second raid falls silent for it: function 15 answers 5 for a unit
no object answers, which the first raid's `!= 0` takes for an order given and the
second's `== 1` does not. "Part 6.5" (9SBZOCWv_vE) says I01 at 13:19 and nothing in the
22:08–22:33 its second timer falls in, 72 takts later at 7.3 to 7.65 s a takt, with
its bunker standing; so by then unit 14 was gone, or had lost its leave to be ordered
([24-motion.md](24-motion.md#flag-0x800-is-the-units-leave-to-be-ordered--read-and-measured)),
~~and which is not seen~~ -- gone: *seen* lost at the northern bridge at 19:29.26, 2026-12-20
([below](#the-convoys-two-raids--read-and-measured)). Its post, (896.9, 128.5), is 320 m from Enemy 2's Large Factory,
which Part 6.5's satellite map shows as the player's at 21:50 and does not show at 19:55:
inside the 500 m an idle unit takes up a hostile from
([31-packages.md](31-packages.md#which-objects-run-a-behaviour--read)).

**What refuses a living unit its order** (*read* 2026-12-18). Function 15 hands its packet to
what the clan areal map's slot 7 answers for the id and writes 1 where that object's slot 3 takes
it, 0 where it refuses, and 5 where no object answers (`ai.dll:0x100086d4`–`0x100086f0`,
`0x10008376`). Slot 3 is `MBehaviour::AddOrder` (`Behavior.dll:0x10004a90`), which answers 0 for a
unit that is not a building on two tests of its own, and otherwise what `MakeNewOrder` answers
(`0x10004b5a`):

- the float test: an animal excepted, batteries whose capacity, the device manager's id 2, reads
  0 or less (`0x10004aef`–`0x10004b15`), which only the Tiny Towers carry;
- the leave to be ordered, flag `0x800`, clear (`0x10004b25`), which the unit's takt clears once its
  live forward top speed is under 0.5 m/s or not above its triple 2's;
- `MakeNewOrder` refusing in the editor, for a network mirror, before the unit's init, or where its
  task list will not insert or start the order (`0x10004312`–`0x10004345`, *"Incorrect Order
  parameter"*); and refusing a builder that has begun an upgrade every order until it is done
  (`0x100044ef`–`0x1000452d`,
  [32-builder.md](32-builder.md#upgrading-a-building--read)).

Unit 14, a Large Wheel Chs L-32 with four winged SSMs, is no Tiny Tower, and a single game is no
editor and has no mirrors; so a living unit 14 is refused the bunker only with its drive brought
under 0.5 m/s, or if its task list will not start an attack on it, which nothing seen suggests
(*derived*). Its wheels shot away set it burning to death; its drive under 0.5 m/s is its body
under 4.5% ([below](#the-convoys-two-raids--read-and-measured), 2026-12-20).

**What the engine does** (*measured* 2026-12-18 on openparkan's engine, the easy level, the hero
idle at his start). Left wholly alone, the second raid is silent a third way: unit 15's raid brings
the bunker down and Enemy 2's first timer takes the factory, so none of the three `fn71` finds a
target and no order is given. With the bunker kept standing, as Part 6.5 shows it, unit 14 lives to
the takt whose clock passes 1120, 1,198 s in, within 70 m of its post; its live top speed reads 11.14
m/s at its least; it is sent at the bunker, function 15 answers 1 and I02 is said
(`c03_m02s_second_raider_left_alone_takes_its_order_on_the_standing_bunker_and_warns`). So the
recording's silence asks for something done to unit 14 before 22:08: lost, or its drive under
0.5 m/s. Which of the two is not seen; the engine would warn for the second, its function 15 still
answering 1 for a unit without its leave (M12 in `engine/README.md`; since 2026-12-20 it refuses
one, below).

**The second warning is not in Part 6.5 at all** (*measured* 2026-12-20, by its sound). I02's voice,
`C03M02_I02.wav` in `voices.lib`, was cross-correlated with the whole of both recordings' sound
(mono, 11,025 Hz, the normalised correlation over the voice's own length), and so were I01 and
I03 as the control. Part 6 has each once: I01 at 12:43.97 (0.676), I02 at 22:32.39 (0.429), I03
at 64:32.65 (0.208), against a best of 0.072 anywhere else for I02. Part 6.5 has I01 once, at
13:18.93 (0.185, against 0.038 next), and I03 once, at 36:11.22 (0.267); its best for I02 is 0.061,
at 4:14.45, no higher than its noise. So the second raid said nothing in the whole 41 minutes, not
only in the window its timer was looked for in: no late timer, a clock thrown back by a load, is
hiding it.

**A load between the raids leaves unit 14 orderable** (*read*, and *seen*). Part 6.5 loads at 13:39
the save it made at 13:36, after I01. A load builds each behaviour anew, and its constructor
sets the leave to be ordered with the rest of `0xff8` (`Behavior.dll:0x10003c95`); its first takt
gives the saved orders back through `AddOrder` before the unit takt could take the leave away; the
node lives, the drive with them, the script's variables, its clock and its reservations all come
back ([15-behaviour.md](15-behaviour.md#what-else-a-superai-built-anew-starts-from--read-and-measured),
[17-saves.md](17-saves.md)). The control is Part 6, which does the same: it saves at 12:57 and
13:18, after its I01, fails at 13:54 and loads at 13:57.1, and I01 is not heard again, so the save
held the first raid's latch -- and I02 is said at 22:32.39. So the load does not refuse unit 14,
and Part 6.5's silence is play: unit 14 lost by the second timer, or its drive under 0.5 m/s.

**A drive under 0.5 m/s is a unit at death's door** (*read*, *derived*, and *run*). Unit 14's
live top is 11.14 m/s (its 95 km/h × the engine's 0.7 × (1 + 0.206) ÷ 2, the spare payload as
openparkan weighs it), so its unit takt takes
the leave away only when E falls under 0.045 of whole. E is the engine's drive times its node's
condition times the running gear's mean life ([24-motion.md](24-motion.md#what-sets-the-live-limits--read)).
- **Through the wheels it burns.** A machine with running gear is critical once the gear nodes'
  life fractions sum to *n* ÷ 2 − 1 or less, and then loses a tenth a second of the life it had
  ([13-control.md](13-control.md#critical-damage-block-entries-6-and-7--read-and-measured)); unit
  14's six gear nodes summed under 0.27 are far past that. On the engine, its six wheels held at a
  hundredth of their 750 from 5 s in, unit 14 was dead by 20 s.
- **Through the engine it is its body**, the engine sitting on node 0: under 4.5% of its 3,000 hit
  points, 135. Its large repair unit, which the AI switches on below half its life with its battery
  over 30% ([26-damage.md](26-damage.md#repair-a-units-own-repair-unit-switched-on-and-off--read-and-measured)),
  puts at most 50 hit points a second back, node 0 first, and the next unit takt gives the leave
  back.

So "only held" asks for unit 14 alive at the takt with its body within a few hits of death,
where "dead" asks for nothing more than what happened to every other enemy robot of the mission:
the bonus objective, every robot of both enemies lost, completes at 33:32.

**What the satellite map shows about unit 14's post at the timer** (*seen* 2026-12-20, the 4K
frames' map read every half second, a mark placed to its layout pixel, 6.6 m). From 21:56 the
player flies an SFB-8 Builder to Enemy 2's generator, and from 22:13 to 22:27, about when the timer
passes, it stays 117 to 172 m from unit 14's post. Hostile marks show to 221 m from it on the same
side, (803, 135) at 22:15.5, so the post is inside what it sees. **No mark stands at the post.**
Three of Enemy 2's ground units move about it:
- one keeps within 40 m of (893, 146), the place `Init` sends unit 8 to patrol, which draws its
  points within 60 m ([31-packages.md](31-packages.md#the-patrol-tick-by-tick--read)), from 22:16
  to 23:30 and again at 33:04–33:23, where the target panel names it *LTW-1 Warrior*, unit 8's name;
  its mark goes at 33:23.5, and "Enemy unit destroyed" follows at 33:24.40, the last enemy robot;
- one comes west from x 1,300 by Enemy 2's factory to x 849 and turns back, at 14.7 to 17.3 m/s
  (22:05–22:10), and one comes from the west at 13.1 to 16.4 m/s (22:21–22:25).

Unit 14 drives at 11.14 m/s at most, the slowest of Enemy 2's four (8 at 14.60, 9 at 15.65, 15 at
14.33, on the engine's figures, *measured*) -- faster only lighter by the parts it had lost, 0.13 m/s for each
tonne of its 70 t payload, so by some 15 t for the slower of the other two -- and the control is Part 6's: after I02 its *LWW-3*,
the panel naming it with *Dangerous!* from 24:09.5, closes on the bunker at 491, 474, 443 and 412
m at 24:09.5–24:18, its mark going 100 m in 10.5 s, 8.9 to 10.2 m/s. So none of the three is unit
14, and unit 14 was neither at its post nor anywhere the builder saw from 22:13 to 22:27.

**Every enemy unit lost says so** (*read*, *heard*). As a unit's record goes (`iron3d.dll:0x100751a0`)
the player's clan's plays `VOICE_UNIT_LOST` and another clan's `VOICE_ENEMY_DESTROY`,
`vr_eu_destr.wav`, when that clan's kind word (the record's `+0x730`) is not 0
(`0x1007545d`–`0x100754cd`): any enemy robot lost anywhere, seen or not. The control is Part 6:
its *SWW-8* blows up in front of the bunker's guns at 24:07–24:09, its mark goes at 24:09.0 and the
voice is at 24:09.43; its *LWW-3* falls to the hero at 30:49.5 and the voice is at 30:50.59. Part
6.5's voice, scanned the same way (normalised correlation 0.37 to 0.90), says it at 9:00.00,
9:48.99 (*MTW-3*, which the target panel trades for *MTW-4* at 9:49), 10:18.90, 10:40.15, 10:48.70,
19:29.26, 19:55.86, 20:06.99 (*SWW-5*, which leaves the panel at 20:05), 20:22.30, 21:51.96 and
22:13.17 before the timer, and at none before 9:00; and *LWW-3* is named on no target panel of
Part 6.5 from 13:39 to 34:00, read twice a second wherever the cockpit was up (*MTW-1* to *-4* are,
at 8:40–11:20, and *LTW-1*, *MTW-2*, *SWW-5*, *LWW-8* and *-9*). ~~Which of the nine unnamed
losses, if any, was unit 14 is not seen.~~ The one at 19:29.26 is, below.

**Unit 14 was dead, lost at the bridge at 19:29** (*seen* 2026-12-20). The line under the
commander's map names the object under the cursor, red for a hostile clan
([35-hud.md](35-hud.md#the-commanders-variant--read-and-seen)). Part 6.5's player, ordering its own
*MWW-6 Warrior* about the northern bridge (731, 791) from the commander's map, has the cursor's
attack octagon on one hostile mark at 19:10.0–19:10.5, the map's mark at (723, 730) and the octagon
at (728, 744), and again at 19:15.5–19:16.5, the mark at (724, 781) and the octagon at (734, 782)
and (722, 776), the next mark 72 m off; on all five frames the line reads, in red, ***LWW-3 Warrior
[no order]***. That is Enemy 2's third unit, its placed Large Wheel, unit 14: Enemy 1's third is
*MTW-3*, lost at 9:48.99, and Part 6's *LWW-3* is the second raider. Its mark, followed every half
second, comes up the road from the south at 8.4 m/s, (723, 722) at 19:09.5 to (724, 781) at 19:16.5,
under the 11.14 it can drive, and crosses the bridge at 6.5 m/s to (737, 814) at 19:22, while a
second hostile unit follows it up the road at 14.4 m/s. The two marks run together on the map from
19:22.5 to 19:25.0, two units' worth of pixels in one blot, and come apart at (724, 827) and
(737, 801). The first goes on north-west, (724, 827) at 19:26.0 to (658, 934) at 19:34.5, 14.8 m/s
and 14.0 at the least, which unit 14 cannot do whole, nor any lighter by less than some 20 t; so the
second is unit 14. It stands at (737, 795) to (737, 788) from 19:26.0 to 19:28.0, its mark goes at 19:28.5, and
"Enemy unit destroyed" is said at 19:29.26: as Part 6's *SWW-8*'s mark went 0.43 s before its voice,
and its *LWW-3* left the target panel 1.1 s before. The player's *MWW-6 Warrior* reads
*[attacking]* at 19:24.0–19:24.5.

So when the second timer passed, 22:09 to 22:34, unit 14 had been gone for three minutes:
function 15 found no object for its id and answered 5 to each order, and the second raid's
`== 1` said nothing -- the way the twenty-fifth round's test pins
(`c03_m02s_first_raid_warns_for_a_lost_raider_and_the_second_stays_silent`). It was taken from its post
with no order, 680 m up the road to the bridge, within the 1000 m an idle unit's attack may take it
([31-packages.md](31-packages.md#which-objects-run-a-behaviour--read)); what it first took up there is
not seen. The other losses at the bridge are not it: 19:55.86, a unit come up the road at 14.6 m/s at
least, and 20:22.30 at 13.2 at least; and 22:13.17's comes on toward the player's base at 14.6 at
least.

**What the engine does now** (*run* 2026-12-20). It refuses a unit without its leave: function 15
answers 0, and no order goes to it, once the unit's live forward top is under 0.5 m/s or not above
its triple 2's, where its unit takt runs (`function_15_is_refused_by_a_unit_without_its_leave_to_be_ordered`).
With unit 14's engine at a hundredth and its timer brought forward, the bunker standing, it is
refused the bunker and the factory and I02 is not said; with the engine whole, 1 and said
(`c03_m02s_second_raider_without_its_drive_is_refused_its_orders_and_the_raid_says_nothing`). So the
engine is silent for a crippled raider as for a lost one, and Part 6.5's raider was lost.

## The last six missions, and what wins each — *derived*, and played here

C03 M03 and M04, C04 M01 and M02, C05 M01 and M02, from their own scripts, objectives and
placed objects (`uv run openparkan behaviour c3m3p` and its like). Each has been brought to its
win in the engine by its hero's own keys and orders, with the hero and what he drives kept
alive; `engine/crates/parkan-world/tests/install/winnable.rs` holds the six.

| mission | won by | lost by, besides the hero |
|---|---|---|
| C03 M03 *Interception* | function 52 answers `ERROR` for both transports, 6 and 7, with neither in route 0 before it, and 0 for the neutral one, 13 | a transport in route 0, where `c3m3e` sends both by five places: 25 s on the clan's clock later `MISSION_FAILED` |
| C03 M04 *Foggy Island* | `Hero_Teleported` | the Teleport destroyed, its owner word 65534 |
| C04 M01 *Brute Force* | 52 answers `ERROR` for the three monsters, 5, 7 and 9 | nothing |
| C04 M02 *The Dead City* | `Hero_Teleported` | nothing |
| C05 M01 *The Last Gate* | `Hero_Teleported` with function 34 counting one generator | the generator destroyed |
| C05 M02 *The Epilogue* | its briefing's end: `only_briefing` is true | nothing |

- **A primary objective can be lost for good without the mission failing.** On C03 M03 the neutral
  transport destroyed fails the second objective and sends nothing else, so the mission goes on and
  cannot be won.
- **C03 M04's two islands are joined by nothing a walker crosses.** The areal map has the Teleport's
  apart from the hero's, with water between. A neutral flyer that can be boarded, 17, stands on the
  hero's side. Above the easy level `c3m4e` sends one of the three small warbots by the generator to
  take it back, and the arc sends nobody down without it.
- **C04 M01's monsters are shut down by the player's own script**, each woken by the hero in its
  route: 0 wakes the arachnid, 1 and 2 the other two. With all three awake the handler of the game's
  level, `Easy`, `Normal` or `Hard`, orders each onto the others first and the hero last. Two of the
  three die of it on every level here, and the neutral warbot by the landing is the hero's way to
  finish the third.
- **C04 M02's Teleport is not on the map until the hero is in the ruins**, route 0, where `script1`
  to `script5` clear its ground, put it down the player's and make three warbots against him
  ([15-behaviour.md](15-behaviour.md#what-the-consoles-create-bcreate-and-death-do--read-and-measured)).
  Its research centre stands on a plateau only a flyer reaches, and counts for nothing in the win.
- **C05 M01's enemy fights in three acts** (`c5m1e`). It sends its three small flyers for the lost
  generator, each as the last is lost. With none left it draws off to (150, 416), and its monster
  comes to stand over (501, 713); 105 to 128 s later `script1` to `script3` make the player three
  transformers, and at 150 s the monster is ordered onto the generator. So a player who waits loses
  it, and the mission. *Seen* on easy in "Let's Play - Parkan: Iron Strategy, Part 10 "The Last
  Gate" (Final)" (hR6FlNr1H38): the monster's message at 10:31.5 and the transformers' at 12:31.9,
  120.4 s on, against 120.1 in openparkan. A monster shot to pieces first is little threat to the
  generator: ordered onto it there, it crawls 120 m in the 110 s from 15:42 and falls short. The way
  into the ruin's undamaged floor, where its out place is, is by the ring at the ground's level and
  down one of its four ramps.

## After the outcome — *read*, and *measured*

A won or lost mission does not stop. The HUD gives way to a panel that names
the outcome, the world plays on under it, and the mission ends only when the
player presses Esc. The menus then come back, and a win is written to
`dispatcher.ini`.

**The game's state word** is `+8` of the game object (`getIGame`,
`iron3d.dll:0x1005b580`, the object at `0x1010b5f8`):

| value | written by | means |
|---:|---|---|
| 5 | the constructor (`0x1005c330`) | not started |
| 4 | the loop, as it starts (`0x1005e680`) | playing |
| 0 | `MISSION_COMPLETE` (`0x10060dd3`); the game's own complete, `0x10061970` | won |
| 1 | `MISSION_FAILED` (`0x10060e31`); the game's own fail, `0x100618a0` | lost |
| 2 | case 3 of the game's message callback (`0x1005fafc`) | the session lost (string 6225, *derived*) |
| 3 | the exit (`0x10061a30`) | leaving |

- **A repeated outcome.** A second `MISSION_COMPLETE` does nothing: the handler
  tests the word against 0 (`0x10060d8c`). `MISSION_FAILED` tests it only against 1
  (`0x10060de9`), so a failure after a win replaces it (*derived*).
- **The won flag** is `+0x157` of the parameter block the executable hands the
  game (`Run` keeps the block's address at `+4`, `0x1005c680`).

**Play goes on.** The loop (`0x1005e680`) runs until the state word is 3
(`0x1005ef9a`) and tests no other value. The units, the scripts' `Mission`
handler ([When the Mission handler runs](#when-the-mission-handler-runs--read))
and the voices carry on under the panel. No timer ends a mission.

**In openparkan a win takes the player's hands off** (a departure, asked for
from play): what is held comes up, no key and no mouse is taken but Esc and the
quick load, and no failure after the win replaces it. Otherwise a player goes on
walking under *"Press 'Esc' to continue"*, out of the teleport they have just
won by. `--play-on` has it as above.

**The panel** (`0x1009f8b0`). The interface pass (`0x100608f0`) draws the HUD
while the state word is 4, and the panel otherwise (`0x10060bae`). It does so on
every second call; a byte at `0x1010b618` flips each call, and the calls between
draw only what the debug keys add. How often the pass is called was not read. The
panel switches on the word for a title and up to four lines:

| state | title | its colour | lines |
|---:|---|---|---|
| 0 | 1012 *"MISSION COMPLETE !"* | green `#64ff64` | 5082 *"Press 'Esc' to continue"* |
| 1 | 1013 *"MISSION FAILED..."* | red `#ff6464` | 5082; 3075 *"Press 'R' to restart mission"*; 3076 *"Press 'L' to load saved game"* |
| 2 | 6225 *"Multiplayer session lost"* | green | 5082 |
| 3 | 5083 *"Exiting..."* | green | — |

- **The lines are grey**, `#f0f0f0`.
- **In a network game** (the game's `+0xe4`, parameter mode 2, *read*: [The
  parameter block's modes](#the-parameter-blocks-modes--read)) lines 3075 and 3076
  are cleared. On the session's server (`+0xe7`) a
  fourth line is added in red, 3077 *"WARNING! YOU`RE THE SERVER. IF YOU KILL THE
  GAME YOU'LL KILL OTHER PLAYERS."*, and the lines are spaced 15 wider.
- **Fonts.** The title is in `MENU_FONT` (the game's `+0x14`, set at `0x1005f9df`)
  and the lines in `GAME_FONT` (`+0x10`, `0x1005f9a0`). Each name resolves through
  `ui/menu_resources.cfg`'s font substitutes for the screen size to an entry of
  `ui/font.lib`.
- **Layout**, on the 640 × 480 screen the 2D calls take:
  - every text is centred on x 320;
  - the title sits at y 50;
  - the lines start at y 75, one font height + 2 apart, and an empty line takes
    no room;
  - a font's height and a text's width reach that screen through two scale
    queries of the display object (`0x100cd048` slots `0x10` and `0x14`), not read.
- **The box** is black at alpha `0x99`, 60%.
  - It runs from (x₀, 35) to (640 − x₀, the last line's y + 15). x₀ is the
    leftmost text's x less 30, and never below 0.
  - That these are two corners is *derived* from the box being symmetric.
  - In state 3 the box is the whole screen, (0, 0) to (640, 480).

**Leaving.** The game view's key-down handler (`0x10070db0`) takes Esc, `0x1b`:

- **A pause is lifted first.** If the interface's pause byte is set,
  `0x1008d850` clears it, and `0x1005f620` clears the game's `+0xe8` and calls
  `World3D`'s `ResumeGameTime`.
- **Once the outcome is recorded,** that is with the state word not 4, the game
  exits with code 1 (`0x10070e2c`).
- **In parameter mode 3,** Esc always exits (`0x10070e11`).
- **While playing,** Esc goes on to its other uses. It skips a briefing
  (`0x10070e75`); the rest were not followed.

After a failure or a lost session, `0x100711f0` takes R and L. It works only
while the state word is 1 or 2, and not in a network game:

| characters | exit code |
|---|---:|
| `R`, `r`, `К`, `к` | 2 |
| `L`, `l`, `Д`, `д` | 3 |

The Cyrillic four are windows-1251 `0xca`, `0xea`, `0xc4` and `0xe4`: the letters
on the same two keys of a Russian layout (*derived*). A win has no R or L.

**L loads nothing itself, and F8 does.** The panel takes three keys of its own,
Esc, R and L, and one that is not on it:

- **L** exits with code 3, as the game menu's *Load game* does: the game is
  deleted, the shell comes up on its load-game screen, and the player picks one
  of the seven slots there ([17-saves.md](17-saves.md#loading--read-and-seen)).
  It is any save, not the last one.
- **F8**, `CMD_QUICK_LOAD`, is not tested against the state word, so it works on
  the panel as in play: it exits with code 4, and the quick save loads with no
  shell between
  ([14-controls.md](14-controls.md#quick-save-and-quick-load--read-and-seen)).
  It is refused in the training campaign and in a network game; L's handler
  tests only the second.
- **F7**, the quick save, needs the state word 4 and does nothing on the panel.

*Seen*: in the recording of *The Convoy* (`-yNnsqudMzw`) the failed panel stands
from 13:54.5 with its three lines; at 13:55.8 it gives way to *"Exiting..."*
over the whole darkened screen for 10 of the video's 60 frames a second, then to
the loading screen from its empty bar, and play is back at 13:57.1 on the quick
save. No shell screen comes between. That is code 4's path, so the key was
F8 and not the L the panel offers (*inferred*: the key is not on the screen).

**The exit** (`0x10061a30`) writes its code to the block's `+0x14c` and sets the
state word to 3. The loop ends and `Run` returns 2 (`0x1005efae`).

**The executable** (`iron_3d.exe:0x401190`) alternates the two DLL objects it
binds by name (`createShell`, `getIShell`, `createGame`, `getIGame` and their
deletes). The shell runs until the player starts a mission, and the game runs
that mission. Then, by the exit code:

- **2:** the game runs again at once with the same parameters, a restart;
- **4:** the quick load, `CMD_QUICK_LOAD` on F8, and nothing else
  (`iron3d.dll:0x100a52d4`, once the quick slot's file under `/save/` is found;
  [14-controls.md](14-controls.md#quick-save-and-quick-load--read-and-seen)).
  The block is reset to mode 1, with `+0x148` 6, `+0x154` clear and no mission
  path, and the same game object runs again (`0x4012b0`–`0x4012ee`). `+0x148`
  is a save slot's index and 6 is the quick save's; a clear `+0x154` is what
  makes `Run` take the mission from that slot's file and the level load it
  ([17-saves.md](17-saves.md#loading--read-and-seen));
- **any other code:** the game is deleted and the shell created afresh, and the
  shell is handed `Run`'s 2 (`0x4012f0`).

The block (`iron_3d.exe:0x406550`) starts as mode 0, `+0x148` −1, `+0x14c` 1,
`+0x150` 2, `+0x154` and `+0x155` 1, and `+0x157` 0 (`0x401000`).

**The shell** (`iron3d.dll:0x10007960`, `IShell` slot 0):

- **It records a win.** Handed 2 with the won flag set (read at `0x10007c2f`), it
  writes `[COMPLETE]` *key* `= 1` to `MISSIONS/dispatcher.ini` (`0x10022be0`,
  through `WritePrivateProfileStringA`).
  - The key is the mission's path, with every character that the CRT's class
    test (`0x100b4a86`) refuses turned into `_` (`0x10022ce0`).
  - [22-settings.md](22-settings.md#iron_3dini-and-dispatcherini--the-players-not-the-games)
    reads the file.
- **It opens by its start switch** (`0x10008b74`). After a game, case 2
  (`0x10009980`) opens the main menu, screen 10, and then:
  - **code 1 in mode 1 or 4:** a mission path holding `campaign` or `CAMPAIGN`
    goes to the campaign branch (`0x10009c10`), and one holding `single` or
    `SINGLE` to the single-mission branch (`0x10009f40`);
  - **code 3 in mode 1, or with the block's `+0x154` clear:** the load-game
    screen, 21 (`0x10012ce0`, `"load_game"`, `"save/"`), whose chosen row
    writes its index to the block's `+0x148`, clears `+0x154` and starts the
    game ([17-saves.md](17-saves.md#loading--read-and-seen));
  - **any other code:** the main menu stays.

### The two branches, and what leads to the next mission — *read*

**Neither branch starts anything.** Both copy the parameter block's mission
path (`+4`) and read two-digit numbers out of it with `strrchr('.')`:

- the **campaign branch** (`0x10009c10`) takes the digits after the last dot,
  the mission's, less one (`0x10009c68`: `d₁×10 + d₂ − 0x211`), then cuts the
  string at that dot and takes the digits after the dot before it, the
  campaign's, as they stand (`0x10009c86`, `− 0x210`);
- the **single-mission branch** (`0x10009f40`) takes the mission's digits less
  one and nothing else (`0x10009f92`).

Those are exactly the **list positions of what was just played** — the campaign
list counts from `CAMPAIGN.00` and the mission list from `Mission.01` (below).
Neither adds one, and neither writes the parameter block. Each then posts shell
events (`0x1000aa10` builds one: a type, an integer code and a string) to the
screen the shell's `+0x54` names, which case 2 has just set to 10, the main
menu (`0x10009a76`); the campaign branch posts three, the last carrying the
campaign number and the mission index, the single branch one. **So what leads
to the next mission is the player**: the shell puts them back in the menus on
the row they just finished, and the win written to `[COMPLETE]` is what opens
the row below it.

**openparkan adds the one** (a departure): after a campaign's mission is won the
menus come back on the next one's row, and after its last on the next campaign's
([43-shell.md](43-shell.md#what-the-engine-does)). `--same-row` has it as above.

### `MISSIONS/dispatcher.ini`, and how the lists are built — *read*, and *measured*

The file is **not an order**. The order is the directory numbering, walked at
the moment a list is opened:

- **campaigns** (`0x100227a0`): `"%s%02d"` on `missions/campaign/campaign.`
  from **0** upwards, stopping at the first index whose `<path>/descr` will not
  open;
- **missions** (`0x10022220`): `"%s%02d/"` on that campaign's path + `/mission.`
  (`0x100229b0`), or on `missions/single.` (`0x10028f95`), from **1** upwards,
  stopping the same way.

Each entry's name is the **first line of its `descr`**, and each record (0x1c
bytes) carries two bytes: *complete* at `+0x18` and *available* at `+0x19`.

- **Complete** is `[COMPLETE]`'s value for the entry's own path, flattened to a
  key, and is only looked up while every earlier entry was complete
  (`0x100223ca`, `0x1002245b`, `0x10022640`). A campaign is complete when every
  one of its missions is (`0x10022998`–`0x10022a3b`).
- **Available** is the entry before it being complete, with the first entry
  starting available (`0x100227d5`, `0x1002225f`; stored at `0x10022b3a`,
  `0x10022598`).
- The list control greys an unavailable row when its caller asks it to
  (`0x1001dd39`). The campaign screen asks (`0x1000364e`, `0x100038ba`); the
  single-mission screen does not (`0x10028fab`), so both single missions are
  always open.
- **`[COMMON] ALL_AVAILABLE`.** The same object reads that key from the same
  file at construction (`0x10022195`, `GetPrivateProfileStringA` with
  `"__default__"`); a non-zero integer there sets its `+0x24` (`0x100221fe`),
  and every entry is then taken as complete without consulting `[COMPLETE]`
  (`0x1002242d`, `0x10022998`) — so every campaign and mission is unlocked.

*Measured*: the install's `dispatcher.ini` is 935 bytes, one `[COMPLETE]`
section, 21 keys, every value `1` — `missions_single_02_` and all 20 campaign
missions; no `[COMMON]` section, so `ALL_AVAILABLE` is absent and its default
applies ([22-settings.md](22-settings.md#iron_3dini-and-dispatcherini--the-players-not-the-games)).
The install holds 6 campaign directories, `CAMPAIGN.00` to `CAMPAIGN.05`, with
4, 4, 4, 4, 2 and 2 missions, numbered `Mission.01` upwards with no gaps,
beside `Single.01`–`02` and `Multi.01`–`06`; all **34** directories the
enumerators walk — 6 campaign groups, their 20 missions, the 6 multiplayer maps
and the 2 single missions — carry a one-line `descr`: *TARA. THE HOME BASE*, *Line of Fire*,
*Two strongholds (2 clans)* and so on. So the shipped tree walks exactly as the
two enumerators expect.

### The parameter block's modes — *read*

The game turns the block's mode word (`+0`) into three bytes of its own in one
place (`0x1005c748`–`0x1005c766`):

| byte | set when the mode is | what it means |
|---|---:|---|
| `+0xe4` | 2 | a network game |
| `+0xe5` | 3 | the auto-demo |
| `+0xe6` | 4 | the training campaign |

- **Mode 3** is the demo: with `+0xe5` set the loop overwrites the block's
  mission path with `missions\autodemo.00\` (`0x1005dde3`) and Esc exits at
  once, before the outcome is even looked at (`0x10070e03`).
- **Mode 4** is `CAMPAIGN.00`. The campaign screen writes the mode as it starts
  a mission: **4** for the campaign at list position 0 and **1** for any other
  (`0x1000386e`–`0x1000387c`, the `neg`/`sbb` idiom). The single-mission screen
  writes 1 (`0x10028f42`). That is why the shell's case 2 accepts code 1 in
  mode 1 *or* 4: a training mission and a campaign mission come back the same
  way.
- **Mode 2 is the network game** (*read*). The one menu write of 2
  (`0x10029075`) is the third button of the screen whose second writes the
  single-mission 1, and it goes on to screen 30, which the shell files
  `multi_login` under (`0x1000806c`, its constructor `0x1000c1d0`); the executable
  writes only 0 and 1 (`iron_3d.exe:0x401005`, `0x4012b0`). `+0xe4` has no other
  writer than `Run` and the constructor's 0 (`0x1005c500`), and what reads it is the
  network's: it clears the R and L lines above, runs only the local clan's building
  records in the frame (`0x1007db57`), makes the placed buildings without their
  mission ids (`0x100a40ee`), and keeps a new building 400 from another clan's base
  point ([32-builder.md](32-builder.md#the-model-under-the-cursor)).

### Who sends the game message 3 — *read*

The game hands `0x1005fa50` to `World3D` as it creates the world
(`0x1005ca5a`), and World3D keeps it at `0x1013b59c`. Message 3 is sent from
that module's network layer, always as `cb(0, 3)` and always latched by a flag
at `0x10795164` so it is sent once:

- when DirectPlay's system queue delivers `DPSYS_SESSIONLOST`, `0x31`
  (`0x1000986e`, `0x10009892`);
- when a send or receive fails (`0x100077c2`, `0x10013901`, `0x10013975`).

The same pointer carries message 2, the unit-lost one, with a unit id
(`0x10008855`, `0x10013aac`). So the state word 2 and its *"Multiplayer session
lost"* panel are the network's, and no single-player path reaches them.

**A briefing-only mission** (`0x1005ea08`). The briefing plays while the
level's state word `+0x710` (the game's `+0x1c`) is 5. When it ends, or Esc skips it (`0x10070e75`),
the loop reads `mission.cfg`'s `only_briefing` from its `mission` object. If
that is true, the mission is won and exits with code 1 at once.

*Measured*: `only_briefing` is true on `CAMPAIGN.01/Mission.01` and
`CAMPAIGN.05/Mission.02`, false on 25 missions, and absent from `Multi.02` and
`Multi.06`.

**The hero's loss fails the mission** (`0x100751a0`). That function runs as a
unit's record goes: game message 2, for an id whose class nibble is 3, reaches it
through `0x1007d4e0`. That it is a loss is *derived* from the voices it plays.

- **It speaks first.** A unit of the player's clan plays `VOICE_UNIT_LOST`.
  Another clan's plays `VOICE_ENEMY_DESTROY` when that clan's record has `+0x730`
  set.
- **The hero's loss fails the mission.** When the unit is the player's clan's hero
  (`Type` `0x1020000`), driven or not, the view is put on it (`0x100a4e50`) and the
  game fails (`0x10075619`). The panel then reads *"MISSION FAILED..."*.
- **It does nothing** once the state word is 3.
- **In mode 3,** the loss of the driven unit is handled elsewhere.
- **A driven bot's loss** goes to `0x10062ff0`, the mode stack's rollback: from
  a bot the hero is put out beside it
  ([39-boarding.md](39-boarding.md#when-the-driven-bot-is-lost--read)).
- **In a network game,** losing another clan's hero while at most one hero is left
  wins the mission (`0x10075381`; `0x10072cb0` counts `Type` `0x1020000`,
  *derived*).

**For an engine**, on Mission 01:
1. **On `MISSION_COMPLETE`,** keep simulating. Draw the panel in place of the
   HUD:
   - a 60% black box;
   - *"MISSION COMPLETE !"* in green `MENU_FONT` at (320, 50);
   - *"Press 'Esc' to continue"* in grey `GAME_FONT` at (320, 75), both centred
     on a 640 × 480 layout.
2. **On Esc,** end the mission, mark `missions_campaign_campaign_00_mission_01_`
   complete, and return to the menus.
3. **On a failure** (the hero lost, or a script's `MISSION_FAILED`), show the red
   title and the R and L lines. R restarts the mission with the same parameters;
   L goes to the load-game screen; F8 loads the quick save, as it does in play
   outside the training campaign.
4. **Nothing runs the next mission.** Build the campaign list by walking
   `MISSIONS/CAMPAIGN/CAMPAIGN.%02d/` from 00 and each one's `Mission.%02d/`
   from 01, naming each by its `descr`'s first line, and open a row only when
   the row before it is in `[COMPLETE]`. Then put the cursor back on the
   mission just finished: `CAMPAIGN.00/Mission.01` is campaign 0, mission 0.

## Capturing a neutral warbot, for an engine — *read*

The capture is [27-ownership.md](27-ownership.md#a-neutral-unit-is-taken-by-the-hero--read-and-measured)'s,
in this order:

1. **Make the warbot the hero's current target.** How the target is picked is
   read elsewhere. The game's own `T01_H05` says the right mouse button
   selects what is in view, and Tab cycles.
2. **Press Enter.** That is `CMD_ENTER_STATE` (730, `SCAN_W_ENTER`). The
   player must be driving the hero.
3. **The target must pass three tests:**
   - its `Type` has no bit outside `0x103e000`;
   - it is within 20 of the hero across the ground;
   - its clan's type is 3, neutral.
4. **`MBehaviour::Capture`** gives it the player's clan, SuperAI and areal
   map. It joins the player's count at once, Enter filing it as slot 4's
   event 1 (`iron3d.dll:0x1007204d`), and leaves the neutrals' at their next
   takt (*read*,
   [What takes an object off](#what-takes-an-object-off-the-clans-own-takt--read)).
5. **If the bot can be boarded**, the hero boards it: its record's `+0x30` is
   4 and its class-1 turret still has life. The view goes to state 1 with that
   bot, and the player drives the bot from then on
   ([39-boarding.md](39-boarding.md)).

## Ambient sound — *read*, and *measured*

- **The theme.** `mission.cfg`'s `ambient_music_loop` `THEME` goes to the sound
  server's slot 2 at mission load (`iron3d.dll:0x1005e2e1`), and again out of
  the briefing object's destructor, which drops the resource cache and then
  plays it (`0x10030fca`, [21-briefing.md](21-briefing.md#how-the-briefing-is-shown--read-and-measured)).
  The recording has no theme until the briefing hands over.
- **The variations.** `ambient_music_variation`'s names are gathered as
  `DEFAULT_`, `DAY_` and `NIGHT_` + `VARIATION1`, `2`, … for as long as the
  key exists (`0x1005f8f1`), into three lists keyed 0, 1 and 2 by the prefix
  (`0x1008e650`). That runs in the mission's set-up (`0x1005f650`, called from
  `0x1005e091`), before the loop and so before any briefing.

**When one plays** — *read*. The game frame keeps a stamp (`+0x90`) and a wait
(`+0x94`). Each frame it asks `services.dll`'s `ITimer` how many seconds have
passed since the stamp (slot 3), and when that is more than the wait
(`0x1005eb57`) it takes a new stamp (slot 2), draws a new wait of
**10 + `rand()` % 10 seconds** — the float 10.0 at `0x100e5d6c`, `rand()` at
`0x100b47d0`, the CRT's, seeded once from `timeGetTime()` (`0x1000798f`) —
and plays one variation (`0x1005eb7a`–`0x1005ec03`). Both stamp and wait start
at 0, so the **first frame plays one**, and the rest are **10 to 19 s** apart.
The only gates above it in the frame are the pause byte `+0xe8` and the game's
state word at 3 (`0x1005ea7f`, `0x1005ea8d`): no test of the briefing's state
word 5 stands between them and the tick, so the variations play during a
briefing as well.

**Which one** (`0x1008e690`):

- **The list** is chosen by the part of the day (`0x1008e760`). When the
  mission gathered no `DAY_` and no `NIGHT_` name, it is the `DEFAULT_` list.
  Otherwise the level's `+0xae4` is asked for its interface 3 and that
  interface for a flag (its slot 6); the flag picks the `NIGHT_` list and its
  absence the `DAY_` one. With no object there, or no interface, it is the
  `DEFAULT_` list again (`0x1008e82e`), which no mission meets.
- **The flag is the atmosphere's night** — *read*. The level's `+0xae4` is what
  the mission load's `AddNewObjectToGame` of class 7 answers
  (`0x100a24b5`–`0x100a24c3`), the atmosphere
  ([35-hud.md](35-hud.md#the-sky-is-the-one-object-of-kind-7--read)), which no
  outer object aggregates: its loader is handed 0 for one
  ([22-settings.md](22-settings.md#what-the-loaders-do-and-who-asks-for-them--read)).
  Every interface's `QueryInterface` comes to one (`0x1006f870`), which gives id 3 the sub-object at `+0x130` (`Terrain.dll:0x1006f9c8`,
  the byte table at `0x1006fa71`), whose slot 6 (`0x10070710`):
  1. asks the `+0x134` interface's slot 1 (`0x100709b0`) for the first object on
     the atmosphere's list whose type, its slot 5, is 0 — a `SUN`, the sun's or the
     moon's body ([10-sky.md](10-sky.md#the-ten-opcodes)) — and copies that
     body's `+0x84`, or three zeros when no body is up (`0x100709f3`);
  2. answers **night while the length of those three is not over 1.1**
     (`0x1009bb48`, `test ah, 0x41`).

  `+0x84` is properties 0–2 the atmosphere hands every body of the type alike,
  slot 19's colour ÷ 255 × the third float: the main light's colour before the
  flare lifts it ([10-sky.md](10-sky.md#what-the-sun-does-with-its-seven-values)).
  It is the same length against the same 1.1 the sun's draw tells the lamps by
  ([11-effects.md](11-effects.md#a-lamp-burns-by-night--read-measured-and-seen)),
  with **no body up counted as night**.
- **The pick.** An empty list plays nothing; a list of one always plays it.
  With more, two 16-bit words at the object's `+0x10` and `+0x12` step as
  `s0 ← (s0 << 1) ⊕ s1`, `s1 ← (s1 >> 1) ⊕ s0`, and the index is `s1 mod n`,
  drawn again while it equals the last index (`+0x1c`). **A variation never
  repeats immediately**, as a CD track does not. The two words are the halves of
  one `ngiGetClocks`, the processor's clock as the game object is made
  (`0x10061ea0`, called at `0x1005c3b8` and `0x1005c3fb`, *read* 2026-12-13), so
  the order differs from one run to the next. The wingmen's acknowledgements draw
  through the same routine ([31-packages.md](31-packages.md#the-wingman-menu-from-first-person--read-and-measured)).
- Both the theme and a variation go to the **same** call, `ISoundServer` slot 2
  (`0x1005e2e1` and `0x1005ec03`, `services.dll:0x10011bb0`), with the resource
  name alone and no loop flag.

**A type-5 descriptor does loop its sound** — *read*, end to end.
`services.dll`'s loader switches on the `type` **twice**, and the second switch
is the one that matters:

- the descriptor's **object** comes from the table at `0x1000a17c`
  (`0x100096e1`), where types 4, 5 and 7 share one case (`0x100097ff`, a
  0x20-byte resource of kind 3, vtable `0x1003a498`) — which is why an earlier
  reading here stopped and called the question a negative;
- each **binding** then goes through a second table, `0x1000a198`
  (`0x10009909`), and there the three part. The cases are the same code but for
  one immediate, the flags handed to the sound: **0** for type 4
  (`0x10009ab2`), **2** for type 5 (`0x10009ae3`) and `0x200` for type 7
  (`0x10009b14`). Each then calls `niGet3DSound`'s slot 7
  (`Ngi32.dll:0x1000cab0`) to build the sound, and stores it in the resource's
  name map with `map[name] = sound` (`0x10009b32` into `0x1000b6b0`, the
  `operator[]`, stored at `0x10009b37`).
- The flag survives: the sound's constructor (`Ngi32.dll:0x1000e980`) keeps it
  masked by `0x702` at the sound's `+0xc`, and the play — the resource's slot 3,
  the one `ISoundServer` slot 2 tail-jumps to (`services.dll:0x10011bdd`) —
  shifts that word right by one and masks it to 1 (`0x1000eb15`–`0x1000eb1c`),
  handing it to `IDirectSoundBuffer::Play` as its flags. **Bit 1, the value 2,
  is `DSBPLAY_LOOPING`.**

So the theme loops because its descriptor is type 5, and a variation does not
because its descriptor is type 4 — the one thing the two types decide. What
type 7's `0x200` is for is not read, and no shipped descriptor uses it
([20-resources.md](20-resources.md)).

*Measured*, over all 29 shipped `mission.cfg`:

- every one declares both objects; `ambient_music_loop` is `type = 5` on all
  29 with exactly one `THEME`, and `ambient_music_variation` is **`type = 4`**
  on all 29 — the variations are ordinary sounds, not music;
- the 29 write **171 variation lines** binding **170 names**, 2 to 13 each:
  `Single.02` writes `DAY_VARIATION1` twice, `atm_bees.wav` and then
  `atm_bird2.wav`, and since the loader binds each line with `map[name] = sound`
  the second replaces the first — `atm_bees.wav` is built and dropped, and never
  plays in that mission. It is the only repeated key in the 29;
- **17 missions** use `DAY_`/`NIGHT_` (5 to 9 day names, and 0 to 4 night ones
  — C01 Mission 01 names six day variations and no night one, so its nights are
  silent) and **12** use `DEFAULT_` (2 or 3); **none mixes** `DEFAULT_` with the
  others, so the day/night branch above never falls back;
- no mission goes past `VARIATION9`; **three themes** serve all 29
  (`atm_c1_lp.wav` on 8, `atm_c2_lp.wav` on 15, `atm_c3_lp.wav` on 6), and the
  variations are the same handful of `atm_bird*`, `atm_frog*`, `atm_bees`,
  `atm_c2_*` and `atm_c3_*` members of `sounds.lib`.

*Measured*, the night against the engine's stand-in, *no celestial body is up*,
over the 17 missions that gather `DAY_` and `NIGHT_` names, each second of one
whole cycle of each sky: **69,583 of 107,640 seconds are night** as read, where
the stand-in had 58,662. The 10,921 between, on 16 of the 17, are **6,023 with
the moon up** — a moonlit night, which the stand-in filled from the `DAY_`
list — and 4,898 with the sun up and its light not yet, or no longer, over
1.1. Only C01 M01's sky never differs. The read is never day where the stand-in
was night: no body up is night both ways. The engine now asks the read
(`parkan_sim::sky::night`).

## Music: the CD's tracks — *read*, and *measured*

The music is not a sound resource. It is **audio CD tracks**, which the Steam
install ships as `MUSIC/Track02.ogg` to `Track10.ogg` (nine files) beside a
`winmm.dll` whose only string about them is `%s\Track%02d.ogg`: a CD track *n*
is `Track`*nn*`.ogg` (*measured*; the `winmm.dll` is third-party and not read).
Track 1, the data track, has no file.

**The player.** `iron3d.dll`'s `createSubsystems` (`0x1005b6d0`) makes a CD
player object (`0x1008e260`, one global at `0x1010b608`):

- it reads `Iron_3D.ini`'s `PLAY_CD_MUSIC` as an integer, and a 0 there turns
  every play into a no-op (`0x1008e2dd`–`0x1008e329`);
- it opens the CD through `Ngi32.dll`'s 3D sound (`0x1008e390`, its slot 9,
  `0x1000cc30`) with `FORCE_CD_SOUND` (`0x1005bb8c`), and keeps the track count
  and whether track 1 is audio (the CD object's slots 6 and 8, `0x1000ef30` and
  `0x1000f050`; `MCI_STATUS_NUMBER_OF_TRACKS`, and `MCI_CDA_STATUS_TYPE_TRACK`
  against `MCI_CDA_TRACK_AUDIO`);
- it reads `SFX_VOLUME` and `CD_VOLUME` as integers and hands each on × 0.01
  (`0x1005ba69`–`0x1005ba80`, `0x1005bb41`–`0x1005bb58`), which `Ngi32.dll` sets
  as that share of a mixer control's range (`0x1000cf5c`–`0x1000cfec`).

The install sets `PLAY_CD_MUSIC=1`, `SFX_VOLUME=12`, `CD_VOLUME=12` and
`FORCE_CD_SOUND=".\MUSIC\"` (*measured*).

**Playing a track** (`Ngi32.dll`'s CD object, vtable `0x1003178c`). It opens
MCI's `cdaudio` in tracks-minutes-seconds-frames (`0x1000ec50`). Play
(`0x1000ed60`) plays track index + 1 from its start to the next track's; its
flag 2 marks the track as looping, and it notes when the track will have run,
now plus the track's length (`0x1000ee25`). Each tick of the 3D sound
(`0x1000ca42`–`0x1000ca85`), 2 s past that time and once MCI's mode reads 2, a
looping track is played again from its start, and any other is marked
finished (`+0x3c`).

**Which track** (`0x1008e4d0`, with a loop flag). With one track that is audio,
track index 0; with two and track 1 not audio, index 1; with more, `rand()` over
the count until the pick differs from the track playing and is not index 0
unless track 1 is audio. So the install's CD plays a random one of tracks 2 to
10, never the same twice running. `rand()` is the C library's
(`0x100b47d0`), seeded once from `timeGetTime()` (`0x1000798f`).

**When** (`iron3d.dll`):

- **At a mission's load**, unless a briefing is running (state word 5), a random
  track (`0x1005e1ca`).
- **At a briefing's start** the CD stops (`0x10031431`), and the `briefing`
  object's `cd_track` in `mission.cfg`, when there is one, plays looping as a track
  index, so CD track `cd_track` + 1 (`0x10031500`; its argument 1 becomes the loop
  flag 2).
- **Every game frame outside a briefing**, when the player's track is marked
  finished, another random track (`0x1005ea34`–`0x1005ea4e`, no loop).

So a mission with no `cd_track` is silent through its briefing and starts a
random track on the first frame after it, and moves to another random track
2 s after each ends (*derived*). *Measured*: only `CAMPAIGN.01/Mission.01`
names a `cd_track` (3), and it is a briefing alone; `ui/shell_ctrls.cfg`'s `main_menu_track` is −1, "play
random track".

**Against Mission 01's recording** (*measured*): `Track07.ogg`'s first 20 s is
found in the recording's audio at 99.65 s (normalised correlation 0.44; no other
track above 0.07), the moment the briefing hands over. Twenty seconds on, the
recording is 9.8 dB under the file's own level over the same span, where a voice
sits 11.8 dB under its file: music and sounds come out alike, as the equal
`CD_VOLUME` and `SFX_VOLUME` say.

## Not established

- ~~The clock unit of the behaviour takt that times the route reports.~~
  Answered: game milliseconds, read off `Terrain.dll`'s handler for the same
  message 1, which spends its parameter against `GetTimeDiffInSec() * 1000`
  ([Who stands in a route](#who-stands-in-a-route--read)). Its `rand8` is the
  low byte of `Behavior.dll`'s own never-seeded `rand()`, and a unit's first
  takt runs at once.
- ~~How a destroyed or captured unit leaves function 31's list.~~ Answered, at
  the second reading: at its clan's next takt, whose first walk
  (`ai.dll:0x10005910`) looks every entry up by its id and writes −1 into the id
  and the type of one whose object is gone or whose owner word is no longer the
  clan's (`0x10003e40`, `0x10003ffc`–`0x10004003`); functions 31 and 34 pass
  over a −1. A capture files the object with its taker at once. The list is
  never shortened. The first answer here, *it does not*, came from a search
  that could not see a store made through the record's own `this`, and would
  have left six missions' objectives unreachable; the recordings of C03 M02 show
  both counts fall
  ([What takes an object off](#what-takes-an-object-off-the-clans-own-takt--read)).
- ~~Function 15's answer: whether the unit takes the order (1) or refuses it
  (0), and when the order reaches the unit.~~ Answered: the answer is the
  unit's `MBehaviour::AddOrder`, called inside the handler
  (`ai.dll:0x100086d4`–`0x100086f0`), so the order lands, and starts if it
  starts at once, before the script's next node; 5 for no object, 0 for a
  by-name build with no design. 21 of the 236 calls keep the answer and all 21
  test it, in 9 scripts
  ([Mission 03, what the scripts ask](#what-the-scripts-ask--read-and-measured-1)).
  ~~Not followed: the float test `AddOrder` makes of a non-building before the
  leave to be ordered (`Behavior.dll:0x10004aef`–`0x10004b15`).~~ **Read**
  2026-12-18: it asks the device manager for id 2, the batteries' capacity, and
  refuses an answer of 0 or less, which only a battery of capacity −1 gives —
  so it refuses every order to a *Tiny Tower*, 28 of the 267 placed robots,
  from the start; animals, which carry the same battery, are let through. No
  function 15 of the shipped scripts names one; function 28's groups can hold
  them ([The float test](#addorders-float-test-refuses-a-tiny-tower--read-and-measured)).
- ~~Where a message's text is drawn and for how long.~~ Answered: in the
  message box at the top, for 20 seconds
  ([35-hud.md](35-hud.md#the-message-box--read-and-measured)).
- ~~What `info_system` changes on screen: it makes a history entry kind 4
  rather than 3.~~ Answered: the box's header, *from: Information assistant*
  rather than *from: Training assistant*
  ([35-hud.md](35-hud.md#the-message-box--read-and-measured)).
- ~~What the game shows after `MISSION_COMPLETE`.~~ A panel in place of the HUD,
  until Esc exits to the menus, which record the win
  ([After the outcome](#after-the-outcome--read-and-measured)). Still open:
  - ~~what the shell's campaign branch (`0x10009c10`) and single-mission branch
    (`0x10009f40`) show, and so what leads to the next mission~~. Answered:
    neither starts anything -- they name the campaign and mission just played to
    the main menu, and the player picks the next
    ([The two branches](#the-two-branches-and-what-leads-to-the-next-mission--read));
  - ~~which parameter modes 3 and 4 are~~. Answered: 3 is the auto-demo and 4
    the training campaign, `CAMPAIGN.00`
    ([The parameter block's modes](#the-parameter-blocks-modes--read));
  - ~~the display's two scale queries that place the panel's text~~, answered
    in [35-hud.md](35-hud.md#how-the-radar-draws--read): the screen's width over
    640 and its height over 480;
  - ~~who sends the game message 3 that sets the state word to 2~~. Answered:
    `World3D.dll`'s network layer, on `DPSYS_SESSIONLOST` or a failed send
    ([Who sends the game message 3](#who-sends-the-game-message-3--read)).
- ~~Whether the hero keeps reporting its route while it sits inside a boarded
  bot.~~ It does, where the bot goes: in a recording of Mission 02 route 4's
  message plays while the hero flies the warbot over the lake
  ([Mission 02](#seen-in-a-recording)). How its position reaches the report
  is boarding's (39-boarding.md).
- Whether the `Mission` handler runs while a building's screen or the
  designer is up. The frame's gate is the level's state word at 5 or the
  pause byte `+0xe8`. Only the briefing writes 5 (`iron3d.dll:0x100a2a91`):
  the other eight writes of an immediate store 1 or 4, and all 39 calls of the
  setter (`0x100a4f90`) pass 1, 2, 3, 4 or 6 (*measured*). Whether those
  screens set the pause byte was not read.
- Mission 02's medusas: ~~what the attack does with the figures and the circle
  the migrate task gives it~~ — answered: the gate merges them into the attack's
  limit, whose start stamps its time; slot 9 ends the attack past that time or
  outside the circle, in three dimensions, and migrate beneath it starts again
  ([31-packages.md](31-packages.md#a-hit-pulls-a-unit-in--read)). ~~Still open:
  how a flyer's migration point, which takes the pasture centre's height, meets
  its flying height; and which difficulty profile a medusa holds, whose
  `Speed_MaximumFactor` decides whether it is asked for less than the 10 m/s its
  moving states allow~~ — **read**: the walker gives the point 45 to 95 m over
  the ground, and no unit holds a difficulty profile, so the factor is 1 and the
  medusa is asked for 13 m/s
  ([The medusas](#the-medusas--read-and-measured)). ~~Still open: what brings the
  velocity the Wizard writes, a climb past 5.5 m/s, inside a moving state's box;
  as read, a grazing medusa holds its hover.~~ — **read** 2026-12-15: the body's
  step holds it to the live top speed, 2 up, so the climb is always inside, and
  the hover's anchor, every 3.83 s, catches a walk whose first leg ramps slowly
  enough; a steep leg to the walker's 45 to 95 m does. ~~What holds the game's
  medusas low~~ — nothing: the recording shows the farther at least 42 m over the
  ground before any fight, and the engine's stand-in that held them low is dropped. ~~Why
  a medusa off its pasture flies there once a fight is over, and not before~~ —
  neither walk is different: each is a draw on its start against the hover's
  anchors, and both go to the pasture as read
  ([The medusas](#the-medusas--read-and-measured)). Still open: what the game's
  medusa off its pasture does — no recording on hand shows one.
- ~~What the behaviour does with the message 6 it sends itself for each tactical
  areal it is in.~~ **Read** 2026-12-18: it is no message to itself but the
  behaviour's notice, slot 51 (`Behavior.dll:0x1000d580`), to its clan's SuperAI
  and the game's callback 5. The SuperAI's dispatcher writes the unit's id into
  `dCurrentSender` and runs no handler for an event 6 (`ai.dll:0x10005d7c`, the
  table `0x10005e34`); the callback acts on 2 and `0x104` alone. The scripts read
  that variable's value only in `Fort_Captured`, 23 calls in 14 scripts, which
  the dispatcher runs straight after writing it, so nothing a script reads sees
  it ([What message 6 does](#what-message-6-does--read-and-measured)).
- ~~What takes a dead unit off the route lists function 32 reads, if anything
  does: only its own report moves an id, and it reports no more
  ([Who stands in a route](#who-stands-in-a-route--read)). It was folded into
  the question of the SuperAI list until that one was read.~~ **Read**
  2026-12-18: its deletion, its controller's `+92` ms after it died.
  `DeleteGameObject`'s `delete` releases the behaviour, whose release hands the
  id to the system areal map's slot 16 (`Behavior.dll:0x100057fd`,
  `ArealMap.dll:0x10020e30`), which reports it through slot 18 with no position:
  out of every list and into none. Until then a script finds the dead unit in
  its route. The control is the report's own removal, which the sweep of the
  tactical areals' `+0x98` finds in slot 18 beside the constructor, the
  destructor and slots 29 to 33
  ([What takes a dead unit off](#what-takes-a-dead-unit-off-a-route--read)).
- ~~How strings 6170 and 6223 are put together for a message heard before.~~
  **Read** 2026-12-18: not at all. They are the history record's two texts,
  6170 its lines and 6223, `sprintf`ed with the help key, its box's footer; the
  header is the message's own, and the help screen's history takes no line for
  it ([Messages](#messages--read-and-measured)).
- ~~The order the resource manager looks a sound's name up in, when two
  descriptors bind it.~~ **Read** 2026-12-18: from the head of its one sound
  list, in load order, `ui/game_resources.cfg` before the mission's
  `mission.cfg`; the first that binds the name answers
  (`services.dll:0x1000a520`). No name in the install is bound twice but three the
  two interface files bind alike, so nothing resolves differently
  ([Messages](#messages--read-and-measured)).
- ~~The ambient variations' schedule.~~ Answered: one every 10 + `rand()` % 10
  seconds from the first frame on, picked from the part of the day's list by a
  two-word generator that never repeats the last
  ([Ambient sound](#ambient-sound--read-and-measured)). ~~And whether a type-5
  descriptor loops its sound~~: it does, through the flag its binding case hands
  the sound (2, `DSBPLAY_LOOPING`) where type 4 hands 0. Still open there: ~~which
  flag of the level's `+0xae4` object the day/night branch reads (its interface 3,
  slot 6, `0x1008e7f7`–`0x1008e81a`)~~ — **read** 2026-12-18: the atmosphere's
  night, no `SUN` body up or the main light's colour not over 1.1, the lamps'
  own test (`Terrain.dll:0x10070710`); against the engine's *no body up* it is
  night on 10,921 more of 107,640 seconds over the 17 skies, 6,023 of them
  moonlit ([Ambient sound](#ambient-sound--read-and-measured)) — and what type
  7's `0x200` is for. ~~Where the picker's two words start~~ — **read**: the
  processor's clock.
- ~~A failure on the hero's death.~~ The game fails the mission itself when the
  player's clan's hero is lost (`iron3d.dll:0x10075619`,
  [After the outcome](#after-the-outcome--read-and-measured)), though
  `CLAN_HERO_KILLED` does nothing in this build
  ([21-briefing.md](21-briefing.md#messagescfg--the-in-mission-dialogue)) and
  Mission 01's script never fails. ~~What a driven bot's loss does
  (`0x10062ff0`) is not followed.~~ It rolls the mode stack back, which puts
  the hero out ([39-boarding.md](39-boarding.md#when-the-driven-bot-is-lost--read)).
- ~~Why `T03_H03` and `T03_H02` never show in Mission 03's recording.~~ —
  **measured**: the hero never stands in routes 4 or 5. The radar's two marks,
  the transport and the builder, put its walk from the lode to the bunker on one
  straight line 8 m north of route 4 and 21 m south of route 5, and nothing but
  the route and the latch gates either message
  ([Mission 03, seen in a recording](#seen-in-a-recording-1)).
- ~~Why the patrol took about 85 s to reach the base, where a straight flight is
  37–44 s.~~ — **measured**: the 37–44 s took the chassis's authored speed. The
  flyers come in at 0.8 of their live top speed along the ground + 15, 12.7 and
  14.2 m/s across it on the satellite map, and meet the defence some 275 m short
  of their place ([31-packages.md](31-packages.md#seen-in-a-recording)).
- ~~Why the engine's L-2f on *Ballen's Crossing* stops about 100 m short on its Route with
  C02 Mission 02's enemy units left in place, and whether the game's would~~ (seen
  2026-12-15 while timing Part 3's Route). **Measured** 2026-12-18: it does not stop, it is
  shot down, 117.5 m short of the route's first point, 14.0 s after the order (45.2 m
  and 17.3 s since the twenty-fifth round's Wizard dt). Clan 1's
  patrol by the route's start empties the shield sectors that face it, and the first homing
  `fm_h_01`, 2,500, of the two `23tower`s that stand 100 m from that point lands on an
  emptied sector and takes the 1,236 left in node 0. A go answers 0 to an engagement and a
  stop and a patrol answer 1, as read, so the game's would be shot down too; no recording
  shows it, the recording's player having fought those units first
  ([Mission 04, seen](#seen-in-a-recording-2)).
- ~~How a turret component on a chassis's own controller poses its nodes against the chassis's
  frames~~ (queued 2026-12-13 from the engine's stand-ins). **Read** 2026-12-18: as any
  controller's channels do. The part load gives each channel not flagged 4 its node's own
  segment (`Control.dll:0x1000903c` → `0x10009950`), and the rest of the body plays its
  state. On the five animals the yaw channel is flagged 4 and poses nothing, and the pitch
  channel tilts a `GP` node with no geometry; the engine poses them so now
  ([The medusas](#the-medusas--read-and-measured)). ~~And how an animal's gun aims, its pitch
  channel having no point~~ — **narrowed**: with no pitch point the gun has no sight and does
  not converge, and its round leaves along its barrel point's own direction, on the `GP` the
  pitch channel tilts (`0x10028130`, `0x1002a316`–`0x1002a34c`). ~~Left: what the trace asks of
  that pitch channel (`0x10027826`–`0x10027933`), so the engine still fires an animal's gun
  straight at the traced point.~~ **Read** 2026-12-18, the trace's half by the twenty-sixth round:
  the pitch is asked the target's rise as on any turret; ~~and what turns an animal's body to its
  target~~ — nothing aims it but its walk, whose points an animal takes on its target's own place
  three times in ten, and it shoots only while it walks
  ([What turns an animal's body](#what-turns-an-animals-body--read-and-measured)). The engine
  fires its rounds along the barrel now.
