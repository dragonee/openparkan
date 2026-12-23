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
table has a line here** (it has had none since 2026-12-23), set against this file row by row on 2026-12-13
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#not-looked-at-at-all)).

A line stays here until it is researched enough to close. A closed line moves to
[COMPLETED-QUESTIONS.md](COMPLETED-QUESTIONS.md) with its answer, under the same
section, and the record of the rounds that closed lines goes there too; a
remainder a closed line names stays here as a line of its own.

## Sky and rendering

[10-sky](docs/10-sky.md#not-resolved), [02-texm](docs/02-texm.md),
[07-objects](docs/07-objects.md), [06](docs/06-open-questions.md)

Nothing open since 2026-12-23, when the thirty-first round closed the last line
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#sky-and-rendering)).

## Effects and sound

[11-effects](docs/11-effects.md#not-resolved)

- [ ] **What takes the last tenth or so off the red an explosion lays on the grass.** Left 2026-12-23
  when the effect light on the ground closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#c03-mission-02-the-convoy)): over the three flashes
  of training mission 1 at 147.73, 149.83 and 150.77 s, each set off in the engine at its own place
  and size and drawn from the hero's, the engine's red is 1.1 to 1.3 times the recording's through
  the whole window, one number a flash, 0.86, 0.89 and 0.85, bringing the cells of grass to 3 to 5
  levels of up to 132. The light's size, range and falloff are read and are the engine's, nearly all of
  it is the disc and not the vertex light, and neither a row's slip between the frames (0.015) nor the
  blast 5 m farther off (0.02) closes it. Not tried: the disc's own draw against the texture's level,
  and the recording's coding of a bright red
  ([11-effects](docs/11-effects.md#what-a-light-does-to-a-surface--read-and-measured)).

## Motion, ground and controls

[24-motion](docs/24-motion.md#not-established), [13-control](docs/13-control.md#not-established),
[14-controls](docs/14-controls.md), [28-chassis](docs/28-chassis.md#not-established)

- [ ] **What holds a walker's hand-over for a second 0.75 s**, at the corner where Mission 03's
  transport stands. *Narrowed* 2026-12-23 by the thirty-first round
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#the-rounds)): the satellite map is drawn every frame
  and steps a mark 7.8 m at a time, so the recorded stand is timed to 1/30 s: 2.23 s over 8 m at
  (678.4, 861.6), where areals 76, 597 and 67 meet, still for about 1.5 s, as long as two of its
  Wizard's holds. Of 600 of the engine's walks through 597, 54 stand there, each for one hold, the
  longest 1.72 s over the 8 m. Read again and found as the engine has them: the unit's two timers
  (`Behavior.dll:0x10005110`, `0x10005300`), the hand-over, the leg cutter
  (`0x1003a60f`–`0x1003a625`) and the bookings. That it is two holds is *inferred*. The round's other
  2.5 s are no longer a question of their own: every recorded piece lies inside the engine's spread
  over 298 rounds, and the walk with the stand in it takes no longer than the one without
  ([23-economy](docs/23-economy.md#a-transports-round--read-and-seen)).
- [ ] **What stands a target dummy on the ground.** Raised 2026-12-23 while the effect light was
  worked. *Line of Fire* places its three `l_targ` 6.0 m over the ground under them and its two
  `M_targ` 8.5 m, exactly, over grounds of 0.0, 1.5 and 11.7; the small one's model reaches 3.17 m
  below its origin and the big one's 15.13. The engine leaves them where the file puts them, so the
  small ones' poles end 2.83 m up in the air and the big ones stand 6.63 m deep, where the
  recording's small one stands on the grass (training mission 1, 147.4 s; the big ones, shot at about
  128 and 136 s, are not set against it yet). That the engine gives a dummy no body, and the game's contact settles it as any robot's, is *inferred*: both are robots by
  their Type, with a node sphere of 6.13 m and one of 16.74 held to 7.5
  ([24-motion](docs/24-motion.md#holding-the-body-on-the-ground--read-and-measured)). It moves what a
  shot at them hits.

## Turrets, weapons and camera

[29-weapons](docs/29-weapons.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[28-chassis](docs/28-chassis.md#not-established), [25-sensors](docs/25-sensors.md#not-established)

Nothing open since 2026-12-23, when the thirty-first round closed the last line
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)).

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

Nothing open since 2026-12-23, when the thirty-first round closed the last two lines
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#files-and-formats)).

## C03 Mission 02, *The Convoy*

[playthrough-feedback](playthrough-feedback/feedback.md), [14-controls](docs/14-controls.md),
[29-weapons](docs/29-weapons.md), [31-packages](docs/31-packages.md), [26-damage](docs/26-damage.md),
[11-effects](docs/11-effects.md), [32-builder](docs/32-builder.md)

The list made on 2026-10-01 by setting the mission against "Let's Play - Parkan: Iron Strategy, Part
6" (-yNnsqudMzw) and its bonus "Part 6.5" (9SBZOCWv_vE) has nothing open since 2026-12-23, when the
thirty-first round closed its last two lines
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#c03-mission-02-the-convoy)).

## Not looked at at all

- [ ] The network protocol.
