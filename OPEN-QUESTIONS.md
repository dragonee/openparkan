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

- [ ] What has C03 M03's briefing move its burning crater's flame on every 4 ms or less. *Raised 2026-12-24 from
  the flame's own line*, which closed
  ([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#effects-and-sound)). A still effect's particle stands up by
  how late on its interval it leaves, so by how often the game updates it, once a drawn frame as read. The shot has
  10 upright of 48 ("Part 7", SClHxo5ydjQ, 0:35.4 to 0:39.4), which takes a pass every 4 ms or less, and the
  same player's game drew about 60 a second over a construction site (Part 6, 15:28). The clock's steps in the
  shot, 16 to 18 ms, fit either pace and none between. openparkan updates a stream on every millisecond in a
  briefing and once a tick in play, a stand-in. Ruled out: a second update inside each frame, 1 to 15 ms after the
  first, and a takt of the briefing's own, the loop running one a pass in both (`iron3d.dll:0x1005ea69`)
  ([11-effects](docs/11-effects.md#a-still-effects-particles-turn-about--read-measured-and-seen)).

The two Part 10 raised on 2026-12-24, the hero's breath and the ground a lamp leaves dark, closed the same day
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#effects-and-sound)).

## Motion, ground and controls

[24-motion](docs/24-motion.md#not-established), [13-control](docs/13-control.md#not-established),
[14-controls](docs/14-controls.md), [28-chassis](docs/28-chassis.md#not-established)

Nothing open since 2026-12-24, when the flyer beside the pod room's wall and the seam under Mission 04's
helicopter closed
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
  against a recording* ("Let's Play - Parkan: Iron Strategy, Part 9 "Dead City"", jCwaTHDE8RM), *half answered*
  and then *narrowed 2026-12-24*
  ([24-motion](docs/24-motion.md#a-driven-machines-step-and-what-holds-a-big-flyer-at-a-creep--read-measured-and-seen)).
  Left: **the first raid's other 3 to 12 s**, its bunker down at 143.3 to 153.1 s against about 156, which are not
  in its set-offs (each held to 4 s at the least, the mean goes from 81.4 to 83.4 s of the recording's 89.4); and
  **the second raid's first leg**, 29.8 s at the median of 200 draws from 60 to 440 m along, against 24.0. That
  loss is placed: past the far edge of `s_stone_12` the engine's flyer dives between two points 20 m apart and
  125 m apart in height, 4.9 s at the median and never under 3.6, where the recording's goes over in 1.8; and
  about 2 s over `s_stone_11`. On the flat before the stones and the hillside after them the two agree. Ruled
  out: the speed in the open, how a leg is cut and timed, the clamp on each axis, a face missed for its winding,
  a late order, a delay in leaving the shutdown, the stones not struck, the push left out, how often the walk is
  planned again, and any one other height over a stone. Not tried: the first raid's soundtrack.

- [ ] Why C03 M03's Light Tower waits for 121 m. *Raised 2026-12-24 from how far a gun tower fires.* The
  building `mtow02` has two `e_gun_fc_01` and the bar of 0.85, which with the hero 14 to 19 m over it is
  passed from about 163 m in. "Part 7" (SClHxo5ydjQ, 9:14 to 9:34) has him walk in with its range on his
  panel: silent from 175 m to 123, first flash at 121. openparkan's opens at 161, 4.8 s before, and its waits
  are 2 s at the most ([29-weapons](docs/29-weapons.md#how-far-a-gun-tower-fires--read-measured-and-seen)).

- [ ] Whether a recording shows the AI's two aims as read. *Raised 2026-12-24.* Both came out of re-reading
  the fire control for the towers, both are in the engine, and they move every mission with a warbot or an
  animal in it: **a go, an attack and a search fire freely only on a building** (`Behavior.dll:0x10024de5`,
  `0x10014d07`), so a warbot in the open waits for its 0.85; and **an animal fires only with its body within 31.8°
  of its target** (`0x10024edf`, `0x10024f3f`). C03 M02's raid cannot tell the first apart over 24 draws, and
  nothing has been set against the second. A warbot of slow shells sent at a target across open ground would
  tell, silent past its bar's distance; so would a medusa or a bird that spits, or does not, with its side to the hero
  ([29-weapons](docs/29-weapons.md#how-the-ai-fires--read)).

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
