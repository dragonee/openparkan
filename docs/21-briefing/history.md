# History

## Closed on this page

- **Q:** What `flyaround` orbits

  **A:** **the waypoint's target**, level, once per
  `RotateTime` (*read*; 11 of 11 dwell one revolution).

- **Q:** Which end of an edge `EdgeTime` belongs to

  **A:** **the end it leaves**
  (*read*; every fade to black lasts it).

- **Q:** What `RotateTime` rotates

  **A:** the `flyaround` orbit, and nothing else.

- **Q:** Whether `NoisePercent` is static or interference

  **A:** **neither: this build
  never reads it** after loading. What a value was meant to do cannot be
  learned from this binary.

- **Q:** What `LoopIndex` other than −1 would do

  **A:** send the camera to that
  waypoint after this one, instead of the next; an index at or before the
  current one loops the flythrough (*read*; no shipped briefing sets one).

- **Q:** Who asks for a message by `message_index`

  **A:** the clan script, through
  the SuperAI's game callback with `MESSAGE_INFO`, and the game itself for 22
  and 100.

- **Q:** **What game mode 4 is.**

  **A:** **closed**: a mission of **campaign 0**, the
  training campaign. The word is the shell's parameter block's first, and the
  campaign screen computes it from the chosen campaign's index — 4 for index 0,
  1 for any other — in five instructions at `0x1000386e`–`0x1000387c`
  ([The launch mode](evidence.md#the-launch-mode-and-what-mode-4-is)).
  The guess this line used to record was right, and the same reading names the
  other four modes: 0 the shell idle, 1 a single mission, 2 multiplayer, 3 the
  attract-mode demo. The one thing the enumeration does not settle is whether
  any writer sets the word from outside the shell; none was found in
  `iron3d.dll`. Message 100 is still asked when the unit the player takes
  over is a flyer (`0x10075f70`), and a recording of Mission 02 played from the
  campaign shows it as the hero boards its warbot
  ([34-progression](../34-progression/evidence/missions.md#seen-in-a-recording)).

- **Q:** How a briefing is skipped

  **A:** Esc sets the player's finished byte and
  the next frame ends it as if the path had run out
  ([How the briefing is shown](evidence.md#when-it-runs)).

  **Q:** **What `WaitForClick`
  was for**

  **A:** **the same answer as `NoisePercent`'s**: this build loads it
  and never reads it, so what a value was meant to do cannot be learned from
  this binary. The control is that the loader's own use of the name is
  findable: `WaitForClick` occurs in exactly one of the install's 22 binaries,
  `iron3d.dll` at `0x101037a8`, and its only references are four inside the
  waypoint loader `0x1002d140` — `0x1002d7c9` and `0x1002e37e`–`0x1002e38f` —
  which parse it exactly as `WaitForTime` at `0x101037b8` is parsed from the
  same function, and `WaitForTime`'s slot *is* read by the dwell.

- **Q:** The spline's own curve

  **A:** **a cubic Hermite over `EdgeTime`**, the
  look-at's with zero end tangents
  ([Every frame of the path](evidence.md#every-frame-of-the-path-exactly)).

- **Q:** **Which keys do anything in state 5** besides Esc

  **A:** **read** 2026-12-18: none
  that the install lets act. Pause is taken and dropped, the hero's table and the
  commands' bindings get nothing in state 5, and the rest of the game's own keys ask a
  view state, a mode or `DEBUG_KEYS_ON` that a briefing does not have
  ([When it runs](evidence.md#when-it-runs)).

  **Q:** What a mouse button does there is not read.

  **A:** **Read** 2026-12-18: nothing. The left press goes to the interface's handler, which swallows
  it while the objectives screen is up, as it is throughout every briefing; the right press finds
  no band, pick mode, selection or open map to act on; the rest answer 0
  ([When it runs](evidence.md#when-it-runs)).


  **Q:** And whether the timer the
  player reads (`ITimer` slot 2) stops when the game is paused

  **A:** **read**
  2026-12-13: it does, running on the game queue's clock
  ([35-hud](../35-hud/README.md#what-isnt-known)).

- **Q:** **Whether the ambient variations play** during the briefing.

  **A:** Answered:
  they do. The timer at `0x1005eb44` plays `mission.cfg`'s
  `ambient_music_variation` names, gathered in the mission's set-up
  (`0x1005f650`, called from `0x1005e091`) before the briefing starts, one
  every 10 + `rand()` % 10 s from the first frame on
  ([34-progression](../34-progression/evidence/sound.md#ambient-sound)).
  The only gates above it in the frame are the pause byte `+0xe8` and the state
  word at 3 (`0x1005ea7f`, `0x1005ea8d`), neither of which a briefing sets. The
  recording does not contradict it: its near-silent stretch is 5 s long and the
  variations are 10 to 19 s apart, so one need not fall in it.

- **Q:** **How C01 M02's stop 5 leaves its place.**

  **A:** **read** 2026-12-23: along the way it
  came to it. Both terms `0x10030a10` takes for the edge after a stop are that stop's camera
  less itself, 0, so edge 4 arrives at its own 34.0 m over the two edges' 14.588 s, 2.33 m/s,
  and `0x100308a0` hands that on untouched. Times 4.059 s at the edge's end and 10.529 s in the
  next, as the read had it, that starts edge 5 with (55.7, −80.6, 17.5), where the fit to the
  recorded eyes asked for (55.1, −85.9, 25.5). The multiplying twice was right; the stop after
  was misread. 40 of the 89 shipped splines move, in 14 missions
  ([Against the recording](evidence.md#against-the-recording), "Where a spline goes").

Everything above is re-derived by `uv run openparkan verify`.

## Closed from the queue

### Mission progression

- **Q:** The ambient variations' schedule

  **A:** closed 2026-09-18: **one every 10 to 19 seconds, from
  the first frame.** Each frame the game asks `services.dll`'s `ITimer` for the seconds since its
  stamp and, once that exceeds the wait, restamps, draws a new wait of **10 + `rand()` % 10**
  seconds and plays one variation (`iron3d.dll:0x1005eb49`); both stamp and wait start at 0, so the
  first frame plays one. Only the pause byte and state word 3 gate it, so the variations play during
  a briefing too, which closes [21-briefing](README.md)'s line with it. The list is the
  `DEFAULT_` one when the mission gathered no `DAY_`/`NIGHT_` name, else picked by a day/night flag,
  and the index is drawn by the same pair of 16-bit words as the motion jitter, redrawn while it
  equals the last — so **a variation never repeats immediately**. *Measured* over all 29
  `mission.cfg`: every one names a type-5 theme with exactly one `THEME` and a type-4 variation
  list; **171 variation lines binding 170 names**, 2 to 13 each; 17 use `DAY_`/`NIGHT_` and 12
  `DEFAULT_`, none both; three themes serve all 29. The odd line is **`Single.02`, which writes
  `DAY_VARIATION1` twice** — `atm_bees.wav` then `atm_bird2.wav` — and the loader's
  `std::map::operator[]` keeps the later, so `atm_bees` is built and dropped and never plays in that
  mission; it is the only repeated key in the 29. Implemented and tested
  ([34-progression](../34-progression/), [20-resources](../20-resources.md)).

- **Q:** [M10] Which keys do anything while a briefing plays, state 5, besides Esc

  **A:** closed
  2026-12-18, read, **the engine right**, what a mouse button does queued. No key reaches the hero's
  table: `UpdateManualEventsList` is called only in view states 1, 3 and 6, and not under the pause byte
  (`iron3d.dll:0x100a0e42`–`0x100a0e6a`, the import's one caller), and the bindings' lookup returns at
  once in state 5 (`0x10071c21`). The game's key-down listener (`0x10070db0`) ends the briefing on Esc
  (`0x10070e75`) and takes Pause and drops it (`0x1007109b`); its digits act only in view states 1 and 3,
  and Scroll Lock only with `DEBUG_KEYS_ON`, which the install does not set. The character and Alt
  handlers want a lost mission, a command view or `DEBUG_KEYS_ON`, and the other five listeners act only
  while they are up. *Coordinator re-read*: the state word against 5 at `0x10071c21`
  ([21-briefing](evidence.md#when-it-runs)).

- **Q:** [M10] What a mouse button does while a briefing plays, state 5

  **A:** closed 2026-12-18,
  read, **nothing, and the engine right**. The left press goes to the interface's handler
  (`iron3d.dll:0x1008d690`), which swallows it while the objectives screen is up (`+0x592`,
  `0x1008d6ef`), and it is up through every briefing, opened at `0x1005e117` before the level loads at
  `0x1005e194`; the right press goes to the right button's handler (`0x1008fb00`), which finds no
  band, pick mode, selection or open map to act on; the right release and the wheel answer 0. The
  STAND-IN in `main.rs` and the M10 row go ([21-briefing](README.md#what-isnt-known)).

### Files and formats

- **Q:** Briefings: what game mode 4 is, how a briefing is skipped (`WaitForClick`), and the spline's
  curve.

  **A:** closed 2026-09-20, **and it overturns a premise of [21-briefing](README.md)**.
  The queue had conflated two things: the 8 × 8 table at `0x10104b18` is the interface's *view* mode
  stack, while **game mode is the first word of the shell's parameter block**, split into
  `+0xe4`/`+0xe5`/`+0xe6` at `0x1005c748`–`0x1005c766`. Its five modes are 0 no game, 1 a single
  mission, 2 multiplayer, 3 the attract-mode demo, and **4 a mission of campaign 0** — computed from
  the chosen campaign's index in five branchless instructions at `0x1000386e`–`0x1000387c` (`neg` ·
  `sbb` · `and 0xfffffffd` · `add 4`), giving **4 for index 0 and 1 otherwise**; *re-read by the
  coordinator* off a continuous decode from the handler's entry. Campaign 0 is `CAMPAIGN.00`, *Tara.
  The Home Base* — **the training campaign**. *Measured* from the other side: the two messages the game
  asks for itself in mode 4 (22, 100) are each defined in exactly one of the install's 16
  `messages.cfg`, both in `CAMPAIGN.00`. **The premise corrected**: the byte the briefing tests before
  running at all (`0x100a29e5`) is **mode 3, the demo — not a saved game being loaded**, which the doc
  said; with it set the set-up overwrites the mission directory with `missions\autodemo.00\`, so the
  demo plays with no briefing. **`WaitForClick`** closes as a negative with its control: the name
  occurs in exactly one of the 22 binaries and its only four references are inside the waypoint loader,
  which parses it *identically* to `WaitForTime` from the same function — and `WaitForTime`'s slot **is**
  read by the dwell, so this build loads the value and never reads it. The spline was already closed
  and is confirmed: a **cubic Hermite** over `EdgeTime` ([21-briefing](README.md)).

- **Q:** **How C01 M02's briefing leaves its stop 5**

  **A:** closed 2026-12-23, read and measured, **the
  engine wrong and fixed, a misreading of ours**: the second term of a spline's end tangent
  (`iron3d.dll:0x10030a10`) was taken to reach the stop after, and is the destination's own camera less
  the spline's end (`0x10030acb`, `0x10030c6f`), which are one point, so it is 0. A `continuous` stop left
  by a spline is arrived at along the edge into it, at that edge's length over both edges' times, and one
  left by a `linear` edge at rest. Edge 5 then starts at (55.7, −80.6, 17.5) where the fit to Part 1 gave
  (55.1, −85.9, 25.5), and its eye is 2.66 m rms from the 138 recorded where it was 65.0. Of the 89
  splines 40 move, by 1.6 to 83.6 m, in 14 missions. C02 M04's stop 12 in Part 4 agrees to 0–1 px where it
  was 1 to 7 off; *the control*, an edge the correction leaves alone, correlates the same either way. The
  other 12 missions' are not set against their recordings
  (`c01_m02s_briefing_leaves_its_stop_5_along_the_way_it_came_as_the_recordings_eye_does`)
  ([21-briefing](evidence.md#against-the-recording)).
  *Coordinator re-read*: both functions, and the stop's index they share.

## Readings since corrected

- **Was:** the time and the way of an edge belong to the waypoint it leads into.

  **Now:** 2026-09-13: they belong to the waypoint it leaves
  ([How the player runs it](evidence.md#how-the-player-runs-it)).

- **Was:** a briefing pauses every object in the world but the hero.

  **Now:** 2026-12-13: it pauses the units and no building, so a building's places, radar and guns go on
  under it ([The world meanwhile](evidence.md#the-world-meanwhile)).

- **Was:** in openparkan, C04 M01's hero was cut open by the briefing camera's near distance of 3 from
  26.0 s.

  **Now:** 2026-12-23: the 3 clips nothing, because each pass that draws the world puts its own near
  distance, 0.5, over the camera's ([The camera](evidence.md#the-camera)).

- **Was:** openparkan drew the plume of the tree `s_tree_43` along the lower edge of the picture, from 16 to
  19.7 s.

  **Now:** 2026-12-23: the camera takes in only the strip between the bars, and what stands under it is
  not seen, so the plume is not drawn ([The screen](evidence.md#the-screen)).

- **Was:** the flame seen in C03 M03's briefing needs the game to pass every 4 ms or less.

  **Now:** 2026-12-27: it stands as the recording has it with one pass a refresh of the display, and in
  no other way that was tried ([The game's own clock](evidence.md#the-games-own-clock)).

- **Was:** no `THEME` plays until the briefing ends, as the recording is near silent just before.

  **Now:** 2026-12-30: that near silence is the theme, which has played since the load
  ([The world meanwhile](evidence.md#the-world-meanwhile)).

- **Was:** whether a voice still speaking stops as the briefing ends is not known.

  **Now:** 2026-12-30: it does. The briefing's end stops every plain sound ([The end](evidence.md#the-end)).
