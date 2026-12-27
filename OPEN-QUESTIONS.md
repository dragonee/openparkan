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

- [ ] What else in the game goes by the uptime kept in a single. *Raised 2026-12-27 from the briefing's flame.* The clock an
  effect goes by steps by 1 ms on a machine on for under 4.66 hours, by 8 after a day and by 32 after four
  ([11-effects](docs/11-effects.md#the-clock-is-the-machines-uptime-in-a-single--read-measured-and-seen)), and the control
  system's message 1 puts the same number in a single before its takt (`Control.dll:0x1000787a`–`0x10007884`). So a unit's
  motion may step with it, and a state step of 10 ms fall otherwise on a machine long on. The takt is not read for it, and no
  recording is measured. "Part 7" (SClHxo5ydjQ) is known to be at 8 ms and "Part 6" (-yNnsqudMzw) at 2, so a unit driving evenly in
  each would tell. openparkan's machines go by a clock that does not coarsen.

Before it, nothing was open since 2026-12-24, when the flyer beside the pod room's wall and the seam under Mission 04's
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

- [ ] Whether a recording shows the rest of the AI's aims. *Raised 2026-12-24*, *half answered 2026-12-27*: three units attacking in the
  open are seen to hold what free fire would have emptied
  ([29-weapons](docs/29-weapons.md#the-two-aims-set-against-the-recordings--seen-measured-and-read)). Left, all three as read in the
  engine: **an animal's 31.8°** (`Behavior.dll:0x10024f3f`), which the one spider seen cannot show, its gun's gate holding its
  spit past 45.8° in any case, so it wants an animal whose round has no seeker, a tushkan, a bird or a medusa, turned 32° or more
  from what it attacks; **free fire on a building**, a unit on a bridge, a pad or a building's floor that fires past its bar; and **a
  turret that stays on a target its unit has lost** (`0x100249fe`). None turned up in Parts 1 to 3 and 7 to 10, the first 27
  minutes of 4 and the first 5 of 6. Not looked through: the rest of 4 and 6, and 4.5, 5 and 6.5.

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
- [ ] Whether any other read in the docs takes one stack slot for two. *Raised 2026-12-27 from C03 M03's Light Tower.* The AI's score was
  read with a height in it from 2026-09-13, because a store at `[esp + 0x78]` and one at `[esp + 0x80]` with two arguments pushed are the
  same slot (`Behavior.dll:0x10024381`, `0x10024422`). A sweep that follows `esp` through the functions the docs lean on, and lists every
  local stored twice under two printed offsets, would find the rest; that pair is its control
  ([09-method](docs/09-method.md)).
