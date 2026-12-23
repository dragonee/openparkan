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

- [ ] What stands the flame of `tree_light_34` up. *Raised 2026-12-23 from checking C03 M03 against a
  recording* ("Let's Play - Parkan: Iron Strategy, Part 7 "Interception, Foggy Island"", SClHxo5ydjQ).
  The burning crater `s_tree_34` behind the ridge of the briefing's shot (21.4 to 23.2 s) shows 10 px of
  flame over the crest there and 4.5 in openparkan, as wide in both, its puffs rising 7 to 8 m as they
  fade. The plant's lean along its hill was half of the difference and is done. Ruled out: more lean,
  larger sprites, the number of lights, the level of detail and the camera. A particle whose first axis
  stood straight up would be nearest; the read lays it along the way the effect moved since the last
  emission, which is nothing for a plant ([11-effects](docs/11-effects.md#not-resolved)).

Before it, nothing was open since 2026-12-23, when the explosion's red on the grass closed
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#effects-and-sound)).

## Motion, ground and controls

[24-motion](docs/24-motion.md#not-established), [13-control](docs/13-control.md#not-established),
[14-controls](docs/14-controls.md), [28-chassis](docs/28-chassis.md#not-established)

Nothing open since 2026-12-23, when the target dummies' ground closed and the player closed the
transport's second hold unanswered
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls)).

## Turrets, weapons and camera

[29-weapons](docs/29-weapons.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[28-chassis](docs/28-chassis.md#not-established), [25-sensors](docs/25-sensors.md#not-established)

- [ ] What folds the Transformer's turret. *Raised 2026-12-23 from checking C04 M02 against a recording*
  ("Let's Play - Parkan: Iron Strategy, Part 9 "Dead City"", jCwaTHDE8RM).
  Known: standing paused in the briefing (1:09 to 1:12.5) `42_trans.dat` has its two launcher boxes on top
  of the hull with the radar low between them, and so has the sleeping `41_trans.dat` of C04 M01 in Part 8
  (Q5lESz4E-dw, 6:49 to 6:53). openparkan folds the legs, but leaves the boxes at the hull's sides and the
  radar standing above them. The turret is `e_tur_bt_09`; its controller `o_tur_bt_09.ctl` has one type-1
  part of 2 entries, a radar, a type-4 part and a deflector, and no class-24 arm. Not read: which
  channels move the boxes and the radar, what drives them, and whether they rise as the unit wakes.

Before it, nothing was open since 2026-12-23, when the order of the radar's contacts closed
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)).

## AI, scripts, packages and economy

[15-behaviour](docs/15-behaviour.md#what-is-not-read-here), [31-packages](docs/31-packages.md#not-established),
[23-economy](docs/23-economy.md#not-established), [32-builder](docs/32-builder.md#not-established)

- [ ] What function 3, a clan's spare power, answers at the clan's first takt. *Raised 2026-12-23 from
  checking C04 M02 against a recording*
  ("Let's Play - Parkan: Iron Strategy, Part 9 "Dead City"", jCwaTHDE8RM).
  Known: it is the distributor's power available less demanded at its last step
  (`Behavior.dll:0x10019e80`, [23-economy](docs/23-economy.md)). openparkan's first step is over no time, so
  the first takt reads 0 there, 1.9 at 7.5 s and about 2.2 after. `c4m2e2`'s `Problems0` takes 0.2 or less
  for a shortage, and by that `Enm2` builds seven small flyers by 64 s, where the recording has it build
  ground units alone, LWW-5 and LWW-7 among them, the seventh by about 312 s. Answered 1.0 at that takt,
  openparkan builds ground units alone, the seventh at 256.5 s. Not read: whether the distributor steps before the first clan takt and
  over what time, and what the two totals hold before it does. `c3m1e` tests function 3 too, at 0.5. The
  seven SFW-X Warriors of [16-research](docs/16-research.md) were measured on openparkan and go with it.
- [ ] What holds the monster of C04 M02 back on its first raid. *Raised 2026-12-23 from checking C04 M02
  against a recording* (the same). Known: `42_mons.dat`, id 15, is ordered out of its shutdown with the
  first warning, at 59.9 s in the recording and 59.0 in openparkan. The recording has it at (1431, 807) at
  149.5 s and the Small Bunker down at about 156; openparkan has the bunker down between 138.6 and
  142.5 s. Both do about 23 m/s on the last stretch, and by an estimate the second raid does not lag. Not read: whether a
  unit takes time to come out of a shutdown, and how the first leg, to (1467, 1309), is walked; the
  recording does not see the monster before 3:44.

Before them, nothing was open since 2026-12-20, when the twenty-ninth round closed the last two lines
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
