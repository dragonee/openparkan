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

Nothing open since 2026-12-29, when what becomes of a unit on a building that is taken away closed: it is deleted with it, and the upgrade's dome has killed whoever was there. What is left of it, two builders
sent to sites that overlap, is under [AI, scripts, packages and economy](#ai-scripts-packages-and-economy).

Before it, the two of 2026-12-28 closed the same day: which speeds read off a recording carry its computer's clock, and whether a flyer goes down with the building it
flies over. Before those, nothing was open since 2026-12-24, when the flyer beside the pod room's wall and the seam under Mission 04's
helicopter closed
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#motion-ground-and-controls)).

## Turrets, weapons and camera

[29-weapons](docs/29-weapons.md#not-established), [30-turrets](docs/30-turrets.md#not-established),
[28-chassis](docs/28-chassis.md#not-established), [25-sensors](docs/25-sensors.md#not-established)

- [ ] Why a winged SSM of Part 6's raid strikes half a second sooner than its thrust has it. *Raised 2026-12-28 from the recordings' clocks.* A pair leaves a raider about 405 m off and strikes 9.7 s
  later; as read, leaving at the raider's velocity and thrusting at 10 m/s² to 45, it takes 10.2 with the raider closing at 12.7
  ([29-weapons](docs/29-weapons.md#the-rounds-start)). That computer's clock is not the cause: it went by 2 ms, which holds the missile's step of 50 whole. How well the 405 m and
  the two instants are known has not been weighed against the half second, nor the missile's own way set against the picture frame by frame.
- [ ] Whether a recording shows the two rules of an unguided gun's range. *Raised 2026-12-28 from the turret's line.* As read, a unit's taser or flamer holds its fire on its first target past its range, and a
  gun no follower takes, a builder's battle-slot `e_gun_lc_03` among the 19, has no range at all, as a medusa's is seen to have none
  ([29-weapons](docs/29-weapons.md#how-the-ai-fires--read)). C02 M01's `21mwlk1`, two flamers of 170 m, is the first to look for.

Before these, nothing was open since 2026-12-23, when what folds the Transformer's turret closed
([COMPLETED-QUESTIONS](COMPLETED-QUESTIONS.md#turrets-weapons-and-camera)).

## AI, scripts, packages and economy

[15-behaviour](docs/15-behaviour.md#what-is-not-read-here), [31-packages](docs/31-packages.md#not-established),
[23-economy](docs/23-economy.md#not-established), [32-builder](docs/32-builder.md#not-established)

- [ ] Whether a second builder can be sent to a site that overlaps the one another builder is still on its way to. *Narrowed 2026-12-29 from what becomes of a unit on a building that is taken away.* As read it can:
  the site's test asks only about buildings that stand, and the menu takes away only the Type the first builder was sent for. The later of the two is then refused, its ore is spent, and nothing is said
  ([32-builder](docs/32-builder.md#one-building-at-a-time--read-and-measured)). The player remembers the game taking no builder's input until a construction is done, and is to try it in the original. The place to try is
  *The third party* (`Single.02`): one builder, and the Mine, Warehouse, Factory and Res. Center open from the start. Build the Mine and the Factory, make a second builder there, then send one for the Warehouse and the other
  at once for the Res. Center beside it, the two sites overlapping. **What to look for**: whether the second builder's menu still offers its row, whether the second site is green, and what the later builder does, its ore
  before and after. If the row or the click is refused, the rule is one the read has missed, and the engine lacks it.

Before it, nothing was open since 2026-12-28, when whether a turret follows its lost target or the place it was last in reach closed; before that, since 2026-12-23, when what function 3 answers a
clan at its first takt closed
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
