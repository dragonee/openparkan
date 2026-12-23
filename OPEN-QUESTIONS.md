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
- [ ] What keeps the smoke of `hero_breath` off the picture. *Raised 2026-12-24 from checking C05 M01 against
  a recording* ("Let's Play - Parkan: Iron Strategy, Part 10 "The Last Gate" (Final)", hR6FlNr1H38).
  Known: the hero faces the briefing's camera from 0:29.6 to 0:47.6 with no smoke in 36 frames, and at 0:59.6
  of Part 8 (Q5lESz4E-dw), C04 M01; openparkan draws the effect's type-7 `smoke_ADD` before his chest on and
  off, plainly at briefing time 14, 16 and 19 s. The effect has `0x800`, so it draws only with a pass, and the
  unit's own draw gives one where its sphere is not past any of the camera's six planes
  (`AniMesh.dll:0x10014c3d`–`0x10014c70`, [11-effects](docs/11-effects.md#which-draw-reaches-a-units-own-manager--read-and-measured)).
  The picture's lower edge cuts the hero, or comes near it, at every one of those moments, so a test for a
  sphere wholly inside would do it, and the recording does not tell the two apart. Not read: which of the two
  that test is, whether the briefing's draw carries the flag 1, and whether the type-7 block draws at all.
- [ ] Which face of the ground a light passes over, and why. *Raised 2026-12-24 from checking C05 M02 against a
  recording* (the same). Known: as the lamp by the saucer pulses white (18:39 to 18:44 and 19:03.8, briefing
  time 10 to 15.5 and 35 s), one long wedge of ground with straight edges, from the left of the picture past
  the saucer's near leg, keeps its unlit colour with all about it white. openparkan lights the ground evenly,
  with Part 8's light discs too. Not read: whether the wedge is one face of `Land.msh`, and what leaves it out
  of the light's faces.
- [ ] Why a cannon's shot shows no smoke from the driver's seat. *Raised 2026-12-23 from checking
  C04 M01 against a recording* ("Let's Play - Parkan: Iron Strategy, Part 8 "Brute Force"",
  Q5lESz4E-dw). Known: the `L152mmC`'s shot group creates `smoke_gunf_b_gun` with action 4 as a stroke
  starts, one type-7 burst of the added `fire_smoke_y2_ADD` over 3 s
  ([29-weapons](docs/29-weapons.md#what-a-shot-plays--read-and-measured)), and openparkan draws it as
  a near-white cloud that hides the barrels for about half a second. The recording's barrels are clear
  the moment the flash is cut (4:54.5), and zoomed the view is clean at 11:44.2. Not read: whether an
  effect a shot group makes with action 4 runs at once or waits for a start, whether the unit the
  camera rides leaves it out, or whether it is drawn far smaller or fainter. Nor looked at: another
  unit's cannon seen from outside.

Before them, nothing was open since 2026-12-23, when the explosion's red on the grass closed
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

Before it, nothing was open since 2026-12-23, when what function 3 answers a clan at its first takt closed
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
