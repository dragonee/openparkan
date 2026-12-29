# Evidence: objectives

What [objectives.md](../objectives.md) rests on, under the same headings.

**Every claim is tagged**, as in [15-behaviour](../../15-behaviour/):
- *measured* is re-derived by `openparkan verify`;
- *read* comes from the disassembly at the address given;
- *seen* is in a recording;
- *derived* follows from those;
- *guess* fits and is not established.

## When a script looks at the mission

### When the Mission handler runs

Status: *read*.

`iron3d.dll`'s game frame (`0x1005ed85`) does two things, unless the game is
paused (its byte `+0xe8`), the game's state word `+8` is 3
([After the outcome](#after-the-outcome)), or the level's
state word `+0x710` is 5:

1. It calls SuperAI slot 9 for **the local player's clan only** (the clan
   record at `+0xad0`).
2. It calls slot 3 for every clan.

- **Slot 9** (`ai.dll:0x10001b80`) runs the `Mission` handler.
  - It runs when `timeGetTime` has reached a next-run time, and then sets that
    time to now + 2000 ms.
  - The next-run time is one word for the whole module (`0x10054c68`). That
    is harmless while the frame calls the slot for one clan. Four more calls
    through a `+0x50` pointer's slot 9 in `iron3d.dll` are on a unit's manual
    controller, not on a SuperAI: as the game menu opens (`0x10064604`,
    `0x10064629`; [39-boarding](../../39-boarding/evidence.md#the-game-menu)), as
    the help screen does (`0x10067887`) and as a briefing starts (`0x100a2a6a`;
    [39-boarding](../../39-boarding/evidence.md#the-other-writers-of-0xa2)).
- **Slot 3** (`0x10001780`) is the clan's takt.
  - It runs every 7000 + rand % 1000 ms, on the wall clock as slot 9 does: it
    runs once `timeGetTime` has passed the deadline at the SuperAI's `+0x860`
    (`0x100017ae`–`0x100017ca`) and sets the next to `timeGetTime` + 7000 +
    `rand` % 1000 as it runs (`0x100017df`–`0x100017f9`). So a late takt moves
    every later one, and a pause, which skips the frame, costs a clan what the
    pause lasted beyond its deadline. A quick save does not pause
    ([14-controls](../../14-controls/evidence.md#quick-save-and-quick-load)).
  - **A unit or a building filed on the clan's list brings the next takt 1.4 s
    nearer** (*read*): slot 4, called for an object that is there and not yet
    on the list, takes 1400 off the deadline as it returns, whichever its event
    (`0x10001a9d`–`0x10001abc`, a 64-bit add of −1400 to `+0x860`). So a
    clan's first takt after a build is the sooner for it.
  - `rand` there is the module's own and **never seeded**: its state starts at
    1 in every game and every clan's takt, function 70 and the design draw step
    the one stream
    ([15-behaviour](../../15-behaviour/evidence/designs.md#function-69-sets-how-sloppy-the-ais-design-pick-is)).
    The first jitter any clan draws is 41 ms.
  - Each run adds 7 to the seconds clock that function 59 reads
    ([15-behaviour](../../15-behaviour/)), then runs `Problems<n>`.
- **Slot 5** (`0x10001ae0`) runs `Init`, once.
- **The four handlers** the SuperAI looks up by name at construction
  (`0x1000160b`) are `Mission`, `Problems0`, `Mech_GeneratorFound` and
  `Fort_Task_Complete`. The rest are reached from those, or from a problem
  ([15-behaviour](../../15-behaviour/evidence/scripts.md#the-handlers)):
  - **On an event**, through slot 18 (`ai.dll:0x100020a0`), a handler runs at
    once, unless one is running already. For a unit, events 1, 2, 3 and 8 run
    `Mech_GeneratorFound` and the three handlers after it, the last of them
    `Hero_Teleported`; for a building, events 3 and 7 run `Fort_Task_Complete`
    and the one after it, `Fort_Captured`
    ([27-ownership](../../27-ownership/evidence.md#teleport-out-0x4000)).
  - **On the clan's takt**, a problem's `_Continue` handler runs before
    `Problems<n>` and its `_Start` after it
    ([15-behaviour](../../15-behaviour/evidence/planner.md#the-planner-when-a-_start-runs-and-when-a-_continue)).

**What stops it.** Two of the three gates can hold while a mission is on: the
level's state word at 5, and the pause byte.
- **State 5 is a briefing's.** Only the briefing writes 5
  (`iron3d.dll:0x100a2a91`): the other eight writes of an immediate store 1 or 4,
  and all 39 calls of the setter (`0x100a4f90`) pass 1, 2, 3, 4 or 6 (*measured*).
- **A building's screen and the designer write neither**, so the handler runs on
  under both ([36-factory](../../36-factory/evidence.md#the-designer-does-not-pause-the-world)).

So a player script's `Mission` handler sees the world every 2 s. From the
frame, an enemy's or a neutral's `Mission` handler never runs (*derived*), and
an enemy clan does what it does out of its problem handler on its own takt —
[The Convoy's two raids](missions.md#the-convoys-two-raids) is the
plainest case of it.

The engine keeps both clocks: `Progression::tick` runs every clan's takt, which
steps that clan's seconds clock 7 s on and runs its `Problems0`, and then the
player clan's `Mission` handler when it is due.

The handler's variables belong to the SuperAI (`+0x18`,
[15-behaviour](../../15-behaviour/evidence/functions.md#how-a-handler-runs)). They keep their values
from one run to the next, and a save writes them
([17-saves](../../17-saves/)). Mission 01's latches depend on that.

## Trigger areas

### Routes are tactical areals

Status: *read*, and *measured*.

`data.tma` opens with a list of routes ([04-missions.md](../../04-missions.md)):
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

### Who stands in a route

Status: *read*.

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
    [What message 6 does](#what-message-6-does).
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
    ([What takes a dead unit off](#what-takes-a-dead-unit-off-a-route)).
- **The player's hero reports too** (*derived*). Taking a unit over clears
  only the AI's flags `0x10`, `0x20` and `0x40`
  ([29-weapons](../../29-weapons/evidence/firing.md#who-may-drive-a-units-guns)), not
  flag 2. And 32 of the 36 route tests the scripts make name the hero, which
  the player drives the whole mission (below).

#### What message 6 does

Status: *read*, and *measured*.

**It is a notice, not a message to itself.** The send is through the
behaviour's own vtable (`0x10059250`), slot 51 (`0x1000d580`), which every
event of a behaviour goes through — an order done (3), a capture (7), a build
refused (`0x102`) or failed (`0x103`), an upgrade's place not found (`0x101`).
It hands the record on twice:

1. to its clan's SuperAI, `+0x4c`, slot 18 (`0x1000d59a`, *"SuperAI
   notified"*), with the unit's logical id;
2. to the game's callback number 5, `+0xa60` (`0x1000d5c7`, *"GamePlay
   notified"*), which `iron3d.dll` files on every unit's and building's record
   (`0x1007e730`, [27-ownership](../../27-ownership/evidence.md#teleport-out-0x4000)).

**Neither does anything with a 6.**

- **The SuperAI.** Slot 18 (`ai.dll:0x100020a0`) hands the event to the
  dispatcher `0x10005d70`, whose first act is to write the id into
  `dCurrentSender` (`0x10005d7c`), before it tests whether a handler runs
  (`+0x78`) — whatever the event. Then a unit's id runs a handler for events 1,
  2, 3 and 8 alone: event 6 is the table's sixth entry (`0x10005e34`), the
  return at `0x10005e2c`. A building's id runs one for 3 and 7 alone
  (`0x10005da6`–`0x10005dae`).
- **The callback** reads the record's first word and acts on 2, *mine found*
  ([31-packages](../../31-packages/evidence/orders.md#the-minerals-search-tick-by-tick)),
  and `0x104`, *low resources*, alone (`iron3d.dll:0x1007e776`–`0x1007e79e`).

So a unit standing in a route leaves its id in its clan's `dCurrentSender`,
every report, and nothing else. *Measured*, over the 58 scripts: the variable's
**value** is read in `Fort_Captured` alone — 23 calls in 14 scripts — and
the dispatcher runs that handler straight after writing the captured
building's id into it, with no report in between. The control is the same sweep
asking for the variable as an operand of any kind: it finds those 23 and the
three switches of `c2m3e`'s `PBM_BASE_DEFENCE_Start`, which take the
variable's **index**, 21, as a handler, never its value
([15-behaviour](../../15-behaviour/evidence/scripts.md#the-jumps)). Nothing a
script reads sees message 6, and the engine sends none.

#### What takes a dead unit off a route

Status: *read*.

**Its deletion.** A dead unit is deleted its controller's `+92` ms after it
died, through `KillGameObject`
([26-damage](../../26-damage/evidence/wrecks.md#what-a-damaged-node-a-destroyed-part-and-a-dead-unit-draw)),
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
([26-damage](../../26-damage/evidence/wrecks.md#how-a-knocked-off-part-flies)). A building's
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
`c3m3p`'s two enemy walkers ([Function 32](#function-32-is-a-unit-in-a-route)).
The engine keeps a dead unit on the list until its deletion, as read.

### Function 32: is a unit in a route

Status: *read*, and *measured*.

`fn32(route, id)` asks system areal map slot 33 (`0x10022040`) for tactical
areal *route*'s list, and answers 1 when *id* is on it (`ai.dll:0x1000c446`).

- **Arguments.** The first argument is a route and the second a logical id.
- **Neither is a clan number.** Mission 01's script passes 0 to 4 as the first
  against four clans.

*Measured* over the 36 calls in scripts that missions name, with each operand
resolved to its pool constant or the literal its handler last wrote to it:

- **The first argument** is one of that mission's route ids on 36.
- **The second** is the logical id of a unit placed in that mission on 36.
- **Whose id.** 32 name the mission's hero. The four others are:
  - `tut4_pl2`'s own second unit;
  - a neutral transformer in `c3m2p`;
  - two enemy walkers in `c3m3p`.

## Counting robots and buildings

### Function 31: how many robots a clan has

Status: *read*.

- **The count.** `fn31(clan, mask)` takes the SuperAI that clan *clan*
  created (the per-clan table `0x10055398`, filled by the constructor at
  `0x100016ae`). It counts the entries of that SuperAI's unit list (`+0x8c`)
  whose logical id is set — not −1, which is what the clan's takt leaves in an
  entry it has found lost ([below](#what-takes-an-object-off-the-clans-own-takt))
  — and whose type shares a bit with *mask* (`0x1000c2fd`).
- **How units join.** A placed unit joins its clan's list when it is created:
  `iron3d.dll:0x10077511` sends that clan's SuperAI slot 4 event 1 with the
  unit's id.
- **A building is on that list too**, so `CLASS_BUILDING` (`0x80000000`)
  counts a clan's buildings and not its robots. The list `fn31` walks is the
  one function 34 counts by type, the SuperAI's own `+0x8c` (Mission 03,
  [What the scripts ask](missions.md#when-a-building-counts)), and
  slot 4's event 2 files a building on it beside the units, its type word at
  `+8` and its logical id at `+4` (`0x10001880`, `0x100018ba`, `0x10001934`).
  `fn31` reads those two fields and no other (`0x1000c408`, `0x1000c427`), so
  nothing tells a building from a unit but the type.
- **What reads the buildings.** Four missions end a bonus objective on
  `fn31(enemy, CLASS_BUILDING) == 0` — the enemy base captured or destroyed:
  `c1m4p` (C01 Mission 04, *Unstable Equilibrium*), `c2m3p` (C02 Mission 03, *The
  Lost Key*, "the enemy camp"), `c3m1p` (C03 Mission 01, *The Silver Eye*) and
  `c4m2p` (C04 Mission 02, *The Dead City*). `scr_pl_1`
  (Single.01) and `scr_pl_2` (Single.02) pair it with `CLASS_ROBOT`, for an
  objective that wants the enemy gone entirely. A count that leaves the
  buildings out completes the four bonus objectives as the mission starts.
- **An object leaves the count at its clan's next takt** — *read*: the takt
  walks the list and marks lost every entry whose object is gone or no longer
  the clan's, and a capture files the object with its taker at once
  ([below](#what-takes-an-object-off-the-clans-own-takt)).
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

#### What takes an object off: the clan's own takt

Status: *read*.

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
   [23-economy](../../23-economy/evidence/ore.md#the-bot-limit-is-the-clans-mind-count)),
   it leaves its problem (`0x10004010`), and **−1 goes into its id and its type
   word** (`0x10003ffc`–`0x10004003`).

`fn31` and `fn34` pass over an entry whose id is −1 (`0x1000c408`,
`0x10009cd2`), so that is where an object leaves the count. A destroyed
object's owner word reads 65534
([15-behaviour](../../15-behaviour/evidence/scripts.md#65534-is-a-destroyed-objects-owner)),
a deleted unit answers no id, and a captured object's owner word is its
taker's: each is lost at its clan's **first takt after it went**, 7 to 8 s at
most, and is counted until then (*derived*). Every clan's SuperAI is started,
with 1 or 2 (`iron3d.dll:0x100a2750`), so every clan's takt runs and every
list is walked; all 101 clans of the 29 missions carry a script (*measured*).

**The taker counts it at once.** A capture files the object on the new clan's
list as it happens: a building's record does it as slot 4's event 2
(`iron3d.dll:0x10032ffa`, from its owner change `0x10032fd0`), and the hero's
Enter does it for a neutral unit as event 1 (`0x1007204d`), straight after the
record takes the player's clan (`0x10072035`): the site `0x10071cd0` of the table
under [Mission 03](missions.md#mission-03-the-field-base-end-to-end). Slot 4 files nothing an entry of the
clan's still names (`0x100018d5`): a building given back before its old clan's
takt has found it lost is the same entry, counted once; one given back after it
takes a new entry, and event 2 steps function 11's count of its type again
([15-behaviour](../../15-behaviour/evidence/functions.md#function-11s-two-bars)).

**The lost routine has two more callers**, both on an object no id answers: the
let-go (`0x10003e80` at `0x10003ebc`), as a problem lets a unit go, and
`0x10003f20` (`0x10003f54`), which has no direct caller. For the hero's type,
`0x1020000`, it also calls the mission callback with channel 1, kind 2 and the
clan's number (`0x10003fe0`–`0x10003ff3`); `iron3d.dll`'s callback acts on
channels 0 and 2 alone (`0x10060d15`–`0x10060d22`), so that call does nothing.
The game fails a mission on the hero's loss itself
([The hero's loss](#the-heros-loss)).

**A search from the list does not find the store.** Every store to a `+4`
within twelve instructions of an `operator[]` on one of these lists leaves it
out: it is in a method of the record, entered with the record as `this` two calls
below the `operator[]` that found it, and the walk reaches the list as the
brain's `+0x10`, not the SuperAI's `+0x8c` — the trap
[09-method.md](../../09-method.md#searches-that-do-not-discriminate-so-nobody-repeats-them)
calls the wrong coordinates, twice over. That search's control is none for a
record's method either: it finds the task slot `+0x14` set to −1 at
`0x1000511a` and `0x1000e0be`, and not at `0x10004073`, where `0x10004010` sets
it from inside the record. The only write of −1 to an id that it does
find is the record constructor's *object not found* path (`0x10003db9`),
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

### Capturing a neutral warbot, for an engine

Status: *read*.

The capture is [27-ownership](../../27-ownership/evidence.md#a-neutral-unit-is-taken-by-the-hero)'s,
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
   [What takes an object off](#what-takes-an-object-off-the-clans-own-takt)).
5. **If the bot can be boarded**, the hero boards it: its record's `+0x30` is
   4 and its class-1 turret still has life. The view goes to state 1 with that
   bot, and the player drives the bot from then on
   ([39-boarding](../../39-boarding/)).

## Messages

Status: *read*, and *measured*.

`messages.cfg` maps a `message_index` to a text and a voice
([21-briefing](../../21-briefing/evidence.md#messagescfg--the-in-mission-dialogue)).

**The loader** (`iron3d.dll:0x10094e90`) reads four keys from each object:
- `message_index`, `text_resource` and `voice_resource`;
- an optional `info_system` flag (`0x100950dc`). The message history files a
  message that sets it as kind 4 rather than 3 (`0x10095519`), which changes the
  box's header: *from: Information assistant*, not *from: Training assistant*
  ([35-hud](../../35-hud/evidence/cockpit.md#the-message-box)).
- *Measured*: 46 of the 99 messages set `info_system`. They are all 27
  training-campaign lines named `_H` (the help texts, such as Mission 01's
  `T01_H02`…`T01_H08`), and all 19 messages outside the training campaign.
  No briefing line or instructor line (`_I`) of the training missions sets it.

### Playing a message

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
    (`0x1007ff74`, [35-hud](../../35-hud/evidence/cockpit.md#the-message-box)). So
    the line is the box's body and *Press F1 to see it.* its white footer,
    1.5 lines under it.
  - **The header** is the message's own: the record's kind is 3, or 4 with
    `info_system`, on both ways through (`0x10095510`), so *from: Training
    assistant* or *from: Information assistant*, never *from: System*.
  - **The help screen's history** is given no line for it. The record goes on
    the list the box is made from, and the page's line (`0x10068480`) is added
    only while the first-time flag handed in `dl` is set (`0x10095559`,
    `0x1007f314`–`0x1007f31a`).

### The queue of voices

**Voices queue** (`services.dll`, `ISoundServer`, vtable `0x1003a4a4`):

- **Slot 4** (`0x10011ab0`) looks the name up through the resource manager and
  appends the sound to a queue. It starts the sound at once only when the
  queue was empty.
- **Slot 6** (`0x100119e0`) pops the front sound once it has stopped playing,
  and starts the next.
- **Slot 2** (`0x10011bb0`) plays at once, past the queue.
- So two messages asked for in one handler run play one after the other,
  never over each other.

### Which sound a name stands for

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
name in the install resolves differently either way round. The engine asks as the
game does, the sound list alone.

**Where the voice comes from** (*measured*). The name resolves through the
mission's own resource descriptors ([20-resources.md](../../20-resources.md)). All
80 messages of the four training missions resolve to a member of `voices.lib`:
- through `briefing_sounds` exactly when the message is a line the briefing
  flythrough speaks;
- through `tutorial_voices` otherwise.

In Mission 01:
- ids 0–10 (`T01_T01`…`T01_T11`) are the briefing's lines;
- ids 11–21 (`T01_I01`…`T01_I03`, `T01_H02`…`T01_H08`) are the ones its
  script asks for;
- every text resolves through `TextRes.cfg` ([20-resources.md](../../20-resources.md)).

## Objectives and the end of a mission

Status: *read*, and *measured*.

**The list.** `mission.cfg`'s `primary_objectives` object gives the objectives
in file order, with exempt 0 (`iron3d.dll:0x1006a79b`). `bonus_objectives`
appends its own, with exempt 1 (`0x1006a96a`). A script names an objective by
its position in that combined list.
- `openparkan.mission.objectives` reads the list.
- A line like `objective1 = …` starts with "object" and is no object header: a
  reader that takes it for one finds the objectives empty.

### What a script's call does

**A script's call.** On channel 0 of the mission callback (`0x10060ce0`):

- **The three objective kinds** work one word, the objective record's state at
  `+0xc` (0 open, 1 complete, −1 failed, [17-saves](../../17-saves/)), read by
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
- **A script can send `MISSION_COMPLETE` itself**, whatever its objectives stand at.
  Seven do, from `Hero_Teleported`, as the hero reaches a main teleport's way out
  ([27-ownership](../../27-ownership/evidence.md#teleport-out-0x4000)).
- **`MISSION_COMPLETE`** (`0x10060d9f`):
  - voices `VOICE_MISSION_COMPLETE` (`vc_mis_cpl.wav`);
  - records the outcome, setting the game's state word `+8` to 0 and the won
    flag, the parameter block's `+0x157`, to 1.
- **`MISSION_FAILED`** voices `VOICE_MISSION_FAIL` and records the other
  outcome: state word 1, won flag 0.
- What follows either is [After the outcome](#after-the-outcome).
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
    [Mission 04](missions.md#mission-04-teleport-end-to-end)).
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

### The hero's loss

Status: *read*.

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
  ([39-boarding](../../39-boarding/evidence.md#when-the-driven-bot-is-lost)).
- **In a network game,** losing another clan's hero while at most one hero is left
  wins the mission (`0x10075381`; `0x10072cb0` counts `Type` `0x1020000`,
  *derived*).

### A briefing-only mission

Status: *read*, and *measured*.

**A briefing-only mission** (`0x1005ea08`). The briefing plays while the
level's state word `+0x710` (the game's `+0x1c`) is 5. When it ends, or Esc skips it (`0x10070e75`),
the loop reads `mission.cfg`'s `only_briefing` from its `mission` object. If
that is true, the mission is won and exits with code 1 at once.

*Measured*: `only_briefing` is true on `CAMPAIGN.01/Mission.01` (*The Prologue*) and
`CAMPAIGN.05/Mission.02` (*The Epilogue*), false on 25 missions, and absent from `Multi.02` and
`Multi.06`.

## The last six missions, and what wins each

Status: *derived*, and played here.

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
  ([15-behaviour](../../15-behaviour/evidence/functions.md#what-the-consoles-create-bcreate-and-death-do)).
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

## After the outcome

Status: *read*, and *measured*.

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
handler ([When the Mission handler runs](#when-the-mission-handler-runs))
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
  parameter block's modes](#the-parameter-blocks-modes)) lines 3075 and 3076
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
    queries of the display object (`0x100cd048` slots `0x10` and `0x14`): the
    screen's width over 640 and its height over 480
    ([35-hud](../../35-hud/evidence/cockpit.md#how-the-radar-draws)).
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
  (`0x10070e75`); the rest are
  [40-command-mode](../../40-command-mode/evidence.md#input)'s.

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
  of the seven slots there ([17-saves](../../17-saves/evidence.md#loading)).
  It is any save, not the last one.
- **F8**, `CMD_QUICK_LOAD`, is not tested against the state word, so it works on
  the panel as in play: it exits with code 4, and the quick save loads with no
  shell between
  ([14-controls](../../14-controls/evidence.md#quick-save-and-quick-load)).
  It is refused in the training campaign and in a network game; L's handler
  tests only the second.
- **F7**, the quick save, needs the state word 4 and does nothing on the panel.

*Seen*: in the recording of *The Convoy* (`-yNnsqudMzw`) the failed panel stands
from 13:54.5 with its three lines; at 13:55.8 it gives way to *"Exiting..."*
over the whole darkened screen for 10 of the video's 60 frames a second, then to
the loading screen from its empty bar, and play is back at 13:57.1 on the quick
save. No shell screen comes between. That is code 4's path, so the key was
F8 and not the L the panel offers (*inferred*: the key is not on the screen).

What the exit, the executable and the shell do next is
[Back to the menus](#back-to-the-menus). How the hero's loss fails a mission is
under [The hero's loss](#the-heros-loss), and how one that is only a briefing is
won under [A briefing-only mission](#a-briefing-only-mission).

### Who sends the game message 3

Status: *read*.

The game hands `0x1005fa50` to `World3D` as it creates the world
(`0x1005ca5a`), and World3D keeps it at `0x1013b59c`. Message 3 is sent from
that module's network layer, always as `cb(0, 3)` and always latched by a flag
at `0x10795164` so it is sent once:

- when DirectPlay's system queue delivers `DPSYS_SESSIONLOST`, `0x31`
  (`World3D.dll:0x1000986e`, `0x10009892`);
- when a send or receive fails (`World3D.dll:0x100077c2`, `0x10013901`, `0x10013975`).

The same pointer carries message 2, the unit-lost one, with a unit id
(`World3D.dll:0x10008855`, `0x10013aac`). So the state word 2 and its *"Multiplayer session
lost"* panel are the network's, and no single-player path reaches them.

## Back to the menus

### The exit, the executable and the shell

Status: *read*.

**The exit** (`0x10061a30`) writes its code to the block's `+0x14c` and sets the
state word to 3. The loop ends and `Run` returns 2 (`0x1005efae`).

**The executable** (`iron_3d.exe:0x401190`) alternates the two DLL objects it
binds by name (`createShell`, `getIShell`, `createGame`, `getIGame` and their
deletes). The shell runs until the player starts a mission, and the game runs
that mission. Then, by the exit code:

- **2:** the game runs again at once with the same parameters, a restart;
- **4:** the quick load, `CMD_QUICK_LOAD` on F8, and nothing else
  (`iron3d.dll:0x100a52d4`, once the quick slot's file under `/save/` is found;
  [14-controls](../../14-controls/evidence.md#quick-save-and-quick-load)).
  The block is reset to mode 1, with `+0x148` 6, `+0x154` clear and no mission
  path, and the same game object runs again (`0x4012b0`–`0x4012ee`). `+0x148`
  is a save slot's index and 6 is the quick save's; a clear `+0x154` is what
  makes `Run` take the mission from that slot's file and the level load it
  ([17-saves](../../17-saves/evidence.md#loading));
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
  - [22-settings.md](../../22-settings.md#iron_3dini-and-dispatcherini--the-players-not-the-games)
    reads the file.
- **It opens by its start switch** (`0x10008b74`). After a game, case 2
  (`0x10009980`) opens the main menu, screen 10, and then:
  - **code 1 in mode 1 or 4:** a mission path holding `campaign` or `CAMPAIGN`
    goes to the campaign branch (`0x10009c10`), and one holding `single` or
    `SINGLE` to the single-mission branch (`0x10009f40`);
  - **code 3 in mode 1, or with the block's `+0x154` clear:** the load-game
    screen, 21 (`0x10012ce0`, `"load_game"`, `"save/"`), whose chosen row
    writes its index to the block's `+0x148`, clears `+0x154` and starts the
    game ([17-saves](../../17-saves/evidence.md#loading));
  - **any other code:** the main menu stays.

### The two branches, and what leads to the next mission

Status: *read*.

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
([43-shell.md](../../43-shell.md#what-the-engine-does)). `--same-row` has it as above.

### `MISSIONS/dispatcher.ini`, and how the lists are built

Status: *read*, and *measured*.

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
applies ([22-settings.md](../../22-settings.md#iron_3dini-and-dispatcherini--the-players-not-the-games)).
The install holds 6 campaign directories, `CAMPAIGN.00` to `CAMPAIGN.05`, with
4, 4, 4, 4, 2 and 2 missions, numbered `Mission.01` upwards with no gaps,
beside `Single.01`–`02` and `Multi.01`–`06`; all **34** directories the
enumerators walk — 6 campaign groups, their 20 missions, the 6 multiplayer maps
and the 2 single missions — carry a one-line `descr`: *TARA. THE HOME BASE*, *Line of Fire*,
*Two strongholds (2 clans)* and so on. So the shipped tree walks exactly as the
two enumerators expect.

### The parameter block's modes

Status: *read*.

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
  point ([32-builder](../../32-builder/evidence.md#the-model-under-the-cursor)).

### For an engine, on Mission 01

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
