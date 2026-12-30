# History

## Closed on this page

- **Q:** The clock unit of the behaviour takt that times the route reports.

  **A:** Answered: game milliseconds, read off `Terrain.dll`'s handler for the same
  message 1, which spends its parameter against `GetTimeDiffInSec() * 1000`
  ([Who stands in a route](evidence/objectives.md#who-stands-in-a-route)). Its `rand8` is the
  low byte of `Behavior.dll`'s own never-seeded `rand()`, and a unit's first
  takt runs at once.

- **Q:** How a destroyed or captured unit leaves function 31's list.

  **A:** Answered, at
  the second reading: at its clan's next takt, whose first walk
  (`ai.dll:0x10005910`) looks every entry up by its id and writes −1 into the id
  and the type of one whose object is gone or whose owner word is no longer the
  clan's (`0x10003e40`, `0x10003ffc`–`0x10004003`); functions 31 and 34 pass
  over a −1. A capture files the object with its taker at once. The list is
  never shortened. The first answer here, *it does not*, came from a search
  that could not see a store made through the record's own `this`, and would
  have left six missions' objectives unreachable; the recordings of C03 M02 show
  both counts fall
  ([What takes an object off](evidence/objectives.md#what-takes-an-object-off-the-clans-own-takt)).

- **Q:** Function 15's answer: whether the unit takes the order (1) or refuses it
  (0), and when the order reaches the unit.

  **A:** Answered: the answer is the
  unit's `MBehaviour::AddOrder`, called inside the handler
  (`ai.dll:0x100086d4`–`0x100086f0`), so the order lands, and starts if it
  starts at once, before the script's next node; 5 for no object, 0 for a
  by-name build with no design. 21 of the 236 calls keep the answer and all 21
  test it, in 9 scripts
  ([Mission 03, what the scripts ask](evidence/missions.md#function-15-and-when-its-order-lands)).


  **Q:** Not followed: the float test `AddOrder` makes of a non-building before the
  leave to be ordered (`Behavior.dll:0x10004aef`–`0x10004b15`).

  **A:** **Read**
  2026-12-18: it asks the device manager for id 2, the batteries' capacity, and
  refuses an answer of 0 or less, which only a battery of capacity −1 gives —
  so it refuses every order to a *Tiny Tower*, 28 of the 267 placed robots,
  from the start; animals, which carry the same battery, are let through. No
  function 15 of the shipped scripts names one; function 28's groups can hold
  them ([The float test](evidence/missions.md#addorders-float-test-refuses-a-tiny-tower)).

- **Q:** Where a message's text is drawn and for how long.

  **A:** Answered: in the
  message box at the top, for 20 seconds
  ([35-hud](../35-hud/evidence/cockpit.md#the-message-box)).

- **Q:** What `info_system` changes on screen: it makes a history entry kind 4
  rather than 3.

  **A:** Answered: the box's header, *from: Information assistant*
  rather than *from: Training assistant*
  ([35-hud](../35-hud/evidence/cockpit.md#the-message-box)).

- **Q:** What the game shows after `MISSION_COMPLETE`.

  **A:** A panel in place of the HUD,
  until Esc exits to the menus, which record the win
  ([After the outcome](evidence/objectives.md#after-the-outcome)). Still open:
  -

  **Q:** what the shell's campaign branch (`0x10009c10`) and single-mission branch
    (`0x10009f40`) show, and so what leads to the next mission

  **A:** . Answered:
    neither starts anything -- they name the campaign and mission just played to
    the main menu, and the player picks the next
    ([The two branches](evidence/objectives.md#the-two-branches-and-what-leads-to-the-next-mission));
  -

  **Q:** which parameter modes 3 and 4 are

  **A:** . Answered: 3 is the auto-demo and 4
    the training campaign, `CAMPAIGN.00`
    ([The parameter block's modes](evidence/objectives.md#the-parameter-blocks-modes));
  -

  **Q:** the display's two scale queries that place the panel's text

  **A:** , answered
    in [35-hud](../35-hud/evidence/cockpit.md#how-the-radar-draws): the screen's width over
    640 and its height over 480;
  -

  **Q:** who sends the game message 3 that sets the state word to 2

  **A:** . Answered:
    `World3D.dll`'s network layer, on `DPSYS_SESSIONLOST` or a failed send
    ([Who sends the game message 3](evidence/objectives.md#who-sends-the-game-message-3)).

- **Q:** Whether the hero keeps reporting its route while it sits inside a boarded
  bot.

  **A:** It does, where the bot goes: in a recording of Mission 02 route 4's
  message plays while the hero flies the warbot over the lake
  ([Mission 02](evidence/missions.md#seen-in-a-recording)). How its position reaches the report
  is boarding's (39-boarding.md).

- Mission 02's medusas:

  **Q:** what the attack does with the figures and the circle
  the migrate task gives it

  **A:** answered: the gate merges them into the attack's
  limit, whose start stamps its time; slot 9 ends the attack past that time or
  outside the circle, in three dimensions, and migrate beneath it starts again
  ([31-packages](../31-packages/evidence/reactions.md#a-hit-pulls-a-unit-in)).

  **Q:** Still open:
  how a flyer's migration point, which takes the pasture centre's height, meets
  its flying height; and which difficulty profile a medusa holds, whose
  `Speed_MaximumFactor` decides whether it is asked for less than the 10 m/s its
  moving states allow

  **A:** **read**: the walker gives the point 45 to 95 m over
  the ground, and no unit holds a difficulty profile, so the factor is 1 and the
  medusa is asked for 13 m/s
  ([The medusas](evidence/missions.md#the-medusas)).

  **Q:** Still open: what brings the
  velocity the Wizard writes, a climb past 5.5 m/s, inside a moving state's box;
  as read, a grazing medusa holds its hover.

  **A:** **read** 2026-12-15: the body's
  step holds it to the live top speed, 2 up, so the climb is always inside, and
  the hover's anchor, every 3.83 s, catches a walk whose first leg ramps slowly
  enough; a steep leg to the walker's 45 to 95 m does.

  **Q:** What holds the game's
  medusas low

  **A:** nothing: the recording shows the farther at least 42 m over the
  ground before any fight, and the engine's stand-in that held them low is dropped.

  **Q:** Why
  a medusa off its pasture flies there once a fight is over, and not before

  **A:** neither walk is different: each is a draw on its start against the hover's
  anchors, and both go to the pasture as read
  ([The medusas](evidence/missions.md#the-medusas)). Still open: what the game's
  medusa off its pasture does — no recording on hand shows one.

- **Q:** What the behaviour does with the message 6 it sends itself for each tactical
  areal it is in.

  **A:** **Read** 2026-12-18: it is no message to itself but the
  behaviour's notice, slot 51 (`Behavior.dll:0x1000d580`), to its clan's SuperAI
  and the game's callback 5. The SuperAI's dispatcher writes the unit's id into
  `dCurrentSender` and runs no handler for an event 6 (`ai.dll:0x10005d7c`, the
  table `0x10005e34`); the callback acts on 2 and `0x104` alone. The scripts read
  that variable's value only in `Fort_Captured`, 23 calls in 14 scripts, which
  the dispatcher runs straight after writing it, so nothing a script reads sees
  it ([What message 6 does](evidence/objectives.md#what-message-6-does)).

- **Q:** What takes a dead unit off the route lists function 32 reads, if anything
  does: only its own report moves an id, and it reports no more
  ([Who stands in a route](evidence/objectives.md#who-stands-in-a-route)). It was folded into
  the question of the SuperAI list until that one was read.

  **A:** **Read**
  2026-12-18: its deletion, its controller's `+92` ms after it died.
  `DeleteGameObject`'s `delete` releases the behaviour, whose release hands the
  id to the system areal map's slot 16 (`Behavior.dll:0x100057fd`,
  `ArealMap.dll:0x10020e30`), which reports it through slot 18 with no position:
  out of every list and into none. Until then a script finds the dead unit in
  its route. The control is the report's own removal, which the sweep of the
  tactical areals' `+0x98` finds in slot 18 beside the constructor, the
  destructor and slots 29 to 33
  ([What takes a dead unit off](evidence/objectives.md#what-takes-a-dead-unit-off-a-route)).

- **Q:** How strings 6170 and 6223 are put together for a message heard before.

  **A:** **Read** 2026-12-18: not at all. They are the history record's two texts,
  6170 its lines and 6223, `sprintf`ed with the help key, its box's footer; the
  header is the message's own, and the help screen's history takes no line for
  it ([Messages](evidence/objectives.md#messages)).

- **Q:** The order the resource manager looks a sound's name up in, when two
  descriptors bind it.

  **A:** **Read** 2026-12-18: from the head of its one sound
  list, in load order, `ui/game_resources.cfg` before the mission's
  `mission.cfg`; the first that binds the name answers
  (`services.dll:0x1000a520`). No name in the install is bound twice but three the
  two interface files bind alike, so nothing resolves differently
  ([Messages](evidence/objectives.md#messages)).

- **Q:** The ambient variations' schedule.

  **A:** Answered: one every 10 + `rand()` % 10
  seconds from the first frame on, picked from the part of the day's list by a
  two-word generator that never repeats the last
  ([Ambient sound](evidence/sound.md#ambient-sound)).

  **Q:** And whether a type-5
  descriptor loops its sound

  **A:** : it does, through the flag its binding case hands
  the sound (2, `DSBPLAY_LOOPING`) where type 4 hands 0. Still open there:

  **Q:** which
  flag of the level's `+0xae4` object the day/night branch reads (its interface 3,
  slot 6, `0x1008e7f7`–`0x1008e81a`)

  **A:** **read** 2026-12-18: the atmosphere's
  night, no `SUN` body up or the main light's colour not over 1.1, the lamps'
  own test (`Terrain.dll:0x10070710`); against the engine's *no body up* it is
  night on 10,921 more of 107,640 seconds over the 17 skies, 6,023 of them
  moonlit ([Ambient sound](evidence/sound.md#ambient-sound)) — and what type
  7's `0x200` is for.

  **Q:** Where the picker's two words start

  **A:** **read**: the
  processor's clock.

- **Q:** A failure on the hero's death.

  **A:** The game fails the mission itself when the
  player's clan's hero is lost (`iron3d.dll:0x10075619`,
  [After the outcome](evidence/objectives.md#after-the-outcome)), though
  `CLAN_HERO_KILLED` does nothing in this build
  ([21-briefing](../21-briefing/evidence.md#messagescfg--the-in-mission-dialogue)) and
  Mission 01's script never fails.

  **Q:** What a driven bot's loss does
  (`0x10062ff0`) is not followed.

  **A:** It rolls the mode stack back, which puts
  the hero out ([39-boarding](../39-boarding/evidence.md#when-the-driven-bot-is-lost)).

- **Q:** Why `T03_H03` and `T03_H02` never show in Mission 03's recording.

  **A:** **measured**: the hero never stands in routes 4 or 5. The radar's two marks,
  the transport and the builder, put its walk from the lode to the bunker on one
  straight line 8 m north of route 4 and 21 m south of route 5, and nothing but
  the route and the latch gates either message
  ([Mission 03, seen in a recording](evidence/missions.md#seen-in-a-recording-1)).

- **Q:** Why the patrol took about 85 s to reach the base, where a straight flight is
  37–44 s.

  **A:** **measured**: the 37–44 s took the chassis's authored speed. The
  flyers come in at 0.8 of their live top speed along the ground + 15, 12.7 and
  14.2 m/s across it on the satellite map, and meet the defence some 275 m short
  of their place ([31-packages](../31-packages/evidence/reactions.md#seen-in-a-recording)).

- **Q:** Why the engine's L-2f on *Ballen's Crossing* stops about 100 m short on its Route with
  C02 Mission 02's enemy units left in place, and whether the game's would

  **A:** (seen
  2026-12-15 while timing Part 3's Route). **Measured** 2026-12-18: it does not stop, it is
  shot down, 117.5 m short of the route's first point, 14.0 s after the order (45.2 m
  and 17.3 s since the twenty-fifth round's Wizard dt). Clan 1's
  patrol by the route's start empties the shield sectors that face it, and the first homing
  `fm_h_01`, 2,500, of the two `23tower`s that stand 100 m from that point lands on an
  emptied sector and takes the 1,236 left in node 0. A go answers 0 to an engagement and a
  stop and a patrol answer 1, as read, so the game's would be shot down too; no recording
  shows it, the recording's player having fought those units first
  ([Mission 04, seen](evidence/missions.md#the-same-route-past-the-enemy)).

- **Q:** How a turret component on a chassis's own controller poses its nodes against the chassis's
  frames

  **A:** (queued 2026-12-13 from the engine's stand-ins). **Read** 2026-12-18: as any
  controller's channels do. The part load gives each channel not flagged 4 its node's own
  segment (`Control.dll:0x1000903c` → `0x10009950`), and the rest of the body plays its
  state. On the five animals the yaw channel is flagged 4 and poses nothing, and the pitch
  channel tilts a `GP` node with no geometry; the engine poses them so now
  ([The medusas](evidence/missions.md#the-medusas)).

  **Q:** And how an animal's gun aims, its pitch
  channel having no point

  **A:** **narrowed**: with no pitch point the gun has no sight and does
  not converge, and its round leaves along its barrel point's own direction, on the `GP` the
  pitch channel tilts (`0x10028130`, `0x1002a316`–`0x1002a34c`).

  **Q:** Left: what the trace asks of
  that pitch channel (`0x10027826`–`0x10027933`), so the engine still fires an animal's gun
  straight at the traced point.

  **A:** **Read** 2026-12-18, the trace's half by the twenty-sixth round:
  the pitch is asked the target's rise as on any turret;

  **Q:** and what turns an animal's body to its
  target

  **A:** nothing aims it but its walk, whose points an animal takes on its target's own place
  three times in ten, and it shoots only while it walks
  ([What turns an animal's body](evidence/missions.md#what-turns-an-animals-body)). The engine
  fires its rounds along the barrel now.

## Closed from the queue

### Turrets, weapons and camera

- **Q:** [M14] How a turret component on a chassis's own controller poses its nodes against the
  chassis's frames

  **A:** closed 2026-12-18, **read**; how an animal's gun aims stays queued. The part
  load gives every channel not flagged 4, of any controller, its node's own segment
  (`Control.dll:0x1000903c` → `0x10009950`). Six of the 63 `BTLU` records carry a turret on their
  own controller, the five animals and `r_l_06`, which no unit uses; on all five animals the yaw
  channel is flagged 4 with frames −1 and poses nothing, the pitch channel tilts a `GP` node with no
  geometry, and on the spiders the bite channels play the fangs on frames 46–48. The engine played
  the states on every node and posed the gun points through a turret part's chain at rest; it poses
  the rig's own segments now, and a test that fails without it pins the spiders' bite. The
  tushkan's and the spiders' gun points move, and the bird's and the medusa's do not, their `GP`
  hanging straight off node 0 ([34-progression](evidence/missions.md#the-medusas)).

- **Q:** [M14] How an animal's gun aims

  **A:** closed 2026-12-18, read, **the engine wrong and fixed**; what
  turns the animal's body is queued. In `CIS_POINTTRACE` the takt fetches the yaw channel's two points
  and no other (`Control.dll:0x10027545`, `0x1002755a`), and the pitch's angle takes `TurretCenter`
  and the traced point and nothing of the pitch channel but its first value and span
  (`0x10027826`–`0x10027933`), so a pitch channel with no point is asked as any other. **The premise
  was half wrong**: `TurretDirect` stands 0.28, 2.76 and 0.79 m from `TurretCenter` on the tushkan,
  the bird and the medusa, and only the two spiders' points coincide. There every build of
  `g_FastProc`'s normalise leaves nothing as it is (`Ngi32.dll:0x100246b0`, `0x1001bd10`,
  `0x1001fdd0`, `0x1001d7b0`, `0x1001d7f0`), so a spider's yaw is asked a quarter turn of its 1-rad
  span whatever the target, on a channel that poses nothing. The engine asked the three nothing and
  nudged the spiders; it traces all five now, the barrel's rise within a median of 0.5°, 1.7° and 2.6°
  of the hero's on the medusa, the bird and the tushkan over 20 s of attack
  ([34-progression](evidence/missions.md#the-medusas)).

- **Q:** [M14] What turns an animal's body to its target while it fights

  **A:** closed 2026-12-18,
  read, **the engine wrong and fixed**: nothing aims it; its walk alone turns it. An AI unit's hull
  turns only by the Wizard's spin toward its movement curve's heading (`Wizard.dll:0x10003750`,
  `IControl` slot 4), and the Wizard's 21 slots (`0x1000c190`) take no heading or point to look at;
  of the calls at `+0x10` and `+0x48` that may reach an `IControl` in the three modules the AI runs
  in, the Wizard has its one, `ai.dll` none, and `Behavior.dll`'s are ten that are no spin and four
  that drive a network mirror alone (`0x1001fc00`, from `0x1000cad0`). The attack walk
  (`0x10027f80`) takes an animal's target's own place when `rand()`/32767 is under 0.3
  (`0x100281c8`–`0x100281f4`), drawn first, and an animal picks again every 5 to 10 s fighting and 4
  to 8 s nearing (`0x10027091`–`0x100270c0`), other units 8 to 16; the fire control does nothing
  while an animal's walker stands (`0x10024069`). The engine had fired a sightless gun straight at
  the traced point, a stand-in; its rounds leave along the barrel now, and the attack has the straight
  pick and the timers. The 23 armed robots with no sight, of 191 over the 18 campaign missions, are
  all animals; C01 M02's medusa, shot at from 60 m, spits 8 times in 30 s, each within 0.01° of its
  barrel and a median 97° off the hero across the ground (1° to 130°), where the new install test
  failed first at 135° off the barrel. The M14 row goes. One caller was not followed, `iron3d.dll`'s
  game-message callback, and is queued
  ([34-progression](evidence/missions.md#what-turns-an-animals-body)).
  *Coordinator re-read*: the `0x20000000` test and the compare with 0.3 at `0x100281c8`–`0x100281f4`.

- **Q:** Whether `iron3d.dll`'s game-message callback (`0x1005fa50`) turns an animal's body

  **A:** closed 2026-12-18, **read, negatively, with a control, and the engine right**: it turns no unit.
  The callback, `0x1005fa50`–`0x100608f0`, switches on cases 0 to 14 and calls neither slot 4 nor
  slot 18 of interface `0xa`: its five calls through `+0x48` go to `getNetManager`, three of its calls
  through `+0x10` are a SuperAI's slot 4 (events 2 and 1) and the landscape's `AttachChild`, the 11
  more a slot sweep charged to it lying in `0x100608f0`, the interface pass; and its one `0xa` query
  (`0x100604c4`) sets a parentless unit's matrix through slots 12 and 8, keeping its rotation. The
  same sweep finds the Wizard's spin (`Wizard.dll:0x10003883`), *the control*
  ([34-progression](evidence/missions.md#what-turns-an-animals-body)).

### AI, scripts, packages and economy

- **Q:** Why the engine's L-2f on Ballen's Crossing stops about 100 m short of C02 Mission 02's enemy
  units on its Route

  **A:** closed 2026-12-18, *measured*: **it does not stop; it is shot down**, 117.5 m
  short of the route's first point and 14.0 s after the order (45.2 m and 17.3 s since the
  twenty-fifth round handed the Wizard its machine's step as its dt), its go walking every frame until
  then. Clan 1's three patrol warbots (`bl_m_01`, 749 a shot) empty the shield sectors facing them
  and take 493 of node 0's 1,500, and the two `23tower`s, 100 and 101 m from the route's point with
  a 350 m radar and a homing `fm_h_01` of 2,500, fire at 266 and 278 m; the first missile lands on an
  emptied sector. A dead unit stands where it died until it is deleted, which a trace of positions
  reads as a stop. A go answers 0 to an engagement while a stop or a patrol engages, so by the read
  the game's flyer is shot down too; no recording shows it. The engine was right
  ([34-progression](evidence/missions.md#the-same-route-past-the-enemy)).

### Mission progression

- **Q:** The clock unit that times route reports

  **A:** closed 2026-09-18: **game milliseconds**, so a
  takt comes 1984 to 4916 ms after the last. The takt's argument is the parameter of
  `MBehaviour::SendMsg`'s message 1, which the game itself names `NEW_GAME_TAKT`; `Terrain.dll`
  handles the same message with the same parameter and spends it against
  `CAtmData::GetTimeDiffInSec() × 1000` (`0x10070134`, `0x100701d2`). It is the *game* clock, not
  the wall's — `World3D.dll` exports `PauseGameTime`/`ResumeGameTime`, and `Behavior.dll` imports no
  clock at all. **`rand8` is the low byte of `Behavior.dll`'s own `rand()`** (`0x1004ce3c`, the CRT
  LCG), whose state at `0x10063c1c` is **1** in the shipped file and is written by nothing but the
  generator — no `srand` ever runs, so it is one deterministic stream, whose first draws are 41, 35,
  190 and 132 (recomputed here from the LCG). **The first takt runs at once**: the timer record's
  next-run dword starts at 0 and the scheduler fires on a 0. The engine was wrong on all three;
  fixed and tested ([34-progression](README.md)).

- **Q:** How a destroyed or captured unit leaves function 31's list

  **A:** closed 2026-09-18 as a
  **negative with its control: it never does** — **wrong, corrected 2026-12-05**: nothing erases or
  clears an entry, but the clan's own takt marks a dead or captured object's entry lost and writes
  −1 into its id, which function 31 skips (the entry below). As read on 2026-09-18: `ai.dll` names offset `0x8c` in 135 instructions; of
  the calls that follow one directly, 99 are `operator[]` and 23 the count, and the one insert
  (`0x10002da0`, add-if-absent) has exactly two call sites, slot 4's events 1 and 2. **There is no
  erase and no clear**, and the only write of −1 to a record's id is the constructor's
  object-not-found path, which slot 4 then refuses to insert. The control is that the same sweep
  does find these records' task slot `+0x14` cleared, at four named addresses. A **capture** files
  the object with the *new* clan's SuperAI as event 2 (`iron3d.dll:0x10032fd0`) and tells the old
  clan nothing, so it is counted by both. The engine declines to copy this — it still takes a
  destroyed unit off the count and moves a captured one — under a stand-in that now says plainly
  what the game does and why, since counting every object a clan was ever told about would leave
  several missions' objectives unreachable, which has not been watched in the game
  ([34-progression](README.md)).

- **Q:** What follows `MISSION_COMPLETE`, and what leads to the next mission

  **A:** closed 2026-09-18:
  **nothing auto-advances; the player does.** Both shell branches parse the path of the mission just
  played and stop there — the campaign branch (`0x10009c10`) takes the mission's two digits less one
  and the campaign's as they stand, the single branch (`0x10009f40`) the mission's less one — and
  those are the **list positions of what was just played**. Neither adds one, neither writes the
  parameter block, and each posts shell events to the screen `+0x54` names, which case 2 has just
  set to the main menu. **`dispatcher.ini` is progress, not order**: the order is the directory
  numbering, walked when a list opens (campaigns from 0, missions from 1, each stopping at the first
  index whose `descr` will not open), while the record's `+0x18` is *complete* and `+0x19`
  *available*, and `[COMMON] ALL_AVAILABLE` unlocks everything. *Measured*: the install's file is
  **935 bytes with one `[COMPLETE]`, 21 keys all 1 and no `[COMMON]`**, and six campaigns of
  4/4/4/4/2/2 with no gaps (checked here independently); all 34 directories the enumerators walk
  carry a one-line `descr`. The same read settles the rest of the paragraph: **mode 3 is the
  auto-demo** and **mode 4 the training campaign** (`0x1005c748`–`0x1005c766`), and **game message
  3** is `World3D.dll`'s network layer on `DPSYS_SESSIONLOST` or a failed send. The engine has no
  shell, so its row stays, reworded ([34-progression](README.md)).

- **Q:** A failure on the hero's death

  **A:** **stale**: the game fails the mission itself when the
  player's clan's hero (`Type` `0x1020000`) is lost, driven or not, putting the view on it first
  (`0x100a4e50`) and then failing (`iron3d.dll:0x10075619`), after which the panel reads *"MISSION
  FAILED..."*. `CLAN_HERO_KILLED` does nothing in this build and Mission 01's script never fails,
  which is what had kept the line open. Confirmed by the coordinator 2026-09-18
  ([34-progression](evidence/objectives.md#after-the-outcome)).

- **Q:** What `OBJECTIVE_PROGRESS` does

  **A:** raised and closed 2026-10-01, **read** and **seen**:
  it puts an objective whose state is not 0 back to 0, open, with no string, no voice and no
  completion test (`iron3d.dll:0x10060e44`–`0x10060e5c`). The callback's switch (table
  `0x10061038`) sends kinds 3, 4 and 5 to cases that all work the objective record's `+0xc`
  through `0x1006b440` and `0x1006b450`. Read alongside it: `OBJECTIVE_COMPLETE` completes only an
  objective at state 0, so a failed one stays failed; and `OBJECTIVE_FAILED`, on one not failed
  already, shows string 5041 with no voice and sets −1 (`0x10060f8c`, `0x10060ffd`), where the
  engine had changed no state. *Seen* in "Let's Play - Parkan: Iron Strategy, Part 6"
  (-yNnsqudMzw). C03 M02's generators objective completes at 53:57. Nothing shows as Enemy 2
  retakes its generator, and *"Objective is completed"* shows again when the player takes it back
  (59:17). Its bonus "Part 6.5" (9SBZOCWv_vE) does the same at 24:35 and 32:21. Implemented and
  tested, and the engine README's stand-in row went with it
  ([34-progression](evidence/objectives.md#objectives-and-the-end-of-a-mission)).

- **Q:** [M6] What takes a destroyed or captured object off its clan's SuperAI list

  **A:** closed
  2026-12-05, read, what is left queued, and **the 2026-09-18 answer above was wrong**: the clan's
  own takt takes it off. Slot 3 (`ai.dll:0x10001780`) calls `0x10005910` on the clan's brain at
  `0x1000182d`, before any handler runs; that walk hands each entry whose id is not −1 (`0x1000593f`)
  to `0x10003e40`, which looks the object up by id (the clan's areal map slot 7) and reads its owner
  word (slot 17), and an object gone or now another clan's (`0x10003e64`) makes the entry **lost**
  (`0x10003fc0`): its mind freed (`0x10006530`), its problem left (`0x10004010`), and −1 written into
  both its id and its type (`0x10003ffc`–`0x10004003`). Functions 31 and 34 skip an id of −1
  (`0x1000c408`, `0x10009cd2`). A dead object, reading 65534, leaves its clan's count at that clan's
  first takt after the death, at most 8 s on; a captured one leaves the old clan's at its next takt,
  the taker counting it at once — a building by event 2 (`iron3d.dll:0x10032ffa`), a neutral unit
  the hero's Enter takes by event 1 (`0x1007204d`). The old sweep missed the store because it sits in
  a record method entered with the record as `this`, the walk reaching the list as the brain's
  `+0x10` and not the SuperAI's `+0x8c`, a trap docs/09 now names. The engine dropped an object at
  once; its lists are walked at the head of each clan's takt, and seven install tests that asserted
  the immediate drop now play on to that takt, each first holding the object counted. *Coordinator
  re-read*: the two stores of −1 and the walk's `jmp` into the lost routine
  ([34-progression](evidence/objectives.md#what-takes-an-object-off-the-clans-own-takt)).

- **Q:** [M12] Function 15's answer: whether the unit takes the order (1) or refuses it (0)

  **A:** closed
  2026-12-05, read and measured, what is left queued, the engine wrong in part: **the order lands
  inside the call, and the answer is the unit's `AddOrder`.** The handler calls `MBehaviour::AddOrder`
  (`Behavior.dll:0x10004a90`) at `ai.dll:0x100086d4` and answers 1 for anything but 0
  (`0x100086d7`–`0x100086f0`); it answers 5 where no object answers the id (`0x10008376`), 0 for a
  by-name build that finds no design (`0x10008692`), and 0 at the player-gate before any operand is
  read (`0x1000809c`). `AddOrder` refuses a non-building without its leave to be ordered (`0x800`) or
  failing a float test not followed (`0x10004aef`), and otherwise answers `MakeNewOrder`'s: 0 when a
  start at once fails, 1 when the order is queued. *Measured*: of 236 calls 21 keep the answer and
  all 21 test it, in 9 scripts — 9 builds, 6 captures, 2 builder orders, 4 raid attacks; the 85 calls
  of function 28 keep none; `c1m3e` tests `== 0` and the first raid `!= 0`, so both take 5 for taken.
  The engine answered 1 for any known id; it now answers 0 for an idle factory's build with no free
  mind, a started build holding one until the next takt as function 49 counts minds live
  (`0x1000db7e`), and 0 for a task that will not take its target
  ([34-progression](evidence/missions.md#function-15-and-when-its-order-lands)).

- **Q:** What the behaviour does with the message 6 it sends itself

  **A:** closed 2026-12-18, read and
  measured, **the engine right: no script can see it.** It is no message to itself. It goes through the
  behaviour's notifier (slot 51, `Behavior.dll:0x1000d580`) to the clan's SuperAI (slot 18) and to
  `iron3d.dll`'s callback 5 (`0x1007e730`). The SuperAI's dispatcher writes the unit's id into
  `dCurrentSender` before anything else (`ai.dll:0x10005d7c`) and runs no handler for event 6 (its table
  entry at `0x10005e34`); the callback acts only on 2 and `0x104`. *Measured* over the 58 scripts: the
  variable's value is read only in `Fort_Captured`, 23 calls in 14 scripts, each straight after its own
  write, and `c2m3e`'s three switches in `PBM_BASE_DEFENCE_Start` take its index, not its value. The
  engine sends none and says why, and `openparkan verify` checks the readers
  ([34-progression](evidence/objectives.md#what-message-6-does)).

- **Q:** [M6] What takes a dead unit off the route lists function 32 reads

  **A:** closed 2026-12-18, read,
  **the engine wrong and fixed: its deletion.** `DeleteGameObject` runs the object's delete
  (`World3D.dll:0x1000888e`), whose destructor releases the behaviour (`AniMesh.dll:0x100011de`); the
  release calls the system areal map's slot 16 (`Behavior.dll:0x100057fd`), and slot 16 calls slot 18
  with no position (`ArealMap.dll:0x10020e3c`–`0x10020e42`), which takes the id out of every list and
  adds it to none. Function 32 asks only whether the id is on the list, so a script finds a dead unit in
  its route until it is deleted, its controller's 92 ms after its death. The control: of
  `ArealMap.dll`'s 24 accesses to `+0x98`, those on the system areal map are its constructor, its
  destructor, slots 29 to 33 and slot 18, and the sweep finds the report's own removal (`0x1001fbaa`).
  The engine took a unit off at its destruction and now does at its deletion; that can move C03 M02
  (`c3m2p`'s objective 2 on the neutral transformer in route 0), C03 M03 (`c3m3p`'s latch on the enemy
  walkers) and Mission 04 (`tut4_pl2`)
  ([34-progression](evidence/objectives.md#what-takes-a-dead-unit-off-a-route)).

- **Q:** [M12] What `AddOrder`'s float test refuses, and the engine handing function 15's order over
  after the handler's run where the game hands it inside the call

  **A:** closed 2026-12-18, read and
  measured, **the engine wrong and fixed**, two refusals read and not built. The test asks the unit's
  device manager for value 2, its batteries' capacity, and refuses 0 or less
  (`Behavior.dll:0x10004af8`–`0x10004b15`). Only a battery of capacity −1 gives that, so it refuses
  **every Tiny Tower** from the start, 17 of the 374 robot designs, all on `R_B_06`, and 28 of the 267
  placed robots; animals carry the same battery and are let through first (`0x10004ae8`). *Measured*: of
  the 72 calls to function 15 in the scripts of the seven missions that place one, 54 name a literal id
  and none a Tiny Tower's, and the other 18 are picks by functions 13 and 14 that cannot select one;
  function 28's groups can hold them, in `c1m3e`, `c3m1e`, `c3m4e` and `c4m2e1`, and `openparkan verify`
  now checks both. The engine refuses them at the call, and the progression holds an order that starts
  at once at the head of its unit's list from the call on, so a second build to an idle factory in one
  run is queued and answers 1 without a mind, where the engine answered 0 or took a second mind. Still
  answering 1 where the game answers 0, read and not built: a unit without its leave to be ordered
  (`0x800`), and a factory that refuses the design it draws. *Coordinator re-read*: the ask for value 2
  and the `fcomp` against 0
  ([34-progression](evidence/missions.md#addorders-float-test-refuses-a-tiny-tower)).

- **Q:** [M6] Which flag the ambient variations' day and night lists are picked by

  **A:** closed
  2026-12-18, read and measured, **the engine wrong and fixed.** The level's `+0xae4` is the atmosphere,
  class 7; its interface 3 is the `+0x130` sub-object, whose slot 6 (`Terrain.dll:0x10070710`) answers
  night when no `SUN` body is up, or when the first body's main light colour (`+0x84`) is no longer
  than 1.1, the lamps' own test. *Measured* over the 17 missions with `DAY_` and `NIGHT_` variations,
  each second of one sky cycle: 69,583 of 107,640 s are night as read, against 58,662 by the engine's no
  celestial body up; of the 10,921 between, 6,023 have the moon up and 4,898 a dim sun, and only C01 M01
  never differs. The engine asks the read's test now. *Coordinator re-read*: the colour's length against
  1.1 at `0x10070747` ([34-progression](evidence/sound.md#ambient-sound)).

- **Q:** [M20] How strings 6170 and 6223 are put together for a message heard before

  **A:** closed
  2026-12-18, read, **the engine wrong and fixed: they are not put together.** They are the history
  record's two texts: 6170 is the box's body, and 6223 with the help key filled in (`0x1009541e`) its
  white footer (`0x1007fb24`–`0x1007fb3b`), a box with a footer standing a line taller. The header is
  the message's own, the training or information assistant (`0x10095510`), not the System, and the help
  screen's history gets no line for it (`0x1007f314`). The engine's box has a footer now, and the repeat
  carries its message's sender and is not kept in the history
  ([34-progression](evidence/objectives.md#messages)).

### Mission 02, *The Constructor*

- **Q:** [M12] What holds the game's medusas low when the walker stands their points 30 to 80 m over a
  flyer's, and whether the recording's *"flying high"* from 195 s holds up frame by frame

  **A:** closed
  2026-12-15, *seen*, measured and read: **nothing holds them low, and the engine was wrong**. The
  Mission 02 recording (`VUOXXTEuxeQ`), measured frame by frame at the camera's 1.3 rad (631 pixels a
  radian), has both medusas against the sky 10.9° to 14.2° over the highest ground under them from
  196.0 to 199.0 s, before the hero's first shot (the autocannon at 499 since 100 s, the first laser at
  200.5 s). The target panel reads the farther at 229 m at 203.5 s, the hero having run at it at 50 km/h
  since 193 s, so it stood at least 42 m over the ground under it (32 m even at a 60° field of view);
  at 203.5 s the targeted one is 13.2° over all the sky the HUD leaves in its column, at least 50 m. The
  *"dark dome low over the valley floor"* at 193 to 194.5 s is still there at 224.5 s, after the last
  medusa's panel emptied at 222 s: a tree. The coordinator looked at 197 and 203.5 s. **What lets a
  medusa climb is read**: its hover plans only at an anchor (`Control.dll:0x100051c8`), states 0 and 23
  of a 24-state cycle of 166.7 ms, one every 3.83 s; the planner tests the control's `+0x1c8`
  (`0x100051ef`), the body's `+0x14`, which the body's step holds to the live top speed in place
  (`0x100153cb`, `0x100158e7`–`0x100158f2`), 2 across, 13 forward and 2 up on `a_a_l3.ctl`. So the
  climb always fits a moving box, and the forward speed fits while the first segment ramps from 0.1 to
  10 m/s: a steep leg to the walker's 45 to 95 m ramps slowly and is caught, a level one passes 10 m/s
  2.4 s in. The stand-in that kept an animal's points at the walk's own height, on the player's account,
  is dropped, and with it the animals' exemption from the off-track replan, which tests no Type
  (`Behavior.dll:0x1003c804`–`0x1003c8d5`, `0x1003f41b`–`0x1003f435`; the control, `0x10040f52`, does).
  Mission 02's medusas now stand 25 and 40 m over the ground at 60 s and 31 and 48 at 120 s, pinned by
  an install test that fails on the old tree at 10.4 and 14.3. The heights first went to every animal,
  the height call having no `CanFly` test; the merged tree's suite failed five tests on the walking
  ones, and a walking animal keeps every walker's 15 over the ground, a stand-in, queued. *Corrected
  2026-12-15 by the twenty-first round*: the 15 did not free C02 M03's tushkans, only held them longer
  before they stood, at 252, 953 and 391 s over 25 minutes; the height is not what holds them
  ([34-progression](evidence/missions.md#the-medusas),
  [24-motion](../24-motion/evidence/driving.md#a-flyers-walk-points)).

- **Q:** [M12] Why a medusa off its clan's pasture flies there once a fight is over, and not before

  **A:** closed 2026-12-15 for the engine, *traced*: **neither walk is different; each is a draw**, its start
  inside the ramp window before the hover's next anchor or not. Traced on `aee5268` on C01 M02, the
  first, level walk's anchor at 3.83 s found 10.2 m/s forward and held the hover, 4 m in 45 s; the next
  was caught at 52.8 s at 4.75 m/s and flew; the walk after the fight was found at 74.4 s at 10.3
  forward, −0.7 across and −1.1 up, and held. At `9d6784a` the same probe holds both, its first anchor
  finding an unclamped 14.4 m/s climb, the clamp being read since: nothing in that commit tells the two
  walks apart. As read both go to the pasture (`Behavior.dll:0x1002cba0`), and with the walker's
  heights the medusa flies its 500 m there in about a minute, ending 82 m up. No recording shows a
  fought medusa leave: `GOg6Dy_K-F8`'s is fought at 308 to 314 s, 246 m closing to 219, and dies at
  314.5 s; Part 1's is targeted at 433 to 458 s and never fought. Shown this, **the player chose the
  read** on 2026-12-15: a medusa off its pasture flies there unprovoked, over the 2026-09-22 memory of
  medusas staying in one place, and the engine does so
  ([34-progression](evidence/missions.md#the-medusas)).

### Mission 03, *The Field Base*

- **Q:** Which call sends SuperAI event 2 for a building a builder puts up (the recording counts the mine at 196 s, and it stands at 236 s).

  **A:** closed 2026-09-28: event 2 is sent from four sites in `iron3d.dll` — the capture (`0x10032ffa`, the control the sweep finds), the loader (`0x10033d01`), game message 1's building case (`0x10060418`) and a building record's first step in the frame (`0x100333f6`) — and only `iron3d.dll` reads the clan table `+0x774`, against 12 other modules that do not. A builder's building goes `CreateObjectFromScheme` → `AddObjectToGame`, which sends message 1 (`World3D.dll:0x100082ea`); on a fresh single-player start that case does not file it, and the record's first step does (`0x1005eaa0` → `0x10033020`, behind byte `+0xa4`). So the mine is on its clan's list **the frame after it is made**, 40 s before it stands: made at 194.5–195 s, the objective at 196 s. The engine already counted it from its making ([34-progression](evidence/missions.md#when-a-building-counts)).

- **Q:** Why `T03_H03` and `T03_H02` never show in the recording.

  **A:** closed 2026-09-29: **the hero never stands in route 4 or 5**. The script gates each message only on the route test on id 1 and the enter-from-no-route latch — no objective, flag or earlier message is asked, and a voice asked for behind another is queued, never dropped. The radar's two still marks, the transport and the builder (`tut3_p.dat`'s radar is 250 m), each fix the hero: over 143.5–158.5 s, 41 frames whose two fixes agree within 6 m lie on one line with 1.1 m of scatter, heading 339.5° at 14.1 m/s, which passes 8.2–8.3 m north of route 4's corners and 21.3 m south of route 5's; after 164 s the hero stays at the bunker's pod, the command panel up in every frame sampled from 180 to 420 s. The engine's route reports and latch already matched the read ([34-progression](evidence/missions.md#seen-in-a-recording-1)).

### Mission 04, *Teleport*

- **Q:** Message 16, the helicopter in route 2, has no test.

  **A:** closed 2026-12-13, the engine right: it
  plays once for the helicopter or the hero, and not for the HQ or a second helicopter made in play
  ([34-progression](evidence/missions.md#mission-04-teleport-end-to-end)).

- **Q:** The briefing's route against a recording: a large flyer its AI takes to a place, the Teleport's
  plateau from the air, a bot set down there, and the L-2f with the Large Battle Turret

  **A:** narrowed
  2026-12-15, *seen*, over every recording: **the L-2f with the Large Battle Turret 4L1 flies at its
  panel's figures, as the engine does.** Part 3's `23lfly1` flies 77 level and 85 climbing, its command
  page reading 77 km/h at 18:11; Part 7's neutral `3ffly1n` on Foggy Island, taken by Enter, 42 level at
  altitude 41 over 15:31 to 15:35 and 47 climbing; an install test flies both in the engine at those
  figures. Mission 04's own gunless design is seen only in its designer, 45 / 20 t at 344.5 s. The
  Teleport's plateau from the air is the briefing's own waypoints 15 and 16 (45.5 to 49.5 s) and 19 to 21
  (60.5 to 68.5 s). Not seen anywhere: a large flyer its AI takes to a place, and a bot set down on a
  plateau; the nearest are Part 3's L-2f on Follow closing on the hero at 18.7 m/s, Part 6's SFC-26
  flying 794 m in 51 s, and Part 7 refused a landing by Foggy Island's Main Teleport, *"Risk area!
  Landing impossible."*, at altitude 34. The control: the same sheets catch Mission 02's LFW-2 at 235 to
  245 s and the small flyers of Parts 2, 4 and 6
  ([34-progression](evidence/missions.md#the-briefings-route-piece-by-piece)).

- **Q:** The briefing's route against a recording: a large flyer its AI takes to a place or to the HQ, and a
  bot set down on a plateau

  **A:** closed 2026-12-15, *seen*, as far as the recordings on hand go, **the
  engine right**. **Coverage.** Every recording was swept one at a time:
  - the twelve Let's Play parts at every keyframe, 4,239 samples 5.07 s apart (4.17 s in Part 7);
  - the seven others at 960 × 720 every 2 s, 1,656 samples.

  Each sample's command pages, squad list, message box, and target and own-unit panels were read for a
  flyer's name. The designer's box and Mission 04's factory page fall outside them, and Mission 04's
  LFW-X is named only there and never flown. The controls, Part 6's SFC-26 *moving* (57:50.7–58:00.8)
  and Part 3's LFW-2 from 17:18.7, were both found.
  - **A large flyer under an order to a place.** Large flyers are named in Parts 3, 7 and 10 and in
    Mission 02, and only Part 3's `23lfly1` gets an order to a place: a Route, *moving* from 18:18.
    Tracked at 6 frames a second on the satellite map (map 23's side 1996.1 m, 7.8 m a pixel), it flies
    312 m from (756.3, 1124.3) to (905.7, 1398.8) in 17.1 s, and the middle 172 m in 9.0 s. The
    engine's go takes 17.7 and 8.9 s.
  - **A bot set down on a plateau.** Of the 41 stretches the own panel reads a flyer, 12 end with the
    hero on foot. Ten switch back from a unit driven remotely. Two are the set-downs known before,
    which are the control: Mission 02's island at the lake's surface, and Part 7's low ground by the
    Teleport. None is on raised ground: no recording on hand sets a bot down on a plateau.

  With C02 Mission 02's enemy units left in place, the engine's L-2f stops about 100 m short of them.
  That is not followed, and it is queued under *AI, scripts, packages and economy*; the test hands the
  units to the player, as the recording had fought them already. *Corrected 2026-12-18 by the
  twenty-fourth round*: it does not stop, it is shot down, 117.5 m short of the route's first point
  (45.2 m since the twenty-fifth round's Wizard dt), by a
  `23tower`'s missile landing on a shield sector clan 1's patrol had emptied, as the read would have it
  ([AI, scripts, packages and economy](README.md),
  [34-progression](evidence/missions.md#the-sweep-of-every-recording)).

### C03 Mission 02, *The Convoy*

- **Q:** The second raid's warning in Part 6.5: whether unit 14 was dead or only held

  **A:** closed
  2026-12-20, *seen* and heard: dead, three minutes before its timer. The line under the commander's
  map names what the cursor is on, in red for a hostile clan, and at 19:10.0–19:10.5 and
  19:15.5–19:16.5 it reads ***LWW-3 Warrior [no order]*** over one hostile mark, Enemy 2's third
  unit, its placed Large Wheel and Part 6's second raider; followed every half second on the 4K map it
  comes up the road at 8.4 m/s, under unit 14's live 11.14, crosses the northern bridge at 6.5, stands
  on it until 19:28.0, and is gone at 19:28.5, *Enemy unit destroyed* heard at 19:29.26, as Part 6's
  marks go 0.4 to 1.1 s before their voices, *the control*. The unit that drove with it went on at
  14.0 m/s or more, which unit 14 cannot. `C03M02_I02.wav`, matched against both recordings' sound,
  is said once in Part 6 (0.429) and never in Part 6.5 (0.061 at best), where I01 (0.185) and I03 are
  found; a load cannot have refused unit 14, its rebuilt behaviour taking the leave `0x800` in
  `0xff8` (`Behavior.dll:0x10003c95`) before its first unit takt, and Part 6 loads after I01 and
  still says I02. So function 15 answered 5 and the raid's `== 1` said nothing, as the engine pins
  (`c03_m02s_first_raid_warns_for_a_lost_raider_and_the_second_stays_silent`). The engine, which
  answered 1 for a unit without its leave, now refuses one whose drive is under 0.5 m/s
  (`c03_m02s_second_raider_without_its_drive_is_refused_its_orders_and_the_raid_says_nothing`)
  ([34-progression](evidence/missions.md#unit-14-was-lost-at-the-bridge)).
  *Coordinator re-seen*: the name under the map at 19:16, and the leave at `0x10003c95`.

## Readings since corrected

- **Was:** (2026-12-15) the velocity a medusa's planner tests is held to the live top speed, 2 across, 13
  forward and 2 up, so its climb is always inside a moving state's box. openparkan's medusas of Mission 02,
  placed 10 m over the ground, stood 25 and 40 m over it after 60 s and 31 and 48 after 120 s.

  **Now:** 2026-12-24: the planner tests the velocity as the Wizard asks it, and the step holds it to the top
  speed after. They stand 16 and 15 m over the ground after 60 s, 21 and 23 after 120 s, and 35 and 69 after 200 s
  ([How a medusa flies](evidence/missions.md#how-a-medusa-flies)).

- **Was:** (2026-09-22) on the player's memory that medusas stay in one place, openparkan kept each of an
  animal's walk points at the walk's own height and at least 15 m over the ground, a stand-in. Its level
  legs were what held its medusas in their hovers.

  **Now:** 2026-12-15: the recording shows a medusa at least 42 m up before any fight, and the stand-in is gone
  ([How high the medusas hang](evidence/missions.md#how-high-the-medusas-hang)).

- **Was:** openparkan's medusa spat at the hero whichever way it faced: until 2026-12-24, 9 or 10 times on every
  draw, from 60 m as much as 178° off him. From then until 2026-12-28 its gun kept a wait the game's does not
  have, and over six draws it spat 3 to 9 times from 120 m and 0 to 7 from 60 m, never more than 37° off him.

  **Now:** 2026-12-28: without the wait, and with the timer its fire control picks a target by, it spits 0 to 12
  times from 120 m, 50 in eight draws, a median 13° off the hero
  ([What turns an animal's body](evidence/missions.md#what-turns-an-animals-body)).

- **Was:** (2026-09-28) eight calls in `iron3d.dll` file an object with its clan's SuperAI.

  **Now:** 2026-09-30: ten; the console's `create` and `bcreate` were missing from the table
  ([When a building counts](evidence/missions.md#when-a-building-counts)).

- **Was:** the speed of Mission 04's own flyer in the recording's designer reads 60 or 68 km/h, the 0 and the 8
  differing by a stroke.

  **Now:** 2026-12-15: 68 km/h, the designer's formula giving 67.9
  ([The turret, and the plateau from the air](evidence/missions.md#the-turret-and-the-plateau-from-the-air)).

- **Was:** (2026-12-18) function 15 answers 1 in openparkan for a unit without its leave to be ordered, so a crippled
  second raider on *The Convoy* would still have warned.

  **Now:** 2026-12-20: it refuses one, and the raid says nothing
  ([The second raid on openparkan's engine](evidence/missions.md#the-second-raid-on-openparkans-engine)).

- **Was:** script function 32 took two clan numbers.

  **Now:** 2026-09-14: a route and a unit's logical id, and it answers whether the unit stands in the
  route. Mission 01's script passes 0 to 4 as the first against four clans, so a clan number could not
  even cover the calls
  ([Function 32](evidence/objectives.md#function-32-is-a-unit-in-a-route)).

- **Was:** `openparkan.mission.load_cfg` took a line like `objective1 = …` for an object header,
  because it starts with "object", and every mission's objectives came out empty.

  **Now:** 2026-09-14: it is a property line, and `openparkan.mission.objectives` reads the list
  ([Objectives and the end of a mission](evidence/objectives.md#objectives-and-the-end-of-a-mission)).

- **Q:** Which of a script's handlers run besides the four the SuperAI looks up by name, and when.

  **A:** closed 2026-09-20: `Hero_Teleported`, `Fort_Captured` and the two others beside
  `Mech_GeneratorFound` run at once on an event, by their place after the two handlers the SuperAI
  looked up (`ai.dll:0x100020a0`, `0x10005d70`; read 2026-09-15,
  [27-ownership](../27-ownership/evidence.md#teleport-out-0x4000)); a problem's `_Continue` and
  `_Start` run on the clan's takt, before and after `Problems<n>`
  ([15-behaviour](../15-behaviour/evidence/planner.md#the-planner-when-a-_start-runs-and-when-a-_continue)).

- **Q:** Whether four more calls through a `+0x50` pointer's slot 9 in `iron3d.dll` (`0x10064604`,
  `0x10064629`, `0x10067887`, `0x100a2a6a`) are on a SuperAI, and so run the `Mission` handler too.

  **A:** closed 2026-09-29: no. They are on a unit's manual controller, as the game menu, the help
  screen and a briefing open ([39-boarding](../39-boarding/evidence.md#the-game-menu)).

- **Was:** the engine looked a sound's name up in the mission's descriptors before the game's own.

  **Now:** 2026-12-18: the game's own are asked first, and the engine asks the same way; no shipped name
  resolves differently ([Messages](evidence/objectives.md#messages)).

- **Q:** Whether the `Mission` handler runs while a building's screen or the designer is up.

  **A:** closed 2026-09-21: it does. Neither writes the pause byte, nor the level's state word 5, which
  only the briefing does ([When the Mission handler runs](evidence/objectives.md#when-the-mission-handler-runs),
  [36-factory](../36-factory/evidence.md#the-designer-does-not-pause-the-world)).

- **Was:** a type-5 descriptor did not loop its sound. The reading stopped at the loader's first
  switch, where types 4, 5 and 7 share one case, and called the question a negative.

  **Now:** 2026-09-18: it does. The loader switches on the type a second time for each name it binds,
  and there type 5 hands the sound the looping flag and type 4 does not
  ([What makes a sound loop](evidence/sound.md#what-makes-a-sound-loop)).

- **Was:** a mission's theme is silent until its briefing hands over, though the load has asked for it.

  **Now:** 2026-12-30: it plays from the load on, all through the briefing, and is stopped and started again as the
  briefing ends. The tutorials' is so quiet that the recording's stretch of it was taken for silence
  ([Ambient sound](evidence/sound.md#ambient-sound)).

- **Was:** (2026-12-18) a unit in a stop engages anything hostile within 1,000.

  **Now:** 2026-12-30: it takes up what comes within 500, and may follow it to 1,000 from where it stood
  ([The same Route past the enemy](evidence/missions.md#the-same-route-past-the-enemy)).

- **Was:** in "Part 6.5" the second raid's timer falls in 22:08 to 22:33, or 22:09 to 22:34, 72 takts at 7.3 to
  7.65 s after the first.

  **Now:** 2026-12-30: about 22:18, give or take a quarter of a minute. A takt is 7.5 s on average, and the first
  after a load is at once ([When the second timer falls](evidence/missions.md#when-the-second-timer-falls)).
