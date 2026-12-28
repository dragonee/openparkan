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

Nothing open since 2026-12-27, when what paces the burning crater of C03 M03's briefing closed
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#effects-and-sound)): nothing does, and its clock is the machine's uptime in a
single. What else goes by that clock is under [Motion](#motion-ground-and-controls).

The two Part 10 raised on 2026-12-24, the hero's breath and the ground a lamp leaves dark, closed the same day
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#effects-and-sound)).

## Motion, ground and controls

[24-motion](docs/24-motion.md#not-established), [13-control](docs/13-control.md#not-established),
[14-controls](docs/14-controls.md), [28-chassis](docs/28-chassis.md#not-established)

- [ ] Which speeds and times the docs read off a recording carry its computer's clock. *Raised 2026-12-28.* Every machine, gun and
  round adds up its steps on the uptime kept in a single, so on a computer long on it goes faster or slower than its figures
  ([24-motion](docs/24-motion.md#the-state-clock-is-a-single--read-measured-and-heard)). By the hero's footsteps "Part 6" ran on a clock of 2 ms,
  Parts 3 and 4 on 4, and Parts 7 and 8 on 8 or more, where a laser and a round of 250 m/s go 1.25 times as fast, one of 350 m/s 0.89, the hero
  1.06, and a wheeled, a tracked and most flying chassis within 1%. The docs hold such measurements against openparkan's clock, which rounds
  nothing: a round's flight, a walker's pace or an L-7f's in those parts wants reckoning again, or a run with `--uptime`. Part 5's clock,
  6.5's beyond its 2%, and the older recordings' are not known.

- [ ] Whether a flyer really goes down with the building it flies over. *Raised 2026-12-28 from C05 M01's lost plan.* As read, a flyer hangs on the face
  under it at any height, and whatever hangs on a node dies as the node's stage changes, so a bomber over what it bombs is killed by its own bomb: on
  openparkan's engine C05 M01's monster is, whole, in 3 plays of 7 ([26-damage](docs/26-damage.md#hit-points--read-and-measured)). It is *derived* from two reads and
  no recording is known to show it or to speak against it. "Part 9" (jCwaTHDE8RM) has C04 M02's monster bring the bunker down at 230.30 s of the video, and
  "Part 10" (hR6FlNr1H38) is C05 M01: where the flyer stands as a stage goes, and whether it flies on, would tell.

Before these, nothing was open since 2026-12-24, when the flyer beside the pod room's wall and the seam under Mission 04's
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

- [ ] Whether a turret whose unit has lost its target follows the target itself or the place it was last in reach. *Raised 2026-12-28 from
  the AI's aims.* It is read as the target itself, led (`Behavior.dll:0x100249fe`), and a wingman's MTW-1 fits that at 6° rms against 9° for
  the last place, over 26 readings that follow on one another ("Part 4.5", 8:11.5 to 9:01.5), which favours it and does not prove it
  ([29-weapons](docs/29-weapons.md#a-turret-stays-on-a-target-its-unit-has-lost--seen)). Not fitted, and each a wingman on its way: Part 4,
  31:55 to 36:15 and 39:00 to 39:55, and Part 4.5, 5:09 to 6:23. One whose lost enemy drove well off the line to where it was last seen would tell.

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
- [ ] The functions the sweep for a mistaken stack slot could not vouch for. *Raised 2026-12-28.* 566 functions the docs cite hold loads that can be
  misread so, with no citation at the load, 331 of them `iron3d.dll`'s, and were read only where a call's out block is in play; and 27 more could not be
  followed, `iron3d.dll:0x100585b0`, `0x10034900`, `0x100233f0`, `0x10089050`, `Behavior.dll:0x10009cac`, `0x100430d0`, `Terrain.dll:0x1000df10` and
  `0x10077300` the most cited. The one error found lay in just such a place, a stretch a page describes and cites no load of
  ([09-method](docs/09-method.md#one-stack-slot-under-two-names)).
