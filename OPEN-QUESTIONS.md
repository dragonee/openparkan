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

The two Part 10 raised on 2026-12-24, the hero's breath and the ground a lamp leaves dark, closed the same day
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

Nothing open since 2026-12-23, when what folds the Transformer's turret closed
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)).

## AI, scripts, packages and economy

[15-behaviour](docs/15-behaviour.md#what-is-not-read-here), [31-packages](docs/31-packages.md#not-established),
[23-economy](docs/23-economy.md#not-established), [32-builder](docs/32-builder.md#not-established)

- [ ] What holds the monster of C04 M02 back on its raids. *Raised 2026-12-23 from checking C04 M02
  against a recording* ("Let's Play - Parkan: Iron Strategy, Part 9 "Dead City"", jCwaTHDE8RM). Known:
  `42_mons.dat`, id 15, a Large Flying L-7f, is ordered out of its shutdown with the first warning, at
  59.9 s in the recording and 59.0 in openparkan. The recording has it at (1431, 807) at 149.5 s and the
  Small Bunker down at about 156; openparkan has the bunker down between 138.6 and 142.5. On the second
  raid the first leg, to (250, 1119), agrees within about 2 s, and from (248, 1135) to (737, 200), by
  (300, 325) and (481, 277), the recording takes 62 s (936.5 to 998.5) and openparkan 51.5; from there on
  both do 28 to 30 m/s. The recording's map does not show it between. Ruled out: a delay in leaving the
  shutdown (`Behavior.dll:0x10031b30`, `0x10031bd0` only clear the walker and the fight module), a late
  order, a lower speed throughout, and the enemy's other units, which are right since and change nothing.
  Its points are as read, 15 m over the ground every 20 m ([24-motion](docs/24-motion.md)). Not read:
  what a flyer does between one order to go and the next, and how it takes a slope it climbs at its top
  15 m/s.

- [ ] What keeps TSW-6 by the bunker at the start of C01 M03. *Raised 2026-12-24 from checking C01 M03
  against a recording* ("Let's Play - Parkan: Iron Strategy, Part 1 "The Arrival, Outflanking Maneuver"",
  9_rcJkRzgZQ, on medium). Known: `12spd1.dat`, id 13, stands at (596, 1144) with id 14 beside it. At 13:07,
  1:57 into play, the recording has it 211 m from the hero and about 100 m from the bunker; an older one
  (1X-DyyPw0_w) has it near the bunker at about 2:53. openparkan sends both off within seconds, because it
  prices their guns at 1 a round (`playthrough-feedback/feedback.md`, Campaign 01). With the read price,
  tried and not kept, `PBM_BUILDING_PROTECT` for the factory (id 2, wants 25) leaves them, and the same
  problem raised for the generator (id 1, its own strength 19) takes both at about 45 s: they were within
  250 m of the bunker at 117 s in 1 run of 30 with the hero standing still. Ruled out: the walk's random,
  over those 30 seeds. Not a difference by itself: TSW-4 and TSW-5 come within 250 m of the hero by 17 s in
  the recording and at 22 to 38 s in about half of openparkan's runs along a rough copy of the hero's way.
  Not known: whether the hero's early kills change what the generator's guard asks for and gets, and whether
  the 400 m call for help ([15-behaviour](docs/15-behaviour.md#a-hit-pulls-a-unit-in--read)) turned TSW-6
  towards the hero: by the radar's bearings it is off its post there as well.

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
