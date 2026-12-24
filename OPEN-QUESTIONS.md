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

- [ ] What stands the flame of `tree_light_34` up in one shot of C03 M03's briefing. *Raised 2026-12-23 from
  checking C03 M03 against a recording* ("Let's Play - Parkan: Iron Strategy, Part 7 "Interception, Foggy
  Island"", SClHxo5ydjQ), *narrowed 2026-12-24*. From 21.4 s the burning crater `s_tree_34` at (1239.8,
  1870.8) leaps and sinks behind the ridge, 13.7 px of orange over the crest at 1440 px across where
  openparkan has 5.4, and 3.2 to 7.2 over eight other seeds. **In play the same plant in the same recording
  burns flat, as the read has it**, and so does the same kind of flame in another briefing, `tree_light_45b`
  in C04 M01. About one particle in three with an upright first axis would draw the shot, which is what a
  place flickering in its last bit would give; that is a fit and no mechanism. Ruled out: chance, the depth
  test, the plant's lean, a second set-down (it hangs on the landscape from before the first), a collision's
  push, a rebuild of its matrix, the stream's third channel, another effect or plant, the lights, the level
  of detail and the camera. Not known: what hands this plant a different matrix there, if anything does
  ([11-effects](docs/11-effects.md#not-resolved)).

The two Part 10 raised on 2026-12-24, the hero's breath and the ground a lamp leaves dark, closed the same day
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#effects-and-sound)).

## Motion, ground and controls

[24-motion](docs/24-motion.md#not-established), [13-control](docs/13-control.md#not-established),
[14-controls](docs/14-controls.md), [28-chassis](docs/28-chassis.md#not-established)

- [ ] What frees a flyer beside a pod room's wall. *Raised 2026-12-24 from the monster's line.* Mission 04's
  helicopter in the Research Center at (938.0, 873.2) or (945.5, 857.2), its walk to the pod planned afresh,
  heads into the wall between and is there 120 s on, in the engine of before as since; from (946.7, 867.1) it
  gets in. Each plan ends at one point passed too far off, and a new plan clears the count that wants two for
  *"RESET PATH !!!"*, in the game too (`Behavior.dll:0x1003bc29`). Sent on Search and capture it came to stand
  there in 2 runs of 150 and in 0 of 150 before, which establishes no difference. Not known: whether the
  game's can ([24-motion](docs/24-motion.md#not-established)).

- [ ] Which side of a seam Mission 04's helicopter is on as its first escape runs out. *Raised 2026-12-24 from
  the monster's line.* It is over the Small Generator's roof 12 cm from where nodes 17 and 20 meet. On 20 it
  is put on the hall way and its escape is over at 43 to 52 s; on 17, where openparkan has had it since that
  day, it is left in the air until 113 to 124, and the two captures come 50 s later, at 261 s for 211 at the
  median. A recording from a start of its own does not tell the two apart
  ([24-motion](docs/24-motion.md#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep--read-measured-and-seen)).

Before them, nothing was open since 2026-12-23, when the target dummies' ground closed and the player closed the
transport's second hold unanswered
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls)).

## Turrets, weapons and camera

[29-weapons](docs/29-weapons.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[28-chassis](docs/28-chassis.md#not-established), [25-sensors](docs/25-sensors.md#not-established)

Nothing open since 2026-12-23, when what folds the Transformer's turret closed
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)).

## AI, scripts, packages and economy

[15-behaviour](docs/15-behaviour.md#what-is-not-read-here), [31-packages](docs/31-packages.md#not-established),
[23-economy](docs/23-economy.md#not-established), [32-builder](docs/32-builder.md#not-established)

- [ ] What else holds the monster of C04 M02 back on its raids. *Raised 2026-12-23 from checking C04 M02
  against a recording* ("Let's Play - Parkan: Iron Strategy, Part 9 "Dead City"", jCwaTHDE8RM), *half answered
  2026-12-24*: its machine's planner tests the velocity its Wizard asks for, before the step holds that to the
  live top speed, so a big flyer asked for more than its fast state's box stays in its 4 and 5 m/s ones at the
  start of a leg ([24-motion](docs/24-motion.md#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep--read-measured-and-seen)).
  Left, over 16 frame rates: **the first raid's other 3 to 12 s**, its bunker down at 143.3 to 153.1 s against
  about 156, on a way the recording's map does not show before (1434, 805); and **the second raid's first
  leg**, 34.0 to 37.8 s against 31 to 33, where openparkan climbs over `s_stone_11` and again over
  `s_stone_12` and the recording crosses the second, (446, 1295) to (381, 1240), in 4.3 s against 7 to 11.
  Ruled out for both: the speed in the open, how a leg is cut and timed, the clamp on each axis, a face of
  the stones' missed for its winding, a late order and a delay in leaving the shutdown.

- [ ] How far a gun tower fires. *Raised 2026-12-24 from reading the call for help.* As read, no interrupt gives
  an attack to a unit that cannot move (`Behavior.dll:0x10034510`: a live forward top under 0.5 m/s, or bit
  `0x800` clear), so none of the 28 placed gun towers is ever in an attack's free fire, and each fires by the
  bar of 0.45: a Small Tower's `bb_f_01` out to about 266 m (*derived*,
  [29-weapons](docs/29-weapons.md#not-established)). openparkan asks the test of a call for help alone. Its
  towers take up engagements and retaliations, and the cannon ones fire to their round's 500 m. Not looked at:
  how far off a recording's tower opens fire (`12tower` on C01 M03, `31towcan` and `31towm` on C03 M01). If it
  is near 266, the gate goes in as read; if it is past that, something not read gives a tower its attack.

Before them, nothing was open since 2026-12-23, when what function 3 answers a clan at its first takt closed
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
