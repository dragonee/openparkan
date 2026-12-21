# Open questions still to research

Compiled on 2026-09-14 against `a5e0188` from every doc's *Not established*,
*Not resolved* and *What is not read here* section, [TODO.md](TODO.md),
[docs/06-open-questions.md](docs/06-open-questions.md) and the unknowns in
[engine/README.md](engine/README.md#stand-ins). Each doc stays the source of
truth; this is the queue.

**[M1]–[M5]** marks a question the engine currently answers with a stand-in,
by milestone. Those come first. Left out: behaviour already read and waiting
only on the engine (the README's *Read since the stand-in was written*), what
nothing in the game's files can answer (its *Settled*), and engineering such as
terrain culling or drawing the sky's textures. **Every row of the README's first
table has a line here** (it has had none since 2026-12-20), set against this file row by row on 2026-12-13
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#not-looked-at-at-all)).

A line stays here until it is researched enough to close. A closed line moves to
[COMPLETED-QUESTIONS.md](COMPLETED-QUESTIONS.md) with its answer, under the same
section, and the record of the rounds that closed lines goes there too; a
remainder a closed line names stays here as a line of its own.

## Sky and rendering

[10-sky](docs/10-sky.md#not-resolved), [02-texm](docs/02-texm.md),
[07-objects](docs/07-objects.md), [06](docs/06-open-questions.md)

- [ ] **What light a dock lights whoever stands on it with**, and where it stands. *Seen*
  2026-12-21 in the original: *The Field Base*'s generator, clan 2's, lights the hero on its indoor
  dock steadily, with no glow drawn, no `f_recharge.wav` and no pulse. That is Part 4's red on the
  Enemy's valley Light Tower, which begins at 14 m/s, seven times the bound of 2 a place counts an
  occupant at (`Behavior.dll:0x10018924`), and over which the buzz scores 0.058 against 0.654 on
  Part 6's own dock, the game's door, steps and radar heard in the same minute. The read gives
  nothing there: the glow is made off and stays at time 0 at rest (`Effect.dll:0x1000f6ab`,
  `0x10005cd1`, `0x10007a30`), the dock's refresh writes nothing to what it counts
  (`Behavior.dll:0x10018310`), no other lamp stands within 18 m, and no light is made outside the
  effects but the sun's two. The engine stands the glow's light, (3, 0.6, 0.6), lit at 10 m at
  every dock, a stand-in. Drawn, it reddens the dashboard's top rail on the dock and leaves the panels
  under it grey, and lights nothing from 6 m, where Part 4's whole shell is red and its rail reddens
  from 8.6 m. Left: the light and its place; how far it reaches; whether it lights the room or units
  only, a warbot as the hero; whether a dock at work keeps it under its sweep; and whether ore places
  and the teleport stand lit too
  ([24-motion](docs/24-motion.md#a-dock-lights-whoever-stands-on-it--seen)).

## Effects and sound

[11-effects](docs/11-effects.md#not-resolved)

- [ ] **Whether a burst's particle faces the eye as a stream's does.** Raised 2026-12-20 when a
  stream's was read to face the eye in its own matrix, stretched by its size, and C03 M01's crater
  glow came out as wide as Part 5's ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#effects-and-sound)):
  537 of the 696 mode-0 bursts, in 283 effects, can draw x and y apart, at an end or by their jitter,
  and on a frame not built from three control points the engine still draws such a burst's particle
  as a streak along its frame's first axis. The burst's own draw is not read
  ([11-effects](docs/11-effects.md#not-resolved)).
- [ ] **What a round a blast destroys in the air plays.** Raised 2026-12-20 when the stars about a
  shot closed ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#c03-mission-02-the-convoy)): a round the
  bubble stops writes its contact record over the static (0, −2, −1, −1, −1) the initialiser sets
  (`Control.dll:0x1000d8c0`), and a record without a face plays the `.exp`'s slot 11, the shield's
  stars (`0x1001150b`). The engine plays slot 0 for a round blown in the air (`Event::Blown`); whether
  the game's is left holding that static is not traced
  ([11-effects](docs/11-effects.md#not-resolved)).

## Motion, ground and controls

[24-motion](docs/24-motion.md#not-established), [13-control](docs/13-control.md#not-established),
[14-controls](docs/14-controls.md), [28-chassis](docs/28-chassis.md#not-established)

- [ ] **What holds Mission 03's transport 26 m short of the storage's exit for 2.0 s, and the round's
  other 2.6 s.** The map read ten frames a second has the third crossing stand from 387.6 to 389.6 s
  at (681.9, 867.6), on a whole areal, 597, beside the storage's broken 67, nothing within 50 m
  (narrowed twice 2026-12-18 and once 2026-12-20, [COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)).
  *Narrowed* 2026-12-20 by the thirtieth round, **the mechanism found**: areal 597 is an 11.7 m sliver
  beside the corner where 76, 597 and 67 meet, (678.4, 861.6), and a way through it crosses two edges
  there and queues four points 0.7 to 3.2 m apart, each due at least 0.2 s after the last
  (`Behavior.dll:0x1003b12b`–`0x1003b13a`); the body reaches the last early, its trajectory grown only
  on the walker's takt, and stands until the next. In the engine, of 400 first walks to the storage 43
  go through 597 and 3 stand dead still at that corner, 0.73 to 0.98 s, 20.0 to 21.9 m from the exit,
  1.5 s on one pixel of the map at the longest of its ten redraw phases against the recording's 2.0;
  the round is 88.4 s, 87.5–90.2 over four draws, against 91.0. A clan mate's booking cannot add to
  it, the storage's hall way being three pieces and no other mark in the recording making for exit 0
  (300–395 s). What is left: the stand's last half second, how often the game's own `rand()` takes 597
  (one recorded crossing in three stood, 3 of 400 engine first walks), and the round's other 2.6 s
  ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)).

## Turrets, weapons and camera

[29-weapons](docs/29-weapons.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[28-chassis](docs/28-chassis.md#not-established), [25-sensors](docs/25-sensors.md#not-established)

- [ ] **Whether C02 M04's valley Light Tower repaired after 1295.4 s**, when Part 4's target panel
  puts it under 90 %. Raised 2026-12-20 when the hero's death on its pod closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)): its hull stood near
  half its life, so its repair would have gone to the hull first, and the turret missing from the
  panel no longer shows that it did not, as the twenty-fourth and twenty-sixth rounds took it to. A stage that falls as
  a node is repaired kills what hangs at it as a rising one does
  ([26-damage](docs/26-damage.md#not-established)).

## AI, scripts, packages and economy

[15-behaviour](docs/15-behaviour.md#what-is-not-read-here), [31-packages](docs/31-packages.md#not-established),
[23-economy](docs/23-economy.md#not-established), [32-builder](docs/32-builder.md#not-established)

Nothing open since 2026-12-20, when the twenty-ninth round closed the last two lines
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#ai-scripts-packages-and-economy)).

## Mission progression

[34-progression](docs/34-progression.md#not-established)

Nothing open since 2026-12-18, when the twenty-seventh round closed the last two lines
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#mission-progression)).

## Files and formats

[17-saves](docs/17-saves.md#not-established), [16-research](docs/16-research.md#what-is-not-read-here),
[19-descriptions](docs/19-descriptions.md#what-is-not-read-here), [18-vocabulary](docs/18-vocabulary.md),
[21-briefing](docs/21-briefing.md#not-established), [06](docs/06-open-questions.md), [22-settings](docs/22-settings.md),
[12-rsli](docs/12-rsli.md#not-resolved)

- [ ] **What reads an order packet's `+8`.** Left 2026-12-20 when the fields of a save's chunks were
  named ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#files-and-formats)): both packet constructors set
  it to 0 (`iron3d.dll:0x1007d00a`, `ai.dll:0x1000433e`), every giver leaves it so, function 15
  included, and it is 0 on all 41 saved orders; the task factory hands it to every task's slot 5,
  which keeps it at the task's `+0x28` (`Behavior.dll:0x1003445d`, `0x10001630`), and none of the 195
  methods of the 21 task tables reads that, where the same search finds the limit's `+0x2c` read by
  slot 9, *the control* ([17-saves](docs/17-saves.md#not-established)).
- [ ] **How C01 M02's briefing leaves its stop 5.** Raised 2026-12-20 when the lamp under the mirror
  closed: in Part 1 at 368.4–376.4 s the eye, fitted in 170 frames to the bridge's four green sign
  lights to 0.2–1.5 px, holds z 140.3 to 141.8 and reaches (692.9, 244.4, ~140.5) by about 375.1 s,
  where the engine's, starting its 10.529 s spline with edge 4's arriving velocity scaled as the read's
  "*T V*₁ at its end" gives, (−331.0, −264.6, 333.0), climbs to z 186.9 on the way to the same end. A
  Hermite with a zero end tangent fits the recorded eyes to 1.33 m with a start tangent of (55.1,
  −85.9, 25.5), near edge 4's own chord, where the engine's is 35.7 m off; what `0x10030a10` hands the
  edge into stop 5 and what velocity `0x100308a0` carries forward are not re-read
  ([21-briefing](docs/21-briefing.md#not-established)).
## C03 Mission 02, *The Convoy*

[playthrough-feedback](playthrough-feedback/feedback.md), [14-controls](docs/14-controls.md),
[29-weapons](docs/29-weapons.md), [31-packages](docs/31-packages.md), [26-damage](docs/26-damage.md),
[11-effects](docs/11-effects.md), [32-builder](docs/32-builder.md)

What was left on 2026-10-01 of the list made by setting the mission against "Let's Play - Parkan:
Iron Strategy, Part 6" (-yNnsqudMzw) and its bonus "Part 6.5" (9SBZOCWv_vE). Lines of that list
already queued in their own areas: Enemy 1's builds, narrowed 2026-10-10 to the `AI_*` designs
the recorded game seems to lack, and function 41 (*AI, scripts, packages and economy*); a save's own bytes (*Mission 03*); C03 M01's lava, the lit colour's remainders with the
Outpost's lavender face, and a captured building's emblem (*Sky and rendering*); the Large
Factory's masts (*Effects and sound*).

**Seen in the recordings and not yet set against the engine**

- [ ] **The effect light on the ground**, an explosion's own light on the grass from the place it was
  seen. *Narrowed twice* 2026-12-20 by the thirtieth round, **the earlier rounds' sighting
  overturned**: there is no pool at Part 6's 11:14, the orange there being the player's *SFC-2*'s own
  red laser bolt, 80 px wide at the cockpit and 21 px where it meets the ground, nothing about its end.
  The light alone is in training mission 1 at 147.73, 149.83 and 150.77 s, the island's grass lit for
  17 or 18 frames at 30 a second, within a frame of the 0.6 s window `aim_exp_S` and `aim_exp_L` share,
  `Exp_anl_06.wav`, which only those two play, heard at 149.97 s. From the radar's place, (955, 443)
  by the one mark it holds, good to about 20 m along its line, the engine's `aim_exp_L` falls over the
  window as the recording's does but lays 1.1 to 2.5 times its red at the peak. Both reads that could
  have moved it leave the engine as it is: a knocked-off part's blast takes its sphere times the
  `.exp`'s radius as its scale, the light's range included (`Control.dll:0x10011744`–`0x1001175f`,
  `0x1001186d`–`0x10011897`), and the landscape's vertex light is the engine's term for term
  (`Ngi32.dll:0x100164f0`). What is left is which object blew up and how far out: at an `M_targ`
  part's 6.4–7.6 m sphere the light would lay its red on the whole island alike, where the recording's
  is +6 at its far left and +41 over all
  ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).
- [ ] **The red under Part 6's *MWW-24* at 48:23–48:28**: at each 250 ms stroke of its cannon the
  near ground goes red, rising from +18 to +146 over 15 frames and cut off in one, the tracer leaving
  8 frames in and the shots 1.15 s apart, the gun's 250 + 900 ms; the ground's texture keeps its
  contrast, 7.3 to 8.6, while its brightness runs 38 to 191, so the red is added on top. Raised
  2026-12-20: the read and the engine give that muzzle flash a light fading over the stroke from
  (2.94, 1.96, 0.05) over 2.21 m to (0.58, 0.36, 0.01) over 0.73 m, from `o_gun_ma_01.cpt`'s 0.15 m
  axes; the *MWW-24* is no shipped design, and the map covers its weapons list in every frame sampled,
  so its flash is not rendered from its seat. One candidate is `NE_Gun01`'s flame seen from behind
  ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).

## Not looked at at all

- [ ] The network protocol.
